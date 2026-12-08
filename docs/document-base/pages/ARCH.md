---
code: ARCH
title: "Kiến trúc hệ thống: sẵn sàng cho cloud khi chưa có cloud"
doc_type: architecture
version: 0.10.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/architecture/ARCH.md
hash: sha256:4ce6c1ae19865a496c1cf4789d9503a164b1ebaed6e05740345c7bb6a4f6d4f8
---

# Kiến trúc hệ thống: sẵn sàng cho cloud khi chưa có cloud

> Yêu cầu của Product Owner (CR-006): hiện chưa triển khai AWS, nhưng kiến trúc phải để khi có AWS thì triển khai nhanh. Tài liệu này mô tả kiến trúc độc lập với nơi chạy. Ánh xạ sang dịch vụ AWS và kịch bản scale ở [DEPLOY-AWS](DEPLOY-AWS.md); thứ tự xây ở [REBUILD-RUST](REBUILD-RUST.md).

## 1. Nguyên tắc: mã nghiệp vụ không biết mình chạy ở đâu

Mã nghiệp vụ chỉ nói chuyện với **cổng** (một giao diện lập trình do Kaori định nghĩa). Mỗi cổng có nhiều **bộ nối**: một bộ cho máy lập trình và máy chủ đơn, một bộ cho AWS. Chọn bộ nối nào là việc của cấu hình lúc khởi động.

Hệ quả kiểm chứng được: ngày có AWS, việc phải làm là viết các bộ nối AWS và khai hạ tầng; không sửa một dòng mã nghiệp vụ nào (AC-005).

```mermaid
flowchart TB
    subgraph APP["Mã nghiệp vụ (các crate miền)"]
        D["kaori-pipeline · kaori-llm · kaori-documents · kaori-workflow · …"]
    end
    subgraph PORTS["Cổng (kaori-infra)"]
        P1["Database"]
        P2["JobQueue"]
        P3["ObjectStore"]
        P4["SecretStore"]
        P5["Cache"]
        P6["LlmProvider"]
        P7["Mailer"]
        P8["Telemetry"]
    end
    D --> PORTS
    subgraph LOCAL["Bộ nối: máy lập trình và máy chủ đơn"]
        L["Postgres · bảng hàng đợi · thư mục tệp · biến môi trường · Redis · Ollama · SMTP · stdout"]
    end
    subgraph AWS["Bộ nối: AWS"]
        A["Aurora · SQS · S3 · Secrets Manager · ElastiCache · GPU hoặc Bedrock · SES · CloudWatch"]
    end
    PORTS --> LOCAL
    PORTS -.khi có AWS.-> AWS
```

## 2. Tám cổng

| Cổng | Mã nghiệp vụ cần gì | Bộ nối hiện tại | Bộ nối AWS | Ghi chú |
|---|---|---|---|---|
| `Database` | Giao dịch có ngữ cảnh tenant (`TenantTx`, `AdminTx`) | Postgres | Aurora PostgreSQL | Cùng giao thức; chỉ đổi địa chỉ. Bộ định tuyến tenant quyết định dùng cơ sở dữ liệu nào |
| `JobQueue` | Xếp việc, nhận việc, báo xong, thử lại, hàng đợi lỗi | Bảng hàng đợi trong Postgres | SQS | Ngữ nghĩa "giao ít nhất một lần"; việc phải idempotent (K-13) |
| `ObjectStore` | Ghi, đọc, xoá tệp theo khoá có tiền tố tenant | Thư mục trên đĩa, hoặc MinIO | S3 | Tầng Bronze chỉ ghi thêm (K-2) |
| `SecretStore` | Đọc bí mật theo tên | Biến môi trường (chỉ ngoài production) | Secrets Manager và KMS | Production cấm bộ nối biến môi trường (K-18) |
| `Cache` | Hạn mức, khoá phân tán | Redis | ElastiCache | Chưa có cổng này: giới hạn tần suất đăng nhập tạm đếm trong bộ nhớ từng tiến trình ([BASE](BASE.md) mục 9.2), là ngoại lệ có thời hạn của điều kiện "không trạng thái". Mất cache không được làm sai dữ liệu. Khoá idempotency (K-13) nằm trong Postgres, cùng độ bền với dữ liệu ([BASE](BASE.md) mục 9) |
| `LlmProvider` | Sinh văn bản, embedding | Ollama | GPU tự chạy; Bedrock khi có consent | Chỉ `kaori-llm` dùng cổng này (K-3) |
| `Mailer` | Gửi thư từ hàng đợi thư | SMTP | SES | Thư nằm trong bảng hàng đợi trước khi gửi |
| `Telemetry` | Ghi sự kiện, số đo, dấu vết | JSON ra `stdout` | CloudWatch và bộ thu OpenTelemetry | Ứng dụng luôn ghi ra `stdout`; nền tảng chạy lo việc thu |

