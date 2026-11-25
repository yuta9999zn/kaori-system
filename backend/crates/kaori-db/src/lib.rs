//! Lớp truy cập dữ liệu của backend Kaori.
//!
//! Mã nghiệp vụ không bao giờ cầm một kết nối trần. Chỉ có hai cách để chạm
//! vào cơ sở dữ liệu:
//!
//! - [`TenantTx`]: giao dịch gắn với một tenant. Ngữ cảnh tenant được đặt vào
//!   biến phiên của Postgres trong cùng giao dịch, nên chính sách RLS lọc mọi
//!   câu lệnh (K-1). Ngữ cảnh đến từ token đã kiểm, không bao giờ từ request (K-12).
//! - [`AdminTx`]: giao dịch đọc được nhiều tenant, cho việc nền và nhân viên
//!   Kaori. Mở được chỉ khi cầm [`AdminGrant`], thứ chỉ sinh ra lúc kết nối
//!   ([`Db::connect`]) và được tiến trình trao cho đúng những chỗ được phép.
//!   Nó tự ghim biến phiên tenant về UUID nil.
//!
//! Hai kho kết nối, hai tài khoản cơ sở dữ liệu. `TenantTx` chạy trên tài khoản
//! ứng dụng (`kaori_app`); `AdminTx` chạy trên tài khoản quản trị (thành viên
//! của vai `kaori_admin`). Chính sách RLS chỉ coi một phiên là quản trị khi
//! biến `app.is_admin` bật VÀ tài khoản đăng nhập thuộc `kaori_admin`
//! (migration 0155). Một phiên trên kho tenant tự đặt `app.is_admin` (ví dụ qua
//! lỗi tiêm SQL) không mở được gì.
//!
//! Vì sao phải ghim: một biến phiên tự đặt từng bị `SET LOCAL` trên một phiên
//! sẽ đọc lại là chuỗi rỗng (không phải NULL) khi giao dịch kết thúc. Trên kết
//! nối được dùng lại, Postgres vẫn tính biểu thức `''::uuid` của chính sách
//! tenant dù chính sách quản trị đã cho qua, và ném lỗi. Lỗi này từng làm hỏng
//! việc nền ở hai service và trang quản trị ở service thứ ba của hệ thống cũ,
//! vì mỗi nơi tự chép đoạn đặt ngữ cảnh. Ở đây đoạn đó chỉ có một chỗ.
//!
//! Mỗi lần một kết nối trở về kho, mọi trạng thái cấp phiên bị xoá (`RESET ALL`,
//! `DISCARD TEMP`, nhả khoá advisory). Không có bước này, một bảng tạm tạo
//! trong giao dịch của tenant A đọc được từ giao dịch của tenant B trên cùng
//! kết nối, vì bảng tạm không có RLS.
//!
//! Các biến phiên mà chính sách RLS hiện có đọc (đặt đủ, kể cả tên cũ để
//! dùng được với các bảng đang có): `app.enterprise_id`,
//! `app.current_enterprise_id`, `app.current_tenant_id`,
//! `app.current_workspace_id`, `app.current_department_id`, `app.is_admin`.
//! Workspace và phòng ban để chuỗi rỗng khi không có: chính sách so sánh dạng
//! chữ và coi chuỗi rỗng là "cả doanh nghiệp" (mig 126).
//!
//! Lỗi của cơ sở dữ liệu được đổi sang [`Problem`] bằng [`map_error`].

pub mod audit;
pub mod queue;

use std::fmt;
use std::time::Duration;

use kaori_core::Problem;
use sqlx::pool::PoolConnectionMetadata;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

/// UUID không thuộc tenant nào; dùng để vô hiệu biến phiên tenant trong `AdminTx`.
pub const NIL_TENANT: Uuid = Uuid::nil();

pub use queue::PgQueue;
/// Bộ chạy migration; module khai `sqlx::migrate!`, tiến trình ghép bằng [`migrator`].
pub use sqlx::migrate::Migrator;

