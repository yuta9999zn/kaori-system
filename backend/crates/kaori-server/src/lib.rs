//! Tiến trình backend Kaori.

pub mod http;
pub mod routes;

use axum::Router;

/// Ứng dụng hoàn chỉnh: các route kèm lớp cửa vào.
pub fn app(cfg: http::HttpConfig) -> Router {
    http::wrap(routes::router(), cfg)
}
