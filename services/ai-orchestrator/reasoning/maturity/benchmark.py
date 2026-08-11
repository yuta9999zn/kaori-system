"""Mốc so sánh theo ngành — NỀN dựng ở GĐ1f, bật thật ở GĐ2.

Quyết định sản phẩm (anh chốt 11/08): số tự tính ẨN DANH từ chính các
tenant Kaori, KHÔNG seed số ngoài. Chưa đủ số doanh nghiệp thì nói thật
"chưa đủ dữ liệu ngành để so sánh" — bịa một mốc ngành còn tệ hơn không
có gì, vì khách sẽ ra quyết định theo nó (K-3, |OR|).

Cross-tenant có chủ đích: tổng hợp toàn ngành qua ``acquire_cross_tenant``
(admin_bypass policies). File này phải nằm trong PATH_ALLOWLIST của
``scripts/check-tenant-filter.py``. Không lưu tenant nào đóng góp gì —
snapshot chỉ giữ trung vị / p75 / số lượng DN.
"""
from __future__ import annotations

import os
from typing import Any, Optional

import structlog

from ...shared.db import acquire_cross_tenant

log = structlog.get_logger()


def _envi(name: str, default: int) -> int:
    try:
        return int(os.getenv(name, "") or default)
    except ValueError:
        return default


def _percentile(sorted_vals: list[float], q: float) -> float:
    """Nội suy tuyến tính — tránh phụ thuộc numpy cho một phép đơn giản."""
    if not sorted_vals:
        return 0.0
    if len(sorted_vals) == 1:
        return sorted_vals[0]
    pos = (len(sorted_vals) - 1) * q
    lo, hi = int(pos), min(int(pos) + 1, len(sorted_vals) - 1)
    frac = pos - lo
    return sorted_vals[lo] * (1 - frac) + sorted_vals[hi] * frac


def summarise(scores: list[float]) -> dict:
    """Trung vị + p75 của một tập điểm."""
    vals = sorted(float(s) for s in scores if s is not None)
    return {
        "median": round(_percentile(vals, 0.5), 2),
        "p75": round(_percentile(vals, 0.75), 2),
        "count": len(vals),
    }


async def refresh_snapshots() -> int:
    """Tính lại mốc ngành từ kỳ đánh giá MỚI NHẤT của mỗi doanh nghiệp.

    Trả về số dòng snapshot đã ghi. Ngành chưa đủ
    ``KAORI_BENCHMARK_MIN_TENANTS`` doanh nghiệp thì bỏ qua."""
    min_tenants = _envi("KAORI_BENCHMARK_MIN_TENANTS", 5)
    written = 0

    async with acquire_cross_tenant() as conn:
        rows = await conn.fetch(
            """
            SELECT DISTINCT ON (m.enterprise_id)
                   COALESCE(e.industry, 'khac') AS industry,
                   m.enterprise_id::text        AS enterprise_id,
                   m.overall_score,
                   m.scores
              FROM maturity_assessments m
              JOIN enterprises e ON e.enterprise_id = m.enterprise_id
             WHERE m.status = 'done' AND m.overall_score IS NOT NULL
             ORDER BY m.enterprise_id, m.created_at DESC
            """)

        # Một DN chỉ được tính MỘT lần dù chạy đánh giá bao nhiêu lần.
        per_industry: dict[str, dict[str, float]] = {}
        for r in rows:
            per_industry.setdefault(r["industry"], {})[r["enterprise_id"]] = \
                float(r["overall_score"])

        for industry, by_tenant in per_industry.items():
            if len(by_tenant) < min_tenants:
                log.info("benchmark.skip.too_few_tenants",
                         industry=industry, tenants=len(by_tenant),
                         need=min_tenants)
                continue
            stats = summarise(list(by_tenant.values()))
            await conn.execute(
                """
                INSERT INTO industry_benchmark_snapshot
                       (industry, axis, tenant_count, median_score, p75_score)
                VALUES ($1, 'overall', $2, $3, $4)
                ON CONFLICT (industry, axis) DO UPDATE
                   SET tenant_count = EXCLUDED.tenant_count,
                       median_score = EXCLUDED.median_score,
                       p75_score    = EXCLUDED.p75_score,
                       computed_at  = NOW()
                """,
                industry, stats["count"], stats["median"], stats["p75"])
            written += 1
            log.info("benchmark.snapshot_written",
                     industry=industry, tenants=stats["count"])
    return written


async def lookup(industry: Optional[str], *, my_score: Optional[float]) -> dict:
    """Số liệu cho khối so sánh. ``available=False`` kèm lý do tiếng
    người khi chưa đủ dữ liệu — UI hiện lời giải thích, không hiện 0."""
    not_ready = {
        "available": False,
        "note": ("Chưa đủ dữ liệu ngành để so sánh — cần thêm doanh nghiệp "
                 "cùng ngành dùng Kaori thì mốc so sánh mới có ý nghĩa. "
                 "Hệ thống sẽ tự bật khối này khi đủ."),
        "median": None, "p75": None, "tenant_count": 0,
        "my_score": my_score, "percentile": None,
    }
    if my_score is None or not industry:
        return not_ready

    try:
        async with acquire_cross_tenant() as conn:
            row = await conn.fetchrow(
                """SELECT median_score, p75_score, tenant_count
                     FROM industry_benchmark_snapshot
                    WHERE industry = $1 AND axis = 'overall'""",
                industry)
    except Exception as exc:  # noqa: BLE001 — khối phụ, không sập màn
        log.warning("benchmark.lookup_failed",
                    error=str(exc) or type(exc).__name__)
        return not_ready

    if row is None or not row["median_score"]:
        return not_ready

    median = float(row["median_score"])
    p75 = float(row["p75_score"] or median)
    # Vị trí tương đối thô: dưới trung vị nội suy 0-50, trên thì 50-100.
    if my_score <= median:
        percentile = 50.0 * (my_score / median) if median else 0.0
    elif my_score >= p75:
        percentile = min(99.0, 75.0 + (my_score - p75) / max(100 - p75, 1) * 24)
    else:
        percentile = 50.0 + (my_score - median) / max(p75 - median, 1) * 25
    return {
        "available": True,
        "note": f"Tổng hợp ẩn danh từ {row['tenant_count']} doanh nghiệp cùng ngành.",
        "median": median,
        "p75": p75,
        "tenant_count": int(row["tenant_count"]),
        "my_score": my_score,
        "percentile": round(max(0.0, min(100.0, percentile)), 1),
    }
