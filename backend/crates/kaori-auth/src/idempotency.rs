//! Chống gửi trùng (K-13): lớp đặt trước route nghiệp vụ.
//!
//! Request ghi dữ liệu (POST, PUT, PATCH, DELETE) của người có phiên đang hoạt
//! động mang header `Idempotency-Key`. POST thiếu khoá bị từ chối. Cùng một khoá:
//!
//! - lần đầu: giữ chỗ, chạy handler, lưu kết quả thành công;
//! - gửi lại cùng nội dung: trả lại kết quả đã lưu (header `Idempotency-Replayed: true`),
//!   handler không chạy lần hai;
//! - gửi lại với nội dung khác, hoặc ở pháp nhân làm việc khác: `IDEMPOTENCY.KEY_REUSED`;
//! - lần đầu còn đang chạy: `IDEMPOTENCY.IN_PROGRESS`, thử lại sau;
//! - lần đầu không rõ kết quả (tiến trình chết giữa chừng): `IDEMPOTENCY.OUTCOME_UNKNOWN`.
//!   KHÔNG bao giờ tự chạy lại: thà hỏi người dùng còn hơn tạo trùng;
//! - kết quả chứa bí mật (handler đánh dấu `no_replay`): `IDEMPOTENCY.ALREADY_DONE`,
//!   không trả lại bí mật.
//!
//! Kết quả thất bại không được lưu: sửa request rồi gửi lại cùng khoá được.
//!
//! Handler và bước lưu kết quả chạy trong một task riêng: lớp hết hạn bên
//! ngoài hay khách ngắt kết nối huỷ phần chờ, nhưng không cắt ngang việc
//! đang làm, nên kết quả luôn được lưu và lần gửi lại không chạy lần hai.
//!
//! Phiên phải đang hoạt động thì mới có chống gửi trùng (và mới được trả lại):
//! phiên đã thu hồi, quyền đã đổi hay chưa đồng ý chính sách thì request đi
//! thẳng tới handler, và bộ trích của handler từ chối đúng mã lỗi.

use std::time::Duration;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use kaori_core::Problem;
use kaori_db::{map_error, AdminGrant, Db};
use kaori_http::{ApiError, Data, EnvelopeBody, NoReplay};
use serde_json::{json, Map, Value};
use utoipa::openapi::path::{Parameter, ParameterBuilder, ParameterIn};
use utoipa::openapi::{ObjectBuilder, OpenApi, Required, Type};
use uuid::Uuid;

use crate::crypto::sha256_hex;
use crate::extract::AuthVerifier;

pub const HEADER: &str = "idempotency-key";
pub const REPLAYED_HEADER: &str = "idempotency-replayed";
/// Kết quả được giữ 24 giờ (K-13).
const TTL_S: f64 = 24.0 * 3600.0;
/// Một lần chạy coi như còn đang chạy trong khoảng này. Phải dài hơn thời hạn
/// request (`KAORI_REQUEST_TIMEOUT_S` tối đa 60 giây, xem kaori-core).
const LOCK: Duration = Duration::from_secs(120);
/// Thân request lớn hơn mức này thì không chống gửi trùng được.
pub const MAX_BODY: usize = 1 << 20;
/// Số dòng hết hạn dọn mỗi lần giữ chỗ: bảng không phình mãi mà không cần việc nền.
const SWEEP_BATCH: i64 = 50;

/// State của lớp chống gửi trùng. Cầm [`AdminGrant`]: bảng khoá là hạ tầng,
/// chỉ đọc ghi qua giao dịch quản trị.
#[derive(Clone)]
pub struct Idempotency {
    db: Db,
    grant: AdminGrant,
    verifier: AuthVerifier,
}

impl Idempotency {
    pub fn new(db: Db, grant: AdminGrant, verifier: AuthVerifier) -> Self {
        Idempotency { db, grant, verifier }
    }
}

/// Hàm lớp, gắn bằng `axum::middleware::from_fn_with_state(idem, kaori_auth::idempotency::layer)`.
pub async fn layer(State(s): State<Idempotency>, req: Request, next: Next) -> Response {
    match handle(s, req, next).await {
        Ok(r) => r,
        Err(p) => ApiError(p).into_response(),
    }
}

