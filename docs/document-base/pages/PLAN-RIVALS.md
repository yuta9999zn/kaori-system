---
code: PLAN-RIVALS
title: "Kế hoạch module rivals: phân tích đối thủ qua số túi đá"
doc_type: plan
version: 0.4.0
status: in_review
updated: 2026-12-09
source: docs/source/pages/architecture/PLAN-RIVALS.md
hash: sha256:40aa76cd48222704b33e391681f0a0dda1d8ec0f83578a367c5e008146f4cdea
---

# Kế hoạch module rivals: phân tích đối thủ qua số túi đá

> Khách đầu tiên của nền Rust là **Amusement RJ**, công ty vận hành RJ BAR: quán bar kiểu Nhật ở Hà Nội, hai chi nhánh RJ và Mini, khách phần lớn là người Nhật (nghiệp vụ của quán ở repo RJ BAR, `D:\Chuyển đổi số JM\RJ\docs`). Ngày 08/12/2026 Product Owner yêu cầu làm trước **luồng kiểm soát đá**: hằng ngày ghi số túi đá mỗi quán đối thủ dùng, xem bảng và xuất tệp Excel hoặc PDF, ước tính mỗi quán có bao nhiêu khách một ngày, rồi phân tích vì sao số đá lên xuống (thời tiết, ngày lễ Nhật, đợt giảm giá…). Trang này là kế hoạch của module `rivals` dựng trên nền ([BASE](BASE.md) mục 10) và thứ tự làm cùng các bước còn lại của B6. Ghi theo CR-012. Backend của module (PR R1) đã viết; các mục dưới đây mô tả đúng điều mã đang làm.

## 1. Vì sao số túi đá nói được số khách

Quán bar dùng đá cho gần như mọi ly; đá được giao theo túi, nhìn thấy được từ bên ngoài. Số túi đá một quán nhận là chỉ số gián tiếp của số khách. Hai điều làm chỉ số này nhiễu, và module xử lý cả hai:

1. **Tỉ lệ khách trên túi khác nhau giữa các quán** (cỡ túi, cách pha). Mỗi quán có một hệ số riêng, mặc định 1.
2. **Đá mua theo đợt, không đúng ngày dùng.** Sổ thu chi tháng 4/2026 của RJ ghi những ngày mua 13 túi, 19 túi, xen những ngày không mua. Số túi của một ngày ở quán như vậy không nói gì về khách của ngày đó. Vì thế mỗi quán khai **cách nhận đá** (D33): quán nhận hằng ngày được ước tính và phân tích theo ngày; quán nhận theo đợt chỉ theo **tuần trọn** (đủ 7 ngày có ghi). Tỉ lệ khách trên túi luôn hiệu chỉnh theo tuần trọn (D34).

Quy ước dữ liệu: một dòng ghi 0 túi là "đã ghi, hôm đó không nhận đá"; không có dòng là "không biết". Một tuần ISO (Thứ Hai tới Chủ nhật) chỉ **trọn** khi có đủ 7 dòng.

## 2. Quyết định

