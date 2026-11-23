---
code: VERSIONS
title: "Phiên bản ngôn ngữ, công cụ và thư viện"
doc_type: security
version: 0.1.0
status: in_review
updated: 2026-11-23
source: docs/source/pages/ops/VERSIONS.md
hash: sha256:8cf6b21bc4c381b6995e18a65ce6741cc5b3ea3641dd2d0a0836aa4525f162b5
---

# Phiên bản ngôn ngữ, công cụ và thư viện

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

| Hệ | Mục khai trực tiếp | Gói trong tệp khoá (cả gián tiếp) | Ghim đúng bản | Tệp khoá giữ | Ghim một phần | Không ghim |
|---|---|---|---|---|---|---|
| Rust (Cargo) | ngôn ngữ, nền chạy 1, thư viện 20 | 238 | 1 | 20 | 0 | 0 |
| JavaScript/TypeScript (npm) | thư viện 35 | 372 | 3 | 32 | 0 | 0 |
| Python (pip) | thư viện 117 | — | 117 | 0 | 0 | 0 |
| Java (Maven) | thư viện 41, ngôn ngữ, nền chạy 2 | — | 17 | 24 | 2 | 0 |
| Docker | ảnh container 31 | — | 7 | 0 | 18 | 6 |
| GitHub Actions | github actions 18, ngôn ngữ, nền chạy 8 | — | 0 | 0 | 25 | 1 |
| **Tổng** | 273 mục | 610 | **145** | **76** | **45** | **7** |


## 2. Ngôn ngữ

Mỗi ngôn ngữ đang được khai ở nhiều nơi: CI, ảnh container, tệp dự án. Các nơi lệch nhau thì "chạy được ở CI" không chắc là "chạy được trên máy chủ".

| Ngôn ngữ | Phiên bản đang khai | Đồng bộ | Ở đâu |
|---|---|---|---|
| Java | 21, 25 | ⚠ lệch nhau | **21**: `.github/workflows/ci.yml`, `.github/workflows/docker-smoke.yml`, `services/api-gateway/Dockerfile` (maven:3.9-eclipse-temurin-21), `services/api-gateway/pom.xml`, `services/auth-service/Dockerfile` (eclipse-temurin:21-jre-alpine), `services/auth-service/pom.xml`<br>**25**: `services/api-gateway/Dockerfile` (eclipse-temurin:25-jre-alpine) |
| Node.js | 20 | khớp | **20**: `.github/workflows/ci.yml`, `.github/workflows/security-audit.yml`, `frontend/Dockerfile` (node:20-alpine) |
| Python | 3.11, 3.12 | ⚠ lệch nhau | **3.11**: `.github/workflows/ci.yml`, `.github/workflows/migration-test.yml`, `.github/workflows/security-audit.yml`, `services/adoption-intel/Dockerfile` (python:3.11-slim), `services/ai-orchestrator/Dockerfile` (python:3.11-slim), `services/data-pipeline/Dockerfile` (python:3.11-slim), `services/economics/Dockerfile` (python:3.11-slim), `services/llm-gateway/Dockerfile` (python:3.11-slim), `services/process-mining/Dockerfile` (python:3.11-slim), `services/workflow-engine/Dockerfile` (python:3.11-slim)<br>**3.12**: `services/notification-service/Dockerfile` (python:3.12-slim) |
| Rust | 1, 1.85, stable | ⚠ lệch nhau | **1**: `backend/Dockerfile` (rust:1-slim-bookworm)<br>**1.85**: `backend/Cargo.toml`<br>**stable**: `.github/workflows/backend.yml` |


| Thành phần | Phiên bản | Ghim | Khai ở | Ghi chú |
|---|---|---|---|---|
| Java (CI) | `21` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| Java (CI) | `21` | ◐ Ghim một phần | `.github/workflows/docker-smoke.yml` |  |
| Java (java.version) | `21` | ◐ Ghim một phần | `services/api-gateway/pom.xml` |  |
| Java (java.version) | `21` | ◐ Ghim một phần | `services/auth-service/pom.xml` |  |
| Node.js (CI) | `20` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| Node.js (CI) | `20` | ◐ Ghim một phần | `.github/workflows/security-audit.yml` |  |
| Python (CI) | `3.11` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| Python (CI) | `3.11` | ◐ Ghim một phần | `.github/workflows/migration-test.yml` |  |
| Python (CI) | `3.11` | ◐ Ghim một phần | `.github/workflows/security-audit.yml` |  |
| Rust (CI) | `stable` | ⚠ Không ghim | `.github/workflows/backend.yml` |  |
| Rust (phiên bản tối thiểu, rust-version) | `1.85` | Ghim đúng bản | `backend/Cargo.toml` | Bản thấp nhất mã phải biên dịch được |


