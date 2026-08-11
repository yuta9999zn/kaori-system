# GĐ1b Maturity Assessment Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Module "Nhận định tình trạng doanh nghiệp" — Python chấm 5 trục từ dữ liệu thật, LLM chỉ viết nhận định, có API + màn P2 + lịch sử kỳ.

**Architecture:** `reasoning/maturity/` gồm 4 file tách vai (evidence = SQL đọc dữ liệu; scorer = pure functions chấm điểm; narrative = 1 call LLM K-3; service = orchestrate + persist). Router mount `/maturity`, gateway route `/api/v1/maturity/**`. FE template fnew theo NEXUS.

**Tech Stack:** FastAPI + asyncpg + pydantic (BE); Next.js 16 + i18n generated dicts (FE); mig 146 K-21.

## Global Constraints

- K-1 RLS (`acquire_for_tenant`), K-12 tenant từ header X-Enterprise-ID (JWT-forwarded), K-13 Idempotency-Key trên POST, K-14 RFC7807, K-21 `gen_uuid_v7()`.
- K-3: narrative qua `llm_router.complete` — KHÔNG SDK trực tiếp. LLM không nhận raw data, chỉ nhận số đã tính.
- Không hardcode ngưỡng: mọi threshold qua env `KAORI_MATURITY_*` (đọc lúc gọi, không lúc import — để test monkeypatch được).
- |OR| per-trục: thiếu dữ liệu → `insufficient=True` + `how_to_fill`, không chấm 0, không bịa. `stage=None` nếu <2 trục đủ.
- Suggestions do PYTHON sinh từ trục yếu nhất (không để LLM bịa gợi ý).
- Spawn nền qua `shared/tasks.spawn` (bài học GĐ0).
- Deviation ghi nhận so với spec: bảng có thêm cột `status` ('running'|'done'|'error') + `error_message` để FE poll; route đặt `/api/v1/maturity/**` (khớp convention hiện có `/api/v1/dashboard/...`, thay vì `/api/v1/p2/maturity`).

---

### Task 1: Migration 146 `maturity_assessments`

**Files:**
- Create: `infrastructure/postgres/migrations/146_maturity_assessments.sql`

**Interfaces:**
- Produces: bảng `maturity_assessments(id, enterprise_id, status, stage, scores, narrative, suggestions, error_message, created_at, completed_at)`.

- [ ] **Step 1: Viết migration**

```sql
-- =====================================================================
-- 146_maturity_assessments.sql — GĐ1b bản đồ sức khoẻ doanh nghiệp
-- K-21: gen_uuid_v7 PK. RLS enable+force + tenant policy + admin_bypass.
-- =====================================================================
BEGIN;

CREATE TABLE IF NOT EXISTS maturity_assessments (
    id            UUID PRIMARY KEY DEFAULT gen_uuid_v7(),
    enterprise_id UUID NOT NULL REFERENCES enterprises(id),
    status        TEXT NOT NULL DEFAULT 'running',      -- running|done|error
    stage         TEXT,                                 -- so_khai|van_hanh|tang_truong|toi_uu
    scores        JSONB,          -- [{axis, score, insufficient, evidence, how_to_fill}]
    narrative     TEXT,
    suggestions   JSONB,          -- [{axis, text}] — Python sinh
    error_message TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at  TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_maturity_enterprise_created
    ON maturity_assessments (enterprise_id, created_at DESC);

ALTER TABLE maturity_assessments ENABLE ROW LEVEL SECURITY;
ALTER TABLE maturity_assessments FORCE  ROW LEVEL SECURITY;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='maturity_assessments'
                   AND policyname='tenant_maturity_assessments') THEN
        CREATE POLICY tenant_maturity_assessments ON maturity_assessments
            USING (enterprise_id = current_setting('app.enterprise_id', true)::UUID);
    END IF;
END $$;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename='maturity_assessments'
                   AND policyname='admin_bypass_maturity_assessments') THEN
        CREATE POLICY admin_bypass_maturity_assessments ON maturity_assessments
            USING       (current_setting('app.is_admin', true) = 'true')
            WITH CHECK  (current_setting('app.is_admin', true) = 'true');
    END IF;
END $$;

COMMIT;
```

- [ ] **Step 2: Áp lên DB pilot + verify**

Run: `docker exec -i kaorisystem-postgres-1 psql -U kaori -d kaori < infrastructure/postgres/migrations/146_maturity_assessments.sql` rồi `\d maturity_assessments` thấy bảng + 2 policy.

