---
code: PRD-DATA
title: "Yêu cầu sản phẩm: Dữ liệu và pipeline"
doc_type: prd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/DATA.json
hash: sha256:bd50c64dfa30404e9fa55345fac719527a7ca20bb935f3919e3b969654a2fba8
---

# Yêu cầu sản phẩm: Dữ liệu và pipeline

| Mục | Nội dung |
|---|---|
| Phân hệ | Dữ liệu và pipeline (DATA) |
| Tài liệu liên quan | [FDD-DATA](FDD-DATA.md) · [SRD-DATA](SRD-DATA.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ nhận file dữ liệu bảng của doanh nghiệp, lưu bản gốc ở Bronze, nhận diện cột, làm sạch thành Silver, chấm điểm chất lượng và tổng hợp Gold. Người dùng đi qua wizard 5 bước, xem lại lịch sử chạy, dấu vết làm sạch và tải dữ liệu đã sạch về máy.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-DATA-001 | **Tải file dữ liệu bảng** | Hệ thống phải nhận file có đuôi .xlsx, .xlsm, .xlsb, .xls, .csv, .tsv, .ods, .zip, .txt, .sql qua POST /upload và trả 400 khi đuôi không hỗ trợ hoặc file lớn hơn UPLOAD_MAX_SIZE_MB (mặc định 100 MB). | Must | Đã có | `POST /upload` |
| FR-DATA-002 | **Upload nền và poll trạng thái** | Hệ thống phải trả 202 kèm run_id ngay sau khi nhận file, ingest ở tác vụ nền và cho phép poll GET /upload/{run_id}/status đến khi run đạt bronze_complete, silver_complete, unstructured_pending hoặc failed. | Must | Đã có | `GET /upload/{run_id}/status` |
| FR-DATA-003 | **Chống trùng file bằng SHA-256** | Hệ thống phải tính SHA-256 của nội dung file và, nếu doanh nghiệp đã có run cùng hash chưa failed/cancelled, trả 200 với run_id cũ và is_duplicate=true thay vì ingest lại. | Must | Đã có | `services/data-pipeline/routers/upload.py` |
| FR-DATA-004 | **Lưu Bronze theo từng sheet** | Hệ thống phải ghi mỗi sheet thành một dòng bronze_files và từng dòng dữ liệu gốc vào bronze_rows kèm row_hash, đồng thời ghi ngôn ngữ và mục đích sheet phát hiện được. | Must | Đã có | `services/data-pipeline/data_plane/bronze/ingestor.py` |
| FR-DATA-005 | **Nhận diện cột ba bước** | Hệ thống phải ánh xạ mỗi cột nguồn về một trường chuẩn theo thứ tự khớp chính xác, khớp mờ, rồi LLM dự phòng, và trả kèm độ tin cậy, cờ không chắc chắn, giá trị mẫu, tỉ lệ rỗng và kiểu dữ liệu suy từ giá trị. | Must | Đã có | `POST /schema` |
| FR-DATA-006 | **Từ vựng trường chuẩn** | Hệ thống phải trả danh sách trường chuẩn (mã, nhãn tiếng Việt, kiểu dữ liệu, mô tả) lấy từ language_dictionary để màn hình bước 2 không viết cứng danh sách trường. | Should | Đã có | `GET /schema/fields` |
| FR-DATA-007 | **Xác nhận và ghi đè ánh xạ** | Hệ thống phải lưu ánh xạ người dùng ghi đè vào canonical_schemas với user_confirmed=true, confidence 1.0, và ghi mỗi quyết định ánh xạ tự động vào decision_audit_log. | Must | Đã có | `POST /schema/confirm` |
| FR-DATA-008 | **Gợi ý luật làm sạch** | Hệ thống phải trả danh sách luật áp dụng được theo kiểu cột và mục đích sheet, kèm số đo thật trên dữ liệu cho luật OUTLIER_FLAG và DERIVE_LINE_TOTAL để người dùng quyết định. | Must | Đã có | `POST /clean/suggestions` |
| FR-DATA-009 | **Áp luật và ghi Silver** | Hệ thống phải trả 202, áp các luật đã chọn ở tác vụ nền, ghi kết quả vào silver_rows và chuyển run qua cleaning tới silver_complete hoặc failed kèm error_message. | Must | Đã có | `POST /clean/apply` |
| FR-DATA-010 | **Làm sạch có canh bộ nhớ** | Hệ thống phải đọc Bronze theo trang, ghi Silver theo lô, tự giảm cỡ lô khi bộ nhớ container gần trần và ghi đỉnh bộ nhớ vào pipeline_runs.metrics. | Should | Đã có | `services/data-pipeline/data_plane/silver/memory_guard.py` |
| FR-DATA-011 | **Scorecard chất lượng 7 chiều** | Hệ thống phải chấm 7 chiều (completeness, validity, uniqueness, consistency, timeliness, accuracy, integrity) cho từng file sau làm sạch và lưu điểm tổng cùng điểm từng chiều của run vào pipeline_runs; hiện màn hình /p2 chỉ hiển thị điểm tổng, chưa có màn xem chi tiết 7 chiều. | Must | Một phần | `services/data-pipeline/data_plane/silver/quality.py` |
| FR-DATA-012 | **Kiểm tra thiên lệch đại diện** | Hệ thống phải phát hiện cột nhạy cảm theo tên và gắn cờ khi một giá trị chiếm quá KAORI_BIAS_DOMINANT_SHARE (mặc định 0,8); hiện báo cáo bias chỉ tồn tại ở scorecard từng file, bị bỏ khi gộp lên run nên không được lưu hay hiển thị. | Should | Một phần | `services/data-pipeline/data_plane/silver/bias.py` |
| FR-DATA-013 | **Cổng chất lượng trước Gold** | Hệ thống phải dừng pipeline ở Silver khi điểm chất lượng dưới 80% và hiện scorecard; mã nguồn hiện không có bước chặn này. | Should | Chưa có | `docs/ba/2.1_URD_User_Requirements_Document.md` |
| FR-DATA-014 | **Che PII ở tầng Silver** | Hệ thống phải phát hiện và che PII (số điện thoại, email, tên) khi ghi Silver; danh mục luật làm sạch hiện không có luật che PII, module ingestion/pii.py chỉ dùng cho connector. | Should | Chưa có | `docs/strategic/PIPELINE_UNIFIED.md` |
| FR-DATA-015 | **Dấu vết làm sạch từng luật** | Hệ thống phải trả, theo đúng thứ tự chạy của lần làm sạch mới nhất, luật nào chạm bao nhiêu dòng ở cột nào, mất bao lâu, kèm tối đa 3 mẫu trước/sau. | Must | Đã có | `GET /pipelines/{run_id}/lineage` |
| FR-DATA-016 | **Tổng hợp Gold theo khách hàng** | Hệ thống phải, khi nhận sự kiện silver.complete, tính lại gold_features theo từng customer_external_id (gồm revenue_at_risk) và các chỉ số gold_aggregates của doanh nghiệp. | Must | Đã có | `services/data-pipeline/data_plane/gold/aggregator.py` |
| FR-DATA-017 | **Lịch sử lần chạy pipeline** | Hệ thống phải liệt kê các run của doanh nghiệp theo thứ tự mới nhất, phân trang bằng cursor (tối đa 500 dòng mỗi trang) và lọc được theo trạng thái và khoảng thời gian. | Must | Đã có | `GET /pipelines` |
| FR-DATA-018 | **Luồng trạng thái thời gian thực** | Hệ thống phải phát mỗi lần đổi trạng thái của một run qua Server-Sent Events; endpoint đã có nhưng màn lịch sử chạy đang tắt SSE và các bước wizard dùng poll. | Could | Một phần | `GET /pipelines/{run_id}/events` |
| FR-DATA-019 | **Tổng quan ba tầng dữ liệu** | Hệ thống phải trả trong một lần gọi số file Bronze, số dòng Silver kèm điểm chất lượng trung bình, số feature Gold và 5 hoạt động gần nhất của doanh nghiệp. | Should | Đã có | `GET /data/explorer` |
| FR-DATA-020 | **Duyệt Bronze và Silver** | Hệ thống phải liệt kê file Bronze và dataset Silver có phân trang cursor và cho xem mẫu tối đa 200 dòng của từng file. | Should | Đã có | `GET /data/bronze/files` |
| FR-DATA-021 | **Duyệt Gold theo khách hàng** | Hệ thống phải liệt kê gold_features theo khách hàng có phân trang cursor và lọc được theo trạng thái đã xử lý (actioned). | Should | Đã có | `GET /data/gold/customers` |
| FR-DATA-022 | **Tải Silver và Gold về máy** | Hệ thống phải stream toàn bộ một dataset Silver hoặc danh sách Gold dạng CSV hoặc Parquet, với kiểu cột Parquet lấy từ canonical_schemas. | Should | Đã có | `GET /data/silver/datasets/{file_id}/export` |
| FR-DATA-023 | **Truy vết file qua ba tầng** | Hệ thống phải trả, cho một file Bronze, thông tin run gốc, số dòng Silver cùng luật đã áp, và số khách hàng mà file đóng góp vào Gold. | Should | Đã có | `GET /data/lineage` |
| FR-DATA-024 | **Đóng run làm sạch mồ côi** | Hệ thống phải quét định kỳ và chuyển các run ở trạng thái cleaning quá PIPELINE_RUN_STALE_MIN phút (mặc định 60) sang failed kèm thông báo dễ hiểu, không đụng tới Bronze. | Must | Đã có | `services/data-pipeline/data_plane/silver/watchdog.py` |
| FR-DATA-025 | **Auto Database Design** | Hệ thống phải đề xuất lược đồ bảng, sinh form CRUD và theo dõi xu hướng chất lượng theo dataset; hiện chỉ có 4 màn hình mockup, không có endpoint backend. | Could | Chưa có | `docs/ba/2.2_FRD_Functional_Requirements_Document.md` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-DATA-01 | Là **OPERATOR**, tôi muốn Đưa file Excel/CSV thô vào hệ thống mà không cần code. | UC-DATA-01 |
| US-DATA-02 | Là **OPERATOR**, tôi muốn Cho hệ thống biết mỗi cột trong file là thông tin gì. | UC-DATA-02 |
| US-DATA-03 | Là **OPERATOR**, tôi muốn Có dữ liệu sạch, đúng kiểu để phân tích. | UC-DATA-03 |
| US-DATA-04 | Là **ANALYST**, tôi muốn Biết luật nào đã đổi gì trên dữ liệu trước khi tin kết quả. | UC-DATA-04 |
| US-DATA-05 | Là **MANAGER**, tôi muốn Biết file nào đã chạy, đang ở bước nào, lỗi gì. | UC-DATA-05 |
| US-DATA-06 | Là **ANALYST**, tôi muốn Xem doanh nghiệp đang có dữ liệu gì ở Bronze, Silver, Gold và nguồn gốc của nó. | UC-DATA-06 |
| US-DATA-07 | Là **ANALYST**, tôi muốn Dùng dữ liệu đã sạch trong công cụ khác. | UC-DATA-07 |
| US-DATA-08 | Là **Hệ thống**, tôi muốn Không để người dùng chờ vô hạn khi tiến trình làm sạch chết đột ngột. | UC-DATA-08 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-DATA](TC-DATA.md) sinh từ chính các luồng này.

