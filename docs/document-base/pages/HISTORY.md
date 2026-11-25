---
code: HISTORY
title: "Nhật ký thay đổi"
doc_type: governance
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/governance/HISTORY.md
hash: sha256:5faf2fd5bcde6d09ef34a6b97123c9e0f2156e77f607101ad3ac9a47529674da
---

# Nhật ký thay đổi

Mỗi lần nguồn của bộ tài liệu đổi và được ghi bằng lệnh `sync` hoặc `approve` là một bản ghi CHG. Nhật ký chỉ ghi thêm; mỗi bản ghi mang băm của bản ghi trước, nên sửa hay xoá một bản ghi cũ sẽ bị lệnh `check` phát hiện.

| Mã | Lúc | Người thực hiện | Nội dung | Tài liệu đổi phiên bản |
|---|---|---|---|---|
| CHG-0041 | 2026-11-25 11:12 | Kaori | PLAN-B63: kế hoạch B6.3 (API nhóm P0, 6 PR) qua bốn lượt rà độc lập; BASE thêm D22–D25 (PO chốt 25/11), T-22 bổ sung, 12.5 B6.3/B6.8, 12.6 C người duyệt chưa từng được mời | BASE 0.21.0→0.22.0, PLAN-B63 ∅→0.1.0 |
| CHG-0040 | 2026-11-24 12:33 | Kaori | B6.1b: viết lại IDENTITY, ORG, PLATFORM theo nền Rust (trạng thái theo _SCHEMA: có API chưa có màn = Một phần); D18–D21 vào phân hệ; messages.json 154 mục có tiếng Anh; ERR-LOG thêm 16 mã Rust; BASE thêm T-22 (D21 chưa ép trong mã), D16/D17/12.4 đã duyệt. Đã qua hai lượt rà độc lập | API 0.3.0→0.4.0, API-IDENTITY 0.1.0→0.2.0, API-ORG 0.1.0→0.2.0, API-PLATFORM 0.1.0→0.2.0, BA-REVIEW 0.5.0→0.6.0, BASE 0.20.0→0.21.0, BRD 0.6.0→0.7.0, DOMAIN 0.1.0→0.2.0 … (+20) |
| CHG-0039 | 2026-11-24 12:08 | Kaori | BASE 12.6 thiết kế bảo mật B6 (đã qua rà độc lập, sửa 4 lỗi mức cao: origin riêng mỗi cổng, cookie __Host- theo kênh vào, khôi phục tài khoản theo bảng trạng thái và password_origin, ân hạn làm mới ở chế độ cookie); quyết định D18–D21; ma trận vai 12.4 bổ sung; TEST-SEC 23 ca B6-SEC | BASE 0.19.0→0.20.0, TEST-SEC 0.1.0→0.2.0 |
| CHG-0038 | 2026-11-24 11:50 | Kaori | BASE mục 12 (B6: đối chiếu yêu cầu và kế hoạch), quyết định D12–D17; SRS-CONSENT sửa ba chỗ lệch (gộp sau #517) | BASE 0.18.0→0.19.0, SRS-CONSENT 0.3.0→0.4.0 |
| CHG-0037 | 2026-11-24 10:48 | Kaori | Vá bảo mật Rust: jsonwebtoken 12.0.0 (GHSA-h395-gr6q-cpjc, không kéo crypto-bigint 0.5), MSRV workspace 1.85 → 1.88 | REBUILD-RUST 0.12.0→0.13.0, VERSIONS 0.10.0→0.11.0 |
| CHG-0036 | 2026-11-24 10:25 | Kaori | Vá bảo mật Rust: jsonwebtoken 10.4.0 (GHSA-h395-gr6q-cpjc), rust_crypto (gộp sau B7) | VERSIONS 0.9.0→0.10.0 |
| CHG-0035 | 2026-11-24 10:24 | Kaori | BASE B7 môi trường máy lập trình: docker-compose.kaori.yml, CI compose-smoke (gộp sau B5b) | ARCH 0.7.0→0.8.0, VERSIONS 0.8.0→0.9.0 |
| CHG-0034 | 2026-11-24 08:37 | Kaori | BASE B5b lệnh tools/new-module: sinh module từ chính module mẫu, đăng ký vào kaori-server, khung tài liệu; CI sinh thử một module; khuôn trang frontend chuyển sang B6 | BASE 0.17.0→0.18.0 |
| CHG-0033 | 2026-11-24 08:35 | Kaori | BASE B5a bộ dựng module: trait Module, ModuleRoutes, ModuleState chỉ có Db tenant_only, sổ đăng ký kiểm quy ước, ghép migration và gỡ module có khai báo, danh mục quyền, testkit ba lớp canh N3, module mẫu sample; Dockerfile dựng được (gộp sau hai PR vá bảo mật) | ARCH 0.6.0→0.7.0, BASE 0.16.0→0.17.0, ERR-LOG 0.13.0→0.14.0, REBUILD-RUST 0.11.0→0.12.0, VERSIONS 0.7.0→0.8.0 |
| CHG-0032 | 2026-11-24 08:30 | Kaori | Vá bảo mật Python: OTel 1.45.2/0.66b2 cả bộ, cryptography 50.0.0, pyarrow 23.0.1, pypdf 6.21.4, scikit-learn 1.5.0, aiosmtplib 5.1.2, pydantic-settings 2.14.2, python-dotenv 1.2.2, python-multipart 0.0.31, requests 2.34.2 (gộp sau vá npm) | VERSIONS 0.6.0→0.7.0 |
| CHG-0031 | 2026-11-24 08:24 | Kaori | Vá bảo mật frontend: ghim chính xác Next.js 16.4.6, React 19.3.1 | VERSIONS 0.5.0→0.6.0 |
| CHG-0030 | 2026-11-24 08:23 | Kaori | Vá bảo mật frontend: Next.js 16.4.6, React 19.3.1, axios 1.20+, sửa phụ thuộc gián tiếp; gỡ xlsx (không có bản vá) cùng mã chết lib/parse-spreadsheet.ts | VERSIONS 0.4.0→0.5.0 |
| CHG-0029 | 2026-11-24 05:47 | Kaori | BASE B4d sửa theo hai lượt rà soát: chống trùng chỉ khi việc còn sống (việc lỗi bị thay), giới hạn kích thước việc, lỗi lệch tenant lớp internal, chặn việc platform.* từ giao dịch tenant, lý do lỗi không mang dữ liệu khách, việc còn nợ (hạn mức theo tenant, hạn lưu việc lỗi) | BASE 0.15.0→0.16.0, ERR-LOG 0.12.0→0.13.0 |
| CHG-0028 | 2026-11-24 05:18 | Kaori | BASE B4d: hàng đợi sự kiện trong Postgres thay Kafka và ZooKeeper (sự kiện có kiểu, phát cùng giao dịch, chống trùng, mã thuê, trang quản trị hàng đợi); ADR-0017 bị thay bởi R3 | ADR-0017 0.1.0→0.2.0, ARCH 0.5.0→0.6.0, BASE 0.14.0→0.15.0, ERR-LOG 0.11.0→0.12.0, REBUILD-RUST 0.10.0→0.11.0 |
| CHG-0027 | 2026-11-24 05:09 | Kaori | BASE B4c lớp biên API: /api/v1, đặc tả công khai không có vùng quản trị, giới hạn tần suất theo IP (ba nhóm, IPv6 /64, trần bảng, X-Forwarded-For nhiều dòng, số proxy bắt buộc ở production), header bảo mật, CORS; còn nợ khoá tạm tài khoản | ARCH 0.4.0→0.5.0, BASE 0.13.0→0.14.0, ERR-LOG 0.10.0→0.11.0, SEC 0.4.0→0.5.0, VULN 0.1.0→0.2.0 |
| CHG-0026 | 2026-11-23 23:08 | Kaori | VERSIONS: bỏ mục Java và Maven sau khi gỡ Java | VERSIONS 0.3.0→0.4.0 |
| CHG-0025 | 2026-11-23 23:07 | Kaori | Gỡ Java khỏi dự án (BASE D11): auth-service, api-gateway, Kafka, ZooKeeper, kafka-ui; nguồn yêu cầu BA trỏ sang mã Rust hoặc lịch sử git | API 0.2.0→0.3.0, BRD 0.5.0→0.6.0, FDD-DECISION 0.2.0→0.3.0, FDD-IDENTITY 0.3.0→0.4.0, FDD-ORG 0.2.0→0.3.0, FDD-PLATFORM 0.3.0→0.4.0, PLAN 0.3.0→0.4.0, PRD-DECISION 0.1.0→0.2.0 … (+7) |
| CHG-0024 | 2026-11-23 23:06 | Kaori | VERSIONS: Product Owner duyệt thời hạn xử lý lỗ hổng | VERSIONS 0.1.0→0.2.0 |
| CHG-0023 | 2026-11-23 23:02 | Kaori | VERSIONS: sổ phiên bản ngôn ngữ, công cụ, thư viện, ảnh container, GitHub Actions; quét lỗ hổng định kỳ; mốc đầu tiên. BASE D11: gỡ Java khỏi dự án | BASE 0.12.0→0.13.0, SEC 0.3.0→0.4.0, VERSIONS ∅→0.1.0 |
| CHG-0022 | 2026-11-23 22:41 | Kaori | BASE B4b sửa theo hai lượt rà soát: kiểm hợp đồng thêm tham số truy vấn, Content-Type, 401; ghi chú nội bộ không lên đặc tả | BASE 0.11.0→0.12.0, REBUILD-RUST 0.8.0→0.9.0 |
| CHG-0021 | 2026-11-23 22:00 | Kaori | BASE B4b: đặc tả OpenAPI tại /openapi.json, kiểu TypeScript, kiểm hợp đồng trong kiểm thử | BASE 0.10.0→0.11.0, REBUILD-RUST 0.7.0→0.8.0 |
| CHG-0020 | 2026-11-23 18:13 | Kaori | B4a sửa theo hai lượt rà soát: chống gửi trùng kiểm phiên, theo pháp nhân, không chạy lại khi không rõ kết quả; khoá trong Postgres | ARCH 0.3.0→0.4.0, BASE 0.9.0→0.10.0, ERR-LOG 0.9.0→0.10.0, SEC 0.2.0→0.3.0 |
| CHG-0019 | 2026-11-23 17:58 | Kaori | BASE B4a: phong bì, phân trang con trỏ, chống gửi trùng, tiện ích nhật ký | BASE 0.8.0→0.9.0, ERR-LOG 0.8.0→0.9.0 |
| CHG-0018 | 2026-11-23 17:35 | Kaori | TEST-DEFECT v2: vòng đời lỗi 3 lớp, NEED_INFO, CANNOT_REPRODUCE tách khỏi REJECTED, DEFERRED, điều kiện bàn giao và đóng, mức độ tách độ ưu tiên; mẫu issue Báo lỗi | TEST-DEFECT 0.1.0→0.2.0 |
| CHG-0017 | 2026-11-23 17:29 | Kaori | BASE D10: nhân viên chỉ đặt lại mật khẩu cho tài khoản đã bật MFA (PO chọn) | BASE 0.7.0→0.8.0, ERR-LOG 0.7.0→0.8.0 |
| CHG-0016 | 2026-11-23 17:12 | Kaori | BASE B3: sửa theo hai lượt rà soát (chiếm lời mời, phát lại lời mời, bootstrap an toàn, quản lý cuối cùng); câu hỏi PO về đặt lại mật khẩu | BASE 0.6.0→0.7.0, ERR-LOG 0.6.0→0.7.0 |
| CHG-0015 | 2026-11-23 16:48 | Kaori | BASE B3: đưa doanh nghiệp vào dùng (kaori-admin), N1 chạy trọn bằng API, mã lỗi mới | BASE 0.5.0→0.6.0, ERR-LOG 0.5.0→0.6.0 |
| CHG-0014 | 2026-11-23 15:50 | Kaori | PO chốt D2, D3; D7 khoá MFA nền tảng, D8 tách tài khoản DB quản trị (mig 0155), D9 MFA mọi nhân viên + gán workspace | BASE 0.4.0→0.5.0, CR 0.6.0→0.7.0, REBUILD-RUST 0.6.0→0.7.0, SEC 0.1.0→0.2.0 |
| CHG-0013 | 2026-11-23 11:49 | Kaori | BASE B2: sửa theo hai lượt rà soát (search_path, phiên bản quyền, không lộ tài khoản khi khoá, trần argon2, MFA cần mật khẩu) | BASE 0.3.0→0.4.0, ERR-LOG 0.4.0→0.5.0 |
| CHG-0012 | 2026-11-23 11:01 | Kaori | BASE B2: kaori-auth, kaori-http, migration 0154; mã lỗi xác thực ở ERR-LOG mục 9 | BASE 0.2.0→0.3.0, ERR-LOG 0.3.0→0.4.0, REBUILD-RUST 0.5.0→0.6.0 |
| CHG-0011 | 2026-11-23 00:28 | Kaori (Claude) | BASE: B1 xong (schema lõi 0153, lệnh migrate) | BASE 0.1.0→0.2.0 |
| CHG-0010 | 2026-11-23 00:21 | Kaori (Claude) | CR-011: kế hoạch nền dựng module (BASE); thứ tự S1–S7 thay bằng nền + module theo nhu cầu khách | BASE ∅→0.1.0, CR 0.5.0→0.6.0, HOME 0.5.0→0.6.0, REBUILD-RUST 0.4.0→0.5.0 |
| CHG-0009 | 2026-11-22 23:55 | Kaori (Claude) | CR-010 bước 1–2 xong (kaori-db, hàng đợi Postgres, PR #461); GAP-039 ghi bốn chỗ lớp truy cập dữ liệu còn dựa vào kỷ luật | BA-REVIEW 0.4.0→0.5.0, GAPS 0.4.0→0.5.0, PLAN-GAPS 0.3.0→0.4.0 |
| CHG-0008 | 2026-11-22 23:26 | Kaori (Claude) | CR-010 đã duyệt: thứ tự thực hiện (PLAN-GAPS mục 5); dọn chữ 'hoãn' còn sót về phần phân tích (REBUILD-RUST, GAP-022, R-02, ANALYSIS) | BRD 0.4.0→0.5.0, CR 0.4.0→0.5.0, FDD-ANALYSIS 0.4.0→0.5.0, GAPS 0.3.0→0.4.0, PLAN-GAPS 0.2.0→0.3.0, RAID 0.3.0→0.4.0, REBUILD-RUST 0.3.0→0.4.0 |
| CHG-0007 | 2026-11-22 23:08 | Kaori (Claude) | Sửa theo rà soát doc-consistency-reviewer (ngày CR-008/009, kế hoạch Rust theo CR-009, số liệu lệch mã, câu hỏi đã có lời, pháp lý, quy tắc trùng, truy vết BRD, ADR-0043/0044, GAP-034); CR-010: BRD đối chiếu xu hướng tới 2030 và 2045 (TRENDS), BR-016..BR-020, GAP-035..GAP-038 | ADR-0010 0.1.0→0.2.0, ADR-0016 0.1.0→0.2.0, ADR-0038 0.1.0→0.2.0, ADR-0043 ∅→0.1.0, ADR-0044 ∅→0.1.0, ARCH 0.2.0→0.3.0, BA-REVIEW 0.3.0→0.4.0, BRD 0.3.0→0.4.0 … (+26) |
| CHG-0006 | 2026-11-22 22:54 | Kaori (Claude) | CR-008: chốt A1–A5 (Tokyo + Osaka, ECS Fargate, Qwen GPU, Secrets Manager, mục tiêu khôi phục theo loại sự cố); CR-009: kế hoạch GAP-020, GAP-022, GAP-031 (PLAN-GAPS), sửa sổ quy tắc ràng buộc, thêm GAP-033 và R-08 | ARCH 0.1.0→0.2.0, BA-REVIEW 0.2.0→0.3.0, BRD 0.2.0→0.3.0, CR 0.2.0→0.3.0, DEPLOY-AWS 0.1.0→0.2.0, FDD-ANALYSIS 0.2.0→0.3.0, GAPS 0.1.0→0.2.0, GLOSSARY 0.4.0→0.5.0 … (+5) |
| CHG-0005 | 2026-11-22 22:43 | Kaori (Claude) | CR-007: đồng ý chính sách trước khi có tài khoản (SRS-CONSENT, LEGAL, POLICY-TERMS, POLICY-PRIVACY); sổ khoảng trống và giải pháp GAPS (32 mục); bộ agent rà soát | AGENT-OPS 0.1.1→0.2.0, BA-REVIEW 0.1.1→0.2.0, BRD 0.1.1→0.2.0, CR 0.1.0→0.2.0, FDD-AI 0.1.1→0.2.0, FDD-ANALYSIS 0.1.1→0.2.0, FDD-COMPLIANCE 0.1.1→0.2.0, FDD-CUSTOMER 0.1.1→0.2.0 … (+20) |
| CHG-0004 | 2026-11-22 22:18 | Kaori (Claude) | Đổi mã trang nền móng sản phẩm từ PRN sang PRINCIPLES (PRN là tên thiết bị dành riêng của Windows) | AGENT-OPS 0.1.0→0.1.1, BA-REVIEW 0.1.0→0.1.1, BRD 0.1.0→0.1.1, FDD-AI 0.1.0→0.1.1, FDD-ANALYSIS 0.1.0→0.1.1, FDD-COMPLIANCE 0.1.0→0.1.1, FDD-CUSTOMER 0.1.0→0.1.1, FDD-DATA 0.1.0→0.1.1 … (+11) |
| CHG-0003 | 2026-11-22 22:17 | Kaori (Claude) | CR-004, CR-006: bộ tài liệu đầy đủ (PRN, BRD, FDD/PRD/SRD/ENT/API/TC cho 11 phân hệ, UC, RTM, kiểm thử, an ninh, triển khai) và kiến trúc sẵn sàng cho cloud | AGENT-OPS ∅→0.1.0, API 0.1.0→0.2.0, API-AI ∅→0.1.0, API-ANALYSIS ∅→0.1.0, API-COMPLIANCE ∅→0.1.0, API-CUSTOMER ∅→0.1.0, API-DATA ∅→0.1.0, API-DECISION ∅→0.1.0 … (+99) |
| CHG-0002 | 2026-11-22 18:34 | Kaori (Claude) | Thêm DEPLOY-AWS và ERR-LOG; chốt R1–R5; bổ sung thuật ngữ AWS | DEPLOY-AWS ∅→0.1.0, ERR-LOG ∅→0.1.0, GLOSSARY 0.1.0→0.2.0, HOME 0.1.0→0.2.0, REBUILD-RUST 0.1.0→0.2.0 |
| CHG-0001 | 2026-11-22 18:13 | Kaori (Claude) | Dựng bộ tài liệu kdocs: khung, sổ sinh từ code, thuật ngữ, 41 ADR, kế hoạch Rust | ADR ∅→0.1.0, ADR-0001 ∅→0.1.0, ADR-0002 ∅→0.1.0, ADR-0003 ∅→0.1.0, ADR-0004 ∅→0.1.0, ADR-0005 ∅→0.1.0, ADR-0006 ∅→0.1.0, ADR-0007 ∅→0.1.0 … (+46) |