//! Giới hạn tần suất theo địa chỉ IP cho các route xác thực công khai (BASE B4c).
//!
//! Chặn dò mật khẩu và giảm tải băm mật khẩu. Handler đặt
//! `AuthRateLimit<Nhóm>` làm tham số đầu tiên; vượt ngưỡng thì trả 429
//! `AUTH.RATE_LIMITED` kèm `Retry-After`, trước khi chạm cơ sở dữ liệu hay
//! băm mật khẩu. Ba nhóm, mỗi nhóm một xô riêng cho mỗi địa chỉ:
//!
//! - [`SignIn`]: đăng nhập, bước MFA, nhận lời mời, bật MFA (có băm mật khẩu
//!   hoặc kiểm mã). Ngưỡng `KAORI_AUTH_RATE_PER_MIN`.
//! - [`Refresh`]: làm mới token, lưu lượng bình thường của mọi phiên đang mở;
//!   ngưỡng gấp 10 để một văn phòng sau NAT không bị đẩy ra ngoài.
//! - [`PublicRead`]: đọc văn bản chính sách (công khai, mỗi lần mở một giao
//!   dịch); ngưỡng gấp 10.
//!
//! Địa chỉ: xem [`crate::routes::client_ip`]. IPv6 gom theo dải /64 (một máy
//! thường có cả dải), IPv4 dạng `::ffff:a.b.c.d` coi như `a.b.c.d`. Không biết
//! địa chỉ thì dồn vào một xô chung với trần gấp [`ANON_FACTOR`] lần.
//!
//! Bộ đếm trong bộ nhớ của từng tiến trình, cửa sổ trượt ước lượng từ hai thế
//! hệ bảng (thế hệ đổi mỗi [`WINDOW`]): mỗi lần đếm O(1), không quét bảng. Bảng
//! có trần cứng [`MAX_KEYS`]; đầy thì địa chỉ mới dồn vào một xô tràn chung.
//! Chạy N bản thì ngưỡng thực tế gấp N; cần chính xác trên nhiều bản thì
//! chuyển sang cổng `Cache` (Redis).
//!
//! Giới hạn theo IP KHÔNG giải được việc kẻ biết email khoá tạm tài khoản người
//! khác (khoá sau 5 lần sai, BASE mục 7): 5 lần trong 15 phút luôn dưới ngưỡng.

use std::collections::HashMap;
use std::marker::PhantomData;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use kaori_core::Problem;
use kaori_http::ApiError;

use crate::service::AuthService;

/// Độ dài cửa sổ đếm.
pub const WINDOW: Duration = Duration::from_secs(60);
/// Xô chung của request không rõ địa chỉ (và xô tràn) được gấp bấy nhiêu lần ngưỡng.
pub const ANON_FACTOR: u32 = 50;
/// Số khoá tối đa của một thế hệ bảng.
pub const MAX_KEYS: usize = 100_000;

/// Một nhóm route dùng chung một xô cho mỗi địa chỉ.
pub trait Bucket: Send + Sync + 'static {
    const NAME: u8;
    /// Ngưỡng của nhóm, gấp bao nhiêu lần `KAORI_AUTH_RATE_PER_MIN`.
    const FACTOR: u32;
}

/// Đăng nhập, MFA, nhận lời mời, bật MFA.
pub struct SignIn;
/// Làm mới token.
pub struct Refresh;
/// Đọc văn bản chính sách.
pub struct PublicRead;

impl Bucket for SignIn {
    const NAME: u8 = 0;
    const FACTOR: u32 = 1;
}
impl Bucket for Refresh {
    const NAME: u8 = 1;
    const FACTOR: u32 = 10;
}
impl Bucket for PublicRead {
    const NAME: u8 = 2;
    const FACTOR: u32 = 10;
}

/// Khoá của một xô: địa chỉ đã gom, hoặc xô chung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Who {
    V4(u32),
    /// 64 bit đầu của địa chỉ IPv6.
    V6Net(u64),
    /// Không rõ địa chỉ, hoặc bảng đã đầy.
    Shared,
}

