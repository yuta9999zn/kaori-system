//! Cấu hình của tiến trình, đọc một lần lúc khởi động.
//!
//! Cùng một image chạy ở mọi môi trường; khác nhau chỉ ở các biến dưới đây.
//! Cấu hình sai thì tiến trình dừng ngay với thông báo nêu rõ biến nào sai,
//! thay vì chạy tiếp với giá trị đoán mò.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

/// Môi trường chạy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Env {
    Local,
    Staging,
    Production,
}

/// Vai của tiến trình. Cùng một image; `api` phục vụ request, `worker` làm việc
/// nặng lấy từ hàng đợi. Hai vai tăng giảm số bản độc lập với nhau.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Api,
    Worker,
    /// Cả hai vai trong một tiến trình: máy lập trình và máy chủ đơn.
    All,
}

impl Role {
    pub fn serves_http(self) -> bool {
        matches!(self, Role::Api | Role::All)
    }
    pub fn runs_jobs(self) -> bool {
        matches!(self, Role::Worker | Role::All)
    }
}

/// Bộ nối được chọn cho một cổng hạ tầng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapters {
    /// `memory` (một tiến trình) | `postgres` | `sqs`
    pub queue: String,
    /// `fs` | `s3`
    pub object_store: String,
    /// `env` (cấm ở production, K-18) | `aws`
    pub secrets: String,
}

/// Nguồn thời tiết tự động (cổng `WeatherSource`, module `rivals`, PLAN-RIVALS D29).
/// Điều khoản của Open-Meteo theo mục đích dùng: API miễn phí chỉ cho mục đích phi
/// thương mại, nên bật nguồn thì cần khoá (bí mật `weather/open_meteo_api_key`),
/// trừ khi người vận hành khai rõ `KAORI_WEATHER_NONCOMMERCIAL=true`.
/// Thời hạn tổng của một lần gọi nguồn thời tiết (gồm một lần thử lại). Lời gọi
/// nằm trong request, nên thời hạn request phải dài hơn
/// ([`WEATHER_REQUEST_TIMEOUT_MIN`]): nếu không, người dùng nhận lỗi quá hạn
/// trong khi lời gọi vẫn chạy và khoảng nghỉ làm mới đã bị giữ.
pub const WEATHER_DEADLINE: Duration = Duration::from_secs(20);
/// Thời hạn request ngắn nhất khi bật nguồn thời tiết.
pub const WEATHER_REQUEST_TIMEOUT_MIN: Duration = Duration::from_secs(25);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeatherConfig {
    /// Dùng API miễn phí, không đọc khoá. Production không nhận.
    pub noncommercial: bool,
    /// Địa chỉ API dự báo (gói trả phí dùng địa chỉ `customer-…`).
    pub forecast_url: String,
    /// Địa chỉ API lưu trữ.
    pub archive_url: String,
    /// Địa chỉ API tìm toạ độ theo tên.
    pub geocoding_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub env: Env,
    pub role: Role,
    /// Cụm triển khai đang phục vụ; có mặt ở mọi dòng log.
    pub cell: String,
    pub bind: String,
    pub request_timeout: Duration,
    pub adapters: Adapters,
    /// Thư mục gốc của kho tệp khi `object_store = fs`.
    pub object_root: PathBuf,
    /// Số kết nối tối đa tới cơ sở dữ liệu của một tiến trình.
    pub db_max_connections: u32,
    /// Thời hạn access token.
    pub auth_access_ttl: Duration,
    /// Độ dài tối đa của một phiên đăng nhập dù vẫn đang dùng.
    pub auth_session_max: Duration,
    /// Số proxy tin cậy đứng trước tiến trình (ALB = 1). 0: không tin
    /// `X-Forwarded-For`, không ghi địa chỉ IP của máy khách.
    pub trusted_proxy_hops: usize,
    /// Số request mỗi phút mà một địa chỉ IP được gửi tới các route xác thực
    /// công khai (đăng nhập, MFA, làm mới token, nhận lời mời).
    pub auth_rate_per_min: u32,
    /// Origin được gọi API từ trình duyệt (CORS). Rỗng: tắt CORS, giao diện
    /// phải cùng origin với API (qua proxy).
    pub cors_origins: Vec<String>,
    /// Nguồn thời tiết; `None` khi tắt (`KAORI_WEATHER=off`, mặc định).
    pub weather: Option<WeatherConfig>,
}

