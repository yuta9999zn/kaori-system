-- =====================================================================
-- 146_maturity_assessments.sql — GĐ1b bản đồ sức khoẻ doanh nghiệp
-- (spec docs/superpowers/specs/2026-08-11-gd1-maturity-assessment-design.md)
--
-- Mỗi row = một kỳ đánh giá: Python chấm 5 trục từ dữ liệu thật
-- (scores JSONB), LLM chỉ viết narrative; suggestions do Python sinh.
-- status cho FE poll: running → done|error.
-- K-21: gen_uuid_v7 PK. RLS enable+force + tenant policy + admin_bypass
-- (pattern mig 025/105).
-- =====================================================================
BEGIN;

CREATE TABLE IF NOT EXISTS maturity_assessments (
    id            UUID PRIMARY KEY DEFAULT gen_uuid_v7(),
    enterprise_id UUID NOT NULL REFERENCES enterprises(enterprise_id),
    status        TEXT NOT NULL DEFAULT 'running',      -- running|done|error
    stage         TEXT,                                 -- so_khai|van_hanh|tang_truong|toi_uu
    scores        JSONB,          -- [{axis, score, insufficient, evidence, how_to_fill}]
    narrative     TEXT,
    suggestions   JSONB,          -- [{axis, text}] — Python sinh từ trục yếu
    error_message TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at  TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_maturity_enterprise_created
    ON maturity_assessments (enterprise_id, created_at DESC);

ALTER TABLE maturity_assessments ENABLE ROW LEVEL SECURITY;
ALTER TABLE maturity_assessments FORCE  ROW LEVEL SECURITY;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='maturity_assessments'
                   AND policyname='tenant_maturity_assessments') THEN
        CREATE POLICY tenant_maturity_assessments ON maturity_assessments
            USING (enterprise_id = current_setting('app.enterprise_id', true)::UUID);
    END IF;
END $$;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='maturity_assessments'
                   AND policyname='admin_bypass_maturity_assessments') THEN
        CREATE POLICY admin_bypass_maturity_assessments ON maturity_assessments
            USING       (current_setting('app.is_admin', true) = 'true')
            WITH CHECK  (current_setting('app.is_admin', true) = 'true');
    END IF;
END $$;

COMMIT;
