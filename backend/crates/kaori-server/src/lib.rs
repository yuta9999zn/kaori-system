//! Tiến trình backend Kaori.

pub mod modules;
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

/// Tiền tố của mọi route nghiệp vụ (trang API: đường dẫn gốc `/api/v1`).
/// `/health`, `/ready` nằm ngoài tiền tố: chúng dành cho bộ điều phối.
pub const API_PREFIX: &str = "/api/v1";

/// Tiền tố của vùng quản trị nền tảng; đặc tả công khai không mô tả vùng này.
pub const PLATFORM_PREFIX: &str = "/api/v1/platform";

/// Đặc tả OpenAPI của toàn bộ API, kể cả route mà tiến trình này chưa bật
/// (thiếu cơ sở dữ liệu hay bí mật): đặc tả là hợp đồng, không phải trạng thái.
/// Bản đầy đủ: sinh vào repo và phục vụ cho nhân viên Kaori; bản công khai là
/// [`public_openapi_json`].
pub fn openapi() -> OpenApi {
    let mut api = routes::api().into_openapi();
    let mut business = kaori_auth::openapi();
    business.merge(kaori_admin::openapi());
    business.merge(routes::org_api().into_openapi());
    let module_tags = match modules::registry() {
        Ok(reg) => {
            business.merge(reg.openapi());
            reg.tags()
        }
        // `main` không khởi động khi sổ sai; kiểm thử `the_module_registry_is_valid` canh ở CI.
        Err(_) => Vec::new(),
    };
    let paths = std::mem::take(&mut business.paths.paths);
    business.paths.paths = paths
        .into_iter()
        .map(|(path, item)| (format!("{API_PREFIX}{path}"), item))
        .collect();
    api.merge(business);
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
        .chain(module_tags)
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

/// Đặc tả công khai (`GET /api/v1/openapi.json`): bỏ vùng quản trị nền tảng
/// và các lược đồ chỉ vùng đó dùng, để người ngoài không đọc được bề mặt quản
/// trị. Bản đầy đủ chỉ phục vụ cho nhân viên Kaori đã đăng nhập.
pub fn public_openapi_json() -> Result<String, serde_json::Error> {
    let mut spec = serde_json::to_value(openapi())?;
    if let Some(paths) = spec["paths"].as_object_mut() {
        paths.retain(|p, _| !p.starts_with(PLATFORM_PREFIX));
    }
    if let Some(tags) = spec["tags"].as_array_mut() {
        tags.retain(|t| t["name"] != "platform");
    }
    // Lược đồ còn dùng: tham chiếu từ ngoài `components`, rồi lan theo chính các lược đồ đó.
    let mut outside = spec.clone();
    if let Some(c) = outside["components"].as_object_mut() {
        c.remove("schemas");
    }
    let mut keep = std::collections::BTreeSet::new();
    let mut todo = schema_refs(&outside);
    while let Some(name) = todo.pop() {
        if keep.insert(name.clone()) {
            todo.extend(schema_refs(&spec["components"]["schemas"][&name]));
        }
    }
    if let Some(schemas) = spec["components"]["schemas"].as_object_mut() {
        schemas.retain(|name, _| keep.contains(name));
    }
    let mut s = serde_json::to_string_pretty(&spec)?;
    s.push('\n');
    Ok(s)
}

/// Tên các lược đồ được `$ref` tới trong một giá trị JSON.
fn schema_refs(v: &serde_json::Value) -> Vec<String> {
    let mut out = vec![];
    let mut stack = vec![v];
    while let Some(v) = stack.pop() {
        match v {
            serde_json::Value::Object(o) => {
                if let Some(r) = o.get("$ref").and_then(|r| r.as_str()) {
                    if let Some(name) = r.strip_prefix("#/components/schemas/") {
                        out.push(name.to_string());
                    }
                }
                stack.extend(o.values());
            }
            serde_json::Value::Array(a) => stack.extend(a.iter()),
            _ => {}
        }
    }
    out
}
