//! Bộ kiểm thử hợp đồng của các cổng.
//!
//! Mỗi hàm nhận một bộ nối bất kỳ và kiểm đúng hợp đồng của cổng. Bộ nối trong
//! bộ nhớ, bộ nối trên đĩa và các bộ nối AWS viết sau này đều gọi cùng hàm
//! này trong kiểm thử của mình. Nhờ vậy "đổi bộ nối không đổi hành vi" là
//! điều được kiểm, không phải điều được hứa.
//!
//! Các hàm dùng `assert!`: gọi chúng từ kiểm thử.

use std::time::Duration;

use kaori_core::ErrorClass;
use serde_json::json;

use crate::object_store::{ObjectKey, ObjectStore, PutMode};
use crate::queue::{JobQueue, NewJob, QueueStats, MAX_DELAY, MAX_PAYLOAD_BYTES};
use crate::secrets::SecretStore;
use crate::weather::{valid_timezone, Place, WeatherSource};
use chrono::{Duration as Days, NaiveDate};

fn job(tenant: &str, kind: &str) -> NewJob {
    NewJob::new(tenant, kind, json!({"n": 1}))
}

async fn take(q: &dyn JobQueue, vis: Duration) -> crate::queue::Job {
    match q.receive(vis).await {
        Ok(Some(j)) => j,
        other => panic!("phải nhận được việc: {other:?}"),
    }
}

