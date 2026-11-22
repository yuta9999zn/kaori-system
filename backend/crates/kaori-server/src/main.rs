use kaori_core::telemetry::{self, LogContext};
use kaori_server::http::HttpConfig;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    telemetry::init(LogContext::from_env(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")));

    let bind = std::env::var("KAORI_BIND").unwrap_or_else(|_| "0.0.0.0:8090".to_string());
    let listener = match tokio::net::TcpListener::bind(&bind).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!(bind = %bind, cause = %e, "server.bind.failed");
            return std::process::ExitCode::FAILURE;
        }
    };
    tracing::info!(bind = %bind, "server.start");

    let app = kaori_server::app(HttpConfig::from_env());
    let served = axum::serve(listener, app).with_graceful_shutdown(shutdown()).await;
    match served {
        Ok(()) => {
            tracing::info!("server.stop");
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            tracing::error!(cause = %e, "server.serve.failed");
            std::process::ExitCode::FAILURE
        }
    }
}

/// Dừng êm khi nhận tín hiệu: thôi nhận request mới, chờ request đang chạy xong.
async fn shutdown() {
    if let Err(e) = tokio::signal::ctrl_c().await {
        tracing::error!(cause = %e, "server.signal.failed");
    }
    tracing::info!("server.shutdown.requested");
}
