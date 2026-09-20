---
sidebar_position: 17
title: LLM Infrastructure (Qwen/vLLM/Agents/Guardrails)
description: Entities cho prompt catalog, inference logs, agent sessions, guardrail policies, token usage aggregation
tags: ['llm', 'qwen', 'vllm', 'agent', 'guardrails', 'rag']
---

# 17 — LLM Infrastructure

**Schema:** `llm`
**Owner:** Python backend (FastAPI)
**Phase:** Phase 1 (core), Phase 2 (agents + advanced guards), Phase 3 (fine-tune)

Entities hỗ trợ LLM stack của Kaori AI: prompt templates, inference logs, agent sessions, guardrail policies, token usage aggregation. Kết nối với kiến trúc trong [LLM_Architecture.md](../LLM_Architecture.md).

Áp dụng: **AP-1** (agent_session_messages junction), **AP-5** (prompt_metrics 1:1), **AP-6** (model checksum), **AP-7** (token NUMERIC, confidence NUMERIC), **AP-8** (provider/guard_type lookup), PARTITION monthly cho inference logs, pgvector cho prompt similarity search.

---

## Entity list

| # | Entity | Type | Mutability | Phase |
|---|--------|------|-----------|-------|
| 1 | `llm_providers` | lookup (AP-8) | Mutable | 1 |
| 2 | `llm_models` | aggregate | Mutable | 1 |
| 3 | `prompt_templates` | aggregate | Mutable | 1 |
| 4 | `prompt_template_versions` | append-only | Immutable | 1 |
| 5 | `inference_logs` | event log (PARTITIONED) | Append-only | 1 |
| 6 | `token_usage_daily` | event log (PARTITIONED) | Append-only | 1 |
| 7 | `guardrail_policies` | aggregate | Mutable | 1 |
| 8 | `guardrail_violations` | event log (PARTITIONED) | Append-only | 1 |
| 9 | `agent_configs` | aggregate | Mutable | 2 |
| 10 | `agent_sessions` | aggregate | Mutable | 2 |
| 11 | `agent_session_messages` | detail (junction via session_id + step) | Append-only | 2 |
| 12 | `prompt_ab_experiments` | aggregate | Mutable | 2 |

---

## Part A — LLM Providers & Models

### 1. llm_providers — Lookup (AP-8)

**Schema:** `llm.llm_providers`
**Purpose:** Catalog các LLM providers hỗ trợ.
**Antipatterns:** **AP-3** natural PK (`code`), **AP-8** active flag

| Column | Type | Description |
|--------|------|-------------|
| code | VARCHAR(30) **PK** | KAORI_VLLM_QWEN / OPENAI / ANTHROPIC / GEMINI / AZURE_OPENAI |
| name_vi | VARCHAR(200) | "Kaori LLM nội bộ (Qwen)" |
| provider_type | VARCHAR(20) | INTERNAL / EXTERNAL (AP-8) |
| api_base_url | VARCHAR(500) | http://vllm:8000/v1 (internal) hoặc https://api.openai.com/v1 |
| openai_compatible | BOOLEAN | true = dùng được OpenAI SDK |
| supports_tool_calling | BOOLEAN | — |
| supports_streaming | BOOLEAN | — |
| supports_json_mode | BOOLEAN | — |
| default_max_tokens | INTEGER | 4096 |
| active | BOOLEAN | **AP-8** |

**Seed data:**

| code | name_vi | provider_type | openai_compatible |
|------|---------|---------------|:-----------------:|
| KAORI_VLLM_QWEN | Kaori LLM nội bộ (Qwen) | INTERNAL | ✅ |
| OPENAI | OpenAI (ChatGPT) | EXTERNAL | ✅ |
| ANTHROPIC | Anthropic (Claude) | EXTERNAL | partial |
| GEMINI | Google Gemini | EXTERNAL | via wrapper |
| AZURE_OPENAI | Azure OpenAI | EXTERNAL | ✅ |

---

### 2. llm_models

