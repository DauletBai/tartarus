//! Loopback-only administrator preview. No live ledger or operator credentials.
use super::{ContributionCase, PROFILES, ResidentAmounts, contribution_cases, page};
use askama::Template;
use axum::{
    Extension, Form, Router,
    extract::{Query, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};
use uuid::Uuid;

const SESSION_SECONDS: u64 = 3600;
struct Admin {
    password: Uuid,
    session: Mutex<Option<(Uuid, Instant)>>,
}

pub fn admin_preview(password: Uuid) -> Router {
    let admin = Arc::new(Admin {
        password,
        session: Mutex::new(None),
    });
    let workspace = Router::new()
        .route("/demo", get(dashboard))
        .route(
            "/demo/calendar/pending",
            get(super::pending_shifts::preview),
        )
        .route("/demo/calendar", get(super::calendar::preview))
        .route("/demo/logout", post(logout))
        .route("/demo/study", get(super::study))
        .route("/demo/resident-example", get(super::resident_example))
        .route("/demo/circulation", get(circulation))
        .route("/demo/snapshot", get(snapshot))
        .route("/demo/household", get(crate::household::demo_statement))
        .route_layer(middleware::from_fn_with_state(admin.clone(), require_admin));
    super::public_routes()
        .route(
            "/sign-in",
            get(|| async { page(StatusCode::OK, Login { denied: false }) }).post(login),
        )
        .merge(workspace)
        .layer(Extension(admin))
        .layer(middleware::from_fn(super::portal_headers))
}

#[derive(Template)]
#[template(path = "demo-login.html")]
pub(super) struct Login {
    pub(super) denied: bool,
}

#[derive(Deserialize)]
struct Credentials {
    password: String,
}

async fn login(Extension(admin): Extension<Arc<Admin>>, Form(form): Form<Credentials>) -> Response {
    if !crate::api::constant_time_equal(
        form.password.trim().as_bytes(),
        admin.password.to_string().as_bytes(),
    ) {
        return page(StatusCode::UNAUTHORIZED, Login { denied: true });
    }
    let id = Uuid::new_v4();
    *admin.session.lock().expect("session lock") =
        Some((id, Instant::now() + Duration::from_secs(SESSION_SECONDS)));
    (
        [(
            header::SET_COOKIE,
            format!(
                "qazna_demo={id}; Path=/demo; HttpOnly; SameSite=Strict; Max-Age={SESSION_SECONDS}"
            ),
        )],
        Redirect::to("/demo"),
    )
        .into_response()
}

fn session_id(headers: &HeaderMap) -> Option<Uuid> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|cookie| cookie.trim().strip_prefix("qazna_demo="))
        .and_then(|value| Uuid::parse_str(value).ok())
}

async fn require_admin(State(admin): State<Arc<Admin>>, request: Request, next: Next) -> Response {
    let id = session_id(request.headers());
    let allowed = admin
        .session
        .lock()
        .expect("session lock")
        .is_some_and(|(active, until)| Some(active) == id && Instant::now() < until);
    if allowed {
        next.run(request).await
    } else {
        Redirect::to("/sign-in").into_response()
    }
}

async fn logout(Extension(admin): Extension<Arc<Admin>>, headers: HeaderMap) -> impl IntoResponse {
    let mut active = admin.session.lock().expect("session lock");
    if active.is_some_and(|(id, _)| Some(id) == session_id(&headers)) {
        *active = None;
    }
    (
        [(
            header::SET_COOKIE,
            "qazna_demo=; Path=/demo; HttpOnly; SameSite=Strict; Max-Age=0",
        )],
        Redirect::to("/"),
    )
}

