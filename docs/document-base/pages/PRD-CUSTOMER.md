---
code: PRD-CUSTOMER
title: "Yêu cầu sản phẩm: Khách hàng và đối tác"
doc_type: prd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/CUSTOMER.json
hash: sha256:338581e285aa935567c3d5ef53c70e7acc17d86fe237aa1a807a132c17c55665
---

# Yêu cầu sản phẩm: Khách hàng và đối tác

| Mục | Nội dung |
|---|---|
| Phân hệ | Khách hàng và đối tác (CUSTOMER) |
| Tài liệu liên quan | [FDD-CUSTOMER](FDD-CUSTOMER.md) · [SRD-CUSTOMER](SRD-CUSTOMER.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ giữ hồ sơ khách hàng, nhà cung cấp và hợp đồng với từng bên, đồng thời liệt kê các khách hàng có nguy cơ rời bỏ kèm doanh thu có nguy cơ mất để đội kinh doanh xử lý. Chỉ số North Star của sản phẩm được tính từ chính danh sách này.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-CUSTOMER-001 | **Danh sách khách hàng** | Hệ thống phải trả danh sách khách hàng của tenant, lọc được theo status, customer_type, relationship_tier, tối đa 500 dòng mỗi lần gọi (mặc định 200). | Must | Đã có | `GET /customers` |
| FR-CUSTOMER-002 | **Chi tiết khách hàng kèm hợp đồng** | Hệ thống phải trả hồ sơ một khách hàng cùng danh sách hợp đồng của khách hàng đó trong một lần gọi, và trả 404 khi không tìm thấy. | Must | Đã có | `GET /customers/{customer_id}` |
| FR-CUSTOMER-003 | **Danh sách nhà cung cấp** | Hệ thống phải trả danh sách nhà cung cấp của tenant, lọc được theo status, vendor_type, reliability_tier, tối đa 500 dòng mỗi lần gọi. | Must | Đã có | `GET /vendors` |
| FR-CUSTOMER-004 | **Chi tiết nhà cung cấp kèm hợp đồng** | Hệ thống phải trả hồ sơ một nhà cung cấp cùng danh sách hợp đồng của nhà cung cấp đó, và trả 404 khi không tìm thấy. | Must | Đã có | `GET /vendors/{vendor_id}` |
| FR-CUSTOMER-005 | **Danh sách hợp đồng khách hàng** | Hệ thống phải trả danh sách hợp đồng khách hàng kèm mã và tên khách hàng, lọc được theo customer_id, status, contract_type. | Must | Đã có | `GET /customer-contracts` |
| FR-CUSTOMER-006 | **Danh sách hợp đồng nhà cung cấp** | Hệ thống phải trả danh sách hợp đồng nhà cung cấp kèm mã và tên nhà cung cấp, lọc được theo vendor_id, status, contract_type. | Must | Đã có | `GET /vendor-contracts` |
| FR-CUSTOMER-007 | **Tạo và sửa hồ sơ đối tác** | Hệ thống phải cho tạo, sửa, lưu trữ khách hàng, nhà cung cấp và hợp đồng từ giao diện; hiện chỉ có API đọc, dữ liệu vào bằng migration seed. | Should | Hoãn | `services/ai-orchestrator/routers/customers_vendors.py` |
| FR-CUSTOMER-008 | **Tính doanh thu có nguy cơ mất** | Hệ thống phải tính revenue_at_risk cho từng customer_external_id từ dữ liệu Silver chuẩn hoá và ghi vào gold_features. | Must | Đã có | `services/data-pipeline/data_plane/gold/aggregator.py` |
| FR-CUSTOMER-009 | **Chỉ số North Star** | Hệ thống phải trả tổng doanh thu có nguy cơ, phần đã được xử lý, tỷ lệ xử lý (%), số khách có rủi ro, số khách đã xử lý và 5 lần xử lý gần nhất của tenant. | Must | Đã có | `GET /dashboard/north-star` |
| FR-CUSTOMER-010 | **Danh sách khách hàng có rủi ro** | Hệ thống phải trả danh sách khách hàng có revenue_at_risk > 0 theo cursor, sắp theo doanh thu có nguy cơ giảm dần, lọc được theo đã hoặc chưa xử lý. | Must | Đã có | `GET /customers/at-risk` |
| FR-CUSTOMER-011 | **Đánh dấu khách hàng đã xử lý** | Hệ thống phải cho bật hoặc tắt cờ is_actioned của một khách hàng trong gold_features kèm ghi chú tối đa 2.000 ký tự, và phát event customer.actioned hoặc customer.unactioned. | Must | Đã có | `POST /customers/{customer_external_id}/action` |
| FR-CUSTOMER-012 | **Lưu vết người và thời điểm xử lý** | Hệ thống phải lưu actioned_at và actioned_by_user khi một khách hàng được đánh dấu đã xử lý, và xoá hai giá trị này khi bỏ đánh dấu. | Should | Đã có | `infrastructure/postgres/migrations/032_gold_features_action_audit.sql` |
| FR-CUSTOMER-013 | **Nhãn rủi ro churn riêng** | Hệ thống phải phân loại khách hàng theo nhãn churn_risk_label và chỉ tính khách HIGH vào North Star; hiện dùng điều kiện revenue_at_risk > 0 thay cho nhãn. | Should | Chưa có | `services/ai-orchestrator/routers/north_star.py` |
| FR-CUSTOMER-014 | **Hộp thư và chi tiết ticket CSKH** | Hệ thống phải hiển thị hàng chờ ticket theo priority, SLA, kênh; cho assign, snooze, resolve, escalate và trả lời ticket có gợi ý của AI. | Could | Chưa có | `frontend/components/p2/templates/77-cs-ticket-inbox.tsx` |
| FR-CUSTOMER-015 | **Bảng NPS và quy tắc follow-up** | Hệ thống phải hiển thị NPS theo phân khúc và cho đặt quy tắc tự động follow-up theo điểm NPS. | Could | Chưa có | `frontend/components/p2/templates/79-cs-nps-dashboard.tsx` |
| FR-CUSTOMER-016 | **Hàng chờ duyệt hoàn tiền** | Hệ thống phải liệt kê yêu cầu hoàn tiền chờ duyệt kèm kết quả đối chiếu chính sách của AI và cho duyệt hoặc từ chối có ghi audit. | Could | Chưa có | `frontend/components/p2/templates/80-cs-refund-queue.tsx` |
| FR-CUSTOMER-017 | **Không gian giữ chân khách hàng** | Hệ thống phải hiển thị danh mục khách hàng rủi ro churn dạng kanban, cho chọn playbook can thiệp và đo hiệu quả sau can thiệp. | Could | Chưa có | `frontend/components/p2/templates/81-cs-churn-save.tsx` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-CUSTOMER-01 | Là **OPERATOR**, tôi muốn Tìm một khách hàng và xem hồ sơ cùng các hợp đồng đã ký với khách đó. | UC-CUSTOMER-01 |
| US-CUSTOMER-02 | Là **OPERATOR**, tôi muốn Tìm một nhà cung cấp và xem hồ sơ cùng các hợp đồng với nhà cung cấp đó. | UC-CUSTOMER-02 |
| US-CUSTOMER-03 | Là **MANAGER**, tôi muốn Nắm các hợp đồng đang hiệu lực hoặc đang xem xét với khách hàng và nhà cung cấp. | UC-CUSTOMER-03 |
| US-CUSTOMER-04 | Là **MANAGER**, tôi muốn Biết doanh nghiệp đang có bao nhiêu doanh thu có nguy cơ mất, đã xử lý được bao nhiêu và khách nào cần ưu tiên. | UC-CUSTOMER-04 |
| US-CUSTOMER-05 | Là **OPERATOR**, tôi muốn Ghi nhận rằng một khách hàng có rủi ro đã được liên hệ hoặc chăm sóc, để doanh thu của khách đó được tính vào North Star. | UC-CUSTOMER-05 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-CUSTOMER](TC-CUSTOMER.md) sinh từ chính các luồng này.

