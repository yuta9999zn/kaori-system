//! Kịch bản nghiệm thu N1 (BASE mục 1): đưa một doanh nghiệp thật vào dùng,
//! chạy trọn bằng API trên ứng dụng đã ghép đủ, từ cơ sở dữ liệu trống.
//!
//! Nhân viên Kaori đầu tiên → MFA → phát hành chính sách → workspace, hai pháp
//! nhân (Việt Nam, Nhật), chi nhánh, phòng ban → mời người quản lý → người
//! quản lý nhận lời mời, đồng ý, đăng nhập → mời nhân viên → thu hồi quyền.
//! Kèm D9 (nhân viên chỉ thấy workspace được gán) và đặt lại mật khẩu.

use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use kaori_admin::AdminState;
use kaori_auth::crypto::SecretBox;
use kaori_auth::{AuthConfig, AuthService, JwtKeys};
use kaori_db::{AdminGrant, Db, DbConfig};
use kaori_server::http::contract::Contract;
use kaori_server::http::HttpConfig;
use kaori_server::AppState;
use serde_json::{json, Value};
use sqlx::{Connection, PgConnection};
use tower::ServiceExt;
use uuid::Uuid;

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

/// Đặc tả của toàn bộ API, dựng một lần cho cả tệp kiểm thử.
static CONTRACT: std::sync::LazyLock<Contract> =
    std::sync::LazyLock::new(|| Contract::new(&kaori_server::openapi()).unwrap_or_else(|e| panic!("{e}")));

/// Mọi request và phản hồi của kiểm thử phải đúng đặc tả OpenAPI (B4b): đặc tả
/// lệch mã thì kiểm thử đỏ, không lọt sang kiểu TypeScript của giao diện.
fn check_contract(
    method: &str,
    path: &str,
    status: StatusCode,
    headers: &axum::http::HeaderMap,
    sent: Option<&Value>,
    got: &Value,
) {
    // Content-Type cũng phải đúng đặc tả: lỗi là `application/problem+json` (K-14).
    let content_type = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok());
    if let Err(e) = CONTRACT.check_response(method, path, status.as_u16(), content_type, got) {
        panic!("phản hồi lệch đặc tả: {e}\n{got}");
    }
    if status.is_success() {
        if let Err(e) = CONTRACT.check_request(method, path, sent.unwrap_or(&Value::Null)) {
            panic!("request được nhận nhưng lệch đặc tả: {e}");
        }
    }
}

struct Fixture {
    owner_url: String,
    schema: String,
    db: Db,
    grant: AdminGrant,
    app: Router,
}

async fn fixture() -> Fixture {
    let owner_url = env("KAORI_TEST_DATABASE_URL");
    let schema = format!("kaori_n1_test_{}", Uuid::now_v7().simple());
    let mut owner = ok(PgConnection::connect(&owner_url).await);
    ok(
        sqlx::raw_sql(&format!("CREATE SCHEMA {schema}; SET search_path TO {schema};"))
            .execute(&mut owner)
            .await,
    );
    ok(ok(kaori_server::modules::migrator().await).run(&mut owner).await);
    ok(sqlx::raw_sql(&format!("GRANT USAGE ON SCHEMA {schema} TO kaori_app"))
        .execute(&mut owner)
        .await);
    let cfg = DbConfig::new(with_path(&env("KAORI_TEST_APP_DATABASE_URL"), &schema), 6)
        .with_admin(with_path(&env("KAORI_TEST_ADMIN_DATABASE_URL"), &schema));
    let (db, grant) = ok(Db::connect(&cfg).await);
    let grant = ok(grant.ok_or("thiếu kho quản trị"));
    let keys = ok(JwtKeys::from_pkcs8_base64(&ok(JwtKeys::generate_pkcs8_base64())));
    let mfa_box = ok(SecretBox::from_base64(&ok(SecretBox::generate_key_base64())));
    let auth = AuthService::new(db.clone(), grant.clone(), keys, mfa_box, AuthConfig::default());
    let state = AppState {
        db: Some(db.clone()),
        auth: Some(auth.clone()),
        admin: Some(AdminState {
            db: db.clone(),
            grant: grant.clone(),
            auth,
        }),
        module_services: Default::default(),
    };
    let app = kaori_server::app(
        HttpConfig {
            request_timeout: Duration::from_secs(30),
            cors_origins: Vec::new(),
        },
        state,
    );
    Fixture {
        owner_url,
        schema,
        db,
        grant,
        app,
    }
}

impl Fixture {
    async fn drop_schema(&self) {
        self.db.close().await;
        let mut c = ok(PgConnection::connect(&self.owner_url).await);
        ok(sqlx::raw_sql(&format!("DROP SCHEMA {} CASCADE", self.schema))
            .execute(&mut c)
            .await);
    }

    async fn call(&self, method: Method, path: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
        // Route nghiệp vụ đòi Idempotency-Key cho POST (K-13): mỗi lần gọi một khoá mới.
        let key = (method == Method::POST && !path.starts_with("/api/v1/auth/")).then(|| Uuid::now_v7().to_string());
        let (status, v, _) = self.raw(method, path, token, body, key.as_deref()).await;
        (status, v.get("data").cloned().unwrap_or(v))
    }

    /// Gọi và trả nguyên phản hồi (cả phong bì) cùng header; `key` là Idempotency-Key.
    async fn raw(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
        key: Option<&str>,
    ) -> (StatusCode, Value, axum::http::HeaderMap) {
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
        let v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        check_contract(&m, path, status, &headers, body.as_ref(), &v);
        (status, v, headers)
    }

    /// `body` là `Value::Null` thì không gửi thân (route không nhận thân).
    async fn post(&self, path: &str, token: Option<&str>, body: Value) -> (StatusCode, Value) {
        self.call(Method::POST, path, token, (!body.is_null()).then_some(body))
            .await
    }

    async fn get(&self, path: &str, token: &str) -> (StatusCode, Value) {
        self.call(Method::GET, path, Some(token), None).await
    }

    async fn count(&self, sql: &str) -> i64 {
        let mut tx = ok(self.db.admin(&self.grant, "test.count").await);
        let n: i64 = ok(sqlx::query_scalar(sql).fetch_one(tx.conn()).await);
        ok(tx.rollback().await);
        n
    }

    /// Mã phiên bản hiện hành của các văn bản bắt buộc.
    async fn current_policies(&self, audience: &str) -> Vec<Value> {
        let (s, v) = self
            .call(
                Method::GET,
                &format!("/api/v1/auth/policies/current?audience={audience}"),
                None,
                None,
            )
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v.as_array()
            .map(|a| a.iter().map(|p| p["id"].clone()).collect())
            .unwrap_or_default()
    }

    /// Nhận lời mời; trả (access, refresh).
    async fn accept(&self, token: &str, password: &str, policies: &[Value]) -> (String, String) {
        let (s, v) = self
            .post(
                "/api/v1/auth/invitations/accept",
                None,
                json!({ "token": token, "password": password, "accepted_policy_versions": policies }),
            )
            .await;
        assert_eq!((s, v["status"].clone()), (StatusCode::OK, json!("ok")), "{v}");
        (str_of(&v["access_token"]), str_of(&v["refresh_token"]))
    }

    /// Bật MFA rồi làm mới token: trả access token đã qua MFA.
    async fn enable_mfa(&self, access: &str, refresh: &str, password: &str) -> String {
        let (s, v) = self
            .post("/api/v1/auth/mfa/enroll", Some(access), json!({ "password": password }))
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let secret = b32decode(v["secret"].as_str().unwrap_or_default());
        let (s, v) = self
            .post(
                "/api/v1/auth/mfa/confirm",
                Some(access),
                json!({ "code": totp(&secret) }),
            )
            .await;
        assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
        let (s, v) = self
            .post("/api/v1/auth/refresh", None, json!({ "refresh_token": refresh }))
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        str_of(&v["access_token"])
    }
}

fn str_of(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn code(v: &Value) -> &str {
    v["code"].as_str().unwrap_or_default()
}

fn b32decode(s: &str) -> Vec<u8> {
    let (mut buf, mut bits, mut out) = (0u32, 0u32, Vec::new());
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'2'..=b'7' => c - b'2' + 26,
            _ => continue,
        };
        buf = (buf << 5) | u32::from(v);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    out
}