**Schema:** `llm.llm_models`
**Purpose:** Catalog models được deploy/kết nối. Include pricing + context window.
**Antipatterns:** **AP-7** NUMERIC cho price, **AP-8** (status lookup)

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| code | VARCHAR(100) UK | "kaori-qwen-14b", "gpt-4o", "claude-sonnet-4-6" |
| provider_code | VARCHAR(30) FK | FK → llm_providers |
| model_family | VARCHAR(50) | QWEN / GPT / CLAUDE / GEMINI |
| display_name | VARCHAR(200) | "Qwen 2.5-14B Instruct" |
| version | VARCHAR(50) | "2.5", "4o", "sonnet-4-6" |
| parameters_billions | NUMERIC(6,2) | 14.00, 70.00 (NULL cho proprietary) | **AP-7** |
| context_window_tokens | INTEGER | 16384, 128000 |
| max_output_tokens | INTEGER | 8192 |
| input_price_per_1m_usd | NUMERIC(10,4) | **AP-7** |
| output_price_per_1m_usd | NUMERIC(10,4) | **AP-7** |
| input_price_per_1m_vnd | NUMERIC(14,4) | Auto-converted | **AP-7** |
| quantization | VARCHAR(20) | AWQ / GPTQ / FP8 / NONE |
| checksum_sha256 | CHAR(64) | Cho internal models (verify weights integrity) | **AP-6** |
| deployed_at | TIMESTAMPTZ | Khi vLLM serve model này |
| status | VARCHAR(20) | AVAILABLE / DEPRECATED / MAINTENANCE (AP-8) |
| supports_tool_calling | BOOLEAN | — |
| supports_rag | BOOLEAN | Model tốt cho RAG use case |
| recommended_for | JSONB | ["insight", "churn_explain", "ba_agent"] |
| created_at, updated_at | TIMESTAMPTZ | — |

**Indexes:**
- `uq_llm_models_code` UNIQUE (code)
- `idx_llm_models_provider` BTREE (provider_code, status)
- `idx_llm_models_family` BTREE (model_family, version)

**Seed data Phase 1:**

| code | provider | context | input$ | output$ | status |
|------|----------|--------:|-------:|--------:|--------|
| kaori-qwen-7b-awq | KAORI_VLLM_QWEN | 16384 | 0.05 | 0.15 | AVAILABLE |
| kaori-qwen-14b-awq | KAORI_VLLM_QWEN | 32768 | 0.08 | 0.20 | AVAILABLE |
| kaori-qwen-32b-awq | KAORI_VLLM_QWEN | 32768 | 0.15 | 0.40 | AVAILABLE (Phase 2) |
| gpt-4o-mini | OPENAI | 128000 | 0.15 | 0.60 | AVAILABLE |
| gpt-4o | OPENAI | 128000 | 2.50 | 10.00 | AVAILABLE |
| claude-haiku-4-5 | ANTHROPIC | 200000 | 0.80 | 4.00 | AVAILABLE |
| claude-sonnet-4-6 | ANTHROPIC | 200000 | 3.00 | 15.00 | AVAILABLE |
| gemini-2-flash | GEMINI | 1000000 | 0.15 | 0.60 | AVAILABLE |

---

## Part B — Prompts

### 3. prompt_templates

**Schema:** `llm.prompt_templates`
**Purpose:** Thư viện prompt templates dùng xuyên suốt Kaori. Versioned, có thể A/B test.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| code | VARCHAR(100) UK | "churn_explain_vi", "swot_filler", "ba_agent_spec" |
| category | VARCHAR(50) | INSIGHT / EXPLAIN / FRAMEWORK / BA / MCP / GUARD (AP-8) |
| name_vi | VARCHAR(200) | — |
| description | TEXT | — |
| current_version_id | UUID FK | FK → prompt_template_versions (latest active) |
| enterprise_id | UUID FK | NULL = global template, hoặc tenant-specific customization |
| tags | JSONB | ["churn", "retail", "vi"] |
| created_at, updated_at | TIMESTAMPTZ | — |

**Indexes:** UNIQUE `(code, enterprise_id)` — allow enterprise customization khi override global.

**Seed templates Phase 1:**
- `system_base_vi` — system prompt base tiếng Việt business
- `churn_explain_vi` — translate SHAP factors → business language
- `insight_what_happened_vi` — WHAT/WHY/ACTION generator
- `swot_filler` — fill SWOT cells từ data
- `rag_context_builder` — build context từ retrieved chunks
- `critic_validator` — check output có citations + schema

