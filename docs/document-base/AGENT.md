# AGENT.md — bộ tài liệu Kaori (bản cho agent)

Thư mục này SINH TỰ ĐỘNG từ `docs/source/` bằng `python tools/docs/kdocs.py sync`. Không sửa ở đây.

## Đọc theo thứ tự

1. `manifest.json` — danh sách 166 tài liệu kèm mã, loại, phiên bản, trạng thái, đường dẫn.
2. `pages/HOME.md` — bản đồ bộ tài liệu.
3. `data/invariants.json` — 26 bất biến K không được phá.
4. Tài liệu theo việc đang làm; trích dẫn kèm mã và phiên bản, ví dụ `ADR-0013 v0.1.0`.

## Quy tắc

- Chỉ tài liệu `status: approved` là căn cứ viết mã (hiện có 0/166). `in_review` và `draft` còn có thể đổi.
- Muốn đổi nội dung: sửa ở `docs/source/`, rồi chạy `sync -m "<lý do>" --by "<tên>"`. Kết thúc phiên khi `check` báo khớp.
- Việc duyệt (`approve`) là của con người.
- `data/migrations.json`, `data/apis.json`, `data/knobs.json`, `data/versions.json` sinh từ code: tin chúng hơn mọi con số chép tay.
- `data/versions.json`: phiên bản của mọi ngôn ngữ, thư viện, ảnh container, GitHub Actions; trường `file` là nơi sửa khi cần nâng bản.
- Thuật ngữ tiếng Anh và nghĩa tiếng Việt: `data/glossary.json`.
