//! Vai trò và quyền (RBAC tĩnh, CLAUDE.md mục 9).
//!
//! Mỗi module tự khai báo quyền của mình là một hằng [`Permission`], kèm các
//! vai được quyền đó. Handler kiểm bằng `auth.require(&QUYỀN)?`. Không có chuỗi
//! quyền rải rác trong handler, và trang phân quyền đọc được mọi quyền từ sổ
//! đăng ký module (B5).

use std::fmt;
use std::str::FromStr;

use kaori_core::Problem;
use serde::{Deserialize, Serialize};

/// Vai của người dùng doanh nghiệp tại một pháp nhân.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Manager,
    Operator,
    Analyst,
    Viewer,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Manager, Role::Operator, Role::Analyst, Role::Viewer];

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Manager => "MANAGER",
            Role::Operator => "OPERATOR",
            Role::Analyst => "ANALYST",
            Role::Viewer => "VIEWER",
        }
    }
}

impl FromStr for Role {
    type Err = Problem;
    fn from_str(s: &str) -> Result<Self, Problem> {
        Role::ALL
            .into_iter()
            .find(|r| r.as_str() == s)
            .ok_or_else(|| Problem::internal_msg(format!("vai không biết: {s:?}")))
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Vai của nhân viên Kaori.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlatformRole {
    /// Bắt buộc MFA: token chưa qua MFA bị từ chối ở mọi route quản trị.
    SuperAdmin,
    Admin,
    Support,
    Csm,
}

impl PlatformRole {
    pub const ALL: [PlatformRole; 4] = [
        PlatformRole::SuperAdmin,
        PlatformRole::Admin,
        PlatformRole::Support,
        PlatformRole::Csm,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            PlatformRole::SuperAdmin => "SUPER_ADMIN",
            PlatformRole::Admin => "ADMIN",
            PlatformRole::Support => "SUPPORT",
            PlatformRole::Csm => "CSM",
        }
    }
}

impl FromStr for PlatformRole {
    type Err = Problem;
    fn from_str(s: &str) -> Result<Self, Problem> {
        PlatformRole::ALL
            .into_iter()
            .find(|r| r.as_str() == s)
            .ok_or_else(|| Problem::internal_msg(format!("vai quản trị không biết: {s:?}")))
    }
}

/// Một quyền: mã ổn định dạng `miền.việc` và các vai có quyền đó.
///
/// ```
/// use kaori_auth::{Permission, Role};
/// pub const INVOICE_WRITE: Permission =
///     Permission::new("invoice.write", &[Role::Manager, Role::Operator]);
/// assert!(INVOICE_WRITE.allows(Role::Operator));
/// assert!(!INVOICE_WRITE.allows(Role::Viewer));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permission {
    pub code: &'static str,
    pub roles: &'static [Role],
}

impl Permission {
    pub const fn new(code: &'static str, roles: &'static [Role]) -> Self {
        Permission { code, roles }
    }

    pub fn allows(&self, role: Role) -> bool {
        self.roles.contains(&role)
    }

    /// Lỗi `forbidden` khi thiếu quyền. Nêu mã quyền để giao diện giải thích được.
    pub fn denied(&self) -> Problem {
        Problem::forbidden(
            "AUTH.PERMISSION_DENIED",
            format!("Vai của bạn ở pháp nhân này không có quyền `{}`.", self.code),
        )
    }
}

/// Một quyền kèm tên hiển thị, cho danh mục quyền (`GET /api/v1/org/permissions`)
/// và trang phân quyền. Module khai trong `Module::permissions()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionDoc {
    pub permission: Permission,
    /// Tên tiếng Việt người quản lý đọc được, ví dụ "Xem danh sách hoá đơn".
    pub title: &'static str,
}

impl PermissionDoc {
    pub const fn new(permission: Permission, title: &'static str) -> Self {
        PermissionDoc { permission, title }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_round_trip_through_their_database_names() {
        for r in Role::ALL {
            assert_eq!(r.as_str().parse::<Role>().ok(), Some(r));
            assert_eq!(serde_json::to_value(r).ok(), Some(serde_json::json!(r.as_str())));
        }
        for r in PlatformRole::ALL {
            assert_eq!(r.as_str().parse::<PlatformRole>().ok(), Some(r));
        }
        assert!("manager".parse::<Role>().is_err());
    }
}
