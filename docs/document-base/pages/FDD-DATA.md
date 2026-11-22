---
code: FDD-DATA
title: "Thiết kế chức năng: Dữ liệu và pipeline"
doc_type: fdd
version: 0.3.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/DATA.json
hash: sha256:65c0efb63212058415528414d72dbdbca26321a0a8e6b563ccb203cc6cc38fd5
---

# Thiết kế chức năng: Dữ liệu và pipeline

| Mục | Nội dung |
|---|---|
| Phân hệ | Dữ liệu và pipeline (DATA) · Data & Pipeline |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-DATA](PRD-DATA.md) · [SRD-DATA](SRD-DATA.md) · [ENT-DATA](ENT-DATA.md) · [API-DATA](API-DATA.md) · [TC-DATA](TC-DATA.md) |

## 1. Mục đích và phạm vi

Phân hệ nhận file dữ liệu bảng của doanh nghiệp, lưu bản gốc ở Bronze, nhận diện cột, làm sạch thành Silver, chấm điểm chất lượng và tổng hợp Gold. Người dùng đi qua wizard 5 bước, xem lại lịch sử chạy, dấu vết làm sạch và tải dữ liệu đã sạch về máy.

Doanh nghiệp vừa và nhỏ thường giữ dữ liệu trong Excel/CSV với tên cột, định dạng ngày và số tiền không thống nhất, và không có data engineer. Phân hệ này biến các file đó thành dữ liệu có cấu trúc, truy vết được, mà người dùng không phải viết code. Bản gốc được giữ nguyên ở Bronze để luôn chạy lại được; mọi thay đổi khi làm sạch đều có dấu vết theo từng luật. Dữ liệu Silver và Gold do phân hệ này tạo ra là đầu vào của phân tích, insight và chỉ số North Star.

**Trong phạm vi**

- Tải file dữ liệu bảng (Excel, CSV, TSV, ODS, ZIP, TXT, SQL) qua POST /upload, xử lý nền và poll trạng thái
- Lưu Bronze append-only theo từng sheet, chống trùng file bằng SHA-256 trong phạm vi một doanh nghiệp
- Nhận diện cột 3 bước (khớp chính xác, khớp mờ, LLM dự phòng) và cho người dùng xác nhận, ghi đè ánh xạ
- Gợi ý và áp luật làm sạch (UNIVERSAL, BY_TYPE, BY_PURPOSE) để ghi Silver
- Scorecard chất lượng 7 chiều và kiểm tra thiên lệch đại diện ở bước làm sạch
- Tổng hợp Gold theo khách hàng (gold_features, gold_aggregates) sau sự kiện silver.complete
- Dấu vết làm sạch từng luật và truy vết một file từ Bronze qua Silver tới Gold
- Tải Silver và Gold về máy dạng CSV hoặc Parquet
- Data Explorer: tổng quan 3 tầng, duyệt Bronze, Silver, Gold kèm xem mẫu
- Lịch sử lần chạy pipeline và wizard 5 bước (màn hình bước 1–5)
- Watchdog đóng các run làm sạch bị mồ côi

**Ngoài phạm vi**

