//! Vòng chạy của vai `worker`: không việc nào kẹt, có nhịp tim, log mang ngữ cảnh của việc.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kaori_core::Problem;
use kaori_infra::worker::{run, Handlers, WorkerConfig};
use kaori_infra::{JobQueue, MemoryQueue, NewJob};
use serde_json::Value;
use tokio::sync::watch;
use tracing::Instrument;

fn cfg() -> WorkerConfig {
    WorkerConfig {
        idle_wait: Duration::from_millis(5),
        job_timeout: Duration::from_millis(80),
        heartbeat_every: Duration::from_millis(20),
    }
}

fn job(kind: &str) -> NewJob {
    NewJob::new("t-a", kind, Value::Null)
}

/// Chạy worker `for_ms` mili giây rồi dừng êm; trả các dòng log.
async fn run_for(queue: Arc<MemoryQueue>, handlers: Handlers, for_ms: u64) -> Vec<Value> {
    let capture = kaori_core::telemetry::capture::start();
    let (stop_tx, stop_rx) = watch::channel(false);
    let q: Arc<dyn JobQueue> = queue;
    let worker = tokio::spawn(run(q, handlers, cfg(), stop_rx).in_current_span());
    tokio::time::sleep(Duration::from_millis(for_ms)).await;
    let _ = stop_tx.send(true);
    let _ = worker.await;
    capture.lines()
}

fn events(lines: &[Value], name: &str) -> Vec<Value> {
    lines.iter().filter(|l| l["event"] == name).cloned().collect()
}

#[tokio::test]
async fn a_successful_job_is_acked_and_logged_with_its_context() {
    let queue = Arc::new(MemoryQueue::new(3).with_backoff(Duration::ZERO));
    let Ok(id) = queue.enqueue(job("pipeline.clean")).await else {
        panic!("không xếp được việc")
    };
    let ran = Arc::new(AtomicU32::new(0));
    let seen = ran.clone();
    let handlers = Handlers::new().on("pipeline.clean", move |_job| {
        let seen = seen.clone();
        async move {
            seen.fetch_add(1, Ordering::SeqCst);
            tracing::info!(rows = 10, "pipeline.clean.done");
            Ok(())
        }
    });

    let lines = run_for(queue.clone(), handlers, 60).await;

    assert_eq!(ran.load(Ordering::SeqCst), 1, "việc thành công chỉ chạy một lần");
    assert!(queue.dead_letters(100).await.unwrap_or_default().is_empty());
    let done = events(&lines, "job.done");
    assert_eq!(done.len(), 1);
    assert_eq!(done[0]["job_id"], id.as_str());
    assert_eq!(done[0]["tenant_id"], "t-a");
    assert_eq!(done[0]["job_kind"], "pipeline.clean");
    // Dòng log do người xử lý ghi cũng tự mang ngữ cảnh của việc.
    let inner = events(&lines, "pipeline.clean.done");
    assert_eq!(inner.len(), 1);
    assert_eq!(inner[0]["job_id"], id.as_str());
    assert_eq!(inner[0]["tenant_id"], "t-a");
}

#[tokio::test]
async fn a_failing_job_is_retried_then_parked_in_the_dead_letter_queue() {
    let queue = Arc::new(MemoryQueue::new(3).with_backoff(Duration::ZERO));
    let Ok(_) = queue.enqueue(job("llm.summarize")).await else {
        panic!("không xếp được việc")
    };
    let tries = Arc::new(AtomicU32::new(0));
    let seen = tries.clone();
    let handlers = Handlers::new().on("llm.summarize", move |_job| {
        let seen = seen.clone();
        async move {
            seen.fetch_add(1, Ordering::SeqCst);
            Err(Problem::unavailable("LLM.UNAVAILABLE", "Dịch vụ AI đang bận."))
        }
    });

    let lines = run_for(queue.clone(), handlers, 80).await;

    assert_eq!(tries.load(Ordering::SeqCst), 3, "thử đúng số lần tối đa rồi thôi");
    let dead = queue.dead_letters(100).await.unwrap_or_default();
    assert_eq!(dead.len(), 1);
    assert!(dead[0].reason.contains("LLM.UNAVAILABLE"));
    assert_eq!(events(&lines, "job.failed").len(), 2, "hai lần còn lượt: cảnh báo");
    let dead_log = events(&lines, "job.dead");
    assert_eq!(dead_log.len(), 1, "lần cuối: lỗi hẳn ghi mức error");
    assert_eq!(dead_log[0]["level"], "error");
    assert!(
        dead[0]
            .reason
            .ends_with(dead_log[0]["error_id"].as_str().unwrap_or("?")),
        "lý do nối được với log bằng error_id"
    );
}

async fn boom(_job: kaori_infra::Job) -> Result<(), Problem> {
    let empty: Vec<u32> = Vec::new();
    // Lỗi lập trình điển hình: truy cập ngoài phạm vi làm tác vụ panic.
    let _ = empty[std::hint::black_box(3)];
    Ok(())
}

