//! Ghép migration nền + module, và gỡ một module (BASE mục 10).

use sqlx::{Connection, PgConnection};
use uuid::Uuid;

static MOD_A: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/mod_a");
const MOD_A_VERSION: i64 = 20_990_101_000_000;

fn owner_url() -> String {
    std::env::var("KAORI_TEST_DATABASE_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| panic!("thiếu biến môi trường KAORI_TEST_DATABASE_URL"))
}

fn with_path(url: &str, schema: &str) -> String {
    let sep = if url.contains('?') { '&' } else { '?' };
    format!("{url}{sep}options=-c%20search_path%3D{schema}")
}

async fn migrate(url: &str, modules: &[&'static sqlx::migrate::Migrator], retired: &[i64]) -> Result<(), String> {
    let m = kaori_db::migrator(modules)
        .await
        .map_err(|p| p.source_chain().unwrap_or_default())?;
    kaori_db::migrate(url, m, retired)
        .await
        .map_err(|p| p.source_chain().unwrap_or_default())
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn removing_a_module_needs_its_migrations_declared_retired() {
    let owner = owner_url();
    let schema = format!("kaori_mig_test_{}", Uuid::now_v7().simple());
    let mut c = PgConnection::connect(&owner).await.unwrap_or_else(|e| panic!("{e}"));
    sqlx::raw_sql(&format!("CREATE SCHEMA {schema}"))
        .execute(&mut c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let url = with_path(&owner, &schema);

    let first = migrate(&url, &[&MOD_A], &[]).await;
    let removed = migrate(&url, &[], &[]).await;
    let retired = migrate(&url, &[], &[MOD_A_VERSION]).await;
    let contradictory = migrate(&url, &[&MOD_A], &[MOD_A_VERSION]).await;
    let again = migrate(&url, &[&MOD_A], &[]).await;

    sqlx::raw_sql(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&mut c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(first, Ok(()));
    let err = removed.err().unwrap_or_default();
    assert!(
        err.contains(&MOD_A_VERSION.to_string()) && err.contains("RETIRED_MODULE_MIGRATIONS"),
        "gỡ module mà không khai: phải dừng và chỉ cách khai, có: {err}"
    );
    assert_eq!(retired, Ok(()), "khai đã gỡ thì triển khai tiếp được");
    assert!(contradictory.is_err(), "vừa khai đã gỡ vừa còn đăng ký là mâu thuẫn");
    assert_eq!(again, Ok(()), "chạy lại không sao");
}

#[tokio::test]
#[ignore = "cần Postgres"]
async fn text_postgres_cannot_store_is_the_callers_error_not_a_500() {
    let mut c = PgConnection::connect(&owner_url())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let r: Result<String, sqlx::Error> = sqlx::query_scalar("SELECT $1::text")
        .bind("a\u{0}b")
        .fetch_one(&mut c)
        .await;
    let p = kaori_db::map_error(r.err().unwrap_or_else(|| panic!("Postgres phải từ chối byte NUL")));
    assert_eq!(
        (p.class, p.code.as_str()),
        (kaori_core::ErrorClass::Validation, "DB.INVALID_TEXT")
    );
}
