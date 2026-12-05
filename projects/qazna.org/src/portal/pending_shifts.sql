SELECT p.work_ref,p.generation,o.description,r.label AS specialist,
       s.period::text AS agreed_day,s.start_hour AS agreed_start,s.end_hour AS agreed_end,
       coalesce(s.equipment_label,s.equipment_ref::text,'No equipment') AS agreed_equipment,
       p.period::text AS proposed_day,p.start_hour AS proposed_start,p.end_hour AS proposed_end,
       coalesce(p.equipment_label,p.equipment_ref::text,'No equipment') AS proposed_equipment,
       p.reason, outages.agreed_outages, outages.proposed_outages
FROM pending_shift_changes p JOIN scheduled_work s USING(work_ref) JOIN work_offers o USING(work_ref)
JOIN work_capacity_days r ON r.kind='specialist' AND r.resource_ref=p.resident AND r.period=p.period
CROSS JOIN LATERAL (
    SELECT coalesce(array_agg(report ORDER BY start_hour,outage_ref) FILTER (WHERE agreed),'{}') AS agreed_outages,
           coalesce(array_agg(report ORDER BY start_hour,outage_ref) FILTER (WHERE NOT agreed),'{}') AS proposed_outages
    FROM (
        SELECT slot.agreed,x.start_hour,x.outage_ref,
               lpad(x.start_hour::text,2,'0') || ':00–' || lpad(x.end_hour::text,2,'0') || ':00 UTC · ' || x.reason AS report
        FROM (VALUES (true,s.equipment_ref,s.period,s.start_hour,s.end_hour),
                     (false,p.equipment_ref,p.period,p.start_hour,p.end_hour)) slot(agreed,machine,day,starts,ends)
        JOIN open_equipment_outages x ON x.equipment_ref=slot.machine AND x.period=slot.day
                                     AND x.start_hour<slot.ends AND slot.starts<x.end_hour
    ) reports
) outages
WHERE NOT $3::boolean OR cardinality(outages.agreed_outages)>0 OR cardinality(outages.proposed_outages)>0
ORDER BY p.period,p.start_hour,p.work_ref LIMIT $1 OFFSET $2