Ngoài tám cổng của nền, module có thể cần cổng riêng tới một nguồn bên ngoài. Cổng như vậy cũng nằm ở `kaori-infra`, theo đúng ba quy tắc dưới đây, và được giao cho module theo [BASE](BASE.md) mục 10 (dịch vụ hạ tầng). Hiện có một: `WeatherSource` (thời tiết theo ngày ở một toạ độ, tìm toạ độ theo tên), bộ nối Open-Meteo và bộ nối trong bộ nhớ, dùng cho module `rivals` ([PLAN-RIVALS](PLAN-RIVALS.md) D29). Cổng gọi ra ngoài như vậy chỉ gửi dữ liệu không có thông tin của khách (ở đây: toạ độ, khoảng ngày, tên thành phố). Tên thành phố là chữ tự do người quản lý gõ và được gửi nguyên văn, nên màn hình nhắc chỉ nhập tên thành phố, và mỗi lần gửi có dòng nhật ký kiểm toán. Cổng loại này có bộ kiểm thử hợp đồng như tám cổng của nền; bộ nối HTTP được kiểm với máy chủ giả tại chỗ, không gọi mạng thật trong CI.

Ba quy tắc cho mọi cổng:

1. Cổng mô tả **điều nghiệp vụ cần**, không mô tả dịch vụ của một nhà cung cấp. Không có khái niệm nào của SQS hay S3 lọt vào chữ ký của cổng.
2. Mỗi cổng có một **bộ kiểm thử hợp đồng** dùng chung: bộ nối nào cũng phải qua đúng bộ đó. Bộ nối AWS viết sau vẫn được kiểm bằng cùng tiêu chuẩn.
3. Có một **bộ nối trong bộ nhớ** cho kiểm thử, để kiểm thử nghiệp vụ không cần hạ tầng.

## 3. Mười hai điều kiện để một image chạy được ở mọi nơi

| # | Điều kiện | Cách kiểm |
|---|---|---|
| 1 | Một image duy nhất cho mọi môi trường | Cùng mã băm của image ở máy thử và production |
| 2 | Mọi cấu hình qua biến môi trường, có giá trị mặc định cho máy lập trình | Khởi động với cấu hình thiếu thì báo rõ thiếu gì rồi dừng |
| 3 | Tiến trình không giữ trạng thái: không tệp tạm phải sống qua request, không bộ nhớ dùng chung giữa các request | Chạy hai bản sau bộ cân bằng tải cho cùng kết quả |
| 4 | Hai vai từ cùng image: `api` và `worker`, chọn bằng `KAORI_ROLE` | Mỗi vai tăng giảm số bản độc lập |
| 5 | Việc lâu hơn vài giây đi qua `JobQueue` | Không handler nào chờ việc nặng |
| 6 | Mọi việc nền idempotent và có nhịp tim | Chạy lại việc không tạo bản ghi trùng; im lặng thì có báo động |
| 7 | Log ra `stdout`, một dòng JSON mỗi sự kiện, mang `cell` | [ERR-LOG](ERR-LOG.md) |
| 8 | Có địa chỉ kiểm sống (`/health`) và kiểm sẵn sàng (`/ready`) | Bộ cân bằng tải chỉ gửi request cho bản đã sẵn sàng |
| 9 | Dừng êm: thôi nhận việc mới, làm xong việc dở | Triển khai bản mới không làm rơi request |
| 10 | Migration chạy như một bước riêng, tương thích ngược một phiên bản | Bản cũ và bản mới chạy song song được trong lúc triển khai |
| 11 | Không giả định về mạng nội bộ, tên máy, đường dẫn tuyệt đối | Chạy được trong container với hệ tệp chỉ đọc |
| 12 | Bí mật chỉ qua `SecretStore` | Không bí mật trong image, mã nguồn hay log |

## 4. Bốn cách triển khai từ cùng một image

| Cách | Dùng khi | Thành phần |
|---|---|---|
| Máy lập trình | Phát triển | Một tiến trình chạy cả hai vai; Postgres và Redis trong Docker; tệp trên đĩa; Ollama |
| Máy chủ đơn | Thử nghiệm với khách đầu tiên, trước khi có AWS | Docker Compose: `api`, `worker`, Postgres, Redis, frontend; sao lưu cơ sở dữ liệu hằng ngày ra nơi khác |
| Một cell trên AWS | Production | [DEPLOY-AWS](DEPLOY-AWS.md) mục 3 |
| Nhiều cell | Nhiều nước, khách rất lớn | [DEPLOY-AWS](DEPLOY-AWS.md) mục 4 và 5 |

Chuyển từ cách trên xuống cách dưới chỉ đổi cấu hình và bộ nối, và di chuyển dữ liệu một lần (sao lưu Postgres rồi khôi phục vào Aurora; chép tệp lên S3).

## 5. Cấu hình

