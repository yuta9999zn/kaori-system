//! Cổng `JobQueue`: hàng đợi việc nối vai `api` (xếp việc) với vai `worker` (làm việc).
//!
//! Hợp đồng, bộ nối nào cũng phải giữ:
//!
//! - **Giao ít nhất một lần.** Việc đã nhận mà không được báo xong trong thời
//!   gian ẩn thì được giao lại ngay, theo thứ tự xếp ban đầu. Vì vậy mọi việc
//!   phải idempotent (K-13).
//! - **Mã thuê.** Mỗi lần giao có một mã thuê ([`Job::lease`]). Báo xong hay báo
//!   lỗi phải đúng mã của lần giao hiện tại: worker đã hết hạn giữ việc không
//!   xoá được việc vừa giao lại cho worker khác.
//! - **Thử lại có giới hạn, có giãn cách.** Báo lỗi thì việc chờ [`retry_delay`]
//!   rồi mới được giao lại; quá số lần thử thì vào hàng đợi lỗi (DLQ) kèm lý
//!   do, không biến mất và không kẹt mãi ở "đang chạy". Việc lỗi giao lại hay
//!   bỏ được bằng tay.
//! - **Chống trùng khi việc còn sống.** Cùng `(tenant, kind, dedupe_key)` với
//!   một việc đang chờ hoặc đang chạy thì không xếp thêm; trả mã của việc đó.
//!   Trùng với việc đã vào hàng đợi lỗi thì việc mới THAY việc lỗi (xếp lại là
//!   ý muốn chạy lại). Việc đã xong rời hàng đợi, nên phát lại sau đó sinh việc
//!   mới: người xử lý phải idempotent, không dựa vào chống trùng.
//! - **Có giới hạn.** Nội dung tối đa [`MAX_PAYLOAD_BYTES`], hẹn giờ tối đa
//!   [`MAX_DELAY`], số lần thử tối đa [`MAX_ATTEMPTS_CAP`]. Việc sai là lỗi của
//!   mã Kaori (module dựng việc), nên lớp lỗi là `internal`.
//! - **Việc mang tenant.** Người xử lý dựng ngữ cảnh tenant từ [`Job::tenant_id`],
//!   không tin `tenant_id` hay bất kỳ trường nào trong `payload`.
//! - **Hàng đợi lỗi không trả nội dung việc** ([`DeadJob`]): nội dung có thể mang
//!   dữ liệu khách.
//!
//! Chữ ký của cổng không có khái niệm nào của một nhà cung cấp: bảng hàng đợi
//! trong Postgres và SQS đều cài được.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use kaori_core::ids::new_id;
use kaori_core::{ErrorClass, Problem};
use serde_json::Value;
use tokio::time::Instant;

/// Nội dung việc tối đa (JSON đã tuần tự hoá).
pub const MAX_PAYLOAD_BYTES: usize = 256 * 1024;
/// Hẹn giờ tối đa.
pub const MAX_DELAY: Duration = Duration::from_secs(7 * 24 * 3600);
/// Số lần thử tối đa của một việc; giá trị lớn hơn bị hạ về mức này.
pub const MAX_ATTEMPTS_CAP: u32 = 20;
/// Thời gian ẩn tối đa của một lần giao; giá trị lớn hơn bị hạ về mức này.
pub const MAX_VISIBILITY: Duration = Duration::from_secs(24 * 3600);
/// Lý do ghi cho việc hết hạn giữ ở lần thử cuối; mọi bộ nối dùng cùng chuỗi.
pub const EXPIRED_REASON: &str = "JOB.LEASE_EXPIRED: quá thời gian ẩn mà không được báo xong";

/// Việc cần xếp vào hàng đợi. Dựng bằng [`NewJob::new`].
#[derive(Debug, Clone)]
pub struct NewJob {
    pub tenant_id: String,
    /// Loại việc, dạng `miền.hành_động`, ví dụ `pipeline.clean`. Tiền tố
    /// `platform.` dành cho việc của nền tảng: giao dịch tenant không xếp được.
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

