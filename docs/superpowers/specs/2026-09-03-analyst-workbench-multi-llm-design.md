# Phương án A — Analyst Workbench + Đa LLM (Claude / ChatGPT / AI local) — Design

> **Ngày:** 2026-09-03 · **Trạng thái:** APPROVED hướng (anh chốt A ngày 03/09);
> chi tiết kỹ thuật dưới đây là bản em xây, anh sửa gì thì sửa trên PR.
> Thay thế bản DRAFT `2026-09-03-da-ds-direction-design.md` (giữ làm lịch sử).

## 0. Quyết định đã chốt

| # | Câu hỏi | Quyết định | Lý do |
|---|---|---|---|
| Q1 | Hướng DA/DS | **A — tầng chuyên gia trên cùng sản phẩm** | Khách trả tiền vẫn là DN; DA/DS là người vận hành. Giữ điểm khác biệt (AI trung thực, dữ liệu ở lại máy). |
| Q2 | Founder gọi vốn còn là chân dung chính? | **Không — thứ yếu.** Giữ nguyên BE + màn, nhóm "Bộ hồ sơ" rời vị trí đầu sidebar xuống mục "Hiểu doanh nghiệp". | Ba đợt thử dữ liệu thật đều là SME/phân phối; chưa có bộ hồ sơ thật nào qua hệ thống. Không xoá vì 21 test + mig 145 đang chạy tốt. |
| Q3 | "Support Claude / ChatGPT / AI local" | **Khách tự chọn động cơ AI theo tenant, tự đưa khoá (BYOK), có ngân sách, có minh bạch "dữ liệu đi đâu".** Local Qwen vẫn mặc định (ADR-0015). | Gateway đã có adapter Anthropic/OpenAI/Ollama nhưng khoá là ENV toàn cục, tenant không chọn được. |

## 1. Hiện trạng (đọc từ mã, không đoán)

**Đa LLM — có sẵn:** `llm-gateway/providers.py` (adapter `_call_anthropic`/`_call_openai`/`_call_ollama` + chat variants) · `routing.py::resolve_model` (llm_task_routing + K-4 downgrade) · `external_budget.py` (cap USD → về Qwen) · `tenant_quotas` token/budget · `llm_providers` + `tenant_llm_api_keys` (mig 075, khoá mã hoá bằng tenant field key) · endpoint `/llm-ops/api-keys/{provider}/new` (P1 admin) · `tenant_settings.consent_external_ai` + màn `/settings` toggle · audit `ai_decision_audit` + disclosure K-24.

**Đa LLM — thiếu (gap):**
- G1 Gateway chỉ đọc `ANTHROPIC_API_KEY` / `OPENAI_API_KEY` **ENV toàn cục** + cờ `EXTERNAL_AI_ENABLED` toàn cục → `tenant_llm_api_keys` được lưu nhưng **không ai dùng**.
- G2 Dispatch theo tiền tố tên model (`startswith("claude")`) thay vì `llm_models.provider`.
- G3 Không có "sở thích động cơ" theo tenant: consent = bật/tắt, không chọn được Claude hay ChatGPT, không chọn model, chat luôn Qwen (Rule 4) không có cách mở.
- G4 P2 không có màn để khách tự nhập khoá / chọn model / xem ngân sách đã tiêu / thử một câu.
- G5 Registry model dừng ở claude-sonnet-4-6 / gpt-4o (mig 010); giá trong `llm_models` là hằng.

**Workbench — có sẵn:** eligibility `?run_id=`, config lồng theo template, `statistical.py` nhận `config.target_col`, watchdog `analysis_runs`, `silver_rows` JSONB trong Postgres, lineage tag step 8, scorecard 7 chiều.

**Workbench — thiếu:** UI không có ô chọn cột (rơi vào `num_cols[0]`); không có lineage per-rule cho người xem; không tải được Silver/Gold; backtest GĐ1c chỉ trong JSON kết quả; cleaning nạp cả DataFrame (1,07 tr dòng chết lặng), watchdog không canh `pipeline_runs`.

## 2. Kiến trúc tổng — không service mới

