//! Nghiệp vụ xác thực: đăng nhập, MFA, làm mới token, đăng xuất, đổi pháp
//! nhân, đồng ý chính sách.
//!
//! Mọi thao tác chạy trong giao dịch quản trị (`AdminTx`): lúc đăng nhập chưa
//! biết tenant, và bảng phiên chỉ quản trị đọc được. Mỗi kết cục đáng kể ghi
//! một dòng nhật ký kiểm toán trong cùng giao dịch (K-6).
//!
//! Băm mật khẩu (vài chục mili giây) không bao giờ chạy khi đang giữ kết nối
//! hay khoá dòng: đọc tài khoản, trả kết nối, kiểm mật khẩu, rồi mới mở giao
//! dịch để ghi và kiểm lại trạng thái.
//!
//! Thứ tự khoá cố định để không có khoá chết: dòng `users`/`platform_admins`
//! trước, dòng `auth_sessions` sau. `refresh` không khoá dòng tài khoản.

use std::fmt;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use kaori_core::ids::new_id;
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_db::{map_error, AdminGrant, AdminTx, Db};
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::crypto::{base32_encode, new_refresh_token, sha256_hex, SecretBox};
use crate::extract::{AuthVerifier, Identity};
use crate::invitation;
use crate::permission::{PlatformRole, Role};
use crate::token::{ChallengeClaims, Claims, GrantClaim, JwtKeys, SubjectKind, AUD_ACCESS, AUD_MFA, ISSUER};
use crate::totp;

/// Sai mật khẩu hoặc mã MFA liên tiếp bao nhiêu lần thì khoá tạm.
const LOCK_AFTER: i32 = 5;
const LOCK_MINUTES: i32 = 15;
/// Refresh token không dùng quá chừng này thì hết hạn (phiên bỏ quên).
const REFRESH_IDLE: Duration = Duration::from_secs(3 * 24 * 3600);
/// Refresh token vừa đổi mà được gửi lại trong khoảng này thì coi là thử lại
/// (phản hồi trước bị mất trên đường về), không phải bị đánh cắp.
const REFRESH_GRACE_S: i32 = 30;
/// Thời gian để nhập mã MFA sau khi mật khẩu đúng.
const CHALLENGE_TTL: Duration = Duration::from_secs(5 * 60);
const MFA_ISSUER: &str = "Kaori";

/// Cấu hình của xác thực. Đọc từ `kaori_core::Config` ở `main`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthConfig {
    pub access_ttl: Duration,
    pub session_max: Duration,
    /// Số proxy tin cậy trước tiến trình; 0 thì không đọc `X-Forwarded-For`.
    pub trusted_proxy_hops: usize,
    /// Request mỗi phút cho một địa chỉ IP ở các route xác thực công khai.
    pub rate_per_min: u32,
}

impl Default for AuthConfig {
    fn default() -> Self {
        AuthConfig {
            access_ttl: Duration::from_secs(15 * 60),
            session_max: Duration::from_secs(30 * 24 * 3600),
            trusted_proxy_hops: 0,
            rate_per_min: 20,
        }
    }
}

/// Thông tin về máy khách, ghi vào phiên, sự đồng ý và nhật ký.
#[derive(Debug, Clone, Default)]
pub struct ClientInfo {
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct PolicyVersion {
    pub id: Uuid,
    pub document_code: String,
    pub title: String,
    pub version: String,
    pub language: String,
    pub effective_at: DateTime<Utc>,
    pub change_summary: String,
    pub requires_reconsent: bool,
    pub content_sha256: String,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct PolicyText {
    #[serde(flatten)]
    pub version: PolicyVersion,
    pub body_md: String,
}

/// Kết quả đăng nhập thành công hoặc làm mới token.
#[derive(Clone, Serialize, utoipa::ToSchema)]
pub struct SessionTokens {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub refresh_token: String,
    pub refresh_expires_at: DateTime<Utc>,
    pub enterprise_id: Option<Uuid>,
    /// Pháp nhân đang làm việc vừa bị đổi vì quyền ở pháp nhân cũ đã bị thu
    /// hồi. Giao diện phải tải lại ngữ cảnh, không ghi tiếp vào màn hình cũ.
    pub enterprise_changed: bool,
    // SRS-CONSENT mục 6.
    /// Còn văn bản phải đồng ý: token chỉ gọi được các route `/auth/policies/*`.
    pub policy_consent_required: bool,
    pub pending_policies: Vec<PolicyVersion>,
}

impl fmt::Debug for SessionTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionTokens")
            .field("access_token", &"[redacted]")
            .field("refresh_token", &"[redacted]")
            .field("enterprise_id", &self.enterprise_id)
            .field("policy_consent_required", &self.policy_consent_required)
            .finish_non_exhaustive()
    }
}

#[derive(Clone)]
pub enum LoginOutcome {
    Session(Box<SessionTokens>),
    /// Mật khẩu đúng, cần mã MFA: gửi `challenge` cùng mã tới `/auth/mfa/verify`.
    MfaRequired {
        challenge: String,
        expires_in: u64,
    },
}

impl fmt::Debug for LoginOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoginOutcome::Session(t) => f.debug_tuple("Session").field(t).finish(),
            LoginOutcome::MfaRequired { .. } => f.write_str("MfaRequired([redacted])"),
        }
    }
}

/// Kết quả nhận lời mời.
#[derive(Debug, Clone)]
pub enum AcceptOutcome {
    /// Lời mời: tài khoản đã kích hoạt và đăng nhập luôn.
    Session(Box<SessionTokens>),
    /// Đặt lại mật khẩu: đã đổi, đăng nhập lại bằng mật khẩu mới.
    PasswordReset,
}

#[derive(Clone, Serialize, utoipa::ToSchema)]
pub struct AccessToken {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub enterprise_id: Option<Uuid>,
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessToken")
            .field("enterprise_id", &self.enterprise_id)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Serialize, utoipa::ToSchema)]
pub struct MfaEnrollment {
    /// Bí mật base32, cho người nhập tay vào ứng dụng xác thực.
    pub secret: String,
    /// Nội dung mã QR.
    pub otpauth_uri: String,
}

impl fmt::Debug for MfaEnrollment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MfaEnrollment([redacted])")
    }
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct MeGrant {
    pub enterprise_id: Uuid,
    pub legal_name: String,
    pub role: Role,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct Me {
    pub kind: SubjectKind,
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub workspace_id: Option<Uuid>,
    pub enterprise_id: Option<Uuid>,
    pub grants: Vec<MeGrant>,
    pub platform_role: Option<PlatformRole>,
    pub mfa_enabled: bool,
    pub mfa_verified: bool,
}

#[derive(sqlx::FromRow)]
struct SubjectRow {
    id: Uuid,
    workspace_id: Option<Uuid>,
    email: String,
    display_name: String,
    password_hash: Option<String>,
    status: String,
    workspace_active: bool,
    locale: String,
    mfa_secret_enc: Option<String>,
    mfa_pending_enc: Option<String>,
    mfa_last_step: Option<i64>,
    role: Option<String>,
    authz_epoch: i64,
    lock_left_s: Option<i64>,
}

impl SubjectRow {
    /// Tài khoản dùng được để đăng nhập (chưa xét khoá tạm).
    fn active(&self) -> bool {
        self.status == "active" && self.workspace_active
    }
}

#[derive(sqlx::FromRow)]
struct RefreshRow {
    id: Uuid,
    family_id: Uuid,
    subject_kind: String,
    subject_id: Uuid,
    enterprise_id: Option<Uuid>,
    mfa_verified: bool,
    live: bool,
    revoked: bool,
    revoked_reason: Option<String>,
    revoked_recently: bool,
    family_started: DateTime<Utc>,
}

fn invalid_credentials() -> Problem {
    Problem::unauthenticated(
        "AUTH.INVALID_CREDENTIALS",
        "Email hoặc mật khẩu không đúng. Nhập sai nhiều lần liên tiếp thì tài khoản tạm khoá 15 phút.",
    )
}

fn mfa_invalid() -> Problem {
    Problem::unauthenticated(
        "AUTH.MFA_INVALID",
        "Mã xác thực không đúng hoặc đã được dùng. Nhập sai nhiều lần liên tiếp thì tài khoản tạm khoá 15 phút.",
    )
}

fn refresh_invalid() -> Problem {
    Problem::unauthenticated(
        "AUTH.REFRESH_INVALID",
        "Phiên đăng nhập không còn hiệu lực. Hãy đăng nhập lại.",
    )
}

fn actor(kind: SubjectKind, id: Uuid) -> Actor {
    match kind {
        SubjectKind::User => Actor::User(id),
        SubjectKind::PlatformAdmin => Actor::PlatformAdmin(id),
    }
}

fn audience(kind: SubjectKind) -> &'static str {
    match kind {
        SubjectKind::User => "enterprise",
        SubjectKind::PlatformAdmin => "platform",
    }
}

