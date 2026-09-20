"""Watchdog cho run làm sạch mồ côi — W5, lỗi CHẶN #2 đợt thử 15/08.

Triệu chứng hôm đó: upload 1,07 triệu dòng, bấm làm sạch, run nằm mãi
không đổi. Không lỗi, không thông báo, người dùng ngồi nhìn.

Hai nguyên nhân, đây là lớp phòng thủ cho nguyên nhân thứ hai:

  1. Bộ nhớ — làm sạch nạp cả run vào RAM (đã xử ở `routers/clean.py`).
  2. **Không ai canh** — `_do_cleaning` chạy trong BackgroundTask của
     FastAPI. Task chết vì OOM-kill, container restart hay worker bị
     thu hồi thì KHÔNG có `except` nào chạy: `_run_cleaning` chỉ bắt
     được exception, không bắt được tiến trình biến mất.

`analysis_runs` đã có watchdog từ 2026-08-11 (finding run c9c00395);
`pipeline_runs` thì chưa — nên một bên được cứu còn bên kia treo. File
này lấp chỗ đó, cùng khuôn: quét định kỳ, run quá ngưỡng thì đóng lại
bằng `failed` + câu tiếng người.

Điều kiện tiên quyết là mig 150: trước đó lúc đang làm sạch trạng thái
vẫn là `schema_review` — đúng trạng thái nghỉ hợp lệ của "chờ người
dùng xác nhận lược đồ" — nên không có gì để phân biệt và không có gì
để canh.

Xuyên tenant có chủ đích: một câu UPDATE cho mọi tenant qua
``acquire_cross_tenant`` (policy ``admin_bypass_pipeline_runs``, mig
001). File này PHẢI nằm trong ``PATH_ALLOWLIST`` của
``scripts/check-tenant-filter.py``.
"""
from __future__ import annotations

import asyncio
import os

import structlog

from ...shared.db import acquire_cross_tenant

log = structlog.get_logger()

# Run 'cleaning' lâu hơn ngưỡng này coi như mồ côi. Trần thật của một
# lần làm sạch lành mạnh trên máy pilot: ~1 triệu dòng mất vài phút.
# 60 phút là dư an toàn kể cả file lớn trên máy yếu — thà cứu muộn còn
# hơn giết nhầm một run đang chạy thật.
_STALE_MINUTES = float(os.getenv("PIPELINE_RUN_STALE_MIN", "60"))
_SWEEP_INTERVAL_S = float(os.getenv("PIPELINE_WATCHDOG_INTERVAL_S", "300"))

_ORPHAN_MESSAGE = (
    "Quá trình làm sạch bị gián đoạn giữa chừng (tiến trình xử lý dừng "
    "đột ngột, thường do file quá lớn so với bộ nhớ máy chủ) và đã được "
    "hệ thống đóng lại. Dữ liệu gốc của bạn vẫn còn nguyên — hãy thử lại, "
    "hoặc chia nhỏ file rồi tải lên."
)


async def sweep_stale_cleaning_runs() -> int:
    """Đóng mọi run kẹt ở 'cleaning' quá ngưỡng. Trả về số run được cứu.

    Dữ liệu Bronze không bị đụng tới (K-2), Silver dở dang của run cũng
    giữ nguyên — chạy lại sẽ xoá và ghi đè, nên để lại là vô hại và còn
    giúp chẩn đoán.
    """
    async with acquire_cross_tenant() as conn:
        status = await conn.execute(
            """
            UPDATE pipeline_runs
               SET status = 'failed',
                   error_message = $1,
                   updated_at = NOW()
             WHERE status = 'cleaning'
               AND COALESCE(cleaning_started_at, updated_at)
                   < NOW() - make_interval(mins => $2)
            """,
            _ORPHAN_MESSAGE,
            _STALE_MINUTES,
        )
    # asyncpg trả chuỗi "UPDATE <n>"
    try:
        count = int(str(status).split()[-1])
    except (ValueError, IndexError):
        count = 0
    if count:
        log.warning("pipeline_watchdog.released_orphans",
                    count=count, stale_minutes=_STALE_MINUTES)
    return count


async def run_watchdog_loop(stop_event: asyncio.Event) -> None:
    """Quét ngay lúc khởi động (cứu run mồ côi của lần crash trước) rồi
    quét định kỳ. Vòng lặp này không được phép chết vì bất cứ lỗi gì —
    nó chính là lớp phòng thủ cuối."""
    while True:
        try:
            await sweep_stale_cleaning_runs()
        except Exception as exc:  # noqa: BLE001 — watchdog không được chết
            log.warning("pipeline_watchdog.sweep_failed",
                        error=str(exc) or type(exc).__name__)
        try:
            await asyncio.wait_for(stop_event.wait(), timeout=_SWEEP_INTERVAL_S)
            return  # stop_event set → shutdown
        except asyncio.TimeoutError:
            continue
