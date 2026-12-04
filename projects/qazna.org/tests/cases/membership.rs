use super::*;
use qazna::provisioning::{AllocationRequest, Category};
use serde_json::{Value, json};

fn key(prefix: &str) -> String {
    format!(
        "{prefix}{}{}",
        Uuid::new_v4().simple(),
        Uuid::new_v4().simple()
    )
}

async fn call(
    app: &axum::Router,
    token: &str,
    command: &str,
    data: Option<Value>,
) -> (StatusCode, Value) {
    let req = match data {
        Some(data) => Request::post("/v1/membership")
            .header("content-type", "application/json")
            .header("idempotency-key", command)
            .header("authorization", format!("Bearer {token}"))
            .body(Body::from(data.to_string()))
            .unwrap(),
        None => Request::get("/v1/membership/me")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
    };
    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    assert_eq!(response.headers()["cache-control"], "no-store");
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

// Test the same standing credentials through the browser entry, including its privacy headers.
async fn browser_record(app: &axum::Router, token: &str) -> (StatusCode, String) {
    let request = Request::post("/resident/standing")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(format!("key={token}")))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert!(response.headers().get("set-cookie").is_none());
    let body = String::from_utf8(
        response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(!body.contains(token));
    (status, body)
}

async fn registrar(f: &Fixture, country: &str) -> String {
    let token = key("qr_");
    sqlx::query("INSERT INTO membership_registrars VALUES ($1,sha256(convert_to($2,'UTF8')))")
        .bind(country)
        .bind(&token)
        .execute(&f.pool)
        .await
        .unwrap();
    token
}

#[tokio::test]
#[ignore = "requires isolated PostgreSQL; use scripts/check.py"]
async fn move_preserves_standing_and_postings_under_concurrent_acceptance() {
    let f = Fixture::new().await;
    let app = api::router(f.ledger.clone(), key("operator"));
    let a = registrar(&f, "AA").await;
    let b = registrar(&f, "BB").await;
    let c = registrar(&f, "CC").await;
    let enroll = json!({"action":"enroll","resident":f.resident,"accepted_rules":"qazna-standing-v1","acceptance_ref":Uuid::new_v4()});
    let mut wrong = enroll.clone();
    wrong["accepted_rules"] = json!("unknown");
    assert_eq!(
        call(&app, &a, "wrong", Some(wrong)).await.0,
        StatusCode::BAD_REQUEST
    );
    let enrolled = call(&app, &a, "enroll", Some(enroll.clone())).await;
    assert_eq!(enrolled.0, StatusCode::OK);
    assert_eq!(
        call(&app, &a, "enroll", Some(enroll.clone())).await,
        enrolled
    );
    assert_eq!(
        call(&app, &b, "duplicate", Some(enroll)).await.0,
        StatusCode::CONFLICT
    );
    let read_key = key("qp_");
    let fingerprint: String =
        sqlx::query_scalar("SELECT encode(sha256(convert_to($1,'UTF8')),'hex')")
            .bind(&read_key)
            .fetch_one(&f.pool)
            .await
            .unwrap();
    let access = json!({"action":"set_read_key","resident":f.resident,"scope":"personal",
        "expected_generation":0,"fingerprint":fingerprint,"authority_ref":Uuid::new_v4()});
    assert_eq!(
        call(&app, &a, "personal", Some(access)).await.0,
        StatusCode::OK
    );
    let allocation = AllocationRequest {
        treasury: f.treasury,
        resident: f.resident,
        period: "2026-12-03".into(),
        category: Category::Food,
        amount: Amount::parse("75").unwrap(),
        basis: "Food component of the 100-unit trial basket".into(),
    };
    f.ledger.allocate("food", allocation.clone()).await.unwrap();
    let water = AllocationRequest {
        category: Category::Water,
        amount: Amount::parse("25").unwrap(),
        basis: "Water component of the 100-unit trial basket".into(),
        ..allocation.clone()
    };
    f.ledger.allocate("water", water).await.unwrap();
    assert_eq!(f.balance(f.resident).await, "100");
    f.ledger
        .transfer("earned", f.transfer("150"))
        .await
        .unwrap();
    let tx_count = f.transaction_count().await;
    let request = |dest| json!({"action":"request_move","resident":f.resident,"expected_revision":1,"destination":dest,"request_ref":Uuid::new_v4()});
    assert_eq!(
        call(&app, &a, "nonmember", Some(request("ZZ"))).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        call(&app, &b, "wrong-origin", Some(request("CC"))).await.0,
        StatusCode::FORBIDDEN
    );
    let decision = |movement: &Value, accept| json!({"action":"decide_move","movement":movement["movement"],"accept":accept,"decision_ref":Uuid::new_v4()});
    let (_, withdrawn) = call(&app, &a, "request-0", Some(request("BB"))).await;
    assert_eq!(
        call(&app, &a, "withdraw", Some(decision(&withdrawn, false)))
            .await
            .1["responsible_country"],
        "AA"
    );
    assert_eq!(
        call(&app, &b, "late", Some(decision(&withdrawn, true)))
            .await
            .0,
        StatusCode::CONFLICT
    );
    let (_, first) = call(&app, &a, "request-b", Some(request("BB"))).await;
    let (_, other) = call(&app, &a, "request-c", Some(request("CC"))).await;
    assert_eq!(first["responsible_country"], "AA");
    assert_eq!(
        call(&app, &a, "self-approve", Some(decision(&first, true)))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    let yes_b = decision(&first, true);
    let yes_c = decision(&other, true);
    let (rb, rc) = tokio::join!(
        call(&app, &b, "accept-b", Some(yes_b.clone())),
        call(&app, &c, "accept-c", Some(yes_c.clone()))
    );
    let (winner, loser, reg, id, data) = if rb.0 == StatusCode::OK {
        (rb, rc, &b, "accept-b", yes_b)
    } else {
        (rc, rb, &c, "accept-c", yes_c)
    };
    assert_eq!(winner.0, StatusCode::OK);
    assert_eq!(loser.0, StatusCode::CONFLICT);
    assert_eq!(winner.1["revision"], 2);
    let restarted = api::router(Ledger::new(f.pool.clone()), key("operator"));
    let (status, standing) = call(&restarted, &read_key, "", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        standing["responsible_country"],
        winner.1["responsible_country"]
    );
    assert_eq!(standing["resident"], json!(f.resident));
    let (code, page) = browser_record(&restarted, &read_key).await;
    assert_eq!(code, StatusCode::OK);
    assert!(page.contains(&f.resident.to_string()));
    assert!(page.contains(&format!(
        "<dd>{}</dd>",
        standing["responsible_country"].as_str().unwrap()
    )));
    assert!(page.contains("<dd>2</dd>"));
    assert_eq!(call(&app, reg, id, Some(data)).await, winner);
    assert!(matches!(
        f.ledger.allocate("repeat-food", allocation).await,
        Err(LedgerError::AllocationConflict)
    ));
    assert_eq!(f.balance(f.resident).await, "250");
    assert_eq!(f.transaction_count().await, tx_count);
}

#[tokio::test]
#[ignore = "requires isolated PostgreSQL; use scripts/check.py"]
async fn assisted_access_recovers_and_revokes_without_changing_membership() {
    let f = Fixture::new().await;
    let app = api::router(f.ledger.clone(), key("operator"));
    let a = registrar(&f, "AA").await;
    let outsider = registrar(&f, "BB").await;
    let resident = Uuid::new_v4();
    let enroll = json!({"action":"enroll","resident":resident,"accepted_rules":"qazna-standing-v1","acceptance_ref":Uuid::new_v4()});
    assert_eq!(
        call(&app, &a, "enroll", Some(enroll)).await.0,
        StatusCode::OK
    );
    let set = |scope, generation, hash: Option<String>, date: Option<&str>| {
        json!({"action":"set_read_key",
        "resident":resident,"scope":scope,"expected_generation":generation,"fingerprint":hash,"expires_on":date,"authority_ref":Uuid::new_v4()})
    };
    let personal = key("qp_");
    let replacement = key("qp_");
    let delegate = key("qp_");
    let expired = key("qp_");
    for (scope, generation, token, date, id) in [
        ("personal", 0, &personal, None, "personal"),
        ("representative", 0, &expired, Some("2000-01-01"), "expired"),
        (
            "representative",
            1,
            &delegate,
            Some("2099-01-01"),
            "delegate",
        ),
        ("personal", 1, &replacement, None, "recover"),
    ] {
        let hash: String = sqlx::query_scalar("SELECT encode(sha256(convert_to($1,'UTF8')),'hex')")
            .bind(token)
            .fetch_one(&f.pool)
            .await
            .unwrap();
        let update = set(scope, generation, Some(hash), date);
        assert_eq!(
            call(&app, &outsider, id, Some(update.clone())).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(call(&app, &a, id, Some(update)).await.0, StatusCode::OK);
        let (code, page) = browser_record(&app, token).await;
        if id == "expired" {
            assert_eq!(code, StatusCode::FORBIDDEN);
            assert!(!page.contains(&resident.to_string()));
            assert_eq!(call(&app, token, "", None).await.0, StatusCode::FORBIDDEN);
        } else {
            assert_eq!(code, StatusCode::OK);
            assert!(page.contains(&resident.to_string()));
            assert!(page.contains(if scope == "personal" {
                "<dd>Resident</dd>"
            } else {
                "<dd>Authorized representative</dd>"
            }));
            assert_eq!(
                call(&app, token, "", None).await.1["resident"],
                json!(resident)
            );
        }
    }
    assert_eq!(
        call(&app, &personal, "", None).await.0,
        StatusCode::FORBIDDEN
    );
    let revoke = set("representative", 2, None, None);
    assert_eq!(
        call(&app, &delegate, "attempt", Some(revoke.clone()))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&app, &a, "revoke", Some(revoke)).await.0,
        StatusCode::OK
    );
    assert_eq!(
        call(&app, &delegate, "", None).await.0,
        StatusCode::FORBIDDEN
    );
    for invalid in [&personal, &delegate, &a, &key("qp_")] {
        let (code, page) = browser_record(&app, invalid).await;
        assert_eq!(code, StatusCode::FORBIDDEN);
        assert!(!page.contains(&resident.to_string()));
    }
    let (status, view) = call(&app, &replacement, "", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(view["revision"], 1);
    assert_eq!(f.balance(resident).await, "0");
}
