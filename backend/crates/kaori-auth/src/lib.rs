//! Xác thực và phân quyền của backend Kaori (BASE B2).
//!
//! - [`password`]: băm argon2id; kiểm mật khẩu tốn cùng thời gian dù có tài khoản hay không.
//! - [`token`]: JWT EdDSA, khoá ký từ kho bí mật (K-18).
//! - [`service`]: đăng nhập, MFA, refresh xoay vòng có phát hiện dùng lại,
//!   đăng xuất, đổi pháp nhân, đồng ý chính sách (SRS-CONSENT).
//! - [`extract`]: bộ trích `Auth`, `PlatformAuth`, `ActiveSession`, `AnySession` —
//!   cách duy nhất handler có danh tính và `TenantContext` (K-12, GAP-039).
//! - [`permission`]: vai và quyền; module khai báo quyền bằng hằng `Permission`.
//! - [`routes`]: route `/auth/*`.
//!
//! Mỗi request đã đăng nhập kiểm lại trạng thái phiên trong cơ sở dữ liệu
//! (một câu lệnh), nên đăng xuất, khoá tài khoản và chính sách mới có hiệu lực
//! ngay thay vì chờ token hết hạn.

pub mod crypto;
pub mod extract;
pub mod idempotency;
pub mod invitation;
pub mod managers;
pub mod password;
pub mod permission;
pub mod ratelimit;
pub mod routes;
pub mod service;
pub mod token;
pub mod totp;

pub use extract::{ActiveSession, AnySession, Auth, AuthVerifier, Identity, PlatformAuth};
pub use idempotency::Idempotency;
pub use permission::{Permission, PermissionDoc, PlatformRole, Role};
pub use routes::Client;
pub use routes::{openapi, router};
pub use service::{AcceptOutcome, AuthConfig, AuthService, ClientInfo};
pub use token::{JwtKeys, SubjectKind};

/// Tên bí mật của khoá mã hoá bí mật TOTP (32 byte, base64).
pub const MFA_KEY_SECRET: &str = "auth/mfa_key";
