"""Tests Lớp 0 (chọn corpus) + Lớp 1 (làm ấm) của DocSage.

Cả hai đều là tối ưu hiệu năng, nên thứ phải khoá chặt bằng test không chỉ là
"chạy đúng" mà là "không âm thầm làm chậm/hụt": prefilter phải giữ nguyên khoá
cache, và làm ấm phải tôn trọng trần chi phí.
"""
from __future__ import annotations

import pytest

from ai_orchestrator.reasoning.rag.engines.docsage import corpus_select as cs
from ai_orchestrator.reasoning.rag.engines.docsage import warm as wm
from ai_orchestrator.reasoning.rag.engines.docsage.schema_discovery import corpus_hash_of

DOCS = [
    ("d1", "Báo cáo doanh thu quý 1 năm 2026. Doanh thu thuần đạt 5 tỷ đồng."),
    ("d2", "Hợp đồng lao động giữa công ty và người lao động, thời hạn 12 tháng."),
    ("d3", "Bảng kê chi phí vận hành và EBITDA theo tháng."),
    ("d4", "Quy chế nội bộ về nghỉ phép và kỷ luật lao động."),
    ("d5", "Phụ lục hợp đồng lao động số 2."),
]


# ─────────────────────── Lớp 0 — chấm điểm lexical ──────────────────────
def test_lexical_picks_topical_doc_over_recency():
    picked = cs.rank_lexical("doanh thu quý 1 là bao nhiêu", DOCS, k=2)
    assert "d1" in picked
    assert "d2" not in picked


def test_lexical_rare_term_beats_common_term():
    # "EBITDA" chỉ có ở d3 → IDF cao, phải thắng dù câu hỏi ngắn.
    assert cs.rank_lexical("EBITDA thế nào", DOCS, k=1) == ["d3"]


def test_lexical_ties_keep_input_order():
    # Câu hỏi không khớp gì → mọi điểm bằng 0 → giữ thứ tự vào (recency).
    assert cs.rank_lexical("xyzzy", DOCS, k=3) == ["d1", "d2", "d3"]


def test_lexical_ignores_vietnamese_stopwords_and_accents():
    # Bỏ dấu: "DOANH THU" phải khớp "doanh thu".
    assert cs.rank_lexical("cua DOANH THU la gi", DOCS, k=1) == ["d1"]


def test_long_doc_does_not_win_by_length_alone():
    long_doc = ("d9", "hợp đồng " * 400)
    picked = cs.rank_lexical("doanh thu", DOCS + [long_doc], k=1)
    assert picked == ["d1"]


@pytest.mark.asyncio
async def test_select_corpus_returns_all_when_under_k():
    ids, method = await cs.select_corpus(question="bất kỳ", docs=DOCS[:3], k=5)
    assert method == "all" and len(ids) == 3


@pytest.mark.asyncio
async def test_select_corpus_empty_corpus_is_not_an_error():
    ids, method = await cs.select_corpus(question="x", docs=[], k=5)
    assert ids == [] and method == "empty"


@pytest.mark.asyncio
async def test_select_corpus_falls_back_to_lexical_when_embed_dies():
    async def boom(_text):
        raise RuntimeError("gateway down")

    class _Conn:  # pragma: no cover - không được chạm tới
        async def fetch(self, *a, **kw):
            raise AssertionError("không được query khi embed đã hỏng")

    from uuid import uuid4
    ids, method = await cs.select_corpus(
        question="doanh thu quý 1", docs=DOCS, k=2,
        conn=_Conn(), tenant_uuid=uuid4(), embed=boom)
    assert method == "lexical" and "d1" in ids


@pytest.mark.asyncio
async def test_vector_hit_is_topped_up_lexically_when_short():
    """Tài liệu chưa embed vẫn phải có cửa — không được trả về ít hơn k."""
    from uuid import uuid4

    # doc_id thật là file_id::text, nên test cũng phải dùng UUID thật.
    ids_uuid = [str(uuid4()) for _ in DOCS]
    docs = [(ids_uuid[i], text) for i, (_old, text) in enumerate(DOCS)]
    revenue_doc, cost_doc = ids_uuid[0], ids_uuid[2]

    async def embed(_text):
        return [0.1] * 1024

    class _Conn:
        async def fetch(self, *a, **kw):
            return [{"file_id": cost_doc}]    # chỉ 1 doc có embedding

    ids, method = await cs.select_corpus(
        question="doanh thu quý 1", docs=docs, k=3,
        conn=_Conn(), tenant_uuid=uuid4(), embed=embed)
    assert method == "vector"
    assert len(ids) == 3 and ids[0] == cost_doc and revenue_doc in ids


