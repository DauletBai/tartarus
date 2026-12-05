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
                return Ok(json!(self.settle_prenatal(episode, &registered_on).await?));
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
                tx.commit().await?;
                let mut posted = 0u64;
                let mut pending = 0usize;
                for episode in cases {
                    let result = self.settle_prenatal(episode, &through).await?;
                    posted += result.posted_days;
                    pending += usize::from(result.first_unfunded_day.is_some());
                }
                return Ok(
                    json!({"posted_days":posted,"through":through,"unfunded_episodes":pending}),
                );
            }
            PrenatalAction::Settle { episode, through } => {
                check(&through)?;
                (episode, through)
            }
        };
        tx.commit().await?;
        Ok(json!(self.settle_prenatal(episode, &through).await?))
    }

    async fn settle_prenatal(
        &self,
        episode: Uuid,
        through: &str,
    ) -> Result<Settlement, LedgerError> {
        let mut posted = 0u64;
        loop {
            let mut tx = self.pool.begin().await?;
            let row = sqlx::query("SELECT mother, daily_units FROM prenatal_registrations WHERE episode=$1 FOR UPDATE")
                .bind(episode).fetch_optional(&mut *tx).await?.ok_or(LedgerError::NotFound)?;
            // Each committed prefix is contiguous. A failed day has no receipt and is retried first.
            let next: Option<String> = sqlx::query_scalar(
                "SELECT to_char(d,'YYYY-MM-DD') FROM prenatal_registrations r
                 LEFT JOIN prenatal_closures c USING(episode)
                 CROSS JOIN LATERAL (SELECT coalesce((SELECT max(due_on)+1 FROM prenatal_payments WHERE episode=r.episode),r.registered_on) AS d) n
                 WHERE r.episode=$1 AND d <= $2::text::date AND (c.first_day_outside IS NULL OR d < c.first_day_outside)")
                .bind(episode).bind(through).fetch_optional(&mut *tx).await?;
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
            let amount = Amount::parse(&row.get::<i64, _>("daily_units").to_string())
                .map_err(LedgerError::Invalid)?;
            let transfer = Transfer {
                from: treasury,
                to: row.get("mother"),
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
            sqlx::query("INSERT INTO prenatal_payments(episode,due_on,transaction_id) VALUES ($1,$2::text::date,$3)")
                .bind(episode).bind(&date).bind(id).execute(&mut *tx).await?;
            tx.commit().await?;
            posted += 1;
        }
    }
}
