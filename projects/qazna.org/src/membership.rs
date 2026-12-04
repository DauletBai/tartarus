//! Assisted enrollment and portable standing within one participating ledger.
use crate::ledger::{Ledger, LedgerError, Tx, finish};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, header::AUTHORIZATION},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

const RULES: &str = "qazna-standing-v1";

pub(crate) fn routes() -> Router<Ledger> {
    Router::new()
        .route("/v1/membership/rules", get(rules))
        .route("/v1/membership", post(record))
        .route("/v1/membership/me", get(my_standing))
        .layer(axum::middleware::map_response(
            |mut response: axum::response::Response| async move {
                response.headers_mut().insert(
                    axum::http::header::CACHE_CONTROL,
                    axum::http::HeaderValue::from_static("no-store"),
                );
                response
            },
        ))
}

async fn rules() -> Json<Value> {
    Json(json!({
        "version": RULES,
        "standing": "Every person who accepts these rules has equal standing regardless of religion, skin colour, language, citizenship or residence.",
        "provision": "Daily living and creative development are guaranteed according to need throughout life. Confirmed work earns separate compensation.",
        "representation": "A person can participate through an authorized representative.",
        "continuity": "The original jurisdiction remains responsible until a participating destination accepts the handover. Existing claims and earned compensation stay with the person."
    }))
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Enroll {
        resident: Uuid,
        accepted_rules: String,
        acceptance_ref: Uuid,
    },
    RequestMove {
        resident: Uuid,
        expected_revision: i64,
        destination: String,
        request_ref: Uuid,
    },
    DecideMove {
        movement: Uuid,
        accept: bool,
        decision_ref: Uuid,
    },
    SetReadKey {
        resident: Uuid,
        scope: CredentialScope,
        expected_generation: i64,
        #[serde(deserialize_with = "Deserialize::deserialize")]
        fingerprint: Option<String>,
        expires_on: Option<String>,
        authority_ref: Uuid,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum CredentialScope {
    Personal,
    Representative,
    PersonalStatement,
    RepresentativeStatement,
    WorkDecision,
}
impl CredentialScope {
    fn label(&self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Representative => "representative",
            Self::PersonalStatement => "personal_statement",
            Self::WorkDecision => "work_decision",
            Self::RepresentativeStatement => "representative_statement",
        }
    }
}

// Separate key spaces prevent a resident key from being used as a registrar credential.
fn bearer(headers: &HeaderMap) -> Result<&str, LedgerError> {
    headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(LedgerError::AccessDenied)
}

pub(crate) fn validate_key(value: &str, prefix: &str) -> Result<(), LedgerError> {
    if !value.strip_prefix(prefix).is_some_and(valid_hex) {
        return Err(LedgerError::AccessDenied);
    }
    Ok(())
}
fn valid_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

async fn record(
    State(ledger): State<Ledger>,
    headers: HeaderMap,
    Json(action): Json<Action>,
) -> Result<Json<Value>, LedgerError> {
    let credential = bearer(&headers)?;
    validate_key(credential, "qr_")?;
    let key = crate::api::command_key(&headers)?;
    let country: String = sqlx::query_scalar(
        "SELECT country FROM membership_registrars
        WHERE credential_hash=sha256(convert_to($1,'UTF8'))",
    )
    .bind(credential)
    .fetch_optional(&ledger.pool)
    .await?
    .ok_or(LedgerError::AccessDenied)?;
    let payload = json!({"membership": action, "registrar": country, "version":1});
    let (mut tx, replay) = ledger.start(key, &payload).await?;
    // Recheck after acquiring the command lock, including for a replay.
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM membership_registrars
        WHERE country=$1 AND credential_hash=sha256(convert_to($2,'UTF8')))",
    )
    .bind(&country)
    .bind(credential)
    .fetch_one(&mut *tx)
    .await?;
    if !active {
        return Err(LedgerError::AccessDenied);
    }
    if let Some(prior) = replay {
        return Ok(Json(prior));
    }
    let result = match action {
        Action::Enroll {
            resident,
            accepted_rules,
            acceptance_ref,
        } => {
            if accepted_rules != RULES || acceptance_ref.is_nil() || resident.is_nil() {
                return Err(LedgerError::Invalid(
                    "resident and acceptance of published rules required",
                ));
            }
            // Use the pre-verified stable person ID, including an existing resident account.
            sqlx::query(
                "INSERT INTO accounts(id,kind) VALUES ($1,'resident') ON CONFLICT DO NOTHING",
            )
            .bind(resident)
            .execute(&mut *tx)
            .await?;
            let kind: String =
                sqlx::query_scalar("SELECT kind FROM accounts WHERE id=$1 FOR UPDATE")
                    .bind(resident)
                    .fetch_one(&mut *tx)
                    .await?;
            if kind != "resident" {
                return Err(LedgerError::AccountConflict);
            }
            let changed = sqlx::query(
                "INSERT INTO resident_enrollments VALUES ($1,$2,$3) ON CONFLICT DO NOTHING",
            )
            .bind(resident)
            .bind(RULES)
            .bind(acceptance_ref)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if changed != 1 {
                return Err(LedgerError::MembershipConflict);
            }
            assign(&mut tx, resident, 1, &country).await?
        }
        Action::RequestMove {
            resident,
            expected_revision,
            destination,
            request_ref,
        } => {
            let (revision, origin) = current(&mut tx, resident).await?;
            if origin != country {
                return Err(LedgerError::AccessDenied);
            }
            if revision != expected_revision {
                return Err(LedgerError::MembershipConflict);
            }
            let participates: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM membership_registrars WHERE country=$1)",
            )
            .bind(&destination)
            .fetch_one(&mut *tx)
            .await?;
            if !participates || destination == origin || request_ref.is_nil() {
                return Err(LedgerError::Invalid(
                    "distinct participating destination and request reference required",
                ));
            }
            let movement = Uuid::new_v4();
            let changed = sqlx::query(
                "INSERT INTO resident_moves VALUES ($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING",
            )
            .bind(movement)
            .bind(resident)
            .bind(revision)
            .bind(&destination)
            .bind(request_ref)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if changed != 1 {
                return Err(LedgerError::MembershipConflict);
            }
            json!({"movement":movement, "responsible_country":origin, "revision":revision, "destination":destination})
        }
        Action::DecideMove {
            movement,
            accept,
            decision_ref,
        } => {
            if decision_ref.is_nil() {
                return Err(LedgerError::Invalid("decision reference required"));
            }
            let (resident, expected, destination): (Uuid, i64, String) = sqlx::query_as(
                "SELECT resident,revision,destination FROM resident_moves WHERE id=$1",
            )
            .bind(movement)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(LedgerError::AccessDenied)?;
            let (revision, origin) = current(&mut tx, resident).await?;
            if country != destination && (accept || country != origin) {
                return Err(LedgerError::AccessDenied);
            }
            if revision != expected {
                return Err(LedgerError::MembershipConflict);
            }
            let changed = sqlx::query(
                "INSERT INTO resident_move_decisions VALUES ($1,$2,$3) ON CONFLICT DO NOTHING",
            )
            .bind(movement)
            .bind(accept)
            .bind(decision_ref)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if changed != 1 {
                return Err(LedgerError::MembershipConflict);
            }
            if accept {
                assign(
                    &mut tx,
                    resident,
                    revision.checked_add(1).ok_or(LedgerError::Overflow)?,
                    &destination,
                )
                .await?
            } else {
                json!({"resident":resident, "revision":revision, "responsible_country":origin})
            }
        }
        Action::SetReadKey {
            resident,
            scope,
            expected_generation,
            fingerprint,
            expires_on,
            authority_ref,
        } => {
            let (_, origin) = current(&mut tx, resident).await?;
            if origin != country {
                return Err(LedgerError::AccessDenied);
            }
            if authority_ref.is_nil()
                || fingerprint.as_ref().is_some_and(|s| !valid_hex(s))
                || expires_on
                    .as_ref()
                    .is_some_and(|s| !crate::provisioning::valid_period(s))
                || (matches!(
                    scope,
                    CredentialScope::Representative | CredentialScope::RepresentativeStatement
                ) && fingerprint.is_some()
                    && expires_on.is_none())
            {
                return Err(LedgerError::Invalid("invalid credential mandate"));
            }
            let latest: i64 = sqlx::query_scalar("SELECT coalesce(max(generation),0) FROM resident_read_keys WHERE resident=$1 AND scope=$2")
                .bind(resident).bind(scope.label()).fetch_one(&mut *tx).await?;
            if latest != expected_generation {
                return Err(LedgerError::MembershipConflict);
            }
            let generation = latest.checked_add(1).ok_or(LedgerError::Overflow)?;
            let changed = sqlx::query(
                "INSERT INTO resident_read_keys
                (resident,scope,generation,credential_hash,authority_ref,expires_on)
                VALUES ($1,$2,$3,decode($4,'hex'),$5,$6::text::date) ON CONFLICT DO NOTHING",
            )
            .bind(resident)
            .bind(scope.label())
            .bind(generation)
            .bind(fingerprint)
            .bind(authority_ref)
            .bind(expires_on)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if changed != 1 {
                return Err(LedgerError::MembershipConflict);
            }
            json!({"resident":resident,"scope":scope.label(),"generation":generation})
        }
    };
    Ok(Json(finish(tx, key, &payload, result).await?))
}