/// Mọi migration của hệ thống mới (`backend/migrations/`), nhúng vào chương trình
/// lúc biên dịch. Chạy bằng tài khoản chủ (có quyền DDL), không bằng tài khoản ứng dụng.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// Số hiệu nhỏ nhất của migration module: dạng thời điểm `YYYYMMDDhhmmss`
/// (14 chữ số), luôn chạy sau migration của nền (`0152`, `0153`…).
pub const MODULE_MIGRATION_MIN: i64 = 10_000_000_000_000;

/// Bộ chạy gồm migration của nền ([`MIGRATOR`]) và của các module, xếp theo
/// số hiệu. Số hiệu trùng nhau, hay migration module có số hiệu dạng của nền,
/// là lỗi lắp ráp: trả lỗi `internal`, tiến trình không khởi động.
pub async fn migrator(modules: &[&'static sqlx::migrate::Migrator]) -> Result<sqlx::migrate::Migrator, Problem> {
    let mut all: Vec<sqlx::migrate::Migration> = MIGRATOR.iter().cloned().collect();
    for m in modules {
        if let Some(bad) = m.iter().find(|x| x.version < MODULE_MIGRATION_MIN) {
            return Err(Problem::internal_msg(format!(
                "migration module {} `{}` phải đánh số dạng YYYYMMDDhhmmss",
                bad.version, bad.description
            )));
        }
        all.extend(m.iter().cloned());
    }
    all.sort_by_key(|m| m.version);
    if let Some(w) = all.windows(2).find(|w| w[0].version == w[1].version) {
        return Err(Problem::internal_msg(format!(
            "hai migration cùng số hiệu {}: `{}` và `{}`",
            w[0].version, w[0].description, w[1].description
        )));
    }
    sqlx::migrate::Migrator::new(Source(all))
        .await
        .map_err(|e| Problem::internal_msg(format!("dựng bộ chạy migration: {e}")))
}

/// Nguồn migration đã nạp sẵn trong bộ nhớ (nhúng lúc biên dịch).
#[derive(Debug)]
struct Source(Vec<sqlx::migrate::Migration>);

impl<'s> sqlx::migrate::MigrationSource<'s> for Source {
    fn resolve(
        self,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = Result<Vec<sqlx::migrate::Migration>, sqlx::error::BoxDynError>>
                + Send
                + 's,
        >,
    > {
        Box::pin(async move { Ok(self.0) })
    }
}

/// Chạy các migration còn thiếu của `migrator` (dựng bằng [`migrator`]). Gọi từ
/// lệnh `kaori-server migrate`, trước khi bản mới nhận request; chạy lại nhiều
/// lần không sao.
///
/// Migration đã chạy mà không còn trong `migrator`:
/// - của nền (số hiệu dưới [`MODULE_MIGRATION_MIN`]): lỗi, mã nền không được xoá migration;
/// - của module: lỗi, trừ khi số hiệu nằm trong `retired`, danh sách module đã
///   gỡ có chủ ý (`kaori-server`: `RETIRED_MODULE_MIGRATIONS`). Bảng của module
///   đã gỡ vẫn còn; dọn bằng migration của nền nếu cần.
///
/// Trên cơ sở dữ liệu đang chạy, migration nền thêm sau sẽ chạy SAU migration
/// module đã có (sqlx không xếp lại thứ tự): migration nền không được xoá hay
/// đổi chữ ký hàm, bảng mà migration module dựa vào.
pub async fn migrate(owner_url: &str, mut migrator: sqlx::migrate::Migrator, retired: &[i64]) -> Result<(), Problem> {
    let known: std::collections::HashSet<i64> = migrator.iter().map(|m| m.version).collect();
    if let Some(v) = retired.iter().find(|v| known.contains(v)) {
        return Err(Problem::internal_msg(format!(
            "migration {v} vừa nằm trong danh sách module đã gỡ vừa còn trong bộ chạy"
        )));
    }
    let mut conn = <sqlx::PgConnection as sqlx::Connection>::connect(owner_url)
        .await
        .map_err(map_error)?;
    let exists: bool = sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations') IS NOT NULL")
        .fetch_one(&mut conn)
        .await
        .map_err(map_error)?;
    if exists {
        let applied: Vec<i64> = sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success")
            .fetch_all(&mut conn)
            .await
            .map_err(map_error)?;
        for v in applied.into_iter().filter(|v| !known.contains(v)) {
            if v < MODULE_MIGRATION_MIN {
                return Err(Problem::internal_msg(format!(
                    "migration nền {v} đã chạy nhưng không còn trong mã"
                )));
            }
            if !retired.contains(&v) {
                return Err(Problem::internal_msg(format!(
                    "migration module {v} đã chạy nhưng không module nào đăng ký nó; nếu đã gỡ module có chủ ý,                      khai số hiệu này trong RETIRED_MODULE_MIGRATIONS (kaori-server/src/modules.rs)"
                )));
            }
        }
    }
    migrator.set_ignore_missing(true);
    migrator
        .run(&mut conn)
        .await
        .map_err(|e| Problem::internal_msg(format!("migration thất bại: {e}")))?;
    let _ = sqlx::Connection::close(conn).await;
    Ok(())
}

/// Ngữ cảnh tenant của một request hoặc một việc nền.
///
/// Chỉ dựng ở hai chỗ: bộ kiểm token (từ claim đã kiểm chữ ký) và vòng chạy
/// của worker (từ việc đã nhận khỏi hàng đợi). Không dựng từ dữ liệu client gửi.
///
/// `scope` là **phạm vi pháp nhân**: các pháp nhân phiên này được đọc và ghi
/// (BASE mục 4, DEPLOY-AWS mục 5.2). Nhân viên một pháp nhân có phạm vi một
/// phần tử; giám đốc tài chính tập đoàn có mọi pháp nhân của tập đoàn. Pháp
/// nhân đang làm việc (`enterprise_id`) luôn nằm trong phạm vi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantContext {
    workspace_id: Uuid,
    enterprise_id: Uuid,
    scope: Vec<Uuid>,
    department_id: Option<Uuid>,
}

impl TenantContext {
    /// Mã nil bị từ chối: nó là giá trị mà `AdminTx` dùng để vô hiệu ngữ cảnh
    /// tenant, không phải một tenant. `department_id = None`: cả pháp nhân.
    pub fn new(
        workspace_id: Uuid,
        enterprise_id: Uuid,
        scope: impl IntoIterator<Item = Uuid>,
        department_id: Option<Uuid>,
    ) -> Result<Self, Problem> {
        let mut all = vec![enterprise_id];
        for id in scope {
            if !all.contains(&id) {
                all.push(id);
            }
        }
        if workspace_id.is_nil() || all.iter().any(Uuid::is_nil) || department_id.is_some_and(|d| d.is_nil()) {
            return Err(Problem::internal_msg("TenantContext không nhận mã nil"));
        }
        Ok(TenantContext {
            workspace_id,
            enterprise_id,
            scope: all,
            department_id,
        })
    }

    /// Phạm vi một pháp nhân, cả pháp nhân: trường hợp thường gặp nhất.
    pub fn single(workspace_id: Uuid, enterprise_id: Uuid) -> Result<Self, Problem> {
        Self::new(workspace_id, enterprise_id, [], None)
    }

    pub fn workspace_id(&self) -> Uuid {
        self.workspace_id
    }
    pub fn enterprise_id(&self) -> Uuid {
        self.enterprise_id
    }
    pub fn scope(&self) -> &[Uuid] {
        &self.scope
    }
    pub fn department_id(&self) -> Option<Uuid> {
        self.department_id
    }
}

/// Trạng thái phiên do [`Db::session_state`] trả.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Active,
    /// Phiên còn sống nhưng chủ tài khoản chưa đồng ý bản chính sách hiện hành:
    /// chỉ gọi được endpoint chính sách và đăng xuất (SRS-CONSENT CS-08).
    ConsentRequired,
    /// Quyền của tài khoản đã đổi sau khi token được cấp: làm mới token.
    Stale,
    /// Đã đăng xuất, bị thu hồi, hết hạn, hoặc tài khoản không còn hoạt động.
    Revoked,
}

