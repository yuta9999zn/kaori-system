---
code: FDD-ANALYSIS
title: "Thiết kế chức năng: Phân tích và insight"
doc_type: fdd
version: 0.3.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/ANALYSIS.json
hash: sha256:c81ef88fa2bfc05274cab0aa60ba5987db3b4b86c0a69aa2d77b7aa6eac5b497
---

# Thiết kế chức năng: Phân tích và insight

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích và insight (ANALYSIS) · Analysis & Insights |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-ANALYSIS](PRD-ANALYSIS.md) · [SRD-ANALYSIS](SRD-ANALYSIS.md) · [ENT-ANALYSIS](ENT-ANALYSIS.md) · [API-ANALYSIS](API-ANALYSIS.md) · [TC-ANALYSIS](TC-ANALYSIS.md) |

## 1. Mục đích và phạm vi

Phân hệ chạy các mẫu phân tích trên dữ liệu Silver (thống kê, chuỗi thời gian, phân nhóm, dự báo rời bỏ, hồi quy), sinh khung phân tích bằng LLM (SWOT, 6W, 2H, Fishbone) và trình bày kết quả thành biểu đồ, trang chủ, insight, bản đồ sức khoẻ doanh nghiệp và giá trị AI (NOV). Mỗi kết quả đi kèm chẩn đoán độ tin cậy.

Dữ liệu đã sạch chưa tự trả lời được câu hỏi kinh doanh. Phân hệ này biến Silver/Gold thành con số, biểu đồ và nhận định mà người quản lý đọc được, không cần chuyên viên phân tích. Điểm khác biệt là hệ thống tự kiểm chứng: backtest mô hình rời bỏ so với RFM, báo số dòng bị loại vì thiếu dữ liệu, đánh dấu ngoại lai, cảnh báo khi trung bình không đại diện hoặc khi nhóm khách hàng không tách thật. Khi dữ liệu chưa đủ tín hiệu, hệ thống nói rõ thay vì đưa ra con số trông chắc chắn. Kết quả phân tích là nguồn cho insight, bản đồ sức khoẻ và chỉ số North Star trên trang chủ.

**Trong phạm vi**

- 10 mẫu phân tích dùng chung và điều kiện đủ theo dữ liệu của từng run
- Chạy nhiều mẫu trên một run Silver, lưu kết quả theo mẫu, nhận xét AI best-effort
- Dự báo rời bỏ RFM và backtest mô hình ML, khối 'Kiểm chứng mô hình'
- Phân nhóm (K-Means) kèm quét số nhóm và độ tách nhóm
- Chẩn đoán chất lượng trong phân tích: dữ liệu thiếu, ngoại lai, phân phối lệch, biến trùng lặp, học vẹt/học thiếu
- Phân tích theo ba tầng basic/intermediate/advanced, duyệt lần chạy nâng cao
- Khung phân tích SWOT, 6W, 2H, Fishbone sinh bằng LLM với output có schema
- Biểu đồ render phía trình duyệt (chart-registry)
- Trang chủ doanh nghiệp, ô North Star, insight từ lần phân tích gần nhất
- Đánh giá sức khoẻ doanh nghiệp 5 trục
- Xem NOV theo tháng và trạng thái ROI-Hybrid

**Ngoài phạm vi**

