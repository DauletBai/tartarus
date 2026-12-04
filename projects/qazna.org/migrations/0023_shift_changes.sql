CREATE TABLE shift_changes (
    work_ref uuid NOT NULL REFERENCES work_offer_schedules,
    generation bigint NOT NULL CHECK (generation > 0),
    start_hour integer NOT NULL CHECK (start_hour BETWEEN 0 AND 23),
    equipment_ref uuid,
    reason text NOT NULL CHECK (length(trim(reason)) BETWEEN 1 AND 500),
    PRIMARY KEY (work_ref,generation)
);
CREATE TABLE shift_change_decisions (
    work_ref uuid NOT NULL,
    generation bigint NOT NULL,
    decision text NOT NULL CHECK (decision IN ('accepted','declined','withdrawn')),
    PRIMARY KEY (work_ref,generation),
    FOREIGN KEY (work_ref,generation) REFERENCES shift_changes
);
-- The original schedule and every subsequent choice remain immutable.
CREATE OR REPLACE VIEW scheduled_work AS
SELECT t.work_ref,t.resident,t.period,slot.start_hour,slot.start_hour+o.max_hours AS end_hour,
       slot.equipment_ref,e.label AS equipment_label
FROM work_offer_schedules s JOIN work_offers o USING(work_ref)
JOIN resident_work_terms t USING(work_ref)
LEFT JOIN LATERAL (
    SELECT c.* FROM shift_changes c JOIN shift_change_decisions d USING(work_ref,generation)
    WHERE c.work_ref=s.work_ref AND d.decision='accepted' ORDER BY c.generation DESC LIMIT 1
) chosen ON true
CROSS JOIN LATERAL (SELECT coalesce(chosen.start_hour,s.start_hour) AS start_hour,
    CASE WHEN chosen.generation IS NULL THEN s.equipment_ref ELSE chosen.equipment_ref END AS equipment_ref) slot
LEFT JOIN work_capacity_days e ON e.kind='equipment' AND e.resource_ref=slot.equipment_ref AND e.period=t.period;

-- Recording the first hours confirms that work proceeded on the agreed schedule.
CREATE VIEW pending_shift_changes AS
SELECT c.*,t.resident,t.period,c.start_hour+o.max_hours AS end_hour,e.label AS equipment_label
FROM shift_changes c JOIN resident_work_terms t USING(work_ref) JOIN work_offers o USING(work_ref)
LEFT JOIN work_capacity_days e ON e.kind='equipment' AND e.resource_ref=c.equipment_ref AND e.period=t.period
WHERE NOT EXISTS (SELECT 1 FROM shift_change_decisions d WHERE (d.work_ref,d.generation)=(c.work_ref,c.generation))
  AND NOT EXISTS (SELECT 1 FROM resident_work_hours h WHERE h.work_ref=c.work_ref);

CREATE VIEW work_calendar_holds AS
SELECT w.work_ref,w.resident,w.period,w.start_hour,w.end_hour,w.equipment_ref
FROM scheduled_work w LEFT JOIN work_offer_decisions d USING(work_ref)
WHERE d.decision IS NULL OR d.decision='accepted'
UNION ALL
SELECT work_ref,resident,period,start_hour,end_hour,equipment_ref FROM pending_shift_changes;

CREATE OR REPLACE FUNCTION check_work_calendar() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    terms record;
    resource record;
    calendar work_capacity_days%ROWTYPE;
    finish_hour integer;
BEGIN
    SELECT t.resident,t.period,o.max_hours INTO STRICT terms FROM resident_work_terms t
        JOIN work_offers o USING(work_ref) WHERE t.work_ref=NEW.work_ref FOR UPDATE OF t;
    IF TG_TABLE_NAME='shift_changes' THEN
        IF NOT EXISTS (SELECT 1 FROM work_offer_decisions WHERE work_ref=NEW.work_ref AND decision='accepted')
            OR EXISTS (SELECT 1 FROM resident_work_hours WHERE work_ref=NEW.work_ref)
            OR EXISTS (SELECT 1 FROM pending_shift_changes WHERE work_ref=NEW.work_ref)
            OR NEW.generation <> (SELECT coalesce(max(generation),0)+1 FROM shift_changes WHERE work_ref=NEW.work_ref)
            OR EXISTS (SELECT 1 FROM scheduled_work WHERE work_ref=NEW.work_ref AND start_hour=NEW.start_hour
                       AND equipment_ref IS NOT DISTINCT FROM NEW.equipment_ref) THEN
            RAISE EXCEPTION 'shift change conflict' USING ERRCODE='QW004';
        END IF;
    ELSIF EXISTS (SELECT 1 FROM work_offer_decisions WHERE work_ref=NEW.work_ref) THEN
        RAISE EXCEPTION 'work offer already decided' USING ERRCODE='QW003';
    END IF;
    finish_hour := NEW.start_hour + terms.max_hours;
    FOR resource IN SELECT * FROM (VALUES ('specialist',terms.resident),('equipment',NEW.equipment_ref))
                    AS required(kind,id) WHERE id IS NOT NULL ORDER BY kind LOOP
        SELECT * INTO calendar FROM work_capacity_days c WHERE c.kind=resource.kind
          AND c.resource_ref=resource.id AND c.period=terms.period FOR UPDATE;
        IF NOT FOUND OR NEW.start_hour < calendar.start_hour OR finish_hour > calendar.end_hour
           OR EXISTS (
              SELECT 1 FROM work_calendar_holds w
              WHERE w.work_ref<>NEW.work_ref AND w.period=terms.period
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

CREATE FUNCTION guard_shift_change_decision() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM 1 FROM resident_work_terms WHERE work_ref=NEW.work_ref FOR UPDATE;
    IF NOT EXISTS (SELECT 1 FROM pending_shift_changes
                   WHERE work_ref=NEW.work_ref AND generation=NEW.generation) THEN
        RAISE EXCEPTION 'shift proposal no longer pending' USING ERRCODE='QW004';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER reserve_change BEFORE INSERT ON shift_changes FOR EACH ROW EXECUTE FUNCTION check_work_calendar();
CREATE TRIGGER check_change BEFORE INSERT ON shift_change_decisions FOR EACH ROW EXECUTE FUNCTION guard_shift_change_decision();
CREATE TRIGGER immutable_changes BEFORE UPDATE OR DELETE OR TRUNCATE ON shift_changes
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
CREATE TRIGGER immutable_decisions BEFORE UPDATE OR DELETE OR TRUNCATE ON shift_change_decisions
    FOR EACH STATEMENT EXECUTE FUNCTION reject_history_change();