| Mã | Quyết định | Trạng thái |
|---|---|---|
| D28 | Tỉ lệ "khách trên một túi đá" có **cả hai cách**: (a) **hiệu chỉnh** từ quán của mình (RJ, Mini được đánh dấu "quán mình"; người dùng ghi cả số túi lẫn số khách thật), (b) **tỉ lệ tự đặt**. Người quản lý chọn cách dùng. Chọn hiệu chỉnh mà chưa đủ dữ liệu thì dùng tỉ lệ tự đặt và **ghi rõ lý do trong phản hồi và trong tệp xuất** (không hạ cấp im lặng); không có cả hai thì không ước tính, kèm lý do | Product Owner chọn ngày 08/12/2026 |
| D29 | Thời tiết lấy tự động từ **Open-Meteo**: máy chủ chỉ gửi toạ độ, khoảng ngày và tên thành phố người quản lý gõ, không gửi dữ liệu nào của khách; người dùng sửa tay được từng ngày. Điều khoản của Open-Meteo: API miễn phí chỉ cho mục đích **phi thương mại**; dùng cho kinh doanh phải có gói trả phí (khoá API) hoặc tự chạy máy chủ Open-Meteo; dữ liệu theo giấy phép CC BY 4.0, phải ghi nguồn. Điều khoản theo mục đích dùng, không theo môi trường chạy, nên: nguồn **mặc định tắt**; bật thì **luôn cần khoá**, trừ khi người vận hành khai rõ `KAORI_WEATHER_NONCOMMERCIAL=true` (thử nghiệm không thương mại); production từ chối cờ đó; phản hồi và tệp xuất ghi nguồn | Product Owner chọn Open-Meteo ngày 08/12/2026; phần điều khoản đội sản phẩm đề xuất |
| D30 | Tệp **Excel do backend sinh**. **PDF là trang in** của giao diện (trình duyệt "Lưu thành PDF"): giữ đúng chữ Việt và chữ Nhật mà không phải nhúng phông chữ vào máy chủ | Đề xuất |
| D31 | Ngày lễ Nhật **sinh bằng thuật toán thành dữ liệu** của doanh nghiệp, sửa và xoá được; không có danh sách ngày viết cứng ở nơi dùng. Kèm hai kỳ nghỉ dài người Nhật thường về nước: Obon (13–16/8) và nghỉ năm mới (29/12–3/1), loại "kỳ nghỉ của người Nhật". Mỗi dòng sinh ra mang một **khoá quy tắc** (`rule_key`, ví dụ `jp:2026-05-06`, `jp_break:obon:2026`); xoá một dòng sinh ra chỉ **ẩn** nó, nên sinh lại không làm nó hiện lại; sửa một dòng giữ khoá. Lễ Việt Nam (Tết âm lịch, Giỗ Tổ…) bản này nhập tay; sinh tự động cần lịch âm, làm sau | Đề xuất |
| D32 | Thứ tự làm: module `rivals` (backend) → B6.3b cổng MFA → B6.3d cookie → B6.4 khung giao diện → B6.5 màn nền cùng màn của `rivals` → tạo doanh nghiệp Amusement RJ và nạp lịch sử → B6.3c, B6.3e, B6.3f, B6.6. Lý do: Product Owner muốn dùng luồng đá trước; giao diện phải có cổng MFA và cookie trước khi dựng khung, nếu không sẽ phải làm lại phần phiên | Đề xuất theo yêu cầu "làm luồng đối thủ trước" ngày 08/12/2026 |
| D33 | **Mỗi quán một cách nhận đá**: `daily` (nhận hằng ngày) hoặc `batch` (theo đợt), mặc định `batch` vì đó là trường hợp an toàn hơn (không suy ra khách theo ngày từ số túi theo ngày). Quán `batch` chỉ có ước tính, mức thường và phân tích theo tuần trọn | Product Owner chọn "mỗi quán một kiểu" ngày 08/12/2026 |
| D34 | Tỉ lệ hiệu chỉnh là **tỉ lệ gộp**: tổng khách chia tổng (túi × hệ số quán) của các tuần trọn, không phải trung vị các tỉ lệ tuần. Gộp làm tuần mua nhiều đá rồi dùng dần không kéo lệch kết quả. Hệ số của quán mình được chia ra, nên tỉ lệ là tỉ lệ chung và áp được cho quán khác qua hệ số của quán đó | Đề xuất sau lượt rà thống kê |
| D35 | Dịch vụ hạ tầng giao cho module **theo từng module và theo kiểu đã khai**: module khai kiểu dịch vụ mình cần (`Module::service_types`); tiến trình dựng bộ nối từ cấu hình có kiểu (`kaori_core::Config`) và bí mật rồi trao bộ nối, không bao giờ trao kho bí mật. Kiểu trao được phải là `ModuleService`, một trait niêm phong ở `kaori-module` chỉ cài cho bộ nối của từng cổng được phép, nên trao kho bí mật, `Db` đầy đủ hay quyền quản trị cho module là **lỗi biên dịch**. Dịch vụ module không khai thì không ráp được ứng dụng. Bộ quét mã nguồn (`check_source`) là lưới bắt lỗi vô ý ở CI, không phải ranh giới: mã module không nhắc tới kho bí mật, biến môi trường, kết nối mạng hay kết nối cơ sở dữ liệu tự mở; `Cargo.toml` không có crate gọi mạng, phụ thuộc đổi tên, lấy từ git hay theo đường dẫn ngoài crate nền; không có `build.rs` | Đề xuất; thay `ModuleState::with_service` của bản kế hoạch đầu |
| D36 | Quán **không xoá**, chỉ lưu trữ: số liệu cũ của quán vẫn nằm trong phân tích các tuần trước. Bản này **không gắn quán với chi nhánh** (`branch_id`): chưa có chỗ nào dùng | Đề xuất |
| D37 | Đánh dấu quán mình, đặt hệ số, vị trí, cách tính tỉ lệ, tìm toạ độ và lấy thời tiết từ nguồn là việc của **người quản lý** (`rivals.manage`): các thao tác này đổi tỉ lệ dùng cho mọi quán hoặc gọi ra ngoài. Cách nhận đá của một quán là điều người nhập số liệu quan sát được, nên chỉ cần `rivals.write`; lần đổi có ghi nhật ký | Đề xuất sau lượt rà bảo mật |

Doanh nghiệp: workspace và pháp nhân **Amusement RJ**, hai chi nhánh **RJ** và **Mini**. Product Owner là người quản lý đầu tiên, nhận lời mời bằng email của mình. Chạy trước trên máy lập trình (`docker-compose.kaori.yml`); đó chưa phải production, nên dữ liệu thật nhập vào phải được sao lưu định kỳ (mục 9).

## 3. Mô hình dữ liệu

Năm bảng, migration `20261208110300_rivals.sql`, đều theo mẫu RLS của module ([BASE](BASE.md) mục 10): có `enterprise_id`, chính sách so phạm vi pháp nhân cả khi đọc lẫn ghi, mã do ứng dụng sinh (UUIDv7, K-21). Khoá ngoại tới quán là **khoá ghép** `(enterprise_id, shop_id)`, nên một dòng không thể trỏ tới quán của pháp nhân khác kể cả khi mã quên lọc. Tỉ lệ dùng `NUMERIC(8,4)`: tỉ lệ khách trên túi có thể lớn hơn 9,9999 nên không dùng `NUMERIC(5,4)` của K-9 (kiểu đó dành cho tỉ lệ phần trăm). Vì cột làm tròn tới 4 chữ số thập phân, hệ số và tỉ lệ tự đặt nhận từ 0,0001 (nhỏ hơn thì thành 0 và vi phạm ràng buộc `> 0`).

