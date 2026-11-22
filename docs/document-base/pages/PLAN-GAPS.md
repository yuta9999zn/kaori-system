---
code: PLAN-GAPS
title: "Kế hoạch triển khai GAP-020, GAP-022, GAP-031"
doc_type: plan
version: 0.4.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/product/PLAN-GAPS.md
hash: sha256:2483f10c066cae9360d72a3f31a46b0aed0a21f3a14173be2f7eb9a594177f44
---

# Kế hoạch triển khai GAP-020, GAP-022, GAP-031

> Product Owner giao ngày 22/11/2026: lên kế hoạch triển khai cho ba khoảng trống đang chờ quyết định ở [GAPS](GAPS.md). Mỗi mục dưới đây theo cùng một cấu trúc: quyết định, thiết kế giải pháp, việc phải làm, kiểm thử, tiêu chí chấp nhận, rủi ro. Quyết định được ghi thành CR-009.

## 1. Tóm tắt

| Khoảng trống | Quyết định | Làm ở | Điều kiện bắt đầu |
|---|---|---|---|
| GAP-022 Thời điểm xây lại phần phân tích | Không tắt phân tích trong lúc chờ: động cơ Python hiện tại tiếp tục phục vụ sau lớp cửa vào cho tới khi bản Rust thay xong từng phần. Bản Rust làm thành bốn lát A1 tới A4, bắt đầu ngay sau lát dữ liệu S4 | Lát A1–A4 | S4 nghiệm thu |
| GAP-020 Ngưỡng tin cậy của dự đoán | Cờ tin cậy cần đủ năm điều kiện, trong đó có điều kiện "hơn đoán bừa ít nhất 1,2 lần"; khoảng thời gian định nghĩa rời bỏ được suy ra từ chính dữ liệu | Lát A1 | Cùng A1 |
| GAP-031 Trường bị định nghĩa hai lần | Mỗi trường còn một định nghĩa, theo chuẩn: mật khẩu theo OWASP ASVS, số điện thoại theo E.164, ngày giờ theo RFC 3339, mã định danh nhận mọi phiên bản UUID theo RFC 9562 | Lát S1 | Ngay |

Thứ tự: GAP-031 làm trước vì lát xác thực S1 cần ngay quy tắc mật khẩu. GAP-022 và GAP-020 đi cùng nhau ở lát phân tích.

## 2. GAP-022: thời điểm xây lại phần phân tích

### 2.1 Quyết định

CR-003 ghi rằng trong lúc hoãn, endpoint phân tích trả lỗi `ANALYSIS.NOT_AVAILABLE`. Cách đó làm khách mất tính năng đang dùng (rủi ro R-02). Thay bằng:

1. **Giữ động cơ phân tích hiện tại chạy tiếp** sau lớp cửa vào của bản Rust. Lớp cửa vào chuyển tiếp các endpoint phân tích tới service cũ cho tới khi lát tương ứng của bản Rust nghiệm thu.
2. **Xây lại theo bốn lát**, mỗi lát thay một nhóm động cơ, bắt đầu ngay sau S4.
3. **Chỉ thay khi kết quả tương đương.** Lát nào cũng phải qua phép so kết quả trên bộ dữ liệu mẫu trước khi tắt phần tương ứng của service cũ.

Ràng buộc "không dùng Python" (CON-001) vẫn giữ cho đích cuối; service Python còn chạy là trạng thái chuyển tiếp có thời hạn, kết thúc khi A4 nghiệm thu.

### 2.2 Thiết kế

```mermaid
flowchart LR
    FE["Frontend /p2/analysis"] --> GW["Lớp cửa vào (kaori-server)"]
    GW -->|"loại phân tích đã chuyển"| RS["kaori-analysis (Rust)"]
    GW -->|"loại phân tích chưa chuyển"| PY["Động cơ Python hiện tại"]
    RS --> DB[("Postgres: analysis_runs, analysis_results")]
    PY --> DB
```

Bảng định tuyến theo loại phân tích nằm trong cấu hình: chuyển một loại sang Rust là đổi một dòng, quay lại cũng là đổi một dòng. Hai bên ghi kết quả vào cùng bảng, cùng hình dạng, nên màn hình không cần biết kết quả do bên nào tính.