fn totp(secret: &[u8]) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    format!("{:06}", kaori_auth::totp::hotp(secret, now / 30, 6))
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn n1_a_real_company_is_onboarded_end_to_end_through_the_api() {
    let f = fixture().await;
    let started = Instant::now();
    let pw_ops = format!("Van-hanh-{}", Uuid::now_v7().simple());
    let pw_mgr = format!("Quan-ly-{}", Uuid::now_v7().simple());
    let pw_staff = format!("Nhan-vien-{}", Uuid::now_v7().simple());

    // 1. Nhân viên Kaori đầu tiên, trên hệ thống trống.
    let (_, invite) = ok(kaori_admin::bootstrap_super_admin(&f.db, &f.grant, "ops@kaori.vn", "Vận hành").await);
    // Chạy lại bootstrap trước khi ai nhận lời mời: xem kiểm thử a_lost_bootstrap_token_….
    let (ops, ops_refresh) = f.accept(&invite.token, &pw_ops, &[]).await;
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": invite.token, "password": pw_ops }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::NOT_FOUND, "AUTH.INVITATION_INVALID"),
        "lời mời chỉ dùng một lần"
    );
    // D9: chưa qua MFA thì chưa dùng được cổng quản trị.
    let (s, v) = f.get("/api/v1/platform/workspaces", &ops).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.MFA_REQUIRED"));
    let ops = f.enable_mfa(&ops, &ops_refresh, &pw_ops).await;

    // 2. Phát hành hai văn bản bắt buộc; chính người phát hành cũng phải đồng ý.
    let (s, v) = f
        .post(
            "/api/v1/platform/policies/versions",
            Some(&ops),
            json!({ "versions": [
                { "document": "terms", "version": "1.0", "language": "vi", "body_md": "Điều khoản sử dụng Kaori, bản 1.0." },
                { "document": "privacy", "version": "1.0", "language": "vi", "body_md": "Chính sách quyền riêng tư Kaori, bản 1.0." }
            ] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = f.get("/api/v1/platform/workspaces", &ops).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "POLICY.CONSENT_REQUIRED"));
    let policies = f.current_policies("enterprise").await;
    assert_eq!(policies.len(), 2);
    let (s, _) = f
        .post(
            "/api/v1/auth/policies/consent",
            Some(&ops),
            json!({ "accepted_policy_versions": policies }),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);

    // 3. Tổ chức: workspace, công ty mẹ ở Việt Nam, công ty con ở Nhật, chi nhánh, phòng ban.
    let (s, v) = f
        .post(
            "/api/v1/platform/workspaces",
            Some(&ops),
            json!({ "name": "Tập đoàn Sông Hồng" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let ws = str_of(&v["id"]);
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/enterprises"),
            Some(&ops),
            json!({ "legal_name": "Công ty CP Sông Hồng", "tax_code": "0101234567", "country_code": "vn", "base_currency": "vnd" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let parent = str_of(&v["id"]);
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/enterprises"),
            Some(&ops),
            json!({ "legal_name": "Song Hong Japan KK", "country_code": "JP", "base_currency": "JPY",
                    "locale": "ja-JP", "timezone": "Asia/Tokyo", "parent_enterprise_id": parent }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let jp = str_of(&v["id"]);
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/enterprises/{parent}/branches"),
            Some(&ops),
            json!({ "code": "HN", "name": "Chi nhánh Hà Nội" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/enterprises/{parent}/departments"),
            Some(&ops),
            json!({ "code": "FIN", "name": "Tài chính" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let finance = str_of(&v["id"]);
    let (_, list) = f
        .get(&format!("/api/v1/platform/workspaces/{ws}/enterprises"), &ops)
        .await;
    assert_eq!(list.as_array().map(Vec::len), Some(2));
    assert_eq!(
        f.count("SELECT count(*) FROM branches WHERE is_headquarters").await,
        2,
        "mỗi pháp nhân có trụ sở"
    );

    // 4. Mời người quản lý đầu tiên; người đó nhận lời mời, đồng ý chính sách, vào thẳng.
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/invitations"),
            Some(&ops),
            json!({ "email": "Lan.Tran@SongHong.vn", "display_name": "Trần Lan", "role": "MANAGER", "enterprise_id": parent }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let manager_id = str_of(&v["user_id"]);
    let (mgr, _) = f.accept(&str_of(&v["invitation"]["token"]), &pw_mgr, &policies).await;
    assert_eq!(
        f.count("SELECT count(*) FROM user_policy_consents WHERE method = 'register_form'")
            .await,
        2,
        "sự đồng ý ghi cùng giao dịch với việc kích hoạt tài khoản"
    );
    let (s, me) = f.get("/api/v1/auth/me", &mgr).await;
    assert_eq!(s, StatusCode::OK, "{me}");
    assert_eq!(me["grants"][0]["role"], "MANAGER");
    let (s, users) = f.get("/api/v1/org/users", &mgr).await;
    assert_eq!(s, StatusCode::OK, "{users}");
    assert_eq!(users[0]["email"], "lan.tran@songhong.vn");

    // 5. Người quản lý mời nhân viên vào phòng tài chính.
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&mgr),
            json!({ "email": "minh@songhong.vn", "display_name": "Lê Minh", "role": "OPERATOR", "department_id": finance }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let staff_id = str_of(&v["user_id"]);
    let (staff, staff_refresh) = f.accept(&str_of(&v["invitation"]["token"]), &pw_staff, &policies).await;
    let (s, v) = f.get("/api/v1/org/users", &staff).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.PERMISSION_DENIED"));
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&staff),
            json!({ "email": "ban@songhong.vn", "display_name": "Bạn của Minh", "role": "MANAGER" }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::FORBIDDEN, "AUTH.PERMISSION_DENIED"),
        "nhân viên không tự mời người"
    );
    // Công ty con ở Nhật không thuộc phạm vi của người quản lý này.
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&mgr),
            json!({ "email": "kenji@songhong.jp", "display_name": "Kenji", "role": "VIEWER", "enterprise_id": jp }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "ENTERPRISE.NOT_FOUND"));

    // 6. Thu hồi quyền: token của nhân viên hết hiệu lực ngay; quản lý cuối cùng không tự thu hồi được.
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{staff_id}/grants/{parent}"),
            Some(&mgr),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    let (s, v) = f.get("/api/v1/auth/me", &staff).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_STALE"));
    let (s, v) = f
        .post("/api/v1/auth/refresh", None, json!({ "refresh_token": staff_refresh }))
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.NO_ENTERPRISE_ACCESS"));
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{manager_id}/grants/{parent}"),
            Some(&mgr),
            None,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "ORG.LAST_MANAGER"));

    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(60),
        "phần API của N1 phải chạy trong vài giây, mất {elapsed:?}"
    );
    eprintln!("N1: phần API chạy trong {elapsed:?}");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d9_staff_see_only_assigned_workspaces_and_a_password_reset_ends_old_sessions() {
    let f = fixture().await;
    let pw = format!("Mat-khau-{}", Uuid::now_v7().simple());
    let (_, invite) = ok(kaori_admin::bootstrap_super_admin(&f.db, &f.grant, "root@kaori.vn", "Gốc").await);
    let (a, r) = f.accept(&invite.token, &pw, &[]).await;
    let root = f.enable_mfa(&a, &r, &pw).await;
    let (_, v) = f
        .post("/api/v1/platform/workspaces", Some(&root), json!({ "name": "Khách A" }))
        .await;
    let ws = str_of(&v["id"]);
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/enterprises"),
            Some(&root),
            json!({ "legal_name": "Công ty A", "country_code": "VN", "base_currency": "VND" }),
        )
        .await;
    let ent = str_of(&v["id"]);

    // Một ADMIN chưa được gán workspace nào.
    let (s, v) = f
        .post(
            "/api/v1/platform/admins/invitations",
            Some(&root),
            json!({ "email": "csm@kaori.vn", "display_name": "Chăm sóc khách", "role": "ADMIN" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let admin_id = str_of(&v["admin_id"]);
    let (a, r) = f.accept(&str_of(&v["invitation"]["token"]), &pw, &[]).await;
    let admin = f.enable_mfa(&a, &r, &pw).await;
    let (s, v) = f.get("/api/v1/platform/workspaces", &admin).await;
    assert_eq!(
        (s, v.clone()),
        (StatusCode::OK, json!([])),
        "chưa gán thì không thấy workspace nào"
    );
    let (s, v) = f
        .get(&format!("/api/v1/platform/workspaces/{ws}/enterprises"), &admin)
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "WORKSPACE.NOT_FOUND"));
    let (s, v) = f
        .post(
            "/api/v1/platform/admins/invitations",
            Some(&admin),
            json!({ "email": "x@kaori.vn", "display_name": "X", "role": "ADMIN" }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.PERMISSION_DENIED"));

    // SUPER_ADMIN gán: ADMIN thấy đúng workspace đó.
    let (s, _) = f
        .post(
            &format!("/api/v1/platform/admins/{admin_id}/workspaces"),
            Some(&root),
            json!({ "workspace_id": ws }),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = f.get("/api/v1/platform/workspaces", &admin).await;
    assert_eq!((s, v[0]["id"].clone()), (StatusCode::OK, json!(ws)));
    let (s, _) = f
        .get(&format!("/api/v1/platform/workspaces/{ws}/enterprises"), &admin)
        .await;
    assert_eq!(s, StatusCode::OK);

    // Người quản lý quên mật khẩu: ADMIN được gán phát token đặt lại; phiên cũ kết thúc.
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/invitations"),
            Some(&admin),
            json!({ "email": "giamdoc@khacha.vn", "display_name": "Giám đốc", "role": "MANAGER", "enterprise_id": ent }),
        )
        .await;
    let user = str_of(&v["user_id"]);
    let (old_access, old_refresh) = f.accept(&str_of(&v["invitation"]["token"]), &pw, &[]).await;
    // D10: tài khoản chưa bật MFA thì nhân viên không nhận được token đặt lại.
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/users/{user}/password-reset"),
            Some(&admin),
            Value::Null,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "USER.MFA_REQUIRED_FOR_RESET"));
    let old_access = f.enable_mfa(&old_access, &old_refresh, &pw).await;
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/users/{user}/password-reset"),
            Some(&admin),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let new_pw = format!("Mat-khau-moi-{}", Uuid::now_v7().simple());
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": str_of(&v["token"]), "password": new_pw }),
        )
        .await;
    assert_eq!(
        (s, v["status"].clone()),
        (StatusCode::OK, json!("password_reset")),
        "{v}"
    );
    let (s, v) = f.get("/api/v1/auth/policies/pending", &old_access).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.SESSION_REVOKED"));
    // Mật khẩu mới đúng, nhưng vẫn phải qua MFA: người cầm token không vào được một mình.
    let (s, v) = f
        .post(
            "/api/v1/auth/login",
            None,
            json!({ "email": "giamdoc@khacha.vn", "password": new_pw }),
        )
        .await;
    assert_eq!((s, v["status"].clone()), (StatusCode::OK, json!("mfa_required")), "{v}");

    // Bỏ gán: ADMIN lại không thấy workspace.
    let (s, _) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/platform/admins/{admin_id}/workspaces/{ws}"),
            Some(&root),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/users/{user}/password-reset"),
            Some(&admin),
            Value::Null,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "USER.NOT_FOUND"));
    f.drop_schema().await;
}

/// Một doanh nghiệp đã vào dùng: SUPER_ADMIN (đã MFA, đã đồng ý), workspace, công ty
/// mẹ P và công ty con JP, Lan là MANAGER của P.
struct Org {
    root: String,
    ws: String,
    p: String,
    jp: String,
    lan: String,
    lan_id: String,
    policies: Vec<Value>,
    pw: String,
}

async fn setup_org(f: &Fixture) -> Org {
    let pw = format!("Mat-khau-{}", Uuid::now_v7().simple());
    let (_, invite) = ok(kaori_admin::bootstrap_super_admin(&f.db, &f.grant, "root@kaori.vn", "Gốc").await);
    let (a, r) = f.accept(&invite.token, &pw, &[]).await;
    let root = f.enable_mfa(&a, &r, &pw).await;
    let (s, v) = f
        .post(
            "/api/v1/platform/policies/versions",
            Some(&root),
            json!({ "versions": [
                { "document": "terms", "version": "1.0", "language": "vi", "body_md": "Điều khoản." },
                { "document": "privacy", "version": "1.0", "language": "vi", "body_md": "Quyền riêng tư." }
            ] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let policies = f.current_policies("enterprise").await;
    let (s, _) = f
        .post(
            "/api/v1/auth/policies/consent",
            Some(&root),
            json!({ "accepted_policy_versions": policies }),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, v) = f
        .post(
            "/api/v1/platform/workspaces",
            Some(&root),
            json!({ "name": "Tập đoàn" }),
        )
        .await;
    let ws = str_of(&v["id"]);
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/enterprises"),
            Some(&root),
            json!({ "legal_name": "Mẹ", "country_code": "VN", "base_currency": "VND" }),
        )
        .await;
    let p = str_of(&v["id"]);
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/enterprises"),
            Some(&root),
            json!({ "legal_name": "Con Nhật", "country_code": "JP", "base_currency": "JPY", "parent_enterprise_id": p }),
        )
        .await;
    let jp = str_of(&v["id"]);
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{ws}/invitations"),
            Some(&root),
            json!({ "email": "lan@me.vn", "display_name": "Lan", "role": "MANAGER", "enterprise_id": p }),
        )
        .await;
    let lan_id = str_of(&v["user_id"]);
    let (lan, _) = f.accept(&str_of(&v["invitation"]["token"]), &pw, &policies).await;
    Org {
        root,
        ws,
        p,
        jp,
        lan,
        lan_id,
        policies,
        pw,
    }
}

impl Org {
    /// Người quản lý Lan (công ty mẹ P) mời một người vào P; trả (user_id, token).
    /// Sau người quản lý đầu tiên, mọi lời mời do doanh nghiệp làm (D21).
    async fn org_invite(&self, f: &Fixture, email: &str, role: &str) -> (String, String) {
        let (s, v) = f
            .post(
                "/api/v1/org/invitations",
                Some(&self.lan),
                json!({ "email": email, "display_name": email, "role": role }),
            )
            .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        (str_of(&v["user_id"]), str_of(&v["invitation"]["token"]))
    }

    /// Nhân viên Kaori mời người quản lý đầu tiên của một pháp nhân; trả (user_id, token).
    async fn invite(&self, f: &Fixture, email: &str, role: &str, ent: &str) -> (String, String) {
        let (s, v) = f
            .post(
                &format!("/api/v1/platform/workspaces/{}/invitations", self.ws),
                Some(&self.root),
                json!({ "email": email, "display_name": email, "role": role, "enterprise_id": ent }),
            )
            .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        (str_of(&v["user_id"]), str_of(&v["invitation"]["token"]))
    }
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k12_an_org_manager_cannot_add_grants_to_an_account_waiting_for_a_kaori_invitation() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // Kenji được Kaori mời làm người quản lý đầu tiên của JP, chưa nhận lời mời.
    let (_, kenji_token) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    // Lan (quản lý P) cấp thêm quyền cho cùng email: bị từ chối. Nếu cho, token do
    // nhân viên Kaori cầm sẽ mở luôn quyền ở P, nơi đã có người quản lý (D21).
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "kenji@con.jp", "display_name": "Kenji", "role": "VIEWER" }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "ORG.PENDING_STAFF_INVITATION"),
        "{v}"
    );
    assert!(!v.to_string().contains("token"), "{v}");
    // Kenji nhận lời mời với đúng một quyền; sau đó Lan cấp thêm được, không có token.
    let (kenji, _) = f.accept(&kenji_token, &o.pw, &o.policies).await;
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "kenji@con.jp", "display_name": "Kenji", "role": "VIEWER" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert!(v["invitation"].is_null(), "quản lý không bao giờ nhận token: {v}");
    // Quyền đổi: token cũ phải làm mới (phiên bản quyền tăng).
    let (s, v) = f.get("/api/v1/auth/me", &kenji).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_STALE"), "{v}");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn an_expired_invitation_is_resent_and_the_old_token_stops_working() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (user, old) = o.invite(&f, "cham@con.jp", "MANAGER", &o.jp).await;
    let mut tx = ok(f.db.admin(&f.grant, "test.expire").await);
    ok(
        sqlx::query("UPDATE invitations SET expires_at = now() - interval '1 minute' WHERE subject_id = $1::uuid")
            .bind(&user)
            .execute(tx.conn())
            .await,
    );
    ok(tx.commit().await);
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": old, "password": o.pw }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "AUTH.INVITATION_INVALID"));
    // Mời lại vào cùng pháp nhân: quyền đã có, nên dùng đường phát lại.
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/users/{user}/invitation"),
            Some(&o.root),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let fresh = str_of(&v["token"]);
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/users/{user}/invitation"),
            Some(&o.root),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let newest = str_of(&v["token"]);
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": fresh, "password": o.pw }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::NOT_FOUND, "AUTH.INVITATION_INVALID"),
        "phát lại thì token trước hết hiệu lực"
    );
    f.accept(&newest, &o.pw, &o.policies).await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn accepting_after_access_was_revoked_changes_nothing_and_the_invitation_survives() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (user, token) = o.org_invite(&f, "tre@me.vn", "VIEWER").await;
    let (s, _) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{user}/grants/{}", o.p),
            Some(&o.lan),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": token, "password": o.pw, "accepted_policy_versions": o.policies }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.NO_ENTERPRISE_ACCESS"));
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM users WHERE id = '{user}' AND status = 'invited'"
        ))
        .await,
        1,
        "tài khoản chưa bị kích hoạt nửa chừng"
    );
    assert_eq!(
        f.count("SELECT count(*) FROM user_policy_consents WHERE method = 'register_form'")
            .await,
        2
    );
    // Doanh nghiệp cấp lại quyền: chính lời mời cũ dùng tiếp được.
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "tre@me.vn", "display_name": "Trẻ", "role": "VIEWER" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    f.accept(&token, &o.pw, &o.policies).await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_last_active_manager_cannot_leave_even_when_an_invited_manager_exists() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "go-nham@me.vn", "display_name": "Gõ nhầm", "role": "MANAGER" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{}/grants/{}", o.lan_id, o.p),
            Some(&o.lan),
            None,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "ORG.LAST_MANAGER"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_branch_limited_manager_cannot_manage_users() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/enterprises/{}/branches", o.p),
            Some(&o.root),
            json!({ "code": "HN", "name": "Hà Nội" }),
        )
        .await;
    let hn = str_of(&v["id"]);
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "hn@me.vn", "display_name": "Quản lý HN", "role": "MANAGER", "branch_id": hn }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (hn_mgr, _) = f.accept(&str_of(&v["invitation"]["token"]), &o.pw, &o.policies).await;
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&hn_mgr),
            json!({ "email": "x@me.vn", "display_name": "X", "role": "MANAGER" }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "ORG.SCOPE_LIMITED"));
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{}/grants/{}", o.lan_id, o.p),
            Some(&hn_mgr),
            None,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "ORG.SCOPE_LIMITED"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_lost_bootstrap_token_can_be_reissued_until_someone_accepts() {
    let f = fixture().await;
    let (id1, t1) = ok(kaori_admin::bootstrap_super_admin(&f.db, &f.grant, "root@kaori.vn", "Gốc").await);
    let (id2, t2) = ok(kaori_admin::bootstrap_super_admin(&f.db, &f.grant, "root@kaori.vn", "Gốc").await);
    assert_eq!(id1, id2, "cùng email: cùng tài khoản, token mới");
    let (s, _) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": t1.token, "password": "Mat-khau-du-dai-1" }),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "token cũ hết hiệu lực");
    assert!(
        t2.expires_at <= chrono_now_plus_secs(3605),
        "token bootstrap sống tối đa 1 giờ"
    );
    f.accept(&t2.token, "Mat-khau-du-dai-2", &[]).await;
    let again = kaori_admin::bootstrap_super_admin(&f.db, &f.grant, "khac@kaori.vn", "Khác").await;
    assert_eq!(
        again.err().map(|p| p.code.clone()).as_deref(),
        Some("PLATFORM.ALREADY_BOOTSTRAPPED")
    );
    f.drop_schema().await;
}

