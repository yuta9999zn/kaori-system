---
code: INV
title: "Bất biến hệ thống (K-1 tới K-26)"
doc_type: architecture
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/architecture/INV.md
hash: sha256:8c5c84e293918be8dc27732b27b8e29c540e74fbd80de9192509f41e61a5e333
---

# Bất biến hệ thống (K-1 tới K-26)

Hai mươi sáu điều không bao giờ được phá, dù viết bằng ngôn ngữ nào. Bản xây lại bằng Rust ([REBUILD-RUST](REBUILD-RUST.md)) phải giữ nguyên toàn bộ, và mỗi bất biến phải có ít nhất một kiểm thử tự động mang đúng mã của nó.

| Mã | Bất biến | Vì sao |
|---|---|---|
| K-1 | **Mọi truy vấn lọc theo tenant** — Mọi SELECT lọc `WHERE tenant_id = $1` (hoặc `enterprise_id`); RLS được ép qua GUC của `acquire_for_tenant`. | Cách ly multi-tenant (ADR-0013). |
| K-2 | **Bronze chỉ ghi thêm** — Bảng Bronze là append-only: không UPDATE, không DELETE. | Nguồn sự thật bất biến, phát lại được. |
| K-3 | **Mọi lượt gọi LLM đi qua llm-gateway** — Không service nào gọi thẳng SDK của nhà cung cấp mô hình. | Quản trị chi phí, consent và drift tại một chokepoint. |
| K-4 | **AI ngoài chỉ khi có consent** — Qwen local là mặc định. Vendor ngoài cần `consent_external=True` của tenant và `prefer_external=True` của từng lượt gọi. `data_residency_strict` thắng consent. OCR và embedding từ chối consent ngoài hoàn toàn. | Quyền riêng tư và chi phí (ADR-0015). |
| K-5 | **Che PII trước mọi lượt gọi ra ngoài** — Email, số điện thoại, số giấy tờ, họ tên được thay bằng nhãn trước khi gửi vendor; khôi phục khi nhận trả lời. | Dữ liệu cá nhân không rời hệ thống. |
| K-6 | **Ghi audit mọi quyết định tự động** — Mỗi quyết định do máy đưa ra có một dòng trong `decision_audit_log`. | Truy vết được quyết định. |
| K-7 | **Claim của JWT chuyển thành header X-*** — Gateway chuyển `enterprise_id`, `user_id`, `role`, `tenant_id` xuống mọi service qua header tin cậy. | Service không tự giải mã token. |
| K-8 | **Pipeline idempotent theo dấu vân tay** — Mỗi tệp tải lên có băm SHA-256; cùng tệp thì bỏ qua lần chạy trùng. | Chạy lại an toàn. |
| K-9 | **Không dùng FLOAT cho tiền và tỉ lệ** — `NUMERIC(5,4)` cho tỉ lệ, `NUMERIC(14,4)` cho tiền. | Độ chính xác. |
| K-10 | **Một câu hỏi, một khung phân tích chính** — Mỗi câu hỏi dùng một framework chính, có thể thêm một framework phụ. | Kết quả không tự mâu thuẫn. |
| K-11 | **Đơn vị tính cước là khách hàng duy nhất** — `COUNT(DISTINCT customer_external_id)` mỗi tháng. | Chống lách bằng cách chia lô. |
| K-12 | **tenant_id chỉ lấy từ JWT** — Không nhận `tenant_id` qua query string, body hay header do client gửi. | Chống IDOR. |
| K-13 | **Idempotency-Key cho mọi POST thay đổi dữ liệu** — Tầng API giữ khoá trong Redis 24 giờ; mỗi node workflow có bản ghi `idempotency_records` 7 ngày. | Thử lại không tạo bản ghi trùng (ADR-0014). |
| K-14 | **Lỗi theo RFC 7807** — Mọi lỗi trả `application/problem+json`. | Xử lý lỗi nhất quán. |
| K-15 | **MCP tool: phân quyền theo tenant và ghi audit** — Mỗi lượt gọi MCP tool kiểm quyền theo tenant và ghi nhật ký. | Chặn lộ dữ liệu chéo tenant qua MCP. |
| K-16 | **Chat tool không nhận danh tính từ tham số** — `tenant_id`, `user_id`, `workspace_id` chỉ lấy từ `ToolContext` (JWT), không từ tham số do mô hình sinh. | Cùng tinh thần K-12, áp cho tool calling. |
| K-17 | **Mỗi node workflow khai side_effect_class** — Một trong `pure`, `read_only`, `write_idempotent`, `write_non_idempotent`, `external`. | Chọn đúng chính sách retry và saga compensation (ADR-0014). |
| K-18 | **Vault là kho bí mật duy nhất** — Từ Phase 1.5, profile production không đọc bí mật từ biến môi trường. | Xoay khoá tập trung, audit từng lần truy cập. |
| K-19 | **OpenTelemetry bắt buộc, span mang tenant_id** — Mọi span có thuộc tính `tenant_id`. | Tìm trace theo tenant, phát hiện rò rỉ. |
| K-20 | **Ghim phiên bản LLM theo workflow** — Workflow khai `model` và `version`; không tự nâng cấp vendor âm thầm. | Kiểm soát drift, tái lập được kết quả (ADR-0015). |
| K-21 | **Bảng mới dùng UUIDv7, mã công khai dùng ULID** — Khoá chính `DEFAULT gen_uuid_v7()`; mã lộ ra ngoài `TEXT(26) DEFAULT gen_ulid()`. Cột UUIDv4 cũ giữ nguyên. | Tính cục bộ của B-tree, mã gọn trên URL (ADR-0029). |
| K-22 | **Phân loại rủi ro theo EU AI Act** — Mỗi AI-use mang `risk_tier` (prohibited, high, limited, minimal). `prohibited` bị chặn khi publish và khi chạy. | EU AI Act Điều 5 và 9 (ADR-0041). |
| K-23 | **Con người giám sát workflow rủi ro cao** — Workflow `risk_tier=high` phải được người duyệt trước khi chạy node có `side_effect_class` là `write_non_idempotent` hoặc `external`. | EU AI Act Điều 14. |
| K-24 | **Công bố nội dung do AI sinh** — Mọi đầu ra sinh bởi AI mang khối `disclosure` máy đọc được; chatbot tự nhận là AI. | EU AI Act Điều 50. |
| K-25 | **Model card cho mỗi mô hình và phiên bản** — Mỗi cặp `model + version` có model card kiểu Annex IV rút gọn; thiếu thì ghi nhận và gắn cờ, không chặn cứng. | EU AI Act Điều 11. |
| K-26 | **Giám sát sau khi đưa vào dùng và kiểm thiên lệch** — Sổ sự cố `ai_incident` (mức `serious` phải báo cáo) và kiểm bias ở cổng chất lượng Stage 4. | EU AI Act Điều 72, 73 và 10. |