fn who(ip: Option<IpAddr>) -> Who {
    match ip.map(|ip| ip.to_canonical()) {
        Some(IpAddr::V4(v4)) => Who::V4(u32::from(v4)),
        Some(IpAddr::V6(v6)) => Who::V6Net((u128::from(v6) >> 64) as u64),
        None => Who::Shared,
    }
}

#[derive(Default)]
struct Generations {
    started: Option<Instant>,
    current: HashMap<(u8, Who), u32>,
    previous: HashMap<(u8, Who), u32>,
}

/// Bộ đếm. Rẻ để sao chép (một con trỏ).
#[derive(Clone)]
pub struct RateLimiter {
    per_min: u32,
    state: Arc<Mutex<Generations>>,
}

impl RateLimiter {
    pub fn new(per_min: u32) -> Self {
        RateLimiter {
            per_min: per_min.max(1),
            state: Arc::new(Mutex::new(Generations::default())),
        }
    }

    /// Ghi nhận một request của `ip` vào nhóm `B`. Vượt ngưỡng thì trả số giây nên chờ.
    pub fn hit<B: Bucket>(&self, ip: Option<IpAddr>, now: Instant) -> Result<(), u32> {
        let limit = self.per_min.saturating_mul(B::FACTOR);
        // Mutex bị đầu độc (một luồng panic khi đang giữ) vẫn dùng tiếp: dữ liệu
        // chỉ là bộ đếm, sai một nhịp không hại bằng việc khoá luôn đăng nhập.
        let mut g = self.state.lock().unwrap_or_else(|p| p.into_inner());
        let started = *g.started.get_or_insert(now);
        let mut elapsed = now.saturating_duration_since(started);
        if elapsed >= WINDOW {
            // Qua một thế hệ thì thế hệ hiện tại thành thế hệ trước; qua hai thì bỏ cả hai.
            let previous = if elapsed >= WINDOW * 2 {
                HashMap::new()
            } else {
                std::mem::take(&mut g.current)
            };
            g.previous = previous;
            g.current = HashMap::new();
            let new_start = started + WINDOW * u32::try_from(elapsed.as_secs() / WINDOW.as_secs()).unwrap_or(1);
            g.started = Some(new_start);
            elapsed = now.saturating_duration_since(new_start);
        }
        let mut key = (B::NAME, who(ip));
        let mut limit = if key.1 == Who::Shared {
            limit.saturating_mul(ANON_FACTOR)
        } else {
            limit
        };
        if key.1 != Who::Shared && !g.current.contains_key(&key) && g.current.len() >= MAX_KEYS {
            key.1 = Who::Shared;
            limit = self.per_min.saturating_mul(B::FACTOR).saturating_mul(ANON_FACTOR);
        }
        // Cửa sổ trượt ước lượng: phần còn lại của thế hệ trước, tính theo tỉ lệ thời gian.
        let weight = 1.0 - elapsed.as_secs_f64() / WINDOW.as_secs_f64();
        let before = f64::from(g.previous.get(&key).copied().unwrap_or(0)) * weight;
        let now_count = g.current.get(&key).copied().unwrap_or(0);
        if before + f64::from(now_count) >= f64::from(limit) {
            // Làm tròn lên: chờ đúng số giây báo thì chắc chắn qua khỏi thế hệ này.
            let wait = WINDOW.saturating_sub(elapsed);
            let secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
            return Err(u32::try_from(secs.max(1)).unwrap_or(60));
        }
        *g.current.entry(key).or_insert(0) += 1;
        Ok(())
    }

    #[cfg(test)]
    fn keys(&self) -> usize {
        self.state
            .lock()
            .map(|g| g.current.len() + g.previous.len())
            .unwrap_or(0)
    }
}

/// Bộ trích kiểm tần suất cho nhóm `B`; đặt làm tham số ĐẦU TIÊN của handler.
pub struct AuthRateLimit<B: Bucket>(PhantomData<B>);

