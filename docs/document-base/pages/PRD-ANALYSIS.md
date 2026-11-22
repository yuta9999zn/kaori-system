---
code: PRD-ANALYSIS
title: "Yêu cầu sản phẩm: Phân tích và insight"
doc_type: prd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/ANALYSIS.json
hash: sha256:02a925c89b6995e7f523e23e0a33ebc7996102d570d30210dfe6f05d7f014858
---

# Yêu cầu sản phẩm: Phân tích và insight

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích và insight (ANALYSIS) |
| Tài liệu liên quan | [FDD-ANALYSIS](FDD-ANALYSIS.md) · [SRD-ANALYSIS](SRD-ANALYSIS.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ chạy các mẫu phân tích trên dữ liệu Silver (thống kê, chuỗi thời gian, phân nhóm, dự báo rời bỏ, hồi quy), sinh khung phân tích bằng LLM (SWOT, 6W, 2H, Fishbone) và trình bày kết quả thành biểu đồ, trang chủ, insight, bản đồ sức khoẻ doanh nghiệp và giá trị AI (NOV). Mỗi kết quả đi kèm chẩn đoán độ tin cậy.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-ANALYSIS-001 | **Danh mục mẫu và điều kiện đủ** | Hệ thống phải trả 10 mẫu phân tích kèm cờ eligible tính từ dữ liệu Silver của run (kiểu cột, mục đích, số dòng tối thiểu) và form tham số cột (cột chỉ tiêu, cột thời gian, cột nhóm) với gợi ý mặc định. | Must | Đã có | `GET /analytics/templates` |
| FR-ANALYSIS-002 | **Chạy nhiều mẫu trên Silver** | Hệ thống phải tạo analysis_run ở trạng thái queued, trả 202 và chạy các mẫu đã chọn đồng thời trên dữ liệu Silver của run, kết thúc ở done hoặc error. | Must | Đã có | `POST /analytics/runs` |
| FR-ANALYSIS-003 | **Xem kết quả theo từng mẫu** | Hệ thống phải trả trạng thái lần chạy, tổng quan và kết quả từng mẫu (các khối số liệu, biểu đồ, nhận xét) cùng cờ consent_external của chính lần chạy đó. | Must | Đã có | `GET /analytics/runs/{analysis_run_id}` |
| FR-ANALYSIS-004 | **Nhận xét AI không chặn số liệu** | Hệ thống phải giới hạn thời gian mỗi lần gọi LLM viết nhận xét (NARRATIVE_TIMEOUT_S) và khi lỗi hoặc quá hạn vẫn lưu đủ số liệu, thay nhận xét bằng thông báo tạm chưa khả dụng. | Must | Đã có | `services/ai-orchestrator/reasoning/legacy_analytics/runner.py` |
| FR-ANALYSIS-005 | **Dự báo rời bỏ và backtest** | Hệ thống phải xếp nguy cơ rời bỏ của từng khách bằng điểm RFM, backtest mô hình ML trên hai cửa sổ thời gian không nhìn trước tương lai và báo AUC, precision, recall của cả hai cách trên cùng tập kiểm chứng. | Must | Đã có | `services/ai-orchestrator/reasoning/legacy_analytics/engines/churn_ml.py` |
| FR-ANALYSIS-006 | **Khối Kiểm chứng mô hình** | Hệ thống phải hiển thị, ở trang kết quả phân tích và bước 5 của wizard, cách đang dùng (RFM hay ML), các mốc thời gian học/kiểm chứng, tỉ lệ rời bỏ thật, precision/recall của hai cách và ghi chú tin cậy, đọc thẳng từ khối model_report. | Must | Đã có | `frontend/components/p2/backtest-panel.tsx` |
| FR-ANALYSIS-007 | **Phân nhóm kèm độ tách nhóm** | Hệ thống phải phân nhóm bằng K-Means sau khi chuẩn hoá bền với ngoại lai, quét số nhóm từ 2 đến tối đa 8, chọn phương án có silhouette cao nhất và báo các nhóm có tách thật hay chồng lấn. | Must | Đã có | `services/ai-orchestrator/reasoning/legacy_analytics/engines/ml.py` |
| FR-ANALYSIS-008 | **Báo cáo dữ liệu thiếu** | Hệ thống phải báo số dòng vào, số dòng còn dùng và cột gây mất nhiều nhất mỗi khi loại dòng vì thiếu dữ liệu, và chỉ loại theo các cột thực sự đưa vào mô hình. | Must | Đã có | `services/ai-orchestrator/reasoning/legacy_analytics/missing_data.py` |
| FR-ANALYSIS-009 | **Chính sách ngoại lai dùng chung** | Hệ thống phải phát hiện giá trị cực đoan bằng modified z-score theo MAD (lùi về hàng rào IQR khi MAD bằng 0) thống nhất cho mọi mẫu phân tích và trả mặt nạ đánh dấu thay vì xoá dòng. | Must | Đã có | `services/ai-orchestrator/reasoning/legacy_analytics/outliers.py` |
| FR-ANALYSIS-010 | **Cảnh báo phân phối lệch** | Hệ thống phải đo độ lệch của từng cột số và, khi trị tuyệt đối độ lệch lớn hơn 1, ghi chú rằng trung bình không đại diện và dùng trung vị cho biểu đồ thống kê tổng quan. | Should | Đã có | `services/ai-orchestrator/reasoning/legacy_analytics/engines/statistical.py` |
| FR-ANALYSIS-011 | **Chẩn đoán mô hình hồi quy** | Hệ thống phải bỏ dần biến có VIF trên 10 trước khi fit và so r² trên tập huấn luyện với tập kiểm tra để phân loại kết quả là dùng được, học vẹt hay học thiếu. | Should | Đã có | `services/ai-orchestrator/reasoning/legacy_analytics/fit_diagnostics.py` |
| FR-ANALYSIS-012 | **Phân tích theo ba tầng** | Hệ thống phải nhận lần chạy tầng basic (một pipeline run và danh sách mẫu), intermediate (2–5 nguồn Silver/Gold, một khung, một câu hỏi) và advanced (như intermediate, bắt buộc consent_external=true), trả 202 và chạy nền. | Must | Đã có | `POST /analysis/runs` |
| FR-ANALYSIS-013 | **Duyệt lần chạy nâng cao** | Hệ thống phải giữ lần chạy advanced ở trạng thái chờ duyệt khi doanh nghiệp chưa bật đồng ý AI ngoài ở cấp tenant và chỉ cho role MANAGER duyệt để bắt đầu chạy. | Must | Đã có | `POST /analysis/runs/{run_id}/approve` |
| FR-ANALYSIS-014 | **Danh sách và chi tiết lần chạy** | Hệ thống phải liệt kê lần chạy theo tầng có phân trang cursor và trả chi tiết gồm tầng, phạm vi, khung, câu hỏi, nguồn, trạng thái duyệt, tổng quan và kết quả từng mẫu. | Must | Đã có | `GET /analysis/runs/{run_id}` |
| FR-ANALYSIS-015 | **Chính sách phạm vi phân tích** | Hệ thống phải cho MANAGER cấu hình phạm vi dữ liệu được phép cho từng tầng phân tích; hiện chỉ có màn hình với giá trị mặc định viết cứng, không có endpoint lưu. | Could | Một phần | `frontend/components/p2/templates/39-analyst-scope.tsx` |
| FR-ANALYSIS-016 | **Khung SWOT, 6W, 2H, Fishbone** | Hệ thống phải nhận câu hỏi và mã khung (swot, 6w, 2h, fishbone), gọi LLM với output_schema của khung, lưu nội dung có cấu trúc và nhận xét, và chuyển lần chạy sang ready hoặc failed. | Must | Đã có | `POST /frameworks/generate` |
| FR-ANALYSIS-017 | **Khung MoM/YoY và khung tuỳ biến** | Hệ thống phải so sánh một chỉ số theo tháng/năm và cho người dùng tự định nghĩa khung; hiện chỉ có hai màn hình gọi endpoint /api/v2 không tồn tại, backend chưa có. | Could | Một phần | `frontend/components/p2/templates/45-frameworks-mom-yoy-analysis.tsx` |
| FR-ANALYSIS-018 | **Biểu đồ render phía trình duyệt** | Hệ thống phải vẽ các khối kết quả phân tích bằng chart-registry ở trình duyệt, không có endpoint render phía server; trang chọn biểu đồ độc lập chưa có nguồn dữ liệu backend. | Should | Một phần | `frontend/components/charts/chart-registry.tsx` |
| FR-ANALYSIS-019 | **Trang chủ doanh nghiệp** | Hệ thống phải hiển thị trang chủ bằng dữ liệu thật của tenant (trạng thái pipeline, North Star, hạn mức, NOV theo tháng, lần phân tích gần nhất, insight), mỗi ô truy vấn độc lập và ô chưa có dữ liệu phải nói rõ là chưa có. | Must | Đã có | `GET /dashboard/state` |
| FR-ANALYSIS-020 | **Tuỳ chỉnh bố cục dashboard** | Hệ thống phải cho người dùng thêm, bớt, sắp xếp và đổi cỡ widget trang chủ rồi lưu lại; hiện chỉ có màn hình với bố cục mặc định, endpoint /dashboard/preferences không tồn tại và trang chủ không đọc bố cục này. | Could | Một phần | `frontend/components/p2/templates/10-dashboard-customize.tsx` |
| FR-ANALYSIS-021 | **Ô North Star** | Hệ thống phải trả tổng doanh thu có nguy cơ, phần đã được xử lý, số khách có nguy cơ và số khách đã xử lý của doanh nghiệp, đọc từ gold_features. | Must | Đã có | `GET /dashboard/north-star` |
| FR-ANALYSIS-022 | **Insight từ lần phân tích gần nhất** | Hệ thống phải trả các thẻ insight (tiêu đề, nội dung, loại trend/anomaly/opportunity/risk) sinh từ lần phân tích done gần nhất, kèm kết quả đối chiếu số liệu và câu nhắc kiểm tra trước khi hành động. | Must | Đã có | `GET /insights/feed` |
| FR-ANALYSIS-023 | **Tạo insight và chi tiết insight** | Hệ thống phải cho người dùng tạo insight theo câu hỏi, xem chi tiết 3 tuyến (chuyện gì, vì sao, nên làm gì) và chuyển insight thành quyết định; hiện chỉ có màn hình, các endpoint /insights/generate và /insights/{id} chưa có ở backend. | Should | Một phần | `frontend/components/p2/templates/27-insights-generate.tsx` |
| FR-ANALYSIS-024 | **Đánh giá sức khoẻ doanh nghiệp** | Hệ thống phải chấm 5 trục (doanh thu, khách hàng, chất lượng dữ liệu, tri thức, vận hành) từ dữ liệu đã có, xác định giai đoạn, viết nhận định và gợi ý, lưu từng kỳ để so sánh. | Should | Đã có | `POST /maturity/assess` |
| FR-ANALYSIS-025 | **NOV theo tháng và trạng thái ROI** | Hệ thống phải trả bản NOV mới nhất (doanh thu, chi phí theo nhóm, NOV, phân loại dương/âm), chuỗi NOV tối đa 24 tháng và trạng thái đăng ký ROI-Hybrid của doanh nghiệp. | Should | Đã có | `GET /economics/nov/current` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-ANALYSIS-01 | Là **ANALYST**, tôi muốn Có số liệu, biểu đồ và nhận xét từ dữ liệu vừa làm sạch. | UC-ANALYSIS-01 |
| US-ANALYSIS-02 | Là **MANAGER**, tôi muốn Biết có nên hành động theo nhóm khách nguy cơ cao hay không. | UC-ANALYSIS-02 |
| US-ANALYSIS-03 | Là **ANALYST**, tôi muốn Trả lời một câu hỏi kinh doanh dựa trên nhiều nguồn dữ liệu. | UC-ANALYSIS-03 |
| US-ANALYSIS-04 | Là **MANAGER**, tôi muốn Dùng AI ngoài cho câu hỏi khó trong khi vẫn kiểm soát việc dữ liệu rời hệ thống. | UC-ANALYSIS-04 |
| US-ANALYSIS-05 | Là **ANALYST**, tôi muốn Có bản SWOT, 6W, 2H hoặc Fishbone cho một câu hỏi cụ thể. | UC-ANALYSIS-05 |
| US-ANALYSIS-06 | Là **MANAGER**, tôi muốn Nắm tình hình doanh nghiệp và các nhận định đáng chú ý trong một màn. | UC-ANALYSIS-06 |
| US-ANALYSIS-07 | Là **MANAGER**, tôi muốn Biết doanh nghiệp đang ở giai đoạn nào và nên bổ sung gì. | UC-ANALYSIS-07 |
| US-ANALYSIS-08 | Là **MANAGER**, tôi muốn Biết AI đang tạo ra nhiều hơn hay ít hơn chi phí vận hành. | UC-ANALYSIS-08 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-ANALYSIS](TC-ANALYSIS.md) sinh từ chính các luồng này.

