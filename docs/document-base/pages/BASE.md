---
code: BASE
title: "Nền dựng module: vào doanh nghiệp là xây được ngay"
doc_type: plan
version: 0.26.0
status: in_review
updated: 2026-12-09
source: docs/source/pages/architecture/BASE.md
hash: sha256:b913fbf8427589dd2c8490a63e16613eebd24732092dd0bb531f09e5d4eac94e
---

# Nền dựng module: vào doanh nghiệp là xây được ngay

> Yêu cầu của Product Owner ngày 23/11/2026: dữ liệu thử (Kaori Partners từ Kaggle, Đồng Xanh) đã xoá; cần **một nền hoàn chỉnh** để khi bắt đầu triển khai cho một doanh nghiệp thật thì bắt tay xây module được ngay. Trang này là kế hoạch của nền đó (CR-011). Nó thay thứ tự lát cắt ở [REBUILD-RUST](REBUILD-RUST.md) mục 4 cho phần nền; các lát nghiệp vụ S4–S7 trở thành module dựng trên nền.

## 1. "Nền hoàn chỉnh" nghĩa là gì

Nền xong khi đạt cả bốn điều sau, đo được, không phải cảm nhận:

| # | Tiêu chí | Cách đo |
|---|---|---|
| N1 | Đưa một doanh nghiệp thật vào dùng trong **dưới 1 giờ**: tạo workspace, pháp nhân, chi nhánh, phòng ban, người quản lý đầu tiên; người đó nhận lời mời, đặt mật khẩu, đồng ý chính sách, đăng nhập | Chạy kịch bản nghiệm thu trên môi trường sạch, bấm giờ |
| N2 | Dựng một module mới có bảng riêng, quyền riêng, API, màn hình danh sách và chi tiết trong **dưới 1 ngày làm việc** | Sinh khung bằng `tools/new-module`, rồi viết phần nghiệp vụ |
| N3 | Module mới **tự có** cách ly tenant, nhật ký kiểm toán, chống gửi trùng, lỗi RFC 7807, log có `tenant_id`, đặc tả OpenAPI và kiểu TypeScript, mà người viết module không phải nhớ | Kiểm thử bất biến chạy trên module mẫu và trên module sinh ra |
| N4 | Một lệnh dựng cả hệ ở máy lập trình; một image chạy được trên AWS khi có hạ tầng | `docker compose up` và CI build image |

## 2. Vì sao đổi hướng (CR-011)

Kế hoạch cũ chép lại hệ thống Python và Java theo tám lát, lát nào cũng phải bằng tính năng cũ rồi mới tắt service cũ. Cách đó đúng khi có khách đang dùng hệ thống cũ. Nay không còn khách nào: dữ liệu trên hệ thống cũ là dữ liệu thử và đã xoá. Chép lại trước rồi mới phục vụ khách là làm ngược: tốn nhiều tháng cho tính năng chưa ai yêu cầu.

Hướng mới:

1. Dựng **nền** (mục 3) một lần, kỹ.
2. Vào doanh nghiệp nào thì dựng **module** cho đúng nghiệp vụ của họ trên nền, bằng bộ dựng module (mục 5).
3. Hệ thống cũ đóng băng, giữ làm tài liệu tham khảo: thuật toán làm sạch, nhận diện cột, phân tích được đọc lại khi dựng module tương ứng, không chạy song song.

## 3. Nền gồm những gì

| Bước | Việc | Tiêu chí xong |
|---|---|---|
| B1 | Bộ chạy migration trong `kaori-server` và **schema lõi** (mục 4): workspace, pháp nhân, chi nhánh, phòng ban, người dùng, vai trò, phạm vi pháp nhân, chính sách và sự đồng ý, phiên, nhật ký kiểm toán, khoá chống gửi trùng. `TenantTx` nhận **phạm vi pháp nhân** (danh sách), đúng [DEPLOY-AWS](DEPLOY-AWS.md) mục 5.2 | Migration chạy từ DB trống; kiểm thử RLS theo phạm vi trên Postgres thật. **Xong 23/11/2026**: migration 0153, lệnh `kaori-server migrate`, 6 kiểm thử schema lõi (đã thử đột biến) |
| B2 | `kaori-auth`: băm mật khẩu argon2id, đăng nhập, refresh xoay vòng, đăng xuất, MFA TOTP, chặn token chưa đồng ý chính sách ([SRS-CONSENT](SRS-CONSENT.md)). Bộ trích `Auth` trong handler dựng `TenantContext` từ token đã kiểm, không có cách nào khác (GAP-039 mục 1). Quyền kiểm bằng `require(Permission::…)` | Kiểm thử luồng đăng nhập, refresh, token bị thu hồi, token chưa đồng ý. **Xong 23/11/2026**: crate `kaori-auth`, migration 0154 (cổng phiên kiểm ở mỗi request), crate `kaori-http` tách lớp HTTP cho module dùng chung; 17 kiểm thử luồng trên Postgres (thử đột biến 13 chốt, đều đỏ) và 22 kiểm thử đơn vị; đã qua hai lượt rà soát độc lập (kiến trúc Rust, bất biến bảo mật). Chi tiết ở mục 7 |
| B3 | Quản trị nền tảng tối thiểu: lệnh tạo admin đầu tiên, tạo workspace và pháp nhân, mời người quản lý đầu tiên, phát hành phiên bản chính sách | Kịch bản N1 chạy bằng API. **Xong 23/11/2026**: crate `kaori-admin` (`/platform`, `/org`), lời mời và đặt lại mật khẩu, D9, migration 0156; kiểm thử N1 trọn luồng từ cơ sở dữ liệu trống (phần API khoảng 1,5 giây). Chi tiết ở mục 8 |
| B4 | Lớp dùng chung cho mọi module: chống gửi trùng (K-13), ghi nhật ký kiểm toán (K-6), phân trang theo con trỏ, phong bì phản hồi, sinh OpenAPI tại `/api/v1/openapi.json` và kiểu TypeScript | Module mẫu dùng được cả bốn mà không tự viết. **B4a xong 23/11/2026**: phong bì, phân trang theo con trỏ, chống gửi trùng (migration 0157), tiện ích nhật ký; chi tiết ở mục 9. **B4b xong 23/11/2026**: đặc tả OpenAPI, kiểu TypeScript, kiểm hợp đồng trong kiểm thử; mục 9.1. **B4c xong 23/11/2026**: route nghiệp vụ dưới `/api/v1`, đặc tả công khai không có vùng quản trị, giới hạn tần suất theo IP, header bảo mật, CORS theo cấu hình; mục 9.2. **B4d xong 24/11/2026**: hàng đợi sự kiện trong Postgres thay Kafka và ZooKeeper (migration 0158), sự kiện có kiểu, phát cùng giao dịch, trang quản trị hàng đợi; mục 9.3 |
| B5 | **Bộ dựng module**: trait `Module`, sổ đăng ký module trong `kaori-server`, lệnh `tools/new-module <tên>` sinh crate, migration, route CRUD, kiểm thử cách ly, trang tài liệu và trang frontend. Một **module mẫu** chạy trọn từ màn hình tới bảng | Tiêu chí N2, N3. **B5a xong 24/11/2026**: crate `kaori-module` (trait `Module`, sổ đăng ký kiểm quy ước lúc khởi động, ghép migration, `testkit` kiểm bất biến N3 trên Postgres), danh mục quyền `GET /api/v1/org/permissions`, module mẫu `sample` chạy trọn từ API tới bảng; mục 10. **B5b xong 24/11/2026**: lệnh `tools/new-module` sinh module từ chính module mẫu, đăng ký vào `kaori-server`, sinh khung tài liệu; CI sinh thử một module và chạy kiểm thử của nó; mục 10.1. Khuôn trang frontend chuyển sang B6 |
| B6 | Frontend nối với nền Rust theo khuôn giao diện mới: đăng nhập, màn hình đồng ý, giữ phiên, menu theo quyền, các màn nền của hai cổng, trang của module mẫu; thêm khuôn trang vào `tools/new-module`. **Đối chiếu yêu cầu và kế hoạch: mục 12** (làm trước khi code, theo yêu cầu của Product Owner) | Kịch bản N1 chạy trên giao diện; module sinh mới có sẵn trang |
| B7 | Môi trường: `docker compose` cho Postgres, Redis, `kaori-server` hai vai, frontend; dữ liệu khởi tạo chỉ gồm chính sách và admin đầu tiên, không có doanh nghiệp ảo. Stack không có thành phần Java (D11) | Tiêu chí N4; `kaori-server` thay cổng 8080 mà hệ cũ mất khi gỡ Java |

Ngoài nền, chưa làm: thanh toán và gói cước, SSO, khoá kích hoạt, các module nghiệp vụ. Mỗi thứ là một module khi có khách cần.

## 4. Schema lõi

Hệ thống mới dùng schema mới, bắt đầu từ cơ sở dữ liệu trống. Migration nằm ở `backend/migrations/`, đánh số tiếp từ 0152.

| Bảng | Nội dung | Cách ly |
|---|---|---|
| `workspaces` | Khách hàng ký hợp đồng với Kaori | Quản trị nền tảng |
| `enterprises` | Pháp nhân: `parent_enterprise_id`, `country_code`, `home_cell`, `base_currency`, `locale`, `timezone` | Theo phạm vi pháp nhân |
| `branches`, `departments` | Chi nhánh (có múi giờ, ngôn ngữ), phòng ban (cây) | Theo phạm vi pháp nhân |
| `users` | Danh tính một người: email, băm mật khẩu, trạng thái, MFA | Theo workspace |
| `user_enterprise_grants` | Người dùng được làm việc ở pháp nhân nào, với vai trò gì | Theo phạm vi pháp nhân |
| `platform_admins` | Nhân viên Kaori | Chỉ quản trị nền tảng |
| `policy_documents`, `policy_versions`, `user_policy_consents` | Theo [SRS-CONSENT](SRS-CONSENT.md) mục 4 | Văn bản dùng chung; sự đồng ý chỉ ghi thêm |
| `auth_sessions` | Phiên và refresh token (chỉ lưu băm), xoay vòng theo họ token | Theo người dùng |
| `audit_log` | Ai làm gì, trên dữ liệu nào, kết quả; chỉ ghi thêm (K-6) | Theo phạm vi pháp nhân |
| `idempotency_keys` | Khoá chống gửi trùng và phản hồi đã trả (K-13) | Theo phạm vi pháp nhân |

Chính sách RLS của bảng mới đọc một biến phiên duy nhất: `app.enterprise_scope`, danh sách mã pháp nhân phân cách bằng dấu phẩy, so bằng `enterprise_id = ANY(...)`. Danh sách rỗng hoặc không đặt thì không thấy dòng nào và không ném lỗi, nên bẫy chuỗi rỗng ép kiểu `uuid` của hệ thống cũ không còn chỗ xảy ra.

## 5. Một module trông thế nào

```text
backend/modules/<tên>/
├── Cargo.toml       crate `kaori-mod-<tên>`
├── migrations/      YYYYMMDDhhmmss_<mô tả>.sql: bảng `<tên>_…`, có RLS theo phạm vi pháp nhân
├── src/lib.rs       impl Module: tên, tên hiển thị, quyền, migration, route
├── src/routes.rs    handler nhận Auth, mở TenantTx, trả ApiResult
├── src/repo.rs      câu SQL của module
└── tests/           kiểm thử cách ly, phân quyền, chống gửi trùng, nhật ký, hợp đồng API (testkit)
docs/source/data/modules/<MÃ>.json   yêu cầu, quy tắc, màn hình (sinh sẵn khung)
frontend/app/(app)/p2/<tên>/          trang danh sách và chi tiết (sinh sẵn khung)
```

Quy tắc của module: chỉ chạm cơ sở dữ liệu qua `TenantTx`; không gọi module khác trực tiếp mà qua trait công khai của module đó; quyền khai báo trong `Module::permissions()` và hiện ra ở trang phân quyền; mọi route ghi dữ liệu có chống gửi trùng và ghi nhật ký kiểm toán do nền làm sẵn. Cách làm cụ thể ở mục 10.

## 6. Quyết định kèm theo