/// Cấu hình không hợp lệ. Thông báo nêu tên biến, giá trị nhận được và giá trị hợp lệ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

fn one_of<T: Copy>(var: &str, value: &str, allowed: &[(&str, T)]) -> Result<T, ConfigError> {
    allowed
        .iter()
        .find(|(name, _)| *name == value)
        .map(|(_, v)| *v)
        .ok_or_else(|| {
            let names: Vec<&str> = allowed.iter().map(|(n, _)| *n).collect();
            ConfigError(format!(
                "{var}={value:?} không hợp lệ; nhận một trong: {}",
                names.join(", ")
            ))
        })
}

fn name_of(var: &str, value: String, allowed: &[&str]) -> Result<String, ConfigError> {
    if allowed.contains(&value.as_str()) {
        Ok(value)
    } else {
        Err(ConfigError(format!(
            "{var}={value:?} không hợp lệ; nhận một trong: {}",
            allowed.join(", ")
        )))
    }
}

/// Origin đúng dạng trình duyệt gửi trong header `Origin`: chữ thường, không
/// cổng mặc định, không đường dẫn, chỉ ASCII. Sai dạng thì `None`.
fn normalize_origin(raw: &str) -> Option<String> {
    let lower = raw.to_ascii_lowercase();
    let (scheme, rest) = lower.split_once("://")?;
    let default_port = match scheme {
        "https" => ":443",
        "http" => ":80",
        _ => return None,
    };
    let host = rest.strip_suffix(default_port).unwrap_or(rest);
    let ok = !host.is_empty()
        && host.is_ascii()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));
    ok.then(|| format!("{scheme}://{host}"))
}