## 3. Chưa ghim chặt

Những mục này đổi bản mà repo không đổi gì. Bản build hôm nay và bản build tuần sau có thể khác nhau, và sổ này không biết.

Có **7** mục không ghim và **27** ảnh hoặc nền chạy chỉ ghim một phần.

| Mức | Loại | Thành phần | Khai báo | Khai ở |
|---|---|---|---|---|
| ⚠ Không ghim | Ảnh container | `danielqsj/kafka-exporter` | `latest` | `docker-compose.yml` |
| ⚠ Không ghim | Ảnh container | `grafana/grafana` | `latest` | `docker-compose.yml` |
| ⚠ Không ghim | Ảnh container | `ollama/ollama` | `latest` | `docker-compose.yml` |
| ⚠ Không ghim | Ảnh container | `prom/prometheus` | `latest` | `docker-compose.yml` |
| ⚠ Không ghim | Ảnh container | `provectuslabs/kafka-ui` | `latest` | `docker-compose.yml` |
| ⚠ Không ghim | Ảnh container | `swaggerapi/swagger-ui` | `(không ghi)` | `docker-compose.yml` |
| ⚠ Không ghim | Ngôn ngữ, nền chạy | `Rust (CI)` | `stable` | `.github/workflows/backend.yml` |
| ◐ Ghim một phần | Ảnh container | `debian` | `bookworm-slim` | `backend/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `eclipse-temurin` | `25-jre-alpine` | `services/api-gateway/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `eclipse-temurin` | `21-jre-alpine` | `services/auth-service/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `hashicorp/vault` | `1.15` | `docker-compose.yml` |
| ◐ Ghim một phần | Ảnh container | `hashicorp/vault` | `1.15` | `infrastructure/vault/docker-compose.yml` |
| ◐ Ghim một phần | Ảnh container | `maven` | `3.9-eclipse-temurin-21` | `services/api-gateway/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `node` | `20-alpine` | `frontend/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `pgvector/pgvector` | `pg15` | `docker-compose.yml` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.11-slim` | `services/adoption-intel/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.11-slim` | `services/ai-orchestrator/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.11-slim` | `services/data-pipeline/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.11-slim` | `services/economics/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.11-slim` | `services/llm-gateway/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.12-slim` | `services/notification-service/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.11-slim` | `services/process-mining/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `python` | `3.11-slim` | `services/workflow-engine/Dockerfile` |
| ◐ Ghim một phần | Ảnh container | `redis` | `7-alpine` | `docker-compose.yml` |
| ◐ Ghim một phần | Ảnh container | `rust` | `1-slim-bookworm` | `backend/Dockerfile` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Java (CI)` | `21` | `.github/workflows/ci.yml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Java (CI)` | `21` | `.github/workflows/docker-smoke.yml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Java (java.version)` | `21` | `services/api-gateway/pom.xml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Java (java.version)` | `21` | `services/auth-service/pom.xml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Node.js (CI)` | `20` | `.github/workflows/ci.yml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Node.js (CI)` | `20` | `.github/workflows/security-audit.yml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Python (CI)` | `3.11` | `.github/workflows/ci.yml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Python (CI)` | `3.11` | `.github/workflows/migration-test.yml` |
| ◐ Ghim một phần | Ngôn ngữ, nền chạy | `Python (CI)` | `3.11` | `.github/workflows/security-audit.yml` |


Việc nên làm (chờ Product Owner duyệt, xem mục 8):

- Ảnh `latest` hoặc không ghi tag: ghim đúng bản đang chạy.
- Rust trong CI: ghim bằng `rust-toolchain.toml` ở `backend/`, đồng bộ với ảnh `rust:` trong `backend/Dockerfile`. Rust ra bản mới mỗi 6 tuần; nâng có chủ đích, không để tự trôi.
- Ảnh nền chạy chính thức (Python, Node, Java, Debian) ghim một phần là chấp nhận được: bản vá bảo mật của hệ điều hành tự vào. Production nên ghim theo digest (`@sha256:…`) và để Dependabot nâng.

## 4. Ảnh container

