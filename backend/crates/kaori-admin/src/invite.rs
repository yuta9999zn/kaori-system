//! Mời một người vào một pháp nhân: dùng chung cho quản trị nền tảng
//! (`AdminTx`) và quản lý doanh nghiệp (`TenantTx`, RLS lọc theo workspace và
//! phạm vi pháp nhân).

use kaori_auth::invitation::{self, IssuedToken, Purpose};
use kaori_auth::managers;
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
    // Chưa có dịch vụ gửi thư: người mời chuyển token cho người nhận.
    /// Có khi người này cần đặt mật khẩu (tài khoản mới hoặc chưa nhận lời mời trước).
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

/// Ai mời, và vì vậy làm gì với email đã có trong workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Existing<'a> {
    /// Quản lý doanh nghiệp: cấp thêm quyền, KHÔNG BAO GIỜ phát lại token.
    /// Token của tài khoản đang chờ kích hoạt mọi quyền của nó, nên với tài
    /// khoản đang chờ (D26): từ chối khi còn lời mời của nhân viên Kaori, và
    /// khi tài khoản có quyền ở pháp nhân ngoài `full_scope` (các pháp nhân
    /// người mời quản lý đầy đủ). Người cầm token không mở được quyền mà
    /// chính họ không tự cấp được (PLAN-B63 mục 3).
    GrantMore { full_scope: &'a [Uuid] },
    /// Nhân viên Kaori (đã qua kiểm D9): chỉ người quản lý đầu tiên (D21), quyền
    /// đầy đủ cả pháp nhân, khi pháp nhân chưa có người quản lý đang hoạt động.
    /// Email đã có: tài khoản `active` chỉ được cấp quyền, không token (D22);
    /// tài khoản khác thì từ chối.
    StaffFirstManager,
}

pub(crate) fn first_manager_only() -> Problem {
    Problem::conflict(
        "PLATFORM.FIRST_MANAGER_ONLY",
        "Nhân viên Kaori chỉ cho doanh nghiệp người quản lý đầu tiên. Doanh nghiệp đã có người quản lý, hoặc email này đã có tài khoản đang chờ: người quản lý của doanh nghiệp mời thêm người.",
    )
}

pub(crate) fn role_not_allowed() -> Problem {
    Problem::validation(
        "PLATFORM.ROLE_NOT_ALLOWED",
        "Nhân viên Kaori chỉ mời người quản lý đầu tiên, với quyền ở cả pháp nhân (vai MANAGER, không giới hạn chi nhánh hay phòng ban).",
    )
}

/// Mời `who` vào pháp nhân `enterprise_id` của workspace `workspace_id`.
///
/// - Email chưa có: tạo tài khoản chờ (`invited`), cấp quyền, phát lời mời.
/// - Email đã có trong workspace: theo [`Existing`].
/// - Email thuộc workspace khác: từ chối, không nói thêm.
pub async fn invite_into(
    conn: &mut PgConnection,
    workspace_id: Uuid,
    enterprise_id: Uuid,
    who: &InviteUser,
    by: Actor,
    existing: Existing<'_>,
    request_id: Option<&str>,
) -> Result<Invited, Problem> {
    let staff = existing == Existing::StaffFirstManager;
    if staff && (who.role != Role::Manager || who.branch_id.is_some() || who.department_id.is_some()) {
        return Err(role_not_allowed());
    }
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
        return Err(managers::enterprise_not_found());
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
            "SELECT EXISTS (SELECT 1 FROM departments WHERE id = $1 AND enterprise_id = $2 \
                              AND ($3::uuid IS NULL OR branch_id IS NULL OR branch_id = $3))",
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
    // D21: khoá pháp nhân và các grant MANAGER (trước khi khoá `users`, theo
    // thứ tự khoá chung), rồi kiểm chưa có người quản lý đang hoạt động.
    let managers = if staff {
        let m = managers::lock_managers(&mut *conn, enterprise_id)
            .await?
            .filter(|m| m.enterprise_active)
            .ok_or_else(managers::enterprise_not_found)?;
        if m.any_active() {
            return Err(first_manager_only());
        }
        Some(m)
    } else {
        None
    };
    let found: Option<(Uuid, Uuid, String)> =
        sqlx::query_as("SELECT id, workspace_id, status FROM users WHERE email = $1 FOR UPDATE")
            .bind(&email)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_error)?;
    let (user_id, needs_invite) = match found {
        Some((_, ws, _)) if ws != workspace_id => return Err(email_unavailable()),
        // D22: tài khoản đang hoạt động sẵn có chỉ được cấp quyền, không token.
        Some((id, _, status)) if staff && status == "active" => (id, false),
        // Tài khoản đang chờ: nhận lại token là chiếm tài khoản đó.
        Some(_) if staff => return Err(first_manager_only()),
        Some((id, _, status)) => {
            if status == "invited" {
                if let Existing::GrantMore { full_scope } = existing {
                    ensure_pending_in_scope(&mut *conn, id, full_scope).await?;
                    ensure_own_invitation(&mut *conn, id, by).await?;
                }
            }
            (id, false)
        }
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

    if let Some(m) = &managers {
        let replaced = managers::revoke_other_pending_first_managers(&mut *conn, m, enterprise_id).await?;
        // K-6: lời mời người quản lý đầu tiên trước đó bị thay phải để lại dấu
        // vết (kịch bản lạm dụng D21: mời khách rồi mời lại bằng email khác).
        for r in replaced {
            audit::record(
                &mut *conn,
                &AuditEntry::new(by, "platform.first_manager_superseded", Outcome::Success)
                    .workspace(Some(workspace_id))
                    .enterprise(Some(r.enterprise_id))
                    .target("user", r.user_id)
                    .request(request_id)
                    .details(json!({ "reason": "replaced" })),
            )
            .await?;
        }
    }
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
    // D22 cấp quyền cho tài khoản sẵn có mà không mời: action riêng để dễ soát.
    let action = if staff && !needs_invite {
        "platform.first_manager_grant"
    } else {
        "org.user_invite"
    };
    let entry = AuditEntry::new(by, action, Outcome::Success)
        .workspace(Some(workspace_id))
        .enterprise(Some(enterprise_id))
        .target("user", user_id)
        .request(request_id)
        .details(json!({ "role": who.role, "new_invitation": invitation.is_some() }));
    if staff {
        // D27: việc nhân viên cho một pháp nhân người quản lý đầu tiên ghi một
        // dòng cho MỖI pháp nhân của workspace, để quản lý hiện có của khách thấy.
        audit_across_workspace(&mut *conn, workspace_id, &entry).await?;
    } else {
        audit::record(conn, &entry).await?;
    }
    Ok(Invited {
        user_id,
        enterprise_id,
        invitation,
    })
}

