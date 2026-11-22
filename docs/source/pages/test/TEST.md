---
code: TEST
title: "Chiến lược kiểm thử"
doc_type: test
section: 6
order: 10
---
Cách Kaori biết một thay đổi là đúng trước khi tới tay khách. Áp dụng cho bản xây lại bằng Rust và frontend Next.js.

## 1. Mục tiêu

1. Không bất biến nào ở [[page:INV]] bị phá mà không có kiểm thử báo.
2. Mỗi yêu cầu chức năng truy được tới ít nhất một ca kiểm thử ([[page:RTM]]).
3. Frontend và backend không lệch hợp đồng.
4. Kết quả của AI được đo, không được tin theo cảm giác.

## 2. Các tầng kiểm thử

| Tầng | Kiểm gì | Chạy khi | Tài liệu |
|---|---|---|---|
| Đơn vị | Một hàm, một kiểu dữ liệu, không cần hạ tầng | Mỗi lần lưu mã, CI | [[page:TEST-UNIT]] |
| Bất biến | Từng bất biến K, mang đúng mã của nó | CI | [[page:TEST-UNIT]] mục 3 |
| Tích hợp | Mã nghiệp vụ với Postgres thật: RLS, giao dịch, hàng đợi | CI | [[page:TEST-INT]] |
| Hợp đồng cổng | Mỗi bộ nối của một cổng hạ tầng qua cùng một bộ kiểm | CI; bắt buộc khi thêm bộ nối | [[page:TEST-INT]] mục 3 |
| API | Từng endpoint so với đặc tả OpenAPI | CI | [[page:TEST-API]] |
| Chức năng | Ca sinh từ luồng use case, chạy trên màn hình thật | Nghiệm thu lát cắt | [[page:TC]] |
| AI | Chất lượng và hành vi an toàn của mô hình | Khi đổi mô hình, prompt, hoặc dữ liệu tri thức | [[page:TEST-AI]] |
| Phi chức năng | Tải, khôi phục, quan sát | Trước mỗi mốc lớn | [[page:TEST-NFR]] |
| An ninh | Cách ly tenant, phân quyền, tiêm lệnh | CI và trước khi có khách production | [[page:TEST-SEC]] |
| Hồi quy | Không làm hỏng thứ đang chạy | Mỗi lần phát hành | [[page:TEST-REG]] |

## 3. Ba tầng kiểm chứng trước khi gọi là xong

Bài học đã trả giá: kiểm thử tự động đạt, chạy trên tệp thật lộ thêm bốn lỗi, mở màn hình thật lộ thêm bốn lỗi nữa. Vì vậy mỗi thay đổi có ảnh hưởng tới người dùng phải qua đủ:

1. Kiểm thử tự động đạt.
2. Chạy trên dữ liệu thật qua đúng đường chạy thật.
3. Mở màn hình thật và so số trên màn với số trong cơ sở dữ liệu.

## 4. Quy tắc, cài đặt, quản lý lỗi

[[page:TEST-RULES]] · [[page:TEST-IMPL]] · [[page:TEST-DEFECT]]

## 5. Tài liệu con

{{macro:children}}
