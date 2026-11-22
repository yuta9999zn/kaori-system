---
code: GLOSSARY
title: "Thuật ngữ và chú giải"
doc_type: glossary
version: 0.6.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/governance/GLOSSARY.md
hash: sha256:58104f342aaefcdd72f776bacaf0130517530b7a2f08c4abb42059db2edd2525
---

# Thuật ngữ và chú giải

Mọi thuật ngữ tiếng Anh dùng trong bộ tài liệu, kèm tên đầy đủ và nghĩa tiếng Việt. Đây là nơi duy nhất định nghĩa thuật ngữ; ở các trang khác, rê chuột lên thuật ngữ để xem đúng nội dung này.

Nguồn: `docs/source/data/glossary.json`. Cách thêm thuật ngữ: [DOC-CONTROL](DOC-CONTROL.md) mục 5.

### Kiến trúc

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **ADR** | Architecture Decision Record | Bản ghi một quyết định kiến trúc: bối cảnh, lựa chọn, lý do và hệ quả. |
| **API** | Application Programming Interface | Giao diện để chương trình gọi chương trình: frontend gọi backend, service gọi service. |
| **API gateway** | API gateway | Cửa vào duy nhất của backend: kiểm token, giới hạn tần suất rồi chuyển request tới đúng service. |
| **backend** | backend | Phần chạy trên máy chủ: xử lý nghiệp vụ, lưu dữ liệu, phục vụ API. |
| **circuit breaker** | circuit breaker | Cầu dao tự ngắt: khi một dịch vụ ngoài lỗi liên tục thì ngừng gọi một lúc và chuyển sang phương án dự phòng. |
| **DLQ** | Dead Letter Queue | Hàng đợi chứa sự kiện xử lý thất bại nhiều lần, để người vận hành xem và phát lại. |
| **endpoint** | endpoint | Một địa chỉ cụ thể của API, gồm phương thức và đường dẫn, ví dụ `GET /api/v1/customers`. |
| **frontend** | frontend | Phần giao diện chạy trên trình duyệt của người dùng. |
| **Kafka** | Apache Kafka | Hệ thống hàng đợi sự kiện bền vững; service này phát sự kiện, service khác nhận và xử lý sau. |
| **microservices** | microservices | Kiểu kiến trúc chia hệ thống thành nhiều service nhỏ, triển khai riêng rẽ. |
| **modular monolith** | modular monolith | Một khối triển khai duy nhất nhưng bên trong chia module có ranh giới rõ; dễ vận hành hơn microservices. |
| **multi-tenant** | multi-tenant | Một hệ thống phục vụ nhiều khách hàng doanh nghiệp cùng lúc, mỗi khách chỉ thấy dữ liệu của mình. |
| **Next.js** | Next.js | Framework React để dựng frontend; Kaori dùng bản 16. |
| **OpenAPI** | OpenAPI Specification | Định dạng mô tả API bằng máy đọc được: endpoint nào, nhận gì, trả gì. Dùng làm hợp đồng giữa frontend và backend. |
| **Redis** | Redis | Kho dữ liệu trong bộ nhớ, rất nhanh; dùng làm cache, khoá idempotency và giới hạn tần suất. |
| **Redis Streams** | Redis Streams | Hàng đợi sự kiện nhẹ chạy trên Redis. |
| **saga** | saga pattern | Cách hoàn tác một chuỗi bước đã chạy dở: mỗi bước có một bước bù (compensation) tương ứng. |
| **service** | service | Một chương trình backend chạy độc lập, đảm nhận một nhóm việc (xác thực, pipeline dữ liệu, điều phối AI…). |
| **SSE** | Server-Sent Events | Máy chủ đẩy dữ liệu từng phần về trình duyệt qua một kết nối giữ mở; dùng cho chat và tiến độ. |
| **strangler pattern** | strangler fig pattern | Thay hệ thống cũ từng phần một sau cùng một cửa vào, thay vì viết lại rồi chuyển một lần. |
| **tenant** | tenant | Một khách hàng doanh nghiệp trên hệ thống dùng chung. Dữ liệu của mỗi tenant phải tách biệt hoàn toàn với tenant khác. |
| **workspace** | workspace | Không gian làm việc của một doanh nghiệp trên Kaori: người dùng, dữ liệu và cấu hình của riêng doanh nghiệp đó. |

