//! Câu SQL của module. Mọi hàm nhận kết nối của một `TenantTx`: RLS lọc theo
//! phạm vi pháp nhân, và mỗi câu vẫn lọc `enterprise_id` tường minh (K-1) để
//! chỉ chạm pháp nhân đang làm việc, không phải mọi pháp nhân trong phạm vi.
//!
//! Cột `NUMERIC` (K-9) đọc ra bằng `::float8` để tính toán; khi ghi, Postgres ép
//! `float8` về `numeric` của cột (làm tròn theo số chữ số thập phân của cột).

use chrono::{DateTime, NaiveDate, Utc};
use kaori_core::Problem;
use kaori_db::map_error;
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

use kaori_infra::weather::DailyWeather;

use crate::calc::{Entry, RatioMode};

// ---------------------------------------------------------------- Quán

/// Một quán được theo dõi.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = RivalsShop)]
pub struct Shop {
    pub id: Uuid,
    pub name: String,
    /// Quán của chính doanh nghiệp: ghi được số khách thật, dùng để hiệu chỉnh tỉ lệ.
    pub is_own: bool,
    /// Hệ số riêng so với tỉ lệ chung.
    pub multiplier: f64,
    /// Cách quán nhận đá: quyết định ước tính theo ngày hay theo tuần.
    #[schema(value_type = crate::calc::Delivery)]
    pub delivery: String,
    pub note: Option<String>,
    /// Đã lưu trữ: không nhận số liệu mới, vẫn hiện ở các ngày đã có số liệu.
    pub archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const SHOP_COLUMNS: &str =
    "id, name, is_own, multiplier::float8 AS multiplier, delivery, note, archived_at IS NOT NULL AS archived, \
     created_at, updated_at";

/// Một trang, mới tạo trước; `after` là `id` của dòng cuối trang trước.
pub async fn list_shops(
    c: &mut PgConnection,
    ent: Uuid,
    archived: bool,
    after: Option<Uuid>,
    fetch: i64,
) -> Result<Vec<Shop>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {SHOP_COLUMNS} FROM rivals_shops \
          WHERE enterprise_id = $1 AND (archived_at IS NOT NULL) = $2 AND ($3::uuid IS NULL OR id < $3) \
          ORDER BY id DESC LIMIT $4"
    ))
    .bind(ent)
    .bind(archived)
    .bind(after)
    .bind(fetch)
    .fetch_all(c)
    .await
    .map_err(map_error)
}

/// Mọi quán của pháp nhân, kể cả đã lưu trữ, theo tên.
pub async fn all_shops(c: &mut PgConnection, ent: Uuid) -> Result<Vec<Shop>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {SHOP_COLUMNS} FROM rivals_shops WHERE enterprise_id = $1 ORDER BY is_own DESC, lower(name), id"
    ))
    .bind(ent)
    .fetch_all(c)
    .await
    .map_err(map_error)
}

pub async fn get_shop(c: &mut PgConnection, ent: Uuid, id: Uuid) -> Result<Option<Shop>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {SHOP_COLUMNS} FROM rivals_shops WHERE enterprise_id = $1 AND id = $2"
    ))
    .bind(ent)
    .bind(id)
    .fetch_optional(c)
    .await
    .map_err(map_error)
}

/// Khoá các dòng quán của pháp nhân (thứ tự `id`, tránh khoá chéo) trước khi ghi
/// số liệu hay sửa quán, để kiểm "quán mình", "đã lưu trữ" không bị chạy đua.
pub async fn lock_shops(c: &mut PgConnection, ent: Uuid, ids: &[Uuid]) -> Result<Vec<Shop>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {SHOP_COLUMNS} FROM rivals_shops WHERE enterprise_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE"
    ))
    .bind(ent)
    .bind(ids)
    .fetch_all(c)
    .await
    .map_err(map_error)
}

