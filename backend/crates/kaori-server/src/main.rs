use std::process::ExitCode;
use std::sync::Arc;

use kaori_core::telemetry::{self, LogContext};
use kaori_core::Config;
use kaori_infra::worker::{self, Handlers, WorkerConfig};
use kaori_infra::{JobQueue, MemoryQueue};
use kaori_server::http::HttpConfig;
use tokio::sync::watch;

/// Số lần thử tối đa của một việc trước khi vào hàng đợi lỗi.
const MAX_JOB_ATTEMPTS: u32 = 5;

#[tokio::main]
async fn main() -> ExitCode {
    let service = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");

    // Cấu hình sai thì dừng ngay và nói rõ sai ở đâu, thay vì chạy với giá trị đoán mò.
    let cfg = match Config::from_env() {
        Ok(cfg) => cfg,
        Err(e) => {
            telemetry::init(LogContext::from_env(service, version));
            tracing::error!(cause = %e, "config.invalid");
            return ExitCode::FAILURE;
        }
    };
    telemetry::init(LogContext {
        service: service.to_string(),
        env: cfg.env_name().to_string(),
        version: version.to_string(),
        cell: cfg.cell.clone(),
    });

    // Bộ nối của từng cổng được chọn ở đây, một lần. Mã nghiệp vụ chỉ thấy cổng.
    let queue: Arc<dyn JobQueue> = match cfg.adapters.queue.as_str() {
        "memory" => Arc::new(MemoryQueue::new(MAX_JOB_ATTEMPTS)),
        other => {
            tracing::error!(port = "JobQueue", adapter = other, "adapter.not_available");
            return ExitCode::FAILURE;
        }
    };

    let (stop_tx, stop_rx) = watch::channel(false);
    tracing::info!(role = ?cfg.role, queue = %cfg.adapters.queue, object_store = %cfg.adapters.object_store, "server.start");

    let worker_task = cfg.role.runs_jobs().then(|| {
        // Người xử lý của từng loại việc được đăng ký theo lát cắt nghiệp vụ.
        tokio::spawn(worker::run(
            queue.clone(),
            Handlers::new(),
            WorkerConfig::default(),
            stop_rx.clone(),
        ))
    });

    let mut exit = ExitCode::SUCCESS;
    if cfg.role.serves_http() {
        let listener = match tokio::net::TcpListener::bind(&cfg.bind).await {
            Ok(l) => l,
            Err(e) => {
                tracing::error!(bind = %cfg.bind, cause = %e, "server.bind.failed");
                return ExitCode::FAILURE;
            }
        };
        tracing::info!(bind = %cfg.bind, "http.listen");
        let app = kaori_server::app(HttpConfig {
            request_timeout: cfg.request_timeout,
        });
        if let Err(e) = axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await
        {
            tracing::error!(cause = %e, "server.serve.failed");
            exit = ExitCode::FAILURE;
        }
    } else {
        shutdown_signal().await;
    }

    // Dừng êm: báo worker thôi nhận việc mới và chờ việc đang làm dở xong.
    let _ = stop_tx.send(true);
    if let Some(task) = worker_task {
        let _ = task.await;
    }
    tracing::info!("server.stop");
    exit
}

async fn shutdown_signal() {
    if let Err(e) = tokio::signal::ctrl_c().await {
        tracing::error!(cause = %e, "server.signal.failed");
    }
    tracing::info!("server.shutdown.requested");
}
