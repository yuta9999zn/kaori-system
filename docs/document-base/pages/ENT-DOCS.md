---
code: ENT-DOCS
title: "Thực thể dữ liệu: Tài liệu, hợp đồng và phê duyệt"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/DOCS.json
hash: sha256:1aa827206172c36144af7e10004259aa080bf49a884f0807bb2d655d568fb665
---

# Thực thể dữ liệu: Tài liệu, hợp đồng và phê duyệt

| Mục | Nội dung |
|---|---|
| Phân hệ | Tài liệu, hợp đồng và phê duyệt (DOCS) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-DOCS](FDD-DOCS.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `document_folder` | 17 | Có | folder_id | `bronze_files`, `document_type_template` |
| `document_folder_version` | 10 | Có | version_id | `bronze_files`, `document_folder` |
| `document_repository_file` | 29 | Có | doc_id | `bronze_files`, `document_folder`, `document_type_template` |
| `document_type_template` | 17 | Có | template_id | `approval_chains` |
| `document_note` | 7 | Có | note_id | `document_repository_file` |
| `document_collection_insight` | 16 | Có | insight_id | — |
| `document_analysis` | 8 | Có | analysis_id | `workflow_step_documents` |
| `workflow_step_documents` | 24 | Có | attachment_id | `bronze_files`, `workflow_nodes`, `workflow_step_document_requirements`, `workflow_step_folders`, `workflows` |
| `workflow_step_document_requirements` | 15 | Có | requirement_id | `bronze_files`, `document_type_template`, `workflow_nodes`, `workflows` |
| `contracts` | 20 | Có | contract_id | `bronze_files` |
| `contract_parties` | 10 | Có | party_id | `contracts` |
| `contract_signatures` | 10 | Có | signature_id | `contract_parties`, `contracts` |
| `approval_chains` | 7 | Có | chain_id | — |
| `approval_levels` | 11 | Có | level_id | `approval_chains` |
| `approval_delegations` | 8 | Có | delegation_id | — |
| `user_department_roles` | 6 | Có | id | — |
| `dossier` | 11 | Có | dossier_id | `enterprises` |
| `dossier_member` | 6 | Có | member_id | `document_repository_file`, `dossier`, `enterprises` |
| `dossier_report` | 14 | Có | report_id | `dossier`, `enterprises` |
```mermaid
erDiagram
    approval_chains ||--o{ approval_levels : ""
    contracts ||--o{ contract_parties : ""
    contract_parties ||--o{ contract_signatures : ""
    contracts ||--o{ contract_signatures : ""
    bronze_files ||--o{ contracts : ""
    workflow_step_documents ||--o{ document_analysis : ""
    bronze_files ||--o{ document_folder : ""
    document_type_template ||--o{ document_folder : ""
    bronze_files ||--o{ document_folder_version : ""
    document_folder ||--o{ document_folder_version : ""
    document_repository_file ||--o{ document_note : ""
    bronze_files ||--o{ document_repository_file : ""
    document_folder ||--o{ document_repository_file : ""
    document_type_template ||--o{ document_repository_file : ""
    approval_chains ||--o{ document_type_template : ""
    enterprises ||--o{ dossier : ""
    document_repository_file ||--o{ dossier_member : ""
    dossier ||--o{ dossier_member : ""
    enterprises ||--o{ dossier_member : ""
    dossier ||--o{ dossier_report : ""
    enterprises ||--o{ dossier_report : ""
    bronze_files ||--o{ workflow_step_document_requirements : ""
    document_type_template ||--o{ workflow_step_document_requirements : ""
    workflow_nodes ||--o{ workflow_step_document_requirements : ""
    workflows ||--o{ workflow_step_document_requirements : ""
    bronze_files ||--o{ workflow_step_documents : ""
    workflow_nodes ||--o{ workflow_step_documents : ""
    workflow_step_document_requirements ||--o{ workflow_step_documents : ""
    workflow_step_folders ||--o{ workflow_step_documents : ""
    workflows ||--o{ workflow_step_documents : ""
```
## Chi tiết từng bảng

### document_folder

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `folder_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `external_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `parent_id` | uuid | Có | — | → `document_folder` |
| `path` | text | Không | — |  |
| `name_vi` | character varying(200) | Không | — |  |
| `sort_order` | integer | Không | `0` |  |
| `archive_after` | timestamp with time zone | Có | — |  |
| `deleted_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `body_md` | text | Có | — |  |
| `default_template_id` | uuid | Có | — | → `document_type_template` |
| `sample_file_id` | uuid | Có | — | → `bronze_files` |
| `default_labels` | ARRAY | Không | `'{}'::text[]` |  |
| `page_version` | integer | Không | `1` |  |

### document_folder_version

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `version_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `folder_id` | uuid | Không | — | → `document_folder` |
| `enterprise_id` | uuid | Không | — |  |
| `version_no` | integer | Không | — |  |
| `body_md` | text | Có | — |  |
| `template_snapshot` | jsonb | Có | — |  |
| `sample_file_id` | uuid | Có | — | → `bronze_files` |
| `edited_by` | uuid | Có | — |  |
| `edited_at` | timestamp with time zone | Không | `now()` |  |
| `change_note` | text | Có | — |  |

### document_repository_file

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `doc_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `external_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `folder_id` | uuid | Không | — | → `document_folder` |
| `file_id` | uuid | Có | — | → `bronze_files` |
| `name_vi` | character varying(300) | Không | — |  |
| `doc_type` | character varying(40) | Có | — |  |
| `status` | character varying(24) | Không | `'active'::character varying` |  |
| `version` | integer | Không | `1` |  |
| `supersedes` | uuid | Có | — | → `document_repository_file` |
| `superseded_by` | uuid | Có | — |  |
| `is_current` | boolean | Không | `true` |  |
| `change_reason` | text | Có | — |  |
| `valid_until` | timestamp with time zone | Có | — |  |
| `storage_tier` | character varying(8) | Không | `'hot'::character varying` |  |
| `sha256` | character(64) | Có | — |  |
| `uploaded_by` | uuid | Có | — |  |
| `uploaded_at` | timestamp with time zone | Không | `now()` |  |
| `deleted_at` | timestamp with time zone | Có | — |  |
| `doc_date` | date | Có | — |  |
| `period_kind` | character varying(8) | Có | — |  |
| `template_id` | uuid | Có | — | → `document_type_template` |
| `metadata` | jsonb | Không | `'{}'::jsonb` |  |
| `labels` | ARRAY | Không | `'{}'::text[]` |  |
| `metadata_completeness` | numeric(5,4) | Có | — |  |
| `validated_page_version` | integer | Có | — |  |
| `content` | jsonb | Có | — |  |
| `doc_kind` | character varying(12) | Không | `'file'::character varying` |  |

### document_type_template

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `template_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `external_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Có | — |  |
| `department_id` | uuid | Có | — |  |
| `type_key` | character varying(40) | Không | — |  |
| `name_vi` | character varying(200) | Không | — |  |
| `icon` | character varying(16) | Có | — |  |
| `description` | text | Có | — |  |
| `metadata_schema` | jsonb | Không | `'[]'::jsonb` |  |
| `section_outline` | jsonb | Không | `'[]'::jsonb` |  |
| `default_labels` | ARRAY | Không | `'{}'::text[]` |  |
| `requires_approval` | boolean | Không | `false` |  |
| `approval_chain_id` | uuid | Có | — | → `approval_chains` |
| `is_active` | boolean | Không | `true` |  |
| `created_by` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### document_note

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `note_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `doc_id` | uuid | Không | — | → `document_repository_file` |
| `body_md` | text | Không | — |  |
| `author_id` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `deleted_at` | timestamp with time zone | Có | — |  |

### document_collection_insight

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `insight_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `external_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Có | — |  |
| `scope_kind` | character varying(8) | Không | — |  |
| `scope` | jsonb | Không | — |  |
| `doc_count` | integer | Có | — |  |
| `status` | character varying(12) | Không | `'pending'::character varying` |  |
| `model` | character varying(40) | Có | — |  |
| `stats` | jsonb | Không | `'{}'::jsonb` |  |
| `summary` | text | Có | — |  |
| `findings` | jsonb | Không | `'[]'::jsonb` |  |
| `error` | text | Có | — |  |
| `requested_by` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `completed_at` | timestamp with time zone | Có | — |  |

### document_analysis

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `analysis_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `attachment_id` | uuid | Không | — | → `workflow_step_documents` |
| `model` | character varying(40) | Không | `'rules-only'::character varying` |  |
| `summary` | text | Có | — |  |
| `key_fields` | jsonb | Không | `'[]'::jsonb` |  |
| `risks` | jsonb | Không | `'[]'::jsonb` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### workflow_step_documents

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `attachment_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `node_id` | uuid | Không | — | → `workflow_nodes` |
| `file_id` | uuid | Không | — | → `bronze_files` |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `document_kind` | character varying(50) | Có | — |  |
| `uploaded_by` | uuid | Có | — |  |
| `uploaded_at` | timestamp with time zone | Không | `now()` |  |
| `notes` | text | Có | — |  |
| `folder_id` | uuid | Có | — | → `workflow_step_folders` |
| `workspace_id` | uuid | Không | — |  |
| `requirement_id` | uuid | Có | — | → `workflow_step_document_requirements` |
| `doc_class` | character varying(16) | Có | — |  |
| `status` | character varying(24) | Không | `'da_nop'::character varying` |  |
| `version` | integer | Không | `1` |  |
| `supersedes` | uuid | Có | — | → `workflow_step_documents` |
| `superseded_by` | uuid | Có | — | → `workflow_step_documents` |
| `change_reason` | text | Có | — |  |
| `is_current` | boolean | Không | `true` |  |
| `reviewed_by` | uuid | Có | — |  |
| `reviewed_at` | timestamp with time zone | Có | — |  |
| `review_note` | text | Có | — |  |
| `valid_until` | timestamp with time zone | Có | — |  |

### workflow_step_document_requirements

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `requirement_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `node_id` | uuid | Không | — | → `workflow_nodes` |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `doc_class` | character varying(16) | Không | — |  |
| `name_vi` | character varying(200) | Không | — |  |
| `description` | text | Có | — |  |
| `is_required` | boolean | Không | `true` |  |
| `allowed_formats` | ARRAY | Không | `ARRAY['pdf'::text, 'docx'::text, 'xlsx'::text, 'csv'::text, ` |  |
| `template_file_id` | uuid | Có | — | → `bronze_files` |
| `sort_order` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `doc_template_id` | uuid | Có | — | → `document_type_template` |

### contracts

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `contract_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `workflow_run_id` | uuid | Có | — |  |
| `contract_no` | character varying(40) | Không | — |  |
| `title` | character varying(240) | Không | — |  |
| `contract_type` | character varying(60) | Có | — |  |
| `status` | character varying(16) | Không | `'nhap'::character varying` |  |
| `value_vnd` | numeric(20,0) | Có | — |  |
| `currency` | character varying(8) | Không | `'VND'::character varying` |  |
| `effective_at` | timestamp with time zone | Có | — |  |
| `expires_at` | timestamp with time zone | Có | — |  |
| `template_file_id` | uuid | Có | — | → `bronze_files` |
| `signed_file_id` | uuid | Có | — | → `bronze_files` |
| `renewal_type` | character varying(16) | Không | `'manual'::character varying` |  |
| `sign_mode` | character varying(16) | Không | `'all'::character varying` |  |
| `required_signatures` | integer | Có | — |  |
| `created_by` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### contract_parties

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `party_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `contract_id` | uuid | Không | — | → `contracts` |
| `enterprise_id` | uuid | Không | — |  |
| `party_role` | character varying(80) | Không | — |  |
| `internal_user_id` | uuid | Có | — |  |
| `external_name` | character varying(200) | Có | — |  |
| `external_email` | character varying(200) | Có | — |  |
| `sign_order` | integer | Không | `1` |  |
| `has_signed` | boolean | Không | `false` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### contract_signatures

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `signature_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `contract_id` | uuid | Không | — | → `contracts` |
| `party_id` | uuid | Không | — | → `contract_parties` |
| `enterprise_id` | uuid | Không | — |  |
| `signed_by_user_id` | uuid | Có | — |  |
| `signer_label` | character varying(200) | Không | — |  |
| `signer_ip` | character varying(64) | Có | — |  |
| `document_sha256` | character varying(64) | Có | — |  |
| `method` | character varying(20) | Không | `'internal_click'::character varying` |  |
| `signed_at` | timestamp with time zone | Không | `now()` |  |

### approval_chains

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `chain_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `name` | character varying(160) | Không | — |  |
| `name_vi` | character varying(160) | Có | — |  |
| `description` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### approval_levels

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `level_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `chain_id` | uuid | Không | — | → `approval_chains` |
| `enterprise_id` | uuid | Không | — |  |
| `level_no` | integer | Không | — |  |
| `approver_roles` | ARRAY | Không | — |  |
| `mode` | character varying(16) | Không | `'one'::character varying` |  |
| `required_count` | integer | Có | — |  |
| `sla_minutes` | integer | Không | `1440` |  |
| `on_timeout` | character varying(16) | Không | `'escalate'::character varying` |  |
| `escalate_to_role` | character varying(40) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### approval_delegations

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `delegation_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `from_user_id` | uuid | Không | — |  |
| `to_user_id` | uuid | Không | — |  |
| `reason` | text | Có | — |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `expires_at` | timestamp with time zone | Có | — |  |

### user_department_roles

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `user_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `functional_role` | character varying(20) | Không | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### dossier

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `dossier_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `external_ref` | text | Không | `gen_ulid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `name_vi` | character varying(300) | Không | — |  |
| `stage` | character varying(24) | Không | `'pre_seed'::character varying` |  |
| `status` | character varying(16) | Không | `'draft'::character varying` |  |
| `note` | text | Có | — |  |
| `created_by` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `deleted_at` | timestamp with time zone | Có | — |  |

### dossier_member

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `member_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `dossier_id` | uuid | Không | — | → `dossier` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `doc_id` | uuid | Không | — | → `document_repository_file` |
| `doc_kind` | character varying(32) | Không | — |  |
| `added_at` | timestamp with time zone | Không | `now()` |  |

### dossier_report

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `report_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `dossier_id` | uuid | Không | — | → `dossier` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `readiness` | numeric(5,4) | Không | `0` |  |
| `coverage` | jsonb | Không | `'{}'::jsonb` |  |
| `claims` | jsonb | Không | `'[]'::jsonb` |  |
| `contradictions` | jsonb | Không | `'[]'::jsonb` |  |
| `risks` | jsonb | Không | `'[]'::jsonb` |  |
| `framework` | jsonb | Không | `'{}'::jsonb` |  |
| `next_steps` | jsonb | Không | `'[]'::jsonb` |  |
| `gaps` | jsonb | Không | `'[]'::jsonb` |  |
| `model` | character varying(40) | Không | `'rules-only'::character varying` |  |
| `degraded` | boolean | Không | `false` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
