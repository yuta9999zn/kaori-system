# backend/ — Kaori backend viết bằng Rust

Bản xây lại của backend (quyết định 22/11/2026). Kế hoạch đầy đủ: `docs/source/pages/architecture/REBUILD-RUST.md`.

Hiện có lát S0, phần nền lỗi và log:

| Crate | Nội dung |
|---|---|
| `kaori-core` | `Problem` (một kiểu lỗi duy nhất, RFC 7807, K-14), ghi log JSON có che thông tin nhạy cảm (K-5), mã UUIDv7 (K-21) |
| `kaori-server` | Tiến trình axum: lớp cửa vào (request_id, trace_id, log truy cập, bắt panic, quá hạn), `GET /health` |

```text
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
KAORI_BIND=127.0.0.1:8090 cargo run -p kaori-server
```

Biến môi trường: `KAORI_BIND` (mặc định `0.0.0.0:8090`), `KAORI_ENV`, `KAORI_CELL`, `KAORI_LOG_LEVEL` (mặc định `info`), `KAORI_REQUEST_TIMEOUT_S` (mặc định 30).

Quy tắc cho handler: trả `ApiResult<T>`, dùng `?`. Không tự ghi log lỗi và không tự dựng phản hồi lỗi; lớp cửa vào ghi mỗi lỗi đúng một lần, kèm `error_id` trùng với mã trả cho người gọi.