impl Config {
    /// Đọc cấu hình qua một hàm tra biến. Tách khỏi `std::env` để kiểm thử được.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Config, ConfigError> {
        let var = |k: &str, default: &str| {
            get(k)
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| default.to_string())
        };

        let env = one_of(
            "KAORI_ENV",
            &var("KAORI_ENV", "local"),
            &[
                ("local", Env::Local),
                ("staging", Env::Staging),
                ("production", Env::Production),
            ],
        )?;
        let role = one_of(
            "KAORI_ROLE",
            &var("KAORI_ROLE", "all"),
            &[("api", Role::Api), ("worker", Role::Worker), ("all", Role::All)],
        )?;
        let timeout_s = var("KAORI_REQUEST_TIMEOUT_S", "30");
        let request_timeout = timeout_s
            .parse::<u64>()
            .ok()
            // Tối đa 60: lớp chống gửi trùng coi một lần chạy quá 120 giây là không rõ kết quả.
            .filter(|s| (1..=60).contains(s))
            .map(Duration::from_secs)
            .ok_or_else(|| {
                ConfigError(format!(
                    "KAORI_REQUEST_TIMEOUT_S={timeout_s:?} không hợp lệ; cần số giây nguyên từ 1 tới 60"
                ))
            })?;
        let db_max = var("KAORI_DB_MAX_CONNECTIONS", "10");
        let db_max_connections = db_max
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=500).contains(n))
            .ok_or_else(|| {
                ConfigError(format!(
                    "KAORI_DB_MAX_CONNECTIONS={db_max:?} không hợp lệ; cần số nguyên từ 1 tới 500"
                ))
            })?;
        let ranged = |name: &str, default: &str, min: u64, max: u64| -> Result<u64, ConfigError> {
            let raw = var(name, default);
            raw.trim()
                .parse::<u64>()
                .ok()
                .filter(|n| (min..=max).contains(n))
                .ok_or_else(|| ConfigError(format!("{name}={raw:?} không hợp lệ; cần số nguyên từ {min} tới {max}")))
        };
        let auth_access_ttl = Duration::from_secs(ranged("KAORI_AUTH_ACCESS_TTL_S", "900", 60, 3600)?);
        let auth_session_max = Duration::from_secs(ranged("KAORI_AUTH_SESSION_MAX_H", "720", 1, 2160)? * 3600);
        let trusted_proxy_hops = usize::try_from(ranged("KAORI_TRUSTED_PROXY_HOPS", "0", 0, 5)?).unwrap_or(0);
        let auth_rate_per_min = u32::try_from(ranged("KAORI_AUTH_RATE_PER_MIN", "20", 1, 1000)?).unwrap_or(20);
        let cors_raw = var("KAORI_CORS_ORIGINS", "");
        let mut cors_origins = Vec::new();
        for raw in cors_raw.split(',').map(str::trim).filter(|o| !o.is_empty()) {
            let origin = normalize_origin(raw).ok_or_else(|| {
                ConfigError(format!(
                    "KAORI_CORS_ORIGINS có {raw:?} không hợp lệ; cần danh sách origin dạng https://host[:cổng] \
                     (tên miền ASCII/punycode, không `*`, không đường dẫn), cách nhau bằng dấu phẩy"
                ))
            })?;
            cors_origins.push(origin);
        }
        if env == Env::Production && cors_origins.iter().any(|o| o.starts_with("http://")) {
            return Err(ConfigError(
                "KAORI_CORS_ORIGINS không được có origin http:// khi KAORI_ENV=\"production\"".to_string(),
            ));
        }
        let adapters = Adapters {
            queue: name_of(
                "KAORI_QUEUE",
                var("KAORI_QUEUE", "memory"),
                &["memory", "postgres", "sqs"],
            )?,
            object_store: name_of("KAORI_OBJECT_STORE", var("KAORI_OBJECT_STORE", "fs"), &["fs", "s3"])?,
            secrets: name_of("KAORI_SECRETS", var("KAORI_SECRETS", "env"), &["env", "aws"])?,
        };

        // K-18: ở production, bí mật chỉ đến từ kho bí mật.
        if env == Env::Production && adapters.secrets == "env" {
            return Err(ConfigError(
                "KAORI_SECRETS=\"env\" bị cấm khi KAORI_ENV=\"production\" (K-18): dùng kho bí mật".to_string(),
            ));
        }
        // Sau proxy mà để 0 thì mọi người dùng mang địa chỉ của proxy: chung một
        // xô giới hạn tần suất, và nhật ký mất địa chỉ máy khách. Production phải
        // khai tường minh (CloudFront + ALB: 2; chỉ ALB: 1; nhận thẳng từ Internet: 0).
        if env == Env::Production && get("KAORI_TRUSTED_PROXY_HOPS").is_none_or(|v| v.trim().is_empty()) {
            return Err(ConfigError(
                "KAORI_TRUSTED_PROXY_HOPS phải được khai tường minh khi KAORI_ENV=\"production\" (số proxy tin cậy trước tiến trình)".to_string(),
            ));
        }
        let weather = match var("KAORI_WEATHER", "off").as_str() {
            "off" => None,
            "open-meteo" => {
                let noncommercial = one_of(
                    "KAORI_WEATHER_NONCOMMERCIAL",
                    &var("KAORI_WEATHER_NONCOMMERCIAL", "false"),
                    &[("false", false), ("true", true)],
                )?;
                if noncommercial && env == Env::Production {
                    return Err(ConfigError(
                        "KAORI_WEATHER_NONCOMMERCIAL=true không dùng được khi KAORI_ENV=\"production\": dùng gói trả phí (khoá `weather/open_meteo_api_key`)"
                            .to_string(),
                    ));
                }
                // Địa chỉ chỉ đến từ cấu hình (không bao giờ từ request); `http://` chỉ ở máy lập trình.
                let url = |name: &str, default: &str| -> Result<String, ConfigError> {
                    let v = var(name, default);
                    if v.starts_with("https://") || (env == Env::Local && v.starts_with("http://")) {
                        Ok(v)
                    } else {
                        Err(ConfigError(format!("{name}={v:?} không hợp lệ; cần địa chỉ https://")))
                    }
                };
                Some(WeatherConfig {
                    noncommercial,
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
                })
            }
            other => {
                return Err(ConfigError(format!(
                    "KAORI_WEATHER={other:?} không hợp lệ; nhận một trong: off, open-meteo"
                )))
            }
        };
        if weather.is_some() && request_timeout < WEATHER_REQUEST_TIMEOUT_MIN {
            return Err(ConfigError(format!(
                "KAORI_REQUEST_TIMEOUT_S={timeout_s:?} quá ngắn khi bật KAORI_WEATHER: lời gọi nguồn thời tiết mất tới {} giây; cần từ {} giây",
                WEATHER_DEADLINE.as_secs(),
                WEATHER_REQUEST_TIMEOUT_MIN.as_secs()
            )));
        }
        // Hàng đợi trong bộ nhớ không nối được hai tiến trình: việc `api` xếp vào sẽ không bao giờ tới `worker`.
        if adapters.queue == "memory" && role != Role::All {
            return Err(ConfigError(
                "KAORI_QUEUE=\"memory\" chỉ dùng được khi KAORI_ROLE=\"all\": hai tiến trình riêng cần hàng đợi dùng chung".to_string(),
            ));
        }

        Ok(Config {
            env,
            role,
            cell: var("KAORI_CELL", "local"),
            bind: var("KAORI_BIND", "0.0.0.0:8090"),
            request_timeout,
            adapters,
            object_root: PathBuf::from(var("KAORI_OBJECT_ROOT", "./.data/objects")),
            db_max_connections,
            auth_access_ttl,
            auth_session_max,
            trusted_proxy_hops,
            auth_rate_per_min,
            cors_origins,
            weather,
        })
    }

    pub fn from_env() -> Result<Config, ConfigError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn env_name(&self) -> &'static str {
        match self.env {
            Env::Local => "local",
            Env::Staging => "staging",
            Env::Production => "production",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn err(pairs: &[(&str, &str)]) -> ConfigError {
        match cfg(pairs) {
            Err(e) => e,
            Ok(c) => panic!("cấu hình này phải bị từ chối: {c:?}"),
        }
    }

    fn cfg(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        Config::from_lookup(|k| map.get(k).cloned())
    }

    #[test]
    fn developer_machine_needs_no_configuration() {
        let c = cfg(&[]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((c.env, c.role), (Env::Local, Role::All));
        assert_eq!(c.bind, "0.0.0.0:8090");
        assert_eq!(c.request_timeout, Duration::from_secs(30));
        assert_eq!(
            (
                c.adapters.queue.as_str(),
                c.adapters.object_store.as_str(),
                c.adapters.secrets.as_str()
            ),
            ("memory", "fs", "env")
        );
        assert!(c.role.serves_http() && c.role.runs_jobs());
    }

    #[test]
    fn roles_split_the_two_duties() {
        let api = cfg(&[("KAORI_ROLE", "api"), ("KAORI_QUEUE", "postgres")]).unwrap_or_else(|e| panic!("{e}"));
        let worker = cfg(&[("KAORI_ROLE", "worker"), ("KAORI_QUEUE", "postgres")]).unwrap_or_else(|e| panic!("{e}"));
        assert!(api.role.serves_http() && !api.role.runs_jobs());
        assert!(!worker.role.serves_http() && worker.role.runs_jobs());
    }

    #[test]
    fn production_refuses_secrets_from_environment_variables() {
        let err = err(&[
            ("KAORI_ENV", "production"),
            ("KAORI_QUEUE", "postgres"),
            ("KAORI_ROLE", "api"),
        ]);
        assert!(err.0.contains("K-18"), "{err}");
        let ok = cfg(&[
            ("KAORI_ENV", "production"),
            ("KAORI_SECRETS", "aws"),
            ("KAORI_QUEUE", "sqs"),
            ("KAORI_ROLE", "api"),
            ("KAORI_TRUSTED_PROXY_HOPS", "2"),
        ]);
        assert!(ok.is_ok());
    }

    #[test]
    fn weather_is_off_by_default_and_the_free_api_is_never_used_in_production() {
        let prod = [
            ("KAORI_ENV", "production"),
            ("KAORI_SECRETS", "aws"),
            ("KAORI_QUEUE", "sqs"),
            ("KAORI_ROLE", "api"),
            ("KAORI_TRUSTED_PROXY_HOPS", "2"),
        ];
        let off = cfg(&[]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(off.weather, None, "mặc định tắt");
        let on = cfg(&[("KAORI_WEATHER", "open-meteo")]).unwrap_or_else(|e| panic!("{e}"));
        let w = on.weather.unwrap_or_else(|| panic!("đã bật"));
        assert!(!w.noncommercial, "mặc định là gói trả phí (cần khoá)");
        assert!(w.archive_url.starts_with("https://archive-api.open-meteo.com/"));

        let free = [("KAORI_WEATHER", "open-meteo"), ("KAORI_WEATHER_NONCOMMERCIAL", "true")];
        assert!(cfg(&free).is_ok_and(|c| c.weather.is_some_and(|w| w.noncommercial)));
        let mut p = prod.to_vec();
        p.extend(free);
        assert!(err(&p).0.contains("KAORI_WEATHER_NONCOMMERCIAL"));

        let mut p = prod.to_vec();
        p.extend([
            ("KAORI_WEATHER", "open-meteo"),
            ("KAORI_OPEN_METEO_ARCHIVE_URL", "http://evil.example/x"),
        ]);
        assert!(
            err(&p).0.contains("KAORI_OPEN_METEO_ARCHIVE_URL"),
            "chỉ https ngoài máy lập trình"
        );
        assert!(
            cfg(&[
                ("KAORI_WEATHER", "open-meteo"),
                ("KAORI_OPEN_METEO_ARCHIVE_URL", "http://127.0.0.1:9/x"),
            ])
            .is_ok(),
            "máy lập trình trỏ được tới máy chủ giả"
        );
        assert!(err(&[("KAORI_WEATHER", "on")]).0.contains("KAORI_WEATHER"));
        assert!(
            err(&[("KAORI_WEATHER", "open-meteo"), ("KAORI_REQUEST_TIMEOUT_S", "20")])
                .0
                .contains("KAORI_REQUEST_TIMEOUT_S"),
            "lời gọi nguồn phải xong trước thời hạn request"
        );
        assert!(
            cfg(&[("KAORI_REQUEST_TIMEOUT_S", "20")]).is_ok(),
            "nguồn tắt thì không ràng buộc"
        );
        assert!(
            err(&[("KAORI_WEATHER", "open-meteo"), ("KAORI_WEATHER_NONCOMMERCIAL", "yes")])
                .0
                .contains("KAORI_WEATHER_NONCOMMERCIAL")
        );
    }

    #[test]
    fn in_memory_queue_cannot_connect_separate_processes() {
        let err = err(&[("KAORI_ROLE", "worker")]);
        assert!(err.0.contains("KAORI_QUEUE"), "{err}");
    }

    #[test]
    fn a_wrong_value_names_the_variable_and_the_allowed_values() {
        let e = err(&[("KAORI_ROLE", "server")]);
        assert!(e.0.contains("KAORI_ROLE") && e.0.contains("api, worker, all"), "{e}");
        assert!(err(&[("KAORI_REQUEST_TIMEOUT_S", "61")]).0.contains("1 tới 60"));
        let e = err(&[("KAORI_REQUEST_TIMEOUT_S", "0")]);
        assert!(e.0.contains("KAORI_REQUEST_TIMEOUT_S"), "{e}");
        let e = err(&[("KAORI_OBJECT_STORE", "gcs")]);
        assert!(e.0.contains("fs, s3"), "{e}");
    }

    #[test]
    fn the_database_pool_size_has_a_sane_default_and_bounds() {
        let c = cfg(&[]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.db_max_connections, 10);
        let c = cfg(&[("KAORI_DB_MAX_CONNECTIONS", "40")]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.db_max_connections, 40);
        for bad in ["0", "501", "-1", "nhiều"] {
            let e = err(&[("KAORI_DB_MAX_CONNECTIONS", bad)]);
            assert!(e.0.contains("KAORI_DB_MAX_CONNECTIONS"), "{e}");
        }
    }

    #[test]
    fn rate_limit_and_cors_are_validated() {
        let c = cfg(&[]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            (c.auth_rate_per_min, c.cors_origins.len()),
            (20, 0),
            "mặc định: 20/phút, tắt CORS"
        );
        let c = cfg(&[("KAORI_CORS_ORIGINS", " https://app.kaori.vn , http://localhost:3000 ")])
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.cors_origins, vec!["https://app.kaori.vn", "http://localhost:3000"]);
        for bad in [
            "*",
            "https://",
            "https://app.kaori.vn/",
            "app.kaori.vn",
            "https://*.kaori.vn",
            "https://bücher.example",
            "https://a.vn?x",
            "ftp://a.vn",
        ] {
            assert!(
                err(&[("KAORI_CORS_ORIGINS", bad)]).0.contains("KAORI_CORS_ORIGINS"),
                "{bad}"
            );
        }
        // Chuẩn hoá về dạng trình duyệt gửi.
        let c = cfg(&[("KAORI_CORS_ORIGINS", "HTTPS://App.Kaori.vn:443,http://localhost:3000")])
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.cors_origins, vec!["https://app.kaori.vn", "http://localhost:3000"]);
        // Production: không http://, và phải khai số proxy.
        let prod = |extra: &[(&'static str, &'static str)]| {
            let mut v = vec![
                ("KAORI_ENV", "production"),
                ("KAORI_SECRETS", "aws"),
                ("KAORI_QUEUE", "sqs"),
                ("KAORI_ROLE", "api"),
            ];
            v.extend_from_slice(extra);
            cfg(&v)
        };
        assert!(prod(&[]).is_err_and(|e| e.0.contains("KAORI_TRUSTED_PROXY_HOPS")));
        assert!(prod(&[("KAORI_TRUSTED_PROXY_HOPS", "2")]).is_ok());
        assert!(
            prod(&[("KAORI_TRUSTED_PROXY_HOPS", "2"), ("KAORI_CORS_ORIGINS", "http://x.vn")])
                .is_err_and(|e| e.0.contains("KAORI_CORS_ORIGINS"))
        );
        assert!(err(&[("KAORI_AUTH_RATE_PER_MIN", "0")])
            .0
            .contains("KAORI_AUTH_RATE_PER_MIN"));
    }

    #[test]
    fn blank_values_fall_back_to_defaults() {
        let c = cfg(&[("KAORI_CELL", "  "), ("KAORI_BIND", "")]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((c.cell.as_str(), c.bind.as_str()), ("local", "0.0.0.0:8090"));
    }

    #[test]
    fn auth_knobs_have_defaults_and_bounds() {
        let c = cfg(&[]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.auth_access_ttl, Duration::from_secs(900));
        assert_eq!(c.auth_session_max, Duration::from_secs(720 * 3600));
        assert_eq!(c.trusted_proxy_hops, 0);
        let c = cfg(&[("KAORI_AUTH_SESSION_MAX_H", "12"), ("KAORI_TRUSTED_PROXY_HOPS", "1")])
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            (c.auth_session_max, c.trusted_proxy_hops),
            (Duration::from_secs(12 * 3600), 1)
        );
        for (k, v) in [
            ("KAORI_AUTH_ACCESS_TTL_S", "59"),
            ("KAORI_AUTH_ACCESS_TTL_S", "3601"),
            ("KAORI_AUTH_SESSION_MAX_H", "0"),
            ("KAORI_AUTH_SESSION_MAX_H", "2161"),
            ("KAORI_TRUSTED_PROXY_HOPS", "6"),
            ("KAORI_TRUSTED_PROXY_HOPS", "một"),
        ] {
            assert!(err(&[(k, v)]).0.contains(k), "{k}={v}");
        }
    }
}
