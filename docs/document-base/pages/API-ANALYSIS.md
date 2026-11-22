---
code: API-ANALYSIS
title: "API: Phân tích và insight"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/ANALYSIS.json
hash: sha256:cd323a669417f10c3ab2ce4d5d4b98894ded8d29a3369eb4251ae451277951de
---

# API: Phân tích và insight

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích và insight (ANALYSIS) |
| Tài liệu liên quan | [API](API.md) · [FDD-ANALYSIS](FDD-ANALYSIS.md) · [ERR-LOG](ERR-LOG.md) |

Có **33** endpoint trong 8 nhóm.

### Analytics

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/analytics/runs` | List Runs | AI Orchestrator |
| `POST` | `/analytics/runs` | Create Analysis Run | AI Orchestrator |
| `GET` | `/analytics/runs/{analysis_run_id}` | Get Run | AI Orchestrator |
| `GET` | `/analytics/templates` | List Templates | AI Orchestrator |

### Multi-tier Analysis

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/analysis/cross-workspaces` | List Cross Workspaces | AI Orchestrator |
| `GET` | `/analysis/quota/external-ai` | Get External Quota | AI Orchestrator |
| `GET` | `/analysis/runs` | List Runs | AI Orchestrator |
| `POST` | `/analysis/runs` | Create Run | AI Orchestrator |
| `GET` | `/analysis/runs/{run_id}` | Get Run | AI Orchestrator |
| `POST` | `/analysis/runs/{run_id}/approve` | Approve Run Endpoint | AI Orchestrator |
| `GET` | `/analysis/sources` | List Sources | AI Orchestrator |
| `GET` | `/analysis/templates` | List Analysis Templates | AI Orchestrator |

### Frameworks

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/frameworks` | List Runs | AI Orchestrator |
| `POST` | `/frameworks/generate` | Generate | AI Orchestrator |
| `GET` | `/frameworks/templates` | List Templates Endpoint | AI Orchestrator |
| `GET` | `/frameworks/{run_id}` | Get Run | AI Orchestrator |

### Dashboard & Insights

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/billing/summary` | Billing Summary | AI Orchestrator |
| `GET` | `/dashboard/state` | Dashboard State | AI Orchestrator |
| `GET` | `/insights/feed` | Insights Feed | AI Orchestrator |

### Dashboard widgets (NEXUS 2026-08-04)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/dashboard/widgets` | Dashboard Widgets | AI Orchestrator |

### North Star

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/customers/at-risk` | List At Risk Customers | AI Orchestrator |
| `POST` | `/customers/{customer_external_id}/action` | Upsert Customer Action | AI Orchestrator |
| `GET` | `/dashboard/north-star` | North Star Tile | AI Orchestrator |

### Maturity (GĐ1b)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/maturity/assess` | Create Assessment | AI Orchestrator |
| `GET` | `/maturity/history` | History | AI Orchestrator |
| `GET` | `/maturity/latest` | Latest | AI Orchestrator |

### Operational Economics

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/economics/cost/compute` | Compute Cost | AI Orchestrator |
| `GET` | `/economics/nov/current` | Get Current Nov | AI Orchestrator |
| `GET` | `/economics/nov/trend` | Get Nov Trend | AI Orchestrator |
| `GET` | `/economics/reports/manager-digest` | Manager Digest | AI Orchestrator |
| `GET` | `/economics/reports/manager-digest/recommendations` | Manager Digest Recommendations | AI Orchestrator |
| `POST` | `/economics/reports/manager-digest/simulate` | Manager Digest Simulate | AI Orchestrator |
| `POST` | `/economics/revenue/estimate` | Estimate Revenue | AI Orchestrator |