#[derive(Deserialize)]
struct Scenario {
    case: Option<String>,
}
struct ResidentRow<'a> {
    key: &'a str,
    label: &'a str,
    amounts: &'a ResidentAmounts,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct Dashboard<'a> {
    data: &'a super::national::Overview,
    cases: &'a [ContributionCase],
    selected: &'a ContributionCase,
    rows: Vec<ResidentRow<'a>>,
    provided: u32,
    needs: u32,
    coverage: u32,
    pending: u32,
    settled: u32,
}
async fn dashboard(Query(query): Query<Scenario>) -> Response {
    let cases = contribution_cases();
    let Some(selected) = cases
        .iter()
        .find(|case| case.key == query.case.as_deref().unwrap_or("completed"))
    else {
        return (StatusCode::BAD_REQUEST, "Unknown provision scenario.").into_response();
    };
    let rows = PROFILES
        .iter()
        .map(|&(key, label)| ResidentRow {
            key,
            label,
            amounts: &selected.rows[key],
        })
        .collect();
    let totals = selected.rows.values();
    let provided = totals.clone().map(|r| r.base).sum::<u32>();
    let needs = totals.clone().map(|r| r.need).sum::<u32>();
    page(
        StatusCode::OK,
        Dashboard {
            data: super::national::overview(),
            cases,
            selected,
            rows,
            provided,
            needs,
            coverage: (100 * provided).checked_div(needs).unwrap_or(0),
            pending: totals.clone().map(|r| r.pending).sum(),
            settled: totals.map(|r| r.paid).sum(),
        },
    )
}

#[derive(Deserialize)]
struct Archive {
    scenarios: BTreeMap<String, Run>,
}
#[derive(Deserialize)]
struct Run {
    periods: Vec<Period>,
}
#[derive(Deserialize)]
struct Period {
    period: String,
    produced: u32,
    requested: u32,
    received: u32,
    unmet: u32,
    treasury: u32,
    provider: u32,
    invariants_passed: bool,
}

#[derive(Deserialize)]
struct CycleSelection {
    run: Option<String>,
    cycle: Option<usize>,
}
const RUNS: [(&str, &str); 2] = [
    (
        "shared_entitlement_pool_2026_11_07",
        "Shared entitlement pool",
    ),
    (
        "finite_treasury_counterexample_2026_11_06",
        "Finite treasury",
    ),
];
#[derive(Template)]
#[template(path = "demo-circulation.html")]
struct Circulation<'a> {
    runs: &'a [(&'a str, &'a str)],
    run: &'a str,
    cycle: usize,
    count: usize,
    period: &'a Period,
}
async fn circulation(Query(query): Query<CycleSelection>) -> Response {
    let archive = archive();
    let run = query.run.as_deref().unwrap_or(RUNS[0].0);
    let Some(series) = archive.scenarios.get(run) else {
        return (StatusCode::BAD_REQUEST, "Unknown circulation run.").into_response();
    };
    let cycle = query.cycle.unwrap_or(series.periods.len());
    let Some(period) = cycle.checked_sub(1).and_then(|i| series.periods.get(i)) else {
        return (StatusCode::BAD_REQUEST, "Cycle outside this run.").into_response();
    };
    page(
        StatusCode::OK,
        Circulation {
            runs: &RUNS,
            run,
            cycle,
            count: series.periods.len(),
            period,
        },
    )
}

fn archive() -> &'static Archive {
    static DATA: OnceLock<Archive> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../research/circulation-results.json"))
            .expect("published circulation archive")
    })
}

