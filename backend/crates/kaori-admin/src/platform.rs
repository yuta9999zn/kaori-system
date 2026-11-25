//! Route `/platform/*` cho nhân viên Kaori (`PlatformAuth`: mọi vai đã qua MFA, D9).
//!
//! Mọi handler chạm dữ liệu một workspace PHẢI gọi `ensure_workspace` (hoặc
//! `enterprise_workspace`) trước: D9 được giữ bằng quy ước này cộng kiểm thử
//! `d9_*`, chưa bằng RLS. Thêm route mới thì thêm cả ca kiểm thử D9 cho nó.
//!
//! | Route | Vai | Việc |
//! |---|---|---|
//! | `POST /platform/workspaces` | SUPER_ADMIN, ADMIN | tạo workspace (ADMIN tự được gán vào) |
//! | `GET /platform/workspaces` | mọi vai | workspace mình thấy |
//! | `POST /platform/workspaces/{ws}/enterprises` | SUPER_ADMIN, ADMIN | tạo pháp nhân kèm trụ sở |
//! | `GET /platform/workspaces/{ws}/enterprises` | mọi vai | pháp nhân của workspace |
//! | `POST /platform/enterprises/{ent}/branches` | SUPER_ADMIN, ADMIN | thêm chi nhánh |
//! | `POST /platform/enterprises/{ent}/departments` | SUPER_ADMIN, ADMIN | thêm phòng ban |
//! | `POST /platform/workspaces/{ws}/invitations` | SUPER_ADMIN, ADMIN, CSM | mời người dùng (người quản lý đầu tiên) |
//! | `POST /platform/users/{user}/password-reset` | SUPER_ADMIN, ADMIN, SUPPORT | phát token đặt lại mật khẩu (chỉ tài khoản đã bật MFA, D10) |
//! | `POST /platform/users/{user}/invitation` | SUPER_ADMIN, ADMIN, CSM | phát lại lời mời cho người chưa nhận |
//! | `POST /platform/admins/invitations` | SUPER_ADMIN | mời nhân viên Kaori |
//! | `POST /platform/admins/{admin}/invitation` | SUPER_ADMIN | phát lại lời mời cho nhân viên chưa nhận |
//! | `POST /platform/admins/{admin}/workspaces` | SUPER_ADMIN | gán nhân viên vào workspace |
//! | `DELETE /platform/admins/{admin}/workspaces/{ws}` | SUPER_ADMIN | bỏ gán |
//! | `POST /platform/policies/versions` | SUPER_ADMIN | phát hành một hoặc nhiều phiên bản chính sách cùng lúc |
//!
//! D9: chỉ `SUPER_ADMIN` thấy mọi workspace. Vai khác chạm workspace không
//! được gán thì nhận `WORKSPACE.NOT_FOUND`, như thể nó không tồn tại.

use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use kaori_auth::crypto::sha256_hex;
use kaori_auth::invitation::{self, IssuedToken, Purpose};
use kaori_auth::managers::{self, UserGrants};
use kaori_auth::{Client, PlatformAuth, PlatformRole, Role, SubjectKind};
use kaori_core::Problem;
use kaori_db::audit::{self, Actor, AuditEntry, Outcome};
use kaori_db::{map_error, AdminTx};
use kaori_http::openapi::{Envelope, Paged};
use kaori_http::{created, data, ApiJson, ApiPath, ApiQuery, ApiResult, Data, Page, PageQuery};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::invite::{
    audit_across_workspace, display_name, first_manager_only, invite_into, normalize_email, Existing, InviteUser,
    Invited,
};
use crate::AdminState;

use PlatformRole::{Admin, Csm, SuperAdmin, Support};

/// Route `/platform/*` kèm đặc tả, chưa gắn state.
pub fn api() -> OpenApiRouter<AdminState> {
    OpenApiRouter::new()
        .routes(routes!(create_workspace, list_workspaces))
        .routes(routes!(create_enterprise, list_enterprises))
        .routes(routes!(create_branch))
        .routes(routes!(create_department))
        .routes(routes!(invite_user))
        .routes(routes!(reset_password))
        .routes(routes!(resend_user_invitation))
        .routes(routes!(resend_admin_invitation))
        .routes(routes!(invite_admin))
        .routes(routes!(assign_workspace))
        .routes(routes!(unassign_workspace))
        .routes(routes!(publish_policies))
}

fn actor(pa: &PlatformAuth) -> Actor {
    Actor::PlatformAdmin(pa.admin_id())
}

fn ws_not_found() -> Problem {
    Problem::not_found("WORKSPACE.NOT_FOUND", "Không tìm thấy workspace này.")
}