### UC-ANALYSIS-01 · Chạy phân tích theo mẫu

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Có số liệu, biểu đồ và nhận xét từ dữ liệu vừa làm sạch |
| Kích hoạt | Người dùng tới bước 4 của wizard sau khi run đạt silver_complete |
| Điều kiện trước | Run có dữ liệu bảng ở Silver |
| Kết quả sau | analysis_runs ở done hoặc error; analysis_results có một dòng cho mỗi mẫu |
| Yêu cầu | FR-ANALYSIS-001, FR-ANALYSIS-002, FR-ANALYSIS-003, FR-ANALYSIS-004 |
| Màn hình | `/p2/pipelines/[id]/step-4-analyze`, `/p2/pipelines/[id]/step-5-results` |

**Luồng chính**

1. Màn hình gọi GET /analytics/templates?run_id= để lấy mẫu kèm cờ đủ điều kiện và form tham số
2. Người dùng chọn mẫu, chỉnh cột chỉ tiêu, cột thời gian, cột nhóm nếu cần
3. Người dùng bấm chạy; màn hình gọi POST /analytics/runs và nhận analysis_run_id
4. Hệ thống nạp Silver một lần, chạy các mẫu đồng thời và ghi kết quả từng mẫu
5. Hệ thống gọi LLM viết nhận xét từng mẫu và tổng quan
6. Màn hình bước 5 poll GET /analytics/runs/{analysis_run_id} và hiển thị kết quả

