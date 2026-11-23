//! Đặc tả OpenAPI (BASE B4b): tệp đã commit khớp mã, và các quy tắc chung của
//! API đúng ở mọi thao tác. Không cần cơ sở dữ liệu.
//!
//! Đặc tả đổi thì sinh lại:
//!
//! ```text
//! cargo run -q -p kaori-server -- openapi --out ../docs/api-specs/kaori.openapi.json
//! cd ../frontend && npm run gen:api
//! ```

use std::collections::BTreeSet;

use serde_json::Value;

const COMMITTED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../docs/api-specs/kaori.openapi.json"
);

fn spec_json() -> String {
    kaori_server::openapi_json().unwrap_or_else(|e| panic!("không dựng được đặc tả: {e}"))
}

fn spec() -> Value {
    serde_json::from_str(&spec_json()).unwrap_or_else(|e| panic!("{e}"))
}

/// (phương thức, đường dẫn, thao tác) của mọi thao tác.
fn operations(spec: &Value) -> Vec<(String, String, Value)> {
    let mut out = vec![];
    for (path, item) in spec["paths"].as_object().into_iter().flatten() {
        for (method, op) in item.as_object().into_iter().flatten() {
            if matches!(method.as_str(), "get" | "post" | "put" | "patch" | "delete") {
                out.push((method.to_uppercase(), path.clone(), op.clone()));
            }
        }
    }
    out
}

