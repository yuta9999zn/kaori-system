//! Kiểm thử của module (sinh sẵn bởi `tools/new-module`): đủ các bất biến N3
//! cho route CRUD. Module mới giữ các ca này và thêm ca cho phần nghiệp vụ.
//!
//! Cần Postgres: `cargo test -p kaori-mod-sample -- --include-ignored` với ba
//! biến `KAORI_TEST_*` (xem `kaori_module::testkit`).

use axum::http::{Method, StatusCode};
use kaori_auth::Role;
use kaori_module::testkit::TestEnv;
use kaori_module::Registry;
use serde_json::{json, Value};

fn registry() -> Registry {
    Registry::new(vec![Box::new(kaori_mod_sample::Sample)]).unwrap_or_else(|e| panic!("{e:?}"))
}

const ITEMS: &str = "/api/v1/sample/items";

fn id_of(v: &Value) -> String {
    v["id"].as_str().unwrap_or_default().to_string()
}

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

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k1_someone_with_two_enterprises_only_works_in_the_current_one() {
    // MANAGER ở công ty con, VIEWER ở công ty mẹ: RLS cho thấy cả hai pháp nhân
    // trong phạm vi, nên module phải lọc theo pháp nhân đang làm việc và kiểm
    // quyền ở chính pháp nhân đó.
    let env = TestEnv::start(&registry()).await;
    let email = env
        .user_in(&[(env.ent_a, Role::Viewer), (env.ent_a_child, Role::Manager)])
        .await;
    let at_child = env.login(&email, env.ent_a_child).await;
    let at_parent = env.login(&email, env.ent_a).await;
    let parent_op = env.user(env.ent_a, Role::Operator).await;
    let (_, v) = env
        .call(Method::POST, ITEMS, Some(&at_child), Some(json!({ "name": "Của con" })))
        .await;
    let child_item = id_of(&v);
    let (_, v) = env
        .call(Method::POST, ITEMS, Some(&parent_op), Some(json!({ "name": "Của mẹ" })))
        .await;
    let parent_item = id_of(&v);

    let (_, v) = env.call(Method::GET, ITEMS, Some(&at_parent), None).await;
    let names: Vec<Value> = v
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|r| r["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("Của mẹ")], "chỉ thấy mục của pháp nhân đang làm việc");
    for (method, body) in [
        (Method::GET, None),
        (Method::PATCH, Some(json!({ "name": "x" }))),
        (Method::DELETE, None),
    ] {
        let (s, _) = env
            .call(method.clone(), &format!("{ITEMS}/{child_item}"), Some(&at_parent), body)
            .await;
        assert!(
            s == StatusCode::NOT_FOUND || s == StatusCode::FORBIDDEN,
            "{method} mục của công ty con khi đang ở công ty mẹ: {s}"
        );
    }
    let (s, _) = env
        .call(Method::POST, ITEMS, Some(&at_parent), Some(json!({ "name": "x" })))
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "ở công ty mẹ chỉ là VIEWER");
    let (s, _) = env
        .call(Method::GET, &format!("{ITEMS}/{parent_item}"), Some(&at_child), None)
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "ở công ty con không thấy mục của công ty mẹ");
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn an_item_goes_through_create_read_update_delete_with_an_audit_trail() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;

    let (s, v) = env
        .call(
            Method::POST,
            ITEMS,
            Some(&op),
            Some(json!({ "name": "  Gọi lại khách  ", "note": "Trước thứ sáu" })),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(
        (v["name"].clone(), v["status"].clone()),
        (json!("Gọi lại khách"), json!("open"))
    );
    let id = id_of(&v);

    let (s, v) = env.call(Method::GET, &format!("{ITEMS}/{id}"), Some(&op), None).await;
    assert_eq!((s, v["note"].clone()), (StatusCode::OK, json!("Trước thứ sáu")));

    // PATCH ba trạng thái: vắng mặt giữ nguyên, có giá trị thì đặt, `note: null` thì xoá.
    let (s, v) = env
        .call(
            Method::PATCH,
            &format!("{ITEMS}/{id}"),
            Some(&op),
            Some(json!({ "status": "done" })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        (v["status"].clone(), v["note"].clone()),
        (json!("done"), json!("Trước thứ sáu")),
        "ghi chú giữ nguyên"
    );
    let (s, v) = env
        .call(
            Method::PATCH,
            &format!("{ITEMS}/{id}"),
            Some(&op),
            Some(json!({ "note": null })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        (v["status"].clone(), v["note"].clone(), v["name"].clone()),
        (json!("done"), Value::Null, json!("Gọi lại khách"))
    );
    let n = env
        .count(&format!(
            "SELECT count(*) FROM audit_log WHERE action = 'sample.item_update' AND target_id = '{id}' \
               AND details->'fields' = '[\"note\"]'::jsonb"
        ))
        .await;
    assert_eq!(n, 1, "nhật ký ghi tên trường đã đổi, không ghi giá trị");

    let (s, v) = env.call(Method::GET, ITEMS, Some(&op), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v.as_array().map(Vec::len), Some(1));

    let (s, _) = env
        .call(Method::DELETE, &format!("{ITEMS}/{id}"), Some(&op), None)
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = env.call(Method::GET, &format!("{ITEMS}/{id}"), Some(&op), None).await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::NOT_FOUND, json!("SAMPLE.ITEM_NOT_FOUND"))
    );

    // K-6: mỗi thao tác ghi một dòng nhật ký, cùng giao dịch với thay đổi.
    for action in ["sample.item_create", "sample.item_update", "sample.item_delete"] {
        let n = env
            .count(&format!(
                "SELECT count(*) FROM audit_log WHERE action = '{action}' AND target_id = '{id}' AND enterprise_id = '{}'",
                env.ent_a
            ))
            .await;
        let expected = if action == "sample.item_update" { 2 } else { 1 };
        assert_eq!(n, expected, "{action}");
    }
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_viewer_reads_but_cannot_write_and_a_stranger_gets_401() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let viewer = env.user(env.ent_a, Role::Viewer).await;
    let (_, v) = env
        .call(Method::POST, ITEMS, Some(&op), Some(json!({ "name": "Mục" })))
        .await;
    let id = id_of(&v);

    let (s, _) = env
        .call(Method::GET, &format!("{ITEMS}/{id}"), Some(&viewer), None)
        .await;
    assert_eq!(s, StatusCode::OK);
    for (method, path, body) in [
        (Method::POST, ITEMS.to_string(), Some(json!({ "name": "Không được" }))),
        (
            Method::PATCH,
            format!("{ITEMS}/{id}"),
            Some(json!({ "name": "Không được" })),
        ),
        (Method::DELETE, format!("{ITEMS}/{id}"), None),
    ] {
        let (s, v) = env.call(method.clone(), &path, Some(&viewer), body).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::FORBIDDEN, json!("AUTH.PERMISSION_DENIED")),
            "{method} {path}"
        );
    }
    let (s, _) = env.call(Method::GET, ITEMS, None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k1_another_customer_can_neither_see_nor_touch_an_item() {
    let env = TestEnv::start(&registry()).await;
    let a = env.user(env.ent_a, Role::Manager).await;
    let b = env.user(env.ent_b, Role::Manager).await;
    let (_, v) = env
        .call(Method::POST, ITEMS, Some(&a), Some(json!({ "name": "Của A" })))
        .await;
    let id = id_of(&v);

    let (s, v) = env.call(Method::GET, ITEMS, Some(&b), None).await;
    assert_eq!(
        (s, v.as_array().map(Vec::len)),
        (StatusCode::OK, Some(0)),
        "B không thấy mục của A"
    );
    for (method, body) in [
        (Method::GET, None),
        (Method::PATCH, Some(json!({ "name": "B sửa" }))),
        (Method::DELETE, None),
    ] {
        let (s, _) = env.call(method.clone(), &format!("{ITEMS}/{id}"), Some(&b), body).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{method}: như không tồn tại");
    }
    let (s, v) = env.call(Method::GET, &format!("{ITEMS}/{id}"), Some(&a), None).await;
    assert_eq!((s, v["name"].clone()), (StatusCode::OK, json!("Của A")), "còn nguyên");
    env.drop().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_a_create_needs_a_key_and_a_retry_with_the_same_key_creates_one_item() {
    let env = TestEnv::start(&registry()).await;
    let op = env.user(env.ent_a, Role::Operator).await;
    let body = json!({ "name": "Một lần thôi" });
    let (s, v, _) = env.send(Method::POST, ITEMS, Some(&op), Some(body.clone()), None).await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::BAD_REQUEST, json!("IDEMPOTENCY.KEY_REQUIRED"))
    );
    let (s1, v1, _) = env
        .send(Method::POST, ITEMS, Some(&op), Some(body.clone()), Some("tao-muc-0001"))
        .await;
    let (s2, v2, h2) = env
        .send(Method::POST, ITEMS, Some(&op), Some(body), Some("tao-muc-0001"))
        .await;
    assert_eq!((s1, s2), (StatusCode::CREATED, StatusCode::CREATED));
    assert_eq!(v1["data"]["id"], v2["data"]["id"], "trả lại kết quả lần đầu");
    assert_eq!(
        h2.get("idempotency-replayed").and_then(|h| h.to_str().ok()),
        Some("true")
    );
    let (s, v, _) = env
        .send(
            Method::POST,
            ITEMS,
            Some(&op),
            Some(json!({ "name": "Khác" })),
            Some("tao-muc-0001"),
        )
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("IDEMPOTENCY.KEY_REUSED")),
        "cùng khoá, khác nội dung"
    );
    let n = env
        .count(&format!(
            "SELECT count(*) FROM sample_items WHERE enterprise_id = '{}'",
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
        json!({ "name": "Mục", "note": "x".repeat(2001) }),
    ] {
        let (s, v) = env.call(Method::POST, ITEMS, Some(&op), Some(body)).await;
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
        .call(Method::POST, ITEMS, Some(&op), Some(json!({ "name": "Mục", "la": 1 })))
        .await;
    assert!(s.is_client_error(), "trường lạ bị từ chối: {s}");
    for body in [
        json!({ "name": "a\u{0000}b" }),
        json!({ "name": "Mục", "note": "x\u{0007}y" }),
        json!({ "name": "abc\u{202E}gpj.exe" }),
        json!({ "name": "M\u{200B}ục" }),
        json!({ "name": "Mục", "note": "ghi\u{2066}chú" }),
    ] {
        let (s, v) = env.call(Method::POST, ITEMS, Some(&op), Some(body)).await;
        assert_eq!(
            s,
            StatusCode::UNPROCESSABLE_ENTITY,
            "ký tự điều khiển là lỗi của người gọi, không phải 500: {v}"
        );
    }
    let (_, v) = env
        .call(Method::POST, ITEMS, Some(&op), Some(json!({ "name": "Để sửa" })))
        .await;
    let id = id_of(&v);
    let (s, v) = env
        .call(Method::PATCH, &format!("{ITEMS}/{id}"), Some(&op), Some(json!({})))
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("VALIDATION.EMPTY_CHANGE"))
    );
    for body in [json!({ "name": null }), json!({ "status": null })] {
        let (s, _) = env
            .call(Method::PATCH, &format!("{ITEMS}/{id}"), Some(&op), Some(body))
            .await;
        assert!(s.is_client_error(), "tên, trạng thái không nhận null: {s}");
    }
    let (s, _) = env
        .call(Method::DELETE, &format!("{ITEMS}/{id}"), Some(&op), None)
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v, _) = env
        .send(Method::GET, &format!("{ITEMS}?cursor=hong"), Some(&op), None, None)
        .await;
    assert_eq!(
        (s, v["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("PAGE.CURSOR_INVALID"))
    );

    for i in 0..3 {
        let (s, _) = env
            .call(
                Method::POST,
                ITEMS,
                Some(&op),
                Some(json!({ "name": format!("Mục {i}") })),
            )
            .await;
        assert_eq!(s, StatusCode::CREATED);
    }
    let (s, page1, _) = env
        .send(Method::GET, &format!("{ITEMS}?limit=2"), Some(&op), None, None)
        .await;
    assert_eq!(s, StatusCode::OK);
    let names: Vec<Value> = page1["data"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|r| r["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("Mục 2"), json!("Mục 1")], "mới nhất trước");
    let cursor = page1["meta"]["next_cursor"].as_str().unwrap_or_default().to_string();
    assert!(!cursor.is_empty());
    let (_, page2, _) = env
        .send(
            Method::GET,
            &format!("{ITEMS}?limit=2&cursor={cursor}"),
            Some(&op),
            None,
            None,
        )
        .await;
    assert_eq!(page2["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(page2["meta"]["next_cursor"], Value::Null);
    env.drop().await;
}
