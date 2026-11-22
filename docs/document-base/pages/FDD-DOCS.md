---
code: FDD-DOCS
title: "Thiết kế chức năng: Tài liệu, hợp đồng và phê duyệt"
doc_type: fdd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/DOCS.json
hash: sha256:88c2d7c8e59d2fd47acc6fd3f42cc6a653ae985672e7ceb68d861568285d4653
---

# Thiết kế chức năng: Tài liệu, hợp đồng và phê duyệt

| Mục | Nội dung |
|---|---|
| Phân hệ | Tài liệu, hợp đồng và phê duyệt (DOCS) · Documents, Contracts and Approvals |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-DOCS](PRD-DOCS.md) · [SRD-DOCS](SRD-DOCS.md) · [ENT-DOCS](ENT-DOCS.md) · [API-DOCS](API-DOCS.md) · [TC-DOCS](TC-DOCS.md) |

## 1. Mục đích và phạm vi

Phân hệ lưu và tổ chức tài liệu của doanh nghiệp theo thư mục, mẫu loại tài liệu và phiên bản; quản lý hợp đồng nhiều bên có ký nội bộ; cấu hình chuỗi phê duyệt; và phân tích cả bộ hồ sơ gọi vốn để bắt mâu thuẫn giữa các tài liệu.

Tài liệu của doanh nghiệp vừa và nhỏ thường nằm rải rác trong email và ổ đĩa cá nhân, không có phiên bản và không ai biết bản nào là bản hiện hành. Phân hệ đưa tài liệu về một kho có cấu trúc, mỗi lần sửa tạo phiên bản mới thay vì ghi đè, để việc tra cứu và kiểm toán có căn cứ. Hợp đồng và phê duyệt được ghi lại bằng chữ ký và quyết định không sửa được sau khi tạo. Với bộ hồ sơ gọi vốn, hệ thống đọc cả bộ cùng lúc và đối chiếu số liệu giữa các tài liệu bằng phép tính tất định, kèm trích dẫn nguồn. AI chỉ được dùng để trích nguyên văn, tóm tắt và soạn nháp; con số và kết luận mâu thuẫn do mã tính.

**Trong phạm vi**

- Kho tài liệu: thư mục phân cấp, file, phiên bản, ngày nghiệp vụ, tìm kiếm, cây thời gian
- Mẫu loại tài liệu: metadata_schema, section_outline, nhãn mặc định; mẫu toàn cục và mẫu riêng của tenant
- Trang nghiệp vụ của thư mục kèm lịch sử phiên bản và khôi phục
- Tài liệu soạn trong hệ thống (authored), AI soạn nháp, lịch sử thay đổi, ghi chú
- Thuộc tính tài liệu theo mẫu và bảng chỉ mục tự sinh
- Phân tích một tài liệu (tóm tắt, trường chính, rủi ro), phân tích nhóm tài liệu, chấm độ sạch file bảng
- Tài liệu gắn với bước workflow: yêu cầu tài liệu, phân loại, vòng đời 7 trạng thái, phiên bản
- Hợp đồng: các bên, thứ tự ký, ký nội bộ, từ chối
- Chuỗi phê duyệt nhiều cấp, hộp việc chờ duyệt, uỷ quyền, vai trò chức năng theo phòng ban
- Bộ hồ sơ gọi vốn 6 loại tài liệu và báo cáo A–F

**Ngoài phạm vi**

