//! Lớp cửa vào của mọi request: ngữ cảnh, log truy cập, và biến MỌI kết cục
//! lỗi thành một phản hồi RFC 7807 (K-14).
//!
//! Thứ tự, từ ngoài vào trong:
//!
//! 1. `request_layer` — cấp `request_id` và `trace_id`, mở span mang ngữ cảnh
//!    (K-19), ghi đúng một dòng log truy cập cho mỗi request, dựng thân lỗi.
//! 2. `CatchPanicLayer` — handler panic thì thành lỗi 500 có `error_id`, không
//!    làm rơi kết nối và không lộ thông điệp panic.
//! 3. `timeout_layer` — quá hạn thì thành lỗi 504.
//! 4. Định tuyến; địa chỉ không có và sai phương thức cũng trả RFC 7807.
//!
//! Ngoài cùng là [`security_headers`]: mọi phản hồi, kể cả preflight CORS, mang
//! header bảo mật và mặc định `Cache-Control: no-store`. Kế đó là CORS, chỉ bật khi
//! cấu hình có danh sách origin (`KAORI_CORS_ORIGINS`); mặc định giao diện gọi
//! API cùng origin qua proxy, như cách đặt vùng công khai và vùng quản trị sau
//! một reverse proxy.
//!
//! Handler chỉ cần trả `ApiResult<T>` và dùng `?`. Nó không tự ghi log lỗi và
//! không tự dựng phản hồi lỗi: lỗi được ghi MỘT lần, ở đây, kèm đủ ngữ cảnh.

use std::any::Any;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{FromRequest, FromRequestParts, MatchedPath, Request, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;
use kaori_core::ids::{is_safe_external_id, new_id};
use kaori_core::{LogLevel, Problem};
use serde::de::DeserializeOwned;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tracing::field::Empty;
use tracing::Instrument;

#[cfg(any(test, feature = "contract"))]
pub mod contract;
pub mod envelope;
pub mod openapi;
pub use envelope::{created, data, Data, EnvelopeBody, NoReplay, Page, PageQuery};

pub const REQUEST_ID_HEADER: &str = "x-request-id";
pub const PROBLEM_CONTENT_TYPE: &str = "application/problem+json";

/// Lỗi của handler. Bọc [`Problem`] để handler dùng `?` trên mọi hàm trả `Problem`.
#[derive(Debug)]
pub struct ApiError(pub Problem);

pub type ApiResult<T> = Result<T, ApiError>;

impl From<Problem> for ApiError {
    fn from(p: Problem) -> Self {
        ApiError(p)
    }
}

impl IntoResponse for ApiError {
    /// Chưa dựng thân ở đây: gắn `Problem` vào phản hồi để `request_layer`
    /// dựng thân khi đã biết `instance` và `trace_id`, và ghi log kèm ngữ cảnh.
    fn into_response(self) -> Response {
        let mut resp = Response::new(Body::empty());
        *resp.status_mut() = StatusCode::from_u16(self.0.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        resp.extensions_mut().insert(self.0);
        resp
    }
}

/// Ngữ cảnh của request, lấy trong handler bằng `Extension<RequestContext>`.
#[derive(Debug, Clone)]
pub struct RequestContext {
    pub request_id: String,
    pub trace_id: String,
}

#[derive(Debug, Clone)]
pub struct HttpConfig {
    pub request_timeout: Duration,
    /// Origin được gọi API từ trình duyệt. Rỗng: không có CORS.
    pub cors_origins: Vec<String>,
}

/// Thân JSON của request. Thân không đọc được thì trả lỗi RFC 7807 thay vì
/// văn bản thô của thư viện; nội dung thư viện báo chỉ đi vào log.
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(value)) => Ok(ApiJson(value)),
            Err(rejection) => {
                let status = rejection.status().as_u16();
                let (code, detail) = if status == 413 {
                    ("HTTP.BODY_TOO_LARGE", "Nội dung gửi lên quá lớn.")
                } else {
                    (
                        "HTTP.INVALID_BODY",
                        "Nội dung gửi lên không phải JSON hợp lệ hoặc thiếu trường bắt buộc.",
                    )
                };
                Err(Problem::validation(code, detail)
                    .with_status(status)
                    .with_source(Opaque(rejection_kind(status)))
                    .into())
            }
        }
    }
}

/// Tham số trên đường dẫn (`/x/{id}`). Sai kiểu thì trả RFC 7807 thay vì văn bản thô.
pub struct ApiPath<T>(pub T);

impl<S, T> FromRequestParts<S> for ApiPath<T>
where
    T: DeserializeOwned + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match axum::extract::Path::<T>::from_request_parts(parts, state).await {
            Ok(axum::extract::Path(v)) => Ok(ApiPath(v)),
            Err(rejection) => Err(
                Problem::validation("HTTP.INVALID_PATH", "Tham số trên đường dẫn không hợp lệ.")
                    .with_status(400)
                    .with_source(Opaque(rejection_kind(rejection.status().as_u16())))
                    .into(),
            ),
        }
    }
}

