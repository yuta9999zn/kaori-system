---
sidebar_position: 4
title: Workflow & Alert
description: workflows, workflow_actions junction, alert_rules — Phase 2
tags: ['workflow', 'alert', 'automation']
---

# 04 — Workflow & Alert

**Schema:** `workflow`
**Owner:** Java backend
**Phase:** Phase 2 (workflow builder Ph2, alert rules có thể Ph1 cho quota alert)

Entities cho no-code Workflow Builder (EP-F17) + Alert Rules (EP-F18).

Áp dụng: **AP-1** (workflow_actions junction), **AP-8** (trigger_type, channel_type lookup), **AP-7** (threshold NUMERIC).

---

## Entity list

| # | Entity | Type | Mutability |
|---|--------|------|-----------|
| 1 | `workflows` | aggregate | Mutable |
| 2 | `workflow_versions` | aggregate | Append-only |
| 3 | `workflow_actions` | junction (AP-1) | Append-only per version |
| 4 | `workflow_executions` | event log (PARTITIONED) | Append-only |
| 5 | `alert_rules` | aggregate | Mutable |
| 6 | `alert_notification_channels` | junction (AP-1) | Mutable |

---

### 1. workflows

**Schema:** `workflow.workflows`

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | Tenant |
| name | VARCHAR(200) | — |
| description | TEXT | — |
| trigger_type | VARCHAR(30) | MANUAL / SCHEDULE / AI_DECISION / RISK_ESCALATE (AP-8) |
| schedule_cron | VARCHAR(100) | Nếu trigger_type=SCHEDULE |
| current_version_id | UUID FK | Point tới workflow_versions active |
| status | VARCHAR(20) | DRAFT / ACTIVE / PAUSED |
| created_at, updated_at | TIMESTAMPTZ | — |

### 2. workflow_versions — Append-only

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| workflow_id | UUID FK | — |
| version_no | INTEGER | Auto-increment per workflow |
| definition_json | JSONB | Full definition snapshot |
| published_at | TIMESTAMPTZ | — |
| published_by | UUID FK | identity.enterprise_users |

**Unique:** `(workflow_id, version_no)`. Rollback = clone old version → new version_no.

### 3. workflow_actions — Junction (AP-1)

| Column | Type | Key | Description |
|--------|------|-----|-------------|
| workflow_version_id | UUID | **PK, FK** | — |
| step_order | SMALLINT | **PK** | — |
| action_code | VARCHAR(50) | — | FK → lookup.action_types (EMAIL/WEBHOOK/CRM_TAG/SLACK/SMS) |
| config_json | JSONB | — | Step-specific params |
| condition_json | JSONB | — | IF condition for execution |

**PK:** `(workflow_version_id, step_order)` — AP-1 compound.

### 4. workflow_executions — PARTITIONED

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| workflow_id | UUID FK | — |
| workflow_version_id | UUID FK | Snapshot version executed |
| enterprise_id | UUID FK | Partition key |
| trigger_source | VARCHAR(30) | MANUAL/SCHEDULE/KAFKA_EVENT |
| status | VARCHAR(20) | RUNNING/SUCCESS/FAILED/PARTIAL |
| input_payload | JSONB | — |
| output_log | JSONB | step-by-step log |
| started_at | TIMESTAMPTZ | Partition key |
| finished_at | TIMESTAMPTZ | — |
| duration_ms | INTEGER | — |
| error_message | TEXT | — |

**PARTITION:** `BY RANGE (started_at)` monthly.

### 5. alert_rules

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| name | VARCHAR(200) | — |
| metric_code | VARCHAR(50) | churn_rate_pct / quota_usage_pct / revenue_at_risk_vnd / data_quality_score |
| operator | VARCHAR(5) | `>`, `<`, `>=`, `<=`, `==` |
| threshold | NUMERIC(14,4) | **AP-7** |
| window_minutes | INTEGER | Evaluation window |
| severity | VARCHAR(20) | CRITICAL/HIGH/MEDIUM/LOW |
| is_active | BOOLEAN | — |
| last_triggered_at | TIMESTAMPTZ | Rate limit basis |

### 6. alert_notification_channels — Junction (AP-1)

| Column | Type | Key | Description |
|--------|------|-----|-------------|
| alert_rule_id | UUID | **PK, FK** | — |
| channel_code | VARCHAR(30) | **PK, FK** | FK → lookup.notification_channel_types |
| config_json | JSONB | — | channel-specific: {to_email}, {webhook_url}, ... |
| is_active | BOOLEAN | — | — |

**PK:** `(alert_rule_id, channel_code)` — AP-1.

---

## Kafka events

- Produce: `kaori.workflow.triggered.v1`, `kaori.workflow.completed.v1`
- Consume: `kaori.analysis.churn-predicted.v1`, `kaori.billing.alert.v1`, `kaori.knowledge.graph-updated.v1` (for risk_escalate)

## Notes
- Rate limit alert: 1 alert/5 phút/rule (Redis token bucket key = `alert:rule_id`)
- Workflow_actions pattern chống Jaywalking: không lưu action list as JSON array với `step_order` embedded mà dùng junction table với compound PK (AP-1)