| Thành phần | Phiên bản | Ghim | Khai ở | Ghi chú |
|---|---|---|---|---|
| clickhouse/clickhouse-server | `23.8.14` | Ghim đúng bản | `infrastructure/clickhouse/docker-compose.yml` |  |
| confluentinc/cp-kafka | `7.5.0` | Ghim đúng bản | `docker-compose.yml` |  |
| confluentinc/cp-zookeeper | `7.5.0` | Ghim đúng bản | `docker-compose.yml` |  |
| danielqsj/kafka-exporter | `latest` | ⚠ Không ghim | `docker-compose.yml` |  |
| debian | `bookworm-slim` | ◐ Ghim một phần | `backend/Dockerfile` |  |
| eclipse-temurin | `25-jre-alpine` | ◐ Ghim một phần | `services/api-gateway/Dockerfile` |  |
| eclipse-temurin | `21-jre-alpine` | ◐ Ghim một phần | `services/auth-service/Dockerfile` |  |
| grafana/grafana | `latest` | ⚠ Không ghim | `docker-compose.yml` |  |
| grafana/tempo | `2.5.0` | Ghim đúng bản | `docker-compose.yml` |  |
| hashicorp/vault | `1.15` | ◐ Ghim một phần | `docker-compose.yml` |  |
| hashicorp/vault | `1.15` | ◐ Ghim một phần | `infrastructure/vault/docker-compose.yml` |  |
| maven | `3.9-eclipse-temurin-21` | ◐ Ghim một phần | `services/api-gateway/Dockerfile` |  |
| node | `20-alpine` | ◐ Ghim một phần | `frontend/Dockerfile` |  |
| ollama/ollama | `latest` | ⚠ Không ghim | `docker-compose.yml` |  |
| pgvector/pgvector | `pg15` | ◐ Ghim một phần | `docker-compose.yml` |  |
| prom/prometheus | `latest` | ⚠ Không ghim | `docker-compose.yml` |  |
| provectuslabs/kafka-ui | `latest` | ⚠ Không ghim | `docker-compose.yml` |  |
| python | `3.11-slim` | ◐ Ghim một phần | `services/adoption-intel/Dockerfile` |  |
| python | `3.11-slim` | ◐ Ghim một phần | `services/ai-orchestrator/Dockerfile` |  |
| python | `3.11-slim` | ◐ Ghim một phần | `services/data-pipeline/Dockerfile` |  |
| python | `3.11-slim` | ◐ Ghim một phần | `services/economics/Dockerfile` |  |
| python | `3.11-slim` | ◐ Ghim một phần | `services/llm-gateway/Dockerfile` |  |
| python | `3.12-slim` | ◐ Ghim một phần | `services/notification-service/Dockerfile` |  |
| python | `3.11-slim` | ◐ Ghim một phần | `services/process-mining/Dockerfile` |  |
| python | `3.11-slim` | ◐ Ghim một phần | `services/workflow-engine/Dockerfile` |  |
| redis | `7-alpine` | ◐ Ghim một phần | `docker-compose.yml` |  |
| rust | `1-slim-bookworm` | ◐ Ghim một phần | `backend/Dockerfile` |  |
| swaggerapi/swagger-ui | `(không ghi)` | ⚠ Không ghim | `docker-compose.yml` |  |
| temporalio/admin-tools | `1.24.2` | Ghim đúng bản | `infrastructure/temporal/docker-compose.yml` |  |
| temporalio/auto-setup | `1.24.2` | Ghim đúng bản | `infrastructure/temporal/docker-compose.yml` |  |
| temporalio/ui | `2.27.2` | Ghim đúng bản | `infrastructure/temporal/docker-compose.yml` |  |


## 5. GitHub Actions

| Thành phần | Phiên bản | Ghim | Khai ở | Ghi chú |
|---|---|---|---|---|
| actions/checkout | `v6` | ◐ Ghim một phần | `.github/workflows/arch-guards.yml` |  |
| actions/checkout | `v6` | ◐ Ghim một phần | `.github/workflows/backend.yml` |  |
| actions/checkout | `v6` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| actions/checkout | `v6` | ◐ Ghim một phần | `.github/workflows/docker-smoke.yml` |  |
| actions/checkout | `v6` | ◐ Ghim một phần | `.github/workflows/gitleaks.yml` |  |
| actions/checkout | `v6` | ◐ Ghim một phần | `.github/workflows/migration-test.yml` |  |
| actions/checkout | `v6` | ◐ Ghim một phần | `.github/workflows/security-audit.yml` |  |
| actions/setup-java | `v5` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| actions/setup-java | `v5` | ◐ Ghim một phần | `.github/workflows/docker-smoke.yml` |  |
| actions/setup-node | `v4` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| actions/setup-node | `v4` | ◐ Ghim một phần | `.github/workflows/security-audit.yml` |  |
| actions/setup-python | `v6` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| actions/setup-python | `v6` | ◐ Ghim một phần | `.github/workflows/migration-test.yml` |  |
| actions/setup-python | `v6` | ◐ Ghim một phần | `.github/workflows/security-audit.yml` |  |
| actions/upload-artifact | `v7` | ◐ Ghim một phần | `.github/workflows/ci.yml` |  |
| docker/build-push-action | `v7` | ◐ Ghim một phần | `.github/workflows/docker-smoke.yml` |  |
| docker/setup-buildx-action | `v4` | ◐ Ghim một phần | `.github/workflows/docker-smoke.yml` |  |
| gitleaks/gitleaks-action | `v3` | ◐ Ghim một phần | `.github/workflows/gitleaks.yml` |  |


