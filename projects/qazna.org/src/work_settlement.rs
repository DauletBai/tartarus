//! Treasury funding and journal settlement of one confirmed assignment revision.
use crate::{
    api::command_key,
    domain::{Amount, Transfer},
    ledger::{Ledger, LedgerError, available, finish, lock_accounts, post},
};
use axum::{Json, extract::State, http::HeaderMap};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub(crate) struct WorkPosition {
    pub work_ref: Uuid,
    pub resident: Uuid,
    pub hours: i32,
    pub units_per_hour: i64,
    pub revision: i64,
    pub earned: i64,
    pub paid: i64,
    pub held: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkRevision {
    work_ref: Uuid,
    revision: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Reserve,
    Pay,
}

pub(crate) async fn reserve(
    State(ledger): State<Ledger>,
    headers: HeaderMap,
    Json(request): Json<WorkRevision>,
) -> Result<Json<Value>, LedgerError> {
    execute(ledger, headers, request, Action::Reserve).await
}
pub(crate) async fn pay(
    State(ledger): State<Ledger>,
    headers: HeaderMap,
    Json(request): Json<WorkRevision>,
) -> Result<Json<Value>, LedgerError> {
    execute(ledger, headers, request, Action::Pay).await
}

async fn execute(
    ledger: Ledger,
    headers: HeaderMap,
    request: WorkRevision,
    action: Action,
) -> Result<Json<Value>, LedgerError> {
    let key = command_key(&headers)?;
    if request.work_ref.is_nil() || request.revision < 1 {
        return Err(LedgerError::Invalid(
            "assignment and positive revision required",
        ));
    }
    let payload = json!({"work_settlement":action,"assignment":request});
    let (mut tx, replay) = ledger.start(key, &payload).await?;
    if let Some(result) = replay {
        return Ok(Json(result));
    }
    sqlx::query_scalar::<_, Uuid>(
        "SELECT work_ref FROM resident_work_terms WHERE work_ref=$1 FOR UPDATE",
    )
    .bind(request.work_ref)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(LedgerError::WorkConflict)?;
    let work: WorkPosition =
        sqlx::query_as("SELECT * FROM resident_work_positions WHERE work_ref=$1")
            .bind(request.work_ref)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(LedgerError::WorkConflict)?;
    if work.revision != request.revision || work.earned <= work.paid {
        return Err(LedgerError::WorkConflict);
    }
    let due = work.earned - work.paid;
    let treasury: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE kind='treasury'")
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(LedgerError::NotFound)?;
    lock_accounts(&mut tx, &[treasury, work.resident]).await?;
    let result = match action {
        Action::Reserve => {
            if work.held != 0 {
                return Err(LedgerError::WorkConflict);
            }
            if available(&mut tx, treasury).await? < due {
                return Err(LedgerError::InsufficientFunds);
            }
            sqlx::query(
                "INSERT INTO work_reserves(work_ref,revision,treasury,amount) VALUES ($1,$2,$3,$4)",
            )
            .bind(work.work_ref)
            .bind(work.revision)
            .bind(treasury)
            .bind(due)
            .execute(&mut *tx)
            .await?;
            json!({"work_ref":work.work_ref,"revision":work.revision,"reserved":due.to_string()})
        }
        Action::Pay => {
            if work.held != due {
                return Err(LedgerError::WorkReserveRequired);
            }
            let transaction_id = Uuid::new_v4();
            // Consuming the hold and making both postings commit together.
            sqlx::query(
                "INSERT INTO work_payments(work_ref,revision,transaction_id) VALUES ($1,$2,$3)",
            )
            .bind(work.work_ref)
            .bind(work.revision)
            .bind(transaction_id)
            .execute(&mut *tx)
            .await?;
            let transfer = Transfer {
                from: treasury,
                to: work.resident,
                amount: Amount::parse(&due.to_string()).map_err(|_| LedgerError::Overflow)?,
            };
            post(
                &mut tx,
                transaction_id,
                key,
                "work_payment",
                &payload,
                &transfer,
            )
            .await?;
            json!({"work_ref":work.work_ref,"revision":work.revision,"transaction_id":transaction_id,"paid":due.to_string()})
        }
    };
    Ok(Json(finish(tx, key, &payload, result).await?))
}
