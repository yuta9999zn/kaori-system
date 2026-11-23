//! Giới hạn tần suất theo địa chỉ IP cho các route xác thực công khai (BASE B4c).
//!
//! Chặn dò mật khẩu và chặn kẻ biết email khoá tạm tài khoản người khác bằng
//! cách đăng nhập sai liên tục (khoá theo tài khoản ở B2 vẫn giữ). Handler đặt
//! [`AuthRateLimit`] làm tham số đầu tiên; vượt ngưỡng thì trả 429
//! `AUTH.RATE_LIMITED` kèm `Retry-After`, trước khi chạm cơ sở dữ liệu hay băm
//! mật khẩu.
//!
//! Địa chỉ IP: có proxy tin cậy (`KAORI_TRUSTED_PROXY_HOPS` > 0) thì lấy từ
//! `X-Forwarded-For` như [`crate::routes::forwarded_ip`]; không có thì lấy địa
//! chỉ kết nối trực tiếp. Không biết IP thì mọi request như vậy dồn vào MỘT xô
//! chung với trần gấp [`ANON_FACTOR`] lần: không chặn hẳn, nhưng cũng không để
//! kẻ giấu IP được dò không giới hạn.
//!
//! Bộ đếm nằm trong bộ nhớ của từng tiến trình (cửa sổ cố định 60 giây). Chạy
//! nhiều bản thì mỗi bản đếm riêng: ngưỡng thực tế nhân theo số bản. Đủ cho
//! một cụm nhỏ; khi cần chính xác trên nhiều bản thì chuyển sang Redis.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, FromRef, FromRequestParts};
use axum::http::request::Parts;
use kaori_core::Problem;
use kaori_http::ApiError;

use crate::routes::forwarded_ip;
use crate::service::AuthService;

/// Độ dài cửa sổ đếm.
pub const WINDOW: Duration = Duration::from_secs(60);
/// Xô chung của request không rõ IP được gấp bấy nhiêu lần ngưỡng.
pub const ANON_FACTOR: u32 = 50;
/// Số khoá giữ tối đa trước khi dọn khoá đã hết cửa sổ.
const MAX_KEYS: usize = 100_000;

/// Bộ đếm cửa sổ cố định. Rẻ để sao chép (một con trỏ).
#[derive(Clone)]
pub struct RateLimiter {
    per_min: u32,
    buckets: Arc<Mutex<HashMap<String, (Instant, u32)>>>,
}

impl RateLimiter {
    pub fn new(per_min: u32) -> Self {
        RateLimiter {
            per_min: per_min.max(1),
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Ghi nhận một request của `ip`. Vượt ngưỡng thì trả số giây nên chờ.
    pub fn hit(&self, ip: Option<IpAddr>, now: Instant) -> Result<(), u32> {
        let (key, limit) = match ip {
            Some(ip) => (ip.to_string(), self.per_min),
            None => ("anon".to_string(), self.per_min.saturating_mul(ANON_FACTOR)),
        };
        // Mutex bị đầu độc (một luồng panic khi đang giữ) vẫn dùng tiếp: dữ liệu
        // chỉ là bộ đếm, sai một nhịp không hại bằng việc khoá luôn đăng nhập.
        let mut map = self.buckets.lock().unwrap_or_else(|p| p.into_inner());
        if map.len() >= MAX_KEYS {
            map.retain(|_, (start, _)| now.duration_since(*start) < WINDOW);
        }
        let entry = map.entry(key).or_insert((now, 0));
        if now.duration_since(entry.0) >= WINDOW {
            *entry = (now, 0);
        }
        if entry.1 >= limit {
            let wait = WINDOW.saturating_sub(now.duration_since(entry.0)).as_secs().max(1);
            return Err(u32::try_from(wait).unwrap_or(60));
        }
        entry.1 += 1;
        Ok(())
    }
}

/// Bộ trích kiểm tần suất; đặt làm tham số ĐẦU TIÊN của handler công khai.
pub struct AuthRateLimit;

impl<S> FromRequestParts<S> for AuthRateLimit
where
    AuthService: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let svc = AuthService::from_ref(state);
        let hops = svc.config().trusted_proxy_hops;
        let ip = if hops > 0 {
            let xff = parts.headers.get("x-forwarded-for").and_then(|v| v.to_str().ok());
            forwarded_ip(xff, hops)
        } else {
            parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip())
        };
        svc.rate_limiter().hit(ip, Instant::now()).map_err(|wait| {
            ApiError(Problem::rate_limited(
                "AUTH.RATE_LIMITED",
                "Bạn thử quá nhiều lần. Vui lòng chờ một chút rồi thử lại.",
                wait,
            ))
        })?;
        Ok(AuthRateLimit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_address_has_its_own_window_and_the_window_resets() {
        let rl = RateLimiter::new(3);
        let a: IpAddr = [10, 0, 0, 1].into();
        let b: IpAddr = [10, 0, 0, 2].into();
        let t0 = Instant::now();
        for _ in 0..3 {
            assert_eq!(rl.hit(Some(a), t0), Ok(()));
        }
        let wait = rl.hit(Some(a), t0).err();
        assert!(
            wait.is_some_and(|w| (1..=60).contains(&w)),
            "lần thứ tư bị chặn: {wait:?}"
        );
        assert_eq!(rl.hit(Some(b), t0), Ok(()), "địa chỉ khác không bị ảnh hưởng");
        assert_eq!(rl.hit(Some(a), t0 + WINDOW), Ok(()), "hết cửa sổ thì đếm lại");
    }

    #[test]
    fn unknown_addresses_share_one_larger_bucket() {
        let rl = RateLimiter::new(2);
        let t0 = Instant::now();
        for _ in 0..(2 * ANON_FACTOR) {
            assert_eq!(rl.hit(None, t0), Ok(()));
        }
        assert!(rl.hit(None, t0).is_err());
    }
}