#[tokio::test]
async fn a_panicking_handler_does_not_kill_the_worker() {
    let queue = Arc::new(MemoryQueue::new(1).with_backoff(Duration::ZERO));
    let Ok(_) = queue.enqueue(job("bad.job")).await else {
        panic!("không xếp được việc")
    };
    let Ok(_) = queue.enqueue(job("good.job")).await else {
        panic!("không xếp được việc")
    };
    let good = Arc::new(AtomicU32::new(0));
    let seen = good.clone();
    let handlers = Handlers::new().on("bad.job", boom).on("good.job", move |_job| {
        let seen = seen.clone();
        async move {
            seen.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    });

    run_for(queue.clone(), handlers, 60).await;

    assert_eq!(good.load(Ordering::SeqCst), 1, "việc sau vẫn phải chạy");
    assert_eq!(queue.dead_letters(100).await.unwrap_or_default().len(), 1);
}

#[tokio::test]
async fn a_job_that_overruns_its_time_limit_fails_instead_of_hanging() {
    let queue = Arc::new(MemoryQueue::new(1).with_backoff(Duration::ZERO));
    let Ok(_) = queue.enqueue(job("slow.job")).await else {
        panic!("không xếp được việc")
    };
    let handlers = Handlers::new().on("slow.job", |_job| async move {
        tokio::time::sleep(Duration::from_secs(30)).await;
        Ok(())
    });

    run_for(queue.clone(), handlers, 200).await;

    let dead = queue.dead_letters(100).await.unwrap_or_default();
    assert_eq!(dead.len(), 1);
    assert!(dead[0].reason.contains("JOB.TIMEOUT"));
}

#[tokio::test]
async fn a_worker_leaves_a_job_it_cannot_handle_for_a_worker_that_can() {
    // Triển khai cuốn chiếu: worker bản cũ không có người xử lý cho loại việc mới,
    // nên không được lấy việc đó và đốt hết lượt thử.
    let queue = Arc::new(MemoryQueue::new(1).with_backoff(Duration::ZERO));
    let Ok(_) = queue.enqueue(job("chi.ban.moi")).await else {
        panic!("không xếp được việc")
    };
    let old = Handlers::new().on("loai.cu", |_job| async { Ok(()) });
    run_for(queue.clone(), old, 40).await;
    let stats = queue.stats().await.unwrap_or_default();
    assert_eq!((stats.ready, stats.dead), (1, 0), "việc còn nguyên cho bản mới");

    let new = Handlers::new().on("chi.ban.moi", |_job| async { Ok(()) });
    run_for(queue.clone(), new, 40).await;
    assert_eq!(queue.stats().await.ok(), Some(kaori_infra::QueueStats::default()));
}

#[tokio::test]
async fn an_idle_worker_still_emits_heartbeats_and_stops_cleanly() {
    let lines = run_for(
        Arc::new(MemoryQueue::new(1).with_backoff(Duration::ZERO)),
        Handlers::new(),
        90,
    )
    .await;
    assert!(
        events(&lines, "worker.heartbeat").len() >= 3,
        "worker rỗi vẫn phải có nhịp tim: {lines:?}"
    );
    assert_eq!(events(&lines, "worker.start").len(), 1);
    assert_eq!(events(&lines, "worker.stop").len(), 1);
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct SilverCompleted {
    run_id: String,
}

impl kaori_infra::Event for SilverCompleted {
    const KIND: &'static str = "pipeline.silver_completed.v1";
}

#[tokio::test]
async fn an_event_reaches_every_subscriber_typed_and_a_malformed_one_ends_in_the_dead_letters() {
    use kaori_infra::Subscriptions;
    let queue = Arc::new(MemoryQueue::new(1).with_backoff(Duration::ZERO));
    let subs = Subscriptions::new()
        .on::<SilverCompleted>("analysis.run_queued")
        .on::<SilverCompleted>("gold.aggregate");
    let ev = SilverCompleted { run_id: "r1".into() };
    let published = kaori_infra::events::publish(queue.as_ref(), &subs, "ent-1", "silver:r1", &ev).await;
    assert!(published.is_ok());
    // Một việc "nhận sự kiện" mang nội dung sai hình dạng, có dữ liệu cá nhân ở chỗ sai kiểu:
    // lỗi giải mã chép nguyên giá trị, nên lý do trong hàng đợi lỗi không được mang nó.
    let pii = "Nguyen Van A, 0912345678, so nha 12 Le Loi";
    let bad = serde_json::json!({ "event_id": "x", "kind": "pipeline.silver_completed.v1",
        "tenant_id": "ent-1", "occurred_at": "2026-11-24T00:00:00Z", "data": pii });
    assert!(queue.enqueue(NewJob::new("ent-1", "gold.aggregate", bad)).await.is_ok());

    let got = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let (a, b) = (got.clone(), got.clone());
    let handlers = Handlers::new()
        .on_event::<SilverCompleted, _, _>("analysis.run_queued", move |env, _job| {
            let a = a.clone();
            async move {
                a.lock()
                    .map(|mut v| v.push(format!("analysis:{}", env.data.run_id)))
                    .ok();
                Ok(())
            }
        })
        .on_event::<SilverCompleted, _, _>("gold.aggregate", move |env, _job| {
            let b = b.clone();
            async move {
                b.lock().map(|mut v| v.push(format!("gold:{}", env.data.run_id))).ok();
                Ok(())
            }
        });
    run_for(queue.clone(), handlers, 120).await;
    let mut seen = got.lock().map(|v| v.clone()).unwrap_or_default();
    seen.sort();
    assert_eq!(seen, vec!["analysis:r1", "gold:r1"]);
    let dead = queue.dead_letters(10).await.unwrap_or_default();
    assert_eq!(dead.len(), 1, "nội dung sai hình dạng vào hàng đợi lỗi");
    assert!(
        dead[0].reason.starts_with("EVENT.INVALID_PAYLOAD: "),
        "{}",
        dead[0].reason
    );
    assert!(
        !dead[0].reason.contains("0912345678"),
        "lý do không mang dữ liệu khách: {}",
        dead[0].reason
    );
    // Nguyên nhân gốc chỉ có trong log, tra bằng error_id.
    let error_id = dead[0].reason.trim_start_matches("EVENT.INVALID_PAYLOAD: ").to_string();
    assert!(!error_id.is_empty());
}
