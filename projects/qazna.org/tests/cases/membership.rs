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
    browser_form(app, "/resident/standing", token, "").await
}

async fn browser_form(
    app: &axum::Router,
    path: &str,
    token: &str,
    fields: &str,
) -> (StatusCode, String) {
    let request = Request::post(path)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(format!("key={token}{fields}")))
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

async fn work_confirmation(
    app: &axum::Router,
    token: &str,
    id: &str,
    request: &Value,
) -> StatusCode {
    let response = app
        .clone()
        .oneshot(
            Request::post("/v1/work-accruals")
                .header("authorization", format!("Bearer {token}"))
                .header("idempotency-key", id)
                .header("content-type", "application/json")
                .body(Body::from(request.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    response.status()
}

#[tokio::test]
#[ignore = "requires isolated PostgreSQL; use scripts/check.py"]
async fn personal_statement_is_scoped_dated_and_corrects_earnings_without_posting() {
    let f = Fixture::new().await;
    let operator = key("operator");
    let app = api::router(f.ledger.clone(), operator.clone());
    let desk = registrar(&f, "AA").await;
    let other = Uuid::new_v4();
    for resident in [f.resident, other] {
        assert_eq!(
            call(
                &app,
                &desk,
                &resident.to_string(),
                Some(json!({"action":"enroll","resident":resident,
        "accepted_rules":"qazna-standing-v1","acceptance_ref":Uuid::new_v4()}))
            )
            .await
            .0,
            StatusCode::OK
        );
    }
    let scope_key = |resident, scope: &'static str, date: Option<&'static str>| {
        let app = &app;
        let f = &f;
        let desk = &desk;
        async move {
            let token = key("qp_");
            let hash: String =
                sqlx::query_scalar("SELECT encode(sha256(convert_to($1,'UTF8')),'hex')")
                    .bind(&token)
                    .fetch_one(&f.pool)
                    .await
                    .unwrap();
            let status=call(app,desk,&Uuid::new_v4().to_string(),Some(json!({"action":"set_read_key",
                "resident":resident,"scope":scope,"expected_generation":0,"fingerprint":hash,"expires_on":date,"authority_ref":Uuid::new_v4()}))).await.0;
            (status, token)
        }
    };
    let (code, personal) = scope_key(f.resident, "personal_statement", None).await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(
        scope_key(f.resident, "representative_statement", None)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    let (_, delegate) = scope_key(f.resident, "representative_statement", Some("2099-01-01")).await;
    let (_, standing) = scope_key(f.resident, "representative", Some("2099-01-01")).await;
    let (_, other_key) = scope_key(other, "personal_statement", None).await;
    let view = |token| browser_form(&app, "/resident/statement", token, "&period=2026-12-03");
    assert_eq!(view(&standing).await.0, StatusCode::FORBIDDEN);
    assert_eq!(
        browser_record(&app, &delegate).await.0,
        StatusCode::FORBIDDEN
    );
    let unit = Uuid::new_v4();
    sqlx::query("INSERT INTO provisioning_units VALUES ($1,NULL,'Desk','Food provision','Study')")
        .bind(unit)
        .execute(&f.pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO needs VALUES ($1,$2,$3,'2026-12-03','food','kg',4,'Assessed need')")
        .bind(Uuid::new_v4())
        .bind(f.resident)
        .bind(unit)
        .execute(&f.pool)
        .await
        .unwrap();
    f.ledger
        .allocate(
            "base",
            AllocationRequest {
                treasury: f.treasury,
                resident: f.resident,
                period: "2026-12-03".into(),
                category: Category::Food,
                amount: Amount::parse("100").unwrap(),
                basis: "Full assessed basket".into(),
            },
        )
        .await
        .unwrap();
    let initial = json!({"work_ref":Uuid::new_v4(),"resident":f.resident,"period":"2026-12-03",
        "units_per_hour":"25","hours":4,"expected_revision":0,"confirmation_ref":Uuid::new_v4()});
    assert_eq!(
        work_confirmation(&app, &delegate, "forbidden", &initial).await,
        StatusCode::UNAUTHORIZED
    );
    for _ in 0..2 {
        assert_eq!(
            work_confirmation(&app, &operator, "work", &initial).await,
            StatusCode::OK
        );
    }
    let mut edit = initial.clone();
    edit["expected_revision"] = json!(1);
    edit["hours"] = json!(6);
    edit["confirmation_ref"] = json!(Uuid::new_v4());
    let (a, b) = tokio::join!(
        work_confirmation(&app, &operator, "fix1", &edit),
        work_confirmation(&app, &operator, "fix2", &edit)
    );
    assert!(matches!(
        (a, b),
        (StatusCode::OK, StatusCode::CONFLICT) | (StatusCode::CONFLICT, StatusCode::OK)
    ));
    assert_eq!(f.balance(f.resident).await, "100");
    let mut changed_terms = edit.clone();
    changed_terms["expected_revision"] = json!(2);
    changed_terms["units_per_hour"] = json!("26");
    changed_terms["confirmation_ref"] = json!(Uuid::new_v4());
    assert_eq!(
        work_confirmation(&app, &operator, "changed-rate", &changed_terms).await,
        StatusCode::CONFLICT
    );
    let (status, expired) = scope_key(other, "representative_statement", Some("2000-01-01")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(view(&expired).await.0, StatusCode::FORBIDDEN);
    let (code, page) = view(&personal).await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(view(&delegate).await.1, page);
    for expected in [
        "food · 4 kg",
        "food · 100 units of measure",
        "150 units",
        "Revision 2",
        "No jointly confirmed deliveries",
    ] {
        assert!(page.contains(expected), "{expected}");
    }
    let (code, page) = view(&other_key).await;
    assert_eq!(code, StatusCode::OK);
    assert!(page.contains("No confirmed hours"));
    assert!(!page.contains(&f.resident.to_string()));
    assert!(
        browser_form(&app, "/resident/statement", &personal, "&period=2026-12-04")
            .await
            .1
            .contains("No allocations recorded")
    );

    // Two signatures can be on different UTC dates. Later disputes change evidence status.
    let producer = Uuid::new_v4();
    sqlx::query("INSERT INTO accounts(id,kind) VALUES ($1,'producer')")
        .bind(producer)
        .execute(&f.pool)
        .await
        .unwrap();
    let resource = Uuid::new_v4();
    f.ledger
        .create_resource(
            "stock",
            qazna::provisioning::ResourceRequest {
                id: resource,
                producer,
                category: Category::Food,
                unit: "kg".into(),
                quantity: Amount::parse("4").unwrap(),
                unit_measure: Amount::parse("1").unwrap(),
                basis: "Recorded stock".into(),
            },
        )
        .await
        .unwrap();
    let reservation = f
        .ledger
        .reserve(
            "hold",
            qazna::provisioning::ReservationRequest {
                resident: f.resident,
                resource,
                quantity: Amount::parse("2").unwrap(),
                basis: "Delivery".into(),
            },
        )
        .await
        .unwrap();
    for (role, account) in [("custodian", producer), ("recipient", f.resident)] {
        sqlx::query("INSERT INTO evidence_principals VALUES ($1,$2,$3,'desk')")
            .bind(Uuid::new_v4())
            .bind(account)
            .bind(role)
            .execute(&f.pool)
            .await
            .unwrap();
    }
    let evidence = |account, decision: &'static str, stamp: &'static str| {
        sqlx::query("INSERT INTO evidence_statements(id,principal_id,reservation_id,decision,quantity,evidence_sha256,basis,created_at)
            SELECT $1,id,$2,$3,2,repeat('a',64),'confirmation',$4::text::timestamptz FROM evidence_principals WHERE account_id=$5")
            .bind(Uuid::new_v4()).bind(reservation.id).bind(decision).bind(stamp).bind(account).execute(&f.pool)
    };
    evidence(producer, "confirm", "2026-12-02 23:59Z")
        .await
        .unwrap();
    assert!(
        view(&personal)
            .await
            .1
            .contains("No jointly confirmed deliveries")
    );
    evidence(f.resident, "confirm", "2026-12-03 00:01Z")
        .await
        .unwrap();
    assert!(view(&personal).await.1.contains("food · 2 kg · Confirmed"));
    assert!(
        view(&other_key)
            .await
            .1
            .contains("No jointly confirmed deliveries")
    );
    evidence(f.resident, "dispute", "2026-12-04 09:00Z")
        .await
        .unwrap();
    assert!(view(&personal).await.1.contains("food · 2 kg · Disputed"));
    assert_eq!(call(&app,&desk,"revoke-detail",Some(json!({"action":"set_read_key","resident":f.resident,
        "scope":"representative_statement","expected_generation":1,"fingerprint":null,"authority_ref":Uuid::new_v4()}))).await.0,StatusCode::OK);
    assert_eq!(view(&delegate).await.0, StatusCode::FORBIDDEN);
    assert_eq!(view(&personal).await.0, StatusCode::OK);
    assert_eq!(browser_record(&app, &standing).await.0, StatusCode::OK);
}