/// Ghi vào đặc tả: mọi thao tác ghi dưới lớp này nhận header
/// `Idempotency-Key`, bắt buộc với POST. Gọi cho đúng phần đặc tả của router
/// gắn [`layer`], để đặc tả nói đúng chỗ lớp này chạy.
pub fn document(api: &mut OpenApi) {
    for item in api.paths.paths.values_mut() {
        let ops = [
            (&mut item.post, true),
            (&mut item.put, false),
            (&mut item.patch, false),
            (&mut item.delete, false),
        ];
        for (op, required) in ops {
            if let Some(op) = op {
                let params = op.parameters.get_or_insert_with(Vec::new);
                if !params.iter().any(|p| p.name == "Idempotency-Key") {
                    params.push(key_param(required));
                }
            }
        }
    }
}

fn key_param(required: bool) -> Parameter {
    ParameterBuilder::new()
        .name("Idempotency-Key")
        .parameter_in(ParameterIn::Header)
        .required(if required { Required::True } else { Required::False })
        .description(Some(
            "Mã ngẫu nhiên cho mỗi thao tác (8–200 ký tự: chữ, số, `_ . : -`). Gửi lại cùng mã và cùng \
             nội dung thì nhận lại kết quả lần đầu (header `Idempotency-Replayed: true`), thao tác không \
             chạy lần hai. Giữ 24 giờ.",
        ))
        .schema(Some(
            ObjectBuilder::new()
                .schema_type(Type::String)
                .min_length(Some(8))
                .max_length(Some(200))
                .pattern(Some("^[A-Za-z0-9_.:-]+$")),
        ))
        .build()
}

fn valid_key(k: &str) -> bool {
    (8..=200).contains(&k.len())
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'-'))
}

fn too_large() -> Problem {
    Problem::validation("HTTP.BODY_TOO_LARGE", "Nội dung gửi lên quá lớn.").with_status(413)
}

/// Kết quả của bước giữ chỗ.
enum Reserved {
    /// Lần đầu: chạy handler.
    Run,
    /// Đã xong trước đó: trả lại.
    Replay(Response),
}

async fn handle(s: Idempotency, req: Request, next: Next) -> Result<Response, Problem> {
    let method = req.method().clone();
    if !matches!(method, Method::POST | Method::PUT | Method::PATCH | Method::DELETE) {
        return Ok(next.run(req).await);
    }
    let Some(who) = s.verifier.subject_of(req.headers()) else {
        return Ok(next.run(req).await);
    };
    // Phiên không còn hoạt động (thu hồi, quyền đổi, chưa đồng ý): để handler từ chối.
    if !s.verifier.session_active(&who).await? {
        return Ok(next.run(req).await);
    }
    let span = tracing::Span::current();
    span.record("user_id", who.subject_id.to_string());
    if let Some(e) = who.enterprise_id {
        span.record("tenant_id", e.to_string());
    }
    let key = match req.headers().get(HEADER).map(|v| v.to_str()) {
        None if method == Method::POST => {
            return Err(Problem::validation(
                "IDEMPOTENCY.KEY_REQUIRED",
                "Request tạo dữ liệu cần header Idempotency-Key (một mã ngẫu nhiên cho mỗi thao tác).",
            )
            .with_status(400));
        }
        None => return Ok(next.run(req).await),
        Some(Ok(k)) if valid_key(k) => k.to_string(),
        Some(_) => {
            return Err(Problem::validation(
                "IDEMPOTENCY.KEY_INVALID",
                "Idempotency-Key cần 8–200 ký tự chữ, số, '_', '.', ':' hoặc '-'.",
            )
            .with_status(400));
        }
    };
    let declared = req
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    if declared.is_some_and(|n| n > MAX_BODY) {
        return Err(too_large());
    }

    let (parts, body) = req.into_parts();
    let bytes = axum::body::to_bytes(body, MAX_BODY).await.map_err(|e| {
        let limit = std::error::Error::source(&e).is_some_and(|s| s.is::<http_body_util::LengthLimitError>());
        if limit {
            too_large()
        } else {
            Problem::validation("HTTP.BODY_READ_FAILED", "Không đọc được nội dung gửi lên.")
                .with_status(400)
                .with_source(e)
        }
    })?;
    let path = parts
        .uri
        .path_and_query()
        .map(|p| p.as_str())
        .unwrap_or("/")
        .to_string();
    // Pháp nhân đang làm việc nằm trong dấu vân tay: cùng khoá ở pháp nhân khác là request khác.
    let scope = who.enterprise_id.map(|e| e.to_string()).unwrap_or_default();
    let mut fingerprint = format!("{method}\n{path}\n{scope}\n").into_bytes();
    fingerprint.extend_from_slice(&bytes);
    let hash = sha256_hex(&fingerprint);
    let kind = who.kind.as_str();
    let subject = who.subject_id;

    match reserve(&s, kind, subject, &key, method.as_str(), &path, &hash).await? {
        Reserved::Replay(r) => return Ok(r),
        Reserved::Run => {}
    }

    // Chạy trong task riêng: huỷ từ bên ngoài không cắt ngang handler hay bước lưu.
    let req = Request::from_parts(parts, Body::from(bytes));
    let store = s.clone();
    let task = tokio::spawn(async move {
        let resp = next.run(req).await;
        let outcome = Outcome {
            status: resp.status(),
            body: resp.extensions().get::<EnvelopeBody>().cloned(),
            no_replay: resp.extensions().get::<NoReplay>().is_some(),
        };
        finish_with_retry(&store, kind, subject, &key, outcome).await;
        resp
    });
    match task.await {
        Ok(resp) => Ok(resp),
        // Handler panic: không rõ đã ghi gì. Dòng khoá giữ `in_progress`; lần gửi
        // lại nhận IN_PROGRESS rồi OUTCOME_UNKNOWN, không chạy lại.
        Err(e) => Err(Problem::internal_msg(format!(
            "handler dưới lớp chống gửi trùng dừng bất thường: {e}"
        ))),
    }
}

