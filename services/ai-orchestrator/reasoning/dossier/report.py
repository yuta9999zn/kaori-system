"""Ráp báo cáo A-F cho một bộ hồ sơ gọi vốn.

A bản đồ hồ sơ · B mâu thuẫn chéo · C rủi ro · D khung phân tích (SWOT) ·
E đường đi · F chỗ chưa đủ căn cứ.

Rule-first: A, B, C, E, F và điểm sẵn sàng đều tính bằng Python từ claim đã
trích — chạy lại là ra đúng kết quả cũ. LLM chỉ chạm vào đúng hai chỗ: trích
claim (module :mod:`claims`) và diễn giải SWOT ở phần D. Qwen chết thì báo
cáo vẫn ra, chỉ thiếu phần D và ``degraded=True`` (Tenet 13).

:func:`assemble` thuần tuý — không I/O — nên test được không cần DB.
"""
from __future__ import annotations

import json

import structlog

from ..document_analyzer import scan_risks
from . import claims as claims_mod
from .contradictions import analyse
from .kinds import DOC_KIND_BY_KEY, DOC_KINDS, REQUIRED_KINDS

log = structlog.get_logger()

_MAX_RISKS = 25

# Trừ điểm sẵn sàng — công khai để người dùng hiểu vì sao mình bị trừ.
_PENALTY_MISSING_REQUIRED = 0.15
_PENALTY_BY_SEVERITY = {"high": 0.12, "medium": 0.06, "low": 0.02}
_PENALTY_RISK_EACH = 0.01
_PENALTY_RISK_CAP = 0.10


def _coverage(members: list[dict]) -> dict:
    """Phần A — loại nào có, loại nào thiếu, mục nào bên trong còn trống."""
    present = {m["doc_kind"] for m in members}
    items = []
    for kind in DOC_KINDS:
        items.append({
            "doc_kind": kind.key,
            "label_vi": kind.label_vi,
            "required": kind.required,
            "present": kind.key in present,
            "expected_sections": list(kind.expected_sections),
        })
    missing_required = [k for k in REQUIRED_KINDS if k not in present]
    return {
        "items": items,
        "present_count": len(present),
        "total_count": len(DOC_KINDS),
        "missing_required": missing_required,
    }


def _gaps(coverage: dict, unverifiable: list[dict], claim_count: int) -> list[dict]:
    """Phần F — nói thẳng chỗ không đủ căn cứ, thay vì đoán bừa (K-3)."""
    out: list[dict] = []
    for kind_key in coverage["missing_required"]:
        kind = DOC_KIND_BY_KEY[kind_key]
        out.append({
            "kind": "missing_document",
            "label_vi": kind.label_vi,
            "message": (f"Thiếu {kind.label_vi} — chưa đối chiếu chéo được các con số "
                        f"lẽ ra tài liệu này phải khẳng định."),
        })
    for u in unverifiable:
        out.append({"kind": "unverifiable", "label_vi": u.get("label_vi", ""),
                    "message": u.get("message", ""), "sources": u.get("sources", [])})
    if claim_count == 0:
        out.append({
            "kind": "no_claims",
            "label_vi": "Không trích được số liệu",
            "message": ("Không đọc được con số nào từ các tài liệu đã nộp — có thể file "
                        "là ảnh scan chưa OCR. Chưa đủ căn cứ để kết luận bất cứ điều gì."),
        })
    return out


def _next_steps(contradictions: list[dict], coverage: dict, risks: list[dict]) -> list[dict]:
    """Phần E — việc nên làm tiếp, mỗi việc chỉ rõ nó chữa cái gì ở trên."""
    steps: list[dict] = []
    for c in [x for x in contradictions if x["severity"] == "high"]:
        steps.append({
            "priority": len(steps) + 1,
            "action": f"Thống nhất lại: {c['label_vi']}",
            "why": c["message"],
            "fixes": "contradiction",
        })
    for kind_key in coverage["missing_required"]:
        steps.append({
            "priority": len(steps) + 1,
            "action": f"Bổ sung {DOC_KIND_BY_KEY[kind_key].label_vi}",
            "why": "Nhà đầu tư luôn hỏi tới tài liệu này; thiếu là mất điểm ngay vòng sàng lọc.",
            "fixes": "coverage",
        })
    for c in [x for x in contradictions if x["severity"] == "medium"]:
        steps.append({
            "priority": len(steps) + 1,
            "action": f"Rà lại: {c['label_vi']}",
            "why": c["message"],
            "fixes": "contradiction",
        })
    high_risks = [r for r in risks if r.get("severity") == "high"]
    if high_risks:
        steps.append({
            "priority": len(steps) + 1,
            "action": "Soát các điều khoản có rủi ro pháp lý",
            "why": ("Hồ sơ có "
                    + ", ".join(sorted({str(r.get("keyword", "")) for r in high_risks})[:5])
                    + " — cần luật sư đọc trước khi ký."),
            "fixes": "risk",
        })
    return steps[:8]


def _readiness(coverage: dict, contradictions: list[dict], risks: list[dict]) -> float:
    score = 1.0
    score -= _PENALTY_MISSING_REQUIRED * len(coverage["missing_required"])
    for c in contradictions:
        score -= _PENALTY_BY_SEVERITY.get(c["severity"], 0.0)
    high_risk_count = sum(1 for r in risks if r.get("severity") == "high")
    score -= min(_PENALTY_RISK_CAP, _PENALTY_RISK_EACH * high_risk_count)
    return round(max(0.0, min(1.0, score)), 4)