- Ký số qua nhà cung cấp bên ngoài (VNPT, DocuSign): bản hiện tại chỉ có ký nội bộ bằng thao tác bấm; cột method để sẵn cho nhà cung cấp ngoài
- Hợp đồng khách hàng và nhà cung cấp dạng danh mục (customer_contracts, vendor_contracts, màn /p2/contracts/partners): thuộc phân hệ khách hàng và nhà cung cấp
- Lưu byte của file và trích văn bản từ file: do data-pipeline đảm nhận qua POST /upload; phân hệ này chỉ giữ phân loại, trạng thái, phiên bản
- Chuỗi thời gian cho bộ hồ sơ gọi vốn: đầu vào khoá ở tài liệu tĩnh, bản mới thay bản cũ
- Thực thi cổng phê duyệt trong lúc chạy workflow (thuộc phân hệ Quy trình)
- Xoá cứng tài liệu: thư mục và ghi chú chỉ xoá mềm
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Tạo thư mục trong kho và gắn mẫu loại tài liệu cho thư mục | `/p2/documents` |
| 2 | Người dùng | Nộp file vào thư mục hoặc soạn tài liệu mới theo bộ khung của mẫu | UC-DOCS-01 |
| 3 | Hệ thống | Lưu file theo SHA-256, tạo dòng document_repository_file, đánh dấu bản hiện hành | UC-DOCS-01 |
| 4 | Người dùng | Điền thuộc tính theo mẫu; hệ thống tự dựng bảng chỉ mục của thư mục | UC-DOCS-02 |
| 5 | AI | Phân tích tài liệu hoặc nhóm tài liệu ở chế độ nền; người dùng xem kết quả khi xong | UC-DOCS-03 |
| 6 | Người dùng | Tạo hợp đồng với các bên và gửi ký | UC-DOCS-04 |
| 7 | Người dùng | Từng bên ký theo thứ tự; đủ chữ ký thì hợp đồng có hiệu lực | UC-DOCS-04 |
| 8 | Người dùng | Người duyệt mở hộp việc chờ duyệt và ra quyết định | UC-DOCS-06 |
| 9 | Người dùng | Founder gom 6 loại tài liệu vào một bộ hồ sơ và chạy phân tích cả bộ | UC-DOCS-07 |
| 10 | Hệ thống | Trích số liệu có nguồn, đối chiếu chéo, tính điểm sẵn sàng và ráp báo cáo A–F | UC-DOCS-07 |

