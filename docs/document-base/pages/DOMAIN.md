---
code: DOMAIN
title: "Mô hình dữ liệu"
doc_type: entity
version: 0.2.0
status: in_review
updated: 2026-11-24
source: docs/source/pages/contracts/DOMAIN.md
hash: sha256:fe8cac8f4dcb1f66ec4f9dccf37af8bd06ccbf7ec4b9dfba45ac4f98d5e3ea48
---

# Mô hình dữ liệu

Cơ sở dữ liệu là Postgres, cách ly tenant bằng RLS (K-1). Mỗi phân hệ có một tài liệu thực thể liệt kê bảng, cột, khoá và quan hệ, đọc từ ảnh chụp schema mà CI giữ khớp với [MIG](MIG.md).

Bản xây lại bằng Rust giữ nguyên schema này và gộp các migration thành một bản gốc (quyết định R4 ở [REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tài liệu | Phiên bản | Trạng thái |
|---|---|---|---|
| [ENT-IDENTITY](ENT-IDENTITY.md) | Thực thể dữ liệu: Định danh và truy cập | 0.2.0 | Đang duyệt |
| [ENT-ORG](ENT-ORG.md) | Thực thể dữ liệu: Tổ chức doanh nghiệp | 0.2.0 | Đang duyệt |
| [ENT-DATA](ENT-DATA.md) | Thực thể dữ liệu: Dữ liệu và pipeline | 0.1.0 | Đang duyệt |
| [ENT-ANALYSIS](ENT-ANALYSIS.md) | Thực thể dữ liệu: Phân tích và insight | 0.1.0 | Đang duyệt |
| [ENT-AI](ENT-AI.md) | Thực thể dữ liệu: Trợ lý AI và cửa LLM | 0.1.0 | Đang duyệt |
| [ENT-DOCS](ENT-DOCS.md) | Thực thể dữ liệu: Tài liệu, hợp đồng và phê duyệt | 0.1.0 | Đang duyệt |
| [ENT-WORKFLOW](ENT-WORKFLOW.md) | Thực thể dữ liệu: Quy trình | 0.1.0 | Đang duyệt |
| [ENT-DECISION](ENT-DECISION.md) | Thực thể dữ liệu: Quyết định, rủi ro, chiến lược và báo cáo | 0.1.0 | Đang duyệt |
| [ENT-CUSTOMER](ENT-CUSTOMER.md) | Thực thể dữ liệu: Khách hàng và đối tác | 0.1.0 | Đang duyệt |
| [ENT-COMPLIANCE](ENT-COMPLIANCE.md) | Thực thể dữ liệu: Tuân thủ và kiểm toán | 0.1.0 | Đang duyệt |
| [ENT-PLATFORM](ENT-PLATFORM.md) | Thực thể dữ liệu: Quản trị nền tảng | 0.2.0 | Đang duyệt |
| [ENT-RIVALS](ENT-RIVALS.md) | Thực thể dữ liệu: Phân tích đối thủ | 0.1.0 | Đang duyệt |
## Bảng chưa gán phân hệ

Còn **72** bảng chưa gán phân hệ:

`admin_sessions`, `adoption_health_snapshots`, `agent_sessions`, `agent_transcripts`, `analysis_results_v1`, `analysis_runs_v1`, `api_request_log`, `bot_approval_callbacks`, `branches`, `business_divisions`, `corporate_groups`, `decision_outcomes`, `department_role_templates`, `distilled_decisions`, `enterprise_monthly_billing`, `enterprise_roi_billing_lines`, `enterprise_roi_subscriptions`, `enterprise_users`, `enterprises`, `etl_run_log`, `event_outbox`, `industry_benchmarks`, `intervention_outcomes`, `job_leases`, `kpi_definitions`, `kpi_measurements`, `lifecycle_state_transitions`, `mfa_backup_codes`, `mfa_challenges`, `mfa_secrets`, `notification_outbox`, `ontology_edge_types`, `password_reset_tokens`, `platform_admin_audit_log`, `platform_admin_password_resets`, `platform_admins`, `policy_rules`, `processed_events`, `silver_customers`, `silver_employees`, `silver_finance_periods`, `silver_inventory`, `silver_orders`, `silver_tickets`, `sso_exchange_codes`, `sso_identities`, `sso_oauth_state`, `subscription_change_requests`, `subscription_plans`, `tenant_quota_usage`, `tenant_quotas`, `tenant_settings`, `user_session_consent`, `user_session_recordings`, `v_billing_summary`, `v_corporate_tree`, `v_enterprise_kpis`, `v_industry_overview`, `v_pipeline_summary`, `v_workflow_cross_links_enriched`, `v_workflow_version_status`, `workflow_alerts`, `workflow_calendar_intake`, `workflow_change_requests`, `workflow_chat_intake`, `workflow_dashboard_tiles`, `workflow_export_files`, `workflow_insights`, `workflow_tasks`, `workspace_audit_log`, `workspace_keys`, `workspaces`