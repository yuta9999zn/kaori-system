-- Bảng không mang tiền tố module, không có enterprise_id: testkit phải bắt.
CREATE TABLE stray_things (id uuid PRIMARY KEY);
ALTER TABLE stray_things ENABLE ROW LEVEL SECURITY;