## 6. Thư viện

Chỉ liệt kê thư viện khai trực tiếp. Thư viện gián tiếp (thư viện của thư viện) nằm trong tệp khoá, và công cụ quét lỗ hổng ở mục 7 kiểm cả chúng.

### 6.1 Backend Rust

#### `backend/Cargo.toml` (20)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `argon2` | `0.5` | `0.5.3` | Tệp khoá giữ | chạy |  |
| `async-trait` | `0.1` | `0.1.92` | Tệp khoá giữ | chạy |  |
| `axum` | `0.8` | `0.8.9` | Tệp khoá giữ | chạy |  |
| `base64` | `0.22` | `0.22.1` | Tệp khoá giữ | chạy |  |
| `chrono` | `0.4` | `0.4.45` | Tệp khoá giữ | chạy |  |
| `http-body-util` | `0.1` | `0.1.5` | Tệp khoá giữ | chạy |  |
| `jsonwebtoken` | `9` | `9.3.1` | Tệp khoá giữ | chạy |  |
| `regex` | `1` | `1.13.2` | Tệp khoá giữ | chạy |  |
| `ring` | `0.17` | `0.17.14` | Tệp khoá giữ | chạy |  |
| `serde` | `1` | `1.0.229` | Tệp khoá giữ | chạy |  |
| `serde_json` | `1` | `1.0.154` | Tệp khoá giữ | chạy |  |
| `sqlx` | `0.8` | `0.8.6` | Tệp khoá giữ | chạy |  |
| `tokio` | `1` | `1.54.1` | Tệp khoá giữ | chạy |  |
| `tower` | `0.5` | `0.5.3` | Tệp khoá giữ | chạy |  |
| `tower-http` | `0.6` | `0.6.11` | Tệp khoá giữ | chạy |  |
| `tracing` | `0.1` | `0.1.44` | Tệp khoá giữ | chạy |  |
| `tracing-subscriber` | `0.3` | `0.3.23` | Tệp khoá giữ | chạy |  |
| `utoipa` | `5.5` | `5.5.0` | Tệp khoá giữ | chạy |  |
| `utoipa-axum` | `0.2` | `0.2.0` | Tệp khoá giữ | chạy |  |
| `uuid` | `1` | `1.29.3` | Tệp khoá giữ | chạy |  |


### 6.2 Frontend và kiểm thử đầu cuối (npm)

#### `frontend/package.json` (34)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `@radix-ui/react-dialog` | `^1.1.15` | `1.1.15` | Tệp khoá giữ | chạy |  |
| `@radix-ui/react-dropdown-menu` | `^2.1.2` | `2.1.16` | Tệp khoá giữ | chạy |  |
| `@radix-ui/react-label` | `^2.1.0` | `2.1.8` | Tệp khoá giữ | chạy |  |
| `@radix-ui/react-progress` | `^1.1.8` | `1.1.8` | Tệp khoá giữ | chạy |  |
| `@radix-ui/react-select` | `^2.2.6` | `2.2.6` | Tệp khoá giữ | chạy |  |
| `@radix-ui/react-slot` | `^1.2.4` | `1.2.4` | Tệp khoá giữ | chạy |  |
| `@radix-ui/react-tabs` | `^1.1.13` | `1.1.13` | Tệp khoá giữ | chạy |  |
| `@tanstack/react-query` | `^5.100.14` | `5.100.14` | Tệp khoá giữ | chạy |  |
| `@types/qrcode` | `^1.5.6` | `1.5.6` | Tệp khoá giữ | chạy |  |
| `axios` | `^1.16.1` | `1.16.1` | Tệp khoá giữ | chạy |  |
| `axios-retry` | `^4.5.0` | `4.5.0` | Tệp khoá giữ | chạy |  |
| `bpmn-auto-layout` | `^1.3.0` | `1.3.0` | Tệp khoá giữ | chạy |  |
| `bpmn-js` | `^18.16.1` | `18.16.1` | Tệp khoá giữ | chạy |  |
| `clsx` | `^2.1.1` | `2.1.1` | Tệp khoá giữ | chạy |  |
| `lucide-react` | `^1.17.0` | `1.17.0` | Tệp khoá giữ | chạy |  |
| `next` | `16.2.6` | `16.2.6` | Ghim đúng bản | chạy |  |
| `next-themes` | `^0.4.6` | `0.4.6` | Tệp khoá giữ | chạy |  |
| `qrcode` | `^1.5.4` | `1.5.4` | Tệp khoá giữ | chạy |  |
| `react` | `19.2.6` | `19.2.6` | Ghim đúng bản | chạy |  |
| `react-dom` | `19.2.6` | `19.2.6` | Ghim đúng bản | chạy |  |
| `react-dropzone` | `^15.0.0` | `15.0.0` | Tệp khoá giữ | chạy |  |
| `react-is` | `^19.2.6` | `19.2.6` | Tệp khoá giữ | chạy |  |
| `recharts` | `^3.8.1` | `3.8.1` | Tệp khoá giữ | chạy |  |
| `tailwind-merge` | `^3.6.0` | `3.6.0` | Tệp khoá giữ | chạy |  |
| `xlsx` | `^0.18.5` | `0.18.5` | Tệp khoá giữ | chạy |  |
| `zustand` | `^5.0.14` | `5.0.14` | Tệp khoá giữ | chạy |  |
| `@tailwindcss/postcss` | `^4` | `4.3.0` | Tệp khoá giữ | phát triển |  |
| `@types/node` | `^25` | `25.9.1` | Tệp khoá giữ | phát triển |  |
| `@types/react` | `^19` | `19.2.15` | Tệp khoá giữ | phát triển |  |
| `@types/react-dom` | `^19` | `19.2.3` | Tệp khoá giữ | phát triển |  |
| `msw` | `^2.14.6` | `2.14.6` | Tệp khoá giữ | phát triển |  |
| `openapi-typescript` | `^7.13.0` | `7.13.0` | Tệp khoá giữ | phát triển |  |
| `tailwindcss` | `^4` | `4.3.0` | Tệp khoá giữ | phát triển |  |
| `typescript` | `^5` | `5.9.3` | Tệp khoá giữ | phát triển |  |

