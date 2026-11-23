//! Mô hình lỗi của backend Kaori (K-14: mọi lỗi trả RFC 7807).
//!
//! Một kiểu duy nhất — [`Problem`] — đi từ nơi lỗi xảy ra ra tới phản hồi HTTP.
//! Nó tách hai thứ mà hệ thống cũ hay trộn lẫn:
//!
//! - **phần cho người gọi**: `class`, `code`, `detail`, `fields` — an toàn để
//!   hiển thị, không chứa câu SQL, đường dẫn tệp hay thông điệp của thư viện;
//! - **phần cho người vận hành**: `source` — nguyên nhân gốc, chỉ đi vào log.
//!
//! `error_id` nối hai phần: người dùng đọc mã này cho bộ phận hỗ trợ, bộ phận
//! hỗ trợ tìm đúng dòng log mang cùng mã.

use std::error::Error as StdError;
use std::fmt;
use std::sync::Arc;

use serde::Serialize;

use crate::ids::new_id;

/// Lớp lỗi quyết định mã HTTP, có nên thử lại không, ghi log ở mức nào và có
/// báo động không. Mã lỗi cụ thể (`code`) chỉ để phân biệt trong một lớp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorClass {
    /// Dữ liệu gửi lên sai định dạng hoặc vi phạm ràng buộc. Lỗi của người gọi.
    Validation,
    /// Chưa đăng nhập, token thiếu hoặc hết hạn.
    Unauthenticated,
    /// Đã đăng nhập nhưng không có quyền.
    Forbidden,
    /// Không có, hoặc có nhưng thuộc tenant khác (không tiết lộ sự tồn tại).
    NotFound,
    /// Xung đột trạng thái: trùng khoá, sửa bản đã cũ, thao tác cùng Idempotency-Key đang chạy.
    Conflict,
    /// Vượt hạn mức hoặc tần suất.
    RateLimited,
    /// Phụ thuộc bên ngoài (LLM, kho tệp, thư) không sẵn sàng. Thử lại được.
    Unavailable,
    /// Quá thời gian xử lý. Thử lại được.
    Timeout,
    /// Lỗi của chính hệ thống. Luôn là lỗi phải sửa.
    Internal,
}

/// Mức ghi log tương ứng với một lớp lỗi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

impl ErrorClass {
    pub const ALL: [ErrorClass; 9] = [
        ErrorClass::Validation,
        ErrorClass::Unauthenticated,
        ErrorClass::Forbidden,
        ErrorClass::NotFound,
        ErrorClass::Conflict,
        ErrorClass::RateLimited,
        ErrorClass::Unavailable,
        ErrorClass::Timeout,
        ErrorClass::Internal,
    ];

    pub fn status(self) -> u16 {
        match self {
            ErrorClass::Validation => 422,
            ErrorClass::Unauthenticated => 401,
            ErrorClass::Forbidden => 403,
            ErrorClass::NotFound => 404,
            ErrorClass::Conflict => 409,
            ErrorClass::RateLimited => 429,
            ErrorClass::Unavailable => 503,
            ErrorClass::Timeout => 504,
            ErrorClass::Internal => 500,
        }
    }

    /// Tiêu đề ngắn, ổn định theo lớp (RFC 7807 `title`). Giao diện dịch theo `code`.
    pub fn title(self) -> &'static str {
        match self {
            ErrorClass::Validation => "Validation failed",
            ErrorClass::Unauthenticated => "Authentication required",
            ErrorClass::Forbidden => "Permission denied",
            ErrorClass::NotFound => "Not found",
            ErrorClass::Conflict => "Conflict",
            ErrorClass::RateLimited => "Too many requests",
            ErrorClass::Unavailable => "Service unavailable",
            ErrorClass::Timeout => "Request timed out",
            ErrorClass::Internal => "Internal error",
        }
    }

    /// Người gọi gửi lại đúng request này thì có cơ hội thành công không.
    pub fn retryable(self) -> bool {
        matches!(
            self,
            ErrorClass::RateLimited | ErrorClass::Unavailable | ErrorClass::Timeout
        )
    }

    /// Lỗi của người gọi ghi INFO (không phải sự cố); phụ thuộc ngoài và quá
    /// hạn ghi WARN; lỗi của hệ thống ghi ERROR và phải có người xem.
    pub fn log_level(self) -> LogLevel {
        match self {
            ErrorClass::Internal => LogLevel::Error,
            ErrorClass::Unavailable | ErrorClass::Timeout => LogLevel::Warn,
            _ => LogLevel::Info,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ErrorClass::Validation => "validation",
            ErrorClass::Unauthenticated => "unauthenticated",
            ErrorClass::Forbidden => "forbidden",
            ErrorClass::NotFound => "not_found",
            ErrorClass::Conflict => "conflict",
            ErrorClass::RateLimited => "rate_limited",
            ErrorClass::Unavailable => "unavailable",
            ErrorClass::Timeout => "timeout",
            ErrorClass::Internal => "internal",
        }
    }
}

