---
code: TC-DATA
title: "Ca kiểm thử: Dữ liệu và pipeline"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/DATA.json
hash: sha256:98b18e4c5b8996e950b18be9d48269e5a850890862d7f8b388feb299e49f80a4
---

# Ca kiểm thử: Dữ liệu và pipeline

| Mục | Nội dung |
|---|---|
| Phân hệ | Dữ liệu và pipeline (DATA) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-DATA](PRD-DATA.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-DATA-01 · Tải file dữ liệu lên Bronze

Điều kiện trước: Đã đăng nhập; doanh nghiệp có phòng ban và nguồn mặc định

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-01-MAIN | Luồng chính | Người dùng chọn một hoặc nhiều file trên /p2/pipelines/new/upload → Trình duyệt tính SHA-256 để báo trước khả năng trùng và gửi từng file bằng POST /upload → Hệ thống kiểm tra đuôi file, kích thước, tính lại SHA-256 và tra run cũ cùng hash → Hệ thống trả 202 kèm run_id và ingest file ở tác vụ nền → Màn hình poll GET /upload/{run_id}/status đến khi run đạt bronze_complete → Người dùng bấm tiếp tục sang bước 2 của run vừa tạo | Có một pipeline_run ở bronze_complete, dữ liệu gốc nằm trong bronze_files và bronze_rows |
| TC-DATA-01-AF01 | Luồng phụ | File trùng hash với run cũ còn hợp lệ | hệ thống trả 200 với is_duplicate=true, màn hình đánh dấu 'trùng' và dẫn tới run cũ |
| TC-DATA-01-AF02 | Luồng phụ | Request gắn bước workflow hoặc thư mục Kho tài liệu | hệ thống ingest đồng bộ và trả kết quả ngay (luồng của phân hệ tài liệu) |
| TC-DATA-01-EX01 | Ngoại lệ | Đuôi file không hỗ trợ | 400 kèm danh sách đuôi được nhận |
| TC-DATA-01-EX02 | Ngoại lệ | File vượt UPLOAD_MAX_SIZE_MB | 400, thông báo trần và hướng dẫn chia nhỏ file |
| TC-DATA-01-EX03 | Ngoại lệ | Ingest nền lỗi | run chuyển failed kèm error_message, màn hình hiện lỗi thay vì quay mãi |

### UC-DATA-02 · Xác nhận ánh xạ cột

Điều kiện trước: Run đã có dữ liệu Bronze

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-02-MAIN | Luồng chính | Màn hình gọi GET /schema/fields để lấy danh sách trường chuẩn → Màn hình gọi POST /schema; hệ thống lấy mẫu 200 dòng mỗi sheet và ánh xạ cột theo 3 bước → Hệ thống lưu ánh xạ tự động và ghi decision_audit_log → Người dùng xem từng cột theo nhóm cần xác nhận, kiểm tra nhanh, đã chuẩn và chọn lại trường nếu đề xuất sai → Người dùng bấm xác nhận; màn hình gọi POST /schema/confirm với các ánh xạ ghi đè | canonical_schemas có ánh xạ cho mọi cột; run ở schema_review |
| TC-DATA-02-AF01 | Luồng phụ | Người dùng bấm 'Xác nhận tất cả đề xuất AI' | gửi danh sách ghi đè rỗng, hệ thống giữ ánh xạ tự động |
| TC-DATA-02-AF02 | Luồng phụ | LLM dự phòng tắt hoặc hết ngân sách 12 giây | cột chưa khớp giữ tên gốc và nằm trong nhóm cần xác nhận |
| TC-DATA-02-EX01 | Ngoại lệ | Run đã ở silver_complete hoặc analysis_complete (file trùng) | 400, thông báo dùng lại kết quả đã làm sạch |
| TC-DATA-02-EX02 | Ngoại lệ | Run chưa xong bước tải | 400, thông báo cần hoàn tất tải dữ liệu |
| TC-DATA-02-EX03 | Ngoại lệ | Run không thuộc doanh nghiệp | 404 |

### UC-DATA-03 · Làm sạch dữ liệu thành Silver

Điều kiện trước: Run có lược đồ trong canonical_schemas và ở trạng thái cho phép làm sạch

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-03-MAIN | Luồng chính | Màn hình gọi POST /clean/suggestions; hệ thống trả các luật áp dụng được → Màn hình chọn sẵn luật an toàn và luật được gợi ý; người dùng bật/tắt từng luật → Người dùng bấm áp dụng; màn hình gọi POST /clean/apply và nhận 202 → Hệ thống đặt run sang cleaning, áp luật theo từng file và ghi Silver theo lô → Hệ thống chấm scorecard, ghi audit từng luật kèm mẫu trước/sau, đặt run sang silver_complete → Màn hình poll GET /upload/{run_id}/status và chuyển người dùng sang bước 4 | silver_rows có dữ liệu sạch; run ở silver_complete với quality_score; cleaning_rules_applied có audit; sự kiện silver.complete đã phát |
| TC-DATA-03-AF01 | Luồng phụ | Người dùng mở 'Dấu vết làm sạch' sau khi xong | chuyển tới /p2/pipelines/[id]/lineage |
| TC-DATA-03-AF02 | Luồng phụ | Làm sạch lại cùng run | hệ thống xoá Silver cũ, ghi lại và tạo apply_id mới |
| TC-DATA-03-EX01 | Ngoại lệ | Chưa có lược đồ | 400 'confirm schema first' |
| TC-DATA-03-EX02 | Ngoại lệ | Run đang cleaning | 409, thông báo đang chạy |
| TC-DATA-03-EX03 | Ngoại lệ | Tác vụ nền lỗi | run failed kèm error_message |
| TC-DATA-03-EX04 | Ngoại lệ | Tiến trình bị kill giữa chừng | watchdog đóng run sau ngưỡng (UC-DATA-08) |

### UC-DATA-04 · Xem dấu vết làm sạch

Điều kiện trước: Run đã được làm sạch ít nhất một lần

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-04-MAIN | Luồng chính | Màn hình gọi GET /pipelines/{run_id}/lineage → Hệ thống lấy lần làm sạch mới nhất theo apply_id và trả các bước theo thứ tự chạy → Màn hình hiện tổng số bước, số luật, số dòng bị chạm, thời gian, và từng bước kèm mẫu trước/sau | Không đổi dữ liệu |
| TC-DATA-04-AF01 | Luồng phụ | Run làm sạch trước migration 151 | hệ thống trả legacy=true, các bước không có mẫu và màn hình nói rõ là thiếu |
| TC-DATA-04-EX01 | Ngoại lệ | Run không tồn tại hoặc không thuộc doanh nghiệp | 404 |

### UC-DATA-05 · Theo dõi lịch sử pipeline

Điều kiện trước: Đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-05-MAIN | Luồng chính | Màn hình gọi GET /pipelines?limit=50 → Hệ thống trả các run mới nhất kèm cursor trang kế → Người dùng bấm một run; trang /p2/pipelines/[id] đọc trạng thái run và chuyển tới đúng bước của wizard | Không đổi dữ liệu |
| TC-DATA-05-AF01 | Luồng phụ | Người dùng bấm tải thêm | màn hình gọi lại với cursor |
| TC-DATA-05-AF02 | Luồng phụ | Run ở failed | dòng hiện error_message của run |
| TC-DATA-05-EX01 | Ngoại lệ | Giá trị status lọc không hợp lệ | 400 |
| TC-DATA-05-EX02 | Ngoại lệ | Cursor sai định dạng | 400 |

### UC-DATA-06 · Khám phá dữ liệu ba tầng

Điều kiện trước: Đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-06-MAIN | Luồng chính | Màn hình gọi GET /data/explorer và hiện 3 thẻ Bronze, Silver, Gold cùng hoạt động gần nhất → Người dùng mở Bronze hoặc Silver; màn hình gọi danh sách file/dataset có phân trang → Người dùng bấm xem mẫu; hệ thống trả tối đa 200 dòng của file → Người dùng bấm truy vết; màn hình gọi GET /data/lineage và hiện đường đi Bronze, Silver, Gold của file | Không đổi dữ liệu |
| TC-DATA-06-AF01 | Luồng phụ | Người dùng mở Gold | màn hình gọi GET /data/gold/customers, lọc được theo đã xử lý/chưa xử lý |
| TC-DATA-06-AF02 | Luồng phụ | File chưa làm sạch | phần Silver của truy vết trả null |
| TC-DATA-06-EX01 | Ngoại lệ | file_id không thuộc doanh nghiệp | 404 |
| TC-DATA-06-EX02 | Ngoại lệ | Doanh nghiệp chưa có dữ liệu | các thẻ hiện số 0 và lối tắt tới /p2/pipelines/new |

### UC-DATA-07 · Tải Silver hoặc Gold về máy

Điều kiện trước: Dataset Silver đã được làm sạch, hoặc doanh nghiệp đã có gold_features

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-07-MAIN | Luồng chính | Người dùng chọn định dạng csv hoặc parquet → Hệ thống đếm số dòng, lập danh sách cột từ canonical_schemas và mẫu khoá Silver → Hệ thống kiểm tra cột khai kiểu số/ngày có giá trị không khớp hay không → Hệ thống stream file theo lô 50.000 dòng về trình duyệt | Trình duyệt nhận file; dữ liệu trong hệ thống không đổi |
| TC-DATA-07-AF01 | Luồng phụ | Có cột không khớp kiểu | cột bị hạ về chuỗi và tên cột nằm trong header X-Kaori-Export-Demoted |
| TC-DATA-07-AF02 | Luồng phụ | Tải Gold với bộ lọc actioned | file chỉ gồm khách hàng khớp bộ lọc |
| TC-DATA-07-EX01 | Ngoại lệ | Dataset chưa từng làm sạch hoặc không thuộc doanh nghiệp | 404 |
| TC-DATA-07-EX02 | Ngoại lệ | Số dòng vượt KAORI_EXPORT_MAX_ROWS | 413 kèm hướng dẫn chia nhỏ |

### UC-DATA-08 · Đóng run làm sạch mồ côi

Điều kiện trước: Migration 150 đã áp dụng (có trạng thái cleaning và cột cleaning_started_at)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DATA-08-MAIN | Luồng chính | Watchdog mở kết nối xuyên tenant → Watchdog cập nhật các run cleaning có cleaning_started_at cũ hơn ngưỡng sang failed kèm thông báo tiếng Việt → Watchdog ghi log số run đã đóng và chờ chu kỳ kế tiếp | Mọi run cleaning quá ngưỡng chuyển sang failed kèm thông báo; Bronze giữ nguyên |
| TC-DATA-08-AF01 | Luồng phụ | Không có run quá ngưỡng | không làm gì |
| TC-DATA-08-EX01 | Ngoại lệ | Lượt quét lỗi | ghi cảnh báo và thử lại ở chu kỳ sau, vòng lặp không dừng |
