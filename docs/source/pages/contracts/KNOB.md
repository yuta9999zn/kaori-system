---
code: KNOB
title: "Sổ knob cấu hình"
doc_type: registry
section: 4
order: 30
---
Knob là tham số chỉnh được qua biến môi trường mà không sửa mã. Sổ này quét mọi lời gọi `os.getenv(...)` trong mã các service, nên một knob có mặt ở đây đúng khi nó thật sự được đọc.

Nguyên tắc: một knob chỉ nên tồn tại khi khách hàng hoặc người vận hành có thể muốn một câu trả lời khác. Ngưỡng chưa ai từng chỉnh nên là hằng số trong mã.

{{macro:knobs}}
