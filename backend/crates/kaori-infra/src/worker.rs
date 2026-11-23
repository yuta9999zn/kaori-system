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
use std::sync::Arc;
use std::time::Duration;

use kaori_core::Problem;
use tokio::sync::watch;
use tokio::time::Instant;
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
pub async fn run(queue: Arc<dyn JobQueue>, handlers: Handlers, cfg: WorkerConfig, mut stop: watch::Receiver<bool>) {
    let mut last_beat: Option<Instant> = None;
    let mut done: u64 = 0;
    let mut failed: u64 = 0;
    tracing::info!(kinds = handlers.by_kind.len(), "worker.start");

    loop {
        if *stop.borrow() {
            break;
        }
        if last_beat.is_none_or(|t| t.elapsed() >= cfg.heartbeat_every) {
            // Số liệu hàng đợi đi cùng nhịp tim: thay cho độ trễ consumer của Kafka.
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
            last_beat = Some(Instant::now());
        }

        let job = match queue.receive(lease_for(cfg.job_timeout)).await {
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
                done += 1;
                if let Err(p) = queue.ack(&job).await {
                    tracing::error!(error_code = %p.code, cause = p.source_chain().as_deref(), "worker.ack.failed");
                } else {
                    tracing::info!("job.done");
                }
            }
            Err(p) => {
                failed += 1;
                let reason = format!("{}: {}", p.code, p.source_chain().unwrap_or_else(|| p.detail.clone()));
                tracing::warn!(error_code = %p.code, error_id = %p.error_id, cause = %reason, "job.failed");
                if let Err(e) = queue.nack(&job, &reason).await {
                    tracing::error!(error_code = %e.code, cause = e.source_chain().as_deref(), "worker.nack.failed");
                }
            }
        }
    }
    tracing::info!(done, failed, "worker.stop");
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
