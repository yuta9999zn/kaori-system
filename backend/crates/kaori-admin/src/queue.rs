//! Route `/platform/queue*`: nhân viên Kaori xem và xử lý hàng đợi việc nền
//! (BASE B4d). Thay cho kafka-ui và chỉ số độ trễ consumer của hệ thống cũ.
//!
//! Chỉ `SUPER_ADMIN`: hàng đợi chứa việc của mọi tenant. Danh sách việc lỗi
//! không trả nội dung việc (có thể mang dữ liệu của khách), chỉ loại việc,
//! tenant, số lần thử và lý do (mã lỗi kèm `error_id`, tra nguyên nhân trong
//! log). Giao lại hay bỏ một việc lỗi ghi nhật ký kiểm toán (K-6) trong CÙNG
//! giao dịch với thao tác: một kết nối, cùng commit hoặc cùng huỷ.
//!
//! Trang đọc bảng hàng đợi trong Postgres (`kaori_db::queue`). Tiến trình chạy
//! `KAORI_QUEUE=memory` (chỉ để phát triển) giữ việc trong bộ nhớ, trang này
//! không thấy.

use axum::extract::State;
use axum::http::StatusCode;
use kaori_auth::{Client, PlatformAuth, PlatformRole};
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_db::queue as pgq;
use kaori_http::openapi::Envelope;
use kaori_http::{data, ApiPath, ApiResult, Data};
use serde::Serialize;
use serde_json::json;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AdminState;

/// Số việc lỗi trả về tối đa, cũ nhất trước.
const DEAD_LIMIT: usize = 200;

pub fn api() -> OpenApiRouter<AdminState> {
    OpenApiRouter::new()
        .routes(routes!(queue_overview))
        .routes(routes!(requeue_dead))
        .routes(routes!(discard_dead))
}

/// Một việc trong hàng đợi lỗi.
#[derive(Serialize, utoipa::ToSchema)]
struct DeadJobView {
    id: String,
    tenant_id: String,
    kind: String,
    attempt: u32,
    /// Mã lỗi và `error_id` của lần thất bại cuối; nguyên nhân gốc tra trong log.
    reason: String,
}

/// Số liệu hàng đợi; thay cho độ trễ consumer của Kafka.
#[derive(Serialize, utoipa::ToSchema)]
struct QueueStatsView {
    /// Việc chờ giao, đã tới giờ.
    ready: u64,
    /// Việc hẹn giờ hoặc đang chờ giãn cách trước lần thử lại.
    delayed: u64,
    /// Việc đang có worker giữ, còn hạn.
    running: u64,
    /// Việc trong hàng đợi lỗi (danh sách `dead` chỉ trả 200 việc cũ nhất).
    dead: u64,
    /// Tuổi (giây) của việc chờ lâu nhất; null khi không có việc chờ.
    oldest_ready_s: Option<f64>,
}

/// Tình trạng hàng đợi.
#[derive(Serialize, utoipa::ToSchema)]
struct QueueOverview {
    stats: QueueStatsView,
    /// Việc lỗi, cũ nhất trước (tối đa 200).
    dead: Vec<DeadJobView>,
}

fn not_found() -> Problem {
    Problem::not_found("QUEUE.DEAD_JOB_NOT_FOUND", "Không có việc lỗi này.")
}

/// Số liệu hàng đợi và danh sách việc lỗi (SUPER_ADMIN).
#[utoipa::path(
    get,
    path = "/platform/queue",
    tag = "platform",
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<QueueOverview>)),
)]
async fn queue_overview(State(state): State<AdminState>, pa: PlatformAuth) -> ApiResult<Data> {
    pa.require_role(&[PlatformRole::SuperAdmin])?;
    let mut tx = state.db.admin(&state.grant, "platform.queue_view").await?;
    let s = pgq::stats_in(tx.conn()).await?;
    let dead = pgq::dead_letters_in(tx.conn(), DEAD_LIMIT).await?;
    tx.commit().await?;
    Ok(data(QueueOverview {
        stats: QueueStatsView {
            ready: s.ready,
            delayed: s.delayed,
            running: s.running,
            dead: s.dead,
            oldest_ready_s: s.oldest_ready_s,
        },
        dead: dead
            .into_iter()
            .map(|d| DeadJobView {
                id: d.id,
                tenant_id: d.tenant_id,
                kind: d.kind,
                attempt: d.attempt,
                reason: d.reason,
            })
            .collect(),
    }))
}

#[derive(Clone, Copy)]
enum Op {
    Requeue,
    Discard,
}

/// Làm `op` trên việc lỗi `job` và ghi kiểm toán trong cùng một giao dịch quản
/// trị. Không có việc thì không ghi gì, trả 404.
async fn audited(
    state: &AdminState,
    pa: &PlatformAuth,
    op: Op,
    job: &str,
    request_id: Option<&str>,
) -> Result<(), Problem> {
    let action = match op {
        Op::Requeue => "platform.queue_requeue",
        Op::Discard => "platform.queue_discard",
    };
    let mut tx = state.db.admin(&state.grant, action).await?;
    let got = match op {
        Op::Requeue => pgq::requeue_dead_in(tx.conn(), job).await?,
        Op::Discard => pgq::discard_dead_in(tx.conn(), job).await?,
    };
    let Some(d) = got else {
        tx.rollback().await?;
        return Err(not_found());
    };
    audit::record(
        tx.conn(),
        &AuditEntry::new(Actor::PlatformAdmin(pa.admin_id()), action, Outcome::Success)
            .details(json!({ "job_id": d.id, "tenant_id": d.tenant_id, "kind": d.kind, "attempt": d.attempt }))
            .request(request_id),
    )
    .await?;
    tx.commit().await
}

/// Giao lại một việc lỗi với số lần thử mới (SUPER_ADMIN).
#[utoipa::path(
    post,
    path = "/platform/queue/dead/{job}/requeue",
    tag = "platform",
    params(("job" = String, Path, description = "Mã việc")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
async fn requeue_dead(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(job): ApiPath<String>,
) -> ApiResult<StatusCode> {
    pa.require_role(&[PlatformRole::SuperAdmin])?;
    audited(&state, &pa, Op::Requeue, &job, client.request_id.as_deref()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Bỏ hẳn một việc lỗi (SUPER_ADMIN).
#[utoipa::path(
    delete,
    path = "/platform/queue/dead/{job}",
    tag = "platform",
    params(("job" = String, Path, description = "Mã việc")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
async fn discard_dead(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(job): ApiPath<String>,
) -> ApiResult<StatusCode> {
    pa.require_role(&[PlatformRole::SuperAdmin])?;
    audited(&state, &pa, Op::Discard, &job, client.request_id.as_deref()).await?;
    Ok(StatusCode::NO_CONTENT)
}
