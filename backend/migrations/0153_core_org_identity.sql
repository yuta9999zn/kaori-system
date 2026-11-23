-- 0153 · Schema lõi của nền (BASE mục 4, CR-011): tổ chức nhiều pháp nhân,
-- danh tính, đồng ý chính sách, phiên, nhật ký kiểm toán, chống gửi trùng.
--
-- Cách ly: mọi bảng của doanh nghiệp so `enterprise_id` với PHẠM VI PHÁP NHÂN
-- của phiên (`app.enterprise_scope`, danh sách mã cách nhau bằng dấu phẩy, do
-- `TenantTx` của kaori-db đặt). Biến rỗng hoặc chưa đặt → không thấy dòng nào,
-- không ném lỗi. Bảng theo workspace so dạng chữ với `app.workspace_id`.
-- Quản trị nền tảng và việc nền đi qua `app.is_admin = 'true'` (`AdminTx`).
--
-- Mã định danh do ứng dụng sinh (UUIDv7, K-21). Số tiền, tỉ lệ: K-9 (chưa có ở bảng lõi).

-- ---------------------------------------------------------------- hàm dùng chung

CREATE OR REPLACE FUNCTION kaori_enterprise_scope() RETURNS uuid[]
    LANGUAGE sql STABLE AS
$$ SELECT coalesce(string_to_array(nullif(current_setting('app.enterprise_scope', true), ''), ',')::uuid[], '{}'::uuid[]) $$;

CREATE OR REPLACE FUNCTION kaori_is_admin() RETURNS boolean
    LANGUAGE sql STABLE AS
$$ SELECT coalesce(current_setting('app.is_admin', true), '') = 'true' $$;

CREATE OR REPLACE FUNCTION kaori_workspace() RETURNS text
    LANGUAGE sql STABLE AS
$$ SELECT coalesce(current_setting('app.workspace_id', true), '') $$;

-- Bảng chỉ ghi thêm (K-2, K-6, SRS-CONSENT CS-05, CS-07): chặn sửa và xoá.
CREATE OR REPLACE FUNCTION kaori_block_mutation() RETURNS trigger
    LANGUAGE plpgsql AS
$$ BEGIN
    RAISE EXCEPTION '% chỉ ghi thêm, không sửa hay xoá (%)', TG_TABLE_NAME, TG_OP
        USING ERRCODE = 'insufficient_privilege';
END $$;

CREATE OR REPLACE FUNCTION kaori_touch_updated_at() RETURNS trigger
    LANGUAGE plpgsql AS
$$ BEGIN NEW.updated_at := now(); RETURN NEW; END $$;

-- ---------------------------------------------------------------- tổ chức

CREATE TABLE workspaces (
    id          uuid        PRIMARY KEY,
    name        text        NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 200),
    status      text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended', 'closed')),
    home_cell   text        NOT NULL DEFAULT 'local',
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE enterprises (
    id                    uuid        PRIMARY KEY,
    workspace_id          uuid        NOT NULL REFERENCES workspaces(id),
    parent_enterprise_id  uuid        REFERENCES enterprises(id),
    legal_name            text        NOT NULL CHECK (length(btrim(legal_name)) BETWEEN 1 AND 300),
    short_name            text,
    tax_code              text,
    country_code          text        NOT NULL CHECK (country_code ~ '^[A-Z]{2}$'),
    home_cell             text        NOT NULL DEFAULT 'local',
    base_currency         text        NOT NULL CHECK (base_currency ~ '^[A-Z]{3}$'),
    locale                text        NOT NULL DEFAULT 'vi-VN',
    timezone              text        NOT NULL DEFAULT 'Asia/Ho_Chi_Minh',
    status                text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended', 'closed')),
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now(),
    CHECK (parent_enterprise_id IS DISTINCT FROM id)
);
CREATE INDEX enterprises_workspace_idx ON enterprises (workspace_id);
CREATE UNIQUE INDEX enterprises_tax_code_uq ON enterprises (workspace_id, tax_code) WHERE tax_code IS NOT NULL;

CREATE TABLE branches (
    id               uuid        PRIMARY KEY,
    enterprise_id    uuid        NOT NULL REFERENCES enterprises(id),
    code             text        NOT NULL CHECK (code ~ '^[A-Za-z0-9_.-]{1,40}$'),
    name             text        NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 200),
    is_headquarters  boolean     NOT NULL DEFAULT false,
    country_code     text        NOT NULL CHECK (country_code ~ '^[A-Z]{2}$'),
    timezone         text        NOT NULL,
    locale           text        NOT NULL,
    status           text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'closed')),
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    UNIQUE (enterprise_id, code)
);
-- Mỗi pháp nhân có nhiều nhất một trụ sở.
CREATE UNIQUE INDEX branches_one_hq_uq ON branches (enterprise_id) WHERE is_headquarters;

