//! Tiến trình backend Kaori.

pub mod http;
pub mod routes;

use axum::Router;

pub use routes::AppState;

/// Ứng dụng hoàn chỉnh: các route kèm lớp cửa vào.
pub fn app(cfg: http::HttpConfig, state: AppState) -> Router {
    http::wrap(routes::router(state), cfg)
}
