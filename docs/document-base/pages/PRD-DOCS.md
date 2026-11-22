---
code: PRD-DOCS
title: "Yêu cầu sản phẩm: Tài liệu, hợp đồng và phê duyệt"
doc_type: prd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/DOCS.json
hash: sha256:67ef2b60b1050460a1f4e27bc818aea47d0daaa9353b483eb3b24e7428f861ca
---

# Yêu cầu sản phẩm: Tài liệu, hợp đồng và phê duyệt

| Mục | Nội dung |
|---|---|
| Phân hệ | Tài liệu, hợp đồng và phê duyệt (DOCS) |
| Tài liệu liên quan | [FDD-DOCS](FDD-DOCS.md) · [SRD-DOCS](SRD-DOCS.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ lưu và tổ chức tài liệu của doanh nghiệp theo thư mục, mẫu loại tài liệu và phiên bản; quản lý hợp đồng nhiều bên có ký nội bộ; cấu hình chuỗi phê duyệt; và phân tích cả bộ hồ sơ gọi vốn để bắt mâu thuẫn giữa các tài liệu.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-DOCS-001 | **Thư mục phân cấp trong kho** | Hệ thống phải cho tạo, đổi tên, liệt kê thư mục con theo trang và xoá mềm một thư mục cùng toàn bộ nhánh con; hai thư mục cùng cấp không được trùng tên. | Must | Đã có | `POST /document-folders` |
| FR-DOCS-002 | **Liệt kê và tải file trong thư mục** | Hệ thống phải liệt kê file của một thư mục theo trang và trả về byte gốc của file từ kho blob đánh khoá bằng SHA-256. | Must | Đã có | `GET /document-folders/{folder_id}/files` |
| FR-DOCS-003 | **Ngày nghiệp vụ, cây thời gian, tìm kiếm** | Hệ thống phải lưu ngày nghiệp vụ và loại kỳ (ngày, tuần, tháng, quý, năm) của tài liệu, đếm tài liệu theo mốc thời gian dựa trên ngày nghiệp vụ hoặc ngày tải lên, và tìm tài liệu theo tên, loại, trạng thái, khoảng ngày; giao diện hiện chưa có chỗ sửa ngày nghiệp vụ. | Should | Một phần | `services/ai-orchestrator/routers/document_repository.py` |
| FR-DOCS-004 | **Mẫu loại tài liệu** | Hệ thống phải cho tenant tạo, nhân bản và sửa mẫu loại tài liệu gồm metadata_schema, section_outline, nhãn mặc định; mẫu toàn cục chỉ đọc và trả 403 khi sửa. | Must | Đã có | `POST /document-templates` |
| FR-DOCS-005 | **Dựng bản nháp mẫu từ file** | Hệ thống phải nhận một file đã tải lên và dựng bản nháp mẫu loại tài liệu ở chế độ nền, trả 202 ngay. | Could | Đã có | `POST /document-templates/from-file` |
| FR-DOCS-006 | **Trang nghiệp vụ của thư mục** | Hệ thống phải lưu cho mỗi thư mục một trang gồm nội dung Markdown, mẫu gắn kèm và file mẫu; mỗi lần lưu thêm một dòng document_folder_version và khôi phục bản cũ tạo ra phiên bản mới. | Should | Đã có | `PATCH /document-folders/{folder_id}/page` |
| FR-DOCS-007 | **Thuộc tính tài liệu theo mẫu** | Hệ thống phải lưu thuộc tính của tài liệu theo metadata_schema của mẫu và trả cảnh báo thay vì từ chối khi giá trị chưa hợp lệ. | Should | Đã có | `PATCH /document-repository/{doc_id}/metadata` |
| FR-DOCS-008 | **Bảng chỉ mục tự sinh** | Hệ thống phải dựng bảng chỉ mục tài liệu của một thư mục với các cột lấy từ metadata_schema của mẫu. | Should | Đã có | `GET /document-repository/index` |
| FR-DOCS-009 | **Soạn tài liệu trong hệ thống** | Hệ thống phải cho tạo tài liệu soạn theo bộ khung của mẫu, tuỳ chọn để AI soạn nháp ở chế độ nền, và mỗi lần lưu nội dung tạo một phiên bản mới kèm lịch sử thay đổi tự sinh. | Should | Đã có | `POST /document-repository/authored` |
| FR-DOCS-010 | **Ghi chú theo tài liệu** | Hệ thống phải cho thêm, liệt kê và xoá mềm ghi chú gắn với một tài liệu, dùng chung cho mọi phiên bản của tài liệu đó. | Could | Đã có | `POST /document-repository/{doc_id}/notes` |
| FR-DOCS-011 | **Phân tích nhóm tài liệu** | Hệ thống phải nhận yêu cầu phân tích một nhóm hoặc một thư mục tài liệu, trả 202 kèm insight_id, tính thống kê từ thuộc tính có kiểu và để AI chỉ tổng hợp trên thống kê đó. | Should | Đã có | `POST /document-repository/insights` |
| FR-DOCS-012 | **Chấm độ sạch file bảng** | Hệ thống phải chấm một file bảng là sạch hay chưa sạch bằng quy tắc tất định theo ngưỡng cấu hình được; AI chỉ viết nhận xét và không quyết định kết quả. | Should | Đã có | `services/ai-orchestrator/reasoning/doc_cleanliness.py` |
| FR-DOCS-013 | **Yêu cầu tài liệu theo bước workflow** | Hệ thống phải cho khai báo cho mỗi bước workflow các tài liệu cần có, phân theo ba lớp input, output, reference, và trả về cây tài liệu workflow → bước → lớp. | Should | Đã có | `POST /workflows/{workflow_id}/nodes/{node_id}/doc-requirements` |
| FR-DOCS-014 | **Vòng đời bảy trạng thái của tài liệu** | Hệ thống phải chuyển tài liệu của bước workflow qua bảy trạng thái (chờ nộp, đã nộp, đang xem xét, đã duyệt, từ chối, yêu cầu bổ sung, hết hạn), từ chối bước chuyển không hợp lệ bằng 409 và cho nộp phiên bản mới thay bản cũ; giao diện chưa gọi các endpoint classify, transition, new-version. | Must | Một phần | `POST /workflow-documents/{attachment_id}/transition` |
| FR-DOCS-015 | **Phân tích một tài liệu** | Hệ thống phải phân tích một tài liệu đã nộp ở chế độ nền và trả về tóm tắt, các trường chính và danh sách rủi ro; rủi ro lấy từ quét từ khoá tất định và vẫn có khi model không chạy. | Should | Đã có | `POST /workflow-documents/{attachment_id}/analyze` |
| FR-DOCS-016 | **Tạo hợp đồng nhiều bên** | Hệ thống phải tạo hợp đồng ở trạng thái nháp kèm danh sách các bên và thứ tự ký, tự cấp số hợp đồng dạng HD-năm-số thứ tự, với chế độ ký all hoặc threshold. | Must | Đã có | `POST /contracts` |
| FR-DOCS-017 | **Gửi ký, ký nội bộ và từ chối** | Hệ thống phải chuyển hợp đồng nháp sang chờ ký, ghi mỗi chữ ký thành một dòng gồm người ký, thời điểm, IP và SHA-256 của văn bản, chuyển hợp đồng sang hiệu lực khi đủ chữ ký, và chuyển sang từ chối khi một bên từ chối. | Must | Đã có | `POST /contracts/{contract_id}/sign` |
| FR-DOCS-018 | **Hết hạn và thanh lý hợp đồng** | Hệ thống phải chuyển hợp đồng đang hiệu lực sang hết hạn hoặc thanh lý; hai trạng thái này đã khai trong máy trạng thái nhưng chưa có endpoint hay tác vụ nào thực hiện bước chuyển. | Should | Chưa có | `services/ai-orchestrator/workflow_runtime/contract_lifecycle.py` |
| FR-DOCS-019 | **Chuỗi phê duyệt nhiều cấp** | Hệ thống phải cho tạo chuỗi phê duyệt và thêm các cấp, mỗi cấp có danh sách vai trò duyệt, chế độ quyết định one, all hoặc majority, thời hạn SLA và cách xử lý khi quá hạn. | Must | Đã có | `POST /approval-chains/{chain_id}/levels` |
| FR-DOCS-020 | **Hộp việc chờ duyệt** | Hệ thống phải liệt kê các yêu cầu đang chờ người gọi duyệt trên mọi lần chạy, kèm tên workflow, bước, cấp trong chuỗi và thời gian SLA còn lại. | Must | Đã có | `GET /approval-inbox` |
| FR-DOCS-021 | **Uỷ quyền duyệt khi vắng mặt** | Hệ thống phải cho tạo, liệt kê và thu hồi uỷ quyền duyệt từ một người sang người khác; bản ghi uỷ quyền hiện chưa được dùng khi xét quyền duyệt và chưa có giao diện. | Should | Một phần | `POST /approval-delegations` |
| FR-DOCS-022 | **Vai trò chức năng theo phòng ban** | Hệ thống phải cho gán và gỡ một trong năm vai trò chức năng (executor, reviewer, approver, dept_manager, admin) cho người dùng trong một phòng ban và dùng ma trận quyền cố định để xét bảy thao tác trên tài liệu. | Should | Đã có | `POST /user-department-roles` |
| FR-DOCS-023 | **Bộ hồ sơ gọi vốn sáu loại tài liệu** | Hệ thống phải cho tạo bộ hồ sơ theo giai đoạn gọi vốn và gắn tài liệu của kho vào đúng một trong sáu loại đã khoá; mỗi loại giữ đúng một tài liệu hiện hành. | Must | Đã có | `POST /dossiers/{dossier_id}/members` |
| FR-DOCS-024 | **Phân tích cả bộ và bắt mâu thuẫn chéo** | Hệ thống phải phân tích bộ hồ sơ ở chế độ nền và trả báo cáo sáu phần (bản đồ hồ sơ, mâu thuẫn chéo, rủi ro, SWOT, đường đi, chỗ chưa đủ căn cứ) kèm trích dẫn nguồn; phần mâu thuẫn tính bằng mã, không dùng LLM. | Must | Đã có | `POST /dossiers/{dossier_id}/analyze` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-DOCS-01 | Là **MANAGER, OPERATOR**, tôi muốn Đưa một file vào đúng thư mục của kho để tra cứu và phân tích về sau. | UC-DOCS-01 |
| US-DOCS-02 | Là **MANAGER**, tôi muốn Chuẩn hoá thuộc tính và bố cục cho một loại tài liệu để mọi tài liệu cùng loại điền giống nhau. | UC-DOCS-02 |
| US-DOCS-03 | Là **MANAGER, OPERATOR**, tôi muốn Viết một tài liệu ngay trong hệ thống theo bộ khung của mẫu, có lịch sử phiên bản. | UC-DOCS-03 |
| US-DOCS-04 | Là **MANAGER, OPERATOR**, tôi muốn Lập hợp đồng với các bên và thu đủ chữ ký để hợp đồng có hiệu lực. | UC-DOCS-04 |
| US-DOCS-05 | Là **MANAGER**, tôi muốn Định nghĩa ai duyệt, theo mấy cấp và trong bao lâu, để gắn vào cổng phê duyệt của workflow. | UC-DOCS-05 |
| US-DOCS-06 | Là **MANAGER, approver**, tôi muốn Xem các yêu cầu đang chờ mình và ra quyết định duyệt hoặc từ chối. | UC-DOCS-06 |
| US-DOCS-07 | Là **MANAGER**, tôi muốn Biết bộ hồ sơ gọi vốn còn thiếu gì và các tài liệu có mâu thuẫn số liệu với nhau ở đâu trước khi gửi nhà đầu tư. | UC-DOCS-07 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-DOCS](TC-DOCS.md) sinh từ chính các luồng này.

