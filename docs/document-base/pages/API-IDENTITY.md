---
code: API-IDENTITY
title: "API: Định danh và truy cập"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/IDENTITY.json
hash: sha256:024a6ad8b5b7ea49004ca55e868a873943427558ea0d2eedc05eded988faf506
---

# API: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) |
| Tài liệu liên quan | [API](API.md) · [FDD-IDENTITY](FDD-IDENTITY.md) · [ERR-LOG](ERR-LOG.md) |

Có **11** endpoint trong 2 nhóm.

### SSO

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/p2/auth/sso/exchange-info` | Sso Exchange Info | AI Orchestrator |
| `GET` | `/p2/auth/sso/{provider}/callback` | Sso Callback | AI Orchestrator |
| `GET` | `/p2/auth/sso/{provider}/start` | Sso Start | AI Orchestrator |

### Auth Security

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/p2/auth/field-key/reencrypt` | Trigger Reencrypt | AI Orchestrator |
| `GET` | `/p2/auth/field-key/reencrypt/status` | Get Reencrypt Status | AI Orchestrator |
| `POST` | `/p2/auth/field-key/rotate` | Rotate Field Key | AI Orchestrator |
| `GET` | `/p2/auth/field-key/status` | Field Key Status | AI Orchestrator |
| `DELETE` | `/p2/auth/mfa` | Disable Mfa | AI Orchestrator |
| `POST` | `/p2/auth/mfa/enroll` | Enroll Mfa | AI Orchestrator |
| `GET` | `/p2/auth/mfa/status` | Get Mfa Status | AI Orchestrator |
| `POST` | `/p2/auth/mfa/verify` | Verify Mfa | AI Orchestrator |
