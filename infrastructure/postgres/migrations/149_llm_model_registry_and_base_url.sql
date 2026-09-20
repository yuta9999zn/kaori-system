-- =====================================================================
-- 149_llm_model_registry_and_base_url.sql — L5 của spec + mục 3.1
-- nghiên cứu Gauzy (docs/superpowers/specs/2026-09-20-gauzy-study.md)
--
-- Hai việc:
--
-- 1) L5 — làm mới registry model (K-20). Registry dừng ở
--    claude-sonnet-4-6 / gpt-4o từ mig 010. Thêm thế hệ hiện tại để
--    tenant chọn được trên màn /settings/ai (L6). KHÔNG xoá model cũ:
--    K-20 pin model cho workflow đang chạy, xoá là phá pin.
--
--    Giá lấy từ bảng model của skill `claude-api` (cache 2026-06-24),
--    quy về USD/1k token cho khớp đơn vị cột llm_models:
--      claude-opus-5    $5/$25  per 1M  → 0.005   / 0.025
--      claude-sonnet-5  $2/$10  per 1M  → 0.002   / 0.010
--      claude-haiku-4-5 $1/$5   per 1M  → 0.001   / 0.005
--      gpt-5            $1.25/$10 per 1M → 0.00125 / 0.010
--
--    `claude-haiku-4-5` thêm mới bên cạnh `claude-haiku-4-5-20251001`
--    của mig 010: ID chính tắc không có hậu tố ngày. Row cũ giữ
--    nguyên cho workflow đã pin.
--
--    CHỦ Ý BỎ `gpt-5-mini`: spec L5 có nhắc, nhưng em không tìm được
--    giá đã xác minh cho biến thể này. Seed một con số đoán vào cột
--    dùng để tính ngân sách (external_budget.py) là sai nguy hiểm hơn
--    là thiếu model. Thêm sau khi tra được giá chính thức.
--
-- 2) base_url theo tenant — mục 3.1 nghiên cứu Gauzy. llm_providers
--    ĐÃ có base_url (mig 075) nhưng providers.py đang viết cứng
--    https://api.anthropic.com / https://api.openai.com, và tenant
--    không có đường trỏ sang endpoint riêng. Thêm cột override để
--    tenant dùng Azure OpenAI / OpenRouter / vLLM của chính họ mà
--    không cần adapter mới.
--
-- Additive + nullable toàn bộ — chi phí cutover ~0.
-- =====================================================================
BEGIN;

-- ─── 1. Registry model (K-20) ────────────────────────────────────────

INSERT INTO llm_models (model_id, provider, display_name, max_tokens,
                        cost_per_1k_prompt, cost_per_1k_completion)
VALUES
    ('claude-opus-5',    'anthropic', 'Claude Opus 5',    200000, 0.005,   0.025),
    ('claude-sonnet-5',  'anthropic', 'Claude Sonnet 5',  200000, 0.002,   0.010),
    ('claude-haiku-4-5', 'anthropic', 'Claude Haiku 4.5', 200000, 0.001,   0.005),
    ('gpt-5',            'openai',    'GPT-5',            128000, 0.00125, 0.010)
ON CONFLICT (model_id) DO NOTHING;

-- Cập nhật danh sách gợi ý trên catalog provider để màn /settings/ai
-- (L6) hiện đúng thế hệ hiện tại. default_models chỉ là gợi ý UI —
-- nguồn sự thật để validate vẫn là llm_models.
UPDATE llm_providers
   SET default_models = '["claude-opus-5", "claude-sonnet-5", "claude-haiku-4-5"]'::jsonb
 WHERE provider_key = 'anthropic';

UPDATE llm_providers
   SET default_models = '["gpt-5", "gpt-4o"]'::jsonb
 WHERE provider_key = 'openai';


-- ─── 2. base_url override theo tenant ────────────────────────────────

ALTER TABLE tenant_llm_api_keys
    ADD COLUMN IF NOT EXISTS base_url_override TEXT;

COMMENT ON COLUMN tenant_llm_api_keys.base_url_override IS
    'Endpoint riêng của tenant (Azure OpenAI / OpenRouter / vLLM). '
    'NULL ⇒ dùng llm_providers.base_url. Không có dấu / ở cuối.';

-- Chặn nhầm lẫn thường gặp: dán cả đường dẫn /v1/chat/completions vào
-- đây, hoặc dán http:// ra internet công cộng. Adapter tự nối path.
ALTER TABLE tenant_llm_api_keys
    DROP CONSTRAINT IF EXISTS chk_tenant_llm_base_url;
ALTER TABLE tenant_llm_api_keys
    ADD  CONSTRAINT chk_tenant_llm_base_url CHECK (
        base_url_override IS NULL
        OR (base_url_override ~ '^https?://[^/]+' AND base_url_override !~ '/$')
    );

COMMIT;
