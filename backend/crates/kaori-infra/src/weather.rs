//! Cổng `WeatherSource`: thời tiết theo ngày ở một toạ độ, và tìm toạ độ theo
//! tên thành phố (dùng đầu tiên ở module `rivals`, PLAN-RIVALS D29).
//!
//! Hai bộ nối: [`OpenMeteo`] (HTTP) và [`Fixed`] (trong bộ nhớ, cho kiểm thử);
//! cả hai qua cùng bộ kiểm thử hợp đồng (`contract::weather_source_contract`).
//! `kaori-server` dựng bộ nối từ cấu hình có kiểu lúc khởi động
//! (`kaori_core::config::WeatherConfig`, [`from_config`]), đọc khoá API từ kho bí
//! mật rồi trao bộ nối (không trao kho bí mật) cho module qua `ModuleState`.
//!
//! Điều khoản của Open-Meteo: API miễn phí chỉ cho mục đích **phi thương mại**;
//! dùng cho kinh doanh cần gói trả phí (khoá API, địa chỉ `customer-…`) hoặc tự
//! chạy máy chủ. Điều khoản theo mục đích sử dụng, không theo môi trường chạy,
//! nên bật nguồn này luôn cần khoá, trừ khi người vận hành khai rõ
//! `KAORI_WEATHER_NONCOMMERCIAL=true` (thử nghiệm, phát triển). Dữ liệu theo
//! CC BY 4.0: màn hình và tệp xuất ghi [`attribution`] của nguồn đã cho số liệu.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::secrets::Secret;
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use kaori_core::config::WeatherConfig;
use kaori_core::Problem;
use serde::{Deserialize, Serialize};
use tokio::time::Instant;

/// Bộ nối dùng chung trong module.
pub type Weather = Arc<dyn WeatherSource>;

/// Toạ độ đã lưu trong cài đặt của pháp nhân.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
}

/// Thời tiết một ngày.
#[derive(Debug, Clone, PartialEq)]
pub struct DailyWeather {
    pub day: NaiveDate,
    pub temp_max: Option<f64>,
    pub temp_min: Option<f64>,
    pub precip_mm: Option<f64>,
    pub weather_code: Option<i16>,
    /// Số liệu gần đây, nguồn còn hiệu chỉnh: sẽ được lấy lại.
    pub provisional: bool,
}

/// Một kết quả tìm toạ độ.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceHit {
    pub name: String,
    /// Tỉnh hoặc vùng.
    pub admin: Option<String>,
    pub country: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    /// Múi giờ IANA, ví dụ `Asia/Bangkok`.
    pub timezone: String,
}

#[async_trait]
pub trait WeatherSource: Send + Sync {
    /// Thời tiết từng ngày trong `from..=to` (đã giới hạn `to ≤ today`). Ngày
    /// nguồn không có thì vắng mặt; lỗi phía nguồn là `WEATHER.UNAVAILABLE` (lỗi tạm).
    async fn daily(
        &self,
        at: &Place,
        from: NaiveDate,
        to: NaiveDate,
        today: NaiveDate,
    ) -> Result<Vec<DailyWeather>, Problem>;
    /// Tối đa 10 địa điểm khớp tên.
    async fn places(&self, query: &str) -> Result<Vec<PlaceHit>, Problem>;
    /// Mã của nguồn, lưu cùng số liệu để biết số liệu đến từ đâu sau khi nguồn
    /// đã tắt hay đã đổi; [`attribution`] cho dòng ghi nguồn của mã đó.
    fn origin(&self) -> &'static str;
}

/// Mã nguồn của bộ nối Open-Meteo.
pub const OPEN_METEO: &str = "open_meteo";
/// Mã nguồn của bộ nối trong bộ nhớ [`Fixed`].
pub const FIXED: &str = "fixed";

/// Dòng ghi nguồn phải hiện cùng số liệu lấy từ nguồn `origin` (Open-Meteo:
/// CC BY 4.0), kể cả khi nguồn đó đã tắt. `None`: mã không thuộc nguồn nào,
/// ví dụ `manual` của dòng nhập tay.
pub fn attribution(origin: &str) -> Option<&'static str> {
    match origin {
        OPEN_METEO => Some("Dữ liệu thời tiết: Open-Meteo.com (CC BY 4.0)"),
        FIXED => Some("Dữ liệu thời tiết thử"),
        _ => None,
    }
}

