-- =====================================================================
-- 145_dossier.sql — "Bộ hồ sơ" (dossier) + báo cáo mâu thuẫn chéo
--
-- Re-core 2026-08-03: chân dung khách hàng = founder startup gọi vốn.
-- Đầu vào KHOÁ ở 6 loại tài liệu tĩnh (deck / business plan / financial
-- model / điều lệ+GPKD / cap table / term sheet). Bản mới THAY bản cũ —
-- versioning đã có sẵn ở document_repository_file (supersedes/is_current),
-- nên ở đây KHÔNG dựng lịch sử theo thời gian.
--
-- Điểm khác biệt của sản phẩm nằm ở dossier_report.contradictions: đọc CẢ
-- BỘ hồ sơ rồi đối chiếu chéo các con số giữa các tài liệu, mỗi mâu thuẫn
-- kèm trích dẫn nguồn. Claim + contradiction đều lưu JSONB trong report để
-- một lần phân tích là một bản ghi bất biến, dễ đối chiếu về sau.
--
-- K-21: PK gen_uuid_v7(), external ref gen_ulid(). K-1: RLS theo
-- enterprise_id + admin bypass (mig 105). Additive hoàn toàn.
-- =====================================================================

BEGIN;

-- --- Bộ hồ sơ -------------------------------------------------------
CREATE TABLE IF NOT EXISTS dossier (
    dossier_id      UUID            PRIMARY KEY DEFAULT gen_uuid_v7(),
    external_ref    TEXT            NOT NULL DEFAULT gen_ulid(),
    enterprise_id   UUID            NOT NULL REFERENCES enterprises(enterprise_id) ON DELETE CASCADE,
    name_vi         VARCHAR(300)    NOT NULL,
    -- Vòng gọi vốn bộ hồ sơ này phục vụ (pre_seed / seed / series_a / khac).
    stage           VARCHAR(24)     NOT NULL DEFAULT 'pre_seed',
    status          VARCHAR(16)     NOT NULL DEFAULT 'draft',
    note            TEXT,
    created_by      UUID,
    created_at      TIMESTAMPTZ     NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ     NOT NULL DEFAULT NOW(),
    deleted_at      TIMESTAMPTZ,
    CONSTRAINT chk_dossier_status CHECK (status IN ('draft', 'analyzing', 'ready', 'failed'))
);

CREATE INDEX IF NOT EXISTS idx_dossier_ent ON dossier (enterprise_id, created_at DESC);
CREATE UNIQUE INDEX IF NOT EXISTS uq_dossier_external_ref ON dossier (external_ref);

-- --- Tài liệu thành viên --------------------------------------------
-- doc_kind là 1 trong 6 loại đã khoá; ràng buộc bằng CHECK để đầu vào
-- không "mở phứa" — thêm loại mới phải qua migration, có chủ đích.
CREATE TABLE IF NOT EXISTS dossier_member (
    member_id       UUID            PRIMARY KEY DEFAULT gen_uuid_v7(),
    dossier_id      UUID            NOT NULL REFERENCES dossier(dossier_id) ON DELETE CASCADE,
    enterprise_id   UUID            NOT NULL REFERENCES enterprises(enterprise_id) ON DELETE CASCADE,
    doc_id          UUID            NOT NULL REFERENCES document_repository_file(doc_id) ON DELETE CASCADE,
    doc_kind        VARCHAR(32)     NOT NULL,
    added_at        TIMESTAMPTZ     NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_dossier_member_kind CHECK (doc_kind IN (
        'pitch_deck', 'business_plan', 'financial_model',
        'charter_license', 'cap_table', 'term_sheet')),
    -- Mỗi loại giữ đúng 1 tài liệu hiện hành trong bộ: nộp bản mới thì
    -- thay bản cũ (đúng quy tắc "tài liệu tĩnh, không dính thời gian").
    CONSTRAINT uq_dossier_member_kind UNIQUE (dossier_id, doc_kind)
);

