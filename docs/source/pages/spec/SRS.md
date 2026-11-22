---
code: SRS
title: "Đặc tả phần mềm tổng hợp (SRS)"
doc_type: srs
section: 5
order: 3
---
Bản đồ nối yêu cầu nghiệp vụ với thiết kế phần mềm. Tài liệu này không lặp lại nội dung; nó chỉ ra mỗi loại đặc tả nằm ở đâu.

## 1. Bản đồ đặc tả

| Câu hỏi | Tài liệu |
|---|---|
| Vì sao làm, cho ai | [[page:PRINCIPLES]], [[page:BRD]], [[page:STAKEHOLDERS]] |
| Hệ thống phải làm gì, theo phân hệ | [[page:FDD]] và FDD của từng phân hệ |
| Người dùng làm gì, qua màn hình nào | [[page:PRD]], [[page:UC]], SRD của từng phân hệ, [[page:WEB]] |
| Dữ liệu trông thế nào | [[page:DOMAIN]] và ENT của từng phân hệ, [[page:MIG]] |
| Giao tiếp giữa frontend và backend | [[page:API]] và API của từng phân hệ |
| Thông báo và kiểm dữ liệu nhập | [[page:MSG]], [[page:VR]] |
| Điều không bao giờ được phá | [[page:INV]] |
| Hệ thống được dựng thế nào | [[page:ARCH]], [[page:REBUILD-RUST]], [[page:DEPLOY-AWS]], [[page:ADR]] |
| Lỗi và log | [[page:ERR-LOG]] |
| An ninh | [[page:SEC]], [[page:VULN]] |
| Kiểm thử | [[page:TEST]], [[page:TC]], [[page:RTM]] |
| Triển khai và vận hành | [[page:ROLLOUT]], [[page:KNOB]] |

## 2. Yêu cầu phi chức năng và nơi thực hiện

| Yêu cầu | Thực hiện ở | Kiểm bằng |
|---|---|---|
| NFR-001 Cách ly tenant | `kaori-db`: `TenantTx`, RLS | Kiểm thử bất biến K-1, K-12 |
| NFR-002 Dữ liệu ở đúng nơi | Bộ định tuyến tenant theo `home_cell` | Kiểm thử định tuyến |
| NFR-003 Scale ngang | Tiến trình không trạng thái; vai `api` và `worker` | Chạy nhiều bản |
| NFR-004 Di động giữa các môi trường | Tám cổng ở [[page:ARCH]] | Bộ kiểm thử hợp đồng của cổng |
| NFR-005, NFR-006 Quan sát được, lỗi nhất quán | Lớp cửa vào ở `kaori-server` | Kiểm thử HTTP của lát S0 |
| NFR-007 Thử lại an toàn | Lớp cửa vào và `Cache` | Kiểm thử K-13 |
| NFR-008 Bảo vệ dữ liệu cá nhân | `kaori-llm` che trước khi gọi ra ngoài; bộ ghi log che | Kiểm thử K-5 |
| NFR-009 Kiểm toán được | Bảng kiểm toán chỉ ghi thêm | Kiểm thử K-6 |
| NFR-010 Độ chính xác số liệu | Kiểu `Money` và `Rate` | Trình biên dịch |

## 3. Ba cơ chế xuyên suốt

| Cơ chế | Tóm tắt | Chi tiết |
|---|---|---|
| Ngữ cảnh tenant | Token chứa người dùng, pháp nhân và phạm vi; lớp cửa vào dựng ngữ cảnh; mọi truy cập dữ liệu nhận ngữ cảnh đó | [[page:ARCH]] mục 6, [[page:INV]] |
| Cửa LLM | Mọi lượt gọi mô hình qua một crate: chọn mô hình theo consent, che dữ liệu cá nhân, trừ hạn mức, ghi kiểm toán, gắn nhãn công bố | FDD của phân hệ AI |
| Việc nền | Xếp vào hàng đợi, thử lại theo loại tác động, hàng đợi lỗi, nhịp tim | [[page:ERR-LOG]] mục 4 và 6 |