```mermaid
flowchart TB
    s1["1. Người dùng: Tạo thư mục trong kho và gắn mẫu loại tài liệu cho thư mục"]
    s2["2. Người dùng: Nộp file vào thư mục hoặc soạn tài liệu mới theo bộ khung "]
    s3["3. Hệ thống: Lưu file theo SHA-256, tạo dòng document_repository_file, đá"]
    s4["4. Người dùng: Điền thuộc tính theo mẫu  hệ thống tự dựng bảng chỉ mục củ"]
    s5["5. AI: Phân tích tài liệu hoặc nhóm tài liệu ở chế độ nền  người dùng xem"]
    s6["6. Người dùng: Tạo hợp đồng với các bên và gửi ký"]
    s7["7. Người dùng: Từng bên ký theo thứ tự  đủ chữ ký thì hợp đồng có hiệu lự"]
    s8["8. Người dùng: Người duyệt mở hộp việc chờ duyệt và ra quyết định"]
    s9["9. Người dùng: Founder gom 6 loại tài liệu vào một bộ hồ sơ và chạy phân "]
    s10["10. Hệ thống: Trích số liệu có nguồn, đối chiếu chéo, tính điểm sẵn sàng v"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
    s8 --> s9
    s9 --> s10
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Tạo thư mục, mẫu loại tài liệu, chuỗi phê duyệt, hợp đồng, bộ hồ sơ; gán vai trò chức năng theo phòng ban; duyệt các yêu cầu có vai trò MANAGER trong approver_roles |
| `OPERATOR` | Nộp file, soạn tài liệu, điền thuộc tính, ghi chú, tạo và gửi ký hợp đồng |
| `ANALYST` | Xem kho, chạy phân tích tài liệu và phân tích nhóm, lập bộ hồ sơ và đọc báo cáo |
| `VIEWER` | Xem thư mục, tài liệu, hợp đồng và báo cáo bộ hồ sơ |
| `executor` | Vai trò chức năng trong phòng ban: xem, tải, nộp tài liệu, bình luận |
| `reviewer` | Vai trò chức năng: xem, tải, bình luận |
| `approver` | Vai trò chức năng: xem, tải, bình luận và ra quyết định duyệt, từ chối, yêu cầu bổ sung |
| `dept_manager` | Vai trò chức năng: toàn bộ 7 thao tác trên tài liệu của phòng ban |
| `AI` | Trích nguyên văn số liệu từ tài liệu, tóm tắt, soạn nháp, viết nhận xét; không ra kết luận số học |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-DOCS-01 | Mẫu loại tài liệu toàn cục (enterprise_id rỗng) chỉ đọc đối với tenant; muốn chỉnh phải nhân bản thành mẫu riêng. | `services/ai-orchestrator/routers/document_templates.py` |
| RULE-DOCS-02 | Lưu trang thư mục hoặc nội dung tài liệu soạn luôn tạo phiên bản mới; khôi phục bản cũ cũng là một phiên bản mới, không ghi đè lịch sử. | `services/ai-orchestrator/routers/document_templates.py` |
| RULE-DOCS-03 | Chỉ tài liệu soạn trong hệ thống mới sửa được nội dung trực tiếp; tài liệu là file tải lên trả 409 khi sửa nội dung. | `services/ai-orchestrator/routers/document_templates.py` |
| RULE-DOCS-04 | Chuyển tài liệu sang trạng thái từ chối hoặc yêu cầu bổ sung bắt buộc nhập lý do. | `services/ai-orchestrator/workflow_runtime/doc_status.py` |
| RULE-DOCS-05 | Kiểm soát quyền theo vai trò chức năng là tuỳ chọn theo phòng ban: phòng ban chưa gán vai trò nào thì bỏ qua kiểm tra; đã gán ít nhất một vai trò thì ma trận quyền được áp dụng và người không có vai trò bị 403. | `services/ai-orchestrator/shared/rbac_guard.py` |
| RULE-DOCS-06 | Các bên ký theo sign_order tăng dần; bên có cùng sign_order ký song song; bên chưa đến lượt ký bị 409. | `services/ai-orchestrator/workflow_runtime/contract_lifecycle.py` |
| RULE-DOCS-07 | Hợp đồng chỉ đi theo các bước: nháp → chờ ký → hiệu lực hoặc từ chối; hiệu lực → hết hạn hoặc thanh lý; từ chối → nháp. | `services/ai-orchestrator/workflow_runtime/contract_lifecycle.py` |
| RULE-DOCS-08 | Cấp duyệt chế độ one qua khi có một người duyệt; all cần mọi người duyệt và một lần từ chối là hỏng; majority cần quá nửa. | `services/ai-orchestrator/workflow_runtime/approval_chain.py` |
| RULE-DOCS-09 | LLM chỉ trích nguyên văn giá trị từ tài liệu; việc đổi ra số và so sánh do mã thực hiện. Hai giá trị khác đơn vị tiền không bị kết luận là mâu thuẫn mà xếp vào phần chưa đủ căn cứ. | `services/ai-orchestrator/reasoning/dossier/contradictions.py` |
| RULE-DOCS-10 | Task dossier_claims và dossier_swot cố ý không có rule trong llm_task_routing, nên bộ hồ sơ gọi vốn luôn được xử lý bằng model nội bộ kể cả khi tenant đã bật gửi ra ngoài. | `services/ai-orchestrator/routers/dossier.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `document_folder` | 17 | Có | folder_id | `bronze_files`, `document_type_template` |
| `document_folder_version` | 10 | Có | version_id | `bronze_files`, `document_folder` |
| `document_repository_file` | 29 | Có | doc_id | `bronze_files`, `document_folder`, `document_type_template` |
| `document_type_template` | 17 | Có | template_id | `approval_chains` |
| `document_note` | 7 | Có | note_id | `document_repository_file` |
| `document_collection_insight` | 16 | Có | insight_id | — |
| `document_analysis` | 8 | Có | analysis_id | `workflow_step_documents` |
| `workflow_step_documents` | 24 | Có | attachment_id | `bronze_files`, `workflow_nodes`, `workflow_step_document_requirements`, `workflow_step_folders`, `workflows` |
| `workflow_step_document_requirements` | 15 | Có | requirement_id | `bronze_files`, `document_type_template`, `workflow_nodes`, `workflows` |
| `contracts` | 20 | Có | contract_id | `bronze_files` |
| `contract_parties` | 10 | Có | party_id | `contracts` |
| `contract_signatures` | 10 | Có | signature_id | `contract_parties`, `contracts` |
| `approval_chains` | 7 | Có | chain_id | — |
| `approval_levels` | 11 | Có | level_id | `approval_chains` |
| `approval_delegations` | 8 | Có | delegation_id | — |
| `user_department_roles` | 6 | Có | id | — |
| `dossier` | 11 | Có | dossier_id | `enterprises` |
| `dossier_member` | 6 | Có | member_id | `document_repository_file`, `dossier`, `enterprises` |
| `dossier_report` | 14 | Có | report_id | `dossier`, `enterprises` |
```mermaid
erDiagram
    approval_chains ||--o{ approval_levels : ""
    contracts ||--o{ contract_parties : ""
    contract_parties ||--o{ contract_signatures : ""
    contracts ||--o{ contract_signatures : ""
    bronze_files ||--o{ contracts : ""
    workflow_step_documents ||--o{ document_analysis : ""
    bronze_files ||--o{ document_folder : ""
    document_type_template ||--o{ document_folder : ""
    bronze_files ||--o{ document_folder_version : ""
    document_folder ||--o{ document_folder_version : ""
    document_repository_file ||--o{ document_note : ""
    bronze_files ||--o{ document_repository_file : ""
    document_folder ||--o{ document_repository_file : ""
    document_type_template ||--o{ document_repository_file : ""
    approval_chains ||--o{ document_type_template : ""
    enterprises ||--o{ dossier : ""
    document_repository_file ||--o{ dossier_member : ""
    dossier ||--o{ dossier_member : ""
    enterprises ||--o{ dossier_member : ""
    dossier ||--o{ dossier_report : ""
    enterprises ||--o{ dossier_report : ""
    bronze_files ||--o{ workflow_step_document_requirements : ""
    document_type_template ||--o{ workflow_step_document_requirements : ""
    workflow_nodes ||--o{ workflow_step_document_requirements : ""
    workflows ||--o{ workflow_step_document_requirements : ""
    bronze_files ||--o{ workflow_step_documents : ""
    workflow_nodes ||--o{ workflow_step_documents : ""
    workflow_step_document_requirements ||--o{ workflow_step_documents : ""
    workflow_step_folders ||--o{ workflow_step_documents : ""
    workflows ||--o{ workflow_step_documents : ""
```
Chi tiết từng cột: [ENT-DOCS](ENT-DOCS.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-DOCS-01 | Nộp tài liệu vào kho | MANAGER, OPERATOR | Đưa một file vào đúng thư mục của kho để tra cứu và phân tích về sau. | FR-DOCS-001, FR-DOCS-002, FR-DOCS-012 |
| UC-DOCS-02 | Thiết lập mẫu loại tài liệu cho thư mục | MANAGER | Chuẩn hoá thuộc tính và bố cục cho một loại tài liệu để mọi tài liệu cùng loại điền giống nhau. | FR-DOCS-004, FR-DOCS-005, FR-DOCS-006, FR-DOCS-007, FR-DOCS-008 |
| UC-DOCS-03 | Soạn tài liệu theo mẫu | MANAGER, OPERATOR | Viết một tài liệu ngay trong hệ thống theo bộ khung của mẫu, có lịch sử phiên bản. | FR-DOCS-009, FR-DOCS-010 |
| UC-DOCS-04 | Tạo và ký hợp đồng | MANAGER, OPERATOR | Lập hợp đồng với các bên và thu đủ chữ ký để hợp đồng có hiệu lực. | FR-DOCS-016, FR-DOCS-017 |
| UC-DOCS-05 | Cấu hình chuỗi phê duyệt | MANAGER | Định nghĩa ai duyệt, theo mấy cấp và trong bao lâu, để gắn vào cổng phê duyệt của workflow. | FR-DOCS-019, FR-DOCS-022 |
| UC-DOCS-06 | Duyệt yêu cầu đang chờ | MANAGER, approver | Xem các yêu cầu đang chờ mình và ra quyết định duyệt hoặc từ chối. | FR-DOCS-020, FR-DOCS-019, FR-DOCS-021 |
| UC-DOCS-07 | Phân tích bộ hồ sơ gọi vốn | MANAGER | Biết bộ hồ sơ gọi vốn còn thiếu gì và các tài liệu có mâu thuẫn số liệu với nhau ở đâu trước khi gửi nhà đầu tư. | FR-DOCS-023, FR-DOCS-024 |
Luồng chi tiết của từng use case: [PRD-DOCS](PRD-DOCS.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Duyệt & Phân quyền"]
    n1["Hợp đồng"]
    n2["Quản lý mẫu loại tài liệu"]
    n3["Kho tài liệu"]
    n4["Bộ hồ sơ gọi vốn"]
    n5["Chi tiết bộ hồ sơ"]
    n4 --> n5
```
| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-DOCS-1 | `/p2/documents` | Kho tài liệu | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 27 |
| SRD-DOCS-2 | `/p2/document-templates` | Quản lý mẫu loại tài liệu | MANAGER | Đã nối API | 4 |
| SRD-DOCS-3 | `/p2/contracts` | Hợp đồng | MANAGER, OPERATOR | Đã nối API | 6 |
| SRD-DOCS-4 | `/p2/approvals` | Duyệt & Phân quyền | MANAGER, approver | Đã nối API | 9 |
| SRD-DOCS-5 | `/p2/dossiers` | Bộ hồ sơ gọi vốn | MANAGER | Đã nối API | 3 |
| SRD-DOCS-6 | `/p2/dossiers/[id]` | Chi tiết bộ hồ sơ | MANAGER | Đã nối API | 6 |
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-026 | **Uỷ quyền duyệt không được xét khi duyệt**<br>Có chức năng tạo uỷ quyền duyệt nhưng bước xác định người duyệt không tính tới uỷ quyền đang hiệu lực. | Trung bình | Hàm xác định người được duyệt trả cả người được uỷ quyền còn hiệu lực; bản ghi duyệt ghi rõ duyệt thay ai. Ca kiểm thử cho uỷ quyền hết hạn và bị thu hồi. | S6 · kaori-documents | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-027 | **Hợp đồng không có bước hết hạn và chấm dứt**<br>Vòng đời hợp đồng dừng ở ký; không có endpoint hay việc định kỳ cho hết hạn và chấm dứt. | Trung bình | Bổ sung trạng thái hết hạn và chấm dứt; việc định kỳ chuyển trạng thái theo ngày hiệu lực và nhắc trước hạn. | S6 · kaori-documents | Đề xuất | Agent báo, chưa kiểm lại |
## 10. Câu hỏi mở

- Uỷ quyền duyệt đã lưu được nhưng chưa được xét khi duyệt và chưa có màn hình. Người được uỷ quyền có được duyệt mọi yêu cầu của người uỷ quyền hay chỉ theo phòng ban, và có cần ghi rõ 'duyệt thay' trong nhật ký không?
- Hợp đồng chưa có cách chuyển sang hết hạn hay thanh lý. Hết hạn tính theo trường nào, ai được thanh lý, và có cần nhắc trước ngày hết hạn không?
- Ký hợp đồng hiện là thao tác bấm của người dùng nội bộ; bên ngoài (external_name, external_email) không có cách tự ký. Có cần gửi liên kết ký cho bên ngoài hoặc tích hợp nhà cung cấp chữ ký số không?
- Kiểm soát quyền theo vai trò chức năng chỉ áp dụng khi phòng ban đã gán vai trò, và mới áp cho quyết định duyệt tài liệu và từ chối hợp đồng. Các thao tác xem, tải, nộp, sửa, xoá có phải áp cùng ma trận không?
- Vòng đời bảy trạng thái của tài liệu bước workflow có backend nhưng giao diện chưa có nút chuyển trạng thái, phân loại hay nộp phiên bản mới. Ai thao tác các bước này và ở màn nào?
- Bộ hồ sơ khoá ở sáu loại tài liệu cho founder gọi vốn. Có cần loại bộ hồ sơ khác (vay ngân hàng, đấu thầu) dùng chung cơ chế đối chiếu chéo không?
- Màn quản lý mẫu loại tài liệu không có trong sidebar. Người dùng vào từ đâu và vai trò nào được sửa mẫu? API hiện không kiểm tra vai trò.
- Ngày nghiệp vụ của tài liệu có API sửa nhưng giao diện chưa có chỗ nhập. Ngày này do người dùng nhập tay hay hệ thống đọc từ nội dung tài liệu?
