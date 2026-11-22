---
code: TC-CUSTOMER
title: "Ca kiểm thử: Khách hàng và đối tác"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/CUSTOMER.json
hash: sha256:3f32c3c2f9c26013616faaefe6ecd4f94a1df10235c35d343bfacacb9843ae8f
---

# Ca kiểm thử: Khách hàng và đối tác

| Mục | Nội dung |
|---|---|
| Phân hệ | Khách hàng và đối tác (CUSTOMER) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-CUSTOMER](PRD-CUSTOMER.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-CUSTOMER-01 · Tra cứu hồ sơ khách hàng

Điều kiện trước: Đã đăng nhập; tenant có dữ liệu trong bảng customers.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-CUSTOMER-01-MAIN | Luồng chính | Người dùng mở /p2/customers; hệ thống gọi GET /customers với status mặc định là active. → Người dùng lọc theo loại khách hàng hoặc hạng quan hệ. → Người dùng bấm vào mã hoặc tên một khách hàng. → Hệ thống gọi GET /customers/{customer_id} và hiển thị hồ sơ bên trái, danh sách hợp đồng bên phải. | Hồ sơ và danh sách hợp đồng của khách hàng được hiển thị; không có dữ liệu nào thay đổi. |
| TC-CUSTOMER-01-AF01 | Luồng phụ | Người dùng bỏ bộ lọc status | hệ thống trả cả khách hàng inactive, archived, blacklisted. |
| TC-CUSTOMER-01-EX01 | Ngoại lệ | customer_id không tồn tại hoặc thuộc tenant khác | hệ thống trả 404 'customer not found'. |
| TC-CUSTOMER-01-EX02 | Ngoại lệ | Lỗi tải danh sách | màn hình hiển thị trạng thái lỗi thay cho bảng. |

### UC-CUSTOMER-02 · Tra cứu hồ sơ nhà cung cấp

Điều kiện trước: Đã đăng nhập; tenant có dữ liệu trong bảng vendors.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-CUSTOMER-02-MAIN | Luồng chính | Người dùng mở /p2/vendors; hệ thống gọi GET /vendors. → Người dùng lọc theo trạng thái, loại nhà cung cấp hoặc hạng tin cậy. → Người dùng bấm vào một nhà cung cấp. → Hệ thống gọi GET /vendors/{vendor_id} và hiển thị hồ sơ cùng hợp đồng. | Hồ sơ và danh sách hợp đồng của nhà cung cấp được hiển thị. |
| TC-CUSTOMER-02-AF01 | Luồng phụ | Người dùng đi từ một dòng hợp đồng nhà cung cấp trên /p2/contracts/partners sang thẳng chi tiết nhà cung cấp. | Theo mô tả của nhánh |
| TC-CUSTOMER-02-EX01 | Ngoại lệ | vendor_id không tồn tại hoặc thuộc tenant khác | hệ thống trả 404 'vendor not found'. |

### UC-CUSTOMER-03 · Theo dõi hợp đồng đối tác

Điều kiện trước: Đã đăng nhập; tenant có hợp đồng trong customer_contracts hoặc vendor_contracts.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-CUSTOMER-03-MAIN | Luồng chính | Người dùng mở /p2/contracts/partners; tab hợp đồng khách hàng được chọn sẵn. → Hệ thống gọi GET /customer-contracts theo bộ lọc trạng thái và loại hợp đồng. → Người dùng chuyển sang tab hợp đồng nhà cung cấp; hệ thống gọi GET /vendor-contracts. → Người dùng bấm tên đối tác trên một dòng để mở chi tiết khách hàng hoặc nhà cung cấp tương ứng. | Danh sách hợp đồng theo tab và bộ lọc được hiển thị. |
| TC-CUSTOMER-03-AF01 | Luồng phụ | Người dùng xem hợp đồng của riêng một khách hàng ngay trong màn hình chi tiết khách hàng. | Theo mô tả của nhánh |
| TC-CUSTOMER-03-EX01 | Ngoại lệ | Lỗi tải danh sách | màn hình hiển thị trạng thái lỗi của tab đang mở. |
| TC-CUSTOMER-03-EX02 | Ngoại lệ | Người dùng muốn tạo hoặc sửa hợp đồng | chưa hỗ trợ, dữ liệu chỉ đọc. |

### UC-CUSTOMER-04 · Xem khách hàng có rủi ro và chỉ số North Star

Điều kiện trước: Pipeline đã chạy tới tầng Gold, gold_features có dòng của tenant.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-CUSTOMER-04-MAIN | Luồng chính | Người dùng mở /p2/customers/at-risk. → Hệ thống gọi GET /dashboard/north-star và hiển thị bốn thẻ số liệu cùng 5 lần xử lý gần nhất. → Hệ thống gọi GET /customers/at-risk và hiển thị danh sách sắp theo doanh thu có nguy cơ giảm dần. → Người dùng lọc theo đã xử lý hoặc chưa xử lý. → Người dùng tải thêm; hệ thống dùng cursor để lấy trang kế. | Thẻ North Star và danh sách khách hàng có rủi ro được hiển thị. |
| TC-CUSTOMER-04-AF01 | Luồng phụ | Tenant chưa có khách hàng nào có revenue_at_risk > 0 | các thẻ hiển thị 0 và danh sách rỗng. |
| TC-CUSTOMER-04-EX01 | Ngoại lệ | cursor không hợp lệ | hệ thống trả 400 'Invalid cursor'. |
| TC-CUSTOMER-04-EX02 | Ngoại lệ | Lỗi gọi API | màn hình hiển thị thông báo lỗi dạng problem details. |

### UC-CUSTOMER-05 · Đánh dấu khách hàng đã được xử lý

Điều kiện trước: Khách hàng có dòng trong gold_features của tenant.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-CUSTOMER-05-MAIN | Luồng chính | Người dùng bấm nút đánh dấu trên dòng khách hàng ở /p2/customers/at-risk. → Hệ thống gọi POST /customers/{customer_external_id}/action với is_actioned = true. → Hệ thống cập nhật gold_features và phát event lên kaori.feedback.actions. → Màn hình cập nhật dòng khách hàng và tải lại thẻ North Star. | is_actioned = true, actioned_at và actioned_by_user được lưu; event customer.actioned được phát; thẻ North Star tăng tương ứng. |
| TC-CUSTOMER-05-AF01 | Luồng phụ | Người dùng bỏ đánh dấu (đánh nhầm) | hệ thống đặt is_actioned = false, xoá actioned_at và actioned_by_user, phát event customer.unactioned. |
| TC-CUSTOMER-05-EX01 | Ngoại lệ | Khách hàng không có trong gold_features | hệ thống trả 404 và nhắc chạy tầng Gold trước. |
| TC-CUSTOMER-05-EX02 | Ngoại lệ | Kafka không sẵn sàng | hệ thống vẫn lưu thay đổi, chỉ ghi log lỗi phát event. |
