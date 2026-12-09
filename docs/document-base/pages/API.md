---
code: API
title: "Danh mục API"
doc_type: registry
version: 0.4.0
status: in_review
updated: 2026-11-24
source: docs/source/pages/contracts/API.md
hash: sha256:0bf08aac08e9a34d24be9ab877f2ef082946eaa8e7f0477a7e8be2ae83b63ee9
---

# Danh mục API

Hợp đồng giữa frontend và backend. Danh sách đọc từ đặc tả OpenAPI mà chính các service sinh ra (`docs/api-specs/`), nên luôn khớp với mã đang chạy. Mỗi phân hệ có một tài liệu API riêng.

Quy ước chung: đường dẫn gốc `/api/v1`; xác thực bằng JWT trong header `Authorization: Bearer`; tenant lấy từ JWT, không nhận từ request (K-12); lỗi theo RFC 7807 (K-14, xem [ERR-LOG](ERR-LOG.md)); mọi POST thay đổi dữ liệu mang `Idempotency-Key` (K-13).

| Service hiện tại | Số endpoint | Số nhóm |
|---|---|---|
| AI Orchestrator | 294 | 51 |
| Data Pipeline | 28 | 9 |
| **Tổng** | 322 | 60 |
## API theo phân hệ

| Mã | Tài liệu | Phiên bản | Trạng thái |
|---|---|---|---|
| [API-IDENTITY](API-IDENTITY.md) | API: Định danh và truy cập | 0.2.0 | Đang duyệt |
| [API-ORG](API-ORG.md) | API: Tổ chức doanh nghiệp | 0.2.0 | Đang duyệt |
| [API-DATA](API-DATA.md) | API: Dữ liệu và pipeline | 0.1.0 | Đang duyệt |
| [API-ANALYSIS](API-ANALYSIS.md) | API: Phân tích và insight | 0.1.0 | Đang duyệt |
| [API-AI](API-AI.md) | API: Trợ lý AI và cửa LLM | 0.1.0 | Đang duyệt |
| [API-DOCS](API-DOCS.md) | API: Tài liệu, hợp đồng và phê duyệt | 0.1.0 | Đang duyệt |
| [API-WORKFLOW](API-WORKFLOW.md) | API: Quy trình | 0.1.0 | Đang duyệt |
| [API-DECISION](API-DECISION.md) | API: Quyết định, rủi ro, chiến lược và báo cáo | 0.1.0 | Đang duyệt |
| [API-CUSTOMER](API-CUSTOMER.md) | API: Khách hàng và đối tác | 0.1.0 | Đang duyệt |
| [API-COMPLIANCE](API-COMPLIANCE.md) | API: Tuân thủ và kiểm toán | 0.1.0 | Đang duyệt |
| [API-PLATFORM](API-PLATFORM.md) | API: Quản trị nền tảng | 0.2.0 | Đang duyệt |
| [API-RIVALS](API-RIVALS.md) | API: Phân tích đối thủ | 0.1.0 | Đang duyệt |
## Nhóm API chưa gán phân hệ

| Nhóm API chưa gán phân hệ | Số endpoint |
|---|---|
| `(không tag)` | 5 |
| `Admin` | 2 |
| `Adoption` | 1 |
| `Agent Studio Builder` | 1 |
| `Agents` | 2 |
| `CDFL Planner` | 1 |
| `Corporate Tree` | 11 |
| `Enterprise Users` | 2 |
| `Health` | 1 |
| `Industry Compare (RAG)` | 1 |
| `Observability` | 6 |
| `Process Mining` | 9 |
| `ROI Billing` | 7 |
| `Role Templates` | 2 |
| `SSO` | 3 |
| `Strategy & AI` | 3 |
| `Workflow` | 1 |
:::warning Chưa có trong sổ
Hai service Java (api-gateway, auth-service) đã gỡ khỏi dự án ngày 23/11/2026 ([BASE](BASE.md) D11); đăng nhập và quản trị nay ở backend Rust. llm-gateway và notification-service chưa xuất đặc tả OpenAPI vào `docs/api-specs/`, nên endpoint của chúng (đăng nhập, quản trị nền tảng, suy luận LLM, gửi thông báo) chưa nằm trong sổ này. Bản Rust sinh một đặc tả duy nhất cho toàn bộ backend.
:::
