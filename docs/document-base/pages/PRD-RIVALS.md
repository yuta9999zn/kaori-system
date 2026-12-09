---
code: PRD-RIVALS
title: "Yêu cầu sản phẩm: Phân tích đối thủ"
doc_type: prd
version: 0.2.0
status: in_review
updated: 2026-12-08
source: docs/source/templates/prd.md + docs/source/data/modules/RIVALS.json
hash: sha256:3405f43f5493cbd2eb8d5d44509271f7b6eeedc7f521551c73cf1545a6f482c9
---

# Yêu cầu sản phẩm: Phân tích đối thủ

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích đối thủ (RIVALS) |
| Tài liệu liên quan | [FDD-RIVALS](FDD-RIVALS.md) · [SRD-RIVALS](SRD-RIVALS.md) · [RTM](RTM.md) |

## 1. Mô tả

Theo dõi các quán đối thủ qua số túi đá mỗi ngày: ước tính số khách, xem bảng, xuất Excel, và phân tích ảnh hưởng của thời tiết, ngày lễ Nhật, khuyến mãi lên số đá.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-RIVALS-001 | **Danh sách và thêm quán theo dõi** | Hệ thống phải cho MANAGER, OPERATOR thêm quán (tên duy nhất trong pháp nhân, không phân biệt hoa thường, không có ký tự điều khiển hay ký tự đổi chiều chữ) và trả danh sách quán phân trang theo con trỏ: mặc định quán đang theo dõi, hoặc chỉ quán đã lưu trữ khi người dùng yêu cầu; tối đa 100 quán đang theo dõi và 500 quán kể cả đã lưu trữ. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-002 | **Lưu trữ và khôi phục quán** | Hệ thống phải cho lưu trữ một quán thay vì xoá, giữ nguyên số liệu cũ trong phân tích, và cho khôi phục khi chưa vượt 100 quán đang theo dõi. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-003 | **Quán mình, hệ số, cách nhận đá** | Hệ thống phải lưu cho mỗi quán: có phải quán mình, hệ số túi (0,0001–100, mặc định 1) và cách nhận đá (hằng ngày hoặc theo đợt, mặc định theo đợt); chỉ MANAGER đổi được quán mình và hệ số, người nhập số liệu đổi được cách nhận đá. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-004 | **Ghi số liệu một ngày** | Hệ thống phải cho ghi trong một request số túi (0–100 000) của 1–100 quán cho một ngày từ 2000-01-01 tới hôm nay, kèm số khách thật cho quán mình và ghi chú; ghi lại cùng ngày thì thay dòng cũ. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-005 | **Xoá số liệu một ngày** | Hệ thống phải cho xoá số liệu của một quán trong một ngày và trả 404 khi ngày đó chưa ghi. | Should | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-006 | **Bảng theo ngày và theo tuần** | Hệ thống phải trả bảng tối đa 93 ngày: mỗi ngày số túi từng quán, thời tiết, nhãn thời tiết, yếu tố; mỗi tuần tổng túi, số ngày đã ghi, tuần trọn hay chưa, và với tuần trọn: khách ước tính và thị phần. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-007 | **Ước tính số khách** | Hệ thống phải ước tính số khách bằng túi × hệ số quán × tỉ lệ đang dùng, kèm khoảng thấp–cao khi có; theo ngày chỉ cho quán nhận đá hằng ngày, theo tuần cho mọi quán nhưng chỉ tuần trọn. | Must | Một phần | `backend/modules/rivals/src/calc.rs` |
| FR-RIVALS-008 | **Hai cách tính tỉ lệ** | Hệ thống phải cho MANAGER chọn tỉ lệ hiệu chỉnh từ số khách thật của quán mình hoặc tỉ lệ tự đặt, và khi dùng cách khác cách đã chọn phải trả lý do (`calibration_insufficient`, `no_ratio`). | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-009 | **Xuất Excel** | Hệ thống phải xuất tệp .xlsx tối đa 93 ngày gồm bốn trang (Theo ngày, Theo tuần, Phân tích, Ghi chú), mọi ô chữ là chuỗi chứ không phải công thức, và ghi nhật ký lượt xuất. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-010 | **In PDF** | Hệ thống phải có trang in của bảng và phân tích để người dùng lưu thành PDF bằng trình duyệt. | Should | Chưa có | `docs/source/pages/architecture/PLAN-RIVALS.md` |
| FR-RIVALS-011 | **Quản lý yếu tố** | Hệ thống phải cho thêm, thay, xoá yếu tố có khoảng ngày trong 2000-01-01..2100-12-31 (lễ Nhật, kỳ nghỉ của người Nhật, lễ Việt Nam, khuyến mãi, sự kiện, khác), áp cho một quán hoặc mọi quán, tối đa 3000 yếu tố mỗi pháp nhân và 30 yếu tố chồng lên một ngày. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-012 | **Sinh ngày lễ Nhật** | Hệ thống phải sinh ngày lễ Nhật và hai kỳ nghỉ Obon, năm mới cho một năm 2016–2099; sinh lại không tạo trùng và không làm hiện lại dòng người dùng đã xoá. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-013 | **Thời tiết tự động** | Hệ thống phải lấy nhiệt độ, lượng mưa từng ngày đã qua (tới hôm nay theo giờ của vị trí) từ Open-Meteo cho vị trí của pháp nhân khi người vận hành bật nguồn, chạy ngoài giao dịch, không ghi đè dòng nhập tay và mỗi pháp nhân tối đa một lần mỗi 30 giây. | Should | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-014 | **Thời tiết nhập tay** | Hệ thống phải cho nhập tay hoặc xoá thời tiết một ngày, kể cả khi nguồn tự động tắt. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-015 | **Đặt vị trí lấy thời tiết** | Hệ thống phải cho MANAGER tìm toạ độ theo tên thành phố (tối đa 20 lần mỗi 10 phút, mỗi lần có nhật ký) và lưu vị trí có múi giờ IANA thật; đổi vị trí thì xoá thời tiết đã lấy cho vị trí cũ, giữ dòng nhập tay. | Should | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-016 | **Ảnh hưởng của từng yếu tố** | Hệ thống phải tính ảnh hưởng của mỗi nhãn thời tiết và mỗi loại yếu tố lên số túi so với mức thường, tách kỳ theo ngày và theo tuần, và chỉ báo con số khi mỗi nhóm có ít nhất 3 kỳ. | Must | Một phần | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-017 | **Giải thích từng kỳ** | Hệ thống phải đặt cạnh nhau độ lệch của quán, độ lệch chung của các quán khác và các nhãn của kỳ, không gắn nhãn nguyên nhân. | Must | Một phần | `backend/modules/rivals/src/report.rs` |
| FR-RIVALS-018 | **Thị phần ước tính** | Hệ thống phải tính thị phần theo tuần trên các quán có tuần trọn, kể cả khi chưa có tỉ lệ khách trên túi. | Should | Một phần | `backend/modules/rivals/src/calc.rs` |
| FR-RIVALS-019 | **Ghi nguồn thời tiết** | Hệ thống phải trả dòng ghi nguồn của dữ liệu thời tiết (CC BY 4.0) cùng bảng, phân tích, cài đặt và trong tệp xuất. | Must | Một phần | `backend/crates/kaori-infra/src/weather.rs` |
| FR-RIVALS-020 | **Cách ly pháp nhân** | Hệ thống phải chỉ cho thấy và sửa dữ liệu của pháp nhân đang làm việc; mã quán, yếu tố của pháp nhân khác trả 404 như không tồn tại. | Must | Đã có | `backend/modules/rivals/tests/rivals.rs` |
| FR-RIVALS-021 | **Ba mức quyền** | Hệ thống phải phân quyền `rivals.read` (mọi vai), `rivals.write` (MANAGER, OPERATOR), `rivals.manage` (MANAGER). | Must | Đã có | `backend/modules/rivals/src/lib.rs` |
| FR-RIVALS-022 | **Nhật ký thao tác** | Hệ thống phải ghi một dòng nhật ký kiểm toán cho mỗi thao tác ghi, mỗi lượt xuất và mỗi lần gửi yêu cầu ra nguồn thời tiết, trong cùng giao dịch, không ghi tên quán, ghi chú, chữ đã tìm hay số liệu. | Must | Đã có | `backend/modules/rivals/src/routes.rs` |
| FR-RIVALS-023 | **Sinh lễ Việt Nam** | Hệ thống nên sinh tự động lễ Việt Nam theo lịch âm (Tết, Giỗ Tổ…). | Could | Chưa có | `docs/source/pages/architecture/PLAN-RIVALS.md` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-RIVALS-01 | Là **MANAGER**, tôi muốn Có danh sách quán mình và quán đối thủ, vị trí và cách tính tỉ lệ để bắt đầu ghi số liệu. | UC-RIVALS-01 |
| US-RIVALS-02 | Là **MANAGER, OPERATOR**, tôi muốn Ghi số túi đá của mọi quán trong ngày, và số khách thật của quán mình. | UC-RIVALS-02 |
| US-RIVALS-03 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Biết mỗi quán có khoảng bao nhiêu khách một ngày, một tuần. | UC-RIVALS-03 |
| US-RIVALS-04 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Có tệp gửi cho người khác hoặc lưu trữ. | UC-RIVALS-04 |
| US-RIVALS-05 | Là **MANAGER, OPERATOR**, tôi muốn Có lịch các yếu tố có thể làm số đá lên xuống. | UC-RIVALS-05 |
| US-RIVALS-06 | Là **MANAGER, OPERATOR**, tôi muốn Có thời tiết từng ngày để phân tích. | UC-RIVALS-06 |
| US-RIVALS-07 | Là **MANAGER, ANALYST**, tôi muốn Biết mưa, nóng, ngày lễ Nhật hay khuyến mãi làm số đá của đối thủ đổi bao nhiêu. | UC-RIVALS-07 |
| US-RIVALS-08 | Là **MANAGER, OPERATOR**, tôi muốn Bỏ quán đã đóng cửa khỏi bảng mà không mất số liệu cũ. | UC-RIVALS-08 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-RIVALS](TC-RIVALS.md) sinh từ chính các luồng này.