| Mã | Quyết định | Thay cho | Trạng thái |
|---|---|---|---|
| D1 | Dựng nền và bộ dựng module trước; module nghiệp vụ dựng theo nhu cầu khách | Thứ tự S1–S7 chép lại hệ thống cũ ([REBUILD-RUST](REBUILD-RUST.md) mục 4) | Theo yêu cầu của Product Owner ngày 23/11/2026 |
| D2 | Schema mới từ cơ sở dữ liệu trống; 151 migration cũ vào lưu trữ, không gộp | R4 (gộp thành bản gốc tại MIG-151) | Product Owner xác nhận ngày 23/11/2026 |
| D3 | Không chuyển tiếp endpoint phân tích tới động cơ Python cũ; phân tích là module dựng khi khách cần | Một phần CR-009 và GAP-022 | Product Owner xác nhận ngày 23/11/2026 |
| D4 | Đăng nhập bằng email, mật khẩu và MFA TOTP trong nền; SSO là module sau | — | Đề xuất |
| D5 | JWT ký EdDSA (Ed25519), khoá từ kho bí mật, token mang `kid` | RS256 của hệ thống cũ | Đề xuất; không còn token cũ nào phải đọc |
| D6 | Mỗi request đã đăng nhập kiểm trạng thái phiên trong cơ sở dữ liệu bằng một câu lệnh | Chỉ tin hạn của access token | Đề xuất; cần cho SRS-CONSENT mục 7 tiêu chí 3 |
| D7 | Bí mật xác thực (TOTP) mã hoá bằng **một khoá nền tảng** trong kho bí mật (KMS trên AWS); bản mã mang mã khoá để đổi khoá. Khoá riêng từng tenant dành cho dữ liệu nghiệp vụ nhạy cảm, nơi cần huỷ khoá để xoá dữ liệu khi khách rời đi. Bí mật TOTP gắn với người dùng và bị xoá cùng họ, nên không cần khoá riêng | Ghi chú "khoá của tenant" ở migration 0153 | Product Owner chọn theo đề xuất ngày 23/11/2026 |
| D8 | Việc xuyên tenant chạy trên **tài khoản cơ sở dữ liệu riêng** (thuộc vai `kaori_admin`) và kho kết nối riêng. RLS chỉ coi là quản trị khi cờ `app.is_admin` bật VÀ tài khoản đăng nhập thuộc `kaori_admin` (migration 0155) | Ranh giới chỉ là biến phiên mà mã ứng dụng tự đặt | Product Owner chọn theo đề xuất ngày 23/11/2026 |
| D10 | Khi chưa có kênh gửi thư, nhân viên Kaori chỉ đặt lại mật khẩu được cho tài khoản **đã bật MFA**: người cầm token vẫn cần mã trên điện thoại của chủ tài khoản. Tài khoản chưa bật MFA chờ kênh gửi thư | Nhân viên đặt lại mật khẩu cho mọi tài khoản đang hoạt động | Product Owner chọn ngày 23/11/2026 |
| D11 | **Gỡ Java khỏi dự án** vì lý do bảo mật. Ngày 23/11/2026 đã xoá `auth-service`, `api-gateway` và các thành phần chạy trên JVM (Kafka, ZooKeeper, kafka-ui), cùng job Java trong CI, mục `docker-compose` và mục Maven/Docker trong Dependabot. Hệ cũ (giao diện Next.js, service Python) không còn đăng nhập và cổng 8080 cho tới khi giao diện chạy với `kaori-server` (B6, B7). Bản xây lại không dùng Java. Không gỡ JDK trên máy lập trình: đó là việc của từng người | Giữ Spring Boot tới giai đoạn 3 ([ADR-0027](ADR-0027.md)); thay dần sau khi bản Rust xong | Product Owner ngày 23/11/2026 |
| D9 | **Mọi vai nhân viên Kaori** phải qua MFA mới dùng cổng quản trị (Product Owner yêu cầu cho `ADMIN`; `SUPPORT`, `CSM` cũng xem dữ liệu khách nên áp chung). Nhân viên được **gán vào một số workspace**; chỉ `SUPER_ADMIN` thấy mọi workspace | Chỉ `SUPER_ADMIN` bắt MFA; mọi nhân viên thấy mọi tenant | Product Owner ngày 23/11/2026; làm ở B3 |
| D12 | **Khoá kích hoạt nằm ngoài nền.** Doanh nghiệp vào hệ thống bằng lời mời: lời mời đã là một khoá dùng một lần, gắn với một email. Ba màn Platform Key và nhánh khoá của màn `02-auth-active-token` ẩn ở B6; FR-IDENTITY-010, FR-PLATFORM-012 chuyển "Hoãn". Tự đăng ký bằng khoá là một module, khi có nhu cầu | REBUILD-RUST lát S2; SRS-CONSENT mục 1 dòng "tự đăng ký bằng khoá kích hoạt" | Product Owner ngày 25/11/2026 |
| D13 | **Nhân viên Kaori dựng cơ cấu doanh nghiệp** (workspace, pháp nhân, chi nhánh, phòng ban) ở cổng nền tảng (mục 8). Onboarding phía khách rút còn: đồng ý chính sách, xem cơ cấu đã có, mời thành viên. Thương hiệu và bước chọn "wedge" là module sau | Wizard của khuôn để khách tự khai công ty, thương hiệu, phòng ban | Product Owner ngày 25/11/2026 |
| D14 | **Mọi tài khoản phải bật MFA ở lần đăng nhập đầu**, cả người dùng doanh nghiệp (đóng GAP-007). Nhờ vậy D10 (nhân viên chỉ đặt lại mật khẩu cho tài khoản đã bật MFA) luôn áp được khi chưa có kênh gửi thư. Mất điện thoại: nhân viên Kaori đặt lại MFA sau khi xác minh danh tính ngoài hệ thống, cần hai nhân viên duyệt, và một nhân viên không được vừa đặt lại MFA vừa đặt lại mật khẩu của cùng tài khoản trong 24 giờ | MFA tuỳ chọn với người dùng doanh nghiệp; tài khoản chưa bật MFA không có đường khôi phục | Product Owner ngày 25/11/2026 |
| D15 | **Refresh token nằm trong cookie** `HttpOnly; Secure; SameSite=Strict`, đường dẫn riêng cho mỗi cổng, kèm chống CSRF. JavaScript không đọc được refresh token; access token chỉ ở bộ nhớ trang; cấm `localStorage` (mục 7) | Trả refresh token trong thân phản hồi để giao diện tự giữ | Product Owner ngày 25/11/2026 |
| D16 | Phiên của nhân viên Kaori ngắn hơn người dùng doanh nghiệp: bỏ quên **30 phút**, tối đa **12 giờ** (biến cấu hình riêng). Ma trận vai nhân viên × route ghi ở mục 12.4 | Cùng mức người dùng (3 ngày, 30 ngày) | Product Owner duyệt ngày 25/11/2026 |
| D17 | Gói cước, ngành của workspace, thương hiệu nằm ngoài nền; bộ lọc và trường tương ứng của khuôn ẩn ở B6 | Khuôn có bộ lọc gói, ngành; Branding Editor | Product Owner duyệt ngày 25/11/2026 |
| D18 | **Cổng nền tảng chạy ở origin riêng** (ví dụ `admin.<tên miền>`), tách khỏi cổng doanh nghiệp (`app.<tên miền>`). Mỗi cổng một danh sách origin; route xác thực của cổng nào chỉ nhận `Origin` của cổng đó | Hai cổng chung một origin, tách theo đường dẫn: XSS ở một trang gọi được route của cổng kia khi nhân viên dùng chung trình duyệt | Product Owner ngày 25/11/2026, theo kết quả rà bảo mật thiết kế |
| D19 | Người dùng **mất cả điện thoại lẫn mật khẩu** khi chưa có kênh gửi thư: quy trình ngoại lệ có ghi chép. SUPER_ADMIN mở hồ sơ khôi phục, xác minh danh tính ngoài hệ thống kèm xác nhận của người quản lý bên khách; một nhân viên khác duyệt; tài khoản được đặt lại cả mật khẩu lẫn MFA, người dùng phải tự đổi mật khẩu ngay ở lần đăng nhập đầu | Không khôi phục được cho tới khi có kênh thư | Product Owner ngày 25/11/2026 |
| D20 | Nhật ký kiểm toán phía khách (`/org/audit`) hiện việc nhân viên Kaori đã làm trên dữ liệu của khách, kèm **vai** và mã tham chiếu để hỏi Kaori; không hiện tên hay email nhân viên | Khách không thấy việc nhân viên đọc dữ liệu của mình | Product Owner ngày 25/11/2026 |
| D21 | **Nhân viên Kaori chỉ mời được người quản lý đầu tiên**, tức khi pháp nhân chưa có MANAGER đang hoạt động. Sau đó mọi lời mời do người quản lý bên khách làm | SUPER_ADMIN, ADMIN, CSM mời được người dùng với mọi vai và tự nhận token, nên có thể tự tạo tài khoản quản lý cho mình trong doanh nghiệp của khách | Product Owner ngày 25/11/2026 |
| D22 | Ngoại lệ của D21: khi pháp nhân chưa có người quản lý đang hoạt động (kể cả quản lý chi nhánh), nhân viên Kaori được **cấp quyền MANAGER cho một tài khoản đang hoạt động sẵn có** trong workspace, không phát token (tập đoàn có một người quản lý chung cho công ty mẹ và công ty con). Tài khoản đang chờ thì không | Không cho: công ty con phải có người quản lý mới bằng email khác | Product Owner ngày 25/11/2026 |
| D23 | Người duyệt yêu cầu khôi phục **chưa từng** được người tạo yêu cầu mời vào (không giới hạn thời gian) | Giới hạn 30 ngày: một SUPER_ADMIN tự mời tài khoản phụ, chờ 30 ngày rồi tự duyệt | Product Owner ngày 25/11/2026 |
| D24 | Duyệt đặt lại toàn bộ (D19): token đặt lại mật khẩu giao cho **người duyệt**, không cho người tạo yêu cầu, để không ai vừa mở yêu cầu vừa cầm token | Giao cho người tạo yêu cầu | Product Owner ngày 25/11/2026 |
| D25 | Giới hạn tần suất theo người gọi cho route khôi phục tài khoản, lời mời và route đọc ở `/platform` làm ở B6.8 (trước khách production). Riêng mã TOTP sai khi xác thực lại để tạo hay duyệt khôi phục tính vào bộ đếm khoá tài khoản ngay từ B6.3 | Làm hết ở B6.3 | Product Owner ngày 25/11/2026, theo rà kế hoạch [PLAN-B63](PLAN-B63.md) |
| D26 | Với tài khoản **đang chờ** nhận lời mời, chỉ người quản lý có quyền đầy đủ ở **mọi** pháp nhân mà tài khoản có quyền mới được cấp thêm quyền hoặc phát lại lời mời (cổng doanh nghiệp có route phát lại riêng). Token kích hoạt mọi quyền của tài khoản, nên người cầm token không bao giờ mở được quyền mà chính họ không tự cấp được. Tài khoản còn lời mời của nhân viên Kaori thì khách không đụng được (nhân viên phát lại) | Chỉ người tạo lời mời: người đó nghỉ việc thì tài khoản kẹt | Product Owner ngày 25/11/2026, theo rà mã B6.3a (đường vòng qua tài khoản phụ; lời mời do khách tạo hết hạn không ai phát lại được) |
| D27 | Khi nhân viên Kaori tạo pháp nhân hay cho một pháp nhân người quản lý đầu tiên (kể cả D22), nhật ký ghi thêm một dòng cho **mỗi pháp nhân hiện có của workspace**, để quản lý hiện có của khách thấy (theo tinh thần D20). Không chặn việc tạo | Chỉ ghi ở pháp nhân mới: nhân viên tạo pháp nhân trống rồi tự làm người quản lý đầu tiên mà khách không thấy | Product Owner ngày 25/11/2026, theo rà mã B6.3a |

D2 và D3 hợp lý vì lý do của R4 và CR-009 là không làm gián đoạn khách đang dùng hệ thống cũ; lý do đó không còn. Product Owner đã xác nhận cả hai.

## 7. Xác thực đã dựng (B2)

Route `/auth/*`: đăng nhập người dùng doanh nghiệp và nhân viên Kaori, bước MFA, làm mới token, đăng xuất, hồ sơ, đổi pháp nhân, bật MFA, xem và đồng ý chính sách. Hợp đồng chi tiết ở đầu tệp `backend/crates/kaori-auth/src/routes.rs`.