/// D9: SUPER_ADMIN thấy mọi workspace; vai khác chỉ workspace được gán.
async fn ensure_workspace(conn: &mut PgConnection, pa: &PlatformAuth, ws: Uuid) -> Result<(), Problem> {
    let ok: bool = if pa.role() == SuperAdmin {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM workspaces WHERE id = $1)")
            .bind(ws)
            .fetch_one(conn)
            .await
    } else {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM platform_admin_workspaces WHERE admin_id = $1 AND workspace_id = $2)",
        )
        .bind(pa.admin_id())
        .bind(ws)
        .fetch_one(conn)
        .await
    }
    .map_err(map_error)?;
    if ok {
        Ok(())
    } else {
        Err(ws_not_found())
    }
}

/// Workspace của một pháp nhân, sau khi kiểm nhân viên được thấy nó.
async fn enterprise_workspace(conn: &mut PgConnection, pa: &PlatformAuth, ent: Uuid) -> Result<Uuid, Problem> {
    let ws: Option<Uuid> = sqlx::query_scalar("SELECT workspace_id FROM enterprises WHERE id = $1")
        .bind(ent)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_error)?;
    let not_found = || Problem::not_found("ENTERPRISE.NOT_FOUND", "Không tìm thấy pháp nhân này.");
    let ws = ws.ok_or_else(not_found)?;
    ensure_workspace(conn, pa, ws).await.map_err(|_| not_found())?;
    Ok(ws)
}

async fn tx(state: &AdminState, reason: &'static str) -> Result<AdminTx, Problem> {
    state.db.admin(&state.grant, reason).await
}

// ---------------------------------------------------------------- workspace

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct NewWorkspace {
    name: String,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = Workspace)]
struct WorkspaceRow {
    id: Uuid,
    name: String,
    status: String,
    created_at: DateTime<Utc>,
}

/// Tạo workspace (SUPER_ADMIN, ADMIN; ADMIN tự được gán vào).
#[utoipa::path(
    post,
    path = "/platform/workspaces",
    tag = "platform",
    request_body = NewWorkspace,
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<WorkspaceRow>)),
)]
async fn create_workspace(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiJson(b): ApiJson<NewWorkspace>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin, Admin])?;
    let mut tx = tx(&state, "platform.workspace_create").await?;
    let row: WorkspaceRow =
        sqlx::query_as("INSERT INTO workspaces (id, name) VALUES ($1, $2) RETURNING id, name, status, created_at")
            .bind(Uuid::now_v7())
            .bind(b.name.trim())
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
    if pa.role() != SuperAdmin {
        sqlx::query("INSERT INTO platform_admin_workspaces (admin_id, workspace_id, granted_by) VALUES ($1, $2, $1)")
            .bind(pa.admin_id())
            .bind(row.id)
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
    }
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.workspace_create", Outcome::Success)
            .workspace(Some(row.id))
            .target("workspace", row.id)
            .request(client.request_id.as_deref()),
    )
    .await?;
    tx.commit().await?;
    Ok(created(row))
}

/// Khoá phân trang theo thời điểm tạo rồi mã: thứ tự ổn định kể cả khi trùng thời điểm.
type CreatedKey = (DateTime<Utc>, Uuid);

/// Workspace nhân viên này được giao; SUPER_ADMIN thấy mọi workspace.
#[utoipa::path(
    get,
    path = "/platform/workspaces",
    tag = "platform",
    params(PageQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Paged<WorkspaceRow>)),
)]
async fn list_workspaces(
    State(state): State<AdminState>,
    pa: PlatformAuth,
    ApiQuery(q): ApiQuery<PageQuery>,
) -> ApiResult<Data> {
    let after: Option<CreatedKey> = q.after()?;
    let (after_at, after_id) = after.unzip();
    let mut tx = tx(&state, "platform.workspace_list").await?;
    // SUPER_ADMIN thấy mọi workspace; vai khác chỉ workspace được gán (D9).
    let rows: Vec<WorkspaceRow> = sqlx::query_as(
        "SELECT w.id, w.name, w.status, w.created_at FROM workspaces w \
          WHERE ($1 OR EXISTS (SELECT 1 FROM platform_admin_workspaces p WHERE p.workspace_id = w.id AND p.admin_id = $2)) \
            AND ($3::timestamptz IS NULL OR (w.created_at, w.id) > ($3, $4)) \
          ORDER BY w.created_at, w.id LIMIT $5",
    )
    .bind(pa.role() == SuperAdmin)
    .bind(pa.admin_id())
    .bind(after_at)
    .bind(after_id)
    .bind(q.fetch())
    .fetch_all(tx.conn())
    .await
    .map_err(map_error)?;
    tx.rollback().await?;
    Ok(Page::new(rows, &q, |r| (r.created_at, r.id))?.into_data())
}

// ---------------------------------------------------------------- pháp nhân, chi nhánh, phòng ban

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct NewEnterprise {
    legal_name: String,
    #[serde(default)]
    short_name: Option<String>,
    #[serde(default)]
    tax_code: Option<String>,
    country_code: String,
    base_currency: String,
    #[serde(default)]
    locale: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    parent_enterprise_id: Option<Uuid>,
    /// Trụ sở được tạo cùng pháp nhân; bỏ trống thì dùng mã `HQ`, tên "Trụ sở chính".
    #[serde(default)]
    headquarters: Option<NewBranch>,
}

