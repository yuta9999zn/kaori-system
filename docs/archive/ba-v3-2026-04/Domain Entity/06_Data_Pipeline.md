---
sidebar_position: 6
title: Data Pipeline
description: pipeline_configs, pipeline_runs, schema_profiles, cleaning reports, retail templates
tags: ['pipeline', 'etl', 'data-cleaning']
---

# 06 — Data Pipeline

**Schema:** `pipeline`
**Owner:** Python backend (FastAPI)
**Phase 1 MVP:** ★ Priority 0

Entities cho Data Pipeline Wizard (DP-F01 → DP-F12): pipeline configs, pipeline runs, schema detection, data cleaning reports, analysis templates catalog.

Áp dụng: **AP-6** (file checksum), **AP-7** (quality_score NUMERIC), **AP-8** (pipeline_step_types lookup, templates lookup), immutable step_log.

---

## Entity list

| # | Entity | Type | Mutability | Tenant-scoped |
|---|--------|------|-----------|---------------|
| 1 | `pipeline_configs` | aggregate | Mutable | Yes |
| 2 | `pipeline_runs` | event log (PARTITIONED) | Append-only | Yes |
| 3 | `schema_profiles` | event log | Append-only | Yes |
| 4 | `data_quality_reports` | event log | Append-only | Yes |
| 5 | `data_source_connections` | aggregate | Mutable | Yes |
| 6 | `retail_analysis_templates` | lookup (AP-8) | Mutable | No (global) |
| 7 | `analysis_runs` | aggregate | Mutable (status) | Yes |
| 8 | `pipeline_auto_schemas` (Phase 2) | aggregate | Mutable | Yes |

---

### 1. pipeline_configs

**Schema:** `pipeline.pipeline_configs`
**Purpose:** Configuration của 1 pipeline no-code (5 bước wizard). Tạo bởi Enterprise Manager/Analyst.
**Antipatterns áp dụng:** **AP-8** (pipeline_type lookup), **AP-7** (JSONB config không dùng float)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | Pipeline config ID | UUID v7 |
| enterprise_id | UUID | NO | FK | — | — | Tenant key |
| name | VARCHAR(200) | NO | — | — | "Churn Pipeline Q1 2026" | — |
| description | TEXT | YES | — | — | — | — |
| template_code | VARCHAR(50) | YES | FK | — | FK → retail_analysis_templates | **AP-8** |
| pipeline_type | VARCHAR(30) | NO | — | 'ANALYSIS' | ANALYSIS / ETL_ONLY / STREAMING | — |
| status | VARCHAR(20) | NO | — | 'DRAFT' | DRAFT/ACTIVE/PAUSED/ARCHIVED | AP-8 |
| schedule_cron | VARCHAR(100) | YES | — | — | NULL = manual | — |
| config_json | JSONB | YES | — | '{}' | Step-specific options, **không dùng float trong JSON** | AP-7 |
| source_type | VARCHAR(30) | NO | — | 'FILE_UPLOAD' | FILE_UPLOAD / DATA_SOURCE_CONN | — |
| data_source_connection_id | UUID | YES | FK | — | FK → data_source_connections | — |
| created_by | UUID | NO | FK | — | FK → identity.enterprise_users | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_pipeline_configs_enterprise | BTREE | enterprise_id, status | Filter pipeline per tenant |
| idx_pipeline_configs_template | BTREE | template_code | Analytics by template |
| idx_pipeline_configs_schedule | BTREE | schedule_cron | Cron executor lookup |

#### Business rules (Validation Rules §4)
- source_type = FILE_UPLOAD → data_source_connection_id IS NULL
- source_type = DATA_SOURCE_CONN → data_source_connection_id IS NOT NULL
- config_json validated by Pydantic schema theo template_code
- Schedule cron chỉ hoạt động khi status = ACTIVE

---

### 2. pipeline_runs — PARTITIONED (AP-1 anti-Tribbles)

