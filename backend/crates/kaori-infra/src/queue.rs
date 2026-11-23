//! Cổng `JobQueue`: hàng đợi việc nối vai `api` (xếp việc) với vai `worker` (làm việc).
//!
//! Hợp đồng, bộ nối nào cũng phải giữ:
//!
//! - **Giao ít nhất một lần.** Việc đã nhận mà không được báo xong trong thời
//!   gian ẩn thì được giao lại. Vì vậy mọi việc phải idempotent (K-13).
//! - **Mã thuê.** Mỗi lần giao có một mã thuê ([`Job::lease`]). Báo xong hay báo
//!   lỗi phải đúng mã của lần giao hiện tại: worker đã hết hạn giữ việc không
//!   xoá được việc vừa giao lại cho worker khác.
//! - **Thử lại có giới hạn, có giãn cách.** Báo lỗi thì việc chờ [`retry_delay`]
//!   rồi mới được giao lại; quá số lần thử thì vào hàng đợi lỗi (DLQ) kèm lý
//!   do, không biến mất và không kẹt mãi ở "đang chạy". Việc lỗi giao lại hay
//!   bỏ được bằng tay.
//! - **Chống trùng.** Cùng `(tenant, kind, dedupe_key)` thì không xếp thêm; trả
//!   mã của việc đã có. Sự kiện phát lại không sinh việc trùng.
//! - **Việc mang tenant.** Người xử lý dựng ngữ cảnh tenant từ chính việc đó.
//!
//! Chữ ký của cổng không có khái niệm nào của một nhà cung cấp: bảng hàng đợi
//! trong Postgres và SQS đều cài được.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use kaori_core::ids::new_id;
use kaori_core::Problem;
use serde::Serialize;
use serde_json::Value;
use tokio::time::Instant;

/// Việc cần xếp vào hàng đợi. Dựng bằng [`NewJob::new`].
#[derive(Debug, Clone)]
pub struct NewJob {
    pub tenant_id: String,
    /// Loại việc, dạng `miền.hành_động`, ví dụ `pipeline.clean`.
    pub kind: String,
    pub payload: Value,
    /// Khoá chống trùng trong một tenant và một loại việc.
    pub dedupe_key: Option<String>,
    /// Chưa giao trước khi hết khoảng này.
    pub delay: Duration,
}

impl NewJob {
    pub fn new(tenant_id: impl Into<String>, kind: impl Into<String>, payload: Value) -> Self {
        NewJob {
            tenant_id: tenant_id.into(),
            kind: kind.into(),
            payload,
            dedupe_key: None,
            delay: Duration::ZERO,
        }
    }

    /// Không xếp thêm nếu đã có việc cùng tenant, cùng loại, cùng khoá.
    pub fn dedupe(mut self, key: impl Into<String>) -> Self {
        self.dedupe_key = Some(key.into());
        self
    }

