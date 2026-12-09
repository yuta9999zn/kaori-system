use std::process::ExitCode;
use std::sync::Arc;

use kaori_auth::{AuthConfig, AuthService, JwtKeys};
use kaori_core::telemetry::{self, LogContext};
use kaori_core::Config;
use kaori_db::{AdminGrant, Db, DbConfig, PgQueue};
use kaori_infra::worker::{self, Handlers, WorkerConfig};
use kaori_infra::{EnvSecrets, JobQueue, MemoryQueue, SecretStore};
use kaori_server::http::HttpConfig;
use kaori_server::AppState;
use tokio::sync::watch;

/// Số lần thử tối đa của một việc trước khi vào hàng đợi lỗi.
const MAX_JOB_ATTEMPTS: u32 = 5;

#[tokio::main]
async fn main() -> ExitCode {
    let service = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");

    // `kaori-server gen-secrets`: in hai bí mật mới của xác thực, dạng biến môi
    // trường, cho máy lập trình và môi trường thử. Không cần cấu hình nào.
    // Production sinh và cất bí mật trong kho bí mật (K-18), không qua lệnh này.
    if std::env::args().nth(1).as_deref() == Some("gen-secrets") {
        return gen_secrets();
    }

    // `kaori-server openapi [--out <tệp>]`: in đặc tả OpenAPI ra stdout, hoặc ghi
    // UTF-8 vào tệp (trên Windows dùng `--out`: `>` của PowerShell 5 ghi UTF-16).
    // Không cần cấu hình nào. Sinh lại `docs/api-specs/kaori.openapi.json`, rồi
    // `npm run gen:api` ở frontend.
    if std::env::args().nth(1).as_deref() == Some("openapi") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        return write_openapi(&args);
    }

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
    let secrets: Arc<dyn SecretStore> = match cfg.adapters.secrets.as_str() {
        "env" => Arc::new(EnvSecrets),
        other => {
            tracing::error!(port = "SecretStore", adapter = other, "adapter.not_available");
            return ExitCode::FAILURE;
        }
    };

    // Sổ đăng ký module sai quy ước là lỗi lắp ráp: không khởi động (BASE B5).
    if let Err(p) = kaori_server::modules::registry() {
        tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_default(), "modules.registry.invalid");
        return ExitCode::FAILURE;
    }

    // `kaori-server migrate`: chạy migration rồi thoát. Bước này chạy một lần ở
    // mỗi lần triển khai, trước khi bản mới nhận request; dùng tài khoản chủ
    // (`db/migrate_url`), không dùng tài khoản ứng dụng.
    if std::env::args().nth(1).as_deref() == Some("migrate") {
        return match run_migrations(secrets.as_ref()).await {
            Ok(()) => {
                tracing::info!("db.migrate.done");
                ExitCode::SUCCESS
            }
            Err(p) => {
                tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_else(|| p.detail.clone()), "db.migrate.failed");
                ExitCode::FAILURE
            }
        };
    }

    // `kaori-server bootstrap-admin <email> <tên hiển thị> [--token-file <tệp>]`:
    // tạo SUPER_ADMIN đầu tiên trên hệ thống trống và giao token lời mời (xem `TokenSink`). Người đó nhận lời mời ở
    // `POST /auth/invitations/accept`, đặt mật khẩu, rồi bật MFA.
    if std::env::args().nth(1).as_deref() == Some("bootstrap-admin") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        return bootstrap_admin(secrets.as_ref(), cfg.db_max_connections, &args).await;
    }

    // Cơ sở dữ liệu chỉ mở khi có bộ nối cần nó. Chuỗi kết nối có mật khẩu nên
    // đến từ kho bí mật (`db/url`, `db/admin_url`), không từ cấu hình thường (K-18).
    let (db, admin_grant) = if cfg.adapters.queue == "postgres" {
        match connect_db(secrets.as_ref(), cfg.db_max_connections).await {
            Ok((db, grant)) => (Some(db), Some(grant)),
            Err(p) => {
                tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_default(), "db.connect.failed");
                return ExitCode::FAILURE;
            }
        }
    } else {
        (None, None)
    };

    // Xác thực cần cơ sở dữ liệu và chỉ vai `api` dùng. Có cơ sở dữ liệu mà thiếu
    // bí mật thì dừng: chạy một API không đăng nhập được là cấu hình sai, không
    // phải chế độ hạ cấp.
    let auth_cfg = AuthConfig {
        access_ttl: cfg.auth_access_ttl,
        session_max: cfg.auth_session_max,
        trusted_proxy_hops: cfg.trusted_proxy_hops,
        rate_per_min: cfg.auth_rate_per_min,
    };
    let auth = match (&db, admin_grant.clone()) {
        (Some(db), Some(grant)) if cfg.role.serves_http() => {
            match build_auth(secrets.as_ref(), db.clone(), grant, auth_cfg).await {
                Ok(svc) => Some(svc),
                Err(p) => {
                    tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_else(|| p.detail.clone()), "auth.init.failed");
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => None,
    };
    let queue: Arc<dyn JobQueue> = match (cfg.adapters.queue.as_str(), &db, &admin_grant) {
        ("memory", _, _) => Arc::new(MemoryQueue::new(MAX_JOB_ATTEMPTS)),
        ("postgres", Some(db), Some(grant)) => Arc::new(PgQueue::new(db.clone(), grant, MAX_JOB_ATTEMPTS)),
        (other, _, _) => {
            tracing::error!(port = "JobQueue", adapter = other, "adapter.not_available");
            return ExitCode::FAILURE;
        }
    };

    // Route quản trị (/platform, /org) có khi có xác thực.
    let admin = match (&db, admin_grant, &auth) {
        (Some(db), Some(grant), Some(auth)) => Some(kaori_admin::AdminState {
            db: db.clone(),
            grant,
            auth: auth.clone(),
        }),
        _ => None,
    };

    // Dịch vụ của module (cổng trong kaori-infra, ví dụ nguồn thời tiết của `rivals`).
    // Cấu hình sai là lỗi khởi động, không phải chế độ hạ cấp. Vai chỉ chạy việc
    // nền không phục vụ route của module: không dựng dịch vụ, không đọc khoá.
    let module_services = if cfg.role.serves_http() {
        match kaori_server::modules::services(&cfg, secrets.as_ref()).await {
            Ok(s) => s,
            Err(p) => {
                tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_else(|| p.detail.clone()), "modules.services.invalid");
                return ExitCode::FAILURE;
            }
        }
    } else {
        kaori_module::Services::default()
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
        let app = kaori_server::app(
            HttpConfig {
                request_timeout: cfg.request_timeout,
                cors_origins: cfg.cors_origins.clone(),
            },
            AppState {
                db: db.clone(),
                auth: auth.clone(),
                admin,
                module_services,
            },
        );
        // Địa chỉ kết nối trực tiếp: giới hạn tần suất dùng nó khi không có proxy tin cậy.
        if let Err(e) = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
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
    if let Some(db) = &db {
        db.close().await;
    }
    tracing::info!("server.stop");
    exit
}

/// Nơi giao token lời mời SUPER_ADMIN đầu tiên. Token này mở toàn hệ thống,
/// nên không bao giờ đi vào stdout khi stdout bị thu làm log (chạy như Job/Task
/// trên máy chủ): chỉ in khi stdout là terminal, hoặc ghi vào tệp người vận
/// hành chỉ định (`--token-file`, tạo mới, quyền 0600 trên Unix).
enum TokenSink {
    Terminal,
    File(std::path::PathBuf),
}

fn token_sink(args: &[String]) -> Result<(Vec<String>, TokenSink), &'static str> {
    use std::io::IsTerminal;
    let mut rest = Vec::new();
    let mut file = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--token-file" {
            file = Some(it.next().ok_or("thiếu đường dẫn sau --token-file")?.into());
        } else {
            rest.push(a.clone());
        }
    }
    let sink = match file {
        Some(p) => TokenSink::File(p),
        None if std::io::stdout().is_terminal() => TokenSink::Terminal,
        None => return Err("stdout không phải terminal: dùng --token-file <đường dẫn> để token không lọt vào log"),
    };
    Ok((rest, sink))
}