CREATE TABLE departments (
    id                    uuid        PRIMARY KEY,
    enterprise_id         uuid        NOT NULL REFERENCES enterprises(id),
    branch_id             uuid        REFERENCES branches(id),
    parent_department_id  uuid        REFERENCES departments(id),
    code                  text        NOT NULL CHECK (code ~ '^[A-Za-z0-9_.-]{1,40}$'),
    name                  text        NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 200),
    status                text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'closed')),
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now(),
    UNIQUE (enterprise_id, code),
    CHECK (parent_department_id IS DISTINCT FROM id)
);

-- ---------------------------------------------------------------- danh tính

CREATE TABLE users (
    id              uuid        PRIMARY KEY,
    workspace_id    uuid        NOT NULL REFERENCES workspaces(id),
    -- Đăng nhập bằng email, duy nhất toàn hệ thống; luôn lưu chữ thường.
    email           text        NOT NULL UNIQUE CHECK (email = lower(email) AND email ~ '^[^@\s]+@[^@\s]+$'),
    display_name    text        NOT NULL CHECK (length(btrim(display_name)) BETWEEN 1 AND 200),
    -- NULL khi mới được mời, chưa đặt mật khẩu. Băm argon2id (PHC string).
    password_hash   text,
    locale          text        NOT NULL DEFAULT 'vi-VN',
    status          text        NOT NULL DEFAULT 'invited' CHECK (status IN ('invited', 'active', 'disabled', 'withdrawn')),
    -- Bí mật TOTP đã mã hoá bằng khoá của tenant (K-18); NULL khi chưa bật MFA.
    mfa_secret_enc  text,
    failed_logins   integer     NOT NULL DEFAULT 0 CHECK (failed_logins >= 0),
    locked_until    timestamptz,
    last_login_at   timestamptz,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX users_workspace_idx ON users (workspace_id);

CREATE TABLE user_enterprise_grants (
    id             uuid        PRIMARY KEY,
    user_id        uuid        NOT NULL REFERENCES users(id),
    enterprise_id  uuid        NOT NULL REFERENCES enterprises(id),
    role           text        NOT NULL CHECK (role IN ('MANAGER', 'OPERATOR', 'ANALYST', 'VIEWER')),
    -- Lọc thêm trong pháp nhân (ABAC): NULL = cả pháp nhân.
    branch_id      uuid        REFERENCES branches(id),
    department_id  uuid        REFERENCES departments(id),
    granted_by     uuid,
    granted_at     timestamptz NOT NULL DEFAULT now(),
    revoked_at     timestamptz
);
CREATE UNIQUE INDEX user_enterprise_grants_active_uq ON user_enterprise_grants (user_id, enterprise_id) WHERE revoked_at IS NULL;

CREATE TABLE platform_admins (
    id              uuid        PRIMARY KEY,
    email           text        NOT NULL UNIQUE CHECK (email = lower(email) AND email ~ '^[^@\s]+@[^@\s]+$'),
    display_name    text        NOT NULL CHECK (length(btrim(display_name)) BETWEEN 1 AND 200),
    password_hash   text,
    role            text        NOT NULL CHECK (role IN ('SUPER_ADMIN', 'ADMIN', 'SUPPORT', 'CSM')),
    status          text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'disabled')),
    mfa_secret_enc  text,
    failed_logins   integer     NOT NULL DEFAULT 0 CHECK (failed_logins >= 0),
    locked_until    timestamptz,
    last_login_at   timestamptz,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now()
);

-- ---------------------------------------------------------------- chính sách và sự đồng ý (SRS-CONSENT mục 4)

CREATE TABLE policy_documents (
    id        uuid    PRIMARY KEY,
    code      text    NOT NULL UNIQUE CHECK (code ~ '^[a-z][a-z0-9_]{1,40}$'),
    title     text    NOT NULL,
    audience  text    NOT NULL CHECK (audience IN ('all', 'enterprise', 'platform')),
    required  boolean NOT NULL DEFAULT true
);

