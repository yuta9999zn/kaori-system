---
code: VERSIONS
title: "Phiên bản ngôn ngữ, công cụ và thư viện"
doc_type: security
section: 7
order: 15
---
Sổ này trả lời hai câu hỏi khi có tin một lỗ hổng mới, hoặc khi cần nâng một bản:

1. Hệ thống đang dùng bản nào, ở đâu, và sửa ở tệp nào?
2. Lần trước nâng bản là khi nào, ai làm, vì sao?

Mọi bảng dưới đây **sinh từ chính các tệp khai báo trong repo** mỗi lần dựng tài liệu: Cargo.toml và Cargo.lock, package.json và package-lock.json, requirements.txt, pom.xml, Dockerfile, docker-compose, workflow GitHub Actions. Không ai chép tay nên bảng không lệch mã. Có một mốc phiên bản lưu trong nguồn tài liệu. Phiên bản trong repo khác mốc thì `kdocs check` đỏ, cả ở máy lập trình lẫn ở CI (bước G11), và chỉ đích danh mục nào đổi từ bản nào sang bản nào. Chạy `kdocs sync -m "<lý do>"` để ghi lần đổi đó vào nhật ký ở mục 9. Vì vậy không bản nâng nào vào `main` mà không để lại dấu.

Mức ghim của mỗi mục:

| Mức | Nghĩa | Ví dụ |
|---|---|---|
| Ghim đúng bản | Chỉ một bản được dùng | `fastapi==0.115.5`, ảnh `temporalio/auto-setup:1.24.2` |
| Tệp khoá giữ | Khai một khoảng, tệp khoá giữ bản chính xác; đổi bản là đổi tệp khoá | `axum = "0.8"` + Cargo.lock giữ `0.8.9` |
| ◐ Ghim một phần | Chỉ ghim phần đầu. Bản vá mới tự vào lần build sau mà repo không đổi | `python:3.11-slim`, `actions/checkout@v6`, Node `20` trong CI |
| ⚠ Không ghim | Bản nào cũng có thể vào, kể cả bản phá vỡ tương thích | ảnh `:latest`, Rust `stable` trong CI |

## 1. Tóm tắt

{{macro:versions-summary}}

## 2. Ngôn ngữ

Mỗi ngôn ngữ đang được khai ở nhiều nơi: CI, ảnh container, tệp dự án. Các nơi lệch nhau thì "chạy được ở CI" không chắc là "chạy được trên máy chủ".

{{macro:versions-languages}}

{{macro:versions kind=runtime}}

## 3. Chưa ghim chặt

Những mục này đổi bản mà repo không đổi gì. Bản build hôm nay và bản build tuần sau có thể khác nhau, và sổ này không biết.

{{macro:versions-unpinned}}

Việc nên làm (chờ Product Owner duyệt, xem mục 8):

- Ảnh `latest` hoặc không ghi tag: ghim đúng bản đang chạy.
- Rust trong CI: ghim bằng `rust-toolchain.toml` ở `backend/`, đồng bộ với ảnh `rust:` trong `backend/Dockerfile`. Rust ra bản mới mỗi 6 tuần; nâng có chủ đích, không để tự trôi.
- Ảnh nền chạy chính thức (Python, Node, Java, Debian) ghim một phần là chấp nhận được: bản vá bảo mật của hệ điều hành tự vào. Production nên ghim theo digest (`@sha256:…`) và để Dependabot nâng.

## 4. Ảnh container

{{macro:versions kind=image}}

## 5. GitHub Actions

{{macro:versions kind=ci}}

## 6. Thư viện

Chỉ liệt kê thư viện khai trực tiếp. Thư viện gián tiếp (thư viện của thư viện) nằm trong tệp khoá, và công cụ quét lỗ hổng ở mục 7 kiểm cả chúng.

### 6.1 Backend Rust

{{macro:versions kind=library ecosystem=rust}}

### 6.2 Frontend và kiểm thử đầu cuối (npm)

{{macro:versions kind=library ecosystem=npm}}

### 6.3 Các service Python

{{macro:versions kind=library ecosystem=pip}}

### 6.4 Các service Java

**Sẽ gỡ khỏi dự án** ([[page:BASE]] D11): hai service này chạy tiếp cho hệ cũ tới khi backend Rust thay được đăng nhập và cổng, trong lúc đó chỉ vá bảo mật. Thư viện không ghi bản riêng do `spring-boot-starter-parent` quản (Spring Boot 3.2.x, [[page:ADR-0027]]).

