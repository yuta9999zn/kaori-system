# backend/ — Kaori backend viết bằng Rust

Bản xây lại của backend (quyết định 22/11/2026). Kế hoạch: `REBUILD-RUST`; kiến trúc sẵn sàng cho cloud: `ARCH`; lỗi và log: `ERR-LOG` (đều trong bộ tài liệu, `docs/source/pages/architecture/`).

Hiện có lát S0 và nền dựng module tới bước B2 (trang `BASE`):

| Crate | Nội dung |
|---|---|
| `kaori-core` | `Config` (cấu hình có kiểu, vai `api`/`worker`/`all`), `Problem` (một kiểu lỗi duy nhất, RFC 7807, K-14), ghi log JSON có che thông tin nhạy cảm (K-5), mã UUIDv7 (K-21) |
| `kaori-db` | Lớp truy cập dữ liệu duy nhất (`TenantContext` mang workspace và **phạm vi pháp nhân**; bảng mới lọc theo `app.enterprise_scope`), bộ chạy migration `MIGRATOR`, hàng đợi `PgQueue`. `Db::tenant(ctx)` mở giao dịch có ngữ cảnh tenant để RLS lọc (K-1, K-12); `Db::admin(lý do)` mở giao dịch xuyên tenant, tự ghim biến tenant về UUID nil; `map_error` đổi lỗi Postgres sang `Problem` |
| `kaori-infra` | Cổng hạ tầng và bộ nối chạy tại chỗ: `JobQueue` (bộ nhớ), `ObjectStore` (bộ nhớ, thư mục trên đĩa), `SecretStore` (bộ nhớ, biến môi trường); vòng chạy của vai `worker` có thử lại, hàng đợi lỗi và nhịp tim; bộ kiểm thử hợp đồng mà mọi bộ nối phải qua |
| `kaori-http` | Lớp HTTP dùng chung cho mọi module: lớp cửa vào (request_id, trace_id, log truy cập, bắt panic, quá hạn), `ApiResult`, `ApiJson` |
| `kaori-auth` | Đăng nhập (argon2id), JWT EdDSA, refresh xoay vòng có phát hiện dùng lại, đăng xuất, MFA TOTP, đổi pháp nhân, đồng ý chính sách (SRS-CONSENT); bộ trích `Auth`, `PlatformAuth`, `ActiveSession`, `AnySession`; quyền khai báo bằng hằng `Permission` |
| `kaori-admin` | Quản trị nền tảng `/platform/*` (workspace, pháp nhân, chi nhánh, phòng ban, mời người dùng và nhân viên, gán nhân viên vào workspace, đặt lại mật khẩu, phát hành chính sách) và quản trị tổ chức `/org/*` (mời, danh sách, thu hồi quyền) |
| `kaori-module` | Bộ dựng module (BASE mục 10): trait `Module`, sổ đăng ký `Registry` (kiểm quy ước, ghép route, đặc tả, quyền, migration), `ModuleState` không có `AdminGrant`; feature `testkit` cho kiểm thử của module |
| `modules/sample` | Module mẫu `kaori-mod-sample`: `/sample/items` CRUD, khuôn cho `tools/new-module` |

**Thêm một module nghiệp vụ:** `python tools/new_module.py <tên> --entity <số ít> --title "<tên tiếng Việt>"` (chạy ở gốc repo). Lệnh chép module mẫu, đổi tên, đăng ký vào `kaori-server` và sinh khung tài liệu; quy ước và các bước tiếp theo ở BASE mục 10.

| `kaori-server` | Tiến trình: chọn bộ nối, ghép router, sổ đăng ký module (`src/modules.rs`), `GET /api/v1/org/permissions`, `GET /health`, `GET /ready`; dưới `/api/v1`: `GET /openapi.json` (công khai), `GET /platform/openapi.json` (nhân viên Kaori), route `/auth/*`, `/platform/*`, `/org/*`; lệnh `migrate`, `gen-secrets`, `bootstrap-admin`, `openapi` |

```text
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p kaori-server                 # máy lập trình: cả hai vai, cổng 8090
docker build -t kaori-server .            # một image cho mọi môi trường
kaori-server migrate                      # chạy migration còn thiếu rồi thoát (tài khoản chủ)
kaori-server gen-secrets                  # in hai bí mật của xác thực dạng biến môi trường (máy lập trình)
kaori-server openapi --out ../docs/api-specs/kaori.openapi.json  # sinh lại đặc tả OpenAPI (UTF-8); rồi `npm run gen:api` trong frontend/
kaori-server bootstrap-admin <email> <tên> [--token-file <tệp>] # tạo SUPER_ADMIN đầu tiên; token in ra terminal hoặc ghi vào tệp (không bao giờ vào log)
```

Chạy cả stack Rust ở máy lập trình (Postgres, `kaori-server` hai vai, giao diện): `docker compose -f docker-compose.kaori.yml up -d --build` ở gốc repo, rồi `docker compose -f docker-compose.kaori.yml run --rm kaori-cli bootstrap-admin <email> "<tên>"`. Chi tiết: trang `BASE` mục 11.

