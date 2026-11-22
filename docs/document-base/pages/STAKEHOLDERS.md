---
code: STAKEHOLDERS
title: "Các bên liên quan"
doc_type: business
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/business/STAKEHOLDERS.md
hash: sha256:ca2176756822d24cebfc7928640c8694fba8c082cabfa77dc047095d4feb2a23
---

# Các bên liên quan

Ai chịu ảnh hưởng của Kaori, họ cần gì, và mức ảnh hưởng của họ tới sản phẩm. Dùng khi cân nhắc ưu tiên: một yêu cầu phục vụ ai, và ai phải được hỏi ý kiến khi nó thay đổi.

| Mã | Bên liên quan | Nhóm | Mức quan tâm | Mức ảnh hưởng | Cần gì ở Kaori |
|---|---|---|---|---|---|
| STK-001 | **Product Owner** | Người quyết định | Cao | Cao | Định hướng sản phẩm; duyệt tài liệu, change request và các quyết định kiến trúc |
| STK-002 | **Chủ doanh nghiệp, ban giám đốc của khách** | Khách hàng: người mua | Cao | Cao | Biết doanh nghiệp đang ở đâu, quyết định nhanh hơn dựa trên số liệu, thấy giá trị thu được so với chi phí |
| STK-003 | **Quản lý phòng ban (MANAGER)** | Khách hàng: người dùng chính | Cao | Trung bình | Số liệu của phòng mình, cảnh báo sớm, quy trình và tài liệu gọn, duyệt việc nhanh |
| STK-004 | **Nhân viên vận hành (OPERATOR)** | Khách hàng: người dùng | Trung bình | Thấp | Nạp dữ liệu và làm việc theo quy trình mà không cần kiến thức kỹ thuật |
| STK-005 | **Chuyên viên phân tích (ANALYST)** | Khách hàng: người dùng | Cao | Trung bình | Dữ liệu sạch có nguồn gốc, công cụ phân tích minh bạch về phương pháp và độ tin cậy |
| STK-006 | **Người xem (VIEWER)** | Khách hàng: người dùng | Thấp | Thấp | Xem báo cáo và dashboard được chia sẻ |
| STK-007 | **Lãnh đạo tập đoàn, lãnh đạo mảng** | Khách hàng: doanh nghiệp nhiều pháp nhân | Cao | Cao | Xem hợp nhất nhiều pháp nhân và chi nhánh, đúng phạm vi được cấp |
| STK-008 | **Bộ phận công nghệ thông tin và an ninh của khách** | Khách hàng: thẩm định | Trung bình | Cao | Bằng chứng về cách ly dữ liệu, nơi lưu dữ liệu, đăng nhập một lần, nhật ký kiểm toán |
| STK-009 | **Bộ phận pháp chế và tuân thủ của khách** | Khách hàng: thẩm định | Trung bình | Cao | Tuân thủ quy định về dữ liệu cá nhân và về AI; hồ sơ kỹ thuật khi cần |
| STK-010 | **Nhân viên Kaori: quản trị nền tảng, hỗ trợ, chăm sóc khách hàng** | Nội bộ | Cao | Trung bình | Quản lý workspace, gói cước, hạn mức; tra cứu sự cố theo mã lỗi |
| STK-011 | **Đội phát triển và các agent AI viết mã** | Nội bộ | Cao | Trung bình | Tài liệu đã duyệt làm căn cứ; hợp đồng API và bất biến rõ ràng |
| STK-012 | **Nhà cung cấp hạ tầng và mô hình AI** | Bên ngoài | Thấp | Trung bình | Điều khoản sử dụng; hệ thống phải thay được nhà cung cấp mà không viết lại |
## Vai trò trong hệ thống

| Cổng | Vai trò | Ghi chú |
|---|---|---|
| `/p2` | `MANAGER`, `OPERATOR`, `ANALYST`, `VIEWER` | Mỗi doanh nghiệp cần ít nhất một `MANAGER` |
| `/platform` | `SUPER_ADMIN`, `ADMIN`, `SUPPORT`, `CSM` | `SUPER_ADMIN` bắt buộc xác thực nhiều lớp |

Quyền chi tiết theo phân hệ nằm ở mục "Vai trò và quyền" của từng FDD.