/// Khoá tư vấn theo giao dịch cho một loại đếm của một pháp nhân: đếm rồi thêm
/// không bị chạy đua.
async fn lock_counter(c: &mut PgConnection, what: &str, ent: Uuid) -> Result<(), Problem> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1 || ':' || $2::text, 0))")
        .bind(what)
        .bind(ent)
        .execute(c)
        .await
        .map_err(map_error)?;
    Ok(())
}

/// Số quán của một pháp nhân.
pub struct ShopCount {
    /// Chưa lưu trữ.
    pub active: i64,
    /// Kể cả đã lưu trữ.
    pub total: i64,
}

/// Tuần tự hoá việc thêm hay khôi phục quán của một pháp nhân, rồi đếm quán.
pub async fn lock_shop_count(c: &mut PgConnection, ent: Uuid) -> Result<ShopCount, Problem> {
    lock_counter(&mut *c, "rivals_shops", ent).await?;
    let (active, total): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE archived_at IS NULL), count(*) FROM rivals_shops WHERE enterprise_id = $1",
    )
    .bind(ent)
    .fetch_one(c)
    .await
    .map_err(map_error)?;
    Ok(ShopCount { active, total })
}

/// Quán còn dòng có số khách thật (không cho bỏ cờ quán mình khi còn số khách).
pub async fn shop_has_customers(c: &mut PgConnection, ent: Uuid, shop: Uuid) -> Result<bool, Problem> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM rivals_daily WHERE enterprise_id = $1 AND shop_id = $2 AND customers IS NOT NULL)",
    )
    .bind(ent)
    .bind(shop)
    .fetch_one(c)
    .await
    .map_err(map_error)
}

/// Một quán mới.
pub struct NewShop<'a> {
    pub name: &'a str,
    pub is_own: bool,
    pub multiplier: f64,
    pub delivery: &'a str,
    pub note: Option<&'a str>,
}

pub async fn insert_shop(c: &mut PgConnection, ent: Uuid, by: Uuid, s: &NewShop<'_>) -> Result<Shop, Problem> {
    sqlx::query_as(&format!(
        "INSERT INTO rivals_shops (id, enterprise_id, name, is_own, multiplier, delivery, note, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING {SHOP_COLUMNS}"
    ))
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(s.name)
    .bind(s.is_own)
    .bind(s.multiplier)
    .bind(s.delivery)
    .bind(s.note)
    .bind(by)
    .fetch_one(c)
    .await
    .map_err(map_error)
}

/// Thay đổi một quán: trường `None` giữ nguyên; `note = Some(None)` xoá ghi chú.
pub struct ShopPatch<'a> {
    pub name: Option<&'a str>,
    pub is_own: Option<bool>,
    pub multiplier: Option<f64>,
    pub delivery: Option<&'a str>,
    pub note: Option<Option<&'a str>>,
    pub archived: Option<bool>,
}

pub async fn update_shop(
    c: &mut PgConnection,
    ent: Uuid,
    id: Uuid,
    p: &ShopPatch<'_>,
) -> Result<Option<Shop>, Problem> {
    sqlx::query_as(&format!(
        "UPDATE rivals_shops SET \
             name = coalesce($3, name), \
             is_own = coalesce($4, is_own), \
             multiplier = coalesce($5, multiplier), \
             note = CASE WHEN $6 THEN $7 ELSE note END, \
             archived_at = CASE WHEN $8::boolean IS NULL THEN archived_at \
                                WHEN $8 THEN coalesce(archived_at, now()) ELSE NULL END, \
             delivery = coalesce($9, delivery) \
          WHERE enterprise_id = $1 AND id = $2 RETURNING {SHOP_COLUMNS}"
    ))
    .bind(ent)
    .bind(id)
    .bind(p.name)
    .bind(p.is_own)
    .bind(p.multiplier)
    .bind(p.note.is_some())
    .bind(p.note.flatten())
    .bind(p.archived)
    .bind(p.delivery)
    .fetch_optional(c)
    .await
    .map_err(map_error)
}

// ---------------------------------------------------------------- Số liệu theo ngày

