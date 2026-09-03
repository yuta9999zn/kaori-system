---
sidebar_position: 3
title: Billing & Subscription
description: subscriptions, unique_customers_billed (billing engine core), invoices, ROI Hybrid
tags: ['billing', 'subscription', 'invoice']
---

# 03 — Billing & Subscription

**Schema:** `billing`
**Owner:** Java backend
**Phase 1 MVP:** ★ Priority 0 (trừ ROI Hybrid là Phase 2)

Entities cho Subscription management, Unique Billing Engine (unique_customers_billed), Invoice, và ROI Hybrid tier.

Áp dụng: **AP-7** (NUMERIC price/quota), **AP-8** (plan_codes lookup), Partition monthly cho billing aggregation.

---

## Entity list

| # | Entity | Type | Mutability | Tenant-scoped |
|---|--------|------|-----------|---------------|
| 1 | `enterprise_subscriptions` | aggregate | Mutable | Yes |
| 2 | `enterprise_quotas` | 1:1 (AP-5) | Mutable | Yes |
| 3 | `enterprise_monthly_billing` | event log (PARTITIONED) | Append-only | Yes |
| 4 | `invoices` | aggregate | Mutable (status only) | Yes |
| 5 | `invoice_line_items` | detail | Mutable | Yes |
| 6 | `roi_hybrid_bonuses` (Phase 2) | event log | Append-only | Yes |

---

### 1. enterprise_subscriptions

**Schema:** `billing.enterprise_subscriptions`
**Purpose:** Subscription hiện hành của 1 enterprise. Lịch sử thay đổi plan lưu trong `subscription_changes` (log table).
**Antipatterns áp dụng:** **AP-7** (price NUMERIC), **AP-8** (plan_code lookup)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| enterprise_id | UUID | NO | FK, UK | — | 1:1 enterprise | Unique |
| plan_code | VARCHAR(50) | NO | FK | — | FK → lookup.subscription_plans | AP-8 |
| status | VARCHAR(20) | NO | — | 'ACTIVE' | ACTIVE/PAUSED/CANCELED | — |
| billing_cycle_day | SMALLINT | NO | — | 1 | Day of month (1-28) | CHECK 1-28 |
| current_period_start | DATE | NO | — | — | Start của period hiện tại | — |
| current_period_end | DATE | NO | — | — | End (exclusive) | — |
| auto_renew | BOOLEAN | NO | — | true | — | — |
| price_vnd_monthly | NUMERIC(12,2) | NO | — | — | Giá từ plan, copy tại thời điểm subscribe | **AP-7** |
| price_usd_monthly | NUMERIC(12,2) | YES | — | — | — | AP-7 |
| roi_hybrid_opt_in | BOOLEAN | NO | — | false | Phase 2 | Only ENT MAX |
| trial_ends_at | TIMESTAMPTZ | YES | — | — | PILOT plan có trial | — |
| started_at | TIMESTAMPTZ | NO | — | now() | — | — |
| canceled_at | TIMESTAMPTZ | YES | — | — | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_subs_enterprise | BTREE | enterprise_id | 1:1 lookup |
| idx_subs_period_end | BTREE | current_period_end, status | Renewal cron |
| idx_subs_trial_end | BTREE | trial_ends_at | Pilot D25/D30 reminder |

#### Business rules
- `price_vnd_monthly` copy từ `subscription_plans` tại thời điểm subscribe — không auto-update khi admin đổi giá plan
- Upgrade plan → tạo record `subscription_changes` + update current row (giữ 1 subscription active)
- ROI Hybrid chỉ cho ENT_MAX + opt-in manual + ≥3 tháng data

---

### 2. enterprise_quotas — 1:1 (AP-5)

**Schema:** `billing.enterprise_quotas`
**Purpose:** Quota limit (customers/month, API calls/month, storage) per enterprise. 1:1 AP-5.
**Antipatterns áp dụng:** **AP-5** (PK=FK), **AP-7** (NUMERIC)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| enterprise_id | UUID | NO | **PK, FK** | — | FK → platform.enterprises | **AP-5** PK=FK |
| max_users | INTEGER | NO | — | 5 | — | CHECK ≥0 |
| max_models | INTEGER | NO | — | 5 | — | — |
| max_workflows | INTEGER | NO | — | 3 | — | — |
| customers_per_month | INTEGER | NO | — | 1000 | Quota unique_customers_billed | Copy từ plan |
| price_per_extra_1000_customers | NUMERIC(12,2) | YES | — | — | Overage price | **AP-7** |
| max_llm_tokens_per_month | BIGINT | YES | — | 100000 | Token budget cho LLM | — |
| storage_gb | NUMERIC(10,2) | NO | — | 10.0 | **AP-7** | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Primary Key:** `enterprise_id` — AP-5

---

### 3. enterprise_monthly_billing — PARTITIONED (AP-1 style billing event)