CREATE TABLE policy_versions (
    id                  uuid        PRIMARY KEY,
    document_id         uuid        NOT NULL REFERENCES policy_documents(id),
    version             text        NOT NULL CHECK (version ~ '^[0-9]+(\.[0-9]+)*$'),
    language            text        NOT NULL,
    body_md             text        NOT NULL CHECK (length(body_md) > 0),
    content_sha256      text        NOT NULL CHECK (content_sha256 ~ '^[0-9a-f]{64}$'),
    effective_at        timestamptz NOT NULL,
    change_summary      text        NOT NULL DEFAULT '',
    requires_reconsent  boolean     NOT NULL DEFAULT true,
    published_at        timestamptz NOT NULL DEFAULT now(),
    published_by        uuid,
    UNIQUE (document_id, version, language)
);
-- CS-07: phiên bản đã phát hành không sửa được.
CREATE TRIGGER policy_versions_immutable BEFORE UPDATE OR DELETE ON policy_versions
    FOR EACH ROW EXECUTE FUNCTION kaori_block_mutation();

CREATE TABLE user_policy_consents (
    id                 uuid        PRIMARY KEY,
    subject_kind       text        NOT NULL CHECK (subject_kind IN ('user', 'platform_admin')),
    subject_id         uuid        NOT NULL,
    -- NULL với nhân viên Kaori.
    workspace_id       uuid        REFERENCES workspaces(id),
    policy_version_id  uuid        NOT NULL REFERENCES policy_versions(id),
    action             text        NOT NULL CHECK (action IN ('grant', 'withdraw')),
    method             text        NOT NULL CHECK (method IN ('register_form', 'first_login', 'reconsent', 'withdraw')),
    language           text        NOT NULL,
    ip                 inet,
    user_agent         text,
    created_at         timestamptz NOT NULL DEFAULT now(),
    CHECK ((subject_kind = 'user') = (workspace_id IS NOT NULL))
);
CREATE INDEX user_policy_consents_subject_idx ON user_policy_consents (subject_kind, subject_id, created_at);
-- CS-05: chỉ ghi thêm.
CREATE TRIGGER user_policy_consents_append_only BEFORE UPDATE OR DELETE ON user_policy_consents
    FOR EACH ROW EXECUTE FUNCTION kaori_block_mutation();

-- ---------------------------------------------------------------- phiên

CREATE TABLE auth_sessions (
    id                  uuid        PRIMARY KEY,
    subject_kind        text        NOT NULL CHECK (subject_kind IN ('user', 'platform_admin')),
    subject_id          uuid        NOT NULL,
    workspace_id        uuid        REFERENCES workspaces(id),
    -- Chỉ lưu băm SHA-256 của refresh token; token gốc chỉ người dùng giữ.
    refresh_token_hash  text        NOT NULL UNIQUE CHECK (refresh_token_hash ~ '^[0-9a-f]{64}$'),
    -- Cả họ token bị thu hồi khi một token cũ bị dùng lại (dấu hiệu bị đánh cắp).
    family_id           uuid        NOT NULL,
    expires_at          timestamptz NOT NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    last_used_at        timestamptz,
    revoked_at          timestamptz,
    revoked_reason      text,
    ip                  inet,
    user_agent          text
);
CREATE INDEX auth_sessions_family_idx ON auth_sessions (family_id);
CREATE INDEX auth_sessions_subject_idx ON auth_sessions (subject_kind, subject_id) WHERE revoked_at IS NULL;

-- ---------------------------------------------------------------- kiểm toán và chống gửi trùng

CREATE TABLE audit_log (
    id             uuid        PRIMARY KEY,
    occurred_at    timestamptz NOT NULL DEFAULT now(),
    workspace_id   uuid,
    enterprise_id  uuid,
    actor_kind     text        NOT NULL CHECK (actor_kind IN ('user', 'platform_admin', 'system')),
    actor_id       uuid,
    action         text        NOT NULL CHECK (action ~ '^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$'),
    target_type    text,
    target_id      text,
    outcome        text        NOT NULL CHECK (outcome IN ('success', 'denied', 'failed')),
    request_id     text,
    details        jsonb       NOT NULL DEFAULT '{}'::jsonb
);
CREATE INDEX audit_log_enterprise_idx ON audit_log (enterprise_id, occurred_at DESC);
CREATE TRIGGER audit_log_append_only BEFORE UPDATE OR DELETE ON audit_log
    FOR EACH ROW EXECUTE FUNCTION kaori_block_mutation();

CREATE TABLE idempotency_keys (
    enterprise_id    uuid        NOT NULL,
    user_id          uuid        NOT NULL,
    key              text        NOT NULL CHECK (length(key) BETWEEN 8 AND 200),
    method           text        NOT NULL,
    path             text        NOT NULL,
    request_sha256   text        NOT NULL CHECK (request_sha256 ~ '^[0-9a-f]{64}$'),
    status_code      integer,
    response_body    jsonb,
    created_at       timestamptz NOT NULL DEFAULT now(),
    expires_at       timestamptz NOT NULL,
    PRIMARY KEY (enterprise_id, user_id, key)
);
CREATE INDEX idempotency_keys_expiry_idx ON idempotency_keys (expires_at);