### UC-DOCS-01 · Nộp tài liệu vào kho

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Đưa một file vào đúng thư mục của kho để tra cứu và phân tích về sau. |
| Kích hoạt | Người dùng chọn thư mục và bấm tải file lên. |
| Điều kiện trước | Đã có thư mục đích; người dùng đã đăng nhập. |
| Kết quả sau | File có trong danh sách của thư mục, tải xuống được, và là bản hiện hành. |
| Yêu cầu | FR-DOCS-001, FR-DOCS-002, FR-DOCS-012 |
| Màn hình | `/p2/documents` |

**Luồng chính**

1. Người dùng mở kho tài liệu và chọn thư mục trên cây.
2. Người dùng chọn file và tải lên.
3. Giao diện gửi file qua POST /upload của data-pipeline kèm thư mục đích.
4. Hệ thống lưu byte theo SHA-256 và ghi dòng tài liệu trong thư mục.
5. Trang thư mục tải lại danh sách file.

**Luồng phụ**

- AF-01: Chưa có thư mục → người dùng tạo thư mục mới trước.
- AF-02: File là bảng (csv, xlsx) → người dùng bấm chấm độ sạch; chưa sạch thì hệ thống đề nghị chạy 5 bước làm sạch.

**Luồng ngoại lệ**

