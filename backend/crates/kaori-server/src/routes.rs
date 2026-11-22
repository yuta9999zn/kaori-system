//! Route của hệ thống. Route nghiệp vụ thêm theo từng lát cắt.

use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

/// Tiến trình còn sống. Bộ cân bằng tải gọi địa chỉ này.
async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// Tiến trình sẵn sàng nhận request. Khi có lớp cơ sở dữ liệu, địa chỉ này
/// kiểm cả kết nối tới cơ sở dữ liệu; bộ cân bằng tải chỉ gửi request cho bản đã sẵn sàng.
async fn ready() -> Json<Health> {
    health().await
}

pub fn router() -> Router {
    Router::new().route("/health", get(health)).route("/ready", get(ready))
}