/// Lỗi của một trường trong dữ liệu gửi lên.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct FieldError {
    pub field: String,
    pub code: String,
    pub message: String,
}

/// Thông điệp mặc định cho lỗi nội bộ: không bao giờ lộ nguyên nhân gốc.
pub const INTERNAL_DETAIL: &str =
    "Đã có lỗi phía hệ thống. Vui lòng thử lại; nếu còn lỗi, gửi mã lỗi này cho bộ phận hỗ trợ.";

/// Một lỗi, từ nơi xảy ra tới phản hồi HTTP.
///
/// Dữ liệu nằm sau một con trỏ: `Result<T, Problem>` chỉ tốn thêm một con trỏ
/// trên đường thành công, vì lỗi là đường hiếm.
#[derive(Clone)]
pub struct Problem(Box<ProblemData>);

/// Nội dung của một [`Problem`]. Đọc và sửa qua chính `Problem` (`p.code`, `p.class`…).
#[derive(Clone)]
pub struct ProblemData {
    pub class: ErrorClass,
    /// Mã ổn định dạng `MIỀN.LÝ_DO`, ví dụ `AUTH.TOKEN_EXPIRED`. Giao diện dịch theo mã này.
    pub code: String,
    /// Câu giải thích cho người gọi. An toàn để hiển thị.
    pub detail: String,
    /// Mã duy nhất của lần lỗi này; có trong phản hồi và trong log.
    pub error_id: String,
    pub fields: Vec<FieldError>,
    /// Số giây nên chờ trước khi thử lại (đặt header `Retry-After`).
    pub retry_after_s: Option<u32>,
    /// Mã HTTP thay cho mã mặc định của lớp, cho vài trường hợp của giao thức
    /// (405 sai phương thức, 400 thân request không đọc được).
    http_status: Option<u16>,
    /// Nguyên nhân gốc. CHỈ đi vào log, không bao giờ vào phản hồi.
    source: Option<Arc<dyn StdError + Send + Sync + 'static>>,
}

impl std::ops::Deref for Problem {
    type Target = ProblemData;
    fn deref(&self) -> &ProblemData {
        &self.0
    }
}

impl std::ops::DerefMut for Problem {
    fn deref_mut(&mut self) -> &mut ProblemData {
        &mut self.0
    }
}

impl Problem {
    pub fn new(class: ErrorClass, code: impl Into<String>, detail: impl Into<String>) -> Self {
        Problem(Box::new(ProblemData {
            class,
            code: code.into(),
            detail: detail.into(),
            error_id: new_id(),
            fields: Vec::new(),
            retry_after_s: None,
            http_status: None,
            source: None,
        }))
    }

    pub fn validation(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new(ErrorClass::Validation, code, detail)
    }

    pub fn unauthenticated(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new(ErrorClass::Unauthenticated, code, detail)
    }

    pub fn forbidden(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new(ErrorClass::Forbidden, code, detail)
    }

    pub fn not_found(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new(ErrorClass::NotFound, code, detail)
    }

    pub fn conflict(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new(ErrorClass::Conflict, code, detail)
    }

    pub fn rate_limited(code: impl Into<String>, detail: impl Into<String>, retry_after_s: u32) -> Self {
        let mut p = Self::new(ErrorClass::RateLimited, code, detail);
        p.retry_after_s = Some(retry_after_s);
        p
    }

    /// Phụ thuộc bên ngoài không sẵn sàng. `code` nêu phụ thuộc nào, ví dụ `LLM.UNAVAILABLE`.
    pub fn unavailable(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new(ErrorClass::Unavailable, code, detail)
    }

