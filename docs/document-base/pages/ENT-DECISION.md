---
code: ENT-DECISION
title: "Thực thể dữ liệu: Quyết định, rủi ro, chiến lược và báo cáo"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/DECISION.json
hash: sha256:6a806aeca396b82d0994ed368f3371e35eaf3681a0d5d471dbc11941fbcfcdbc
---

# Thực thể dữ liệu: Quyết định, rủi ro, chiến lược và báo cáo

| Mục | Nội dung |
|---|---|
| Phân hệ | Quyết định, rủi ro, chiến lược và báo cáo (DECISION) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-DECISION](FDD-DECISION.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `decision_audit_log` | 14 | Có | decision_id | `enterprises`, `pipeline_runs` |
| `decision_actions` | 7 | Có | decision_id | `decision_audit_log`, `enterprise_users`, `enterprises` |
| `decision_overrides` | 11 | Có | override_id | `decision_audit_log`, `enterprises` |
| `risk_items` | 19 | Có | risk_id | `enterprise_users`, `enterprises` |
| `alert_rules` | 14 | Có | rule_id | `enterprises` |
| `alert_events` | 11 | Có | event_id | `enterprises` |
| `okr_objectives` | 10 | Có | objective_id | `enterprise_users`, `enterprises` |
| `okr_key_results` | 10 | Có | kr_id | `enterprises`, `okr_objectives` |
| `okrs` | 15 | Không | okr_id | `enterprises` |
| `key_results` | 14 | Không | kr_id | `enterprises`, `okrs` |
| `workflow_okr_links` | 7 | Không | link_id | `enterprises`, `okrs` |
| `reports` | 12 | Có | report_id | `enterprises`, `report_templates` |
| `report_templates` | 9 | Có | template_id | `enterprises` |
| `report_distributions` | 11 | Có | distribution_id | `enterprises`, `reports` |
```mermaid
erDiagram
    enterprises ||--o{ alert_events : ""
    enterprises ||--o{ alert_rules : ""
    decision_audit_log ||--o{ decision_actions : ""
    enterprise_users ||--o{ decision_actions : ""
    enterprises ||--o{ decision_actions : ""
    enterprises ||--o{ decision_audit_log : ""
    pipeline_runs ||--o{ decision_audit_log : ""
    decision_audit_log ||--o{ decision_overrides : ""
    enterprises ||--o{ decision_overrides : ""
    enterprises ||--o{ key_results : ""
    okrs ||--o{ key_results : ""
    enterprises ||--o{ okr_key_results : ""
    okr_objectives ||--o{ okr_key_results : ""
    enterprise_users ||--o{ okr_objectives : ""
    enterprises ||--o{ okr_objectives : ""
    enterprises ||--o{ okrs : ""
    enterprises ||--o{ report_distributions : ""
    reports ||--o{ report_distributions : ""
    enterprises ||--o{ report_templates : ""
    enterprises ||--o{ reports : ""
    report_templates ||--o{ reports : ""
    enterprise_users ||--o{ risk_items : ""
    enterprises ||--o{ risk_items : ""
    enterprises ||--o{ workflow_okr_links : ""
    okrs ||--o{ workflow_okr_links : ""
```
## Chi tiết từng bảng

### decision_audit_log

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `decision_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `run_id` | uuid | Có | — | → `pipeline_runs` |
| `decision_type` | character varying(50) | Không | — |  |
| `subject` | text | Không | — |  |
| `chosen_value` | text | Có | — |  |
| `confidence` | numeric(5,4) | Có | — |  |
| `method` | character varying(50) | Có | — |  |
| `alternatives` | jsonb | Có | — |  |
| `uncertainty_flags` | ARRAY | Có | — |  |
| `llm_provider` | character varying(30) | Có | — |  |
| `reasoning` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `needs_user_confirm` | boolean | Không | `false` |  |

### decision_actions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `decision_id` (PK) | uuid | Không | — | → `decision_audit_log` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `is_actioned` | boolean | Không | `false` |  |
| `actioned_at` | timestamp with time zone | Có | — |  |
| `actioned_by` | uuid | Có | — | → `enterprise_users` |
| `notes` | text | Có | — |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### decision_overrides

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `override_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `decision_id` | uuid | Không | — | → `decision_audit_log` |
| `original_chosen_value` | character varying(500) | Có | — |  |
| `override_value` | character varying(500) | Không | — |  |
| `reason` | text | Không | — |  |
| `overridden_by_user` | uuid | Có | — |  |
| `overridden_at` | timestamp with time zone | Không | `now()` |  |
| `revoked_at` | timestamp with time zone | Có | — |  |
| `revoked_by_user` | uuid | Có | — |  |
| `revoke_reason` | text | Có | — |  |

### risk_items

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `risk_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `title` | character varying(200) | Không | — |  |
| `description` | text | Có | — |  |
| `likelihood` | smallint | Không | — |  |
| `impact` | smallint | Không | — |  |
| `score` | smallint | Không | `0` |  |
| `severity` | character varying(10) | Không | `'low'::character varying` |  |
| `status` | character varying(20) | Không | `'open'::character varying` |  |
| `mitigation_plan` | text | Có | — |  |
| `mitigation_progress` | smallint | Không | `0` |  |
| `owner_user_id` | uuid | Có | — | → `enterprise_users` |
| `due_date` | date | Có | — |  |
| `source` | character varying(20) | Không | `'manual'::character varying` |  |
| `created_by_user` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `deleted_at` | timestamp with time zone | Có | — |  |
| `category` | character varying(20) | Không | `'operational'::character varying` |  |

### alert_rules

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `rule_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `name` | character varying(120) | Không | — |  |
| `description` | text | Có | — |  |
| `metric_type` | character varying(50) | Không | — |  |
| `operator` | character varying(8) | Không | — |  |
| `threshold_value` | numeric(14,4) | Không | — |  |
| `channel` | character varying(40) | Không | `'email'::character varying` |  |
| `target_email` | character varying(320) | Có | — |  |
| `cooldown_seconds` | integer | Không | `300` |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `deleted_at` | timestamp with time zone | Có | — |  |

### alert_events

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `event_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `rule_id` | uuid | Không | — |  |
| `metric_type` | character varying(50) | Không | — |  |
| `metric_value` | numeric(14,4) | Không | — |  |
| `threshold_value` | numeric(14,4) | Không | — |  |
| `operator` | character varying(8) | Không | — |  |
| `context` | jsonb | Không | `'{}'::jsonb` |  |
| `outbox_id` | uuid | Có | — |  |
| `suppressed` | boolean | Không | `false` |  |
| `fired_at` | timestamp with time zone | Không | `now()` |  |

### okr_objectives

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `objective_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `quarter` | character varying(8) | Không | — |  |
| `title` | character varying(200) | Không | — |  |
| `owner_user_id` | uuid | Có | — | → `enterprise_users` |
| `status` | character varying(12) | Không | `'on_track'::character varying` |  |
| `created_by_user` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `deleted_at` | timestamp with time zone | Có | — |  |

### okr_key_results

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `kr_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `objective_id` | uuid | Không | — | → `okr_objectives` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `title` | character varying(200) | Không | — |  |
| `unit` | character varying(40) | Không | `''::character varying` |  |
| `target` | numeric(14,4) | Không | — |  |
| `current_value` | numeric(14,4) | Không | `0` |  |
| `display_order` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### okrs

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `okr_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `workspace_id` | uuid | Có | — |  |
| `department_id` | uuid | Có | — |  |
| `objective_text` | character varying(500) | Không | — |  |
| `objective_text_vi` | character varying(500) | Có | — |  |
| `period_label` | character varying(32) | Không | — |  |
| `period_start` | date | Không | — |  |
| `period_end` | date | Không | — |  |
| `owner_user_id` | uuid | Có | — |  |
| `status` | character varying(16) | Không | `'DRAFT'::character varying` |  |
| `progress` | numeric(5,4) | Không | `0.0` |  |
| `notes` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### key_results

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `kr_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `okr_id` | uuid | Không | — | → `okrs` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `kr_text` | character varying(500) | Không | — |  |
| `kr_text_vi` | character varying(500) | Có | — |  |
| `metric_type` | character varying(32) | Không | — |  |
| `target_value` | numeric(20,4) | Không | — |  |
| `current_value` | numeric(20,4) | Không | `0` |  |
| `baseline_value` | numeric(20,4) | Không | `0` |  |
| `weight` | numeric(5,4) | Không | `0.25` |  |
| `unit` | character varying(32) | Có | — |  |
| `sort_order` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### workflow_okr_links

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `link_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — |  |
| `okr_id` | uuid | Không | — | → `okrs` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `contribution_weight` | numeric(5,4) | Không | `0.5` |  |
| `notes` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### reports

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `report_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `template_id` | uuid | Không | — | → `report_templates` |
| `params` | jsonb | Không | `'{}'::jsonb` |  |
| `title` | character varying(200) | Không | — |  |
| `owner_email` | character varying(320) | Không | — |  |
| `status` | character varying(20) | Không | `'queued'::character varying` |  |
| `content_json` | jsonb | Có | — |  |
| `narrative` | text | Có | — |  |
| `last_error` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `completed_at` | timestamp with time zone | Có | — |  |

### report_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Có | — | → `enterprises` |
| `name` | character varying(120) | Không | — |  |
| `description` | text | Có | — |  |
| `system_prompt` | text | Không | — |  |
| `output_schema` | jsonb | Không | — |  |
| `is_built_in` | boolean | Không | `false` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### report_distributions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `distribution_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `report_id` | uuid | Không | — | → `reports` |
| `recipient_email` | character varying(320) | Không | — |  |
| `channel` | character varying(40) | Không | `'email'::character varying` |  |
| `outbox_id` | uuid | Có | — |  |
| `status` | character varying(20) | Không | `'pending'::character varying` |  |
| `custom_message` | character varying(2000) | Có | — |  |
| `triggered_by_user` | uuid | Có | — |  |
| `last_error` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
