---
code: TEST-UNIT
title: "Kiểm thử đơn vị và kiểm thử bất biến"
doc_type: test
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-UNIT.md
hash: sha256:a0119ea292d6895ec10a0a7d648c2d4c16a28645a22ce86c5fd7144a3ce84a5c
---

# Kiểm thử đơn vị và kiểm thử bất biến

## 1. Phạm vi

Kiểm thử đơn vị kiểm một hàm hoặc một kiểu dữ liệu, không cần cơ sở dữ liệu hay mạng. Nằm cùng tệp với mã (`#[cfg(test)]`) hoặc trong thư mục `tests/` của crate.

## 2. Phải có cho mỗi crate

| Loại | Ví dụ |
|---|---|
| Quy tắc nghiệp vụ thuần | Tính hạn mức, phân loại rủi ro, chọn mô hình theo consent |
| Biên của kiểu dữ liệu | `Money` không nhận số thực; mã định danh từ ngoài bị lọc |
| Chuyển đổi lỗi | Mỗi lỗi của miền ra đúng lớp và đúng mã |
| Che thông tin nhạy cảm | Tên trường và mẫu trong chuỗi |

## 3. Kiểm thử bất biến

Mỗi bất biến ở [INV](INV.md) có ít nhất một kiểm thử mang đúng mã của nó, gom trong một bộ để nhìn một lần là biết bất biến nào đang được canh.

| Bất biến | Kiểm thử chứng minh |
|---|---|
| K-1, K-12 | Request của tenant A không đọc được dòng của tenant B; mã tenant trong thân request bị bỏ qua |
| K-3 | Không crate nào ngoài cửa LLM phụ thuộc thư viện gọi nhà cung cấp |
| K-5 | Chuỗi có email, số điện thoại ra khỏi cửa LLM đã được che; log không chứa chúng |
| K-13 | Gửi lại cùng Idempotency-Key trả kết quả cũ, không tạo bản ghi mới |
| K-14 | Mọi kết cục lỗi là `problem+json` có mã lỗi |
| K-16 | Tham số do mô hình sinh có trường danh tính thì trường đó bị bỏ |
| K-17 | Node thiếu loại tác động thì không đăng ký được |
| K-19 | Mọi dòng log của một request mang mã dấu vết và tenant |
| K-23 | Quy trình rủi ro cao dừng trước bước có tác động không đảo ngược |
| K-24 | Phản hồi do AI sinh có khối công bố |

## 4. Hiện có

Lát S0 có 56 kiểm thử, nằm ở PR #461 chưa gộp: 29 ở `kaori-core` (cấu hình, mô hình lỗi, mã định danh, ghi log, kiểm dữ liệu nhập theo GAP-031), 12 ở `kaori-infra` (hợp đồng của ba cổng, vòng chạy việc nền) và 15 ở `kaori-server` (lớp cửa vào). Trong đó có kiểm thử cho K-14, K-18 (production cấm bí mật từ biến môi trường), phần chỉ-ghi-thêm của K-2, và phần log của K-5 và K-19.
