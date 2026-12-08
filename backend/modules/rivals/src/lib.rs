//! Module `rivals` (Phân tích đối thủ, PLAN-RIVALS): theo dõi quán đối thủ qua
//! số túi đá mỗi ngày, ước tính số khách, và phân tích yếu tố ảnh hưởng (thời
//! tiết, ngày lễ Nhật, khuyến mãi, sự kiện).
//!
//! | Route | Quyền |
//! |---|---|
//! | `GET /rivals/shops`, `GET /rivals/shops/{id}` | `rivals.read` |
//! | `POST /rivals/shops`, `PATCH /rivals/shops/{id}` | `rivals.write` (`is_own`, `multiplier`: `rivals.manage`) |
//! | `POST /rivals/days/{day}`, `DELETE /rivals/days/{day}/shops/{shop_id}` | `rivals.write` |
//! | `GET /rivals/board`, `GET /rivals/analysis`, `GET /rivals/export` | `rivals.read` |
//! | `GET /rivals/factors` | `rivals.read` |
//! | `POST /rivals/factors`, `PUT`/`DELETE /rivals/factors/{id}`, `POST /rivals/factors/generate` | `rivals.write` |
//! | `GET /rivals/settings` | `rivals.read` |
//! | `PATCH /rivals/settings`, `GET /rivals/places`, `POST /rivals/weather/refresh` | `rivals.manage` |
//! | `PUT`/`DELETE /rivals/weather/{day}` | `rivals.write` |
//!
//! Nguồn thời tiết là dịch vụ `kaori_infra::weather::Weather` do `kaori-server`
//! dựng lúc khởi động; tắt thì module vẫn chạy với thời tiết nhập tay.

pub mod calc;
pub mod holidays;
pub mod repo;
pub mod report;
mod routes;
pub mod xlsx;

use std::any::TypeId;

use kaori_auth::{Permission, PermissionDoc, Role};
use kaori_module::{Module, ModuleRoutes};

/// Xem quán, số liệu, bảng, phân tích; xuất tệp.
pub const READ: Permission = Permission::new(
    "rivals.read",
    &[Role::Manager, Role::Operator, Role::Analyst, Role::Viewer],
);
/// Nhập số liệu hằng ngày, thêm quán đối thủ, yếu tố, thời tiết.
pub const WRITE: Permission = Permission::new("rivals.write", &[Role::Manager, Role::Operator]);
/// Những gì điều khiển phép tính: quán mình, hệ số, tỉ lệ, vị trí, gọi nguồn thời tiết.
pub const MANAGE: Permission = Permission::new("rivals.manage", &[Role::Manager]);

static PERMISSIONS: [PermissionDoc; 3] = [
    PermissionDoc::new(READ, "Xem bảng số đá, phân tích đối thủ, xuất tệp"),
    PermissionDoc::new(WRITE, "Nhập số túi đá hằng ngày, quán đối thủ, yếu tố, thời tiết"),
    PermissionDoc::new(
        MANAGE,
        "Đặt quán mình, hệ số, tỉ lệ khách trên túi, vị trí lấy thời tiết",
    ),
];

static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// Module.
pub struct Rivals;

impl Module for Rivals {
    fn name(&self) -> &'static str {
        "rivals"
    }

    fn title(&self) -> &'static str {
        "Phân tích đối thủ"
    }

    fn permissions(&self) -> &'static [PermissionDoc] {
        &PERMISSIONS
    }

    fn migrations(&self) -> &'static sqlx::migrate::Migrator {
        &MIGRATIONS
    }

    fn api(&self) -> ModuleRoutes {
        routes::api()
    }

    /// Khoá `details` module ghi vào nhật ký kiểm toán: tên trường đã sửa, ngày,
    /// số dòng, năm, số ngày của khoảng (không có giá trị nhập hay tên quán).
    fn audit_detail_keys(&self) -> &'static [&'static str] {
        &["fields", "day", "count", "year", "range_days", "shops"]
    }

    fn service_types(&self) -> Vec<TypeId> {
        vec![TypeId::of::<kaori_infra::weather::Weather>()]
    }
}
