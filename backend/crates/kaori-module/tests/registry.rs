//! Sổ đăng ký từ chối module sai quy ước; testkit bắt bảng module không cách ly.

use axum::Json;
use kaori_auth::{Auth, Permission, PermissionDoc, Role};
use kaori_module::{Module, ModuleState, Registry};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

static EMPTY: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/empty");
static CORE_NUMBERED: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/core_numbered");

const READ: Permission = Permission::new("demo.read", &[Role::Manager]);
static GOOD_PERMS: [PermissionDoc; 1] = [PermissionDoc::new(READ, "Xem")];
static FOREIGN_PERM: [PermissionDoc; 1] = [PermissionDoc::new(Permission::new("org.read", &[Role::Manager]), "Xem")];
static NO_ROLES: [PermissionDoc; 1] = [PermissionDoc::new(Permission::new("demo.read", &[]), "Xem")];

#[utoipa::path(get, path = "/demo/x", operation_id = "demo_get_x", tag = "demo", security(("bearer" = [])),
    responses((status = 200, description = "ok")))]
async fn good(_a: Auth) -> Json<u8> {
    Json(1)
}

#[utoipa::path(get, path = "/other/x", operation_id = "demo_other", tag = "demo", security(("bearer" = [])),
    responses((status = 200, description = "ok")))]
async fn wrong_path(_a: Auth) -> Json<u8> {
    Json(1)
}

#[utoipa::path(get, path = "/demo/open", operation_id = "demo_open", tag = "demo",
    responses((status = 200, description = "ok")))]
async fn no_security() -> Json<u8> {
    Json(1)
}

#[utoipa::path(get, path = "/demo/tag", operation_id = "demo_tag", tag = "org", security(("bearer" = [])),
    responses((status = 200, description = "ok")))]
async fn wrong_tag(_a: Auth) -> Json<u8> {
    Json(1)
}

#[utoipa::path(get, path = "/demo/op", operation_id = "get_op", tag = "demo", security(("bearer" = [])),
    responses((status = 200, description = "ok")))]
async fn bad_op(_a: Auth) -> Json<u8> {
    Json(1)
}

type ApiFn = fn() -> OpenApiRouter<ModuleState>;

struct Fake {
    name: &'static str,
    perms: &'static [PermissionDoc],
    migrations: &'static sqlx::migrate::Migrator,
    api: ApiFn,
}

impl Module for Fake {
    fn name(&self) -> &'static str {
        self.name
    }
    fn title(&self) -> &'static str {
        "Thử"
    }
    fn permissions(&self) -> &'static [PermissionDoc] {
        self.perms
    }
    fn migrations(&self) -> &'static sqlx::migrate::Migrator {
        self.migrations
    }
    fn api(&self) -> OpenApiRouter<ModuleState> {
        (self.api)()
    }
}

fn good_api() -> OpenApiRouter<ModuleState> {
    OpenApiRouter::new().routes(routes!(good))
}

fn fake(name: &'static str) -> Fake {
    Fake {
        name,
        perms: &GOOD_PERMS,
        migrations: &EMPTY,
        api: good_api,
    }
}

fn refused(modules: Vec<Box<dyn Module>>, why: &str) {
    match Registry::new(modules) {
        Ok(_) => panic!("sổ phải từ chối: {why}"),
        Err(p) => {
            let cause = p.source_chain().unwrap_or_default();
            assert!(cause.contains(why), "lý do phải nêu `{why}`: {cause}");
        }
    }
}

#[test]
fn a_module_that_follows_the_conventions_is_accepted() {
    let reg = Registry::new(vec![Box::new(fake("demo"))]).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(reg.permissions().len(), 1);
    assert_eq!(reg.tags(), vec![("demo", "Thử")]);
    assert!(reg.openapi().paths.paths.contains_key("/demo/x"));
}

#[test]
fn the_registry_refuses_modules_that_break_a_convention() {
    refused(vec![Box::new(fake("Demo"))], "tên phải dạng");
    refused(vec![Box::new(fake("org"))], "không trùng tên của nền");
    refused(vec![Box::new(fake("demo")), Box::new(fake("demo"))], "đăng ký hai lần");
    refused(
        vec![Box::new(Fake {
            perms: &FOREIGN_PERM,
            ..fake("demo")
        })],
        "phải bắt đầu bằng `demo.`",
    );
    refused(
        vec![Box::new(Fake {
            perms: &NO_ROLES,
            ..fake("demo")
        })],
        "phải có vai",
    );
    refused(
        vec![Box::new(Fake {
            migrations: &CORE_NUMBERED,
            ..fake("demo")
        })],
        "YYYYMMDDhhmmss",
    );
    let cases: [(ApiFn, &str); 4] = [
        (
            || OpenApiRouter::new().routes(routes!(wrong_path)),
            "phải bắt đầu bằng `/demo`",
        ),
        (
            || OpenApiRouter::new().routes(routes!(no_security)),
            "phải đòi đăng nhập",
        ),
        (
            || OpenApiRouter::new().routes(routes!(wrong_tag)),
            "đúng một thẻ `demo`",
        ),
        (|| OpenApiRouter::new().routes(routes!(bad_op)), "operationId"),
    ];
    for (api, why) in cases {
        refused(vec![Box::new(Fake { api, ..fake("demo") })], why);
    }
}

#[tokio::test]
async fn module_migrations_numbered_like_the_core_are_refused_when_merging() {
    let r = kaori_db::migrator(&[&CORE_NUMBERED]).await;
    assert!(r.is_err_and(|p| p.source_chain().unwrap_or_default().contains("YYYYMMDDhhmmss")));
    let ok = kaori_db::migrator(&[&EMPTY]).await;
    assert!(ok.is_ok_and(|m| m.iter().count() == kaori_db::MIGRATOR.iter().count()));
}

#[cfg(feature = "testkit")]
mod tables {
    use super::*;
    use kaori_module::testkit::TestEnv;

    static NO_RLS: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/no_rls");
    static LOOSE: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/loose");
    static STRAY: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/stray");

    /// Vi phạm của bảng module, sau khi đã dọn schema thử.
    async fn violations(migrations: &'static sqlx::migrate::Migrator) -> String {
        let reg = Registry::new(vec![Box::new(Fake {
            migrations,
            ..fake("demo")
        })])
        .unwrap_or_else(|e| panic!("{e:?}"));
        let env = TestEnv::start(&reg).await;
        let bad = env.table_violations(&reg).await.join("\n");
        env.drop().await;
        bad
    }

    #[tokio::test]
    #[ignore = "cần Postgres"]
    async fn tables_that_break_isolation_are_caught() {
        let cases: [(&'static sqlx::migrate::Migrator, &[&str]); 3] = [
            (&NO_RLS, &["demo_open: chưa bật RLS", "demo_open: thiếu chính sách"]),
            (
                &LOOSE,
                &["demo_loose: có chính sách cho phép không lọc theo phạm vi pháp nhân"],
            ),
            (
                &STRAY,
                &[
                    "stray_things: không mang tiền tố của module nào",
                    "stray_things: thiếu cột enterprise_id",
                ],
            ),
        ];
        for (m, expected) in cases {
            let bad = violations(m).await;
            for e in expected {
                assert!(bad.contains(e), "phải bắt `{e}`, có:\n{bad}");
            }
        }
        assert!(violations(&EMPTY).await.is_empty());
    }
}
