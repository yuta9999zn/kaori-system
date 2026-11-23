//! Route `/auth/*`. Hợp đồng theo SRS-CONSENT mục 6 và BASE B2.
//!
//! Phản hồi chứa token hoặc bí mật TOTP đều đánh dấu `no_replay`: nếu sau này
//! gắn lớp chống gửi trùng vào đây, bí mật vẫn không bị lưu.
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
use axum::http::{header, StatusCode};
use axum::Router;
use kaori_http::openapi::Envelope;
use kaori_http::{data, ApiJson, ApiPath, ApiQuery, ApiResult, Data, RequestContext};
use serde::{Deserialize, Serialize};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::extract::{ActiveSession, AnySession, AuthVerifier};
use crate::ratelimit::{AuthRateLimit, PublicRead, Refresh, SignIn};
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

/// Route `/auth/*` kèm đặc tả OpenAPI, chưa gắn state. Mỗi route đăng ký qua
/// `routes!` nên phải có `#[utoipa::path]`.
pub fn api() -> OpenApiRouter<AuthService> {
    OpenApiRouter::new()
        .routes(routes!(login_user))
        .routes(routes!(login_platform))
        .routes(routes!(mfa_verify))
        .routes(routes!(accept_invitation))
        .routes(routes!(refresh))
        .routes(routes!(logout))
        .routes(routes!(me))
        .routes(routes!(switch_enterprise))
        .routes(routes!(mfa_enroll))
        .routes(routes!(mfa_confirm))
        .routes(routes!(policies_current))
        .routes(routes!(policies_pending))
        .routes(routes!(policies_consent))
        .routes(routes!(policy_text))
}

/// Thân request tối đa của `/auth/*`.
pub const MAX_BODY: usize = 64 * 1024;

/// Router `/auth/*`, đã gắn state; gộp vào ứng dụng bằng `Router::merge`.
pub fn router(service: AuthService) -> Router {
    let (routes, _) = api().split_for_parts();
    routes
        // Thân của route xác thực chỉ là vài trường: chặn thân lớn trước khi đọc.
        .layer(axum::extract::DefaultBodyLimit::max(MAX_BODY))
        .layer(axum::middleware::map_response(kaori_http::no_store))
        .with_state(service)
}

/// Đặc tả OpenAPI của `/auth/*`.
pub fn openapi() -> utoipa::openapi::OpenApi {
    api().into_openapi()
}

/// Máy khách của request.
///
/// Địa chỉ IP chỉ lấy từ `X-Forwarded-For` khi cấu hình nói có proxy tin cậy
/// đứng trước (`KAORI_TRUSTED_PROXY_HOPS`): với N proxy, lấy phần tử thứ N tính
/// từ cuối, là địa chỉ mà proxy ngoài cùng nhìn thấy. Phần tử trước đó do máy
/// khách tự điền được nên không dùng. Không cấu hình thì để trống.
pub struct Client(pub ClientInfo);

/// Địa chỉ máy khách theo proxy tin cậy: gộp MỌI dòng `X-Forwarded-For` theo
/// thứ tự (proxy nào thêm dòng mới thay vì nối vào dòng cũ thì dòng đầu là do
/// máy khách tự gửi), tách theo byte `,` (header có byte ngoài ASCII vẫn đọc
/// được phần proxy đã thêm), lấy phần tử thứ `hops` tính từ cuối. `hops = 0`
/// hoặc không đủ phần tử thì `None`.
pub fn client_ip(parts: &Parts, hops: usize) -> Option<IpAddr> {
    if hops == 0 {
        return None;
    }
    let mut items: Vec<&[u8]> = Vec::new();
    for line in parts.headers.get_all("x-forwarded-for") {
        items.extend(line.as_bytes().split(|b| *b == b','));
    }
    let raw = items.into_iter().rev().nth(hops - 1)?;
    std::str::from_utf8(raw).ok()?.trim().parse().ok()
}

