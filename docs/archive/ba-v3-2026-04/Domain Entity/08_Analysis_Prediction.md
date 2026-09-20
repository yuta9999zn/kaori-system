---
sidebar_position: 8
title: Analysis & Prediction
description: churn_predictions CORE, customer_segments, framework_results (SWOT/6W/2H)
tags: ['analysis', 'churn', 'prediction', 'segmentation']
---

# 08 — Analysis & Prediction

**Schema:** `analysis`
**Owner:** Python backend (FastAPI)
**Phase 1 MVP:** ★ Priority 0 (CHURN + SEGMENT), Phase 2 cho SALES_FORECAST/INVENTORY/LTV

Entities output của các phân tích: churn predictions, customer segments, và các output tables khác. Core KPI cho Retail (revenue_at_risk). Là basis cho North Star metric và ROI Hybrid billing.

Áp dụng: **AP-1** (framework results junction), **AP-5** (analysis_run_metrics 1:1), **AP-7** (probability/revenue NUMERIC), immutable predictions.

---

## Entity list

| # | Entity | Type | Mutability | Tenant-scoped |
|---|--------|------|-----------|---------------|
| 1 | `churn_predictions` | event log (PARTITIONED) | Append-only + is_actioned Mutable | Yes |
| 2 | `customer_segments` | event log | Append-only | Yes |
| 3 | `sales_forecasts` (Phase 2) | event log | Append-only | Yes |
| 4 | `ltv_scores` (Phase 2) | event log | Append-only | Yes |
| 5 | `inventory_recommendations` (Phase 2) | event log | Append-only | Yes |
| 6 | `framework_results` | aggregate | Mutable | Yes |
| 7 | `framework_cells` | detail (AP-1 junction) | Mutable | Yes |
| 8 | `analysis_run_metrics` | 1:1 (AP-5) | Immutable | Yes |

---

### 1. churn_predictions — CORE Kaori entity

**Schema:** `analysis.churn_predictions`
**Purpose:** Output của template CHURN_PREDICTION. Core KPI cho Retail. Driver của North Star metric và ROI Hybrid billing.
**Antipatterns áp dụng:** **AP-7** (probability/revenue NUMERIC), PARTITION BY RANGE, mixed mutability (body immutable, is_actioned mutable)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | UUID v7 |
| analysis_run_id | UUID | NO | FK | — | FK → pipeline.analysis_runs | ON DELETE CASCADE |
| enterprise_id | UUID | NO | FK | — | Partition key | — |
| customer_external_id | VARCHAR(200) | NO | — | — | ID khách TỪ enterprise system (KHÔNG PII) | — |
| churn_probability | NUMERIC(5,4) | NO | — | — | [0,1] | **AP-7** CHECK ≥0 ≤1 |
| churn_risk_label | VARCHAR(20) | NO | — | — | HIGH/MEDIUM/LOW derived | Generated column |
| revenue_at_risk_vnd | NUMERIC(12,4) | YES | — | — | Doanh thu ước tính mất nếu churn | **AP-7** ≥0 |
| top_factors | JSONB | NO | — | '[]' | ≥3 factors tiếng Việt | Business language only |
| recommended_action | VARCHAR(200) | YES | — | — | "Gửi voucher 10%", "Gọi chăm sóc" | — |
| is_actioned | BOOLEAN | NO | — | false | Mark by user (DP-F08) | Mutable field |
| actioned_at | TIMESTAMPTZ | YES | — | — | Khi mark true | — |
| actioned_by | UUID | YES | FK | — | FK → identity.enterprise_users | — |
| action_note | TEXT | YES | — | — | — | — |
| prediction_date | DATE | NO | — | CURRENT_DATE | Ngày dự đoán (partition key) | — |
| ml_model_version_id | UUID | YES | FK | — | FK → studio.ml_model_versions | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

**PARTITION:** `PARTITION BY RANGE (prediction_date)` monthly.

