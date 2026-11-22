---
code: DOMAIN
title: "Mô hình dữ liệu"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/contracts/DOMAIN.md
hash: sha256:257a31156a2c9417730b1dbb2f6c5ec0478d7ba0ce383d4fde282c83dad4bde4
---

# Mô hình dữ liệu

Cơ sở dữ liệu là Postgres, cách ly tenant bằng RLS (K-1). Mỗi phân hệ có một tài liệu thực thể liệt kê bảng, cột, khoá và quan hệ, đọc từ ảnh chụp schema mà CI giữ khớp với [MIG](MIG.md).

Bản xây lại bằng Rust giữ nguyên schema này và gộp các migration thành một bản gốc (quyết định R4 ở [REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tài liệu | Phiên bản | Trạng thái |
|---|---|---|---|
| [ENT-IDENTITY](ENT-IDENTITY.md) | Thực thể dữ liệu: Định danh và truy cập | 0.1.0 | Đang duyệt |
| [ENT-ORG](ENT-ORG.md) | Thực thể dữ liệu: Tổ chức doanh nghiệp | 0.1.0 | Đang duyệt |
| [ENT-DATA](ENT-DATA.md) | Thực thể dữ liệu: Dữ liệu và pipeline | 0.1.0 | Đang duyệt |
| [ENT-ANALYSIS](ENT-ANALYSIS.md) | Thực thể dữ liệu: Phân tích và insight | 0.1.0 | Đang duyệt |
| [ENT-AI](ENT-AI.md) | Thực thể dữ liệu: Trợ lý AI và cửa LLM | 0.1.0 | Đang duyệt |
| [ENT-DOCS](ENT-DOCS.md) | Thực thể dữ liệu: Tài liệu, hợp đồng và phê duyệt | 0.1.0 | Đang duyệt |
| [ENT-WORKFLOW](ENT-WORKFLOW.md) | Thực thể dữ liệu: Quy trình | 0.1.0 | Đang duyệt |
| [ENT-DECISION](ENT-DECISION.md) | Thực thể dữ liệu: Quyết định, rủi ro, chiến lược và báo cáo | 0.1.0 | Đang duyệt |
| [ENT-CUSTOMER](ENT-CUSTOMER.md) | Thực thể dữ liệu: Khách hàng và đối tác | 0.1.0 | Đang duyệt |
| [ENT-COMPLIANCE](ENT-COMPLIANCE.md) | Thực thể dữ liệu: Tuân thủ và kiểm toán | 0.1.0 | Đang duyệt |
| [ENT-PLATFORM](ENT-PLATFORM.md) | Thực thể dữ liệu: Quản trị nền tảng | 0.1.0 | Đang duyệt |
## Bảng chưa gán phân hệ

Còn **48** bảng chưa gán phân hệ:

`adoption_health_snapshots`, `agent_sessions`, `agent_transcripts`, `analysis_results_v1`, `analysis_runs_v1`, `api_request_log`, `bot_approval_callbacks`, `decision_outcomes`, `distilled_decisions`, `enterprise_roi_billing_lines`, `enterprise_roi_subscriptions`, `etl_run_log`, `event_outbox`, `industry_benchmarks`, `intervention_outcomes`, `job_leases`, `kpi_definitions`, `kpi_measurements`, `lifecycle_state_transitions`, `notification_outbox`, `ontology_edge_types`, `policy_rules`, `processed_events`, `silver_customers`, `silver_employees`, `silver_finance_periods`, `silver_inventory`, `silver_orders`, `silver_tickets`, `tenant_quota_usage`, `tenant_quotas`, `user_session_consent`, `user_session_recordings`, `v_billing_summary`, `v_corporate_tree`, `v_enterprise_kpis`, `v_industry_overview`, `v_pipeline_summary`, `v_workflow_cross_links_enriched`, `v_workflow_version_status`, `workflow_alerts`, `workflow_calendar_intake`, `workflow_change_requests`, `workflow_chat_intake`, `workflow_dashboard_tiles`, `workflow_export_files`, `workflow_insights`, `workflow_tasks`