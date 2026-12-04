-- One configured registrar per participating jurisdiction in this shared-ledger trial.
CREATE TABLE membership_registrars (
    country text PRIMARY KEY CHECK (country ~ '^[A-Z]{2}$'),
    credential_hash bytea NOT NULL UNIQUE CHECK (octet_length(credential_hash) = 32)
);
CREATE TABLE resident_enrollments (
    resident uuid PRIMARY KEY REFERENCES accounts,
    rules text NOT NULL,
    acceptance_ref uuid NOT NULL UNIQUE
);
CREATE TABLE resident_responsibility (
    resident uuid NOT NULL REFERENCES resident_enrollments,
    revision bigint NOT NULL CHECK (revision > 0),
    country text NOT NULL REFERENCES membership_registrars,
    recorded_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (resident, revision)
);
CREATE TABLE resident_moves (
    id uuid PRIMARY KEY,
    resident uuid NOT NULL,
    revision bigint NOT NULL,
    destination text NOT NULL REFERENCES membership_registrars,
    request_ref uuid UNIQUE NOT NULL,
    FOREIGN KEY (resident, revision) REFERENCES resident_responsibility
);
CREATE TABLE resident_move_decisions (
    move_id uuid PRIMARY KEY REFERENCES resident_moves,
    accepted boolean NOT NULL,
    decision_ref uuid UNIQUE NOT NULL
);
CREATE TABLE resident_read_keys (
    resident uuid NOT NULL REFERENCES resident_enrollments,
    scope text NOT NULL CHECK (scope IN ('personal','representative')),
    generation bigint NOT NULL CHECK (generation > 0),
    credential_hash bytea UNIQUE CHECK (octet_length(credential_hash) = 32),
    authority_ref uuid UNIQUE NOT NULL,
    expires_on date,
    PRIMARY KEY (resident, scope, generation),
    CHECK (scope <> 'representative' OR credential_hash IS NULL OR expires_on IS NOT NULL)
);
DO $$ DECLARE tab text; BEGIN
    FOREACH tab IN ARRAY ARRAY['resident_enrollments','resident_responsibility',
        'resident_moves','resident_move_decisions','resident_read_keys'] LOOP
        EXECUTE format('CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE ON %I
                        FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change()', tab);
    END LOOP;
END $$;
