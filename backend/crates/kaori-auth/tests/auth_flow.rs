//! Luồng xác thực trên Postgres thật, gọi qua HTTP như giao diện gọi.
//!
//! Mỗi ca dựng một schema trống, chạy toàn bộ migration, gieo một tập đoàn hai
//! pháp nhân, một người dùng, một nhân viên Kaori và hai văn bản chính sách.
//! Cần Postgres như các kiểm thử của kaori-db (hai biến môi trường và `--include-ignored`).

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use http_body_util::BodyExt;
use kaori_auth::crypto::{sha256_hex, SecretBox};
use kaori_auth::{Auth, AuthConfig, AuthService, JwtKeys, PlatformAuth};
use kaori_db::{AdminGrant, Db, DbConfig, MIGRATOR};
use kaori_http::contract::Contract;
use kaori_http::{wrap, HttpConfig};

/// Đặc tả `/auth/*`, dựng một lần cho cả tệp kiểm thử.
static CONTRACT: std::sync::LazyLock<Contract> = std::sync::LazyLock::new(|| {
    let mut api = kaori_auth::openapi();
    kaori_http::openapi::finish(&mut api);
    Contract::new(&api).unwrap_or_else(|e| panic!("{e}"))
});
use serde_json::{json, Value};
use sqlx::{Connection, PgConnection};
use tower::ServiceExt;
use uuid::Uuid;

struct Fixture {
    owner_url: String,
    app_url: String,
    user: Uuid,
    schema: String,
    db: Db,
    grant: AdminGrant,
    app: Router,
    ws: Uuid,
    parent: Uuid,
    sub: Uuid,
    user_email: String,
    admin_email: String,
    password: String,
    terms: Uuid,
    terms_v1: Uuid,
    privacy_v1: Uuid,
}

/// Tài khoản quản trị (thuộc vai `kaori_admin`, migration 0155) cho `AdminTx`.
fn admin_url_for(search_path: Option<&str>) -> String {
    let url = std::env::var("KAORI_TEST_ADMIN_DATABASE_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| panic!("thiếu biến môi trường KAORI_TEST_ADMIN_DATABASE_URL"));
    match search_path {
        Some(s) => {
            let sep = if url.contains('?') { '&' } else { '?' };
            format!("{url}{sep}options=-c%20search_path%3D{s}")
        }
        None => url,
    }
}

fn urls() -> (String, String) {
    let get = |k: &str| {
        std::env::var(k)
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| panic!("thiếu biến môi trường {k}"))
    };
    (get("KAORI_TEST_DATABASE_URL"), get("KAORI_TEST_APP_DATABASE_URL"))
}

fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e:?}"))
}

