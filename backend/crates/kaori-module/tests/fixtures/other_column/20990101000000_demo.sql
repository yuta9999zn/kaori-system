-- Lọc theo cột khác có đuôi trùng tên: testkit phải bắt.
CREATE TABLE demo_t (id uuid PRIMARY KEY, enterprise_id uuid NOT NULL, owner_enterprise_id uuid);
ALTER TABLE demo_t ENABLE ROW LEVEL SECURITY;
CREATE POLICY demo_t_scope ON demo_t USING (owner_enterprise_id = ANY (kaori_enterprise_scope()));
