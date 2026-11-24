-- Mẫu đúng, kèm view security_invoker và chính sách RESTRICTIVE: testkit không báo gì.
CREATE TABLE demo_t (id uuid PRIMARY KEY, enterprise_id uuid NOT NULL, owner_enterprise_id uuid);
ALTER TABLE demo_t ENABLE ROW LEVEL SECURITY;
CREATE POLICY demo_t_scope ON demo_t
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
CREATE POLICY demo_t_only_open ON demo_t AS RESTRICTIVE USING (true);
CREATE VIEW demo_open WITH (security_invoker = true) AS SELECT * FROM demo_t;
