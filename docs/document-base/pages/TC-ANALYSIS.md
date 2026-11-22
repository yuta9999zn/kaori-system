---
code: TC-ANALYSIS
title: "Ca kiểm thử: Phân tích và insight"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/ANALYSIS.json
hash: sha256:8ef470a4225ba6e63f5b0e76e96c1a8234e30b14f34352d8ac9315519a586120
---

# Ca kiểm thử: Phân tích và insight

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích và insight (ANALYSIS) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-ANALYSIS](PRD-ANALYSIS.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-ANALYSIS-01 · Chạy phân tích theo mẫu

Điều kiện trước: Run có dữ liệu bảng ở Silver

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-01-MAIN | Luồng chính | Màn hình gọi GET /analytics/templates?run_id= để lấy mẫu kèm cờ đủ điều kiện và form tham số → Người dùng chọn mẫu, chỉnh cột chỉ tiêu, cột thời gian, cột nhóm nếu cần → Người dùng bấm chạy; màn hình gọi POST /analytics/runs và nhận analysis_run_id → Hệ thống nạp Silver một lần, chạy các mẫu đồng thời và ghi kết quả từng mẫu → Hệ thống gọi LLM viết nhận xét từng mẫu và tổng quan → Màn hình bước 5 poll GET /analytics/runs/{analysis_run_id} và hiển thị kết quả | analysis_runs ở done hoặc error; analysis_results có một dòng cho mỗi mẫu |
| TC-ANALYSIS-01-AF01 | Luồng phụ | Người dùng bật AI ngoài ở bước 4 | cờ consent_external đi theo cấu hình lần chạy tới các lần gọi nhận xét |
| TC-ANALYSIS-01-AF02 | Luồng phụ | Người dùng để trống tham số cột | engine tự chọn cột và ghi nguồn chọn là heuristic trong kết quả |
| TC-ANALYSIS-01-AF03 | Luồng phụ | LLM lỗi hoặc quá thời gian | khối nhận xét hiện thông báo tạm chưa khả dụng, số liệu vẫn đầy đủ |
| TC-ANALYSIS-01-EX01 | Ngoại lệ | Danh sách mẫu rỗng | 400 |
| TC-ANALYSIS-01-EX02 | Ngoại lệ | Pipeline run không thuộc doanh nghiệp | 404 |
| TC-ANALYSIS-01-EX03 | Ngoại lệ | Nguồn không có dữ liệu bảng ở Silver (ví dụ tài liệu văn bản) | lần chạy error kèm giải thích |
| TC-ANALYSIS-01-EX04 | Ngoại lệ | Worker dừng đột ngột | watchdog chuyển lần chạy sang error sau ngưỡng |

### UC-ANALYSIS-02 · Kiểm chứng mô hình dự báo rời bỏ

Điều kiện trước: Dữ liệu có mã khách hàng, cột ngày và đủ lịch sử để backtest

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-02-MAIN | Luồng chính | Engine tính điểm RFM và gắn nhãn nguy cơ Cao, Trung bình, Thấp cho từng khách → Engine cắt dữ liệu thành hai cửa sổ, học ở cửa sổ đầu và kiểm chứng ở cửa sổ sau → Engine so AUC của ML với RFM trên cùng tập kiểm chứng và chọn cách dùng → Engine ghi khối model_report gồm chỉ số của cả hai cách, các mốc ngày và ghi chú tin cậy → Màn hình hiện khối 'Kiểm chứng mô hình' với cách đang dùng và mức gấp mấy lần đoán bừa | Không đổi dữ liệu |
| TC-ANALYSIS-02-AF01 | Luồng phụ | ML thắng RFM đủ ngưỡng | hệ thống huấn luyện lại trên cửa sổ mới nhất và xếp nguy cơ theo xác suất ML |
| TC-ANALYSIS-02-AF02 | Luồng phụ | AUC tốt nhất dưới ngưỡng tin cậy | ghi chú nói rõ dữ liệu chưa đủ tín hiệu, nhóm nguy cơ chỉ để tham khảo |
| TC-ANALYSIS-02-EX01 | Ngoại lệ | Lịch sử quá ngắn, quá ít khách hoặc mọi khách cùng một kết cục | báo declined kèm lý do, giữ RFM |
| TC-ANALYSIS-02-EX02 | Ngoại lệ | Lần chạy cũ không có đủ trường trong model_report | khối hiện ghi chú cần chạy lại |

### UC-ANALYSIS-03 · Chạy phân tích trung cấp theo khung

Điều kiện trước: Doanh nghiệp có ít nhất 2 nguồn Silver hoặc Gold

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-03-MAIN | Luồng chính | Màn hình gọi GET /analysis/sources để liệt kê nguồn Silver và Gold → Người dùng chọn 2–5 nguồn, một khung và nhập câu hỏi → Màn hình gọi POST /analysis/runs với tier intermediate và nhận run_id → Hệ thống gọi LLM với nhãn các nguồn và schema của khung, lưu nội dung và nhận xét → Trang chi tiết poll GET /analysis/runs/{run_id} và hiển thị khung kết quả | analysis_runs có một lần chạy tier intermediate ở done hoặc error |
| TC-ANALYSIS-03-AF01 | Luồng phụ | Một tầng dữ liệu không liệt kê được | danh sách vẫn trả tầng còn lại kèm cảnh báo |
| TC-ANALYSIS-03-AF02 | Luồng phụ | Tầng basic | người dùng chọn một pipeline run và danh sách mẫu, hệ thống chạy như UC-ANALYSIS-01 |
| TC-ANALYSIS-03-EX01 | Ngoại lệ | Thiếu khung, thiếu câu hỏi hoặc số nguồn ngoài khoảng 2–5 | 400 |
| TC-ANALYSIS-03-EX02 | Ngoại lệ | LLM lỗi | lần chạy chuyển error, trang chi tiết hiện lý do |

### UC-ANALYSIS-04 · Chạy và duyệt phân tích nâng cao

Điều kiện trước: Người dùng đồng ý dùng AI ngoài cho lần chạy này

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-04-MAIN | Luồng chính | Màn hình gọi GET /analysis/cross-workspaces, GET /analysis/quota/external-ai và GET /analysis/sources → Người dùng chọn nguồn, khung, nhập câu hỏi và bật đồng ý AI ngoài → Màn hình gọi POST /analysis/runs với tier advanced → Hệ thống kiểm tra cài đặt đồng ý AI ngoài của tenant để quyết định có cần duyệt → MANAGER mở chi tiết lần chạy và bấm duyệt; màn hình gọi POST /analysis/runs/{run_id}/approve → Hệ thống bắt đầu chạy và trang chi tiết poll tới khi xong | Lần chạy tier advanced ở awaiting_approval, done hoặc error; người duyệt và thời điểm duyệt được lưu |
| TC-ANALYSIS-04-AF01 | Luồng phụ | Tenant đã bật đồng ý AI ngoài ở cấp doanh nghiệp | lần chạy vào hàng đợi ngay, không cần duyệt |
| TC-ANALYSIS-04-AF02 | Luồng phụ | Danh sách workspace chỉ có workspace hiện tại | lần chạy chỉ dùng dữ liệu của workspace đó |
| TC-ANALYSIS-04-EX01 | Ngoại lệ | consent_external=false | 400 |
| TC-ANALYSIS-04-EX02 | Ngoại lệ | Người duyệt không có role MANAGER | 403 |
| TC-ANALYSIS-04-EX03 | Ngoại lệ | Lần chạy không tồn tại hoặc đã được xử lý | 404 |

### UC-ANALYSIS-05 · Sinh khung phân tích

Điều kiện trước: Đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-05-MAIN | Luồng chính | Trang tổng quan gọi GET /frameworks/templates và GET /frameworks để hiện danh mục và lần chạy gần đây → Người dùng mở trang của khung, nhập câu hỏi và tuỳ chọn một pipeline run làm nguồn tham chiếu → Màn hình gọi POST /frameworks/generate và nhận run_id → Hệ thống gọi LLM với schema của khung, lưu nội dung và nhận xét → Màn hình poll GET /frameworks/{run_id} và vẽ khung kết quả | framework_runs có lần chạy ở ready hoặc failed |
| TC-ANALYSIS-05-AF01 | Luồng phụ | Người dùng bật AI ngoài | request gửi consent_external=true cho riêng lần gọi này |
| TC-ANALYSIS-05-AF02 | Luồng phụ | Output của LLM sai schema | llm-gateway sửa một vòng trước khi báo lỗi |
| TC-ANALYSIS-05-EX01 | Ngoại lệ | Mã khung không hợp lệ hoặc câu hỏi ngắn hơn 3 ký tự | 400 |
| TC-ANALYSIS-05-EX02 | Ngoại lệ | LLM lỗi hoặc output vẫn sai schema | lần chạy failed kèm last_error |

### UC-ANALYSIS-06 · Xem trang chủ và insight

Điều kiện trước: Đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-06-MAIN | Luồng chính | Trang chủ gọi độc lập trạng thái pipeline, North Star, hạn mức, NOV theo tháng, lần phân tích gần nhất, widget và insight → Hệ thống trả từng phần từ bảng thật của tenant → Với insight, hệ thống đọc cache của lần phân tích done gần nhất và trả ngay nếu có → Người dùng mở Insight > Tất cả Insight để xem và lọc danh sách thẻ | Có thể một tác vụ nền sinh insight được khởi động; dữ liệu nghiệp vụ không đổi |
| TC-ANALYSIS-06-AF01 | Luồng phụ | Chưa có cache insight | hệ thống trả generating=true và sinh ở tác vụ nền; lần mở sau sẽ có |
| TC-ANALYSIS-06-AF02 | Luồng phụ | Doanh nghiệp chưa có lần phân tích nào | danh sách insight rỗng kèm gợi ý chạy phân tích |
| TC-ANALYSIS-06-AF03 | Luồng phụ | Doanh nghiệp chưa tải dữ liệu | trạng thái no_data, trang chủ dẫn tới tải file |
| TC-ANALYSIS-06-EX01 | Ngoại lệ | Một ô lỗi | chỉ ô đó hiện lỗi, các ô khác vẫn hiển thị |
| TC-ANALYSIS-06-EX02 | Ngoại lệ | Sinh insight nền lỗi | khoá được nhả để lần mở trang sau thử lại |

### UC-ANALYSIS-07 · Đánh giá sức khoẻ doanh nghiệp

Điều kiện trước: Đã đăng nhập; càng nhiều dữ liệu và phân tích đã chạy thì càng nhiều trục chấm được

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-07-MAIN | Luồng chính | Màn hình gọi POST /maturity/assess và nhận assessment_id → Hệ thống gom bằng chứng từ kết quả phân tích, điểm chất lượng pipeline, kho tri thức và hoạt động vận hành → Hệ thống chấm 5 trục, xác định giai đoạn và điểm tổng → AI viết nhận định và gợi ý từ các điểm đã chấm → Màn hình poll GET /maturity/latest và hiện điểm, thay đổi so với kỳ trước, điểm mạnh, rủi ro, cảnh báo và so sánh ngành | maturity_assessments có một kỳ mới ở done hoặc error |
| TC-ANALYSIS-07-AF01 | Luồng phụ | Một trục thiếu dữ liệu | trục hiện 'chưa đủ dữ liệu' kèm cách bổ sung |
| TC-ANALYSIS-07-AF02 | Luồng phụ | LLM lỗi | kỳ đánh giá vẫn hoàn tất với điểm số, không có nhận định |
| TC-ANALYSIS-07-EX01 | Ngoại lệ | Chưa có kỳ nào | GET /maturity/latest trả 404 và màn hình mời chạy lần đầu |
| TC-ANALYSIS-07-EX02 | Ngoại lệ | Tác vụ nền lỗi | kỳ đánh giá chuyển error kèm error_message |

### UC-ANALYSIS-08 · Xem giá trị AI và ROI

Điều kiện trước: Đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ANALYSIS-08-MAIN | Luồng chính | Màn hình gọi GET /economics/nov/current, GET /economics/nov/trend và GET /economics/roi/subscription → Hệ thống đọc nov_monthly_digests của tenant và trả bản mới nhất cùng chuỗi 6 tháng → Màn hình hiện NOV, doanh thu, chi phí theo nhóm và trạng thái ROI-Hybrid bằng VND | Không đổi dữ liệu |
| TC-ANALYSIS-08-AF01 | Luồng phụ | Chưa có bản NOV nào | hệ thống trả current=null với classification no_data, màn hình hiện trạng thái trống |
| TC-ANALYSIS-08-AF02 | Luồng phụ | NOV âm | màn hình hiện giá trị âm và phân loại negative |
| TC-ANALYSIS-08-EX01 | Ngoại lệ | Một trong ba truy vấn lỗi | khối tương ứng hiện lỗi, các khối khác vẫn hiển thị |
