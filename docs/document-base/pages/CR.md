---
code: CR
title: "Sổ change request"
doc_type: business
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/business/CR.md
hash: sha256:136475cadb889d605c5e996743b0b416b89053a6a489dbc7b4d373d5a64e6859
---

# Sổ change request

Mỗi thay đổi về phạm vi, nghiệp vụ hoặc kiến trúc được ghi một mã CR: thay đổi gì, vì sao, ai quyết định. Tài liệu khác nhắc tới thay đổi bằng mã.

| Mã | Ngày | Thay đổi | Nội dung và lý do | Người quyết định | Trạng thái |
|---|---|---|---|---|---|
| CR-001 | 2026-11-22 | **Chỉ giữ giao diện doanh nghiệp ver 2** | Xoá giao diện ver 1; /p2 là cổng doanh nghiệp duy nhất. Bốn nhóm trang chỉ ver 1 có được chuyển sang /p2. Lý do: hai cổng trùng tính năng gây nhầm lẫn. | Product Owner | Đã làm (PR #458) |
| CR-002 | 2026-11-22 | **Xây lại backend bằng Rust, frontend Next.js** | Bỏ toàn bộ mã Java và Python của sáu service. Lý do: một ngôn ngữ, một tiến trình, bất biến ép bằng trình biên dịch. | Product Owner | Đang làm (lát S0) |
| CR-003 | 2026-11-22 | **Hoãn phần phân tích** | Các động cơ phân tích viết bằng Python được xây sau. Trong lúc hoãn, endpoint phân tích trả lỗi có mã rõ ràng. | Product Owner | Đã chốt |
| CR-004 | 2026-11-22 | **Bộ tài liệu một nguồn, hai bản đọc** | Dựng hệ tài liệu kdocs theo chuẩn của dự án Social Learning: tiếng Việt, giữ thuật ngữ tiếng Anh, có chú giải khi rê chuột; đủ các loại tài liệu từ BRD tới kiểm thử. | Product Owner | Đang làm |
| CR-005 | 2026-11-22 | **Chốt năm lựa chọn của bản Rust** | Cùng repo trong backend/; một tiến trình; bỏ Kafka; gộp migration; phân tích bằng Rust khi tới lượt. | Product Owner | Đã chốt |
| CR-006 | 2026-11-22 | **Kiến trúc sẵn sàng cho cloud, chưa cần cloud** | Chưa triển khai AWS. Kiến trúc phải để khi có AWS thì triển khai nhanh: scale lớn, phục vụ doanh nghiệp có trụ sở và chi nhánh trong và ngoài nước; có hệ thống log và xử lý exception. | Product Owner | Đang làm |
| CR-007 | 2026-11-22 | **Đồng ý chính sách trước khi có tài khoản** | Mọi tài khoản đăng ký vào hệ thống phải có bản chính sách, và người dùng phải đồng ý thì mới đăng ký và đăng nhập được. Áp dụng cho tài khoản tự đăng ký, được mời, đăng nhập một lần và nhân viên Kaori. Lý do: yêu cầu của pháp luật về bảo vệ dữ liệu cá nhân và để khách tin giao dữ liệu. | Product Owner | Đã có đặc tả, chưa cài đặt |
## Cách ghi một change request

1. Thêm một mục vào `docs/source/data/changes.json` với mã kế tiếp.
2. Sửa các tài liệu và dữ liệu bị ảnh hưởng.
3. Chạy `kdocs sync` với thông điệp nêu mã CR.
4. Product Owner duyệt các tài liệu đã đổi phiên bản.
