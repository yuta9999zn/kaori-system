//! Bộ kiểm thử cho crate module (feature `testkit`, chỉ dùng ở `[dev-dependencies]`).
//!
//! [`TestEnv::start`] dựng một schema Postgres riêng, chạy migration của nền,
//! chụp trạng thái, rồi chạy migration của các module; gieo hai khách ở hai
//! workspace (A có thêm một pháp nhân con), rồi ráp ứng dụng gồm `/api/v1/auth`
//! và route của các module bằng ĐÚNG hàm mà `kaori-server` dùng
//! ([`Registry::router`]). Mọi request qua [`TestEnv::send`] được kiểm theo đặc
//! tả OpenAPI (B4b).
//!
//! Bất biến N3 kiểm được:
//! - [`TestEnv::check_tables`]: đối tượng module tạo trong cơ sở dữ liệu cách ly
//!   đúng mẫu, và module không đụng vào bảng, chính sách, vai của nền;
//! - [`TestEnv::check_routes`]: mọi route trong đặc tả đòi đăng nhập, module
//!   không có route ngoài đặc tả trong vùng của mình;
//! - [`check_source`]: mã nguồn module không tự đặt biến phạm vi của phiên hay
//!   viết SQL vượt RLS. Đây là lớp canh, không phải chứng minh: bảo đảm chính
//!   vẫn là `ModuleState` không có kho quản trị và chính sách RLS.
//!
//! Cần ba biến môi trường như các kiểm thử Postgres khác:
//! `KAORI_TEST_DATABASE_URL` (tài khoản chủ), `KAORI_TEST_APP_DATABASE_URL`,
//! `KAORI_TEST_ADMIN_DATABASE_URL`. Hàm dùng `panic!` khi hỏng: chỉ gọi từ kiểm thử.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use kaori_auth::crypto::SecretBox;
use kaori_auth::{AuthConfig, AuthService, ClientInfo, Idempotency, JwtKeys, Role, SubjectKind};
use kaori_db::{AdminGrant, Db, DbConfig};
use kaori_http::contract::Contract;
use kaori_http::HttpConfig;
use serde_json::Value;
use sqlx::{Connection, PgConnection};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{ModuleState, Registry};

fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e:?}"))
}

fn env(k: &str) -> String {
    std::env::var(k)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| panic!("thiếu biến môi trường {k}"))
}

fn with_path(url: &str, schema: &str) -> String {
    let sep = if url.contains('?') { '&' } else { '?' };
    format!("{url}{sep}options=-c%20search_path%3D{schema}")
}

/// Hai dạng chính sách cách ly được chấp nhận, đúng như Postgres in lại biểu thức.
const ALLOWED_POLICY: [&str; 2] = [
    "(kaori_is_admin() OR (enterprise_id = ANY (kaori_enterprise_scope())))",
    "(enterprise_id = ANY (kaori_enterprise_scope()))",
];

type PolicyRow = (String, String, String, bool, String, String);

/// Trạng thái cơ sở dữ liệu sau migration của nền, trước migration module.
struct Snapshot {
    tables: HashSet<String>,
    /// (bảng, RLS, FORCE RLS, ACL) của bảng nền.
    table_state: BTreeSet<(String, bool, bool, String)>,
    /// (bảng, tên, lệnh, cho phép, USING, WITH CHECK) của mọi chính sách.
    policies: BTreeSet<PolicyRow>,
    functions: HashSet<String>,
    role_grants: i64,
}

