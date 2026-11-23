//! Nghiệp vụ xác thực: đăng nhập, MFA, làm mới token, đăng xuất, đổi pháp
//! nhân, đồng ý chính sách.
//!
//! Mọi thao tác chạy trong một giao dịch quản trị (`AdminTx`): lúc đăng nhập
//! chưa biết tenant, và bảng phiên chỉ quản trị đọc được. Mỗi kết cục đáng kể
//! ghi một dòng nhật ký kiểm toán trong cùng giao dịch (K-6).

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use kaori_core::ids::new_id;
use kaori_core::{ConfigError, Problem};
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_db::{map_error, AdminGrant, AdminTx, Db};
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::crypto::{base32_encode, new_refresh_token, sha256_hex, SecretBox};
use crate::extract::{AuthVerifier, Identity};
use crate::permission::{PlatformRole, Role};
use crate::token::{ChallengeClaims, Claims, GrantClaim, JwtKeys, SubjectKind, AUD_ACCESS, AUD_MFA, ISSUER};
use crate::totp;

/// Sai mật khẩu hoặc mã MFA liên tiếp bao nhiêu lần thì khoá tạm.
const LOCK_AFTER: i32 = 5;
const LOCK_MINUTES: i32 = 15;
/// Refresh token không dùng quá chừng này thì hết hạn (phiên bỏ quên).
const REFRESH_IDLE: Duration = Duration::from_secs(3 * 24 * 3600);
/// Thời gian để nhập mã MFA sau khi mật khẩu đúng.
const CHALLENGE_TTL: Duration = Duration::from_secs(5 * 60);
const MFA_ISSUER: &str = "Kaori";

/// Hai núm chỉnh mà khách doanh nghiệp thật sự hỏi: token truy cập sống bao
/// lâu, và một phiên đăng nhập dài tối đa bao lâu dù vẫn đang dùng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthConfig {
    pub access_ttl: Duration,
    pub session_max: Duration,
}

impl Default for AuthConfig {
    fn default() -> Self {
        AuthConfig {
            access_ttl: Duration::from_secs(15 * 60),
            session_max: Duration::from_secs(30 * 24 * 3600),
        }
    }
}

impl AuthConfig {
    /// `KAORI_AUTH_ACCESS_TTL_S` (60–3600, mặc định 900) và
    /// `KAORI_AUTH_SESSION_MAX_H` (1–2160, mặc định 720).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let num = |var: &str, default: u64, min: u64, max: u64| -> Result<u64, ConfigError> {
            match get(var).filter(|v| !v.trim().is_empty()) {
                None => Ok(default),
                Some(v) => v
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (min..=max).contains(n))
                    .ok_or_else(|| ConfigError(format!("{var}={v:?} không hợp lệ; cần số nguyên từ {min} tới {max}"))),
            }
        };
        Ok(AuthConfig {
            access_ttl: Duration::from_secs(num("KAORI_AUTH_ACCESS_TTL_S", 900, 60, 3600)?),
            session_max: Duration::from_secs(num("KAORI_AUTH_SESSION_MAX_H", 720, 1, 2160)? * 3600),
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }
}