- [ ] **Step 3: Commit** `git add ... && git commit -m "feat(maturity): mig 146 bảng maturity_assessments (K-21, RLS force + admin_bypass)"`

---

### Task 2: `scorer.py` — pure functions 5 trục + stage

**Files:**
- Create: `services/ai-orchestrator/reasoning/maturity/__init__.py` (rỗng)
- Create: `services/ai-orchestrator/reasoning/maturity/scorer.py`
- Test: `services/ai-orchestrator/tests/test_maturity_scorer.py`

**Interfaces:**
- Produces:
  - `score_revenue(monthly: list[tuple[str, float]]) -> dict`
  - `score_customer(high: int, medium: int, low: int) -> dict`
  - `score_data_quality(scores: list[float]) -> dict`  (mỗi phần tử 0..1)
  - `score_knowledge(doc_count: int, coverage: float | None) -> dict`
  - `score_operations(counts: dict[str, int]) -> dict`  (keys: workflows_active, analysis_runs_30d, documents, chat_calls_30d)
  - `stage_for(axes: list[dict]) -> str | None`
  - AxisScore dict shape: `{"axis": str, "score": float|None (0..100), "insufficient": bool, "evidence": dict, "how_to_fill": str|None}`

- [ ] **Step 1: RED — test từng trục**

```python
"""GĐ1b — scorer thuần Python, không DB, không LLM (spec 2026-08-11)."""
import pytest
from ai_orchestrator.reasoning.maturity import scorer


def test_revenue_needs_at_least_four_points():
    out = scorer.score_revenue([("2026-01", 100.0), ("2026-02", 110.0)])
    assert out["insufficient"] is True and out["score"] is None
    assert out["how_to_fill"]


def test_revenue_growth_scores_above_50():
    monthly = [("m1", 100), ("m2", 100), ("m3", 100),
               ("m4", 130), ("m5", 130), ("m6", 130)]
    out = scorer.score_revenue(monthly)
    assert out["insufficient"] is False
    assert out["score"] > 50
    assert out["evidence"]["growth_pct"] > 0


def test_customer_high_churn_drags_score():
    bad  = scorer.score_customer(high=50, medium=25, low=25)
    good = scorer.score_customer(high=2,  medium=8,  low=90)
    assert bad["score"] < good["score"]
    assert scorer.score_customer(0, 0, 0)["insufficient"] is True


def test_data_quality_is_mean_of_recent():
    out = scorer.score_data_quality([0.8, 0.9])
    assert out["score"] == pytest.approx(85.0)
    assert scorer.score_data_quality([])["insufficient"] is True


def test_knowledge_combines_docs_and_coverage():
    out = scorer.score_knowledge(doc_count=10, coverage=0.5)
    assert 0 < out["score"] <= 100
    assert scorer.score_knowledge(0, None)["insufficient"] is True


def test_operations_all_zero_is_insufficient():
    zero = {"workflows_active": 0, "analysis_runs_30d": 0,
            "documents": 0, "chat_calls_30d": 0}
    assert scorer.score_operations(zero)["insufficient"] is True
    some = dict(zero, analysis_runs_30d=8)
    assert scorer.score_operations(some)["score"] > 0


def test_stage_thresholds_env(monkeypatch):
    axes = [{"axis": "a", "score": 80.0, "insufficient": False},
            {"axis": "b", "score": 90.0, "insufficient": False}]
    assert scorer.stage_for(axes) == "toi_uu"
    monkeypatch.setenv("KAORI_MATURITY_STAGE_T3", "95")
    assert scorer.stage_for(axes) == "tang_truong"


def test_stage_none_when_under_two_sufficient_axes():
    axes = [{"axis": "a", "score": 80.0, "insufficient": False},
            {"axis": "b", "score": None, "insufficient": True}]
    assert scorer.stage_for(axes) is None
```

- [ ] **Step 2: Run RED** — `pytest tests/test_maturity_scorer.py` FAIL (ModuleNotFoundError).

- [ ] **Step 3: GREEN — implement scorer.py**

