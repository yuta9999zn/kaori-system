---
code: FDD-CUSTOMER
title: "Thiết kế chức năng: Khách hàng và đối tác"
doc_type: fdd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/CUSTOMER.json
hash: sha256:346b5d1c9d6d94af7aed857897c59c220198fafc5ffdf50cc8d4776c886ed137
---

# Thiết kế chức năng: Khách hàng và đối tác

| Mục | Nội dung |
|---|---|
| Phân hệ | Khách hàng và đối tác (CUSTOMER) · Customers and Partners |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-CUSTOMER](PRD-CUSTOMER.md) · [SRD-CUSTOMER](SRD-CUSTOMER.md) · [ENT-CUSTOMER](ENT-CUSTOMER.md) · [API-CUSTOMER](API-CUSTOMER.md) · [TC-CUSTOMER](TC-CUSTOMER.md) |

## 1. Mục đích và phạm vi

Phân hệ giữ hồ sơ khách hàng, nhà cung cấp và hợp đồng với từng bên, đồng thời liệt kê các khách hàng có nguy cơ rời bỏ kèm doanh thu có nguy cơ mất để đội kinh doanh xử lý. Chỉ số North Star của sản phẩm được tính từ chính danh sách này.

Insight về churn chỉ có giá trị khi có người hành động trên từng khách hàng cụ thể. Phân hệ biến kết quả tầng Gold thành một danh sách việc cần làm: khách nào đang có doanh thu có nguy cơ mất, ai đã xử lý, lúc nào. Tổng doanh thu có nguy cơ của các khách đã được xử lý là chỉ số North Star, dùng để đo giá trị hệ thống mang lại cho doanh nghiệp. Hồ sơ khách hàng, nhà cung cấp và hợp đồng cho người dùng một nơi tra cứu thống nhất thay cho bảng tính rời rạc.

**Trong phạm vi**

- Danh sách và chi tiết khách hàng (hồ sơ, năng lực, hạng quan hệ) kèm hợp đồng của khách hàng
- Danh sách và chi tiết nhà cung cấp (hồ sơ, hạng tin cậy) kèm hợp đồng của nhà cung cấp
- Danh sách hợp đồng đối tác gộp hai tab: hợp đồng khách hàng và hợp đồng nhà cung cấp
- Thẻ chỉ số North Star: tổng doanh thu có nguy cơ, phần đã xử lý, tỷ lệ xử lý, 5 lần xử lý gần nhất
- Danh sách khách hàng có rủi ro (revenue_at_risk > 0) phân trang cursor, lọc theo đã/chưa xử lý
- Đánh dấu / bỏ đánh dấu khách hàng đã được xử lý, lưu người và thời điểm, phát event kaori.feedback.actions

**Ngoài phạm vi**

