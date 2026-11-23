//! Mời một người vào một pháp nhân: dùng chung cho quản trị nền tảng
//! (`AdminTx`) và quản lý doanh nghiệp (`TenantTx`, RLS lọc theo workspace và
//! phạm vi pháp nhân).

use kaori_auth::invitation::{self, IssuedToken, Purpose};
use kaori_auth::{Role, SubjectKind};
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_db::map_error;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

/// Người được mời và quyền sẽ có.
#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct InviteUser {
    pub email: String,
    pub display_name: String,
    pub role: Role,
    /// Bỏ trống ở cổng doanh nghiệp: pháp nhân đang làm việc.
    #[serde(default)]
    pub enterprise_id: Option<Uuid>,
    #[serde(default)]
    pub branch_id: Option<Uuid>,
    #[serde(default)]
    pub department_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct Invited {
    pub user_id: Uuid,
    pub enterprise_id: Uuid,
    /// Có khi người này cần đặt mật khẩu (tài khoản mới hoặc chưa nhận lời mời
    /// trước). Người mời chuyển token cho người nhận; chưa có dịch vụ gửi thư.
    pub invitation: Option<IssuedToken>,
}

pub fn normalize_email(raw: &str) -> Result<String, Problem> {
    let email = raw.trim().to_lowercase();
    let ok = (3..=254).contains(&email.len())
        && email.matches('@').count() == 1
        && !email.starts_with('@')
        && !email.ends_with('@')
        && !email.chars().any(char::is_whitespace);
    if ok {
        Ok(email)
    } else {
        Err(
            Problem::validation("VALIDATION.INVALID_FIELD", "Dữ liệu chưa hợp lệ.").with_field(
                "email",
                "FORMAT",
                "Email không đúng định dạng.",
            ),
        )
    }
}

pub fn display_name(raw: &str) -> Result<String, Problem> {
    let name = raw.trim().to_string();
    if (1..=200).contains(&name.chars().count()) {
        Ok(name)
    } else {
        Err(
            Problem::validation("VALIDATION.INVALID_FIELD", "Dữ liệu chưa hợp lệ.").with_field(
                "display_name",
                "LENGTH",
                "Tên hiển thị cần từ 1 tới 200 ký tự.",
            ),
        )
    }
}

fn email_unavailable() -> Problem {
    Problem::conflict(
        "USER.EMAIL_UNAVAILABLE",
        "Không mời được email này. Nếu người này đã có tài khoản ở nơi khác, liên hệ bộ phận hỗ trợ.",
    )
}

/// Ai được nhận lại token lời mời của một tài khoản đang chờ đã có từ trước.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reissue {
    /// Nhân viên Kaori (đã qua kiểm D9 cho workspace này).
    Allowed,
    /// Quản lý doanh nghiệp: KHÔNG BAO GIỜ. Tài khoản đang chờ có thể có quyền
    /// ở pháp nhân ngoài phạm vi người mời; trao token cho người mời là trao
    /// luôn các quyền đó.
    Never,
}