```python
"""Chấm 5 trục sức khoẻ DN — thuần Python, ngưỡng env KAORI_MATURITY_*."""
from __future__ import annotations
import os
from statistics import mean, pstdev


def _envf(name: str, default: float) -> float:
    try:
        return float(os.getenv(name, "") or default)
    except ValueError:
        return default


def _axis(axis, score=None, insufficient=False, evidence=None, how_to_fill=None):
    return {"axis": axis, "score": None if score is None else round(float(score), 1),
            "insufficient": insufficient, "evidence": evidence or {},
            "how_to_fill": how_to_fill}


def _clamp(v, lo=0.0, hi=100.0):
    return max(lo, min(hi, v))


def score_revenue(monthly):
    if len(monthly) < int(_envf("KAORI_MATURITY_REVENUE_MIN_POINTS", 4)):
        return _axis("revenue", insufficient=True,
                     how_to_fill="Chạy phân tích Chuỗi thời gian trên dữ liệu bán hàng ≥4 kỳ.")
    vals = [v for _, v in monthly if v is not None]
    half = max(1, min(3, len(vals) // 2))
    prev, last = mean(vals[-2*half:-half]), mean(vals[-half:])
    growth_pct = 0.0 if prev == 0 else (last - prev) / prev * 100
    window = vals[-6:]
    cv = 0.0 if mean(window) == 0 else pstdev(window) / mean(window)
    growth_score = _clamp(50 + growth_pct * 2.5)
    stability    = _clamp(100 - cv * 100)
    return _axis("revenue", 0.7 * growth_score + 0.3 * stability,
                 evidence={"growth_pct": round(growth_pct, 2),
                           "cv": round(cv, 3), "n_points": len(vals)})


def score_customer(high, medium, low):
    total = high + medium + low
    if total == 0:
        return _axis("customer", insufficient=True,
                     how_to_fill="Chạy phân tích Nguy cơ rời bỏ (churn) — cần mã khách + ngày + giá trị.")
    pct_high = high / total
    return _axis("customer", _clamp(100 - pct_high * 200),
                 evidence={"high": high, "medium": medium, "low": low,
                           "pct_high": round(pct_high, 3)})


def score_data_quality(scores):
    if not scores:
        return _axis("data_quality", insufficient=True,
                     how_to_fill="Upload dữ liệu và chạy qua 5 bước làm sạch để có điểm chất lượng.")
    recent = scores[: int(_envf("KAORI_MATURITY_QUALITY_WINDOW", 5))]
    return _axis("data_quality", _clamp(mean(recent) * 100),
                 evidence={"n_runs": len(scores), "mean_recent": round(mean(recent), 4)})


def score_knowledge(doc_count, coverage):
    if doc_count == 0 and coverage is None:
        return _axis("knowledge", insufficient=True,
                     how_to_fill="Đưa tài liệu quy trình/báo cáo vào Kho tri thức để hệ thống học nền doanh nghiệp.")
    target = _envf("KAORI_MATURITY_KB_DOC_TARGET", 20)
    doc_part = min(doc_count, target) / target * 50
    cov_part = (coverage or 0.0) * 50
    return _axis("knowledge", _clamp(doc_part + cov_part),
                 evidence={"doc_count": doc_count, "coverage": coverage})


_OPS_TARGETS = {"workflows_active": ("KAORI_MATURITY_OPS_WF_TARGET", 3),
                "analysis_runs_30d": ("KAORI_MATURITY_OPS_RUNS_TARGET", 8),
                "documents": ("KAORI_MATURITY_OPS_DOCS_TARGET", 20),
                "chat_calls_30d": ("KAORI_MATURITY_OPS_CHAT_TARGET", 30)}


def score_operations(counts):
    if all(counts.get(k, 0) == 0 for k in _OPS_TARGETS):
        return _axis("operations", insufficient=True,
                     how_to_fill="Bắt đầu vận hành trên Kaori: tạo workflow, chạy phân tích, đưa tài liệu lên.")
    total = 0.0
    for key, (env, default) in _OPS_TARGETS.items():
        target = _envf(env, default)
        total += min(counts.get(key, 0), target) / target * 25
    return _axis("operations", _clamp(total), evidence=dict(counts))


def stage_for(axes):
    scored = [a["score"] for a in axes if not a["insufficient"] and a["score"] is not None]
    if len(scored) < 2:
        return None
    avg = mean(scored)
    t1 = _envf("KAORI_MATURITY_STAGE_T1", 25)
    t2 = _envf("KAORI_MATURITY_STAGE_T2", 50)
    t3 = _envf("KAORI_MATURITY_STAGE_T3", 75)
    if avg < t1:
        return "so_khai"
    if avg < t2:
        return "van_hanh"
    if avg < t3:
        return "tang_truong"
    return "toi_uu"
```

- [ ] **Step 4: GREEN verify** — 8 test pass. **Step 5: Commit.**

