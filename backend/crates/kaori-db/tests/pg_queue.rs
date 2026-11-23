//! `PgQueue` trên Postgres thật: cùng bộ kiểm thử hợp đồng với `MemoryQueue`,
//! cộng những điều chỉ một hàng đợi bền vững mới phải giữ.
//!
//! Cần Postgres như `tenant_isolation.rs` (hai biến môi trường và
//! `--include-ignored`). Mỗi kiểm thử áp toàn bộ migration vào một schema riêng
//! rồi trỏ `search_path` của tài khoản ứng dụng vào schema đó.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use kaori_core::ErrorClass;
use kaori_db::{map_error, Db, DbConfig, PgQueue, TenantContext};
use kaori_infra::contract::{job_queue_contract, job_queue_lease_contract};
use kaori_infra::{JobQueue, NewJob};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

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
        "CREATE SCHEMA {schema}; GRANT USAGE ON SCHEMA {schema} TO \"{app_role}\"; SET search_path TO {schema};"
    );
    sqlx::raw_sql(&ddl)
        .execute(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("tạo schema thử: {e}"));
    // Toàn bộ migration: hàm `kaori_enqueue` (0158) dựa vào `kaori_is_admin` (0153, 0155).
    kaori_db::MIGRATOR
        .run(&mut owner)
        .await
        .unwrap_or_else(|e| panic!("áp migration: {e}"));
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

    async fn db_with_grant(&mut self, max_connections: u32) -> (Db, kaori_db::AdminGrant) {
        let cfg = DbConfig::new(self.app_url.clone(), max_connections).with_admin(admin_url_for(Some(&self.schema)));
        let (db, grant) = Db::connect(&cfg)
            .await
            .unwrap_or_else(|e| panic!("mở kho kết nối: {e:?}"));
        self.dbs.push(db.clone());
        (db, grant.unwrap_or_else(|| panic!("thiếu kho quản trị")))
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
    NewJob::new(tenant, kind, serde_json::json!({"n": 1}))
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn pg_queue_meets_the_job_queue_contract() {
    let mut f = fixture().await;
    let db = f.db(2).await;
    job_queue_contract(&PgQueue::new(db, 2).with_backoff(Duration::ZERO)).await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn pg_queue_meets_the_lease_contract() {
    // Mã thuê cũ thật (UUID của lần giao trước) chạm tới câu lệnh ack/nack.
    let mut f = fixture().await;
    let db = f.db(2).await;
    job_queue_lease_contract(&PgQueue::new(db, 2), Duration::from_millis(600)).await;
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn k1_a_tenant_transaction_cannot_queue_for_another_tenant_or_queue_platform_jobs() {
    use kaori_db::queue::enqueue_in;
    let mut f = fixture().await;
    let db = f.db(2).await;
    let ent = Uuid::now_v7();
    let other = Uuid::now_v7().to_string();
    let ctx = TenantContext::single(Uuid::now_v7(), ent).unwrap_or_else(|e| panic!("{e:?}"));
    let blocked = |r: Result<String, kaori_core::Problem>, code: &str| matches!(&r, Err(p) if p.code == code && p.class == ErrorClass::Internal);

    // Tự bật cờ quản trị: hàm kiểm tài khoản đăng nhập, không chỉ biến phiên.
    let mut tx = db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let _ = sqlx::query("SELECT set_config('app.is_admin', 'true', true)")
        .execute(tx.conn())
        .await;
    assert!(blocked(
        enqueue_in(tx.conn(), job(&other, "x.y"), 3).await,
        "QUEUE.TENANT_MISMATCH"
    ));
    let _ = tx.rollback().await;

    // Pháp nhân đang làm việc rỗng: không xếp được cho ai.
    let mut tx = db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let _ = sqlx::query("SELECT set_config('app.enterprise_id', '', true)")
        .execute(tx.conn())
        .await;
    assert!(blocked(
        enqueue_in(tx.conn(), job("", "x.y"), 3).await,
        "QUEUE.INVALID_JOB"
    ));
    assert!(blocked(
        enqueue_in(tx.conn(), job(&ent.to_string(), "x.y"), 3).await,
        "QUEUE.TENANT_MISMATCH"
    ));
    let _ = tx.rollback().await;

    // Việc của nền tảng: giao dịch tenant không xếp được, kể cả cho chính mình.
    let mut tx = db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    assert!(blocked(
        enqueue_in(tx.conn(), job(&ent.to_string(), "platform.tenant_purge"), 3).await,
        "QUEUE.KIND_NOT_ALLOWED"
    ));
    let _ = tx.rollback().await;
    // Giao dịch quản trị thì được.
    let q = PgQueue::new(db.clone(), 3);
    assert!(q.enqueue(job(&ent.to_string(), "platform.tenant_purge")).await.is_ok());
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn the_enqueue_function_refuses_oversized_jobs_and_caps_attempts_even_when_called_directly() {
    // Lớp phòng thủ thứ hai, khi mã gọi thẳng hàm SQL mà không qua NewJob::check.
    let mut f = fixture().await;
    let (db, grant) = f.db_with_grant(2).await;
    let call = |payload: serde_json::Value, delay_s: f64, max: i32| {
        let (db, grant) = (db.clone(), grant.clone());
        async move {
            let mut tx = db
                .admin(&grant, "test.enqueue")
                .await
                .unwrap_or_else(|e| panic!("{e:?}"));
            let r: Result<Uuid, sqlx::Error> =
                sqlx::query_scalar("SELECT kaori_enqueue($1, 't-a', 'x.y', $2, NULL, $3, $4)")
                    .bind(Uuid::now_v7())
                    .bind(payload)
                    .bind(delay_s)
                    .bind(max)
                    .fetch_one(tx.conn())
                    .await;
            let _ = tx.commit().await;
            r
        }
    };
    let big = serde_json::json!({ "s": "x".repeat(600 * 1024) });
    assert!(call(big, 0.0, 3).await.is_err(), "nội dung quá lớn");
    assert!(
        call(serde_json::json!({}), 8.0 * 24.0 * 3600.0, 3).await.is_err(),
        "hẹn quá 7 ngày"
    );
    assert!(call(serde_json::json!({}), 0.0, 1_000_000).await.is_ok());
    let q = PgQueue::new(db.clone(), 3);
    let Ok(Some(j)) = q.receive(Duration::from_secs(30)).await else {
        panic!("phải nhận được việc")
    };
    assert_eq!(
        j.max_attempts,
        kaori_infra::MAX_ATTEMPTS_CAP,
        "số lần thử bị hạ về trần"
    );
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
    let dead = q.dead_letters(100).await.unwrap_or_default();
    assert_eq!(dead.len(), 1);
    assert_eq!(dead[0].id, id);
    assert_eq!(dead[0].reason, kaori_infra::EXPIRED_REASON);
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

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_failed_job_waits_before_its_retry() {
    let mut f = fixture().await;
    let q = PgQueue::new(f.db(2).await, 3).with_backoff(Duration::from_millis(700));
    assert!(q.enqueue(job("t-a", "llm.summarize")).await.is_ok());
    let vis = Duration::from_secs(30);
    let Ok(Some(first)) = q.receive(vis).await else {
        panic!("phải nhận được việc")
    };
    assert!(q.nack(&first, "lỗi tạm").await.is_ok());
    assert!(
        matches!(q.receive(vis).await, Ok(None)),
        "chưa hết giãn cách thì chưa giao lại"
    );
    assert_eq!(q.stats().await.map(|s| s.delayed).ok(), Some(1));
    tokio::time::sleep(Duration::from_millis(900)).await;
    assert!(matches!(q.receive(vis).await, Ok(Some(j)) if j.attempt == 2));
    f.drop_schema().await;
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn a_tenant_transaction_publishes_only_for_its_own_enterprise_and_only_if_it_commits() {
    use kaori_db::queue::{enqueue_in, publish_in};
    use kaori_infra::{Event, Subscriptions};
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    struct CleanDone {
        run_id: String,
    }
    impl Event for CleanDone {
        const KIND: &'static str = "pipeline.silver_completed.v1";
    }

    let mut f = fixture().await;
    let db = f.db(2).await;
    let q = PgQueue::new(db.clone(), 3);
    let subs = Subscriptions::new()
        .on::<CleanDone>("analysis.run_queued")
        .on::<CleanDone>("gold.aggregate");
    let ent = Uuid::now_v7();
    let ctx = TenantContext::single(Uuid::now_v7(), ent).unwrap_or_else(|e| panic!("{e:?}"));

    // Huỷ giao dịch: sự kiện cũng không còn (outbox giao dịch).
    let mut tx = db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    let ev = CleanDone { run_id: "r1".into() };
    assert!(publish_in(tx.conn(), &subs, &ent.to_string(), "silver:r1", &ev)
        .await
        .is_ok());
    let _ = tx.rollback().await;
    assert_eq!(
        q.stats().await.map(|s| s.ready).ok(),
        Some(0),
        "giao dịch huỷ thì không có việc"
    );

    // Commit: hai người nhận, hai việc; phát lại cùng mã không thêm việc.
    let mut tx = db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    assert!(publish_in(tx.conn(), &subs, &ent.to_string(), "silver:r1", &ev)
        .await
        .is_ok());
    assert!(publish_in(tx.conn(), &subs, &ent.to_string(), "silver:r1", &ev)
        .await
        .is_ok());
    // Xếp việc cho pháp nhân khác: bị chặn.
    let other = enqueue_in(tx.conn(), job(&Uuid::now_v7().to_string(), "x.y"), 3).await;
    assert!(
        matches!(&other, Err(p) if p.code == "QUEUE.TENANT_MISMATCH" && p.class == ErrorClass::Internal),
        "lệch tenant là lỗi của mã Kaori, phải báo động: {other:?}"
    );
    let _ = tx.rollback().await;
    let mut tx = db.tenant(&ctx).await.unwrap_or_else(|e| panic!("{e:?}"));
    assert!(publish_in(tx.conn(), &subs, &ent.to_string(), "silver:r1", &ev)
        .await
        .is_ok());
    assert!(publish_in(tx.conn(), &subs, &ent.to_string(), "silver:r1", &ev)
        .await
        .is_ok());
    assert!(tx.commit().await.is_ok());
    assert_eq!(
        q.stats().await.map(|s| s.ready).ok(),
        Some(2),
        "một việc cho mỗi người nhận, không trùng"
    );
    f.drop_schema().await;
}