    /// Chỉ giao sau `delay`.
    pub fn after(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    fn check(&self) -> Result<(), Problem> {
        let bad_key = self
            .dedupe_key
            .as_deref()
            .is_some_and(|k| k.trim().is_empty() || k.len() > 300);
        if self.tenant_id.trim().is_empty() || self.kind.trim().is_empty() || bad_key {
            return Err(Problem::validation(
                "QUEUE.INVALID_JOB",
                "Việc phải có tenant và loại việc; khoá chống trùng (nếu có) dài 1–300 ký tự.",
            ));
        }
        Ok(())
    }
}

/// Việc đã được giao cho một worker.
#[derive(Debug, Clone)]
pub struct Job {
    pub id: String,
    pub tenant_id: String,
    pub kind: String,
    pub payload: Value,
    /// Lần giao thứ mấy, bắt đầu từ 1.
    pub attempt: u32,
    /// Mã thuê của lần giao này; `ack`/`nack` phải mang đúng mã.
    pub lease: String,
}

/// Việc đã hết số lần thử.
#[derive(Debug, Clone)]
pub struct DeadJob {
    pub job: Job,
    pub reason: String,
}

/// Số liệu của hàng đợi; thay cho độ trễ consumer (lag) của Kafka.
#[derive(Debug, Clone, Default, PartialEq, Serialize, utoipa::ToSchema)]
pub struct QueueStats {
    /// Việc chờ giao, đã tới giờ.
    pub ready: u64,
    /// Việc hẹn giờ hoặc đang chờ giãn cách trước lần thử lại.
    pub delayed: u64,
    /// Việc đang có worker giữ.
    pub running: u64,
    /// Việc trong hàng đợi lỗi.
    pub dead: u64,
    /// Tuổi (giây) của việc chờ lâu nhất; null khi không có việc chờ.
    pub oldest_ready_s: Option<f64>,
}

/// Thời gian chờ trước lần thử lại thứ `attempt + 1`: `base`, `2·base`,
/// `4·base`… tối đa 5 phút.
pub fn retry_delay(base: Duration, attempt: u32) -> Duration {
    let factor = 2u32.saturating_pow(attempt.saturating_sub(1).min(16));
    base.saturating_mul(factor).min(Duration::from_secs(300))
}

#[async_trait]
pub trait JobQueue: Send + Sync {
    /// Xếp một việc. Trả mã của việc (mã việc đã có nếu trùng khoá chống trùng).
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem>;
    /// Nhận tối đa một việc. Việc bị ẩn với worker khác trong `visibility`.
    async fn receive(&self, visibility: Duration) -> Result<Option<Job>, Problem>;
    /// Báo xong: việc rời hàng đợi. Mã thuê không còn đúng thì không làm gì.
    async fn ack(&self, job: &Job) -> Result<(), Problem>;
    /// Báo thất bại: việc chờ giãn cách rồi quay lại hàng đợi, hoặc vào hàng đợi
    /// lỗi khi đã hết số lần thử. Mã thuê không còn đúng thì không làm gì.
    async fn nack(&self, job: &Job, reason: &str) -> Result<(), Problem>;
    /// Các việc trong hàng đợi lỗi, cũ nhất trước, tối đa `limit`.
    async fn dead_letters(&self, limit: usize) -> Result<Vec<DeadJob>, Problem>;
    /// Đưa một việc lỗi về hàng đợi với số lần thử mới. `false` nếu không có việc lỗi đó.
    async fn requeue_dead(&self, job_id: &str) -> Result<bool, Problem>;
    /// Bỏ hẳn một việc lỗi. `false` nếu không có việc lỗi đó.
    async fn discard_dead(&self, job_id: &str) -> Result<bool, Problem>;
    /// Số liệu hiện tại.
    async fn stats(&self) -> Result<QueueStats, Problem>;
}

struct Queued {
    job: Job,
    visible_at: Instant,
    enqueued_at: Instant,
    dedupe_key: Option<String>,
}

#[derive(Default)]
struct State {
    waiting: VecDeque<Queued>,
    in_flight: Vec<Queued>,
    dead: Vec<(Queued, String)>,
}

impl State {
    fn find_dedupe(&self, tenant: &str, kind: &str, key: &str) -> Option<String> {
        let same = |q: &Queued| q.job.tenant_id == tenant && q.job.kind == kind && q.dedupe_key.as_deref() == Some(key);
        self.waiting
            .iter()
            .chain(self.in_flight.iter())
            .chain(self.dead.iter().map(|(q, _)| q))
            .find(|q| same(q))
            .map(|q| q.job.id.clone())
    }
}

/// Hàng đợi trong bộ nhớ: cho kiểm thử và cho tiến trình chạy cả hai vai.
/// Không sống qua lần khởi động lại; production dùng bộ nối bền vững.
pub struct MemoryQueue {
    max_attempts: u32,
    backoff: Duration,
    state: Mutex<State>,
}

impl MemoryQueue {
    /// Giãn cách thử lại mặc định 1 giây ([`retry_delay`]).
    pub fn new(max_attempts: u32) -> Self {
        MemoryQueue {
            max_attempts: max_attempts.max(1),
            backoff: Duration::from_secs(1),
            state: Mutex::new(State::default()),
        }
    }

    /// Đổi khoảng giãn cách gốc (kiểm thử dùng `Duration::ZERO`).
    pub fn with_backoff(mut self, base: Duration) -> Self {
        self.backoff = base;
        self
    }

    fn with<T>(&self, f: impl FnOnce(&mut State) -> T) -> Result<T, Problem> {
        match self.state.lock() {
            Ok(mut s) => Ok(f(&mut s)),
            Err(_) => Err(Problem::internal_msg("hàng đợi trong bộ nhớ bị hỏng khoá")),
        }
    }

    /// Đưa việc trở lại hàng đợi sau giãn cách, hoặc sang hàng đợi lỗi khi đã hết số lần thử.
    fn requeue(&self, s: &mut State, mut q: Queued, reason: &str, now: Instant) {
        if q.job.attempt >= self.max_attempts {
            s.dead.push((q, reason.to_string()));
        } else {
            q.visible_at = now + retry_delay(self.backoff, q.job.attempt);
            s.waiting.push_back(q);
        }
    }