**Schema:** `pipeline.pipeline_runs`
**Purpose:** Lịch sử chạy pipeline. Append-only, immutable step_log. Partition monthly.
**Antipatterns áp dụng:** PARTITION BY RANGE monthly, **AP-7** (quality_score), immutable step_log

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | UUID v7 |
| pipeline_config_id | UUID | NO | FK | — | — | — |
| enterprise_id | UUID | NO | FK | — | Partition key (composite) | — |
| run_type | VARCHAR(20) | NO | — | 'MANUAL' | MANUAL/SCHEDULED/TRIGGERED | — |
| status | VARCHAR(20) | NO | — | 'RUNNING' | RUNNING/SUCCESS/FAILED/PARTIAL | AP-8 |
| rows_input | INTEGER | YES | — | — | Số rows từ upload/connection | — |
| rows_after_cleaning | INTEGER | YES | — | — | Sau Step 3 | — |
| rows_output | INTEGER | YES | — | — | Output cuối pipeline | — |
| distinct_customers_count | INTEGER | YES | — | — | COUNT DISTINCT customer_external_id (billing basis) | — |
| quality_score_final | NUMERIC(5,4) | YES | — | — | Điểm chất lượng sau cleaning | **AP-7** |
| step_log | JSONB | YES | — | '[]' | Append-only — [{step, status, elapsed_ms, ...}] | Immutable |
| file_upload_ref | UUID | YES | — | — | Reference tới Bronze layer file entity | — |
| started_at | TIMESTAMPTZ | NO | — | now() | Partition key | — |
| finished_at | TIMESTAMPTZ | YES | — | — | NULL khi đang chạy | — |
| duration_ms | INTEGER | YES | — | — | Computed | — |
| error_message | TEXT | YES | — | — | Nếu FAILED | — |

**PARTITION:** `PARTITION BY RANGE (started_at)` monthly — `pipeline_runs_2026_04`, ...

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_pipeline_runs_config | BTREE | pipeline_config_id, started_at DESC | History per pipeline |
| idx_pipeline_runs_ent_status | BTREE | enterprise_id, status, started_at DESC | Dashboard per tenant |
| idx_pipeline_runs_billing | BTREE | enterprise_id, date_trunc('month', started_at) | Billing aggregation |

#### Kafka events
- Produce: `kaori.pipeline.run-completed.v1` khi status → SUCCESS
- Payload includes `distinct_customers_count` cho Java billing aggregation

#### Business rules
- step_log append-only: backend chỉ INSERT mới vào array (JSONB `||` operator), không UPDATE element cũ
- distinct_customers_count = COUNT DISTINCT customer_external_id ở output — **basis cho unique_customers_billed**
- rows_output giữ cho analytics, KHÔNG DÙNG BILL
- Chống gaming split-batch: nếu user chạy pipeline 3 lần/tháng cùng 500 khách → 3 run records, nhưng aggregate DISTINCT = 500 (billing ≠ cộng dồn)

---

### 3. schema_profiles

**Schema:** `pipeline.schema_profiles`
**Purpose:** Output của Step 2 (Nhận diện cột). AI phân tích schema + chất lượng data.
**Antipatterns áp dụng:** **AP-7** (quality metrics NUMERIC)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| pipeline_config_id | UUID | NO | FK | — | — | — |
| enterprise_id | UUID | NO | FK | — | — | Tenant |
| detected_columns | JSONB | NO | — | '[]' | [{name, type, null_rate, sample_values[], ...}] | **AP-7** null_rate NUMERIC |
| row_count_sample | INTEGER | YES | — | — | Số rows được sample | — |
| null_rate_overall | NUMERIC(5,4) | YES | — | — | [0,1] | **AP-7** |
| duplicate_rate | NUMERIC(5,4) | YES | — | — | [0,1] | **AP-7** |
| quality_score | NUMERIC(5,4) | YES | — | — | [0,1] composite score | **AP-7** |
| recommendations | JSONB | YES | — | '[]' | [{step, reason, impact_estimate}] | — |
| required_mapping_complete | BOOLEAN | NO | — | false | True khi user map hết required cols | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_schema_profiles_config | BTREE | pipeline_config_id, created_at DESC | Latest profile per pipeline |
| idx_schema_profiles_quality | BTREE | enterprise_id, quality_score | Reporting data quality trend |

#### Business rules
- Quality warning thresholds (Validation Rules): null_rate > 0.30 HOẶC quality_score < 0.60
- `detected_columns` JSON structure validated by Pydantic
- Required column mapping enforced ở application trước khi move to Step 3

---

### 4. data_quality_reports