fn parse_kind(s: &str) -> Result<SubjectKind, Problem> {
    match s {
        "user" => Ok(SubjectKind::User),
        "platform_admin" => Ok(SubjectKind::PlatformAdmin),
        other => Err(Problem::internal_msg(format!(
            "loại chủ thể không biết trong auth_sessions: {other:?}"
        ))),
    }
}

fn ip_text(c: &ClientInfo) -> Option<String> {
    c.ip.map(|ip| ip.to_string())
}

fn secs(d: Duration) -> i64 {
    i64::try_from(d.as_secs()).unwrap_or(i64::MAX)
}

/// K-19: span của request mang chủ thể và tenant ngay khi biết.
fn record_span(subject: Uuid, enterprise: Option<Uuid>) {
    let span = tracing::Span::current();
    span.record("user_id", subject.to_string());
    if let Some(e) = enterprise {
        span.record("tenant_id", e.to_string());
    }
}

/// Khoá để đọc một tài khoản. Tên cột lấy từ tập đóng, không từ dữ liệu gửi lên.
#[derive(Clone, Copy)]
enum By {
    Id(Uuid),
    Email,
}

/// Câu đọc một tài khoản. Tên bảng lấy từ `SubjectKind` (tập đóng).
fn subject_sql(kind: SubjectKind, by_email: bool, lock: bool) -> String {
    let (ws, ws_active, role, locale) = match kind {
        SubjectKind::User => (
            "t.workspace_id",
            "coalesce((SELECT w.status = 'active' FROM workspaces w WHERE w.id = t.workspace_id), false)",
            "NULL::text",
            "t.locale",
        ),
        SubjectKind::PlatformAdmin => ("NULL::uuid", "true", "t.role", "'vi-VN'::text"),
    };
    format!(
        "SELECT t.id, {ws} AS workspace_id, t.email, t.display_name, t.password_hash, t.status, \
                {ws_active} AS workspace_active, {locale} AS locale, \
                t.mfa_secret_enc, t.mfa_pending_enc, t.mfa_last_step, {role} AS role, t.authz_epoch, \
                CASE WHEN t.locked_until > now() THEN ceil(extract(epoch FROM t.locked_until - now()))::bigint END AS lock_left_s \
           FROM {table} t WHERE {key}{lock}",
        table = kind.table(),
        key = if by_email { "t.email = $1" } else { "t.id = $1::uuid" },
        lock = if lock { " FOR UPDATE OF t" } else { "" }
    )
}

async fn fetch_subject(
    conn: &mut PgConnection,
    kind: SubjectKind,
    by: By,
    email: &str,
    lock: bool,
) -> Result<Option<SubjectRow>, Problem> {
    let (sql, key) = match by {
        By::Id(id) => (subject_sql(kind, false, lock), id.to_string()),
        By::Email => (subject_sql(kind, true, lock), email.to_string()),
    };
    sqlx::query_as(&sql)
        .bind(key)
        .fetch_optional(conn)
        .await
        .map_err(map_error)
}

/// Dịch vụ xác thực. Rẻ để sao chép (một con trỏ).
#[derive(Clone)]
pub struct AuthService {
    inner: Arc<Inner>,
}

struct Inner {
    db: Db,
    grant: AdminGrant,
    keys: Arc<JwtKeys>,
    mfa_box: SecretBox,
    cfg: AuthConfig,
    limiter: crate::ratelimit::RateLimiter,
}

impl AuthService {
    pub fn new(db: Db, grant: AdminGrant, keys: JwtKeys, mfa_box: SecretBox, cfg: AuthConfig) -> Self {
        AuthService {
            inner: Arc::new(Inner {
                db,
                grant,
                keys: Arc::new(keys),
                mfa_box,
                limiter: crate::ratelimit::RateLimiter::new(cfg.rate_per_min),
                cfg,
            }),
        }
    }

    /// Bộ kiểm token cho state của các router khác (module).
    pub fn verifier(&self) -> AuthVerifier {
        AuthVerifier::new(self.inner.keys.clone(), self.inner.db.clone())
    }

    pub fn config(&self) -> &AuthConfig {
        &self.inner.cfg
    }

    /// Bộ đếm tần suất của các route xác thực công khai (B4c).
    pub fn rate_limiter(&self) -> &crate::ratelimit::RateLimiter {
        &self.inner.limiter
    }

    async fn tx(&self, reason: &'static str) -> Result<AdminTx, Problem> {
        self.inner.db.admin(&self.inner.grant, reason).await
    }

    /// Đọc tài khoản không khoá dòng, trả kết nối ngay.
    async fn peek(&self, kind: SubjectKind, by: By, email: &str) -> Result<Option<SubjectRow>, Problem> {
        let mut tx = self.tx("auth.read").await?;
        let row = fetch_subject(tx.conn(), kind, by, email, false).await?;
        tx.rollback().await?;
        Ok(row)
    }

    // ------------------------------------------------------------ đăng nhập

    /// Đăng nhập bằng email và mật khẩu. `enterprise_id` là pháp nhân muốn làm
    /// việc (người có quyền ở nhiều pháp nhân); bỏ trống thì lấy pháp nhân được
    /// cấp quyền sớm nhất.
    ///
    /// Email không tồn tại, mật khẩu sai, tài khoản đang khoá tạm hay không còn
    /// hoạt động đều trả CÙNG một lỗi và tốn cùng thời gian: phản hồi không cho
    /// biết email nào có tài khoản.
    pub async fn login(
        &self,
        kind: SubjectKind,
        email: &str,
        password: String,
        enterprise_id: Option<Uuid>,
        client: &ClientInfo,
    ) -> Result<LoginOutcome, Problem> {
        let email = email.trim().to_lowercase();
        let Some(seen) = self.peek(kind, By::Email, &email).await? else {
            crate::password::verify(password, None).await?;
            return Err(invalid_credentials());
        };
        let usable = seen.active() && seen.lock_left_s.is_none();
        let hash = if usable { seen.password_hash.clone() } else { None };
        let ok = crate::password::verify(password, hash).await?;

        let mut tx = self.tx("auth.login").await?;
        let s = fetch_subject(tx.conn(), kind, By::Id(seen.id), "", true)
            .await?
            .ok_or_else(invalid_credentials)?;
        // Kiểm lại sau khi khoá dòng: trạng thái có thể đã đổi trong lúc băm.
        if !ok || !s.active() || s.lock_left_s.is_some() || s.password_hash != seen.password_hash {
            let reason = if s.lock_left_s.is_some() {
                "locked"
            } else if !s.active() {
                "inactive"
            } else {
                "bad_credentials"
            };
            self.record_failure(&mut tx, kind, &s, "auth.login", reason, client)
                .await?;
            tx.commit().await?;
            return Err(invalid_credentials());
        }
        if s.mfa_secret_enc.is_some() {
            tx.rollback().await?;
            let now = Utc::now().timestamp();
            let challenge = self.inner.keys.sign(&ChallengeClaims {
                iss: ISSUER.into(),
                aud: AUD_MFA.into(),
                sub: s.id,
                kind,
                iat: now,
                exp: now + secs(CHALLENGE_TTL),
                jti: new_id(),
                ent: enterprise_id,
            })?;
            return Ok(LoginOutcome::MfaRequired {
                challenge,
                expires_in: CHALLENGE_TTL.as_secs(),
            });
        }
        let tokens = self.complete_login(tx, kind, s, enterprise_id, false, client).await?;
        Ok(LoginOutcome::Session(Box::new(tokens)))
    }