### UC-RIVALS-01 · Thiết lập theo dõi đối thủ

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Có danh sách quán mình và quán đối thủ, vị trí và cách tính tỉ lệ để bắt đầu ghi số liệu |
| Kích hoạt | Người quản lý mở module lần đầu |
| Điều kiện trước | Người quản lý đã đăng nhập ở pháp nhân Amusement RJ |
| Kết quả sau | Có quán mình, quán đối thủ, vị trí, cách tính tỉ lệ; nhật ký ghi từng thao tác |
| Yêu cầu | FR-RIVALS-001, FR-RIVALS-003, FR-RIVALS-008, FR-RIVALS-015 |
| Màn hình |  |

**Luồng chính**

1. Người quản lý thêm RJ và Mini, đánh dấu quán mình (POST /api/v1/rivals/shops)
2. Người quản lý thêm các quán đối thủ, chọn cách nhận đá của từng quán
3. Người quản lý tìm thành phố (GET /api/v1/rivals/places) và lưu vị trí (PATCH /api/v1/rivals/settings)
4. Người quản lý chọn cách tính tỉ lệ: hiệu chỉnh hoặc tự đặt

**Luồng phụ**

- AF-01: Nguồn thời tiết chưa bật → bỏ bước tìm thành phố; thời tiết nhập tay (UC-RIVALS-06)
- AF-02: Chưa biết tỉ lệ → chọn hiệu chỉnh; khi chưa đủ 4 tuần, hệ thống báo lý do

