---
code: ENT-IDENTITY
title: "Thực thể dữ liệu: Định danh và truy cập"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/IDENTITY.json
hash: sha256:308afcdc54590a5b8a776f2ae380f2db305cfbf282b423f031a83a93b7361266
---

# Thực thể dữ liệu: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-IDENTITY](FDD-IDENTITY.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `enterprise_users` | 11 | Không | user_id | `enterprises` |
| `password_reset_tokens` | 6 | Không | token_id | `enterprise_users` |
| `sso_identities` | 10 | Không | sso_identity_id | `enterprises` |
| `sso_oauth_state` | 6 | Không | state_token | — |
| `sso_exchange_codes` | 9 | Không | code | `enterprises`, `sso_identities` |
| `mfa_secrets` | 9 | Không | user_id | `enterprises` |
| `mfa_backup_codes` | 6 | Không | code_id | `enterprises`, `mfa_secrets` |
| `user_department_roles` | 6 | Có | id | — |
| `tenant_field_keys` | 10 | Không | key_id | `enterprises` |
| `tenant_field_key_versions` | 6 | Không | enterprise_id, version | `enterprises` |
```mermaid
erDiagram
    enterprises ||--o{ enterprise_users : ""
    enterprises ||--o{ mfa_backup_codes : ""
    mfa_secrets ||--o{ mfa_backup_codes : ""
    enterprises ||--o{ mfa_secrets : ""
    enterprise_users ||--o{ password_reset_tokens : ""
    enterprises ||--o{ sso_exchange_codes : ""
    sso_identities ||--o{ sso_exchange_codes : ""
    enterprises ||--o{ sso_identities : ""
    enterprises ||--o{ tenant_field_key_versions : ""
    enterprises ||--o{ tenant_field_keys : ""
```
## Chi tiết từng bảng

### enterprise_users

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `user_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `email` | character varying(254) | Không | — |  |
| `password_hash` | character varying(100) | Không | — |  |
| `full_name` | character varying(200) | Có | — |  |
| `role` | character varying(20) | Không | `'VIEWER'::character varying` |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `last_login_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `must_change_password` | boolean | Không | `false` |  |

### password_reset_tokens

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `token_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `user_id` | uuid | Không | — | → `enterprise_users` |
| `token_hash` | character varying(64) | Không | — |  |
| `expires_at` | timestamp with time zone | Không | — |  |
| `used_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### sso_identities

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `sso_identity_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `user_id` | uuid | Có | — |  |
| `provider` | character varying(16) | Không | — |  |
| `provider_sub` | character varying(200) | Không | — |  |
| `email_at_signup` | character varying(200) | Không | — |  |
| `name_at_signup` | character varying(200) | Có | — |  |
| `raw_profile` | jsonb | Không | `'{}'::jsonb` |  |
| `first_seen_at` | timestamp with time zone | Không | `now()` |  |
| `last_seen_at` | timestamp with time zone | Không | `now()` |  |

### sso_oauth_state

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `state_token` (PK) | character varying(64) | Không | — |  |
| `provider` | character varying(16) | Không | — |  |
| `return_url` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `expires_at` | timestamp with time zone | Không | — |  |
| `consumed_at` | timestamp with time zone | Có | — |  |

### sso_exchange_codes

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `code` (PK) | character varying(64) | Không | — |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `user_id` | uuid | Không | — |  |
| `sso_identity_id` | uuid | Không | — | → `sso_identities` |
| `provider` | character varying(16) | Không | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `expires_at` | timestamp with time zone | Không | — |  |
| `consumed_at` | timestamp with time zone | Có | — |  |
| `consumed_by_ip` | character varying(45) | Có | — |  |

### mfa_secrets

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `user_id` (PK) | uuid | Không | — |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `secret_enc` | text | Không | — |  |
| `enabled` | boolean | Không | `false` |  |
| `enrolled_at` | timestamp with time zone | Có | — |  |
| `last_verified_at` | timestamp with time zone | Có | — |  |
| `backup_codes_remaining` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### mfa_backup_codes

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `code_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `user_id` | uuid | Không | — | → `mfa_secrets` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `code_hash` | character varying(128) | Không | — |  |
| `used_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### user_department_roles

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `user_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `functional_role` | character varying(20) | Không | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### tenant_field_keys

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `key_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `key_ref` | text | Không | — |  |
| `version` | integer | Không | `1` |  |
| `rotated_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `reencrypt_status` | text | Không | `'idle'::text` |  |
| `reencrypt_started_at` | timestamp with time zone | Có | — |  |
| `reencrypt_completed_at` | timestamp with time zone | Có | — |  |
| `reencrypt_error` | text | Có | — |  |

### tenant_field_key_versions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | — | → `enterprises` |
| `version` (PK) | integer | Không | — |  |
| `key_ref` | text | Không | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `superseded_at` | timestamp with time zone | Có | — |  |
| `purged_at` | timestamp with time zone | Có | — |  |