| Việc | Cách làm |
|---|---|
| Mật khẩu | argon2id (m = 19 MiB, t = 2, p = 1), chạy trên luồng chặn, số lần chạy cùng lúc có trần (khoảng hai lần số lõi CPU; đầy thì `AUTH.BUSY`). Băm không bao giờ chạy khi đang giữ kết nối hay khoá dòng |
| Không lộ tài khoản | Email không tồn tại, mật khẩu sai, tài khoản đang khoá tạm hoặc không còn hoạt động: cùng một lỗi `AUTH.INVALID_CREDENTIALS`, cùng thời gian xử lý |
| Khoá tạm | Sai mật khẩu hoặc mã MFA 5 lần liên tiếp thì khoá 15 phút. Lần thử trong lúc khoá không kéo dài khoá nhưng vẫn ghi nhật ký |
| Token | Access token JWT EdDSA, mặc định 15 phút, mang pháp nhân đang làm việc, mọi pháp nhân được cấp quyền (phạm vi pháp nhân) và phiên bản quyền. Phiếu MFA là JWT khác `aud`, không dùng thay access token được. Phản hồi chứa token có `Cache-Control: no-store` |
| Phiên | Một phiên là một họ refresh token. Mỗi lần làm mới, refresh token cũ hết hiệu lực. Gửi lại token cũ trong 30 giây (phản hồi trước bị mất, hai tab cùng làm mới) thì được cặp mới; sau 30 giây thì cả phiên bị thu hồi (`AUTH.REFRESH_REUSED`). Phiên dài tối đa 30 ngày, bỏ quên 3 ngày thì hết |
| Kiểm ở mỗi request | `kaori_session_state(sid, phiên bản quyền)`: phiên còn sống không, tài khoản và workspace còn hoạt động không, quyền có đổi sau khi cấp token không, đã đồng ý bản chính sách hiện hành chưa. Đăng xuất, khoá tài khoản, thu hồi quyền, đình chỉ pháp nhân và chính sách mới có hiệu lực ngay ở request kế tiếp |
| Thu hồi quyền | Cấp, thu hồi, đổi vai ở pháp nhân, hoặc đổi trạng thái pháp nhân làm tăng phiên bản quyền của người dùng (trigger). Token cũ nhận `AUTH.TOKEN_STALE`; làm mới thì nhận quyền mới. Nếu pháp nhân đang làm việc bị thu hồi, phản hồi làm mới có `enterprise_changed: true` để giao diện tải lại ngữ cảnh |
| Đồng ý chính sách | Đúng SRS-CONSENT: token chưa đồng ý chỉ gọi được route chính sách và đăng xuất (`POLICY.CONSENT_REQUIRED`); đồng ý thiếu văn bản thì không ghi dòng nào; bản không còn hiện hành bị từ chối (`POLICY.VERSION_OUTDATED`); sửa biên tập không bắt đồng ý lại. Ngôn ngữ ghi vào bằng chứng là ngôn ngữ của chính phiên bản người dùng đã mở |
| MFA | TOTP RFC 6238 (6 chữ số, 30 giây, lệch một bước). Bật MFA phải nhập lại mật khẩu. Bí mật mã hoá AES-256-GCM, gắn với chủ tài khoản. Một mã chỉ dùng một lần. `SUPER_ADMIN` chưa qua MFA bị từ chối ở cổng quản trị nhưng vẫn tự bật MFA được |
| Quyền | Module khai báo `Permission::new("miền.việc", &[vai…])`. `auth.require(&Q)` kiểm ở pháp nhân đang làm việc; `auth.require_in(pháp_nhân, &Q)` kiểm ở pháp nhân khác trong phạm vi |
| Địa chỉ IP | Chỉ đọc `X-Forwarded-For` khi `KAORI_TRUSTED_PROXY_HOPS` > 0 (sau ALB đặt 1); mặc định không ghi IP, vì header do máy khách tự điền được |
| Hàm SECURITY DEFINER | search_path ghim tường minh, `pg_temp` đứng cuối: bảng tạm không che được bảng thật. Hàm dò trạng thái đồng ý chỉ trả kết quả trong giao dịch quản trị |
| Nhật ký | `auth.login`, `auth.logout`, `auth.refresh` (dùng lại), `auth.session_revoke` (hệ thống tự thu hồi), `auth.mfa_begin`, `auth.mfa_enable`, `auth.mfa_verify`, `auth.switch_enterprise`, `policy.consent`; cả kết cục thành công lẫn bị từ chối, ghi cùng giao dịch |

Bí mật: `auth/jwt_signing_key`, `auth/mfa_key`. Máy lập trình sinh bằng `kaori-server gen-secrets`. Chỉ vai `api` cần hai bí mật này.

Quy tắc cho người viết module: RLS kiểm **phạm vi** pháp nhân, không kiểm **vai**. Trong giao dịch mở bằng `auth.tenant()`, ghi vào pháp nhân nào trong phạm vi cũng qua được RLS; route ghi vào pháp nhân khác pháp nhân đang làm việc phải gọi `auth.require_in` trước. Route của module dùng `Auth` hoặc `PlatformAuth`, không dùng `ActiveSession`.

Chưa làm, có chủ:

| Việc | Ở đâu |
|---|---|
| Kẻ biết email vẫn khoá tạm được tài khoản người khác: khoá sau 5 lần sai, mà 5 lần trong 15 phút luôn dưới ngưỡng theo IP của B4c (mục 9.2). Cần khoá theo cặp IP và tài khoản, khoá tăng dần, hoặc thử thách sau N lần sai | Trước khi có khách production |
| Chốt nơi giữ refresh token ở trình duyệt: cookie HttpOnly hay bộ nhớ trang. Không để trong `localStorage` | B6 |
| Giao diện làm mới token một luồng giữa các tab (khoảng ân hạn 30 giây giảm rủi ro nhưng không thay được) | B6 |
| Nhận lời mời, đặt mật khẩu lần đầu, tạo tài khoản quản trị đầu tiên, đặt lại MFA | B3 |
| Rút lại sự đồng ý, xuất bằng chứng đồng ý | Theo SRS-CONSENT mục 8 |
| Đổi khoá ký JWT không bắt mọi người đăng nhập lại: token đã mang `kid`, cần đọc thêm khoá cũ khi kiểm | Khi có quy trình đổi khoá |
| Lọc theo chi nhánh (`branch_id` của quyền) chưa đi tới RLS | Khi module đầu tiên cần |
| `/auth/*` không nhận `Idempotency-Key`: phản hồi chứa token không được lưu vào kho chống gửi trùng, và kho đó khoá theo pháp nhân nên không áp được cho nhân viên Kaori. Ngoại lệ có chủ ý của K-13 | Ghi ở đây |

Ba câu hỏi mở của B2 đã được Product Owner trả lời ngày 23/11/2026: xem D7, D8, D9 ở mục 6.

## 8. Đưa doanh nghiệp vào dùng (B3)

Kịch bản N1 chạy trọn bằng API trong kiểm thử `backend/crates/kaori-server/tests/n1_onboarding.rs`, từ cơ sở dữ liệu trống, phần API mất khoảng 1,5 giây:

1. Người vận hành chạy `kaori-server bootstrap-admin <email> <tên>` trên hệ thống trống. Lệnh tạo `SUPER_ADMIN` ở trạng thái chờ và giao token lời mời (sống 1 giờ): in ra màn hình chỉ khi đang chạy trong terminal, còn chạy như việc trên máy chủ thì phải chỉ `--token-file <tệp>` để token không lọt vào log. Token thất lạc thì chạy lại để nhận token mới; khi đã có `SUPER_ADMIN` hoạt động thì lệnh bị từ chối (`PLATFORM.ALREADY_BOOTSTRAPPED`).
2. `SUPER_ADMIN` nhận lời mời ở `POST /auth/invitations/accept` (đặt mật khẩu), bật MFA, làm mới token.
3. Phát hành hai văn bản bắt buộc trong **một** request (`POST /platform/policies/versions`, nhiều phiên bản một giao dịch). Phát hành lần lượt không được: sau văn bản đầu, chính người phát hành thành "chưa đồng ý" và bị chặn. Rồi tự đồng ý.
4. Tạo workspace, pháp nhân (mỗi pháp nhân tự có trụ sở), công ty con ở nước khác, chi nhánh, phòng ban.
5. Mời người quản lý đầu tiên. Người đó nhận lời mời, đặt mật khẩu và đánh dấu đồng ý chính sách trên cùng màn hình; tài khoản và sự đồng ý ghi cùng một giao dịch (`register_form`), rồi vào thẳng.
6. Người quản lý mời nhân viên (`POST /org/invitations`), xem danh sách (`GET /org/users`), thu hồi quyền (`DELETE /org/users/{user}/grants/{pháp nhân}`). Token của người bị thu hồi hết hiệu lực ngay. Không thu hồi được người quản lý cuối cùng của pháp nhân (`ORG.LAST_MANAGER`).

| Việc | Cách làm |
|---|---|
| Lời mời | Token 256 bit dùng một lần, chỉ lưu băm. Lời mời sống 7 ngày, đặt lại mật khẩu sống 1 giờ. Mỗi người chỉ có một token mở cho mỗi mục đích; phát mới thì token cũ hết hiệu lực. Lời mời hết hạn thì phát lại: người quản lý đầu tiên còn chờ do nhân viên Kaori phát lại (`POST /platform/users/{id}/invitation`, D21); người do khách mời do người quản lý có quyền đầy đủ ở mọi pháp nhân của người đó phát lại (`POST /org/users/{id}/invitation`, D26); nhân viên Kaori phát lại cho nhau (`POST /platform/admins/{id}/invitation`) |
| Ai nhận token | Chỉ người phát lời mời cho một tài khoản **mới tạo**, hoặc nhân viên Kaori đã được gán workspace (D9). Quản lý doanh nghiệp mời một email đang chờ sẵn thì chỉ cấp thêm quyền, KHÔNG nhận token: tài khoản đó có thể có quyền ở pháp nhân ngoài phạm vi người mời |
| Nhận lời mời | Kiểm mọi điều kiện (workspace hoạt động, còn quyền ở ít nhất một pháp nhân) TRƯỚC khi ghi. Không đạt thì không đổi gì, lời mời còn nguyên để dùng khi doanh nghiệp cấp lại quyền |
| Đặt lại mật khẩu | Nhân viên Kaori (`SUPER_ADMIN`, `ADMIN`, `SUPPORT`) phát token, chỉ cho tài khoản đã bật MFA (D10; chưa bật thì `USER.MFA_REQUIRED_FOR_RESET`). Nhận xong thì mọi phiên cũ kết thúc; không đăng nhập luôn, nên vẫn phải qua MFA |
| Gán nhân viên (D9) | `POST /platform/admins/{id}/workspaces`, bỏ gán bằng `DELETE`. Vai khác `SUPER_ADMIN` chạm workspace không được gán thì nhận `WORKSPACE.NOT_FOUND`. `ADMIN` tạo workspace thì tự được gán |
| Email trùng giữa các workspace | Email là định danh toàn hệ thống. Mời một email đã thuộc workspace khác thì nhận `USER.EMAIL_UNAVAILABLE`, không nói thêm |
| Cách ly ở `/org` | State của route `/org` không cầm `AdminGrant`; mọi câu lệnh chạy trong `TenantTx`, RLS giới hạn theo workspace và phạm vi pháp nhân của người gọi. Mời vào pháp nhân ngoài phạm vi trả `ENTERPRISE.NOT_FOUND`. Quản lý chỉ được giao một chi nhánh hay phòng ban không quản được người dùng (`ORG.SCOPE_LIMITED`) |
| Người quản lý cuối cùng | Chỉ đếm người quản lý có tài khoản đang hoạt động: mời một quản lý mới chưa nhận lời mời không đủ để người cũ rời đi |
| Không lưu đệm | Mọi phản hồi của `/auth`, `/platform`, `/org` có `Cache-Control: no-store` |
| Nhật ký | Thao tác của nhân viên Kaori lên người dùng (đặt lại mật khẩu, phát lại lời mời) ghi một dòng cho mỗi pháp nhân người đó có quyền, để quản lý doanh nghiệp đọc được. Tạo pháp nhân và cho người quản lý đầu tiên ghi một dòng cho mỗi pháp nhân của workspace (D27). Nhân viên đọc danh sách pháp nhân của khách cũng để lại dấu vết (`platform.enterprise_list`). Các mã: `platform.bootstrap`, `platform.workspace_create`, `platform.invitation_resend`, `platform.admin_invitation_resend`, `platform.enterprise_create`, `platform.branch_create`, `platform.department_create`, `platform.admin_invite`, `platform.admin_assign`, `platform.admin_unassign`, `platform.password_reset`, `policy.publish`, `org.user_invite`, `org.invitation_resend`, `org.grant_revoke`, `platform.first_manager_grant` (D22), `platform.first_manager_superseded` (lời mời người quản lý đầu tiên bị thay), `auth.invitation_accept`, `auth.invitation_superseded` (D21 khi nhận lời mời) |

Chưa làm, có chủ:

| Việc | Ở đâu |
|---|---|
| Gửi lời mời qua thư. Hiện token trả cho người mời để chuyển tay | Module thông báo, khi có nhà cung cấp gửi thư |
| Đổi vai của một người (hiện thu hồi rồi mời lại), vô hiệu hoá tài khoản, đặt lại MFA khi mất điện thoại | B3 bổ sung khi có khách |
| Quản lý doanh nghiệp tự thêm chi nhánh, phòng ban | Module tổ chức |
| Chống gửi trùng (`Idempotency-Key`) cho các route tạo mới | B4 |
| Giải phóng email bị giữ bởi tài khoản chờ không ai nhận (một workspace mời trước email của người thuộc khách khác thì khách kia không mời được) | Việc dọn định kỳ, khi có khách gặp |
| D9 đang giữ bằng quy ước (mỗi handler `/platform` gọi `ensure_workspace`) cộng kiểm thử `d9_*`, chưa bằng RLS | Khi `/platform` có thêm nhiều route |

