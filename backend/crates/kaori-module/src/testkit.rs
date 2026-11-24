//! Bộ kiểm thử cho crate module (feature `testkit`, chỉ dùng ở `[dev-dependencies]`).
//!
//! [`TestEnv::start`] dựng một schema Postgres riêng, chạy migration của nền và
//! của các module, gieo hai doanh nghiệp ở hai workspace khác nhau, rồi ráp ứng
//! dụng gồm `/api/v1/auth` và route của các module bằng ĐÚNG hàm mà
//! `kaori-server` dùng ([`Registry::router`]). Mọi request qua [`TestEnv::send`]
//! được kiểm theo đặc tả OpenAPI (B4b). [`TestEnv::check_tables`] kiểm bất biến
//! N3 trên chính cơ sở dữ liệu: bảng nào của module cũng có `enterprise_id` và
//! RLS theo phạm vi pháp nhân.
//!
//! Cần ba biến môi trường như các kiểm thử Postgres khác:
//! `KAORI_TEST_DATABASE_URL` (tài khoản chủ), `KAORI_TEST_APP_DATABASE_URL`,
//! `KAORI_TEST_ADMIN_DATABASE_URL`. Hàm dùng `panic!` khi hỏng: chỉ gọi từ kiểm thử.

use std::collections::HashSet;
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

/// Môi trường kiểm thử của một hay nhiều module.
pub struct TestEnv {
    pub db: Db,
    pub grant: AdminGrant,
    pub auth: AuthService,
    /// Doanh nghiệp A (workspace A) và doanh nghiệp B (workspace B): hai khách khác nhau.
    pub ent_a: Uuid,
    pub ent_b: Uuid,
    app: Router,
    contract: Contract,
    owner_url: String,
    schema: String,
    core_tables: HashSet<String>,
    password: String,
}

