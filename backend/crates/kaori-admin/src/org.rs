//! Route `/org/*` cho quản lý của doanh nghiệp (`Auth`, giao dịch `TenantTx`).
//!
//! | Route | Quyền | Việc |
//! |---|---|---|
//! | `GET /org/users` | `org.users.read` | người có quyền ở pháp nhân đang làm việc |
//! | `POST /org/invitations` | `org.users.manage` ở pháp nhân đích | mời người vào một pháp nhân trong phạm vi |
//! | `POST /org/users/{user}/invitation` | `org.users.manage` ở mọi pháp nhân của người đó | phát lại lời mời (D26) |
//! | `DELETE /org/users/{user}/grants/{enterprise}` | `org.users.manage` ở pháp nhân đó | thu hồi quyền |
//!
//! State của các route này ([`OrgState`]) KHÔNG cầm `AdminGrant`: mọi câu lệnh
//! chạy trong `TenantTx`, RLS lọc theo workspace và phạm vi pháp nhân của người
//! gọi, và không có cách nào mở giao dịch xuyên tenant từ đây. Module viết sau
//! (B5) theo đúng mẫu này.
//!
//! Tạm thời: SQL nằm thẳng trong handler, danh sách chưa phân trang, chưa có
//! phong bì phản hồi và `Idempotency-Key`. B4 làm lớp dùng chung cho các việc
//! đó; khi ấy tệp này được chuyển theo, rồi mới là mẫu cho module.

use axum::extract::State;
use axum::http::StatusCode;
use kaori_auth::invitation::{self, IssuedToken, Purpose};
use kaori_auth::managers::{self, UserGrants};
use kaori_auth::{Auth, Client, Permission, Role, SubjectKind};
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, Outcome};
use kaori_db::map_error;
use kaori_http::openapi::{Envelope, Paged};
use kaori_http::{created, data, ApiJson, ApiPath, ApiQuery, ApiResult, Data, Page, PageQuery};
use serde::Serialize;
use serde_json::json;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::invite::{ensure_pending_in_scope, invite_into, Existing, InviteUser, Invited};
use crate::OrgState;

/// Xem danh sách người dùng của pháp nhân.
pub const USERS_READ: Permission = Permission::new("org.users.read", &[Role::Manager]);
/// Mời người dùng và thu hồi quyền.
pub const USERS_MANAGE: Permission = Permission::new("org.users.manage", &[Role::Manager]);

/// Quyền của phần quản lý tổ chức, cho danh mục quyền.
pub static PERMISSIONS: [kaori_auth::PermissionDoc; 2] = [
    kaori_auth::PermissionDoc::new(USERS_READ, "Xem người dùng của pháp nhân"),
    kaori_auth::PermissionDoc::new(USERS_MANAGE, "Mời người dùng và thu hồi quyền"),
];

/// Route `/org/*` kèm đặc tả, chưa gắn state.
pub fn api() -> OpenApiRouter<OrgState> {
    OpenApiRouter::new()
        .routes(routes!(list_users))
        .routes(routes!(invite))
        .routes(routes!(resend_invitation))
        .routes(routes!(revoke))
}

/// Quản người dùng của một pháp nhân cần quyền ở CẢ pháp nhân: người quản lý
/// chỉ được giao một chi nhánh hay phòng ban không được mời hay thu hồi người
/// có phạm vi rộng hơn mình.
fn require_whole_enterprise(auth: &Auth, ent: Uuid, permission: &Permission) -> Result<(), Problem> {
    auth.require_in(ent, permission)?;
    match auth.grant_in(ent) {
        Some(g) if g.branch_id.is_none() && g.department_id.is_none() => Ok(()),
        _ => Err(Problem::forbidden(
            "ORG.SCOPE_LIMITED",
            "Quyền của bạn giới hạn ở một chi nhánh hoặc phòng ban; quản lý người dùng cần quyền ở cả pháp nhân.",
        )),
    }
}

