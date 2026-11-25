//! Người quản lý của một pháp nhân: một cách khoá, hai khái niệm (PLAN-B63 mục 2).
//!
//! - **Người quản lý đang hoạt động**: grant `MANAGER` còn hiệu lực của người
//!   dùng `active`, kể cả bị giới hạn chi nhánh hay phòng ban. Dùng cho D21:
//!   nhân viên Kaori chỉ làm việc với vai `MANAGER` khi pháp nhân chưa có ai như vậy.
//! - **Người quản lý đầy đủ đang hoạt động**: như trên, không giới hạn chi
//!   nhánh hay phòng ban; chỉ người này quản được người dùng. Dùng cho luật
//!   người quản lý cuối cùng (`ORG.LAST_MANAGER`).
//!
//! Mọi đường đọc rồi đổi các grant `MANAGER` của một pháp nhân (mời, phát lại,
//! nhận lời mời, thu hồi, đổi vai) đi qua [`lock_managers`]: khoá dòng
//! `enterprises` trước, rồi các grant. Hai giao dịch cùng chạm một pháp nhân
//! vì vậy xếp hàng, không ai thấy trạng thái cũ của người kia. Thứ tự khoá
//! chung: `enterprises` (id tăng dần) → `user_enterprise_grants` → `users`
//! (`user_id` tăng dần) → `invitations`. Grant đứng trước `users` vì trigger
//! `kaori_bump_grant_epoch` cập nhật `users` sau mỗi lần ghi grant.

use kaori_core::Problem;
use kaori_db::map_error;
use sqlx::PgConnection;
use uuid::Uuid;

/// Một grant `MANAGER` còn hiệu lực.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManagerGrant {
    pub user_id: Uuid,
    /// Người dùng ở trạng thái `active`.
    pub active: bool,
    /// Không giới hạn chi nhánh hay phòng ban.
    pub full: bool,
    /// Grant do nhân viên Kaori cấp. Chỉ đúng trên giao dịch quản trị: ở giao
    /// dịch của doanh nghiệp, RLS che bảng `platform_admins` nên luôn `false`.
    pub by_staff: bool,
}

/// Các grant `MANAGER` còn hiệu lực của một pháp nhân, đã khoá.
#[derive(Debug, Clone, Default)]
pub struct Managers {
    /// Pháp nhân ở trạng thái `active`, đọc dưới khoá.
    pub enterprise_active: bool,
    pub grants: Vec<ManagerGrant>,
}

impl Managers {
    /// Có người quản lý đang hoạt động (D21), kể cả bị giới hạn chi nhánh.
    pub fn any_active(&self) -> bool {
        self.grants.iter().any(|m| m.active)
    }

    /// Còn người quản lý đầy đủ đang hoạt động khác `user`.
    pub fn full_active_other_than(&self, user: Uuid) -> bool {
        self.grants.iter().any(|m| m.user_id != user && m.active && m.full)
    }

    /// `user` là người quản lý đầy đủ đang hoạt động.
    pub fn is_full_active(&self, user: Uuid) -> bool {
        self.grants.iter().any(|m| m.user_id == user && m.active && m.full)
    }
}

pub fn enterprise_not_found() -> Problem {
    Problem::not_found("ENTERPRISE.NOT_FOUND", "Không tìm thấy pháp nhân này.")
}

/// Khoá pháp nhân rồi các grant `MANAGER` còn hiệu lực của nó. `None` khi
/// không thấy pháp nhân (không tồn tại, hoặc RLS che).
pub async fn lock_managers(conn: &mut PgConnection, enterprise: Uuid) -> Result<Option<Managers>, Problem> {
    let status: Option<String> = sqlx::query_scalar("SELECT status FROM enterprises WHERE id = $1 FOR UPDATE")
        .bind(enterprise)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_error)?;
    let Some(status) = status else {
        return Ok(None);
    };
    let rows: Vec<(Uuid, bool, bool, bool)> = sqlx::query_as(
        "SELECT g.user_id, u.status = 'active', g.branch_id IS NULL AND g.department_id IS NULL, \
                EXISTS (SELECT 1 FROM platform_admins a WHERE a.id = g.granted_by) \
           FROM user_enterprise_grants g JOIN users u ON u.id = g.user_id \
          WHERE g.enterprise_id = $1 AND g.role = 'MANAGER' AND g.revoked_at IS NULL \
          ORDER BY g.id FOR UPDATE OF g",
    )
    .bind(enterprise)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_error)?;
    Ok(Some(Managers {
        enterprise_active: status == "active",
        grants: rows
            .into_iter()
            .map(|(user_id, active, full, by_staff)| ManagerGrant {
                user_id,
                active,
                full,
                by_staff,
            })
            .collect(),
    }))
}

