# backend/ — Kaori backend viết bằng Rust

Bản xây lại của backend (quyết định 22/11/2026). Kế hoạch: `REBUILD-RUST`; kiến trúc sẵn sàng cho cloud: `ARCH`; lỗi và log: `ERR-LOG` (đều trong bộ tài liệu, `docs/source/pages/architecture/`).

Hiện có lát S0, phần nền:

| Crate | Nội dung |
|---|---|
| `kaori-core` | `Config` (cấu hình có kiểu, vai `api`/`worker`/`all`), `Problem` (một kiểu lỗi duy nhất, RFC 7807, K-14), ghi log JSON có che thông tin nhạy cảm (K-5), mã UUIDv7 (K-21) |
| `kaori-infra` | Cổng hạ tầng và bộ nối chạy tại chỗ: `JobQueue` (bộ nhớ), `ObjectStore` (bộ nhớ, thư mục trên đĩa), `SecretStore` (bộ nhớ, biến môi trường); vòng chạy của vai `worker` có thử lại, hàng đợi lỗi và nhịp tim; bộ kiểm thử hợp đồng mà mọi bộ nối phải qua |
| `kaori-server` | Tiến trình axum: lớp cửa vào (request_id, trace_id, log truy cập, bắt panic, quá hạn), `GET /health`, `GET /ready` |

```text
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p kaori-server                 # máy lập trình: cả hai vai, cổng 8090
docker build -t kaori-server .            # một image cho mọi môi trường
```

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
| `KAORI_REQUEST_TIMEOUT_S` | số giây | `30` |

Cấu hình sai thì tiến trình dừng ngay và ghi `config.invalid` kèm tên biến và giá trị hợp lệ. Bộ nối `postgres`, `sqs`, `s3`, `aws` chưa có: chọn chúng thì tiến trình dừng với `adapter.not_available`.

## Quy tắc

- Handler trả `ApiResult<T>` và dùng `?`. Không tự ghi log lỗi, không tự dựng phản hồi lỗi: lớp cửa vào ghi mỗi lỗi đúng một lần, kèm `error_id` trùng với mã trả cho người gọi.
- Mã nghiệp vụ chỉ dùng các cổng của `kaori-infra`, không gọi thẳng dịch vụ của một nhà cung cấp.
- Thêm một bộ nối: cài trait của cổng, rồi gọi hàm tương ứng trong `kaori_infra::contract` từ kiểm thử của bộ nối.
- Việc lâu hơn vài giây đi qua `JobQueue`; người xử lý phải idempotent vì việc được giao ít nhất một lần.