Đưa một doanh nghiệp vào dùng (kịch bản N1): trang `BASE` mục 8.

Xác thực bật khi có cơ sở dữ liệu (`KAORI_QUEUE=postgres`) và tiến trình phục vụ HTTP (vai `api` hoặc `all`). Nó cần hai bí mật: `auth/jwt_signing_key` (khoá Ed25519 PKCS#8, base64) và `auth/mfa_key` (32 byte, base64). Có cơ sở dữ liệu mà thiếu bí mật thì tiến trình dừng với `auth.init.failed`. Ở máy lập trình: `eval "$(kaori-server gen-secrets | sed 's/^/export /')"`.

Migration nằm ở `migrations/`, nhúng vào chương trình lúc biên dịch. Mỗi lần triển khai chạy `kaori-server migrate` một lần trước khi bản mới nhận request; nó đọc bí mật `db/migrate_url` (tài khoản có quyền DDL). Tiến trình chạy thường đọc `db/url` (tài khoản `kaori_app`, không vượt RLS) và `db/admin_url` (tài khoản thuộc vai `kaori_admin`, chỉ dùng cho giao dịch xuyên tenant và hàng đợi; migration 0155). Migration 0152 tạo `kaori_app` dạng không đăng nhập được nếu chưa có; đặt mật khẩu ngoài migration: `ALTER ROLE kaori_app LOGIN PASSWORD '...'`. Migration 0155 tạo vai `kaori_admin` (không đăng nhập được); tài khoản đăng nhập cho kho quản trị tạo ngoài migration: `CREATE ROLE kaori_admin_app LOGIN PASSWORD '...' NOSUPERUSER NOBYPASSRLS IN ROLE kaori_admin`.

Kiểm thử của `kaori-db` chạy trên Postgres thật (RLS và kết nối dùng lại không kiểm được bằng đối tượng giả). Cần hai tài khoản: tài khoản chủ để dựng bảng thử, và tài khoản ứng dụng không vượt được RLS:

```text
docker run -d --name kaori-db-test -p 127.0.0.1:55432:5432   -e POSTGRES_USER=owner -e POSTGRES_PASSWORD=<mật khẩu> -e POSTGRES_DB=kaori_test pgvector/pgvector:pg15
docker exec kaori-db-test psql -U owner -d kaori_test   -c "CREATE ROLE kaori_app LOGIN PASSWORD '<mật khẩu khác>' NOSUPERUSER NOBYPASSRLS;"
export KAORI_TEST_DATABASE_URL=postgresql://owner:<mật khẩu>@127.0.0.1:55432/kaori_test
docker exec kaori-db-test psql -U owner -d kaori_test   -c "CREATE ROLE kaori_admin NOLOGIN NOBYPASSRLS; GRANT kaori_app TO kaori_admin; CREATE ROLE kaori_admin_app LOGIN PASSWORD '<mật khẩu thứ ba>' NOBYPASSRLS IN ROLE kaori_admin;"
export KAORI_TEST_APP_DATABASE_URL=postgresql://kaori_app:<mật khẩu khác>@127.0.0.1:55432/kaori_test
export KAORI_TEST_ADMIN_DATABASE_URL=postgresql://kaori_admin_app:<mật khẩu thứ ba>@127.0.0.1:55432/kaori_test
cargo test --workspace -- --include-ignored
```

Kiểm thử cần Postgres mang `#[ignore]`: `cargo test` thường báo chúng là "bỏ qua". Chạy với `--include-ignored` mà thiếu ba biến thì chúng hỏng. CI luôn chạy với `--include-ignored`.

## Cấu hình

| Biến | Giá trị | Mặc định |
|---|---|---|
| `KAORI_ENV` | `local`, `staging`, `production` | `local` |
| `KAORI_ROLE` | `api`, `worker`, `all` | `all` |
| `KAORI_CELL` | tên cụm triển khai, có ở mọi dòng log | `local` |
| `KAORI_BIND` | địa chỉ lắng nghe | `0.0.0.0:8090` |
| `KAORI_QUEUE` | `memory` (chỉ khi `KAORI_ROLE=all`), `postgres`, `sqs` | `memory` |
| `KAORI_OBJECT_STORE` | `fs`, `s3` | `fs` |
| `KAORI_OBJECT_ROOT` | thư mục gốc khi `fs` | `./.data/objects` |
| `KAORI_SECRETS` | `env` (cấm ở production, K-18), `aws` | `env` |
| `KAORI_LOG_LEVEL` | `error`, `warn`, `info`, `debug`, `trace` | `info` |
| `KAORI_REQUEST_TIMEOUT_S` | số giây, 1–60 (lớp chống gửi trùng coi lần chạy quá 120 giây là không rõ kết quả); từ 25 khi bật `KAORI_WEATHER` (lời gọi nguồn thời tiết mất tới 20 giây) | `30` |
| `KAORI_DB_MAX_CONNECTIONS` | 1–500 | `10` |
| `KAORI_AUTH_ACCESS_TTL_S` | thời hạn access token, 60–3600 giây | `900` |
| `KAORI_AUTH_SESSION_MAX_H` | độ dài tối đa của một phiên dù vẫn đang dùng, 1–2160 giờ | `720` |
| `KAORI_TRUSTED_PROXY_HOPS` | số proxy tin cậy trước tiến trình: CloudFront + ALB là `2`, chỉ ALB là `1`, nhận thẳng từ Internet là `0`. **Bắt buộc khai ở production.** Đặt sai làm giới hạn tần suất chặn nhầm cả vùng (nhỏ hơn) hoặc bị giả địa chỉ (lớn hơn) | `0` |
| `KAORI_AUTH_RATE_PER_MIN` | request mỗi phút cho một địa chỉ ở đăng nhập, MFA, nhận lời mời (1–1000); làm mới token và đọc văn bản chính sách gấp 10 | `20` |
| `KAORI_WEATHER` | nguồn thời tiết của module `rivals`: `off`, `open-meteo` (gói trả phí, cần bí mật `weather/open_meteo_api_key`) | `off` |
| `KAORI_WEATHER_NONCOMMERCIAL` | `true` dùng API miễn phí của Open-Meteo, không đọc khoá; chỉ cho mục đích phi thương mại, cấm ở production | `false` |
| `KAORI_OPEN_METEO_FORECAST_URL`, `KAORI_OPEN_METEO_ARCHIVE_URL`, `KAORI_OPEN_METEO_GEOCODING_URL` | địa chỉ API (gói trả phí dùng địa chỉ `customer-…`); chỉ `https://`, trừ `http://` ở máy lập trình | địa chỉ công khai của Open-Meteo |
| `KAORI_CORS_ORIGINS` | origin được gọi API từ trình duyệt, cách nhau bằng dấu phẩy; rỗng là tắt CORS | (rỗng) |

Cấu hình sai thì tiến trình dừng ngay và ghi `config.invalid` kèm tên biến và giá trị hợp lệ. Bộ nối `postgres`, `sqs`, `s3`, `aws` chưa có: chọn chúng thì tiến trình dừng với `adapter.not_available`.

## Quy tắc

- Handler lấy danh tính bằng bộ trích của `kaori-auth` (`Auth` cho người dùng doanh nghiệp, `PlatformAuth` cho nhân viên Kaori) và mở giao dịch bằng `db.tenant(auth.tenant())`. Kiểm quyền bằng `auth.require(&QUYỀN)?`, với `QUYỀN` là hằng `Permission` của module.
- RLS kiểm phạm vi pháp nhân, không kiểm vai: ghi vào pháp nhân khác pháp nhân đang làm việc thì gọi `auth.require_in` trước.
- Tham số đường dẫn, truy vấn và thân request dùng `ApiPath`, `ApiQuery`, `ApiJson` để lỗi luôn là RFC 7807.
- Handler trả `ApiResult<Data>`: `data(x)`, `created(x)`, hoặc `Page::new(...)?.into_data()` cho danh sách (phong bì `{ data, meta }`, phân trang theo con trỏ). Phản hồi chứa bí mật thêm `.no_replay()`. Nhật ký: `auth.audit("miền.việc", Outcome::Success)`. Chi tiết: trang `BASE` mục 9.
- Router nghiệp vụ gắn `kaori_auth::idempotency::layer`: POST phải có `Idempotency-Key` (K-13).
- Mỗi handler có `#[utoipa::path]` và được đăng ký bằng `OpenApiRouter::routes(routes!(…))`. Đổi route thì sinh lại `docs/api-specs/kaori.openapi.json` và kiểu TypeScript (lệnh ở trên); kiểm thử `openapi.rs` và CI báo khi quên. Kiểm thử tích hợp so mọi request và phản hồi với đặc tả (`kaori_http::contract`, feature `contract` ở dev-dependencies). Ghi chú nội bộ trên handler và trường viết bằng `//`: `///` lên đặc tả công khai. Chi tiết: trang `BASE` mục 9.1.
- Handler trả `ApiResult<T>` và dùng `?`. Không tự ghi log lỗi, không tự dựng phản hồi lỗi: lớp cửa vào ghi mỗi lỗi đúng một lần, kèm `error_id` trùng với mã trả cho người gọi.
- Mã nghiệp vụ chỉ dùng các cổng của `kaori-infra`, không gọi thẳng dịch vụ của một nhà cung cấp.
- Mã nghiệp vụ chạm cơ sở dữ liệu chỉ qua `TenantTx` hoặc `AdminTx` của `kaori-db`, không tự đặt biến phiên. `TenantContext` dựng từ token đã kiểm hoặc từ bản ghi của việc nền, không từ dữ liệu client gửi.
- Thêm một bộ nối: cài trait của cổng, rồi gọi hàm tương ứng trong `kaori_infra::contract` từ kiểm thử của bộ nối.
- Việc lâu hơn vài giây đi qua `JobQueue`; người xử lý phải idempotent vì việc được giao ít nhất một lần.
