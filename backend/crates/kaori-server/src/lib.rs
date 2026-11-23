//! Tiến trình backend Kaori.

pub mod routes;

/// Lớp HTTP dùng chung, nay ở crate `kaori-http` để module dùng được mà không phụ thuộc tiến trình.
pub use kaori_http as http;

use axum::Router;

pub use routes::AppState;

/// Ứng dụng hoàn chỉnh: các route kèm lớp cửa vào.
pub fn app(cfg: http::HttpConfig, state: AppState) -> Router {
    http::wrap(routes::router(state), cfg)
}