- EX-01: Tạo thư mục trùng tên ở cùng cấp → 409 'Đã có thư mục cùng tên ở cấp này'.
- EX-02: Thư mục cha không tồn tại → 404.
- EX-03: Tải xuống file mà blob không còn → 409.

### UC-DOCS-02 · Thiết lập mẫu loại tài liệu cho thư mục

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Chuẩn hoá thuộc tính và bố cục cho một loại tài liệu để mọi tài liệu cùng loại điền giống nhau. |
| Kích hoạt | MANAGER mở màn quản lý mẫu loại tài liệu. |
| Điều kiện trước | Có ít nhất các mẫu toàn cục do hệ thống seed. |
| Kết quả sau | Tenant có mẫu riêng; thư mục gắn mẫu hiển thị form thuộc tính và bảng chỉ mục theo mẫu. |
| Yêu cầu | FR-DOCS-004, FR-DOCS-005, FR-DOCS-006, FR-DOCS-007, FR-DOCS-008 |
| Màn hình | `/p2/document-templates`, `/p2/documents` |

**Luồng chính**

1. Hệ thống liệt kê mẫu toàn cục và mẫu của tenant.
2. MANAGER nhân bản một mẫu toàn cục hoặc tạo mẫu mới.
3. MANAGER sửa danh sách trường thuộc tính, bố cục mục và nhãn mặc định rồi lưu.
4. MANAGER mở trang thư mục trong kho và gắn mẫu cho thư mục.
5. Người dùng điền thuộc tính cho từng tài liệu; bảng chỉ mục của thư mục hiện các cột theo mẫu.

