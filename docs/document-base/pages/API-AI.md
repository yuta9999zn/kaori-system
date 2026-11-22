---
code: API-AI
title: "API: Trợ lý AI và cửa LLM"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/AI.json
hash: sha256:e815e42f33e9de22b8363ecc334892552fb6b6b835f30423c1d7771256aeeaa0
---

# API: Trợ lý AI và cửa LLM

| Mục | Nội dung |
|---|---|
| Phân hệ | Trợ lý AI và cửa LLM (AI) |
| Tài liệu liên quan | [API](API.md) · [FDD-AI](FDD-AI.md) · [ERR-LOG](ERR-LOG.md) |

Có **23** endpoint trong 5 nhóm.

### AI Preferences

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/ai-preferences` | Get Preferences | AI Orchestrator |
| `PUT` | `/ai-preferences` | Put Preferences | AI Orchestrator |
| `DELETE` | `/ai-preferences/keys/{provider_key}` | Delete Key | AI Orchestrator |
| `POST` | `/ai-preferences/keys/{provider_key}` | Put Key | AI Orchestrator |
| `POST` | `/ai-preferences/test` | Probe | AI Orchestrator |

### Chat

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/chat/enterprise/stream` | Chat Enterprise | AI Orchestrator |
| `POST` | `/chat/platform/stream` | Chat Platform | AI Orchestrator |

### Knowledge Base

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/knowledge-base/documents` | List Documents | AI Orchestrator |
| `POST` | `/knowledge-base/documents` | Ingest Document | AI Orchestrator |
| `POST` | `/knowledge-base/search` | Search Knowledge | AI Orchestrator |

### RAG

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/rag/answer` | Answer Query | AI Orchestrator |
| `POST` | `/rag/warm` | Warm Corpus | AI Orchestrator |

### LLM Operations

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/platform/llm/api-keys` | List Tenant Keys | AI Orchestrator |
| `DELETE` | `/platform/llm/api-keys/{provider_key}` | Disable Tenant Key | AI Orchestrator |
| `POST` | `/platform/llm/api-keys/{provider_key}/new` | Add Tenant Key | AI Orchestrator |
| `GET` | `/platform/llm/catalog/providers` | List Providers | AI Orchestrator |
| `GET` | `/platform/llm/config` | List Ai Config | AI Orchestrator |
| `PATCH` | `/platform/llm/config/{config_key}` | Update Ai Config | AI Orchestrator |
| `GET` | `/platform/llm/tokens/breakdown` | Token Breakdown | AI Orchestrator |
| `GET` | `/platform/llm/versions/upgrade-test` | List Upgrade Tests | AI Orchestrator |
| `POST` | `/platform/llm/versions/upgrade-test` | Start Upgrade Test | AI Orchestrator |
| `POST` | `/platform/llm/versions/upgrade-test/{test_id}/promote` | Promote Upgrade Test | AI Orchestrator |
| `POST` | `/platform/llm/versions/upgrade-test/{test_id}/reject` | Reject Upgrade Test | AI Orchestrator |