**Generated column:**
```sql
churn_risk_label VARCHAR(20) GENERATED ALWAYS AS (
  CASE
    WHEN churn_probability > 0.7 THEN 'HIGH'
    WHEN churn_probability > 0.4 THEN 'MEDIUM'
    ELSE 'LOW'
  END
) STORED
```

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_churn_ent_date | BTREE | enterprise_id, prediction_date DESC | Dashboard timeline |
| idx_churn_risk | BTREE | enterprise_id, churn_risk_label | Count HIGH risk |
| idx_churn_prob_desc | BTREE | enterprise_id, churn_probability DESC | Top HIGH risk list |
| idx_churn_actioned | BTREE | enterprise_id, is_actioned, actioned_at | ROI Hybrid aggregation |
| idx_churn_customer | BTREE | enterprise_id, customer_external_id | Lookup per customer |
| uq_churn_run_customer | UNIQUE | analysis_run_id, customer_external_id | 1 prediction/customer/run |

#### Constraints (Validation Rules §4 Analysis)
- CHECK `churn_probability BETWEEN 0 AND 1`
- CHECK `revenue_at_risk_vnd >= 0`
- CHECK `jsonb_array_length(top_factors) >= 3` — ≥3 factors tiếng Việt
- `customer_external_id` KHÔNG chứa PII (email, phone, name) — chỉ ID hệ thống enterprise

#### Business rules
- Body (churn_probability, revenue_at_risk, top_factors) IMMUTABLE sau khi insert
- Chỉ is_actioned/actioned_at/actioned_by/action_note UPDATE được — audit trail bắt buộc
- Khi is_actioned = true → trigger Kafka event cho ROI Hybrid calculator
- North Star = SUM(revenue_at_risk_vnd) WHERE churn_risk_label='HIGH' AND is_actioned=true
- Billing DISTINCT `customer_external_id` → `billing.enterprise_monthly_billing.unique_customers_billed`

#### Kafka events
- Produce: `kaori.analysis.churn-predicted.v1` (batch) khi analysis_run complete
- Produce: `kaori.analysis.churn-actioned.v1` khi is_actioned → true (Phase 2 — ROI Hybrid trigger)

---

### 2. customer_segments

**Schema:** `analysis.customer_segments`
**Purpose:** Output của template CUSTOMER_SEGMENTATION. Phân nhóm khách: VIP / At Risk / Dormant / New / Regular.
**Antipatterns áp dụng:** **AP-7** (confidence NUMERIC)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| analysis_run_id | UUID | NO | FK | — | — | ON DELETE CASCADE |
| enterprise_id | UUID | NO | FK | — | Tenant | — |
| customer_external_id | VARCHAR(200) | NO | — | — | KHÔNG PII | — |
| segment_label | VARCHAR(100) | NO | — | — | "VIP", "At Risk", "Dormant" | — |
| segment_code | VARCHAR(50) | NO | — | — | "VIP", "AT_RISK" (for automation) | AP-8 style |
| confidence | NUMERIC(5,4) | NO | — | — | [0,1] | **AP-7** |
| features | JSONB | YES | — | '{}' | Top features contributing | — |
| segment_rank | SMALLINT | YES | — | — | Ranking within segment (1=top VIP) | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_segments_ent_label | BTREE | enterprise_id, segment_label | Count by segment |
| idx_segments_run | BTREE | analysis_run_id | — |
| uq_segments_run_customer | UNIQUE | analysis_run_id, customer_external_id | 1 segment/customer/run |
| idx_segments_customer | BTREE | enterprise_id, customer_external_id | Lookup per customer |

#### Constraints
- CHECK `confidence BETWEEN 0 AND 1`

---

### 3. sales_forecasts (Phase 2)

**Schema:** `analysis.sales_forecasts`
**Purpose:** Output của template SALES_FORECAST. Dự báo 4 tuần tới.

#### Columns summary

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | — |
| analysis_run_id | UUID FK | — |
| enterprise_id | UUID FK | — |
| forecast_period | DATERANGE | PostgreSQL range type (e.g. `[2026-04-01,2026-04-08)`) |
| forecasted_revenue_vnd | NUMERIC(14,2) | **AP-7** |
| forecast_lower_bound | NUMERIC(14,2) | 95% CI lower |
| forecast_upper_bound | NUMERIC(14,2) | 95% CI upper |
| actual_revenue_vnd | NUMERIC(14,2) | Null → filled ex-post |
| mape_pct | NUMERIC(5,4) | Mean Absolute % Error |
| model_type | VARCHAR(50) | ARIMA/PROPHET/XGBOOST |
| created_at | TIMESTAMPTZ | — |