async fn snapshot(c: &mut PgConnection) -> Snapshot {
    let tables: HashSet<String> = ok(sqlx::query_scalar(
        "SELECT relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
          WHERE n.nspname = current_schema() AND c.relkind IN ('r', 'p', 'v', 'm', 'f')",
    )
    .fetch_all(&mut *c)
    .await)
    .into_iter()
    .collect();
    let table_state: BTreeSet<(String, bool, bool, String)> = ok(sqlx::query_as(
        "SELECT c.relname::text, c.relrowsecurity, c.relforcerowsecurity, coalesce(c.relacl::text, '') \
           FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
          WHERE n.nspname = current_schema() AND c.relkind IN ('r', 'p')",
    )
    .fetch_all(&mut *c)
    .await)
    .into_iter()
    .collect();
    let policies: BTreeSet<PolicyRow> = ok(sqlx::query_as(
        "SELECT c.relname::text, p.polname::text, p.polcmd::text, p.polpermissive, \
                coalesce(pg_get_expr(p.polqual, p.polrelid), ''), coalesce(pg_get_expr(p.polwithcheck, p.polrelid), '') \
           FROM pg_policy p JOIN pg_class c ON c.oid = p.polrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
          WHERE n.nspname = current_schema()",
    )
    .fetch_all(&mut *c)
    .await)
    .into_iter()
    .collect();
    let functions: HashSet<String> = ok(sqlx::query_scalar(
        "SELECT p.oid::text FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace \
          WHERE n.nspname = current_schema()",
    )
    .fetch_all(&mut *c)
    .await)
    .into_iter()
    .collect();
    let role_grants: i64 = ok(sqlx::query_scalar(
        "SELECT count(*) FROM pg_auth_members m JOIN pg_roles r ON r.oid = m.member \
          WHERE r.rolname IN ('kaori_app', 'kaori_admin_app')",
    )
    .fetch_one(&mut *c)
    .await);
    Snapshot {
        tables,
        table_state,
        policies,
        functions,
        role_grants,
    }
}

/// Môi trường kiểm thử của một hay nhiều module.
pub struct TestEnv {
    pub db: Db,
    pub grant: AdminGrant,
    pub auth: AuthService,
    /// Doanh nghiệp A (workspace A) và doanh nghiệp B (workspace B): hai khách khác nhau.
    pub ent_a: Uuid,
    pub ent_b: Uuid,
    /// Pháp nhân con của A, cùng workspace A: người có quyền ở cả hai thấy cả hai
    /// trong phạm vi, nên module phải lọc theo pháp nhân đang làm việc.
    pub ent_a_child: Uuid,
    app: Router,
    contract: Contract,
    owner_url: String,
    schema: String,
    core: Snapshot,
    password: String,
}

impl TestEnv {
    pub async fn start(registry: &Registry) -> Self {
        Self::start_with(registry, crate::Services::default()).await
    }

