---
code: PLAN-RIVALS
title: "Kế hoạch module rivals: phân tích đối thủ qua số túi đá"
doc_type: plan
section: 3
order: 9
---
> Khách đầu tiên của nền Rust là **Amusement RJ**, công ty vận hành RJ BAR: quán bar kiểu Nhật ở Hà Nội, hai chi nhánh RJ và Mini, khách phần lớn là người Nhật (nghiệp vụ của quán ở repo RJ BAR, `D:\Chuyển đổi số JM\RJ\docs`). Ngày 08/12/2026 Product Owner yêu cầu làm trước **luồng kiểm soát đá**: hằng ngày ghi số túi đá mỗi quán đối thủ dùng, xem bảng và xuất tệp Excel hoặc PDF, ước tính mỗi quán có bao nhiêu khách một ngày, rồi phân tích vì sao số đá lên xuống (thời tiết, ngày lễ Nhật, đợt giảm giá…). Trang này là kế hoạch của module `rivals` dựng trên nền ([[page:BASE]] mục 10) và thứ tự làm cùng các bước còn lại của B6. Ghi theo CR-012.

## 1. Vì sao số túi đá nói được số khách

Quán bar dùng đá cho gần như mọi ly; đá được giao theo túi, nhìn thấy được từ bên ngoài. Số túi đá một quán nhận là chỉ số gián tiếp của số khách. Hai điều làm chỉ số này nhiễu, và kế hoạch xử lý cả hai:

1. **Tỉ lệ khách trên túi khác nhau giữa các quán** (cỡ túi, cách pha). Mỗi quán có một hệ số riêng, mặc định 1.
2. **Đá mua theo đợt, không đúng ngày dùng.** Sổ thu chi tháng 4/2026 của RJ ghi những ngày mua 13 túi, 19 túi, xen những ngày không mua. Vì vậy tỉ lệ được hiệu chỉnh theo **tuần**, không theo ngày, và bảng hiện cả tổng tuần bên cạnh số ngày.

## 2. Quyết định

| Mã | Quyết định | Trạng thái |
|---|---|---|
| D28 | Tỉ lệ "khách trên một túi đá" có **cả hai cách**: (a) **hiệu chỉnh** từ quán của mình (RJ, Mini được đánh dấu "quán mình"; người dùng ghi cả số túi lẫn số khách thật), (b) **tỉ lệ tự đặt**. Người quản lý chọn cách dùng. Chọn hiệu chỉnh mà chưa đủ dữ liệu thì dùng tỉ lệ tự đặt và **ghi rõ trên màn hình và trong tệp xuất** (không hạ cấp im lặng); không có cả hai thì cột ước tính để trống kèm lý do | Product Owner chọn ngày 08/12/2026 |
| D29 | Thời tiết lấy tự động từ **Open-Meteo**: máy chủ chỉ gửi toạ độ thành phố và khoảng ngày, không gửi dữ liệu nào của khách; người dùng sửa tay được từng ngày. Điều khoản của Open-Meteo: API miễn phí chỉ cho mục đích **phi thương mại**; dùng cho kinh doanh phải có gói trả phí (khoá API) hoặc tự chạy máy chủ Open-Meteo; dữ liệu theo giấy phép CC BY 4.0, phải ghi nguồn. Do đó: địa chỉ API và khoá API là cấu hình; nguồn thời tiết **mặc định tắt**; profile production từ chối bật khi thiếu khoá; màn phân tích và tệp xuất ghi nguồn | Product Owner chọn Open-Meteo ngày 08/12/2026; phần điều khoản em đề xuất |
| D30 | Tệp **Excel do backend sinh**. **PDF là trang in** của giao diện (trình duyệt "Lưu thành PDF"): giữ đúng chữ Việt và chữ Nhật mà không phải nhúng phông chữ vào máy chủ | Đề xuất |
| D31 | Ngày lễ Nhật **sinh bằng thuật toán thành dữ liệu** của doanh nghiệp, sửa và xoá được; không có danh sách ngày viết cứng ở nơi dùng. Kèm hai kỳ nghỉ dài người Nhật thường về nước: Obon (13–16/8) và nghỉ năm mới (29/12–3/1), loại "kỳ nghỉ của người Nhật". Lễ Việt Nam (Tết âm lịch, Giỗ Tổ…) bản này nhập tay; sinh tự động cần lịch âm, làm sau | Đề xuất |
| D32 | Thứ tự làm: module `rivals` (backend) → B6.3b cổng MFA → B6.3d cookie → B6.4 khung giao diện → B6.5 màn nền cùng màn của `rivals` → tạo doanh nghiệp Amusement RJ và nạp lịch sử → B6.3c, B6.3e, B6.3f, B6.6. Lý do: Product Owner muốn dùng luồng đá trước; giao diện phải có cổng MFA và cookie trước khi dựng khung, nếu không sẽ phải làm lại phần phiên | Đề xuất theo yêu cầu "làm luồng đối thủ trước" ngày 08/12/2026 |

