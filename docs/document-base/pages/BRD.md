---
code: BRD
title: "Yêu cầu nghiệp vụ (BRD)"
doc_type: brd
version: 0.10.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/business/BRD.md
hash: sha256:d7693c3b8c96b8658c2f96635b6915271e5308c45bd9fe1c5d37576eb0ef696d
---

# Yêu cầu nghiệp vụ (BRD)

| Mục | Nội dung |
|---|---|
| Sản phẩm | Kaori: nền tảng chuyển đổi số bằng dữ liệu và AI cho doanh nghiệp |
| Căn cứ | [PRINCIPLES](PRINCIPLES.md); các tài liệu BA phiên bản trước ở `docs/ba/`; mã nguồn hiện tại |
| Tài liệu con | [FDD](FDD.md) · [UC](UC.md) · [STAKEHOLDERS](STAKEHOLDERS.md) · [RAID](RAID.md) · [CR](CR.md) · [BA-REVIEW](BA-REVIEW.md) |

## 1. Bối cảnh và mục tiêu

Doanh nghiệp có dữ liệu ở nhiều nơi (bảng tính, phần mềm kế toán, tài liệu giấy và tệp) nhưng không biến được thành quyết định: dữ liệu không sạch, không ai chịu trách nhiệm phân tích, và kết quả phân tích không dẫn tới hành động. [PRINCIPLES](PRINCIPLES.md) mục 2 nêu các nguyên nhân thất bại phổ biến của chuyển đổi số và cách Kaori đáp ứng.

Yêu cầu nghiệp vụ dưới đây đã được đối chiếu với mười một xu hướng chuyển đổi số tới 2030 và tầm nhìn 2045 ở [TRENDS](TRENDS.md) (CR-010). Mỗi yêu cầu ghi xu hướng làm căn cứ ở cột Nguồn.

**Mục tiêu kinh doanh**

| # | Mục tiêu | Đo bằng |
|---|---|---|
| 1 | Doanh nghiệp ra quyết định dựa trên dữ liệu | Doanh thu có nguy cơ mất đã được xử lý (chỉ số North Star) |
| 2 | Rút ngắn thời gian từ dữ liệu thô tới phát hiện dùng được | Thời gian từ lúc tải tệp lên tới lúc có kết quả phân tích |
| 3 | Doanh nghiệp thấy rõ giá trị của chuyển đổi số | Giá trị ròng theo kỳ so với chi phí |
| 4 | Một nền tảng phục vụ được từ doanh nghiệp nhỏ tới tập đoàn nhiều pháp nhân | Số pháp nhân và chi nhánh trên cùng một workspace |
| 5 | Khách tin giao dữ liệu | Không có sự cố lộ dữ liệu giữa các tenant |

## 2. Phạm vi

**Trong phạm vi:** mười một phân hệ ở mục 5; hai cổng web (`/p2` cho doanh nghiệp, `/platform` cho nhân viên Kaori); giao diện năm ngôn ngữ.

**Ngoài phạm vi ở giai đoạn này:** ứng dụng di động; chợ ứng dụng; kết nối trực tiếp tới phần mềm kế toán và bán hàng của bên thứ ba (GAP-024 đề xuất cách làm sau lát dữ liệu).

Các động cơ phân tích vẫn trong phạm vi: chúng phục vụ tiếp trong lúc được xây lại theo bốn lát A1–A4 (CR-009).

## 3. Các bên liên quan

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
## 4. Tổng quan quy trình nghiệp vụ

Vòng chuyển đổi số sáu bước ở [PRINCIPLES](PRINCIPLES.md) mục 3 là quy trình nghiệp vụ cấp cao nhất. Quy trình chi tiết của từng phân hệ nằm ở tài liệu FDD của phân hệ đó.

## 5. Các phân hệ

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
## 6. Yêu cầu nghiệp vụ

| Mã | Yêu cầu | Mô tả | Ưu tiên | Nguồn | Thực hiện ở |
|---|---|---|---|---|---|
| BR-001 | **Đưa dữ liệu rời rạc về một nơi** | Doanh nghiệp nạp được dữ liệu từ tệp bảng tính và tài liệu mà không cần kỹ sư dữ liệu. | Must | PRN-02 | [FDD-DATA](FDD-DATA.md); GAP-024 |
| BR-002 | **Dữ liệu được làm sạch và chấm chất lượng** | Dữ liệu được chuẩn hoá, khử trùng, che dữ liệu cá nhân và chấm điểm chất lượng trước khi dùng. | Must | PRN-02 | [FDD-DATA](FDD-DATA.md); GAP-034 |
| BR-003 | **Phát hiện và đề xuất hành động** | Hệ thống chỉ ra điều đáng chú ý trong dữ liệu và đề xuất hành động cụ thể, kèm mức tin cậy. | Must | PRN-01, PRN-03 | [FDD-ANALYSIS](FDD-ANALYSIS.md), [FDD-AI](FDD-AI.md); GAP-020 |
| BR-004 | **Ghi nhận quyết định và kết quả** | Mỗi quyết định theo đề xuất được ghi lại cùng người quyết định, hành động và kết quả đo được. | Must | PRN-01, PRN-04 | [FDD-DECISION](FDD-DECISION.md); GAP-025 |
| BR-005 | **Số hoá quy trình và phê duyệt** | Quy trình nghiệp vụ được mô hình hoá, chạy và theo dõi được; bước cần duyệt có người duyệt. | Should | PRN-04 | [FDD-WORKFLOW](FDD-WORKFLOW.md); GAP-028 |
| BR-006 | **Quản lý tài liệu và hợp đồng** | Tài liệu của doanh nghiệp có kho lưu, phiên bản, phân loại; hợp đồng có vòng đời và chữ ký. | Should | docs/ba/1.2_BRD_Business_Requirements_Document.md | [FDD-DOCS](FDD-DOCS.md); GAP-026, GAP-027 |
| BR-007 | **Trợ lý AI trả lời dựa trên dữ liệu của doanh nghiệp** | Người dùng hỏi bằng ngôn ngữ tự nhiên và nhận câu trả lời có dẫn nguồn; thiếu nguồn thì hệ thống từ chối. | Should | PRN-03 | [FDD-AI](FDD-AI.md); GAP-019 |
| BR-008 | **Đánh giá mức trưởng thành số** | Doanh nghiệp được đánh giá mức trưởng thành số theo các trục, đối chiếu được với bộ chỉ số DBI và khung trưởng thành quản trị dữ liệu quốc gia khi ban hành; có điểm, khoảng cách so với ngành và lộ trình từng bước. | Should | PRN-07, TRENDS XH-01, XH-02 | [FDD-ANALYSIS](FDD-ANALYSIS.md); GAP-023 |
| BR-009 | **Đo giá trị nền tảng mang lại** | Báo cáo doanh thu giữ được, chi phí tiết kiệm và tỉ suất hoàn vốn theo kỳ, đo theo từng quy trình được số hoá hoặc giao cho AI. | Should | PRN-01, PRN-07, TRENDS XH-04 | [FDD-ANALYSIS](FDD-ANALYSIS.md), [FDD-DECISION](FDD-DECISION.md); GAP-025 |
| BR-010 | **Tổ chức nhiều cấp** | Mô hình hoá tập đoàn, mảng kinh doanh, pháp nhân, chi nhánh, phòng ban; phân quyền theo từng cấp. | Must | PRN-08 | [FDD-ORG](FDD-ORG.md); GAP-009 |
| BR-011 | **Xem hợp nhất theo phạm vi** | Người có thẩm quyền xem số liệu hợp nhất của các pháp nhân trong phạm vi được cấp. | Should | PRN-08 | [FDD-ORG](FDD-ORG.md); GAP-009 |
| BR-012 | **Tuân thủ quy định về AI và dữ liệu** | Phân loại rủi ro của từng cách dùng AI và từng tác tử AI, giám sát của con người, minh bạch, hồ sơ mô hình, sổ sự cố. | Must | PRN-04, PRN-05, TRENDS XH-05 | [FDD-COMPLIANCE](FDD-COMPLIANCE.md); K-22 tới K-26 |
| BR-013 | **Tính cước theo mức sử dụng thật** | Đơn vị tính cước là số khách hàng duy nhất mỗi tháng của doanh nghiệp; có hạn mức theo gói. | Must | K-11 | [FDD-PLATFORM](FDD-PLATFORM.md); K-11 |
| BR-014 | **Quản trị nền tảng** | Nhân viên Kaori quản lý workspace, gói cước, hạn mức, cấu hình mô hình AI và an ninh. | Must | docs/ba/1.2_BRD_Business_Requirements_Document.md | [FDD-PLATFORM](FDD-PLATFORM.md) |
| BR-015 | **Đồng ý chính sách trước khi có tài khoản** | Không tài khoản nào dùng được hệ thống khi chưa đồng ý phiên bản hiện hành của Điều khoản sử dụng và Chính sách bảo vệ dữ liệu cá nhân; hệ thống lưu bằng chứng của từng lần đồng ý. | Must | CR-007, SRS-CONSENT | [SRS-CONSENT](SRS-CONSENT.md); GAP-005 |
| BR-016 | **Quản trị dữ liệu doanh nghiệp** | Doanh nghiệp biết mình có những tập dữ liệu nào, ai chịu trách nhiệm, mức nhạy cảm, chất lượng theo thời gian, nguồn gốc và thời hạn lưu của từng tập. | Must | TRENDS XH-02 | [FDD-DATA](FDD-DATA.md); GAP-035 |
| BR-017 | **Tác tử AI làm việc dưới giám sát** | AI thực hiện được các việc nhiều bước trong quy trình với quyền hạn, ngân sách và danh tính riêng; bước có tác động không đảo ngược phải có người duyệt; mọi hành động của tác tử được ghi lại. | Should | TRENDS XH-03, XH-05 | [FDD-WORKFLOW](FDD-WORKFLOW.md), [FDD-AI](FDD-AI.md); GAP-036 |
| BR-018 | **Nhập hoá đơn điện tử và nguồn dữ liệu chuẩn** | Doanh nghiệp đưa dữ liệu vào trực tiếp từ hoá đơn điện tử và các nguồn chuẩn khác, không phải xuất bảng tính thủ công. | Should | TRENDS XH-07 | [FDD-DATA](FDD-DATA.md); GAP-024 |
| BR-019 | **Số liệu môi trường, xã hội, quản trị (ESG)** | Doanh nghiệp gom, kiểm chất lượng và báo cáo được số liệu ESG theo chuẩn mực trong nước khi ban hành. | Could | TRENDS XH-08 | GAP-037 |
| BR-020 | **Khả chuyển dữ liệu** | Doanh nghiệp xuất được toàn bộ dữ liệu của mình theo định dạng mở và kết nối được với hệ thống khác qua API có tài liệu. | Should | TRENDS XH-09 | [API](API.md); GAP-038 |
Yêu cầu chức năng chi tiết (mã `FR-<PHÂN HỆ>-nnn`) nằm ở FDD của từng phân hệ; ma trận truy vết ở [RTM](RTM.md).