    /// Bước hai của đăng nhập khi tài khoản bật MFA.
    pub async fn verify_mfa(&self, challenge: &str, code: &str, client: &ClientInfo) -> Result<SessionTokens, Problem> {
        let c: ChallengeClaims = self.inner.keys.verify(challenge, AUD_MFA)?;
        let mut tx = self.tx("auth.mfa_verify").await?;
        let s = fetch_subject(tx.conn(), c.kind, By::Id(c.sub), "", true)
            .await?
            .ok_or_else(mfa_invalid)?;
        let blocked = if s.lock_left_s.is_some() {
            Some("locked")
        } else if !s.active() {
            Some("inactive")
        } else {
            None
        };
        let step = match (blocked, s.mfa_secret_enc.as_deref()) {
            (None, Some(sealed)) => {
                let secret = self.inner.mfa_box.open(sealed, s.id.as_bytes())?;
                let now = u64::try_from(Utc::now().timestamp()).unwrap_or_default();
                totp::verify(&secret, code, now, s.mfa_last_step)
            }
            _ => None,
        };
        let Some(step) = step else {
            self.record_failure(
                &mut tx,
                c.kind,
                &s,
                "auth.mfa_verify",
                blocked.unwrap_or("bad_code"),
                client,
            )
            .await?;
            tx.commit().await?;
            return Err(mfa_invalid());
        };
        sqlx::query(&format!(
            "UPDATE {} SET mfa_last_step = $2 WHERE id = $1",
            c.kind.table()
        ))
        .bind(s.id)
        .bind(i64::try_from(step).unwrap_or(i64::MAX))
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        self.complete_login(tx, c.kind, s, c.ent, true, client).await
    }