### UC-CUSTOMER-01 · Tra cứu hồ sơ khách hàng

| Mục | Nội dung |
|---|---|
| Tác nhân | OPERATOR |
| Mục tiêu | Tìm một khách hàng và xem hồ sơ cùng các hợp đồng đã ký với khách đó. |
| Kích hoạt | Người dùng cần ngữ cảnh về một khách hàng trước khi liên hệ. |
| Điều kiện trước | Đã đăng nhập; tenant có dữ liệu trong bảng customers. |
| Kết quả sau | Hồ sơ và danh sách hợp đồng của khách hàng được hiển thị; không có dữ liệu nào thay đổi. |
| Yêu cầu | FR-CUSTOMER-001, FR-CUSTOMER-002 |
| Màn hình | `/p2/customers`, `/p2/customers/[id]` |

**Luồng chính**

1. Người dùng mở /p2/customers; hệ thống gọi GET /customers với status mặc định là active.
2. Người dùng lọc theo loại khách hàng hoặc hạng quan hệ.
3. Người dùng bấm vào mã hoặc tên một khách hàng.
4. Hệ thống gọi GET /customers/{customer_id} và hiển thị hồ sơ bên trái, danh sách hợp đồng bên phải.

**Luồng phụ**

- AF-01: Người dùng bỏ bộ lọc status → hệ thống trả cả khách hàng inactive, archived, blacklisted.

