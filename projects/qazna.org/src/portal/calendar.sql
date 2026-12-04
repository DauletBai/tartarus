-- Read all intervals for each selected resource-day from the same database snapshot.
WITH days AS MATERIALIZED (
    SELECT * FROM work_capacity_days
    WHERE period >= $1::text::date AND period < $1::text::date + 7
    ORDER BY period, kind, label, resource_ref LIMIT $2 OFFSET $3
), slots AS (
    SELECT s.work_ref,s.resident,s.period,s.start_hour,s.end_hour,s.equipment_ref,s.equipment_label,
           CASE WHEN c.work_ref IS NOT NULL THEN 'Closed'
                     WHEN d.decision IS NULL THEN 'Offered' ELSE 'Accepted' END AS status,
           CASE WHEN d.decision='accepted' AND c.work_ref IS NULL
                AND NOT EXISTS (SELECT 1 FROM resident_work_hours h WHERE h.work_ref=s.work_ref)
                AND NOT EXISTS (SELECT 1 FROM pending_shift_changes p WHERE p.work_ref=s.work_ref)
                THEN s.work_ref END AS movable,
           o.description AS detail
    FROM scheduled_work s JOIN work_offers o USING(work_ref)
    LEFT JOIN work_offer_decisions d USING(work_ref) LEFT JOIN work_offer_closures c USING(work_ref)
    WHERE (d.decision IS NULL OR d.decision='accepted') AND s.period >= $1::text::date AND s.period < $1::text::date+7
    UNION ALL
    SELECT p.work_ref,p.resident,p.period,p.start_hour,p.end_hour,p.equipment_ref,p.equipment_label,
           'Proposed',NULL::uuid,o.description
    FROM pending_shift_changes p JOIN work_offers o USING(work_ref)
    WHERE p.period >= $1::text::date AND p.period < $1::text::date+7
)
SELECT d.period::text AS day, d.kind, d.resource_ref, d.label, d.start_hour AS opens, d.end_hour AS closes,
       coalesce(items.events,'[]'::jsonb) AS events
FROM days d LEFT JOIN LATERAL (
    SELECT jsonb_agg(to_jsonb(e) ORDER BY starts,ends,status,detail) AS events FROM (
        SELECT s.start_hour AS starts,s.end_hour AS ends,s.status,s.detail,s.movable FROM slots s
        WHERE s.period=d.period AND d.resource_ref=CASE d.kind WHEN 'specialist' THEN s.resident ELSE s.equipment_ref END
        UNION ALL
        SELECT start_hour,end_hour,'Outage',reason,NULL::uuid FROM open_equipment_outages
        WHERE d.kind='equipment' AND equipment_ref=d.resource_ref AND period=d.period
    ) e
) items ON true
ORDER BY d.period,d.kind,d.label,d.resource_ref
