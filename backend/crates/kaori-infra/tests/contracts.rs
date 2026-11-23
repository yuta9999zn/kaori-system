//! Mọi bộ nối qua cùng một bộ kiểm thử hợp đồng của cổng.

use std::time::Duration;

use kaori_core::ids::new_id;
use kaori_infra::contract::{
    job_queue_contract, job_queue_lease_contract, object_store_contract, secret_store_contract,
};
use kaori_infra::{EnvSecrets, FsStore, JobQueue, MemoryQueue, MemorySecrets, MemoryStore, NewJob, SecretStore};

#[tokio::test]
async fn memory_queue_meets_the_job_queue_contract() {
    job_queue_contract(&MemoryQueue::new(2).with_backoff(Duration::ZERO)).await;
}

#[tokio::test]
async fn memory_queue_meets_the_lease_contract() {
    job_queue_lease_contract(&MemoryQueue::new(2), Duration::from_millis(200)).await;
}

#[tokio::test]
async fn memory_queue_caps_attempts() {
    let q = MemoryQueue::new(1000);
    let Ok(_) = q.enqueue(NewJob::new("t-a", "x.y", serde_json::Value::Null)).await else {
        panic!("không xếp được việc")
    };
    let Ok(Some(j)) = q.receive(Duration::from_secs(30)).await else {
        panic!("phải nhận được việc")
    };
    assert_eq!(j.max_attempts, kaori_infra::MAX_ATTEMPTS_CAP);
}

#[tokio::test(start_paused = true)]
async fn a_job_whose_worker_died_is_redelivered_after_the_visibility_timeout() {
    let q = MemoryQueue::new(3).with_backoff(Duration::ZERO);
    let job = NewJob::new("t-a", "pipeline.clean", serde_json::Value::Null);
    let Ok(id) = q.enqueue(job).await else {
        panic!("không xếp được việc")
    };

    let Ok(Some(first)) = q.receive(Duration::from_secs(60)).await else {
        panic!("phải nhận được việc")
    };
    assert_eq!(first.attempt, 1);
    // Worker chết: không báo xong, không báo thất bại.
    tokio::time::advance(Duration::from_secs(59)).await;
    assert!(
        matches!(q.receive(Duration::from_secs(60)).await, Ok(None)),
        "chưa hết thời gian ẩn thì chưa giao lại"
    );
    tokio::time::advance(Duration::from_secs(2)).await;
    let Ok(Some(again)) = q.receive(Duration::from_secs(60)).await else {
        panic!("hết thời gian ẩn phải giao lại")
    };
    assert_eq!((again.id, again.attempt), (id, 2));
}

#[tokio::test]
async fn memory_store_meets_the_object_store_contract() {
    object_store_contract(&MemoryStore::new()).await;
}

#[tokio::test]
async fn fs_store_meets_the_object_store_contract() {
    let root = std::env::temp_dir().join(format!("kaori-store-{}", new_id()));
    object_store_contract(&FsStore::new(&root)).await;
    let _ = tokio::fs::remove_dir_all(&root).await;
}

#[tokio::test]
async fn memory_secrets_meet_the_secret_store_contract() {
    let s = MemorySecrets::new(&[("auth/jwt_private_key", "s3cr3t-value")]);
    secret_store_contract(&s, "auth/jwt_private_key", "s3cr3t-value", "llm/vendor_key").await;
}

#[tokio::test]
async fn env_secrets_map_names_to_variables_and_report_a_missing_secret_without_naming_it_to_the_caller() {
    assert_eq!(
        EnvSecrets::var_name("auth/jwt-private.key"),
        "KAORI_SECRET_AUTH_JWT_PRIVATE_KEY"
    );
    let name = format!("test/{}", new_id());
    let Err(p) = EnvSecrets.get(&name).await else {
        panic!("bí mật ngẫu nhiên không được tồn tại")
    };
    assert_eq!(p.class, kaori_core::ErrorClass::Internal);
    assert!(!p.detail.contains(&name));
    assert!(p.source_chain().unwrap_or_default().contains(&name));
}
