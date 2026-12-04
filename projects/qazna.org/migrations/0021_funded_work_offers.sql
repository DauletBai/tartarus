ALTER TABLE resident_read_keys DROP CONSTRAINT resident_read_keys_scope_check;
ALTER TABLE resident_read_keys ADD CHECK (scope IN
    ('personal','representative','personal_statement','representative_statement','work_decision'));

CREATE TABLE work_offers (
    work_ref uuid PRIMARY KEY REFERENCES resident_work_terms,
    treasury uuid NOT NULL REFERENCES accounts,
    description text NOT NULL CHECK (length(trim(description)) BETWEEN 1 AND 500),
    max_hours integer NOT NULL CHECK (max_hours BETWEEN 1 AND 24)
);
CREATE INDEX work_offers_by_treasury ON work_offers(treasury);
CREATE TABLE work_offer_decisions (
    work_ref uuid PRIMARY KEY REFERENCES work_offers,
    decision text NOT NULL CHECK (decision IN ('accepted','declined','withdrawn'))
);
CREATE TABLE work_offer_closures (
    work_ref uuid PRIMARY KEY REFERENCES work_offer_decisions
);

CREATE VIEW work_offer_positions AS
SELECT t.work_ref,t.resident,t.period,t.units_per_hour,o.treasury,o.description,o.max_hours,
    o.max_hours*t.units_per_hour AS budget,
    CASE WHEN c.work_ref IS NOT NULL THEN 'closed' ELSE coalesce(d.decision,'offered') END AS state,
    CASE WHEN c.work_ref IS NULL AND (d.decision IS NULL OR d.decision='accepted')
         THEN o.max_hours*t.units_per_hour-coalesce(p.paid,0) ELSE 0 END AS remaining
FROM work_offers o JOIN resident_work_terms t USING(work_ref)
LEFT JOIN work_offer_decisions d USING(work_ref)
LEFT JOIN work_offer_closures c USING(work_ref)
LEFT JOIN resident_work_positions p USING(work_ref);

-- Revision-level payable holds for offers draw from the same envelope.
CREATE OR REPLACE VIEW account_totals AS
SELECT a.id,a.kind,coalesce((SELECT sum(p.delta) FROM postings p WHERE p.account_id=a.id),0) AS balance,
    coalesce((SELECT sum(r.amount) FROM reservations r WHERE r.resident_id=a.id
              AND NOT EXISTS (SELECT 1 FROM reservation_outcomes o WHERE o.reservation_id=r.id)),0)
    + CASE WHEN a.kind='treasury' THEN
        coalesce((SELECT sum(w.amount) FROM active_work_reserves w WHERE w.treasury=a.id
                  AND NOT EXISTS (SELECT 1 FROM work_offers o WHERE o.work_ref=w.work_ref)),0)
        +coalesce((SELECT sum(o.remaining) FROM work_offer_positions o WHERE o.treasury=a.id),0)
      ELSE 0 END AS reserved
FROM accounts a;

CREATE FUNCTION guard_work_offer() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE position record;
BEGIN
    PERFORM 1 FROM resident_work_terms WHERE work_ref=NEW.work_ref FOR UPDATE;
    IF TG_TABLE_NAME='work_offers' THEN
        PERFORM 1 FROM accounts WHERE id=NEW.treasury AND kind='treasury' FOR UPDATE;
        IF NOT FOUND OR EXISTS (SELECT 1 FROM resident_work_hours WHERE work_ref=NEW.work_ref) THEN
            RAISE EXCEPTION 'offer requires a treasury and an unstarted assignment' USING ERRCODE='23514';
        END IF;
    ELSE
        SELECT * INTO STRICT position FROM work_offer_positions WHERE work_ref=NEW.work_ref;
        IF TG_TABLE_NAME='work_offer_decisions' THEN
            IF position.state<>'offered' THEN
                RAISE EXCEPTION 'offer already decided' USING ERRCODE='23514';
            END IF;
        ELSIF position.state<>'accepted' OR NOT EXISTS (
            SELECT 1 FROM resident_work_positions WHERE work_ref=NEW.work_ref AND earned=paid
        ) THEN
            RAISE EXCEPTION 'close only after confirmed hours and full settlement' USING ERRCODE='23514';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER guard_offer BEFORE INSERT ON work_offers FOR EACH ROW EXECUTE FUNCTION guard_work_offer();
CREATE TRIGGER guard_decision BEFORE INSERT ON work_offer_decisions FOR EACH ROW EXECUTE FUNCTION guard_work_offer();
CREATE TRIGGER guard_closure BEFORE INSERT ON work_offer_closures FOR EACH ROW EXECUTE FUNCTION guard_work_offer();
CREATE CONSTRAINT TRIGGER backed_offer AFTER INSERT ON work_offers
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_work_funds();

-- Existing confirmations keep their original path. The prior lock_assignment
-- trigger takes the stable terms lock before this guard (alphabetical order).
CREATE FUNCTION guard_offered_hours() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE offer record;
BEGIN
    SELECT state,max_hours INTO offer FROM work_offer_positions WHERE work_ref=NEW.work_ref;
    IF FOUND AND (offer.state<>'accepted' OR NEW.hours>offer.max_hours) THEN
        RAISE EXCEPTION 'hours outside accepted open offer' USING ERRCODE='23514';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER verify_offer BEFORE INSERT ON resident_work_hours FOR EACH ROW EXECUTE FUNCTION guard_offered_hours();
CREATE FUNCTION fund_offered_hours() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO work_reserves(work_ref,revision,treasury,amount)
        SELECT p.work_ref,p.revision,o.treasury,p.earned-p.paid
        FROM work_offers o JOIN resident_work_positions p USING(work_ref)
        WHERE p.work_ref=NEW.work_ref AND p.revision=NEW.revision AND p.earned>p.paid;
    RETURN NULL;
END;
$$;
CREATE TRIGGER fund_offer AFTER INSERT ON resident_work_hours FOR EACH ROW EXECUTE FUNCTION fund_offered_hours();
DO $$ DECLARE tab text; BEGIN
    FOREACH tab IN ARRAY ARRAY['work_offers','work_offer_decisions','work_offer_closures'] LOOP
        EXECUTE format('CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE ON %I FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change()',tab);
    END LOOP;
END $$;
