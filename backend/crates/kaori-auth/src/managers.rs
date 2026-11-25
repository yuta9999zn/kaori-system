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
//! chung: `enterprises` → `user_enterprise_grants` → `users` (trigger
//! `kaori_bump_grant_epoch` cập nhật `users` sau mỗi lần ghi grant).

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
pub struct Managers(pub Vec<ManagerGrant>);

impl Managers {
    /// Có người quản lý đang hoạt động (D21), kể cả bị giới hạn chi nhánh.
    pub fn any_active(&self) -> bool {
        self.0.iter().any(|m| m.active)
    }

    /// Còn người quản lý đầy đủ đang hoạt động khác `user`.
    pub fn full_active_other_than(&self, user: Uuid) -> bool {
        self.0.iter().any(|m| m.user_id != user && m.active && m.full)
    }

    /// `user` là người quản lý đầy đủ đang hoạt động.
    pub fn is_full_active(&self, user: Uuid) -> bool {
        self.0.iter().any(|m| m.user_id == user && m.active && m.full)
    }
}

/// Khoá pháp nhân rồi các grant `MANAGER` còn hiệu lực của nó. `None` khi
/// không thấy pháp nhân (không tồn tại, hoặc RLS che).
pub async fn lock_managers(conn: &mut PgConnection, enterprise: Uuid) -> Result<Option<Managers>, Problem> {
    let found: Option<Uuid> = sqlx::query_scalar("SELECT id FROM enterprises WHERE id = $1 FOR UPDATE")
        .bind(enterprise)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_error)?;
    if found.is_none() {
        return Ok(None);
    }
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
    Ok(Some(Managers(
        rows.into_iter()
            .map(|(user_id, active, full, by_staff)| ManagerGrant {
                user_id,
                active,
                full,
                by_staff,
            })
            .collect(),
    )))
}

/// Khi nhân viên Kaori cho pháp nhân một người quản lý đầu tiên: thu hồi grant
/// `MANAGER` do nhân viên cấp của các tài khoản còn chờ khác ở pháp nhân này,
/// và lời mời của tài khoản nào không còn grant nào. Mỗi pháp nhân chỉ còn
/// một lời mời người quản lý đầu tiên (PLAN-B63 mục 3).
///
/// Gọi trên giao dịch quản trị, sau [`lock_managers`]. Trả số grant đã thu hồi.
pub async fn revoke_other_pending_first_managers(
    conn: &mut PgConnection,
    managers: &Managers,
    enterprise: Uuid,
    keep: Option<Uuid>,
) -> Result<usize, Problem> {
    let mut n = 0;
    for m in managers
        .0
        .iter()
        .filter(|m| m.by_staff && !m.active && Some(m.user_id) != keep)
    {
        let status: Option<String> = sqlx::query_scalar("SELECT status FROM users WHERE id = $1 FOR UPDATE")
            .bind(m.user_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_error)?;
        if status.as_deref() != Some("invited") {
            continue;
        }
        n += revoke_grant_and_orphan_invitation(conn, m.user_id, enterprise).await?;
    }
    Ok(n)
}

/// Thu hồi grant `MANAGER` của `user` ở `enterprise`; tài khoản không còn
/// grant nào thì thu hồi luôn lời mời đang mở. Trả 1 nếu đã thu hồi grant.
pub async fn revoke_grant_and_orphan_invitation(
    conn: &mut PgConnection,
    user: Uuid,
    enterprise: Uuid,
) -> Result<usize, Problem> {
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
    let left: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM user_enterprise_grants WHERE user_id = $1 AND revoked_at IS NULL)",
    )
    .bind(user)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_error)?;
    if !left {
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
    Ok(usize::from(done > 0))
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

    #[test]
    fn a_branch_manager_counts_for_d21_but_not_as_the_last_full_manager() {
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let m = Managers(vec![g(a, true, true), g(b, true, false)]);
        assert!(m.any_active());
        assert!(
            !m.full_active_other_than(a),
            "quản lý chi nhánh không thay được quản lý đầy đủ"
        );
        assert!(m.full_active_other_than(b));
        assert!(m.is_full_active(a) && !m.is_full_active(b));
        let only_branch = Managers(vec![g(b, true, false)]);
        assert!(only_branch.any_active(), "D21 tính cả quản lý chi nhánh");
        let pending = Managers(vec![g(a, false, true)]);
        assert!(!pending.any_active(), "người quản lý còn chờ chưa tính");
    }
}
