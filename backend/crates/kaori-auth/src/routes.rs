//! Route `/auth/*`. Hợp đồng theo SRS-CONSENT mục 6 và BASE B2.
//!
//! | Route | Bộ trích | Việc |
//! |---|---|---|
//! | `POST /auth/login` | công khai | đăng nhập người dùng doanh nghiệp |
//! | `POST /auth/platform/login` | công khai | đăng nhập nhân viên Kaori |
//! | `POST /auth/mfa/verify` | công khai (phiếu MFA) | bước hai khi tài khoản bật MFA |
//! | `POST /auth/refresh` | công khai (refresh token) | xoay refresh token |
//! | `POST /auth/invitations/accept` | công khai (token lời mời) | đặt mật khẩu lần đầu hoặc đặt lại mật khẩu |
//! | `POST /auth/logout` | `AnySession` | kết thúc phiên |
//! | `GET /auth/policies/current` | công khai | bản hiện hành của văn bản bắt buộc |
//! | `GET /auth/policies/pending` | `AnySession` | văn bản tài khoản còn phải đồng ý |
//! | `GET /auth/policies/{id}` | công khai | toàn văn một phiên bản |
//! | `POST /auth/policies/consent` | `AnySession` | ghi sự đồng ý |
//! | `GET /auth/me` | `ActiveSession` | hồ sơ và quyền |
//! | `POST /auth/switch-enterprise` | `ActiveSession` | đổi pháp nhân làm việc |
//! | `POST /auth/mfa/enroll`, `/confirm` | `ActiveSession` | bật MFA |

use std::net::IpAddr;

use axum::extract::{FromRef, FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use kaori_http::{ApiJson, ApiPath, ApiQuery, ApiResult, RequestContext};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::extract::{ActiveSession, AnySession, AuthVerifier};
use crate::service::{
    AcceptOutcome, AccessToken, AuthService, ClientInfo, LoginOutcome, Me, MfaEnrollment, PolicyText, PolicyVersion,
    SessionTokens,
};
use crate::token::SubjectKind;

impl FromRef<AuthService> for AuthVerifier {
    fn from_ref(s: &AuthService) -> Self {
        s.verifier()
    }
}

/// Router `/auth/*`, đã gắn state; gộp vào ứng dụng bằng `Router::merge`.
pub fn router(service: AuthService) -> Router {
    Router::new()
        .route("/auth/login", post(login_user))
        .route("/auth/platform/login", post(login_platform))
        .route("/auth/mfa/verify", post(mfa_verify))
        .route("/auth/invitations/accept", post(accept_invitation))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
        .route("/auth/switch-enterprise", post(switch_enterprise))
        .route("/auth/mfa/enroll", post(mfa_enroll))
        .route("/auth/mfa/confirm", post(mfa_confirm))
        .route("/auth/policies/current", get(policies_current))
        .route("/auth/policies/pending", get(policies_pending))
        .route("/auth/policies/consent", post(policies_consent))
        .route("/auth/policies/{version_id}", get(policy_text))
        .layer(axum::middleware::map_response(no_store))
        .with_state(service)
}

/// Phản hồi chứa token và bí mật TOTP: proxy và trình duyệt không được lưu (RFC 6749 mục 5.1).
async fn no_store(mut resp: Response) -> Response {
    let h = resp.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::PRAGMA, HeaderValue::from_static("no-cache"));
    resp
}

/// Máy khách của request.
///
/// Địa chỉ IP chỉ lấy từ `X-Forwarded-For` khi cấu hình nói có proxy tin cậy
/// đứng trước (`KAORI_TRUSTED_PROXY_HOPS`): với N proxy, lấy phần tử thứ N tính
/// từ cuối, là địa chỉ mà proxy ngoài cùng nhìn thấy. Phần tử trước đó do máy
/// khách tự điền được nên không dùng. Không cấu hình thì để trống.
pub struct Client(pub ClientInfo);