| Lát | Động cơ | Thư viện Rust |
|---|---|---|
| A1 | Rời bỏ: chấm điểm RFM, mô hình học máy, kiểm chứng trên quá khứ, cờ tin cậy (GAP-020) | polars, linfa (hồi quy logistic) |
| A2 | Phân nhóm khách hàng | linfa (k-means), đo chất lượng nhóm trên mẫu |
| A3 | Chẩn đoán dữ liệu: thiếu dữ liệu, ngoại lai, phân phối lệch, biến trùng lặp; thống kê mô tả | polars, statrs |
| A4 | Dự báo theo thời gian; khung phân tích có dùng LLM (SWOT, 6W…) đi qua cửa LLM | polars; `kaori-llm` |

### 2.3 Việc phải làm

| # | Việc | Nơi | Kết quả kiểm được |
|---|---|---|---|
| 1 | Bảng định tuyến theo loại phân tích ở lớp cửa vào; mặc định mọi loại đi service cũ | `kaori-server` | Đổi cấu hình thì request đi đúng bên; có kiểm thử |
| 2 | Bộ dữ liệu mẫu cố định cho phép so: tệp của khách thử Kaori Partners, nhà phân phối, bộ Olist; mỗi tệp kèm kết quả của động cơ cũ | `backend/crates/kaori-analysis/tests/golden/` | Kết quả cũ được chụp lại một lần và commit |
| 3 | Lát A1, A2, A3, A4 lần lượt; mỗi lát thêm loại phân tích của mình vào bảng định tuyến | `kaori-analysis` | Phép so ở việc 4 đạt |
| 4 | Phép so tương đương: chỉ số chính lệch không quá ngưỡng đặt trước cho từng loại (ví dụ AUC lệch không quá 0,02; số khách mỗi nhóm nguy cơ lệch không quá 2%) | CI | Báo cáo so từng tệp mẫu |
| 5 | Khi A4 nghiệm thu: xoá phần phân tích của service Python | repo | Không còn mã Python phục vụ phân tích |

### 2.4 Kiểm thử

- Kiểm thử đơn vị cho từng phép tính (chấm điểm, chia cửa sổ thời gian, đo AUC).
- Phép so tương đương trên bộ dữ liệu mẫu (việc 4).
- Kiểm thử bộ nhớ: tệp 1 triệu dòng chạy trong vai `worker` với giới hạn bộ nhớ mà không bị dừng (bài học I-03).
- Ba tầng kiểm chứng của [TEST](TEST.md) trước khi chuyển một loại phân tích.

### 2.5 Tiêu chí chấp nhận

1. Trong suốt thời gian xây lại, khách không mất loại phân tích nào đang có.
2. Mỗi loại phân tích chuyển sang Rust qua phép so tương đương trên mọi tệp mẫu.
3. Quay một loại phân tích về service cũ chỉ cần đổi cấu hình.
4. Sau A4 không còn mã Python phục vụ phân tích.

### 2.6 Rủi ro

| Rủi ro | Giảm bằng |
|---|---|
| Thư viện học máy của Rust kém đầy đủ hơn của Python | Các động cơ hiện tại chỉ dùng thuật toán cơ bản (hồi quy logistic, k-means, thống kê mô tả), đều có trong linfa và statrs. Thuật toán nào không có thì viết trực tiếp, kèm phép so |
| Kết quả lệch nhỏ do khác cách làm tròn hoặc khác thứ tự | Ngưỡng lệch đặt trước cho từng chỉ số; lệch vượt ngưỡng thì tìm nguyên nhân, không nới ngưỡng (TR-04) |
| Hai bên cùng ghi một bảng | Mỗi lần chạy chỉ do một bên xử lý, quyết định ở lớp cửa vào; bản ghi lần chạy ghi rõ bên nào đã tính |

## 3. GAP-020: ngưỡng tin cậy của dự đoán

### 3.1 Vì sao ngưỡng cũ sai

Cờ tin cậy hiện chỉ đòi khả năng xếp hạng (AUC) từ 60% trở lên. Trên dữ liệu thật của khách thử: AUC 79%, giao diện báo "đủ tin để hành động", nhưng 97,4% khách vốn đã rời đi trong 90 ngày. Mô hình gắn nguy cơ cao cho 99,2% khách, nên nhóm "nguy cơ cao" chỉ đúng hơn đoán bừa 1,0 lần.

Có hai nguyên nhân:

1. **Xếp hạng tốt chưa đủ.** Cờ tin cậy phải hỏi câu khách thật sự cần: "nếu tôi chăm sóc nhóm được gắn cờ, tôi có trúng nhiều hơn chọn ngẫu nhiên không".
2. **Định nghĩa rời bỏ không hợp với dữ liệu.** Khách hàng mua theo thương vụ, khoảng cách giữa hai lần mua dài hơn 90 ngày rất nhiều, nên gần như ai cũng "rời đi" theo định nghĩa 90 ngày. Khi tỉ lệ rời bỏ cao như vậy, không mô hình nào có thể hơn đoán bừa đáng kể: mức hơn tối đa có thể đạt là 1 / tỉ lệ rời bỏ, tức 1,03 lần.