**Luồng phụ**

- AF-01: MANAGER tải một file mẫu lên → hệ thống dựng bản nháp mẫu ở chế độ nền (202) để MANAGER chỉnh tiếp.
- AF-02: MANAGER tắt một mẫu (is_active=false) → mẫu không còn trong danh sách chọn.

**Luồng ngoại lệ**

- EX-01: Sửa trực tiếp mẫu toàn cục → 403 'Mẫu hệ thống chỉ đọc — hãy nhân bản (clone) để tùy chỉnh'.
- EX-02: type_key đã tồn tại trong tenant → 409.
- EX-03: Giá trị thuộc tính chưa hợp lệ → hệ thống vẫn lưu và trả cảnh báo.

### UC-DOCS-03 · Soạn tài liệu theo mẫu

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Viết một tài liệu ngay trong hệ thống theo bộ khung của mẫu, có lịch sử phiên bản. |
| Kích hoạt | Người dùng bấm tạo tài liệu mới trong trang thư mục. |
| Điều kiện trước | Thư mục đã gắn mẫu loại tài liệu hoặc người dùng chọn mẫu khi tạo. |
| Kết quả sau | Có tài liệu soạn trong thư mục; mỗi lần lưu là một phiên bản mới. |
| Yêu cầu | FR-DOCS-009, FR-DOCS-010 |
| Màn hình | `/p2/documents` |

**Luồng chính**

1. Người dùng nhập tên tài liệu và chọn tạo.
2. Hệ thống tạo tài liệu với các mục theo section_outline của mẫu.
3. Người dùng viết nội dung từng mục và lưu.
4. Hệ thống tạo phiên bản mới và cập nhật lịch sử thay đổi.
5. Người dùng thêm ghi chú cho tài liệu nếu cần.

**Luồng phụ**