---

### Task 3: `evidence.py` — SQL đọc dữ liệu thật

**Files:**
- Create: `services/ai-orchestrator/reasoning/maturity/evidence.py`
- Test: `services/ai-orchestrator/tests/test_maturity_evidence.py`

**Interfaces:**
- Consumes: conn asyncpg (đã trong `acquire_for_tenant` scope — K-1 qua RLS).
- Produces: `async def build_evidence(conn) -> dict` với keys: `revenue_monthly` (list[tuple[str,float]]), `churn_counts` (dict high/medium/low), `quality_scores` (list[float] mới nhất trước), `kb_docs` (int), `kb_coverage` (float|None), `ops` (dict 4 key như Task 2). Mỗi nguồn bọc try/except riêng — nguồn hỏng → giá trị rỗng (tenet 13), log warning.

- [ ] **Step 1: RED** — fake conn có `fetch`/`fetchrow`/`fetchval` trả fixture:

```python
"""GĐ1b — evidence đọc từ các bảng đã có; nguồn hỏng không sập cả bundle."""
import json
from unittest.mock import AsyncMock
import pytest
from ai_orchestrator.reasoning.maturity import evidence


def _payload_time_series():
    return json.dumps({"blocks": [{"id": "trend_line", "data": [
        {"date": "2026-01-31", "value": 100.0},
        {"date": "2026-02-28", "value": 120.0}]}]})


def _payload_churn():
    return json.dumps({"blocks": [{"id": "risk_distribution", "data": [
        {"risk_level": "Cao", "count": 3}, {"risk_level": "Thấp", "count": 7}]}]})


@pytest.mark.asyncio
async def test_bundle_reads_all_sources():
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(side_effect=[
        {"results_payload": _payload_time_series()},   # time_series mới nhất
        {"results_payload": _payload_churn()},          # churn mới nhất
        {"coverage": 0.4},                              # kb_coverage từ overview
    ])
    conn.fetch = AsyncMock(return_value=[{"quality_score": 0.8}, {"quality_score": 0.6}])
    conn.fetchval = AsyncMock(side_effect=[5, 2, 9, 12, 4])  # kb_docs, wf, runs, docs, chat
    out = await evidence.build_evidence(conn)
    assert out["revenue_monthly"] == [("2026-01-31", 100.0), ("2026-02-28", 120.0)]
    assert out["churn_counts"]["high"] == 3 and out["churn_counts"]["low"] == 7
    assert out["quality_scores"] == [0.8, 0.6]
    assert out["kb_docs"] == 5 and out["kb_coverage"] == 0.4
    assert out["ops"]["analysis_runs_30d"] == 9


@pytest.mark.asyncio
async def test_broken_source_degrades_not_raises():
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(side_effect=RuntimeError("bảng chưa có"))
    conn.fetch = AsyncMock(side_effect=RuntimeError("x"))
    conn.fetchval = AsyncMock(side_effect=RuntimeError("x"))
    out = await evidence.build_evidence(conn)
    assert out["revenue_monthly"] == [] and out["churn_counts"] == {"high": 0, "medium": 0, "low": 0}
    assert out["quality_scores"] == [] and out["kb_docs"] == 0 and out["kb_coverage"] is None
```

- [ ] **Step 2: RED verify. Step 3: GREEN** — implement với SQL thật (map "Cao/Trung bình/Thấp"→high/medium/low; JOIN `analysis_results`↔`analysis_runs` lấy bản `done` mới nhất theo template; `pipeline_runs.quality_score IS NOT NULL ORDER BY updated_at DESC LIMIT 10`; đếm `knowledge_documents` active, `workflows` active, `analysis_runs` 30 ngày, `documents`, `decision_audit_log` decision_type='chat.tool_call' 30 ngày — mỗi query trong helper `_safe(coro, default)`). **Step 4: verify. Step 5: Commit.**

---

### Task 4: `narrative.py` + suggestions Python

**Files:**
- Create: `services/ai-orchestrator/reasoning/maturity/narrative.py`
- Test: `services/ai-orchestrator/tests/test_maturity_narrative.py`

**Interfaces:**
- Consumes: `llm_router.complete(prompt, task="maturity_narrative", enterprise_id=...)`; `NARRATIVE_TIMEOUT_S` env (mặc định 35).
- Produces: `async def write_narrative(axes, stage, enterprise_id) -> str | None` (None khi LLM lỗi/timeout); `def build_suggestions(axes) -> list[dict]` — Python thuần: tối đa 3 mục, ưu tiên trục `insufficient` (dùng `how_to_fill`) rồi trục điểm thấp nhất, shape `{"axis", "text"}`.