Câu hỏi về token đặt lại mật khẩu đã được Product Owner trả lời ngày 23/11/2026: xem D10 ở mục 6.

## 9. Lớp dùng chung cho module (B4a)

Ba thứ mọi route nghiệp vụ có sẵn, người viết module không tự làm:

| Việc | Cách dùng trong handler | Ghi chú |
|---|---|---|
| Phong bì phản hồi | Trả `data(x)`, `created(x)` hoặc `Page::new(rows, &q, khoá)?.into_data()` (crate `kaori-http`) | Lớp cửa vào bọc thành `{ data, meta: { request_id, trace_id, server_time } }`. Lỗi vẫn là RFC 7807 |
| Phân trang theo con trỏ | Nhận `ApiQuery<PageQuery>`; đọc `q.fetch()` dòng theo khoá `(…, id)` sau `q.after()?`; trả `Page` | `?cursor=&limit=`, mặc định 50, tối đa 500. `meta.next_cursor` là null khi hết. Con trỏ hỏng: `PAGE.CURSOR_INVALID` |
| Chống gửi trùng (K-13) | Không làm gì: lớp `kaori_auth::idempotency::layer` gắn ở router. Phản hồi chứa bí mật thì đánh dấu `data(x).no_replay()` | POST phải có `Idempotency-Key`. Gửi lại cùng khoá, cùng nội dung: trả lại kết quả cũ (header `Idempotency-Replayed: true`), handler không chạy lần hai. Khoá cũ với nội dung khác: `IDEMPOTENCY.KEY_REUSED`. Kết quả thất bại không lưu. Phản hồi `no_replay` không lưu thân, gửi lại nhận `IDEMPOTENCY.ALREADY_DONE`. Giữ 24 giờ, theo chủ thể đăng nhập; pháp nhân đang làm việc nằm trong dấu vân tay request. Chỉ phiên đang hoạt động mới được trả lại kết quả. Handler và bước lưu chạy trong một task riêng, nên hết thời gian hay khách ngắt kết nối không làm mất kết quả. Lần trước không rõ kết quả thì trả `IDEMPOTENCY.OUTCOME_UNKNOWN`, **không bao giờ chạy lại**. Thân tối đa 1 MiB; dòng hết hạn được dọn dần ở mỗi lần giữ chỗ |
| Nhật ký kiểm toán (K-6) | `audit::record(tx.conn(), &auth.audit("miền.việc", Outcome::Success).target(…))` trong cùng giao dịch | Người làm, workspace, pháp nhân và `request_id` đã điền sẵn |

`/auth/*` không đòi `Idempotency-Key`: đăng nhập và làm mới token không cần, còn phản hồi chứa token thì không được lưu (ngoại lệ có chủ ý của K-13, xem mục 7). `/health`, `/ready` không dùng phong bì.

Khoá chống gửi trùng nằm trong Postgres, không trong Redis như [ARCH](ARCH.md) mục 3 dự kiến lúc đầu: mất cache thì có thể chạy lại một thao tác ghi, còn Postgres giữ khoá cùng độ bền với dữ liệu. Vì lớp này coi một lần chạy quá 120 giây là không rõ kết quả, `KAORI_REQUEST_TIMEOUT_S` tối đa 60.

Phản hồi khi trả lại chưa giữ header (ví dụ `Location`): chưa route nào đặt header đó.

### 9.1 Đặc tả OpenAPI và kiểu TypeScript (B4b)

Đặc tả sinh từ mã bằng utoipa, không viết tay. Giao diện sinh kiểu TypeScript từ đặc tả, nên đổi hình dạng một route thành lỗi biên dịch ở giao diện, không thành lỗi lúc chạy.

| Việc | Cách làm | Ghi chú |
|---|---|---|
| Mô tả một route | `#[utoipa::path(…)]` trên handler: phương thức, đường dẫn, tag, thân request, `responses((status = 201, body = Envelope<Kiểu>))` hoặc `Paged<Kiểu>`; route sau phiên thêm `security(("bearer" = []))` | Kiểu dữ liệu thêm `derive(utoipa::ToSchema)`; tham số truy vấn `derive(utoipa::IntoParams)`, kiểu enum trong tham số thì `#[param(inline, …)]`. **Cả đoạn `///` đầu tiên** của handler và của trường thành mô tả công khai: ghi chú nội bộ (mã quyết định, mã yêu cầu, chi tiết vận hành) viết bằng `//` |
| Đăng ký route | `OpenApiRouter::new().routes(routes!(handler))` (crate `utoipa-axum`) | `routes!` đòi `#[utoipa::path]`: route thiếu mô tả không biên dịch được. Một `routes!(a, b)` chỉ gộp các handler cùng đường dẫn. Ngoại lệ có chủ ý: hai route phục vụ đặc tả (`/api/v1/openapi.json`, `/api/v1/platform/openapi.json`) đăng ký thẳng |
| Phần chung | Không làm gì | Lỗi `default` kiểu `Problem` (RFC 7807) gắn cho mọi thao tác; header `Idempotency-Key` gắn đúng cho các route dưới lớp chống gửi trùng |
| Phục vụ | Bản công khai và bản đầy đủ, xem mục 9.2 | Đặc tả là hợp đồng, có cả route mà tiến trình chưa bật |
| Tệp đã commit | `docs/api-specs/kaori.openapi.json`, sinh bằng `kaori-server openapi --out <tệp>` | Kiểm thử `openapi.rs` đỏ khi tệp lệch mã, khi một `$ref` trỏ vào lược đồ chưa định nghĩa, hoặc khi hai crate có lược đồ trùng tên khác nội dung |
| Kiểu TypeScript | `frontend/lib/api/types/kaori.d.ts`, sinh bằng `npm run gen:api` | CI `openapi-codegen` đỏ khi kiểu lệch đặc tả |

**Kiểm hợp đồng.** Khai báo trong `#[utoipa::path]` vẫn có thể nói sai về handler: khai 200 mà trả 201, quên một trường, khai không null mà trả null. Vì thế bộ trợ giúp gọi API của kiểm thử tích hợp chuyển mọi request và phản hồi qua `kaori_http::contract`:

- Phản hồi phải đúng lược đồ và `Content-Type` đã khai cho mã trạng thái đó. Trường thừa cũng là lỗi: đó là trường giao diện không biết tới. Lỗi phải là `application/problem+json`.
- Request mà máy chủ đã nhận (2xx) phải đúng thân và tham số truy vấn đã khai.
- Route khai cần đăng nhập phải trả 401 khi không có token, route khai công khai thì không (kiểm thử chạy qua mọi thao tác của đặc tả).

Bộ kiểm nằm sau feature `contract` của `kaori-http`, chỉ bật ở `dev-dependencies`, nên không vào bản build production. Nó chưa kiểm `pattern` của chuỗi; enum không nhãn chỉ cần khớp ít nhất một nhánh.

Thử đột biến năm kiểu lệch (bỏ một trường khỏi đặc tả, sai mã trạng thái, sai kiểu thân, khai không null, bỏ khai tham số truy vấn) đều làm kiểm thử đỏ. Bộ kiểm còn bắt được kiểm thử gửi thân `{}` tới hai route không nhận thân, và một `$ref` chết do chính lần sửa của B4b.

### 9.2 Lớp biên của API (B4c)

Tham khảo cách repo `nha-nuoc` tách vùng công khai và vùng quản trị, và cách nó giới hạn tần suất; phần còn lại (đặc tả, phong bì, lỗi) Kaori đã chặt hơn.

| Việc | Cách làm | Ghi chú |
|---|---|---|
| Đường dẫn | Route nghiệp vụ nằm dưới `/api/v1` (`/api/v1/auth/*`, `/api/v1/org/*`, `/api/v1/platform/*`), đúng quy ước ở [API](API.md). `/health`, `/ready` ở gốc cho bộ điều phối; `/ready` trả kèm `commit` (biến `KAORI_GIT_SHA` lúc build) | Kiểm thử và đặc tả dùng đường dẫn đầy đủ |
| Đặc tả | `GET /api/v1/openapi.json` công khai: `/auth`, `/org`, hệ thống. `GET /api/v1/platform/openapi.json` là bản đầy đủ, chỉ cho nhân viên Kaori đã qua MFA. Tệp đầy đủ vẫn sinh vào repo cho kiểu TypeScript | Bản công khai bỏ cả lược đồ chỉ vùng quản trị dùng; kiểm thử canh không có `$ref` chết |
| Giới hạn tần suất | Ba nhóm, mỗi nhóm một xô cho mỗi địa chỉ, vượt thì 429 `AUTH.RATE_LIMITED` kèm `Retry-After` trước khi chạm cơ sở dữ liệu hay băm mật khẩu. **Đăng nhập** (người dùng, nhân viên), bước MFA, nhận lời mời, bật và xác nhận MFA: `KAORI_AUTH_RATE_PER_MIN` mỗi phút (mặc định 20). **Làm mới token**: gấp 10, để một văn phòng sau NAT không bị đẩy ra ngoài. **Đọc văn bản chính sách**: gấp 10 | Địa chỉ: phần tử thứ `KAORI_TRUSTED_PROXY_HOPS` tính từ cuối của MỌI dòng `X-Forwarded-For`; không có proxy tin cậy thì địa chỉ kết nối. IPv6 gom theo dải /64; IPv4 dạng mapped coi như IPv4. Không biết địa chỉ thì dồn vào một xô chung gấp 50 lần. Cửa sổ trượt 60 giây; bảng có trần 100.000 khoá, đầy thì địa chỉ mới vào xô tràn chung. Bộ đếm trong bộ nhớ từng tiến trình: chạy N bản thì ngưỡng gấp N, đặt lại khi triển khai; chuyển sang cổng `Cache` (Redis) trước khi chạy nhiều bản ở production |
| Số proxy tin cậy | `KAORI_TRUSTED_PROXY_HOPS` bắt buộc khai ở production: CloudFront rồi ALB là `2`; chỉ ALB là `1`; nhận thẳng từ Internet là `0` | Đặt nhỏ hơn số proxy thật: mọi người dùng mang địa chỉ của proxy, chung một xô, và kẻ gửi 20 request mỗi phút chặn được đăng nhập của cả vùng. Đặt lớn hơn: phần tử được chọn do máy khách tự điền, giả được địa chỉ. ALB chỉ nên nhận kết nối từ CloudFront (B7) |
| Thân request | `/auth/*` tối đa 64 KB (`HTTP.BODY_TOO_LARGE`); route nghiệp vụ dưới lớp chống gửi trùng tối đa 1 MiB | |
| Header bảo mật | Mọi phản hồi: `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'`, `X-Robots-Tag: noindex, nofollow` | HSTS đặt ở tầng biên, nơi kết thúc TLS |
| CORS | Chỉ bật khi `KAORI_CORS_ORIGINS` có danh sách origin; không nhận `*`, production không nhận `http://` | Mặc định giao diện gọi API cùng origin qua proxy |

Còn lại ở tầng biên khi triển khai (B7): chặn `/api/v1/platform/*` theo mạng nội bộ hoặc danh sách IP ở ALB; đăng nhập của nhân viên (`/api/v1/auth/platform/login`) nằm ngoài tiền tố đó nên cần quy tắc riêng; ALB chỉ nhận kết nối từ CloudFront; HSTS. `/health` và `/ready` công khai trả kèm `commit`.

Còn lỏng, để B6 quyết: trường `Option<T>` sinh kiểu TypeScript `field?: T | null` dù máy chủ luôn gửi trường đó; header phản hồi (`Idempotency-Replayed`, `Retry-After`) chưa khai trong đặc tả. Vùng quản trị đã tách khỏi đặc tả công khai ở B4c (mục 9.2).

Module mới (B5) dùng cùng bộ trợ giúp, nên có kiểm hợp đồng mà không phải viết thêm gì.

### 9.3 Hàng đợi sự kiện thay Kafka (B4d)

Product Owner yêu cầu phân tích Kafka và ZooKeeper đang làm gì rồi làm phần thay bằng Rust (quyết định R3 ở [REBUILD-RUST](REBUILD-RUST.md), D11).

