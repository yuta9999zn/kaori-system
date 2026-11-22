---
code: TEST-API
title: "Kiểm thử API và hợp đồng"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-API.md
hash: sha256:6f81dbbb3feef9a748c675fa6847f56f41a1f7da909210257901206e7730c6bb
---

# Kiểm thử API và hợp đồng

## 1. Mục đích

Frontend và backend được viết riêng; hợp đồng giữa hai bên là đặc tả OpenAPI ([API](API.md)). Kiểm thử API bảo đảm backend làm đúng đặc tả, và bản Rust làm đúng điều backend cũ đã làm.

## 2. Mỗi endpoint được kiểm

| Ca | Kỳ vọng |
|---|---|
| Thành công | Mã trạng thái và hình dạng phản hồi khớp đặc tả |
| Chưa đăng nhập | 401, `problem+json`, lớp `unauthenticated` |
| Sai vai trò | 403, lớp `forbidden` |
| Tài nguyên của tenant khác | 404, không tiết lộ sự tồn tại |
| Dữ liệu sai | 422 kèm danh sách trường |
| Gửi lại với cùng Idempotency-Key (endpoint ghi) | Kết quả như lần đầu, không tạo bản ghi mới |

## 3. So sánh hai hệ trong lúc chuyển đổi

Trong vòng "song song" của mỗi lát cắt ([ROLLOUT](ROLLOUT.md) mục 3), cùng một bộ request được gửi tới backend cũ và backend Rust; phản hồi được so theo hình dạng và theo giá trị nghiệp vụ. Khác biệt có chủ đích (ví dụ định dạng lỗi mới) được liệt kê và duyệt.

## 4. Phát hiện lệch hợp đồng

- Đặc tả OpenAPI sinh từ mã; CI báo lỗi khi đặc tả trong repo khác đặc tả vừa sinh.
- Kiểu TypeScript của frontend sinh từ đặc tả; frontend không biên dịch được khi dùng trường không còn tồn tại.
- Sổ API của bộ tài liệu đọc từ đặc tả; lệnh kiểm của bộ tài liệu báo khi sổ đã cũ.
