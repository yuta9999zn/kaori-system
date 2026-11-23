//! Lời mời và đặt lại mật khẩu: token dùng một lần, chỉ lưu băm (migration 0156).
//!
//! Phát hành ở đây (quản trị nền tảng, quản lý doanh nghiệp, lệnh tạo admin
//! đầu tiên); nhận ở [`crate::AuthService::accept_invitation`].

use std::time::Duration;

use chrono::{DateTime, Utc};
use kaori_core::Problem;
use kaori_db::audit::Actor;
use kaori_db::map_error;
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::crypto::{new_refresh_token, sha256_hex};
use crate::token::SubjectKind;

/// Lời mời sống 7 ngày; đặt lại mật khẩu sống 1 giờ.
pub const INVITE_TTL: Duration = Duration::from_secs(7 * 24 * 3600);
pub const RESET_TTL: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Invite,
    Reset,
}

impl Purpose {
    pub fn as_str(self) -> &'static str {
        match self {
            Purpose::Invite => "invite",
            Purpose::Reset => "reset",
        }
    }

    fn ttl(self) -> Duration {
        match self {
            Purpose::Invite => INVITE_TTL,
            Purpose::Reset => RESET_TTL,
        }
    }
}

/// Token vừa phát hành. Chỉ trả cho người phát hành đúng một lần, để chuyển
/// tới người nhận; không ghi vào log.
#[derive(Clone, Serialize, utoipa::ToSchema)]
pub struct IssuedToken {
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

impl std::fmt::Debug for IssuedToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IssuedToken")
            .field("token", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Phát hành token mới cho một chủ thể. Token cũ cùng mục đích còn hiệu lực
/// bị thu hồi: luôn chỉ có một đường vào.
pub async fn issue(
    conn: &mut PgConnection,
    kind: SubjectKind,
    subject_id: Uuid,
    workspace_id: Option<Uuid>,
    purpose: Purpose,
    by: Actor,
) -> Result<IssuedToken, Problem> {
    issue_for(conn, kind, subject_id, workspace_id, purpose, by, purpose.ttl()).await
}

/// Như [`issue`] nhưng chọn thời hạn (lời mời SUPER_ADMIN đầu tiên chỉ sống 1 giờ).
pub async fn issue_for(
    conn: &mut PgConnection,
    kind: SubjectKind,
    subject_id: Uuid,
    workspace_id: Option<Uuid>,
    purpose: Purpose,
    by: Actor,
    ttl: Duration,
) -> Result<IssuedToken, Problem> {
    // Khoá dòng chủ thể trước (cùng thứ tự với nhận lời mời: chủ thể rồi lời
    // mời), để hai lần phát đồng thời xếp hàng thay vì cùng tạo token.
    sqlx::query(&format!("SELECT 1 FROM {} WHERE id = $1 FOR UPDATE", kind.table()))
        .bind(subject_id)
        .execute(&mut *conn)
        .await
        .map_err(map_error)?;
    sqlx::query(
        "UPDATE invitations SET revoked_at = now() \
          WHERE subject_kind = $1 AND subject_id = $2 AND purpose = $3 AND used_at IS NULL AND revoked_at IS NULL",
    )
    .bind(kind.as_str())
    .bind(subject_id)
    .bind(purpose.as_str())
    .execute(&mut *conn)
    .await
    .map_err(map_error)?;
    let token = new_refresh_token()?;
    let ttl = chrono::Duration::from_std(ttl).map_err(|_| Problem::internal_msg("thời hạn lời mời quá lớn"))?;
    let expires_at = Utc::now() + ttl;
    let (by_kind, by_id) = match by {
        Actor::User(id) => ("user", Some(id)),
        Actor::PlatformAdmin(id) => ("platform_admin", Some(id)),
        Actor::System => ("system", None),
    };
    sqlx::query(
        "INSERT INTO invitations (id, subject_kind, subject_id, workspace_id, purpose, token_hash, expires_at, created_by_kind, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(Uuid::now_v7())
    .bind(kind.as_str())
    .bind(subject_id)
    .bind(workspace_id)
    .bind(purpose.as_str())
    .bind(sha256_hex(token.as_bytes()))
    .bind(expires_at)
    .bind(by_kind)
    .bind(by_id)
    .execute(&mut *conn)
    .await
    .map_err(map_error)?;
    Ok(IssuedToken { token, expires_at })
}

pub(crate) fn invalid() -> Problem {
    Problem::not_found(
        "AUTH.INVITATION_INVALID",
        "Lời mời không còn hiệu lực: đã dùng, đã hết hạn hoặc đã được thay bằng lời mời mới.",
    )
}