fn params(op: &Value, place: &str) -> Vec<(String, bool)> {
    op["parameters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["in"] == place)
        .map(|p| {
            (
                p["name"].as_str().unwrap_or_default().to_string(),
                p["required"] == true,
            )
        })
        .collect()
}

#[test]
fn the_committed_spec_matches_the_code() {
    let now = spec_json();
    let committed = std::fs::read_to_string(COMMITTED)
        .unwrap_or_else(|e| {
            panic!("không đọc được docs/api-specs/kaori.openapi.json dạng UTF-8 ({e}); sinh lại bằng `--out`, không dùng `>` của PowerShell")
        })
        .replace("\r\n", "\n");
    assert!(
        committed == now,
        "docs/api-specs/kaori.openapi.json lệch mã. Sinh lại: \
         `cargo run -q -p kaori-server -- openapi --out ../docs/api-specs/kaori.openapi.json`, \
         rồi `npm run gen:api` trong frontend/"
    );
}

#[test]
fn every_operation_has_a_unique_id_a_tag_a_summary_and_an_error_response() {
    let spec = spec();
    let ops = operations(&spec);
    assert!(ops.len() >= 30, "đặc tả thiếu route: {}", ops.len());
    let mut ids = BTreeSet::new();
    for (m, p, op) in &ops {
        let id = op["operationId"].as_str().unwrap_or_default();
        assert!(ids.insert(id.to_string()), "{m} {p}: operationId `{id}` trùng");
        assert!(
            op["tags"].as_array().is_some_and(|t| t.len() == 1),
            "{m} {p}: cần đúng một tag"
        );
        assert!(
            op["summary"].as_str().is_some_and(|s| !s.is_empty()),
            "{m} {p}: thiếu tóm tắt (doc comment)"
        );
        assert_eq!(
            op["responses"]["default"]["content"]["application/problem+json"]["schema"]["$ref"],
            "#/components/schemas/Problem",
            "{m} {p}: lỗi phải mô tả bằng Problem (RFC 7807)"
        );
    }
}

#[test]
fn path_parameters_are_declared_and_required() {
    let spec = spec();
    for (m, p, op) in operations(&spec) {
        let declared: BTreeSet<String> = params(&op, "path")
            .into_iter()
            .filter(|(_, r)| *r)
            .map(|(n, _)| n)
            .collect();
        let in_path: BTreeSet<String> = p
            .split('/')
            .filter_map(|s| s.strip_prefix('{').and_then(|s| s.strip_suffix('}')))
            .map(str::to_string)
            .collect();
        assert_eq!(declared, in_path, "{m} {p}: tham số đường dẫn");
    }
}

#[test]
fn business_writes_need_an_idempotency_key_and_auth_routes_do_not() {
    let spec = spec();
    for (m, p, op) in operations(&spec) {
        let key = params(&op, "header").into_iter().find(|(n, _)| n == "Idempotency-Key");
        let business = p.starts_with("/platform/") || p.starts_with("/org/");
        match (m.as_str(), business) {
            ("POST", true) => assert_eq!(key, Some(("Idempotency-Key".into(), true)), "{m} {p}: POST nghiệp vụ"),
            ("PUT" | "PATCH" | "DELETE", true) => assert!(key.is_some(), "{m} {p}"),
            _ => assert!(key.is_none(), "{m} {p}: không chạy lớp chống gửi trùng"),
        }
    }
}

#[test]
fn routes_behind_a_session_declare_bearer_auth() {
    let spec = spec();
    assert_eq!(spec["components"]["securitySchemes"]["bearer"]["scheme"], "bearer");
    // Route công khai: đăng nhập, nhận lời mời, làm mới token, văn bản chính sách, sống/sẵn sàng.
    let public = [
        "/health",
        "/ready",
        "/auth/login",
        "/auth/platform/login",
        "/auth/mfa/verify",
        "/auth/invitations/accept",
        "/auth/refresh",
        "/auth/policies/current",
        "/auth/policies/{version_id}",
    ];
    for (m, p, op) in operations(&spec) {
        let secured = op["security"]
            .as_array()
            .is_some_and(|s| s.iter().any(|x| x.get("bearer").is_some()));
        assert_eq!(secured, !public.contains(&p.as_str()), "{m} {p}: khai xác thực");
    }
}

#[tokio::test]
async fn the_spec_is_served_at_openapi_json_without_any_dependency() {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    let app = kaori_server::app(
        kaori_server::http::HttpConfig {
            request_timeout: std::time::Duration::from_secs(5),
        },
        kaori_server::AppState::default(),
    );
    let req = Request::builder().uri("/openapi.json").body(Body::empty());
    let resp = match req {
        Ok(r) => app.oneshot(r).await,
        Err(e) => panic!("{e}"),
    };
    let resp = resp.unwrap_or_else(|e| match e {});
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = match resp.into_body().collect().await {
        Ok(b) => b.to_bytes(),
        Err(e) => panic!("{e}"),
    };
    assert_eq!(
        String::from_utf8_lossy(&bytes),
        spec_json(),
        "phục vụ đúng đặc tả, kể cả khi tiến trình chưa bật xác thực"
    );
}

#[test]
fn merging_the_parts_never_silently_replaces_a_schema() {
    // Ghép đặc tả của từng crate thì lược đồ cùng tên của phần sau đè phần trước
    // mà không báo. Cùng tên thì phải cùng nội dung (kiểu dùng chung như `Role`).
    let auth = serde_json::to_value(kaori_auth::openapi()).unwrap_or_else(|e| panic!("{e}"));
    let admin = serde_json::to_value(kaori_admin::openapi()).unwrap_or_else(|e| panic!("{e}"));
    let a = auth["components"]["schemas"].as_object().cloned().unwrap_or_default();
    let b = admin["components"]["schemas"].as_object().cloned().unwrap_or_default();
    for (name, schema) in &a {
        if let Some(other) = b.get(name) {
            assert_eq!(
                schema, other,
                "lược đồ `{name}` có hai nội dung khác nhau ở auth và admin"
            );
        }
    }
}

#[test]
fn every_schema_reference_points_to_a_defined_schema() {
    // Lược đồ dùng trong tham số (`IntoParams`) không tự vào `components`: một
    // `$ref` chết làm kiểu TypeScript hỏng.
    let spec = spec();
    let text = spec.to_string();
    let defined = spec["components"]["schemas"].as_object().cloned().unwrap_or_default();
    for part in text.split("\"#/components/schemas/").skip(1) {
        let name = part.split('"').next().unwrap_or_default();
        assert!(defined.contains_key(name), "`$ref` tới lược đồ chưa định nghĩa: {name}");
    }
}
