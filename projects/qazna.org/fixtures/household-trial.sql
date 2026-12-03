-- Run once as the trial administrator in a dedicated, empty demonstration database.
BEGIN;
DO $$ BEGIN
    IF current_database() <> 'qazna_households_demo' THEN
        RAISE EXCEPTION 'requires the separate qazna_households_demo database';
    END IF;
END $$;
CREATE SCHEMA household_trial;
REVOKE ALL ON SCHEMA household_trial FROM PUBLIC;
SET LOCAL search_path = household_trial, pg_catalog;
CREATE TABLE families (id text PRIMARY KEY);
CREATE TABLE members (
    id text PRIMARY KEY, family text NOT NULL REFERENCES families, label text NOT NULL,
    living_units integer NOT NULL CHECK (living_units > 0),
    development_units integer NOT NULL CHECK (development_units > 0)
);
CREATE TABLE terms (
    id text PRIMARY KEY, profession text NOT NULL, qualification text NOT NULL,
    market text NOT NULL, period text NOT NULL, hourly_offers integer[] NOT NULL
    CHECK (cardinality(hourly_offers) > 0 AND array_ndims(hourly_offers) = 1
           AND array_position(hourly_offers, NULL) IS NULL AND 0 < ALL(hourly_offers))
);
CREATE VIEW rates AS
SELECT t.*, (SELECT percentile_disc(0.5) WITHIN GROUP (ORDER BY offer)
             FROM unnest(hourly_offers) AS offer) AS hourly_rate FROM terms t;
CREATE TABLE shifts (
    id text PRIMARY KEY, member text UNIQUE NOT NULL REFERENCES members,
    term text NOT NULL REFERENCES terms
);
CREATE TABLE hours (
    shift text REFERENCES shifts, revision integer CHECK (revision > 0),
    confirmed integer NOT NULL CHECK (confirmed BETWEEN 0 AND 24),
    reason text NOT NULL CHECK (length(trim(reason)) BETWEEN 1 AND 240),
    PRIMARY KEY (shift, revision)
);
CREATE TABLE credentials (
    family text REFERENCES families, generation integer CHECK (generation > 0),
    fingerprint bytea NOT NULL UNIQUE, PRIMARY KEY (family, generation)
);

CREATE FUNCTION immutable() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN RAISE EXCEPTION 'append-only trial record'; END $$;
DO $$ DECLARE tab text;
BEGIN
    FOREACH tab IN ARRAY ARRAY['families','members','terms','shifts','hours','credentials'] LOOP
        EXECUTE format('CREATE TRIGGER no_rewrite BEFORE UPDATE OR DELETE OR TRUNCATE ON %I
                        FOR EACH STATEMENT EXECUTE FUNCTION household_trial.immutable()', tab);
    END LOOP;
END $$;

-- Only the local administrator can issue a key after the simulated recovery decision.
CREATE FUNCTION issue_key(f text, expected integer) RETURNS text
LANGUAGE plpgsql SET search_path = pg_catalog, household_trial AS $$
DECLARE latest integer; secret text;
BEGIN
    PERFORM 1 FROM families WHERE id=f FOR UPDATE;
    IF NOT FOUND THEN RAISE EXCEPTION 'unknown family'; END IF;
    SELECT coalesce(max(generation), 0) INTO latest FROM credentials WHERE family=f;
    IF expected IS DISTINCT FROM latest THEN RAISE EXCEPTION 'stale key generation'; END IF;
    secret := replace(gen_random_uuid()::text || gen_random_uuid()::text, '-', '');
    INSERT INTO credentials VALUES(f, latest+1, sha256(convert_to(secret, 'UTF8')));
    RETURN secret;
END $$;

CREATE FUNCTION record_hours(s text, expected integer, quantity integer, basis text) RETURNS integer
LANGUAGE plpgsql SET search_path = pg_catalog, household_trial AS $$
DECLARE latest integer;
BEGIN
    PERFORM 1 FROM shifts WHERE id=s FOR UPDATE;
    IF NOT FOUND THEN RAISE EXCEPTION 'unknown shift'; END IF;
    SELECT coalesce(max(revision), 0) INTO latest FROM hours WHERE shift=s;
    IF expected IS DISTINCT FROM latest THEN
        IF EXISTS (SELECT 1 FROM hours WHERE shift=s AND revision=expected+1
                   AND confirmed=quantity AND reason=basis) THEN RETURN expected+1; END IF;
        RAISE EXCEPTION 'stale work revision';
    END IF;
    INSERT INTO hours VALUES(s, latest+1, quantity, basis);
    RETURN latest+1;
END $$;

INSERT INTO families VALUES ('A'), ('B');
INSERT INTO members VALUES ('a1','A','Engineer',85,25), ('a2','A','Learner',65,25),
                           ('b1','B','Service operator',80,20), ('b2','B','Adult without an assignment',105,35);
-- Illustrative hourly offers for comparable work in one region and period.
INSERT INTO terms VALUES
    ('eng-qualified','Engineering','Qualified','Study region','Period 1','{2,3,4}'),
    ('eng-senior','Engineering','Senior','Study region','Period 1','{3,4,6}'),
    ('op-qualified','Service operations','Qualified','Study region','Period 1','{1,2,3}');
INSERT INTO shifts VALUES ('shift-a','a1','eng-senior'), ('shift-b','b1','op-qualified');
SELECT record_hours('shift-a',0,6,'Initial shift confirmation'),
       record_hours('shift-b',0,8,'Initial shift confirmation');
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA household_trial FROM PUBLIC;
COMMIT;
