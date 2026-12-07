-- A stable civil-record identifier also identifies the newborn's dedicated account.
CREATE TABLE birth_provisions (
    child uuid PRIMARY KEY REFERENCES accounts(id),
    episode uuid NOT NULL REFERENCES prenatal_closures(episode),
    born_on date NOT NULL,
    daily_units bigint NOT NULL CHECK (daily_units > 0)
);
CREATE INDEX birth_provisions_episode ON birth_provisions(episode);
CREATE TABLE child_last_days (
    child uuid PRIMARY KEY REFERENCES birth_provisions(child),
    last_day date NOT NULL
);
CREATE TABLE child_payments (
    child uuid NOT NULL REFERENCES birth_provisions(child),
    due_on date NOT NULL,
    transaction_id uuid UNIQUE NOT NULL REFERENCES journal_transactions(id),
    PRIMARY KEY (child, due_on)
);
CREATE VIEW child_provision_due AS
SELECT b.child, b.daily_units,
       coalesce((SELECT max(p.due_on)+1 FROM child_payments p WHERE p.child=b.child), b.born_on) AS next_day,
       e.last_day
FROM birth_provisions b LEFT JOIN child_last_days e USING(child);

CREATE TRIGGER immutable_birth BEFORE UPDATE OR DELETE OR TRUNCATE ON birth_provisions
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_child_last_day BEFORE UPDATE OR DELETE OR TRUNCATE ON child_last_days
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_child_payment BEFORE UPDATE OR DELETE OR TRUNCATE ON child_payments
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();

CREATE FUNCTION verify_child_receipt() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM 1 FROM birth_provisions WHERE child=NEW.child FOR UPDATE;
    IF NOT EXISTS (
        SELECT FROM child_provision_due d
        JOIN journal_transactions t ON t.id=NEW.transaction_id AND t.kind='transfer'
            AND t.created_xid=pg_current_xact_id()
        JOIN postings credit ON credit.transaction_id=t.id AND credit.account_id=d.child
            AND credit.delta=d.daily_units
        JOIN postings debit ON debit.transaction_id=t.id AND debit.delta=-credit.delta
        JOIN accounts a ON a.id=debit.account_id AND a.kind='treasury'
        WHERE d.child=NEW.child AND d.next_day=NEW.due_on
            AND (d.last_day IS NULL OR NEW.due_on<=d.last_day)
            AND NEW.due_on <= (now() AT TIME ZONE 'UTC')::date
    ) THEN
        RAISE EXCEPTION 'invalid child funding receipt' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER verify_child_payment BEFORE INSERT ON child_payments
    FOR EACH ROW EXECUTE FUNCTION verify_child_receipt();
