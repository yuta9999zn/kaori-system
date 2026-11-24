-- Chính sách UPDATE cho chuyển dòng sang pháp nhân khác: testkit phải bắt.
CREATE TABLE demo_t (id uuid PRIMARY KEY, enterprise_id uuid NOT NULL, owner_enterprise_id uuid);
ALTER TABLE demo_t ENABLE ROW LEVEL SECURITY;
CREATE POLICY demo_t_scope ON demo_t
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
CREATE POLICY demo_t_move ON demo_t FOR UPDATE USING (enterprise_id = ANY (kaori_enterprise_scope())) WITH CHECK (true);