### UC-DATA-01 · Tải file dữ liệu lên Bronze

| Mục | Nội dung |
|---|---|
| Tác nhân | OPERATOR |
| Mục tiêu | Đưa file Excel/CSV thô vào hệ thống mà không cần code |
| Kích hoạt | Người dùng kéo thả file vào màn hình bước 1 |
| Điều kiện trước | Đã đăng nhập; doanh nghiệp có phòng ban và nguồn mặc định |
| Kết quả sau | Có một pipeline_run ở bronze_complete, dữ liệu gốc nằm trong bronze_files và bronze_rows |
| Yêu cầu | FR-DATA-001, FR-DATA-002, FR-DATA-003, FR-DATA-004 |
| Màn hình | `/p2/pipelines/new`, `/p2/pipelines/new/upload`, `/p2/pipelines/[id]/step-1-upload` |

**Luồng chính**

1. Người dùng chọn một hoặc nhiều file trên /p2/pipelines/new/upload
2. Trình duyệt tính SHA-256 để báo trước khả năng trùng và gửi từng file bằng POST /upload
3. Hệ thống kiểm tra đuôi file, kích thước, tính lại SHA-256 và tra run cũ cùng hash
4. Hệ thống trả 202 kèm run_id và ingest file ở tác vụ nền
5. Màn hình poll GET /upload/{run_id}/status đến khi run đạt bronze_complete
6. Người dùng bấm tiếp tục sang bước 2 của run vừa tạo