### Dữ liệu

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **Bronze** | Bronze layer | Tầng dữ liệu thô đúng như khách tải lên; chỉ ghi thêm, không sửa. |
| **ClickHouse** | ClickHouse | Cơ sở dữ liệu dạng cột, rất nhanh cho truy vấn tổng hợp trên dữ liệu lớn. |
| **connection pool** | connection pool | Nhóm kết nối tới cơ sở dữ liệu được mở sẵn và dùng lại, để không phải mở mới cho mỗi request. |
| **Flyway** | Flyway | Công cụ chạy migration theo thứ tự và ghi lại tệp nào đã chạy. |
| **Gold** | Gold layer | Tầng dữ liệu tổng hợp sẵn cho dashboard và phân tích. |
| **GUC** | Grand Unified Configuration | Biến cấu hình theo phiên của Postgres. Kaori đặt `app.enterprise_id` vào GUC để RLS biết phiên đang phục vụ tenant nào. |
| **Idempotency-Key** | Idempotency-Key header | Mã do client gửi kèm request ghi dữ liệu; gửi lại cùng mã thì máy chủ trả kết quả cũ thay vì thực hiện lần nữa. |
| **idempotent** | idempotent | Chạy một lần hay nhiều lần đều cho cùng kết quả; nhờ vậy thử lại không gây trùng lặp. |
| **JSONB** | JSON Binary | Kiểu cột của Postgres lưu dữ liệu JSON ở dạng nhị phân, truy vấn và đánh chỉ mục được. |
| **lineage** | data lineage | Dấu vết của dữ liệu: dòng này đến từ đâu, luật làm sạch nào đã chạm vào. |
| **Medallion** | Medallion architecture | Cách tổ chức dữ liệu thành ba tầng Bronze, Silver, Gold với độ sạch tăng dần. |
| **migration** | database migration | Một tệp SQL đánh số, thay đổi cấu trúc cơ sở dữ liệu theo thứ tự và chỉ chạy một lần. |
| **MinIO** | MinIO | Kho lưu tệp tương thích S3, tự vận hành; nơi giữ tệp gốc của tầng Bronze. |
| **pgvector** | pgvector | Phần mở rộng của Postgres để lưu và tìm vector embedding. |
| **pipeline** | data pipeline | Chuỗi bước xử lý dữ liệu tự động: tải lên, nhận diện cột, làm sạch, chấm chất lượng, phân tích. |
| **policy** | RLS policy | Một quy tắc RLS gắn vào bảng, quyết định dòng nào được thấy hoặc được ghi. |
| **RFC 9562** | RFC 9562 Universally Unique IDentifiers | Chuẩn hiện hành của UUID, gồm các phiên bản 1 tới 8. |
| **RLS** | Row-Level Security | Cơ chế của Postgres lọc từng dòng theo quy tắc: mỗi tenant chỉ đọc và ghi được dòng của mình, kể cả khi câu lệnh quên điều kiện lọc. |
| **schema** | database schema | Cấu trúc của cơ sở dữ liệu: bảng, cột, kiểu dữ liệu, ràng buộc. |
| **Silver** | Silver layer | Tầng dữ liệu đã làm sạch, ép kiểu, che PII và khử trùng. |
| **ULID** | Universally Unique Lexicographically Sortable Identifier | Mã định danh 26 ký tự, sắp xếp được theo thời gian, gọn khi đặt trên URL. |
| **UUID** | Universally Unique Identifier | Mã định danh 128 bit, gần như không bao giờ trùng; chuẩn RFC 9562. |
| **UUIDv7** | UUID version 7 | Mã định danh 128 bit có phần đầu là thời gian, nên các bản ghi mới nằm cạnh nhau trong chỉ mục. |

