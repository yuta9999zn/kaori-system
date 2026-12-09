//! Bộ dựng module (BASE B5).
//!
//! Một module nghiệp vụ là một crate trong `backend/modules/<tên>/` cài trait
//! [`Module`]. `kaori-server` liệt kê các module trong sổ đăng ký
//! ([`Registry`]); sổ ráp route, đặc tả, danh mục quyền và migration của chúng
//! vào tiến trình. Những gì module TỰ CÓ mà người viết không phải nhớ (tiêu chí
//! N3):
//!
//! - **Cách ly tenant.** [`ModuleState`] chỉ có `Db` dạng `tenant_only` (không
//!   có kho quản trị) và bộ kiểm token: handler chỉ mở được `TenantTx`, RLS lọc
//!   theo phạm vi pháp nhân. Bảng của module phải có RLS đúng mẫu; testkit kiểm
//!   trên Postgres, và kiểm mã nguồn không tự đặt biến phạm vi của phiên.
//! - **Chống gửi trùng (K-13).** Sổ gắn lớp `Idempotency` lên mọi route của
//!   module; đặc tả ghi header `Idempotency-Key`.
//! - **Lỗi RFC 7807, log có `tenant_id`, header bảo mật.** Lớp cửa vào của
//!   `kaori-http` và bộ trích `Auth`.
//! - **Đặc tả OpenAPI, kiểu TypeScript.** Route chỉ thêm được qua
//!   [`ModuleRoutes::routes`] với `utoipa_axum::routes!`, nên không có route nào
//!   nằm ngoài đặc tả.
//! - **Nhật ký kiểm toán (K-6).** `auth.audit(...)` ghi trong cùng giao dịch;
//!   kiểm thử sinh sẵn của module kiểm có dòng nhật ký.
//!
//! Quy ước, sổ đăng ký kiểm lúc khởi động ([`Registry::new`]): tên module
//! `[a-z][a-z0-9]{1,30}`, không trùng tên của nền, là đoạn đường dẫn
//! `/api/v1/<tên>/…`, thẻ OpenAPI, tiền tố quyền `<tên>.`, tiền tố bảng `<tên>_`
//! và tiền tố lược đồ `<Tên>`; `operationId` bắt đầu bằng `<tên>_`; route nào
//! cũng đòi `bearer`; migration một chiều, đánh số `YYYYMMDDhhmmss`.

pub mod scan;
#[cfg(feature = "testkit")]
pub mod testkit;

use std::any::{Any, TypeId};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use axum::extract::FromRef;
use axum::Router;
use kaori_auth::{AuthVerifier, Idempotency, PermissionDoc};
use kaori_core::Problem;
use kaori_db::Db;
use utoipa::openapi::OpenApi;
use utoipa_axum::router::OpenApiRouter;

/// Thân request tối đa của route module (POST còn bị lớp chống gửi trùng cắt ở 1 MiB).
pub const MAX_BODY: usize = 256 * 1024;

/// State mà route của module nhận. Chỉ dựng bằng [`ModuleState::new`]:
///
/// - `Db` là bản [`Db::tenant_only`], không có kho quản trị: mọi đường xuyên
///   tenant trong `kaori-db` (giao dịch quản trị, `PgQueue`) đều trả lỗi.
/// - Chỉ có bộ kiểm token (`AuthVerifier`), không có `AuthService` (dịch vụ
///   này cầm quyền quản trị để đọc phiên, đổi pháp nhân).
/// - Dịch vụ đã cấu hình lúc khởi động ([`Services`]), **theo từng module**:
///   sổ đăng ký trao cho route của module nào chỉ dịch vụ của module đó, và
///   chỉ kiểu mà module đã khai ([`Module::service_types`]).
#[derive(Clone)]
pub struct ModuleState {
    db: Db,
    verifier: AuthVerifier,
    services: Services,
    /// Module đang phục vụ; `None` ở route của nền dùng chung state này.
    module: Option<&'static str>,
}

impl ModuleState {
    pub fn new(db: &Db, verifier: AuthVerifier) -> Self {
        ModuleState {
            db: db.tenant_only(),
            verifier,
            services: Services::default(),
            module: None,
        }
    }

    /// Gắn các dịch vụ `kaori-server` dựng từ cấu hình lúc khởi động.
    pub fn with_services(mut self, services: Services) -> Self {
        self.services = services;
        self
    }

    fn scoped(mut self, module: &'static str) -> Self {
        self.module = Some(module);
        self
    }

    /// Kho kết nối chỉ mở được `TenantTx` (`db().tenant(auth.tenant())`).
    pub fn db(&self) -> &Db {
        &self.db
    }

