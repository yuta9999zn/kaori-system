---
code: ENT-ANALYSIS
title: "Thực thể dữ liệu: Phân tích và insight"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/ANALYSIS.json
hash: sha256:028fe3f0c863cb403d75cd2335083501bfc1b3037bb7788e9983ace294b9c40c
---

# Thực thể dữ liệu: Phân tích và insight

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích và insight (ANALYSIS) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-ANALYSIS](FDD-ANALYSIS.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `analysis_runs` | 23 | Có | id | `enterprises`, `pipeline_runs` |
| `analysis_results` | 8 | Có | id | `analysis_runs`, `enterprises` |
| `framework_runs` | 13 | Có | run_id | `enterprises` |
| `maturity_assessments` | 11 | Có | id | `enterprises` |
| `industry_benchmark_snapshot` | 7 | Không | id | — |
| `nov_monthly_digests` | 16 | Có | id | — |
```mermaid
erDiagram
    analysis_runs ||--o{ analysis_results : ""
    enterprises ||--o{ analysis_results : ""
    enterprises ||--o{ analysis_runs : ""
    pipeline_runs ||--o{ analysis_runs : ""
    enterprises ||--o{ framework_runs : ""
    enterprises ||--o{ maturity_assessments : ""
```
## Chi tiết từng bảng

### analysis_runs

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `uuid_generate_v4()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `run_id` | uuid | Có | — | → `pipeline_runs` |
| `templates` | ARRAY | Không | — |  |
| `config` | jsonb | Không | `'{}'::jsonb` |  |
| `status` | character varying(20) | Không | `'queued'::character varying` |  |
| `overview` | jsonb | Có | — |  |
| `started_at` | timestamp with time zone | Có | — |  |
| `completed_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `tier` | character varying(20) | Không | `'basic'::character varying` |  |
| `scope` | character varying(20) | Không | `'single'::character varying` |  |
| `question` | text | Có | — |  |
| `framework` | character varying(20) | Có | — |  |
| `source_ids` | jsonb | Có | — |  |
| `workspace_ids` | ARRAY | Có | — |  |
| `consent_external` | boolean | Không | `false` |  |
| `requires_approval` | boolean | Không | `false` |  |
| `approved_by` | uuid | Có | — |  |
| `approved_at` | timestamp with time zone | Có | — |  |
| `output_schema_repaired` | boolean | Có | — |  |
| `narrative` | text | Có | — |  |
| `created_by_user` | uuid | Có | — |  |

### analysis_results

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `uuid_generate_v4()` |  |
| `analysis_run_id` | uuid | Không | — | → `analysis_runs` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `template_id` | character varying(50) | Không | — |  |
| `status` | character varying(20) | Không | `'running'::character varying` |  |
| `results_payload` | jsonb | Có | — |  |
| `error_message` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### framework_runs

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `run_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `framework_code` | character varying(20) | Không | — |  |
| `question` | text | Không | — |  |
| `source_ref` | character varying(200) | Có | — |  |
| `consent_external` | boolean | Không | `false` |  |
| `status` | character varying(20) | Không | `'queued'::character varying` |  |
| `content_json` | jsonb | Có | — |  |
| `narrative` | text | Có | — |  |
| `last_error` | text | Có | — |  |
| `created_by_user` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `completed_at` | timestamp with time zone | Có | — |  |

### maturity_assessments

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `status` | text | Không | `'running'::text` |  |
| `stage` | text | Có | — |  |
| `scores` | jsonb | Có | — |  |
| `narrative` | text | Có | — |  |
| `suggestions` | jsonb | Có | — |  |
| `error_message` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `completed_at` | timestamp with time zone | Có | — |  |
| `overall_score` | numeric(5,2) | Có | — |  |

### industry_benchmark_snapshot

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `industry` | text | Không | — |  |
| `axis` | text | Không | — |  |
| `tenant_count` | integer | Không | — |  |
| `median_score` | numeric(5,2) | Có | — |  |
| `p75_score` | numeric(5,2) | Có | — |  |
| `computed_at` | timestamp with time zone | Không | `now()` |  |

### nov_monthly_digests

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `month_start` | date | Không | — |  |
| `revenue_vnd` | numeric(14,4) | Không | — |  |
| `cost_vnd` | numeric(14,4) | Không | — |  |
| `nov_vnd` | numeric(14,4) | Không | — |  |
| `revenue_method` | text | Không | `'pre_post'::text` |  |
| `revenue_confidence` | numeric(5,4) | Không | `0.7000` |  |
| `people_cost_vnd` | numeric(14,4) | Không | `0` |  |
| `ai_cost_vnd` | numeric(14,4) | Không | `0` |  |
| `infra_cost_vnd` | numeric(14,4) | Không | `0` |  |
| `integration_cost_vnd` | numeric(14,4) | Không | `0` |  |
| `written_by_workflow_run` | text | Có | — |  |
| `computed_at` | timestamp with time zone | Không | `now()` |  |
| `revision` | integer | Không | `1` |  |
| `notes` | text | Có | — |  |