/// Quyền mở giao dịch xuyên tenant. Chỉ [`Db::connect`] sinh ra nó; tiến trình
/// trao nó cho vòng chạy của worker và cho phần dành cho nhân viên Kaori, không
/// trao cho handler của doanh nghiệp.
#[derive(Clone)]
pub struct AdminGrant {
    _private: (),
}

/// Kho kết nối. Không có hàm công khai nào trả kết nối trần.
#[derive(Clone)]
pub struct Db {
    /// Tài khoản ứng dụng: giao dịch tenant, cổng phiên.
    pool: PgPool,
    /// Tài khoản quản trị: chỉ giao dịch quản trị. `None` khi tiến trình không cần.
    admin_pool: Option<PgPool>,
}

#[derive(Clone)]
pub struct DbConfig {
    /// Chuỗi kết nối của tài khoản ứng dụng, có mật khẩu: lấy từ kho bí mật
    /// (K-18), không in ra log.
    pub url: String,
    /// Chuỗi kết nối của tài khoản quản trị (`db/admin_url`). Có thì mới có
    /// [`AdminGrant`].
    pub admin_url: Option<String>,
    pub max_connections: u32,
    pub acquire_timeout: Duration,
    /// Câu lệnh chạy quá lâu thì Postgres tự huỷ (lỗi 57014 → `DB.TIMEOUT`).
    pub statement_timeout: Duration,
    /// Giao dịch mở mà bỏ không quá lâu thì Postgres đóng phiên, nhả khoá.
    pub idle_in_transaction_timeout: Duration,
}

