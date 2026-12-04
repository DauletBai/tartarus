//! Day-specific, separately authorized personal provision, wages and delivery evidence.
use crate::{
    api::command_key,
    domain::Amount,
    ledger::{Ledger, LedgerError, finish},
    membership::validate_key,
    portal::page,
    provisioning::valid_period,
    work_settlement::WorkPosition,
};
use askama::Template;
use axum::{
    Form, Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Confirmation {
    work_ref: Uuid,
    resident: Uuid,
    period: String,
    units_per_hour: Amount,
    hours: i32,
    expected_revision: i64,
    confirmation_ref: Uuid,
}

pub(crate) async fn confirm_hours(
    State(ledger): State<Ledger>,
    headers: HeaderMap,
    Json(confirmation): Json<Confirmation>,
) -> Result<Json<Value>, LedgerError> {
    if confirmation.work_ref.is_nil()
        || confirmation.confirmation_ref.is_nil()
        || !valid_period(&confirmation.period)
        || !(0..=24).contains(&confirmation.hours)
        || confirmation.expected_revision < 0
    {
        return Err(LedgerError::Invalid("invalid work confirmation"));
    }
    let revision = confirmation
        .expected_revision
        .checked_add(1)
        .ok_or(LedgerError::Overflow)?;
    let earned = confirmation
        .units_per_hour
        .units()
        .checked_mul(i64::from(confirmation.hours))
        .ok_or(LedgerError::Overflow)?;
    let key = command_key(&headers)?;
    let payload = json!({"work_confirmation":confirmation});
    let (mut tx, prior) = ledger.start(key, &payload).await?;
    if let Some(value) = prior {
        return Ok(Json(value));
    }
    if confirmation.expected_revision == 0 {
        let inserted = sqlx::query(
            "INSERT INTO resident_work_terms(work_ref,resident,period,units_per_hour)
            SELECT $1,resident,$3::text::date,$4 FROM resident_enrollments WHERE resident=$2
            ON CONFLICT DO NOTHING",
        )
        .bind(confirmation.work_ref)
        .bind(confirmation.resident)
        .bind(&confirmation.period)
        .bind(confirmation.units_per_hour.units())
        .execute(&mut *tx)
        .await?
        .rows_affected();
        // Funded offers establish their immutable terms before the first hours entry.
        if inserted != 1
            && !sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM work_offers WHERE work_ref=$1)",
            )
            .bind(confirmation.work_ref)
            .fetch_one(&mut *tx)
            .await?
        {
            return Err(LedgerError::WorkConflict);
        }
    }
    sqlx::query("SELECT work_ref FROM resident_work_terms WHERE work_ref=$1 FOR UPDATE")
        .bind(confirmation.work_ref)
        .execute(&mut *tx)
        .await?;
    let offer: Option<(String, i32)> = sqlx::query_as(
        "SELECT o.state,o.max_hours FROM work_offer_positions o WHERE o.work_ref=$1",
    )
    .bind(confirmation.work_ref)
    .fetch_optional(&mut *tx)
    .await?;
    if offer.is_some_and(|(state, limit)| state != "accepted" || confirmation.hours > limit) {
        return Err(LedgerError::WorkConflict);
    }
    // One atomic insert. Concurrent corrections based on the same revision contend on the PK.
    let inserted = sqlx::query(
        "INSERT INTO resident_work_hours(work_ref,revision,hours,confirmation_ref)
        SELECT work_ref,$2,$3,$4 FROM effective_work_terms t
        WHERE work_ref=$1 AND resident=$5 AND period=$6::text::date AND units_per_hour=$7
          AND coalesce((SELECT max(revision) FROM resident_work_hours WHERE work_ref=t.work_ref),0)=$8
        ON CONFLICT DO NOTHING")
        .bind(confirmation.work_ref)
        .bind(revision)
        .bind(confirmation.hours)
        .bind(confirmation.confirmation_ref)
        .bind(confirmation.resident)
        .bind(&confirmation.period)
        .bind(confirmation.units_per_hour.units())
        .bind(confirmation.expected_revision)
        .execute(&mut *tx).await?.rows_affected();
    if inserted != 1 {
        return Err(LedgerError::WorkConflict);
    }
    Ok(Json(
        finish(
            tx,
            key,
            &payload,
            json!({"work_ref":confirmation.work_ref,"revision":revision,"earned":earned.to_string()}),
        )
        .await?,
    ))
}