```
P2 /settings/ai  ──►  ai-orchestrator /ai-preferences  ──►  tenant_ai_preferences (mig 148)
                                                        └►  tenant_llm_api_keys (mig 075, có sẵn)
mọi caller ──► llm-gateway /v1/infer ──► routing.resolve_model(+preference, +tenant key)
                                     ──► providers.invoke(provider ← llm_models.provider, key ← tenant→platform)
                                     ──► audit + disclosure(model thật)

P2 wizard bước 4 ──► POST /analytics/runs {config:{<template>:{target_col…}}}   (W1)
P2 /p2/pipelines/[id]/lineage ──► data-pipeline /pipelines/{id}/lineage          (W2)
P2 Silver/Gold ──► data-pipeline /pipelines/{id}/export?layer=silver&fmt=csv|parquet (W3)
P2 /p2/analysis/runs/[id] ──► khối backtest từ analysis_results (W4)
data-pipeline clean ──► chunked + memory guard + watchdog pipeline_runs           (W5)
```

Nguyên tắc chung: K-1 RLS + filter tường minh; K-3 mọi LLM qua gateway; K-4 Qwen mặc định, external chỉ khi `consent_external_ai` **và** preference external; K-5 PII mask trước khi ra ngoài (đã có); K-13 Idempotency-Key trên POST; K-18 khoá tenant nằm mã hoá (Vault prod); K-20 model pin; K-21 bảng mới `gen_uuid_v7()`; K-24 disclosure ghi model thật đã dùng; không hardcode (ngưỡng qua env `KAORI_*`).

## 3. Workstream L — Đa LLM theo tenant

### L1 · Gateway đọc khoá theo tenant (BYOK)
- Module mới `llm-gateway/tenant_keys.py`: `resolve_api_key(pool, enterprise_id, provider_key) -> str | None`. Đọc `tenant_llm_api_keys` JOIN `llm_providers` (enabled=TRUE), giải mã `api_key_enc` bằng tenant field key (`tenant_field_keys.key_ref` → `vault:`/`inline:`/env, cùng quy ước `shared/crypto.py`; gateway đã có `kaori_vault.py`). Cache TTL `KAORI_TENANT_KEY_TTL_S` (mặc định 300 s), xoá cache khi key đổi (endpoint gọi `POST /internal/cache/invalidate` hoặc đơn giản TTL ngắn — chọn TTL).
- Thứ tự: khoá tenant → khoá platform ENV (nếu `KAORI_PLATFORM_KEYS_ALLOWED=true`, mặc định true ở dev, **false ở production profile**) → không có khoá ⇒ downgrade Qwen + log `external_no_key` + `model_used` ghi Qwen (không 500).
- `EXTERNAL_AI_ENABLED` giữ làm cầu dao toàn nền (ops), không còn là điều kiện duy nhất.

### L2 · Provider registry
- `providers.py`: `PROVIDER_ADAPTERS = {"anthropic": …, "openai": …, "ollama": …}`; `invoke()` nhận thêm `provider: str` và `api_key: str | None`, tra adapter theo provider (từ `llm_models.provider`), bỏ `startswith`. Tiền tố chỉ còn dùng cho `pinned_model` K-20 khi model chưa có trong registry (log cảnh báo).
- Circuit breaker per provider (nếu chưa có trong gateway: bộ đếm lỗi trong tiến trình, `KAORI_CB_FAILS=5`, `KAORI_CB_OPEN_S=60`; mở ⇒ về Qwen, Rule 5).

### L3 · Sở thích AI theo tenant — mig 148 `tenant_ai_preferences`
```sql
CREATE TABLE tenant_ai_preferences (
  enterprise_id      UUID PRIMARY KEY REFERENCES enterprises(enterprise_id) ON DELETE CASCADE,
  engine             VARCHAR(16) NOT NULL DEFAULT 'local'  CHECK (engine IN ('local','anthropic','openai')),
  model_analysis     VARCHAR(64),      -- NULL → llm_task_routing
  model_chat         VARCHAR(64),
  model_documents    VARCHAR(64),
  allow_chat_external BOOLEAN NOT NULL DEFAULT FALSE,   -- mở Rule 4
  monthly_budget_cents INTEGER,        -- NULL → không cap riêng (tenant_quotas vẫn áp)
  updated_by         UUID,
  updated_at         TIMESTAMPTZ NOT NULL DEFAULT NOW()
);  -- RLS FORCE + admin_bypass như mig 146
```
- Gateway `resolve_model(..., preference)`: nếu `consent_external` **và** `engine != 'local'` ⇒ model = `model_<task_class>` của tenant nếu có, else model external mặc định của provider trong `llm_task_routing.fallback_model_id` / `llm_models` (đầu tiên `is_active` của provider đó). `task_class` suy từ `task` (`chat.*` → chat; `document_*`/`dossier_*` → documents; còn lại analysis). Chat external chỉ khi `allow_chat_external`.
- `data_residency_strict` (nếu tenant có cờ này ở `enterprises`) vẫn ép local — kiểm tra cột tồn tại lúc implement; nếu không có thì bỏ qua và ghi chú.
- InferRequest thêm `enterprise_id` đã có; gateway tự đọc preference (1 query, cache TTL 60 s). Không nhận preference từ body (K-12 tinh thần).

