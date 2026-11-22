---
id: fdd
name: FDD — Thiết kế chức năng của một phân hệ
---
| Mục | Nội dung |
|---|---|
| Phân hệ | {{doc.name}} ({{doc.code}}) · {{doc.name_en}} |
| Tài liệu liên quan | [[page:BRD]] · [[page:PRINCIPLES]] · [[page:PRD-{{doc.code}}]] · [[page:SRD-{{doc.code}}]] · [[page:ENT-{{doc.code}}]] · [[page:API-{{doc.code}}]] · [[page:TC-{{doc.code}}]] |

## 1. Mục đích và phạm vi

{{doc.description}}

{{doc.purpose}}

{{macro:scope module={{doc.code}}}}

## 2. Quy trình nghiệp vụ

{{macro:module-process module={{doc.code}}}}

## 3. Vai trò và quyền

{{macro:actors module={{doc.code}}}}

## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([[page:REBUILD-RUST]]).

{{macro:features module={{doc.code}}}}

## 5. Quy tắc nghiệp vụ

{{macro:rules module={{doc.code}}}}

## 6. Dữ liệu

{{macro:entities module={{doc.code}}}}

{{macro:erd module={{doc.code}}}}

Chi tiết từng cột: [[page:ENT-{{doc.code}}]].

## 7. Use case

{{macro:use-cases module={{doc.code}}}}

Luồng chi tiết của từng use case: [[page:PRD-{{doc.code}}]].

## 8. Bản đồ màn hình

{{macro:nav-map module={{doc.code}}}}

{{macro:screens module={{doc.code}}}}

## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [[page:GAPS]].

{{macro:gaps module={{doc.code}}}}

## 10. Câu hỏi mở

{{macro:open-questions module={{doc.code}}}}
