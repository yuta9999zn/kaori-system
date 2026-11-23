//! Vòng chạy của vai `worker`: lấy việc từ hàng đợi, giao cho người xử lý, báo kết quả.
//!
//! Ba điều vòng chạy bảo đảm, rút từ sự cố của hệ thống cũ:
//!
//! 1. **Không việc nào kẹt ở "đang chạy".** Người xử lý trả lỗi, panic hay
//!    quá hạn thì việc được báo thất bại và thử lại; hết số lần thì vào hàng
//!    đợi lỗi kèm lý do.
//! 2. **Có nhịp tim.** Vòng chạy ghi `worker.heartbeat` đều đặn kể cả khi không
//!    có việc. Báo động đặt trên sự VẮNG MẶT của nhịp tim, nên worker chết lặng
//!    lẽ cũng bị phát hiện.
//! 3. **Mỗi việc là một span** mang `job_id`, `tenant_id`, `job_kind`: mọi dòng
//!    log bên trong tự có ngữ cảnh (K-19).

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kaori_core::Problem;
use tokio::sync::watch;
use tracing::Instrument;

use crate::events::{Envelope, Event};
use crate::queue::{Job, JobQueue};

type HandlerFuture = Pin<Box<dyn Future<Output = Result<(), Problem>> + Send>>;
type Handler = Arc<dyn Fn(Job) -> HandlerFuture + Send + Sync>;

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// Thời gian chờ khi hàng đợi rỗng.
    pub idle_wait: Duration,
    /// Thời hạn xử lý một việc. Việc bị ẩn với worker khác lâu hơn hạn này một phần tư
    /// ([`lease_for`]), để hết hạn xử lý luôn tới trước hết hạn giữ việc.
    pub job_timeout: Duration,
    /// Khoảng cách giữa hai nhịp tim.
    pub heartbeat_every: Duration,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        WorkerConfig {
            idle_wait: Duration::from_secs(1),
            job_timeout: Duration::from_secs(300),
            heartbeat_every: Duration::from_secs(30),
        }
    }
}

/// Tập người xử lý, theo loại việc.
#[derive(Default, Clone)]
pub struct Handlers {
    by_kind: HashMap<String, Handler>,
}

impl Handlers {
    pub fn new() -> Self {
        Self::default()
    }

    /// Đăng ký người xử lý cho một loại việc (`miền.hành_động`).
    pub fn on<F, Fut>(mut self, kind: &str, f: F) -> Self
    where
        F: Fn(Job) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), Problem>> + Send + 'static,
    {
        // Đăng ký trùng là lỗi lắp ráp: giữ người xử lý đầu, ghi log lỗi thay vì ghi đè lặng lẽ.
        if self.by_kind.contains_key(kind) {
            tracing::error!(job_kind = kind, "worker.handler.duplicate");
            return self;
        }
        self.by_kind
            .insert(kind.to_string(), Arc::new(move |job| Box::pin(f(job))));
        self
    }

    /// Đăng ký người nhận sự kiện `E` cho loại việc `job_kind` (loại việc đã
    /// khai trong `Subscriptions::on::<E>(job_kind)`). Nội dung việc được đọc
    /// thành `Envelope<E>`; sai hình dạng thì việc thất bại với
    /// `EVENT.INVALID_PAYLOAD` và đi theo đường thử lại, rồi hàng đợi lỗi.
    pub fn on_event<E, F, Fut>(self, job_kind: &str, f: F) -> Self
    where
        E: Event,
        F: Fn(Envelope<E>, Job) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), Problem>> + Send + 'static,
    {
        let f = Arc::new(f);
        self.on(job_kind, move |job: Job| {
            let f = f.clone();
            async move {
                let env = crate::events::decode::<E>(&job.payload)?;
                f(env, job).await
            }
        })
    }
}