- Engine phân tích chạy ở bước 4–5 của wizard (mẫu thống kê, churn, clustering) — thuộc phân hệ ANALYSIS; ở đây chỉ có màn hình wizard
- Tài liệu phi cấu trúc (pdf, docx, ảnh, pptx, md) — chỉ nhận qua thẻ workflow hoặc Kho tài liệu, thuộc phân hệ tài liệu
- Connector Process Mining (Gmail/Outlook, Calendar, Slack/Teams, SharePoint, webhook) trong services/data-pipeline/routers/process_mining.py — thuộc phân hệ Process Mining
- Auto Database Design (FR-ENT-09): 4 màn hình /p2/auto-db là mockup, không có endpoint backend, đã gỡ khỏi sidebar
- Quản lý nguồn dữ liệu (CRUD data_sources) — chưa có endpoint hay màn hình riêng; nguồn mặc định được tạo cùng phòng ban
- Silver trên ClickHouse và Bronze trên MinIO theo ADR-0012 — hạ tầng chưa bật; Bronze/Silver hiện là bảng bronze_rows/silver_rows trong Postgres
- Upload chia khúc, tiếp tục khi rớt mạng (mô tả trong PIPELINE_UNIFIED) — chưa có trong mã nguồn
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Mở trang tạo pipeline, đọc 5 bước và bấm bắt đầu | `/p2/pipelines/new` |
| 2 | Người dùng | Kéo thả một hoặc nhiều file; mỗi file được gửi thành một request riêng | `/p2/pipelines/new/upload` |
| 3 | Hệ thống | Kiểm tra đuôi file và kích thước, tính SHA-256, dùng lại run cũ nếu trùng, nếu không trả 202 và ingest nền vào Bronze | UC-DATA-01 |
| 4 | Hệ thống | Lấy mẫu 200 dòng mỗi sheet, ánh xạ cột về trường chuẩn kèm độ tin cậy, ghi decision_audit_log | UC-DATA-02 |
| 5 | Người dùng | Trả lời 'Đây là thông tin gì?' cho từng cột, sửa đề xuất sai rồi xác nhận | `/p2/pipelines/[id]/step-2-columns` |
| 6 | Hệ thống | Liệt kê luật làm sạch áp dụng được theo kiểu cột và mục đích sheet, kèm số đo thật cho luật ngoại lai và luật thành tiền | UC-DATA-03 |
| 7 | Người dùng | Chọn luật và bấm áp dụng | `/p2/pipelines/[id]/step-3-clean` |
| 8 | Hệ thống | Áp luật theo từng file, ghi Silver theo lô, chấm scorecard 7 chiều, ghi audit từng luật, đặt trạng thái silver_complete | UC-DATA-03 |
| 9 | Hệ thống | Phát kaori.pipeline.silver.complete; consumer Gold tính lại gold_features và gold_aggregates của doanh nghiệp | UC-DATA-03 |
| 10 | Người dùng | Chọn mẫu phân tích và xem kết quả (engine thuộc phân hệ ANALYSIS) | `/p2/pipelines/[id]/step-4-analyze` |
| 11 | Người dùng | Xem dấu vết làm sạch, duyệt dữ liệu 3 tầng hoặc tải Silver/Gold về máy | UC-DATA-07 |

