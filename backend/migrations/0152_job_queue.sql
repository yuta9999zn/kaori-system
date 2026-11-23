-- 0152 · Hàng đợi việc bền vững cho bộ nối `KAORI_QUEUE=postgres` (CR-010 bước 2).
--
-- Migration đầu tiên của hệ thống mới, đánh số sau bản gốc gộp tại MIG-151
-- (quyết định R4). Cùng hợp đồng với cổng `JobQueue` trong kaori-infra:
-- giao ít nhất một lần, thử lại có giới hạn, quá số lần thì vào hàng đợi lỗi.
--
-- Bảng này là hạ tầng, đọc xuyên tenant: worker nhận việc của mọi tenant.
-- Vì vậy RLS chỉ cho giao dịch quản trị (`app.is_admin = 'true'`, tức
-- `AdminTx` của kaori-db); một giao dịch tenant không thấy và không ghi được
-- dòng nào. Mã định danh do ứng dụng sinh (UUIDv7, K-21).

-- Tài khoản ứng dụng: tạo nếu chưa có, KHÔNG đăng nhập được và không vượt RLS.
-- Mật khẩu và quyền đăng nhập đặt ngoài migration (kho bí mật, K-18):
--   ALTER ROLE kaori_app LOGIN PASSWORD '...';
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'kaori_app') THEN
        CREATE ROLE kaori_app NOLOGIN NOSUPERUSER NOBYPASSRLS;
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS job_queue (
    id            uuid        PRIMARY KEY,
    -- Thứ tự xếp hàng: việc xếp trước được giao trước.
    seq           bigint      GENERATED ALWAYS AS IDENTITY,
    tenant_id     text        NOT NULL CHECK (length(btrim(tenant_id)) > 0),
    kind          text        NOT NULL CHECK (length(btrim(kind)) > 0),
    payload       jsonb       NOT NULL,
    status        text        NOT NULL DEFAULT 'ready' CHECK (status IN ('ready', 'running', 'dead')),
    -- Lần giao gần nhất, bắt đầu từ 1 khi được nhận lần đầu.
    attempt       integer     NOT NULL DEFAULT 0 CHECK (attempt >= 0),
    max_attempts  integer     NOT NULL CHECK (max_attempts >= 1),
    -- Thời điểm việc được giao (lại) được. Với việc đang chạy: hết hạn ẩn.
    visible_at    timestamptz NOT NULL DEFAULT now(),
    last_error    text,
    enqueued_at   timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now()
);

-- Worker chỉ quét các việc còn sống; việc chết không làm chậm việc nhận.
CREATE INDEX IF NOT EXISTS job_queue_live_idx ON job_queue (seq) WHERE status <> 'dead';
CREATE INDEX IF NOT EXISTS job_queue_dead_idx ON job_queue (seq) WHERE status = 'dead';

ALTER TABLE job_queue ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS job_queue_admin_only ON job_queue;
CREATE POLICY job_queue_admin_only ON job_queue
    USING (current_setting('app.is_admin', true) = 'true')
    WITH CHECK (current_setting('app.is_admin', true) = 'true');

GRANT SELECT, INSERT, UPDATE, DELETE ON job_queue TO kaori_app;