### Bảo mật và phân quyền

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **ABAC** | Attribute-Based Access Control | Phân quyền theo thuộc tính: quyết định dựa trên phòng ban, loại dữ liệu, thời điểm… |
| **argon2id** | Argon2id | Thuật toán băm mật khẩu hiện được khuyến nghị; tốn bộ nhớ nên khó dò bằng phần cứng chuyên dụng. |
| **audit log** | audit log | Nhật ký ai làm gì, lúc nào; chỉ ghi thêm, dùng để truy vết. |
| **bcrypt** | bcrypt | Thuật toán băm mật khẩu cũ hơn argon2id; hệ thống hiện tại dùng. |
| **BYOK** | Bring Your Own Key | Khách tự mang khoá API của nhà cung cấp mô hình; chi phí tính vào tài khoản của khách. |
| **EU AI Act** | European Union Artificial Intelligence Act | Luật của Liên minh châu Âu về AI: phân loại rủi ro, yêu cầu giám sát của con người, minh bạch và hồ sơ kỹ thuật. |
| **IDOR** | Insecure Direct Object Reference | Lỗ hổng cho phép đổi một mã trên request để đọc dữ liệu của người khác. |
| **JWT** | JSON Web Token | Thẻ đăng nhập có chữ ký số; chứa người dùng là ai, thuộc doanh nghiệp nào, vai trò gì. |
| **MFA** | Multi-Factor Authentication | Xác thực nhiều lớp: ngoài mật khẩu còn cần mã từ điện thoại. |
| **OWASP ASVS** | OWASP Application Security Verification Standard | Bộ tiêu chuẩn kiểm tra an ninh ứng dụng web; Kaori theo mục 2.1 cho quy tắc mật khẩu. |
| **PDP** | Policy Decision Point | Thành phần trả lời câu hỏi «người này có được làm việc này không», kèm lý do. |
| **PII** | Personally Identifiable Information | Thông tin nhận diện cá nhân: họ tên, email, số điện thoại, số giấy tờ. |
| **rate limit** | rate limit | Giới hạn số request trong một khoảng thời gian, để chống lạm dụng. |
| **RBAC** | Role-Based Access Control | Phân quyền theo vai trò: quyền gắn với vai trò, người dùng nhận vai trò. |
| **RFC 7807** | Problem Details for HTTP APIs | Chuẩn định dạng lỗi của API: loại lỗi, tiêu đề, mã trạng thái, chi tiết. |
| **SSO** | Single Sign-On | Đăng nhập một lần bằng tài khoản của nhà cung cấp danh tính (ví dụ Google) để vào nhiều hệ thống. |
| **TOTP** | Time-based One-Time Password | Mã 6 số đổi mỗi 30 giây do ứng dụng xác thực sinh ra. |
| **Vault** | HashiCorp Vault | Kho giữ bí mật (khoá, mật khẩu) tập trung, có ghi nhật ký mỗi lần đọc. |

### AI và phân tích

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **AUC** | Area Under the ROC Curve | Thước đo mô hình xếp đúng thứ tự nguy cơ đến đâu: 50% là tung đồng xu, 100% là hoàn hảo. |
| **backtest** | backtest | Kiểm chứng mô hình bằng cách cho nó đoán lại một giai đoạn trong quá khứ đã biết kết quả. |
| **churn** | customer churn | Khách rời bỏ: không quay lại mua trong một khoảng thời gian định trước. |
| **consent** | consent | Sự đồng ý. Hai nghĩa trong Kaori: (1) người dùng đồng ý Điều khoản sử dụng và Chính sách bảo vệ dữ liệu cá nhân trước khi có tài khoản; (2) doanh nghiệp cho phép gửi dữ liệu tới nhà cung cấp AI bên ngoài. |
| **drift** | drift | Sự trôi lệch dần theo thời gian: mô hình đổi hành vi, hoặc tài liệu lệch khỏi code. |
| **embedding** | embedding | Dãy số biểu diễn nghĩa của một đoạn văn; hai đoạn gần nghĩa có dãy số gần nhau. |
| **KPI** | Key Performance Indicator | Chỉ số đo kết quả chính của một hoạt động. |
| **lift** | lift | Mô hình tốt gấp mấy lần so với đoán bừa; lift 1,0 nghĩa là không hơn đoán bừa. |
| **LLM** | Large Language Model | Mô hình ngôn ngữ lớn: sinh và hiểu văn bản (Qwen, Claude, GPT…). |
| **MCP** | Model Context Protocol | Giao thức để mô hình AI gọi công cụ và đọc dữ liệu bên ngoài theo cách chuẩn hoá. |
| **model card** | model card | Hồ sơ của một mô hình: dùng để làm gì, giới hạn, dữ liệu huấn luyện, kết quả đánh giá. |
| **NOV** | Net Operational Value | Giá trị vận hành ròng mà AI mang lại: doanh thu giữ được và chi phí tiết kiệm, trừ chi phí dùng AI. |
| **OCR** | Optical Character Recognition | Nhận dạng chữ trong ảnh hoặc bản quét. |
| **precision** | precision | Trong số những trường hợp mô hình gắn cờ, bao nhiêu phần trăm là đúng. |
| **prompt** | prompt | Đoạn chỉ dẫn và ngữ cảnh gửi cho mô hình. |
| **RAG** | Retrieval-Augmented Generation | Tìm tài liệu liên quan trước, rồi cho mô hình trả lời dựa trên tài liệu đó, để giảm bịa. |
| **recall** | recall | Trong số những trường hợp thật sự xảy ra, mô hình bắt được bao nhiêu phần trăm. |
| **RFM** | Recency, Frequency, Monetary | Chấm điểm khách theo ba chiều: mua gần đây không, mua thường không, chi bao nhiêu. |
| **ROI** | Return on Investment | Tỉ suất hoàn vốn: thu về bao nhiêu trên mỗi đồng bỏ ra. |
| **token** | token | Hai nghĩa tuỳ ngữ cảnh: (1) đơn vị văn bản mà LLM đọc và tính tiền; (2) thẻ đăng nhập, xem JWT. |
| **tool calling** | tool calling | Mô hình yêu cầu hệ thống chạy một hàm (tra dữ liệu, tính toán) rồi dùng kết quả để trả lời. |

