---
id: ent
name: ENT — Thực thể dữ liệu của một phân hệ
---
| Mục | Nội dung |
|---|---|
| Phân hệ | {{doc.name}} ({{doc.code}}) |
| Tài liệu liên quan | [[page:DOMAIN]] · [[page:FDD-{{doc.code}}]] · [[page:MIG]] |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

{{macro:entities module={{doc.code}}}}

{{macro:erd module={{doc.code}}}}

## Chi tiết từng bảng

{{macro:entity-specs module={{doc.code}}}}
