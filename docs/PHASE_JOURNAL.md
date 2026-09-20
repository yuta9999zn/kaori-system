# PHASE_JOURNAL — Nhật ký giai đoạn "Road to Production"

> Nếp làm việc (chốt 11/08/2026): xong mỗi giai đoạn PHẢI có một entry gồm
> **(1) Nhật ký** — làm gì, merge gì, bài học/bẫy; **(2) Phương hướng** —
> đầu việc giai đoạn sau theo thứ tự ưu tiên; **(3) Tiêu chuẩn** —
> acceptance criteria đo được + gate bắt buộc. Entry commit cùng PR cuối
> của giai đoạn (hoặc PR đầu giai đoạn sau).

---

## GĐ0 — Dọn nhà & vá lỗi test khách lộ ra (11/08/2026, 1 ngày)

### 1. Nhật ký

**Bối cảnh:** test đóng vai khách hàng doanh nghiệp bằng dữ liệu Kaggle
(Superstore 9.800 đơn + Telco churn 7.043 khách) đi trọn chuỗi
upload → schema → clean → scorecard → 6 template phân tích → dashboard →
chat RAG. Chuỗi giá trị chạy thật end-to-end, lộ ra 8 finding.

**Đã ship (main = `3a3231d`):**
- **PR #426** — RE-CORE bộ hồ sơ gọi vốn (mig 145) + DocSage RAG wired.
- **PR #423** — JA/KO/ZH parity (5 ngôn ngữ × 8.563 key) + budget cap USD
  cho external LLM.
- **PR #430** — 6 bản vá hardening (TDD, 9 test mới):
  run mồ côi (spawn strong-ref + CancelledError release + watchdog sweep) ·
  Kafka emit có trần `KAFKA_EMIT_TIMEOUT_S` · knob `NARRATIVE_TIMEOUT_S`
  (pilot 180s) · language_dictionary v1.4 (+9 canonical EN retail/geo) ·
  audit K-6 hết mất dòng (FORCE RLS cần GUC trong txn) · chat hết hops có
  lượt LLM tổng hợp cuối.
- Verify sống sau rebuild: watchdog cứu đúng run mồ côi lúc startup,
  nhận xét AI về đầy đủ, 0 `audit.write_failed`.

**Bài học / bẫy (đắt tiền — đừng lặp lại):**
1. **Stacked-PR base**: #428 base vào nhánh RAG chứ không phải main —
   "MERGED" mà main không nhận gì. Sau mọi merge PHẢI verify
   `git ls-tree origin/main` thấy file thật, và check `baseRefName`
   trước khi merge.
2. **`asyncio.create_task` trần** = nguồn run mồ côi (event loop chỉ giữ
   weak ref). Mọi fire-and-forget từ nay dùng `shared/tasks.spawn`.
3. **FORCE RLS + raw pool**: mọi bảng FORCE RLS phải ghi qua conn +
   transaction + `set_config('app.enterprise_id', …, true)`.
4. **Gate local khi GH quota hết** (bổ sung công thức auth-service IT):
   mount CẢ REPO + `-v /var/run/docker.sock:/var/run/docker.sock` +
   `TESTCONTAINERS_RYUK_DISABLED=true` +
   `TESTCONTAINERS_HOST_OVERRIDE=host.docker.internal`.
5. **Docker Desktop OOM**: không chạy container build/test nặng song song
   với stack 19 container; luôn `--memory 3g` + tuần tự. Backend treo →
   kill `com.docker.backend` cũ (check StartTime) + `wsl --shutdown`.
6. **Eligibility template phải hỏi `?run_id=`** (server-side profile từ
   Silver thật) — đừng tự truyền detected_types.

### 2. Phương hướng GĐ1 (2–4 tuần) — thứ tự đã chốt với anh