/// Hợp đồng của `JobQueue`. Hàng đợi phải rỗng, `max_attempts = 2` và giãn cách thử lại bằng 0.
pub async fn job_queue_contract(q: &dyn JobQueue) {
    let vis = Duration::from_secs(30);

    // Hàng đợi rỗng không giao gì.
    assert!(matches!(q.receive(vis).await, Ok(None)), "hàng đợi rỗng phải trả None");
    assert_eq!(q.stats().await.ok(), Some(QueueStats::default()));

    // Việc sai bị từ chối (lỗi của mã Kaori nên lớp internal), không panic, hàng đợi dùng tiếp được.
    let huge = NewJob::new("t-a", "x.y", json!({ "s": "x".repeat(MAX_PAYLOAD_BYTES) }));
    for bad in [
        job("", "x.y"),
        job("t-a", " "),
        job("t-a", "x.y").dedupe(" "),
        job("t-a", "x.y").dedupe("k".repeat(301)),
        job("t-a", "x.y").after(Duration::MAX),
        job("t-a", "x.y").after(MAX_DELAY + Duration::from_secs(1)),
        huge,
    ] {
        assert!(
            matches!(q.enqueue(bad).await, Err(p) if p.class == ErrorClass::Internal && p.code == "QUEUE.INVALID_JOB"),
            "việc không hợp lệ phải bị từ chối"
        );
    }
    assert_eq!(q.stats().await.ok(), Some(QueueStats::default()));

    // Xếp rồi nhận: đúng việc, đúng tenant, lần giao thứ nhất, có mã thuê.
    let Ok(id) = q.enqueue(job("t-a", "pipeline.clean")).await else {
        panic!("không xếp được việc")
    };
    let got = take(q, vis).await;
    assert_eq!(
        (got.id.as_str(), got.tenant_id.as_str(), got.kind.as_str(), got.attempt),
        (id.as_str(), "t-a", "pipeline.clean", 1)
    );
    assert!(!got.lease.is_empty(), "mỗi lần giao có mã thuê");
    assert_eq!(got.max_attempts, 2);
    assert!(!got.is_last_attempt());

    // Việc đang được xử lý bị ẩn với worker khác.
    assert!(
        matches!(q.receive(vis).await, Ok(None)),
        "việc đang xử lý không được giao lần hai"
    );
    assert_eq!(q.stats().await.map(|s| s.running).ok(), Some(1));

    // Mã thuê cũ (worker đã hết hạn giữ việc) không xoá được việc.
    let mut stale = got.clone();
    // Mã đúng định dạng của bộ nối (UUID) để chạm tới câu lệnh thật, không bị loại sớm.
    stale.lease = kaori_core::ids::new_id();
    assert!(q.ack(&stale).await.is_ok() && q.nack(&stale, "x").await.is_ok());
    assert_eq!(
        q.stats().await.map(|s| s.running).ok(),
        Some(1),
        "mã thuê sai không đổi gì"
    );

    // Báo xong: việc rời hàng đợi hẳn.
    assert!(q.ack(&got).await.is_ok());
    assert!(matches!(q.receive(vis).await, Ok(None)));

    // Báo thất bại: giao lại với số lần tăng và mã thuê mới; hết số lần thì vào hàng đợi lỗi kèm lý do.
    let Ok(id2) = q.enqueue(job("t-b", "llm.summarize")).await else {
        panic!("không xếp được việc")
    };
    let first = take(q, vis).await;
    assert!(q.nack(&first, "llm quá thời hạn").await.is_ok());
    let second = take(q, vis).await;
    assert_eq!((second.id.as_str(), second.attempt), (id2.as_str(), 2));
    assert_ne!(first.lease, second.lease, "lần giao mới có mã thuê mới");
    assert!(q.nack(&second, "llm vẫn quá thời hạn").await.is_ok());
    assert!(
        matches!(q.receive(vis).await, Ok(None)),
        "hết số lần thử thì không giao nữa"
    );
    let dead = q.dead_letters(10).await.unwrap_or_default();
    assert_eq!(dead.len(), 1, "việc hết số lần thử phải nằm trong hàng đợi lỗi");
    assert_eq!(
        (
            dead[0].id.as_str(),
            dead[0].tenant_id.as_str(),
            dead[0].kind.as_str(),
            dead[0].attempt
        ),
        (id2.as_str(), "t-b", "llm.summarize", 2)
    );
    assert_eq!(dead[0].reason, "llm vẫn quá thời hạn");
    assert_eq!(q.stats().await.map(|s| s.dead).ok(), Some(1));

    // Việc lỗi giao lại được bằng tay, với số lần thử mới; trả thông tin việc cho nhật ký kiểm toán.
    assert_eq!(
        q.requeue_dead(&id2).await.ok().flatten().map(|d| (d.tenant_id, d.kind)),
        Some(("t-b".to_string(), "llm.summarize".to_string()))
    );
    assert_eq!(
        q.requeue_dead(&id2).await.ok(),
        Some(None),
        "không còn trong hàng đợi lỗi"
    );
    let again = take(q, vis).await;
    assert_eq!((again.id.as_str(), again.attempt), (id2.as_str(), 1));
    assert!(q.nack(&again, "lại lỗi").await.is_ok());
    let last = take(q, vis).await;
    assert!(q.nack(&last, "lỗi hẳn").await.is_ok());
    assert_eq!(
        q.discard_dead(&id2).await.ok().flatten().map(|d| d.id),
        Some(id2.clone()),
        "bỏ hẳn việc lỗi"
    );
    assert_eq!(q.discard_dead(&id2).await.ok(), Some(None));
    assert_eq!(q.requeue_dead("khong-co").await.ok(), Some(None));
    assert!(q.dead_letters(10).await.unwrap_or_default().is_empty());

    // Chống trùng: cùng tenant, cùng loại, cùng khoá thì một việc; tenant khác là việc khác.
    let Ok(d1) = q.enqueue(job("t-a", "report.build").dedupe("evt-1")).await else {
        panic!("không xếp được việc")
    };
    let Ok(d2) = q.enqueue(job("t-a", "report.build").dedupe("evt-1")).await else {
        panic!("không xếp được việc")
    };
    let Ok(d3) = q.enqueue(job("t-b", "report.build").dedupe("evt-1")).await else {
        panic!("không xếp được việc")
    };
    assert_eq!(d1, d2, "phát lại khi việc còn chờ không sinh việc trùng");
    assert_ne!(d1, d3, "khoá chống trùng tính theo tenant");
    let x = take(q, vis).await;
    let Ok(d4) = q.enqueue(job("t-a", "report.build").dedupe("evt-1")).await else {
        panic!("không xếp được việc")
    };
    assert!(d4 == d1 || d4 == d3, "việc đang chạy vẫn chặn trùng");
    let y = take(q, vis).await;
    assert!(matches!(q.receive(vis).await, Ok(None)));
    assert!(q.ack(&x).await.is_ok() && q.ack(&y).await.is_ok());
    // Việc đã xong rời hàng đợi: phát lại sinh việc mới (người xử lý phải idempotent).
    let Ok(d5) = q.enqueue(job("t-a", "report.build").dedupe("evt-1")).await else {
        panic!("không xếp được việc")
    };
    assert!(d5 != d1 && d5 != d3, "việc đã xong không chặn trùng");
    // Việc lỗi cùng khoá: việc mới thay nó, không bị nuốt lặng lẽ.
    for reason in ["lỗi 1", "lỗi 2"] {
        let j = take(q, vis).await;
        assert!(q.nack(&j, reason).await.is_ok());
    }
    assert_eq!(q.dead_letters(10).await.map(|d| d.len()).ok(), Some(1));
    let Ok(d6) = q.enqueue(job("t-a", "report.build").dedupe("evt-1")).await else {
        panic!("không xếp được việc")
    };
    assert_ne!(d6, d5, "việc lỗi không chặn lần xếp lại");
    assert!(
        q.dead_letters(10).await.unwrap_or_default().is_empty(),
        "việc mới thay việc lỗi"
    );
    let z = take(q, vis).await;
    assert_eq!((z.id.as_str(), z.attempt), (d6.as_str(), 1));
    assert!(q.ack(&z).await.is_ok());

    // Lọc theo loại việc: worker chỉ nhận việc nó có người xử lý.
    let Ok(k1) = q.enqueue(job("t-a", "chi.ban.moi")).await else {
        panic!("không xếp được việc")
    };
    assert!(
        matches!(q.receive_for(vis, &[]).await, Ok(None)),
        "không có người xử lý thì không nhận"
    );
    assert!(matches!(q.receive_for(vis, &["loai.khac".to_string()]).await, Ok(None)));
    let Ok(Some(k)) = q
        .receive_for(vis, &["loai.khac".to_string(), "chi.ban.moi".to_string()])
        .await
    else {
        panic!("phải nhận được việc đúng loại")
    };
    assert_eq!(k.id, k1);
    assert!(q.ack(&k).await.is_ok());

    // Hẹn giờ: chưa tới giờ thì chưa giao.
    let Ok(_) = q
        .enqueue(job("t-a", "remind.later").after(Duration::from_secs(3600)))
        .await
    else {
        panic!("không xếp được việc")
    };
    assert!(matches!(q.receive(vis).await, Ok(None)), "việc hẹn giờ chưa tới giờ");
    assert_eq!(q.stats().await.map(|s| (s.ready, s.delayed)).ok(), Some((0, 1)));

    // Thứ tự: việc xếp trước được giao trước.
    let Ok(a) = q.enqueue(job("t-a", "x.one")).await else {
        panic!("không xếp được việc")
    };
    let Ok(b) = q.enqueue(job("t-a", "x.two")).await else {
        panic!("không xếp được việc")
    };
    let ja = take(q, vis).await;
    let jb = take(q, vis).await;
    assert_eq!((ja.id.clone(), jb.id.clone()), (a, b));
    assert!(q.ack(&ja).await.is_ok() && q.ack(&jb).await.is_ok());
}