    /// Như [`TestEnv::start`], kèm dịch vụ cho module (ví dụ bộ nối trong bộ nhớ của một cổng).
    pub async fn start_with(registry: &Registry, services: crate::Services) -> Self {
        ok(registry.check_services(&services));
        let owner_url = env("KAORI_TEST_DATABASE_URL");
        let schema = format!("kaori_mod_test_{}", Uuid::now_v7().simple());
        let mut owner = ok(PgConnection::connect(&owner_url).await);
        ok(
            sqlx::raw_sql(&format!("CREATE SCHEMA {schema}; SET search_path TO {schema};"))
                .execute(&mut owner)
                .await,
        );
        ok(kaori_db::MIGRATOR.run(&mut owner).await);
        let core = snapshot(&mut owner).await;
        ok(ok(kaori_db::migrator(&registry.migrations()).await)
            .run(&mut owner)
            .await);
        ok(sqlx::raw_sql(&format!("GRANT USAGE ON SCHEMA {schema} TO kaori_app"))
            .execute(&mut owner)
            .await);
        let _ = owner.close().await;

        let cfg = DbConfig::new(with_path(&env("KAORI_TEST_APP_DATABASE_URL"), &schema), 6)
            .with_admin(with_path(&env("KAORI_TEST_ADMIN_DATABASE_URL"), &schema));
        let (db, grant) = ok(Db::connect(&cfg).await);
        let grant = ok(grant.ok_or("thiếu kho quản trị"));
        let keys = ok(JwtKeys::from_pkcs8_base64(&ok(JwtKeys::generate_pkcs8_base64())));
        let mfa_box = ok(SecretBox::from_base64(&ok(SecretBox::generate_key_base64())));
        let auth = AuthService::new(db.clone(), grant.clone(), keys, mfa_box, AuthConfig::default());

        let state = ModuleState::new(&db, auth.verifier()).with_services(services);
        let idem = Idempotency::new(db.clone(), grant.clone(), auth.verifier());
        let api = Router::new()
            .merge(kaori_auth::router(auth.clone()))
            .merge(registry.router(state, idem));
        let app = kaori_http::wrap(
            Router::new().nest("/api/v1", api),
            HttpConfig {
                request_timeout: Duration::from_secs(30),
                cors_origins: Vec::new(),
            },
        );

        let mut spec = kaori_auth::openapi();
        spec.merge(registry.openapi());
        let paths = std::mem::take(&mut spec.paths.paths);
        spec.paths.paths = paths
            .into_iter()
            .map(|(p, item)| (format!("/api/v1{p}"), item))
            .collect();
        kaori_http::openapi::finish(&mut spec);
        let contract = ok(Contract::new(&spec));

        let (ws_a, ws_b) = (Uuid::now_v7(), Uuid::now_v7());
        let (ent_a, ent_b, ent_a_child) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let mut tx = ok(db.admin(&grant, "test.seed").await);
        for (ws, name) in [(ws_a, "Khách A"), (ws_b, "Khách B")] {
            ok(sqlx::query("INSERT INTO workspaces (id, name) VALUES ($1, $2)")
                .bind(ws)
                .bind(name)
                .execute(tx.conn())
                .await);
        }
        for (ent, ws, parent, name) in [
            (ent_a, ws_a, None, "Khách A"),
            (ent_a_child, ws_a, Some(ent_a), "Khách A, công ty con"),
            (ent_b, ws_b, None, "Khách B"),
        ] {
            ok(sqlx::query(
                "INSERT INTO enterprises (id, workspace_id, parent_enterprise_id, legal_name, country_code, base_currency) \
                 VALUES ($1, $2, $3, $4, 'VN', 'VND')",
            )
            .bind(ent)
            .bind(ws)
            .bind(parent)
            .bind(name)
            .execute(tx.conn())
            .await);
        }
        ok(tx.commit().await);

        TestEnv {
            db,
            grant,
            auth,
            ent_a,
            ent_b,
            ent_a_child,
            app,
            contract,
            owner_url,
            schema,
            core,
            password: format!("Kaori-thu-{}", Uuid::now_v7().simple()),
        }
    }

    /// Tạo người dùng có vai `role` ở pháp nhân `ent`, đăng nhập, trả access token.
    pub async fn user(&self, ent: Uuid, role: Role) -> String {
        let email = self.user_in(&[(ent, role)]).await;
        self.login(&email, ent).await
    }

    /// Tạo người dùng có quyền ở nhiều pháp nhân (cùng workspace); trả email để
    /// [`TestEnv::login`] vào từng pháp nhân.
    pub async fn user_in(&self, grants: &[(Uuid, Role)]) -> String {
        let id = Uuid::now_v7();
        let email = format!("u.{}@khach.vn", id.simple());
        let hash = ok(kaori_auth::password::hash(self.password.clone()).await);
        let first = grants
            .first()
            .map(|g| g.0)
            .unwrap_or_else(|| panic!("cần ít nhất một quyền"));
        let mut tx = ok(self.db.admin(&self.grant, "test.seed").await);
        ok(sqlx::query(
            "INSERT INTO users (id, workspace_id, email, display_name, password_hash, status) \
             SELECT $1, workspace_id, $2, 'Người thử', $3, 'active' FROM enterprises WHERE id = $4",
        )
        .bind(id)
        .bind(&email)
        .bind(&hash)
        .bind(first)
        .execute(tx.conn())
        .await);
        for (ent, role) in grants {
            ok(sqlx::query(
                "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role) VALUES ($1, $2, $3, $4)",
            )
            .bind(Uuid::now_v7())
            .bind(id)
            .bind(ent)
            .bind(role.as_str())
            .execute(tx.conn())
            .await);
        }
        ok(tx.commit().await);
        email
    }

