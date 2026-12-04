-- An unpaid hold applies only to the current confirmation of one assignment.
CREATE TABLE work_reserves (
    work_ref uuid NOT NULL,
    revision bigint NOT NULL,
    treasury uuid NOT NULL REFERENCES accounts,
    amount bigint NOT NULL CHECK (amount > 0),
    PRIMARY KEY (work_ref,revision),
    FOREIGN KEY (work_ref,revision) REFERENCES resident_work_hours
);
CREATE INDEX work_reserves_by_treasury ON work_reserves(treasury);
CREATE TABLE work_payments (
    work_ref uuid NOT NULL,
    revision bigint NOT NULL,
    transaction_id uuid NOT NULL UNIQUE REFERENCES journal_transactions DEFERRABLE INITIALLY DEFERRED,
    PRIMARY KEY (work_ref,revision),
    FOREIGN KEY (work_ref,revision) REFERENCES work_reserves
);
ALTER TABLE journal_transactions DROP CONSTRAINT journal_transactions_kind_check;
ALTER TABLE journal_transactions ADD CHECK (kind IN ('transfer','genesis','allocation','settlement','work_payment'));

CREATE VIEW active_work_reserves AS
SELECT r.* FROM work_reserves r
WHERE NOT EXISTS (SELECT 1 FROM work_payments p WHERE (p.work_ref,p.revision)=(r.work_ref,r.revision))
  AND NOT EXISTS (SELECT 1 FROM resident_work_hours h WHERE h.work_ref=r.work_ref AND h.revision>r.revision);

CREATE VIEW resident_work_positions AS
SELECT t.*,h.hours,h.revision,h.hours::bigint*t.units_per_hour AS earned,
    coalesce((SELECT sum(r.amount) FROM work_payments p JOIN work_reserves r USING (work_ref,revision)
              WHERE p.work_ref=t.work_ref),0)::bigint AS paid,
    coalesce(active.amount,0) AS held
FROM resident_work_terms t
JOIN LATERAL (SELECT hours,revision FROM resident_work_hours WHERE work_ref=t.work_ref
              ORDER BY revision DESC LIMIT 1) h ON true
LEFT JOIN active_work_reserves active ON active.work_ref=t.work_ref AND active.revision=h.revision;

CREATE OR REPLACE VIEW account_totals AS
SELECT a.id,a.kind,coalesce((SELECT sum(p.delta) FROM postings p WHERE p.account_id=a.id),0) AS balance,
    coalesce((SELECT sum(r.amount) FROM reservations r WHERE r.resident_id=a.id
              AND NOT EXISTS (SELECT 1 FROM reservation_outcomes o WHERE o.reservation_id=r.id)),0)
    + CASE WHEN a.kind='treasury' THEN coalesce((SELECT sum(w.amount) FROM active_work_reserves w
                                              WHERE w.treasury=a.id),0) ELSE 0 END AS reserved
FROM accounts a;

-- Serialize corrections, funding and payment on a stable assignment row, including SQL writers.
CREATE FUNCTION lock_work_assignment() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM 1 FROM resident_work_terms WHERE work_ref=NEW.work_ref FOR UPDATE;
    RETURN NEW;
END;
$$;
CREATE TRIGGER lock_assignment BEFORE INSERT ON resident_work_hours
    FOR EACH ROW EXECUTE FUNCTION lock_work_assignment();

CREATE FUNCTION guard_work_funding() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE position record;
BEGIN
    PERFORM 1 FROM resident_work_terms WHERE work_ref=NEW.work_ref FOR UPDATE;
    SELECT * INTO STRICT position FROM resident_work_positions WHERE work_ref=NEW.work_ref;
    IF position.revision<>NEW.revision OR position.earned<=position.paid THEN
        RAISE EXCEPTION 'work revision must be current with unpaid earnings' USING ERRCODE='23514';
    END IF;
    IF TG_TABLE_NAME='work_reserves' THEN
        PERFORM 1 FROM accounts WHERE id=NEW.treasury AND kind='treasury' FOR UPDATE;
        IF NOT FOUND OR NEW.amount<>position.earned-position.paid THEN
            RAISE EXCEPTION 'reserve must cover exact unpaid work from treasury' USING ERRCODE='23514';
        END IF;
    ELSIF position.held<>position.earned-position.paid THEN
        RAISE EXCEPTION 'payment requires the current funded reserve' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER guard_reserve BEFORE INSERT ON work_reserves FOR EACH ROW EXECUTE FUNCTION guard_work_funding();
CREATE TRIGGER guard_payment BEFORE INSERT ON work_payments FOR EACH ROW EXECUTE FUNCTION guard_work_funding();

CREATE FUNCTION check_work_funds() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM assert_account_funds(NEW.treasury);
    RETURN NULL;
END;
$$;
CREATE CONSTRAINT TRIGGER funded_reserve AFTER INSERT ON work_reserves
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_work_funds();

-- Check both directions so a standalone journal entry cannot masquerade as earned pay.
CREATE FUNCTION check_work_posting() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE tx_id uuid; valid boolean;
BEGIN
    IF TG_TABLE_NAME='journal_transactions' THEN tx_id:=NEW.id; ELSE tx_id:=NEW.transaction_id; END IF;
    SELECT EXISTS (SELECT 1 FROM work_payments w JOIN work_reserves r USING(work_ref,revision)
        JOIN resident_work_terms t USING(work_ref)
        JOIN journal_transactions j ON j.id=w.transaction_id
        JOIN postings debit ON debit.transaction_id=j.id AND debit.account_id=r.treasury AND debit.delta=-r.amount
        JOIN postings credit ON credit.transaction_id=j.id AND credit.account_id=t.resident AND credit.delta=r.amount
        WHERE j.id=tx_id AND j.kind='work_payment'
          AND (SELECT count(*) FROM postings WHERE transaction_id=j.id)=2) INTO valid;
    IF NOT valid THEN RAISE EXCEPTION 'work payment does not match reserve and journal' USING ERRCODE='23514'; END IF;
    RETURN NULL;
END;
$$;
CREATE CONSTRAINT TRIGGER linked_work_posting AFTER INSERT ON journal_transactions
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.kind='work_payment') EXECUTE FUNCTION check_work_posting();
CREATE CONSTRAINT TRIGGER posted_work_payment AFTER INSERT ON work_payments
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_work_posting();
CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE ON work_reserves
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE ON work_payments
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
