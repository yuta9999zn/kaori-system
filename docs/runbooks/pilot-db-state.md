# Pilot DB — actual schema state vs canonical migrations

> **Status as of 2026-05-24.** The pilot DB (local UAT on anh's 16GB laptop) is a
> **deliberately lean subset** of the canonical migration set. It is NOT at
> `max(migration)`. This file is the definitive map so the drift is intentional
> and understood — not "lưng chừng".
>
> **Cutover impact:** see [`dev-to-prod-data-cutover.md`](dev-to-prod-data-cutover.md) **Step 4b** —
> `flyway_schema_history` claims these migs `success=true` but their DDL was
> never executed, so a dump→restore propagates the gap to prod silently unless
> the operator re-applies the real DDL.

## What the pilot actually runs

| Range | Source | State |
|---|---|---|
| migs 001–084 | Phase 1 + 1.5 + early Phase 2 core | ✅ real DDL applied |
| migs 085–100 | Phase 2.5 / 2.6 / 2.7 feature schema | ❌ **stubbed** — history says applied, DDL never run |
| migs 101–104 | Industry Templates + UUIDv7/ULID | ✅ DDL applied **2026-05-24** (was stubbed; filled to enable FE P2-31/32) |
| mig 105 | admin-bypass RLS drift fix | ✅ real DDL applied |

## Stubbed migrations (085–100) — what's MISSING in pilot

| Mig | Feature | Consequence in pilot |
|---|---|---|
| 085 | node_catalog_classify_extract | classify/extract workflow nodes — catalog rows absent |
| 086 | node_catalog_summarise_sentiment_dedup | summarise/sentiment/dedup nodes absent |
| 087 | node_catalog_compare_to_template | compare-to-template node absent |
| **088** | **workflow_runs** | ⛔ **workflow execution cannot persist** — running any workflow fails at DB layer |
| 089 | workflow_approvals_and_forms | approval/form steps unavailable |
| 090 | adoption_snapshots | adoption / NOV tracking unavailable |
| 091 | workflow_output_tables | workflow node outputs can't persist |
| 092 | workflow_chat_and_webhook | chat/webhook workflow triggers unavailable |
| 093 | workflow_wave5_tables | wave-5 workflow features unavailable |
| **094** | **workflow_events** | ⛔ workflow event backbone tables absent |
| **095** | **workflow_idempotency_records** | ⛔ per-node K-13 idempotency (workflow) absent |
| 096 | ontology_governance | 7-Primitives ontology governance absent |
| 097 | data_lineage | lineage tracking absent |
| 098 | ai_governance_audit | `ai_decision_audit` / governance audit rows can't persist |
| 099 | policy_engine_and_quotas | `tenant_quotas` + policy engine absent — quota enforcement off |
| 100 | quota_fail_open_knob | depends on 099; cannot apply until 099 is |

## What works / does NOT work in pilot

**✅ Works:** auth + SSO, file upload → Bronze → Silver → Gold pipeline, schema detection, cleaning, quality scorecard, analysis frameworks, AI decisions + audit log (decision_audit_log, pre-2.7), reports, **Industry Template Library (P2-31/32)**, corporate hierarchy, RLS multi-tenancy.

**⛔ Does NOT work** (DB tables absent — FE screens will error if exercised against real backend): **workflow execution / runs (P2-26 Builder run, P2-27 testing)**, adoption + NOV dashboards (Stage 11), AI governance audit console, policy/quota enforcement (P5 governance), ontology graph + lineage (P5-06), the extended workflow node catalog.

## Making a stubbed feature testable in pilot

The migration files are idempotent-friendly (`CREATE TABLE IF NOT EXISTS`, `ON CONFLICT DO NOTHING`, `CREATE OR REPLACE FUNCTION`). To enable e.g. workflow execution:

```bash
# Apply in dependency order; some migs ALTER tables from earlier stubbed migs.
for n in 085 086 087 088 089 090 091 092 093 094 095; do
  f=$(ls infrastructure/postgres/migrations/${n}_*.sql | head -1)
  docker compose exec -T postgres psql -U kaori -d kaori -v ON_ERROR_STOP=1 -f - < "$f"
done
# Governance/quota layer (096-100) likewise, in order, if testing P5 / quota.
```

After applying, mark the rows honest so the cutover detection (Step 4b) stops
flagging them:

```sql
UPDATE flyway_schema_history
   SET description = description || ' [DDL applied to pilot <date>]'
 WHERE version IN ('088','089', ...);   -- whichever you applied
```

> **Decision (2026-05-24, anh + Kaori):** keep pilot lean — apply only what a
> given UAT pass needs (industry templates done). Do NOT bulk-apply 085–100;
> the omitted features (workflow exec, governance, adoption, quota) aren't
> exercised in the current core-flow UAT and the full Phase-2 schema isn't
> worth the weight/risk on the laptop env. Revisit per the feature being tested.
