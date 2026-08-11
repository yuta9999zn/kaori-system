"""Bộ hồ sơ gọi vốn — gom 6 loại tài liệu tĩnh rồi phân tích CẢ BỘ (mig 145).

Lõi sản phẩm sau re-core 2026-08-03: khác biệt nằm ở chỗ đọc cả bộ và bắt
MÂU THUẪN CHÉO giữa các tài liệu, kèm trích dẫn nguồn — thứ mà công cụ đọc
từng-file-một không thấy được.

Phân tích chạy NGOÀI request path (PR #258: LLM không bao giờ chạy không giới
hạn trong request) — POST /analyze trả 202 ngay rồi ghi báo cáo ở background.
Text tài liệu lấy từ ``bronze_files.metadata.docsage_text`` (Stage 6 D2), không
đọc lại file thô. RLS K-1 qua acquire_for_tenant; K-12 tenant chỉ từ JWT.

CỐ Ý không khai `llm_task_routing` cho ``dossier_claims`` / ``dossier_swot``:
khi thiếu rule, routing.py rơi về model nội bộ theo env ``OLLAMA_MODEL`` và
BỎ QUA consent_external hoàn toàn (llm-gateway routing.py) — tức hồ sơ gọi vốn
không bao giờ rời máy kể cả khi tenant đã bật gửi ra ngoài. Đó chính là điểm
bán của sản phẩm, nên để nó là mặc định-không-thể-lỡ tay thay vì một dòng
cấu hình ai đó sửa nhầm. Thêm rule = mở đường ra vendor, phải có chủ đích.
"""
from __future__ import annotations

import json
from typing import Optional
from uuid import UUID

import structlog
from fastapi import APIRouter, BackgroundTasks, Header, HTTPException, Path, Query
from pydantic import BaseModel, Field

from ..reasoning.dossier.kinds import DOC_KINDS, DOC_KIND_BY_KEY
from ..reasoning.dossier.report import build_report
from ..shared.db import acquire_for_tenant

log = structlog.get_logger()
router = APIRouter()

_STAGES = ("pre_seed", "seed", "series_a", "khac")
_KIND_KEYS = tuple(k.key for k in DOC_KINDS)


# ─────────────────────────── models ─────────────────────────────────────
class DossierCreate(BaseModel):
    name_vi: str = Field(..., min_length=1, max_length=300)
    stage: str = Field("pre_seed", pattern="^(pre_seed|seed|series_a|khac)$")
    note: Optional[str] = None


class MemberAdd(BaseModel):
    doc_id: UUID
    doc_kind: str = Field(..., description="1 trong 6 loại đã khoá")


# ─────────────────────────── dossiers ───────────────────────────────────
@router.get("/dossier-kinds")
async def list_kinds():
    """Hợp đồng đầu vào đã khoá — FE dựng bước chọn loại tài liệu từ đây,
    không hardcode 6 loại ở phía FE."""
    return {"items": [{
        "doc_kind": k.key,
        "label_vi": k.label_vi,
        "required": k.required,
        "expected_sections": list(k.expected_sections),
    } for k in DOC_KINDS], "stages": list(_STAGES)}


@router.post("/dossiers", status_code=201)
async def create_dossier(
    body: DossierCreate,
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    x_user_id: Optional[UUID] = Header(None, alias="X-User-ID"),
):
    async with acquire_for_tenant(x_enterprise_id) as conn:
        row = await conn.fetchrow(
            """INSERT INTO dossier (enterprise_id, name_vi, stage, note, created_by)
               VALUES ($1, $2, $3, $4, $5)
               RETURNING dossier_id, external_ref, created_at""",
            x_enterprise_id, body.name_vi, body.stage, body.note, x_user_id)
    return {"dossier_id": str(row["dossier_id"]), "external_ref": row["external_ref"],
            "name_vi": body.name_vi, "stage": body.stage, "status": "draft",
            "created_at": row["created_at"].isoformat()}


@router.get("/dossiers")
async def list_dossiers(
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    limit: int = Query(50, ge=1, le=200),
):
    async with acquire_for_tenant(x_enterprise_id) as conn:
        rows = await conn.fetch(
            """SELECT d.dossier_id, d.external_ref, d.name_vi, d.stage, d.status,
                      d.created_at,
                      (SELECT COUNT(*) FROM dossier_member m
                        WHERE m.dossier_id = d.dossier_id) AS member_count,
                      (SELECT r.readiness FROM dossier_report r
                        WHERE r.dossier_id = d.dossier_id
                        ORDER BY r.created_at DESC LIMIT 1) AS readiness
               FROM dossier d
               WHERE d.enterprise_id = $1 AND d.deleted_at IS NULL
               ORDER BY d.created_at DESC
               LIMIT $2""", x_enterprise_id, limit)
    return {"items": [{
        "dossier_id": str(r["dossier_id"]), "external_ref": r["external_ref"],
        "name_vi": r["name_vi"], "stage": r["stage"], "status": r["status"],
        "member_count": r["member_count"],
        "readiness": float(r["readiness"]) if r["readiness"] is not None else None,
        "created_at": r["created_at"].isoformat(),
    } for r in rows]}