async fn current(tx: &mut Tx<'_>, resident: Uuid) -> Result<(i64, String), LedgerError> {
    // Lock a stable row before reading the latest revision in a new READ COMMITTED statement.
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT resident FROM resident_enrollments WHERE resident=$1 FOR UPDATE",
    )
    .bind(resident)
    .fetch_optional(&mut **tx)
    .await?;
    if locked.is_none() {
        return Err(LedgerError::AccessDenied);
    }
    Ok(sqlx::query_as("SELECT revision,country FROM resident_responsibility WHERE resident=$1 ORDER BY revision DESC LIMIT 1")
        .bind(resident).fetch_one(&mut **tx).await?)
}

async fn assign(
    tx: &mut Tx<'_>,
    resident: Uuid,
    revision: i64,
    country: &str,
) -> Result<Value, LedgerError> {
    sqlx::query("INSERT INTO resident_responsibility(resident,revision,country) VALUES ($1,$2,$3)")
        .bind(resident)
        .bind(revision)
        .bind(country)
        .execute(&mut **tx)
        .await?;
    Ok(json!({"resident":resident,"revision":revision,"responsible_country":country,"rules":RULES}))
}

#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct Standing {
    pub resident: Uuid,
    pub rules: String,
    pub responsible_country: String,
    pub revision: i64,
    pub scope: String,
}

async fn my_standing(
    State(ledger): State<Ledger>,
    headers: HeaderMap,
) -> Result<Json<Standing>, LedgerError> {
    Ok(Json(read_standing(&ledger, bearer(&headers)?).await?))
}

pub(crate) async fn read_standing(ledger: &Ledger, key: &str) -> Result<Standing, LedgerError> {
    validate_key(key, "qp_")?;
    sqlx::query_as(
        "SELECT e.resident,e.rules,r.country AS responsible_country,r.revision,k.scope
        FROM current_resident_read_keys k
        JOIN resident_enrollments e USING(resident)
        JOIN LATERAL (SELECT country,revision FROM resident_responsibility WHERE resident=k.resident
            ORDER BY revision DESC LIMIT 1) r ON true
        WHERE k.credential_hash=sha256(convert_to($1,'UTF8'))
          AND k.scope IN ('personal','representative')",
    )
    .bind(key)
    .fetch_optional(&ledger.pool)
    .await?
    .ok_or(LedgerError::AccessDenied)
}