fn deliver_token(sink: &TokenSink, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    match sink {
        TokenSink::Terminal => std::io::stdout().write_all(text.as_bytes()),
        TokenSink::File(path) => {
            let mut opts = std::fs::OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            opts.open(path)?.write_all(text.as_bytes())
        }
    }
}

async fn bootstrap_admin(secrets: &dyn SecretStore, max_connections: u32, args: &[String]) -> ExitCode {
    // Kiểm nơi giao token TRƯỚC khi tạo gì: không có nơi an toàn thì không tạo.
    let (args, sink) = match token_sink(args) {
        Ok(v) => v,
        Err(why) => {
            tracing::warn!(reason = why, "platform.bootstrap.usage_invalid");
            return ExitCode::FAILURE;
        }
    };
    let [email, name @ ..] = args.as_slice() else {
        tracing::warn!(
            usage = "kaori-server bootstrap-admin <email> <tên hiển thị> [--token-file <đường dẫn>]",
            "platform.bootstrap.usage_invalid"
        );
        return ExitCode::FAILURE;
    };
    let name = name.join(" ");
    let result = async {
        let (db, grant) = connect_db(secrets, max_connections).await?;
        let out = kaori_admin::bootstrap_super_admin(&db, &grant, email, &name).await;
        db.close().await;
        out
    }
    .await;
    match result {
        Ok((id, token)) => {
            tracing::info!(admin_id = %id, "platform.bootstrap.done");
            let text = format!(
                "SUPER_ADMIN {id}. Token lời mời (dùng một lần, hết hạn {}):\n{}\n",
                token.expires_at.to_rfc3339(),
                token.token
            );
            match deliver_token(&sink, &text) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    tracing::error!(cause = %e, "platform.bootstrap.token_write_failed");
                    ExitCode::FAILURE
                }
            }
        }
        Err(p) if p.class.status() < 500 => {
            tracing::warn!(code = %p.code, detail = %p.detail, "platform.bootstrap.refused");
            ExitCode::FAILURE
        }
        Err(p) => {
            tracing::error!(code = %p.code, cause = p.source_chain().unwrap_or_else(|| p.detail.clone()), "platform.bootstrap.failed");
            ExitCode::FAILURE
        }
    }
}