| Bảng | Một dòng là | Cột chính | Ràng buộc |
|---|---|---|---|
| `rivals_shops` | Một quán theo dõi | `name`, `is_own` (quán mình), `multiplier NUMERIC(8,4)` mặc định 1, `delivery` ∈ {`daily`, `batch`} mặc định `batch`, `note`, `archived_at` | Tên duy nhất trong pháp nhân (không phân biệt hoa thường, bỏ khoảng trắng hai đầu; ứng dụng chuẩn hoá NFC trước khi ghi, từ chối ký tự điều khiển và ký tự đổi chiều chữ); hệ số 0,0001–100; tối đa 100 quán chưa lưu trữ và 500 quán kể cả đã lưu trữ mỗi pháp nhân (D36: quán không xoá) |
| `rivals_daily` | Số liệu một quán trong một ngày | `shop_id`, `day`, `bags` (0–100 000), `customers` (0–100 000, chỉ quán mình), `note`, `entered_by` | Duy nhất `(shop_id, day)`; `customers` khác rỗng chỉ khi quán là quán mình (kiểm ở ứng dụng, sau khi khoá dòng quán) |
| `rivals_factors` | Một yếu tố có khoảng ngày | `kind` ∈ {`jp_holiday`, `jp_break`, `vn_holiday`, `promotion`, `event`, `other`}, `name`, `start_day`, `end_day`, `shop_id` (rỗng = áp cho mọi quán), `origin` ∈ {`generated`, `manual`}, `rule_key`, `dismissed`, `note` | Nằm trong 2000-01-01..2100-12-31; `end_day ≥ start_day`, dài tối đa 366 ngày; `rule_key` duy nhất trong pháp nhân; chỉ dòng có `rule_key` mới được ẩn; tối đa 3000 dòng mỗi pháp nhân (kể cả dòng ẩn) và tối đa 30 yếu tố chưa ẩn chồng lên cùng một ngày (kiểm sau khi ghi, cùng giao dịch) |
| `rivals_weather` | Thời tiết một ngày ở vị trí của pháp nhân | `day`, `temp_max`, `temp_min` (`NUMERIC(5,2)`, −60..70), `precip_mm` (`NUMERIC(6,2)`, 0..2000), `weather_code`, `origin` (`manual` hoặc mã của nguồn đã cho số liệu, `WeatherSource::origin`, ví dụ `open_meteo`), `provisional` (số liệu gần đây, nguồn còn hiệu chỉnh), `fetched_at` | Duy nhất `(enterprise_id, day)`; lấy lại không ghi đè dòng `manual`; dòng ghi nguồn (CC BY 4.0) suy từ `origin` đã lưu, nên vẫn hiện khi nguồn đã tắt |
| `rivals_settings` | Cài đặt của pháp nhân | `ratio_mode` ∈ {`calibrated`, `manual`}, `manual_ratio NUMERIC(8,4)`, `place_name`, `latitude`, `longitude`, `timezone`, `weather_refreshed_at`, `places_window_start`, `places_count` | Một dòng mỗi pháp nhân, tạo trước khi khoá để sửa (hai lần sửa đầu tiên không chạy đua); đổi vị trí thì xoá các dòng thời tiết `open_meteo` cũ (dòng `manual` giữ lại) |

## 4. API

Quyền: `rivals.read` (MANAGER, OPERATOR, ANALYST, VIEWER), `rivals.write` (MANAGER, OPERATOR), `rivals.manage` (MANAGER). Mọi POST cần `Idempotency-Key` (K-13); mọi việc ghi và mỗi lượt xuất tệp có một dòng nhật ký trong cùng giao dịch (K-6). Đường dẫn dưới `/api/v1`.