    /// Không xếp thêm nếu đang có việc sống cùng tenant, cùng loại, cùng khoá.
    pub fn dedupe(mut self, key: impl Into<String>) -> Self {
        self.dedupe_key = Some(key.into());
        self
    }

    /// Chỉ giao sau `delay` (tối đa [`MAX_DELAY`]).
    pub fn after(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Kiểm việc trước khi xếp; mọi bộ nối gọi hàm này. Lỗi lớp `internal`
    /// `QUEUE.INVALID_JOB`: việc do mã Kaori dựng, không do người dùng gửi.
    pub fn check(&self) -> Result<(), Problem> {
        let blank = |s: &str| s.trim().is_empty();
        let bad_key = self
            .dedupe_key
            .as_deref()
            .is_some_and(|k| blank(k) || k.chars().count() > 300);
        let too_big = serde_json::to_vec(&self.payload).map_or(true, |b| b.len() > MAX_PAYLOAD_BYTES);
        let why = if blank(&self.tenant_id) || blank(&self.kind) || self.kind.chars().count() > 100 {
            "việc phải có tenant và loại việc (tối đa 100 ký tự)"
        } else if bad_key {
            "khoá chống trùng phải dài 1–300 ký tự"
        } else if self.delay > MAX_DELAY {
            "hẹn giờ tối đa 7 ngày"
        } else if too_big {
            "nội dung việc tối đa 256 KiB"
        } else {
            return Ok(());
        };
        Err(Problem::new(
            ErrorClass::Internal,
            "QUEUE.INVALID_JOB",
            format!("Việc không hợp lệ: {why}."),
        ))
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
    /// Số lần thử tối đa; `attempt == max_attempts` là lần cuối.
    pub max_attempts: u32,
    /// Mã thuê của lần giao này; `ack`/`nack` phải mang đúng mã.
    pub lease: String,
}

impl Job {
    /// Lần giao cuối: thất bại lần này thì việc vào hàng đợi lỗi.
    pub fn is_last_attempt(&self) -> bool {
        self.attempt >= self.max_attempts
    }
}

/// Một việc trong hàng đợi lỗi. Không mang nội dung việc.
#[derive(Debug, Clone, PartialEq)]
pub struct DeadJob {
    pub id: String,
    pub tenant_id: String,
    pub kind: String,
    pub attempt: u32,
    /// Lý do của lần thất bại cuối: mã lỗi và `error_id`, không có nguyên nhân gốc.
    pub reason: String,
}

/// Số liệu của hàng đợi; thay cho độ trễ consumer (lag) của Kafka.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueStats {
    /// Việc chờ giao, đã tới giờ (gồm việc có worker đã hết hạn giữ).
    pub ready: u64,
    /// Việc hẹn giờ hoặc đang chờ giãn cách trước lần thử lại.
    pub delayed: u64,
    /// Việc đang có worker giữ, còn hạn.
    pub running: u64,
    /// Việc trong hàng đợi lỗi.
    pub dead: u64,
    /// Tuổi (giây) của việc chờ lâu nhất, tính từ lúc xếp hoặc giao lại bằng tay;
    /// null khi không có việc chờ.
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
    /// Xếp một việc. Trả mã của việc (mã việc đã có nếu trùng khoá chống trùng
    /// với một việc còn sống).
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem>;
    /// Nhận tối đa một việc thuộc `kinds` (`None`: mọi loại), việc xếp trước
    /// giao trước. Việc bị ẩn với worker khác trong `visibility` (tối đa
    /// [`MAX_VISIBILITY`]).
    async fn receive_matching(&self, visibility: Duration, kinds: Option<&[String]>) -> Result<Option<Job>, Problem>;
    /// Nhận tối đa một việc, mọi loại.
    async fn receive(&self, visibility: Duration) -> Result<Option<Job>, Problem> {
        self.receive_matching(visibility, None).await
    }
    /// Nhận tối đa một việc thuộc các loại worker này có người xử lý. Worker
    /// không lấy việc nó không làm được (triển khai cuốn chiếu: bản cũ không
    /// đốt lượt thử của việc mà chỉ bản mới biết làm).
    async fn receive_for(&self, visibility: Duration, kinds: &[String]) -> Result<Option<Job>, Problem> {
        if kinds.is_empty() {
            return Ok(None);
        }
        self.receive_matching(visibility, Some(kinds)).await
    }
    /// Báo xong: việc rời hàng đợi. Mã thuê không còn đúng thì không làm gì.
    async fn ack(&self, job: &Job) -> Result<(), Problem>;
    /// Báo thất bại: việc chờ giãn cách rồi quay lại hàng đợi, hoặc vào hàng đợi
    /// lỗi khi đã hết số lần thử. Mã thuê không còn đúng thì không làm gì.
    async fn nack(&self, job: &Job, reason: &str) -> Result<(), Problem>;
    /// Các việc trong hàng đợi lỗi, cũ nhất trước, tối đa `limit`.
    async fn dead_letters(&self, limit: usize) -> Result<Vec<DeadJob>, Problem>;
    /// Đưa một việc lỗi về hàng đợi với số lần thử mới. `None` nếu không có việc lỗi đó.
    async fn requeue_dead(&self, job_id: &str) -> Result<Option<DeadJob>, Problem>;
    /// Bỏ hẳn một việc lỗi. `None` nếu không có việc lỗi đó.
    async fn discard_dead(&self, job_id: &str) -> Result<Option<DeadJob>, Problem>;
    /// Số liệu hiện tại.
    async fn stats(&self) -> Result<QueueStats, Problem>;
}

struct Queued {
    seq: u64,
    job: Job,
    visible_at: Instant,
    enqueued_at: Instant,
    dedupe_key: Option<String>,
}

impl Queued {
    fn dead(&self, reason: &str) -> DeadJob {
        DeadJob {
            id: self.job.id.clone(),
            tenant_id: self.job.tenant_id.clone(),
            kind: self.job.kind.clone(),
            attempt: self.job.attempt,
            reason: reason.to_string(),
        }
    }