impl DbConfig {
    pub fn new(url: impl Into<String>, max_connections: u32) -> Self {
        DbConfig {
            url: url.into(),
            admin_url: None,
            max_connections,
            acquire_timeout: Duration::from_secs(5),
            statement_timeout: Duration::from_secs(30),
            idle_in_transaction_timeout: Duration::from_secs(60),
        }
    }
}

impl DbConfig {
    /// Thêm kho kết nối quản trị.
    pub fn with_admin(mut self, admin_url: impl Into<String>) -> Self {
        self.admin_url = Some(admin_url.into());
        self
    }
}

impl fmt::Debug for DbConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DbConfig")
            .field("url", &"<đã che>")
            .field("admin_url", &self.admin_url.as_ref().map(|_| "<đã che>"))
            .field("max_connections", &self.max_connections)
            .field("acquire_timeout", &self.acquire_timeout)
            .field("statement_timeout", &self.statement_timeout)
            .field("idle_in_transaction_timeout", &self.idle_in_transaction_timeout)
            .finish()
    }
}

/// Xoá mọi trạng thái cấp phiên khi kết nối trở về kho. Không dùng `DISCARD ALL`:
/// nó xoá cả các câu lệnh đã chuẩn bị mà sqlx đang giữ.
const RESET_SESSION_SQL: &str = "RESET ALL; DISCARD TEMP; SELECT pg_advisory_unlock_all();";

/// Chạy mỗi lần một kết nối trở về kho. Lỗi ở đây làm kết nối bị đóng thay vì
/// quay lại kho bẩn.
fn reset_session(
    conn: &mut PgConnection,
    _meta: PoolConnectionMetadata,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<bool, sqlx::Error>> + Send + '_>> {
    Box::pin(async move {
        sqlx::Executor::execute(&mut *conn, RESET_SESSION_SQL).await?;
        Ok(true)
    })
}

impl Db {
    /// Mở kho kết nối. Có `admin_url` thì mở thêm kho quản trị và trả kèm
    /// [`AdminGrant`]: người gọi (hàm `main`) quyết định trao nó cho ai.
    pub async fn connect(cfg: &DbConfig) -> Result<(Db, Option<AdminGrant>), Problem> {
        let pool = Self::open(cfg, &cfg.url, cfg.max_connections).await?;
        let admin_pool = match &cfg.admin_url {
            // Việc xuyên tenant ít hơn nhiều so với request của tenant.
            Some(url) => Some(Self::open(cfg, url, (cfg.max_connections / 4).max(2)).await?),
            None => None,
        };
        let grant = admin_pool.is_some().then_some(AdminGrant { _private: () });
        Ok((Db { pool, admin_pool }, grant))
    }