| Route | Quyền | Việc |
|---|---|---|
| `GET /rivals/shops` | read | Danh sách quán, phân trang theo con trỏ; mặc định quán đang theo dõi, `?archived=true` chỉ quán đã lưu trữ |
| `POST /rivals/shops` | write; manage nếu gửi `is_own: true` hay `multiplier` | Thêm quán |
| `GET /rivals/shops/{id}` | read | Một quán |
| `PATCH /rivals/shops/{id}` | write; manage nếu đổi `is_own` hay `multiplier` | Sửa tên, cách nhận đá, ghi chú; lưu trữ hoặc khôi phục (`archived`). Bỏ đánh dấu quán mình khi quán còn số khách thật bị từ chối |
| `POST /rivals/days/{day}` | write | Ghi số liệu một ngày cho 1–100 quán (thêm hoặc thay dòng của từng quán có trong thân) |
| `DELETE /rivals/days/{day}/shops/{shop_id}` | write | Xoá số liệu một quán trong một ngày |
| `GET /rivals/board?from&to` | read | Bảng: mỗi ngày số túi từng quán, khách ước tính (quán `daily`), số khách thật (quán mình), thời tiết, nhãn thời tiết, yếu tố; mỗi tuần tổng túi, số ngày có ghi, tuần trọn hay chưa, khách ước tính, thị phần. Tối đa 93 ngày |
| `GET /rivals/analysis?from&to[&shop_id]` | read | Ảnh hưởng của từng nhãn, giải thích từng kỳ, thị phần theo tuần. Không có `shop_id` thì giữ 50 kỳ lệch nhiều nhất. Tối đa 366 ngày |
| `GET /rivals/export?from&to` | read | Tệp `.xlsx` bốn trang: Theo ngày, Theo tuần, Phân tích, Ghi chú. Tối đa 93 ngày; ghi nhật ký lượt xuất |
| `GET /rivals/factors?from&to` | read | Yếu tố giao với khoảng ngày (không gồm dòng đã ẩn). Tối đa 366 ngày |
| `POST /rivals/factors` · `PUT`, `DELETE /rivals/factors/{id}` | write | Thêm, thay, xoá (dòng sinh ra thì ẩn) yếu tố |
| `POST /rivals/factors/generate` | write | Sinh ngày lễ Nhật và kỳ nghỉ của người Nhật cho một năm (2016–2099); bỏ qua dòng đã có hoặc đã ẩn |
| `GET /rivals/settings` | read | Cài đặt, kết quả hiệu chỉnh (tỉ lệ, khoảng, số mẫu, tuần đầu và cuối), tỉ lệ đang dùng và lý do, nguồn thời tiết có bật không |
| `PATCH /rivals/settings` | manage | Đổi cách tính tỉ lệ, tỉ lệ tự đặt, vị trí |
| `GET /rivals/places?q=` | manage | Tìm toạ độ theo tên thành phố (Open-Meteo Geocoding), tối đa 10 kết quả. `q` là chữ tự do 2–100 ký tự, gửi nguyên văn ra ngoài: màn hình nhắc chỉ nhập tên thành phố. Tối đa 20 lần mỗi 10 phút mỗi pháp nhân; mỗi lần gửi đi có nhật ký (không ghi chữ đã tìm) |
| `POST /rivals/weather/refresh` | manage | Lấy thời tiết đã xảy ra cho một khoảng ngày (tối đa 366, từ 1940-01-01 tới hôm nay **theo giờ của vị trí**). Một lần mỗi 30 giây mỗi pháp nhân, tính bằng đồng hồ của cơ sở dữ liệu |
| `PUT /rivals/weather/{day}` · `DELETE /rivals/weather/{day}` | write | Nhập tay hoặc xoá thời tiết một ngày |

Mọi khoảng ngày (`from`, `to`) nằm trong 1940-01-01..2100-12-31; ngày ngoài khoảng bị từ chối trước mọi phép tính ngày. Ngày ghi số liệu nhận từ 2000-01-01 tới "hôm nay ở mọi múi giờ" (ngày UTC cộng một); thời tiết nhập tay từ 1940-01-01 tới cùng mốc đó.

## 5. Công thức

Mọi ngưỡng là hằng số có tên trong `calc.rs` và ghi ở đây. Chúng không phải tuỳ chọn của người dùng, vì người dùng không có lý do muốn một câu trả lời khác.