**Note:** Dùng `DATERANGE` (PostgreSQL native) thay vì 2 column `start_date + end_date` — tránh anti #7 Multi-Column Attributes khi có thể.

---

### 4. ltv_scores (Phase 2)

**Schema:** `analysis.ltv_scores`
**Purpose:** Customer Lifetime Value score.

#### Columns summary

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | — |
| analysis_run_id | UUID FK | — |
| enterprise_id | UUID FK | — |
| customer_external_id | VARCHAR(200) | — |
| ltv_score_vnd | NUMERIC(14,2) | Total estimated lifetime revenue, **AP-7** |
| cohort_month | DATE | Khách hàng first-purchased tháng nào |
| tenure_months | INTEGER | Số tháng đã là khách |
| purchase_count | INTEGER | — |
| avg_order_value_vnd | NUMERIC(12,2) | **AP-7** |
| churn_probability | NUMERIC(5,4) | Link tới churn_predictions |
| created_at | TIMESTAMPTZ | — |

---

### 5. inventory_recommendations (Phase 2)

**Schema:** `analysis.inventory_recommendations`
**Purpose:** Tối ưu tồn kho.

#### Columns summary

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | — |
| analysis_run_id | UUID FK | — |
| enterprise_id | UUID FK | — |
| sku_external_id | VARCHAR(200) | — |
| current_stock | NUMERIC(10,2) | **AP-7** |
| recommended_reorder_point | NUMERIC(10,2) | **AP-7** |
| recommended_safety_stock | NUMERIC(10,2) | **AP-7** |
| optimal_quantity | NUMERIC(10,2) | **AP-7** |
| expected_stockout_risk | NUMERIC(5,4) | [0,1] **AP-7** |

---

### 6. framework_results

**Schema:** `analysis.framework_results`
**Purpose:** Kết quả phân tích từ frameworks (SWOT / 6W / 2H / Fishbone / MoM) — Section 2.9 Feature Tree.
**Antipatterns áp dụng:** **AP-8** (framework_type), parent cho junction cells

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| analysis_run_id | UUID | YES | FK | — | Liên kết tới analysis_run (optional) | — |
| enterprise_id | UUID | NO | FK | — | — | Tenant |
| framework_type | VARCHAR(30) | NO | — | — | SWOT / 6W / 2H / FISHBONE / MOM | AP-8 |
| title | VARCHAR(500) | YES | — | — | "SWOT Q1 2026" | — |
| context_description | TEXT | YES | — | — | Context for AI fill | — |
| ai_generated | BOOLEAN | NO | — | true | True nếu AI auto-fill | — |
| status | VARCHAR(20) | NO | — | 'DRAFT' | DRAFT/FINALIZED | — |
| created_by | UUID | NO | FK | — | FK → identity.enterprise_users | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

---

### 7. framework_cells — Junction (AP-1 style)

**Schema:** `analysis.framework_cells`
**Purpose:** Từng ô trong framework (Strength, Weakness, What, Where, ...). Junction với compound PK.
**Antipatterns áp dụng:** **AP-1** compound PK (framework_result_id, cell_key)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| framework_result_id | UUID | NO | **PK, FK** | — | FK → framework_results | ON DELETE CASCADE |
| cell_key | VARCHAR(30) | NO | **PK** | — | STRENGTH/WEAKNESS/OPPORTUNITY/THREAT/WHAT/WHERE/... | — |
| content_text | TEXT | YES | — | — | Nội dung chính (tiếng Việt) | — |
| content_json | JSONB | YES | — | '{}' | Structured data (bullet items, metrics) | — |
| citations | JSONB | YES | — | '[]' | [{source_type: "data"|"doc", ref_id, ...}] | Từ Insights Engine |
| edited_by_user | BOOLEAN | NO | — | false | User đã chỉnh tay | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Primary Key:** `(framework_result_id, cell_key)` — AP-1 compound

#### Cell keys per framework

