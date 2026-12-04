//! Operator review of shift changes that still await the resident's decision.
use super::{
    OperatorKey,
    calendar::interval,
    page,
    shift_planner::{denied, notice},
};
use crate::{
    api::constant_time_equal,
    ledger::{Ledger, LedgerError},
    work_offers::{ShiftChange, record_shift_change},
};
use askama::Template;
use axum::{Extension, Form, extract::State, http::StatusCode, response::Response};
use serde::Deserialize;
use uuid::Uuid;

const PAGE_SIZE: usize = 24;

#[derive(sqlx::FromRow)]
struct Pending {
    work_ref: Uuid,
    generation: i64,
    description: String,
    specialist: String,
    agreed_day: String,
    agreed_start: i32,
    agreed_end: i32,
    agreed_equipment: String,
    proposed_day: String,
    proposed_start: i32,
    proposed_end: i32,
    proposed_equipment: String,
    reason: String,
}

impl Pending {
    fn agreed_interval(&self) -> String {
        interval(self.agreed_start, self.agreed_end)
    }
    fn proposed_interval(&self) -> String {
        interval(self.proposed_start, self.proposed_end)
    }
}

#[derive(Template)]
#[template(path = "pending-shifts.html")]
struct Queue {
    demo: bool,
    number: u32,
    rows: Option<Vec<Pending>>,
    more: bool,
}

pub(super) async fn entry() -> Response {
    page(
        StatusCode::OK,
        Queue {
            demo: false,
            number: 1,
            rows: None,
            more: false,
        },
    )
}

pub(super) async fn preview() -> Response {
    let sample = Pending {
        work_ref: Uuid::from_u128(3),
        generation: 1,
        description: "Service the irrigation pump".into(),
        specialist: "Pump technician".into(),
        agreed_day: "2026-12-04".into(),
        agreed_start: 8,
        agreed_end: 14,
        agreed_equipment: "Mobile pump test bench".into(),
        proposed_day: "2026-12-05".into(),
        proposed_start: 8,
        proposed_end: 14,
        proposed_equipment: "Mobile pump test bench".into(),
        reason: "Move inspection to the following day".into(),
    };
    page(
        StatusCode::OK,
        Queue {
            demo: true,
            number: 1,
            rows: Some(vec![sample]),
            more: false,
        },
    )
}

#[derive(Deserialize)]
pub(super) struct Request {
    key: String,
    page: u32,
}

pub(super) async fn read(
    State(ledger): State<Ledger>,
    Extension(token): Extension<OperatorKey>,
    Form(f): Form<Request>,
) -> Response {
    if !constant_time_equal(token.0.as_bytes(), f.key.as_bytes()) {
        return denied();
    }
    if f.page == 0 {
        return notice(
            StatusCode::BAD_REQUEST,
            "Invalid page",
            "Page numbers start at one.",
        );
    }
    let rows = sqlx::query_as::<_, Pending>(
        "SELECT p.work_ref,p.generation,o.description,r.label AS specialist,
                s.period::text AS agreed_day,s.start_hour AS agreed_start,s.end_hour AS agreed_end,
                coalesce(s.equipment_label,s.equipment_ref::text,'No equipment') AS agreed_equipment,
                p.period::text AS proposed_day,p.start_hour AS proposed_start,p.end_hour AS proposed_end,
                coalesce(p.equipment_label,p.equipment_ref::text,'No equipment') AS proposed_equipment,p.reason
         FROM pending_shift_changes p JOIN scheduled_work s USING(work_ref) JOIN work_offers o USING(work_ref)
         JOIN work_capacity_days r ON r.kind='specialist' AND r.resource_ref=p.resident AND r.period=p.period
         ORDER BY p.period,p.start_hour,p.work_ref LIMIT $1 OFFSET $2",
    )
        .bind(PAGE_SIZE as i64 + 1)
    .bind(i64::from(f.page - 1) * PAGE_SIZE as i64)
    .fetch_all(&ledger.pool)
    .await;
    match rows {
        Ok(mut rows) => {
            let more = rows.len() > PAGE_SIZE;
            rows.truncate(PAGE_SIZE);
            page(
                StatusCode::OK,
                Queue {
                    demo: false,
                    number: f.page,
                    rows: Some(rows),
                    more,
                },
            )
        }
        Err(err) => {
            tracing::error!(%err,"pending shift queue read failed");
            notice(
                StatusCode::SERVICE_UNAVAILABLE,
                "Pending changes unavailable",
                "Return to the calendar and try again.",
            )
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Withdrawal {
    key: String,
    work_ref: Uuid,
    generation: i64,
}

pub(super) async fn withdraw(
    State(ledger): State<Ledger>,
    Extension(token): Extension<OperatorKey>,
    Form(f): Form<Withdrawal>,
) -> Response {
    if !constant_time_equal(token.0.as_bytes(), f.key.as_bytes()) {
        return denied();
    }
    if f.generation < 1 {
        return notice(
            StatusCode::BAD_REQUEST,
            "Invalid proposal",
            "Choose a pending proposal from the calendar.",
        );
    }
    let key = format!("calendar-withdraw-{}-{}", f.work_ref, f.generation);
    match record_shift_change(
        &ledger,
        f.work_ref,
        &key,
        ShiftChange::Withdraw {
            generation: f.generation,
        },
    )
    .await
    {
        Ok(_) => notice(
            StatusCode::OK,
            "Proposal withdrawn",
            "The agreed shift and its pay reserve were retained. The alternative booking was released.",
        ),
        Err(
            LedgerError::ShiftChangeConflict
            | LedgerError::WorkConflict
            | LedgerError::IdempotencyConflict,
        ) => notice(
            StatusCode::CONFLICT,
            "Proposal no longer pending",
            "Refresh the pending list to see which proposals still await a decision.",
        ),
        Err(err) => {
            tracing::error!(%err,"calendar withdrawal failed");
            notice(
                StatusCode::SERVICE_UNAVAILABLE,
                "Withdrawal could not be confirmed",
                "Retry the same withdrawal or refresh the pending list.",
            )
        }
    }
}
