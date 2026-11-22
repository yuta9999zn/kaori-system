//! Bộ nối `JobQueue` trên bảng `job_queue` của Postgres (migration 0152).
//!
//! Giữ cùng hợp đồng với `MemoryQueue` và qua cùng bộ kiểm thử hợp đồng
//! (`kaori_infra::contract::job_queue_contract`):
//!
//! - Nhận việc bằng `FOR UPDATE SKIP LOCKED`: nhiều worker cùng nhận không bao
//!   giờ lấy trùng một việc, và không chờ khoá của nhau.
//! - Thời gian ẩn tính theo đồng hồ của Postgres, nên các worker trên nhiều máy
//!   không lệch nhau vì đồng hồ máy.
//! - Báo xong thì xoá dòng; hết số lần thử thì dòng chuyển `dead` kèm lý do.
//!
//! Bảng đọc xuyên tenant nên mọi câu lệnh chạy trong giao dịch quản trị. Không
//! ghi log `db.admin_tx.begin` ở mức info cho từng lần hỏi việc: worker hỏi mỗi
//! giây, log đó sẽ chỉ còn là tiếng ồn.

use std::time::Duration;

use async_trait::async_trait;
use kaori_core::ids::new_id;
use kaori_core::Problem;
use kaori_infra::{DeadJob, Job, JobQueue, NewJob};
use sqlx::Row;
use uuid::Uuid;

use crate::{map_error, Db};

/// Lý do ghi cho việc hết hạn ẩn mà không được báo xong; trùng với `MemoryQueue`.
const EXPIRED_REASON: &str = "quá thời gian ẩn mà không được báo xong";
/// Số việc tối đa `dead_letters` trả về, cũ nhất trước.
const DEAD_LETTER_LIMIT: i64 = 500;

pub struct PgQueue {
    db: Db,
    max_attempts: i32,
}

impl PgQueue {
    pub fn new(db: Db, max_attempts: u32) -> Self {
        PgQueue {
            db,
            max_attempts: i32::try_from(max_attempts.max(1)).unwrap_or(i32::MAX),
        }
    }
}

fn job_from_row(row: &sqlx::postgres::PgRow) -> Result<Job, Problem> {
    let id: Uuid = row.try_get("id").map_err(map_error)?;
    let attempt: i32 = row.try_get("attempt").map_err(map_error)?;
    Ok(Job {
        // Cùng định dạng với `kaori_core::ids::new_id` để mã việc đi một vòng không đổi.
        id: id.simple().to_string(),
        tenant_id: row.try_get("tenant_id").map_err(map_error)?,
        kind: row.try_get("kind").map_err(map_error)?,
        payload: row.try_get("payload").map_err(map_error)?,
        attempt: u32::try_from(attempt).unwrap_or(0),
    })
}

#[async_trait]
impl JobQueue for PgQueue {
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem> {
        if job.tenant_id.trim().is_empty() || job.kind.trim().is_empty() {
            return Err(Problem::validation(
                "QUEUE.INVALID_JOB",
                "Việc phải có tenant và loại việc.",
            ));
        }
        let id = new_id();
        let uuid = Uuid::parse_str(&id).map_err(Problem::internal)?;
        let mut tx = self.db.admin_tx("queue.enqueue", false).await?;
        sqlx::query("INSERT INTO job_queue (id, tenant_id, kind, payload, max_attempts) VALUES ($1, $2, $3, $4, $5)")
            .bind(uuid)
            .bind(&job.tenant_id)
            .bind(&job.kind)
            .bind(&job.payload)
            .bind(self.max_attempts)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
        tx.commit().await?;
        Ok(id)
    }

    async fn receive(&self, visibility: Duration) -> Result<Option<Job>, Problem> {
        let mut tx = self.db.admin_tx("queue.receive", false).await?;
        // Việc đang chạy đã hết hạn ẩn và đã dùng hết số lần thử: worker của nó
        // đã chết ở lần cuối, chuyển sang hàng đợi lỗi thay vì giao thêm lần nữa.
        sqlx::query(
            "UPDATE job_queue SET status = 'dead', last_error = $1, updated_at = now() \
             WHERE status = 'running' AND visible_at <= now() AND attempt >= max_attempts",
        )
        .bind(EXPIRED_REASON)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        let row = sqlx::query(
            "UPDATE job_queue SET status = 'running', attempt = attempt + 1, \
                    visible_at = now() + make_interval(secs => $1), updated_at = now() \
             WHERE id = ( \
                 SELECT id FROM job_queue \
                 WHERE status <> 'dead' AND visible_at <= now() \
                 ORDER BY seq \
                 FOR UPDATE SKIP LOCKED \
                 LIMIT 1) \
             RETURNING id, tenant_id, kind, payload, attempt",
        )
        .bind(visibility.as_secs_f64())
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        let job = row.as_ref().map(job_from_row).transpose()?;
        tx.commit().await?;
        Ok(job)
    }

    async fn ack(&self, job_id: &str) -> Result<(), Problem> {
        // Mã không phải UUID thì không thể là việc của hàng đợi này: như mã lạ, không làm gì.
        let Ok(id) = Uuid::parse_str(job_id) else {
            return Ok(());
        };
        let mut tx = self.db.admin_tx("queue.ack", false).await?;
        sqlx::query("DELETE FROM job_queue WHERE id = $1 AND status = 'running'")
            .bind(id)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
        tx.commit().await
    }

    async fn nack(&self, job_id: &str, reason: &str) -> Result<(), Problem> {
        let Ok(id) = Uuid::parse_str(job_id) else {
            return Ok(());
        };
        let mut tx = self.db.admin_tx("queue.nack", false).await?;
        sqlx::query(
            "UPDATE job_queue SET \
                 status = CASE WHEN attempt >= max_attempts THEN 'dead' ELSE 'ready' END, \
                 visible_at = now(), last_error = $2, updated_at = now() \
             WHERE id = $1 AND status = 'running'",
        )
        .bind(id)
        .bind(reason)
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        tx.commit().await
    }

    async fn dead_letters(&self) -> Result<Vec<DeadJob>, Problem> {
        let mut tx = self.db.admin_tx("queue.dead_letters", true).await?;
        let rows = sqlx::query(
            "SELECT id, tenant_id, kind, payload, attempt, coalesce(last_error, '') AS last_error \
             FROM job_queue WHERE status = 'dead' ORDER BY seq LIMIT $1",
        )
        .bind(DEAD_LETTER_LIMIT)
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
}
