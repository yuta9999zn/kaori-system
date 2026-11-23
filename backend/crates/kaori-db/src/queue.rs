//! Bộ nối `JobQueue` trên bảng `job_queue` của Postgres (migration 0152, 0158).
//!
//! Giữ cùng hợp đồng với `MemoryQueue` và qua cùng bộ kiểm thử hợp đồng
//! (`kaori_infra::contract::job_queue_contract`):
//!
//! - Nhận việc bằng `FOR UPDATE SKIP LOCKED`: nhiều worker cùng nhận không bao
//!   giờ lấy trùng một việc, và không chờ khoá của nhau.
//! - Mỗi lần giao ghi một mã thuê (`lease_id`); báo xong hay báo lỗi phải đúng
//!   mã đó.
//! - Thời gian ẩn và giãn cách thử lại tính theo đồng hồ của Postgres, nên các
//!   worker trên nhiều máy không lệch nhau vì đồng hồ máy.
//! - Báo xong thì xoá dòng; hết số lần thử thì dòng chuyển `dead` kèm lý do.
//!
//! Xếp việc đi qua hàm `kaori_enqueue` (chống trùng, hẹn giờ). [`enqueue_in`] và
//! [`publish_in`] xếp việc TRONG giao dịch của người gọi, kể cả giao dịch
//! tenant: ghi dữ liệu và phát sự kiện cùng commit hoặc cùng huỷ.
//!
//! Bảng đọc xuyên tenant nên các thao tác của worker chạy trong giao dịch quản
//! trị. Không ghi log `db.admin_tx.begin` ở mức info cho từng lần hỏi việc:
//! worker hỏi mỗi giây, log đó sẽ chỉ còn là tiếng ồn.

use std::time::Duration;

use async_trait::async_trait;
use kaori_core::Problem;
use kaori_infra::{DeadJob, Event, Job, JobQueue, NewJob, QueueStats, Subscriptions};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::{map_error, Db};

/// Lý do ghi cho việc hết hạn ẩn mà không được báo xong; trùng với `MemoryQueue`.
const EXPIRED_REASON: &str = "quá thời gian ẩn mà không được báo xong";
/// Số lần thử mặc định của việc xếp bằng [`enqueue_in`] / [`publish_in`].
pub const DEFAULT_MAX_ATTEMPTS: u32 = 5;

pub struct PgQueue {
    db: Db,
    max_attempts: i32,
    backoff: Duration,
}

impl PgQueue {
    /// Giãn cách thử lại mặc định 1 giây (`kaori_infra::retry_delay`).
    pub fn new(db: Db, max_attempts: u32) -> Self {
        PgQueue {
            db,
            max_attempts: i32::try_from(max_attempts.max(1)).unwrap_or(i32::MAX),
            backoff: Duration::from_secs(1),
        }
    }

    /// Đổi khoảng giãn cách gốc (kiểm thử dùng `Duration::ZERO`).
    pub fn with_backoff(mut self, base: Duration) -> Self {
        self.backoff = base;
        self
    }
}

fn job_from_row(row: &sqlx::postgres::PgRow) -> Result<Job, Problem> {
    let id: Uuid = row.try_get("id").map_err(map_error)?;
    let attempt: i32 = row.try_get("attempt").map_err(map_error)?;
    let lease: Option<Uuid> = row.try_get("lease_id").map_err(map_error)?;
    Ok(Job {
        // Cùng định dạng với `kaori_core::ids::new_id` để mã việc đi một vòng không đổi.
        id: id.simple().to_string(),
        tenant_id: row.try_get("tenant_id").map_err(map_error)?,
        kind: row.try_get("kind").map_err(map_error)?,
        payload: row.try_get("payload").map_err(map_error)?,
        attempt: u32::try_from(attempt).unwrap_or(0),
        lease: lease.map(|l| l.simple().to_string()).unwrap_or_default(),
    })
}

/// Mã việc và mã thuê; mã không phải UUID thì không thể là của hàng đợi này.
fn ids(job: &Job) -> Option<(Uuid, Uuid)> {
    Some((Uuid::parse_str(&job.id).ok()?, Uuid::parse_str(&job.lease).ok()?))
}