**Schema:** `pipeline.data_quality_reports`
**Purpose:** Output của Step 3 (Làm sạch). Report cho từng rule được apply.
**Antipatterns áp dụng:** **AP-7** (quality_delta NUMERIC), immutable append-only

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| pipeline_run_id | UUID | NO | FK | — | — | ON DELETE CASCADE |
| step_name | VARCHAR(100) | NO | — | — | "Remove Duplicates", "Fill Missing..." | — |
| step_order | SMALLINT | NO | — | — | Thứ tự trong wizard | — |
| rule_code | VARCHAR(50) | NO | — | — | REMOVE_DUPLICATES, TRIM_WHITESPACE, ... | AP-8 |
| rows_before | INTEGER | NO | — | — | — | — |
| rows_after | INTEGER | NO | — | — | — | — |
| rows_affected | INTEGER | NO | — | 0 | rows được modify/delete | — |
| quality_delta | NUMERIC(6,4) | YES | — | — | Positive = improved | **AP-7** signed NUMERIC |
| explanation_vi | TEXT | YES | — | — | "Đã xóa 142 dòng trùng lặp..." | Business language |
| details_json | JSONB | YES | — | '{}' | columns affected, params used | — |
| applied_at | TIMESTAMPTZ | NO | — | now() | — | Immutable |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_dqr_run | BTREE | pipeline_run_id, step_order | Ordered display |

#### Business rules
- explanation_vi bắt buộc tiếng Việt business, KHÔNG jargon (null imputation, deduplicate, ...)
- Immutable: REVOKE UPDATE/DELETE from kaori_python_app

---

### 5. data_source_connections

**Schema:** `pipeline.data_source_connections`
**Purpose:** Kết nối tới external data source (CRM, ERP, DB, API). Credentials encrypted.
**Antipatterns áp dụng:** **AP-8** (connector_type), **AP-6** (credentials encrypted AES-GCM)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| enterprise_id | UUID | NO | FK | — | — | Tenant |
| name | VARCHAR(200) | NO | — | — | "Production Postgres" | — |
| connector_type | VARCHAR(50) | NO | FK | — | FK → lookup.connector_types | **AP-8** |
| config_json | JSONB | NO | — | '{}' | host, port, db, etc. (non-secret) | — |
| credentials_encrypted | BYTEA | NO | — | — | AES-GCM ciphertext | — |
| credentials_iv | BYTEA | NO | — | — | IV for AES-GCM | — |
| credentials_kms_key_id | VARCHAR(200) | YES | — | — | KMS key reference | — |
| is_active | BOOLEAN | NO | — | true | — | — |
| last_test_at | TIMESTAMPTZ | YES | — | — | Connection test result | — |
| last_test_status | VARCHAR(20) | YES | — | — | SUCCESS/FAILED | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Connector types (at `lookup.connector_types`)
POSTGRES, MYSQL, MONGODB, REST_API, GRAPHQL, WEBHOOK, HUBSPOT, SALESFORCE, GOOGLE_SHEETS, AIRTABLE, SHOPIFY, WOOCOMMERCE, MISA, KIOTVIET, SAPO (VN), ...

#### Business rules
- Credentials KHÔNG BAO GIỜ decrypt tại API response
- Test connection thông qua backend (không expose secrets cho FE)
- Encryption key stored in KMS (AWS/Vault), rotation quarterly

---

### 6. retail_analysis_templates — AP-8 Lookup

**Schema:** `pipeline.retail_analysis_templates`
**Purpose:** 5 template Retail Phase 1 + các template mở rộng Phase 2/3. AP-8 lookup pattern với active flag.
**Antipatterns áp dụng:** **AP-8** (active flag)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| code | VARCHAR(50) | NO | **PK** | — | Natural PK (AP-3 ID Required fix) | — |
| name | VARCHAR(200) | NO | — | — | Tên hiển thị tiếng Việt | — |
| description | TEXT | YES | — | — | — | — |
| industry_scope | VARCHAR(50) | NO | FK | 'RETAIL' | FK → industry_types | AP-8 |
| required_columns | JSONB | NO | — | '[]' | [{name, type, description}] | — |
| optional_columns | JSONB | YES | — | '[]' | — | — |
| default_config | JSONB | YES | — | '{}' | — | — |
| kpi_description | VARCHAR(500) | YES | — | — | "Churn probability [0,1] per customer" | — |
| min_rows_recommended | INTEGER | YES | — | 1000 | — | — |
| output_table | VARCHAR(100) | YES | — | — | "analysis.churn_predictions" | — |
| active | BOOLEAN | NO | — | true | **AP-8 soft disable** | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Primary Key:** `code` natural key (AP-3 fix — no id column).

