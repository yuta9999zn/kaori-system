# GĐ1b — Nhận định tình trạng doanh nghiệp (Maturity Assessment)

**Ngày:** 2026-08-11 · **Chốt với anh:** hình hài "bản đồ sức khoẻ từ dữ
liệu thật" (Python chấm điểm, LLM chỉ viết nhận định từ số đã tính).

## Mục đích

Mảnh cuối của chuỗi giá trị sản phẩm: khách upload dữ liệu → hệ thống
làm sạch → phân tích → dự đoán → **và trả lời được "doanh nghiệp tôi
đang ở đâu, nên đi hướng nào"** — thay cho việc thuê data analyst +
data scientist. Đo được tiến bộ giữa các kỳ.

## Kiến trúc

Module mới `services/ai-orchestrator/reasoning/maturity/`:

```
scorer.py      — Python thuần: chấm 5 trục từ dữ liệu ĐÃ CÓ (không LLM)
narrative.py   — 1 call LLM qua llm-gateway (K-3) viết nhận định + 3 gợi ý
service.py     — orchestrate: score → stage → narrative → persist (spawn)
router.py      — /api/v1/p2/maturity/* (mount qua routers/, gateway route)
```

### 5 trục điểm (0–100) + nguồn dữ liệu

| Trục | Nguồn (bảng đã có) | Cách chấm (thuần SQL/Python) |
|---|---|---|
| 1. Doanh thu & tăng trưởng | `analysis_results` time_series gần nhất | growth rate 3 kỳ cuối + độ ổn định (CV) |
| 2. Sức khoẻ khách hàng | `analysis_results` churn gần nhất (hoặc `churn_risk`) | % khách CAO/tổng, chiều hướng |
| 3. Chất lượng dữ liệu | `pipeline_runs.quality_score` | trung bình có trọng số theo gần đây + tỉ lệ run hoàn tất |
| 4. Tri thức tích luỹ | `knowledge_documents` + `knowledge_coverage` overview | số tài liệu active + coverage |
| 5. Vận hành số | `workflows` active, `analysis_runs` 30 ngày, `documents`, `decision_audit_log` chat | đếm hoạt động, chuẩn hoá theo ngưỡng |

Nguyên tắc |OR| per-trục: trục không đủ dữ liệu → `insufficient: true`
kèm `how_to_fill` (VD "chạy phân tích chuỗi thời gian trước") — KHÔNG
chấm 0, KHÔNG bịa. Cần ≥2 trục đủ dữ liệu mới sinh nhận định tổng.

### Xếp giai đoạn

`stage ∈ {so_khai, van_hanh, tang_truong, toi_uu}` từ điểm trung bình
các trục đủ dữ liệu; ngưỡng env-configurable `KAORI_MATURITY_STAGE_*`
(mặc định 25/50/75). Không hardcode nhãn hiển thị — bảng nhãn vi/en đi
theo i18n FE.

### Narrative (K-3, K-24)

1 call `llm_router.complete(task="maturity_narrative")` — prompt chỉ
chứa: điểm từng trục + evidence số + stage. Yêu cầu output: nhận định
≤200 từ + đúng 3 gợi ý hướng đi, mỗi gợi ý trỏ về trục yếu nhất có dữ
liệu. Timeout dùng `NARRATIVE_TIMEOUT_S` (đã có knob). Degrade: điểm số
vẫn trả về, narrative ghi chú "chưa khả dụng" (pattern GĐ0).

### Persistence — migration 146

```sql
CREATE TABLE maturity_assessments (
  id            UUID PRIMARY KEY DEFAULT gen_uuid_v7(),      -- K-21
  enterprise_id UUID NOT NULL REFERENCES enterprises(id),
  stage         TEXT NOT NULL,
  scores        JSONB NOT NULL,   -- [{axis, score, insufficient, evidence, how_to_fill}]
  narrative     TEXT,
  suggestions   JSONB,            -- [3 gợi ý]
  created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- RLS enable+force + tenant policy + admin_bypass (pattern mig 025)
```

### API (conventions §6)

- `POST /api/v1/p2/maturity/assess` — 202, Idempotency-Key (K-13),
  spawn qua `shared/tasks.spawn` (bài học GĐ0), poll bằng GET.
- `GET /api/v1/p2/maturity/latest` — bản mới nhất (404 nếu chưa có).
- `GET /api/v1/p2/maturity/history?limit=` — chuỗi kỳ để vẽ tiến bộ.
- Gateway: thêm route `/api/v1/p2/maturity/**` → ai-orchestrator
  (RouteConfig + RouteConfigTest + application.yml nếu cần).

### FE — màn P2 `/p2/maturity`

Template `fnew-maturity.tsx` theo NEXUS: badge giai đoạn + 5 thanh trục
(điểm hoặc "chưa đủ dữ liệu" + nút hướng dẫn bổ sung) + khối nhận định
AI (kèm disclosure K-24) + 3 thẻ gợi ý + sparkline lịch sử điểm.
Navigation: mục "Sức khoẻ doanh nghiệp" trong nhóm hiện có của
`navigation.ts`. i18n: key mới đủ 5 ngôn ngữ (additive vào generated).

### Testing

- `scorer`: unit per-trục với fixture DB-row giả — đủ dữ liệu, thiếu dữ
  liệu, dữ liệu cũ; stage mapping theo ngưỡng env.
- `service`: degrade narrative (LLM lỗi/timeout) — điểm vẫn persist.
- `router`: 202 + idempotent + RLS (K-1) + 404 latest khi trống.
- FE: typecheck + build gate; smoke qua UI thật với tenant Đồng Xanh.

### Drift artefacts (cùng PR)

openapi regen (fastapi 0.136.3) · FE types · schema_snapshot
(`python scripts/schema-drift.py --write` trên DB sạch) · RouteConfigTest.

## Ngoài phạm vi GĐ1b (YAGNI)

So sánh benchmark ngành (cần dữ liệu nhiều tenant — Phase 3) ·
questionnaire bổ trợ (chỉ thêm nếu pilot kêu thiếu) · xuất PDF nhận
định (đi cùng GĐ1e) · trục tài chính chi tiết (cần dossier/kế toán).