```mermaid
flowchart TB
    s1["1. Người dùng: Mở trang tạo pipeline, đọc 5 bước và bấm bắt đầu"]
    s2["2. Người dùng: Kéo thả một hoặc nhiều file  mỗi file được gửi thành một r"]
    s3["3. Hệ thống: Kiểm tra đuôi file và kích thước, tính SHA-256, dùng lại run"]
    s4["4. Hệ thống: Lấy mẫu 200 dòng mỗi sheet, ánh xạ cột về trường chuẩn kèm đ"]
    s5["5. Người dùng: Trả lời 'Đây là thông tin gì?' cho từng cột, sửa đề xuất s"]
    s6["6. Hệ thống: Liệt kê luật làm sạch áp dụng được theo kiểu cột và mục đích"]
    s7["7. Người dùng: Chọn luật và bấm áp dụng"]
    s8["8. Hệ thống: Áp luật theo từng file, ghi Silver theo lô, chấm scorecard 7"]
    s9["9. Hệ thống: Phát kaori.pipeline.silver.complete  consumer Gold tính lại "]
    s10["10. Người dùng: Chọn mẫu phân tích và xem kết quả  engine thuộc phân hệ AN"]
    s11["11. Người dùng: Xem dấu vết làm sạch, duyệt dữ liệu 3 tầng hoặc tải Silver"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
    s8 --> s9
    s9 --> s10
    s10 --> s11
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Tải file, xác nhận ánh xạ cột, chọn luật làm sạch, xem lịch sử chạy, dấu vết làm sạch, duyệt và tải Bronze/Silver/Gold |
| `OPERATOR` | Tải file, xác nhận ánh xạ cột, chọn áp dụng hoặc bỏ qua từng luật làm sạch (theo URD) |
| `ANALYST` | Như OPERATOR; dùng Data Explorer và tải Silver/Gold để phân tích ngoài hệ thống |
| `VIEWER` | Chỉ xem lịch sử chạy và dữ liệu (theo URD); backend hiện chưa kiểm tra role trên các endpoint của phân hệ |
| `Hệ thống` | Ingest nền, chấm scorecard, phát sự kiện silver.complete, tổng hợp Gold, đóng run làm sạch mồ côi |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-DATA-01 | Bronze là append-only: làm sạch và watchdog không bao giờ sửa hay xoá bronze_files, bronze_rows; mọi biến đổi chỉ ghi sang Silver. | `services/data-pipeline/routers/clean.py` |
| RULE-DATA-02 | Trong một doanh nghiệp, cùng một SHA-256 chỉ có một run chưa failed/cancelled; run failed không chặn việc tải lại cùng file. | `services/data-pipeline/routers/upload.py` |
| RULE-DATA-03 | Doanh nghiệp (tenant) chỉ lấy từ header X-Enterprise-ID do gateway gắn từ JWT, không nhận qua query hay body; mọi truy vấn đi qua acquire_for_tenant để RLS lọc theo tenant. | `services/data-pipeline/routers/enterprise_pipelines.py` |
| RULE-DATA-04 | Đường upload cơ bản chỉ nhận định dạng bảng; tài liệu phi cấu trúc chỉ được nhận khi request gắn bước workflow, thư mục Kho tài liệu hoặc cờ phân tích mẫu. | `services/data-pipeline/routers/upload.py` |
| RULE-DATA-05 | Chỉ được làm sạch khi run ở schema_review, bronze_complete hoặc cleaning_pending và đã có lược đồ; run đang cleaning trả 409, trạng thái khác trả 400. | `POST /clean/apply` |
| RULE-DATA-06 | Luật có safe=false (OUTLIER_FLAG, DEDUP_BY_PHONE, DEDUP_TRANSACTIONS, DERIVE_LINE_TOTAL) không tự áp dụng; chỉ chạy khi người dùng chọn, và OUTLIER_FLAG chỉ được gợi ý khi đo thấy có giá trị cực đoan. | `services/data-pipeline/data_plane/silver/rule_catalog.py` |
| RULE-DATA-07 | Điểm chất lượng tổng = trung bình có trọng số: completeness 25%, validity 20%, uniqueness 15%, consistency 15%, timeliness 10%, accuracy 10%, integrity 5%; chiều không áp dụng được thì trọng số chia lại cho các chiều còn lại; điểm run gộp theo số dòng của từng file. | `services/data-pipeline/data_plane/silver/quality.py` |
| RULE-DATA-08 | Làm sạch lại một run xoá silver_rows cũ của run rồi ghi mới, nhưng giữ audit cũ; mỗi lần làm sạch có apply_id riêng và màn dấu vết chỉ hiện lần mới nhất. | `services/data-pipeline/routers/clean.py` |
| RULE-DATA-09 | Gold chỉ đọc trường chuẩn customer_external_id, date và revenue (hoặc amount), không lùi về cột khác; khách mua trong 90 ngày gần nhất có revenue_at_risk = 0, còn lại = min(giá trị mua trung bình, tổng mua 12 tháng gần nhất). | `services/data-pipeline/data_plane/gold/aggregator.py` |
| RULE-DATA-10 | Tải về quá KAORI_EXPORT_MAX_ROWS dòng (mặc định 2 triệu) trả 413, không cắt bớt âm thầm; cột khai kiểu số/ngày mà dữ liệu không khớp bị hạ về chuỗi cho cả cột và được báo ở header X-Kaori-Export-Demoted. | `services/data-pipeline/data_plane/export.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `pipeline_runs` | 19 | Có | run_id | `enterprise_users`, `enterprises` |
| `bronze_files` | 16 | Có | file_id | `branches`, `data_sources`, `departments`, `enterprises`, `pipeline_runs` |
| `bronze_rows` | 10 | Có | row_id | `branches`, `bronze_files`, `data_sources`, `departments`, `enterprises` |
| `canonical_schemas` | 12 | Có | schema_id | `bronze_files`, `enterprises` |
| `cleaning_rules_applied` | 13 | Có | id | `bronze_files`, `enterprises` |
| `silver_rows` | 13 | Có | row_id | `branches`, `bronze_files`, `bronze_rows`, `data_sources`, `departments`, `enterprises`, `pipeline_runs` |
| `gold_features` | 13 | Có | enterprise_id, customer_external_id | `branches`, `departments`, `enterprises` |
| `gold_aggregates` | 6 | Có | enterprise_id, metric_key | `branches`, `departments`, `enterprises` |
| `data_lineage_edges` | 11 | Có | edge_id | `enterprises` |
| `data_sources` | 9 | Có | source_id | `departments`, `enterprises` |
| `mapping_templates` | 15 | Có | template_id | `data_sources`, `departments`, `enterprises` |
```mermaid
erDiagram
    branches ||--o{ bronze_files : ""
    data_sources ||--o{ bronze_files : ""
    departments ||--o{ bronze_files : ""
    enterprises ||--o{ bronze_files : ""
    pipeline_runs ||--o{ bronze_files : ""
    branches ||--o{ bronze_rows : ""
    bronze_files ||--o{ bronze_rows : ""
    data_sources ||--o{ bronze_rows : ""
    departments ||--o{ bronze_rows : ""
    enterprises ||--o{ bronze_rows : ""
    bronze_files ||--o{ canonical_schemas : ""
    enterprises ||--o{ canonical_schemas : ""
    bronze_files ||--o{ cleaning_rules_applied : ""
    enterprises ||--o{ cleaning_rules_applied : ""
    enterprises ||--o{ data_lineage_edges : ""
    departments ||--o{ data_sources : ""
    enterprises ||--o{ data_sources : ""
    branches ||--o{ gold_aggregates : ""
    departments ||--o{ gold_aggregates : ""
    enterprises ||--o{ gold_aggregates : ""
    branches ||--o{ gold_features : ""
    departments ||--o{ gold_features : ""
    enterprises ||--o{ gold_features : ""
    data_sources ||--o{ mapping_templates : ""
    departments ||--o{ mapping_templates : ""
    enterprises ||--o{ mapping_templates : ""
    enterprise_users ||--o{ pipeline_runs : ""
    enterprises ||--o{ pipeline_runs : ""
    branches ||--o{ silver_rows : ""
    bronze_files ||--o{ silver_rows : ""
    bronze_rows ||--o{ silver_rows : ""
    data_sources ||--o{ silver_rows : ""
    departments ||--o{ silver_rows : ""
    enterprises ||--o{ silver_rows : ""
    pipeline_runs ||--o{ silver_rows : ""
```
Chi tiết từng cột: [ENT-DATA](ENT-DATA.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-DATA-01 | Tải file dữ liệu lên Bronze | OPERATOR | Đưa file Excel/CSV thô vào hệ thống mà không cần code | FR-DATA-001, FR-DATA-002, FR-DATA-003, FR-DATA-004 |
| UC-DATA-02 | Xác nhận ánh xạ cột | OPERATOR | Cho hệ thống biết mỗi cột trong file là thông tin gì | FR-DATA-005, FR-DATA-006, FR-DATA-007 |
| UC-DATA-03 | Làm sạch dữ liệu thành Silver | OPERATOR | Có dữ liệu sạch, đúng kiểu để phân tích | FR-DATA-008, FR-DATA-009, FR-DATA-010, FR-DATA-011, FR-DATA-012, FR-DATA-016 |
| UC-DATA-04 | Xem dấu vết làm sạch | ANALYST | Biết luật nào đã đổi gì trên dữ liệu trước khi tin kết quả | FR-DATA-015 |
| UC-DATA-05 | Theo dõi lịch sử pipeline | MANAGER | Biết file nào đã chạy, đang ở bước nào, lỗi gì | FR-DATA-017, FR-DATA-018 |
| UC-DATA-06 | Khám phá dữ liệu ba tầng | ANALYST | Xem doanh nghiệp đang có dữ liệu gì ở Bronze, Silver, Gold và nguồn gốc của nó | FR-DATA-019, FR-DATA-020, FR-DATA-021, FR-DATA-023 |
| UC-DATA-07 | Tải Silver hoặc Gold về máy | ANALYST | Dùng dữ liệu đã sạch trong công cụ khác | FR-DATA-022 |
| UC-DATA-08 | Đóng run làm sạch mồ côi | Hệ thống | Không để người dùng chờ vô hạn khi tiến trình làm sạch chết đột ngột | FR-DATA-024 |
Luồng chi tiết của từng use case: [PRD-DATA](PRD-DATA.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Auto DB — trung tâm"]
    n1["Auto DB — sinh form"]
    n2["Auto DB — xu hướng chất lượng"]
    n3["Auto DB — đề xuất lược đồ"]
    n4["Khám phá dữ liệu"]
    n5["Bronze — file gốc"]
    n6["Gold — theo khách hàng"]
    n7["Silver — dữ liệu đã sạch"]
    n8["Lịch sử chạy pipeline"]
    n9["Điều hướng wizard theo trạng thái"]
    n10["Dấu vết làm sạch"]
    n11["Bước 1 — Tóm tắt file đã tải"]
    n12["Bước 2 — Xác nhận cột"]
    n13["Bước 3 — Làm sạch"]
    n14["Bước 4 — Chọn phân tích"]
    n15["Bước 5 — Kết quả"]
    n16["Tạo pipeline mới"]
    n17["Bước 1 — Tải file"]
    n0 --> n1
    n0 --> n2
    n0 --> n3
    n4 --> n5
    n4 --> n6
    n4 --> n7
    n8 --> n9
    n9 --> n10
    n9 --> n11
    n9 --> n12
    n9 --> n13
    n9 --> n14
    n9 --> n15
    n8 --> n16
    n16 --> n17
```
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
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-024 | **Dữ liệu chỉ vào được bằng tệp tải lên; chưa nhập được hoá đơn điện tử**<br>Chưa có kết nối trực tiếp tới phần mềm kế toán, bán hàng, quản lý khách hàng của doanh nghiệp. | Trung bình | Thêm cổng `Connector`: mỗi nguồn là một bộ nối đưa dữ liệu vào tầng Bronze theo đúng đường của tệp tải lên. Ưu tiên một: nhập hoá đơn điện tử dạng XML theo định dạng của cơ quan thuế (Nghị định 70/2025/NĐ-CP), vì mọi doanh nghiệp đều có và dữ liệu đã chuẩn hoá. Sau đó nhập qua API và webhook; kết nối theo từng phần mềm kế toán, bán hàng làm theo nhu cầu của khách. | Sau S4 · kaori-pipeline | Đề xuất | Theo tài liệu |
| GAP-034 | **Tầng Silver chưa che dữ liệu cá nhân**<br>Tài liệu kiến trúc mô tả bước che dữ liệu cá nhân ở tầng Silver và mã xuất tệp ghi chú rằng Silver đã được che, nhưng danh mục luật làm sạch không có luật che nào; tệp Silver và Gold tải về có thể chứa dữ liệu cá nhân nguyên văn. | Cao | Bước che dữ liệu cá nhân là bước bắt buộc của pipeline Silver (K-5): nhận diện cột chứa thư điện tử, số điện thoại, số giấy tờ, họ tên theo tên cột và theo mẫu dữ liệu; thay bằng giá trị băm có khoá riêng của tenant để vẫn nối được bảng. Bản gốc chỉ nằm ở tầng Bronze, quyền đọc hạn chế. Tệp xuất chỉ chứa dữ liệu đã che, trừ khi người có quyền yêu cầu bản không che và việc đó được ghi kiểm toán. | S4 · kaori-pipeline | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-035 | **Chưa có quản trị dữ liệu**<br>Hệ thống có nạp, làm sạch, chấm chất lượng và dấu vết làm sạch từng luật, nhưng chưa có danh mục tập dữ liệu, chủ sở hữu, phân loại mức nhạy cảm, lịch sử chất lượng hay thời hạn lưu. | Cao | Danh mục dữ liệu trong `kaori-pipeline`: mỗi tập dữ liệu có chủ sở hữu (một người dùng), mức nhạy cảm (công khai, nội bộ, mật, dữ liệu cá nhân), điểm chất lượng theo từng lần nạp, nguồn gốc nối với dấu vết làm sạch đã có, thời hạn lưu và việc định kỳ xoá khi hết hạn. Mức nhạy cảm quyết định quyền xem và việc che dữ liệu. Thiết kế các trường để ánh xạ được sang khung trưởng thành quản trị dữ liệu quốc gia khi ban hành. | S4 và sau S4 · kaori-pipeline | Đề xuất | Theo tài liệu |
## 10. Câu hỏi mở

- URD ghi VIEWER bị 403 khi tải file hoặc sửa ánh xạ, OPERATOR chỉ được Apply/Skip luật; backend hiện không kiểm tra role trên bất kỳ endpoint nào của phân hệ. Bản xây lại có áp phân quyền này không, và theo role hay theo permission claim?
- URD và CLAUDE.md yêu cầu cổng chất lượng Silver ≥ 80% trước khi lên Gold; mã hiện tại luôn phát silver.complete bất kể điểm. Có giữ cổng này không, ngưỡng theo tenant hay cố định?
- URD cho phép file tới 500 MB (gói ENT MID); mã giới hạn theo UPLOAD_MAX_SIZE_MB, mặc định 100 MB, không phân biệt gói. Trần đúng là bao nhiêu và có theo gói cước không?
- Không đoạn mã nào ghi trạng thái analysis_complete (hay analyzing) vào pipeline_runs, trong khi màn điều hướng wizard, dashboard và bộ lọc ?status= đều dựa vào nó; bộ lọc của GET /pipelines cũng chưa nhận cleaning và unstructured_pending. Vòng đời trạng thái chuẩn của một run gồm những gì?
- Báo cáo bias (EU AI Act Art 10, K-26) được tính nhưng không lưu và không hiển thị. Cần lưu ở đâu và ai là người xem?
- Auto Database Design (FR-ENT-09) có còn trong phạm vi không? Nếu không, 4 trang /p2/auto-db nên xoá.
- Nút tải CSV kết quả ở bước 5 và luồng SSE ở màn lịch sử chạy trỏ tới endpoint chưa tồn tại — làm tiếp hay gỡ khỏi giao diện?