async fn run_migrations(secrets: &dyn SecretStore) -> Result<(), kaori_core::Problem> {
    let url = secrets.get("db/migrate_url").await?;
    let migrator = kaori_server::modules::migrator().await?;
    kaori_db::migrate(url.expose(), migrator, kaori_server::modules::RETIRED_MODULE_MIGRATIONS).await
}

/// Mở kho kết nối. Quyền mở giao dịch xuyên tenant (`AdminGrant`) chỉ trao
/// cho dịch vụ xác thực (bảng phiên và tra tài khoản lúc chưa biết tenant).
async fn connect_db(secrets: &dyn SecretStore, max_connections: u32) -> Result<(Db, AdminGrant), kaori_core::Problem> {
    // Hai tài khoản: `db/url` (ứng dụng, giao dịch tenant) và `db/admin_url`
    // (thuộc vai `kaori_admin`, giao dịch xuyên tenant và hàng đợi). Migration 0155.
    let url = secrets.get("db/url").await?;
    let admin_url = secrets.get("db/admin_url").await?;
    let (db, grant) = Db::connect(&DbConfig::new(url.expose(), max_connections).with_admin(admin_url.expose())).await?;
    let grant = grant.ok_or_else(|| kaori_core::Problem::internal_msg("thiếu kho kết nối quản trị"))?;
    Ok((db, grant))
}

async fn build_auth(
    secrets: &dyn SecretStore,
    db: Db,
    grant: AdminGrant,
    cfg: AuthConfig,
) -> Result<AuthService, kaori_core::Problem> {
    let keys = JwtKeys::from_secrets(secrets).await?;
    let mfa_key = secrets.get(kaori_auth::MFA_KEY_SECRET).await?;
    let mfa_box = kaori_auth::crypto::SecretBox::from_base64(mfa_key.expose())?;
    tracing::info!(kid = keys.kid(), access_ttl_s = cfg.access_ttl.as_secs(), "auth.ready");
    Ok(AuthService::new(db, grant, keys, mfa_box, cfg))
}

fn write_openapi(args: &[String]) -> ExitCode {
    use std::io::Write;
    let fail = |event: &'static str, cause: String| {
        telemetry::init(LogContext::from_env(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")));
        tracing::error!(%cause, "{event}");
        ExitCode::FAILURE
    };
    // Sổ module sai thì đặc tả sẽ thiếu phần module: dừng thay vì ghi tệp sai.
    if let Err(p) = kaori_server::modules::registry() {
        return fail("modules.registry.invalid", p.source_chain().unwrap_or_default());
    }
    let spec = match kaori_server::openapi_json() {
        Ok(s) => s,
        Err(e) => return fail("openapi.build_failed", e.to_string()),
    };
    let written = match args {
        [] => std::io::stdout().write_all(spec.as_bytes()),
        [flag, path] if flag == "--out" => std::fs::write(path, spec.as_bytes()),
        _ => return fail("openapi.usage_invalid", "kaori-server openapi [--out <tệp>]".into()),
    };
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail("openapi.write_failed", e.to_string()),
    }
}

fn gen_secrets() -> ExitCode {
    use std::io::Write;
    let pair = JwtKeys::generate_pkcs8_base64()
        .and_then(|jwt| kaori_auth::crypto::SecretBox::generate_key_base64().map(|mfa| (jwt, mfa)));
    let Ok((jwt, mfa)) = pair else {
        tracing::error!("auth.gen_secrets.failed");
        return ExitCode::FAILURE;
    };
    let out = format!(
        "{}={jwt}
{}={mfa}
",
        EnvSecrets::var_name(JwtKeys::SECRET_NAME),
        EnvSecrets::var_name(kaori_auth::MFA_KEY_SECRET)
    );
    match std::io::stdout().write_all(out.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

async fn shutdown_signal() {
    if let Err(e) = tokio::signal::ctrl_c().await {
        tracing::error!(cause = %e, "server.signal.failed");
    }
    tracing::info!("server.shutdown.requested");
}