async fn snapshot() -> Response {
    let period = archive().scenarios[RUNS[0].0]
        .periods
        .last()
        .expect("recorded shared-pool cycle");
    page(
        StatusCode::OK,
        super::Snapshot {
            demo: true,
            observed_at: period.period.clone(),
            checks_passed: period.invariants_passed,
            unbalanced: "Count unavailable in replay".into(),
            disputes: "Count unavailable in replay".into(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    async fn visit(app: &Router, path: &str, cookie: &str, body: Option<String>) -> Response {
        let mut req = Request::builder().uri(path).header(header::COOKIE, cookie);
        if body.is_some() {
            req = req
                .method("POST")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        }
        app.clone()
            .oneshot(req.body(Body::from(body.unwrap_or_default())).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn preview_session_gates_every_workspace_page_and_revokes_old_cookies() {
        let password = Uuid::new_v4();
        let app = admin_preview(password);
        let paths = [
            ("/demo?case=base-gap", "430 of 440"),
            ("/demo", "20,633,529"),
            ("/demo", "Age"),
            ("/demo/calendar", "15:00–20:00"),
            (
                "/demo/calendar/pending",
                "Move inspection to the following day",
            ),
            (
                "/demo/calendar?start=2027-01-01",
                "No declared resource windows",
            ),
            (
                "/demo/resident-example?profile=operator&case=specialist",
                "150 units earned",
            ),
            ("/demo/household?family=A", "24 units"),
            ("/demo/household?family=B", "16 units"),
            (
                "/demo/circulation?run=finite_treasury_counterexample_2026_11_06&cycle=180",
                "0 / 18 service units",
            ),
            ("/demo/study?loss=10", "16.10 kg"),
            ("/demo/snapshot", "Count unavailable in replay"),
        ];
        for (path, _) in paths {
            assert_eq!(
                visit(&app, path, "qazna_demo=unknown", None)
                    .await
                    .headers()[header::LOCATION],
                "/sign-in"
            );
        }
        assert_eq!(
            visit(&app, "/sign-in", "", Some("password=wrong".into()))
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        let sign_in = || async {
            let res = visit(
                &app,
                "/sign-in",
                "",
                Some(format!("password=%20{password}%0A")),
            )
            .await;
            assert_eq!(res.headers()[header::LOCATION], "/demo");
            let value = res.headers()[header::SET_COOKIE].to_str().unwrap();
            assert!(value.contains("HttpOnly") && value.contains("SameSite=Strict"));
            value.split(';').next().unwrap().to_owned()
        };
        let previous = sign_in().await;
        let cookie = sign_in().await;
        assert_eq!(
            visit(&app, "/demo", &previous, None).await.status(),
            StatusCode::SEE_OTHER
        );
        for (path, expected) in paths {
            let res = visit(&app, path, &cookie, None).await;
            assert_eq!(res.status(), StatusCode::OK, "{path}");
            let html = String::from_utf8(to_bytes(res.into_body(), 200000).await.unwrap().to_vec())
                .unwrap();
            assert!(
                html.contains("Demo workspace") && html.contains(expected),
                "{path}: {expected}"
            );
        }
        assert_eq!(
            visit(&app, "/demo/circulation?cycle=0", &cookie, None)
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            visit(&app, "/demo/logout", &cookie, Some(String::new()))
                .await
                .headers()[header::LOCATION],
            "/"
        );
        assert_eq!(
            visit(&app, "/demo", &cookie, None).await.status(),
            StatusCode::SEE_OTHER
        );
        assert_eq!(
            visit(&super::super::preview(), "/demo", &cookie, None)
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn favicon_routes_return_the_brand_assets() {
        let app = super::super::preview();
        for (path, mime, bytes) in [
            (
                "/favicon.ico",
                "image/x-icon",
                include_bytes!("../../assets/brand/favicon.ico").as_slice(),
            ),
            (
                "/brand/favicon-32.png",
                "image/png",
                include_bytes!("../../assets/brand/favicon-32.png").as_slice(),
            ),
            (
                "/apple-touch-icon.png",
                "image/png",
                include_bytes!("../../assets/brand/apple-touch-icon.png").as_slice(),
            ),
        ] {
            let res = visit(&app, path, "", None).await;
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(res.headers()[header::CONTENT_TYPE], mime);
            assert_eq!(
                res.headers()[header::CACHE_CONTROL],
                "public, max-age=86400"
            );
            assert_eq!(
                to_bytes(res.into_body(), 100000).await.unwrap().as_ref(),
                bytes
            );
        }
    }
}
