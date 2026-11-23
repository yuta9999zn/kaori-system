-- 0158 · Hàng đợi sự kiện thay Kafka (BASE B4d, quyết định R3).
--
-- Hệ thống cũ dùng Kafka như bộ kích hoạt việc nền, có phát tới nhiều nơi
-- (một sự kiện, nhiều nhóm người nhận). Bảng `job_queue` (0152) đảm nhận việc
-- đó trong Postgres, thêm:
--
-- 1. `lease_id`: mã thuê của lần giao gần nhất. Báo xong hoặc báo lỗi phải
--    đúng mã: worker đã hết hạn giữ việc không xoá được việc vừa giao lại cho
--    worker khác.
-- 2. `dedupe_key`: khoá chống trùng, theo tenant và loại việc. Có hiệu lực khi
--    việc còn sống (chờ hoặc đang chạy): phát lại lúc đó không sinh việc trùng.
--    Trùng với việc đã vào hàng đợi lỗi thì việc mới thay việc lỗi. Việc đã
--    xong bị xoá dòng, nên phát lại sau đó sinh việc mới: người xử lý phải
--    idempotent.
-- 3. `kaori_enqueue(...)`: xếp việc TRONG giao dịch của người gọi, kể cả giao
--    dịch tenant. Ghi dữ liệu và phát sự kiện cùng commit hoặc cùng huỷ
--    (outbox giao dịch); Kafka cũ làm mất sự kiện khi bước phát lỗi.
-- 4. Chỉ mục theo `visible_at` cho câu nhận việc và câu dọn việc hết hạn giữ.

ALTER TABLE job_queue ADD COLUMN IF NOT EXISTS lease_id uuid;
ALTER TABLE job_queue ADD COLUMN IF NOT EXISTS dedupe_key text
    CHECK (dedupe_key IS NULL OR length(btrim(dedupe_key)) BETWEEN 1 AND 300);

CREATE UNIQUE INDEX IF NOT EXISTS job_queue_dedupe_uq ON job_queue (tenant_id, kind, dedupe_key)
    WHERE dedupe_key IS NOT NULL;
CREATE INDEX IF NOT EXISTS job_queue_due_idx ON job_queue (visible_at, seq) WHERE status <> 'dead';

-- Xếp một việc. Mã lỗi riêng để ứng dụng phân biệt với lỗi quyền chung (42501):
--   KQ001 giao dịch tenant xếp việc cho pháp nhân khác pháp nhân đang làm việc;
--   KQ002 giao dịch tenant xếp việc của nền tảng (`platform.*`);
--   22023 việc sai (thiếu tenant hay loại, nội dung quá 512 KiB, hẹn quá 7 ngày).
-- Ứng dụng kiểm việc trước (256 KiB), nên các chốt ở đây là lớp phòng thủ thứ hai.
-- Số lần thử bị hạ về 1..20. Mã việc do ứng dụng sinh (UUIDv7, K-21).
CREATE OR REPLACE FUNCTION kaori_enqueue(
    p_id uuid, p_tenant text, p_kind text, p_payload jsonb, p_dedupe text, p_delay_s double precision, p_max_attempts integer
) RETURNS uuid
LANGUAGE plpgsql SECURITY DEFINER AS $$
DECLARE
    v_id uuid;
BEGIN
    IF p_tenant IS NULL OR length(btrim(p_tenant)) = 0 OR p_kind IS NULL OR length(btrim(p_kind)) = 0
       OR octet_length(coalesce(p_payload, 'null'::jsonb)::text) > 524288
       OR coalesce(p_delay_s, 0) > 7 * 24 * 3600 THEN
        RAISE EXCEPTION 'việc không hợp lệ' USING ERRCODE = '22023';
    END IF;
    IF NOT kaori_is_admin() THEN
        IF p_tenant IS DISTINCT FROM nullif(current_setting('app.enterprise_id', true), '') THEN
            RAISE EXCEPTION 'giao dịch tenant chỉ xếp việc cho pháp nhân đang làm việc' USING ERRCODE = 'KQ001';
        END IF;
        IF p_kind LIKE 'platform.%' THEN
            RAISE EXCEPTION 'giao dịch tenant không xếp việc của nền tảng' USING ERRCODE = 'KQ002';
        END IF;
    END IF;
    IF p_dedupe IS NOT NULL THEN
        -- Việc lỗi cùng khoá: việc mới thay nó.
        DELETE FROM job_queue
         WHERE tenant_id = p_tenant AND kind = p_kind AND dedupe_key = p_dedupe AND status = 'dead';
    END IF;
    -- Lặp: việc trùng khoá có thể vừa xong (bị xoá) giữa INSERT và SELECT.
    LOOP
        INSERT INTO job_queue (id, tenant_id, kind, payload, max_attempts, visible_at, dedupe_key)
        VALUES (p_id, p_tenant, p_kind, p_payload, least(greatest(coalesce(p_max_attempts, 1), 1), 20),
                now() + make_interval(secs => greatest(coalesce(p_delay_s, 0), 0)), p_dedupe)
        ON CONFLICT (tenant_id, kind, dedupe_key) WHERE dedupe_key IS NOT NULL DO NOTHING
        RETURNING id INTO v_id;
        IF v_id IS NOT NULL THEN
            RETURN v_id;
        END IF;
        SELECT id INTO v_id FROM job_queue
         WHERE tenant_id = p_tenant AND kind = p_kind AND dedupe_key = p_dedupe;
        IF v_id IS NOT NULL THEN
            RETURN v_id;
        END IF;
    END LOOP;
END $$;

DO $$
DECLARE
    sp text := format('pg_catalog, %I, pg_temp', current_schema());
BEGIN
    EXECUTE format('ALTER FUNCTION kaori_enqueue(uuid, text, text, jsonb, text, double precision, integer) SET search_path = %s', sp);
    REVOKE ALL ON FUNCTION kaori_enqueue(uuid, text, text, jsonb, text, double precision, integer) FROM PUBLIC;
END $$;

GRANT EXECUTE ON FUNCTION kaori_enqueue(uuid, text, text, jsonb, text, double precision, integer) TO kaori_app;