#### `tests/e2e/package.json` (1)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `@playwright/test` | `^1.50.0` | `1.60.0` | Tệp khoá giữ | phát triển |  |


### 6.3 Các service Python

#### `requirements.txt` (7)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `openpyxl` | `==3.1.2` | `3.1.2` | Ghim đúng bản | chạy |  |
| `pandas` | `==2.2.2` | `2.2.2` | Ghim đúng bản | chạy |  |
| `psycopg2-binary` | `==2.9.9` | `2.9.9` | Ghim đúng bản | chạy |  |
| `python-dotenv` | `==1.0.1` | `1.0.1` | Ghim đúng bản | chạy |  |
| `requests` | `==2.31.0` | `2.31.0` | Ghim đúng bản | chạy |  |
| `schedule` | `==1.2.1` | `1.2.1` | Ghim đúng bản | chạy |  |
| `xlrd` | `==2.0.1` | `2.0.1` | Ghim đúng bản | chạy |  |

#### `services/adoption-intel/requirements.txt` (2)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `fastapi` | `==0.111.0` | `0.111.0` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.30.1` | `0.30.1` | Ghim đúng bản | chạy |  |

#### `services/ai-orchestrator/requirements.txt` (30)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `aiokafka` | `==0.14.0` | `0.14.0` | Ghim đúng bản | chạy |  |
| `asyncpg` | `==0.31.0` | `0.31.0` | Ghim đúng bản | chạy |  |
| `bcrypt` | `==5.0.0` | `5.0.0` | Ghim đúng bản | chạy |  |
| `cryptography` | `==48.0.0` | `48.0.0` | Ghim đúng bản | chạy |  |
| `email-validator` | `==2.3.0` | `2.3.0` | Ghim đúng bản | chạy |  |
| `fastapi` | `==0.136.3` | `0.136.3` | Ghim đúng bản | chạy |  |
| `httpx` | `==0.28.1` | `0.28.1` | Ghim đúng bản | chạy |  |
| `jinja2` | `==3.1.6` | `3.1.6` | Ghim đúng bản | chạy |  |
| `jsonschema` | `==4.26.0` | `4.26.0` | Ghim đúng bản | chạy |  |
| `neo4j` | `==5.25.0` | `5.25.0` | Ghim đúng bản | chạy |  |
| `numpy` | `==1.26.4` | `1.26.4` | Ghim đúng bản | chạy |  |
| `opentelemetry-api` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-exporter-otlp-proto-http` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-aiokafka` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-asyncpg` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-fastapi` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-httpx` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-sdk` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `pandas` | `==2.2.2` | `2.2.2` | Ghim đúng bản | chạy |  |
| `prometheus-fastapi-instrumentator` | `==7.1.0` | `7.1.0` | Ghim đúng bản | chạy |  |
| `pybreaker` | `==1.4.1` | `1.4.1` | Ghim đúng bản | chạy |  |
| `pydantic` | `==2.13.4` | `2.13.4` | Ghim đúng bản | chạy |  |
| `pyyaml` | `==6.0.3` | `6.0.3` | Ghim đúng bản | chạy |  |
| `redis` | `==8.0.0` | `8.0.0` | Ghim đúng bản | chạy |  |
| `reportlab` | `==4.2.5` | `4.2.5` | Ghim đúng bản | chạy |  |
| `scikit-learn` | `==1.8.0` | `1.8.0` | Ghim đúng bản | chạy |  |
| `structlog` | `==25.5.0` | `25.5.0` | Ghim đúng bản | chạy |  |
| `temporalio` | `==1.27.2` | `1.27.2` | Ghim đúng bản | chạy |  |
| `tenacity` | `==8.5.0` | `8.5.0` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.30.6` | `0.30.6` | Ghim đúng bản | chạy |  |

#### `services/data-pipeline/requirements.txt` (38)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `aiokafka` | `==0.14.0` | `0.14.0` | Ghim đúng bản | chạy |  |
| `asyncpg` | `==0.31.0` | `0.31.0` | Ghim đúng bản | chạy |  |
| `fastapi` | `==0.111.0` | `0.111.0` | Ghim đúng bản | chạy |  |
| `httpx` | `==0.28.1` | `0.28.1` | Ghim đúng bản | chạy |  |
| `jsonschema` | `==4.26.0` | `4.26.0` | Ghim đúng bản | chạy |  |
| `langdetect` | `==1.0.9` | `1.0.9` | Ghim đúng bản | chạy |  |
| `numpy` | `==1.26.4` | `1.26.4` | Ghim đúng bản | chạy |  |
| `odfpy` | `==1.4.1` | `1.4.1` | Ghim đúng bản | chạy |  |
| `openpyxl` | `==3.1.5` | `3.1.5` | Ghim đúng bản | chạy |  |
| `opentelemetry-api` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-exporter-otlp-proto-http` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-aiokafka` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-asyncpg` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-fastapi` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-httpx` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-sdk` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `pandas` | `==2.2.2` | `2.2.2` | Ghim đúng bản | chạy |  |
| `pdfplumber` | `==0.11.9` | `0.11.9` | Ghim đúng bản | chạy |  |
| `prometheus-fastapi-instrumentator` | `==7.1.0` | `7.1.0` | Ghim đúng bản | chạy |  |
| `pyarrow` | `==17.0.0` | `17.0.0` | Ghim đúng bản | chạy |  |
| `pybreaker` | `==1.4.1` | `1.4.1` | Ghim đúng bản | chạy |  |
| `pydantic` | `==2.13.4` | `2.13.4` | Ghim đúng bản | chạy |  |
| `pydantic-settings` | `==2.14.0` | `2.14.0` | Ghim đúng bản | chạy |  |
| `pypdf` | `==6.12.2` | `6.12.2` | Ghim đúng bản | chạy |  |
| `python-docx` | `==1.2.0` | `1.2.0` | Ghim đúng bản | chạy |  |
| `python-dotenv` | `==1.0.1` | `1.0.1` | Ghim đúng bản | chạy |  |
| `python-magic` | `==0.4.27` | `0.4.27` | Ghim đúng bản | chạy |  |
| `python-multipart` | `==0.0.30` | `0.0.30` | Ghim đúng bản | chạy |  |
| `rapidfuzz` | `==3.14.5` | `3.14.5` | Ghim đúng bản | chạy |  |
| `redis` | `==5.0.4` | `5.0.4` | Ghim đúng bản | chạy |  |
| `scikit-learn` | `==1.4.2` | `1.4.2` | Ghim đúng bản | chạy |  |
| `scipy` | `==1.13.0` | `1.13.0` | Ghim đúng bản | chạy |  |
| `sqlalchemy` | `==2.0.50` | `2.0.50` | Ghim đúng bản | chạy |  |
| `structlog` | `==24.1.0` | `24.1.0` | Ghim đúng bản | chạy |  |
| `tenacity` | `==8.5.0` | `8.5.0` | Ghim đúng bản | chạy |  |
| `unicodedata2` | `==15.1.0` | `15.1.0` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.48.0` | `0.48.0` | Ghim đúng bản | chạy |  |
| `xlrd` | `==2.0.1` | `2.0.1` | Ghim đúng bản | chạy |  |

