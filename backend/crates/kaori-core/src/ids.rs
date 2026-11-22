//! Mã định danh. UUIDv7 (K-21): phần đầu là thời gian nên sắp xếp được theo
//! thứ tự sinh, tiện khi dò log theo `error_id` hoặc `request_id`.

use uuid::Uuid;

/// Mã mới, 32 ký tự hex thường, không gạch nối.
pub fn new_id() -> String {
    Uuid::now_v7().simple().to_string()
}

/// Mã do bên ngoài gửi vào (header `x-request-id`) có dùng lại được không:
/// 8 tới 64 ký tự chữ, số, gạch nối hoặc gạch dưới. Giá trị khác bị bỏ để
/// không ai chèn được nội dung tuỳ ý vào log.
pub fn is_safe_external_id(s: &str) -> bool {
    (8..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_time_ordered() {
        let a = new_id();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = new_id();
        assert_eq!(a.len(), 32);
        assert!(a < b);
    }

    #[test]
    fn external_ids_are_filtered() {
        assert!(is_safe_external_id("req-2026-11-22_abc"));
        assert!(!is_safe_external_id("short"));
        assert!(!is_safe_external_id("has space in it"));
        assert!(!is_safe_external_id("line\nbreak-injection"));
        assert!(!is_safe_external_id(&"x".repeat(65)));
    }
}