**Luồng phụ**

- AF-01: Người dùng bật AI ngoài ở bước 4 → cờ consent_external đi theo cấu hình lần chạy tới các lần gọi nhận xét
- AF-02: Người dùng để trống tham số cột → engine tự chọn cột và ghi nguồn chọn là heuristic trong kết quả
- AF-03: LLM lỗi hoặc quá thời gian → khối nhận xét hiện thông báo tạm chưa khả dụng, số liệu vẫn đầy đủ

**Luồng ngoại lệ**

- EX-01: Danh sách mẫu rỗng → 400
- EX-02: Pipeline run không thuộc doanh nghiệp → 404
- EX-03: Nguồn không có dữ liệu bảng ở Silver (ví dụ tài liệu văn bản) → lần chạy error kèm giải thích
- EX-04: Worker dừng đột ngột → watchdog chuyển lần chạy sang error sau ngưỡng

### UC-ANALYSIS-02 · Kiểm chứng mô hình dự báo rời bỏ

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Biết có nên hành động theo nhóm khách nguy cơ cao hay không |
| Kích hoạt | Người dùng mở kết quả của lần chạy có mẫu churn |
| Điều kiện trước | Dữ liệu có mã khách hàng, cột ngày và đủ lịch sử để backtest |
| Kết quả sau | Không đổi dữ liệu |
| Yêu cầu | FR-ANALYSIS-005, FR-ANALYSIS-006 |
| Màn hình | `/p2/analysis/runs/[id]`, `/p2/pipelines/[id]/step-5-results` |

