//! Cổng `WeatherSource`: thời tiết theo ngày ở một toạ độ, và tìm toạ độ theo
//! tên thành phố (dùng đầu tiên ở module `rivals`, PLAN-RIVALS D29).
//!
//! Hai bộ nối: [`OpenMeteo`] (HTTP) và [`Fixed`] (trong bộ nhớ, cho kiểm thử).
//! `kaori-server` dựng bộ nối từ cấu hình lúc khởi động ([`from_config`]), đọc
//! khoá API từ kho bí mật rồi trao bộ nối (không trao kho bí mật) cho module
//! qua `ModuleState`.
//!
//! Điều khoản của Open-Meteo: API miễn phí chỉ cho mục đích **phi thương mại**;
//! dùng cho kinh doanh cần gói trả phí (khoá API, địa chỉ `customer-…`) hoặc tự
//! chạy máy chủ. Điều khoản theo mục đích sử dụng, không theo môi trường chạy,
//! nên bật nguồn này luôn cần khoá, trừ khi người vận hành khai rõ
//! `KAORI_WEATHER_NONCOMMERCIAL=true` (thử nghiệm, phát triển). Dữ liệu theo
//! CC BY 4.0: màn hình và tệp xuất ghi [`WeatherSource::attribution`].

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::secrets::Secret;
use async_trait::async_trait;
use chrono::NaiveDate;
use kaori_core::config::Env;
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
    /// Dòng ghi nguồn phải hiện cùng số liệu.
    fn attribution(&self) -> &'static str;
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
fn rejected(status: u16) -> Problem {
    Problem::internal_msg(format!("nguồn thời tiết từ chối tham số: HTTP {status}"))
}