/// Hợp đồng khi worker chết: việc hết hạn giữ được giao lại NGAY (không giãn
/// cách), giữ mã việc, tăng số lần, mã thuê mới; mã thuê cũ không còn tác dụng.
/// Hết hạn ở lần cuối thì vào hàng đợi lỗi với [`crate::EXPIRED_REASON`].
/// Hàng đợi phải rỗng, `max_attempts = 2`, giãn cách thử lại 1 giây trở lên.
/// Chờ thật cỡ vài lần `vis` (bộ nối dùng đồng hồ riêng nên không giả được giờ).
pub async fn job_queue_lease_contract(q: &dyn JobQueue, vis: Duration) {
    let Ok(id) = q.enqueue(job("t-a", "x.lease")).await else {
        panic!("không xếp được việc")
    };
    let first = take(q, vis).await;
    assert_eq!(q.stats().await.map(|s| s.running).ok(), Some(1));
    let again = poll(q, vis, vis * 4).await;
    assert_eq!(
        (again.id.as_str(), again.attempt),
        (id.as_str(), 2),
        "giao lại ngay, cùng việc"
    );
    assert_ne!(again.lease, first.lease);
    // Worker cũ báo muộn: không có tác dụng.
    assert!(q.ack(&first).await.is_ok() && q.nack(&first, "muộn").await.is_ok());
    assert_eq!(q.stats().await.map(|s| (s.running, s.dead)).ok(), Some((1, 0)));
    // Lần cuối cũng hết hạn: vào hàng đợi lỗi, không giao lần thứ ba.
    tokio::time::sleep(vis + vis / 2).await;
    assert!(matches!(q.receive(vis).await, Ok(None)), "hết lượt thì không giao nữa");
    let dead = q.dead_letters(10).await.unwrap_or_default();
    assert_eq!(dead.len(), 1);
    assert_eq!(
        (dead[0].id.as_str(), dead[0].reason.as_str()),
        (id.as_str(), crate::EXPIRED_REASON)
    );
    assert!(q.discard_dead(&id).await.is_ok());
}

