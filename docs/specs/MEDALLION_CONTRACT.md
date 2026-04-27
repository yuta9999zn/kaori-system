# Medallion Layer Contract

> Updated: 2026-04-27 · Sprint 4-5 / F-032 Gold Layer
> Source of truth: CLAUDE.md §5

This document pins the **responsibility boundary** between Bronze, Silver, and Gold so future changes don't slip work from one layer into another. The medallion model only delivers value when each layer trusts the next layer's contract — leaks ("I'll just add a fallback in Gold to fix Silver") rot the architecture.

---

## Layer responsibilities

| Layer | Owns | MUST NOT do | Engine (today) | Engine (Phase 2 target) |
|---|---|---|---|---|
| **Bronze** | Raw file ingest. SHA-256 dedup (K-8). Append-only rows (K-2). Replay capability. | Cleaning. Column normalization. PII masking. Aggregates. | PostgreSQL `bronze_files` + `bronze_rows` | MinIO/S3 (Parquet) |
| **Silver** | Cleaning rules (`silver/rule_catalog.py`). Type coercion. **Canonical column names** (per `config/language_dictionary.json`). PII masking before any external call (K-5). Partitioned by tenant + month. | Per-customer features. Per-tenant aggregates. Business metrics. | PostgreSQL `silver_rows` (`clean_data` JSONB) | ClickHouse |
| **Gold** | Per-customer feature engineering (`gold_features`). Per-tenant rollups (`gold_aggregates`). Dashboard-optimised reads. **Trusts Silver canonical schema**. | Column rename / hint / fallback. Cleaning rules. PII work. Bronze replay. | PostgreSQL `gold_features` + `gold_aggregates` (migration 018) | PostgreSQL MV + Redis |

---

## Canonical Silver schema (read by Gold)

The Gold layer reads `silver_rows.clean_data` JSONB **strictly by canonical key name**. Source columns are mapped to canonical names by `bronze/column_mapper.py` against `config/language_dictionary.json` and confirmed by the user via `POST /api/v1/schema/confirm`.

The canonical names Gold relies on (Phase 1):

| Canonical key | Type in `clean_data` | Used by | Required for |
|---|---|---|---|
| `customer_external_id` | string | F-032 aggregator (Gold), F-031 billing cron | `revenue_at_risk` computation, `COUNT(DISTINCT)` billing |
| `date` | ISO 8601 string | F-032 aggregator (last_purchase_at) | 90-day churn cutoff |
| `revenue` *or* `amount` | numeric (BigDecimal-safe) | F-032 aggregator (avg_purchase_value) | `revenue_at_risk` ceiling |

If a tenant's data does not include any of these canonical keys, the Gold aggregator **logs and skips** that tenant — it never falls back to a different column name. Pilot onboarding (Customer Success team) is responsible for mapping the source columns to the canonical names during the schema-confirm step.

---

## What "canonical" means in practice

A canonical name lives in `config/language_dictionary.json` under `fields.{canonical_name}` with multilingual aliases for VI / EN / JA / KO / ZH. The `bronze/column_mapper.py` cascade matches source columns against those aliases:

1. Exact match → confidence 1.0
2. Fuzzy substring (rapidfuzz) → 0.65–0.95
3. LLM semantic (Qwen) → 0.4–0.7

When you need a new canonical (say a new Gold metric needs a field Silver doesn't expose):

1. Add the canonical entry to `config/language_dictionary.json` with VI/EN/JA(/KO/ZH) aliases.
2. The next pipeline run picks it up automatically — no code change in `column_mapper.py`.
3. Verify the user-confirm flow surfaces the new canonical in the FE schema-review step.
4. **Then** write the Gold consumer — it reads the canonical key by name with no fallback logic.

---

## F-032 in this contract

Gold Layer F-032 (Sprint 4-5) is the first concrete consumer of the Silver canonical contract. It introduces:

- `gold_features` (per `(enterprise_id, customer_external_id)`) — `revenue_at_risk` + `last_purchase_at` + `total_purchases` + `purchase_count` + `avg_purchase_value` + `is_actioned` (Phase 2 hook).
- `gold_aggregates` (per `(enterprise_id, metric_key)`) — Phase 1 writes `total_revenue_at_risk` and `at_risk_customer_count`.

The aggregator reads `silver_rows.clean_data` JSONB by canonical name strictly. If `customer_external_id` is missing from a tenant's data, the aggregator logs `gold.skip.no_customer_id` and produces no rows for that tenant. It does NOT try `customer_id`, `customer_name`, or any other key as a fallback — that would be Silver's job.

The Phase 1 limitation around the North Star metric (`is_actioned` workflow) is documented in `docs/PHASE1_CLOSEOUT_PLAN.md` Sign-off section + `DEMO_RUNBOOK.md` (added in Sprint 6).

---

## Test pyramid by layer

| Layer | Unit | Integration | E2E |
|---|---|---|---|
| Bronze | `bronze/ingestor.py` SHA-256, file format detection | `/upload` POST → `bronze_rows` rows persisted | full upload-to-status workflow via FE |
| Silver | `silver/rule_catalog.py` rule application on DataFrames | `/clean/apply` → `silver_rows.clean_data` shape | wizard step 3 |
| Gold | `gold/aggregator.py` `revenue_at_risk` math | Kafka `silver.complete` event → `gold_features` upsert | dashboard read |

When a test breaks because a layer started doing the wrong layer's work, **fix the architecture, not the test**. Add the canonical, normalize at Silver, keep Gold strict.
