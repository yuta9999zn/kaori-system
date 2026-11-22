---
code: ENT-AI
title: "Thực thể dữ liệu: Trợ lý AI và cửa LLM"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/AI.json
hash: sha256:40b84d6f36576a2b5cb51375c8b8583f00486ef5f0aa32d72bb1517adb85264c
---

# Thực thể dữ liệu: Trợ lý AI và cửa LLM

| Mục | Nội dung |
|---|---|
| Phân hệ | Trợ lý AI và cửa LLM (AI) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-AI](FDD-AI.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `knowledge_documents` | 22 | Có | document_id | `enterprises` |
| `memory_l3` | 18 | Có | record_id | `enterprises` |
| `llm_providers` | 12 | Không | provider_id | — |
| `llm_models` | 8 | Không | model_id | — |
| `llm_task_routing` | 7 | Không | task_type | `llm_models` |
| `llm_token_usage_daily` | 11 | Không | enterprise_id, provider_id, period_day | `enterprises`, `llm_providers` |
| `llm_upgrade_tests` | 16 | Không | test_id | `enterprises`, `llm_providers` |
| `tenant_ai_preferences` | 9 | Có | enterprise_id | `enterprises` |
| `tenant_llm_api_keys` | 10 | Có | key_id | `enterprises`, `llm_providers` |
| `platform_ai_config` | 9 | Không | config_key | — |
| `ai_decision_audit` | 26 | Có | audit_id | `enterprises` |
| `guardrail_violations` | 12 | Không | violation_id, created_at | — |
| `bronze_file_embeddings` | 5 | Có | file_id | `bronze_files` |
| `pageindex_trees` | 14 | Có | id | — |
| `docsage_schemas` | 9 | Có | schema_id | `enterprises` |
| `docsage_extractions` | 9 | Có | extraction_id | `docsage_schemas`, `enterprises` |
```mermaid
erDiagram
    enterprises ||--o{ ai_decision_audit : ""
    bronze_files ||--o{ bronze_file_embeddings : ""
    docsage_schemas ||--o{ docsage_extractions : ""
    enterprises ||--o{ docsage_extractions : ""
    enterprises ||--o{ docsage_schemas : ""
    enterprises ||--o{ knowledge_documents : ""
    llm_models ||--o{ llm_task_routing : ""
    enterprises ||--o{ llm_token_usage_daily : ""
    llm_providers ||--o{ llm_token_usage_daily : ""
    enterprises ||--o{ llm_upgrade_tests : ""
    llm_providers ||--o{ llm_upgrade_tests : ""
    enterprises ||--o{ memory_l3 : ""
    enterprises ||--o{ tenant_ai_preferences : ""
    enterprises ||--o{ tenant_llm_api_keys : ""
    llm_providers ||--o{ tenant_llm_api_keys : ""
```
## Chi tiết từng bảng

### knowledge_documents

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `document_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `tenant_id` | uuid | Có | — | → `enterprises` |
| `tier` | smallint | Không | — |  |
| `category` | character varying(64) | Có | — |  |
| `title` | text | Không | — |  |
| `content` | text | Không | — |  |
| `source` | character varying(255) | Có | — |  |
| `source_url` | text | Có | — |  |
| `lang` | character varying(8) | Không | `'vi'::character varying` |  |
| `status` | character varying(16) | Không | `'active'::character varying` |  |
| `embedding` | USER-DEFINED | Có | — |  |
| `embedding_model` | character varying(64) | Có | — |  |
| `tags` | jsonb | Không | `'[]'::jsonb` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `confidence` | numeric(3,2) | Không | `0.70` |  |
| `use_count` | integer | Không | `0` |  |
| `last_reinforced_at` | timestamp with time zone | Có | — |  |
| `valid_until` | timestamp with time zone | Có | — |  |
| `supersedes` | uuid | Có | — | → `knowledge_documents` |
| `superseded_by` | uuid | Có | — | → `knowledge_documents` |
| `change_reason` | text | Có | — |  |

### memory_l3

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `record_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `tenant_id` | uuid | Không | — | → `enterprises` |
| `memory_type` | character varying(20) | Không | — |  |
| `content` | text | Không | — |  |
| `embedding` | USER-DEFINED | Có | — |  |
| `embedding_model` | character varying(64) | Có | — |  |
| `session_id` | character varying(64) | Có | — |  |
| `entity_id` | uuid | Có | — |  |
| `occurred_at` | timestamp with time zone | Không | `now()` |  |
| `user_flagged_important` | boolean | Không | `false` |  |
| `linked_outcome_value` | numeric(14,2) | Không | `0` |  |
| `session_appearance_count` | integer | Không | `0` |  |
| `extra_metadata` | jsonb | Không | `'{}'::jsonb` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `confidence` | numeric(3,2) | Không | `0.70` |  |
| `trust_source` | character varying(32) | Có | — |  |
| `last_verified_at` | timestamp with time zone | Có | — |  |

### llm_providers

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `provider_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `provider_key` | character varying(32) | Không | — |  |
| `display_name` | character varying(100) | Không | — |  |
| `base_url` | text | Không | — |  |
| `requires_api_key` | boolean | Không | `true` |  |
| `supports_streaming` | boolean | Không | `false` |  |
| `is_external` | boolean | Không | `true` |  |
| `default_models` | jsonb | Không | `'[]'::jsonb` |  |
| `cost_per_1k_input` | numeric(10,6) | Không | `0` |  |
| `cost_per_1k_output` | numeric(10,6) | Không | `0` |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### llm_models

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `model_id` (PK) | character varying(100) | Không | — |  |
| `provider` | character varying(30) | Không | — |  |
| `display_name` | character varying(200) | Không | — |  |
| `max_tokens` | integer | Không | `2000` |  |
| `cost_per_1k_prompt` | numeric(10,6) | Có | — |  |
| `cost_per_1k_completion` | numeric(10,6) | Có | — |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### llm_task_routing

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `task_type` (PK) | character varying(100) | Không | — |  |
| `default_model_id` | character varying(100) | Không | — | → `llm_models` |
| `fallback_model_id` | character varying(100) | Có | — | → `llm_models` |
| `max_tokens` | integer | Không | `2000` |  |
| `notes` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### llm_token_usage_daily

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | — | → `enterprises` |
| `provider_id` (PK) | uuid | Không | — | → `llm_providers` |
| `period_day` (PK) | date | Không | — |  |
| `input_tokens` | bigint | Không | `0` |  |
| `output_tokens` | bigint | Không | `0` |  |
| `cost_usd` | numeric(14,4) | Không | `0` |  |
| `cost_vnd` | numeric(14,4) | Không | `0` |  |
| `call_count` | integer | Không | `0` |  |
| `cache_hit_count` | integer | Không | `0` |  |
| `error_count` | integer | Không | `0` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### llm_upgrade_tests

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `test_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `provider_id` | uuid | Không | — | → `llm_providers` |
| `current_model` | character varying(100) | Không | — |  |
| `current_version` | character varying(64) | Không | — |  |
| `candidate_model` | character varying(100) | Không | — |  |
| `candidate_version` | character varying(64) | Không | — |  |
| `started_at` | timestamp with time zone | Không | `now()` |  |
| `ends_at` | timestamp with time zone | Không | — |  |
| `status` | character varying(16) | Không | `'RUNNING'::character varying` |  |
| `shadow_call_count` | integer | Không | `0` |  |
| `agreement_rate` | numeric(5,4) | Có | — |  |
| `avg_cost_delta_usd` | numeric(14,4) | Có | — |  |
| `promoted_at` | timestamp with time zone | Có | — |  |
| `promoted_by` | uuid | Có | — |  |
| `notes` | text | Có | — |  |

### tenant_ai_preferences

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | — | → `enterprises` |
| `engine` | character varying(16) | Không | `'local'::character varying` |  |
| `model_analysis` | character varying(64) | Có | — |  |
| `model_chat` | character varying(64) | Có | — |  |
| `model_documents` | character varying(64) | Có | — |  |
| `allow_chat_external` | boolean | Không | `false` |  |
| `monthly_budget_cents` | integer | Có | — |  |
| `updated_by` | uuid | Có | — |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### tenant_llm_api_keys

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `key_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `provider_id` | uuid | Không | — | → `llm_providers` |
| `api_key_enc` | text | Không | — |  |
| `label` | character varying(100) | Có | — |  |
| `enabled` | boolean | Không | `true` |  |
| `last_used_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `rotated_at` | timestamp with time zone | Có | — |  |
| `base_url_override` | text | Có | — |  |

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

### guardrail_violations

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `violation_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `user_id` | uuid | Có | — |  |
| `rule_name` | character varying(80) | Không | — |  |
| `layer` | character varying(16) | Không | — |  |
| `severity` | character varying(16) | Không | — |  |
| `on_fail_action` | character varying(16) | Không | — |  |
| `request_id` | uuid | Có | — |  |
| `model_id` | character varying(64) | Có | — |  |
| `offending_excerpt` | text | Có | — |  |
| `rule_metadata` | jsonb | Không | `'{}'::jsonb` |  |
| `created_at` (PK) | timestamp with time zone | Không | `now()` |  |

### bronze_file_embeddings

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `file_id` (PK) | uuid | Không | — | → `bronze_files` |
| `enterprise_id` | uuid | Không | — |  |
| `embedding` | USER-DEFINED | Không | — |  |
| `embedding_model` | character varying(40) | Không | `'bge-m3'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### pageindex_trees

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `tenant_id` | uuid | Không | — |  |
| `doc_sha256` | text | Không | — |  |
| `schema_version` | smallint | Không | — |  |
| `cache_key` | text | Không | — |  |
| `doc_kind` | text | Không | — |  |
| `tree_root` | jsonb | Không | — |  |
| `builder_kind` | text | Không | — |  |
| `builder_version` | text | Có | — |  |
| `llm_model` | text | Có | — |  |
| `doc_size_bytes` | bigint | Có | — |  |
| `node_count` | integer | Có | — |  |
| `built_at` | timestamp with time zone | Không | `now()` |  |
| `expires_at` | timestamp with time zone | Có | — |  |

### docsage_schemas

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `schema_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `corpus_hash` | text | Không | — |  |
| `question_class` | character varying(20) | Không | — |  |
| `schema_json` | jsonb | Không | — |  |
| `llm_model` | character varying(64) | Không | — |  |
| `llm_version` | character varying(32) | Không | — |  |
| `token_count` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### docsage_extractions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `extraction_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `schema_id` | uuid | Không | — | → `docsage_schemas` |
| `doc_id` | text | Không | — |  |
| `rows_json` | jsonb | Không | — |  |
| `extraction_status` | character varying(20) | Không | `'ok'::character varying` |  |
| `error_message` | text | Có | — |  |
| `token_count` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