    /// Dịch vụ kiểu `T` của module đang phục vụ; `None` khi tính năng dùng nó đang tắt.
    pub fn service<T: ModuleService>(&self) -> Option<T> {
        self.services.get::<T>(self.module?)
    }
}

mod sealed {
    pub trait Sealed {}
}

/// Kiểu trao được cho module qua [`Services`]: bộ nối đã dựng của một cổng
/// trong `kaori-infra`. Bí mật, kho kết nối đầy đủ, quyền quản trị không bao giờ
/// là `ModuleService` (K-18, PLAN-RIVALS D35): module nhận thứ đã dựng, không
/// nhận thứ để tự dựng. Trait niêm phong: chỉ crate này cài, mỗi cổng một dòng
/// dưới đây, nên thêm cổng mới là một thay đổi được rà ở PR.
///
/// Bộ nối của cổng được phép thì trao được:
///
/// ```
/// use std::sync::Arc;
/// let w: kaori_infra::weather::Weather = Arc::new(kaori_infra::weather::Fixed::default());
/// let _ = kaori_module::Services::builder().insert("rivals", w);
/// ```
///
/// Trao kho bí mật cho module không biên dịch được (thiếu `ModuleService`):
///
/// ```compile_fail,E0277
/// use std::sync::Arc;
/// let store: Arc<dyn kaori_infra::SecretStore> = Arc::new(kaori_infra::MemorySecrets::default());
/// let _ = kaori_module::Services::builder().insert("rivals", store);
/// ```
pub trait ModuleService: Any + Clone + Send + Sync + sealed::Sealed {}

/// Nguồn thời tiết (`rivals`, PLAN-RIVALS D29).
impl sealed::Sealed for kaori_infra::weather::Weather {}
impl ModuleService for kaori_infra::weather::Weather {}

/// Dịch vụ của module, theo (tên module, kiểu): thường là `Arc<dyn Cổng>` của
/// một cổng trong `kaori-infra`, ví dụ nguồn thời tiết. Dựng một lần lúc khởi
/// động bằng [`Services::builder`], kiểm bằng [`Registry::check_services`];
/// sau đó chỉ đọc.
#[derive(Clone, Default)]
pub struct Services(Arc<ServiceMap>);

/// (tên module, kiểu) → dịch vụ.
type ServiceMap = HashMap<(&'static str, TypeId), Arc<dyn Any + Send + Sync>>;

impl Services {
    pub fn builder() -> ServicesBuilder {
        ServicesBuilder(HashMap::new())
    }

    fn get<T: ModuleService>(&self, module: &'static str) -> Option<T> {
        self.0
            .get(&(module, TypeId::of::<T>()))
            .and_then(|v| v.downcast_ref::<T>())
            .cloned()
    }
}

/// Bộ dựng [`Services`].
pub struct ServicesBuilder(ServiceMap);

impl ServicesBuilder {
    /// Thêm dịch vụ cho `module`. Chỉ nhận [`ModuleService`] (bộ nối đã dựng,
    /// không bao giờ bí mật hay quyền của nền); đăng ký trùng là lỗi lắp ráp,
    /// không ghi đè lặng lẽ. Kiểu phải nằm trong [`Module::service_types`] của
    /// module, kiểm ở [`Registry::check_services`].
    pub fn insert<T: ModuleService>(mut self, module: &'static str, value: T) -> Result<Self, Problem> {
        let id = TypeId::of::<T>();
        if self.0.insert((module, id), Arc::new(value)).is_some() {
            return Err(Problem::internal_msg(format!(
                "dịch vụ `{}` của module `{module}` đăng ký hai lần",
                std::any::type_name::<T>()
            )));
        }
        Ok(self)
    }

    pub fn build(self) -> Services {
        Services(Arc::new(self.0))
    }
}

impl FromRef<ModuleState> for AuthVerifier {
    fn from_ref(s: &ModuleState) -> Self {
        s.verifier.clone()
    }
}

/// Route của một module. Chỉ thêm được bằng [`ModuleRoutes::routes`] với
/// `utoipa_axum::routes!(..)`: không có `.route`, `.fallback`, `.nest`,
/// `.layer`, nên route nào cũng nằm trong đặc tả, đường dẫn của router đúng
/// bằng đường dẫn trong đặc tả, và module không chiếm được fallback của
/// `/api/v1`.
pub struct ModuleRoutes(OpenApiRouter<ModuleState>);

impl ModuleRoutes {
    pub fn new() -> Self {
        ModuleRoutes(OpenApiRouter::new())
    }

    pub fn routes(self, r: utoipa_axum::router::UtoipaMethodRouter<ModuleState>) -> Self {
        ModuleRoutes(self.0.routes(r))
    }

    fn into_openapi(self) -> OpenApi {
        self.0.into_openapi()
    }

    fn into_router(self) -> Router<ModuleState> {
        self.0.split_for_parts().0
    }
}

impl Default for ModuleRoutes {
    fn default() -> Self {
        Self::new()
    }
}

/// Một module nghiệp vụ.
pub trait Module: Send + Sync + 'static {
    /// Tên ngắn `[a-z][a-z0-9]{1,30}`: đoạn đường dẫn, thẻ OpenAPI, tiền tố quyền,
    /// tiền tố bảng (`<tên>_`) và tiền tố lược đồ OpenAPI (`<Tên>…`).
    fn name(&self) -> &'static str;
    /// Tên tiếng Việt, hiện ở đặc tả và trang phân quyền.
    fn title(&self) -> &'static str;
    /// Quyền của module; mã dạng `<tên>.việc`.
    fn permissions(&self) -> &'static [PermissionDoc];
    /// Migration của module: `sqlx::migrate!("./migrations")`.
    fn migrations(&self) -> &'static sqlx::migrate::Migrator;
    /// Route kèm đặc tả, đường dẫn bắt đầu bằng `/<tên>`.
    fn api(&self) -> ModuleRoutes;
    /// Khoá cấp đầu module ghi vào `details` của nhật ký kiểm toán, ngoài các
    /// khoá của nền (`kaori_db::audit::CORE_DETAIL_KEYS`). Khoá chưa khai thì
    /// ghi nhật ký bị từ chối (B6-SEC-22): không đưa dữ liệu cá nhân vào nhật ký.
    fn audit_detail_keys(&self) -> &'static [&'static str] {
        &[]
    }
    /// Kiểu dịch vụ module nhận qua [`ModuleState::service`] (ví dụ
    /// `TypeId::of::<kaori_infra::weather::Weather>()`). Dịch vụ không khai thì
    /// [`Registry::check_services`] từ chối lúc khởi động.
    fn service_types(&self) -> Vec<TypeId> {
        Vec::new()
    }
}