/// Nguồn bên ngoài lỗi hay hết hạn: lỗi tạm, người gọi thử lại sau.
fn unavailable() -> Problem {
    Problem::unavailable(
        "WEATHER.UNAVAILABLE",
        "Chưa lấy được thời tiết từ nguồn, thử lại sau ít phút.",
    )
    .with_retry_after(30)
}

/// Nguồn từ chối tham số mình gửi (4xx): lỗi của hệ thống, không phải lỗi tạm.
/// Tham số do người dùng nhập (múi giờ, toạ độ) đã được kiểm trước khi lưu.
fn rejected(status: u16) -> Problem {
    Problem::internal_msg(format!("nguồn thời tiết từ chối tham số: HTTP {status}"))
}

/// Múi giờ có trong cơ sở dữ liệu múi giờ IANA và đúng dạng ràng buộc của bảng
/// (tên vùng/thành phố, tối đa ba đoạn).
pub fn valid_timezone(tz: &str) -> bool {
    tz_shape(tz) && tz.parse::<chrono_tz::Tz>().is_ok()
}

/// Ngày hôm nay ở múi giờ `tz` (thời tiết "đã xảy ra" tính theo ngày địa phương).
pub fn today_in(tz: &str, now: DateTime<Utc>) -> Option<NaiveDate> {
    let tz: chrono_tz::Tz = tz.parse().ok()?;
    Some(now.with_timezone(&tz).date_naive())
}

fn tz_shape(tz: &str) -> bool {
    let mut parts = tz.split('/');
    let first_ok = parts
        .next()
        .is_some_and(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphabetic() || c == '_'));
    let rest: Vec<&str> = parts.collect();
    first_ok
        && rest.len() <= 2
        && tz.len() <= 64
        && rest.iter().all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-'))
        })
}

// ---------------------------------------------------------------- Open-Meteo

/// Ngày cũ hơn chừng này lấy từ API lưu trữ (số liệu đã chốt); gần hơn lấy từ API
/// dự báo và đánh dấu tạm, vì API lưu trữ chậm vài ngày.
const ARCHIVE_LAG_DAYS: i64 = 7;
/// Thời hạn một lần gọi và tổng thời hạn của một việc (kể cả một lần thử lại),
/// nhỏ hơn thời hạn request của lớp cửa vào.
const CALL_TIMEOUT: Duration = Duration::from_secs(8);
const TOTAL_DEADLINE: Duration = kaori_core::config::WEATHER_DEADLINE;
/// Thân phản hồi tối đa: một năm số liệu theo ngày chỉ vài chục KiB.
const MAX_BODY: usize = 2 * 1024 * 1024;
const DAILY_FIELDS: &str = "temperature_2m_max,temperature_2m_min,precipitation_sum,weather_code";

/// Cấu hình của bộ nối Open-Meteo.
#[derive(Clone)]
pub struct OpenMeteoConfig {
    pub forecast_url: String,
    pub archive_url: String,
    pub geocoding_url: String,
    /// Khoá của gói trả phí; gửi bằng tham số `apikey`.
    pub api_key: Option<Secret>,
}

/// Bộ nối HTTP tới Open-Meteo. Địa chỉ chỉ đến từ cấu hình (không bao giờ từ request).
pub struct OpenMeteo {
    http: reqwest::Client,
    cfg: OpenMeteoConfig,
}

#[derive(Deserialize)]
struct DailyResponse {
    daily: Option<DailyColumns>,
}

/// Cột thiếu hay `null` đều là "không có số liệu".
#[derive(Deserialize)]
struct DailyColumns {
    #[serde(default)]
    time: Option<Vec<String>>,
    #[serde(default)]
    temperature_2m_max: Option<Vec<Option<f64>>>,
    #[serde(default)]
    temperature_2m_min: Option<Vec<Option<f64>>>,
    #[serde(default)]
    precipitation_sum: Option<Vec<Option<f64>>>,
    #[serde(default)]
    weather_code: Option<Vec<Option<f64>>>,
}

#[derive(Deserialize)]
struct GeoResponse {
    #[serde(default)]
    results: Vec<GeoHit>,
}

