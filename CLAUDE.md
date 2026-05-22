# CLAUDE.md — Kaori AI Living Documentation

> **Version:** 3.9.4 | **Updated:** 2026-05-21 EOD (Phase 2.8 Round 5 closeout — 7 REVIEW_NOTES action items N2-N8 DONE: OpenAPI regen + API_CATALOG_V4 SLA/RateLimit/Errors + 10 PM sources; Medallion Contract 8-step Silver + 7-dim quality scorecard; 19 UAT scripts P2.5/2.6/2.7 + Priority 4; VALIDATION_RULES §7 extended 11 field types; MESSAGE_DEFINITIONS §3 BIZ-ERR 15 codes + §4 WRN/SUC/INF/CFM/HLP catalogs; CHAT_TOOL_REGISTRY §7 MCP JSON-RPC 2.0 + EPIC-12/13/14 tools; Governance scripts ship — total 4 commits / 31 files / +11083 -3048)
> **Source-of-truth docs:** `docs/strategic/` (5 docs converted from Feature Tree v4.0 + Playbook + Pipeline + Reasoning + Workflow + SAD v2)
> **Backlog:** `docs/BACKLOG_V4.md` — 36 sprints, ~1147 features, status truth
> **Architecture:** `docs/strategic/SAD_SKELETON_V2.md` — kiến trúc tổng thể v4
> **FE specs (NEW 2026-05-12):** `docs/specs/UI_SCREENS_INVENTORY.md` (70 screens) · `docs/specs/MESSAGE_DEFINITIONS.md` (error codes SYS/USR-ERR*) · `docs/specs/VALIDATION_RULES.md` (per-field constraints)
> **Migration path:** `docs/RESTRUCTURE_PROPOSAL.md` (Phase A docs / Phase B code restructure / Phase C Sprint 1 v4)
> **Snapshot v2.5.0:** `docs/archive/CLAUDE_v2.5.0.md` (history only)

---

## 1. Product Overview

**Kaori AI** là SaaS B2B dùng AI biến dữ liệu kinh doanh thành quyết định — không cần data engineer. v4 mở rộng phạm vi qua **24 tháng × 36 sprint × 1147 features**, tổ chức 4 audience × 6 portal:

| Audience | Portal | Route | Users | Phase entry |
|---|---|---|---|---|
| **Platform** | P1 Platform Manager | `/platform` | Kaori staff (SUPER_ADMIN/ADMIN/SUPPORT/CSM) | P1 |
| **Enterprise** | P2 Enterprise Portal | `/p2` | Khách DN (MANAGER/OPERATOR/ANALYST/VIEWER) | P1-P3 |
| **Studio** | P3 Studio | `/p3` | Kaori Analyst + Enterprise Analyst assigned | P2 |
| **Personal** | P4 Personal Portal | `/p4` | Freelancer / cá nhân | P2 |
| **Cross-cutting** | Shared / Billing | `/shared`, `/billing` | Backend services + tất cả portal | P1-P3 |

**North Star Metric:** `SUM(revenue_at_risk WHERE churn_risk_label='HIGH' AND is_actioned=true)` (định nghĩa giữ từ v3; F-060 đã ship FE/BE end-to-end Phase 2 Sprint 2.1).

**4 Phase roadmap (24 tháng):**

| Phase | Months | Sprint | Theme | Acceptance |
|---|---|---|---|---|
| **Phase 1 — Foundation** | M1-M4 | 8 (P1-S1..S8) | Modular monolith MVP, 10-15 khách đầu | ≥10 khách, workflow ≥99.5%, 0 cross-tenant leak, NOV positive ≥3 |
| **Phase 1.5 — Stabilization** | M5-M6 | 4 (P15-S9..S12) | Critical gaps + 90-day testing infra | 10-15 active, NPS >30, full 9 adoption signals |
| **Phase 2 — Differentiation** | M7-M12 | 12 (P2-S13..S24) | Moat (Process Mining full + Adoption + NOV A/B), microservices extraction | 100 khách, SOC 2 Type 1, 99.9% uptime |
| **Phase 3 — Platform** | Year 2 | 12 (P3-S25..S36) | Multi-region, marketplace, self-hosted LLM, ecosystem | 1000 khách, SOC 2 Type 2 + ISO 27001 |

Chi tiết feature từng sprint: `docs/BACKLOG_V4.md`.

---

## 2. Tech Stack (PINNED)

### Phase 1 v4 (đang chạy + skeleton mới)

| Service | Technology | Port | State |
|---|---|---|---|
| API Gateway | Java Spring Cloud Gateway (Spring Boot 3.2.5) | 8080 | ✅ chạy (xem ADR-0010 cho rationale giữ Java Phase 1) |
| Auth Service | Java Spring Boot + Spring Security 3.2.5 | 8091 | ✅ chạy (MFA + sessions Phase 3 hardening) |
| Data Pipeline | Python FastAPI 0.111.0 | 8092 | ✅ chạy — Phase B sẽ split internal `ingestion/` · `data_plane/` · `quality/` |
| AI Orchestrator | Python FastAPI 0.111.0 | 8093 | ✅ chạy — Phase B sẽ split internal `reasoning/` · `workflow_runtime/` · `org_intel/` |
| LLM Gateway | Python FastAPI | 8095 | ✅ chạy (output_schema validation, tool calling); ADR-0015 — Qwen-first default, vendor adapter pluggable opt-in |
| Notification Service | Python FastAPI | 8094 | ✅ chạy (SMTP outbox); Phase 2 thêm Zalo Bot |
| Process Mining | (Phase 2 extract — `services/process-mining/`) | TBD | 🔵 skeleton Phase B; module trong `ai-orchestrator/org_intel/process_mining/` Phase 1 |
| Adoption Intel | (Phase 2 extract) | TBD | 🔵 skeleton Phase B |
| Economics / NOV | (Phase 2 extract) | TBD | 🔵 skeleton Phase B |
| Workflow Engine | Temporal worker (Phase 2 extract) | TBD | 🔵 Phase 1 Sprint P1-S6: Temporal cluster + 25 nodes |
| Frontend | Next.js 16 + TypeScript | 3000 | ⏸ **TẠM DỪNG** — anh restructure FE template trước |

### Infrastructure (Phase 1 đã có / Phase 1.5 mới)

| Component | State | Notes |
|---|---|---|
| PostgreSQL 15 + pgvector | ✅ chạy | RLS multi-tenancy cutover (ADR-0013) |
| Redis 7 | ✅ chạy | cache + idempotency 24h + rate limit; Phase 1 dùng cho Redis Streams (ADR-0017) |
| Kafka Confluent 7.5 | ✅ chạy | giữ topic v3 legacy; Phase 2 mở rộng cho Process Mining throughput |
| Ollama / Qwen 2.5 14B | ✅ chạy | **default LLM cho mọi tenant** + BGE-M3 embedding (ADR-0015) |
| MinIO distributed | 🔵 P1-S3 | Bronze object storage |
| ClickHouse 3-node | 🔵 P15-S10 | Silver tier columnar + OTel trace + NOV time-series (ADR-0012) |
| HashiCorp Vault HA | 🔵 P1-S2 | secrets per-tenant path |
| Temporal cluster | 🔵 P1-S6 | workflow orchestrator (ADR-0011) |
| OpenTelemetry + Jaeger + Prometheus + Loki + Sentry | 🔵 P1-S2 | OTel SDK mọi service, tenant_id mandatory span (K-19) |
| Kubernetes 1.28 (FPT Cloud HCM) | 🔵 P15-S9 | DEFER tới Phase 1.5 — không phá pilot Olist (ADR-0016) |
| Pinecone managed (vector RAG) | 🔵 P15+ | Qdrant fallback cho data residency strict |

Trạng thái: ✅ chạy · 🔵 skeleton hoặc planned · ⏸ paused · ❌ deprecated.

---

## 3. Project Structure

```
D:\Kaori System\
├── CLAUDE.md                          ← this file (v3.0)
├── docker-compose.yml                 ← Phase 1 dev stack
├── .env.example                       ← Vault rotation Phase 1.5
├── docs/
│   ├── README.md                      ← navigation index (v4 reset 2026-05-08)
│   ├── BACKLOG_V4.md                  ← canonical 1147-feature catalog ★
│   ├── API_CATALOG_V4.md              ← 169 endpoints + 42 deps ★
│   ├── GAPS_V4.md                     ← code hiện tại vs v4
│   ├── RESTRUCTURE_PROPOSAL.md        ← Phase A/B/C migration path
│   ├── strategic/                     ← 5 source-of-truth docs (docx → MD) ★★★
│   │   ├── SAD_SKELETON_V2.md
│   │   ├── PLAYBOOK_90DAY.md
│   │   ├── PIPELINE_UNIFIED.md
│   │   ├── REASONING_LAYER.md
│   │   ├── WORKFLOW_SYSTEM.md
│   │   └── README.md
│   ├── adr/                           ← v3 ADRs (0001-0009) + v4 ADRs (0010-0017)
│   ├── specs/                         ← per-feature contracts (rename to v4 codes lazily)
│   │   ├── UI_SCREENS_INVENTORY.md    ← ★ FE: 70 screens × 6 portals (2026-05-12)
│   │   ├── MESSAGE_DEFINITIONS.md     ← ★ FE: SYS-ERR* + USR-ERR* + RFC 7807 wiring (2026-05-12)
│   │   └── VALIDATION_RULES.md        ← ★ FE+BE: per-field input constraints (2026-05-12)
│   ├── runbooks/                      ← ops playbooks (+ v4: temporal-down, dlq-flooding, vault-rotation, ck-replication-lag)
│   ├── api-specs/                     ← committed OpenAPI snapshots
│   ├── sprint/                        ← active sprint artefacts (acceptance + plans + checklists)
│   ├── product/                       ← BRD/PRD/Feature Tree source (.docx/.xlsx) — gitignored
│   ├── uat/                           ← UAT scripts per feature
│   ├── _v4_extract/                   ← raw JSON dump 25 Excel sheets
│   └── archive/                       ← history: v3 trackers + BACKLOG_v3 + CLAUDE_v2.5.0 + architecture-v3/ + sprint/{p15-s9,p15-s10,resume-checklists}/ + specs-v3/CHAT_TOOL_REGISTRY.md + PHASE1_V4_CLOSEOUT.md
├── services/
│   ├── api-gateway/                   ← Java SCG (8080)
│   ├── auth-service/                  ← Java Spring Boot (8091)
│   ├── data-pipeline/                 ← Python FastAPI (8092) — Phase B internal split
│   │   ├── ingestion/                 ← (Phase B) 8 connectors P1-S3
│   │   ├── data_plane/{bronze,silver,gold}/  ← (Phase B)
│   │   └── quality/                   ← (Phase B) 7-dim scorecard
│   ├── ai-orchestrator/               ← Python FastAPI (8093) — Phase B internal split
│   │   ├── reasoning/                 ← (Phase B) L3 — Insight + Recommendation + Constraint + Formula + Criteria + RAG + Profile
│   │   ├── workflow_runtime/          ← (Phase B) L4 Temporal worker P1-S6
│   │   ├── org_intel/                 ← (Phase B) L4.5 — process_mining/, adoption/, economics/
│   │   ├── analytics/                 ← keep (template_registry)
│   │   ├── chat/                      ← keep (Sprint 8 v3 tool registry; relabel `P2-M210-*` Phase 2)
│   │   ├── consumers/                 ← keep
│   │   └── shared/
│   ├── llm-gateway/                   ← Python FastAPI (8095); ADR-0015 Anthropic primary
│   ├── notification-service/          ← Python FastAPI (8094)
│   └── (process-mining/, adoption-intel/, economics/, workflow-engine/  ← Phase 2 extract skeleton)
├── frontend/                          ← Next.js 16 — TẠM DỪNG, anh restructure trước
├── infrastructure/
│   ├── postgres/migrations/           ← Flyway-managed since auth-service Phase 3
│   ├── kafka/                         ← legacy topic
│   ├── redis/                         ← + Streams config Phase 1
│   ├── ollama/                        ← Qwen + BGE-M3
│   ├── temporal/                      ← (Phase B) docker-compose dev + Helm Phase 1.5
│   ├── clickhouse/                    ← (Phase B) schemas + Helm
│   ├── minio/                         ← (Phase B) docker-compose dev
│   ├── vault/                         ← (Phase B) policies/
│   ├── otel/                          ← (Phase B) collector + Jaeger
│   ├── prometheus/                    ← (Phase B)
│   ├── loki/                          ← (Phase B)
│   └── k8s/                           ← (Phase 1.5+) Helm charts FPT Cloud
├── config/
│   ├── language_dictionary.json       ← 5-lang column synonyms
│   └── bank_rules.json
└── etl/ · utils/ · sql/               ← legacy scripts (kept, reused)
```

