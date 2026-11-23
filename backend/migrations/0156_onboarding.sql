-- 0156 · Đưa doanh nghiệp vào dùng (BASE B3): lời mời, gán nhân viên Kaori vào
-- workspace (D9), hai văn bản chính sách bắt buộc.

-- ---------------------------------------------------------------- nhân viên Kaori
-- Nhân viên được mời có trạng thái 'invited' cho tới khi nhận lời mời và đặt mật khẩu.
ALTER TABLE platform_admins DROP CONSTRAINT platform_admins_status_check;
ALTER TABLE platform_admins ADD CONSTRAINT platform_admins_status_check
    CHECK (status IN ('invited', 'active', 'disabled'));

-- D9: nhân viên (trừ SUPER_ADMIN) chỉ thấy workspace được gán.
CREATE TABLE platform_admin_workspaces (
    admin_id      uuid        NOT NULL REFERENCES platform_admins(id),
    workspace_id  uuid        NOT NULL REFERENCES workspaces(id),
    granted_by    uuid,
    granted_at    timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (admin_id, workspace_id)
);
CREATE INDEX platform_admin_workspaces_ws_idx ON platform_admin_workspaces (workspace_id);
ALTER TABLE platform_admin_workspaces ENABLE ROW LEVEL SECURITY;
CREATE POLICY platform_admin_workspaces_admin ON platform_admin_workspaces
    USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());

-- ---------------------------------------------------------------- lời mời
-- Một lời mời (hoặc một lần đặt lại mật khẩu) là một token dùng một lần. Chỉ
-- lưu băm SHA-256; token gốc chỉ người nhận giữ.
CREATE TABLE invitations (
    id               uuid        PRIMARY KEY,
    subject_kind     text        NOT NULL CHECK (subject_kind IN ('user', 'platform_admin')),
    subject_id       uuid        NOT NULL,
    -- NULL với nhân viên Kaori.
    workspace_id     uuid        REFERENCES workspaces(id),
    purpose          text        NOT NULL CHECK (purpose IN ('invite', 'reset')),
    token_hash       text        NOT NULL UNIQUE CHECK (token_hash ~ '^[0-9a-f]{64}$'),
    expires_at       timestamptz NOT NULL,
    used_at          timestamptz,
    revoked_at       timestamptz,
    created_by_kind  text        NOT NULL CHECK (created_by_kind IN ('user', 'platform_admin', 'system')),
    created_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    CHECK ((subject_kind = 'user') = (workspace_id IS NOT NULL))
);
-- Mỗi chủ thể chỉ có một token mở cho mỗi mục đích: hai lần phát đồng thời
-- thì một lần thất bại thay vì để lại hai đường vào.
CREATE UNIQUE INDEX invitations_one_open_uq ON invitations (subject_kind, subject_id, purpose)
    WHERE used_at IS NULL AND revoked_at IS NULL;
ALTER TABLE invitations ENABLE ROW LEVEL SECURITY;
-- Quản lý của doanh nghiệp mời nhân viên trong workspace của mình (qua TenantTx).
CREATE POLICY invitations_workspace ON invitations
    USING (kaori_is_admin() OR workspace_id::text = kaori_workspace())
    WITH CHECK (kaori_is_admin() OR workspace_id::text = kaori_workspace());

GRANT SELECT, INSERT, UPDATE ON invitations, platform_admin_workspaces TO kaori_app;
GRANT DELETE ON platform_admin_workspaces TO kaori_app;

-- ---------------------------------------------------------------- chính sách
-- Hai văn bản bắt buộc với mọi tài khoản (SRS-CONSENT mục 2). Chỉ gieo văn bản;
-- nội dung từng phiên bản do SUPER_ADMIN phát hành qua API.
INSERT INTO policy_documents (id, code, title, audience, required) VALUES
    ('01930000-0000-7000-8000-00000000a001', 'terms', 'Điều khoản sử dụng', 'all', true),
    ('01930000-0000-7000-8000-00000000a002', 'privacy', 'Chính sách quyền riêng tư', 'all', true)
ON CONFLICT (code) DO NOTHING;
