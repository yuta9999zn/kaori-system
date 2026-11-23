---
code: API
title: "Danh mục API"
doc_type: registry
section: 4
order: 10
---
Hợp đồng giữa frontend và backend. Danh sách đọc từ đặc tả OpenAPI mà chính các service sinh ra (`docs/api-specs/`), nên luôn khớp với mã đang chạy. Mỗi phân hệ có một tài liệu API riêng.

Quy ước chung: đường dẫn gốc `/api/v1`; xác thực bằng JWT trong header `Authorization: Bearer`; tenant lấy từ JWT, không nhận từ request (K-12); lỗi theo RFC 7807 (K-14, xem [[page:ERR-LOG]]); mọi POST thay đổi dữ liệu mang `Idempotency-Key` (K-13).

{{macro:api-summary}}

## API theo phân hệ

{{macro:children}}

## Nhóm API chưa gán phân hệ

{{macro:coverage kind=tags}}

:::warning Chưa có trong sổ
Hai service Java (api-gateway, auth-service) đã gỡ khỏi dự án ngày 23/11/2026 ([[page:BASE]] D11); đăng nhập và quản trị nay ở backend Rust. llm-gateway và notification-service chưa xuất đặc tả OpenAPI vào `docs/api-specs/`, nên endpoint của chúng (đăng nhập, quản trị nền tảng, suy luận LLM, gửi thông báo) chưa nằm trong sổ này. Bản Rust sinh một đặc tả duy nhất cho toàn bộ backend.
:::