---

## 4. Critical Invariants (NEVER BREAK)

| # | Invariant | Why |
|---|---|---|
| K-1 | Every SELECT filters `WHERE tenant_id = $1` (or `enterprise_id`); RLS enforced via `acquire_for_tenant` GUC | Multi-tenant isolation (ADR-0013) |
| K-2 | Bronze tables append-only — no UPDATE/DELETE | Immutable source of truth |
| K-3 | All LLM calls via `llm-gateway` — never direct SDK | Cost governance + consent + drift |
| K-4 | External AI only with `consent_external=True` flag — **Qwen is default** (ADR-0015). Per-call `prefer_external=True` opt-in còn cần thêm. `data_residency_strict=true` tenant override consent — luôn Qwen. **OCR + embedding endpoints REFUSE consent_external entirely** (no field in OcrRequest / EmbedRequest, schema-level pin via tests) — image bytes + raw text carry PII byte-level redaction can't strip; vendor vision / vendor embed = Phase 3 + separate ADR. | Privacy + cost — vendor adapter pluggable nhưng không tự ý dùng |
| K-5 | PII redaction before any external API call | Email/phone/ID/name → `[redacted]` (Vietnamese-aware Phase 1.5) |
| K-6 | Decision audit log at every automated decision | `decision_audit_log` table |
| K-7 | JWT claims forwarded as X-* headers to all services | `enterprise_id`, `user_id`, `role`, `tenant_id` |
| K-8 | Idempotent pipeline runs — SHA-256 fingerprint | Same file = skip duplicate |
| K-9 | `NUMERIC(5,4)` for rates, `NUMERIC(14,4)` for money | Never FLOAT for precision |
| K-10 | 1 question = 1 primary analysis framework, optional secondary | Đổi từ "1 framework only" v3 — v4 cho phép multi-framework qua `P2-M26-043` |
| K-11 | Billing unit = `COUNT(DISTINCT customer_external_id)` per month | Chống split-batch gaming |
| K-12 | `tenant_id` never accepted via query string / body / header — JWT only | Chống IDOR |
| K-13 | Idempotency-Key header on all POST mutations (Redis TTL 24h API-layer) + per-node `idempotency_records` Postgres table (TTL 7d) cho workflow node | Dedup safe retries (ADR-0014) |
| K-14 | Error format: RFC 7807 Problem Details (`application/problem+json`) | Consistent error handling |
| K-15 | MCP tool calls: authz check per tenant_id + audit log every call | Prevent cross-tenant data via MCP |
| K-16 | Chat tools NEVER accept tenant_id / user_id / workspace_id from arguments — JWT-only via `ToolContext` | Same spirit as K-12, applied to LLM tool-calling |
| **K-17 ⭐ NEW** | Workflow YAML — every node MUST declare `side_effect_class` ∈ `{pure, read_only, write_idempotent, write_non_idempotent, external}` | Ép retry policy + saga compensation đúng (ADR-0014) |
| **K-18 ⭐ NEW** | Phase 1.5+ — Vault is the only secret store; no env-var secrets in production profile | Centralised rotation + audit per access |
| **K-19 ⭐ NEW** | OpenTelemetry mandatory; every span MUST carry attribute `tenant_id` | Cross-tenant trace search + leak detection (ADR-0013) |
| **K-20 ⭐ NEW** | LLM version pinning per workflow (`model: claude-sonnet-4-6`, `version: "2026-01-01"`); no silent vendor upgrade | Drift control + reproducibility (ADR-0015) |

---

## 5. Data Flow (v4 — Pipeline Unified 12 stages)

Xem `docs/strategic/PIPELINE_UNIFIED.md` cho diagram đầy đủ. Tóm tắt:

```
Stage 1 Upload + Bronze         → MinIO immutable, SHA-256, K-2/K-8
Stage 2 Schema Detection        → multi-stage (exact → fuzzy → LLM fallback)
Stage 3 Cleaning → Silver       → 3-layer rules (Universal + Domain + AI), Parquet
Stage 4 Quality Scorecard (Gate)→ 7 dimensions, NUMERIC(5,4), per-tenant target
Stage 5 Semantic Enrichment     → 7-Primitives Ontology (Neo4j), master records, lifecycle
Stage 6 Knowledge Extraction    → unstructured (PDF/Word/audio), 10-stage parallel
Stage 7 Memory System           → 4-tier hierarchy, RAG read flow
Stage 8 Gold Layer              → views (not tables), per-dept customization
Stage 9 AI Decision Generation  → confidence-based action policy, decision_audit_log (K-6)
Stage 10 Reports                → Studio compose, fan-out delivery
Stage 11 Adoption + NOV         → 9 signals, revenue + cost + ROI manager-language
Stage 12 Loop                   → 60-day baseline + 90-day testing → replace/migrate
```

**Medallion Architecture (ADR-0012):**

| Layer | Engine | Purpose |
|---|---|---|
| Bronze | MinIO (Parquet) | Raw ingest, append-only, SHA-256, replay |
| Silver | ClickHouse (Phase 1.5+) | Cleaned, typed, PII-masked, partitioned by tenant+month |
| Gold | Postgres MV + Redis cache | Feature engineering, aggregates, dashboard-optimized |

---

## 6. API Design Conventions

```
Base (Phase 1 legacy):  /api/v1/...
Base (Phase 1 v4 new):  /api/v1/{platform,p2,p3,p4,shared,billing}/...
Phase 2+:               /api/v2/{portal}/... (target)

Auth:        JWT RS256 in Authorization: Bearer header
Tenant:      Extracted from JWT — NEVER from query/body/header (K-12)
Envelope:    { data, meta: { request_id, trace_id, server_time }, errors, warnings }
Errors:      RFC 7807 Problem Details (K-14)
Pagination:  cursor-based ?cursor=&limit= (max 500)
Idempotency: Idempotency-Key header on all POST mutations (K-13)
Tracing:     OpenTelemetry mandatory; tenant_id span attribute (K-19)
```

API catalog đầy đủ: `docs/API_CATALOG_V4.md` (169 endpoints).

---

## 7. Event Backbone (ADR-0017)

Phase 1 hybrid: Kafka cho topic v3 legacy, Redis Streams cho event v4 mới. Migrate khi cần Phase 2.

**Kafka topics (giữ Phase 1):**

| Topic | Key | Partitions | Retention | Consumers |
|---|---|---|---|---|
| `kaori.ingest.bronze` | tenant_id | 24 | 7d | medallion-engine |
| `kaori.pipeline.events` | pipeline_id | 12 | 7d | analysis, kg-builder, audit |
| `kaori.decisions.log` | tenant_id | 24 | 90d | audit, explainability |
| `kaori.feedback.actions` | tenant_id | 12 | 30d | feature-store-updater, retrain |
| `kaori.billing.events` | tenant_id | 12 | 90d | billing-aggregator, invoice |
| `kaori.alerts.fire` | tenant_id | 6 | 7d | notification-dispatcher, audit |
| `kaori.dlq.*` | origin key | varies | 30d | manual replay, alerting |
| `kaori.audit.internal` | tenant_id | 12 | 2y | audit, compliance-exporter |

**Redis Streams (Phase 1 v4 mới):** workflow execution events, adoption signals raw, NOV time-series export, OTel trace bridging. Naming `s:{tenant_id}:{event_type}` per-tenant hoặc `g:{event_type}` global.

**DLQ:** 5 retries (1s→2s→4s→8s→16s) → `kaori.dlq.{topic}` hoặc `dlq:{stream_id}`. PagerDuty nếu depth >100, escalate >1000.

---

## 8. LLM Routing Logic (ADR-0015 — Qwen-first, vendor pluggable opt-in)

```
DEFAULT (no consent / no opt-in):
  task=insight/summarize/reasoning/coding/SQL/chat.*  → Qwen 2.5 14B local
  task=embedding                                     → BGE-M3 local

OVERRIDES:
Rule 1: tenant.data_residency_strict=true            → ALWAYS Qwen (override consent)
Rule 2: prompt has PII detected (Vietnamese-aware)   → Qwen local (no external even if consent)
Rule 3: tenant.consent_external=true AND request.prefer_external=true
        → router thử vendor primary (Anthropic Claude / OpenAI GPT-4o / khác qua adapter), 
          fallback Qwen on vendor error
        → PII masking trước call vendor (K-5); unmask response
Rule 4: chat.* (Sprint 8 conversational layer)      → Qwen ALWAYS in v0
        → Phase 2 unlock với flag `consent_external_chat` riêng (khác consent_external chung)
Rule 5: vendor circuit breaker open                  → fallback Qwen, alert ops
```

**Pluggable adapter (`llm-gateway`):** OllamaAdapter (Qwen + BGE-M3, default) · AnthropicAdapter · OpenAIAdapter · (Phase 2 thêm Cohere/VertexAI/...). Mỗi adapter circuit breaker per provider + per-tenant token budget.

External calls: PII masking (`<EMAIL_1>`, `<PHONE_1>`, `<NAME_1>`) → Guardrails validation input+output → unmasking on response.

**Output validation (opt-in per call):** `InferRequest.output_schema` (JSONSchema 2020-12) → extract JSON from completion → validate → 1 repair round on fail → 502 `LLM.OUTPUT_VALIDATION_FAILED` if 2nd fail. Audit row carries `schema_repaired=true|false`.

---

## 9. Authorization Model

**Phase 1:** RBAC (roles trong JWT claims).
**Phase 2+:** RBAC + ABAC → Hybrid PDP returns `{ allow, reason, policy_id, missing_perms[] }`.

| Portal | Roles |
|---|---|
| P1 | `SUPER_ADMIN` (MFA required), `ADMIN`, `SUPPORT`, `CSM` |
| P2 | `MANAGER` (≥1 required), `OPERATOR`, `ANALYST`, `VIEWER` |
| P3 | `STUDIO_ADMIN`, `STUDIO_ANALYST` (per-enterprise scope) |
| P4 | `PERSONAL_USER` (self only) |

---

## 10. Pricing Model (giữ ROI-Hybrid v3, expanded Phase 2)

| Plan | VND/month | Unique KH/month | Overage |
|---|---|---|---|
| PILOT | 1,000,000 | 500 max | No — upgrade required |
| ENT BASIC | 2,000,000 | 1,000 | +500K / 1,000 thêm |
| ENT MID | 5,000,000 | 4,000 | +400K / 1,000 thêm |
| ENT MAX | 8,000,000 | 10,000 | +250K / 1,000 thêm |
| ENT ROI | 8M + 1.5% revenue saved (cap 20M) | 10,000+ | Opt-in: ENT MAX ≥3 tháng |

Billing unit: `COUNT(DISTINCT customer_external_id)` per enterprise per billing_month → `enterprise_monthly_billing` (K-11). Quota matrix đầy đủ trong `docs/strategic/PLAYBOOK_90DAY.md` Phần 9.

---

## 11. Development Setup

```bash
# 1. Copy env
cp .env.example .env

# 2. Start infrastructure
docker compose up postgres redis kafka zookeeper ollama -d

# 3. Pull Ollama model (data_residency_strict + chat fallback)
docker exec kaori-ollama-1 ollama pull qwen2.5:14b
docker exec kaori-ollama-1 ollama pull bge-m3   # embedding

# 4. Start all services
docker compose up -d

# 5. Frontend dev (currently PAUSED for restructure)
# cd frontend && npm install && npm run dev
```

**Service URLs (Phase 1 đang chạy):**
- `localhost:3000` Frontend (paused) · `localhost:8080` API Gateway · `localhost:8082` Swagger
- `localhost:8085` Kafka UI · `localhost:3001` Grafana · `localhost:11434` Ollama

