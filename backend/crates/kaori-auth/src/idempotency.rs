//! Chống gửi trùng (K-13): lớp đặt trước route nghiệp vụ.
//!
//! Request ghi dữ liệu (POST, PUT, PATCH, DELETE) của người đã đăng nhập mang
//! header `Idempotency-Key`. POST thiếu khoá bị từ chối. Cùng một khoá:
//!
//! - lần đầu: giữ chỗ, chạy handler, lưu kết quả thành công;
//! - gửi lại cùng nội dung: trả lại kết quả đã lưu (header `Idempotency-Replayed: true`),
//!   handler không chạy lần hai;
//! - gửi lại với nội dung khác: `IDEMPOTENCY.KEY_REUSED`;
//! - lần đầu còn đang chạy: `IDEMPOTENCY.IN_PROGRESS`, thử lại sau;
//! - kết quả chứa bí mật (handler đánh dấu `no_replay`): `IDEMPOTENCY.ALREADY_DONE`,
//!   không trả lại bí mật.
//!
//! Kết quả thất bại không được lưu: sửa request rồi gửi lại cùng khoá được.
//! Khoá gắn với chủ thể đăng nhập, nên hai người dùng cùng khoá không đụng nhau.
//! Lớp này không thay kiểm token: request không có token hợp lệ đi thẳng tới
//! handler, và handler từ chối.

use std::time::Duration;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use kaori_core::Problem;
use kaori_db::{map_error, AdminGrant, Db};
use kaori_http::{ApiError, Data, EnvelopeBody, NoReplay};
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::crypto::sha256_hex;
use crate::extract::AuthVerifier;
use crate::token::SubjectKind;

pub const HEADER: &str = "idempotency-key";
pub const REPLAYED_HEADER: &str = "idempotency-replayed";
/// Kết quả được giữ 24 giờ (K-13).
const TTL_S: f64 = 24.0 * 3600.0;
/// Chỗ giữ của một request đang chạy; dài hơn thời hạn request (30 giây).
const LOCK: Duration = Duration::from_secs(60);
/// Thân request lớn hơn mức này thì không chống gửi trùng được.
const MAX_BODY: usize = 1 << 20;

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
    match handle(&s, req, next).await {
        Ok(r) => r,
        Err(p) => ApiError(p).into_response(),
    }
}

fn valid_key(k: &str) -> bool {
    (8..=200).contains(&k.len())
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'-'))
}

