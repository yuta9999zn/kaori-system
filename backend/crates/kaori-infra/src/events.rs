//! Sự kiện có kiểu, phát tới nhiều người nhận, chạy trên [`JobQueue`] (BASE B4d).
//!
//! Thay Kafka của hệ thống cũ. Kafka ở đó chỉ dùng như bộ kích hoạt việc nền:
//! một sự kiện (ví dụ "làm sạch xong") kích hoạt một hoặc vài việc (phân tích,
//! tổng hợp Gold); không chỗ nào dựa vào thứ tự theo khoá, replay hay
//! exactly-once. Ở đây:
//!
//! - Mỗi sự kiện là một kiểu Rust khai [`Event::KIND`] dạng `miền.sự_kiện.vN`.
//!   Chỉ được THÊM trường; đổi nghĩa hay bỏ trường thì tăng `vN` và phát song
//!   song hai bản trong thời gian chuyển.
//! - [`Subscriptions`] ghi sự kiện nào kích hoạt những loại việc nào. Phát một
//!   sự kiện = xếp một việc cho mỗi người nhận, khoá chống trùng là mã sự kiện:
//!   phát lại cùng mã khi việc còn sống không sinh việc trùng. Việc đã xong thì
//!   phát lại sinh việc mới, nên người nhận phải idempotent.
//! - Phát trong giao dịch nghiệp vụ bằng `kaori_db::queue::publish_in`: ghi dữ
//!   liệu và phát sự kiện cùng commit hoặc cùng huỷ.
//! - Người nhận phải idempotent (giao ít nhất một lần): ghi bằng khoá tự
//!   nhiên hoặc upsert.

use std::collections::HashMap;

use kaori_core::{ErrorClass, Problem};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::queue::{JobQueue, NewJob};

/// Một loại sự kiện.
pub trait Event: Serialize + DeserializeOwned + Send + Sync + 'static {
    /// `miền.sự_kiện.vN`, ví dụ `pipeline.silver_completed.v1`.
    const KIND: &'static str;
}

/// Phong bì của sự kiện, cũng là nội dung (`payload`) của việc người nhận nhận được.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope<E> {
    /// Mã sự kiện; cùng mã thì là cùng một sự kiện (chống trùng).
    pub event_id: String,
    pub kind: String,
    pub tenant_id: String,
    /// Thời điểm phát, RFC 3339.
    pub occurred_at: String,
    pub data: E,
}

/// Sự kiện nào kích hoạt những loại việc nào. Dựng một lần lúc khởi động, cả
/// vai `api` (phát) lẫn vai `worker` (nhận) dùng cùng bảng này.
#[derive(Debug, Clone, Default)]
pub struct Subscriptions {
    by_event: HashMap<&'static str, Vec<String>>,
}

impl Subscriptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sự kiện `E` kích hoạt việc loại `job_kind`. Đăng ký lại cùng cặp thì
    /// không đổi gì. Một loại việc chỉ nên nhận một sự kiện: người xử lý đọc
    /// nội dung thành đúng một kiểu (`Handlers::on_event`); loại việc đã gắn
    /// với sự kiện khác thì ghi log lỗi `events.subscription.conflict`.
    pub fn on<E: Event>(mut self, job_kind: &str) -> Self {
        if let Some((other, _)) = self
            .by_event
            .iter()
            .find(|(ev, kinds)| **ev != E::KIND && kinds.iter().any(|k| k == job_kind))
        {
            tracing::error!(
                job_kind,
                event = E::KIND,
                other_event = *other,
                "events.subscription.conflict"
            );
        }
        let subs = self.by_event.entry(E::KIND).or_default();
        if !subs.iter().any(|k| k == job_kind) {
            subs.push(job_kind.to_string());
        }
        self
    }

    /// Các loại việc nhận sự kiện `kind`.
    pub fn subscribers(&self, kind: &str) -> &[String] {
        self.by_event.get(kind).map_or(&[], Vec::as_slice)
    }

    /// Các việc cần xếp cho một sự kiện: một việc cho mỗi người nhận.
    pub fn jobs_for<E: Event>(&self, tenant_id: &str, event_id: &str, data: &E) -> Result<Vec<NewJob>, Problem> {
        if event_id.trim().is_empty() || event_id.chars().count() > 200 {
            // Mã sự kiện do mã Kaori đặt, không do người dùng gửi.
            return Err(Problem::new(
                ErrorClass::Internal,
                "EVENT.INVALID_ID",
                "Mã sự kiện phải dài 1–200 ký tự.",
            ));
        }
        let envelope = Envelope {
            event_id: event_id.to_string(),
            kind: E::KIND.to_string(),
            tenant_id: tenant_id.to_string(),
            occurred_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            data,
        };
        let payload = serde_json::to_value(&envelope).map_err(Problem::internal)?;
        Ok(self
            .subscribers(E::KIND)
            .iter()
            .map(|job_kind| NewJob::new(tenant_id, job_kind.clone(), payload.clone()).dedupe(event_id))
            .collect())
    }
}