| Mã | Quy tắc |
|---|---|
| RULE-RIVALS-01 | **Tỉ lệ hiệu chỉnh.** Mẫu là một tuần trọn của một quán mình có số khách ở cả 7 ngày. Lấy 12 mẫu gần nhất; cần ít nhất 4. Tỉ lệ = tổng khách / tổng (túi × hệ số quán) của các mẫu (D34). Khoảng thấp–cao = nhỏ nhất và lớn nhất của tỉ lệ gộp trên các cửa sổ trượt 4 mẫu liên tiếp, cần ít nhất 2 cửa sổ; khoảng luôn chứa tỉ lệ. Hai quán mình cùng một tuần là hai mẫu. Mẫu lấy trong 53 tuần tính tới ngày mới nhất có số liệu của quán mình |
| RULE-RIVALS-02 | **Tỉ lệ đang dùng.** `calibrated` và đủ mẫu → tỉ lệ hiệu chỉnh, kèm khoảng. `calibrated` mà thiếu mẫu → tỉ lệ tự đặt nếu có, lý do `calibration_insufficient`. `manual` → tỉ lệ tự đặt. Không có tỉ lệ nào → không ước tính, lý do `no_ratio` |
| RULE-RIVALS-03 | **Khách ước tính** = túi × hệ số quán × tỉ lệ đang dùng, làm tròn tới số nguyên; có khoảng thấp–cao khi tỉ lệ có khoảng. Theo ngày chỉ cho quán `daily`; theo tuần cho mọi quán nhưng **chỉ tuần trọn** (đủ 7 ngày có số túi), tính trên tổng túi của tuần: tuần thiếu ngày cho số khách thấp giả. Quán mình hiện thêm số khách thật (tuần: chỉ khi đủ 7 ngày có số khách) |
| RULE-RIVALS-04 | **Mức thường.** Theo ngày (quán `daily`): trung vị số túi cùng thứ trong 8 tuần trước, cần ít nhất 3 ngày có ghi. Theo tuần (quán `batch`): trung vị tổng túi của các tuần trọn trong 8 tuần trước, cần ít nhất 3 tuần. Độ lệch = (giá trị − mức thường) / mức thường, khi mức thường lớn hơn 0 |
| RULE-RIVALS-05 | **Nhãn thời tiết** của ngày: mưa khi lượng mưa ≥ 1 mm, mưa to khi ≥ 20 mm (thay cho nhãn mưa), nóng khi nhiệt độ cao nhất ≥ 35 °C, lạnh khi ≤ 15 °C. Một tuần mang một nhãn khi ít nhất 3 ngày trong tuần mang nhãn đó; ngày mưa to cũng đếm là ngày mưa |
| RULE-RIVALS-06 | **Ảnh hưởng của một nhãn** (mỗi nhãn thời tiết, mỗi loại yếu tố) = trung vị độ lệch các kỳ có nhãn trừ trung vị độ lệch các kỳ không có nhãn nào. Kỳ theo ngày chỉ so với kỳ theo ngày, kỳ theo tuần với kỳ theo tuần. Chỉ báo con số khi mỗi nhóm có ít nhất 3 kỳ; ít hơn thì trả số kỳ của từng nhóm và để trống ảnh hưởng. Yếu tố có `shop_id` chỉ gắn cho quán đó; một tuần mang yếu tố khi yếu tố giao với tuần. Một kỳ có nhiều nhãn được tính cho từng nhãn; phản hồi đếm số kỳ như vậy |
| RULE-RIVALS-07 | **Giải thích một kỳ** = độ lệch của quán, độ lệch chung của thị trường (trung vị độ lệch của các quán **khác** cùng kỳ, cùng đơn vị, cần ít nhất 2 quán), phần riêng của quán (hiệu hai số trên), và các nhãn của kỳ. Không gắn nhãn nguyên nhân: hệ thống chỉ đặt cạnh nhau những gì đo được |
| RULE-RIVALS-08 | **Thị phần ước tính** theo tuần = (túi × hệ số) của quán / tổng (túi × hệ số) của các quán có tuần trọn. Tỉ lệ chung triệt tiêu khi chia, nên thị phần có cả khi chưa có tỉ lệ; quán có tuần chưa trọn không có thị phần tuần đó |
| RULE-RIVALS-09 | **Ngày lễ Nhật** theo luật hiện hành: ngày cố định, "Thứ Hai hạnh phúc", xuân phân và thu phân theo công thức (đúng 1980–2099), ngày nghỉ bù khi lễ rơi vào Chủ nhật, ngày nghỉ quốc dân khi một ngày thường nằm giữa hai ngày lễ; sinh nhật Thiên hoàng 23/12 tới 2018, 23/2 từ 2020, không có năm 2019; các ngoại lệ 2019 (lên ngôi), 2020 và 2021 (Olympic Tokyo) |

Tham chiếu phương pháp: mức thường theo cùng thứ trong tuần và so sánh trung vị là cách dựng mốc đơn giản trước, đúng nguyên tắc "dumb baseline first" (tenet 1). Không dùng LLM ở bản này.

## 6. Bất biến và bảo mật