#### `services/economics/requirements.txt` (2)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `fastapi` | `==0.111.0` | `0.111.0` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.30.1` | `0.30.1` | Ghim đúng bản | chạy |  |

#### `services/llm-gateway/requirements.txt` (16)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `asyncpg` | `==0.30.0` | `0.30.0` | Ghim đúng bản | chạy |  |
| `cryptography` | `==48.0.0` | `48.0.0` | Ghim đúng bản | chạy |  |
| `fastapi` | `==0.115.5` | `0.115.5` | Ghim đúng bản | chạy |  |
| `httpx` | `==0.27.2` | `0.27.2` | Ghim đúng bản | chạy |  |
| `jsonschema` | `==4.23.0` | `4.23.0` | Ghim đúng bản | chạy |  |
| `opentelemetry-api` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-exporter-otlp-proto-http` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-asyncpg` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-fastapi` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-httpx` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-sdk` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `prometheus-fastapi-instrumentator` | `==7.0.0` | `7.0.0` | Ghim đúng bản | chạy |  |
| `pydantic` | `==2.10.3` | `2.10.3` | Ghim đúng bản | chạy |  |
| `pydantic-settings` | `==2.6.1` | `2.6.1` | Ghim đúng bản | chạy |  |
| `structlog` | `==25.1.0` | `25.1.0` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.32.1` | `0.32.1` | Ghim đúng bản | chạy |  |