1. **GĐ1a — khép 2 finding nhẹ còn lại** (finding #7, #8).
2. **GĐ1b — module Nhận định tình trạng doanh nghiệp** (maturity
   assessment) — hình hài đã chốt: *bản đồ sức khoẻ từ dữ liệu thật*
   (Python chấm 5 trục, LLM chỉ viết nhận định từ số đã tính).
3. **GĐ1c — churn ML thật + backtest** trên Telco (có nhãn) — thay
   heuristic RFM bằng model đo được độ chính xác.
4. **GĐ1d — nối kết quả phân tích số vào KB/RAG** — chat trích dẫn được
   "doanh thu Q3 giảm 12% (nguồn: phân tích 11/08)".
5. **GĐ1e — báo cáo PDF định kỳ** qua Stage 10.

### 3. Tiêu chuẩn GĐ1 (acceptance criteria)

**Chung (mọi PR của GĐ1):**
- TDD bắt buộc: test fail trước, xanh sau; suite 4 service không đỏ.
- Gate local đầy đủ theo diff-map trước khi merge (GH quota không phải
  lý do bỏ gate).
- Drift artefacts đồng bộ trong cùng PR: openapi (regen fastapi
  0.136.3) + FE types + schema_snapshot + RouteConfig(+Test) khi thêm
  endpoint/migration.
- Không hardcode: ngưỡng qua env `KAORI_*`/bảng config; kiến thức từ DB.
- K-21: bảng mới `gen_uuid_v7()` PK; K-1 RLS + admin_bypass policy.

**GĐ1a:** scorecard trả đủ 7/7 chiều (chiều nào không áp dụng phải nói
lý do, không im lặng null); message quality hết mojibake (UTF-8 đúng ở
API + UI); summary_stats không thống kê cột định danh (ref/mã KH/postal
code) — kiểm bằng chính file Superstore.

**GĐ1b:** chấm được ≥5 trục từ dữ liệu thật của tenant Đồng Xanh; trục
thiếu dữ liệu phải ghi "chưa đủ dữ liệu" kèm cách bổ sung (tinh thần
|OR|, K-3 không bịa); narrative sinh qua llm-gateway (K-3) chỉ từ số đã
tính; có lịch sử theo kỳ; màn P2 hiển thị 5 trục + giai đoạn + gợi ý;
i18n đủ 5 ngôn ngữ.

**GĐ1c:** model churn đo được (train/test split theo thời gian), báo
cáo backtest so heuristic RFM vs ML (accuracy/precision/recall/AUC);
chỉ thay RFM khi thắng có ý nghĩa; kết quả giải thích được cho SME
(ngôn ngữ kinh doanh, tenet 7).

**GĐ1d:** sau mỗi analysis run `done`, số liệu chốt (trend, churn count,
anomaly) được ghi vào KB có nguồn + ngày; chat trả lời có citation tới
analysis run; không nhân bản KB khi re-run (idempotent theo run_id).

**GĐ1e:** xuất được PDF một báo cáo phân tích (số + nhận định + biểu
đồ tĩnh) qua đường Stage 10; lên lịch gửi email qua notification-service.

---

## GĐ1 — Khép kín giá trị cho khách (11/08/2026, 1 ngày)

### 1. Nhật ký

**Đã ship (PR #431 → #436):**
- **GĐ1a** — scorecard chấm đủ 7 chiều (vocab align + purpose fallback +
  `DIM_NOT_APPLICABLE` nói lý do); `summary_stats` loại cột định danh.
  *Đính chính: "mojibake" trong báo cáo 8-finding là **báo động giả** —
  DB lưu UTF-8 chuẩn, lỗi ở console cp1252 lúc soi.*
- **GĐ1b** — module **Nhận định tình trạng doanh nghiệp** (mig 146):
  Python chấm 5 trục từ dữ liệu thật, LLM chỉ viết nhận định, gợi ý do
  Python sinh; API + màn `/p2/maturity` + lịch sử kỳ. Verify sống Đồng
  Xanh: stage *tăng trưởng*, revenue 90.8 · customer 44.8 ·
  data_quality 88.9 · knowledge 20 · operations 30.8.
- **GĐ1c** — churn ML + **backtest theo thời gian** (train T1 = max−2H,
  test T2 = max−H); chỉ thay RFM khi thắng ≥ `KAORI_CHURN_ML_MIN_EDGE`.
- **GĐ1d** — kết quả phân tích chảy vào KB (tier-4, id ổn định theo
  tenant × template nên re-run **cập nhật** chứ không nhân bản) + chat
  tool `search_business_knowledge` trả về trích dẫn.
- **GĐ1e** — xuất **PDF tiếng Việt** (số + nhận định + biểu đồ +
  disclosure K-24), endpoint `/reports/{id}/export.pdf`.

**Phát hiện lớn nhất — không phải bug kỹ thuật mà là vấn đề sản phẩm:**
backtest trên dữ liệu thật cho **AUC 0.51 cho cả RFM lẫn ML** — ngang
tung đồng xu. Nghĩa là nhãn *"219 khách nguy cơ CAO"* hệ thống vẫn khoe
**không có sức dự báo**; khách tin vào đó là hành động sai. Vá theo
|OR| + K-3: cờ `trustworthy` + `trust_note` tiếng người gắn ngay khối
tóm tắt, banner cảnh báo trên 2 màn, và cảnh báo đó **đi trọn đường**
sang KB rồi tới câu trả lời của chat. Đây là loại lỗi "đúng kết quả,
sai tầng" — chỉ lộ khi chạy dữ liệu thật, không test nào bắt được.

**Bài học / bẫy:**
1. **Nhìn tận mắt sản phẩm cuối.** PDF có 2 lỗi (dict Python thô, tiêu
   đề tiếng Anh) mà 12 test xanh không bắt; mở file trên trình duyệt
   mới thấy. Cùng loại với 3 lỗi dashboard 04/08.
2. **Vòng reload vô hạn ở `/login`**: token thối + redirect vô điều kiện
   không dọn token, ở **cả 3 tầng API của FE** — sửa 1 tầng là thiếu.
   Chẩn đoán bằng `performance.now()` (uptime luôn 0-1s) + network log;
   console bị extension ví crypto spam che hết.
3. **Ổ C đầy 1.2 GB** vì `docker_data.vhdx` 44 GB nằm nhầm ổ C. Dọn
   `builder prune` + `image prune` + Temp + cache = 5.6 GB, nhưng vhdx
   **không tự co** — cần compact (admin) hoặc dời sang D.
4. **Build image phải TUẦN TỰ** — build 3 image song song làm Docker
   Desktop OOM chết distro lần 2 trong ngày.
5. Chat có KB nhưng **không có tool đọc KB** — ghi vào kho mà không có
   đường lấy ra thì tính năng bằng không. Luôn kiểm cả hai đầu.

### 2. Phương hướng GĐ2 — Production hoá (4–8 tuần)

1. **Secrets thật**: Vault production mode (hiện dev-mode;
   `POSTGRES_PASSWORD` còn placeholder, `KAORI_MFA_KEY` chưa set) — K-18.
2. **Deploy cloud**: dùng deploy kit A1 (nhánh
   `feat/a1-selfcontained-deploy-prep` chưa merge) → VM GPU hoặc EKS;
   TLS + domain + CI/CD tự deploy.
3. **Vận hành**: backup Postgres/MinIO + kịch bản khôi phục có diễn tập,
   alert Prometheus (kể cả DLQ), Sentry, uptime monitor.
4. **LLM đủ nhanh**: GPU cho Qwen 14B hoặc bật vendor qua consent;
   pre-warm model lúc khởi động.
5. **Nợ từ GĐ1e — lịch gửi báo cáo định kỳ**: cần scheduler nên xếp vào
   nhóm hạ tầng GĐ2 thay vì làm nửa vời (bảng `report_schedules` +
   worker loop kiểu `analysis watchdog`, hoặc Temporal đã có sẵn worker).
6. **Kinh doanh**: onboarding tự phục vụ + billing thật theo quota.

### 3. Tiêu chuẩn GĐ2 (acceptance criteria)

- **Secrets**: production profile khởi động FAIL nếu thiếu Vault (không
  im lặng rơi về env); rotate được ít nhất 1 khoá mà không downtime.
- **Deploy**: một lệnh/pipeline dựng lại toàn stack trên máy trắng; có
  runbook ghi rõ thời gian dựng + cách rollback.
- **Backup**: khôi phục thử THÀNH CÔNG từ bản backup vào DB trắng, có
  ghi lại RPO/RTO đo được — không chỉ "đã cấu hình backup".
- **Alert**: mỗi cảnh báo có người nhận + ngưỡng + việc cần làm; thử
  bắn 1 cảnh báo thật đến đích.
- **LLM**: đo thời gian sinh nhận xét p50/p95 sau khi lên GPU/vendor;
  bỏ được knob `NARRATIVE_TIMEOUT_S=180` của máy pilot.
- **Lịch báo cáo**: đặt lịch → đến hạn tự sinh + gửi email kèm link PDF;
  chạy lại không gửi trùng (idempotent theo kỳ).
- **Chung**: giữ nguyên kỷ luật GĐ0/GĐ1 — TDD, gate local đầy đủ, drift
  artefacts cùng PR, verify sống trên UI/file thật trước khi tuyên bố xong.

---

## GĐ1f + Khảo sát toàn cảnh 03/09/2026 (GĐ1f ship 11/08; khảo sát + tab "Về Kaori" 03/09)

### 1. Nhật ký

**GĐ1f (PR #438, main `6cfbada`)** — màn Sức khoẻ DN dựng đủ theo thiết kế
(vòng điểm, 5 thẻ có delta + sparkline, doanh thu, phân nhóm khách, so sánh
ngành có ngưỡng `KAORI_BENCHMARK_MIN_TENANTS`, cảnh báo sinh từ số thật);
mig 147; vá 7 query thiếu filter tenant tường minh (K-1). Kèm fix
`_detect_encoding` chặn mọi codec multi-byte (charset_normalizer 3.5.0
đoán cp932 làm CI đỏ dù local xanh).

**Đợt thử chân dung nhà phân phối 15/08** (Online Retail II, 1,07 triệu
dòng) — churn AUC 0,79 `trustworthy: true`: cờ tin cậy GĐ1c đúng cả hai
chiều. Lộ 2 lỗi CHẶN + 5 lỗi lệch (ghi trong memory
`distributor-customer-test-2026-08-15`).

**Khảo sát 03/09 — Kaori đã và đang làm được gì (số đếm từ repo):**
- BE: ai-orchestrator 223 file test · data-pipeline 38 (828 test xanh) ·
  llm-gateway 19 · notification 5. 54 router, 40 module reasoning,
  10 mẫu phân tích (`template_registry.py`), 147 migration.
- FE: 100 route `/p2/*`; sidebar 25 nhóm / 5 mục; 3 nhóm ẩn
  (`HIDDEN_NAV_GROUPS`); i18n 5 ngôn ngữ ~8.700 key.
- **Ba "lõi" đang cùng tồn tại** sau 3 lần đổi hướng: (a) SME decision
  platform v4 (pipeline + 25 nhóm menu), (b) re-core 03/08 founder gọi vốn
  (bộ hồ sơ + mâu thuẫn chéo), (c) GĐ1b sức khoẻ DN. Cả ba chạy thật,
  nhưng khách mở lên **không có chỗ nào nói phần mềm này để làm gì** —
  đây là điểm mơ hồ lớn nhất, trước cả mọi bug.

**Ship 03/09 (nhánh `feat/about-tab-datetime-fix-survey`):**
- Tab **"Bắt đầu › Về Kaori"** → `/p2/about` (template `fnew-about.tsx`,
  `_parts/aboutPage.json` 74 khoá × 5 ngôn ngữ): mục đích, dành cho ai
  (SME / DA-DS / founder), 5 lõi đang chạy có link, 6 nguyên tắc trung thực
  AI, bảng **đã chạy / đang hoàn thiện / chưa có**, 3 bước bắt đầu, lộ trình
  GĐ2. Trang này là *lời cam kết* — cập nhật cùng PR đóng mỗi giai đoạn.
- **Fix lỗi chặn #1 đợt 15/08** (TDD, +8 test): `rule_parse_date` thêm biến
  thể kèm giờ (` %H:%M:%S`, ` %H:%M`, `T…`) cho cả 3 họ format + chuỗi
  năm-trước không bao giờ rơi vào `pd.to_datetime(dayfirst=True)` (chính
  nhánh này đảo ngày/tháng 41,7% hoá đơn).
- Gom thí nghiệm ổ D về `experiments/` (gitignored, có README):
  `kaori-train`, `nnl-harness`, `cdfl-harness-ruby`; xoá clone
  `kaori-public-build` (HEAD khớp origin). Chưa đụng `D:\Kaori AI\codebase`
  (prototype tháng 4, 57k file, không git) — chờ anh quyết.

**Bài học / bẫy:**
1. Heredoc bash trên Windows với file TSX/JSON dài (>150 dòng, có tiếng
   Việt + dấu nháy) chết "unexpected EOF" — viết file lớn bằng Write tool,
   heredoc chỉ cho patch ngắn.
2. `du -sh` trên thư mục có `.venv`/`node_modules` ổ D treo >5 phút —
   khảo sát bằng `ls` + `git status`, đừng đo dung lượng.
3. Trang "mục đích" phải là **cam kết có cột "chưa có"** — không có cột đó
   thì lại thành trang quảng cáo và tái tạo đúng sự mơ hồ đang muốn xoá.

### 2. Phương hướng GĐ2 — Production hoá + mở hướng DA/DS (4–8 tuần)

Giữ nguyên 6 mục GĐ2 đã chốt ở entry GĐ1 (Vault · deploy · backup/alert ·
GPU · lịch báo cáo · onboarding/billing). **Bổ sung sau khảo sát 03/09**,
xếp theo giá trị/chi phí — chi tiết + phương án ở
`docs/superpowers/specs/2026-09-03-da-ds-direction-design.md` (chờ anh duyệt):

7. **Lỗi chặn #2 đợt 15/08** — làm sạch chết lặng ở 1,07tr dòng: watchdog
   `pipeline_runs` (hiện chỉ canh `analysis_runs`) + chunked cleaning +
   `UPLOAD_MAX_SIZE_MB` phải nhất quán với trần RAM.
8. **5 lỗi lệch 15/08**: `statistical.py` lấy `num_cols[0]` làm chỉ tiêu;
   `detected_purpose` NULL cho file bảng (luật `DERIVE_LINE_TOTAL` chết);
   danh sách khách nguy cơ xếp theo recency thuần; narrative sức khoẻ nói
   sai số của chính nó; scorecard coi hoá đơn trả hàng là lỗi + hardcode VND.
9. **Analyst Workbench (hướng DA/DS)** — chọn chỉ tiêu/tham số trên UI,
   xem lại từng bước làm sạch (lineage), tải Silver/Gold (Parquet/CSV),
   so sánh mẫu vs backtest. Đây là *tầng chuyên gia* trên cùng dữ liệu,
   không phải sản phẩm thứ tư.
10. **Thu gọn nav** quanh 3 việc: nạp dữ liệu → hiểu DN → hành động; các
    nhóm không có BE thật thì ẩn như đã làm với Auto DB.

### 3. Tiêu chuẩn GĐ2 (bổ sung)

- **Trang Về Kaori**: mỗi PR đóng giai đoạn PHẢI cập nhật bảng năng lực
  (đã chạy / đang / chưa) — reviewer đối chiếu với PHASE_JOURNAL.
- **#7**: upload 1 triệu dòng → run kết thúc `done` hoặc `error` có
  message, KHÔNG BAO GIỜ treo `schema_review`; đo RAM peak < trần.
- **#8**: mỗi lỗi có test đỏ→xanh tái hiện đúng dữ liệu Online Retail II.
- **#9**: DA chọn được `target_col` trên UI và giá trị đó đi tới config
  template đúng đường (không sửa tay JSON); Silver tải về mở được bằng
  pandas với dtype đúng.
- Chung: giữ kỷ luật GĐ0/GĐ1 — TDD, gate local, drift artefacts cùng PR,
  verify sống trên UI thật.
