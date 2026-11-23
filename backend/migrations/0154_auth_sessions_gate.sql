-- 0154 · Xác thực (BASE B2): cổng phiên chạy ở mỗi request, kiểm đồng ý chính
-- sách theo SRS-CONSENT, cột cho MFA TOTP.
--
-- Mỗi request đã đăng nhập gọi `kaori_session_state(sid)` đúng một câu lệnh.
-- Nhờ vậy đăng xuất, khoá tài khoản và phát hành chính sách mới có hiệu lực
-- ngay, không chờ access token hết hạn (SRS-CONSENT mục 7, tiêu chí 3).
--
-- Các hàm dưới đây là SECURITY DEFINER: chạy bằng quyền chủ bảng nên đọc được
-- `auth_sessions` mà không cần mở giao dịch quản trị ở mỗi request. Chúng chỉ
-- trả trạng thái, không trả dòng dữ liệu nào. search_path của chúng được ghim
-- tường minh với `pg_temp` ĐỨNG CUỐI (cuối tệp): nếu không, một phiên chạy
-- được SQL có thể tạo bảng tạm trùng tên để hàm chạy mã của nó bằng quyền chủ.

-- ---------------------------------------------------------------- MFA
-- Bí mật đang chờ xác nhận khi bật MFA; chỉ chuyển sang `mfa_secret_enc` khi
-- người dùng nhập đúng mã đầu tiên.
ALTER TABLE users ADD COLUMN mfa_pending_enc text;
ALTER TABLE platform_admins ADD COLUMN mfa_pending_enc text;
-- Bước thời gian (30 giây) của mã TOTP dùng gần nhất: một mã chỉ dùng được một lần.
ALTER TABLE users ADD COLUMN mfa_last_step bigint;
ALTER TABLE platform_admins ADD COLUMN mfa_last_step bigint;

-- ---------------------------------------------------------------- phiên
-- Một phiên đăng nhập là một họ token (`family_id`); mỗi dòng là một refresh
-- token. Access token mang `family_id` làm mã phiên, nên xoay refresh token
-- không làm access token đang dùng mất hiệu lực.
-- Phiên bản quyền: tăng mỗi khi quyền của tài khoản đổi (cấp, thu hồi, đổi vai,
-- pháp nhân bị đình chỉ). Token mang phiên bản lúc cấp; lệch thì token cũ phải
-- làm mới, nên thu hồi quyền có hiệu lực ngay chứ không chờ token hết hạn.
ALTER TABLE users ADD COLUMN authz_epoch bigint NOT NULL DEFAULT 0;
ALTER TABLE platform_admins ADD COLUMN authz_epoch bigint NOT NULL DEFAULT 0;

-- Pháp nhân đang làm việc của phiên (NULL với nhân viên Kaori).
ALTER TABLE auth_sessions ADD COLUMN enterprise_id uuid REFERENCES enterprises(id);
-- Phiên đã qua MFA; giữ nguyên qua các lần xoay refresh token.
ALTER TABLE auth_sessions ADD COLUMN mfa_verified boolean NOT NULL DEFAULT false;
CREATE INDEX auth_sessions_active_family_idx ON auth_sessions (family_id) WHERE revoked_at IS NULL;

-- ---------------------------------------------------------------- phiên bản quyền
CREATE OR REPLACE FUNCTION kaori_bump_grant_epoch() RETURNS trigger
    LANGUAGE plpgsql SECURITY DEFINER AS
$$ BEGIN
    UPDATE users SET authz_epoch = authz_epoch + 1
     WHERE id = NEW.user_id OR (TG_OP = 'UPDATE' AND id = OLD.user_id);
    RETURN NULL;
END $$;
CREATE TRIGGER user_enterprise_grants_epoch AFTER INSERT OR UPDATE ON user_enterprise_grants
    FOR EACH ROW EXECUTE FUNCTION kaori_bump_grant_epoch();

CREATE OR REPLACE FUNCTION kaori_bump_enterprise_epoch() RETURNS trigger
    LANGUAGE plpgsql SECURITY DEFINER AS
$$ BEGIN
    IF NEW.status IS DISTINCT FROM OLD.status THEN
        UPDATE users SET authz_epoch = authz_epoch + 1
         WHERE id IN (SELECT user_id FROM user_enterprise_grants WHERE enterprise_id = NEW.id);
    END IF;
    RETURN NULL;
END $$;
CREATE TRIGGER enterprises_epoch AFTER UPDATE OF status ON enterprises
    FOR EACH ROW EXECUTE FUNCTION kaori_bump_enterprise_epoch();

CREATE OR REPLACE FUNCTION kaori_bump_admin_epoch() RETURNS trigger
    LANGUAGE plpgsql AS
$$ BEGIN
    IF NEW.role IS DISTINCT FROM OLD.role THEN
        NEW.authz_epoch := OLD.authz_epoch + 1;
    END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER platform_admins_epoch BEFORE UPDATE OF role ON platform_admins
    FOR EACH ROW EXECUTE FUNCTION kaori_bump_admin_epoch();