/// Múi giờ IANA đúng dạng (tên vùng/thành phố, tối đa ba đoạn).
pub fn valid_timezone(tz: &str) -> bool {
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
const TOTAL_DEADLINE: Duration = Duration::from_secs(20);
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

#[derive(Deserialize)]
struct DailyColumns {
    time: Vec<String>,
    #[serde(default)]
    temperature_2m_max: Vec<Option<f64>>,
    #[serde(default)]
    temperature_2m_min: Vec<Option<f64>>,
    #[serde(default)]
    precipitation_sum: Vec<Option<f64>>,
    #[serde(default)]
    weather_code: Vec<Option<f64>>,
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

/// Đọc phản hồi theo ngày của Open-Meteo; chỉ giữ ngày trong `from..=to`.
fn parse_daily(body: &[u8], from: NaiveDate, to: NaiveDate, provisional: bool) -> Result<Vec<DailyWeather>, Problem> {
    let r: DailyResponse = serde_json::from_slice(body).map_err(|e| unavailable().with_source(e))?;
    let Some(c) = r.daily else {
        return Ok(Vec::new());
    };
    let n = c.time.len();
    let col = |v: &Vec<Option<f64>>, i: usize| v.get(i).copied().flatten();
    let mut out = Vec::with_capacity(n);
    for (i, t) in c.time.iter().enumerate() {
        let Ok(day) = NaiveDate::parse_from_str(t, "%Y-%m-%d") else {
            continue;
        };
        if day < from || day > to {
            continue;
        }
        out.push(DailyWeather {
            day,
            temp_max: within(col(&c.temperature_2m_max, i), -60.0, 70.0),
            temp_min: within(col(&c.temperature_2m_min, i), -60.0, 70.0),
            precip_mm: within(col(&c.precipitation_sum, i), 0.0, 2000.0),
            weather_code: within(col(&c.weather_code, i), 0.0, 99.0).map(|x| x as i16),
            provisional,
        });
    }
    Ok(out)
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
                name: h.name.chars().take(200).collect(),
                admin: h.admin1.map(|a| a.chars().take(200).collect()),
                country: h.country.map(|a| a.chars().take(200).collect()),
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
        let mut last = unavailable();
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
        let status = resp.status();
        if status.is_client_error() && status.as_u16() != 429 {
            return Err((rejected(status.as_u16()), false));
        }
        if !status.is_success() {
            tracing::warn!(status = status.as_u16(), "weather.upstream_status");
            return Err((unavailable(), status.is_server_error()));
        }
        if resp.content_length().is_some_and(|n| n > MAX_BODY as u64) {
            return Err((unavailable(), false));
        }
        let mut resp = resp;
        let mut body = Vec::new();
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| (unavailable().with_source(e.without_url()), true))?
        {
            if body.len() + chunk.len() > MAX_BODY {
                return Err((unavailable(), false));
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

    fn attribution(&self) -> &'static str {
        "Dữ liệu thời tiết: Open-Meteo.com (CC BY 4.0)"
    }
}

/// Đọc cấu hình nguồn thời tiết. `KAORI_WEATHER` = `off` (mặc định) |
/// `open-meteo`; địa chỉ đổi được bằng `KAORI_OPEN_METEO_{FORECAST,ARCHIVE,GEOCODING}_URL`
/// (gói trả phí dùng địa chỉ `customer-…`). `api_key`: bí mật `weather/open_meteo_api_key`,
/// do `kaori-server` đọc. Bật mà không có khoá là lỗi cấu hình, trừ khi
/// `KAORI_WEATHER_NONCOMMERCIAL=true`; production không nhận cờ đó.
pub fn from_config(
    env: Env,
    get: impl Fn(&str) -> Option<String>,
    api_key: Option<Secret>,
) -> Result<Option<Weather>, Problem> {
    let bad = |m: String| Problem::internal_msg(m);
    let mode = get("KAORI_WEATHER").unwrap_or_else(|| "off".into());
    match mode.as_str() {
        "off" => return Ok(None),
        "open-meteo" => {}
        other => {
            return Err(bad(format!(
                "KAORI_WEATHER={other:?} không hợp lệ; nhận một trong: off, open-meteo"
            )))
        }
    }
    let noncommercial = match get("KAORI_WEATHER_NONCOMMERCIAL").as_deref() {
        None | Some("false") => false,
        Some("true") if env != Env::Production => true,
        Some("true") => {
            return Err(bad(
                "KAORI_WEATHER_NONCOMMERCIAL=true không dùng được ở production".into()
            ))
        }
        Some(other) => {
            return Err(bad(format!(
                "KAORI_WEATHER_NONCOMMERCIAL={other:?} không hợp lệ; nhận true hoặc false"
            )))
        }
    };
    if api_key.is_none() && !noncommercial {
        return Err(bad(
            "KAORI_WEATHER=open-meteo cần khoá `weather/open_meteo_api_key`: API miễn phí của Open-Meteo chỉ cho \
             mục đích phi thương mại. Thử nghiệm không thương mại: đặt KAORI_WEATHER_NONCOMMERCIAL=true"
                .into(),
        ));
    }
    let url = |var: &str, default: &str| -> Result<String, Problem> {
        let v = get(var).unwrap_or_else(|| default.to_string());
        let ok = v.starts_with("https://") || (env == Env::Local && v.starts_with("http://"));
        if ok {
            Ok(v)
        } else {
            Err(bad(format!("{var} phải là địa chỉ https://")))
        }
    };
    let cfg = OpenMeteoConfig {
        forecast_url: url(
            "KAORI_OPEN_METEO_FORECAST_URL",
            "https://api.open-meteo.com/v1/forecast",
        )?,
        archive_url: url(
            "KAORI_OPEN_METEO_ARCHIVE_URL",
            "https://archive-api.open-meteo.com/v1/archive",
        )?,
        geocoding_url: url(
            "KAORI_OPEN_METEO_GEOCODING_URL",
            "https://geocoding-api.open-meteo.com/v1/search",
        )?,
        api_key,
    };
    tracing::info!(paid = cfg.api_key.is_some(), "weather.enabled");
    Ok(Some(Arc::new(OpenMeteo::new(cfg)?)))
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
        Ok(self.places.clone())
    }

    fn attribution(&self) -> &'static str {
        "Dữ liệu thời tiết thử"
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
        assert!(parse_places(b"{}").unwrap_or_default().is_empty(), "không có kết quả");
    }

    #[test]
    fn timezones_are_checked_like_the_table_constraint() {
        for ok in [
            "Asia/Bangkok",
            "Asia/Ho_Chi_Minh",
            "America/Argentina/Buenos_Aires",
            "UTC",
            "Etc/GMT+7",
        ] {
            assert!(valid_timezone(ok), "{ok}");
        }
        for bad in ["", "../x", "Asia/", "a/b/c/d", "Asia/Bang kok"] {
            assert!(!valid_timezone(bad), "{bad}");
        }
    }

    #[test]
    fn weather_is_off_by_default_and_needs_a_key_unless_declared_noncommercial() {
        let on = |k: &str| (k == "KAORI_WEATHER").then(|| "open-meteo".to_string());
        assert!(
            matches!(from_config(Env::Production, |_| None, None), Ok(None)),
            "mặc định tắt"
        );
        assert!(
            from_config(Env::Local, on, None).is_err(),
            "điều khoản theo mục đích, không theo môi trường"
        );
        let free = |k: &str| match k {
            "KAORI_WEATHER" => Some("open-meteo".to_string()),
            "KAORI_WEATHER_NONCOMMERCIAL" => Some("true".to_string()),
            _ => None,
        };
        assert!(
            matches!(from_config(Env::Local, free, None), Ok(Some(_))),
            "khai rõ phi thương mại"
        );
        assert!(
            from_config(Env::Production, free, None).is_err(),
            "production không nhận cờ phi thương mại"
        );
        assert!(matches!(
            from_config(Env::Production, on, Some(Secret::new("k"))),
            Ok(Some(_))
        ));
        let plain = |k: &str| match k {
            "KAORI_WEATHER" => Some("open-meteo".to_string()),
            "KAORI_OPEN_METEO_ARCHIVE_URL" => Some("http://evil.example/x".to_string()),
            _ => None,
        };
        assert!(
            from_config(Env::Production, plain, Some(Secret::new("k"))).is_err(),
            "chỉ https ngoài máy lập trình"
        );
        let typo = |k: &str| (k == "KAORI_WEATHER").then(|| "on".to_string());
        assert!(from_config(Env::Local, typo, None).is_err());
    }
}