- AF-01: Người dùng nhập yêu cầu cho AI → hệ thống soạn nháp ở chế độ nền, tài liệu ở trạng thái generating cho tới khi xong.
- AF-02: Bản nháp AI chưa đạt → người dùng bấm soạn lại (202).

**Luồng ngoại lệ**

- EX-01: Đã có tài liệu cùng tên trong thư mục → 409 'Đã có tài liệu cùng tên trong thư mục — mở tài liệu đó để sửa'.
- EX-02: Yêu cầu AI soạn lại cho file tải lên hoặc bản không phải hiện hành → 409.
- EX-03: Sửa nội dung của file tải lên → 409 'Tài liệu file upload không sửa nội dung trực tiếp được'.

### UC-DOCS-04 · Tạo và ký hợp đồng

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Lập hợp đồng với các bên và thu đủ chữ ký để hợp đồng có hiệu lực. |
| Kích hoạt | Người dùng bấm tạo hợp đồng trên màn Hợp đồng. |
| Điều kiện trước | Đã có phòng ban sở hữu hợp đồng. |
| Kết quả sau | Hợp đồng ở trạng thái hiệu lực; mỗi chữ ký là một dòng contract_signatures không sửa được. |
| Yêu cầu | FR-DOCS-016, FR-DOCS-017 |
| Màn hình | `/p2/contracts` |

**Luồng chính**

1. Người dùng nhập tiêu đề, loại hợp đồng, phòng ban và bên ký.
2. Hệ thống tạo hợp đồng nháp và cấp số HD-năm-số thứ tự.
3. Người dùng bấm gửi ký; hợp đồng chuyển sang chờ ký.
4. Bên đến lượt bấm ký; hệ thống ghi người ký, thời điểm, IP, SHA-256 văn bản.
5. Khi đủ chữ ký theo sign_mode, hệ thống chuyển hợp đồng sang hiệu lực.

**Luồng phụ**

- AF-01: Hợp đồng sinh ra từ node contract của một lần chạy workflow → khi hợp đồng có hiệu lực, hệ thống cho lần chạy đó chạy tiếp.
- AF-02: sign_mode=threshold → hợp đồng có hiệu lực khi đạt số chữ ký required_signatures.

**Luồng ngoại lệ**

- EX-01: sign_mode không phải all hoặc threshold → 400.
- EX-02: Gửi ký khi hợp đồng không ở trạng thái nháp → 409.
- EX-03: Bên chưa đến lượt bấm ký → 409 'chưa đến lượt bên này ký (ký tuần tự)'.
- EX-04: Bên đã ký bấm ký lần nữa → 409 'bên này đã ký'.
- EX-05: Một bên từ chối khi đang chờ ký → hợp đồng chuyển sang từ chối; người từ chối cần quyền approve trong phòng ban nếu phòng ban đã cấu hình vai trò.

### UC-DOCS-05 · Cấu hình chuỗi phê duyệt

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Định nghĩa ai duyệt, theo mấy cấp và trong bao lâu, để gắn vào cổng phê duyệt của workflow. |
| Kích hoạt | MANAGER mở thẻ chuỗi phê duyệt trên màn Duyệt & Phân quyền. |
| Điều kiện trước | Đã có phòng ban. |
| Kết quả sau | Chuỗi phê duyệt có ít nhất một cấp và chọn được trong builder workflow. |
| Yêu cầu | FR-DOCS-019, FR-DOCS-022 |
| Màn hình | `/p2/approvals` |

**Luồng chính**

1. MANAGER tạo chuỗi phê duyệt với tên.
2. MANAGER thêm cấp 1: vai trò duyệt, chế độ quyết định, SLA.
3. MANAGER thêm các cấp tiếp theo nếu cần.
4. MANAGER mở thẻ vai trò và gán vai trò chức năng cho người dùng trong phòng ban.

**Luồng phụ**

- AF-01: MANAGER gỡ một vai trò chức năng đã gán.

**Luồng ngoại lệ**

- EX-01: Thêm cấp có số thứ tự đã tồn tại trong chuỗi → 409.
- EX-02: Vai trò chức năng không thuộc năm vai trò cho phép → 400.
- EX-03: Người dùng đã có vai trò đó trong phòng ban → 409.

