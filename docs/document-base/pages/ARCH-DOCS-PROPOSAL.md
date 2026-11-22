---
code: ARCH-DOCS-PROPOSAL
title: "Đề xuất: hệ thống tài liệu một nguồn hai bản và cấu hình cho AI"
doc_type: proposal
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/governance/ARCH-DOCS-PROPOSAL.md
hash: sha256:b320cc3802c878879157857003bf0cbf5a8301b0497157f5253fde0b5440e850
---

# Đề xuất: hệ thống tài liệu một nguồn hai bản và cấu hình cho AI

> Đề xuất ngày 22/11/2026. Năm quyết định ở mục 7 đã được chốt cùng ngày; đợt 1 của lộ trình (công cụ và khung site) đã làm. Việc xây lại bằng Rust tách thành tài liệu riêng: [REBUILD-RUST](REBUILD-RUST.md).

## 1. Vì sao cần làm lại

Hiện trạng đo ngày 22/11/2026:

| Thứ | Số liệu | Vấn đề |
|---|---|---|
| Tài liệu trong `docs/` | 454 tệp `.md`, 8 tệp `.html`, 16 thư mục | Không có điểm vào chung, không có trạng thái duyệt, không có phiên bản từng tài liệu. Đọc HTML chỉ có 8 trang `docs/sprint/*.html` viết tay. |
| `CLAUDE.md` gốc | 365 dòng | Vừa là hướng dẫn agent, vừa là nhật ký phiên bản, vừa là sổ ghi migration. Phần "Version / Updated" ở đầu tệp đã lệch nhau (4.0.4 ghi 2026-06-04, 4.0.3 ghi 2026-06-01, bảng hạ tầng ghi mig max 142, ledger ghi 129). |
| Bộ nhớ riêng của agent | 147 tệp ở `~/.claude/projects/.../memory/` | Tri thức quan trọng nhất (bẫy chạy stack, lý do của quyết định, việc dở) nằm NGOÀI repo: người khác và máy khác không thấy, không được review, có lẫn thông tin đăng nhập thử. |
| Số liệu trong tài liệu | Viết tay | Số migration, số endpoint, danh sách knob `KAORI_*` đều chép tay nên lệch dần (ví dụ trên). |

Ba triệu chứng gom lại một gốc: **tài liệu không có nguồn sự thật duy nhất, và không có công cụ phát hiện lệch.**

## 2. Học được gì từ bốn dự án tham chiếu

### 2.1 Social Learning Ecosystem — `docs/site` + công cụ `kdocs`

Đây là khuôn chính anh muốn áp. Năm nguyên tắc (trích tài liệu `DOC-CONTROL` của dự án đó):

1. **Một nguồn sự thật, hai bản đọc.** Nguồn ở `docs/source/`. Một lệnh sinh cùng lúc bản Markdown + JSON cho agent (`docs/document-base/`, điểm vào `AGENT.md`, `manifest.json`, `llms.txt`) và bản HTML cho người (`docs/site/`, có thanh bên, tìm kiếm, mục lục, chọn phiên bản phát hành).
2. **Dữ liệu đứng trước văn bản.** Yêu cầu, API, thực thể, thông báo là bảng dữ liệu có mã; trang viết tay gọi chúng bằng macro `{{macro:...}}`; sơ đồ là ảnh chiếu của dữ liệu.
3. **Mã là khoá chính.** Thêm thì đánh số tiếp, sửa giữ mã, bỏ không dùng lại.
4. **Tham chiếu, không chép.** Viết `CODE`, công cụ biến thành liên kết và báo lỗi nếu đích không tồn tại.
5. **Mọi thay đổi để lại dấu vết.** Mỗi tài liệu có `MAJOR.MINOR.PATCH`, trạng thái `draft → in_review → approved → superseded`, băm nội dung sau khi mở macro (đổi dữ liệu là biết tài liệu nào bị ảnh hưởng), nhật ký `CHG-nnnn` chỉ ghi thêm có chuỗi băm, ảnh chụp mỗi bản phát hành.

Một lệnh cho mọi cập nhật: `kdocs sync -m "CR-xxx: ..." --by "<tên>"`; `kdocs check` chặn khi MD/HTML/nhật ký lệch nguồn.