**Luồng chính**

1. Engine tính điểm RFM và gắn nhãn nguy cơ Cao, Trung bình, Thấp cho từng khách
2. Engine cắt dữ liệu thành hai cửa sổ, học ở cửa sổ đầu và kiểm chứng ở cửa sổ sau
3. Engine so AUC của ML với RFM trên cùng tập kiểm chứng và chọn cách dùng
4. Engine ghi khối model_report gồm chỉ số của cả hai cách, các mốc ngày và ghi chú tin cậy
5. Màn hình hiện khối 'Kiểm chứng mô hình' với cách đang dùng và mức gấp mấy lần đoán bừa

**Luồng phụ**

- AF-01: ML thắng RFM đủ ngưỡng → hệ thống huấn luyện lại trên cửa sổ mới nhất và xếp nguy cơ theo xác suất ML
- AF-02: AUC tốt nhất dưới ngưỡng tin cậy → ghi chú nói rõ dữ liệu chưa đủ tín hiệu, nhóm nguy cơ chỉ để tham khảo

**Luồng ngoại lệ**

- EX-01: Lịch sử quá ngắn, quá ít khách hoặc mọi khách cùng một kết cục → báo declined kèm lý do, giữ RFM
- EX-02: Lần chạy cũ không có đủ trường trong model_report → khối hiện ghi chú cần chạy lại

