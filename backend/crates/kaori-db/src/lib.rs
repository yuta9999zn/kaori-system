//! Lớp truy cập dữ liệu của backend Kaori.
//!
//! Mã nghiệp vụ không bao giờ cầm một kết nối trần. Chỉ có hai cách để chạm
//! vào cơ sở dữ liệu:
//!
//! - [`TenantTx`]: giao dịch gắn với một tenant. Ngữ cảnh tenant được đặt vào
//!   biến phiên của Postgres trong cùng giao dịch, nên chính sách RLS lọc mọi
//!   câu lệnh (K-1). Ngữ cảnh đến từ token đã kiểm, không bao giờ từ request (K-12).
//! - [`AdminTx`]: giao dịch đọc được nhiều tenant, cho việc nền và nhân viên
//!   Kaori. Nó tự ghim biến phiên tenant về UUID nil.
//!
//! Vì sao phải ghim: một biến phiên tự đặt từng bị `SET LOCAL` trên một phiên
//! sẽ đọc lại là chuỗi rỗng (không phải NULL) khi giao dịch kết thúc. Trên kết
//! nối được dùng lại, chính sách tenant ép `''::uuid` và ném lỗi trước khi
//! chính sách quản trị kịp cho qua. Lỗi này từng làm hỏng việc nền ở hai
//! service và trang quản trị ở service thứ ba của hệ thống cũ, vì mỗi nơi tự
//! chép đoạn đặt ngữ cảnh. Ở đây đoạn đó chỉ có một chỗ.
//!
//! Các biến phiên mà chính sách RLS hiện có đọc (đặt đủ, kể cả tên cũ để
//! dùng được với các bảng đang có): `app.enterprise_id`,
//! `app.current_enterprise_id`, `app.current_tenant_id`,
//! `app.current_workspace_id`, `app.current_department_id`, `app.is_admin`.
//! Workspace và phòng ban để chuỗi rỗng khi không có: chính sách so sánh dạng
//! chữ và coi chuỗi rỗng là "cả doanh nghiệp" (mig 126).
//!
//! Lỗi của cơ sở dữ liệu được đổi sang [`Problem`] bằng [`map_error`].

use std::time::Duration;

use kaori_core::Problem;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

/// UUID không thuộc tenant nào; dùng để vô hiệu biến phiên tenant trong `AdminTx`.
pub const NIL_TENANT: Uuid = Uuid::nil();

/// Ngữ cảnh tenant của một request hoặc một việc nền. Dựng từ token đã kiểm
/// hoặc từ bản ghi của việc trong hàng đợi; không dựng từ dữ liệu client gửi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenantContext {
    pub enterprise_id: Uuid,
    pub workspace_id: Option<Uuid>,
    /// Phòng ban đang làm việc, cho các chính sách lọc theo phòng ban. `None`: cả doanh nghiệp.
    pub department_id: Option<Uuid>,
}

impl TenantContext {
    pub fn enterprise(enterprise_id: Uuid) -> Self {
        TenantContext {
            enterprise_id,
            workspace_id: None,
            department_id: None,
        }
    }
}

/// Kho kết nối. Không có hàm công khai nào trả kết nối trần.
#[derive(Clone)]
pub struct Db {
    pool: PgPool,
}

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub url: String,
    pub max_connections: u32,
    pub acquire_timeout: Duration,
}

impl Db {
    pub async fn connect(cfg: &DbConfig) -> Result<Db, Problem> {
        let opts: PgConnectOptions = cfg.url.parse().map_err(map_error)?;
        let pool = PgPoolOptions::new()
            .max_connections(cfg.max_connections.max(1))
            .acquire_timeout(cfg.acquire_timeout)
            .connect_with(opts)
            .await
            .map_err(map_error)?;
        Ok(Db { pool })
    }

