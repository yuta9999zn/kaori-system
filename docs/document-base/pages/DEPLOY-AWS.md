---
code: DEPLOY-AWS
title: "Kiến trúc triển khai trên AWS: scale và doanh nghiệp nhiều pháp nhân"
doc_type: architecture
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/architecture/DEPLOY-AWS.md
hash: sha256:76be0a9aae198d0999e90e1f4a2e3553f251556176d5e17ce3ff8c1efc033370
---

# Kiến trúc triển khai trên AWS: scale và doanh nghiệp nhiều pháp nhân

> Phân tích ngày 22/11/2026 theo yêu cầu của Product Owner: cấu trúc ở [REBUILD-RUST](REBUILD-RUST.md) có đưa lên AWS được không, có scale lớn được không, và có phục vụ được một doanh nghiệp có trụ sở cùng chi nhánh trong và ngoài nước không. Chưa có hạ tầng AWS nào được dựng; các lựa chọn ở mục 7 cần Product Owner xác nhận.

## 1. Kết luận

Cấu trúc một tiến trình chia crate **đưa lên AWS được và scale ngang được**, với điều kiện giữ ba tính chất: tiến trình không giữ trạng thái, việc nặng tách khỏi đường phục vụ request, và mọi truy cập dữ liệu đi qua một lớp biết tenant. Hai điểm đầu là kỷ luật khi viết mã; điểm thứ ba đã nằm trong thiết kế (`TenantTx`).

Cấu trúc đó **chưa đủ** cho doanh nghiệp nhiều pháp nhân ở nhiều nước. Thiếu bốn thứ, đều phải thiết kế từ đầu vì sửa sau rất đắt:

| # | Thiếu | Hệ quả nếu để sau |
|---|---|---|
| 1 | Nơi dữ liệu của từng pháp nhân được phép nằm (data residency) | Phải di chuyển dữ liệu khách đang chạy sang vùng khác |
| 2 | Quyền xem hợp nhất nhiều pháp nhân mà không dùng quyền admin toàn hệ thống | Hoặc không làm được báo cáo tập đoàn, hoặc mở quyền quá rộng |
| 3 | Tiền tệ, múi giờ, ngôn ngữ theo pháp nhân và chi nhánh | Số liệu hợp nhất sai |
| 4 | Tách khách lớn ra hạ tầng riêng | Một khách lớn làm chậm mọi khách khác |

## 2. Đánh giá từng yêu cầu

| Yêu cầu | Thiết kế hiện tại | Điều chỉnh |
|---|---|---|
| Chạy trên AWS | Một image, cấu hình qua biến môi trường, log ra `stdout` | Dùng dịch vụ quản lý sẵn thay cho thứ tự vận hành (mục 3) |
| Scale khi nhiều request | Tiến trình không trạng thái; phiên và hạn mức nằm ở Redis và Postgres | Chạy nhiều bản sau bộ cân bằng tải, tự co giãn theo tải |
| Việc nặng (làm sạch tệp lớn, gọi LLM, phân tích) | Kế hoạch ban đầu chạy chung tiến trình | **Tách vai trò:** cùng một image chạy ở hai vai `api` và `worker`, nối bằng hàng đợi; mỗi vai co giãn riêng |
| Cơ sở dữ liệu lớn dần | Một Postgres | Một bản ghi và nhiều bản đọc; truy vấn báo cáo đi bản đọc |
| Khách rất lớn | Mọi tenant chung một cơ sở dữ liệu, cách ly bằng RLS | **Hai bậc tenancy:** dùng chung (mặc định) và riêng (khách lớn có cơ sở dữ liệu riêng) |
| Nhiều nước | Chưa có | **Cell theo vùng** (mục 5) |
| Sự cố một vùng | Chưa có | Sao lưu liên vùng; mục tiêu khôi phục do Product Owner đặt |

Bài học đã trả giá ở hệ thống cũ: ai-orchestrator chạy hai worker trong 768 MiB, nạp 31 nghìn dòng vào bộ nhớ làm tiến trình bị hệ điều hành dừng, và lần chạy phân tích kẹt ở trạng thái đang chạy. Tách vai `worker` cùng hàng đợi có thử lại là cách sửa tận gốc.

## 3. Kiến trúc trên AWS