/// Chạy cho tới khi `stop` chuyển thành `true`. Việc đang làm dở được làm xong rồi mới dừng.
///
/// Chỉ nhận loại việc có trong `handlers`. Lý do ghi vào hàng đợi lỗi chỉ gồm
/// mã lỗi và `error_id`; nguyên nhân gốc (có thể mang dữ liệu khách) chỉ vào
/// log, tra bằng `error_id`.
pub async fn run(queue: Arc<dyn JobQueue>, handlers: Handlers, cfg: WorkerConfig, mut stop: watch::Receiver<bool>) {
    let counters = Arc::new(Counters::default());
    let mut kinds: Vec<String> = handlers.by_kind.keys().cloned().collect();
    kinds.sort();
    tracing::info!(kinds = ?kinds, "worker.start");
    // Nhịp tim chạy riêng: một việc dài không làm nhịp tim vắng mặt và gây báo động giả.
    let beat = tokio::spawn(heartbeat(
        queue.clone(),
        counters.clone(),
        cfg.heartbeat_every,
        stop.clone(),
    ));

    loop {
        if *stop.borrow() {
            break;
        }
        let job = match queue.receive_for(lease_for(cfg.job_timeout), &kinds).await {
            Ok(Some(job)) => job,
            Ok(None) => {
                idle(cfg.idle_wait, &mut stop).await;
                continue;
            }
            Err(p) => {
                tracing::warn!(error_code = %p.code, cause = p.source_chain().as_deref(), "worker.receive.failed");
                idle(cfg.idle_wait, &mut stop).await;
                continue;
            }
        };

        let span = tracing::info_span!("job", job_id = %job.id, tenant_id = %job.tenant_id, job_kind = %job.kind, attempt = job.attempt);
        let outcome = process(&handlers, job.clone(), cfg.job_timeout)
            .instrument(span.clone())
            .await;
        let _in_span = span.enter();
        match outcome {
            Ok(()) => {
                counters.done.fetch_add(1, Ordering::Relaxed);
                if let Err(p) = queue.ack(&job).await {
                    tracing::error!(error_code = %p.code, cause = p.source_chain().as_deref(), "worker.ack.failed");
                } else {
                    tracing::info!("job.done");
                }
            }
            Err(p) => {
                counters.failed.fetch_add(1, Ordering::Relaxed);
                let reason = format!("{}: {}", p.code, p.error_id);
                let cause = p.source_chain().unwrap_or_else(|| p.detail.clone());
                if job.is_last_attempt() {
                    tracing::error!(error_code = %p.code, error_id = %p.error_id, cause = %cause, "job.dead");
                } else {
                    tracing::warn!(error_code = %p.code, error_id = %p.error_id, cause = %cause, "job.failed");
                }
                if let Err(e) = queue.nack(&job, &reason).await {
                    tracing::error!(error_code = %e.code, cause = e.source_chain().as_deref(), "worker.nack.failed");
                }
            }
        }
    }
    let _ = beat.await;
    tracing::info!(
        done = counters.done.load(Ordering::Relaxed),
        failed = counters.failed.load(Ordering::Relaxed),
        "worker.stop"
    );
}

#[derive(Default)]
struct Counters {
    done: AtomicU64,
    failed: AtomicU64,
}

/// Ghi `worker.heartbeat` kèm số liệu hàng đợi (thay độ trễ consumer của Kafka)
/// mỗi `every`, tới khi `stop`.
async fn heartbeat(
    queue: Arc<dyn JobQueue>,
    counters: Arc<Counters>,
    every: Duration,
    mut stop: watch::Receiver<bool>,
) {
    loop {
        let done = counters.done.load(Ordering::Relaxed);
        let failed = counters.failed.load(Ordering::Relaxed);
        match queue.stats().await {
            Ok(q) => tracing::info!(
                done,
                failed,
                ready = q.ready,
                delayed = q.delayed,
                running = q.running,
                dead = q.dead,
                oldest_ready_s = q.oldest_ready_s,
                "worker.heartbeat"
            ),
            Err(p) => {
                tracing::info!(done, failed, "worker.heartbeat");
                tracing::warn!(error_code = %p.code, cause = p.source_chain().as_deref(), "worker.stats.failed");
            }
        }
        if *stop.borrow() {
            return;
        }
        idle(every, &mut stop).await;
        if *stop.borrow() {
            return;
        }
    }
}

/// Thời gian giữ việc cho một hạn xử lý: dài hơn một phần tư. Nếu bằng nhau, việc
/// có thể được giao cho worker khác đúng lúc worker này vừa xong mà chưa kịp báo.
pub fn lease_for(job_timeout: Duration) -> Duration {
    job_timeout + job_timeout / 4
}

async fn idle(wait: Duration, stop: &mut watch::Receiver<bool>) {
    tokio::select! {
        _ = tokio::time::sleep(wait) => {}
        _ = stop.changed() => {}
    }
}

/// Chạy người xử lý trong một tác vụ riêng để panic của nó không làm sập vòng chạy.
async fn process(handlers: &Handlers, job: Job, timeout: Duration) -> Result<(), Problem> {
    let Some(handler) = handlers.by_kind.get(&job.kind).cloned() else {
        return Err(Problem::internal_msg(format!(
            "không có người xử lý cho loại việc `{}`",
            job.kind
        )));
    };
    let task = tokio::spawn(handler(job).in_current_span());
    let abort = task.abort_handle();
    match tokio::time::timeout(timeout, task).await {
        Ok(Ok(result)) => result,
        Ok(Err(join)) => Err(Problem::internal_msg(format!("người xử lý dừng đột ngột: {join}"))),
        Err(_) => {
            abort.abort();
            Err(Problem::timeout("JOB.TIMEOUT", "Việc xử lý quá thời hạn."))
        }
    }
}