    /// Ghi một lần thất bại. Tài khoản đang khoá thì không đếm thêm (không
    /// kéo dài khoá) nhưng vẫn ghi nhật ký: dò mật khẩu trong lúc khoá vẫn để lại dấu vết.
    async fn record_failure(
        &self,
        tx: &mut AdminTx,
        kind: SubjectKind,
        s: &SubjectRow,
        action: &'static str,
        reason: &str,
        client: &ClientInfo,
    ) -> Result<(), Problem> {
        let locked = if reason == "bad_credentials" || reason == "bad_code" {
            sqlx::query_scalar::<_, bool>(&format!(
                "UPDATE {} SET \
                     locked_until  = CASE WHEN failed_logins + 1 >= $2 THEN now() + make_interval(mins => $3) ELSE locked_until END, \
                     failed_logins = CASE WHEN failed_logins + 1 >= $2 THEN 0 ELSE failed_logins + 1 END \
                 WHERE id = $1 RETURNING coalesce(locked_until > now(), false)",
                kind.table()
            ))
            .bind(s.id)
            .bind(LOCK_AFTER)
            .bind(LOCK_MINUTES)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?
        } else {
            s.lock_left_s.is_some()
        };
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(kind, s.id), action, Outcome::Denied)
                .workspace(s.workspace_id)
                .request(client.request_id.as_deref())
                .details(json!({ "reason": reason, "locked": locked })),
        )
        .await
    }

    /// Quyền đang hiệu lực của người dùng, chỉ trong workspace của chính họ.
    async fn grants(
        conn: &mut PgConnection,
        user_id: Uuid,
        workspace_id: Option<Uuid>,
    ) -> Result<Vec<GrantClaim>, Problem> {
        let rows: Vec<(Uuid, String, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
            "SELECT g.enterprise_id, g.role, g.branch_id, g.department_id \
               FROM user_enterprise_grants g JOIN enterprises e ON e.id = g.enterprise_id \
              WHERE g.user_id = $1 AND e.workspace_id = $2 AND g.revoked_at IS NULL AND e.status = 'active' \
              ORDER BY g.granted_at, g.id",
        )
        .bind(user_id)
        .bind(workspace_id)
        .fetch_all(conn)
        .await
        .map_err(map_error)?;
        rows.into_iter()
            .map(|(e, r, b, d)| {
                Ok(GrantClaim {
                    enterprise_id: e,
                    role: r.parse()?,
                    branch_id: b,
                    department_id: d,
                })
            })
            .collect()
    }

    /// Chọn pháp nhân làm việc trong các pháp nhân được cấp quyền.
    fn pick(grants: &[GrantClaim], wanted: Option<Uuid>) -> Result<Uuid, Problem> {
        let first = grants.first().ok_or_else(|| {
            Problem::forbidden(
                "AUTH.NO_ENTERPRISE_ACCESS",
                "Tài khoản chưa được cấp quyền ở pháp nhân nào. Liên hệ quản lý của doanh nghiệp.",
            )
        })?;
        match wanted {
            None => Ok(first.enterprise_id),
            Some(w) if grants.iter().any(|g| g.enterprise_id == w) => Ok(w),
            Some(_) => Err(Problem::forbidden(
                "AUTH.ENTERPRISE_NOT_GRANTED",
                "Bạn không có quyền làm việc ở pháp nhân đã chọn.",
            )),
        }
    }

    async fn complete_login(
        &self,
        mut tx: AdminTx,
        kind: SubjectKind,
        s: SubjectRow,
        wanted: Option<Uuid>,
        mfa: bool,
        client: &ClientInfo,
    ) -> Result<SessionTokens, Problem> {
        let (grants, ent) = match kind {
            SubjectKind::User => {
                let grants = Self::grants(tx.conn(), s.id, s.workspace_id).await?;
                match Self::pick(&grants, wanted) {
                    Ok(e) => (grants, Some(e)),
                    Err(p) => {
                        audit::record(
                            tx.conn(),
                            &AuditEntry::new(actor(kind, s.id), "auth.login", Outcome::Denied)
                                .workspace(s.workspace_id)
                                .request(client.request_id.as_deref())
                                .details(json!({ "reason": p.code })),
                        )
                        .await?;
                        tx.commit().await?;
                        return Err(p);
                    }
                }
            }
            SubjectKind::PlatformAdmin => (Vec::new(), None),
        };
        record_span(s.id, ent);
        sqlx::query(&format!(
            "UPDATE {} SET failed_logins = 0, locked_until = NULL, last_login_at = now() WHERE id = $1",
            kind.table()
        ))
        .bind(s.id)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;

        let family = Uuid::now_v7();
        let expires = Utc::now() + chrono::Duration::seconds(secs(REFRESH_IDLE.min(self.inner.cfg.session_max)));
        let refresh = insert_refresh(tx.conn(), family, kind, s.id, s.workspace_id, ent, mfa, expires, client).await?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(kind, s.id), "auth.login", Outcome::Success)
                .workspace(s.workspace_id)
                .enterprise(ent)
                .target("session", family)
                .request(client.request_id.as_deref())
                .details(json!({ "mfa": mfa })),
        )
        .await?;
        let pending = pending_policies(tx.conn(), kind, s.id, &s.locale).await?;
        let prole = s.role.as_deref().map(str::parse).transpose()?;
        // Ký trước khi commit: lỗi ở bước ký thì không có phiên nào được tạo.
        let access = self.sign_access(
            kind,
            s.id,
            family,
            s.workspace_id,
            ent,
            grants,
            prole,
            mfa,
            s.authz_epoch,
        )?;
        tx.commit().await?;
        Ok(SessionTokens {
            access_token: access,
            token_type: "Bearer",
            expires_in: self.inner.cfg.access_ttl.as_secs(),
            refresh_token: refresh,
            refresh_expires_at: expires,
            enterprise_id: ent,
            enterprise_changed: false,
            policy_consent_required: !pending.is_empty(),
            pending_policies: pending,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn sign_access(
        &self,
        kind: SubjectKind,
        sub: Uuid,
        sid: Uuid,
        ws: Option<Uuid>,
        ent: Option<Uuid>,
        grants: Vec<GrantClaim>,
        prole: Option<PlatformRole>,
        mfa: bool,
        epoch: i64,
    ) -> Result<String, Problem> {
        let now = Utc::now().timestamp();
        self.inner.keys.sign(&Claims {
            iss: ISSUER.into(),
            aud: AUD_ACCESS.into(),
            sub,
            sid,
            kind,
            iat: now,
            exp: now + secs(self.inner.cfg.access_ttl),
            jti: new_id(),
            mfa,
            ep: epoch,
            ws,
            ent,
            grants,
            prole,
        })
    }

    // ------------------------------------------------------------ phiên

    async fn revoke_by_system(
        &self,
        tx: &mut AdminTx,
        kind: SubjectKind,
        subject: Uuid,
        family: Uuid,
        reason: &str,
        client: &ClientInfo,
    ) -> Result<(), Problem> {
        revoke_family(tx.conn(), family, reason).await?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(Actor::System, "auth.session_revoke", Outcome::Success)
                .target("session", family)
                .request(client.request_id.as_deref())
                .details(json!({ "reason": reason, "subject_kind": kind.as_str(), "subject_id": subject })),
        )
        .await
    }

    /// Đổi refresh token lấy cặp token mới. Refresh token cũ hết hiệu lực ngay.
    ///
    /// Một refresh token đã đổi mà bị gửi lại sau khoảng ân hạn nghĩa là nó đã
    /// lọt ra ngoài: cả phiên bị thu hồi, cả người dùng thật lẫn kẻ đánh cắp
    /// đều phải đăng nhập lại. Gửi lại TRONG khoảng ân hạn (phản hồi trước bị
    /// mất trên đường về, hai request đồng thời) thì cấp cặp mới.
    pub async fn refresh(&self, refresh_token: &str, client: &ClientInfo) -> Result<SessionTokens, Problem> {
        let mut tx = self.tx("auth.refresh").await?;
        let row: Option<RefreshRow> = sqlx::query_as(
            "SELECT s.id, s.family_id, s.subject_kind, s.subject_id, s.enterprise_id, s.mfa_verified, \
                    s.expires_at > now() AS live, s.revoked_at IS NOT NULL AS revoked, s.revoked_reason, \
                    coalesce(s.revoked_at > now() - make_interval(secs => $2), false) AS revoked_recently, \
                    (SELECT min(f.created_at) FROM auth_sessions f WHERE f.family_id = s.family_id) AS family_started \
               FROM auth_sessions s WHERE s.refresh_token_hash = $1 FOR UPDATE OF s",
        )
        .bind(sha256_hex(refresh_token.trim().as_bytes()))
        .bind(f64::from(REFRESH_GRACE_S))
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        let Some(r) = row else {
            return Err(refresh_invalid());
        };
        let kind = parse_kind(&r.subject_kind)?;

        // Dòng sẽ bị thay: chính dòng này, hoặc (trong khoảng ân hạn) các dòng
        // còn sống của họ token.
        let (replace, prev_ent, mfa) = if !r.revoked {
            if !r.live {
                return Err(refresh_invalid());
            }
            (vec![r.id], r.enterprise_id, r.mfa_verified)
        } else if r.revoked_reason.as_deref() == Some("rotated") {
            let live: Vec<(Uuid, Option<Uuid>, bool)> = if r.revoked_recently {
                sqlx::query_as(
                    "SELECT id, enterprise_id, mfa_verified FROM auth_sessions \
                      WHERE family_id = $1 AND revoked_at IS NULL AND expires_at > now() FOR UPDATE",
                )
                .bind(r.family_id)
                .fetch_all(tx.conn())
                .await
                .map_err(map_error)?
            } else {
                Vec::new()
            };
            let Some(&(_, ent, mfa)) = live.first() else {
                if r.revoked_recently {
                    // Họ token đã hết sống (đăng xuất, thu hồi): không phải dùng lại.
                    return Err(refresh_invalid());
                }
                revoke_family(tx.conn(), r.family_id, "reuse_detected").await?;
                audit::record(
                    tx.conn(),
                    &AuditEntry::new(actor(kind, r.subject_id), "auth.refresh", Outcome::Denied)
                        .enterprise(r.enterprise_id)
                        .target("session", r.family_id)
                        .request(client.request_id.as_deref())
                        .details(json!({ "reason": "reuse_detected" })),
                )
                .await?;
                tx.commit().await?;
                record_span(r.subject_id, r.enterprise_id);
                return Err(Problem::unauthenticated(
                    "AUTH.REFRESH_REUSED",
                    "Phiên đã bị thu hồi vì một token cũ bị dùng lại. Hãy đăng nhập lại.",
                ));
            };
            (live.iter().map(|l| l.0).collect(), ent, mfa)
        } else {
            return Err(refresh_invalid());
        };

        let s = fetch_subject(tx.conn(), kind, By::Id(r.subject_id), "", false).await?;
        let Some(s) = s.filter(SubjectRow::active) else {
            self.revoke_by_system(&mut tx, kind, r.subject_id, r.family_id, "subject_inactive", client)
                .await?;
            tx.commit().await?;
            return Err(refresh_invalid());
        };
        let (grants, ent) = match kind {
            SubjectKind::User => {
                let grants = Self::grants(tx.conn(), s.id, s.workspace_id).await?;
                let keep = prev_ent.filter(|e| grants.iter().any(|g| g.enterprise_id == *e));
                match Self::pick(&grants, keep) {
                    Ok(e) => (grants, Some(e)),
                    Err(p) => {
                        self.revoke_by_system(&mut tx, kind, s.id, r.family_id, "no_access", client)
                            .await?;
                        tx.commit().await?;
                        return Err(p);
                    }
                }
            }
            SubjectKind::PlatformAdmin => (Vec::new(), None),
        };
        record_span(s.id, ent);
        let now = Utc::now();
        let cap = r.family_started + chrono::Duration::seconds(secs(self.inner.cfg.session_max));
        let expires = (now + chrono::Duration::seconds(secs(REFRESH_IDLE))).min(cap);
        if expires <= now + chrono::Duration::seconds(60) {
            self.revoke_by_system(&mut tx, kind, s.id, r.family_id, "session_max", client)
                .await?;
            tx.commit().await?;
            return Err(Problem::unauthenticated(
                "AUTH.SESSION_EXPIRED",
                "Phiên đăng nhập đã tới thời hạn tối đa. Hãy đăng nhập lại.",
            ));
        }
        sqlx::query(
            "UPDATE auth_sessions SET revoked_at = now(), revoked_reason = 'rotated', last_used_at = now() \
              WHERE id = ANY($1) AND revoked_at IS NULL",
        )
        .bind(&replace)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        let refresh = insert_refresh(
            tx.conn(),
            r.family_id,
            kind,
            s.id,
            s.workspace_id,
            ent,
            mfa,
            expires,
            client,
        )
        .await?;
        let pending = pending_policies(tx.conn(), kind, s.id, &s.locale).await?;
        let prole = s.role.as_deref().map(str::parse).transpose()?;
        let access = self.sign_access(
            kind,
            s.id,
            r.family_id,
            s.workspace_id,
            ent,
            grants,
            prole,
            mfa,
            s.authz_epoch,
        )?;
        tx.commit().await?;
        Ok(SessionTokens {
            access_token: access,
            token_type: "Bearer",
            expires_in: self.inner.cfg.access_ttl.as_secs(),
            refresh_token: refresh,
            refresh_expires_at: expires,
            enterprise_id: ent,
            enterprise_changed: prev_ent.is_some() && prev_ent != ent,
            policy_consent_required: !pending.is_empty(),
            pending_policies: pending,
        })
    }

    /// Kết thúc phiên. Access token của phiên hết hiệu lực ngay ở request kế tiếp.
    pub async fn logout(&self, id: &Identity, client: &ClientInfo) -> Result<(), Problem> {
        let mut tx = self.tx("auth.logout").await?;
        revoke_family(tx.conn(), id.session_id, "logout").await?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(id.kind, id.subject_id), "auth.logout", Outcome::Success)
                .workspace(id.workspace_id)
                .enterprise(id.enterprise_id)
                .target("session", id.session_id)
                .request(client.request_id.as_deref()),
        )
        .await?;
        tx.commit().await
    }

    /// Chuyển pháp nhân làm việc trong phiên (người có quyền ở nhiều pháp nhân).
    pub async fn switch_enterprise(
        &self,
        id: &Identity,
        enterprise_id: Uuid,
        client: &ClientInfo,
    ) -> Result<AccessToken, Problem> {
        if id.kind != SubjectKind::User {
            return Err(Problem::forbidden(
                "AUTH.WRONG_PORTAL",
                "Chỉ người dùng doanh nghiệp đổi được pháp nhân.",
            ));
        }
        let mut tx = self.tx("auth.switch_enterprise").await?;
        let s = fetch_subject(tx.conn(), id.kind, By::Id(id.subject_id), "", false)
            .await?
            .ok_or_else(refresh_invalid)?;
        let grants = Self::grants(tx.conn(), s.id, s.workspace_id).await?;
        let ent = match Self::pick(&grants, Some(enterprise_id)) {
            Ok(e) => e,
            Err(p) => {
                audit::record(
                    tx.conn(),
                    &AuditEntry::new(actor(id.kind, id.subject_id), "auth.switch_enterprise", Outcome::Denied)
                        .workspace(id.workspace_id)
                        .enterprise(id.enterprise_id)
                        .request(client.request_id.as_deref())
                        .details(json!({ "wanted": enterprise_id, "reason": p.code })),
                )
                .await?;
                tx.commit().await?;
                return Err(p);
            }
        };
        // Khoá dòng còn sống của phiên trước khi sửa. Một lần làm mới chạy song
        // song thì chờ nó xong; dòng nó vừa chèn chỉ thấy ở câu lệnh sau, nên
        // đọc lại một lần trước khi kết luận phiên đã hết.
        let mut locked: Vec<Uuid> = Vec::new();
        for _ in 0..2 {
            locked = sqlx::query_scalar(
                "SELECT id FROM auth_sessions WHERE family_id = $1 AND subject_kind = $2 AND subject_id = $3                    AND revoked_at IS NULL AND expires_at > now() FOR UPDATE",
            )
            .bind(id.session_id)
            // Phiên phải là của chính chủ thể: `Identity` dựng được từ mọi crate,
            // nên không tin cặp (người, phiên) mà người gọi đưa.
            .bind(id.kind.as_str())
            .bind(id.subject_id)
            .fetch_all(tx.conn())
            .await
            .map_err(map_error)?;
            if !locked.is_empty() {
                break;
            }
        }
        if locked.is_empty() {
            return Err(Problem::unauthenticated(
                "AUTH.SESSION_REVOKED",
                "Phiên đăng nhập đã kết thúc. Hãy đăng nhập lại.",
            ));
        }
        sqlx::query("UPDATE auth_sessions SET enterprise_id = $2 WHERE id = ANY($1)")
            .bind(&locked)
            .bind(ent)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(
                actor(id.kind, id.subject_id),
                "auth.switch_enterprise",
                Outcome::Success,
            )
            .workspace(id.workspace_id)
            .enterprise(Some(ent))
            .target("session", id.session_id)
            .request(client.request_id.as_deref())
            .details(json!({ "from": id.enterprise_id })),
        )
        .await?;
        let access = self.sign_access(
            id.kind,
            id.subject_id,
            id.session_id,
            s.workspace_id,
            Some(ent),
            grants,
            None,
            id.mfa,
            s.authz_epoch,
        )?;
        tx.commit().await?;
        Ok(AccessToken {
            access_token: access,
            token_type: "Bearer",
            expires_in: self.inner.cfg.access_ttl.as_secs(),
            enterprise_id: Some(ent),
        })
    }

    pub async fn me(&self, id: &Identity) -> Result<Me, Problem> {
        let mut tx = self.tx("auth.me").await?;
        let s = fetch_subject(tx.conn(), id.kind, By::Id(id.subject_id), "", false)
            .await?
            .ok_or_else(refresh_invalid)?;
        let grants: Vec<(Uuid, String, String)> = sqlx::query_as(
            "SELECT g.enterprise_id, e.legal_name, g.role \
               FROM user_enterprise_grants g JOIN enterprises e ON e.id = g.enterprise_id \
              WHERE g.user_id = $1 AND e.workspace_id = $2 AND g.revoked_at IS NULL AND e.status = 'active' \
              ORDER BY g.granted_at, g.id",
        )
        .bind(id.subject_id)
        .bind(s.workspace_id)
        .fetch_all(tx.conn())
        .await
        .map_err(map_error)?;
        tx.rollback().await?;
        Ok(Me {
            kind: id.kind,
            id: s.id,
            email: s.email,
            display_name: s.display_name,
            workspace_id: s.workspace_id,
            enterprise_id: id.enterprise_id,
            grants: grants
                .into_iter()
                .map(|(e, n, r)| {
                    Ok(MeGrant {
                        enterprise_id: e,
                        legal_name: n,
                        role: r.parse()?,
                    })
                })
                .collect::<Result<_, Problem>>()?,
            platform_role: id.platform_role,
            mfa_enabled: s.mfa_secret_enc.is_some(),
            mfa_verified: id.mfa,
        })
    }

    // ------------------------------------------------------------ lời mời

    /// Nhận lời mời (đặt mật khẩu lần đầu, đăng nhập luôn) hoặc đặt lại mật
    /// khẩu (không đăng nhập: tài khoản bật MFA vẫn phải qua MFA).
    ///
    /// `accepted_policy_versions` không rỗng thì sự đồng ý được ghi cùng giao
    /// dịch với tài khoản (SRS-CONSENT mục 3, cách `register_form`). Rỗng thì
    /// cổng đồng ý chặn tài khoản cho tới khi đồng ý.
    pub async fn accept_invitation(
        &self,
        token: &str,
        password: String,
        accepted_policy_versions: &[Uuid],
        client: &ClientInfo,
    ) -> Result<AcceptOutcome, Problem> {
        let token_hash = sha256_hex(token.trim().as_bytes());
        const OPEN: &str = "used_at IS NULL AND revoked_at IS NULL AND expires_at > now()";
        let mut tx = self.tx("auth.invitation_read").await?;
        let found: Option<(Uuid, String, Uuid, String, String)> = sqlx::query_as(&format!(
            "SELECT id, subject_kind, subject_id, purpose, created_by_kind FROM invitations WHERE token_hash = $1 AND {OPEN}"
        ))
        .bind(&token_hash)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        tx.rollback().await?;
        let (inv_id, kind, subject_id, purpose, created_by_kind) = found.ok_or_else(invitation::invalid)?;
        let kind = parse_kind(&kind)?;
        let seen = self
            .peek(kind, By::Id(subject_id), "")
            .await?
            .ok_or_else(invitation::invalid)?;
        kaori_core::validate::password(&password, Some(&seen.email))?;
        // Băm ngoài giao dịch, rồi khoá và kiểm lại lời mời.
        let new_hash = crate::password::hash(password).await?;

        // D21: lời mời người quản lý đầu tiên do nhân viên Kaori phát chỉ còn
        // giá trị ở pháp nhân chưa có người quản lý đang hoạt động. Khoá các pháp
        // nhân đó (id tăng dần) TRƯỚC dòng tài khoản, theo thứ tự khoá chung; tập
        // pháp nhân đổi trong lúc chờ khoá thì làm lại (PLAN-B63 mục 3).
        let staff_first_manager =
            kind == SubjectKind::User && purpose == "invite" && created_by_kind == "platform_admin";
        let mut attempt = 0;
        let (mut tx, superseded) = loop {
            let mut tx = self.tx("auth.invitation_accept").await?;
            if !staff_first_manager {
                break (tx, Vec::new());
            }
            let before = staff_manager_enterprises(tx.conn(), subject_id).await?;
            let mut superseded = Vec::new();
            for e in &before {
                if let Some(m) = crate::managers::lock_managers(tx.conn(), *e).await? {
                    if m.any_active() {
                        superseded.push(*e);
                    }
                }
            }
            sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE")
                .bind(subject_id)
                .execute(tx.conn())
                .await
                .map_err(map_error)?;
            if staff_manager_enterprises(tx.conn(), subject_id).await? == before {
                break (tx, superseded);
            }
            tx.rollback().await?;
            attempt += 1;
            if attempt >= 3 {
                return Err(Problem::unavailable(
                    "DB.RETRY",
                    "Thao tác bị xung đột với thao tác khác. Vui lòng thử lại.",
                )
                .with_retry_after(1));
            }
        };
        // Thứ tự khoá như mọi chỗ khác: dòng tài khoản trước, dòng lời mời sau.
        let s = fetch_subject(tx.conn(), kind, By::Id(subject_id), "", true)
            .await?
            .ok_or_else(invitation::invalid)?;
        let still_open: Option<Uuid> = sqlx::query_scalar(&format!(
            "SELECT id FROM invitations WHERE id = $1 AND {OPEN} FOR UPDATE"
        ))
        .bind(inv_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        if still_open.is_none() {
            return Err(invitation::invalid());
        }
        let reset = purpose == "reset";
        let expected = if reset { "active" } else { "invited" };
        if s.status != expected {
            return Err(invitation::invalid());
        }
        // Kiểm mọi điều kiện đăng nhập TRƯỚC khi ghi: không có trạng thái "đã
        // kích hoạt, đã tiêu lời mời mà không vào được". Lời mời còn nguyên để
        // dùng lại khi doanh nghiệp cấp lại quyền.
        if !s.workspace_active {
            return Err(Problem::forbidden(
                "AUTH.WORKSPACE_INACTIVE",
                "Doanh nghiệp này đang tạm ngừng. Liên hệ người quản lý của doanh nghiệp.",
            ));
        }
        if !superseded.is_empty() {
            for e in &superseded {
                crate::managers::revoke_grant_and_orphan_invitation(tx.conn(), s.id, *e).await?;
            }
            let left: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM user_enterprise_grants WHERE user_id = $1 AND revoked_at IS NULL)",
            )
            .bind(s.id)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
            if !left {
                // Ghi lần thu hồi rồi mới trả lỗi: trả lỗi trong giao dịch sẽ huỷ nó.
                audit::record(
                    tx.conn(),
                    &AuditEntry::new(actor(kind, s.id), "auth.invitation_accept", Outcome::Denied)
                        .workspace(s.workspace_id)
                        .target("invitation", inv_id)
                        .request(client.request_id.as_deref())
                        .details(json!({ "reason": "superseded" })),
                )
                .await?;
                tx.commit().await?;
                return Err(Problem::conflict(
                    "AUTH.INVITATION_SUPERSEDED",
                    "Doanh nghiệp đã có người quản lý nên lời mời này không còn hiệu lực. Liên hệ người quản lý của doanh nghiệp.",
                ));
            }
        }
        if kind == SubjectKind::User && !reset {
            let grants = Self::grants(tx.conn(), s.id, s.workspace_id).await?;
            Self::pick(&grants, None)?;
        }
        sqlx::query(&format!(
            "UPDATE {} SET password_hash = $2, status = 'active', failed_logins = 0, locked_until = NULL WHERE id = $1",
            kind.table()
        ))
        .bind(s.id)
        .bind(&new_hash)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        if reset {
            // Mật khẩu cũ có thể đã lộ: mọi phiên đang mở kết thúc.
            sqlx::query(
                "UPDATE auth_sessions SET revoked_at = now(), revoked_reason = 'password_reset' WHERE subject_kind = $1 AND subject_id = $2 AND revoked_at IS NULL",
            )
            .bind(kind.as_str())
            .bind(s.id)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
        }
        sqlx::query("UPDATE invitations SET used_at = now() WHERE id = $1")
            .bind(inv_id)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(kind, s.id), "auth.invitation_accept", Outcome::Success)
                .workspace(s.workspace_id)
                .target("invitation", inv_id)
                .request(client.request_id.as_deref())
                .details(json!({ "purpose": purpose })),
        )
        .await?;
        if reset {
            tx.commit().await?;
            return Ok(AcceptOutcome::PasswordReset);
        }
        if !accepted_policy_versions.is_empty() {
            record_consent(
                tx.conn(),
                ConsentSubject {
                    kind,
                    subject_id: s.id,
                    workspace_id: s.workspace_id,
                    enterprise_id: None,
                },
                accepted_policy_versions,
                Some("register_form"),
                client,
            )
            .await?;
        }
        let s = fetch_subject(tx.conn(), kind, By::Id(subject_id), "", true)
            .await?
            .ok_or_else(invitation::invalid)?;
        let tokens = self.complete_login(tx, kind, s, None, false, client).await?;
        Ok(AcceptOutcome::Session(Box::new(tokens)))
    }

    // ------------------------------------------------------------ MFA

    /// Bắt đầu bật MFA. Bắt nhập lại mật khẩu: một access token bị lộ không đủ
    /// để gắn ứng dụng xác thực của người khác vào tài khoản. Bí mật mới ở
    /// trạng thái chờ cho tới khi người dùng nhập đúng mã đầu tiên (`mfa_confirm`).
    pub async fn mfa_begin(
        &self,
        id: &Identity,
        password: String,
        client: &ClientInfo,
    ) -> Result<MfaEnrollment, Problem> {
        let seen = self
            .peek(id.kind, By::Id(id.subject_id), "")
            .await?
            .ok_or_else(refresh_invalid)?;
        let usable = seen.active() && seen.lock_left_s.is_none();
        let hash = if usable { seen.password_hash.clone() } else { None };
        let ok = crate::password::verify(password, hash).await?;
        let mut tx = self.tx("auth.mfa_begin").await?;
        let s = fetch_subject(tx.conn(), id.kind, By::Id(id.subject_id), "", true)
            .await?
            .ok_or_else(refresh_invalid)?;
        if !ok || s.lock_left_s.is_some() {
            let reason = if s.lock_left_s.is_some() {
                "locked"
            } else {
                "bad_credentials"
            };
            self.record_failure(&mut tx, id.kind, &s, "auth.mfa_begin", reason, client)
                .await?;
            tx.commit().await?;
            return Err(Problem::forbidden(
                "AUTH.PASSWORD_INCORRECT",
                "Mật khẩu hiện tại không đúng.",
            ));
        }
        if s.mfa_secret_enc.is_some() {
            return Err(Problem::conflict("AUTH.MFA_ALREADY_ENABLED", "Tài khoản đã bật MFA."));
        }
        let secret = totp::generate_secret()?;
        let sealed = self.inner.mfa_box.seal(&secret, s.id.as_bytes())?;
        sqlx::query(&format!(
            "UPDATE {} SET mfa_pending_enc = $2 WHERE id = $1",
            id.kind.table()
        ))
        .bind(s.id)
        .bind(sealed)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(id.kind, id.subject_id), "auth.mfa_begin", Outcome::Success)
                .workspace(id.workspace_id)
                .enterprise(id.enterprise_id)
                .request(client.request_id.as_deref()),
        )
        .await?;
        tx.commit().await?;
        Ok(MfaEnrollment {
            secret: base32_encode(&secret),
            otpauth_uri: totp::otpauth_uri(&secret, MFA_ISSUER, &s.email),
        })
    }

    /// Xác nhận bật MFA bằng mã đầu tiên. Phiên hiện tại được tính là đã qua MFA
    /// từ lần làm mới token kế tiếp.
    pub async fn mfa_confirm(&self, id: &Identity, code: &str, client: &ClientInfo) -> Result<(), Problem> {
        let mut tx = self.tx("auth.mfa_confirm").await?;
        let s = fetch_subject(tx.conn(), id.kind, By::Id(id.subject_id), "", true)
            .await?
            .ok_or_else(refresh_invalid)?;
        let Some(pending) = s.mfa_pending_enc.as_deref() else {
            return Err(Problem::conflict(
                "AUTH.MFA_NOT_STARTED",
                "Chưa bắt đầu bật MFA. Gọi bước bắt đầu trước.",
            ));
        };
        let secret = self.inner.mfa_box.open(pending, s.id.as_bytes())?;
        let now = u64::try_from(Utc::now().timestamp()).unwrap_or_default();
        let step = totp::verify(&secret, code, now, s.mfa_last_step).ok_or_else(|| {
            Problem::validation(
                "AUTH.MFA_INVALID",
                "Mã xác thực không đúng. Kiểm tra giờ trên điện thoại rồi thử lại.",
            )
        })?;
        sqlx::query(&format!(
            "UPDATE {} SET mfa_secret_enc = mfa_pending_enc, mfa_pending_enc = NULL, mfa_last_step = $2 WHERE id = $1",
            id.kind.table()
        ))
        .bind(s.id)
        .bind(i64::try_from(step).unwrap_or(i64::MAX))
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        sqlx::query("UPDATE auth_sessions SET mfa_verified = true WHERE family_id = $1 AND revoked_at IS NULL")
            .bind(id.session_id)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(id.kind, id.subject_id), "auth.mfa_enable", Outcome::Success)
                .workspace(id.workspace_id)
                .enterprise(id.enterprise_id)
                .request(client.request_id.as_deref()),
        )
        .await?;
        tx.commit().await
    }

    // ------------------------------------------------------------ chính sách

    /// Phiên bản hiện hành của các văn bản bắt buộc cho một đối tượng.
    pub async fn current_policies(&self, kind: SubjectKind, language: &str) -> Result<Vec<PolicyVersion>, Problem> {
        let mut tx = self.tx("auth.policies").await?;
        let rows = sqlx::query_as::<_, PolicyRow>(&format!(
            "{POLICY_SELECT} FROM policy_documents d JOIN policy_versions v ON v.document_id = d.id \
              WHERE d.required AND d.audience IN ('all', $1) AND v.effective_at <= now() {POLICY_ORDER}"
        ))
        .bind(audience(kind))
        .bind(language)
        .fetch_all(tx.conn())
        .await
        .map_err(map_error)?;
        tx.rollback().await?;
        Ok(rows.into_iter().map(PolicyRow::into_version).collect())
    }

    /// Toàn văn một phiên bản.
    pub async fn policy_text(&self, version_id: Uuid) -> Result<PolicyText, Problem> {
        let mut tx = self.tx("auth.policies").await?;
        let row = sqlx::query_as::<_, PolicyTextRow>(&format!(
            "{POLICY_SELECT}, v.body_md FROM policy_documents d JOIN policy_versions v ON v.document_id = d.id \
              WHERE v.id = $1 AND v.effective_at <= now()"
        ))
        .bind(version_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        tx.rollback().await?;
        let row = row.ok_or_else(|| Problem::not_found("POLICY.NOT_FOUND", "Không có phiên bản chính sách này."))?;
        Ok(PolicyText {
            version: row.head.into_version(),
            body_md: row.body_md,
        })
    }

    /// Văn bản chủ thể còn phải đồng ý.
    pub async fn pending_policies(&self, id: &Identity) -> Result<Vec<PolicyVersion>, Problem> {
        let mut tx = self.tx("auth.policies").await?;
        let s = fetch_subject(tx.conn(), id.kind, By::Id(id.subject_id), "", false)
            .await?
            .ok_or_else(refresh_invalid)?;
        let out = pending_policies(tx.conn(), id.kind, id.subject_id, &s.locale).await?;
        tx.rollback().await?;
        Ok(out)
    }

    /// Ghi sự đồng ý (SRS-CONSENT CS-04, CS-05). Mỗi mã phiên bản phải là bản
    /// hiện hành của văn bản đó; sau khi ghi, không còn văn bản bắt buộc nào
    /// thiếu. Không đạt thì không ghi gì. Ngôn ngữ ghi vào bằng chứng là ngôn
    /// ngữ của chính phiên bản người dùng đã mở (mỗi phiên bản một ngôn ngữ).
    pub async fn consent(&self, id: &Identity, version_ids: &[Uuid], client: &ClientInfo) -> Result<(), Problem> {
        if version_ids.is_empty() {
            return Err(Problem::validation(
                "POLICY.CONSENT_MISSING",
                "Cần đồng ý từng văn bản bắt buộc.",
            ));
        }
        let mut tx = self.tx("auth.consent").await?;
        record_consent(
            tx.conn(),
            ConsentSubject {
                kind: id.kind,
                subject_id: id.subject_id,
                workspace_id: id.workspace_id,
                enterprise_id: id.enterprise_id,
            },
            version_ids,
            None,
            client,
        )
        .await?;
        tx.commit().await
    }
}