#[derive(Deserialize, Default, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct NewBranch {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    country_code: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    locale: Option<String>,
}

/// Chi nhánh mới.
#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct NewBranchBody {
    code: String,
    name: String,
    /// Bỏ trống: theo pháp nhân.
    #[serde(default)]
    country_code: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    locale: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct CreatedEnterprise {
    id: Uuid,
    headquarters_branch_id: Uuid,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = Enterprise)]
struct EnterpriseRow {
    id: Uuid,
    parent_enterprise_id: Option<Uuid>,
    legal_name: String,
    country_code: String,
    base_currency: String,
    timezone: String,
    status: String,
    created_at: DateTime<Utc>,
}

async fn insert_branch(
    conn: &mut PgConnection,
    ent: Uuid,
    b: &NewBranch,
    hq: bool,
    defaults: (&str, &str, &str),
) -> Result<Uuid, Problem> {
    let id = Uuid::now_v7();
    let code = b.code.as_deref().unwrap_or(if hq { "HQ" } else { "" });
    let name = b.name.as_deref().unwrap_or(if hq { "Trụ sở chính" } else { "" });
    sqlx::query(
        "INSERT INTO branches (id, enterprise_id, code, name, is_headquarters, country_code, timezone, locale) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(ent)
    .bind(code)
    .bind(name)
    .bind(hq)
    .bind(b.country_code.as_deref().unwrap_or(defaults.0).to_uppercase())
    .bind(b.timezone.as_deref().unwrap_or(defaults.1))
    .bind(b.locale.as_deref().unwrap_or(defaults.2))
    .execute(conn)
    .await
    .map_err(map_error)?;
    Ok(id)
}

/// Tạo pháp nhân kèm trụ sở (SUPER_ADMIN, ADMIN).
#[utoipa::path(
    post,
    path = "/platform/workspaces/{ws}/enterprises",
    tag = "platform",
    request_body = NewEnterprise,
    params(("ws" = Uuid, Path, description = "Mã workspace")),
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<CreatedEnterprise>)),
)]
async fn create_enterprise(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(ws): ApiPath<Uuid>,
    ApiJson(b): ApiJson<NewEnterprise>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin, Admin])?;
    let mut tx = tx(&state, "platform.enterprise_create").await?;
    ensure_workspace(tx.conn(), &pa, ws).await?;
    if let Some(parent) = b.parent_enterprise_id {
        let ok: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM enterprises WHERE id = $1 AND workspace_id = $2)")
                .bind(parent)
                .bind(ws)
                .fetch_one(tx.conn())
                .await
                .map_err(map_error)?;
        if !ok {
            return Err(
                Problem::validation("ENTERPRISE.PARENT_INVALID", "Pháp nhân mẹ phải thuộc cùng workspace.").into(),
            );
        }
    }
    let id = Uuid::now_v7();
    let country = b.country_code.trim().to_uppercase();
    let locale = b.locale.clone().unwrap_or_else(|| "vi-VN".into());
    let timezone = b.timezone.clone().unwrap_or_else(|| "Asia/Ho_Chi_Minh".into());
    sqlx::query(
        "INSERT INTO enterprises (id, workspace_id, parent_enterprise_id, legal_name, short_name, tax_code, \
                                  country_code, base_currency, locale, timezone) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(id)
    .bind(ws)
    .bind(b.parent_enterprise_id)
    .bind(b.legal_name.trim())
    .bind(b.short_name.as_deref())
    .bind(b.tax_code.as_deref())
    .bind(&country)
    .bind(b.base_currency.trim().to_uppercase())
    .bind(&locale)
    .bind(&timezone)
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    let hq = b.headquarters.unwrap_or_default();
    let hq_id = insert_branch(tx.conn(), id, &hq, true, (&country, &timezone, &locale)).await?;
    // D27: một dòng cho mỗi pháp nhân của workspace, để quản lý hiện có của
    // khách thấy nhân viên Kaori vừa thêm pháp nhân (có thể kèm người quản lý đầu tiên).
    audit_across_workspace(
        tx.conn(),
        ws,
        &AuditEntry::new(actor(&pa), "platform.enterprise_create", Outcome::Success)
            .workspace(Some(ws))
            .target("enterprise", id)
            .request(client.request_id.as_deref())
            .details(json!({ "country_code": country, "parent": b.parent_enterprise_id })),
    )
    .await?;
    tx.commit().await?;
    Ok(created(CreatedEnterprise {
        id,
        headquarters_branch_id: hq_id,
    }))
}

