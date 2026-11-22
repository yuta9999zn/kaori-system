//! K-14: mọi kết cục lỗi của HTTP là một phản hồi RFC 7807 có `error_id`,
//! không lộ nguyên nhân gốc, và được ghi log đúng một lần kèm ngữ cảnh.

use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use http_body_util::BodyExt;
use kaori_core::telemetry::{subscriber, LogContext};
use kaori_core::Problem;
use kaori_server::http::{wrap, ApiJson, ApiResult, HttpConfig, PROBLEM_CONTENT_TYPE, REQUEST_ID_HEADER};
use serde::Deserialize;
use serde_json::Value;
use tower::ServiceExt;

#[derive(Debug)]
struct DbDown;
impl std::fmt::Display for DbDown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("connection refused host=10.0.3.7 user=kaori_app password=hunter2")
    }
}
impl std::error::Error for DbDown {}

#[derive(Deserialize)]
struct NewUser {
    email: String,
}

async fn ok() -> Json<Value> {
    Json(serde_json::json!({"data": 1}))
}

async fn invalid() -> ApiResult<Json<Value>> {
    Err(Problem::validation("USER.INVALID", "Dữ liệu chưa hợp lệ.")
        .with_field("email", "FORMAT", "Email không đúng định dạng.")
        .into())
}

async fn internal() -> ApiResult<Json<Value>> {
    Err(Problem::internal(DbDown))?
}

async fn llm_down() -> ApiResult<Json<Value>> {
    Err(Problem::unavailable("LLM.UNAVAILABLE", "Dịch vụ AI đang bận.")
        .with_retry_after(15)
        .into())
}

#[allow(clippy::panic)]
async fn boom() -> Json<Value> {
    panic!("index out of bounds: secret-internal-detail")
}

async fn slow() -> Json<Value> {
    tokio::time::sleep(Duration::from_secs(5)).await;
    Json(Value::Null)
}

async fn create(ApiJson(u): ApiJson<NewUser>) -> Json<Value> {
    Json(serde_json::json!({"email_len": u.email.len()}))
}

fn app() -> Router {
    let routes = Router::new()
        .route("/ok", get(ok))
        .route("/users/{id}/invalid", get(invalid))
        .route("/internal", get(internal))
        .route("/llm", get(llm_down))
        .route("/boom", get(boom))
        .route("/slow", get(slow))
        .route("/users", post(create));
    wrap(
        routes,
        HttpConfig {
            request_timeout: Duration::from_millis(80),
        },
    )
}