/// Thông tin về máy khách, ghi vào phiên, sự đồng ý và nhật ký.
#[derive(Debug, Clone, Default)]
pub struct ClientInfo {
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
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

#[derive(Debug, Clone, Serialize)]
pub struct PolicyText {
    #[serde(flatten)]
    pub version: PolicyVersion,
    pub body_md: String,
}

/// Kết quả đăng nhập thành công hoặc làm mới token.
#[derive(Debug, Clone, Serialize)]
pub struct SessionTokens {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub refresh_token: String,
    pub refresh_expires_at: DateTime<Utc>,
    pub enterprise_id: Option<Uuid>,
    /// SRS-CONSENT mục 6: còn văn bản phải đồng ý thì token chỉ gọi được route chính sách.
    pub policy_consent_required: bool,
    pub pending_policies: Vec<PolicyVersion>,
}

#[derive(Debug, Clone)]
pub enum LoginOutcome {
    Session(Box<SessionTokens>),
    /// Mật khẩu đúng, cần mã MFA: gửi `challenge` cùng mã tới `/auth/mfa/verify`.
    MfaRequired {
        challenge: String,
        expires_in: u64,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct AccessToken {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub enterprise_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MfaEnrollment {
    /// Bí mật base32, cho người nhập tay vào ứng dụng xác thực.
    pub secret: String,
    /// Nội dung mã QR.
    pub otpauth_uri: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MeGrant {
    pub enterprise_id: Uuid,
    pub legal_name: String,
    pub role: Role,
}

#[derive(Debug, Clone, Serialize)]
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
    locale: String,
    mfa_secret_enc: Option<String>,
    mfa_pending_enc: Option<String>,
    mfa_last_step: Option<i64>,
    role: Option<String>,
    lock_left_s: Option<i64>,
}

#[derive(sqlx::FromRow)]
struct RefreshRow {
    family_id: Uuid,
    id: Uuid,
    subject_kind: String,
    subject_id: Uuid,
    enterprise_id: Option<Uuid>,
    mfa_verified: bool,
    live: bool,
    revoked: bool,
    revoked_reason: Option<String>,
    family_started: DateTime<Utc>,
}

fn invalid_credentials() -> Problem {
    Problem::unauthenticated("AUTH.INVALID_CREDENTIALS", "Email hoặc mật khẩu không đúng.")
}

fn refresh_invalid() -> Problem {
    Problem::unauthenticated(
        "AUTH.REFRESH_INVALID",
        "Phiên đăng nhập không còn hiệu lực. Hãy đăng nhập lại.",
    )
}

fn locked(seconds: i64) -> Problem {
    let secs = u32::try_from(seconds.max(1)).unwrap_or(u32::MAX);
    Problem::rate_limited(
        "AUTH.TOO_MANY_ATTEMPTS",
        "Tài khoản tạm khoá vì nhập sai nhiều lần. Vui lòng thử lại sau ít phút.",
        secs,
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

fn ip_text(c: &ClientInfo) -> Option<String> {
    c.ip.map(|ip| ip.to_string())
}

fn secs(d: Duration) -> i64 {
    i64::try_from(d.as_secs()).unwrap_or(i64::MAX)
}

fn subject_sql(kind: SubjectKind, by: &str) -> String {
    let (ws, role) = match kind {
        SubjectKind::User => ("workspace_id", "NULL::text"),
        SubjectKind::PlatformAdmin => ("NULL::uuid", "role"),
    };
    let locale = match kind {
        SubjectKind::User => "locale",
        SubjectKind::PlatformAdmin => "'vi-VN'::text",
    };
    format!(
        "SELECT id, {ws} AS workspace_id, email, display_name, password_hash, status, {locale} AS locale, \
                mfa_secret_enc, mfa_pending_enc, mfa_last_step, {role} AS role, \
                CASE WHEN locked_until > now() THEN ceil(extract(epoch FROM locked_until - now()))::bigint END AS lock_left_s \
           FROM {table} WHERE {by} = $1 FOR UPDATE",
        table = kind.table()
    )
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
}

impl AuthService {
    pub fn new(db: Db, grant: AdminGrant, keys: JwtKeys, mfa_box: SecretBox, cfg: AuthConfig) -> Self {
        AuthService {
            inner: Arc::new(Inner {
                db,
                grant,
                keys: Arc::new(keys),
                mfa_box,
                cfg,
            }),
        }
    }

    /// Bộ kiểm token cho state của các router khác (module).
    pub fn verifier(&self) -> AuthVerifier {
        AuthVerifier::new(self.inner.keys.clone(), self.inner.db.clone())
    }

    async fn tx(&self, reason: &'static str) -> Result<AdminTx, Problem> {
        self.inner.db.admin(&self.inner.grant, reason).await
    }

    // ------------------------------------------------------------ đăng nhập

    /// Đăng nhập bằng email và mật khẩu. `enterprise_id` là pháp nhân muốn làm
    /// việc (người có quyền ở nhiều pháp nhân); bỏ trống thì lấy pháp nhân được
    /// cấp quyền sớm nhất.
    pub async fn login(
        &self,
        kind: SubjectKind,
        email: &str,
        password: String,
        enterprise_id: Option<Uuid>,
        client: &ClientInfo,
    ) -> Result<LoginOutcome, Problem> {
        let email = email.trim().to_lowercase();
        let mut tx = self.tx("auth.login").await?;
        let row: Option<SubjectRow> = sqlx::query_as(&subject_sql(kind, "email"))
            .bind(&email)
            .fetch_optional(tx.conn())
            .await
            .map_err(map_error)?;
        let Some(s) = row else {
            tx.rollback().await?;
            crate::password::verify(password, None).await?;
            return Err(invalid_credentials());
        };
        if let Some(left) = s.lock_left_s {
            return Err(locked(left));
        }
        let usable = s.status == "active" && s.password_hash.is_some();
        let hash = if usable { s.password_hash.clone() } else { None };
        if !crate::password::verify(password, hash).await? {
            self.record_failure(&mut tx, kind, &s, "auth.login", client).await?;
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
        let s: SubjectRow = sqlx::query_as(&subject_sql(c.kind, "id"))
            .bind(c.sub)
            .fetch_optional(tx.conn())
            .await
            .map_err(map_error)?
            .ok_or_else(invalid_credentials)?;
        if let Some(left) = s.lock_left_s {
            return Err(locked(left));
        }
        let Some(sealed) = s.mfa_secret_enc.as_deref().filter(|_| s.status == "active") else {
            return Err(invalid_credentials());
        };
        let secret = self.inner.mfa_box.open(sealed, s.id.as_bytes())?;
        let now = u64::try_from(Utc::now().timestamp()).unwrap_or_default();
        let Some(step) = totp::verify(&secret, code, now, s.mfa_last_step) else {
            self.record_failure(&mut tx, c.kind, &s, "auth.mfa_verify", client)
                .await?;
            tx.commit().await?;
            return Err(Problem::unauthenticated(
                "AUTH.MFA_INVALID",
                "Mã xác thực không đúng hoặc đã được dùng.",
            ));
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

    async fn record_failure(
        &self,
        tx: &mut AdminTx,
        kind: SubjectKind,
        s: &SubjectRow,
        action: &'static str,
        client: &ClientInfo,
    ) -> Result<(), Problem> {
        let now_locked: bool = sqlx::query_scalar(&format!(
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
        .map_err(map_error)?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(kind, s.id), action, Outcome::Denied)
                .workspace(s.workspace_id)
                .request(client.request_id.as_deref())
                .details(json!({ "reason": "bad_credentials", "locked": now_locked })),
        )
        .await
    }

    async fn grants(conn: &mut PgConnection, user_id: Uuid) -> Result<Vec<GrantClaim>, Problem> {
        let rows: Vec<(Uuid, String, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
            "SELECT g.enterprise_id, g.role, g.branch_id, g.department_id \
               FROM user_enterprise_grants g JOIN enterprises e ON e.id = g.enterprise_id \
              WHERE g.user_id = $1 AND g.revoked_at IS NULL AND e.status = 'active' \
              ORDER BY g.granted_at, g.id",
        )
        .bind(user_id)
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
                let grants = Self::grants(tx.conn(), s.id).await?;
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
        tx.commit().await?;
        let prole = s.role.as_deref().map(str::parse).transpose()?;
        let access = self.sign_access(kind, s.id, family, s.workspace_id, ent, grants, prole, mfa)?;
        Ok(SessionTokens {
            access_token: access,
            token_type: "Bearer",
            expires_in: self.inner.cfg.access_ttl.as_secs(),
            refresh_token: refresh,
            refresh_expires_at: expires,
            enterprise_id: ent,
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
            ws,
            ent,
            grants,
            prole,
        })
    }

    // ------------------------------------------------------------ phiên

    /// Đổi refresh token lấy cặp token mới. Refresh token cũ hết hiệu lực ngay.
    ///
    /// Một refresh token đã đổi mà bị gửi lại nghĩa là nó đã lọt ra ngoài: cả
    /// phiên bị thu hồi, cả người dùng thật lẫn kẻ đánh cắp đều phải đăng nhập lại.
    pub async fn refresh(&self, refresh_token: &str, client: &ClientInfo) -> Result<SessionTokens, Problem> {
        let mut tx = self.tx("auth.refresh").await?;
        let row: Option<RefreshRow> = sqlx::query_as(
            "SELECT s.family_id, s.id, s.subject_kind, s.subject_id, s.enterprise_id, s.mfa_verified, \
                    s.expires_at > now() AS live, s.revoked_at IS NOT NULL AS revoked, s.revoked_reason, \
                    (SELECT min(f.created_at) FROM auth_sessions f WHERE f.family_id = s.family_id) AS family_started \
               FROM auth_sessions s WHERE s.refresh_token_hash = $1 FOR UPDATE OF s",
        )
        .bind(sha256_hex(refresh_token.trim().as_bytes()))
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        let Some(r) = row else {
            return Err(refresh_invalid());
        };
        let kind = match r.subject_kind.as_str() {
            "user" => SubjectKind::User,
            _ => SubjectKind::PlatformAdmin,
        };
        if r.revoked {
            if r.revoked_reason.as_deref() == Some("rotated") {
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
                tracing::warn!(session = %r.family_id, "auth.refresh.reuse_detected");
                return Err(Problem::unauthenticated(
                    "AUTH.REFRESH_REUSED",
                    "Phiên đã bị thu hồi vì một token cũ bị dùng lại. Hãy đăng nhập lại.",
                ));
            }
            return Err(refresh_invalid());
        }
        if !r.live {
            return Err(refresh_invalid());
        }
        let s: Option<SubjectRow> = sqlx::query_as(&subject_sql(kind, "id"))
            .bind(r.subject_id)
            .fetch_optional(tx.conn())
            .await
            .map_err(map_error)?;
        let Some(s) = s.filter(|s| s.status == "active") else {
            revoke_family(tx.conn(), r.family_id, "subject_inactive").await?;
            tx.commit().await?;
            return Err(refresh_invalid());
        };
        let (grants, ent) = match kind {
            SubjectKind::User => {
                let grants = Self::grants(tx.conn(), s.id).await?;
                let keep = r.enterprise_id.filter(|e| grants.iter().any(|g| g.enterprise_id == *e));
                match Self::pick(&grants, keep) {
                    Ok(e) => (grants, Some(e)),
                    Err(p) => {
                        revoke_family(tx.conn(), r.family_id, "no_access").await?;
                        tx.commit().await?;
                        return Err(p);
                    }
                }
            }
            SubjectKind::PlatformAdmin => (Vec::new(), None),
        };
        let now = Utc::now();
        let cap = r.family_started + chrono::Duration::seconds(secs(self.inner.cfg.session_max));
        let expires = (now + chrono::Duration::seconds(secs(REFRESH_IDLE))).min(cap);
        if expires <= now + chrono::Duration::seconds(60) {
            revoke_family(tx.conn(), r.family_id, "session_max").await?;
            tx.commit().await?;
            return Err(Problem::unauthenticated(
                "AUTH.SESSION_EXPIRED",
                "Phiên đăng nhập đã tới thời hạn tối đa. Hãy đăng nhập lại.",
            ));
        }
        sqlx::query("UPDATE auth_sessions SET revoked_at = now(), revoked_reason = 'rotated', last_used_at = now() WHERE id = $1")
            .bind(r.id)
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
            r.mfa_verified,
            expires,
            client,
        )
        .await?;
        let pending = pending_policies(tx.conn(), kind, s.id, &s.locale).await?;
        tx.commit().await?;
        let prole = s.role.as_deref().map(str::parse).transpose()?;
        let access = self.sign_access(
            kind,
            s.id,
            r.family_id,
            s.workspace_id,
            ent,
            grants,
            prole,
            r.mfa_verified,
        )?;
        Ok(SessionTokens {
            access_token: access,
            token_type: "Bearer",
            expires_in: self.inner.cfg.access_ttl.as_secs(),
            refresh_token: refresh,
            refresh_expires_at: expires,
            enterprise_id: ent,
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
        let grants = Self::grants(tx.conn(), id.subject_id).await?;
        let ent = Self::pick(&grants, Some(enterprise_id))?;
        sqlx::query("UPDATE auth_sessions SET enterprise_id = $2 WHERE family_id = $1 AND revoked_at IS NULL")
            .bind(id.session_id)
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
        tx.commit().await?;
        let access = self.sign_access(
            id.kind,
            id.subject_id,
            id.session_id,
            id.workspace_id,
            Some(ent),
            grants,
            None,
            id.mfa,
        )?;
        Ok(AccessToken {
            access_token: access,
            token_type: "Bearer",
            expires_in: self.inner.cfg.access_ttl.as_secs(),
            enterprise_id: Some(ent),
        })
    }

    pub async fn me(&self, id: &Identity) -> Result<Me, Problem> {
        let mut tx = self.tx("auth.me").await?;
        let s: SubjectRow = sqlx::query_as(&subject_sql(id.kind, "id"))
            .bind(id.subject_id)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
        let grants: Vec<(Uuid, String, String)> = sqlx::query_as(
            "SELECT g.enterprise_id, e.legal_name, g.role \
               FROM user_enterprise_grants g JOIN enterprises e ON e.id = g.enterprise_id \
              WHERE g.user_id = $1 AND g.revoked_at IS NULL AND e.status = 'active' \
              ORDER BY g.granted_at, g.id",
        )
        .bind(id.subject_id)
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

    // ------------------------------------------------------------ MFA

    /// Bắt đầu bật MFA: sinh bí mật mới, giữ ở trạng thái chờ cho tới khi
    /// người dùng nhập đúng mã đầu tiên (`mfa_confirm`).
    pub async fn mfa_begin(&self, id: &Identity) -> Result<MfaEnrollment, Problem> {
        let mut tx = self.tx("auth.mfa_begin").await?;
        let s: SubjectRow = sqlx::query_as(&subject_sql(id.kind, "id"))
            .bind(id.subject_id)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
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
        let s: SubjectRow = sqlx::query_as(&subject_sql(id.kind, "id"))
            .bind(id.subject_id)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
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
        let row: Option<(PolicyRow, String)> = sqlx::query_as::<_, PolicyTextRow>(&format!(
            "{POLICY_SELECT}, v.body_md FROM policy_documents d JOIN policy_versions v ON v.document_id = d.id \
              WHERE v.id = $1 AND v.effective_at <= now()"
        ))
        .bind(version_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?
        .map(|r| (r.head, r.body_md));
        tx.rollback().await?;
        let (head, body_md) =
            row.ok_or_else(|| Problem::not_found("POLICY.NOT_FOUND", "Không có phiên bản chính sách này."))?;
        Ok(PolicyText {
            version: head.into_version(),
            body_md,
        })
    }

    /// Văn bản chủ thể còn phải đồng ý.
    pub async fn pending_policies(&self, id: &Identity) -> Result<Vec<PolicyVersion>, Problem> {
        let mut tx = self.tx("auth.policies").await?;
        let s: SubjectRow = sqlx::query_as(&subject_sql(id.kind, "id"))
            .bind(id.subject_id)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
        let out = pending_policies(tx.conn(), id.kind, id.subject_id, &s.locale).await?;
        tx.rollback().await?;
        Ok(out)
    }

    /// Ghi sự đồng ý (SRS-CONSENT CS-04, CS-05). Mỗi mã phiên bản phải là bản
    /// hiện hành của văn bản đó; sau khi ghi, không còn văn bản bắt buộc nào
    /// thiếu. Không đạt thì không ghi gì.
    pub async fn consent(
        &self,
        id: &Identity,
        version_ids: &[Uuid],
        language: Option<&str>,
        client: &ClientInfo,
    ) -> Result<(), Problem> {
        if version_ids.is_empty() {
            return Err(Problem::validation(
                "POLICY.CONSENT_MISSING",
                "Cần đồng ý từng văn bản bắt buộc.",
            ));
        }
        let mut ids = version_ids.to_vec();
        ids.sort();
        ids.dedup();
        let mut tx = self.tx("auth.consent").await?;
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
            .fetch_optional(tx.conn())
            .await
            .map_err(map_error)?;
            let Some((doc, code, aud, lang, true)) = row else {
                return Err(Problem::conflict(
                    "POLICY.VERSION_OUTDATED",
                    "Văn bản đã có phiên bản mới hơn. Hãy tải lại và đọc bản hiện hành.",
                ));
            };
            if aud != "all" && aud != audience(id.kind) {
                return Err(Problem::validation(
                    "POLICY.NOT_APPLICABLE",
                    "Văn bản này không áp dụng cho loại tài khoản của bạn.",
                ));
            }
            let prior: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM user_policy_consents c JOIN policy_versions v ON v.id = c.policy_version_id \
                                 WHERE c.subject_kind = $1 AND c.subject_id = $2 AND v.document_id = $3)",
            )
            .bind(id.kind.as_str())
            .bind(id.subject_id)
            .bind(doc)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
            sqlx::query(
                "INSERT INTO user_policy_consents \
                     (id, subject_kind, subject_id, workspace_id, policy_version_id, action, method, language, ip, user_agent) \
                 VALUES ($1, $2, $3, $4, $5, 'grant', $6, $7, $8::inet, $9)",
            )
            .bind(Uuid::now_v7())
            .bind(id.kind.as_str())
            .bind(id.subject_id)
            .bind(id.workspace_id)
            .bind(vid)
            .bind(if prior { "reconsent" } else { "first_login" })
            .bind(language.filter(|l| !l.trim().is_empty()).unwrap_or(&lang))
            .bind(ip_text(client))
            .bind(client.user_agent.as_deref())
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
            recorded.push(json!({ "document": code, "version_id": vid }));
        }
        let missing: i64 = sqlx::query_scalar("SELECT count(*) FROM kaori_policy_pending($1, $2)")
            .bind(id.kind.as_str())
            .bind(id.subject_id)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
        if missing > 0 {
            return Err(Problem::validation(
                "POLICY.CONSENT_MISSING",
                "Cần đồng ý tất cả văn bản bắt buộc cùng lúc.",
            ));
        }
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(id.kind, id.subject_id), "policy.consent", Outcome::Success)
                .workspace(id.workspace_id)
                .enterprise(id.enterprise_id)
                .request(client.request_id.as_deref())
                .details(json!({ "versions": recorded })),
        )
        .await?;
        tx.commit().await
    }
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
    fn config_defaults_and_bounds() {
        let none = AuthConfig::from_lookup(|_| None).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(none, AuthConfig::default());
        let set = AuthConfig::from_lookup(|k| match k {
            "KAORI_AUTH_ACCESS_TTL_S" => Some("300".into()),
            "KAORI_AUTH_SESSION_MAX_H" => Some("12".into()),
            _ => None,
        })
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(set.access_ttl, Duration::from_secs(300));
        assert_eq!(set.session_max, Duration::from_secs(12 * 3600));
        for bad in ["0", "59", "3601", "mười lăm"] {
            let r = AuthConfig::from_lookup(|k| (k == "KAORI_AUTH_ACCESS_TTL_S").then(|| bad.to_string()));
            assert!(r.is_err(), "{bad}");
        }
    }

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
}
