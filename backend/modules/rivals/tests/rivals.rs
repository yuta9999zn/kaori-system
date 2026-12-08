//! Kiểm thử của module `rivals` trên Postgres thật: các bất biến N3 của khuôn
//! module, cộng nghiệp vụ (PLAN-RIVALS mục 8).
//!
//! Cần Postgres: `cargo test -p kaori-mod-rivals -- --include-ignored` với ba
//! biến `KAORI_TEST_*` (xem `kaori_module::testkit`).

use std::io::Cursor;
use std::sync::{Arc, Mutex};

use axum::http::{header, Method, StatusCode};
use calamine::{Data, Reader, Xlsx};
use chrono::{Duration, NaiveDate, Utc};
use kaori_auth::Role;
use kaori_infra::weather::{DailyWeather, Fixed, PlaceHit, Weather};
use kaori_module::testkit::TestEnv;
use kaori_module::{Registry, Services};
use serde_json::{json, Value};

fn registry() -> Registry {
    Registry::new(vec![Box::new(kaori_mod_rivals::Rivals)]).unwrap_or_else(|e| panic!("{e:?}"))
}

const SHOPS: &str = "/api/v1/rivals/shops";
const DAYS: &str = "/api/v1/rivals/days";
const SETTINGS: &str = "/api/v1/rivals/settings";
const FACTORS: &str = "/api/v1/rivals/factors";
const WEATHER: &str = "/api/v1/rivals/weather";

fn id_of(v: &Value) -> String {
    v["id"].as_str().unwrap_or_default().to_string()
}

fn day(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_default()
}

/// Thứ Hai đầu các tuần thử.
const MONDAY: &str = "2026-06-01";