### Vận hành

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **CI** | Continuous Integration | Máy tự chạy kiểm tra (test, build, các cổng kiểm) mỗi khi có thay đổi mã. |
| **container** | container | Môi trường chạy cô lập, chứa sẵn chương trình và mọi thứ nó cần. |
| **Docker** | Docker | Công cụ đóng gói và chạy chương trình trong container. |
| **Docker Compose** | Docker Compose | Tệp khai báo để bật nhiều container cùng lúc bằng một lệnh. |
| **heartbeat** | heartbeat | Nhịp tim: tín hiệu định kỳ cho biết một việc chạy nền vẫn còn sống. |
| **image** | container image | Bản đóng gói sẵn của một chương trình; container được tạo ra từ image. |
| **knob** | configuration knob | Một tham số cấu hình chỉnh được qua biến môi trường mà không phải sửa mã. |
| **Kubernetes** | Kubernetes | Hệ thống điều phối container trên nhiều máy: tự khởi động lại, tự mở rộng. |
| **OpenTelemetry** | OpenTelemetry | Chuẩn thu thập dấu vết, số đo và log từ mọi service để theo dõi hệ thống. |
| **PR** | Pull Request | Đề nghị gộp một nhánh thay đổi vào nhánh chính, kèm mô tả và kết quả kiểm tra để xem xét. |
| **production** | production environment | Môi trường thật mà khách hàng đang dùng. |
| **profile** | Compose profile | Nhóm container được đặt tên trong Docker Compose; chỉ bật nhóm nào được gọi tên. |
| **rollback** | rollback | Quay về phiên bản trước khi một lần triển khai gây lỗi. |
| **RPO** | Recovery Point Objective | Sau sự cố, mất tối đa bao nhiêu phút dữ liệu. |
| **RTO** | Recovery Time Objective | Sau sự cố, hệ thống ngừng tối đa bao lâu. |
| **runbook** | runbook | Hướng dẫn từng bước để vận hành hoặc xử lý một sự cố cụ thể. |
| **SLA** | Service Level Agreement | Cam kết mức dịch vụ với khách hàng: thời gian hoạt động, thời gian phản hồi sự cố. |
| **span** | trace span | Một đoạn trong dấu vết của một request: service nào xử lý, mất bao lâu. |
| **staging** | staging environment | Môi trường chạy thử giống production, để kiểm trước khi đưa cho khách. |
| **stdout** | standard output | Đầu ra chuẩn của một tiến trình; nền tảng chạy thu dòng log từ đây. |
| **watchdog** | watchdog | Tiến trình nền định kỳ quét và xử lý những việc bị treo. |
| **worker** | worker process | Một tiến trình xử lý request hoặc việc nền của service. |
| **worktree** | git worktree | Một bản làm việc thứ hai của cùng kho mã, để làm nhánh khác mà không đụng bản đang mở. |