/// Pháp nhân của một workspace.
#[utoipa::path(
    get,
    path = "/platform/workspaces/{ws}/enterprises",
    tag = "platform",
    params(("ws" = Uuid, Path, description = "Mã workspace"), PageQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Paged<EnterpriseRow>)),
)]
async fn list_enterprises(
    State(state): State<AdminState>,
    pa: PlatformAuth,
    ApiPath(ws): ApiPath<Uuid>,
    ApiQuery(q): ApiQuery<PageQuery>,
) -> ApiResult<Data> {
    let after: Option<CreatedKey> = q.after()?;
    let (after_at, after_id) = after.unzip();
    let mut tx = tx(&state, "platform.enterprise_list").await?;
    ensure_workspace(tx.conn(), &pa, ws).await?;
    let rows: Vec<EnterpriseRow> = sqlx::query_as(
        "SELECT id, parent_enterprise_id, legal_name, country_code, base_currency, timezone, status, created_at \
           FROM enterprises WHERE workspace_id = $1 \
            AND ($2::timestamptz IS NULL OR (created_at, id) > ($2, $3)) \
          ORDER BY created_at, id LIMIT $4",
    )
    .bind(ws)
    .bind(after_at)
    .bind(after_id)
    .bind(q.fetch())
    .fetch_all(tx.conn())
    .await
    .map_err(map_error)?;
    // Nhân viên Kaori đọc dữ liệu của khách: để lại dấu vết.
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.enterprise_list", Outcome::Success).workspace(Some(ws)),
    )
    .await?;
    tx.commit().await?;
    Ok(Page::new(rows, &q, |r| (r.created_at, r.id))?.into_data())
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = CreatedId)]
struct Created {
    id: Uuid,
}

/// Thêm chi nhánh (SUPER_ADMIN, ADMIN).
#[utoipa::path(
    post,
    path = "/platform/enterprises/{ent}/branches",
    tag = "platform",
    request_body = NewBranchBody,
    params(("ent" = Uuid, Path, description = "Mã pháp nhân")),
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<Created>)),
)]
async fn create_branch(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(ent): ApiPath<Uuid>,
    ApiJson(b): ApiJson<NewBranchBody>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin, Admin])?;
    if b.code.trim().is_empty() || b.name.trim().is_empty() {
        return Err(Problem::validation("ORG.BRANCH_INVALID", "Chi nhánh cần mã và tên.").into());
    }
    let b = NewBranch {
        code: Some(b.code),
        name: Some(b.name),
        country_code: b.country_code,
        timezone: b.timezone,
        locale: b.locale,
    };
    let mut tx = tx(&state, "platform.branch_create").await?;
    let ws = enterprise_workspace(tx.conn(), &pa, ent).await?;
    let (country, tz, locale): (String, String, String) =
        sqlx::query_as("SELECT country_code, timezone, locale FROM enterprises WHERE id = $1")
            .bind(ent)
            .fetch_one(tx.conn())
            .await
            .map_err(map_error)?;
    let id = insert_branch(tx.conn(), ent, &b, false, (&country, &tz, &locale)).await?;
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.branch_create", Outcome::Success)
            .workspace(Some(ws))
            .enterprise(Some(ent))
            .target("branch", id)
            .request(client.request_id.as_deref()),
    )
    .await?;
    tx.commit().await?;
    Ok(created(Created { id }))
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct NewDepartment {
    code: String,
    name: String,
    #[serde(default)]
    branch_id: Option<Uuid>,
    #[serde(default)]
    parent_department_id: Option<Uuid>,
}

/// Thêm phòng ban (SUPER_ADMIN, ADMIN).
#[utoipa::path(
    post,
    path = "/platform/enterprises/{ent}/departments",
    tag = "platform",
    request_body = NewDepartment,
    params(("ent" = Uuid, Path, description = "Mã pháp nhân")),
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<Created>)),
)]
async fn create_department(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(ent): ApiPath<Uuid>,
    ApiJson(b): ApiJson<NewDepartment>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin, Admin])?;
    let mut tx = tx(&state, "platform.department_create").await?;
    let ws = enterprise_workspace(tx.conn(), &pa, ent).await?;
    let ok: bool = sqlx::query_scalar(
        "SELECT ($1::uuid IS NULL OR EXISTS (SELECT 1 FROM branches WHERE id = $1 AND enterprise_id = $3)) \
            AND ($2::uuid IS NULL OR EXISTS (SELECT 1 FROM departments WHERE id = $2 AND enterprise_id = $3))",
    )
    .bind(b.branch_id)
    .bind(b.parent_department_id)
    .bind(ent)
    .fetch_one(tx.conn())
    .await
    .map_err(map_error)?;
    if !ok {
        return Err(Problem::validation(
            "ORG.DEPARTMENT_INVALID",
            "Chi nhánh hoặc phòng ban cha không thuộc pháp nhân này.",
        )
        .into());
    }
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO departments (id, enterprise_id, branch_id, parent_department_id, code, name) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(ent)
    .bind(b.branch_id)
    .bind(b.parent_department_id)
    .bind(b.code.trim())
    .bind(b.name.trim())
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.department_create", Outcome::Success)
            .workspace(Some(ws))
            .enterprise(Some(ent))
            .target("department", id)
            .request(client.request_id.as_deref()),
    )
    .await?;
    tx.commit().await?;
    Ok(created(Created { id }))
}

// ---------------------------------------------------------------- người dùng