/// Tên dành cho nền; module không được trùng. Gồm vùng đường dẫn của nền và
/// tiền tố bảng của nền (module `user` sẽ có tiền tố bảng `user_`, trùng
/// `user_enterprise_grants`).
const RESERVED: [&str; 22] = [
    "auth",
    "org",
    "platform",
    "permissions",
    "openapi",
    "health",
    "ready",
    "kaori",
    "admin",
    "user",
    "users",
    "audit",
    "job",
    "event",
    "policy",
    "idempotency",
    "workspace",
    "workspaces",
    "enterprise",
    "enterprises",
    "department",
    "branch",
];

/// `sample` → `Sample`: tiền tố bắt buộc của lược đồ OpenAPI của module.
fn pascal(name: &str) -> String {
    let mut c = name.chars();
    c.next()
        .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
        .unwrap_or_default()
}

/// Lược đồ dùng chung của nền mà module được tham chiếu (phong bì của `kaori-http`).
fn shared_schema(name: &str) -> bool {
    matches!(name, "Meta" | "PageMeta" | "Problem")
}

/// Sổ đăng ký module, đã kiểm quy ước.
pub struct Registry {
    modules: Vec<Box<dyn Module>>,
}

impl Registry {
    /// Kiểm quy ước của mọi module; sai thì trả lỗi `internal`, nguyên nhân nêu
    /// module và lý do (tiến trình không khởi động, kiểm thử của `kaori-server` đỏ).
    pub fn new(modules: Vec<Box<dyn Module>>) -> Result<Self, Problem> {
        let name_re = regex::Regex::new(r"^[a-z][a-z0-9]{1,30}$").map_err(Problem::internal)?;
        let detail_key_re = regex::Regex::new(r"^[a-z][a-z0-9_]{0,40}$").map_err(Problem::internal)?;
        let mut names = HashSet::new();
        let mut codes = HashSet::new();
        let mut ops = HashSet::new();
        let mut schemas = HashSet::new();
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
            for k in m.audit_detail_keys() {
                if !detail_key_re.is_match(k) {
                    return Err(bad(format!("khoá kiểm toán `{k}` phải dạng [a-z][a-z0-9_]{{0,40}}")));
                }
                if kaori_db::audit::detail_key_forbidden(k) {
                    return Err(bad(format!(
                        "khoá kiểm toán `{k}` gợi ý dữ liệu cá nhân hay văn bản tự do (K-5)"
                    )));
                }
            }
            for v in m.migrations().iter() {
                if v.version < kaori_db::MODULE_MIGRATION_MIN {
                    return Err(bad(format!("migration {} phải đánh số YYYYMMDDhhmmss", v.version)));
                }
                if !matches!(v.migration_type, sqlx::migrate::MigrationType::Simple) {
                    return Err(bad(format!(
                        "migration {} dạng up/down: chỉ dùng migration một chiều (sửa sai bằng migration mới)",
                        v.version
                    )));
                }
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
                    // Mọi yêu cầu bảo mật phải là `bearer`; `security(())` (cho phép ẩn danh) bị từ chối.
                    let sec = serde_json::to_value(&op.security).unwrap_or_default();
                    let all_bearer = sec
                        .as_array()
                        .is_some_and(|a| !a.is_empty() && a.iter().all(|r| r.get("bearer").is_some()));
                    if !all_bearer {
                        return Err(bad(format!(
                            "`{path}`: route của module phải đòi đăng nhập (`security` bearer)"
                        )));
                    }
                }
            }
            // Lược đồ: tiền tố `<Tên>` (hoặc phong bì của lược đồ đó: `Envelope_`,
            // `Envelope_Vec_` cho danh sách không phân trang, `Paged_`), không trùng
            // module khác. `OpenApi::merge` giữ lược đồ có trước và lặng lẽ bỏ lược
            // đồ trùng tên đến sau.
            let prefix = pascal(name);
            let comps: Vec<String> = api
                .components
                .as_ref()
                .map(|c| c.schemas.keys().cloned().collect())
                .unwrap_or_default();
            for s in comps {
                let inner = s
                    .strip_prefix("Envelope_Vec_")
                    .or_else(|| s.strip_prefix("Envelope_"))
                    .or_else(|| s.strip_prefix("Paged_"))
                    .unwrap_or(&s);
                if shared_schema(inner) {
                    continue;
                }
                if !inner.starts_with(&prefix) {
                    return Err(bad(format!("lược đồ `{s}` phải bắt đầu bằng `{prefix}`")));
                }
                if !schemas.insert(s.clone()) {
                    return Err(bad(format!("lược đồ `{s}` trùng với module khác")));
                }
            }
        }
        for m in &modules {
            kaori_db::audit::register_detail_keys(m.audit_detail_keys());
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
        let mut api = ModuleRoutes::new().into_openapi();
        for m in &self.modules {
            api.merge(m.api().into_openapi());
        }
        kaori_auth::idempotency::document(&mut api);
        api
    }

    /// Mỗi dịch vụ phải thuộc một module đã đăng ký và có kiểu module đó đã
    /// khai ([`Module::service_types`]). Sai là lỗi lắp ráp: tiến trình không khởi động.
    pub fn check_services(&self, services: &Services) -> Result<(), Problem> {
        for (module, ty) in services.0.keys() {
            let declared = self
                .modules
                .iter()
                .find(|m| m.name() == *module)
                .is_some_and(|m| m.service_types().contains(ty));
            if !declared {
                return Err(Problem::internal_msg(format!(
                    "module `{module}` không khai dịch vụ được trao (Module::service_types)"
                )));
            }
        }
        Ok(())
    }

    /// Route của các module, đã gắn state, giới hạn thân request, lớp chống gửi
    /// trùng (K-13) và `Cache-Control: no-store`.
    pub fn router(&self, state: ModuleState, idem: Idempotency) -> Router {
        let mut router = Router::new();
        for m in &self.modules {
            router = router.merge(m.api().into_router().with_state(state.clone().scoped(m.name())));
        }
        router
            .layer(axum::extract::DefaultBodyLimit::max(MAX_BODY))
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

#[cfg(test)]
mod tests {
    use super::*;

    trait Greeter: Send + Sync {
        fn hello(&self) -> &'static str;
    }
    struct Vi;
    impl Greeter for Vi {
        fn hello(&self) -> &'static str {
            "xin chào"
        }
    }

    fn ok<T>(r: Result<T, Problem>) -> T {
        r.unwrap_or_else(|p| panic!("{:?}", p.source_chain()))
    }

    impl sealed::Sealed for Arc<dyn Greeter> {}
    impl ModuleService for Arc<dyn Greeter> {}

    #[test]
    fn a_service_belongs_to_one_module_and_is_found_by_its_type() {
        let s = ok(Services::builder().insert::<Arc<dyn Greeter>>("rivals", Arc::new(Vi))).build();
        assert_eq!(s.get::<Arc<dyn Greeter>>("rivals").map(|g| g.hello()), Some("xin chào"));
        assert!(
            s.get::<Arc<dyn Greeter>>("sample").is_none(),
            "module khác không lấy được"
        );
        assert!(s.get::<kaori_infra::weather::Weather>("rivals").is_none());
    }

    #[test]
    fn registering_the_same_service_twice_is_an_assembly_error() {
        let b = ok(Services::builder().insert::<Arc<dyn Greeter>>("rivals", Arc::new(Vi)));
        assert!(b.insert::<Arc<dyn Greeter>>("rivals", Arc::new(Vi)).is_err());
    }
}
