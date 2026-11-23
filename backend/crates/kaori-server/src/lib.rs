//! Tiến trình backend Kaori.

pub mod routes;

/// Lớp HTTP dùng chung, nay ở crate `kaori-http` để module dùng được mà không phụ thuộc tiến trình.
pub use kaori_http as http;

use axum::Router;

pub use routes::AppState;

use utoipa::openapi::tag::TagBuilder;
use utoipa::openapi::{InfoBuilder, OpenApi};

/// Ứng dụng hoàn chỉnh: các route kèm lớp cửa vào.
pub fn app(cfg: http::HttpConfig, state: AppState) -> Router {
    http::wrap(routes::router(state), cfg)
}

/// Đặc tả OpenAPI của toàn bộ API, kể cả route mà tiến trình này chưa bật
/// (thiếu cơ sở dữ liệu hay bí mật): đặc tả là hợp đồng, không phải trạng thái.
pub fn openapi() -> OpenApi {
    let mut api = routes::api().into_openapi();
    api.merge(kaori_auth::openapi());
    api.merge(kaori_admin::openapi());
    api.info = InfoBuilder::new()
        .title("Kaori API")
        .version(env!("CARGO_PKG_VERSION"))
        .description(Some(
            "Phản hồi thành công: `{ data, meta }`. Lỗi: RFC 7807 (`application/problem+json`), \
             giao diện đọc `code`. Danh sách phân trang theo con trỏ `?cursor=&limit=`. \
             POST nghiệp vụ cần header `Idempotency-Key`.",
        ))
        .build();
    api.tags = Some(
        [
            ("system", "Sống, sẵn sàng"),
            ("auth", "Đăng nhập, phiên, MFA, sự đồng ý"),
            ("platform", "Quản trị nền tảng cho nhân viên Kaori"),
            ("org", "Quản lý người dùng của doanh nghiệp"),
        ]
        .into_iter()
        .map(|(name, d)| TagBuilder::new().name(name).description(Some(d)).build())
        .collect(),
    );
    http::openapi::finish(&mut api);
    api
}

/// [`openapi`] dạng JSON có thụt lề, kết thúc bằng xuống dòng: đúng nội dung
/// tệp `docs/api-specs/kaori.openapi.json`.
pub fn openapi_json() -> Result<String, serde_json::Error> {
    let mut s = openapi().to_pretty_json()?;
    s.push('\n');
    Ok(s)
}