## 7. Quy tắc nghiệp vụ

Hai mươi sáu bất biến hệ thống ở [INV](INV.md) áp dụng cho mọi phân hệ. Quy tắc riêng của từng phân hệ:

| Mã | Quy tắc | Nguồn | Phân hệ |
|---|---|---|---|
| RULE-IDENTITY-01 | Danh tính, workspace và phạm vi pháp nhân của người gọi chỉ lấy từ token đã kiểm, qua bộ trích `Auth` hoặc `PlatformAuth`. Không route nào nhận tenant từ query, body hay header (K-12); `enterprise_id` khi đăng nhập hay đổi pháp nhân chỉ là lựa chọn trong các pháp nhân đã được cấp quyền. | `backend/crates/kaori-auth/src/extract.rs` | IDENTITY |
| RULE-IDENTITY-02 | Sai 5 lần liên tiếp thì tài khoản bị khoá 15 phút. Tính vào bộ đếm: sai mật khẩu khi đăng nhập, sai mã ở bước MFA của đăng nhập, sai mật khẩu khi bắt đầu bật MFA; sai mã khi xác nhận bật MFA không tính. Lần thử trong lúc khoá không đếm thêm, không kéo dài khoá, nhưng vẫn ghi nhật ký. Đăng nhập thành công đặt lại bộ đếm. Khoá tạm không cắt phiên đang mở. | `backend/crates/kaori-auth/src/service.rs` | IDENTITY |
| RULE-IDENTITY-03 | Mật khẩu dài 12–128 ký tự (đếm ký tự, không đếm byte), không có ký tự điều khiển, không nằm trong danh sách mật khẩu phổ biến, không chứa phần tên trước @ của email khi phần đó từ 3 ký tự (VR-003). Lưu dạng băm argon2id (m = 19 MiB, t = 2, p = 1). Sai trả 422 `VALIDATION.INVALID_FIELD` kèm lỗi theo trường `password`. | `backend/crates/kaori-core/src/validate.rs` | IDENTITY |
| RULE-IDENTITY-04 | Mỗi lần đăng nhập mở một phiên (họ refresh token), nên một người có nhiều phiên trên nhiều thiết bị. Mỗi refresh token chỉ dùng một lần; gửi lại trong 30 giây thì được cặp mới, sau 30 giây thì cả phiên bị thu hồi. Refresh token chỉ lưu băm SHA-256. | `backend/crates/kaori-auth/src/service.rs` | IDENTITY |
| RULE-IDENTITY-05 | Phản hồi đăng nhập không cho biết email nào có tài khoản: email không có, mật khẩu sai, tài khoản khoá tạm hay không còn hoạt động đều trả cùng mã `AUTH.INVALID_CREDENTIALS`, với thời gian xử lý tương đương (vẫn chạy băm khi email không có). | `backend/crates/kaori-auth/src/service.rs` | IDENTITY |
| RULE-IDENTITY-06 | Token lời mời và đặt lại mật khẩu: 256 bit, dùng một lần, chỉ lưu băm. Lời mời sống 7 ngày, đặt lại mật khẩu 1 giờ, lời mời SUPER_ADMIN đầu tiên 1 giờ. Mỗi chủ thể chỉ có một token mở cho mỗi mục đích; phát token mới thì token cũ hết hiệu lực. | `backend/crates/kaori-auth/src/invitation.rs` | IDENTITY |
| RULE-IDENTITY-07 | Tài khoản không ở trạng thái `active`, hoặc thuộc workspace không hoạt động, không đăng nhập và không làm mới token được. Trạng thái được kiểm lại ở mọi request (cổng phiên), nên đình chỉ workspace, và vô hiệu hoá tài khoản (khi có T-07), có hiệu lực ngay ở request kế tiếp; khoá tạm vì sai mật khẩu không cắt phiên đang mở. | `backend/migrations/0154_auth_sessions_gate.sql` | IDENTITY |
| RULE-IDENTITY-09 | Chỉ access token (`aud` `kaori-api`) gọi được API; phiếu MFA (`aud` `kaori-mfa`) không dùng thay được. Refresh token là chuỗi ngẫu nhiên, không phải JWT. Lệch đồng hồ chấp nhận tối đa 30 giây. | `backend/crates/kaori-auth/src/token.rs` | IDENTITY |
| RULE-IDENTITY-10 | Chỉ MANAGER có quyền ở cả pháp nhân (không giới hạn chi nhánh, phòng ban) mới xem danh sách, mời hoặc thu hồi quyền người dùng (`org.users.read`, `org.users.manage`). Vai khác nhận 403 `AUTH.PERMISSION_DENIED`; quản lý chỉ có quyền ở một chi nhánh hay phòng ban nhận 403 `ORG.SCOPE_LIMITED`. | `backend/crates/kaori-admin/src/org.rs` | IDENTITY |
| RULE-IDENTITY-11 | Ô đồng ý không được đánh dấu sẵn; mỗi văn bản một ô riêng; im lặng không phải là đồng ý (SRS-CONSENT CS-02). Đây là quy tắc của giao diện, kiểm bằng ca kiểm thử giao diện. | `docs/source/pages/spec/SRS-CONSENT.md` | IDENTITY |
| RULE-IDENTITY-12 | Khi người được mời gửi kèm phiên bản đã đồng ý, việc kích hoạt tài khoản và bản ghi đồng ý được ghi trong cùng một giao dịch; một bước lỗi thì không ghi gì. | `backend/crates/kaori-auth/src/service.rs` | IDENTITY |
| RULE-IDENTITY-13 | Backend quyết định việc đã đồng ý hay chưa: mỗi mã phiên bản phải là bản hiện hành và áp cho loại tài khoản; sau khi ghi không được còn văn bản bắt buộc nào thiếu. Kiểm ở giao diện chỉ để phản hồi nhanh. | `backend/crates/kaori-auth/src/service.rs` | IDENTITY |
| RULE-IDENTITY-14 | MFA dùng TOTP RFC 6238: 6 chữ số, bước 30 giây, chấp nhận lệch một bước; mỗi mã chỉ dùng một lần. Phiếu MFA sống 5 phút. Bật MFA phải nhập lại mật khẩu; bí mật ở trạng thái chờ cho tới khi xác nhận bằng mã đầu tiên. | `backend/crates/kaori-auth/src/totp.rs` | IDENTITY |
| RULE-IDENTITY-15 | Token của người dùng doanh nghiệp không dùng được ở cổng quản trị nền tảng và ngược lại: trả 403 `AUTH.WRONG_PORTAL`. | `backend/crates/kaori-auth/src/extract.rs` | IDENTITY |
| RULE-ORG-01 | Mỗi pháp nhân luôn còn ít nhất một MANAGER có tài khoản đang hoạt động. Thu hồi người quản lý cuối cùng bị từ chối với 409 `ORG.LAST_MANAGER`; người quản lý đã mời mà chưa nhận lời mời không được tính. Hai người quản lý thu hồi lẫn nhau cùng lúc thì một người phải chờ (khoá dòng). | `backend/crates/kaori-admin/src/org.rs` | ORG |
| RULE-ORG-02 | Chỉ MANAGER mới xem danh sách, mời, thu hồi người dùng (`org.users.read`, `org.users.manage`), và phải có quyền ở CẢ pháp nhân đích: quyền giới hạn ở một chi nhánh hay phòng ban trả 403 `ORG.SCOPE_LIMITED`. Vai khác nhận 403 `AUTH.PERMISSION_DENIED`. | `backend/crates/kaori-admin/src/org.rs` | ORG |
| RULE-ORG-03 | Route `/api/v1/org/*` lấy workspace và phạm vi pháp nhân từ token, chạy trong giao dịch tenant (không cầm quyền quản trị); RLS lọc theo `enterprise_id = ANY(phạm vi)`. Pháp nhân ngoài phạm vi trả 404 `ENTERPRISE.NOT_FOUND` như không tồn tại. | `backend/crates/kaori-admin/src/lib.rs` | ORG |
| RULE-ORG-04 | Email là định danh duy nhất toàn hệ thống, chuẩn hoá chữ thường. Mời một email đã thuộc workspace khác trả 409 `USER.EMAIL_UNAVAILABLE` và không nói thêm. Người đã có quyền ở pháp nhân đó trả 409 `ORG.ALREADY_GRANTED`. | `backend/crates/kaori-admin/src/invite.rs` | ORG |
| RULE-ORG-05 | Cơ cấu do nhân viên Kaori dựng (phân hệ PLATFORM) phải thoả: pháp nhân mẹ thuộc cùng workspace (sai trả 422 `ENTERPRISE.PARENT_INVALID`) và không là chính nó; mỗi pháp nhân có mã quốc gia hai chữ cái, đồng tiền gốc ba chữ cái, và tự có một trụ sở (chi nhánh `HQ`) tạo cùng lúc. Doanh nghiệp đọc cơ cấu này, chưa tự sửa được (D13). | `backend/crates/kaori-admin/src/platform.rs` | ORG |
| RULE-ORG-07 | Chi nhánh và phòng ban do nhân viên Kaori tạo có mã theo khuôn `^[A-Za-z0-9_.-]{1,40}$`, duy nhất trong pháp nhân, tên 1–200 ký tự, trạng thái `active` hoặc `closed`. Phòng ban có thể thuộc một chi nhánh và có phòng ban cha, cả hai phải cùng pháp nhân (sai trả 422 `ORG.DEPARTMENT_INVALID`). Chi nhánh thiếu mã hoặc tên trả 422 `ORG.BRANCH_INVALID`; phòng ban có mã sai khuôn hay tên rỗng, hoặc chi nhánh có mã sai khuôn, trả 422 `DB.CONSTRAINT`; mã trùng trong pháp nhân trả 409 `DB.DUPLICATE`. | `backend/migrations/0153_core_org_identity.sql` | ORG |
| RULE-ORG-11 | Quản lý doanh nghiệp mời một email đang chờ sẵn trong workspace thì chỉ cấp thêm quyền, KHÔNG nhận token lời mời. Token của tài khoản đang chờ kích hoạt mọi quyền của nó, nên (D26) chỉ người quản lý đầy đủ ở mọi pháp nhân mà tài khoản có quyền mới được cấp thêm quyền hay phát lại lời mời (403 `ORG.OUTSIDE_SCOPE`), và tài khoản còn lời mời của nhân viên Kaori, kể cả đã hết hạn, thì khách không đụng được (409 `ORG.PENDING_STAFF_INVITATION`). Lời mời đang mở do người khác phát thì phải phát lại trước rồi mới cấp thêm quyền (409 `ORG.PENDING_FOREIGN_INVITATION`): người cầm token luôn là người cấp quyền. Lời mời người quản lý đầu tiên còn chờ do nhân viên Kaori phát lại (D21). | `backend/crates/kaori-admin/src/invite.rs` | ORG |
| RULE-ORG-12 | Khi mời, chi nhánh phải thuộc pháp nhân đã chọn (sai trả 422 `ORG.BRANCH_MISMATCH`); phòng ban phải thuộc pháp nhân và, nếu có cả chi nhánh, thuộc chi nhánh đó hoặc không gắn chi nhánh (sai trả 422 `ORG.DEPARTMENT_MISMATCH`). Pháp nhân phải đang hoạt động. | `backend/crates/kaori-admin/src/invite.rs` | ORG |
| RULE-ORG-13 | Cấp, thu hồi, đổi vai ở pháp nhân hay đổi trạng thái pháp nhân làm tăng phiên bản quyền của người dùng; token cấp trước đó nhận 401 `AUTH.TOKEN_STALE` và phải làm mới. | `backend/migrations/0154_auth_sessions_gate.sql` | ORG |
| RULE-ORG-14 | Mời hay thu hồi ở một pháp nhân khác pháp nhân đang làm việc phải có quyền ở chính pháp nhân đích (`require_in`): RLS chỉ kiểm phạm vi, không kiểm vai. | `backend/crates/kaori-admin/src/org.rs` | ORG |
| RULE-DATA-01 | Bronze là append-only: làm sạch và watchdog không bao giờ sửa hay xoá bronze_files, bronze_rows; mọi biến đổi chỉ ghi sang Silver. | `services/data-pipeline/routers/clean.py` | DATA |
| RULE-DATA-02 | Trong một doanh nghiệp, cùng một SHA-256 chỉ có một run chưa failed/cancelled; run failed không chặn việc tải lại cùng file. | `services/data-pipeline/routers/upload.py` | DATA |
| RULE-DATA-03 | Doanh nghiệp (tenant) chỉ lấy từ header X-Enterprise-ID do gateway gắn từ JWT, không nhận qua query hay body; mọi truy vấn đi qua acquire_for_tenant để RLS lọc theo tenant. | `services/data-pipeline/routers/enterprise_pipelines.py` | DATA |
| RULE-DATA-04 | Đường upload cơ bản chỉ nhận định dạng bảng; tài liệu phi cấu trúc chỉ được nhận khi request gắn bước workflow, thư mục Kho tài liệu hoặc cờ phân tích mẫu. | `services/data-pipeline/routers/upload.py` | DATA |
| RULE-DATA-05 | Chỉ được làm sạch khi run ở schema_review, bronze_complete hoặc cleaning_pending và đã có lược đồ; run đang cleaning trả 409, trạng thái khác trả 400. | `POST /clean/apply` | DATA |
| RULE-DATA-06 | Luật có safe=false (OUTLIER_FLAG, DEDUP_BY_PHONE, DEDUP_TRANSACTIONS, DERIVE_LINE_TOTAL) không tự áp dụng; chỉ chạy khi người dùng chọn, và OUTLIER_FLAG chỉ được gợi ý khi đo thấy có giá trị cực đoan. | `services/data-pipeline/data_plane/silver/rule_catalog.py` | DATA |
| RULE-DATA-07 | Điểm chất lượng tổng = trung bình có trọng số: completeness 25%, validity 20%, uniqueness 15%, consistency 15%, timeliness 10%, accuracy 10%, integrity 5%; chiều không áp dụng được thì trọng số chia lại cho các chiều còn lại; điểm run gộp theo số dòng của từng file. | `services/data-pipeline/data_plane/silver/quality.py` | DATA |
| RULE-DATA-08 | Làm sạch lại một run xoá silver_rows cũ của run rồi ghi mới, nhưng giữ audit cũ; mỗi lần làm sạch có apply_id riêng và màn dấu vết chỉ hiện lần mới nhất. | `services/data-pipeline/routers/clean.py` | DATA |
| RULE-DATA-09 | Gold chỉ đọc trường chuẩn customer_external_id, date và revenue (hoặc amount), không lùi về cột khác; khách mua trong 90 ngày gần nhất có revenue_at_risk = 0, còn lại = min(giá trị mua trung bình, tổng mua 12 tháng gần nhất). | `services/data-pipeline/data_plane/gold/aggregator.py` | DATA |
| RULE-DATA-10 | Tải về quá KAORI_EXPORT_MAX_ROWS dòng (mặc định 2 triệu) trả 413, không cắt bớt âm thầm; cột khai kiểu số/ngày mà dữ liệu không khớp bị hạ về chuỗi cho cả cột và được báo ở header X-Kaori-Export-Demoted. | `services/data-pipeline/data_plane/export.py` | DATA |
| RULE-ANALYSIS-01 | Một mẫu chỉ đủ điều kiện khi dữ liệu đạt số dòng tối thiểu, có kiểu cột yêu cầu và đúng mục đích: ví dụ churn và cohort cần cột ngày, mục đích customer_master hoặc transaction_list và từ 100 dòng; clustering cần từ 50 dòng; bank_classify cần đồng thời cột tiền và cột văn bản. | `services/ai-orchestrator/reasoning/legacy_analytics/template_registry.py` | ANALYSIS |
| RULE-ANALYSIS-02 | Khách được coi là rời bỏ khi không mua trong 90 ngày sau mốc cắt (KAORI_CHURN_HORIZON_DAYS). ML chỉ thay RFM khi AUC cao hơn RFM ít nhất 0,03; khi AUC tốt nhất dưới 0,60 thì nhóm nguy cơ chỉ mang tính tham khảo; không backtest được thì giữ RFM và nêu đúng lý do. Bản xây lại thay bằng năm điều kiện của cờ tin cậy và khoảng thời gian suy ra từ dữ liệu (CR-009, PLAN-GAPS mục 3). | `services/ai-orchestrator/reasoning/legacy_analytics/engines/churn_ml.py` | ANALYSIS |
| RULE-ANALYSIS-03 | Ngoại lai chỉ được đánh dấu, không bao giờ bị xoá khỏi phép tính tổng; ngưỡng modified z-score mặc định 3,5 (KAORI_OUTLIER_MAD_Z). | `services/ai-orchestrator/reasoning/legacy_analytics/outliers.py` | ANALYSIS |
| RULE-ANALYSIS-04 | Cột thiếu trên 20% giá trị thì bỏ cột thay vì bỏ dòng; nếu tổng số dòng bị loại vượt 30% (KAORI_MISSING_MAX_DROP_PCT) thì kết quả bị gắn cờ chỉ đại diện một phần dữ liệu. | `services/ai-orchestrator/reasoning/legacy_analytics/missing_data.py` | ANALYSIS |
| RULE-ANALYSIS-05 | Phân nhóm chỉ được gọi là có nhóm thật khi silhouette từ 0,50 trở lên; hồi quy chỉ được gọi là dùng được khi r² từ 0,30 trở lên (KAORI_FIT_MIN_SILHOUETTE, KAORI_FIT_MIN_R2). | `services/ai-orchestrator/reasoning/legacy_analytics/fit_diagnostics.py` | ANALYSIS |
| RULE-ANALYSIS-06 | Lần chạy chỉ ở trạng thái error khi mọi mẫu đều lỗi; nhận xét AI lỗi hoặc quá thời gian không làm đổi trạng thái lần chạy. | `services/ai-orchestrator/reasoning/legacy_analytics/runner.py` | ANALYSIS |
| RULE-ANALYSIS-07 | Tầng intermediate và advanced cần đúng một khung trong swot/6w/2h/fishbone, một câu hỏi và từ 2 đến 5 nguồn; advanced bắt buộc consent_external=true và chỉ MANAGER được duyệt lần chạy đang chờ. | `services/ai-orchestrator/routers/multi_tier.py` | ANALYSIS |
| RULE-ANALYSIS-08 | Lần chạy phân tích kẹt ở queued hoặc running quá 30 phút (ANALYSIS_RUN_STALE_MIN) bị watchdog chuyển sang error kèm lý do; kết quả các mẫu đã ghi vẫn được giữ. | `services/ai-orchestrator/reasoning/legacy_analytics/watchdog.py` | ANALYSIS |
| RULE-ANALYSIS-09 | Request lấy insight không gọi LLM: chỉ đọc cache theo mã lần phân tích; chưa có cache thì trả generating=true và sinh ở tác vụ nền với khoá chống gọi trùng. Mọi khung và nhận xét mặc định dùng mô hình nội bộ, AI ngoài chỉ khi request đặt consent_external=true. | `services/ai-orchestrator/routers/dashboard.py` | ANALYSIS |
| RULE-ANALYSIS-10 | Trục sức khoẻ thiếu dữ liệu được đánh dấu insufficient kèm hướng dẫn bổ sung, không chấm 0; nhãn điểm tổng theo ngưỡng 25/50/75 (Yếu, Trung bình, Khá, Tốt). North Star dùng revenue_at_risk > 0 làm dấu hiệu khách nguy cơ cao. | `services/ai-orchestrator/reasoning/maturity/scorer.py` | ANALYSIS |
| RULE-AI-01 | Không có consent_external thì mọi model external đều bị hạ về model nội bộ, ở cả ba nhánh: model_hint, sở thích của tenant và bảng llm_task_routing. | `services/llm-gateway/routing.py` | AI |
| RULE-AI-02 | Task có tên bắt đầu bằng chat. chỉ được ra vendor khi tenant bật riêng allow_chat_external. | `services/llm-gateway/routing.py` | AI |
| RULE-AI-03 | Sở thích động cơ của tenant do gateway tự đọc từ bảng tenant_ai_preferences; không nhận từ body của request. Tenant chưa có dòng nào thì chạy local. | `services/llm-gateway/preferences.py` | AI |
| RULE-AI-04 | Tenant chọn nhà cung cấp nhưng không chọn model thì gateway dùng fallback_model_id của task nếu cùng nhà cung cấp, nếu không thì dùng model đang active rẻ nhất của nhà cung cấp đó. | `services/llm-gateway/routing.py` | AI |
| RULE-AI-05 | Thứ tự lấy khoá vendor: khoá của tenant trước, khoá nền tảng sau và chỉ khi được phép (tắt ở production). Không có khoá thì hạ về Qwen, không trả lỗi 500. | `services/llm-gateway/tenant_keys.py` | AI |
| RULE-AI-06 | Tool của trợ lý không nhận enterprise_id, tenant_id, workspace_id, user_id, actor_id, admin_id từ tham số do model sinh ra; có một trong các khoá này thì lần gọi bị từ chối. | `services/ai-orchestrator/chat/registry.py` | AI |
| RULE-AI-07 | Mỗi lượt hội thoại chạy tối đa 3 vòng gọi tool, mỗi vòng tối đa 4 lần gọi tool. | `services/ai-orchestrator/chat/agent.py` | AI |
| RULE-AI-08 | Tenant chỉ ghi được tri thức tầng 4 của chính mình; tri thức tầng 1–3 do nền tảng seed và tenant chỉ đọc. | `services/ai-orchestrator/routers/knowledge_base.py` | AI |
| RULE-AI-09 | Độ phủ tri thức chỉ tính tài liệu tầng 1 và 2. Độ phủ từ 0,60 trở lên thì khái quát; từ 0,30 đến dưới 0,60 thì khái quát thận trọng; dưới 0,30 thì không khái quát. Hai ngưỡng chỉnh được bằng KAORI_KB_GEN_MIN và KAORI_KB_GEN_CAUTION. | `services/ai-orchestrator/reasoning/knowledge/grounding.py` | AI |
| RULE-AI-10 | Chu kỳ bán rã mặc định của bộ nhớ: SEMANTIC và PROCEDURAL 365 ngày, DECISION và OPERATIONAL 60 ngày, EPISODIC 30 ngày. Điểm từ 0,66 là fresh, từ 0,33 là aging, thấp hơn là stale. | `services/ai-orchestrator/reasoning/memory/types.py` | AI |
| RULE-DOCS-01 | Mẫu loại tài liệu toàn cục (enterprise_id rỗng) chỉ đọc đối với tenant; muốn chỉnh phải nhân bản thành mẫu riêng. | `services/ai-orchestrator/routers/document_templates.py` | DOCS |
| RULE-DOCS-02 | Lưu trang thư mục hoặc nội dung tài liệu soạn luôn tạo phiên bản mới; khôi phục bản cũ cũng là một phiên bản mới, không ghi đè lịch sử. | `services/ai-orchestrator/routers/document_templates.py` | DOCS |
| RULE-DOCS-03 | Chỉ tài liệu soạn trong hệ thống mới sửa được nội dung trực tiếp; tài liệu là file tải lên trả 409 khi sửa nội dung. | `services/ai-orchestrator/routers/document_templates.py` | DOCS |
| RULE-DOCS-04 | Chuyển tài liệu sang trạng thái từ chối hoặc yêu cầu bổ sung bắt buộc nhập lý do. | `services/ai-orchestrator/workflow_runtime/doc_status.py` | DOCS |
| RULE-DOCS-05 | Kiểm soát quyền theo vai trò chức năng là tuỳ chọn theo phòng ban: phòng ban chưa gán vai trò nào thì bỏ qua kiểm tra; đã gán ít nhất một vai trò thì ma trận quyền được áp dụng và người không có vai trò bị 403. | `services/ai-orchestrator/shared/rbac_guard.py` | DOCS |
| RULE-DOCS-06 | Các bên ký theo sign_order tăng dần; bên có cùng sign_order ký song song; bên chưa đến lượt ký bị 409. | `services/ai-orchestrator/workflow_runtime/contract_lifecycle.py` | DOCS |
| RULE-DOCS-07 | Hợp đồng chỉ đi theo các bước: nháp → chờ ký → hiệu lực hoặc từ chối; hiệu lực → hết hạn hoặc thanh lý; từ chối → nháp. | `services/ai-orchestrator/workflow_runtime/contract_lifecycle.py` | DOCS |
| RULE-DOCS-08 | Cấp duyệt chế độ one qua khi có một người duyệt; all cần mọi người duyệt và một lần từ chối là hỏng; majority cần quá nửa. | `services/ai-orchestrator/workflow_runtime/approval_chain.py` | DOCS |
| RULE-DOCS-09 | LLM chỉ trích nguyên văn giá trị từ tài liệu; việc đổi ra số và so sánh do mã thực hiện. Hai giá trị khác đơn vị tiền không bị kết luận là mâu thuẫn mà xếp vào phần chưa đủ căn cứ. | `services/ai-orchestrator/reasoning/dossier/contradictions.py` | DOCS |
| RULE-DOCS-10 | Task dossier_claims và dossier_swot cố ý không có rule trong llm_task_routing, nên bộ hồ sơ gọi vốn luôn được xử lý bằng model nội bộ kể cả khi tenant đã bật gửi ra ngoài. | `services/ai-orchestrator/routers/dossier.py` | DOCS |
| RULE-WORKFLOW-01 | Mỗi bước thuộc đúng một trong năm loại tác động: pure, read_only, write_idempotent, write_non_idempotent, external. | `services/ai-orchestrator/workflow_runtime/side_effect.py` | WORKFLOW |
| RULE-WORKFLOW-02 | Workflow chỉ được chuyển sang TESTING hoặc ACTIVE_BASELINE khi mọi node quyết định đã nối đủ nhánh và mọi cổng phê duyệt có chuỗi duyệt có cấp hoặc có approver_role. | `services/ai-orchestrator/routers/workflow_builder.py` | WORKFLOW |
| RULE-WORKFLOW-03 | Workflow có risk_tier prohibited không được kích hoạt và không được chạy. | `services/ai-orchestrator/routers/workflow_builder.py` | WORKFLOW |
| RULE-WORKFLOW-04 | Cổng giám sát chỉ áp dụng khi đồng thời: risk_tier là high, bước thuộc loại write_non_idempotent hoặc external, và bước đó chưa được chấp thuận trong lần chạy này. | `services/ai-orchestrator/workflow_runtime/oversight.py` | WORKFLOW |
| RULE-WORKFLOW-05 | Chỉ người có vai trò nằm trong approver_roles của yêu cầu, hoặc đúng người được chỉ định, mới được duyệt; từ chối ở bất kỳ cấp nào làm lần chạy thất bại. | `services/ai-orchestrator/routers/workflow_builder.py` | WORKFLOW |
| RULE-WORKFLOW-06 | Chỉ dừng được lần chạy đang ở trạng thái queued, running hoặc awaiting_approval; dừng lần chạy đã cancelled trả lại trạng thái hiện có. | `services/ai-orchestrator/routers/workflow_builder.py` | WORKFLOW |
| RULE-WORKFLOW-07 | Runner chỉ sắp thứ tự chạy theo cạnh có port_type main; cạnh ai_tool, ai_memory, ai_model không tạo thứ tự chạy. | `services/ai-orchestrator/workflow_runtime/runner.py` | WORKFLOW |
| RULE-WORKFLOW-08 | Mỗi doanh nghiệp chỉ bootstrap theo ngành một lần; gọi lại trả 409 trừ khi truyền force=true, khi đó bản ghi bootstrap cũ bị xoá và tạo lại. | `services/ai-orchestrator/routers/industry_bootstrap.py` | WORKFLOW |
| RULE-WORKFLOW-09 | Sơ đồ BPMN là nguồn chuẩn khi đồng bộ: đồng bộ thay toàn bộ bước và cạnh của workflow bằng nội dung sơ đồ. | `services/ai-orchestrator/routers/workflow_builder.py` | WORKFLOW |
| RULE-WORKFLOW-10 | Bảng điều khiển DLQ chỉ nhận vai trò SUPER_ADMIN hoặc ADMIN; vai trò khác bị 403. | `services/ai-orchestrator/routers/dlq_console.py` | WORKFLOW |
| RULE-DECISION-01 | decision_audit_log chỉ được thêm, không được sửa hay xoá; RULE của Postgres biến UPDATE/DELETE thành không làm gì. | `infrastructure/postgres/migrations/001_init.sql` | DECISION |
| RULE-DECISION-02 | Ghi audit là best-effort: lỗi khi ghi chỉ được log, không làm hỏng luồng nghiệp vụ chính; lời gọi không có enterprise_id thì bỏ qua không ghi; văn bản dài bị cắt còn 4.000 ký tự. | `services/ai-orchestrator/shared/audit.py` | DECISION |
| RULE-DECISION-03 | Ghi đè là chỉ-thêm: một quyết định có thể có nhiều ghi đè, bản mới nhất chưa bị thu hồi là bản có hiệu lực; mỗi ghi đè chỉ thu hồi được một lần (lần sau trả 409). | `services/ai-orchestrator/routers/decisions.py` | DECISION |
| RULE-DECISION-04 | Lỗi phát event Kafka không làm huỷ dòng ghi đè hay dòng đã-hành-động đã lưu. | `services/ai-orchestrator/routers/decisions.py` | DECISION |
| RULE-DECISION-05 | Một lần xuất CSV nhật ký quyết định tối đa 10.000 dòng; vượt ngưỡng thì cắt và báo qua header X-Export-Truncated. | `services/ai-orchestrator/routers/decisions.py` | DECISION |
| RULE-DECISION-06 | Rủi ro: likelihood và impact là số nguyên 1–5; score = likelihood × impact; severity = critical khi score ≥ 15, high khi ≥ 9, medium khi ≥ 5, còn lại low. Ứng dụng không tự đặt score/severity. | `infrastructure/postgres/migrations/033_risk_items.sql` | DECISION |
| RULE-DECISION-07 | Chỉ vai trò MANAGER được tạo, sửa, xoá rủi ro, quy tắc cảnh báo và OKR; các vai trò khác chỉ đọc. Xoá là xoá mềm. | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseRiskController.java` (đã gỡ, xem commit `20003d49d6e3`) | DECISION |
| RULE-DECISION-08 | Quy tắc cảnh báo v0 chỉ nhận metric billing_quota_pct, kênh email, toán tử gt/gte/lt/lte/eq, ngưỡng ≥ 0, cooldown 0–86.400 giây, tên ≤ 120 ký tự. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AlertRuleService.java` (đã gỡ, xem commit `20003d49d6e3`) | DECISION |
| RULE-DECISION-09 | OKR: quý viết dạng 'Q[1-4] YYYY'; mỗi objective có 1–10 key result với target > 0; trạng thái theo độ trễ = phần quý đã trôi qua − tiến độ trung bình: ≤ 5% on_track, ≤ 15% at_risk, lớn hơn là off_track. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/OkrService.java` (đã gỡ, xem commit `20003d49d6e3`) | DECISION |
| RULE-DECISION-10 | Chỉ báo cáo ở trạng thái ready mới được phân phối hoặc xuất PDF; mỗi lần phân phối tối đa 50 người nhận sau khi khử trùng lặp. | `services/ai-orchestrator/reports/service.py` | DECISION |
| RULE-CUSTOMER-01 | Khách hàng, nhà cung cấp và hợp đồng thuộc về tenant sở hữu mối quan hệ (enterprise_id) và chỉ đọc được trong tenant đó qua RLS. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` | CUSTOMER |
| RULE-CUSTOMER-02 | Mã khách hàng, mã nhà cung cấp và số hợp đồng là duy nhất trong phạm vi một tenant. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` | CUSTOMER |
| RULE-CUSTOMER-03 | Khách hàng: customer_type thuộc individual / SMB / enterprise / strategic; status thuộc active / inactive / archived / blacklisted; relationship_tier (nếu có) thuộc platinum / gold / silver / bronze. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` | CUSTOMER |
| RULE-CUSTOMER-04 | Nhà cung cấp: vendor_type thuộc supplier / platform / consultant / agency / contractor; reliability_tier (nếu có) thuộc platinum / gold / silver / bronze. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` | CUSTOMER |
| RULE-CUSTOMER-05 | Hợp đồng: status thuộc draft / under_review / active / expired / closed / terminated; renewal_type (nếu có) thuộc manual / auto_renew / one_off. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` | CUSTOMER |
| RULE-CUSTOMER-06 | revenue_at_risk = 0 nếu khách mua trong 90 ngày gần nhất; ngược lại bằng giá trị nhỏ hơn giữa giá trị mua trung bình và tổng mua trong 12 tháng gần nhất. | `services/data-pipeline/data_plane/gold/aggregator.py` | CUSTOMER |
| RULE-CUSTOMER-07 | North Star = tổng revenue_at_risk của các khách hàng có rủi ro đã được đánh dấu xử lý (is_actioned = true); tỷ lệ xử lý = phần đã xử lý / tổng doanh thu có nguy cơ. | `services/ai-orchestrator/routers/north_star.py` | CUSTOMER |
| RULE-CUSTOMER-08 | Chỉ đánh dấu được khách hàng đã có dòng trong gold_features; khách chưa qua tầng Gold trả 404. | `services/ai-orchestrator/routers/north_star.py` | CUSTOMER |
| RULE-CUSTOMER-09 | Lỗi phát event Kafka không làm huỷ thay đổi is_actioned đã lưu; event được phát cả khi giá trị không đổi. | `services/ai-orchestrator/routers/north_star.py` | CUSTOMER |
| RULE-COMPLIANCE-01 | risk_tier chỉ nhận một trong bốn giá trị: prohibited, high, limited, minimal. Phân loại mới nhất theo classified_at là phân loại có hiệu lực của workflow. | `infrastructure/postgres/migrations/134_ai_use_risk_register.sql` | COMPLIANCE |
| RULE-COMPLIANCE-02 | Kiểm soát theo mức: high → K-23 giám sát con người, K-25 model card, K-26 giám sát sau triển khai, K-6 audit log; limited → K-24 minh bạch, K-6 audit log; minimal và prohibited → không có kiểm soát runtime. | `services/ai-orchestrator/reasoning/compliance_controls.py` | COMPLIANCE |
| RULE-COMPLIANCE-03 | AI-use mức prohibited được lưu với status = blocked; workflow gắn với nó không được cập nhật hay chạy (403 COMPLIANCE.PROHIBITED_USE). | `services/ai-orchestrator/routers/workflow_builder.py` | COMPLIANCE |
| RULE-COMPLIANCE-04 | Cổng giám sát chỉ kích hoạt khi đủ ba điều kiện: workflow mức high, node có side_effect_class là write_non_idempotent hoặc external, và node đó chưa được duyệt trong run này. Lỗi khi kiểm tra thì cho chạy tiếp (fail-open). | `services/ai-orchestrator/workflow_runtime/oversight.py` | COMPLIANCE |
| RULE-COMPLIANCE-05 | Yêu cầu duyệt eu_ai_act_oversight mặc định giao cho vai trò MANAGER với SLA 240 phút. | `services/ai-orchestrator/workflow_runtime/runner.py` | COMPLIANCE |
| RULE-COMPLIANCE-06 | Model card có sáu mục bắt buộc (intended_purpose, capabilities, limitations, training_data_summary, evaluation_summary, risk_mitigations). Card thiếu mục vẫn được lưu và gắn cờ, không bị chặn. Ghi lại là thêm dòng mới; bản mới nhất có hiệu lực. | `services/ai-orchestrator/routers/compliance_model_card.py` | COMPLIANCE |
| RULE-COMPLIANCE-07 | Sự cố AI: severity thuộc low / medium / high / serious, trong đó serious là mức phải báo cáo theo Art 73; status thuộc open / investigating / resolved. Chỉ SUPER_ADMIN và ADMIN được ghi, xem, cập nhật. | `services/ai-orchestrator/reasoning/incident_rules.py` | COMPLIANCE |
| RULE-COMPLIANCE-08 | Thiên lệch dữ liệu: cột nhạy cảm nhận diện theo tên (giới tính, tuổi, vùng, dân tộc, tôn giáo…); gắn cờ khi một giá trị chiếm quá 0,8 số dòng (mức high khi quá 0,95); bỏ qua cột có dưới 30 dòng; ngưỡng chỉnh qua KAORI_BIAS_*. Báo cáo bias không tính vào điểm chất lượng 7 chiều. | `services/data-pipeline/data_plane/silver/bias.py` | COMPLIANCE |
| RULE-COMPLIANCE-09 | Ghi audit không được làm hỏng nghiệp vụ chính: lỗi khi ghi ai_decision_audit cho phân loại, model card, sự cố hay dừng run chỉ được log. | `services/ai-orchestrator/routers/compliance_risk.py` | COMPLIANCE |
| RULE-COMPLIANCE-10 | Ở profile production, khoá mã hoá trường phải nằm trong Vault (key_ref dạng vault:<path>); khoá inline và biến môi trường bị từ chối, xoay khoá thất bại nếu không ghi được Vault. | `services/ai-orchestrator/shared/crypto.py` | COMPLIANCE |
| RULE-PLATFORM-01 | Mọi route `/api/v1/platform/*` dùng bộ trích `PlatformAuth`, kiểm theo thứ tự: token và phiên hợp lệ; đã đồng ý bản chính sách hiện hành (khác thì 403 `POLICY.CONSENT_REQUIRED`); token là của nhân viên Kaori (khác thì 403 `AUTH.WRONG_PORTAL`); phiên đã qua MFA (khác thì 403 `AUTH.MFA_REQUIRED`); rồi handler kiểm vai (khác thì 403 `AUTH.PERMISSION_DENIED`). | `backend/crates/kaori-auth/src/extract.rs` | PLATFORM |
| RULE-PLATFORM-02 | Token lời mời và đặt lại mật khẩu chỉ trả cho người phát đúng một lần; hệ thống chỉ lưu băm nên không xem lại được. Phản hồi chứa token không được lưu vào kho chống gửi trùng: gửi lại cùng `Idempotency-Key` nhận 409 `IDEMPOTENCY.ALREADY_DONE`. | `backend/crates/kaori-auth/src/invitation.rs` | PLATFORM |
| RULE-PLATFORM-04 | Workspace và pháp nhân có ba trạng thái `active`, `suspended`, `closed`; đóng không xoá dữ liệu (route đổi trạng thái chưa có, T-02, T-20). Workspace không còn `active` thì phiên của mọi người dùng trong đó bị cắt ở request kế tiếp (cổng phiên). Pháp nhân đổi trạng thái thì phiên bản quyền tăng: token cũ nhận `AUTH.TOKEN_STALE`; người còn quyền ở pháp nhân khác làm mới vẫn được, người hết quyền mới mất phiên (403 `AUTH.NO_ENTERPRISE_ACCESS`). | `backend/migrations/0153_core_org_identity.sql` | PLATFORM |
| RULE-PLATFORM-06 | Mời người dùng cần một pháp nhân đang hoạt động thuộc đúng workspace (sai trả 404 `ENTERPRISE.NOT_FOUND`). Mỗi pháp nhân tự có trụ sở tạo cùng lúc, nên luôn có ít nhất một chi nhánh. | `backend/crates/kaori-admin/src/invite.rs` | PLATFORM |
| RULE-PLATFORM-07 | Phiếu MFA sống 5 phút và chỉ dùng cho bước MFA. Mã sai được tính vào cùng bộ đếm khoá tạm với mật khẩu: 5 lần sai liên tiếp thì khoá 15 phút; hết hạn phiếu thì đăng nhập lại từ đầu. | `backend/crates/kaori-auth/src/service.rs` | PLATFORM |
| RULE-PLATFORM-08 | Thao tác trên phiên luôn lọc theo cả chủ thể lẫn mã phiên: đăng xuất chỉ thu hồi phiên của token; đổi pháp nhân chỉ sửa phiên thuộc đúng chủ thể, không tin cặp (người, phiên) do người gọi đưa. | `backend/crates/kaori-auth/src/service.rs` | PLATFORM |
| RULE-PLATFORM-11 | Phiên bản chính sách đã phát hành không sửa, không xoá được (trigger chặn); sửa nội dung là phát hành phiên bản mới. | `backend/migrations/0153_core_org_identity.sql` | PLATFORM |
| RULE-PLATFORM-12 | D9: chỉ SUPER_ADMIN thấy mọi workspace. Vai khác chạm workspace không được gán nhận 404 `WORKSPACE.NOT_FOUND`, như thể không tồn tại. ADMIN tạo workspace thì tự được gán. Khi mời, SUPER_ADMIN không nhận danh sách workspace (422 `PLATFORM.ASSIGNMENT_INVALID`); route gán hiện chưa chặn gán cho SUPER_ADMIN. D9 giữ bằng quy ước mỗi handler gọi `ensure_workspace` cộng kiểm thử `d9_*`, chưa bằng RLS. | `backend/crates/kaori-admin/src/platform.rs` | PLATFORM |
| RULE-PLATFORM-13 | D10: nhân viên chỉ phát token đặt lại mật khẩu cho tài khoản đang hoạt động và đã bật MFA. Nhận token xong thì mọi phiên cũ kết thúc và không đăng nhập luôn, nên người cầm token vẫn cần mã MFA trên điện thoại của chủ tài khoản. | `backend/crates/kaori-admin/src/platform.rs` | PLATFORM |
| RULE-PLATFORM-14 | Lệnh tạo SUPER_ADMIN đầu tiên chỉ chạy khi chưa có SUPER_ADMIN đang hoạt động; hai lần chạy đồng thời xếp hàng bằng khoá advisory. Token chỉ in ra terminal, chạy như việc trên máy chủ phải dùng `--token-file` để token không lọt vào log. | `backend/crates/kaori-admin/src/lib.rs` | PLATFORM |
| RULE-PLATFORM-15 | Các văn bản bắt buộc phải phát hành trong MỘT request: phát hành lần lượt thì sau văn bản đầu, chính người phát hành thành "chưa đồng ý" và bị chặn. | `backend/crates/kaori-admin/src/platform.rs` | PLATFORM |
| RULE-PLATFORM-16 | Trang hàng đợi chỉ cho SUPER_ADMIN vì chứa việc của mọi tenant; không trả nội dung việc, lý do lỗi chỉ gồm mã lỗi và `error_id`. Giao lại hay bỏ một việc ghi kiểm toán (tenant, loại việc, số lần thử) trong cùng giao dịch với thao tác. | `backend/crates/kaori-admin/src/queue.rs` | PLATFORM |
| RULE-PLATFORM-17 | Thao tác của nhân viên lên một người dùng (đặt lại mật khẩu, phát lại lời mời) ghi một dòng nhật ký cho mỗi pháp nhân người đó có quyền, để quản lý doanh nghiệp đọc được; đọc danh sách pháp nhân của khách cũng để lại dấu vết. | `backend/crates/kaori-admin/src/platform.rs` | PLATFORM |
| RULE-RIVALS-01 | Tỉ lệ hiệu chỉnh = tổng khách / tổng (túi × hệ số quán) của 12 mẫu gần nhất; một mẫu là một tuần trọn của một quán mình có số khách đủ 7 ngày (hai quán mình cùng tuần là hai mẫu), lấy trong 53 tuần tính tới ngày mới nhất; cần ít nhất 4 mẫu; khoảng thấp–cao lấy từ các cửa sổ trượt 4 mẫu. | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-02 | Tỉ lệ đang dùng: hiệu chỉnh khi chọn và đủ mẫu; thiếu mẫu thì dùng tỉ lệ tự đặt kèm lý do `calibration_insufficient`; không có tỉ lệ nào thì không ước tính, lý do `no_ratio`. | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-03 | Khách ước tính = túi × hệ số quán × tỉ lệ đang dùng, làm tròn; quán nhận đá theo đợt chỉ được ước tính theo tuần; ước tính theo tuần chỉ cho tuần trọn (đủ 7 ngày có số túi). | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-04 | Mức thường theo ngày = trung vị số túi cùng thứ trong 8 tuần trước (cần 3 ngày); theo tuần = trung vị tổng túi các tuần trọn trong 8 tuần trước (cần 3 tuần). | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-05 | Nhãn thời tiết: mưa ≥ 1 mm, mưa to ≥ 20 mm, nóng khi cao nhất ≥ 35 °C, lạnh khi cao nhất ≤ 15 °C; một tuần mang nhãn khi ít nhất 3 ngày mang nhãn đó. | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-06 | Ảnh hưởng của một nhãn = trung vị độ lệch các kỳ có nhãn trừ trung vị độ lệch các kỳ không có nhãn nào, cùng đơn vị kỳ; cần ít nhất 3 kỳ mỗi nhóm. | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-07 | Độ lệch chung của thị trường = trung vị độ lệch của các quán khác cùng kỳ, cần ít nhất 2 quán khác; không tính chính quán. | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-08 | Thị phần theo tuần chỉ tính trên các quán có tuần trọn (đủ 7 ngày đã ghi). | `backend/modules/rivals/src/calc.rs` | RIVALS |
| RULE-RIVALS-09 | Ngày lễ Nhật theo luật hiện hành gồm nghỉ bù, ngày nghỉ quốc dân, xuân phân và thu phân theo công thức, ngoại lệ 2019–2021; mỗi dòng sinh ra có khoá quy tắc, xoá thì chỉ ẩn. | `backend/modules/rivals/src/holidays.rs` | RIVALS |
| RULE-RIVALS-10 | Số khách thật chỉ ghi cho quán mình; không bỏ đánh dấu quán mình khi quán còn số khách thật. | `backend/modules/rivals/src/routes.rs` | RIVALS |
## 8. Yêu cầu phi chức năng và ràng buộc

