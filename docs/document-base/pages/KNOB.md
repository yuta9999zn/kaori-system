---
code: KNOB
title: "Sổ knob cấu hình"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/contracts/KNOB.md
hash: sha256:fa3dc8f698554ad81c924d43877edaed59f75d8bff64a606433fd0fc76e7c06f
---

# Sổ knob cấu hình

Knob là tham số chỉnh được qua biến môi trường mà không sửa mã. Sổ này quét mọi lời gọi `os.getenv(...)` trong mã các service, nên một knob có mặt ở đây đúng khi nó thật sự được đọc.

Nguyên tắc: một knob chỉ nên tồn tại khi khách hàng hoặc người vận hành có thể muốn một câu trả lời khác. Ngưỡng chưa ai từng chỉnh nên là hằng số trong mã.

Có **69** knob, quét từ `os.getenv(...)` trong mã các service.

| Knob | Mặc định | Service | Nơi đọc |
|---|---|---|---|
| `ANALYSIS_RUN_STALE_MIN` | `30` | ai-orchestrator | `reasoning/legacy_analytics/watchdog.py` |
| `ANALYSIS_WATCHDOG_INTERVAL_S` | `300` | ai-orchestrator | `reasoning/legacy_analytics/watchdog.py` |
| `KAORI_ADVISOR_BOTTLENECK_MS` | `30000` | ai-orchestrator | `reasoning/workflow_advisor/detectors.py` |
| `KAORI_ADVISOR_FAILURE_RATE` | `0.3` | ai-orchestrator | `reasoning/workflow_advisor/detectors.py` |
| `KAORI_ADVISOR_MIN_RUNS_FOR_DEAD` | `3` | ai-orchestrator | `reasoning/workflow_advisor/detectors.py` |
| `KAORI_AI_PREF_TTL_S` | `60` | llm-gateway | `preferences.py` |
| `KAORI_AI_PROBE_TIMEOUT_S` | `60` | ai-orchestrator | `routers/ai_preferences.py` |
| `KAORI_BIAS_DOMINANT_SHARE` | `0.8` | data-pipeline | `data_plane/silver/bias.py` |
| `KAORI_BIAS_MIN_ROWS` | `30` | data-pipeline | `data_plane/silver/bias.py` |
| `KAORI_BOT_PROVIDER` | — | notification-service | `bot/__init__.py` |
| `KAORI_CB_FAILS` | `5` | llm-gateway | `providers.py` |
| `KAORI_CB_OPEN_S` | `60` | llm-gateway | `providers.py` |
| `KAORI_CHATTY_PATHS` | _(rỗng)_ | ai-orchestrator | `shared/kaori_sampler.py` |
| `KAORI_CLEAN_CHUNK_ROWS` | `100000` | data-pipeline | `routers/clean.py` |
| `KAORI_CLEAN_MEM_HIGH_WATER` | `0.85` | data-pipeline | `data_plane/silver/memory_guard.py` |
| `KAORI_CLEAN_MIN_CHUNK_ROWS` | `5000` | data-pipeline | `data_plane/silver/memory_guard.py` |
| `KAORI_DATE_DAYFIRST_DEFAULT` | `true` | data-pipeline | `data_plane/silver/rule_catalog.py` |
| `KAORI_DB_ACQUIRE_TIMEOUT_S` | `30` | ai-orchestrator | `shared/db.py` |
| `KAORI_DOCGEN_MAX_ROWS` | `12` | ai-orchestrator | `reasoning/document_author.py` |
| `KAORI_DOCGEN_MAX_TOKENS` | `600` | ai-orchestrator | `reasoning/document_author.py` |
| `KAORI_DOCINS_MAX_DOCS` | `200` | ai-orchestrator | `reasoning/collection_insight.py` |
| `KAORI_DOCMETA_MAX_LONG_TEXT_LEN` | `20000` | ai-orchestrator | `shared/doc_metadata.py` |
| `KAORI_DOCMETA_MAX_TEXT_LEN` | `4000` | ai-orchestrator | `shared/doc_metadata.py` |
| `KAORI_DOCSAGE_TOPK` | `5` | ai-orchestrator | `reasoning/rag/engines/docsage/corpus_select.py` |
| `KAORI_DOCSAGE_WARM_MAX` | `20` | ai-orchestrator | `reasoning/rag/engines/docsage/warm.py` |
| `KAORI_DOC_CLEAN_LLM_TIMEOUT_S` | `18` | ai-orchestrator | `routers/workflow_documents.py` |
| `KAORI_DOC_CLEAN_NULL_RATE` | `0.3` | ai-orchestrator | `reasoning/doc_cleanliness.py` |
| `KAORI_DOC_CLEAN_THRESHOLD` | `0.8` | ai-orchestrator | `reasoning/doc_cleanliness.py` |
| `KAORI_EXPORT_MAX_ROWS` | `2000000` | data-pipeline | `data_plane/export.py` |
| `KAORI_EXT_COST_PER_1K_COMPLETION` | `0.015` | llm-gateway | `external_budget.py` |
| `KAORI_EXT_COST_PER_1K_PROMPT` | `0.003` | llm-gateway | `external_budget.py` |
| `KAORI_EXT_PRICING_TTL_SECONDS` | `300` | llm-gateway | `external_budget.py` |
| `KAORI_FORCE_SAMPLE_TENANTS` | _(rỗng)_ | ai-orchestrator | `shared/kaori_sampler.py` |
| `KAORI_HIGH_VALUE_PATHS` | _(rỗng)_ | ai-orchestrator | `shared/kaori_sampler.py` |
| `KAORI_INSIGHTS_CACHE_TTL_S` | `86400` | ai-orchestrator | `routers/dashboard.py` |
| `KAORI_INSIGHTS_LLM_DEADLINE_S` | `180` | ai-orchestrator | `routers/dashboard.py` |
| `KAORI_INSIGHTS_LOCK_TTL_S` | `300` | ai-orchestrator | `routers/dashboard.py` |
| `KAORI_INTERNAL_SVC_TOKEN` | — | ai-orchestrator | `routers/sso.py` |
| `KAORI_KB_GROUND_ANALYZE` | `true` | ai-orchestrator | `reasoning/knowledge/inject.py` |
| `KAORI_KB_GROUND_TOPK` | `5` | ai-orchestrator | `reasoning/knowledge/inject.py` |
| `KAORI_KB_REINFORCE_GLOBAL` | `true` | ai-orchestrator | `reasoning/knowledge/inject.py` |
| `KAORI_LLM_RETRY_MAX_ATTEMPTS` | _(rỗng)_ | ai-orchestrator | `engine/llm_router.py` |
| `KAORI_MFA_KEY` | — | ai-orchestrator | `routers/auth_security.py` |
| `KAORI_MODEL_PROVIDER_TTL_S` | `300` | llm-gateway | `routing.py` |
| `KAORI_NARRATIVE_MAX_TOKENS` | `400` | ai-orchestrator | `engine/llm_router.py` |
| `KAORI_PLATFORM_KEYS_ALLOWED` | `true` | llm-gateway | `tenant_keys.py` |
| `KAORI_PROFILE` | `dev` | ai-orchestrator, data-pipeline, llm-gateway, notification-service | `routers/auth_security.py`<br>`shared/crypto.py`<br>`shared/kaori_vault.py` … (+5) |
| `KAORI_RAG_EMBED_TIMEOUT_S` | `120.0` | ai-orchestrator | `reasoning/rag/engines/docsage/engine.py`<br>`reasoning/rag/engines/pgvector_real.py` |
| `KAORI_RAG_INFER_TIMEOUT_S` | `180.0` | ai-orchestrator | `reasoning/rag/engines/pgvector_real.py` |
| `KAORI_RAG_NODE_TIMEOUT_S` | `300.0` | ai-orchestrator | `workflow_runtime/executors/ai.py` |
| `KAORI_SILVER_WRITE_BATCH` | `5000` | data-pipeline | `routers/clean.py` |
| `KAORI_TELEGRAM_API_BASE` | `https://api.telegram.org` | notification-service | `bot/telegram.py` |
| `KAORI_TELEGRAM_BOT_TOKEN` | _(rỗng)_ | notification-service | `bot/telegram.py`<br>`main.py` |
| `KAORI_TELEGRAM_DEFAULT_ENTERPRISE_ID` | — | notification-service | `main.py` |
| `KAORI_TELEGRAM_TIMEOUT_SECONDS` | `10` | notification-service | `bot/telegram.py` |
| `KAORI_TELEGRAM_WEBHOOK_SECRET` | _(rỗng)_ | notification-service | `bot/telegram.py`<br>`main.py` |
| `KAORI_TENANT_KEY_MISS_TTL_S` | `30` | llm-gateway | `tenant_keys.py` |
| `KAORI_TENANT_KEY_TTL_S` | `300` | llm-gateway | `tenant_keys.py` |
| `KAORI_TPLGEN_MAX_CHARS` | `7000` | ai-orchestrator | `reasoning/template_author.py` |
| `KAORI_TPLGEN_MAX_TOKENS` | `800` | ai-orchestrator | `reasoning/template_author.py` |
| `KAORI_USE_FLAT_SAMPLER` | `false` | ai-orchestrator | `shared/tracing.py` |
| `KAORI_WF_REPO_ROOT` | `Hồ sơ quy trình` | data-pipeline | `data_plane/bronze/ingestor.py` |
| `KAORI_ZALO_API_BASE` | `https://openapi.zalo.me` | notification-service | `bot/zalo.py` |
| `KAORI_ZALO_OA_ID` | _(rỗng)_ | notification-service | `bot/zalo.py` |
| `KAORI_ZALO_OA_SECRET` | _(rỗng)_ | notification-service | `bot/zalo.py` |
| `KAORI_ZALO_TIMEOUT_SECONDS` | `10` | notification-service | `bot/zalo.py` |
| `NARRATIVE_TIMEOUT_S` | `35` | ai-orchestrator | `reasoning/legacy_analytics/runner.py`<br>`reasoning/maturity/narrative.py` |
| `PIPELINE_RUN_STALE_MIN` | `60` | data-pipeline | `data_plane/silver/watchdog.py` |
| `PIPELINE_WATCHDOG_INTERVAL_S` | `300` | data-pipeline | `data_plane/silver/watchdog.py` |