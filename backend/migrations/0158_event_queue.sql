-- 0158 · Hàng đợi sự kiện thay Kafka (BASE B4d, quyết định R3).
--
-- Hệ thống cũ dùng Kafka như bộ kích hoạt việc nền, có phát tới nhiều nơi
-- (một sự kiện, nhiều nhóm người nhận). Bảng `job_queue` (0152) đảm nhận việc
-- đó trong Postgres, thêm:
--
-- 1. `lease_id`: mã thuê của lần giao gần nhất. Báo xong hoặc báo lỗi phải
--    đúng mã: worker đã hết hạn giữ việc không xoá được việc vừa giao lại cho
--    worker khác.
-- 2. `dedupe_key`: khoá chống trùng, theo tenant. Cùng `(tenant_id, kind, dedupe_key)` thì không xếp
--    thêm; sự kiện phát lại (thử lại, phát hai lần) không sinh việc trùng.
-- 3. `kaori_enqueue(...)`: xếp việc TRONG giao dịch của người gọi, kể cả giao
--    dịch tenant. Ghi dữ liệu và phát sự kiện cùng commit hoặc cùng huỷ
--    (outbox giao dịch); Kafka cũ làm mất sự kiện khi bước phát lỗi.

ALTER TABLE job_queue ADD COLUMN IF NOT EXISTS lease_id uuid;
ALTER TABLE job_queue ADD COLUMN IF NOT EXISTS dedupe_key text
    CHECK (dedupe_key IS NULL OR length(btrim(dedupe_key)) BETWEEN 1 AND 300);

CREATE UNIQUE INDEX IF NOT EXISTS job_queue_dedupe_uq ON job_queue (tenant_id, kind, dedupe_key)
    WHERE dedupe_key IS NOT NULL;

-- Xếp một việc. Giao dịch tenant chỉ xếp được việc của chính pháp nhân đang
-- làm việc (`app.enterprise_id`); giao dịch quản trị xếp cho mọi tenant.
-- Trùng `(tenant_id, kind, dedupe_key)` thì trả mã của việc đã có, không xếp thêm.
-- Mã việc do ứng dụng sinh (UUIDv7, K-21).
CREATE OR REPLACE FUNCTION kaori_enqueue(
    p_id uuid, p_tenant text, p_kind text, p_payload jsonb, p_dedupe text, p_delay_s double precision, p_max_attempts integer
) RETURNS uuid
LANGUAGE plpgsql SECURITY DEFINER AS $$
DECLARE
    v_id uuid;
BEGIN
    IF p_tenant IS NULL OR length(btrim(p_tenant)) = 0 OR p_kind IS NULL OR length(btrim(p_kind)) = 0 THEN
        RAISE EXCEPTION 'việc phải có tenant và loại việc' USING ERRCODE = '22023';
    END IF;
    IF NOT kaori_is_admin()
       AND p_tenant IS DISTINCT FROM nullif(current_setting('app.enterprise_id', true), '') THEN
        RAISE EXCEPTION 'giao dịch tenant chỉ xếp việc cho pháp nhân đang làm việc' USING ERRCODE = '42501';
    END IF;
    INSERT INTO job_queue (id, tenant_id, kind, payload, max_attempts, visible_at, dedupe_key)
    VALUES (p_id, p_tenant, p_kind, p_payload, greatest(p_max_attempts, 1),
            now() + make_interval(secs => greatest(coalesce(p_delay_s, 0), 0)), p_dedupe)
    ON CONFLICT (tenant_id, kind, dedupe_key) WHERE dedupe_key IS NOT NULL DO NOTHING
    RETURNING id INTO v_id;
    IF v_id IS NULL THEN
        SELECT id INTO v_id FROM job_queue WHERE tenant_id = p_tenant AND kind = p_kind AND dedupe_key = p_dedupe;
    END IF;
    RETURN v_id;
END $$;

DO $$
DECLARE
    sp text := format('pg_catalog, %I, pg_temp', current_schema());
BEGIN
    EXECUTE format('ALTER FUNCTION kaori_enqueue(uuid, text, text, jsonb, text, double precision, integer) SET search_path = %s', sp);
    REVOKE ALL ON FUNCTION kaori_enqueue(uuid, text, text, jsonb, text, double precision, integer) FROM PUBLIC;
END $$;

GRANT EXECUTE ON FUNCTION kaori_enqueue(uuid, text, text, jsonb, text, double precision, integer) TO kaori_app;