### L4 · API ai-orchestrator `routers/ai_preferences.py` (prefix `/ai-preferences`, gateway route + RouteConfigTest)
- `GET /ai-preferences` → preference + trạng thái khoá từng provider (`has_key`, `label`, `last4` — **không bao giờ trả khoá**) + ngân sách đã tiêu tháng này (từ `llm_token_usage_daily`) + danh sách model đang `is_active` theo provider.
- `PUT /ai-preferences` (MANAGER) → upsert; validate model thuộc provider của engine.
- `POST /ai-preferences/keys/{provider_key}` (MANAGER) body `{api_key, label}` → mã hoá bằng tenant field key (tái dùng `add_tenant_key` của llm_ops hoặc gọi chung helper), upsert `tenant_llm_api_keys`; trả `last4`. `DELETE` tương ứng.
- `POST /ai-preferences/test` → gọi gateway `/v1/infer` task `ai_pref_probe` với prompt cố định ngắn, trả `{model_used, method, latency_ms, disclosure}` để khách thấy "câu này chạy ở đâu".
- Audit K-6: mỗi PUT/POST/DELETE ghi `decision_audit_log` (ai đổi, đổi gì).

### L5 · Registry model (data mig 149, K-20)
- Thêm vào `llm_models`: `claude-opus-5`, `claude-sonnet-5` (anthropic), `gpt-5` + `gpt-5-mini` (openai) — giá lấy từ skill `claude-api` lúc implement, không đoán; `is_active` TRUE. Không xoá model cũ (K-20 pin cho workflow đang chạy).
- `llm_providers` đã có `anthropic`/`openai` rows? kiểm mig 075 seed; thiếu thì thêm.

### L6 · P2 màn `/settings/ai` ("Trí tuệ nhân tạo")
- Khối 1 **Động cơ**: 3 thẻ radio *Kaori Local (Qwen) — dữ liệu không rời máy* / *Claude (Anthropic)* / *ChatGPT (OpenAI)*; chọn external ⇒ hiện cảnh báo dữ liệu đi ra ngoài + PII được che + bắt buộc `consent_external_ai` bật (link sang toggle).
- Khối 2 **Khoá API**: ô nhập mật (type=password), nút Lưu → hiện "Đã lưu ••••last4 · nhãn · ngày"; nút Xoá. Không hiện lại khoá.
- Khối 3 **Model theo việc**: 3 select (phân tích / chat / tài liệu) từ registry của provider; mặc định "theo Kaori".
- Khối 4 **Ngân sách**: ô cents/tháng + thanh đã tiêu tháng này.
- Khối 5 **Thử một câu**: nút → hiển thị model thật, phương thức, thời gian, nhãn K-24.
- Nav: "Hệ thống › Cài đặt AI". i18n `_parts/settingsAi.json` 5 ngôn ngữ.

## 4. Workstream W — Analyst Workbench

### W1 · Chọn cột chỉ tiêu trên UI + BE bỏ `num_cols[0]`
- BE: `GET /analytics/templates?run_id=` trả thêm `params` per template: `[{key:'target_col', kind:'numeric', required:false, default:<gợi ý>}, {key:'date_col', kind:'date'}, {key:'group_col', kind:'text'}]` — gợi ý default bằng heuristic có tên (ưu tiên cột `amount|revenue|total|doanh_thu` theo dictionary v1.4, không lấy `num_cols[0]` mù). `statistical.py`: nếu không có `target_col` và có >1 cột số ⇒ chọn theo heuristic tên; ghi `target_col_source: 'user'|'heuristic'` vào kết quả để narrative + UI nói rõ.
- FE bước 4: dưới mỗi template đã chọn hiện form tham số (select cột từ schema Silver của run), gửi `config: {consent_external, <template_id>: {target_col…}}`. Test: Online Retail II → xu hướng đo `amount`.

