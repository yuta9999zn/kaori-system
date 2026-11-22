---
code: API-ORG
title: "API: Tổ chức doanh nghiệp"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/ORG.json
hash: sha256:c1a983a2aa079b06f851a087803f9c823898abb469cb995063b76c4957ca5d6c
---

# API: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) |
| Tài liệu liên quan | [API](API.md) · [FDD-ORG](FDD-ORG.md) · [ERR-LOG](ERR-LOG.md) |

Có **25** endpoint trong 4 nhóm.

### Corporate Tree

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/business-divisions` | Create Business Division | AI Orchestrator |
| `DELETE` | `/business-divisions/{division_id}` | Delete Business Division | AI Orchestrator |
| `PUT` | `/business-divisions/{division_id}` | Update Business Division | AI Orchestrator |
| `POST` | `/corporate-groups` | Create Corporate Group | AI Orchestrator |
| `DELETE` | `/corporate-groups/{group_id}` | Archive Corporate Group | AI Orchestrator |
| `GET` | `/corporate-groups/{group_id}` | Get Corporate Group | AI Orchestrator |
| `PUT` | `/corporate-groups/{group_id}` | Update Corporate Group | AI Orchestrator |
| `GET` | `/corporate-tree` | List Tree | AI Orchestrator |
| `GET` | `/corporate-tree/nested` | Get Nested Tree | AI Orchestrator |
| `GET` | `/enterprises/{enterprise_id}/org-detail` | Get Enterprise Org Detail | AI Orchestrator |
| `PUT` | `/enterprises/{enterprise_id}/parent` | Move Enterprise | AI Orchestrator |

### Industry Template

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/enterprises/{enterprise_id}/bootstrap-from-industry` | Bootstrap Enterprise From Industry | AI Orchestrator |
| `GET` | `/enterprises/{enterprise_id}/bootstrap-status` | Get Bootstrap Status | AI Orchestrator |
| `GET` | `/enterprises/{enterprise_id}/workflow-mode` | Get Workflow Mode | AI Orchestrator |
| `PATCH` | `/enterprises/{enterprise_id}/workflow-mode` | Update Workflow Mode | AI Orchestrator |
| `GET` | `/industries` | List Industries | AI Orchestrator |
| `GET` | `/industries/{industry_id}` | Get Industry Detail | AI Orchestrator |
| `GET` | `/industries/{industry_id}/departments` | List Industry Departments | AI Orchestrator |
| `GET` | `/industries/{industry_id}/workflows` | List Industry Workflows | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/customize` | Record Customization | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/versions` | List Workflow Versions | AI Orchestrator |

### Enterprise Users

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/enterprise-users/onboard-from-csv` | Onboard From Csv | AI Orchestrator |
| `PATCH` | `/enterprise-users/{user_id}/role` | Assign Role | AI Orchestrator |

### Role Templates

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/departments/{department_id}/role-template` | Resolve Role Template | AI Orchestrator |
| `GET` | `/role-templates` | List Role Templates | AI Orchestrator |
