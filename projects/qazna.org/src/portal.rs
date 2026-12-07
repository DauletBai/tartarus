//! Server-rendered treasury entry and read-only access for observers and residents.
use crate::{api::constant_time_equal, ledger::Ledger};
use askama::Template;
use axum::{
    Extension, Form, Router,
    extract::{OriginalUri, Query, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

mod calendar;
mod demo;
mod national;
mod pending_shifts;
mod shift_planner;
pub use demo::admin_preview;

pub(crate) fn current_year() -> i32 {
    time::OffsetDateTime::now_utc().year()
}

#[derive(Template)]
#[template(path = "home.html")]
struct Home;

#[derive(Template)]
#[template(path = "access.html")]
struct Access {
    resident_access: bool,
    enabled: bool,
    message: &'static str,
}

#[derive(Template)]
#[template(path = "snapshot.html")]
struct Snapshot {
    demo: bool,
    observed_at: String,
    checks_passed: bool,
    unbalanced: String,
    disputes: String,
}

// Observer configuration is independent of resident read keys held in PostgreSQL.
#[derive(Clone)]
struct ObserverKey(Option<String>);

#[derive(Clone)]
struct OperatorKey(String);

pub(crate) fn routes(observer: Option<String>, operator: String) -> Router<Ledger> {
    let enabled = observer.is_some();
    public_routes()
        .route(
            "/operator/calendar",
            get(calendar::entry).post(calendar::read),
        )
        .route(
            "/operator/calendar/pending",
            get(pending_shifts::entry).post(pending_shifts::read),
        )
        .route(
            "/operator/calendar/withdraw",
            post(pending_shifts::withdraw),
        )
        .route("/operator/calendar/slots", post(shift_planner::search))
        .route("/operator/calendar/proposals", post(shift_planner::propose))
        .layer(Extension(OperatorKey(operator)))
        .route(
            "/sign-in",
            get(move || async move { access(enabled, true) }).post(observe),
        )
        .route(
            "/resident/standing",
            get(|| async { resident_access(StatusCode::OK, "") }).post(standing),
        )
        .route(
            "/resident/work-offers/decision",
            post(crate::work_offers::decide),
        )
        .route(
            "/resident/statement",
            get(crate::resident_statement::form).post(crate::resident_statement::read),
        )
        .layer(Extension(ObserverKey(observer)))
        .layer(middleware::from_fn(portal_headers))
}

/// Public demonstrator without a database, credentials or ledger endpoints.
pub fn preview() -> Router {
    public_routes()
        .route("/sign-in", get(|| async { access(false, false) }))
        .layer(middleware::from_fn(portal_headers))
}

pub fn household_trial(pool: sqlx::PgPool) -> Router {
    public_routes()
        .route(
            "/sign-in",
            get(|| async { page(StatusCode::OK, crate::household::Access) }),
        )
        .route("/household", post(crate::household::statement))
        .layer(Extension(pool))
        .layer(middleware::from_fn(portal_headers))
}

fn access(enabled: bool, resident_access: bool) -> Response {
    page(
        StatusCode::OK,
        Access {
            enabled,
            resident_access,
            message: "",
        },
    )
}

fn public_routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/", get(|| async { page(StatusCode::OK, Home) }))
        .route("/study", get(study))
        .route("/resident-example", get(resident_example))
        .route("/community-mandate", get(community_mandate))
        .route(
            "/portal.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css")],
                    include_str!("../assets/portal/portal.css"),
                )
            }),
        )
        .route(
            "/favicon.ico",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "image/x-icon")],
                    include_bytes!("../assets/brand/favicon.ico").as_slice(),
                )
            }),
        )
        .route(
            "/brand/favicon-32.png",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "image/png")],
                    include_bytes!("../assets/brand/favicon-32.png").as_slice(),
                )
            }),
        )
        .route(
            "/apple-touch-icon.png",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "image/png")],
                    include_bytes!("../assets/brand/apple-touch-icon.png").as_slice(),
                )
            }),
        )
        .route(
            "/brand/qazna.svg",
            get(|| async { svg(include_str!("../assets/brand/qazna.svg")) }),
        )
        .route(
            "/brand/favicon.svg",
            get(|| async { svg(include_str!("../assets/brand/favicon.svg")) }),
        )
}

fn svg(body: &'static str) -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "image/svg+xml")], body)
}

