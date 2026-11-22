---
code: ENT-DATA
title: "Thực thể dữ liệu: Dữ liệu và pipeline"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/DATA.json
hash: sha256:fbbcaa13101092446e46b7409ea4dbf1ee9d5a452c934f8a06b5427f16641dd7
---

# Thực thể dữ liệu: Dữ liệu và pipeline

| Mục | Nội dung |
|---|---|
| Phân hệ | Dữ liệu và pipeline (DATA) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-DATA](FDD-DATA.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `pipeline_runs` | 19 | Có | run_id | `enterprise_users`, `enterprises` |
| `bronze_files` | 16 | Có | file_id | `branches`, `data_sources`, `departments`, `enterprises`, `pipeline_runs` |
| `bronze_rows` | 10 | Có | row_id | `branches`, `bronze_files`, `data_sources`, `departments`, `enterprises` |
| `canonical_schemas` | 12 | Có | schema_id | `bronze_files`, `enterprises` |
| `cleaning_rules_applied` | 13 | Có | id | `bronze_files`, `enterprises` |
| `silver_rows` | 13 | Có | row_id | `branches`, `bronze_files`, `bronze_rows`, `data_sources`, `departments`, `enterprises`, `pipeline_runs` |
| `gold_features` | 13 | Có | enterprise_id, customer_external_id | `branches`, `departments`, `enterprises` |
| `gold_aggregates` | 6 | Có | enterprise_id, metric_key | `branches`, `departments`, `enterprises` |
| `data_lineage_edges` | 11 | Có | edge_id | `enterprises` |
| `data_sources` | 9 | Có | source_id | `departments`, `enterprises` |
| `mapping_templates` | 15 | Có | template_id | `data_sources`, `departments`, `enterprises` |
```mermaid
erDiagram
    branches ||--o{ bronze_files : ""
    data_sources ||--o{ bronze_files : ""
    departments ||--o{ bronze_files : ""
    enterprises ||--o{ bronze_files : ""
    pipeline_runs ||--o{ bronze_files : ""
    branches ||--o{ bronze_rows : ""
    bronze_files ||--o{ bronze_rows : ""
    data_sources ||--o{ bronze_rows : ""
    departments ||--o{ bronze_rows : ""
    enterprises ||--o{ bronze_rows : ""
    bronze_files ||--o{ canonical_schemas : ""
    enterprises ||--o{ canonical_schemas : ""
    bronze_files ||--o{ cleaning_rules_applied : ""
    enterprises ||--o{ cleaning_rules_applied : ""
    enterprises ||--o{ data_lineage_edges : ""
    departments ||--o{ data_sources : ""
    enterprises ||--o{ data_sources : ""
    branches ||--o{ gold_aggregates : ""
    departments ||--o{ gold_aggregates : ""
    enterprises ||--o{ gold_aggregates : ""
    branches ||--o{ gold_features : ""
    departments ||--o{ gold_features : ""
    enterprises ||--o{ gold_features : ""
    data_sources ||--o{ mapping_templates : ""
    departments ||--o{ mapping_templates : ""
    enterprises ||--o{ mapping_templates : ""
    enterprise_users ||--o{ pipeline_runs : ""
    enterprises ||--o{ pipeline_runs : ""
    branches ||--o{ silver_rows : ""
    bronze_files ||--o{ silver_rows : ""
    bronze_rows ||--o{ silver_rows : ""
    data_sources ||--o{ silver_rows : ""
    departments ||--o{ silver_rows : ""
    enterprises ||--o{ silver_rows : ""
    pipeline_runs ||--o{ silver_rows : ""
```
## Chi tiết từng bảng

### pipeline_runs

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `run_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `uploaded_by` | uuid | Có | — | → `enterprise_users` |
| `filename` | character varying(500) | Có | — |  |
| `original_size_bytes` | bigint | Có | — |  |
| `file_sha256` | character(64) | Có | — |  |
| `mime_type` | character varying(100) | Có | — |  |
| `detected_language` | character varying(10) | Có | — |  |
| `sheet_count` | integer | Có | — |  |
| `row_count_bronze` | integer | Có | — |  |
| `row_count_silver` | integer | Có | — |  |
| `quality_score` | numeric(5,4) | Có | — |  |
| `status` | character varying(30) | Không | `'uploading'::character varying` |  |
| `error_message` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `quality_dimensions` | jsonb | Không | `'{}'::jsonb` |  |
| `cleaning_started_at` | timestamp with time zone | Có | — |  |
| `metrics` | jsonb | Có | — |  |

### bronze_files

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `file_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `run_id` | uuid | Không | — | → `pipeline_runs` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `sheet_name` | character varying(200) | Có | — |  |
| `sheet_index` | integer | Không | `0` |  |
| `detected_purpose` | character varying(50) | Có | — |  |
| `detected_language` | character varying(10) | Có | — |  |
| `header_row` | integer | Không | `0` |  |
| `row_count` | integer | Có | — |  |
| `col_count` | integer | Có | — |  |
| `file_format` | character varying(20) | Có | — |  |
| `metadata` | jsonb | Không | `'{}'::jsonb` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `branch_id` | uuid | Có | — | → `branches` |
| `department_id` | uuid | Có | — | → `departments` |
| `source_id` | uuid | Có | — | → `data_sources` |

### bronze_rows

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `row_id` (PK) | bigint | Không | `nextval('bronze_rows_row_id_seq'::regclass)` |  |
| `file_id` | uuid | Không | — | → `bronze_files` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `row_index` | integer | Không | — |  |
| `raw_data` | jsonb | Không | — |  |
| `row_hash` | character(64) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `branch_id` | uuid | Có | — | → `branches` |
| `department_id` | uuid | Có | — | → `departments` |
| `source_id` | uuid | Có | — | → `data_sources` |

### canonical_schemas

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `schema_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `file_id` | uuid | Không | — | → `bronze_files` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `source_column` | character varying(200) | Không | — |  |
| `canonical_name` | character varying(100) | Không | — |  |
| `data_type` | character varying(30) | Không | `'text'::character varying` |  |
| `confidence` | numeric(5,4) | Không | `0` |  |
| `method` | character varying(30) | Có | — |  |
| `user_confirmed` | boolean | Không | `false` |  |
| `user_override` | character varying(100) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### cleaning_rules_applied

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | bigint | Không | `nextval('cleaning_rules_applied_id_seq'::regclass)` |  |
| `file_id` | uuid | Không | — | → `bronze_files` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `rule_id` | character varying(100) | Không | — |  |
| `rule_category` | character varying(30) | Không | — |  |
| `affected_column` | character varying(100) | Có | — |  |
| `rows_affected` | integer | Không | `0` |  |
| `user_approved` | boolean | Không | `false` |  |
| `applied_at` | timestamp with time zone | Không | `now()` |  |
| `apply_id` | uuid | Có | — |  |
| `seq` | integer | Có | — |  |
| `duration_ms` | integer | Có | — |  |
| `samples` | jsonb | Có | — |  |

### silver_rows

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `row_id` (PK) | bigint | Không | `nextval('silver_rows_row_id_seq'::regclass)` |  |
| `file_id` | uuid | Không | — | → `bronze_files` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `bronze_row_id` | bigint | Không | — | → `bronze_rows` |
| `row_index` | integer | Không | — |  |
| `row_data` | jsonb | Không | — |  |
| `applied_rules` | ARRAY | Không | `'{}'::text[]` |  |
| `quality_score` | numeric(5,4) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `run_id` | uuid | Có | — | → `pipeline_runs` |
| `branch_id` | uuid | Có | — | → `branches` |
| `department_id` | uuid | Có | — | → `departments` |
| `source_id` | uuid | Có | — | → `data_sources` |

### gold_features

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | — | → `enterprises` |
| `customer_external_id` (PK) | text | Không | — |  |
| `revenue_at_risk` | numeric(14,4) | Không | `0` |  |
| `last_purchase_at` | timestamp with time zone | Có | — |  |
| `total_purchases` | numeric(14,4) | Có | — |  |
| `purchase_count` | integer | Không | `0` |  |
| `avg_purchase_value` | numeric(14,4) | Có | — |  |
| `is_actioned` | boolean | Không | `false` |  |
| `actioned_at` | timestamp with time zone | Có | — |  |
| `computed_at` | timestamp with time zone | Không | `now()` |  |
| `actioned_by_user` | uuid | Có | — |  |
| `branch_id` | uuid | Có | — | → `branches` |
| `department_id` | uuid | Có | — | → `departments` |

### gold_aggregates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | — | → `enterprises` |
| `metric_key` (PK) | text | Không | — |  |
| `metric_value` | numeric(14,4) | Không | — |  |
| `computed_at` | timestamp with time zone | Không | `now()` |  |
| `branch_id` | uuid | Có | — | → `branches` |
| `department_id` | uuid | Có | — | → `departments` |

### data_lineage_edges

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `edge_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `from_kind` | character varying(64) | Không | — |  |
| `from_id` | character varying(200) | Không | — |  |
| `to_kind` | character varying(64) | Không | — |  |
| `to_id` | character varying(200) | Không | — |  |
| `transformation` | character varying(128) | Không | — |  |
| `run_id` | uuid | Có | — |  |
| `node_id` | uuid | Có | — |  |
| `metadata` | jsonb | Không | `'{}'::jsonb` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### data_sources

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `source_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `department_id` | uuid | Không | — | → `departments` |
| `name` | character varying(200) | Không | — |  |
| `source_kind` | character varying(32) | Không | — |  |
| `config` | jsonb | Không | `'{}'::jsonb` |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### mapping_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `department_id` | uuid | Không | — | → `departments` |
| `source_id` | uuid | Không | — | → `data_sources` |
| `name` | character varying(200) | Không | — |  |
| `file_pattern` | character varying(200) | Không | — |  |
| `file_kind` | character varying(20) | Không | — |  |
| `column_mapping` | jsonb | Không | — |  |
| `domain` | character varying(40) | Có | — |  |
| `created_by_user` | uuid | Có | — |  |
| `confirmed_count` | integer | Không | `0` |  |
| `last_used_at` | timestamp with time zone | Có | — |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
