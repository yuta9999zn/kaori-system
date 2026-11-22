---
id: srd
name: SRD — Đặc tả màn hình của một phân hệ
---
| Mục | Nội dung |
|---|---|
| Phân hệ | {{doc.name}} ({{doc.code}}) |
| Tài liệu liên quan | [[page:PRD-{{doc.code}}]] · [[page:WEB]] · [[page:MSG]] · [[page:VR]] |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

{{macro:screens module={{doc.code}}}}

## Đặc tả từng màn hình

{{macro:screen-specs module={{doc.code}}}}