| Mã | Yêu cầu | Mô tả | Ưu tiên | Nguồn | Thực hiện ở |
|---|---|---|---|---|---|
| NFR-001 | **Cách ly tenant** | Không request nào đọc hoặc ghi được dữ liệu của tenant khác. Ép ở tầng cơ sở dữ liệu bằng RLS và ở kiểu dữ liệu của mã. | Must | K-1, K-12 | [ARCH](ARCH.md) mục 6; K-1; GAP-001 |
| NFR-002 | **Dữ liệu ở đúng nơi** | Dữ liệu gốc và dữ liệu cá nhân của một pháp nhân chỉ nằm ở vùng được chỉ định cho pháp nhân đó. | Must | DEPLOY-AWS | [DEPLOY-AWS](DEPLOY-AWS.md) mục 5; GAP-009, GAP-033 |
| NFR-003 | **Scale ngang** | Tăng số bản chạy của tiến trình mà không đổi mã; việc nặng tách khỏi đường phục vụ request. | Must | ARCH | [ARCH](ARCH.md) mục 3; GAP-003 |
| NFR-004 | **Di động giữa các môi trường** | Cùng một image chạy trên máy lập trình, một máy chủ đơn và trên cloud; khác nhau chỉ ở cấu hình. | Must | ARCH | [ARCH](ARCH.md) mục 1 và 2 |
| NFR-005 | **Quan sát được** | Mỗi request có một dòng log có cấu trúc kèm mã dấu vết và tenant; mỗi lỗi có mã tra cứu. | Must | ERR-LOG, K-19 | [ERR-LOG](ERR-LOG.md) mục 5 và 6 |
| NFR-006 | **Lỗi nhất quán** | Mọi lỗi trả cùng một định dạng RFC 7807; nguyên nhân gốc không lộ ra ngoài. | Must | K-14 | [ERR-LOG](ERR-LOG.md) mục 2 tới 4; GAP-002 |
| NFR-007 | **Thử lại an toàn** | Gửi lại một request ghi dữ liệu với cùng Idempotency-Key không tạo bản ghi trùng. | Must | K-13 | K-13; [TEST-UNIT](TEST-UNIT.md) |
| NFR-008 | **Bảo vệ dữ liệu cá nhân** | Dữ liệu cá nhân được che trước khi gửi ra ngoài và không xuất hiện trong log. | Must | K-5 | K-5; GAP-016, GAP-034 |
| NFR-009 | **Kiểm toán được** | Mọi quyết định tự động và mọi lượt gọi AI có bản ghi chỉ ghi thêm. | Must | K-6 | K-6 |
| NFR-010 | **Độ chính xác số liệu** | Tiền và tỉ lệ dùng số thập phân chính xác, không dùng số thực dấu phẩy động. | Must | K-9 | K-9; [REBUILD-RUST](REBUILD-RUST.md) mục 3.1 |
| NFR-011 | **Đa ngôn ngữ** | Giao diện có tiếng Việt, Anh, Nhật, Hàn, Trung; thông báo dịch theo mã. | Should | frontend/lib/i18n | [WEB](WEB.md) mục 6 |
| NFR-012 | **Nhiều múi giờ và tiền tệ** | Ngày giờ hiển thị theo múi giờ của chi nhánh; số liệu hợp nhất quy về một tiền tệ có ghi tỉ giá. | Should | DEPLOY-AWS | [DEPLOY-AWS](DEPLOY-AWS.md) mục 5; GAP-009 |
| NFR-013 | **Khôi phục sau sự cố** | Có sao lưu và quy trình khôi phục được diễn tập; mục tiêu theo từng loại sự cố đã chốt ở DEPLOY-AWS mục 8 (CR-008). | Must | DEPLOY-AWS | [DEPLOY-AWS](DEPLOY-AWS.md) mục 8; GAP-011 |
| NFR-014 | **Một kho bí mật** | Bí mật ở môi trường production chỉ nằm trong kho bí mật, không nằm trong biến môi trường hay mã nguồn. | Must | K-18 | [ARCH](ARCH.md) mục 2 (`SecretStore`); K-18 |
| NFR-015 | **Bằng chứng đồng ý không sửa được** | Bản ghi đồng ý và các phiên bản chính sách đã phát hành chỉ ghi thêm; không sửa, không xoá. | Must | SRS-CONSENT | [SRS-CONSENT](SRS-CONSENT.md) mục 2 và 4 |
| Mã | Yêu cầu | Mô tả | Ưu tiên | Nguồn | Thực hiện ở |
|---|---|---|---|---|---|
| CON-001 | **Backend viết bằng Rust** | Đích cuối: toàn bộ backend viết bằng Rust, không còn Java hay Python. Trong giai đoạn chuyển, động cơ phân tích Python còn phục vụ cho tới khi lát A4 nghiệm thu (CON-004). | Must | CR-002 | [REBUILD-RUST](REBUILD-RUST.md) |
| CON-002 | **Frontend là Next.js** | Giữ frontend Next.js; cổng doanh nghiệp duy nhất là /p2. | Must | CR-001, CR-002 | [WEB](WEB.md); CR-001 |
| CON-003 | **Postgres là cơ sở dữ liệu chính** | Giữ schema và RLS hiện có. | Must | REBUILD-RUST | [DOMAIN](DOMAIN.md) |
| CON-004 | **Phần phân tích xây sau** | Các động cơ phân tích hiện viết bằng Python được xây lại sau, theo bốn lát A1 tới A4; trong lúc chờ, động cơ cũ tiếp tục phục vụ sau lớp cửa vào. | Must | CR-003, CR-009 | [PLAN-GAPS](PLAN-GAPS.md) mục 2 |
| CON-005 | **Chưa có hạ tầng AWS** | Hệ thống phải chạy đầy đủ không cần dịch vụ cloud nào, và chuyển lên AWS chỉ bằng đổi cấu hình và thêm bộ nối. | Must | CR-006 | [ARCH](ARCH.md) |
| CON-006 | **Mô hình AI nội bộ là mặc định** | Không gọi nhà cung cấp AI bên ngoài khi khách chưa đồng ý. | Must | K-4 | K-4; GAP-013 |
| CON-007 | **Tài liệu đi trước mã** | Lát cắt nào của bản xây lại cũng bắt đầu từ tài liệu đã duyệt của lát đó. | Must | DOC-CONTROL | [DOC-CONTROL](DOC-CONTROL.md), [AGENT-OPS](AGENT-OPS.md) |
## 9. Tiêu chí chấp nhận

