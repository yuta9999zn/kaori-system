//! Bộ trích danh tính cho handler.
//!
//! Đây là cách DUY NHẤT để handler có danh tính và `TenantContext` (GAP-039
//! mục 1, K-12): đọc `Authorization: Bearer`, kiểm chữ ký, rồi hỏi cơ sở dữ
//! liệu trạng thái phiên bằng một câu lệnh. Không có gì lấy từ query, body hay
//! header khác.
//!
//! | Bộ trích | Ai | Trạng thái phiên nhận |
//! |---|---|---|
//! | [`Auth`] | người dùng doanh nghiệp | đang hoạt động, đã đồng ý chính sách |
//! | [`PlatformAuth`] | nhân viên Kaori | đang hoạt động, đã đồng ý, đã qua MFA (mọi vai, D9) |
//! | [`ActiveSession`] | cả hai | đang hoạt động, đã đồng ý (route của chính tài khoản: MFA, hồ sơ) |
//! | [`AnySession`] | cả hai | kể cả khi chưa đồng ý chính sách — chỉ route chính sách và đăng xuất (CS-08) |

use std::sync::Arc;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::header;
use axum::http::request::Parts;
use kaori_core::Problem;
use kaori_db::audit::{Actor, AuditEntry, Outcome};
use kaori_db::{Db, SessionState, TenantContext};
use kaori_http::{ApiError, RequestContext};
use uuid::Uuid;

use crate::permission::{Permission, PlatformRole, Role};
use crate::token::{Claims, GrantClaim, JwtKeys, SubjectKind, AUD_ACCESS};

/// Kiểm token và phiên. Đặt trong state của router (qua `FromRef`).
#[derive(Clone)]
pub struct AuthVerifier {
    keys: Arc<JwtKeys>,
    db: Db,
}

impl AuthVerifier {
    pub fn new(keys: Arc<JwtKeys>, db: Db) -> Self {
        AuthVerifier { keys, db }
    }

    /// Chủ thể của token, chỉ kiểm chữ ký và hạn (không hỏi cơ sở dữ liệu).
    /// Dùng cho lớp hạ tầng cần biết "ai" trước handler (chống gửi trùng). Lớp
    /// đó vẫn phải hỏi `Db::session_state` trước khi tin chủ thể này.
    pub fn subject_of(&self, headers: &axum::http::HeaderMap) -> Option<TokenSubject> {
        let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
        let (scheme, token) = value.split_once(' ')?;
        if !scheme.eq_ignore_ascii_case("bearer") {
            return None;
        }
        let c: Claims = self.keys.verify(token.trim(), AUD_ACCESS).ok()?;
        Some(TokenSubject {
            kind: c.kind,
            subject_id: c.sub,
            session_id: c.sid,
            authz_epoch: c.ep,
            enterprise_id: c.ent,
        })
    }

    /// Trạng thái phiên của một chủ thể lấy từ [`AuthVerifier::subject_of`].
    pub async fn session_active(&self, who: &TokenSubject) -> Result<bool, Problem> {
        Ok(self.db.session_state(who.session_id, who.authz_epoch).await? == SessionState::Active)
    }

    async fn check(&self, parts: &Parts) -> Result<(Identity, SessionState), Problem> {
        let token = bearer(parts)?;
        let claims: Claims = self.keys.verify(token, AUD_ACCESS)?;
        let state = self.db.session_state(claims.sid, claims.ep).await?;
        if state == SessionState::Stale {
            return Err(Problem::unauthenticated(
                "AUTH.TOKEN_STALE",
                "Quyền của bạn vừa thay đổi. Hãy làm mới token để nhận quyền mới.",
            ));
        }
        if state == SessionState::Revoked {
            return Err(Problem::unauthenticated(
                "AUTH.SESSION_REVOKED",
                "Phiên đăng nhập đã kết thúc. Hãy đăng nhập lại.",
            ));
        }
        let identity = Identity::from_claims(claims)?;
        // K-19: span của request mang tenant_id và user_id từ đây trở đi.
        let span = tracing::Span::current();
        span.record("user_id", identity.subject_id.to_string());
        if let Some(ent) = identity.enterprise_id {
            span.record("tenant_id", ent.to_string());
        }
        Ok((identity, state))
    }
}

fn bearer(parts: &Parts) -> Result<&str, Problem> {
    let missing = || {
        Problem::unauthenticated(
            "AUTH.TOKEN_MISSING",
            "Cần đăng nhập. Gửi token trong header Authorization: Bearer.",
        )
    };
    let value = parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(missing)?;
    let (scheme, token) = value.split_once(' ').ok_or_else(missing)?;
    let token = token.trim();
    if !scheme.eq_ignore_ascii_case("bearer") || token.is_empty() {
        return Err(missing());
    }
    Ok(token)
}