/// Phát một sự kiện ngoài giao dịch (không có thao tác ghi nào đi kèm). Có
/// giao dịch nghiệp vụ thì dùng `kaori_db::queue::publish_in`.
///
/// `event_id` bắt buộc và phải ổn định qua các lần thử lại (ví dụ
/// `silver:<mã lần chạy>`): lỗi giữa chừng để lại một phần người nhận đã có
/// việc, và lần phát lại cùng mã không sinh việc trùng cho họ.
pub async fn publish<E: Event>(
    queue: &dyn JobQueue,
    subs: &Subscriptions,
    tenant_id: &str,
    event_id: &str,
    data: &E,
) -> Result<(), Problem> {
    for job in subs.jobs_for(tenant_id, event_id, data)? {
        queue.enqueue(job).await?;
    }
    Ok(())
}

/// Đọc phong bì sự kiện từ nội dung của một việc.
pub fn decode<E: Event>(payload: &serde_json::Value) -> Result<Envelope<E>, Problem> {
    let env: Envelope<E> = serde_json::from_value(payload.clone()).map_err(|e| {
        Problem::validation(
            "EVENT.INVALID_PAYLOAD",
            "Nội dung sự kiện không đúng hình dạng của loại sự kiện.",
        )
        .with_source(e)
    })?;
    if env.kind != E::KIND {
        return Err(Problem::validation(
            "EVENT.KIND_MISMATCH",
            "Việc mang sự kiện khác loại người nhận đã đăng ký.",
        ));
    }
    Ok(env)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::MemoryQueue;
    use serde_json::json;
    use std::time::Duration;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct SilverCompleted {
        run_id: String,
        rows: u64,
    }

    impl Event for SilverCompleted {
        const KIND: &'static str = "pipeline.silver_completed.v1";
    }

    #[tokio::test]
    async fn one_event_becomes_one_job_per_subscriber_and_republishing_adds_nothing() {
        let subs = Subscriptions::new()
            .on::<SilverCompleted>("analysis.run_queued")
            .on::<SilverCompleted>("gold.aggregate")
            .on::<SilverCompleted>("gold.aggregate");
        assert_eq!(subs.subscribers(SilverCompleted::KIND).len(), 2);
        let q = MemoryQueue::new(3).with_backoff(Duration::ZERO);
        let ev = SilverCompleted {
            run_id: "r1".into(),
            rows: 10,
        };
        assert!(publish(&q, &subs, "ent-1", "silver:r1", &ev).await.is_ok());
        // Phát lại cùng mã sự kiện khi việc còn chờ: không thêm việc.
        let again = publish(&q, &subs, "ent-1", "silver:r1", &ev).await;
        assert!(again.is_ok());
        assert_eq!(q.stats().await.map(|s| s.ready).ok(), Some(2));

        let vis = Duration::from_secs(30);
        let mut kinds = vec![];
        while let Ok(Some(job)) = q.receive(vis).await {
            let env = decode::<SilverCompleted>(&job.payload).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(
                (env.event_id.as_str(), env.tenant_id.as_str(), &env.data),
                ("silver:r1", "ent-1", &ev)
            );
            kinds.push(job.kind.clone());
        }
        kinds.sort();
        assert_eq!(kinds, vec!["analysis.run_queued", "gold.aggregate"]);
    }

    #[tokio::test]
    async fn an_event_without_subscribers_queues_nothing_and_a_wrong_payload_is_rejected() {
        let q = MemoryQueue::new(3);
        let ev = SilverCompleted {
            run_id: "r2".into(),
            rows: 0,
        };
        assert!(publish(&q, &Subscriptions::new(), "ent-1", "silver:r2", &ev)
            .await
            .is_ok());
        let bad_id = publish(&q, &Subscriptions::new(), "ent-1", " ", &ev).await;
        assert!(bad_id.is_err_and(|p| p.code == "EVENT.INVALID_ID" && p.class == ErrorClass::Internal));
        assert_eq!(q.stats().await.map(|s| s.ready).ok(), Some(0));
        assert!(decode::<SilverCompleted>(&json!({ "event_id": "x" })).is_err());
        let other = json!({ "event_id": "x", "kind": "khac.v1", "tenant_id": "t", "occurred_at": "2026-11-23T00:00:00Z",
            "data": { "run_id": "r", "rows": 1 } });
        assert!(decode::<SilverCompleted>(&other).is_err_and(|p| p.code == "EVENT.KIND_MISMATCH"));
    }
}