Doanh nghiệp: workspace và pháp nhân **Amusement RJ**, hai chi nhánh **RJ** và **Mini**. Product Owner là người quản lý đầu tiên, nhận lời mời bằng email của mình. Chạy trước trên máy lập trình (`docker-compose.kaori.yml`); đó chưa phải production, nên dữ liệu thật nhập vào phải được sao lưu định kỳ (mục 9).

## 3. Mô hình dữ liệu

Năm bảng, đều theo mẫu RLS của module ([[page:BASE]] mục 10): có `enterprise_id`, chính sách so phạm vi pháp nhân cả khi đọc lẫn ghi, mã do ứng dụng sinh (UUIDv7, K-21). Tỉ lệ dùng `NUMERIC(8,4)`: tỉ lệ khách trên túi có thể lớn hơn 9,9999 nên không dùng `NUMERIC(5,4)` của K-9 (kiểu đó dành cho tỉ lệ phần trăm).

| Bảng | Một dòng là | Cột chính | Ràng buộc |
|---|---|---|---|
| `rivals_shops` | Một quán theo dõi | `name`, `is_own` (quán mình), `multiplier NUMERIC(8,4)` mặc định 1, `branch_id` (chi nhánh gần nhất, tuỳ chọn), `note`, `archived_at` | Tên duy nhất trong pháp nhân (không phân biệt hoa thường); tối đa 100 quán chưa lưu trữ mỗi pháp nhân |
| `rivals_daily` | Số liệu một quán trong một ngày | `shop_id`, `day`, `bags` (≥ 0), `customers` (≥ 0, chỉ quán mình), `note`, `entered_by` | Duy nhất `(shop_id, day)`; `customers` khác rỗng chỉ khi quán là quán mình (kiểm ở ứng dụng, trong cùng giao dịch) |
| `rivals_factors` | Một yếu tố có khoảng ngày | `kind` ∈ {`jp_holiday`, `jp_break`, `vn_holiday`, `promotion`, `event`, `other`}, `name`, `start_day`, `end_day`, `shop_id` (rỗng = áp cho mọi quán), `origin` ∈ {`generated`, `manual`}, `note` | `end_day ≥ start_day`, dài tối đa 366 ngày; dòng sinh tự động duy nhất theo `(kind, start_day, name)` |
| `rivals_weather` | Thời tiết một ngày ở vị trí của pháp nhân | `day`, `temp_max`, `temp_min`, `precip_mm` (`NUMERIC(6,2)`), `weather_code`, `origin` ∈ {`open_meteo`, `manual`}, `provisional` (số liệu gần đây, sẽ lấy lại), `fetched_at` | Duy nhất `(enterprise_id, day)`; lấy lại không ghi đè dòng `manual` |
| `rivals_settings` | Cài đặt của pháp nhân | `ratio_mode` ∈ {`calibrated`, `manual`}, `manual_ratio NUMERIC(8,4)`, `place_name`, `latitude`, `longitude`, `timezone` | Một dòng mỗi pháp nhân; đổi vị trí thì xoá các dòng thời tiết `open_meteo` cũ (dòng `manual` giữ lại) |

## 4. API

Quyền: `rivals.read` (MANAGER, OPERATOR, ANALYST, VIEWER), `rivals.write` (MANAGER, OPERATOR: nhập số liệu, quán, yếu tố, thời tiết), `rivals.manage` (MANAGER: cài đặt tỉ lệ và vị trí). Mọi POST cần `Idempotency-Key` (K-13); mọi việc ghi có một dòng nhật ký (K-6).

