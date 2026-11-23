//! Schema lõi (migration 0153) trên Postgres thật: chạy toàn bộ migration từ
//! một schema trống, rồi kiểm cách ly theo phạm vi pháp nhân và các bảng chỉ
//! ghi thêm.
//!
//! Cần Postgres như `tenant_isolation.rs` (hai biến môi trường và `--include-ignored`).

use kaori_core::ErrorClass;
use kaori_db::{map_error, AdminGrant, Db, DbConfig, TenantContext, MIGRATOR};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

struct Fixture {
    owner_url: String,
    schema: String,
    db: Db,
    grant: AdminGrant,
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

async fn fixture() -> Fixture {
    let (owner_url, app_url) = urls();
    let schema = format!("kaori_core_test_{}", Uuid::now_v7().simple());
    let mut owner = PgConnection::connect(&owner_url)
        .await
        .unwrap_or_else(|e| panic!("kết nối tài khoản chủ: {e}"));
    sqlx::raw_sql(&format!("CREATE SCHEMA {schema}; SET search_path TO {schema};"))
        .execute(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    MIGRATOR
        .run(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("chạy migration từ schema trống: {e}"));
    // Chạy lại không được lỗi: lệnh migrate chạy ở mỗi lần triển khai.
    MIGRATOR
        .run(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("chạy lại migration: {e}"));
    sqlx::raw_sql(&format!("GRANT USAGE ON SCHEMA {schema} TO kaori_app"))
        .execute(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let sep = if app_url.contains('?') { '&' } else { '?' };
    let app_url = format!("{app_url}{sep}options=-c%20search_path%3D{schema}");
    let (db, grant) = Db::connect(&DbConfig::new(app_url, 2).with_admin(admin_url_for(Some(&schema))))
        .await
        .unwrap_or_else(|e| panic!("mở kho kết nối: {e:?}"));
    let grant = grant.unwrap_or_else(|| panic!("thiếu kho quản trị"));
    Fixture {
        owner_url,
        schema,
        db,
        grant,
    }
}

impl Fixture {
    async fn drop_schema(&self) {
        self.db.close().await;
        let mut c = PgConnection::connect(&self.owner_url)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        sqlx::raw_sql(&format!("DROP SCHEMA {} CASCADE", self.schema))
            .execute(&mut c)
            .await
            .unwrap_or_else(|e| panic!("xoá schema thử: {e}"));
    }

    /// Một workspace có ba pháp nhân (mẹ, con ở Việt Nam, con ở Nhật), mỗi pháp nhân một trụ sở.
    async fn group(&self) -> Group {
        let ws = Uuid::now_v7();
        let (parent, vn, jp) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let mut tx = self
            .db
            .admin(&self.grant, "test.seed")
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
        sqlx::query("INSERT INTO workspaces (id, name) VALUES ($1, 'Tập đoàn thử')")
            .bind(ws)
            .execute(tx.conn())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        for (id, parent_id, country, currency, tz) in [
            (parent, None, "VN", "VND", "Asia/Ho_Chi_Minh"),
            (vn, Some(parent), "VN", "VND", "Asia/Ho_Chi_Minh"),
            (jp, Some(parent), "JP", "JPY", "Asia/Tokyo"),
        ] {
            sqlx::query(
                "INSERT INTO enterprises (id, workspace_id, parent_enterprise_id, legal_name, country_code, base_currency, timezone) \
                 VALUES ($1, $2, $3, 'Pháp nhân ' || $4, $4, $5, $6)",
            )
            .bind(id)
            .bind(ws)
            .bind(parent_id)
            .bind(country)
            .bind(currency)
            .bind(tz)
            .execute(tx.conn())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
            sqlx::query(
                "INSERT INTO branches (id, enterprise_id, code, name, is_headquarters, country_code, timezone, locale) \
                 VALUES ($1, $2, 'HQ', 'Trụ sở', true, $3, $4, 'vi-VN')",
            )
            .bind(Uuid::now_v7())
            .bind(id)
            .bind(country)
            .bind(tz)
            .execute(tx.conn())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        }
        tx.commit().await.unwrap_or_else(|e| panic!("{e:?}"));
        Group { ws, parent, vn, jp }
    }
}

struct Group {
    ws: Uuid,
    parent: Uuid,
    vn: Uuid,
    jp: Uuid,
}

async fn visible_branches(f: &Fixture, ctx: &TenantContext) -> Vec<Uuid> {
    let mut tx = f.db.tenant(ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let mut ids: Vec<Uuid> = sqlx::query_scalar("SELECT enterprise_id FROM branches")
        .fetch_all(tx.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    tx.commit().await.unwrap_or_else(|e| panic!("{e:?}"));
    ids.sort();
    ids
}

fn sorted(mut v: Vec<Uuid>) -> Vec<Uuid> {
    v.sort();
    v
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_branch_employee_sees_one_enterprise_and_a_group_cfo_sees_the_whole_group() {
    let f = fixture().await;
    let g = f.group().await;

    let staff = TenantContext::single(g.ws, g.vn).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(visible_branches(&f, &staff).await, vec![g.vn]);

    let cfo = TenantContext::new(g.ws, g.parent, [g.vn, g.jp], None).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(visible_branches(&f, &cfo).await, sorted(vec![g.parent, g.vn, g.jp]));

    // Một tập đoàn khác không thấy gì của tập đoàn này.
    let other = f.group().await;
    let outsider = TenantContext::single(other.ws, other.jp).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(visible_branches(&f, &outsider).await, vec![other.jp]);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn writing_outside_the_scope_is_refused() {
    let f = fixture().await;
    let g = f.group().await;
    let staff = TenantContext::single(g.ws, g.vn).unwrap_or_else(|e| panic!("{e:?}"));
    let mut tx = f.db.tenant(&staff).await.unwrap_or_else(|e| panic!("{e:?}"));
    let Err(p) =
        sqlx::query("INSERT INTO departments (id, enterprise_id, code, name) VALUES ($1, $2, 'KT', 'Kế toán')")
            .bind(Uuid::now_v7())
            .bind(g.jp)
            .execute(tx.conn())
            .await
            .map_err(map_error)
    else {
        panic!("ghi phòng ban cho pháp nhân ngoài phạm vi phải bị từ chối")
    };
    assert_eq!(p.class, ErrorClass::Internal);
    let _ = tx.rollback().await;

    // Tạo pháp nhân mới là việc của quản trị nền tảng, kể cả trong phạm vi.
    let mut tx = f.db.tenant(&staff).await.unwrap_or_else(|e| panic!("{e:?}"));
    let created = sqlx::query(
        "INSERT INTO enterprises (id, workspace_id, legal_name, country_code, base_currency) VALUES ($1, $2, 'Lén', 'VN', 'VND')",
    )
    .bind(Uuid::now_v7())
    .bind(g.ws)
    .execute(tx.conn())
    .await;
    assert!(created.is_err(), "người dùng doanh nghiệp không được tự tạo pháp nhân");
    let _ = tx.rollback().await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn users_are_visible_only_inside_their_workspace() {
    let f = fixture().await;
    let (g1, g2) = (f.group().await, f.group().await);
    let mut tx =
        f.db.admin(&f.grant, "test.seed")
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
    for (ws, email) in [(g1.ws, "an@mot.vn"), (g2.ws, "binh@hai.vn")] {
        sqlx::query("INSERT INTO users (id, workspace_id, email, display_name) VALUES ($1, $2, $3, $3)")
            .bind(Uuid::now_v7())
            .bind(ws)
            .bind(email)
            .execute(tx.conn())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
    }
    tx.commit().await.unwrap_or_else(|e| panic!("{e:?}"));

    let ctx = TenantContext::single(g1.ws, g1.vn).unwrap_or_else(|e| panic!("{e:?}"));
    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let emails: Vec<String> = sqlx::query_scalar("SELECT email FROM users")
        .fetch_all(tx.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(emails, vec!["an@mot.vn".to_string()]);
    let _ = tx.rollback().await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn consent_records_and_published_policy_versions_cannot_be_changed() {
    let f = fixture().await;
    let g = f.group().await;
    let (doc, ver, user) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let mut tx =
        f.db.admin(&f.grant, "test.seed")
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
    sqlx::raw_sql(&format!(
        "INSERT INTO policy_documents (id, code, title, audience) VALUES ('{doc}', 'test_terms', 'Điều khoản thử', 'all');
         INSERT INTO policy_versions (id, document_id, version, language, body_md, content_sha256, effective_at)
             VALUES ('{ver}', '{doc}', '1.0', 'vi', 'Nội dung', repeat('a', 64), now());
         INSERT INTO users (id, workspace_id, email, display_name) VALUES ('{user}', '{ws}', 'an@mot.vn', 'An');",
        ws = g.ws
    ))
    .execute(tx.conn())
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    tx.commit().await.unwrap_or_else(|e| panic!("{e:?}"));

    let ctx = TenantContext::single(g.ws, g.vn).unwrap_or_else(|e| panic!("{e:?}"));
    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let consent = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO user_policy_consents (id, subject_kind, subject_id, workspace_id, policy_version_id, action, method, language) \
         VALUES ($1, 'user', $2, $3, $4, 'grant', 'first_login', 'vi')",
    )
    .bind(consent)
    .bind(user)
    .bind(g.ws)
    .bind(ver)
    .execute(tx.conn())
    .await
    .unwrap_or_else(|e| panic!("người dùng phải ghi được sự đồng ý của mình: {e}"));
    tx.commit().await.unwrap_or_else(|e| panic!("{e:?}"));

    // Kể cả quản trị nền tảng cũng không sửa, không xoá được.
    for sql in [
        format!("UPDATE user_policy_consents SET action = 'withdraw' WHERE id = '{consent}'"),
        format!("DELETE FROM user_policy_consents WHERE id = '{consent}'"),
        format!("UPDATE policy_versions SET body_md = 'đã sửa' WHERE id = '{ver}'"),
    ] {
        let mut tx =
            f.db.admin(&f.grant, "test.tamper")
                .await
                .unwrap_or_else(|e| panic!("{e:?}"));
        let r = sqlx::raw_sql(&sql).execute(tx.conn()).await;
        assert!(r.is_err(), "phải bị chặn: {sql}");
        let _ = tx.rollback().await;
    }
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_audit_log_takes_entries_inside_the_scope_and_never_changes() {
    let f = fixture().await;
    let g = f.group().await;
    let ctx = TenantContext::single(g.ws, g.vn).unwrap_or_else(|e| panic!("{e:?}"));
    let insert = |enterprise: Uuid| {
        format!(
            "INSERT INTO audit_log (id, workspace_id, enterprise_id, actor_kind, action, outcome) \
             VALUES ('{}', '{}', '{enterprise}', 'user', 'branch.create', 'success')",
            Uuid::now_v7(),
            g.ws
        )
    };
    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    sqlx::raw_sql(&insert(g.vn))
        .execute(tx.conn())
        .await
        .unwrap_or_else(|e| panic!("ghi nhật ký trong phạm vi: {e}"));
    tx.commit().await.unwrap_or_else(|e| panic!("{e:?}"));

    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        sqlx::raw_sql(&insert(g.jp)).execute(tx.conn()).await.is_err(),
        "không ghi được nhật ký cho pháp nhân khác"
    );
    let _ = tx.rollback().await;

    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        sqlx::raw_sql("DELETE FROM audit_log").execute(tx.conn()).await.is_err(),
        "nhật ký không xoá được"
    );
    let _ = tx.rollback().await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn one_headquarters_per_enterprise() {
    let f = fixture().await;
    let g = f.group().await;
    let ctx = TenantContext::single(g.ws, g.vn).unwrap_or_else(|e| panic!("{e:?}"));
    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let Err(p) = sqlx::query(
        "INSERT INTO branches (id, enterprise_id, code, name, is_headquarters, country_code, timezone, locale) \
         VALUES ($1, $2, 'HQ2', 'Trụ sở thứ hai', true, 'VN', 'Asia/Ho_Chi_Minh', 'vi-VN')",
    )
    .bind(Uuid::now_v7())
    .bind(g.vn)
    .execute(tx.conn())
    .await
    .map_err(map_error) else {
        panic!("pháp nhân không có hai trụ sở")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Conflict, "DB.DUPLICATE"));
    let _ = tx.rollback().await;
    f.drop_schema().await;
}
