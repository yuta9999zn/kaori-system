---
code: API
title: "Danh mục API"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/contracts/API.md
hash: sha256:abc46dfccccd8c236c3a1d3df7d6d343c53c64280d6739d16c19be43b309c803
---

# Danh mục API

Hợp đồng giữa frontend và backend. Danh sách đọc từ đặc tả OpenAPI mà chính các service sinh ra (`docs/api-specs/`), nên luôn khớp với mã đang chạy.

Quy ước chung: đường dẫn gốc `/api/v1`; xác thực bằng JWT trong header `Authorization: Bearer`; tenant lấy từ JWT, không nhận từ request (K-12); lỗi theo RFC 7807 (K-14); mọi POST thay đổi dữ liệu mang `Idempotency-Key` (K-13).

| Tài liệu | Service | Số endpoint | Số nhóm |
|---|---|---|---|
| [API-ORCH](API-ORCH.md) | AI Orchestrator | 294 | 51 |
| [API-PIPE](API-PIPE.md) | Data Pipeline | 28 | 9 |
:::warning Chưa có trong sổ
Hai service Java (api-gateway, auth-service), llm-gateway và notification-service chưa xuất đặc tả OpenAPI vào `docs/api-specs/`, nên endpoint của chúng (đăng nhập, quản trị nền tảng, suy luận LLM, gửi thông báo) chưa nằm trong sổ này. Bản Rust sinh một đặc tả duy nhất cho toàn bộ backend.
:::
