---
sidebar_position: 12
title: Personal Portal
description: personal_users goals/plans/strategies, ai_suggestions, closure table tree
tags: ['personal', 'goals', 'habits']
---

# 12 — Personal Portal

**Schema:** `personal`
**Owner:** Python backend
**Phase:** Phase 1 (basic), Phase 2 (AI suggestions advanced)

Entities cho P4 Personal Portal — user cá nhân track sức khỏe, tài chính, productivity cá nhân.

Áp dụng: **AP-2 fix** (goal→plan→strategy tree with Closure Table), **AP-6** (upload checksum), **AP-7** (measured_value NUMERIC), **AP-8** (data_type lookup).

---

## Entity list

| # | Entity | Type | Mutability |
|---|--------|------|-----------|
| 1 | `personal_data_uploads` | aggregate | Mutable (soft delete) |
| 2 | `personal_goals` | aggregate | Mutable |
| 3 | `personal_plans` | aggregate | Mutable |
| 4 | `personal_strategies` | aggregate | Mutable |
| 5 | `personal_goal_tree_closure` (Phase 2) | closure table | Append-only |
| 6 | `personal_models` | aggregate | Mutable |
| 7 | `personal_statistics` (PARTITIONED) | event log | Append-only |
| 8 | `personal_performance_logs` (PARTITIONED) | event log | Append-only |
| 9 | `ai_suggestions` | event log | Mutable (status) |
| 10 | `personal_customization` | 1:1 (AP-5) | Mutable |

---

### 1. personal_data_uploads

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| user_id | UUID FK | FK → identity.personal_users — user-scoped |
| data_type | VARCHAR(30) | HEALTH/FINANCE/PRODUCTIVITY/GENERIC (AP-8) |
| file_name | VARCHAR(500) | — |
| checksum_sha256 | CHAR(64) | **AP-6** |
| file_size_bytes | INTEGER | Max 20MB |
| storage_url | VARCHAR(500) | Object storage |
| status | VARCHAR(20) | PENDING/PROCESSING/READY/ERROR |
| row_count | INTEGER | — |
| deleted_at | TIMESTAMPTZ | Soft delete, retention 30 days |
| uploaded_at | TIMESTAMPTZ | — |

### 2. personal_goals

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| user_id | UUID FK | — |
| title | VARCHAR(300) | "Đi bộ 10,000 bước/ngày" |
| target_value | NUMERIC(12,4) | **AP-7** |
| target_unit | VARCHAR(50) | "bước", "kg", "VND" |
| deadline | DATE | Optional |
| status | VARCHAR(20) | ACTIVE/COMPLETED/ARCHIVED (AP-8) |
| progress_pct | NUMERIC(5,4) | [0,1] **AP-7** — computed |
| created_at, updated_at | TIMESTAMPTZ | — |

**Constraint:** Max 10 goals ACTIVE per user (app-level).

### 3. personal_plans

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| goal_id | UUID FK | Parent goal |
| user_id | UUID FK | Denormalized for isolation |
| title | VARCHAR(300) | — |
| sort_order | SMALLINT | Within goal |
| status | VARCHAR(20) | — |
| created_at, updated_at | TIMESTAMPTZ | — |

### 4. personal_strategies

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| plan_id | UUID FK | Parent plan |
| user_id | UUID FK | — |
| title | VARCHAR(300) | — |
| description | TEXT | — |
| sort_order | SMALLINT | Within plan |
| is_completed | BOOLEAN | Checklist item |
| completed_at | TIMESTAMPTZ | — |

### 5. personal_goal_tree_closure — Closure Table (AP-2 fix)

**Purpose:** Tree goal→plan→strategy traversal hiệu quả. Thay vì adjacency list naive, dùng Closure Table (Karwin recommended pattern).

| Column | Type | Key | Description |
|--------|------|-----|-------------|
| ancestor_id | UUID | **PK** | Top-level node |
| descendant_id | UUID | **PK** | Descendant |
| depth | SMALLINT | — | 0 = self, 1 = direct child, 2 = grandchild |

