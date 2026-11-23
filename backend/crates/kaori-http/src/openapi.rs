//! Đặc tả OpenAPI dùng chung (BASE mục 9, B4b).
//!
//! Handler mô tả route bằng `#[utoipa::path]` và được đăng ký qua
//! `utoipa_axum::router::OpenApiRouter` với `routes!`, nên không route nào
//! đăng ký được mà thiếu mô tả. Phản hồi thành công khai bằng [`Envelope`] hoặc
//! [`Paged`]. Lỗi không cần khai ở từng route: [`finish`] gắn phản hồi
//! `default` kiểu `Problem` (RFC 7807) cho mọi thao tác.
//!
//! Mô tả vẫn có thể lệch mã, ví dụ handler trả một kiểu khác kiểu đã khai.
//! Kiểm thử bắt lệch bằng [`crate::contract`]: mọi phản hồi thật trong kiểm thử
//! được so với đặc tả.

use chrono::{DateTime, Utc};
use kaori_core::ProblemBody;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::{ContentBuilder, OpenApi, Ref, ResponseBuilder};
use utoipa::ToSchema;

use crate::PROBLEM_CONTENT_TYPE;

/// Tên lược đồ xác thực: `security(("bearer" = []))` trong `#[utoipa::path]`.
pub const BEARER: &str = "bearer";

/// `meta` của một phản hồi thành công.
#[derive(ToSchema)]
pub struct Meta {
    pub request_id: String,
    pub trace_id: String,
    pub server_time: DateTime<Utc>,
}

/// `meta` của một trang danh sách.
#[derive(ToSchema)]
pub struct PageMeta {
    pub request_id: String,
    pub trace_id: String,
    pub server_time: DateTime<Utc>,
    /// Gửi lại ở `?cursor=` để lấy trang sau; null khi đã hết.
    pub next_cursor: Option<String>,
    pub limit: u32,
}

// Handler khai `body = Envelope<Kiểu>` trong `#[utoipa::path]`.
/// Phản hồi thành công: dữ liệu ở `data`, thông tin request ở `meta`.
#[derive(ToSchema)]
pub struct Envelope<T> {
    pub data: T,
    pub meta: Meta,
}

// Handler khai `body = Paged<Kiểu>`.
/// Một trang danh sách: các dòng ở `data`, con trỏ trang sau ở `meta.next_cursor`.
#[derive(ToSchema)]
pub struct Paged<T> {
    pub data: Vec<T>,
    pub meta: PageMeta,
}

/// Hoàn tất một đặc tả: lược đồ `Problem`, phản hồi lỗi `default` cho mọi
/// thao tác, lược đồ xác thực bearer (JWT).
pub fn finish(api: &mut OpenApi) {
    let components = api.components.get_or_insert_with(Default::default);
    let mut schemas = vec![(
        ProblemBody::name().into_owned(),
        <ProblemBody as utoipa::PartialSchema>::schema(),
    )];
    <ProblemBody as ToSchema>::schemas(&mut schemas);
    components.schemas.extend(schemas);
    components.add_security_scheme(
        BEARER,
        SecurityScheme::Http(
            HttpBuilder::new()
                .scheme(HttpAuthScheme::Bearer)
                .bearer_format("JWT")
                .build(),
        ),
    );
    let problem = ResponseBuilder::new()
        .description("Lỗi theo RFC 7807. Giao diện đọc `code` để hiển thị.")
        .content(
            PROBLEM_CONTENT_TYPE,
            ContentBuilder::new()
                .schema(Some(Ref::from_schema_name(ProblemBody::name())))
                .build(),
        )
        .build();
    for item in api.paths.paths.values_mut() {
        let ops = [
            &mut item.get,
            &mut item.post,
            &mut item.put,
            &mut item.patch,
            &mut item.delete,
        ];
        for op in ops.into_iter().flatten() {
            op.responses
                .responses
                .entry("default".into())
                .or_insert_with(|| problem.clone().into());
        }
    }
}
