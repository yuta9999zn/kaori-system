---
code: VR
title: "Quy tắc ràng buộc dữ liệu nhập"
doc_type: spec
section: 5
order: 70
---
Quy tắc kiểm tra dữ liệu người dùng nhập, dùng chung cho mọi màn hình. Frontend kiểm để phản hồi nhanh; backend kiểm lại và là nơi quyết định. Vi phạm trả lỗi lớp `validation` kèm danh sách trường (xem [[page:ERR-LOG]]). Nguồn: `docs/source/data/validation_rules.json`.

{{macro:validation-rules}}