{{macro:versions kind=library ecosystem=maven}}

## 7. Biết tin lỗ hổng

| Kênh | Bao phủ | Trạng thái |
|---|---|---|
| Cảnh báo Dependabot (Dependabot alerts) | Mọi hệ GitHub hiểu: Cargo, npm, pip, Maven, GitHub Actions. Kể cả thư viện gián tiếp trong tệp khoá. Nguồn: GitHub Advisory Database (gồm RustSec, PyPA, npm) | Bật ngày 23/11/2026 (trước đó tắt). Xem: tab Security → Dependabot |
| Bản vá bảo mật tự động (Dependabot security updates) | Tự mở PR nâng lên bản đã vá | Bật ngày 23/11/2026. GitHub còn báo `paused`: Dependabot tạm dừng khi lâu không ai xử lý PR của nó; merge hoặc đóng một PR Dependabot thì chạy lại |
| Dependabot cập nhật định kỳ (`.github/dependabot.yml`) | PR hằng tuần cho từng hệ | Đang chạy cho Maven, pip (3 service), npm, Docker, GitHub Actions. **Chưa có** backend Rust (`cargo`), ảnh `backend/Dockerfile`, service `llm-gateway` |
| Quét lỗ hổng trong CI (`security-audit.yml`) | `cargo audit` (Rust), `npm audit` (frontend), `pip-audit` (mọi requirements.txt). Chạy mỗi thứ Hai, khi một PR đổi tệp khai báo, và chạy tay khi có tin | Thêm cùng tài liệu này |
| Nguồn tin của nhà phát triển | Spring Security, PostgreSQL, Next.js: bản tin bảo mật riêng | Người phụ trách hạ tầng theo dõi |

### 7.1 Lần quét đầu (23/11/2026)

Chạy cả ba công cụ trên `main` (commit 20003d4). Đây là ảnh chụp một thời điểm; tình trạng hiện tại xem lần chạy gần nhất của `security-audit`.

| Hệ | Kết quả | Đáng lo nhất |
|---|---|---|
| Rust (`cargo audit`) | 0 lỗ hổng. Hai cảnh báo là báo nhầm: `rsa` và `libsqlite3-sys` nằm trong Cargo.lock vì sqlx khai sẵn driver MySQL và SQLite, nhưng không được biên dịch (`cargo tree -i` trống); đã ghi ngoại lệ trong `backend/.cargo/audit.toml` | `chrono` bị đánh dấu ngừng bảo trì (RUSTSEC-2026-0543), chưa có bản thay: theo dõi, cân nhắc chuyển thư viện thời gian khi có lý do khác để đụng tới |
| Frontend (`npm audit`) | 13 lỗ hổng: 1 nghiêm trọng, 10 cao, 2 trung bình | `next` ≤ 16.4.4 (nghiêm trọng, vượt qua middleware; vá ở 16.4.6). `axios` (cao, khai trực tiếp). `xlsx` (cao, khai trực tiếp; bản npm của SheetJS không còn bản vá, phải đổi nguồn cài hoặc đổi thư viện) |
| Python (`pip-audit`) | 6/9 tệp requirements có lỗ hổng | `pypdf` 6.12.2 ở data-pipeline (hàng chục CVE, vá ở 6.21.4). `cryptography` 48.0.0 ở llm-gateway và ai-orchestrator (vá ở 48.0.1 / 50.0.0). `opentelemetry-api` 1.28.2 ở bốn service (vá ở 1.45.2, nhưng bản 1.28 đang ghim theo [[page:ADR-0028]]). Còn `pyarrow`, `scikit-learn`, `python-multipart`, `pydantic-settings`, `aiosmtplib`, `requests`, `python-dotenv` |

Các mục này cần một đợt vá theo mục 8, ưu tiên `next` (nghiêm trọng) và các service đang chạy.

Maven và ảnh container chưa có bước quét trong CI. Maven dựa vào cảnh báo Dependabot. Ảnh container cần một máy quét ảnh, ví dụ Trivy; làm khi dựng bản triển khai production (B7).

## 8. Xử lý một lỗ hổng

Lỗ hổng trong thư viện xử lý như một lỗi theo [[page:TEST-DEFECT]], nhãn `type:bug` cộng `security`. Thời hạn tính từ lúc biết tin. Đây là đề xuất, chờ Product Owner duyệt:

