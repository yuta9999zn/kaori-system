---
code: TEST-RULES
title: "Quy tắc kiểm thử"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-RULES.md
hash: sha256:cadba2da85b7cad57c35fced8dd3cd1c9ca700f1ba96f299429ab43dd8678a06
---

# Quy tắc kiểm thử

Áp dụng cho mọi người và mọi agent viết kiểm thử.

| Mã | Quy tắc |
|---|---|
| TR-01 | Tên kiểm thử nói hành vi được kiểm, không nói tên hàm. Kiểm thử của một bất biến hoặc một ca mang mã của nó |
| TR-02 | Không báo đạt khi chưa có kết quả của một lần chạy thật |
| TR-03 | Không sửa một kiểm thử đang hỏng cho nó qua. Sửa mã, hoặc chứng minh kiểm thử sai rồi mới sửa kiểm thử |
| TR-04 | Không nới ngưỡng cho đạt. Ngưỡng của một phép đo được ghi trước khi chạy |
| TR-05 | Kiểm thử lỗi phải thấy đỏ trước: chạy trên mã cũ để thấy nó hỏng, rồi mới áp bản sửa |
| TR-06 | Kiểm thử không phụ thuộc thứ tự chạy, giờ hệ thống, hay mạng ngoài |
| TR-07 | Dữ liệu kiểm thử không chứa dữ liệu thật của khách |
| TR-08 | Mỗi lỗi đã sửa để lại một kiểm thử ngăn nó tái diễn |
| TR-09 | Kiểm thử trên đối tượng giả không thay được kiểm thử trên Postgres thật khi hành vi được kiểm nằm ở cơ sở dữ liệu (RLS, ràng buộc, giao dịch) |
| TR-10 | Kết quả xấu được giữ nguyên và báo thẳng, kèm giải thích |

TR-09 là bài học trực tiếp: lỗi biến phiên rỗng chỉ lộ trên kết nối thật được dùng lại, không lộ trên đối tượng giả.