pub fn forwarded_ip(header: Option<&str>, hops: usize) -> Option<IpAddr> {
    if hops == 0 {
        return None;
    }
    header?.rsplit(',').nth(hops - 1)?.trim().parse().ok()
}

impl<S> FromRequestParts<S> for Client
where
    AuthService: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let hops = AuthService::from_ref(state).config().trusted_proxy_hops;
        let xff = parts.headers.get("x-forwarded-for").and_then(|v| v.to_str().ok());
        let ip = forwarded_ip(xff, hops);
        let user_agent = parts
            .headers
            .get(header::USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.chars().take(512).collect());
        let request_id = parts.extensions.get::<RequestContext>().map(|c| c.request_id.clone());
        Ok(Client(ClientInfo {
            ip,
            user_agent,
            request_id,
        }))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoginBody {
    email: String,
    password: String,
    #[serde(default)]
    enterprise_id: Option<Uuid>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlatformLoginBody {
    email: String,
    password: String,
}

/// Phản hồi đăng nhập: có token, hoặc cần mã MFA.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum LoginResponse {
    Ok(Box<SessionTokens>),
    MfaRequired { mfa_challenge: String, expires_in: u64 },
}

impl From<LoginOutcome> for LoginResponse {
    fn from(o: LoginOutcome) -> Self {
        match o {
            LoginOutcome::Session(t) => LoginResponse::Ok(t),
            LoginOutcome::MfaRequired { challenge, expires_in } => LoginResponse::MfaRequired {
                mfa_challenge: challenge,
                expires_in,
            },
        }
    }
}

async fn login_user(
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<LoginBody>,
) -> ApiResult<Json<LoginResponse>> {
    let out = svc
        .login(SubjectKind::User, &b.email, b.password, b.enterprise_id, &client)
        .await?;
    Ok(Json(out.into()))
}