Công cụ chỉ dùng thư viện chuẩn Python 3.11, khoảng 6.800 dòng. Phần **dùng lại được** cho Kaori: `core.py`, `mdhtml.py` (renderer), `site.py` (khung HTML + CSS), `versions.py`, `journal.py`, `sync.py` (~1.700 dòng). Phần **gắn chặt với kiểu tài liệu BA màn hình mobile, không dùng lại**: `macros.py` (1.040 dòng), `Model`, `testgen`, `sit*`, `xlsx`, `bpmn`, `apidata`.

### 2.2 natural-beauty-web — cách cấu hình cho AI

| Mẫu | Cách làm | Áp cho Kaori |
|---|---|---|
| `CLAUDE.md` là **bộ định tuyến**, không phải bách khoa | 74 dòng: bối cảnh 30 giây, 9 quy tắc vàng, bảng "Việc → file", lệnh chuẩn, bẫy | Cắt `CLAUDE.md` 365 dòng xuống ≤ 100 dòng; phần lịch sử và ledger chuyển vào tài liệu có phiên bản |
| **Tri thức trong repo** | `docs/kb/` (27 trang theo câu hỏi + `luong/` từng luồng chạy qua file/hàm nào). Ngày 29/10/2026 đã chuyển toàn bộ bộ nhớ riêng của Claude vào đây | Chuyển 147 tệp memory thành KB trong repo, đã lọc bí mật |
| **Sổ bàn giao giữa các phiên** | `docs/kb/viec-dang-lam.md` — đọc đầu tiên; cuối mỗi việc ghi 1–3 dòng | Thay cho chuỗi "ĐIỂM DỪNG" rải rác trong memory |
| **Bản đồ code tự sinh** | `docs/MAP-CODE.md` sinh bằng script, CI chạy `--kiem` để chặn lệch | Sinh bản đồ route → router → bảng, danh sách knob `KAORI_*`, ledger migration |
| **Skill cho thao tác rủi ro** | `nb-data`, `nb-deploy`, `nb-thu-local`: quy trình backup → transaction → kiểm số dòng → người xác nhận | Skill cho dựng stack, kiểm thật trên stack, sinh lại drift artefact, ghi DB |

### 2.3 nnl-ntht-ai-agent — quy trình agent

- Mẫu **Command → Agent → Skill** trong `.claude/`: command là điểm vào; agent chạy cô lập, có công cụ và số lượt giới hạn; skill là năng lực độc lập.
- Vòng **Research → Plan → Execute → Review → Ship**, mỗi vòng có **cổng kiểm bắt buộc** liệt kê bằng lệnh cụ thể ("bất biến đỏ = dừng, không ship").
- Kỷ luật đo: **preregister ngưỡng trước khi chạy, báo cáo kết quả âm thẳng, không nới ngưỡng cho đạt**.
- `settings.json` chia quyền `allow / ask / deny` theo lệnh.
- `TODO.md` gắn từng mục với mã finding của reviewer độc lập và tệp phải sửa.

### 2.4 cdfl-guard — lớp bảo vệ AI một tệp

Chín bất biến H1–H9, mỗi cái có test. Đối chiếu với Kaori:

| cdfl-guard | Kaori đã có | Khoảng trống |
|---|---|---|
| H1 mọi lượt gọi model qua một chokepoint | K-3 `llm-gateway` | Không |
| H2 `run()` không bao giờ ném lỗi, lỗi thành kết quả từ chối | Tenet 13 "per-item failure ≠ abort" | Chưa có test bất biến chung |
| H3/H5 chỉ cam kết khi thực tại trả kết quả; thiếu phủ thì từ chối, không bịa | Cổng \|OR\| (ADR-0033) ở `reasoning/knowledge` | Audit 02/06 ghi nhánh từ chối gần như không bao giờ chạy |
| H4 đốm đen (tự tin mà sai) bị chặn | Backtest churn (W4), cờ `trustworthy` | Cờ tin cậy chỉ theo AUC — lỗi 1 còn mở |
| H6 hành động không đảo ngược phải chờ người | K-23 (EU AI Act oversight) | Không |
| H8 tước trường danh tính do model chèn | K-16 `ToolContext` | Không |
| H9 mọi kết quả mang telemetry `(e, γ, trạng thái)` | OTel K-19 | Chưa có chỉ số độ tin cậy trên span |

Kết luận: Kaori đã có hầu hết bất biến nhưng **rải ở nhiều nơi, không có một bộ test bất biến tập trung** như `tests/test_invariants.py` của cdfl-guard.