#### `services/notification-service/requirements.txt` (18)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `aiosmtplib` | `==3.0.1` | `3.0.1` | Ghim đúng bản | chạy |  |
| `asyncpg` | `==0.31.0` | `0.31.0` | Ghim đúng bản | chạy |  |
| `email-validator` | `==2.3.0` | `2.3.0` | Ghim đúng bản | chạy |  |
| `fastapi` | `==0.136.3` | `0.136.3` | Ghim đúng bản | chạy |  |
| `httpx` | `==0.28.1` | `0.28.1` | Ghim đúng bản | chạy |  |
| `jinja2` | `==3.1.6` | `3.1.6` | Ghim đúng bản | chạy |  |
| `opentelemetry-api` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-exporter-otlp-proto-http` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-asyncpg` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-fastapi` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-instrumentation-httpx` | `==0.49b2` | `0.49b2` | Ghim đúng bản | chạy |  |
| `opentelemetry-sdk` | `==1.28.2` | `1.28.2` | Ghim đúng bản | chạy |  |
| `prometheus-fastapi-instrumentator` | `==7.1.0` | `7.1.0` | Ghim đúng bản | chạy |  |
| `pydantic` | `==2.13.4` | `2.13.4` | Ghim đúng bản | chạy |  |
| `pydantic-settings` | `==2.14.1` | `2.14.1` | Ghim đúng bản | chạy |  |
| `structlog` | `==25.5.0` | `25.5.0` | Ghim đúng bản | chạy |  |
| `tenacity` | `==9.1.4` | `9.1.4` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.48.0` | `0.48.0` | Ghim đúng bản | chạy |  |

#### `services/process-mining/requirements.txt` (2)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `fastapi` | `==0.111.0` | `0.111.0` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.30.1` | `0.30.1` | Ghim đúng bản | chạy |  |

#### `services/workflow-engine/requirements.txt` (2)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `fastapi` | `==0.111.0` | `0.111.0` | Ghim đúng bản | chạy |  |
| `uvicorn` | `==0.30.1` | `0.30.1` | Ghim đúng bản | chạy |  |


### 6.4 Các service Java

**Đã gỡ khỏi dự án ngày 23/11/2026** ([BASE](BASE.md) D11, PR gỡ Java). Bảng dưới còn tới khi PR đó được gộp; sau đó mục này trống. Thư viện không ghi bản riêng do `spring-boot-starter-parent` quản (Spring Boot 3.2.x, [ADR-0027](ADR-0027.md)).

#### `services/api-gateway/pom.xml` (16)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `io.github.resilience4j:resilience4j-reactor` | `2.2.0` | `2.2.0` | Ghim đúng bản | chạy |  |
| `io.github.resilience4j:resilience4j-spring-boot3` | `2.2.0` | `2.2.0` | Ghim đúng bản | chạy |  |
| `io.jsonwebtoken:jjwt-api` | `0.13.0` | `0.13.0` | Ghim đúng bản | chạy |  |
| `io.jsonwebtoken:jjwt-impl` | `0.13.0` | `0.13.0` | Ghim đúng bản | chạy |  |
| `io.jsonwebtoken:jjwt-jackson` | `0.13.0` | `0.13.0` | Ghim đúng bản | chạy |  |
| `io.micrometer:micrometer-tracing-bridge-otel` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `io.opentelemetry:opentelemetry-exporter-otlp` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `net.logstash.logback:logstash-logback-encoder` | `9.0` | `9.0` | Ghim đúng bản | chạy |  |
| `org.postgresql:r2dbc-postgresql` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.projectlombok:lombok` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-actuator` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-data-r2dbc` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-data-redis-reactive` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-parent (parent)` | `3.2.12` | `3.2.12` | Ghim đúng bản | chạy | Quản phiên bản của các thư viện không ghi bản riêng |
| `org.springframework.cloud:spring-cloud-starter-gateway` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-test` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | phát triển |  |

#### `services/auth-service/pom.xml` (25)