/// Địa chỉ của kết nối trực tiếp (có khi tiến trình phục vụ bằng
/// `into_make_service_with_connect_info`). Sau proxy, đây là địa chỉ của proxy.
pub fn peer_ip(parts: &Parts) -> Option<IpAddr> {
    parts
        .extensions
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
        .map(|c| c.0.ip())
}

impl<S> FromRequestParts<S> for Client
where
    AuthService: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let hops = AuthService::from_ref(state).config().trusted_proxy_hops;
        let ip = client_ip(parts, hops);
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

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct LoginBody {
    email: String,
    password: String,
    #[serde(default)]
    enterprise_id: Option<Uuid>,
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct PlatformLoginBody {
    email: String,
    password: String,
}

/// Phản hồi đăng nhập: có token, hoặc cần mã MFA.
#[derive(Serialize, utoipa::ToSchema)]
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

/// Đăng nhập người dùng doanh nghiệp. Tài khoản bật MFA nhận `mfa_required`.
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "auth",
    request_body = LoginBody,
    responses((status = 200, description = "Thành công", body = Envelope<LoginResponse>)),
)]
async fn login_user(
    _limit: AuthRateLimit<SignIn>,
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<LoginBody>,
) -> ApiResult<Data> {
    let out = svc
        .login(SubjectKind::User, &b.email, b.password, b.enterprise_id, &client)
        .await?;
    Ok(data(LoginResponse::from(out)).no_replay())
}

/// Đăng nhập nhân viên Kaori. Mọi vai đều phải qua MFA.
#[utoipa::path(
    post,
    path = "/auth/platform/login",
    tag = "auth",
    request_body = PlatformLoginBody,
    responses((status = 200, description = "Thành công", body = Envelope<LoginResponse>)),
)]
async fn login_platform(
    _limit: AuthRateLimit<SignIn>,
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<PlatformLoginBody>,
) -> ApiResult<Data> {
    let out = svc
        .login(SubjectKind::PlatformAdmin, &b.email, b.password, None, &client)
        .await?;
    Ok(data(LoginResponse::from(out)).no_replay())
}

/// Bước MFA xong: luôn có token (`status` là `ok`, như đăng nhập không cần MFA).
#[derive(Serialize, utoipa::ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
enum MfaVerified {
    Ok(Box<SessionTokens>),
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct MfaVerifyBody {
    mfa_challenge: String,
    code: String,
}

/// Bước hai của đăng nhập: mã TOTP kèm phiếu MFA.
#[utoipa::path(
    post,
    path = "/auth/mfa/verify",
    tag = "auth",
    request_body = MfaVerifyBody,
    responses((status = 200, description = "Thành công", body = Envelope<MfaVerified>)),
)]
async fn mfa_verify(
    _limit: AuthRateLimit<SignIn>,
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<MfaVerifyBody>,
) -> ApiResult<Data> {
    let t = svc.verify_mfa(&b.mfa_challenge, &b.code, &client).await?;
    Ok(data(MfaVerified::Ok(Box::new(t))).no_replay())
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct AcceptBody {
    token: String,
    password: String,
    /// Phiên bản chính sách người dùng đã tự đánh dấu đồng ý trên màn hình nhận lời mời.
    #[serde(default)]
    accepted_policy_versions: Vec<Uuid>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
enum AcceptResponse {
    Ok(Box<SessionTokens>),
    PasswordReset,
}

/// Nhận lời mời (đặt mật khẩu lần đầu, đăng nhập luôn) hoặc dùng token đặt lại mật khẩu.
#[utoipa::path(
    post,
    path = "/auth/invitations/accept",
    tag = "auth",
    request_body = AcceptBody,
    responses((status = 200, description = "Thành công", body = Envelope<AcceptResponse>)),
)]
async fn accept_invitation(
    _limit: AuthRateLimit<SignIn>,
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<AcceptBody>,
) -> ApiResult<Data> {
    let out = svc
        .accept_invitation(&b.token, b.password, &b.accepted_policy_versions, &client)
        .await?;
    Ok(data(match out {
        AcceptOutcome::Session(t) => AcceptResponse::Ok(t),
        AcceptOutcome::PasswordReset => AcceptResponse::PasswordReset,
    })
    .no_replay())
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct RefreshBody {
    refresh_token: String,
}

/// Xoay refresh token: trả cặp token mới, token cũ hết dùng được.
#[utoipa::path(
    post,
    path = "/auth/refresh",
    tag = "auth",
    request_body = RefreshBody,
    responses((status = 200, description = "Thành công", body = Envelope<SessionTokens>)),
)]
async fn refresh(
    _limit: AuthRateLimit<Refresh>,
    State(svc): State<AuthService>,
    Client(client): Client,
    ApiJson(b): ApiJson<RefreshBody>,
) -> ApiResult<Data> {
    Ok(data(svc.refresh(&b.refresh_token, &client).await?).no_replay())
}

