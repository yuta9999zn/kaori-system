---
sidebar_position: 1
title: Identity & Auth
description: platform_admins, enterprise_users, roles, login_attempts — Phase 1 MVP
tags: ['identity', 'auth', 'mfa', 'rbac']
---

# 01 — Identity & Auth

**Schema:** `identity`
**Owner:** Java backend (Spring Boot)
**Phase 1 MVP:** ★ Priority 0

Entities liên quan authentication, user management, session, và role cho cả 4 portal (Platform Admin, Enterprise User, Studio Member, Personal User).

Áp dụng antipatterns: **AP-1** (multi-role junction), **AP-5** (1:1 user_profiles), **AP-6** (password_hash bcrypt), **AP-8** (role_types lookup).

---

## Entity list

| # | Entity | Type | Mutability | Tenant-scoped |
|---|--------|------|-----------|---------------|
| 1 | `platform_admins` | aggregate | Mutable | No (global) |
| 2 | `enterprise_users` | aggregate | Mutable | Yes |
| 3 | `personal_users` | aggregate | Mutable | No (user-scoped) |
| 4 | `studio_members` | aggregate | Mutable | Partial (scoped if Analyst) |
| 5 | `enterprise_user_roles` | junction (AP-1) | Mutable | Yes |
| 6 | `refresh_tokens` | detail | Mutable | Yes |
| 7 | `mfa_secrets` | detail 1:1 (AP-5) | Mutable | Per user |
| 8 | `login_attempts` | event log | Append-only | No |

---

### 1. platform_admins

**Schema:** `identity.platform_admins`
**Purpose:** Admin nội bộ Kaori AI (SUPER_ADMIN / ADMIN / SUPPORT). Phục vụ P1 Platform Manager portal.
**Antipatterns áp dụng:** AP-6 (password_hash), AP-8 (role_code lookup)
**Mutability:** Mutable
**Tenant-scoped:** No — global

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | Admin ID | UUID v7 |
| email | VARCHAR(255) | NO | UK | — | Login email | Unique |
| full_name | VARCHAR(200) | NO | — | — | Tên hiển thị | — |
| password_hash | VARCHAR(255) | NO | — | — | bcrypt cost=12 | AP-6 |
| role_code | VARCHAR(30) | NO | FK | — | FK → lookup.admin_role_types.code | AP-8 |
| is_active | BOOLEAN | NO | — | true | Deactivate thay vì xóa | Soft delete |
| mfa_enabled | BOOLEAN | NO | — | false | Bắt buộc true cho SUPER_ADMIN | — |
| last_login_at | TIMESTAMPTZ | YES | — | — | — | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_platform_admins_email | BTREE | email | Login lookup |
| idx_platform_admins_active | BTREE | role_code, is_active | List by role |

#### Business rules

- **Constraint:** SUPER_ADMIN.mfa_enabled = true (enforce ở application layer)
- **Constraint:** Luôn có ≥1 SUPER_ADMIN active — không deactivate admin cuối
- **Password policy:** xem Validation Rules §6.1

---

### 2. enterprise_users

**Schema:** `identity.enterprise_users`
**Purpose:** Thành viên của 1 enterprise, được Enterprise Manager mời hoặc tự activate qua private key. Phục vụ P2 Enterprise Portal.
**Antipatterns áp dụng:** AP-6 (password_hash), tenant isolation (enterprise_id)
**Mutability:** Mutable
**Tenant-scoped:** Yes (enterprise_id)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | User ID | UUID v7 |
| enterprise_id | UUID | NO | FK | — | FK → platform.enterprises | ON DELETE CASCADE |
| email | VARCHAR(255) | NO | UK | — | Login email | Unique across all enterprises |
| full_name | VARCHAR(200) | NO | — | — | — | — |
| password_hash | VARCHAR(255) | NO | — | — | bcrypt cost=12 | AP-6 |
| avatar_url | VARCHAR(500) | YES | — | — | Link to object storage | — |
| is_active | BOOLEAN | NO | — | true | — | Soft delete |
| invited_by | UUID | YES | FK | — | FK → enterprise_users (self) | Inviter |
| invited_at | TIMESTAMPTZ | YES | — | — | — | — |
| activated_at | TIMESTAMPTZ | YES | — | — | NULL nếu chưa accept invite | — |
| last_login_at | TIMESTAMPTZ | YES | — | — | — | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_enterprise_users_email | BTREE | email | Login (global lookup) |
| idx_enterprise_users_tenant | BTREE | enterprise_id, is_active | List members per tenant |
| idx_enterprise_users_activation | BTREE | enterprise_id, activated_at | Pending invites |