**Kafka trong hệ cũ làm gì.** Chỉ là bộ kích hoạt việc nền, có phát tới nhiều nơi: "làm sạch xong" kích hoạt cả phân tích lẫn tổng hợp Gold. Chỉ 3 luồng có người nhận; 6 topic khác chỉ phát mà không ai nghe. Không chỗ nào dựa vào thứ tự trong partition, phát lại từ offset hay giữ sự kiện lâu. ZooKeeper chỉ phục vụ Kafka. Những thứ đó bảng hàng đợi trong Postgres làm được, ở quy mô hiện tại, không cần thêm một hệ phân tán.

| Việc | Cách làm | Ghi chú |
|---|---|---|
| Sự kiện có kiểu | Mỗi sự kiện là một kiểu Rust cài `Event`, có tên kèm phiên bản (`pipeline.silver_completed.v1`). Thân đi trong phong bì `{ event_id, kind, tenant_id, occurred_at, data }` | Đổi nghĩa thì ra `v2`; thêm trường thì giữ tên (nguyên tắc 8 của CLAUDE.md) |
| Phát tới nhiều nơi | `Subscriptions::on::<E>("loại_việc")` khai ai nhận; phát một sự kiện xếp một việc cho mỗi bên đăng ký. Bên nhận đăng ký handler bằng `Handlers::on_event::<E>` | Thay nhóm consumer của Kafka; mỗi bên nhận thử lại và lỗi riêng |
| Phát cùng giao dịch | `kaori_db::queue::publish_in(tx, …)` và `enqueue_in` xếp việc TRONG giao dịch đang ghi dữ liệu, qua hàm `kaori_enqueue` (migration 0158) | Ghi dữ liệu và sự kiện cùng commit hoặc cùng huỷ. Kafka cũ mất sự kiện khi bước phát lỗi sau khi đã ghi. Giao dịch tenant chỉ xếp việc cho pháp nhân đang làm việc (`QUEUE.TENANT_MISMATCH`) và không xếp được việc của nền tảng `platform.*` (`QUEUE.KIND_NOT_ALLOWED`). Cả hai là lỗi lớp `internal`: tenant và loại việc do mã Kaori đặt (K-12), bị chặn là lỗi lập trình hoặc dấu hiệu bị khai thác, nên phải báo động |
| Chống trùng | Mỗi bên nhận có khoá chống trùng theo `(tenant_id, loại việc, mã sự kiện)`. Mã sự kiện bắt buộc, do người phát đặt và giữ nguyên qua các lần thử lại (ví dụ `silver:<mã lần chạy>`) | Có hiệu lực khi việc còn sống: phát lại lúc việc đang chờ hoặc đang chạy không sinh việc thứ hai. Trùng với việc đã vào hàng đợi lỗi thì việc mới thay việc lỗi. Việc đã xong rời bảng, nên phát lại sau đó sinh việc mới: người nhận phải idempotent |
| Giao ít nhất một lần | Worker nhận việc kèm mã thuê; báo xong hay báo lỗi phải đúng mã thuê. Thời hạn thuê = thời gian tối đa của việc cộng một phần tư. Worker chỉ nhận loại việc nó có người xử lý | Worker đã hết hạn thuê không xoá được việc vừa giao cho worker khác (lỗi có sẵn ở bản trước, đã sửa). Việc hết hạn thuê được giao lại ngay; ở lần cuối thì vào hàng đợi lỗi (`JOB.LEASE_EXPIRED`). Khi triển khai cuốn chiếu, worker bản cũ không lấy và đốt lượt thử của loại việc chỉ bản mới biết làm. Việc phải idempotent (K-13) |
| Thử lại | Lùi dần `cơ sở · 2^(lần−1)`, tối đa 300 giây; hết lượt (mặc định 5, trần 20) thì vào hàng đợi lỗi và ghi log `job.dead` mức error. `NewJob::after(d)` hẹn giờ chạy | Lý do lưu trong hàng đợi lỗi chỉ gồm mã lỗi và `error_id`; nguyên nhân gốc (có thể chép nguyên dữ liệu khách, ví dụ lỗi giải mã) chỉ vào log, tra bằng `error_id` |
| Giới hạn | Nội dung việc tối đa 256 KiB, hẹn giờ tối đa 7 ngày, loại việc tối đa 100 ký tự, khoá chống trùng 1–300 ký tự. Sai thì `QUEUE.INVALID_JOB` (lớp `internal`) | Hàm `kaori_enqueue` chặn lại lần nữa (512 KiB, 7 ngày, trần 20 lần thử) khi mã gọi thẳng SQL |
| Quan sát | Một tác vụ riêng của worker ghi số việc chờ, hẹn giờ, đang chạy, lỗi và tuổi việc chờ lâu nhất vào log mỗi nhịp | Thay chỉ số độ trễ consumer của Kafka. Chạy riêng nên một việc dài không làm nhịp tim vắng mặt |
| Trang quản trị | `GET /api/v1/platform/queue`: số liệu và tối đa 200 việc lỗi (cũ nhất trước). `POST /api/v1/platform/queue/dead/{job}/requeue` giao lại với lượt thử mới; `DELETE /api/v1/platform/queue/dead/{job}` bỏ hẳn | Thay kafka-ui. Chỉ `SUPER_ADMIN`, vì hàng đợi chứa việc của mọi tenant. Không trả nội dung việc (có thể mang dữ liệu khách). Mỗi lần giao lại hay bỏ ghi kiểm toán (K-6) kèm tenant, loại việc và số lần thử, trong CÙNG giao dịch với thao tác, trên một kết nối. Trang đọc bảng hàng đợi Postgres; tiến trình `KAORI_QUEUE=memory` (chỉ để phát triển) không hiện ở đây |

Cổng `JobQueue` giữ nguyên, nên lên AWS có thể thay bằng SQS mà module không đổi. `publish_in` và `enqueue_in` là API riêng của bộ nối Postgres (outbox giao dịch): trước khi đổi `KAORI_QUEUE` sang SQS cần một bước chuyển từ bảng sang SQS.

Người xử lý dựng ngữ cảnh tenant từ cột `tenant_id` của việc, không tin trường nào trong nội dung. Chốt tenant của `kaori_enqueue` dựa vào biến phiên `app.enterprise_id`, cùng mức tin cậy với mọi chính sách RLS; khác ở hậu quả: nếu có lỗi tiêm SQL, việc kẻ tấn công xếp sẽ chạy dưới ngữ cảnh của tenant nạn nhân. Vì vậy giao dịch tenant không xếp được việc `platform.*`.

Còn nợ, làm trước khi module đầu tiên phát việc từ request của tenant:

| Việc | Vì sao |
|---|---|
| Hạn mức số việc sống theo tenant (`QUEUE.TENANT_QUOTA`) và chọn việc công bằng giữa các tenant | Hiện nhận việc theo thứ tự xếp toàn cục: một tenant xếp dồn thì việc của tenant khác chờ sau (VC-10) |
| Hạn lưu cho việc lỗi; phân trang danh sách việc lỗi | Trang chỉ hiện 200 việc cũ nhất; việc lỗi giữ vô thời hạn |
| Xoá tenant phải xoá cả `job_queue` | `tenant_id` là văn bản, không có khoá ngoại |
| Lỗi không thử lại được (nội dung sai hình dạng) đi thẳng vào hàng đợi lỗi | Hiện vẫn thử đủ số lần |

Chưa làm: service Python cũ còn mã phát và nhận Kafka (`kafka_producer.py`, `pipeline_consumer.py`, `gold/consumer.py`). Từ khi gỡ Kafka (D11) các luồng đó không chạy; phần thay là module dựng lại bằng Rust (B5 trở đi), không vá mã Python. ClickHouse, khi triển khai, dùng ClickHouse Keeper (C++) thay ZooKeeper.

## 10. Bộ dựng module (B5a)

Crate `kaori-module` cho module ba thứ: trait `Module`, sổ đăng ký `Registry`, và bộ kiểm thử `testkit`. `kaori-server` liệt kê module trong `src/modules.rs`; sổ ráp route, đặc tả, danh mục quyền và migration của chúng vào tiến trình.

| Việc | Cách làm | Ghi chú |
|---|---|---|
| Khai một module | `impl Module`: `name()`, `title()`, `permissions()` (danh sách `PermissionDoc`: quyền kèm tên hiển thị), `migrations()` (`sqlx::migrate!("./migrations")`), `api()` trả `ModuleRoutes` | `ModuleRoutes` chỉ có `.routes(routes!(..))`: không có `.route`, `.fallback`, `.nest`, nên route nào cũng nằm trong đặc tả và module không chiếm được fallback của `/api/v1` |
| Cách ly tenant | `ModuleState` chỉ có `Db` dạng `tenant_only` (không có kho quản trị: giao dịch quản trị và `PgQueue` đều trả lỗi) và bộ kiểm token. Không có `AuthService`, vì dịch vụ đó cầm quyền quản trị để đọc phiên và đổi pháp nhân | Bảo đảm bằng kiểu đối với đường xuyên tenant của nền. Module vẫn chạy SQL được trong giao dịch tenant, nên còn hai lớp canh: chính sách RLS đúng mẫu (`check_tables`) và quét mã nguồn (`check_source`) chặn tự đặt biến phạm vi của phiên |
| Quy ước | Sổ kiểm lúc khởi động, sai thì tiến trình không chạy (`modules.registry.invalid`), lệnh `openapi` cũng dừng: tên `[a-z][a-z0-9]{1,30}`, không trùng vùng đường dẫn hay tiền tố bảng của nền (`user`, `audit`, `job`…); đường dẫn bắt đầu bằng `/<tên>`; `operationId` bắt đầu bằng `<tên>_`; đúng một thẻ `<tên>`; mọi yêu cầu bảo mật là `bearer` (`security(())` bị từ chối); lược đồ bắt đầu bằng `<Tên>` (hoặc phong bì của nó: `Envelope_`, `Envelope_Vec_`, `Paged_`) và không trùng module khác (`OpenApi::merge` lặng lẽ bỏ lược đồ trùng tên); quyền dạng `<tên>.việc`, có vai và tên hiển thị; migration một chiều, đánh số `YYYYMMDDhhmmss` | Kiểm thử `the_module_registry_is_valid` canh ở CI |
| Migration | `kaori_db::migrator` ghép migration của nền (`0152`…) và của các module, xếp theo số hiệu. `kaori-server migrate` chạy bộ ghép | Trên cơ sở dữ liệu mới, nền chạy trước module. Trên cơ sở dữ liệu đang chạy, migration nền thêm sau sẽ chạy SAU migration module đã có, nên migration nền không được xoá hay đổi chữ ký hàm, bảng mà module dựa vào (`kaori_enterprise_scope`, `kaori_is_admin`, `enterprises`…) |
| Gỡ một module | Xoá dòng ở `all()` và thêm số hiệu migration của nó vào `RETIRED_MODULE_MIGRATIONS` | Thiếu bước thứ hai thì `migrate` dừng, nêu số hiệu và cách khai. Migration nền đã chạy mà mất khỏi mã luôn là lỗi. Bảng của module đã gỡ vẫn còn; dọn bằng migration của nền nếu cần |
| Dịch vụ hạ tầng (CR-012, D35) | Module khai kiểu dịch vụ cần trong `service_types()` và lấy bằng `state.service::<T>()`; được `None` khi dịch vụ không bật. `kaori-server` (`modules::services`) đọc cấu hình có kiểu (`kaori_core::Config`) và bí mật, dựng bộ nối, rồi gắn vào đúng tên module qua `Services::builder().insert("<tên>", bộ_nối)` | Builder chỉ nhận kiểu `ModuleService`: trait niêm phong ở `kaori-module`, cài cho bộ nối của từng cổng được phép (mỗi cổng một dòng, thêm cổng là thay đổi được rà ở PR). `Db`, `AdminGrant`, `AuthService`, kho bí mật và `Secret` không phải `ModuleService`, nên trao chúng cho module là **lỗi biên dịch** (K-18; có kiểm thử `compile_fail`). Dịch vụ gắn cho một module không khai kiểu đó, hay gắn trùng, làm tiến trình không chạy (`modules.services.invalid`); bật nguồn trả phí mà đọc khoá không được cũng vậy. Mỗi module chỉ thấy dịch vụ của mình. Dịch vụ đầu tiên: `WeatherSource` cho `rivals` |
| Chống gửi trùng, giới hạn thân | Sổ gắn lớp `Idempotency`, giới hạn thân 256 KiB và `Cache-Control: no-store` lên mọi route của module; đặc tả ghi header `Idempotency-Key` | Module không tự làm |
| Danh mục quyền | `GET /api/v1/org/permissions`: quyền của nền và của mọi module, kèm `granted` cho biết vai của người gọi ở pháp nhân đang làm việc có quyền đó không | Cho trang phân quyền và menu theo quyền (B6). Nhân viên Kaori nhận 403 `AUTH.WRONG_PORTAL` |

**Testkit** (`kaori_module::testkit`, feature `testkit`):