### W2 · Lineage từng bước làm sạch
- BE data-pipeline: bảng `pipeline_rule_lineage` (mig 150, K-21): run_id, rule_id, rows_touched, before_sample JSONB (≤3), after_sample JSONB (≤3), duration_ms, created_at. `apply_rules_to_df` đã trả `rows_changed` per rule → ghi.
- `GET /pipelines/{id}/lineage` → danh sách theo thứ tự chạy + tổng.
- FE: tab "Dấu vết làm sạch" trên `/p2/pipelines/[id]` (bảng rule · dòng chạm · mẫu trước/sau).

### W3 · Tải Silver / Gold
- `GET /pipelines/{id}/export?layer=silver|gold&fmt=csv|parquet` — stream, RLS + filter tường minh, `Content-Disposition`, giới hạn `KAORI_EXPORT_MAX_ROWS` (mặc định 2 tr) → 413 nếu vượt. Parquet qua pyarrow (kiểm `requirements.txt`; có pandas ⇒ có pyarrow? xác minh, thiếu thì pin).
- FE: nút "Tải CSV / Parquet" trên màn Silver (fnew3v1-silver) và Gold. Tenant khác ⇒ 403/404 (test).

### W4 · Màn backtest
- `analysis_results` của churn đã chứa `backtest` (AUC/precision/recall RFM vs ML + `trustworthy`). FE `/p2/analysis/runs/[id]`: khối "Kiểm chứng mô hình" — bảng 2 cột RFM/ML, cửa sổ thời gian train/test, cờ tin cậy. Không BE mới trừ khi thiếu trường (kiểm lúc làm).

### W5 · File lớn không chết lặng
- `_do_cleaning`: đọc bronze theo lô `KAORI_CLEAN_CHUNK_ROWS` (mặc định 100.000); **quyết định toàn cột** (hướng ngày `_infer_dayfirst`, kiểu cột, dedup key) tính **một lần trên mẫu `KAORI_CLEAN_SAMPLE_ROWS`=50.000** trước khi lặp lô, truyền vào `apply_rules_to_df` như tham số — tránh mỗi lô đoán khác nhau. Dedup toàn cục bằng set băm khoá dòng (bộ nhớ O(n) băm 16 byte — 1 tr dòng ≈ 16 MB, chấp nhận).
- Memory guard: đọc trần từ cgroup (`/sys/fs/cgroup/memory.max`), nếu `rss > 0.85*max` ⇒ giảm chunk một nửa; ghi `memory.peak` vào `pipeline_runs.metadata`.
- Watchdog `pipeline_runs`: sweep giống `analysis watchdog` (`PIPELINE_RUN_STALE_MIN=60`), run `cleaning` quá ngưỡng → `error` + message tiếng người; nằm trong PATH_ALLOWLIST của tenant-filter lint.
- `UPLOAD_MAX_SIZE_MB` mặc định giữ 100 nhưng thông báo upload nói rõ trần; test: 1,07 tr dòng chạy tới `done` trên máy pilot (đo peak).

## 5. Nav sau khi ship (Q2 áp dụng)
```
Bắt đầu          Về Kaori
Nạp dữ liệu      Tạo pipeline · Lịch sử chạy · Khám phá (Bronze/Silver/Gold)
Hiểu doanh nghiệp  Sức khoẻ DN · Kết quả phân tích · Kho tri thức & hỏi đáp · Bộ hồ sơ gọi vốn
Hành động        Báo cáo · Cảnh báo · Khách nguy cơ
Hệ thống         Cài đặt AI · Người dùng · Gói cước · Tuân thủ AI · Thương hiệu · Cài đặt
```
Ẩn (HIDDEN_NAV_GROUPS/PATHS, BE giữ): Chiến lược timeline/họp, Biểu đồ theo loại, Khung phân tích (giữ route), Insight generate (trùng wizard), Rủi ro/Giá trị AI (P2 chưa có dữ liệu thật) — mỗi mục ẩn ghi lý do trong navigation.ts.

