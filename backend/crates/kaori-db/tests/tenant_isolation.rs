//! Kiểm thử trên Postgres thật (TR-09): RLS, biến phiên và kết nối dùng lại
//! chỉ kiểm được trên cơ sở dữ liệu thật, không kiểm được bằng đối tượng giả.
//!
//! Cần hai biến môi trường; thiếu thì các kiểm thử tự bỏ qua, trừ khi đặt
//! `KAORI_REQUIRE_DB_TESTS=1` (CI đặt biến này, nên trên CI thiếu cơ sở dữ
//! liệu là lỗi chứ không phải bỏ qua):
//!
//! - `KAORI_TEST_DATABASE_URL`: tài khoản có quyền tạo bảng (dựng dữ liệu thử).
//! - `KAORI_TEST_APP_DATABASE_URL`: tài khoản ứng dụng, KHÔNG có quyền vượt RLS
//!   (giống `kaori_app` của hệ thống thật). Đây là tài khoản mà `Db` dùng.
//!
//! Mỗi kiểm thử dựng một schema riêng có bảng và chính sách giống mẫu của hệ
//! thống thật (policy tenant ép `current_setting(...)::uuid`, policy quản trị
//! theo `app.is_admin`), rồi xoá schema khi xong.

use std::time::Duration;

use kaori_core::ErrorClass;
use kaori_db::{map_error, Db, DbConfig, TenantContext};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

struct Fixture {
    owner_url: String,
    schema: String,
    db: Db,
}

fn urls() -> Option<(String, String)> {
    let get = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    match (get("KAORI_TEST_DATABASE_URL"), get("KAORI_TEST_APP_DATABASE_URL")) {
        (Some(owner), Some(app)) => Some((owner, app)),
        _ if get("KAORI_REQUIRE_DB_TESTS").as_deref() == Some("1") => {
            panic!("KAORI_REQUIRE_DB_TESTS=1 nhưng thiếu KAORI_TEST_DATABASE_URL hoặc KAORI_TEST_APP_DATABASE_URL")
        }
        _ => None,
    }
}

/// Dựng schema thử; `max_connections = 1` để chắc chắn các giao dịch nối tiếp dùng lại đúng một kết nối.
///
/// Trả `None` CHỈ khi chưa đặt biến môi trường. Đã đặt mà dựng thất bại thì
/// panic kèm lỗi: một kiểm thử im lặng bỏ qua trông giống hệt một kiểm thử đạt.
async fn fixture() -> Option<Fixture> {
    let (owner_url, app_url) = urls()?;
    Some(
        build(owner_url, app_url)
            .await
            .unwrap_or_else(|e| panic!("không dựng được dữ liệu thử: {e}")),
    )
}

async fn build(owner_url: String, app_url: String) -> Result<Fixture, String> {
    let schema = format!("kaori_db_test_{}", Uuid::now_v7().simple());
    let mut app = PgConnection::connect(&app_url)
        .await
        .map_err(|e| format!("kết nối tài khoản ứng dụng: {e}"))?;
    let app_role: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(&mut app)
        .await
        .map_err(|e| format!("đọc tên tài khoản ứng dụng: {e}"))?;
    let bypass: bool = sqlx::query_scalar("SELECT rolbypassrls OR rolsuper FROM pg_roles WHERE rolname = current_user")
        .fetch_one(&mut app)
        .await
        .map_err(|e| format!("đọc quyền tài khoản ứng dụng: {e}"))?;
    if bypass {
        return Err(format!(
            "tài khoản `{app_role}` vượt được RLS; kiểm thử cần tài khoản ứng dụng không có quyền đó"
        ));
    }
    let mut owner = PgConnection::connect(&owner_url)
        .await
        .map_err(|e| format!("kết nối tài khoản chủ: {e}"))?;
    let ddl = format!(
        r#"
        CREATE SCHEMA {s};
        CREATE TABLE {s}.items (
            id uuid PRIMARY KEY,
            enterprise_id uuid NOT NULL,
            note text NOT NULL,
            CONSTRAINT note_not_blank CHECK (length(note) > 0)
        );
        CREATE INDEX items_enterprise_idx ON {s}.items (enterprise_id);
        ALTER TABLE {s}.items ENABLE ROW LEVEL SECURITY;
        CREATE POLICY tenant_items ON {s}.items
            USING (enterprise_id = (current_setting('app.enterprise_id', true))::uuid);
        CREATE POLICY admin_bypass_items ON {s}.items
            USING (current_setting('app.is_admin', true) = 'true');
        GRANT USAGE ON SCHEMA {s} TO "{r}";
        GRANT SELECT, INSERT, UPDATE, DELETE ON {s}.items TO "{r}";
        "#,
        s = schema,
        r = app_role
    );
    sqlx::raw_sql(&ddl)
        .execute(&mut owner)
        .await
        .map_err(|e| format!("dựng bảng thử: {e}"))?;
    let db = Db::connect(&DbConfig {
        url: app_url,
        max_connections: 1,
        acquire_timeout: Duration::from_secs(5),
    })
    .await
    .map_err(|e| format!("mở kho kết nối: {e:?}"))?;
    Ok(Fixture { owner_url, schema, db })
}