fn invalid(job: &NewJob) -> Option<Problem> {
    let bad_key = job
        .dedupe_key
        .as_deref()
        .is_some_and(|k| k.trim().is_empty() || k.len() > 300);
    (job.tenant_id.trim().is_empty() || job.kind.trim().is_empty() || bad_key).then(|| {
        Problem::validation(
            "QUEUE.INVALID_JOB",
            "Việc phải có tenant và loại việc; khoá chống trùng (nếu có) dài 1–300 ký tự.",
        )
    })
}

/// Xếp một việc trong giao dịch của người gọi. Giao dịch tenant chỉ xếp được
/// việc của pháp nhân đang làm việc (`QUEUE.TENANT_MISMATCH`). Trả mã việc
/// (mã việc đã có nếu trùng khoá chống trùng).
pub async fn enqueue_in(conn: &mut PgConnection, job: NewJob, max_attempts: u32) -> Result<String, Problem> {
    if let Some(p) = invalid(&job) {
        return Err(p);
    }
    let id: Uuid = sqlx::query_scalar("SELECT kaori_enqueue($1, $2, $3, $4, $5, $6, $7)")
        .bind(Uuid::now_v7())
        .bind(&job.tenant_id)
        .bind(&job.kind)
        .bind(&job.payload)
        .bind(job.dedupe_key.as_deref())
        .bind(job.delay.as_secs_f64())
        .bind(i32::try_from(max_attempts.max(1)).unwrap_or(i32::MAX))
        .fetch_one(conn)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(d) if d.code().as_deref() == Some("42501") => Problem::forbidden(
                "QUEUE.TENANT_MISMATCH",
                "Không xếp được việc cho pháp nhân khác pháp nhân đang làm việc.",
            )
            .with_source(e),
            _ => map_error(e),
        })?;
    Ok(id.simple().to_string())
}

/// Phát một sự kiện trong giao dịch của người gọi: một việc cho mỗi người nhận
/// (`Subscriptions`), khoá chống trùng là mã sự kiện. Trả mã sự kiện.
pub async fn publish_in<E: Event>(
    conn: &mut PgConnection,
    subs: &Subscriptions,
    tenant_id: &str,
    event_id: Option<&str>,
    data: &E,
) -> Result<String, Problem> {
    let id = event_id.map_or_else(kaori_core::ids::new_id, str::to_string);
    for job in subs.jobs_for(tenant_id, &id, data)? {
        enqueue_in(&mut *conn, job, DEFAULT_MAX_ATTEMPTS).await?;
    }
    Ok(id)
}

#[async_trait]
impl JobQueue for PgQueue {
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem> {
        if let Some(p) = invalid(&job) {
            return Err(p);
        }
        let mut tx = self.db.admin_tx("queue.enqueue", false).await?;
        let id = enqueue_in(tx.conn(), job, u32::try_from(self.max_attempts).unwrap_or(1)).await?;
        tx.commit().await?;
        Ok(id)
    }

    async fn receive(&self, visibility: Duration) -> Result<Option<Job>, Problem> {
        let mut tx = self.db.admin_tx("queue.receive", false).await?;
        // Việc đang chạy đã hết hạn ẩn và đã dùng hết số lần thử: worker của nó
        // đã chết ở lần cuối, chuyển sang hàng đợi lỗi thay vì giao thêm lần nữa.
        sqlx::query(
            "UPDATE job_queue SET status = 'dead', last_error = $1, lease_id = NULL, updated_at = now() \
             WHERE status = 'running' AND visible_at <= now() AND attempt >= max_attempts",
        )
        .bind(EXPIRED_REASON)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        let row = sqlx::query(
            "UPDATE job_queue SET status = 'running', attempt = attempt + 1, lease_id = $2, \
                    visible_at = now() + make_interval(secs => $1), updated_at = now() \
             WHERE id = ( \
                 SELECT id FROM job_queue \
                 WHERE status <> 'dead' AND visible_at <= now() \
                 ORDER BY seq \
                 FOR UPDATE SKIP LOCKED \
                 LIMIT 1) \
             RETURNING id, tenant_id, kind, payload, attempt, lease_id",
        )
        .bind(visibility.as_secs_f64())
        .bind(Uuid::now_v7())
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        let job = row.as_ref().map(job_from_row).transpose()?;
        tx.commit().await?;
        Ok(job)
    }

