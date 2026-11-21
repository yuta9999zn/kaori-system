"""Clean router — GET /clean/suggestions, POST /clean/apply"""
import json
import math
import os
import uuid
from typing import Any, Optional
from uuid import UUID

import pandas as pd
import structlog
from fastapi import APIRouter, BackgroundTasks, Header, HTTPException
from fastapi.responses import JSONResponse
from pydantic import BaseModel

from datetime import datetime, timezone

from ..data_plane.silver.rule_catalog import (
    get_applicable_rules, RULE_BY_ID, apply_rules_to_df, measure_amount_signals,
    measure_outlier_signals,
)
from ..data_plane.silver.memory_guard import MemoryGuard
from ..data_plane.silver.quality import compute_scorecard
from ..shared.audit import log_decision
from ..shared.db import acquire_for_tenant
from ..shared.event_bus import event_bus
from ..shared.kafka_producer import emit

log = structlog.get_logger()
router = APIRouter()


class CleanSuggestRequest(BaseModel):
    run_id: UUID
    file_id: UUID | None = None


class ApplyRulesRequest(BaseModel):
    run_id: UUID
    rule_ids: list[str]


async def _amount_signals_for_run(conn, run_id, enterprise_id):
    """Build a sampled canonical-named DataFrame for the run's transaction file
    and MEASURE its amount signals (rule_catalog.measure_amount_signals). Returns
    the signals dict, or None when no file carries quantity + a monetary column."""
    rows = await conn.fetch(
        """SELECT cs.file_id, cs.source_column, cs.canonical_name
           FROM canonical_schemas cs JOIN bronze_files bf ON bf.file_id = cs.file_id
           WHERE bf.run_id = $1 AND cs.enterprise_id = $2""",
        run_id, enterprise_id,
    )
    by_file: dict = {}
    for r in rows:
        by_file.setdefault(r["file_id"], {})[r["source_column"]] = r["canonical_name"]
    for file_id, col_map in by_file.items():
        canon = set(col_map.values())
        if "quantity" not in canon or not ({"unit_price", "amount", "revenue"} & canon):
            continue
        sample = await conn.fetch(
            "SELECT raw_data FROM bronze_rows WHERE file_id = $1 LIMIT 500", file_id,
        )
        if not sample:
            continue
        recs = []
        for s in sample:
            raw = s["raw_data"]
            if isinstance(raw, str):
                raw = json.loads(raw)
            recs.append({col_map.get(k, k): v for k, v in raw.items()})
        return measure_amount_signals(pd.DataFrame(recs))
    return None


async def _outlier_signals_for_run(conn, run_id, enterprise_id, data_types):
    """W7 — đo ngoại lai trên mẫu Bronze của run, theo tên cột canonical.

    Khác `_amount_signals_for_run`: không đòi file phải có quantity + cột
    tiền, vì ngoại lai có thể nằm ở bất kỳ cột số nào. Gộp số đo của mọi
    file trong run để rule (áp cho cả run) được gợi ý trên bằng chứng đầy
    đủ, không chỉ file đầu tiên.

    Mẫu được PARSE TRƯỚC khi đo. Đo trên dữ liệu thô là đo sai cái mà
    rule sẽ thấy: chạy thật trên file bẩn của Đồng Xanh, cột `don_gia`
    còn lẫn "18.000"→18,0 với 15000 nên hàng rào ra [−12 … 46] và báo
    "4 giá trị cực đoan" — toàn là giá trị hợp lệ. Rule thật chạy sau
    PARSE_CURRENCY (`run_last`), nên phép đo phải mô phỏng đúng thứ tự đó.
    """
    rows = await conn.fetch(
        """SELECT cs.file_id, cs.source_column, cs.canonical_name
           FROM canonical_schemas cs JOIN bronze_files bf ON bf.file_id = cs.file_id
           WHERE bf.run_id = $1 AND cs.enterprise_id = $2""",
        run_id, enterprise_id,
    )
    by_file: dict = {}
    for r in rows:
        by_file.setdefault(r["file_id"], {})[r["source_column"]] = r["canonical_name"]
    if not by_file:
        return None

    merged: list[dict] = []
    shape: list[dict] = []
    total = 0
    fence_k = None
    for file_id, col_map in by_file.items():
        sample = await conn.fetch(
            "SELECT raw_data FROM bronze_rows WHERE file_id = $1 LIMIT 2000", file_id,
        )
        if not sample:
            continue
        recs = []
        for s in sample:
            raw = s["raw_data"]
            if isinstance(raw, str):
                raw = json.loads(raw)
            recs.append({col_map.get(k, k): v for k, v in raw.items()})
        sample_df = pd.DataFrame(recs)
        try:
            sample_df, _ = apply_rules_to_df(
                sample_df, ["PARSE_CURRENCY", "PARSE_DATE"], data_types)
        except Exception as e:  # noqa: BLE001 — đo được gì hay nấy
            log.warning("clean.outlier_sample_parse_failed", error=str(e))
        sig = measure_outlier_signals(sample_df)
        merged.extend(sig["columns"])
        shape.extend(sig.get("shape_columns", []))
        total += sig["total_capped"]
        fence_k = sig["fence_k"]
    if fence_k is None:
        return None
    return {
        "columns": sorted(merged, key=lambda c: c["capped"], reverse=True)[:10],
        "total_capped": total,
        "fence_k": fence_k,
        "shape_columns": sorted(shape, key=lambda c: c["would_cap"], reverse=True)[:10],
        "sampled_rows_per_file": 2000,
    }