## 3. Đề xuất A — Hệ thống tài liệu `kdocs` cho Kaori

### 3.1 Bố cục

```text
docs/
├── source/                       NGUỒN — chỉ sửa ở đây
│   ├── project.json              hồ sơ sản phẩm, 6 portal, các service
│   ├── data/                     sổ đăng ký có mã (xem 3.2)
│   ├── pages/*.md                tài liệu viết tay có front-matter + macro
│   ├── archive/                  bản gốc cũ giữ nguyên văn (uat/, archive/ hiện tại)
│   ├── doc_versions.json         phiên bản, trạng thái, nhật ký duyệt, băm từng tài liệu
│   ├── releases.json · snapshots/
│   └── history/changes.jsonl     nhật ký CHG chỉ ghi thêm, chuỗi băm
├── document-base/                SINH RA — cho agent: AGENT.md, manifest.json, llms.txt, pages/*.md, data/
├── site/                         SINH RA — cho người: index.html + một trang mỗi tài liệu + tìm kiếm
└── kb/                           tri thức vận hành (mục 4), cũng là một lớp tài liệu trong site
tools/docs/kdocs.py + kdocs/      công cụ, thư viện chuẩn Python 3.11
```

### 3.2 Sổ đăng ký dữ liệu: phần sinh tự động thay cho chép tay

| Sổ | Mã | Nguồn | Thay cho |
|---|---|---|---|
| Bất biến | `K-01`…`K-26` | `data/invariants.json` (viết tay, một nơi) | Bảng §4 `CLAUDE.md` + `docs/K_RULES_INDEX.md` |
| Quyết định kiến trúc | `ADR-0001`… | Quét `docs/adr/*.md` (front-matter) | Danh sách ADR viết tay |
| Migration | `MIG-001`… | **Quét `infrastructure/postgres/migrations/*.sql`** | Ledger trong `CLAUDE.md` (đang lệch) |
| API | `API-<service>-n` | **Đọc OpenAPI đã sinh** (`docs/api-specs/`) | `docs/API_CATALOG_V4.md` |
| Knob cấu hình | `KNOB-…` | **Quét `os.getenv("KAORI_…")` trong code** | Không có ở đâu cả |
| Module | `MOD-…` | `data/modules.json` | `docs/MODULE_MAP.md` |
| Change request | `CR-0001`… | `data/changes.json` | Trộn trong PR/commit |
| Thuật ngữ | — | `data/glossary.json` | Rải rác |

Ba sổ in đậm sinh từ code, nên `kdocs check` trong CI bắt được ngay khi tài liệu lệch code.

### 3.3 Các lớp tài liệu và ánh xạ tài liệu cũ

| Lớp | Mã trang | Từ tài liệu cũ |
|---|---|---|
| 0. Điểm vào | `HOME`, `AGENT` | `docs/README.md`, phần đầu `CLAUDE.md` |
| I. Sản phẩm và chiến lược | `PRD-*`, `STRAT-*`, `ROADMAP` | `docs/strategic/` (9), `docs/product/`, `BACKLOG_V4`, `PHASE_JOURNAL` |
| II. Nghiệp vụ | `BRD`, `BA-*`, `MSG`, `VR` | `docs/ba/` (22), `docs/specs/` (24) |
| III. Kiến trúc | `SAD`, `ADR-*`, `INV` (bất biến), `EVENT`, `DATA` | `docs/adr/` (43), `docs/architecture/`, `SAD_SKELETON_V2`, `STRUCTURE`, `MODULE_MAP` |
| IV. Hợp đồng | `API`, `API-<service>`, `MIG`, `KNOB` | `API_CATALOG_V4`, `docs/api-specs/`, ledger migration — **sinh tự động** |
| V. Đặc tả tính năng | `SPEC-*` | `docs/superpowers/specs/` (22), `docs/specs/` |
| VI. Kiểm thử và chất lượng | `TEST-*`, `AUDIT-*`, `UAT` | `docs/audit/`, `docs/uat/` (135 — đưa vào `archive/`, có trang mục lục) |
| VII. Vận hành | `RB-*` (runbook), `DEPLOY`, `SEC` | `docs/runbooks/` (26), `HOW_TO_RUN_PILOT`, `DEMO_RUNBOOK` |
| VIII. Quản trị tài liệu | `DOC-CONTROL`, `HISTORY`, `GLOSSARY` | Mới |
| Lưu trữ | `ARC-*` (chỉ đọc, không phiên bản) | `docs/archive/` (135), `docs/_v4_extract/` |

