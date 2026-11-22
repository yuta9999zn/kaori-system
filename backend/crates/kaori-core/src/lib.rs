//! Nền dùng chung của backend Kaori.
//!
//! - [`config`]: cấu hình có kiểu, đọc một lần lúc khởi động; vai `api` và `worker`.
//! - [`error`]: một kiểu lỗi duy nhất, chuyển thành RFC 7807 ở cửa ra (K-14).
//! - [`telemetry`]: ghi log JSON một dòng mỗi sự kiện, có che thông tin nhạy cảm (K-5).
//! - [`validate`]: kiểm và chuẩn hoá mật khẩu, số điện thoại, ngày giờ, mã định danh (GAP-031).
//! - [`ids`]: mã định danh UUIDv7 (K-21).

pub mod config;
pub mod error;
pub mod ids;
pub mod telemetry;
pub mod validate;

pub use config::{Config, ConfigError, Env, Role};
pub use error::{ErrorClass, FieldError, LogLevel, Problem, ProblemBody, ProblemData};
