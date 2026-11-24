-- Module mẫu `sample` (BASE B5): một bảng mục có tên, ghi chú, trạng thái.
--
-- Quy ước cho mọi bảng của module (testkit kiểm trên Postgres):
--   tên bắt đầu bằng `<tên module>_`; có `enterprise_id uuid NOT NULL`;
--   bật RLS với chính sách so `enterprise_id` với phạm vi pháp nhân của phiên
--   (`kaori_enterprise_scope()`), cả khi đọc (USING) lẫn khi ghi (WITH CHECK).
-- Mã định danh do ứng dụng sinh (UUIDv7, K-21). Tiền, tỉ lệ: K-9.

CREATE TABLE sample_items (
    id            uuid PRIMARY KEY,
    enterprise_id uuid NOT NULL REFERENCES enterprises (id),
    name          text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 200),
    note          text CHECK (note IS NULL OR length(note) <= 2000),
    status        text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'done')),
    created_by    uuid NOT NULL REFERENCES users (id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now()
);

-- Danh sách mới nhất trước, phân trang theo `id` (UUIDv7 tăng theo thời gian).
CREATE INDEX sample_items_list_idx ON sample_items (enterprise_id, id DESC);

CREATE TRIGGER sample_items_touch BEFORE UPDATE ON sample_items
    FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();

ALTER TABLE sample_items ENABLE ROW LEVEL SECURITY;
CREATE POLICY sample_items_scope ON sample_items
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

GRANT SELECT, INSERT, UPDATE, DELETE ON sample_items TO kaori_app;
