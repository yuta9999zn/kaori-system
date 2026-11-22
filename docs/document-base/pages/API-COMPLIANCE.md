---
code: API-COMPLIANCE
title: "API: Tuân thủ và kiểm toán"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/COMPLIANCE.json
hash: sha256:5c868d9b8bc8dd1803b9ce366efc83b5b1a1350a6b1052c95360eb30f9950819
---

# API: Tuân thủ và kiểm toán

| Mục | Nội dung |
|---|---|
| Phân hệ | Tuân thủ và kiểm toán (COMPLIANCE) |
| Tài liệu liên quan | [API](API.md) · [FDD-COMPLIANCE](FDD-COMPLIANCE.md) · [ERR-LOG](ERR-LOG.md) |

Có **18** endpoint trong 3 nhóm.

### Compliance (EU AI Act, ADR-0041)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/compliance/ai-uses` | Get Latest For Workflow | AI Orchestrator |
| `POST` | `/compliance/ai-uses` | Classify Ai Use | AI Orchestrator |
| `GET` | `/compliance/ai-uses/register` | List Risk Register | AI Orchestrator |
| `POST` | `/compliance/model-cards` | Author Model Card | AI Orchestrator |
| `GET` | `/compliance/model-cards/lookup` | Latest For Model Version | AI Orchestrator |
| `GET` | `/compliance/model-cards/register` | List Model Cards | AI Orchestrator |

### Incidents (EU AI Act, ADR-0041)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/admin/incidents` | List Incidents | AI Orchestrator |
| `POST` | `/admin/incidents` | Create Incident | AI Orchestrator |
| `GET` | `/admin/incidents/summary` | Incidents Summary | AI Orchestrator |
| `PATCH` | `/admin/incidents/{incident_id}` | Update Incident | AI Orchestrator |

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
