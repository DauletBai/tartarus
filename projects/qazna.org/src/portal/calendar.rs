//! Operator view of declared UTC capacity, bookings and equipment outages.
use super::{OperatorKey, page};
use crate::{api::constant_time_equal, ledger::Ledger, provisioning::valid_period};
use askama::Template;
use axum::{
    Extension, Form,
    extract::{Query, State},
    http::StatusCode,
    response::Response,
};
use serde::Deserialize;
use sqlx::types::Json;
use time::OffsetDateTime;
use uuid::Uuid;

const PAGE_SIZE: usize = 48;
const EXAMPLE_START: &str = "2026-12-04";

#[derive(Deserialize)]
pub(super) struct Selection {
    start: String,
    page: usize,
}

impl Selection {
    fn valid(&self) -> bool {
        valid_period(&self.start) && (1..=1_000_000).contains(&self.page)
    }
    fn offset(&self) -> i64 {
        ((self.page - 1) * PAGE_SIZE) as i64
    }
}

#[derive(Deserialize)]
pub(super) struct Request {
    key: String,
    start: String,
    page: usize,
}

#[derive(sqlx::FromRow)]
struct Resource {
    day: String,
    kind: String,
    resource_ref: Uuid,
    label: String,
    opens: i32,
    closes: i32,
    events: Json<Vec<Event>>,
}

#[derive(Deserialize)]
struct Event {
    starts: i32,
    ends: i32,
    status: String,
    detail: String,
    movable: Option<Uuid>,
}

impl Event {
    fn interval(&self) -> String {
        interval(self.starts, self.ends)
    }
}

pub(super) fn interval(start: i32, end: i32) -> String {
    format!("{start:02}:00–{end:02}:00")
}

impl Resource {
    fn window(&self) -> String {
        interval(self.opens, self.closes)
    }
    // Events arrive in start-hour order. Overlaps occupy a given hour only once.
    fn free(&self) -> Vec<String> {
        let mut next = self.opens;
        let mut free = Vec::new();
        for event in &self.events.0 {
            if next < event.starts {
                free.push(interval(next, event.starts));
            }
            next = next.max(event.ends);
        }
        if next < self.closes {
            free.push(interval(next, self.closes));
        }
        free
    }
}

struct Day {
    date: String,
    resources: Vec<Resource>,
}

#[derive(Template)]
#[template(path = "operator-calendar.html")]
struct Calendar {
    demo: bool,
    selection: Selection,
    loaded: bool,
    days: Vec<Day>,
    machines: std::collections::BTreeMap<Uuid, String>,
    more: bool,
    message: &'static str,
}

fn render(
    demo: bool,
    selection: Selection,
    resources: Option<Vec<Resource>>,
    status: StatusCode,
    message: &'static str,
) -> Response {
    let loaded = resources.is_some();
    let rows = resources.unwrap_or_default();
    let more = rows.len() > PAGE_SIZE;
    let machines = rows
        .iter()
        .take(PAGE_SIZE)
        .filter(|r| r.kind == "equipment")
        .map(|r| (r.resource_ref, r.label.clone()))
        .collect();
    let mut days: Vec<Day> = Vec::new();
    for resource in rows.into_iter().take(PAGE_SIZE) {
        if let Some(day) = days.last_mut().filter(|d| d.date == resource.day) {
            day.resources.push(resource);
        } else {
            days.push(Day {
                date: resource.day.clone(),
                resources: vec![resource],
            });
        }
    }
    page(
        status,
        Calendar {
            demo,
            selection,
            loaded,
            machines,
            days,
            more,
            message,
        },
    )
}

pub(super) async fn entry() -> Response {
    render(
        false,
        Selection {
            start: OffsetDateTime::now_utc().date().to_string(),
            page: 1,
        },
        None,
        StatusCode::OK,
        "",
    )
}

pub(super) async fn read(
    State(ledger): State<Ledger>,
    Extension(key): Extension<OperatorKey>,
    Form(request): Form<Request>,
) -> Response {
    let s = Selection {
        start: request.start,
        page: request.page,
    };
    if !constant_time_equal(key.0.as_bytes(), request.key.as_bytes()) {
        return render(
            false,
            s,
            None,
            StatusCode::FORBIDDEN,
            "An operator key is required.",
        );
    }
    if !s.valid() {
        return render(
            false,
            s,
            None,
            StatusCode::BAD_REQUEST,
            "Choose a valid start date and page.",
        );
    }
    match sqlx::query_as::<_, Resource>(include_str!("calendar.sql"))
        .bind(&s.start)
        .bind(PAGE_SIZE as i64 + 1)
        .bind(s.offset())
        .fetch_all(&ledger.pool)
        .await
    {
        Ok(rows) => render(false, s, Some(rows), StatusCode::OK, ""),
        Err(error) => {
            tracing::error!(%error, "calendar read failed");
            render(
                false,
                s,
                None,
                StatusCode::SERVICE_UNAVAILABLE,
                "The work calendar is unavailable.",
            )
        }
    }
}

#[derive(Deserialize)]
pub(super) struct DemoQuery {
    start: Option<String>,
    page: Option<usize>,
}

pub(super) async fn preview(Query(query): Query<DemoQuery>) -> Response {
    let s = Selection {
        start: query.start.unwrap_or_else(|| EXAMPLE_START.into()),
        page: query.page.unwrap_or(1),
    };
    if !s.valid() {
        return render(
            true,
            s,
            None,
            StatusCode::BAD_REQUEST,
            "Choose a valid start date and page.",
        );
    }
    let mut rows = Vec::new();
    for (day, earliest, status) in [
        (EXAMPLE_START, "2026-11-28", "Accepted"),
        ("2026-12-05", "2026-11-29", "Proposed"),
    ] {
        if s.page != 1 || !(earliest..=day).contains(&s.start.as_str()) {
            continue;
        }
        for (kind, label, id) in [
            ("equipment", "Mobile pump test bench", 1),
            ("specialist", "Pump technician", 2),
        ] {
            let mut events = vec![Event {
                starts: 8,
                ends: 14,
                status: status.into(),
                detail: "Service the irrigation pump".into(),
                movable: None,
            }];
            if kind == "equipment" && status == "Proposed" {
                events.push(Event {
                    starts: 12,
                    ends: 15,
                    status: "Outage".into(),
                    detail: "Pressure gauge inspection".into(),
                    movable: None,
                });
            }
            rows.push(Resource {
                day: day.into(),
                kind: kind.into(),
                resource_ref: Uuid::from_u128(id),
                label: label.into(),
                opens: 8,
                closes: 20,
                events: Json(events),
            });
        }
    }
    render(true, s, Some(rows), StatusCode::OK, "")
}
