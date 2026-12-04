//! Read-only, single-period trial in a dedicated database with fictional households.
use crate::portal::page;
use askama::Template;
use axum::{
    Extension, Form,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::{PgPool, types::Json};

#[derive(Template)]
#[template(path = "household-access.html")]
pub(crate) struct Access;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Key {
    key: String,
}

#[derive(sqlx::FromRow)]
struct Member {
    label: String,
    living_units: i32,
    development_units: i32,
    profession: Option<String>,
    qualification: Option<String>,
    hourly_rate: i32,
    history: Json<Vec<Revision>>,
}

#[derive(Deserialize)]
struct Revision {
    revision: i32,
    hours: i32,
    reason: String,
}

impl Member {
    fn base(&self) -> i64 {
        i64::from(self.living_units) + i64::from(self.development_units)
    }
    fn supplement(&self) -> i64 {
        self.history
            .last()
            .map_or(0, |r| i64::from(r.hours) * i64::from(self.hourly_rate))
    }
}

#[derive(Template)]
#[template(path = "household-statement.html")]
struct Statement {
    demo: bool,
    members: Vec<Member>,
}

pub(crate) async fn statement(
    Extension(pool): Extension<PgPool>,
    Form(key): Form<Key>,
) -> Response {
    if key.key.len() != 64 || !key.key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return denied();
    }
    // One database snapshot binds the current credential, the members and all revisions.
    let result = sqlx::query_as::<_, Member>(
        "SELECT m.label, m.living_units, m.development_units, r.profession, r.qualification,
                coalesce(r.hourly_rate, 0) AS hourly_rate,
                coalesce((SELECT jsonb_agg(jsonb_build_object('revision', h.revision,
                    'hours', h.confirmed, 'reason', h.reason) ORDER BY h.revision)
                    FROM household_trial.hours h WHERE h.shift=s.id), '[]'::jsonb) AS history
         FROM household_trial.credentials c
         JOIN household_trial.members m ON m.family=c.family
         LEFT JOIN household_trial.shifts s ON s.member=m.id
         LEFT JOIN household_trial.rates r ON r.id=s.term
         WHERE c.fingerprint=sha256(convert_to($1, 'UTF8'))
           AND NOT EXISTS (SELECT 1 FROM household_trial.credentials newer
                           WHERE newer.family=c.family AND newer.generation>c.generation)
         ORDER BY m.id",
    )
    .bind(key.key)
    .fetch_all(&pool)
    .await;
    match result {
        Ok(members) if members.is_empty() => denied(),
        Ok(members) => page(
            StatusCode::OK,
            Statement {
                demo: false,
                members,
            },
        ),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "Statement unavailable.").into_response(),
    }
}

fn denied() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        "Access denied. A current household trial key is required.",
    )
        .into_response()
}

#[derive(Deserialize)]
pub(crate) struct DemoFamily {
    family: Option<String>,
}

/// Opening balances and confirmed hours from fixtures/household-trial.sql.
pub(crate) async fn demo_statement(Query(query): Query<DemoFamily>) -> Response {
    let (
        worker,
        living,
        development,
        profession,
        grade,
        rate,
        hours,
        other,
        other_living,
        other_development,
    ) = match query.family.as_deref().unwrap_or("A") {
        "A" => (
            "Engineer",
            85,
            25,
            "Engineering",
            "Senior",
            4,
            6,
            "Learner",
            65,
            25,
        ),
        "B" => (
            "Service operator",
            80,
            20,
            "Service operations",
            "Qualified",
            2,
            8,
            "Adult without an assignment",
            105,
            35,
        ),
        _ => return (StatusCode::BAD_REQUEST, "Unknown demo household.").into_response(),
    };
    let members = vec![
        Member {
            label: worker.into(),
            living_units: living,
            development_units: development,
            profession: Some(profession.into()),
            qualification: Some(grade.into()),
            hourly_rate: rate,
            history: Json(vec![Revision {
                revision: 1,
                hours,
                reason: "Initial shift confirmation".into(),
            }]),
        },
        Member {
            label: other.into(),
            living_units: other_living,
            development_units: other_development,
            profession: None,
            qualification: None,
            hourly_rate: 0,
            history: Json(Vec::new()),
        },
    ];
    page(
        StatusCode::OK,
        Statement {
            demo: true,
            members,
        },
    )
}
