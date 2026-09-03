---
sidebar_position: 5
title: Shared Infrastructure · Product & UX Design
description: Cross-portal infrastructure services — Billing Engine · Tenant Isolation · Explainability · Audit · LLM Stack · Medallion Engine · Chart Renderer · MCP Server · Payment
tags: [shared, infra, backend, llm, mcp, billing, audit, payment]
---

# 🔧 Shared Infrastructure · Product & UX Design

> **Vai trò:** Cross-portal services dùng chung cho P1/P2/P3/P4 — billing aggregation, multi-tenant isolation, explainability, audit log, LLM stack (Qwen internal + external gateway + Guardrails + Agents), Medallion engine, Chart renderer, ROI billing, MCP server. Thêm Payment & Subscription (§6) cũng cross-portal.
>
> **Phạm vi tài liệu:** 15 module (12 Shared §5 + 3 Payment §6). Mỗi module gồm 7 phần: Functional Breakdown · User Flow · UX/UI Design · Security & Authorization · Data Model · Backend Behavior · Metrics & Observability.
>
> **Format note:** Nhiều module là **backend-only** (không có UI riêng — expose qua API cho các portal consume). UX/UI section sẽ mô tả admin console tools hoặc observability dashboards khi applicable.
>
> Version: 1.0 · Ngày: 2026-04-19

---

## 🧭 Nguyên tắc xuyên suốt (áp dụng cho Shared Infra)

### Phân loại modules

| Loại | Modules | Characteristic |
|---|---|---|
| **Pure Backend** | 5.1 Billing Engine, 5.2 Isolation, 5.4 Audit, 5.7 Medallion Engine, 5.9 ROI Billing | Không có UI riêng; consumed by P1/P2; observability via Grafana |
| **Service with Admin Console** | 5.5 Internal LLM, 5.6 External AI, 5.6a Guardrails, 5.6b Agents, 5.8 Chart Renderer, 5.10 MCP Server | Admin console (P1 §1.8) cho config; runtime backend |
| **Cross-portal Flow** | 5.3 Explainability | Consumed by P2 §2.16 Decision Override; backend + inline UI widget |
| **Payment (§6)** | 6.1 Methods, 6.2 Invoice, 6.3 Subscription Lifecycle | Cross-portal UI + billing provider integration |

### Observability-first

Shared Infra modules phải có:
- **Prometheus metrics** — p50/p95/p99 latency, throughput, error rate.
- **Structured logging** — JSON logs with trace ID propagation (W3C).
- **Grafana dashboards** — per-module pre-built.
- **Alert rules** — critical errors + SLO breach.
- **Distributed tracing** — OpenTelemetry spans.

### Security-first

- Mọi service expose via internal API with mTLS.
- API key / JWT required cho external-facing endpoints.
- Audit log mọi write operation.
- KMS encrypt mọi credential at rest.

### SLA targets (production)

- Internal LLM (vLLM): p99 TTFT < 500ms; p99 end-to-end < 5s.
- External AI Gateway: p99 < 3s (provider-dependent).
- PDP (Auth): p99 < 20ms hybrid.
- Billing aggregation: cron finishes < 30 min nightly.
- Audit log write: async < 100ms.

---

## 📊 Danh sách 15 module Shared + Payment

### §5 Shared / System (12 modules)

| # | Module | Leaves | Type |
|---|---|---:|---|
| 5.1 | Unique Billing Engine | 6 | Pure Backend |
| 5.2 | Multi-tenant Isolation | 5 | Pure Backend |
| 5.3 | Explainability Layer | 5 | Service + inline UI |
| 5.4 | Audit Log | 5 | Pure Backend + Query UI |
| 5.5 | Internal LLM Infrastructure (Qwen + vLLM) | 28 | Service + Console |
| 5.6 | External AI Gateway | 17 | Service + Console |
| 5.6a | Guardrails Validation Layer | 21 | Service + Console |
| 5.6b | Agent Framework (Phase 2) | 22 | Service + Console |
| 5.7 | Medallion Data Warehouse Engine | 6 | Pure Backend |
| 5.8 | Chart Rendering Engine | 5 | Pure Backend |
| 5.9 | ROI Hybrid Billing Engine (Phase 2) | 5 | Pure Backend |
| 5.10 | Kaori MCP Server | 45 | Service + External clients |

### §6 Payment & Subscription (3 modules)

| # | Module | Leaves | Type |
|---|---|---:|---|
| 6.1 | Payment Methods | 6 | Cross-portal UI |
| 6.2 | Invoice & Billing | 6 | Cross-portal UI |
| 6.3 | Subscription Lifecycle | 6 | Cross-portal UI |

**Tổng: 15 modules · 188 leaves**

---

## 5.1 Unique Billing Engine

### 1. 🧩 Functional Breakdown

