---
code: DOC-CONTROL
title: "Quy trình tài liệu: nguồn, phiên bản, duyệt, cập nhật"
doc_type: governance
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/governance/DOC-CONTROL.md
hash: sha256:eeaef79a05f74e8882c83be733bb2fdd79f2d7f34130b165d0bb272be10f457e
---

# Quy trình tài liệu: nguồn, phiên bản, duyệt, cập nhật

## 1. Nguyên tắc

1. **Một nguồn sự thật, hai bản đọc.** Nguồn nằm ở `docs/source/`. Từ đó công cụ `kdocs` sinh cùng lúc bản Markdown và JSON cho agent (`docs/document-base/`) và bản HTML cho người (`docs/site/`). Hai bản sinh ra không sửa tay.
2. **Dữ liệu đứng trước văn bản.** Bất biến, thuật ngữ, migration, API, knob là sổ dữ liệu có mã. Trang viết tay gọi sổ bằng macro, không chép lại.
3. **Số liệu về mã nguồn được đọc từ mã nguồn.** Sổ migration, API và knob do công cụ quét repo mỗi lần dựng. Tài liệu lệch code thì lệnh `check` báo ngay.
4. **Mã là khoá chính.** Thêm mới thì đánh số tiếp; sửa thì giữ nguyên mã; bỏ thì không dùng lại mã.
5. **Tham chiếu, không chép.** Nhắc tới tài liệu hay đối tượng khác bằng mã; công cụ biến mã thành liên kết và báo lỗi nếu đích không tồn tại.
6. **Mọi thay đổi để lại dấu vết.** Mỗi tài liệu có phiên bản, trạng thái duyệt và băm nội dung. Mỗi lần nguồn đổi là một bản ghi CHG trong nhật ký chỉ ghi thêm; xem [HISTORY](HISTORY.md).
7. **Tiếng Việt, giữ thuật ngữ tiếng Anh, có chú giải.** Thuật ngữ được định nghĩa một lần ở sổ thuật ngữ; bản HTML hiện nghĩa khi rê chuột.

## 2. Bố cục thư mục

```text
docs/
├── source/                       NGUỒN — chỉ sửa ở đây
│   ├── project.json              hồ sơ sản phẩm, thứ tự các phân hệ
│   ├── pages/**/*.md             tài liệu viết tay, có front-matter và macro
│   ├── templates/*.md            khuôn của sáu tài liệu sinh cho mỗi phân hệ: fdd, prd, srd, ent, api, tc
│   ├── data/modules/<MÃ>.json    dữ liệu nghiệp vụ của một phân hệ: yêu cầu, quy tắc, use case, màn hình
│   ├── data/*.json               sổ dùng chung: nguyên tắc, bên liên quan, RAID, yêu cầu mức BRD, CR, thông báo, ràng buộc
│   ├── data/glossary.json        sổ thuật ngữ: tiếng Anh đầy đủ + nghĩa tiếng Việt
│   ├── data/invariants.json      26 bất biến K
│   ├── doc_versions.json         phiên bản, trạng thái, băm, lịch sử của từng tài liệu (công cụ ghi)
│   └── history/changes.jsonl     nhật ký CHG, chỉ ghi thêm, có chuỗi băm (công cụ ghi)
├── document-base/                SINH RA — cho agent: AGENT.md, manifest.json, llms.txt, pages/, data/
└── site/                         SINH RA — cho người: index.html, một trang HTML mỗi tài liệu
tools/docs/kdocs.py               công cụ; chỉ cần Python 3.11, không cài thêm gì
```

Sổ sinh từ mã nguồn, không có tệp nguồn riêng:

| Sổ | Đọc từ | Trang |
|---|---|---|
| Migration | `infrastructure/postgres/migrations/*.sql` | [MIG](MIG.md) |
| API | `docs/api-specs/*.openapi.json` | [API](API.md) |
| Knob cấu hình | các lời gọi `os.getenv(...)` trong `services/` | [KNOB](KNOB.md) |

## 2a. Tài liệu sinh theo phân hệ