#### Template codes seed (Phase 1)

| code | name | output |
|------|------|--------|
| CHURN_PREDICTION | Dự đoán khách rời bỏ | analysis.churn_predictions |
| CUSTOMER_SEGMENTATION | Phân nhóm khách hàng | analysis.customer_segments |
| SALES_FORECAST | Dự báo doanh số | analysis.sales_forecasts (Phase 2) |
| INVENTORY_OPT | Tối ưu tồn kho | analysis.inventory_recommendations (Phase 2) |
| LTV_SCORE | Điểm giá trị vòng đời khách | analysis.ltv_scores (Phase 2) |

---

### 7. analysis_runs

**Schema:** `pipeline.analysis_runs` (cross-referenced from `analysis` schema)
**Purpose:** Lịch sử chạy phân tích từ template. Connect pipeline_run → analysis output tables.
**Antipatterns áp dụng:** **AP-7** (rows_analyzed billing basis)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| pipeline_run_id | UUID | NO | FK | — | Parent pipeline run | — |
| template_code | VARCHAR(50) | NO | FK | — | FK → retail_analysis_templates | AP-8 |
| enterprise_id | UUID | NO | FK | — | Tenant | — |
| status | VARCHAR(20) | NO | — | 'RUNNING' | RUNNING/SUCCESS/FAILED | — |
| result_summary | JSONB | YES | — | '{}' | Tóm tắt top-level | — |
| result_file_path | VARCHAR(500) | YES | — | — | Link object storage (CSV/Parquet) | — |
| rows_analyzed | INTEGER | YES | — | — | Số customer được phân tích | — |
| analysis_tier | VARCHAR(20) | NO | — | 'BASIC' | BASIC / INTERMEDIATE / ADVANCED | — |
| ml_model_version_id | UUID | YES | FK | — | FK → ml_model_versions (nếu ML) | — |
| external_ai_provider | VARCHAR(20) | YES | — | — | NULL = internal LLM, hoặc OPENAI/CLAUDE/GEMINI | — |
| started_at | TIMESTAMPTZ | NO | — | now() | — | — |
| finished_at | TIMESTAMPTZ | YES | — | — | — | — |
| duration_ms | INTEGER | YES | — | — | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_analysis_runs_enterprise | BTREE | enterprise_id, started_at DESC | List per tenant |
| idx_analysis_runs_template | BTREE | template_code, status | Template usage stats |

#### Kafka events
- Produce: `kaori.analysis.completed.v1` khi status → SUCCESS

---

## Cross-file references

- `pipeline_configs.template_code` → `retail_analysis_templates.code` (cùng schema)
- `pipeline_configs.data_source_connection_id` → `data_source_connections.id`
- `pipeline_runs.file_upload_ref` → `07_Medallion_Layers.md` §bronze_files
- `analysis_runs` outputs → `08_Analysis_Prediction.md` §churn_predictions / customer_segments
- `data_source_connections.connector_type` → `15_Shared_Lookups.md` §connector_types

## Kafka events produced

- `kaori.pipeline.run-completed.v1`
- `kaori.analysis.completed.v1`

## Notes về SQL Antipattern book

- **#3 ID Required fix** — `retail_analysis_templates` dùng `code` làm natural PK. KHÔNG cần id UUID vì code là business identifier (CHURN_PREDICTION) + 20-30 rows total. Lookup table điển hình.
- **#8 Metadata Tribbles fix** — `pipeline_runs` PARTITION BY RANGE monthly. 1 logical table, physical partition hidden.
- **#1 Jaywalking fix** — `schema_profiles.detected_columns` dùng JSONB array thay vì concatenated string. Validated by Pydantic schema.
- **#5 EAV avoidance** — `config_json` JSONB có schema theo `template_code` (Pydantic model per template). KHÔNG generic EAV table `pipeline_config_attributes(name, value)`.
- **#11 Phantom Files** — `file_upload_ref` point tới entity ở Bronze layer có checksum AP-6.
- **#13 Fear of Unknown** — `rows_*` NULL = chưa tính (pipeline đang chạy), ≠ 0. Xử lý NULL ở aggregation với COALESCE.

---

*Next:* [07_Medallion_Layers.md](./07_Medallion_Layers.md)