**Luồng phụ**

- AF-01: File trùng hash với run cũ còn hợp lệ → hệ thống trả 200 với is_duplicate=true, màn hình đánh dấu 'trùng' và dẫn tới run cũ
- AF-02: Request gắn bước workflow hoặc thư mục Kho tài liệu → hệ thống ingest đồng bộ và trả kết quả ngay (luồng của phân hệ tài liệu)

**Luồng ngoại lệ**

- EX-01: Đuôi file không hỗ trợ → 400 kèm danh sách đuôi được nhận
- EX-02: File vượt UPLOAD_MAX_SIZE_MB → 400, thông báo trần và hướng dẫn chia nhỏ file
- EX-03: Ingest nền lỗi → run chuyển failed kèm error_message, màn hình hiện lỗi thay vì quay mãi

### UC-DATA-02 · Xác nhận ánh xạ cột

| Mục | Nội dung |
|---|---|
| Tác nhân | OPERATOR |
| Mục tiêu | Cho hệ thống biết mỗi cột trong file là thông tin gì |
| Kích hoạt | Người dùng mở bước 2 của một run ở bronze_complete hoặc schema_review |
| Điều kiện trước | Run đã có dữ liệu Bronze |
| Kết quả sau | canonical_schemas có ánh xạ cho mọi cột; run ở schema_review |
| Yêu cầu | FR-DATA-005, FR-DATA-006, FR-DATA-007 |
| Màn hình | `/p2/pipelines/[id]/step-2-columns` |

