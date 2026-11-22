---
code: ENT-COMPLIANCE
title: "Thực thể dữ liệu: Tuân thủ và kiểm toán"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/COMPLIANCE.json
hash: sha256:d595eb31592f8ca12ff2e591f507a5bbbf203cbbcf489b1281c98320557ff493
---

# Thực thể dữ liệu: Tuân thủ và kiểm toán

| Mục | Nội dung |
|---|---|
| Phân hệ | Tuân thủ và kiểm toán (COMPLIANCE) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-COMPLIANCE](FDD-COMPLIANCE.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `ai_use_risk_register` | 13 | Có | ai_use_id | `workflows` |
| `ai_incident` | 15 | Có | incident_id | — |
| `ai_model_card` | 19 | Có | model_card_id | — |
| `ai_decision_audit` | 26 | Có | audit_id | `enterprises` |
| `cross_tenant_attempts` | 10 | Không | id | — |
| `tenant_field_keys` | 10 | Không | key_id | `enterprises` |
| `tenant_field_key_versions` | 6 | Không | enterprise_id, version | `enterprises` |
```mermaid
erDiagram
    enterprises ||--o{ ai_decision_audit : ""
    workflows ||--o{ ai_use_risk_register : ""
    enterprises ||--o{ tenant_field_key_versions : ""
    enterprises ||--o{ tenant_field_keys : ""
```
## Chi tiết từng bảng

### ai_use_risk_register

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `ai_use_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `public_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `workflow_id` | uuid | Có | — | → `workflows` |
| `use_name` | character varying(160) | Không | — |  |
| `risk_tier` | character varying(16) | Không | — |  |
| `annex_iii_category` | character varying(80) | Có | — |  |
| `rationale` | text | Có | — |  |
| `controls_required` | jsonb | Không | `'[]'::jsonb` |  |
| `status` | character varying(16) | Không | `'active'::character varying` |  |
| `classified_by` | uuid | Có | — |  |
| `classified_at` | timestamp with time zone | Không | `now()` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### ai_incident

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `incident_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `public_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `incident_type` | character varying(48) | Không | — |  |
| `severity` | character varying(12) | Không | — |  |
| `status` | character varying(16) | Không | `'open'::character varying` |  |
| `title` | character varying(200) | Không | — |  |
| `description` | text | Có | — |  |
| `decision_id` | uuid | Có | — |  |
| `run_id` | uuid | Có | — |  |
| `workflow_id` | uuid | Có | — |  |
| `detail` | jsonb | Không | `'{}'::jsonb` |  |
| `reported_by` | uuid | Có | — |  |
| `reported_at` | timestamp with time zone | Không | `now()` |  |
| `resolved_at` | timestamp with time zone | Có | — |  |

### ai_model_card

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `model_card_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `public_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `model` | character varying(120) | Không | — |  |
| `version` | character varying(40) | Không | — |  |
| `provider` | character varying(40) | Có | — |  |
| `intended_purpose` | text | Không | — |  |
| `capabilities` | text | Có | — |  |
| `limitations` | text | Có | — |  |
| `training_data_summary` | text | Có | — |  |
| `evaluation_summary` | text | Có | — |  |
| `risk_mitigations` | text | Có | — |  |
| `foreseeable_misuse` | text | Có | — |  |
| `annex_iv` | jsonb | Không | `'{}'::jsonb` |  |
| `completeness` | jsonb | Không | `'{}'::jsonb` |  |
| `status` | character varying(16) | Không | `'active'::character varying` |  |
| `authored_by` | uuid | Có | — |  |
| `authored_at` | timestamp with time zone | Không | `now()` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### ai_decision_audit

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `audit_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `request_id` | uuid | Có | — |  |
| `decision_id` | uuid | Có | — |  |
| `run_id` | uuid | Có | — |  |
| `node_id` | uuid | Có | — |  |
| `task_kind` | character varying(64) | Không | — |  |
| `model_version` | character varying(128) | Không | — |  |
| `model_provider` | character varying(64) | Không | — |  |
| `prompt_hash` | character(64) | Không | — |  |
| `prompt_size_bytes` | integer | Không | `0` |  |
| `context_refs` | jsonb | Không | `'[]'::jsonb` |  |
| `confidence` | numeric(5,4) | Có | — |  |
| `output_hash` | character(64) | Có | — |  |
| `output_size_bytes` | integer | Không | `0` |  |
| `output_validated` | boolean | Không | `false` |  |
| `consent_external` | boolean | Không | `false` |  |
| `pii_redacted` | boolean | Không | `false` |  |
| `human_override_user_id` | uuid | Có | — |  |
| `human_override_at` | timestamp with time zone | Có | — |  |
| `human_override_note` | text | Có | — |  |
| `latency_ms` | integer | Không | `0` |  |
| `token_input_count` | integer | Không | `0` |  |
| `token_output_count` | integer | Không | `0` |  |
| `cost_cents` | numeric(14,4) | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### cross_tenant_attempts

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | bigint | Không | `nextval('cross_tenant_attempts_id_seq'::regclass)` |  |
| `attempted_at` | timestamp with time zone | Không | `now()` |  |
| `guc_tenant` | uuid | Có | — |  |
| `row_tenant` | uuid | Có | — |  |
| `operation` | character varying(16) | Có | — |  |
| `table_name` | text | Có | — |  |
| `pk_value` | text | Có | — |  |
| `reason` | character varying(32) | Không | `'rls_reject'::character varying` |  |
| `detail` | text | Có | — |  |
| `ip_address` | inet | Có | — |  |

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