Tổng cộng khoảng **180 tài liệu đang dùng** chuyển sang khuôn mới. Khoảng **270 tệp lịch sử** (`archive/`, `uat/`) giữ nguyên văn trong lớp Lưu trữ, có trang mục lục và tìm kiếm, không viết lại.

### 3.4 Công cụ

- Tách phần lõi chung của `kdocs` (mục 2.1) sang `tools/docs/kdocs/`. Viết mới `model.py` (đọc các sổ 3.2) và `macros.py` cho Kaori (`{{macro:invariants}}`, `{{macro:adr-index}}`, `{{macro:migrations}}`, `{{macro:api service=ai-orchestrator}}`, `{{macro:knobs prefix=KAORI_CHURN}}`).
- Giữ nguyên giao diện lệnh: `sync`, `check`, `status`, `history`, `build`, `bump`, `approve`, `release`, `diff`.
- CI thêm một bước `python tools/docs/kdocs.py check` vào `arch-guards.yml`.
- Xem tại máy: `python -m http.server -d docs/site 8771` → http://localhost:8771.

## 4. Đề xuất B — Cấu hình cho AI (theo mẫu natural-beauty + nnl)

```text
CLAUDE.md            ≤ 100 dòng: bối cảnh 30 giây · quy tắc vàng · bảng Việc → file · lệnh chuẩn · bẫy · "khi xong một việc"
AGENTS.md            trỏ về CLAUDE.md + docs/document-base/AGENT.md (cho agent không phải Claude)
docs/kb/
  INDEX.md           tra nhanh theo câu hỏi
  viec-dang-lam.md   ĐỌC ĐẦU TIÊN: việc dở, chờ anh quyết, lỗi đã biết
  chay-stack.md      Docker trên ổ exFAT, proxy 8088, thứ tự khởi động, bẫy Kafka/Vault
  luong/*.md         từng luồng chạy qua file/hàm nào (pipeline, phân tích, workflow, chat)
  ...                mỗi chủ đề một trang, chuyển từ 147 tệp memory (đã lọc bí mật)
.claude/
  settings.json      allow (test, typecheck, codegraph) · ask (docker compose up, ghi DB, push) · deny (db reset, xoá volume)
  commands/          /stack-up · /verify-live · /regen-drift · /ship
  agents/            reviewer-doc-lap (không sửa code, chỉ báo cáo) · invariant-auditor
  skills/            kaori-stack · kaori-live-verify · kaori-drift-artefacts · kaori-db-write
```

Quy tắc đi kèm:

1. Memory riêng của agent chỉ giữ **sở thích cá nhân của anh**. Mọi tri thức về hệ thống nằm trong `docs/kb/`, đi qua review như code.
2. Không ghi mật khẩu, token hay dữ liệu khách vào KB. Tài khoản thử lấy từ tệp seed của dự án (`docs/PILOT_SEED.md`), không chép vào KB.
3. Cuối mỗi việc: cập nhật `viec-dang-lam.md` trong cùng commit.

## 5. Đề xuất C — Kiến trúc triển khai chuẩn

### 5.1 Vòng đời một thay đổi, có cổng

| Vòng | Việc | Cổng bắt buộc (lệnh cụ thể) |
|---|---|---|
| Research | Đọc `viec-dang-lam`, KB, tài liệu đã duyệt liên quan | — |
| Plan | Spec hoặc CR; nếu có ngưỡng thì **preregister** con số trước khi chạy | Spec có mã; tài liệu căn cứ ở trạng thái `approved` |
| Execute | Một PR một việc; test viết trước | — |
| Review | Ba tầng kiểm chứng | (1) test suite + `tsc` + `next build`; (2) **chạy file thật** trên stack; (3) **mở màn hình thật**. Cộng `kdocs check`, tenant-filter, drift artefacts |
| Ship | Merge, build image, cập nhật KB và tài liệu | CI xanh trên `main`; `kdocs sync` ghi CHG |

Ba tầng kiểm chứng ở vòng Review là bài học đã trả giá (W6–W11: test xanh, chạy file thật lộ thêm 4 lỗi, mở màn hình thật lộ thêm 4 lỗi nữa).

### 5.2 Môi trường và stack

