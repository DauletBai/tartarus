-- One immutable assessment per child and effective date; initial value stays in the birth record.
CREATE TABLE child_assessments (
    child uuid NOT NULL REFERENCES birth_provisions(child),
    effective_on date NOT NULL,
    daily_units bigint NOT NULL CHECK (daily_units > 0),
    basis_ref text NOT NULL CHECK (length(basis_ref) BETWEEN 1 AND 128 AND btrim(basis_ref) = basis_ref),
    PRIMARY KEY (child, effective_on)
);
CREATE TRIGGER immutable_child_assessments BEFORE UPDATE OR DELETE OR TRUNCATE ON child_assessments
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();

CREATE FUNCTION validate_child_assessment() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE birth_day date;
BEGIN
    SELECT born_on INTO STRICT birth_day FROM birth_provisions WHERE child=NEW.child FOR UPDATE;
    IF NEW.effective_on <= birth_day
       OR EXISTS (SELECT FROM child_last_days WHERE child=NEW.child AND last_day<NEW.effective_on)
       OR EXISTS (SELECT FROM child_payments WHERE child=NEW.child AND due_on>=NEW.effective_on) THEN
        RAISE EXCEPTION 'assessment outside unpaid lifetime interval' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER validate_assessment BEFORE INSERT ON child_assessments
    FOR EACH ROW EXECUTE FUNCTION validate_child_assessment();

CREATE OR REPLACE VIEW child_next_recipient AS
SELECT d.child, coalesce(a.daily_units,d.daily_units) AS daily_units, d.next_day, d.last_day,
       CASE WHEN d.next_day<m.majority_on THEN r.mother ELSE d.child END AS payee
FROM child_provision_due d JOIN child_majorities m USING(child)
JOIN birth_provisions b USING(child) JOIN prenatal_registrations r USING(episode)
LEFT JOIN LATERAL (
    SELECT v.daily_units FROM child_assessments v WHERE v.child=d.child AND v.effective_on<=d.next_day
    ORDER BY v.effective_on DESC LIMIT 1
) a ON true;

CREATE OR REPLACE VIEW child_payment_statement AS
SELECT p.child, p.due_on, p.transaction_id, credit.account_id AS recipient,
       credit.delta AS units, m.majority_on,
       CASE WHEN m.majority_on IS NULL THEN NULL
            WHEN p.due_on<m.majority_on THEN r.mother ELSE p.child END AS expected_recipient,
       coalesce(a.effective_on,b.born_on) AS assessment_from, a.basis_ref,
       coalesce(a.daily_units,b.daily_units) AS assessed_units
FROM child_payments p JOIN postings credit ON credit.transaction_id=p.transaction_id AND credit.delta>0
JOIN birth_provisions b ON b.child=p.child JOIN prenatal_registrations r USING(episode)
LEFT JOIN child_majorities m ON m.child=p.child
LEFT JOIN LATERAL (
    SELECT v.* FROM child_assessments v WHERE v.child=p.child AND v.effective_on<=p.due_on
    ORDER BY v.effective_on DESC LIMIT 1
) a ON true;
