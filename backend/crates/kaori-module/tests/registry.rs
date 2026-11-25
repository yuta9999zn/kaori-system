//! Sổ đăng ký từ chối module sai quy ước; testkit bắt bảng module không cách ly.

use axum::Json;
use kaori_auth::{Auth, Permission, PermissionDoc, Role};
use kaori_module::{Module, ModuleRoutes, Registry};
use utoipa_axum::routes;

static EMPTY: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/empty");
static CORE_NUMBERED: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/core_numbered");
static UP_DOWN: sqlx::migrate::Migrator = sqlx::migrate!("tests/fixtures/updown");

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

#[utoipa::path(get, path = "/demo/anon", operation_id = "demo_anon", tag = "demo", security(()),
    responses((status = 200, description = "ok")))]
async fn anonymous() -> Json<u8> {
    Json(1)
}

#[utoipa::path(get, path = "/demox/x", operation_id = "demo_lookalike", tag = "demo", security(("bearer" = [])),
    responses((status = 200, description = "ok")))]
async fn lookalike(_a: Auth) -> Json<u8> {
    Json(1)
}

#[utoipa::path(get, path = "/demo", operation_id = "demo_root", tag = "demo", security(("bearer" = [])),
    responses((status = 200, description = "ok")))]
async fn root(_a: Auth) -> Json<u8> {
    Json(1)
}

/// Lược đồ không mang tiền tố của module.
#[derive(serde::Serialize, utoipa::ToSchema)]
struct Status {
    open: bool,
}

#[utoipa::path(get, path = "/demo/status", operation_id = "demo_status", tag = "demo", security(("bearer" = [])),
    responses((status = 200, description = "ok", body = Status)))]
async fn unprefixed_schema(_a: Auth) -> Json<Status> {
    Json(Status { open: true })
}

type ApiFn = fn() -> ModuleRoutes;

struct Fake {
    name: &'static str,
    perms: &'static [PermissionDoc],
    migrations: &'static sqlx::migrate::Migrator,
    api: ApiFn,
    keys: &'static [&'static str],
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
    fn api(&self) -> ModuleRoutes {
        (self.api)()
    }
    fn audit_detail_keys(&self) -> &'static [&'static str] {
        self.keys
    }
}

fn good_api() -> ModuleRoutes {
    ModuleRoutes::new().routes(routes!(good))
}

