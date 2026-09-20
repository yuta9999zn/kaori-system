---
sidebar_position: 7
title: Medallion (Bronze/Silver/Gold)
description: bronze_files, silver_dataset_registry, gold_view_registry + dynamic tables
tags: ['medallion', 'bronze', 'silver', 'gold', 'data-warehouse']
---

# 07 — Medallion Layers (Bronze / Silver / Gold)

**Schemas:** `data_bronze`, `data_silver`, `data_gold`
**Owner:** Python backend
**Phase 1 MVP:** ★ Priority 0 (Bronze + Silver basic); Gold mature trong Phase 2

Entities cho 3 lớp Medallion Architecture (Section 2.5 Feature Tree). Mỗi lớp có pattern riêng:
- **Bronze** — raw data as-is, immutable. Object: `Tables`. Load: `Full Load (Truncate & Insert)`. Transformation: `None`.
- **Silver** — cleaned, standardized, normalized. Object: `Tables`. Load: `Full Load`. Transformation: Cleaning/Standardization/Normalization/Derived Columns/Enrichment.
- **Gold** — business-ready, aggregated. Object: `Views`. Load: `None` (on-demand compute). Transformation: Integration/Aggregation/Business Logic.

Áp dụng: **AP-6** (file checksum), **AP-7** (NUMERIC cho numeric columns), Partition monthly cho Silver tables lớn.

---

## Entity list

| # | Entity | Layer | Mutability |
|---|--------|-------|-----------|
| 1 | `bronze_files` | Bronze metadata | Append-only |
| 2 | `bronze_ingestion_log` | Bronze event | Append-only |
| 3 | `silver_dataset_registry` | Silver metadata | Mutable |
| 4 | Silver dynamic tables | Silver | Truncate & Insert |
| 5 | `gold_view_registry` | Gold metadata | Mutable |
| 6 | Gold views (SQL views) | Gold | — |

**Note:** Actual data tables ở Silver được tạo dynamically theo schema user upload (VD: `silver.customers_clean_{enterprise_id}`, `silver.orders_clean_{enterprise_id}`). `silver_dataset_registry` chứa metadata tracking.

---

### 1. bronze_files

**Schema:** `data_bronze.bronze_files`
**Purpose:** Metadata cho mọi file raw user upload. File binary lưu object storage (S3/R2), metadata lưu DB.
**Antipatterns áp dụng:** **AP-6** SHA-256 checksum

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | UUID v7 |
| enterprise_id | UUID | NO | FK | — | Tenant | — |
| file_name | VARCHAR(500) | NO | — | — | Original filename | — |
| file_type | VARCHAR(20) | NO | — | — | CSV/XLSX/XLS/JSON/JSONL/PARQUET | AP-8 |
| file_size_bytes | BIGINT | NO | — | — | — | CHECK ≤ plan limit |
| checksum_sha256 | CHAR(64) | NO | — | — | Content SHA-256 | **AP-6** |
| storage_backend | VARCHAR(20) | NO | — | 'S3' | S3/R2/GCS/LOCAL | — |
| storage_bucket | VARCHAR(200) | NO | — | — | — | — |
| storage_key | VARCHAR(1000) | NO | — | — | Object key path | — |
| rows_estimated | INTEGER | YES | — | — | Sau header detection | — |
| columns_estimated | INTEGER | YES | — | — | — | — |
| uploaded_by | UUID | NO | FK | — | FK → identity.enterprise_users | — |
| source_pipeline_config_id | UUID | YES | FK | — | Link tới pipeline tạo file | — |
| ingestion_status | VARCHAR(20) | NO | — | 'PENDING' | PENDING/SCANNING/READY/ERROR | — |
| virus_scan_result | VARCHAR(20) | YES | — | — | CLEAN/INFECTED/SKIPPED | — |
| uploaded_at | TIMESTAMPTZ | NO | — | now() | — | — |
| ingested_at | TIMESTAMPTZ | YES | — | — | Khi processed vào Silver | — |
| retention_until | TIMESTAMPTZ | NO | — | now() + '90 days' | Auto-delete | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_bronze_ent_uploaded | BTREE | enterprise_id, uploaded_at DESC | List files per tenant |
| idx_bronze_checksum | BTREE | checksum_sha256 | Dedup upload |
| idx_bronze_retention | BTREE | retention_until | Cron cleanup |
| idx_bronze_status | BTREE | ingestion_status | Retry failed |