### UC-DOCS-06 · Duyệt yêu cầu đang chờ

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, approver |
| Mục tiêu | Xem các yêu cầu đang chờ mình và ra quyết định duyệt hoặc từ chối. |
| Kích hoạt | Người duyệt mở thẻ hộp việc trên màn Duyệt & Phân quyền. |
| Điều kiện trước | Có lần chạy workflow đang dừng ở cổng phê duyệt mà vai trò của người gọi nằm trong approver_roles hoặc người gọi là người được chỉ định. |
| Kết quả sau | Yêu cầu được ghi quyết định; lần chạy chạy tiếp, chuyển sang cấp sau, hoặc thất bại vì bị từ chối. |
| Yêu cầu | FR-DOCS-020, FR-DOCS-019, FR-DOCS-021 |
| Màn hình | `/p2/approvals` |

**Luồng chính**

1. Hệ thống liệt kê các yêu cầu chờ duyệt kèm workflow, bước, cấp và SLA còn lại.
2. Người duyệt chọn một yêu cầu và bấm duyệt.
3. Hệ thống kiểm tra vai trò của người duyệt với approver_roles của yêu cầu.
4. Nếu là cấp cuối, hệ thống ghi approved và cho lần chạy chạy tiếp.

**Luồng phụ**

- AF-01: Chuỗi còn cấp sau → hệ thống chuyển yêu cầu sang cấp kế tiếp, đặt lại đồng hồ SLA, lần chạy vẫn dừng.
- AF-02: Người duyệt từ chối → hệ thống ghi rejected và đánh dấu lần chạy thất bại với lý do approval_rejected.

**Luồng ngoại lệ**

- EX-01: Vai trò của người gọi không nằm trong approver_roles → 403.
- EX-02: Yêu cầu được chỉ định cho người khác → 403.
- EX-03: Lần chạy không còn yêu cầu đang chờ → 404.

### UC-DOCS-07 · Phân tích bộ hồ sơ gọi vốn

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Biết bộ hồ sơ gọi vốn còn thiếu gì và các tài liệu có mâu thuẫn số liệu với nhau ở đâu trước khi gửi nhà đầu tư. |
| Kích hoạt | Founder tạo bộ hồ sơ trên màn Bộ hồ sơ. |
| Điều kiện trước | Tài liệu đã được nộp vào kho và đã trích được văn bản. |
| Kết quả sau | Bộ hồ sơ ở trạng thái ready và có báo cáo A–F mới nhất. |
| Yêu cầu | FR-DOCS-023, FR-DOCS-024 |
| Màn hình | `/p2/dossiers`, `/p2/dossiers/[id]` |

**Luồng chính**

1. Founder tạo bộ hồ sơ với tên và giai đoạn gọi vốn.
2. Founder gắn tài liệu của kho vào từng loại trong sáu loại.
3. Founder bấm phân tích; hệ thống trả 202 và chuyển bộ hồ sơ sang analyzing.
4. Hệ thống trích các con số có nguồn từ từng tài liệu bằng model nội bộ.
5. Hệ thống đối chiếu cùng một chỉ số giữa các tài liệu và kiểm tra số học trong bộ.
6. Hệ thống tính điểm sẵn sàng, ráp báo cáo A–F và chuyển bộ hồ sơ sang ready.
7. Founder mở báo cáo và xem từng mâu thuẫn kèm trích dẫn.

**Luồng phụ**

- AF-01: Gắn tài liệu mới cho loại đã có → tài liệu mới thay tài liệu cũ của loại đó.
- AF-02: Model nội bộ không chạy → báo cáo vẫn ra, thiếu phần SWOT và mang cờ degraded=true.

**Luồng ngoại lệ**

