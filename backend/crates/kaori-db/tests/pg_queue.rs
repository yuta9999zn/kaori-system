//! `PgQueue` trên Postgres thật: cùng bộ kiểm thử hợp đồng với `MemoryQueue`,
//! cộng những điều chỉ một hàng đợi bền vững mới phải giữ.
//!
//! Cần Postgres như `tenant_isolation.rs` (hai biến môi trường và
//! `--include-ignored`). Mỗi kiểm thử áp migration 0152 vào một schema riêng
//! rồi trỏ `search_path` của tài khoản ứng dụng vào schema đó.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use kaori_core::ErrorClass;
use kaori_db::{map_error, Db, DbConfig, PgQueue, TenantContext};
use kaori_infra::contract::job_queue_contract;
use kaori_infra::{JobQueue, NewJob};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

const MIGRATION: &str = include_str!("../../../migrations/0152_job_queue.sql");

struct Fixture {
    owner_url: String,
    app_url: String,
    schema: String,
    dbs: Vec<Db>,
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
    let schema = format!("kaori_q_test_{}", Uuid::now_v7().simple());
    let mut owner = PgConnection::connect(&owner_url)
        .await
        .unwrap_or_else(|e| panic!("kết nối tài khoản chủ: {e}"));
    let app_role: String = {
        let mut app = PgConnection::connect(&app_url)
            .await
            .unwrap_or_else(|e| panic!("kết nối tài khoản ứng dụng: {e}"));
        sqlx::query_scalar("SELECT current_user::text")
            .fetch_one(&mut app)
            .await
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let ddl = format!(
        "CREATE SCHEMA {schema}; GRANT USAGE ON SCHEMA {schema} TO \"{app_role}\"; SET search_path TO {schema};\n{MIGRATION}"
    );
    sqlx::raw_sql(&ddl)
        .execute(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("áp migration 0152: {e}"));
    let sep = if app_url.contains('?') { '&' } else { '?' };
    let app_url = format!("{app_url}{sep}options=-c%20search_path%3D{schema}");
    Fixture {
        owner_url,
        app_url,
        schema,
        dbs: Vec::new(),
    }
}

impl Fixture {
    async fn db(&mut self, max_connections: u32) -> Db {
        let cfg = DbConfig::new(self.app_url.clone(), max_connections).with_admin(admin_url_for(Some(&self.schema)));
        let (db, _grant) = Db::connect(&cfg)
            .await
            .unwrap_or_else(|e| panic!("mở kho kết nối: {e:?}"));
        self.dbs.push(db.clone());
        db
    }