    /// Việc đang giữ đã quá hạn ẩn: coi như worker đã chết.
    fn expire(&self, s: &mut State, now: Instant) {
        let (expired, alive): (Vec<Queued>, Vec<Queued>) = std::mem::take(&mut s.in_flight)
            .into_iter()
            .partition(|q| q.visible_at <= now);
        s.in_flight = alive;
        for q in expired {
            self.requeue(s, q, "quá thời gian ẩn mà không được báo xong", now);
        }
    }
}

#[async_trait]
impl JobQueue for MemoryQueue {
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem> {
        job.check()?;
        let now = Instant::now();
        self.with(|s| {
            if let Some(key) = job.dedupe_key.as_deref() {
                if let Some(id) = s.find_dedupe(&job.tenant_id, &job.kind, key) {
                    return id;
                }
            }
            let id = new_id();
            s.waiting.push_back(Queued {
                job: Job {
                    id: id.clone(),
                    tenant_id: job.tenant_id,
                    kind: job.kind,
                    payload: job.payload,
                    attempt: 0,
                    lease: String::new(),
                },
                visible_at: now + job.delay,
                enqueued_at: now,
                dedupe_key: job.dedupe_key,
            });
            id
        })
    }

    async fn receive(&self, visibility: Duration) -> Result<Option<Job>, Problem> {
        let now = Instant::now();
        self.with(|s| {
            self.expire(s, now);
            let pos = s.waiting.iter().position(|q| q.visible_at <= now)?;
            let mut q = s.waiting.remove(pos)?;
            q.job.attempt += 1;
            q.job.lease = new_id();
            q.visible_at = now + visibility;
            let job = q.job.clone();
            s.in_flight.push(q);
            Some(job)
        })
    }

    async fn ack(&self, job: &Job) -> Result<(), Problem> {
        self.with(|s| {
            s.in_flight
                .retain(|q| !(q.job.id == job.id && q.job.lease == job.lease))
        })
    }

    async fn nack(&self, job: &Job, reason: &str) -> Result<(), Problem> {
        let now = Instant::now();
        self.with(|s| {
            if let Some(pos) = s
                .in_flight
                .iter()
                .position(|q| q.job.id == job.id && q.job.lease == job.lease)
            {
                let q = s.in_flight.remove(pos);
                self.requeue(s, q, reason, now);
            }
        })
    }

    async fn dead_letters(&self, limit: usize) -> Result<Vec<DeadJob>, Problem> {
        self.with(|s| {
            s.dead
                .iter()
                .take(limit)
                .map(|(q, reason)| DeadJob {
                    job: q.job.clone(),
                    reason: reason.clone(),
                })
                .collect()
        })
    }

    async fn requeue_dead(&self, job_id: &str) -> Result<bool, Problem> {
        let now = Instant::now();
        self.with(|s| {
            let Some(pos) = s.dead.iter().position(|(q, _)| q.job.id == job_id) else {
                return false;
            };
            let (mut q, _) = s.dead.remove(pos);
            q.job.attempt = 0;
            q.visible_at = now;
            s.waiting.push_back(q);
            true
        })
    }

    async fn discard_dead(&self, job_id: &str) -> Result<bool, Problem> {
        self.with(|s| {
            let before = s.dead.len();
            s.dead.retain(|(q, _)| q.job.id != job_id);
            s.dead.len() != before
        })
    }

    async fn stats(&self) -> Result<QueueStats, Problem> {
        let now = Instant::now();
        self.with(|s| {
            self.expire(s, now);
            let ready: Vec<&Queued> = s.waiting.iter().filter(|q| q.visible_at <= now).collect();
            let oldest = ready.iter().map(|q| now.duration_since(q.enqueued_at)).max();
            QueueStats {
                ready: ready.len() as u64,
                delayed: (s.waiting.len() - ready.len()) as u64,
                running: s.in_flight.len() as u64,
                dead: s.dead.len() as u64,
                oldest_ready_s: oldest.map(|d| d.as_secs_f64()),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_delay_doubles_and_is_capped() {
        let b = Duration::from_secs(1);
        assert_eq!(retry_delay(b, 1), Duration::from_secs(1));
        assert_eq!(retry_delay(b, 2), Duration::from_secs(2));
        assert_eq!(retry_delay(b, 4), Duration::from_secs(8));
        assert_eq!(retry_delay(b, 30), Duration::from_secs(300));
        assert_eq!(retry_delay(Duration::ZERO, 5), Duration::ZERO);
    }
}