- `TestEnv::start` dựng schema thử, chạy migration nền, chụp trạng thái, rồi chạy migration module. Nó gieo hai khách ở hai workspace (khách A có thêm một pháp nhân con), tạo người dùng theo vai (một hay nhiều pháp nhân), ráp ứng dụng bằng đúng hàm `Registry::router` mà tiến trình dùng, và kiểm mọi request theo đặc tả.
- `check_tables` báo vi phạm khi:
  - bảng do module tạo không mang tiền tố `<tên>_`, thiếu `enterprise_id uuid NOT NULL`, hoặc chưa bật RLS;
  - thiếu chính sách cho phép áp mọi lệnh có biểu thức ĐÚNG NGUYÊN VĂN một trong hai mẫu cách ly, hoặc có chính sách cho phép nào (mọi lệnh, cả `USING` lẫn `WITH CHECK`) dùng biểu thức khác. Chính sách hạn chế thì tự do;
  - có view không `security_invoker`, materialized view, foreign table, hay hàm `SECURITY DEFINER` mới;
  - RLS, quyền, chính sách của bảng nền hay vai của tài khoản ứng dụng bị đổi.

  Kiểm thử của testkit có một fixture cho mỗi cách qua mặt đã thử được: `OR true`, cột có đuôi trùng tên, `FOR SELECT` luôn đúng, `WITH CHECK (true)`, view, materialized view, `SECURITY DEFINER`, xoá chính sách của bảng nền.
- `check_routes`: mọi thao tác trong đặc tả, gọi không token, phải ra 401; đường dẫn lạ trong vùng của module phải ra 404.
- `check_source` (`kaori_module::scan`, không cần feature `testkit`): lưới bắt lỗi vô ý ở CI, không phải ranh giới bảo mật. Quét Rust của module sau khi bỏ chú thích nhưng giữ chuỗi (câu SQL trong chuỗi vẫn bị quét, `"https://…"` không làm mất phần sau), chặn `set_config`, biến `app.*`, `TenantContext::`, `AdminGrant`, `PgQueue`, kho bí mật (`SecretStore`, `EnvSecrets`, `MemorySecrets`, `secrets::`), biến môi trường (`std::env`, `env::var`, `option_env!`), mạng (`reqwest`, `std::net`, `tokio::net`, `TcpStream`, `UdpSocket`), tệp và tiến trình (`std::fs`, `tokio::fs`, `process::Command`), nạp mã ngoài tầm quét (`#[path`, `include!`, `include_str!`, `include_bytes!`), kết nối tự mở (`::connect`, `PgPool`), tự dựng bộ nối (`OpenMeteo`, `from_config`), `use kaori_infra::*`, `search_path`. Quét SQL: `SECURITY DEFINER`, tắt RLS, đổi vai, tên đối tượng có schema đứng trước. Quét `Cargo.toml`: không crate gọi mạng, không đổi tên phụ thuộc (`package =`), không lấy từ git, đường dẫn chỉ tới `../../crates/kaori-*`, không build script, đích biên dịch (`[lib] path`…) không trỏ ra ngoài thư mục module; không có `build.rs`. Tên trong module kiểm bằng `kaori_core::validate::hidden` (ký tự điều khiển, đổi chiều chữ, không hiện ra), ghi chú bằng `validate::bidi_control`; module mẫu dùng sẵn. Module gọi ra ngoài qua cổng do nền dựng, không tự mở kết nối.
- `TestEnv::start_with(&reg, services)` ráp ứng dụng với dịch vụ cho sẵn (bộ nối trong bộ nhớ) và kiểm dịch vụ như tiến trình thật; `download` gọi route trả tệp và trả byte cùng header.

**Module mẫu `sample`** (`backend/modules/sample`): danh sách mục có tên, ghi chú, trạng thái, với `GET/POST /sample/items` và `GET/PATCH/DELETE /sample/items/{id}`; quyền `sample.read` (mọi vai) và `sample.write` (MANAGER, OPERATOR). Đây là khuôn mà `tools/new-module` (B5b) sẽ chép và đổi tên. Kiểm thử sinh sẵn của nó:

- cả ba lớp canh trên;
- CRUD trọn vòng, mỗi thao tác ghi một dòng nhật ký kiểm toán (K-6), lần sửa ghi tên trường chứ không ghi giá trị;
- VIEWER đọc được, không ghi được; không đăng nhập thì 401;
- khách khác không thấy và không chạm được mục (404 như không tồn tại; K-1);
- người có quyền ở hai pháp nhân chỉ làm việc trong pháp nhân đang chọn, với vai ở đó;
- tạo không có `Idempotency-Key` bị từ chối, gửi lại cùng khoá chỉ tạo một mục, cùng khoá khác nội dung bị từ chối (K-13);
- dữ liệu sai, ký tự điều khiển trả 422 có danh sách trường (K-14); PATCH rỗng trả 422 `VALIDATION.EMPTY_CHANGE`; `name`, `status` không nhận `null`; `note: null` xoá ghi chú;
- phân trang theo con trỏ, mới nhất trước; con trỏ hỏng trả 422.

`map_error` của `kaori-db` nay đổi 22021 (byte không hợp lệ như NUL) và 22P05 thành lỗi kiểm dữ liệu `DB.INVALID_TEXT`, không còn 500.

Chưa làm, để B5b và khi có module đầu tiên cần:

| Việc | Ghi chú |
|---|---|
| Việc nền của module (`JobQueue`, sự kiện) | Cần hàm dựng `TenantContext` cho worker từ cột `tenant_id` của việc (tra workspace của pháp nhân); thêm vào trait khi module đầu tiên có việc nền |
| Giới hạn tần suất theo tenant cho route module | Hiện chỉ route đăng nhập có (VC-10) |
| Kiểm câu SQL lúc biên dịch (`query_as!`, chế độ offline) | Khuôn hiện dùng `query_as` có tham số hoá, chưa kiểm cột và kiểu lúc biên dịch |
| Khoá lạc quan khi sửa | Mẫu đang để người ghi sau thắng; module cần thì thêm cột `version` |
| Module gọi module | Qua trait công khai của module kia; chưa có trường hợp nào |

`OrgState` (route `/org/*` của nền) vẫn cầm `AuthService` và `Db` có kho quản trị: đó là mã của nền, không phải khuôn cho module. `switch_enterprise` nay kiểm phiên thuộc đúng chủ thể, không tin cặp (người, phiên) mà người gọi đưa.

### 10.1 Lệnh sinh module (B5b)

```text
python tools/new_module.py <tên> [--entity <số ít>] [--plural <số nhiều>] [--title "<tên tiếng Việt>"] [--code <MÃ>] [--dry-run]
```

Trên Linux, macOS có lối tắt `tools/new-module`. Ví dụ `python tools/new_module.py crm --entity contact --title "Quản lý khách hàng"` sinh:

| Tệp | Nội dung |
|---|---|
| `backend/modules/crm/` | Crate `kaori-mod-crm`: bảng `crm_contacts`, route `/crm/contacts` và `/crm/contacts/{id}`, quyền `crm.read`, `crm.write`, lược đồ `CrmContact`, `CrmStatus`, mã lỗi `CRM.CONTACT_NOT_FOUND`, migration `<thời điểm UTC>_crm_contacts.sql`, kiểm thử `tests/crm.rs` |
| `backend/crates/kaori-server/` | Thêm `kaori-mod-crm` vào `Cargo.toml` và `Box::new(kaori_mod_crm::Crm)` vào sổ đăng ký |
| `docs/source/data/modules/CRM.json` | Khung tài liệu nghiệp vụ: hai yêu cầu, một quy tắc, vai; đúng khuôn mã mà kdocs kiểm |

Lệnh CHÉP chính module mẫu rồi đổi tên, không dùng khuôn riêng. Vì vậy module mới có đúng những gì module mẫu có và đã qua kiểm thử (mục 10), và khuôn không lệch khỏi mẫu được. Lệnh từ chối, không ghi gì, khi: tên sai quy ước của sổ đăng ký; tên dành cho nền (đọc thẳng từ `RESERVED` của `kaori-module`); module hay tài liệu đã có. Phần đầu `src/lib.rs` và mô tả `Cargo.toml` của module mẫu được thay nguyên văn; module mẫu đổi những câu đó thì kiểm thử của lệnh đỏ, nhắc sửa cả hai.

Sau khi sinh, lệnh in các bước tiếp theo:

1. chạy kiểm thử của module;
2. sinh lại đặc tả OpenAPI và kiểu TypeScript;
3. `kdocs sync`.

Rồi viết phần nghiệp vụ vào `routes.rs`, `repo.rs` và migration.

Kiểm thử:

- `tools/tests/test_new_module.py`: từ chối tên sai; không còn chữ nào của module mẫu; đăng ký đúng chỗ; khung tài liệu đúng khuôn mã; số hiệu migration trùng thì lùi một giây.
- Job `backend` của CI sinh thử module `gentest` rồi chạy tám kiểm thử sinh sẵn của nó trên Postgres, ở mỗi lần đổi backend hay lệnh sinh. Đó là phép đo tiêu chí N2 phần "dựng khung trong vài phút"; phần nghiệp vụ trong một ngày đo khi dựng module thật đầu tiên.
- Thử tay ngày 24/11/2026: sinh `crm` (entity `contact`), cả tám kiểm thử sinh sẵn qua, `kaori-server` nhận hai module, kdocs không báo lỗi dữ liệu nào ở khung tài liệu.

Khuôn trang frontend chưa có: giao diện hiện vẫn gọi hệ cũ. B6 nối giao diện với `kaori-server`, dựng trang của module mẫu rồi thêm trang đó vào lệnh sinh.

## 12. B6: đối chiếu yêu cầu và kế hoạch

Product Owner yêu cầu ngày 25/11/2026: trước khi làm giao diện, đối chiếu BRD và danh sách tính năng để phần nền và khuôn giao diện mới đủ chức năng. Chỗ nào chưa có tài liệu hay chưa giải được bài toán thì phân tích, lên kế hoạch, viết tài liệu, rà bảo mật xong mới code. Mục này là kết quả đối chiếu.

Nguồn đã đối chiếu: [BRD](BRD.md) và yêu cầu BR, NFR; [SRS](SRS.md), [SRS-CONSENT](SRS-CONSENT.md), [WEB](WEB.md); ba phân hệ IDENTITY, ORG, PLATFORM; [GAPS](GAPS.md); đặc tả OpenAPI của `kaori-server`; khuôn giao diện (31 màn cổng nền tảng, 80 màn cổng doanh nghiệp) và ghi chú màn hình của Product Owner.

### 12.1 Kết luận

1. Kịch bản N1 chạy được bằng API nhưng **chưa chạy được trên giao diện**. Nền Rust chưa có route đọc cho:
   - chi tiết workspace;
   - danh sách người dùng ở cổng nền tảng;
   - thư mục admin;
   - chi nhánh, phòng ban;
   - phiên;
   - nhật ký kiểm toán.

   Riêng route đặt lại mật khẩu và phát lại lời mời của nhân viên cần mã người dùng mà chưa có cách nào tra ra.
2. Ba phân hệ IDENTITY, ORG, PLATFORM vẫn mô tả hệ Java cũ (RS256, khoá tạm trả 423, bảng `workspace_keys`, `admin_sessions`) trong khi trường nguồn đã trỏ tệp Rust; trạng thái yêu cầu sai cả hai chiều. Sửa ở bước B6.1b.
3. Giao diện hiện có không dùng làm khung được:
   - token nằm trong `localStorage`;
   - gọi route không tồn tại;
   - kiểu vai thiếu `CSM`.

   B6 dựng khung mới theo khuôn.

### 12.2 Tính năng nền còn thiếu ở Rust

