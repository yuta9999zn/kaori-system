//! Route của module. Mỗi handler theo cùng một mẫu:
//!
//! 1. `auth.require(&QUYỀN)?`: kiểm quyền tại pháp nhân đang làm việc.
//! 2. Kiểm dữ liệu vào; sai thì lỗi theo trường.
//! 3. `state.db().tenant(auth.tenant())`: chỉ có giao dịch tenant; mọi câu SQL
//!    lọc `enterprise_id` của pháp nhân đang làm việc (K-1).
//! 4. Ghi thì kèm `audit::record` trong CÙNG giao dịch (K-6), rồi `commit`.
//!
//! `Auth` luôn đứng trước `ApiPath` trong tham số: thiếu phiên là 401 trước khi
//! đọc đường dẫn. Chống gửi trùng (K-13), phong bì, lỗi RFC 7807 do nền làm.

use std::collections::{BTreeSet, HashMap};

use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use chrono::{Duration, NaiveDate, Utc};
use kaori_auth::Auth;
use kaori_core::{validate, Problem};
use kaori_db::audit::{self, Outcome};
use kaori_http::openapi::{Envelope, Paged};
use kaori_http::{created, data, ApiJson, ApiPath, ApiQuery, ApiResult, Data, Page, PageQuery};
use kaori_infra::weather::{self, Place, PlaceHit, Weather};
use kaori_module::{ModuleRoutes, ModuleState};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use unicode_normalization::UnicodeNormalization;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::calc::{self, Calibrated, Delivery, Effective, RatioMode};
use crate::holidays;
use crate::repo::{self, DailyRow, Factor, FactorInput, FactorKind, SettingsRow, Shop, ShopPatch, WeatherRow};
use crate::report::{self, Analysis, Board, Loaded};
use crate::{MANAGE, READ, WRITE};

/// Số quán chưa lưu trữ tối đa của một pháp nhân.
pub const MAX_SHOPS: i64 = 100;
/// Số quán tối đa kể cả đã lưu trữ (quán chỉ lưu trữ, không xoá: D36).
pub const MAX_SHOPS_TOTAL: i64 = 500;
/// Số yếu tố tối đa của một pháp nhân (kể cả dòng đã ẩn).
pub const MAX_FACTORS: i64 = 3000;
/// Số yếu tố (chưa ẩn) tối đa chồng lên cùng một ngày.
pub const MAX_FACTORS_PER_DAY: i64 = 30;
/// Số lần tìm địa điểm tối đa của một pháp nhân trong [`PLACES_WINDOW_S`] giây.
pub const PLACES_MAX: i32 = 20;
pub const PLACES_WINDOW_S: i64 = 600;
/// Khoảng ngày tối đa của bảng và tệp xuất.
pub const BOARD_MAX_DAYS: i64 = 93;
/// Khoảng ngày tối đa của phân tích, danh sách yếu tố, lần làm mới thời tiết.
pub const LONG_MAX_DAYS: i64 = 366;
/// Khoảng nghỉ giữa hai lần làm mới thời tiết của một pháp nhân.
pub const REFRESH_COOLDOWN_S: i64 = 30;
/// Số liệu sớm nhất (theo ngày) nhận ghi.
const FIRST_DAY: (i32, u32, u32) = (2000, 1, 1);
/// Thời tiết lưu trữ sớm nhất của nguồn; cũng là ngày sớm nhất của mọi khoảng ngày.
const WEATHER_FIRST_DAY: (i32, u32, u32) = (1940, 1, 1);
/// Ngày muộn nhất của mọi khoảng ngày và yếu tố (yếu tố được đặt trước cho tương lai).
const LAST_DAY: (i32, u32, u32) = (2100, 12, 31);
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

pub fn api() -> ModuleRoutes {
    ModuleRoutes::new()
        .routes(routes!(list_shops, create_shop))
        .routes(routes!(get_shop, update_shop))
        .routes(routes!(save_day))
        .routes(routes!(delete_entry))
        .routes(routes!(board))
        .routes(routes!(analysis))
        .routes(routes!(export))
        .routes(routes!(list_factors, create_factor))
        .routes(routes!(replace_factor, delete_factor))
        .routes(routes!(generate_factors))
        .routes(routes!(get_settings, update_settings))
        .routes(routes!(search_places))
        .routes(routes!(refresh_weather))
        .routes(routes!(set_weather, delete_weather))
}

// ---------------------------------------------------------------- Lỗi và kiểm dữ liệu

fn shop_not_found() -> Problem {
    Problem::not_found("RIVALS.SHOP_NOT_FOUND", "Không tìm thấy quán này.")
}

fn field_error(field: &str, code: &str, message: &str) -> Problem {
    Problem::validation("VALIDATION.INVALID_FIELD", "Dữ liệu chưa hợp lệ.").with_field(field, code, message)
}

fn ymd((y, m, d): (i32, u32, u32)) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap_or(NaiveDate::MIN)
}

/// Hôm nay theo UTC. Ngày của quán (theo múi giờ địa phương) lệch tối đa một
/// ngày so với ngày UTC, nên giới hạn "tới ngày mai" là đủ rộng cho mọi múi giờ.
fn today() -> NaiveDate {
    Utc::now().date_naive()
}

/// Ngày muộn nhất nhận ghi: "hôm nay" ở mọi múi giờ (múi giờ phía đông UTC
/// đã sang ngày mới khi ngày UTC chưa sang).
fn latest_day() -> NaiveDate {
    today() + Duration::days(1)
}

/// Tên: chuẩn hoá NFC, bỏ khoảng trắng hai đầu, 1–200 ký tự, không ký tự điều
/// khiển, đổi chiều chữ hay không hiện ra (`validate::hidden`): hai tên quán
/// trông giống hệt trên bảng và trong tệp Excel làm người nhập ghi nhầm quán.
fn check_name(field: &str, name: &str) -> Result<String, Problem> {
    let name: String = name.nfc().collect::<String>().trim().to_string();
    if name.is_empty() || name.chars().count() > 200 {
        return Err(field_error(field, "LENGTH", "Tên dài 1–200 ký tự."));
    }
    if name.chars().any(validate::hidden) {
        return Err(field_error(
            field,
            "CHARACTERS",
            "Tên không được có ký tự điều khiển, ký tự đổi chiều chữ hay ký tự không hiện ra.",
        ));
    }
    Ok(name)
}

/// Chữ tìm địa điểm: gửi nguyên văn ra nguồn ngoài (ARCH mục 2), nên chỉ nhận
/// thứ trông như tên thành phố: không ký tự ẩn, không `@`, không dãy từ 6 chữ
/// số (thư điện tử, số điện thoại, số giấy tờ).
fn check_place_query(query: &str) -> Result<(), Problem> {
    let n = query.chars().count();
    if !(2..=100).contains(&n) {
        return Err(field_error("q", "LENGTH", "Tên thành phố 2–100 ký tự."));
    }
    let mut digits = 0;
    let long_number = query.chars().any(|c| {
        digits = if c.is_ascii_digit() { digits + 1 } else { 0 };
        digits >= 6
    });
    if long_number || query.chars().any(|c| c == '@' || validate::hidden(c)) {
        return Err(field_error("q", "CHARACTERS", "Chỉ nhập tên thành phố."));
    }
    Ok(())
}