def _explain_outliers(sig: dict) -> str:
    """Câu giải thích đi kèm rule cắt ngọn — nói bằng số đo được."""
    shape = sig.get("shape_columns") or []
    shape_note = ""
    if shape:
        names = ", ".join(f"'{c['column']}'" for c in shape[:3])
        more = f" và {len(shape) - 3} cột khác" if len(shape) > 3 else ""
        shape_note = (
            f" Cột {names}{more} có đuôi dài tự nhiên (hàng rào sẽ kéo hơn 5% "
            f"giá trị, như '{shape[0]['column']}' {shape[0]['pct']:.1%}) — đó là "
            f"hình dạng của dữ liệu chứ không phải lỗi gõ, nên KHÔNG cắt."
        )
    if not sig["total_capped"]:
        return (
            "Đã soi các cột số trên mẫu dữ liệu: không thấy giá trị nào vượt "
            "khoảng hợp lý. Không cần cắt ngọn." + shape_note
        )
    top = sig["columns"][0]
    others = len(sig["columns"]) - 1
    tail = f" và {others} cột khác" if others > 0 else ""
    log_note = (" (đo theo tỉ lệ vì cột trải nhiều bậc độ lớn)"
                if top.get("scale") == "log" else "")
    return (
        f"Đo trên mẫu: {sig['total_capped']} giá trị nằm ngoài khoảng hợp lý — "
        f"nhiều nhất là cột '{top['column']}' ({top['capped']}/{top['total']} giá "
        f"trị, tức {top['pct']:.1%}, ngoài khoảng [{top['lo']:,.0f} … "
        f"{top['hi']:,.0f}]{log_note}){tail}. Không cắt thì các giá trị này sẽ kéo lệch "
        f"trung bình và có thể làm sai hướng biểu đồ xu hướng. Cắt ngọn giữ "
        f"nguyên dòng nên tổng không bị hụt." + shape_note
    )


def _suggest_line_total(sig: dict):
    """Suggestion for DERIVE_LINE_TOTAL derived from PRESENCE facts only
    (measured — NO hard-coded threshold gating). Returns (suggested: bool|None,
    rationale: str); the measured share is surfaced as supporting evidence."""
    if sig.get("has_explicit_total"):
        share = sig.get("total_matches_unit_times_qty")
        extra = (f" (đối chiếu: {round(share * 100)}% dòng có thành tiền ≈ đơn giá × số lượng)"
                 if share is not None else "")
        return False, ("Đã có cột thành tiền sẵn → KHÔNG cần nhân lại" + extra + ".")
    if sig.get("has_unit_price") and sig.get("has_quantity"):
        up, q = sig.get("unit_price_median"), sig.get("quantity_median")
        imp = sig.get("implied_line_total_median")
        return True, (f"Có đơn giá (median {up}) + số lượng (median {q}) nhưng CHƯA có cột "
                      f"thành tiền → nên nhân để ra thành tiền (ước {imp}/đơn). Bạn xác nhận.")
    return None, "Chưa đủ tín hiệu để gợi ý — xem số đo bên dưới và tự quyết."