#[derive(Deserialize)]
struct GeoHit {
    name: String,
    latitude: f64,
    longitude: f64,
    country: Option<String>,
    admin1: Option<String>,
    timezone: Option<String>,
}

/// Giá trị ngoài miền hợp lệ của bảng thành rỗng thay vì làm hỏng cả lần ghi.
fn within(v: Option<f64>, lo: f64, hi: f64) -> Option<f64> {
    v.filter(|x| x.is_finite() && *x >= lo && *x <= hi)
}

/// Đọc phản hồi theo ngày của Open-Meteo; chỉ giữ ngày trong `from..=to`. Ngày
/// nguồn chưa có số liệu nào (mọi cột rỗng, thường là vài ngày gần nhất của API
/// lưu trữ) bị bỏ, để không ghi đè số đã có bằng chỗ trống.
fn parse_daily(body: &[u8], from: NaiveDate, to: NaiveDate, provisional: bool) -> Result<Vec<DailyWeather>, Problem> {
    let r: DailyResponse = serde_json::from_slice(body).map_err(|e| unavailable().with_source(e))?;
    let Some(c) = r.daily else {
        return Ok(Vec::new());
    };
    let time = c.time.unwrap_or_default();
    let col = |v: &Option<Vec<Option<f64>>>, i: usize| v.as_ref().and_then(|v| v.get(i).copied().flatten());
    let mut out = Vec::with_capacity(time.len());
    for (i, t) in time.iter().enumerate() {
        let Ok(day) = NaiveDate::parse_from_str(t, "%Y-%m-%d") else {
            continue;
        };
        if day < from || day > to {
            continue;
        }
        let w = DailyWeather {
            day,
            temp_max: within(col(&c.temperature_2m_max, i), -60.0, 70.0),
            temp_min: within(col(&c.temperature_2m_min, i), -60.0, 70.0),
            precip_mm: within(col(&c.precipitation_sum, i), 0.0, 2000.0),
            weather_code: within(col(&c.weather_code, i), 0.0, 99.0).map(|x| x as i16),
            provisional,
        };
        if w.temp_max.is_some() || w.temp_min.is_some() || w.precip_mm.is_some() || w.weather_code.is_some() {
            out.push(w);
        }
    }
    Ok(out)
}

/// Chữ từ nguồn ngoài đưa tới giao diện: bỏ ký tự ẩn (điều khiển, đổi chiều
/// chữ, không hiện ra), tối đa 200 ký tự.
fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| !kaori_core::validate::hidden(*c))
        .take(200)
        .collect()
}

fn parse_places(body: &[u8]) -> Result<Vec<PlaceHit>, Problem> {
    let r: GeoResponse = serde_json::from_slice(body).map_err(|e| unavailable().with_source(e))?;
    Ok(r.results
        .into_iter()
        .filter_map(|h| {
            let tz = h.timezone.filter(|t| valid_timezone(t))?;
            let ok =
                within(Some(h.latitude), -90.0, 90.0).is_some() && within(Some(h.longitude), -180.0, 180.0).is_some();
            ok.then(|| PlaceHit {
                name: clean(&h.name),
                admin: h.admin1.as_deref().map(clean),
                country: h.country.as_deref().map(clean),
                latitude: h.latitude,
                longitude: h.longitude,
                timezone: tz,
            })
        })
        .take(10)
        .collect())
}