/// Chủ thể của một lần đồng ý.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ConsentSubject {
    pub kind: SubjectKind,
    pub subject_id: Uuid,
    pub workspace_id: Option<Uuid>,
    pub enterprise_id: Option<Uuid>,
}

/// Ghi sự đồng ý trên giao dịch đang mở. `method` bỏ trống thì tự chọn
/// `first_login` hoặc `reconsent`; nhận lời mời truyền `register_form`.
pub(crate) async fn record_consent(
    conn: &mut PgConnection,
    who: ConsentSubject,
    version_ids: &[Uuid],
    method: Option<&'static str>,
    client: &ClientInfo,
) -> Result<(), Problem> {
    let mut ids = version_ids.to_vec();
    ids.sort();
    ids.dedup();
    let mut recorded = Vec::with_capacity(ids.len());
    for vid in &ids {
        let row: Option<(Uuid, String, String, String, bool)> = sqlx::query_as(
            "SELECT v.document_id, d.code, d.audience, v.language, \
                    v.effective_at <= now() AND v.effective_at = ( \
                        SELECT max(v2.effective_at) FROM policy_versions v2 \
                         WHERE v2.document_id = v.document_id AND v2.effective_at <= now()) AS is_current \
               FROM policy_versions v JOIN policy_documents d ON d.id = v.document_id WHERE v.id = $1",
        )
        .bind(vid)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_error)?;
        let Some((doc, code, aud, lang, true)) = row else {
            return Err(Problem::conflict(
                "POLICY.VERSION_OUTDATED",
                "Văn bản đã có phiên bản mới hơn. Hãy tải lại và đọc bản hiện hành.",
            ));
        };
        if aud != "all" && aud != audience(who.kind) {
            return Err(Problem::validation(
                "POLICY.NOT_APPLICABLE",
                "Văn bản này không áp dụng cho loại tài khoản của bạn.",
            ));
        }
        let prior: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM user_policy_consents c JOIN policy_versions v ON v.id = c.policy_version_id \
                             WHERE c.subject_kind = $1 AND c.subject_id = $2 AND v.document_id = $3)",
        )
        .bind(who.kind.as_str())
        .bind(who.subject_id)
        .bind(doc)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_error)?;
        sqlx::query(
            "INSERT INTO user_policy_consents \
                 (id, subject_kind, subject_id, workspace_id, policy_version_id, action, method, language, ip, user_agent) \
             VALUES ($1, $2, $3, $4, $5, 'grant', $6, $7, $8::inet, $9)",
        )
        .bind(Uuid::now_v7())
        .bind(who.kind.as_str())
        .bind(who.subject_id)
        .bind(who.workspace_id)
        .bind(vid)
        .bind(method.unwrap_or(if prior { "reconsent" } else { "first_login" }))
        .bind(&lang)
        .bind(ip_text(client))
        .bind(client.user_agent.as_deref())
        .execute(&mut *conn)
        .await
        .map_err(map_error)?;
        recorded.push(json!({ "document": code, "version_id": vid }));
    }
    let missing: i64 = sqlx::query_scalar("SELECT count(*) FROM kaori_policy_pending($1, $2)")
        .bind(who.kind.as_str())
        .bind(who.subject_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_error)?;
    if missing > 0 {
        return Err(Problem::validation(
            "POLICY.CONSENT_MISSING",
            "Cần đồng ý tất cả văn bản bắt buộc cùng lúc.",
        ));
    }
    audit::record(
        &mut *conn,
        &AuditEntry::new(actor(who.kind, who.subject_id), "policy.consent", Outcome::Success)
            .workspace(who.workspace_id)
            .enterprise(who.enterprise_id)
            .request(client.request_id.as_deref())
            .details(json!({ "versions": recorded })),
    )
    .await?;
    Ok(())
}