```mermaid
flowchart TB
    U["Người dùng: trụ sở và chi nhánh"] --> R53["Route 53"]
    R53 --> CF["CloudFront + WAF"]
    CF --> WEB["Next.js (ECS Fargate)"]
    CF --> ALB["Application Load Balancer"]
    subgraph CELL["Một cell = một vùng AWS"]
        ALB --> API["kaori-server vai api<br/>tự co giãn theo tải"]
        API --> Q[("SQS: hàng đợi việc")]
        Q --> WRK["kaori-server vai worker<br/>tự co giãn theo độ dài hàng đợi"]
        API & WRK --> AUR[("Aurora PostgreSQL<br/>1 bản ghi, nhiều bản đọc, RLS")]
        API & WRK --> RED[("ElastiCache Redis")]
        WRK --> S3[("S3: tệp gốc và tài liệu<br/>mã hoá KMS, tiền tố theo tenant")]
        WRK --> LLM["LLM: Qwen tự chạy trên GPU"]
        WRK -.consent.-> BED["Amazon Bedrock"]
        API & WRK --> SEC["Secrets Manager + KMS"]
        API & WRK --> OBS["CloudWatch Logs, số đo, dấu vết"]
    end
```

| Thành phần của hệ thống cũ | Trên AWS | Lý do |
|---|---|---|
| api-gateway (Java) | ALB và lớp cửa vào trong `kaori-server` | Bớt một tiến trình phải vận hành |
| Sáu service | Một image `kaori-server`, hai vai `api` và `worker`, trên ECS Fargate | Không phải quản máy chủ; mỗi vai co giãn riêng |
| Postgres tự chạy | Aurora PostgreSQL | Tự sao lưu, khôi phục theo thời điểm, bản đọc, pgvector |
| Redis tự chạy | ElastiCache | Như cũ, có dự phòng |
| Kafka và ZooKeeper | SQS và bảng hàng đợi trong Postgres | Bỏ hai container; quyết định R3 đã chốt |
| MinIO | S3 | Cùng giao diện lập trình |
| Vault | Secrets Manager và KMS | K-18 giữ nguyên nghĩa: một kho bí mật duy nhất |
| Ollama trên máy | GPU tự chạy trong cell, hoặc Bedrock khi tenant có consent | K-4: mặc định là mô hình không gửi dữ liệu ra ngoài |
| Jaeger, Prometheus, Loki | CloudWatch và bộ thu OpenTelemetry | Xem [ERR-LOG](ERR-LOG.md) |

Toàn bộ hạ tầng khai bằng mã (Terraform), không bấm tay trên bảng điều khiển, để dựng một cell mới là chạy lại cùng bộ mã với tham số vùng khác.

## 4. Ba nấc scale

Không dựng nấc sau khi chưa cần. Mỗi nấc có dấu hiệu để chuyển.

| Nấc | Cấu hình | Chuyển lên khi |
|---|---|---|
| N1 | Một cell, một vùng. `api` và `worker` mỗi vai tối thiểu hai bản ở hai vùng sẵn sàng. Aurora một bản ghi, một bản đọc | Bắt đầu ở đây |
| N2 | Thêm bản đọc; truy vấn báo cáo đi bản đọc. `worker` co giãn theo hàng đợi. Khách lớn được tách sang cơ sở dữ liệu riêng trong cùng cell | Bản ghi của Aurora quá tải kéo dài, hoặc một tenant chiếm phần lớn tải |
| N3 | Nhiều cell ở nhiều vùng. Mỗi tenant có một cell nhà | Có khách bắt buộc dữ liệu nằm ở nước khác, hoặc người dùng ở xa bị chậm |

Thứ làm được N2 và N3 mà không viết lại: mã nghiệp vụ không tự mở kết nối. Nó xin `TenantTx` từ `kaori-db`, và `kaori-db` quyết định tenant này nằm ở cơ sở dữ liệu nào.

## 5. Doanh nghiệp có trụ sở và chi nhánh trong và ngoài nước

### 5.1 Mô hình tổ chức

Schema hiện tại đã có khung cho tập đoàn (xem MIG-046 và MIG-055):

```text
workspace                      khách hàng ký hợp đồng với Kaori
└── corporate_group            tập đoàn
    └── business_division      mảng kinh doanh
        └── enterprise         pháp nhân (đơn vị cách ly dữ liệu bằng RLS)
            ├── enterprise con (parent_enterprise_id)
            └── branch         chi nhánh, có múi giờ
                └── department phòng ban
```

Còn thiếu cho trường hợp nhiều nước:

| Thiếu | Đặt ở đâu | Dùng để |
|---|---|---|
| Quốc gia và vùng lưu dữ liệu | `enterprises.country_code`, `enterprises.home_cell` | Quyết định dữ liệu của pháp nhân nằm ở cell nào |
| Tiền tệ hạch toán | `enterprises.base_currency`; bảng tỉ giá theo ngày | Báo cáo hợp nhất quy về một tiền tệ, ghi rõ tỉ giá dùng |
| Ngôn ngữ và định dạng mặc định | `enterprises.locale`, `branches.locale` | Giao diện, báo cáo, thư |
| Lịch làm việc và ngày nghỉ theo nước | bảng lịch theo `country_code` | Hạn duyệt, lịch báo cáo |