### 3.2 Quyết định

**Cờ tin cậy chỉ bật khi đủ cả năm điều kiện**, đo trên giai đoạn kiểm chứng:

| # | Điều kiện | Ngưỡng | Vì sao |
|---|---|---|---|
| T1 | Khả năng xếp hạng (AUC) | ≥ 0,65 | Ngưỡng do đội sản phẩm chọn, cao hơn ngưỡng cũ 0,60 vốn quá gần mức tung đồng xu (0,50). Xem lại sau khi đo trên dữ liệu thật của ba khách đầu |
| T2 | Nhóm được gắn nguy cơ cao trúng nhiều hơn đoán bừa | ≥ 1,2 lần | Ngưỡng nghiệp vụ do đội sản phẩm chọn: dưới mức này, chăm sóc nhóm được gắn cờ khó cho kết quả khác chọn ngẫu nhiên. Product Owner xác nhận khi duyệt tài liệu này |
| T3 | Nhóm được gắn nguy cơ cao đủ lớn để đo | ≥ 30 khách | Dưới 30, tỉ lệ đúng dao động quá mạnh để tin |
| T4 | Nhóm được gắn nguy cơ cao là một phần chọn lọc | ≤ 40% số khách | Gắn cờ gần như tất cả không giúp chọn ai |
| T5 | Mức hơn đoán bừa tối đa có thể đạt (1 / tỉ lệ rời bỏ) | ≥ 1,2 | Không đạt nghĩa là định nghĩa rời bỏ không hợp với dữ liệu; mọi mô hình đều vô ích |

Năm ngưỡng là hằng số trong mã kèm lý do, không phải tham số cấu hình (theo nguyên tắc chỉ tạo tham số khi khách có thể muốn câu trả lời khác).

**Khoảng thời gian định nghĩa rời bỏ được suy ra từ dữ liệu**, không cố định 90 ngày: lấy phân vị 75 của khoảng cách giữa hai lần mua liên tiếp của cùng một khách, làm tròn lên 30 ngày, kẹp trong khoảng 30 tới 365 ngày. Người dùng vẫn ghi đè được khi biết rõ chu kỳ kinh doanh của mình; giao diện hiện khoảng thời gian đang dùng và lý do.

### 3.3 Người dùng thấy gì

| Trường hợp | Giao diện hiển thị |
|---|---|
| Đạt cả năm điều kiện | "Đủ tin để chọn khách cần chăm sóc", kèm "nhóm nguy cơ cao trúng gấp X lần chọn ngẫu nhiên" |
| Không đạt T5 | "Gần như mọi khách đều không quay lại trong N ngày, nên dự đoán không giúp chọn ai. Chu kỳ mua của khách có thể dài hơn N ngày." Kèm đề xuất khoảng thời gian khác |
| Không đạt T1 tới T4 | "Chưa đủ tin để hành động theo", nêu đúng điều kiện chưa đạt bằng lời thường |
| Thiếu dữ liệu để kiểm chứng | Như hiện tại: nêu lý do cụ thể |

Mọi trường hợp đều hiện đủ số đo, để người dùng tự đánh giá.

### 3.4 Việc phải làm

| # | Việc | Nơi | Kết quả kiểm được |
|---|---|---|---|
| 1 | Hàm thuần `trust_verdict(số đo) → kết luận + lý do` cài năm điều kiện | `kaori-analysis` | Kiểm thử bảng cho từng điều kiện và từng tổ hợp |
| 2 | Hàm suy ra khoảng thời gian rời bỏ từ dữ liệu | `kaori-analysis` | Kiểm thử trên dữ liệu có chu kỳ biết trước |
| 3 | Báo cáo kiểm chứng thêm: mức hơn đoán bừa, mức hơn tối đa có thể đạt, khoảng thời gian đã dùng và cách chọn, danh sách điều kiện chưa đạt | `kaori-analysis`, hợp đồng API | Trường mới có trong đặc tả OpenAPI |
| 4 | Khối "Kiểm chứng mô hình" hiển thị theo bảng 3.3 | `frontend/components/p2/backtest-panel.tsx` | Mở màn hình thật trên dữ liệu của khách thử |
| 5 | Cập nhật FDD và PRD của phân hệ ANALYSIS | bộ tài liệu | `kdocs check` đạt |

