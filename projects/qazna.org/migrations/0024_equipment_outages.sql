CREATE TABLE equipment_outages (
    outage_ref uuid PRIMARY KEY,
    equipment_ref uuid NOT NULL,
    period date NOT NULL,
    start_hour integer NOT NULL CHECK (start_hour >= 0),
    end_hour integer NOT NULL CHECK (end_hour <= 24 AND start_hour < end_hour),
    reason text NOT NULL CHECK (length(trim(reason)) BETWEEN 1 AND 500)
);
CREATE INDEX equipment_outage_day ON equipment_outages(equipment_ref,period);
CREATE TABLE equipment_restorations (
    outage_ref uuid PRIMARY KEY REFERENCES equipment_outages,
    reason text NOT NULL CHECK (length(trim(reason)) BETWEEN 1 AND 500)
);
CREATE VIEW open_equipment_outages AS
SELECT o.* FROM equipment_outages o WHERE NOT EXISTS
    (SELECT 1 FROM equipment_restorations r WHERE r.outage_ref=o.outage_ref);

CREATE FUNCTION check_outage_window() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM 1 FROM work_capacity_days WHERE kind='equipment' AND resource_ref=NEW.equipment_ref
        AND period=NEW.period AND start_hour<=NEW.start_hour AND end_hour>=NEW.end_hour FOR UPDATE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'outage outside declared equipment window' USING ERRCODE='QW005';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER check_window BEFORE INSERT ON equipment_outages
    FOR EACH ROW EXECUTE FUNCTION check_outage_window();

-- Bookings and acceptance serialize with outage reports on the same machine-day.
CREATE FUNCTION guard_equipment_outage() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    machine uuid;
    day date;
    starts integer;
    ends integer;
BEGIN
    IF TG_TABLE_NAME IN ('shift_change_decisions','work_offer_decisions') THEN
        IF NEW.decision <> 'accepted' THEN RETURN NEW; END IF;
        IF TG_TABLE_NAME='shift_change_decisions' THEN
            SELECT equipment_ref,period,start_hour,end_hour INTO machine,day,starts,ends
            FROM pending_shift_changes WHERE work_ref=NEW.work_ref AND generation=NEW.generation;
        ELSE
            SELECT equipment_ref,period,start_hour,end_hour INTO machine,day,starts,ends
            FROM scheduled_work WHERE work_ref=NEW.work_ref;
        END IF;
    ELSE
        machine := NEW.equipment_ref;
        starts := NEW.start_hour;
        SELECT period,starts+max_hours INTO day,ends FROM resident_work_terms JOIN work_offers USING(work_ref)
        WHERE work_ref=NEW.work_ref;
    END IF;
    IF machine IS NOT NULL THEN
        PERFORM 1 FROM work_capacity_days WHERE kind='equipment' AND resource_ref=machine AND period=day FOR UPDATE;
        IF EXISTS (SELECT 1 FROM open_equipment_outages WHERE equipment_ref=machine AND period=day
                   AND start_hour<ends AND end_hour>starts) THEN
            RAISE EXCEPTION 'equipment outage' USING ERRCODE='QW006';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER verify_equipment BEFORE INSERT ON work_offer_schedules FOR EACH ROW EXECUTE FUNCTION guard_equipment_outage();
CREATE TRIGGER verify_equipment BEFORE INSERT ON shift_changes FOR EACH ROW EXECUTE FUNCTION guard_equipment_outage();
CREATE TRIGGER verify_equipment BEFORE INSERT ON work_offer_decisions FOR EACH ROW EXECUTE FUNCTION guard_equipment_outage();
CREATE TRIGGER verify_equipment BEFORE INSERT ON shift_change_decisions FOR EACH ROW EXECUTE FUNCTION guard_equipment_outage();
CREATE TRIGGER immutable_outages BEFORE UPDATE OR DELETE OR TRUNCATE ON equipment_outages
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_restorations BEFORE UPDATE OR DELETE OR TRUNCATE ON equipment_restorations
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