| Biến | Nghĩa | Mặc định ở máy lập trình |
|---|---|---|
| `KAORI_ENV` | `local`, `staging`, `production` | `local` |
| `KAORI_ROLE` | `api`, `worker`, hoặc `all` | `all` |
| `KAORI_CELL` | Tên cell đang phục vụ | `local` |
| `KAORI_BIND` | Địa chỉ lắng nghe | `0.0.0.0:8090` |
| `KAORI_QUEUE` | `memory` (chỉ khi một tiến trình chạy cả hai vai), `postgres`, `sqs` | `memory` |
| `KAORI_OBJECT_STORE` | `fs`, `s3` | `fs` |
| `KAORI_SECRETS` | `env`, `aws` | `env` |
| `KAORI_OBJECT_ROOT` | Thư mục gốc của kho tệp khi `KAORI_OBJECT_STORE=fs` | `./.data/objects` |
| `KAORI_LLM` | `ollama`, `bedrock` (chưa có; thêm ở lát S5) | `ollama` |
| `KAORI_LOG_LEVEL`, `KAORI_REQUEST_TIMEOUT_S` | Xem [ERR-LOG](ERR-LOG.md) | `info`, 30 |

Ở `production`, tiến trình từ chối khởi động nếu `KAORI_SECRETS=env` (K-18).

## 6. Dữ liệu của doanh nghiệp nhiều pháp nhân

Ba quyết định về dữ liệu phải có từ đầu, dù chưa có khách nhiều pháp nhân, vì thêm sau rất đắt:

1. **Mỗi pháp nhân mang `home_cell`.** Hôm nay mọi pháp nhân có cùng một giá trị. Khi có cell thứ hai, bộ định tuyến tenant đã có sẵn chỗ để hỏi.
2. **Phạm vi pháp nhân thay cho quyền toàn hệ thống.** `TenantTx` nhận một danh sách pháp nhân được phép; danh sách một phần tử là trường hợp thường gặp.
3. **Khoá tệp và khoá hàng đợi luôn có tiền tố tenant.** Tách một khách lớn ra hạ tầng riêng là chép theo tiền tố.

Chi tiết mô hình tổ chức, tiền tệ, múi giờ và xem hợp nhất: [DEPLOY-AWS](DEPLOY-AWS.md) mục 5.

## 7. Việc phải làm vào ngày có AWS

| # | Việc | Loại |
|---|---|---|
| 1 | Hoàn thành thủ tục chuyển dữ liệu cá nhân ra nước ngoài cho vùng Tokyo (GAP-033); vùng và mục tiêu khôi phục đã chốt ([DEPLOY-AWS](DEPLOY-AWS.md) mục 7 và 8) | Pháp lý |
| 2 | Khai hạ tầng bằng Terraform: mạng, Aurora, ElastiCache, S3, SQS, ECS, bộ cân bằng tải, kho bí mật | Hạ tầng |
| 3 | Viết bốn bộ nối: `JobQueue` cho SQS, `ObjectStore` cho S3, `SecretStore` cho Secrets Manager, `LlmProvider` cho Bedrock; mỗi bộ qua bộ kiểm thử hợp đồng của cổng | Mã |
| 4 | Đường triển khai: CI dựng image, đẩy lên kho image, cập nhật ECS | Hạ tầng |
| 5 | Di chuyển dữ liệu: sao lưu Postgres rồi khôi phục vào Aurora; chép tệp lên S3 | Vận hành |
| 6 | Bật thu log, số đo, báo động | Vận hành |
| 7 | Diễn tập khôi phục từ bản sao lưu | Vận hành |

Mục 3 là phần mã duy nhất. Các mục còn lại không chạm vào mã nghiệp vụ.

## 8. Hiện trạng

| Hạng mục | Trạng thái |
|---|---|
| Mô hình lỗi, ghi log, lớp cửa vào | Đã viết (lát S0, PR #461 chưa gộp), xem [ERR-LOG](ERR-LOG.md) |
| Cấu hình có kiểu, vai `api` và `worker` | Đã viết (lát S0, PR #461 chưa gộp) |
| Cổng `JobQueue`, `ObjectStore`, `SecretStore`, bộ nối trong bộ nhớ và trên đĩa, bộ kiểm thử hợp đồng, vòng chạy `worker` | Đã viết (lát S0, PR #461 chưa gộp) |
| Bộ nối hàng đợi bằng bảng Postgres, sự kiện có kiểu, phát cùng giao dịch | Đã viết ([BASE](BASE.md) mục 9.3); hai vai `api` và `worker` chạy tách tiến trình được với `KAORI_QUEUE=postgres` |
| Cổng `Database`, `Cache`, `LlmProvider`, `Mailer` | Chưa |
| `TenantTx` có phạm vi pháp nhân | Chưa; lát S0 và S1 |
| Dockerfile | Dựng thử ngày 24/11/2026: image 35 MB, khởi động được ở vai `all`. Lần dựng đầu tìm ra Dockerfile thiếu thư mục migration (nhúng lúc biên dịch); đã sửa ở B5a |
| Docker Compose cho máy lập trình | Đã viết: `docker-compose.kaori.yml`, kiểm ở CI `compose-smoke` ([BASE](BASE.md) mục 11). Máy chủ đơn cho khách: chưa |
| Bộ nối AWS, Terraform | Chưa; làm khi có AWS |
