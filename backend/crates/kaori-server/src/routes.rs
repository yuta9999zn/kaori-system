//! Route của hệ thống. Route nghiệp vụ thêm theo từng lát cắt.

use std::sync::LazyLock;

use axum::extract::State;
use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use kaori_auth::AuthService;
use kaori_db::Db;
use serde::Serialize;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::http::ApiResult;

/// Phụ thuộc mà các route dùng chung. Dựng một lần lúc khởi động.
#[derive(Clone, Default)]
pub struct AppState {
    /// `None` khi tiến trình chạy không có cơ sở dữ liệu (máy lập trình với hàng đợi trong bộ nhớ).
    pub db: Option<Db>,
    /// Xác thực; có khi có cơ sở dữ liệu và đủ bí mật (khoá ký JWT, khoá MFA).
    pub auth: Option<AuthService>,
    /// Route quản trị nền tảng và tổ chức; có khi có xác thực.
    pub admin: Option<kaori_admin::AdminState>,
    /// Dịch vụ của module (BASE mục 10), đã kiểm với sổ đăng ký.
    pub module_services: kaori_module::Services,
}

#[derive(Serialize, utoipa::ToSchema)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
    /// Commit của bản đang chạy (biến `KAORI_GIT_SHA` lúc build); `dev` khi build tay.
    commit: &'static str,
}

fn ok() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
        commit: match option_env!("KAORI_GIT_SHA") {
            Some(c) => c,
            None => "dev",
        },
    })
}

/// Tiến trình còn sống.
///
/// Không chạm phụ thuộc nào, để cơ sở dữ liệu chậm không làm bộ điều phối khởi động lại tiến trình.
#[utoipa::path(get, path = "/health", tag = "system", responses((status = 200, description = "Còn sống", body = Health)))]
async fn health() -> Json<Health> {
    ok()
}

/// Tiến trình sẵn sàng nhận request.
///
/// Có cơ sở dữ liệu thì phải trả lời được. Không sẵn sàng thì trả 503 dạng problem+json, và bộ cân bằng tải ngừng gửi
/// request cho bản này cho tới khi nó sẵn sàng lại.
#[utoipa::path(get, path = "/ready", tag = "system", responses((status = 200, description = "Sẵn sàng", body = Health)))]
async fn ready(State(state): State<AppState>) -> ApiResult<Json<Health>> {
    if let Some(db) = &state.db {
        db.ping().await?;
    }
    Ok(ok())
}

/// Route hệ thống kèm đặc tả, chưa gắn state.
pub fn api() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(health)).routes(routes!(ready))
}

/// Đặc tả đã dựng sẵn: tính một lần, phục vụ nhiều lần.
static PUBLIC_SPEC: LazyLock<Result<String, String>> =
    LazyLock::new(|| crate::public_openapi_json().map_err(|e| e.to_string()));
static FULL_SPEC: LazyLock<Result<String, String>> = LazyLock::new(|| crate::openapi_json().map_err(|e| e.to_string()));

fn spec_response(spec: &'static Result<String, String>) -> ApiResult<impl IntoResponse> {
    match spec {
        Ok(s) => Ok(([(header::CONTENT_TYPE, "application/json")], s.as_str())),
        Err(e) => Err(kaori_core::Problem::internal_msg(format!("openapi.build_failed: {e}")).into()),
    }
}

/// Đặc tả công khai (BASE mục 9.2): `/auth`, `/org`, hệ thống. Không có vùng
/// quản trị nền tảng.
async fn public_openapi() -> ApiResult<impl IntoResponse> {
    spec_response(&PUBLIC_SPEC)
}

/// Đặc tả đầy đủ, kể cả `/platform`: chỉ cho nhân viên Kaori đã qua MFA.
async fn platform_openapi(_staff: kaori_auth::PlatformAuth) -> ApiResult<impl IntoResponse> {
    spec_response(&FULL_SPEC)
}

/// Một quyền trong danh mục.
#[derive(Serialize, utoipa::ToSchema)]
struct PermissionView {
    /// `org` cho quyền của nền, tên module cho quyền của module.
    module: &'static str,
    code: &'static str,
    title: &'static str,
    roles: Vec<kaori_auth::Role>,
    /// Vai của người gọi ở pháp nhân đang làm việc có quyền này.
    granted: bool,
}

/// Danh mục quyền của nền và của các module, kèm quyền nào vai của người gọi
/// đang có (trang phân quyền, menu theo quyền).
#[utoipa::path(
    get,
    path = "/org/permissions",
    operation_id = "org_list_permissions",
    tag = "org",
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = kaori_http::openapi::Envelope<Vec<PermissionView>>)),
)]
async fn list_permissions(auth: kaori_auth::Auth) -> ApiResult<kaori_http::Data> {
    let core = kaori_admin::org::PERMISSIONS.iter().map(|p| ("org", *p));
    let modules = crate::modules::registry().map(|r| r.permissions()).unwrap_or_default();
    let view: Vec<PermissionView> = core
        .chain(modules)
        .map(|(module, p)| PermissionView {
            module,
            code: p.permission.code,
            title: p.title,
            roles: p.permission.roles.to_vec(),
            granted: p.permission.allows(auth.role()),
        })
        .collect();
    Ok(kaori_http::data(view))
}

/// Route nghiệp vụ của chính tiến trình (danh mục quyền), chưa gắn state.
pub fn org_api() -> OpenApiRouter<kaori_module::ModuleState> {
    OpenApiRouter::new().routes(routes!(list_permissions))
}

/// Mọi route nghiệp vụ nằm dưới [`crate::API_PREFIX`]; `/health`, `/ready` ở gốc.
pub fn router(state: AppState) -> Router {
    let auth = state.auth.clone();
    let admin = state.admin.clone();
    let module_services = state.module_services.clone();
    let (system, _) = api().split_for_parts();
    let mut business = Router::new().route("/openapi.json", get(public_openapi));
    if let Some(svc) = auth {
        business = business.merge(kaori_auth::router(svc));
    }
    if let Some(a) = admin {
        business = business
            .merge(
                Router::new()
                    .route("/platform/openapi.json", get(platform_openapi))
                    .with_state(a.clone()),
            )
            .merge(kaori_admin::router(a.clone()));
        // Module nghiệp vụ (BASE B5): state không có `AdminGrant`; lớp chống gửi
        // trùng cầm quyền đó thay cho module.
        let state = kaori_module::ModuleState::new(&a.db, a.auth.verifier());
        let (org, _) = org_api().split_for_parts();
        business = business.merge(
            org.with_state(state.clone())
                .layer(axum::middleware::map_response(kaori_http::no_store)),
        );
        if let Ok(reg) = crate::modules::registry() {
            let idem = kaori_auth::Idempotency::new(a.db.clone(), a.grant.clone(), a.auth.verifier());
            business = business.merge(reg.router(state.with_services(module_services), idem));
        }
    }
    system.with_state(state).nest(crate::API_PREFIX, business)
}
