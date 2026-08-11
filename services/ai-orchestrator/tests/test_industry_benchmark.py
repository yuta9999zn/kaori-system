"""GĐ1f — NỀN cho khối "So sánh với doanh nghiệp cùng ngành".

Quyết định sản phẩm (anh chốt 11/08): số liệu tự tính ẩn danh từ chính
các tenant; CHƯA đủ số doanh nghiệp thì nói thật "chưa đủ dữ liệu ngành
để so sánh" — tuyệt đối không bịa mốc ngành (K-3). GĐ2 bật thật khi có
nhiều khách.
"""
from __future__ import annotations

from contextlib import asynccontextmanager
from unittest.mock import AsyncMock

import pytest

from ai_orchestrator.reasoning.maturity import benchmark


def _cross_tenant(conn):
    @asynccontextmanager
    async def _cm():
        yield conn
    return _cm


# ─── Tính mốc ngành ──────────────────────────────────────────────


def test_percentiles_from_scores():
    out = benchmark.summarise([10.0, 20.0, 30.0, 40.0, 100.0])
    assert out["median"] == 30.0
    assert out["p75"] >= 40.0


@pytest.mark.asyncio
async def test_refresh_skips_industry_under_min_tenants(monkeypatch):
    conn = AsyncMock()
    conn.fetch = AsyncMock(return_value=[
        {"industry": "retail", "enterprise_id": "e1", "overall_score": 80.0,
         "scores": None},
        {"industry": "retail", "enterprise_id": "e2", "overall_score": 60.0,
         "scores": None},
    ])
    monkeypatch.setattr(benchmark, "acquire_cross_tenant", _cross_tenant(conn))
    monkeypatch.setenv("KAORI_BENCHMARK_MIN_TENANTS", "5")

    written = await benchmark.refresh_snapshots()

    assert written == 0, "chưa đủ DN mà vẫn ghi mốc ngành = bịa số"
    conn.execute.assert_not_awaited()


@pytest.mark.asyncio
async def test_refresh_writes_when_enough_tenants(monkeypatch):
    rows = [{"industry": "retail", "enterprise_id": f"e{i}",
             "overall_score": float(50 + i * 5), "scores": None}
            for i in range(6)]
    conn = AsyncMock()
    conn.fetch = AsyncMock(return_value=rows)
    monkeypatch.setattr(benchmark, "acquire_cross_tenant", _cross_tenant(conn))
    monkeypatch.setenv("KAORI_BENCHMARK_MIN_TENANTS", "5")

    written = await benchmark.refresh_snapshots()

    assert written >= 1
    sql = conn.execute.await_args.args[0]
    assert "industry_benchmark_snapshot" in sql


@pytest.mark.asyncio
async def test_one_row_per_enterprise_even_with_many_assessments(monkeypatch):
    """Một DN chạy đánh giá 10 lần không được đếm thành 10 doanh nghiệp."""
    rows = ([{"industry": "retail", "enterprise_id": "e1",
              "overall_score": 90.0, "scores": None}] * 10)
    conn = AsyncMock()
    conn.fetch = AsyncMock(return_value=rows)
    monkeypatch.setattr(benchmark, "acquire_cross_tenant", _cross_tenant(conn))
    monkeypatch.setenv("KAORI_BENCHMARK_MIN_TENANTS", "5")

    assert await benchmark.refresh_snapshots() == 0


# ─── Đọc để hiển thị ─────────────────────────────────────────────


@pytest.mark.asyncio
async def test_lookup_declines_clearly_when_no_snapshot(monkeypatch):
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(return_value=None)
    monkeypatch.setattr(benchmark, "acquire_cross_tenant", _cross_tenant(conn))

    out = await benchmark.lookup("retail", my_score=86.0)

    assert out["available"] is False
    assert "chưa đủ" in out["note"].lower()
    assert "median" not in out or out.get("median") is None


@pytest.mark.asyncio
async def test_lookup_returns_comparison_and_percentile(monkeypatch):
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(return_value={
        "median_score": 64.0, "p75_score": 88.0, "tenant_count": 12})
    monkeypatch.setattr(benchmark, "acquire_cross_tenant", _cross_tenant(conn))

    out = await benchmark.lookup("retail", my_score=86.0)

    assert out["available"] is True
    assert out["median"] == 64.0 and out["p75"] == 88.0
    assert out["tenant_count"] == 12
    assert out["my_score"] == 86.0
    assert 0 <= out["percentile"] <= 100


@pytest.mark.asyncio
async def test_lookup_without_own_score_is_not_available(monkeypatch):
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(return_value={
        "median_score": 64.0, "p75_score": 88.0, "tenant_count": 12})
    monkeypatch.setattr(benchmark, "acquire_cross_tenant", _cross_tenant(conn))

    out = await benchmark.lookup("retail", my_score=None)
    assert out["available"] is False
