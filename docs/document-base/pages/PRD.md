---
code: PRD
title: "Yêu cầu sản phẩm theo phân hệ (PRD)"
doc_type: prd
version: 0.2.0
status: in_review
updated: 2026-11-24
source: docs/source/pages/spec/PRD.md
hash: sha256:f3305bbd34e052f1512be8be28c5dd7cf63364ce2028c7f79aed84623a76eb58
---

# Yêu cầu sản phẩm theo phân hệ (PRD)

Mỗi phân hệ có một tài liệu yêu cầu sản phẩm (tính năng, user story, use case kèm luồng, truy vết) và một tài liệu đặc tả màn hình (SRD) nằm bên dưới.

| Mã | Tài liệu | Phiên bản | Trạng thái |
|---|---|---|---|
| [PRD-IDENTITY](PRD-IDENTITY.md) | Yêu cầu sản phẩm: Định danh và truy cập | 0.4.0 | Đang duyệt |
| [PRD-ORG](PRD-ORG.md) | Yêu cầu sản phẩm: Tổ chức doanh nghiệp | 0.4.0 | Đang duyệt |
| [PRD-DATA](PRD-DATA.md) | Yêu cầu sản phẩm: Dữ liệu và pipeline | 0.1.0 | Đang duyệt |
| [PRD-ANALYSIS](PRD-ANALYSIS.md) | Yêu cầu sản phẩm: Phân tích và insight | 0.1.0 | Đang duyệt |
| [PRD-AI](PRD-AI.md) | Yêu cầu sản phẩm: Trợ lý AI và cửa LLM | 0.1.0 | Đang duyệt |
| [PRD-DOCS](PRD-DOCS.md) | Yêu cầu sản phẩm: Tài liệu, hợp đồng và phê duyệt | 0.1.0 | Đang duyệt |
| [PRD-WORKFLOW](PRD-WORKFLOW.md) | Yêu cầu sản phẩm: Quy trình | 0.1.0 | Đang duyệt |
| [PRD-DECISION](PRD-DECISION.md) | Yêu cầu sản phẩm: Quyết định, rủi ro, chiến lược và báo cáo | 0.2.0 | Đang duyệt |
| [PRD-CUSTOMER](PRD-CUSTOMER.md) | Yêu cầu sản phẩm: Khách hàng và đối tác | 0.1.0 | Đang duyệt |
| [PRD-COMPLIANCE](PRD-COMPLIANCE.md) | Yêu cầu sản phẩm: Tuân thủ và kiểm toán | 0.1.0 | Đang duyệt |
| [PRD-PLATFORM](PRD-PLATFORM.md) | Yêu cầu sản phẩm: Quản trị nền tảng | 0.5.0 | Đang duyệt |
| [PRD-RIVALS](PRD-RIVALS.md) | Yêu cầu sản phẩm: Phân tích đối thủ | 0.2.0 | Đang duyệt |
## Toàn bộ màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-DATA-1 | `/p2/pipelines` | Lịch sử chạy pipeline | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-2 | `/p2/pipelines/new` | Tạo pipeline mới | MANAGER, OPERATOR, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-3 | `/p2/pipelines/new/upload` | Bước 1 — Tải file | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-DATA-4 | `/p2/pipelines/[id]` | Điều hướng wizard theo trạng thái | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-5 | `/p2/pipelines/[id]/step-1-upload` | Bước 1 — Tóm tắt file đã tải | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-6 | `/p2/pipelines/[id]/step-2-columns` | Bước 2 — Xác nhận cột | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-DATA-7 | `/p2/pipelines/[id]/step-3-clean` | Bước 3 — Làm sạch | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-DATA-8 | `/p2/pipelines/[id]/step-4-analyze` | Bước 4 — Chọn phân tích | MANAGER, OPERATOR, ANALYST | Đã nối API | 2 |
| SRD-DATA-9 | `/p2/pipelines/[id]/step-5-results` | Bước 5 — Kết quả | MANAGER, OPERATOR, ANALYST, VIEWER | Nối một phần | 2 |
| SRD-DATA-10 | `/p2/pipelines/[id]/lineage` | Dấu vết làm sạch | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-11 | `/p2/data` | Khám phá dữ liệu | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-12 | `/p2/data/bronze` | Bronze — file gốc | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-DATA-13 | `/p2/data/silver` | Silver — dữ liệu đã sạch | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 4 |
| SRD-DATA-14 | `/p2/data/gold` | Gold — theo khách hàng | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-DATA-15 | `/p2/auto-db` | Auto DB — trung tâm | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-16 | `/p2/auto-db/schema-suggestion` | Auto DB — đề xuất lược đồ | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-17 | `/p2/auto-db/form-generate` | Auto DB — sinh form | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-18 | `/p2/auto-db/quality-trend` | Auto DB — xu hướng chất lượng | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-1 | `/p2/analysis` | Tổng quan phân tích | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 3 |
| SRD-ANALYSIS-2 | `/p2/analysis/hub` | Trung tâm phân tích theo tầng | MANAGER, ANALYST | Đã nối API | 1 |
| SRD-ANALYSIS-3 | `/p2/analysis/basic` | Phân tích cơ bản | MANAGER, ANALYST, OPERATOR | Đã nối API | 3 |
| SRD-ANALYSIS-4 | `/p2/analysis/intermediate` | Phân tích trung cấp | MANAGER, ANALYST | Đã nối API | 2 |
| SRD-ANALYSIS-5 | `/p2/analysis/advanced` | Phân tích nâng cao | MANAGER, ANALYST | Đã nối API | 4 |
| SRD-ANALYSIS-6 | `/p2/analysis/runs/[id]` | Chi tiết lần phân tích | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-7 | `/p2/analysis/scope` | Phạm vi phân tích | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-8 | `/p2/frameworks` | Khung phân tích — tổng quan | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-9 | `/p2/frameworks/swot` | Khung SWOT | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-10 | `/p2/frameworks/6w` | Khung 6W | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-11 | `/p2/frameworks/2h` | Khung 2H | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-12 | `/p2/frameworks/fishbone-ishikawa` | Khung Fishbone | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-13 | `/p2/frameworks/mom-yoy-analysis` | Khung MoM/YoY | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-14 | `/p2/frameworks/custom-analyst` | Khung tuỳ biến | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-15 | `/p2/charts/picker` | Chọn biểu đồ | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-16 | `/p2/charts/categories` | Biểu đồ theo loại | MANAGER, ANALYST, OPERATOR, VIEWER | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-17 | `/p2/dashboard/overview` | Trang chủ doanh nghiệp | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 8 |
| SRD-ANALYSIS-18 | `/p2/dashboard/customize` | Tuỳ chỉnh dashboard | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-19 | `/p2/insights/list` | Tất cả insight | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-20 | `/p2/insights/generate` | Tạo insight | MANAGER, ANALYST | Nối một phần | 1 |
| SRD-ANALYSIS-21 | `/p2/insights/id-detail` | Chi tiết insight | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-22 | `/p2/maturity` | Bản đồ sức khoẻ doanh nghiệp | MANAGER, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-23 | `/p2/economics` | Giá trị AI — NOV và ROI | MANAGER | Đã nối API | 3 |
| SRD-AI-1 | `/p2/settings/ai` | Cài đặt AI | MANAGER | Đã nối API | 5 |
| SRD-AI-2 | `/p2/insights/knowledge-base` | Knowledge Base (kho tri thức) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-AI-3 | `/p2/dashboard/overview` | Bảng điều khiển — cột Trợ lý Kaori | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-AI-4 | `/platform/llm-config` | Cấu hình tham số AI | SUPER_ADMIN, ADMIN | Đã nối API | 2 |
| SRD-DOCS-1 | `/p2/documents` | Kho tài liệu | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 27 |
| SRD-DOCS-2 | `/p2/document-templates` | Quản lý mẫu loại tài liệu | MANAGER | Đã nối API | 4 |
| SRD-DOCS-3 | `/p2/contracts` | Hợp đồng | MANAGER, OPERATOR | Đã nối API | 6 |
| SRD-DOCS-4 | `/p2/approvals` | Duyệt & Phân quyền | MANAGER, approver | Đã nối API | 9 |
| SRD-DOCS-5 | `/p2/dossiers` | Bộ hồ sơ gọi vốn | MANAGER | Đã nối API | 3 |
| SRD-DOCS-6 | `/p2/dossiers/[id]` | Chi tiết bộ hồ sơ | MANAGER | Đã nối API | 6 |
| SRD-WORKFLOW-1 | `/p2/workflows` | Tất cả workflow | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 4 |
| SRD-WORKFLOW-2 | `/p2/workflows/hub` | Tất cả workflow (đường dẫn thứ hai) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 4 |
| SRD-WORKFLOW-3 | `/p2/workflows/new` | Tạo workflow trống | MANAGER, OPERATOR | Đã nối API | 2 |
| SRD-WORKFLOW-4 | `/p2/workflows/[id]` | Chi tiết workflow và builder | MANAGER, OPERATOR, ANALYST | Đã nối API | 29 |
| SRD-WORKFLOW-5 | `/p2/workflows/detail` | Chi tiết workflow (đường dẫn cũ) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-WORKFLOW-6 | `/p2/workflows/id-test` | Chạy thử workflow | MANAGER, OPERATOR | Bản dựng tĩnh | 0 |
| SRD-WORKFLOW-7 | `/p2/departments` | Phòng ban | MANAGER | Đã nối API | 2 |
| SRD-WORKFLOW-8 | `/p2/departments/[deptId]/workflows` | Workflow của phòng ban | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-WORKFLOW-9 | `/p2/templates/industries` | Thư viện mẫu theo ngành | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-WORKFLOW-10 | `/p2/onboarding/bootstrap-preview` | Xem trước bootstrap theo ngành | MANAGER | Đã nối API | 2 |
| SRD-DECISION-1 | `/p2/decisions` | Nhật ký quyết định | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-DECISION-2 | `/p2/decisions/log` | Nhật ký quyết định (đường dẫn cũ) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-DECISION-3 | `/p2/decisions/[id]` | Chi tiết quyết định và ghi đè | MANAGER, OPERATOR, ANALYST | Đã nối API | 5 |
| SRD-DECISION-4 | `/p2/decisions/id` | Chi tiết quyết định (bản mẫu cũ) | Không dùng cho người dùng cuối | Bản dựng tĩnh | 0 |
| SRD-DECISION-5 | `/p2/risks` | Sổ đăng ký rủi ro | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-6 | `/p2/risks/[riskId]` | Chi tiết rủi ro | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-7 | `/p2/risks/export` | Xuất sổ rủi ro | MANAGER, ANALYST | Đã nối API | 0 |
| SRD-DECISION-8 | `/p2/alerts` | Cảnh báo: lịch sử và quy tắc | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-9 | `/p2/alerts/detail` | Chi tiết cảnh báo | MANAGER, OPERATOR | Bản dựng tĩnh | 0 |
| SRD-DECISION-10 | `/p2/strategy` | Tổng quan chiến lược | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-11 | `/p2/strategy/okr` | OKR theo quý | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-12 | `/p2/strategy/timeline` | Lộ trình chiến lược | MANAGER | Bản dựng tĩnh | 0 |
| SRD-DECISION-13 | `/p2/strategy/review-meeting` | Họp đánh giá chiến lược | MANAGER | Bản dựng tĩnh | 0 |
| SRD-DECISION-14 | `/p2/reports/hub` | Trung tâm báo cáo | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DECISION-15 | `/p2/reports/auto` | Báo cáo tự động | MANAGER, ANALYST | Nối một phần | 1 |
| SRD-DECISION-16 | `/p2/reports/builder` | Trình dựng báo cáo | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DECISION-17 | `/p2/reports/template` | Thư viện mẫu báo cáo | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DECISION-18 | `/p2/reports/distribution` | Phân phối báo cáo | MANAGER | Đã nối API | 4 |
| SRD-CUSTOMER-1 | `/p2/customers` | Danh sách khách hàng | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-2 | `/p2/customers/[id]` | Chi tiết khách hàng | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-3 | `/p2/vendors` | Danh sách nhà cung cấp | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-4 | `/p2/vendors/[id]` | Chi tiết nhà cung cấp | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-5 | `/p2/contracts/partners` | Hợp đồng đối tác | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-CUSTOMER-6 | `/p2/customers/at-risk` | Khách hàng có rủi ro và North Star | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-CUSTOMER-7 | `/p2/cs/inbox` | Hộp thư ticket CSKH | OPERATOR | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-8 | `/p2/cs/tickets/[id]` | Chi tiết ticket CSKH | OPERATOR | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-9 | `/p2/cs/nps` | Bảng NPS và follow-up | MANAGER, VIEWER | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-10 | `/p2/cs/refunds` | Hàng chờ duyệt hoàn tiền | MANAGER, OPERATOR | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-11 | `/p2/cs/churn-save` | Không gian giữ chân khách hàng | OPERATOR | Bản dựng tĩnh | 0 |
| SRD-COMPLIANCE-1 | `/p2/compliance` | Tuân thủ EU AI Act | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-COMPLIANCE-2 | `/p2/authz/audits` | Nhật ký phân quyền | MANAGER | Bản dựng tĩnh | 0 |
## Trang của frontend chưa có đặc tả

