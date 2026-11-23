//! Kiểm thử trên Postgres thật (TR-09): RLS, biến phiên và kết nối dùng lại
//! chỉ kiểm được trên cơ sở dữ liệu thật, không kiểm được bằng đối tượng giả.
//!
//! Các kiểm thử cần Postgres bị đánh dấu `ignore` để `cargo test` trên máy
//! không có Postgres báo đúng là "bỏ qua". Chạy chúng:
//!
//! ```text
//! KAORI_TEST_DATABASE_URL=...      # tài khoản có quyền tạo schema
//! KAORI_TEST_APP_DATABASE_URL=...  # tài khoản ứng dụng, KHÔNG vượt được RLS
//! cargo test -p kaori-db -- --include-ignored
//! ```
//!
//! CI chạy với `--include-ignored`. Đã chạy mà thiếu biến thì kiểm thử hỏng.
//!
//! Mỗi kiểm thử dựng một schema riêng có bảng và chính sách giống mẫu của hệ
//! thống thật (policy tenant ép `current_setting(...)::uuid`, policy quản trị
//! theo `app.is_admin`), rồi xoá schema khi xong.

use kaori_core::ErrorClass;
use kaori_db::{map_error, AdminGrant, Db, DbConfig, TenantContext};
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
            .unwrap_or_else(|| panic!("thiếu biến môi trường {k} (xem đầu tệp)"))
    };
    (get("KAORI_TEST_DATABASE_URL"), get("KAORI_TEST_APP_DATABASE_URL"))
}

/// Dựng schema thử; `max_connections = 1` để các giao dịch nối tiếp dùng lại đúng một kết nối.
async fn fixture() -> Fixture {
    let (owner_url, app_url) = urls();
    let schema = format!("kaori_db_test_{}", Uuid::now_v7().simple());
    let mut app = PgConnection::connect(&app_url)
        .await
        .unwrap_or_else(|e| panic!("kết nối tài khoản ứng dụng: {e}"));
    let (app_role, bypass): (String, bool) = sqlx::query_as(
        "SELECT current_user::text, rolbypassrls OR rolsuper FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&mut app)
    .await
    .unwrap_or_else(|e| panic!("đọc quyền tài khoản ứng dụng: {e}"));
    assert!(
        !bypass,
        "tài khoản `{app_role}` vượt được RLS; kiểm thử cần tài khoản ứng dụng không có quyền đó"
    );
    let mut owner = PgConnection::connect(&owner_url)
        .await
        .unwrap_or_else(|e| panic!("kết nối tài khoản chủ: {e}"));
    let ddl = format!(
        r#"
        CREATE SCHEMA {s};
        CREATE TABLE {s}.items (
            id uuid PRIMARY KEY,
            enterprise_id uuid NOT NULL,
            note text NOT NULL,
            CONSTRAINT note_not_blank CHECK (length(note) > 0)
        );
        ALTER TABLE {s}.items ENABLE ROW LEVEL SECURITY;
        CREATE POLICY tenant_items ON {s}.items
            USING (enterprise_id = (current_setting('app.enterprise_id', true))::uuid);
        CREATE POLICY admin_bypass_items ON {s}.items
            USING (current_setting('app.is_admin', true) = 'true');
        -- Bảng không cấp quyền: thiếu quyền là lỗi cấu hình, không phải lỗi của người dùng.
        CREATE TABLE {s}.noperm (id int);
        GRANT USAGE ON SCHEMA {s} TO "{r}";
        GRANT SELECT, INSERT, UPDATE, DELETE ON {s}.items TO "{r}";
        "#,
        s = schema,
        r = app_role
    );
    sqlx::raw_sql(&ddl)
        .execute(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("dựng bảng thử: {e}"));
    let (db, grant) = Db::connect(&DbConfig::new(app_url, 1).with_admin(admin_url_for(None)))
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
    fn table(&self) -> String {
        format!("{}.items", self.schema)
    }

    async fn owner_conn(&self) -> PgConnection {
        PgConnection::connect(&self.owner_url)
            .await
            .unwrap_or_else(|e| panic!("{e}"))
    }

    async fn drop_schema(&self) {
        self.db.close().await;
        let mut c = self.owner_conn().await;
        sqlx::raw_sql(&format!("DROP SCHEMA {} CASCADE", self.schema))
            .execute(&mut c)
            .await
            .unwrap_or_else(|e| panic!("xoá schema thử: {e}"));
    }
}

/// Workspace dùng chung cho các kiểm thử ở tệp này: bảng thử chỉ lọc theo pháp nhân.
const WS: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0001);

