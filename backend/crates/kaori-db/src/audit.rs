//! Nhật ký kiểm toán (K-6): ai làm gì, trên dữ liệu nào, kết quả ra sao.
//!
//! Bảng `audit_log` chỉ ghi thêm (migration 0153). Ghi trong CÙNG giao dịch
//! với thay đổi được ghi nhận: thay đổi lưu thì dòng nhật ký lưu, thay đổi bị
//! huỷ thì dòng nhật ký cũng không còn, không có nửa nọ nửa kia.

use std::collections::BTreeSet;
use std::sync::{LazyLock, RwLock};

use kaori_core::Problem;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::map_error;

/// Khoá cấp đầu được phép trong `details` (BASE 12.6 D, B6-SEC-22).
///
/// `details` là dữ liệu kiểm toán mà khách và nhân viên Kaori đọc lại; chỉ
/// những khoá đã liệt kê mới được ghi, để không ai vô tình đưa email, số điện
/// thoại hay chuỗi tìm kiếm vào nhật ký (K-5). Thêm khoá mới thì thêm vào đây
/// (nền) hoặc khai ở `Module::audit_detail_keys` (module).
pub const CORE_DETAIL_KEYS: &[&str] = &[
    "attempt",
    "changed",
    "country_code",
    "document",
    "documents",
    "from",
    "job_id",
    "kind",
    "language",
    "locked",
    "mfa",
    "new_invitation",
    "parent",
    "purpose",
    "reason",
    "requires_reconsent",
    "role",
    "subject_id",
    "subject_kind",
    "tenant_id",
    "version",
    "versions",
    "wanted",
    "workspaces",
];

static MODULE_DETAIL_KEYS: LazyLock<RwLock<BTreeSet<&'static str>>> = LazyLock::new(|| RwLock::new(BTreeSet::new()));

/// Thêm khoá `details` của một module vào danh sách được phép. Gọi khi dựng
/// sổ đăng ký module; gọi nhiều lần (nhiều sổ trong cùng tiến trình kiểm thử)
/// thì cộng dồn.
pub fn register_detail_keys(keys: &[&'static str]) {
    if keys.is_empty() {
        return;
    }
    let mut set = MODULE_DETAIL_KEYS
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    set.extend(keys.iter().copied());
}

fn detail_key_allowed(key: &str) -> bool {
    CORE_DETAIL_KEYS.contains(&key)
        || MODULE_DETAIL_KEYS
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(key)
}

/// Phần tên khoá gợi ý dữ liệu cá nhân hay văn bản tự do: không khoá nào được
/// chứa (module khai khoá cũng bị kiểm, ở `Registry::new`).
pub const FORBIDDEN_KEY_PARTS: &[&str] = &[
    "email", "phone", "name", "address", "query", "search", "ip", "password", "token", "secret", "note",
];

/// Tên khoá có chứa phần cấm (so theo từng đoạn ngăn bởi `_`).
pub fn detail_key_forbidden(key: &str) -> bool {
    key.split('_').any(|part| FORBIDDEN_KEY_PARTS.contains(&part))
}

fn scalar(v: &serde_json::Value) -> bool {
    !v.is_object() && !v.is_array()
}

/// `details` phải là đối tượng JSON chỉ có khoá được phép, giá trị là số,
/// chuỗi, đúng sai, null hoặc mảng các giá trị đó (không lồng đối tượng: một
/// khoá được phép không chở được cả một bản ghi). Sai là lỗi lập trình: trả
/// lỗi nội bộ, tên khoá chỉ nằm trong log.
pub fn validate_details(details: &serde_json::Value) -> Result<(), Problem> {
    let Some(obj) = details.as_object() else {
        return Err(Problem::internal_msg("audit details phải là đối tượng JSON"));
    };
    for (k, v) in obj {
        if !detail_key_allowed(k) {
            return Err(Problem::internal_msg(format!(
                "khoá `{k}` không có trong danh sách khoá kiểm toán được phép (audit::CORE_DETAIL_KEYS hoặc Module::audit_detail_keys)"
            )));
        }
        let ok = match v {
            serde_json::Value::Array(items) => items.iter().all(scalar),
            other => scalar(other),
        };
        if !ok {
            return Err(Problem::internal_msg(format!(
                "khoá kiểm toán `{k}` chỉ nhận giá trị đơn hoặc mảng giá trị đơn"
            )));
        }
    }
    Ok(())
}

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
    validate_details(&e.details)?;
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

#[cfg(test)]
mod detail_key_tests {
    use super::*;

    #[test]
    fn only_listed_keys_may_be_recorded() {
        assert!(validate_details(&serde_json::json!({ "role": "MANAGER", "reason": "x" })).is_ok());
        assert!(validate_details(&serde_json::json!({})).is_ok());
        let err = validate_details(&serde_json::json!({ "email": "a@b.vn" })).err();
        assert_eq!(err.map(|p| p.code.clone()).as_deref(), Some("INTERNAL.UNEXPECTED"));
        assert!(validate_details(&serde_json::json!(["role"])).is_err());
        assert!(validate_details(&serde_json::Value::Null).is_err());
        // Khoá được phép nhưng chở cả đối tượng: không được.
        assert!(validate_details(&serde_json::json!({ "changed": { "email": "a@b.vn" } })).is_err());
        assert!(validate_details(&serde_json::json!({ "workspaces": [{ "x": 1 }] })).is_err());
        assert!(validate_details(&serde_json::json!({ "workspaces": ["a", "b"], "mfa": true })).is_ok());
    }

    #[test]
    fn no_core_key_names_personal_data() {
        for k in CORE_DETAIL_KEYS {
            assert!(!detail_key_forbidden(k), "{k}");
        }
        assert!(detail_key_forbidden("email") && detail_key_forbidden("user_email") && detail_key_forbidden("ip"));
        assert!(!detail_key_forbidden("tip_count"), "so theo đoạn, không theo chuỗi con");
    }

    #[test]
    fn module_keys_accumulate_across_registrations() {
        assert!(validate_details(&serde_json::json!({ "zz_test_a": 1 })).is_err());
        register_detail_keys(&["zz_test_a"]);
        register_detail_keys(&["zz_test_b"]);
        assert!(validate_details(&serde_json::json!({ "zz_test_a": 1, "zz_test_b": 2 })).is_ok());
    }
}