impl Fixture {
    fn table(&self) -> String {
        format!("{}.items", self.schema)
    }

    async fn drop_schema(&self) {
        self.db.close().await;
        if let Ok(mut c) = PgConnection::connect(&self.owner_url).await {
            let _ = sqlx::raw_sql(&format!("DROP SCHEMA {} CASCADE", self.schema))
                .execute(&mut c)
                .await;
        }
    }
}

macro_rules! fixture_or_skip {
    () => {
        match fixture().await {
            Some(f) => f,
            None => {
                eprintln!("bỏ qua: cần KAORI_TEST_DATABASE_URL và KAORI_TEST_APP_DATABASE_URL");
                return;
            }
        }
    };
}

async fn insert(f: &Fixture, ctx: &TenantContext, owner: Uuid, note: &str) -> Result<(), kaori_core::Problem> {
    let mut tx = f.db.tenant(ctx).await?;
    sqlx::query(&format!(
        "INSERT INTO {} (id, enterprise_id, note) VALUES ($1, $2, $3)",
        f.table()
    ))
    .bind(Uuid::now_v7())
    .bind(owner)
    .bind(note)
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    tx.commit().await
}

async fn count_as_tenant(f: &Fixture, ctx: &TenantContext) -> i64 {
    let mut tx = f.db.tenant(ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {}", f.table()))
        .fetch_one(tx.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let _ = tx.commit().await;
    n
}

#[tokio::test]
async fn k1_each_tenant_sees_only_its_own_rows() {
    let f = fixture_or_skip!();
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let (ca, cb) = (TenantContext::enterprise(a), TenantContext::enterprise(b));
    assert!(insert(&f, &ca, a, "của A").await.is_ok());
    assert!(insert(&f, &ca, a, "của A lần hai").await.is_ok());
    assert!(insert(&f, &cb, b, "của B").await.is_ok());

    assert_eq!(count_as_tenant(&f, &ca).await, 2);
    assert_eq!(count_as_tenant(&f, &cb).await, 1);
    f.drop_schema().await;
}

#[tokio::test]
async fn k12_writing_a_row_for_another_tenant_is_refused_as_forbidden() {
    let f = fixture_or_skip!();
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let Err(p) = insert(&f, &TenantContext::enterprise(a), b, "ghi hộ B").await else {
        panic!("ghi dữ liệu cho tenant khác phải bị từ chối")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Forbidden, "DB.TENANT_SCOPE"));
    assert_eq!(count_as_tenant(&f, &TenantContext::enterprise(b)).await, 0);
    f.drop_schema().await;
}

#[tokio::test]
async fn admin_tx_works_on_a_connection_that_just_served_a_tenant() {
    // Tái hiện đúng lỗi của hệ thống cũ: một kết nối, giao dịch tenant trước,
    // giao dịch quản trị sau. Biến phiên tenant khi đó đọc lại là chuỗi rỗng;
    // Postgres vẫn tính biểu thức của chính sách tenant dù chính sách quản trị
    // đã cho qua, nên không ghim UUID nil thì câu đếm ném
    // "invalid input syntax for type uuid". Đã kiểm: bỏ đoạn ghim, kiểm thử này đỏ.
    let f = fixture_or_skip!();
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    assert!(insert(&f, &TenantContext::enterprise(a), a, "A").await.is_ok());
    assert!(insert(&f, &TenantContext::enterprise(b), b, "B").await.is_ok());

    let mut admin = f.db.admin("kiểm thử").await.unwrap_or_else(|e| panic!("{e:?}"));
    let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {}", f.table()))
        .fetch_one(admin.conn())
        .await
        .unwrap_or_else(|e| panic!("giao dịch quản trị phải đọc được mọi tenant: {e}"));
    assert_eq!(n, 2);
    assert!(admin.commit().await.is_ok());
    f.drop_schema().await;
}

#[tokio::test]
async fn admin_rights_do_not_leak_into_the_next_tenant_transaction() {
    let f = fixture_or_skip!();
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    assert!(insert(&f, &TenantContext::enterprise(a), a, "A").await.is_ok());
    assert!(insert(&f, &TenantContext::enterprise(b), b, "B").await.is_ok());

    let admin = f.db.admin("kiểm thử").await.unwrap_or_else(|e| panic!("{e:?}"));
    assert!(admin.commit().await.is_ok());
    // Cùng kết nối, ngay sau giao dịch quản trị: tenant A vẫn chỉ thấy dòng của mình.
    assert_eq!(count_as_tenant(&f, &TenantContext::enterprise(a)).await, 1);
    f.drop_schema().await;
}

#[tokio::test]
async fn a_rolled_back_tenant_transaction_leaves_nothing_behind() {
    let f = fixture_or_skip!();
    let a = Uuid::now_v7();
    let ctx = TenantContext::enterprise(a);
    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    sqlx::query(&format!(
        "INSERT INTO {} (id, enterprise_id, note) VALUES ($1, $2, 'tạm')",
        f.table()
    ))
    .bind(Uuid::now_v7())
    .bind(a)
    .execute(tx.conn())
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(tx.rollback().await.is_ok());
    assert_eq!(count_as_tenant(&f, &ctx).await, 0);
    f.drop_schema().await;
}

#[tokio::test]
async fn database_errors_become_the_right_problem_classes() {
    let f = fixture_or_skip!();
    let a = Uuid::now_v7();
    let ctx = TenantContext::enterprise(a);

    // Trùng khoá chính → conflict.
    let id = Uuid::now_v7();
    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let sql = format!(
        "INSERT INTO {} (id, enterprise_id, note) VALUES ($1, $2, 'x')",
        f.table()
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(a)
        .execute(tx.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let err = sqlx::query(&sql)
        .bind(id)
        .bind(a)
        .execute(tx.conn())
        .await
        .map_err(map_error);
    let Err(p) = err else {
        panic!("trùng khoá phải lỗi")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Conflict, "DB.DUPLICATE"));
    assert!(p.source_chain().is_some(), "nguyên nhân gốc phải được giữ cho log");
    let _ = tx.rollback().await;

    // Vi phạm ràng buộc kiểm tra → validation.
    let Err(p) = insert(&f, &ctx, a, "").await else {
        panic!("ghi chú rỗng phải bị từ chối")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Validation, "DB.CONSTRAINT"));

    // Không thấy dòng → not_found.
    let mut tx = f.db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let err = sqlx::query(&format!("SELECT note FROM {} WHERE id = $1", f.table()))
        .bind(Uuid::now_v7())
        .fetch_one(tx.conn())
        .await
        .map_err(map_error);
    let Err(p) = err else {
        panic!("phải không thấy dòng")
    };
    assert_eq!(p.class, ErrorClass::NotFound);
    let _ = tx.rollback().await;
    f.drop_schema().await;
}

#[tokio::test]
async fn ping_answers_when_the_database_is_reachable() {
    let f = fixture_or_skip!();
    assert!(f.db.ping().await.is_ok());
    f.drop_schema().await;
}
