---
code: REBUILD-RUST
title: "Kế hoạch xây lại: backend Rust, frontend Next.js"
doc_type: plan
version: 0.13.0
status: in_review
updated: 2026-11-24
source: docs/source/pages/architecture/REBUILD-RUST.md
hash: sha256:1ee5a9ca798947c2ca66d0deb2a1fddea7a360df1c936b46761dc1bed1175c26
---

# Kế hoạch xây lại: backend Rust, frontend Next.js

> Quyết định của Product Owner ngày 22/11/2026: xây lại mới hoàn toàn bằng Rust và Next.js, không dùng Java hay Python. Phần phân tích hiện viết bằng Python được xây lại sau, và trong lúc đó vẫn phục vụ khách (CR-009). Năm lựa chọn ở mục 8 đã được Product Owner chốt cùng ngày. Lát S0 đã bắt đầu: phần nền lỗi và log nằm ở `backend/`, xem [ERR-LOG](ERR-LOG.md). Cách triển khai trên AWS, scale và phục vụ doanh nghiệp nhiều pháp nhân: [DEPLOY-AWS](DEPLOY-AWS.md).
>
> **Cập nhật 23/11/2026 (CR-011):** thứ tự ở mục 4 được thay bằng [BASE](BASE.md) cho phần nền: dựng nền và bộ dựng module trước, các lát nghiệp vụ S4–S7 trở thành module dựng theo nhu cầu khách.

## 1. Hiện trạng phải thay

Đo trên nhánh `main` ngày 22/11/2026, không tính mã kiểm thử:

| Service | Ngôn ngữ | Dòng mã | Dòng kiểm thử | Việc |
|---|---|---|---|---|
| api-gateway | Java (đã xoá 23/11/2026, [BASE](BASE.md) D11) | 1.114 | 1.376 | Kiểm JWT, định tuyến, phân quyền cổng admin |
| auth-service | Java (đã xoá 23/11/2026, [BASE](BASE.md) D11) | 13.915 | 13.147 | Đăng nhập, MFA, SSO, workspace, admin nền tảng, billing |
| data-pipeline | Python | 14.549 | 13.280 | Tải lên, Bronze, nhận diện cột, làm sạch, chất lượng |
| ai-orchestrator | Python | 73.517 | 55.151 | Phân tích, workflow, tài liệu, chat, tuân thủ, báo cáo |
| llm-gateway | Python | 6.324 | 5.524 | Cửa duy nhất gọi LLM |
| notification-service | Python | 2.557 | 1.043 | Hàng đợi gửi thư |
| **Tổng backend** | | **111.976** | **89.521** | |
| frontend | TypeScript | 136.145 | | Next.js 16 |

Vì vậy việc xây lại làm theo lát cắt, mỗi lát có nghiệm thu.

## 2. Giữ, bỏ, xây sau

| | Nội dung | Lý do |
|---|---|---|
| **Giữ** | Frontend Next.js ver 2 (`/p2` và `/platform`) | Đã là công nghệ đích; chỉ dọn dẹp |
| **Giữ** | Schema Postgres và RLS | Dữ liệu và cách ly tenant không phụ thuộc ngôn ngữ; xem [MIG](MIG.md) |
| **Giữ** | Hợp đồng API | Frontend không phải đổi khi backend đổi ngôn ngữ; xem [API](API.md) |
| **Giữ** | 26 bất biến K | Xem [INV](INV.md) |
| **Bỏ** | Toàn bộ mã Java và Python của sáu service | Quyết định 22/11/2026 |
| **Xây sau, không tắt** | Các động cơ phân tích (rời bỏ, phân nhóm, dự báo, thống kê) | Động cơ cũ phục vụ tiếp; bản Rust thay theo bốn lát A1–A4 (CR-009) |

**Đã thay bởi [BASE](BASE.md) D3 (23/11/2026): không chuyển tiếp nữa, phân tích là module dựng khi khách cần.** Kế hoạch cũ: lớp cửa vào của bản Rust chuyển tiếp các endpoint phân tích tới động cơ cũ; mỗi lát A1–A4 nghiệm thu thì loại phân tích tương ứng chuyển sang Rust. Chi tiết ở [PLAN-GAPS](PLAN-GAPS.md) mục 2. (CR-003 từng ghi cách trả lỗi `ANALYSIS.NOT_AVAILABLE`; CR-009 thay cách đó.)

## 3. Kiến trúc đích

Một Cargo workspace, một chương trình chạy (modular monolith), mỗi miền nghiệp vụ là một crate có ranh giới rõ.