**Luồng ngoại lệ**

- EX-01: Trùng tên quán → 409 RIVALS.SHOP_NAME_TAKEN
- EX-02: Đã đủ 100 quán đang theo dõi, hay 500 quán kể cả đã lưu trữ → 409 RIVALS.SHOP_LIMIT
- EX-03: Chọn tỉ lệ tự đặt mà không nhập tỉ lệ → 422 VALIDATION.INVALID_FIELD

### UC-RIVALS-02 · Ghi số đá hằng ngày

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Ghi số túi đá của mọi quán trong ngày, và số khách thật của quán mình |
| Kích hoạt | Cuối ngày hoặc khi quan sát được việc giao đá |
| Điều kiện trước | Đã có quán (UC-RIVALS-01) |
| Kết quả sau | Mỗi quán có một dòng cho ngày đó; nhật ký ghi ngày và số dòng |
| Yêu cầu | FR-RIVALS-004, FR-RIVALS-005 |
| Màn hình |  |

**Luồng chính**

1. Người dùng chọn ngày
2. Người dùng nhập số túi từng quán, số khách của quán mình
3. Hệ thống lưu mọi dòng trong một giao dịch (POST /api/v1/rivals/days/{day})

**Luồng phụ**

- AF-01: Quán không nhận đá hôm đó → ghi 0 túi (khác với không ghi)
- AF-02: Ghi nhầm → ghi lại cùng ngày (thay dòng cũ) hoặc xoá dòng (DELETE /api/v1/rivals/days/{day}/shops/{shop_id})

