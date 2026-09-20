"""W5 — làm sạch không được chết lặng. Lỗi CHẶN #2 đợt thử 15/08.

Hôm đó: upload 1,07 triệu dòng, bấm làm sạch, run nằm mãi ở
`schema_review`. Không lỗi, không thông báo. Hai nguyên nhân:

  1. Bộ nhớ — giữ cùng lúc Record bronze của cả run + dict dựng lại +
     DataFrame + `silver_records` kèm chuỗi JSON ⇒ OOM-kill.
  2. Không ai canh — OOM-kill là SIGKILL, không `except` nào chạy, và
     lúc đang làm sạch trạng thái vẫn là `schema_review` (trùng trạng
     thái nghỉ hợp lệ) nên chẳng có gì để phát hiện.

Test ở đây khoá ba nhóm:
  * `MemoryGuard` — đo, và giảm lô khi sát trần cgroup.
  * đọc/ghi theo lô — phân trang theo khoá, ghi từng lô, không gom cả run.
  * watchdog — chỉ đóng run 'cleaning' quá hạn, không đụng run khác.
"""
from __future__ import annotations

import json
from unittest.mock import AsyncMock, MagicMock, patch

import pandas as pd
import pytest

# Import qua package `data_pipeline` (conftest dựng) chứ không top-level:
# watchdog.py dùng relative import `...shared.db`, chỉ phân giải được khi
# biết tên package cha — và phải CÙNG một module object với cái main.py nạp,
# nếu không patch sẽ vá nhầm bản sao.
from data_pipeline.data_plane.silver import memory_guard as mg
from data_pipeline.data_plane.silver import watchdog as wd


# ═══════════════════════════════════════════════════════════════════
# MemoryGuard
# ═══════════════════════════════════════════════════════════════════

def test_guard_without_cgroup_limit_never_shrinks(monkeypatch):
    """Máy dev không có cgroup ⇒ guard tự tắt phần giảm lô, nhưng vẫn
    không được nổ."""
    monkeypatch.setattr(mg, "container_memory_limit_bytes", lambda: None)
    monkeypatch.setattr(mg, "current_rss_bytes", lambda: 900 * 1024 * 1024)

    guard = mg.MemoryGuard(chunk_rows=100_000)
    for _ in range(5):
        guard.sample()

    assert guard.chunk_rows == 100_000
    assert guard.shrink_count == 0
    assert guard.metrics()["memory_peak_mb"] > 0


def test_guard_halves_chunk_when_near_the_ceiling(monkeypatch):
    limit = 1_000_000_000
    monkeypatch.setattr(mg, "container_memory_limit_bytes", lambda: limit)
    monkeypatch.setattr(mg, "current_rss_bytes", lambda: int(limit * 0.9))

    guard = mg.MemoryGuard(chunk_rows=100_000)
    guard.sample()
    assert guard.chunk_rows == 50_000
    guard.sample()
    assert guard.chunk_rows == 25_000
    assert guard.shrink_count == 2


def test_guard_never_shrinks_below_the_floor(monkeypatch):
    """Lô quá nhỏ thì mỗi lô một round-trip và việc làm sạch không bao
    giờ xong — thà chấp nhận rủi ro bộ nhớ còn hơn treo vĩnh viễn."""
    limit = 1_000_000_000
    monkeypatch.setattr(mg, "container_memory_limit_bytes", lambda: limit)
    monkeypatch.setattr(mg, "current_rss_bytes", lambda: int(limit * 0.99))

    guard = mg.MemoryGuard(chunk_rows=100_000)
    for _ in range(20):
        guard.sample()

    assert guard.chunk_rows == mg._MIN_CHUNK


def test_guard_stays_put_below_the_high_water_mark(monkeypatch):
    limit = 1_000_000_000
    monkeypatch.setattr(mg, "container_memory_limit_bytes", lambda: limit)
    monkeypatch.setattr(mg, "current_rss_bytes", lambda: int(limit * 0.5))

    guard = mg.MemoryGuard(chunk_rows=100_000)
    guard.sample()

    assert guard.chunk_rows == 100_000


def test_guard_metrics_carry_peak_and_limit(monkeypatch):
    limit = 2_000_000_000
    monkeypatch.setattr(mg, "container_memory_limit_bytes", lambda: limit)
    monkeypatch.setattr(mg, "current_rss_bytes", lambda: 500_000_000)

    guard = mg.MemoryGuard(chunk_rows=100_000)
    guard.sample()
    m = guard.metrics()

    assert m["memory_peak_mb"] == 500.0
    assert m["memory_limit_mb"] == 2000.0
    assert m["memory_peak_pct_of_limit"] == 25.0


def test_cgroup_v1_unlimited_sentinel_reads_as_no_limit(monkeypatch, tmp_path):
    """cgroup v1 ghi ~2^63 thay cho 'không giới hạn' — đọc thẳng số đó
    ra thì guard tưởng có trần khổng lồ và không bao giờ kích hoạt."""
    fake = tmp_path / "limit_in_bytes"
    fake.write_text(str(2 ** 63 - 1))
    monkeypatch.setattr(mg, "_CGROUP_V2", tmp_path / "nope")
    monkeypatch.setattr(mg, "_CGROUP_V1", fake)

    assert mg.container_memory_limit_bytes() is None