/// Ghi chú: tối đa 2000 ký tự, được xuống dòng và tab; chuỗi trắng coi như không có.
fn check_note<'a>(field: &str, note: Option<&'a str>) -> Result<Option<&'a str>, Problem> {
    match note {
        Some(n) if n.chars().count() > 2000 => Err(field_error(field, "LENGTH", "Ghi chú tối đa 2000 ký tự.")),
        Some(n)
            if n.chars()
                .any(|c| (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || validate::bidi_control(c)) =>
        {
            Err(field_error(
                field,
                "CHARACTERS",
                "Ghi chú không được có ký tự điều khiển hay ký tự đổi chiều chữ.",
            ))
        }
        Some(n) if n.trim().is_empty() => Ok(None),
        other => Ok(other),
    }
}

/// Số thực trong `(lo, hi]` (hoặc `[lo, hi]` khi `inclusive_low`), hữu hạn.
fn check_number(field: &str, v: f64, lo: f64, hi: f64, inclusive_low: bool) -> Result<f64, Problem> {
    let ok = v.is_finite() && v <= hi && if inclusive_low { v >= lo } else { v > lo };
    if ok {
        Ok(v)
    } else {
        let low = if inclusive_low { "từ" } else { "lớn hơn" };
        Err(field_error(
            field,
            "RANGE",
            &format!("Giá trị phải {low} {lo} và không quá {hi}."),
        ))
    }
}

/// `from..=to` trong 1940-01-01..2100-12-31, đúng chiều, không dài quá `max`
/// ngày. Ngày ngoài khoảng bị từ chối trước mọi phép tính ngày (không tràn số).
fn check_range(from: NaiveDate, to: NaiveDate, max: i64) -> Result<i64, Problem> {
    let bounded = from >= ymd(WEATHER_FIRST_DAY) && to <= ymd(LAST_DAY);
    let days = if bounded { (to - from).num_days() + 1 } else { 0 };
    if days < 1 || days > max {
        return Err(Problem::validation(
            "RIVALS.RANGE_INVALID",
            format!("Khoảng ngày phải nằm trong 1940-01-01..2100-12-31, `to` không trước `from`, tối đa {max} ngày."),
        )
        .with_field("to", "RANGE", format!("Tối đa {max} ngày.")));
    }
    Ok(days)
}

/// Hệ số và tỉ lệ nhỏ nhất nhận ghi: cột `NUMERIC(8,4)` (K-9) làm tròn tới 4 chữ
/// số thập phân, nhỏ hơn thì thành 0 và vi phạm ràng buộc `> 0`.
const MIN_FACTOR: f64 = 0.0001;

/// Trường có mặt thành `Some(..)`; vắng mặt thành `None` nhờ `default`. Với
/// `T` không nhận `null`, gửi `null` là lỗi thân request.
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

fn name_taken(p: Problem) -> Problem {
    if p.code == "DB.DUPLICATE" {
        Problem::conflict("RIVALS.SHOP_NAME_TAKEN", "Đã có quán trùng tên.").with_field(
            "name",
            "TAKEN",
            "Đã có quán trùng tên (kể cả quán đã lưu trữ).",
        )
    } else {
        p
    }
}

fn weather_service(state: &ModuleState) -> Result<Weather, Problem> {
    state.service::<Weather>().ok_or_else(|| {
        Problem::conflict(
            "RIVALS.WEATHER_DISABLED",
            "Nguồn thời tiết tự động chưa bật. Có thể nhập tay thời tiết từng ngày.",
        )
    })
}

/// Ghi nguồn của nguồn thời tiết đang bật (cài đặt). Bảng, phân tích và tệp
/// xuất ghi nguồn theo số liệu đã lưu (`report`), không theo nguồn đang bật.
fn attribution(state: &ModuleState) -> Option<&'static str> {
    state
        .service::<Weather>()
        .and_then(|w| weather::attribution(w.origin()))
}

// ---------------------------------------------------------------- Quán

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
struct ShopListQuery {
    /// `true`: chỉ quán đã lưu trữ. Mặc định `false`.
    #[serde(default)]
    archived: bool,
}

/// Quán mới. `is_own` và `multiplier` cần quyền `rivals.manage` (chúng điều
/// khiển phép hiệu chỉnh).
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsNewShop)]
#[serde(deny_unknown_fields)]
struct NewShop {
    /// 1–200 ký tự; không trùng tên quán khác (không phân biệt hoa thường).
    name: String,
    /// Mặc định `false`.
    #[serde(default)]
    is_own: Option<bool>,
    /// 0,0001–100; mặc định 1.
    #[serde(default)]
    multiplier: Option<f64>,
    /// Mặc định `batch` (an toàn khi chưa biết).
    #[serde(default)]
    delivery: Option<Delivery>,
    /// Tối đa 2000 ký tự.
    #[serde(default)]
    note: Option<String>,
}

/// Thay đổi một quán: chỉ gửi trường cần đổi (ít nhất một); `note: null` để
/// xoá ghi chú. `archived: true` lưu trữ quán (không xoá: số liệu cũ giữ nguyên).
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsShopChange)]
#[serde(deny_unknown_fields)]
struct ShopChange {
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = String, required = false)]
    name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = bool, required = false)]
    is_own: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = f64, required = false)]
    multiplier: Option<f64>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Delivery, required = false)]
    delivery: Option<Delivery>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, required = false)]
    note: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = bool, required = false)]
    archived: Option<bool>,
}

/// Danh sách quán, mới tạo trước (`rivals.read`).
#[utoipa::path(
    get,
    path = "/rivals/shops",
    operation_id = "rivals_list_shops",
    tag = "rivals",
    params(PageQuery, ShopListQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Paged<Shop>)),
)]
async fn list_shops(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiQuery(q): ApiQuery<PageQuery>,
    ApiQuery(f): ApiQuery<ShopListQuery>,
) -> ApiResult<Data> {
    auth.require(&READ)?;
    let after: Option<Uuid> = q.after()?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let rows = repo::list_shops(tx.conn(), auth.enterprise_id(), f.archived, after, q.fetch()).await?;
    tx.rollback().await?;
    Ok(Page::new(rows, &q, |r| r.id)?.into_data())
}

/// Thêm quán (`rivals.write`; quán mình hoặc hệ số cần `rivals.manage`).
#[utoipa::path(
    post,
    path = "/rivals/shops",
    operation_id = "rivals_create_shop",
    tag = "rivals",
    request_body = NewShop,
    security(("bearer" = [])),
    responses((status = 201, description = "Đã tạo", body = Envelope<Shop>)),
)]
async fn create_shop(State(state): State<ModuleState>, auth: Auth, ApiJson(b): ApiJson<NewShop>) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    if b.is_own == Some(true) || b.multiplier.is_some() {
        auth.require(&MANAGE)?;
    }
    let name = check_name("name", &b.name)?;
    let note = check_note("note", b.note.as_deref())?;
    let multiplier = match b.multiplier {
        Some(m) => check_number("multiplier", m, MIN_FACTOR, 100.0, true)?,
        None => 1.0,
    };
    let delivery = b.delivery.unwrap_or(Delivery::Batch);
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let count = repo::lock_shop_count(tx.conn(), ent).await?;
    if count.active >= MAX_SHOPS {
        return Err(Problem::conflict(
            "RIVALS.SHOP_LIMIT",
            format!("Mỗi doanh nghiệp theo dõi tối đa {MAX_SHOPS} quán. Hãy lưu trữ quán không còn theo dõi."),
        )
        .into());
    }
    if count.total >= MAX_SHOPS_TOTAL {
        return Err(Problem::conflict(
            "RIVALS.SHOP_LIMIT",
            format!(
                "Mỗi doanh nghiệp có tối đa {MAX_SHOPS_TOTAL} quán kể cả quán đã lưu trữ. Hãy khôi phục một quán cũ \
                 thay vì thêm quán mới."
            ),
        )
        .into());
    }
    let new = repo::NewShop {
        name: &name,
        is_own: b.is_own.unwrap_or(false),
        multiplier,
        delivery: delivery.as_str(),
        note,
    };
    let shop = repo::insert_shop(tx.conn(), ent, auth.user_id(), &new)
        .await
        .map_err(name_taken)?;
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.shop_create", Outcome::Success)
            .target("rivals_shop", shop.id),
    )
    .await?;
    tx.commit().await?;
    Ok(created(shop))
}