async fn new_shop(env: &TestEnv, token: &str, body: Value) -> String {
    let (s, v) = env.call(Method::POST, SHOPS, Some(token), Some(body)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    id_of(&v)
}

async fn save(env: &TestEnv, token: &str, d: NaiveDate, entries: Value) -> (StatusCode, Value) {
    env.call(
        Method::POST,
        &format!("{DAYS}/{d}"),
        Some(token),
        Some(json!({ "entries": entries })),
    )
    .await
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

// ---------------------------------------------------------------- N3

#[tokio::test]
#[ignore = "cần Postgres"]
async fn n3_the_module_is_isolated_and_every_route_needs_a_session() {
    let reg = registry();
    let env = TestEnv::start(&reg).await;
    env.check_tables(&reg).await;
    env.check_routes(&reg).await;
    env.drop().await;
}

#[test]
fn n3_the_source_does_not_touch_session_variables_or_escape_rls() {
    let bad = kaori_module::testkit::check_source(env!("CARGO_MANIFEST_DIR"));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_service_the_module_did_not_declare_is_refused_at_assembly() {
    let services = Services::builder()
        .insert("rivals", String::from("không khai"))
        .unwrap_or_else(|p| panic!("{p:?}"))
        .build();
    assert!(registry().check_services(&services).is_err());
    let weather: Weather = Arc::new(Fixed::default());
    let wrong_module = Services::builder()
        .insert("sample", weather)
        .unwrap_or_else(|p| panic!("{p:?}"))
        .build();
    assert!(registry().check_services(&wrong_module).is_err(), "module chưa đăng ký");
}

// ---------------------------------------------------------------- K-1

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k1_someone_with_two_enterprises_only_works_in_the_current_one() {
    // MANAGER ở công ty con, VIEWER ở công ty mẹ: RLS cho thấy cả hai pháp nhân
    // trong phạm vi, nên module phải lọc theo pháp nhân đang làm việc.
    let env = TestEnv::start(&registry()).await;
    let email = env
        .user_in(&[(env.ent_a, Role::Viewer), (env.ent_a_child, Role::Manager)])
        .await;
    let at_child = env.login(&email, env.ent_a_child).await;
    let at_parent = env.login(&email, env.ent_a).await;
    let parent_op = env.user(env.ent_a, Role::Operator).await;
    let child_shop = new_shop(&env, &at_child, json!({ "name": "Quán con", "is_own": true })).await;
    let parent_shop = new_shop(&env, &parent_op, json!({ "name": "Của mẹ" })).await;

    let (_, v) = env.call(Method::GET, SHOPS, Some(&at_parent), None).await;
    let names: Vec<Value> = v
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|r| r["name"].clone())
        .collect();
    assert_eq!(
        names,
        vec![json!("Của mẹ")],
        "chỉ thấy quán của pháp nhân đang làm việc"
    );
    for (method, body) in [(Method::GET, None), (Method::PATCH, Some(json!({ "name": "x" })))] {
        let (s, _) = env
            .call(method.clone(), &format!("{SHOPS}/{child_shop}"), Some(&at_parent), body)
            .await;
        assert!(
            s == StatusCode::NOT_FOUND || s == StatusCode::FORBIDDEN,
            "{method}: {s}"
        );
    }
    // Ghi số liệu của mẹ vào quán của con: như quán không tồn tại.
    let (s, v) = save(
        &env,
        &parent_op,
        day(MONDAY),
        json!([{ "shop_id": child_shop, "bags": 3 }]),
    )
    .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::NOT_FOUND, json!("RIVALS.SHOP_NOT_FOUND"))
    );
    let (s, _) = env
        .call(Method::GET, &format!("{SHOPS}/{parent_shop}"), Some(&at_child), None)
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // Số khách thật của quán con không đi vào phép hiệu chỉnh của mẹ.
    for k in 0..28 {
        let d = day(MONDAY) + Duration::days(k);
        let (s, v) = save(
            &env,
            &at_child,
            d,
            json!([{ "shop_id": child_shop, "bags": 2, "customers": 20 }]),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let (_, v) = env.call(Method::GET, SETTINGS, Some(&at_child), None).await;
    assert_eq!(v["calibration"]["weeks"], json!(4), "{v}");
    let (_, v) = env.call(Method::GET, SETTINGS, Some(&at_parent), None).await;
    assert_eq!(v["calibration"]["weeks"], json!(0), "{v}");
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k1_another_customer_can_neither_see_nor_touch_a_shop() {
    let env = TestEnv::start(&registry()).await;
    let a = env.user(env.ent_a, Role::Manager).await;
    let b = env.user(env.ent_b, Role::Manager).await;
    let id = new_shop(&env, &a, json!({ "name": "Của A" })).await;
    let (s, v) = save(&env, &a, day(MONDAY), json!([{ "shop_id": id, "bags": 4 }])).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    let (s, v) = env.call(Method::GET, SHOPS, Some(&b), None).await;
    assert_eq!((s, v.as_array().map(Vec::len)), (StatusCode::OK, Some(0)));
    for (method, body) in [(Method::GET, None), (Method::PATCH, Some(json!({ "name": "B sửa" })))] {
        let (s, _) = env.call(method.clone(), &format!("{SHOPS}/{id}"), Some(&b), body).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{method}: như không tồn tại");
    }
    let (s, _) = save(&env, &b, day(MONDAY), json!([{ "shop_id": id, "bags": 9 }])).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = env
        .call(Method::DELETE, &format!("{DAYS}/{MONDAY}/shops/{id}"), Some(&b), None)
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_, v) = env
        .call(
            Method::GET,
            &format!("/api/v1/rivals/board?from={MONDAY}&to={MONDAY}"),
            Some(&b),
            None,
        )
        .await;
    assert_eq!(v["shops"], json!([]), "{v}");
    let (_, v) = env
        .call(
            Method::GET,
            &format!("/api/v1/rivals/board?from={MONDAY}&to={MONDAY}"),
            Some(&a),
            None,
        )
        .await;
    assert_eq!(v["days"][0]["cells"][0]["bags"], json!(4), "của A còn nguyên");
    env.drop().await;
}

// ---------------------------------------------------------------- Quán

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_shop_is_created_renamed_archived_and_restored_with_an_audit_trail() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let mgr = env.user(env.ent_a, Role::Manager).await;

    let (s, v) = env
        .call(
            Method::POST,
            SHOPS,
            Some(&op),
            Some(json!({ "name": "  Quán Sakura  ", "delivery": "daily" })),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(
        (
            v["name"].clone(),
            v["is_own"].clone(),
            v["multiplier"].clone(),
            v["delivery"].clone()
        ),
        (json!("Quán Sakura"), json!(false), json!(1.0), json!("daily"))
    );
    let id = id_of(&v);
    let (s, v) = env
        .call(Method::POST, SHOPS, Some(&op), Some(json!({ "name": "quán sakura" })))
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.SHOP_NAME_TAKEN"))
    );

    // Quán mình và hệ số điều khiển phép hiệu chỉnh: chỉ người quản lý.
    for body in [
        json!({ "name": "RJ", "is_own": true }),
        json!({ "name": "X", "multiplier": 2 }),
    ] {
        let (s, v) = env.call(Method::POST, SHOPS, Some(&op), Some(body)).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::FORBIDDEN, json!("AUTH.PERMISSION_DENIED"))
        );
    }
    let (s, _) = env
        .call(
            Method::PATCH,
            &format!("{SHOPS}/{id}"),
            Some(&op),
            Some(json!({ "is_own": true })),
        )
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let rj = new_shop(&env, &mgr, json!({ "name": "RJ", "is_own": true, "multiplier": 1.5 })).await;

    let (s, v) = env
        .call(
            Method::PATCH,
            &format!("{SHOPS}/{id}"),
            Some(&op),
            Some(json!({ "archived": true })),
        )
        .await;
    assert_eq!((s, v["archived"].clone()), (StatusCode::OK, json!(true)), "{v}");
    let (s, v) = save(&env, &op, day(MONDAY), json!([{ "shop_id": id, "bags": 3 }])).await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.SHOP_ARCHIVED"))
    );
    let (_, v) = env
        .call(Method::GET, &format!("{SHOPS}?archived=true"), Some(&op), None)
        .await;
    assert_eq!(v.as_array().map(Vec::len), Some(1));
    let (_, v) = env.call(Method::GET, SHOPS, Some(&op), None).await;
    assert_eq!(
        v.as_array().map(|a| a.iter().map(id_of).collect::<Vec<_>>()),
        Some(vec![rj.clone()])
    );
    let (s, v) = env
        .call(
            Method::PATCH,
            &format!("{SHOPS}/{id}"),
            Some(&op),
            Some(json!({ "archived": false, "note": "Quay lại" })),
        )
        .await;
    assert_eq!(
        (s, v["archived"].clone(), v["note"].clone()),
        (StatusCode::OK, json!(false), json!("Quay lại"))
    );

    let n = env
        .count(&format!(
            "SELECT count(*) FROM audit_log WHERE action = 'rivals.shop_update' AND target_id = '{id}' \
               AND details->'fields' = '[\"note\", \"archived\"]'::jsonb"
        ))
        .await;
    assert_eq!(n, 1, "nhật ký ghi tên trường đã đổi, không ghi giá trị");
    let n = env
        .count(&format!(
            "SELECT count(*) FROM audit_log WHERE action = 'rivals.shop_create' AND enterprise_id = '{}'",
            env.ent_a
        ))
        .await;
    assert_eq!(n, 2);
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_hundred_shops_is_the_limit_and_restoring_one_counts() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let mut first = String::new();
    for i in 0..100 {
        let id = new_shop(&env, &op, json!({ "name": format!("Quán {i}") })).await;
        if i == 0 {
            first = id;
        }
    }
    let (s, v) = env
        .call(Method::POST, SHOPS, Some(&op), Some(json!({ "name": "Thứ 101" })))
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.SHOP_LIMIT"))
    );
    let (s, _) = env
        .call(
            Method::PATCH,
            &format!("{SHOPS}/{first}"),
            Some(&op),
            Some(json!({ "archived": true })),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    new_shop(&env, &op, json!({ "name": "Thứ 101" })).await;
    let (s, v) = env
        .call(
            Method::PATCH,
            &format!("{SHOPS}/{first}"),
            Some(&op),
            Some(json!({ "archived": false })),
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.SHOP_LIMIT"))
    );
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_viewer_reads_an_operator_enters_and_only_a_manager_sets_the_ratio() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let viewer = env.user(env.ent_a, Role::Viewer).await;
    let id = new_shop(&env, &op, json!({ "name": "Quán" })).await;

    let (s, _) = env
        .call(Method::GET, &format!("{SHOPS}/{id}"), Some(&viewer), None)
        .await;
    assert_eq!(s, StatusCode::OK);
    let d = day(MONDAY);
    let forbidden = [
        (
            Method::POST,
            SHOPS.to_string(),
            Some(json!({ "name": "Không được" })),
            &viewer,
        ),
        (
            Method::POST,
            format!("{DAYS}/{d}"),
            Some(json!({ "entries": [{ "shop_id": id, "bags": 1 }] })),
            &viewer,
        ),
        (
            Method::PATCH,
            SETTINGS.to_string(),
            Some(json!({ "manual_ratio": 3 })),
            &op,
        ),
        (
            Method::POST,
            format!("{WEATHER}/refresh"),
            Some(json!({ "from": d, "to": d })),
            &op,
        ),
        (Method::GET, "/api/v1/rivals/places?q=Hanoi".to_string(), None, &op),
    ];
    for (method, path, body, who) in forbidden {
        let (s, v) = env.call(method.clone(), &path, Some(who), body).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::FORBIDDEN, json!("AUTH.PERMISSION_DENIED")),
            "{method} {path}"
        );
    }
    let (s, _) = env.call(Method::GET, SHOPS, None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    env.drop().await;
}