#### Kafka events
- **Produce:** `kaori.identity.user-created.v1` khi activated
- **Produce:** `kaori.identity.user-deactivated.v1` khi is_active = false

#### Relationships
- → `enterprise_user_roles` (1:N, junction AP-1)
- → `platform.enterprises` (N:1)

---

### 3. enterprise_user_roles — Junction (AP-1)

**Schema:** `identity.enterprise_user_roles`
**Purpose:** Multi-role per user. 1 user có thể có nhiều role (MANAGER + ANALYST). Junction AP-1 với compound PK.
**Antipatterns áp dụng:** **AP-1** compound PK, **AP-8** role_code lookup
**Mutability:** Mutable (có thể revoke role)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| user_id | UUID | NO | PK, FK | — | FK → enterprise_users | ON DELETE CASCADE |
| role_code | VARCHAR(30) | NO | PK, FK | — | FK → lookup.enterprise_role_types | AP-8 |
| granted_at | TIMESTAMPTZ | NO | — | now() | Khi gán role | — |
| granted_by | UUID | YES | FK | — | FK → enterprise_users | — |

**Primary Key:** `(user_id, role_code)` — compound AP-1

#### Role codes (ở `lookup.enterprise_role_types`)

| Code | Name | Permissions |
|------|------|-------------|
| MANAGER | Enterprise Manager | Full access trong enterprise |
| OPERATOR | Operator | Execute + Override decisions |
| ANALYST | Analyst | Read + Analyze |
| VIEWER | Viewer | Read-only |

#### Business rules

- Min 1 MANAGER active per enterprise (không revoke MANAGER cuối)
- User deactivate → cascade delete roles (không cần manual revoke)

---

### 4. personal_users

**Schema:** `identity.personal_users`
**Purpose:** User cá nhân (P4 Personal Portal). Là portal DUY NHẤT cho phép self-signup + OAuth.
**Antipatterns áp dụng:** AP-6 (password_hash)
**Mutability:** Mutable
**Tenant-scoped:** User-scoped (data chỉ owner thấy)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | User ID | UUID v7 |
| email | VARCHAR(255) | NO | UK | — | — | — |
| phone_e164 | VARCHAR(20) | YES | UK | — | Format +84... | Optional, unique nếu có |
| full_name | VARCHAR(200) | NO | — | — | — | — |
| password_hash | VARCHAR(255) | YES | — | — | Nullable nếu OAuth-only | AP-6 |
| oauth_provider | VARCHAR(20) | YES | — | — | GOOGLE/FACEBOOK/APPLE | — |
| oauth_provider_user_id | VARCHAR(255) | YES | — | — | External ID | — |
| avatar_url | VARCHAR(500) | YES | — | — | — | — |
| theme | VARCHAR(10) | NO | — | 'light' | light/dark | — |
| language | VARCHAR(5) | NO | — | 'vi-VN' | vi-VN/en-US | — |
| accent_color | VARCHAR(7) | NO | — | '#4F46E5' | Hex color | — |
| is_active | BOOLEAN | NO | — | true | — | — |
| email_verified_at | TIMESTAMPTZ | YES | — | — | — | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_personal_users_email | BTREE | email | Login |
| idx_personal_users_oauth | BTREE | oauth_provider, oauth_provider_user_id | OAuth lookup |