/// Số liệu một quán một ngày.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = RivalsEntry)]
pub struct DailyRow {
    pub shop_id: Uuid,
    pub day: NaiveDate,
    pub bags: i32,
    /// Số khách thật; chỉ có ở quán mình.
    pub customers: Option<i32>,
    pub note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// Số liệu một quán một ngày cần ghi.
pub struct DailyInput<'a> {
    pub shop: Uuid,
    pub day: NaiveDate,
    pub bags: i32,
    pub customers: Option<i32>,
    pub note: Option<&'a str>,
}

/// Ghi (thêm hoặc thay) số liệu một quán một ngày.
pub async fn upsert_daily(c: &mut PgConnection, ent: Uuid, by: Uuid, d: &DailyInput<'_>) -> Result<DailyRow, Problem> {
    sqlx::query_as(
        "INSERT INTO rivals_daily (id, enterprise_id, shop_id, day, bags, customers, note, entered_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         ON CONFLICT (shop_id, day) DO UPDATE \
            SET bags = EXCLUDED.bags, customers = EXCLUDED.customers, note = EXCLUDED.note, \
                entered_by = EXCLUDED.entered_by \
          WHERE rivals_daily.enterprise_id = EXCLUDED.enterprise_id \
         RETURNING shop_id, day, bags, customers, note, updated_at",
    )
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(d.shop)
    .bind(d.day)
    .bind(d.bags)
    .bind(d.customers)
    .bind(d.note)
    .bind(by)
    .fetch_one(c)
    .await
    .map_err(map_error)
}

pub async fn delete_daily(c: &mut PgConnection, ent: Uuid, shop: Uuid, day: NaiveDate) -> Result<bool, Problem> {
    let n = sqlx::query("DELETE FROM rivals_daily WHERE enterprise_id = $1 AND shop_id = $2 AND day = $3")
        .bind(ent)
        .bind(shop)
        .bind(day)
        .execute(c)
        .await
        .map_err(map_error)?
        .rows_affected();
    Ok(n > 0)
}

/// Số liệu trong `from..=to`. Số khách chỉ đọc khi quán còn là quán mình.
pub async fn daily_between(
    c: &mut PgConnection,
    ent: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<DailyRow>, Problem> {
    sqlx::query_as(
        "SELECT d.shop_id, d.day, d.bags, CASE WHEN s.is_own THEN d.customers END AS customers, d.note, d.updated_at \
           FROM rivals_daily d JOIN rivals_shops s ON s.enterprise_id = d.enterprise_id AND s.id = d.shop_id \
          WHERE d.enterprise_id = $1 AND d.day BETWEEN $2 AND $3 ORDER BY d.day, d.shop_id",
    )
    .bind(ent)
    .bind(from)
    .bind(to)
    .fetch_all(c)
    .await
    .map_err(map_error)
}

/// Cửa sổ số liệu cho hiệu chỉnh, tính lùi từ ngày mới nhất của quán mình:
/// đủ chỗ cho 12 mẫu tuần trọn (RULE-RIVALS-01) dù xen kẽ nhiều tuần thiếu ngày.
pub const CALIBRATION_WINDOW_DAYS: i32 = 53 * 7;

/// Số liệu dùng để hiệu chỉnh: của quán mình (chưa lưu trữ hay đã lưu trữ),
/// trong [`CALIBRATION_WINDOW_DAYS`] ngày tính tới ngày mới nhất, mới nhất trước.
/// Cắt theo ngày (không theo số dòng) nên mọi quán mình cùng một cửa sổ.
pub async fn own_entries(c: &mut PgConnection, ent: Uuid) -> Result<Vec<Entry>, Problem> {
    let rows: Vec<(Uuid, NaiveDate, i32, Option<i32>)> = sqlx::query_as(
        "WITH own AS ( \
             SELECT d.shop_id, d.day, d.bags, d.customers \
               FROM rivals_daily d JOIN rivals_shops s ON s.enterprise_id = d.enterprise_id AND s.id = d.shop_id \
              WHERE d.enterprise_id = $1 AND s.is_own) \
         SELECT shop_id, day, bags, customers FROM own \
          WHERE day > (SELECT max(day) FROM own) - $2 ORDER BY day DESC",
    )
    .bind(ent)
    .bind(CALIBRATION_WINDOW_DAYS)
    .fetch_all(c)
    .await
    .map_err(map_error)?;
    Ok(rows
        .into_iter()
        .map(|(shop, day, bags, customers)| Entry {
            shop,
            day,
            bags,
            customers,
        })
        .collect())
}

// ---------------------------------------------------------------- Yếu tố

/// Loại yếu tố.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsFactorKind)]
#[serde(rename_all = "snake_case")]
pub enum FactorKind {
    /// Ngày lễ Nhật theo luật.
    JpHoliday,
    /// Kỳ nghỉ dài người Nhật thường về nước (Obon, năm mới).
    JpBreak,
    /// Ngày lễ Việt Nam.
    VnHoliday,
    /// Khuyến mãi, giảm giá.
    Promotion,
    /// Sự kiện (trận bóng, hội chợ…).
    Event,
    Other,
}

impl FactorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            FactorKind::JpHoliday => "jp_holiday",
            FactorKind::JpBreak => "jp_break",
            FactorKind::VnHoliday => "vn_holiday",
            FactorKind::Promotion => "promotion",
            FactorKind::Event => "event",
            FactorKind::Other => "other",
        }
    }

    pub fn parse(s: &str) -> Option<FactorKind> {
        [
            FactorKind::JpHoliday,
            FactorKind::JpBreak,
            FactorKind::VnHoliday,
            FactorKind::Promotion,
            FactorKind::Event,
            FactorKind::Other,
        ]
        .into_iter()
        .find(|k| k.as_str() == s)
    }
}