    /// Mở giao dịch gắn với một tenant.
    pub async fn tenant(&self, ctx: &TenantContext) -> Result<TenantTx, Problem> {
        let mut tx = self.pool.begin().await.map_err(map_error)?;
        let enterprise = ctx.enterprise_id.to_string();
        let workspace = ctx.workspace_id.map(|w| w.to_string()).unwrap_or_default();
        let department = ctx.department_id.map(|d| d.to_string()).unwrap_or_default();
        sqlx::query(
            "SELECT set_config('app.enterprise_id', $1, true), \
                    set_config('app.current_enterprise_id', $1, true), \
                    set_config('app.current_tenant_id', $1, true), \
                    set_config('app.current_workspace_id', $2, true), \
                    set_config('app.current_department_id', $3, true), \
                    set_config('app.is_admin', 'false', true)",
        )
        .bind(&enterprise)
        .bind(&workspace)
        .bind(&department)
        .execute(&mut *tx)
        .await
        .map_err(map_error)?;
        Ok(TenantTx { tx, ctx: *ctx })
    }

    /// Mở giao dịch đọc được nhiều tenant. `reason` ghi vào log để truy được
    /// ai đã đọc xuyên tenant và vì sao.
    pub async fn admin(&self, reason: &str) -> Result<AdminTx, Problem> {
        let mut tx = self.pool.begin().await.map_err(map_error)?;
        let nil = NIL_TENANT.to_string();
        sqlx::query(
            "SELECT set_config('app.is_admin', 'true', true), \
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
        tracing::info!(reason, "db.admin_tx.begin");
        Ok(AdminTx { tx })
    }

    /// Cơ sở dữ liệu trả lời được không; dùng cho `/ready`.
    pub async fn ping(&self) -> Result<(), Problem> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(map_error)
    }

    pub async fn close(&self) {
        self.pool.close().await;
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
/// | 23514 vi phạm ràng buộc kiểm tra, 23502 thiếu giá trị bắt buộc | validation | `DB.CONSTRAINT` |
/// | 42501 vi phạm chính sách RLS khi ghi | forbidden | `DB.TENANT_SCOPE` |
/// | 42501 thiếu quyền trên bảng (lỗi cấu hình) | internal | `INTERNAL.UNEXPECTED` |
/// | 40001 xung đột tuần tự hoá, 40P01 khoá chết | unavailable, thử lại sau 1 giây | `DB.RETRY` |
/// | không thấy dòng | not_found | `DB.NOT_FOUND` |
/// | hết thời gian chờ kết nối, kết nối hỏng | unavailable | `DB.UNAVAILABLE` |
/// | còn lại | internal | `INTERNAL.UNEXPECTED` |
///
/// Nguyên nhân gốc luôn được gắn vào `Problem` để vào log; không bao giờ vào phản hồi.
pub fn map_error(err: sqlx::Error) -> Problem {
    match &err {
        sqlx::Error::RowNotFound => Problem::not_found("DB.NOT_FOUND", "Không tìm thấy dữ liệu."),
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) | sqlx::Error::Tls(_) => {
            Problem::unavailable("DB.UNAVAILABLE", "Cơ sở dữ liệu đang bận. Vui lòng thử lại.")
                .with_retry_after(2)
                .with_source(err)
        }
        sqlx::Error::Database(db) => {
            let code = db.code().map(|c| c.to_string()).unwrap_or_default();
            let problem = match code.as_str() {
                "23505" => Problem::conflict("DB.DUPLICATE", "Dữ liệu này đã tồn tại."),
                "23503" => Problem::conflict(
                    "DB.REFERENCE",
                    "Dữ liệu đang được tham chiếu hoặc tham chiếu tới dữ liệu không tồn tại.",
                ),
                "23514" | "23502" => Problem::validation("DB.CONSTRAINT", "Dữ liệu không thoả ràng buộc."),
                // Cùng mã 42501 cho hai việc khác hẳn nhau: ghi trái chính sách RLS
                // (lỗi của người gọi) và thiếu quyền trên bảng (lỗi cấu hình).
                "42501" if db.message().contains("row-level security") => Problem::forbidden(
                    "DB.TENANT_SCOPE",
                    "Không được ghi dữ liệu ngoài phạm vi của doanh nghiệp.",
                ),
                "40001" | "40P01" => {
                    Problem::unavailable("DB.RETRY", "Thao tác bị xung đột với thao tác khác. Vui lòng thử lại.")
                        .with_retry_after(1)
                }
                _ => return Problem::internal(err),
            };
            problem.with_source(err)
        }
        _ => Problem::internal(err),
    }
}