fn fake(name: &'static str) -> Fake {
    Fake {
        name,
        perms: &GOOD_PERMS,
        migrations: &EMPTY,
        api: good_api,
        keys: &[],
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
fn a_route_exactly_at_the_module_name_is_accepted() {
    let api: ApiFn = || ModuleRoutes::new().routes(routes!(root));
    assert!(Registry::new(vec![Box::new(Fake { api, ..fake("demo") })]).is_ok());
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
    refused(vec![Box::new(fake("user"))], "không trùng tên của nền");
    refused(
        vec![Box::new(Fake {
            migrations: &UP_DOWN,
            ..fake("demo")
        })],
        "up/down",
    );
    let cases: [(ApiFn, &str); 7] = [
        (|| ModuleRoutes::new().routes(routes!(anonymous)), "phải đòi đăng nhập"),
        (
            || ModuleRoutes::new().routes(routes!(lookalike)),
            "phải bắt đầu bằng `/demo`",
        ),
        (
            || ModuleRoutes::new().routes(routes!(unprefixed_schema)),
            "lược đồ `Status` phải bắt đầu bằng `Demo`",
        ),
        (
            || ModuleRoutes::new().routes(routes!(wrong_path)),
            "phải bắt đầu bằng `/demo`",
        ),
        (
            || ModuleRoutes::new().routes(routes!(no_security)),
            "phải đòi đăng nhập",
        ),
        (|| ModuleRoutes::new().routes(routes!(wrong_tag)), "đúng một thẻ `demo`"),
        (|| ModuleRoutes::new().routes(routes!(bad_op)), "operationId"),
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

    macro_rules! fixture {
        ($dir:literal) => {{
            static M: sqlx::migrate::Migrator = sqlx::migrate!($dir);
            &M
        }};
    }

    /// Vi phạm của migration module, sau khi đã dọn schema thử.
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
    async fn migrations_that_break_isolation_are_caught() {
        let cases: [(&'static sqlx::migrate::Migrator, &[&str]); 11] = [
            (
                fixture!("tests/fixtures/no_rls"),
                &["demo_open: chưa bật RLS", "demo_open: thiếu chính sách"],
            ),
            (
                fixture!("tests/fixtures/loose"),
                &["demo_loose: chính sách cho phép `demo_loose_all`"],
            ),
            (
                fixture!("tests/fixtures/stray"),
                &[
                    "stray_things: không mang tiền tố của module nào",
                    "stray_things: thiếu cột enterprise_id",
                ],
            ),
            (
                fixture!("tests/fixtures/or_true"),
                &["demo_t: chính sách cho phép `demo_t_scope`"],
            ),
            (
                fixture!("tests/fixtures/other_column"),
                &["demo_t: chính sách cho phép `demo_t_scope`"],
            ),
            (
                fixture!("tests/fixtures/select_always"),
                &["demo_t: chính sách cho phép `demo_t_read`"],
            ),
            (
                fixture!("tests/fixtures/check_true"),
                &["demo_t: chính sách cho phép `demo_t_move`"],
            ),
            (
                fixture!("tests/fixtures/view"),
                &["demo_all: view chạy bằng quyền chủ bảng"],
            ),
            (
                fixture!("tests/fixtures/matview"),
                &["demo_snapshot: không dùng materialized view"],
            ),
            (fixture!("tests/fixtures/secdef"), &["hàm demo_peek: SECURITY DEFINER"]),
            (
                fixture!("tests/fixtures/core_policy"),
                &["bảng nền audit_log: chính sách `audit_log_scope`"],
            ),
        ];
        let mut missed = Vec::new();
        for (m, expected) in cases {
            let bad = violations(m).await;
            for e in expected {
                if !bad.contains(e) {
                    missed.push(format!("không bắt `{e}`; có:\n{bad}"));
                }
            }
        }
        assert!(missed.is_empty(), "{}", missed.join("\n---\n"));
        assert_eq!(violations(&EMPTY).await, "");
        assert_eq!(
            violations(fixture!("tests/fixtures/good")).await,
            "",
            "mẫu đúng không bị báo"
        );
    }

    #[test]
    fn the_source_scan_flags_session_tampering_and_rls_escapes() {
        let dir = std::env::temp_dir().join(format!("kaori-scan-{}", uuid::Uuid::now_v7().simple()));
        let write = |rel: &str, text: &str| {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap_or(&dir)).unwrap_or_else(|e| panic!("{e}"));
            std::fs::write(p, text).unwrap_or_else(|e| panic!("{e}"));
        };
        write("src/lib.rs", "// AdminGrant chỉ nhắc trong chú thích thì không sao\nfn f() { let q = \"SELECT set_config('app.enterprise_scope', $1, true)\"; }\n");
        write("migrations/20990101000000_x.sql", "-- security definer trong chú thích thì không sao\nCREATE FUNCTION x() RETURNS int LANGUAGE sql SECURITY DEFINER AS 'select 1';\nCREATE TABLE public.leak (id int);\n");
        let bad = kaori_module::testkit::check_source(&dir.to_string_lossy()).join("\n");
        let _ = std::fs::remove_dir_all(&dir);
        for e in [
            "`set_config`",
            "`app.enterprise_scope`",
            "`security definer`",
            "schema đứng trước",
        ] {
            assert!(bad.contains(e), "phải bắt {e}; có:\n{bad}");
        }
        assert!(!bad.contains("AdminGrant"), "chú thích không bị tính: {bad}");
        assert!(!bad.contains(":1:"), "dòng chú thích SQL không bị tính: {bad}");
    }

    #[tokio::test]
    #[ignore = "cần Postgres"]
    async fn module_state_has_no_cross_tenant_path_and_a_forged_identity_cannot_switch() {
        use axum::http::{header, HeaderMap};
        use kaori_auth::{ClientInfo, Identity, SubjectKind};
        use kaori_module::ModuleState;

        let reg = Registry::new(vec![Box::new(fake("demo"))]).unwrap_or_else(|e| panic!("{e:?}"));
        let env = TestEnv::start(&reg).await;

        // Db của module không có kho quản trị: hàng đợi xuyên tenant không chạy được dù có grant.
        let state = ModuleState::new(&env.db, env.auth.verifier());
        let q = kaori_db::PgQueue::new(state.db().clone(), &env.grant, 1);
        assert!(
            kaori_infra_stats(&q).await.is_err(),
            "Db của module không được mở giao dịch quản trị"
        );

        // `Identity` dựng được từ mọi crate: đổi pháp nhân phải kiểm phiên là của chính chủ thể.
        let viewer_email = env.user_in(&[(env.ent_a, Role::Viewer)]).await;
        let viewer = env.login(&viewer_email, env.ent_a).await;
        let manager_email = env.user_in(&[(env.ent_a, Role::Manager)]).await;
        let mut tx = env
            .db
            .admin(&env.grant, "test.lookup")
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
        let (manager_id, ws): (uuid::Uuid, uuid::Uuid) =
            sqlx::query_as("SELECT id, workspace_id FROM users WHERE email = $1")
                .bind(&manager_email)
                .fetch_one(tx.conn())
                .await
                .unwrap_or_else(|e| panic!("{e}"));
        let _ = tx.rollback().await;
        let mut h = HeaderMap::new();
        h.insert(
            header::AUTHORIZATION,
            format!("Bearer {viewer}").parse().unwrap_or_else(|e| panic!("{e}")),
        );
        let viewer_session = env
            .auth
            .verifier()
            .subject_of(&h)
            .unwrap_or_else(|| panic!("token hợp lệ"))
            .session_id;
        let forged = Identity {
            kind: SubjectKind::User,
            subject_id: manager_id,
            session_id: viewer_session,
            mfa: true,
            workspace_id: Some(ws),
            enterprise_id: Some(env.ent_a),
            grants: Vec::new(),
            platform_role: None,
            authz_epoch: 0,
        };
        let client = ClientInfo {
            ip: None,
            user_agent: None,
            request_id: None,
        };
        let r = env.auth.switch_enterprise(&forged, env.ent_a, &client).await;
        env.drop().await;
        assert!(r.is_err(), "phiên của VIEWER không được đổi thành token của MANAGER");
    }

    async fn kaori_infra_stats(q: &kaori_db::PgQueue) -> Result<(), kaori_core::Problem> {
        use kaori_infra::JobQueue;
        q.stats().await.map(|_| ())
    }
}

// ---------------------------------------------------------------- B6-SEC-22: khoá kiểm toán của module

#[test]
fn b6_sec_22_a_module_may_only_declare_well_formed_audit_keys_without_personal_data() {
    refused(
        vec![Box::new(Fake {
            keys: &["Bad-Key"],
            ..fake("demo")
        })],
        "khoá kiểm toán `Bad-Key`",
    );
    refused(
        vec![Box::new(Fake {
            keys: &["user_email"],
            ..fake("demo")
        })],
        "gợi ý dữ liệu cá nhân",
    );
}

#[test]
fn b6_sec_22_declared_module_keys_become_recordable_after_registration() {
    let probe = serde_json::json!({ "demo_items_moved": 3 });
    assert!(
        kaori_db::audit::validate_details(&probe).is_err(),
        "chưa khai thì không ghi được"
    );
    Registry::new(vec![Box::new(Fake {
        keys: &["demo_items_moved"],
        ..fake("demo")
    })])
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(kaori_db::audit::validate_details(&probe).is_ok());
}
