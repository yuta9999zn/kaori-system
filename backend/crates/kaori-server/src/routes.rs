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
}

#[derive(Serialize, utoipa::ToSchema)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

fn ok() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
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
static OPENAPI_JSON: LazyLock<Result<String, String>> =
    LazyLock::new(|| crate::openapi_json().map_err(|e| e.to_string()));

/// Đặc tả OpenAPI của toàn bộ API (BASE mục 9). Công khai như mã giao diện:
/// chỉ mô tả hình dạng route, không chứa dữ liệu.
async fn openapi() -> ApiResult<impl IntoResponse> {
    match &*OPENAPI_JSON {
        Ok(spec) => Ok(([(header::CONTENT_TYPE, "application/json")], spec.as_str())),
        Err(e) => Err(kaori_core::Problem::internal_msg(format!("openapi.build_failed: {e}")).into()),
    }
}

pub fn router(state: AppState) -> Router {
    let auth = state.auth.clone();
    let admin = state.admin.clone();
    let (system, _) = api().split_for_parts();
    let mut app = system.route("/openapi.json", get(openapi)).with_state(state);
    if let Some(svc) = auth {
        app = app.merge(kaori_auth::router(svc));
    }
    if let Some(a) = admin {
        app = app.merge(kaori_admin::router(a));
    }
    app
}