    async fn ack(&self, job: &Job) -> Result<(), Problem> {
        let Some((id, lease)) = ids(job) else {
            return Ok(());
        };
        let mut tx = self.db.admin_tx("queue.ack", false).await?;
        sqlx::query("DELETE FROM job_queue WHERE id = $1 AND lease_id = $2 AND status = 'running'")
            .bind(id)
            .bind(lease)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
        tx.commit().await
    }

    async fn nack(&self, job: &Job, reason: &str) -> Result<(), Problem> {
        let Some((id, lease)) = ids(job) else {
            return Ok(());
        };
        let mut tx = self.db.admin_tx("queue.nack", false).await?;
        sqlx::query(
            "UPDATE job_queue SET \
                 status = CASE WHEN attempt >= max_attempts THEN 'dead' ELSE 'ready' END, \
                 visible_at = now() + make_interval(secs => least($4 * power(2, greatest(attempt - 1, 0)), 300)), \
                 lease_id = NULL, last_error = $3, updated_at = now() \
             WHERE id = $1 AND lease_id = $2 AND status = 'running'",
        )
        .bind(id)
        .bind(lease)
        .bind(reason)
        .bind(self.backoff.as_secs_f64())
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        tx.commit().await
    }

    async fn dead_letters(&self, limit: usize) -> Result<Vec<DeadJob>, Problem> {
        let mut tx = self.db.admin_tx("queue.dead_letters", true).await?;
        let rows = sqlx::query(
            "SELECT id, tenant_id, kind, payload, attempt, lease_id, coalesce(last_error, '') AS last_error \
             FROM job_queue WHERE status = 'dead' ORDER BY seq LIMIT $1",
        )
        .bind(i64::try_from(limit).unwrap_or(i64::MAX))
        .fetch_all(tx.conn())
        .await
        .map_err(map_error)?;
        tx.commit().await?;
        rows.iter()
            .map(|r| {
                Ok(DeadJob {
                    job: job_from_row(r)?,
                    reason: r.try_get("last_error").map_err(map_error)?,
                })
            })
            .collect()
    }

    async fn requeue_dead(&self, job_id: &str) -> Result<bool, Problem> {
        let Ok(id) = Uuid::parse_str(job_id) else {
            return Ok(false);
        };
        let mut tx = self.db.admin_tx("queue.requeue_dead", true).await?;
        let n = sqlx::query(
            "UPDATE job_queue SET status = 'ready', attempt = 0, visible_at = now(), lease_id = NULL, updated_at = now() \
             WHERE id = $1 AND status = 'dead'",
        )
        .bind(id)
        .execute(tx.conn())
        .await
        .map_err(map_error)?
        .rows_affected();
        tx.commit().await?;
        Ok(n > 0)
    }

    async fn discard_dead(&self, job_id: &str) -> Result<bool, Problem> {
        let Ok(id) = Uuid::parse_str(job_id) else {
            return Ok(false);
        };
        let mut tx = self.db.admin_tx("queue.discard_dead", true).await?;
        let n = sqlx::query("DELETE FROM job_queue WHERE id = $1 AND status = 'dead'")
            .bind(id)
            .execute(tx.conn())
            .await
            .map_err(map_error)?
            .rows_affected();
        tx.commit().await?;
        Ok(n > 0)
    }

    async fn stats(&self) -> Result<QueueStats, Problem> {
        let mut tx = self.db.admin_tx("queue.stats", false).await?;
        let row = sqlx::query(
            "SELECT \
                 count(*) FILTER (WHERE status = 'ready' AND visible_at <= now()) AS ready, \
                 count(*) FILTER (WHERE status = 'ready' AND visible_at > now()) AS delayed, \
                 count(*) FILTER (WHERE status = 'running') AS running, \
                 count(*) FILTER (WHERE status = 'dead') AS dead, \
                 extract(epoch FROM now() - min(enqueued_at) FILTER (WHERE status = 'ready' AND visible_at <= now()))::float8 AS oldest \
             FROM job_queue",
        )
        .fetch_one(tx.conn())
        .await
        .map_err(map_error)?;
        tx.commit().await?;
        let n = |c: &str| -> Result<u64, Problem> {
            let v: i64 = row.try_get(c).map_err(map_error)?;
            Ok(u64::try_from(v).unwrap_or(0))
        };
        Ok(QueueStats {
            ready: n("ready")?,
            delayed: n("delayed")?,
            running: n("running")?,
            dead: n("dead")?,
            oldest_ready_s: row.try_get("oldest").map_err(map_error)?,
        })
    }
}