| Tầng | Hiện tại | Đề xuất |
|---|---|---|
| Compose | Một tệp, `up -d` kéo cả bộ quan sát chưa từng chạy (xảy ra 22/11 khi bật lại máy) | **Compose profiles**: `core` (mặc định: db, redis, kafka, các service, frontend), `llm` (ollama), `observability` (otel, prometheus, grafana, tempo), `infra-extra` (temporal, minio, clickhouse) |
| Khởi động | Thuộc lòng thứ tự, ghi trong memory | Một script `scripts/stack.sh up|down|status|verify` + skill gọi script đó |
| Image | Build tay, có service phải `mvn package` trước | `make images` build tuần tự đúng thứ tự, gắn nhãn commit |
| Migration | Flyway + ledger chép tay | Ledger sinh tự động (3.2); `migration-test` giữ nguyên |
| Môi trường | local → (demo EC2 đã tắt) | local → staging (một VPS, compose profile `core`) → production (K8s theo ADR-0016 khi đủ khách) |

### 5.3 Lớp AI: gom bất biến về một bộ test

Theo mẫu cdfl-guard: tạo `services/ai-orchestrator/tests/test_ai_invariants.py` (và tương ứng ở `llm-gateway`) ánh xạ **một test một bất biến**: K-3, K-4, K-5, K-16, K-23, K-24, cổng \|OR\| từ chối khi thiếu phủ, cờ tin cậy không tự mâu thuẫn. Bảng 2.4 là danh sách khởi đầu. Mỗi kết quả phân tích mang trường độ tin cậy lên span OTel, để theo dõi trên dashboard thay vì đọc log.

## 6. Lộ trình

| Đợt | Nội dung | Kết quả kiểm được |
|---|---|---|
| 1 | Dựng `tools/docs/kdocs` (lõi chung + model/macro Kaori), sổ tự sinh MIG/API/KNOB, khung site | `kdocs build` ra site xem được ở localhost:8771; `check` chạy trong CI |
| 2 | Chuyển lớp III–IV–VII (kiến trúc, hợp đồng, vận hành) — dùng nhiều nhất khi code | ~95 tài liệu có mã, phiên bản 0.1.0, trạng thái `in_review` |
| 3 | `CLAUDE.md` mới + `docs/kb/` từ memory (lọc bí mật) + `.claude/` commands/agents/skills | Phiên mới chỉ cần đọc `CLAUDE.md` + `viec-dang-lam.md` |
| 4 | Chuyển lớp I–II–V–VI; đưa `archive/`, `uat/` vào lớp Lưu trữ | Toàn bộ 454 tệp có chỗ trong site |
| 5 | Compose profiles + `scripts/stack.sh` + `test_ai_invariants.py` | `stack.sh up` chỉ bật `core`; bộ bất biến chạy trong CI |

Anh duyệt từng đợt; tài liệu chỉ lên `approved` khi anh chạy `kdocs approve`.

## 7. Quyết định đã chốt (22/11/2026)

| # | Câu hỏi | Quyết định |
|---|---|---|
| Q1 | Công cụ dựng tài liệu | Tách lõi `kdocs` của Social Learning, viết lớp dữ liệu và macro riêng cho Kaori |
| Q2 | Phạm vi chuyển đổi | Viết lại khoảng 180 tài liệu đang dùng; khoảng 270 tệp `archive/` và `uat/` giữ nguyên văn trong lớp Lưu trữ |
| Q3 | Bộ nhớ riêng của agent | Chuyển vào `docs/kb/` trong repo sau khi lọc bí mật |
| Q4 | Ngôn ngữ | Tiếng Việt, giữ thuật ngữ kỹ thuật tiếng Anh |
| Q5 | Bản HTML sinh ra | Commit vào repo trong giai đoạn đầu |

Yêu cầu bổ sung cùng ngày:

- Thuật ngữ tiếng Anh phải có nơi lưu chú giải, và bản HTML hiện nghĩa khi rê chuột. Đã làm: sổ `docs/source/data/glossary.json`, xem [DOC-CONTROL](DOC-CONTROL.md) mục 5 và [GLOSSARY](GLOSSARY.md).
- Chỉ giữ giao diện doanh nghiệp ver 2 (`/p2`); xoá ver 1.
- Sau khi xong tài liệu, xây lại toàn bộ backend bằng Rust, frontend Next.js, không dùng Java hay Python; phần phân tích bằng Python xây sau. Xem [REBUILD-RUST](REBUILD-RUST.md).