**Luồng ngoại lệ**

- EX-01: customer_id không tồn tại hoặc thuộc tenant khác → hệ thống trả 404 'customer not found'.
- EX-02: Lỗi tải danh sách → màn hình hiển thị trạng thái lỗi thay cho bảng.

### UC-CUSTOMER-02 · Tra cứu hồ sơ nhà cung cấp

| Mục | Nội dung |
|---|---|
| Tác nhân | OPERATOR |
| Mục tiêu | Tìm một nhà cung cấp và xem hồ sơ cùng các hợp đồng với nhà cung cấp đó. |
| Kích hoạt | Người dùng cần kiểm tra thông tin hoặc hợp đồng của một nhà cung cấp. |
| Điều kiện trước | Đã đăng nhập; tenant có dữ liệu trong bảng vendors. |
| Kết quả sau | Hồ sơ và danh sách hợp đồng của nhà cung cấp được hiển thị. |
| Yêu cầu | FR-CUSTOMER-003, FR-CUSTOMER-004 |
| Màn hình | `/p2/vendors`, `/p2/vendors/[id]` |

**Luồng chính**

1. Người dùng mở /p2/vendors; hệ thống gọi GET /vendors.
2. Người dùng lọc theo trạng thái, loại nhà cung cấp hoặc hạng tin cậy.
3. Người dùng bấm vào một nhà cung cấp.
4. Hệ thống gọi GET /vendors/{vendor_id} và hiển thị hồ sơ cùng hợp đồng.

**Luồng phụ**

- AF-01: Người dùng đi từ một dòng hợp đồng nhà cung cấp trên /p2/contracts/partners sang thẳng chi tiết nhà cung cấp.

**Luồng ngoại lệ**

- EX-01: vendor_id không tồn tại hoặc thuộc tenant khác → hệ thống trả 404 'vendor not found'.

### UC-CUSTOMER-03 · Theo dõi hợp đồng đối tác

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Nắm các hợp đồng đang hiệu lực hoặc đang xem xét với khách hàng và nhà cung cấp. |
| Kích hoạt | Người dùng mở danh sách hợp đồng đối tác. |
| Điều kiện trước | Đã đăng nhập; tenant có hợp đồng trong customer_contracts hoặc vendor_contracts. |
| Kết quả sau | Danh sách hợp đồng theo tab và bộ lọc được hiển thị. |
| Yêu cầu | FR-CUSTOMER-005, FR-CUSTOMER-006, FR-CUSTOMER-007 |
| Màn hình | `/p2/contracts/partners`, `/p2/customers/[id]`, `/p2/vendors/[id]` |

**Luồng chính**