impl<S, B> FromRequestParts<S> for AuthRateLimit<B>
where
    AuthService: FromRef<S>,
    S: Send + Sync,
    B: Bucket,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let svc = AuthService::from_ref(state);
        let ip =
            crate::routes::client_ip(parts, svc.config().trusted_proxy_hops).or_else(|| crate::routes::peer_ip(parts));
        svc.rate_limiter().hit::<B>(ip, Instant::now()).map_err(|wait| {
            ApiError(Problem::rate_limited(
                "AUTH.RATE_LIMITED",
                "Bạn thử quá nhiều lần. Vui lòng chờ một chút rồi thử lại.",
                wait,
            ))
        })?;
        Ok(AuthRateLimit(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> Option<IpAddr> {
        s.parse().ok()
    }

    #[test]
    fn each_address_has_its_own_bucket_per_group_and_the_window_slides() {
        let rl = RateLimiter::new(3);
        let t0 = Instant::now();
        for _ in 0..3 {
            assert_eq!(rl.hit::<SignIn>(ip("10.0.0.1"), t0), Ok(()));
        }
        assert_eq!(
            rl.hit::<SignIn>(ip("10.0.0.1"), t0),
            Err(60),
            "lần thứ tư bị chặn, chờ trọn cửa sổ"
        );
        assert_eq!(
            rl.hit::<SignIn>(ip("10.0.0.2"), t0),
            Ok(()),
            "địa chỉ khác không bị ảnh hưởng"
        );
        assert_eq!(
            rl.hit::<Refresh>(ip("10.0.0.1"), t0),
            Ok(()),
            "làm mới token là xô riêng"
        );
        // Nửa cửa sổ sau: còn bị chặn (Retry-After làm tròn lên).
        assert_eq!(
            rl.hit::<SignIn>(ip("10.0.0.1"), t0 + Duration::from_millis(500)),
            Err(60)
        );
        // Sang thế hệ mới: phần của thế hệ trước giảm dần theo thời gian.
        assert!(
            rl.hit::<SignIn>(ip("10.0.0.1"), t0 + WINDOW).is_err(),
            "đầu thế hệ mới, 3 lần cũ còn nguyên trọng số"
        );
        assert_eq!(
            rl.hit::<SignIn>(ip("10.0.0.1"), t0 + WINDOW + Duration::from_secs(40)),
            Ok(())
        );
        assert_eq!(
            rl.hit::<SignIn>(ip("10.0.0.1"), t0 + WINDOW * 3),
            Ok(()),
            "qua hai thế hệ thì đếm lại từ đầu"
        );
    }

    #[test]
    fn an_ipv6_network_shares_one_bucket_and_mapped_ipv4_is_the_same_address() {
        let rl = RateLimiter::new(2);
        let t0 = Instant::now();
        assert!(rl.hit::<SignIn>(ip("2001:db8:0:1::1"), t0).is_ok());
        assert!(rl.hit::<SignIn>(ip("2001:db8:0:1:ffff::2"), t0).is_ok());
        assert!(
            rl.hit::<SignIn>(ip("2001:db8:0:1::abcd"), t0).is_err(),
            "đổi địa chỉ trong cùng /64 không thoát"
        );
        assert!(
            rl.hit::<SignIn>(ip("2001:db8:0:2::1"), t0).is_ok(),
            "dải /64 khác là xô khác"
        );
        assert!(rl.hit::<SignIn>(ip("203.0.113.7"), t0).is_ok());
        assert!(rl.hit::<SignIn>(ip("::ffff:203.0.113.7"), t0).is_ok());
        assert!(
            rl.hit::<SignIn>(ip("203.0.113.7"), t0).is_err(),
            "dạng mapped là cùng một địa chỉ"
        );
    }

    #[test]
    fn unknown_addresses_share_one_larger_bucket_and_the_table_never_outgrows_its_cap() {
        let rl = RateLimiter::new(2);
        let t0 = Instant::now();
        for _ in 0..(2 * ANON_FACTOR) {
            assert_eq!(rl.hit::<SignIn>(None, t0), Ok(()));
        }
        assert!(rl.hit::<SignIn>(None, t0).is_err());
        // Nhồi nhiều địa chỉ hơn trần: bảng không lớn quá trần, địa chỉ thừa vào xô tràn.
        let rl = RateLimiter::new(1000);
        for n in 0..(MAX_KEYS as u32 + 5_000) {
            let _ = rl.hit::<SignIn>(Some(IpAddr::from(n.to_be_bytes())), t0);
        }
        assert!(rl.keys() <= MAX_KEYS + 1, "bảng có trần cứng: {}", rl.keys());
    }
}
