//! Bộ nối `JobQueue` trên bảng `job_queue` của Postgres (migration 0152, 0158).
//!
//! Giữ cùng hợp đồng với `MemoryQueue` và qua cùng bộ kiểm thử hợp đồng
//! (`kaori_infra::contract`):
//!
//! - Nhận việc bằng `FOR UPDATE SKIP LOCKED`: nhiều worker cùng nhận không bao
//!   giờ lấy trùng một việc, và không chờ khoá của nhau.
//! - Mỗi lần giao ghi một mã thuê (`lease_id`); báo xong hay báo lỗi phải đúng
//!   mã đó.
//! - Thời gian ẩn và giãn cách thử lại tính theo đồng hồ của Postgres, nên các
//!   worker trên nhiều máy không lệch nhau vì đồng hồ máy.
//! - Báo xong thì xoá dòng; hết số lần thử thì dòng chuyển `dead` kèm lý do.
//!
//! Xếp việc đi qua hàm `kaori_enqueue` (chống trùng, hẹn giờ, chốt tenant).
//! [`enqueue_in`] và [`publish_in`] xếp việc TRONG giao dịch của người gọi, kể
//! cả giao dịch tenant: ghi dữ liệu và phát sự kiện cùng commit hoặc cùng huỷ.
//! Đây là API riêng của bộ nối Postgres: thêm bộ nối khác (SQS) thì cần một
//! bước chuyển từ bảng sang bộ nối đó trước khi đổi `KAORI_QUEUE`.
//!
//! Các hàm `*_in(conn)` khác (số liệu, hàng đợi lỗi) cho trang quản trị: chạy
//! trong giao dịch quản trị của người gọi, cùng dòng nhật ký kiểm toán, trên
//! MỘT kết nối.
//!
//! Bảng đọc xuyên tenant nên các thao tác của worker chạy trong giao dịch quản
//! trị. Không ghi log `db.admin_tx.begin` ở mức info cho từng lần hỏi việc:
//! worker hỏi mỗi giây, log đó sẽ chỉ còn là tiếng ồn.

use std::time::Duration;

use async_trait::async_trait;
use kaori_core::{ErrorClass, Problem};
use kaori_infra::{
    DeadJob, Event, Job, JobQueue, NewJob, QueueStats, Subscriptions, EXPIRED_REASON, MAX_ATTEMPTS_CAP, MAX_VISIBILITY,
};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::{map_error, Db};

/// Số lần thử mặc định của việc xếp bằng [`enqueue_in`] / [`publish_in`].
pub const DEFAULT_MAX_ATTEMPTS: u32 = 5;

pub struct PgQueue {
    db: Db,
    max_attempts: u32,
    backoff: Duration,
}

impl PgQueue {
    /// Giãn cách thử lại mặc định 1 giây (`kaori_infra::retry_delay`).
    /// `max_attempts` trong 1..=`MAX_ATTEMPTS_CAP`.
    /// Đòi `AdminGrant`: hàng đợi đọc và ghi việc của mọi tenant.
    pub fn new(db: Db, _grant: &crate::AdminGrant, max_attempts: u32) -> Self {
        PgQueue {
            db,
            max_attempts: max_attempts.clamp(1, MAX_ATTEMPTS_CAP),
            backoff: Duration::from_secs(1),
        }
    }

    /// Đổi khoảng giãn cách gốc (kiểm thử dùng `Duration::ZERO`).
    pub fn with_backoff(mut self, base: Duration) -> Self {
        self.backoff = base;
        self
    }
}

fn int(row: &sqlx::postgres::PgRow, col: &str) -> Result<u32, Problem> {
    let v: i32 = row.try_get(col).map_err(map_error)?;
    Ok(u32::try_from(v).unwrap_or(0))
}