1. Người dùng mở /p2/contracts/partners; tab hợp đồng khách hàng được chọn sẵn.
2. Hệ thống gọi GET /customer-contracts theo bộ lọc trạng thái và loại hợp đồng.
3. Người dùng chuyển sang tab hợp đồng nhà cung cấp; hệ thống gọi GET /vendor-contracts.
4. Người dùng bấm tên đối tác trên một dòng để mở chi tiết khách hàng hoặc nhà cung cấp tương ứng.

**Luồng phụ**

- AF-01: Người dùng xem hợp đồng của riêng một khách hàng ngay trong màn hình chi tiết khách hàng.

**Luồng ngoại lệ**

- EX-01: Lỗi tải danh sách → màn hình hiển thị trạng thái lỗi của tab đang mở.
- EX-02: Người dùng muốn tạo hoặc sửa hợp đồng → chưa hỗ trợ, dữ liệu chỉ đọc.

### UC-CUSTOMER-04 · Xem khách hàng có rủi ro và chỉ số North Star

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Biết doanh nghiệp đang có bao nhiêu doanh thu có nguy cơ mất, đã xử lý được bao nhiêu và khách nào cần ưu tiên. |
| Kích hoạt | Người dùng mở mục 'Khách hàng → Rủi ro & ROI'. |
| Điều kiện trước | Pipeline đã chạy tới tầng Gold, gold_features có dòng của tenant. |
| Kết quả sau | Thẻ North Star và danh sách khách hàng có rủi ro được hiển thị. |
| Yêu cầu | FR-CUSTOMER-008, FR-CUSTOMER-009, FR-CUSTOMER-010 |
| Màn hình | `/p2/customers/at-risk` |

**Luồng chính**

1. Người dùng mở /p2/customers/at-risk.
2. Hệ thống gọi GET /dashboard/north-star và hiển thị bốn thẻ số liệu cùng 5 lần xử lý gần nhất.
3. Hệ thống gọi GET /customers/at-risk và hiển thị danh sách sắp theo doanh thu có nguy cơ giảm dần.
4. Người dùng lọc theo đã xử lý hoặc chưa xử lý.
5. Người dùng tải thêm; hệ thống dùng cursor để lấy trang kế.

**Luồng phụ**

- AF-01: Tenant chưa có khách hàng nào có revenue_at_risk > 0 → các thẻ hiển thị 0 và danh sách rỗng.

**Luồng ngoại lệ**

- EX-01: cursor không hợp lệ → hệ thống trả 400 'Invalid cursor'.
- EX-02: Lỗi gọi API → màn hình hiển thị thông báo lỗi dạng problem details.

### UC-CUSTOMER-05 · Đánh dấu khách hàng đã được xử lý

| Mục | Nội dung |
|---|---|
| Tác nhân | OPERATOR |
| Mục tiêu | Ghi nhận rằng một khách hàng có rủi ro đã được liên hệ hoặc chăm sóc, để doanh thu của khách đó được tính vào North Star. |
| Kích hoạt | Người dùng đã thực hiện hành động giữ chân với một khách hàng trong danh sách. |
| Điều kiện trước | Khách hàng có dòng trong gold_features của tenant. |
| Kết quả sau | is_actioned = true, actioned_at và actioned_by_user được lưu; event customer.actioned được phát; thẻ North Star tăng tương ứng. |
| Yêu cầu | FR-CUSTOMER-011, FR-CUSTOMER-012 |
| Màn hình | `/p2/customers/at-risk` |

**Luồng chính**

1. Người dùng bấm nút đánh dấu trên dòng khách hàng ở /p2/customers/at-risk.
2. Hệ thống gọi POST /customers/{customer_external_id}/action với is_actioned = true.
3. Hệ thống cập nhật gold_features và phát event lên kaori.feedback.actions.
4. Màn hình cập nhật dòng khách hàng và tải lại thẻ North Star.

**Luồng phụ**

- AF-01: Người dùng bỏ đánh dấu (đánh nhầm) → hệ thống đặt is_actioned = false, xoá actioned_at và actioned_by_user, phát event customer.unactioned.

