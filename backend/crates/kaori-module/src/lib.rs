//! Bộ dựng module (BASE B5).
//!
//! Một module nghiệp vụ là một crate trong `backend/modules/<tên>/` cài trait
//! [`Module`]. `kaori-server` liệt kê các module trong sổ đăng ký
//! ([`Registry`]); sổ ráp route, đặc tả, danh mục quyền và migration của chúng
//! vào tiến trình. Những gì module TỰ CÓ mà người viết không phải nhớ (tiêu chí
//! N3):
//!
//! - **Cách ly tenant.** State của module ([`ModuleState`]) chỉ có `Db`, không
//!   có `AdminGrant`: handler chỉ mở được `TenantTx`, RLS lọc theo phạm vi pháp
//!   nhân của người gọi. Bảng của module phải có RLS (testkit kiểm trên Postgres).
//! - **Chống gửi trùng (K-13).** Sổ đăng ký gắn lớp `Idempotency` lên mọi route
//!   của module; đặc tả ghi header `Idempotency-Key`.
//! - **Lỗi RFC 7807, log có `tenant_id`, header bảo mật.** Lớp cửa vào của
//!   `kaori-http` và bộ trích `Auth`.
//! - **Đặc tả OpenAPI, kiểu TypeScript.** Route khai bằng `utoipa_axum::routes!`
//!   nên không có route nào nằm ngoài đặc tả; đặc tả sinh vào repo cùng kiểu
//!   TypeScript.
//! - **Nhật ký kiểm toán (K-6).** `auth.audit(...)` ghi trong cùng giao dịch;
//!   kiểm thử sinh sẵn của module kiểm có dòng nhật ký.
//!
//! Quy ước tên, sổ đăng ký kiểm lúc khởi động ([`Registry::new`]): tên module
//! `[a-z][a-z0-9]*` là đoạn đường dẫn `/api/v1/<tên>/…`, thẻ OpenAPI, tiền tố
//! quyền `<tên>.` và tiền tố bảng `<tên>_`; `operationId` bắt đầu bằng `<tên>_`;
//! migration đánh số `YYYYMMDDhhmmss`.

#[cfg(feature = "testkit")]
pub mod testkit;

use std::collections::HashSet;

use axum::extract::FromRef;
use axum::Router;
use kaori_auth::{AuthService, AuthVerifier, Idempotency, PermissionDoc};
use kaori_core::Problem;
use kaori_db::Db;
use utoipa::openapi::OpenApi;
use utoipa_axum::router::OpenApiRouter;

/// State mà route của module nhận. KHÔNG có `AdminGrant`: module không mở
/// được giao dịch xuyên tenant.
#[derive(Clone)]
pub struct ModuleState {
    pub db: Db,
    pub auth: AuthService,
}

impl FromRef<ModuleState> for AuthVerifier {
    fn from_ref(s: &ModuleState) -> Self {
        s.auth.verifier()
    }
}

impl FromRef<ModuleState> for AuthService {
    fn from_ref(s: &ModuleState) -> Self {
        s.auth.clone()
    }
}

/// Một module nghiệp vụ.
pub trait Module: Send + Sync + 'static {
    /// Tên ngắn `[a-z][a-z0-9]*`: đoạn đường dẫn, thẻ OpenAPI, tiền tố quyền và bảng.
    fn name(&self) -> &'static str;
    /// Tên tiếng Việt, hiện ở đặc tả và trang phân quyền.
    fn title(&self) -> &'static str;
    /// Quyền của module; mã dạng `<tên>.việc`.
    fn permissions(&self) -> &'static [PermissionDoc];
    /// Migration của module: `sqlx::migrate!("./migrations")`.
    fn migrations(&self) -> &'static sqlx::migrate::Migrator;
    /// Route kèm đặc tả, đường dẫn bắt đầu bằng `/<tên>`, chưa gắn state.
    fn api(&self) -> OpenApiRouter<ModuleState>;
}

/// Tên dành cho nền; module không được trùng.
const RESERVED: [&str; 8] = [
    "auth",
    "org",
    "platform",
    "permissions",
    "openapi",
    "health",
    "ready",
    "kaori",
];

/// Sổ đăng ký module, đã kiểm quy ước.
pub struct Registry {
    modules: Vec<Box<dyn Module>>,
}

