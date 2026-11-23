//! Băm mật khẩu argon2id (OWASP: m = 19 MiB, t = 2, p = 1).
//!
//! Băm và kiểm tốn vài chục mili giây CPU và 19 MiB bộ nhớ mỗi lần, nên:
//! - chạy trên luồng chặn (`spawn_blocking`), không chặn luồng phục vụ request;
//! - số lần chạy cùng lúc bị chặn trần (khoảng hai lần số lõi CPU). Dồn dập
//!   đăng nhập chỉ làm request phải chờ rồi nhận `AUTH.BUSY`, không làm cạn
//!   bộ nhớ của tiến trình.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use kaori_core::Problem;
use tokio::sync::Semaphore;

use crate::crypto::random_bytes;

const MEMORY_KIB: u32 = 19 * 1024;
const ITERATIONS: u32 = 2;
const PARALLELISM: u32 = 1;
/// Chờ chỗ trống tối đa bao lâu trước khi trả `AUTH.BUSY`.
const QUEUE_WAIT: Duration = Duration::from_secs(5);

fn gate() -> Arc<Semaphore> {
    static GATE: OnceLock<Arc<Semaphore>> = OnceLock::new();
    GATE.get_or_init(|| {
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
        Arc::new(Semaphore::new((cores * 2).max(2)))
    })
    .clone()
}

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

/// Băm giả, dùng khi không có tài khoản hoặc tài khoản không dùng được: kiểm
/// mật khẩu với nó tốn đúng thời gian như kiểm thật, nên đo thời gian phản hồi
/// không dò ra email nào tồn tại.
fn dummy_hash() -> Result<&'static str, Problem> {
    static DUMMY: OnceLock<Option<String>> = OnceLock::new();
    DUMMY
        .get_or_init(|| hash_blocking("kaori-dummy-password-for-timing").ok())
        .as_deref()
        .ok_or_else(|| Problem::internal_msg("không dựng được băm giả để cân bằng thời gian"))
}

fn verify_blocking(password: &str, phc: Option<&str>) -> Result<bool, Problem> {
    let (target, real) = match phc {
        Some(h) => (h, true),
        None => (dummy_hash()?, false),
    };
    let Ok(parsed) = PasswordHash::new(target) else {
        return Ok(false);
    };
    // Tham số lấy từ chính chuỗi băm: băm cũ với tham số cũ vẫn kiểm được.
    let ok = Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok();
    Ok(ok && real)
}

async fn run<T: Send + 'static>(f: impl FnOnce() -> Result<T, Problem> + Send + 'static) -> Result<T, Problem> {
    let permit = tokio::time::timeout(QUEUE_WAIT, gate().acquire_owned())
        .await
        .map_err(|_| {
            Problem::rate_limited(
                "AUTH.BUSY",
                "Hệ thống đang nhận nhiều yêu cầu đăng nhập. Vui lòng thử lại sau giây lát.",
                2,
            )
        })?
        .map_err(Problem::internal)?;
    // Giấy phép đi theo việc trên luồng chặn: request bị huỷ giữa chừng thì
    // chỗ chỉ được trả khi việc băm thật sự xong.
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        f()
    })
    .await
    .map_err(Problem::internal)?
}

/// Băm mật khẩu mới. Gọi `kaori_core::validate::password` trước để kiểm độ mạnh.
pub async fn hash(password: String) -> Result<String, Problem> {
    run(move || hash_blocking(&password)).await
}

/// Kiểm mật khẩu với băm đã lưu. `None` (không có tài khoản, chưa đặt mật
/// khẩu, hoặc tài khoản đang khoá) vẫn tốn thời gian như kiểm thật và luôn trả `false`.
pub async fn verify(password: String, phc: Option<String>) -> Result<bool, Problem> {
    run(move || verify_blocking(&password, phc.as_deref())).await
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

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_hashing_never_exceeds_the_gate() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NOW: AtomicUsize = AtomicUsize::new(0);
        static PEAK: AtomicUsize = AtomicUsize::new(0);
        let cap = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2) * 2;
        let tasks: Vec<_> = (0..cap.max(2) * 4)
            .map(|_| {
                tokio::spawn(run(|| {
                    let n = NOW.fetch_add(1, Ordering::SeqCst) + 1;
                    PEAK.fetch_max(n, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(20));
                    NOW.fetch_sub(1, Ordering::SeqCst);
                    Ok(())
                }))
            })
            .collect();
        for t in tasks {
            assert!(matches!(t.await, Ok(Ok(()))));
        }
        let peak = PEAK.load(Ordering::SeqCst);
        assert!(peak <= cap.max(2), "chạy cùng lúc {peak} > trần {cap}");
        assert!(peak >= 2, "trần phải cho chạy song song");
    }
}