/// Một quán (`rivals.read`).
#[utoipa::path(
    get,
    path = "/rivals/shops/{id}",
    operation_id = "rivals_get_shop",
    tag = "rivals",
    params(("id" = Uuid, Path, description = "Mã quán")),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Shop>)),
)]
async fn get_shop(State(state): State<ModuleState>, auth: Auth, ApiPath(id): ApiPath<Uuid>) -> ApiResult<Data> {
    auth.require(&READ)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let shop = repo::get_shop(tx.conn(), auth.enterprise_id(), id).await?;
    tx.rollback().await?;
    Ok(data(shop.ok_or_else(shop_not_found)?))
}

/// Sửa, lưu trữ hay khôi phục một quán (`rivals.write`; `is_own`, `multiplier`
/// cần `rivals.manage`). Không bỏ được cờ quán mình khi quán còn số khách thật.
#[utoipa::path(
    patch,
    path = "/rivals/shops/{id}",
    operation_id = "rivals_update_shop",
    tag = "rivals",
    params(("id" = Uuid, Path, description = "Mã quán")),
    request_body = ShopChange,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Shop>)),
)]
async fn update_shop(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<ShopChange>,
) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    if b.is_own.is_some() || b.multiplier.is_some() {
        auth.require(&MANAGE)?;
    }
    let fields: Vec<&str> = [
        b.name.as_ref().map(|_| "name"),
        b.is_own.map(|_| "is_own"),
        b.multiplier.map(|_| "multiplier"),
        b.delivery.map(|_| "delivery"),
        b.note.as_ref().map(|_| "note"),
        b.archived.map(|_| "archived"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if fields.is_empty() {
        return Err(Problem::validation("VALIDATION.EMPTY_CHANGE", "Không có trường nào cần đổi.").into());
    }
    let name = b.name.as_deref().map(|n| check_name("name", n)).transpose()?;
    let note = match &b.note {
        Some(n) => Some(check_note("note", n.as_deref())?),
        None => None,
    };
    let multiplier = b
        .multiplier
        .map(|m| check_number("multiplier", m, MIN_FACTOR, 100.0, true))
        .transpose()?;
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    // Khoá dòng quán: ghi số liệu theo ngày cũng khoá dòng này, nên kiểm "quán
    // mình" ở hai phía không chạy đua.
    let current = repo::lock_shops(tx.conn(), ent, &[id])
        .await?
        .pop()
        .ok_or_else(shop_not_found)?;
    if b.is_own == Some(false) && current.is_own && repo::shop_has_customers(tx.conn(), ent, id).await? {
        return Err(Problem::conflict(
            "RIVALS.SHOP_HAS_CUSTOMERS",
            "Quán còn số khách thật đã ghi; xoá các số khách đó trước khi bỏ đánh dấu quán mình.",
        )
        .into());
    }
    if b.archived == Some(false) && current.archived && repo::lock_shop_count(tx.conn(), ent).await?.active >= MAX_SHOPS
    {
        return Err(Problem::conflict(
            "RIVALS.SHOP_LIMIT",
            format!("Mỗi doanh nghiệp theo dõi tối đa {MAX_SHOPS} quán."),
        )
        .into());
    }
    let patch = ShopPatch {
        name: name.as_deref(),
        is_own: b.is_own,
        multiplier,
        delivery: b.delivery.map(Delivery::as_str),
        note,
        archived: b.archived,
    };
    let shop = repo::update_shop(tx.conn(), ent, id, &patch)
        .await
        .map_err(name_taken)?
        .ok_or_else(shop_not_found)?;
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.shop_update", Outcome::Success)
            .target("rivals_shop", shop.id)
            .details(json!({ "fields": fields })),
    )
    .await?;
    tx.commit().await?;
    Ok(data(shop))
}

// ---------------------------------------------------------------- Số liệu theo ngày

/// Số liệu một quán trong ngày.
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsEntryInput)]
#[serde(deny_unknown_fields)]
struct EntryInput {
    shop_id: Uuid,
    /// Số túi đá nhận trong ngày, 0–100000. Ghi 0 khi biết quán không nhận đá hôm đó.
    bags: i32,
    /// Số khách thật, 0–100000; chỉ cho quán mình.
    #[serde(default)]
    customers: Option<i32>,
    /// Tối đa 2000 ký tự.
    #[serde(default)]
    note: Option<String>,
}

/// Số liệu của một ngày, mỗi quán tối đa một dòng. Ghi đè số liệu đã có của quán đó ngày đó.
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsDayInput)]
#[serde(deny_unknown_fields)]
struct DayInput {
    /// 1–100 dòng.
    entries: Vec<EntryInput>,
}

/// Các dòng đã ghi của một ngày.
#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = RivalsDay)]
struct DayOutput {
    day: NaiveDate,
    entries: Vec<DailyRow>,
}

fn check_count(field: &str, v: i32) -> Result<i32, Problem> {
    if (0..=100_000).contains(&v) {
        Ok(v)
    } else {
        Err(field_error(field, "RANGE", "Giá trị từ 0 tới 100000."))
    }
}

fn check_day(day: NaiveDate) -> Result<NaiveDate, Problem> {
    if day < ymd(FIRST_DAY) || day > latest_day() {
        return Err(Problem::validation(
            "RIVALS.DAY_OUT_OF_RANGE",
            "Chỉ ghi số liệu từ năm 2000 tới hôm nay.",
        ));
    }
    Ok(day)
}

fn check_weather_day(day: NaiveDate) -> Result<NaiveDate, Problem> {
    if day < ymd(WEATHER_FIRST_DAY) || day > latest_day() {
        return Err(Problem::validation(
            "RIVALS.DAY_OUT_OF_RANGE",
            "Thời tiết nhận từ 1940-01-01 tới hôm nay.",
        ));
    }
    Ok(day)
}

