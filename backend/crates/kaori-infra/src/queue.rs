//! Cổng `JobQueue`: hàng đợi việc nối vai `api` (xếp việc) với vai `worker` (làm việc).
//!
//! Hợp đồng, bộ nối nào cũng phải giữ:
//!
//! - **Giao ít nhất một lần.** Việc đã nhận mà không được báo xong trong thời
//!   gian ẩn thì được giao lại. Vì vậy mọi việc phải idempotent (K-13).
//! - **Thử lại có giới hạn.** Quá số lần thử, việc vào hàng đợi lỗi (DLQ) kèm
//!   lý do, không biến mất và không kẹt mãi ở "đang chạy".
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
use serde_json::Value;
use tokio::time::Instant;

/// Việc cần xếp vào hàng đợi.
#[derive(Debug, Clone)]
pub struct NewJob {
    pub tenant_id: String,
    /// Loại việc, dạng `miền.hành_động`, ví dụ `pipeline.clean`.
    pub kind: String,
    pub payload: Value,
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
}

/// Việc đã hết số lần thử.
#[derive(Debug, Clone)]
pub struct DeadJob {
    pub job: Job,
    pub reason: String,
}

#[async_trait]
pub trait JobQueue: Send + Sync {
    /// Xếp một việc. Trả mã của việc.
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem>;
    /// Nhận tối đa một việc. Việc bị ẩn với worker khác trong `visibility`.
    async fn receive(&self, visibility: Duration) -> Result<Option<Job>, Problem>;
    /// Báo xong: việc rời hàng đợi.
    async fn ack(&self, job_id: &str) -> Result<(), Problem>;
    /// Báo thất bại: việc quay lại hàng đợi, hoặc vào hàng đợi lỗi khi đã hết số lần thử.
    async fn nack(&self, job_id: &str, reason: &str) -> Result<(), Problem>;
    /// Các việc trong hàng đợi lỗi.
    async fn dead_letters(&self) -> Result<Vec<DeadJob>, Problem>;
}

struct InFlight {
    job: Job,
    visible_again_at: Instant,
}

#[derive(Default)]
struct State {
    ready: VecDeque<Job>,
    in_flight: Vec<InFlight>,
    dead: Vec<DeadJob>,
}

/// Hàng đợi trong bộ nhớ: cho kiểm thử và cho tiến trình chạy cả hai vai.
/// Không sống qua lần khởi động lại; production dùng bộ nối bền vững.
pub struct MemoryQueue {
    max_attempts: u32,
    state: Mutex<State>,
}

impl MemoryQueue {
    pub fn new(max_attempts: u32) -> Self {
        MemoryQueue {
            max_attempts: max_attempts.max(1),
            state: Mutex::new(State::default()),
        }
    }

    fn with<T>(&self, f: impl FnOnce(&mut State) -> T) -> Result<T, Problem> {
        match self.state.lock() {
            Ok(mut s) => Ok(f(&mut s)),
            Err(_) => Err(Problem::internal_msg("hàng đợi trong bộ nhớ bị hỏng khoá")),
        }
    }

    /// Đưa việc trở lại hàng đợi, hoặc sang hàng đợi lỗi khi đã hết số lần thử.
    fn requeue(&self, s: &mut State, job: Job, reason: &str) {
        if job.attempt >= self.max_attempts {
            s.dead.push(DeadJob {
                job,
                reason: reason.to_string(),
            });
        } else {
            s.ready.push_back(job);
        }
    }
}

#[async_trait]
impl JobQueue for MemoryQueue {
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem> {
        if job.tenant_id.trim().is_empty() || job.kind.trim().is_empty() {
            return Err(Problem::validation(
                "QUEUE.INVALID_JOB",
                "Việc phải có tenant và loại việc.",
            ));
        }
        let id = new_id();
        let queued = Job {
            id: id.clone(),
            tenant_id: job.tenant_id,
            kind: job.kind,
            payload: job.payload,
            attempt: 0,
        };
        self.with(|s| s.ready.push_back(queued))?;
        Ok(id)
    }

    async fn receive(&self, visibility: Duration) -> Result<Option<Job>, Problem> {
        let now = Instant::now();
        self.with(|s| {
            // Việc đã nhận mà quá hạn ẩn: coi như worker đã chết, giao lại.
            let (expired, alive): (Vec<InFlight>, Vec<InFlight>) = std::mem::take(&mut s.in_flight)
                .into_iter()
                .partition(|f| f.visible_again_at <= now);
            s.in_flight = alive;
            for f in expired {
                self.requeue(s, f.job, "quá thời gian ẩn mà không được báo xong");
            }
            let mut job = s.ready.pop_front()?;
            job.attempt += 1;
            s.in_flight.push(InFlight {
                job: job.clone(),
                visible_again_at: now + visibility,
            });
            Some(job)
        })
    }

    async fn ack(&self, job_id: &str) -> Result<(), Problem> {
        self.with(|s| s.in_flight.retain(|f| f.job.id != job_id))
    }

    async fn nack(&self, job_id: &str, reason: &str) -> Result<(), Problem> {
        self.with(|s| {
            if let Some(pos) = s.in_flight.iter().position(|f| f.job.id == job_id) {
                let f = s.in_flight.remove(pos);
                self.requeue(s, f.job, reason);
            }
        })
    }

    async fn dead_letters(&self) -> Result<Vec<DeadJob>, Problem> {
        self.with(|s| s.dead.clone())
    }
}