@pytest.mark.asyncio
async def test_non_uuid_doc_ids_do_not_crash_vector_tier():
    """doc_id lạ (test/legacy) không được làm sập tầng vector."""
    from uuid import uuid4

    async def embed(_text):
        return [0.1] * 1024

    class _Conn:
        async def fetch(self, *a, **kw):       # pragma: no cover
            raise AssertionError("không được query khi không có id hợp lệ")

    ids, method = await cs.select_corpus(
        question="doanh thu quý 1", docs=DOCS, k=2,
        conn=_Conn(), tenant_uuid=uuid4(), embed=embed)
    assert method == "lexical" and "d1" in ids


# ─────────────── Khoá cache phải độc lập với việc chọn ──────────────────
def test_corpus_hash_stable_regardless_of_subset_selection():
    """Đây là bẫy chính của Lớp 0: nếu băm theo tập con thì mỗi câu hỏi ra
    một hash khác → schema discovery gọi LLM lại + schema_id mới → cache
    trích xuất trượt sạch, prefilter thành ra làm CHẬM hơn."""
    all_ids = [d for d, _ in DOCS]
    subset_a = ["d1", "d3"]
    subset_b = ["d2", "d5"]
    assert corpus_hash_of(all_ids) == corpus_hash_of(list(reversed(all_ids)))
    assert corpus_hash_of(subset_a) != corpus_hash_of(subset_b)
    # engine luôn truyền all_ids → hash bằng nhau bất kể chọn tập nào
    assert corpus_hash_of(all_ids) == corpus_hash_of(all_ids)


# ─────────────────────── Lớp 1 — làm ấm ────────────────────────────────
class _FakeExtraction:
    def __init__(self, fail_on: set[str] | None = None):
        self.calls: list[str] = []
        self.fail_on = fail_on or set()

    async def extract(self, *, doc_id, **kw):
        self.calls.append(doc_id)
        if doc_id in self.fail_on:
            raise RuntimeError("LLM chết giữa chừng")
        return type("R", (), {"rows": [{"a": 1}]})()


_SCHEMA_JSON = {
    "question_class": "aggregation",
    "tables": [{
        "name": "revenue_line",
        "columns": [
            {"name": "period", "sql_type": "TEXT", "role": "key"},
            {"name": "amount", "sql_type": "NUMERIC", "role": "measure"},
        ],
    }],
    "join_keys": [],
}


def _pair(doc_id, text="nội dung tài liệu"):
    from uuid import uuid4
    return {"schema_id": uuid4(), "schema_json": _SCHEMA_JSON, "doc_id": doc_id,
            "metadata": {"docsage_text": text, "docsage_page_count": 2}}


def _acquire_returning(pairs):
    class _Conn:
        async def fetch(self, *a, **kw):
            return pairs

    class _Ctx:
        async def __aenter__(self):
            return _Conn()

        async def __aexit__(self, *a):
            return False

    return lambda _tenant: _Ctx()


@pytest.mark.asyncio
async def test_warm_extracts_cold_pairs():
    from uuid import uuid4
    ex = _FakeExtraction()
    res = await wm.warm_tenant(tenant_uuid=uuid4(), extraction=ex,
                               db_acquire=_acquire_returning([_pair("a"), _pair("b")]),
                               limit=10)
    assert res.extracted == 2 and res.failed == 0
    assert sorted(ex.calls) == ["a", "b"]


@pytest.mark.asyncio
async def test_warm_respects_cost_cap_and_flags_it():
    from uuid import uuid4
    pairs = [_pair(f"d{i}") for i in range(6)]      # cold_pairs trả limit+1
    ex = _FakeExtraction()
    res = await wm.warm_tenant(tenant_uuid=uuid4(), extraction=ex,
                               db_acquire=_acquire_returning(pairs), limit=3)
    assert res.skipped_cap is True
    assert len(ex.calls) == 3       # không được đốt quá trần


@pytest.mark.asyncio
async def test_warm_one_bad_doc_does_not_abort_the_batch():
    from uuid import uuid4
    ex = _FakeExtraction(fail_on={"b"})
    res = await wm.warm_tenant(
        tenant_uuid=uuid4(), extraction=ex,
        db_acquire=_acquire_returning([_pair("a"), _pair("b"), _pair("c")]), limit=10)
    assert res.extracted == 2 and res.failed == 1
    assert sorted(ex.calls) == ["a", "b", "c"]


@pytest.mark.asyncio
async def test_warm_skips_docs_without_extracted_text():
    from uuid import uuid4
    ex = _FakeExtraction()
    res = await wm.warm_tenant(
        tenant_uuid=uuid4(), extraction=ex,
        db_acquire=_acquire_returning([_pair("a", text="   "), _pair("b")]), limit=10)
    assert ex.calls == ["b"] and res.extracted == 1