**Luồng ngoại lệ**

- EX-01: Số khách cho quán đối thủ → 422 RIVALS.CUSTOMERS_OWN_ONLY
- EX-02: Quán đã lưu trữ → 409 RIVALS.SHOP_ARCHIVED
- EX-03: Ngày sau hôm nay → 422 RIVALS.DAY_OUT_OF_RANGE
- EX-04: Gửi lại cùng Idempotency-Key → nhận lại kết quả lần đầu

### UC-RIVALS-03 · Xem bảng số đá và khách ước tính

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Biết mỗi quán có khoảng bao nhiêu khách một ngày, một tuần |
| Kích hoạt | Người dùng mở bảng |
| Điều kiện trước | Đã có số liệu |
| Kết quả sau | Không thay đổi dữ liệu |
| Yêu cầu | FR-RIVALS-006, FR-RIVALS-007, FR-RIVALS-018, FR-RIVALS-019 |
| Màn hình |  |

**Luồng chính**

1. Người dùng chọn khoảng ngày (tối đa 93)
2. Hệ thống trả bảng theo ngày và theo tuần (GET /api/v1/rivals/board)
3. Người dùng đọc khách ước tính, khoảng thấp–cao và thị phần tuần

**Luồng phụ**

- AF-01: Quán nhận đá theo đợt → chỉ có ước tính theo tuần
- AF-02: Tuần chưa trọn → không có thị phần và không có số khách thật của tuần

**Luồng ngoại lệ**

- EX-01: Khoảng ngày ngược hoặc quá 93 ngày → 422 RIVALS.RANGE_INVALID
- EX-02: Không có tỉ lệ nào → cột ước tính trống, lý do no_ratio

### UC-RIVALS-04 · Xuất Excel hoặc in PDF

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Có tệp gửi cho người khác hoặc lưu trữ |
| Kích hoạt | Người dùng bấm xuất |
| Điều kiện trước | Đã có số liệu trong khoảng ngày |
| Kết quả sau | Có tệp .xlsx; nhật ký ghi lượt xuất và số ngày |
| Yêu cầu | FR-RIVALS-009, FR-RIVALS-010 |
| Màn hình |  |

**Luồng chính**

1. Người dùng chọn khoảng ngày (tối đa 93)
2. Hệ thống sinh tệp bốn trang (GET /api/v1/rivals/export)
3. Trình duyệt tải tệp rivals-YYYYMMDD-YYYYMMDD.xlsx

**Luồng phụ**

- AF-01: Cần PDF → mở trang in và dùng Lưu thành PDF của trình duyệt (chưa có, R5)

**Luồng ngoại lệ**

- EX-01: Khoảng ngày quá 93 ngày → 422 RIVALS.RANGE_INVALID

### UC-RIVALS-05 · Quản lý yếu tố và ngày lễ Nhật

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Có lịch các yếu tố có thể làm số đá lên xuống |
| Kích hoạt | Đầu năm, hoặc khi biết một đợt khuyến mãi, sự kiện |
| Điều kiện trước | Người dùng có quyền rivals.write |
| Kết quả sau | Có yếu tố trong khoảng ngày; nhật ký ghi từng thao tác |
| Yêu cầu | FR-RIVALS-011, FR-RIVALS-012 |
| Màn hình |  |

**Luồng chính**