**AC-001 · Cách ly tenant**

- Người dùng của tenant A không đọc được bất kỳ dòng nào của tenant B qua bất kỳ endpoint nào
- Việc nền quét nhiều tenant chạy được trên kết nối đã dùng cho tenant
- Có kiểm thử tự động mang mã K-1 và K-12

**AC-002 · Từ tệp tới dữ liệu dùng được**

- Nạp một tệp bảng tính, nhận diện cột, làm sạch và chấm chất lượng không cần thao tác kỹ thuật
- Nạp lại cùng tệp không tạo dữ liệu trùng
- Mỗi luật làm sạch đã chạy có dấu vết kèm mẫu trước và sau

**AC-003 · Phát hiện có độ tin cậy**

- Mỗi dự đoán hiển thị kết quả kiểm chứng trên quá khứ
- Khi mô hình không hơn đoán bừa, giao diện nói rõ điều đó
- Khi không đủ dữ liệu, hệ thống nêu lý do thay vì đưa ra con số

**AC-004 · Lỗi và log**

- Mọi lỗi trả cùng một định dạng có mã tra cứu
- Nguyên nhân gốc không xuất hiện trong phản hồi
- Tìm được dòng log của một lỗi từ mã lỗi người dùng cung cấp

**AC-005 · Một image, nhiều môi trường**