#### Business rules
- Xóa account (GDPR) → soft delete + purge personal data sau 30 ngày
- OAuth + password có thể cùng tồn tại (có email+password mà link Google sau)

---

### 5. studio_members

**Schema:** `identity.studio_members`
**Purpose:** Thành viên Studio (P3 Studio) — KAORI_STAFF cross-enterprise hoặc ENTERPRISE_ANALYST scoped.
**Antipatterns áp dụng:** AP-6 (password_hash), AP-8 (member_type lookup)
**Mutability:** Mutable

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | UUID v7 |
| email | VARCHAR(255) | NO | UK | — | — | — |
| full_name | VARCHAR(200) | NO | — | — | — | — |
| password_hash | VARCHAR(255) | NO | — | — | bcrypt cost=12 | AP-6 |
| member_type | VARCHAR(30) | NO | FK | — | FK → lookup.studio_member_types | AP-8 |
| scope_enterprise_id | UUID | YES | FK | — | NULL nếu KAORI_STAFF | Required nếu ENTERPRISE_ANALYST |
| mfa_enabled | BOOLEAN | NO | — | false | Bắt buộc cho KAORI_STAFF admin | — |
| is_active | BOOLEAN | NO | — | true | — | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Member types

| Code | Scope | Notes |
|------|-------|-------|
| KAORI_STAFF | Cross-enterprise | Kaori internal data scientist |
| ENTERPRISE_ANALYST | Scoped to 1 enterprise | Khách hàng self-served analyst |

#### Constraint

- CHECK: `member_type = 'ENTERPRISE_ANALYST' IMPLIES scope_enterprise_id IS NOT NULL`
- CHECK: `member_type = 'KAORI_STAFF' IMPLIES scope_enterprise_id IS NULL`
- Min 1 KAORI_STAFF admin active

---

### 6. refresh_tokens

**Schema:** `identity.refresh_tokens`
**Purpose:** Opaque refresh tokens để rotate access JWT. Lưu hash (AP-6) không lưu plaintext.
**Antipatterns áp dụng:** **AP-6** token_hash SHA-256

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| token_hash | CHAR(64) | NO | UK | — | SHA-256 of plaintext token | AP-6 |
| user_id | UUID | NO | FK | — | Polymorphic — dùng user_type | — |
| user_type | VARCHAR(20) | NO | — | — | PLATFORM_ADMIN/ENTERPRISE/STUDIO/PERSONAL | — |
| tenant_id | UUID | YES | — | — | enterprise_id nếu ENTERPRISE/STUDIO | — |
| expires_at | TIMESTAMPTZ | NO | — | — | TTL 30 ngày | — |
| revoked_at | TIMESTAMPTZ | YES | — | — | Logout / rotation | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| last_used_at | TIMESTAMPTZ | YES | — | — | Theo dõi refresh activity | — |
| user_agent | VARCHAR(500) | YES | — | — | Browser info | — |
| ip_address | INET | YES | — | — | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_refresh_tokens_hash | BTREE | token_hash | Lookup at refresh |
| idx_refresh_tokens_user | BTREE | user_id, user_type, expires_at | List active sessions |

**Note on polymorphic:** Karwin AP-6 (Polymorphic Associations) khuyên tránh. Ở đây Kaori chấp nhận vì refresh tokens là cross-portal infrastructure, dùng pattern "discriminator column + nullable FK" với validation application layer. Alternative: 4 bảng riêng — chi phí bảo trì cao hơn giá trị isolation.

---

### 7. mfa_secrets — 1:1 (AP-5)

