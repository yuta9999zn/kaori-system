-- =====================================================================
-- 147_maturity_overall_and_benchmark.sql — màn Sức khoẻ DN theo thiết kế
-- (D:\thiết kế\nexus-figma-plugin\màn sức khỏe doanh nghiệp.png)
--
-- 1) maturity_assessments.overall_score — điểm tổng 0..100 để vẽ vòng
--    điểm + sparkline lịch sử mà không phải tính lại từ JSONB mỗi lần.
-- 2) industry_benchmark_snapshot — NỀN cho khối "So sánh với doanh
--    nghiệp cùng ngành". Số liệu tổng hợp ẨN DANH từ chính các tenant
--    (không lưu tenant nào đóng góp gì); chỉ công bố khi đủ số doanh
--    nghiệp (KAORI_BENCHMARK_MIN_TENANTS) — chưa đủ thì API nói thật
--    "chưa đủ dữ liệu ngành", không bịa số (K-3).
--    Bảng GLOBAL (không tenant_id): đây là số của cả ngành, đọc qua
--    acquire_cross_tenant; ghi bởi job tổng hợp, không phải người dùng.
-- K-21: gen_uuid_v7() PK.
-- =====================================================================
BEGIN;

ALTER TABLE maturity_assessments
    ADD COLUMN IF NOT EXISTS overall_score NUMERIC(5,2);

COMMENT ON COLUMN maturity_assessments.overall_score IS
    'Điểm sức khoẻ tổng 0..100 (trung bình các trục ĐỦ dữ liệu). NULL khi chưa đủ 2 trục.';

CREATE TABLE IF NOT EXISTS industry_benchmark_snapshot (
    id             UUID PRIMARY KEY DEFAULT gen_uuid_v7(),
    industry       TEXT NOT NULL,
    axis           TEXT NOT NULL,          -- 'overall' | tên trục (revenue, customer, ...)
    tenant_count   INTEGER NOT NULL,       -- số DN tham gia tổng hợp (minh bạch mẫu)
    median_score   NUMERIC(5,2),
    p75_score      NUMERIC(5,2),
    computed_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_industry_benchmark_axis
    ON industry_benchmark_snapshot (industry, axis);

CREATE INDEX IF NOT EXISTS idx_industry_benchmark_computed
    ON industry_benchmark_snapshot (computed_at DESC);

COMMENT ON TABLE industry_benchmark_snapshot IS
    'Mốc so sánh theo ngành, tổng hợp ẩn danh từ maturity_assessments. '
    'Không chứa dữ liệu định danh doanh nghiệp nào.';

COMMIT;