### UC-ANALYSIS-03 · Chạy phân tích trung cấp theo khung

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Trả lời một câu hỏi kinh doanh dựa trên nhiều nguồn dữ liệu |
| Kích hoạt | Người dùng mở Phân tích > Trung cấp |
| Điều kiện trước | Doanh nghiệp có ít nhất 2 nguồn Silver hoặc Gold |
| Kết quả sau | analysis_runs có một lần chạy tier intermediate ở done hoặc error |
| Yêu cầu | FR-ANALYSIS-012, FR-ANALYSIS-014 |
| Màn hình | `/p2/analysis`, `/p2/analysis/basic`, `/p2/analysis/intermediate`, `/p2/analysis/runs/[id]` |

**Luồng chính**

1. Màn hình gọi GET /analysis/sources để liệt kê nguồn Silver và Gold
2. Người dùng chọn 2–5 nguồn, một khung và nhập câu hỏi
3. Màn hình gọi POST /analysis/runs với tier intermediate và nhận run_id
4. Hệ thống gọi LLM với nhãn các nguồn và schema của khung, lưu nội dung và nhận xét
5. Trang chi tiết poll GET /analysis/runs/{run_id} và hiển thị khung kết quả

**Luồng phụ**

- AF-01: Một tầng dữ liệu không liệt kê được → danh sách vẫn trả tầng còn lại kèm cảnh báo
- AF-02: Tầng basic → người dùng chọn một pipeline run và danh sách mẫu, hệ thống chạy như UC-ANALYSIS-01

**Luồng ngoại lệ**

- EX-01: Thiếu khung, thiếu câu hỏi hoặc số nguồn ngoài khoảng 2–5 → 400
- EX-02: LLM lỗi → lần chạy chuyển error, trang chi tiết hiện lý do

### UC-ANALYSIS-04 · Chạy và duyệt phân tích nâng cao

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Dùng AI ngoài cho câu hỏi khó trong khi vẫn kiểm soát việc dữ liệu rời hệ thống |
| Kích hoạt | Người dùng mở Phân tích > Nâng cao |
| Điều kiện trước | Người dùng đồng ý dùng AI ngoài cho lần chạy này |
| Kết quả sau | Lần chạy tier advanced ở awaiting_approval, done hoặc error; người duyệt và thời điểm duyệt được lưu |
| Yêu cầu | FR-ANALYSIS-012, FR-ANALYSIS-013, FR-ANALYSIS-014 |
| Màn hình | `/p2/analysis/advanced`, `/p2/analysis/runs/[id]` |

**Luồng chính**

1. Màn hình gọi GET /analysis/cross-workspaces, GET /analysis/quota/external-ai và GET /analysis/sources
2. Người dùng chọn nguồn, khung, nhập câu hỏi và bật đồng ý AI ngoài
3. Màn hình gọi POST /analysis/runs với tier advanced
4. Hệ thống kiểm tra cài đặt đồng ý AI ngoài của tenant để quyết định có cần duyệt
5. MANAGER mở chi tiết lần chạy và bấm duyệt; màn hình gọi POST /analysis/runs/{run_id}/approve
6. Hệ thống bắt đầu chạy và trang chi tiết poll tới khi xong

**Luồng phụ**

- AF-01: Tenant đã bật đồng ý AI ngoài ở cấp doanh nghiệp → lần chạy vào hàng đợi ngay, không cần duyệt
- AF-02: Danh sách workspace chỉ có workspace hiện tại → lần chạy chỉ dùng dữ liệu của workspace đó

**Luồng ngoại lệ**

- EX-01: consent_external=false → 400
- EX-02: Người duyệt không có role MANAGER → 403
- EX-03: Lần chạy không tồn tại hoặc đã được xử lý → 404