**Luồng chính**

1. Màn hình gọi GET /schema/fields để lấy danh sách trường chuẩn
2. Màn hình gọi POST /schema; hệ thống lấy mẫu 200 dòng mỗi sheet và ánh xạ cột theo 3 bước
3. Hệ thống lưu ánh xạ tự động và ghi decision_audit_log
4. Người dùng xem từng cột theo nhóm cần xác nhận, kiểm tra nhanh, đã chuẩn và chọn lại trường nếu đề xuất sai
5. Người dùng bấm xác nhận; màn hình gọi POST /schema/confirm với các ánh xạ ghi đè

**Luồng phụ**

- AF-01: Người dùng bấm 'Xác nhận tất cả đề xuất AI' → gửi danh sách ghi đè rỗng, hệ thống giữ ánh xạ tự động
- AF-02: LLM dự phòng tắt hoặc hết ngân sách 12 giây → cột chưa khớp giữ tên gốc và nằm trong nhóm cần xác nhận

**Luồng ngoại lệ**

- EX-01: Run đã ở silver_complete hoặc analysis_complete (file trùng) → 400, thông báo dùng lại kết quả đã làm sạch
- EX-02: Run chưa xong bước tải → 400, thông báo cần hoàn tất tải dữ liệu
- EX-03: Run không thuộc doanh nghiệp → 404

### UC-DATA-03 · Làm sạch dữ liệu thành Silver

| Mục | Nội dung |
|---|---|
| Tác nhân | OPERATOR |
| Mục tiêu | Có dữ liệu sạch, đúng kiểu để phân tích |
| Kích hoạt | Người dùng mở bước 3 sau khi xác nhận ánh xạ cột |
| Điều kiện trước | Run có lược đồ trong canonical_schemas và ở trạng thái cho phép làm sạch |
| Kết quả sau | silver_rows có dữ liệu sạch; run ở silver_complete với quality_score; cleaning_rules_applied có audit; sự kiện silver.complete đã phát |
| Yêu cầu | FR-DATA-008, FR-DATA-009, FR-DATA-010, FR-DATA-011, FR-DATA-012, FR-DATA-016 |
| Màn hình | `/p2/pipelines/[id]/step-3-clean` |

**Luồng chính**