| Mã | Tính năng | Mức | API dự kiến | Bảo mật cần giữ |
|---|---|---|---|---|
| T-01 | Danh sách, chi tiết người dùng ở cổng nền tảng | P0 | `GET /platform/workspaces/{ws}/users`, `GET /platform/users/{user}` | D9 (`ensure_workspace`, kiểm thử `d9_*`); ghi kiểm toán việc nhân viên đọc dữ liệu khách (K-6); không ghi chuỗi tìm (email) vào log (K-5); không trả bí mật MFA |
| T-02 | Chi tiết, sửa, đình chỉ, đóng workspace | P0 | `GET`, `PATCH /platform/workspaces/{ws}` | Chỉ SUPER_ADMIN, ADMIN đổi trạng thái; phiên bị cắt ở request kế tiếp; đóng không xoá dữ liệu (K-2) |
| T-03 | Liệt kê chi nhánh, phòng ban | P0 | `GET /platform/enterprises/{ent}/branches`, `.../departments`; `GET /org/branches`, `/org/departments` | RLS phạm vi đã có; kiểm thử chéo tenant trả 404 (VC-01) |
| T-04 | Thư mục admin: danh sách, chi tiết, đổi vai, vô hiệu hoá | P0 | `GET /platform/admins`, `GET`, `PATCH /platform/admins/{admin}` | Chỉ SUPER_ADMIN; chặn tự hạ vai, chặn mất SUPER_ADMIN cuối cùng; thu hồi phiên ngay (VC-03) |
| T-05 | Xem, thu hồi phiên của mình; nhân viên thu hồi phiên người khác | P1 | `GET /auth/sessions`, `DELETE /auth/sessions/{id}`, `POST /auth/sessions/revoke-others`, `DELETE /platform/{admins,users}/{id}/sessions` | Lọc theo cả chủ thể lẫn phiên; mã phiên không đổi được thành token; chỉ qua dịch vụ xác thực (D8) |
| T-06 | Đổi vai người dùng | P0 | `PATCH /org/users/{user}/grants/{enterprise}`; `PATCH /platform/users/{user}/grants/{enterprise}` | Chặn hạ vai người quản lý cuối cùng; không tự nâng vai; token cũ thành `TOKEN_STALE`; kiểm toán ghi vai cũ, vai mới |
| T-07 | Vô hiệu hoá, kích hoạt lại tài khoản | P1 | `POST /org/users/{user}/disable`, `.../enable`; tương tự ở `/platform` | Người dùng nhiều pháp nhân: quản lý chỉ vô hiệu hoá khi có quyền ở mọi pháp nhân của người đó; thu hồi mọi phiên |
| T-08 | Chi tiết người dùng phía doanh nghiệp | P1 | `GET /org/users/{user}` | Chỉ hiện quyền trong phạm vi người gọi |
| T-09 | Tra cứu nhật ký kiểm toán | P1 | `GET /org/audit`, `GET /platform/audit`, `GET .../audit/{id}` | Tra cứu xuyên tenant tự ghi kiểm toán; che dữ liệu cá nhân trong `details` theo vai; bắt buộc khoảng thời gian có giới hạn (VC-10) |
| T-10 | Ghi kiểm toán lần bị từ chối quyền | P1 | Không thêm route | Gộp hay lấy mẫu để không bị lạm dụng làm đầy bảng (VC-10) |
| T-11 | Đổi mật khẩu khi đang đăng nhập | P1 | `POST /auth/password` | Nhóm giới hạn đăng nhập; kiểm mật khẩu cũ; thu hồi các phiên khác |
| T-12 | Hồ sơ của mình (tên, ngôn ngữ) | P2 | `PATCH /auth/me` | Không đổi email |
| T-13 | Quên mật khẩu tự phục vụ | P2 | `POST /auth/password/forgot` | Chỉ làm khi có kênh gửi thư; trước đó màn chỉ hướng dẫn liên hệ (D14) |
| T-14 | Bắt buộc bật MFA lần đầu; đặt lại MFA khi mất điện thoại | P0 | Cổng phiên chặn mọi route trừ bật MFA khi chưa bật; `POST /platform/users/{user}/mfa-reset` cần hai người duyệt | D14; đặt lại MFA rồi mật khẩu là chiếm trọn tài khoản: luật theo tài khoản và bảng `account_recovery` (12.6 C); D19: loại `full_reset` chỉ SUPER_ADMIN mở, người thứ hai duyệt, `password_origin='staff_reset'`; kiểm toán (VC-03) |
| T-15 | Menu theo quyền đủ dữ liệu | P0 | Thêm tên hiển thị và đường dẫn trang của module vào danh mục, hoặc `GET /org/modules` | Menu chỉ là tiện ích; backend vẫn kiểm quyền ở mọi route |
| T-16 | Lịch sử phiên bản chính sách | P1 | `GET /platform/policies` | Chỉ SUPER_ADMIN; phát hành cả hai văn bản trong một request |
| T-17 | Rút đồng ý, xuất bằng chứng đồng ý | P2 | `POST /auth/policies/withdraw`, `GET /org/users/{user}/policy-consents` | [SRS-CONSENT](SRS-CONSENT.md) mục 5; xuất bằng chứng là dữ liệu cá nhân, ghi kiểm toán |
| T-18 | Hiện token lời mời một lần trên giao diện | P0 | Không thêm route | Token đặt trong fragment (`/accept#token=…`), không trong query; trang nhận lời mời `Referrer-Policy: no-referrer`; không lưu vào bộ đệm |
| T-19 | Refresh token trong cookie, làm mới một luồng giữa các tab | P0 | `POST /auth/refresh` đọc cookie; `logout` xoá cookie | D15; chống CSRF; cookie mỗi cổng một đường dẫn |
| T-20 | Đình chỉ pháp nhân | P2 | `PATCH /platform/enterprises/{ent}` | Kiểm thử phiên bị cắt ngay |
| T-21 | Phiên nhân viên ngắn hơn | P1 | Cấu hình bỏ quên, tối đa riêng cho `platform_admin` | D16 |
| T-22 | Nhân viên chỉ mời và phát lại lời mời của người quản lý đầu tiên | P0 | Không thêm route; sửa `POST /api/v1/platform/workspaces/{ws}/invitations` và `POST /api/v1/platform/users/{user}/invitation` | D21. Kiểm "pháp nhân chưa có MANAGER đang hoạt động" trong cùng giao dịch, khoá dòng; vai phải là MANAGER; không trả token cho tài khoản đang chờ có vai khác; tài khoản đang hoạt động có sẵn chỉ được cấp quyền MANAGER khi pháp nhân chưa có người quản lý đang hoạt động, không phát token (D22); bước nhận lời mời do nhân viên tạo kiểm lại D21; mỗi pháp nhân chỉ một lời mời người quản lý đầu tiên đang mở. **Đã làm ở B6.3a** ([PLAN-B63](PLAN-B63.md) mục 3) |

### 12.3 Màn của khuôn ở B6

Ẩn hoặc gắn nhãn "chưa có":
- Platform Key (D12);
- Billing (5 màn, kể cả tab Billing của workspace);
- Subscription (`33`, `34`);
- Branding Editor, bước thương hiệu và bước chọn wedge của onboarding (D13, D17);
- bộ lọc gói, ngành (D17);
- Platform Health: chỉ giữ ô hàng đợi và `/ready`;
- dashboard doanh nghiệp: để trạng thái rỗng kèm hướng dẫn;
- `03-forgot-password`: chỉ để lời hướng dẫn liên hệ, cho tới khi có kênh thư.

Màn nền mà khuôn còn thiếu, phải bổ sung:
- đồng ý chính sách lần đầu và đồng ý lại;
- trang đọc chính sách công khai;
- phát hành chính sách (cổng nền tảng);
- hồ sơ cá nhân kèm bật MFA, đổi mật khẩu;
- bắt buộc bật MFA lần đầu (D14);
- màn hiện token lời mời một lần (cả hai cổng);
- trang hàng đợi việc lỗi.

### 12.4 Ma trận vai của nhân viên Kaori

| Việc | SUPER_ADMIN | ADMIN | SUPPORT | CSM |
|---|---|---|---|---|
| Xem workspace, pháp nhân, người dùng (T-01) | mọi workspace | workspace được gán | workspace được gán | workspace được gán |
| Tạo workspace, pháp nhân, chi nhánh, phòng ban | ✓ | ✓ | – | – |
| Đình chỉ workspace, pháp nhân (đảo ngược được; T-02, T-20) | ✓ | ✓ | – | – |
| Đóng hẳn workspace (xác nhận lại) | ✓ | – | – | – |
| Mời người quản lý đầu tiên, phát lại lời mời đó (D21) | ✓ | ✓ | – | ✓ |
| Đổi vai, vô hiệu hoá người dùng của khách (T-06, T-07) | ✓ | ✓ | – | – |
| Thu hồi phiên người dùng của khách (T-05) | ✓ | ✓ | ✓ | – |
| Đặt lại mật khẩu (D10, D14) | ✓ | ✓ | ✓ | – |
| Tạo yêu cầu khôi phục (đặt lại MFA; D19 thì chỉ SUPER_ADMIN mở) | ✓ | ✓ | ✓ | – |
| Duyệt yêu cầu khôi phục (người thứ hai) | ✓ | ✓ | – | – |
| Mời, đổi vai, vô hiệu hoá nhân viên; gán workspace (T-04: không tự hạ, không tự nâng vai) | ✓ | – | – | – |
| Phát hành chính sách, xem lịch sử (T-16) | ✓ | – | – | – |
| Hàng đợi việc nền | ✓ | – | – | – |
| Tra cứu kiểm toán (T-09) | mọi workspace | workspace được gán | workspace được gán | – |

Các dòng đã có route khớp với mã; dòng mời người quản lý đầu tiên khớp từ B6.3a (T-22). Bảng theo các quyết định D9, D10, D14, D19, D21; Product Owner duyệt ngày 25/11/2026. Menu cổng nền tảng dựng theo bảng này; backend vẫn kiểm vai ở mọi route.

### 12.5 Thứ tự làm

| Bước | Việc | Xong khi |
|---|---|---|
| B6.0 | Product Owner quyết khoá kích hoạt, onboarding, khôi phục, nơi giữ refresh token; sau rà bảo mật: origin riêng, mất cả hai yếu tố, hiện nhân viên cho khách, ai được mời | D12–D15, D18–D21. **Xong 25/11/2026** |
| B6.1a | Mục này; sửa [SRS-CONSENT](SRS-CONSENT.md) | `kdocs check` đạt. **Xong 25/11/2026** |
| B6.1b | Viết lại yêu cầu, quy tắc, màn hình của IDENTITY, ORG, PLATFORM theo Rust; bổ sung `messages.json` cho mọi mã lỗi của nền, có bản tiếng Anh; ERR-LOG đủ mã lỗi mà mã Rust trả | Agent rà nghiệp vụ không báo lệch ở ba phân hệ |
| B6.2 | Rà bảo mật thiết kế: phiên và cookie (T-05, T-19, T-21), khôi phục (T-14), quyền đọc của nhân viên (T-01, T-09); thêm ca kiểm thử vào [TEST-SEC](TEST-SEC.md) | Mục 12.6 và ca B6-SEC trong [TEST-SEC](TEST-SEC.md), được duyệt |
| B6.3 | API nhóm P0 ở backend: T-22, T-14, T-11, T-19, T-01, T-02, T-03, T-04, T-06, T-15; kế hoạch và chia PR ở [PLAN-B63](PLAN-B63.md) | Kiểm thử hợp đồng, D9, chéo tenant xanh; hai lượt rà soát đạt |
| B6.4 | Khung giao diện theo khuôn: hai cổng có kho phiên riêng; client sinh kiểu từ OpenAPI, một luồng làm mới, `Idempotency-Key`, dịch lỗi theo mã; component nền đủ bốn trạng thái ([WEB](WEB.md)) | Build đạt; không còn token trong `localStorage` |
| B6.5 | Màn dùng route có sẵn: đăng nhập hai cổng, MFA, nhận lời mời kèm đồng ý, đồng ý lại, đổi pháp nhân, mời và thu hồi người dùng, dựng cơ cấu ở cổng nền tảng, mời nhân viên, hàng đợi, trang module mẫu | Các bước N1 không cần route mới chạy được trên giao diện |
| B6.6 | Màn cần API của B6.3 | Kịch bản N1 bấm giờ trên giao diện dưới 1 giờ |
| B6.7 | Khuôn trang cho `tools/new-module` | CI sinh thử module có trang, build được |
| B6.8 | Nhóm P1: T-05, T-07, T-08, T-09, T-10, T-16, T-21; giới hạn tần suất theo người gọi (D25) | Trước khách production |
| B6.9 | Nhóm P2: T-12, T-13 (khi có kênh thư), T-17, T-20 | — |

### 12.6 Thiết kế bảo mật của B6

Viết ngày 25/11/2026, đã qua một lượt rà bảo mật độc lập (agent rà bất biến đối chiếu với mã xác thực). Lượt rà tìm ra bốn lỗi mức cao trong bản đầu; bản dưới đây đã sửa. Mỗi dòng có ca kiểm thử `B6-SEC-xx` trong [TEST-SEC](TEST-SEC.md).

**A. Origin, cookie và CSRF (D15, D18, T-19)**

