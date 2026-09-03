---
sidebar_position: 11
title: Studio & ML Registry
description: ml_models, ml_model_versions, training_logs, studio_reports
tags: ['studio', 'ml', 'model-registry']
---

# 11 — Studio & ML Registry

**Schema:** `studio`
**Owner:** Python backend
**Phase:** Phase 1 (basic), Phase 2 (advanced)

Entities cho Studio portal (P3) + ML Model Registry (ST-F04).

Áp dụng: **AP-1** (studio_project_members junction), **AP-5** (ml_model_metrics 1:1), **AP-6** (model checksum), **AP-7** (metrics NUMERIC), **AP-8** (model_type lookup).

---

## Entity list

| # | Entity | Type | Mutability |
|---|--------|------|-----------|
| 1 | `studio_projects` | aggregate | Mutable |
| 2 | `studio_project_members` | junction (AP-1) | Mutable |
| 3 | `ml_models` | aggregate | Mutable |
| 4 | `ml_model_versions` | aggregate | Append-only (except status) |
| 5 | `ml_model_metrics` | 1:1 (AP-5) | Immutable |
| 6 | `ml_training_logs` | event log | Append-only |
| 7 | `studio_reports` | aggregate | Mutable (draft)/Immutable (sent) |
| 8 | `studio_report_deliveries` | junction | Mutable (read status) |

---

### 1. studio_projects

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | Target enterprise |
| name | VARCHAR(200) | — |
| description | TEXT | — |
| status | VARCHAR(20) | DRAFT/ACTIVE/ARCHIVED (AP-8) |
| created_by | UUID FK | FK → studio_members |
| created_at, updated_at | TIMESTAMPTZ | — |

### 2. studio_project_members — Junction (AP-1)

| Column | Type | Key | Description |
|--------|------|-----|-------------|
| project_id | UUID | **PK, FK** | — |
| studio_member_id | UUID | **PK, FK** | FK → identity.studio_members |
| role_in_project | VARCHAR(20) | — | LEAD/MEMBER/REVIEWER |
| added_at | TIMESTAMPTZ | — | — |

**PK:** `(project_id, studio_member_id)` — AP-1.

### 3. ml_models

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| project_id | UUID FK | — |
| name | VARCHAR(200) | — |
| model_type | VARCHAR(50) | CHURN_XGB / SEGMENT_KMEANS / FORECAST_PROPHET / LTV_REGRESSION (AP-8) |
| current_version_id | UUID FK | Point tới ml_model_versions |
| description | TEXT | — |
| status | VARCHAR(20) | DRAFT/ACTIVE/DEPRECATED |
| created_at, updated_at | TIMESTAMPTZ | — |

### 4. ml_model_versions

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| ml_model_id | UUID FK | — |
| version_no | INTEGER | Auto-increment |
| checksum_sha256 | CHAR(64) | **AP-6** — model artifact integrity |
| artifact_storage_url | VARCHAR(500) | S3 URL tới model file (.pkl, .onnx) |
| artifact_size_bytes | BIGINT | — |
| framework | VARCHAR(50) | SKLEARN/XGBOOST/PYTORCH/TENSORFLOW |
| framework_version | VARCHAR(30) | e.g. "1.5.0" |
| hyperparameters | JSONB | — |
| training_dataset_ref | JSONB | {silver_dataset_code, row_count, date_range} |
| state | VARCHAR(20) | DRAFT/STAGING/DEPLOYED/ARCHIVED |
| deployed_at | TIMESTAMPTZ | When state → DEPLOYED |
| trained_at | TIMESTAMPTZ | Immutable |
| trained_by | UUID FK | — |

**Unique:** `(ml_model_id, version_no)`. **State machine:** DRAFT → STAGING → DEPLOYED → ARCHIVED (1-way).

**Promote rule:** DEPLOYED version phải có accuracy ≥ current DEPLOYED + 2% (check ở application).

### 5. ml_model_metrics — 1:1 (AP-5)

Đã cover ở [08_Analysis_Prediction.md](./08_Analysis_Prediction.md) §analysis_run_metrics. Ở đây Studio có bảng riêng cho model-level metrics (evaluate lần cuối):

| Column | Type | Description |
|--------|------|-------------|
| ml_model_version_id | UUID **PK, FK** | **AP-5** PK=FK |
| accuracy | NUMERIC(5,4) | **AP-7** |
| precision_score | NUMERIC(5,4) | — |
| recall | NUMERIC(5,4) | — |
| f1_score | NUMERIC(5,4) | — |
| auc_roc | NUMERIC(5,4) | — |
| loss | NUMERIC(10,6) | Final loss |
| confusion_matrix | JSONB | — |
| feature_importance | JSONB | [{feature, importance_score}] |
| evaluation_dataset_size | INTEGER | — |
| evaluated_at | TIMESTAMPTZ | — |

### 6. ml_training_logs — Append-only

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| ml_model_version_id | UUID FK | ON DELETE CASCADE |
| epoch | INTEGER | — |
| step | INTEGER | Within epoch |
| loss | NUMERIC(10,6) | **AP-7** |
| accuracy | NUMERIC(5,4) | **AP-7** |
| val_loss | NUMERIC(10,6) | — |
| val_accuracy | NUMERIC(5,4) | — |
| learning_rate | NUMERIC(10,8) | — |
| elapsed_seconds | INTEGER | — |
| logged_at | TIMESTAMPTZ | — |

**Index:** `(ml_model_version_id, epoch, step)`.

### 7. studio_reports

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | Target enterprise |
| project_id | UUID FK | — |
| author_id | UUID FK | FK → studio_members |
| title | VARCHAR(500) | — |
| body_richtext | TEXT | HTML/MDX content |
| attachments | JSONB | [{storage_url, checksum, filename}] |
| status | VARCHAR(20) | DRAFT/SENT/REVOKED |
| sent_at | TIMESTAMPTZ | Immutable sau SENT |
| created_at, updated_at | TIMESTAMPTZ | — |

### 8. studio_report_deliveries — Junction

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| report_id | UUID FK | — |
| recipient_user_id | UUID FK | FK → identity.enterprise_users |
| read_at | TIMESTAMPTZ | — |
| delivered_at | TIMESTAMPTZ | — |

**Unique:** `(report_id, recipient_user_id)` — khá junction (hoặc dùng làm `(report_id, recipient_id)` compound PK thay cho id).

---

## Notes
- **#6 Polymorphic avoidance** — `training_dataset_ref` JSONB (not polymorphic FK), typed by Pydantic.
- **#23 Diplomatic Immunity** — Model versioning + state machine bắt buộc, không free-edit.
- **#11 Phantom Files** — Model artifacts (.pkl/.onnx) ở object storage, checksum (AP-6) integrity check khi load.
- **#4 Keyless Entry** — `studio_reports.author_id` có FK sang `identity.studio_members` với ON DELETE RESTRICT (không xóa member còn report pending).
