---
code: API-DECISION
title: "API: Quyết định, rủi ro, chiến lược và báo cáo"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/DECISION.json
hash: sha256:d565711c9d8aa9e04244a9bc8071665729d8231ff812ea9e67f8780c7efb1832
---

# API: Quyết định, rủi ro, chiến lược và báo cáo

| Mục | Nội dung |
|---|---|
| Phân hệ | Quyết định, rủi ro, chiến lược và báo cáo (DECISION) |
| Tài liệu liên quan | [API](API.md) · [FDD-DECISION](FDD-DECISION.md) · [ERR-LOG](ERR-LOG.md) |

Có **23** endpoint trong 4 nhóm.

### Decisions

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/decisions` | List Decisions | AI Orchestrator |
| `GET` | `/decisions/export.csv` | Export Decisions Csv | AI Orchestrator |
| `GET` | `/decisions/{decision_id}` | Get Decision Detail | AI Orchestrator |
| `POST` | `/decisions/{decision_id}/action` | Upsert Decision Action | AI Orchestrator |
| `POST` | `/decisions/{decision_id}/override` | Create Override | AI Orchestrator |
| `POST` | `/decisions/{decision_id}/override/{override_id}/revoke` | Revoke Override | AI Orchestrator |

### Explainability

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/explainability/explain` | Explain Endpoint | AI Orchestrator |

### Reports

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/reports` | List Reports | AI Orchestrator |
| `POST` | `/reports/generate` | Generate | AI Orchestrator |
| `GET` | `/reports/{report_id}` | Get Report | AI Orchestrator |
| `POST` | `/reports/{report_id}/distribute` | Distribute | AI Orchestrator |
| `GET` | `/reports/{report_id}/distributions` | List Distributions | AI Orchestrator |
| `GET` | `/reports/{report_id}/export.pdf` | Export Report Pdf | AI Orchestrator |

### OKR

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/p2/strategy/okr` | List Okrs | AI Orchestrator |
| `POST` | `/p2/strategy/okr` | Create Okr | AI Orchestrator |
| `DELETE` | `/p2/strategy/okr/{okr_id}` | Delete Okr | AI Orchestrator |
| `GET` | `/p2/strategy/okr/{okr_id}` | Get Okr | AI Orchestrator |
| `PATCH` | `/p2/strategy/okr/{okr_id}` | Update Okr | AI Orchestrator |
| `POST` | `/p2/strategy/okr/{okr_id}/key-results` | Add Key Result | AI Orchestrator |
| `DELETE` | `/p2/strategy/okr/{okr_id}/key-results/{kr_id}` | Delete Key Result | AI Orchestrator |
| `PATCH` | `/p2/strategy/okr/{okr_id}/key-results/{kr_id}` | Update Key Result | AI Orchestrator |
| `POST` | `/p2/strategy/okr/{okr_id}/link-workflow` | Link Workflow | AI Orchestrator |
| `DELETE` | `/p2/strategy/okr/{okr_id}/link-workflow/{workflow_id}` | Unlink Workflow | AI Orchestrator |
