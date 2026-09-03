---
sidebar_position: 5
title: Audit Log
description: audit_logs PARTITIONED immutable — Phase 1 MVP
tags: ['audit', 'compliance', 'immutable']
---

# 05 — Audit Log

**Schema:** `audit`
**Owner:** Java backend
**Phase 1 MVP:** ★ Priority 0

Entities cho append-only audit trail. Mọi hành động quan trọng (login, billing, key generation, role change, override) đều có record ở đây.

Áp dụng: PARTITION BY RANGE monthly, immutable (REVOKE UPDATE/DELETE), **AP-12** GIN trigram cho full-text search.

---

## Entity list

| # | Entity | Type | Mutability | Retention |
|---|--------|------|-----------|-----------|
| 1 | `audit_logs` | event log (PARTITIONED) | Immutable | 2 năm |
| 2 | `decision_event_overrides` | append-only | Immutable | ∞ |

---

### 1. audit_logs

**Schema:** `audit.audit_logs`
**Purpose:** Log mọi hành động quan trọng cross-service. Queryable cho compliance + troubleshoot.
**Antipatterns áp dụng:** PARTITION BY RANGE, immutable, **AP-12** (GIN trigram search)

#### Columns

| Column | Type | Null | Key | Default | Description |
|--------|------|------|-----|---------|-------------|
| id | UUID | NO | PK | gen_random_uuid() | UUID v7 |
| enterprise_id | UUID | YES | — | — | NULL nếu platform-level action |
| actor_type | VARCHAR(20) | NO | — | — | PLATFORM_ADMIN/ENTERPRISE_USER/STUDIO_MEMBER/PERSONAL_USER/SYSTEM |
| actor_id | UUID | YES | — | — | User hoặc NULL nếu SYSTEM |
| action_code | VARCHAR(50) | NO | — | — | USER_LOGIN/WORKSPACE_CREATED/KEY_GENERATED/SUBSCRIPTION_CHANGED/... |
| resource_type | VARCHAR(50) | YES | — | — | Entity affected |
| resource_id | UUID | YES | — | — | Target ID |
| ip_address | INET | YES | — | — | — |
| user_agent | VARCHAR(500) | YES | — | — | — |
| trace_id | CHAR(32) | YES | — | — | W3C Trace Context |
| details | JSONB | YES | — | '{}' | {before, after, context} — DIFF of change |
| result | VARCHAR(20) | NO | — | 'SUCCESS' | SUCCESS/FAILED |
| error_message | TEXT | YES | — | — | — |
| occurred_at | TIMESTAMPTZ | NO | — | now() | Partition key |

**PARTITION:** `BY RANGE (occurred_at)` monthly — `audit_logs_2026_04`, ...

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_audit_ent_ts | BTREE | enterprise_id, occurred_at DESC | Tenant-scoped audit query |
| idx_audit_actor_ts | BTREE | actor_id, occurred_at DESC | Per-user audit |
| idx_audit_action_ts | BTREE | action_code, occurred_at DESC | Filter by action |
| idx_audit_resource | BTREE | resource_type, resource_id | History per resource |
| idx_audit_trace | BTREE | trace_id | Distributed tracing correlation |
| idx_audit_details_trgm | GIN | details jsonb_path_ops | **AP-12** search by any field |

#### Constraint
- REVOKE UPDATE, DELETE ON audit.audit_logs FROM kaori_java_app, kaori_python_app
- Chỉ DBA role có quyền DROP partition sau 2 năm retention
- `details JSONB` chứa `{before: {...}, after: {...}}` — diff hợp lý cho change tracking
- **KHÔNG log PII plaintext** vào `details`: password, private key, credit card, JWT

#### Action codes (seed data ở lookup.action_codes)

| Category | Codes |
|----------|-------|
| Auth | USER_LOGIN, USER_LOGIN_FAILED, USER_LOGOUT, PASSWORD_CHANGED, MFA_ENABLED, MFA_DISABLED |
| Identity | USER_CREATED, USER_DEACTIVATED, ROLE_GRANTED, ROLE_REVOKED, USER_INVITED |
| Platform | WORKSPACE_CREATED, WORKSPACE_DEACTIVATED, KEY_GENERATED, KEY_REVOKED, KEY_USED |
| Billing | SUBSCRIPTION_CHANGED, INVOICE_ISSUED, INVOICE_PAID, OVERAGE_TRIGGERED, ROI_BONUS_COMPUTED |
| Workflow | WORKFLOW_PUBLISHED, WORKFLOW_EXECUTED, ALERT_FIRED |
| Data | PIPELINE_RUN, DECISION_OVERRIDDEN, SCHEMA_CHANGED, CHURN_ACTIONED |
| MCP | MCP_TOOL_CALLED, MCP_ACCESS_DENIED |

---

### 2. decision_event_overrides

**Schema:** `audit.decision_event_overrides`
**Purpose:** Khi user override 1 AI decision, tạo record mới ở đây (KHÔNG sửa decision gốc). Decision gốc immutable.
**Antipatterns áp dụng:** Immutable append-only (Karwin #23 Diplomatic Immunity — schema migration versioned)

#### Columns

| Column | Type | Null | Key | Description |
|--------|------|------|-----|-------------|
| id | UUID | NO | PK | — |
| original_decision_id | UUID | NO | FK | Reference tới decision gốc |
| enterprise_id | UUID | NO | FK | Tenant |
| overridden_by | UUID | NO | FK | FK → identity.enterprise_users |
| override_reason | TEXT | NO | — | Lý do bắt buộc |
| override_value | JSONB | NO | — | New value overriding original |
| feedback_to_retrain | BOOLEAN | NO | — | True = gửi tới ML retrain queue |
| created_at | TIMESTAMPTZ | NO | — | — |

#### Indexes
- idx_overrides_original | BTREE | original_decision_id
- idx_overrides_ent_ts | BTREE | enterprise_id, created_at DESC

#### Business rules
- Immutable: REVOKE UPDATE, DELETE (trừ DBA cleanup post-retention)
- 1 decision có thể có nhiều override (lịch sử override chain) — latest = current effective value

---

## Kafka events

- Consume: ALL `kaori.*` events to audit log (catch-all consumer)
- Không produce — đây là terminal sink

## Notes về SQL Antipattern book

- **#8 Metadata Tribbles fix** — PARTITION BY RANGE monthly, 1 logical table. Query chỉ hit partition phù hợp.
- **#16 Poor Man's Search fix** — GIN trigram cho JSONB `details` (AP-12). Query "tìm audit liên quan 'customer_123'" dùng `@@` operator.
- **#17 Spaghetti Query fix** — Audit query phức tạp (cross-resource lineage) chia thành nhiều CTE + materialized view, không 1 query 500 lines.
- **#22 See No Evil** — `result = 'FAILED'` + `error_message` NOT NULL → bắt buộc log lỗi đầy đủ, không silent fail.
- **#19 Readable Passwords** — KHÔNG BAO GIỜ log password hash vào `details`. Policy review bắt buộc khi audit new action.
