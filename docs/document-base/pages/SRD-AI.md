---
code: SRD-AI
title: "Đặc tả màn hình: Trợ lý AI và cửa LLM"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/AI.json
hash: sha256:a366bef2a48c5255f97917d269e77f1d38d3f33d42f377f8dd58460c26c6e505
---

# Đặc tả màn hình: Trợ lý AI và cửa LLM

| Mục | Nội dung |
|---|---|
| Phân hệ | Trợ lý AI và cửa LLM (AI) |
| Tài liệu liên quan | [PRD-AI](PRD-AI.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-AI-1 | `/p2/settings/ai` | Cài đặt AI | MANAGER | Đã nối API | 5 |
| SRD-AI-2 | `/p2/insights/knowledge-base` | Knowledge Base (kho tri thức) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-AI-3 | `/p2/dashboard/overview` | Bảng điều khiển — cột Trợ lý Kaori | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-AI-4 | `/platform/llm-config` | Cấu hình tham số AI | SUPER_ADMIN, ADMIN | Đã nối API | 2 |
## Đặc tả từng màn hình

### SRD-AI-1 · Cài đặt AI

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/settings/ai` |
| Tác nhân | MANAGER |
| Mục tiêu | Chọn động cơ AI, nhập khoá vendor, đặt ngân sách tháng và chạy thử một câu. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /ai-preferences`<br>`PUT /ai-preferences`<br>`POST /ai-preferences/keys/{provider_key}`<br>`DELETE /ai-preferences/keys/{provider_key}`<br>`POST /ai-preferences/test` |
| Use case | UC-AI-02, UC-AI-03 |
| Ghi chú | Component: frontend/components/p2/templates/fnew-settings-ai.tsx. Trong repo hiện tại tệp trang nằm ở frontend/app/(app)/settings/ai/page.tsx và sidebar trỏ tới /settings/ai. |

### SRD-AI-2 · Knowledge Base (kho tri thức)

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/insights/knowledge-base` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Duyệt, tìm kiếm ngữ nghĩa và thêm tri thức riêng của doanh nghiệp. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /knowledge-base/documents`<br>`POST /knowledge-base/documents`<br>`POST /knowledge-base/search` |
| Use case | UC-AI-04, UC-AI-05 |
| Ghi chú | Component: frontend/components/p2/templates/28-insight-knowledge-base.tsx, gọi qua knowledgeApi trong frontend/lib/api/client.ts. |

### SRD-AI-3 · Bảng điều khiển — cột Trợ lý Kaori

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/dashboard/overview` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Hỏi trợ lý ngay trên trang chủ và nhận câu trả lời theo dòng. |
| Hiện trạng | Đã nối API |
| API dùng | `POST /chat/enterprise/stream` |
| Use case | UC-AI-01 |
| Ghi chú | Chỉ cột trợ lý (frontend/components/p2/nexus/assistant-rail.tsx) thuộc phân hệ này; phần còn lại của trang thuộc phân hệ bảng điều khiển. Ngăn kéo ChatPanel chỉ gắn ở khung giao diện cũ, không gắn trong khung /p2. |

### SRD-AI-4 · Cấu hình tham số AI

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/llm-config` |
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Xem và sửa các tham số AI cấp nền tảng. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /platform/llm/config`<br>`PATCH /platform/llm/config/{config_key}` |
| Use case | UC-AI-07 |
| Ghi chú | Client: frontend/lib/api/llm-config.ts. |
