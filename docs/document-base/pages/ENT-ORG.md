---
code: ENT-ORG
title: "Thực thể dữ liệu: Tổ chức doanh nghiệp"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/ORG.json
hash: sha256:1f54a330f86974ff56d0ce835739d92ed43dc767ab83fd3ba82e64efee780f06
---

# Thực thể dữ liệu: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-ORG](FDD-ORG.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `enterprises` | 12 | Có | enterprise_id | `business_divisions`, `corporate_groups`, `workspaces` |
| `corporate_groups` | 13 | Có | corporate_group_id | `workspaces` |
| `business_divisions` | 11 | Có | division_id | `corporate_groups` |
| `branches` | 10 | Có | branch_id | `enterprises` |
| `departments` | 11 | Có | department_id | `branches`, `enterprises` |
| `department_role_templates` | 10 | Không | template_id | `enterprises` |
| `tenant_settings` | 8 | Có | enterprise_id | `enterprises` |
| `subscription_change_requests` | 10 | Có | request_id | `enterprise_users`, `enterprises`, `subscription_plans` |
| `industry_templates` | 15 | Không | industry_id | — |
| `industry_department_templates` | 11 | Không | template_id | `industry_templates` |
| `industry_workflow_links` | 7 | Không | link_id | `industry_department_templates`, `industry_templates`, `workflow_templates` |
| `industry_kpi_templates` | 15 | Không | kpi_template_id | `industry_department_templates`, `industry_templates` |
| `industry_data_schema_templates` | 12 | Không | schema_template_id | `industry_department_templates`, `industry_templates` |
| `industry_role_permission_templates` | 8 | Không | permission_template_id | `industry_templates` |
| `enterprise_industry_bootstrap` | 11 | Có | bootstrap_id | `enterprises`, `industry_templates` |
```mermaid
erDiagram
    enterprises ||--o{ branches : ""
    corporate_groups ||--o{ business_divisions : ""
    workspaces ||--o{ corporate_groups : ""
    enterprises ||--o{ department_role_templates : ""
    branches ||--o{ departments : ""
    enterprises ||--o{ departments : ""
    enterprises ||--o{ enterprise_industry_bootstrap : ""
    industry_templates ||--o{ enterprise_industry_bootstrap : ""
    business_divisions ||--o{ enterprises : ""
    corporate_groups ||--o{ enterprises : ""
    workspaces ||--o{ enterprises : ""
    industry_department_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_department_templates : ""
    industry_department_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_role_permission_templates : ""
    industry_department_templates ||--o{ industry_workflow_links : ""
    industry_templates ||--o{ industry_workflow_links : ""
    workflow_templates ||--o{ industry_workflow_links : ""
    enterprise_users ||--o{ subscription_change_requests : ""
    enterprises ||--o{ subscription_change_requests : ""
    subscription_plans ||--o{ subscription_change_requests : ""
    enterprises ||--o{ tenant_settings : ""
```
## Chi tiết từng bảng

### enterprises

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workspace_id` | uuid | Không | — | → `workspaces` |
| `name` | character varying(200) | Không | — |  |
| `industry` | character varying(100) | Có | — |  |
| `timezone` | character varying(50) | Không | `'Asia/Ho_Chi_Minh'::character varying` |  |
| `locale` | character varying(10) | Không | `'vi'::character varying` |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
| `corporate_group_id` | uuid | Có | — | → `corporate_groups` |
| `business_division_id` | uuid | Có | — | → `business_divisions` |
| `parent_enterprise_id` | uuid | Có | — | → `enterprises` |

### corporate_groups

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `corporate_group_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `workspace_id` | uuid | Không | — | → `workspaces` |
| `name` | character varying(200) | Không | — |  |
| `name_vi` | character varying(200) | Có | — |  |
| `description` | text | Có | — |  |
| `founded_year` | smallint | Có | — |  |
| `headquarters` | character varying(200) | Có | — |  |
| `logo_url` | character varying(500) | Có | — |  |
| `website` | character varying(200) | Có | — |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `created_by` | uuid | Có | — |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### business_divisions

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `division_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `corporate_group_id` | uuid | Không | — | → `corporate_groups` |
| `workspace_id` | uuid | Không | — |  |
| `name` | character varying(200) | Không | — |  |
| `name_vi` | character varying(200) | Có | — |  |
| `description` | text | Có | — |  |
| `industry_hint` | character varying(50) | Có | — |  |
| `sort_order` | integer | Không | `0` |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### branches

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `branch_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `name` | character varying(200) | Không | — |  |
| `code` | character varying(50) | Có | — |  |
| `is_default` | boolean | Không | `false` |  |
| `timezone` | character varying(50) | Không | `'Asia/Ho_Chi_Minh'::character varying` |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `address` | character varying(500) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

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

### department_role_templates

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `template_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Có | — | → `enterprises` |
| `dept_type` | character varying(32) | Không | — |  |
| `seniority_level` | character varying(20) | Không | — |  |
| `default_role` | character varying(20) | Không | — |  |
| `overridable` | boolean | Không | `true` |  |
| `description_vi` | text | Có | — |  |
| `is_active` | boolean | Không | `true` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### tenant_settings

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `enterprise_id` (PK) | uuid | Không | — | → `enterprises` |
| `theme` | character varying(20) | Không | `'light'::character varying` |  |
| `consent_external_ai` | boolean | Không | `false` |  |
| `notification_email` | boolean | Không | `false` |  |
| `branding_logo_url` | text | Có | — |  |
| `branding_accent_color` | character varying(20) | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### subscription_change_requests

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `request_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `current_plan` | character varying(20) | Không | — |  |
| `requested_plan` | character varying(20) | Không | — | → `subscription_plans` |
| `status` | character varying(20) | Không | `'PENDING'::character varying` |  |
| `requested_by` | uuid | Có | — | → `enterprise_users` |
| `requested_at` | timestamp with time zone | Không | `now()` |  |
| `processed_at` | timestamp with time zone | Có | — |  |
| `processed_by` | uuid | Có | — |  |
| `notes` | text | Có | — |  |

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