    async fn open(cfg: &DbConfig, url: &str, max: u32) -> Result<PgPool, Problem> {
        let millis = |d: Duration| d.as_millis().max(1).to_string();
        let opts: PgConnectOptions = url.parse::<PgConnectOptions>().map_err(map_error)?.options([
            ("statement_timeout", millis(cfg.statement_timeout)),
            (
                "idle_in_transaction_session_timeout",
                millis(cfg.idle_in_transaction_timeout),
            ),
        ]);
        PgPoolOptions::new()
            .max_connections(max.max(1))
            .acquire_timeout(cfg.acquire_timeout)
            .after_release(reset_session)
            .connect_with(opts)
            .await
            .map_err(map_error)
    }

    /// Mở giao dịch gắn với một tenant.
    pub async fn tenant(&self, ctx: &TenantContext) -> Result<TenantTx, Problem> {
        let mut tx = self.pool.begin().await.map_err(map_error)?;
        let enterprise = ctx.enterprise_id.to_string();
        let workspace = ctx.workspace_id.to_string();
        let scope = ctx.scope.iter().map(Uuid::to_string).collect::<Vec<_>>().join(",");
        let department = ctx.department_id.map(|d| d.to_string()).unwrap_or_default();
        // `app.enterprise_scope` và `app.workspace_id` là hai biến mà bảng của
        // hệ thống mới đọc (migration 0153). Các tên cũ còn đặt để bảng kiểu cũ
        // trong kiểm thử và module chuyển sang vẫn chạy.
        sqlx::query(
            "SELECT set_config('app.enterprise_scope', $4, true), \
                    set_config('app.workspace_id', $2, true), \
                    set_config('app.enterprise_id', $1, true), \
                    set_config('app.current_enterprise_id', $1, true), \
                    set_config('app.current_tenant_id', $1, true), \
                    set_config('app.current_workspace_id', $2, true), \
                    set_config('app.current_department_id', $3, true), \
                    set_config('app.is_admin', 'false', true)",
        )
        .bind(&enterprise)
        .bind(&workspace)
        .bind(&department)
        .bind(&scope)
        .execute(&mut *tx)
        .await
        .map_err(map_error)?;
        Ok(TenantTx { tx, ctx: ctx.clone() })
    }

    /// Mở giao dịch đọc được nhiều tenant. `reason` là hằng số mô tả việc,
    /// ví dụ `"watchdog.sweep"`, ghi vào log để truy được ai đọc xuyên tenant
    /// và vì sao; không đưa dữ liệu của request vào đây.
    /// Bản sao chỉ mở được `TenantTx`: không có kho quản trị, nên mọi đường
    /// xuyên tenant bên trong crate (`admin_tx`, `PgQueue`) đều trả lỗi. Trao
    /// cho code không được phép đọc xuyên tenant, ví dụ module nghiệp vụ (B5).
    pub fn tenant_only(&self) -> Db {
        Db {
            pool: self.pool.clone(),
            admin_pool: None,
        }
    }

    pub async fn admin(&self, _grant: &AdminGrant, reason: &'static str) -> Result<AdminTx, Problem> {
        self.admin_tx(reason, true).await
    }

    /// Như [`Db::admin`], nhưng ghi log ở mức debug: cho lớp hạ tầng chạy ở mỗi
    /// request (chống gửi trùng), nơi một dòng info mỗi lần chỉ là tiếng ồn.
    /// Vẫn cần [`AdminGrant`].
    pub async fn admin_quiet(&self, _grant: &AdminGrant, reason: &'static str) -> Result<AdminTx, Problem> {
        self.admin_tx(reason, false).await
    }

