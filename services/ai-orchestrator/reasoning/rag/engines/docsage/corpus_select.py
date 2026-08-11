"""Lớp 0 — chọn tài liệu liên quan TRƯỚC khi trích xuất.

Trước đây engine lấy 20 tài liệu mới nhất rồi trích xuất tất, nghĩa là hỏi
về doanh thu vẫn đi đọc hợp đồng lao động: mỗi tài liệu là một lần gọi LLM,
nên phần lớn chi phí của một câu hỏi bị đốt vào tài liệu không liên quan.

Ba tầng, tầng nào rẻ chạy trước:

1. **Vector** — có sẵn embedding trong ``bronze_file_embeddings`` (bge-m3,
   mig 133) thì embed câu hỏi rồi ``<=>`` một phát, ~ms.
2. **Lexical** — chấm điểm trùng từ khoá có IDF, THUẦN PYTHON, không I/O.
   Luôn chạy được: dùng để lấp chỗ cho tài liệu chưa có embedding, và làm
   phương án dự phòng khi embed hỏng.
3. **Recency** — hết cách thì quay về thứ tự cũ (mới nhất trước).

Không bao giờ trả rỗng khi corpus khác rỗng: chọn nhầm còn cứu được ở bước
sau, chứ chọn rỗng là câu hỏi chết.
"""
from __future__ import annotations

import math
import os
import re
import unicodedata
from uuid import UUID

import structlog

log = structlog.get_logger()

# Từ quá phổ biến trong câu hỏi nghiệp vụ VN — giữ lại chỉ làm nhiễu điểm.
_STOPWORDS = {
    "la", "cua", "va", "co", "cho", "trong", "voi", "den", "tu", "theo",
    "nao", "bao", "nhieu", "the", "gi", "vi", "sao", "khong", "duoc", "cac",
    "nhung", "mot", "nay", "do", "ra", "ve", "tai", "hay", "thi", "ma",
    "hoi", "xem", "cho_toi", "toi", "minh", "anh", "chi", "em",
}


def _topk_default() -> int:
    return int(os.getenv("KAORI_DOCSAGE_TOPK", "5"))


def _tokens(text: str) -> list[str]:
    """Chuẩn hoá bỏ dấu + tách từ. Bỏ dấu để 'doanh thu' khớp 'Doanh Thu'."""
    s = unicodedata.normalize("NFKD", str(text or "").casefold())
    s = "".join(c for c in s if not unicodedata.combining(c))
    s = s.replace("đ", "d")
    return [t for t in re.split(r"[^a-z0-9]+", s) if len(t) > 1 and t not in _STOPWORDS]


def score_lexical(question: str, docs: list[tuple[str, str]]) -> dict[str, float]:
    """Điểm liên quan thuần tính toán cho từng tài liệu.

    IDF để một từ hiếm ("EBITDA") nặng hơn từ có mặt khắp nơi ("công ty"),
    chia log độ dài để tài liệu dài không thắng chỉ vì dài.
    """
    q_terms = set(_tokens(question))
    if not q_terms or not docs:
        return {doc_id: 0.0 for doc_id, _ in docs}

    doc_tokens = {doc_id: _tokens(text) for doc_id, text in docs}
    n_docs = len(docs)
    df = {t: sum(1 for toks in doc_tokens.values() if t in toks) for t in q_terms}

    scores: dict[str, float] = {}
    for doc_id, toks in doc_tokens.items():
        if not toks:
            scores[doc_id] = 0.0
            continue
        counts: dict[str, int] = {}
        for t in toks:
            if t in q_terms:
                counts[t] = counts.get(t, 0) + 1
        total = 0.0
        for term, c in counts.items():
            idf = math.log((n_docs + 1) / (df.get(term, 0) + 1)) + 1.0
            total += (1.0 + math.log(c)) * idf
        scores[doc_id] = total / math.log(len(toks) + 2)
    return scores


def rank_lexical(question: str, docs: list[tuple[str, str]], k: int) -> list[str]:
    """Top-k doc_id theo điểm lexical; hoà điểm thì giữ nguyên thứ tự vào
    (engine đưa vào theo recency nên hoà = ưu tiên tài liệu mới hơn)."""
    scores = score_lexical(question, docs)
    order = {doc_id: i for i, (doc_id, _) in enumerate(docs)}
    ranked = sorted(docs, key=lambda d: (-scores[d[0]], order[d[0]]))
    return [doc_id for doc_id, _ in ranked[:k]]


def _as_uuids(ids: list[str]) -> list[UUID]:
    """doc_id lẽ ra luôn là file_id::text, nhưng một id lạ không được phép
    làm sập cả tầng vector — bỏ qua nó, phần còn lại vẫn tra được."""
    out: list[UUID] = []
    for d in ids:
        try:
            out.append(UUID(d))
        except (ValueError, AttributeError, TypeError):
            continue
    return out


async def _rank_vector(conn, tenant_uuid: UUID, query_vec: list[float],
                       candidate_ids: list[str], k: int) -> list[str]:
    """Xếp hạng bằng embedding đã lưu. Tài liệu chưa embed thì không ra ở đây."""
    uuids = _as_uuids(candidate_ids)
    if not uuids:
        return []
    rows = await conn.fetch(
        """SELECT file_id::text AS file_id
           FROM bronze_file_embeddings
           WHERE enterprise_id = $1
             AND file_id = ANY($2::uuid[])
           ORDER BY embedding <=> $3::vector
           LIMIT $4""",
        tenant_uuid, uuids, str(query_vec), k)
    return [r["file_id"] for r in rows]


async def select_corpus(
    *,
    question: str,
    docs: list[tuple[str, str]],
    k: int | None = None,
    conn=None,
    tenant_uuid: UUID | None = None,
    embed=None,
) -> tuple[list[str], str]:
    """Chọn tối đa ``k`` tài liệu liên quan nhất. Trả ``(doc_ids, method)``.

    ``embed`` là coroutine ``(text) -> list[float]``; không truyền thì bỏ
    thẳng sang tầng lexical.
    """
    k = k or _topk_default()
    if not docs:
        return [], "empty"
    if len(docs) <= k:
        return [d for d, _ in docs], "all"

    candidate_ids = [d for d, _ in docs]

    if embed is not None and conn is not None and tenant_uuid is not None:
        try:
            vec = await embed(question)
            picked = await _rank_vector(conn, tenant_uuid, vec, candidate_ids, k)
            if picked:
                # Tài liệu chưa có embedding vẫn phải có cửa — lấp phần còn
                # thiếu bằng lexical thay vì trả về ít hơn k.
                if len(picked) < k:
                    rest = [d for d in docs if d[0] not in set(picked)]
                    picked += [d for d in rank_lexical(question, rest, k - len(picked))]
                return picked[:k], "vector"
        except Exception as e:
            log.warning("docsage.corpus_select.vector_failed", error=str(e))

    return rank_lexical(question, docs, k), "lexical"