---

## 12. Adding New Features (v4-aware)

**Step 0 — locate feature in v4 catalog:**
1. Tìm code v4 của feature (ví dụ `P2-M26-043` Framework picker) trong `docs/BACKLOG_V4.md`.
2. Xem layer (L0..L5 + L4.5) trong `docs/strategic/SAD_SKELETON_V2.md` Phần 3.
3. Xem API trong `docs/API_CATALOG_V4.md`.

**New analysis template (L3 reasoning):**
1. Add to `services/ai-orchestrator/reasoning/...` (Phase B) hoặc `services/ai-orchestrator/analytics/template_registry.py` (Phase 1 legacy).
2. Update `docs/BACKLOG_V4.md` status.
3. Update `docs/api-specs/ai-orchestrator.openapi.json` via `python scripts/dump_openapi.py`.
4. FE — đợi anh restructure.

**New cleaning rule (L2 Silver):**
1. Add function in `services/data-pipeline/data_plane/silver/rule_catalog.py` (Phase B path) hoặc `services/data-pipeline/silver/rule_catalog.py` (Phase 1 legacy).
2. Register in `RULE_CATALOG` under category (UNIVERSAL/BY_TYPE/BY_PURPOSE/AI_DETECTED).

**New workflow node (L4):**
1. Declare `side_effect_class` (K-17). Pure / read-only / write_idempotent / write_non_idempotent / external.
2. Add activity in `services/ai-orchestrator/workflow_runtime/activities/` (Phase B).
3. Declare retry policy + compensation (if `external`).
4. Add to YAML schema test fixture.

**New connector (L1 ingestion, Phase 1):**
1. Add in `services/data-pipeline/ingestion/connectors/{name}/` (Phase B path).
2. Implement contract: `extract_events()` → normalized event stream → Bronze.
3. PII redaction before publish (K-5).

**New observability metric (Cross-cutting):**
1. Counter / histogram trong service code.
2. Tag `tenant_id` (K-19), `workflow_id`, `service_name`.
3. Add Grafana dashboard JSON in `infrastructure/grafana/dashboards/`.

---

## 13. Engineering Tenets

1. **Dumb baseline first** — statistical → ML → LLM
2. **Measure before optimize** — profile + dashboard trước khi index
3. **Fail loud** — không silent except swallow; log + propagate
4. **Explicit over implicit** — `tenant_id` truyền tường minh (K-12)
5. **Privacy by default** — Qwen local default; vendor opt-in qua `consent_external=True` + per-call flag (K-4, ADR-0015)
6. **Decision traceability** — mỗi decision tự động log + confidence + alternatives (K-6)
7. **Vietnamese business language** — UI tránh "ETL", "dtype", "inference"
8. **Additive-only event contracts** — thêm field, không xóa/rename
9. **Immutable billing** — `enterprise_monthly_billing` upsert-only, không delete
10. **Side-effect class declaration** — mỗi workflow node tuyên bố class (K-17)
11. **Tenant_id is span attribute, not log line** — K-19; trace search by tenant
12. **Vault-only secrets Phase 1.5+** — K-18

---

## 14. Phase Status (v4 reset 2026-05-08)

> Phase 1 v3 + Phase 2 Sprint 2.1+2.2 đã ship — code đó vẫn dùng, relabel sang mã v4 trong `docs/BACKLOG_V4.md`. Lịch sử shipping của v3 lưu tại `docs/archive/CLAUDE_v2.5.0.md` và `docs/archive/BACKLOG_v3.md`.

### Migration v3 → v4 (Phase A/B/C in `docs/RESTRUCTURE_PROPOSAL.md`)

