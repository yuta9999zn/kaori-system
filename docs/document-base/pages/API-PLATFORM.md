---
code: API-PLATFORM
title: "API: Quản trị nền tảng"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/PLATFORM.json
hash: sha256:7c41fe76aa21fa9dfed3fff3bfe98369115a7358fa03372ec25bb9ef4b931cde
---

# API: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) |
| Tài liệu liên quan | [API](API.md) · [FDD-PLATFORM](FDD-PLATFORM.md) · [ERR-LOG](ERR-LOG.md) |

Có **11** endpoint trong 1 nhóm.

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