### Bản xây lại bằng Rust

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **AdminTx** | admin transaction | Giao dịch cơ sở dữ liệu đọc được nhiều tenant, chỉ dùng cho việc nền và nhân viên Kaori; tự vô hiệu ngữ cảnh tenant. |
| **axum** | axum | Framework web của Rust để viết API, chạy trên tokio. |
| **Cargo** | Cargo | Công cụ build và quản lý thư viện của Rust. |
| **Cargo workspace** | Cargo workspace | Nhiều crate đặt chung một kho, build và kiểm thử cùng nhau. |
| **crate** | crate | Một gói mã Rust: thư viện hoặc chương trình chạy được. |
| **handler** | request handler | Hàm xử lý một endpoint: nhận request, trả phản hồi. |
| **linfa** | Linfa | Bộ thư viện học máy của Rust: hồi quy, phân nhóm. |
| **panic** | panic | Lỗi nghiêm trọng làm một đoạn chương trình Rust dừng đột ngột. Lớp cửa vào bắt lại và trả lỗi 500. |
| **polars** | Polars | Thư viện xử lý bảng dữ liệu viết bằng Rust, thay cho pandas. |
| **Rust** | Rust | Ngôn ngữ lập trình biên dịch, an toàn bộ nhớ, tốc độ cao; ngôn ngữ của backend Kaori bản xây lại. |
| **sqlx** | SQLx | Thư viện Rust truy vấn Postgres; kiểm câu SQL với cơ sở dữ liệu ngay lúc biên dịch. |
| **TenantTx** | tenant transaction | Giao dịch cơ sở dữ liệu gắn với một tenant; cách duy nhất để mã nghiệp vụ đọc ghi dữ liệu của khách trong bản Rust. |
| **tokio** | Tokio | Bộ chạy bất đồng bộ của Rust: xử lý nhiều kết nối cùng lúc trên ít luồng. |

### Quy trình tài liệu

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **baseline** | baseline | Bản tài liệu đã duyệt toàn bộ, dùng làm mốc để so sánh mọi thay đổi về sau. |
| **BRD** | Business Requirements Document | Tài liệu yêu cầu nghiệp vụ: vì sao làm, cho ai, phạm vi, yêu cầu và tiêu chí chấp nhận ở mức kinh doanh. |
| **CHG** | change record | Một bản ghi trong nhật ký thay đổi của bộ tài liệu: ai đổi, đổi gì, tài liệu nào tăng phiên bản. |
| **CR** | Change Request | Đề nghị thay đổi nghiệp vụ hoặc phạm vi, cần được duyệt trước khi làm. |
| **FDD** | Functional Design Document | Tài liệu thiết kế chức năng của một phân hệ: quy trình, vai trò, tính năng, quy tắc, dữ liệu. |
| **front-matter** | front matter | Khối khai báo ở đầu tệp Markdown: mã, tiêu đề, loại và lớp của tài liệu. |
| **macro** | macro | Dòng lệnh trong trang tài liệu, được công cụ thay bằng bảng dữ liệu lấy từ sổ đăng ký. |
| **NFR** | Non-Functional Requirement | Yêu cầu phi chức năng: hệ thống phải tốt đến đâu (an toàn, nhanh, sẵn sàng), khác với hệ thống phải làm gì. |
| **PRD** | Product Requirements Document | Tài liệu yêu cầu sản phẩm của một phân hệ: tính năng, user story, use case kèm luồng. |
| **RAID** | Risks, Assumptions, Issues, Dependencies | Sổ rủi ro, giả định, vấn đề và phụ thuộc của dự án. |
| **RTM** | Requirements Traceability Matrix | Ma trận truy vết: mỗi yêu cầu nối tới use case, màn hình và ca kiểm thử. |
| **SRD** | Screen Requirements Document | Tài liệu đặc tả màn hình: màn hình để làm gì, ai dùng, gọi API nào. |
| **SRS** | Software Requirements Specification | Đặc tả phần mềm tổng hợp: nối yêu cầu nghiệp vụ với thiết kế. |
| **use case** | use case | Một việc người dùng làm với hệ thống để đạt một mục tiêu, kèm các bước và các tình huống ngoại lệ. |
| **user story** | user story | Một câu nêu nhu cầu: là ai, muốn làm gì, để đạt điều gì. |

