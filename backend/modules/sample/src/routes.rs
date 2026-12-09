//! Route của module. Mỗi handler theo cùng một mẫu:
//!
//! 1. `auth.require(&QUYỀN)?`: kiểm quyền tại pháp nhân đang làm việc.
//! 2. Kiểm dữ liệu vào; sai thì `Problem::validation(...).with_field(...)`.
//! 3. `state.db().tenant(auth.tenant())`: chỉ có giao dịch tenant (module không
//!    có `AdminGrant`).
//! 4. Ghi thì kèm `audit::record(tx.conn(), &auth.audit(...))` trong CÙNG giao
//!    dịch, rồi `commit`.
//!
//! Chống gửi trùng (K-13), phong bì phản hồi, lỗi RFC 7807, `tenant_id` trong
//! log do nền làm.

use axum::extract::State;
use axum::http::StatusCode;
use kaori_auth::Auth;
use kaori_core::{validate, Problem};
use kaori_db::audit::{self, Outcome};
use kaori_http::openapi::{Envelope, Paged};
use kaori_http::{created, data, ApiJson, ApiPath, ApiQuery, ApiResult, Data, Page, PageQuery};
use kaori_module::{ModuleRoutes, ModuleState};
use serde::Deserialize;
use serde_json::json;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::repo::{self, Item, Status};
use crate::{READ, WRITE};

pub fn api() -> ModuleRoutes {
    ModuleRoutes::new()
        .routes(routes!(list_items, create_item))
        .routes(routes!(get_item, update_item, delete_item))
}

fn not_found() -> Problem {
    Problem::not_found("SAMPLE.ITEM_NOT_FOUND", "Không tìm thấy mục này.")
}

fn field_error(field: &str, code: &str, message: &str) -> Problem {
    Problem::validation("VALIDATION.INVALID_FIELD", "Dữ liệu chưa hợp lệ.").with_field(field, code, message)
}

fn check_name(name: &str) -> Result<String, Problem> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 200 {
        return Err(field_error("name", "LENGTH", "Tên dài 1–200 ký tự."));
    }
    // Ký tự điều khiển, đổi chiều chữ hay không hiện ra: hai tên trông giống
    // hệt mà khác nhau (`kaori_core::validate::hidden`).
    if name.chars().any(validate::hidden) {
        return Err(field_error(
            "name",
            "CHARACTERS",
            "Tên không được có ký tự điều khiển, ký tự đổi chiều chữ hay ký tự không hiện ra.",
        ));
    }
    Ok(name.to_string())
}

/// Ghi chú: tối đa 2000 ký tự, được xuống dòng và tab; chuỗi trắng coi như không có.
fn check_note(note: Option<&str>) -> Result<Option<&str>, Problem> {
    match note {
        Some(n) if n.chars().count() > 2000 => Err(field_error("note", "LENGTH", "Ghi chú tối đa 2000 ký tự.")),
        Some(n)
            if n.chars()
                .any(|c| (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || validate::bidi_control(c)) =>
        {
            Err(field_error(
                "note",
                "CHARACTERS",
                "Ghi chú không được có ký tự điều khiển hay ký tự đổi chiều chữ.",
            ))
        }
        Some(n) if n.trim().is_empty() => Ok(None),
        other => Ok(other),
    }
}

/// Mục mới.
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = SampleNewItem)]
#[serde(deny_unknown_fields)]
struct NewItem {
    /// 1–200 ký tự.
    name: String,
    /// Tối đa 2000 ký tự.
    #[serde(default)]
    note: Option<String>,
    /// Mặc định `open`.
    #[serde(default)]
    status: Option<Status>,
}

/// Thay đổi một mục: chỉ gửi trường cần đổi (ít nhất một); `note: null` để xoá
/// ghi chú. `name` và `status` không nhận `null`.
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = SampleItemChange)]
#[serde(deny_unknown_fields)]
struct ItemChange {
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = String, required = false)]
    name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, required = false)]
    note: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Status, required = false)]
    status: Option<Status>,
}

/// Trường có mặt thành `Some(..)`; vắng mặt thành `None` nhờ `default`. Với
/// `T` không nhận `null` (`String`, `Status`), gửi `null` là lỗi thân request.
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