-- ---------------------------------------------------------------- updated_at

CREATE TRIGGER workspaces_touch BEFORE UPDATE ON workspaces FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();
CREATE TRIGGER enterprises_touch BEFORE UPDATE ON enterprises FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();
CREATE TRIGGER branches_touch BEFORE UPDATE ON branches FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();
CREATE TRIGGER departments_touch BEFORE UPDATE ON departments FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();
CREATE TRIGGER users_touch BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();
CREATE TRIGGER platform_admins_touch BEFORE UPDATE ON platform_admins FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();

-- ---------------------------------------------------------------- RLS

ALTER TABLE workspaces ENABLE ROW LEVEL SECURITY;
CREATE POLICY workspaces_read ON workspaces FOR SELECT USING (kaori_is_admin() OR id::text = kaori_workspace());
CREATE POLICY workspaces_admin ON workspaces USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());

-- Pháp nhân: thấy và sửa trong phạm vi; tạo mới là việc của quản trị nền tảng.
ALTER TABLE enterprises ENABLE ROW LEVEL SECURITY;
CREATE POLICY enterprises_scope_read ON enterprises FOR SELECT USING (kaori_is_admin() OR id = ANY (kaori_enterprise_scope()));
CREATE POLICY enterprises_scope_update ON enterprises FOR UPDATE
    USING (kaori_is_admin() OR id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR id = ANY (kaori_enterprise_scope()));
CREATE POLICY enterprises_admin ON enterprises USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());

-- Bảng của doanh nghiệp: một mẫu cho mọi bảng có enterprise_id.
ALTER TABLE branches ENABLE ROW LEVEL SECURITY;
CREATE POLICY branches_scope ON branches
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
ALTER TABLE departments ENABLE ROW LEVEL SECURITY;
CREATE POLICY departments_scope ON departments
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
ALTER TABLE user_enterprise_grants ENABLE ROW LEVEL SECURITY;
CREATE POLICY user_enterprise_grants_scope ON user_enterprise_grants
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));
ALTER TABLE idempotency_keys ENABLE ROW LEVEL SECURITY;
CREATE POLICY idempotency_keys_scope ON idempotency_keys
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

-- Người dùng: theo workspace.
ALTER TABLE users ENABLE ROW LEVEL SECURITY;
CREATE POLICY users_workspace ON users
    USING (kaori_is_admin() OR workspace_id::text = kaori_workspace())
    WITH CHECK (kaori_is_admin() OR workspace_id::text = kaori_workspace());

-- Nhân viên Kaori và phiên: chỉ qua giao dịch quản trị (kaori-auth cầm AdminGrant).
ALTER TABLE platform_admins ENABLE ROW LEVEL SECURITY;
CREATE POLICY platform_admins_admin ON platform_admins USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());
ALTER TABLE auth_sessions ENABLE ROW LEVEL SECURITY;
CREATE POLICY auth_sessions_admin ON auth_sessions USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());

-- Văn bản chính sách: ai cũng đọc được (cả trước khi đăng nhập); chỉ quản trị phát hành.
ALTER TABLE policy_documents ENABLE ROW LEVEL SECURITY;
CREATE POLICY policy_documents_read ON policy_documents FOR SELECT USING (true);
CREATE POLICY policy_documents_admin ON policy_documents USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());
ALTER TABLE policy_versions ENABLE ROW LEVEL SECURITY;
CREATE POLICY policy_versions_read ON policy_versions FOR SELECT USING (true);
CREATE POLICY policy_versions_admin ON policy_versions USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());

-- Sự đồng ý: người trong workspace thấy và ghi của workspace mình.
ALTER TABLE user_policy_consents ENABLE ROW LEVEL SECURITY;
CREATE POLICY user_policy_consents_workspace ON user_policy_consents
    USING (kaori_is_admin() OR workspace_id::text = kaori_workspace())
    WITH CHECK (kaori_is_admin() OR workspace_id::text = kaori_workspace());

-- Nhật ký kiểm toán: ghi và đọc trong phạm vi; dòng không gắn pháp nhân chỉ quản trị thấy.
ALTER TABLE audit_log ENABLE ROW LEVEL SECURITY;
CREATE POLICY audit_log_scope ON audit_log
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

-- ---------------------------------------------------------------- quyền của tài khoản ứng dụng

GRANT SELECT, INSERT, UPDATE ON workspaces, enterprises, branches, departments, users,
    user_enterprise_grants, platform_admins, policy_documents, auth_sessions TO kaori_app;
GRANT SELECT, INSERT ON policy_versions, user_policy_consents, audit_log TO kaori_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON idempotency_keys TO kaori_app;