/// Tham số truy vấn (`?a=1`). Sai kiểu thì trả RFC 7807 thay vì văn bản thô.
pub struct ApiQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for ApiQuery<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match axum::extract::Query::<T>::from_request_parts(parts, state).await {
            Ok(axum::extract::Query(v)) => Ok(ApiQuery(v)),
            Err(rejection) => Err(
                Problem::validation("HTTP.INVALID_QUERY", "Tham số truy vấn không hợp lệ.")
                    .with_status(400)
                    .with_source(Opaque(rejection_kind(rejection.status().as_u16())))
                    .into(),
            ),
        }
    }
}

/// Nguyên nhân ghi vào log khi thư viện từ chối đầu vào. Không chép thông điệp
/// của thư viện: thông điệp của serde trích cả giá trị đã gửi (mật khẩu, mã OTP).
fn rejection_kind(status: u16) -> String {
    format!("thư viện từ chối đầu vào (HTTP {status}); nội dung không ghi để tránh lộ dữ liệu gửi lên")
}

#[derive(Debug)]
struct Opaque(String);

impl std::fmt::Display for Opaque {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Opaque {}

/// Phản hồi chứa token, token lời mời hoặc bí mật: proxy và trình duyệt không
/// được lưu (RFC 6749 mục 5.1). Gắn bằng
/// `router.layer(axum::middleware::map_response(kaori_http::no_store))`.
pub async fn no_store(mut resp: Response) -> Response {
    let h = resp.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::PRAGMA, HeaderValue::from_static("no-cache"));
    resp
}

/// Bọc một router bằng toàn bộ lớp cửa vào.
pub fn wrap(router: Router, cfg: HttpConfig) -> Router {
    let cors = cors_layer(&cfg.cors_origins);
    let app = router
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(middleware::from_fn_with_state(cfg, timeout_layer))
        .layer(CatchPanicLayer::custom(on_panic))
        .layer(middleware::from_fn(request_layer));
    let app = match cors {
        Some(layer) => app.layer(layer),
        None => app,
    };
    // Ngoài cùng: cả phản hồi preflight do CORS tự trả cũng mang header bảo mật.
    app.layer(middleware::map_response(security_headers))
}

/// Header bảo mật trên mọi phản hồi của API (kể cả lỗi). API chỉ trả JSON,
/// nên chặn mọi cách trình duyệt diễn giải nó thành trang: không nhúng khung,
/// không đoán kiểu nội dung, không tải tài nguyên, không lộ địa chỉ giới thiệu,
/// không cho máy tìm kiếm lập chỉ mục. HSTS đặt ở tầng biên (TLS kết thúc ở đó).
pub async fn security_headers(mut resp: Response) -> Response {
    let h = resp.headers_mut();
    for (name, value) in [
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "no-referrer"),
        ("content-security-policy", "default-src 'none'; frame-ancestors 'none'"),
        ("x-robots-tag", "noindex, nofollow"),
        // Mặc định không lưu đệm phản hồi của API; route nào lưu được thì tự đặt.
        ("cache-control", "no-store"),
    ] {
        h.entry(name).or_insert(HeaderValue::from_static(value));
    }
    resp
}

/// CORS cho đúng các origin đã cấu hình; không có thì `None`.
fn cors_layer(origins: &[String]) -> Option<CorsLayer> {
    let allowed: Vec<HeaderValue> = origins.iter().filter_map(|o| HeaderValue::from_str(o).ok()).collect();
    if allowed.is_empty() {
        return None;
    }
    Some(
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(allowed))
            .allow_methods([
                axum::http::Method::GET,
                axum::http::Method::POST,
                axum::http::Method::PUT,
                axum::http::Method::PATCH,
                axum::http::Method::DELETE,
            ])
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
                header::HeaderName::from_static("idempotency-key"),
                header::HeaderName::from_static("traceparent"),
                header::HeaderName::from_static(REQUEST_ID_HEADER),
            ])
            .expose_headers([
                header::RETRY_AFTER,
                header::HeaderName::from_static("idempotency-replayed"),
                header::HeaderName::from_static("x-request-id"),
            ])
            .max_age(Duration::from_secs(600)),
    )
}

async fn route_not_found() -> ApiError {
    Problem::not_found("HTTP.ROUTE_NOT_FOUND", "Không có địa chỉ này.").into()
}

async fn method_not_allowed() -> ApiError {
    Problem::validation("HTTP.METHOD_NOT_ALLOWED", "Địa chỉ này không nhận phương thức đã dùng.")
        .with_status(405)
        .into()
}

fn on_panic(payload: Box<dyn Any + Send + 'static>) -> Response {
    let what = payload
        .downcast_ref::<&'static str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "không rõ".to_string());
    ApiError::from(Problem::internal_msg(format!("handler panicked: {what}"))).into_response()
}

async fn timeout_layer(State(cfg): State<HttpConfig>, req: Request, next: Next) -> Response {
    match tokio::time::timeout(cfg.request_timeout, next.run(req)).await {
        Ok(resp) => resp,
        Err(_) => ApiError::from(Problem::timeout(
            "HTTP.TIMEOUT",
            "Yêu cầu xử lý quá lâu và đã bị dừng. Vui lòng thử lại.",
        ))
        .into_response(),
    }
}