// ---------------------------------------------------------------- K-13, dữ liệu vào

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_a_create_needs_a_key_and_a_retry_with_the_same_key_creates_one_shop() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let body = json!({ "name": "Một lần thôi" });
    let (s, v, _) = env.send(Method::POST, SHOPS, Some(&op), Some(body.clone()), None).await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::BAD_REQUEST, json!("IDEMPOTENCY.KEY_REQUIRED"))
    );
    let (s1, v1, _) = env
        .send(
            Method::POST,
            SHOPS,
            Some(&op),
            Some(body.clone()),
            Some("tao-quan-0001"),
        )
        .await;
    let (s2, v2, h2) = env
        .send(Method::POST, SHOPS, Some(&op), Some(body), Some("tao-quan-0001"))
        .await;
    assert_eq!((s1, s2), (StatusCode::CREATED, StatusCode::CREATED));
    assert_eq!(v1["data"]["id"], v2["data"]["id"], "trả lại kết quả lần đầu");
    assert_eq!(
        h2.get("idempotency-replayed").and_then(|h| h.to_str().ok()),
        Some("true")
    );
    let n = env
        .count(&format!(
            "SELECT count(*) FROM rivals_shops WHERE enterprise_id = '{}'",
            env.ent_a
        ))
        .await;
    assert_eq!(n, 1);
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn bad_input_is_a_field_error_and_lists_are_paged() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    for body in [
        json!({ "name": "   " }),
        json!({ "name": "x".repeat(201) }),
        json!({ "name": "Quán", "note": "x".repeat(2001) }),
        json!({ "name": "a\u{0007}b" }),
    ] {
        let (s, v) = env.call(Method::POST, SHOPS, Some(&op), Some(body)).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::UNPROCESSABLE_ENTITY, json!("VALIDATION.INVALID_FIELD")),
            "{v}"
        );
        assert!(
            v["errors"].as_array().is_some_and(|e| !e.is_empty()),
            "nêu trường sai: {v}"
        );
    }
    let (s, _) = env
        .call(Method::POST, SHOPS, Some(&op), Some(json!({ "name": "Quán", "la": 1 })))
        .await;
    assert!(s.is_client_error(), "trường lạ bị từ chối: {s}");
    let id = new_shop(&env, &op, json!({ "name": "Để sửa" })).await;
    let (s, v) = env
        .call(Method::PATCH, &format!("{SHOPS}/{id}"), Some(&op), Some(json!({})))
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("VALIDATION.EMPTY_CHANGE"))
    );
    let (s, _) = env
        .call(
            Method::PATCH,
            &format!("{SHOPS}/{id}"),
            Some(&op),
            Some(json!({ "name": null })),
        )
        .await;
    assert!(s.is_client_error(), "tên không nhận null: {s}");

    let d = day(MONDAY);
    for (entries, field) in [
        (json!([{ "shop_id": id, "bags": -1 }]), "entries[0].bags"),
        (
            json!([{ "shop_id": id, "bags": 1 }, { "shop_id": id, "bags": 2 }]),
            "entries[1].shop_id",
        ),
        (json!([]), "entries"),
    ] {
        let (s, v) = save(&env, &op, d, entries).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
        assert_eq!(v["errors"][0]["field"], json!(field), "{v}");
    }
    let (s, v) = save(
        &env,
        &op,
        d + Duration::days(4000),
        json!([{ "shop_id": id, "bags": 1 }]),
    )
    .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("RIVALS.DAY_OUT_OF_RANGE"))
    );
    for q in ["from=2026-06-01&to=2026-09-30", "from=2026-06-02&to=2026-06-01"] {
        let (s, v) = env
            .call(Method::GET, &format!("/api/v1/rivals/board?{q}"), Some(&op), None)
            .await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::UNPROCESSABLE_ENTITY, json!("RIVALS.RANGE_INVALID")),
            "{q}"
        );
    }
    let (s, v, _) = env
        .send(Method::GET, &format!("{SHOPS}?cursor=hong"), Some(&op), None, None)
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("PAGE.CURSOR_INVALID"))
    );
    for i in 0..2 {
        new_shop(&env, &op, json!({ "name": format!("Quán {i}") })).await;
    }
    let (_, page1, _) = env
        .send(Method::GET, &format!("{SHOPS}?limit=2"), Some(&op), None, None)
        .await;
    let names: Vec<Value> = page1["data"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|r| r["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("Quán 1"), json!("Quán 0")], "mới nhất trước");
    let cursor = page1["meta"]["next_cursor"].as_str().unwrap_or_default().to_string();
    let (_, page2, _) = env
        .send(
            Method::GET,
            &format!("{SHOPS}?limit=2&cursor={cursor}"),
            Some(&op),
            None,
            None,
        )
        .await;
    assert_eq!(page2["data"].as_array().map(Vec::len), Some(1));
    env.drop().await;
}

// ---------------------------------------------------------------- Nghiệp vụ

#[tokio::test]
#[ignore = "cần Postgres"]
async fn daily_ice_entries_calibrate_the_ratio_and_estimate_customers() {
    let env = TestEnv::start(&registry()).await;
    let mgr = env.user(env.ent_a, Role::Manager).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let rj = new_shop(&env, &mgr, json!({ "name": "RJ", "is_own": true })).await;
    let a = new_shop(&env, &op, json!({ "name": "Đối thủ A", "delivery": "daily" })).await;
    let b = new_shop(&env, &op, json!({ "name": "Đối thủ B" })).await;

    // Số khách thật chỉ ghi cho quán mình; cả ngày bị từ chối, không ghi dòng nào.
    let monday = day(MONDAY);
    let (s, v) = save(
        &env,
        &op,
        monday,
        json!([{ "shop_id": rj, "bags": 7, "customers": 20 }, { "shop_id": a, "bags": 5, "customers": 9 }]),
    )
    .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("RIVALS.CUSTOMERS_OWN_ONLY"))
    );
    assert_eq!(v["errors"][0]["field"], json!("entries[1].customers"));
    assert_eq!(env.count("SELECT count(*) FROM rivals_daily").await, 0);

    // Bốn tuần trọn: RJ 140 khách và 14 túi mỗi tuần (mua hai đợt) → 10 khách/túi.
    for k in 0..28 {
        let d = monday + Duration::days(k);
        let rj_bags = if k % 7 == 0 || k % 7 == 3 { 7 } else { 0 };
        let b_bags = if k % 7 == 2 { 21 } else { 0 };
        let (s, v) = save(
            &env,
            &op,
            d,
            json!([
                { "shop_id": rj, "bags": rj_bags, "customers": 20 },
                { "shop_id": a, "bags": 5 },
                { "shop_id": b, "bags": b_bags },
            ]),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let (_, v) = env.call(Method::GET, SETTINGS, Some(&op), None).await;
    assert_eq!(
        (
            v["calibration"]["weeks"].clone(),
            v["effective"]["source"].clone(),
            num(&v["effective"]["ratio"])
        ),
        (json!(4), json!("calibrated"), 10.0),
        "{v}"
    );

    let last = monday + Duration::weeks(3);
    let (s, v) = env
        .call(
            Method::GET,
            &format!("/api/v1/rivals/board?from={last}&to={}", last + Duration::days(6)),
            Some(&op),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let cell = |shop: &str| {
        v["days"][0]["cells"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .find(|c| c["shop_id"] == json!(shop))
    };
    assert_eq!(
        cell(&a).map(|c| c["estimate"]["customers"].clone()),
        Some(json!(50)),
        "5 túi × 10"
    );
    assert_eq!(
        cell(&b).map(|c| c["estimate"].clone()),
        Some(Value::Null),
        "nhận theo đợt: không ước tính theo ngày"
    );
    assert_eq!(cell(&rj).map(|c| c["customers"].clone()), Some(json!(20)));
    let week = v["weeks"][0]["cells"].as_array().cloned().unwrap_or_default();
    let wb = week
        .iter()
        .find(|c| c["shop_id"] == json!(b))
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        (wb["complete"].clone(), wb["estimate"]["customers"].clone()),
        (json!(true), json!(210))
    );
    let shares: f64 = week.iter().map(|c| num(&c["share"])).sum();
    assert!((shares - 1.0).abs() < 1e-9, "thị phần cộng lại bằng 1: {shares}");

    // Không bỏ cờ quán mình khi còn số khách thật.
    let (s, v) = env
        .call(
            Method::PATCH,
            &format!("{SHOPS}/{rj}"),
            Some(&mgr),
            Some(json!({ "is_own": false })),
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.SHOP_HAS_CUSTOMERS"))
    );

    // Xoá một ngày: tuần đó không còn trọn, hiệu chỉnh còn 3 tuần → dùng tỉ lệ tự đặt.
    let path = format!("{DAYS}/{last}/shops/{rj}");
    let (s, _) = env.call(Method::DELETE, &path, Some(&op), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = env.call(Method::DELETE, &path, Some(&op), None).await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::NOT_FOUND, json!("RIVALS.ENTRY_NOT_FOUND"))
    );
    let (s, v) = env
        .call(
            Method::PATCH,
            SETTINGS,
            Some(&mgr),
            Some(json!({ "ratio_mode": "manual" })),
        )
        .await;
    assert_eq!(
        (s, v["errors"][0]["field"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("manual_ratio"))
    );
    let (s, v) = env
        .call(Method::PATCH, SETTINGS, Some(&mgr), Some(json!({ "manual_ratio": 3 })))
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        (
            v["calibration"]["weeks"].clone(),
            v["effective"]["source"].clone(),
            v["effective"]["reason"].clone()
        ),
        (json!(3), json!("manual"), json!("calibration_insufficient"))
    );
    let n = env
        .count("SELECT count(*) FROM audit_log WHERE action = 'rivals.day_save' AND details->>'count' = '3'")
        .await;
    assert_eq!(n, 28);
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn analysis_separates_daily_and_weekly_shops_and_explains_a_rainy_day() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let shops: Vec<String> = {
        let mut v = Vec::new();
        for n in ["A", "B", "C"] {
            v.push(new_shop(&env, &op, json!({ "name": n, "delivery": "daily" })).await);
        }
        v
    };
    let monday = day(MONDAY);
    for k in 0..5 {
        let d = monday + Duration::weeks(k);
        let bags = if k == 4 { [5, 18, 28] } else { [10, 20, 40] };
        let entries: Vec<Value> = shops
            .iter()
            .zip(bags)
            .map(|(s, b)| json!({ "shop_id": s, "bags": b }))
            .collect();
        let (s, v) = save(&env, &op, d, json!(entries)).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let target = monday + Duration::weeks(4);
    let (s, _) = env
        .call(
            Method::PUT,
            &format!("{WEATHER}/{target}"),
            Some(&op),
            Some(json!({ "precip_mm": 25, "temp_max": 30 })),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let (s, v) = env
        .call(
            Method::GET,
            &format!("/api/v1/rivals/analysis?from={target}&to={target}&shop_id={}", shops[0]),
            Some(&op),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let n = &v["notes"][0];
    assert_eq!(
        (n["granularity"].clone(), num(&n["deviation"])),
        (json!("day"), -0.5),
        "{v}"
    );
    assert!(
        (num(&n["market"]) - -0.2).abs() < 1e-9,
        "các quán khác: trung vị −10% và −30%: {n}"
    );
    assert_eq!(n["tags"], json!(["heavy_rain"]));
    assert_eq!(v["weather_source"], Value::Null, "thời tiết nhập tay: không ghi nguồn");
    let (s, v) = env
        .call(
            Method::GET,
            &format!(
                "/api/v1/rivals/analysis?from={target}&to={target}&shop_id={}",
                uuid::Uuid::now_v7()
            ),
            Some(&op),
            None,
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::NOT_FOUND, json!("RIVALS.SHOP_NOT_FOUND"))
    );
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn japanese_holidays_are_generated_once_and_a_deleted_one_stays_deleted() {
    let env = TestEnv::start(&registry()).await;
    let a = env.user(env.ent_a, Role::Operator).await;
    let b = env.user(env.ent_b, Role::Operator).await;
    let generate = |token: String, year: i32| {
        let env = &env;
        async move {
            env.call(
                Method::POST,
                &format!("{FACTORS}/generate"),
                Some(&token),
                Some(json!({ "year": year })),
            )
            .await
        }
    };
    let (s, v) = generate(a.clone(), 2026).await;
    assert_eq!(
        (s, v["added"].clone(), v["existing"].clone()),
        (StatusCode::OK, json!(20), json!(0)),
        "18 ngày lễ + Obon + năm mới"
    );
    let (_, v) = generate(a.clone(), 2026).await;
    assert_eq!((v["added"].clone(), v["existing"].clone()), (json!(0), json!(20)));

    let (_, v) = env
        .call(
            Method::GET,
            &format!("{FACTORS}?from=2026-05-06&to=2026-05-06"),
            Some(&a),
            None,
        )
        .await;
    let substitute = v.as_array().and_then(|x| x.first()).cloned().unwrap_or_default();
    assert_eq!(substitute["rule_key"], json!("jp:2026-05-06"), "{v}");
    let (s, _) = env
        .call(
            Method::DELETE,
            &format!("{FACTORS}/{}", id_of(&substitute)),
            Some(&a),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, v) = env
        .call(
            Method::GET,
            &format!("{FACTORS}?from=2026-05-06&to=2026-05-06"),
            Some(&a),
            None,
        )
        .await;
    assert_eq!(v, json!([]), "đã ẩn");
    let (_, v) = generate(a.clone(), 2026).await;
    assert_eq!(v["added"], json!(0), "sinh lại không tạo lại ngày đã xoá");

    // Doanh nghiệp khác sinh sau vẫn nhận đủ.
    let (_, v) = generate(b.clone(), 2026).await;
    assert_eq!(v["added"], json!(20));

    let (s, v) = generate(a.clone(), 2100).await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("RIVALS.YEAR_UNSUPPORTED"))
    );
    let (s, v) = env
        .call(
            Method::POST,
            FACTORS,
            Some(&a),
            Some(
                json!({ "kind": "promotion", "name": "Giảm 20%", "start_day": "2026-06-10", "end_day": "2026-06-01" }),
            ),
        )
        .await;
    assert_eq!(
        (s, v["errors"][0]["field"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("end_day"))
    );
    let b_shop = new_shop(&env, &b, json!({ "name": "Của B" })).await;
    let (s, _) = env
        .call(
            Method::POST,
            FACTORS,
            Some(&a),
            Some(json!({ "kind": "promotion", "name": "x", "start_day": "2026-06-01", "end_day": "2026-06-01", "shop_id": b_shop })),
        )
        .await;
    assert_eq!(
        s,
        StatusCode::NOT_FOUND,
        "không gắn yếu tố vào quán của doanh nghiệp khác"
    );
    env.drop().await;
}

fn fixed_weather() -> Weather {
    let days = (0..7)
        .map(|k| DailyWeather {
            day: day(MONDAY) + Duration::days(k),
            temp_max: Some(31.0),
            temp_min: Some(25.0),
            precip_mm: Some(if k == 4 { 30.0 } else { 0.0 }),
            weather_code: Some(3),
            provisional: false,
        })
        .collect();
    Arc::new(Fixed {
        days,
        places: vec![PlaceHit {
            name: "Hà Nội".into(),
            admin: None,
            country: Some("Việt Nam".into()),
            latitude: 21.02,
            longitude: 105.84,
            timezone: "Asia/Bangkok".into(),
        }],
        fail: false,
        calls: Mutex::new(Vec::new()),
    })
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn weather_is_fetched_outside_a_transaction_keeps_manual_days_and_forgets_an_old_place() {
    let reg = registry();
    let services = Services::builder()
        .insert("rivals", fixed_weather())
        .unwrap_or_else(|p| panic!("{p:?}"))
        .build();
    let env = TestEnv::start_with(&reg, services).await;
    let mgr = env.user(env.ent_a, Role::Manager).await;
    let range = json!({ "from": MONDAY, "to": "2026-06-07" });

    let (_, v) = env.call(Method::GET, SETTINGS, Some(&mgr), None).await;
    assert_eq!(v["weather_enabled"], json!(true));
    // Chỉ lấy ngày đã qua: dự báo không được ghi thành số liệu.
    let later = Utc::now().date_naive() + Duration::days(3);
    let (s, v) = env
        .call(
            Method::POST,
            &format!("{WEATHER}/refresh"),
            Some(&mgr),
            Some(json!({ "from": MONDAY, "to": later })),
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("RIVALS.RANGE_INVALID")),
        "{v}"
    );
    let (s, v) = env
        .call(
            Method::POST,
            &format!("{WEATHER}/refresh"),
            Some(&mgr),
            Some(range.clone()),
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.PLACE_REQUIRED"))
    );
    let (s, v) = env
        .call(Method::GET, "/api/v1/rivals/places?q=Ha%20Noi", Some(&mgr), None)
        .await;
    assert_eq!(
        (s, v[0]["timezone"].clone()),
        (StatusCode::OK, json!("Asia/Bangkok")),
        "{v}"
    );
    let place =
        json!({ "place": { "name": "Hà Nội", "latitude": 21.02, "longitude": 105.84, "timezone": "Asia/Bangkok" } });
    let (s, v) = env.call(Method::PATCH, SETTINGS, Some(&mgr), Some(place)).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    let manual_day = day(MONDAY) + Duration::days(2);
    let (s, _) = env
        .call(
            Method::PUT,
            &format!("{WEATHER}/{manual_day}"),
            Some(&mgr),
            Some(json!({ "precip_mm": 50 })),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let (s, v) = env
        .call(
            Method::POST,
            &format!("{WEATHER}/refresh"),
            Some(&mgr),
            Some(range.clone()),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!((v["stored"].clone(), v["kept_manual"].clone()), (json!(6), json!(1)));
    let (s, v) = env
        .call(
            Method::POST,
            &format!("{WEATHER}/refresh"),
            Some(&mgr),
            Some(range.clone()),
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::TOO_MANY_REQUESTS, json!("RIVALS.REFRESH_TOO_SOON"))
    );

    let (_, v) = env
        .call(
            Method::GET,
            &format!("/api/v1/rivals/board?from={MONDAY}&to=2026-06-07"),
            Some(&mgr),
            None,
        )
        .await;
    assert_eq!(v["days"][2]["weather"]["origin"], json!("manual"));
    assert_eq!(v["days"][2]["weather_tags"], json!(["heavy_rain"]));
    assert_eq!(v["days"][4]["weather_tags"], json!(["heavy_rain"]));
    assert_eq!(v["weather_source"], json!("Dữ liệu thời tiết thử"));

    // Đổi vị trí: thời tiết của vị trí cũ bị xoá, dòng nhập tay giữ lại.
    let moved =
        json!({ "place": { "name": "Tokyo", "latitude": 35.68, "longitude": 139.69, "timezone": "Asia/Tokyo" } });
    let (s, _) = env.call(Method::PATCH, SETTINGS, Some(&mgr), Some(moved)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        env.count("SELECT count(*) FROM rivals_weather WHERE origin = 'open_meteo'")
            .await,
        0
    );
    assert_eq!(
        env.count("SELECT count(*) FROM rivals_weather WHERE origin = 'manual'")
            .await,
        1
    );
    let (s, _) = env
        .call(Method::DELETE, &format!("{WEATHER}/{manual_day}"), Some(&mgr), None)
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = env
        .call(Method::DELETE, &format!("{WEATHER}/{manual_day}"), Some(&mgr), None)
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::NOT_FOUND, json!("RIVALS.WEATHER_NOT_FOUND"))
    );
    let (s, v) = env
        .call(
            Method::PATCH,
            SETTINGS,
            Some(&mgr),
            Some(json!({ "place": { "name": "X", "latitude": 1, "longitude": 1, "timezone": "Không/Hợp lệ" } })),
        )
        .await;
    assert_eq!(
        (s, v["errors"][0]["field"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("place.timezone"))
    );
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn without_a_weather_source_the_module_still_works_with_manual_weather() {
    let env = TestEnv::start(&registry()).await;
    let mgr = env.user(env.ent_a, Role::Manager).await;
    let (_, v) = env.call(Method::GET, SETTINGS, Some(&mgr), None).await;
    assert_eq!(v["weather_enabled"], json!(false));
    let (s, v) = env
        .call(
            Method::POST,
            &format!("{WEATHER}/refresh"),
            Some(&mgr),
            Some(json!({ "from": MONDAY, "to": MONDAY })),
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.WEATHER_DISABLED"))
    );
    let (s, v) = env
        .call(Method::GET, "/api/v1/rivals/places?q=Hanoi", Some(&mgr), None)
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::CONFLICT, json!("RIVALS.WEATHER_DISABLED"))
    );
    let (s, _) = env
        .call(
            Method::PUT,
            &format!("{WEATHER}/{MONDAY}"),
            Some(&mgr),
            Some(json!({ "temp_max": 36 })),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    env.drop().await;
}

fn cell_text(range: &calamine::Range<Data>, row: u32, col: u32) -> String {
    match range.get_value((row, col)) {
        Some(Data::String(s)) => s.clone(),
        Some(Data::Float(f)) => f.to_string(),
        Some(Data::Int(i)) => i.to_string(),
        _ => String::new(),
    }
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_export_is_an_xlsx_without_formulas_and_is_audited() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let evil = "=HYPERLINK(\"http://x.invalid\",\"bấm\")";
    let id = new_shop(&env, &op, json!({ "name": evil, "delivery": "daily" })).await;
    let (s, v) = save(
        &env,
        &op,
        day(MONDAY),
        json!([{ "shop_id": id, "bags": 4, "note": "+cmd|' /C calc'!A0" }]),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");

    let (s, headers, bytes) = env
        .download(&format!("/api/v1/rivals/export?from={MONDAY}&to=2026-06-07"), Some(&op))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        headers.get(header::CONTENT_DISPOSITION).and_then(|h| h.to_str().ok()),
        Some("attachment; filename=\"rivals-20260601-20260607.xlsx\"")
    );
    let mut wb: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).unwrap_or_else(|e| panic!("không mở được tệp: {e}"));
    let names = wb.sheet_names();
    assert_eq!(names, vec!["Theo ngày", "Theo tuần", "Phân tích", "Ghi chú"]);
    for name in &names {
        let formulas = wb.worksheet_formula(name).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            formulas.used_cells().all(|(_, _, f)| f.is_empty()),
            "trang {name} có công thức"
        );
    }
    let daily = wb.worksheet_range("Theo ngày").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        cell_text(&daily, 0, 5),
        format!("{evil}: túi"),
        "tên quán là chữ, không phải công thức"
    );
    assert_eq!(cell_text(&daily, 1, 0), MONDAY);
    assert_eq!(cell_text(&daily, 1, 5), "4");
    let n = env
        .count("SELECT count(*) FROM audit_log WHERE action = 'rivals.export' AND details->>'range_days' = '7'")
        .await;
    assert_eq!(n, 1);
    let (s, _, _) = env
        .download(&format!("/api/v1/rivals/export?from={MONDAY}&to=2026-06-07"), None)
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    env.drop().await;
}
