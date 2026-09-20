---
sidebar_position: 2
title: Platform & Workspace
description: workspaces, workspace_keys, enterprises, organization_branding
tags: ['platform', 'workspace', 'multi-tenant']
---

# 02 — Platform & Workspace

**Schema:** `platform`
**Owner:** Java backend
**Phase 1 MVP:** ★ Priority 0

Entities cho P1 Platform Manager features: workspace, private key, enterprise profile, organization branding.

Áp dụng: **AP-6** (key_hash SHA-256), **AP-8** (industry_types lookup).

---

## Entity list

| # | Entity | Type | Mutability | Tenant-scoped |
|---|--------|------|-----------|---------------|
| 1 | `workspaces` | aggregate | Mutable | No (platform-level) |
| 2 | `workspace_keys` | detail | Mutable | No |
| 3 | `enterprises` | aggregate | Mutable | Yes (self) |
| 4 | `organization_branding` | 1:1 (AP-5) | Mutable | Yes |

---

### 1. workspaces

**Schema:** `platform.workspaces`
**Purpose:** Workspace = container của 1 enterprise khách hàng. Gắn 1:1 với `enterprises`, nhưng tạo bởi Platform Admin trước khi enterprise onboard.
**Antipatterns áp dụng:** AP-8 (status)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | Workspace ID | UUID v7 |
| name | VARCHAR(200) | NO | UK | — | Tên workspace (unique global) | — |
| subscription_plan_code | VARCHAR(50) | NO | FK | — | FK → lookup.subscription_plans.code | AP-8 |
| status | VARCHAR(20) | NO | — | 'PENDING' | PENDING/ACTIVE/SUSPENDED/TERMINATED | — |
| notes | TEXT | YES | — | — | Ghi chú nội bộ | — |
| created_by | UUID | NO | FK | — | FK → identity.platform_admins | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| activated_at | TIMESTAMPTZ | YES | — | — | Khi enterprise activate bằng key | — |
| suspended_at | TIMESTAMPTZ | YES | — | — | — | — |
| terminated_at | TIMESTAMPTZ | YES | — | — | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_workspaces_name | BTREE | name | Unique lookup |
| idx_workspaces_plan | BTREE | subscription_plan_code, status | Filter by plan |
| idx_workspaces_status | BTREE | status, created_at DESC | Admin dashboard |

#### Kafka events
- Produce: `kaori.platform.workspace-created.v1` khi status → PENDING
- Produce: `kaori.platform.workspace-activated.v1` khi status → ACTIVE (via key used)

#### Business rules
- Tên unique global (không duplicate giữa các enterprise)
- Activate qua workspace key (không direct admin action)
- Deactivate = status SUSPENDED, data giữ nguyên
- Terminate = status TERMINATED, schedule data purge sau 30 ngày

---

### 2. workspace_keys

**Schema:** `platform.workspace_keys`
**Purpose:** Private key KAORI-XXXX-XXXX-XXXX. Sinh bởi Platform Admin, dùng 1 lần duy nhất để enterprise onboard.
**Antipatterns áp dụng:** **AP-6** SHA-256 key_hash

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| workspace_id | UUID | NO | FK | — | FK → workspaces | ON DELETE CASCADE |
| key_hash | CHAR(64) | NO | UK | — | SHA-256 of plaintext key | **AP-6** — plaintext chỉ show 1 lần |
| key_prefix | VARCHAR(20) | NO | — | — | First 4 chars để UI hint (VD: "KAORI-A3F2...") | — |
| status | VARCHAR(20) | NO | — | 'ACTIVE' | ACTIVE/USED/REVOKED | — |
| generated_by | UUID | NO | FK | — | FK → identity.platform_admins | — |
| generated_at | TIMESTAMPTZ | NO | — | now() | — | — |
| expires_at | TIMESTAMPTZ | YES | — | — | Optional TTL | — |
| used_at | TIMESTAMPTZ | YES | — | — | Khi enterprise onboard | — |
| used_by_ip | INET | YES | — | — | Source IP khi dùng | — |
| revoked_at | TIMESTAMPTZ | YES | — | — | — | — |
| revoked_by | UUID | YES | FK | — | FK → identity.platform_admins | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_workspace_keys_hash | BTREE | key_hash | Lookup on onboarding |
| idx_workspace_keys_ws | BTREE | workspace_id, status | List keys per workspace |

#### Business rules
- 1 workspace có MAX 1 ACTIVE key tại 1 thời điểm
- Plaintext key hiện 1 lần duy nhất (sau generate) — không có endpoint "show again"
- used_at IS NOT NULL → không thể reuse
- Revoke status = REVOKED, key_hash giữ lại để audit (không DELETE)