/// Mời `who` vào pháp nhân `enterprise_id` của workspace `workspace_id`.
///
/// - Email chưa có: tạo tài khoản chờ (`invited`), cấp quyền, phát lời mời.
/// - Email đã có trong workspace: cấp thêm quyền. Tài khoản còn chờ thì chỉ
///   phát lại lời mời khi `reissue` cho phép; nếu không, lời mời gốc giữ nguyên.
/// - Email thuộc workspace khác: từ chối, không nói thêm.
pub async fn invite_into(
    conn: &mut PgConnection,
    workspace_id: Uuid,
    enterprise_id: Uuid,
    who: &InviteUser,
    by: Actor,
    reissue: Reissue,
    request_id: Option<&str>,
) -> Result<Invited, Problem> {
    let email = normalize_email(&who.email)?;
    let name = display_name(&who.display_name)?;
    let ent_ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM enterprises WHERE id = $1 AND workspace_id = $2 AND status = 'active')",
    )
    .bind(enterprise_id)
    .bind(workspace_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_error)?;
    if !ent_ok {
        return Err(Problem::not_found(
            "ENTERPRISE.NOT_FOUND",
            "Không tìm thấy pháp nhân này.",
        ));
    }
    if let Some(b) = who.branch_id {
        let ok: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM branches WHERE id = $1 AND enterprise_id = $2)")
                .bind(b)
                .bind(enterprise_id)
                .fetch_one(&mut *conn)
                .await
                .map_err(map_error)?;
        if !ok {
            return Err(Problem::validation(
                "ORG.BRANCH_MISMATCH",
                "Chi nhánh không thuộc pháp nhân đã chọn.",
            ));
        }
    }
    if let Some(d) = who.department_id {
        // Có cả chi nhánh và phòng ban thì phòng ban phải thuộc chi nhánh đó (hoặc không gắn chi nhánh).
        let ok: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM departments WHERE id = $1 AND enterprise_id = $2                              AND ($3::uuid IS NULL OR branch_id IS NULL OR branch_id = $3))",
        )
        .bind(d)
        .bind(enterprise_id)
        .bind(who.branch_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_error)?;
        if !ok {
            return Err(Problem::validation(
                "ORG.DEPARTMENT_MISMATCH",
                "Phòng ban không thuộc pháp nhân hoặc chi nhánh đã chọn.",
            ));
        }
    }
    let existing: Option<(Uuid, Uuid, String)> =
        sqlx::query_as("SELECT id, workspace_id, status FROM users WHERE email = $1 FOR UPDATE")
            .bind(&email)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_error)?;
    let (user_id, needs_invite) = match existing {
        Some((_, ws, _)) if ws != workspace_id => return Err(email_unavailable()),
        Some((id, _, status)) => (id, status == "invited" && reissue == Reissue::Allowed),
        None => {
            let id = Uuid::now_v7();
            let inserted = sqlx::query(
                "INSERT INTO users (id, workspace_id, email, display_name, status) VALUES ($1, $2, $3, $4, 'invited')",
            )
            .bind(id)
            .bind(workspace_id)
            .bind(&email)
            .bind(&name)
            .execute(&mut *conn)
            .await
            .map_err(map_error);
            match inserted {
                Ok(_) => (id, true),
                // Email đã có ở workspace khác (RLS che dòng đó khỏi quản lý doanh nghiệp).
                Err(p) if p.code == "DB.DUPLICATE" => return Err(email_unavailable()),
                Err(p) => return Err(p),
            }
        }
    };

    let granted: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM user_enterprise_grants WHERE user_id = $1 AND enterprise_id = $2 AND revoked_at IS NULL)",
    )
    .bind(user_id)
    .bind(enterprise_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_error)?;
    if granted {
        return Err(Problem::conflict(
            "ORG.ALREADY_GRANTED",
            "Người này đã có quyền ở pháp nhân này. Đổi vai thì thu hồi rồi mời lại.",
        ));
    }
    let granted_by = match by {
        Actor::User(id) | Actor::PlatformAdmin(id) => Some(id),
        Actor::System => None,
    };
    sqlx::query(
        "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role, branch_id, department_id, granted_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(Uuid::now_v7())
    .bind(user_id)
    .bind(enterprise_id)
    .bind(who.role.as_str())
    .bind(who.branch_id)
    .bind(who.department_id)
    .bind(granted_by)
    .execute(&mut *conn)
    .await
    .map_err(map_error)?;

    let invitation = if needs_invite {
        Some(
            invitation::issue(
                conn,
                SubjectKind::User,
                user_id,
                Some(workspace_id),
                Purpose::Invite,
                by,
            )
            .await?,
        )
    } else {
        None
    };
    audit::record(
        conn,
        &AuditEntry::new(by, "org.user_invite", Outcome::Success)
            .workspace(Some(workspace_id))
            .enterprise(Some(enterprise_id))
            .target("user", user_id)
            .request(request_id)
            .details(json!({ "role": who.role, "new_invitation": invitation.is_some() })),
    )
    .await?;
    Ok(Invited {
        user_id,
        enterprise_id,
        invitation,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_are_normalised_and_garbage_is_refused() {
        assert_eq!(
            normalize_email("  An.Nguyen@Example.VN ").ok().as_deref(),
            Some("an.nguyen@example.vn")
        );
        for bad in ["", "a", "@x.vn", "a@", "a b@x.vn", "a@@x.vn", "a@b@c"] {
            assert!(normalize_email(bad).is_err(), "{bad}");
        }
        assert!(display_name("   ").is_err());
        assert_eq!(display_name(" Chị Lan ").ok().as_deref(), Some("Chị Lan"));
    }
}