    async fn drop_schema(&self) {
        for db in &self.dbs {
            db.close().await;
        }
        let mut c = PgConnection::connect(&self.owner_url)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        sqlx::raw_sql(&format!("DROP SCHEMA {} CASCADE", self.schema))
            .execute(&mut c)
            .await
            .unwrap_or_else(|e| panic!("xoá schema thử: {e}"));
    }
}

fn job(tenant: &str, kind: &str) -> NewJob {
    NewJob {
        tenant_id: tenant.to_string(),
        kind: kind.to_string(),
        payload: serde_json::json!({"n": 1}),
    }
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn pg_queue_meets_the_job_queue_contract() {
    let mut f = fixture().await;
    let db = f.db(2).await;
    job_queue_contract(&PgQueue::new(db, 2)).await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_job_whose_worker_died_is_redelivered_after_the_visibility_timeout() {
    let mut f = fixture().await;
    let q = PgQueue::new(f.db(2).await, 3);
    let Ok(id) = q.enqueue(job("t-a", "pipeline.clean")).await else {
        panic!("không xếp được việc")
    };
    let vis = Duration::from_millis(800);
    let Ok(Some(first)) = q.receive(vis).await else {
        panic!("phải nhận được việc")
    };
    assert_eq!(first.attempt, 1);
    // Worker chết: không báo xong, không báo thất bại.
    assert!(
        matches!(q.receive(vis).await, Ok(None)),
        "chưa hết thời gian ẩn thì chưa giao lại"
    );
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let Ok(Some(again)) = q.receive(vis).await else {
        panic!("hết thời gian ẩn phải giao lại")
    };
    assert_eq!((again.id, again.attempt), (id, 2));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_job_whose_worker_died_on_the_last_attempt_goes_to_the_dead_letter_queue() {
    let mut f = fixture().await;
    let q = PgQueue::new(f.db(2).await, 1);
    let Ok(id) = q.enqueue(job("t-a", "llm.summarize")).await else {
        panic!("không xếp được việc")
    };
    let vis = Duration::from_millis(500);
    assert!(matches!(q.receive(vis).await, Ok(Some(_))));
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert!(
        matches!(q.receive(vis).await, Ok(None)),
        "hết số lần thử thì không giao nữa"
    );
    let dead = q.dead_letters().await.unwrap_or_default();
    assert_eq!(dead.len(), 1);
    assert_eq!(dead[0].job.id, id);
    assert!(dead[0].reason.contains("quá thời gian ẩn"), "lý do: {}", dead[0].reason);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn many_workers_receiving_at_once_never_get_the_same_job() {
    let mut f = fixture().await;
    // Hai tiến trình worker, mỗi tiến trình một kho kết nối riêng.
    let q1 = Arc::new(PgQueue::new(f.db(4).await, 3));
    let q2 = Arc::new(PgQueue::new(f.db(4).await, 3));
    let mut expected = HashSet::new();
    for i in 0..40 {
        let Ok(id) = q1.enqueue(job("t-a", &format!("x.n{i}"))).await else {
            panic!("không xếp được việc")
        };
        expected.insert(id);
    }
    let mut tasks = Vec::new();
    for w in 0..8 {
        let q = if w % 2 == 0 { q1.clone() } else { q2.clone() };
        tasks.push(tokio::spawn(async move {
            let mut got = Vec::new();
            while let Ok(Some(j)) = q.receive(Duration::from_secs(60)).await {
                got.push(j.id);
            }
            got
        }));
    }
    let mut all = Vec::new();
    for t in tasks {
        all.extend(t.await.unwrap_or_default());
    }
    let unique: HashSet<String> = all.iter().cloned().collect();
    assert_eq!(all.len(), unique.len(), "có việc bị giao cho hai worker");
    assert_eq!(unique, expected, "mọi việc phải được giao đúng một lần");
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn jobs_survive_a_restart_of_the_process() {
    let mut f = fixture().await;
    let first = f.db(1).await;
    let Ok(id) = PgQueue::new(first.clone(), 3)
        .enqueue(job("t-a", "report.render"))
        .await
    else {
        panic!("không xếp được việc")
    };
    first.close().await;
    // Tiến trình mới, kho kết nối mới.
    let q = PgQueue::new(f.db(1).await, 3);
    let Ok(Some(got)) = q.receive(Duration::from_secs(30)).await else {
        panic!("việc đã xếp phải còn sau khi khởi động lại")
    };
    assert_eq!(got.id, id);
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_tenant_transaction_can_neither_read_nor_write_the_queue() {
    let mut f = fixture().await;
    let db = f.db(1).await;
    let q = PgQueue::new(db.clone(), 3);
    assert!(q.enqueue(job("t-a", "x.y")).await.is_ok());

    let ctx = TenantContext::single(Uuid::now_v7(), Uuid::now_v7()).unwrap_or_else(|e| panic!("{e:?}"));
    let mut tx = db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM job_queue")
        .fetch_one(tx.conn())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(n, 0, "giao dịch tenant không được thấy việc của hàng đợi");
    let err = sqlx::query(
        "INSERT INTO job_queue (id, tenant_id, kind, payload, max_attempts) VALUES ($1, 't-b', 'x.y', '{}', 1)",
    )
    .bind(Uuid::now_v7())
    .execute(tx.conn())
    .await
    .map_err(map_error);
    let Err(p) = err else {
        panic!("giao dịch tenant không được xếp việc thẳng vào bảng")
    };
    // Ghi trái RLS là lỗi của mã Kaori → internal (xem map_error).
    assert_eq!(p.class, ErrorClass::Internal);
    let _ = tx.rollback().await;
    f.drop_schema().await;
}
