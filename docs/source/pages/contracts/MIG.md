---
code: MIG
title: "Sổ migration cơ sở dữ liệu"
doc_type: registry
section: 4
order: 20
---
Mỗi migration là một tệp SQL đánh số trong `infrastructure/postgres/migrations/`, chạy theo thứ tự và chỉ chạy một lần. Sổ này đọc thẳng từ thư mục đó.

Quy ước: bảng mới dùng khoá chính UUIDv7 và mã công khai ULID (K-21); thay đổi là bổ sung, cột mới cho phép rỗng hoặc có mặc định; bảng có dữ liệu tenant phải có policy RLS (K-1).

{{macro:migrations}}
