---
code: API-PIPE
title: "API của Data Pipeline"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/contracts/API-PIPE.md
hash: sha256:6813a68342ab817f217b4fb2e770f8dea377b1f635021fa33dd300673a7b7bd9
---

# API của Data Pipeline

Có **28** endpoint, đọc từ đặc tả OpenAPI của service.

### Bronze — Upload

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/upload` | Upload File |
| `GET` | `/upload/{run_id}/status` | Get Upload Status |

### Canonical — Schema

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/schema` | Get Schema |
| `POST` | `/schema/confirm` | Confirm Schema |
| `GET` | `/schema/fields` | List Canonical Fields |

### Data Explorer

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/data/bronze/files` | List Bronze Files |
| `GET` | `/data/bronze/files/{file_id}/sample` | Sample Bronze File |
| `GET` | `/data/explorer` | Get Explorer Snapshot |
| `GET` | `/data/gold/customers` | List Gold Customers |
| `GET` | `/data/gold/customers/export` | Export Gold Customers |
| `GET` | `/data/lineage` | Get Lineage |
| `GET` | `/data/silver/datasets` | List Silver Datasets |
| `GET` | `/data/silver/datasets/{file_id}/export` | Export Silver Dataset |
| `GET` | `/data/silver/datasets/{file_id}/sample` | Sample Silver Dataset |

### Gold — Analysis

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/analyze` | Trigger Analysis |

### Khác

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/health` | Health |
| `GET` | `/metrics` | Metrics |

### Pipelines

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/pipelines` | List Pipelines |
| `GET` | `/pipelines/{run_id}/events` | Status Stream |
| `GET` | `/pipelines/{run_id}/lineage` | Cleaning Lineage |

### Process Mining

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/process-mining/connectors/calendar` | Register Calendar |
| `POST` | `/process-mining/connectors/generic` | Register Generic Webhook |
| `POST` | `/process-mining/connectors/gmail-outlook` | Register Gmail Outlook |
| `POST` | `/process-mining/connectors/microsoft` | Register Microsoft Sharepoint |
| `POST` | `/process-mining/connectors/slack-teams` | Register Slack Teams |

### Results

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/results/{run_id}` | Get Results |

### Silver — Cleaning

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/clean/apply` | Apply Cleaning Rules |
| `POST` | `/clean/suggestions` | Get Cleaning Suggestions |