def assemble(*, members: list[dict], claims: list, risks: list[dict],
             framework: dict | None = None, model: str = "rules-only",
             degraded: bool = False) -> dict:
    """Ghép các mảnh đã tính thành báo cáo hoàn chỉnh. Thuần tuý, không I/O."""
    coverage = _coverage(members)
    contradictions, unverifiable = analyse(claims)
    risks = sorted(risks, key=lambda r: 0 if r.get("severity") == "high" else 1)[:_MAX_RISKS]
    return {
        "readiness": _readiness(coverage, contradictions, risks),
        "coverage": coverage,
        "claims": [c.as_dict() for c in claims],
        "contradictions": contradictions,
        "risks": risks,
        "framework": framework or {},
        "next_steps": _next_steps(contradictions, coverage, risks),
        "gaps": _gaps(coverage, unverifiable, len(claims)),
        "model": model,
        "degraded": degraded,
    }


# --------------------------------------------------------------------------
# Phần D — SWOT (K-10: SWOT là khung chính, phụ thêm là tuỳ chọn)
# --------------------------------------------------------------------------
_SWOT_PROMPT = """Bạn đang tư vấn cho một startup chuẩn bị gọi vốn. \
Dưới đây là các dữ kiện đã được KIỂM CHỨNG từ bộ hồ sơ của họ.

CHỈ dùng dữ kiện bên dưới — không thêm thông tin ngoài, không bịa con số.
Dữ kiện quá mỏng để kết luận mục nào thì để mảng đó RỖNG, đừng cố điền cho đủ.

DỮ KIỆN:
{facts}

Trả về DUY NHẤT một JSON object:
{{"strengths": ["…"], "weaknesses": ["…"], "opportunities": ["…"], "threats": ["…"]}}
Mỗi mảng tối đa 4 ý, mỗi ý một câu tiếng Việt ngắn.
"""


def _facts_block(claims: list, contradictions: list[dict], coverage: dict) -> str:
    lines: list[str] = []
    for c in claims[:30]:
        spec_label = c.key
        lines.append(f"- {spec_label}: {c.value_text} (nguồn: {c.doc_kind})")
    for c in contradictions[:10]:
        lines.append(f"- MÂU THUẪN ({c['severity']}): {c['message']}")
    if coverage["missing_required"]:
        lines.append("- THIẾU TÀI LIỆU: " + ", ".join(
            DOC_KIND_BY_KEY[k].label_vi for k in coverage["missing_required"]))
    return "\n".join(lines) or "(không có dữ kiện nào)"


async def build_swot(*, claims: list, contradictions: list[dict], coverage: dict,
                     enterprise_id: str) -> dict:
    """SWOT diễn giải trên dữ kiện đã kiểm chứng, không đọc lại file thô."""
    facts = _facts_block(claims, contradictions, coverage)
    if facts.startswith("(không"):
        return {}
    try:
        from ...engine.llm_router import llm_router
    except Exception:  # pragma: no cover - import guard
        return {}
    try:
        raw = await llm_router.complete(
            prompt=_SWOT_PROMPT.format(facts=facts),
            task="dossier_swot",
            consent_external=False,   # K-4
            enterprise_id=enterprise_id,
            run_id=None,
            max_tokens=800,
        )
    except Exception as e:  # pragma: no cover - LLM degrade
        log.warning("dossier.swot.llm_failed", error=str(e))
        return {}

    s, e_ = (raw or "").find("{"), (raw or "").rfind("}")
    if s < 0 or e_ <= s:
        return {}
    try:
        obj = json.loads(raw[s:e_ + 1])
    except (ValueError, TypeError):
        return {}
    if not isinstance(obj, dict):
        return {}
    out = {k: [str(x) for x in (obj.get(k) or [])][:4]
           for k in ("strengths", "weaknesses", "opportunities", "threats")}
    return {"primary": "SWOT", **out}


# --------------------------------------------------------------------------
# Chạy thật (có I/O)
# --------------------------------------------------------------------------
async def analyse_documents(*, docs: list[dict], enterprise_id: str) -> tuple[list, list[dict]]:
    """``docs`` = [{doc_id, doc_kind, text}] → (claims, risks). LLM hỏng thì claims rỗng."""
    all_claims: list = []
    all_risks: list[dict] = []
    for d in docs:
        text = d.get("text") or ""
        if not text.strip():
            continue
        for r in scan_risks(text):
            all_risks.append({**r, "doc_id": str(d["doc_id"]), "doc_kind": d["doc_kind"]})
        all_claims.extend(await claims_mod.extract_claims(
            text=text, doc_id=str(d["doc_id"]), doc_kind=d["doc_kind"],
            enterprise_id=enterprise_id))
    return all_claims, all_risks


async def build_report(*, members: list[dict], docs: list[dict], enterprise_id: str) -> dict:
    """Luồng đầy đủ: trích claim → đối chiếu → SWOT → ráp báo cáo."""
    claims, risks = await analyse_documents(docs=docs, enterprise_id=enterprise_id)
    degraded = bool(docs) and not claims

    coverage = _coverage(members)
    contradictions, _ = analyse(claims)
    framework = await build_swot(claims=claims, contradictions=contradictions,
                                 coverage=coverage, enterprise_id=enterprise_id)

    return assemble(members=members, claims=claims, risks=risks, framework=framework,
                    model="qwen2.5-local" if claims else "rules-only",
                    degraded=degraded or not framework)