fn chrono_now_plus_secs(s: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now() + chrono::Duration::seconds(s)
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d9_an_unassigned_admin_cannot_touch_the_workspace_and_token_responses_are_not_cached() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (_, v) = f
        .post(
            "/api/v1/platform/admins/invitations",
            Some(&o.root),
            json!({ "email": "a@kaori.vn", "display_name": "A", "role": "ADMIN" }),
        )
        .await;
    let (a, r) = f.accept(&str_of(&v["invitation"]["token"]), &o.pw, &o.policies).await;
    let admin = f.enable_mfa(&a, &r, &o.pw).await;
    for (path, body) in [
        (
            format!("/api/v1/platform/enterprises/{}/branches", o.p),
            json!({ "code": "X", "name": "X" }),
        ),
        (
            format!("/api/v1/platform/enterprises/{}/departments", o.p),
            json!({ "code": "X", "name": "X" }),
        ),
        (
            format!("/api/v1/platform/workspaces/{}/invitations", o.ws),
            json!({ "email": "z@me.vn", "display_name": "Z", "role": "MANAGER", "enterprise_id": o.jp }),
        ),
        (
            format!("/api/v1/platform/users/{}/password-reset", o.lan_id),
            Value::Null,
        ),
        (format!("/api/v1/platform/users/{}/invitation", o.lan_id), Value::Null),
    ] {
        let (s, v) = f.post(&path, Some(&admin), body).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{path}: {v}");
    }
    let resp = ok(f
        .app
        .clone()
        .oneshot(ok(Request::builder()
            .method(Method::POST)
            .uri(format!("/api/v1/platform/workspaces/{}/invitations", o.ws))
            .header(header::AUTHORIZATION, format!("Bearer {}", o.root))
            .header("idempotency-key", Uuid::now_v7().to_string())
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "email": "moi@me.vn", "display_name": "Mới", "role": "MANAGER", "enterprise_id": o.jp })
                    .to_string(),
            ))))
        .await);
    assert_eq!(resp.status(), StatusCode::CREATED);
    assert_eq!(
        resp.headers().get(header::CACHE_CONTROL).and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    f.drop_schema().await;
}