- Tạo, sửa, lưu trữ khách hàng / nhà cung cấp / hợp đồng trên giao diện — hoãn có chủ đích, bản thử nghiệm chỉ đọc để kiểm tra hình dạng dữ liệu
- Mô hình phân loại churn có nhãn HIGH riêng — v0 dùng revenue_at_risk > 0 làm đại diện
- Các màn hình chăm sóc khách hàng (hộp thư ticket, chi tiết ticket, NPS, hoàn tiền, churn save) — mới có khung giao diện, chưa có backend /cs/*
- Hợp đồng ký số nhiều bên của workflow (bảng contracts, màn hình /p2/contracts) — thuộc phân hệ quy trình và tài liệu (ADR-0037)
- Tính revenue_at_risk và tầng Gold — do data-pipeline thực hiện, phân hệ này chỉ đọc gold_features
- Số khách hàng tính phí hàng tháng (COUNT DISTINCT customer_external_id) — thuộc phân hệ billing
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Hệ thống | Tầng Gold tính revenue_at_risk cho từng customer_external_id từ dữ liệu Silver và ghi vào gold_features | UC-CUSTOMER-04 |
| 2 | Người dùng | Mở màn hình khách hàng có rủi ro, xem thẻ North Star và danh sách sắp theo doanh thu có nguy cơ giảm dần | `/p2/customers/at-risk` |
| 3 | Người dùng | Liên hệ, chăm sóc khách hàng ngoài hệ thống theo thứ tự ưu tiên trên danh sách | UC-CUSTOMER-05 |
| 4 | Người dùng | Đánh dấu khách hàng đã được xử lý | UC-CUSTOMER-05 |
| 5 | Hệ thống | Lưu is_actioned, thời điểm, người xử lý; phát event customer.actioned; cập nhật chỉ số North Star | UC-CUSTOMER-05 |
| 6 | Người dùng | Tra cứu hồ sơ khách hàng hoặc nhà cung cấp và các hợp đồng liên quan khi cần ngữ cảnh | `/p2/customers/[id]` |
| 7 | Người dùng | Theo dõi hợp đồng đối tác theo trạng thái và loại hợp đồng | `/p2/contracts/partners` |

```mermaid
flowchart TB
    s1["1. Hệ thống: Tầng Gold tính revenue_at_risk cho từng customer_external_id"]
    s2["2. Người dùng: Mở màn hình khách hàng có rủi ro, xem thẻ North Star và da"]
    s3["3. Người dùng: Liên hệ, chăm sóc khách hàng ngoài hệ thống theo thứ tự ưu"]
    s4["4. Người dùng: Đánh dấu khách hàng đã được xử lý"]
    s5["5. Hệ thống: Lưu is_actioned, thời điểm, người xử lý  phát event customer"]
    s6["6. Người dùng: Tra cứu hồ sơ khách hàng hoặc nhà cung cấp và các hợp đồng"]
    s7["7. Người dùng: Theo dõi hợp đồng đối tác theo trạng thái và loại hợp đồng"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Xem khách hàng, nhà cung cấp, hợp đồng; xem chỉ số North Star; đánh dấu khách hàng có rủi ro đã được xử lý |
| `OPERATOR` | Xem danh sách khách hàng có rủi ro và đánh dấu đã xử lý sau khi liên hệ khách; tra cứu hồ sơ khách hàng, nhà cung cấp, hợp đồng |
| `ANALYST` | Tra cứu hồ sơ và hợp đồng; xem chỉ số North Star và danh sách rủi ro để phân tích |
| `VIEWER` | Xem hồ sơ khách hàng, nhà cung cấp, hợp đồng và chỉ số North Star |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-CUSTOMER-01 | Khách hàng, nhà cung cấp và hợp đồng thuộc về tenant sở hữu mối quan hệ (enterprise_id) và chỉ đọc được trong tenant đó qua RLS. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` |
| RULE-CUSTOMER-02 | Mã khách hàng, mã nhà cung cấp và số hợp đồng là duy nhất trong phạm vi một tenant. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` |
| RULE-CUSTOMER-03 | Khách hàng: customer_type thuộc individual / SMB / enterprise / strategic; status thuộc active / inactive / archived / blacklisted; relationship_tier (nếu có) thuộc platinum / gold / silver / bronze. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` |
| RULE-CUSTOMER-04 | Nhà cung cấp: vendor_type thuộc supplier / platform / consultant / agency / contractor; reliability_tier (nếu có) thuộc platinum / gold / silver / bronze. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` |
| RULE-CUSTOMER-05 | Hợp đồng: status thuộc draft / under_review / active / expired / closed / terminated; renewal_type (nếu có) thuộc manual / auto_renew / one_off. | `infrastructure/postgres/migrations/062_customers_vendors_contracts.sql` |
| RULE-CUSTOMER-06 | revenue_at_risk = 0 nếu khách mua trong 90 ngày gần nhất; ngược lại bằng giá trị nhỏ hơn giữa giá trị mua trung bình và tổng mua trong 12 tháng gần nhất. | `services/data-pipeline/data_plane/gold/aggregator.py` |
| RULE-CUSTOMER-07 | North Star = tổng revenue_at_risk của các khách hàng có rủi ro đã được đánh dấu xử lý (is_actioned = true); tỷ lệ xử lý = phần đã xử lý / tổng doanh thu có nguy cơ. | `services/ai-orchestrator/routers/north_star.py` |
| RULE-CUSTOMER-08 | Chỉ đánh dấu được khách hàng đã có dòng trong gold_features; khách chưa qua tầng Gold trả 404. | `services/ai-orchestrator/routers/north_star.py` |
| RULE-CUSTOMER-09 | Lỗi phát event Kafka không làm huỷ thay đổi is_actioned đã lưu; event được phát cả khi giá trị không đổi. | `services/ai-orchestrator/routers/north_star.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `customers` | 28 | Có | customer_id | `enterprises` |
| `vendors` | 28 | Có | vendor_id | `enterprises` |
| `customer_contracts` | 23 | Có | contract_id | `customers`, `enterprises` |
| `vendor_contracts` | 23 | Có | contract_id | `enterprises`, `vendors` |
```mermaid
erDiagram
    customers ||--o{ customer_contracts : ""
    enterprises ||--o{ customer_contracts : ""
    enterprises ||--o{ customers : ""
    enterprises ||--o{ vendor_contracts : ""
    vendors ||--o{ vendor_contracts : ""
    enterprises ||--o{ vendors : ""
```
Chi tiết từng cột: [ENT-CUSTOMER](ENT-CUSTOMER.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-CUSTOMER-01 | Tra cứu hồ sơ khách hàng | OPERATOR | Tìm một khách hàng và xem hồ sơ cùng các hợp đồng đã ký với khách đó. | FR-CUSTOMER-001, FR-CUSTOMER-002 |
| UC-CUSTOMER-02 | Tra cứu hồ sơ nhà cung cấp | OPERATOR | Tìm một nhà cung cấp và xem hồ sơ cùng các hợp đồng với nhà cung cấp đó. | FR-CUSTOMER-003, FR-CUSTOMER-004 |
| UC-CUSTOMER-03 | Theo dõi hợp đồng đối tác | MANAGER | Nắm các hợp đồng đang hiệu lực hoặc đang xem xét với khách hàng và nhà cung cấp. | FR-CUSTOMER-005, FR-CUSTOMER-006, FR-CUSTOMER-007 |
| UC-CUSTOMER-04 | Xem khách hàng có rủi ro và chỉ số North Star | MANAGER | Biết doanh nghiệp đang có bao nhiêu doanh thu có nguy cơ mất, đã xử lý được bao nhiêu và khách nào cần ưu tiên. | FR-CUSTOMER-008, FR-CUSTOMER-009, FR-CUSTOMER-010 |
| UC-CUSTOMER-05 | Đánh dấu khách hàng đã được xử lý | OPERATOR | Ghi nhận rằng một khách hàng có rủi ro đã được liên hệ hoặc chăm sóc, để doanh thu của khách đó được tính vào North Star. | FR-CUSTOMER-011, FR-CUSTOMER-012 |
Luồng chi tiết của từng use case: [PRD-CUSTOMER](PRD-CUSTOMER.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Hợp đồng đối tác"]
    n1["Không gian giữ chân khách hàng"]
    n2["Hộp thư ticket CSKH"]
    n3["Bảng NPS và follow-up"]
    n4["Hàng chờ duyệt hoàn tiền"]
    n5["Chi tiết ticket CSKH"]
    n6["Danh sách khách hàng"]
    n7["Chi tiết khách hàng"]
    n8["Khách hàng có rủi ro và North Star"]
    n9["Danh sách nhà cung cấp"]
    n10["Chi tiết nhà cung cấp"]
    n6 --> n7
    n6 --> n8
    n9 --> n10
```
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
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

_Chưa ghi nhận khoảng trống nào cho phạm vi này._
## 10. Câu hỏi mở

- Bảng customers (hồ sơ đối tác, khoá customer_id / code) và gold_features (khách hàng có rủi ro, khoá customer_external_id) hiện không liên kết với nhau. Có cần nối hai nguồn để từ danh sách rủi ro mở được hồ sơ khách hàng không, và khoá nối là gì?
- North Star theo định nghĩa chỉ tính khách có churn_risk_label = 'HIGH', nhưng mã nguồn dùng revenue_at_risk > 0 làm đại diện. Khi nào thay bằng nhãn từ mô hình churn, và ngưỡng HIGH do ai quyết định?
- Endpoint đánh dấu khách hàng đã xử lý không kiểm tra vai trò. Vai trò nào được phép đánh dấu và bỏ đánh dấu, vì thao tác này thay đổi trực tiếp chỉ số North Star?
- 'Đã xử lý' hiện chỉ là một cờ bật/tắt kèm ghi chú. Có cần ghi loại hành động (gọi điện, ưu đãi…) và kết quả giữ chân để đo hiệu quả thật không?
- Dữ liệu khách hàng, nhà cung cấp, hợp đồng hiện chỉ vào bằng migration seed cho tenant demo. Doanh nghiệp thật nhập dữ liệu bằng cách nào: nhập tay, import tệp hay đồng bộ từ pipeline?
- Nhóm màn hình chăm sóc khách hàng (/p2/cs/*) mới có khung giao diện và không có trên sidebar. Giữ trong lộ trình hay gỡ khỏi bản phát hành hiện tại?
- Ngưỡng 90 ngày không mua hàng để tính revenue_at_risk đang viết cứng. Có cho mỗi doanh nghiệp tự chỉnh theo chu kỳ mua hàng của ngành không?
