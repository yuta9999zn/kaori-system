//! Mã một lần theo thời gian (TOTP, RFC 6238) trên HMAC-SHA1, 6 chữ số, bước
//! 30 giây: đúng tham số mà mọi ứng dụng xác thực phổ biến dùng mặc định.

use kaori_core::Problem;
use ring::hmac;

use crate::crypto::{base32_encode, random_bytes};

pub const STEP_S: u64 = 30;
const DIGITS: u32 = 6;
/// Chấp nhận lệch một bước mỗi phía (đồng hồ điện thoại lệch tới 30 giây).
const SKEW_STEPS: u64 = 1;

/// Bí mật mới 160 bit (độ dài RFC 4226 khuyến nghị).
pub fn generate_secret() -> Result<[u8; 20], Problem> {
    random_bytes::<20>()
}

/// Mã HOTP (RFC 4226) của bộ đếm `counter`.
pub fn hotp(secret: &[u8], counter: u64, digits: u32) -> u32 {
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, secret);
    let tag = hmac::sign(&key, &counter.to_be_bytes());
    let h = tag.as_ref();
    let offset = usize::from(h[h.len() - 1] & 0x0f);
    let bin = (u32::from(h[offset] & 0x7f) << 24)
        | (u32::from(h[offset + 1]) << 16)
        | (u32::from(h[offset + 2]) << 8)
        | u32::from(h[offset + 3]);
    bin % 10u32.pow(digits)
}

/// Kiểm `code` tại thời điểm `now_unix`. Trả bước thời gian khớp, hoặc `None`.
///
/// Bước khớp phải lớn hơn `last_step` (bước của mã dùng gần nhất): một mã đã
/// dùng không dùng lại được, kể cả trong 30 giây nó còn hiệu lực.
pub fn verify(secret: &[u8], code: &str, now_unix: u64, last_step: Option<i64>) -> Option<u64> {
    let code = code.trim();
    if code.len() != DIGITS as usize || !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let want: u32 = code.parse().ok()?;
    let current = now_unix / STEP_S;
    let floor = last_step.and_then(|s| u64::try_from(s).ok());
    let mut matched = None;
    // Duyệt đủ cửa sổ, không dừng sớm, để thời gian không lộ vị trí khớp.
    for step in current.saturating_sub(SKEW_STEPS)..=current + SKEW_STEPS {
        let ok = hotp(secret, step, DIGITS) == want;
        if ok && floor.is_none_or(|f| step > f) && matched.is_none() {
            matched = Some(step);
        }
    }
    matched
}

/// Địa chỉ `otpauth://` để ứng dụng xác thực quét mã QR.
pub fn otpauth_uri(secret: &[u8], issuer: &str, account: &str) -> String {
    let label = format!("{}:{}", encode(issuer), encode(account));
    format!(
        "otpauth://totp/{label}?secret={}&issuer={}&algorithm=SHA1&digits={DIGITS}&period={STEP_S}",
        base32_encode(secret),
        encode(issuer)
    )
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'@') {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RFC_SECRET: &[u8] = b"12345678901234567890";

    #[test]
    fn matches_rfc_6238_sha1_vectors() {
        // RFC 6238 phụ lục B (8 chữ số).
        for (t, want) in [
            (59u64, 94_287_082u32),
            (1_111_111_109, 7_081_804),
            (1_111_111_111, 14_050_471),
            (1_234_567_890, 89_005_924),
            (2_000_000_000, 69_279_037),
        ] {
            assert_eq!(hotp(RFC_SECRET, t / STEP_S, 8), want, "t={t}");
        }
    }

    #[test]
    fn accepts_one_step_of_clock_skew_and_no_more() {
        let now = 1_234_567_890;
        let code = |t: u64| format!("{:06}", hotp(RFC_SECRET, t / STEP_S, DIGITS));
        assert!(verify(RFC_SECRET, &code(now), now, None).is_some());
        assert!(verify(RFC_SECRET, &code(now - 30), now, None).is_some());
        assert!(verify(RFC_SECRET, &code(now + 30), now, None).is_some());
        assert!(verify(RFC_SECRET, &code(now - 90), now, None).is_none());
    }

    #[test]
    fn a_used_code_cannot_be_replayed() {
        let now = 1_234_567_890;
        let code = format!("{:06}", hotp(RFC_SECRET, now / STEP_S, DIGITS));
        let step = verify(RFC_SECRET, &code, now, None).unwrap_or_default();
        let last = i64::try_from(step).unwrap_or_default();
        assert_eq!(verify(RFC_SECRET, &code, now + 5, Some(last)), None);
    }

    #[test]
    fn malformed_codes_are_refused() {
        for c in ["", "12345", "1234567", "12a456", "１２３４５６"] {
            assert!(verify(RFC_SECRET, c, 59, None).is_none(), "{c}");
        }
    }

    #[test]
    fn otpauth_uri_escapes_the_label() {
        let uri = otpauth_uri(b"foobar", "Kaori", "an nguyen@x.vn");
        assert_eq!(
            uri,
            "otpauth://totp/Kaori:an%20nguyen@x.vn?secret=MZXW6YTBOI&issuer=Kaori&algorithm=SHA1&digits=6&period=30"
        );
    }
}
