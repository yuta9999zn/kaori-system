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
        // Mọi route dưới /api/v1 trừ /auth: nền (/platform, /org) và module (B5).
        let business = p.starts_with("/api/v1/") && !p.starts_with("/api/v1/auth/");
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
        "/api/v1/auth/login",
        "/api/v1/auth/platform/login",
        "/api/v1/auth/mfa/verify",
        "/api/v1/auth/invitations/accept",
        "/api/v1/auth/refresh",
        "/api/v1/auth/policies/current",
        "/api/v1/auth/policies/{version_id}",
    ];
    for (m, p, op) in operations(&spec) {
        let secured = op["security"]
            .as_array()
            .is_some_and(|s| s.iter().any(|x| x.get("bearer").is_some()));
        assert_eq!(secured, !public.contains(&p.as_str()), "{m} {p}: khai xác thực");
    }
}

async fn get(app: axum::Router, uri: &str) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    let req = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("{e}"));
    let resp = app.oneshot(req).await.unwrap_or_else(|e| match e {});
    let (status, headers) = (resp.status(), resp.headers().clone());
    let bytes = match resp.into_body().collect().await {
        Ok(b) => b.to_bytes(),
        Err(e) => panic!("{e}"),
    };
    (status, headers, String::from_utf8_lossy(&bytes).into_owned())
}

fn bare_app(cors: &[&str]) -> axum::Router {
    kaori_server::app(
        kaori_server::http::HttpConfig {
            request_timeout: std::time::Duration::from_secs(5),
            cors_origins: cors.iter().map(|s| s.to_string()).collect(),
        },
        kaori_server::AppState::default(),
    )
}

#[tokio::test]
async fn the_public_spec_is_served_without_any_dependency_and_hides_the_platform_area() {
    let (status, headers, body) = get(bare_app(&[]), "/api/v1/openapi.json").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let public = kaori_server::public_openapi_json().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        body, public,
        "phục vụ đúng bản công khai, kể cả khi tiến trình chưa bật xác thực"
    );
    let spec: Value = serde_json::from_str(&body).unwrap_or_else(|e| panic!("{e}"));
    let paths: Vec<&String> = spec["paths"]
        .as_object()
        .map(|p| p.keys().collect())
        .unwrap_or_default();
    assert!(
        paths.iter().any(|p| p.starts_with("/api/v1/auth/")) && paths.iter().any(|p| p.starts_with("/api/v1/org/"))
    );
    assert!(
        !paths.iter().any(|p| p.starts_with("/api/v1/platform/")),
        "không lộ vùng quản trị: {paths:?}"
    );
    for name in ["Paged_Workspace", "NewAdmin", "PublishBatch"] {
        assert!(
            !body.contains(&format!("\"{name}\": {{")),
            "không lộ lược đồ chỉ vùng quản trị dùng: {name}"
        );
    }
    assert!(
        !body.contains("#/components/schemas/") || {
            let defined = spec["components"]["schemas"].as_object().cloned().unwrap_or_default();
            body.split("\"#/components/schemas/")
                .skip(1)
                .all(|p| defined.contains_key(p.split('"').next().unwrap_or("")))
        },
        "bản công khai không có `$ref` chết"
    );
    assert_eq!(
        headers.get("x-content-type-options").and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        headers.get("x-robots-tag").and_then(|v| v.to_str().ok()),
        Some("noindex, nofollow")
    );
    assert!(
        headers.get("access-control-allow-origin").is_none(),
        "không cấu hình CORS thì không có CORS"
    );

    // Route nghiệp vụ nằm dưới /api/v1; đường dẫn cũ không còn.
    let (status, _, _) = get(bare_app(&[]), "/openapi.json").await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    let (status, _, body) = get(bare_app(&[]), "/ready").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(body.contains("\"commit\""), "{body}");
}

#[tokio::test]
async fn cors_answers_only_the_configured_origins() {
    use axum::body::Body;
    use axum::http::{Method, Request};
    use tower::ServiceExt;

    let app = bare_app(&["https://app.kaori.vn"]);
    let preflight = |origin: &'static str| {
        Request::builder()
            .method(Method::OPTIONS)
            .uri("/api/v1/openapi.json")
            .header("origin", origin)
            .header("access-control-request-method", "GET")
            .body(Body::empty())
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let ok = app
        .clone()
        .oneshot(preflight("https://app.kaori.vn"))
        .await
        .unwrap_or_else(|e| match e {});
    assert_eq!(
        ok.headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("https://app.kaori.vn")
    );
    let other = app
        .oneshot(preflight("https://evil.example"))
        .await
        .unwrap_or_else(|e| match e {});
    assert!(
        other.headers().get("access-control-allow-origin").is_none(),
        "origin lạ không được phép"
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

const SECURITY_HEADERS: [(&str, &str); 6] = [
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "DENY"),
    ("referrer-policy", "no-referrer"),
    ("content-security-policy", "default-src 'none'; frame-ancestors 'none'"),
    ("x-robots-tag", "noindex, nofollow"),
    ("cache-control", "no-store"),
];

fn assert_security_headers(h: &axum::http::HeaderMap, what: &str) {
    for (name, value) in SECURITY_HEADERS {
        assert_eq!(h.get(name).and_then(|v| v.to_str().ok()), Some(value), "{what}: {name}");
    }
}

#[tokio::test]
async fn errors_under_the_api_prefix_are_rfc7807_and_carry_the_security_headers() {
    use axum::body::Body;
    use axum::http::{Method, Request, StatusCode};
    use tower::ServiceExt;

    let (status, headers, body) = get(bare_app(&[]), "/api/v1/khong-co").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        headers.get("content-type").and_then(|v| v.to_str().ok()),
        Some("application/problem+json")
    );
    assert!(body.contains("HTTP.ROUTE_NOT_FOUND"), "{body}");
    assert_security_headers(&headers, "404");

    let req = Request::builder()
        .method(Method::DELETE)
        .uri("/api/v1/openapi.json")
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("{e}"));
    let resp = bare_app(&[]).oneshot(req).await.unwrap_or_else(|e| match e {});
    assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_security_headers(resp.headers(), "405");

    // Preflight do CORS tự trả cũng mang header bảo mật.
    let req = Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/v1/openapi.json")
        .header("origin", "https://app.kaori.vn")
        .header("access-control-request-method", "GET")
        .header("access-control-request-headers", "x-request-id")
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("{e}"));
    let resp = bare_app(&["https://app.kaori.vn"])
        .oneshot(req)
        .await
        .unwrap_or_else(|e| match e {});
    assert_security_headers(resp.headers(), "preflight");
    let allowed = resp
        .headers()
        .get("access-control-allow-headers")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    assert!(allowed.contains("x-request-id"), "{allowed}");
}
