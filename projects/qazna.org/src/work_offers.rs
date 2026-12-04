//! Offers backed by existing treasury funds before a resident chooses work.
use crate::{
    api::command_key,
    domain::Amount,
    ledger::{Ledger, LedgerError, Tx, available, finish, lock_accounts},
    membership::validate_key,
    portal::page,
    provisioning::{valid_period, valid_text},
};
use askama::Template;
use axum::{
    Form, Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Offer {
    work_ref: Uuid,
    resident: Uuid,
    period: String,
    description: String,
    max_hours: i32,
    units_per_hour: Amount,
    #[serde(skip_serializing_if = "Option::is_none")]
    schedule: Option<Schedule>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Schedule {
    start_hour: i32,
    equipment_ref: Option<Uuid>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ResourceKind {
    Specialist,
    Equipment,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CapacityDay {
    kind: ResourceKind,
    resource_ref: Uuid,
    period: String,
    label: String,
    start_hour: i32,
    end_hour: i32,
}

pub(crate) async fn declare_capacity(
    State(ledger): State<Ledger>,
    headers: HeaderMap,
    Json(day): Json<CapacityDay>,
) -> Result<Json<Value>, LedgerError> {
    if day.resource_ref.is_nil()
        || !valid_period(&day.period)
        || !valid_text(&day.label, 120)
        || day.start_hour < 0
        || day.end_hour > 24
        || day.start_hour >= day.end_hour
    {
        return Err(LedgerError::Invalid(
            "a dated resource and a valid UTC hour range are required",
        ));
    }
    let key = command_key(&headers)?;
    let payload = json!({"work_capacity_day":day});
    let (mut tx, replay) = ledger.start(key, &payload).await?;
    if let Some(result) = replay {
        return Ok(Json(result));
    }
    let kind = match day.kind {
        ResourceKind::Specialist => "specialist",
        ResourceKind::Equipment => "equipment",
    };
    let inserted = sqlx::query(
        "INSERT INTO work_capacity_days(kind,resource_ref,period,label,start_hour,end_hour)
         SELECT $1,$2,$3::text::date,$4,$5,$6
         WHERE $1='equipment' OR EXISTS (SELECT 1 FROM resident_enrollments WHERE resident=$2)
         ON CONFLICT DO NOTHING",
    )
    .bind(kind)
    .bind(day.resource_ref)
    .bind(&day.period)
    .bind(&day.label)
    .bind(day.start_hour)
    .bind(day.end_hour)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if inserted == 0 {
        return Err(LedgerError::CapacityDayConflict);
    }
    Ok(Json(
        finish(
            tx,
            key,
            &payload,
            json!({"resource_ref":day.resource_ref,"period":day.period}),
        )
        .await?,
    ))
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Outage {
    Report {
        equipment_ref: Uuid,
        period: String,
        start_hour: i32,
        end_hour: i32,
        reason: String,
    },
    Restore {
        reason: String,
    },
}

pub(crate) async fn equipment_outage(
    State(ledger): State<Ledger>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(command): Json<Outage>,
) -> Result<Json<Value>, LedgerError> {
    if id.is_nil() {
        return Err(LedgerError::Invalid("an outage reference is required"));
    }
    let key = command_key(&headers)?;
    let payload = json!({"equipment_outage":command,"outage_ref":id});
    let (mut tx, replay) = ledger.start(key, &payload).await?;
    if let Some(result) = replay {
        return Ok(Json(result));
    }
    let result = match command {
        Outage::Report {
            equipment_ref,
            period,
            start_hour,
            end_hour,
            reason,
        } => {
            if equipment_ref.is_nil()
                || !valid_period(&period)
                || !valid_text(&reason, 500)
                || start_hour < 0
                || end_hour > 24
                || start_hour >= end_hour
            {
                return Err(LedgerError::Invalid(
                    "a machine, UTC date, valid hour range and reason are required",
                ));
            }
            let inserted = sqlx::query("INSERT INTO equipment_outages(outage_ref,equipment_ref,period,start_hour,end_hour,reason)
                VALUES ($1,$2,$3::text::date,$4,$5,$6) ON CONFLICT DO NOTHING")
                .bind(id).bind(equipment_ref).bind(&period).bind(start_hour).bind(end_hour).bind(reason)
                .execute(&mut *tx).await.map_err(calendar_error)?.rows_affected();
            if inserted == 0 {
                return Err(LedgerError::OutageConflict);
            }
            let jobs: Vec<Uuid> = sqlx::query_scalar("SELECT DISTINCT h.work_ref FROM work_calendar_holds h JOIN work_offer_positions p USING(work_ref)
                WHERE h.equipment_ref=$1 AND h.period=$2::text::date AND h.start_hour<$4 AND h.end_hour>$3
                AND p.state IN ('offered','accepted') ORDER BY h.work_ref")
                .bind(equipment_ref).bind(&period).bind(start_hour).bind(end_hour).fetch_all(&mut *tx).await?;
            json!({"outage_ref":id,"state":"reported","affected_at_report":jobs})
        }
        Outage::Restore { reason } => {
            if !valid_text(&reason, 500) {
                return Err(LedgerError::Invalid("a restoration reason is required"));
            }
            let inserted = sqlx::query(
                "INSERT INTO equipment_restorations SELECT outage_ref,$2 FROM equipment_outages
                WHERE outage_ref=$1 ON CONFLICT DO NOTHING",
            )
            .bind(id)
            .bind(reason)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if inserted == 0 {
                return Err(LedgerError::OutageConflict);
            }
            json!({"outage_ref":id,"state":"restored"})
        }
    };
    Ok(Json(finish(tx, key, &payload, result).await?))
}

pub(crate) async fn outage_history(
    State(ledger): State<Ledger>,
    Path((equipment, period)): Path<(Uuid, String)>,
) -> Result<Json<Value>, LedgerError> {
    if !valid_period(&period) {
        return Err(LedgerError::Invalid("a valid UTC date is required"));
    }
    let rows: Vec<Value> = sqlx::query_scalar("SELECT jsonb_build_object('outage_ref',o.outage_ref,'start_hour',o.start_hour,
        'end_hour',o.end_hour,'reason',o.reason,'restoration_reason',r.reason)
        FROM equipment_outages o LEFT JOIN equipment_restorations r USING(outage_ref)
        WHERE o.equipment_ref=$1 AND o.period=$2::text::date ORDER BY o.start_hour,o.end_hour,o.outage_ref")
        .bind(equipment).bind(&period).fetch_all(&ledger.pool).await?;
    Ok(Json(
        json!({"equipment_ref":equipment,"period":period,"outages":rows}),
    ))
}

pub(crate) async fn create(
    State(ledger): State<Ledger>,
    headers: HeaderMap,
    Json(offer): Json<Offer>,
) -> Result<Json<Value>, LedgerError> {
    if offer.work_ref.is_nil()
        || offer.resident.is_nil()
        || !valid_period(&offer.period)
        || !valid_text(&offer.description, 500)
        || !(1..=24).contains(&offer.max_hours)
    {
        return Err(LedgerError::Invalid(
            "assignment, resident, date, description and 1 to 24 hours required",
        ));
    }
    if let Some(schedule) = &offer.schedule
        && (!(0..=24 - offer.max_hours).contains(&schedule.start_hour)
            || schedule.equipment_ref.is_some_and(|id| id.is_nil()))
    {
        return Err(LedgerError::Invalid(
            "the scheduled shift must fit within one UTC date",
        ));
    }
    let budget = offer
        .units_per_hour
        .units()
        .checked_mul(i64::from(offer.max_hours))
        .ok_or(LedgerError::Overflow)?;
    let key = command_key(&headers)?;
    let payload = json!({"work_offer":offer});
    let (mut tx, replay) = ledger.start(key, &payload).await?;
    if let Some(result) = replay {
        return Ok(Json(result));
    }
    let inserted = sqlx::query(
        "INSERT INTO resident_work_terms(work_ref,resident,period,units_per_hour)
         SELECT $1,resident,$3::text::date,$4 FROM resident_enrollments
         WHERE resident=$2 ON CONFLICT DO NOTHING",
    )
    .bind(offer.work_ref)
    .bind(offer.resident)
    .bind(&offer.period)
    .bind(offer.units_per_hour.units())
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if inserted == 0 {
        return Err(LedgerError::WorkConflict);
    }
    let treasury: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE kind='treasury'")
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(LedgerError::NotFound)?;
    lock_accounts(&mut tx, &[treasury]).await?;
    if available(&mut tx, treasury).await? < budget {
        return Err(LedgerError::InsufficientFunds);
    }
    sqlx::query(
        "INSERT INTO work_offers(work_ref,treasury,description,max_hours) VALUES ($1,$2,$3,$4)",
    )
    .bind(offer.work_ref)
    .bind(treasury)
    .bind(&offer.description)
    .bind(offer.max_hours)
    .execute(&mut *tx)
    .await?;
    if let Some(schedule) = &offer.schedule {
        sqlx::query(
            "INSERT INTO work_offer_schedules(work_ref,start_hour,equipment_ref) VALUES ($1,$2,$3)",
        )
        .bind(offer.work_ref)
        .bind(schedule.start_hour)
        .bind(schedule.equipment_ref)
        .execute(&mut *tx)
        .await
        .map_err(calendar_error)?;
    }
    Ok(Json(
        finish(
            tx,
            key,
            &payload,
            json!({"work_ref":offer.work_ref,"state":"offered","reserved":budget.to_string()}),
        )
        .await?,
    ))
}

fn calendar_error(error: sqlx::Error) -> LedgerError {
    match error.as_database_error().and_then(|e| e.code()).as_deref() {
        Some("QW001") => LedgerError::SpecialistUnavailable,
        Some("QW002") => LedgerError::EquipmentUnavailable,
        Some("QW003") => LedgerError::WorkConflict,
        Some("QW005") => LedgerError::OutageConflict,
        Some("QW006") => LedgerError::EquipmentOutage,
        Some("QW004") => LedgerError::ShiftChangeConflict,
        _ => LedgerError::Database(error),
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum ShiftChange {
    Propose {
        expected_generation: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        target_period: Option<String>,
        start_hour: i32,
        equipment_ref: Option<Uuid>,
        reason: String,
    },
    Withdraw {
        generation: i64,
    },
}

pub(crate) async fn change_shift(
    State(ledger): State<Ledger>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(change): Json<ShiftChange>,
) -> Result<Json<Value>, LedgerError> {
    Ok(Json(
        record_shift_change(&ledger, id, command_key(&headers)?, change).await?,
    ))
}

pub(crate) async fn record_shift_change(
    ledger: &Ledger,
    id: Uuid,
    key: &str,
    change: ShiftChange,
) -> Result<Value, LedgerError> {
    let payload = json!({"shift_change":change,"work_ref":id});
    let (mut tx, replay) = ledger.start(key, &payload).await?;
    if let Some(result) = replay {
        return Ok(result);
    }
    lock_offer(&mut tx, id).await?;
    let (generation, state) = match change {
        ShiftChange::Propose {
            expected_generation,
            target_period,
            start_hour,
            equipment_ref,
            reason,
        } => {
            if target_period
                .as_deref()
                .is_some_and(|day| !valid_period(day))
                || expected_generation < 0
                || !(0..24).contains(&start_hour)
                || !valid_text(&reason, 500)
                || equipment_ref.is_some_and(|id| id.is_nil())
            {
                return Err(LedgerError::Invalid("invalid shift change terms"));
            }
            let generation = expected_generation
                .checked_add(1)
                .ok_or(LedgerError::Overflow)?;
            // Only an existing scheduled assignment can be moved.
            let written = sqlx::query(
                "INSERT INTO shift_changes(work_ref,generation,start_hour,equipment_ref,reason,target_period)
                 SELECT work_ref,$2,$3,$4,$5,$6::text::date FROM work_offer_schedules WHERE work_ref=$1",
            )
            .bind(id)
            .bind(generation)
            .bind(start_hour)
            .bind(equipment_ref)
            .bind(reason)
            .bind(target_period)
            .execute(&mut *tx)
            .await
            .map_err(calendar_error)?
            .rows_affected();
            if written == 0 {
                return Err(LedgerError::ShiftChangeConflict);
            }
            (generation, "pending")
        }
        ShiftChange::Withdraw { generation } => {
            decide_shift(&mut tx, id, generation, "withdrawn").await?;
            (generation, "withdrawn")
        }
    };
    finish(
        tx,
        key,
        &payload,
        json!({"work_ref":id,"generation":generation,"state":state}),
    )
    .await
}

async fn decide_shift(
    tx: &mut Tx<'_>,
    id: Uuid,
    generation: i64,
    decision: &str,
) -> Result<(), LedgerError> {
    sqlx::query(
        "INSERT INTO shift_change_decisions(work_ref,generation,decision) VALUES ($1,$2,$3)",
    )
    .bind(id)
    .bind(generation)
    .bind(decision)
    .execute(&mut **tx)
    .await
    .map_err(calendar_error)?;
    Ok(())
}

async fn lock_offer(tx: &mut Tx<'_>, id: Uuid) -> Result<(), LedgerError> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT t.work_ref FROM resident_work_terms t JOIN work_offers o USING(work_ref)
         WHERE t.work_ref=$1 FOR UPDATE OF t",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(LedgerError::WorkConflict)?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Resolution {
    Withdraw,
    Close,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Resolve {
    action: Resolution,
}

pub(crate) async fn resolve(
    State(ledger): State<Ledger>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<Resolve>,
) -> Result<Json<Value>, LedgerError> {
    let key = command_key(&headers)?;
    let payload = json!({"work_offer_resolution":request,"work_ref":id});
    let (mut tx, replay) = ledger.start(key, &payload).await?;
    if let Some(result) = replay {
        return Ok(Json(result));
    }
    lock_offer(&mut tx, id).await?;
    let (sql, state) = match request.action {
        Resolution::Withdraw => (
            "INSERT INTO work_offer_decisions SELECT work_ref,'withdrawn' FROM work_offer_positions WHERE work_ref=$1 AND state='offered'",
            "withdrawn",
        ),
        Resolution::Close => (
            "INSERT INTO work_offer_closures SELECT o.work_ref FROM work_offer_positions o JOIN resident_work_positions p USING(work_ref) WHERE o.work_ref=$1 AND o.state='accepted' AND p.earned=p.paid",
            "closed",
        ),
    };
    if sqlx::query(sql)
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected()
        != 1
    {
        return Err(LedgerError::WorkConflict);
    }
    Ok(Json(
        finish(tx, key, &payload, json!({"work_ref":id,"state":state})).await?,
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Choice {
    Accept,
    Decline,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Decision {
    work_ref: Uuid,
    key: String,
    decision: Choice,
    generation: Option<i64>,
}

#[derive(Template)]
#[template(path = "work-decision.html")]
struct DecisionPage<'a> {
    message: &'a str,
}

pub(crate) async fn decide(
    State(ledger): State<Ledger>,
    Form(request): Form<Decision>,
) -> Response {
    let (status, message) = match record_choice(&ledger, request).await {
        Ok("shift_accepted") => (
            StatusCode::OK,
            "Your shift has moved. The new time and equipment are booked. Your agreed pay is unchanged.",
        ),
        Ok("shift_declined") => (
            StatusCode::OK,
            "You kept your current shift. The proposed time and equipment have been released.",
        ),
        Err(LedgerError::EquipmentOutage) => (
            StatusCode::CONFLICT,
            "Equipment is unavailable during this shift. Reopen your statement for the current schedule.",
        ),
        Err(LedgerError::ShiftChangeConflict) => (
            StatusCode::CONFLICT,
            "This proposal is no longer open. Reopen your daily statement for the current schedule.",
        ),
        Ok("accepted") => (StatusCode::OK, "You accepted the funded offer."),
        Ok(_) => (
            StatusCode::OK,
            "You declined the offer. The treasury released its reserve.",
        ),
        Err(LedgerError::AccessDenied) => (
            StatusCode::FORBIDDEN,
            "This decision requires the resident’s current work decision key.",
        ),
        Err(LedgerError::WorkConflict | LedgerError::IdempotencyConflict) => (
            StatusCode::CONFLICT,
            "This offer is no longer open. Reopen your daily statement to see its status.",
        ),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            "The service could not record the decision. Please try again.",
        ),
    };
    page(status, DecisionPage { message })
}

async fn record_choice(ledger: &Ledger, request: Decision) -> Result<&'static str, LedgerError> {
    validate_key(&request.key, "qp_")?;
    let lookup = "SELECT resident FROM current_resident_read_keys WHERE scope='work_decision' AND credential_hash=sha256(convert_to($1,'UTF8'))";
    let resident: Uuid = sqlx::query_scalar(lookup)
        .bind(&request.key)
        .fetch_optional(&ledger.pool)
        .await?
        .ok_or(LedgerError::AccessDenied)?;
    let state = match request.decision {
        Choice::Accept => "accepted",
        Choice::Decline => "declined",
    };
    let (key, payload, response) = if let Some(generation) = request.generation {
        (
            format!("shift:{resident}:{}:{generation}:{state}", request.work_ref),
            json!({"shift_choice":state,"generation":generation,"work_ref":request.work_ref,"resident":resident}),
            if state == "accepted" {
                "shift_accepted"
            } else {
                "shift_declined"
            },
        )
    } else {
        (
            format!("offer:{resident}:{}:{state}", request.work_ref),
            json!({"resident_offer_choice":state,"resident":resident,"work_ref":request.work_ref}),
            state,
        )
    };
    let (mut tx, replay) = ledger.start(&key, &payload).await?;
    // Serialize with registrar key replacement, then recheck even on retries.
    sqlx::query("SELECT resident FROM resident_enrollments WHERE resident=$1 FOR UPDATE")
        .bind(resident)
        .execute(&mut *tx)
        .await?;
    if sqlx::query_scalar::<_, Uuid>(lookup)
        .bind(&request.key)
        .fetch_optional(&mut *tx)
        .await?
        != Some(resident)
    {
        return Err(LedgerError::AccessDenied);
    }
    if replay.is_some() {
        return Ok(response);
    }
    let owns: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM resident_work_terms WHERE work_ref=$1 AND resident=$2)",
    )
    .bind(request.work_ref)
    .bind(resident)
    .fetch_one(&mut *tx)
    .await?;
    if !owns {
        return Err(LedgerError::AccessDenied);
    }
    lock_offer(&mut tx, request.work_ref).await?;
    if let Some(generation) = request.generation {
        decide_shift(&mut tx, request.work_ref, generation, state).await?;
    } else {
        let inserted = sqlx::query(
            "INSERT INTO work_offer_decisions SELECT work_ref,$2 FROM work_offer_positions
         WHERE work_ref=$1 AND state='offered'",
        )
        .bind(request.work_ref)
        .bind(state)
        .execute(&mut *tx)
        .await
        .map_err(calendar_error)?
        .rows_affected();
        if inserted != 1 {
            return Err(LedgerError::WorkConflict);
        }
    }
    finish(tx, &key, &payload, json!({"state":state})).await?;
    Ok(response)
}

#[derive(sqlx::FromRow)]
pub(crate) struct OfferLine {
    pub work_ref: Uuid,
    pub description: String,
    pub max_hours: i32,
    pub units_per_hour: i64,
    pub budget: i64,
    pub remaining: i64,
    pub shift: Option<String>,
    pub start_hour: Option<i32>,
    pub equipment_label: Option<String>,
    pub current_outage: Option<String>,
    pub proposed_outage: Option<String>,
    pub proposal_generation: Option<i64>,
    pub last_change: Option<String>,
    pub proposal_start: Option<i32>,
    pub proposal_shift: Option<String>,
    pub proposal_equipment: Option<String>,
    pub proposal_reason: Option<String>,
    pub state: String,
}