/// Danh sách mục của pháp nhân đang làm việc, mới nhất trước (`sample.read`).
#[utoipa::path(
    get,
    path = "/sample/items",
    operation_id = "sample_list_items",
    tag = "sample",
    params(PageQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Paged<Item>)),
)]
async fn list_items(State(state): State<ModuleState>, auth: Auth, ApiQuery(q): ApiQuery<PageQuery>) -> ApiResult<Data> {
    auth.require(&READ)?;
    let after: Option<Uuid> = q.after()?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let rows = repo::list(tx.conn(), auth.enterprise_id(), after, q.fetch()).await?;
    tx.rollback().await?;
    Ok(Page::new(rows, &q, |r| r.id)?.into_data())
}

/// Tạo mục (`sample.write`).
#[utoipa::path(
    post,
    path = "/sample/items",
    operation_id = "sample_create_item",
    tag = "sample",
    request_body = NewItem,
    security(("bearer" = [])),
    responses((status = 201, description = "Đã tạo", body = Envelope<Item>)),
)]
async fn create_item(State(state): State<ModuleState>, auth: Auth, ApiJson(b): ApiJson<NewItem>) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    let name = check_name(&b.name)?;
    let note = check_note(b.note.as_deref())?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let item = repo::insert(
        tx.conn(),
        auth.enterprise_id(),
        auth.user_id(),
        &name,
        note,
        b.status.unwrap_or(Status::Open),
    )
    .await?;
    audit::record(
        tx.conn(),
        &auth
            .audit("sample.item_create", Outcome::Success)
            .target("sample_item", item.id),
    )
    .await?;
    tx.commit().await?;
    Ok(created(item))
}

/// Một mục (`sample.read`).
#[utoipa::path(
    get,
    path = "/sample/items/{id}",
    operation_id = "sample_get_item",
    tag = "sample",
    params(("id" = Uuid, Path, description = "Mã mục")),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Item>)),
)]
async fn get_item(State(state): State<ModuleState>, auth: Auth, ApiPath(id): ApiPath<Uuid>) -> ApiResult<Data> {
    auth.require(&READ)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let item = repo::get(tx.conn(), auth.enterprise_id(), id).await?;
    tx.rollback().await?;
    Ok(data(item.ok_or_else(not_found)?))
}

/// Sửa một mục (`sample.write`).
#[utoipa::path(
    patch,
    path = "/sample/items/{id}",
    operation_id = "sample_update_item",
    tag = "sample",
    params(("id" = Uuid, Path, description = "Mã mục")),
    request_body = ItemChange,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Item>)),
)]
async fn update_item(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<ItemChange>,
) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    if b.name.is_none() && b.note.is_none() && b.status.is_none() {
        return Err(Problem::validation("VALIDATION.EMPTY_CHANGE", "Không có trường nào cần đổi.").into());
    }
    let name = b.name.as_deref().map(check_name).transpose()?;
    let note = match &b.note {
        Some(n) => Some(check_note(n.as_deref())?),
        None => None,
    };
    let fields: Vec<&str> = [
        name.as_ref().map(|_| "name"),
        b.note.as_ref().map(|_| "note"),
        b.status.map(|_| "status"),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let item = repo::update(tx.conn(), auth.enterprise_id(), id, name.as_deref(), note, b.status)
        .await?
        .ok_or_else(not_found)?;
    audit::record(
        tx.conn(),
        &auth
            .audit("sample.item_update", Outcome::Success)
            .target("sample_item", item.id)
            .details(json!({ "fields": fields })),
    )
    .await?;
    tx.commit().await?;
    Ok(data(item))
}

/// Xoá một mục (`sample.write`).
#[utoipa::path(
    delete,
    path = "/sample/items/{id}",
    operation_id = "sample_delete_item",
    tag = "sample",
    params(("id" = Uuid, Path, description = "Mã mục")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xoá")),
)]
async fn delete_item(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    auth.require(&WRITE)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    if !repo::delete(tx.conn(), auth.enterprise_id(), id).await? {
        return Err(not_found().into());
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("sample.item_delete", Outcome::Success)
            .target("sample_item", id),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