- Cùng một image chạy trên máy lập trình và trên máy chủ thử nghiệm chỉ khác cấu hình
- Thay bộ nối hàng đợi, kho tệp, kho bí mật không đổi mã nghiệp vụ
- Tăng số bản chạy không làm sai kết quả

**AC-006 · Giám sát của con người**

- Quy trình rủi ro cao dừng chờ duyệt trước bước có tác động không đảo ngược
- Người duyệt cho chạy tiếp hoặc dừng; dừng thì các bước đã chạy được hoàn tác
- Mọi lần duyệt có bản ghi

**AC-007 · Tài liệu khớp mã**

- Lệnh kiểm của bộ tài liệu đạt trên nhánh chính
- Thêm migration, endpoint hoặc trang mà không cập nhật tài liệu thì CI báo lỗi
- Mọi yêu cầu chức năng truy được tới use case và màn hình

**AC-008 · Đồng ý chính sách**

- Gọi thẳng API đăng ký không kèm phiên bản chính sách đã đồng ý thì không tài khoản nào được tạo
- Tài khoản chưa đồng ý bản hiện hành chỉ gọi được endpoint xem chính sách, đồng ý và đăng xuất
- Phát hành phiên bản mới có bắt đồng ý lại thì mọi tài khoản phải đồng ý ở lần đăng nhập kế tiếp
- Với một người dùng bất kỳ, xuất được họ đã đồng ý văn bản nào, phiên bản nào, lúc nào, bằng cách nào
- Ô đồng ý không bao giờ được đánh dấu sẵn

