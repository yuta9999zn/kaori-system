---
code: TEST-IMPL
title: "Cài đặt kiểm thử"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-IMPL.md
hash: sha256:b2bde28e8e49c5f1c90d2ef4509ef36e7aa1d92525f6cb25362ae8a2633905fc
---

# Cài đặt kiểm thử

## 1. Nơi đặt

| Loại | Nơi |
|---|---|
| Đơn vị | Cùng tệp với mã, hoặc `backend/crates/<crate>/tests/` |
| Bất biến | `backend/tests/invariants/`, mỗi bất biến một tệp mang mã |
| Tích hợp | `backend/crates/<crate>/tests/`, cần Postgres |
| Hợp đồng cổng | `backend/crates/kaori-infra/tests/` |
| API | `backend/crates/kaori-server/tests/` |
| Frontend | Kiểm kiểu và dựng trong CI; kiểm thử thành phần khi thêm |
| Công cụ tài liệu | `tools/docs/tests/` |

## 2. Lệnh

```text
cargo test --workspace                                   toàn bộ kiểm thử backend
cargo clippy --workspace --all-targets -- -D warnings    phân tích tĩnh
cargo fmt --all --check                                  định dạng
npx tsc --noEmit && npx next build                       frontend (chạy trong frontend/)
python -m unittest discover -s tools/docs/tests          công cụ tài liệu
python tools/docs/kdocs.py check                         bộ tài liệu khớp mã
```

## 3. CI

| Workflow | Chạy khi | Gồm |
|---|---|---|
| `backend` | `backend/` đổi | Định dạng, phân tích tĩnh, kiểm thử |
| `ci` | Mọi PR | Kiểm thử của hệ thống cũ, frontend, sinh lại đặc tả API |
| `migration-test` | Mọi PR | Chạy migration từ rỗng, so ảnh chụp schema |
| `arch-guards` | Mọi PR | Các cổng kiến trúc, trong đó G11 là bộ tài liệu |
| `gitleaks` | Mọi PR | Quét bí mật |

## 4. Đặt tên

Tên kiểm thử là một câu nói hành vi: `internal_error_never_leaks_its_cause`. Kiểm thử của một bất biến bắt đầu bằng mã: `k13_same_key_returns_first_result`.
