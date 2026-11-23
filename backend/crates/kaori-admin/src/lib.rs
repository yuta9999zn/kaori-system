//! Quản trị của nền (BASE B3): đưa một doanh nghiệp vào dùng trong dưới một giờ (N1).
//!
//! - [`platform`]: nhân viên Kaori tạo workspace, pháp nhân, chi nhánh, phòng
//!   ban, mời người quản lý đầu tiên, phát hành chính sách, gán nhân viên vào
//!   workspace (D9).
//! - [`org`]: quản lý của doanh nghiệp mời người, xem danh sách, thu hồi quyền.
//! - [`bootstrap_super_admin`]: lệnh `kaori-server bootstrap-admin` tạo nhân
//!   viên Kaori đầu tiên trên một hệ thống trống.
//!
//! Người được mời nhận lời mời ở `POST /auth/invitations/accept` (kaori-auth).

pub mod invite;
pub mod org;
pub mod platform;

use axum::extract::FromRef;
use axum::Router;
use kaori_auth::invitation::{self, IssuedToken, Purpose};
use kaori_auth::{AuthService, AuthVerifier, SubjectKind};
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_db::{map_error, AdminGrant, Db};
use serde_json::json;
use uuid::Uuid;

/// State của các route quản trị. Cầm [`AdminGrant`]: route nền tảng đọc xuyên tenant.
#[derive(Clone)]
pub struct AdminState {
    pub db: Db,
    pub grant: AdminGrant,
    pub auth: AuthService,
}

impl FromRef<AdminState> for AuthVerifier {
    fn from_ref(s: &AdminState) -> Self {
        s.auth.verifier()
    }
}

impl FromRef<AdminState> for AuthService {
    fn from_ref(s: &AdminState) -> Self {
        s.auth.clone()
    }
}

/// Router `/platform/*` và `/org/*`, đã gắn state.
pub fn router(state: AdminState) -> Router {
    platform::router().merge(org::router()).with_state(state)
}

/// Tạo `SUPER_ADMIN` đầu tiên và trả token lời mời để người đó đặt mật khẩu.
///
/// Chỉ chạy được khi chưa có `SUPER_ADMIN` nào còn dùng được: sau đó, nhân
/// viên mới được mời qua `POST /platform/admins/invitations`.
pub async fn bootstrap_super_admin(
    db: &Db,
    grant: &AdminGrant,
    email: &str,
    display_name: &str,
) -> Result<(Uuid, IssuedToken), Problem> {
    let email = invite::normalize_email(email)?;
    let name = invite::display_name(display_name)?;
    let mut tx = db.admin(grant, "platform.bootstrap").await?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM platform_admins WHERE role = 'SUPER_ADMIN' AND status <> 'disabled')",
    )
    .fetch_one(tx.conn())
    .await
    .map_err(map_error)?;
    if exists {
        return Err(Problem::conflict(
            "PLATFORM.ALREADY_BOOTSTRAPPED",
            "Hệ thống đã có SUPER_ADMIN. Mời nhân viên mới qua cổng quản trị.",
        ));
    }
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO platform_admins (id, email, display_name, role, status) VALUES ($1, $2, $3, 'SUPER_ADMIN', 'invited')",
    )
    .bind(id)
    .bind(&email)
    .bind(&name)
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    let token = invitation::issue(
        tx.conn(),
        SubjectKind::PlatformAdmin,
        id,
        None,
        Purpose::Invite,
        Actor::System,
    )
    .await?;
    audit::record(
        tx.conn(),
        &AuditEntry::new(Actor::System, "platform.bootstrap", Outcome::Success)
            .target("platform_admin", id)
            .details(json!({ "role": "SUPER_ADMIN" })),
    )
    .await?;
    tx.commit().await?;
    Ok((id, token))
}
