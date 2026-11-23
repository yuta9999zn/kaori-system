//! Route `/auth/*`. Hợp đồng theo SRS-CONSENT mục 6 và BASE B2.
//!
//! | Route | Bộ trích | Việc |
//! |---|---|---|
//! | `POST /auth/login` | công khai | đăng nhập người dùng doanh nghiệp |
//! | `POST /auth/platform/login` | công khai | đăng nhập nhân viên Kaori |
//! | `POST /auth/mfa/verify` | công khai (phiếu MFA) | bước hai khi tài khoản bật MFA |
//! | `POST /auth/refresh` | công khai (refresh token) | xoay refresh token |
//! | `POST /auth/logout` | `AnySession` | kết thúc phiên |
//! | `GET /auth/policies/current` | công khai | bản hiện hành của văn bản bắt buộc |
//! | `GET /auth/policies/pending` | `AnySession` | văn bản tài khoản còn phải đồng ý |
//! | `GET /auth/policies/{id}` | công khai | toàn văn một phiên bản |
//! | `POST /auth/policies/consent` | `AnySession` | ghi sự đồng ý |
//! | `GET /auth/me` | `ActiveSession` | hồ sơ và quyền |
//! | `POST /auth/switch-enterprise` | `ActiveSession` | đổi pháp nhân làm việc |
//! | `POST /auth/mfa/enroll`, `/confirm` | `ActiveSession` | bật MFA |

use std::net::IpAddr;

use axum::extract::{FromRef, FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use axum::http::{header, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use kaori_http::{ApiJson, ApiResult, RequestContext};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::extract::{ActiveSession, AnySession, AuthVerifier};
use crate::service::{
    AccessToken, AuthService, ClientInfo, LoginOutcome, Me, MfaEnrollment, PolicyText, PolicyVersion, SessionTokens,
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
        .with_state(service)
}

/// Máy khách của request. Địa chỉ IP lấy phần tử CUỐI của `X-Forwarded-For`:
/// bộ cân bằng tải (ALB) nối địa chỉ nó thấy vào cuối, nên phần tử cuối là
/// thứ máy khách không tự điền được. Không có header (chạy thẳng ở máy lập
/// trình) thì để trống.
pub struct Client(pub ClientInfo);

impl<S: Send + Sync> FromRequestParts<S> for Client {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let ip = parts
            .headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit(',').next())
            .and_then(|v| v.trim().parse::<IpAddr>().ok());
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

async fn mfa_enroll(
    State(svc): State<AuthService>,
    ActiveSession(id): ActiveSession,
) -> ApiResult<Json<MfaEnrollment>> {
    Ok(Json(svc.mfa_begin(&id).await?))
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
    Query(q): Query<PoliciesQuery>,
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

async fn policy_text(State(svc): State<AuthService>, Path(version_id): Path<Uuid>) -> ApiResult<Json<PolicyText>> {
    Ok(Json(svc.policy_text(version_id).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsentBody {
    /// Mã các phiên bản người dùng đã tự đánh dấu đồng ý (CS-02, CS-04).
    accepted_policy_versions: Vec<Uuid>,
    /// Ngôn ngữ của văn bản đã hiển thị cho người dùng (CS-05).
    #[serde(default)]
    language: Option<String>,
}

async fn policies_consent(
    State(svc): State<AuthService>,
    Client(client): Client,
    s: AnySession,
    ApiJson(b): ApiJson<ConsentBody>,
) -> ApiResult<StatusCode> {
    svc.consent(&s.identity, &b.accepted_policy_versions, b.language.as_deref(), &client)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
