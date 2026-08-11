"""Watchdog cho analysis run mồ côi.

Finding 2026-08-11 (run c9c00395): task nền chết không dấu vết (GC thu
hồi / kill -9 / Kafka treo) → analysis_runs kẹt 'queued'/'running' vĩnh
viễn, FE poll mãi. Sweep này là lớp phòng thủ cuối: run quá ngưỡng phút
bị release về 'error' kèm lý do tiếng người, số liệu template đã ghi
(analysis_results) vẫn giữ nguyên.

Cross-tenant có chủ đích: quét MỌI tenant trong một câu UPDATE qua
``acquire_cross_tenant`` (admin_bypass_* policies, mig 025/105). File này
phải nằm trong PATH_ALLOWLIST của ``scripts/check-tenant-filter.py``.
"""
from __future__ import annotations

import asyncio
import json
import os

import structlog

from ...shared.db import acquire_cross_tenant

log = structlog.get_logger()

# Run 'running' lâu hơn ngưỡng này coi như mồ côi. Trần thật của một run
# lành mạnh: numbers vài giây + narrative NARRATIVE_TIMEOUT_S (≤180s pilot)
# → 30 phút là dư an toàn kể cả máy yếu.
_STALE_MINUTES = float(os.getenv("ANALYSIS_RUN_STALE_MIN", "30"))
_SWEEP_INTERVAL_S = float(os.getenv("ANALYSIS_WATCHDOG_INTERVAL_S", "300"))

_ORPHAN_OVERVIEW = {
    "degraded": True,
    "reason": "watchdog_stale_release",
    "message": ("Phân tích bị gián đoạn giữa chừng (worker dừng đột ngột) "
                "và đã được hệ thống đóng lại. Số liệu của các phân tích "
                "đã chạy xong vẫn xem được — chạy lại để có bản đầy đủ."),
}


async def sweep_stale_analysis_runs() -> int:
    """Đánh dấu error mọi run kẹt quá ngưỡng. Trả về số run được cứu."""
    async with acquire_cross_tenant() as conn:
        status = await conn.execute(
            """
            UPDATE analysis_runs
               SET status = 'error',
                   overview = $1::jsonb,
                   completed_at = NOW()
             WHERE status IN ('queued', 'running')
               AND COALESCE(started_at, created_at)
                   < NOW() - make_interval(mins => $2)
            """,
            json.dumps(_ORPHAN_OVERVIEW, ensure_ascii=False),
            _STALE_MINUTES,
        )
    # asyncpg trả "UPDATE <n>"
    try:
        count = int(str(status).split()[-1])
    except (ValueError, IndexError):
        count = 0
    if count:
        log.warning("analysis_watchdog.released_orphans",
                    count=count, stale_minutes=_STALE_MINUTES)
    return count


async def run_watchdog_loop(stop_event: asyncio.Event) -> None:
    """Sweep ngay lúc start (cứu orphan từ crash trước) rồi định kỳ."""
    while True:
        try:
            await sweep_stale_analysis_runs()
        except Exception as exc:  # noqa: BLE001 — watchdog không được chết
            log.warning("analysis_watchdog.sweep_failed",
                        error=str(exc) or type(exc).__name__)
        try:
            await asyncio.wait_for(stop_event.wait(), timeout=_SWEEP_INTERVAL_S)
            return  # stop_event set → shutdown
        except asyncio.TimeoutError:
            continue