Còn **42** trang chưa có trong đặc tả màn hình:

`/login`, `/p2/about`, `/p2/authz/abac-builder`, `/p2/authz/custom-role`, `/p2/authz/rbac`, `/p2/authz/simulate`, `/p2/branding`, `/p2/branding/email`, `/p2/charts`, `/p2/dashboard`, `/p2/insights`, `/p2/org-tree`, `/p2/settings`, `/p2/subscription/quota-screen`, `/p2/subscription/upgrade`, `/p2/users/id-detail`, `/p2/users/invite`, `/p2/users/manager`, `/platform`, `/platform/admins`, `/platform/admins/[id]`, `/platform/admins/[id]/reset-password`, `/platform/admins/invite`, `/platform/billing`, `/platform/billing/enterprises/[id]`, `/platform/billing/export`, `/platform/billing/overview`, `/platform/billing/quota`, `/platform/login`, `/platform/login/mfa`, `/platform/security`, `/platform/security/mfa`, `/platform/security/sessions`, `/platform/workspaces`, `/platform/workspaces/[id]`, `/platform/workspaces/[id]/audit`, `/platform/workspaces/[id]/billing`, `/platform/workspaces/[id]/edit`, `/platform/workspaces/[id]/keys`, `/platform/workspaces/[id]/members`, `/platform/workspaces/new`, `/register`