async fn handle(s: &Idempotency, req: Request, next: Next) -> Result<Response, Problem> {
    let method = req.method().clone();
    if !matches!(method, Method::POST | Method::PUT | Method::PATCH | Method::DELETE) {
        return Ok(next.run(req).await);
    }
    let Some((kind, subject)) = s.verifier.subject_of(req.headers()) else {
        return Ok(next.run(req).await);
    };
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

    let (parts, body) = req.into_parts();
    let bytes = axum::body::to_bytes(body, MAX_BODY)
        .await
        .map_err(|_| Problem::validation("HTTP.BODY_TOO_LARGE", "Nội dung gửi lên quá lớn.").with_status(413))?;
    let path = parts
        .uri
        .path_and_query()
        .map(|p| p.as_str())
        .unwrap_or("/")
        .to_string();
    let mut fingerprint = format!("{method}\n{path}\n").into_bytes();
    fingerprint.extend_from_slice(&bytes);
    let hash = sha256_hex(&fingerprint);

    // ---------------------------------------------------------------- giữ chỗ
    let mut tx = s.db.admin_quiet(&s.grant, "idempotency.reserve").await?;
    sqlx::query(
        "DELETE FROM idempotency_keys WHERE subject_kind = $1 AND subject_id = $2 AND key = $3 AND expires_at <= now()",
    )
    .bind(kind.as_str())
    .bind(subject)
    .bind(&key)
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    let reserved: Option<bool> = sqlx::query_scalar(
        "INSERT INTO idempotency_keys (subject_kind, subject_id, key, method, path, request_sha256, state, locked_until, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, 'in_progress', now() + make_interval(secs => $7), now() + make_interval(secs => $8)) \
         ON CONFLICT DO NOTHING RETURNING true",
    )
    .bind(kind.as_str())
    .bind(subject)
    .bind(&key)
    .bind(method.as_str())
    .bind(&path)
    .bind(&hash)
    .bind(LOCK.as_secs_f64())
    .bind(TTL_S)
    .fetch_optional(tx.conn())
    .await
    .map_err(map_error)?;
    if reserved.is_none() {
        let (stored_hash, state, locked, status, response, replayable): (
            String,
            String,
            bool,
            Option<i32>,
            Option<Value>,
            bool,
        ) = sqlx::query_as(
            "SELECT request_sha256, state, locked_until > now(), status_code, response, replayable \
               FROM idempotency_keys WHERE subject_kind = $1 AND subject_id = $2 AND key = $3 FOR UPDATE",
        )
        .bind(kind.as_str())
        .bind(subject)
        .bind(&key)
        .fetch_one(tx.conn())
        .await
        .map_err(map_error)?;
        if stored_hash != hash {
            return Err(Problem::validation(
                "IDEMPOTENCY.KEY_REUSED",
                "Idempotency-Key này đã dùng cho một request khác. Mỗi thao tác cần một khoá mới.",
            ));
        }
        match (state.as_str(), locked) {
            ("done", _) => {
                tx.rollback().await?;
                if !replayable {
                    return Err(Problem::conflict(
                        "IDEMPOTENCY.ALREADY_DONE",
                        "Thao tác này đã thực hiện. Kết quả chứa thông tin bí mật nên không trả lại; hãy xem trạng thái hiện tại.",
                    ));
                }
                return Ok(replay(status, response));
            }
            (_, true) => {
                return Err(Problem::conflict(
                    "IDEMPOTENCY.IN_PROGRESS",
                    "Thao tác cùng khoá đang chạy. Thử lại sau giây lát.",
                )
                .with_retry_after(2));
            }
            // Lần chạy trước đã quá chỗ giữ mà không xong (tiến trình chết): nhận lại chỗ.
            (_, false) => {
                sqlx::query(
                    "UPDATE idempotency_keys SET locked_until = now() + make_interval(secs => $4) \
                      WHERE subject_kind = $1 AND subject_id = $2 AND key = $3",
                )
                .bind(kind.as_str())
                .bind(subject)
                .bind(&key)
                .bind(LOCK.as_secs_f64())
                .execute(tx.conn())
                .await
                .map_err(map_error)?;
            }
        }
    }
    tx.commit().await?;

    // ---------------------------------------------------------------- chạy
    let resp = next.run(Request::from_parts(parts, Body::from(bytes))).await;

    // ---------------------------------------------------------------- lưu kết quả
    // Chỉ lấy những gì cần lưu trước khi chờ: thân phản hồi không đi qua được luồng khác.
    let outcome = Outcome {
        status: resp.status(),
        body: resp.extensions().get::<EnvelopeBody>().cloned(),
        no_replay: resp.extensions().get::<NoReplay>().is_some(),
    };
    if let Err(p) = finish(s, kind, subject, &key, outcome).await {
        // Việc của handler đã xong; không đổi kết quả trả cho người gọi. Chỗ giữ
        // hết hạn sau LOCK và lần gửi lại sẽ chạy lại handler: ghi ERROR để biết.
        tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_default(), "idempotency.store.failed");
    }
    Ok(resp)
}

/// Những gì cần biết về phản hồi để lưu.
struct Outcome {
    status: StatusCode,
    body: Option<EnvelopeBody>,
    no_replay: bool,
}

async fn finish(s: &Idempotency, kind: SubjectKind, subject: Uuid, key: &str, out: Outcome) -> Result<(), Problem> {
    let mut tx = s.db.admin_quiet(&s.grant, "idempotency.finish").await?;
    let status = out.status;
    if status.is_success() {
        // Chỉ trả lại được phản hồi có phong bì hoặc không có thân; phản hồi chứa bí mật thì không.
        let replayable = !out.no_replay && (out.body.is_some() || status == StatusCode::NO_CONTENT);
        let stored = out
            .body
            .filter(|_| replayable)
            .map(|b| json!({ "data": b.data, "meta": b.meta }));
        sqlx::query(
            "UPDATE idempotency_keys SET state = 'done', status_code = $4, response = $5, replayable = $6 \
              WHERE subject_kind = $1 AND subject_id = $2 AND key = $3",
        )
        .bind(kind.as_str())
        .bind(subject)
        .bind(key)
        .bind(i32::from(status.as_u16()))
        .bind(stored)
        .bind(replayable)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
    } else {
        sqlx::query("DELETE FROM idempotency_keys WHERE subject_kind = $1 AND subject_id = $2 AND key = $3")
            .bind(kind.as_str())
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
}