    pub fn timeout(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new(ErrorClass::Timeout, code, detail)
    }

    /// Lỗi của hệ thống. Người gọi chỉ thấy câu chung và `error_id`; nguyên
    /// nhân gốc nằm trong log.
    pub fn internal(source: impl StdError + Send + Sync + 'static) -> Self {
        Self::new(ErrorClass::Internal, "INTERNAL.UNEXPECTED", INTERNAL_DETAIL).with_source(source)
    }

    /// Lỗi nội bộ khi không có giá trị lỗi để gắn (ví dụ sau một lần panic).
    pub fn internal_msg(what: impl Into<String>) -> Self {
        Self::internal(Opaque(what.into()))
    }

    pub fn with_source(mut self, source: impl StdError + Send + Sync + 'static) -> Self {
        self.source = Some(Arc::new(source));
        self
    }

    pub fn with_field(mut self, field: impl Into<String>, code: impl Into<String>, message: impl Into<String>) -> Self {
        self.fields.push(FieldError {
            field: field.into(),
            code: code.into(),
            message: message.into(),
        });
        self
    }

    pub fn with_retry_after(mut self, seconds: u32) -> Self {
        self.retry_after_s = Some(seconds);
        self
    }

    /// Đổi mã HTTP, giữ nguyên lớp lỗi. Chỉ nhận mã 4xx hoặc 5xx.
    pub fn with_status(mut self, status: u16) -> Self {
        if (400..600).contains(&status) {
            self.http_status = Some(status);
        }
        self
    }

    pub fn status(&self) -> u16 {
        self.http_status.unwrap_or_else(|| self.class.status())
    }

    /// Chuỗi nguyên nhân gốc để ghi log: `lỗi ngoài: lỗi trong: lỗi gốc`.
    pub fn source_chain(&self) -> Option<String> {
        let first = self.source.as_deref()?;
        let mut parts = vec![first.to_string()];
        let mut next = first.source();
        while let Some(e) = next {
            parts.push(e.to_string());
            next = e.source();
        }
        Some(parts.join(": "))
    }

    /// Thân phản hồi RFC 7807. `instance` là đường dẫn của request, `trace_id`
    /// để người vận hành dò dấu vết. Không có trường nào lấy từ `source`.
    pub fn body(&self, instance: &str, trace_id: &str) -> ProblemBody {
        ProblemBody {
            type_uri: format!("/docs/errors/{}", self.code.to_lowercase().replace(['.', '_'], "-")),
            title: self.class.title(),
            status: self.status(),
            code: self.code.clone(),
            detail: self.detail.clone(),
            instance: instance.to_string(),
            error_id: self.error_id.clone(),
            trace_id: trace_id.to_string(),
            retryable: self.class.retryable(),
            retry_after_s: self.retry_after_s,
            errors: self.fields.clone(),
        }
    }
}

impl fmt::Debug for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Problem")
            .field("class", &self.class)
            .field("code", &self.code)
            .field("error_id", &self.error_id)
            .field("source", &self.source_chain())
            .finish()
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.code, self.class.as_str())
    }
}

impl StdError for Problem {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source.as_deref().map(|e| e as &(dyn StdError + 'static))
    }
}

/// Thân JSON của `application/problem+json` (RFC 7807). Mọi lỗi của API có dạng này.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = Problem)]
pub struct ProblemBody {
    #[serde(rename = "type")]
    pub type_uri: String,
    pub title: &'static str,
    pub status: u16,
    pub code: String,
    pub detail: String,
    pub instance: String,
    pub error_id: String,
    pub trace_id: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_s: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<FieldError>,
}

#[derive(Debug)]
struct Opaque(String);

impl fmt::Display for Opaque {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl StdError for Opaque {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[derive(Debug)]
    struct Db(&'static str);
    impl fmt::Display for Db {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.0)
        }
    }
    impl StdError for Db {}

    #[derive(Debug)]
    struct Repo(Db);
    impl fmt::Display for Repo {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("không đọc được workspace")
        }
    }
    impl StdError for Repo {
        fn source(&self) -> Option<&(dyn StdError + 'static)> {
            Some(&self.0)
        }
    }