- EX-01: doc_kind không thuộc sáu loại → 422.
- EX-02: Tài liệu không có trong kho hoặc không phải bản hiện hành → 404 'Không tìm thấy tài liệu trong Kho'.
- EX-03: Bấm phân tích khi bộ hồ sơ chưa có tài liệu nào → 409 'Bộ hồ sơ chưa có tài liệu nào để phân tích'.
- EX-04: Mở báo cáo khi chưa phân tích lần nào → 404 kèm gợi ý chạy phân tích trước.
- EX-05: Phân tích nền gặp lỗi → bộ hồ sơ chuyển sang failed.

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-DOCS-1 | `/p2/documents` | Kho tài liệu | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 27 |
| SRD-DOCS-2 | `/p2/document-templates` | Quản lý mẫu loại tài liệu | MANAGER | Đã nối API | 4 |
| SRD-DOCS-3 | `/p2/contracts` | Hợp đồng | MANAGER, OPERATOR | Đã nối API | 6 |
| SRD-DOCS-4 | `/p2/approvals` | Duyệt & Phân quyền | MANAGER, approver | Đã nối API | 9 |
| SRD-DOCS-5 | `/p2/dossiers` | Bộ hồ sơ gọi vốn | MANAGER | Đã nối API | 3 |
| SRD-DOCS-6 | `/p2/dossiers/[id]` | Chi tiết bộ hồ sơ | MANAGER | Đã nối API | 6 |
Đặc tả từng màn hình: [SRD-DOCS](SRD-DOCS.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-DOCS-001 | Thư mục phân cấp trong kho | Đã có | UC-DOCS-01 | `/p2/documents` | 6 |
| FR-DOCS-002 | Liệt kê và tải file trong thư mục | Đã có | UC-DOCS-01 | `/p2/documents` | 6 |
| FR-DOCS-003 | Ngày nghiệp vụ, cây thời gian, tìm kiếm | Một phần | **chưa có use case** | — | — |
| FR-DOCS-004 | Mẫu loại tài liệu | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-005 | Dựng bản nháp mẫu từ file | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-006 | Trang nghiệp vụ của thư mục | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-007 | Thuộc tính tài liệu theo mẫu | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-008 | Bảng chỉ mục tự sinh | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-009 | Soạn tài liệu trong hệ thống | Đã có | UC-DOCS-03 | `/p2/documents` | 6 |
| FR-DOCS-010 | Ghi chú theo tài liệu | Đã có | UC-DOCS-03 | `/p2/documents` | 6 |
| FR-DOCS-011 | Phân tích nhóm tài liệu | Đã có | **chưa có use case** | — | — |
| FR-DOCS-012 | Chấm độ sạch file bảng | Đã có | UC-DOCS-01 | `/p2/documents` | 6 |
| FR-DOCS-013 | Yêu cầu tài liệu theo bước workflow | Đã có | **chưa có use case** | — | — |
| FR-DOCS-014 | Vòng đời bảy trạng thái của tài liệu | Một phần | **chưa có use case** | — | — |
| FR-DOCS-015 | Phân tích một tài liệu | Đã có | **chưa có use case** | — | — |
| FR-DOCS-016 | Tạo hợp đồng nhiều bên | Đã có | UC-DOCS-04 | `/p2/contracts` | 8 |
| FR-DOCS-017 | Gửi ký, ký nội bộ và từ chối | Đã có | UC-DOCS-04 | `/p2/contracts` | 8 |
| FR-DOCS-018 | Hết hạn và thanh lý hợp đồng | Chưa có | **chưa có use case** | — | — |
| FR-DOCS-019 | Chuỗi phê duyệt nhiều cấp | Đã có | UC-DOCS-05, UC-DOCS-06 | `/p2/approvals` | 11 |
| FR-DOCS-020 | Hộp việc chờ duyệt | Đã có | UC-DOCS-06 | `/p2/approvals` | 6 |
| FR-DOCS-021 | Uỷ quyền duyệt khi vắng mặt | Một phần | UC-DOCS-06 | `/p2/approvals` | 6 |
| FR-DOCS-022 | Vai trò chức năng theo phòng ban | Đã có | UC-DOCS-05 | `/p2/approvals` | 5 |
| FR-DOCS-023 | Bộ hồ sơ gọi vốn sáu loại tài liệu | Đã có | UC-DOCS-07 | `/p2/dossiers`<br>`/p2/dossiers/[id]` | 8 |
| FR-DOCS-024 | Phân tích cả bộ và bắt mâu thuẫn chéo | Đã có | UC-DOCS-07 | `/p2/dossiers`<br>`/p2/dossiers/[id]` | 8 |