Mỗi phân hệ có một tệp dữ liệu `docs/source/data/modules/<MÃ>.json` (khuôn ở `_SCHEMA.md` cùng thư mục). Từ một tệp đó công cụ sinh sáu tài liệu: FDD (thiết kế chức năng), PRD (yêu cầu sản phẩm, use case kèm luồng), SRD (đặc tả màn hình), ENT (thực thể dữ liệu), API (endpoint), TC (ca kiểm thử sinh từ luồng).

Dữ liệu viết tay nên công cụ đối chiếu từng dẫn chiếu với repo. `sync` và `check` báo lỗi khi:

| Trường | Phải là |
|---|---|
| `source` của yêu cầu và quy tắc | Tệp có thật trong repo, hoặc một endpoint có trong đặc tả OpenAPI |
| `route` của màn hình, `screens` của use case | Trang có thật của frontend |
| `apis` của màn hình | Endpoint có trong OpenAPI (endpoint của service chưa xuất đặc tả thì không đối chiếu được) |
| `tables` | Bảng có trong ảnh chụp schema |
| `api_tags` | Nhóm có trong OpenAPI |
| `requirements` của use case | Mã yêu cầu có trong cùng phân hệ |

Nhờ vậy tài liệu nghiệp vụ không thể nói về thứ không tồn tại trong mã. Lần đối chiếu đầu tiên đã bắt được một trang có trên máy lập trình nhưng chưa từng được commit.

## 3. Một trang tài liệu

```text
---
code: ADR-0013                    mã, duy nhất, không đổi
title: "Multi-tenancy bằng RLS"   tiêu đề hiển thị
doc_type: adr                     loại tài liệu
section: 3                        lớp trên thanh bên (0 tới 9)
parent: ADR                       tuỳ chọn: nằm dưới tài liệu nào
order: 20                         tuỳ chọn: thứ tự trong lớp
---
Nội dung Markdown. Không viết lại tiêu đề ở đầu trang.
```

Cách viết trong trang:

| Muốn | Viết |
|---|---|
| Liên kết tới tài liệu khác | `[DOC-CONTROL](DOC-CONTROL.md)` hoặc `[DOC-CONTROL∣chữ hiển thị](DOC-CONTROL∣chữ hiển thị.md)` (dấu ngăn là gạch đứng) |
| Nhắc một bất biến, ADR, migration, thay đổi | Viết thẳng mã: `K-13`, `ADR-0013`, `MIG-151`, `CHG-0001` tự thành liên kết |
| Chèn bảng dữ liệu | Một dòng riêng dạng macro, xem mục 4 |
| Sơ đồ | Khối mã `mermaid` |
| Khung ghi chú | `:::note Tiêu đề` … `:::` (các loại: note, info, warning, tip) |

## 4. Macro

Mỗi macro viết trên một dòng riêng, dạng hai ngoặc nhọn mở, `macro:tên`, hai ngoặc nhọn đóng.

| Macro | Chèn |
|---|---|
| `doc-index` | Danh sách mọi tài liệu theo lớp |
| `children` | Các tài liệu con của trang hiện tại |
| `invariants` | Bảng 26 bất biến K |
| `glossary` | Bảng thuật ngữ theo nhóm |
| `migrations` | Sổ migration |
| `api-summary`, `api service=ORCH` | Tổng hợp API; danh sách endpoint của một service |
| `knobs` hoặc `knobs prefix=KAORI_CHURN` | Sổ knob cấu hình |
| `history` | Nhật ký thay đổi |
| `stats` | Số đếm tổng quát |

## 5. Thuật ngữ và chú giải

Sổ thuật ngữ là tệp `docs/source/data/glossary.json`. Mỗi mục:

```json
{"term": "RLS", "en": "Row-Level Security",
 "vi": "Cơ chế của Postgres lọc từng dòng theo quy tắc…",
 "category": "Dữ liệu", "aliases": ["row-level security"], "ci": false}
```

