---
code: DOMAIN
title: "Mô hình dữ liệu"
doc_type: entity
section: 4
order: 5
---
Cơ sở dữ liệu là Postgres, cách ly tenant bằng RLS (K-1). Mỗi phân hệ có một tài liệu thực thể liệt kê bảng, cột, khoá và quan hệ, đọc từ ảnh chụp schema mà CI giữ khớp với [[page:MIG]].

Bản xây lại bằng Rust giữ nguyên schema này và gộp các migration thành một bản gốc (quyết định R4 ở [[page:REBUILD-RUST]]).

{{macro:children}}

## Bảng chưa gán phân hệ

{{macro:coverage kind=tables}}