impl OpenMeteo {
    pub fn new(cfg: OpenMeteoConfig) -> Result<Self, Problem> {
        let http = reqwest::Client::builder()
            .timeout(CALL_TIMEOUT)
            .connect_timeout(Duration::from_secs(4))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("kaori-server/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| Problem::internal(e.without_url()))?;
        Ok(OpenMeteo { http, cfg })
    }

    /// Một lần GET có thời hạn, đọc tối đa `MAX_BODY` byte; thử lại một lần khi
    /// lỗi mạng hay 5xx nếu còn thời gian. Lỗi không mang URL (URL có thể chứa khoá).
    async fn get(&self, url: &str, query: &[(&str, String)], deadline: Instant) -> Result<Vec<u8>, Problem> {
        let mut params: Vec<(&str, String)> = query.to_vec();
        if let Some(k) = &self.cfg.api_key {
            params.push(("apikey", k.expose().to_string()));
        }
        let mut last = unavailable().with_source(std::io::Error::other("hết thời hạn tổng trước lần gọi nguồn"));
        for _attempt in 0..2 {
            if Instant::now() + CALL_TIMEOUT > deadline {
                break;
            }
            match self.once(url, &params).await {
                Ok(b) => return Ok(b),
                Err((p, retry)) => {
                    last = p;
                    if !retry {
                        break;
                    }
                }
            }
        }
        Err(last)
    }

    async fn once(&self, url: &str, params: &[(&str, String)]) -> Result<Vec<u8>, (Problem, bool)> {
        let resp = self
            .http
            .get(url)
            .query(params)
            .send()
            .await
            .map_err(|e| (unavailable().with_source(e.without_url()), true))?;
        // Mã trạng thái đi theo `Problem` (lớp cửa vào ghi log một lần), không log ở đây.
        let status = resp.status().as_u16();
        let upstream = || format!("nguồn thời tiết trả HTTP {status}");
        if matches!(status, 408 | 429) {
            // Quá hạn hay quá hạn mức ở phía nguồn: lỗi tạm, không thử lại ngay.
            return Err((unavailable().with_source(std::io::Error::other(upstream())), false));
        }
        if (400..500).contains(&status) {
            return Err((rejected(status), false));
        }
        if !(200..300).contains(&status) {
            return Err((
                unavailable().with_source(std::io::Error::other(upstream())),
                (500..600).contains(&status),
            ));
        }
        let too_big = || unavailable().with_source(std::io::Error::other("nguồn thời tiết trả thân quá 2 MiB"));
        if resp.content_length().is_some_and(|n| n > MAX_BODY as u64) {
            return Err((too_big(), false));
        }
        let mut resp = resp;
        let mut body = Vec::new();
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| (unavailable().with_source(e.without_url()), true))?
        {
            if body.len() + chunk.len() > MAX_BODY {
                return Err((too_big(), false));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    fn daily_query(at: &Place, from: NaiveDate, to: NaiveDate) -> Vec<(&'static str, String)> {
        vec![
            ("latitude", format!("{:.5}", at.latitude)),
            ("longitude", format!("{:.5}", at.longitude)),
            ("start_date", from.to_string()),
            ("end_date", to.to_string()),
            ("daily", DAILY_FIELDS.to_string()),
            ("timezone", at.timezone.clone()),
        ]
    }
}

#[async_trait]
impl WeatherSource for OpenMeteo {
    async fn daily(
        &self,
        at: &Place,
        from: NaiveDate,
        to: NaiveDate,
        today: NaiveDate,
    ) -> Result<Vec<DailyWeather>, Problem> {
        let to = to.min(today);
        if from > to {
            return Ok(Vec::new());
        }
        let deadline = Instant::now() + TOTAL_DEADLINE;
        let split = today - chrono::Duration::days(ARCHIVE_LAG_DAYS);
        let mut out = Vec::new();
        if from <= split {
            let end = to.min(split);
            let body = self
                .get(&self.cfg.archive_url, &Self::daily_query(at, from, end), deadline)
                .await?;
            out.extend(parse_daily(&body, from, end, false)?);
        }
        if to > split {
            let start = from.max(split + chrono::Duration::days(1));
            let body = self
                .get(&self.cfg.forecast_url, &Self::daily_query(at, start, to), deadline)
                .await?;
            out.extend(parse_daily(&body, start, to, true)?);
        }
        Ok(out)
    }

    async fn places(&self, query: &str) -> Result<Vec<PlaceHit>, Problem> {
        let deadline = Instant::now() + TOTAL_DEADLINE;
        let q = [
            ("name", query.to_string()),
            ("count", "10".to_string()),
            ("language", "vi".to_string()),
            ("format", "json".to_string()),
        ];
        let body = self.get(&self.cfg.geocoding_url, &q, deadline).await?;
        parse_places(&body)
    }

    fn origin(&self) -> &'static str {
        OPEN_METEO
    }
}

/// Dựng bộ nối từ cấu hình đã kiểm (`kaori_core::config::WeatherConfig`; `None`
/// là tắt). `api_key`: bí mật `weather/open_meteo_api_key`, do `kaori-server`
/// đọc. Gói trả phí mà không có khoá là lỗi cấu hình.
pub fn from_config(cfg: Option<&WeatherConfig>, api_key: Option<Secret>) -> Result<Option<Weather>, Problem> {
    let Some(cfg) = cfg else {
        return Ok(None);
    };
    if api_key.is_none() && !cfg.noncommercial {
        return Err(Problem::internal_msg(
            "KAORI_WEATHER=open-meteo cần khoá `weather/open_meteo_api_key`: API miễn phí của Open-Meteo chỉ cho \
             mục đích phi thương mại. Thử nghiệm không thương mại: đặt KAORI_WEATHER_NONCOMMERCIAL=true",
        ));
    }
    let om = OpenMeteoConfig {
        forecast_url: cfg.forecast_url.clone(),
        archive_url: cfg.archive_url.clone(),
        geocoding_url: cfg.geocoding_url.clone(),
        // Phi thương mại: không gửi khoá dù kho có (API miễn phí không nhận khoá).
        api_key: if cfg.noncommercial { None } else { api_key },
    };
    tracing::info!(paid = om.api_key.is_some(), "weather.source.enabled");
    Ok(Some(Arc::new(OpenMeteo::new(om)?)))
}

// ---------------------------------------------------------------- Trong bộ nhớ

/// Bộ nối trong bộ nhớ cho kiểm thử: trả số liệu cho sẵn, ghi lại các lần gọi.
#[derive(Default)]
pub struct Fixed {
    pub days: Vec<DailyWeather>,
    pub places: Vec<PlaceHit>,
    pub fail: bool,
    pub calls: Mutex<Vec<(NaiveDate, NaiveDate)>>,
}

#[async_trait]
impl WeatherSource for Fixed {
    async fn daily(
        &self,
        _at: &Place,
        from: NaiveDate,
        to: NaiveDate,
        today: NaiveDate,
    ) -> Result<Vec<DailyWeather>, Problem> {
        if let Ok(mut c) = self.calls.lock() {
            c.push((from, to));
        }
        if self.fail {
            return Err(unavailable());
        }
        let to = to.min(today);
        Ok(self
            .days
            .iter()
            .filter(|d| d.day >= from && d.day <= to)
            .cloned()
            .collect())
    }

    async fn places(&self, _query: &str) -> Result<Vec<PlaceHit>, Problem> {
        if self.fail {
            return Err(unavailable());
        }
        Ok(self.places.iter().take(10).cloned().collect())
    }

    fn origin(&self) -> &'static str {
        FIXED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_default()
    }

    // Mẫu rút gọn từ phản hồi thật của Open-Meteo (archive-api, daily).
    const SAMPLE: &str = r#"{"latitude":21.0,"longitude":105.875,"timezone":"Asia/Bangkok",
        "daily_units":{"time":"iso8601","temperature_2m_max":"°C"},
        "daily":{"time":["2026-06-01","2026-06-02","2026-06-03","bad"],
                 "temperature_2m_max":[34.1,null,36.0,1],
                 "temperature_2m_min":[26.0,25.5,27.0,1],
                 "precipitation_sum":[0.0,22.4,-5.0,1],
                 "weather_code":[3,63,95,1]}}"#;

