---
code: CR
title: "Sổ change request"
doc_type: business
section: 2
order: 60
---
Mỗi thay đổi về phạm vi, nghiệp vụ hoặc kiến trúc được ghi một mã CR: thay đổi gì, vì sao, ai quyết định. Tài liệu khác nhắc tới thay đổi bằng mã.

{{macro:changes}}

## Cách ghi một change request

1. Thêm một mục vào `docs/source/data/changes.json` với mã kế tiếp.
2. Sửa các tài liệu và dữ liệu bị ảnh hưởng.
3. Chạy `kdocs sync` với thông điệp nêu mã CR.
4. Product Owner duyệt các tài liệu đã đổi phiên bản.