async fn fixture() -> Fixture {
    let (owner_url, app_url) = urls();
    let schema = format!("kaori_auth_test_{}", Uuid::now_v7().simple());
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
    let sep = if app_url.contains('?') { '&' } else { '?' };
    let app_url = format!("{app_url}{sep}options=-c%20search_path%3D{schema}");
    let (db, grant) =
        ok(Db::connect(&DbConfig::new(app_url.clone(), 4).with_admin(admin_url_for(Some(&schema)))).await);
    let grant = ok(grant.ok_or("thiếu kho quản trị"));

    let keys = ok(JwtKeys::from_pkcs8_base64(&ok(JwtKeys::generate_pkcs8_base64())));
    let mfa_box = ok(SecretBox::from_base64(&ok(SecretBox::generate_key_base64())));
    let svc = AuthService::new(db.clone(), grant.clone(), keys, mfa_box, AuthConfig::default());
    let probe = Router::new()
        .route(
            "/probe",
            get(|a: Auth| async move {
                Json(json!({ "ent": a.enterprise_id(), "scope": a.tenant().scope(), "role": a.role() }))
            }),
        )
        .route(
            "/platform-probe",
            get(|a: PlatformAuth| async move { Json(json!({ "role": a.role() })) }),
        )
        .with_state(svc.verifier());
    let app = wrap(
        kaori_auth::router(svc).merge(probe),
        HttpConfig {
            request_timeout: Duration::from_secs(20),
            cors_origins: Vec::new(),
        },
    );

    let password = format!("Kaori-thu-{}", Uuid::now_v7().simple());
    let hash = ok(kaori_auth::password::hash(password.clone()).await);
    let (ws, parent, sub) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let user = Uuid::now_v7();
    let (terms_v1, privacy_v1) = (Uuid::now_v7(), Uuid::now_v7());
    let user_email = format!("cfo.{}@tapdoan.vn", user.simple());
    let admin_email = format!("ops.{}@kaori.vn", user.simple());

    let mut tx = ok(db.admin(&grant, "test.seed").await);
    let c = tx.conn();
    ok(
        sqlx::query("INSERT INTO workspaces (id, name) VALUES ($1, 'Tập đoàn thử')")
            .bind(ws)
            .execute(&mut *c)
            .await,
    );
    for (id, parent_id, name) in [(parent, None, "Công ty mẹ"), (sub, Some(parent), "Công ty con")] {
        ok(sqlx::query(
            "INSERT INTO enterprises (id, workspace_id, parent_enterprise_id, legal_name, country_code, base_currency) \
             VALUES ($1, $2, $3, $4, 'VN', 'VND')",
        )
        .bind(id)
        .bind(ws)
        .bind(parent_id)
        .bind(name)
        .execute(&mut *c)
        .await);
    }
    ok(sqlx::query(
        "INSERT INTO users (id, workspace_id, email, display_name, password_hash, status) \
         VALUES ($1, $2, $3, 'Giám đốc tài chính', $4, 'active')",
    )
    .bind(user)
    .bind(ws)
    .bind(&user_email)
    .bind(&hash)
    .execute(&mut *c)
    .await);
    for (ent, role) in [(parent, "MANAGER"), (sub, "VIEWER")] {
        ok(sqlx::query(
            "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role) VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::now_v7())
        .bind(user)
        .bind(ent)
        .bind(role)
        .execute(&mut *c)
        .await);
    }
    ok(sqlx::query(
        "INSERT INTO platform_admins (id, email, display_name, password_hash, role) VALUES ($1, $2, 'Vận hành', $3, 'SUPER_ADMIN')",
    )
    .bind(Uuid::now_v7())
    .bind(&admin_email)
    .bind(&hash)
    .execute(&mut *c)
    .await);
    // Hai văn bản bắt buộc đã được migration 0156 gieo sẵn.
    let terms: Uuid = ok(
        sqlx::query_scalar("SELECT id FROM policy_documents WHERE code = 'terms'")
            .fetch_one(&mut *c)
            .await,
    );
    let privacy: Uuid = ok(
        sqlx::query_scalar("SELECT id FROM policy_documents WHERE code = 'privacy'")
            .fetch_one(&mut *c)
            .await,
    );
    publish(&mut tx, terms, terms_v1, "1.0", "now() - interval '1 day'", true).await;
    publish(&mut tx, privacy, privacy_v1, "1.0", "now() - interval '1 day'", true).await;
    ok(tx.commit().await);

    Fixture {
        owner_url,
        app_url,
        user,
        schema,
        db,
        grant,
        app,
        ws,
        parent,
        sub,
        user_email,
        admin_email,
        password,
        terms,
        terms_v1,
        privacy_v1,
    }
}

async fn publish(tx: &mut kaori_db::AdminTx, doc: Uuid, id: Uuid, version: &str, effective: &str, reconsent: bool) {
    let body = format!("Nội dung phiên bản {version}");
    ok(sqlx::query(&format!(
        "INSERT INTO policy_versions (id, document_id, version, language, body_md, content_sha256, effective_at, requires_reconsent) \
         VALUES ($1, $2, $3, 'vi', $4, $5, {effective}, $6)"
    ))
    .bind(id)
    .bind(doc)
    .bind(version)
    .bind(&body)
    .bind(sha256_hex(body.as_bytes()))
    .bind(reconsent)
    .execute(tx.conn())
    .await);
}

impl Fixture {
    async fn drop_schema(&self) {
        self.db.close().await;
        let mut c = ok(PgConnection::connect(&self.owner_url).await);
        ok(sqlx::raw_sql(&format!("DROP SCHEMA {} CASCADE", self.schema))
            .execute(&mut c)
            .await);
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value, HeaderMap) {
        let m = method.to_string();
        let mut req = Request::builder().method(method).uri(path);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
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
        // Route `/auth/*` phải đúng đặc tả (B4b); route thử của tệp này thì không có đặc tả.
        if path.starts_with("/auth/") {
            let content_type = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok());
            if let Err(e) = CONTRACT.check_response(&m, path, status.as_u16(), content_type, &v) {
                panic!("phản hồi lệch đặc tả: {e}\n{v}");
            }
            if status.is_success() {
                if let Err(e) = CONTRACT.check_request(&m, path, body.as_ref().unwrap_or(&Value::Null)) {
                    panic!("request được nhận nhưng lệch đặc tả: {e}");
                }
            }
        }
        // Phong bì thành công: kiểm thử đọc thẳng phần `data`.
        let v = v.get("data").cloned().unwrap_or(v);
        (status, v, headers)
    }

    async fn login(&self, extra: Value) -> (StatusCode, Value) {
        let mut body = json!({ "email": self.user_email, "password": self.password });
        if let (Some(b), Some(e)) = (body.as_object_mut(), extra.as_object()) {
            b.extend(e.clone());
        }
        let (s, v, _) = self.send(Method::POST, "/auth/login", None, Some(body)).await;
        (s, v)
    }

    /// Đăng nhập và đồng ý chính sách: trả access và refresh token dùng được ngay.
    async fn ready_session(&self) -> (String, String) {
        let (s, v) = self.login(json!({})).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let access = v["access_token"].as_str().unwrap_or_default().to_string();
        let refresh = v["refresh_token"].as_str().unwrap_or_default().to_string();
        let (s, v, _) = self
            .send(
                Method::POST,
                "/auth/policies/consent",
                Some(&access),
                Some(json!({ "accepted_policy_versions": [self.terms_v1, self.privacy_v1] })),
            )
            .await;
        assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
        (access, refresh)
    }

    async fn exec(&self, sql: &str) {
        let mut tx = ok(self.db.admin(&self.grant, "test.exec").await);
        ok(sqlx::raw_sql(sql).execute(tx.conn()).await);
        ok(tx.commit().await);
    }

    async fn refresh(&self, token: &str) -> (StatusCode, Value) {
        let (s, v, _) = self
            .send(
                Method::POST,
                "/auth/refresh",
                None,
                Some(json!({ "refresh_token": token })),
            )
            .await;
        (s, v)
    }

    async fn count(&self, sql: &str) -> i64 {
        let mut tx = ok(self.db.admin(&self.grant, "test.count").await);
        let n: i64 = ok(sqlx::query_scalar(sql).fetch_one(tx.conn()).await);
        ok(tx.rollback().await);
        n
    }
}