/// Hỏi lặp tới khi có việc hoặc quá `within`.
async fn poll(q: &dyn JobQueue, vis: Duration, within: Duration) -> crate::queue::Job {
    let until = tokio::time::Instant::now() + within;
    loop {
        if let Ok(Some(j)) = q.receive(vis).await {
            return j;
        }
        assert!(
            tokio::time::Instant::now() < until,
            "không được giao lại trong {within:?}"
        );
        tokio::time::sleep(vis / 5).await;
    }
}

/// Hợp đồng của `ObjectStore`. Kho phải rỗng.
pub async fn object_store_contract(s: &dyn ObjectStore) {
    // Khoá không an toàn không tạo được, nên không tới được kho.
    for (tenant, path) in [
        ("", "a.csv"),
        ("t-a", ""),
        ("t-a", "../t-b/a.csv"),
        ("t-a", "/etc/passwd"),
        ("t-a", "a\\b.csv"),
        ("../x", "a.csv"),
    ] {
        assert!(
            ObjectKey::new(tenant, path).is_err(),
            "khoá ({tenant:?}, {path:?}) phải bị từ chối"
        );
    }
    let Ok(key) = ObjectKey::new("t-a", "bronze/2026/sales.csv") else {
        panic!("khoá hợp lệ bị từ chối")
    };
    let Ok(other) = ObjectKey::new("t-b", "bronze/2026/sales.csv") else {
        panic!("khoá hợp lệ bị từ chối")
    };
    assert_eq!(key.as_str(), "tenant/t-a/bronze/2026/sales.csv");

    // Chưa có: không tồn tại, đọc ra lỗi not_found, xoá không lỗi.
    assert!(matches!(s.exists(&key).await, Ok(false)));
    assert!(matches!(s.get(&key).await, Err(p) if p.class == ErrorClass::NotFound));
    assert!(s.delete(&key).await.is_ok());

    // Ghi rồi đọc ra đúng nội dung, kể cả byte không phải văn bản.
    let data = [0u8, 159, 146, 150, 10, 13, 255];
    assert!(s.put(&key, &data, PutMode::CreateOnly).await.is_ok());
    assert!(matches!(s.exists(&key).await, Ok(true)));
    assert_eq!(s.get(&key).await.unwrap_or_default(), data);

    // Chỉ-tạo-mới không ghi đè được (K-2); nội dung cũ còn nguyên.
    assert!(matches!(s.put(&key, b"khac", PutMode::CreateOnly).await, Err(p) if p.class == ErrorClass::Conflict));
    assert_eq!(s.get(&key).await.unwrap_or_default(), data);

    // Ghi đè khi được phép.
    assert!(s.put(&key, b"moi", PutMode::Overwrite).await.is_ok());
    assert_eq!(s.get(&key).await.unwrap_or_default(), b"moi");

    // Cùng đường dẫn ở tenant khác là tệp khác.
    assert!(matches!(s.exists(&other).await, Ok(false)));
    assert!(s.put(&other, b"cua t-b", PutMode::CreateOnly).await.is_ok());
    assert_eq!(s.get(&key).await.unwrap_or_default(), b"moi");

    // Xoá.
    assert!(s.delete(&key).await.is_ok());
    assert!(matches!(s.exists(&key).await, Ok(false)));
    assert!(matches!(s.exists(&other).await, Ok(true)));
    assert!(s.delete(&other).await.is_ok());
}

/// Hợp đồng của `SecretStore`. Kho phải có `present` với giá trị `expected`, và không có `absent`.
pub async fn secret_store_contract(s: &dyn SecretStore, present: &str, expected: &str, absent: &str) {
    let Ok(secret) = s.get(present).await else {
        panic!("phải đọc được bí mật {present}")
    };
    assert_eq!(secret.expose(), expected);
    // Bí mật không in được.
    assert!(
        !format!("{secret:?}").contains(expected),
        "Debug của Secret không được lộ giá trị"
    );

    // Thiếu bí mật là lỗi của hệ thống; phản hồi cho người gọi không nêu tên bí mật.
    let Err(p) = s.get(absent).await else {
        panic!("bí mật {absent} không được tồn tại")
    };
    assert_eq!(p.class, ErrorClass::Internal);
    assert!(!p.detail.contains(absent));
    assert!(
        p.source_chain().unwrap_or_default().contains(absent),
        "nguyên nhân gốc phải nêu tên bí mật còn thiếu"
    );
}