```mermaid
flowchart TB
    FE["Next.js: /p2 và /platform"] -->|HTTPS, JWT| SRV
    subgraph SRV["kaori-server (một tiến trình axum)"]
        MW["Lớp cửa vào: JWT, rate limit, Idempotency-Key, RFC 7807, span có tenant_id"]
        MW --> AUTH["kaori-auth"]
        MW --> PLAT["kaori-platform"]
        MW --> ENT["kaori-enterprise"]
        MW --> PIPE["kaori-pipeline"]
        MW --> LLM["kaori-llm"]
        MW --> DOCS["kaori-documents"]
        MW --> WF["kaori-workflow"]
        MW --> AN["kaori-analysis (A1–A4)"]
    end
    AUTH & PLAT & ENT & PIPE & DOCS & WF --> DB["kaori-db: TenantTx / AdminTx"]
    DB --> PG[("Postgres + RLS")]
    LLM --> OLL["Ollama (Qwen)"]
    LLM -.consent.-> VEND["Vendor ngoài"]
    PIPE --> OBJ[("Kho tệp S3/MinIO")]
    SRV --> RED[("Redis")]
```

| Crate | Thay cho | Trách nhiệm |
|---|---|---|
| `kaori-core` | `shared/` ở mỗi service | Cấu hình, lỗi RFC 7807, UUIDv7 và ULID, ngữ cảnh tenant, đo đạc |
| `kaori-db` | `shared/db.py`, `RlsBypassHelper` | Connection pool; **cách duy nhất** để lấy kết nối là `TenantTx` hoặc `AdminTx`. Chưa có |
| `kaori-infra` | MinIO, Kafka, Vault ở hệ thống cũ | Cổng hạ tầng (hàng đợi việc, kho tệp, kho bí mật) và bộ nối; vòng chạy của vai `worker`. Đã viết ở PR #461 |
| `kaori-module` | — | Bộ dựng module: trait `Module`, sổ đăng ký, `testkit` ([BASE](BASE.md) mục 10). Module nghiệp vụ nằm ở `backend/modules/<tên>` |
| `kaori-auth` | auth-service, phần JWT của api-gateway | Đăng nhập, refresh, MFA, SSO, phiên, RBAC |
| `kaori-platform` | phần admin của auth-service | Workspace, admin nền tảng, khoá kích hoạt, billing |
| `kaori-enterprise` | phần doanh nghiệp của auth-service và ai-orchestrator | Người dùng, cài đặt, gói cước, phòng ban, khách hàng, nhà cung cấp |
| `kaori-pipeline` | data-pipeline | Tải lên, Bronze, nhận diện cột, làm sạch, chất lượng, lineage |
| `kaori-llm` | llm-gateway | Bộ nối Ollama và vendor, che PII, consent, ngân sách, audit |
| `kaori-documents` | DMS, hợp đồng, duyệt trong ai-orchestrator | Kho tài liệu, mẫu, hợp đồng, chuỗi duyệt |
| `kaori-workflow` | workflow_runtime | Chạy workflow, saga, cổng giám sát của con người |
| `kaori-analysis` | legacy_analytics | Bốn lát A1–A4; trong lúc chờ, lớp cửa vào chuyển tiếp tới động cơ cũ |
| `kaori-server` | sáu tiến trình hiện tại | Lắp ráp, định tuyến, sinh OpenAPI |

### 3.1 Bất biến thành kiểu dữ liệu

Bài học đắt nhất của hệ thống cũ: bất biến được giữ bằng kỷ luật của người viết, nên có lúc bị quên. Ngày 21 và 22/11/2026, cùng một lỗi (GUC rỗng ép kiểu `uuid`) làm hỏng watchdog ở hai service Python và trang admin ở service Java, vì ba nơi chép tay cùng một đoạn đặt GUC.

Bản Rust đưa bất biến vào trình biên dịch:

| Bất biến | Cách ép trong Rust |
|---|---|
| K-1, K-12 | Không có hàm công khai nào trả kết nối trần. Handler chỉ nhận `TenantTx`, tạo từ `TenantContext` lấy từ JWT. Truy vấn xuyên tenant phải xin `AdminTx`, kiểu này tự ghim GUC tenant về UUID nil |
| K-3 | Chỉ `kaori-llm` phụ thuộc thư viện HTTP gọi vendor; crate khác gọi qua trait `LlmClient` |
| K-9 | Kiểu `Money` và `Rate` bọc số thập phân; không có phép chuyển từ `f64` |
| K-13 | Handler ghi dữ liệu nhận tham số `IdempotencyKey`; thiếu header thì không biên dịch được route |
| K-14 | Mọi handler trả `Result<T, Problem>`; `Problem` là kiểu duy nhất chuyển thành phản hồi lỗi |
| K-16 | Tool của chat nhận `ToolContext` riêng; tham số do mô hình sinh không có trường danh tính |
| K-17 | `SideEffectClass` là enum bắt buộc của mỗi node |
| K-19 | Lớp cửa vào tạo span và gắn `tenant_id` trước khi vào handler |

