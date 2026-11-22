---
code: ENT-WORKFLOW
title: "Thực thể dữ liệu: Quy trình"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/WORKFLOW.json
hash: sha256:fc0318ff6648f433cf2e78f87660eb46dcaeb9ea1791aa8e80c2d032b30eac0b
---

# Thực thể dữ liệu: Quy trình

| Mục | Nội dung |
|---|---|
| Phân hệ | Quy trình (WORKFLOW) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-WORKFLOW](FDD-WORKFLOW.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `workflows` | 23 | Có | workflow_id | `branches`, `departments`, `enterprises`, `workspaces` |
| `workflow_nodes` | 38 | Có | node_id | `mapping_templates`, `workflows` |
| `workflow_edges` | 16 | Có | edge_id | `workflow_nodes`, `workflows` |
| `workflow_templates` | 11 | Không | template_id | — |
| `node_type_catalog` | 18 | Không | id | — |
| `workflow_runs` | 13 | Có | run_id | `enterprises`, `workflows` |
| `workflow_run_nodes` | 16 | Có | run_node_id | `enterprises`, `workflow_nodes`, `workflow_runs` |
| `workflow_node_execution_state` | 13 | Không | state_id | `enterprises` |
| `workflow_events` | 9 | Có | event_id | `enterprises` |
| `workflow_event_sequencer` | 3 | Có | run_id | — |
| `workflow_idempotency_records` | 13 | Có | record_id | `enterprises` |
| `idempotency_records` | 9 | Có | idempotency_key, tenant_id | — |
| `workflow_approvals` | 18 | Có | approval_id | `approval_chains`, `enterprises`, `workflow_nodes`, `workflow_runs` |
| `workflow_cross_links` | 16 | Có | link_id | `workflow_nodes`, `workflows`, `workspaces` |
| `workflow_form_submissions` | 10 | Có | submission_id | `enterprises`, `workflow_runs` |
| `workflow_step_folders` | 13 | Có | folder_id | `workflow_nodes`, `workflows` |
| `workflow_review` | 9 | Có | review_id | `workflows` |
| `workflow_editors` | 9 | Không | editor_id | `enterprises` |
| `workflow_comments` | 12 | Không | comment_id | `enterprises` |
| `workflow_locks` | 8 | Không | lock_id | `enterprises` |
| `workflow_customizations` | 9 | Có | customization_id | `customer_workflow_versions`, `enterprises`, `workflows` |
| `customer_workflow_versions` | 15 | Có | version_id | `enterprises`, `workflow_templates`, `workflows` |
| `enterprise_workflow_mode` | 6 | Có | enterprise_id | `enterprises` |
| `enterprise_industry_bootstrap` | 11 | Có | bootstrap_id | `enterprises`, `industry_templates` |
| `industry_templates` | 15 | Không | industry_id | — |
| `industry_department_templates` | 11 | Không | template_id | `industry_templates` |
| `industry_workflow_links` | 7 | Không | link_id | `industry_department_templates`, `industry_templates`, `workflow_templates` |
| `industry_kpi_templates` | 15 | Không | kpi_template_id | `industry_department_templates`, `industry_templates` |
| `industry_data_schema_templates` | 12 | Không | schema_template_id | `industry_department_templates`, `industry_templates` |
| `industry_role_permission_templates` | 8 | Không | permission_template_id | `industry_templates` |
| `departments` | 11 | Có | department_id | `branches`, `enterprises` |
| `workflow_chat_outbox` | 15 | Có | outbox_id | `enterprises`, `workflow_nodes`, `workflow_runs` |
| `workflow_email_intake` | 14 | Có | email_id | `enterprises`, `workflow_runs` |
| `workflow_webhook_intake` | 11 | Có | webhook_id | `enterprises`, `workflow_runs` |
```mermaid
erDiagram
    enterprises ||--o{ customer_workflow_versions : ""
    workflow_templates ||--o{ customer_workflow_versions : ""
    workflows ||--o{ customer_workflow_versions : ""
    branches ||--o{ departments : ""
    enterprises ||--o{ departments : ""
    enterprises ||--o{ enterprise_industry_bootstrap : ""
    industry_templates ||--o{ enterprise_industry_bootstrap : ""
    enterprises ||--o{ enterprise_workflow_mode : ""
    industry_department_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_department_templates : ""
    industry_department_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_role_permission_templates : ""
    industry_department_templates ||--o{ industry_workflow_links : ""
    industry_templates ||--o{ industry_workflow_links : ""
    workflow_templates ||--o{ industry_workflow_links : ""
    approval_chains ||--o{ workflow_approvals : ""
    enterprises ||--o{ workflow_approvals : ""
    workflow_nodes ||--o{ workflow_approvals : ""
    workflow_runs ||--o{ workflow_approvals : ""
    enterprises ||--o{ workflow_chat_outbox : ""
    workflow_nodes ||--o{ workflow_chat_outbox : ""
    workflow_runs ||--o{ workflow_chat_outbox : ""
    enterprises ||--o{ workflow_comments : ""
    workflow_nodes ||--o{ workflow_cross_links : ""
    workflows ||--o{ workflow_cross_links : ""
    workspaces ||--o{ workflow_cross_links : ""
    customer_workflow_versions ||--o{ workflow_customizations : ""
    enterprises ||--o{ workflow_customizations : ""
    workflows ||--o{ workflow_customizations : ""
    workflow_nodes ||--o{ workflow_edges : ""
    workflows ||--o{ workflow_edges : ""
    enterprises ||--o{ workflow_editors : ""
    enterprises ||--o{ workflow_email_intake : ""
    workflow_runs ||--o{ workflow_email_intake : ""
    enterprises ||--o{ workflow_events : ""
    enterprises ||--o{ workflow_form_submissions : ""
    workflow_runs ||--o{ workflow_form_submissions : ""
    enterprises ||--o{ workflow_idempotency_records : ""
    enterprises ||--o{ workflow_locks : ""
    enterprises ||--o{ workflow_node_execution_state : ""
    mapping_templates ||--o{ workflow_nodes : ""
    workflows ||--o{ workflow_nodes : ""
    workflows ||--o{ workflow_review : ""
    enterprises ||--o{ workflow_run_nodes : ""
    workflow_nodes ||--o{ workflow_run_nodes : ""
    workflow_runs ||--o{ workflow_run_nodes : ""
    enterprises ||--o{ workflow_runs : ""
    workflows ||--o{ workflow_runs : ""
    workflow_nodes ||--o{ workflow_step_folders : ""
    workflows ||--o{ workflow_step_folders : ""
    enterprises ||--o{ workflow_webhook_intake : ""
    workflow_runs ||--o{ workflow_webhook_intake : ""
    branches ||--o{ workflows : ""
    departments ||--o{ workflows : ""
    enterprises ||--o{ workflows : ""
    workspaces ||--o{ workflows : ""
```
## Chi tiết từng bảng

### workflows

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `workflow_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `branch_id` | uuid | Có | — | → `branches` |
| `department_id` | uuid | Không | — | → `departments` |
| `name` | character varying(200) | Không | — |  |
| `name_vi` | character varying(200) | Có | — |  |
| `description` | text | Có | — |  |
| `category` | character varying(50) | Có | — |  |
| `business_function` | character varying(100) | Có | — |  |
| `state` | character varying(30) | Không | `'DRAFT'::character varying` |  |
| `version` | integer | Không | `1` |  |
| `source` | character varying(50) | Không | `'user_built'::character varying` |  |
| `cloned_from_template_id` | uuid | Có | — |  |
| `mining_session_id` | uuid | Có | — |  |
| `fidelity_to_discovered` | numeric(5,4) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `created_by` | uuid | Có | — |  |
| `last_modified_at` | timestamp with time zone | Không | `now()` |  |
| `last_modified_by` | uuid | Có | — |  |
| `workspace_id` | uuid | Không | — | → `workspaces` |
| `bpmn_xml` | text | Có | — |  |
| `duration_days` | integer | Có | — |  |
| `timeline_start` | date | Có | — |  |

### workflow_nodes

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `node_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `node_type` | character varying(50) | Không | `'step'::character varying` |  |
| `category` | character varying(30) | Không | `'data_input'::character varying` |  |
| `side_effect_class` | character varying(30) | Không | `'read_only'::character varying` |  |
| `position_x` | numeric(10,2) | Không | `0` |  |
| `position_y` | numeric(10,2) | Không | `0` |  |
| `title` | character varying(200) | Không | — |  |
| `title_vi` | character varying(200) | Có | — |  |
| `note` | text | Có | — |  |
| `hashtags` | ARRAY | Không | `'{}'::text[]` |  |
| `required_document_types` | jsonb | Không | `'[]'::jsonb` |  |
| `expected_mapping_template_id` | uuid | Có | — | → `mapping_templates` |
| `config` | jsonb | Không | `'{}'::jsonb` |  |
| `retry` | jsonb | Có | — |  |
| `timeout_ms` | integer | Có | — |  |
| `compensation` | jsonb | Có | — |  |
| `lock_config` | jsonb | Có | — |  |
| `sequence_order` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `decision_config` | jsonb | Không | `'{}'::jsonb` |  |
| `workspace_id` | uuid | Không | — |  |
| `swimlane_id` | uuid | Có | — |  |
| `mandatory` | character varying(16) | Không | `'mandatory'::character varying` |  |
| `group_id` | uuid | Có | — |  |
| `type_version` | smallint | Không | `1` |  |
| `bpmn_element_id` | character varying(120) | Có | — |  |
| `bpmn_type` | character varying(60) | Có | — |  |
| `node_type_catalog_key` | character varying(60) | Có | — |  |
| `pool_name` | character varying(200) | Có | — |  |
| `lane_name` | character varying(200) | Có | — |  |
| `event_definition` | character varying(40) | Có | — |  |
| `attached_to_ref` | character varying(120) | Có | — |  |
| `assigned_role` | character varying(20) | Có | — |  |
| `deadline_date` | date | Có | — |  |

### workflow_edges

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `edge_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `enterprise_id` | uuid | Không | — |  |
| `source_node_id` | uuid | Không | — | → `workflow_nodes` |
| `target_node_id` | uuid | Không | — | → `workflow_nodes` |
| `condition` | text | Có | — |  |
| `label` | character varying(100) | Có | — |  |
| `delivery_guarantee` | character varying(20) | Không | `'best_effort'::character varying` |  |
| `ordering` | character varying(20) | Không | `'fifo'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `workspace_id` | uuid | Không | — |  |
| `branch_path` | character varying(16) | Không | `'default'::character varying` |  |
| `branch_color` | character varying(7) | Có | — |  |
| `port_type` | character varying(16) | Không | `'main'::character varying` |  |
| `flow_kind` | character varying(16) | Không | `'sequence'::character varying` |  |
| `is_default` | boolean | Không | `false` |  |

### workflow_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `display_name` | character varying(200) | Không | — |  |
| `display_name_vi` | character varying(200) | Không | — |  |
| `description` | text | Có | — |  |
| `department_type` | character varying(32) | Không | — |  |
| `category` | character varying(50) | Có | — |  |
| `workflow_definition` | jsonb | Không | — |  |
| `estimated_setup_minutes` | integer | Không | `5` |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `industry_vertical` | character varying(32) | Có | — |  |

### node_type_catalog

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `id` (PK) | integer | Không | `nextval('node_type_catalog_id_seq'::regclass)` |  |
| `node_type_key` | character varying(64) | Không | — |  |
| `category` | character varying(32) | Không | — |  |
| `side_effect_class` | character varying(32) | Không | — |  |
| `is_irreversible` | boolean | Không | `false` |  |
| `requires_saga` | boolean | Không | `false` |  |
| `default_retry_policy` | jsonb | Không | — |  |
| `config_schema_json` | jsonb | Không | — |  |
| `cost_band` | character varying(16) | Không | — |  |
| `pricing_tier_required` | character varying(16) | Có | — |  |
| `rate_limit_json` | jsonb | Có | — |  |
| `compensating_action` | character varying(64) | Có | — |  |
| `description_vi` | text | Không | — |  |
| `sort_order` | integer | Không | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `ui_schema_json` | jsonb | Không | `'{}'::jsonb` |  |
| `type_version` | smallint | Không | `1` |  |
| `is_trigger` | boolean | Không | `false` |  |

### workflow_runs

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `run_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `workspace_id` | uuid | Có | — |  |
| `status` | character varying(32) | Không | `'pending'::character varying` |  |
| `triggered_by_user_id` | uuid | Có | — |  |
| `trigger_source` | character varying(32) | Không | `'manual'::character varying` |  |
| `input_data` | jsonb | Không | `'{}'::jsonb` |  |
| `output_data` | jsonb | Có | — |  |
| `error_summary` | text | Có | — |  |
| `idempotency_key` | character varying(128) | Có | — |  |
| `started_at` | timestamp with time zone | Không | `now()` |  |
| `ended_at` | timestamp with time zone | Có | — |  |

### workflow_run_nodes

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `run_node_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `run_id` | uuid | Không | — | → `workflow_runs` |
| `node_id` | uuid | Không | — | → `workflow_nodes` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `node_type_key` | character varying(64) | Không | — |  |
| `side_effect_class` | character varying(32) | Không | — |  |
| `sequence_order` | integer | Không | — |  |
| `status` | character varying(32) | Không | `'pending'::character varying` |  |
| `input_data` | jsonb | Không | `'{}'::jsonb` |  |
| `output_data` | jsonb | Có | — |  |
| `error_message` | text | Có | — |  |
| `retry_count` | integer | Không | `0` |  |
| `idempotency_key` | character varying(128) | Có | — |  |
| `started_at` | timestamp with time zone | Có | — |  |
| `ended_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### workflow_node_execution_state

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `state_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_run_id` | uuid | Không | — |  |
| `workflow_id` | uuid | Không | — |  |
| `node_id` | uuid | Không | — |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `state` | character varying(16) | Không | — |  |
| `started_at` | timestamp with time zone | Có | — |  |
| `completed_at` | timestamp with time zone | Có | — |  |
| `error_class` | character varying(64) | Có | — |  |
| `error_message` | text | Có | — |  |
| `output_summary` | text | Có | — |  |
| `iteration` | integer | Không | `1` |  |
| `recorded_at` | timestamp with time zone | Không | `now()` |  |

### workflow_events

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `event_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `run_id` | uuid | Không | — |  |
| `node_id` | uuid | Có | — |  |
| `sequence_no` | bigint | Không | — |  |
| `event_type` | character varying(40) | Không | — |  |
| `payload` | jsonb | Không | `'{}'::jsonb` |  |
| `actor_user_id` | uuid | Có | — |  |
| `occurred_at` | timestamp with time zone | Không | `now()` |  |

### workflow_event_sequencer

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `run_id` (PK) | uuid | Không | — |  |
| `next_sequence_no` | bigint | Không | `1` |  |
| `enterprise_id` | uuid | Không | — |  |

### workflow_idempotency_records

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `record_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `idempotency_key` | character varying(200) | Không | — |  |
| `run_id` | uuid | Có | — |  |
| `node_id` | uuid | Có | — |  |
| `side_effect_class` | character varying(32) | Không | — |  |
| `response_payload` | jsonb | Không | `'{}'::jsonb` |  |
| `response_status` | character varying(32) | Không | `'completed'::character varying` |  |
| `error_message` | text | Có | — |  |
| `attempt_count` | integer | Không | `1` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `last_seen_at` | timestamp with time zone | Không | `now()` |  |
| `expires_at` | timestamp with time zone | Không | — |  |

### idempotency_records

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `idempotency_key` (PK) | text | Không | — |  |
| `tenant_id` (PK) | uuid | Không | — |  |
| `workflow_id` | text | Không | — |  |
| `node_id` | text | Không | — |  |
| `run_id` | uuid | Không | — |  |
| `side_effect_class` | character varying(32) | Không | — |  |
| `result_json` | jsonb | Không | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `expires_at` | timestamp with time zone | Không | `(now() + '7 days'::interval)` |  |

### workflow_approvals

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `approval_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `run_id` | uuid | Không | — | → `workflow_runs` |
| `node_id` | uuid | Không | — | → `workflow_nodes` |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `approver_roles` | ARRAY | Không | — |  |
| `approver_user_id` | uuid | Có | — |  |
| `sla_minutes` | integer | Không | `240` |  |
| `reason_prompt` | text | Có | `''::text` |  |
| `status` | character varying(32) | Không | `'pending'::character varying` |  |
| `resolved_by_user_id` | uuid | Có | — |  |
| `resolved_at` | timestamp with time zone | Có | — |  |
| `decision_note` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `chain_id` | uuid | Có | — | → `approval_chains` |
| `level_no` | integer | Có | — |  |
| `escalated_from` | uuid | Có | — | → `workflow_approvals` |
| `delegated_to_user_id` | uuid | Có | — |  |
| `gate_kind` | character varying(24) | Không | `'approval_gate'::character varying` |  |

### workflow_cross_links

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `link_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workspace_id` | uuid | Không | — | → `workspaces` |
| `source_workflow_id` | uuid | Không | — | → `workflows` |
| `source_node_id` | uuid | Có | — | → `workflow_nodes` |
| `target_workflow_id` | uuid | Không | — | → `workflows` |
| `target_node_id` | uuid | Có | — | → `workflow_nodes` |
| `link_type` | character varying(30) | Không | `'triggers'::character varying` |  |
| `condition` | text | Có | — |  |
| `label` | character varying(200) | Có | — |  |
| `source_enterprise_id` | uuid | Có | — |  |
| `source_department_id` | uuid | Có | — |  |
| `target_enterprise_id` | uuid | Có | — |  |
| `target_department_id` | uuid | Có | — |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `created_by` | uuid | Có | — |  |

### workflow_form_submissions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `submission_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `form_key` | character varying(64) | Không | — |  |
| `payload` | jsonb | Không | `'{}'::jsonb` |  |
| `submitted_by_user_id` | uuid | Có | — |  |
| `submitted_at` | timestamp with time zone | Không | `now()` |  |
| `status` | character varying(32) | Không | `'pending'::character varying` |  |
| `consumed_at` | timestamp with time zone | Có | — |  |
| `consumed_by_run_id` | uuid | Có | — | → `workflow_runs` |
| `source_channel` | character varying(32) | Không | `'web'::character varying` |  |

### workflow_step_folders

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `folder_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `node_id` | uuid | Không | — | → `workflow_nodes` |
| `enterprise_id` | uuid | Không | — |  |
| `department_id` | uuid | Không | — |  |
| `parent_folder_id` | uuid | Có | — | → `workflow_step_folders` |
| `name` | character varying(200) | Không | — |  |
| `sort_order` | integer | Không | `0` |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `created_by` | uuid | Có | — |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `workspace_id` | uuid | Không | — |  |

### workflow_review

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `review_id` (PK) | uuid | Không | `gen_uuid_v7()` |  |
| `enterprise_id` | uuid | Không | — |  |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `run_mode` | character varying(16) | Không | `'static'::character varying` |  |
| `model` | character varying(40) | Không | `'rules-only'::character varying` |  |
| `overall_health` | numeric(4,3) | Có | — |  |
| `findings` | jsonb | Không | `'[]'::jsonb` |  |
| `narrative` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### workflow_editors

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `editor_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `user_id` | uuid | Không | — |  |
| `role` | character varying(16) | Không | `'EDITOR'::character varying` |  |
| `invited_by` | uuid | Có | — |  |
| `accepted` | boolean | Không | `false` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `accepted_at` | timestamp with time zone | Có | — |  |

### workflow_comments

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `comment_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — |  |
| `node_id` | uuid | Có | — |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `parent_comment_id` | uuid | Có | — | → `workflow_comments` |
| `author_user_id` | uuid | Không | — |  |
| `body` | text | Không | — |  |
| `resolved` | boolean | Không | `false` |  |
| `resolved_at` | timestamp with time zone | Có | — |  |
| `resolved_by` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `edited_at` | timestamp with time zone | Có | — |  |

### workflow_locks

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `lock_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workflow_id` | uuid | Không | — |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `held_by_user_id` | uuid | Không | — |  |
| `lock_token` | uuid | Không | `gen_random_uuid()` |  |
| `acquired_at` | timestamp with time zone | Không | `now()` |  |
| `ttl_seconds` | integer | Không | `600` |  |
| `intent` | character varying(32) | Không | `'edit'::character varying` |  |

### workflow_customizations

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `customization_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `resulting_version_id` | uuid | Có | — | → `customer_workflow_versions` |
| `operation` | character varying(40) | Không | — |  |
| `diff` | jsonb | Không | `'{}'::jsonb` |  |
| `edit_mode` | character varying(20) | Không | `'simple'::character varying` |  |
| `changed_by` | uuid | Có | — |  |
| `changed_at` | timestamp with time zone | Không | `now()` |  |

### customer_workflow_versions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `version_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `workflow_id` | uuid | Không | — | → `workflows` |
| `version_number` | integer | Không | — |  |
| `snapshot` | jsonb | Không | — |  |
| `source` | character varying(30) | Không | `'manual_edit'::character varying` |  |
| `based_on_template_version` | integer | Có | — |  |
| `based_on_template_id` | uuid | Có | — | → `workflow_templates` |
| `change_reason` | text | Có | — |  |
| `created_by` | uuid | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `approved_by` | uuid | Có | — |  |
| `approved_at` | timestamp with time zone | Có | — |  |
| `change_request_ref` | uuid | Có | — |  |
| `effective_date` | timestamp with time zone | Không | `now()` |  |

### enterprise_workflow_mode

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | — | → `enterprises` |
| `default_mode` | character varying(20) | Không | `'simple'::character varying` |  |
| `user_overrides` | jsonb | Không | `'{}'::jsonb` |  |
| `advanced_unlocked` | boolean | Không | `true` |  |
| `developer_unlocked` | boolean | Không | `false` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### enterprise_industry_bootstrap

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `bootstrap_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `industry_id` | uuid | Không | — | → `industry_templates` |
| `depts_created` | integer | Không | `0` |  |
| `workflows_created` | integer | Không | `0` |  |
| `kpis_created` | integer | Không | `0` |  |
| `schemas_seeded` | integer | Không | `0` |  |
| `roles_seeded` | integer | Không | `0` |  |
| `bootstrapped_by` | uuid | Có | — |  |
| `bootstrapped_at` | timestamp with time zone | Không | `now()` |  |
| `review_completed_at` | timestamp with time zone | Có | — |  |

### industry_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `industry_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `industry_key` | character varying(32) | Không | — |  |
| `display_name` | character varying(100) | Không | — |  |
| `display_name_vi` | character varying(100) | Không | — |  |
| `description` | text | Có | — |  |
| `description_vi` | text | Có | — |  |
| `icon_key` | character varying(50) | Có | — |  |
| `accent_color` | character varying(7) | Có | — |  |
| `primary_kpis` | ARRAY | Không | `'{}'::text[]` |  |
| `ai_confidence_threshold` | numeric(5,4) | Không | `0.7000` |  |
| `ai_consent_external_default` | boolean | Không | `false` |  |
| `suggested_pricing_plan` | character varying(20) | Có | — |  |
| `compliance_notes_vi` | text | Có | — |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### industry_department_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `industry_id` | uuid | Không | — | → `industry_templates` |
| `dept_key` | character varying(50) | Không | — |  |
| `dept_type` | character varying(32) | Không | — |  |
| `display_name` | character varying(100) | Không | — |  |
| `display_name_vi` | character varying(100) | Không | — |  |
| `description_vi` | text | Có | — |  |
| `sequence_order` | integer | Không | `0` |  |
| `is_required` | boolean | Không | `true` |  |
| `suggested_headcount` | jsonb | Không | `'{}'::jsonb` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### industry_workflow_links

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `link_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `industry_id` | uuid | Không | — | → `industry_templates` |
| `industry_dept_id` | uuid | Không | — | → `industry_department_templates` |
| `workflow_template_id` | uuid | Không | — | → `workflow_templates` |
| `recommendation_level` | character varying(20) | Không | `'core'::character varying` |  |
| `sequence_order` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### industry_kpi_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `kpi_template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `industry_id` | uuid | Không | — | → `industry_templates` |
| `industry_dept_id` | uuid | Có | — | → `industry_department_templates` |
| `kpi_key` | character varying(64) | Không | — |  |
| `display_name` | character varying(100) | Không | — |  |
| `display_name_vi` | character varying(100) | Không | — |  |
| `description_vi` | text | Có | — |  |
| `computation_hint` | text | Có | — |  |
| `unit` | character varying(20) | Không | — |  |
| `threshold_warning` | numeric(20,4) | Có | — |  |
| `threshold_critical` | numeric(20,4) | Có | — |  |
| `higher_is_better` | boolean | Không | `true` |  |
| `sequence_order` | integer | Không | `0` |  |
| `is_primary` | boolean | Không | `false` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### industry_data_schema_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `schema_template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `industry_id` | uuid | Không | — | → `industry_templates` |
| `industry_dept_id` | uuid | Có | — | → `industry_department_templates` |
| `schema_key` | character varying(64) | Không | — |  |
| `display_name_vi` | character varying(100) | Không | — |  |
| `description_vi` | text | Có | — |  |
| `column_schema` | jsonb | Không | `'[]'::jsonb` |  |
| `expected_file_kinds` | ARRAY | Không | `ARRAY['csv'::text]` |  |
| `sample_file_path` | text | Có | — |  |
| `is_required` | boolean | Không | `true` |  |
| `sequence_order` | integer | Không | `0` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### industry_role_permission_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `permission_template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `industry_id` | uuid | Không | — | → `industry_templates` |
| `dept_type` | character varying(32) | Không | — |  |
| `seniority_level` | character varying(20) | Không | — |  |
| `default_role` | character varying(20) | Không | — |  |
| `permission_keys` | ARRAY | Không | `'{}'::text[]` |  |
| `overridable` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### departments

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `department_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `branch_id` | uuid | Có | — | → `branches` |
| `name` | character varying(200) | Không | — |  |
| `dept_type` | character varying(32) | Không | — |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `manager_user_id` | uuid | Có | — |  |
| `pii_sensitivity` | character varying(20) | Không | `'normal'::character varying` |  |
| `description` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### workflow_chat_outbox

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `outbox_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `run_id` | uuid | Có | — | → `workflow_runs` |
| `node_id` | uuid | Có | — | → `workflow_nodes` |
| `channel` | character varying(32) | Không | — |  |
| `target` | character varying(320) | Không | — |  |
| `message` | text | Không | — |  |
| `metadata` | jsonb | Không | `'{}'::jsonb` |  |
| `source_ref` | character varying(128) | Có | — |  |
| `status` | character varying(20) | Không | `'pending'::character varying` |  |
| `attempts` | integer | Không | `0` |  |
| `last_error` | text | Có | — |  |
| `last_attempt_at` | timestamp with time zone | Có | — |  |
| `sent_at` | timestamp with time zone | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |

### workflow_email_intake

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `email_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `queue_key` | character varying(64) | Không | — |  |
| `message_id` | character varying(320) | Có | — |  |
| `sender` | character varying(320) | Không | — |  |
| `recipients` | ARRAY | Không | `ARRAY[]::text[]` |  |
| `subject` | character varying(500) | Không | `''::character varying` |  |
| `body_text` | text | Có | — |  |
| `body_html` | text | Có | — |  |
| `attachments` | jsonb | Không | `'[]'::jsonb` |  |
| `received_at` | timestamp with time zone | Không | `now()` |  |
| `status` | character varying(32) | Không | `'pending'::character varying` |  |
| `consumed_at` | timestamp with time zone | Có | — |  |
| `consumed_by_run_id` | uuid | Có | — | → `workflow_runs` |

### workflow_webhook_intake

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `webhook_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `queue_key` | character varying(64) | Không | — |  |
| `source` | character varying(64) | Có | — |  |
| `external_event_id` | character varying(200) | Có | — |  |
| `headers` | jsonb | Không | `'{}'::jsonb` |  |
| `payload` | jsonb | Không | `'{}'::jsonb` |  |
| `received_at` | timestamp with time zone | Không | `now()` |  |
| `status` | character varying(32) | Không | `'pending'::character varying` |  |
| `consumed_at` | timestamp with time zone | Có | — |  |
| `consumed_by_run_id` | uuid | Có | — | → `workflow_runs` |
