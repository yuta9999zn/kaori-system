---
code: API-DATA
title: "API: Dữ liệu và pipeline"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/DATA.json
hash: sha256:e073e9ae48920dbaf2abebe2929f758d6bd0c5a86e53581e1911d54f2edf38e0
---

# API: Dữ liệu và pipeline

| Mục | Nội dung |
|---|---|
| Phân hệ | Dữ liệu và pipeline (DATA) |
| Tài liệu liên quan | [API](API.md) · [FDD-DATA](FDD-DATA.md) · [ERR-LOG](ERR-LOG.md) |

Có **23** endpoint trong 8 nhóm.

### Bronze — Upload

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/upload` | Upload File | Data Pipeline |
| `GET` | `/upload/{run_id}/status` | Get Upload Status | Data Pipeline |

### Canonical — Schema

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/schema` | Get Schema | Data Pipeline |
| `POST` | `/schema/confirm` | Confirm Schema | Data Pipeline |
| `GET` | `/schema/fields` | List Canonical Fields | Data Pipeline |

### Silver — Cleaning

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/clean/apply` | Apply Cleaning Rules | Data Pipeline |
| `POST` | `/clean/suggestions` | Get Cleaning Suggestions | Data Pipeline |

### Gold — Analysis

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/analyze` | Trigger Analysis | Data Pipeline |

### Results

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/results/{run_id}` | Get Results | Data Pipeline |

### Pipelines

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/pipelines` | List Pipelines | Data Pipeline |
| `GET` | `/pipelines/{run_id}/events` | Status Stream | Data Pipeline |
| `GET` | `/pipelines/{run_id}/lineage` | Cleaning Lineage | Data Pipeline |

### Data Explorer

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/data/bronze/files` | List Bronze Files | Data Pipeline |
| `GET` | `/data/bronze/files/{file_id}/sample` | Sample Bronze File | Data Pipeline |
| `GET` | `/data/explorer` | Get Explorer Snapshot | Data Pipeline |
| `GET` | `/data/gold/customers` | List Gold Customers | Data Pipeline |
| `GET` | `/data/gold/customers/export` | Export Gold Customers | Data Pipeline |
| `GET` | `/data/lineage` | Get Lineage | Data Pipeline |
| `GET` | `/data/silver/datasets` | List Silver Datasets | Data Pipeline |
| `GET` | `/data/silver/datasets/{file_id}/export` | Export Silver Dataset | Data Pipeline |
| `GET` | `/data/silver/datasets/{file_id}/sample` | Sample Silver Dataset | Data Pipeline |

### Lineage

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/lineage/{kind}/{object_id}/downstream` | Get Downstream Lineage | AI Orchestrator |
| `GET` | `/lineage/{kind}/{object_id}/upstream` | Get Upstream Lineage | AI Orchestrator |