| Điểm | Cách giữ |
|---|---|
| Cách ly tenant (K-1, K-12) | Bảng theo mẫu RLS; khoá ngoại ghép; mọi câu SQL lọc `enterprise_id` tường minh dù đã có RLS; handler chỉ mở `TenantTx`; không nhận `enterprise_id` từ thân hay query. Mã quán, mã yếu tố của pháp nhân khác trả 404 (VC-01). Kiểm thử: hai khách, và người có quyền ở hai pháp nhân (hiệu chỉnh, yếu tố, thời tiết, cài đặt của pháp nhân con không hiện, không sửa, không xoá được từ pháp nhân mẹ; đổi vị trí ở mẹ không xoá thời tiết của con) |
| Chống gửi trùng, kiểm toán (K-13, K-6) | Lớp của nền. Khoá `details` của module: `fields`, `day`, `count`, `year`, `range_days`, `shops` (mã quán); không ghi tên quán, ghi chú, chữ đã tìm hay số liệu vào nhật ký. Lần gửi ra ngoài có dòng riêng: `rivals.places_search`, `rivals.weather_fetch` (trước khi gọi nguồn), rồi `rivals.weather_refresh` khi ghi. Hai dòng gửi ra ngoài ghi `success` nghĩa là **đã gửi đi**, ghi trước khi biết nguồn trả gì. `GET /rivals/places` và `GET /rivals/export` có tác dụng phụ (bộ đếm, nhật ký): trình duyệt hay proxy tải trước có thể tốn hạn mức |
| Ghi đồng thời | Ghi số liệu và sửa quán khoá dòng quán (`FOR UPDATE`), nên không lọt số khách vào quán vừa bị bỏ đánh dấu quán mình; kiểm thử giữ dòng quán bằng một giao dịch khác và xác nhận lần ghi phải chờ. Đếm giới hạn quán và yếu tố dưới khoá tư vấn theo giao dịch; thêm, sửa, sinh yếu tố cùng giữ khoá đó nên trần 30 yếu tố một ngày (kiểm sau khi ghi) không bị hai lần ghi chạy đua vượt qua. Sửa cài đặt tạo dòng trước rồi khoá. Đọc vẫn che số khách của quán không phải quán mình |
| Gọi ra ngoài (Open-Meteo) | Địa chỉ chỉ lấy từ cấu hình (`KAORI_OPEN_METEO_{FORECAST,ARCHIVE,GEOCODING}_URL`, bắt buộc `https://` trừ môi trường local), không bao giờ từ request (chặn SSRF). Mỗi lần gọi 8 giây, cả lượt tối đa 20 giây (`kaori_core::config::WEATHER_DEADLINE`; bật nguồn thì `KAORI_REQUEST_TIMEOUT_S` phải từ 25), thân tối đa 2 MiB, thử lại một lần khi lỗi mạng hay 5xx. Lỗi phía ngoài → `WEATHER.UNAVAILABLE` (503, `Retry-After`); 408 và 429 cũng vậy nhưng không thử lại ngay; nguồn từ chối yêu cầu (4xx khác) là lỗi của Kaori (500). Ngày nguồn chưa có số liệu nào (mọi cột rỗng) bị bỏ, không ghi đè số đã có bằng chỗ trống. Múi giờ của vị trí phải có trong cơ sở dữ liệu IANA; "hôm nay" tính theo múi giờ đó. Lấy thời tiết chạy **ngoài giao dịch**: giữ chỗ lượt làm mới, đóng giao dịch, gọi nguồn, rồi mở giao dịch mới và kiểm vị trí chưa đổi (`RIVALS.LOCATION_CHANGED`). Khoá API đọc qua `SecretStore` (`weather/open_meteo_api_key`, K-18) ở tiến trình phục vụ HTTP (vai `worker` không dựng dịch vụ của module); lỗi và chuỗi nguyên nhân trong log không mang URL hay khoá (bộ kiểm thử hợp đồng kiểm). Tên địa điểm từ nguồn bị bỏ ký tự ẩn trước khi trả. Chữ tìm từ chối `@`, dãy từ 6 chữ số và ký tự ẩn. Lời gọi nguồn nằm trong handler, là ngoại lệ có chủ ý của [ARCH](ARCH.md) mục 3 điều kiện 5: IO bất đồng bộ, có hạn 20 giây, người dùng chờ kết quả |
| Cổng hạ tầng | `WeatherSource` ở `kaori-infra` ([ARCH](ARCH.md) mục 2): thời tiết theo ngày cho một toạ độ, tìm toạ độ theo tên. Hai bộ nối: Open-Meteo và `Fixed` trong bộ nhớ cho kiểm thử; cả hai qua cùng bộ kiểm thử hợp đồng (Open-Meteo chạy với máy chủ HTTP giả tại chỗ). Giao cho module theo D35 |
| Tệp Excel | Mọi ô chữ ghi bằng hàm ghi chuỗi, không bao giờ là công thức: tên quán bắt đầu bằng `=`, `+`, `-`, `@` vẫn là chữ (chống chèn công thức). Tên tệp chỉ ASCII. Ô chữ tối đa 32 767 ký tự (giới hạn của Excel). Đóng giao dịch đọc rồi mới dựng tệp, ngoài luồng xử lý request (`spawn_blocking`) |
| Giới hạn tài nguyên | Bảng và tệp xuất 93 ngày; phân tích, danh sách yếu tố, lấy thời tiết 366 ngày; 100 quán đang theo dõi, 500 quán kể cả đã lưu trữ; 3000 yếu tố, 30 yếu tố chồng một ngày; ghi một ngày tối đa 100 quán mỗi request (thân request của module tối đa 256 KiB, nên 100 dòng đều có ghi chú dài có thể bị 413); làm mới thời tiết một lần mỗi 30 giây; tìm địa điểm 20 lần mỗi 10 phút. Bảng và phân tích dựng ngoài luồng async (`spawn_blocking`), yếu tố tra theo chỉ mục từng ngày |
| Log (K-19) | Log của module qua `tracing` có `tenant_id` của lớp cửa vào; không ghi tên quán hay ghi chú |

## 7. Mã lỗi mới

Thông báo cho người dùng ở [MSG](MSG.md); lớp lỗi ở [ERR-LOG](ERR-LOG.md) mục 9.