#### Business rules (Validation Rules §4)
- File size ≤ 50MB (Enterprise) / 20MB (Personal)
- `file_type` ∈ whitelist (Validation Rules)
- virus_scan_result = CLEAN bắt buộc trước ingestion_status = READY
- retention_until default 90 ngày, có thể override per enterprise plan
- Dedup: nếu `checksum_sha256` đã tồn tại trong enterprise → warn user (vẫn cho upload nếu muốn)

---

### 2. bronze_ingestion_log

**Schema:** `data_bronze.bronze_ingestion_log`
**Purpose:** Log mọi ingestion operation (từ file hoặc từ data_source_connection).
**Antipatterns áp dụng:** Append-only, PARTITION BY month

#### Columns

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | Partition key |
| source_type | VARCHAR(20) | FILE_UPLOAD / DATA_SOURCE_CONN / STREAMING |
| source_ref_id | UUID | bronze_files.id or data_source_connections.id |
| rows_ingested | BIGINT | — |
| bytes_ingested | BIGINT | — |
| started_at | TIMESTAMPTZ | Partition key |
| finished_at | TIMESTAMPTZ | — |
| status | VARCHAR(20) | RUNNING/SUCCESS/FAILED |
| error_message | TEXT | — |

**PARTITION:** `BY RANGE (started_at)` monthly.

---

### 3. silver_dataset_registry

**Schema:** `data_silver.silver_dataset_registry`
**Purpose:** Metadata tracking dynamic Silver tables được tạo per enterprise + dataset. Runtime-created tables.
**Antipatterns áp dụng:** **AP-7** (quality_score NUMERIC)

#### Columns

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| dataset_code | VARCHAR(100) | "customers_clean" / "orders_clean" (user-defined) |
| table_name | VARCHAR(200) | Actual table name: `silver.{enterprise_id_hash}_{dataset_code}` |
| source_bronze_file_id | UUID FK | — |
| source_pipeline_run_id | UUID FK | Pipeline run tạo table này |
| column_definitions | JSONB | [{name, type, nullable, source_column, ...}] |
| row_count | BIGINT | Tính tại thời điểm load |
| quality_score | NUMERIC(5,4) | **AP-7** |
| last_refreshed_at | TIMESTAMPTZ | — |
| refresh_mode | VARCHAR(20) | FULL_LOAD / INCREMENTAL (Phase 2) |
| is_active | BOOLEAN | — |
| created_at | TIMESTAMPTZ | — |

#### Indexes
- `uq_silver_ent_dataset` UNIQUE `(enterprise_id, dataset_code)` — 1 registry/dataset/tenant

#### Business rules
- Actual table name có prefix/hash của enterprise_id để tránh conflict cross-tenant
- Refresh = TRUNCATE + INSERT (full load) — simpler, đúng Medallion Silver pattern
- Permission trên actual Silver table: chỉ `kaori_python_app` SELECT/INSERT/TRUNCATE

---

### 4. Silver dynamic tables (VD: `data_silver.ent123_customers_clean`)

Tables này **KHÔNG có schema cố định** trong Domain Entity — schema sinh runtime từ user data + cleaning rules.

**Naming convention:**
- Pattern: `data_silver.ent_{enterprise_id_hex8}_{dataset_code}` (hex8 từ UUID enterprise_id first 8 chars)
- VD: `data_silver.ent_a1b2c3d4_customers_clean`

**Common columns (convention):**

| Column | Type | Notes |
|--------|------|-------|
| customer_external_id | VARCHAR(200) | Required cho CHURN_PREDICTION template |
| row_hash | CHAR(64) | SHA-256 for dedup detection (AP-6) |
| _silver_loaded_at | TIMESTAMPTZ | Metadata: khi load |
| _silver_source_row_num | INTEGER | Reference row gốc Bronze |
| _silver_quality_flags | JSONB | Per-row quality metadata |
| ... (user-mapped columns) | Various | Typed theo schema_profile |

**Type mapping Bronze → Silver:**
- Bronze (string) → Silver (INTEGER/BIGINT/NUMERIC/DATE/TIMESTAMP/TEXT)
- Cleaning rules áp dụng trong SQL INSERT (không staging intermediate)

---

### 5. gold_view_registry

**Schema:** `data_gold.gold_view_registry`
**Purpose:** Metadata cho business-ready views (Gold layer).