**Schema:** `identity.mfa_secrets`
**Purpose:** TOTP secret của user đã bật MFA. 1:1 với user (AP-5 PK=FK).
**Antipatterns áp dụng:** **AP-5** (PK = FK), **AP-6** (secret_encrypted)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| user_id | UUID | NO | **PK, FK** | — | FK → platform_admins hoặc enterprise_users (theo user_type) | **AP-5** PK=FK |
| user_type | VARCHAR(20) | NO | — | — | PLATFORM_ADMIN/ENTERPRISE/STUDIO/PERSONAL | — |
| secret_encrypted | BYTEA | NO | — | — | AES-GCM encrypted TOTP secret | — |
| backup_codes_encrypted | BYTEA | YES | — | — | 10 backup codes, use-once | — |
| enabled_at | TIMESTAMPTZ | NO | — | now() | — | — |
| last_used_at | TIMESTAMPTZ | YES | — | — | — | — |

**Primary Key:** `user_id` — cùng là FK, không tạo id riêng (AP-5)

---

### 8. login_attempts — Event log (immutable append-only, PARTITIONED)

**Schema:** `identity.login_attempts`
**Purpose:** Log mọi attempt login — success/fail để rate limit + audit. Partition monthly.
**Antipatterns áp dụng:** PARTITION BY RANGE monthly (AP-8 Metadata Tribbles fix)
**Mutability:** Append-only, immutable
**Retention:** 90 ngày

#### Columns

| Column | Type | Null | Key | Default | Description |
|--------|------|------|-----|---------|-------------|
| id | UUID | NO | PK | gen_random_uuid() | — |
| email | VARCHAR(255) | NO | — | — | Email tried |
| user_id | UUID | YES | — | — | NULL nếu user không tồn tại |
| ip_address | INET | NO | — | — | Source IP |
| user_agent | VARCHAR(500) | YES | — | — | — |
| success | BOOLEAN | NO | — | — | true/false |
| failure_reason | VARCHAR(50) | YES | — | — | wrong_password / not_found / locked / mfa_required |
| attempted_at | TIMESTAMPTZ | NO | — | now() | Partition key |

**Partition:** `PARTITION BY RANGE (attempted_at)` monthly — `login_attempts_2026_04`, `login_attempts_2026_05`...

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_login_attempts_email_ts | BTREE | email, attempted_at DESC | Rate limit lookup |
| idx_login_attempts_ip_ts | BTREE | ip_address, attempted_at DESC | IP-based rate limit |

#### Constraint
- KHÔNG có UPDATE/DELETE privilege → REVOKE DELETE ON identity.login_attempts FROM kaori_java_app
- Chỉ Platform Admin role có privilege DROP partition (manual cleanup > 90 ngày)

---

## Cross-file references

- `platform_admins.role_code` → `15_Shared_Lookups.md` §admin_role_types
- `enterprise_user_roles.role_code` → `15_Shared_Lookups.md` §enterprise_role_types
- `enterprise_users.enterprise_id` → `02_Platform_Workspace.md` §enterprises
- `studio_members.scope_enterprise_id` → `02_Platform_Workspace.md` §enterprises

## Kafka events produced

- `kaori.identity.user-created.v1` (enterprise_users activated)
- `kaori.identity.user-deactivated.v1`

## Indexes summary

Mọi bảng trong schema này đều có index tối thiểu:
- email (BTREE) — login lookup
- (tenant_id, created_at DESC) cho tenant-scoped entity
- (user_id, is_active) partial index cho active filter

## Notes về SQL Antipattern book

- **#19 Readable Passwords** — dùng bcrypt cost=12 (industry standard 2026). Argon2id consideration cho Phase 2.
- **#4 Keyless Entry** — mọi FK declare với ON DELETE rule rõ ràng (CASCADE cho child data, SET NULL cho audit reference).
- **#13 Fear of Unknown** — NULL semantics rõ: `activated_at NULL = chưa activate`, `last_login_at NULL = chưa login lần nào`. Dùng COALESCE khi aggregate.
- **#8 Metadata Tribbles** — login_attempts partition monthly thay vì 1 bảng/năm. Consumer query latest 15 phút → chỉ hit partition hiện tại.

---

*Next:* [02_Platform_Workspace.md](./02_Platform_Workspace.md)