const POLICY_SELECT: &str = "SELECT DISTINCT ON (d.id) v.id, d.code, d.title, v.version, v.language, v.effective_at, \
                                    v.change_summary, v.requires_reconsent, v.content_sha256";
/// Bản mới nhất đã có hiệu lực; trong cùng bản, ưu tiên ngôn ngữ của người dùng.
const POLICY_ORDER: &str = "ORDER BY d.id, v.effective_at DESC, \
                            (v.language = $2 OR v.language = split_part($2, '-', 1)) DESC, v.published_at DESC";

#[derive(sqlx::FromRow)]
struct PolicyRow {
    id: Uuid,
    code: String,
    title: String,
    version: String,
    language: String,
    effective_at: DateTime<Utc>,
    change_summary: String,
    requires_reconsent: bool,
    content_sha256: String,
}

#[derive(sqlx::FromRow)]
struct PolicyTextRow {
    #[sqlx(flatten)]
    head: PolicyRow,
    body_md: String,
}

impl PolicyRow {
    fn into_version(self) -> PolicyVersion {
        PolicyVersion {
            id: self.id,
            document_code: self.code,
            title: self.title,
            version: self.version,
            language: self.language,
            effective_at: self.effective_at,
            change_summary: self.change_summary,
            requires_reconsent: self.requires_reconsent,
            content_sha256: self.content_sha256,
        }
    }
}

