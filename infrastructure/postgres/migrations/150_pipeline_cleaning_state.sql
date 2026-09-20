-- =====================================================================
-- 150_pipeline_cleaning_state.sql — W5 (spec 2026-09-03), lỗi CHẶN #2
-- của đợt thử nhà phân phối 15/08.
--
-- Triệu chứng: upload 1,07 triệu dòng, bấm làm sạch, run nằm mãi ở
-- `schema_review` không bao giờ đổi. Không có lỗi, không có thông báo.
--
-- Nguyên nhân gốc về TRẠNG THÁI: trong lúc `_do_cleaning` chạy nền,
-- `pipeline_runs.status` **vẫn là `schema_review`** — đúng cái trạng
-- thái nghỉ hợp lệ của "người dùng chưa xác nhận lược đồ". Worker chết
-- giữa chừng thì không ai phân biệt được "đang chạy" với "đang chờ
-- người dùng", nên chẳng có gì để canh và chẳng có gì để cứu.
-- (Endpoint còn trả `{"status":"cleaning"}` trong 202 — một trạng thái
-- DB chưa bao giờ nhận.)
--
-- Ba thay đổi:
--
-- 1. Thêm `cleaning` vào bảng trạng thái hợp lệ. Giờ "đang làm sạch" là
--    một trạng thái thật trong DB: watchdog canh được, FE poll thấy
--    đúng, và 202 của endpoint hết nói dối.
--
-- 2. `cleaning_started_at` — mốc để watchdog tính quá hạn. Dùng cột
--    riêng thay vì `updated_at` vì `updated_at` bị mọi thứ khác chạm.
--
-- 3. `metrics JSONB` — nơi ghi số đo của lần chạy (đỉnh bộ nhớ, số lô,
--    kích thước lô). Không có chỗ này thì "đo RAM peak" trong tiêu
--    chuẩn nghiệm thu W5 chỉ nằm ở log, mất sau khi container restart.
--
-- Kèm một chỉ mục: đọc bronze theo trang cần `(file_id, row_index)`,
-- bảng hiện chỉ có PK trên `row_id` nên phân trang sẽ quét tuần tự.
--
-- Additive + nullable toàn bộ. `cleaning` chỉ NỚI RỘNG ràng buộc CHECK
-- nên không có dòng cũ nào thành không hợp lệ.
-- =====================================================================
BEGIN;

-- ─── 1 + 2. Trạng thái "đang làm sạch" ───────────────────────────────

ALTER TABLE pipeline_runs DROP CONSTRAINT IF EXISTS chk_pipeline_status;
ALTER TABLE pipeline_runs ADD CONSTRAINT chk_pipeline_status CHECK (
    status IN (
        'uploading',
        'bronze_complete',
        'schema_review',
        'cleaning',              -- W5: đang làm sạch (mới)
        'silver_complete',
        'analysis_complete',
        'unstructured_pending',
        'failed',
        'cancelled'
    )
);

ALTER TABLE pipeline_runs
    ADD COLUMN IF NOT EXISTS cleaning_started_at TIMESTAMPTZ;

COMMENT ON COLUMN pipeline_runs.cleaning_started_at IS
    'Lúc _do_cleaning bắt đầu. Watchdog dùng để phát hiện run mồ côi; '
    'không dùng updated_at vì cột đó bị nhiều đường ghi khác chạm.';

-- Tìm run mồ côi = quét theo (status, cleaning_started_at).
CREATE INDEX IF NOT EXISTS idx_pipeline_runs_cleaning_stale
    ON pipeline_runs (cleaning_started_at)
    WHERE status = 'cleaning';


-- ─── 3. Số đo của lần chạy ───────────────────────────────────────────

ALTER TABLE pipeline_runs
    ADD COLUMN IF NOT EXISTS metrics JSONB;

COMMENT ON COLUMN pipeline_runs.metrics IS
    'Số đo lần chạy: {"memory_peak_mb", "chunk_rows", "batches", ...}. '
    'Giữ trong DB thay vì chỉ log để còn đối chiếu sau khi container '
    'restart (tiêu chuẩn nghiệm thu W5 yêu cầu ĐO được RAM đỉnh).';


-- ─── Chỉ mục cho đọc bronze theo trang ───────────────────────────────
--
-- Làm sạch đọc bronze theo khoá tăng dần `(file_id, row_index)`. Không
-- có chỉ mục này thì mỗi trang là một lần quét tuần tự cả bảng — với
-- 1 triệu dòng chia 100k/trang thành 10 lần quét.

CREATE INDEX IF NOT EXISTS idx_bronze_rows_file_rowindex
    ON bronze_rows (file_id, row_index);

COMMIT;