/// Ghi số liệu một ngày (`rivals.write`).
#[utoipa::path(
    post,
    path = "/rivals/days/{day}",
    operation_id = "rivals_save_day",
    tag = "rivals",
    params(("day" = NaiveDate, Path, description = "Ngày (YYYY-MM-DD)")),
    request_body = DayInput,
    security(("bearer" = [])),
    responses((status = 200, description = "Đã ghi", body = Envelope<DayOutput>)),
)]
async fn save_day(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(day): ApiPath<NaiveDate>,
    ApiJson(b): ApiJson<DayInput>,
) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    let day = check_day(day)?;
    if b.entries.is_empty() || b.entries.len() > 100 {
        return Err(field_error("entries", "LENGTH", "Gửi 1–100 dòng.").into());
    }
    let mut seen = BTreeSet::new();
    for (i, e) in b.entries.iter().enumerate() {
        if !seen.insert(e.shop_id) {
            return Err(field_error(&format!("entries[{i}].shop_id"), "DUPLICATE", "Mỗi quán một dòng.").into());
        }
        check_count(&format!("entries[{i}].bags"), e.bags)?;
        if let Some(c) = e.customers {
            check_count(&format!("entries[{i}].customers"), c)?;
        }
        check_note(&format!("entries[{i}].note"), e.note.as_deref())?;
    }
    let ent = auth.enterprise_id();
    let ids: Vec<Uuid> = seen.into_iter().collect();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let shops: HashMap<Uuid, Shop> = repo::lock_shops(tx.conn(), ent, &ids)
        .await?
        .into_iter()
        .map(|s| (s.id, s))
        .collect();
    for (i, e) in b.entries.iter().enumerate() {
        let field = format!("entries[{i}].shop_id");
        let Some(shop) = shops.get(&e.shop_id) else {
            return Err(shop_not_found()
                .with_field(field, "NOT_FOUND", "Không tìm thấy quán.")
                .into());
        };
        if shop.archived {
            return Err(
                Problem::conflict("RIVALS.SHOP_ARCHIVED", "Quán đã lưu trữ không nhận số liệu mới.")
                    .with_field(field, "ARCHIVED", "Quán đã lưu trữ.")
                    .into(),
            );
        }
        if e.customers.is_some() && !shop.is_own {
            return Err(
                Problem::validation("RIVALS.CUSTOMERS_OWN_ONLY", "Chỉ ghi số khách thật cho quán của mình.")
                    .with_field(format!("entries[{i}].customers"), "OWN_ONLY", "Chỉ quán mình.")
                    .into(),
            );
        }
    }
    let mut out = Vec::with_capacity(b.entries.len());
    for e in &b.entries {
        let input = repo::DailyInput {
            shop: e.shop_id,
            day,
            bags: e.bags,
            customers: e.customers,
            note: check_note("note", e.note.as_deref())?,
        };
        out.push(repo::upsert_daily(tx.conn(), ent, auth.user_id(), &input).await?);
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.day_save", Outcome::Success)
            .details(json!({ "day": day, "count": out.len(), "shops": ids })),
    )
    .await?;
    tx.commit().await?;
    Ok(data(DayOutput { day, entries: out }))
}

/// Xoá số liệu của một quán một ngày (`rivals.write`): ngày đó thành "không biết".
#[utoipa::path(
    delete,
    path = "/rivals/days/{day}/shops/{shop_id}",
    operation_id = "rivals_delete_entry",
    tag = "rivals",
    params(
        ("day" = NaiveDate, Path, description = "Ngày (YYYY-MM-DD)"),
        ("shop_id" = Uuid, Path, description = "Mã quán"),
    ),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xoá")),
)]
async fn delete_entry(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath((day, shop_id)): ApiPath<(NaiveDate, Uuid)>,
) -> ApiResult<StatusCode> {
    auth.require(&WRITE)?;
    let day = check_day(day)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    if !repo::delete_daily(tx.conn(), auth.enterprise_id(), shop_id, day).await? {
        return Err(Problem::not_found("RIVALS.ENTRY_NOT_FOUND", "Quán chưa có số liệu ngày này.").into());
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.day_delete", Outcome::Success)
            .target("rivals_shop", shop_id)
            .details(json!({ "day": day })),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- Bảng, phân tích, tệp xuất

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
struct RangeQuery {
    /// Ngày đầu (YYYY-MM-DD).
    from: NaiveDate,
    /// Ngày cuối, tính cả ngày này.
    to: NaiveDate,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
struct AnalysisQuery {
    /// Ngày đầu (YYYY-MM-DD).
    from: NaiveDate,
    /// Ngày cuối, tính cả ngày này; tối đa 366 ngày.
    to: NaiveDate,
    /// Chỉ phân tích quán này; bỏ trống là mọi quán.
    #[serde(default)]
    shop_id: Option<Uuid>,
}

/// Tỉ lệ hiệu chỉnh và tỉ lệ đang dùng (RULE-RIVALS-01, 02).
async fn ratio(
    c: &mut PgConnection,
    ent: Uuid,
    shops: &[Shop],
) -> Result<(SettingsRow, Calibrated, Effective), Problem> {
    let settings = repo::settings(&mut *c, ent, false).await?;
    let own = repo::own_entries(c, ent).await?;
    let mult: HashMap<Uuid, f64> = shops.iter().map(|s| (s.id, s.multiplier)).collect();
    let cal = calc::calibrate(&own, &mult);
    let eff = calc::effective(RatioMode::parse(&settings.ratio_mode), settings.manual_ratio, &cal);
    Ok((settings, cal, eff))
}

async fn load(c: &mut PgConnection, ent: Uuid, from: NaiveDate, to: NaiveDate) -> Result<Loaded, Problem> {
    let (a, b) = report::span(from, to);
    let shops = repo::all_shops(&mut *c, ent).await?;
    let daily = repo::daily_between(&mut *c, ent, a, b).await?;
    let weather = repo::weather_between(&mut *c, ent, a, b).await?;
    let factors = repo::factors_between(&mut *c, ent, a, b).await?;
    let (_, _, ratio) = ratio(c, ent, &shops).await?;
    Ok(Loaded {
        from,
        to,
        shops,
        daily,
        weather,
        factors,
        ratio,
    })
}

/// Bảng số đá và khách ước tính theo ngày, theo tuần (`rivals.read`; tối đa 93 ngày).
#[utoipa::path(
    get,
    path = "/rivals/board",
    operation_id = "rivals_board",
    tag = "rivals",
    params(RangeQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Board>)),
)]
async fn board(State(state): State<ModuleState>, auth: Auth, ApiQuery(q): ApiQuery<RangeQuery>) -> ApiResult<Data> {
    auth.require(&READ)?;
    check_range(q.from, q.to, BOARD_MAX_DAYS)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let l = load(tx.conn(), auth.enterprise_id(), q.from, q.to).await?;
    tx.rollback().await?;
    let board = tokio::task::spawn_blocking(move || report::board(&l))
        .await
        .map_err(Problem::internal)?;
    Ok(data(board))
}

/// Phân tích yếu tố ảnh hưởng (`rivals.read`; tối đa 366 ngày).
#[utoipa::path(
    get,
    path = "/rivals/analysis",
    operation_id = "rivals_analysis",
    tag = "rivals",
    params(AnalysisQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Analysis>)),
)]
async fn analysis(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiQuery(q): ApiQuery<AnalysisQuery>,
) -> ApiResult<Data> {
    auth.require(&READ)?;
    check_range(q.from, q.to, LONG_MAX_DAYS)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let l = load(tx.conn(), auth.enterprise_id(), q.from, q.to).await?;
    tx.rollback().await?;
    if let Some(id) = q.shop_id {
        if !l.shops.iter().any(|s| s.id == id) {
            return Err(shop_not_found()
                .with_field("shop_id", "NOT_FOUND", "Không tìm thấy quán.")
                .into());
        }
    }
    let a = tokio::task::spawn_blocking(move || report::analysis(&l, q.shop_id))
        .await
        .map_err(Problem::internal)?;
    Ok(data(a))
}

