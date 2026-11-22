//! Nền dùng chung của backend Kaori.
//!
//! - [`error`]: một kiểu lỗi duy nhất, chuyển thành RFC 7807 ở cửa ra (K-14).
//! - [`telemetry`]: ghi log JSON một dòng mỗi sự kiện, có che thông tin nhạy cảm (K-5).
//! - [`ids`]: mã định danh UUIDv7 (K-21).

pub mod error;
pub mod ids;
pub mod telemetry;

pub use error::{ErrorClass, FieldError, LogLevel, Problem, ProblemBody};