CREATE INDEX IF NOT EXISTS idx_dossier_member_doc ON dossier_member (enterprise_id, doc_id);

-- --- Báo cáo ---------------------------------------------------------
CREATE TABLE IF NOT EXISTS dossier_report (
    report_id       UUID            PRIMARY KEY DEFAULT gen_uuid_v7(),
    dossier_id      UUID            NOT NULL REFERENCES dossier(dossier_id) ON DELETE CASCADE,
    enterprise_id   UUID            NOT NULL REFERENCES enterprises(enterprise_id) ON DELETE CASCADE,
    -- Điểm sẵn sàng gọi vốn 0..1 (K-9: NUMERIC, không FLOAT).
    readiness       NUMERIC(5,4)    NOT NULL DEFAULT 0,
    -- A: bản đồ hồ sơ (loại nào có / thiếu, thiếu mục gì).
    coverage        JSONB           NOT NULL DEFAULT '{}'::jsonb,
    -- Claim đã trích, phẳng, mỗi claim kèm nguồn (doc_id + trích dẫn).
    claims          JSONB           NOT NULL DEFAULT '[]'::jsonb,
    -- B: mâu thuẫn chéo — điểm khác biệt của sản phẩm.
    contradictions  JSONB           NOT NULL DEFAULT '[]'::jsonb,
    -- C: rủi ro (rule-first, gộp từ document_analyzer).
    risks           JSONB           NOT NULL DEFAULT '[]'::jsonb,
    -- D + E: khung phân tích (SWOT primary, K-10) + việc nên làm tiếp.
    framework       JSONB           NOT NULL DEFAULT '{}'::jsonb,
    next_steps      JSONB           NOT NULL DEFAULT '[]'::jsonb,
    -- F: chỗ chưa đủ căn cứ để kết luận (K-3 — thà từ chối còn hơn bịa).
    gaps            JSONB           NOT NULL DEFAULT '[]'::jsonb,
    model           VARCHAR(40)     NOT NULL DEFAULT 'rules-only',
    degraded        BOOLEAN         NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ     NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_dossier_report_latest
    ON dossier_report (enterprise_id, dossier_id, created_at DESC);

-- --- RLS (K-1) -------------------------------------------------------
DO $$
DECLARE t TEXT;
BEGIN
  FOREACH t IN ARRAY ARRAY['dossier', 'dossier_member', 'dossier_report'] LOOP
    EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);

    EXECUTE format('DROP POLICY IF EXISTS isolation_%1$s ON %1$s', t);
    EXECUTE format($p$
      CREATE POLICY isolation_%1$s ON %1$s
        USING      (enterprise_id::text = current_setting('app.current_enterprise_id', true))
        WITH CHECK (enterprise_id::text = current_setting('app.current_enterprise_id', true))
    $p$, t);

    EXECUTE format('DROP POLICY IF EXISTS admin_bypass_%1$s ON %1$s', t);
    EXECUTE format($p$
      CREATE POLICY admin_bypass_%1$s ON %1$s
        USING      (current_setting('app.is_admin', true) = 'true')
        WITH CHECK (current_setting('app.is_admin', true) = 'true')
    $p$, t);
  END LOOP;
END $$;

COMMENT ON TABLE  dossier                        IS 'Bộ hồ sơ gọi vốn — gom 6 loại tài liệu tĩnh để phân tích chung';
COMMENT ON TABLE  dossier_member                 IS 'Tài liệu thành viên; mỗi loại đúng 1 bản hiện hành';
COMMENT ON TABLE  dossier_report                 IS 'Báo cáo A-F của một lần phân tích bộ hồ sơ (bất biến)';
COMMENT ON COLUMN dossier_report.contradictions  IS 'Mâu thuẫn chéo giữa các tài liệu, mỗi dòng kèm trích dẫn nguồn';
COMMENT ON COLUMN dossier_report.gaps            IS 'Chỗ không đủ căn cứ → từ chối kết luận thay vì đoán (K-3)';

COMMIT;