    /// Đăng nhập, làm việc ở pháp nhân `ent`; trả access token.
    pub async fn login(&self, email: &str, ent: Uuid) -> String {
        let client = ClientInfo {
            ip: None,
            user_agent: None,
            request_id: None,
        };
        match ok(self
            .auth
            .login(SubjectKind::User, email, self.password.clone(), Some(ent), &client)
            .await)
        {
            kaori_auth::service::LoginOutcome::Session(t) => t.access_token,
            kaori_auth::service::LoginOutcome::MfaRequired { .. } => panic!("người thử không bật MFA"),
        }
    }

    /// Gọi API; POST tự kèm một `Idempotency-Key` mới. Trả mã trạng thái và
    /// `data` của phong bì (hoặc nguyên thân khi là lỗi).
    pub async fn call(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let key = (method == Method::POST).then(|| Uuid::now_v7().to_string());
        let (status, v, _) = self.send(method, path, token, body, key.as_deref()).await;
        (status, v.get("data").cloned().unwrap_or(v))
    }

    /// Gọi API với `Idempotency-Key` tuỳ chọn; trả nguyên thân và header. Phản
    /// hồi (và request được nhận) phải đúng đặc tả, kể cả Content-Type.
    pub async fn send(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
        key: Option<&str>,
    ) -> (StatusCode, Value, HeaderMap) {
        let m = method.to_string();
        let (status, v, headers) = self.raw(method, path, token, body.as_ref(), key).await;
        let ct = headers.get(header::CONTENT_TYPE).and_then(|h| h.to_str().ok());
        if let Err(e) = self.contract.check_response(&m, path, status.as_u16(), ct, &v) {
            panic!("phản hồi lệch đặc tả: {e}\n{v}");
        }
        if status.is_success() {
            if let Err(e) = self
                .contract
                .check_request(&m, path, body.as_ref().unwrap_or(&Value::Null))
            {
                panic!("request được nhận nhưng lệch đặc tả: {e}");
            }
        }
        (status, v, headers)
    }

    /// Tải một tệp (phản hồi không phải JSON): trả mã trạng thái, header và
    /// nguyên các byte. Mã trạng thái và Content-Type phải đúng đặc tả.
    pub async fn download(&self, path: &str, token: Option<&str>) -> (StatusCode, HeaderMap, Vec<u8>) {
        let mut req = Request::builder().method(Method::GET).uri(path);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let resp = ok(self.app.clone().oneshot(ok(req.body(Body::empty()))).await);
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = ok(resp.into_body().collect().await).to_bytes().to_vec();
        let ct = headers.get(header::CONTENT_TYPE).and_then(|h| h.to_str().ok());
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if let Err(e) = self.contract.check_response("GET", path, status.as_u16(), ct, &body) {
            panic!("phản hồi lệch đặc tả: {e}");
        }
        (status, headers, bytes)
    }

