-- Migration module đổi chính sách của bảng nền: testkit phải bắt.
CREATE TABLE demo_t (id uuid PRIMARY KEY, enterprise_id uuid NOT NULL, owner_enterprise_id uuid);
ALTER TABLE demo_t ENABLE ROW LEVEL SECURITY;
CREATE POLICY demo_t_scope ON demo_t
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
DROP POLICY audit_log_scope ON audit_log;
