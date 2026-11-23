-- 0155 · Tách tài khoản cơ sở dữ liệu cho việc xuyên tenant (quyết định D8, BASE).
--
-- Trước đây một phiên được coi là quản trị chỉ cần biến `app.is_admin = 'true'`,
-- biến mà bất kỳ phiên nào cũng tự đặt được. Từ nay phải thêm điều kiện tài
-- khoản ĐĂNG NHẬP (session_user) thuộc vai `kaori_admin`. Tài khoản ứng dụng
-- `kaori_app` không thuộc vai này, nên dù tự đặt biến cũng không đọc được gì
-- ngoài phạm vi của mình.
--
-- Tài khoản đăng nhập cho kho quản trị do vận hành tạo, ngoài migration:
--   CREATE ROLE kaori_admin_app LOGIN PASSWORD '...' NOSUPERUSER NOBYPASSRLS IN ROLE kaori_admin;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'kaori_admin') THEN
        CREATE ROLE kaori_admin NOLOGIN NOSUPERUSER NOBYPASSRLS;
    END IF;
END $$;

-- Vai quản trị có mọi quyền trên bảng mà tài khoản ứng dụng có; RLS phân biệt hai bên.
GRANT kaori_app TO kaori_admin;

-- session_user, không phải current_user: bên trong hàm SECURITY DEFINER
-- current_user là chủ hàm.
CREATE OR REPLACE FUNCTION kaori_is_admin() RETURNS boolean
    LANGUAGE sql STABLE AS
$$ SELECT coalesce(current_setting('app.is_admin', true), '') = 'true'
          AND pg_has_role(session_user, 'kaori_admin', 'MEMBER') $$;

-- Hàng đợi việc (0152) viết trước khi có hàm trên: đổi sang cùng một điều kiện.
DROP POLICY IF EXISTS job_queue_admin_only ON job_queue;
CREATE POLICY job_queue_admin_only ON job_queue
    USING (kaori_is_admin())
    WITH CHECK (kaori_is_admin());