async fn portal_headers(request: axum::extract::Request, next: Next) -> Response {
    // Only the canonical SVG needs its own embedded stylesheet.
    let path = request.uri().path();
    let cache = match path {
        "/favicon.ico"
        | "/brand/favicon-32.png"
        | "/brand/favicon.svg"
        | "/apple-touch-icon.png" => "public, max-age=86400",
        _ => "no-store",
    };
    let policy = match path {
        "/brand/qazna.svg" | "/brand/favicon.svg" => {
            "default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'"
        }
        _ => {
            "default-src 'none'; img-src 'self'; style-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'"
        }
    };
    let mut response = next.run(request).await;
    let h = response.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(policy),
    );
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response
}

pub(crate) fn page(status: StatusCode, template: impl Template) -> Response {
    match template.render() {
        Ok(html) => (status, Html(html)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[derive(Deserialize)]
struct KeyForm {
    key: String,
}

#[derive(Template)]
#[template(path = "resident-access.html")]
struct ResidentAccess {
    message: &'static str,
}

fn resident_access(status: StatusCode, message: &'static str) -> Response {
    page(status, ResidentAccess { message })
}

#[derive(Template)]
#[template(path = "standing.html")]
struct StandingPage {
    record: crate::membership::Standing,
}

async fn standing(State(ledger): State<Ledger>, Form(form): Form<KeyForm>) -> Response {
    match crate::membership::read_standing(&ledger, &form.key).await {
        Ok(record) => page(StatusCode::OK, StandingPage { record }),
        Err(crate::ledger::LedgerError::AccessDenied) => resident_access(
            StatusCode::FORBIDDEN,
            "Access denied. Check your key or contact your registrar.",
        ),
        Err(_) => resident_access(
            StatusCode::SERVICE_UNAVAILABLE,
            "The record is unavailable. Please try again.",
        ),
    }
}

async fn observe(
    Extension(observer): Extension<ObserverKey>,
    State(ledger): State<Ledger>,
    Form(form): Form<KeyForm>,
) -> Response {
    let Some(expected) = observer.0 else {
        return page(
            StatusCode::SERVICE_UNAVAILABLE,
            Access {
                resident_access: true,
                enabled: false,
                message: "",
            },
        );
    };
    if !constant_time_equal(form.key.as_bytes(), expected.as_bytes()) {
        return page(
            StatusCode::UNAUTHORIZED,
            Access {
                resident_access: true,
                enabled: true,
                message: "Access denied. Check your observer key.",
            },
        );
    }
    let Ok(status) = ledger.system_status().await else {
        return page(
            StatusCode::SERVICE_UNAVAILABLE,
            Access {
                resident_access: true,
                enabled: true,
                message: "The snapshot is unavailable. Please try again.",
            },
        );
    };
    // Read the same transaction-consistent snapshot as the authenticated API.
    let snapshot = (|| {
        Some(Snapshot {
            demo: false,
            observed_at: status["observed_at"].as_str()?.into(),
            checks_passed: status["invariants_passed"].as_bool()?,
            unbalanced: status["invariants"]["unbalanced_transactions"]
                .as_str()?
                .into(),
            disputes: status["physical_evidence"]["disputes"].as_str()?.into(),
        })
    })();
    match snapshot {
        Some(view) => page(StatusCode::OK, view),
        None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

const OPTIONS: [(&str, &str); 4] = [
    ("normal", "Reference harvest"),
    ("dry_year_three", "Drought in year three"),
    ("half_spare_power", "Half the spare electricity"),
    (
        "stop_building_after_four_years",
        "Stop construction after year four",
    ),
];

#[derive(Deserialize)]
struct StudyData {
    cases: BTreeMap<String, Case>,
}

#[derive(Deserialize)]
struct Case {
    five_year_additional_edible_t: f64,
    household_delivery: Vec<Delivery>,
}

#[derive(Deserialize)]
struct Delivery {
    loss_pct: u8,
    delivered_t: f64,
    kg_per_person: f64,
    lowest_fifth_t: f64,
}

#[derive(Deserialize)]
struct Selection {
    scenario: Option<String>,
    loss: Option<u8>,
}

#[derive(Template)]
#[template(path = "study.html")]
struct Study<'a> {
    demo: bool,
    options: &'a [(&'a str, &'a str)],
    scenario: &'a str,
    preserved: f64,
    delivery: &'a Delivery,
    deliveries: &'a [Delivery],
}

async fn study(OriginalUri(uri): OriginalUri, Query(query): Query<Selection>) -> Response {
    static DATA: OnceLock<StudyData> = OnceLock::new();
    let data = DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../research/kazakhstan-strategy.json"))
            .expect("published Kazakhstan strategy must match the study schema")
    });
    let scenario = query.scenario.as_deref().unwrap_or("normal");
    let Some(case) = data.cases.get(scenario) else {
        return (StatusCode::BAD_REQUEST, "Unknown production scenario.").into_response();
    };
    let Some(delivery) = case
        .household_delivery
        .iter()
        .find(|d| d.loss_pct == query.loss.unwrap_or(0))
    else {
        return (
            StatusCode::BAD_REQUEST,
            "Choose an available delivery loss.",
        )
            .into_response();
    };
    page(
        StatusCode::OK,
        Study {
            demo: uri.path().starts_with("/demo/"),
            options: &OPTIONS,
            scenario,
            preserved: case.five_year_additional_edible_t,
            delivery,
            deliveries: &case.household_delivery,
        },
    )
}

const PROFILES: [(&str, &str); 4] = [
    ("engineer", "Engineer"),
    ("operator", "Operator"),
    ("learner", "Learner"),
    ("resident", "Resident without a work assignment"),
];

#[derive(Deserialize)]
struct ResidentAmounts {
    need: u32,
    base: u32,
    pending: u32,
    paid: u32,
    award: u32,
}

#[derive(Deserialize)]
struct ContributionCase {
    key: String,
    label: String,
    treasury: u32,
    capacity: u32,
    required: u32,
    project_budget: Option<u32>,
    rows: BTreeMap<String, ResidentAmounts>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ExampleSelection {
    profile: Option<String>,
    case: Option<String>,
}

#[derive(Template)]
#[template(path = "resident-example.html")]
struct ResidentExample<'a> {
    demo: bool,
    profiles: &'a [(&'a str, &'a str)],
    profile: &'a str,
    label: &'a str,
    cases: &'a [ContributionCase],
    selected: &'a ContributionCase,
    amounts: &'a ResidentAmounts,
}

fn contribution_cases() -> &'static [ContributionCase] {
    static CASES: OnceLock<Vec<ContributionCase>> = OnceLock::new();
    CASES.get_or_init(|| {
        serde_json::from_str(include_str!("../research/resident-examples.json"))
            .expect("published resident examples must match the portal schema")
    })
}

async fn resident_example(
    OriginalUri(uri): OriginalUri,
    Query(query): Query<ExampleSelection>,
) -> Response {
    let cases = contribution_cases();
    let profile = query.profile.as_deref().unwrap_or("engineer");
    let Some(&(_, label)) = PROFILES.iter().find(|&&(key, _)| key == profile) else {
        return (StatusCode::BAD_REQUEST, "Choose a listed example profile.").into_response();
    };
    let key = query.case.as_deref().unwrap_or("reserved");
    let Some(selected) = cases.iter().find(|case| case.key == key) else {
        return (StatusCode::BAD_REQUEST, "Choose a listed example scenario.").into_response();
    };
    page(
        StatusCode::OK,
        ResidentExample {
            demo: uri.path().starts_with("/demo/"),
            profiles: &PROFILES,
            profile,
            label,
            cases,
            selected,
            amounts: &selected.rows[profile],
        },
    )
}

#[derive(Deserialize)]
struct CommunityQuery {
    date: Option<String>,
}

#[derive(Template)]
#[template(path = "community-mandate.html")]
struct CommunityPage<'a> {
    date: &'a str,
    report: crate::community::DayReport<'a>,
}

async fn community_mandate(Query(query): Query<CommunityQuery>) -> Response {
    static STUDY: OnceLock<crate::community::CommunityStudy> = OnceLock::new();
    let study = STUDY.get_or_init(|| {
        serde_json::from_str(crate::community::EXAMPLE)
            .expect("community fixture must match its schema")
    });
    let date = query.date.as_deref().unwrap_or("2027-02-01");
    match study.on(date) {
        Ok(report) => page(StatusCode::OK, CommunityPage { date, report }),
        Err(reason) => (StatusCode::BAD_REQUEST, reason).into_response(),
    }
}
