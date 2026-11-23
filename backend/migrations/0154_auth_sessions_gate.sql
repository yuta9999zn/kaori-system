-- 0154 · Xác thực (BASE B2): cổng phiên chạy ở mỗi request, kiểm đồng ý chính
-- sách theo SRS-CONSENT, cột cho MFA TOTP.
--
-- Mỗi request đã đăng nhập gọi `kaori_session_state(sid)` đúng một câu lệnh.
-- Nhờ vậy đăng xuất, khoá tài khoản và phát hành chính sách mới có hiệu lực
-- ngay, không chờ access token hết hạn (SRS-CONSENT mục 7, tiêu chí 3).
--
-- Hai hàm dưới đây là SECURITY DEFINER: chạy bằng quyền chủ bảng nên đọc được
-- `auth_sessions` (chỉ quản trị) mà tài khoản ứng dụng không cần quyền quản
-- trị. Chúng chỉ trả trạng thái, không trả dòng dữ liệu nào.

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
-- Pháp nhân đang làm việc của phiên (NULL với nhân viên Kaori).
ALTER TABLE auth_sessions ADD COLUMN enterprise_id uuid REFERENCES enterprises(id);
-- Phiên đã qua MFA; giữ nguyên qua các lần xoay refresh token.
ALTER TABLE auth_sessions ADD COLUMN mfa_verified boolean NOT NULL DEFAULT false;
CREATE INDEX auth_sessions_active_family_idx ON auth_sessions (family_id) WHERE revoked_at IS NULL;

-- ---------------------------------------------------------------- đồng ý chính sách
-- Văn bản bắt buộc mà chủ thể chưa đồng ý bản hiện hành (SRS-CONSENT CS-01, CS-06).
--
-- Với mỗi văn bản bắt buộc áp cho đối tượng: mốc là phiên bản mới nhất ĐÃ có
-- hiệu lực mà bắt đồng ý lại (hoặc phiên bản đầu tiên nếu chưa bản nào bắt).
-- Chủ thể đạt khi hành động gần nhất của họ trên văn bản đó là `grant`, cho
-- một phiên bản có hiệu lực từ mốc trở đi. Sửa biên tập (không bắt đồng ý lại)
-- không dời mốc. Rút lại (`withdraw`) làm hành động gần nhất không còn là `grant`.
CREATE OR REPLACE FUNCTION kaori_policy_pending(p_kind text, p_subject uuid) RETURNS SETOF uuid
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path FROM CURRENT AS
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

-- Trạng thái một phiên: 'active' | 'consent_required' | 'revoked'.
-- 'revoked' khi không còn refresh token nào sống trong họ (đăng xuất, bị thu
-- hồi, hết hạn) hoặc tài khoản không còn ở trạng thái hoạt động.
CREATE OR REPLACE FUNCTION kaori_session_state(p_session uuid) RETURNS text
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path FROM CURRENT AS
$$
    WITH s AS (
        SELECT subject_kind, subject_id
          FROM auth_sessions
         WHERE family_id = p_session AND revoked_at IS NULL AND expires_at > now()
         LIMIT 1
    ), st AS (
        SELECT s.subject_kind, s.subject_id,
               CASE s.subject_kind
                   WHEN 'user' THEN (SELECT u.status FROM users u WHERE u.id = s.subject_id)
                   ELSE (SELECT a.status FROM platform_admins a WHERE a.id = s.subject_id)
               END AS status
          FROM s
    )
    SELECT coalesce((
        SELECT CASE
                   WHEN st.status IS DISTINCT FROM 'active' THEN 'revoked'
                   WHEN EXISTS (SELECT 1 FROM kaori_policy_pending(st.subject_kind, st.subject_id)) THEN 'consent_required'
                   ELSE 'active'
               END
          FROM st), 'revoked')
$$;

REVOKE ALL ON FUNCTION kaori_policy_pending(text, uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION kaori_session_state(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kaori_policy_pending(text, uuid) TO kaori_app;
GRANT EXECUTE ON FUNCTION kaori_session_state(uuid) TO kaori_app;