/// Một yếu tố có khoảng ngày.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = RivalsFactor)]
pub struct Factor {
    pub id: Uuid,
    #[schema(value_type = FactorKind)]
    pub kind: String,
    pub name: String,
    pub start_day: NaiveDate,
    pub end_day: NaiveDate,
    /// Quán áp dụng; rỗng là mọi quán.
    pub shop_id: Option<Uuid>,
    /// `generated` (hệ thống sinh) hoặc `manual`.
    pub origin: String,
    /// Khoá của dòng hệ thống sinh (ví dụ `jp:2026-05-06`): xoá dòng này chỉ ẩn nó,
    /// lần sinh lại không tạo lại.
    pub rule_key: Option<String>,
    pub note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

const FACTOR_COLUMNS: &str = "id, kind, name, start_day, end_day, shop_id, origin, rule_key, note, updated_at";

/// Tuần tự hoá việc thêm yếu tố của một pháp nhân, rồi đếm mọi dòng (kể cả dòng đã ẩn).
pub async fn lock_factor_count(c: &mut PgConnection, ent: Uuid) -> Result<i64, Problem> {
    lock_counter(&mut *c, "rivals_factors", ent).await?;
    sqlx::query_scalar("SELECT count(*) FROM rivals_factors WHERE enterprise_id = $1")
        .bind(ent)
        .fetch_one(c)
        .await
        .map_err(map_error)
}

/// Yếu tố giao với `from..=to`.
pub async fn factors_between(
    c: &mut PgConnection,
    ent: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<Factor>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {FACTOR_COLUMNS} FROM rivals_factors \
          WHERE enterprise_id = $1 AND NOT dismissed AND start_day <= $3 AND end_day >= $2 \
          ORDER BY start_day, kind, name, id"
    ))
    .bind(ent)
    .bind(from)
    .bind(to)
    .fetch_all(c)
    .await
    .map_err(map_error)
}