1. Màn hình gọi POST /clean/suggestions; hệ thống trả các luật áp dụng được
2. Màn hình chọn sẵn luật an toàn và luật được gợi ý; người dùng bật/tắt từng luật
3. Người dùng bấm áp dụng; màn hình gọi POST /clean/apply và nhận 202
4. Hệ thống đặt run sang cleaning, áp luật theo từng file và ghi Silver theo lô
5. Hệ thống chấm scorecard, ghi audit từng luật kèm mẫu trước/sau, đặt run sang silver_complete
6. Màn hình poll GET /upload/{run_id}/status và chuyển người dùng sang bước 4

**Luồng phụ**

- AF-01: Người dùng mở 'Dấu vết làm sạch' sau khi xong → chuyển tới /p2/pipelines/[id]/lineage
- AF-02: Làm sạch lại cùng run → hệ thống xoá Silver cũ, ghi lại và tạo apply_id mới

**Luồng ngoại lệ**

- EX-01: Chưa có lược đồ → 400 'confirm schema first'
- EX-02: Run đang cleaning → 409, thông báo đang chạy
- EX-03: Tác vụ nền lỗi → run failed kèm error_message
- EX-04: Tiến trình bị kill giữa chừng → watchdog đóng run sau ngưỡng (UC-DATA-08)

### UC-DATA-04 · Xem dấu vết làm sạch

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Biết luật nào đã đổi gì trên dữ liệu trước khi tin kết quả |
| Kích hoạt | Người dùng bấm 'Dấu vết làm sạch' ở bước 3 |
| Điều kiện trước | Run đã được làm sạch ít nhất một lần |
| Kết quả sau | Không đổi dữ liệu |
| Yêu cầu | FR-DATA-015 |
| Màn hình | `/p2/pipelines/[id]/lineage` |

**Luồng chính**

1. Màn hình gọi GET /pipelines/{run_id}/lineage
2. Hệ thống lấy lần làm sạch mới nhất theo apply_id và trả các bước theo thứ tự chạy
3. Màn hình hiện tổng số bước, số luật, số dòng bị chạm, thời gian, và từng bước kèm mẫu trước/sau

**Luồng phụ**

- AF-01: Run làm sạch trước migration 151 → hệ thống trả legacy=true, các bước không có mẫu và màn hình nói rõ là thiếu

**Luồng ngoại lệ**

- EX-01: Run không tồn tại hoặc không thuộc doanh nghiệp → 404

### UC-DATA-05 · Theo dõi lịch sử pipeline

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Biết file nào đã chạy, đang ở bước nào, lỗi gì |
| Kích hoạt | Người dùng mở mục Pipelines > Lịch sử chạy |
| Điều kiện trước | Đã đăng nhập |
| Kết quả sau | Không đổi dữ liệu |
| Yêu cầu | FR-DATA-017, FR-DATA-018 |
| Màn hình | `/p2/pipelines`, `/p2/pipelines/[id]` |

**Luồng chính**

1. Màn hình gọi GET /pipelines?limit=50
2. Hệ thống trả các run mới nhất kèm cursor trang kế
3. Người dùng bấm một run; trang /p2/pipelines/[id] đọc trạng thái run và chuyển tới đúng bước của wizard

**Luồng phụ**

- AF-01: Người dùng bấm tải thêm → màn hình gọi lại với cursor
- AF-02: Run ở failed → dòng hiện error_message của run

**Luồng ngoại lệ**

- EX-01: Giá trị status lọc không hợp lệ → 400
- EX-02: Cursor sai định dạng → 400

### UC-DATA-06 · Khám phá dữ liệu ba tầng

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Xem doanh nghiệp đang có dữ liệu gì ở Bronze, Silver, Gold và nguồn gốc của nó |
| Kích hoạt | Người dùng mở mục Dữ liệu > Khám phá |
| Điều kiện trước | Đã đăng nhập |
| Kết quả sau | Không đổi dữ liệu |
| Yêu cầu | FR-DATA-019, FR-DATA-020, FR-DATA-021, FR-DATA-023 |
| Màn hình | `/p2/data`, `/p2/data/bronze`, `/p2/data/silver`, `/p2/data/gold` |