**Schema:** `billing.enterprise_monthly_billing`
**Purpose:** Bảng billing CORE — aggregate `unique_customers_billed = COUNT(DISTINCT customer_external_id)` per enterprise per billing_month. Thay thế rows_output (chống gaming). Append-only.
**Antipatterns áp dụng:** PARTITION BY RANGE (AP-7 NUMERIC), immutable append-only

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | UUID v7 |
| enterprise_id | UUID | NO | FK | — | Partition key | — |
| billing_month | DATE | NO | — | — | First day of month (2026-04-01) | Partition key |
| unique_customers_billed | INTEGER | NO | — | 0 | COUNT(DISTINCT) tính từ cron | — |
| rows_output | BIGINT | NO | — | 0 | Analytics only — KHÔNG dùng bill | — |
| llm_tokens_used | BIGINT | NO | — | 0 | Cross-service aggregation | — |
| storage_gb_used | NUMERIC(10,2) | NO | — | 0 | **AP-7** | — |
| included_customers | INTEGER | NO | — | 0 | Từ quota | — |
| overage_customers | INTEGER | NO | — | 0 | GREATEST(unique_customers_billed - included_customers, 0) | Computed |
| base_fee_vnd | NUMERIC(12,2) | NO | — | 0 | **AP-7** | — |
| overage_fee_vnd | NUMERIC(12,2) | NO | — | 0 | **AP-7** | — |
| roi_hybrid_bonus_vnd | NUMERIC(12,2) | NO | — | 0 | Phase 2 — LEAST(computed, 20_000_000) | Cap 20M |
| total_fee_vnd | NUMERIC(12,2) | NO | — | 0 | **AP-7** | GENERATED STORED |
| status | VARCHAR(20) | NO | — | 'PENDING' | PENDING/FINALIZED/INVOICED | — |
| finalized_at | TIMESTAMPTZ | YES | — | — | Khi kết thúc billing cycle | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Primary Key:** `(enterprise_id, billing_month)` — compound natural PK (xem xét), hoặc `id` + unique `(enterprise_id, billing_month)`.
Kaori chọn `id UUID + UNIQUE (enterprise_id, billing_month)` để dễ reference từ invoices.

**PARTITION:** `PARTITION BY RANGE (billing_month)` — mỗi partition 1 năm. 2026, 2027... giảm bloat.

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| uq_billing_enterprise_month | BTREE UNIQUE | enterprise_id, billing_month | Upsert aggregate |
| idx_billing_month | BTREE | billing_month | Cross-enterprise reporting |
| idx_billing_status | BTREE | status, finalized_at | Invoice generation |

#### Kafka events
- Produce: `kaori.billing.alert.v1` khi unique_customers_billed/included_customers > 0.8 hoặc > 0.95
- Produce: `kaori.billing.overage.v1` khi overage_customers > 0 lần đầu trong tháng

#### Business rules (Validation Rules §4)
- unique_customers_billed COUNT DISTINCT `customer_external_id` từ `analysis.churn_predictions` per (enterprise_id, month)
- rows_output giữ analytics, KHÔNG DÙNG BILL
- roi_hybrid_bonus_vnd cap 20M cứng — `LEAST(computed, 20000000)` trong cron
- Immutable sau khi status = FINALIZED — chỉ cho phép UPDATE status → INVOICED
- REVOKE UPDATE/DELETE trừ 2 field: status, finalized_at, total_fee_vnd recompute

---

### 4. invoices

**Schema:** `billing.invoices`
**Purpose:** Hóa đơn monthly cho enterprise. Reference 1 billing_month.
**Antipatterns áp dụng:** **AP-7** (NUMERIC), **AP-8** (status lookup)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| enterprise_id | UUID | NO | FK | — | — | — |
| billing_id | UUID | NO | FK, UK | — | FK → enterprise_monthly_billing | 1:1 |
| invoice_number | VARCHAR(50) | NO | UK | — | Format KAORI-YYYYMM-NNNNN | — |
| issue_date | DATE | NO | — | — | Ngày phát hành | — |
| due_date | DATE | NO | — | — | Ngày đáo hạn | — |
| period_start | DATE | NO | — | — | Billing period | — |
| period_end | DATE | NO | — | — | — | — |
| subtotal_vnd | NUMERIC(12,2) | NO | — | 0 | **AP-7** | — |
| vat_rate | NUMERIC(5,4) | NO | — | 0.10 | 10% VAT Việt Nam | **AP-7** |
| vat_vnd | NUMERIC(12,2) | NO | — | 0 | **AP-7** | — |
| total_vnd | NUMERIC(12,2) | NO | — | 0 | **AP-7** | — |
| status | VARCHAR(20) | NO | — | 'DRAFT' | DRAFT/ISSUED/PAID/OVERDUE/VOIDED | AP-8 |
| paid_at | TIMESTAMPTZ | YES | — | — | — | — |
| payment_method_used | VARCHAR(30) | YES | — | — | CREDIT_CARD/VIETQR/MOMO/VNPAY/... | — |
| pdf_url | VARCHAR(500) | YES | — | — | Object storage URL của PDF | — |
| e_invoice_number | VARCHAR(50) | YES | — | — | Số hóa đơn điện tử (Nghị định 123) | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| uq_invoices_number | BTREE UNIQUE | invoice_number | — |
| idx_invoices_enterprise | BTREE | enterprise_id, issue_date DESC | List invoices |
| idx_invoices_status_due | BTREE | status, due_date | Overdue cron |