/// Grant nào của tài khoản quyết định thứ tự khoá trong [`lock_for_user`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserGrants {
    /// Grant `MANAGER` do nhân viên Kaori cấp (lời mời người quản lý đầu tiên).
    StaffManager,
    /// Mọi grant còn hiệu lực.
    All,
}

async fn user_enterprises(conn: &mut PgConnection, user: Uuid, which: UserGrants) -> Result<Vec<Uuid>, Problem> {
    let staff_only = which == UserGrants::StaffManager;
    sqlx::query_scalar(
        "SELECT DISTINCT g.enterprise_id FROM user_enterprise_grants g \
          WHERE g.user_id = $1 AND g.revoked_at IS NULL \
            AND (NOT $2 OR (g.role = 'MANAGER' AND EXISTS (SELECT 1 FROM platform_admins a WHERE a.id = g.granted_by))) \
          ORDER BY g.enterprise_id",
    )
    .bind(user)
    .bind(staff_only)
    .fetch_all(conn)
    .await
    .map_err(map_error)
}

/// Khoá theo thứ tự chung các pháp nhân có grant (loại `which`) của `user`,
/// rồi dòng `users` của người đó, rồi đọc lại tập pháp nhân dưới khoá.
///
/// Trả `None` khi tập pháp nhân đã đổi trong lúc chờ khoá: bên gọi huỷ giao
/// dịch (nhả khoá) rồi làm lại, hoặc từ chối. Pháp nhân RLS che thì bỏ qua.
pub async fn lock_for_user(
    conn: &mut PgConnection,
    user: Uuid,
    which: UserGrants,
) -> Result<Option<Vec<(Uuid, Managers)>>, Problem> {
    let before = user_enterprises(&mut *conn, user, which).await?;
    let mut locked = Vec::with_capacity(before.len());
    for e in &before {
        if let Some(m) = lock_managers(&mut *conn, *e).await? {
            locked.push((*e, m));
        }
    }
    sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE")
        .bind(user)
        .execute(&mut *conn)
        .await
        .map_err(map_error)?;
    if user_enterprises(&mut *conn, user, which).await? == before {
        Ok(Some(locked))
    } else {
        Ok(None)
    }
}

/// Một grant `MANAGER` đã bị thu hồi vì pháp nhân có người quản lý khác.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Superseded {
    pub user_id: Uuid,
    pub enterprise_id: Uuid,
}

/// Khi nhân viên Kaori cho pháp nhân một người quản lý đầu tiên: thu hồi grant
/// `MANAGER` do nhân viên cấp của các tài khoản còn chờ khác ở pháp nhân này,
/// và lời mời của tài khoản nào không còn grant nào. Mỗi pháp nhân chỉ còn
/// một lời mời người quản lý đầu tiên (PLAN-B63 mục 3). Grant do khách cấp
/// không bị đụng.
///
/// Gọi trên giao dịch quản trị, sau [`lock_managers`]. Trả các grant đã thu
/// hồi để bên gọi ghi nhật ký (K-6).
pub async fn revoke_other_pending_first_managers(
    conn: &mut PgConnection,
    managers: &Managers,
    enterprise: Uuid,
) -> Result<Vec<Superseded>, Problem> {
    let mut users: Vec<Uuid> = managers
        .grants
        .iter()
        .filter(|m| m.by_staff && !m.active)
        .map(|m| m.user_id)
        .collect();
    // Khoá `users` theo id tăng dần: hai giao dịch ở hai pháp nhân không khoá chéo nhau.
    users.sort_unstable();
    users.dedup();
    let mut out = Vec::new();
    for user in users {
        let status: Option<String> = sqlx::query_scalar("SELECT status FROM users WHERE id = $1 FOR UPDATE")
            .bind(user)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_error)?;
        if status.as_deref() != Some("invited") {
            continue;
        }
        if revoke_manager_grant(conn, user, enterprise).await?.revoked {
            out.push(Superseded {
                user_id: user,
                enterprise_id: enterprise,
            });
        }
    }
    Ok(out)
}