| Route | Quyền | Việc |
|---|---|---|
| `GET /rivals/shops` | read | Danh sách quán, kể cả đã lưu trữ khi `?archived=true` |
| `POST /rivals/shops` | write | Thêm quán |
| `PATCH /rivals/shops/{id}` | write | Sửa tên, quán mình, hệ số, ghi chú; lưu trữ hoặc khôi phục |
| `GET /rivals/board?from&to` | read | Bảng theo ngày: mỗi ngày số túi, số khách ước tính của từng quán, thời tiết, yếu tố; tổng tuần. Tối đa 93 ngày |
| `POST /rivals/days/{day}` | write | Ghi số liệu một ngày cho nhiều quán (thêm hoặc sửa từng quán có trong thân request) |
| `DELETE /rivals/days/{day}/shops/{shop}` | write | Xoá số liệu một quán trong một ngày |
| `GET /rivals/factors?from&to` | read | Yếu tố giao với khoảng ngày |
| `POST /rivals/factors` · `PATCH`, `DELETE /rivals/factors/{id}` | write | Thêm, sửa, xoá yếu tố |
| `POST /rivals/factors/generate` | write | Sinh ngày lễ Nhật và kỳ nghỉ của người Nhật cho một năm (2016–2099); bỏ qua dòng đã có |
| `GET /rivals/settings` · `PATCH /rivals/settings` | read · manage | Xem, đổi cài đặt |
| `GET /rivals/places?q=` | manage | Tìm toạ độ theo tên thành phố (Open-Meteo Geocoding) |
| `POST /rivals/weather/refresh` | write | Lấy thời tiết cho một khoảng ngày (tối đa 366) |
| `PATCH /rivals/weather/{day}` | write | Sửa tay thời tiết một ngày |
| `GET /rivals/calibration` | read | Tỉ lệ hiệu chỉnh (trung vị, khoảng, số tuần), tỉ lệ tự đặt, tỉ lệ đang dùng và lý do |
| `GET /rivals/analysis?from&to` | read | Ảnh hưởng của từng yếu tố, giải thích từng ngày, thị phần ước tính theo tuần. Tối đa 366 ngày |
| `GET /rivals/export?from&to` | read | Tệp `.xlsx` ba trang: Số đá và khách ước tính, Phân tích, Yếu tố. Tối đa 366 ngày; ghi nhật ký việc xuất |

## 5. Công thức

Mọi ngưỡng là hằng số có tên, đặt một chỗ trong mã và ghi ở đây. Chúng không phải tuỳ chọn của người dùng, vì người dùng không có lý do muốn một câu trả lời khác.

| Mã | Quy tắc |
|---|---|
| RULE-RIVALS-01 | **Tỉ lệ hiệu chỉnh.** Lấy 12 tuần ISO gần nhất. Mỗi quán mình, mỗi tuần có ít nhất 5 ngày ghi số khách và tổng túi lớn hơn 0 là một mẫu: tỉ lệ tuần = tổng khách / tổng túi. Cần ít nhất 4 mẫu. Tỉ lệ = trung vị các mẫu; khoảng = nhỏ nhất–lớn nhất khi dưới 8 mẫu, phân vị 25–75 khi từ 8 mẫu |
| RULE-RIVALS-02 | **Tỉ lệ đang dùng.** `calibrated` và đủ mẫu → tỉ lệ hiệu chỉnh, kèm khoảng. `calibrated` mà thiếu mẫu → tỉ lệ tự đặt nếu có, lý do `calibration_insufficient`. `manual` → tỉ lệ tự đặt. Không có tỉ lệ nào → không ước tính, lý do `no_ratio` |
| RULE-RIVALS-03 | **Khách ước tính** một quán một ngày = túi × tỉ lệ đang dùng × hệ số quán, làm tròn tới số nguyên; khi dùng tỉ lệ hiệu chỉnh có thêm khoảng thấp–cao. Quán mình hiện cả số khách thật |
| RULE-RIVALS-04 | **Mức thường** của một quán một ngày = trung vị số túi của cùng quán, cùng thứ trong tuần, trong 8 tuần trước đó; cần ít nhất 3 ngày có số liệu. Độ lệch = (túi − mức thường) / mức thường, khi mức thường lớn hơn 0 |
| RULE-RIVALS-05 | **Nhãn thời tiết** của ngày: mưa khi lượng mưa ≥ 1 mm, mưa to khi ≥ 20 mm, nóng khi nhiệt độ cao nhất ≥ 35 °C, lạnh khi nhiệt độ cao nhất ≤ 15 °C |
| RULE-RIVALS-06 | **Ảnh hưởng của một yếu tố** (mỗi nhãn thời tiết, mỗi loại yếu tố; khuyến mãi tính riêng cho quán có khuyến mãi) = trung vị độ lệch các ngày có yếu tố trừ trung vị độ lệch các ngày không có yếu tố nào. Chỉ báo con số khi mỗi nhóm có ít nhất 3 ngày; ít hơn thì báo "chưa đủ dữ liệu" kèm số ngày. Một ngày có nhiều yếu tố được tính cho từng yếu tố; màn hình ghi rõ điều này |
| RULE-RIVALS-07 | **Giải thích một ngày** = độ lệch của quán, độ lệch chung của thị trường (trung vị độ lệch các quán có mức thường hôm đó), phần riêng của quán (hiệu hai số trên), và các yếu tố của ngày. Không gắn nhãn nguyên nhân: hệ thống chỉ đặt cạnh nhau những gì đo được |
| RULE-RIVALS-08 | **Thị phần ước tính** theo tuần = khách ước tính của quán / tổng khách ước tính các quán có số liệu trong tuần |
| RULE-RIVALS-09 | **Ngày lễ Nhật** theo luật hiện hành: ngày cố định, "Thứ Hai hạnh phúc", xuân phân và thu phân theo công thức (đúng 1980–2099), ngày nghỉ bù khi lễ rơi vào Chủ nhật, ngày nghỉ quốc dân khi một ngày thường nằm giữa hai ngày lễ; các ngoại lệ 2019 (lên ngôi), 2020 và 2021 (Olympic Tokyo) |