### 4. prompt_template_versions — Append-only

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| template_id | UUID FK | ON DELETE CASCADE |
| version_no | INTEGER | Auto-increment per template |
| system_prompt | TEXT | System message |
| user_prompt_template | TEXT | Có {variable} placeholders |
| output_schema_json | JSONB | JSON Schema cho structured output |
| input_variables | JSONB | [{name, type, required, description}] |
| recommended_model_code | VARCHAR(100) | "kaori-qwen-14b-awq" |
| temperature | NUMERIC(3,2) | 0.00–2.00 | **AP-7** |
| max_tokens | INTEGER | 2000 |
| top_p | NUMERIC(3,2) | **AP-7** |
| embedding_vector | vector(1536) | For similarity search (pgvector) |
| content_hash | CHAR(64) | SHA-256 của system + user prompt | **AP-6** |
| created_by | UUID FK | — |
| created_at | TIMESTAMPTZ | Immutable |

**Unique:** `(template_id, version_no)`.

**Indexes:**
- `idx_ptv_template` BTREE (template_id, version_no DESC)
- `idx_ptv_hash` BTREE (content_hash) — dedup duplicate prompts
- `idx_ptv_embedding` IVFFLAT (embedding_vector vector_cosine_ops) — similarity search

**Business rules:**
- Version immutable sau khi tạo
- Edit prompt = tạo version mới + update `prompt_templates.current_version_id`
- Rollback = set current_version_id về version cũ

---

## Part C — Inference Logs & Billing

### 5. inference_logs — PARTITIONED monthly

**Schema:** `llm.inference_logs`
**Purpose:** Log mọi lời gọi LLM. Append-only. Partition monthly. Core billing source.
**Antipatterns:** PARTITION BY RANGE, immutable, **AP-7** NUMERIC tokens/latency

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | Partition key (secondary) |
| user_id | UUID | Who triggered |
| trace_id | CHAR(32) | W3C distributed tracing |
| parent_span_id | CHAR(16) | Parent trace span |
| request_type | VARCHAR(30) | CHAT / COMPLETION / EMBEDDING / TOOL_CALL (AP-8) |
| caller_service | VARCHAR(50) | pipeline / analysis / insights / mcp_server |
| caller_context | JSONB | {analysis_run_id, pipeline_id, ...} |
| model_code | VARCHAR(100) FK | FK → llm_models |
| provider_code | VARCHAR(30) FK | Snapshot |
| prompt_template_id | UUID FK | NULL nếu ad-hoc prompt |
| prompt_version_no | INTEGER | Snapshot của version dùng |
| input_messages_hash | CHAR(64) | SHA-256 của messages (for cache hit detection) | **AP-6** |
| input_tokens | INTEGER | — |
| output_tokens | INTEGER | — |
| total_tokens | INTEGER | GENERATED input+output |
| cached_tokens | INTEGER | Prefix cache hit (vLLM) |
| temperature | NUMERIC(3,2) | **AP-7** |
| max_tokens | INTEGER | Request param |
| finish_reason | VARCHAR(20) | stop / length / tool_calls / content_filter |
| latency_ms | INTEGER | End-to-end |
| latency_ttft_ms | INTEGER | Time to first token (streaming) |
| cost_usd | NUMERIC(10,6) | Computed tại insert | **AP-7** |
| cost_vnd | NUMERIC(14,2) | **AP-7** |
| privacy_mode | VARCHAR(20) | INTERNAL_ONLY / EXTERNAL_ALLOWED (AP-8) |
| guardrail_applied | BOOLEAN | Input/Output guards ran |
| guardrail_input_pass | BOOLEAN | — |
| guardrail_output_pass | BOOLEAN | — |
| retry_count | SMALLINT | Số lần retry (guardrail reask) |
| agent_session_id | UUID FK | NULL nếu single-call; có nếu agent workflow |
| status | VARCHAR(20) | SUCCESS / TIMEOUT / RATE_LIMITED / GUARDRAIL_FAIL / PROVIDER_ERROR |
| error_code | VARCHAR(50) | — |
| error_message | TEXT | — |
| occurred_at | TIMESTAMPTZ | Partition key |

**PARTITION:** `BY RANGE (occurred_at)` monthly. Retention 90 ngày (older → archive S3).

**Indexes:**
- `idx_inf_ent_ts` BTREE (enterprise_id, occurred_at DESC) — tenant dashboard
- `idx_inf_model_ts` BTREE (model_code, occurred_at DESC) — per-model analytics
- `idx_inf_trace` BTREE (trace_id) — distributed tracing
- `idx_inf_agent` BTREE (agent_session_id) — agent workflow trace
- `idx_inf_status` BTREE (enterprise_id, status, occurred_at DESC) — error monitoring
- `idx_inf_hash` BTREE (input_messages_hash) — cache hit analytics