fn job_from_row(row: &sqlx::postgres::PgRow) -> Result<Job, Problem> {
    let id: Uuid = row.try_get("id").map_err(map_error)?;
    let lease: Option<Uuid> = row.try_get("lease_id").map_err(map_error)?;
    Ok(Job {
        // Cùng định dạng với `kaori_core::ids::new_id` để mã việc đi một vòng không đổi.
        id: id.simple().to_string(),
        tenant_id: row.try_get("tenant_id").map_err(map_error)?,
        kind: row.try_get("kind").map_err(map_error)?,
        payload: row.try_get("payload").map_err(map_error)?,
        attempt: int(row, "attempt")?,
        max_attempts: int(row, "max_attempts")?,
        lease: lease.map(|l| l.simple().to_string()).unwrap_or_default(),
    })
}

/// Dòng có `id, tenant_id, kind, attempt, last_error`.
fn dead_from_row(row: &sqlx::postgres::PgRow) -> Result<DeadJob, Problem> {
    let id: Uuid = row.try_get("id").map_err(map_error)?;
    let reason: Option<String> = row.try_get("last_error").map_err(map_error)?;
    Ok(DeadJob {
        id: id.simple().to_string(),
        tenant_id: row.try_get("tenant_id").map_err(map_error)?,
        kind: row.try_get("kind").map_err(map_error)?,
        attempt: int(row, "attempt")?,
        reason: reason.unwrap_or_default(),
    })
}

/// Mã việc và mã thuê; mã không phải UUID thì không thể là của hàng đợi này.
fn ids(job: &Job) -> Option<(Uuid, Uuid)> {
    Some((Uuid::parse_str(&job.id).ok()?, Uuid::parse_str(&job.lease).ok()?))
}

/// Lỗi của `kaori_enqueue`. Tenant và loại việc do mã Kaori đặt (K-12), nên
/// mọi lần bị chặn là lỗi lập trình hoặc dấu hiệu bị khai thác: lớp `internal`
/// để báo động bắt được, không phải 4xx.
fn enqueue_error(e: sqlx::Error) -> Problem {
    let code = match &e {
        sqlx::Error::Database(d) => d.code().map(|c| c.to_string()),
        _ => None,
    };
    let (code, detail) = match code.as_deref() {
        Some("KQ001") => ("QUEUE.TENANT_MISMATCH", "Giao dịch tenant xếp việc cho pháp nhân khác."),
        Some("KQ002") => ("QUEUE.KIND_NOT_ALLOWED", "Giao dịch tenant xếp việc của nền tảng."),
        Some("22023") => ("QUEUE.INVALID_JOB", "Việc không hợp lệ."),
        _ => return map_error(e),
    };
    Problem::new(ErrorClass::Internal, code, detail).with_source(e)
}

/// Xếp một việc trong giao dịch của người gọi. Giao dịch tenant chỉ xếp được
/// việc của pháp nhân đang làm việc (`QUEUE.TENANT_MISMATCH`) và không xếp được
/// việc `platform.*` (`QUEUE.KIND_NOT_ALLOWED`). `tenant_id` của việc phải đúng
/// dạng của `app.enterprise_id` (UUID có gạch, chữ thường). Trả mã việc (mã việc
/// đang sống nếu trùng khoá chống trùng).
pub async fn enqueue_in(conn: &mut PgConnection, job: NewJob, max_attempts: u32) -> Result<String, Problem> {
    job.check()?;
    let id: Uuid = sqlx::query_scalar("SELECT kaori_enqueue($1, $2, $3, $4, $5, $6, $7)")
        .bind(Uuid::now_v7())
        .bind(&job.tenant_id)
        .bind(&job.kind)
        .bind(&job.payload)
        .bind(job.dedupe_key.as_deref())
        .bind(job.delay.as_secs_f64())
        .bind(i32::try_from(max_attempts.clamp(1, MAX_ATTEMPTS_CAP)).unwrap_or(1))
        .fetch_one(conn)
        .await
        .map_err(enqueue_error)?;
    Ok(id.simple().to_string())
}