fn consent_required() -> Problem {
    Problem::forbidden(
        "POLICY.CONSENT_REQUIRED",
        "Bạn cần đồng ý phiên bản hiện hành của điều khoản và chính sách quyền riêng tư trước khi tiếp tục.",
    )
}

/// Chủ thể đọc từ token đã kiểm chữ ký (chưa kiểm phiên).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenSubject {
    pub kind: SubjectKind,
    pub subject_id: Uuid,
    pub session_id: Uuid,
    pub authz_epoch: i64,
    pub enterprise_id: Option<Uuid>,
}

/// Danh tính đã kiểm, chung cho mọi bộ trích.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub kind: SubjectKind,
    pub subject_id: Uuid,
    pub session_id: Uuid,
    pub mfa: bool,
    pub workspace_id: Option<Uuid>,
    pub enterprise_id: Option<Uuid>,
    pub grants: Vec<GrantClaim>,
    pub platform_role: Option<PlatformRole>,
    /// Phiên bản quyền ghi trong token.
    pub authz_epoch: i64,
}

impl Identity {
    fn from_claims(c: Claims) -> Result<Self, Problem> {
        // Token do chính hệ thống ký; hình dạng sai nghĩa là lỗi phía phát hành.
        let ok = match c.kind {
            SubjectKind::User => {
                c.ws.is_some()
                    && c.prole.is_none()
                    && c.ent.is_some_and(|e| c.grants.iter().any(|g| g.enterprise_id == e))
            }
            SubjectKind::PlatformAdmin => c.prole.is_some() && c.ws.is_none() && c.ent.is_none() && c.grants.is_empty(),
        };
        if !ok {
            return Err(Problem::unauthenticated(
                "AUTH.TOKEN_INVALID",
                "Token không hợp lệ. Hãy đăng nhập lại.",
            ));
        }
        Ok(Identity {
            kind: c.kind,
            subject_id: c.sub,
            session_id: c.sid,
            mfa: c.mfa,
            workspace_id: c.ws,
            enterprise_id: c.ent,
            grants: c.grants,
            platform_role: c.prole,
            authz_epoch: c.ep,
        })
    }
}

/// Mọi phiên còn sống, kể cả khi chưa đồng ý chính sách. Chỉ dùng cho route
/// xem chính sách, đồng ý và đăng xuất (SRS-CONSENT CS-08).
#[derive(Debug, Clone)]
pub struct AnySession {
    pub identity: Identity,
    /// Chủ tài khoản còn phải đồng ý chính sách.
    pub consent_required: bool,
}

/// Phiên đang hoạt động và đã đồng ý chính sách, người dùng hay nhân viên Kaori.
///
/// CHỈ dùng cho route về chính tài khoản (hồ sơ, MFA). Route của module dùng
/// [`Auth`] (doanh nghiệp) hoặc [`PlatformAuth`] (quản trị): `ActiveSession`
/// không có `TenantContext`, không kiểm cổng, không bắt `SUPER_ADMIN` qua MFA.
#[derive(Debug, Clone)]
pub struct ActiveSession(pub Identity);

/// Người dùng doanh nghiệp, phiên hoạt động, đã đồng ý chính sách.
#[derive(Debug, Clone)]
pub struct Auth {
    identity: Identity,
    tenant: TenantContext,
    role: Role,
    request_id: Option<String>,
}

/// Nhân viên Kaori, phiên hoạt động, đã đồng ý chính sách.
#[derive(Debug, Clone)]
pub struct PlatformAuth {
    identity: Identity,
    role: PlatformRole,
    request_id: Option<String>,
}

impl Auth {
    fn from_identity(identity: Identity) -> Result<Self, Problem> {
        let (Some(ws), Some(ent)) = (identity.workspace_id, identity.enterprise_id) else {
            return Err(Problem::forbidden(
                "AUTH.WRONG_PORTAL",
                "Tài khoản nhân viên Kaori không dùng được cổng doanh nghiệp.",
            ));
        };
        let working = identity
            .grants
            .iter()
            .find(|g| g.enterprise_id == ent)
            .copied()
            .ok_or_else(|| Problem::internal_msg("token thiếu quyền tại pháp nhân đang làm việc"))?;
        let tenant = TenantContext::new(
            ws,
            ent,
            identity.grants.iter().map(|g| g.enterprise_id),
            working.department_id,
        )?;
        Ok(Auth {
            identity,
            tenant,
            role: working.role,
            request_id: None,
        })
    }