**Constraint:**
- REVOKE UPDATE, DELETE
- KHÔNG log full prompt/response plaintext (GDPR) — only hash + metadata
- Retention 90 ngày, archive S3 sau

---

### 6. token_usage_daily — Aggregated event log

**Schema:** `llm.token_usage_daily`
**Purpose:** Pre-aggregated daily token usage per (enterprise, model). Faster than query inference_logs cho billing cron.
**Antipatterns:** PARTITION BY RANGE monthly, **AP-7** NUMERIC

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| usage_date | DATE | Daily bucket |
| model_code | VARCHAR(100) FK | — |
| provider_code | VARCHAR(30) | — |
| total_requests | INTEGER | — |
| total_input_tokens | BIGINT | — |
| total_output_tokens | BIGINT | — |
| total_cached_tokens | BIGINT | — |
| total_cost_usd | NUMERIC(14,6) | **AP-7** |
| total_cost_vnd | NUMERIC(18,2) | **AP-7** |
| avg_latency_ms | INTEGER | — |
| success_count | INTEGER | — |
| error_count | INTEGER | — |
| guardrail_fail_count | INTEGER | — |
| aggregated_at | TIMESTAMPTZ | — |

**PARTITION:** `BY RANGE (usage_date)` monthly.

**Indexes:**
- UNIQUE `(enterprise_id, usage_date, model_code)` — 1 row/day/model/tenant
- `idx_tud_month` BTREE (usage_date) — cross-enterprise monthly sum

**Cross-schema feed:** `billing.enterprise_monthly_billing.llm_tokens_used` = SUM(total_input_tokens + total_output_tokens) per enterprise per month.

---

## Part D — Guardrails

### 7. guardrail_policies

**Schema:** `llm.guardrail_policies`
**Purpose:** Cấu hình Guardrails policy per enterprise. Phase 1: global defaults. Phase 2: custom per tenant.
**Antipatterns:** **AP-8** (policy_type lookup), **AP-7** (thresholds NUMERIC)

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | NULL = global default |
| code | VARCHAR(100) | "detect_pii", "toxic_language", "business_language", "citation_required" |
| policy_type | VARCHAR(30) | INPUT_GUARD / OUTPUT_GUARD (AP-8) |
| validator_code | VARCHAR(100) | Guardrails Hub validator code |
| on_fail_action | VARCHAR(20) | EXCEPTION / REASK / FIX / NOOP (AP-8) |
| threshold | NUMERIC(5,4) | Ví dụ toxic threshold 0.7 | **AP-7** |
| config_json | JSONB | Validator-specific config |
| priority | INTEGER | Evaluation order |
| is_active | BOOLEAN | Soft enable/disable |
| created_by | UUID FK | — |
| created_at, updated_at | TIMESTAMPTZ | — |

**Indexes:**
- `idx_gp_ent_type` BTREE (enterprise_id, policy_type, is_active, priority DESC)
- UNIQUE `(enterprise_id, code, policy_type)` — 1 policy/code/type/tenant

**Seed default policies (global, enterprise_id = NULL):**

| code | type | validator | on_fail | threshold |
|------|------|-----------|---------|----------:|
| detect_pii | INPUT | hub://guardrails/detect_pii | FIX | — |
| prompt_injection | INPUT | hub://guardrails/prompt_injection_detector | EXCEPTION | 0.80 |
| toxic_input | INPUT | hub://guardrails/toxic_language | EXCEPTION | 0.70 |
| valid_json_output | OUTPUT | hub://guardrails/valid_json | REASK | — |
| toxic_output | OUTPUT | hub://guardrails/toxic_language | EXCEPTION | 0.50 |
| top_factors_min3 | OUTPUT | kaori:top_factors_min_length | REASK | — |
| citation_required | OUTPUT | kaori:citation_required | REASK | — |
| business_language | OUTPUT | kaori:business_language | FIX | — |

---

### 8. guardrail_violations — PARTITIONED

**Schema:** `llm.guardrail_violations`
**Purpose:** Log mọi violation detected by Guardrails. Analyze pattern → tune policies.
**Antipatterns:** PARTITION BY RANGE monthly, immutable

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| inference_log_id | UUID FK | Link tới inference_logs |
| policy_id | UUID FK | Policy violated |
| policy_code | VARCHAR(100) | Snapshot |
| violation_type | VARCHAR(30) | PII / TOXIC / SCHEMA / JARGON / INJECTION / NO_CITATION |
| severity | VARCHAR(20) | CRITICAL / HIGH / MEDIUM / LOW |
| violated_segment | TEXT | Offending text (truncated, masked PII) |
| detection_score | NUMERIC(5,4) | Confidence của detection | **AP-7** |
| action_taken | VARCHAR(20) | BLOCKED / FIXED / REASKED / LOGGED_ONLY |
| retry_succeeded | BOOLEAN | True nếu reask pass |
| occurred_at | TIMESTAMPTZ | Partition key |

