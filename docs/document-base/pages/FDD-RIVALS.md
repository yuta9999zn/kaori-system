---
code: FDD-RIVALS
title: "Thiết kế chức năng: Phân tích đối thủ"
doc_type: fdd
version: 0.2.0
status: in_review
updated: 2026-12-08
source: docs/source/templates/fdd.md + docs/source/data/modules/RIVALS.json
hash: sha256:0d1af07adf213da11ac4f17cf59c77c761eb3268be6f75dfd147391e2c681ee7
---

# Thiết kế chức năng: Phân tích đối thủ

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích đối thủ (RIVALS) · Competitor analysis |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-RIVALS](PRD-RIVALS.md) · [SRD-RIVALS](SRD-RIVALS.md) · [ENT-RIVALS](ENT-RIVALS.md) · [API-RIVALS](API-RIVALS.md) · [TC-RIVALS](TC-RIVALS.md) |

## 1. Mục đích và phạm vi

Theo dõi các quán đối thủ qua số túi đá mỗi ngày: ước tính số khách, xem bảng, xuất Excel, và phân tích ảnh hưởng của thời tiết, ngày lễ Nhật, khuyến mãi lên số đá.

Quán bar dùng đá cho gần như mọi ly, và việc giao đá nhìn thấy được từ bên ngoài, nên số túi đá là chỉ số gián tiếp của số khách. Phân hệ biến những quan sát rời rạc đó thành số khách ước tính có hiệu chỉnh từ số khách thật của quán mình. Nó cũng tách phần thay đổi chung của cả thị trường (mưa, ngày lễ Nhật) khỏi phần riêng của một quán (khuyến mãi). Khách đầu tiên là Amusement RJ: chủ quán biết đối thủ đang đông lên hay vắng đi, và vì sao, bằng số liệu thay vì cảm giác.

**Trong phạm vi**

- Quán mình và quán đối thủ, hệ số túi, cách nhận đá
- Số túi đá theo ngày, số khách thật của quán mình
- Ước tính số khách theo ngày và theo tuần
- Yếu tố có khoảng ngày; sinh ngày lễ Nhật và kỳ nghỉ của người Nhật
- Thời tiết từng ngày: tự động từ Open-Meteo hoặc nhập tay
- Phân tích ảnh hưởng, giải thích từng kỳ, thị phần
- Xuất Excel

**Ngoài phạm vi**

- Gắn quán với chi nhánh (chưa có chỗ dùng, PLAN-RIVALS D36)
- Sinh lễ Việt Nam tự động (cần lịch âm)
- Dự báo số khách những ngày tới
- Dùng LLM để giải thích (bản này chỉ dùng thống kê đơn giản)
- Dữ liệu ngoài số túi đá (doanh thu, giá) của đối thủ
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Người quản lý thêm quán mình, quán đối thủ, đặt vị trí và cách tính tỉ lệ | UC-RIVALS-01 |
| 2 | Người dùng | Sinh ngày lễ Nhật cho năm, thêm khuyến mãi khi biết | UC-RIVALS-05 |
| 3 | Người dùng | Hằng ngày ghi số túi đá từng quán và số khách của quán mình | UC-RIVALS-02 |
| 4 | Hệ thống | Lấy thời tiết đã qua cho vị trí của doanh nghiệp | UC-RIVALS-06 |
| 5 | Hệ thống | Hiệu chỉnh tỉ lệ khách trên túi từ các tuần trọn của quán mình, ước tính số khách | UC-RIVALS-03 |
| 6 | Người dùng | Xem phân tích ảnh hưởng và xuất Excel | UC-RIVALS-07 |

