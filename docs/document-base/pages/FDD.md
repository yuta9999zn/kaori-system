---
code: FDD
title: "Thiết kế chức năng theo phân hệ (FDD)"
doc_type: fdd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/business/FDD.md
hash: sha256:eab9e6668a513e69edd718046d0ad8edb13c6eeb7d75569a88789a8d9c1827cb
---

# Thiết kế chức năng theo phân hệ (FDD)

Mỗi phân hệ có một tài liệu thiết kế chức năng: mục đích và phạm vi, quy trình nghiệp vụ, vai trò, phân rã chức năng, quy tắc, dữ liệu, use case, bản đồ màn hình và câu hỏi mở. Dữ liệu của mỗi phân hệ nằm ở `docs/source/data/modules/<MÃ>.json`; mọi chỗ dẫn nguồn trong đó được công cụ đối chiếu với mã nguồn thật.

## Các phân hệ

| Mã | Phân hệ | Phân hệ làm gì | Yêu cầu | Use case | Màn hình | Tài liệu |
|---|---|---|---|---|---|---|
| **IDENTITY** | Định danh và truy cập | Phân hệ xác thực người dùng doanh nghiệp và nhân viên Kaori (mật khẩu, MFA TOTP, lời mời), cấp và kiểm JWT EdDSA, kiểm phiên ở mỗi request, phân quyền theo vai ở từng pháp nhân và quản lý sự đồng ý chính sách. Mã ở crate `kaori-auth` của nền Rust, route `/api/v1/auth/*`; màn hình của khuôn mới dựng ở bước B6 (BASE 12.3), giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào. | 43 | 10 | 0 | [FDD-IDENTITY](FDD-IDENTITY.md) · [PRD-IDENTITY](PRD-IDENTITY.md) · [SRD-IDENTITY](SRD-IDENTITY.md) · [ENT-IDENTITY](ENT-IDENTITY.md) · [API-IDENTITY](API-IDENTITY.md) · [TC-IDENTITY](TC-IDENTITY.md) |
| **ORG** | Tổ chức doanh nghiệp | Phân hệ phía doanh nghiệp quản lý người dùng của pháp nhân (xem, mời, thu hồi quyền), danh mục quyền theo vai và onboarding phía khách sau khi Kaori dựng cơ cấu (BASE D13). Mã ở `kaori-admin` (`org.rs`, `invite.rs`) và `kaori-server` (danh mục quyền), route `/api/v1/org/*`; màn hình của khuôn mới dựng ở bước B6, giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào. | 31 | 6 | 0 | [FDD-ORG](FDD-ORG.md) · [PRD-ORG](PRD-ORG.md) · [SRD-ORG](SRD-ORG.md) · [ENT-ORG](ENT-ORG.md) · [API-ORG](API-ORG.md) · [TC-ORG](TC-ORG.md) |
| **DATA** | Dữ liệu và pipeline | Phân hệ nhận file dữ liệu bảng của doanh nghiệp, lưu bản gốc ở Bronze, nhận diện cột, làm sạch thành Silver, chấm điểm chất lượng và tổng hợp Gold. Người dùng đi qua wizard 5 bước, xem lại lịch sử chạy, dấu vết làm sạch và tải dữ liệu đã sạch về máy. | 25 | 8 | 18 | [FDD-DATA](FDD-DATA.md) · [PRD-DATA](PRD-DATA.md) · [SRD-DATA](SRD-DATA.md) · [ENT-DATA](ENT-DATA.md) · [API-DATA](API-DATA.md) · [TC-DATA](TC-DATA.md) |
| **ANALYSIS** | Phân tích và insight | Phân hệ chạy các mẫu phân tích trên dữ liệu Silver (thống kê, chuỗi thời gian, phân nhóm, dự báo rời bỏ, hồi quy), sinh khung phân tích bằng LLM (SWOT, 6W, 2H, Fishbone) và trình bày kết quả thành biểu đồ, trang chủ, insight, bản đồ sức khoẻ doanh nghiệp và giá trị AI (NOV). Mỗi kết quả đi kèm chẩn đoán độ tin cậy. | 25 | 8 | 23 | [FDD-ANALYSIS](FDD-ANALYSIS.md) · [PRD-ANALYSIS](PRD-ANALYSIS.md) · [SRD-ANALYSIS](SRD-ANALYSIS.md) · [ENT-ANALYSIS](ENT-ANALYSIS.md) · [API-ANALYSIS](API-ANALYSIS.md) · [TC-ANALYSIS](TC-ANALYSIS.md) |
| **AI** | Trợ lý AI và cửa LLM | Phân hệ gom mọi lời gọi mô hình ngôn ngữ về một cửa duy nhất (llm-gateway) và cung cấp trợ lý hội thoại, kho tri thức, RAG và bộ nhớ cho các phân hệ khác dùng chung. Mặc định mọi suy luận chạy bằng Qwen tại chỗ; vendor bên ngoài chỉ chạy khi doanh nghiệp đồng ý và lời gọi tự yêu cầu. | 25 | 8 | 4 | [FDD-AI](FDD-AI.md) · [PRD-AI](PRD-AI.md) · [SRD-AI](SRD-AI.md) · [ENT-AI](ENT-AI.md) · [API-AI](API-AI.md) · [TC-AI](TC-AI.md) |
| **DOCS** | Tài liệu, hợp đồng và phê duyệt | Phân hệ lưu và tổ chức tài liệu của doanh nghiệp theo thư mục, mẫu loại tài liệu và phiên bản; quản lý hợp đồng nhiều bên có ký nội bộ; cấu hình chuỗi phê duyệt; và phân tích cả bộ hồ sơ gọi vốn để bắt mâu thuẫn giữa các tài liệu. | 24 | 7 | 6 | [FDD-DOCS](FDD-DOCS.md) · [PRD-DOCS](PRD-DOCS.md) · [SRD-DOCS](SRD-DOCS.md) · [ENT-DOCS](ENT-DOCS.md) · [API-DOCS](API-DOCS.md) · [TC-DOCS](TC-DOCS.md) |
| **WORKFLOW** | Quy trình | Phân hệ cho doanh nghiệp mô tả quy trình nghiệp vụ thành workflow gồm các bước và nhánh, bắt đầu từ mẫu theo ngành, rồi chạy workflow đó có kiểm soát: mỗi bước khai báo loại tác động, có cổng phê duyệt của con người, có bù trừ khi lỗi và có lệnh dừng. | 25 | 8 | 10 | [FDD-WORKFLOW](FDD-WORKFLOW.md) · [PRD-WORKFLOW](PRD-WORKFLOW.md) · [SRD-WORKFLOW](SRD-WORKFLOW.md) · [ENT-WORKFLOW](ENT-WORKFLOW.md) · [API-WORKFLOW](API-WORKFLOW.md) · [TC-WORKFLOW](TC-WORKFLOW.md) |
| **DECISION** | Quyết định, rủi ro, chiến lược và báo cáo | Phân hệ ghi lại và cho tra cứu mọi quyết định tự động của hệ thống, cho phép con người ghi đè và đánh dấu đã hành động. Kèm theo là sổ đăng ký rủi ro, quy tắc cảnh báo, OKR theo quý và báo cáo do AI sinh. | 25 | 9 | 18 | [FDD-DECISION](FDD-DECISION.md) · [PRD-DECISION](PRD-DECISION.md) · [SRD-DECISION](SRD-DECISION.md) · [ENT-DECISION](ENT-DECISION.md) · [API-DECISION](API-DECISION.md) · [TC-DECISION](TC-DECISION.md) |
| **CUSTOMER** | Khách hàng và đối tác | Phân hệ giữ hồ sơ khách hàng, nhà cung cấp và hợp đồng với từng bên, đồng thời liệt kê các khách hàng có nguy cơ rời bỏ kèm doanh thu có nguy cơ mất để đội kinh doanh xử lý. Chỉ số North Star của sản phẩm được tính từ chính danh sách này. | 17 | 5 | 11 | [FDD-CUSTOMER](FDD-CUSTOMER.md) · [PRD-CUSTOMER](PRD-CUSTOMER.md) · [SRD-CUSTOMER](SRD-CUSTOMER.md) · [ENT-CUSTOMER](ENT-CUSTOMER.md) · [API-CUSTOMER](API-CUSTOMER.md) · [TC-CUSTOMER](TC-CUSTOMER.md) |
| **COMPLIANCE** | Tuân thủ và kiểm toán | Phân hệ thực thi các kiểm soát theo EU AI Act (phân loại rủi ro AI-use, giám sát của con người, công bố nội dung do AI tạo, model card, sổ sự cố, kiểm tra thiên lệch dữ liệu) và giữ các nhật ký kiểm toán: lời gọi AI, truy cập chéo tenant, khoá mã hoá trường theo tenant. | 24 | 7 | 2 | [FDD-COMPLIANCE](FDD-COMPLIANCE.md) · [PRD-COMPLIANCE](PRD-COMPLIANCE.md) · [SRD-COMPLIANCE](SRD-COMPLIANCE.md) · [ENT-COMPLIANCE](ENT-COMPLIANCE.md) · [API-COMPLIANCE](API-COMPLIANCE.md) · [TC-COMPLIANCE](TC-COMPLIANCE.md) |
| **PLATFORM** | Quản trị nền tảng | Phân hệ cho nhân viên Kaori: đăng nhập cổng quản trị bắt buộc MFA, dựng cơ cấu doanh nghiệp (workspace, pháp nhân, chi nhánh, phòng ban), mời người quản lý đầu tiên, quản lý nhân viên và phân công workspace, đặt lại mật khẩu, phát hành chính sách, xử lý hàng đợi việc nền. Mã ở `kaori-admin` (`platform.rs`, `queue.rs`, lệnh tạo admin đầu tiên), route `/api/v1/platform/*`; màn hình của khuôn mới dựng ở bước B6, giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào. | 42 | 11 | 0 | [FDD-PLATFORM](FDD-PLATFORM.md) · [PRD-PLATFORM](PRD-PLATFORM.md) · [SRD-PLATFORM](SRD-PLATFORM.md) · [ENT-PLATFORM](ENT-PLATFORM.md) · [API-PLATFORM](API-PLATFORM.md) · [TC-PLATFORM](TC-PLATFORM.md) |
| **RIVALS** | Phân tích đối thủ | Theo dõi các quán đối thủ qua số túi đá mỗi ngày: ước tính số khách, xem bảng, xuất Excel, và phân tích ảnh hưởng của thời tiết, ngày lễ Nhật, khuyến mãi lên số đá. | 23 | 8 | 0 | [FDD-RIVALS](FDD-RIVALS.md) · [PRD-RIVALS](PRD-RIVALS.md) · [SRD-RIVALS](SRD-RIVALS.md) · [ENT-RIVALS](ENT-RIVALS.md) · [API-RIVALS](API-RIVALS.md) · [TC-RIVALS](TC-RIVALS.md) |
## Hiện trạng theo phân hệ

