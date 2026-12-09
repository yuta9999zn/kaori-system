//! Kiểm và chuẩn hoá dữ liệu nhập (GAP-031, CR-009).
//!
//! Mỗi trường có đúng một định nghĩa, nằm ở sổ quy tắc ràng buộc của bộ tài
//! liệu (`docs/source/data/validation_rules.json`) và được cài ở đây:
//!
//! | Trường | Quy tắc | Chuẩn |
//! |---|---|---|
//! | Mật khẩu | VR-003 | OWASP ASVS mục 2.1 |
//! | Số điện thoại | VR-008 | ITU-T E.164 |
//! | Ngày giờ | VR-019 | RFC 3339 |
//! | Mã định danh | VR-018 | RFC 9562 |
//!
//! Lỗi trả về là `Problem` lớp `validation`, kèm lỗi theo trường; mã của lỗi
//! theo trường là mã thông báo trong sổ thông báo (`USR-ERR4` sai định dạng,
//! `USR-ERR5` sai độ dài) để giao diện hiện đúng câu.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::Problem;

/// Sai định dạng hoặc nội dung không được phép (sổ thông báo).
pub const MSG_INVALID: &str = "USR-ERR4";
/// Sai độ dài (sổ thông báo).
pub const MSG_LENGTH: &str = "USR-ERR5";

const PASSWORD_MIN: usize = 12;
const PASSWORD_MAX: usize = 128;

/// Mật khẩu phổ biến nhất. Danh sách đầy đủ (mật khẩu phổ biến và đã lộ) được
/// nạp ở lát xác thực S1 (PLAN-GAPS mục 4.2 việc 4); danh sách này chặn những
/// mật khẩu hay gặp nhất đủ độ dài.
const COMMON_PASSWORDS: &[&str] = &[
    "123456789012",
    "1234567890123",
    "12345678901234",
    "qwertyuiopas",
    "qwerty123456",
    "password1234",
    "password12345",
    "passwordpassword",
    "abcdefghijkl",
    "111111111111",
    "000000000000",
    "123123123123",
    "iloveyou1234",
    "adminadmin123",
    "administrator",
    "welcome12345",
    "letmein12345",
    "matkhau12345",
    "matkhaumoi123",
    "anhyeuem1234",
    "abc123456789",
    "1q2w3e4r5t6y",
    "zaq12wsxcde3",
    "changeme1234",
];

fn field_problem(field: &str, code: &str, message: &str) -> Problem {
    Problem::validation("VALIDATION.INVALID_FIELD", "Dữ liệu chưa hợp lệ.").with_field(field, code, message)
}

/// VR-003. `email` dùng để chặn mật khẩu chứa phần tên của email.
pub fn password(value: &str, email: Option<&str>) -> Result<(), Problem> {
    let len = value.chars().count();
    if !(PASSWORD_MIN..=PASSWORD_MAX).contains(&len) {
        return Err(field_problem(
            "password",
            MSG_LENGTH,
            &format!("Mật khẩu phải có từ {PASSWORD_MIN} tới {PASSWORD_MAX} ký tự."),
        ));
    }
    if value.chars().any(char::is_control) {
        return Err(field_problem(
            "password",
            MSG_INVALID,
            "Mật khẩu có ký tự không in được.",
        ));
    }
    let lower = value.to_lowercase();
    if COMMON_PASSWORDS.contains(&lower.as_str()) {
        return Err(field_problem(
            "password",
            MSG_INVALID,
            "Mật khẩu này quá phổ biến; hãy chọn mật khẩu khác.",
        ));
    }
    if let Some(local) = email.and_then(|e| e.split('@').next()).map(str::to_lowercase) {
        if local.chars().count() >= 3 && lower.contains(&local) {
            return Err(field_problem(
                "password",
                MSG_INVALID,
                "Mật khẩu không được chứa tên trong địa chỉ email.",
            ));
        }
    }
    Ok(())
}

