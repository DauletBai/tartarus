ALTER TABLE resident_read_keys DROP CONSTRAINT resident_read_keys_scope_check;
ALTER TABLE resident_read_keys ADD CHECK (scope IN
    ('personal','representative','personal_statement','representative_statement'));
ALTER TABLE resident_read_keys ADD CHECK
    (scope <> 'representative_statement' OR credential_hash IS NULL OR expires_on IS NOT NULL);

CREATE VIEW current_resident_read_keys AS
SELECT k.resident, k.scope, k.credential_hash FROM resident_read_keys k
WHERE k.credential_hash IS NOT NULL
  AND (k.expires_on IS NULL OR k.expires_on >= (now() AT TIME ZONE 'UTC')::date)
  AND NOT EXISTS (SELECT 1 FROM resident_read_keys newer
      WHERE newer.resident=k.resident AND newer.scope=k.scope AND newer.generation>k.generation);

-- A work reference identifies one assignment on one service date at its accepted rate.
CREATE TABLE resident_work_terms (
    work_ref uuid PRIMARY KEY,
    resident uuid NOT NULL REFERENCES resident_enrollments,
    period date NOT NULL,
    units_per_hour bigint NOT NULL CHECK (units_per_hour > 0)
);
CREATE INDEX resident_work_by_date ON resident_work_terms (resident,period);
CREATE TABLE resident_work_hours (
    work_ref uuid NOT NULL REFERENCES resident_work_terms,
    revision bigint NOT NULL CHECK (revision > 0),
    hours integer NOT NULL CHECK (hours BETWEEN 0 AND 24),
    confirmation_ref uuid NOT NULL UNIQUE,
    PRIMARY KEY (work_ref,revision)
);
CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE ON resident_work_terms
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE ON resident_work_hours
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();

-- Start the daily receipt lookup from a resident's reservations.
CREATE INDEX evidence_by_delivery ON evidence_statements (reservation_id,decision)
    WHERE reservation_id IS NOT NULL;