Tham chiếu phương pháp: mức thường theo cùng thứ trong tuần và so sánh trung vị là cách dựng mốc đơn giản trước, đúng nguyên tắc "dumb baseline first" (tenet 1). Không dùng LLM ở bản này.

## 6. Bất biến và bảo mật

| Điểm | Cách giữ |
|---|---|
| Cách ly tenant (K-1, K-12) | Bảng theo mẫu RLS; handler chỉ mở `TenantTx`; không nhận `enterprise_id` từ thân hay query. Mã quán, mã yếu tố của pháp nhân khác trả 404 (VC-01) |
| Chống gửi trùng, kiểm toán (K-13, K-6) | Lớp của nền. Khoá `details` của module: `fields`, `day`, `count`, `year`, `range_days`; không ghi tên quán, ghi chú hay số liệu vào nhật ký |
| Gọi ra ngoài (Open-Meteo) | Địa chỉ chỉ lấy từ cấu hình, không bao giờ từ request (chặn SSRF). Chỉ gửi toạ độ, khoảng ngày, tên thành phố người quản lý gõ. Thời hạn 10 giây, thân trả về tối đa 2 MiB, thử lại không quá một lần. Lỗi phía ngoài → `RIVALS.WEATHER_UNAVAILABLE` (503), không làm hỏng việc khác. Khoá API đọc qua `SecretStore` (K-18); log không ghi URL có khoá |
| Cổng hạ tầng | `WeatherSource` là cổng của module, mô tả điều nghiệp vụ cần (thời tiết theo ngày cho một toạ độ; tìm toạ độ theo tên), có bộ nối Open-Meteo và bộ nối trong bộ nhớ cho kiểm thử ([[page:ARCH]] mục 2). Nền thêm cách giao dịch vụ đã cấu hình cho module lúc khởi động (`ModuleState::with_service`) |
| Tệp Excel | Mọi ô chữ ghi bằng hàm ghi chuỗi, không bao giờ là công thức: tên quán bắt đầu bằng `=`, `+`, `-`, `@` vẫn là chữ (chống chèn công thức) |
| Giới hạn tài nguyên | Bảng 93 ngày; phân tích, xuất, lấy thời tiết 366 ngày; 100 quán; ghi một ngày tối đa 100 quán mỗi request |
| Log (K-19) | Log của module qua `tracing` có `tenant_id` của lớp cửa vào; không ghi tên quán hay ghi chú |

## 7. Mã lỗi mới

| Mã | HTTP |
|---|---|
| `RIVALS.SHOP_NOT_FOUND` | 404 |
| `RIVALS.FACTOR_NOT_FOUND` | 404 |
| `RIVALS.SHOP_NAME_TAKEN` | 409 |
| `RIVALS.SHOP_LIMIT` | 409 |
| `RIVALS.SHOP_ARCHIVED` | 409 |
| `RIVALS.CUSTOMERS_OWN_ONLY` | 422 |
| `RIVALS.RANGE_INVALID` | 422 |
| `RIVALS.YEAR_UNSUPPORTED` | 422 |
| `RIVALS.WEATHER_DISABLED` | 409 |
| `RIVALS.LOCATION_MISSING` | 409 |
| `RIVALS.WEATHER_UNAVAILABLE` | 503 |

