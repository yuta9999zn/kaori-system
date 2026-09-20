-- =====================================================================
-- 148_tenant_ai_preferences.sql — L3 của spec
-- docs/superpowers/specs/2026-09-03-analyst-workbench-multi-llm-design.md
--
-- Khách tự chọn động cơ AI (Qwen local / Claude / ChatGPT) theo tenant.
-- Trước mig này: consent_external_ai chỉ là bật/tắt — tenant không chọn
-- được nhà cung cấp, không chọn được model, chat luôn Qwen (Rule 4).
--
-- Mặc định `engine='local'` giữ nguyên ADR-0015 (Qwen mặc định cho mọi
-- tenant): tenant không có row ⇒ hành vi y hệt hôm nay.
--
-- K-1  RLS enable+force + tenant policy + admin_bypass (pattern mig 146).
-- K-4  engine external chỉ có tác dụng khi consent_external_ai bật —
--      ràng buộc đó nằm ở tầng ứng dụng (routing.resolve_model), không
--      ở DB, vì consent nằm bảng khác (tenant_settings).
-- K-12 enterprise_id là PK, luôn từ JWT — không có đường nhận từ body.
-- K-21 bảng mới; PK ở đây là enterprise_id (FK) nên không cần
--      gen_uuid_v7() — không có surrogate id.
--
-- Đồng thời vá một lỗ hổng phát hiện khi đọc mig 075: header của 075
-- ghi "K-1 RLS: enterprise_id on the 3 per-tenant tables" nhưng
-- tenant_llm_api_keys THỰC TẾ CHƯA BAO GIỜ bật RLS. PR này là PR đầu
-- tiên đọc bảng đó từ gateway nên vá luôn tại đây.
-- =====================================================================
BEGIN;

CREATE TABLE IF NOT EXISTS tenant_ai_preferences (
    enterprise_id        UUID PRIMARY KEY
                              REFERENCES enterprises(enterprise_id) ON DELETE CASCADE,
    -- 'local' = Qwen qua Ollama (mặc định ADR-0015).
    engine               VARCHAR(16)  NOT NULL DEFAULT 'local',
    -- NULL ⇒ để llm_task_routing quyết (hành vi hôm nay).
    model_analysis       VARCHAR(64),
    model_chat           VARCHAR(64),
    model_documents      VARCHAR(64),
    -- Mở Rule 4 (chat.* luôn Qwen). Mặc định FALSE = giữ nguyên Rule 4.
    allow_chat_external  BOOLEAN      NOT NULL DEFAULT FALSE,
    -- NULL ⇒ không cap riêng; tenant_quotas vẫn áp như cũ.
    monthly_budget_cents INTEGER,
    updated_by           UUID,
    updated_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_tenant_ai_engine
        CHECK (engine IN ('local', 'anthropic', 'openai')),
    CONSTRAINT chk_tenant_ai_budget_nonneg
        CHECK (monthly_budget_cents IS NULL OR monthly_budget_cents >= 0)
);

COMMENT ON TABLE tenant_ai_preferences IS
    'Sở thích động cơ AI theo tenant (L3, spec 2026-09-03). Không có row = Qwen local.';
COMMENT ON COLUMN tenant_ai_preferences.allow_chat_external IS
    'TRUE mới cho chat.* ra vendor — mở ADR-0015 Rule 4 một cách tường minh.';

ALTER TABLE tenant_ai_preferences ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_ai_preferences FORCE  ROW LEVEL SECURITY;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='tenant_ai_preferences'
                   AND policyname='tenant_tenant_ai_preferences') THEN
        CREATE POLICY tenant_tenant_ai_preferences ON tenant_ai_preferences
            USING (enterprise_id = current_setting('app.enterprise_id', true)::UUID);
    END IF;
END $$;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='tenant_ai_preferences'
                   AND policyname='admin_bypass_tenant_ai_preferences') THEN
        CREATE POLICY admin_bypass_tenant_ai_preferences ON tenant_ai_preferences
            USING       (current_setting('app.is_admin', true) = 'true')
            WITH CHECK  (current_setting('app.is_admin', true) = 'true');
    END IF;
END $$;

GRANT SELECT, INSERT, UPDATE, DELETE ON tenant_ai_preferences TO kaori_app;


-- ─── Vá RLS còn thiếu trên tenant_llm_api_keys (mig 075) ─────────────
-- Bảng này chứa khoá vendor của khách (đã mã hoá AES-GCM bằng khoá
-- field của chính tenant). Thiếu RLS nghĩa là một query quên filter
-- sẽ đọc được khoá của tenant khác. Gateway bắt đầu đọc bảng này từ
-- PR BYOK nên bật ngay.

ALTER TABLE tenant_llm_api_keys ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_llm_api_keys FORCE  ROW LEVEL SECURITY;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='tenant_llm_api_keys'
                   AND policyname='tenant_tenant_llm_api_keys') THEN
        CREATE POLICY tenant_tenant_llm_api_keys ON tenant_llm_api_keys
            USING (enterprise_id = current_setting('app.enterprise_id', true)::UUID);
    END IF;
END $$;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='tenant_llm_api_keys'
                   AND policyname='admin_bypass_tenant_llm_api_keys') THEN
        CREATE POLICY admin_bypass_tenant_llm_api_keys ON tenant_llm_api_keys
            USING       (current_setting('app.is_admin', true) = 'true')
            WITH CHECK  (current_setting('app.is_admin', true) = 'true');
    END IF;
END $$;

COMMIT;