- Tải file, nhận diện cột, làm sạch, tổng hợp Gold — thuộc phân hệ DATA
- Knowledge Base tại /p2/insights/knowledge-base — thuộc phân hệ tri thức/RAG dù nằm dưới đường dẫn insights
- Danh sách khách hàng có nguy cơ và thao tác đánh dấu đã xử lý (GET /customers/at-risk, POST /customers/{customer_external_id}/action) — thuộc phân hệ khách hàng; ở đây chỉ đọc ô North Star
- Đăng ký/huỷ ROI-Hybrid và dòng hoá đơn ROI (tag ROI Billing) — thuộc phân hệ billing; ở đây chỉ hiển thị trạng thái
- Tính NOV hằng tháng (Temporal workflow nov_monthly_digest) và các endpoint ước tính doanh thu/chi phí — phân hệ này chỉ đọc nov_monthly_digests
- Báo cáo, chiến lược/OKR, nhật ký quyết định
- Phân tích gộp nhiều workspace: tầng advanced hiện chỉ dùng workspace đang đăng nhập
- Engine phân tích Python (pandas/sklearn) trong bản xây lại bằng Rust — hoãn theo quyết định ngày 2026-11-22
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Chọn mẫu phân tích và tham số cột trên dữ liệu Silver của một run | `/p2/pipelines/[id]/step-4-analyze` |
| 2 | Hệ thống | Tạo analysis_run ở queued, trả 202 và chạy các mẫu đồng thời trên cùng một DataFrame Silver | UC-ANALYSIS-01 |
| 3 | Hệ thống | Mỗi engine tính số liệu kèm chẩn đoán (dòng bị loại, ngoại lai, độ lệch, độ tách nhóm, backtest) và ghi analysis_results | UC-ANALYSIS-02 |
| 4 | AI | Viết nhận xét cho từng mẫu và tổng quan; lỗi hoặc quá thời gian thì số liệu vẫn được giữ | UC-ANALYSIS-01 |
| 5 | Người dùng | Đọc tóm tắt, biểu đồ, khối 'Kiểm chứng mô hình' và các cảnh báo độ tin cậy | `/p2/pipelines/[id]/step-5-results` |
| 6 | Người dùng | Đặt câu hỏi kinh doanh và chọn một khung (SWOT, 6W, 2H, Fishbone) trên một hoặc nhiều nguồn | UC-ANALYSIS-05 |
| 7 | AI | Sinh nội dung khung theo schema; hệ thống lưu framework_runs hoặc analysis_runs và màn hình poll tới khi xong | UC-ANALYSIS-03 |
| 8 | Hệ thống | Sinh insight từ lần phân tích gần nhất ở tác vụ nền, đối chiếu số trong insight với số đo, lưu cache | UC-ANALYSIS-06 |
| 9 | Người dùng | Xem trang chủ: North Star, NOV, lần phân tích gần nhất, insight | `/p2/dashboard/overview` |
| 10 | Người dùng | Chạy đánh giá sức khoẻ doanh nghiệp để biết đang ở giai đoạn nào và nên bổ sung gì | UC-ANALYSIS-07 |