#### Kafka events
- Produce: `kaori.platform.workspace-key-used.v1` khi used_at set

---

### 3. enterprises

**Schema:** `platform.enterprises`
**Purpose:** Entity nghiệp vụ của khách hàng. Có sau khi workspace được activate qua key.
**Antipatterns áp dụng:** **AP-8** (industry_code lookup)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | Enterprise ID = tenant_id | UUID v7 |
| workspace_id | UUID | NO | FK, UK | — | 1:1 với workspace | Unique |
| legal_name | VARCHAR(500) | NO | — | — | Tên pháp nhân | — |
| display_name | VARCHAR(200) | NO | — | — | Tên hiển thị | — |
| industry_code | VARCHAR(30) | NO | FK | — | FK → lookup.industry_types | AP-8 |
| timezone | VARCHAR(50) | NO | — | 'Asia/Ho_Chi_Minh' | IANA timezone | — |
| country_code | CHAR(2) | NO | — | 'VN' | ISO 3166-1 alpha-2 | — |
| tax_id | VARCHAR(50) | YES | — | — | MST Việt Nam (optional) | — |
| address | TEXT | YES | — | — | Địa chỉ | — |
| phone_e164 | VARCHAR(20) | YES | — | — | — | — |
| website | VARCHAR(255) | YES | — | — | — | — |
| onboarded_at | TIMESTAMPTZ | NO | — | now() | — | — |
| pilot_expires_at | TIMESTAMPTZ | YES | — | — | Nếu đang PILOT plan | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_enterprises_workspace | BTREE | workspace_id | 1:1 lookup |
| idx_enterprises_industry | BTREE | industry_code | Analytics by industry |
| idx_enterprises_pilot_exp | BTREE | pilot_expires_at | D25/D30 reminder cron |

#### Industry codes (tại `lookup.industry_types`)
RETAIL, FINANCE, LOGISTICS, F_AND_B, EDUCATION, HEALTHCARE, MANUFACTURING, TECH, REAL_ESTATE, OTHER

---

### 4. organization_branding — 1:1 (AP-5)

**Schema:** `platform.organization_branding`
**Purpose:** Branding custom của enterprise (EP-F00 Organization Branding). 1:1 với enterprise dùng AP-5.
**Antipatterns áp dụng:** **AP-5** (PK = FK)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| enterprise_id | UUID | NO | **PK, FK** | — | FK → enterprises | **AP-5** PK=FK |
| logo_url | VARCHAR(500) | YES | — | — | Object storage URL | — |
| primary_color | VARCHAR(7) | NO | — | '#4F46E5' | Hex color (với #) | — |
| secondary_color | VARCHAR(7) | NO | — | '#8B5CF6' | Hex | — |
| accent_color | VARCHAR(7) | NO | — | '#EC4899' | Hex | — |
| default_theme | VARCHAR(10) | NO | — | 'light' | light/dark | — |
| email_from_name | VARCHAR(200) | YES | — | — | "Your Company Name" in email invite | — |
| email_footer_html | TEXT | YES | — | — | Custom footer | — |
| pdf_header_enabled | BOOLEAN | NO | — | true | Auto-insert logo vào PDF report | — |
| subdomain | VARCHAR(100) | YES | UK | — | mycompany.kaori.ai — Phase 2 | Unique nếu có |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Primary Key:** `enterprise_id` — không có id riêng (AP-5 1:1 pattern)

#### Constraint
- Hex color format: `CHECK (primary_color ~ '^#[0-9A-Fa-f]{6}$')`
- Mỗi enterprise có tối đa 1 record branding (enforce by PK)

---

## Cross-file references

- `workspaces.subscription_plan_code` → `15_Shared_Lookups.md` §subscription_plans
- `enterprises.industry_code` → `15_Shared_Lookups.md` §industry_types
- `enterprises.id` được dùng làm `enterprise_id` / `tenant_id` ở MỌI tenant-scoped table khác

## Notes về SQL Antipattern book

- **#11 Phantom Files** — logo_url trong `organization_branding` chỉ lưu URL tới object storage (S3/Cloudflare R2). Checksum KHÔNG bắt buộc ở đây vì logo không critical cho business logic; nếu mất, user re-upload. Khác với `personal_data_uploads` (AP-6 checksum bắt buộc).
- **#3 ID Required** — `organization_branding` dùng AP-5 PK=FK, KHÔNG tạo id riêng. Đây là exception cho 1:1 relation có ý nghĩa business (not 1:N).
- **#6 Polymorphic Associations** — `workspaces.created_by` chỉ trỏ tới `platform_admins`, không polymorphic. OK.

---

*Next:* [03_Billing_Subscription.md](./03_Billing_Subscription.md)