**PK:** `(ancestor_id, descendant_id)`.

Query path "tìm mọi strategy của goal X":
```sql
SELECT s.* FROM personal_strategies s
JOIN personal_goal_tree_closure c ON c.descendant_id = s.id
WHERE c.ancestor_id = :goal_id;
```

### 6. personal_models

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| user_id | UUID FK | — |
| data_upload_id | UUID FK | Source data |
| name | VARCHAR(200) | — |
| model_type | VARCHAR(30) | FORECAST / CLASSIFICATION / CLUSTERING |
| config_json | JSONB | — |
| accuracy | NUMERIC(5,4) | **AP-7** |
| status | VARCHAR(20) | TRAINING/TRAINED/FAILED |
| trained_at | TIMESTAMPTZ | — |

**Quota:** 3 models max cho PERSONAL_BASIC plan.

### 7. personal_statistics — PARTITIONED

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| user_id | UUID FK | Partition key |
| stat_date | DATE | Daily stats |
| data_type | VARCHAR(30) | — |
| metric_key | VARCHAR(50) | "steps", "calories", "savings_vnd" |
| metric_value | NUMERIC(14,4) | **AP-7** |
| computed_at | TIMESTAMPTZ | — |

**PARTITION:** `BY RANGE (stat_date)` monthly.
**Unique:** `(user_id, stat_date, data_type, metric_key)`.

### 8. personal_performance_logs — PARTITIONED

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| user_id | UUID FK | Partition key |
| goal_id | UUID FK | — |
| log_date | DATE | 1 log/goal/day |
| measured_value | NUMERIC(14,4) | **AP-7** |
| note | TEXT | — |
| logged_at | TIMESTAMPTZ | Partition key |

**PARTITION:** `BY RANGE (logged_at)` monthly.
**Unique:** `(user_id, goal_id, log_date)` — 1 log/day/goal (update on conflict).

### 9. ai_suggestions

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| user_id | UUID FK | — |
| suggestion_type | VARCHAR(30) | GOAL_BOOST / HABIT / FINANCE_TIP / HEALTH_TIP |
| content_vi | TEXT | — |
| relevance_score | NUMERIC(5,4) | **AP-7** |
| status | VARCHAR(20) | UNREAD/ACCEPTED/DISMISSED/LATER (AP-8) |
| acted_at | TIMESTAMPTZ | — |
| generated_at | TIMESTAMPTZ | — |

**Sort:** `relevance_score DESC` when listing.

### 10. personal_customization — 1:1 (AP-5)

| Column | Type | Description |
|--------|------|-------------|
| user_id | UUID **PK, FK** | **AP-5** PK=FK |
| avatar_url | VARCHAR(500) | — |
| theme | VARCHAR(10) | light/dark |
| accent_color | VARCHAR(7) | Hex |
| language | VARCHAR(5) | vi-VN/en-US |
| notifications_enabled | BOOLEAN | — |
| updated_at | TIMESTAMPTZ | — |

---

## Notes

- **#2 Naive Trees fix** — Goal→Plan→Strategy dùng Closure Table. 3-level tree shallow nên adjacency list cũng ok ở Phase 1; bump lên Closure khi cần deep hierarchy (Phase 2).
- **#8 Metadata Tribbles fix** — PARTITION monthly cho statistics + performance_logs.
- **#9 Rounding Errors** — Mọi measured_value NUMERIC, KHÔNG FLOAT.
- **#11 Phantom Files** — personal_data_uploads checksum (AP-6).
- **#13 Fear of Unknown** — `is_completed=false + completed_at=NULL` consistent. Rating NULL = chưa rate.
- **#5 EAV avoidance** — personal_statistics có `metric_key` + `metric_value` — đây KHÔNG phải EAV vì chỉ store numeric per day, không phải dynamic schema. Simple time-series.
