-- Bảng thiếu RLS: testkit phải bắt.
CREATE TABLE demo_open (id uuid PRIMARY KEY, enterprise_id uuid NOT NULL);
GRANT SELECT ON demo_open TO kaori_app;