// ---------------------------------------------------------------- B4: phong bì, phân trang, chống gửi trùng

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_a_retried_request_with_the_same_key_runs_once_and_returns_the_same_result() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let body = json!({ "name": "Khách gửi hai lần" });
    let (s1, v1, h1) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(body.clone()),
            Some("tao-ws-0000001"),
        )
        .await;
    let (s2, v2, h2) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(body),
            Some("tao-ws-0000001"),
        )
        .await;
    assert_eq!((s1, s2), (StatusCode::CREATED, StatusCode::CREATED), "{v1} {v2}");
    assert_eq!(v1["data"]["id"], v2["data"]["id"], "trả lại đúng kết quả lần đầu");
    assert!(h1.get("idempotency-replayed").is_none());
    assert_eq!(
        h2.get("idempotency-replayed").and_then(|v| v.to_str().ok()),
        Some("true")
    );
    assert_eq!(
        f.count("SELECT count(*) FROM workspaces WHERE name = 'Khách gửi hai lần'")
            .await,
        1,
        "handler chỉ chạy một lần"
    );

    // Cùng khoá, nội dung khác: từ chối.
    let (s, v, _) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(json!({ "name": "Khác" })),
            Some("tao-ws-0000001"),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::UNPROCESSABLE_ENTITY, "IDEMPOTENCY.KEY_REUSED")
    );
    // POST không có khoá: từ chối trước khi chạy.
    let (s, v, _) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(json!({ "name": "Không khoá" })),
            None,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::BAD_REQUEST, "IDEMPOTENCY.KEY_REQUIRED"));
    assert_eq!(
        f.count("SELECT count(*) FROM workspaces WHERE name = 'Không khoá'")
            .await,
        0
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_a_failed_request_is_not_stored_and_secrets_are_never_replayed() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let path = format!("/api/v1/platform/workspaces/{}/enterprises", o.ws);
    // Lỗi dữ liệu: không lưu, nên sửa rồi gửi lại cùng khoá được.
    let (s, _, _) = f
        .raw(
            Method::POST,
            &path,
            Some(&o.root),
            Some(json!({ "legal_name": "Sai", "country_code": "VIETNAM", "base_currency": "VND" })),
            Some("tao-pn-0000001"),
        )
        .await;
    assert!(s.is_client_error(), "{s}");
    // Khoá giữ nguyên, nội dung đã sửa: trước đó không có gì được lưu nên chạy bình thường.
    let mut tx = ok(f.db.admin(&f.grant, "test.count").await);
    let n: i64 = ok(
        sqlx::query_scalar("SELECT count(*) FROM idempotency_keys WHERE key = 'tao-pn-0000001'")
            .fetch_one(tx.conn())
            .await,
    );
    ok(tx.rollback().await);
    assert_eq!(n, 0, "kết quả thất bại không được lưu");

    // Lời mời chứa token: gửi lại không trả token lần hai.
    let invite = json!({ "email": "bimat@me.vn", "display_name": "Bí mật", "role": "MANAGER", "enterprise_id": o.jp });
    let ipath = format!("/api/v1/platform/workspaces/{}/invitations", o.ws);
    let (s1, v1, _) = f
        .raw(
            Method::POST,
            &ipath,
            Some(&o.root),
            Some(invite.clone()),
            Some("moi-bimat-0001"),
        )
        .await;
    assert_eq!(s1, StatusCode::CREATED, "{v1}");
    assert!(v1["data"]["invitation"]["token"].is_string());
    let (s2, v2, _) = f
        .raw(
            Method::POST,
            &ipath,
            Some(&o.root),
            Some(invite),
            Some("moi-bimat-0001"),
        )
        .await;
    assert_eq!((s2, code(&v2)), (StatusCode::CONFLICT, "IDEMPOTENCY.ALREADY_DONE"));
    assert!(!v2.to_string().contains("token"), "không trả lại bí mật: {v2}");
    let mut tx = ok(f.db.admin(&f.grant, "test.count").await);
    let stored: Option<Value> = ok(sqlx::query_scalar(
        "SELECT response FROM idempotency_keys WHERE key = 'moi-bimat-0001'",
    )
    .fetch_one(tx.conn())
    .await);
    ok(tx.rollback().await);
    assert!(stored.is_none(), "token lời mời không nằm trong bảng chống gửi trùng");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn lists_are_paginated_by_cursor_inside_an_envelope() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    for name in ["An", "Bình", "Chi"] {
        let (s, v) = f
            .post(
                "/api/v1/org/invitations",
                Some(&o.lan),
                json!({ "email": format!("{}@me.vn", name.to_lowercase().replace('ì', "i")), "display_name": name, "role": "VIEWER" }),
            )
            .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
    }
    // Bốn người (Lan và ba người mới), hai người một trang.
    let mut seen = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..5 {
        let path = match &cursor {
            Some(c) => format!("/api/v1/org/users?limit=2&cursor={c}"),
            None => "/api/v1/org/users?limit=2".to_string(),
        };
        let (s, v, h) = f.raw(Method::GET, &path, Some(&o.lan), None, None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(
            v["meta"]["request_id"].as_str(),
            h.get("x-request-id").and_then(|x| x.to_str().ok()),
            "meta mang đúng mã request"
        );
        assert_eq!(v["meta"]["limit"], 2);
        assert!(
            v["data"].as_array().map_or(0, Vec::len) <= 2,
            "một trang không vượt limit"
        );
        for u in v["data"].as_array().cloned().unwrap_or_default() {
            seen.push(str_of(&u["display_name"]));
        }
        cursor = v["meta"]["next_cursor"].as_str().map(str::to_string);
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(seen, vec!["An", "Bình", "Chi", "Lan"], "đủ, không trùng, đúng thứ tự");
    let (s, v) = f.get("/api/v1/org/users?cursor=khong-phai-con-tro", &o.lan).await;
    assert_eq!((s, code(&v)), (StatusCode::UNPROCESSABLE_ENTITY, "PAGE.CURSOR_INVALID"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_a_revoked_session_gets_no_replay_and_the_handler_refuses_it() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let body = json!({ "name": "Trước khi đăng xuất" });
    let (s, _, _) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(body.clone()),
            Some("thu-hoi-000001"),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, _) = f.call(Method::POST, "/api/v1/auth/logout", Some(&o.root), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v, h) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(body),
            Some("thu-hoi-000001"),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.SESSION_REVOKED"));
    assert!(
        h.get("idempotency-replayed").is_none(),
        "phiên đã thu hồi không nhận lại kết quả cũ"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_the_same_key_in_another_working_enterprise_is_a_different_request() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // Lan cũng là quản lý của công ty con JP.
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{}/invitations", o.ws),
            Some(&o.root),
            json!({ "email": "lan@me.vn", "display_name": "Lan", "role": "MANAGER", "enterprise_id": o.jp }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, v) = f
        .post(
            "/api/v1/auth/login",
            None,
            json!({ "email": "lan@me.vn", "password": o.pw }),
        )
        .await;
    let lan = str_of(&v["access_token"]);
    let body = json!({ "email": "moi@me.vn", "display_name": "Người mới", "role": "VIEWER" });
    let (s, v, _) = f
        .raw(
            Method::POST,
            "/api/v1/org/invitations",
            Some(&lan),
            Some(body.clone()),
            Some("doi-phap-nhan-1"),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, v) = f
        .post(
            "/api/v1/auth/switch-enterprise",
            Some(&lan),
            json!({ "enterprise_id": o.jp }),
        )
        .await;
    let lan_jp = str_of(&v["access_token"]);
    let (s, v, _) = f
        .raw(
            Method::POST,
            "/api/v1/org/invitations",
            Some(&lan_jp),
            Some(body),
            Some("doi-phap-nhan-1"),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::UNPROCESSABLE_ENTITY, "IDEMPOTENCY.KEY_REUSED"),
        "không được báo 'đã làm' cho một thao tác ở pháp nhân khác"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_keys_belong_to_one_user_and_an_unknown_outcome_is_never_rerun() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // Hai người dùng cùng một khoá: hai thao tác riêng, cả hai đều chạy.
    let (s1, v1, _) = f
        .raw(
            Method::POST,
            "/api/v1/org/invitations",
            Some(&o.lan),
            Some(json!({ "email": "a1@me.vn", "display_name": "A1", "role": "VIEWER" })),
            Some("khoa-chung-0001"),
        )
        .await;
    let (s2, v2, _) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(json!({ "name": "W2" })),
            Some("khoa-chung-0001"),
        )
        .await;
    assert_eq!((s1, s2), (StatusCode::CREATED, StatusCode::CREATED), "{v1} {v2}");

    // Lần trước không rõ kết quả (tiến trình chết sau khi ghi): không chạy lại.
    let mut tx = ok(f.db.admin(&f.grant, "test.stale").await);
    ok(sqlx::query(
        "UPDATE idempotency_keys SET state = 'in_progress', locked_until = now() - interval '1 minute', response = NULL \
          WHERE key = 'khoa-chung-0001' AND subject_kind = 'platform_admin'",
    )
    .execute(tx.conn())
    .await);
    ok(tx.commit().await);
    let (s, v, _) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(json!({ "name": "W2" })),
            Some("khoa-chung-0001"),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "IDEMPOTENCY.OUTCOME_UNKNOWN"));
    assert_eq!(f.count("SELECT count(*) FROM workspaces WHERE name = 'W2'").await, 1);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k13_two_concurrent_sends_with_one_key_create_one_row() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let send = || {
        f.raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(json!({ "name": "Bấm hai lần" })),
            Some("bam-hai-lan-01"),
        )
    };
    let (a, b) = tokio::join!(send(), send());
    for s in [a.0, b.0] {
        assert!(s == StatusCode::CREATED || s == StatusCode::CONFLICT, "{s}");
    }
    assert!(a.0 == StatusCode::CREATED || b.0 == StatusCode::CREATED);
    assert_eq!(
        f.count("SELECT count(*) FROM workspaces WHERE name = 'Bấm hai lần'")
            .await,
        1
    );
    // Thân quá 1 MiB: từ chối trước handler.
    let big = json!({ "name": "x".repeat(kaori_auth::idempotency::MAX_BODY) });
    let (s, v, _) = f
        .raw(
            Method::POST,
            "/api/v1/platform/workspaces",
            Some(&o.root),
            Some(big),
            Some("qua-lon-000001"),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::PAYLOAD_TOO_LARGE, "HTTP.BODY_TOO_LARGE"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn every_route_the_spec_marks_as_signed_in_refuses_a_request_without_a_token() {
    // Đặc tả và hành vi thật phải nói cùng một điều về xác thực: route khai
    // `bearer` mà handler quên bộ trích phiên thì giao diện tưởng route cần
    // đăng nhập trong khi ai cũng gọi được.
    let f = fixture().await;
    let spec = serde_json::to_value(kaori_server::openapi()).unwrap_or_default();
    let mut checked = 0;
    for (path, item) in spec["paths"].as_object().into_iter().flatten() {
        for (method, op) in item.as_object().into_iter().flatten() {
            let Ok(m) = method.to_uppercase().parse::<Method>() else {
                continue;
            };
            let url = path
                .split('/')
                .map(|seg| {
                    if seg.starts_with('{') {
                        Uuid::now_v7().to_string()
                    } else {
                        seg.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("/");
            let secured = op["security"].as_array().is_some_and(|s| !s.is_empty());
            let key = (m == Method::POST && !path.starts_with("/api/v1/auth/")).then(|| Uuid::now_v7().to_string());
            let (status, v, _) = f.raw(m.clone(), &url, None, None, key.as_deref()).await;
            if secured {
                assert_eq!(
                    status,
                    StatusCode::UNAUTHORIZED,
                    "{method} {path} khai cần đăng nhập: {v}"
                );
            } else {
                assert_ne!(status, StatusCode::UNAUTHORIZED, "{method} {path} khai công khai: {v}");
            }
            checked += 1;
        }
    }
    assert!(checked >= 30, "{checked}");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_staff_invitation_is_resent_until_it_is_accepted() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (s, v) = f
        .post(
            "/api/v1/platform/admins/invitations",
            Some(&o.root),
            json!({ "email": "csm@kaori.vn", "display_name": "CSM", "role": "CSM", "workspace_ids": [o.ws] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let admin = str_of(&v["admin_id"]);
    let first = str_of(&v["invitation"]["token"]);
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/admins/{admin}/invitation"),
            Some(&o.root),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let fresh = str_of(&v["token"]);
    assert_ne!(first, fresh, "token mới");
    let policies = f.current_policies("platform").await;
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": first, "password": o.pw, "accepted_policy_versions": policies }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::NOT_FOUND, "AUTH.INVITATION_INVALID"),
        "token cũ hết hiệu lực"
    );
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": fresh, "password": o.pw, "accepted_policy_versions": policies }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/admins/{admin}/invitation"),
            Some(&o.root),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::CONFLICT, "đã nhận thì không phát lại: {v}");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_full_spec_with_the_platform_area_is_only_for_signed_in_staff() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let get = |token: Option<String>| {
        let mut req = Request::builder().uri("/api/v1/platform/openapi.json");
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        f.app.clone().oneshot(ok(req.body(Body::empty())))
    };
    let resp = ok(get(None).await);
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED, "không đăng nhập");
    let resp = ok(get(Some(o.lan.clone())).await);
    assert_eq!(
        resp.status(),
        StatusCode::FORBIDDEN,
        "người dùng doanh nghiệp không phải nhân viên Kaori"
    );
    let resp = ok(get(Some(o.root.clone())).await);
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = ok(resp.into_body().collect().await).to_bytes();
    assert_eq!(
        String::from_utf8_lossy(&bytes),
        ok(kaori_server::openapi_json()),
        "nhân viên nhận bản đầy đủ"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn login_is_rate_limited_per_address_and_auth_bodies_are_capped() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let login = |ip: [u8; 4]| {
        let mut req = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "email": "lan@me.vn", "password": "sai-mat-khau" }).to_string(),
            ))
            .unwrap_or_else(|e| panic!("{e}"));
        req.extensions_mut()
            .insert(axum::extract::ConnectInfo(std::net::SocketAddr::from((ip, 40000))));
        f.app.clone().oneshot(req)
    };
    let limit = kaori_auth::AuthConfig::default().rate_per_min;
    for _ in 0..limit {
        let resp = ok(login([203, 0, 113, 7]).await);
        assert_ne!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
    }
    let resp = ok(login([203, 0, 113, 7]).await);
    assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(resp.headers().get(header::RETRY_AFTER).is_some());
    let bytes = ok(resp.into_body().collect().await).to_bytes();
    let v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    assert_eq!(code(&v), "AUTH.RATE_LIMITED");
    let resp = ok(login([198, 51, 100, 9]).await);
    assert_ne!(
        resp.status(),
        StatusCode::TOO_MANY_REQUESTS,
        "địa chỉ khác không bị chặn"
    );

    let big = json!({ "email": "x@me.vn", "password": "x".repeat(kaori_auth::routes::MAX_BODY) });
    let (s, v) = f.post("/api/v1/auth/login", None, big).await;
    assert_eq!((s, code(&v)), (StatusCode::PAYLOAD_TOO_LARGE, "HTTP.BODY_TOO_LARGE"));
    let _ = o;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn every_public_auth_route_is_limited_by_its_own_group() {
    // Mỗi route nhận `limit` request từ một địa chỉ, request kế tiếp bị 429.
    // Nhóm đăng nhập và nhóm làm mới token là hai xô riêng.
    let f = fixture().await;
    let per_min = kaori_auth::AuthConfig::default().rate_per_min;
    let send = |method: Method, uri: String, ip: [u8; 4]| {
        let mut req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))
            .unwrap_or_else(|e| panic!("{e}"));
        req.extensions_mut()
            .insert(axum::extract::ConnectInfo(std::net::SocketAddr::from((ip, 40000))));
        f.app.clone().oneshot(req)
    };
    let cases: [(Method, String, u32, [u8; 4]); 8] = [
        (Method::POST, "/api/v1/auth/login".into(), per_min, [198, 18, 0, 1]),
        (
            Method::POST,
            "/api/v1/auth/platform/login".into(),
            per_min,
            [198, 18, 0, 2],
        ),
        (Method::POST, "/api/v1/auth/mfa/verify".into(), per_min, [198, 18, 0, 3]),
        (
            Method::POST,
            "/api/v1/auth/invitations/accept".into(),
            per_min,
            [198, 18, 0, 4],
        ),
        (Method::POST, "/api/v1/auth/mfa/enroll".into(), per_min, [198, 18, 0, 5]),
        (
            Method::POST,
            "/api/v1/auth/refresh".into(),
            per_min * 10,
            [198, 18, 0, 6],
        ),
        (
            Method::GET,
            "/api/v1/auth/policies/current".into(),
            per_min * 10,
            [198, 18, 0, 7],
        ),
        (
            Method::GET,
            format!("/api/v1/auth/policies/{}", Uuid::now_v7()),
            per_min * 10,
            [198, 18, 0, 8],
        ),
    ];
    for (method, uri, limit, ip) in cases {
        for _ in 0..limit {
            let resp = ok(send(method.clone(), uri.clone(), ip).await);
            assert_ne!(resp.status(), StatusCode::TOO_MANY_REQUESTS, "{method} {uri} chặn sớm");
        }
        let resp = ok(send(method.clone(), uri.clone(), ip).await);
        assert_eq!(
            resp.status(),
            StatusCode::TOO_MANY_REQUESTS,
            "{method} {uri} phải bị chặn sau {limit} lần"
        );
    }
    // Hết lượt đăng nhập nhưng vẫn làm mới token được (xô riêng).
    let resp = ok(send(Method::POST, "/api/v1/auth/refresh".into(), [198, 18, 0, 1]).await);
    assert_ne!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
    // Đăng xuất không bị giới hạn: cần phiên, không băm mật khẩu.
    for _ in 0..(per_min + 5) {
        let resp = ok(send(Method::POST, "/api/v1/auth/logout".into(), [198, 18, 0, 9]).await);
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn only_a_super_admin_sees_the_queue_and_handles_dead_jobs_with_an_audit_trail() {
    use kaori_infra::{JobQueue, NewJob};
    let f = fixture().await;
    let o = setup_org(&f).await;
    // Hai việc hết lượt thử (tối đa 1 lần) nằm trong hàng đợi lỗi.
    let q = kaori_db::PgQueue::new(f.db.clone(), &f.grant, 1);
    let mut dead = Vec::new();
    for _ in 0..2 {
        let id = ok(q
            .enqueue(NewJob::new(
                o.p.clone(),
                "test.dead",
                json!({ "bi_mat": "khong-tra-ra" }),
            ))
            .await);
        let job = ok(ok(q.receive(Duration::from_secs(30)).await).ok_or("không nhận được việc"));
        assert_eq!(job.id, id);
        ok(q.nack(&job, "lỗi thử").await);
        dead.push(id);
    }

    // Không đăng nhập: 401. Người dùng doanh nghiệp, nhân viên không phải SUPER_ADMIN: 403.
    let (s, _) = f.call(Method::GET, "/api/v1/platform/queue", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = f.get("/api/v1/platform/queue", &o.lan).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "người dùng doanh nghiệp");
    let (s, v) = f
        .post(
            "/api/v1/platform/admins/invitations",
            Some(&o.root),
            json!({ "email": "csm@kaori.vn", "display_name": "CSM", "role": "CSM", "workspace_ids": [o.ws] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let platform_policies = f.current_policies("platform").await;
    let (a, r) = f
        .accept(&str_of(&v["invitation"]["token"]), &o.pw, &platform_policies)
        .await;
    let csm = f.enable_mfa(&a, &r, &o.pw).await;
    let (s, _) = f.get("/api/v1/platform/queue", &csm).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "CSM không xem hàng đợi của mọi tenant");
    let (s, _) = f
        .post(
            &format!("/api/v1/platform/queue/dead/{}/requeue", dead[0]),
            Some(&csm),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/platform/queue/dead/{}", dead[1]),
            Some(&csm),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // SUPER_ADMIN thấy số liệu và việc lỗi, không thấy nội dung việc.
    let (s, v) = f.get("/api/v1/platform/queue", &o.root).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["stats"]["dead"], json!(2), "{v}");
    let ids: Vec<String> = v["dead"]
        .as_array()
        .map(|a| a.iter().map(|d| str_of(&d["id"])).collect())
        .unwrap_or_default();
    assert_eq!(ids, dead, "cũ nhất trước");
    assert_eq!(v["dead"][0]["reason"], json!("lỗi thử"));
    assert!(!v.to_string().contains("khong-tra-ra"), "không lộ nội dung việc: {v}");

    // Giao lại việc thứ nhất, bỏ việc thứ hai; lần sau là 404. Mỗi việc một dòng kiểm toán.
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/queue/dead/{}/requeue", dead[0]),
            Some(&o.root),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/platform/queue/dead/{}", dead[1]),
            Some(&o.root),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    for (method, path) in [
        (Method::POST, format!("/api/v1/platform/queue/dead/{}/requeue", dead[0])),
        (Method::DELETE, format!("/api/v1/platform/queue/dead/{}", dead[1])),
        (
            Method::POST,
            format!("/api/v1/platform/queue/dead/{}/requeue", Uuid::now_v7()),
        ),
    ] {
        let (s, v) = f.call(method, &path, Some(&o.root), None).await;
        assert_eq!(
            (s, code(&v)),
            (StatusCode::NOT_FOUND, "QUEUE.DEAD_JOB_NOT_FOUND"),
            "{path}"
        );
    }
    let (s, v) = f.get("/api/v1/platform/queue", &o.root).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        (v["stats"]["dead"].clone(), v["stats"]["ready"].clone()),
        (json!(0), json!(1)),
        "{v}"
    );
    let job = ok(ok(q.receive(Duration::from_secs(30)).await).ok_or("việc giao lại phải chạy được"));
    assert_eq!(
        (job.id.as_str(), job.attempt),
        (dead[0].as_str(), 1),
        "giao lại với lượt thử mới"
    );
    for (action, job) in [
        ("platform.queue_requeue", &dead[0]),
        ("platform.queue_discard", &dead[1]),
    ] {
        let n = f
            .count(&format!(
                "SELECT count(*) FROM audit_log WHERE action = '{action}' AND details->>'job_id' = '{job}' \
                 AND details->>'tenant_id' = '{}' AND details->>'kind' = 'test.dead'",
                o.p
            ))
            .await;
        assert_eq!(n, 1, "{action}");
    }
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k6_concurrent_queue_actions_do_not_exhaust_the_admin_pool() {
    // Kho quản trị của fixture chỉ có 2 kết nối. Mỗi thao tác giao lại phải chạy
    // trên MỘT kết nối (kiểm toán và thao tác cùng giao dịch); giữ một kết nối
    // rồi xin thêm kết nối thứ hai thì bốn lệnh song song kẹt nhau tới hết hạn chờ.
    use kaori_infra::{JobQueue, NewJob};
    let f = fixture().await;
    let o = setup_org(&f).await;
    let q = kaori_db::PgQueue::new(f.db.clone(), &f.grant, 1);
    let mut dead = Vec::new();
    for _ in 0..4 {
        let id = ok(q.enqueue(NewJob::new(o.p.clone(), "test.dead", json!({}))).await);
        let job = ok(ok(q.receive(Duration::from_secs(30)).await).ok_or("không nhận được việc"));
        ok(q.nack(&job, "lỗi thử").await);
        dead.push(id);
    }
    let started = Instant::now();
    let path = |i: usize| format!("/api/v1/platform/queue/dead/{}/requeue", dead[i]);
    let (p0, p1, p2, p3) = (path(0), path(1), path(2), path(3));
    let (a, b, c, d) = tokio::join!(
        f.post(&p0, Some(&o.root), Value::Null),
        f.post(&p1, Some(&o.root), Value::Null),
        f.post(&p2, Some(&o.root), Value::Null),
        f.post(&p3, Some(&o.root), Value::Null),
    );
    let statuses = [a.0, b.0, c.0, d.0];
    assert!(statuses.iter().all(|s| *s == StatusCode::NO_CONTENT), "{statuses:?}");
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "không kẹt kho kết nối: {:?}",
        started.elapsed()
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_permission_catalog_lists_core_and_module_permissions_with_what_the_caller_holds() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (_, viewer_token) = o.org_invite(&f, "xem@me.vn", "VIEWER").await;
    let (viewer, _) = f.accept(&viewer_token, &o.pw, &o.policies).await;
    let granted = |v: &Value, code: &str| {
        v.as_array()
            .and_then(|a| a.iter().find(|p| p["code"] == code))
            .map(|p| (p["module"].clone(), p["granted"].clone()))
    };
    // Nhân viên Kaori không dùng cổng doanh nghiệp.
    let (s, v) = f.get("/api/v1/org/permissions", &o.root).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.WRONG_PORTAL"));
    let (s, v) = f.get("/api/v1/org/permissions", &o.lan).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(granted(&v, "org.users.manage"), Some((json!("org"), json!(true))));
    assert_eq!(granted(&v, "sample.write"), Some((json!("sample"), json!(true))));
    let (s, v) = f.get("/api/v1/org/permissions", &viewer).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(granted(&v, "sample.read"), Some((json!("sample"), json!(true))));
    assert_eq!(granted(&v, "sample.write"), Some((json!("sample"), json!(false))));
    assert_eq!(granted(&v, "org.users.manage"), Some((json!("org"), json!(false))));
    // Module chạy trong tiến trình thật: VIEWER đọc được, không ghi được.
    let (s, _) = f.get("/api/v1/sample/items", &viewer).await;
    assert_eq!(s, StatusCode::OK);
    let (s, v) = f
        .post("/api/v1/sample/items", Some(&viewer), json!({ "name": "Không được" }))
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.PERMISSION_DENIED"));
    f.drop_schema().await;
}

// ---------------------------------------------------------------- B6.3a: người quản lý đầu tiên (D21, D22)

impl Fixture {
    /// Chạy một câu lệnh trên giao dịch quản trị (dựng trạng thái mà API không cho dựng, để thử chỗ chặn).
    async fn exec(&self, sql: &str) {
        let mut tx = ok(self.db.admin(&self.grant, "test.exec").await);
        ok(sqlx::query(sql).execute(tx.conn()).await);
        ok(tx.commit().await);
    }
}

/// Cấp thẳng cho `user` quyền MANAGER đầy đủ ở `ent`, do SUPER_ADMIN gốc cấp.
fn grant_sql(user: &str, ent: &str) -> String {
    format!(
        "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role, granted_by) \
         VALUES (gen_random_uuid(), '{user}', '{ent}', 'MANAGER', (SELECT id FROM platform_admins WHERE email = 'root@kaori.vn'))"
    )
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn b6_sec_19_staff_invite_only_a_whole_enterprise_first_manager() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let ipath = format!("/api/v1/platform/workspaces/{}/invitations", o.ws);
    // Vai khác MANAGER, hoặc kèm chi nhánh: không được.
    let (s, v) = f
        .post(
            &ipath,
            Some(&o.root),
            json!({ "email": "v@con.jp", "display_name": "V", "role": "VIEWER", "enterprise_id": o.jp }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::UNPROCESSABLE_ENTITY, "PLATFORM.ROLE_NOT_ALLOWED")
    );
    let (s, _) = f
        .post(
            &ipath,
            Some(&o.root),
            json!({ "email": "v@con.jp", "display_name": "V", "role": "MANAGER", "enterprise_id": o.jp, "branch_id": o.jp }),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "thân không còn trường chi nhánh");
    // P đã có Lan: nhân viên không mời thêm người quản lý.
    let (s, v) = f
        .post(
            &ipath,
            Some(&o.root),
            json!({ "email": "m2@me.vn", "display_name": "M2", "role": "MANAGER", "enterprise_id": o.p }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "PLATFORM.FIRST_MANAGER_ONLY"));
    // Kể cả khi người quản lý duy nhất bị giới hạn chi nhánh (D21 tính mọi người quản lý đang hoạt động).
    let (_, b) = f
        .post(
            &format!("/api/v1/platform/enterprises/{}/branches", o.p),
            Some(&o.root),
            json!({ "code": "HN", "name": "Hà Nội" }),
        )
        .await;
    f.exec(&format!(
        "UPDATE user_enterprise_grants SET branch_id = '{}' WHERE user_id = '{}' AND enterprise_id = '{}'",
        str_of(&b["id"]),
        o.lan_id,
        o.p
    ))
    .await;
    let (s, v) = f
        .post(
            &ipath,
            Some(&o.root),
            json!({ "email": "m3@me.vn", "display_name": "M3", "role": "MANAGER", "enterprise_id": o.p }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "PLATFORM.FIRST_MANAGER_ONLY"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d21_a_second_first_manager_invitation_replaces_the_first() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (first, first_token) = o.invite(&f, "go-nham@con.jp", "MANAGER", &o.jp).await;
    let (_, second_token) = o.invite(&f, "dung@con.jp", "MANAGER", &o.jp).await;
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM user_enterprise_grants WHERE user_id = '{first}' AND revoked_at IS NULL"
        ))
        .await,
        0,
        "grant của lời mời đầu bị thu hồi"
    );
    assert_eq!(
        f.count("SELECT count(*) FROM audit_log WHERE action = 'platform.first_manager_superseded'")
            .await,
        1,
        "lần thay lời mời để lại dấu vết"
    );
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": first_token, "password": o.pw }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "AUTH.INVITATION_INVALID"));
    f.accept(&second_token, &o.pw, &o.policies).await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d21_a_staff_invitation_accepted_after_the_company_got_a_manager_is_refused() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (kenji, token) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    // JP có người quản lý đang hoạt động bằng đường khác (dựng thẳng: Lan).
    f.exec(&grant_sql(&o.lan_id, &o.jp)).await;
    // Phát lại cũng không được.
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/users/{kenji}/invitation"),
            Some(&o.root),
            Value::Null,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "PLATFORM.FIRST_MANAGER_ONLY"));
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": token, "password": o.pw, "accepted_policy_versions": o.policies }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "AUTH.INVITATION_SUPERSEDED"),
        "{v}"
    );
    // Lần thu hồi được lưu dù request trả lỗi; tài khoản không bị kích hoạt.
    for (sql, want) in [
        (
            format!("SELECT count(*) FROM user_enterprise_grants WHERE user_id = '{kenji}' AND revoked_at IS NULL"),
            0,
        ),
        (
            format!("SELECT count(*) FROM invitations WHERE subject_id = '{kenji}' AND revoked_at IS NOT NULL"),
            1,
        ),
        (
            format!("SELECT count(*) FROM users WHERE id = '{kenji}' AND status = 'invited'"),
            1,
        ),
        (
            format!(
                "SELECT count(*) FROM audit_log WHERE action = 'auth.invitation_superseded' AND enterprise_id = '{}'",
                o.jp
            ),
            1,
        ),
        (
            "SELECT count(*) FROM audit_log WHERE action = 'auth.invitation_accept' AND outcome = 'denied'".to_string(),
            1,
        ),
    ] {
        assert_eq!(f.count(&sql).await, want, "{sql}");
    }
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d21_accepting_keeps_only_grants_where_the_company_has_no_manager_yet() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{}/enterprises", o.ws),
            Some(&o.root),
            json!({ "legal_name": "Con Hàn", "country_code": "KR", "base_currency": "KRW", "parent_enterprise_id": o.p }),
        )
        .await;
    let kr = str_of(&v["id"]);
    let (kenji, token) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    f.exec(&grant_sql(&kenji, &kr)).await;
    f.exec(&grant_sql(&o.lan_id, &o.jp)).await;
    f.accept(&token, &o.pw, &o.policies).await;
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM user_enterprise_grants WHERE user_id = '{kenji}' AND enterprise_id = '{}' AND revoked_at IS NOT NULL",
            o.jp
        ))
        .await,
        1,
        "grant ở JP (đã có quản lý) bị thu hồi"
    );
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM user_enterprise_grants WHERE user_id = '{kenji}' AND enterprise_id = '{kr}' AND revoked_at IS NULL"
        ))
        .await,
        1,
        "grant ở KR còn"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d21_accepting_and_granting_a_manager_at_the_same_time_leave_one_manager() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (_, token) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    let ipath = format!("/api/v1/platform/workspaces/{}/invitations", o.ws);
    let accept = json!({ "token": token, "password": o.pw, "accepted_policy_versions": o.policies });
    let grant = json!({ "email": "lan@me.vn", "display_name": "Lan", "role": "MANAGER", "enterprise_id": o.jp });
    let ((s1, v1), (s2, v2)) = tokio::join!(
        f.post("/api/v1/auth/invitations/accept", None, accept),
        f.post(&ipath, Some(&o.root), grant),
    );
    // Một trong hai thắng; không bao giờ cả hai.
    assert!(s1.is_success() != s2.is_success(), "{s1} {v1} / {s2} {v2}");
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM user_enterprise_grants g JOIN users u ON u.id = g.user_id \
              WHERE g.enterprise_id = '{}' AND g.role = 'MANAGER' AND g.revoked_at IS NULL AND u.status = 'active'",
            o.jp
        ))
        .await,
        1
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d22_staff_may_grant_an_active_account_but_never_take_a_pending_one() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let ipath = format!("/api/v1/platform/workspaces/{}/invitations", o.ws);
    // Lan mời một người ở P trước (sau khi Lan có quyền mới thì token của Lan phải làm mới).
    let (tre, _) = o.org_invite(&f, "tre@me.vn", "VIEWER").await;
    // Lan đang hoạt động: chỉ được cấp quyền ở JP, không có token.
    let (s, v) = f
        .post(
            &ipath,
            Some(&o.root),
            json!({ "email": "lan@me.vn", "display_name": "Lan", "role": "MANAGER", "enterprise_id": o.jp }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert!(v["invitation"].is_null(), "{v}");
    assert_eq!(
        f.count("SELECT count(*) FROM audit_log WHERE action = 'platform.first_manager_grant'")
            .await,
        2,
        "D27: một dòng cho mỗi pháp nhân của workspace (P, JP)"
    );
    // Tài khoản đang chờ (Lan mời ở P): nhân viên không được nhận lại token.
    let (_, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{}/enterprises", o.ws),
            Some(&o.root),
            json!({ "legal_name": "Con Hàn", "country_code": "KR", "base_currency": "KRW" }),
        )
        .await;
    let kr = str_of(&v["id"]);
    let (s, v) = f
        .post(
            &ipath,
            Some(&o.root),
            json!({ "email": "tre@me.vn", "display_name": "Trẻ", "role": "MANAGER", "enterprise_id": kr }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "PLATFORM.FIRST_MANAGER_ONLY"));
    // Phát lại lời mời của tài khoản do doanh nghiệp mời: không được.
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/users/{tre}/invitation"),
            Some(&o.root),
            Value::Null,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "PLATFORM.FIRST_MANAGER_ONLY"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_branch_manager_does_not_count_as_another_manager_when_the_last_full_one_leaves() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (_, b) = f
        .post(
            &format!("/api/v1/platform/enterprises/{}/branches", o.p),
            Some(&o.root),
            json!({ "code": "HN", "name": "Hà Nội" }),
        )
        .await;
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "hn@me.vn", "display_name": "Quản lý HN", "role": "MANAGER", "branch_id": str_of(&b["id"]) }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    f.accept(&str_of(&v["invitation"]["token"]), &o.pw, &o.policies).await;
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{}/grants/{}", o.lan_id, o.p),
            Some(&o.lan),
            None,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "ORG.LAST_MANAGER"), "{v}");
    f.drop_schema().await;
}

