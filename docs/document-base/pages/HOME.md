---
code: HOME
title: "Bộ tài liệu Kaori"
doc_type: home
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/HOME.md
hash: sha256:e9a821db5d256f6f89bc3e5069347b21f0bbaebeeb56172200aaa442f2e1d8e2
---

# Bộ tài liệu Kaori

Kaori là SaaS B2B dùng AI biến dữ liệu kinh doanh thành quyết định cho doanh nghiệp, không cần data engineer. Bộ tài liệu này là **nguồn sự thật duy nhất** của dự án: sản phẩm, nghiệp vụ, kiến trúc, hợp đồng API, vận hành.

> Tài liệu viết bằng tiếng Việt, giữ thuật ngữ kỹ thuật tiếng Anh. Rê chuột lên thuật ngữ có gạch chấm bên dưới để xem tên đầy đủ và nghĩa. Toàn bộ thuật ngữ nằm ở [GLOSSARY](GLOSSARY.md).

## Bắt đầu từ đâu

| Anh/chị cần | Đọc |
|---|---|
| Hiểu bộ tài liệu vận hành thế nào, sửa ở đâu | [DOC-CONTROL](DOC-CONTROL.md) |
| Kế hoạch xây lại hệ thống bằng Rust và Next.js | [REBUILD-RUST](REBUILD-RUST.md) |
| Đưa lên AWS, scale, doanh nghiệp nhiều pháp nhân ở nhiều nước | [DEPLOY-AWS](DEPLOY-AWS.md) |
| Hệ thống xử lý exception và ghi log thế nào | [ERR-LOG](ERR-LOG.md) |
| Những điều không bao giờ được phá | [INV](INV.md) |
| Vì sao kiến trúc như hiện nay | [ADR](ADR.md) |
| API có những gì | [API](API.md) |
| Cơ sở dữ liệu đã thay đổi qua những bước nào | [MIG](MIG.md) |
| Tham số cấu hình chỉnh được | [KNOB](KNOB.md) |
| Một thuật ngữ nghĩa là gì | [GLOSSARY](GLOSSARY.md) |
| Ai đã đổi gì trong tài liệu | [HISTORY](HISTORY.md) |

## Quy mô hiện tại

| Hạng mục | Số lượng |
|---|---|
| Tài liệu | 56 |
| Bất biến (K) | 26 |
| Thuật ngữ có chú giải | 133 |
| Migration | 148 |
| Endpoint API | 322 |
| Knob cấu hình | 69 |
Các số ở bảng trên và ở [MIG](MIG.md), [API](API.md), [KNOB](KNOB.md) được công cụ đọc thẳng từ mã nguồn mỗi lần dựng, không chép tay.

## Toàn bộ tài liệu

### Kiến trúc

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [REBUILD-RUST](REBUILD-RUST.md) | Kế hoạch xây lại: backend Rust, frontend Next.js | Kế hoạch | 0.2.0 | Đang duyệt |
| [DEPLOY-AWS](DEPLOY-AWS.md) | Kiến trúc triển khai trên AWS: scale và doanh nghiệp nhiều pháp nhân | Kiến trúc | 0.1.0 | Đang duyệt |
| [ERR-LOG](ERR-LOG.md) | Xử lý exception và ghi log | Kiến trúc | 0.1.0 | Đang duyệt |
| [INV](INV.md) | Bất biến hệ thống (K-1 tới K-26) | Kiến trúc | 0.1.0 | Đang duyệt |
| [ADR](ADR.md) | Quyết định kiến trúc (ADR) (41 tài liệu con) | Kiến trúc | 0.1.0 | Đang duyệt |

### Hợp đồng kỹ thuật

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [API](API.md) | Danh mục API (2 tài liệu con) | Sổ đăng ký (sinh tự động) | 0.1.0 | Đang duyệt |
| [MIG](MIG.md) | Sổ migration cơ sở dữ liệu | Sổ đăng ký (sinh tự động) | 0.1.0 | Đang duyệt |
| [KNOB](KNOB.md) | Sổ knob cấu hình | Sổ đăng ký (sinh tự động) | 0.1.0 | Đang duyệt |

### Quản trị tài liệu

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [DOC-CONTROL](DOC-CONTROL.md) | Quy trình tài liệu: nguồn, phiên bản, duyệt, cập nhật | Quản trị tài liệu | 0.1.0 | Đang duyệt |
| [GLOSSARY](GLOSSARY.md) | Thuật ngữ và chú giải | Thuật ngữ | 0.2.0 | Đang duyệt |
| [HISTORY](HISTORY.md) | Nhật ký thay đổi | Quản trị tài liệu | 0.1.0 | Đang duyệt |
| [ARCH-DOCS-PROPOSAL](ARCH-DOCS-PROPOSAL.md) | Đề xuất: hệ thống tài liệu một nguồn hai bản và cấu hình cho AI | Đề xuất | 0.1.0 | Đang duyệt |
