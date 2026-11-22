---
code: AGENT-OPS
title: "Quy tắc làm việc cho agent AI viết mã"
doc_type: guide
version: 0.1.1
status: in_review
updated: 2026-11-22
source: docs/source/pages/ops/AGENT-OPS.md
hash: sha256:f480aa93975f3ef5f65767a495ba4202a687d7d256ea9737a41f0fda43990ae9
---

# Quy tắc làm việc cho agent AI viết mã

Agent AI tham gia viết mã và tài liệu của dự án. Tài liệu này quy định agent được làm gì, phải kiểm gì, và khi nào phải dừng để hỏi người.

## 1. Căn cứ làm việc

1. Nghiệp vụ lấy từ bộ tài liệu này. Agent không tự đặt thêm yêu cầu, quy tắc, API hay bảng. Thiếu thì ghi vào [BA-REVIEW](BA-REVIEW.md).
2. Chỉ tài liệu Đã duyệt là căn cứ viết mã. Tài liệu Đang duyệt đọc được nhưng có thể còn đổi.
3. Trích dẫn kèm mã, ví dụ `FR-DATA-003` hoặc `K-13`.

## 2. Vòng làm việc và cổng kiểm

| Vòng | Việc | Cổng bắt buộc |
|---|---|---|
| Tìm hiểu | Đọc tài liệu của phân hệ, bất biến liên quan, mã hiện có | — |
| Lập kế hoạch | Nêu phạm vi, tệp sẽ đổi, cách kiểm | Tài liệu căn cứ ở trạng thái Đã duyệt |
| Thực hiện | Một nhánh một việc; kiểm thử viết trước | — |
| Kiểm chứng | Ba tầng: kiểm thử tự động; chạy trên dữ liệu thật; mở màn hình thật | Mọi kiểm thử đạt; `kdocs check` đạt |
| Bàn giao | Mở PR, mô tả đã làm gì, đã kiểm gì, chưa kiểm gì | CI đạt |

Ba tầng kiểm chứng là bắt buộc: kiểm thử tự động đạt chưa nói được màn hình chạy đúng.

## 3. Việc agent không tự làm

- Duyệt tài liệu; gộp PR vào nhánh chính; ghi đè lịch sử nhánh.
- Xoá dữ liệu; chạy lệnh trên cơ sở dữ liệu production.
- Thêm nhà cung cấp AI ngoài hoặc thêm khoá của nhà cung cấp.
- Nới một ngưỡng kiểm thử cho kiểm thử đạt.
- Đổi một bất biến ở [INV](INV.md).

## 4. Khi nào dừng và hỏi

- Yêu cầu mâu thuẫn với một bất biến hoặc một nguyên tắc ở [PRINCIPLES](PRINCIPLES.md).
- Tài liệu và mã nói khác nhau về nghiệp vụ.
- Việc cần một quyết định về chi phí, pháp lý, hoặc phạm vi.
- Một kiểm thử đang đạt bị hỏng mà không rõ vì sao.

## 5. Báo cáo trung thực

- Không báo "đạt" khi chưa có kết quả của một lần chạy thật.
- Nêu rõ phần chưa kiểm, phần chưa làm, và phần bị bỏ qua.
- Kết quả xấu được báo thẳng; không sửa phép đo cho đẹp.

## 6. Sau mỗi việc

Cập nhật bộ tài liệu trong cùng PR với thay đổi; chạy `kdocs sync`; ghi vào sổ việc đang làm những gì còn dở và đang chờ ai.