/// VR-008. Trả số ở dạng E.164, ví dụ `+84912345678`.
pub fn phone(value: &str) -> Result<String, Problem> {
    let bad_chars = || {
        field_problem(
            "phone",
            MSG_INVALID,
            "Số điện thoại chỉ gồm chữ số, dấu cách, gạch ngang, ngoặc và dấu + ở đầu.",
        )
    };
    let trimmed = value.trim();
    let mut digits = String::new();
    // Dấu + chỉ hợp lệ một lần, trước mọi chữ số: "+84…", "(+84) …".
    let mut plus = false;
    for c in trimmed.chars() {
        match c {
            '0'..='9' => digits.push(c),
            '+' if !plus && digits.is_empty() => plus = true,
            ' ' | '-' | '(' | ')' | '.' => {}
            _ => return Err(bad_chars()),
        }
    }
    let international = plus || digits.starts_with("00");
    let e164 = if plus {
        format!("+{digits}")
    } else if let Some(rest) = digits.strip_prefix("00") {
        format!("+{rest}")
    } else if let Some(rest) = digits.strip_prefix('0') {
        format!("+84{rest}")
    } else {
        return Err(field_problem(
            "phone",
            MSG_INVALID,
            "Số điện thoại cần bắt đầu bằng 0 hoặc mã nước (+84, +81…).",
        ));
    };
    let body = &e164[1..];
    if !(7..=15).contains(&body.len()) || body.starts_with('0') {
        return Err(field_problem("phone", MSG_LENGTH, "Số điện thoại không đúng độ dài."));
    }
    if let Some(national) = body.strip_prefix("84") {
        // Số Việt Nam: 9 hoặc 10 chữ số sau mã nước.
        if !(9..=10).contains(&national.len()) {
            return Err(field_problem(
                "phone",
                MSG_LENGTH,
                "Số điện thoại Việt Nam cần 10 hoặc 11 chữ số kể cả số 0 đầu.",
            ));
        }
    } else if !international {
        return Err(bad_chars());
    }
    Ok(e164)
}

/// VR-019. Ngày giờ RFC 3339 có múi giờ, trả về theo UTC.
pub fn timestamp(field: &str, value: &str) -> Result<DateTime<Utc>, Problem> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|t| t.with_timezone(&Utc))
        .map_err(|_| field_problem(field, MSG_INVALID, "Ngày giờ cần theo dạng 2026-11-23T09:30:00+07:00."))
}

/// VR-018. Nhận mọi UUID hợp lệ theo RFC 9562 (phiên bản 1 tới 8), không
/// phân biệt hoa thường. Việc mã có thuộc tenant hay không do lớp truy cập dữ
/// liệu quyết định; mã của tenant khác phải trả 404.
pub fn id(field: &str, value: &str) -> Result<Uuid, Problem> {
    let bad = || field_problem(field, MSG_INVALID, "Mã định danh không hợp lệ.");
    // Chỉ nhận dạng có gạch nối 36 ký tự; dạng khác (không gạch, có ngoặc, có tiền tố urn) là dấu hiệu lỗi ở phía gọi.
    if value.len() != 36 {
        return Err(bad());
    }
    let id = Uuid::parse_str(value).map_err(|_| bad())?;
    let version_ok = (1..=8).contains(&id.get_version_num());
    if !version_ok || id.get_variant() != uuid::Variant::RFC4122 {
        return Err(bad());
    }
    Ok(id)
}

/// Ký tự đổi chiều chữ (Unicode bidi): làm chữ hiện khác thứ tự lưu, dùng để
/// giả tên hay giả phần đuôi tệp. Không nhận ở chữ người dùng nhập.
pub fn bidi_control(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}')
}

/// Ký tự không hiện ra (độ rộng 0, dấu nối từ, gạch nối mềm, BOM, ngắt dòng
/// và ngắt đoạn Unicode): "RJ" và "R\u{200B}J" là hai tên khác nhau nhưng
/// trông giống hệt. Không nhận ở tên.
pub fn invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' | '\u{180E}' | '\u{200B}'..='\u{200D}' | '\u{2028}' | '\u{2029}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}'
    )
}