### 3.5 Kiểm thử

- Trên dữ liệu của khách thử Kaori Partners: cờ tin cậy **không** được bật; giao diện báo trường hợp T5 và đề xuất khoảng thời gian dài hơn. Đây là phép thử hồi quy của chính sự cố đã gặp.
- Dữ liệu tổng hợp có tín hiệu rõ: cờ bật.
- Dữ liệu ngẫu nhiên: cờ tắt vì T1 hoặc T2.
- Dữ liệu ít khách: cờ tắt vì T3.

### 3.6 Tiêu chí chấp nhận

1. Không còn trường hợp giao diện báo "đủ tin" khi nhóm được gắn cờ không hơn đoán bừa ít nhất 1,2 lần.
2. Khi định nghĩa rời bỏ không hợp với dữ liệu, giao diện nói rõ và đề xuất khoảng thời gian khác.
3. Người dùng thấy khoảng thời gian đang dùng và ghi đè được.

### 3.7 Rủi ro

| Rủi ro | Giảm bằng |
|---|---|
| Ngưỡng chặt làm cờ hiếm khi bật | Đây là hành vi đúng (PRN-03). Giao diện vẫn hiện đầy đủ số đo và nhóm nguy cơ, chỉ không khẳng định là đủ tin |
| Khoảng thời gian suy ra sai với doanh nghiệp có mùa vụ | Người dùng ghi đè được; giao diện nêu cách đã chọn |

## 4. GAP-031: mỗi trường một định nghĩa

### 4.1 Quyết định

| Trường | Định nghĩa duy nhất | Theo chuẩn | Thay cho |
|---|---|---|---|
| Mật khẩu | 12 tới 128 ký tự; nhận mọi ký tự in được kể cả dấu cách và chữ có dấu; không bắt buộc phải có chữ hoa, số, ký tự đặc biệt; từ chối mật khẩu nằm trong danh sách mật khẩu phổ biến hoặc đã lộ, và mật khẩu chứa phần tên của email; không cắt bớt | OWASP ASVS mục 2.1 | VR-003 (8–64, bắt buộc thành phần) và VR-020 (12–128, bắt buộc thành phần) |
| Số điện thoại | Nhập: chấp nhận số Việt Nam bắt đầu bằng 0 hoặc +84, và số quốc tế có mã nước; cho phép dấu cách, gạch ngang, ngoặc khi nhập. Lưu: dạng E.164, ví dụ `+84912345678` | ITU-T E.164 | VR-008 và VR-015 |
| Ngày giờ | Giao tiếp qua API: RFC 3339 có múi giờ, ví dụ `2026-11-22T09:30:00+07:00`. Lưu: TIMESTAMPTZ theo UTC. Hiển thị: `dd/MM/yyyy HH:mm` theo múi giờ của chi nhánh và ngôn ngữ giao diện | RFC 3339 | VR-006 (chỉ còn là định dạng hiển thị) và VR-019 |
| Mã định danh | Nhận mọi UUID hợp lệ theo RFC 9562 (phiên bản 4 cũ và phiên bản 7 mới, K-21). Mã thuộc tenant khác trả 404, không trả 403 (không tiết lộ sự tồn tại) | RFC 9562; [ERR-LOG](ERR-LOG.md) | VR-018 (chỉ nhận phiên bản 4, trả 403) |

Lưu mật khẩu: bản Rust dùng argon2id. Mật khẩu cũ băm bằng bcrypt vẫn đăng nhập được; khi người dùng đăng nhập thành công, hệ thống băm lại bằng argon2id. Người dùng có mật khẩu cũ ngắn hơn 12 ký tự vẫn đăng nhập được, nhưng phải đổi mật khẩu ở lần đăng nhập kế tiếp.

### 4.2 Việc phải làm

