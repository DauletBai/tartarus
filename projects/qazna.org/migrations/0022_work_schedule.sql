-- One declared availability window per specialist or individual machine per UTC day.
CREATE TABLE work_capacity_days (
    kind text NOT NULL CHECK (kind IN ('specialist','equipment')),
    resource_ref uuid NOT NULL,
    period date NOT NULL,
    label text NOT NULL CHECK (length(trim(label)) BETWEEN 1 AND 120),
    start_hour integer NOT NULL CHECK (start_hour >= 0),
    end_hour integer NOT NULL CHECK (end_hour <= 24 AND start_hour < end_hour),
    PRIMARY KEY (kind,resource_ref,period)
);

CREATE TABLE work_offer_schedules (
    work_ref uuid PRIMARY KEY REFERENCES work_offers,
    start_hour integer NOT NULL CHECK (start_hour BETWEEN 0 AND 23),
    equipment_ref uuid
);
CREATE INDEX work_schedule_equipment ON work_offer_schedules(equipment_ref)
    WHERE equipment_ref IS NOT NULL;

CREATE VIEW scheduled_work AS
SELECT t.work_ref,t.resident,t.period,s.start_hour,s.start_hour+o.max_hours AS end_hour,
       s.equipment_ref,e.label AS equipment_label
FROM work_offer_schedules s JOIN work_offers o USING(work_ref)
JOIN resident_work_terms t USING(work_ref)
LEFT JOIN work_capacity_days e ON e.kind='equipment' AND e.resource_ref=s.equipment_ref AND e.period=t.period;

CREATE FUNCTION check_work_calendar() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    terms record;
    resource record;
    calendar work_capacity_days%ROWTYPE;
    finish_hour integer;
BEGIN
    SELECT t.resident,t.period,o.max_hours INTO STRICT terms
      FROM resident_work_terms t JOIN work_offers o USING(work_ref)
      WHERE t.work_ref=NEW.work_ref FOR UPDATE OF t;
    IF EXISTS (SELECT 1 FROM work_offer_decisions WHERE work_ref=NEW.work_ref) THEN
        RAISE EXCEPTION 'work offer already decided' USING ERRCODE='QW003';
    END IF;
    finish_hour := NEW.start_hour + terms.max_hours;
    FOR resource IN SELECT * FROM (VALUES ('specialist',terms.resident),('equipment',NEW.equipment_ref))
                    AS required(kind,id) WHERE id IS NOT NULL ORDER BY kind LOOP
        SELECT * INTO calendar FROM work_capacity_days c WHERE c.kind=resource.kind
          AND c.resource_ref=resource.id AND c.period=terms.period FOR UPDATE;
        IF NOT FOUND OR NEW.start_hour < calendar.start_hour OR finish_hour > calendar.end_hour
           OR EXISTS (
              SELECT 1 FROM scheduled_work w LEFT JOIN work_offer_decisions d USING(work_ref)
              WHERE w.period=terms.period AND (d.decision IS NULL OR d.decision='accepted')
                AND CASE resource.kind WHEN 'specialist' THEN w.resident ELSE w.equipment_ref END=resource.id
                AND w.start_hour < finish_hour AND NEW.start_hour < w.end_hour
           ) THEN
            IF resource.kind='specialist' THEN
                RAISE EXCEPTION 'specialist unavailable' USING ERRCODE='QW001';
            ELSE
                RAISE EXCEPTION 'equipment unavailable' USING ERRCODE='QW002';
            END IF;
        END IF;
    END LOOP;
    RETURN NEW;
END;
$$;
CREATE TRIGGER reserve_work_time BEFORE INSERT ON work_offer_schedules
    FOR EACH ROW EXECUTE FUNCTION check_work_calendar();
CREATE TRIGGER immutable_calendar BEFORE UPDATE OR DELETE OR TRUNCATE ON work_capacity_days
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_schedule BEFORE UPDATE OR DELETE OR TRUNCATE ON work_offer_schedules
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