async fn pending_policies(
    conn: &mut PgConnection,
    kind: SubjectKind,
    subject_id: Uuid,
    language: &str,
) -> Result<Vec<PolicyVersion>, Problem> {
    let rows = sqlx::query_as::<_, PolicyRow>(&format!(
        "{POLICY_SELECT} FROM kaori_policy_pending($1, $3) AS p(document_id) \
           JOIN policy_documents d ON d.id = p.document_id \
           JOIN policy_versions v ON v.document_id = d.id \
          WHERE v.effective_at <= now() {POLICY_ORDER}"
    ))
    .bind(kind.as_str())
    .bind(language)
    .bind(subject_id)
    .fetch_all(conn)
    .await
    .map_err(map_error)?;
    Ok(rows.into_iter().map(PolicyRow::into_version).collect())
}

/// Pháp nhân có grant MANAGER do nhân viên Kaori cấp cho tài khoản, id tăng dần.
async fn staff_manager_enterprises(conn: &mut PgConnection, user: Uuid) -> Result<Vec<Uuid>, Problem> {
    sqlx::query_scalar(
        "SELECT DISTINCT g.enterprise_id FROM user_enterprise_grants g \
          WHERE g.user_id = $1 AND g.role = 'MANAGER' AND g.revoked_at IS NULL \
            AND EXISTS (SELECT 1 FROM platform_admins a WHERE a.id = g.granted_by) \
          ORDER BY g.enterprise_id",
    )
    .bind(user)
    .fetch_all(conn)
    .await
    .map_err(map_error)
}