- [ ] **Step 1: RED**

```python
import asyncio
from unittest.mock import AsyncMock, patch
import pytest
from ai_orchestrator.reasoning.maturity import narrative

AXES = [
    {"axis": "revenue", "score": 80.0, "insufficient": False, "evidence": {"growth_pct": 12.0}, "how_to_fill": None},
    {"axis": "customer", "score": 30.0, "insufficient": False, "evidence": {"pct_high": 0.4}, "how_to_fill": None},
    {"axis": "knowledge", "score": None, "insufficient": True, "evidence": {}, "how_to_fill": "Đưa tài liệu vào Kho tri thức."},
]


def test_suggestions_prioritize_insufficient_then_weakest():
    out = narrative.build_suggestions(AXES)
    assert len(out) <= 3
    assert out[0]["axis"] == "knowledge" and "Kho tri thức" in out[0]["text"]
    assert out[1]["axis"] == "customer"


@pytest.mark.asyncio
async def test_narrative_calls_router_with_numbers_only():
    fake = AsyncMock(return_value="Doanh nghiệp đang tăng trưởng ổn.")
    with patch.object(narrative.llm_router, "complete", fake):
        text = await narrative.write_narrative(AXES, "tang_truong", "ent-1")
    assert text.startswith("Doanh nghiệp")
    prompt = fake.await_args.args[0] if fake.await_args.args else fake.await_args.kwargs["prompt"]
    assert "80.0" in prompt and "tang_truong" in prompt


@pytest.mark.asyncio
async def test_narrative_none_on_timeout():
    async def hang(*a, **k):
        await asyncio.sleep(3600)
    with patch.object(narrative.llm_router, "complete", hang), \
         patch.object(narrative, "_TIMEOUT_S", 0.1):
        assert await narrative.write_narrative(AXES, "van_hanh", "ent-1") is None
```

- [ ] **Step 2-5:** RED → GREEN (prompt tiếng Việt ngắn: liệt kê trục+điểm+evidence, yêu cầu ≤200 từ, cấm bịa số ngoài prompt; `asyncio.wait_for(_TIMEOUT_S = float(os.getenv("NARRATIVE_TIMEOUT_S", "35")))`; except → log + None) → verify → commit.

---

### Task 5: `service.py` — orchestrate + persist

**Files:**
- Create: `services/ai-orchestrator/reasoning/maturity/service.py`
- Test: `services/ai-orchestrator/tests/test_maturity_service.py`

**Interfaces:**
- Consumes: Task 2/3/4 functions; `acquire_for_tenant`; `spawn`.
- Produces: `async def run_assessment(assessment_id: str, enterprise_id: str) -> None` — build evidence → 5 score → stage → narrative (best-effort) → UPDATE row `status='done'` (hoặc `'error'` + error_message khi crash); giống pattern runner GĐ0 (CancelledError release).

- [ ] **Step 1: RED** — monkeypatch evidence/narrative + fake acquire_for_tenant; assert UPDATE cuối có status='done', scores JSON đủ 5 trục; case evidence raise → status='error'. (Code test mirror `test_analytics_run_release.py` — fake `_fake_acquire(conn)` asynccontextmanager, xem file đó.)

```python
import json
from contextlib import asynccontextmanager
from unittest.mock import AsyncMock
import pytest
from ai_orchestrator.reasoning.maturity import service


def _acquire(conn):
    @asynccontextmanager
    async def _cm(_eid):
        yield conn
    return _cm


@pytest.mark.asyncio
async def test_happy_path_persists_done(monkeypatch):
    conn = AsyncMock()
    monkeypatch.setattr(service, "acquire_for_tenant", _acquire(conn))
    monkeypatch.setattr(service.evidence, "build_evidence", AsyncMock(return_value={
        "revenue_monthly": [("m", 1.0)] * 6, "churn_counts": {"high": 1, "medium": 1, "low": 8},
        "quality_scores": [0.8], "kb_docs": 3, "kb_coverage": 0.2,
        "ops": {"workflows_active": 1, "analysis_runs_30d": 2, "documents": 3, "chat_calls_30d": 4}}))
    monkeypatch.setattr(service.narrative, "write_narrative", AsyncMock(return_value="OK."))
    await service.run_assessment("a-1", "e-1")
    sql = conn.execute.await_args.args[0]
    assert "UPDATE maturity_assessments" in sql and "'done'" in sql or "done" in str(conn.execute.await_args.args)
    scores = json.loads(conn.execute.await_args.args[1])
    assert {s["axis"] for s in scores} == {"revenue", "customer", "data_quality", "knowledge", "operations"}


@pytest.mark.asyncio
async def test_crash_persists_error(monkeypatch):
    conn = AsyncMock()
    monkeypatch.setattr(service, "acquire_for_tenant", _acquire(conn))
    monkeypatch.setattr(service.evidence, "build_evidence", AsyncMock(side_effect=RuntimeError("nổ")))
    await service.run_assessment("a-1", "e-1")
    joined = " ".join(str(c.args) for c in conn.execute.await_args_list)
    assert "error" in joined
```