/// `trace-id` (32 ký tự hex) của header W3C `traceparent`, nếu hợp lệ.
fn trace_id_from(traceparent: Option<&HeaderValue>) -> Option<String> {
    let value = traceparent?.to_str().ok()?;
    let id = value.split('-').nth(1)?;
    (id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()) && id.bytes().any(|b| b != b'0'))
        .then(|| id.to_ascii_lowercase())
}

async fn request_layer(mut req: Request, next: Next) -> Response {
    let started = Instant::now();
    let request_id = req
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .filter(|v| is_safe_external_id(v))
        .map(str::to_string)
        .unwrap_or_else(new_id);
    let trace_id = trace_id_from(req.headers().get("traceparent")).unwrap_or_else(new_id);
    let method = req.method().as_str().to_string();
    // Chỉ ghi đường dẫn, không ghi query string: tham số có thể chứa dữ liệu cá nhân.
    let path = req.uri().path().to_string();
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "unmatched".to_string());

    let span = tracing::info_span!(
        "request",
        request_id = %request_id,
        trace_id = %trace_id,
        method = %method,
        route = %route,
        tenant_id = Empty,
        user_id = Empty,
    );
    req.extensions_mut().insert(RequestContext {
        request_id: request_id.clone(),
        trace_id: trace_id.clone(),
    });

    let mut resp = next.run(req).instrument(span.clone()).await;

    let problem = resp.extensions_mut().remove::<Problem>();
    if let Some(p) = &problem {
        resp = render(p, &path, &trace_id);
    } else if let Some(body) = resp.extensions_mut().remove::<EnvelopeBody>() {
        resp = render_envelope(resp, body, &request_id, &trace_id);
    }
    if let Ok(v) = HeaderValue::from_str(&request_id) {
        resp.headers_mut().insert(REQUEST_ID_HEADER, v);
    }

    let status = resp.status().as_u16();
    let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    span.in_scope(|| access_log(status, latency_ms, problem.as_ref()));
    resp
}

/// Phong bì thành công: `{ data, meta: { request_id, trace_id, server_time, … } }`.
/// Giữ nguyên mã trạng thái và mọi header các lớp trong đã đặt (ví dụ
/// `Cache-Control: no-store`); chỉ thay thân.
fn render_envelope(resp: Response, body: EnvelopeBody, request_id: &str, trace_id: &str) -> Response {
    let mut meta = body.meta;
    meta.insert("request_id".into(), request_id.into());
    meta.insert("trace_id".into(), trace_id.into());
    meta.insert(
        "server_time".into(),
        chrono::Utc::now()
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
            .into(),
    );
    let json = serde_json::json!({ "data": body.data, "meta": meta });
    let (mut parts, _) = resp.into_parts();
    parts
        .headers
        .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(serde_json::to_vec(&json).unwrap_or_default()))
}

fn render(p: &Problem, path: &str, trace_id: &str) -> Response {
    let body = serde_json::to_vec(&p.body(path, trace_id)).unwrap_or_default();
    let mut resp = Response::new(Body::from(body));
    *resp.status_mut() = StatusCode::from_u16(p.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(PROBLEM_CONTENT_TYPE));
    if let Some(secs) = p.retry_after_s {
        resp.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(secs));
    }
    resp
}

/// Đúng một dòng cho mỗi request. Lỗi của người gọi là INFO (không phải sự
/// cố); phụ thuộc ngoài và quá hạn là WARN; lỗi của hệ thống là ERROR.
fn access_log(status: u16, latency_ms: u64, problem: Option<&Problem>) {
    match problem {
        None if status >= 500 => {
            // Không được xảy ra: mọi lỗi phải đi qua `Problem`. Ghi ERROR để lộ ra ngay.
            tracing::error!(
                status,
                latency_ms,
                error_code = "INTERNAL.UNTYPED_RESPONSE",
                "http.request.failed"
            );
        }
        None => tracing::info!(status, latency_ms, "http.request.done"),
        Some(p) => {
            let (code, id, class) = (p.code.as_str(), p.error_id.as_str(), p.class.as_str());
            // Lỗi không có nguyên nhân gốc thì không ghi trường `cause`.
            let cause = p.source_chain();
            let cause = cause.as_deref();
            match p.class.log_level() {
                LogLevel::Error => {
                    tracing::error!(
                        status,
                        latency_ms,
                        error_code = code,
                        error_id = id,
                        error_class = class,
                        cause,
                        "http.request.failed"
                    );
                }
                LogLevel::Warn => {
                    tracing::warn!(
                        status,
                        latency_ms,
                        error_code = code,
                        error_id = id,
                        error_class = class,
                        cause,
                        "http.request.degraded"
                    );
                }
                LogLevel::Info => {
                    tracing::info!(
                        status,
                        latency_ms,
                        error_code = code,
                        error_id = id,
                        error_class = class,
                        cause,
                        "http.request.rejected"
                    );
                }
            }
        }
    }
}