- **Phase A — Documentation freeze (2026-05-08):** ✅ tạo strategic/* + BACKLOG_V4 + API_CATALOG_V4 + GAPS_V4 + RESTRUCTURE_PROPOSAL + 8 ADRs (0010-0017) + rewrite CLAUDE.md (file này) + archive v3 trackers. **Không touch code.**
- **Phase B — Code restructure (chờ anh duyệt):** internal split `data-pipeline/` + `ai-orchestrator/` theo v4 layer; skeleton folder + service.yaml cho 4 service mới (process-mining, adoption-intel, economics, workflow-engine) + 6 infra (temporal, clickhouse, minio, vault, otel, k8s). Không break API. Pilot Olist không gián đoạn.
- **Phase C — Sprint P1-S1 (chờ Phase B):** 21 features; 18 đã có, 3 net new (OBS-012 structured logger, P2-M20-007 first-login force-change-pwd, smoke test suite). ~3.5 ngày dev. K8s defer P15-S9.

### Branching

```
main            ← pilot Olist + Phase 2 v3 frozen (hotfix only)
docs/v4-reset    ← Phase A docs (em đã làm xong)
feat/v4-restructure ← Phase B (chờ anh OK)
feat/v4-p1-s1   ← Phase C Sprint 1
feat/f-061-...   ← (open) merge to main as deprecated experiment, không tính burndown v4
```

### Sprint progress tracker

Khi mỗi sprint v4 ship: tick status trong `docs/BACKLOG_V4.md` row tương ứng + cập nhật table dưới đây.

| Phase 1 (M1-M4) | Status |
|---|---|
| P1-S1 — Cluster ready, monorepo, CI/CD, basic auth | ✅ a465ca0 |
| P1-S2 — Multi-tenancy + RLS + Vault setup | ✅ 783a9ac (Task C deferred → P15-S9) |
| P1-S3 — First 3 connectors + Bronze tier (MinIO) | ✅ c2799f6 (skeleton + Phase B-2 bronze move) |
| P1-S4 — Silver + Gold + data quality | ✅ 76a5b27 (Phase B-2 silver+gold move complete) |
| P1-S5 — Reasoning Layer + LLM integration | ✅ 104b05b (K-20 + OBS-008 + reasoning/) |
| P1-S6 — Workflow Engine contract + idempotency | ✅ 62cd0b3 (K-17 + REL-002/004/005; Temporal worker → P15-S9) |
| P1-S7 — Process Mining v1 + Adoption + NOV basic | ✅ 5b7c153 (3 NEW org_intel modules; runtime → P15-S9) |
| P1-S8 — Telegram Bot pluggable adapter + closeout | ✅ Phase 1 v4 complete; tag `v4.0-phase1-complete` |

**Phase 1 v4 closeout 2026-05-08** — see `docs/archive/PHASE1_V4_CLOSEOUT.md`. 1003 Python pass + 31 Java AuthService + 3 Java IT compile. 8 sprints × 9 commits on linear branch chain `docs/v4-reset` → `feat/v4-p1-s8`. drift Olist stashed `stash@{0}` since P1-S3.

| Phase 1.5 (M5-M6) | Status |
|---|---|
| P15-S9 — K8s + Vault HA + Temporal + Telegram + Adoption full + NOV cron + ClickHouse | ✅ 8/10 D-pieces ship + pushed origin 2026-05-12 (`feat/p15-s9-d1`). PR #179 OPEN, CI red (budget exhausted → June reset). Defer to P2: D2 Java VaultClient, D4a Postgres CDC real, D4c Zalo metadata real, D8 dual-write cutover, K8s FPT Cloud provision, Temporal worker cutover. |
| P15-S10 — NOV A/B + PM email/cal + RAG router + PageIndex | ✅ 8/8 D-pieces ship + HTTP layer wired 2026-05-12. 5 endpoints exposed: `/rag/answer`, `/adoption/interventions/trigger`, `/process-mining/connectors/{gmail-outlook,calendar}`, `/economics/revenue/estimate`. PageIndex PyPI wrap stub-only (defer to P2). |
| P15-S11 — DocSage + Stage 5/7/12 + Memory storage adapters + perf | ✅ shipped 2026-05-17. DocSage D1→D6 end-to-end (`7a47b17`..`c6e47c5`) + Stage 5 Ontology 7-Primitives (`7c02538`) + Stage 7 Memory 4-tier (`2ed08e4`) + Stage 12 Loop A/B+Promotion (`1e0e620`) + Phase 2 storage adapters Postgres/Redis/Neo4j/Temporal (`d4ab620`..`09cbe7a`) + NOV-REV-006 variance + NOV-CST-012 cost amort (`a37f215`) + OBS-005 head-based sampling (`b503259`). ai-orch 623→1144 (+521 tests). |
| P15-S12 — CFO report + SLO alerting | ✅ shipped 2026-05-17. NOV-RPT-020 CFO quarterly digest (`66d2d31`) + OBS-017 SLO burn-rate alerts + OBS-020 SLI/SLO Grafana dashboards (`ddda88b`). |

**Phase 1.5 closeout 2026-05-17** — branch `feat/p15-s9-d1` HEAD `3d434e4`, 110+ commits ahead of `main`. All 4 sprints ship. Test deltas through Phase 1.5: ai-orchestrator 514→1261, notification-service 31→58, data-pipeline 366→~510, llm-gateway 96→102. **Deferred to Phase 2** (carried forward, NOT Phase 1.5 blockers): D2 Java VaultClient, D4a Postgres CDC connector real, D4c Zalo metadata connector real, D8 dual-write cutover, PageIndex PyPI wrap, K8s FPT Cloud cluster provision, Temporal worker live cutover (worker code ready, gated behind `TEMPORAL_ENABLE_WORKER=true`).

| Phase 2 (M7-M12) | Status |
|---|---|
| P2-S13 — All 8 PM sources operational | ✅ shipped 2026-05-17 (`a299bf5`). PM-EVT-006 Slack/Teams + PM-EVT-007 Microsoft SharePoint + PM-EVT-008 Generic webhook connectors. |
| P2-S14 — PM advanced algos + bypass detection + cohort | ✅ shipped 2026-05-17 (`c83fb84`). 5 anomaly detectors (PM-ANM-023..027) + Inductive/Fuzzy Miners (PM-ALG-016/017) + AI-HSC-016 cohort comparison. Established 8-section test methodology template at `tests/test_p2_s14_pm_algorithms.py`. |
| P2-S15 — Visual workflow builder (45 nodes + 25 templates) | ✅ shipped 2026-05-17 (`d0e959f`). Mig 068 `node_type_catalog` 45-row + mig 069 25 production templates × `industry_vertical` tag + `/workflow-node-types` + `/shared/agents/studio/builder/palette` (28 curated nodes) + 35 tests. |
| P2-S16 — Multi-user collab + Workflow as Code | ✅ shipped 2026-05-17. Workflow as Code = `POST /workflows/import` + `GET /workflows/{id}/export.yaml` validated against mig 068 catalog (`e438482`, +15 tests). Multi-user collab = mig 072 `workflow_editors/comments/locks` + 10 endpoints with K-13 anti-IDOR lock token (`ff8fd22`, +28 tests). |
| P2-S17 — Mobile app (read + approve) | ⏳ Features:0 — no scope in BACKLOG_V4, skip. |
| P2-S18 — Observability deep-dive | ✅ shipped 2026-05-17 (`1886ca8`). Row renamed from "SSO + MFA + field-level encryption" → "Observability deep-dive" because actual features are OBS-018/021/023, not security. OBS-018 anomaly detection (z-score + EWMA) + OBS-021 capacity planning (linear regression) + OBS-023 session replay (opt-in, mig 073) + 36 tests. Security carved out to new P2-S25. |
| P2-S19/P2-S20 — Microservices extraction | ⏭ **DEFERRED Phase 3** (decision 2026-05-18). Monolith sufficient at 100-customer scale; Phase B-2 internal boundaries already clean → Phase 3 extraction = file move. ADR-0010 updated. |
| P2-S21 — Workflow ontology + OKR mapping + T-Cube reasoning | ✅ shipped 2026-05-17. **T-Cube trace-augmented reasoning** (ADR-0021 + paper arXiv 2605.03344) D1-D4 + cron wiring + real llm-gateway adapter (`8b460a1`/`db9d6ba`/`e438482`/`050d835`, +79 tests). **OKR framework** P2-M212-001 (mig 071 + 9 endpoints `/p2/strategy/okr`) + **NOV-RPT-023 recommendations** + **NOV-RPT-024 simulation** (`24cf91e`, +36 tests). PLAYBOOK §2 rewritten (ADR-0022 org-first onboarding). |
| P2-S22 — Custom AI fine-tuning (MAX tier) | ⏳ not started — niche feature, low priority Phase 2. |
| P2-S23 — English UI + first non-VN customer | ⏳ not started — FE paused per §2. |
| P2-S24 — 100 customer milestone + Phase 2 retro | ⏳ not started — Week 47-48. |
| P2-S25 ⭐ NEW — SSO + MFA + field-level encryption | ✅ shipped 2026-05-17→18. **P2-AUTH-001 SSO Google** live end-to-end 2026-05-18 (mig 083 + `shared/sso_providers/` + `routers/sso.py` + Java `SsoController/SsoExchangeService` + gateway sso-public route + JwtAuthFilter pre-auth whitelist + FE `/sso-callback` page + login button; browser-tested with `nguyentruongan25051997@gmail.com` Google account). Microsoft provider code-complete but inactive (anh provision M365 Dev tenant when ready). **P2-AUTH-002 MFA TOTP** + **P2-ENC-001 field encryption** shipped 2026-05-17 (`b46bdca`, mig 074, 43 tests). **F-NEW11 follow-up 2026-05-18:** field-key history (mig 080) + re-encrypt worker (`shared/field_key_rotation.py`) + 2 endpoints `/p2/auth/field-key/reencrypt[/status]` + 41 tests. Closes latent bug where rotation overwrote `key_ref` in-place. **F-NEW12 2026-05-18:** SSO Google end-to-end (this row). |
| P2.5 ⭐ NEW — MinerU pattern borrow + AI node catalog | ✅ shipped 2026-05-18→19 (10/10 BE done; FE bbox highlight UI waits FE restructure). **Patterns 1+2** block taxonomy + header/footer strip (`25e82be`). **Detection wire-in + spoof guard** ingestor whitelist by magic-byte-aware document_type (`7dfa2b1`). **Pattern 3** pdfplumber tables → TABLE blocks with markdown+html+rows metadata (`34afe4b`). **classify_document + extract_structured_data** AI nodes (`2792f21`, mig 085 catalog). **summarise_document + sentiment_analysis + dedup_records** (3 light nodes, `99471cd`, mig 086 — dedup is K-17 PURE, others read_only LLM). **Pattern 4** multi-column reading-order reconstruction via pdfplumber bbox + X-histogram bimodality detection (`be6867a`). **OCR Qwen2-VL adapter** /v1/ocr in llm-gateway + data-pipeline ocr_client + ingestor escape hatch on `unsupported_today`; K-4 ENFORCED at schema level (no consent_external on OcrRequest, pinned by test) — vendor vision = Phase 3 + ADR (`1c4667c`). **compare_to_template** RAG-backed contract diff with clause extraction → BGE-M3 embed → cosine match → per-pair LLM diff → 17-keyword risk bump → risk score 0..1 (`0ce5115`, mig 087). **Pattern 5 bbox BE foundation** (`e0ce848`) — Bbox dataclass on Block + populated from pdfplumber `find_tables()` for TABLE blocks; TEXT blocks bbox=None until paragraph chunking lands (Phase 2.6); FE highlight UI waits FE restructure. Test deltas: ai-orchestrator 1554→1899 (+345), data-pipeline 519→691 (+172), llm-gateway 102→178 (+76). |

**Phase 2 + 2.5 progress 2026-05-19 EOD** — `feat/p15-s9-d1` HEAD `0ce5115`, **185 commits ahead `main`**. ai-orchestrator **1874 tests pass / 0 failing**, llm-gateway 178, data-pipeline 663 (minus 4 pre-existing test_tenant_db.py MagicMock failures noted, unrelated). 12 new migs (068-074 P2; 080+083 SSO; 084 Vault grants; 085-087 P2.5 catalog extensions; 086 = node_type_catalog rows for the 9 P2.5 nodes). 4 new ADRs (0021 T-Cube, 0022 org-first onboarding, 0023 knowing-doing-gap heuristic, 0025 MinerU "borrow patterns NOT lib"; note 0024 was taken by Mem0 port — ADR-0025 is the MinerU sibling).

| **Workflow Execution Closeout** (post-2.5, gap audit driven) | Status |
|---|---|
| Audit 2026-05-19 — Gap finding | 25 mig 069 templates = seed-only; 45 catalog nodes but only 14 Temporal activities, none mapping to catalog keys; no `POST /workflows/{id}/run`; Temporal worker default OFF. **64% of 39 documented workflows non-executable.** |
| **Commit 1** Node executor registry + 6 first-wave + run endpoint | ✅ `d77cccd` (2026-05-19). `node_executor.py` ABC + REGISTRY singleton + coverage_report; 6 executors (`if_else`/`switch`/`aggregate` pure, `read_table` read_only, `update_record` write_idempotent, `send_email` external w/ K-13 dedup); `runner.py` Kahn topo-sort + per-node persistence + `run_in_background`; mig 088 `workflow_runs` + `workflow_run_nodes`; 4 endpoints `POST /workflows/{id}/run` (202 + RFC 7807 on missing executors) / `GET /workflow-runs/{id}` / `/nodes` / `/workflows/{id}/runs`; notification-service `workflow-freeform` template added. 37 new tests. ai-orch 1900→1936. |
| **Commit 2** Approval gate + form submission + resume | ✅ `def7a4f`. `ApprovalGateExecutor` (auto_threshold for tiered flows + pause/resume via workflow_approvals); `ReadFormSubmissionExecutor`; mig 089 `workflow_approvals` + `workflow_form_submissions` with RLS; resume-aware runner (preload completed nodes + resolved approvals before topo loop, idempotent re-run); 3 endpoints `GET/POST /workflow-runs/{id}/approvals,approve` + `POST /workflow-form-submissions`; K-13 anti-IDOR cross-check `X-User-Role` ∈ approver_roles[]. 20 new tests. ai-orch 1936→1955. **Registry coverage 6→8 of 45 (18%)**. |
| **Commit 3** Adoption hourly Temporal cron + activation runbook | ✅ `f8ca879`. 4 Temporal activities wrap existing `org_intel.adoption` (list_active_tenants/compute_snapshot/persist/trigger_intervention); `AdoptionHourlyAggregatorWorkflow` fan-out with per-class retry policies; mig 090 `adoption_health_snapshots` with at-risk partial index; `docs/runbooks/workflow-execution-enable.md` (Step 1 verify migs / Step 2 in-process path live today / Step 3 enable Temporal worker `TEMPORAL_ENABLE_WORKER=true` + schedule CLI for adoption/nov/memory crons / Step 4 holster / Step 5 8-symptom troubleshooting). 9 new tests. ai-orch 1955→1964. Temporal workflows 5→6. |
| **Coverage status post-closeout** | **8 of 45 catalog executors registered**; covers approval-driven templates (Discount/Refund/Invoice/Budget/Proposal/Vendor Pay = 6/25 = 24%); 37 remaining executors stub-mapped in runbook §2d (AI nodes wrap llm-gateway, action nodes wrap external integrations, data nodes wrap connectors). In-process runner production-ready (no Temporal needed); cron path runbook-ready (TEMPORAL_ENABLE_WORKER flip + CLI). |
| **Wave 2b** 8 AI node wrappers | ✅ commit `f433fff` (2026-05-19). `executors/ai.py` ships 8 read_only nodes wrapping llm-gateway: `classify_text` · `generate_narrative` · `rag_query` · `call_insight_engine` · `call_risk_detection` · `call_forecasting` (pure compute, linear regression) · `extract_entities` · `call_recommendation_engine`. Each handles input validation + LLM dispatch via `complete_structured` + output coercion (clamping, OOV-coerce, JSON repair fallback). 39 new tests pin per-executor behaviour with stubbed llm_router. **D.3 NPS Follow-up + E.1 Inventory Restock now fully LIVE 5/5 nodes.** Test suite: ai-orchestrator 1964 → 2003 passed. Templates now: 9 LIVE (was 7), 16 PARTIAL (was 11), 14 SEED (was 21). **Registry: 8 → 16 of 45 (36%)**. Wave 3 (~10 nodes for full template coverage) listed in runbook §2d. |
| **Wave 3** 10 output/action/validate/data nodes | ✅ commit `cd2b460` (2026-05-19). 4 new executor files: `output.py` (publish_insight + publish_alert + create_task + display_dashboard + save_to_database), `action.py` (call_api with K-13 in-process dedup + SSRF host allowlist + trigger_workflow child-run spawner + generate_report queue-then-render), `validate_exec.py` (pure JSON Schema validator — type/enum/range/length/pattern/array/nested-object), `data.py` extended with `read_email` (claim-from-intake-queue with SELECT FOR UPDATE SKIP LOCKED). mig 091: 5 new tables — workflow_insights / workflow_alerts / workflow_tasks (UNIQUE task_key) / workflow_dashboard_tiles (UNIQUE dashboard_key+tile_key) / workflow_email_intake — all with RLS isolation. 42 new tests. Test suite: ai-orchestrator 2003 → 2045 passed. **Templates flip massively**: **17 of 25 templates fully LIVE 5/5 nodes** (B.1/B.2/B.4 marketing + C.1/C.2/C.4/C.5 sales + D.1/D.3/D.4/D.5 CS + E.1/E.4/E.5 warehouse + F.2/F.4/F.5 finance). 5 PARTIAL (4/5 — B.3/B.5/C.3/E.3/F.1). 3 SEED still need scheduled_trigger + filter + send_chat_message + log (D.2 SLA Escalation / E.2 Supplier Audit / F.3 Monthly Close). 39-workflow totals: **24 LIVE (62%) / 12 PARTIAL (31%) / 3 SEED (8%)** vs pre-closeout 5/9/25. **Registry: 16 → 26 of 45 (58%)**. Wave 4 (~8 utility nodes: scheduled_trigger/filter/transform/join/split/send_chat_message/log/read_webhook) → full 25/25 templates LIVE. |
| **Wave 4** 8 utility nodes — closeout complete | ✅ commit `<TBD>` (2026-05-19). New `executors/utility.py`: scheduled_trigger (pure marker — Temporal Schedule provides actual cron) + filter (pure predicate via reused `_eval_condition`) + transform (pure project/rename/derive with map/fn/literal) + split (pure half/fraction/predicate split + deterministic seed for testing) + join (pure inner/left list join with prefix_right) + log (structlog pure emission) + send_chat_message (external — INSERT into workflow_chat_outbox with K-13 dedup via source_ref) + read_webhook (read_only — SELECT FOR UPDATE SKIP LOCKED claim from workflow_webhook_intake). mig 092: 2 new tables — workflow_chat_outbox (bot adapter consumer pending) + workflow_webhook_intake (HTTP receiver writes upstream). 40 new tests. Test suite: ai-orchestrator 2045 → 2085 passed. **All 8 remaining templates flip LIVE**: B.3 VIP + B.5 A/B + C.3 Renewal + D.2 SLA + E.2 Supplier + E.3 QC + F.1 Invoice + F.3 Monthly Close. **ALL 25/25 mig 069 business templates fully executable**. 39-workflow totals: **32 LIVE (82%) / 7 PARTIAL (18%) / 0 SEED (0%)** vs pre-closeout 5/9/25. **Registry: 26 → 34 of 45 (76%)**. 11 catalog keys remain unused — none block existing templates; ship when a future template needs them. |
| **Wave 5** 11 final nodes — 100% catalog coverage | ✅ commit `<TBD>` (2026-05-19). New `executors/wave5.py`: `sort` + `merge` (concat/interleave/dedupe_keys) + `deduplicate` (composite-key keep-first/last) + `enrich` (read_only master left-join from TABLE_WHITELIST) + `wait_for_condition` (polling SELECT until match/timeout, POLL_WHITELIST ⊂ workflow_* tables) + `read_api` (HTTP GET mirror of call_api with shared host allowlist) + `read_calendar` / `read_chat` (claim from new intake tables via SELECT FOR UPDATE SKIP LOCKED) + `read_file_upload` (lookup `bronze_files` by file_id with K-12 RLS) + `send_sms` (workflow_chat_outbox channel='sms') + `export_file` (write_idempotent INSERT workflow_export_files queue). mig 093: workflow_calendar_intake + workflow_chat_intake + workflow_export_files + ALTER workflow_chat_outbox.channel CHECK to add 'sms'. 43 new tests. Test suite: ai-orchestrator 2085 → 2128 passed. **Registry: 34 → 45 of 45 (100% catalog coverage)**. No executor gaps remain — any future mig 069-style template composes pre-built nodes. |
| **Closeout complete 2026-05-19** | The 2026-05-19 workflow-gap audit raised "templates are DB seed only — 25/39 (64%) non-executable". Seven commits later (d77cccd→def7a4f→f8ca879→835269c→f433fff→cd2b460→bf2aa0d→`<W5 TBD>`): all 25 templates fully LIVE end-to-end via in-process runner; 100% catalog coverage. Registry 45/45. ai-orchestrator suite 1900 → 2128 (+228 tests). Templates LIVE: 0 → 25. 7 PARTIAL items remaining are system pipelines requiring orchestration (Stage 2-4 auto-trigger, Stage 5 auto-trigger, Stage 8-9 MV automation, Stage 10-12 Action Runtime cutover) + 2 auxiliary cron flows pending Temporal cluster activation (runbook ship). Branch `feat/p15-s9-d1` ~204 commits ahead `main`. |

### Phase 2.6 — Orchestration Hardening (anh's architectural review 2026-05-19)

Following catalog closeout, anh raised 6 distributed-systems concerns: orchestration coupling / Temporal SPOF / Gold scaling / Ontology research-project risk / priority ordering / "biggest risk is distributed operational correctness, not AI quality". Em accepted all 6 + scoped 12 items P0/P1/P2.

| Phase 2.6 P0 — Operational Correctness Foundation | Status |
|---|---|
| **P0.1 Event sourcing** `workflow_events` | ✅ `c4eb59d`. mig 094 append-only table with immutability triggers + 15-value event_type enum + per-run monotonic sequence_no. event_store.py: EventType / WorkflowEvent / RunProjection dataclasses + async append_event + load_event_stream + pure project_state. Runner wired to emit workflow_created/started/resumed/paused + per-node started/completed/failed/skipped/paused/approval_resolved + terminal completed/failed. 13 new tests. ai-orch 2128 → 2141. |
| **P0.2 Formal state machine** | ✅ `1b3e9ae`. state_machine.py: WorkflowRunState + NodeRunState enums + ALLOWED_WORKFLOW + ALLOWED_NODE frozensets (explicit (from, to) edges; terminals frozen). transition_workflow_status() + transition_node_status() — atomic SELECT FOR UPDATE + validate + UPDATE. StateTransitionDenied exception. Runner._update_run_status now goes through state machine — illegal transitions LOGGED (not raised, runner stays robust). 53 new tests (parametrised allowed/forbidden lattice). ai-orch 2141 → 2194. |
| **P0.3 Persistent idempotency_records** | ✅ `e68f841`. mig 095 workflow_idempotency_records(record_id, enterprise_id, idempotency_key UNIQUE, response_payload jsonb, response_status, attempt_count, expires_at) + RLS. idempotency_store.py: derive_key (SHA-256) + get_or_set (atomic SELECT FOR UPDATE handling miss/hit/expired) + record_outcome + sweep_expired. call_api executor now tiers: in-process cache → persistent ledger → HTTP. Worker restart no longer re-fires POST. 10 new tests. ai-orch 2194 → 2204. |
| **P0.4 Replay harness** | ✅ `8d54230`. replay.py: ReplayHarness + ReplayResult + CachedSnapshot + diff_projection_vs_snapshot pure comparator + assert_projection_matches_cached pytest helper. Use cases: (1) admin drift detection sweep — load events + cached rows + diff; (2) deterministic test invariant — same events → same projection. 15 new tests covering happy-path/pause-resume/failed/partial-crash/diff-detection. ai-orch 2204 → 2219. |
| **P0 closeout 2026-05-19** | **All 4 P0 items complete.** Runtime now: (1) proves state via replay, (2) detects projection drift, (3) refuses illegal transitions, (4) dedupes external side effects across worker restarts. Foundation for P1 in place. ai-orch suite 2128 → 2219 (+91). |

| Phase 2.6 P1 — Distributed Readiness | Status |
|---|---|
| **P1.1 Module split** runner→state_store + state_machine | ✅ `54caed7`. state_store.py extracts DB CRUD from runner.py (load_run / fetch_run_status / upsert_run_side_columns / upsert_run_node / load_completed_node_outputs / load_resolved_approvals / load_workflow_definition). Runner methods now thin-wrap state_store; public surface unchanged so existing callers + tests untouched. 3-way separation per anh's architectural review §1a (Workflow Definition / Orchestration / Execution). |
| **P1.2 Worker pool isolation** queue routing | ✅ `6ddb099`. queue_routing.py with 3-tier queues (kaori-critical-finance / kaori-default / kaori-low-priority). route_node_to_queue() applies rule chain (finance approval → critical / AI nodes → low-priority / default). Activity-name direct mapping for Temporal activities (NOV / adoption / memory loops all on low-priority). 24 tests. Activation = K8s manifest with TEMPORAL_TASK_QUEUE env per worker pool (no code change). Runbook extended in `docs/sprint/PHASE_2_6_DEFER_QUEUE.md`. |
| **P1.3 Gold incremental** CDC → ClickHouse | ⏳ DEFER (infra-gated). Design + cutover plan in defer-queue. Needs Kafka + Debezium + ClickHouse cluster. |
| **P1.4 Compensation runtime** saga | ✅ `54caed7`. compensation.py with COMPENSATION_REGISTRY + 4 builtin handlers (send_retraction_email / cancel_approval_request / delete_task / retract_alert). run_compensation_chain() walks completed external/write_non_idempotent nodes in REVERSE + invokes registered handler. Best-effort: handler exception captured + chain continues. Runner's 3 terminal-failure return paths now call _compensate_safe(). compensation_started/completed events emitted (reserved enum values from P0.1). 15 tests. |
| **P1 status** | 3 of 4 shipped; 1 defer (infra-gated). |

| Phase 2.6 P2 — Analytics + Ontology Governance | Status |
|---|---|
| **P2.1 ClickHouse cutover** | ⏳ DEFER (infra-gated). Helm chart in `infrastructure/clickhouse/` already; needs cluster provisioning + Debezium pipeline. Defer-queue documents migration plan. |
| **P2.2 Lifecycle FSM** | ✅ `6ddb099`. mig 096 lifecycle_state_transitions (entity_type + from + to + requires_event + requires_role + is_recovery). Seeded with 9 transitions: customer (lead/active_customer/at_risk/churned with win_back recovery) + asset (draft/published/archived). governance.py validate_lifecycle_transition() — refuses unknown transitions, missing required event, wrong required role. churned→lead requires `win_back` event + MANAGER role + is_recovery=true. |
| **P2.3 Edge taxonomy governance** | ✅ `6ddb099`. mig 096 ontology_edge_types (edge_type_key + 7-primitive source/target CHECK enum + cardinality + retention_days + governance_owner + deprecated_at). Seeded with 11 v0 edges. governance.validate_edge_type() — free-form edges blocked (NEO4j adapter MUST validate before INSERT). Process-level cache for registry lookups. |
| **P2.4 Streaming pipeline** | ⏳ DEFER (infra-gated). Flink/ksqlDB design in defer-queue. Watermarking for late events + per-tenant stateful aggregation. |
| **P2 status** | 2 of 4 shipped; 2 defer (infra-gated). |

| **Phase 2.6 closeout 2026-05-19** | **9 of 12 items shipped, 3 in defer-queue.** Code-only items: P0.1/P0.2/P0.3/P0.4 (event sourcing + state machine + persistent idempotency + replay) + P1.1 (module split) + P1.2 (queue routing) + P1.4 (saga compensation) + P2.2 (lifecycle FSM) + P2.3 (edge taxonomy) = all production-ready. Infra-gated: P1.3 (CDC) + P2.1 (ClickHouse) + P2.4 (Streaming) — full design in `docs/sprint/PHASE_2_6_DEFER_QUEUE.md`. ai-orch suite 2128 → 2279 (+151 tests across 8 commits c4eb59d→6ddb099). |

### Phase 2.7 — Production-Readiness Governance Layer (anh's 3-dim review 2026-05-19)

Following Phase 2.6 close, anh raised a 3-dimension production-readiness review pushing Data Pipeline / Distributed Runtime / Observability-Governance from "trung bình-khá" to "cao". Em scoped 5 items P1/P2/P3 around lineage / ops console / quotas / AI governance / declarative policy.

| Phase 2.7 — Governance + Observability | Status |
|---|---|
| **P1 Data lineage tracking** | ✅ `011965b`. mig 097 `data_lineage_edges` with 12 ObjectKind enum (bronze_file/silver_row/gold_row/ontology_entity/ai_decision/workflow_run/workflow_node/workflow_insight/workflow_alert/workflow_task/document_chunk/embedding_vector) + RLS + ON CONFLICT idempotent ingestion. `shared/lineage.py`: record_edge / record_edges_batch / walk_upstream / walk_downstream (BFS w/ cycle detection + max_depth/max_nodes caps). `routers/lineage.py`: 2 endpoints `GET /lineage/{kind}/{id}/{upstream,downstream}` with admin authz. 14 new tests covering ObjectKind shape / record insert / batch atomicity / walk truncation / cycle protection. ai-orch 2279 → 2293. |
| **P1 DLQ recovery console** | ✅ `011965b`. `routers/dlq_console.py`: 5-source unified ops surface — Kafka DLQ + Redis stream DLQ + workflow_run failed + workflow_idempotency_records expired + workflow_compensation logs. Endpoints `GET /admin/dlq` (paginated unified list) / `POST /admin/dlq/{source}/{id}/{retry,replay,requeue,discard}`. Admin-role-gated via X-User-Role check. BackgroundTasks for replay (non-blocking). 22 new tests covering each source's read path + retry semantics + admin authz + requeue idempotency. ai-orch 2293 → 2315. |
| **P3 AI governance audit** | ✅ `5e750b2`. mig 098 `ai_decision_audit` with conditional immutability trigger (only override fields user_id/at/note UPDATE-able; DELETE blocked). Captures model_version + model_provider + prompt_hash + prompt_size + context_refs jsonb + confidence + output_hash + output_validated + consent_external + pii_redacted + latency_ms + token counts + cost_cents + human_override fields. `shared/ai_governance.py`: hash_prompt/hash_output (SHA-256 + 1MB truncation) + record_ai_call (full validation: task_kind required, confidence 0..1) + record_human_override (only trigger-allowed mutation) + list_for_tenant (paginated w/ only_overridden filter). 9 tests covering hash determinism / validation / insert shape. |
| **P3 Declarative policy engine** | ✅ `5e750b2`. mig 099 `policy_rules` (rule_key UNIQUE + scope global/tenant/role + priority asc + condition_json + action enum allow/deny/require_approval/rate_limit/audit + action_params + metadata) seeded with 3 K-rule conversions: k4_consent_external_required (global deny) + finance_invoice_cfo_threshold (global require_approval) + mfa_required_super_admin (role deny). `shared/policy_engine.py`: PolicyDecision dataclass + evaluate_condition (pure recursive eval, ==/!=/>/>=/</<=/in/notin + compound and/or) + evaluate (top-level walks rules in priority order, first match wins; tenant/role-scoped filtered before condition check) + 60s TTL cache (set_cache/reload_cache test hooks). 14 tests covering operator matrix / compound logic / scope filtering / priority order / seed rules. |
| **P2 Tenant quotas (partial — single-tenant + rolling windows)** | ✅ `5e750b2`. mig 099 `tenant_quotas` (per-tenant per-type per-period max) + `tenant_quota_usage` (rolling counter UNIQUE on tenant+type+window_start) — both RLS-scoped. Seeded 5 default quota types via CROSS JOIN bootstrap: llm_tokens_external (per_day 1M), llm_tokens_local (per_day 10M), workflow_concurrent (rolling 20), api_calls (per_minute 1000), export_files (per_day 100). `shared/tenant_quotas.py`: _window_bounds pure window math (per_minute/hour/day/month/rolling with December rollover) + check_and_consume atomic SELECT FOR UPDATE + UPSERT (raises QuotaExceeded BEFORE commit so increment rolls back) + get_usage non-mutating read + fail_open_if_unconfigured graceful degradation. 12 tests covering 5 periods + Dec rollover + fail-open/closed/within/exceeds + negative amount validation. |
| **Phase 2.7 closeout 2026-05-19** | **5 of 5 items shipped, 0 defer.** Two commits (`011965b` lineage+DLQ + `5e750b2` governance+policy+quotas). ai-orch suite 2279 → 2350 (+71 tests). 3 new migs (097/098/099). 5 new modules (lineage/dlq_console/ai_governance/policy_engine/tenant_quotas). All K-1/K-6/K-12/K-13/K-17 invariants preserved; new K-rules encoded declaratively in policy_rules seed. **Production-readiness gap closed for governance/observability layer** per anh's 2026-05-19 review. |

| Phase 2.7 producer-side wiring (2026-05-20) | Status |
|---|---|
| **Wiring 1/4** record_ai_call producer on llm-gateway | ✅ `7bb4c65`. NEW `services/llm-gateway/ai_governance.py` mirror of the orch-side module — uses gateway pool + `SELECT set_config('app.enterprise_id', $1, true)` LOCAL=true for RLS pass. Wired to /v1/infer (after audit.log_decision) + /v1/embed + /v1/ocr. K-4 enforced at gov audit row: consent_external + pii_redacted set TRUE only for method='external'; embed/ocr ALWAYS False. Chat path concatenates system+user content for meaningful prompt_hash. Best-effort: DB failure logs + returns None, never breaks LLM path. 15 new tests, llm-gw 178 → 193. |
| **Wiring 2/4** tenant_quotas pre-flight gate | ✅ `6f93cff`. NEW `services/llm-gateway/tenant_quotas.py` mirror with `fail_open_on_infra_error` flag (default True — downed quota table doesn't block primary). /v1/infer charges `llm_tokens_external` when method='external', `llm_tokens_local` otherwise; estimate = prompt_chars + max_tokens × 4. On QuotaExceeded → 429 RFC 7807 BEFORE providers.invoke fires (no token spend / no audit / no governance row). `start_workflow_run` charges `workflow_concurrent` BEFORE WorkflowRunner.create_run (no run_id row pollution). +17 tests llm-gw (193→210), +2 tests ai-orch (2350→2352). |
| **Wiring 3/4** policy_engine.evaluate at approval_gate | ✅ `1796c16`. `executors/approval.py` builds policy_ctx (department_type + node_type_key='approval_gate' + amount_vnd + role) and calls evaluate(). Three outcomes: `deny` → NodeExecutorError (no DB row, runner marks failed); `require_approval` → override config's approver_roles + sla_minutes from action_params + SKIP auto_threshold (policy wins); `allow`/no-match → fall through to config. Try/except wraps evaluate so a downed policy_rules table doesn't break approval pipeline. Closes the declarative-rule gap: TODAY config auto-approves <10M VND from finance dept regardless of business policy; AFTER wiring, the seeded finance_invoice_cfo_threshold rule (>100M → CFO required, 1440 min SLA) overrides config. +3 tests ai-orch (2352→2355). |
| **Wiring 4/4** lineage edge emit at bronze→silver + output sinks | ✅ `31af408`. NEW `services/data-pipeline/shared/lineage.py` (write-side mirror; ALLOWED_KINDS frozenset matches orch ObjectKind enum). /clean endpoint emits ONE coarse edge per (bronze_file, run_id) → silver_row with transformation='stage4.clean.apply_rules' + metadata={row_count, quality_score, rules_applied}. Output executors (publish_insight/publish_alert/create_task) emit workflow_run_node → {insight,alert,task} edges via new shared `_emit_output_lineage` helper. create_task lineage emit only on first INSERT (UPSERT-update skips redundant edge). Best-effort try/except wraps the helper so a downed lineage table doesn't break output pipeline. Backward walk now navigable end-to-end: workflow_insight → workflow_run_node → ... → silver_row → bronze_file. +4 tests data-pipeline (691→695). |
| **Wiring complete 2026-05-20** | **4 of 4 wiring commits shipped + pushed.** Phase 2.7 governance layer flips from "shape" (tables + modules exist) to "production" (producers writing, gates enforcing). All 4 K-rules — K-1 RLS / K-6 audit / K-13 idempotency / K-17 side-effect class — preserved at every wire point. Best-effort error semantics consistent: gov audit + lineage + policy all log + skip on infra failure; primary path (LLM call, workflow run, ingestion) NEVER breaks because governance is down. Test deltas: llm-gw 178 → 210 (+32), ai-orch 2350 → 2355 (+5), data-pipeline 691 → 695 (+4). Branch ahead `main` ~221 commits. PR #179 still red (June CI reset pending). |

### Phase 2.8 — Industry Template 3-tier Bootstrap (anh's UX redesign 2026-05-20 EOD)

Anh review 2026-05-20: "Workflow UI chưa rõ vật thể. SME không tạo workflow từ canvas trắng. Phải bắt đầu từ phòng ban. Card phải rõ. Có cấu hình chuẩn theo ngành (Retail / F&B / Logistics / Finance / Healthcare / Manufacturing / Education / Generic SME)."

| Phase 2.8 D-piece | Status |
|---|---|
| **D1** Mig 101 industry catalog tables | ✅ `<TBD>`. 6 bảng: `industry_templates` (8 industries — 3 seeded) + `industry_department_templates` (per-industry default depts) + `industry_workflow_links` (M-N bridge industry × dept × workflow_template) + `industry_kpi_templates` + `industry_data_schema_templates` + `industry_role_permission_templates`. Tất cả platform-shared, no RLS (cùng pattern mig 061). +1 view `v_industry_overview` cho FE picker. |
| **D2** Mig 102 customer config + versioning | ✅ `<TBD>`. 5 bảng RLS-scoped: `customer_workflow_versions` (immutable snapshot — K-2 trigger refuse UPDATE/DELETE) + `workflow_customizations` (edit log với edit_mode ∈ {simple, advanced, developer}) + `enterprise_industry_bootstrap` (UNIQUE per enterprise → K-13 idempotency) + `enterprise_workflow_mode` (3-mode + plan-gated unlock flags) + `workflow_change_requests` (runtime CR link tới BA 4.2). +1 view `v_workflow_version_status`. |
| **D3** Mig 103 seed Retail/Finance/Generic SME | ✅ `<TBD>`. **Retail**: 6 dept × 15 wf link × 8 KPI × 6 schema × 5 role. **Finance**: 5 dept × 4 wf link × 7 KPI × 4 schema × 5 role. **Generic SME**: 4 dept × 5 wf link × 4 KPI × 3 schema × 4 role. Workflow links reference existing mig 054 + mig 069 templates via display_name LIMIT 1; rows with missing template silently skipped (forward-compatible). 5 industry còn lại (F&B/Logistics/Healthcare/Manufacturing/Education) **defer Phase 3** — seed khi customer đầu tiên thuộc industry đó ký (tránh "template chết"). |
| **D4** Router industry_bootstrap.py + 10 endpoint | ✅ `<TBD>`. `GET /industries` (overview) + `GET /industries/{id}` (full bundle: industry + depts + workflows + KPIs + schemas + roles) + `GET /industries/{id}/departments` + `GET /industries/{id}/workflows?recommendation_level=core\|suggested\|advanced` + `POST /enterprises/{id}/bootstrap-from-industry` (body: industry_id + dry_run + dept_keys_to_skip + force) + `GET /enterprises/{id}/bootstrap-status` + `GET /workflows/{id}/versions` + `POST /workflows/{id}/customize` + `GET /enterprises/{id}/workflow-mode` + `PATCH /enterprises/{id}/workflow-mode`. K-12 anti-IDOR (path enterprise_id MUST = X-Enterprise-ID header). K-13 idempotency via UNIQUE(enterprise_id) — force=true để re-bootstrap destructive. |
| **D5** Tests + ADR-0026 | ✅ `<TBD>`. `tests/test_industry_bootstrap_router.py` 13 tests: list industries / get detail / 404 missing / dry-run preview no-writes / anti-IDOR 403 / already-bootstrapped 409 / industry not found 404 / status when not-bootstrapped / customize 404 / customize happy path / workflow-mode default / PATCH 422 invalid mode / PATCH anti-IDOR / PATCH upsert. ADR-0026 documents 3-tier decision + 3-mode plan-gate + customization → CR flow + alternatives (A/B/C rejected). |
| **D6** Update feature-workflows.html + CLAUDE.md | ✅ `<TBD>`. HTML viewer thêm section A.10 "Industry Template Bootstrap" với Mermaid flowchart (admin → pick industry → dry-run → idempotency check → clone depts + workflows → audit row → 3-mode default → tenant review → customize → snapshot K-2). Glossary extended với Industry Template / Workflow Card / 3-Mode UI / Customer Configuration. Version bumped 3.8.1 → 3.9.0. |
| **D7** workflow-builder-ux.html mockup + feature-screens.html redesign | ✅ `<TBD>` (anh's review 2026-05-20 EOD chấm feature-screens UX 6/10 + workflow catalog 5.5-6/10). NEW `docs/sprint/workflow-builder-ux.html` — interactive 5-step wizard mockup demonstrate card format chuẩn anh chốt (Owner/Input/Required docs/AI action/Branch/Output/SLA). 11-point UX redesign vào feature-screens.html. |
| **D8** Tiếp queue: P2-20/P2-27/P2-28 + Navigation IA + checkpoint | ✅ `<TBD>` (anh review continue 2026-05-20 EOD2). P2-20 Insight Detail (3-tab + alternatives + lineage trace + T-Cube similar past), P2-27 Workflow Testing (Test Run + A/B Parallel-Run 90d), P2-28 Process Mining (Discovery SME + Analyst View). NEW IA section "Business vs Platform/Internal split" — top nav khách chỉ thấy Business; technical screens gated qua JWT permission claim, KHÔNG render menu với permission denied (anti-pattern). 9 màn priority Phase 2.8 done + 2 NEW. PROJECT_STATUS rev3 saved + mirrored vào docs/ba/. |
| **D9** BA mirror docs/ba/ FRD bump + Excel | ⏳ defer next session. 2.2 FRD bump để document FR-IND-* (Industry Bootstrap FR catalog) + 3.1 SRS UC-TB-NEW cho Industry Wizard. |

**Phase 2.8 closeout 2026-05-20 EOD2** — 8/9 D-piece ship; D9 BA FRD bump defer next session. Branch ahead `main` ~227 commits (Phase 2.7 wiring 221 + Phase 2.8 BE 1 + UX 1 + UX P2-11/P2-15 1 + UX P2-20/P2-27/P2-28/IA 1). ai-orch +14 tests. Phase 2.8 = Industry tier + UX redesign — KHÔNG sửa workflow_templates / workflow_nodes / executors / runtime (additive). Mọi 25 mig 069 template tiếp tục LIVE; chỉ thêm "menu" trên top + spec UX 9 màn priority + 2 NEW + IA split.

**Phase 2.8 UX polish 2026-05-20 EOD3** — anh's review 8.3/10 → ship commit `8968d48` 16 fixes / 6 nhóm A-F / gộp 1 commit. Verified 8 điểm anh raise + tìm thêm 8 cải tiến em phát hiện sau khi đọc full 6124 dòng 3 file UX. Diff: `feature-screens.html` +92 (P1-04 industry list cleanup, P2-11 footer cross-ref đúng, P2-15 Re-run CTA, P2-20 Mark not actionable + Permanently dismiss, P2-32 confirm modal 2-lần wireframe, SH-04 rewrite 5-source unified DLQ, "30→32 screens" count fix); `feature-workflows.html` +12 (title + "Internal — NOT customer UX" disclaimer banner); `workflow-builder-ux.html` full rewrite (5-step lẫn Onboarding → 4-step builder-only post-bootstrap: Template Library → Template Detail [NEW] → Card Stack → Card Editor; + Advanced mode reference collapsible; + 2 button rõ "Xem logic nhánh" / "Chuyển Advanced"; + K-rule enforcement block đầy đủ K-1/K-2/K-12/K-13/K-17/K-19). Branch ahead `main` 240 commits. **+ NEW**: `docs/sprint/PHASE_2_8_FE_IMPL_SPEC.md` — FE Implementation Spec 11 màn priority + 2 NEW (route + component tree + state + API + permission + empty/loading/error states) để FE team có baseline implement khi resume restructure per §2.

**Phase 2.8 Round 5 closeout 2026-05-21 EOD** — REVIEW_NOTES_for_Code_Repo.md (sync Round 5 BA mirror) raise 7 nhóm action items cho dev-facing artefacts. Em tuần tự ship 4 commits trong 1 session:

- **N2 ship `4d67acc`** — OpenAPI regen + API_CATALOG_V4 expand (+155 lines):
  - `scripts/dump_openapi.py` regen: orchestrator 46→**163 paths** (P15-S10 snapshot stale); pipeline 24 paths unchanged
  - API_CATALOG_V4 header: 169 baseline + ~30 Phase 2.5/2.6/2.7/2.8 NEW = ~187 actual
  - Process Mining section: 10 connectors table (Postgres CDC/Excel/Zalo/Gmail/Outlook/Calendar/Slack/Teams/SharePoint/webhook) — closes CR-0008
  - + SLA per-endpoint section (NFR-P-01..12 class-level matrix)
  - + Rate Limit section (5 tenant_quota types mig 099 + 429 Retry-After NFR-SEC-09)
  - + Error Codes section (11 HTTP class mapping với USR-ERR-*/SYS-ERR-* + recovery)
  - + API Versioning Policy (deprecation 6-month window with Deprecation+Sunset headers)
  - + Outbound Webhooks Contract (HMAC-SHA256 + retry 5 exponential + 8 event types)
  - FE TypeScript types regen: orchestrator.d.ts 12332→14409 (+2077); pipeline.d.ts unchanged