- Cron daily aggregate
- COUNT(DISTINCT customer_external_id) per month
- Lưu vào enterprise_monthly_billing
- Trigger alert khi >80% quota
- Partition by billing_month
- Chống gaming split-batch

**Dependencies:** P2 customer data from Gold, P1 1.4 Billing Monitor (display), P1 1.7 Plans (quota).

### 2. 🧭 User Flow

**Flow A — Daily aggregation (automatic)**
1. Cron 02:00 VN time runs.
2. Query distinct customer_external_id per enterprise per current month.
3. Upsert into `enterprise_monthly_billing` partition.
4. If > 80% quota → trigger alert (cross P1 1.4 + P2 2.19).

**Flow B — Gaming detection**
- Rule: detect rapid bursty customer additions (e.g., 1000+ unique customers trong 1 giờ rồi zero trong tháng) → flag for review.

**Edge cases:**
- Enterprise deactivate mid-month → pro-rated calculation.
- Customer_external_id duplicates cross enterprises (correct behavior — each enterprise has own count).
- Cron fail → retry với idempotent key.

### 3. 🖥 UX/UI Design

**Admin console — embedded trong P1 §1.4 Billing Monitor:**
- No standalone UI; results consumed by 1.4 overview cards + per-workspace drill-down.
- Admin Grafana dashboard: aggregation job status, duration, rows processed.

**States:** N/A — backend only.

### 4. 🔐 Security & Authorization

- Internal cron only; no external API.
- Audit: `BILLING_AGGREGATE_RUN` (status, duration, rows).

### 5. 🗄 Data Model

- `enterprise_monthly_billing` — partitioned by `billing_month`: `{ workspace_id, billing_month, plan_id, unique_customer_count, base_amount, overage_amount, llm_tokens_used, finalized_at, paid_at, status }`
- Gaming detection log: `billing_anomalies` — `{ id, workspace_id, detected_at, pattern, severity, reviewed }`

### 6. ⚙️ Backend Behavior

**Background jobs:**
- `daily_billing_aggregate` — 02:00 VN, compute unique_customer_count + overage.
- `quota_alert_scanner` — hourly.
- `gaming_detector` — hourly heuristic.

**Validation:** Plan exists; quota valid; no retroactive modification on finalized months.

### 7. 📊 Metrics & Observability

- `billing.aggregate_job.duration`, `success_rate`.
- `billing.unique_customer_count_total`.
- `billing.gaming_anomalies_detected_per_day` — security signal.
- **Alerts:** Aggregation fail → retry + alert ops; gaming pattern detected → alert Security.

---

## 5.2 Multi-tenant Isolation

### 1. 🧩 Functional Breakdown

- Middleware extract tenant_id từ JWT
- Inject WHERE enterprise_id = X
- Deny 403 nếu mismatch
- Audit log mọi access denied
- Row-level isolation tại API layer

**Dependencies:** All portals (P1/P2/P3/P4) — middleware chain gate.

### 2. 🧭 User Flow

**Flow A — Normal API request (success)**
1. Request comes với JWT containing tenant_id.
2. Middleware extracts claim; injects into request context.
3. Downstream queries auto-apply `WHERE enterprise_id = claim.tenant_id`.
4. Data returned scoped.

**Flow B — Cross-tenant attempt (denied)**
1. Request tries resource khác tenant.
2. Middleware checks resource.enterprise_id vs claim → mismatch → 403.
3. Audit `CROSS_TENANT_ACCESS_DENIED` với IP, user, resource.
4. Alert Security if repeated.

**Edge cases:**
- KAORI_STAFF cross-enterprise (legitimate) → bypass check with audit `KAORI_STAFF_CROSS_ACCESS`.
- Shared resources (e.g., plans catalog) → tenant_id = null, accessible to all.
- Missing JWT → 401 (unauthenticated).

### 3. 🖥 UX/UI Design

- Pure middleware — no UI.
- Denied attempts surface as 403 trong user-facing portal với generic message.
- Security dashboard in P1 monitors cross-tenant denials.

### 4. 🔐 Security & Authorization

- Fail-secure: deny if tenant_id missing or mismatched.
- Audit append-only.

### 5. 🗄 Data Model

- Uses existing tables' `enterprise_id` column.
- `cross_tenant_access_log` — `{ id, actor_id, actor_tenant, target_resource, target_tenant, ts, ip, ua }`.

### 6. ⚙️ Backend Behavior

- Java Spring filter + Python FastAPI dependency injection.
- Query builder inject WHERE clause; RLS enforcement at API (not DB for flexibility).

**Validation:** JWT signature valid; tenant_id claim present.

### 7. 📊 Metrics & Observability

- `isolation.deny_rate` — target near zero (legitimate accidents).
- `isolation.cross_tenant_attempts_per_day` — security signal.
- **Alerts:** Spike in cross-tenant attempts → Security incident.

---

## 5.3 Explainability Layer

### 1. 🧩 Functional Breakdown