/// Tệp Excel (OpenAPI: chuỗi nhị phân).
#[derive(utoipa::ToSchema)]
#[schema(as = RivalsXlsx, value_type = String, format = Binary)]
#[allow(dead_code)]
struct XlsxFile(Vec<u8>);

/// Xuất bảng và phân tích ra tệp Excel (`rivals.read`; tối đa 93 ngày). Lượt
/// xuất được ghi nhật ký kiểm toán (dữ liệu rời khỏi hệ thống).
#[utoipa::path(
    get,
    path = "/rivals/export",
    operation_id = "rivals_export",
    tag = "rivals",
    params(RangeQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Tệp Excel", content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", body = XlsxFile)),
)]
async fn export(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> ApiResult<Response> {
    auth.require(&READ)?;
    let days = check_range(q.from, q.to, BOARD_MAX_DAYS)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let l = load(tx.conn(), auth.enterprise_id(), q.from, q.to).await?;
    tx.rollback().await?;
    // Dựng tệp ngoài giao dịch (không giữ kết nối trong lúc tính), rồi ghi lượt xuất.
    let at = Utc::now();
    let bytes = tokio::task::spawn_blocking(move || {
        let board = report::board(&l);
        let analysis = report::analysis(&l, None);
        crate::xlsx::build(&board, &analysis, at)
    })
    .await
    .map_err(Problem::internal)??;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.export", Outcome::Success)
            .details(json!({ "range_days": days })),
    )
    .await?;
    tx.commit().await?;
    // Tên tệp chỉ có chữ số và ASCII cố định: không đưa tên doanh nghiệp vào header.
    let filename = format!("rivals-{}-{}.xlsx", q.from.format("%Y%m%d"), q.to.format("%Y%m%d"));
    Ok((
        [
            (header::CONTENT_TYPE, XLSX.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        bytes,
    )
        .into_response())
}

// ---------------------------------------------------------------- Yếu tố

#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsFactorInput)]
#[serde(deny_unknown_fields)]
struct FactorBody {
    kind: FactorKind,
    /// 1–200 ký tự.
    name: String,
    /// Từ 2000-01-01.
    start_day: NaiveDate,
    /// Không trước `start_day`, tới 2100-12-31; khoảng tối đa 366 ngày.
    end_day: NaiveDate,
    /// Chỉ áp cho quán này; bỏ trống là mọi quán.
    #[serde(default)]
    shop_id: Option<Uuid>,
    #[serde(default)]
    note: Option<String>,
}

fn check_factor(b: &FactorBody) -> Result<String, Problem> {
    let name = check_name("name", &b.name)?;
    check_note("note", b.note.as_deref())?;
    if b.start_day < ymd(FIRST_DAY) || b.end_day > ymd(LAST_DAY) {
        return Err(field_error(
            "start_day",
            "RANGE",
            "Yếu tố nằm trong 2000-01-01..2100-12-31.",
        ));
    }
    let days = (b.end_day - b.start_day).num_days();
    if !(0..=365).contains(&days) {
        return Err(field_error(
            "end_day",
            "RANGE",
            "Không trước ngày bắt đầu, khoảng tối đa 366 ngày.",
        ));
    }
    Ok(name)
}

async fn check_factor_shop(c: &mut PgConnection, ent: Uuid, shop: Option<Uuid>) -> Result<(), Problem> {
    if let Some(id) = shop {
        if repo::get_shop(c, ent, id).await?.is_none() {
            return Err(shop_not_found().with_field("shop_id", "NOT_FOUND", "Không tìm thấy quán."));
        }
    }
    Ok(())
}

fn factor_not_found() -> Problem {
    Problem::not_found("RIVALS.FACTOR_NOT_FOUND", "Không tìm thấy yếu tố này.")
}

fn factor_limit() -> Problem {
    Problem::conflict(
        "RIVALS.FACTOR_LIMIT",
        format!("Mỗi doanh nghiệp có tối đa {MAX_FACTORS} yếu tố."),
    )
}

/// Sau khi ghi (cùng giao dịch): không ngày nào trong `from..=to` có quá
/// [`MAX_FACTORS_PER_DAY`] yếu tố chồng lên nhau; có thì người gọi huỷ giao dịch.
async fn check_factor_overlap(c: &mut PgConnection, ent: Uuid, from: NaiveDate, to: NaiveDate) -> Result<(), Problem> {
    if let Some(day) = repo::crowded_factor_day(c, ent, from, to, MAX_FACTORS_PER_DAY).await? {
        return Err(Problem::conflict(
            "RIVALS.FACTOR_OVERLAP_LIMIT",
            format!("Ngày {day} đã có {MAX_FACTORS_PER_DAY} yếu tố; ẩn hay gộp bớt trước khi thêm."),
        ));
    }
    Ok(())
}

/// Yếu tố giao khoảng ngày (`rivals.read`; tối đa 366 ngày).
#[utoipa::path(
    get,
    path = "/rivals/factors",
    operation_id = "rivals_list_factors",
    tag = "rivals",
    params(RangeQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Vec<Factor>>)),
)]
async fn list_factors(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> ApiResult<Data> {
    auth.require(&READ)?;
    check_range(q.from, q.to, LONG_MAX_DAYS)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let rows = repo::factors_between(tx.conn(), auth.enterprise_id(), q.from, q.to).await?;
    tx.rollback().await?;
    Ok(data(rows))
}

/// Thêm yếu tố: khuyến mãi, sự kiện, ngày lễ Việt Nam… (`rivals.write`).
#[utoipa::path(
    post,
    path = "/rivals/factors",
    operation_id = "rivals_create_factor",
    tag = "rivals",
    request_body = FactorBody,
    security(("bearer" = [])),
    responses((status = 201, description = "Đã tạo", body = Envelope<Factor>)),
)]
async fn create_factor(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiJson(b): ApiJson<FactorBody>,
) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    let name = check_factor(&b)?;
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    check_factor_shop(tx.conn(), ent, b.shop_id).await?;
    if repo::lock_factor_count(tx.conn(), ent).await? >= MAX_FACTORS {
        return Err(factor_limit().into());
    }
    let input = FactorInput {
        kind: b.kind,
        name: &name,
        start_day: b.start_day,
        end_day: b.end_day,
        shop_id: b.shop_id,
        note: check_note("note", b.note.as_deref())?,
    };
    let f = repo::insert_factor(tx.conn(), ent, auth.user_id(), &input).await?;
    check_factor_overlap(tx.conn(), ent, f.start_day, f.end_day).await?;
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.factor_create", Outcome::Success)
            .target("rivals_factor", f.id),
    )
    .await?;
    tx.commit().await?;
    Ok(created(f))
}