@router.get("/dossiers/{dossier_id}")
async def get_dossier(
    dossier_id: UUID = Path(...),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    async with acquire_for_tenant(x_enterprise_id) as conn:
        row = await conn.fetchrow(
            """SELECT dossier_id, external_ref, name_vi, stage, status, note, created_at
               FROM dossier
               WHERE dossier_id = $1 AND enterprise_id = $2 AND deleted_at IS NULL""",
            dossier_id, x_enterprise_id)
        if row is None:
            raise HTTPException(status_code=404, detail="Không tìm thấy bộ hồ sơ")
        members = await _fetch_members(conn, dossier_id)
    return {
        "dossier_id": str(row["dossier_id"]), "external_ref": row["external_ref"],
        "name_vi": row["name_vi"], "stage": row["stage"], "status": row["status"],
        "note": row["note"], "created_at": row["created_at"].isoformat(),
        "members": [{
            "doc_id": str(m["doc_id"]), "doc_kind": m["doc_kind"],
            "doc_kind_label": DOC_KIND_BY_KEY[m["doc_kind"]].label_vi,
            "name_vi": m["name_vi"],
        } for m in members],
    }


# ─────────────────────────── members ────────────────────────────────────
async def _fetch_members(conn, dossier_id: UUID) -> list[dict]:
    rows = await conn.fetch(
        """SELECT m.doc_id, m.doc_kind, f.name_vi, f.file_id
           FROM dossier_member m
           JOIN document_repository_file f ON f.doc_id = m.doc_id  -- tenant-filter-lint: allow
           WHERE m.dossier_id = $1
           ORDER BY m.added_at""", dossier_id)
    return [dict(r) for r in rows]


@router.post("/dossiers/{dossier_id}/members", status_code=201)
async def add_member(
    body: MemberAdd,
    dossier_id: UUID = Path(...),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    """Gắn một tài liệu của Kho vào bộ hồ sơ.

    Mỗi loại giữ đúng một bản hiện hành: nộp bản mới cho loại đã có thì THAY
    bản cũ (đúng quy tắc tài liệu tĩnh — không dựng lịch sử ở đây, versioning
    đã nằm ở document_repository_file).
    """
    if body.doc_kind not in _KIND_KEYS:
        raise HTTPException(
            status_code=422,
            detail=f"doc_kind phải là 1 trong: {', '.join(_KIND_KEYS)}")

    async with acquire_for_tenant(x_enterprise_id) as conn:
        owner = await conn.fetchrow(
            "SELECT 1 FROM dossier WHERE dossier_id = $1 AND enterprise_id = $2 AND deleted_at IS NULL",
            dossier_id, x_enterprise_id)
        if owner is None:
            raise HTTPException(status_code=404, detail="Không tìm thấy bộ hồ sơ")
        doc = await conn.fetchrow(
            """SELECT doc_id FROM document_repository_file
               WHERE doc_id = $1 AND enterprise_id = $2
                 AND is_current AND deleted_at IS NULL""",
            body.doc_id, x_enterprise_id)
        if doc is None:
            raise HTTPException(status_code=404, detail="Không tìm thấy tài liệu trong Kho")

        row = await conn.fetchrow(
            """INSERT INTO dossier_member (dossier_id, enterprise_id, doc_id, doc_kind)
               VALUES ($1, $2, $3, $4)
               ON CONFLICT (dossier_id, doc_kind)
               DO UPDATE SET doc_id = EXCLUDED.doc_id, added_at = NOW()
               RETURNING member_id""",
            dossier_id, x_enterprise_id, body.doc_id, body.doc_kind)
    return {"member_id": str(row["member_id"]), "doc_id": str(body.doc_id),
            "doc_kind": body.doc_kind,
            "doc_kind_label": DOC_KIND_BY_KEY[body.doc_kind].label_vi}


@router.delete("/dossiers/{dossier_id}/members/{doc_kind}", status_code=204)
async def remove_member(
    dossier_id: UUID = Path(...),
    doc_kind: str = Path(...),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    async with acquire_for_tenant(x_enterprise_id) as conn:
        await conn.execute(
            """DELETE FROM dossier_member
               WHERE dossier_id = $1 AND doc_kind = $2 AND enterprise_id = $3""",
            dossier_id, doc_kind, x_enterprise_id)
    return None


# ─────────────────────────── analysis ───────────────────────────────────
async def _load_docs(conn, members: list[dict]) -> list[dict]:
    """Ghép text đã trích (Stage 6 D2) vào từng member. File chưa trích → bỏ."""
    file_ids = [m["file_id"] for m in members if m.get("file_id")]
    texts: dict[str, str] = {}
    if file_ids:
        rows = await conn.fetch(
            """SELECT file_id::text AS file_id, metadata FROM bronze_files
               WHERE file_id = ANY($1::uuid[])""", file_ids)
        for r in rows:
            md = r["metadata"]
            if isinstance(md, str):
                try:
                    md = json.loads(md)
                except (ValueError, TypeError):
                    md = {}
            texts[r["file_id"]] = (md or {}).get("docsage_text") or ""

    out: list[dict] = []
    for m in members:
        text = texts.get(str(m.get("file_id")), "")
        if text.strip():
            out.append({"doc_id": m["doc_id"], "doc_kind": m["doc_kind"], "text": text})
    return out


async def _run_analysis(dossier_id: UUID, enterprise_id: UUID) -> None:
    """Chạy nền — không bao giờ ném ra ngoài, hỏng thì đánh dấu failed."""
    try:
        async with acquire_for_tenant(enterprise_id) as conn:
            members = await _fetch_members(conn, dossier_id)
            docs = await _load_docs(conn, members)

        report = await build_report(
            members=[{"doc_kind": m["doc_kind"], "doc_id": str(m["doc_id"])} for m in members],
            docs=docs, enterprise_id=str(enterprise_id))

        async with acquire_for_tenant(enterprise_id) as conn:
            await conn.execute(
                """INSERT INTO dossier_report
                       (dossier_id, enterprise_id, readiness, coverage, claims,
                        contradictions, risks, framework, next_steps, gaps, model, degraded)
                   VALUES ($1, $2, $3, $4::jsonb, $5::jsonb, $6::jsonb, $7::jsonb,
                           $8::jsonb, $9::jsonb, $10::jsonb, $11, $12)""",
                dossier_id, enterprise_id, report["readiness"],
                json.dumps(report["coverage"], ensure_ascii=False),
                json.dumps(report["claims"], ensure_ascii=False),
                json.dumps(report["contradictions"], ensure_ascii=False),
                json.dumps(report["risks"], ensure_ascii=False),
                json.dumps(report["framework"], ensure_ascii=False),
                json.dumps(report["next_steps"], ensure_ascii=False),
                json.dumps(report["gaps"], ensure_ascii=False),
                report["model"], report["degraded"])
            await conn.execute(
                "UPDATE dossier SET status = 'ready', updated_at = NOW() WHERE dossier_id = $1",
                dossier_id)
    except Exception as e:  # pragma: no cover - background guard
        log.warning("dossier.analyse_failed", dossier_id=str(dossier_id), error=str(e))
        try:
            async with acquire_for_tenant(enterprise_id) as conn:
                await conn.execute(
                    "UPDATE dossier SET status = 'failed', updated_at = NOW() WHERE dossier_id = $1",
                    dossier_id)
        except Exception:
            pass


@router.post("/dossiers/{dossier_id}/analyze", status_code=202)
async def analyze_dossier(
    background: BackgroundTasks,
    dossier_id: UUID = Path(...),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    """Kích hoạt phân tích. Trả 202 ngay; báo cáo lấy ở GET /report."""
    async with acquire_for_tenant(x_enterprise_id) as conn:
        row = await conn.fetchrow(
            "SELECT 1 FROM dossier WHERE dossier_id = $1 AND enterprise_id = $2 AND deleted_at IS NULL",
            dossier_id, x_enterprise_id)
        if row is None:
            raise HTTPException(status_code=404, detail="Không tìm thấy bộ hồ sơ")
        members = await _fetch_members(conn, dossier_id)
        if not members:
            raise HTTPException(status_code=409,
                                detail="Bộ hồ sơ chưa có tài liệu nào để phân tích")
        await conn.execute(
            "UPDATE dossier SET status = 'analyzing', updated_at = NOW() WHERE dossier_id = $1",
            dossier_id)

    background.add_task(_run_analysis, dossier_id, x_enterprise_id)
    return {"status": "analyzing", "dossier_id": str(dossier_id),
            "member_count": len(members)}


@router.get("/dossiers/{dossier_id}/report")
async def get_report(
    dossier_id: UUID = Path(...),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    """Báo cáo A-F mới nhất. Chưa phân tích lần nào → 404 kèm gợi ý."""
    async with acquire_for_tenant(x_enterprise_id) as conn:
        row = await conn.fetchrow(
            """SELECT report_id, readiness, coverage, claims, contradictions, risks,
                      framework, next_steps, gaps, model, degraded, created_at
               FROM dossier_report
               WHERE dossier_id = $1 AND enterprise_id = $2
               ORDER BY created_at DESC LIMIT 1""",
            dossier_id, x_enterprise_id)
    if row is None:
        raise HTTPException(status_code=404,
                            detail="Chưa có báo cáo — gọi POST /dossiers/{id}/analyze trước")

    def _j(v):
        return json.loads(v) if isinstance(v, str) else v

    return {
        "report_id": str(row["report_id"]),
        "readiness": float(row["readiness"]),
        "coverage": _j(row["coverage"]),
        "claims": _j(row["claims"]),
        "contradictions": _j(row["contradictions"]),
        "risks": _j(row["risks"]),
        "framework": _j(row["framework"]),
        "next_steps": _j(row["next_steps"]),
        "gaps": _j(row["gaps"]),
        "model": row["model"],
        "degraded": row["degraded"],
        "created_at": row["created_at"].isoformat(),
    }