## 6. Thứ tự thực hiện (mỗi bước = 1 PR, TDD, gate local, drift artefacts)
1. ✅ **L1+L2+L3(schema)+L5** — gateway BYOK + registry + mig 148/149 (BE thuần, test gateway).
   **SHIPPED 2026-09-20**, nhánh `feat/llm-byok-tenant-keys`. Khác spec ba điểm:
   (a) thêm `base_url` theo tenant (`tenant_llm_api_keys.base_url_override`,
   mig 149) — lấy từ nghiên cứu Gauzy, xem `2026-09-20-gauzy-study.md` §3.1;
   (b) vá RLS còn thiếu trên `tenant_llm_api_keys` (mig 075 ghi có RLS nhưng
   thực tế chưa bao giờ bật) — mig 148; (c) **bỏ `gpt-5-mini`** khỏi seed L5
   vì không tra được giá đã xác minh; seed số đoán vào cột tính ngân sách
   nguy hiểm hơn là thiếu model. `resolve_model` giữ nguyên 2-tuple, thêm
   kwarg `preference`; provider tra qua `routing.provider_for_model` để mọi
   caller/test cũ không phải đổi.
2. ✅ **L4+L6** — API preferences + màn `/settings/ai` + nav "Cài đặt AI".
   **SHIPPED 2026-09-20**, nhánh `feat/ai-preferences-api-and-settings-screen`.
   Khác spec: thêm `effective_local` + `effective_local_reason` vào response —
   BE tự nói ra khi khách chọn vendor mà thiếu consent hoặc thiếu khoá, thay vì
   để màn hình suy diễn (chống đúng loại bug "API xanh mà tính năng không chạy").
   PUT chặn gán model vendor cho engine `local` (cấu hình ma). Probe gọi gateway
   trực tiếp bằng httpx thay vì qua `LLMRouter.complete` vì cần `model_used` +
   `disclosure`, thứ shim không trả.
3. ✅ **W1** — params UI + heuristic tên + `target_col_source`.
   **SHIPPED 2026-09-20**, nhánh `feat/w1-target-column-picker`. Bộ luật tên
   nằm ở `reasoning/legacy_analytics/column_picker.py` (khớp theo TOKEN sau khi
   bỏ dấu, ba bậc nghĩa tiền > đơn giá > số lượng, loại cột định danh và cột
   thời gian dạng số). Registry trả thêm `params` cho mỗi mẫu; gợi ý dùng CÙNG
   bộ luật engine dùng nên ô select mở ra đã trỏ đúng cột sẽ chạy. Verify live
   trên Silver hình Online Retail II: `target_col` ra `Price` (trước là
   `Quantity`). Chạy thật còn lộ thêm một lỗi spec không lường: `group_col` chỉ
   lấy cột text nên cohort/churn gợi ý `Invoice` — đã sửa để nhận cả cột SỐ
   trông như mã (`Customer ID`).
4. ✅ **W5** — chunked cleaning + watchdog pipeline_runs.
   **SHIPPED 2026-09-20**, nhánh `feat/w5-chunked-cleaning-watchdog`. Mig **150**
   (`cleaning` vào bảng trạng thái + `cleaning_started_at` + `metrics` JSONB +
   chỉ mục `bronze_rows(file_id,row_index)`).

   **Khác spec — chia lô ở I/O, KHÔNG ở việc áp luật.** Spec đề nghị chia lô
   cả `apply_rules_to_df` với quyết định toàn cột tính trước trên mẫu. Em
   không làm vậy: khử trùng lặp, ngưỡng ngoại lệ và suy luận ngày/tháng đều
   là quyết định toàn cột, chia nhỏ mà không viết lại từng luật cho hiểu lô
   sẽ **lặng lẽ đổi kết quả làm sạch** — rủi ro lớn hơn hẳn lỗi đang sửa.
   Thay vào đó: đọc bronze theo trang (khoá `(file_id,row_index)`, không
   OFFSET) + ghi Silver theo lô ngay sau mỗi file, bỏ hai khối bộ nhớ lớn
   nhất (Record của cả run, `silver_records` của cả run kèm chuỗi JSON).
   Luật vẫn chạy trên DataFrame của cả một file — ngữ nghĩa không đổi.

   **Nguyên nhân treo nằm ở TRẠNG THÁI, spec không nêu:** lúc đang làm sạch
   `pipeline_runs.status` vẫn là `schema_review` — trùng trạng thái nghỉ hợp
   lệ "chờ người dùng xác nhận lược đồ". Worker chết thì không ai phân biệt
   được, nên chẳng có gì để canh. Endpoint còn trả `{"status":"cleaning"}`
   trong 202 cho một trạng thái DB chưa bao giờ nhận.

   **Lỗi tiềm ẩn test mới bắt được:** sheet TOÀN cột số thì `.where(...,
   other=None)` không đổi được NaN (Series float64 ép None về NaN), NaN lọt
   vào `json.dumps` sinh JSON không hợp lệ và Postgres từ chối cả lô. Dòng
   hỗn hợp thoát vì thành dtype object — nên lỗi nằm im. Đã thêm `_json_safe`.

   Chia lô cho việc áp luật vẫn còn nợ — tách riêng khi có nhu cầu thật.