/// Thay nội dung một yếu tố (`rivals.write`). Dòng hệ thống sinh vẫn giữ khoá
/// sinh: lần sinh lại không tạo dòng trùng.
#[utoipa::path(
    put,
    path = "/rivals/factors/{id}",
    operation_id = "rivals_replace_factor",
    tag = "rivals",
    params(("id" = Uuid, Path, description = "Mã yếu tố")),
    request_body = FactorBody,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Factor>)),
)]
async fn replace_factor(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<FactorBody>,
) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    let name = check_factor(&b)?;
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    // Cùng khoá với lần thêm và lần sinh: kiểm trần chồng ngày sau khi ghi chỉ
    // đúng khi các lần ghi yếu tố của pháp nhân chạy tuần tự.
    repo::lock_factor_count(tx.conn(), ent).await?;
    repo::get_factor(tx.conn(), ent, id)
        .await?
        .ok_or_else(factor_not_found)?;
    check_factor_shop(tx.conn(), ent, b.shop_id).await?;
    let input = FactorInput {
        kind: b.kind,
        name: &name,
        start_day: b.start_day,
        end_day: b.end_day,
        shop_id: b.shop_id,
        note: check_note("note", b.note.as_deref())?,
    };
    let f = repo::replace_factor(tx.conn(), ent, id, &input)
        .await?
        .ok_or_else(factor_not_found)?;
    check_factor_overlap(tx.conn(), ent, f.start_day, f.end_day).await?;
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.factor_update", Outcome::Success)
            .target("rivals_factor", f.id),
    )
    .await?;
    tx.commit().await?;
    Ok(data(f))
}

/// Xoá một yếu tố (`rivals.write`). Ngày lễ hệ thống sinh chỉ bị ẩn: lần sinh
/// lại không tạo lại.
#[utoipa::path(
    delete,
    path = "/rivals/factors/{id}",
    operation_id = "rivals_delete_factor",
    tag = "rivals",
    params(("id" = Uuid, Path, description = "Mã yếu tố")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xoá")),
)]
async fn delete_factor(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    auth.require(&WRITE)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    if !repo::delete_factor(tx.conn(), auth.enterprise_id(), id).await? {
        return Err(factor_not_found().into());
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.factor_delete", Outcome::Success)
            .target("rivals_factor", id),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsGenerateInput)]
#[serde(deny_unknown_fields)]
struct GenerateBody {
    /// 2016–2099.
    year: i32,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = RivalsGenerated)]
struct Generated {
    year: i32,
    /// Số dòng mới thêm.
    added: usize,
    /// Số dòng đã có (kể cả đã sửa hay đã ẩn), không thêm lại.
    existing: usize,
}

/// Sinh ngày lễ Nhật của năm và hai kỳ nghỉ bắt đầu trong năm (Obon, năm mới)
/// thành yếu tố (`rivals.write`, RULE-RIVALS-09). Chạy lại không tạo trùng.
#[utoipa::path(
    post,
    path = "/rivals/factors/generate",
    operation_id = "rivals_generate_factors",
    tag = "rivals",
    request_body = GenerateBody,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Generated>)),
)]
async fn generate_factors(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiJson(b): ApiJson<GenerateBody>,
) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    let unsupported = || {
        Problem::validation(
            "RIVALS.YEAR_UNSUPPORTED",
            format!("Chỉ sinh được năm {}–{}.", holidays::FIRST_YEAR, holidays::LAST_YEAR),
        )
        .with_field("year", "RANGE", "Năm ngoài khoảng hỗ trợ.")
    };
    let (Some(days), Some(breaks)) = (holidays::japan(b.year), holidays::japanese_breaks(b.year)) else {
        return Err(unsupported().into());
    };
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let all: Vec<(FactorKind, holidays::Holiday)> = days
        .into_iter()
        .map(|h| (FactorKind::JpHoliday, h))
        .chain(breaks.into_iter().map(|h| (FactorKind::JpBreak, h)))
        .collect();
    let count = repo::lock_factor_count(tx.conn(), ent).await?;
    let keys: Vec<String> = all.iter().map(|(_, h)| h.key.clone()).collect();
    let new = all.len() as i64 - repo::existing_rule_keys(tx.conn(), ent, &keys).await?;
    if count + new > MAX_FACTORS {
        return Err(factor_limit().into());
    }
    let mut added = 0;
    for (kind, h) in &all {
        if repo::insert_generated(tx.conn(), ent, auth.user_id(), *kind, h).await? {
            added += 1;
        }
    }
    if let (Some(a), Some(z)) = (
        all.iter().map(|(_, h)| h.start).min(),
        all.iter().map(|(_, h)| h.end).max(),
    ) {
        check_factor_overlap(tx.conn(), ent, a, z).await?;
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.factors_generate", Outcome::Success)
            .details(json!({ "year": b.year, "count": added })),
    )
    .await?;
    tx.commit().await?;
    Ok(data(Generated {
        year: b.year,
        added,
        existing: all.len() - added,
    }))
}

// ---------------------------------------------------------------- Cài đặt

/// Vị trí lấy thời tiết.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsPlace)]
#[serde(deny_unknown_fields)]
struct PlaceBody {
    /// Tên hiển thị, 1–200 ký tự.
    name: String,
    /// −90..90.
    latitude: f64,
    /// −180..180.
    longitude: f64,
    /// Múi giờ IANA, ví dụ `Asia/Ho_Chi_Minh`.
    timezone: String,
}

/// Cài đặt và tỉ lệ đang dùng.
#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = RivalsSettings)]
struct SettingsOutput {
    ratio_mode: RatioMode,
    /// Số khách trên một túi do người quản lý đặt.
    manual_ratio: Option<f64>,
    place: Option<PlaceBody>,
    /// Nguồn thời tiết tự động đang bật trên máy chủ.
    weather_enabled: bool,
    weather_refreshed_at: Option<chrono::DateTime<Utc>>,
    /// Kết quả hiệu chỉnh từ số khách thật của quán mình.
    calibration: Calibrated,
    /// Tỉ lệ đang dùng, và lý do khi khác cách đã chọn.
    effective: Effective,
    weather_source: Option<String>,
}

fn settings_output(s: &SettingsRow, cal: Calibrated, eff: Effective, state: &ModuleState) -> SettingsOutput {
    let place = match (&s.place_name, s.latitude, s.longitude, &s.timezone) {
        (Some(n), Some(lat), Some(lon), Some(tz)) => Some(PlaceBody {
            name: n.clone(),
            latitude: lat,
            longitude: lon,
            timezone: tz.clone(),
        }),
        _ => None,
    };
    SettingsOutput {
        ratio_mode: RatioMode::parse(&s.ratio_mode),
        manual_ratio: s.manual_ratio,
        place,
        weather_enabled: state.service::<Weather>().is_some(),
        weather_refreshed_at: s.weather_refreshed_at,
        calibration: cal,
        effective: eff,
        weather_source: attribution(state).map(String::from),
    }
}

/// Cài đặt của pháp nhân và tỉ lệ đang dùng (`rivals.read`).
#[utoipa::path(
    get,
    path = "/rivals/settings",
    operation_id = "rivals_get_settings",
    tag = "rivals",
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<SettingsOutput>)),
)]
async fn get_settings(State(state): State<ModuleState>, auth: Auth) -> ApiResult<Data> {
    auth.require(&READ)?;
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let shops = repo::all_shops(tx.conn(), ent).await?;
    let (s, cal, eff) = ratio(tx.conn(), ent, &shops).await?;
    tx.rollback().await?;
    Ok(data(settings_output(&s, cal, eff, &state)))
}