impl Registry {
    /// Kiểm quy ước của mọi module; sai thì trả lỗi `internal` nêu module và
    /// lý do (tiến trình không khởi động, kiểm thử của `kaori-server` đỏ).
    pub fn new(modules: Vec<Box<dyn Module>>) -> Result<Self, Problem> {
        let name_re = regex::Regex::new(r"^[a-z][a-z0-9]{1,30}$").map_err(Problem::internal)?;
        let mut names = HashSet::new();
        let mut codes = HashSet::new();
        let mut ops = HashSet::new();
        for m in &modules {
            let name = m.name();
            let bad = |why: String| Problem::internal_msg(format!("module `{name}`: {why}"));
            if !name_re.is_match(name) || RESERVED.contains(&name) {
                return Err(bad(
                    "tên phải dạng [a-z][a-z0-9]{1,30} và không trùng tên của nền".into()
                ));
            }
            if !names.insert(name) {
                return Err(bad("đăng ký hai lần".into()));
            }
            for p in m.permissions() {
                let code = p.permission.code;
                if !code.starts_with(&format!("{name}.")) {
                    return Err(bad(format!("quyền `{code}` phải bắt đầu bằng `{name}.`")));
                }
                if !codes.insert(code) {
                    return Err(bad(format!("quyền `{code}` khai hai lần")));
                }
                if p.permission.roles.is_empty() || p.title.trim().is_empty() {
                    return Err(bad(format!("quyền `{code}` phải có vai và tên hiển thị")));
                }
            }
            if let Some(v) = m
                .migrations()
                .iter()
                .find(|x| x.version < kaori_db::MODULE_MIGRATION_MIN)
            {
                return Err(bad(format!("migration {} phải đánh số YYYYMMDDhhmmss", v.version)));
            }
            let api = m.api().into_openapi();
            if api.paths.paths.is_empty() {
                return Err(bad("không có route nào".into()));
            }
            for (path, item) in &api.paths.paths {
                if path != &format!("/{name}") && !path.starts_with(&format!("/{name}/")) {
                    return Err(bad(format!("đường dẫn `{path}` phải bắt đầu bằng `/{name}`")));
                }
                for op in operations(item) {
                    let id = op.operation_id.clone().unwrap_or_default();
                    if !id.starts_with(&format!("{name}_")) || !ops.insert(id.clone()) {
                        return Err(bad(format!(
                            "`{path}`: operationId `{id}` phải bắt đầu bằng `{name}_` và không trùng"
                        )));
                    }
                    if op.tags.as_deref() != Some(&[name.to_string()][..]) {
                        return Err(bad(format!("`{path}`: thẻ phải đúng một thẻ `{name}`")));
                    }
                    if op.security.as_ref().is_none_or(|s| s.is_empty()) {
                        return Err(bad(format!(
                            "`{path}`: route của module phải đòi đăng nhập (`security`)"
                        )));
                    }
                }
            }
        }
        Ok(Registry { modules })
    }

    pub fn modules(&self) -> impl Iterator<Item = &dyn Module> {
        self.modules.iter().map(|m| m.as_ref())
    }

    /// Migration của các module, để ghép với migration của nền (`kaori_db::migrator`).
    pub fn migrations(&self) -> Vec<&'static sqlx::migrate::Migrator> {
        self.modules.iter().map(|m| m.migrations()).collect()
    }

    /// Mọi quyền của các module, kèm tên module.
    pub fn permissions(&self) -> Vec<(&'static str, PermissionDoc)> {
        self.modules
            .iter()
            .flat_map(|m| m.permissions().iter().map(move |p| (m.name(), *p)))
            .collect()
    }

    /// Thẻ OpenAPI của các module: (tên, tên tiếng Việt).
    pub fn tags(&self) -> Vec<(&'static str, &'static str)> {
        self.modules.iter().map(|m| (m.name(), m.title())).collect()
    }

    /// Đặc tả của các module (đường dẫn chưa có tiền tố `/api/v1`), kể cả header
    /// `Idempotency-Key` mà lớp chống gửi trùng ở [`Registry::router`] đòi.
    pub fn openapi(&self) -> OpenApi {
        let mut api = OpenApiRouter::<ModuleState>::new().into_openapi();
        for m in &self.modules {
            api.merge(m.api().into_openapi());
        }
        kaori_auth::idempotency::document(&mut api);
        api
    }

    /// Route của các module, đã gắn state, lớp chống gửi trùng (K-13) và
    /// `Cache-Control: no-store`.
    pub fn router(&self, state: ModuleState, idem: Idempotency) -> Router {
        let mut router = Router::new();
        for m in &self.modules {
            let (r, _) = m.api().split_for_parts();
            router = router.merge(r.with_state(state.clone()));
        }
        router
            .layer(axum::middleware::from_fn_with_state(
                idem,
                kaori_auth::idempotency::layer,
            ))
            .layer(axum::middleware::map_response(kaori_http::no_store))
    }
}

fn operations(item: &utoipa::openapi::PathItem) -> impl Iterator<Item = &utoipa::openapi::path::Operation> {
    [
        &item.get,
        &item.post,
        &item.put,
        &item.patch,
        &item.delete,
        &item.head,
        &item.options,
        &item.trace,
    ]
    .into_iter()
    .filter_map(|o| o.as_ref())
}