5. ✅ **W3** — export Silver/Gold. Đường dẫn chốt KHÁC bản nháp §2: Silver
   theo *dataset* (`GET /data/silver/datasets/{file_id}/export?fmt=csv|parquet`,
   vì màn Silver + `silver_rows` đều khoá theo `file_id` = từng sheet; một run
   nhiều sheet có lược đồ khác nhau không gộp vào một file được), Gold theo
   *tenant* (`GET /data/gold/customers/export?fmt=&actioned=` — Gold là lớp
   theo tenant, không theo run). Kiểu cột Parquet lấy từ
   `canonical_schemas.data_type`; cột khai kiểu mà dữ liệu Silver không khớp
   → hạ cả cột về chuỗi + header `X-Kaori-Export-Demoted` (lược đồ Parquet
   cố định từ row group đầu nên không hạ giữa chừng được). Stream theo lô
   50k dòng qua cursor asyncpg; Parquet ghi vào bộ đệm xả dần (pyarrow chỉ
   cần `tell()`), nên RAM giữ đúng một row group. Knob duy nhất
   `KAORI_EXPORT_MAX_ROWS` (2 tr) → 413. Gateway có route riêng
   `pipeline-export` (trần 10 phút) vì trước byte đầu tiên server phải đếm
   dòng + quét kiểu cả dataset — `/api/v1/data/**` thường chỉ 30 s; và phải
   thêm `exposedHeaders: Content-Disposition` vào CORS — thiếu nó JS ở :3000
   không đọc được tên file (lỗi chỉ lộ khi bấm nút thật). Soát trước merge
   (13/11) vá thêm 4 lỗi: header cột hạ kiểu mã hoá %-UTF-8 (tên tiếng Việt
   làm 500), chống CSV injection (`= + - @` → thêm `'`, số thật giữ nguyên),
   số nguyên chính xác không qua float64 + trần 18 chữ số, ngày phải có
   thật trong lịch (30/02 → hạ kiểu, không thành null âm thầm). Mã thuần: `data_plane/export.py`. **Giới hạn biết trước:**
   thứ tự cột gốc của sheet không được lưu ở tầng nào (JSONB không giữ thứ
   tự khoá, `canonical_schemas` cùng `created_at`) → cột xếp theo lược đồ
   rồi abc; muốn giữ thứ tự gốc phải ghi `column_order` lúc ingest (việc
   riêng, chưa làm). Đo thật trên Đồng Xanh 53.628 dòng: Parquet 1,0 s /
   1,2 MB · CSV 0,5 s / 3,3 MB · RSS không tăng theo số dòng.