/// Thay đổi cài đặt: chỉ gửi trường cần đổi. `manual_ratio: null` xoá tỉ lệ tự
/// đặt; `place: null` bỏ vị trí. Đổi vị trí xoá thời tiết đã lấy từ nguồn của
/// vị trí cũ (dòng sửa tay giữ lại).
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsSettingsChange)]
#[serde(deny_unknown_fields)]
struct SettingsChange {
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = RatioMode, required = false)]
    ratio_mode: Option<RatioMode>,
    /// 0,0001–1000.
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<f64>, required = false)]
    manual_ratio: Option<Option<f64>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<PlaceBody>, required = false)]
    place: Option<Option<PlaceBody>>,
}

/// Sửa cài đặt (`rivals.manage`).
#[utoipa::path(
    patch,
    path = "/rivals/settings",
    operation_id = "rivals_update_settings",
    tag = "rivals",
    request_body = SettingsChange,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<SettingsOutput>)),
)]
async fn update_settings(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiJson(b): ApiJson<SettingsChange>,
) -> ApiResult<Data> {
    auth.require(&MANAGE)?;
    let fields: Vec<&str> = [
        b.ratio_mode.map(|_| "ratio_mode"),
        b.manual_ratio.map(|_| "manual_ratio"),
        b.place.as_ref().map(|_| "place"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if fields.is_empty() {
        return Err(Problem::validation("VALIDATION.EMPTY_CHANGE", "Không có trường nào cần đổi.").into());
    }
    if let Some(Some(r)) = b.manual_ratio {
        check_number("manual_ratio", r, MIN_FACTOR, 1000.0, true)?;
    }
    let place = match &b.place {
        Some(Some(p)) => {
            let name = check_name("place.name", &p.name)?;
            check_number("place.latitude", p.latitude, -90.0, 90.0, true)?;
            check_number("place.longitude", p.longitude, -180.0, 180.0, true)?;
            if !weather::valid_timezone(&p.timezone) {
                return Err(field_error(
                    "place.timezone",
                    "FORMAT",
                    "Múi giờ có trong cơ sở dữ liệu IANA, ví dụ Asia/Ho_Chi_Minh.",
                )
                .into());
            }
            Some(Some((name, p.latitude, p.longitude, p.timezone.clone())))
        }
        Some(None) => Some(None),
        None => None,
    };
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    // Có dòng rồi mới khoá được: hai lần sửa đầu tiên cùng lúc không chạy đua.
    repo::ensure_settings(tx.conn(), ent).await?;
    let old = repo::settings(tx.conn(), ent, true).await?;
    let mut new = old.clone();
    if let Some(m) = b.ratio_mode {
        new.ratio_mode = m.as_str().into();
    }
    if let Some(r) = b.manual_ratio {
        new.manual_ratio = r;
    }
    if let Some(p) = place {
        let (name, lat, lon, tz) = match p {
            Some((n, lat, lon, tz)) => (Some(n), Some(lat), Some(lon), Some(tz)),
            None => (None, None, None, None),
        };
        new.place_name = name;
        new.latitude = lat;
        new.longitude = lon;
        new.timezone = tz;
    }
    if RatioMode::parse(&new.ratio_mode) == RatioMode::Manual && new.manual_ratio.is_none() {
        return Err(field_error("manual_ratio", "REQUIRED", "Chọn tỉ lệ tự đặt thì cần nhập tỉ lệ.").into());
    }
    let saved = repo::save_settings(tx.conn(), ent, auth.user_id(), &new).await?;
    // So sau khi lưu: cột NUMERIC làm tròn toạ độ, so giá trị đã lưu mới đúng.
    let moved = (saved.latitude, saved.longitude, &saved.timezone) != (old.latitude, old.longitude, &old.timezone);
    if moved {
        repo::forget_fetched_weather(tx.conn(), ent).await?;
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.settings_update", Outcome::Success)
            .details(json!({ "fields": fields })),
    )
    .await?;
    let shops = repo::all_shops(tx.conn(), ent).await?;
    let (s, cal, eff) = ratio(tx.conn(), ent, &shops).await?;
    tx.commit().await?;
    Ok(data(settings_output(&s, cal, eff, &state)))
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
struct PlaceQuery {
    /// Chữ tự do 2–100 ký tự, gửi nguyên văn tới nguồn thời tiết: chỉ nhập tên
    /// thành phố, không nhập thông tin khác.
    q: String,
}

/// Một kết quả tìm vị trí.
#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = RivalsPlaceHit)]
struct PlaceHitOutput {
    name: String,
    /// Tỉnh, vùng.
    admin: Option<String>,
    country: Option<String>,
    latitude: f64,
    longitude: f64,
    timezone: String,
}

impl From<PlaceHit> for PlaceHitOutput {
    fn from(h: PlaceHit) -> Self {
        PlaceHitOutput {
            name: h.name,
            admin: h.admin,
            country: h.country,
            latitude: h.latitude,
            longitude: h.longitude,
            timezone: h.timezone,
        }
    }
}

/// Tìm toạ độ theo tên thành phố (`rivals.manage`; cần nguồn thời tiết đang bật).
/// Mỗi pháp nhân tối đa 20 lần mỗi 10 phút; mỗi lần gửi đi được ghi nhật ký
/// kiểm toán (không ghi chữ đã tìm).
#[utoipa::path(
    get,
    path = "/rivals/places",
    operation_id = "rivals_search_places",
    tag = "rivals",
    params(PlaceQuery),
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Vec<PlaceHitOutput>>)),
)]
async fn search_places(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiQuery(q): ApiQuery<PlaceQuery>,
) -> ApiResult<Data> {
    auth.require(&MANAGE)?;
    let source = weather_service(&state)?;
    let query: String = q.q.nfc().collect::<String>().trim().to_string();
    check_place_query(&query)?;
    let ent = auth.enterprise_id();
    let mut tx = state.db().tenant(auth.tenant()).await?;
    if let Some(wait) = repo::claim_place_search(tx.conn(), ent, PLACES_WINDOW_S, PLACES_MAX).await? {
        return Err(Problem::rate_limited(
            "RIVALS.PLACES_TOO_MANY",
            "Đã tìm địa điểm nhiều lần; thử lại sau ít phút.",
            u32::try_from(wait).unwrap_or(1),
        )
        .into());
    }
    audit::record(tx.conn(), &auth.audit("rivals.places_search", Outcome::Success)).await?;
    tx.commit().await?;
    let hits = source.places(&query).await?;
    Ok(data(hits.into_iter().map(PlaceHitOutput::from).collect::<Vec<_>>()))
}

// ---------------------------------------------------------------- Thời tiết

#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsRefreshInput)]
#[serde(deny_unknown_fields)]
struct RefreshBody {
    /// Từ 1940-01-01.
    from: NaiveDate,
    /// Tới hôm nay theo giờ của vị trí (chỉ số liệu đã xảy ra); khoảng tối đa 366 ngày.
    to: NaiveDate,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = RivalsRefreshed)]
struct Refreshed {
    from: NaiveDate,
    to: NaiveDate,
    /// Số ngày đã ghi từ nguồn.
    stored: usize,
    /// Số ngày nguồn có nhưng giữ nguyên vì đã sửa tay.
    kept_manual: usize,
    /// Số ngày còn tạm (vài ngày gần đây, nguồn còn hiệu chỉnh): làm mới lại sau để lấy số chính thức.
    provisional: usize,
}

fn place_of(s: &SettingsRow) -> Option<Place> {
    Some(Place {
        latitude: s.latitude?,
        longitude: s.longitude?,
        timezone: s.timezone.clone()?,
    })
}

