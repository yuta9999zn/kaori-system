//! `/health` và `/ready`: bộ điều phối dựa vào hai địa chỉ này để khởi động
//! lại tiến trình và để quyết định gửi request cho bản nào.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use kaori_db::{Db, DbConfig};
use kaori_server::http::{HttpConfig, PROBLEM_CONTENT_TYPE};
use kaori_server::AppState;
use serde_json::Value;
use tower::ServiceExt;

fn cfg() -> HttpConfig {
    HttpConfig {
        request_timeout: Duration::from_secs(5),
        cors_origins: Vec::new(),
    }
}

async fn get(state: AppState, path: &str) -> (StatusCode, String, Value) {
    let app = kaori_server::app(cfg(), state);
    let res = app
        .oneshot(Request::get(path).body(Body::empty()).unwrap_or_default())
        .await
        .unwrap_or_else(|e| match e {});
    let status = res.status();
    let ctype = res
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let body = res
        .into_body()
        .collect()
        .await
        .map(|b| b.to_bytes())
        .unwrap_or_default();
    (status, ctype, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[tokio::test]
async fn without_a_database_both_endpoints_answer_ok() {
    for path in ["/health", "/ready"] {
        let (status, _, body) = get(AppState::default(), path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(body["status"], "ok", "{path}");
    }
}

#[tokio::test]
#[ignore = "cần Postgres: KAORI_TEST_APP_DATABASE_URL và --include-ignored"]
async fn ready_follows_the_database_but_health_does_not() {
    let url = std::env::var("KAORI_TEST_APP_DATABASE_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| panic!("thiếu KAORI_TEST_APP_DATABASE_URL"));
    let (db, _grant) = Db::connect(&DbConfig::new(url, 1))
        .await
        .unwrap_or_else(|e| panic!("{e:?}"));
    let state = AppState {
        db: Some(db.clone()),
        auth: None,
        admin: None,
        module_services: Default::default(),
    };

    let (status, _, _) = get(state.clone(), "/ready").await;
    assert_eq!(status, StatusCode::OK, "cơ sở dữ liệu trả lời thì phải sẵn sàng");

    // Mất cơ sở dữ liệu: không sẵn sàng (503, problem+json), nhưng vẫn còn sống,
    // để bộ điều phối ngừng gửi request mà không khởi động lại tiến trình.
    db.close().await;
    let (status, ctype, body) = get(state.clone(), "/ready").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(ctype.starts_with(PROBLEM_CONTENT_TYPE), "{ctype}");
    assert_eq!(body["code"], "DB.UNAVAILABLE", "{body}");
    let (status, _, _) = get(state, "/health").await;
    assert_eq!(status, StatusCode::OK);
}
