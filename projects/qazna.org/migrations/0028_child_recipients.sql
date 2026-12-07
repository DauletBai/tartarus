-- The registrar supplies the effective date under the child's applicable rules.
CREATE TABLE child_majorities (
    child uuid PRIMARY KEY REFERENCES birth_provisions(child),
    majority_on date NOT NULL
);
CREATE TRIGGER immutable_child_majority BEFORE UPDATE OR DELETE OR TRUNCATE ON child_majorities
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();

CREATE FUNCTION check_child_majority() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NOT EXISTS (SELECT FROM birth_provisions WHERE child=NEW.child AND born_on<NEW.majority_on) THEN
        RAISE EXCEPTION 'majority must follow birth' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER validate_child_majority BEFORE INSERT ON child_majorities
    FOR EACH ROW EXECUTE FUNCTION check_child_majority();

CREATE VIEW child_next_recipient AS
SELECT d.*, CASE WHEN d.next_day<m.majority_on THEN r.mother ELSE d.child END AS payee
FROM child_provision_due d JOIN child_majorities m USING(child)
JOIN birth_provisions b USING(child) JOIN prenatal_registrations r USING(episode);

-- Includes historical receipts even when the verified majority date is still missing.
CREATE VIEW child_payment_statement AS
SELECT p.child, p.due_on, p.transaction_id, credit.account_id AS recipient,
       credit.delta AS units, m.majority_on,
       CASE WHEN m.majority_on IS NULL THEN NULL
            WHEN p.due_on<m.majority_on THEN r.mother ELSE p.child END AS expected_recipient
FROM child_payments p JOIN postings credit ON credit.transaction_id=p.transaction_id AND credit.delta>0
JOIN birth_provisions b ON b.child=p.child JOIN prenatal_registrations r USING(episode)
LEFT JOIN child_majorities m ON m.child=p.child;

CREATE OR REPLACE FUNCTION verify_child_receipt() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM 1 FROM birth_provisions WHERE child=NEW.child FOR UPDATE;
    IF NOT EXISTS (
        SELECT FROM child_next_recipient d
        JOIN journal_transactions t ON t.id=NEW.transaction_id AND t.kind='transfer'
            AND t.created_xid=pg_current_xact_id()
        JOIN postings credit ON credit.transaction_id=t.id AND credit.account_id=d.payee
            AND credit.delta=d.daily_units
        JOIN postings debit ON debit.transaction_id=t.id AND debit.delta=-credit.delta
        JOIN accounts a ON a.id=debit.account_id AND a.kind='treasury'
        WHERE NOT EXISTS (SELECT FROM prenatal_payments WHERE transaction_id=t.id)
            AND d.child=NEW.child AND d.next_day=NEW.due_on
            AND (d.last_day IS NULL OR NEW.due_on<=d.last_day)
            AND NEW.due_on <= (now() AT TIME ZONE 'UTC')::date
    ) THEN
        RAISE EXCEPTION 'invalid child funding receipt' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;

-- Both kinds of receipts can now credit the mother. One transfer can attest one day only.
CREATE FUNCTION check_prenatal_receipt_unused() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT FROM child_payments WHERE transaction_id=NEW.transaction_id) THEN
        RAISE EXCEPTION 'transfer already used for child provision' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER verify_prenatal_receipt_unused BEFORE INSERT ON prenatal_payments
    FOR EACH ROW EXECUTE FUNCTION check_prenatal_receipt_unused();