| # | Việc | Nơi | Kết quả kiểm được |
|---|---|---|---|
| 1 | Sửa sổ quy tắc ràng buộc: định nghĩa duy nhất ở VR-003, VR-008, VR-019, VR-018; VR-020, VR-015, VR-006 ghi rõ đã gộp vào mã nào. Mã cũ không dùng lại | `docs/source/data/validation_rules.json` | Đã làm cùng kế hoạch này |
| 2 | Sinh hằng số quy tắc và mã lỗi cho backend và từ điển cho frontend từ hai sổ của bộ tài liệu | công cụ sinh mã | Đổi sổ thì mã sinh ra đổi theo; CI báo khi lệch |
| 3 | Hàm kiểm và chuẩn hoá cho bốn trường | `kaori-core` | Đã làm: `kaori_core::validate`, 6 kiểm thử bảng (PR #461). Danh sách mật khẩu phổ biến hiện ngắn, đầy đủ ở việc 4 |
| 4 | Danh sách mật khẩu phổ biến và đã lộ, nhúng vào image | `kaori-auth` | Mật khẩu trong danh sách bị từ chối |
| 5 | Băm argon2id và băm lại khi đăng nhập | `kaori-auth` | Tài khoản có băm bcrypt đăng nhập được và được băm lại |
| 6 | Frontend dùng cùng quy tắc: bỏ kiểm "tối thiểu 8 ký tự" ở trang đăng ký và đặt lại mật khẩu | `frontend/app/register`, `frontend/app/(auth)/reset-password` | Giao diện và backend báo cùng một lỗi cho cùng một giá trị |

### 4.3 Kiểm thử

Kiểm thử bảng cho từng trường; kiểm thử tích hợp cho đăng ký, đổi mật khẩu, đăng nhập bằng tài khoản có băm bcrypt; kiểm thử API: mã của tenant khác trả 404.

### 4.4 Tiêu chí chấp nhận

1. Mỗi trường có đúng một định nghĩa trong sổ quy tắc.
2. Backend và frontend báo cùng một mã lỗi cho cùng một giá trị sai.
3. Người dùng hiện có không bị khoá khỏi tài khoản khi quy tắc mật khẩu đổi.

## 5. Thực hiện CR-010 (yêu cầu nghiệp vụ mới)

Product Owner duyệt CR-010 ngày 22/11/2026. Các yêu cầu mới đều đứng trên cùng một nền: lớp truy cập dữ liệu có ngữ cảnh tenant (`kaori-db`) và hàng đợi bền vững. Vì vậy thứ tự là:

| Bước | Việc | Yêu cầu phục vụ | Lát | Trạng thái |
|---|---|---|---|---|
| 1 | `kaori-db`: `TenantTx` có phạm vi pháp nhân, `AdminTx` tự vô hiệu ngữ cảnh tenant, ánh xạ lỗi cơ sở dữ liệu sang lớp lỗi; kiểm thử trên Postgres thật | Mọi yêu cầu; GAP-001 | S0 | Xong ở PR #461; bốn chỗ còn lại ghi ở GAP-039 |
| 2 | Bộ nối hàng đợi bằng bảng Postgres (migration 0152), qua bộ kiểm thử hợp đồng của cổng; `/ready` theo cơ sở dữ liệu | BR-017, BR-018, BR-020 (đều là việc nền) | S0 | Xong ở PR #461 |
| 3 | Xuất toàn bộ dữ liệu của tenant và webhook | BR-020; GAP-038 | S3–S4 | Chưa |
| 4 | Danh mục dữ liệu: chủ sở hữu, mức nhạy cảm, chất lượng theo thời gian, thời hạn lưu | BR-016; GAP-035 | S4 | Chưa |
| 5 | Nhập hoá đơn điện tử XML | BR-018; GAP-024 | S4 | Chưa |
| 6 | Đánh giá mức trưởng thành khớp DBI; đo giá trị theo quy trình | BR-008, BR-009; GAP-023, GAP-025 | sau S4, A-lát | Chưa |
| 7 | Tác tử AI là một loại node quy trình, có quyền hạn, ngân sách, danh tính, cổng duyệt | BR-017, BR-012; GAP-036 | S6 | Chưa |
| 8 | Số liệu ESG | BR-019; GAP-037 | Theo lộ trình chuẩn mực | Theo dõi |

## 6. Cách triển khai và rà soát

Mỗi lát cắt ở trên đi qua quy trình ở [AGENT-OPS](AGENT-OPS.md):

1. Tài liệu của lát cắt được Product Owner duyệt.
2. Viết kiểm thử trước, rồi viết mã.
3. Rà soát bằng bộ agent: `rust-backend-reviewer` cho mã trong `backend/`, `invariant-auditor` cho mọi thay đổi chạm xác thực và dữ liệu, `screen-flow-verifier` cho khối "Kiểm chứng mô hình" và các trang đăng ký, `doc-consistency-reviewer` cho tài liệu đã cập nhật.
4. Ba tầng kiểm chứng: kiểm thử tự động, chạy trên dữ liệu thật, mở màn hình thật.
5. Cập nhật trạng thái khoảng trống ở [GAPS](GAPS.md).
