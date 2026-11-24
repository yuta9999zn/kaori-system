//! Câu SQL của module. Mọi hàm nhận kết nối của một `TenantTx`: RLS lọc theo
//! phạm vi pháp nhân, và mỗi câu vẫn lọc `enterprise_id` tường minh (K-1) để
//! chỉ chạm pháp nhân đang làm việc, không phải mọi pháp nhân trong phạm vi.

use chrono::{DateTime, Utc};
use kaori_core::Problem;
use kaori_db::map_error;
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

/// Trạng thái của một mục.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, utoipa::ToSchema)]
#[schema(as = SampleStatus)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Open,
    Done,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Done => "done",
        }
    }
}

/// Một mục.
#[derive(Debug, Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = SampleItem)]
pub struct Item {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    #[schema(value_type = Status)]
    pub status: String,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "id, name, note, status, created_by, created_at, updated_at";

/// Một trang, mới nhất trước; `after` là `id` của dòng cuối trang trước.
pub async fn list(c: &mut PgConnection, ent: Uuid, after: Option<Uuid>, fetch: i64) -> Result<Vec<Item>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM sample_items \
          WHERE enterprise_id = $1 AND ($2::uuid IS NULL OR id < $2) \
          ORDER BY id DESC LIMIT $3"
    ))
    .bind(ent)
    .bind(after)
    .bind(fetch)
    .fetch_all(c)
    .await
    .map_err(map_error)
}

pub async fn get(c: &mut PgConnection, ent: Uuid, id: Uuid) -> Result<Option<Item>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM sample_items WHERE enterprise_id = $1 AND id = $2"
    ))
    .bind(ent)
    .bind(id)
    .fetch_optional(c)
    .await
    .map_err(map_error)
}

pub async fn insert(
    c: &mut PgConnection,
    ent: Uuid,
    by: Uuid,
    name: &str,
    note: Option<&str>,
    status: Status,
) -> Result<Item, Problem> {
    sqlx::query_as(&format!(
        "INSERT INTO sample_items (id, enterprise_id, name, note, status, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING {COLUMNS}"
    ))
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(name)
    .bind(note)
    .bind(status.as_str())
    .bind(by)
    .fetch_one(c)
    .await
    .map_err(map_error)
}

/// Sửa các trường có giá trị; `note = Some(None)` thì xoá ghi chú.
pub async fn update(
    c: &mut PgConnection,
    ent: Uuid,
    id: Uuid,
    name: Option<&str>,
    note: Option<Option<&str>>,
    status: Option<Status>,
) -> Result<Option<Item>, Problem> {
    sqlx::query_as(&format!(
        "UPDATE sample_items SET \
             name = coalesce($3, name), \
             note = CASE WHEN $4 THEN $5 ELSE note END, \
             status = coalesce($6, status) \
          WHERE enterprise_id = $1 AND id = $2 RETURNING {COLUMNS}"
    ))
    .bind(ent)
    .bind(id)
    .bind(name)
    .bind(note.is_some())
    .bind(note.flatten())
    .bind(status.map(Status::as_str))
    .fetch_optional(c)
    .await
    .map_err(map_error)
}

pub async fn delete(c: &mut PgConnection, ent: Uuid, id: Uuid) -> Result<bool, Problem> {
    let n = sqlx::query("DELETE FROM sample_items WHERE enterprise_id = $1 AND id = $2")
        .bind(ent)
        .bind(id)
        .execute(c)
        .await
        .map_err(map_error)?
        .rows_affected();
    Ok(n > 0)
}
