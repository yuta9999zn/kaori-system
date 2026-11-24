-- Chính sách đúng kèm một chính sách FOR SELECT luôn đúng: testkit phải bắt.
CREATE TABLE demo_t (id uuid PRIMARY KEY, enterprise_id uuid NOT NULL, owner_enterprise_id uuid);
ALTER TABLE demo_t ENABLE ROW LEVEL SECURITY;
CREATE POLICY demo_t_scope ON demo_t
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
CREATE POLICY demo_t_read ON demo_t FOR SELECT USING (kaori_enterprise_scope() IS NOT NULL);
