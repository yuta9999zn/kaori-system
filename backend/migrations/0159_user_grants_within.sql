-- 0159 · Quản lý doanh nghiệp chỉ đụng tài khoản đang chờ nằm trọn trong phạm vi của mình (D26, PLAN-B63 mục 3).
--
-- Token lời mời của một tài khoản đang chờ kích hoạt MỌI quyền của tài khoản
-- đó. Nên chỉ người quản lý có quyền đầy đủ ở mọi pháp nhân mà tài khoản có
-- quyền mới được cấp thêm quyền hoặc phát lại lời mời: người cầm token không
-- bao giờ mở được quyền mà chính họ không tự cấp được.
--
-- RLS che grant ở pháp nhân ngoài phạm vi người gọi, nên kiểm bằng một hàm
-- SECURITY DEFINER chỉ trả đúng hoặc sai, không lộ mã pháp nhân nào. Hàm chỉ
-- trả đúng cho người dùng cùng workspace với người gọi, và chỉ coi một pháp
-- nhân là "trong tập" khi nó cũng nằm trong phạm vi của phiên
-- (`kaori_enterprise_scope()`): truyền mảng tuỳ ý không dò được grant ngoài
-- phạm vi.
--
-- Hàm này chưa đủ một mình: tài khoản chờ không còn grant nào thì trả đúng với
-- mọi tập. Nên bên gọi còn đòi lời mời đang mở phải do chính người gọi phát
-- (`ensure_own_invitation` ở kaori-admin): người cầm token luôn là người cấp quyền.

CREATE FUNCTION kaori_user_grants_within(p_user uuid, p_enterprises uuid[]) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER AS
$$
    SELECT EXISTS (
               SELECT 1 FROM users u
                WHERE u.id = p_user AND (kaori_is_admin() OR u.workspace_id::text = kaori_workspace()))
       AND NOT EXISTS (
               SELECT 1 FROM user_enterprise_grants g
                WHERE g.user_id = p_user AND g.revoked_at IS NULL
                  AND NOT (g.enterprise_id = ANY (coalesce(p_enterprises, '{}'))
                           AND (kaori_is_admin() OR g.enterprise_id = ANY (kaori_enterprise_scope()))))
$$;

DO $$
BEGIN
    EXECUTE format('ALTER FUNCTION kaori_user_grants_within(uuid, uuid[]) SET search_path = %s',
                   format('pg_catalog, %I, pg_temp', current_schema()));
END $$;
REVOKE ALL ON FUNCTION kaori_user_grants_within(uuid, uuid[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kaori_user_grants_within(uuid, uuid[]) TO kaori_app;