/// Các pháp nhân người gọi quản lý đầy đủ: vai MANAGER, không giới hạn chi
/// nhánh hay phòng ban (D26).
fn full_scope(auth: &Auth) -> Vec<Uuid> {
    auth.identity()
        .grants
        .iter()
        .filter(|g| USERS_MANAGE.allows(g.role) && g.branch_id.is_none() && g.department_id.is_none())
        .map(|g| g.enterprise_id)
        .collect()
}

/// Trạng thái tài khoản (ràng buộc CHECK của bảng `users`). Chỉ để mô tả.
#[derive(utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum UserStatus {
    Invited,
    Active,
    Disabled,
    Withdrawn,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = OrgUser)]
struct UserRow {
    id: Uuid,
    email: String,
    display_name: String,
    #[schema(value_type = UserStatus)]
    status: String,
    #[schema(value_type = Role)]
    role: String,
    branch_id: Option<Uuid>,
    department_id: Option<Uuid>,
}

/// Người có quyền ở pháp nhân đang làm việc (`org.users.read`).
#[utoipa::path(
    get,
    path = "/org/users",
    operation_id = "org_list_users",
    tag = "org",
    params(PageQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Paged<UserRow>)),
)]
async fn list_users(State(state): State<OrgState>, auth: Auth, ApiQuery(q): ApiQuery<PageQuery>) -> ApiResult<Data> {
    require_whole_enterprise(&auth, auth.enterprise_id(), &USERS_READ)?;
    let after: Option<(String, Uuid)> = q.after()?;
    let (after_name, after_id) = after.unzip();
    let mut tx = state.db.tenant(auth.tenant()).await?;
    let rows: Vec<UserRow> = sqlx::query_as(
        "SELECT u.id, u.email, u.display_name, u.status, g.role, g.branch_id, g.department_id \
           FROM user_enterprise_grants g JOIN users u ON u.id = g.user_id \
          WHERE g.enterprise_id = $1 AND g.revoked_at IS NULL \
            AND ($2::text IS NULL OR (u.display_name, u.id) > ($2, $3)) \
          ORDER BY u.display_name, u.id LIMIT $4",
    )
    .bind(auth.enterprise_id())
    .bind(after_name)
    .bind(after_id)
    .bind(q.fetch())
    .fetch_all(tx.conn())
    .await
    .map_err(map_error)?;
    tx.rollback().await?;
    Ok(Page::new(rows, &q, |r| (r.display_name.clone(), r.id))?.into_data())
}