- **N3 ship `b820a81`** — Medallion Contract sync với SRS §2 (+65 lines):
  - 8-step Silver pipeline canonical: schema_validation → type_cast → null_handling → dedup → PII_masking_VN → normalize → outlier_flag → lineage_tag
  - 7-Dimension Quality Scorecard (mig 065 + `silver/quality.py`): Completeness 0.20 / Validity 0.20 / Uniqueness 0.15 / Consistency 0.15 / Timeliness 0.10 / Accuracy 0.10 / Conformity 0.10
  - Gate ≥80% weighted avg trước promote Gold
  - Silver schema fields canonical: 12 mandatory columns (lineage_bronze_id FK + silver_pipeline_version + transformations_applied JSONB + pii_masked_fields JSONB + outlier_flag + quality_dimensions JSONB + partition_key generated + RLS K-1)

- **N4 ship `fc43181`** — 19 UAT scripts (+1606 lines):
  - Priority 1 Phase 2.5: F-CLASSIFY/EXTRACT/SUMMARISE/SENTIMENT/DEDUP/COMPARE/MINERU/WORKFLOW-EXEC-CLOSEOUT (8 files)
  - Priority 2 Phase 2.6: F-WORKFLOW-EVENTS/IDEMPOTENCY-LEDGER/DLQ-CONSOLE/ONTOLOGY-GOV (4 files)
  - Priority 3 Phase 2.7: F-LINEAGE-WALK/AI-DECISION-AUDIT/POLICY-ENGINE/QUOTA-429 (4 files)
  - Priority 4: CROSS_PORTAL_FLOW + K_RULE_INVARIANTS + PERFORMANCE_NFR (3 files; PILOT_ROUND_2.md đã có)
  - Each: What landed + Test scenarios G/W/T + 4-case negative per NFRS §13.3 + K-rule invariants + Performance + Execution checklist