| Thư viện | Khai báo | Bản đang dùng | Ghim | Dùng khi | Ghi chú |
|---|---|---|---|---|---|
| `io.github.resilience4j:resilience4j-spring-boot3` | `2.4.0` | `2.4.0` | Ghim đúng bản | chạy |  |
| `io.jsonwebtoken:jjwt-api` | `0.13.0` | `0.13.0` | Ghim đúng bản | chạy |  |
| `io.jsonwebtoken:jjwt-impl` | `0.13.0` | `0.13.0` | Ghim đúng bản | chạy |  |
| `io.jsonwebtoken:jjwt-jackson` | `0.13.0` | `0.13.0` | Ghim đúng bản | chạy |  |
| `io.micrometer:micrometer-tracing-bridge-otel` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `io.opentelemetry:opentelemetry-exporter-otlp` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `net.logstash.logback:logstash-logback-encoder` | `9.0` | `9.0` | Ghim đúng bản | chạy |  |
| `org.flywaydb:flyway-core` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.postgresql:postgresql` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.projectlombok:lombok` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springdoc:springdoc-openapi-starter-webmvc-ui` | `2.5.0` | `2.5.0` | Ghim đúng bản | chạy |  |
| `org.springframework.boot:spring-boot-starter-actuator` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-aop` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-data-jpa` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-data-redis` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-mail` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-parent (parent)` | `3.2.12` | `3.2.12` | Ghim đúng bản | chạy | Quản phiên bản của các thư viện không ghi bản riêng |
| `org.springframework.boot:spring-boot-starter-security` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-validation` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-web` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | chạy |  |
| `org.springframework.boot:spring-boot-starter-test` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | phát triển |  |
| `org.springframework.security:spring-security-test` | `theo spring-boot-starter-parent 3.2.12` | `3.2.12` | Tệp khoá giữ | phát triển |  |
| `org.testcontainers:junit-jupiter` | `1.21.4` | `1.21.4` | Ghim đúng bản | phát triển |  |
| `org.testcontainers:postgresql` | `1.21.4` | `1.21.4` | Ghim đúng bản | phát triển |  |
| `org.testcontainers:testcontainers` | `1.21.4` | `1.21.4` | Ghim đúng bản | phát triển |  |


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
| Python (`pip-audit`) | 6/9 tệp requirements có lỗ hổng | `pypdf` 6.12.2 ở data-pipeline (hàng chục CVE, vá ở 6.21.4). `cryptography` 48.0.0 ở llm-gateway và ai-orchestrator (vá ở 48.0.1 / 50.0.0). `opentelemetry-api` 1.28.2 ở bốn service (vá ở 1.45.2, nhưng bản 1.28 đang ghim theo [ADR-0028](ADR-0028.md)). Còn `pyarrow`, `scikit-learn`, `python-multipart`, `pydantic-settings`, `aiosmtplib`, `requests`, `python-dotenv` |

Các mục này cần một đợt vá theo mục 8, ưu tiên `next` (nghiêm trọng) và các service đang chạy.

Maven và ảnh container chưa có bước quét trong CI. Maven dựa vào cảnh báo Dependabot. Ảnh container cần một máy quét ảnh, ví dụ Trivy; làm khi dựng bản triển khai production (B7).

## 8. Xử lý một lỗ hổng

Lỗ hổng trong thư viện xử lý như một lỗi theo [TEST-DEFECT](TEST-DEFECT.md), nhãn `type:bug` cộng `security`. Thời hạn tính từ lúc biết tin. Đây là đề xuất, chờ Product Owner duyệt:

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

| Lúc | Người thực hiện | Lý do | Bản ghi tài liệu | Thay đổi |
|---|---|---|---|---|
| 2026-11-23 23:02 | Kaori | VERSIONS: sổ phiên bản ngôn ngữ, công cụ, thư viện, ảnh container, GitHub Actions; quét lỗ hổng định kỳ; mốc đầu tiên. BASE D11: gỡ Java khỏi dự án | CHG-0023 | mốc đầu tiên: 273 mục |


Cập nhật định kỳ, ngoài vá lỗ hổng:

- Hằng tuần: xem và merge PR của Dependabot. PR nào đổi phiên bản thì bước G11 của CI đỏ cho tới khi có người chạy `kdocs sync -m "Dependabot: <gói> <cũ> → <mới>"` trên nhánh đó và đẩy lên: đó là chỗ lần nâng bản được ghi vào nhật ký.
- Hằng tháng: xem mục 3. Ghim dần những gì còn trôi.
- Hằng quý: xem bản ngôn ngữ ở mục 2 (Rust, Python, Node, Java, PostgreSQL) so với lịch hết hỗ trợ của từng bản, và lên kế hoạch nâng trước khi bản đang dùng hết hỗ trợ.