**Luồng chính**

1. Màn hình gọi GET /data/explorer và hiện 3 thẻ Bronze, Silver, Gold cùng hoạt động gần nhất
2. Người dùng mở Bronze hoặc Silver; màn hình gọi danh sách file/dataset có phân trang
3. Người dùng bấm xem mẫu; hệ thống trả tối đa 200 dòng của file
4. Người dùng bấm truy vết; màn hình gọi GET /data/lineage và hiện đường đi Bronze, Silver, Gold của file

**Luồng phụ**

- AF-01: Người dùng mở Gold → màn hình gọi GET /data/gold/customers, lọc được theo đã xử lý/chưa xử lý
- AF-02: File chưa làm sạch → phần Silver của truy vết trả null

**Luồng ngoại lệ**

- EX-01: file_id không thuộc doanh nghiệp → 404
- EX-02: Doanh nghiệp chưa có dữ liệu → các thẻ hiện số 0 và lối tắt tới /p2/pipelines/new

### UC-DATA-07 · Tải Silver hoặc Gold về máy

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Dùng dữ liệu đã sạch trong công cụ khác |
| Kích hoạt | Người dùng bấm tải CSV hoặc Parquet trên màn Silver hoặc Gold |
| Điều kiện trước | Dataset Silver đã được làm sạch, hoặc doanh nghiệp đã có gold_features |
| Kết quả sau | Trình duyệt nhận file; dữ liệu trong hệ thống không đổi |
| Yêu cầu | FR-DATA-022 |
| Màn hình | `/p2/data/silver`, `/p2/data/gold` |

**Luồng chính**

1. Người dùng chọn định dạng csv hoặc parquet
2. Hệ thống đếm số dòng, lập danh sách cột từ canonical_schemas và mẫu khoá Silver
3. Hệ thống kiểm tra cột khai kiểu số/ngày có giá trị không khớp hay không
4. Hệ thống stream file theo lô 50.000 dòng về trình duyệt

**Luồng phụ**

- AF-01: Có cột không khớp kiểu → cột bị hạ về chuỗi và tên cột nằm trong header X-Kaori-Export-Demoted
- AF-02: Tải Gold với bộ lọc actioned → file chỉ gồm khách hàng khớp bộ lọc

**Luồng ngoại lệ**

- EX-01: Dataset chưa từng làm sạch hoặc không thuộc doanh nghiệp → 404
- EX-02: Số dòng vượt KAORI_EXPORT_MAX_ROWS → 413 kèm hướng dẫn chia nhỏ

### UC-DATA-08 · Đóng run làm sạch mồ côi

| Mục | Nội dung |
|---|---|
| Tác nhân | Hệ thống |
| Mục tiêu | Không để người dùng chờ vô hạn khi tiến trình làm sạch chết đột ngột |
| Kích hoạt | Dịch vụ data-pipeline khởi động và sau đó mỗi PIPELINE_WATCHDOG_INTERVAL_S giây (mặc định 300) |
| Điều kiện trước | Migration 150 đã áp dụng (có trạng thái cleaning và cột cleaning_started_at) |
| Kết quả sau | Mọi run cleaning quá ngưỡng chuyển sang failed kèm thông báo; Bronze giữ nguyên |
| Yêu cầu | FR-DATA-024 |
| Màn hình | `/p2/pipelines` |

**Luồng chính**

1. Watchdog mở kết nối xuyên tenant
2. Watchdog cập nhật các run cleaning có cleaning_started_at cũ hơn ngưỡng sang failed kèm thông báo tiếng Việt
3. Watchdog ghi log số run đã đóng và chờ chu kỳ kế tiếp

**Luồng phụ**

- AF-01: Không có run quá ngưỡng → không làm gì

**Luồng ngoại lệ**

