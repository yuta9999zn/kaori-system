//! Mảnh mật mã nhỏ dùng trong xác thực. Một thư viện mật mã duy nhất (`ring`),
//! không tự viết thuật toán: ở đây chỉ ghép các hàm có sẵn.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use kaori_core::Problem;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use ring::digest::{digest, SHA256};
use ring::rand::{SecureRandom, SystemRandom};

/// `N` byte ngẫu nhiên từ nguồn ngẫu nhiên của hệ điều hành.
pub fn random_bytes<const N: usize>() -> Result<[u8; N], Problem> {
    let mut out = [0u8; N];
    SystemRandom::new()
        .fill(&mut out)
        .map_err(|_| Problem::internal_msg("nguồn ngẫu nhiên của hệ điều hành không trả lời"))?;
    Ok(out)
}

/// Refresh token mới: 256 bit ngẫu nhiên, mã hoá base64url. Chỉ người dùng giữ
/// bản gốc; cơ sở dữ liệu giữ băm SHA-256.
pub fn new_refresh_token() -> Result<String, Problem> {
    Ok(URL_SAFE_NO_PAD.encode(random_bytes::<32>()?))
}

pub fn sha256_hex(data: &[u8]) -> String {
    digest(&SHA256, data)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Mã hoá đối xứng AES-256-GCM cho bí mật lưu trong cơ sở dữ liệu (bí mật
/// TOTP). Bản mã gắn với chủ của nó qua dữ liệu liên kết (`aad`): chép bản mã
/// của người này sang dòng của người khác thì giải mã thất bại.
///
/// Bản mã mang mã khoá ở đầu (`<mã khoá>:<base64>`): khi đổi khoá, biết ngay
/// bản mã nào còn dùng khoá cũ và cần mã hoá lại (quyết định D7, BASE).
pub struct SecretBox {
    key: LessSafeKey,
    kid: String,
}

impl std::fmt::Debug for SecretBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretBox([redacted])")
    }
}

impl SecretBox {
    /// Khoá là 32 byte, mã hoá base64 chuẩn (bí mật `auth/mfa_key`).
    pub fn from_base64(key_b64: &str) -> Result<Self, Problem> {
        let raw = STANDARD
            .decode(key_b64.trim())
            .map_err(|_| Problem::internal_msg("khoá mã hoá không phải base64"))?;
        let unbound = UnboundKey::new(&AES_256_GCM, &raw)
            .map_err(|_| Problem::internal_msg("khoá mã hoá phải dài đúng 32 byte"))?;
        Ok(SecretBox {
            key: LessSafeKey::new(unbound),
            kid: sha256_hex(&raw)[..8].to_string(),
        })
    }

    pub fn generate_key_base64() -> Result<String, Problem> {
        Ok(STANDARD.encode(random_bytes::<32>()?))
    }

    /// Mã khoá: 8 ký tự đầu của băm khoá. Không lộ gì về khoá.
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// Trả `<mã khoá>:base64(nonce || bản mã || thẻ xác thực)`.
    pub fn seal(&self, plaintext: &[u8], aad: &[u8]) -> Result<String, Problem> {
        let nonce_bytes = random_bytes::<NONCE_LEN>()?;
        let mut buf = plaintext.to_vec();
        self.key
            .seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce_bytes), Aad::from(aad), &mut buf)
            .map_err(|_| Problem::internal_msg("mã hoá bí mật thất bại"))?;
        let mut out = nonce_bytes.to_vec();
        out.extend_from_slice(&buf);
        Ok(format!("{}:{}", self.kid, STANDARD.encode(out)))
    }

    pub fn open(&self, sealed: &str, aad: &[u8]) -> Result<Vec<u8>, Problem> {
        let (kid, body) = sealed
            .split_once(':')
            .ok_or_else(|| Problem::internal_msg("bản mã bí mật thiếu mã khoá"))?;
        if kid != self.kid {
            return Err(Problem::internal_msg(format!(
                "bản mã dùng khoá {kid}, khoá hiện tại là {}: cần mã hoá lại",
                self.kid
            )));
        }
        let raw = STANDARD
            .decode(body)
            .map_err(|_| Problem::internal_msg("bản mã bí mật không phải base64"))?;
        if raw.len() <= NONCE_LEN {
            return Err(Problem::internal_msg("bản mã bí mật quá ngắn"));
        }
        let (nonce, body) = raw.split_at(NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| Problem::internal_msg("nonce sai độ dài"))?;
        let mut buf = body.to_vec();
        let plain = self
            .key
            .open_in_place(nonce, Aad::from(aad), &mut buf)
            .map_err(|_| Problem::internal_msg("giải mã bí mật thất bại: sai khoá hoặc bản mã không thuộc chủ này"))?;
        Ok(plain.to_vec())
    }
}

const B32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Base32 RFC 4648, không đệm: dạng ứng dụng xác thực (Google Authenticator…) nhận.
pub fn base32_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(5) * 8);
    let (mut buf, mut bits) = (0u32, 0u32);
    for &b in data {
        buf = (buf << 8) | u32::from(b);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(char::from(B32[((buf >> bits) & 31) as usize]));
        }
        buf &= (1 << bits) - 1;
    }
    if bits > 0 {
        out.push(char::from(B32[((buf << (5 - bits)) & 31) as usize]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base32_matches_rfc_4648_vectors() {
        // RFC 4648 mục 10, bỏ ký tự đệm.
        for (input, want) in [
            ("", ""),
            ("f", "MY"),
            ("fo", "MZXQ"),
            ("foo", "MZXW6"),
            ("foob", "MZXW6YQ"),
            ("fooba", "MZXW6YTB"),
            ("foobar", "MZXW6YTBOI"),
        ] {
            assert_eq!(base32_encode(input.as_bytes()), want, "{input}");
        }
    }

    #[test]
    fn sealed_secret_opens_only_for_its_owner_and_key() {
        let key = SecretBox::generate_key_base64().unwrap_or_default();
        let b = SecretBox::from_base64(&key).unwrap_or_else(|e| panic!("{e:?}"));
        let sealed = b.seal(b"totp-secret", b"user-a").unwrap_or_default();
        assert_eq!(b.open(&sealed, b"user-a").unwrap_or_default(), b"totp-secret");
        assert!(
            b.open(&sealed, b"user-b").is_err(),
            "bản mã chép sang người khác phải hỏng"
        );
        let other = SecretBox::from_base64(&SecretBox::generate_key_base64().unwrap_or_default())
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert!(other.open(&sealed, b"user-a").is_err(), "sai khoá phải hỏng");
        assert!(sealed.starts_with(&format!("{}:", b.kid())), "bản mã mang mã khoá");
        // Cùng bản rõ, hai lần mã hoá khác nhau (nonce mới mỗi lần).
        assert_ne!(sealed, b.seal(b"totp-secret", b"user-a").unwrap_or_default());
    }

    #[test]
    fn a_key_of_the_wrong_length_is_refused() {
        assert!(SecretBox::from_base64(&STANDARD.encode([0u8; 16])).is_err());
        assert!(SecretBox::from_base64("không phải base64").is_err());
    }

    #[test]
    fn refresh_tokens_are_long_and_unique() {
        let a = new_refresh_token().unwrap_or_default();
        let b = new_refresh_token().unwrap_or_default();
        assert_eq!(a.len(), 43);
        assert_ne!(a, b);
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