| Mức của bản tin (CVSS) | Mức độ theo TEST-DEFECT | Đánh giá ảnh hưởng | Vá hoặc giảm thiểu |
|---|---|---|---|
| Nghiêm trọng (9,0–10) | Chặn, P0 | Trong 24 giờ | Trong 72 giờ |
| Cao (7,0–8,9) | Cao, P1 | Trong 2 ngày làm việc | Trong 7 ngày |
| Trung bình (4,0–6,9) | Trung bình, P2 | Trong 1 tuần | Trong 30 ngày |
| Thấp (dưới 4,0) | Thấp, P3 | Gom vào lần cập nhật định kỳ | Lần cập nhật định kỳ kế tiếp |

"Đánh giá ảnh hưởng" là trả lời được: hệ thống có gọi tới phần bị lỗi không? Không gọi tới thì vẫn nâng bản, nhưng hạ một mức thời hạn và ghi lý do vào issue.

Các bước:

1. **Tìm chỗ dùng.** Tra mục 2–6 của sổ này, hoặc `docs/document-base/data/versions.json` (trường `file` là nơi sửa). Thư viện gián tiếp: `cargo tree -i <crate>` trong `backend/`, `npm ls <gói>` trong `frontend/`, `pip show` / `pipdeptree` trong môi trường của service.
2. **Đánh giá ảnh hưởng** như trên; ghi vào issue.
3. **Nâng bản** theo bảng dưới.
4. **Chạy kiểm thử** của phần bị đổi, kể cả kiểm thử cần Postgres thật. Nâng bản trong lúc vá không được kéo theo đổi hành vi khác.
5. **Ghi sổ:** `python tools/docs/kdocs.py sync -m "Vá <mã CVE hoặc GHSA>: <gói> <bản cũ> → <bản mới>" --by "<tên>"`. Lời nhắn này là "lý do" trong nhật ký ở mục 9.
6. **PR và triển khai.** Mức Chặn: triển khai ngay sau khi merge, không chờ đợt phát hành.
7. **Không nâng được ngay** (chưa có bản vá, hoặc bản vá phá tương thích): ghi biện pháp giảm thiểu vào issue (tắt tính năng, chặn ở cửa vào, cấu hình), đặt ngày xem lại, và ghi ngoại lệ vào cấu hình bỏ qua của công cụ quét (`backend/.cargo/audit.toml` cho Rust, tham số `--ignore-vuln` của `pip-audit`) kèm mã lỗ hổng, lý do và ngày xem lại.

| Hệ | Nâng một gói | Ở đâu |
|---|---|---|
| Rust | `cargo update -p <crate> --precise <bản>`; đổi khoảng trong `[workspace.dependencies]` nếu bản vá nằm ngoài khoảng | `backend/` |
| npm | `npm install <gói>@<bản>`; gói gián tiếp: thêm `overrides` trong package.json | `frontend/` |
| pip | Sửa `==<bản>` trong requirements.txt của service, build lại ảnh | `services/<tên>/` |
| Maven | Sửa `<version>` của dependency; thư viện do Spring Boot quản: đặt property `<tên>.version` trong pom.xml, hoặc nâng bản vá của Spring Boot | `services/<tên>/pom.xml` |
| Ảnh container | Sửa tag ở `FROM` hoặc `image:` | Dockerfile, docker-compose |
| GitHub Actions | Sửa `@<bản>` | `.github/workflows/` |

## 9. Nhật ký cập nhật phiên bản

Mỗi dòng là một lần `kdocs sync` có phiên bản đổi. "Bản ghi tài liệu" dẫn tới lần đổi tương ứng trong lịch sử của bộ tài liệu.

{{macro:version-log}}

Cập nhật định kỳ, ngoài vá lỗ hổng:

- Hằng tuần: xem và merge PR của Dependabot. PR nào đổi phiên bản thì bước G11 của CI đỏ cho tới khi có người chạy `kdocs sync -m "Dependabot: <gói> <cũ> → <mới>"` trên nhánh đó và đẩy lên: đó là chỗ lần nâng bản được ghi vào nhật ký.
- Hằng tháng: xem mục 3. Ghim dần những gì còn trôi.
- Hằng quý: xem bản ngôn ngữ ở mục 2 (Rust, Python, Node, Java, PostgreSQL) so với lịch hết hỗ trợ của từng bản, và lên kế hoạch nâng trước khi bản đang dùng hết hỗ trợ.