6. ✅ **W2** — dấu vết làm sạch. KHÁC bản nháp §W2: không tạo bảng
   `pipeline_rule_lineage` mà **mở rộng `cleaning_rules_applied`** (mig 151,
   4 cột nullable `apply_id · seq · duration_ms · samples`) — bảng đó đã ghi
   số dòng chạm, tạo bảng mới là lưu một con số hai nơi. `apply_id`
   (gen_uuid_v7) cần vì làm sạch lại xoá Silver cũ nhưng không xoá audit cũ.
   `apply_rules_to_df(trace=[])` ghi thời gian + ≤3 mẫu `{row, column,
   before, after}`: luật theo cột so từng vị trí; luật theo dòng so từng ô
   nếu số dòng giữ nguyên, còn xoá dòng thì tìm bằng hiệu đa tập theo nội
   dung dòng (các luật xoá dòng đều `reset_index`, không lần theo index
   được). `GET /pipelines/{id}/lineage` trả lần làm sạch mới nhất theo thứ
   tự chạy + tổng; run làm sạch trước mig 151 trả `legacy=true`, không có
   mẫu. FE `/p2/pipelines/[id]/lineage` + nút ở bước 3. Kiểm thật trên
   `Acquisitions.csv` (1.643 thương vụ công nghệ): 26 lần áp luật, mẫu thật
   `$120,000,000 → 120000000.0`, `15/04/2002 → 2002-04-15`. Mở màn hình mới
   thấy 2 lỗi hiển thị test không bắt được: `""` và ô trống cùng hiện `∅`
   (đọc như "không đổi"), và 20/26 dòng "không đổi" che mất các bước đáng
   xem — đã sửa (mặc định chỉ hiện bước có thay đổi, một nút hiện lại hết).
7. ✅ **W4** — màn backtest. KHÁC bản nháp §W4 ("không BE mới"): report
   backtest THIẾU trường để làm đúng bảng 2 cột — precision/recall cũ chỉ
   của ML ở ngưỡng xác suất 0,5 (không ứng với nhóm nào khách thấy), RFM
   không có số nào ngoài AUC, không có tỉ lệ rời bỏ thật, không có mốc
   thời gian. `churn_ml.backtest_and_score` nay trả precision · recall ·
   tỉ lệ bị gắn cờ cho **cả hai cách, đo trên đúng nhóm "Cao"** (RFM dùng
   chung ngưỡng `rfm_risk_label` với template; ML ở `KAORI_CHURN_ML_P_HIGH`),
   `churn_rate_test` (mức đoán bừa), `data_start/train_cutoff/test_cutoff/
   data_end`, và khi không backtest được thì `declined` ∈ {short_history,
   few_customers, one_outcome, error} kèm lý do đúng (trước đây mọi trường
   hợp đều bị báo "lịch sử còn ngắn"). Không ai bị gắn Cao → precision
   `null`, không phải 0. FE: `components/p2/backtest-panel.tsx` dùng chung
   cho `/p2/analysis/runs/[id]` và bước 5 wizard (trước đó cả hai in khối
   này thành thẻ số rời); run cũ hiện số sẵn có + ghi chú "chạy lại".
   Kiểm thật trên dữ liệu M&A Kaori Partners (16.003 khách kiểm chứng): mọi
   số trên màn khớp `analysis_results` — và màn mới lộ ra điều con số cũ
   che: 97,4% khách "rời đi" trong 90 ngày (bên mua hiếm khi làm thương vụ
   thứ hai), ML gắn Cao 99,2% khách nên precision 97,7% chỉ **gấp 1,0 lần
   đoán bừa**; RFM không gắn Cao được ai vì 2/3 chiều thoái hoá (72% khách
   mua 1 lần, 72% không có giá trị) → `qcut` rơi về điểm trung tính.
8. **Nav** — thu gọn + Q2 + cập nhật trang Về Kaori (bảng năng lực) + PHASE_JOURNAL.

## 7. Tiêu chuẩn nghiệm thu
- L: tenant A có khoá Claude + engine=anthropic + consent ⇒ `/v1/infer` dùng Claude với **khoá của A** (audit ghi provider/model); tenant B không khoá ⇒ Qwen + `external_no_key`; tắt consent ⇒ Qwen dù có khoá; chat external chỉ khi `allow_chat_external`; ngân sách chạm ⇒ Qwen; khoá không bao giờ xuất hiện trong response/log; production profile từ chối khoá platform ENV.
- W1: `target_col` chọn trên UI đi vào `analysis_runs.config` đúng shape; xu hướng đo đúng cột; narrative nêu nguồn cột.
- W5: 1,07 tr dòng → `done`/`error` có message, không treo; `memory.peak` < trần.
- W3: file tải về mở bằng pandas, dtype khớp dictionary; cross-tenant 403/404.
- W2: mỗi rule có rows_touched + mẫu; UI hiện đủ.
- W4: số trên màn = số trong `analysis_results.backtest`.
- Chung: suite 4 service xanh; drift artefacts (openapi fastapi 0.136.3, FE types, schema_snapshot, RouteConfigTest) cùng PR; verify sống trên UI thật.