/// Ngày có nhiều yếu tố (chưa ẩn) chồng lên nhau nhất trong `from..=to`, khi
/// vượt `max`. Gọi sau khi ghi, trong cùng giao dịch: vượt thì huỷ giao dịch.
pub async fn crowded_factor_day(
    c: &mut PgConnection,
    ent: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    max: i64,
) -> Result<Option<NaiveDate>, Problem> {
    sqlx::query_scalar(
        "SELECT d::date FROM rivals_factors f \
           CROSS JOIN LATERAL generate_series(GREATEST(f.start_day, $2), LEAST(f.end_day, $3), interval '1 day') d \
          WHERE f.enterprise_id = $1 AND NOT f.dismissed AND f.start_day <= $3 AND f.end_day >= $2 \
          GROUP BY 1 HAVING count(*) > $4 ORDER BY 1 LIMIT 1",
    )
    .bind(ent)
    .bind(from)
    .bind(to)
    .bind(max)
    .fetch_optional(c)
    .await
    .map_err(map_error)
}

/// Số khoá sinh trong `keys` mà pháp nhân đã có dòng (kể cả đã sửa hay đã ẩn).
pub async fn existing_rule_keys(c: &mut PgConnection, ent: Uuid, keys: &[String]) -> Result<i64, Problem> {
    sqlx::query_scalar("SELECT count(*) FROM rivals_factors WHERE enterprise_id = $1 AND rule_key = ANY($2)")
        .bind(ent)
        .bind(keys)
        .fetch_one(c)
        .await
        .map_err(map_error)
}

/// Một yếu tố mới hay thay thế.
pub struct FactorInput<'a> {
    pub kind: FactorKind,
    pub name: &'a str,
    pub start_day: NaiveDate,
    pub end_day: NaiveDate,
    pub shop_id: Option<Uuid>,
    pub note: Option<&'a str>,
}

pub async fn insert_factor(c: &mut PgConnection, ent: Uuid, by: Uuid, f: &FactorInput<'_>) -> Result<Factor, Problem> {
    sqlx::query_as(&format!(
        "INSERT INTO rivals_factors (id, enterprise_id, kind, name, start_day, end_day, shop_id, origin, note, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'manual', $8, $9) RETURNING {FACTOR_COLUMNS}"
    ))
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(f.kind.as_str())
    .bind(f.name)
    .bind(f.start_day)
    .bind(f.end_day)
    .bind(f.shop_id)
    .bind(f.note)
    .bind(by)
    .fetch_one(c)
    .await
    .map_err(map_error)
}

pub async fn get_factor(c: &mut PgConnection, ent: Uuid, id: Uuid) -> Result<Option<Factor>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {FACTOR_COLUMNS} FROM rivals_factors WHERE enterprise_id = $1 AND id = $2 AND NOT dismissed FOR UPDATE"
    ))
    .bind(ent)
    .bind(id)
    .fetch_optional(c)
    .await
    .map_err(map_error)
}

/// Thay toàn bộ nội dung một yếu tố; dòng do hệ thống sinh thành `manual` khi bị
/// sửa và giữ `rule_key` (sinh lại không tạo dòng trùng).
pub async fn replace_factor(
    c: &mut PgConnection,
    ent: Uuid,
    id: Uuid,
    f: &FactorInput<'_>,
) -> Result<Option<Factor>, Problem> {
    sqlx::query_as(&format!(
        "UPDATE rivals_factors SET kind = $3, name = $4, start_day = $5, end_day = $6, shop_id = $7, note = $8, \
                origin = 'manual' \
          WHERE enterprise_id = $1 AND id = $2 AND NOT dismissed RETURNING {FACTOR_COLUMNS}"
    ))
    .bind(ent)
    .bind(id)
    .bind(f.kind.as_str())
    .bind(f.name)
    .bind(f.start_day)
    .bind(f.end_day)
    .bind(f.shop_id)
    .bind(f.note)
    .fetch_optional(c)
    .await
    .map_err(map_error)
}