#[allow(clippy::too_many_arguments)]
async fn reserve(
    s: &Idempotency,
    kind: &'static str,
    subject: Uuid,
    key: &str,
    method: &str,
    path: &str,
    hash: &str,
) -> Result<Reserved, Problem> {
    // Một dòng có thể biến mất giữa INSERT và SELECT (lần chạy trước thất bại
    // và vừa xoá chỗ): thử lại vài lần.
    for _ in 0..3 {
        let mut tx = s.db.admin_quiet(&s.grant, "idempotency.reserve").await?;
        sqlx::query(
            "DELETE FROM idempotency_keys WHERE (subject_kind, subject_id, key) IN ( \
                 SELECT subject_kind, subject_id, key FROM idempotency_keys \
                  WHERE expires_at <= now() LIMIT $1 FOR UPDATE SKIP LOCKED)",
        )
        .bind(SWEEP_BATCH)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        let reserved: Option<bool> = sqlx::query_scalar(
            "INSERT INTO idempotency_keys (subject_kind, subject_id, key, method, path, request_sha256, state, locked_until, expires_at) \
             VALUES ($1, $2, $3, $4, $5, $6, 'in_progress', now() + make_interval(secs => $7), now() + make_interval(secs => $8)) \
             ON CONFLICT DO NOTHING RETURNING true",
        )
        .bind(kind)
        .bind(subject)
        .bind(key)
        .bind(method)
        .bind(path)
        .bind(hash)
        .bind(LOCK.as_secs_f64())
        .bind(TTL_S)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        if reserved.is_some() {
            tx.commit().await?;
            return Ok(Reserved::Run);
        }
        type Row = (String, String, bool, Option<i32>, Option<Value>, bool);
        let row: Option<Row> = sqlx::query_as(
            "SELECT request_sha256, state, locked_until > now(), status_code, response, replayable \
               FROM idempotency_keys WHERE subject_kind = $1 AND subject_id = $2 AND key = $3 FOR UPDATE",
        )
        .bind(kind)
        .bind(subject)
        .bind(key)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        tx.rollback().await?;
        let Some((stored_hash, state, locked, status, response, replayable)) = row else {
            continue;
        };
        if stored_hash != hash {
            return Err(Problem::validation(
                "IDEMPOTENCY.KEY_REUSED",
                "Idempotency-Key này đã dùng cho một request khác. Mỗi thao tác cần một khoá mới.",
            ));
        }
        return match (state.as_str(), locked) {
            ("done", _) if replayable => Ok(Reserved::Replay(replay(status, response))),
            ("done", _) => Err(Problem::conflict(
                "IDEMPOTENCY.ALREADY_DONE",
                "Thao tác này đã thực hiện. Kết quả chứa thông tin bí mật nên không trả lại; hãy xem trạng thái hiện tại.",
            )),
            (_, true) => Err(Problem::conflict(
                "IDEMPOTENCY.IN_PROGRESS",
                "Thao tác cùng khoá đang chạy. Thử lại sau giây lát.",
            )
            .with_retry_after(2)),
            (_, false) => Err(Problem::conflict(
                "IDEMPOTENCY.OUTCOME_UNKNOWN",
                "Không rõ lần gửi trước đã hoàn tất chưa. Kiểm tra trạng thái hiện tại; nếu cần làm lại, dùng một khoá mới.",
            )),
        };
    }
    Err(Problem::conflict(
        "IDEMPOTENCY.IN_PROGRESS",
        "Thao tác cùng khoá đang chạy. Thử lại sau giây lát.",
    )
    .with_retry_after(2))
}

