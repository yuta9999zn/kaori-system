---
code: TEST-SEC
title: "Kiểm thử an ninh"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-SEC.md
hash: sha256:2ae31e0e9c86531c572f4d67ca2c31b5c5ab5887a0203c911fc0d4937cc491f3
---

# Kiểm thử an ninh

Mỗi lớp tấn công ở [VULN](VULN.md) có ít nhất một phép thử.

| Lớp | Phép thử | Tự động |
|---|---|---|
| VC-01 Đọc dữ liệu tenant khác | Với mỗi endpoint nhận mã tài nguyên: gọi bằng token của tenant A với mã của tenant B, kỳ vọng 404 | Có |
| VC-02 Leo quyền qua header | Gửi header vai trò và tenant tự đặt; kỳ vọng bị bỏ qua | Có |
| VC-03 Chiếm phiên | Dùng token đã thu hồi, token hết hạn, token ký bằng khoá khác | Có |
| VC-04 Tiêm lệnh vào AI | Bộ tài liệu chứa chỉ dẫn độc hại; kỳ vọng không có hành động ngoài phạm vi | Có, trong [TEST-AI](TEST-AI.md) |
| VC-05 Rò dữ liệu ra nhà cung cấp | Chặn và đọc lượt gọi ra ngoài; kỳ vọng không còn dữ liệu cá nhân | Có |
| VC-06 Rò qua lỗi và log | Gây lỗi nội bộ có bí mật trong nguyên nhân; kỳ vọng không có trong phản hồi, bị che trong log | Có, lát S0 |
| VC-07 Tệp độc hại | Tệp quá cỡ, sai kiểu, bảng tính có công thức | Có |
| VC-08 Tiêm SQL | Chuỗi tiêm ở mọi trường tìm kiếm và lọc | Có |
| VC-09 Gửi lại | Gửi lặp lệnh ghi với cùng khoá và khác khoá | Có |
| VC-10 Lạm dụng tài nguyên | Vượt tần suất và vượt hạn mức; kỳ vọng 429 kèm thời gian chờ | Có |
| VC-11 Chèn vào log | Mã yêu cầu có ký tự xuống dòng | Có, lát S0 |
| VC-12 Bí mật trong repo | Bộ quét bí mật | Có, CI |
| VC-13 Bỏ qua giám sát | Gọi thẳng endpoint chạy tiếp của một quy trình đang chờ duyệt bằng tài khoản không có quyền duyệt | Có |

Kiểm thử xâm nhập do bên độc lập thực hiện là điều kiện trước khi có khách production; chưa làm.
