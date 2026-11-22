//! Cổng `SecretStore`: nơi duy nhất mã nghiệp vụ lấy bí mật (K-18).
//!
//! Giá trị bí mật nằm trong kiểu [`Secret`]. Kiểu này không in được: `Debug`
//! chỉ ra `[redacted]`, nên bí mật không lọt vào log do sơ ý.

use std::collections::HashMap;
use std::fmt;

use async_trait::async_trait;
use kaori_core::Problem;

/// Một bí mật. Lấy giá trị bằng [`Secret::expose`], đúng lúc cần dùng.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Secret(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([redacted])")
    }
}

#[async_trait]
pub trait SecretStore: Send + Sync {
    /// `name` dạng `miền/tên`, ví dụ `auth/jwt_private_key`. Không có thì lỗi
    /// `internal`: thiếu bí mật là lỗi cấu hình của hệ thống, không phải của người gọi.
    async fn get(&self, name: &str) -> Result<Secret, Problem>;
}

fn missing(name: &str) -> Problem {
    // Tên bí mật không phải bí mật; ghi vào nguyên nhân gốc để người vận hành biết thiếu gì.
    Problem::internal_msg(format!("thiếu bí mật `{name}` trong kho bí mật"))
}

/// Bí mật từ biến môi trường: `auth/jwt_private_key` đọc biến `KAORI_SECRET_AUTH_JWT_PRIVATE_KEY`.
/// Chỉ cho máy lập trình và môi trường thử; cấu hình cấm bộ nối này ở production.
#[derive(Default)]
pub struct EnvSecrets;

impl EnvSecrets {
    pub fn var_name(name: &str) -> String {
        let upper: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_uppercase()
                } else {
                    '_'
                }
            })
            .collect();
        format!("KAORI_SECRET_{upper}")
    }
}

#[async_trait]
impl SecretStore for EnvSecrets {
    async fn get(&self, name: &str) -> Result<Secret, Problem> {
        std::env::var(Self::var_name(name))
            .ok()
            .filter(|v| !v.is_empty())
            .map(Secret::new)
            .ok_or_else(|| missing(name))
    }
}

/// Bí mật trong bộ nhớ, cho kiểm thử.
#[derive(Default)]
pub struct MemorySecrets {
    values: HashMap<String, String>,
}

impl MemorySecrets {
    pub fn new(pairs: &[(&str, &str)]) -> Self {
        MemorySecrets {
            values: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        }
    }
}

#[async_trait]
impl SecretStore for MemorySecrets {
    async fn get(&self, name: &str) -> Result<Secret, Problem> {
        self.values.get(name).map(Secret::new).ok_or_else(|| missing(name))
    }
}
