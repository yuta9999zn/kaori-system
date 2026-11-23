//! Route của hệ thống. Route nghiệp vụ thêm theo từng lát cắt.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use kaori_auth::AuthService;
use kaori_db::Db;
use serde::Serialize;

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

#[derive(Serialize)]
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

/// Tiến trình còn sống. Không chạm phụ thuộc nào: cơ sở dữ liệu chậm không
/// được làm bộ điều phối tưởng tiến trình đã chết và khởi động lại nó.
async fn health() -> Json<Health> {
    ok()
}

/// Tiến trình sẵn sàng nhận request: có cơ sở dữ liệu thì phải trả lời được.
/// Không sẵn sàng thì trả 503 dạng problem+json, và bộ cân bằng tải ngừng gửi
/// request cho bản này cho tới khi nó sẵn sàng lại.
async fn ready(State(state): State<AppState>) -> ApiResult<Json<Health>> {
    if let Some(db) = &state.db {
        db.ping().await?;
    }
    Ok(ok())
}

pub fn router(state: AppState) -> Router {
    let auth = state.auth.clone();
    let admin = state.admin.clone();
    let mut app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .with_state(state);
    if let Some(svc) = auth {
        app = app.merge(kaori_auth::router(svc));
    }
    if let Some(a) = admin {
        app = app.merge(kaori_admin::router(a));
    }
    app
}