@router.post("/suggestions")
async def get_cleaning_suggestions(
    req: CleanSuggestRequest,
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    """Return applicable cleaning rules based on detected schema.

    CR-0016 closeout: when DERIVE_LINE_TOTAL applies, attach MEASURED amount
    signals + a suggestion (presence-based, no forced threshold) so the user
    approves the unit-price × quantity derivation with the evidence in view.

    Validation: UUID-typed run_id / file_id / X-Enterprise-ID return 422 on
    malformed values.
    """
    async with acquire_for_tenant(x_enterprise_id) as conn:
        schemas = await conn.fetch(
            """SELECT cs.canonical_name, cs.data_type, bf.detected_purpose
               FROM canonical_schemas cs
               JOIN bronze_files bf ON bf.file_id = cs.file_id
               WHERE bf.run_id = $1 AND cs.enterprise_id = $2""",
            req.run_id, x_enterprise_id,
        )
        if not schemas:
            raise HTTPException(400, "No schema found — confirm schema first")

        data_types = {row["canonical_name"]: row["data_type"] for row in schemas}
        purposes = list({row["detected_purpose"] for row in schemas if row["detected_purpose"]})
        purpose = purposes[0] if purposes else None

        rules = get_applicable_rules(data_types, purpose)

        # CR-0016 — surface measured evidence next to the line-total rule.
        # Best-effort: enrichment must never break the rules listing.
        derive = next((r for r in rules if r.get("rule_id") == "DERIVE_LINE_TOTAL"), None)
        if derive is not None:
            try:
                sig = await _amount_signals_for_run(conn, req.run_id, x_enterprise_id)
                if sig is not None:
                    suggested, rationale = _suggest_line_total(sig)
                    derive["amount_signals"] = sig
                    derive["suggested"] = suggested
                    derive["rationale"] = rationale
            except Exception as e:  # noqa: BLE001 — enrichment is best-effort
                log.warning("clean.amount_signals_failed", error=str(e))

        # W7 — rule cắt ngọn ngoại lai trước đây `safe=False` và không có
        # `suggested`, nên FE (pre-select `safe || suggested === true`)
        # KHÔNG BAO GIỜ tick sẵn: mặc định dữ liệu đi thẳng lên biểu đồ
        # với nguyên ngoại lai, một ô gõ nhầm đủ lật dấu kết luận
        # "tăng/giảm". Giờ đo thật trên mẫu rồi mới gợi ý.
        outlier_rule = next(
            (r for r in rules if r.get("rule_id") == "OUTLIER_FLAG"), None)
        if outlier_rule is not None:
            try:
                sig = await _outlier_signals_for_run(
                    conn, req.run_id, x_enterprise_id, data_types)
                if sig is not None:
                    outlier_rule["outlier_signals"] = sig
                    outlier_rule["suggested"] = sig["total_capped"] > 0
                    outlier_rule["rationale"] = _explain_outliers(sig)
            except Exception as e:  # noqa: BLE001 — enrichment is best-effort
                log.warning("clean.outlier_signals_failed", error=str(e))

    return {"run_id": str(req.run_id), "rules": rules}


@router.post("/apply", status_code=202)
async def apply_cleaning_rules(
    req: ApplyRulesRequest,
    background_tasks: BackgroundTasks,
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    """
    Apply selected cleaning rules to Bronze → write Silver. ASYNC: validate,
    then return 202 and run the heavy rule-application + Silver write (tens of
    thousands of rows across sheets — synchronously it blew the gateway 30s
    → 504) in a BackgroundTask. Poll GET /upload/{run_id}/status until
    'silver_complete' or 'failed'. K-2: Bronze rows never modified.

    Validation: UUID-typed inputs return 422 on malformed values.
    """
    async with acquire_for_tenant(x_enterprise_id) as conn:
        run = await conn.fetchrow(
            "SELECT status FROM pipeline_runs WHERE run_id=$1 AND enterprise_id=$2",
            req.run_id, x_enterprise_id,
        )
        if not run:
            raise HTTPException(404, "Run not found")
        if run["status"] == "cleaning":
            # W5 — 'cleaning' là trạng thái mới (mig 150). Bấm lần hai lúc
            # đang chạy phải nói "đang chạy", không phải "không đủ điều
            # kiện" — hai câu đó dẫn người dùng đi hai hướng khác hẳn.
            raise HTTPException(
                409,
                "Dữ liệu của lần chạy này đang được làm sạch. Vui lòng đợi "
                "kết quả, hoặc tải lại trang để xem tiến độ.",
            )
        if run["status"] not in ("schema_review", "bronze_complete", "cleaning_pending"):
            raise HTTPException(400, f"Run status '{run['status']}' not eligible for cleaning")
        has_schema = await conn.fetchval(
            """SELECT 1 FROM canonical_schemas cs
               JOIN bronze_files bf ON bf.file_id = cs.file_id
               WHERE bf.run_id = $1 AND cs.enterprise_id = $2 LIMIT 1""",
            req.run_id, x_enterprise_id,
        )
        if not has_schema:
            raise HTTPException(400, "No confirmed schema found — confirm schema first")

    background_tasks.add_task(
        _run_cleaning,
        run_id=str(req.run_id),
        rule_ids=req.rule_ids,
        enterprise_id=str(x_enterprise_id),
    )
    return JSONResponse(status_code=202, content={"run_id": str(req.run_id), "status": "cleaning"})


async def _run_cleaning(*, run_id: str, rule_ids: list[str], enterprise_id: str) -> None:
    """BackgroundTask wrapper — runs the heavy clean; on ANY failure marks the
    run 'failed' + error_message so the FE status poll resolves, not spins."""
    try:
        await _do_cleaning(run_id=run_id, rule_ids=rule_ids, enterprise_id=enterprise_id)
    except Exception as e:  # noqa: BLE001 — background, must not crash silently
        log.exception("pipeline.clean.bg_failed", run_id=run_id, error=str(e))
        msg = str(e) if isinstance(e, ValueError) else "Làm sạch dữ liệu thất bại"
        try:
            async with acquire_for_tenant(enterprise_id) as conn:
                await conn.execute(
                    """UPDATE pipeline_runs SET status='failed', error_message=$1,
                       updated_at=NOW() WHERE run_id=$2 AND enterprise_id=$3""",
                    msg[:2000], UUID(run_id), UUID(enterprise_id),
                )
        except Exception:  # noqa: BLE001
            log.exception("pipeline.clean.bg_mark_failed_failed", run_id=run_id)


async def _do_cleaning(*, run_id: str, rule_ids: list[str], enterprise_id: str) -> None:
    """Heavy path (BackgroundTask): rule application + Silver write, sets
    status='silver_complete'. K-2: Bronze rows never modified.

    W5 (lỗi CHẶN #2 đợt thử 15/08) — hình dạng bộ nhớ đã đổi. Bản cũ giữ
    cùng lúc trong RAM: toàn bộ bronze Record của CẢ run, danh sách dict
    dựng lại từ chúng, DataFrame, và `silver_records` của cả run kèm chuỗi
    JSON. Với 1,07 triệu dòng, tổng đó vượt trần container → OOM-kill →
    SIGKILL → không `except` nào chạy → run nằm im không lỗi.

    Bản này:

      * đọc bronze **theo trang** trên khoá `(file_id, row_index)` thay vì
        một cú `fetch` cả run;
      * xử lý **từng file một** và **ghi Silver theo lô** ngay sau khi
        xong file đó, thay vì gom cả run rồi mới ghi;
      * đặt `status='cleaning'` + `cleaning_started_at` để watchdog có cái
        mà canh (mig 150) — trước đây trạng thái vẫn là `schema_review`,
        trùng với trạng thái nghỉ hợp lệ nên không ai phân biệt được;
      * ghi `metrics.memory_peak_mb` để lần sau còn đối chiếu số thật.

    **Ngữ nghĩa làm sạch KHÔNG đổi**: luật vẫn chạy trên DataFrame của cả
    một file, đúng như trước. Chia lô cho chính việc áp luật là chuyện
    khác hẳn — khử trùng lặp, ngưỡng ngoại lệ và suy luận ngày/tháng đều
    là quyết định toàn cột, chia nhỏ mà không làm từng luật hiểu lô sẽ
    lặng lẽ đổi kết quả làm sạch. Việc đó tách riêng, không nhét vào PR
    đang sửa lỗi treo.
    """
    enterprise_uuid = UUID(enterprise_id)
    run_uuid = UUID(run_id)
    guard = MemoryGuard(chunk_rows=_clean_chunk_rows())

    # ── 1. Lược đồ + đánh dấu "đang làm sạch" ───────────────────────
    async with acquire_for_tenant(enterprise_id) as conn:
        schema_rows = await conn.fetch(
            """SELECT cs.source_column, cs.canonical_name, cs.data_type,
                      bf.file_id, bf.detected_purpose
               FROM canonical_schemas cs
               JOIN bronze_files bf ON bf.file_id = cs.file_id
               WHERE bf.run_id = $1 AND cs.enterprise_id = $2
               ORDER BY bf.file_id""",
            run_uuid, enterprise_uuid
        )
        if not schema_rows:
            raise ValueError("No confirmed schema found — confirm schema first")

        # Trạng thái phải đổi TRƯỚC khi làm việc nặng: nếu tiến trình chết
        # ở giữa, watchdog cần thấy 'cleaning' chứ không phải 'schema_review'.
        await conn.execute(
            """UPDATE pipeline_runs
                  SET status='cleaning', cleaning_started_at=NOW(), updated_at=NOW()
                WHERE run_id=$1 AND enterprise_id=$2""",
            run_uuid, enterprise_uuid,
        )

    # Build per-file column map: {file_id → {source_col → canonical_name}}
    file_col_map: dict[uuid.UUID, dict[str, str]] = {}
    file_type_map: dict[uuid.UUID, dict[str, str]] = {}
    file_purpose: dict[uuid.UUID, str | None] = {}
    for row in schema_rows:
        fid = row["file_id"]
        file_col_map.setdefault(fid, {})[row["source_column"]] = row["canonical_name"]
        file_type_map.setdefault(fid, {})[row["canonical_name"]] = row["data_type"]
        file_purpose[fid] = row["detected_purpose"]

    # ── 2. Danh sách file của run ───────────────────────────────────
    async with acquire_for_tenant(enterprise_id) as conn:
        file_rows = await conn.fetch(
            """SELECT file_id FROM bronze_files
                WHERE run_id = $1 AND enterprise_id = $2
                ORDER BY file_id""",
            run_uuid, enterprise_uuid,
        )
    file_ids = [r["file_id"] for r in file_rows]
    if not file_ids:
        raise ValueError("No bronze data found for this run")

    # Xoá Silver cũ của run một lần, trước khi ghi lại (idempotent re-apply).
    async with acquire_for_tenant(enterprise_id) as conn:
        await conn.execute(
            "DELETE FROM silver_rows WHERE run_id=$1 AND enterprise_id=$2",
            run_uuid, enterprise_uuid,
        )

    rules_audit: list[dict[str, Any]] = []
    scorecards: dict[uuid.UUID, dict[str, Any]] = {}
    per_file_counts: dict[Any, int] = {}
    silver_total = 0
    applied_rule_ids = [r for r in rule_ids if RULE_BY_ID.get(r)]

    # ── 3. Từng file: đọc theo trang → áp luật → ghi theo lô ────────
    for file_id in file_ids:
        col_map = file_col_map.get(file_id, {})
        data_types = file_type_map.get(file_id, {})
        purpose = file_purpose.get(file_id)

        records, row_ids = await _read_bronze_paged(
            enterprise_id=enterprise_id,
            enterprise_uuid=enterprise_uuid,
            file_id=file_id,
            col_map=col_map,
            guard=guard,
        )
        if not records:
            continue

        df = pd.DataFrame(records)
        records = []  # nhả sớm: DataFrame đã sao chép dữ liệu
        guard.sample()

        # Apply requested rules — W2: kèm dấu vết (thời gian + mẫu trước/sau)
        trace: list[dict] = []
        df, rows_changed = apply_rules_to_df(df, rule_ids, data_types, trace=trace)

        # Stage 4 — 7-dim quality scorecard on the cleaned sheet. Stored
        # per-file so the FE can drill from run → file → dimension → issues.
        scorecards[file_id] = compute_scorecard(df, data_types, purpose)

        # `trace` và `rows_changed` cùng thứ tự, cùng độ dài (mỗi lần gọi luật
        # thành công ghi đúng một mục vào cả hai).
        for (rule_id, col, count), tr in zip(rows_changed, trace):
            rules_audit.append({
                "file_id": file_id,
                "rule_id": rule_id,
                "col": col,
                "rows_affected": count,
                "category": RULE_BY_ID.get(rule_id, {}).get("category", "UNIVERSAL"),
                "duration_ms": tr.get("duration_ms"),
                "samples": tr.get("samples") or [],
            })

        written = await _write_silver_batched(
            enterprise_id=enterprise_id,
            enterprise_uuid=enterprise_uuid,
            run_uuid=run_uuid,
            file_id=file_id,
            df=df,
            row_ids=row_ids,
            applied_rule_ids=applied_rule_ids,
            guard=guard,
        )
        per_file_counts[file_id] = written
        silver_total += written

        del df
        row_ids = []
        guard.sample()

    # ── 4. Kết sổ ───────────────────────────────────────────────────
    async with acquire_for_tenant(enterprise_id) as conn:
        # Record cleaning rules applied (batched — same round-trip concern)
        if rules_audit:
            # W2 (mig 151) — một apply_id cho cả lần làm sạch này: làm sạch
            # lại một run KHÔNG xoá audit cũ, nên dấu vết phải phân biệt lần.
            apply_id = await conn.fetchval("SELECT gen_uuid_v7()")
            await conn.executemany(
                """INSERT INTO cleaning_rules_applied
                   (file_id, enterprise_id, rule_id, rule_category,
                    affected_column, rows_affected, user_approved,
                    apply_id, seq, duration_ms, samples)
                   VALUES ($1,$2,$3,$4,$5,$6,true,$7,$8,$9,$10::jsonb)""",
                [
                    (
                        audit["file_id"],
                        enterprise_uuid,
                        audit["rule_id"],
                        audit["category"],
                        audit.get("col"),
                        audit["rows_affected"],
                        apply_id,
                        seq,
                        audit.get("duration_ms"),
                        json.dumps(audit.get("samples") or [], ensure_ascii=False,
                                   default=str),
                    )
                    for seq, audit in enumerate(rules_audit, start=1)
                ],
            )

        # Aggregate per-file scorecards into a single run-level overall +
        # dimensions JSON. Row-weighted across files so a big sheet with
        # many issues drags the run score down, not a tiny config sheet.
        run_scorecard = _aggregate_scorecards(scorecards)

        await conn.execute(
            """UPDATE pipeline_runs
               SET status='silver_complete',
                   row_count_silver=$1,
                   quality_score=$2,
                   quality_dimensions=$3::jsonb,
                   metrics=$4::jsonb,
                   updated_at=NOW()
               WHERE run_id=$5 AND enterprise_id=$6""",
            silver_total,
            run_scorecard["overall"],
            json.dumps(run_scorecard),
            json.dumps(guard.metrics()),
            run_uuid,
            enterprise_uuid,
        )

    # F-NEW2: notify any open SSE subscriber AFTER the cleaning transaction
    # commits. Outside the `async with acquire_for_tenant` block by design.
    event_bus.publish(run_uuid, {
        "run_id":           str(run_uuid),
        "status":           "silver_complete",
        "row_count_silver": silver_total,
        "updated_at":       datetime.now(timezone.utc).isoformat(),
    })

    # Phase 2.7 P1 — lineage edge emit. One coarse-grained edge per
    # (bronze_file, run) summarising "this file produced N silver rows
    # under run_id". Per-row lineage stays in silver_rows.bronze_row_id
    # for fine-grained drilldown; the edge supports the file-level walk
    # ("where did this gold_view_row come from?" → silver_row → run
    # bundle → bronze_file). Best-effort: failures log + skip, no
    # impact on the primary pipeline.
    if per_file_counts:
        from ..shared.lineage import record_edge as _record_lineage
        for fid, count in per_file_counts.items():
            await _record_lineage(
                enterprise_id=enterprise_uuid,
                from_kind="bronze_file",
                from_id=str(fid),
                to_kind="silver_row",
                # Coarse-grained: to_id = run_id (silver_row aggregate
                # for this run). Walkers querying upstream from a
                # silver_run_id find the source bronze_file directly.
                to_id=str(run_uuid),
                transformation="stage4.clean.apply_rules",
                run_id=run_uuid,
                metadata={
                    "row_count":      count,
                    "quality_score":  run_scorecard["overall"],
                    "rules_applied":  len(rules_audit),
                },
            )

    # K-6 audit: one row per cleaning rule applied. Best-effort — uses
    # its own pool.execute() so the main transaction above already
    # committed when we get here. If audit DB is down, the cleaning
    # still succeeds.
    for audit_entry in rules_audit:
        rule_id = audit_entry["rule_id"]
        await log_decision(
            enterprise_id=str(enterprise_uuid),
            run_id=str(run_uuid),
            decision_type="cleaning_rule",
            subject=f"{rule_id}:{audit_entry.get('col') or '*'}",
            chosen_value="applied",
            confidence=1.0,
            method="user_approved",
            reasoning=(
                f"category={audit_entry.get('category', 'UNIVERSAL')} "
                f"rows_affected={audit_entry['rows_affected']}"
            ),
        )

    # Emit Kafka event so orchestrator knows silver is ready.
    # Topic constant from kafka_topics (G2). UUID payload fields are
    # converted to str so the JSON serializer in send_event doesn't choke
    # on the UUID type — Batch 1 introduced the wrap; keep it after rebase.
    from ..shared import kafka_topics
    await emit(kafka_topics.PIPELINE_SILVER_COMPLETE, {
        "run_id": run_id,
        "enterprise_id": enterprise_id,
        "row_count": silver_total,
    })

    log.info("pipeline.clean.applied",
             run_id=run_id, silver_rows=silver_total,
             rules=rule_ids, **guard.metrics())


def _clean_chunk_rows() -> int:
    """Số dòng bronze đọc mỗi trang. Env để ops hạ xuống trên máy bé mà
    không phải sửa mã."""
    try:
        return max(1000, int(os.getenv("KAORI_CLEAN_CHUNK_ROWS", "100000")))
    except ValueError:
        return 100_000


def _silver_write_batch() -> int:
    """Số dòng Silver mỗi lần `executemany`."""
    try:
        return max(500, int(os.getenv("KAORI_SILVER_WRITE_BATCH", "5000")))
    except ValueError:
        return 5000


async def _read_bronze_paged(
    *,
    enterprise_id: str,
    enterprise_uuid: UUID,
    file_id: uuid.UUID,
    col_map: dict[str, str],
    guard: MemoryGuard,
) -> tuple[list[dict[str, Any]], list[Any]]:
    """Đọc bronze của MỘT file theo trang, trả về (records, row_ids).

    Phân trang theo khoá `(file_id, row_index)` chứ không dùng OFFSET:
    OFFSET phải bỏ qua n dòng đầu mỗi lần nên tổng chi phí là O(n²) —
    với 1 triệu dòng thì riêng việc phân trang đã chậm hơn cả làm sạch.
    Mig 150 thêm chỉ mục cho đúng khoá này.

    Vẫn giữ cả file trong RAM (luật cần DataFrame toàn file). Cái tiết
    kiệm được ở đây là không bao giờ giữ đồng thời Record của asyncpg và
    bản dict dựng lại từ chúng cho CẢ run — đó là hai khối lớn nhất.
    """
    records: list[dict[str, Any]] = []
    row_ids: list[Any] = []
    last_index = -1

    while True:
        limit = guard.chunk_rows
        async with acquire_for_tenant(enterprise_id) as conn:
            page = await conn.fetch(
                """SELECT row_id, row_index, raw_data
                     FROM bronze_rows
                    WHERE file_id = $1 AND enterprise_id = $2 AND row_index > $3
                    ORDER BY row_index
                    LIMIT $4""",
                file_id, enterprise_uuid, last_index, limit,
            )
        if not page:
            break

        for br in page:
            raw = br["raw_data"]
            if isinstance(raw, str):
                raw = json.loads(raw)
            records.append({col_map.get(k, k): v for k, v in raw.items()})
            row_ids.append(br["row_id"])
        last_index = page[-1]["row_index"]
        guard.sample()

        if len(page) < limit:
            break

    return records, row_ids


async def _write_silver_batched(
    *,
    enterprise_id: str,
    enterprise_uuid: UUID,
    run_uuid: UUID,
    file_id: uuid.UUID,
    df: pd.DataFrame,
    row_ids: list[Any],
    applied_rule_ids: list[str],
    guard: MemoryGuard,
) -> int:
    """Ghi Silver của một file theo lô. Trả về số dòng đã ghi.

    Bản cũ gom `silver_records` của CẢ run rồi mới `executemany` một
    lần — danh sách đó (kèm chuỗi JSON của từng dòng) là khối bộ nhớ lớn
    nhất trong toàn bộ quá trình. Ở đây mỗi lô được dựng, gửi đi, rồi
    thả ra ngay.

    Mỗi lô là một transaction riêng. Không còn tính nguyên tử cho cả run,
    nhưng đổi lại không giữ một transaction mở suốt nhiều phút (khoá +
    bloat), và run hỏng giữa chừng đã được watchdog đóng lại + lần chạy
    sau xoá sạch Silver trước khi ghi. Silver dở dang của một run
    `failed` còn có ích để chẩn đoán.
    """
    batch_size = _silver_write_batch()
    surviving = df.index.tolist()
    written = 0
    batch: list[tuple] = []

    for new_idx, orig_idx in enumerate(surviving):
        bronze_row_id = row_ids[orig_idx] if orig_idx < len(row_ids) else None
        row = df.iloc[new_idx]
        row_data = row.where(pd.notna(row), other=None).to_dict()
        # Convert numpy types to native Python for JSON serialisation.
        #
        # `.where(..., other=None)` KHÔNG đủ khi cả dòng là kiểu số: Series
        # float64 ép None thành NaN, NaN sống sót tới `json.dumps` và sinh
        # `NaN` — chuỗi đó không phải JSON hợp lệ, Postgres từ chối cả lô.
        # Dòng hỗn hợp (chuỗi + số) may mắn thành dtype object nên thoát,
        # đó là lý do lỗi này nằm im: nó chỉ nổ với sheet toàn số.
        row_data = {
            k: _json_safe(v.item() if hasattr(v, "item") else v)
            for k, v in row_data.items()
        }
        batch.append((
            file_id,
            enterprise_uuid,
            bronze_row_id,
            run_uuid,
            new_idx,
            json.dumps(row_data),
            applied_rule_ids,
            _compute_quality(row_data),
        ))

        if len(batch) >= batch_size:
            written += await _flush_silver_batch(enterprise_id, batch)
            batch = []
            guard.sample()

    if batch:
        written += await _flush_silver_batch(enterprise_id, batch)
        guard.sample()
    return written


def _json_safe(value: Any) -> Any:
    """NaN / ±Infinity → None. Ba giá trị float này là JSON không hợp lệ;
    để lọt vào `json.dumps` là hỏng cả lô ghi Silver."""
    if isinstance(value, float) and not math.isfinite(value):
        return None
    return value


async def _flush_silver_batch(enterprise_id: str, batch: list[tuple]) -> int:
    async with acquire_for_tenant(enterprise_id) as conn:
        await conn.executemany(
            """INSERT INTO silver_rows
               (file_id, enterprise_id, bronze_row_id, run_id,
                row_index, row_data, applied_rules, quality_score)
               VALUES ($1,$2,$3,$4,$5,$6::jsonb,$7,$8)""",
            batch,
        )
    return len(batch)


def _compute_quality(row_data: dict) -> float:
    """Per-row null-rate kept for the legacy silver_rows.quality_score
    column. The MEANINGFUL Stage 4 score is the run-level scorecard
    persisted to pipeline_runs.quality_dimensions; this per-row scalar
    is a coarse filter useful for "show me the worst 10 rows" queries.
    """
    if not row_data:
        return 0.0
    non_null = sum(1 for v in row_data.values() if v is not None)
    return round(non_null / len(row_data), 4)


def _aggregate_scorecards(scorecards: dict) -> dict[str, Any]:
    """Row-weighted aggregation of per-file scorecards into one run-level
    scorecard. A file with 6000 rows weighs ~30x more than one with 200.

    Dimensions that are None on a file simply drop out of that file's
    contribution — the surviving weights re-scale, same as the
    single-file overall.
    """
    if not scorecards:
        return {"dimensions": {}, "weights": {}, "overall": 0.0,
                "issues": [], "row_count": 0}

    total_rows = sum(sc["row_count"] for sc in scorecards.values()) or 1
    # Per-dim weighted sum + active-row count
    sums:    dict[str, float] = {}
    rows_for_dim: dict[str, int] = {}
    issues:  list[dict] = []
    for sc in scorecards.values():
        n = sc["row_count"]
        for dim, val in sc.get("dimensions", {}).items():
            if val is None or n == 0:
                continue
            sums.setdefault(dim, 0.0)
            rows_for_dim.setdefault(dim, 0)
            sums[dim] += val * n
            rows_for_dim[dim] += n
        issues.extend(sc.get("issues", []))

    dims_out: dict[str, Optional[float]] = {}
    for dim in {"completeness", "validity", "uniqueness",
                "consistency", "timeliness", "accuracy", "integrity"}:
        if dim in sums and rows_for_dim[dim] > 0:
            dims_out[dim] = round(sums[dim] / rows_for_dim[dim], 4)
        else:
            dims_out[dim] = None

    # Default weights — same as quality.py DEFAULT_WEIGHTS
    weights = {"completeness": 0.25, "validity": 0.20, "uniqueness": 0.15,
               "consistency": 0.15, "timeliness": 0.10, "accuracy": 0.10,
               "integrity": 0.05}
    active = {k: v for k, v in dims_out.items() if v is not None}
    used_w = sum(weights[k] for k in active) or 1.0
    overall = sum(active[k] * weights[k] for k in active) / used_w if active else 0.0
    return {
        "dimensions": dims_out,
        "weights":    weights,
        "overall":    round(overall, 4),
        "issues":     issues[:50],  # cap so the JSONB column stays small
        "row_count":  int(total_rows),
    }