async fn login_platform(
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<PlatformLoginBody>,
) -> ApiResult<Json<LoginResponse>> {
    let out = svc
        .login(SubjectKind::PlatformAdmin, &b.email, b.password, None, &client)
        .await?;
    Ok(Json(out.into()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MfaVerifyBody {
    mfa_challenge: String,
    code: String,
}

async fn mfa_verify(
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<MfaVerifyBody>,
) -> ApiResult<Json<LoginResponse>> {
    let t = svc.verify_mfa(&b.mfa_challenge, &b.code, &client).await?;
    Ok(Json(LoginResponse::Ok(Box::new(t))))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AcceptBody {
    token: String,
    password: String,
    /// Phiên bản chính sách người dùng đã tự đánh dấu đồng ý trên màn hình nhận lời mời.
    #[serde(default)]
    accepted_policy_versions: Vec<Uuid>,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum AcceptResponse {
    Ok(Box<SessionTokens>),
    PasswordReset,
}

async fn accept_invitation(
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<AcceptBody>,
) -> ApiResult<Json<AcceptResponse>> {
    let out = svc
        .accept_invitation(&b.token, b.password, &b.accepted_policy_versions, &client)
        .await?;
    Ok(Json(match out {
        AcceptOutcome::Session(t) => AcceptResponse::Ok(t),
        AcceptOutcome::PasswordReset => AcceptResponse::PasswordReset,
    }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefreshBody {
    refresh_token: String,
}

async fn refresh(
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<RefreshBody>,
) -> ApiResult<Json<SessionTokens>> {
    Ok(Json(svc.refresh(&b.refresh_token, &client).await?))
}

async fn logout(State(svc): State<AuthService>, Client(client): Client, s: AnySession) -> ApiResult<StatusCode> {
    svc.logout(&s.identity, &client).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn me(State(svc): State<AuthService>, ActiveSession(id): ActiveSession) -> ApiResult<Json<Me>> {
    Ok(Json(svc.me(&id).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SwitchBody {
    enterprise_id: Uuid,
}

async fn switch_enterprise(
    State(svc): State<AuthService>,
    Client(client): Client,
    ActiveSession(id): ActiveSession,
    ApiJson(b): ApiJson<SwitchBody>,
) -> ApiResult<Json<AccessToken>> {
    Ok(Json(svc.switch_enterprise(&id, b.enterprise_id, &client).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MfaEnrollBody {
    /// Mật khẩu hiện tại: bật MFA cần xác thực lại.
    password: String,
}

async fn mfa_enroll(
    State(svc): State<AuthService>,
    Client(client): Client,
    ActiveSession(id): ActiveSession,
    ApiJson(b): ApiJson<MfaEnrollBody>,
) -> ApiResult<Json<MfaEnrollment>> {
    Ok(Json(svc.mfa_begin(&id, b.password, &client).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MfaConfirmBody {
    code: String,
}

async fn mfa_confirm(
    State(svc): State<AuthService>,
    Client(client): Client,
    ActiveSession(id): ActiveSession,
    ApiJson(b): ApiJson<MfaConfirmBody>,
) -> ApiResult<StatusCode> {
    svc.mfa_confirm(&id, &b.code, &client).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct PoliciesQuery {
    /// `enterprise` (mặc định) hoặc `platform`.
    #[serde(default)]
    audience: Option<String>,
    #[serde(default)]
    language: Option<String>,
}

async fn policies_current(
    State(svc): State<AuthService>,
    ApiQuery(q): ApiQuery<PoliciesQuery>,
) -> ApiResult<Json<Vec<PolicyVersion>>> {
    let kind = match q.audience.as_deref() {
        None | Some("enterprise") => SubjectKind::User,
        Some("platform") => SubjectKind::PlatformAdmin,
        Some(_) => {
            return Err(kaori_core::Problem::validation(
                "POLICY.AUDIENCE_INVALID",
                "audience nhận `enterprise` hoặc `platform`.",
            )
            .into())
        }
    };
    let language = q.language.unwrap_or_else(|| "vi".into());
    Ok(Json(svc.current_policies(kind, &language).await?))
}

async fn policies_pending(State(svc): State<AuthService>, s: AnySession) -> ApiResult<Json<Value>> {
    let pending = svc.pending_policies(&s.identity).await?;
    Ok(Json(json!({
        "policy_consent_required": !pending.is_empty(),
        "pending_policies": pending,
    })))
}

async fn policy_text(
    State(svc): State<AuthService>,
    ApiPath(version_id): ApiPath<Uuid>,
) -> ApiResult<Json<PolicyText>> {
    Ok(Json(svc.policy_text(version_id).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsentBody {
    /// Mã các phiên bản người dùng đã tự đánh dấu đồng ý (CS-02, CS-04).
    /// Ngôn ngữ ghi vào bằng chứng là ngôn ngữ của chính phiên bản đó (CS-05).
    accepted_policy_versions: Vec<Uuid>,
}

async fn policies_consent(
    State(svc): State<AuthService>,
    Client(client): Client,
    s: AnySession,
    ApiJson(b): ApiJson<ConsentBody>,
) -> ApiResult<StatusCode> {
    svc.consent(&s.identity, &b.accepted_policy_versions, &client).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwarded_ip_trusts_only_what_the_configured_proxies_appended() {
        let h = Some("6.6.6.6, 203.0.113.9, 10.0.0.5");
        assert_eq!(forwarded_ip(h, 0), None, "không cấu hình proxy: không tin header");
        assert_eq!(forwarded_ip(h, 1), "10.0.0.5".parse().ok());
        assert_eq!(forwarded_ip(h, 2), "203.0.113.9".parse().ok());
        assert_eq!(forwarded_ip(Some("không-phải-ip"), 1), None);
        assert_eq!(
            forwarded_ip(Some("1.2.3.4"), 2),
            None,
            "ít phần tử hơn số proxy: không đoán"
        );
        assert_eq!(forwarded_ip(None, 1), None);
    }
}