/// Người quản lý đầu tiên của một pháp nhân. Quyền luôn ở cả pháp nhân: không
/// có chi nhánh hay phòng ban (D21).
#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct InviteToEnterprise {
    email: String,
    display_name: String,
    /// Chỉ nhận `MANAGER`.
    role: Role,
    enterprise_id: Uuid,
}

// D21: chỉ khi pháp nhân chưa có người quản lý đang hoạt động (kể cả quản lý
// chi nhánh). Lời mời người quản lý đầu tiên đang chờ khác của pháp nhân bị
// thay. Email đã có: tài khoản đang hoạt động chỉ được cấp quyền, không token
// (D22); tài khoản đang chờ thì từ chối.
/// Mời người quản lý đầu tiên của một pháp nhân (SUPER_ADMIN, ADMIN, CSM). Sau đó người quản lý của doanh nghiệp mời thêm người.
#[utoipa::path(
    post,
    path = "/platform/workspaces/{ws}/invitations",
    tag = "platform",
    request_body = InviteToEnterprise,
    params(("ws" = Uuid, Path, description = "Mã workspace")),
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<Invited>)),
)]
async fn invite_user(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(ws): ApiPath<Uuid>,
    ApiJson(b): ApiJson<InviteToEnterprise>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin, Admin, Csm])?;
    let ent = b.enterprise_id;
    let b = InviteUser {
        email: b.email,
        display_name: b.display_name,
        role: b.role,
        enterprise_id: Some(ent),
        branch_id: None,
        department_id: None,
    };
    let mut tx = tx(&state, "platform.user_invite").await?;
    ensure_workspace(tx.conn(), &pa, ws).await?;
    let out = invite_into(
        tx.conn(),
        ws,
        ent,
        &b,
        actor(&pa),
        Existing::StaffFirstManager,
        client.request_id.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok(created(out).no_replay())
}

/// Phát token đặt lại mật khẩu cho tài khoản đã bật MFA (SUPER_ADMIN, ADMIN, SUPPORT).
#[utoipa::path(
    post,
    path = "/platform/users/{user}/password-reset",
    tag = "platform",
    params(("user" = Uuid, Path, description = "Mã người dùng")),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<IssuedToken>)),
)]
async fn reset_password(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(user): ApiPath<Uuid>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin, Admin, Support])?;
    let mut tx = tx(&state, "platform.password_reset").await?;
    let found: Option<(Uuid, String, bool)> =
        sqlx::query_as("SELECT workspace_id, status, mfa_secret_enc IS NOT NULL FROM users WHERE id = $1")
            .bind(user)
            .fetch_optional(tx.conn())
            .await
            .map_err(map_error)?;
    let not_found = || Problem::not_found("USER.NOT_FOUND", "Không tìm thấy người dùng này.");
    let (ws, status, has_mfa) = found.ok_or_else(not_found)?;
    ensure_workspace(tx.conn(), &pa, ws).await.map_err(|_| not_found())?;
    // D10: nhân viên Kaori cầm token đặt lại mật khẩu. Chỉ phát khi tài khoản
    // đã bật MFA: người cầm token vẫn cần mã trên điện thoại của chủ tài khoản,
    // nên không đăng nhập được dưới tên khách.
    if status == "active" && !has_mfa {
        return Err(Problem::conflict(
            "USER.MFA_REQUIRED_FOR_RESET",
            "Tài khoản chưa bật MFA nên nhân viên Kaori không đặt lại mật khẩu được. Chờ kênh gửi thư, hoặc người quản lý của doanh nghiệp hỗ trợ trực tiếp.",
        )
        .into());
    }
    if status != "active" {
        return Err(Problem::conflict(
            "USER.NOT_ACTIVE",
            "Chỉ đặt lại mật khẩu cho tài khoản đang hoạt động. Tài khoản chưa nhận lời mời thì phát lại lời mời (POST /platform/users/{id}/invitation).",
        )
        .into());
    }
    let token = invitation::issue(tx.conn(), SubjectKind::User, user, Some(ws), Purpose::Reset, actor(&pa)).await?;
    audit_for_user_enterprises(
        tx.conn(),
        &pa,
        user,
        ws,
        "platform.password_reset",
        client.request_id.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok(data(token).no_replay())
}

