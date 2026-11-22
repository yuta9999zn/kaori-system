---
code: SRD-ANALYSIS
title: "Đặc tả màn hình: Phân tích và insight"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/ANALYSIS.json
hash: sha256:53f3069231a903f6c90fde43429af462f269452a8a3035744948844ae429cc1c
---

# Đặc tả màn hình: Phân tích và insight

| Mục | Nội dung |
|---|---|
| Phân hệ | Phân tích và insight (ANALYSIS) |
| Tài liệu liên quan | [PRD-ANALYSIS](PRD-ANALYSIS.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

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
## Đặc tả từng màn hình

### SRD-ANALYSIS-1 · Tổng quan phân tích

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/analysis` |
| Tác nhân | MANAGER, ANALYST, OPERATOR, VIEWER |
| Mục tiêu | Xem lại mọi lần phân tích theo 3 nhóm: pipeline, theo tầng, khung |
| Hiện trạng | Đã nối API |
| API dùng | `GET /analytics/runs`<br>`GET /analysis/runs`<br>`GET /frameworks` |
| Use case | UC-ANALYSIS-03 |
| Ghi chú | — |

### SRD-ANALYSIS-2 · Trung tâm phân tích theo tầng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/analysis/hub` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Chọn tầng phân tích và xem lần chạy gần đây |
| Hiện trạng | Đã nối API |
| API dùng | `GET /analysis/runs` |
| Use case | _chưa gắn use case_ |
| Ghi chú | Không có trong sidebar; mục 'Phân tích > Tổng quan' trỏ tới /p2/analysis. |

### SRD-ANALYSIS-3 · Phân tích cơ bản

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/analysis/basic` |
| Tác nhân | MANAGER, ANALYST, OPERATOR |
| Mục tiêu | Chọn một pipeline run và các mẫu để chạy |
| Hiện trạng | Đã nối API |
| API dùng | `GET /pipelines`<br>`GET /analysis/templates`<br>`POST /analysis/runs` |
| Use case | UC-ANALYSIS-03 |
| Ghi chú | — |

### SRD-ANALYSIS-4 · Phân tích trung cấp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/analysis/intermediate` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Chọn 2–5 nguồn, một khung và đặt câu hỏi |
| Hiện trạng | Đã nối API |
| API dùng | `GET /analysis/sources`<br>`POST /analysis/runs` |
| Use case | UC-ANALYSIS-03 |
| Ghi chú | — |

### SRD-ANALYSIS-5 · Phân tích nâng cao

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/analysis/advanced` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Chạy phân tích dùng AI ngoài, có bước duyệt của MANAGER |
| Hiện trạng | Đã nối API |
| API dùng | `GET /analysis/cross-workspaces`<br>`GET /analysis/quota/external-ai`<br>`GET /analysis/sources`<br>`POST /analysis/runs` |
| Use case | UC-ANALYSIS-04 |
| Ghi chú | Danh sách workspace luôn chỉ có workspace hiện tại; trần hạn mức AI ngoài đang viết cứng 100 ở backend. |

### SRD-ANALYSIS-6 · Chi tiết lần phân tích

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/analysis/runs/[id]` |
| Tác nhân | MANAGER, ANALYST, OPERATOR, VIEWER |
| Mục tiêu | Xem nhận xét, khung kết quả, số liệu từng mẫu, khối 'Kiểm chứng mô hình' và duyệt lần chạy nâng cao |
| Hiện trạng | Đã nối API |
| API dùng | `GET /analysis/runs/{run_id}`<br>`POST /analysis/runs/{run_id}/approve` |
| Use case | UC-ANALYSIS-02, UC-ANALYSIS-03, UC-ANALYSIS-04 |
| Ghi chú | — |

### SRD-ANALYSIS-7 · Phạm vi phân tích

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/analysis/scope` |
| Tác nhân | MANAGER |
| Mục tiêu | Cấu hình phạm vi dữ liệu cho từng tầng phân tích |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component gọi /api/v2/enterprise/analysis/scope-policy không tồn tại, rồi hiện chính sách mặc định viết cứng; nút lưu báo lỗi. Sidebar 'Phân tích > Phạm vi' trỏ vào màn hình tĩnh này. |

### SRD-ANALYSIS-8 · Khung phân tích — tổng quan

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/frameworks` |
| Tác nhân | MANAGER, ANALYST, OPERATOR, VIEWER |
| Mục tiêu | Xem danh mục khung và các lần chạy gần đây |
| Hiện trạng | Đã nối API |
| API dùng | `GET /frameworks/templates`<br>`GET /frameworks` |
| Use case | UC-ANALYSIS-05 |
| Ghi chú | Có 2 thẻ dẫn tới MoM/YoY và khung tuỳ biến, là hai màn hình chưa có backend. |

### SRD-ANALYSIS-9 · Khung SWOT

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/frameworks/swot` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Sinh và xem bản SWOT cho một câu hỏi |
| Hiện trạng | Đã nối API |
| API dùng | `GET /pipelines`<br>`POST /frameworks/generate`<br>`GET /frameworks/{run_id}` |
| Use case | UC-ANALYSIS-05 |
| Ghi chú | — |

### SRD-ANALYSIS-10 · Khung 6W

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/frameworks/6w` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Sinh và xem bản 6W cho một câu hỏi |
| Hiện trạng | Đã nối API |
| API dùng | `GET /pipelines`<br>`POST /frameworks/generate`<br>`GET /frameworks/{run_id}` |
| Use case | UC-ANALYSIS-05 |
| Ghi chú | — |

### SRD-ANALYSIS-11 · Khung 2H

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/frameworks/2h` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Sinh và xem bản 2H cho một câu hỏi |
| Hiện trạng | Đã nối API |
| API dùng | `GET /pipelines`<br>`POST /frameworks/generate`<br>`GET /frameworks/{run_id}` |
| Use case | UC-ANALYSIS-05 |
| Ghi chú | — |

### SRD-ANALYSIS-12 · Khung Fishbone

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/frameworks/fishbone-ishikawa` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Sinh và xem sơ đồ nguyên nhân gốc cho một vấn đề |
| Hiện trạng | Đã nối API |
| API dùng | `GET /pipelines`<br>`POST /frameworks/generate`<br>`GET /frameworks/{run_id}` |
| Use case | UC-ANALYSIS-05 |
| Ghi chú | — |

### SRD-ANALYSIS-13 · Khung MoM/YoY

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/frameworks/mom-yoy-analysis` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | So sánh một chỉ số theo tháng hoặc theo năm |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component gọi /api/v2/enterprise/frameworks/mom-yoy/metrics và /api/v2/enterprise/frameworks/generate, cả hai không tồn tại; màn hình chỉ hiện lỗi. Không có trong sidebar, vào được từ trang tổng quan khung. |

### SRD-ANALYSIS-14 · Khung tuỳ biến

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/frameworks/custom-analyst` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Tự định nghĩa các mục của một khung phân tích |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Form chạy phía trình duyệt; nút lưu gọi /api/v2/enterprise/frameworks/custom không tồn tại. Không có trong sidebar. |

### SRD-ANALYSIS-15 · Chọn biểu đồ

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/charts/picker` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Chọn loại biểu đồ cho một nguồn Gold và thêm vào dashboard |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | 15 loại biểu đồ viết cứng trong component. Nguồn dữ liệu gọi /data/gold/features và nút thêm gọi POST /dashboard/widgets, cả hai không có ở backend, nên danh sách nguồn luôn rỗng. Sidebar 'Biểu đồ > Chọn biểu đồ' trỏ vào đây; /p2/charts chỉ redirect tới trang này. |

### SRD-ANALYSIS-16 · Biểu đồ theo loại

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/charts/categories` |
| Tác nhân | MANAGER, ANALYST, OPERATOR, VIEWER |
| Mục tiêu | Tra cứu các loại biểu đồ theo mục đích phân tích |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Trang tham khảo tĩnh, không gọi API. Sidebar 'Biểu đồ > Theo loại' trỏ vào đây. |

### SRD-ANALYSIS-17 · Trang chủ doanh nghiệp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/dashboard/overview` |
| Tác nhân | MANAGER, ANALYST, OPERATOR, VIEWER |
| Mục tiêu | Xem North Star, NOV, hạn mức, lần phân tích gần nhất, cảnh báo và insight |
| Hiện trạng | Đã nối API |
| API dùng | `GET /dashboard/state`<br>`GET /dashboard/north-star`<br>`GET /billing/summary`<br>`GET /insights/feed`<br>`GET /economics/nov/trend`<br>`GET /dossiers`<br>`GET /analysis/runs`<br>`GET /dashboard/widgets` |
| Use case | UC-ANALYSIS-06 |
| Ghi chú | Sidebar 'Tổng quan > Bảng điều khiển' trỏ /p2/dashboard, trang đó chỉ redirect tới đây. |

### SRD-ANALYSIS-18 · Tuỳ chỉnh dashboard

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/dashboard/customize` |
| Tác nhân | MANAGER |
| Mục tiêu | Thêm, bớt, sắp xếp widget của trang chủ |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component gọi /dashboard/preferences (GET và PATCH) không tồn tại ở backend: luôn hiện bố cục mặc định viết cứng, nút lưu báo lỗi, và trang chủ không đọc bố cục này. Sidebar 'Tổng quan > Tuỳ chỉnh' trỏ vào màn hình tĩnh này. |

### SRD-ANALYSIS-19 · Tất cả insight

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/insights/list` |
| Tác nhân | MANAGER, ANALYST, OPERATOR, VIEWER |
| Mục tiêu | Xem và lọc các thẻ insight của lần phân tích gần nhất |
| Hiện trạng | Đã nối API |
| API dùng | `GET /insights/feed`<br>`GET /dashboard/north-star` |
| Use case | UC-ANALYSIS-06 |
| Ghi chú | Backend chỉ trả tiêu đề, nội dung, loại; mức ảnh hưởng suy từ loại, còn trạng thái, giá trị chỉ số và doanh thu rủi ro là giá trị mặc định ở trình duyệt. Lọc chạy phía trình duyệt, không phân trang. Sidebar 'Insight > Tất cả Insight' trỏ /p2/insights, trang đó redirect tới đây. |

### SRD-ANALYSIS-20 · Tạo insight

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/insights/generate` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Tạo insight theo câu hỏi trên một nguồn Gold hoặc một pipeline run |
| Hiện trạng | Nối một phần |
| API dùng | `GET /pipelines` |
| Use case | _chưa gắn use case_ |
| Ghi chú | Wizard 4 bước. Bước gửi gọi POST /insights/generate và danh sách nguồn Gold gọi /data/gold/features — cả hai không có ở backend; danh sách run đọc khoá items trong khi GET /pipelines trả khoá data, nên cũng rỗng. Sidebar 'Insight > Tạo Insight' trỏ vào màn hình chưa dùng được này. |

### SRD-ANALYSIS-21 · Chi tiết insight

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/insights/id-detail` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Xem insight theo 3 tuyến và chuyển thành quyết định |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component gọi /insights/{id} (GET, PATCH) và /insights/{id}/convert, đều không tồn tại ở backend; màn hình chỉ hiện lỗi. Không có route /p2/insights/[id] mà trang tạo insight chuyển tới. |

### SRD-ANALYSIS-22 · Bản đồ sức khoẻ doanh nghiệp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/maturity` |
| Tác nhân | MANAGER, ANALYST, VIEWER |
| Mục tiêu | Chạy và xem đánh giá 5 trục, giai đoạn, nhận định và so sánh ngành |
| Hiện trạng | Đã nối API |
| API dùng | `POST /maturity/assess`<br>`GET /maturity/latest` |
| Use case | UC-ANALYSIS-07 |
| Ghi chú | — |

### SRD-ANALYSIS-23 · Giá trị AI — NOV và ROI

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/economics` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem NOV tháng mới nhất, xu hướng 6 tháng và trạng thái ROI-Hybrid |
| Hiện trạng | Đã nối API |
| API dùng | `GET /economics/nov/current`<br>`GET /economics/nov/trend`<br>`GET /economics/roi/subscription` |
| Use case | UC-ANALYSIS-08 |
| Ghi chú | — |