**PARTITION:** `BY RANGE (occurred_at)` monthly.

**Indexes:**
- `idx_gv_ent_ts` BTREE (enterprise_id, occurred_at DESC)
- `idx_gv_policy_ts` BTREE (policy_code, occurred_at DESC) — analytics
- `idx_gv_severity` BTREE (severity, occurred_at DESC)

**Business rules:**
- Severity CRITICAL → alert ngay (Slack/email cho Kaori ops)
- Scan violated_segment KHÔNG store full PII plaintext — mask ngay khi log
- Retention 180 ngày, archive S3

---

## Part E — Agent Framework (Phase 2)

### 9. agent_configs

**Schema:** `llm.agent_configs`
**Purpose:** Template agents (Planner, Retriever, Analyzer, Critic, Explainer, BA).

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| code | VARCHAR(50) UK | "planner_v1", "critic_v1", "explainer_vi_v2" |
| name_vi | VARCHAR(200) | — |
| role | VARCHAR(30) | PLANNER / RETRIEVER / ANALYZER / CRITIC / EXPLAINER / STRATEGIST / BA |
| default_model_code | VARCHAR(100) FK | — |
| system_prompt_template_id | UUID FK | → prompt_templates |
| tools_allowed | JSONB | ["fetch_gold_data", "rag_query", "run_analysis", ...] |
| max_iterations | SMALLINT | Reasoning loop limit |
| temperature | NUMERIC(3,2) | **AP-7** |
| memory_enabled | BOOLEAN | Remember across turns |
| is_active | BOOLEAN | — |
| created_at, updated_at | TIMESTAMPTZ | — |

### 10. agent_sessions

**Schema:** `llm.agent_sessions`
**Purpose:** 1 workflow = 1 session. Multi-agent collaboration instance.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| user_id | UUID FK | — |
| workflow_code | VARCHAR(100) | "insight_generation", "auto_db_design", "ba_spec_draft" |
| input_payload | JSONB | Initial task params |
| status | VARCHAR(20) | RUNNING / SUCCESS / FAILED / CANCELED / TIMEOUT |
| total_messages | INTEGER | — |
| total_tokens | BIGINT | Sum across all agent calls |
| total_cost_vnd | NUMERIC(14,2) | **AP-7** |
| final_output | JSONB | Result after workflow complete |
| started_at | TIMESTAMPTZ | — |
| finished_at | TIMESTAMPTZ | — |
| duration_ms | INTEGER | — |
| error_message | TEXT | — |

**Indexes:**
- `idx_as_ent_status` BTREE (enterprise_id, status, started_at DESC)
- `idx_as_workflow` BTREE (workflow_code, started_at DESC) — analytics per workflow type

### 11. agent_session_messages — Append-only

**Schema:** `llm.agent_session_messages`
**Purpose:** Từng message trong 1 agent session. Order quan trọng cho traceability.
**Antipatterns:** Natural composite PK (session_id + step_no), immutable

| Column | Type | Key | Description |
|--------|------|-----|-------------|
| session_id | UUID | **PK, FK** | — |
| step_no | INTEGER | **PK** | Monotonic order |
| from_agent_code | VARCHAR(50) | — | Which agent sent |
| to_agent_code | VARCHAR(50) | — | Recipient (NULL nếu broadcast) |
| role | VARCHAR(20) | — | system / user / assistant / tool |
| content | TEXT | — | Message body |
| content_structured | JSONB | — | Parsed structured output nếu có |
| tool_calls | JSONB | — | Function calls made |
| tool_results | JSONB | — | Results returned |
| inference_log_id | UUID FK | — | Link tới LLM call cụ thể |
| tokens_input | INTEGER | — | — |
| tokens_output | INTEGER | — | — |
| occurred_at | TIMESTAMPTZ | — | — |

**Primary Key:** `(session_id, step_no)` — AP-1 style natural composite.

---

## Part F — Experimentation

### 12. prompt_ab_experiments (Phase 2)