/// D21 cho việc phát lại lời mời: khoá các pháp nhân của tài khoản (id tăng
/// dần), rồi dòng người dùng, rồi đọc lại quyền dưới khoá. Tài khoản phải còn
/// chờ, và mọi quyền còn hiệu lực phải là MANAGER đầy đủ do nhân viên Kaori
/// cấp, ở pháp nhân chưa có người quản lý đang hoạt động.
async fn ensure_pending_first_manager(conn: &mut PgConnection, user: Uuid) -> Result<(), Problem> {
    let locked = managers::lock_for_user(&mut *conn, user, UserGrants::All)
        .await?
        .ok_or_else(first_manager_only)?;
    if locked.is_empty() || locked.iter().any(|(_, m)| m.any_active()) {
        return Err(first_manager_only());
    }
    let status: Option<String> = sqlx::query_scalar("SELECT status FROM users WHERE id = $1")
        .bind(user)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_error)?;
    if status.as_deref() != Some("invited") {
        return Err(first_manager_only());
    }
    // Mỗi grant còn hiệu lực đều là MANAGER đầy đủ do nhân viên cấp. Dòng grant
    // đã bị khoá ở `lock_for_user` (qua các grant MANAGER) hoặc thuộc tài khoản
    // đã khoá, nên quản lý doanh nghiệp không chen thêm được lúc này.
    let pure: bool = sqlx::query_scalar(
        "SELECT NOT EXISTS (SELECT 1 FROM user_enterprise_grants g \
                              WHERE g.user_id = $1 AND g.revoked_at IS NULL \
                                AND NOT (g.role = 'MANAGER' AND g.branch_id IS NULL AND g.department_id IS NULL \
                                         AND EXISTS (SELECT 1 FROM platform_admins a WHERE a.id = g.granted_by)))",
    )
    .bind(user)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_error)?;
    if !pure {
        return Err(first_manager_only());
    }
    Ok(())
}

/// Ghi một dòng nhật ký cho MỖI pháp nhân người dùng có quyền: quản lý của
/// doanh nghiệp đọc được việc nhân viên Kaori đã làm với người của mình
/// (nhật ký lọc theo pháp nhân).
async fn audit_for_user_enterprises(
    conn: &mut PgConnection,
    pa: &PlatformAuth,
    user: Uuid,
    ws: Uuid,
    action: &'static str,
    request_id: Option<&str>,
) -> Result<(), Problem> {
    let ents: Vec<Uuid> = sqlx::query_scalar(
        "SELECT enterprise_id FROM user_enterprise_grants WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_error)?;
    let targets: Vec<Option<Uuid>> = if ents.is_empty() {
        vec![None]
    } else {
        ents.into_iter().map(Some).collect()
    };
    for ent in targets {
        audit::record(
            &mut *conn,
            &AuditEntry::new(actor(pa), action, Outcome::Success)
                .workspace(Some(ws))
                .enterprise(ent)
                .target("user", user)
                .request(request_id),
        )
        .await?;
    }
    Ok(())
}

// Dùng khi lời mời cũ hết hạn hoặc thất lạc; lời mời cũ hết hiệu lực ngay.
// D21: chỉ cho người quản lý đầu tiên còn chờ — mọi quyền của tài khoản là
// MANAGER đầy đủ do nhân viên cấp, và các pháp nhân đó vẫn chưa có người quản lý.
/// Phát lại lời mời người quản lý đầu tiên còn chờ; token cũ hết hiệu lực (SUPER_ADMIN, ADMIN, CSM).
#[utoipa::path(
    post,
    path = "/platform/users/{user}/invitation",
    tag = "platform",
    params(("user" = Uuid, Path, description = "Mã người dùng")),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<IssuedToken>)),
)]
async fn resend_user_invitation(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(user): ApiPath<Uuid>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin, Admin, Csm])?;
    let mut tx = tx(&state, "platform.invitation_resend").await?;
    let found: Option<(Uuid, String)> = sqlx::query_as("SELECT workspace_id, status FROM users WHERE id = $1")
        .bind(user)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
    let not_found = || Problem::not_found("USER.NOT_FOUND", "Không tìm thấy người dùng này.");
    let (ws, status) = found.ok_or_else(not_found)?;
    ensure_workspace(tx.conn(), &pa, ws).await.map_err(|_| not_found())?;
    if status != "invited" {
        return Err(Problem::conflict(
            "USER.ALREADY_ACTIVE",
            "Tài khoản đã nhận lời mời. Quên mật khẩu thì dùng đặt lại mật khẩu.",
        )
        .into());
    }
    ensure_pending_first_manager(tx.conn(), user).await?;
    let token = invitation::issue(
        tx.conn(),
        SubjectKind::User,
        user,
        Some(ws),
        Purpose::Invite,
        actor(&pa),
    )
    .await?;
    // D27: phát lại lời mời người quản lý đầu tiên là cho pháp nhân người quản
    // lý đầu tiên thêm một lần, nên ghi cho mọi pháp nhân của workspace.
    audit_across_workspace(
        tx.conn(),
        ws,
        &AuditEntry::new(actor(&pa), "platform.invitation_resend", Outcome::Success)
            .workspace(Some(ws))
            .target("user", user)
            .request(client.request_id.as_deref()),
    )
    .await?;
    tx.commit().await?;
    Ok(data(token).no_replay())
}

