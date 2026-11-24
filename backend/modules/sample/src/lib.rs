//! Module mẫu `sample` (BASE B5): danh sách mục có tên, ghi chú, trạng thái.
//!
//! Đây là khuôn của `tools/new-module`: lệnh đó chép crate này và đổi tên.
//! Mọi thứ ở đây là việc module mới nào cũng có; phần nghiệp vụ viết thêm vào
//! `routes.rs` và `repo.rs`.
//!
//! | Route | Quyền |
//! |---|---|
//! | `GET /sample/items` | `sample.read` |
//! | `POST /sample/items` | `sample.write` |
//! | `GET /sample/items/{id}` | `sample.read` |
//! | `PATCH /sample/items/{id}` | `sample.write` |
//! | `DELETE /sample/items/{id}` | `sample.write` |

mod repo;
mod routes;

use kaori_auth::{Permission, PermissionDoc, Role};
use kaori_module::{Module, ModuleState};
use utoipa_axum::router::OpenApiRouter;

/// Xem mục.
pub const READ: Permission = Permission::new(
    "sample.read",
    &[Role::Manager, Role::Operator, Role::Analyst, Role::Viewer],
);
/// Tạo, sửa, xoá mục.
pub const WRITE: Permission = Permission::new("sample.write", &[Role::Manager, Role::Operator]);

static PERMISSIONS: [PermissionDoc; 2] = [
    PermissionDoc::new(READ, "Xem danh sách mục mẫu"),
    PermissionDoc::new(WRITE, "Tạo, sửa, xoá mục mẫu"),
];

static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// Module mẫu.
pub struct Sample;

impl Module for Sample {
    fn name(&self) -> &'static str {
        "sample"
    }

    fn title(&self) -> &'static str {
        "Module mẫu của bộ dựng module"
    }

    fn permissions(&self) -> &'static [PermissionDoc] {
        &PERMISSIONS
    }

    fn migrations(&self) -> &'static sqlx::migrate::Migrator {
        &MIGRATIONS
    }

    fn api(&self) -> OpenApiRouter<ModuleState> {
        routes::api()
    }
}