Mỗi bất biến còn có một kiểm thử mang đúng mã của nó trong `tests/invariants/`, theo mẫu chín bất biến có kiểm thử của dự án cdfl-guard.

### 3.2 Thư viện

| Việc | Thư viện | Ghi chú |
|---|---|---|
| Web | axum, tower, tower-http | Chạy trên tokio |
| Cơ sở dữ liệu | sqlx | Kiểm câu SQL lúc biên dịch |
| OpenAPI | utoipa 5, utoipa-axum | Sinh đặc tả từ mã; frontend sinh kiểu TypeScript như hiện nay. Đã dựng ở [BASE](BASE.md) B4b. Bản 6 đòi Rust 1.88; workspace đã nâng lên 1.88 ngày 25/11/2026 (cùng jsonwebtoken 12), nên nâng utoipa 6 nay chỉ còn là việc sửa mã. `kaori-core` phụ thuộc `utoipa` (chỉ macro, không có web) để lược đồ `Problem` sinh thẳng từ `ProblemBody` |
| JWT, mật khẩu, TOTP | jsonwebtoken (EdDSA), argon2, ring | Băm argon2id; TOTP ghép trên `ring` để chỉ có một thư viện mật mã. Đọc băm bcrypt cũ chỉ cần nếu chuyển tài khoản cũ sang; [BASE](BASE.md) D2 đề xuất không chuyển |
| Gọi LLM và vendor | reqwest | Có circuit breaker |
| Dữ liệu bảng | polars, calamine, csv | Thay pandas ở khâu làm sạch |
| Kho tệp | object_store | S3 và MinIO |
| Thư | lettre | Hàng đợi gửi lưu trong Postgres |
| Đo đạc | tracing, opentelemetry | K-19 |

## 4. Thứ tự làm: tám lát cắt

Mỗi lát cắt chỉ xong khi: màn hình frontend tương ứng chạy với backend Rust, kiểm thử hợp đồng API đạt, và các bất biến liên quan có kiểm thử.

| Lát | Nội dung | Thay được | Màn hình nghiệm thu |
|---|---|---|---|
| S0 | Khung workspace, `kaori-core`, `kaori-db`, CI (fmt, clippy, test), bộ kiểm thử bất biến, Docker | — | `GET /health` |
| S1 | Xác thực: đăng nhập doanh nghiệp và admin, refresh, MFA, phiên; lớp cửa vào | api-gateway, phần lõi auth-service | `/login`, `/platform/login` |
| S2 | Admin nền tảng: workspace, admin, khoá kích hoạt, thống kê, billing | phần còn lại của auth-service | toàn bộ `/platform` |
| S3 | Doanh nghiệp: người dùng, cài đặt, gói cước, phòng ban, khách hàng, nhà cung cấp | — | `/p2/users`, `/p2/settings`, `/p2/customers` |
| S4 | Pipeline dữ liệu: tải lên tới Silver, chất lượng, lineage | data-pipeline | `/p2/pipelines`, `/p2/data` |
| S5 | Cửa LLM, chat, insight | llm-gateway | trợ lý Kaori, `/p2/insights` |
| S6 | Tài liệu, hợp đồng, duyệt, workflow, thông báo | notification-service, phần lớn ai-orchestrator | `/p2/documents`, `/p2/workflows` |
| S7 | Báo cáo, quyết định, cảnh báo, tuân thủ EU AI Act | phần còn lại của ai-orchestrator | `/p2/reports`, `/p2/compliance` |
| A1–A4 | Động cơ phân tích, ngay sau S4 ([PLAN-GAPS](PLAN-GAPS.md) mục 2) | legacy_analytics | `/p2/analysis` |

Cách chuyển: bản Rust chạy song song ở một cổng khác, dùng một bản sao của cơ sở dữ liệu. Frontend chọn backend bằng biến `NEXT_PUBLIC_API_URL`. Lát nào nghiệm thu xong thì xoá service cũ tương ứng.

## 5. Việc của frontend

Frontend giữ nguyên công nghệ, nhưng cần dọn trong lúc backend được xây:

