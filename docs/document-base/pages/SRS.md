---
code: SRS
title: "Đặc tả phần mềm tổng hợp (SRS)"
doc_type: srs
version: 0.1.1
status: in_review
updated: 2026-11-22
source: docs/source/pages/spec/SRS.md
hash: sha256:4c4f1183a4eea0760ec09bc82e58c1f1856330da3a9bda8f40a4f1fc05cea4ad
---

# Đặc tả phần mềm tổng hợp (SRS)

Bản đồ nối yêu cầu nghiệp vụ với thiết kế phần mềm. Tài liệu này không lặp lại nội dung; nó chỉ ra mỗi loại đặc tả nằm ở đâu.

## 1. Bản đồ đặc tả

| Câu hỏi | Tài liệu |
|---|---|
| Vì sao làm, cho ai | [PRINCIPLES](PRINCIPLES.md), [BRD](BRD.md), [STAKEHOLDERS](STAKEHOLDERS.md) |
| Hệ thống phải làm gì, theo phân hệ | [FDD](FDD.md) và FDD của từng phân hệ |
| Người dùng làm gì, qua màn hình nào | [PRD](PRD.md), [UC](UC.md), SRD của từng phân hệ, [WEB](WEB.md) |
| Dữ liệu trông thế nào | [DOMAIN](DOMAIN.md) và ENT của từng phân hệ, [MIG](MIG.md) |
| Giao tiếp giữa frontend và backend | [API](API.md) và API của từng phân hệ |
| Thông báo và kiểm dữ liệu nhập | [MSG](MSG.md), [VR](VR.md) |
| Điều không bao giờ được phá | [INV](INV.md) |
| Hệ thống được dựng thế nào | [ARCH](ARCH.md), [REBUILD-RUST](REBUILD-RUST.md), [DEPLOY-AWS](DEPLOY-AWS.md), [ADR](ADR.md) |
| Lỗi và log | [ERR-LOG](ERR-LOG.md) |
| An ninh | [SEC](SEC.md), [VULN](VULN.md) |
| Kiểm thử | [TEST](TEST.md), [TC](TC.md), [RTM](RTM.md) |
| Triển khai và vận hành | [ROLLOUT](ROLLOUT.md), [KNOB](KNOB.md) |

## 2. Yêu cầu phi chức năng và nơi thực hiện

| Yêu cầu | Thực hiện ở | Kiểm bằng |
|---|---|---|
| NFR-001 Cách ly tenant | `kaori-db`: `TenantTx`, RLS | Kiểm thử bất biến K-1, K-12 |
| NFR-002 Dữ liệu ở đúng nơi | Bộ định tuyến tenant theo `home_cell` | Kiểm thử định tuyến |
| NFR-003 Scale ngang | Tiến trình không trạng thái; vai `api` và `worker` | Chạy nhiều bản |
| NFR-004 Di động giữa các môi trường | Tám cổng ở [ARCH](ARCH.md) | Bộ kiểm thử hợp đồng của cổng |
| NFR-005, NFR-006 Quan sát được, lỗi nhất quán | Lớp cửa vào ở `kaori-server` | Kiểm thử HTTP của lát S0 |
| NFR-007 Thử lại an toàn | Lớp cửa vào và `Cache` | Kiểm thử K-13 |
| NFR-008 Bảo vệ dữ liệu cá nhân | `kaori-llm` che trước khi gọi ra ngoài; bộ ghi log che | Kiểm thử K-5 |
| NFR-009 Kiểm toán được | Bảng kiểm toán chỉ ghi thêm | Kiểm thử K-6 |
| NFR-010 Độ chính xác số liệu | Kiểu `Money` và `Rate` | Trình biên dịch |

## 3. Ba cơ chế xuyên suốt

| Cơ chế | Tóm tắt | Chi tiết |
|---|---|---|
| Ngữ cảnh tenant | Token chứa người dùng, pháp nhân và phạm vi; lớp cửa vào dựng ngữ cảnh; mọi truy cập dữ liệu nhận ngữ cảnh đó | [ARCH](ARCH.md) mục 6, [INV](INV.md) |
| Cửa LLM | Mọi lượt gọi mô hình qua một crate: chọn mô hình theo consent, che dữ liệu cá nhân, trừ hạn mức, ghi kiểm toán, gắn nhãn công bố | FDD của phân hệ AI |
| Việc nền | Xếp vào hàng đợi, thử lại theo loại tác động, hàng đợi lỗi, nhịp tim | [ERR-LOG](ERR-LOG.md) mục 4 và 6 |