/// Mời người vào một pháp nhân trong phạm vi của mình (`org.users.manage` ở cả pháp nhân đích).
#[utoipa::path(
    post,
    path = "/org/invitations",
    operation_id = "org_invite_user",
    tag = "org",
    request_body = InviteUser,
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<Invited>)),
)]
async fn invite(
    State(state): State<OrgState>,
    Client(client): Client,
    auth: Auth,
    ApiJson(b): ApiJson<InviteUser>,
) -> ApiResult<Data> {
    let ent = b.enterprise_id.unwrap_or_else(|| auth.enterprise_id());
    require_whole_enterprise(&auth, ent, &USERS_MANAGE)?;
    let mut tx = state.db.tenant(auth.tenant()).await?;
    let out = invite_into(
        tx.conn(),
        auth.workspace_id(),
        ent,
        &b,
        Actor::User(auth.user_id()),
        // Không bao giờ trao token của một tài khoản đang chờ có sẵn cho quản lý.
        Existing::GrantMore {
            full_scope: &full_scope(&auth),
        },
        client.request_id.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok(created(out).no_replay())
}

// D26: token kích hoạt mọi quyền của tài khoản, nên chỉ người quản lý đầy đủ
// ở MỌI pháp nhân mà tài khoản có quyền mới được cầm token mới. Tài khoản còn
// lời mời của nhân viên Kaori thì nhân viên phát lại (D21).
/// Phát lại lời mời cho người chưa nhận; token cũ hết hiệu lực (quản lý có quyền ở cả mọi pháp nhân của người đó).
#[utoipa::path(
    post,
    path = "/org/users/{user}/invitation",
    operation_id = "org_resend_invitation",
    tag = "org",
    params(("user" = Uuid, Path, description = "Mã người dùng")),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<IssuedToken>)),
)]
async fn resend_invitation(
    State(state): State<OrgState>,
    Client(client): Client,
    auth: Auth,
    ApiPath(user): ApiPath<Uuid>,
) -> ApiResult<Data> {
    require_whole_enterprise(&auth, auth.enterprise_id(), &USERS_MANAGE)?;
    let scope = full_scope(&auth);
    let mut tx = state.db.tenant(auth.tenant()).await?;
    let locked = managers::lock_for_user(tx.conn(), user, UserGrants::All)
        .await?
        .ok_or_else(kaori_db::retry_conflict)?;
    let not_found = || Problem::not_found("USER.NOT_FOUND", "Không tìm thấy người dùng này.");
    // RLS: chỉ thấy người cùng workspace, và grant ở pháp nhân trong phạm vi.
    let status: Option<String> = sqlx::query_scalar("SELECT status FROM users WHERE id = $1")
        .bind(user)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
    let status = status.ok_or_else(not_found)?;
    if locked.is_empty() {
        return Err(not_found().into());
    }
    if status != "invited" {
        return Err(Problem::conflict(
            "USER.ALREADY_ACTIVE",
            "Tài khoản không còn chờ nhận lời mời. Quên mật khẩu thì liên hệ bộ phận hỗ trợ.",
        )
        .into());
    }
    ensure_pending_in_scope(tx.conn(), user, &scope).await?;
    let token = invitation::issue(
        tx.conn(),
        SubjectKind::User,
        user,
        Some(auth.workspace_id()),
        Purpose::Invite,
        Actor::User(auth.user_id()),
    )
    .await?;
    for (ent, _) in &locked {
        audit::record(
            tx.conn(),
            &auth
                .audit("org.invitation_resend", Outcome::Success)
                .enterprise(Some(*ent))
                .target("user", user)
                .request(client.request_id.as_deref()),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(data(token).no_replay())
}

// Người quản lý đầy đủ cuối cùng còn DÙNG ĐƯỢC (tài khoản đang hoạt động,
// không giới hạn chi nhánh hay phòng ban) không bị thu hồi: doanh nghiệp luôn
// cần ít nhất một người quản được người dùng.
/// Thu hồi quyền của một người ở một pháp nhân. Không thu hồi được người quản lý cuối cùng.
#[utoipa::path(
    delete,
    path = "/org/users/{user}/grants/{enterprise}",
    operation_id = "org_revoke_grant",
    tag = "org",
    params(("user" = Uuid, Path, description = "Mã người dùng"), ("enterprise" = Uuid, Path, description = "Mã pháp nhân")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
async fn revoke(
    State(state): State<OrgState>,
    auth: Auth,
    ApiPath((user, ent)): ApiPath<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    require_whole_enterprise(&auth, ent, &USERS_MANAGE)?;
    let mut tx = state.db.tenant(auth.tenant()).await?;
    // Khoá pháp nhân rồi mọi quyền MANAGER còn hiệu lực (cùng một cách khoá với
    // mời, nhận lời mời, đổi vai): hai người quản lý thu hồi lẫn nhau cùng lúc
    // thì một người phải chờ và thấy mình là người cuối.
    let managers = managers::lock_managers(tx.conn(), ent)
        .await?
        .ok_or_else(|| Problem::not_found("ENTERPRISE.NOT_FOUND", "Không tìm thấy pháp nhân này."))?;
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
    if managers.is_full_active(user) && !managers.full_active_other_than(user) {
        return Err(Problem::conflict(
            "ORG.LAST_MANAGER",
            "Đây là người quản lý cuối cùng có quyền ở cả pháp nhân. Mời một người quản lý khác (không giới hạn chi nhánh) và chờ họ nhận lời mời trước.",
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
        &auth
            .audit("org.grant_revoke", Outcome::Success)
            .enterprise(Some(ent))
            .target("user", user)
            .details(json!({ "role": role })),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