- Compute SHAP values tại inference
- Translate thành top 3 factors tiếng Việt
- Business language (không số kỹ thuật)
- Lưu top_factors JSONB
- API explainability public

**Dependencies:** ML models (3.4), Internal LLM (translate to VN), P2 §2.16 Decision Override (consume).

### 2. 🧭 User Flow

**Flow A — Decision needs explanation**
1. AI decision generated (P2 2.15).
2. Explainability worker: compute SHAP values for decision.
3. Top 3 factors extracted.
4. LLM translate to VN business language (Guardrails enforce no jargon).
5. Stored in `ai_decisions.top_factors` JSONB.
6. P2 2.16 Override UI displays.

**Edge cases:**
- Linear model → SHAP trivial (coefficients direct).
- Tree ensemble → TreeExplainer.
- NN model → KernelExplainer (slower, sample).
- Translation fail → fallback to technical English with note.

### 3. 🖥 UX/UI Design

- Inline widget trong P2 §2.16 (bar chart top 3 factors + business text).
- No standalone UI.

### 4. 🔐 Security & Authorization

- API public (scope-aware) — user views own decisions' explanations.

### 5. 🗄 Data Model

- `ai_decisions.top_factors` JSONB — `[{feature, shap_value, direction, explanation_vn}]`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/explainability/decisions/:id` — return top_factors.

**Background:**
- Async explainability worker triggered on decision creation.

### 7. 📊 Metrics

- `explainability.compute_latency`, translate quality rating.

---

## 5.4 Audit Log

### 1. 🧩 Functional Breakdown

- Async write audit_logs
- Include actor_id, action, resource, timestamp, IP
- Immutable (no edit/delete)
- Partition monthly + Retention 2 năm
- Query indexed

**Dependencies:** All portals write audit events; P1/P2/P3 read for compliance.

### 2. 🧭 User Flow

**Flow A — Write audit event**
1. Any portal action (write) → emit Kafka event `audit.log`.
2. Async consumer writes vào `audit_logs` partitioned table.
3. GIN index + time index enables fast queries.

**Flow B — Query audit (compliance review)**
1. P1 Platform Admin → Audit Log tab.
2. Filter actor/action/resource/date range.
3. Export PDF cho SOC 2.

**Edge cases:**
- Kafka consumer lag > 5 min → alert.
- Storage full → rotate to cold storage (S3 Glacier); queries span active + archived.
- Query spans > retention → note "Retrieval fee may apply".

### 3. 🖥 UX/UI Design

- Query UI in P1 (cross-link 5.4 → P1 Audit tab, P2 2.0a.7, etc.).
- Grafana dashboard audit volume per source.

### 4. 🔐 Security & Authorization

- Write: any authed action.
- Read: MANAGER/Admin (scope-aware).
- Immutable — no UPDATE/DELETE allowed.

### 5. 🗄 Data Model

- `audit_logs` — partitioned monthly: `{ id, actor_id, actor_role, action, resource_type, resource_id, before jsonb, after jsonb, ip, ua, trace_id, ts }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/audit/logs?actor=&action=&from=&to=` (role-gated).

**Background:**
- Kafka consumer writer.
- Partition rotation monthly.
- Retention purge after 2 năm (archive to S3 cold).

### 7. 📊 Metrics

- `audit.write_latency_p99`, consumer lag, query latency, volume per day.

---

## 5.5 Internal LLM Infrastructure (Qwen + vLLM)

### 1. 🧩 Functional Breakdown

**Sub-module A — vLLM Deployment (5.5.1) — 9 leaves**
- Docker container vllm/vllm-openai
- GPU provisioning (L40S 48GB cho Qwen 14B AWQ)
- OpenAI-compat API endpoint
- Health check + readiness probes
- Prometheus /metrics scrape
- Tensor parallelism (Phase 2)
- Continuous batching config
- Prefix caching
- Chunked prefill

**Sub-module B — Qwen Model Variants (5.5.2) — 7 leaves**
- Qwen 2.5-3B/7B/14B/32B/72B variants (AWQ/FP8 quantized)
- Model weights integrity check (checksum AP-6)
- HuggingFace Hub download + cache volume

**Sub-module C — Inference Optimization (5.5.3) — 6 leaves**
- Quantization AWQ/GPTQ (60-80% cost reduction)
- Prefix cache cho system prompts
- Response cache Redis TTL 1h
- Structured output (xgrammar/guidance)
- Streaming output SSE
- LoRA multi-adapter (Phase 3)

**Sub-module D — Inference Logging (5.5.4) — 6 leaves**
- inference_logs PARTITIONED monthly
- Token counting + cost
- Trace ID propagation (W3C)
- Latency tracking (p50/p95/p99, TTFT)
- Cache hit rate
- Retention 90d → archive S3

**Sub-module E — Fine-tuning (Phase 3) (5.5.5) — 4 leaves**
- Collect training data từ inference_logs (opt-in)
- LoRA fine-tune pipeline
- Evaluation vs baseline (MMLU-vi, business QA)
- Staged rollout 5% traffic test

**Dependencies:** GPU cluster, S3 storage, Prometheus, Redis, HuggingFace Hub, P1 §1.8 console.

### 2. 🧭 User Flow

**Flow A — Deploy new Qwen version**
1. SUPER_ADMIN via P1 1.8 → new model config (YAML).
2. vLLM container spin up với Qwen 2.5-14B-AWQ.
3. Health check + warmup.
4. Traffic shift 10% → monitor → 100%.

**Flow B — Inference request**
1. Any portal/service calls `POST /v1/chat/completions`.
2. vLLM routes to loaded model.
3. Response streams via SSE if requested.
4. Metrics logged (tokens, latency).

**Flow C — Fine-tune run (Phase 3)**
1. Staff Admin → collect opt-in logs.
2. LoRA pipeline train.
3. Eval pass → staged rollout.

**Edge cases:**
- GPU OOM → fallback smaller model; alert ops.
- Model download fail → retry + alert.
- Fine-tune eval fail → reject deploy.

### 3. 🖥 UX/UI Design

- Admin console in P1 §1.8 Catalog tab — detailed there.
- Grafana: GPU util, TTFT histogram, cache hit rate, throughput.

### 4. 🔐 Security & Authorization

- Internal API only (no direct public).
- KMS encrypt any credentials.
- Audit `MODEL_DEPLOYED/ROLLED_BACK/FINE_TUNE_STARTED`.

### 5. 🗄 Data Model

- `llm_models` catalog (cross-link 1.8.1).
- `inference_logs` — partitioned monthly.

### 6. ⚙️ Backend Behavior

- vLLM Docker + Kubernetes orchestration.
- Redis response cache TTL 1h.
- S3 model weights + archived logs.

### 7. 📊 Metrics

- TTFT, end-to-end latency, throughput tokens/s, cache hit rate, GPU util, cost per call.
- **Alerts:** TTFT > 1s p99, GPU > 90% util sustained, model download fail.

---

## 5.6 External AI Gateway

### 1. 🧩 Functional Breakdown

**Sub-module A — Provider Integrations (5.6.1)**
- OpenAI (GPT-4o, GPT-4o-mini)
- Anthropic Claude (Haiku, Sonnet, Opus)
- Google Gemini (2-Flash, 2-Pro)
- Azure OpenAI Service
- Unified OpenAI-compatible interface (LiteLLM optional)

**Sub-module B — Fallback & Reliability (5.6.2)**
- Fallback chain primary timeout (OpenAI → Claude → Gemini)
- Circuit breaker (stop 5 phút bad provider)
- Retry exponential backoff 5 lần 1-30s
- Rate limit handling (respect provider quota)

**Sub-module C — Privacy & Data Masking (5.6.3)**
- PII detection (Guardrails DetectPII) trước external call
- Mask PII (name/email/phone/CCCD/CC) in situ
- Un-masking response khi trả user (if owner)
- Enterprise privacy toggle (INTERNAL/HYBRID/EXTERNAL)
- Per-analysis override
- Per-user force INTERNAL
- DPA tracking per provider

**Sub-module D — Cost Tracking (5.6.4)**
- Real-time cost per call (USD+VND)
- Per-enterprise budget limit
- Cost allocation report monthly
- Compare cost internal vs external ROI

**Dependencies:** P1 1.8 API keys management, 5.6a Guardrails (PII mask), 5.5 fallback target.

### 2. 🧭 User Flow

**Flow A — External AI call**
1. Service requests external AI (e.g., report generation).
2. Gateway picks provider per routing rule (enterprise default / override).
3. PII scan; mask if detected.
4. Call provider with retry/circuit breaker.
5. Response unmasks (if owner) + logs cost.

**Flow B — Provider fail → fallback**
1. OpenAI timeout.
2. Circuit breaker opens 5 min.
3. Fallback Claude.
4. If Claude also fail → Gemini.
5. All fail → fallback to internal Qwen với degraded-quality note.

**Flow C — Budget limit enforcement**
- Enterprise hits monthly budget → block + notify + allow internal only.

**Edge cases:**
- Provider API key revoked → alert + fallback.
- PII detection false positive → user override (if role allows).
- Latency spike → shorter timeout + fallback faster.

### 3. 🖥 UX/UI Design

- Admin console in P1 §1.8.2 API keys + 1.8.4 Privacy.
- Grafana: provider latency comparison, cost breakdown, circuit state.

### 4. 🔐 Security & Authorization

- Only internal services call.
- KMS encrypt API keys.
- Audit every external call (provider, user, cost).

### 5. 🗄 Data Model

- `llm_api_keys` (cross 1.8.2).
- `external_llm_calls` — log per call với provider/user/tokens/cost.
- `enterprise_privacy_config`.

### 6. ⚙️ Backend Behavior

**APIs:**
- Internal `POST /gateway/completions` abstraction.
- LiteLLM proxy optional.

**Background:**
- Circuit breaker state machine.
- Cost aggregator cron.

### 7. 📊 Metrics

- Per-provider latency, error rate, cost, fallback frequency.

---

## 5.6a Guardrails Validation Layer

### 1. 🧩 Functional Breakdown

**Sub-module A — Input Guards (5.6a.1) — 6 leaves**
- DetectPII (EMAIL/PHONE/PERSON/CCCD_VN/CC)
- PromptInjectionDetector (jailbreak)
- TopicRestriction (business context)
- ToxicLanguage threshold 0.7
- Rate limit per-user per-enterprise (Redis token bucket)
- Input length check (< context window)

**Sub-module B — Output Guards (5.6a.2) — 10 leaves**
- ValidJson schema enforcement (Pydantic)
- ValidLength (min/max chars)
- ToxicLanguage threshold 0.5
- ProfanityFree
- CompetitorCheck
- Kaori: TopFactorsMinLength (array ≥3)
- Kaori: CitationRequired (array ≥1)
- Kaori: BusinessLanguage (ban SHAP/ETL/tokens jargon)
- Kaori: NumericPrecisionCheck (probability [0,1])
- Kaori: HallucinationDetector (cross-check data)

**Sub-module C — On-fail Actions (5.6a.3) — 4 leaves**
- EXCEPTION (block)
- REASK (retry với feedback)
- FIX (auto-correct: mask PII, replace jargon)
- NOOP (log only)

**Sub-module D — Violation Logging (5.6a.4) — 4 leaves**
- guardrail_violations PARTITIONED monthly
- Dashboard patterns (top violations, fail rate)
- Alert CRITICAL violation
- Retention 180d

**Sub-module E — Custom Validators (5.6a.5) — 2 leaves**
- Implement trong app/llm_gateway/guardrails/
- Contribute lên Guardrails Hub (Phase 3)

**Dependencies:** 5.5 Internal LLM, 5.6 External Gateway (both call Guardrails layer).

### 2. 🧭 User Flow

**Flow A — Validate LLM output**
1. LLM produces response.
2. Guardrails output guards run in chain.
3. If pass → return to caller.
4. If fail → action per policy (EXCEPTION block, REASK retry, FIX correct, NOOP log).
5. Violation logged.

**Flow B — PII input masking (before external call)**
1. Request contains PII.
2. Input guard DetectPII masks.
3. Masked prompt sent external.
4. Response unmasks khi trả owner.

**Edge cases:**
- Guardrail itself fail → fail-secure block + alert.
- False positive PII → user reports via feedback.

### 3. 🖥 UX/UI Design

- Admin console dashboard in P1 1.8 cho violation patterns.
- Grafana: violation rate per type, per severity.

### 4. 🔐 Security & Authorization

- Guardrails service internal only.
- Violation logs retention 180d.

### 5. 🗄 Data Model

- `guardrail_violations` — partitioned monthly.

### 6. ⚙️ Backend Behavior

- Python Guardrails AI library + custom validators.
- Chain of responsibility pattern.

### 7. 📊 Metrics

- Pass rate per validator, false positive rate (via feedback), p99 latency.

---

## 5.6b Agent Framework (Phase 2)

### 1. 🧩 Functional Breakdown

**Sub-module A — Agent Configs (5.6b.1) — 7 leaves**
- Planner, Retriever, Analyzer, Critic, Explainer, Strategy, BA Agent.

**Sub-module B — Agent Workflows (pre-built) (5.6b.2) — 5 leaves**
- Insight Generation
- Auto DB Design
- Framework Fill (SWOT/6W/2H/Fishbone multi-step)
- Report Composition
- MCP Tool Call

**Sub-module C — Session Management (5.6b.3) — 6 leaves**
- agent_sessions tracking (RUNNING/SUCCESS/FAILED/CANCELED)
- agent_session_messages append-only
- Max iterations limit per agent (default 10)
- Memory optional per agent
- Cancel running session via API
- Total cost tracking per session

**Sub-module D — Tools Available (5.6b.4) — 7 leaves**
- fetch_gold_data
- rag_query
- run_analysis
- blast_radius
- generate_chart
- graph_traverse
- mcp_proxy

**Sub-module E — AutoGen Studio Alternative UI (Phase 3) (5.6b.5) — 3 leaves**
- Visual agent workflow builder
- Test agent responses
- Deploy custom agents

**Dependencies:** 5.5 Internal LLM, 5.6 External, 2.10 KB, 2.21 KG, 2.22 Blast Radius.

### 2. 🧭 User Flow

**Flow A — Insight Generation workflow**
1. Trigger: pipeline complete or manual.
2. Planner splits task.
3. Retriever fetches context (Gold + KB).
4. Analyzer runs analysis.
5. Explainer translates to VN business.
6. Critic validates.
7. Return insight.

**Flow B — Custom agent deploy (Phase 3)**
1. Developer via AutoGen Studio UI → drag nodes.
2. Test on sample.
3. Deploy to production.

**Edge cases:**
- Infinite loop → max iterations cap.
- Tool fail → retry or abort workflow.

### 3. 🖥 UX/UI Design

- Phase 3 AutoGen Studio visual builder (placeholder).
- Admin console: running sessions, cost per session.

### 4. 🔐 Security & Authorization

- Internal only; agents scope-aware via PDP.

### 5. 🗄 Data Model

- `agent_sessions`, `agent_session_messages` append-only.

### 6. ⚙️ Backend Behavior

- Microsoft Agent Framework (or AutoGen reference).
- Session orchestrator.

### 7. 📊 Metrics

- Session success rate, avg cost, tool usage frequency.

---

## 5.7 Medallion Data Warehouse Engine

### 1. 🧩 Functional Breakdown

- Bronze layer storage (object storage / S3-compatible)
- Silver layer storage (columnar DB)
- Gold layer storage (views + materialized views)
- Data lineage graph
- Incremental load support (Phase 2)
- Time travel (query snapshot cũ) Phase 2

**Dependencies:** P2 §2.5, P3 project datasets, P4 uploads.

### 2. 🧭 User Flow

- Backend infra — ingest events trigger load jobs.
- Incremental load (CDC) Phase 2.
- Time travel query (snapshot by date) Phase 2.

**Edge cases:** Incremental conflict → fallback full load.

### 3. 🖥 UX/UI Design

- No standalone UI — consumed via P2 §2.5.

### 4. 🔐 Security & Authorization

- Internal; enterprise_id enforced.

### 5. 🗄 Data Model

- Bronze: object storage (Parquet in S3).
- Silver: columnar DB (ClickHouse or Postgres with citus).
- Gold: Postgres views + MVs.

### 6. ⚙️ Backend Behavior

- Load workers; MV refresh scheduler; time-travel snapshot store.

### 7. 📊 Metrics

- Ingest throughput, storage per layer per enterprise, MV refresh lag.

---

## 5.8 Chart Rendering Engine

### 1. 🧩 Functional Breakdown

- Backend chart rendering (server-side cho PDF/PPT export)
- Chart spec JSON schema (chuẩn hóa)
- Theme engine (brand colors auto-apply)
- Cache chart render
- Library: Recharts / ECharts / D3 integration

**Dependencies:** P2 §2.14 Chart Library, 2.1 Branding.

### 2. 🧭 User Flow

- Portal calls render API (chart_id, data_ref, format) → engine renders → returns file.

**Edge cases:** Render timeout → fallback image.

### 3. 🖥 UX/UI Design

- Internal render worker; no UI.
- Grafana: render latency, cache hit rate.

### 4. 🔐 Security & Authorization

- Internal; scope via caller context.

### 5. 🗄 Data Model

- `chart_spec_cache` Redis với hash key = spec + data_version.

### 6. ⚙️ Backend Behavior

- Headless browser (Playwright) for PNG/PDF.
- D3 + canvas for SVG.

### 7. 📊 Metrics

- Render latency p95, cache hit rate, failure rate.

---

## 5.9 ROI Hybrid Billing Engine (Phase 2)

### 1. 🧩 Functional Breakdown

- Cron monthly aggregate
- `0.015 × SUM(revenue_at_risk WHERE is_actioned=true)`
- Cap 20M/tháng
- Chỉ áp dụng ENT MAX opt-in
- Yêu cầu ≥3 tháng data

**Dependencies:** P2 §2.11 Risks, P1 1.7 Plans tier, P1 1.4 Billing.

### 2. 🧭 User Flow

- Monthly cron computes bonus per ENT ROI enterprise.
- Cap applied; transparent breakdown in P2 §2.20 ROI Report.

**Edge cases:** < 3 months data → bonus = 0.

### 3. 🖥 UX/UI Design

- Consumed by P2 §2.20. No standalone UI.

### 4. 🔐 Security & Authorization

- Internal cron.

### 5. 🗄 Data Model

- `roi_billing_snapshots` per workspace per month.

### 6. ⚙️ Backend Behavior

- Monthly cron; formula + cap applied.

### 7. 📊 Metrics

- Bonus aggregate per month; cap-hit rate.

---

## 5.10 Kaori MCP Server

### 1. 🧩 Functional Breakdown

**Sub-module A — MCP Server Core (5.10.1) — 6 leaves**
- Implement MCP spec (JSON-RPC 2.0 over stdio/HTTP/SSE)
- Auth API key per enterprise/user
- Rate limit theo plan
- Enforce row-level isolation (tenant_id)
- Audit log mọi MCP call
- Health check + metrics endpoint

**Sub-module B — MCP Tools (5.10.2) — 11 leaves**
- `query_dataset` (Bronze/Silver/Gold)
- `get_metric` theo period
- `trace_lineage` upstream/downstream
- `semantic_search` NL
- `run_analysis` (Basic/Intermediate)
- `get_insight` (What/Why/What-to-do)
- `list_reports`
- `get_report`
- `blast_radius`
- `list_risks`
- `generate_chart`

**Sub-module C — MCP Resources (5.10.3) — 5 leaves**
- Knowledge Graph subset (role-filtered)
- Report library (markdown + metadata)
- Metric catalog (definitions + formula)
- Document KB (RAG corpus)
- Organization branding

**Sub-module D — MCP Prompts (5.10.4) — 5 leaves**
- `monthly_review`
- `risk_briefing`
- `data_health_check`
- `onboard_new_dataset`
- `explain_metric`

**Sub-module E — MCP Security & Privacy (5.10.5) — 6 leaves**
- OAuth 2.1 browser clients
- Scoped API keys (RO/RW/admin)
- PII masking trước return
- Whitelist/blacklist tool per user role
- Request signing + replay protection
- Key rotation

**Sub-module F — MCP Client Support (5.10.6) — 7 leaves**
- Claude Desktop
- Cursor IDE
- Windsurf/Antigravity
- VSCode + Copilot MCP
- Web-based MCP client (built-in Kaori portal)
- Install wizard + config generator
- Troubleshooting dashboard

**Sub-module G — MCP Analytics (5.10.7) — 4 leaves**
- Top tool calls per enterprise
- Token usage via MCP
- Alert unusual pattern (abuse)
- Latency per tool

**Dependencies:** P2 §2.21 KG, §2.22 Blast, §2.11 Risks, §2.10 Insights, §2.5 Medallion, §2.14 Charts, 5.4 Audit, OAuth provider.

### 2. 🧭 User Flow

**Flow A — Claude Desktop user query data**
1. User opens Claude Desktop với Kaori MCP configured.
2. Asks "Cho tôi xem doanh thu tháng 3 per region".
3. Claude calls MCP tool `get_metric` với context.
4. MCP server authenticates, enforces tenant isolation, fetches from Gold.
5. Returns data to Claude.
6. Claude synthesizes natural language answer.

**Flow B — Abuse detection**
- Unusual tool call pattern (100x normal) → alert + rate-limit tighter.

**Edge cases:**
- Invalid API key → 401.
- Cross-tenant attempt → 403.
- PII in response → auto-mask per config.

### 3. 🖥 UX/UI Design

**Built-in web MCP client** (`/p2/mcp/web-client` optional) — chat interface similar to Claude.
**Install wizard** — generate config JSON cho client + copy-paste instructions.
**Troubleshooting dashboard** — show recent calls + errors cho user debug.

### 4. 🔐 Security & Authorization

- OAuth 2.1 for browser clients.
- API key scoped (RO/RW/admin).
- All responses PII-filtered per enterprise config.
- Signed requests + replay protection.
- Key rotation supported.

### 5. 🗄 Data Model

- `mcp_api_keys` — scoped keys.
- `mcp_call_log` — partitioned monthly.

### 6. ⚙️ Backend Behavior

- MCP spec implementation (JSON-RPC 2.0 stdio/HTTP/SSE).
- Tool router → delegates to respective services (KG, Analysis, etc.).
- Rate limiter per key.

### 7. 📊 Metrics

- Tool call frequency, latency, error rate, token usage, abuse alerts.

---

## 6.1 Payment Methods

### 1. 🧩 Functional Breakdown

- Thêm thẻ tín dụng/ghi nợ (Visa/Master/JCB)
- Chuyển khoản ngân hàng (VietQR / MBQR)
- Ví điện tử (Momo / VNPay / ZaloPay)
- Xem phương thức hiện tại
- Xóa phương thức
- Đặt mặc định

**Dependencies:** Payment provider (Stripe / VN gateway), P2 2.19 Subscription, P4 4.0 user.

### 2. 🧭 User Flow

**Flow A — Add credit card**
1. Settings → Payment → Add card.
2. Input card (tokenized via provider — no CVV storage).
3. Verify 3D Secure if needed.
4. Card added with masked display "•••• 4242".

**Flow B — Add VietQR**
1. Add → VietQR → generate QR for one-time link.
2. User scans + authorizes bank.
3. Bank account added for future auto-debit.

**Edge cases:** Card declined → error specific; expired card → reminder 30d before.

### 3. 🖥 UX/UI Design

- Payment methods list page với add/remove/default actions.
- Card form với PCI-compliant tokenization.
- Branded for each provider.

### 4. 🔐 Security & Authorization

- Self only.
- PCI compliance — never store raw card; use provider tokens.
- KMS encrypt tokens.

### 5. 🗄 Data Model

- `payment_methods` — `{ id, user_id or enterprise_id, type, provider, token_encrypted, masked_display, is_default, created_at }`.

### 6. ⚙️ Backend Behavior

- Provider SDK integration (Stripe, Midtrans VN, Momo).
- Token storage with rotation policy.

### 7. 📊 Metrics

- Method adoption rate, add success rate.

---

## 6.2 Invoice & Billing

### 1. 🧩 Functional Breakdown

- Tự động sinh invoice PDF hàng tháng
- Gửi invoice qua email
- Xem lịch sử hóa đơn
- Thanh toán invoice
- Xuất báo cáo thuế
- Hỗ trợ xuất hóa đơn điện tử VN (Nghị định 123)

**Dependencies:** 5.1 Billing Engine, 5.9 ROI (if applicable), email service, VN e-invoice provider.

### 2. 🧭 User Flow

**Flow A — Monthly invoice generation**
1. 1st ngày mỗi tháng cron runs.
2. Per enterprise/user, compute base + overage + ROI bonus.
3. Generate PDF với branding.
4. Email to primary contact.

**Flow B — Pay invoice**
1. User opens invoice → Pay now.
2. Picks payment method.
3. Provider charges.
4. Mark paid + receipt.

**Flow C — E-invoice VN**
- Generate via VN e-invoice provider API; compliance với Nghị định 123.

**Edge cases:**
- Payment fail → retry + notify; after 7d unpaid → warning; 14d → suspend workspace.
- Tax ID missing → prompt user update trước issue.

### 3. 🖥 UX/UI Design

- Invoice list trong P2 subscription tab.
- Invoice detail với download PDF + pay button.
- VN e-invoice download separate.

### 4. 🔐 Security & Authorization

- Self / Enterprise Manager.
- Audit `INVOICE_GENERATED/SENT/PAID/REFUNDED`.

### 5. 🗄 Data Model

- `invoices` — `{ id, workspace_id or user_id, billing_month, amount_vnd, amount_usd, pdf_url, e_invoice_id, status, issued_at, paid_at, due_date }`.

### 6. ⚙️ Backend Behavior

- Cron monthly invoice generator.
- PDF renderer (headless browser + branding).
- VN e-invoice API integration.

### 7. 📊 Metrics

- Invoice generation rate, payment latency (DSO), e-invoice compliance rate.

---

## 6.3 Subscription Lifecycle

### 1. 🧩 Functional Breakdown

- Auto-renewal monthly
- Upgrade plan (1-click, data migrate)
- Downgrade plan
- Pause subscription
- Cancel subscription
- Refund process

**Dependencies:** 6.1 Payment methods, 6.2 Invoice, P1 1.7 Plans, P2 2.19.

### 2. 🧭 User Flow

**Flow A — Auto-renewal**
1. 1st ngày tháng → cron auto-charge default payment method.
2. Success → next period starts.
3. Fail → retry 3 lần trong 7d → suspend if all fail.

**Flow B — Upgrade**
1. User upgrade (1-click per P2 2.19).
2. Pro-rated invoice.
3. Plan effective immediately.

**Flow C — Downgrade**
1. Takes effect next billing cycle.
2. Confirm data loss nếu vượt new quota.

**Flow D — Cancel**
1. Confirm cancel với reason (survey).
2. Effective end of current period.
3. Data retention 30d rồi purge.

**Flow E — Refund**
1. User requests refund (within policy window).
2. Admin review + approve/reject.
3. Provider refund via original method.

**Edge cases:**
- Downgrade with data loss → warn + export before.
- Refund past policy → manual review; usually deny.

### 3. 🖥 UX/UI Design

- Subscription page trong P2 2.19 / P4 Settings.
- Cancel flow với retention offer (e.g., "Stay with 20% off").

### 4. 🔐 Security & Authorization

- Self / MANAGER.
- Refund requires Admin (Kaori ops) approval.
- Audit all lifecycle events.

### 5. 🗄 Data Model

- Reuse `workspaces.plan_id` + `personal_users.plan`.
- `subscription_lifecycle_events` — audit trail.
- `refunds` — `{ id, invoice_id, amount, reason, status, approved_by, refunded_at }`.

### 6. ⚙️ Backend Behavior

- Auto-renewal cron.
- Upgrade/downgrade transaction.
- Refund provider API call.

### 7. 📊 Metrics

- Renewal success rate, upgrade rate, churn rate, refund rate.

---

## 📊 Tóm tắt Shared Infra Module-level

- **15 modules** (12 Shared §5 + 3 Payment §6) · **~188 leaves**
- **Types:** Pure Backend (6) · Service + Console (6) · Cross-portal Flow (1) · Cross-portal UI (3)
- **Observability-first:** Prometheus + Grafana + OpenTelemetry mandatory.
- **SLA targets** defined cho critical services.
- **Compliance:** SOC 2 + GDPR erasure + VN e-invoice (Nghị định 123).

---

*Tạo bởi Business Analyst Team · 2026-04-19 · Companion: [Shared_Screens/](./Shared_Screens/README.md)*