1. Người dùng sinh ngày lễ Nhật cho một năm (POST /api/v1/rivals/factors/generate)
2. Người dùng thêm khuyến mãi của một quán đối thủ (POST /api/v1/rivals/factors) kèm khoảng ngày
3. Hệ thống gắn yếu tố vào các kỳ của quán đó trong phân tích

**Luồng phụ**

- AF-01: Sinh lại năm đã sinh → không tạo trùng, trả số dòng mới là 0
- AF-02: Một ngày lễ không áp dụng → xoá; dòng bị ẩn và không hiện lại khi sinh lại
- AF-03: Sửa tên hay khoảng ngày → PUT /api/v1/rivals/factors/{id}

**Luồng ngoại lệ**

- EX-01: Năm ngoài 2016–2099 → 422 RIVALS.YEAR_UNSUPPORTED
- EX-02: Ngày kết thúc trước ngày bắt đầu hay khoảng quá 366 ngày → 422 VALIDATION.INVALID_FIELD
- EX-03: Đã đủ 3000 yếu tố → 409 RIVALS.FACTOR_LIMIT
- EX-04: Một ngày đã có 30 yếu tố chồng nhau → 409 RIVALS.FACTOR_OVERLAP_LIMIT

### UC-RIVALS-06 · Lấy và sửa thời tiết

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Có thời tiết từng ngày để phân tích |
| Kích hoạt | Người dùng mở bảng có ngày chưa có thời tiết |
| Điều kiện trước | Đã đặt vị trí (UC-RIVALS-01) nếu dùng nguồn tự động |
| Kết quả sau | Có thời tiết từng ngày; dòng nhập tay giữ nguyên |
| Yêu cầu | FR-RIVALS-013, FR-RIVALS-014, FR-RIVALS-019 |
| Màn hình |  |

**Luồng chính**

1. Người quản lý làm mới thời tiết cho khoảng ngày (POST /api/v1/rivals/weather/refresh)
2. Hệ thống lấy số liệu đã qua từ Open-Meteo và ghi, bỏ qua ngày nhập tay
3. Người dùng sửa tay một ngày khác thực tế (PUT /api/v1/rivals/weather/{day})

**Luồng phụ**

- AF-01: Nguồn tắt → nhập tay từng ngày
- AF-02: Số liệu vài ngày gần đây là tạm → lần làm mới sau ghi lại

**Luồng ngoại lệ**

- EX-01: Chưa đặt vị trí → 409 RIVALS.PLACE_REQUIRED
- EX-02: Nguồn chưa bật → 409 RIVALS.WEATHER_DISABLED
- EX-03: Làm mới trong 30 giây → 429 RIVALS.REFRESH_TOO_SOON
- EX-04: Nguồn lỗi → 503 WEATHER.UNAVAILABLE, số liệu cũ giữ nguyên
- EX-05: Vị trí bị đổi trong lúc lấy → 409 RIVALS.LOCATION_CHANGED, không ghi
- EX-06: Lấy tới ngày sau hôm nay theo giờ của vị trí → 422 RIVALS.RANGE_INVALID
- EX-07: Tìm địa điểm quá 20 lần trong 10 phút → 429 RIVALS.PLACES_TOO_MANY

### UC-RIVALS-07 · Phân tích vì sao số đá lên xuống

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Biết mưa, nóng, ngày lễ Nhật hay khuyến mãi làm số đá của đối thủ đổi bao nhiêu |
| Kích hoạt | Người dùng mở phân tích |
| Điều kiện trước | Có ít nhất 8 tuần số liệu trước khoảng phân tích để có mức thường |
| Kết quả sau | Không thay đổi dữ liệu |
| Yêu cầu | FR-RIVALS-016, FR-RIVALS-017, FR-RIVALS-018 |
| Màn hình |  |

**Luồng chính**

1. Người dùng chọn khoảng ngày (tối đa 366) và có thể chọn một quán
2. Hệ thống trả ảnh hưởng của từng nhãn, giải thích các kỳ lệch nhiều nhất, thị phần (GET /api/v1/rivals/analysis)
3. Người dùng so phần riêng của quán với độ lệch chung của thị trường

**Luồng phụ**