    /// `audit = false` chỉ dành cho mã hạ tầng trong crate này hỏi lặp lại
    /// liên tục (hàng đợi), nơi một dòng log info mỗi lần chỉ là tiếng ồn.
    pub(crate) async fn admin_tx(&self, reason: &'static str, audit: bool) -> Result<AdminTx, Problem> {
        let pool = self
            .admin_pool
            .as_ref()
            .ok_or_else(|| Problem::internal_msg("Db được mở không có kho quản trị (thiếu admin_url)"))?;
        let mut tx = pool.begin().await.map_err(map_error)?;
        let nil = NIL_TENANT.to_string();
        sqlx::query(
            "SELECT set_config('app.is_admin', 'true', true), \
                    set_config('app.enterprise_scope', '', true), \
                    set_config('app.workspace_id', '', true), \
                    set_config('app.enterprise_id', $1, true), \
                    set_config('app.current_enterprise_id', $1, true), \
                    set_config('app.current_tenant_id', $1, true), \
                    set_config('app.current_workspace_id', '', true), \
                    set_config('app.current_department_id', '', true)",
        )
        .bind(&nil)
        .execute(&mut *tx)
        .await
        .map_err(map_error)?;
        if audit {
            tracing::info!(reason, "db.admin_tx.begin");
        } else {
            tracing::debug!(reason, "db.admin_tx.begin");
        }
        Ok(AdminTx { tx })
    }

    /// Trạng thái của một phiên đăng nhập, kiểm ở MỌI request đã đăng nhập.
    /// `authz_epoch` là phiên bản quyền ghi trong token lúc cấp.
    ///
    /// Một câu lệnh, không mở giao dịch: hàm `kaori_session_state` (migration
    /// 0154) đọc bảng phiên bằng quyền chủ bảng và chỉ trả trạng thái.
    pub async fn session_state(&self, session_id: Uuid, authz_epoch: i64) -> Result<SessionState, Problem> {
        let state: String = sqlx::query_scalar("SELECT kaori_session_state($1, $2)")
            .bind(session_id)
            .bind(authz_epoch)
            .fetch_one(&self.pool)
            .await
            .map_err(map_error)?;
        Ok(match state.as_str() {
            "active" => SessionState::Active,
            "consent_required" => SessionState::ConsentRequired,
            "stale" => SessionState::Stale,
            _ => SessionState::Revoked,
        })
    }

    /// Cơ sở dữ liệu trả lời được không; dùng cho `/ready`.
    pub async fn ping(&self) -> Result<(), Problem> {
        for pool in std::iter::once(&self.pool).chain(self.admin_pool.as_ref()) {
            sqlx::query("SELECT 1").execute(pool).await.map_err(map_error)?;
        }
        Ok(())
    }

    pub async fn close(&self) {
        self.pool.close().await;
        if let Some(p) = &self.admin_pool {
            p.close().await;
        }
    }
}

/// Giao dịch của một tenant. Mọi câu lệnh chạy qua [`TenantTx::conn`] bị RLS lọc theo tenant.
pub struct TenantTx {
    tx: Transaction<'static, Postgres>,
    ctx: TenantContext,
}

impl TenantTx {
    pub fn context(&self) -> &TenantContext {
        &self.ctx
    }

    pub fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), Problem> {
        self.tx.commit().await.map_err(map_error)
    }

    pub async fn rollback(self) -> Result<(), Problem> {
        self.tx.rollback().await.map_err(map_error)
    }
}

/// Giao dịch xuyên tenant. Chỉ dùng cho việc nền và thao tác của nhân viên Kaori.
pub struct AdminTx {
    tx: Transaction<'static, Postgres>,
}

impl AdminTx {
    pub fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), Problem> {
        self.tx.commit().await.map_err(map_error)
    }

    pub async fn rollback(self) -> Result<(), Problem> {
        self.tx.rollback().await.map_err(map_error)
    }
}