- **N5+N6+N7+N8 ship `8e67d9a`** — Specs catalogs extend + Governance scripts (+872 lines):
  - **N5 VALIDATION_RULES.md** §7 Extended (+123 lines): VN Phone (+84/0 prefix mig 086) · VND Amount (Integer max 1T + format 1.000.000₫ memory) · Percentage (NUMERIC(5,4) 0..1 K-9) · UUID v4 path param K-12 · Date/Timestamp ISO 8601 + ICT · Password ≥12 + 4 class bcrypt cost 12 NFR-SEC-07 · VN Tax Code/CCCD K-5 redact · File upload 100MB plan-gated + magic byte spoof guard · Currency Format memory · Cross-field dependency 5 rules · Industry vertical 8 enum
  - **N6 MESSAGE_DEFINITIONS.md** §3 BIZ-ERR catalog filled (15 codes: quota×2, plan_gate, manager/cfo_approval, consent_external_denied, data_residency_strict, workflow_status_conflict, version_immutable_K-2, edit_locked, bootstrap_done, idempotency_replay, last_manager_protection, workflow_yaml_invalid, confidence_too_low) + §4 Warning/Success/Info/Confirmation/Helper catalogs filled (8+8+6+7+8 codes)
  - **N7 CHAT_TOOL_REGISTRY_V4.md** §7 MCP JSON-RPC 2.0 mapping: per-tool 8 metadata fields + 10 NEW tools EPIC-12 PM (3) + EPIC-13 Adoption (3) + EPIC-14 NOV (4) + standalone MCP server Phase 2 packaging + 5 forbidden patterns CRITICAL + MCP test plan
  - **N8 Governance scripts** (NEW 3 scripts + 1 reference doc): `check_cr_compliance.py` (PR commit CR-#### enforce trigger paths migrations + routers; --ci mode exit 1) · `check_ba_sync.py` (Tài liệu dự án ↔ docs/ba/ drift detect + migration count + OpenAPI paths + CR ref rate; weekly Monday cron planned) · `openapi_precommit_hook.sh` (regen on routers/ stage + auto-stage api-specs/ + warn manual edit + suggest FE types regen) · `GOVERNANCE_TIGHTENING.md` (reference doc with background CR-0009/0010/0012 governance findings + 3-phase rollout P2.8→P2.9→P3 + K-rule cross-refs)

**Verification post-Round 5** (per `scripts/check_ba_sync.py` self-test):
- Migrations: 100 .sql files
- Pipeline OpenAPI: 24 paths · Orchestrator: 163 paths
- BA Sync: 0 DIFFER, 0 MISSING ✓
- CR Reference rate: 0/219 feat commits (workshop commits — expected, post-facto register CR-0009..0012 caught up via Round 4 CR Register v2.1)
- Branch ahead `main`: 250 commits, sync với origin/feat/p15-s9-d1
- Working tree clean

**4-layer alignment maintained**: code repo ↔ UX spec (3 HTML Round 3) ↔ FE Impl Spec v1.1 (Round 4) ↔ BA layer (URD v2.1 + NFRS v1.1 + CR Register v2.1 + BRD/Vision/BusinessCase/PRD/RACI Round 5) ↔ engineering action list (REVIEW_NOTES 7 nhóm + Round 5 N2-N8 ship).

**Phase 2.8 UX polish Round 3 2026-05-21** — anh's review round 3 raise 2 CRITICAL: (1) Title "72 màn · 6 portals" vs IA convention inconsistency (BIL/SH ≠ P5/P6 prefix); (2) Customer Service vertical gap (0 CS-vertical screens render workflows D.1-D.5). Em fix triệt để Option 1 per anh's BA docs alignment (BRD v4.1 + PRD v6.1 + Product Vision + Business Case + RACI v1.1 đều treat Shared+Billing là portal 5+6). **R6 rename**: SH-01..06 → P5-01..06 (P5 Shared Infrastructure cross-cutting admin-only) · BIL-01..04 → P6-01..04 (P6 Billing cross-cutting financial ops). CSS classes (s-bil→s-p6, s-sh→s-p5, portal-bil→portal-p6, portal-sh→portal-p5) + CSS vars (--bil/--bil-bg → --p6/--p6-bg, --sh/--sh-bg → --p5/--p5-bg) + sidebar order (P5 trước P6 per anh's BA order) + sub-labels rõ "cross-cutting · admin-only/financial ops". **R7 add 5 CS screens**: P2-33 CS Ticket Inbox (D.1 runtime) · P2-34 Ticket Detail+SLA Timer (D.2 runtime) · P2-35 NPS Dashboard (D.3 runtime) · P2-36 Refund Approval Queue (D.4 runtime + saga compensation) · P2-37 Churn Save Workspace (D.5 runtime + Stage 12 A/B offer test). Each screen: purpose + functions + wireframe + 5-6 states + BE endpoints + cross-link tới workflow catalog internal ref. **R8 medium**: glossary entry "Workflow Card" expanded 2-layer field model (card-level 7-field SSOT vs workflow-level Trigger/SLA tổng/Owner workflow/industry_vertical/Mode+Plan/Exec status) + render mapping (Catalog Mermaid vs Editor 7-field per card) + sample date "2026-06-01" tagged. Count totals: 16 P1 + **37 P2** (+5 CS) + 8 P3 + 6 P4 + **6 P5** + **4 P6** = **77 screens × 6 portals (P1-P6)**. PHASE_2_8_FE_IMPL_SPEC.md SH-* refs migrated to P5-*. CLAUDE.md historical SH-04 mention giữ nguyên (commit message accurate).

**Phase 2.8 BA alignment Round 4 2026-05-21** — anh review FE Impl Spec v1.0 raise 13 issues (2 CRITICAL + 3 HIGH + 5 MED + 3 LOW). Anh tự sửa hết trong `D:\Tài liệu dự án\` + bổ sung 2 BA docs companion. Em sync 4 file từ `Tài liệu dự án` vào repo `docs/`:

- **`docs/sprint/PHASE_2_8_FE_IMPL_SPEC.md` v1.0 → v1.1** (712→952 lines): cập nhật 72→77 màn + P5/P6 naming; thêm spec 5 CS screens P2-33..P2-37 đầy đủ; §Permission Claims link NFRS §5.bis; §Accessibility WCAG 2.1 AA (NFR-U-08); §Mobile Responsiveness (NFR-U-07); §Observability OpenTelemetry (NFR-O-01); STU-01 alias STUDIO_ANALYST; Phase 2.8 = sprint code clarify; URD US-ID per screen; test pyramid full (Unit Vitest + Integration Testing Library + E2E Playwright + a11y axe-core + visual regression + Lighthouse perf); P2-11 "legacy" → "standalone Phase 1 flow"; Open Qs 5 → 3 (chốt shadcn/ui + Zustand + polling); phasing 8→11 weeks (Phase A/B/C/D); +Changelog table.

- **`docs/ba/2.1_URD_User_Requirements_Document.md` v1.0 → v2.1** (146→415 lines): mọi US giờ có AC dạng **Given/When/Then** với 4 negative scenario (Happy/Validation/Permission/Dependency) bắt buộc; bổ sung persona priority MVP (P0/P1/P2); **NEW UR-CS section với US-CS-1..US-CS-5** match 5 CS workflow D.1-D.5 và 5 screen P2-33..P2-37; reference claim concept; cập nhật traceability table với CS row.

- **`docs/ba/3.2_NFRS_Non_Functional_Requirements.md` v1.0 → v1.1** (277→394 lines): **NEW §5.bis Permission Claims** formalize concept đã code-side + FE spec-side dùng nhưng chưa BA documented. 10 claim chính thức catalog với auto-grant logic (role-based + dept-based + temporary grants). **6 NFR-SEC mới** (NFR-SEC-15..20): claim check fail-closed · audit grant/revoke · temporary grant TTL enforcement · claim hide-not-deny FE · claim escalation alert · claim drift detection. 3 phase migration path (P2.8 catalog + wrapper / P2.9 P1+P5 admin migrate + grant UI / P3 customer-self-service + SCIM federated).

- **`docs/ba/4.2_Change_Request_Register.md` v1.1 → v2.1** (364→432 lines): **NEW CR-0011 CS Vertical FE** (HIGH, APPROVED 2026-05-21) — 5 screen P2-33..P2-37 + 3 claim mới (triage_cs_tickets, approve_refund, run_churn_save_action) + 5 US-CS-1..5 + 150 SP ~3 sprint. **NEW CR-0012 Permission Claims framework** (HIGH, APPROVED 2026-05-21 partial — NFRS §5.bis done) — formalize concept Phase 2.5/2.6/2.7 đã dùng code-side nhưng BA chưa catch; 31 SP còn lại Phase 2.9. Plus **Governance finding lần 2:** lesson learned "bất kỳ concept mới trong code/FE phải reflect ngược lên BA layer cùng sprint, không defer".

**Reasoning chính:** Anh đã sửa hết 13 issues em raise trong review FE Impl Spec v1.0 (cập nhật 72→77, add 5 CS screens spec, formalize permission claims, accessibility/mobile/OpenTelemetry sections, STU-01 alias, Phase clarify, URD US-ID traceback, test pyramid, "legacy" → "standalone", Open Qs reduce). Em chỉ cần sync 4 file. Branch ahead `main` ~250 commits. Bộ docs giờ 4-layer aligned: code repo (`feat/p15-s9-d1` HEAD) ↔ UX spec (3 file HTML Round 3) ↔ FE Impl Spec v1.1 ↔ BA layer (URD v2.1 + NFRS v1.1 + CR Register v2.1).

**Phase 2.8 = anh's "rõ vật thể" redesign — BE foundation + UX spec.** FE Workflow Library page (per-industry empty state + "Tạo workflow đầu tiên cho phòng Sales") đợi FE restructure resume per CLAUDE.md §2.

**2-file UX vs internal split** (anh's review 2026-05-20 EOD):
- `docs/sprint/feature-workflows.html` — **INTERNAL CATALOG** cho dev / AI agent audit. 40 workflows full với Mermaid + K-rule + executor coverage + mig refs. Đừng show cho khách.
- `docs/sprint/workflow-builder-ux.html` — **SME UX MOCKUP** cho FE team. Interactive 5-step wizard demonstrate card format chuẩn anh chốt (Owner/Input/Required docs/AI action/Branch/Output/SLA). KHÔNG render Mermaid; render card stack vertical. Là spec để FE implement React component.
- `docs/sprint/feature-screens.html` — **SCREEN INVENTORY** (72 màn). Mỗi màn priority có functions + layout wireframe + states (empty/loading/error/permission/CTA). Anh chấm 8.5/10 coverage, 6/10 UX → **Phase 2.8 close: 9 màn priority redesigned + 2 màn NEW + IA section**:
  - P2-02 Onboarding (Industry-first 7-step)
  - P2-03 Dashboard (Today Queue action-first)
  - P2-04 Organization (3-view: Department Cards/Org Tree/Cross-WF)
  - P2-11 Upload (2-mode: Quick Inbox/Workflow Step + legacy Wizard)
  - P2-15 Results (workflow context header + what-changed diff + lineage walk)
  - P2-20 Insight Detail (3-tab Descriptive/Diagnostic/Prescriptive + alternatives + lineage trace + T-Cube similar past)
  - P2-26 Workflow Builder (3-mode: Simple/Advanced/Developer + Branch Inspector)
  - P2-27 Workflow Testing (2-mode: Test Run + A/B Parallel-Run 90d)
  - P2-28 Process Mining (2-mode: Discovery Insights SME / Analyst View)
  - NEW P2-31 Industry Template Library
  - NEW P2-32 Bootstrap Preview
  - **NEW Navigation IA section** — Business IA (Workspace / Workflows / Data / Insights / Reports / OKR / Admin) vs Platform-Internal IA (Audit / Observability / DLQ / MCP / Guardrails / P1) gated qua JWT permission claim; KHÔNG render menu mục với permission denied (anti-pattern fixed).
  - 8 state đầy đủ mỗi màn priority (empty/loading/error/permission/CTAs/drilldown).

### 14b. P2-S15 follow-up infra (post-sprint additions)

After P2-S15 ship, em added 2 cross-cutting modules on top of mig 068 catalog:

| Module | Purpose | Files |
|---|---|---|
| `reasoning/trace_distiller/` | T-Cube paper port (ADR-0021) | `transformer.py` + `worker.py` + `runner.py` + `prompts.py` |
| `reasoning/rag/engines/trace_recall.py` | 4th RAG engine for thinking-trace recall | one file |
| `reasoning/augment.py` | Prompt augmentation hook for AI nodes (mig 068) | one file |
| `org_intel/economics/{recommendations,simulation}.py` | NOV-RPT-023/024 pure compute | two files |
| `org_intel/observability/` | OBS-018/021/023 pure compute (anomaly + capacity + redaction) | three files |
| `chat/tool_necessity.py` | Knowing-doing gap heuristic gate (ADR-0023) + DPEPO-style depth/width loop guardrail on tool-call history (2026-05-21, ADR-0023 Alt 5) | one file |
| `shared/{crypto,totp}.py` | AES-256-GCM + RFC 6238 TOTP | two files |

### 14c. P2.5 MinerU + AI node catalog map (2026-05-18 → 19)

9 new modules behind catalog rows in mig 085-087. All read_only or pure per K-17 — caller persists results.

| Module | Catalog mig | Side-effect | What |
|---|---|---|---|
| `data-pipeline/data_plane/silver/blocks.py` | — (taxonomy only) | n/a | MinerU-style Block + BlockType enum (text/title/list/table/header/footer/page_number/image_ref/caption/code/quote/equation) |
| `data-pipeline/data_plane/silver/header_footer_strip.py` | — | pure | Pattern 2 — repeating-line detection across pages |
| `data-pipeline/data_plane/silver/table_extractor.py` | — | pure | Pattern 3 — pdfplumber tables → TABLE blocks with markdown+html+rows |
| `data-pipeline/data_plane/silver/reading_order.py` | — | pure | Pattern 4 — X-histogram bimodality detection + per-column reorder; single-col pages skip (zero cost) |
| `data-pipeline/data_plane/silver/ocr_client.py` | — | external | Thin async wrapper over llm-gateway `/v1/ocr`; pre-flight gates (empty / oversize / non-image short-circuit); never raises |
| `llm-gateway/providers.py:ocr_image` + `/v1/ocr` route | — | external (Ollama Qwen2.5-VL local) | K-4 ENFORCED at schema (no consent_external on OcrRequest); vendor vision = Phase 3 + ADR; pinned by test |
| `ai-orchestrator/reasoning/document_classifier.py` | 085 | read_only | 1 LLM call → category + confidence + reasoning; OOV coerced to 'uncertain' |
| `ai-orchestrator/reasoning/structured_extractor.py` | 085 | read_only | Per-TABLE LLM call → typed rows with provenance (page + block_id); per-table failure isolated |
| `ai-orchestrator/reasoning/document_summariser.py` | 086 | read_only | 1 LLM call → summary + bullets + next-action hint + reading_time_seconds |
| `ai-orchestrator/reasoning/sentiment_analyser.py` | 086 | read_only | 5-point symmetric scale + per-aspect; "unknown" sentinel for aspects not mentioned; PII smoke alarm |
| `ai-orchestrator/reasoning/record_dedup.py` | 086 | **PURE** | Deterministic dedup w/ VN normalisers (vn_phone, vn_name strip diacritics+đ, email, lower, raw); fuzzy gated to keys-with-vn_name; conflict policies first/last/longest_non_empty or caller merge_fn |
| `ai-orchestrator/reasoning/template_comparator.py` | 087 | read_only | RAG-backed contract diff — clause extraction → BGE-M3 embed → cosine match → per-pair LLM diff → 17-keyword risk bump (VN + EN business terms) → score 0..1; LLM diff failure falls back per-pair, never aborts run |
| `ai-orchestrator/data_plane_shim.py` | — | n/a | Cross-service Block + BlockType re-export (data-pipeline owns the canonical defs; ai-orchestrator dupes for compile-independence per Phase B-2 boundary) |

**Pattern em can lift to new nodes**: per-item LLM failure ≠ abort run. ocr_client, extract_structured_data, and template_comparator all return their result envelope with a degraded entry for failing items + a warning, not a 5xx. Caller's manual queue widens; pipeline completes.

**K-4 enforcement at schema level** (em pin via test): OcrRequest has no `consent_external` / `prefer_external`. Future vendor vision adapter MUST add the field → test fails before regression lands → forces deliberate ADR review.

### 14a. ✅ P15-S10 endpoint wiring complete (2026-05-12)

Library code + tests shipped HTTP routers + tests + drift artefacts. All 5 endpoints callable now.

| Endpoint | Router | Tests |
|---|---|---|
| `POST /rag/answer` (D6) | `services/ai-orchestrator/routers/rag.py` | `tests/test_rag_endpoint.py` 6/6 |
| `POST /adoption/interventions/trigger` (D3+D4) | `routers/adoption.py` | `tests/test_adoption_endpoint.py` 5/5 |
| `POST /economics/revenue/estimate` dispatcher (D5) | extended `routers/economics.py` | `tests/test_economics_revenue_estimate.py` 5/5 |
| `POST /process-mining/connectors/gmail-outlook` (D1) | `services/data-pipeline/routers/process_mining.py` | `tests/test_process_mining_router.py` 4/8 |
| `POST /process-mining/connectors/calendar` (D2) | same | 2/8 |

Test deltas: ai-orchestrator 623 → **639**, data-pipeline 416 → **424**. OpenAPI specs regenerated (`pipeline` 19→21 paths, `orchestrator` 43→46 paths). FE TypeScript types regenerated (pipeline.d.ts 1202→1386 lines, orchestrator.d.ts 3495→3877 lines). The S9 D7 NOV ROI dashboard IS the `/economics/nov/{current,trend}` pair shipped earlier — no new endpoint needed there.

Note: connector registration endpoints return a `session_id` handle but do NOT trigger polling — that's the Temporal worker's job (gated behind `TEMPORAL_ENABLE_WORKER=true`, default false P15-S10). FE wires the "Connect Gmail / Connect Calendar" wizard against these endpoints today; live polling lights up when worker enables (P15-S11+).

(Phase 2 / 3 trong `docs/BACKLOG_V4.md`.)

---

## 15. MFA + field encryption key management

### `KAORI_MFA_KEY` — platform-wide TOTP secret-encryption master (giữ từ v2.5.0)

AES-256 master key encrypt platform admin TOTP secrets + (P2-S25 2026-05-17 add) enterprise user TOTP secrets via `services/ai-orchestrator/shared/totp.py`. Wire shape `base64(IV(12B) || GCM_ciphertext(secret(20B)))` compatible với auth-service Java `TotpService`.

Rotation procedure + operational checklist xem `docs/archive/CLAUDE_v2.5.0.md` §15.

**Vault wiring (K-18, ship 2026-05-18):** `_platform_mfa_master_key()` reads from Vault path `platform/encryption/mfa_master_key` (expects `{"key": "<base64>"}`) before falling back to `KAORI_MFA_KEY` env var. Production profile (`KAORI_PROFILE=production`) refuses env fallback — Vault must resolve or the endpoint 500s. Dev/staging keep transparent fallback with a warning log.

### Tenant field-encryption keys (P2-S25, ship 2026-05-17)

`tenant_field_keys` table (mig 074) — one row per tenant carrying `key_ref`. **2026-05-18 K-18 wiring:** three formats handled by `resolve_tenant_key`: `vault:<path>` (production — reads via `KaoriVault.read_sync` expecting `{"key":"<b64>"}`), `inline:<b64>` (dev only — refused under `KAORI_PROFILE=production`), `""` (env fallback to `KAORI_FIELD_KEY` — dev only). Rotate endpoint writes to `tenant/<id>/encryption/field_key_<timestamp>` in Vault under prod profile, returns `vault:<path>` for storage. `services/ai-orchestrator/shared/crypto.py` provides:

- `encrypt_field(plaintext, WrappedKey)` / `decrypt_field(ciphertext_b64, WrappedKey)` — AES-256-GCM per-column
- `resolve_tenant_key(tenant_id, key_ref, vault_client=)` — Vault prod / inline / env var fallback
- `generate_key_b64()` — fresh 32-byte key for onboarding
- `POST /p2/auth/field-key/rotate` — bump version (existing ciphertext stays decryptable until Phase 2 re-encrypt worker)

K-18 enforcement: production keys MUST live in Vault. Dev profile uses env var `KAORI_FIELD_KEY` or `inline:` prefix; module logs warning on dev fallback.

---

*Architecture deep-dive → `docs/strategic/SAD_SKELETON_V2.md`*
*Sprint backlog → `docs/BACKLOG_V4.md`*
*Source-of-truth docx → `D:\Kaori Document\` (gitignored)*