/// Phát lại lời mời cho nhân viên Kaori chưa nhận (SUPER_ADMIN).
#[utoipa::path(
    post,
    path = "/platform/admins/{admin}/invitation",
    tag = "platform",
    params(("admin" = Uuid, Path, description = "Mã nhân viên Kaori")),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<IssuedToken>)),
)]
async fn resend_admin_invitation(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(admin): ApiPath<Uuid>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin])?;
    let mut tx = tx(&state, "platform.admin_invitation_resend").await?;
    let status: Option<String> = sqlx::query_scalar("SELECT status FROM platform_admins WHERE id = $1")
        .bind(admin)
        .fetch_optional(tx.conn())
        .await
        .map_err(map_error)?;
    match status.as_deref() {
        None => {
            return Err(Problem::not_found("PLATFORM.ADMIN_NOT_FOUND", "Không tìm thấy nhân viên này.").into());
        }
        Some("invited") => {}
        Some(_) => {
            return Err(Problem::conflict("USER.ALREADY_ACTIVE", "Nhân viên này đã nhận lời mời.").into());
        }
    }
    let token = invitation::issue(
        tx.conn(),
        SubjectKind::PlatformAdmin,
        admin,
        None,
        Purpose::Invite,
        actor(&pa),
    )
    .await?;
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.admin_invitation_resend", Outcome::Success)
            .target("platform_admin", admin)
            .request(client.request_id.as_deref()),
    )
    .await?;
    tx.commit().await?;
    Ok(data(token).no_replay())
}

// ---------------------------------------------------------------- nhân viên Kaori

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct NewAdmin {
    email: String,
    display_name: String,
    role: PlatformRole,
    #[serde(default)]
    workspace_ids: Vec<Uuid>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct InvitedAdmin {
    admin_id: Uuid,
    invitation: IssuedToken,
}

/// Mời nhân viên Kaori, kèm workspace được gán (SUPER_ADMIN).
#[utoipa::path(
    post,
    path = "/platform/admins/invitations",
    tag = "platform",
    request_body = NewAdmin,
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<InvitedAdmin>)),
)]
async fn invite_admin(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiJson(b): ApiJson<NewAdmin>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin])?;
    let email = normalize_email(&b.email)?;
    let name = display_name(&b.display_name)?;
    let mut workspace_ids = b.workspace_ids.clone();
    workspace_ids.sort();
    workspace_ids.dedup();
    if b.role == SuperAdmin && !workspace_ids.is_empty() {
        return Err(Problem::validation(
            "PLATFORM.ASSIGNMENT_INVALID",
            "SUPER_ADMIN thấy mọi workspace; không gán workspace cho vai này.",
        )
        .into());
    }
    let mut tx = tx(&state, "platform.admin_invite").await?;
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO platform_admins (id, email, display_name, role, status) VALUES ($1, $2, $3, $4, 'invited')",
    )
    .bind(id)
    .bind(&email)
    .bind(&name)
    .bind(b.role.as_str())
    .execute(tx.conn())
    .await
    .map_err(map_error)?;
    for ws in &workspace_ids {
        ensure_workspace(tx.conn(), &pa, *ws).await?;
        sqlx::query("INSERT INTO platform_admin_workspaces (admin_id, workspace_id, granted_by) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(ws)
            .bind(pa.admin_id())
            .execute(tx.conn())
            .await
            .map_err(map_error)?;
    }
    let token = invitation::issue(
        tx.conn(),
        SubjectKind::PlatformAdmin,
        id,
        None,
        Purpose::Invite,
        actor(&pa),
    )
    .await?;
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.admin_invite", Outcome::Success)
            .target("platform_admin", id)
            .request(client.request_id.as_deref())
            .details(json!({ "role": b.role, "workspaces": workspace_ids })),
    )
    .await?;
    tx.commit().await?;
    Ok(created(InvitedAdmin {
        admin_id: id,
        invitation: token,
    })
    .no_replay())
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct Assign {
    workspace_id: Uuid,
}