-- ---------------------------------------------------------------- đồng ý chính sách
-- Văn bản bắt buộc mà chủ thể chưa đồng ý bản hiện hành (SRS-CONSENT CS-01, CS-06).
--
-- Với mỗi văn bản bắt buộc áp cho đối tượng: mốc là phiên bản mới nhất ĐÃ có
-- hiệu lực mà bắt đồng ý lại (hoặc phiên bản đầu tiên nếu chưa bản nào bắt).
-- Chủ thể đạt khi hành động gần nhất của họ trên văn bản đó là `grant`, cho
-- một phiên bản có hiệu lực từ mốc trở đi. Sửa biên tập (không bắt đồng ý lại)
-- không dời mốc. Rút lại (`withdraw`) làm hành động gần nhất không còn là `grant`.
--
-- Bản nội bộ không cấp cho ai; tài khoản ứng dụng gọi bản bọc bên dưới, chỉ
-- trả kết quả trong giao dịch quản trị.
CREATE OR REPLACE FUNCTION kaori_policy_pending_internal(p_kind text, p_subject uuid) RETURNS SETOF uuid
    LANGUAGE sql STABLE SECURITY DEFINER AS
$$
    WITH docs AS (
        SELECT d.id
          FROM policy_documents d
         WHERE d.required
           AND d.audience IN ('all', CASE p_kind WHEN 'user' THEN 'enterprise' ELSE 'platform' END)
    ), mark AS (
        SELECT v.document_id,
               coalesce(max(v.effective_at) FILTER (WHERE v.requires_reconsent), min(v.effective_at)) AS since
          FROM policy_versions v
          JOIN docs ON docs.id = v.document_id
         WHERE v.effective_at <= now()
         GROUP BY v.document_id
    ), last_action AS (
        SELECT DISTINCT ON (v.document_id) v.document_id, c.action, v.effective_at
          FROM user_policy_consents c
          JOIN policy_versions v ON v.id = c.policy_version_id
         WHERE c.subject_kind = p_kind AND c.subject_id = p_subject
         ORDER BY v.document_id, c.created_at DESC, c.id DESC
    )
    SELECT m.document_id
      FROM mark m
      LEFT JOIN last_action a ON a.document_id = m.document_id
     WHERE a.action IS DISTINCT FROM 'grant' OR a.effective_at < m.since
$$;

CREATE OR REPLACE FUNCTION kaori_policy_pending(p_kind text, p_subject uuid) RETURNS SETOF uuid
    LANGUAGE sql STABLE SECURITY DEFINER AS
$$ SELECT d FROM kaori_policy_pending_internal(p_kind, p_subject) AS d WHERE kaori_is_admin() $$;

-- Trạng thái một phiên: 'active' | 'consent_required' | 'stale' | 'revoked'.
-- 'revoked': không còn refresh token nào sống trong họ (đăng xuất, bị thu hồi,
--   hết hạn), tài khoản hoặc workspace không còn hoạt động.
-- 'stale': quyền của tài khoản đã đổi sau khi token được cấp (`p_epoch` lệch);
--   máy khách làm mới token để nhận quyền mới.
CREATE OR REPLACE FUNCTION kaori_session_state(p_session uuid, p_epoch bigint) RETURNS text
    LANGUAGE sql STABLE SECURITY DEFINER AS
$$
    WITH s AS (
        SELECT subject_kind, subject_id
          FROM auth_sessions
         WHERE family_id = p_session AND revoked_at IS NULL AND expires_at > now()
         LIMIT 1
    ), st AS (
        SELECT s.subject_kind, s.subject_id, x.status, x.epoch
          FROM s
          LEFT JOIN LATERAL (
              SELECT u.status, u.authz_epoch AS epoch
                FROM users u JOIN workspaces w ON w.id = u.workspace_id
               WHERE s.subject_kind = 'user' AND u.id = s.subject_id AND w.status = 'active'
              UNION ALL
              SELECT a.status, a.authz_epoch
                FROM platform_admins a
               WHERE s.subject_kind = 'platform_admin' AND a.id = s.subject_id
          ) x ON true
    )
    SELECT coalesce((
        SELECT CASE
                   WHEN st.status IS DISTINCT FROM 'active' THEN 'revoked'
                   WHEN st.epoch IS DISTINCT FROM p_epoch THEN 'stale'
                   WHEN EXISTS (SELECT 1 FROM kaori_policy_pending_internal(st.subject_kind, st.subject_id)) THEN 'consent_required'
                   ELSE 'active'
               END
          FROM st), 'revoked')
$$;

-- Ghim search_path: schema chứa bảng (schema hiện hành lúc chạy migration),
-- rồi `pg_temp` cuối cùng để bảng tạm không bao giờ che bảng thật.
DO $$
DECLARE
    sp text := format('pg_catalog, %I, pg_temp', current_schema());
    f text;
BEGIN
    FOREACH f IN ARRAY ARRAY[
        'kaori_policy_pending_internal(text, uuid)',
        'kaori_policy_pending(text, uuid)',
        'kaori_session_state(uuid, bigint)',
        'kaori_bump_grant_epoch()',
        'kaori_bump_enterprise_epoch()'
    ] LOOP
        EXECUTE format('ALTER FUNCTION %s SET search_path = %s', f, sp);
        EXECUTE format('REVOKE ALL ON FUNCTION %s FROM PUBLIC', f);
    END LOOP;
END $$;

GRANT EXECUTE ON FUNCTION kaori_policy_pending(text, uuid) TO kaori_app;
GRANT EXECUTE ON FUNCTION kaori_session_state(uuid, bigint) TO kaori_app;
