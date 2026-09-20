"""Canh bộ nhớ cho đường làm sạch — W5, lỗi CHẶN #2 đợt thử 15/08.

Hôm đó 1,07 triệu dòng làm container chạm trần RAM và bị OOM-kill. Kill
là tín hiệu SIGKILL: không `except` nào chạy, không log nào kịp ghi, run
nằm im. Nhìn từ ngoài giống hệt "hệ thống đứng".

Module này làm hai việc nhỏ nhưng đủ để chuyện đó không lặp lại lặng lẽ:

  1. **Đo** — RSS hiện tại + đỉnh, ghi vào `pipeline_runs.metrics` để
     sau còn đối chiếu (tiêu chuẩn nghiệm thu W5 nói "đo RAM peak", mà
     số chỉ nằm trong log thì mất sau khi container restart).
  2. **Nhường** — thấy sắp chạm trần thì tự giảm kích thước lô một nửa.
     Chạy chậm mà xong vẫn hơn bị kill giữa chừng.

Trần lấy từ cgroup của chính container chứ không phải RAM của máy chủ:
container 1,5 GB trên máy 32 GB mà đọc RAM máy thì guard vô dụng đúng
lúc cần nhất.

Trên nền không phải Linux (máy dev Windows) không có `/proc` lẫn cgroup
— guard tự tắt và chỉ còn đo được cái gì đo được. Cố tình không làm gì
thông minh hơn: chỗ cần đúng là container Linux ở production.
"""
from __future__ import annotations

import os
from pathlib import Path
from typing import Optional

import structlog

log = structlog.get_logger()

# Chạm tỉ lệ này của trần thì bắt đầu giảm lô.
_HIGH_WATER = float(os.getenv("KAORI_CLEAN_MEM_HIGH_WATER", "0.85"))
# Lô không bao giờ nhỏ hơn mức này — nhỏ quá thì mỗi lô một round-trip
# và việc làm sạch không bao giờ xong.
_MIN_CHUNK = int(os.getenv("KAORI_CLEAN_MIN_CHUNK_ROWS", "5000"))

_CGROUP_V2 = Path("/sys/fs/cgroup/memory.max")
_CGROUP_V1 = Path("/sys/fs/cgroup/memory/memory.limit_in_bytes")
_STATM = Path("/proc/self/statm")


def _read_int(path: Path) -> Optional[int]:
    try:
        raw = path.read_text().strip()
    except OSError:
        return None
    if raw in ("", "max"):        # cgroup v2 ghi "max" khi không giới hạn
        return None
    try:
        return int(raw)
    except ValueError:
        return None


def container_memory_limit_bytes() -> Optional[int]:
    """Trần RAM của container, hoặc None nếu không giới hạn / không đọc được.

    cgroup v1 ghi một số khổng lồ (~2^63) thay cho "không giới hạn" —
    coi bất cứ giá trị nào trên 1 TB là không giới hạn.
    """
    for path in (_CGROUP_V2, _CGROUP_V1):
        value = _read_int(path)
        if value and value < (1 << 40):
            return value
    return None


def current_rss_bytes() -> Optional[int]:
    """RSS hiện tại. None khi không đọc được (không phải Linux)."""
    try:
        fields = _STATM.read_text().split()
    except OSError:
        return None
    if len(fields) < 2:
        return None
    try:
        return int(fields[1]) * os.sysconf("SC_PAGE_SIZE")
    except (ValueError, OSError, AttributeError):
        return None


class MemoryGuard:
    """Theo dõi RSS trong lúc làm sạch và đề xuất kích thước lô.

    Dùng:

        guard = MemoryGuard(chunk_rows=100_000)
        while ...:
            rows = read(guard.chunk_rows)
            guard.sample()          # sau mỗi lô
        run_metrics = guard.metrics()
    """

    def __init__(self, chunk_rows: int) -> None:
        self.initial_chunk_rows = chunk_rows
        self.chunk_rows = chunk_rows
        self.limit_bytes = container_memory_limit_bytes()
        self.peak_bytes = current_rss_bytes() or 0
        self.shrink_count = 0
        self.samples = 0

    @property
    def enabled(self) -> bool:
        """Chỉ giảm lô khi biết CẢ trần lẫn mức dùng hiện tại."""
        return self.limit_bytes is not None and current_rss_bytes() is not None

    def sample(self) -> None:
        """Ghi nhận mức dùng hiện tại; giảm lô nếu đang sát trần."""
        rss = current_rss_bytes()
        if rss is None:
            return
        self.samples += 1
        if rss > self.peak_bytes:
            self.peak_bytes = rss
        if self.limit_bytes is None:
            return
        if rss > self.limit_bytes * _HIGH_WATER and self.chunk_rows > _MIN_CHUNK:
            new_chunk = max(_MIN_CHUNK, self.chunk_rows // 2)
            log.warning(
                "clean.memory_guard.shrink_chunk",
                rss_mb=round(rss / 1e6, 1),
                limit_mb=round(self.limit_bytes / 1e6, 1),
                chunk_rows_before=self.chunk_rows,
                chunk_rows_after=new_chunk,
            )
            self.chunk_rows = new_chunk
            self.shrink_count += 1

    def metrics(self) -> dict:
        """Số đo để ghi vào ``pipeline_runs.metrics``."""
        out: dict = {
            "memory_peak_mb": round(self.peak_bytes / 1e6, 1) if self.peak_bytes else None,
            "chunk_rows_initial": self.initial_chunk_rows,
            "chunk_rows_final": self.chunk_rows,
            "chunk_shrinks": self.shrink_count,
        }
        if self.limit_bytes:
            out["memory_limit_mb"] = round(self.limit_bytes / 1e6, 1)
            if self.peak_bytes:
                out["memory_peak_pct_of_limit"] = round(
                    100.0 * self.peak_bytes / self.limit_bytes, 1
                )
        return out