    pub fn user_id(&self) -> Uuid {
        self.identity.subject_id
    }
    pub fn session_id(&self) -> Uuid {
        self.identity.session_id
    }
    pub fn workspace_id(&self) -> Uuid {
        self.tenant.workspace_id()
    }
    pub fn enterprise_id(&self) -> Uuid {
        self.tenant.enterprise_id()
    }
    /// Vai tại pháp nhân đang làm việc.
    pub fn role(&self) -> Role {
        self.role
    }
    pub fn mfa(&self) -> bool {
        self.identity.mfa
    }
    pub fn identity(&self) -> &Identity {
        &self.identity
    }

    /// Ngữ cảnh để mở `TenantTx`: pháp nhân đang làm việc và phạm vi pháp nhân.
    ///
    /// RLS chỉ kiểm PHẠM VI, không kiểm VAI: trong giao dịch mở bằng ngữ cảnh
    /// này, ghi vào bất kỳ pháp nhân nào trong phạm vi đều qua được RLS. Route
    /// ghi vào pháp nhân khác pháp nhân đang làm việc phải gọi
    /// [`Auth::require_in`] trước, nếu không một VIEWER ở công ty con vẫn ghi được.
    pub fn tenant(&self) -> &TenantContext {
        &self.tenant
    }

    /// Mã request (trùng với `request_id` trong log và phản hồi).
    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    /// Dòng nhật ký kiểm toán (K-6) điền sẵn người làm, workspace, pháp nhân
    /// đang làm việc và mã request. Thêm `.target(...)`, `.details(...)` rồi ghi
    /// bằng `kaori_db::audit::record(tx.conn(), &entry)` trong CÙNG giao dịch với thay đổi.
    pub fn audit(&self, action: &'static str, outcome: Outcome) -> AuditEntry<'_> {
        AuditEntry::new(Actor::User(self.identity.subject_id), action, outcome)
            .workspace(Some(self.tenant.workspace_id()))
            .enterprise(Some(self.tenant.enterprise_id()))
            .request(self.request_id.as_deref())
    }

    /// Quyền tại một pháp nhân trong phạm vi, kèm giới hạn chi nhánh và phòng ban.
    pub fn grant_in(&self, enterprise_id: Uuid) -> Option<&GrantClaim> {
        self.identity.grants.iter().find(|g| g.enterprise_id == enterprise_id)
    }

    /// Vai tại một pháp nhân trong phạm vi; `None` nếu ngoài phạm vi.
    pub fn role_in(&self, enterprise_id: Uuid) -> Option<Role> {
        self.identity
            .grants
            .iter()
            .find(|g| g.enterprise_id == enterprise_id)
            .map(|g| g.role)
    }

    /// Kiểm quyền tại pháp nhân đang làm việc.
    pub fn require(&self, permission: &Permission) -> Result<(), Problem> {
        if permission.allows(self.role) {
            Ok(())
        } else {
            Err(permission.denied())
        }
    }

    /// Kiểm quyền tại một pháp nhân khác trong phạm vi (ví dụ giám đốc tài
    /// chính tập đoàn ghi vào sổ của công ty con). Ngoài phạm vi thì như không có.
    pub fn require_in(&self, enterprise_id: Uuid, permission: &Permission) -> Result<(), Problem> {
        match self.role_in(enterprise_id) {
            Some(r) if permission.allows(r) => Ok(()),
            Some(_) => Err(permission.denied()),
            None => Err(Problem::not_found(
                "ENTERPRISE.NOT_FOUND",
                "Không tìm thấy pháp nhân này.",
            )),
        }
    }
}

impl PlatformAuth {
    fn from_identity(identity: Identity) -> Result<Self, Problem> {
        let role = identity.platform_role.ok_or_else(|| {
            Problem::forbidden(
                "AUTH.WRONG_PORTAL",
                "Chỉ nhân viên Kaori dùng được cổng quản trị nền tảng.",
            )
        })?;
        // D9: mọi vai nhân viên Kaori đều xem được dữ liệu khách, nên đều phải qua MFA.
        if !identity.mfa {
            return Err(Problem::forbidden(
                "AUTH.MFA_REQUIRED",
                "Nhân viên Kaori phải bật và xác thực MFA trước khi dùng cổng quản trị.",
            ));
        }
        Ok(PlatformAuth {
            identity,
            role,
            request_id: None,
        })
    }