| framework_type | valid cell_keys |
|----------------|----------------|
| SWOT | STRENGTH, WEAKNESS, OPPORTUNITY, THREAT |
| 6W | WHAT, WHERE, WHY, WHO, WHEN, WHOM |
| 2H | HOW, HOW_MUCH |
| FISHBONE | MAN, MACHINE, METHOD, MATERIAL, MEASUREMENT, ENVIRONMENT + sub-cause nodes |
| MOM | PERIOD_CURRENT, PERIOD_PREVIOUS, DELTA, INSIGHTS |

#### Constraint
- CHECK cell_key ∈ enum phù hợp với framework_type (application-layer validation)

---

### 8. analysis_run_metrics — 1:1 (AP-5)

**Schema:** `analysis.analysis_run_metrics`
**Purpose:** Metrics chi tiết của 1 analysis_run (accuracy, precision, recall, ...). 1:1 với analysis_runs via AP-5.
**Antipatterns áp dụng:** **AP-5** (PK=FK), **AP-7** (metrics NUMERIC)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| analysis_run_id | UUID | NO | **PK, FK** | — | FK → pipeline.analysis_runs | **AP-5** PK=FK |
| accuracy | NUMERIC(5,4) | YES | — | — | [0,1] | **AP-7** |
| precision_score | NUMERIC(5,4) | YES | — | — | [0,1] | **AP-7** |
| recall | NUMERIC(5,4) | YES | — | — | [0,1] | **AP-7** |
| f1_score | NUMERIC(5,4) | YES | — | — | [0,1] | **AP-7** |
| auc_roc | NUMERIC(5,4) | YES | — | — | [0,1] | **AP-7** |
| mape | NUMERIC(5,4) | YES | — | — | Mean Abs % Error (regression) | **AP-7** |
| rmse | NUMERIC(14,4) | YES | — | — | Root Mean Squared Error | **AP-7** |
| confusion_matrix | JSONB | YES | — | — | [[TP, FP], [FN, TN]] | — |
| evaluation_dataset_size | INTEGER | YES | — | — | — | — |
| computed_at | TIMESTAMPTZ | NO | — | now() | — | Immutable |

**Primary Key:** `analysis_run_id` — AP-5

---

## Cross-file references

- `churn_predictions.analysis_run_id` → `06_Data_Pipeline.md` §analysis_runs
- `churn_predictions.ml_model_version_id` → `11_Studio_ML.md` §ml_model_versions
- `churn_predictions` → `billing.enterprise_monthly_billing` (COUNT DISTINCT aggregation)
- `churn_predictions` (is_actioned=true) → `billing.roi_hybrid_bonuses`
- `framework_results.framework_type` → `15_Shared_Lookups.md` §framework_types

## Kafka events produced

- `kaori.analysis.churn-predicted.v1` — batch when analysis complete
- `kaori.analysis.completed.v1` — any template done

## Notes về SQL Antipattern book

- **#9 Rounding Errors** — mọi probability NUMERIC(5,4), mọi revenue NUMERIC(12,4) hoặc (14,2). KHÔNG FLOAT.
- **#6 Polymorphic Associations** avoidance — thay vì `analysis_outputs(output_type, output_id)` polymorphic, Kaori dùng **concrete tables per output type** (churn_predictions, customer_segments, sales_forecasts...). Đổi lại schema nhiều bảng hơn nhưng type-safe + query nhanh.
- **#2 Naive Trees** avoidance — Fishbone Diagram có cấu trúc cha-con (root cause → sub-causes). Dùng `framework_cells` với `parent_cell_key` + Path Enumeration cho sub-causes thay vì adjacency list naive.
- **#10 31 Flavors fix** — `framework_type`, `segment_code`, `ml_model_type` đều từ lookup table với active flag (AP-8).
- **#13 Fear of Unknown** — `revenue_at_risk_vnd NULL` = chưa tính được (thiếu price data) ≠ `0`. `is_actioned=false + actioned_at=NULL` consistent, KHÔNG cho phép `is_actioned=true + actioned_at=NULL`.
- **#1 Jaywalking fix** — `top_factors` dùng JSONB array thay vì comma-string. Validated ≥3 elements at insert.
- **#11 Phantom Files** — `result_file_path` trong `analysis_runs` là URL tới object storage; CSV output có checksum (AP-6) trong metadata.

---

*Next:* [09_Knowledge_Graph.md](./09_Knowledge_Graph.md)
