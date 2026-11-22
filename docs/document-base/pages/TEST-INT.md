---
code: TEST-INT
title: "Kiểm thử tích hợp và hợp đồng cổng"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-INT.md
hash: sha256:922623a135b80ca37fe8af2f9842d8b62e30c17c4b963a2c2f333c3ad4038210
---

# Kiểm thử tích hợp và hợp đồng cổng

## 1. Phạm vi

Kiểm mã nghiệp vụ cùng với hạ tầng thật: Postgres có RLS, hàng đợi, kho tệp. Chạy trong CI với Postgres trong container.

## 2. Những thứ chỉ kiểm thử tích hợp mới bắt được

| Hành vi | Vì sao không kiểm được bằng đối tượng giả |
|---|---|
| RLS lọc đúng tenant | Policy nằm trong cơ sở dữ liệu |
| Việc nền quét nhiều tenant chạy được trên kết nối đã dùng cho tenant | Trạng thái của biến phiên chỉ có trên kết nối thật |
| Ràng buộc duy nhất và khoá ngoại ra đúng lớp lỗi | Mã lỗi do cơ sở dữ liệu trả |
| Migration chạy được từ rỗng và tương thích ngược | Cần cơ sở dữ liệu thật |
| Hai tiến trình cùng nhận một việc trong hàng đợi | Cần khoá thật |

## 3. Bộ kiểm thử hợp đồng của cổng

Mỗi cổng ở [ARCH](ARCH.md) mục 2 có một bộ kiểm thử viết một lần, nhận vào một bộ nối bất kỳ. Bộ nối trong bộ nhớ, bộ nối hiện tại và bộ nối AWS sau này đều phải qua đúng bộ đó.

| Cổng | Hợp đồng được kiểm |
|---|---|
| `JobQueue` | Việc đã xếp được giao ít nhất một lần; không báo xong thì được giao lại; quá số lần thử thì vào hàng đợi lỗi; việc của tenant này không lẫn sang tenant khác |
| `ObjectStore` | Ghi rồi đọc ra đúng nội dung; khoá không có tiền tố tenant bị từ chối; tầng chỉ ghi thêm không ghi đè được |
| `SecretStore` | Bí mật không có thì báo lỗi rõ; giá trị không xuất hiện trong log |
| `Cache` | Hết hạn đúng thời gian; đặt-nếu-chưa-có là nguyên tử |
| `LlmProvider` | Quá thời hạn thì trả lỗi lớp `unavailable`; phản hồi sai lược đồ thì báo lỗi, không trả nguyên |

## 4. Dữ liệu

Mỗi kiểm thử tự tạo tenant riêng với mã ngẫu nhiên và không dựa vào dữ liệu của kiểm thử khác.
