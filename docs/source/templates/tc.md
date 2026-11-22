---
id: tc
name: TC — Ca kiểm thử chức năng của một phân hệ
---
| Mục | Nội dung |
|---|---|
| Phân hệ | {{doc.name}} ({{doc.code}}) |
| Tài liệu liên quan | [[page:TEST]] · [[page:PRD-{{doc.code}}]] · [[page:RTM]] |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

{{macro:test-cases module={{doc.code}}}}
