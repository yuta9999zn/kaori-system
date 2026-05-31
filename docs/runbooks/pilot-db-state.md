# Pilot DB — actual schema state vs canonical migrations

> **Status as of 2026-05-29.** The pilot DB (local UAT on anh's 16GB laptop) is a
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
| migs 085–100 | Phase 2.5 / 2.6 / 2.7 feature schema | ⚠️ **mostly stubbed**, EXCEPT 088 (workflow_runs) + **094 / 099 / 100 applied 2026-05-31** to enable real workflow runs (events + quota). Rest still stubbed. |
| migs 101–104 | Industry Templates + UUIDv7/ULID | ✅ DDL applied **2026-05-24** (was stubbed; filled to enable FE P2-31/32) |
| mig 105 | admin-bypass RLS drift fix | ✅ real DDL applied |
| migs 106–114 | NNL-Harness + n8n landing (KB / AI config / memory-trust / workflow ports) | ⚪ **NOT YET APPLIED** to pilot — all additive, all ALTER tables already present in pilot (memory_l3 mig 067, node_type_catalog mig 068, workflow_nodes/edges mig 053). Independent of the stubbed 085–100 range. See "Phase 6 / NNL landing" section below. |

## Stubbed migrations (085–100) — what's MISSING in pilot

| Mig | Feature | Consequence in pilot |
|---|---|---|
| 085 | node_catalog_classify_extract | classify/extract workflow nodes — catalog rows absent |
| 086 | node_catalog_summarise_sentiment_dedup | summarise/sentiment/dedup nodes absent |
| 087 | node_catalog_compare_to_template | compare-to-template node absent |
| **088** | **workflow_runs** | ✅ **present** (applied in an earlier session) — workflow runs persist; real runs verified 2026-05-31 |
| 089 | workflow_approvals_and_forms | approval/form steps unavailable |
| 090 | adoption_snapshots | adoption / NOV tracking unavailable |
| 091 | workflow_output_tables | workflow node outputs can't persist |
| 092 | workflow_chat_and_webhook | chat/webhook workflow triggers unavailable |
| 093 | workflow_wave5_tables | wave-5 workflow features unavailable |
| **094** | **workflow_events** | ✅ **applied 2026-05-31** — event backbone + `workflow_events_next_seq()` present; run events persist (run-trace works) |
| **095** | **workflow_idempotency_records** | ⛔ per-node K-13 idempotency (workflow) absent |
| 096 | ontology_governance | 7-Primitives ontology governance absent |
| 097 | data_lineage | lineage tracking absent |
| 098 | ai_governance_audit | `ai_decision_audit` / governance audit rows can't persist |
| 099 | policy_engine_and_quotas | ✅ **applied 2026-05-31** — `tenant_quotas` + `tenant_quota_usage` + `policy_rules` + default quota seed for all enterprises |
| 100 | quota_fail_open_knob | ✅ **applied 2026-05-31** — `tenant_quotas.fail_open` column present |

## What works / does NOT work in pilot

**✅ Works:** auth + SSO, file upload → Bronze → Silver → Gold pipeline, schema detection, cleaning, quality scorecard, analysis frameworks, AI decisions + audit log (decision_audit_log, pre-2.7), reports, **Industry Template Library (P2-31/32)**, corporate hierarchy, RLS multi-tenancy.

**✅ Now works (2026-05-31):** **workflow execution / runs** — real `POST /workflows/{id}/run` completes, events persist (`workflow_events`), per-node rows recorded, quota enforced (`tenant_quotas`, fail-open). Loop/for-each runner verified (body runs N× per item). The builder constructs (if/else, switch ranges, dry-run, loop, BPMN swimlanes) are all live.

**⛔ Does NOT work** (DB tables absent — FE screens will error if exercised against real backend): adoption + NOV dashboards (Stage 11), AI governance audit console (mig 098), ontology graph + lineage (096/097), per-node workflow idempotency (mig 095), the extended workflow node catalog (085-087, 093).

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

## Phase 6 / NNL landing (migs 106–114) — apply plan

Shipped to canonical 2026-05-27/28 but not yet applied to pilot. All nine
migrations target tables that **already exist in pilot** (memory_l3 from
mig 067; node_type_catalog from mig 068; workflow_nodes/edges from mig 053);
none ALTER or depend on the stubbed 085–100 range, so applying them is
**independent** of any decision about the gap.

| Mig | Touches | Why apply on pilot |
|---|---|---|
| 106 | new `knowledge_documents` (FOUNDATIONAL KB) | ADR-0033 grounding gate; analyze narrative needs it |
| 107 | seed retail-SME knowledge into 106 | "học 1 hiểu 10" content (RFM / Pareto / NOV / đơn-giá vi) |
| 108 | new `platform_ai_config` (CR-0019) | tune AI knobs without redeploy |
| 109 | flip `applied=true` for wired knobs | runtime read paths landed |
| 110 | ADD 3 cols on `memory_l3` (ADR-0030) | trust/decay/verify for memory recall |
| 111 | ADD 7 cols on `knowledge_documents` (ADR-0033) | aging + version chain + supersede |
| 112 | ADD `ui_schema_json` on `node_type_catalog` | declarative builder forms (FE unblock) |
| 113 | ADD `type_version` on node_type + workflow_nodes (K-20) | no silent node-type upgrade |
| 114 | typed ports on `workflow_edges` + `is_trigger` on catalog (ADR-0035) | agent-tool/memory/model wiring + trigger nodes |

**Apply command (in dependency order):**
```bash
for n in 106 107 108 109 110 111 112 113 114; do
  f=$(ls infrastructure/postgres/migrations/${n}_*.sql | head -1)
  docker compose exec -T postgres psql -U kaori -d kaori -v ON_ERROR_STOP=1 -f - < "$f"
done
```

Migrations are `CREATE TABLE IF NOT EXISTS` / `ADD COLUMN IF NOT EXISTS` style;
re-running is idempotent. Apply unlocks: pilot RAG against curated knowledge,
memory trust scoring, workflow Phase 6 builder schema (typed ports + triggers).
