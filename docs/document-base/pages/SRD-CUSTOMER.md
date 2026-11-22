---
code: SRD-CUSTOMER
title: "Đặc tả màn hình: Khách hàng và đối tác"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/CUSTOMER.json
hash: sha256:91fd09c430f0f45e229c1902aa1b8a807359c612403a5fbeb75e3e922ff9884b
---

# Đặc tả màn hình: Khách hàng và đối tác

| Mục | Nội dung |
|---|---|
| Phân hệ | Khách hàng và đối tác (CUSTOMER) |
| Tài liệu liên quan | [PRD-CUSTOMER](PRD-CUSTOMER.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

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
## Đặc tả từng màn hình

### SRD-CUSTOMER-1 · Danh sách khách hàng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/customers` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Tra cứu khách hàng, lọc theo trạng thái, loại, hạng quan hệ. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /customers` |
| Use case | UC-CUSTOMER-01 |
| Ghi chú | Trên nhánh main tệp nguồn là frontend/app/(app)/customers/page.tsx (route cũ /customers), đang được chuyển sang /p2/customers. Chỉ đọc. |

### SRD-CUSTOMER-2 · Chi tiết khách hàng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/customers/[id]` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem hồ sơ, năng lực, danh hiệu của khách hàng và danh sách hợp đồng. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /customers/{customer_id}` |
| Use case | UC-CUSTOMER-01, UC-CUSTOMER-03 |
| Ghi chú | Tệp nguồn trên main: frontend/app/(app)/customers/[id]/page.tsx. |

### SRD-CUSTOMER-3 · Danh sách nhà cung cấp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/vendors` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Tra cứu nhà cung cấp, lọc theo trạng thái, loại, hạng tin cậy. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /vendors` |
| Use case | UC-CUSTOMER-02 |
| Ghi chú | Tệp nguồn trên main: frontend/app/(app)/vendors/page.tsx. Chỉ đọc. |

### SRD-CUSTOMER-4 · Chi tiết nhà cung cấp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/vendors/[id]` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem hồ sơ nhà cung cấp và danh sách hợp đồng. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /vendors/{vendor_id}` |
| Use case | UC-CUSTOMER-02, UC-CUSTOMER-03 |
| Ghi chú | Tệp nguồn trên main: frontend/app/(app)/vendors/[id]/page.tsx. |

### SRD-CUSTOMER-5 · Hợp đồng đối tác

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/contracts/partners` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem hợp đồng khách hàng và hợp đồng nhà cung cấp trong hai tab, lọc theo trạng thái và loại. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /customer-contracts`<br>`GET /vendor-contracts` |
| Use case | UC-CUSTOMER-03 |
| Ghi chú | Tệp nguồn trên main: frontend/app/(app)/contracts/page.tsx. Khác với /p2/contracts (hợp đồng ký số của workflow). |

### SRD-CUSTOMER-6 · Khách hàng có rủi ro và North Star

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/customers/at-risk` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Xem doanh thu có nguy cơ mất, tỷ lệ đã xử lý và đánh dấu từng khách hàng đã được xử lý. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /dashboard/north-star`<br>`GET /customers/at-risk`<br>`POST /customers/{customer_external_id}/action` |
| Use case | UC-CUSTOMER-04, UC-CUSTOMER-05 |
| Ghi chú | Component f060-customers-at-risk.tsx. Mục duy nhất của nhóm 'Khách hàng' trên sidebar hiện tại. |

### SRD-CUSTOMER-7 · Hộp thư ticket CSKH

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/cs/inbox` |
| Tác nhân | OPERATOR |
| Mục tiêu | Phân loại và xử lý hàng chờ ticket chăm sóc khách hàng. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 77-cs-ticket-inbox.tsx: khung giao diện, mảng ticket rỗng viết cứng, chưa gọi API; backend /cs/* chưa có. Không có trên sidebar. |

### SRD-CUSTOMER-8 · Chi tiết ticket CSKH

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/cs/tickets/[id]` |
| Tác nhân | OPERATOR |
| Mục tiêu | Xem hội thoại của ticket, ngữ cảnh khách hàng và soạn phản hồi. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 78-cs-ticket-detail.tsx: chưa gọi API. Không có trên sidebar. |

### SRD-CUSTOMER-9 · Bảng NPS và follow-up

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/cs/nps` |
| Tác nhân | MANAGER, VIEWER |
| Mục tiêu | Xem NPS theo phân khúc và đặt quy tắc follow-up. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 79-cs-nps-dashboard.tsx: chưa gọi API. Không có trên sidebar. |

### SRD-CUSTOMER-10 · Hàng chờ duyệt hoàn tiền

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/cs/refunds` |
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Xem và duyệt yêu cầu hoàn tiền. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 80-cs-refund-queue.tsx: chưa gọi API. Không có trên sidebar. |

### SRD-CUSTOMER-11 · Không gian giữ chân khách hàng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/cs/churn-save` |
| Tác nhân | OPERATOR |
| Mục tiêu | Xem danh mục khách hàng rủi ro churn và chạy playbook can thiệp. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 81-cs-churn-save.tsx: chưa gọi API. Không có trên sidebar. |