**Schema:** `llm.prompt_ab_experiments`
**Purpose:** A/B test 2 versions của 1 prompt template.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| template_id | UUID FK | — |
| version_a_id | UUID FK | Control |
| version_b_id | UUID FK | Treatment |
| traffic_split_b | NUMERIC(3,2) | 0.5 = 50/50 split | **AP-7** |
| enterprise_ids | JSONB | Target enterprises (NULL = global) |
| primary_metric | VARCHAR(50) | user_rating_avg / latency / cost / guardrail_fail_rate |
| status | VARCHAR(20) | DRAFT / RUNNING / CONCLUDED / ABORTED |
| started_at | TIMESTAMPTZ | — |
| concluded_at | TIMESTAMPTZ | — |
| winner_version | VARCHAR(10) | A / B / TIE |
| statistical_significance | NUMERIC(5,4) | p-value | **AP-7** |

---

## Cross-file references

- `prompt_templates.current_version_id` → `prompt_template_versions.id`
- `inference_logs.prompt_template_id` → `prompt_templates.id`
- `token_usage_daily` → feeds `billing.enterprise_monthly_billing.llm_tokens_used`
- `guardrail_violations.inference_log_id` → `inference_logs.id`
- `agent_session_messages.inference_log_id` → `inference_logs.id`
- `agent_configs.system_prompt_template_id` → `prompt_templates.id`

## Kafka events

- Produce: `kaori.llm.inference-completed.v1` (batched, 1s window)
- Produce: `kaori.llm.guardrail-violation.v1` khi severity >= HIGH
- Produce: `kaori.llm.agent-session-completed.v1`
- Consume: `kaori.authz.role-updated.v1` → invalidate per-enterprise model allowlist cache

## Notes về SQL Antipattern book

- **#1 Jaywalking fix → AP-1** — `agent_session_messages` dùng compound PK `(session_id, step_no)`, không JSON array embedded.
- **#3 ID Required fix** — `llm_providers.code` natural PK; models dùng id UUID (nhiều reference).
- **#5 EAV avoidance** — `config_json` trong guardrail_policies có schema theo validator_code, validated Pydantic, không generic EAV.
- **#6 Polymorphic Associations** — `inference_logs.caller_context` JSONB discriminator qua `caller_service`, không polymorphic FK.
- **#8 Metadata Tribbles fix** — `inference_logs`, `guardrail_violations`, `token_usage_daily` PARTITION BY RANGE monthly.
- **#9 Rounding Errors** — Cost NUMERIC(10,6) USD và (14,2) VND. Probability/threshold NUMERIC(5,4). KHÔNG FLOAT.
- **#10 31 Flavors → AP-8** — provider_code, policy_type, on_fail_action, finish_reason, status, violation_type tất cả từ lookup tables.
- **#11 Phantom Files** — Prompt content TEXT inline (≤10KB); model weights ở object storage + checksum_sha256 (AP-6).
- **#16 Poor Man's Search fix → AP-12** — prompt embedding IVFFLAT cho similarity search (nhanh hơn LIKE).
- **#19 Readable Passwords** — API keys external provider NHƯ OPENAI_API_KEY encrypted AES-GCM ở secrets manager, KHÔNG lưu bảng này.
- **#22 See No Evil** — Log đầy đủ error_code + error_message. Guardrail violations không silent fail.
- **#23 Diplomatic Immunity** — Prompt versioning bắt buộc (prompt_template_versions append-only), không edit production prompt trực tiếp.

---

## Validation Rules mới cần bổ sung (sau update)

- **HARD:** Mọi inference call phải qua Guardrails Input/Output (trừ whitelisted system prompts).
- **HARD:** Privacy mode INTERNAL_ONLY → `provider_code = 'KAORI_VLLM_QWEN'` strict enforcement.
- **HARD:** PII detect confidence >0.8 khi external → MUST mask trước khi gọi API.
- **HARD:** Token quota per enterprise: `token_usage_daily.total_input+output_tokens` SUM ≤ `enterprise_quotas.max_llm_tokens_per_month`.
- **HARD:** `inference_logs.cost_*` tính đúng theo `llm_models.input/output_price_per_1m_*`.
- **SOFT:** Warning khi 1 enterprise trigger > 10 guardrail_fail/phút (possible abuse).
- **SOFT:** Alert ops khi avg_latency_ms p99 > 5000ms cho internal LLM.

---

*Previous:* [16_Authorization.md](./16_Authorization.md) · *Architecture:* [LLM_Architecture.md](../LLM_Architecture.md)