- `term`: đúng chữ xuất hiện trong tài liệu. `en`: tên tiếng Anh đầy đủ. `vi`: nghĩa, viết cho người không chuyên.
- `ci: true` dành cho từ thường (tenant, pipeline): khớp cả khi viết hoa chữ đầu câu.
- Bản HTML tự gạch chấm dưới mọi chỗ thuật ngữ xuất hiện trong văn bản (trừ mã, liên kết và tiêu đề) và hiện khung chú giải khi rê chuột hoặc khi chọn bằng phím Tab.
- Thêm thuật ngữ mới: thêm một mục vào tệp, rồi chạy `sync`. Không cần sửa trang nào.

## 6. Phiên bản và trạng thái

Mỗi tài liệu mang phiên bản `MAJOR.MINOR.PATCH`.

| Thay đổi | Tăng | Trạng thái sau khi tăng |
|---|---|---|
| Đổi nghĩa: thêm bớt yêu cầu, đổi hợp đồng phá vỡ tương thích, đổi một nguyên tắc | MAJOR | Về Đang duyệt |
| Bổ sung không phá vỡ | MINOR (mặc định của `sync`) | Về Đang duyệt |
| Biên tập: chính tả, diễn đạt, liên kết | PATCH | Giữ nguyên |

Tài liệu mới bắt đầu ở 0.1.0, trạng thái Đang duyệt. Lần duyệt đầu đưa tài liệu lên 1.0.0.

```mermaid
stateDiagram-v2
    [*] --> in_review: Tạo mới, chạy sync
    in_review --> approved: Người duyệt chạy approve
    approved --> in_review: Tăng MAJOR hoặc MINOR
    approved --> superseded: Có tài liệu thay thế
```

**Băm nội dung.** Công cụ lưu băm của nội dung tài liệu sau khi mở macro. Vì vậy thêm một tệp migration làm đổi băm của [MIG](MIG.md) dù không ai mở trang đó; `check` báo đúng tài liệu bị ảnh hưởng.

Agent chỉ dùng tài liệu **Đã duyệt** làm căn cứ viết mã. Việc duyệt là của con người.

## 7. Cách thực hiện một thay đổi

```mermaid
flowchart LR
    A["Sửa ở docs/source hoặc sửa mã"] --> B["kdocs sync"]
    B --> C{"Tham chiếu và nhật ký hợp lệ?"}
    C -- "Không: không ghi gì" --> A
    C -- "Có" --> D["Tăng phiên bản tài liệu bị ảnh hưởng"]
    D --> E["Ghi bản ghi CHG"]
    E --> F["Dựng lại Markdown và HTML"]
    F --> G["Người duyệt xem HTML, chạy approve"]
```

```text
python tools/docs/kdocs.py sync -m "<lý do>" --by "<tên>" [--level patch|minor|major] [--dry-run]
python tools/docs/kdocs.py check       phải ĐẠT trước khi mở PR; CI chạy lệnh này
python tools/docs/kdocs.py status      phiên bản và trạng thái từng tài liệu
python tools/docs/kdocs.py history     nhật ký thay đổi
python tools/docs/kdocs.py approve <MÃ|--all> --by "<tên>"
python tools/docs/kdocs.py serve       xem bản HTML ở http://localhost:8771/site/index.html
```

Khi nào phải chạy `sync`:

- sửa bất kỳ tệp nào dưới `docs/source/`;
- thêm migration, thêm hoặc đổi endpoint (sau khi sinh lại OpenAPI), thêm knob cấu hình.

## 8. Chuyển tài liệu cũ vào bộ này

```text
python tools/docs/kdocs.py import docs/HOWTO.md --code HOWTO --type guide --section 7
python tools/docs/kdocs.py import-dir docs/runbooks --prefix RB --type runbook --section 7 --parent RUNBOOKS
```

Lệnh chuyển tệp vào `docs/source/pages/<loại>/`, lấy tiêu đề từ dòng tiêu đề đầu tiên, thêm front-matter và ghi lại đường dẫn cũ ở trường `origin`. Nội dung giữ nguyên; việc biên tập lại theo khuôn làm ở bước sau, mỗi lần một lớp tài liệu.