/// D26: quản lý doanh nghiệp chỉ đụng tài khoản đang chờ khi tài khoản không
/// còn lời mời của nhân viên Kaori và mọi quyền của nó nằm trong `full_scope`.
pub(crate) async fn ensure_pending_in_scope(
    conn: &mut PgConnection,
    user: Uuid,
    full_scope: &[Uuid],
) -> Result<(), Problem> {
    if managers::pending_staff_invitation(&mut *conn, user).await? {
        return Err(Problem::conflict(
            "ORG.PENDING_STAFF_INVITATION",
            "Người này đang chờ nhận lời mời của Kaori. Mời thêm sau khi họ đã nhận lời mời.",
        ));
    }
    if !managers::grants_within(&mut *conn, user, full_scope).await? {
        return Err(Problem::forbidden(
            "ORG.OUTSIDE_SCOPE",
            "Người này có quyền ở công ty ngoài phạm vi quản lý của bạn. Người quản lý có quyền ở mọi công ty đó mới làm được việc này.",
        ));
    }
    Ok(())
}

/// D26: cấp thêm quyền cho tài khoản đang chờ chỉ khi lời mời đang mở (nếu
/// có) do chính người gọi phát. Nếu không, người cầm token (người quản lý ở
/// pháp nhân khác, hay tài khoản phụ của nhân viên) sẽ mở cả quyền người gọi
/// vừa cấp, kể cả khi đã thu hồi hết quyền của tài khoản trước đó. Người gọi
/// phát lại lời mời trước (`POST /org/users/{user}/invitation`), token cũ hết
/// hiệu lực, rồi mới cấp thêm quyền.
async fn ensure_own_invitation(conn: &mut PgConnection, user: Uuid, by: Actor) -> Result<(), Problem> {
    let Actor::User(caller) = by else {
        return Err(Problem::internal_msg(
            "cấp thêm quyền cho tài khoản đang chờ phải do người dùng doanh nghiệp làm",
        ));
    };
    let foreign: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM invitations WHERE subject_kind = 'user' AND subject_id = $1 \
                          AND purpose = 'invite' AND used_at IS NULL AND revoked_at IS NULL \
                          AND NOT (created_by_kind = 'user' AND created_by = $2))",
    )
    .bind(user)
    .bind(caller)
    .fetch_one(conn)
    .await
    .map_err(map_error)?;
    if foreign {
        return Err(Problem::conflict(
            "ORG.PENDING_FOREIGN_INVITATION",
            "Người này đang chờ một lời mời do người khác gửi. Hãy phát lại lời mời trước, rồi cấp thêm quyền.",
        ));
    }
    Ok(())
}

/// Ghi `entry` cho mỗi pháp nhân của workspace (D27). Không có pháp nhân nào
/// thì ghi đúng `entry`.
pub(crate) async fn audit_across_workspace(
    conn: &mut PgConnection,
    workspace_id: Uuid,
    entry: &AuditEntry<'_>,
) -> Result<(), Problem> {
    let ents: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM enterprises WHERE workspace_id = $1 ORDER BY id")
        .bind(workspace_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_error)?;
    if ents.is_empty() {
        return audit::record(conn, entry).await;
    }
    for e in ents {
        audit::record(&mut *conn, &entry.clone().enterprise(Some(e))).await?;
    }
    Ok(())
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
