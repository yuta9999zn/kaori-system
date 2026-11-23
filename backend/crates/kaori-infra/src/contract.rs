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
use crate::queue::{JobQueue, NewJob, QueueStats};
use crate::secrets::SecretStore;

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

    // Việc thiếu tenant, thiếu loại hoặc khoá chống trùng rỗng bị từ chối.
    for bad in [job("", "x.y"), job("t-a", " "), job("t-a", "x.y").dedupe(" ")] {
        assert!(
            matches!(q.enqueue(bad).await, Err(p) if p.class == ErrorClass::Validation),
            "việc không hợp lệ phải bị từ chối"
        );
    }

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

    // Việc đang được xử lý bị ẩn với worker khác.
    assert!(
        matches!(q.receive(vis).await, Ok(None)),
        "việc đang xử lý không được giao lần hai"
    );
    assert_eq!(q.stats().await.map(|s| s.running).ok(), Some(1));

    // Mã thuê cũ (worker đã hết hạn giữ việc) không xoá được việc.
    let mut stale = got.clone();
    stale.lease = "khong-phai-ma-thue".into();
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
        (dead[0].job.id.as_str(), dead[0].job.tenant_id.as_str()),
        (id2.as_str(), "t-b")
    );
    assert!(dead[0].reason.contains("llm vẫn quá thời hạn"));
    assert_eq!(q.stats().await.map(|s| s.dead).ok(), Some(1));

    // Việc lỗi giao lại được bằng tay, với số lần thử mới.
    assert_eq!(q.requeue_dead(&id2).await.ok(), Some(true));
    assert_eq!(
        q.requeue_dead(&id2).await.ok(),
        Some(false),
        "không còn trong hàng đợi lỗi"
    );
    let again = take(q, vis).await;
    assert_eq!((again.id.as_str(), again.attempt), (id2.as_str(), 1));
    assert!(q.nack(&again, "lại lỗi").await.is_ok());
    let last = take(q, vis).await;
    assert!(q.nack(&last, "lỗi hẳn").await.is_ok());
    assert_eq!(q.discard_dead(&id2).await.ok(), Some(true), "bỏ hẳn việc lỗi");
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
    assert_eq!(d1, d2, "phát lại không sinh việc trùng");
    assert_ne!(d1, d3, "khoá chống trùng tính theo tenant");
    let x = take(q, vis).await;
    let y = take(q, vis).await;
    assert!(matches!(q.receive(vis).await, Ok(None)));
    assert!(q.ack(&x).await.is_ok() && q.ack(&y).await.is_ok());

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