/// Kết thúc phiên hiện tại.
#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "auth",
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
async fn logout(State(svc): State<AuthService>, Client(client): Client, s: AnySession) -> ApiResult<StatusCode> {
    svc.logout(&s.identity, &client).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Hồ sơ, pháp nhân đang làm việc và quyền của người đang đăng nhập.
#[utoipa::path(
    get,
    path = "/auth/me",
    tag = "auth",
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Me>)),
)]
async fn me(State(svc): State<AuthService>, ActiveSession(id): ActiveSession) -> ApiResult<Data> {
    Ok(data(svc.me(&id).await?))
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct SwitchBody {
    enterprise_id: Uuid,
}

/// Đổi pháp nhân làm việc: trả access token mới mang quyền ở pháp nhân đó.
#[utoipa::path(
    post,
    path = "/auth/switch-enterprise",
    tag = "auth",
    request_body = SwitchBody,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<AccessToken>)),
)]
async fn switch_enterprise(
    State(svc): State<AuthService>,
    Client(client): Client,
    ActiveSession(id): ActiveSession,
    ApiJson(b): ApiJson<SwitchBody>,
) -> ApiResult<Data> {
    Ok(data(svc.switch_enterprise(&id, b.enterprise_id, &client).await?).no_replay())
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct MfaEnrollBody {
    /// Mật khẩu hiện tại: bật MFA cần xác thực lại.
    password: String,
}

/// Bắt đầu bật MFA: cần mật khẩu hiện tại; trả bí mật TOTP để quét mã QR.
#[utoipa::path(
    post,
    path = "/auth/mfa/enroll",
    tag = "auth",
    request_body = MfaEnrollBody,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<MfaEnrollment>)),
)]
async fn mfa_enroll(
    _limit: AuthRateLimit<SignIn>,
    State(svc): State<AuthService>,
    Client(client): Client,
    ActiveSession(id): ActiveSession,
    ApiJson(b): ApiJson<MfaEnrollBody>,
) -> ApiResult<Data> {
    Ok(data(svc.mfa_begin(&id, b.password, &client).await?).no_replay())
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct MfaConfirmBody {
    code: String,
}

/// Xác nhận bật MFA bằng mã đầu tiên từ ứng dụng xác thực.
#[utoipa::path(
    post,
    path = "/auth/mfa/confirm",
    tag = "auth",
    request_body = MfaConfirmBody,
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
async fn mfa_confirm(
    _limit: AuthRateLimit<SignIn>,
    State(svc): State<AuthService>,
    Client(client): Client,
    ActiveSession(id): ActiveSession,
    ApiJson(b): ApiJson<MfaConfirmBody>,
) -> ApiResult<StatusCode> {
    svc.mfa_confirm(&id, &b.code, &client).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Loại tài khoản của văn bản chính sách. Chỉ để mô tả: handler đọc chuỗi và
/// trả `POLICY.AUDIENCE_INVALID` khi sai.
#[derive(utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum Audience {
    Enterprise,
    Platform,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
struct PoliciesQuery {
    /// Loại tài khoản; mặc định `enterprise`.
    #[serde(default)]
    #[param(inline, value_type = Option<Audience>)]
    audience: Option<String>,
    #[serde(default)]
    language: Option<String>,
}

/// Bản hiện hành của các văn bản bắt buộc (điều khoản, quyền riêng tư).
#[utoipa::path(
    get,
    path = "/auth/policies/current",
    tag = "auth",
    params(PoliciesQuery),
    responses((status = 200, description = "Thành công", body = Envelope<Vec<PolicyVersion>>)),
)]
async fn policies_current(
    _limit: AuthRateLimit<PublicRead>,
    State(svc): State<AuthService>,
    ApiQuery(q): ApiQuery<PoliciesQuery>,
) -> ApiResult<Data> {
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
    Ok(data(svc.current_policies(kind, &language).await?))
}