```mermaid
flowchart TB
    s1["1. Người dùng: Chọn mẫu phân tích và tham số cột trên dữ liệu Silver của "]
    s2["2. Hệ thống: Tạo analysis_run ở queued, trả 202 và chạy các mẫu đồng thời"]
    s3["3. Hệ thống: Mỗi engine tính số liệu kèm chẩn đoán  dòng bị loại, ngoại l"]
    s4["4. AI: Viết nhận xét cho từng mẫu và tổng quan  lỗi hoặc quá thời gian th"]
    s5["5. Người dùng: Đọc tóm tắt, biểu đồ, khối 'Kiểm chứng mô hình' và các cản"]
    s6["6. Người dùng: Đặt câu hỏi kinh doanh và chọn một khung  SWOT, 6W, 2H, Fi"]
    s7["7. AI: Sinh nội dung khung theo schema  hệ thống lưu framework_runs hoặc "]
    s8["8. Hệ thống: Sinh insight từ lần phân tích gần nhất ở tác vụ nền, đối chi"]
    s9["9. Người dùng: Xem trang chủ: North Star, NOV, lần phân tích gần nhất, in"]
    s10["10. Người dùng: Chạy đánh giá sức khoẻ doanh nghiệp để biết đang ở giai đo"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
    s8 --> s9
    s9 --> s10
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Chạy mọi tầng phân tích, duyệt lần chạy nâng cao đang chờ, xem trang chủ, insight, sức khoẻ doanh nghiệp, NOV và ROI |
| `ANALYST` | Chạy mẫu phân tích, phân tích theo tầng, sinh khung phân tích; được tính là thành viên có thể đưa workspace vào phân tích nâng cao |
| `OPERATOR` | Chạy mẫu phân tích ở bước 4 của wizard và xem kết quả (theo URD) |
| `VIEWER` | Chỉ xem kết quả, trang chủ và insight (theo URD); backend hiện không chặn VIEWER tạo lần chạy |
| `AI` | Viết nhận xét cho từng mẫu và tổng quan, sinh khung phân tích, insight và nhận định sức khoẻ qua llm-gateway |
| `Hệ thống` | Chạy engine, backtest, chẩn đoán độ tin cậy, đóng lần chạy mồ côi, sinh insight ở tác vụ nền |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-ANALYSIS-01 | Một mẫu chỉ đủ điều kiện khi dữ liệu đạt số dòng tối thiểu, có kiểu cột yêu cầu và đúng mục đích: ví dụ churn và cohort cần cột ngày, mục đích customer_master hoặc transaction_list và từ 100 dòng; clustering cần từ 50 dòng; bank_classify cần đồng thời cột tiền và cột văn bản. | `services/ai-orchestrator/reasoning/legacy_analytics/template_registry.py` |
| RULE-ANALYSIS-02 | Khách được coi là rời bỏ khi không mua trong 90 ngày sau mốc cắt (KAORI_CHURN_HORIZON_DAYS). ML chỉ thay RFM khi AUC cao hơn RFM ít nhất 0,03; khi AUC tốt nhất dưới 0,60 thì nhóm nguy cơ chỉ mang tính tham khảo; không backtest được thì giữ RFM và nêu đúng lý do. | `services/ai-orchestrator/reasoning/legacy_analytics/engines/churn_ml.py` |
| RULE-ANALYSIS-03 | Ngoại lai chỉ được đánh dấu, không bao giờ bị xoá khỏi phép tính tổng; ngưỡng modified z-score mặc định 3,5 (KAORI_OUTLIER_MAD_Z). | `services/ai-orchestrator/reasoning/legacy_analytics/outliers.py` |
| RULE-ANALYSIS-04 | Cột thiếu trên 20% giá trị thì bỏ cột thay vì bỏ dòng; nếu tổng số dòng bị loại vượt 30% (KAORI_MISSING_MAX_DROP_PCT) thì kết quả bị gắn cờ chỉ đại diện một phần dữ liệu. | `services/ai-orchestrator/reasoning/legacy_analytics/missing_data.py` |
| RULE-ANALYSIS-05 | Phân nhóm chỉ được gọi là có nhóm thật khi silhouette từ 0,50 trở lên; hồi quy chỉ được gọi là dùng được khi r² từ 0,30 trở lên (KAORI_FIT_MIN_SILHOUETTE, KAORI_FIT_MIN_R2). | `services/ai-orchestrator/reasoning/legacy_analytics/fit_diagnostics.py` |
| RULE-ANALYSIS-06 | Lần chạy chỉ ở trạng thái error khi mọi mẫu đều lỗi; nhận xét AI lỗi hoặc quá thời gian không làm đổi trạng thái lần chạy. | `services/ai-orchestrator/reasoning/legacy_analytics/runner.py` |
| RULE-ANALYSIS-07 | Tầng intermediate và advanced cần đúng một khung trong swot/6w/2h/fishbone, một câu hỏi và từ 2 đến 5 nguồn; advanced bắt buộc consent_external=true và chỉ MANAGER được duyệt lần chạy đang chờ. | `services/ai-orchestrator/routers/multi_tier.py` |
| RULE-ANALYSIS-08 | Lần chạy phân tích kẹt ở queued hoặc running quá 30 phút (ANALYSIS_RUN_STALE_MIN) bị watchdog chuyển sang error kèm lý do; kết quả các mẫu đã ghi vẫn được giữ. | `services/ai-orchestrator/reasoning/legacy_analytics/watchdog.py` |
| RULE-ANALYSIS-09 | Request lấy insight không gọi LLM: chỉ đọc cache theo mã lần phân tích; chưa có cache thì trả generating=true và sinh ở tác vụ nền với khoá chống gọi trùng. Mọi khung và nhận xét mặc định dùng mô hình nội bộ, AI ngoài chỉ khi request đặt consent_external=true. | `services/ai-orchestrator/routers/dashboard.py` |
| RULE-ANALYSIS-10 | Trục sức khoẻ thiếu dữ liệu được đánh dấu insufficient kèm hướng dẫn bổ sung, không chấm 0; nhãn điểm tổng theo ngưỡng 25/50/75 (Yếu, Trung bình, Khá, Tốt). North Star dùng revenue_at_risk > 0 làm dấu hiệu khách nguy cơ cao. | `services/ai-orchestrator/reasoning/maturity/scorer.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `analysis_runs` | 23 | Có | id | `enterprises`, `pipeline_runs` |
| `analysis_results` | 8 | Có | id | `analysis_runs`, `enterprises` |
| `framework_runs` | 13 | Có | run_id | `enterprises` |
| `maturity_assessments` | 11 | Có | id | `enterprises` |
| `industry_benchmark_snapshot` | 7 | Không | id | — |
| `nov_monthly_digests` | 16 | Có | id | — |
```mermaid
erDiagram
    analysis_runs ||--o{ analysis_results : ""
    enterprises ||--o{ analysis_results : ""
    enterprises ||--o{ analysis_runs : ""
    pipeline_runs ||--o{ analysis_runs : ""
    enterprises ||--o{ framework_runs : ""
    enterprises ||--o{ maturity_assessments : ""
```
Chi tiết từng cột: [ENT-ANALYSIS](ENT-ANALYSIS.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-ANALYSIS-01 | Chạy phân tích theo mẫu | ANALYST | Có số liệu, biểu đồ và nhận xét từ dữ liệu vừa làm sạch | FR-ANALYSIS-001, FR-ANALYSIS-002, FR-ANALYSIS-003, FR-ANALYSIS-004 |
| UC-ANALYSIS-02 | Kiểm chứng mô hình dự báo rời bỏ | MANAGER | Biết có nên hành động theo nhóm khách nguy cơ cao hay không | FR-ANALYSIS-005, FR-ANALYSIS-006 |
| UC-ANALYSIS-03 | Chạy phân tích trung cấp theo khung | ANALYST | Trả lời một câu hỏi kinh doanh dựa trên nhiều nguồn dữ liệu | FR-ANALYSIS-012, FR-ANALYSIS-014 |
| UC-ANALYSIS-04 | Chạy và duyệt phân tích nâng cao | MANAGER | Dùng AI ngoài cho câu hỏi khó trong khi vẫn kiểm soát việc dữ liệu rời hệ thống | FR-ANALYSIS-012, FR-ANALYSIS-013, FR-ANALYSIS-014 |
| UC-ANALYSIS-05 | Sinh khung phân tích | ANALYST | Có bản SWOT, 6W, 2H hoặc Fishbone cho một câu hỏi cụ thể | FR-ANALYSIS-016, FR-ANALYSIS-017 |
| UC-ANALYSIS-06 | Xem trang chủ và insight | MANAGER | Nắm tình hình doanh nghiệp và các nhận định đáng chú ý trong một màn | FR-ANALYSIS-019, FR-ANALYSIS-021, FR-ANALYSIS-022 |
| UC-ANALYSIS-07 | Đánh giá sức khoẻ doanh nghiệp | MANAGER | Biết doanh nghiệp đang ở giai đoạn nào và nên bổ sung gì | FR-ANALYSIS-024 |
| UC-ANALYSIS-08 | Xem giá trị AI và ROI | MANAGER | Biết AI đang tạo ra nhiều hơn hay ít hơn chi phí vận hành | FR-ANALYSIS-025 |
Luồng chi tiết của từng use case: [PRD-ANALYSIS](PRD-ANALYSIS.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Tổng quan phân tích"]
    n1["Phân tích nâng cao"]
    n2["Phân tích cơ bản"]
    n3["Trung tâm phân tích theo tầng"]
    n4["Phân tích trung cấp"]
    n5["Chi tiết lần phân tích"]
    n6["Phạm vi phân tích"]
    n7["Biểu đồ theo loại"]
    n8["Chọn biểu đồ"]
    n9["Tuỳ chỉnh dashboard"]
    n10["Trang chủ doanh nghiệp"]
    n11["Giá trị AI — NOV và ROI"]
    n12["Khung phân tích — tổng quan"]
    n13["Khung 2H"]
    n14["Khung 6W"]
    n15["Khung tuỳ biến"]
    n16["Khung Fishbone"]
    n17["Khung MoM/YoY"]
    n18["Khung SWOT"]
    n19["Tạo insight"]
    n20["Chi tiết insight"]
    n21["Tất cả insight"]
    n22["Bản đồ sức khoẻ doanh nghiệp"]
    n0 --> n1
    n0 --> n2
    n0 --> n3
    n0 --> n4
    n0 --> n5
    n0 --> n6
    n12 --> n13
    n12 --> n14
    n12 --> n15
    n12 --> n16
    n12 --> n17
    n12 --> n18
```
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
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-020 | **Cờ tin cậy của dự đoán tự mâu thuẫn**<br>Cờ chỉ dựa vào khả năng xếp hạng. Trên dữ liệu thật, giao diện báo đủ tin trong khi mô hình chỉ ngang đoán bừa. | Cao | Cờ tin cậy cần đủ năm điều kiện: AUC ≥ 0,65; nhóm nguy cơ cao trúng ≥ 1,2 lần đoán bừa; nhóm có ≥ 30 khách; nhóm ≤ 40% số khách; mức hơn tối đa có thể đạt (1 / tỉ lệ rời bỏ) ≥ 1,2. Khoảng thời gian định nghĩa rời bỏ suy ra từ dữ liệu. Chi tiết: PLAN-GAPS mục 3. | Lát phân tích | Đã quyết, có kế hoạch | Đã gặp khi chạy thật |
| GAP-021 | **Chấm điểm khách hàng sập khi dữ liệu trùng nhiều**<br>Khi một giá trị chiếm quá một phần năm số khách, mọi khách nhận cùng điểm giữa ở chiều đó và không ai bị xếp nguy cơ cao. | Trung bình | Chấm theo hạng phần trăm, khách bằng nhau lấy hạng trung bình. Đã sửa ở hệ thống hiện tại; mang đúng cách chấm này sang bản mới. | Lát phân tích | Đã sửa ở hệ thống cũ | Đã gặp khi chạy thật |
| GAP-022 | **Các động cơ phân tích bị hoãn trong bản xây lại**<br>Dự đoán rời bỏ, phân nhóm, thống kê hiện viết bằng Python và không nằm trong tám lát cắt đầu. | Cao | Động cơ cũ tiếp tục phục vụ sau lớp cửa vào; bản Rust thay theo bốn lát A1 tới A4 ngay sau S4, mỗi lát qua phép so tương đương trên bộ dữ liệu mẫu rồi mới tắt phần tương ứng của động cơ cũ. Chi tiết: PLAN-GAPS mục 2. | Lát A1–A4, sau S4 | Đã quyết, có kế hoạch | Theo tài liệu |
| GAP-023 | **Đánh giá mức trưởng thành chưa đối chiếu được với chuẩn quốc gia**<br>Phân hệ đánh giá theo năm trục riêng; chưa có ánh xạ sang sáu trụ cột của bộ chỉ số DBI. | Trung bình | Lập bảng ánh xạ từng trục của Kaori sang trụ cột DBI; xuất được báo cáo theo khung DBI từ cùng dữ liệu đánh giá. Cần đối chiếu văn bản gốc của Quyết định 2158/QĐ-BTTTT. | Sau S4 | Đề xuất | Theo tài liệu |
## 10. Câu hỏi mở

- Bản xây lại bằng Rust (quyết định 2026-11-22) hoãn engine Python trong services/ai-orchestrator/reasoning/legacy_analytics/. Các yêu cầu FR-ANALYSIS-001 đến FR-ANALYSIS-011 và tầng basic của FR-ANALYSIS-012 hiện 'Đã có' nhưng sẽ bị hoãn. Bước 4–5 của wizard hiển thị gì trong thời gian đó?
- Insight (FR-ANALYSIS-022), hai trục doanh thu và khách hàng của bản đồ sức khoẻ (FR-ANALYSIS-024) và ô lần phân tích gần nhất trên trang chủ đều đọc analysis_results do engine Python ghi. Khi engine bị hoãn, các màn này lấy dữ liệu từ đâu?
- Cờ tin cậy của backtest rời bỏ chỉ dựa trên AUC: khi gần như mọi khách đều rời đi, AUC vẫn có thể vượt ngưỡng dù nhóm nguy cơ cao không tốt hơn đoán bừa. Có cần thêm ngưỡng hiệu quả so với tỉ lệ rời bỏ nền không?
- Điểm RFM lùi về điểm trung tính khi một chiều không chia được thành 5 nhóm (ví dụ đa số khách chỉ mua một lần), có thể khiến không khách nào được gắn nguy cơ cao. Đây là hành vi chấp nhận được hay phải sửa?
- Watchdog lần chạy mồ côi mở kết nối xuyên tenant chỉ bằng cờ app.is_admin; đã ghi nhận trường hợp lượt quét lỗi vì biến tenant rỗng trên kết nối tái dùng và bản vá chưa nằm trên nhánh main. Bản xây lại bảo đảm lần chạy mồ côi luôn được đóng bằng cách nào?
- North Star theo định nghĩa là tổng doanh thu rủi ro của khách có nhãn nguy cơ HIGH đã được xử lý; mã hiện dùng revenue_at_risk > 0 thay cho nhãn HIGH và lấy revenue_at_risk từ luật 90 ngày của tầng Gold, không từ mô hình rời bỏ. Định nghĩa nào là chuẩn?
- Sidebar đang trỏ tới 5 màn hình chưa dùng được: Phân tích > Phạm vi, Tổng quan > Tuỳ chỉnh, Biểu đồ > Chọn biểu đồ, Biểu đồ > Theo loại, Insight > Tạo Insight. Làm backend cho chúng hay ẩn khỏi menu?
- FRD liệt kê khung MoM và 5Why (FR-ENT-11); backend chỉ có swot, 6w, 2h, fishbone và ràng buộc DB cũng chỉ cho 4 mã này. MoM/YoY, 5Why và khung tuỳ biến có còn trong phạm vi không?