### Triển khai trên AWS

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **ALB** | Application Load Balancer | Bộ cân bằng tải của AWS: chia request cho nhiều bản đang chạy của ứng dụng. |
| **Aurora** | Amazon Aurora | Cơ sở dữ liệu tương thích Postgres do AWS quản lý: tự sao lưu, có bản đọc, khôi phục theo thời điểm. |
| **Aurora Global Database** | Amazon Aurora Global Database | Sao chép cơ sở dữ liệu liên tục sang vùng khác, độ trễ thường dưới một giây; dùng khi cả một vùng ngừng. |
| **AWS** | Amazon Web Services | Nền tảng điện toán đám mây của Amazon; nơi Kaori sẽ được triển khai. |
| **Bedrock** | Amazon Bedrock | Dịch vụ của AWS cho phép gọi các mô hình LLM của nhiều nhà cung cấp. |
| **cell** | deployment cell | Một cụm triển khai trọn vẹn của hệ thống tại một vùng. Mỗi tenant có một cell nhà; dữ liệu gốc không rời cell đó. |
| **CloudFront** | Amazon CloudFront | Mạng phân phối nội dung của AWS: phục vụ người dùng từ điểm gần họ nhất. |
| **CloudWatch** | Amazon CloudWatch | Dịch vụ thu log, số đo và báo động của AWS. |
| **data residency** | data residency | Yêu cầu dữ liệu phải được lưu trong một quốc gia hoặc khu vực nhất định. |
| **ECS** | Amazon Elastic Container Service | Dịch vụ của AWS để chạy container. |
| **EKS** | Amazon Elastic Kubernetes Service | Kubernetes do AWS quản lý. |
| **ElastiCache** | Amazon ElastiCache | Redis do AWS quản lý. |
| **Fargate** | AWS Fargate | Cách chạy container trên AWS mà không phải quản máy chủ. |
| **GPU** | Graphics Processing Unit | Bộ xử lý đồ hoạ; phần cứng cần để tự chạy mô hình LLM. |
| **KMS** | AWS Key Management Service | Dịch vụ quản lý khoá mã hoá của AWS. |
| **Multi-AZ** | Multiple Availability Zones | Chạy ở nhiều trung tâm dữ liệu trong cùng một vùng để một trung tâm hỏng không làm ngừng hệ thống. |
| **Route 53** | Amazon Route 53 | Dịch vụ tên miền của AWS; định tuyến người dùng tới đúng vùng. |
| **S3** | Amazon Simple Storage Service | Kho lưu tệp của AWS. |
| **Secrets Manager** | AWS Secrets Manager | Kho giữ bí mật (mật khẩu, khoá) của AWS, có xoay vòng và ghi nhật ký truy cập. |
| **SQS** | Amazon Simple Queue Service | Hàng đợi tin nhắn của AWS; nối tiến trình nhận request với tiến trình làm việc nặng. |
| **Terraform** | Terraform | Công cụ khai báo hạ tầng bằng mã, để dựng lại y hệt ở vùng khác. |
| **WAF** | Web Application Firewall | Tường lửa lọc request độc hại trước khi tới ứng dụng. |

### Chung

| Thuật ngữ | Tiếng Anh đầy đủ | Nghĩa |
|---|---|---|
| **dashboard** | dashboard | Bảng điều khiển: màn hình gom các chỉ số và biểu đồ chính. |
| **DBI** | Digital Business Indicators | Bộ chỉ số đánh giá mức độ chuyển đổi số doanh nghiệp do Bộ Thông tin và Truyền thông Việt Nam ban hành. |
| **E.164** | ITU-T Recommendation E.164 | Chuẩn quốc tế cho số điện thoại: dấu + rồi mã nước rồi số, tối đa 15 chữ số. |
| **North Star** | North Star metric | Chỉ số duy nhất đo giá trị cốt lõi sản phẩm mang lại. Của Kaori: doanh thu có nguy cơ mất đã được xử lý. |
| **OKR** | Objectives and Key Results | Cách đặt mục tiêu kèm kết quả then chốt đo được. |
| **onboarding** | onboarding | Các bước đầu tiên đưa một khách hàng mới vào sử dụng hệ thống. |
| **RFC 3339** | RFC 3339 Date and Time on the Internet | Chuẩn viết ngày giờ kèm múi giờ, ví dụ 2026-11-23T09:30:00+07:00. |
