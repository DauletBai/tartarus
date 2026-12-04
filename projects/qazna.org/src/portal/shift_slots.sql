-- One target day and one accepted job. A fresh transaction checks the resources again on submission.
SELECT o.description, s.period::text AS current_day, s.start_hour AS current_start,
       coalesce(s.equipment_label, 'No equipment') AS current_machine,
       o.max_hours AS duration, coalesce(m.label, chosen.machine::text, 'No equipment') AS machine_label,
       p.label AS specialist_label, chosen.machine,
       coalesce((SELECT max(c.generation) FROM shift_changes c WHERE c.work_ref=s.work_ref),0) AS generation,
       ARRAY(
         SELECT h FROM generate_series(p.start_hour, p.end_hour-o.max_hours) AS h
         WHERE (chosen.machine IS NULL OR (h >= m.start_hour AND h+o.max_hours <= m.end_hour))
           AND NOT (s.period=$2::text::date AND s.start_hour=h AND chosen.machine IS NOT DISTINCT FROM s.equipment_ref)
           AND NOT EXISTS (SELECT 1 FROM work_calendar_holds b
               WHERE b.work_ref <> s.work_ref AND b.period=$2::text::date
                 AND (b.resident=s.resident OR b.equipment_ref=chosen.machine)
                 AND h<b.end_hour AND h+o.max_hours>b.start_hour)
           AND NOT EXISTS (SELECT 1 FROM open_equipment_outages x
               WHERE x.equipment_ref=chosen.machine AND x.period=$2::text::date
                 AND h<x.end_hour AND h+o.max_hours>x.start_hour)
         ORDER BY h
       ) AS starts
FROM scheduled_work s JOIN work_offers o USING(work_ref)
JOIN work_offer_decisions d USING(work_ref)
CROSS JOIN LATERAL (SELECT coalesce($3::uuid,s.equipment_ref) AS machine) chosen
LEFT JOIN work_capacity_days p ON p.kind='specialist' AND p.resource_ref=s.resident AND p.period=$2::text::date
LEFT JOIN work_capacity_days m ON m.kind='equipment' AND m.resource_ref=chosen.machine AND m.period=$2::text::date
WHERE s.work_ref=$1 AND d.decision='accepted'
  AND NOT EXISTS (SELECT 1 FROM resident_work_hours h WHERE h.work_ref=s.work_ref)
  AND NOT EXISTS (SELECT 1 FROM pending_shift_changes c WHERE c.work_ref=s.work_ref)
  AND NOT EXISTS (SELECT 1 FROM work_offer_closures c WHERE c.work_ref=s.work_ref)
