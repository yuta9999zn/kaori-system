---
code: UC
title: "Danh mục use case"
doc_type: business
version: 0.4.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/business/UC.md
hash: sha256:29419d31cfe594e54c39d7dba955497b08c5d8ba218899ca2006feeebbf921ed
---

# Danh mục use case

Toàn bộ use case của hệ thống. Luồng chi tiết của mỗi use case nằm ở tài liệu PRD của phân hệ tương ứng.

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-IDENTITY-01 | Đăng nhập bằng email và mật khẩu | MANAGER, OPERATOR, ANALYST, VIEWER | Vào cổng doanh nghiệp với đúng pháp nhân và vai của mình | FR-IDENTITY-001, FR-IDENTITY-002, FR-IDENTITY-003, FR-IDENTITY-040 |
| UC-IDENTITY-03 | Khôi phục mật khẩu | Người dùng doanh nghiệp, nhân viên Kaori (SUPER_ADMIN, ADMIN, SUPPORT) | Đặt được mật khẩu mới khi quên mật khẩu cũ, khi chưa có kênh gửi thư | FR-IDENTITY-006, FR-IDENTITY-007 |
| UC-IDENTITY-04 | Nhận lời mời và đặt mật khẩu | Người được mời (người dùng doanh nghiệp hoặc nhân viên Kaori) | Kích hoạt tài khoản được mời và vào hệ thống | FR-IDENTITY-009, FR-IDENTITY-026 |
| UC-IDENTITY-05 | Duy trì và kết thúc phiên làm việc | MANAGER, OPERATOR, ANALYST, VIEWER | Làm việc liên tục quá 15 phút mà không phải đăng nhập lại, và thoát an toàn khi xong | FR-IDENTITY-004, FR-IDENTITY-005, FR-IDENTITY-037, FR-IDENTITY-039 |
| UC-IDENTITY-06 | Quản lý vai trò thành viên | MANAGER | Mỗi thành viên có đúng vai cần cho công việc của họ | FR-IDENTITY-017, FR-IDENTITY-018 |
| UC-IDENTITY-07 | Đổi mật khẩu khi đang đăng nhập | MANAGER, OPERATOR, ANALYST, VIEWER, nhân viên Kaori | Thay mật khẩu đang dùng mà không cần token đặt lại | FR-IDENTITY-008 |
| UC-IDENTITY-08 | Đồng ý chính sách khi nhận lời mời | Người được mời | Kích hoạt tài khoản sau khi đã đọc và đồng ý hai văn bản bắt buộc | FR-IDENTITY-026, FR-IDENTITY-030, FR-IDENTITY-032 |
| UC-IDENTITY-09 | Đồng ý lại khi đăng nhập | Người dùng doanh nghiệp, nhân viên Kaori | Tiếp tục dùng hệ thống sau khi chính sách thay đổi hoặc ở lần đăng nhập đầu | FR-IDENTITY-027, FR-IDENTITY-028, FR-IDENTITY-029, FR-IDENTITY-030 |
| UC-IDENTITY-10 | Bật MFA cho tài khoản | MANAGER, OPERATOR, ANALYST, VIEWER, nhân viên Kaori | Tài khoản đòi mã TOTP ở các lần đăng nhập sau | FR-IDENTITY-019, FR-IDENTITY-038, FR-IDENTITY-002 |
| UC-IDENTITY-11 | Đổi pháp nhân làm việc | MANAGER, OPERATOR, ANALYST, VIEWER | Làm việc ở một pháp nhân khác trong tập đoàn mà không đăng nhập lại | FR-IDENTITY-033, FR-IDENTITY-034 |
| UC-ORG-01 | Xem cơ cấu pháp nhân | MANAGER, OPERATOR, ANALYST, VIEWER | Thấy mình được làm việc ở những pháp nhân nào và pháp nhân gồm chi nhánh, phòng ban nào | FR-ORG-001, FR-ORG-005 |
| UC-ORG-04 | Mời người dùng | MANAGER | Đồng nghiệp có tài khoản với đúng vai ở đúng pháp nhân | FR-ORG-011, FR-ORG-028, FR-ORG-031 |
| UC-ORG-05 | Thu hồi quyền hoặc đổi vai người dùng | MANAGER | Quyền của từng người khớp với công việc hiện tại của họ | FR-ORG-012, FR-ORG-025, FR-ORG-028 |
| UC-ORG-09 | Xem danh sách người dùng | MANAGER | Biết ai đang có quyền ở pháp nhân, với vai và trạng thái nào | FR-ORG-010 |
| UC-ORG-10 | Nhận doanh nghiệp từ Kaori | MANAGER đầu tiên | Bắt đầu dùng hệ thống với cơ cấu Kaori đã dựng và mời đội của mình | FR-ORG-030, FR-ORG-011 |
| UC-ORG-11 | Xem quyền của vai mình | MANAGER, OPERATOR, ANALYST, VIEWER | Biết vai của mình ở pháp nhân đang làm việc được làm những gì | FR-ORG-026 |
| UC-DATA-01 | Tải file dữ liệu lên Bronze | OPERATOR | Đưa file Excel/CSV thô vào hệ thống mà không cần code | FR-DATA-001, FR-DATA-002, FR-DATA-003, FR-DATA-004 |
| UC-DATA-02 | Xác nhận ánh xạ cột | OPERATOR | Cho hệ thống biết mỗi cột trong file là thông tin gì | FR-DATA-005, FR-DATA-006, FR-DATA-007 |
| UC-DATA-03 | Làm sạch dữ liệu thành Silver | OPERATOR | Có dữ liệu sạch, đúng kiểu để phân tích | FR-DATA-008, FR-DATA-009, FR-DATA-010, FR-DATA-011, FR-DATA-012, FR-DATA-016 |
| UC-DATA-04 | Xem dấu vết làm sạch | ANALYST | Biết luật nào đã đổi gì trên dữ liệu trước khi tin kết quả | FR-DATA-015 |
| UC-DATA-05 | Theo dõi lịch sử pipeline | MANAGER | Biết file nào đã chạy, đang ở bước nào, lỗi gì | FR-DATA-017, FR-DATA-018 |
| UC-DATA-06 | Khám phá dữ liệu ba tầng | ANALYST | Xem doanh nghiệp đang có dữ liệu gì ở Bronze, Silver, Gold và nguồn gốc của nó | FR-DATA-019, FR-DATA-020, FR-DATA-021, FR-DATA-023 |
| UC-DATA-07 | Tải Silver hoặc Gold về máy | ANALYST | Dùng dữ liệu đã sạch trong công cụ khác | FR-DATA-022 |
| UC-DATA-08 | Đóng run làm sạch mồ côi | Hệ thống | Không để người dùng chờ vô hạn khi tiến trình làm sạch chết đột ngột | FR-DATA-024 |
| UC-ANALYSIS-01 | Chạy phân tích theo mẫu | ANALYST | Có số liệu, biểu đồ và nhận xét từ dữ liệu vừa làm sạch | FR-ANALYSIS-001, FR-ANALYSIS-002, FR-ANALYSIS-003, FR-ANALYSIS-004 |
| UC-ANALYSIS-02 | Kiểm chứng mô hình dự báo rời bỏ | MANAGER | Biết có nên hành động theo nhóm khách nguy cơ cao hay không | FR-ANALYSIS-005, FR-ANALYSIS-006 |
| UC-ANALYSIS-03 | Chạy phân tích trung cấp theo khung | ANALYST | Trả lời một câu hỏi kinh doanh dựa trên nhiều nguồn dữ liệu | FR-ANALYSIS-012, FR-ANALYSIS-014 |
| UC-ANALYSIS-04 | Chạy và duyệt phân tích nâng cao | MANAGER | Dùng AI ngoài cho câu hỏi khó trong khi vẫn kiểm soát việc dữ liệu rời hệ thống | FR-ANALYSIS-012, FR-ANALYSIS-013, FR-ANALYSIS-014 |
| UC-ANALYSIS-05 | Sinh khung phân tích | ANALYST | Có bản SWOT, 6W, 2H hoặc Fishbone cho một câu hỏi cụ thể | FR-ANALYSIS-016, FR-ANALYSIS-017 |
| UC-ANALYSIS-06 | Xem trang chủ và insight | MANAGER | Nắm tình hình doanh nghiệp và các nhận định đáng chú ý trong một màn | FR-ANALYSIS-019, FR-ANALYSIS-021, FR-ANALYSIS-022 |
| UC-ANALYSIS-07 | Đánh giá sức khoẻ doanh nghiệp | MANAGER | Biết doanh nghiệp đang ở giai đoạn nào và nên bổ sung gì | FR-ANALYSIS-024 |
| UC-ANALYSIS-08 | Xem giá trị AI và ROI | MANAGER | Biết AI đang tạo ra nhiều hơn hay ít hơn chi phí vận hành | FR-ANALYSIS-025 |
| UC-AI-01 | Hỏi trợ lý Kaori | MANAGER, OPERATOR, ANALYST, VIEWER | Nhận câu trả lời bằng tiếng Việt dựa trên số liệu thật của doanh nghiệp. | FR-AI-017, FR-AI-018, FR-AI-019, FR-AI-001 |
| UC-AI-02 | Chọn động cơ AI và nhập khoá vendor | MANAGER | Quyết định doanh nghiệp dùng Qwen tại chỗ hay vendor bên ngoài, bằng khoá của chính mình. | FR-AI-013, FR-AI-014, FR-AI-016, FR-AI-003 |
| UC-AI-03 | Chạy thử một câu | MANAGER, OPERATOR, ANALYST, VIEWER | Biết chắc câu hỏi của mình đang được model nào xử lý và ở đâu. | FR-AI-015, FR-AI-008, FR-AI-011 |
| UC-AI-04 | Thêm tri thức riêng của doanh nghiệp | MANAGER, OPERATOR, ANALYST, VIEWER | Đưa quy trình, mục tiêu, quy định nội bộ vào kho để AI có căn cứ khi trả lời. | FR-AI-021, FR-AI-012 |
| UC-AI-05 | Tra cứu kho tri thức | MANAGER, OPERATOR, ANALYST, VIEWER | Tìm tri thức liên quan tới một câu hỏi theo ngữ nghĩa. | FR-AI-021 |
| UC-AI-06 | Gọi suy luận qua cửa LLM | Hệ thống | Một service nội bộ nhận kết quả suy luận đã qua đủ các bước kiểm soát. | FR-AI-001, FR-AI-002, FR-AI-003, FR-AI-004, FR-AI-005, FR-AI-006, FR-AI-007, FR-AI-008, FR-AI-009, FR-AI-010, FR-AI-011 |
| UC-AI-07 | Chỉnh tham số AI cấp nền tảng | SUPER_ADMIN, ADMIN | Điều chỉnh các ngưỡng vận hành AI mà không phải triển khai lại. | FR-AI-025 |
| UC-AI-08 | Hỏi đáp trên tài liệu qua RAG | Hệ thống | Nhận câu trả lời có trích dẫn từ kho dữ liệu của tenant. | FR-AI-023, FR-AI-022 |
| UC-DOCS-01 | Nộp tài liệu vào kho | MANAGER, OPERATOR | Đưa một file vào đúng thư mục của kho để tra cứu và phân tích về sau. | FR-DOCS-001, FR-DOCS-002, FR-DOCS-012 |
| UC-DOCS-02 | Thiết lập mẫu loại tài liệu cho thư mục | MANAGER | Chuẩn hoá thuộc tính và bố cục cho một loại tài liệu để mọi tài liệu cùng loại điền giống nhau. | FR-DOCS-004, FR-DOCS-005, FR-DOCS-006, FR-DOCS-007, FR-DOCS-008 |
| UC-DOCS-03 | Soạn tài liệu theo mẫu | MANAGER, OPERATOR | Viết một tài liệu ngay trong hệ thống theo bộ khung của mẫu, có lịch sử phiên bản. | FR-DOCS-009, FR-DOCS-010 |
| UC-DOCS-04 | Tạo và ký hợp đồng | MANAGER, OPERATOR | Lập hợp đồng với các bên và thu đủ chữ ký để hợp đồng có hiệu lực. | FR-DOCS-016, FR-DOCS-017 |
| UC-DOCS-05 | Cấu hình chuỗi phê duyệt | MANAGER | Định nghĩa ai duyệt, theo mấy cấp và trong bao lâu, để gắn vào cổng phê duyệt của workflow. | FR-DOCS-019, FR-DOCS-022 |
| UC-DOCS-06 | Duyệt yêu cầu đang chờ | MANAGER, approver | Xem các yêu cầu đang chờ mình và ra quyết định duyệt hoặc từ chối. | FR-DOCS-020, FR-DOCS-019, FR-DOCS-021 |
| UC-DOCS-07 | Phân tích bộ hồ sơ gọi vốn | MANAGER | Biết bộ hồ sơ gọi vốn còn thiếu gì và các tài liệu có mâu thuẫn số liệu với nhau ở đâu trước khi gửi nhà đầu tư. | FR-DOCS-023, FR-DOCS-024 |
| UC-WORKFLOW-01 | Bootstrap quy trình theo ngành | MANAGER | Có sẵn phòng ban và workflow mẫu của ngành mình thay vì dựng từ trang trắng. | FR-WORKFLOW-019 |
| UC-WORKFLOW-02 | Tạo workflow | MANAGER, OPERATOR | Có một workflow nháp gắn với phòng ban để bắt đầu chỉnh sửa. | FR-WORKFLOW-001, FR-WORKFLOW-002, FR-WORKFLOW-021 |
| UC-WORKFLOW-03 | Chỉnh sửa workflow trong builder | MANAGER, OPERATOR | Mô tả đúng các bước, nhánh và người duyệt của quy trình. | FR-WORKFLOW-003, FR-WORKFLOW-004, FR-WORKFLOW-006, FR-WORKFLOW-007, FR-WORKFLOW-022 |
| UC-WORKFLOW-04 | Chạy thử và kích hoạt workflow | MANAGER | Đưa workflow sang trạng thái chạy sau khi chắc chắn không còn chỗ hở. | FR-WORKFLOW-009, FR-WORKFLOW-010, FR-WORKFLOW-011 |
| UC-WORKFLOW-05 | Chạy workflow | MANAGER, OPERATOR | Thực thi các bước của workflow trên dữ liệu thật. | FR-WORKFLOW-012, FR-WORKFLOW-013, FR-WORKFLOW-014, FR-WORKFLOW-010 |
| UC-WORKFLOW-06 | Duyệt cổng giám sát của workflow rủi ro cao | MANAGER | Con người quyết định trước khi workflow rủi ro cao thực hiện bước khó đảo ngược. | FR-WORKFLOW-017, FR-WORKFLOW-016 |
| UC-WORKFLOW-07 | Dừng một lần chạy | MANAGER | Ngừng ngay một lần chạy và hoàn tác các tác động đã xảy ra. | FR-WORKFLOW-018, FR-WORKFLOW-015 |
| UC-WORKFLOW-08 | Xử lý mục chết trong DLQ | SUPER_ADMIN, ADMIN | Thấy các mục bị kẹt ở một chỗ và đưa chúng chạy lại. | FR-WORKFLOW-025 |
| UC-DECISION-01 | Tra cứu nhật ký quyết định | ANALYST | Tìm các quyết định tự động của hệ thống trong một khoảng thời gian hoặc theo từ khoá để kiểm tra. | FR-DECISION-001, FR-DECISION-003, FR-DECISION-006 |
| UC-DECISION-02 | Ghi đè quyết định của AI | MANAGER | Sửa một quyết định mà AI chọn sai và để lại lý do cho việc cải thiện về sau. | FR-DECISION-005, FR-DECISION-007, FR-DECISION-008, FR-DECISION-009 |
| UC-DECISION-03 | Xuất nhật ký quyết định ra CSV | ANALYST | Lấy nhật ký quyết định ra tệp để kiểm toán hoặc phân tích ngoài hệ thống. | FR-DECISION-004 |
| UC-DECISION-04 | Ghi nhận và theo dõi rủi ro | MANAGER | Đưa một rủi ro vào sổ, giao người phụ trách và theo dõi tiến độ giảm thiểu. | FR-DECISION-010, FR-DECISION-011 |
| UC-DECISION-05 | Xuất sổ rủi ro ra CSV | ANALYST | Có tệp sổ rủi ro để đưa vào báo cáo hoặc gửi cho bên ngoài. | FR-DECISION-012 |
| UC-DECISION-06 | Thiết lập quy tắc cảnh báo | MANAGER | Khai báo ngưỡng cảnh báo riêng của doanh nghiệp và xem các cảnh báo hệ thống đã bắn. | FR-DECISION-013, FR-DECISION-014 |
| UC-DECISION-07 | Quản lý OKR theo quý | MANAGER | Đặt mục tiêu của quý và biết mục tiêu nào đang chậm so với thời gian. | FR-DECISION-016, FR-DECISION-017 |
| UC-DECISION-08 | Sinh báo cáo tự động | MANAGER | Có một báo cáo tổng hợp do AI viết từ các kết quả phân tích gần nhất. | FR-DECISION-020, FR-DECISION-021, FR-DECISION-025 |
| UC-DECISION-09 | Gửi báo cáo cho người nhận | MANAGER | Chuyển một báo cáo đã hoàn tất tới những người cần đọc qua email. | FR-DECISION-023 |
| UC-CUSTOMER-01 | Tra cứu hồ sơ khách hàng | OPERATOR | Tìm một khách hàng và xem hồ sơ cùng các hợp đồng đã ký với khách đó. | FR-CUSTOMER-001, FR-CUSTOMER-002 |
| UC-CUSTOMER-02 | Tra cứu hồ sơ nhà cung cấp | OPERATOR | Tìm một nhà cung cấp và xem hồ sơ cùng các hợp đồng với nhà cung cấp đó. | FR-CUSTOMER-003, FR-CUSTOMER-004 |
| UC-CUSTOMER-03 | Theo dõi hợp đồng đối tác | MANAGER | Nắm các hợp đồng đang hiệu lực hoặc đang xem xét với khách hàng và nhà cung cấp. | FR-CUSTOMER-005, FR-CUSTOMER-006, FR-CUSTOMER-007 |
| UC-CUSTOMER-04 | Xem khách hàng có rủi ro và chỉ số North Star | MANAGER | Biết doanh nghiệp đang có bao nhiêu doanh thu có nguy cơ mất, đã xử lý được bao nhiêu và khách nào cần ưu tiên. | FR-CUSTOMER-008, FR-CUSTOMER-009, FR-CUSTOMER-010 |
| UC-CUSTOMER-05 | Đánh dấu khách hàng đã được xử lý | OPERATOR | Ghi nhận rằng một khách hàng có rủi ro đã được liên hệ hoặc chăm sóc, để doanh thu của khách đó được tính vào North Star. | FR-CUSTOMER-011, FR-CUSTOMER-012 |
| UC-COMPLIANCE-01 | Phân loại rủi ro một AI-use | MANAGER | Ghi nhận mức rủi ro theo EU AI Act của một ứng dụng AI hoặc workflow để hệ thống áp đúng kiểm soát. | FR-COMPLIANCE-001, FR-COMPLIANCE-002 |
| UC-COMPLIANCE-02 | Rà soát sổ đăng ký AI-use | ANALYST | Xem doanh nghiệp đang có những AI-use nào, mức rủi ro và kiểm soát bắt buộc của từng cái. | FR-COMPLIANCE-003, FR-COMPLIANCE-004 |
| UC-COMPLIANCE-03 | Chặn workflow bị phân loại cấm | Hệ thống | Không để một AI-use bị cấm theo Art 5 được đưa vào vận hành. | FR-COMPLIANCE-005 |
| UC-COMPLIANCE-04 | Phê duyệt bước có tác động của workflow rủi ro cao | MANAGER | Bảo đảm có người chịu trách nhiệm xem xét trước khi AI thực hiện hành động khó đảo ngược. | FR-COMPLIANCE-006, FR-COMPLIANCE-007 |
| UC-COMPLIANCE-05 | Gắn nhãn và ghi vết nội dung do AI tạo | Hệ thống | Người nhận luôn biết nội dung do AI tạo và mọi lời gọi AI đều truy vết được. | FR-COMPLIANCE-008, FR-COMPLIANCE-009, FR-COMPLIANCE-017, FR-COMPLIANCE-018 |
| UC-COMPLIANCE-06 | Ghi nhận và theo dõi sự cố AI | ADMIN | Có sổ sự cố để giám sát sau triển khai và nhận ra sự cố phải báo cáo. | FR-COMPLIANCE-013, FR-COMPLIANCE-014, FR-COMPLIANCE-015 |
| UC-COMPLIANCE-07 | Xoay khoá mã hoá trường của tenant | ADMIN | Thay khoá mã hoá định kỳ hoặc sau sự cố mà không mất khả năng đọc dữ liệu cũ. | FR-COMPLIANCE-022, FR-COMPLIANCE-023, FR-COMPLIANCE-024 |
| UC-PLATFORM-01 | Đăng nhập cổng nền tảng | SUPER_ADMIN, ADMIN, SUPPORT, CSM | Vào cổng quản trị với một phiên đã qua MFA | FR-PLATFORM-001, FR-PLATFORM-002, FR-PLATFORM-004 |
| UC-PLATFORM-02 | Bật MFA cho tài khoản nhân viên | SUPER_ADMIN, ADMIN, SUPPORT, CSM | Dùng được cổng quản trị | FR-PLATFORM-003, FR-PLATFORM-004 |
| UC-PLATFORM-03 | Dựng cơ cấu doanh nghiệp | SUPER_ADMIN, ADMIN | Khách mới có workspace, pháp nhân, chi nhánh và phòng ban sẵn sàng trước khi mời người quản lý (D13) | FR-PLATFORM-009, FR-PLATFORM-030, FR-PLATFORM-031 |
| UC-PLATFORM-04 | Đình chỉ hoặc đóng workspace | SUPER_ADMIN, ADMIN | Trạng thái workspace khớp với hợp đồng hiện tại của khách | FR-PLATFORM-010 |
| UC-PLATFORM-05 | Mời người quản lý đầu tiên | SUPER_ADMIN, ADMIN, CSM | Pháp nhân có người quản lý đầu tiên để tự mời đội của mình (D21) | FR-PLATFORM-011, FR-PLATFORM-035 |
| UC-PLATFORM-06 | Mời và gán nhân viên Kaori | SUPER_ADMIN | Đúng người trong đội Kaori có tài khoản với đúng vai và đúng workspace | FR-PLATFORM-015, FR-PLATFORM-016, FR-PLATFORM-029 |
| UC-PLATFORM-08 | Thu hồi phiên đăng nhập | SUPER_ADMIN, ADMIN, SUPPORT, CSM | Chấm dứt phiên trên thiết bị không còn dùng hoặc đáng ngờ | FR-PLATFORM-005 |
| UC-PLATFORM-10 | Tạo SUPER_ADMIN đầu tiên | Người vận hành, SUPER_ADMIN đầu tiên | Hệ thống trống có người quản trị đầu tiên | FR-PLATFORM-028 |
| UC-PLATFORM-11 | Phát hành phiên bản chính sách | SUPER_ADMIN | Văn bản bắt buộc mới có hiệu lực và mọi tài khoản đồng ý lại khi cần | FR-PLATFORM-026, FR-PLATFORM-037 |
| UC-PLATFORM-12 | Đặt lại mật khẩu cho người dùng | SUPER_ADMIN, ADMIN, SUPPORT | Người dùng quên mật khẩu lấy lại được tài khoản khi chưa có kênh thư | FR-PLATFORM-034, FR-PLATFORM-033, FR-PLATFORM-042 |
| UC-PLATFORM-13 | Xử lý hàng đợi việc lỗi | SUPER_ADMIN | Không việc nền nào bị bỏ quên trong hàng đợi lỗi | FR-PLATFORM-038 |
| UC-RIVALS-01 | Thiết lập theo dõi đối thủ | MANAGER | Có danh sách quán mình và quán đối thủ, vị trí và cách tính tỉ lệ để bắt đầu ghi số liệu | FR-RIVALS-001, FR-RIVALS-003, FR-RIVALS-008, FR-RIVALS-015 |
| UC-RIVALS-02 | Ghi số đá hằng ngày | MANAGER, OPERATOR | Ghi số túi đá của mọi quán trong ngày, và số khách thật của quán mình | FR-RIVALS-004, FR-RIVALS-005 |
| UC-RIVALS-03 | Xem bảng số đá và khách ước tính | MANAGER, OPERATOR, ANALYST, VIEWER | Biết mỗi quán có khoảng bao nhiêu khách một ngày, một tuần | FR-RIVALS-006, FR-RIVALS-007, FR-RIVALS-018, FR-RIVALS-019 |
| UC-RIVALS-04 | Xuất Excel hoặc in PDF | MANAGER, OPERATOR, ANALYST, VIEWER | Có tệp gửi cho người khác hoặc lưu trữ | FR-RIVALS-009, FR-RIVALS-010 |
| UC-RIVALS-05 | Quản lý yếu tố và ngày lễ Nhật | MANAGER, OPERATOR | Có lịch các yếu tố có thể làm số đá lên xuống | FR-RIVALS-011, FR-RIVALS-012 |
| UC-RIVALS-06 | Lấy và sửa thời tiết | MANAGER, OPERATOR | Có thời tiết từng ngày để phân tích | FR-RIVALS-013, FR-RIVALS-014, FR-RIVALS-019 |
| UC-RIVALS-07 | Phân tích vì sao số đá lên xuống | MANAGER, ANALYST | Biết mưa, nóng, ngày lễ Nhật hay khuyến mãi làm số đá của đối thủ đổi bao nhiêu | FR-RIVALS-016, FR-RIVALS-017, FR-RIVALS-018 |
| UC-RIVALS-08 | Thôi theo dõi một quán | MANAGER, OPERATOR | Bỏ quán đã đóng cửa khỏi bảng mà không mất số liệu cũ | FR-RIVALS-002 |