| Mã | HTTP | Khi nào |
|---|---|---|
| `RIVALS.SHOP_NOT_FOUND` | 404 | Không có quán ở pháp nhân đang làm việc |
| `RIVALS.ENTRY_NOT_FOUND` | 404 | Xoá số liệu của một ngày chưa ghi |
| `RIVALS.FACTOR_NOT_FOUND` | 404 | Không có yếu tố (hoặc đã ẩn) |
| `RIVALS.WEATHER_NOT_FOUND` | 404 | Xoá thời tiết của ngày chưa có |
| `RIVALS.SHOP_NAME_TAKEN` | 409 | Trùng tên quán |
| `RIVALS.SHOP_LIMIT` | 409 | Quá 100 quán chưa lưu trữ (thêm hoặc khôi phục), hoặc 500 quán kể cả đã lưu trữ (thêm) |
| `RIVALS.SHOP_ARCHIVED` | 409 | Ghi số liệu cho quán đã lưu trữ |
| `RIVALS.SHOP_HAS_CUSTOMERS` | 409 | Bỏ đánh dấu quán mình khi quán còn số khách thật |
| `RIVALS.FACTOR_LIMIT` | 409 | Quá 3000 yếu tố |
| `RIVALS.FACTOR_OVERLAP_LIMIT` | 409 | Thêm, thay hay sinh yếu tố làm một ngày có quá 30 yếu tố chồng nhau |
| `RIVALS.WEATHER_DISABLED` | 409 | Tìm toạ độ hay lấy thời tiết khi nguồn chưa bật |
| `RIVALS.PLACE_REQUIRED` | 409 | Lấy thời tiết khi chưa đặt vị trí, hoặc múi giờ đã lưu không còn hợp lệ |
| `RIVALS.LOCATION_CHANGED` | 409 | Vị trí đổi trong lúc đang lấy thời tiết |
| `RIVALS.CUSTOMERS_OWN_ONLY` | 422 | Ghi số khách cho quán không phải quán mình |
| `RIVALS.DAY_OUT_OF_RANGE` | 422 | Ngày số liệu trước 2000-01-01, ngày thời tiết trước 1940-01-01, hoặc sau hôm nay |
| `RIVALS.RANGE_INVALID` | 422 | Khoảng ngày ngược, quá dài, ngoài 1940-01-01..2100-12-31, hoặc (lấy thời tiết) sau hôm nay theo giờ của vị trí |
| `RIVALS.YEAR_UNSUPPORTED` | 422 | Sinh ngày lễ ngoài 2016–2099 |
| `RIVALS.REFRESH_TOO_SOON` | 429 | Làm mới thời tiết lần nữa trong 30 giây; có `Retry-After` |
| `RIVALS.PLACES_TOO_MANY` | 429 | Tìm địa điểm quá 20 lần trong 10 phút; có `Retry-After` |
| `WEATHER.UNAVAILABLE` | 503 | Nguồn thời tiết lỗi hay quá hạn; có `Retry-After` |

Lỗi theo trường dùng `VALIDATION.INVALID_FIELD` của nền, mã trường như module mẫu (`LENGTH`, `CHARACTERS`, `RANGE`, `FORMAT`, `REQUIRED`, `DUPLICATE`, `TAKEN`, `ARCHIVED`, `NOT_FOUND`).

## 8. Kiểm thử

| Nhóm | Ca |
|---|---|
| Đơn vị (31) | Lịch lễ Nhật so với danh sách chính thức các năm 2018, 2019, 2020, 2021, 2024, 2025, 2026 (kể cả nghỉ bù, ngày nghỉ quốc dân 22/9/2026, 21/9/2032), khoá quy tắc không trùng 2016–2099; hiệu chỉnh (gộp, 12 mẫu gần nhất, tuần thiếu số khách bị bỏ, hệ số được chia ra, hai quán mình cùng tuần là hai mẫu, khoảng từ cửa sổ trượt); tuần ISO vắt qua năm mới; tỉ lệ đang dùng và lý do; mức thường theo ngày và theo tuần; nhãn thời tiết ngày và tuần; ảnh hưởng tách theo đơn vị; thị trường không gồm chính quán (khớp cách tính từng quán một); ước tính và thị phần tuần chỉ tuần trọn; bảng và phân tích cho quán `daily` và `batch` |
| Postgres (22) | Testkit N3 (bảng, route, mã nguồn); dịch vụ không khai bị từ chối khi ráp; hai khách và người có hai pháp nhân (quán, số liệu, hiệu chỉnh, yếu tố, thời tiết, cài đặt); vòng đời quán kèm nhật ký; giới hạn 100 quán đang theo dõi và 500 quán tổng; 30 yếu tố chồng một ngày, lần sửa yếu tố chờ khoá đếm; quyền của ba vai, người nhập đổi được cách nhận đá (có nhật ký); chống gửi trùng; dữ liệu sai (kể cả ngày ngoài khoảng, ký tự đổi chiều chữ, hệ số dưới 0,0001) và phân trang; hiệu chỉnh và ước tính đầu–cuối, hiệu chỉnh chỉ lấy 53 tuần tính tới ngày mới nhất; phân tích một ngày mưa, quán theo đợt không có kỳ theo ngày; sinh ngày lễ một lần, dòng đã xoá không hiện lại, sửa dòng sinh giữ khoá; thời tiết qua bộ nối `Fixed` (không lấy ngày tương lai theo giờ của vị trí, múi giờ phải có thật, giữ dòng nhập tay, khoảng nghỉ 30 giây, làm tròn toạ độ không phải đổi vị trí, đổi vị trí xoá số liệu cũ, giới hạn tìm địa điểm, nhật ký lần gửi đi); nguồn lỗi trả 503 có `Retry-After`; vị trí đổi giữa lúc lấy thời tiết (`RIVALS.LOCATION_CHANGED`, qua bộ nối dừng giữa chừng); lần ghi số liệu chờ dòng quán đang bị giữ; module chạy được khi nguồn thời tiết tắt, số liệu đã lấy vẫn mang dòng ghi nguồn; tệp xuất |
| Hợp đồng | Mọi phản hồi khớp đặc tả, kể cả tệp `.xlsx` (khai chuỗi nhị phân) |
| Tệp xuất | Đọc lại tệp sinh ra: bốn trang, không ô nào là công thức, tên quán bắt đầu bằng `=` vẫn là chữ, tên tệp, nhật ký |
| Thời tiết | Hợp đồng `WeatherSource` chạy cho `Fixed` và cho Open-Meteo trỏ tới máy chủ HTTP giả tại chỗ (chia lưu trữ/dự báo, khoá đi theo, 429 không thử lại, 5xx thử lại một lần, 4xx là lỗi hệ thống); đọc JSON từ mẫu ghi sẵn (cột `null`, ngày rỗng bị bỏ); cấu hình có kiểu (mặc định tắt, cần khoá, cờ phi thương mại, production, chỉ `https`); không gọi mạng thật trong CI |

