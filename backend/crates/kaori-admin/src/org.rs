//! Route `/org/*` cho quản lý của doanh nghiệp (`Auth`, giao dịch `TenantTx`).
//!
//! | Route | Quyền | Việc |
//! |---|---|---|
//! | `GET /org/users` | `org.users.read` | người có quyền ở pháp nhân đang làm việc |
//! | `POST /org/invitations` | `org.users.manage` ở pháp nhân đích | mời người vào một pháp nhân trong phạm vi |
//! | `DELETE /org/users/{user}/grants/{enterprise}` | `org.users.manage` ở pháp nhân đó | thu hồi quyền |
//!
//! Mọi câu lệnh chạy trong `TenantTx`: RLS lọc theo workspace và phạm vi pháp
//! nhân của người gọi, kể cả khi mã ở đây quên lọc.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use kaori_auth::{Auth, Client, Permission, Role};
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_db::map_error;
use kaori_http::{ApiJson, ApiPath, ApiResult};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::invite::{invite_into, InviteUser, Invited};
use crate::AdminState;

/// Xem danh sách người dùng của pháp nhân.
pub const USERS_READ: Permission = Permission::new("org.users.read", &[Role::Manager]);
/// Mời người dùng và thu hồi quyền.
pub const USERS_MANAGE: Permission = Permission::new("org.users.manage", &[Role::Manager]);

pub fn router() -> Router<AdminState> {
    Router::new()
        .route("/org/users", get(list_users))
        .route("/org/invitations", post(invite))
        .route("/org/users/{user}/grants/{enterprise}", delete(revoke))
}

#[derive(Serialize, sqlx::FromRow)]
struct UserRow {
    id: uuid::Uuid,
    email: String,
    display_name: String,
    status: String,
    role: String,
    branch_id: Option<Uuid>,
    department_id: Option<Uuid>,
}

async fn list_users(State(state): State<AdminState>, auth: Auth) -> ApiResult<Json<Vec<UserRow>>> {
    auth.require(&USERS_READ)?;
    let mut tx = state.db.tenant(auth.tenant()).await?;
    let rows: Vec<UserRow> = sqlx::query_as(
        "SELECT u.id, u.email, u.display_name, u.status, g.role, g.branch_id, g.department_id \
           FROM user_enterprise_grants g JOIN users u ON u.id = g.user_id \
          WHERE g.enterprise_id = $1 AND g.revoked_at IS NULL \
          ORDER BY u.display_name, u.id",
    )
    .bind(auth.enterprise_id())
    .fetch_all(tx.conn())
    .await
    .map_err(map_error)?;
    tx.rollback().await?;
    Ok(Json(rows))
}

async fn invite(
    State(state): State<AdminState>,
    Client(client): Client,
    auth: Auth,
    ApiJson(b): ApiJson<InviteUser>,
) -> ApiResult<(StatusCode, Json<Invited>)> {
    let ent = b.enterprise_id.unwrap_or_else(|| auth.enterprise_id());
    auth.require_in(ent, &USERS_MANAGE)?;
    let mut tx = state.db.tenant(auth.tenant()).await?;
    let out = invite_into(
        tx.conn(),
        auth.workspace_id(),
        ent,
        &b,
        Actor::User(auth.user_id()),
        client.request_id.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(out)))
}

/// Thu hồi quyền của một người ở một pháp nhân. Không thu hồi được quyền
/// `MANAGER` cuối cùng của pháp nhân: doanh nghiệp luôn cần ít nhất một người quản lý.
async fn revoke(
    State(state): State<AdminState>,
    Client(client): Client,
    auth: Auth,
    ApiPath((user, ent)): ApiPath<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    auth.require_in(ent, &USERS_MANAGE)?;
    let mut tx = state.db.tenant(auth.tenant()).await?;
    // Khoá mọi quyền MANAGER còn hiệu lực của pháp nhân: hai người quản lý thu
    // hồi lẫn nhau cùng lúc thì một người phải chờ và thấy mình là người cuối.
    let managers: Vec<Uuid> = sqlx::query_scalar(
        "SELECT user_id FROM user_enterprise_grants \
          WHERE enterprise_id = $1 AND role = 'MANAGER' AND revoked_at IS NULL FOR UPDATE",
    )
    .bind(ent)
    .fetch_all(tx.conn())
    .await
    .map_err(map_error)?;
    let target: Option<String> = sqlx::query_scalar(
        "SELECT role FROM user_enterprise_grants WHERE user_id = $1 AND enterprise_id = $2 AND revoked_at IS NULL FOR UPDATE",
    )
    .bind(user)
    .bind(ent)
    .fetch_optional(tx.conn())
    .await
    .map_err(map_error)?;
    let role =
        target.ok_or_else(|| Problem::not_found("ORG.GRANT_NOT_FOUND", "Người này không có quyền ở pháp nhân này."))?;
    if role == Role::Manager.as_str() && managers.iter().all(|m| *m == user) {
        return Err(Problem::conflict(
            "ORG.LAST_MANAGER",
            "Đây là người quản lý cuối cùng của pháp nhân. Mời một người quản lý khác trước.",
        )
        .into());
    }
    sqlx::query(
        "UPDATE user_enterprise_grants SET revoked_at = now() WHERE user_id = $1 AND enterprise_id = $2 AND revoked_at IS NULL",
    )
    .bind(user)
    .bind(ent)
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    audit::record(
        tx.conn(),
        &AuditEntry::new(Actor::User(auth.user_id()), "org.grant_revoke", Outcome::Success)
            .workspace(Some(auth.workspace_id()))
            .enterprise(Some(ent))
            .target("user", user)
            .request(client.request_id.as_deref())
            .details(json!({ "role": role })),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