### UC-ANALYSIS-05 · Sinh khung phân tích

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Có bản SWOT, 6W, 2H hoặc Fishbone cho một câu hỏi cụ thể |
| Kích hoạt | Người dùng chọn một khung trên trang Khung phân tích |
| Điều kiện trước | Đã đăng nhập |
| Kết quả sau | framework_runs có lần chạy ở ready hoặc failed |
| Yêu cầu | FR-ANALYSIS-016, FR-ANALYSIS-017 |
| Màn hình | `/p2/frameworks`, `/p2/frameworks/swot`, `/p2/frameworks/6w`, `/p2/frameworks/2h`, `/p2/frameworks/fishbone-ishikawa` |

**Luồng chính**

1. Trang tổng quan gọi GET /frameworks/templates và GET /frameworks để hiện danh mục và lần chạy gần đây
2. Người dùng mở trang của khung, nhập câu hỏi và tuỳ chọn một pipeline run làm nguồn tham chiếu
3. Màn hình gọi POST /frameworks/generate và nhận run_id
4. Hệ thống gọi LLM với schema của khung, lưu nội dung và nhận xét
5. Màn hình poll GET /frameworks/{run_id} và vẽ khung kết quả

**Luồng phụ**

- AF-01: Người dùng bật AI ngoài → request gửi consent_external=true cho riêng lần gọi này
- AF-02: Output của LLM sai schema → llm-gateway sửa một vòng trước khi báo lỗi

**Luồng ngoại lệ**

- EX-01: Mã khung không hợp lệ hoặc câu hỏi ngắn hơn 3 ký tự → 400
- EX-02: LLM lỗi hoặc output vẫn sai schema → lần chạy failed kèm last_error

### UC-ANALYSIS-06 · Xem trang chủ và insight

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Nắm tình hình doanh nghiệp và các nhận định đáng chú ý trong một màn |
| Kích hoạt | Người dùng đăng nhập hoặc mở Tổng quan > Bảng điều khiển |
| Điều kiện trước | Đã đăng nhập |
| Kết quả sau | Có thể một tác vụ nền sinh insight được khởi động; dữ liệu nghiệp vụ không đổi |
| Yêu cầu | FR-ANALYSIS-019, FR-ANALYSIS-021, FR-ANALYSIS-022 |
| Màn hình | `/p2/dashboard/overview`, `/p2/insights/list` |

**Luồng chính**

1. Trang chủ gọi độc lập trạng thái pipeline, North Star, hạn mức, NOV theo tháng, lần phân tích gần nhất, widget và insight
2. Hệ thống trả từng phần từ bảng thật của tenant
3. Với insight, hệ thống đọc cache của lần phân tích done gần nhất và trả ngay nếu có
4. Người dùng mở Insight > Tất cả Insight để xem và lọc danh sách thẻ

**Luồng phụ**

- AF-01: Chưa có cache insight → hệ thống trả generating=true và sinh ở tác vụ nền; lần mở sau sẽ có
- AF-02: Doanh nghiệp chưa có lần phân tích nào → danh sách insight rỗng kèm gợi ý chạy phân tích
- AF-03: Doanh nghiệp chưa tải dữ liệu → trạng thái no_data, trang chủ dẫn tới tải file

**Luồng ngoại lệ**

- EX-01: Một ô lỗi → chỉ ô đó hiện lỗi, các ô khác vẫn hiển thị
- EX-02: Sinh insight nền lỗi → khoá được nhả để lần mở trang sau thử lại

### UC-ANALYSIS-07 · Đánh giá sức khoẻ doanh nghiệp

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Biết doanh nghiệp đang ở giai đoạn nào và nên bổ sung gì |
| Kích hoạt | Người dùng bấm 'Đánh giá sức khoẻ' trên màn Sức khoẻ DN |
| Điều kiện trước | Đã đăng nhập; càng nhiều dữ liệu và phân tích đã chạy thì càng nhiều trục chấm được |
| Kết quả sau | maturity_assessments có một kỳ mới ở done hoặc error |
| Yêu cầu | FR-ANALYSIS-024 |
| Màn hình | `/p2/maturity` |

**Luồng chính**

