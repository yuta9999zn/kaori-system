-- Có chính sách đúng nhưng thêm một chính sách cho phép nới lỏng: testkit phải bắt.
CREATE TABLE demo_loose (id uuid PRIMARY KEY, enterprise_id uuid NOT NULL);
ALTER TABLE demo_loose ENABLE ROW LEVEL SECURITY;
CREATE POLICY demo_loose_scope ON demo_loose
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
CREATE POLICY demo_loose_all ON demo_loose FOR SELECT USING (true);