/// Xoá một yếu tố. Dòng có `rule_key` chỉ được ẩn (`dismissed`), để lần sinh lại
/// không tạo lại ngày người dùng đã bỏ.
pub async fn delete_factor(c: &mut PgConnection, ent: Uuid, id: Uuid) -> Result<bool, Problem> {
    let hidden = sqlx::query(
        "UPDATE rivals_factors SET dismissed = true \
          WHERE enterprise_id = $1 AND id = $2 AND rule_key IS NOT NULL AND NOT dismissed",
    )
    .bind(ent)
    .bind(id)
    .execute(&mut *c)
    .await
    .map_err(map_error)?
    .rows_affected();
    if hidden > 0 {
        return Ok(true);
    }
    let n = sqlx::query("DELETE FROM rivals_factors WHERE enterprise_id = $1 AND id = $2 AND rule_key IS NULL")
        .bind(ent)
        .bind(id)
        .execute(c)
        .await
        .map_err(map_error)?
        .rows_affected();
    Ok(n > 0)
}

/// Thêm một yếu tố do hệ thống sinh, trừ khi pháp nhân đã có dòng cùng `key`
/// (kể cả dòng đã sửa hay đã ẩn). Trả `true` khi đã thêm.
pub async fn insert_generated(
    c: &mut PgConnection,
    ent: Uuid,
    by: Uuid,
    kind: FactorKind,
    h: &crate::holidays::Holiday,
) -> Result<bool, Problem> {
    let n = sqlx::query(
        "INSERT INTO rivals_factors (id, enterprise_id, kind, name, start_day, end_day, origin, rule_key, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, 'generated', $7, $8) \
         ON CONFLICT (enterprise_id, rule_key) WHERE rule_key IS NOT NULL DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(kind.as_str())
    .bind(h.name)
    .bind(h.start)
    .bind(h.end)
    .bind(&h.key)
    .bind(by)
    .execute(c)
    .await
    .map_err(map_error)?
    .rows_affected();
    Ok(n > 0)
}

// ---------------------------------------------------------------- Thời tiết

/// Thời tiết một ngày như đã lưu.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[schema(as = RivalsWeatherDay)]
pub struct WeatherRow {
    pub day: NaiveDate,
    /// °C.
    pub temp_max: Option<f64>,
    pub temp_min: Option<f64>,
    /// mm.
    pub precip_mm: Option<f64>,
    /// Mã thời tiết WMO.
    pub weather_code: Option<i16>,
    /// `manual` (đã sửa tay) hoặc mã của nguồn đã cho số liệu.
    pub origin: String,
    /// Số liệu gần đây, sẽ được lấy lại.
    pub provisional: bool,
}

const WEATHER_COLUMNS: &str = "day, temp_max::float8 AS temp_max, temp_min::float8 AS temp_min, \
     precip_mm::float8 AS precip_mm, weather_code, origin, provisional";

pub async fn weather_between(
    c: &mut PgConnection,
    ent: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<WeatherRow>, Problem> {
    sqlx::query_as(&format!(
        "SELECT {WEATHER_COLUMNS} FROM rivals_weather WHERE enterprise_id = $1 AND day BETWEEN $2 AND $3 ORDER BY day"
    ))
    .bind(ent)
    .bind(from)
    .bind(to)
    .fetch_all(c)
    .await
    .map_err(map_error)
}

/// Ghi số liệu từ nguồn mã `origin`; dòng đã sửa tay giữ nguyên. Trả `true` khi đã ghi.
pub async fn store_fetched(c: &mut PgConnection, ent: Uuid, origin: &str, w: &DailyWeather) -> Result<bool, Problem> {
    let n = sqlx::query(
        "INSERT INTO rivals_weather (id, enterprise_id, day, temp_max, temp_min, precip_mm, weather_code, origin, provisional, fetched_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now()) \
         ON CONFLICT (enterprise_id, day) DO UPDATE \
            SET temp_max = EXCLUDED.temp_max, temp_min = EXCLUDED.temp_min, precip_mm = EXCLUDED.precip_mm, \
                weather_code = EXCLUDED.weather_code, origin = EXCLUDED.origin, \
                provisional = EXCLUDED.provisional, fetched_at = now() \
          WHERE rivals_weather.origin <> 'manual'",
    )
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(w.day)
    .bind(w.temp_max)
    .bind(w.temp_min)
    .bind(w.precip_mm)
    .bind(w.weather_code)
    .bind(origin)
    .bind(w.provisional)
    .execute(c)
    .await
    .map_err(map_error)?
    .rows_affected();
    Ok(n > 0)
}

/// Sửa tay thời tiết một ngày: dòng thành `manual`, lần lấy sau không ghi đè.
pub async fn store_manual(
    c: &mut PgConnection,
    ent: Uuid,
    day: NaiveDate,
    temp_max: Option<f64>,
    temp_min: Option<f64>,
    precip_mm: Option<f64>,
) -> Result<WeatherRow, Problem> {
    sqlx::query_as(&format!(
        "INSERT INTO rivals_weather (id, enterprise_id, day, temp_max, temp_min, precip_mm, origin, provisional) \
         VALUES ($1, $2, $3, $4, $5, $6, 'manual', false) \
         ON CONFLICT (enterprise_id, day) DO UPDATE \
            SET temp_max = EXCLUDED.temp_max, temp_min = EXCLUDED.temp_min, precip_mm = EXCLUDED.precip_mm, \
                weather_code = NULL, origin = 'manual', provisional = false \
         RETURNING {WEATHER_COLUMNS}"
    ))
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(day)
    .bind(temp_max)
    .bind(temp_min)
    .bind(precip_mm)
    .fetch_one(c)
    .await
    .map_err(map_error)
}

pub async fn delete_weather(c: &mut PgConnection, ent: Uuid, day: NaiveDate) -> Result<bool, Problem> {
    let n = sqlx::query("DELETE FROM rivals_weather WHERE enterprise_id = $1 AND day = $2")
        .bind(ent)
        .bind(day)
        .execute(c)
        .await
        .map_err(map_error)?
        .rows_affected();
    Ok(n > 0)
}

/// Đổi vị trí: số liệu lấy từ nguồn của vị trí cũ không còn đúng; dòng sửa tay giữ lại.
pub async fn forget_fetched_weather(c: &mut PgConnection, ent: Uuid) -> Result<u64, Problem> {
    Ok(
        sqlx::query("DELETE FROM rivals_weather WHERE enterprise_id = $1 AND origin <> 'manual'")
            .bind(ent)
            .execute(c)
            .await
            .map_err(map_error)?
            .rows_affected(),
    )
}

// ---------------------------------------------------------------- Cài đặt

/// Cài đặt đã lưu; chưa có dòng thì là giá trị mặc định.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SettingsRow {
    pub ratio_mode: String,
    pub manual_ratio: Option<f64>,
    pub place_name: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
    pub weather_refreshed_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl Default for SettingsRow {
    fn default() -> Self {
        SettingsRow {
            ratio_mode: RatioMode::Calibrated.as_str().into(),
            manual_ratio: None,
            place_name: None,
            latitude: None,
            longitude: None,
            timezone: None,
            weather_refreshed_at: None,
            updated_at: None,
        }
    }
}

const SETTINGS_COLUMNS: &str = "ratio_mode, manual_ratio::float8 AS manual_ratio, place_name, \
     latitude::float8 AS latitude, longitude::float8 AS longitude, timezone, weather_refreshed_at, updated_at";

/// Tạo dòng cài đặt mặc định nếu chưa có, để `settings(.., lock = true)` luôn
/// khoá được một dòng (hai lần sửa đầu tiên không chạy đua).
pub async fn ensure_settings(c: &mut PgConnection, ent: Uuid) -> Result<(), Problem> {
    sqlx::query(
        "INSERT INTO rivals_settings (id, enterprise_id) VALUES ($1, $2) ON CONFLICT (enterprise_id) DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(ent)
    .execute(c)
    .await
    .map_err(map_error)?;
    Ok(())
}

/// `lock`: khoá dòng (đọc để sửa); gọi [`ensure_settings`] trước để chắc có dòng.
pub async fn settings(c: &mut PgConnection, ent: Uuid, lock: bool) -> Result<SettingsRow, Problem> {
    let row: Option<SettingsRow> = sqlx::query_as(&format!(
        "SELECT {SETTINGS_COLUMNS} FROM rivals_settings WHERE enterprise_id = $1{}",
        if lock { " FOR UPDATE" } else { "" }
    ))
    .bind(ent)
    .fetch_optional(c)
    .await
    .map_err(map_error)?;
    Ok(row.unwrap_or_default())
}

pub async fn save_settings(c: &mut PgConnection, ent: Uuid, by: Uuid, s: &SettingsRow) -> Result<SettingsRow, Problem> {
    sqlx::query_as(&format!(
        "INSERT INTO rivals_settings (id, enterprise_id, ratio_mode, manual_ratio, place_name, latitude, longitude, timezone, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         ON CONFLICT (enterprise_id) DO UPDATE \
            SET ratio_mode = EXCLUDED.ratio_mode, manual_ratio = EXCLUDED.manual_ratio, place_name = EXCLUDED.place_name, \
                latitude = EXCLUDED.latitude, longitude = EXCLUDED.longitude, timezone = EXCLUDED.timezone, \
                updated_by = EXCLUDED.updated_by \
         RETURNING {SETTINGS_COLUMNS}"
    ))
    .bind(Uuid::now_v7())
    .bind(ent)
    .bind(&s.ratio_mode)
    .bind(s.manual_ratio)
    .bind(&s.place_name)
    .bind(s.latitude)
    .bind(s.longitude)
    .bind(&s.timezone)
    .bind(by)
    .fetch_one(c)
    .await
    .map_err(map_error)
}

/// Giữ chỗ một lần làm mới thời tiết: còn trong khoảng nghỉ `cooldown_s` giây
/// thì trả số giây phải chờ (đồng hồ của cơ sở dữ liệu, không của tiến trình),
/// không thì ghi mốc mới và trả `None`. Gọi trên dòng đã khoá.
pub async fn claim_weather_refresh(c: &mut PgConnection, ent: Uuid, cooldown_s: i64) -> Result<Option<i64>, Problem> {
    let wait: Option<i64> = sqlx::query_scalar(
        "SELECT ceil(extract(epoch FROM weather_refreshed_at + make_interval(secs => $2) - now()))::int8 \
           FROM rivals_settings WHERE enterprise_id = $1 AND weather_refreshed_at > now() - make_interval(secs => $2)",
    )
    .bind(ent)
    .bind(cooldown_s as f64)
    .fetch_optional(&mut *c)
    .await
    .map_err(map_error)?;
    if let Some(w) = wait {
        return Ok(Some(w.max(1)));
    }
    sqlx::query("UPDATE rivals_settings SET weather_refreshed_at = now() WHERE enterprise_id = $1")
        .bind(ent)
        .execute(c)
        .await
        .map_err(map_error)?;
    Ok(None)
}

/// Đếm một lần tìm địa điểm trong cửa sổ `window_s` giây của pháp nhân. Vượt
/// `max` lần thì trả số giây tới khi cửa sổ mới mở (người gọi huỷ giao dịch,
/// lần vượt không được đếm). Tạo dòng cài đặt nếu chưa có.
pub async fn claim_place_search(
    c: &mut PgConnection,
    ent: Uuid,
    window_s: i64,
    max: i32,
) -> Result<Option<i64>, Problem> {
    ensure_settings(&mut *c, ent).await?;
    let (count, wait): (i32, i64) = sqlx::query_as(
        "UPDATE rivals_settings SET \
            places_count = CASE WHEN places_window_start IS NULL \
                                  OR places_window_start <= now() - make_interval(secs => $2) \
                                THEN 1 ELSE places_count + 1 END, \
            places_window_start = CASE WHEN places_window_start IS NULL \
                                         OR places_window_start <= now() - make_interval(secs => $2) \
                                       THEN now() ELSE places_window_start END \
          WHERE enterprise_id = $1 \
          RETURNING places_count, \
                    ceil(extract(epoch FROM places_window_start + make_interval(secs => $2) - now()))::int8",
    )
    .bind(ent)
    .bind(window_s as f64)
    .fetch_one(c)
    .await
    .map_err(map_error)?;
    Ok((count > max).then_some(wait.max(1)))
}
