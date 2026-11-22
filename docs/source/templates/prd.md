---
id: prd
name: PRD — Yêu cầu sản phẩm của một phân hệ
---
| Mục | Nội dung |
|---|---|
| Phân hệ | {{doc.name}} ({{doc.code}}) |
| Tài liệu liên quan | [[page:FDD-{{doc.code}}]] · [[page:SRD-{{doc.code}}]] · [[page:RTM]] |

## 1. Mô tả

{{doc.description}}

## 2. Danh sách tính năng

{{macro:features module={{doc.code}}}}

## 3. User story

{{macro:user-stories module={{doc.code}}}}

## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [[page:TC-{{doc.code}}]] sinh từ chính các luồng này.

{{macro:uc-flows module={{doc.code}}}}

## 5. Màn hình

{{macro:screens module={{doc.code}}}}

Đặc tả từng màn hình: [[page:SRD-{{doc.code}}]].

## 6. Truy vết

{{macro:traceability module={{doc.code}}}}