| Việc | Thiết kế | Vì sao |
|---|---|---|
| Origin | Mỗi cổng một origin (D18) và một danh sách: `KAORI_WEB_ORIGINS_ENTERPRISE`, `KAORI_WEB_ORIGINS_PLATFORM`. Đăng nhập, xác nhận MFA, nhận lời mời, làm mới, đăng xuất của cổng nào chỉ nhận `Origin` của cổng đó. Thiếu `Origin` hoặc `Origin: null` thì từ chối. Không tự so `Origin` với `Host` (sau reverse proxy `Host` là nội bộ, còn `X-Forwarded-Host` thì giả được) | `Path` của cookie không phải ranh giới bảo mật: trình duyệt gắn cookie theo URL đích, không theo trang gửi |
| Route làm mới | `/api/v1/auth/refresh` cho người dùng doanh nghiệp, `/api/v1/auth/platform/refresh` (mới) cho nhân viên. Mỗi route kiểm `subject_kind` của phiên khớp với route, dù token đến từ cookie hay từ thân | Hiện `refresh` nhận cả hai loại chủ thể |
| Cookie | `__Host-kaori_rt` (doanh nghiệp), `__Host-kaori_prt` (nhân viên); `HttpOnly; Secure; SameSite=Strict; Path=/`. Máy chủ chỉ đọc cookie ở route làm mới và đăng xuất. Thấy hai cookie trùng tên thì từ chối. `Max-Age` theo hạn của lần xoay đó (hạn bỏ quên), không đặt cố định | `__Host-` cấm thuộc tính `Domain`, nên một subdomain khác không ghi đè được cookie (cookie tossing) |
| Thân phản hồi | Quyết định theo kênh vào, không theo header máy khách tự khai: token đến từ cookie thì phản hồi KHÔNG BAO GIỜ có refresh token trong thân; request có `Origin` thì bắt buộc chế độ cookie. Request có cả cookie lẫn `refresh_token` trong thân thì từ chối. Ở production chế độ trả token trong thân tắt hẳn (`KAORI_AUTH_BODY_TOKENS=false`); chỉ kiểm thử và công cụ bật | Header do máy khách khai thì XSS bỏ đi là nhận refresh token sống 30 ngày |
| CSRF | Mọi route đặt hay đọc cookie (đăng nhập, xác nhận MFA, nhận lời mời, làm mới, đăng xuất) đòi `X-Kaori-CSRF: 1` cộng `Origin` đúng cổng. Cộng thêm `SameSite=Strict`, và axum bắt `Content-Type: application/json` nên request khác origin phải qua preflight | Chống cả login CSRF |
| CORS | `allow_credentials(true)`; thêm `x-kaori-csrf` vào header được phép; `Vary: Origin` tower-http đã gửi sẵn. Lớp CORS không chặn máy chủ chạy request, chỉ chặn trình duyệt đọc phản hồi, nên kiểm `Origin` ở máy chủ là bắt buộc | |
| Điều kiện triển khai | Giao diện và API cùng site (cùng tên miền gốc, không nằm trên Public Suffix List như `*.vercel.app`); HTTPS ở mọi nơi trừ `localhost`. Cấu hình production thiếu origin hay dùng `http://` thì tiến trình không khởi động. Không đặt subdomain không tin cậy dưới tên miền gốc | Ngoài điều kiện này trình duyệt bỏ cookie và phiên mất khi tải lại trang |
| XSS vẫn là rủi ro | Cookie chỉ ngăn XSS lấy refresh token. Trong lúc XSS còn chạy trên trang, nó vẫn gọi được làm mới để lấy access token. Lớp chặn chính là CSP chặt và không chèn HTML thô (mục E) | Không nói quá về mức bảo vệ |
| Nhiều tab | Làm mới dưới khoá Web Locks. Backend đã có cửa sổ ân hạn 30 giây cho token vừa bị thay (mục 7). Ở chế độ cookie, nhánh ân hạn đổi thành: chỉ cấp access token mới, không xoay, không thu hồi dòng đang sống, không đặt lại cookie; rút cửa sổ còn 10 giây | Hai phản hồi về không theo thứ tự có thể để lại cookie chứa token đã bị thu hồi, làm phiên chết kèm cảnh báo giả. Cách mới cũng thu hẹp phần kẻ cầm token cũ nhận được |
| Đăng xuất | Thu hồi phiên và xoá đúng cookie theo loại chủ thể (`Max-Age=0`). Thu hồi phiên hiện tại qua `DELETE /auth/sessions/{id}` cũng xoá cookie | |

**B. Cổng bắt buộc MFA (D14, T-14)**

| Việc | Thiết kế |
|---|---|
| Chặn mặc định | Phiên chưa qua MFA bị chặn ở MỌI bộ trích danh tính (`Auth`, `PlatformAuth`, `ActiveSession`), trả 403 `AUTH.MFA_ENROLL_REQUIRED`. Chỉ một bộ trích riêng, gọi tên rõ (`MfaPendingSession`), mở được cho: `/auth/me`, `/auth/mfa/enroll`, `/auth/mfa/confirm`, `/auth/logout`, `/auth/policies/*`. `/auth/refresh` là route công khai và vẫn chạy: đó là cách duy nhất nhận token có `mfa=true` sau khi xác nhận |
| Thứ tự hai cổng | Đồng ý chính sách trước, MFA sau. Thiếu cả hai thì trả `POLICY.CONSENT_REQUIRED` trước: lưu bí mật TOTP là xử lý dữ liệu, cần đồng ý trước |
| Theo phiên | Xét cờ `mfa_verified` của từng phiên (đưa vào trạng thái phiên mà cổng phiên đọc mỗi request), không xét tài khoản đã bật MFA chưa. Khi xác nhận MFA, thu hồi các phiên khác chưa qua MFA. Lớp chống gửi trùng dùng cùng trạng thái phiên |
| Trần phiên chưa bật MFA | Bỏ quên 1 giờ, tối đa 24 giờ |
| Token cũ | Claim `mfa` mặc định `false` khi thiếu, và làm mới chép cờ từ dòng phiên, nên token cấp trước D14 bị chặn ngay. Không thêm claim mới nào có giá trị mặc định có lợi cho kẻ tấn công |

**C. Khôi phục tài khoản (D14, D19)**

| Việc | Thiết kế |
|---|---|
| Trạng thái ở bảng riêng | Bảng `account_recovery` là máy trạng thái (`requested`, `approved`, `rejected`, `expired`), loại `mfa_reset` hoặc `full_reset` (D19). Nhật ký kiểm toán chỉ là bằng chứng, không dùng làm trạng thái điều khiển |
| Xét theo tài khoản | Cột `users.password_origin` (`self` hoặc `staff_reset`). Không tạo hay duyệt được yêu cầu đặt lại MFA khi mật khẩu do nhân viên đặt mà người dùng chưa tự đổi. Tạo yêu cầu khôi phục thì thu hồi mọi token đặt lại mật khẩu đang mở; khi còn yêu cầu đang mở thì không phát token đặt lại mật khẩu (409 `PLATFORM.RECOVERY_CONFLICT`). Mọi bước khoá dòng `users` (`FOR UPDATE`). Hai đường cũ đã được chặn: đặt lại MFA rồi mới đặt lại mật khẩu (D10 từ chối vì tài khoản không còn MFA); đặt lại mật khẩu rồi mới đặt lại MFA, kể cả do nhân viên thứ ba (luật mới) |
| Hai người, xác thực lại | Người duyệt khác người tạo; tài khoản người duyệt đã có ít nhất 7 ngày và chưa từng được người tạo mời (D23); người duyệt được gán workspace đó. Cả hai bước đòi nhập mã TOTP mới, nên một phiên nhân viên bị chiếm không tự duyệt được. Yêu cầu hết hạn sau 24 giờ |
| D19 | Loại `full_reset` chỉ SUPER_ADMIN mở, kèm mã tham chiếu xác nhận của người quản lý bên khách; người thứ hai duyệt; đặt lại cả mật khẩu lẫn MFA; `password_origin='staff_reset'` buộc người dùng đổi mật khẩu ngay ở lần đăng nhập đầu |
| Ghi chép | Cách xác minh danh tính chọn từ danh sách cố định cộng mã tham chiếu; ghi chú tự do (có thể chứa số giấy tờ) để ở bảng riêng, chỉ SUPER_ADMIN đọc, không vào kiểm toán (K-5). Kiểm toán ghi theo từng pháp nhân của người dùng, để người quản lý bên khách thấy (D20) |
| Nhân viên Kaori mất MFA | SUPER_ADMIN duy nhất mất điện thoại thì không ai duyệt được trong ứng dụng: dùng quy trình khẩn cấp bằng lệnh của `kaori-server`, do người có quyền hạ tầng chạy, ghi kiểm toán. Viết cùng API ở B6.3 |

**D. Nhân viên đọc dữ liệu khách, kiểm toán (T-01, T-09, T-10)**

| Việc | Thiết kế |
|---|---|
| Ghi việc đọc | Mỗi request của nhân viên đọc dữ liệu khách ghi một dòng `platform.<đối tượng>_read` cho từng pháp nhân liên quan (khách thấy, D20). Xem chi tiết ghi `target_id`; danh sách ghi số dòng trả về |
| Không lộ dữ liệu cá nhân | Tìm theo email dùng POST có thân, không đặt trong query (log truy cập của ALB hay proxy ghi cả URL; K-5). `details` của mỗi action chỉ nhận các khoá trong danh sách cho phép, không có dữ liệu cá nhân, kiểm ngay lúc ghi kèm kiểm thử |
| Phạm vi đọc kiểm toán | `/org/audit` chỉ cho MANAGER có quyền ở cả pháp nhân. `/platform/audit`: ADMIN, SUPPORT chỉ thấy `workspace_id = ANY(workspace được gán)`, không bao giờ kèm dòng không có workspace. Hiện danh tính nhân viên cho khách theo D20 |
| Chống quét nặng | Bắt buộc khoảng thời gian, tối đa 31 ngày; mỗi trang tối đa 200 dòng; thêm chỉ mục `(workspace_id, occurred_at)` và `(actor_id, occurred_at)`; tra cứu xuyên tenant tự ghi một dòng kiểm toán |
| Lần bị từ chối | Bảng riêng `authz_denials` cho phép upsert, khoá gộp (người gọi, route mẫu `MatchedPath`, phút) kèm bộ đếm; định kỳ ghi tóm tắt vào kiểm toán (bảng kiểm toán chỉ ghi thêm, không cập nhật được). Tính cả các 404 của D9 (`WORKSPACE.NOT_FOUND`, `USER.NOT_FOUND`): đó là dấu vết dò workspace không được gán |
| Người dùng ngoài phạm vi | `GET /org/users/{user}` nối `user_enterprise_grants` với phạm vi pháp nhân; ngoài phạm vi trả 404 giống hệt không tồn tại (RLS của `users` chỉ lọc theo workspace). Cùng cách cho xuất bằng chứng đồng ý (T-17) |

**E. Các điểm khác**

| Việc | Thiết kế |
|---|---|
| Lời mời (D21, T-18) | Nhân viên chỉ mời người quản lý đầu tiên. Token đặt trong fragment (`/accept#token=…`); trang `/accept` không có script bên thứ ba, gọi `history.replaceState` ở module chạy đầu tiên (trước Sentry, analytics), lọc `hash` khỏi báo lỗi; không bao giờ tự POST hay kiểm token khi tải trang; render động để CSP có nonce |
| Giới hạn tần suất route đã đăng nhập | Làm ở B6.8 (D25), trừ TOTP xác thực lại tính vào bộ đếm khoá từ B6.3. Theo chủ thể cho: đọc ở `/platform`, `/org/audit`, khôi phục tài khoản, lời mời. Route xác thực mới: làm mới của nhân viên dùng nhóm `Refresh`, đổi mật khẩu dùng nhóm `SignIn` |
| Phiên nhân viên (D16) | Máy chủ bảo đảm "không có lần làm mới nào trong 30 phút" và trần 12 giờ. Giao diện cổng nền tảng ngừng làm mới khi người dùng không thao tác 30 phút, kể cả trang tự hỏi lại định kỳ |
| Trang giao diện | CSP chặt (`script-src 'self'` cộng nonce, không script nội tuyến), `frame-ancestors 'none'`; không `dangerouslySetInnerHTML` |
| Menu (T-15) | Chỉ là tiện ích; backend vẫn kiểm quyền ở mọi route |
| Thao tác ghi | Thao tác ghi mới ở `/org` (T-06, T-07) qua lớp chống gửi trùng (K-13). Khôi phục tài khoản ở `/platform` idempotent nhờ máy trạng thái, ghi rõ ngoại lệ |
| Rủi ro còn lại | `USER.EMAIL_UNAVAILABLE` cho người quản lý biết một email đã có tài khoản ở nơi khác (liệt kê người dùng): chấp nhận, kèm giới hạn tần suất lời mời. Đóng workspace thì email người dùng bị giữ mãi và chưa có đường xoá dữ liệu theo Nghị định 13: cần một quyết định riêng trước khách production |
| Đổi vai, thu hồi quyền | Trigger đã tăng phiên bản quyền khi đổi quyền, vai, trạng thái; bỏ gán workspace có hiệu lực ngay. Thêm kiểm thử cho các route mới (T-04, T-06, T-07) |