## 9. Đưa Amusement RJ vào dùng

1. Dựng stack bằng `docker-compose.kaori.yml`, chạy `bootstrap-admin` cho nhân viên Kaori đầu tiên.
2. Tạo workspace, pháp nhân Amusement RJ, chi nhánh RJ và Mini; mời người quản lý đầu tiên.
3. Product Owner nhận lời mời trên giao diện (sau B6.5): đặt mật khẩu, đồng ý chính sách, bật MFA.
4. Thêm RJ và Mini là quán mình, thêm các quán đối thủ với cách nhận đá của từng quán; sinh lịch lễ Nhật các năm cần; đặt vị trí Hà Nội.
5. Nạp lịch sử của RJ từ sổ Excel của quán (số khách theo ngày, số túi đá theo ngày mua) bằng một lệnh chạy một lần qua API; số liệu thật không đưa vào repo.
6. Sao lưu: `pg_dump` cơ sở dữ liệu của stack hằng ngày ra ổ ngoài, **mã hoá** tệp sao lưu (có số khách thật của quán); thử khôi phục một lần trước khi nhập số liệu hằng ngày.

Trước khi coi là production: chính sách đã qua luật sư, gói Open-Meteo trả phí (D29), môi trường có sao lưu được diễn tập (GAP-011), các bước B6.8.

## 10. Chia PR

| PR | Nội dung |
|---|---|
| R1 | Kế hoạch này, CR-012, tài liệu phân hệ RIVALS; module `rivals` backend đầy đủ mục 3–8; dịch vụ của module theo D35 và cổng `WeatherSource` ở nền |
| R2 | B6.3b theo [PLAN-B63](PLAN-B63.md) mục 4 |
| R3 | B6.3d theo [PLAN-B63](PLAN-B63.md) mục 6 |
| R4 | B6.4 khung giao diện, B6.5 màn nền dùng route có sẵn |
| R5 | Màn của `rivals`: bảng và nhập theo ngày, quán, yếu tố, phân tích, cài đặt, trang in PDF |

## 11. Rủi ro

| Rủi ro | Giảm |
|---|---|
| Tỉ lệ hiệu chỉnh sai vì quán mình ghi thiếu ngày | Chỉ tuần có số khách đủ 7 ngày mới thành mẫu; phản hồi cài đặt có số mẫu, tuần đầu và cuối, khoảng; khoảng rộng cho người dùng biết số liệu chưa đủ tin |
| Đá mua theo đợt làm số ngày nhiễu | D33: quán `batch` chỉ được đọc theo tuần trọn; D34: hiệu chỉnh gộp theo tuần |
| Dùng API miễn phí của Open-Meteo cho mục đích thương mại | D29: mặc định tắt; bật cần khoá trừ khi khai rõ phi thương mại; production không nhận cờ đó |
| Nhiều yếu tố trùng một kỳ làm ảnh hưởng bị tính chồng | RULE-RIVALS-06 báo số kỳ có từ hai nhãn; chỉ báo số khi đủ kỳ; tối đa 30 yếu tố chồng một ngày |
| Dữ liệu thật nằm trên máy lập trình (ổ ngoài) | Mục 9 bước 6; chuyển sang máy chủ có sao lưu khi có môi trường |

## 12. Chưa làm

| Việc | Ghi chú |
|---|---|
| Sinh lễ Việt Nam | Cần lịch âm (D31) |
| Gắn quán với chi nhánh | D36; thêm khi có màn so sánh theo chi nhánh |
| Tách kiểu của cổng khỏi `kaori-infra` | Module vẫn phụ thuộc thẳng `kaori-infra` để có kiểu `WeatherSource`; trait niêm phong chặn đường trao, còn việc tự dựng kho bí mật chỉ có bộ quét chặn. Tách kiểu cổng sang crate không chứa bộ nối rồi cấm `kaori-infra` trong `Cargo.toml` của module |
| Ngoại lệ K-9 cho tỉ lệ | `NUMERIC(8,4)` thay `NUMERIC(5,4)` (mục 3); cần Product Owner chốt có ghi vào sổ bất biến không |
| Thời tiết theo từng quán | Một vị trí mỗi pháp nhân đủ cho các quán cùng thành phố |
| Mã lỗi theo trường thống nhất | Nền đang dùng hai kiểu: `USR-ERR4`/`USR-ERR5` (`kaori-core::validate`) và `LENGTH`/`FORMAT`… (module mẫu, `kaori-admin`, module này). Chốt một kiểu ở B6.5 khi giao diện dịch lỗi theo trường |
