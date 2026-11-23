//! Băm mật khẩu argon2id (OWASP: m = 19 MiB, t = 2, p = 1).
//!
//! Băm và kiểm tốn vài chục mili giây CPU nên chạy trên luồng chặn
//! (`spawn_blocking`), không chặn luồng phục vụ request.

use std::sync::OnceLock;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use kaori_core::Problem;

use crate::crypto::random_bytes;

const MEMORY_KIB: u32 = 19 * 1024;
const ITERATIONS: u32 = 2;
const PARALLELISM: u32 = 1;

fn hasher() -> Result<Argon2<'static>, Problem> {
    let params = Params::new(MEMORY_KIB, ITERATIONS, PARALLELISM, None)
        .map_err(|e| Problem::internal_msg(format!("tham số argon2 sai: {e}")))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

fn hash_blocking(password: &str) -> Result<String, Problem> {
    let salt = SaltString::encode_b64(&random_bytes::<16>()?)
        .map_err(|e| Problem::internal_msg(format!("muối argon2: {e}")))?;
    hasher()?
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| Problem::internal_msg(format!("băm mật khẩu: {e}")))
}

/// Băm giả, dùng khi không có tài khoản: kiểm mật khẩu với nó tốn đúng thời
/// gian như kiểm thật, nên đo thời gian phản hồi không dò ra email nào tồn tại.
fn dummy_hash() -> &'static str {
    static DUMMY: OnceLock<String> = OnceLock::new();
    DUMMY.get_or_init(|| hash_blocking("kaori-dummy-password-for-timing").unwrap_or_default())
}

fn verify_blocking(password: &str, phc: Option<&str>) -> bool {
    let (target, real) = match phc {
        Some(h) => (h, true),
        None => (dummy_hash(), false),
    };
    let Ok(parsed) = PasswordHash::new(target) else {
        return false;
    };
    // Tham số lấy từ chính chuỗi băm: băm cũ với tham số cũ vẫn kiểm được.
    let ok = Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok();
    ok && real
}

/// Băm mật khẩu mới. Gọi `kaori_core::validate::password` trước để kiểm độ mạnh.
pub async fn hash(password: String) -> Result<String, Problem> {
    tokio::task::spawn_blocking(move || hash_blocking(&password))
        .await
        .map_err(Problem::internal)?
}

/// Kiểm mật khẩu với băm đã lưu. `None` (không có tài khoản, hoặc chưa đặt
/// mật khẩu) vẫn tốn thời gian như kiểm thật và luôn trả `false`.
pub async fn verify(password: String, phc: Option<String>) -> Result<bool, Problem> {
    tokio::task::spawn_blocking(move || verify_blocking(&password, phc.as_deref()))
        .await
        .map_err(Problem::internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_hash_verifies_only_its_own_password() {
        let h = hash("Mật-khẩu-đủ-dài-2026".into()).await.unwrap_or_default();
        assert!(h.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "{h}");
        assert!(verify("Mật-khẩu-đủ-dài-2026".into(), Some(h.clone()))
            .await
            .unwrap_or(false));
        assert!(!verify("mật-khẩu-khác".into(), Some(h.clone())).await.unwrap_or(true));
        // Cùng mật khẩu, hai lần băm khác nhau (muối mới).
        assert_ne!(h, hash("Mật-khẩu-đủ-dài-2026".into()).await.unwrap_or_default());
    }

    #[tokio::test]
    async fn no_account_never_verifies_even_with_the_dummy_password() {
        assert!(!verify("kaori-dummy-password-for-timing".into(), None)
            .await
            .unwrap_or(true));
        assert!(!verify("x".into(), Some("không-phải-băm".into())).await.unwrap_or(true));
    }
}