/// Lấy thời tiết từ nguồn cho một khoảng ngày (`rivals.manage`). Gọi nguồn khi
/// không giữ giao dịch nào; ghi lại chỉ khi vị trí chưa đổi trong lúc chờ.
/// Mỗi pháp nhân tối đa một lần mỗi 30 giây. Nhật ký kiểm toán ghi cả lần gửi đi
/// (`rivals.weather_fetch`) và lần ghi số liệu (`rivals.weather_refresh`).
#[utoipa::path(
    post,
    path = "/rivals/weather/refresh",
    operation_id = "rivals_refresh_weather",
    tag = "rivals",
    request_body = RefreshBody,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<Refreshed>)),
)]
async fn refresh_weather(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiJson(b): ApiJson<RefreshBody>,
) -> ApiResult<Data> {
    auth.require(&MANAGE)?;
    let source = weather_service(&state)?;
    let days = check_range(b.from, b.to, LONG_MAX_DAYS)?;
    // Chỉ lấy số liệu đã xảy ra (không lấy dự báo): phân tích so số túi đã ghi.
    // Kiểm thô theo ngày muộn nhất mọi múi giờ; kiểm đúng theo ngày địa phương ở bước 1.
    let to_late = || {
        Problem::validation(
            "RIVALS.RANGE_INVALID",
            "Thời tiết lấy được từ 1940-01-01 tới hôm nay (theo giờ của vị trí).",
        )
        .with_field("to", "RANGE", "Sau hôm nay.")
    };
    if b.to > latest_day() {
        return Err(to_late().into());
    }
    let ent = auth.enterprise_id();

    // 1. Đọc vị trí, giữ chỗ lần làm mới (khoảng nghỉ), ghi nhật ký lần gửi đi, đóng giao dịch.
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let s = repo::settings(tx.conn(), ent, true).await?;
    let Some(place) = place_of(&s) else {
        return Err(Problem::conflict("RIVALS.PLACE_REQUIRED", "Chưa đặt vị trí lấy thời tiết trong cài đặt.").into());
    };
    let Some(today) = weather::today_in(&place.timezone, Utc::now()) else {
        return Err(Problem::conflict(
            "RIVALS.PLACE_REQUIRED",
            "Múi giờ của vị trí đã lưu không còn hợp lệ; đặt lại vị trí trong cài đặt.",
        )
        .into());
    };
    if b.to > today {
        return Err(to_late().into());
    }
    if let Some(wait) = repo::claim_weather_refresh(tx.conn(), ent, REFRESH_COOLDOWN_S).await? {
        return Err(Problem::rate_limited(
            "RIVALS.REFRESH_TOO_SOON",
            "Vừa làm mới thời tiết; thử lại sau ít giây.",
            u32::try_from(wait).unwrap_or(1),
        )
        .into());
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.weather_fetch", Outcome::Success)
            .details(json!({ "range_days": days })),
    )
    .await?;
    tx.commit().await?;

    // 2. Gọi nguồn, không giữ giao dịch (bộ nối có hạn tổng ngắn hơn hạn request).
    let fetched = source.daily(&place, b.from, b.to, today).await?;

    // 3. Ghi, nếu vị trí chưa đổi trong lúc chờ.
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let s = repo::settings(tx.conn(), ent, true).await?;
    if place_of(&s).as_ref() != Some(&place) {
        return Err(Problem::conflict(
            "RIVALS.LOCATION_CHANGED",
            "Vị trí vừa được đổi trong lúc lấy thời tiết; hãy làm mới lại.",
        )
        .into());
    }
    let (mut stored, mut kept, mut provisional) = (0, 0, 0);
    for w in &fetched {
        if repo::store_fetched(tx.conn(), ent, source.origin(), w).await? {
            stored += 1;
            provisional += usize::from(w.provisional);
        } else {
            kept += 1;
        }
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.weather_refresh", Outcome::Success)
            .details(json!({ "range_days": days, "count": stored })),
    )
    .await?;
    tx.commit().await?;
    Ok(data(Refreshed {
        from: b.from,
        to: b.to,
        stored,
        kept_manual: kept,
        provisional,
    }))
}

/// Thời tiết một ngày nhập tay; trường bỏ trống là không biết.
#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsWeatherInput)]
#[serde(deny_unknown_fields)]
struct WeatherBody {
    /// °C, −60..70.
    #[serde(default)]
    temp_max: Option<f64>,
    #[serde(default)]
    temp_min: Option<f64>,
    /// mm, 0..2000.
    #[serde(default)]
    precip_mm: Option<f64>,
}

/// Nhập tay thời tiết một ngày (`rivals.write`). Lần lấy từ nguồn sau không ghi đè.
#[utoipa::path(
    put,
    path = "/rivals/weather/{day}",
    operation_id = "rivals_set_weather",
    tag = "rivals",
    params(("day" = NaiveDate, Path, description = "Ngày (YYYY-MM-DD)")),
    request_body = WeatherBody,
    security(("bearer" = [])),
    responses((status = 200, description = "Thành công", body = Envelope<WeatherRow>)),
)]
async fn set_weather(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(day): ApiPath<NaiveDate>,
    ApiJson(b): ApiJson<WeatherBody>,
) -> ApiResult<Data> {
    auth.require(&WRITE)?;
    let day = check_weather_day(day)?;
    if b.temp_max.is_none() && b.temp_min.is_none() && b.precip_mm.is_none() {
        return Err(Problem::validation("VALIDATION.EMPTY_CHANGE", "Nhập ít nhất một trường.").into());
    }
    let temp_max = b
        .temp_max
        .map(|v| check_number("temp_max", v, -60.0, 70.0, true))
        .transpose()?;
    let temp_min = b
        .temp_min
        .map(|v| check_number("temp_min", v, -60.0, 70.0, true))
        .transpose()?;
    let precip = b
        .precip_mm
        .map(|v| check_number("precip_mm", v, 0.0, 2000.0, true))
        .transpose()?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    let row = repo::store_manual(tx.conn(), auth.enterprise_id(), day, temp_max, temp_min, precip).await?;
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.weather_update", Outcome::Success)
            .details(json!({ "day": day })),
    )
    .await?;
    tx.commit().await?;
    Ok(data(row))
}

/// Xoá thời tiết một ngày (`rivals.write`), kể cả dòng nhập tay: lần làm mới
/// sau lấy lại từ nguồn.
#[utoipa::path(
    delete,
    path = "/rivals/weather/{day}",
    operation_id = "rivals_delete_weather",
    tag = "rivals",
    params(("day" = NaiveDate, Path, description = "Ngày (YYYY-MM-DD)")),
    security(("bearer" = [])),
    responses((status = 204, description = "Đã xoá")),
)]
async fn delete_weather(
    State(state): State<ModuleState>,
    auth: Auth,
    ApiPath(day): ApiPath<NaiveDate>,
) -> ApiResult<StatusCode> {
    auth.require(&WRITE)?;
    let day = check_weather_day(day)?;
    let mut tx = state.db().tenant(auth.tenant()).await?;
    if !repo::delete_weather(tx.conn(), auth.enterprise_id(), day).await? {
        return Err(Problem::not_found("RIVALS.WEATHER_NOT_FOUND", "Chưa có thời tiết ngày này.").into());
    }
    audit::record(
        tx.conn(),
        &auth
            .audit("rivals.weather_delete", Outcome::Success)
            .details(json!({ "day": day })),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