async fn revoke_family(conn: &mut PgConnection, family: Uuid, reason: &str) -> Result<(), Problem> {
    sqlx::query(
        "UPDATE auth_sessions SET revoked_at = now(), revoked_reason = $2 WHERE family_id = $1 AND revoked_at IS NULL",
    )
    .bind(family)
    .bind(reason)
    .execute(conn)
    .await
    .map_err(map_error)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn insert_refresh(
    conn: &mut PgConnection,
    family: Uuid,
    kind: SubjectKind,
    subject_id: Uuid,
    workspace_id: Option<Uuid>,
    enterprise_id: Option<Uuid>,
    mfa: bool,
    expires_at: DateTime<Utc>,
    client: &ClientInfo,
) -> Result<String, Problem> {
    let token = new_refresh_token()?;
    sqlx::query(
        "INSERT INTO auth_sessions (id, subject_kind, subject_id, workspace_id, refresh_token_hash, family_id, \
                                    expires_at, ip, user_agent, enterprise_id, mfa_verified) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8::inet, $9, $10, $11)",
    )
    .bind(Uuid::now_v7())
    .bind(kind.as_str())
    .bind(subject_id)
    .bind(workspace_id)
    .bind(sha256_hex(token.as_bytes()))
    .bind(family)
    .bind(expires_at)
    .bind(ip_text(client))
    .bind(client.user_agent.as_deref())
    .bind(enterprise_id)
    .bind(mfa)
    .execute(conn)
    .await
    .map_err(map_error)?;
    Ok(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_working_enterprise_must_be_granted() {
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let g = |e| GrantClaim {
            enterprise_id: e,
            role: Role::Viewer,
            branch_id: None,
            department_id: None,
        };
        assert_eq!(AuthService::pick(&[g(a), g(b)], None).ok(), Some(a));
        assert_eq!(AuthService::pick(&[g(a), g(b)], Some(b)).ok(), Some(b));
        let code = |r: Result<Uuid, Problem>| r.err().map(|p| p.code.clone());
        assert_eq!(
            code(AuthService::pick(&[g(a)], Some(Uuid::now_v7()))).as_deref(),
            Some("AUTH.ENTERPRISE_NOT_GRANTED")
        );
        assert_eq!(
            code(AuthService::pick(&[], None)).as_deref(),
            Some("AUTH.NO_ENTERPRISE_ACCESS")
        );
    }

    #[test]
    fn unknown_subject_kinds_are_an_error_not_a_privileged_default() {
        assert!(parse_kind("user").is_ok());
        assert!(parse_kind("platform_admin").is_ok());
        assert!(parse_kind("root").is_err());
    }

    #[test]
    fn token_bearing_values_never_print() {
        let t = SessionTokens {
            access_token: "eyJ.secret.access".into(),
            token_type: "Bearer",
            expires_in: 1,
            refresh_token: "refresh-secret".into(),
            refresh_expires_at: Utc::now(),
            enterprise_id: None,
            enterprise_changed: false,
            policy_consent_required: false,
            pending_policies: vec![],
        };
        let out = format!(
            "{:?} {:?} {:?}",
            t,
            LoginOutcome::MfaRequired {
                challenge: "chal-secret".into(),
                expires_in: 1
            },
            MfaEnrollment {
                secret: "TOTPSECRET".into(),
                otpauth_uri: "otpauth://x".into()
            }
        );
        for s in [
            "secret.access",
            "refresh-secret",
            "chal-secret",
            "TOTPSECRET",
            "otpauth",
        ] {
            assert!(!out.contains(s), "{s} lọt ra: {out}");
        }
    }
}
