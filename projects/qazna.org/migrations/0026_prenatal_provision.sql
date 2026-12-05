-- One verified pregnancy episode funds one additional daily amount for the mother.
CREATE TABLE prenatal_registrations (
    episode uuid PRIMARY KEY,
    mother uuid NOT NULL REFERENCES accounts,
    registered_on date NOT NULL,
    daily_units bigint NOT NULL CHECK (daily_units > 0),
    UNIQUE (mother, registered_on)
);
CREATE TABLE prenatal_closures (
    episode uuid PRIMARY KEY REFERENCES prenatal_registrations,
    first_day_outside date NOT NULL
);
CREATE TABLE prenatal_payments (
    episode uuid NOT NULL REFERENCES prenatal_registrations,
    due_on date NOT NULL,
    transaction_id uuid NOT NULL UNIQUE REFERENCES journal_transactions,
    PRIMARY KEY (episode, due_on)
);
CREATE TRIGGER immutable_prenatal_registration BEFORE UPDATE OR DELETE OR TRUNCATE ON prenatal_registrations
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_prenatal_closure BEFORE UPDATE OR DELETE OR TRUNCATE ON prenatal_closures
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_prenatal_payment BEFORE UPDATE OR DELETE OR TRUNCATE ON prenatal_payments
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();

-- Validate receipts even for SQL callers. A receipt can only attest the transfer
-- created in the same transaction, for the next day and the registered amount.
CREATE FUNCTION check_prenatal_payment() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE registration prenatal_registrations; next_day date;
BEGIN
    SELECT * INTO STRICT registration FROM prenatal_registrations WHERE episode=NEW.episode FOR UPDATE;
    SELECT coalesce(max(due_on)+1, registration.registered_on) INTO next_day
      FROM prenatal_payments WHERE episode=NEW.episode;
    IF NEW.due_on <> next_day OR NEW.due_on > (now() AT TIME ZONE 'UTC')::date
       OR EXISTS(SELECT FROM prenatal_closures WHERE episode=NEW.episode AND first_day_outside<=NEW.due_on)
       OR NOT EXISTS (
         SELECT FROM journal_transactions t
         JOIN postings credit ON credit.transaction_id=t.id AND credit.account_id=registration.mother
         JOIN postings debit ON debit.transaction_id=t.id AND debit.delta=-credit.delta
         JOIN accounts source ON source.id=debit.account_id AND source.kind='treasury'
         JOIN accounts dest ON dest.id=credit.account_id AND dest.kind='resident'
         WHERE t.id=NEW.transaction_id AND t.created_xid=pg_current_xact_id()
           AND t.kind='transfer' AND credit.delta=registration.daily_units
       ) THEN
        RAISE EXCEPTION 'invalid prenatal funding receipt' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER verify_prenatal_payment BEFORE INSERT ON prenatal_payments
    FOR EACH ROW EXECUTE FUNCTION check_prenatal_payment();