    pub fn admin_id(&self) -> Uuid {
        self.identity.subject_id
    }
    pub fn role(&self) -> PlatformRole {
        self.role
    }
    pub fn identity(&self) -> &Identity {
        &self.identity
    }

    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    /// Dòng nhật ký kiểm toán điền sẵn người làm và mã request.
    pub fn audit(&self, action: &'static str, outcome: Outcome) -> AuditEntry<'_> {
        AuditEntry::new(Actor::PlatformAdmin(self.identity.subject_id), action, outcome)
            .request(self.request_id.as_deref())
    }

    pub fn require_role(&self, allowed: &[PlatformRole]) -> Result<(), Problem> {
        if allowed.contains(&self.role) {
            Ok(())
        } else {
            Err(Problem::forbidden(
                "AUTH.PERMISSION_DENIED",
                "Vai quản trị của bạn không làm được việc này.",
            ))
        }
    }
}

impl<S> FromRequestParts<S> for AnySession
where
    AuthVerifier: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let (identity, st) = AuthVerifier::from_ref(state).check(parts).await?;
        Ok(AnySession {
            identity,
            consent_required: st == SessionState::ConsentRequired,
        })
    }
}

impl<S> FromRequestParts<S> for ActiveSession
where
    AuthVerifier: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let (identity, st) = AuthVerifier::from_ref(state).check(parts).await?;
        if st == SessionState::ConsentRequired {
            return Err(consent_required().into());
        }
        Ok(ActiveSession(identity))
    }
}

impl<S> FromRequestParts<S> for Auth
where
    AuthVerifier: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ActiveSession(identity) = ActiveSession::from_request_parts(parts, state).await?;
        let mut auth = Auth::from_identity(identity)?;
        auth.request_id = parts.extensions.get::<RequestContext>().map(|c| c.request_id.clone());
        Ok(auth)
    }
}

impl<S> FromRequestParts<S> for PlatformAuth
where
    AuthVerifier: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ActiveSession(identity) = ActiveSession::from_request_parts(parts, state).await?;
        let mut pa = PlatformAuth::from_identity(identity)?;
        pa.request_id = parts.extensions.get::<RequestContext>().map(|c| c.request_id.clone());
        Ok(pa)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_identity(grants: Vec<GrantClaim>, ent: Uuid) -> Identity {
        Identity {
            kind: SubjectKind::User,
            subject_id: Uuid::now_v7(),
            session_id: Uuid::now_v7(),
            mfa: false,
            workspace_id: Some(Uuid::now_v7()),
            enterprise_id: Some(ent),
            grants,
            platform_role: None,
            authz_epoch: 0,
        }
    }

    fn grant(e: Uuid, role: Role) -> GrantClaim {
        GrantClaim {
            enterprise_id: e,
            role,
            branch_id: None,
            department_id: None,
        }
    }

    const WRITE: Permission = Permission::new("ledger.write", &[Role::Manager, Role::Operator]);

    #[test]
    fn scope_is_every_granted_enterprise_and_permissions_follow_the_role_there() {
        let (parent, sub, outside) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let a = Auth::from_identity(user_identity(
            vec![grant(parent, Role::Manager), grant(sub, Role::Viewer)],
            parent,
        ))
        .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(a.tenant().scope(), &[parent, sub]);
        assert!(a.require(&WRITE).is_ok());
        // Trong phạm vi nhưng chỉ là VIEWER ở công ty con: không ghi được.
        assert_eq!(
            a.require_in(sub, &WRITE).err().map(|p| p.code.clone()).as_deref(),
            Some("AUTH.PERMISSION_DENIED")
        );
        // Ngoài phạm vi: trả như không tồn tại.
        assert_eq!(
            a.require_in(outside, &WRITE).err().map(|p| p.code.clone()).as_deref(),
            Some("ENTERPRISE.NOT_FOUND")
        );
    }

    #[test]
    fn a_super_admin_without_mfa_is_refused_at_the_platform_portal() {
        let mut id = user_identity(vec![], Uuid::now_v7());
        id.kind = SubjectKind::PlatformAdmin;
        id.workspace_id = None;
        id.enterprise_id = None;
        id.platform_role = Some(PlatformRole::SuperAdmin);
        assert_eq!(
            PlatformAuth::from_identity(id.clone())
                .err()
                .map(|p| p.code.clone())
                .as_deref(),
            Some("AUTH.MFA_REQUIRED")
        );
        let mut support = id.clone();
        support.platform_role = Some(PlatformRole::Support);
        assert_eq!(
            PlatformAuth::from_identity(support)
                .err()
                .map(|p| p.code.clone())
                .as_deref(),
            Some("AUTH.MFA_REQUIRED"),
            "D9: mọi vai nhân viên đều cần MFA"
        );
        id.mfa = true;
        assert!(PlatformAuth::from_identity(id.clone()).is_ok());
        assert!(
            Auth::from_identity(id).is_err(),
            "nhân viên Kaori không vào cổng doanh nghiệp"
        );
    }
}