/// Hợp đồng của `WeatherSource`. Bộ nối phải có số liệu cho mọi ngày đã qua của
/// `from..=to` (với `to < today`) và ít nhất 11 địa điểm khớp `"Ha"`.
pub async fn weather_source_contract(
    w: &dyn WeatherSource,
    at: &Place,
    from: NaiveDate,
    to: NaiveDate,
    today: NaiveDate,
) {
    assert!(from < to && to < today, "đầu vào của bộ kiểm: from < to < today");
    let origin = w.origin();
    assert!(
        origin != "manual"
            && (1..=40).contains(&origin.len())
            && origin.starts_with(|c: char| c.is_ascii_lowercase())
            && origin
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
        "mã nguồn phải khớp ràng buộc của bảng: {origin}"
    );
    assert!(
        crate::weather::attribution(origin).is_some_and(|a| !a.trim().is_empty()),
        "mã nguồn {origin} phải có dòng ghi nguồn"
    );

    // Mỗi ngày tối đa một dòng, chỉ trong khoảng hỏi.
    let days = match w.daily(at, from, to, today).await {
        Ok(d) => d,
        Err(p) => panic!("phải đọc được thời tiết: {p:?}"),
    };
    assert!(!days.is_empty(), "nguồn có số liệu cho khoảng đã qua");
    let mut seen: Vec<NaiveDate> = days.iter().map(|d| d.day).collect();
    assert!(
        seen.iter().all(|d| *d >= from && *d <= to),
        "chỉ ngày trong khoảng: {seen:?}"
    );
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), days.len(), "mỗi ngày một dòng");

    // Không bao giờ có ngày sau hôm nay: dự báo không phải số liệu đã xảy ra.
    let ahead = w.daily(at, to, today + Days::days(5), today).await;
    assert!(
        ahead.is_ok_and(|d| d.iter().all(|x| x.day <= today)),
        "không trả ngày sau hôm nay"
    );
    // Khoảng ngược là rỗng, không phải lỗi.
    assert!(w.daily(at, to, from, today).await.is_ok_and(|d| d.is_empty()));

    // Tìm toạ độ: tối đa 10 kết quả, múi giờ đều dùng được.
    let hits = match w.places("Ha").await {
        Ok(h) => h,
        Err(p) => panic!("phải tìm được địa điểm: {p:?}"),
    };
    assert!(!hits.is_empty() && hits.len() <= 10, "1–10 địa điểm, có {}", hits.len());
    assert!(hits.iter().all(|h| valid_timezone(&h.timezone)));
}

/// Hợp đồng khi nguồn lỗi: lỗi tạm `WEATHER.UNAVAILABLE` (503, có `Retry-After`),
/// không panic, không lộ địa chỉ hay khoá trong phần người gọi thấy.
pub async fn weather_source_failure_contract(
    w: &dyn WeatherSource,
    at: &Place,
    from: NaiveDate,
    to: NaiveDate,
    today: NaiveDate,
) {
    for r in [
        w.daily(at, from, to, today).await.map(|_| ()),
        w.places("Ha").await.map(|_| ()),
    ] {
        let Err(p) = r else {
            panic!("nguồn lỗi thì phải trả lỗi")
        };
        assert_eq!(
            (p.class, p.code.as_str()),
            (ErrorClass::Unavailable, "WEATHER.UNAVAILABLE")
        );
        assert!(p.retry_after_s.is_some(), "lỗi tạm phải có Retry-After");
        assert!(!p.detail.contains("http"), "chi tiết không lộ địa chỉ: {}", p.detail);
        // Nguyên nhân chỉ vào log, nhưng log cũng không được mang khoá hay địa chỉ (K-18).
        let chain = p.source_chain().unwrap_or_default();
        assert!(
            !chain.contains("apikey") && !chain.contains("://"),
            "nguyên nhân không lộ khoá hay địa chỉ: {chain}"
        );
    }
}