/// Đổi lỗi của cơ sở dữ liệu sang lớp lỗi của Kaori (tài liệu ERR-LOG mục 4).
///
/// | Lỗi Postgres | Lớp | Mã |
/// |---|---|---|
/// | 23505 trùng khoá duy nhất | conflict | `DB.DUPLICATE` |
/// | 23503 vi phạm khoá ngoại | conflict | `DB.REFERENCE` |
/// | 23514 vi phạm ràng buộc kiểm tra | validation | `DB.CONSTRAINT` |
/// | 22021 chuỗi có byte không hợp lệ (ví dụ NUL), 22P05 ký tự không chuyển mã được | validation | `DB.INVALID_TEXT` |
/// | 40001 xung đột tuần tự hoá, 40P01 khoá chết | unavailable, thử lại sau 1 giây | `DB.RETRY` |
/// | 57P01–57P03 máy chủ tắt hoặc đang khởi động, 53300 hết kết nối, 08xxx mất kết nối | unavailable, thử lại sau 2 giây | `DB.UNAVAILABLE` |
/// | 57014 câu lệnh quá thời hạn | timeout | `DB.TIMEOUT` |
/// | không thấy dòng | not_found | `DB.NOT_FOUND` |
/// | hết thời gian chờ kết nối, kết nối hỏng | unavailable | `DB.UNAVAILABLE` |
/// | 42501 (ghi trái RLS hoặc thiếu quyền), 23502 thiếu giá trị bắt buộc, còn lại | internal | `INTERNAL.UNEXPECTED` |
///
/// 42501 và 23502 là lỗi của chính mã Kaori, không phải của người dùng: mã chỉ
/// lấy tenant từ ngữ cảnh (K-12), và dữ liệu bắt buộc phải được kiểm trước khi
/// ghi. Coi chúng là `internal` để báo động bắt được, thay vì trả 4xx che lỗi.
///
/// Nguyên nhân gốc luôn được gắn vào `Problem` để vào log; không bao giờ vào phản hồi.
/// Xung đột với thao tác khác: thử lại sau 1 giây (`DB.RETRY`). Dùng cả khi
/// mã ứng dụng tự phát hiện dữ liệu đổi trong lúc chờ khoá.
pub fn retry_conflict() -> Problem {
    Problem::unavailable("DB.RETRY", "Thao tác bị xung đột với thao tác khác. Vui lòng thử lại.").with_retry_after(1)
}

pub fn map_error(err: sqlx::Error) -> Problem {
    let problem = match &err {
        sqlx::Error::RowNotFound => Problem::not_found("DB.NOT_FOUND", "Không tìm thấy dữ liệu."),
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) | sqlx::Error::Tls(_) => unavailable(),
        sqlx::Error::Database(db) => {
            let code = db.code().map(|c| c.to_string()).unwrap_or_default();
            match code.as_str() {
                "23505" => Problem::conflict("DB.DUPLICATE", "Dữ liệu này đã tồn tại."),
                "23503" => Problem::conflict(
                    "DB.REFERENCE",
                    "Dữ liệu đang được tham chiếu hoặc tham chiếu tới dữ liệu không tồn tại.",
                ),
                "23514" => Problem::validation("DB.CONSTRAINT", "Dữ liệu không thoả ràng buộc."),
                // Dữ liệu người dùng gửi có ký tự Postgres không lưu được (NUL...):
                // lỗi của người gọi, không phải 500.
                "22021" | "22P05" => Problem::validation("DB.INVALID_TEXT", "Dữ liệu có ký tự không hợp lệ."),
                "40001" | "40P01" => retry_conflict(),
                "57P01" | "57P02" | "57P03" | "53300" => unavailable(),
                c if c.starts_with("08") => unavailable(),
                "57014" => Problem::timeout("DB.TIMEOUT", "Thao tác mất quá nhiều thời gian. Vui lòng thử lại."),
                _ => return Problem::internal(err),
            }
        }
        _ => return Problem::internal(err),
    };
    problem.with_source(err)
}

fn unavailable() -> Problem {
    Problem::unavailable("DB.UNAVAILABLE", "Cơ sở dữ liệu đang bận. Vui lòng thử lại.").with_retry_after(2)
}