### 5.2 Xem hợp nhất mà không mở quyền quá rộng

Hiện có đúng hai mức: một tenant, hoặc admin toàn hệ thống. Giám đốc tài chính tập đoàn cần mức ở giữa: xem các pháp nhân của tập đoàn mình, không hơn.

Thiết kế: phiên làm việc mang một **phạm vi pháp nhân** là danh sách các `enterprise_id` người đó được cấp. Policy RLS so `enterprise_id` với danh sách này. `TenantTx` nhận phạm vi từ quyền đã cấp trong cơ sở dữ liệu, không từ request (K-12). Quyền admin toàn hệ thống (`AdminTx`) chỉ còn dùng cho nhân viên Kaori và việc nền.

| Vai trò | Phạm vi |
|---|---|
| Nhân viên chi nhánh | Một pháp nhân, lọc thêm theo chi nhánh và phòng ban (ABAC) |
| Giám đốc pháp nhân | Một pháp nhân |
| Lãnh đạo mảng | Các pháp nhân thuộc một mảng |
| Lãnh đạo tập đoàn | Mọi pháp nhân của tập đoàn |

### 5.3 Dữ liệu ở nhiều nước

Mỗi pháp nhân có một cell nhà. Dữ liệu gốc và dữ liệu cá nhân của pháp nhân **không rời cell nhà**. Báo cáo hợp nhất của tập đoàn đọc số liệu tổng hợp (tầng Gold), không đọc dòng dữ liệu gốc ở cell khác.

```mermaid
flowchart LR
    subgraph VN["Cell A: pháp nhân tại Việt Nam"]
        A1["Dữ liệu gốc + dữ liệu cá nhân"] --> A2["Số liệu tổng hợp"]
    end
    subgraph JP["Cell B: pháp nhân tại Nhật"]
        B1["Dữ liệu gốc + dữ liệu cá nhân"] --> B2["Số liệu tổng hợp"]
    end
    A2 --> G["Báo cáo hợp nhất tập đoàn"]
    B2 --> G
```

Danh tính dùng chung giữa các cell: một người đăng nhập một lần (SSO của doanh nghiệp), token ghi cell nhà và phạm vi pháp nhân; request được định tuyến tới đúng cell.

:::warning Cần tư vấn pháp lý
Việc dữ liệu cá nhân được phép lưu ở đâu và chuyển qua biên giới thế nào tuỳ luật từng nước (Việt Nam, Nhật Bản, Liên minh châu Âu…). Thiết kế cell cho phép đáp ứng yêu cầu "dữ liệu ở trong nước"; yêu cầu cụ thể của từng khách phải do bộ phận pháp lý xác nhận, không suy ra từ tài liệu này.
:::

## 6. Điều chỉnh đưa vào kế hoạch Rust

| Điều chỉnh | Lát cắt |
|---|---|
| Một image, hai vai `api` và `worker` chọn bằng `KAORI_ROLE` | S0 |
| Mọi dòng log mang `cell`; xem [ERR-LOG](ERR-LOG.md) | S0, đã làm |
| `TenantTx` nhận phạm vi pháp nhân và hỏi `kaori-db` tenant nằm ở đâu | S0 và S1 |
| Việc nặng đi qua hàng đợi có thử lại và hàng đợi lỗi (DLQ) | S4 |
| Cột quốc gia, cell nhà, tiền tệ, ngôn ngữ; bảng tỉ giá | S3 |
| Phạm vi pháp nhân trong RLS và trong token | S1 và S3 |
| Hạ tầng bằng Terraform; đường triển khai từ CI lên ECS | Trước khi có khách trên AWS |

## 7. Quyết định cần Product Owner xác nhận

| # | Câu hỏi | Mặc định đề xuất |
|---|---|---|
| A1 | Vùng AWS đầu tiên | Singapore (`ap-southeast-1`); thêm Tokyo (`ap-northeast-1`) khi có pháp nhân tại Nhật yêu cầu dữ liệu ở Nhật |
| A2 | ECS Fargate hay Kubernetes (EKS) | ECS Fargate: ít thứ phải vận hành; chuyển sang EKS khi có nhu cầu Fargate không đáp ứng |
| A3 | LLM trên AWS | Qwen tự chạy trên GPU trong cell làm mặc định (giữ K-4); Bedrock chỉ khi tenant có consent |
| A4 | Thay Vault bằng Secrets Manager và KMS | Đồng ý; K-18 sửa chữ thành "một kho bí mật duy nhất" |
| A5 | Mục tiêu khôi phục sau sự cố (mất tối đa bao nhiêu dữ liệu, ngừng tối đa bao lâu) | Product Owner đặt con số; hạ tầng thiết kế theo con số đó |