#[derive(Template)]
#[template(path = "statement-access.html")]
struct Access<'a> {
    period: &'a str,
    message: &'a str,
}

pub(crate) async fn form() -> Response {
    page(
        StatusCode::OK,
        Access {
            period: &time::OffsetDateTime::now_utc().date().to_string(),
            message: "",
        },
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    period: String,
    key: String,
}

#[derive(Template)]
#[template(path = "daily-statement.html")]
struct Statement {
    personal: bool,
    period: String,
    resident: Uuid,
    needs: Vec<(String, String, i64)>,
    allocations: Vec<(String, i64)>,
    offers: Vec<crate::work_offers::OfferLine>,
    moved: Vec<(String, String)>,
    work: Vec<WorkPosition>,
    earnings: i128,
    provision: i128,
    paid: i128,
    receipts: Vec<(String, String, i64, bool)>,
}

pub(crate) async fn read(State(ledger): State<Ledger>, Form(request): Form<Request>) -> Response {
    if !valid_period(&request.period) {
        return page(
            StatusCode::BAD_REQUEST,
            Access {
                period: "",
                message: "Enter a valid date.",
            },
        );
    }
    match statement(&ledger, &request).await {
        Ok(view) => page(StatusCode::OK, view),
        Err(err) => {
            let (status, message) = match err {
                LedgerError::AccessDenied => (
                    StatusCode::FORBIDDEN,
                    "Access denied. Use a current daily statement key.",
                ),
                _ => (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "The statement is unavailable. Please try again.",
                ),
            };
            page(
                status,
                Access {
                    period: &request.period,
                    message,
                },
            )
        }
    }
}

async fn statement(ledger: &Ledger, request: &Request) -> Result<Statement, LedgerError> {
    validate_key(&request.key, "qp_")?;
    let mut tx = ledger.pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let (resident, personal): (Uuid, bool) = sqlx::query_as(
        "SELECT resident, scope='personal_statement' FROM current_resident_read_keys
        WHERE credential_hash=sha256(convert_to($1,'UTF8')) AND scope IN ('personal_statement','representative_statement')")
        .bind(&request.key)
        .fetch_optional(&mut *tx).await?.ok_or(LedgerError::AccessDenied)?;
    let period = &request.period;
    let needs = sqlx::query_as(
        "SELECT category, unit, quantity FROM needs
         WHERE resident_id=$1 AND period=$2::text::date ORDER BY category, unit",
    )
    .bind(resident)
    .bind(period)
    .fetch_all(&mut *tx)
    .await?;
    let allocations: Vec<(String, i64)> = sqlx::query_as(
        "SELECT category, amount FROM allocations
         WHERE resident_id=$1 AND period=$2::text::date ORDER BY category",
    )
    .bind(resident)
    .bind(period)
    .fetch_all(&mut *tx)
    .await?;
    let offers = sqlx::query_as(
        "SELECT o.*, s.start_hour, s.equipment_label, s.period::text || ' · ' || lpad(s.start_hour::text,2,'0') || ':00–'
         || lpad(s.end_hour::text,2,'0') || ':00 UTC' AS shift,
         (SELECT string_agg(lpad(x.start_hour::text,2,'0') || ':00–' || lpad(x.end_hour::text,2,'0') || ':00 UTC · ' || x.reason, '; ' ORDER BY x.start_hour,x.outage_ref)
          FROM open_equipment_outages x WHERE o.state IN ('offered','accepted') AND x.equipment_ref=s.equipment_ref AND x.period=s.period
          AND x.start_hour<s.end_hour AND x.end_hour>s.start_hour) AS current_outage,
         (SELECT string_agg(lpad(x.start_hour::text,2,'0') || ':00–' || lpad(x.end_hour::text,2,'0') || ':00 UTC · ' || x.reason, '; ' ORDER BY x.start_hour,x.outage_ref)
          FROM open_equipment_outages x WHERE o.state IN ('offered','accepted') AND x.equipment_ref=c.equipment_ref AND x.period=c.period
          AND x.start_hour<c.end_hour AND x.end_hour>c.start_hour) AS proposed_outage,
         c.generation AS proposal_generation,c.start_hour AS proposal_start,
         CASE WHEN c.generation IS NULL AND latest.generation IS NOT NULL
              THEN coalesce(latest.decision,'expired when work hours were recorded') END AS last_change,
         c.equipment_label AS proposal_equipment,c.reason AS proposal_reason,
         c.period::text || ' · ' || lpad(c.start_hour::text,2,'0') || ':00–' || lpad(c.end_hour::text,2,'0') || ':00 UTC' AS proposal_shift
         FROM work_offer_positions o LEFT JOIN pending_shift_changes c USING(work_ref)
         LEFT JOIN scheduled_work s USING(work_ref)
         LEFT JOIN LATERAL (SELECT sc.generation,d.decision FROM shift_changes sc
             LEFT JOIN shift_change_decisions d USING(work_ref,generation)
             WHERE sc.work_ref=o.work_ref ORDER BY sc.generation DESC LIMIT 1) latest ON true
         WHERE o.resident=$1 AND (coalesce(s.period,o.period)=$2::text::date OR c.period=$2::text::date) ORDER BY s.start_hour, o.work_ref",
    )
    .bind(resident)
    .bind(period)
    .fetch_all(&mut *tx)
    .await?;
    let moved: Vec<(String, String)> = sqlx::query_as(
        "SELECT o.description,s.period::text FROM scheduled_work s JOIN work_offers o USING(work_ref)
         JOIN resident_work_terms t USING(work_ref)
         WHERE t.resident=$1 AND s.period<>$2::text::date
           AND (t.period=$2::text::date OR EXISTS (SELECT 1 FROM shift_changes c
             JOIN shift_change_decisions d USING(work_ref,generation) WHERE c.work_ref=s.work_ref
             AND d.decision='accepted' AND c.target_period=$2::text::date))
         ORDER BY s.period,o.description,s.work_ref",
    )
    .bind(resident)
    .bind(period)
    .fetch_all(&mut *tx)
    .await?;
    let work: Vec<WorkPosition> = sqlx::query_as(
        "SELECT * FROM resident_work_positions WHERE resident=$1 AND period=$2::text::date ORDER BY work_ref")
        .bind(resident).bind(period).fetch_all(&mut *tx).await?;
    let earnings = work.iter().map(|w| i128::from(w.earned)).sum();
    // The second confirmation dates the receipt, independently of settlement and need period.
    let receipts = sqlx::query_as(
        "SELECT s.category,s.unit,r.quantity,delivery_attested(r.id)
        FROM reservations r JOIN resources s ON s.id=r.resource_id
        JOIN evidence_statements e ON e.reservation_id=r.id AND e.decision='confirm'
        JOIN evidence_principals p ON p.id=e.principal_id
        WHERE r.resident_id=$1 AND p.role IN ('custodian','recipient')
        GROUP BY r.id,s.category,s.unit
        HAVING count(DISTINCT p.role)=2 AND (max(e.created_at) AT TIME ZONE 'UTC')::date=$2::text::date
        ORDER BY s.category,s.unit,r.id")
        .bind(resident)
        .bind(period)
        .fetch_all(&mut *tx).await?;
    tx.commit().await?;
    Ok(Statement {
        personal,
        provision: allocations
            .iter()
            .map(|(_, amount)| i128::from(*amount))
            .sum(),
        paid: work.iter().map(|w| i128::from(w.paid)).sum(),
        period: period.clone(),
        resident,
        needs,
        allocations,
        work,
        offers,
        moved,
        earnings,
        receipts,
    })
}