**Luồng ngoại lệ**

- EX-01: Khách hàng không có trong gold_features → hệ thống trả 404 và nhắc chạy tầng Gold trước.
- EX-02: Kafka không sẵn sàng → hệ thống vẫn lưu thay đổi, chỉ ghi log lỗi phát event.

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-CUSTOMER-1 | `/p2/customers` | Danh sách khách hàng | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-2 | `/p2/customers/[id]` | Chi tiết khách hàng | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-3 | `/p2/vendors` | Danh sách nhà cung cấp | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-4 | `/p2/vendors/[id]` | Chi tiết nhà cung cấp | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-CUSTOMER-5 | `/p2/contracts/partners` | Hợp đồng đối tác | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-CUSTOMER-6 | `/p2/customers/at-risk` | Khách hàng có rủi ro và North Star | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-CUSTOMER-7 | `/p2/cs/inbox` | Hộp thư ticket CSKH | OPERATOR | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-8 | `/p2/cs/tickets/[id]` | Chi tiết ticket CSKH | OPERATOR | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-9 | `/p2/cs/nps` | Bảng NPS và follow-up | MANAGER, VIEWER | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-10 | `/p2/cs/refunds` | Hàng chờ duyệt hoàn tiền | MANAGER, OPERATOR | Bản dựng tĩnh | 0 |
| SRD-CUSTOMER-11 | `/p2/cs/churn-save` | Không gian giữ chân khách hàng | OPERATOR | Bản dựng tĩnh | 0 |
Đặc tả từng màn hình: [SRD-CUSTOMER](SRD-CUSTOMER.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-CUSTOMER-001 | Danh sách khách hàng | Đã có | UC-CUSTOMER-01 | `/p2/customers`<br>`/p2/customers/[id]` | 4 |
| FR-CUSTOMER-002 | Chi tiết khách hàng kèm hợp đồng | Đã có | UC-CUSTOMER-01 | `/p2/customers`<br>`/p2/customers/[id]` | 4 |
| FR-CUSTOMER-003 | Danh sách nhà cung cấp | Đã có | UC-CUSTOMER-02 | `/p2/vendors`<br>`/p2/vendors/[id]` | 3 |
| FR-CUSTOMER-004 | Chi tiết nhà cung cấp kèm hợp đồng | Đã có | UC-CUSTOMER-02 | `/p2/vendors`<br>`/p2/vendors/[id]` | 3 |
| FR-CUSTOMER-005 | Danh sách hợp đồng khách hàng | Đã có | UC-CUSTOMER-03 | `/p2/contracts/partners`<br>`/p2/customers/[id]`<br>`/p2/vendors/[id]` | 4 |
| FR-CUSTOMER-006 | Danh sách hợp đồng nhà cung cấp | Đã có | UC-CUSTOMER-03 | `/p2/contracts/partners`<br>`/p2/customers/[id]`<br>`/p2/vendors/[id]` | 4 |
| FR-CUSTOMER-007 | Tạo và sửa hồ sơ đối tác | Hoãn | UC-CUSTOMER-03 | `/p2/contracts/partners`<br>`/p2/customers/[id]`<br>`/p2/vendors/[id]` | 4 |
| FR-CUSTOMER-008 | Tính doanh thu có nguy cơ mất | Đã có | UC-CUSTOMER-04 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-009 | Chỉ số North Star | Đã có | UC-CUSTOMER-04 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-010 | Danh sách khách hàng có rủi ro | Đã có | UC-CUSTOMER-04 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-011 | Đánh dấu khách hàng đã xử lý | Đã có | UC-CUSTOMER-05 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-012 | Lưu vết người và thời điểm xử lý | Đã có | UC-CUSTOMER-05 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-013 | Nhãn rủi ro churn riêng | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-014 | Hộp thư và chi tiết ticket CSKH | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-015 | Bảng NPS và quy tắc follow-up | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-016 | Hàng chờ duyệt hoàn tiền | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-017 | Không gian giữ chân khách hàng | Chưa có | **chưa có use case** | — | — |