## 10. Use case

Danh mục đầy đủ ở [UC](UC.md).

## 11. Hiện trạng so với yêu cầu

Bảng dưới đếm yêu cầu chức năng theo hiện trạng trong mã nguồn hiện tại, và màn hình theo mức độ đã nối API thật. Đây là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 12. Rủi ro, giả định, phụ thuộc

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| R-01 | **Viết lại mất hành vi nghiệp vụ** | Hành vi nằm trong khoảng 90 nghìn dòng kiểm thử của hệ thống cũ có thể không được chuyển sang. | Cao | Mỗi lát cắt chuyển ca kiểm thử nghiệp vụ của phần đó trước khi xoá service cũ; hợp đồng API là thước đo | Đội phát triển |
| R-02 | **Khách mất tính năng phân tích trong lúc xây lại** | Khách mất tính năng đang dùng (dự đoán rời bỏ, phân nhóm). | Cao | Động cơ cũ tiếp tục phục vụ sau lớp cửa vào cho tới khi bản Rust thay xong và qua phép so tương đương (CR-009) | Product Owner |
| R-03 | **Tài liệu lệch mã** | Tài liệu viết tay lệch dần khỏi mã nguồn. | Trung bình | Sổ sinh từ mã; công cụ đối chiếu mọi dẫn chiếu; cổng kiểm trong CI | Đội phát triển |
| R-04 | **Yêu cầu pháp lý về dữ liệu ở từng nước** | Mỗi nước có quy định riêng về lưu và chuyển dữ liệu cá nhân. | Cao | Thiết kế cell theo vùng; yêu cầu cụ thể do bộ phận pháp lý xác nhận | Product Owner |
| R-05 | **Nhiều màn hình còn là bản dựng tĩnh** | Một phần màn hình ver 2 chưa nối API thật; khách có thể hiểu nhầm là tính năng đã có. | Trung bình | Tài liệu SRD ghi rõ hiện trạng từng màn hình; mỗi lát cắt nối màn hình của lát đó | Đội phát triển |
| R-06 | **Kết quả làm sạch khác giữa hai hệ** | Thư viện xử lý bảng của Rust có thể cho kết quả khác thư viện Python ở trường hợp biên. | Trung bình | Bộ tệp mẫu chạy qua cả hai và so từng dòng trước khi thay | Đội phát triển |
| R-07 | **Một người, nhiều việc** | Khối lượng xây lại lớn so với nhân lực. | Cao | Làm theo lát cắt có nghiệm thu; một tiến trình thay vì sáu; tài liệu và agent hỗ trợ | Product Owner |
| R-08 | **Lưu dữ liệu khách Việt Nam tại Nhật** | Vùng chính là Tokyo; theo cách hiểu của đội sản phẩm, lưu dữ liệu cá nhân của khách Việt Nam tại đó nhiều khả năng là chuyển dữ liệu ra nước ngoài. | Cao | Hoàn thành thủ tục trước khi đưa dữ liệu thật lên (GAP-033); có thể thêm cell tại Việt Nam cho khách bắt buộc lưu trong nước | Product Owner |
Danh sách đầy đủ: [RAID](RAID.md).

## 13. Tiêu chí thành công

| Tiêu chí | Cách kiểm |
|---|---|
| Một doanh nghiệp mới đi hết vòng sáu bước trên dữ liệu thật của mình | Kịch bản nghiệm thu với khách đầu tiên |
| Không có lộ dữ liệu giữa các tenant | Bộ kiểm thử bất biến; kiểm thử xâm nhập |
| Mọi phát hiện hiển thị kèm mức tin cậy đúng | Kiểm thử AI ở [TEST-AI](TEST-AI.md) |
| Cùng một image chạy ở mọi môi trường | AC-005 |
| Bộ tài liệu khớp mã nguồn | Lệnh kiểm của bộ tài liệu đạt trong CI |

## 14. Định nghĩa "xong" của một lát cắt

1. Tài liệu của lát cắt (FDD, PRD, SRD liên quan) ở trạng thái Đã duyệt.
2. Màn hình của lát cắt chạy với backend mới, trên dữ liệu thật.
3. Kiểm thử hợp đồng API và kiểm thử bất biến liên quan đều đạt.
4. Ca kiểm thử chức năng của các use case trong lát cắt đều đạt.
5. Service cũ tương ứng đã xoá; bộ tài liệu đã cập nhật.
