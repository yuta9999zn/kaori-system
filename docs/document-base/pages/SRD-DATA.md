---
code: SRD-DATA
title: "Đặc tả màn hình: Dữ liệu và pipeline"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/DATA.json
hash: sha256:593ad6a8bcdac77d2b79a873c95114ad09695b71010fb273eabfceb0add8217e
---

# Đặc tả màn hình: Dữ liệu và pipeline

| Mục | Nội dung |
|---|---|
| Phân hệ | Dữ liệu và pipeline (DATA) |
| Tài liệu liên quan | [PRD-DATA](PRD-DATA.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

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
## Đặc tả từng màn hình

### SRD-DATA-1 · Lịch sử chạy pipeline

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem danh sách run, trạng thái, lỗi và mở lại wizard của một run |
| Hiện trạng | Đã nối API |
| API dùng | `GET /pipelines` |
| Use case | UC-DATA-05, UC-DATA-08 |
| Ghi chú | SSE bị tắt trong component (SSE_ENABLED=false) vì nó trỏ tới /pipelines/stream/token và /pipelines/events không tồn tại ở backend; danh sách chỉ làm mới thủ công. |

### SRD-DATA-2 · Tạo pipeline mới

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/new` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Giới thiệu 5 bước và chọn loại nguồn trước khi vào wizard |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | UC-DATA-01 |
| Ghi chú | Trang tĩnh, không gọi API: pipeline_run chỉ được tạo bởi POST /upload ở bước 1. Có 3 lựa chọn nguồn (upload, silver, template) nhưng bước 1 không đọc tham số source, nên chỉ luồng upload hoạt động. Sidebar 'Pipelines > Tạo mới' trỏ vào đây. |

### SRD-DATA-3 · Bước 1 — Tải file

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/new/upload` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Kéo thả file, theo dõi tiến độ và nhận run_id |
| Hiện trạng | Đã nối API |
| API dùng | `POST /upload`<br>`GET /upload/{run_id}/status`<br>`GET /workflows/{workflow_id}/tree` |
| Use case | UC-DATA-01 |
| Ghi chú | GET /workflows/{workflow_id}/tree chỉ gọi khi mở từ một bước workflow. |

### SRD-DATA-4 · Điều hướng wizard theo trạng thái

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/[id]` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Đọc trạng thái run và chuyển tới đúng bước |
| Hiện trạng | Đã nối API |
| API dùng | `GET /upload/{run_id}/status` |
| Use case | UC-DATA-05 |
| Ghi chú | Bảng ánh xạ có nhánh analyzing và analysis_complete, nhưng không đoạn mã nào ghi hai trạng thái này vào pipeline_runs. |

### SRD-DATA-5 · Bước 1 — Tóm tắt file đã tải

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/[id]/step-1-upload` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem tên file gốc, số dòng Bronze/Silver và điểm chất lượng của run có sẵn |
| Hiện trạng | Đã nối API |
| API dùng | `GET /upload/{run_id}/status` |
| Use case | UC-DATA-01 |
| Ghi chú | — |

### SRD-DATA-6 · Bước 2 — Xác nhận cột

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/[id]/step-2-columns` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Xác nhận hoặc sửa ánh xạ cột về trường chuẩn |
| Hiện trạng | Đã nối API |
| API dùng | `POST /schema`<br>`GET /schema/fields`<br>`POST /schema/confirm` |
| Use case | UC-DATA-02 |
| Ghi chú | — |

### SRD-DATA-7 · Bước 3 — Làm sạch

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/[id]/step-3-clean` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Chọn luật làm sạch và áp dụng để tạo Silver |
| Hiện trạng | Đã nối API |
| API dùng | `POST /clean/suggestions`<br>`POST /clean/apply`<br>`GET /upload/{run_id}/status` |
| Use case | UC-DATA-03 |
| Ghi chú | — |

### SRD-DATA-8 · Bước 4 — Chọn phân tích

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/[id]/step-4-analyze` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Chọn mẫu phân tích, tham số cột và bật/tắt AI ngoài |
| Hiện trạng | Đã nối API |
| API dùng | `GET /analytics/templates`<br>`POST /analytics/runs` |
| Use case | _chưa gắn use case_ |
| Ghi chú | Engine phân tích thuộc phân hệ ANALYSIS. |

### SRD-DATA-9 · Bước 5 — Kết quả

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/[id]/step-5-results` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem tóm tắt, KPI, biểu đồ và nhận xét AI của lần phân tích |
| Hiện trạng | Nối một phần |
| API dùng | `GET /analytics/runs/{analysis_run_id}`<br>`GET /analytics/templates` |
| Use case | _chưa gắn use case_ |
| Ghi chú | Cần tham số ?run_id= là mã analysis run. Nút tải CSV gọi /analytics/runs/{id}/export.csv — endpoint này không có ở backend nên nút báo lỗi. |

### SRD-DATA-10 · Dấu vết làm sạch

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/pipelines/[id]/lineage` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem từng luật đã chạm bao nhiêu dòng, ở cột nào, kèm mẫu trước/sau |
| Hiện trạng | Đã nối API |
| API dùng | `GET /pipelines/{run_id}/lineage` |
| Use case | UC-DATA-04 |
| Ghi chú | — |

### SRD-DATA-11 · Khám phá dữ liệu

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/data` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem tổng quan Bronze, Silver, Gold và hoạt động gần nhất |
| Hiện trạng | Đã nối API |
| API dùng | `GET /data/explorer` |
| Use case | UC-DATA-06 |
| Ghi chú | — |

### SRD-DATA-12 · Bronze — file gốc

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/data/bronze` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Duyệt file Bronze, xem mẫu dòng gốc và truy vết file |
| Hiện trạng | Đã nối API |
| API dùng | `GET /data/bronze/files`<br>`GET /data/bronze/files/{file_id}/sample`<br>`GET /data/lineage` |
| Use case | UC-DATA-06 |
| Ghi chú | — |

### SRD-DATA-13 · Silver — dữ liệu đã sạch

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/data/silver` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Duyệt dataset Silver, xem mẫu, truy vết và tải CSV/Parquet |
| Hiện trạng | Đã nối API |
| API dùng | `GET /data/silver/datasets`<br>`GET /data/silver/datasets/{file_id}/sample`<br>`GET /data/silver/datasets/{file_id}/export`<br>`GET /data/lineage` |
| Use case | UC-DATA-06, UC-DATA-07 |
| Ghi chú | — |

### SRD-DATA-14 · Gold — theo khách hàng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/data/gold` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Duyệt gold_features theo khách hàng, lọc theo đã xử lý và tải về |
| Hiện trạng | Đã nối API |
| API dùng | `GET /data/gold/customers`<br>`GET /data/gold/customers/export` |
| Use case | UC-DATA-06, UC-DATA-07 |
| Ghi chú | — |

### SRD-DATA-15 · Auto DB — trung tâm

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/auto-db` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Xem tổng quan lược đồ, đề xuất và form đã sinh |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component gọi /auto-db/summary nhưng backend không có endpoint nào dưới /auto-db, nên màn hình chỉ hiện lỗi. Không có trong sidebar (nhóm Auto DB đã gỡ). |

### SRD-DATA-16 · Auto DB — đề xuất lược đồ

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/auto-db/schema-suggestion` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Xem và duyệt lược đồ bảng do AI đề xuất |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Dữ liệu bảng đề xuất viết cứng trong component; nút commit gọi endpoint không tồn tại. Không có trong sidebar. |

### SRD-DATA-17 · Auto DB — sinh form

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/auto-db/form-generate` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Sinh form CRUD từ một lược đồ |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Danh sách lược đồ viết cứng; chỉ xem trước và sao chép mã mẫu. Không có trong sidebar. |

### SRD-DATA-18 · Auto DB — xu hướng chất lượng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/auto-db/quality-trend` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Theo dõi điểm chất lượng theo dataset trong 30 ngày |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Toàn bộ số liệu viết cứng trong component, không gọi API. Không có trong sidebar. |