    fn same_key(&self, tenant: &str, kind: &str, key: &str) -> bool {
        self.job.tenant_id == tenant && self.job.kind == kind && self.dedupe_key.as_deref() == Some(key)
    }
}

#[derive(Default)]
struct State {
    next_seq: u64,
    waiting: VecDeque<Queued>,
    in_flight: Vec<Queued>,
    dead: Vec<(Queued, String)>,
}

/// Hàng đợi trong bộ nhớ: cho kiểm thử và cho tiến trình chạy cả hai vai.
/// Không sống qua lần khởi động lại; production dùng bộ nối bền vững.
pub struct MemoryQueue {
    max_attempts: u32,
    backoff: Duration,
    state: Mutex<State>,
}

impl MemoryQueue {
    /// Giãn cách thử lại mặc định 1 giây ([`retry_delay`]). `max_attempts` trong 1..=[`MAX_ATTEMPTS_CAP`].
    pub fn new(max_attempts: u32) -> Self {
        MemoryQueue {
            max_attempts: max_attempts.clamp(1, MAX_ATTEMPTS_CAP),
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

    /// Việc đang giữ đã quá hạn ẩn: coi như worker đã chết. Lần cuối thì vào
    /// hàng đợi lỗi; còn lượt thì giao lại ngay (giữ thứ tự xếp), như Postgres.
    fn expire(s: &mut State, now: Instant) {
        let (expired, alive): (Vec<Queued>, Vec<Queued>) = std::mem::take(&mut s.in_flight)
            .into_iter()
            .partition(|q| q.visible_at <= now);
        s.in_flight = alive;
        for mut q in expired {
            q.job.lease = String::new();
            if q.job.is_last_attempt() {
                tracing::error!(
                    job_id = %q.job.id,
                    tenant_id = %q.job.tenant_id,
                    job_kind = %q.job.kind,
                    reason = EXPIRED_REASON,
                    "job.dead"
                );
                s.dead.push((q, EXPIRED_REASON.to_string()));
            } else {
                q.visible_at = now;
                s.waiting.push_back(q);
            }
        }
    }
}

/// `now + d`, không bao giờ tràn (tràn thì panic khi đang giữ khoá, hàng đợi chết).
fn deadline(now: Instant, d: Duration) -> Instant {
    now.checked_add(d)
        .or_else(|| now.checked_add(MAX_VISIBILITY))
        .unwrap_or(now)
}

#[async_trait]
impl JobQueue for MemoryQueue {
    async fn enqueue(&self, job: NewJob) -> Result<String, Problem> {
        job.check()?;
        let now = Instant::now();
        let max_attempts = self.max_attempts;
        self.with(|s| {
            if let Some(key) = job.dedupe_key.as_deref() {
                let alive = s.waiting.iter().chain(s.in_flight.iter());
                if let Some(q) = alive.into_iter().find(|q| q.same_key(&job.tenant_id, &job.kind, key)) {
                    return q.job.id.clone();
                }
                // Việc lỗi cùng khoá: việc mới thay nó.
                s.dead.retain(|(q, _)| !q.same_key(&job.tenant_id, &job.kind, key));
            }
            let id = new_id();
            s.next_seq += 1;
            let seq = s.next_seq;
            s.waiting.push_back(Queued {
                seq,
                job: Job {
                    id: id.clone(),
                    tenant_id: job.tenant_id,
                    kind: job.kind,
                    payload: job.payload,
                    attempt: 0,
                    max_attempts,
                    lease: String::new(),
                },
                visible_at: deadline(now, job.delay),
                enqueued_at: now,
                dedupe_key: job.dedupe_key,
            });
            id
        })
    }

    async fn receive_matching(&self, visibility: Duration, kinds: Option<&[String]>) -> Result<Option<Job>, Problem> {
        let now = Instant::now();
        let visibility = visibility.min(MAX_VISIBILITY);
        self.with(|s| {
            Self::expire(s, now);
            let wanted = |q: &Queued| kinds.is_none_or(|k| k.contains(&q.job.kind));
            let pos = s
                .waiting
                .iter()
                .enumerate()
                .filter(|(_, q)| q.visible_at <= now && wanted(q))
                .min_by_key(|(_, q)| q.seq)
                .map(|(i, _)| i)?;
            let mut q = s.waiting.remove(pos)?;
            q.job.attempt += 1;
            q.job.lease = new_id();
            q.visible_at = deadline(now, visibility);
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
        let backoff = self.backoff;
        self.with(|s| {
            if let Some(pos) = s
                .in_flight
                .iter()
                .position(|q| q.job.id == job.id && q.job.lease == job.lease)
            {
                let mut q = s.in_flight.remove(pos);
                q.job.lease = String::new();
                if q.job.is_last_attempt() {
                    s.dead.push((q, reason.to_string()));
                } else {
                    q.visible_at = deadline(now, retry_delay(backoff, q.job.attempt));
                    s.waiting.push_back(q);
                }
            }
        })
    }

    async fn dead_letters(&self, limit: usize) -> Result<Vec<DeadJob>, Problem> {
        self.with(|s| {
            let mut dead: Vec<&(Queued, String)> = s.dead.iter().collect();
            dead.sort_by_key(|(q, _)| q.seq);
            dead.into_iter().take(limit).map(|(q, reason)| q.dead(reason)).collect()
        })
    }

    async fn requeue_dead(&self, job_id: &str) -> Result<Option<DeadJob>, Problem> {
        let now = Instant::now();
        self.with(|s| {
            let pos = s.dead.iter().position(|(q, _)| q.job.id == job_id)?;
            let (mut q, reason) = s.dead.remove(pos);
            let info = q.dead(&reason);
            q.job.attempt = 0;
            q.visible_at = now;
            q.enqueued_at = now;
            s.waiting.push_back(q);
            Some(info)
        })
    }

    async fn discard_dead(&self, job_id: &str) -> Result<Option<DeadJob>, Problem> {
        self.with(|s| {
            let pos = s.dead.iter().position(|(q, _)| q.job.id == job_id)?;
            let (q, reason) = s.dead.remove(pos);
            Some(q.dead(&reason))
        })
    }

    async fn stats(&self) -> Result<QueueStats, Problem> {
        let now = Instant::now();
        self.with(|s| {
            Self::expire(s, now);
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
