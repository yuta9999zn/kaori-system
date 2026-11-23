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
use kaori_db::{AdminGrant, Db, DbConfig, MIGRATOR};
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
    ok(MIGRATOR.run(&mut owner).await);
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
    };
    let app = kaori_server::app(
        HttpConfig {
            request_timeout: Duration::from_secs(30),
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
        let mut req = Request::builder().method(method).uri(path);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let req = match body {
            Some(b) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        };
        let resp = ok(self.app.clone().oneshot(ok(req)).await);
        let status = resp.status();
        let bytes = ok(resp.into_body().collect().await).to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    async fn post(&self, path: &str, token: Option<&str>, body: Value) -> (StatusCode, Value) {
        self.call(Method::POST, path, token, Some(body)).await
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
                &format!("/auth/policies/current?audience={audience}"),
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
                "/auth/invitations/accept",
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
            .post("/auth/mfa/enroll", Some(access), json!({ "password": password }))
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let secret = b32decode(v["secret"].as_str().unwrap_or_default());
        let (s, v) = self
            .post("/auth/mfa/confirm", Some(access), json!({ "code": totp(&secret) }))
            .await;
        assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
        let (s, v) = self
            .post("/auth/refresh", None, json!({ "refresh_token": refresh }))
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
    let again = kaori_admin::bootstrap_super_admin(&f.db, &f.grant, "ops2@kaori.vn", "Người khác").await;
    assert_eq!(
        again.err().map(|p| p.code.clone()).as_deref(),
        Some("PLATFORM.ALREADY_BOOTSTRAPPED")
    );
    let (ops, ops_refresh) = f.accept(&invite.token, &pw_ops, &[]).await;
    let (s, v) = f
        .post(
            "/auth/invitations/accept",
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
    let (s, v) = f.get("/platform/workspaces", &ops).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.MFA_REQUIRED"));
    let ops = f.enable_mfa(&ops, &ops_refresh, &pw_ops).await;

    // 2. Phát hành hai văn bản bắt buộc; chính người phát hành cũng phải đồng ý.
    let (s, v) = f
        .post(
            "/platform/policies/versions",
            Some(&ops),
            json!({ "versions": [
                { "document": "terms", "version": "1.0", "language": "vi", "body_md": "Điều khoản sử dụng Kaori, bản 1.0." },
                { "document": "privacy", "version": "1.0", "language": "vi", "body_md": "Chính sách quyền riêng tư Kaori, bản 1.0." }
            ] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = f.get("/platform/workspaces", &ops).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "POLICY.CONSENT_REQUIRED"));
    let policies = f.current_policies("enterprise").await;
    assert_eq!(policies.len(), 2);
    let (s, _) = f
        .post(
            "/auth/policies/consent",
            Some(&ops),
            json!({ "accepted_policy_versions": policies }),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);

    // 3. Tổ chức: workspace, công ty mẹ ở Việt Nam, công ty con ở Nhật, chi nhánh, phòng ban.
    let (s, v) = f
        .post(
            "/platform/workspaces",
            Some(&ops),
            json!({ "name": "Tập đoàn Sông Hồng" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let ws = str_of(&v["id"]);
    let (s, v) = f
        .post(
            &format!("/platform/workspaces/{ws}/enterprises"),
            Some(&ops),
            json!({ "legal_name": "Công ty CP Sông Hồng", "tax_code": "0101234567", "country_code": "vn", "base_currency": "vnd" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let parent = str_of(&v["id"]);
    let (s, v) = f
        .post(
            &format!("/platform/workspaces/{ws}/enterprises"),
            Some(&ops),
            json!({ "legal_name": "Song Hong Japan KK", "country_code": "JP", "base_currency": "JPY",
                    "locale": "ja-JP", "timezone": "Asia/Tokyo", "parent_enterprise_id": parent }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let jp = str_of(&v["id"]);
    let (s, v) = f
        .post(
            &format!("/platform/enterprises/{parent}/branches"),
            Some(&ops),
            json!({ "code": "HN", "name": "Chi nhánh Hà Nội" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = f
        .post(
            &format!("/platform/enterprises/{parent}/departments"),
            Some(&ops),
            json!({ "code": "FIN", "name": "Tài chính" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let finance = str_of(&v["id"]);
    let (_, list) = f.get(&format!("/platform/workspaces/{ws}/enterprises"), &ops).await;
    assert_eq!(list.as_array().map(Vec::len), Some(2));
    assert_eq!(
        f.count("SELECT count(*) FROM branches WHERE is_headquarters").await,
        2,
        "mỗi pháp nhân có trụ sở"
    );

    // 4. Mời người quản lý đầu tiên; người đó nhận lời mời, đồng ý chính sách, vào thẳng.
    let (s, v) = f
        .post(
            &format!("/platform/workspaces/{ws}/invitations"),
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
    let (s, me) = f.get("/auth/me", &mgr).await;
    assert_eq!(s, StatusCode::OK, "{me}");
    assert_eq!(me["grants"][0]["role"], "MANAGER");
    let (s, users) = f.get("/org/users", &mgr).await;
    assert_eq!(s, StatusCode::OK, "{users}");
    assert_eq!(users[0]["email"], "lan.tran@songhong.vn");

    // 5. Người quản lý mời nhân viên vào phòng tài chính.
    let (s, v) = f
        .post(
            "/org/invitations",
            Some(&mgr),
            json!({ "email": "minh@songhong.vn", "display_name": "Lê Minh", "role": "OPERATOR", "department_id": finance }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let staff_id = str_of(&v["user_id"]);
    let (staff, staff_refresh) = f.accept(&str_of(&v["invitation"]["token"]), &pw_staff, &policies).await;
    let (s, v) = f.get("/org/users", &staff).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.PERMISSION_DENIED"));
    let (s, v) = f
        .post(
            "/org/invitations",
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
            "/org/invitations",
            Some(&mgr),
            json!({ "email": "kenji@songhong.jp", "display_name": "Kenji", "role": "VIEWER", "enterprise_id": jp }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "ENTERPRISE.NOT_FOUND"));

    // 6. Thu hồi quyền: token của nhân viên hết hiệu lực ngay; quản lý cuối cùng không tự thu hồi được.
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/org/users/{staff_id}/grants/{parent}"),
            Some(&mgr),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    let (s, v) = f.get("/auth/me", &staff).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_STALE"));
    let (s, v) = f
        .post("/auth/refresh", None, json!({ "refresh_token": staff_refresh }))
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.NO_ENTERPRISE_ACCESS"));
    let (s, v) = f
        .call(
            Method::DELETE,
            &format!("/org/users/{manager_id}/grants/{parent}"),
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
        .post("/platform/workspaces", Some(&root), json!({ "name": "Khách A" }))
        .await;
    let ws = str_of(&v["id"]);
    let (_, v) = f
        .post(
            &format!("/platform/workspaces/{ws}/enterprises"),
            Some(&root),
            json!({ "legal_name": "Công ty A", "country_code": "VN", "base_currency": "VND" }),
        )
        .await;
    let ent = str_of(&v["id"]);

    // Một ADMIN chưa được gán workspace nào.
    let (s, v) = f
        .post(
            "/platform/admins/invitations",
            Some(&root),
            json!({ "email": "csm@kaori.vn", "display_name": "Chăm sóc khách", "role": "ADMIN" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let admin_id = str_of(&v["admin_id"]);
    let (a, r) = f.accept(&str_of(&v["invitation"]["token"]), &pw, &[]).await;
    let admin = f.enable_mfa(&a, &r, &pw).await;
    let (s, v) = f.get("/platform/workspaces", &admin).await;
    assert_eq!(
        (s, v.clone()),
        (StatusCode::OK, json!([])),
        "chưa gán thì không thấy workspace nào"
    );
    let (s, v) = f.get(&format!("/platform/workspaces/{ws}/enterprises"), &admin).await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "WORKSPACE.NOT_FOUND"));
    let (s, v) = f
        .post(
            "/platform/admins/invitations",
            Some(&admin),
            json!({ "email": "x@kaori.vn", "display_name": "X", "role": "ADMIN" }),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.PERMISSION_DENIED"));

    // SUPER_ADMIN gán: ADMIN thấy đúng workspace đó.
    let (s, _) = f
        .post(
            &format!("/platform/admins/{admin_id}/workspaces"),
            Some(&root),
            json!({ "workspace_id": ws }),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = f.get("/platform/workspaces", &admin).await;
    assert_eq!((s, v[0]["id"].clone()), (StatusCode::OK, json!(ws)));
    let (s, _) = f.get(&format!("/platform/workspaces/{ws}/enterprises"), &admin).await;
    assert_eq!(s, StatusCode::OK);

    // Người quản lý quên mật khẩu: ADMIN được gán phát token đặt lại; phiên cũ kết thúc.
    let (_, v) = f
        .post(
            &format!("/platform/workspaces/{ws}/invitations"),
            Some(&admin),
            json!({ "email": "giamdoc@khacha.vn", "display_name": "Giám đốc", "role": "MANAGER", "enterprise_id": ent }),
        )
        .await;
    let user = str_of(&v["user_id"]);
    let (old_access, _) = f.accept(&str_of(&v["invitation"]["token"]), &pw, &[]).await;
    let (s, v) = f
        .post(
            &format!("/platform/users/{user}/password-reset"),
            Some(&admin),
            json!({}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let new_pw = format!("Mat-khau-moi-{}", Uuid::now_v7().simple());
    let (s, v) = f
        .post(
            "/auth/invitations/accept",
            None,
            json!({ "token": str_of(&v["token"]), "password": new_pw }),
        )
        .await;
    assert_eq!(
        (s, v["status"].clone()),
        (StatusCode::OK, json!("password_reset")),
        "{v}"
    );
    let (s, v) = f.get("/auth/policies/pending", &old_access).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.SESSION_REVOKED"));
    let (s, v) = f
        .post(
            "/auth/login",
            None,
            json!({ "email": "giamdoc@khacha.vn", "password": new_pw }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");

    // Bỏ gán: ADMIN lại không thấy workspace.
    let (s, _) = f
        .call(
            Method::DELETE,
            &format!("/platform/admins/{admin_id}/workspaces/{ws}"),
            Some(&root),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = f
        .post(
            &format!("/platform/users/{user}/password-reset"),
            Some(&admin),
            json!({}),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::NOT_FOUND, "USER.NOT_FOUND"));
    f.drop_schema().await;
}
