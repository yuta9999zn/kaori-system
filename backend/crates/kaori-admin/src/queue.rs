//! Route `/platform/queue*`: nhân viên Kaori xem và xử lý hàng đợi việc nền
//! (BASE B4d). Thay cho kafka-ui và chỉ số độ trễ consumer của hệ thống cũ.
//!
//! Chỉ `SUPER_ADMIN`: hàng đợi chứa việc của mọi tenant. Danh sách việc lỗi
//! không trả nội dung việc (có thể mang dữ liệu của khách), chỉ loại việc,
//! tenant, số lần thử và lý do lỗi. Giao lại hay bỏ một việc lỗi đều ghi nhật
//! ký kiểm toán (K-6).

use axum::extract::State;
use axum::http::StatusCode;
use kaori_auth::{Client, PlatformAuth, PlatformRole};
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_http::openapi::Envelope;
use kaori_http::{data, ApiPath, ApiResult, Data};
use kaori_infra::QueueStats;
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
    reason: String,
}

/// Tình trạng hàng đợi.
#[derive(Serialize, utoipa::ToSchema)]
struct QueueOverview {
    stats: QueueStats,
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
    let stats = state.queue.stats().await?;
    let dead = state
        .queue
        .dead_letters(DEAD_LIMIT)
        .await?
        .into_iter()
        .map(|d| DeadJobView {
            id: d.job.id,
            tenant_id: d.job.tenant_id,
            kind: d.job.kind,
            attempt: d.job.attempt,
            reason: d.reason,
        })
        .collect();
    Ok(data(QueueOverview { stats, dead }))
}

/// Ghi kiểm toán rồi mới làm `op`, cùng một giao dịch quản trị (K-6): dòng
/// kiểm toán đã ghi xong trước khi hàng đợi đổi, và chỉ được commit khi `op`
/// thành công. Không có việc thì huỷ dòng kiểm toán, trả 404. Hàng đợi có thể
/// không nằm trong Postgres (SQS), nên không gộp được vào một giao dịch; cửa sổ
/// còn lại là commit lỗi sau khi `op` đã chạy.
async fn audited<F>(
    state: &AdminState,
    pa: &PlatformAuth,
    action: &'static str,
    job: &str,
    request_id: Option<&str>,
    op: F,
) -> Result<(), Problem>
where
    F: std::future::Future<Output = Result<bool, Problem>>,
{
    let mut tx = state.db.admin(&state.grant, action).await?;
    audit::record(
        tx.conn(),
        &AuditEntry::new(Actor::PlatformAdmin(pa.admin_id()), action, Outcome::Success)
            .details(json!({ "job_id": job }))
            .request(request_id),
    )
    .await?;
    if !op.await? {
        tx.rollback().await?;
        return Err(not_found());
    }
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
    audited(
        &state,
        &pa,
        "platform.queue_requeue",
        &job,
        client.request_id.as_deref(),
        state.queue.requeue_dead(&job),
    )
    .await?;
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
    audited(
        &state,
        &pa,
        "platform.queue_discard",
        &job,
        client.request_id.as_deref(),
        state.queue.discard_dead(&job),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