- EX-01: Lượt quét lỗi → ghi cảnh báo và thử lại ở chu kỳ sau, vòng lặp không dừng

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-DATA-1 | `/p2/pipelines` | Lịch sử chạy pipeline | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-2 | `/p2/pipelines/new` | Tạo pipeline mới | MANAGER, OPERATOR, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-3 | `/p2/pipelines/new/upload` | Bước 1 — Tải file | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-DATA-4 | `/p2/pipelines/[id]` | Điều hướng wizard theo trạng thái | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-5 | `/p2/pipelines/[id]/step-1-upload` | Bước 1 — Tóm tắt file đã tải | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-6 | `/p2/pipelines/[id]/step-2-columns` | Bước 2 — Xác nhận cột | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-DATA-7 | `/p2/pipelines/[id]/step-3-clean` | Bước 3 — Làm sạch | MANAGER, OPERATOR, ANALYST | Đã nối API | 3 |
| SRD-DATA-8 | `/p2/pipelines/[id]/step-4-analyze` | Bước 4 — Chọn phân tích | MANAGER, OPERATOR, ANALYST | Đã nối API | 2 |
| SRD-DATA-9 | `/p2/pipelines/[id]/step-5-results` | Bước 5 — Kết quả | MANAGER, OPERATOR, ANALYST, VIEWER | Nối một phần | 2 |
| SRD-DATA-10 | `/p2/pipelines/[id]/lineage` | Dấu vết làm sạch | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-11 | `/p2/data` | Khám phá dữ liệu | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DATA-12 | `/p2/data/bronze` | Bronze — file gốc | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-DATA-13 | `/p2/data/silver` | Silver — dữ liệu đã sạch | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 4 |
| SRD-DATA-14 | `/p2/data/gold` | Gold — theo khách hàng | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-DATA-15 | `/p2/auto-db` | Auto DB — trung tâm | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-16 | `/p2/auto-db/schema-suggestion` | Auto DB — đề xuất lược đồ | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-17 | `/p2/auto-db/form-generate` | Auto DB — sinh form | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DATA-18 | `/p2/auto-db/quality-trend` | Auto DB — xu hướng chất lượng | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
Đặc tả từng màn hình: [SRD-DATA](SRD-DATA.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-DATA-001 | Tải file dữ liệu bảng | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-002 | Upload nền và poll trạng thái | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-003 | Chống trùng file bằng SHA-256 | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-004 | Lưu Bronze theo từng sheet | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-005 | Nhận diện cột ba bước | Đã có | UC-DATA-02 | `/p2/pipelines/[id]/step-2-columns` | 6 |
| FR-DATA-006 | Từ vựng trường chuẩn | Đã có | UC-DATA-02 | `/p2/pipelines/[id]/step-2-columns` | 6 |
| FR-DATA-007 | Xác nhận và ghi đè ánh xạ | Đã có | UC-DATA-02 | `/p2/pipelines/[id]/step-2-columns` | 6 |
| FR-DATA-008 | Gợi ý luật làm sạch | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-009 | Áp luật và ghi Silver | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-010 | Làm sạch có canh bộ nhớ | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-011 | Scorecard chất lượng 7 chiều | Một phần | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-012 | Kiểm tra thiên lệch đại diện | Một phần | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-013 | Cổng chất lượng trước Gold | Chưa có | **chưa có use case** | — | — |
| FR-DATA-014 | Che PII ở tầng Silver | Chưa có | **chưa có use case** | — | — |
| FR-DATA-015 | Dấu vết làm sạch từng luật | Đã có | UC-DATA-04 | `/p2/pipelines/[id]/lineage` | 3 |
| FR-DATA-016 | Tổng hợp Gold theo khách hàng | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-017 | Lịch sử lần chạy pipeline | Đã có | UC-DATA-05 | `/p2/pipelines`<br>`/p2/pipelines/[id]` | 5 |
| FR-DATA-018 | Luồng trạng thái thời gian thực | Một phần | UC-DATA-05 | `/p2/pipelines`<br>`/p2/pipelines/[id]` | 5 |
| FR-DATA-019 | Tổng quan ba tầng dữ liệu | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-020 | Duyệt Bronze và Silver | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-021 | Duyệt Gold theo khách hàng | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-022 | Tải Silver và Gold về máy | Đã có | UC-DATA-07 | `/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-023 | Truy vết file qua ba tầng | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-024 | Đóng run làm sạch mồ côi | Đã có | UC-DATA-08 | `/p2/pipelines` | 3 |
| FR-DATA-025 | Auto Database Design | Chưa có | **chưa có use case** | — | — |