#### Columns

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| view_code | VARCHAR(100) | "fact_sales" / "dim_customers" / "kpi_monthly" |
| view_name | VARCHAR(200) | Actual view name |
| view_type | VARCHAR(20) | DIMENSION / FACT / KPI_CARD / FLAT |
| source_silver_tables | JSONB | List of source dataset_codes |
| view_sql | TEXT | SELECT ... FROM ... statement |
| is_materialized | BOOLEAN | True = MATERIALIZED VIEW |
| refresh_frequency | VARCHAR(20) | REALTIME / HOURLY / DAILY (nếu materialized) |
| last_refreshed_at | TIMESTAMPTZ | — |
| business_description | TEXT | "Tổng doanh thu theo tháng" |
| created_at | TIMESTAMPTZ | — |

#### Business rules
- Gold views được tạo bởi Auto Database Design (EP-F07) hoặc user manual (Phase 2)
- Materialized views refresh theo schedule, non-materialized on-demand
- `view_sql` validated syntax trước khi apply (PostgreSQL EXPLAIN)

---

### 6. Gold views (SQL views)

**KHÔNG có entity DB record** — là PostgreSQL views actual.

**Naming:** `data_gold.ent_{enterprise_id_hex8}_{view_code}` (cùng pattern Silver).

**Examples (Retail use case):**

```sql
-- Fact view — denormalized cho fast reporting
CREATE VIEW data_gold.ent_a1b2c3d4_fact_sales AS
SELECT
  o.order_id,
  o.order_date,
  c.customer_external_id,
  c.segment_label,          -- từ customer_segments
  p.product_sku,
  p.category,
  o.quantity,
  o.total_vnd,
  DATE_TRUNC('month', o.order_date) AS month
FROM data_silver.ent_a1b2c3d4_orders_clean o
JOIN data_silver.ent_a1b2c3d4_customers_clean c ON c.customer_external_id = o.customer_external_id
LEFT JOIN analysis.customer_segments seg
  ON seg.enterprise_id = 'a1b2c3d4-...' AND seg.customer_external_id = c.customer_external_id
LEFT JOIN data_silver.ent_a1b2c3d4_products p ON p.product_sku = o.product_sku;
```

```sql
-- KPI monthly view — aggregated
CREATE MATERIALIZED VIEW data_gold.ent_a1b2c3d4_kpi_monthly AS
SELECT
  DATE_TRUNC('month', order_date) AS month,
  COUNT(DISTINCT customer_external_id) AS active_customers,
  SUM(total_vnd)::NUMERIC(14,2) AS revenue_vnd,    -- AP-7
  AVG(total_vnd)::NUMERIC(12,2) AS avg_order_value_vnd
FROM data_gold.ent_a1b2c3d4_fact_sales
GROUP BY 1;
```

---

## Cross-file references

- `bronze_files.source_pipeline_config_id` → `06_Data_Pipeline.md` §pipeline_configs
- `silver_dataset_registry.source_pipeline_run_id` → `06_Data_Pipeline.md` §pipeline_runs
- Gold views consume Silver data + `08_Analysis_Prediction.md` §customer_segments, churn_predictions
- Graph nodes (`09_Knowledge_Graph.md`) reference Bronze/Silver/Gold artifacts

## Kafka events

- Produce: (implicit via pipeline_runs events)
- Consume: `kaori.pipeline.run-completed.v1` → trigger Gold view refresh nếu materialized

## Notes về SQL Antipattern book

- **#11 Phantom Files** — Bronze files binary stored in object storage (S3), metadata + `checksum_sha256` (AP-6) trong DB. Hybrid approach — file quá lớn để lưu BLOB, nhưng checksum đảm bảo integrity khi fetch.
- **#8 Metadata Tribbles fix** — Bronze_ingestion_log PARTITION monthly. Retention 90 days = auto DROP partition cũ.
- **#25 Dogmas** — Gold layer denormalized có chủ đích (star schema với facts/dimensions), KHÔNG 3NF strict. Đây là read-heavy BI layer, normalize quá sâu = query chậm.
- **#17 Spaghetti Query** — Gold views phức tạp chia nhỏ: fact/dim tables riêng, KPI views aggregate từ facts, report views join dim + kpi. KHÔNG 1 view 500 lines.
- **#18 Implicit Columns** — View_sql bắt buộc liệt kê columns cụ thể, KHÔNG `SELECT *`.
- **#6 Polymorphic Associations avoidance** — Silver tables theo naming convention per enterprise (không 1 bảng generic `silver_data(entity_type, data_jsonb)`).
- **#5 EAV avoidance** — Silver tables dynamic columns theo user schema, nhưng column definitions store trong `silver_dataset_registry.column_definitions JSONB` + actual table có typed columns. Không EAV.

---

*Next:* [08_Analysis_Prediction.md](./08_Analysis_Prediction.md)