- AF-01: Chưa đủ 3 kỳ mỗi nhóm → ảnh hưởng để trống kèm số kỳ
- AF-02: Chọn một quán → trả mọi kỳ của quán đó thay vì 50 kỳ lệch nhiều nhất

**Luồng ngoại lệ**

- EX-01: Quán không có → 404 RIVALS.SHOP_NOT_FOUND
- EX-02: Khoảng quá 366 ngày → 422 RIVALS.RANGE_INVALID

### UC-RIVALS-08 · Thôi theo dõi một quán

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Bỏ quán đã đóng cửa khỏi bảng mà không mất số liệu cũ |
| Kích hoạt | Một quán đối thủ đóng cửa hay không còn đáng theo dõi |
| Điều kiện trước | Quán chưa lưu trữ |
| Kết quả sau | Quán lưu trữ, không nhận số liệu mới; số liệu cũ vẫn trong phân tích các tuần trước |
| Yêu cầu | FR-RIVALS-002 |
| Màn hình |  |

**Luồng chính**

1. Người dùng lưu trữ quán (PATCH /api/v1/rivals/shops/{id} với archived=true)
2. Hệ thống ẩn quán khỏi danh sách mặc định

**Luồng phụ**

- AF-01: Quán mở lại → khôi phục (archived=false)

**Luồng ngoại lệ**

- EX-01: Khôi phục khi đã đủ 100 quán → 409 RIVALS.SHOP_LIMIT
- EX-02: Bỏ đánh dấu quán mình khi còn số khách thật → 409 RIVALS.SHOP_HAS_CUSTOMERS

## 5. Màn hình

_Chưa có dữ liệu._
Đặc tả từng màn hình: [SRD-RIVALS](SRD-RIVALS.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-RIVALS-001 | Danh sách và thêm quán theo dõi | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-002 | Lưu trữ và khôi phục quán | Một phần | UC-RIVALS-08 | — | 4 |
| FR-RIVALS-003 | Quán mình, hệ số, cách nhận đá | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-004 | Ghi số liệu một ngày | Một phần | UC-RIVALS-02 | — | 7 |
| FR-RIVALS-005 | Xoá số liệu một ngày | Một phần | UC-RIVALS-02 | — | 7 |
| FR-RIVALS-006 | Bảng theo ngày và theo tuần | Một phần | UC-RIVALS-03 | — | 5 |
| FR-RIVALS-007 | Ước tính số khách | Một phần | UC-RIVALS-03 | — | 5 |
| FR-RIVALS-008 | Hai cách tính tỉ lệ | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-009 | Xuất Excel | Một phần | UC-RIVALS-04 | — | 3 |
| FR-RIVALS-010 | In PDF | Chưa có | UC-RIVALS-04 | — | 3 |
| FR-RIVALS-011 | Quản lý yếu tố | Một phần | UC-RIVALS-05 | — | 8 |
| FR-RIVALS-012 | Sinh ngày lễ Nhật | Một phần | UC-RIVALS-05 | — | 8 |
| FR-RIVALS-013 | Thời tiết tự động | Một phần | UC-RIVALS-06 | — | 10 |
| FR-RIVALS-014 | Thời tiết nhập tay | Một phần | UC-RIVALS-06 | — | 10 |
| FR-RIVALS-015 | Đặt vị trí lấy thời tiết | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-016 | Ảnh hưởng của từng yếu tố | Một phần | UC-RIVALS-07 | — | 5 |
| FR-RIVALS-017 | Giải thích từng kỳ | Một phần | UC-RIVALS-07 | — | 5 |
| FR-RIVALS-018 | Thị phần ước tính | Một phần | UC-RIVALS-03, UC-RIVALS-07 | — | 10 |
| FR-RIVALS-019 | Ghi nguồn thời tiết | Một phần | UC-RIVALS-03, UC-RIVALS-06 | — | 15 |
| FR-RIVALS-020 | Cách ly pháp nhân | Đã có | **chưa có use case** | — | — |
| FR-RIVALS-021 | Ba mức quyền | Đã có | **chưa có use case** | — | — |
| FR-RIVALS-022 | Nhật ký thao tác | Đã có | **chưa có use case** | — | — |
| FR-RIVALS-023 | Sinh lễ Việt Nam | Chưa có | **chưa có use case** | — | — |