async fn call(req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, Value) {
    let resp = app().oneshot(req).await.unwrap_or_else(|e| match e {});
    let (parts, body) = resp.into_parts();
    let bytes = body.collect().await.map(|b| b.to_bytes()).unwrap_or_default();
    (
        parts.status,
        parts.headers,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn get_req(path: &str) -> Request<Body> {
    Request::builder().uri(path).body(Body::empty()).unwrap_or_default()
}

fn assert_problem(headers: &axum::http::HeaderMap, body: &Value, status: u16, code: &str) {
    assert_eq!(
        headers.get("content-type").and_then(|v| v.to_str().ok()),
        Some(PROBLEM_CONTENT_TYPE)
    );
    assert_eq!(body["status"], status);
    assert_eq!(body["code"], code);
    assert!(
        body["error_id"].as_str().is_some_and(|s| s.len() == 32),
        "thiếu error_id: {body}"
    );
    assert!(body["trace_id"].as_str().is_some_and(|s| s.len() == 32));
    assert!(body["title"].is_string() && body["detail"].is_string() && body["type"].is_string());
    assert!(headers.contains_key(REQUEST_ID_HEADER));
}

#[tokio::test]
async fn success_passes_through_and_gets_a_request_id() {
    let (status, headers, body) = call(get_req("/ok")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], 1);
    assert!(headers.contains_key(REQUEST_ID_HEADER));
}

#[tokio::test]
async fn unknown_route_is_a_problem_not_an_empty_404() {
    let (status, headers, body) = call(get_req("/nope?email=a@b.vn")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_problem(&headers, &body, 404, "HTTP.ROUTE_NOT_FOUND");
    // instance là đường dẫn, không kèm query string
    assert_eq!(body["instance"], "/nope");
}

#[tokio::test]
async fn wrong_method_is_405_problem() {
    let req = Request::builder()
        .method("DELETE")
        .uri("/ok")
        .body(Body::empty())
        .unwrap_or_default();
    let (status, headers, body) = call(req).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_problem(&headers, &body, 405, "HTTP.METHOD_NOT_ALLOWED");
}

#[tokio::test]
async fn validation_problem_lists_the_fields() {
    let (status, headers, body) = call(get_req("/users/42/invalid")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_problem(&headers, &body, 422, "USER.INVALID");
    assert_eq!(body["errors"][0]["field"], "email");
    assert_eq!(body["retryable"], false);
}

#[tokio::test]
async fn internal_error_never_leaks_its_cause() {
    let (status, headers, body) = call(get_req("/internal")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_problem(&headers, &body, 500, "INTERNAL.UNEXPECTED");
    let text = body.to_string();
    assert!(!text.contains("hunter2") && !text.contains("10.0.3.7") && !text.contains("connection refused"));
}

#[tokio::test]
async fn panic_becomes_a_500_problem_without_the_panic_message() {
    let (status, headers, body) = call(get_req("/boom")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_problem(&headers, &body, 500, "INTERNAL.UNEXPECTED");
    assert!(!body.to_string().contains("secret-internal-detail"));
}

#[tokio::test]
async fn slow_handler_becomes_a_504_problem() {
    let (status, headers, body) = call(get_req("/slow")).await;
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
    assert_problem(&headers, &body, 504, "HTTP.TIMEOUT");
    assert_eq!(body["retryable"], true);
}

#[tokio::test]
async fn dependency_outage_is_503_with_retry_after() {
    let (status, headers, body) = call(get_req("/llm")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_problem(&headers, &body, 503, "LLM.UNAVAILABLE");
    assert_eq!(headers.get("retry-after").and_then(|v| v.to_str().ok()), Some("15"));
    assert_eq!(body["retry_after_s"], 15);
}

#[tokio::test]
async fn unreadable_json_body_is_a_problem_that_does_not_echo_the_input() {
    let req = Request::builder()
        .method("POST")
        .uri("/users")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"email": "an@example.com", "#))
        .unwrap_or_default();
    let (status, headers, body) = call(req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_problem(&headers, &body, 400, "HTTP.INVALID_BODY");
    assert!(!body.to_string().contains("an@example.com"));
}

#[tokio::test]
async fn safe_inbound_request_id_is_kept_and_unsafe_one_is_replaced() {
    let req = Request::builder()
        .uri("/ok")
        .header(REQUEST_ID_HEADER, "client-req-0001")
        .body(Body::empty())
        .unwrap_or_default();
    let (_, headers, _) = call(req).await;
    assert_eq!(
        headers.get(REQUEST_ID_HEADER).and_then(|v| v.to_str().ok()),
        Some("client-req-0001")
    );

    let req = Request::builder()
        .uri("/ok")
        .header(REQUEST_ID_HEADER, "bad id with spaces")
        .body(Body::empty())
        .unwrap_or_default();
    let (_, headers, _) = call(req).await;
    let got = headers
        .get(REQUEST_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert_eq!(got.len(), 32);
}

#[tokio::test]
async fn inbound_traceparent_sets_the_trace_id() {
    let req = Request::builder()
        .uri("/nope")
        .header("traceparent", "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01")
        .body(Body::empty())
        .unwrap_or_default();
    let (_, _, body) = call(req).await;
    assert_eq!(body["trace_id"], "4bf92f3577b34da6a3ce929d0e0e4736");
}

// ── Log: đúng một dòng mỗi request, đủ ngữ cảnh, không lộ bí mật ──────────

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut b) = self.0.lock() {
            b.extend_from_slice(data);
        }
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

async fn logged(req: Request<Body>) -> (Value, Vec<Value>) {
    let buf = Buf::default();
    let writer = buf.clone();
    let ctx = LogContext {
        service: "kaori-server".into(),
        env: "test".into(),
        version: "0".into(),
        cell: "t".into(),
    };
    let guard = tracing::subscriber::set_default(subscriber(ctx, tracing::Level::INFO, move || writer.clone()));
    let (_, _, body) = call(req).await;
    drop(guard);
    let raw = buf.0.lock().map(|b| b.clone()).unwrap_or_default();
    let lines = String::from_utf8_lossy(&raw)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    (body, lines)
}

#[tokio::test]
async fn internal_error_is_logged_once_at_error_with_the_same_error_id_and_scrubbed_cause() {
    let (body, lines) = logged(get_req("/internal")).await;
    assert_eq!(lines.len(), 1, "phải đúng một dòng log: {lines:?}");
    let l = &lines[0];
    assert_eq!(l["event"], "http.request.failed");
    assert_eq!(l["level"], "error");
    assert_eq!(l["status"], 500);
    assert_eq!(l["route"], "/internal");
    assert_eq!(l["method"], "GET");
    assert_eq!(l["error_id"], body["error_id"]);
    assert_eq!(l["trace_id"], body["trace_id"]);
    assert!(l["request_id"].is_string() && l["latency_ms"].is_number());
    let cause = l["cause"].as_str().unwrap_or_default();
    assert!(
        cause.contains("connection refused"),
        "nguyên nhân gốc phải có trong log"
    );
    assert!(!cause.contains("hunter2"), "mật khẩu phải bị che trong log");
}

#[tokio::test]
async fn caller_mistake_is_info_and_route_is_the_template_not_the_raw_path() {
    let (_, lines) = logged(get_req("/users/42/invalid")).await;
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["level"], "info");
    assert_eq!(lines[0]["event"], "http.request.rejected");
    assert_eq!(lines[0]["route"], "/users/{id}/invalid");
    assert_eq!(lines[0]["error_code"], "USER.INVALID");
}

#[tokio::test]
async fn panic_is_logged_at_error_with_its_message() {
    let (body, lines) = logged(get_req("/boom")).await;
    let l = lines
        .iter()
        .find(|l| l["event"] == "http.request.failed")
        .cloned()
        .unwrap_or(Value::Null);
    assert_eq!(l["level"], "error");
    assert_eq!(l["error_id"], body["error_id"]);
    assert!(l["cause"].as_str().is_some_and(|c| c.contains("handler panicked")));
}

#[tokio::test]
async fn dependency_outage_is_warn_and_success_is_info() {
    let (_, lines) = logged(get_req("/llm")).await;
    assert_eq!(
        (lines[0]["level"].as_str(), lines[0]["event"].as_str()),
        (Some("warn"), Some("http.request.degraded"))
    );
    let (_, lines) = logged(get_req("/ok")).await;
    assert_eq!(
        (lines[0]["level"].as_str(), lines[0]["event"].as_str()),
        (Some("info"), Some("http.request.done"))
    );
    assert!(lines[0].get("error_id").is_none());
}
