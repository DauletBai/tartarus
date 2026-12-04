//! Find a full shift for an assignment, then record an operator-confirmed proposal.
use super::{OperatorKey, page};
use crate::{
    api::constant_time_equal,
    ledger::{Ledger, LedgerError},
    provisioning::valid_period,
    work_offers::{ShiftChange, record_shift_change},
};
use askama::Template;
use axum::{Extension, Form, extract::State, http::StatusCode, response::Response};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub(super) struct Search {
    key: String,
    work_ref: Uuid,
    day: String,
    machine: Option<String>,
}

#[derive(sqlx::FromRow)]
struct Availability {
    description: String,
    current_day: String,
    current_start: i32,
    current_machine: String,
    duration: i32,
    generation: i64,
    machine: Option<Uuid>,
    machine_label: String,
    specialist_label: Option<String>,
    starts: Vec<i32>,
}

impl Availability {
    fn interval(&self, start: &i32) -> String {
        super::calendar::interval(*start, start + self.duration)
    }
}

#[derive(Template)]
#[template(path = "shift-options.html")]
struct Options {
    work: Uuid,
    day: String,
    availability: Availability,
    request_id: Uuid,
}

#[derive(Template)]
#[template(path = "shift-result.html")]
struct Notice {
    heading: &'static str,
    message: &'static str,
}

pub(super) fn notice(status: StatusCode, heading: &'static str, message: &'static str) -> Response {
    page(status, Notice { heading, message })
}

pub(super) fn denied() -> Response {
    notice(
        StatusCode::FORBIDDEN,
        "Operator access required",
        "Enter the installation operator key in the calendar.",
    )
}

fn equipment(value: Option<&str>) -> Result<Option<Uuid>, ()> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| ())
}

pub(super) async fn search(
    State(ledger): State<Ledger>,
    Extension(token): Extension<OperatorKey>,
    Form(f): Form<Search>,
) -> Response {
    if !constant_time_equal(token.0.as_bytes(), f.key.as_bytes()) {
        return denied();
    }
    let Ok(machine) = equipment(f.machine.as_deref()) else {
        return notice(
            StatusCode::BAD_REQUEST,
            "Invalid equipment ID",
            "Choose an equipment ID from the calendar or leave the field empty to keep the current assignment.",
        );
    };
    if !valid_period(&f.day) {
        return notice(
            StatusCode::BAD_REQUEST,
            "Invalid date",
            "Choose a valid UTC date.",
        );
    }
    let result = sqlx::query_as::<_, Availability>(include_str!("shift_slots.sql"))
        .bind(f.work_ref)
        .bind(&f.day)
        .bind(machine)
        .fetch_optional(&ledger.pool)
        .await;
    match result {
        Ok(Some(availability)) => page(
            StatusCode::OK,
            Options {
                work: f.work_ref,
                day: f.day,
                availability,
                request_id: Uuid::new_v4(),
            },
        ),
        Ok(None) => notice(
            StatusCode::CONFLICT,
            "Shift unavailable",
            "Choose an accepted shift with no recorded hours or pending proposal.",
        ),
        Err(err) => {
            tracing::error!(%err, "shift availability read failed");
            notice(
                StatusCode::SERVICE_UNAVAILABLE,
                "Calendar unavailable",
                "Please try again.",
            )
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Proposal {
    key: String,
    request_id: Uuid,
    work_ref: Uuid,
    generation: i64,
    day: String,
    start: i32,
    machine: Option<Uuid>,
    reason: String,
}

pub(super) async fn propose(
    State(ledger): State<Ledger>,
    Extension(token): Extension<OperatorKey>,
    Form(f): Form<Proposal>,
) -> Response {
    if !constant_time_equal(token.0.as_bytes(), f.key.as_bytes()) {
        return denied();
    }
    let command = ShiftChange::Propose {
        expected_generation: f.generation,
        target_period: Some(f.day),
        start_hour: f.start,
        equipment_ref: f.machine,
        reason: f.reason,
    };
    match record_shift_change(
        &ledger,
        f.work_ref,
        &format!("calendar-{}", f.request_id),
        command,
    )
    .await
    {
        Ok(_) => notice(
            StatusCode::OK,
            "Proposal recorded",
            "The resident can review the proposed shift in their daily statement. Check the calendar for its current status.",
        ),
        Err(LedgerError::Invalid(_)) => notice(
            StatusCode::BAD_REQUEST,
            "Invalid proposal",
            "Check the date, start hour and reason (1–500 characters).",
        ),
        Err(
            LedgerError::ShiftChangeConflict
            | LedgerError::WorkConflict
            | LedgerError::IdempotencyConflict,
        ) => notice(
            StatusCode::CONFLICT,
            "Proposal has changed",
            "Refresh the calendar and check the current shift before preparing a new proposal.",
        ),
        Err(
            LedgerError::EquipmentOutage
            | LedgerError::SpecialistUnavailable
            | LedgerError::EquipmentUnavailable,
        ) => notice(
            StatusCode::CONFLICT,
            "Time no longer available",
            "Return to the calendar and search again for a common free interval.",
        ),
        Err(err) => {
            tracing::error!(%err, "calendar proposal failed");
            notice(
                StatusCode::SERVICE_UNAVAILABLE,
                "Proposal could not be confirmed",
                "Retry the same submission or check the calendar.",
            )
        }
    }
}