/// Tạo thêm pháp nhân "Con Hàn" (KR) trong workspace của `o`.
async fn add_kr(f: &Fixture, o: &Org) -> String {
    let (s, v) = f
        .post(
            &format!("/api/v1/platform/workspaces/{}/enterprises", o.ws),
            Some(&o.root),
            json!({ "legal_name": "Con Hàn", "country_code": "KR", "base_currency": "KRW", "parent_enterprise_id": o.p }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    str_of(&v["id"])
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d21_resend_needs_every_grant_to_be_a_whole_enterprise_staff_manager_grant() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let kr = add_kr(&f, &o).await;
    let (kenji, _) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    let resend = format!("/api/v1/platform/users/{kenji}/invitation");
    // Một quyền do khách cấp ở KR (chưa có quản lý): không còn là người quản lý đầu tiên thuần.
    f.exec(&format!(
        "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role, granted_by) \
         VALUES (gen_random_uuid(), '{kenji}', '{kr}', 'VIEWER', '{}')",
        o.lan_id
    ))
    .await;
    let (s, v) = f.post(&resend, Some(&o.root), Value::Null).await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "PLATFORM.FIRST_MANAGER_ONLY"),
        "{v}"
    );
    f.exec(&format!(
        "UPDATE user_enterprise_grants SET revoked_at = now() WHERE user_id = '{kenji}' AND enterprise_id = '{kr}'"
    ))
    .await;
    // Quyền MANAGER bị giới hạn chi nhánh: cũng không.
    let (_, b) = f
        .post(
            &format!("/api/v1/platform/enterprises/{}/branches", o.jp),
            Some(&o.root),
            json!({ "code": "TK", "name": "Tokyo" }),
        )
        .await;
    let limit = |branch: String| {
        format!(
            "UPDATE user_enterprise_grants SET branch_id = {branch} WHERE user_id = '{kenji}' AND enterprise_id = '{}' AND revoked_at IS NULL",
            o.jp
        )
    };
    f.exec(&limit(format!("'{}'", str_of(&b["id"])))).await;
    let (s, v) = f.post(&resend, Some(&o.root), Value::Null).await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "PLATFORM.FIRST_MANAGER_ONLY"),
        "{v}"
    );
    // Trở lại quyền đầy đủ: phát lại được.
    f.exec(&limit("NULL".into())).await;
    let (s, v) = f.post(&resend, Some(&o.root), Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d21_accepting_waits_for_the_company_lock_and_sees_a_manager_granted_meanwhile() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (kenji, token) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    // Giữ khoá pháp nhân JP ở một giao dịch khác, như một lần cấp quyền D22 đang chạy.
    let mut hold = ok(f.db.admin(&f.grant, "test.hold").await);
    ok(
        sqlx::query(&format!("SELECT 1 FROM enterprises WHERE id = '{}' FOR UPDATE", o.jp))
            .execute(hold.conn())
            .await,
    );
    let accept = json!({ "token": token, "password": o.pw, "accepted_policy_versions": o.policies });
    let ((s, v), ()) = tokio::join!(f.post("/api/v1/auth/invitations/accept", None, accept), async {
        // Chờ tới khi bước nhận lời mời đứng đợi khoá pháp nhân (tối đa 20 giây).
        // Hỏi bằng chính kết nối đang giữ khoá: không cần thêm kết nối của pool.
        for _ in 0..200 {
            let waiting: i64 = ok(sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity WHERE wait_event_type = 'Lock' \
                  AND query LIKE '%FROM enterprises WHERE id = $1 FOR UPDATE%'",
            )
            .fetch_one(hold.conn())
            .await);
            if waiting > 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        ok(sqlx::query(&grant_sql(&o.lan_id, &o.jp)).execute(hold.conn()).await);
        ok(hold.commit().await);
    });
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "AUTH.INVITATION_SUPERSEDED"),
        "bước nhận lời mời phải chờ khoá rồi thấy người quản lý mới: {v}"
    );
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM users WHERE id = '{kenji}' AND status = 'invited'"
        ))
        .await,
        1
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d21_replacing_a_first_manager_never_touches_grants_the_customer_gave() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (_, b) = f
        .post(
            &format!("/api/v1/platform/enterprises/{}/branches", o.p),
            Some(&o.root),
            json!({ "code": "HN", "name": "Hà Nội" }),
        )
        .await;
    // Lan mời một quản lý chi nhánh còn chờ, rồi Lan bị vô hiệu hoá: P không còn ai đang hoạt động.
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "hn@me.vn", "display_name": "HN", "role": "MANAGER", "branch_id": str_of(&b["id"]) }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let hn = str_of(&v["user_id"]);
    f.exec(&format!(
        "UPDATE users SET status = 'disabled' WHERE id = '{}'",
        o.lan_id
    ))
    .await;
    o.invite(&f, "moi@me.vn", "MANAGER", &o.p).await;
    for (sql, want) in [
        (
            format!("SELECT count(*) FROM user_enterprise_grants WHERE user_id = '{hn}' AND revoked_at IS NULL"),
            1,
        ),
        (
            format!(
                "SELECT count(*) FROM invitations WHERE subject_id = '{hn}' AND used_at IS NULL AND revoked_at IS NULL"
            ),
            1,
        ),
        (
            "SELECT count(*) FROM audit_log WHERE action = 'platform.first_manager_superseded'".to_string(),
            0,
        ),
    ] {
        assert_eq!(f.count(&sql).await, want, "{sql}");
    }
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d26_an_expired_staff_invitation_still_blocks_customer_grants() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let (kenji, _) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    f.exec(&format!(
        "UPDATE invitations SET expires_at = now() - interval '1 minute' WHERE subject_id = '{kenji}'"
    ))
    .await;
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "kenji@con.jp", "display_name": "Kenji", "role": "VIEWER" }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "ORG.PENDING_STAFF_INVITATION"),
        "{v}"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d26_a_pending_account_is_only_touched_by_a_manager_of_all_its_companies() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // Kenji làm quản lý JP (có thể là tài khoản phụ của một nhân viên).
    let (_, kt) = o.invite(&f, "kenji@con.jp", "MANAGER", &o.jp).await;
    let (kenji, _) = f.accept(&kt, &o.pw, &o.policies).await;
    // Lan mời Yến ở P; Yến chưa nhận.
    let (yen, old) = o.org_invite(&f, "yen@me.vn", "VIEWER").await;
    // Kenji cấp thêm quyền cho Yến ở JP: bị từ chối, vì token của Yến nằm ở tay Lan.
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&kenji),
            json!({ "email": "yen@me.vn", "display_name": "Yến", "role": "VIEWER" }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "ORG.OUTSIDE_SCOPE"), "{v}");
    // Kenji phát lại lời mời của Yến: không thấy người này.
    let resend = format!("/api/v1/org/users/{yen}/invitation");
    let (s, v) = f.post(&resend, Some(&kenji), Value::Null).await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "USER.NOT_FOUND"), "{v}");
    // Lan phát lại được (lời mời hết hạn hay thất lạc); token cũ hết hiệu lực.
    let (s, v) = f.post(&resend, Some(&o.lan), Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let fresh = str_of(&v["token"]);
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": old, "password": o.pw }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "AUTH.INVITATION_INVALID"));
    f.accept(&fresh, &o.pw, &o.policies).await;
    // Tài khoản đã nhận lời mời thì không phát lại nữa.
    let (s, v) = f.post(&resend, Some(&o.lan), Value::Null).await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "USER.ALREADY_ACTIVE"), "{v}");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d27_staff_creating_a_company_and_its_first_manager_is_logged_for_every_company() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    let kr = add_kr(&f, &o).await;
    // P thấy ba lần tạo pháp nhân: P, JP, KR.
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM audit_log WHERE action = 'platform.enterprise_create' AND enterprise_id = '{}'",
            o.p
        ))
        .await,
        3
    );
    let (moi, _) = o.invite(&f, "moi@con.kr", "MANAGER", &kr).await;
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM audit_log WHERE action = 'org.user_invite' AND target_id = '{moi}' AND enterprise_id IN ('{}', '{}', '{kr}')",
            o.p, o.jp
        ))
        .await,
        3,
        "một dòng cho mỗi pháp nhân của workspace"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_pending_full_manager_can_be_revoked_and_two_full_managers_never_remove_each_other() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // Người quản lý còn chờ: thu hồi được.
    let (cho, _) = o.org_invite(&f, "cho@me.vn", "MANAGER").await;
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{cho}/grants/{}", o.p),
            Some(&o.lan),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    // Hai người quản lý đầy đủ thu hồi lẫn nhau cùng lúc: còn đúng một người.
    let (m2_id, m2_token) = o.org_invite(&f, "m2@me.vn", "MANAGER").await;
    let (m2, _) = f.accept(&m2_token, &o.pw, &o.policies).await;
    let (p1, p2) = (
        format!("/api/v1/org/users/{m2_id}/grants/{}", o.p),
        format!("/api/v1/org/users/{}/grants/{}", o.lan_id, o.p),
    );
    let (a, b) = tokio::join!(
        f.call(Method::DELETE, &p1, Some(&o.lan), None),
        f.call(Method::DELETE, &p2, Some(&m2), None),
    );
    assert!(a.0.is_success() != b.0.is_success(), "{a:?} / {b:?}");
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM user_enterprise_grants g JOIN users u ON u.id = g.user_id \
              WHERE g.enterprise_id = '{}' AND g.role = 'MANAGER' AND g.revoked_at IS NULL AND u.status = 'active'",
            o.p
        ))
        .await,
        1
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d26_the_token_holder_cannot_launder_grants_through_an_account_with_no_grants_left() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // X: tài khoản phụ của một nhân viên, người quản lý đầu tiên của pháp nhân trống KR.
    let kr = add_kr(&f, &o).await;
    let (_, xt) = o.invite(&f, "x@phu.vn", "MANAGER", &kr).await;
    let (x, _) = f.accept(&xt, &o.pw, &o.policies).await;
    // X mời Y (X cầm token), rồi thu hồi hết quyền của Y.
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&x),
            json!({ "email": "y@phu.vn", "display_name": "Y", "role": "VIEWER" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let y = str_of(&v["user_id"]);
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/api/v1/org/users/{y}/grants/{kr}"),
            Some(&x),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    // Lan được nhờ "thêm Y": bị từ chối, vì token đang ở tay người khác.
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&o.lan),
            json!({ "email": "y@phu.vn", "display_name": "Y", "role": "MANAGER" }),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "ORG.PENDING_FOREIGN_INVITATION"),
        "{v}"
    );
    assert_eq!(
        f.count(&format!(
            "SELECT count(*) FROM user_enterprise_grants WHERE user_id = '{y}' AND revoked_at IS NULL"
        ))
        .await,
        0
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d26_a_manager_takes_over_the_invitation_before_adding_grants() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // M2 (quản lý đầy đủ ở P) mời Yến; Lan muốn cấp thêm quyền cho Yến.
    let (_, m2t) = o.org_invite(&f, "m2@me.vn", "MANAGER").await;
    let (m2, _) = f.accept(&m2t, &o.pw, &o.policies).await;
    let (s, v) = f
        .post(
            "/api/v1/org/invitations",
            Some(&m2),
            json!({ "email": "yen@me.vn", "display_name": "Yến", "role": "VIEWER" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let yen = str_of(&v["user_id"]);
    let old = str_of(&v["invitation"]["token"]);
    let grant_more = json!({ "email": "yen@me.vn", "display_name": "Yến", "role": "ANALYST", "enterprise_id": o.p });
    let (s, v) = f
        .post("/api/v1/org/invitations", Some(&o.lan), grant_more.clone())
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "ORG.PENDING_FOREIGN_INVITATION"),
        "{v}"
    );
    // Lan phát lại (token của M2 hết hiệu lực), rồi mới cấp được — vẫn là ORG.ALREADY_GRANTED vì cùng pháp nhân.
    let (s, v) = f
        .post(
            &format!("/api/v1/org/users/{yen}/invitation"),
            Some(&o.lan),
            Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = f
        .post(
            "/api/v1/auth/invitations/accept",
            None,
            json!({ "token": old, "password": o.pw }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "AUTH.INVITATION_INVALID"));
    let (s, v) = f.post("/api/v1/org/invitations", Some(&o.lan), grant_more).await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "ORG.ALREADY_GRANTED"),
        "đã qua chốt lời mời: {v}"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn d26_resending_from_the_company_portal_needs_every_company_in_scope() {
    let f = fixture().await;
    let o = setup_org(&f).await;
    // Yến chờ lời mời của Lan ở P, và (dựng thẳng) có thêm quyền ở JP, ngoài phạm vi của Lan.
    let (yen, _) = o.org_invite(&f, "yen@me.vn", "VIEWER").await;
    f.exec(&format!(
        "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role, granted_by) \
         VALUES (gen_random_uuid(), '{yen}', '{}', 'VIEWER', '{}')",
        o.jp, o.lan_id
    ))
    .await;
    let (s, v) = f
        .post(
            &format!("/api/v1/org/users/{yen}/invitation"),
            Some(&o.lan),
            Value::Null,
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "ORG.OUTSIDE_SCOPE"), "{v}");
    // Tài khoản còn lời mời của nhân viên Kaori: doanh nghiệp không phát lại.
    let (tre, _) = o.org_invite(&f, "tre@me.vn", "VIEWER").await;
    f.exec(&format!(
        "UPDATE invitations SET created_by_kind = 'platform_admin', \
                created_by = (SELECT id FROM platform_admins WHERE email = 'root@kaori.vn') \
          WHERE subject_id = '{tre}'"
    ))
    .await;
    let (s, v) = f
        .post(
            &format!("/api/v1/org/users/{tre}/invitation"),
            Some(&o.lan),
            Value::Null,
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::CONFLICT, "ORG.PENDING_STAFF_INVITATION"),
        "{v}"
    );
    f.drop_schema().await;
}