/// Gán nhân viên vào một workspace (SUPER_ADMIN).
#[utoipa::path(
    post,
    path = "/platform/admins/{admin}/workspaces",
    tag = "platform",
    request_body = Assign,
    params(("admin" = Uuid, Path, description = "Mã nhân viên Kaori")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
async fn assign_workspace(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath(admin): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Assign>,
) -> ApiResult<StatusCode> {
    pa.require_role(&[SuperAdmin])?;
    let mut tx = tx(&state, "platform.admin_assign").await?;
    ensure_workspace(tx.conn(), &pa, b.workspace_id).await?;
    let n = sqlx::query(
        "INSERT INTO platform_admin_workspaces (admin_id, workspace_id, granted_by) \
         SELECT id, $2, $3 FROM platform_admins WHERE id = $1 \
         ON CONFLICT DO NOTHING",
    )
    .bind(admin)
    .bind(b.workspace_id)
    .bind(pa.admin_id())
    .execute(tx.conn())
    .await
    .map_err(map_error)?
    .rows_affected();
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM platform_admins WHERE id = $1)")
        .bind(admin)
        .fetch_one(tx.conn())
        .await
        .map_err(map_error)?;
    if !exists {
        return Err(Problem::not_found("PLATFORM.ADMIN_NOT_FOUND", "Không tìm thấy nhân viên này.").into());
    }
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.admin_assign", Outcome::Success)
            .workspace(Some(b.workspace_id))
            .target("platform_admin", admin)
            .request(client.request_id.as_deref())
            .details(json!({ "changed": n > 0 })),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Bỏ gán nhân viên khỏi một workspace (SUPER_ADMIN).
#[utoipa::path(
    delete,
    path = "/platform/admins/{admin}/workspaces/{ws}",
    tag = "platform",
    params(("admin" = Uuid, Path, description = "Mã nhân viên Kaori"), ("ws" = Uuid, Path, description = "Mã workspace")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xong")),
)]
async fn unassign_workspace(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiPath((admin, ws)): ApiPath<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    pa.require_role(&[SuperAdmin])?;
    let mut tx = tx(&state, "platform.admin_unassign").await?;
    let removed = sqlx::query("DELETE FROM platform_admin_workspaces WHERE admin_id = $1 AND workspace_id = $2")
        .bind(admin)
        .bind(ws)
        .execute(tx.conn())
        .await
        .map_err(map_error)?
        .rows_affected();
    if removed == 0 {
        return Err(Problem::not_found(
            "PLATFORM.ASSIGNMENT_NOT_FOUND",
            "Nhân viên này không được gán vào workspace này.",
        )
        .into());
    }
    audit::record(
        tx.conn(),
        &AuditEntry::new(actor(&pa), "platform.admin_unassign", Outcome::Success)
            .workspace(Some(ws))
            .target("platform_admin", admin)
            .request(client.request_id.as_deref()),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- chính sách

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct NewPolicyVersion {
    /// Mã văn bản: `terms`, `privacy`…
    document: String,
    version: String,
    language: String,
    body_md: String,
    #[serde(default)]
    change_summary: String,
    /// Bản đổi nghĩa (mặc định): mọi tài khoản phải đồng ý lại. Sửa câu chữ: `false`.
    #[serde(default = "yes")]
    requires_reconsent: bool,
    /// Bỏ trống: có hiệu lực ngay.
    #[serde(default)]
    effective_at: Option<DateTime<Utc>>,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct PublishBatch {
    versions: Vec<NewPolicyVersion>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct Published {
    ids: Vec<Uuid>,
}

// Phát hành trong CÙNG một giao dịch. Phát hành lần lượt từng văn bản không
// được: sau văn bản đầu, chính người phát hành cũng thành "chưa đồng ý" và bị
// cổng đồng ý chặn ở văn bản thứ hai.
/// Phát hành một hoặc nhiều phiên bản văn bản bắt buộc cùng lúc (SUPER_ADMIN).
#[utoipa::path(
    post,
    path = "/platform/policies/versions",
    tag = "platform",
    request_body = PublishBatch,
    security(("bearer" = [])),
    responses((status = 201, description = "Thành công", body = Envelope<Published>)),
)]
async fn publish_policies(
    State(state): State<AdminState>,
    Client(client): Client,
    pa: PlatformAuth,
    ApiJson(b): ApiJson<PublishBatch>,
) -> ApiResult<Data> {
    pa.require_role(&[SuperAdmin])?;
    if b.versions.is_empty() {
        return Err(Problem::validation("POLICY.NOTHING_TO_PUBLISH", "Cần ít nhất một phiên bản.").into());
    }
    let mut tx = tx(&state, "platform.policy_publish").await?;
    let mut ids = Vec::with_capacity(b.versions.len());
    for v in &b.versions {
        let doc: Option<Uuid> = sqlx::query_scalar("SELECT id FROM policy_documents WHERE code = $1")
            .bind(&v.document)
            .fetch_optional(tx.conn())
            .await
            .map_err(map_error)?;
        let doc = doc.ok_or_else(|| {
            Problem::not_found("POLICY.DOCUMENT_NOT_FOUND", "Không có văn bản chính sách này.").with_field(
                "document",
                "UNKNOWN",
                v.document.clone(),
            )
        })?;
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO policy_versions (id, document_id, version, language, body_md, content_sha256, effective_at, change_summary, requires_reconsent, published_by) VALUES ($1, $2, $3, $4, $5, $6, coalesce($7, now()), $8, $9, $10)",
        )
        .bind(id)
        .bind(doc)
        .bind(v.version.trim())
        .bind(v.language.trim())
        .bind(&v.body_md)
        .bind(sha256_hex(v.body_md.as_bytes()))
        .bind(v.effective_at)
        .bind(&v.change_summary)
        .bind(v.requires_reconsent)
        .bind(pa.admin_id())
        .execute(tx.conn())
        .await
        .map_err(map_error)?;
        audit::record(
            tx.conn(),
            &AuditEntry::new(actor(&pa), "policy.publish", Outcome::Success)
                .target("policy_version", id)
                .request(client.request_id.as_deref())
                .details(
                    json!({ "document": v.document, "version": v.version, "language": v.language,
                                 "requires_reconsent": v.requires_reconsent }),
                ),
        )
        .await?;
        ids.push(id);
    }
    tx.commit().await?;
    Ok(created(Published { ids }))
}