    #[test]
    fn daily_json_is_read_and_out_of_range_values_become_empty() {
        let v = parse_daily(SAMPLE.as_bytes(), day("2026-06-01"), day("2026-06-02"), false).unwrap_or_default();
        assert_eq!(v.len(), 2, "chỉ giữ ngày trong khoảng, bỏ ngày sai dạng");
        assert_eq!(
            (v[0].temp_max, v[0].precip_mm, v[0].weather_code),
            (Some(34.1), Some(0.0), Some(3))
        );
        assert_eq!((v[1].temp_max, v[1].precip_mm), (None, Some(22.4)));
        let v = parse_daily(SAMPLE.as_bytes(), day("2026-06-03"), day("2026-06-03"), true).unwrap_or_default();
        assert_eq!((v[0].precip_mm, v[0].provisional), (None, true), "lượng mưa âm là rỗng");
        assert!(parse_daily(b"<html>", day("2026-06-01"), day("2026-06-02"), false).is_err());
    }

    #[test]
    fn places_without_a_valid_timezone_are_dropped() {
        let body = r#"{"results":[
            {"name":"Hà Nội","latitude":21.0245,"longitude":105.84117,"country":"Việt Nam","admin1":"Hà Nội","timezone":"Asia/Bangkok"},
            {"name":"Lạ","latitude":1.0,"longitude":2.0,"timezone":"../../etc"},
            {"name":"Không múi giờ","latitude":1.0,"longitude":2.0}]}"#;
        let v = parse_places(body.as_bytes()).unwrap_or_default();
        assert_eq!(v.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), vec!["Hà Nội"]);
        assert!(parse_places(b"{}").is_ok_and(|v| v.is_empty()), "không có kết quả");
    }

    #[test]
    fn place_names_from_the_source_lose_hidden_characters() {
        let body = serde_json::json!({ "results": [{
            "name": "Hà\u{202E}Nội\u{200B}", "latitude": 21.0, "longitude": 105.8,
            "admin1": "Hà\u{0007} Nội", "country": "Việt\u{FEFF}Nam", "timezone": "Asia/Bangkok"
        }] })
        .to_string();
        let v = parse_places(body.as_bytes()).unwrap_or_default();
        assert_eq!(
            (v[0].name.as_str(), v[0].admin.as_deref(), v[0].country.as_deref()),
            ("HàNội", Some("Hà Nội"), Some("ViệtNam"))
        );
    }

    #[test]
    fn a_day_the_source_has_no_numbers_for_is_dropped_and_null_columns_are_empty() {
        let body = r#"{"daily":{"time":["2026-06-01","2026-06-02"],
            "temperature_2m_max":[null,30.0],"temperature_2m_min":null,"precipitation_sum":[null,null]}}"#;
        let v = parse_daily(body.as_bytes(), day("2026-06-01"), day("2026-06-02"), false)
            .unwrap_or_else(|p| panic!("{p:?}"));
        assert_eq!(v.iter().map(|w| w.day).collect::<Vec<_>>(), vec![day("2026-06-02")]);
        assert_eq!((v[0].temp_max, v[0].temp_min), (Some(30.0), None));
        let none = parse_daily(br#"{"daily":null}"#, day("2026-06-01"), day("2026-06-02"), false);
        assert!(none.is_ok_and(|v| v.is_empty()));
    }

    #[test]
    fn timezones_must_exist_in_the_iana_database_and_fit_the_table_constraint() {
        for ok in [
            "Asia/Bangkok",
            "Asia/Ho_Chi_Minh",
            "America/Argentina/Buenos_Aires",
            "UTC",
            "Etc/GMT+7",
        ] {
            assert!(valid_timezone(ok), "{ok}");
        }
        for bad in [
            "",
            "../x",
            "Asia/",
            "a/b/c/d",
            "Asia/Bang kok",
            "Asia/Hanoi",
            "Asia/Tokio",
            "EST5EDT",
        ] {
            assert!(!valid_timezone(bad), "{bad}");
        }
    }

    #[test]
    fn today_follows_the_local_date_of_the_place() {
        let at = |s: &str| {
            DateTime::parse_from_rfc3339(s)
                .map(|d| d.with_timezone(&Utc))
                .unwrap_or_else(|e| panic!("{e}"))
        };
        // 02:00 UTC là 09:00 ở Hà Nội: đã sang ngày 08 ở Hà Nội, vẫn ngày 07 ở New York.
        let now = at("2026-12-08T02:00:00Z");
        assert_eq!(today_in("Asia/Ho_Chi_Minh", now), Some(day("2026-12-08")));
        assert_eq!(today_in("America/New_York", now), Some(day("2026-12-07")));
        assert_eq!(today_in("Asia/Hanoi", now), None);
    }

    #[test]
    fn the_paid_plan_needs_a_key_and_the_free_one_never_sends_it() {
        let paid = WeatherConfig {
            noncommercial: false,
            forecast_url: "https://f.example".into(),
            archive_url: "https://a.example".into(),
            geocoding_url: "https://g.example".into(),
        };
        assert!(matches!(from_config(None, None), Ok(None)), "tắt");
        assert!(from_config(Some(&paid), None).is_err(), "gói trả phí thiếu khoá");
        assert!(matches!(from_config(Some(&paid), Some(Secret::new("k"))), Ok(Some(_))));
        let free = WeatherConfig {
            noncommercial: true,
            ..paid
        };
        assert!(
            matches!(from_config(Some(&free), None), Ok(Some(_))),
            "khai rõ phi thương mại"
        );
    }
}