fn ctx(id: Uuid) -> TenantContext {
    TenantContext::single(WS, id).unwrap_or_else(|e| panic!("{e:?}"))
}

async fn insert(f: &Fixture, c: &TenantContext, owner: Uuid, note: &str) -> Result<(), kaori_core::Problem> {
    let mut tx = f.db.tenant(c).await?;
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

async fn count_as_tenant(f: &Fixture, c: &TenantContext) -> i64 {
    let mut tx = f.db.tenant(c).await.unwrap_or_else(|e| panic!("{e:?}"));
    let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {}", f.table()))
        .fetch_one(tx.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    tx.commit().await.unwrap_or_else(|e| panic!("{e:?}"));
    n
}

async fn pid(conn: &mut PgConnection) -> i32 {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(conn)
        .await
        .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_nil_id_is_not_a_tenant() {
    let e = Uuid::now_v7();
    assert!(TenantContext::single(WS, Uuid::nil()).is_err());
    assert!(TenantContext::single(Uuid::nil(), e).is_err());
    assert!(TenantContext::new(WS, e, [Uuid::nil()], None).is_err());
    assert!(TenantContext::new(WS, e, [], Some(Uuid::nil())).is_err());
    assert!(TenantContext::new(WS, e, [Uuid::now_v7()], Some(Uuid::now_v7())).is_ok());
}

#[test]
fn the_working_enterprise_is_always_in_scope_once() {
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let c = TenantContext::new(WS, a, [b, a, b], None).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(c.scope(), &[a, b]);
}

#[test]
fn the_connection_string_never_appears_in_debug_output() {
    let cfg = DbConfig::new("postgresql://kaori_app:hunter2@db.internal:5432/kaori", 5);
    let shown = format!("{cfg:?}");
    assert!(!shown.contains("hunter2") && !shown.contains("db.internal"), "{shown}");
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k1_each_tenant_sees_only_its_own_rows() {
    let f = fixture().await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    assert!(insert(&f, &ctx(a), a, "của A").await.is_ok());
    assert!(insert(&f, &ctx(a), a, "của A lần hai").await.is_ok());
    assert!(insert(&f, &ctx(b), b, "của B").await.is_ok());
    assert_eq!(count_as_tenant(&f, &ctx(a)).await, 2);
    assert_eq!(count_as_tenant(&f, &ctx(b)).await, 1);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k12_writing_a_row_for_another_tenant_is_refused_and_reported_as_our_bug() {
    // Mã chỉ lấy tenant từ ngữ cảnh, nên ghi trái RLS là lỗi của Kaori:
    // `internal` để báo động bắt được, không phải 403 đổ cho người dùng.
    let f = fixture().await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let Err(p) = insert(&f, &ctx(a), b, "ghi hộ B").await else {
        panic!("ghi dữ liệu cho tenant khác phải bị từ chối")
    };
    assert_eq!(p.class, ErrorClass::Internal);
    assert!(p.source_chain().unwrap_or_default().contains("row-level security"));
    assert_eq!(count_as_tenant(&f, &ctx(b)).await, 0);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn admin_tx_runs_on_its_own_pool_and_reads_every_tenant_after_tenant_work() {
    // Lỗi của hệ thống cũ: giao dịch tenant rồi giao dịch quản trị trên CÙNG một
    // kết nối, biến phiên tenant đọc lại là chuỗi rỗng và câu đếm ném
    // "invalid input syntax for type uuid". Nay hai loại giao dịch chạy trên hai
    // kho kết nối, hai tài khoản (migration 0155): không bao giờ chung kết nối.
    let f = fixture().await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    assert!(insert(&f, &ctx(a), a, "A").await.is_ok());
    let mut t = f.db.tenant(&ctx(b)).await.unwrap_or_else(|e| panic!("{e:?}"));
    sqlx::query(&format!(
        "INSERT INTO {} (id, enterprise_id, note) VALUES ($1, $2, 'B')",
        f.table()
    ))
    .bind(Uuid::now_v7())
    .bind(b)
    .execute(t.conn())
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    let (tenant_pid, tenant_user): (i32, String) = sqlx::query_as("SELECT pg_backend_pid(), session_user::text")
        .fetch_one(t.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    t.commit().await.unwrap_or_else(|e| panic!("{e:?}"));

    let mut admin =
        f.db.admin(&f.grant, "test.count")
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
    let (admin_pid, admin_user): (i32, String) = sqlx::query_as("SELECT pg_backend_pid(), session_user::text")
        .fetch_one(admin.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_ne!(
        admin_pid, tenant_pid,
        "giao dịch quản trị không chạy trên kết nối của tenant"
    );
    assert_ne!(admin_user, tenant_user, "giao dịch quản trị dùng tài khoản riêng");
    let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {}", f.table()))
        .fetch_one(admin.conn())
        .await
        .unwrap_or_else(|e| panic!("giao dịch quản trị phải đọc được mọi tenant: {e}"));
    assert_eq!(n, 2);
    admin.commit().await.unwrap_or_else(|e| panic!("{e:?}"));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_temp_table_made_for_one_tenant_is_gone_before_the_next_tenant_gets_the_connection() {
    // Bảng tạm không có RLS. Không dọn phiên khi trả kết nối thì B đọc được dữ liệu của A.
    let f = fixture().await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let mut ta = f.db.tenant(&ctx(a)).await.unwrap_or_else(|e| panic!("{e:?}"));
    sqlx::raw_sql("CREATE TEMP TABLE staging (note text); INSERT INTO staging VALUES ('bí mật của A')")
        .execute(ta.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let pid_a = pid(ta.conn()).await;
    ta.commit().await.unwrap_or_else(|e| panic!("{e:?}"));

    let mut tb = f.db.tenant(&ctx(b)).await.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        pid(tb.conn()).await,
        pid_a,
        "kiểm thử phải chạy trên đúng kết nối vừa dùng"
    );
    let leaked = sqlx::query_scalar::<_, String>("SELECT note FROM staging")
        .fetch_all(tb.conn())
        .await;
    assert!(leaked.is_err(), "tenant B đọc được bảng tạm của A: {leaked:?}");
    let _ = tb.rollback().await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn session_settings_do_not_survive_into_the_next_transaction() {
    let f = fixture().await;
    let a = Uuid::now_v7();
    let mut t = f.db.tenant(&ctx(a)).await.unwrap_or_else(|e| panic!("{e:?}"));
    sqlx::raw_sql("SELECT set_config('app.custom_flag', 'x', false); SET statement_timeout = '1h'")
        .execute(t.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    t.commit().await.unwrap_or_else(|e| panic!("{e:?}"));

    let mut t = f.db.tenant(&ctx(a)).await.unwrap_or_else(|e| panic!("{e:?}"));
    let (flag, timeout): (Option<String>, String) =
        sqlx::query_as("SELECT current_setting('app.custom_flag', true), current_setting('statement_timeout')")
            .fetch_one(t.conn())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(flag.unwrap_or_default().is_empty(), "biến phiên tự đặt phải bị xoá");
    assert_eq!(timeout, "30s", "giới hạn thời gian phải về mức của kho kết nối");
    let _ = t.rollback().await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_tenant_transaction_right_after_an_admin_one_sees_only_its_own_rows() {
    let f = fixture().await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    assert!(insert(&f, &ctx(a), a, "A").await.is_ok());
    assert!(insert(&f, &ctx(b), b, "B").await.is_ok());
    let admin =
        f.db.admin(&f.grant, "test.noop")
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
    admin.commit().await.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(count_as_tenant(&f, &ctx(a)).await, 1);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_rolled_back_tenant_transaction_leaves_nothing_behind() {
    let f = fixture().await;
    let a = Uuid::now_v7();
    let mut tx = f.db.tenant(&ctx(a)).await.unwrap_or_else(|e| panic!("{e:?}"));
    sqlx::query(&format!(
        "INSERT INTO {} (id, enterprise_id, note) VALUES ($1, $2, 'tạm')",
        f.table()
    ))
    .bind(Uuid::now_v7())
    .bind(a)
    .execute(tx.conn())
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    tx.rollback().await.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(count_as_tenant(&f, &ctx(a)).await, 0);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn database_errors_become_the_right_problem_classes() {
    let f = fixture().await;
    let a = Uuid::now_v7();
    let c = ctx(a);

    // Trùng khoá chính → conflict.
    let id = Uuid::now_v7();
    let mut tx = f.db.tenant(&c).await.unwrap_or_else(|e| panic!("{e:?}"));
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
    let Err(p) = sqlx::query(&sql)
        .bind(id)
        .bind(a)
        .execute(tx.conn())
        .await
        .map_err(map_error)
    else {
        panic!("trùng khoá phải lỗi")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Conflict, "DB.DUPLICATE"));
    assert!(p.source_chain().is_some(), "nguyên nhân gốc phải được giữ cho log");
    let _ = tx.rollback().await;

    // Vi phạm ràng buộc kiểm tra → validation.
    let Err(p) = insert(&f, &c, a, "").await else {
        panic!("ghi chú rỗng phải bị từ chối")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Validation, "DB.CONSTRAINT"));

    // Không thấy dòng → not_found.
    let mut tx = f.db.tenant(&c).await.unwrap_or_else(|e| panic!("{e:?}"));
    let Err(p) = sqlx::query(&format!("SELECT note FROM {} WHERE id = $1", f.table()))
        .bind(Uuid::now_v7())
        .fetch_one(tx.conn())
        .await
        .map_err(map_error)
    else {
        panic!("phải không thấy dòng")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::NotFound, "DB.NOT_FOUND"));
    let _ = tx.rollback().await;

    // Thiếu quyền trên bảng → internal (lỗi cấu hình).
    let mut tx = f.db.tenant(&c).await.unwrap_or_else(|e| panic!("{e:?}"));
    let Err(p) = sqlx::query(&format!("SELECT * FROM {}.noperm", f.schema))
        .execute(tx.conn())
        .await
        .map_err(map_error)
    else {
        panic!("bảng không cấp quyền phải lỗi")
    };
    assert_eq!(p.class, ErrorClass::Internal);
    let _ = tx.rollback().await;

    // Câu lệnh quá giới hạn thời gian → timeout.
    let mut tx = f.db.tenant(&c).await.unwrap_or_else(|e| panic!("{e:?}"));
    let Err(p) = sqlx::raw_sql("SET LOCAL statement_timeout = '20ms'; SELECT pg_sleep(1)")
        .execute(tx.conn())
        .await
        .map_err(map_error)
    else {
        panic!("câu lệnh quá hạn phải bị huỷ")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Timeout, "DB.TIMEOUT"));
    let _ = tx.rollback().await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_dropped_server_connection_is_temporary_not_a_bug() {
    // Máy chủ cơ sở dữ liệu khởi động lại hoặc chuyển dự phòng: mọi câu lệnh
    // đang chạy nhận 57P01 hoặc mất kết nối. Đó là lỗi tạm thời, người gọi nên thử lại.
    let f = fixture().await;
    let mut tx =
        f.db.tenant(&ctx(Uuid::now_v7()))
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
    let victim = pid(tx.conn()).await;
    let mut owner = f.owner_conn().await;
    sqlx::query("SELECT pg_terminate_backend($1)")
        .bind(victim)
        .execute(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let Err(p) = sqlx::query("SELECT 1").execute(tx.conn()).await.map_err(map_error) else {
        panic!("kết nối đã bị đóng phải lỗi")
    };
    assert_eq!((p.class, p.code.as_str()), (ErrorClass::Unavailable, "DB.UNAVAILABLE"));
    assert!(p.retry_after_s.is_some(), "lỗi tạm thời phải kèm thời gian thử lại");
    drop(tx);
    // Kho kết nối tự thay kết nối hỏng.
    assert!(f.db.ping().await.is_ok());
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn ping_answers_when_the_database_is_reachable() {
    let f = fixture().await;
    assert!(f.db.ping().await.is_ok());
    f.drop_schema().await;
}