## 8. Kiểm thử

| Nhóm | Ca |
|---|---|
| Đơn vị | Lịch lễ Nhật 2019, 2020, 2021, 2024, 2025, 2026 so với danh sách chính thức (kể cả nghỉ bù, ngày nghỉ quốc dân 22/9/2026); hiệu chỉnh tỉ lệ (đủ, thiếu mẫu, khoảng); mức thường; ảnh hưởng yếu tố; tỉ lệ đang dùng và lý do |
| Postgres | Testkit N3 (bảng, route, mã nguồn); chéo tenant 404; `customers` của quán đối thủ bị từ chối; giới hạn 100 quán; dòng thời tiết `manual` không bị ghi đè; đổi vị trí xoá thời tiết cũ |
| Hợp đồng | Mọi phản hồi khớp đặc tả, kể cả tệp `.xlsx` |
| Tệp xuất | Đọc lại tệp sinh ra, kiểm ba trang và ô có tên quán bắt đầu bằng `=` là chữ |
| Thời tiết | Bộ nối trong bộ nhớ; bộ nối Open-Meteo kiểm phân tích JSON từ mẫu ghi sẵn, không gọi mạng trong CI |
| Đột biến | Bỏ kiểm `is_own`, bỏ lọc `manual`, bỏ ngưỡng mẫu: mỗi đột biến phải làm kiểm thử đỏ |

## 9. Đưa Amusement RJ vào dùng

1. Dựng stack bằng `docker-compose.kaori.yml`, chạy `bootstrap-admin` cho nhân viên Kaori đầu tiên.
2. Tạo workspace, pháp nhân Amusement RJ, chi nhánh RJ và Mini; mời người quản lý đầu tiên.
3. Product Owner nhận lời mời trên giao diện (sau B6.5): đặt mật khẩu, đồng ý chính sách, bật MFA.
4. Thêm RJ và Mini là quán mình, thêm các quán đối thủ; sinh lịch lễ Nhật các năm cần; đặt vị trí Hà Nội.
5. Nạp lịch sử của RJ từ sổ Excel của quán (số khách theo ngày, số túi đá theo ngày mua) bằng một lệnh chạy một lần qua API; số liệu thật không đưa vào repo.
6. Sao lưu: `pg_dump` cơ sở dữ liệu của stack hằng ngày ra ổ ngoài; thử khôi phục một lần trước khi nhập số liệu hằng ngày.

Trước khi coi là production: chính sách đã qua luật sư, gói Open-Meteo trả phí (D29), môi trường có sao lưu được diễn tập (GAP-011), các bước B6.8.

## 10. Chia PR

| PR | Nội dung |
|---|---|
| R1 | Kế hoạch này, CR-012, khung tài liệu phân hệ RIVALS; module `rivals` backend đầy đủ mục 3–8; `ModuleState::with_service` ở nền |
| R2 | B6.3b theo [[page:PLAN-B63]] mục 4 |
| R3 | B6.3d theo [[page:PLAN-B63]] mục 6 |
| R4 | B6.4 khung giao diện, B6.5 màn nền dùng route có sẵn |
| R5 | Màn của `rivals`: bảng và nhập theo ngày, quán, yếu tố, phân tích, cài đặt, trang in PDF |

## 11. Rủi ro

| Rủi ro | Giảm |
|---|---|
| Tỉ lệ hiệu chỉnh sai vì quán mình ghi thiếu ngày mua đá | Mẫu tuần cần đủ 5 ngày có số khách; màn cài đặt hiện số tuần dùng được và khoảng; người dùng thấy khoảng rộng thì biết số liệu chưa đủ tin |
| Đá mua theo đợt làm số ngày của đối thủ nhiễu | Bảng có tổng tuần; phân tích dựa trên độ lệch so với mức thường cùng thứ, không dựa trên một ngày lẻ |
| Dùng API miễn phí của Open-Meteo cho mục đích thương mại | D29: mặc định tắt; production đòi khoá; tài liệu ghi rõ điều khoản |
| Nhiều yếu tố trùng một ngày làm ảnh hưởng bị tính chồng | RULE-RIVALS-06 báo rõ; chỉ báo số khi đủ ngày |
| Dữ liệu thật nằm trên máy lập trình | Mục 9 bước 6; chuyển sang máy chủ có sao lưu khi có môi trường |