- [ ] **Step 2-5:** RED → GREEN → verify → commit.

---

### Task 6: Router + mount + gateway route

**Files:**
- Create: `services/ai-orchestrator/routers/maturity.py`
- Modify: `services/ai-orchestrator/main.py` (include_router sau dashboard)
- Modify: `services/api-gateway/.../RouteConfig.java` + `RouteConfigTest.java` (route `/api/v1/maturity/**` → orchestrator, mirror route analytics)
- Test: `services/ai-orchestrator/tests/test_maturity_router.py`

**Interfaces:**
- `POST /maturity/assess` → 202 `{"assessment_id", "status": "queued"}`: INSERT row status='running' rồi `spawn(service.run_assessment(...))`.
- `GET /maturity/latest` → row mới nhất (404 RFC7807 khi chưa có).
- `GET /maturity/history?limit=12` → `{"items": [...]}` (id, stage, status, created_at, scores tóm tắt).

- [ ] **Step 1: RED** — TestClient + monkeypatch `acquire_for_tenant`/`spawn` (mirror test_chat_router conventions); assert 202 + spawn called; latest 404 khi fetchrow None. **Step 2-5:** GREEN → verify (kèm `mvn -q test` gateway sau khi sửa RouteConfig) → commit.

---

### Task 7: FE màn `/p2/maturity` + navigation + i18n + api client

**Files:**
- Create: `frontend/components/p2/templates/fnew-maturity.tsx`
- Create: `frontend/app/(app)/p2/maturity/page.tsx` (5 dòng import render template — mirror `app/(app)/p2/dossiers/page.tsx`)
- Modify: `frontend/lib/navigation.ts` (mục "Sức khoẻ doanh nghiệp", icon HeartPulse, sau Dashboard)
- Modify: `frontend/lib/api/client.ts` (maturityApi: assess/latest/history)
- Modify: `frontend/lib/i18n/generated/{vi,en,ja,ko,zh}.json` (~25 key `maturityPage.*` — script python append cả 5 file giữ parity 8563+25)

**Interfaces:** dùng response Task 6; poll `latest` mỗi 5s khi `status==='running'`.

- [ ] **Step 1:** viết template (NEXUS token, không hardcode màu): badge stage 4 mức + 5 thanh trục (thanh xám + nhãn "Chưa đủ dữ liệu" + tooltip `how_to_fill` khi insufficient) + khối narrative kèm chip "AI tạo" (K-24) + 3 thẻ suggestion + nút "Đánh giá lại". **Step 2:** `tsc --noEmit` exit 0. **Step 3:** `docker compose build frontend` pass. **Step 4:** commit.

---

### Task 8: Drift artefacts + gates + verify sống

- [ ] openapi regen fastapi 0.136.3 (`python scripts/dump_openapi.py` trong venv đúng version) + `npm run gen-api-types` (FE types)
- [ ] schema_snapshot: công thức DB sạch port 55432 (memory `reference_local_ci_gate_verification`) + `python scripts/schema-drift.py --write`
- [ ] Full gates: ai-orchestrator pytest + data-pipeline pytest + gateway mvn + tsc + build
- [ ] Verify sống tenant Đồng Xanh: POST assess → poll latest → có ≥2 trục điểm thật (data_quality + operations chắc chắn có), narrative về hoặc degrade tử tế; mở UI `/p2/maturity` xem màn
- [ ] Cập nhật docs cùng PR (feedback_update_related_docs): `docs/API_CATALOG_V4.md` thêm 3 endpoint; `docs/specs/UI_SCREENS_INVENTORY.md` thêm màn
- [ ] Commit + push + PR base main (verify baseRefName!)