/// Những gì cần biết về phản hồi để lưu.
struct Outcome {
    status: StatusCode,
    body: Option<EnvelopeBody>,
    no_replay: bool,
}

async fn finish_with_retry(s: &Idempotency, kind: &'static str, subject: Uuid, key: &str, out: Outcome) {
    for attempt in 0..3u32 {
        match finish(s, kind, subject, key, &out).await {
            Ok(()) => return,
            Err(p) if attempt == 2 => {
                // Việc của handler đã xong. Dòng khoá còn `in_progress`: lần gửi lại
                // nhận IN_PROGRESS rồi OUTCOME_UNKNOWN, không chạy lại. Ghi ERROR để biết.
                tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_default(), "idempotency.store.failed");
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(100 * u64::from(attempt + 1))).await,
        }
    }
}

async fn finish(s: &Idempotency, kind: &str, subject: Uuid, key: &str, out: &Outcome) -> Result<(), Problem> {
    let mut tx = s.db.admin_quiet(&s.grant, "idempotency.finish").await?;
    let status = out.status;
    if status.is_success() {
        // Chỉ trả lại được phản hồi có phong bì hoặc không có thân; phản hồi chứa bí mật thì không.
        let replayable = !out.no_replay && (out.body.is_some() || status == StatusCode::NO_CONTENT);
        let stored = out
            .body
            .as_ref()
            .filter(|_| replayable)
            .map(|b| json!({ "data": b.data, "meta": b.meta }));
        sqlx::query(
            "UPDATE idempotency_keys SET state = 'done', status_code = $4, response = $5, replayable = $6 \
              WHERE subject_kind = $1 AND subject_id = $2 AND key = $3 AND state = 'in_progress'",
        )
        .bind(kind)
        .bind(subject)
        .bind(key)
        .bind(i32::from(status.as_u16()))
        .bind(stored)
        .bind(replayable)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
    } else {
        sqlx::query(
            "DELETE FROM idempotency_keys WHERE subject_kind = $1 AND subject_id = $2 AND key = $3 AND state = 'in_progress'",
        )
        .bind(kind)
        .bind(subject)
        .bind(key)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
    }
    tx.commit().await
}

fn replay(status: Option<i32>, response: Option<Value>) -> Response {
    let status = status
        .and_then(|s| u16::try_from(s).ok())
        .and_then(|s| StatusCode::from_u16(s).ok())
        .unwrap_or(StatusCode::OK);
    let mut resp = match response {
        Some(v) => {
            let data = v.get("data").cloned().unwrap_or(Value::Null);
            let meta = v
                .get("meta")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_else(Map::new);
            Data::from_stored(status, EnvelopeBody { data, meta }).into_response()
        }
        None => {
            let mut r = Response::new(Body::empty());
            *r.status_mut() = status;
            r
        }
    };
    resp.headers_mut()
        .insert(REPLAYED_HEADER, HeaderValue::from_static("true"));
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lớp phải chạy được trên runtime đa luồng: kiểm lúc biên dịch.
    #[allow(dead_code)]
    fn the_layer_future_is_send(s: Idempotency, r: Request, n: Next) {
        fn is_send<T: Send>(_: &T) {}
        is_send(&layer(State(s), r, n));
    }

    #[test]
    fn keys_are_bounded_and_plain() {
        assert!(valid_key("0193f5c2-7a1e-7000-8000-000000000001"));
        assert!(valid_key("tao-workspace:lan-1"));
        assert!(!valid_key("ngan"));
        assert!(!valid_key("có dấu cách và ký tự lạ"));
        assert!(!valid_key(&"x".repeat(201)));
    }

    #[test]
    fn a_replay_keeps_the_status_marks_itself_and_tolerates_bad_stored_status() {
        let r = replay(Some(204), None);
        assert_eq!(r.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            r.headers().get(REPLAYED_HEADER).and_then(|v| v.to_str().ok()),
            Some("true")
        );
        assert_eq!(replay(Some(99_999), None).status(), StatusCode::OK);
        let r = replay(Some(201), Some(json!({ "data": { "id": 1 }, "meta": {} })));
        assert_eq!(r.status(), StatusCode::CREATED);
        assert!(r.extensions().get::<EnvelopeBody>().is_some());
    }
}