```mermaid
flowchart TB
    s1["1. Người dùng: Người quản lý thêm quán mình, quán đối thủ, đặt vị trí và "]
    s2["2. Người dùng: Sinh ngày lễ Nhật cho năm, thêm khuyến mãi khi biết"]
    s3["3. Người dùng: Hằng ngày ghi số túi đá từng quán và số khách của quán mìn"]
    s4["4. Hệ thống: Lấy thời tiết đã qua cho vị trí của doanh nghiệp"]
    s5["5. Hệ thống: Hiệu chỉnh tỉ lệ khách trên túi từ các tuần trọn của quán mì"]
    s6["6. Người dùng: Xem phân tích ảnh hưởng và xuất Excel"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Mọi việc của OPERATOR; đánh dấu quán mình, đặt hệ số, chọn cách tính tỉ lệ, đặt vị trí, lấy thời tiết từ nguồn (`rivals.manage`) |
| `OPERATOR` | Thêm và sửa quán, ghi số liệu theo ngày, quản lý yếu tố, sinh ngày lễ, nhập tay thời tiết (`rivals.write`) |
| `ANALYST, VIEWER` | Xem bảng, phân tích, cài đặt, xuất Excel (`rivals.read`) |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-RIVALS-01 | Tỉ lệ hiệu chỉnh = tổng khách / tổng (túi × hệ số quán) của 12 mẫu gần nhất; một mẫu là một tuần trọn của một quán mình có số khách đủ 7 ngày (hai quán mình cùng tuần là hai mẫu), lấy trong 53 tuần tính tới ngày mới nhất; cần ít nhất 4 mẫu; khoảng thấp–cao lấy từ các cửa sổ trượt 4 mẫu. | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-02 | Tỉ lệ đang dùng: hiệu chỉnh khi chọn và đủ mẫu; thiếu mẫu thì dùng tỉ lệ tự đặt kèm lý do `calibration_insufficient`; không có tỉ lệ nào thì không ước tính, lý do `no_ratio`. | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-03 | Khách ước tính = túi × hệ số quán × tỉ lệ đang dùng, làm tròn; quán nhận đá theo đợt chỉ được ước tính theo tuần; ước tính theo tuần chỉ cho tuần trọn (đủ 7 ngày có số túi). | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-04 | Mức thường theo ngày = trung vị số túi cùng thứ trong 8 tuần trước (cần 3 ngày); theo tuần = trung vị tổng túi các tuần trọn trong 8 tuần trước (cần 3 tuần). | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-05 | Nhãn thời tiết: mưa ≥ 1 mm, mưa to ≥ 20 mm, nóng khi cao nhất ≥ 35 °C, lạnh khi cao nhất ≤ 15 °C; một tuần mang nhãn khi ít nhất 3 ngày mang nhãn đó. | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-06 | Ảnh hưởng của một nhãn = trung vị độ lệch các kỳ có nhãn trừ trung vị độ lệch các kỳ không có nhãn nào, cùng đơn vị kỳ; cần ít nhất 3 kỳ mỗi nhóm. | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-07 | Độ lệch chung của thị trường = trung vị độ lệch của các quán khác cùng kỳ, cần ít nhất 2 quán khác; không tính chính quán. | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-08 | Thị phần theo tuần chỉ tính trên các quán có tuần trọn (đủ 7 ngày đã ghi). | `backend/modules/rivals/src/calc.rs` |
| RULE-RIVALS-09 | Ngày lễ Nhật theo luật hiện hành gồm nghỉ bù, ngày nghỉ quốc dân, xuân phân và thu phân theo công thức, ngoại lệ 2019–2021; mỗi dòng sinh ra có khoá quy tắc, xoá thì chỉ ẩn. | `backend/modules/rivals/src/holidays.rs` |
| RULE-RIVALS-10 | Số khách thật chỉ ghi cho quán mình; không bỏ đánh dấu quán mình khi quán còn số khách thật. | `backend/modules/rivals/src/routes.rs` |
## 6. Dữ liệu

_Chưa có dữ liệu._

Chi tiết từng cột: [ENT-RIVALS](ENT-RIVALS.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-RIVALS-01 | Thiết lập theo dõi đối thủ | MANAGER | Có danh sách quán mình và quán đối thủ, vị trí và cách tính tỉ lệ để bắt đầu ghi số liệu | FR-RIVALS-001, FR-RIVALS-003, FR-RIVALS-008, FR-RIVALS-015 |
| UC-RIVALS-02 | Ghi số đá hằng ngày | MANAGER, OPERATOR | Ghi số túi đá của mọi quán trong ngày, và số khách thật của quán mình | FR-RIVALS-004, FR-RIVALS-005 |
| UC-RIVALS-03 | Xem bảng số đá và khách ước tính | MANAGER, OPERATOR, ANALYST, VIEWER | Biết mỗi quán có khoảng bao nhiêu khách một ngày, một tuần | FR-RIVALS-006, FR-RIVALS-007, FR-RIVALS-018, FR-RIVALS-019 |
| UC-RIVALS-04 | Xuất Excel hoặc in PDF | MANAGER, OPERATOR, ANALYST, VIEWER | Có tệp gửi cho người khác hoặc lưu trữ | FR-RIVALS-009, FR-RIVALS-010 |
| UC-RIVALS-05 | Quản lý yếu tố và ngày lễ Nhật | MANAGER, OPERATOR | Có lịch các yếu tố có thể làm số đá lên xuống | FR-RIVALS-011, FR-RIVALS-012 |
| UC-RIVALS-06 | Lấy và sửa thời tiết | MANAGER, OPERATOR | Có thời tiết từng ngày để phân tích | FR-RIVALS-013, FR-RIVALS-014, FR-RIVALS-019 |
| UC-RIVALS-07 | Phân tích vì sao số đá lên xuống | MANAGER, ANALYST | Biết mưa, nóng, ngày lễ Nhật hay khuyến mãi làm số đá của đối thủ đổi bao nhiêu | FR-RIVALS-016, FR-RIVALS-017, FR-RIVALS-018 |
| UC-RIVALS-08 | Thôi theo dõi một quán | MANAGER, OPERATOR | Bỏ quán đã đóng cửa khỏi bảng mà không mất số liệu cũ | FR-RIVALS-002 |
Luồng chi tiết của từng use case: [PRD-RIVALS](PRD-RIVALS.md).

## 8. Bản đồ màn hình

_Chưa có màn hình._
_Chưa có dữ liệu._
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

_Chưa ghi nhận khoảng trống nào cho phạm vi này._
## 10. Câu hỏi mở

- Các quán đối thủ dùng túi đá cùng cỡ với RJ không? Nếu khác, hệ số của từng quán đo thế nào?
- Ai biết quán đối thủ nào nhận đá hằng ngày, quán nào theo đợt, và có cần ghi giờ giao đá không?
- Lễ Việt Nam nào làm khách Nhật ở Hà Nội đổi thói quen (Tết âm lịch, 30/4–1/5, 2/9), để ưu tiên sinh tự động?
- Ngưỡng nóng 35 °C và lạnh 15 °C có hợp với Hà Nội không, hay cần ngưỡng khác cho mùa đông?
- Khi lên production, ai đứng tên và trả gói Open-Meteo trả phí?
- Nhân viên của từng chi nhánh có chỉ được ghi các quán quanh chi nhánh mình không?
