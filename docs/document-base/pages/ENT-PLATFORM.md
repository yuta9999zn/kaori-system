---
code: ENT-PLATFORM
title: "Thực thể dữ liệu: Quản trị nền tảng"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/PLATFORM.json
hash: sha256:1196a67d9b5cae687f218083082438c589c033587510d0bea482a713a8ef88aa
---

# Thực thể dữ liệu: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-PLATFORM](FDD-PLATFORM.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `workspaces` | 6 | Không | workspace_id | `subscription_plans` |
| `workspace_keys` | 6 | Không | key_id | `workspaces` |
| `workspace_audit_log` | 10 | Không | event_id | `workspaces` |
| `platform_admins` | 14 | Không | admin_id | — |
| `platform_admin_password_resets` | 6 | Không | token_id | `platform_admins` |
| `platform_admin_audit_log` | 10 | Không | event_id | `platform_admins` |
| `admin_sessions` | 9 | Không | session_id | `platform_admins` |
| `mfa_challenges` | 9 | Không | challenge_id | `platform_admins` |
| `subscription_plans` | 5 | Không | plan_code | — |
| `enterprise_monthly_billing` | 11 | Có | billing_id | `enterprises` |
| `platform_ai_config` | 9 | Không | config_key | — |
```mermaid
erDiagram
    platform_admins ||--o{ admin_sessions : ""
    enterprises ||--o{ enterprise_monthly_billing : ""
    platform_admins ||--o{ mfa_challenges : ""
    platform_admins ||--o{ platform_admin_audit_log : ""
    platform_admins ||--o{ platform_admin_password_resets : ""
    workspaces ||--o{ workspace_audit_log : ""
    workspaces ||--o{ workspace_keys : ""
    subscription_plans ||--o{ workspaces : ""
```
## Chi tiết từng bảng

### workspaces

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `workspace_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `name` | character varying(200) | Không | — |  |
| `plan_code` | character varying(20) | Không | `'TRIAL'::character varying` | → `subscription_plans` |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### workspace_keys

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `key_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workspace_id` | uuid | Không | — | → `workspaces` |
| `key_hash` | character varying(64) | Không | — |  |
| `label` | character varying(100) | Có | — |  |
| `revoked_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### workspace_audit_log

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `event_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workspace_id` | uuid | Không | — | → `workspaces` |
| `event_type` | character varying(80) | Không | — |  |
| `actor_email` | character varying(254) | Có | — |  |
| `actor_role` | character varying(40) | Có | — |  |
| `resource` | character varying(200) | Có | — |  |
| `detail` | text | Có | — |  |
| `ip_address` | character varying(64) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `actor_id` | uuid | Có | — |  |

### platform_admins

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `admin_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `email` | character varying(254) | Không | — |  |
| `password_hash` | character varying(100) | Có | — |  |
| `full_name` | character varying(200) | Không | — |  |
| `role` | character varying(20) | Không | — |  |
| `is_active` | boolean | Không | `true` |  |
| `mfa_enabled` | boolean | Không | `false` |  |
| `last_login_at` | timestamp with time zone | Có | — |  |
| `invited_by` | uuid | Có | — | → `platform_admins` |
| `invited_at` | timestamp with time zone | Không | `now()` |  |
| `activated_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `mfa_secret_enc` | character varying(400) | Có | — |  |

### platform_admin_password_resets

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `token_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `admin_id` | uuid | Không | — | → `platform_admins` |
| `token_hash` | character varying(64) | Không | — |  |
| `expires_at` | timestamp with time zone | Không | — |  |
| `used_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### platform_admin_audit_log

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `event_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `admin_id` | uuid | Không | — | → `platform_admins` |
| `event_type` | character varying(80) | Không | — |  |
| `actor_id` | uuid | Có | — |  |
| `actor_email` | character varying(254) | Có | — |  |
| `actor_role` | character varying(40) | Có | — |  |
| `resource` | character varying(200) | Có | — |  |
| `detail` | text | Có | — |  |
| `ip_address` | character varying(64) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### admin_sessions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `session_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `admin_id` | uuid | Không | — | → `platform_admins` |
| `ip_address` | character varying(64) | Có | — |  |
| `user_agent` | character varying(500) | Có | — |  |
| `device_label` | character varying(120) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `last_active_at` | timestamp with time zone | Không | `now()` |  |
| `revoked_at` | timestamp with time zone | Có | — |  |
| `revoke_reason` | character varying(40) | Có | — |  |

### mfa_challenges

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `challenge_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `admin_id` | uuid | Không | — | → `platform_admins` |
| `challenge_token_hash` | character varying(64) | Không | — |  |
| `expires_at` | timestamp with time zone | Không | — |  |
| `used_at` | timestamp with time zone | Có | — |  |
| `attempts` | integer | Không | `0` |  |
| `ip_address` | character varying(64) | Có | — |  |
| `user_agent` | character varying(500) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### subscription_plans

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `plan_code` (PK) | character varying(20) | Không | — |  |
| `display_name` | character varying(100) | Không | — |  |
| `monthly_quota` | integer | Không | — |  |
| `price_vnd` | numeric(14,4) | Không | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### enterprise_monthly_billing

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `billing_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `billing_month` | date | Không | — |  |
| `unique_customers` | integer | Không | `0` |  |
| `quota` | integer | Không | — |  |
| `overage_count` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `alert_80_fired` | boolean | Không | `false` |  |
| `alert_95_fired` | boolean | Không | `false` |  |
| `last_aggregated_at` | timestamp with time zone | Có | — |  |

### platform_ai_config

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `config_key` (PK) | character varying(64) | Không | — |  |
| `config_value` | text | Không | — |  |
| `value_type` | character varying(16) | Không | — |  |
| `min_value` | double precision | Có | — |  |
| `max_value` | double precision | Có | — |  |
| `description` | text | Có | — |  |
| `applied` | boolean | Không | `false` |  |
| `updated_by` | uuid | Có | — |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