impl TestEnv {
    pub async fn start(registry: &Registry) -> Self {
        let owner_url = env("KAORI_TEST_DATABASE_URL");
        let schema = format!("kaori_mod_test_{}", Uuid::now_v7().simple());
        let mut owner = ok(PgConnection::connect(&owner_url).await);
        ok(
            sqlx::raw_sql(&format!("CREATE SCHEMA {schema}; SET search_path TO {schema};"))
                .execute(&mut owner)
                .await,
        );
        // Bảng của nền trước, để biết bảng nào do module tạo.
        ok(kaori_db::MIGRATOR.run(&mut owner).await);
        let core_tables: HashSet<String> = ok(sqlx::query_scalar(
            "SELECT tablename::text FROM pg_tables WHERE schemaname = current_schema()",
        )
        .fetch_all(&mut owner)
        .await)
        .into_iter()
        .collect();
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

        let state = ModuleState {
            db: db.clone(),
            auth: auth.clone(),
        };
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

        let (ws_a, ws_b, ent_a, ent_b) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let mut tx = ok(db.admin(&grant, "test.seed").await);
        for (ws, ent, name) in [(ws_a, ent_a, "Khách A"), (ws_b, ent_b, "Khách B")] {
            ok(sqlx::query("INSERT INTO workspaces (id, name) VALUES ($1, $2)")
                .bind(ws)
                .bind(name)
                .execute(tx.conn())
                .await);
            ok(sqlx::query(
                "INSERT INTO enterprises (id, workspace_id, legal_name, country_code, base_currency) \
                 VALUES ($1, $2, $3, 'VN', 'VND')",
            )
            .bind(ent)
            .bind(ws)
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
            app,
            contract,
            owner_url,
            schema,
            core_tables,
            password: format!("Kaori-thu-{}", Uuid::now_v7().simple()),
        }
    }

    /// Tạo người dùng có vai `role` ở pháp nhân `ent`, đăng nhập, trả access token.
    pub async fn user(&self, ent: Uuid, role: Role) -> String {
        let id = Uuid::now_v7();
        let email = format!("u.{}@khach.vn", id.simple());
        let hash = ok(kaori_auth::password::hash(self.password.clone()).await);
        let mut tx = ok(self.db.admin(&self.grant, "test.seed").await);
        ok(sqlx::query(
            "INSERT INTO users (id, workspace_id, email, display_name, password_hash, status) \
             SELECT $1, workspace_id, $2, 'Người thử', $3, 'active' FROM enterprises WHERE id = $4",
        )
        .bind(id)
        .bind(&email)
        .bind(&hash)
        .bind(ent)
        .execute(tx.conn())
        .await);
        ok(sqlx::query(
            "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role) VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::now_v7())
        .bind(id)
        .bind(ent)
        .bind(role.as_str())
        .execute(tx.conn())
        .await);
        ok(tx.commit().await);
        let client = ClientInfo {
            ip: None,
            user_agent: None,
            request_id: None,
        };
        match ok(self
            .auth
            .login(SubjectKind::User, &email, self.password.clone(), Some(ent), &client)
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
        let mut req = Request::builder().method(method).uri(path);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if let Some(k) = key {
            req = req.header("idempotency-key", k);
        }
        let req = match &body {
            Some(b) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        };
        let resp = ok(self.app.clone().oneshot(ok(req)).await);
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = ok(resp.into_body().collect().await).to_bytes();
        let v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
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

    /// Đếm bằng giao dịch quản trị (xuyên tenant), ví dụ dòng nhật ký kiểm toán.
    pub async fn count(&self, sql: &str) -> i64 {
        let mut tx = ok(self.db.admin(&self.grant, "test.count").await);
        let n: i64 = ok(sqlx::query_scalar(sql).fetch_one(tx.conn()).await);
        ok(tx.rollback().await);
        n
    }

    /// Bất biến N3 trên cơ sở dữ liệu: mọi bảng do migration module tạo phải
    /// mang tiền tố `<tên module>_`, có `enterprise_id uuid NOT NULL`, bật RLS,
    /// có chính sách so `enterprise_id` với phạm vi pháp nhân cả khi đọc lẫn khi
    /// ghi, và không có chính sách nới lỏng nào khác (chính sách cho phép được
    /// OR với nhau: một chính sách `USING (true)` phá cách ly).
    pub async fn check_tables(&self, registry: &Registry) {
        let bad = self.table_violations(registry).await;
        assert!(
            bad.is_empty(),
            "bảng của module vi phạm bất biến cách ly:\n{}",
            bad.join("\n")
        );
    }

    /// Như [`TestEnv::check_tables`] nhưng trả danh sách vi phạm thay vì panic.
    pub async fn table_violations(&self, registry: &Registry) -> Vec<String> {
        let mut c = ok(PgConnection::connect(&with_path(&self.owner_url, &self.schema)).await);
        let rows: Vec<(String, bool, bool, i64, i64)> = ok(sqlx::query_as(
            "SELECT c.relname::text, c.relrowsecurity, \
                    EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'enterprise_id' \
                            AND a.attnotnull AND NOT a.attisdropped AND a.atttypid = 'uuid'::regtype), \
                    (SELECT count(*) FROM pg_policy p WHERE p.polrelid = c.oid AND p.polcmd = '*' AND p.polpermissive \
                       AND pg_get_expr(p.polqual, p.polrelid) LIKE '%enterprise_id = ANY (kaori_enterprise_scope())%' \
                       AND pg_get_expr(p.polwithcheck, p.polrelid) LIKE '%enterprise_id = ANY (kaori_enterprise_scope())%'), \
                    (SELECT count(*) FROM pg_policy p WHERE p.polrelid = c.oid AND p.polpermissive \
                       AND coalesce(pg_get_expr(p.polqual, p.polrelid), '') NOT LIKE '%kaori_enterprise_scope()%') \
               FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
              WHERE n.nspname = current_schema() AND c.relkind IN ('r', 'p')",
        )
        .fetch_all(&mut c)
        .await);
        let _ = c.close().await;
        let prefixes: Vec<String> = registry.modules().map(|m| format!("{}_", m.name())).collect();
        let mut bad = Vec::new();
        for (table, rls, has_ent, scoped, loose) in rows {
            if self.core_tables.contains(&table) {
                continue;
            }
            if !prefixes.iter().any(|p| table.starts_with(p)) {
                bad.push(format!("{table}: không mang tiền tố của module nào ({prefixes:?})"));
            }
            if !rls {
                bad.push(format!("{table}: chưa bật RLS"));
            }
            if !has_ent {
                bad.push(format!("{table}: thiếu cột enterprise_id uuid NOT NULL"));
            }
            if scoped == 0 {
                bad.push(format!(
                    "{table}: thiếu chính sách so enterprise_id với kaori_enterprise_scope() cho cả đọc lẫn ghi"
                ));
            }
            if loose > 0 {
                bad.push(format!(
                    "{table}: có chính sách cho phép không lọc theo phạm vi pháp nhân"
                ));
            }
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