    #[test]
    fn every_class_has_a_distinct_status_and_name() {
        let statuses: HashSet<u16> = ErrorClass::ALL.iter().map(|c| c.status()).collect();
        let names: HashSet<&str> = ErrorClass::ALL.iter().map(|c| c.as_str()).collect();
        assert_eq!(statuses.len(), ErrorClass::ALL.len());
        assert_eq!(names.len(), ErrorClass::ALL.len());
        assert!(ErrorClass::ALL.iter().all(|c| (400..600).contains(&c.status())));
    }

    #[test]
    fn only_transient_classes_are_retryable() {
        let retryable: Vec<ErrorClass> = ErrorClass::ALL.into_iter().filter(|c| c.retryable()).collect();
        assert_eq!(
            retryable,
            vec![ErrorClass::RateLimited, ErrorClass::Unavailable, ErrorClass::Timeout]
        );
    }

    #[test]
    fn caller_mistakes_are_not_logged_as_errors() {
        assert_eq!(ErrorClass::Validation.log_level(), LogLevel::Info);
        assert_eq!(ErrorClass::NotFound.log_level(), LogLevel::Info);
        assert_eq!(ErrorClass::Unavailable.log_level(), LogLevel::Warn);
        assert_eq!(ErrorClass::Internal.log_level(), LogLevel::Error);
    }

    #[test]
    fn internal_problem_hides_the_cause_from_the_body_but_keeps_it_for_the_log() {
        let p = Problem::internal(Repo(Db("connection refused host=10.0.3.7 password=hunter2")));
        let json = serde_json::to_string(&p.body("/api/v1/workspaces", "t-1")).unwrap_or_default();
        assert!(!json.contains("hunter2"));
        assert!(!json.contains("10.0.3.7"));
        assert!(json.contains(&p.error_id));
        assert_eq!(p.detail, INTERNAL_DETAIL);
        assert_eq!(
            p.source_chain().as_deref(),
            Some("không đọc được workspace: connection refused host=10.0.3.7 password=hunter2")
        );
    }

    #[test]
    fn body_follows_rfc_7807_and_carries_field_errors() {
        let p = Problem::validation("USER.INVALID", "Dữ liệu chưa hợp lệ.").with_field(
            "email",
            "FORMAT",
            "Email không đúng định dạng.",
        );
        let v = serde_json::to_value(p.body("/api/v1/users", "trace-9")).unwrap_or_default();
        assert_eq!(v["type"], "/docs/errors/user-invalid");
        assert_eq!(v["title"], "Validation failed");
        assert_eq!(v["status"], 422);
        assert_eq!(v["code"], "USER.INVALID");
        assert_eq!(v["instance"], "/api/v1/users");
        assert_eq!(v["trace_id"], "trace-9");
        assert_eq!(v["retryable"], false);
        assert_eq!(v["errors"][0]["field"], "email");
        assert!(v.get("retry_after_s").is_none());
    }

    #[test]
    fn each_problem_gets_its_own_error_id() {
        let a = Problem::not_found("X.NOT_FOUND", "Không tìm thấy.");
        let b = Problem::not_found("X.NOT_FOUND", "Không tìm thấy.");
        assert_ne!(a.error_id, b.error_id);
        assert_eq!(a.error_id.len(), 32);
    }

    #[test]
    fn status_override_keeps_the_class_and_rejects_non_error_codes() {
        let p = Problem::validation("HTTP.INVALID_BODY", "x").with_status(400);
        assert_eq!((p.status(), p.class), (400, ErrorClass::Validation));
        assert_eq!(Problem::validation("X.Y", "x").with_status(200).status(), 422);
    }

    #[test]
    fn a_problem_is_one_pointer_wide_so_results_stay_small() {
        assert_eq!(std::mem::size_of::<Problem>(), std::mem::size_of::<usize>());
    }

    #[test]
    fn rate_limited_carries_retry_after() {
        let p = Problem::rate_limited("QUOTA.LLM_TOKENS", "Đã dùng hết hạn mức.", 60);
        let v = serde_json::to_value(p.body("/x", "t")).unwrap_or_default();
        assert_eq!(v["status"], 429);
        assert_eq!(v["retry_after_s"], 60);
        assert_eq!(v["retryable"], true);
    }
}