/// Phát một sự kiện trong giao dịch của người gọi: một việc cho mỗi người nhận
/// (`Subscriptions`), khoá chống trùng là `event_id`. `event_id` phải ổn định
/// qua các lần thử lại của người gọi (ví dụ `silver:<mã lần chạy>`).
pub async fn publish_in<E: Event>(
    conn: &mut PgConnection,
    subs: &Subscriptions,
    tenant_id: &str,
    event_id: &str,
    data: &E,
) -> Result<(), Problem> {
    for job in subs.jobs_for(tenant_id, event_id, data)? {
        enqueue_in(&mut *conn, job, DEFAULT_MAX_ATTEMPTS).await?;
    }
    Ok(())
}

/// Số liệu hàng đợi. Việc đang chạy đã hết hạn giữ được tính như việc chờ
/// (hoặc việc lỗi nếu đó là lần cuối), giống `MemoryQueue`.
pub async fn stats_in(conn: &mut PgConnection) -> Result<QueueStats, Problem> {
    let row = sqlx::query(
        "SELECT \
             count(*) FILTER (WHERE visible_at <= now() AND (status = 'ready' \
                 OR (status = 'running' AND attempt < max_attempts))) AS ready, \
             count(*) FILTER (WHERE status = 'ready' AND visible_at > now()) AS delayed, \
             count(*) FILTER (WHERE status = 'running' AND visible_at > now()) AS running, \
             count(*) FILTER (WHERE status = 'dead' \
                 OR (status = 'running' AND visible_at <= now() AND attempt >= max_attempts)) AS dead, \
             extract(epoch FROM now() - min(enqueued_at) FILTER (WHERE status = 'ready' AND visible_at <= now()))::float8 AS oldest \
         FROM job_queue",
    )
    .fetch_one(conn)
    .await
    .map_err(map_error)?;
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

/// Việc lỗi, cũ nhất trước, tối đa `limit`. Không đọc nội dung việc.
pub async fn dead_letters_in(conn: &mut PgConnection, limit: usize) -> Result<Vec<DeadJob>, Problem> {
    let rows = sqlx::query(
        "SELECT id, tenant_id, kind, attempt, last_error FROM job_queue \
         WHERE status = 'dead' ORDER BY seq LIMIT $1",
    )
    .bind(i64::try_from(limit).unwrap_or(i64::MAX))
    .fetch_all(conn)
    .await
    .map_err(map_error)?;
    rows.iter().map(dead_from_row).collect()
}

/// Đưa một việc lỗi về hàng đợi với số lần thử mới; tuổi tính lại từ lúc này.
pub async fn requeue_dead_in(conn: &mut PgConnection, job_id: &str) -> Result<Option<DeadJob>, Problem> {
    let Ok(id) = Uuid::parse_str(job_id) else {
        return Ok(None);
    };
    // RETURNING đọc giá trị SAU khi cập nhật; lấy số lần và lý do cũ qua CTE.
    let row = sqlx::query(
        "WITH old AS (SELECT id, attempt, last_error FROM job_queue WHERE id = $1 AND status = 'dead' FOR UPDATE) \
         UPDATE job_queue j SET status = 'ready', attempt = 0, visible_at = now(), enqueued_at = now(), \
                lease_id = NULL, updated_at = now() \
         FROM old WHERE j.id = old.id \
         RETURNING j.id, j.tenant_id, j.kind, old.attempt, old.last_error",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(map_error)?;
    row.as_ref().map(dead_from_row).transpose()
}

/// Bỏ hẳn một việc lỗi.
pub async fn discard_dead_in(conn: &mut PgConnection, job_id: &str) -> Result<Option<DeadJob>, Problem> {
    let Ok(id) = Uuid::parse_str(job_id) else {
        return Ok(None);
    };
    let row = sqlx::query(
        "DELETE FROM job_queue WHERE id = $1 AND status = 'dead' \
         RETURNING id, tenant_id, kind, attempt, last_error",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(map_error)?;
    row.as_ref().map(dead_from_row).transpose()
}

#[async_trait]
impl JobQueue for PgQueue {
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem> {
        job.check()?;
        let mut tx = self.db.admin_tx("queue.enqueue", false).await?;
        let id = enqueue_in(tx.conn(), job, self.max_attempts).await?;
        tx.commit().await?;
        Ok(id)
    }

    async fn receive_matching(&self, visibility: Duration, kinds: Option<&[String]>) -> Result<Option<Job>, Problem> {
        let visibility = visibility.min(MAX_VISIBILITY);
        let mut tx = self.db.admin_tx("queue.receive", false).await?;
        // Việc đang chạy đã hết hạn ẩn ở lần thử cuối: worker của nó đã chết,
        // chuyển sang hàng đợi lỗi thay vì giao thêm lần nữa.
        let expired = sqlx::query(
            "UPDATE job_queue SET status = 'dead', last_error = $1, lease_id = NULL, updated_at = now() \
             WHERE status = 'running' AND visible_at <= now() AND attempt >= max_attempts \
             RETURNING id, tenant_id, kind",
        )
        .bind(EXPIRED_REASON)
        .fetch_all(tx.conn())
        .await
        .map_err(map_error)?;
        let row = sqlx::query(
            "UPDATE job_queue SET status = 'running', attempt = attempt + 1, lease_id = $2, \
                    visible_at = now() + make_interval(secs => $1), updated_at = now() \
             WHERE id = ( \
                 SELECT id FROM job_queue \
                 WHERE status <> 'dead' AND visible_at <= now() \
                   AND (status = 'ready' OR attempt < max_attempts) \
                   AND ($3::text[] IS NULL OR kind = ANY($3)) \
                 ORDER BY seq \
                 FOR UPDATE SKIP LOCKED \
                 LIMIT 1) \
             RETURNING id, tenant_id, kind, payload, attempt, max_attempts, lease_id",
        )
        .bind(visibility.as_secs_f64())
        .bind(Uuid::now_v7())
        .bind(kinds)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
        let job = row.as_ref().map(job_from_row).transpose()?;
        tx.commit().await?;
        for r in &expired {
            let id: Uuid = r.try_get("id").map_err(map_error)?;
            let tenant: String = r.try_get("tenant_id").map_err(map_error)?;
            let kind: String = r.try_get("kind").map_err(map_error)?;
            tracing::error!(job_id = %id.simple(), tenant_id = %tenant, job_kind = %kind, reason = EXPIRED_REASON, "job.dead");
        }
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
        // Số mũ chặn ở 16 như `kaori_infra::retry_delay`.
        sqlx::query(
            "UPDATE job_queue SET \
                 status = CASE WHEN attempt >= max_attempts THEN 'dead' ELSE 'ready' END, \
                 visible_at = now() + make_interval(secs => least($4 * power(2, least(greatest(attempt - 1, 0), 16)), 300)), \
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
        let mut tx = self.db.admin_tx("queue.dead_letters", false).await?;
        let dead = dead_letters_in(tx.conn(), limit).await?;
        tx.commit().await?;
        Ok(dead)
    }

    async fn requeue_dead(&self, job_id: &str) -> Result<Option<DeadJob>, Problem> {
        let mut tx = self.db.admin_tx("queue.requeue_dead", true).await?;
        let got = requeue_dead_in(tx.conn(), job_id).await?;
        tx.commit().await?;
        Ok(got)
    }

    async fn discard_dead(&self, job_id: &str) -> Result<Option<DeadJob>, Problem> {
        let mut tx = self.db.admin_tx("queue.discard_dead", true).await?;
        let got = discard_dead_in(tx.conn(), job_id).await?;
        tx.commit().await?;
        Ok(got)
    }

    async fn stats(&self) -> Result<QueueStats, Problem> {
        let mut tx = self.db.admin_tx("queue.stats", false).await?;
        let stats = stats_in(tx.conn()).await?;
        tx.commit().await?;
        Ok(stats)
    }
}