/// Văn bản tài khoản còn phải đồng ý.
#[derive(Serialize, utoipa::ToSchema)]
struct PendingPolicies {
    policy_consent_required: bool,
    pending_policies: Vec<PolicyVersion>,
}

/// Văn bản tài khoản còn phải đồng ý trước khi dùng tiếp.
#[utoipa::path(
    get,
    path = "/auth/policies/pending",
    tag = "auth",
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<PendingPolicies>)),
)]
async fn policies_pending(State(svc): State<AuthService>, s: AnySession) -> ApiResult<Data> {
    let pending = svc.pending_policies(&s.identity).await?;
    Ok(data(PendingPolicies {
        policy_consent_required: !pending.is_empty(),
        pending_policies: pending,
    }))
}

/// Toàn văn một phiên bản văn bản.
#[utoipa::path(
    get,
    path = "/auth/policies/{version_id}",
    tag = "auth",
    params(("version_id" = Uuid, Path, description = "Mã phiên bản")),
    responses((status = 200, description = "Thành công", body = Envelope<PolicyText>)),
)]
async fn policy_text(
    _limit: AuthRateLimit<PublicRead>,
    State(svc): State<AuthService>,
    ApiPath(version_id): ApiPath<Uuid>,
) -> ApiResult<Data> {
    Ok(data(svc.policy_text(version_id).await?))
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct ConsentBody {
    // CS-02, CS-04; ngôn ngữ ghi vào bằng chứng là ngôn ngữ của chính phiên bản đó (CS-05).
    /// Mã các phiên bản người dùng đã tự đánh dấu đồng ý.
    accepted_policy_versions: Vec<Uuid>,
}

/// Ghi sự đồng ý với các phiên bản văn bản đã chọn.
#[utoipa::path(
    post,
    path = "/auth/policies/consent",
    tag = "auth",
    request_body = ConsentBody,
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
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

    fn parts(lines: &[&[u8]]) -> Parts {
        let mut req = axum::http::Request::builder();
        for l in lines {
            req = req.header(
                "x-forwarded-for",
                axum::http::HeaderValue::from_bytes(l).unwrap_or_else(|e| panic!("{e}")),
            );
        }
        req.body(()).unwrap_or_else(|e| panic!("{e}")).into_parts().0
    }

    #[test]
    fn client_ip_trusts_only_what_the_configured_proxies_appended() {
        let p = parts(&[b"6.6.6.6, 203.0.113.9, 10.0.0.5"]);
        assert_eq!(client_ip(&p, 0), None, "không cấu hình proxy: không tin header");
        assert_eq!(client_ip(&p, 1), "10.0.0.5".parse().ok());
        assert_eq!(client_ip(&p, 2), "203.0.113.9".parse().ok());
        assert_eq!(client_ip(&parts(&[b"khong-phai-ip"]), 1), None);
        assert_eq!(
            client_ip(&parts(&[b"1.2.3.4"]), 2),
            None,
            "ít phần tử hơn số proxy: không đoán"
        );
        assert_eq!(client_ip(&parts(&[]), 1), None);
        // Proxy thêm dòng mới: dòng đầu do máy khách tự gửi, không được thắng.
        let two = parts(&[b"9.9.9.9", b"203.0.113.9"]);
        assert_eq!(client_ip(&two, 1), "203.0.113.9".parse().ok());
        // Byte ngoài ASCII do máy khách gửi không làm mất phần proxy đã nối.
        let junk = parts(&[b"\x80\xff, 203.0.113.9"]);
        assert_eq!(client_ip(&junk, 1), "203.0.113.9".parse().ok());
    }
}