/// Kết quả của [`revoke_manager_grant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Revoked {
    /// Đã thu hồi grant.
    pub revoked: bool,
    /// Tài khoản còn grant khác; không còn thì lời mời đang mở đã bị thu hồi.
    pub grants_left: bool,
}

/// Thu hồi grant `MANAGER` của `user` ở `enterprise`; tài khoản không còn
/// grant nào thì thu hồi luôn lời mời đang mở.
pub async fn revoke_manager_grant(conn: &mut PgConnection, user: Uuid, enterprise: Uuid) -> Result<Revoked, Problem> {
    let done = sqlx::query(
        "UPDATE user_enterprise_grants SET revoked_at = now() \
          WHERE user_id = $1 AND enterprise_id = $2 AND role = 'MANAGER' AND revoked_at IS NULL",
    )
    .bind(user)
    .bind(enterprise)
    .execute(&mut *conn)
    .await
    .map_err(map_error)?
    .rows_affected();
    let grants_left: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM user_enterprise_grants WHERE user_id = $1 AND revoked_at IS NULL)",
    )
    .bind(user)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_error)?;
    if !grants_left {
        sqlx::query(
            "UPDATE invitations SET revoked_at = now() \
              WHERE subject_kind = 'user' AND subject_id = $1 AND purpose = 'invite' \
                AND used_at IS NULL AND revoked_at IS NULL",
        )
        .bind(user)
        .execute(&mut *conn)
        .await
        .map_err(map_error)?;
    }
    Ok(Revoked {
        revoked: done > 0,
        grants_left,
    })
}

/// Tài khoản có lời mời chưa dùng, chưa thu hồi do nhân viên Kaori phát (kể
/// cả đã hết hạn: nhân viên phát lại trước, khách cấp thêm quyền sau).
pub async fn pending_staff_invitation(conn: &mut PgConnection, user: Uuid) -> Result<bool, Problem> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM invitations WHERE subject_kind = 'user' AND subject_id = $1 \
                          AND purpose = 'invite' AND created_by_kind = 'platform_admin' \
                          AND used_at IS NULL AND revoked_at IS NULL)",
    )
    .bind(user)
    .fetch_one(conn)
    .await
    .map_err(map_error)
}

/// D26: mọi grant còn hiệu lực của `user` nằm trong `scope` (các pháp nhân
/// người gọi quản lý đầy đủ). Đếm cả grant mà RLS che (hàm SECURITY DEFINER,
/// mig 0159); chỉ trả đúng hoặc sai.
pub async fn grants_within(conn: &mut PgConnection, user: Uuid, scope: &[Uuid]) -> Result<bool, Problem> {
    sqlx::query_scalar("SELECT kaori_user_grants_within($1, $2)")
        .bind(user)
        .bind(scope)
        .fetch_one(conn)
        .await
        .map_err(map_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(user: Uuid, active: bool, full: bool) -> ManagerGrant {
        ManagerGrant {
            user_id: user,
            active,
            full,
            by_staff: false,
        }
    }

    fn m(grants: Vec<ManagerGrant>) -> Managers {
        Managers {
            enterprise_active: true,
            grants,
        }
    }

    #[test]
    fn a_branch_manager_counts_for_d21_but_not_as_the_last_full_manager() {
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let both = m(vec![g(a, true, true), g(b, true, false)]);
        assert!(both.any_active());
        assert!(
            !both.full_active_other_than(a),
            "quản lý chi nhánh không thay được quản lý đầy đủ"
        );
        assert!(both.full_active_other_than(b));
        assert!(both.is_full_active(a) && !both.is_full_active(b));
        assert!(m(vec![g(b, true, false)]).any_active(), "D21 tính cả quản lý chi nhánh");
        assert!(
            !m(vec![g(a, false, true)]).any_active(),
            "người quản lý còn chờ chưa tính"
        );
    }
}
