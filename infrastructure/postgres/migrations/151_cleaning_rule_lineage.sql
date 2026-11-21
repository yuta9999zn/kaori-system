-- =====================================================================
-- 151_cleaning_rule_lineage.sql — W2 (spec 2026-09-03): dấu vết làm sạch
-- từng luật cho người làm dữ liệu.
--
-- Bảng cleaning_rules_applied đã ghi "luật X chạm N dòng ở cột Y" từ
-- trước. Spec nháp đề xuất bảng mới pipeline_rule_lineage, nhưng như vậy
-- số dòng chạm bị lưu ở hai nơi. Thay vào đó MỞ RỘNG bảng sẵn có bằng bốn
-- cột NULLABLE — dòng cũ giữ nguyên, ghi mới mới có:
--
--   apply_id     UUID   — một lần bấm "làm sạch". Làm sạch lại một run
--                         xoá Silver cũ nhưng KHÔNG xoá audit cũ, nên
--                         thiếu cột này thì dấu vết lần mới trộn với lần
--                         cũ. Endpoint lấy lần mới nhất của run.
--   seq          INT    — thứ tự chạy thật (OUTLIER_FLAG luôn chạy cuối,
--                         không theo thứ tự người gửi).
--   duration_ms  INT    — thời gian một lần áp luật trên một cột.
--   samples      JSONB  — ≤3 mẫu {row, column, before, after}; after NULL
--                         = cả dòng bị xoá.
--
-- Không có bảng mới → K-21 (gen_uuid_v7 cho PK) không áp; apply_id vẫn
-- sinh bằng gen_uuid_v7() ở tầng ứng dụng cho có thứ tự thời gian.
-- RLS sẵn có của bảng (tenant_cleaning_rules + admin_bypass) phủ luôn
-- các cột mới.
-- =====================================================================

ALTER TABLE cleaning_rules_applied
    ADD COLUMN IF NOT EXISTS apply_id    UUID,
    ADD COLUMN IF NOT EXISTS seq         INTEGER,
    ADD COLUMN IF NOT EXISTS duration_ms INTEGER,
    ADD COLUMN IF NOT EXISTS samples     JSONB;

CREATE INDEX IF NOT EXISTS idx_cleaning_rules_apply
    ON cleaning_rules_applied (apply_id, seq);

COMMENT ON COLUMN cleaning_rules_applied.apply_id IS
    'W2 — một lần làm sạch (gen_uuid_v7). NULL = dòng ghi trước mig 151.';
COMMENT ON COLUMN cleaning_rules_applied.seq IS
    'W2 — thứ tự chạy thật của lần áp luật trong apply_id.';
COMMENT ON COLUMN cleaning_rules_applied.duration_ms IS
    'W2 — thời gian áp luật trên cột/dòng, mili giây.';
COMMENT ON COLUMN cleaning_rules_applied.samples IS
    'W2 — ≤3 mẫu [{row, column, before, after}]; after NULL = dòng bị xoá.';
