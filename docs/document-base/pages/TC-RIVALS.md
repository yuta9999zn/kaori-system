---
code: TC-RIVALS
title: "Ca kiểm thử: Phân tích đối thủ"
doc_type: test
version: 0.2.0
status: in_review
updated: 2026-12-08
source: docs/source/templates/tc.md + docs/source/data/modules/RIVALS.json
hash: sha256:5027c94ed0441e4a74d77e741a39afeca232c9b5c4431b12765f8601aeb4e144
---

# Ca kiểm thử: Phân tích đối thủ

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích đối thủ (RIVALS) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-RIVALS](PRD-RIVALS.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-RIVALS-01 · Thiết lập theo dõi đối thủ

Điều kiện trước: Người quản lý đã đăng nhập ở pháp nhân Amusement RJ

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-01-MAIN | Luồng chính | Người quản lý thêm RJ và Mini, đánh dấu quán mình (POST /api/v1/rivals/shops) → Người quản lý thêm các quán đối thủ, chọn cách nhận đá của từng quán → Người quản lý tìm thành phố (GET /api/v1/rivals/places) và lưu vị trí (PATCH /api/v1/rivals/settings) → Người quản lý chọn cách tính tỉ lệ: hiệu chỉnh hoặc tự đặt | Có quán mình, quán đối thủ, vị trí, cách tính tỉ lệ; nhật ký ghi từng thao tác |
| TC-RIVALS-01-AF01 | Luồng phụ | Nguồn thời tiết chưa bật | bỏ bước tìm thành phố; thời tiết nhập tay (UC-RIVALS-06) |
| TC-RIVALS-01-AF02 | Luồng phụ | Chưa biết tỉ lệ | chọn hiệu chỉnh; khi chưa đủ 4 tuần, hệ thống báo lý do |
| TC-RIVALS-01-EX01 | Ngoại lệ | Trùng tên quán | 409 RIVALS.SHOP_NAME_TAKEN |
| TC-RIVALS-01-EX02 | Ngoại lệ | Đã đủ 100 quán đang theo dõi, hay 500 quán kể cả đã lưu trữ | 409 RIVALS.SHOP_LIMIT |
| TC-RIVALS-01-EX03 | Ngoại lệ | Chọn tỉ lệ tự đặt mà không nhập tỉ lệ | 422 VALIDATION.INVALID_FIELD |

### UC-RIVALS-02 · Ghi số đá hằng ngày

Điều kiện trước: Đã có quán (UC-RIVALS-01)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-02-MAIN | Luồng chính | Người dùng chọn ngày → Người dùng nhập số túi từng quán, số khách của quán mình → Hệ thống lưu mọi dòng trong một giao dịch (POST /api/v1/rivals/days/{day}) | Mỗi quán có một dòng cho ngày đó; nhật ký ghi ngày và số dòng |
| TC-RIVALS-02-AF01 | Luồng phụ | Quán không nhận đá hôm đó | ghi 0 túi (khác với không ghi) |
| TC-RIVALS-02-AF02 | Luồng phụ | Ghi nhầm | ghi lại cùng ngày (thay dòng cũ) hoặc xoá dòng (DELETE /api/v1/rivals/days/{day}/shops/{shop_id}) |
| TC-RIVALS-02-EX01 | Ngoại lệ | Số khách cho quán đối thủ | 422 RIVALS.CUSTOMERS_OWN_ONLY |
| TC-RIVALS-02-EX02 | Ngoại lệ | Quán đã lưu trữ | 409 RIVALS.SHOP_ARCHIVED |
| TC-RIVALS-02-EX03 | Ngoại lệ | Ngày sau hôm nay | 422 RIVALS.DAY_OUT_OF_RANGE |
| TC-RIVALS-02-EX04 | Ngoại lệ | Gửi lại cùng Idempotency-Key | nhận lại kết quả lần đầu |

### UC-RIVALS-03 · Xem bảng số đá và khách ước tính

Điều kiện trước: Đã có số liệu

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-03-MAIN | Luồng chính | Người dùng chọn khoảng ngày (tối đa 93) → Hệ thống trả bảng theo ngày và theo tuần (GET /api/v1/rivals/board) → Người dùng đọc khách ước tính, khoảng thấp–cao và thị phần tuần | Không thay đổi dữ liệu |
| TC-RIVALS-03-AF01 | Luồng phụ | Quán nhận đá theo đợt | chỉ có ước tính theo tuần |
| TC-RIVALS-03-AF02 | Luồng phụ | Tuần chưa trọn | không có thị phần và không có số khách thật của tuần |
| TC-RIVALS-03-EX01 | Ngoại lệ | Khoảng ngày ngược hoặc quá 93 ngày | 422 RIVALS.RANGE_INVALID |
| TC-RIVALS-03-EX02 | Ngoại lệ | Không có tỉ lệ nào | cột ước tính trống, lý do no_ratio |

### UC-RIVALS-04 · Xuất Excel hoặc in PDF

Điều kiện trước: Đã có số liệu trong khoảng ngày

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-04-MAIN | Luồng chính | Người dùng chọn khoảng ngày (tối đa 93) → Hệ thống sinh tệp bốn trang (GET /api/v1/rivals/export) → Trình duyệt tải tệp rivals-YYYYMMDD-YYYYMMDD.xlsx | Có tệp .xlsx; nhật ký ghi lượt xuất và số ngày |
| TC-RIVALS-04-AF01 | Luồng phụ | Cần PDF | mở trang in và dùng Lưu thành PDF của trình duyệt (chưa có, R5) |
| TC-RIVALS-04-EX01 | Ngoại lệ | Khoảng ngày quá 93 ngày | 422 RIVALS.RANGE_INVALID |

### UC-RIVALS-05 · Quản lý yếu tố và ngày lễ Nhật

Điều kiện trước: Người dùng có quyền rivals.write

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-05-MAIN | Luồng chính | Người dùng sinh ngày lễ Nhật cho một năm (POST /api/v1/rivals/factors/generate) → Người dùng thêm khuyến mãi của một quán đối thủ (POST /api/v1/rivals/factors) kèm khoảng ngày → Hệ thống gắn yếu tố vào các kỳ của quán đó trong phân tích | Có yếu tố trong khoảng ngày; nhật ký ghi từng thao tác |
| TC-RIVALS-05-AF01 | Luồng phụ | Sinh lại năm đã sinh | không tạo trùng, trả số dòng mới là 0 |
| TC-RIVALS-05-AF02 | Luồng phụ | Một ngày lễ không áp dụng | xoá; dòng bị ẩn và không hiện lại khi sinh lại |
| TC-RIVALS-05-AF03 | Luồng phụ | Sửa tên hay khoảng ngày | PUT /api/v1/rivals/factors/{id} |
| TC-RIVALS-05-EX01 | Ngoại lệ | Năm ngoài 2016–2099 | 422 RIVALS.YEAR_UNSUPPORTED |
| TC-RIVALS-05-EX02 | Ngoại lệ | Ngày kết thúc trước ngày bắt đầu hay khoảng quá 366 ngày | 422 VALIDATION.INVALID_FIELD |
| TC-RIVALS-05-EX03 | Ngoại lệ | Đã đủ 3000 yếu tố | 409 RIVALS.FACTOR_LIMIT |
| TC-RIVALS-05-EX04 | Ngoại lệ | Một ngày đã có 30 yếu tố chồng nhau | 409 RIVALS.FACTOR_OVERLAP_LIMIT |

### UC-RIVALS-06 · Lấy và sửa thời tiết

Điều kiện trước: Đã đặt vị trí (UC-RIVALS-01) nếu dùng nguồn tự động

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-06-MAIN | Luồng chính | Người quản lý làm mới thời tiết cho khoảng ngày (POST /api/v1/rivals/weather/refresh) → Hệ thống lấy số liệu đã qua từ Open-Meteo và ghi, bỏ qua ngày nhập tay → Người dùng sửa tay một ngày khác thực tế (PUT /api/v1/rivals/weather/{day}) | Có thời tiết từng ngày; dòng nhập tay giữ nguyên |
| TC-RIVALS-06-AF01 | Luồng phụ | Nguồn tắt | nhập tay từng ngày |
| TC-RIVALS-06-AF02 | Luồng phụ | Số liệu vài ngày gần đây là tạm | lần làm mới sau ghi lại |
| TC-RIVALS-06-EX01 | Ngoại lệ | Chưa đặt vị trí | 409 RIVALS.PLACE_REQUIRED |
| TC-RIVALS-06-EX02 | Ngoại lệ | Nguồn chưa bật | 409 RIVALS.WEATHER_DISABLED |
| TC-RIVALS-06-EX03 | Ngoại lệ | Làm mới trong 30 giây | 429 RIVALS.REFRESH_TOO_SOON |
| TC-RIVALS-06-EX04 | Ngoại lệ | Nguồn lỗi | 503 WEATHER.UNAVAILABLE, số liệu cũ giữ nguyên |
| TC-RIVALS-06-EX05 | Ngoại lệ | Vị trí bị đổi trong lúc lấy | 409 RIVALS.LOCATION_CHANGED, không ghi |
| TC-RIVALS-06-EX06 | Ngoại lệ | Lấy tới ngày sau hôm nay theo giờ của vị trí | 422 RIVALS.RANGE_INVALID |
| TC-RIVALS-06-EX07 | Ngoại lệ | Tìm địa điểm quá 20 lần trong 10 phút | 429 RIVALS.PLACES_TOO_MANY |

### UC-RIVALS-07 · Phân tích vì sao số đá lên xuống

Điều kiện trước: Có ít nhất 8 tuần số liệu trước khoảng phân tích để có mức thường

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-07-MAIN | Luồng chính | Người dùng chọn khoảng ngày (tối đa 366) và có thể chọn một quán → Hệ thống trả ảnh hưởng của từng nhãn, giải thích các kỳ lệch nhiều nhất, thị phần (GET /api/v1/rivals/analysis) → Người dùng so phần riêng của quán với độ lệch chung của thị trường | Không thay đổi dữ liệu |
| TC-RIVALS-07-AF01 | Luồng phụ | Chưa đủ 3 kỳ mỗi nhóm | ảnh hưởng để trống kèm số kỳ |
| TC-RIVALS-07-AF02 | Luồng phụ | Chọn một quán | trả mọi kỳ của quán đó thay vì 50 kỳ lệch nhiều nhất |
| TC-RIVALS-07-EX01 | Ngoại lệ | Quán không có | 404 RIVALS.SHOP_NOT_FOUND |
| TC-RIVALS-07-EX02 | Ngoại lệ | Khoảng quá 366 ngày | 422 RIVALS.RANGE_INVALID |

### UC-RIVALS-08 · Thôi theo dõi một quán

Điều kiện trước: Quán chưa lưu trữ

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-RIVALS-08-MAIN | Luồng chính | Người dùng lưu trữ quán (PATCH /api/v1/rivals/shops/{id} với archived=true) → Hệ thống ẩn quán khỏi danh sách mặc định | Quán lưu trữ, không nhận số liệu mới; số liệu cũ vẫn trong phân tích các tuần trước |
| TC-RIVALS-08-AF01 | Luồng phụ | Quán mở lại | khôi phục (archived=false) |
| TC-RIVALS-08-EX01 | Ngoại lệ | Khôi phục khi đã đủ 100 quán | 409 RIVALS.SHOP_LIMIT |
| TC-RIVALS-08-EX02 | Ngoại lệ | Bỏ đánh dấu quán mình khi còn số khách thật | 409 RIVALS.SHOP_HAS_CUSTOMERS |