def test_cgroup_v2_max_reads_as_no_limit(monkeypatch, tmp_path):
    fake = tmp_path / "memory.max"
    fake.write_text("max\n")
    monkeypatch.setattr(mg, "_CGROUP_V2", fake)
    monkeypatch.setattr(mg, "_CGROUP_V1", tmp_path / "nope")

    assert mg.container_memory_limit_bytes() is None


def test_cgroup_v2_real_limit_is_read(monkeypatch, tmp_path):
    fake = tmp_path / "memory.max"
    fake.write_text("1572864000\n")     # 1.5 GB — trần máy pilot
    monkeypatch.setattr(mg, "_CGROUP_V2", fake)

    assert mg.container_memory_limit_bytes() == 1_572_864_000


# ═══════════════════════════════════════════════════════════════════
# Đọc bronze theo trang + ghi Silver theo lô
# ═══════════════════════════════════════════════════════════════════

class _Conn:
    def __init__(self, pages):
        self._pages = list(pages)
        self.fetch_calls: list[tuple] = []
        self.executemany_calls: list[list] = []

    async def fetch(self, sql, *args):
        self.fetch_calls.append(args)
        return self._pages.pop(0) if self._pages else []

    async def executemany(self, sql, batch):
        self.executemany_calls.append(list(batch))

    async def execute(self, sql, *args):
        return "OK"


def _ctx(conn):
    from contextlib import asynccontextmanager

    @asynccontextmanager
    async def _fake(*_a, **_k):
        yield conn
    return _fake


def _bronze_page(start: int, count: int):
    return [
        {"row_id": 1000 + i, "row_index": i, "raw_data": {"So tien": i * 10}}
        for i in range(start, start + count)
    ]


@pytest.mark.asyncio
async def test_bronze_read_pages_by_keyset_not_offset():
    """Phân trang theo `row_index > last` — OFFSET là O(n²) với 1 triệu
    dòng. Mỗi trang phải mang theo mốc của trang trước."""
    import data_pipeline.routers.clean as clean

    conn = _Conn([_bronze_page(0, 3), _bronze_page(3, 3), _bronze_page(6, 1)])
    guard = mg.MemoryGuard(chunk_rows=3)

    with patch.object(clean, "acquire_for_tenant", _ctx(conn)):
        records, row_ids = await clean._read_bronze_paged(
            enterprise_id="e", enterprise_uuid="e-uuid", file_id="f",
            col_map={"So tien": "so_tien"}, guard=guard,
        )

    assert len(records) == 7
    assert records[0] == {"so_tien": 0}          # col_map đã đổi tên
    assert len(row_ids) == 7
    # Mốc phân trang tăng dần: -1 → 2 → 5
    assert [c[2] for c in conn.fetch_calls] == [-1, 2, 5]


@pytest.mark.asyncio
async def test_bronze_read_stops_on_short_page():
    """Trang ngắn hơn limit = hết dữ liệu; không được gọi thêm một
    truy vấn rỗng nữa."""
    import data_pipeline.routers.clean as clean

    conn = _Conn([_bronze_page(0, 2)])
    guard = mg.MemoryGuard(chunk_rows=10)

    with patch.object(clean, "acquire_for_tenant", _ctx(conn)):
        records, _ = await clean._read_bronze_paged(
            enterprise_id="e", enterprise_uuid="e-uuid", file_id="f",
            col_map={}, guard=guard,
        )

    assert len(records) == 2
    assert len(conn.fetch_calls) == 1


@pytest.mark.asyncio
async def test_silver_write_goes_out_in_batches(monkeypatch):
    """Bản cũ gom `silver_records` của CẢ run rồi mới ghi một lần — đó
    là khối bộ nhớ lớn nhất. Giờ mỗi lô gửi xong là thả."""
    import data_pipeline.routers.clean as clean

    monkeypatch.setenv("KAORI_SILVER_WRITE_BATCH", "500")   # sàn của hàm
    conn = _Conn([])
    guard = mg.MemoryGuard(chunk_rows=100)
    df = pd.DataFrame({"so_tien": list(range(1200))})

    with patch.object(clean, "acquire_for_tenant", _ctx(conn)):
        written = await clean._write_silver_batched(
            enterprise_id="e", enterprise_uuid="e-uuid", run_uuid="r-uuid",
            file_id="f", df=df, row_ids=list(range(1200)),
            applied_rule_ids=["R1"], guard=guard,
        )

    assert written == 1200
    # 1200 dòng / lô 500 ⇒ 3 lô (500 + 500 + 200), không phải một cú duy nhất.
    assert [len(b) for b in conn.executemany_calls] == [500, 500, 200]