/// Ký tự không được có trong một tên (một dòng, để người đọc phân biệt): ký
/// tự điều khiển, đổi chiều chữ, hay không hiện ra.
pub fn hidden(c: char) -> bool {
    c.is_control() || bidi_control(c) || invisible(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorClass;

    fn field_code(p: &Problem) -> (&str, &str) {
        let f = &p.fields[0];
        (f.field.as_str(), f.code.as_str())
    }

    #[test]
    fn password_length_follows_asvs_and_counts_characters_not_bytes() {
        assert!(
            password("đây là mật khẩu", None).is_ok(),
            "chữ có dấu và dấu cách được phép"
        );
        assert!(password(&"a".repeat(128), None).is_ok());
        let short = password("ngan-11-kytu", None);
        assert!(short.is_ok(), "đúng 12 ký tự là hợp lệ");
        for bad in ["11-ky-tu-ab", &"a".repeat(129)] {
            let Err(p) = password(bad, None) else {
                panic!("{bad} phải bị từ chối")
            };
            assert_eq!(p.class, ErrorClass::Validation);
            assert_eq!(field_code(&p), ("password", MSG_LENGTH));
        }
        // 12 ký tự tiếng Việt là 12 ký tự, dù nhiều hơn 12 byte.
        assert!(password("ăâđêôơưăâđêô", None).is_ok());
    }

    #[test]
    fn password_has_no_composition_rule_but_rejects_common_and_email_based_values() {
        assert!(
            password("toanchuthuongkhongso", None).is_ok(),
            "không bắt buộc chữ hoa, số, ký tự đặc biệt"
        );
        let Err(p) = password("Password1234", None) else {
            panic!("mật khẩu phổ biến phải bị từ chối")
        };
        assert_eq!(field_code(&p), ("password", MSG_INVALID));
        let Err(p) = password("nguyenvan-2026-x", Some("nguyenvan@kaori.vn")) else {
            panic!("mật khẩu chứa tên email phải bị từ chối")
        };
        assert_eq!(field_code(&p), ("password", MSG_INVALID));
        assert!(
            password("hoan-toan-khac-2026", Some("an@kaori.vn")).is_ok(),
            "tên email quá ngắn thì không xét"
        );
        assert!(password("co\u{7}kytu-dieukhien", None).is_err());
    }

    #[test]
    fn phone_is_normalised_to_e164() {
        for (input, want) in [
            ("0912345678", "+84912345678"),
            ("+84 912-345-678", "+84912345678"),
            ("(+84) 912 345 678", "+84912345678"),
            ("0084912345678", "+84912345678"),
            ("02838123456", "+842838123456"),
            ("+81 3-1234-5678", "+81312345678"),
        ] {
            assert_eq!(phone(input).unwrap_or_default(), want, "{input}");
        }
    }

    #[test]
    fn invalid_phones_are_rejected_with_the_right_message() {
        let Err(p) = phone("091234567a") else {
            panic!("chữ cái phải bị từ chối")
        };
        assert_eq!(field_code(&p), ("phone", MSG_INVALID));
        let Err(p) = phone("09123456") else {
            panic!("số Việt Nam quá ngắn phải bị từ chối")
        };
        assert_eq!(field_code(&p), ("phone", MSG_LENGTH));
        assert!(phone("912345678").is_err(), "thiếu số 0 hoặc mã nước");
        assert!(phone("+0912345678").is_err(), "mã nước không bắt đầu bằng 0");
        assert!(phone("+1234567890123456").is_err(), "quá 15 chữ số");
        assert!(phone("09+12345678").is_err(), "dấu + chỉ ở đầu");
    }

    #[test]
    fn timestamps_need_an_offset_and_come_back_in_utc() {
        let t = timestamp("start_at", "2026-11-23T09:30:00+07:00").unwrap_or_default();
        assert_eq!(t.to_rfc3339(), "2026-11-23T02:30:00+00:00");
        for bad in [
            "2026-11-23 09:30:00",
            "23/11/2026 09:30",
            "2026-11-23T09:30:00",
            "2026-02-30T00:00:00Z",
        ] {
            let Err(p) = timestamp("start_at", bad) else {
                panic!("{bad} phải bị từ chối")
            };
            assert_eq!(field_code(&p), ("start_at", MSG_INVALID));
        }
    }

    #[test]
    fn ids_accept_every_rfc9562_version_including_v4_and_v7() {
        let v4 = "3f748432-1c2b-4d3e-8f90-123456789abc";
        let v7 = Uuid::now_v7().hyphenated().to_string();
        assert!(id("run_id", v4).is_ok());
        assert!(id("run_id", &v7).is_ok());
        assert!(id("run_id", &v7.to_uppercase()).is_ok());
        for bad in [
            "",
            "khong-phai-uuid",
            "3f7484321c2b4d3e8f90123456789abc",
            "00000000-0000-0000-0000-000000000000",
            "3f748432-1c2b-4d3e-cf90-123456789abc",
        ] {
            let Err(p) = id("run_id", bad) else {
                panic!("{bad:?} phải bị từ chối")
            };
            assert_eq!(field_code(&p), ("run_id", MSG_INVALID));
        }
    }

    #[test]
    fn names_refuse_characters_a_reader_cannot_see() {
        for c in [
            '\u{0007}', '\u{202E}', '\u{2067}', '\u{200B}', '\u{200D}', '\u{FEFF}', '\u{2028}', '\u{00AD}',
        ] {
            assert!(hidden(c), "U+{:04X}", u32::from(c));
        }
        for c in ['a', 'ă', 'ệ', 'ア', '漢', ' ', '-', '・', '🍺'] {
            assert!(!hidden(c), "{c}");
        }
        assert!(bidi_control('\u{061C}') && !bidi_control('\u{200B}'));
        assert!(invisible('\u{2060}') && !invisible('\u{202E}'));
    }
}