- Đã làm 22/11/2026: xoá giao diện doanh nghiệp ver 1; `/p2` là cổng duy nhất.
- Hai cổng `/p2` và `/platform` dùng chung bộ nhớ đăng nhập của trình duyệt, nên đăng nhập admin ở một tab làm tab doanh nghiệp bị đăng xuất. Tách thành hai kho riêng.
- Khoảng 30 tệp mẫu của cổng admin và một số component không còn được dùng. Xoá.
- Một số màn hình ver 2 còn là bản dựng tĩnh, chưa nối API. Mỗi lát cắt nối các màn hình của lát đó.

## 6. ADR còn hiệu lực với bản Rust

| ADR | Nội dung | Với bản Rust |
|---|---|---|
| ADR-0002, ADR-0012 | Medallion | Giữ |
| ADR-0003, ADR-0013 | RLS và tenant ở mọi tầng | Giữ, ép bằng kiểu dữ liệu (mục 3.1) |
| ADR-0014 | Idempotency và side-effect class | Giữ |
| ADR-0015 | Qwen là mặc định, vendor là tuỳ chọn có consent | Giữ |
| ADR-0029 | UUIDv7 và ULID | Giữ |
| ADR-0041 | EU AI Act | Giữ |
| ADR-0010 | Gateway viết bằng Java | Thay bằng ADR-0044: lớp cửa vào nằm trong `kaori-server` |
| ADR-0016 | Hạ tầng tại FPT Cloud | Thay bằng ADR-0043: AWS Tokyo, dự phòng Osaka |
| ADR-0038 | Không đổi sang Rust | Thay bằng ADR-0044 |
| ADR-0017 | Kafka cùng Redis Streams | Bị thay bởi quyết định R3; phần thay đã làm ở [BASE](BASE.md) mục 9.3 |
| ADR-0027, ADR-0028 | Phiên bản Java và thư viện Python | Hết hiệu lực |

Mỗi thay đổi ở bảng này cần một ADR mới trước khi viết mã của lát cắt liên quan.

## 7. Rủi ro

| Rủi ro | Giảm bằng |
|---|---|
| Viết lại rồi mới phát hiện thiếu tính năng | Hợp đồng API và kiểm thử hợp đồng là thước đo; làm theo lát cắt có nghiệm thu |
| Mất hành vi nghiệp vụ nằm trong 89.521 dòng kiểm thử cũ | Mỗi lát cắt chuyển các ca kiểm thử nghiệp vụ của phần đó sang Rust trước khi xoá service cũ |
| Dữ liệu khách đang có | Schema giữ nguyên; bản Rust chạy trên bản sao trước khi chuyển |
| Làm sạch dữ liệu bằng polars cho kết quả khác pandas | Bộ tệp mẫu chạy qua cả hai, so từng dòng trước khi thay |
| Khách mất tính năng phân tích trong lúc xây lại | Động cơ cũ phục vụ tiếp sau lớp cửa vào cho tới khi lát tương ứng qua phép so tương đương (CR-009) |

## 8. Quyết định đã chốt (22/11/2026)

Product Owner chốt theo đề xuất:

| # | Câu hỏi | Quyết định |
|---|---|---|
| R1 | Mã Rust đặt ở đâu? | Cùng repo, thư mục `backend/`; `services/` bị xoá dần theo lát cắt |
| R2 | Một tiến trình hay nhiều service? | Một chương trình (modular monolith), ranh giới giữ bằng crate. Khi triển khai, cùng một image chạy ở hai vai `api` và `worker`; xem [DEPLOY-AWS](DEPLOY-AWS.md) |
| R3 | Có giữ Kafka không? | Bỏ. Sự kiện đi qua bảng hàng đợi trong Postgres, Redis Streams, và SQS khi lên AWS. Kafka, ZooKeeper, kafka-ui đã gỡ khỏi `docker-compose` ngày 23/11/2026 ([BASE](BASE.md) D11). Hàng đợi sự kiện trong Postgres đã làm ngày 24/11/2026 ([BASE](BASE.md) mục 9.3) |
| R4 | Schema: giữ 148 tệp migration hay gộp? | Gộp thành một bản gốc tại MIG-151 cho hệ thống mới; tệp cũ đưa vào lưu trữ. **Đã thay bởi [BASE](BASE.md) D2 (23/11/2026): schema mới từ cơ sở dữ liệu trống, không gộp** |
| R5 | Phần phân tích xây sau bằng gì? | Rust với polars; xác nhận lại khi tới lát đó |