| Phân hệ | Tên | Yêu cầu: Đã có | Yêu cầu: Một phần | Yêu cầu: Chưa có | Yêu cầu: Hoãn | Màn hình: đã nối API | Nối một phần | Bản dựng tĩnh |
|---|---|---|---|---|---|---|---|---|
| [FDD-IDENTITY](FDD-IDENTITY.md) | Định danh và truy cập | 13 | 12 | 10 | 8 | 0 | 0 | 0 |
| [FDD-ORG](FDD-ORG.md) | Tổ chức doanh nghiệp | 1 | 8 | 6 | 16 | 0 | 0 | 0 |
| [FDD-DATA](FDD-DATA.md) | Dữ liệu và pipeline | 19 | 3 | 3 | 0 | 12 | 1 | 5 |
| [FDD-ANALYSIS](FDD-ANALYSIS.md) | Phân tích và insight | 20 | 5 | 0 | 0 | 15 | 1 | 7 |
| [FDD-AI](FDD-AI.md) | Trợ lý AI và cửa LLM | 18 | 7 | 0 | 0 | 4 | 0 | 0 |
| [FDD-DOCS](FDD-DOCS.md) | Tài liệu, hợp đồng và phê duyệt | 20 | 3 | 1 | 0 | 6 | 0 | 0 |
| [FDD-WORKFLOW](FDD-WORKFLOW.md) | Quy trình | 16 | 9 | 0 | 0 | 9 | 0 | 1 |
| [FDD-DECISION](FDD-DECISION.md) | Quyết định, rủi ro, chiến lược và báo cáo | 13 | 3 | 9 | 0 | 11 | 1 | 6 |
| [FDD-CUSTOMER](FDD-CUSTOMER.md) | Khách hàng và đối tác | 11 | 0 | 5 | 1 | 6 | 0 | 5 |
| [FDD-COMPLIANCE](FDD-COMPLIANCE.md) | Tuân thủ và kiểm toán | 13 | 10 | 1 | 0 | 1 | 0 | 1 |
| [FDD-PLATFORM](FDD-PLATFORM.md) | Quản trị nền tảng | 5 | 16 | 11 | 10 | 0 | 0 | 0 |
| [FDD-RIVALS](FDD-RIVALS.md) | Phân tích đối thủ | 3 | 18 | 2 | 0 | 0 | 0 | 0 |
| **Tổng** |  | 152 | 94 | 48 | 35 | 64 | 3 | 25 |