1. Màn hình gọi POST /maturity/assess và nhận assessment_id
2. Hệ thống gom bằng chứng từ kết quả phân tích, điểm chất lượng pipeline, kho tri thức và hoạt động vận hành
3. Hệ thống chấm 5 trục, xác định giai đoạn và điểm tổng
4. AI viết nhận định và gợi ý từ các điểm đã chấm
5. Màn hình poll GET /maturity/latest và hiện điểm, thay đổi so với kỳ trước, điểm mạnh, rủi ro, cảnh báo và so sánh ngành

**Luồng phụ**

- AF-01: Một trục thiếu dữ liệu → trục hiện 'chưa đủ dữ liệu' kèm cách bổ sung
- AF-02: LLM lỗi → kỳ đánh giá vẫn hoàn tất với điểm số, không có nhận định

**Luồng ngoại lệ**

- EX-01: Chưa có kỳ nào → GET /maturity/latest trả 404 và màn hình mời chạy lần đầu
- EX-02: Tác vụ nền lỗi → kỳ đánh giá chuyển error kèm error_message

### UC-ANALYSIS-08 · Xem giá trị AI và ROI

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Biết AI đang tạo ra nhiều hơn hay ít hơn chi phí vận hành |
| Kích hoạt | Người dùng mở Giá trị AI > NOV & ROI |
| Điều kiện trước | Đã đăng nhập |
| Kết quả sau | Không đổi dữ liệu |
| Yêu cầu | FR-ANALYSIS-025 |
| Màn hình | `/p2/economics` |

**Luồng chính**

1. Màn hình gọi GET /economics/nov/current, GET /economics/nov/trend và GET /economics/roi/subscription
2. Hệ thống đọc nov_monthly_digests của tenant và trả bản mới nhất cùng chuỗi 6 tháng
3. Màn hình hiện NOV, doanh thu, chi phí theo nhóm và trạng thái ROI-Hybrid bằng VND

**Luồng phụ**

- AF-01: Chưa có bản NOV nào → hệ thống trả current=null với classification no_data, màn hình hiện trạng thái trống
- AF-02: NOV âm → màn hình hiện giá trị âm và phân loại negative

**Luồng ngoại lệ**