#### Business rules
- invoice_number generated once → immutable
- Status transition: DRAFT → ISSUED → (PAID | OVERDUE) → (VOIDED cuối cùng)
- VAT rate 10% Việt Nam (plan Phase 1), hỗ trợ custom VAT Phase 2 (export customers)
- e_invoice tuân thủ Nghị định 123/2020 VN (Phase 2 integration với tax API)

---

### 5. invoice_line_items

**Schema:** `billing.invoice_line_items`
**Purpose:** Chi tiết line item của invoice (base subscription, overage, ROI bonus, taxes).
**Antipatterns áp dụng:** **AP-7** (NUMERIC)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| invoice_id | UUID | NO | FK | — | FK → invoices | ON DELETE CASCADE |
| line_no | SMALLINT | NO | — | — | Thứ tự hiển thị | — |
| description | VARCHAR(500) | NO | — | — | "Doanh nghiệp Trung cấp - Tháng 04/2026" | — |
| quantity | NUMERIC(10,4) | NO | — | 1 | — | **AP-7** |
| unit_price_vnd | NUMERIC(12,2) | NO | — | — | — | **AP-7** |
| amount_vnd | NUMERIC(12,2) | NO | — | — | quantity × unit_price | **AP-7** |
| item_type | VARCHAR(30) | NO | — | — | BASE / OVERAGE / ROI_BONUS / DISCOUNT | AP-8 |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_line_items_invoice | BTREE | invoice_id, line_no | Ordered display |

**Primary Key candidate:** `(invoice_id, line_no)` compound — consider alternative to `id`. Kaori chọn `id UUID` cho reference nhẹ hơn từ payment reconciliation.

---

### 6. roi_hybrid_bonuses — Phase 2, append-only

**Schema:** `billing.roi_hybrid_bonuses`
**Purpose:** Lưu chi tiết ROI Hybrid bonus cho audit. Tính từ `churn_predictions.is_actioned=true`.
**Antipatterns áp dụng:** **AP-7** (NUMERIC), immutable append-only

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| enterprise_id | UUID | NO | FK | — | — | — |
| billing_month | DATE | NO | — | — | — | — |
| total_revenue_at_risk_actioned_vnd | NUMERIC(14,2) | NO | — | 0 | SUM(revenue_at_risk) | **AP-7** |
| actioned_customer_count | INTEGER | NO | — | 0 | — | — |
| bonus_rate | NUMERIC(5,4) | NO | — | 0.0150 | 1.5% = 0.0150 | **AP-7** |
| computed_bonus_vnd | NUMERIC(12,2) | NO | — | 0 | revenue × rate | **AP-7** |
| capped_bonus_vnd | NUMERIC(12,2) | NO | — | 0 | LEAST(computed, 20000000) | **AP-7** |
| computed_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Constraint
- UNIQUE `(enterprise_id, billing_month)` — 1 record/month/enterprise
- CHECK `capped_bonus_vnd <= 20000000` — hard cap 20M

---

## Cross-file references

- `enterprise_subscriptions.plan_code` → `15_Shared_Lookups.md` §subscription_plans
- `enterprise_monthly_billing` data flow: `08_Analysis_Prediction.md` §churn_predictions → aggregate → billing
- `roi_hybrid_bonuses` depends on `08_Analysis_Prediction.md` §churn_predictions.is_actioned=true

## Kafka events

- Produce: `kaori.billing.alert.v1`, `kaori.billing.overage.v1`
- Consume: `kaori.pipeline.run-completed.v1` (trigger aggregation)

## Notes về SQL Antipattern book

- **#9 Rounding Errors** — mọi tiền/tỷ lệ dùng NUMERIC (KHÔNG float). Bonus cap 20M dùng `LEAST(...)` không `min()` ở app.
- **#8 Metadata Tribbles** — enterprise_monthly_billing PARTITION BY RANGE yearly (1 partition/năm, ~12M rows với 1M enterprise × 12 tháng = scale được).
- **#4 Keyless Entry** — mọi FK tới enterprises có ON DELETE RESTRICT (không cascade delete billing, cần soft delete enterprise trước).
- **#13 Fear of Unknown** — `finalized_at NULL = billing chưa chốt`, `paid_at NULL = chưa thanh toán`. KHÔNG dùng `0` hoặc `''` làm "empty value".

---

*Next:* [04_Workflow_Alert.md](./04_Workflow_Alert.md)
