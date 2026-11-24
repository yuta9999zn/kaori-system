---
code: TEST
title: "Chiến lược kiểm thử"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST.md
hash: sha256:90d23e73c2cb9a1b76c2cbf90bcd8f70b51aae8cddd32a9b3382d37aec65b150
---

# Chiến lược kiểm thử

Cách Kaori biết một thay đổi là đúng trước khi tới tay khách. Áp dụng cho bản xây lại bằng Rust và frontend Next.js.

## 1. Mục tiêu

1. Không bất biến nào ở [INV](INV.md) bị phá mà không có kiểm thử báo.
2. Mỗi yêu cầu chức năng truy được tới ít nhất một ca kiểm thử ([RTM](RTM.md)).
3. Frontend và backend không lệch hợp đồng.
4. Kết quả của AI được đo, không được tin theo cảm giác.

## 2. Các tầng kiểm thử

| Tầng | Kiểm gì | Chạy khi | Tài liệu |
|---|---|---|---|
| Đơn vị | Một hàm, một kiểu dữ liệu, không cần hạ tầng | Mỗi lần lưu mã, CI | [TEST-UNIT](TEST-UNIT.md) |
| Bất biến | Từng bất biến K, mang đúng mã của nó | CI | [TEST-UNIT](TEST-UNIT.md) mục 3 |
| Tích hợp | Mã nghiệp vụ với Postgres thật: RLS, giao dịch, hàng đợi | CI | [TEST-INT](TEST-INT.md) |
| Hợp đồng cổng | Mỗi bộ nối của một cổng hạ tầng qua cùng một bộ kiểm | CI; bắt buộc khi thêm bộ nối | [TEST-INT](TEST-INT.md) mục 3 |
| API | Từng endpoint so với đặc tả OpenAPI | CI | [TEST-API](TEST-API.md) |
| Chức năng | Ca sinh từ luồng use case, chạy trên màn hình thật | Nghiệm thu lát cắt | [TC](TC.md) |
| AI | Chất lượng và hành vi an toàn của mô hình | Khi đổi mô hình, prompt, hoặc dữ liệu tri thức | [TEST-AI](TEST-AI.md) |
| Phi chức năng | Tải, khôi phục, quan sát | Trước mỗi mốc lớn | [TEST-NFR](TEST-NFR.md) |
| An ninh | Cách ly tenant, phân quyền, tiêm lệnh | CI và trước khi có khách production | [TEST-SEC](TEST-SEC.md) |
| Hồi quy | Không làm hỏng thứ đang chạy | Mỗi lần phát hành | [TEST-REG](TEST-REG.md) |

## 3. Ba tầng kiểm chứng trước khi gọi là xong

Bài học đã trả giá: kiểm thử tự động đạt, chạy trên tệp thật lộ thêm bốn lỗi, mở màn hình thật lộ thêm bốn lỗi nữa. Vì vậy mỗi thay đổi có ảnh hưởng tới người dùng phải qua đủ:

1. Kiểm thử tự động đạt.
2. Chạy trên dữ liệu thật qua đúng đường chạy thật.
3. Mở màn hình thật và so số trên màn với số trong cơ sở dữ liệu.

## 4. Quy tắc, cài đặt, quản lý lỗi

[TEST-RULES](TEST-RULES.md) · [TEST-IMPL](TEST-IMPL.md) · [TEST-DEFECT](TEST-DEFECT.md)

## 5. Tài liệu con

| Mã | Tài liệu | Phiên bản | Trạng thái |
|---|---|---|---|
| [TEST-RULES](TEST-RULES.md) | Quy tắc kiểm thử | 0.1.0 | Đang duyệt |
| [TEST-UNIT](TEST-UNIT.md) | Kiểm thử đơn vị và kiểm thử bất biến | 0.2.0 | Đang duyệt |
| [TEST-INT](TEST-INT.md) | Kiểm thử tích hợp và hợp đồng cổng | 0.1.0 | Đang duyệt |
| [TEST-API](TEST-API.md) | Kiểm thử API và hợp đồng | 0.1.0 | Đang duyệt |
| [TEST-NFR](TEST-NFR.md) | Kiểm thử phi chức năng | 0.1.0 | Đang duyệt |
| [TEST-AI](TEST-AI.md) | Kiểm thử AI | 0.1.0 | Đang duyệt |
| [TEST-REG](TEST-REG.md) | Kiểm thử hồi quy và nâng cấp | 0.1.0 | Đang duyệt |
| [TEST-IMPL](TEST-IMPL.md) | Cài đặt kiểm thử | 0.1.0 | Đang duyệt |
| [TEST-DEFECT](TEST-DEFECT.md) | Quản lý lỗi | 0.2.0 | Đang duyệt |
| [TEST-SEC](TEST-SEC.md) | Kiểm thử an ninh | 0.2.0 | Đang duyệt |