- EX-01: Một trong ba truy vấn lỗi → khối tương ứng hiện lỗi, các khối khác vẫn hiển thị

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-ANALYSIS-1 | `/p2/analysis` | Tổng quan phân tích | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 3 |
| SRD-ANALYSIS-2 | `/p2/analysis/hub` | Trung tâm phân tích theo tầng | MANAGER, ANALYST | Đã nối API | 1 |
| SRD-ANALYSIS-3 | `/p2/analysis/basic` | Phân tích cơ bản | MANAGER, ANALYST, OPERATOR | Đã nối API | 3 |
| SRD-ANALYSIS-4 | `/p2/analysis/intermediate` | Phân tích trung cấp | MANAGER, ANALYST | Đã nối API | 2 |
| SRD-ANALYSIS-5 | `/p2/analysis/advanced` | Phân tích nâng cao | MANAGER, ANALYST | Đã nối API | 4 |
| SRD-ANALYSIS-6 | `/p2/analysis/runs/[id]` | Chi tiết lần phân tích | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-7 | `/p2/analysis/scope` | Phạm vi phân tích | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-8 | `/p2/frameworks` | Khung phân tích — tổng quan | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-9 | `/p2/frameworks/swot` | Khung SWOT | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-10 | `/p2/frameworks/6w` | Khung 6W | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-11 | `/p2/frameworks/2h` | Khung 2H | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-12 | `/p2/frameworks/fishbone-ishikawa` | Khung Fishbone | MANAGER, ANALYST | Đã nối API | 3 |
| SRD-ANALYSIS-13 | `/p2/frameworks/mom-yoy-analysis` | Khung MoM/YoY | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-14 | `/p2/frameworks/custom-analyst` | Khung tuỳ biến | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-15 | `/p2/charts/picker` | Chọn biểu đồ | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-16 | `/p2/charts/categories` | Biểu đồ theo loại | MANAGER, ANALYST, OPERATOR, VIEWER | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-17 | `/p2/dashboard/overview` | Trang chủ doanh nghiệp | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 8 |
| SRD-ANALYSIS-18 | `/p2/dashboard/customize` | Tuỳ chỉnh dashboard | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-19 | `/p2/insights/list` | Tất cả insight | MANAGER, ANALYST, OPERATOR, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-20 | `/p2/insights/generate` | Tạo insight | MANAGER, ANALYST | Nối một phần | 1 |
| SRD-ANALYSIS-21 | `/p2/insights/id-detail` | Chi tiết insight | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-ANALYSIS-22 | `/p2/maturity` | Bản đồ sức khoẻ doanh nghiệp | MANAGER, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-ANALYSIS-23 | `/p2/economics` | Giá trị AI — NOV và ROI | MANAGER | Đã nối API | 3 |
Đặc tả từng màn hình: [SRD-ANALYSIS](SRD-ANALYSIS.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-ANALYSIS-001 | Danh mục mẫu và điều kiện đủ | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-002 | Chạy nhiều mẫu trên Silver | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-003 | Xem kết quả theo từng mẫu | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-004 | Nhận xét AI không chặn số liệu | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-005 | Dự báo rời bỏ và backtest | Đã có | UC-ANALYSIS-02 | `/p2/analysis/runs/[id]`<br>`/p2/pipelines/[id]/step-5-results` | 5 |
| FR-ANALYSIS-006 | Khối Kiểm chứng mô hình | Đã có | UC-ANALYSIS-02 | `/p2/analysis/runs/[id]`<br>`/p2/pipelines/[id]/step-5-results` | 5 |
| FR-ANALYSIS-007 | Phân nhóm kèm độ tách nhóm | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-008 | Báo cáo dữ liệu thiếu | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-009 | Chính sách ngoại lai dùng chung | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-010 | Cảnh báo phân phối lệch | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-011 | Chẩn đoán mô hình hồi quy | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-012 | Phân tích theo ba tầng | Đã có | UC-ANALYSIS-03, UC-ANALYSIS-04 | `/p2/analysis`<br>`/p2/analysis/advanced`<br>`/p2/analysis/basic`<br>`/p2/analysis/intermediate`<br>`/p2/analysis/runs/[id]` | 11 |
| FR-ANALYSIS-013 | Duyệt lần chạy nâng cao | Đã có | UC-ANALYSIS-04 | `/p2/analysis/advanced`<br>`/p2/analysis/runs/[id]` | 6 |
| FR-ANALYSIS-014 | Danh sách và chi tiết lần chạy | Đã có | UC-ANALYSIS-03, UC-ANALYSIS-04 | `/p2/analysis`<br>`/p2/analysis/advanced`<br>`/p2/analysis/basic`<br>`/p2/analysis/intermediate`<br>`/p2/analysis/runs/[id]` | 11 |
| FR-ANALYSIS-015 | Chính sách phạm vi phân tích | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-016 | Khung SWOT, 6W, 2H, Fishbone | Đã có | UC-ANALYSIS-05 | `/p2/frameworks`<br>`/p2/frameworks/2h`<br>`/p2/frameworks/6w`<br>`/p2/frameworks/fishbone-ishikawa`<br>`/p2/frameworks/swot` | 5 |
| FR-ANALYSIS-017 | Khung MoM/YoY và khung tuỳ biến | Một phần | UC-ANALYSIS-05 | `/p2/frameworks`<br>`/p2/frameworks/2h`<br>`/p2/frameworks/6w`<br>`/p2/frameworks/fishbone-ishikawa`<br>`/p2/frameworks/swot` | 5 |
| FR-ANALYSIS-018 | Biểu đồ render phía trình duyệt | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-019 | Trang chủ doanh nghiệp | Đã có | UC-ANALYSIS-06 | `/p2/dashboard/overview`<br>`/p2/insights/list` | 6 |
| FR-ANALYSIS-020 | Tuỳ chỉnh bố cục dashboard | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-021 | Ô North Star | Đã có | UC-ANALYSIS-06 | `/p2/dashboard/overview`<br>`/p2/insights/list` | 6 |
| FR-ANALYSIS-022 | Insight từ lần phân tích gần nhất | Đã có | UC-ANALYSIS-06 | `/p2/dashboard/overview`<br>`/p2/insights/list` | 6 |
| FR-ANALYSIS-023 | Tạo insight và chi tiết insight | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-024 | Đánh giá sức khoẻ doanh nghiệp | Đã có | UC-ANALYSIS-07 | `/p2/maturity` | 5 |
| FR-ANALYSIS-025 | NOV theo tháng và trạng thái ROI | Đã có | UC-ANALYSIS-08 | `/p2/economics` | 4 |
