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

// ---------------------------------------------------------------- Nguồn thời tiết

mod weather_source {
    use std::sync::{Arc, Mutex};

    use chrono::NaiveDate;
    use kaori_core::ErrorClass;
    use kaori_infra::contract::{weather_source_contract, weather_source_failure_contract};
    use kaori_infra::weather::{DailyWeather, Fixed, OpenMeteo, OpenMeteoConfig, Place, PlaceHit, WeatherSource};
    use kaori_infra::Secret;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_default()
    }

    fn place() -> Place {
        Place {
            latitude: 35.68,
            longitude: 139.76,
            timezone: "Asia/Tokyo".into(),
        }
    }

    fn hit(i: usize) -> PlaceHit {
        PlaceHit {
            name: format!("Ha {i}"),
            admin: None,
            country: Some("Nhật Bản".into()),
            latitude: 35.0,
            longitude: 139.0,
            timezone: "Asia/Tokyo".into(),
        }
    }

    /// Một ngày có số liệu cho mỗi ngày từ 2026-05-01 tới 2026-06-30.
    fn days() -> Vec<NaiveDate> {
        day("2026-05-01")
            .iter_days()
            .take_while(|d| *d <= day("2026-06-30"))
            .collect()
    }

    const FROM: &str = "2026-06-01";
    const TO: &str = "2026-06-15";
    const TODAY: &str = "2026-06-20";

    /// Máy chủ HTTP giả: trả `respond(đường dẫn)` = (mã, thân); ghi lại dòng request.
    async fn fake(respond: fn(&str) -> (u16, String)) -> (String, Arc<Mutex<Vec<String>>>) {
        let Ok(listener) = TcpListener::bind("127.0.0.1:0").await else {
            panic!("không mở được cổng")
        };
        let base = format!(
            "http://{}",
            listener.local_addr().map(|a| a.to_string()).unwrap_or_default()
        );
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let log = log.clone();
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 4096];
                    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        match sock.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buf.extend_from_slice(&chunk[..n]),
                        }
                    }
                    let head = String::from_utf8_lossy(&buf).to_string();
                    let target = head.split_whitespace().nth(1).unwrap_or_default().to_string();
                    if let Ok(mut l) = log.lock() {
                        l.push(target.clone());
                    }
                    let (status, body) = respond(&target);
                    let resp = format!(
                        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });
        (base, seen)
    }

    fn open_meteo(base: &str, key: Option<&str>) -> OpenMeteo {
        let cfg = OpenMeteoConfig {
            forecast_url: format!("{base}/forecast"),
            archive_url: format!("{base}/archive"),
            geocoding_url: format!("{base}/search"),
            api_key: key.map(Secret::new),
        };
        match OpenMeteo::new(cfg) {
            Ok(o) => o,
            Err(p) => panic!("{p:?}"),
        }
    }

    fn healthy(target: &str) -> (u16, String) {
        if target.starts_with("/search") {
            let hits: Vec<String> = (0..12)
                .map(|i| {
                    format!(
                        r#"{{"name":"Ha {i}","latitude":35.0,"longitude":139.0,"country":"Nhật Bản","timezone":"Asia/Tokyo"}}"#
                    )
                })
                .collect();
            return (200, format!(r#"{{"results":[{}]}}"#, hits.join(",")));
        }
        let d = days();
        let time: Vec<String> = d.iter().map(|x| format!("\"{x}\"")).collect();
        let t: Vec<String> = d.iter().map(|_| "20.5".to_string()).collect();
        (
            200,
            format!(
                r#"{{"daily":{{"time":[{}],"temperature_2m_max":[{}],"precipitation_sum":[{}]}}}}"#,
                time.join(","),
                t.join(","),
                t.join(",")
            ),
        )
    }

    #[tokio::test]
    async fn the_in_memory_source_meets_the_weather_contract() {
        let fixed = Fixed {
            days: days()
                .into_iter()
                .map(|d| DailyWeather {
                    day: d,
                    temp_max: Some(20.5),
                    temp_min: None,
                    precip_mm: Some(0.0),
                    weather_code: None,
                    provisional: false,
                })
                .collect(),
            places: (0..12).map(hit).collect(),
            ..Fixed::default()
        };
        weather_source_contract(&fixed, &place(), day(FROM), day(TO), day(TODAY)).await;
        let failing = Fixed {
            fail: true,
            ..Fixed::default()
        };
        weather_source_failure_contract(&failing, &place(), day(FROM), day(TO), day(TODAY)).await;
    }

    #[tokio::test]
    async fn open_meteo_meets_the_weather_contract_against_a_local_server() {
        let (base, seen) = fake(healthy).await;
        let om = open_meteo(&base, Some("khoa-tra-phi"));
        weather_source_contract(&om, &place(), day(FROM), day(TO), day(TODAY)).await;
        let seen = seen.lock().map(|v| v.clone()).unwrap_or_default();
        // Ngày cũ hơn 7 ngày lấy từ API lưu trữ, gần hơn từ API dự báo; khoá đi theo mọi lần gọi.
        assert!(seen
            .iter()
            .any(|t| t.starts_with("/archive?") && t.contains("end_date=2026-06-13")));
        assert!(seen
            .iter()
            .any(|t| t.starts_with("/forecast?") && t.contains("start_date=2026-06-14")));
        assert!(seen.iter().all(|t| t.contains("apikey=khoa-tra-phi")), "{seen:?}");
        assert!(seen
            .iter()
            .all(|t| !t.contains("end_date=2026-06-2") || t.contains("end_date=2026-06-20")));

        // Lỗi của nguồn có khoá: nguyên nhân không mang khoá hay địa chỉ (K-18).
        let (base, _) = fake(|_| (500, "{}".into())).await;
        let om = open_meteo(&base, Some("khoa-tra-phi"));
        weather_source_failure_contract(&om, &place(), day(FROM), day(TO), day(TODAY)).await;
        // Không kết nối được: cổng vừa đóng.
        let closed = {
            let Ok(l) = TcpListener::bind("127.0.0.1:0").await else {
                panic!("không mở được cổng thử")
            };
            let Ok(a) = l.local_addr() else {
                panic!("không có địa chỉ")
            };
            format!("http://{a}")
        };
        let om = open_meteo(&closed, Some("khoa-tra-phi"));
        weather_source_failure_contract(&om, &place(), day(FROM), day(TO), day(TODAY)).await;
    }

    #[tokio::test]
    async fn a_rate_limit_is_temporary_and_a_rejected_request_is_a_system_error() {
        let (base, seen) = fake(|_| (429, "{}".into())).await;
        let p = open_meteo(&base, None).places("Ha").await.err();
        assert_eq!(p.map(|p| p.code.clone()), Some("WEATHER.UNAVAILABLE".to_string()));
        assert_eq!(
            seen.lock().map(|v| v.len()).unwrap_or_default(),
            1,
            "429 không thử lại ngay"
        );

        let (base, seen) = fake(|_| (400, r#"{"error":true}"#.into())).await;
        let p = open_meteo(&base, None).places("Ha").await.err();
        assert_eq!(
            p.map(|p| p.class),
            Some(ErrorClass::Internal),
            "tham số mình gửi sai: lỗi hệ thống"
        );
        assert_eq!(seen.lock().map(|v| v.len()).unwrap_or_default(), 1);

        let (base, seen) = fake(|_| (503, "{}".into())).await;
        let p = open_meteo(&base, None).places("Ha").await.err();
        assert_eq!(p.map(|p| p.code.clone()), Some("WEATHER.UNAVAILABLE".to_string()));
        assert_eq!(
            seen.lock().map(|v| v.len()).unwrap_or_default(),
            2,
            "5xx thử lại một lần"
        );

        let (base, seen) = fake(|_| (408, "{}".into())).await;
        let p = open_meteo(&base, None).places("Ha").await.err();
        assert_eq!(p.map(|p| p.code.clone()), Some("WEATHER.UNAVAILABLE".to_string()));
        assert_eq!(
            seen.lock().map(|v| v.len()).unwrap_or_default(),
            1,
            "408 không thử lại ngay"
        );

        let (base, seen) = fake(|_| (200, format!("{{\"results\":[],\"pad\":\"{}\"}}", "x".repeat(3 << 20)))).await;
        let p = open_meteo(&base, None).places("Ha").await.err();
        assert_eq!(
            p.as_ref().map(|p| p.code.as_str()),
            Some("WEATHER.UNAVAILABLE"),
            "thân quá 2 MiB bị bỏ"
        );
        assert!(
            p.and_then(|p| p.source_chain()).is_some_and(|c| c.contains("2 MiB")),
            "nguyên nhân ghi lý do"
        );
        assert_eq!(seen.lock().map(|v| v.len()).unwrap_or_default(), 1);
    }
}