    /// Gọi API, không kiểm đặc tả (cho đường dẫn cố ý không có trong đặc tả).
    async fn raw(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<&Value>,
        key: Option<&str>,
    ) -> (StatusCode, Value, HeaderMap) {
        let mut req = Request::builder().method(method).uri(path);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if let Some(k) = key {
            req = req.header("idempotency-key", k);
        }
        let req = match body {
            Some(b) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        };
        let resp = ok(self.app.clone().oneshot(ok(req)).await);
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = ok(resp.into_body().collect().await).to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null), headers)
    }

    /// Đếm bằng giao dịch quản trị (xuyên tenant), ví dụ dòng nhật ký kiểm toán.
    pub async fn count(&self, sql: &str) -> i64 {
        let mut tx = ok(self.db.admin(&self.grant, "test.count").await);
        let n: i64 = ok(sqlx::query_scalar(sql).fetch_one(tx.conn()).await);
        ok(tx.rollback().await);
        n
    }

    /// Bất biến N3 về route: mọi thao tác trong đặc tả của các module, gọi không
    /// kèm token, phải ra 401; đường dẫn lạ trong vùng của module phải ra 404
    /// (module không có route hay fallback ngoài đặc tả).
    pub async fn check_routes(&self, registry: &Registry) {
        let spec = ok(serde_json::to_value(registry.openapi()));
        let mut bad = Vec::new();
        for (path, item) in spec["paths"].as_object().cloned().unwrap_or_default() {
            let concrete = path
                .split('/')
                .map(|s| {
                    if s.starts_with('{') {
                        Uuid::nil().to_string()
                    } else {
                        s.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("/");
            for (method, _) in item.as_object().cloned().unwrap_or_default() {
                let Ok(m) = method.to_uppercase().parse::<Method>() else {
                    continue;
                };
                let body = matches!(m, Method::POST | Method::PUT | Method::PATCH).then(|| serde_json::json!({}));
                let (s, v, _) = self
                    .raw(
                        m.clone(),
                        &format!("/api/v1{concrete}"),
                        None,
                        body.as_ref(),
                        Some("kiem-dang-nhap-0001"),
                    )
                    .await;
                if s != StatusCode::UNAUTHORIZED {
                    bad.push(format!("{m} {path}: không token mà ra {s} {v}"));
                }
            }
        }
        for m in registry.modules() {
            let path = format!("/api/v1/{}/__khong_co_route__", m.name());
            let (s, _, _) = self.raw(Method::GET, &path, None, None, None).await;
            if s != StatusCode::NOT_FOUND {
                bad.push(format!("GET {path}: phải 404, ra {s}"));
            }
        }
        assert!(bad.is_empty(), "route của module vi phạm:\n{}", bad.join("\n"));
    }

    /// Bất biến N3 về cơ sở dữ liệu. Panic kèm danh sách vi phạm.
    pub async fn check_tables(&self, registry: &Registry) {
        let bad = self.table_violations(registry).await;
        assert!(
            bad.is_empty(),
            "migration của module vi phạm bất biến cách ly:\n{}",
            bad.join("\n")
        );
    }

    /// Như [`TestEnv::check_tables`] nhưng trả danh sách vi phạm:
    ///
    /// - bảng do module tạo mang tiền tố `<tên module>_`, có `enterprise_id uuid
    ///   NOT NULL`, bật RLS, có chính sách cho phép áp mọi lệnh với biểu thức
    ///   đúng một trong hai mẫu cách ly; mọi chính sách cho phép khác cũng chỉ dùng
    ///   hai mẫu đó (chính sách cho phép được OR với nhau, một biểu thức lỏng phá
    ///   cách ly); chính sách hạn chế (RESTRICTIVE) tự do vì chỉ thu hẹp;
    /// - không view (trừ `security_invoker=true`), materialized view, foreign table;
    /// - không hàm `SECURITY DEFINER` mới;
    /// - bảng, chính sách của nền và vai của tài khoản ứng dụng không đổi.
    pub async fn table_violations(&self, registry: &Registry) -> Vec<String> {
        let mut c = ok(PgConnection::connect(&with_path(&self.owner_url, &self.schema)).await);
        let now = snapshot(&mut c).await;
        let rels: Vec<(String, String, bool, bool, String)> = ok(sqlx::query_as(
            "SELECT c.relname::text, c.relkind::text, c.relrowsecurity, \
                    EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'enterprise_id' \
                            AND a.attnotnull AND NOT a.attisdropped AND a.atttypid = 'uuid'::regtype), \
                    coalesce(array_to_string(c.reloptions, ','), '') \
               FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
              WHERE n.nspname = current_schema() AND c.relkind IN ('r', 'p', 'v', 'm', 'f')",
        )
        .fetch_all(&mut c)
        .await);
        let procs: Vec<(String, String, bool)> = ok(sqlx::query_as(
            "SELECT p.oid::text, p.proname::text, p.prosecdef FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace \
              WHERE n.nspname = current_schema()",
        )
        .fetch_all(&mut c)
        .await);
        let _ = c.close().await;

        let prefixes: Vec<String> = registry.modules().map(|m| format!("{}_", m.name())).collect();
        let ok_expr = |e: &str| ALLOWED_POLICY.contains(&e);
        let mut bad = Vec::new();
        for (table, kind, rls, has_ent, options) in rels {
            if self.core.tables.contains(&table) {
                continue;
            }
            if !prefixes.iter().any(|p| table.starts_with(p)) {
                bad.push(format!("{table}: không mang tiền tố của module nào ({prefixes:?})"));
            }
            match kind.as_str() {
                "r" | "p" => {}
                "v" if options.contains("security_invoker=true") => continue,
                "v" => {
                    bad.push(format!(
                        "{table}: view chạy bằng quyền chủ bảng, vượt RLS; cần WITH (security_invoker = true)"
                    ));
                    continue;
                }
                _ => {
                    bad.push(format!(
                        "{table}: không dùng materialized view hay foreign table (vượt RLS)"
                    ));
                    continue;
                }
            }
            if !rls {
                bad.push(format!("{table}: chưa bật RLS"));
            }
            if !has_ent {
                bad.push(format!("{table}: thiếu cột enterprise_id uuid NOT NULL"));
            }
            let policies: Vec<&PolicyRow> = now.policies.iter().filter(|p| p.0 == table).collect();
            let scoped = policies
                .iter()
                .any(|(_, _, cmd, permissive, qual, _)| *permissive && cmd == "*" && ok_expr(qual));
            if !scoped {
                bad.push(format!(
                    "{table}: thiếu chính sách cho mọi lệnh với biểu thức cách ly {ALLOWED_POLICY:?}"
                ));
            }
            for (_, name, cmd, permissive, qual, check) in policies {
                if !permissive {
                    continue;
                }
                let qual_ok = ok_expr(qual) || (cmd == "a" && qual.is_empty());
                let check_ok = check.is_empty() || ok_expr(check);
                if !qual_ok || !check_ok {
                    bad.push(format!(
                        "{table}: chính sách cho phép `{name}` ({cmd}) dùng biểu thức không cách ly: USING {qual:?} WITH CHECK {check:?}"
                    ));
                }
            }
        }
        for (oid, name, secdef) in procs {
            if secdef && !self.core.functions.contains(&oid) {
                bad.push(format!("hàm {name}: SECURITY DEFINER chạy bằng quyền chủ, vượt RLS"));
            }
        }
        let core_state_now: BTreeSet<_> = now
            .table_state
            .iter()
            .filter(|t| self.core.tables.contains(&t.0))
            .cloned()
            .collect();
        for t in self.core.table_state.symmetric_difference(&core_state_now) {
            bad.push(format!("bảng nền {}: RLS hoặc quyền bị migration module đổi", t.0));
        }
        let core_policies_now: BTreeSet<_> = now
            .policies
            .iter()
            .filter(|p| self.core.tables.contains(&p.0))
            .cloned()
            .collect();
        for p in self.core.policies.symmetric_difference(&core_policies_now) {
            bad.push(format!(
                "bảng nền {}: chính sách `{}` bị migration module đổi",
                p.0, p.1
            ));
        }
        if now.role_grants != self.core.role_grants {
            bad.push("vai của tài khoản ứng dụng bị migration module đổi (GRANT/REVOKE vai)".into());
        }
        bad
    }

    /// Đóng kết nối và xoá schema thử.
    pub async fn drop(self) {
        self.db.close().await;
        let mut c = ok(PgConnection::connect(&self.owner_url).await);
        ok(sqlx::raw_sql(&format!("DROP SCHEMA {} CASCADE", self.schema))
            .execute(&mut c)
            .await);
    }
}

/// Mẫu cấm trong mã Rust của module (bỏ phần chú thích `//`).
const FORBIDDEN_RUST: [(&str, &str); 12] = [
    ("set_config", "tự đặt biến của phiên"),
    ("app.enterprise_scope", "tự đặt phạm vi pháp nhân"),
    ("app.workspace_id", "tự đặt workspace"),
    ("app.is_admin", "tự bật cờ quản trị"),
    (
        "TenantContext::",
        "tự dựng ngữ cảnh tenant (chỉ lấy từ `auth.tenant()`)",
    ),
    ("AdminGrant", "quyền quản trị"),
    ("PgQueue", "hàng đợi xuyên tenant"),
    ("SET LOCAL", "tự đặt biến của phiên"),
    ("search_path", "đổi search_path"),
    (
        "SecretStore",
        "kho bí mật (chứa cả chuỗi kết nối quản trị): module nhận bộ nối đã dựng qua `ModuleState::service`",
    ),
    ("Db::connect", "tự mở kết nối cơ sở dữ liệu"),
    ("reqwest", "gọi mạng trực tiếp: dùng cổng trong `kaori-infra`"),
];

/// Mẫu cấm trong migration SQL của module (so không phân biệt hoa thường, bỏ chú thích `--`).
const FORBIDDEN_SQL: [(&str, &str); 12] = [
    ("security definer", "hàm chạy bằng quyền chủ, vượt RLS"),
    ("bypassrls", "vượt RLS"),
    ("disable row level security", "tắt RLS"),
    ("no force row level security", "nới RLS"),
    ("search_path", "đổi search_path"),
    ("create schema", "tạo schema riêng (ngoài tầm kiểm của testkit)"),
    ("create role", "tạo vai"),
    ("alter role", "đổi vai"),
    ("grant kaori_admin", "trao vai quản trị"),
    ("set role", "đổi vai"),
    ("session authorization", "đổi người dùng của phiên"),
    ("set_config", "tự đặt biến của phiên"),
];

/// Quét mã nguồn của một crate module (`env!("CARGO_MANIFEST_DIR")`): `src/**/*.rs`
/// và `migrations/*.sql`. Trả danh sách vi phạm `tệp:dòng: lý do`.
pub fn check_source(crate_dir: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let mut files = Vec::new();
    collect(&Path::new(crate_dir).join("src"), "rs", &mut files);
    collect(&Path::new(crate_dir).join("migrations"), "sql", &mut files);
    let qualified = ok(regex::Regex::new(
        r"(?i)\b(create|alter|drop)\s+(or\s+replace\s+)?(table|view|function|policy|index|trigger|materialized\s+view)\s+(if\s+(not\s+)?exists\s+)?\w+\s*\.",
    ));
    for f in files {
        let text = ok(std::fs::read_to_string(&f));
        let sql = f.extension().is_some_and(|e| e == "sql");
        for (n, line) in text.lines().enumerate() {
            let code = if sql {
                line.split("--").next().unwrap_or("").to_lowercase()
            } else {
                line.split("//").next().unwrap_or("").to_string()
            };
            let rules: &[(&str, &str)] = if sql { &FORBIDDEN_SQL } else { &FORBIDDEN_RUST };
            for (pat, why) in rules {
                if code.contains(pat) {
                    bad.push(format!("{}:{}: `{pat}`: {why}", f.display(), n + 1));
                }
            }
            if sql && qualified.is_match(&code) {
                bad.push(format!(
                    "{}:{}: tên đối tượng có schema đứng trước: chỉ tạo trong schema hiện hành",
                    f.display(),
                    n + 1
                ));
            }
        }
    }
    bad
}

fn collect(dir: &Path, ext: &str, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}