@pytest.mark.asyncio
async def test_silver_write_serialises_row_data_as_json():
    import data_pipeline.routers.clean as clean

    conn = _Conn([])
    guard = mg.MemoryGuard(chunk_rows=100)
    df = pd.DataFrame({"so_tien": [10, None]})

    with patch.object(clean, "acquire_for_tenant", _ctx(conn)):
        await clean._write_silver_batched(
            enterprise_id="e", enterprise_uuid="e-uuid", run_uuid="r-uuid",
            file_id="f", df=df, row_ids=[1, 2],
            applied_rule_ids=[], guard=guard,
        )

    first_row = conn.executemany_calls[0][0]
    payload = json.loads(first_row[5])
    assert payload == {"so_tien": 10}
    # NaN của pandas phải thành null, không phải chuỗi 'nan'.
    assert json.loads(conn.executemany_calls[0][1][5]) == {"so_tien": None}


def test_chunk_size_env_has_a_floor(monkeypatch):
    import data_pipeline.routers.clean as clean

    monkeypatch.setenv("KAORI_CLEAN_CHUNK_ROWS", "1")
    assert clean._clean_chunk_rows() == 1000
    monkeypatch.setenv("KAORI_CLEAN_CHUNK_ROWS", "khong-phai-so")
    assert clean._clean_chunk_rows() == 100_000


# ═══════════════════════════════════════════════════════════════════
# Watchdog
# ═══════════════════════════════════════════════════════════════════

@pytest.mark.asyncio
async def test_watchdog_closes_only_stale_cleaning_runs():
    conn = MagicMock()
    conn.execute = AsyncMock(return_value="UPDATE 3")

    with patch.object(wd, "acquire_cross_tenant", _ctx(conn)):
        freed = await wd.sweep_stale_cleaning_runs()

    assert freed == 3
    sql, message, minutes = conn.execute.await_args.args
    assert "status = 'cleaning'" in sql
    assert "SET status = 'failed'" in sql
    assert "cleaning_started_at" in sql
    assert minutes == wd._STALE_MINUTES


@pytest.mark.asyncio
async def test_watchdog_message_is_human_and_actionable():
    """Người dùng đọc dòng này, không phải lập trình viên. Phải nói
    chuyện gì xảy ra VÀ làm gì tiếp."""
    conn = MagicMock()
    conn.execute = AsyncMock(return_value="UPDATE 1")

    with patch.object(wd, "acquire_cross_tenant", _ctx(conn)):
        await wd.sweep_stale_cleaning_runs()

    message = conn.execute.await_args.args[1]
    assert "gián đoạn" in message
    assert "thử lại" in message or "chia nhỏ" in message
    assert "Exception" not in message and "traceback" not in message.lower()


@pytest.mark.asyncio
async def test_watchdog_returns_zero_when_nothing_stale():
    conn = MagicMock()
    conn.execute = AsyncMock(return_value="UPDATE 0")

    with patch.object(wd, "acquire_cross_tenant", _ctx(conn)):
        assert await wd.sweep_stale_cleaning_runs() == 0


@pytest.mark.asyncio
async def test_watchdog_survives_a_broken_sweep():
    """Watchdog là lớp phòng thủ cuối — nó chết thì không còn ai cứu."""
    import asyncio

    stop = asyncio.Event()
    with patch.object(wd, "sweep_stale_cleaning_runs",
                      AsyncMock(side_effect=RuntimeError("db down"))), \
         patch.object(wd, "_SWEEP_INTERVAL_S", 0.01):
        task = asyncio.create_task(wd.run_watchdog_loop(stop))
        await asyncio.sleep(0.05)
        still_running = not task.done()
        stop.set()
        await asyncio.wait_for(task, timeout=1)

    assert still_running


@pytest.mark.asyncio
async def test_watchdog_stops_on_the_stop_event():
    import asyncio

    stop = asyncio.Event()
    with patch.object(wd, "sweep_stale_cleaning_runs", AsyncMock(return_value=0)):
        task = asyncio.create_task(wd.run_watchdog_loop(stop))
        await asyncio.sleep(0.01)
        stop.set()
        await asyncio.wait_for(task, timeout=1)

    assert task.done()


# ═══════════════════════════════════════════════════════════════════
# Bấm làm sạch lần hai lúc đang chạy
# ═══════════════════════════════════════════════════════════════════

@pytest.mark.asyncio
async def test_second_clean_request_while_running_says_so():
    """409 + câu tiếng người, không phải 400 'not eligible' — hai câu đó
    dẫn người dùng đi hai hướng khác hẳn (đợi vs. làm lại từ đầu)."""
    import data_pipeline.routers.clean as clean
    from fastapi import HTTPException

    conn = MagicMock()
    conn.fetchrow = AsyncMock(return_value={"status": "cleaning"})

    with patch.object(clean, "acquire_for_tenant", _ctx(conn)):
        with pytest.raises(HTTPException) as exc:
            await clean.apply_cleaning_rules(
                req=clean.ApplyRulesRequest(run_id="55555555-5555-5555-5555-555555555555",
                                       rule_ids=["TRIM_WHITESPACE"]),
                background_tasks=MagicMock(),
                x_enterprise_id="11111111-1111-1111-1111-111111111111",
            )

    assert exc.value.status_code == 409
    assert "đang được làm sạch" in exc.value.detail
