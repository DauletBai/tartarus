-- Preserve the immutable date of the original offer. Legacy proposals use that date.
ALTER TABLE shift_changes ADD COLUMN target_period date;

CREATE OR REPLACE VIEW scheduled_work AS
SELECT t.work_ref,t.resident,slot.period,slot.start_hour,slot.start_hour+o.max_hours AS end_hour,
       slot.equipment_ref,e.label AS equipment_label
FROM work_offer_schedules s JOIN work_offers o USING(work_ref)
JOIN resident_work_terms t USING(work_ref)
LEFT JOIN LATERAL (
    SELECT c.* FROM shift_changes c JOIN shift_change_decisions d USING(work_ref,generation)
    WHERE c.work_ref=s.work_ref AND d.decision='accepted' ORDER BY c.generation DESC LIMIT 1
) chosen ON true
CROSS JOIN LATERAL (SELECT coalesce(chosen.target_period,t.period) AS period,coalesce(chosen.start_hour,s.start_hour) AS start_hour,
    CASE WHEN chosen.generation IS NULL THEN s.equipment_ref ELSE chosen.equipment_ref END AS equipment_ref) slot
LEFT JOIN work_capacity_days e ON e.kind='equipment' AND e.resource_ref=slot.equipment_ref AND e.period=slot.period;

-- Recording the first hours confirms that work proceeded on the agreed schedule.
CREATE OR REPLACE VIEW pending_shift_changes AS
SELECT c.work_ref,c.generation,c.start_hour,c.equipment_ref,c.reason,t.resident,coalesce(c.target_period,t.period) AS period,c.start_hour+o.max_hours AS end_hour,e.label AS equipment_label
FROM shift_changes c JOIN resident_work_terms t USING(work_ref) JOIN work_offers o USING(work_ref)
LEFT JOIN work_capacity_days e ON e.kind='equipment' AND e.resource_ref=c.equipment_ref AND e.period=coalesce(c.target_period,t.period)
WHERE NOT EXISTS (SELECT 1 FROM shift_change_decisions d WHERE (d.work_ref,d.generation)=(c.work_ref,c.generation))
  AND NOT EXISTS (SELECT 1 FROM resident_work_hours h WHERE h.work_ref=c.work_ref);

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
        -- Resolve omitted dates while holding the assignment lock. Old rows have a null target.
        IF NEW.target_period IS NULL THEN
            SELECT period INTO STRICT NEW.target_period FROM scheduled_work WHERE work_ref=NEW.work_ref;
        END IF;
        terms.period := NEW.target_period;
        IF NOT EXISTS (SELECT 1 FROM work_offer_decisions WHERE work_ref=NEW.work_ref AND decision='accepted')
            OR EXISTS (SELECT 1 FROM resident_work_hours WHERE work_ref=NEW.work_ref)
            OR EXISTS (SELECT 1 FROM pending_shift_changes WHERE work_ref=NEW.work_ref)
            OR NEW.generation <> (SELECT coalesce(max(generation),0)+1 FROM shift_changes WHERE work_ref=NEW.work_ref)
            OR EXISTS (SELECT 1 FROM scheduled_work WHERE work_ref=NEW.work_ref AND period=terms.period AND start_hour=NEW.start_hour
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

CREATE OR REPLACE FUNCTION guard_equipment_outage() RETURNS trigger LANGUAGE plpgsql AS $$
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
        IF TG_TABLE_NAME='shift_changes' THEN day := NEW.target_period; END IF;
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

CREATE VIEW effective_work_terms AS
SELECT t.work_ref,t.resident,coalesce(s.period,t.period) AS period,t.units_per_hour
FROM resident_work_terms t LEFT JOIN scheduled_work s USING(work_ref);

CREATE OR REPLACE VIEW resident_work_positions AS
SELECT t.*,h.hours,h.revision,h.hours::bigint*t.units_per_hour AS earned,
    coalesce((SELECT sum(r.amount) FROM work_payments p JOIN work_reserves r USING (work_ref,revision)
              WHERE p.work_ref=t.work_ref),0)::bigint AS paid,
    coalesce(active.amount,0) AS held
FROM effective_work_terms t
JOIN LATERAL (SELECT hours,revision FROM resident_work_hours WHERE work_ref=t.work_ref
              ORDER BY revision DESC LIMIT 1) h ON true
LEFT JOIN active_work_reserves active ON active.work_ref=t.work_ref AND active.revision=h.revision;