fn code(v: &Value) -> &str {
    v["code"].as_str().unwrap_or_default()
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_new_account_must_consent_before_anything_else_and_a_partial_consent_writes_nothing() {
    let f = fixture().await;
    let (s, v) = f.login(json!({})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["status"], "ok");
    assert_eq!(v["policy_consent_required"], true);
    assert_eq!(v["pending_policies"].as_array().map(Vec::len), Some(2));
    let access = v["access_token"].as_str().unwrap_or_default().to_string();

    // CS-08: mọi route khác trả POLICY.CONSENT_REQUIRED; route chính sách vẫn gọi được.
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "POLICY.CONSENT_REQUIRED"));
    let (s, _, _) = f.send(Method::GET, "/auth/me", Some(&access), None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, v, _) = f.send(Method::GET, "/auth/policies/pending", Some(&access), None).await;
    assert_eq!((s, v["policy_consent_required"].clone()), (StatusCode::OK, json!(true)));

    // Đồng ý thiếu một văn bản: từ chối, không ghi dòng nào.
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/policies/consent",
            Some(&access),
            Some(json!({ "accepted_policy_versions": [f.terms_v1] })),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::UNPROCESSABLE_ENTITY, "POLICY.CONSENT_MISSING")
    );
    assert_eq!(f.count("SELECT count(*) FROM user_policy_consents").await, 0);

    // Đồng ý đủ: chính token đó dùng được ngay, không cần đăng nhập lại.
    let (s, _, _) = f
        .send(
            Method::POST,
            "/auth/policies/consent",
            Some(&access),
            Some(json!({ "accepted_policy_versions": [f.terms_v1, f.privacy_v1] })),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["ent"], json!(f.parent));
    assert_eq!(
        v["scope"],
        json!([f.parent, f.sub]),
        "phạm vi gồm mọi pháp nhân được cấp quyền"
    );
    assert_eq!(v["role"], "MANAGER");
    assert_eq!(
        f.count("SELECT count(*) FROM user_policy_consents WHERE method = 'first_login' AND action = 'grant'")
            .await,
        2
    );
    assert_eq!(
        f.count("SELECT count(*) FROM audit_log WHERE action = 'policy.consent'")
            .await,
        1
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn wrong_password_and_unknown_email_look_the_same_and_repeated_failures_lock_the_account() {
    let f = fixture().await;
    let (s1, v1, _) = f
        .send(
            Method::POST,
            "/auth/login",
            None,
            Some(json!({ "email": "khong.co@ai.vn", "password": "x" })),
        )
        .await;
    let (s2, v2) = f.login(json!({ "password": "sai-mat-khau" })).await;
    assert_eq!((s1, code(&v1)), (StatusCode::UNAUTHORIZED, "AUTH.INVALID_CREDENTIALS"));
    assert_eq!((s2, code(&v2)), (s1, code(&v1)));
    assert_eq!(v1["detail"], v2["detail"]);

    for _ in 0..4 {
        f.login(json!({ "password": "sai-mat-khau" })).await;
    }
    // Đã sai 5 lần: tài khoản khoá tạm. Mật khẩu đúng cũng nhận ĐÚNG lỗi như
    // email không tồn tại, nên việc khoá không cho biết email nào có tài khoản.
    let body = json!({ "email": f.user_email.to_uppercase(), "password": f.password });
    let (s, v, h) = f.send(Method::POST, "/auth/login", None, Some(body)).await;
    for _ in 0..5 {
        f.send(
            Method::POST,
            "/auth/login",
            None,
            Some(json!({ "email": "khong.co@ai.vn", "password": "x" })),
        )
        .await;
    }
    let (s_unknown, v_unknown, _) = f
        .send(
            Method::POST,
            "/auth/login",
            None,
            Some(json!({ "email": "khong.co@ai.vn", "password": "x" })),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.INVALID_CREDENTIALS"));
    assert_eq!(
        (s, code(&v), v["detail"].clone()),
        (s_unknown, code(&v_unknown), v_unknown["detail"].clone())
    );
    assert!(h.get(header::RETRY_AFTER).is_none());
    // Lần thử trong lúc khoá vẫn để lại dấu vết.
    assert_eq!(
        f.count("SELECT count(*) FROM audit_log WHERE action = 'auth.login' AND outcome = 'denied'")
            .await,
        6
    );
    assert_eq!(
        f.count("SELECT count(*) FROM audit_log WHERE action = 'auth.login' AND details->>'reason' = 'locked'")
            .await,
        1
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_rotated_refresh_token_used_again_revokes_the_whole_session() {
    let f = fixture().await;
    let (access, refresh1) = f.ready_session().await;
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh1 })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let refresh2 = v["refresh_token"].as_str().unwrap_or_default().to_string();
    assert_ne!(refresh1, refresh2);
    assert_eq!(v["policy_consent_required"], false);
    // Xoay refresh token không làm access token đang dùng mất hiệu lực.
    let (s, _, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!(s, StatusCode::OK);

    // Token cũ bị gửi lại SAU khoảng ân hạn: dấu hiệu bị đánh cắp.
    f.exec("UPDATE auth_sessions SET revoked_at = now() - interval '1 minute' WHERE revoked_reason = 'rotated'")
        .await;
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh1 })),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.REFRESH_REUSED"));
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh2 })),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.REFRESH_INVALID"));
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.SESSION_REVOKED"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn logout_and_disabling_the_account_take_effect_on_the_very_next_request() {
    let f = fixture().await;
    let (access, refresh) = f.ready_session().await;
    let (s, _, _) = f.send(Method::POST, "/auth/logout", Some(&access), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.SESSION_REVOKED"));
    let (s, _, _) = f
        .send(
            Method::POST,
            "/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh })),
        )
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    let (access, _) = f.ready_session().await;
    let mut tx = ok(f.db.admin(&f.grant, "test.disable").await);
    ok(sqlx::query("UPDATE users SET status = 'disabled' WHERE email = $1")
        .bind(&f.user_email)
        .execute(tx.conn())
        .await);
    ok(tx.commit().await);
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.SESSION_REVOKED"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_new_version_that_requires_reconsent_blocks_live_tokens_but_an_editorial_fix_does_not() {
    let f = fixture().await;
    let (access, _) = f.ready_session().await;

    // Sửa biên tập (không bắt đồng ý lại): token vẫn dùng được (CS-06).
    let mut tx = ok(f.db.admin(&f.grant, "test.publish").await);
    publish(
        &mut tx,
        f.terms,
        Uuid::now_v7(),
        "1.1",
        "now() - interval '1 minute'",
        false,
    )
    .await;
    ok(tx.commit().await);
    let (s, _, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!(s, StatusCode::OK);

    // Phiên bản đổi nghĩa: token đang dùng bị chặn ngay (SRS-CONSENT mục 7, tiêu chí 3).
    let terms_v2 = Uuid::now_v7();
    let mut tx = ok(f.db.admin(&f.grant, "test.publish").await);
    publish(&mut tx, f.terms, terms_v2, "2.0", "now()", true).await;
    ok(tx.commit().await);
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "POLICY.CONSENT_REQUIRED"));
    let (_, v, _) = f.send(Method::GET, "/auth/policies/pending", Some(&access), None).await;
    assert_eq!(v["pending_policies"][0]["id"], json!(terms_v2));

    // Đồng ý bản cũ: bị từ chối, giao diện phải tải bản mới.
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/policies/consent",
            Some(&access),
            Some(json!({ "accepted_policy_versions": [f.terms_v1] })),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::CONFLICT, "POLICY.VERSION_OUTDATED"));
    let (s, _, _) = f
        .send(
            Method::POST,
            "/auth/policies/consent",
            Some(&access),
            Some(json!({ "accepted_policy_versions": [terms_v2] })),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        f.count("SELECT count(*) FROM user_policy_consents WHERE method = 'reconsent'")
            .await,
        1
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_working_enterprise_is_chosen_among_grants_and_can_be_switched() {
    let f = fixture().await;
    let (s, v) = f.login(json!({ "enterprise_id": f.sub })).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["enterprise_id"], json!(f.sub));
    let (s, v) = f.login(json!({ "enterprise_id": Uuid::now_v7() })).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.ENTERPRISE_NOT_GRANTED"));
    // K-12: không có trường tenant nào trong thân request được chấp nhận.
    let (s, _) = f.login(json!({ "tenant_id": f.sub })).await;
    assert!(s.is_client_error(), "{s}");

    let (access, _) = f.ready_session().await;
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/switch-enterprise",
            Some(&access),
            Some(json!({ "enterprise_id": f.sub })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let switched = v["access_token"].as_str().unwrap_or_default().to_string();
    let (_, v, _) = f.send(Method::GET, "/probe", Some(&switched), None).await;
    assert_eq!((v["ent"].clone(), v["role"].clone()), (json!(f.sub), json!("VIEWER")));

    let (_, me, _) = f.send(Method::GET, "/auth/me", Some(&switched), None).await;
    assert_eq!(me["workspace_id"], json!(f.ws));

    // Thu hồi mọi quyền: token đang dùng hết hiệu lực ngay, đăng nhập bị từ chối rõ lý do.
    let mut tx = ok(f.db.admin(&f.grant, "test.revoke").await);
    ok(sqlx::query("UPDATE user_enterprise_grants SET revoked_at = now()")
        .execute(tx.conn())
        .await);
    ok(tx.commit().await);
    let (s, v) = f.login(json!({})).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.NO_ENTERPRISE_ACCESS"));
    let (s, v, _) = f.send(Method::GET, "/auth/me", Some(&switched), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_STALE"));
    f.drop_schema().await;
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

fn totp_code(secret: &[u8], offset_steps: u64) -> String {
    let now = u64::try_from(chrono::Utc::now().timestamp()).unwrap_or_default();
    format!("{:06}", kaori_auth::totp::hotp(secret, now / 30 + offset_steps, 6))
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn mfa_enrolment_then_login_needs_a_fresh_code_that_cannot_be_replayed() {
    let f = fixture().await;
    let (access, _) = f.ready_session().await;
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/mfa/enroll",
            Some(&access),
            Some(json!({ "password": f.password })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let secret = b32decode(v["secret"].as_str().unwrap_or_default());
    assert!(v["otpauth_uri"]
        .as_str()
        .unwrap_or_default()
        .starts_with("otpauth://totp/Kaori:"));
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/mfa/confirm",
            Some(&access),
            Some(json!({ "code": "000000" })),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::UNPROCESSABLE_ENTITY, "AUTH.MFA_INVALID"));
    let (s, _, _) = f
        .send(
            Method::POST,
            "/auth/mfa/confirm",
            Some(&access),
            Some(json!({ "code": totp_code(&secret, 0) })),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);

    let (s, v) = f.login(json!({})).await;
    assert_eq!((s, v["status"].clone()), (StatusCode::OK, json!("mfa_required")), "{v}");
    assert!(v.get("access_token").is_none());
    let challenge = v["mfa_challenge"].as_str().unwrap_or_default().to_string();
    // Phiếu MFA không dùng thay access token được.
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&challenge), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_INVALID"));

    // Mã của bước kế tiếp (trong cửa sổ lệch giờ) chưa dùng: qua.
    let next = totp_code(&secret, 1);
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/mfa/verify",
            None,
            Some(json!({ "mfa_challenge": challenge, "code": next })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let mfa_access = v["access_token"].as_str().unwrap_or_default().to_string();
    let (_, me, _) = f.send(Method::GET, "/auth/me", Some(&mfa_access), None).await;
    assert_eq!(
        (me["mfa_enabled"].clone(), me["mfa_verified"].clone()),
        (json!(true), json!(true))
    );

    // Dùng lại đúng mã đó với phiếu mới: bị từ chối.
    let (_, v) = f.login(json!({})).await;
    let challenge = v["mfa_challenge"].as_str().unwrap_or_default().to_string();
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/mfa/verify",
            None,
            Some(json!({ "mfa_challenge": challenge, "code": next })),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.MFA_INVALID"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn portals_do_not_mix_and_a_super_admin_needs_mfa() {
    let f = fixture().await;
    let (user_access, _) = f.ready_session().await;
    let (s, v, _) = f.send(Method::GET, "/platform-probe", Some(&user_access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.WRONG_PORTAL"));

    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/platform/login",
            None,
            Some(json!({ "email": f.admin_email, "password": f.password })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        v["policy_consent_required"], true,
        "nhân viên Kaori cũng phải đồng ý văn bản áp cho mọi người"
    );
    let admin_access = v["access_token"].as_str().unwrap_or_default().to_string();
    let (s, _, _) = f
        .send(
            Method::POST,
            "/auth/policies/consent",
            Some(&admin_access),
            Some(json!({ "accepted_policy_versions": [f.terms_v1, f.privacy_v1] })),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v, _) = f.send(Method::GET, "/platform-probe", Some(&admin_access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.MFA_REQUIRED"));
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&admin_access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.WRONG_PORTAL"));
    // Chưa qua MFA vẫn tự bật được MFA cho mình.
    let (s, _, _) = f
        .send(
            Method::POST,
            "/auth/mfa/enroll",
            Some(&admin_access),
            Some(json!({ "password": f.password })),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn requests_without_a_valid_bearer_token_are_refused_with_rfc_7807() {
    let f = fixture().await;
    let (s, v, h) = f.send(Method::GET, "/probe", None, None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_MISSING"));
    assert_eq!(
        h.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some("application/problem+json")
    );
    let (s, v, _) = f.send(Method::GET, "/probe", Some("abc.def.ghi"), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_INVALID"));
    let (s, v, _) = f
        .send(Method::GET, "/auth/policies/current?language=vi", None, None)
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v.as_array().map(Vec::len), Some(2));
    let id = v[0]["id"].as_str().unwrap_or_default().to_string();
    let (s, v, _) = f.send(Method::GET, &format!("/auth/policies/{id}"), None, None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["body_md"].as_str().unwrap_or_default().starts_with("Nội dung"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_retry_within_the_grace_window_gets_new_tokens_and_concurrent_refreshes_both_succeed() {
    let f = fixture().await;
    let (access, r1) = f.ready_session().await;
    let (s, v) = f.refresh(&r1).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // Phản hồi trước bị mất: máy khách gửi lại đúng token cũ trong khoảng ân hạn.
    let (s, v) = f.refresh(&r1).await;
    assert_eq!(
        s,
        StatusCode::OK,
        "thử lại trong khoảng ân hạn phải được cấp cặp mới: {v}"
    );
    let r3 = v["refresh_token"].as_str().unwrap_or_default().to_string();
    // Hai tab làm mới cùng lúc bằng một token.
    let (a, b) = tokio::join!(f.refresh(&r3), f.refresh(&r3));
    assert_eq!((a.0, b.0), (StatusCode::OK, StatusCode::OK), "{} {}", a.1, b.1);
    let (s, _, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!(s, StatusCode::OK, "phiên vẫn sống");
    assert_eq!(
        f.count("SELECT count(*) FROM auth_sessions WHERE revoked_at IS NULL")
            .await,
        1,
        "mỗi phiên chỉ còn đúng một refresh token sống"
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn revoking_a_grant_invalidates_live_tokens_at_once_and_refresh_reports_a_changed_enterprise() {
    let f = fixture().await;
    let (access, r1) = f.ready_session().await;
    f.exec(&format!(
        "UPDATE user_enterprise_grants SET revoked_at = now() WHERE enterprise_id = '{}'",
        f.sub
    ))
    .await;
    // Token cũ còn mang công ty con trong phạm vi: bị chặn ngay, không chờ hết hạn.
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_STALE"));
    let (s, v) = f.refresh(&r1).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["enterprise_changed"], false);
    let fresh = v["access_token"].as_str().unwrap_or_default().to_string();
    let r2 = v["refresh_token"].as_str().unwrap_or_default().to_string();
    let (_, p, _) = f.send(Method::GET, "/probe", Some(&fresh), None).await;
    assert_eq!(p["scope"], json!([f.parent]));

    // Cấp lại công ty con, rồi thu hồi pháp nhân đang làm việc: làm mới chuyển
    // sang pháp nhân còn quyền và báo cho giao diện biết.
    f.exec(&format!(
        "INSERT INTO user_enterprise_grants (id, user_id, enterprise_id, role) VALUES ('{}', '{}', '{}', 'VIEWER')",
        Uuid::now_v7(),
        f.user,
        f.sub
    ))
    .await;
    f.exec(&format!(
        "UPDATE user_enterprise_grants SET revoked_at = now() WHERE enterprise_id = '{}'",
        f.parent
    ))
    .await;
    let (s, v) = f.refresh(&r2).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        (v["enterprise_id"].clone(), v["enterprise_changed"].clone()),
        (json!(f.sub), json!(true))
    );

    // Đình chỉ pháp nhân cũng làm token đang dùng hết hiệu lực.
    let now_access = v["access_token"].as_str().unwrap_or_default().to_string();
    f.exec(&format!(
        "UPDATE enterprises SET status = 'suspended' WHERE id = '{}'",
        f.sub
    ))
    .await;
    let (s, v, _) = f.send(Method::GET, "/probe", Some(&now_access), None).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.TOKEN_STALE"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_session_past_its_maximum_age_and_an_expired_refresh_token_are_refused() {
    let f = fixture().await;
    let (_, r1) = f.ready_session().await;
    f.exec("UPDATE auth_sessions SET created_at = now() - interval '31 days'")
        .await;
    let (s, v) = f.refresh(&r1).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.SESSION_EXPIRED"));
    assert_eq!(
        f.count("SELECT count(*) FROM audit_log WHERE action = 'auth.session_revoke' AND actor_kind = 'system'")
            .await,
        1
    );

    let (_, r2) = f.ready_session().await;
    f.exec("UPDATE auth_sessions SET expires_at = now() - interval '1 minute' WHERE revoked_at IS NULL")
        .await;
    let (s, v) = f.refresh(&r2).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.REFRESH_INVALID"));
    f.drop_schema().await;
}

fn wrong_code(secret: &[u8]) -> String {
    let valid: Vec<String> = (0..3)
        .map(|o| totp_code(secret, o))
        .chain([totp_code_back(secret)])
        .collect();
    (0..1_000_000u32)
        .map(|n| format!("{n:06}"))
        .find(|c| !valid.contains(c))
        .unwrap_or_default()
}

fn totp_code_back(secret: &[u8]) -> String {
    let now = u64::try_from(chrono::Utc::now().timestamp()).unwrap_or_default();
    format!("{:06}", kaori_auth::totp::hotp(secret, now / 30 - 1, 6))
}

async fn enable_mfa(f: &Fixture, access: &str) -> Vec<u8> {
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/mfa/enroll",
            Some(access),
            Some(json!({ "password": f.password })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let secret = b32decode(v["secret"].as_str().unwrap_or_default());
    let (s, _, _) = f
        .send(
            Method::POST,
            "/auth/mfa/confirm",
            Some(access),
            Some(json!({ "code": totp_code(&secret, 0) })),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    secret
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn wrong_mfa_codes_lock_the_account_like_wrong_passwords() {
    let f = fixture().await;
    let (access, _) = f.ready_session().await;
    let secret = enable_mfa(&f, &access).await;
    let bad = wrong_code(&secret);
    for _ in 0..5 {
        let (_, v) = f.login(json!({})).await;
        let ch = v["mfa_challenge"].as_str().unwrap_or_default().to_string();
        let (s, _, _) = f
            .send(
                Method::POST,
                "/auth/mfa/verify",
                None,
                Some(json!({ "mfa_challenge": ch, "code": bad })),
            )
            .await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }
    // Đã khoá: kể cả mật khẩu đúng cũng không tới được bước MFA nữa.
    let (s, v) = f.login(json!({})).await;
    assert_eq!((s, code(&v)), (StatusCode::UNAUTHORIZED, "AUTH.INVALID_CREDENTIALS"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn enabling_mfa_needs_the_current_password() {
    let f = fixture().await;
    let (access, _) = f.ready_session().await;
    let (s, _, _) = f.send(Method::POST, "/auth/mfa/enroll", Some(&access), None).await;
    assert!(s.is_client_error(), "{s}");
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/mfa/enroll",
            Some(&access),
            Some(json!({ "password": "sai" })),
        )
        .await;
    assert_eq!((s, code(&v)), (StatusCode::FORBIDDEN, "AUTH.PASSWORD_INCORRECT"));
    assert_eq!(
        f.count("SELECT count(*) FROM users WHERE mfa_pending_enc IS NOT NULL")
            .await,
        0
    );
    assert_eq!(
        f.count("SELECT count(*) FROM audit_log WHERE action = 'auth.mfa_begin' AND outcome = 'denied'")
            .await,
        1
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn consent_to_a_document_for_another_audience_is_refused_and_writes_nothing() {
    let f = fixture().await;
    let (doc, ver) = (Uuid::now_v7(), Uuid::now_v7());
    let mut tx = ok(f.db.admin(&f.grant, "test.seed").await);
    ok(sqlx::query(
        "INSERT INTO policy_documents (id, code, title, audience) VALUES ($1, 'staff_rules', 'Nội quy', 'platform')",
    )
    .bind(doc)
    .execute(tx.conn())
    .await);
    publish(&mut tx, doc, ver, "1.0", "now() - interval '1 day'", true).await;
    ok(tx.commit().await);
    let (_, v) = f.login(json!({})).await;
    let access = v["access_token"].as_str().unwrap_or_default().to_string();
    let (s, v, _) = f
        .send(
            Method::POST,
            "/auth/policies/consent",
            Some(&access),
            Some(json!({ "accepted_policy_versions": [f.terms_v1, f.privacy_v1, ver] })),
        )
        .await;
    assert_eq!(
        (s, code(&v)),
        (StatusCode::UNPROCESSABLE_ENTITY, "POLICY.NOT_APPLICABLE")
    );
    assert_eq!(f.count("SELECT count(*) FROM user_policy_consents").await, 0);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_temporary_table_cannot_hijack_the_session_gate() {
    let f = fixture().await;
    // Kẻ chạy được SQL bằng tài khoản ứng dụng dựng bảng tạm trùng tên, hòng để
    // hàm SECURITY DEFINER đọc bảng của nó thay cho bảng thật.
    let mut c = ok(PgConnection::connect(&f.app_url).await);
    let sid = Uuid::now_v7();
    ok(sqlx::raw_sql(
        "CREATE TEMP TABLE auth_sessions (family_id uuid, subject_kind text, subject_id uuid, \
                                          revoked_at timestamptz, expires_at timestamptz)",
    )
    .execute(&mut c)
    .await);
    ok(
        sqlx::query("INSERT INTO pg_temp.auth_sessions VALUES ($1, 'user', $2, NULL, now() + interval '1 day')")
            .bind(sid)
            .bind(f.user)
            .execute(&mut c)
            .await,
    );
    let state: String = ok(sqlx::query_scalar("SELECT kaori_session_state($1, 0)")
        .bind(sid)
        .fetch_one(&mut c)
        .await);
    assert_eq!(state, "revoked", "hàm phải đọc bảng thật, không đọc bảng tạm");
    let cfg: Vec<String> = ok(sqlx::query_scalar(
        "SELECT unnest(proconfig) FROM pg_proc WHERE proname = 'kaori_session_state'",
    )
    .fetch_all(&mut c)
    .await);
    assert!(
        cfg.iter()
            .any(|c| c.starts_with("search_path=") && c.ends_with("pg_temp")),
        "{cfg:?}"
    );

    // Ngoài giao dịch quản trị, bản bọc không cho dò trạng thái đồng ý của ai.
    let n: i64 = ok(
        sqlx::query_scalar("SELECT count(*) FROM kaori_policy_pending('user', $1)")
            .bind(f.user)
            .fetch_one(&mut c)
            .await,
    );
    assert_eq!(n, 0);
    let internal = sqlx::query("SELECT kaori_policy_pending_internal('user', $1)")
        .bind(f.user)
        .execute(&mut c)
        .await;
    assert!(internal.is_err(), "bản nội bộ không cấp cho tài khoản ứng dụng");
    let _ = c.close().await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn malformed_path_parameters_are_rfc_7807_and_token_responses_are_never_cached() {
    let f = fixture().await;
    let (s, v, h) = f.send(Method::GET, "/auth/policies/khong-phai-uuid", None, None).await;
    assert_eq!((s, code(&v)), (StatusCode::BAD_REQUEST, "HTTP.INVALID_PATH"));
    assert_eq!(
        h.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some("application/problem+json")
    );
    let (s, v, h) = f
        .send(
            Method::POST,
            "/auth/login",
            None,
            Some(json!({ "email": f.user_email, "password": f.password })),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        h.get(header::CACHE_CONTROL).and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_app_account_cannot_become_admin_by_setting_the_flag_itself() {
    let f = fixture().await;
    let (_access, _) = f.ready_session().await;
    // Kẻ chạy được SQL trên kho tenant tự bật cờ quản trị (migration 0155, D8).
    let mut c = ok(PgConnection::connect(&f.app_url).await);
    ok(sqlx::raw_sql("SET app.is_admin = 'true'").execute(&mut c).await);
    for table in ["workspaces", "users", "auth_sessions", "platform_admins", "audit_log"] {
        let n: i64 = ok(sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
            .fetch_one(&mut c)
            .await);
        assert_eq!(n, 0, "tài khoản ứng dụng đọc được {table} khi tự bật cờ");
    }
    let _ = c.close().await;
    // Kho quản trị thật vẫn đọc được.
    assert!(f.count("SELECT count(*) FROM auth_sessions").await > 0);
    f.drop_schema().await;
}
