//! Nhật ký kiểm toán (K-6): ai làm gì, trên dữ liệu nào, kết quả ra sao.
//!
//! Bảng `audit_log` chỉ ghi thêm (migration 0153). Ghi trong CÙNG giao dịch
//! với thay đổi được ghi nhận: thay đổi lưu thì dòng nhật ký lưu, thay đổi bị
//! huỷ thì dòng nhật ký cũng không còn, không có nửa nọ nửa kia.

use kaori_core::Problem;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::map_error;

/// Ai thực hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    User(Uuid),
    PlatformAdmin(Uuid),
    /// Việc nền hoặc chính hệ thống (không có người bấm).
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Success,
    Denied,
    Failed,
}

/// Một dòng nhật ký. `action` dạng `miền.việc`, ví dụ `auth.login`.
#[derive(Debug, Clone)]
pub struct AuditEntry<'a> {
    pub actor: Actor,
    pub action: &'static str,
    pub outcome: Outcome,
    pub workspace_id: Option<Uuid>,
    /// Pháp nhân sở hữu dòng nhật ký. Người trong phạm vi pháp nhân đọc được;
    /// `None` thì chỉ quản trị nền tảng đọc được.
    pub enterprise_id: Option<Uuid>,
    pub target_type: Option<&'a str>,
    pub target_id: Option<String>,
    pub request_id: Option<&'a str>,
    /// Chi tiết thêm. Không ghi mật khẩu, token, mã OTP hay dữ liệu cá nhân thô.
    pub details: serde_json::Value,
}

impl<'a> AuditEntry<'a> {
    pub fn new(actor: Actor, action: &'static str, outcome: Outcome) -> Self {
        AuditEntry {
            actor,
            action,
            outcome,
            workspace_id: None,
            enterprise_id: None,
            target_type: None,
            target_id: None,
            request_id: None,
            details: serde_json::Value::Object(Default::default()),
        }
    }

    pub fn workspace(mut self, id: Option<Uuid>) -> Self {
        self.workspace_id = id;
        self
    }

    pub fn enterprise(mut self, id: Option<Uuid>) -> Self {
        self.enterprise_id = id;
        self
    }

    pub fn target(mut self, kind: &'a str, id: impl ToString) -> Self {
        self.target_type = Some(kind);
        self.target_id = Some(id.to_string());
        self
    }

    pub fn request(mut self, request_id: Option<&'a str>) -> Self {
        self.request_id = request_id;
        self
    }

    pub fn details(mut self, details: serde_json::Value) -> Self {
        self.details = details;
        self
    }
}

/// Ghi một dòng trên giao dịch đang mở (`TenantTx::conn()` hoặc `AdminTx::conn()`).
pub async fn record(conn: &mut PgConnection, e: &AuditEntry<'_>) -> Result<(), Problem> {
    let (kind, actor_id) = match e.actor {
        Actor::User(id) => ("user", Some(id)),
        Actor::PlatformAdmin(id) => ("platform_admin", Some(id)),
        Actor::System => ("system", None),
    };
    let outcome = match e.outcome {
        Outcome::Success => "success",
        Outcome::Denied => "denied",
        Outcome::Failed => "failed",
    };
    sqlx::query(
        "INSERT INTO audit_log (id, workspace_id, enterprise_id, actor_kind, actor_id, action, \
                                target_type, target_id, outcome, request_id, details) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(Uuid::now_v7())
    .bind(e.workspace_id)
    .bind(e.enterprise_id)
    .bind(kind)
    .bind(actor_id)
    .bind(e.action)
    .bind(e.target_type)
    .bind(e.target_id.as_deref())
    .bind(outcome)
    .bind(e.request_id)
    .bind(&e.details)
    .execute(conn)
    .await
    .map_err(map_error)?;
    Ok(())
}
