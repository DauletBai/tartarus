//! Trusted local registrar and repeatable daily settlement. No public write route.
use crate::{
    domain::{Amount, Transfer},
    ledger::{Ledger, LedgerError, post},
    provisioning::valid_period,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum PrenatalAction {
    Register {
        episode: Uuid,
        mother: Uuid,
        registered_on: String,
        daily_units: Amount,
    },
    Birth {
        episode: Uuid,
        child: Uuid,
        born_on: String,
        majority_on: String,
        daily_units: Amount,
    },
    AssessChild {
        child: Uuid,
        effective_on: String,
        daily_units: Amount,
        basis_ref: String,
    },
    ChildLastDay {
        child: Uuid,
        last_day: String,
    },
    Close {
        episode: Uuid,
        first_day_outside: String,
    },
    SettleAll {
        through: Option<String>,
    },
    Settle {
        episode: Uuid,
        through: String,
    },
}

#[derive(serde::Serialize)]
struct Settlement {
    posted_days: u64,
    through: String,
    first_unfunded_day: Option<String>,
}

impl Ledger {
    pub async fn prenatal(&self, action: PrenatalAction) -> Result<Value, LedgerError> {
        let mut tx = self.pool.begin().await?;
        let today: String =
            sqlx::query_scalar("SELECT to_char((now() AT TIME ZONE 'UTC')::date,'YYYY-MM-DD')")
                .fetch_one(&mut *tx)
                .await?;
        let check = |date: &str| {
            if valid_period(date) && date <= today.as_str() {
                Ok(())
            } else {
                Err(LedgerError::Invalid(
                    "expected a valid effective date through today (UTC)",
                ))
            }
        };
        let (episode, through) = match action {
            PrenatalAction::Register {
                episode,
                mother,
                registered_on,
                daily_units,
            } => {
                check(&registered_on)?;
                let account: Option<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM accounts WHERE id=$1 AND kind='resident' FOR UPDATE",
                )
                .bind(mother)
                .fetch_optional(&mut *tx)
                .await?;
                if account.is_none() {
                    return Err(LedgerError::Invalid("mother's resident account required"));
                }
                let recorded = sqlx::query("SELECT mother, to_char(registered_on,'YYYY-MM-DD') AS day, daily_units FROM prenatal_registrations WHERE episode=$1")
                    .bind(episode).fetch_optional(&mut *tx).await?;
                if let Some(row) = recorded {
                    if row.get::<Uuid, _>("mother") != mother
                        || row.get::<String, _>("day") != registered_on
                        || row.get::<i64, _>("daily_units") != daily_units.units()
                    {
                        return Err(LedgerError::IdempotencyConflict);
                    }
                } else {
                    let overlap: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM prenatal_registrations r LEFT JOIN prenatal_closures c USING(episode) WHERE r.mother=$1 AND (c.first_day_outside IS NULL OR c.first_day_outside > $2::text::date OR registered_on >= $2::text::date))")
                        .bind(mother).bind(&registered_on).fetch_one(&mut *tx).await?;
                    if overlap {
                        return Err(LedgerError::Invalid(
                            "pregnancy overlaps a recorded episode",
                        ));
                    }
                    sqlx::query("INSERT INTO prenatal_registrations(episode,mother,registered_on,daily_units) VALUES ($1,$2,$3::text::date,$4)")
                        .bind(episode).bind(mother).bind(&registered_on).bind(daily_units.units()).execute(&mut *tx).await?;
                }
                // The right survives a funding interruption on the day of registration.
                tx.commit().await?;
                return Ok(json!(
                    self.settle_daily(Recipient::Pregnancy(episode), &registered_on)
                        .await?
                ));
            }
            PrenatalAction::Birth {
                episode,
                child,
                born_on,
                majority_on,
                daily_units,
            } => {
                check(&born_on)?;
                if !valid_period(&majority_on) || majority_on <= born_on {
                    return Err(LedgerError::Invalid(
                        "effective majority date must follow birth",
                    ));
                }
                let start: String = sqlx::query_scalar("SELECT to_char(registered_on,'YYYY-MM-DD') FROM prenatal_registrations WHERE episode=$1 FOR UPDATE")
                    .bind(episode).fetch_optional(&mut *tx).await?.ok_or(LedgerError::NotFound)?;
                if born_on < start {
                    return Err(LedgerError::Invalid(
                        "birth precedes pregnancy registration",
                    ));
                }
                // Closing the pregnancy and opening the child's right is one durable event.
                sqlx::query("INSERT INTO prenatal_closures VALUES ($1,$2::text::date) ON CONFLICT(episode) DO NOTHING")
                    .bind(episode).bind(&born_on).execute(&mut *tx).await?;
                let same: bool = sqlx::query_scalar("SELECT first_day_outside=$2::text::date FROM prenatal_closures WHERE episode=$1")
                    .bind(episode).bind(&born_on).fetch_one(&mut *tx).await?;
                if !same {
                    return Err(LedgerError::IdempotencyConflict);
                }
                let created = sqlx::query("INSERT INTO accounts(id, kind) VALUES ($1,'resident') ON CONFLICT(id) DO NOTHING")
                    .bind(child).execute(&mut *tx).await?.rows_affected();
                if created == 1 {
                    sqlx::query("INSERT INTO birth_provisions(child,episode,born_on,daily_units) VALUES ($1,$2,$3::text::date,$4)")
                        .bind(child).bind(episode).bind(&born_on).bind(daily_units.units()).execute(&mut *tx).await?;
                } else {
                    let matches: bool = sqlx::query_scalar("SELECT EXISTS(SELECT FROM birth_provisions WHERE child=$1 AND episode=$2 AND born_on=$3::text::date AND daily_units=$4)")
                        .bind(child).bind(episode).bind(&born_on).bind(daily_units.units()).fetch_one(&mut *tx).await?;
                    if !matches {
                        return Err(LedgerError::IdempotencyConflict);
                    }
                }
                sqlx::query("INSERT INTO child_majorities VALUES ($1,$2::text::date) ON CONFLICT(child) DO NOTHING")
                    .bind(child).bind(&majority_on).execute(&mut *tx).await?;
                let matches: bool = sqlx::query_scalar(
                    "SELECT majority_on=$2::text::date FROM child_majorities WHERE child=$1",
                )
                .bind(child)
                .bind(&majority_on)
                .fetch_one(&mut *tx)
                .await?;
                if !matches {
                    return Err(LedgerError::IdempotencyConflict);
                }
                let previous_recipient_days:i64=sqlx::query_scalar("SELECT count(*) FROM child_payment_statement WHERE child=$1 AND recipient IS DISTINCT FROM expected_recipient")
                    .bind(child).fetch_one(&mut *tx).await?;
                let overlap: i64 = sqlx::query_scalar("SELECT count(*) FROM prenatal_payments WHERE episode=$1 AND due_on >= $2::text::date")
                    .bind(episode).bind(&born_on).fetch_one(&mut *tx).await?;
                tx.commit().await?;
                let settlement = self.settle_daily(Recipient::Child(child), &born_on).await?;
                return Ok(
                    json!({"child":child,"settlement":settlement,"prenatal_days_requiring_reconciliation":overlap,"child_days_requiring_recipient_review":previous_recipient_days}),
                );
            }
            PrenatalAction::AssessChild {
                child,
                effective_on,
                daily_units,
                basis_ref,
            } => {
                if !valid_period(&effective_on)
                    || basis_ref.is_empty()
                    || basis_ref.len() > 128
                    || basis_ref.trim() != basis_ref
                    || basis_ref.chars().any(char::is_control)
                {
                    return Err(LedgerError::Invalid(
                        "valid effective date and versioned assessment reference required",
                    ));
                }
                sqlx::query("SELECT child FROM birth_provisions WHERE child=$1 FOR UPDATE")
                    .bind(child)
                    .fetch_optional(&mut *tx)
                    .await?
                    .ok_or(LedgerError::NotFound)?;
                let existing = sqlx::query("SELECT daily_units,basis_ref FROM child_assessments WHERE child=$1 AND effective_on=$2::text::date")
                    .bind(child).bind(&effective_on).fetch_optional(&mut *tx).await?;
                if let Some(row) = existing {
                    if row.get::<i64, _>("daily_units") != daily_units.units()
                        || row.get::<String, _>("basis_ref") != basis_ref
                    {
                        return Err(LedgerError::IdempotencyConflict);
                    }
                } else {
                    sqlx::query("INSERT INTO child_assessments(child,effective_on,daily_units,basis_ref) VALUES ($1,$2::text::date,$3,$4)")
                        .bind(child).bind(&effective_on).bind(daily_units.units()).bind(&basis_ref).execute(&mut *tx).await?;
                }
                tx.commit().await?;
                return Ok(
                    json!({"child":child,"effective_on":effective_on,"daily_units":daily_units,"basis_ref":basis_ref}),
                );
            }
            PrenatalAction::ChildLastDay { child, last_day } => {
                check(&last_day)?;
                let start: String = sqlx::query_scalar("SELECT to_char(born_on,'YYYY-MM-DD') FROM birth_provisions WHERE child=$1 FOR UPDATE")
                    .bind(child).fetch_optional(&mut *tx).await?.ok_or(LedgerError::NotFound)?;
                if last_day < start {
                    return Err(LedgerError::Invalid("last living day precedes birth"));
                }
                sqlx::query("INSERT INTO child_last_days VALUES ($1,$2::text::date) ON CONFLICT(child) DO NOTHING")
                    .bind(child).bind(&last_day).execute(&mut *tx).await?;
                let matches: bool = sqlx::query_scalar(
                    "SELECT last_day=$2::text::date FROM child_last_days WHERE child=$1",
                )
                .bind(child)
                .bind(&last_day)
                .fetch_one(&mut *tx)
                .await?;
                if !matches {
                    return Err(LedgerError::IdempotencyConflict);
                }
                let overlap: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM child_payments WHERE child=$1 AND due_on>$2::text::date",
                )
                .bind(child)
                .bind(&last_day)
                .fetch_one(&mut *tx)
                .await?;
                tx.commit().await?;
                return Ok(
                    json!({"last_day":last_day,"posted_days_requiring_reconciliation":overlap}),
                );
            }
            PrenatalAction::Close {
                episode,
                first_day_outside,
            } => {
                check(&first_day_outside)?;
                let start: String = sqlx::query_scalar("SELECT to_char(registered_on,'YYYY-MM-DD') FROM prenatal_registrations WHERE episode=$1 FOR UPDATE")
                    .bind(episode).fetch_optional(&mut *tx).await?.ok_or(LedgerError::NotFound)?;
                if first_day_outside < start {
                    return Err(LedgerError::Invalid("end precedes registration"));
                }
                sqlx::query("INSERT INTO prenatal_closures VALUES ($1,$2::text::date) ON CONFLICT(episode) DO NOTHING")
                    .bind(episode).bind(&first_day_outside).execute(&mut *tx).await?;
                let matches: bool = sqlx::query_scalar("SELECT first_day_outside=$2::text::date FROM prenatal_closures WHERE episode=$1")
                    .bind(episode).bind(&first_day_outside).fetch_one(&mut *tx).await?;
                if !matches {
                    return Err(LedgerError::IdempotencyConflict);
                }
                let already_posted: i64 = sqlx::query_scalar("SELECT count(*) FROM prenatal_payments WHERE episode=$1 AND due_on >= $2::text::date")
                    .bind(episode).bind(&first_day_outside).fetch_one(&mut *tx).await?;
                tx.commit().await?;
                return Ok(
                    json!({"closed":true,"posted_days_requiring_reconciliation":already_posted}),
                );
            }
            PrenatalAction::SettleAll { through } => {
                let through = through.unwrap_or_else(|| today.clone());
                check(&through)?;
                let cases: Vec<Uuid> = sqlx::query_scalar(
                    "SELECT r.episode FROM prenatal_registrations r
                     LEFT JOIN prenatal_closures c USING(episode)
                     WHERE coalesce((SELECT max(p.due_on)+1 FROM prenatal_payments p WHERE p.episode=r.episode),r.registered_on)
                        <= least($1::text::date, coalesce(c.first_day_outside-1,$1::text::date))
                     ORDER BY r.registered_on,r.episode")
                    .bind(&through).fetch_all(&mut *tx).await?;
                let children: Vec<Uuid> = sqlx::query_scalar("SELECT child FROM child_next_recipient WHERE next_day <= $1::text::date AND (last_day IS NULL OR next_day <= last_day) ORDER BY next_day,child")
                    .bind(&through).fetch_all(&mut *tx).await?;
                let missing_majority_dates:i64=sqlx::query_scalar("SELECT count(*) FROM child_provision_due d LEFT JOIN child_majorities m USING(child) WHERE m.child IS NULL AND next_day <= $1::text::date AND (last_day IS NULL OR next_day <= last_day)")
                    .bind(&through).fetch_one(&mut *tx).await?;
                tx.commit().await?;
                let mut posted = 0u64;
                let mut pending = 0usize;
                for episode in cases {
                    let result = self
                        .settle_daily(Recipient::Pregnancy(episode), &through)
                        .await?;
                    posted += result.posted_days;
                    pending += usize::from(result.first_unfunded_day.is_some());
                }
                let mut pending_children = 0usize;
                for child in children {
                    let result = self.settle_daily(Recipient::Child(child), &through).await?;
                    posted += result.posted_days;
                    pending_children += usize::from(result.first_unfunded_day.is_some());
                }
                return Ok(
                    json!({"posted_days":posted,"through":through,"unfunded_episodes":pending,"unfunded_children":pending_children,"missing_majority_dates":missing_majority_dates}),
                );
            }
            PrenatalAction::Settle { episode, through } => {
                check(&through)?;
                (episode, through)
            }
        };
        tx.commit().await?;
        Ok(json!(
            self.settle_daily(Recipient::Pregnancy(episode), &through)
                .await?
        ))
    }

    async fn settle_daily(
        &self,
        recipient: Recipient,
        through: &str,
    ) -> Result<Settlement, LedgerError> {
        let mut posted = 0u64;
        loop {
            let mut tx = self.pool.begin().await?;
            let (payee, units, next, receipt_sql, subject) = match recipient {
                Recipient::Pregnancy(episode) => {
                    let row = sqlx::query("SELECT mother, daily_units FROM prenatal_registrations WHERE episode=$1 FOR UPDATE")
                .bind(episode).fetch_optional(&mut *tx).await?.ok_or(LedgerError::NotFound)?;
                    // Each committed prefix is contiguous. A failed day has no receipt and is retried first.
                    let next: Option<String> = sqlx::query_scalar(
                "SELECT to_char(d,'YYYY-MM-DD') FROM prenatal_registrations r
                 LEFT JOIN prenatal_closures c USING(episode)
                 CROSS JOIN LATERAL (SELECT coalesce((SELECT max(due_on)+1 FROM prenatal_payments WHERE episode=r.episode),r.registered_on) AS d) n
                 WHERE r.episode=$1 AND d <= $2::text::date AND (c.first_day_outside IS NULL OR d < c.first_day_outside)")
                .bind(episode).bind(through).fetch_optional(&mut *tx).await?;
                    (
                        row.get::<Uuid, _>("mother"),
                        row.get::<i64, _>("daily_units"),
                        next,
                        "INSERT INTO prenatal_payments(episode,due_on,transaction_id) VALUES ($1,$2::text::date,$3)",
                        episode,
                    )
                }
                Recipient::Child(child) => {
                    sqlx::query("SELECT child FROM birth_provisions WHERE child=$1 FOR UPDATE")
                        .bind(child)
                        .fetch_optional(&mut *tx)
                        .await?
                        .ok_or(LedgerError::NotFound)?;
                    let route = sqlx::query("SELECT payee, daily_units,
                        CASE WHEN next_day <= $2::text::date AND (last_day IS NULL OR next_day<=last_day)
                             THEN to_char(next_day,'YYYY-MM-DD') END AS due
                        FROM child_next_recipient WHERE child=$1")
                        .bind(child).bind(through).fetch_one(&mut *tx).await?;
                    (
                        route.get("payee"),
                        route.get("daily_units"),
                        route.get("due"),
                        "INSERT INTO child_payments(child,due_on,transaction_id) VALUES ($1,$2::text::date,$3)",
                        child,
                    )
                }
            };
            let Some(date) = next else {
                tx.commit().await?;
                return Ok(Settlement {
                    posted_days: posted,
                    through: through.to_owned(),
                    first_unfunded_day: None,
                });
            };
            let treasury = sqlx::query_scalar("SELECT id FROM accounts WHERE kind='treasury'")
                .fetch_one(&mut *tx)
                .await?;
            let amount = Amount::parse(&units.to_string()).map_err(LedgerError::Invalid)?;
            let transfer = Transfer {
                from: treasury,
                to: payee,
                amount,
            };
            let id = Uuid::new_v4();
            let payload = json!({"version":1,"transfer":transfer});
            match post(
                &mut tx,
                id,
                &id.to_string(),
                "transfer",
                &payload,
                &transfer,
            )
            .await
            {
                Err(LedgerError::InsufficientFunds) => {
                    tx.rollback().await?;
                    return Ok(Settlement {
                        posted_days: posted,
                        through: through.to_owned(),
                        first_unfunded_day: Some(date),
                    });
                }
                result => result?,
            }
            sqlx::query(receipt_sql)
                .bind(subject)
                .bind(&date)
                .bind(id)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            posted += 1;
        }
    }
}

#[derive(Clone, Copy)]
enum Recipient {
    Pregnancy(Uuid),
    Child(Uuid),
}
