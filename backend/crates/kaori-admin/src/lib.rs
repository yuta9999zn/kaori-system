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
pub mod queue;

use axum::extract::FromRef;
use axum::Router;
use kaori_auth::invitation::{self, IssuedToken, Purpose};
use kaori_auth::{AuthService, AuthVerifier, Idempotency, SubjectKind};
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
    /// Hàng đợi việc nền, cho route `/platform/queue*`.
    pub queue: std::sync::Arc<dyn kaori_infra::JobQueue>,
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

/// State của route `/org/*`: KHÔNG có `AdminGrant`. Route của doanh nghiệp
/// chỉ mở được `TenantTx`.
#[derive(Clone)]
pub struct OrgState {
    pub db: Db,
    pub auth: AuthService,
}

impl FromRef<OrgState> for AuthVerifier {
    fn from_ref(s: &OrgState) -> Self {
        s.auth.verifier()
    }
}

impl FromRef<OrgState> for AuthService {
    fn from_ref(s: &OrgState) -> Self {
        s.auth.clone()
    }
}

/// Router `/platform/*` (cầm `AdminGrant`) và `/org/*` (không cầm), đã gắn
/// state. Phản hồi có thể chứa token lời mời nên không được lưu đệm.
pub fn router(state: AdminState) -> Router {
    let org = OrgState {
        db: state.db.clone(),
        auth: state.auth.clone(),
    };
    let idem = Idempotency::new(state.db.clone(), state.grant.clone(), state.auth.verifier());
    let (platform, _) = platform::api().merge(queue::api()).split_for_parts();
    let (org_routes, _) = org::api().split_for_parts();
    platform
        .with_state(state)
        .merge(org_routes.with_state(org))
        // Chống gửi trùng (K-13): POST phải mang Idempotency-Key.
        .layer(axum::middleware::from_fn_with_state(
            idem,
            kaori_auth::idempotency::layer,
        ))
        .layer(axum::middleware::map_response(kaori_http::no_store))
}

/// Đặc tả OpenAPI của `/platform/*` và `/org/*`, kể cả header
/// `Idempotency-Key` mà lớp chống gửi trùng ở [`router`] đòi.
pub fn openapi() -> utoipa::openapi::OpenApi {
    let mut api = platform::api().merge(queue::api()).into_openapi();
    api.merge(org::api().into_openapi());
    kaori_auth::idempotency::document(&mut api);
    api
}

/// Lời mời SUPER_ADMIN đầu tiên chỉ sống 1 giờ: token này mở toàn hệ thống.
pub const BOOTSTRAP_TTL: std::time::Duration = std::time::Duration::from_secs(3600);

/// Tạo `SUPER_ADMIN` đầu tiên và trả token lời mời để người đó đặt mật khẩu.
///
/// Chỉ chạy được khi chưa có `SUPER_ADMIN` nào ĐANG HOẠT ĐỘNG. Token lần trước
/// thất lạc hoặc hết hạn thì chạy lại: cùng email thì phát lại token; email
/// khác thì tài khoản chờ cũ bị vô hiệu. Sau khi có SUPER_ADMIN hoạt động, nhân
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
    // Hai lần chạy đồng thời xếp hàng ở đây, không cùng tạo SUPER_ADMIN.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('kaori.platform.bootstrap'))")
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM platform_admins WHERE role = 'SUPER_ADMIN' AND status = 'active')",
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
    // Tài khoản chờ của lần chạy trước: cùng email thì dùng lại, khác email thì vô hiệu.
    let pending: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM platform_admins WHERE email = $1 AND role = 'SUPER_ADMIN' AND status = 'invited'",
    )
    .bind(&email)
    .fetch_optional(tx.conn())
    .await
    .map_err(map_error)?;
    sqlx::query(
        "UPDATE platform_admins SET status = 'disabled' WHERE role = 'SUPER_ADMIN' AND status = 'invited' AND email <> $1",
    )
    .bind(&email)
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    let id = match pending {
        Some(id) => id,
        None => {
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
            id
        }
    };
    let token = invitation::issue_for(
        tx.conn(),
        SubjectKind::PlatformAdmin,
        id,
        None,
        Purpose::Invite,
        Actor::System,
        BOOTSTRAP_TTL,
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
