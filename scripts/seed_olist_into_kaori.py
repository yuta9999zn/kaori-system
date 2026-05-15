#!/usr/bin/env python3
"""
Olist → Kaori seed — P15-S11 Tuần 7 ngày 7 Build Week prep.

Reads the Olist Brazilian E-commerce CSVs from data/kaggle/olist/ and
inserts them into the Kaori multi-tenant schema as if a real enterprise
had uploaded each file through the wizard:

    workspace "Olist Brazil"
      └── enterprise "Olist Brazilian E-commerce 2018"
            └── branch (default "Trụ sở chính" auto-seeded by mig 046)
                  └── 6 departments (auto-seeded by mig 046)
                        ├── sales            ← orders, customers, sellers
                        ├── customer_service ← order_reviews
                        ├── warehouse        ← products, geolocation
                        └── finance          ← order_payments

Each CSV becomes one `bronze_files` row + N `bronze_rows` rows
(JSONB raw_data per CSV line). The Schema Detection + Silver cleaning
runs are NOT exercised here — this script only seeds Bronze so the
Data Explorer landing page has something to show.

Usage:

    # Dry run — print summary, no DB writes
    python scripts/seed_olist_into_kaori.py --dry-run

    # Real run — needs DATABASE_URL env (default localhost:5432/kaori)
    python scripts/seed_olist_into_kaori.py --real --sample-rows 1000

    # Full ingest (warning: 5 minutes + ~500MB bronze_rows storage)
    python scripts/seed_olist_into_kaori.py --real --sample-rows 0

Re-running is idempotent: workspace/enterprise lookup by name, files
upserted by sha256 (per K-8 bronze idempotency).
"""
from __future__ import annotations

import argparse
import asyncio
import hashlib
import json
import os
import sys
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Iterable, Optional

try:
    import asyncpg
except ImportError:
    asyncpg = None  # graceful for --dry-run on a clean venv

try:
    import pandas as pd
except ImportError:
    print("pandas required: pip install pandas", file=sys.stderr)
    sys.exit(2)


# ─── Olist CSV → Kaori department mapping ────────────────────────────


@dataclass(frozen=True)
class CSVPlan:
    """One CSV → one bronze_file in a target department."""
    filename: str
    dept_type: str         # 'sales' | 'customer_service' | 'warehouse' | 'finance'
    domain: str            # business meaning ('customers', 'orders', 'reviews', ...)


OLIST_PLAN = [
    CSVPlan("olist_customers_dataset.csv",       "sales",            "customers"),
    CSVPlan("olist_orders_dataset.csv",          "sales",            "orders"),
    CSVPlan("olist_order_items_dataset.csv",     "sales",            "order_items"),
    CSVPlan("olist_sellers_dataset.csv",         "sales",            "sellers"),
    CSVPlan("olist_order_reviews_dataset.csv",   "customer_service", "reviews"),
    CSVPlan("olist_products_dataset.csv",        "warehouse",        "products"),
    CSVPlan("olist_geolocation_dataset.csv",     "warehouse",        "geolocation"),
    CSVPlan("olist_order_payments_dataset.csv",  "finance",          "payments"),
]

WORKSPACE_NAME = "Olist Brazil"
ENTERPRISE_NAME = "Olist Brazilian E-commerce 2018"
DEFAULT_SOURCE_NAME = "Manual upload"


# ─── Dry-run accumulator ─────────────────────────────────────────────


@dataclass
class SeedSummary:
    workspace_id: Optional[str] = None
    enterprise_id: Optional[str] = None
    branch_id: Optional[str] = None
    files_by_dept: dict[str, int] = None  # dept_name → file count
    rows_by_dept: dict[str, int] = None
    total_bytes: int = 0
    dry_run: bool = True

    def __post_init__(self):
        if self.files_by_dept is None:
            self.files_by_dept = {}
        if self.rows_by_dept is None:
            self.rows_by_dept = {}

    def add_file(self, dept_type: str, row_count: int, size_bytes: int) -> None:
        self.files_by_dept[dept_type] = self.files_by_dept.get(dept_type, 0) + 1
        self.rows_by_dept[dept_type] = self.rows_by_dept.get(dept_type, 0) + row_count
        self.total_bytes += size_bytes

    def print(self) -> None:
        mode = "DRY-RUN (no DB writes)" if self.dry_run else "REAL"
        print(f"\n=== Olist seed summary [{mode}] ===")
        print(f"workspace_id   = {self.workspace_id}")
        print(f"enterprise_id  = {self.enterprise_id}")
        print(f"branch_id      = {self.branch_id}")
        print()
        for dept in ("sales", "customer_service", "warehouse", "finance"):
            files = self.files_by_dept.get(dept, 0)
            rows = self.rows_by_dept.get(dept, 0)
            if files == 0:
                continue
            print(f"  {dept:>16}: {files} files, {rows:>10,} rows")
        print(f"\n  Total raw size: {self.total_bytes / (1024 * 1024):.1f} MB")
        print()


# ─── CSV reading + hashing ───────────────────────────────────────────


def sha256_of_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(8192), b""):
            h.update(chunk)
    return h.hexdigest()


def iter_rows(path: Path, sample_rows: int) -> Iterable[dict]:
    """Read CSV → yield dict per row. Stops at sample_rows (0 = all)."""
    nrows = None if sample_rows == 0 else sample_rows
    df = pd.read_csv(path, nrows=nrows, dtype=str, keep_default_na=False)
    for _, row in df.iterrows():
        yield row.to_dict()


# ─── Real-mode DB inserts ────────────────────────────────────────────


async def get_or_create_workspace(conn) -> str:
    row = await conn.fetchrow(
        "SELECT workspace_id::text FROM workspaces WHERE name = $1",
        WORKSPACE_NAME,
    )
    if row:
        return row["workspace_id"]
    row = await conn.fetchrow(
        """INSERT INTO workspaces (name, plan_code, status)
           VALUES ($1, 'PILOT', 'active')
           RETURNING workspace_id::text""",
        WORKSPACE_NAME,
    )
    return row["workspace_id"]


async def get_or_create_enterprise(conn, workspace_id: str) -> str:
    row = await conn.fetchrow(
        """SELECT enterprise_id::text FROM enterprises
           WHERE workspace_id = $1 AND name = $2""",
        workspace_id, ENTERPRISE_NAME,
    )
    if row:
        return row["enterprise_id"]
    row = await conn.fetchrow(
        """INSERT INTO enterprises (workspace_id, name, industry, timezone, locale, status)
           VALUES ($1, $2, 'ecommerce', 'America/Sao_Paulo', 'pt', 'active')
           RETURNING enterprise_id::text""",
        workspace_id, ENTERPRISE_NAME,
    )
    return row["enterprise_id"]


async def get_default_branch(conn, enterprise_id: str) -> str:
    row = await conn.fetchrow(
        """SELECT branch_id::text FROM branches
           WHERE enterprise_id = $1 AND is_default = TRUE""",
        enterprise_id,
    )
    if row is None:
        raise RuntimeError(
            f"No default branch for enterprise {enterprise_id} — migration 046 "
            "backfill should have created one. Check migrations applied."
        )
    return row["branch_id"]


async def get_dept_id(conn, enterprise_id: str, dept_type: str) -> str:
    row = await conn.fetchrow(
        """SELECT department_id::text FROM departments
           WHERE enterprise_id = $1 AND dept_type = $2 AND status = 'active'
           ORDER BY created_at ASC LIMIT 1""",
        enterprise_id, dept_type,
    )
    if row is None:
        raise RuntimeError(f"No active department of type {dept_type}")
    return row["department_id"]


async def get_default_source(conn, enterprise_id: str, dept_id: str) -> str:
    row = await conn.fetchrow(
        """SELECT source_id::text FROM data_sources
           WHERE enterprise_id = $1 AND department_id = $2 AND name = $3""",
        enterprise_id, dept_id, DEFAULT_SOURCE_NAME,
    )
    if row is None:
        raise RuntimeError(f"No '{DEFAULT_SOURCE_NAME}' source for dept {dept_id}")
    return row["source_id"]


async def upsert_pipeline_run(conn, enterprise_id: str, filename: str, sha: str) -> str:
    row = await conn.fetchrow(
        """SELECT run_id::text FROM pipeline_runs
           WHERE enterprise_id = $1 AND sha256 = $2""",
        enterprise_id, sha,
    )
    if row:
        return row["run_id"]
    row = await conn.fetchrow(
        """INSERT INTO pipeline_runs
              (enterprise_id, filename, sha256, detected_language, status, sheet_count)
           VALUES ($1, $2, $3, 'auto', 'bronze_complete', 1)
           RETURNING run_id::text""",
        enterprise_id, filename, sha,
    )
    return row["run_id"]


async def insert_bronze_file(
    conn,
    *,
    enterprise_id: str, branch_id: str, dept_id: str, source_id: str,
    run_id: str, filename: str, sha: str, row_count: int,
) -> str:
    """Upsert one bronze_files row keyed by (enterprise_id, sha256)."""
    row = await conn.fetchrow(
        """SELECT file_id::text FROM bronze_files
           WHERE enterprise_id = $1 AND sha256 = $2""",
        enterprise_id, sha,
    )
    if row:
        return row["file_id"]
    row = await conn.fetchrow(
        """INSERT INTO bronze_files
              (run_id, enterprise_id, branch_id, department_id, source_id,
               filename, sheet_name, sheet_index, sha256, row_count, uploaded_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, 0, $8, $9, NOW())
           RETURNING file_id::text""",
        run_id, enterprise_id, branch_id, dept_id, source_id,
        filename, filename.replace(".csv", ""), sha, row_count,
    )
    return row["file_id"]


async def insert_bronze_rows(
    conn,
    *,
    enterprise_id: str, branch_id: str, dept_id: str, source_id: str,
    file_id: str, rows: list[dict],
) -> int:
    """Bulk insert via executemany. Skips if rows already exist for the file."""
    existing = await conn.fetchval(
        "SELECT COUNT(*) FROM bronze_rows WHERE file_id = $1",
        file_id,
    )
    if existing and existing >= len(rows):
        return existing
    records = [
        (file_id, enterprise_id, branch_id, dept_id, source_id, idx,
         json.dumps(row, ensure_ascii=False))
        for idx, row in enumerate(rows)
    ]
    await conn.executemany(
        """INSERT INTO bronze_rows
              (file_id, enterprise_id, branch_id, department_id, source_id,
               row_index, raw_data)
           VALUES ($1, $2, $3, $4, $5, $6, $7::jsonb)
           ON CONFLICT DO NOTHING""",
        records,
    )
    return len(records)


# ─── Driver ──────────────────────────────────────────────────────────


async def seed(
    olist_dir: Path,
    *,
    dry_run: bool,
    sample_rows: int,
    database_url: Optional[str] = None,
) -> SeedSummary:
    summary = SeedSummary(dry_run=dry_run)

    if not dry_run:
        if asyncpg is None:
            raise RuntimeError("asyncpg not installed — required for --real mode")
        url = database_url or os.environ.get(
            "DATABASE_URL", "postgresql://kaori_user:kaori_pass@localhost:5432/kaori"
        )
        conn = await asyncpg.connect(url)
    else:
        conn = None

    try:
        if not dry_run:
            async with conn.transaction():
                # GUC set for both legacy and new RLS policies.
                summary.workspace_id = await get_or_create_workspace(conn)
                summary.enterprise_id = await get_or_create_enterprise(
                    conn, summary.workspace_id
                )
                await conn.execute(
                    "SELECT set_config('app.enterprise_id', $1, true)",
                    summary.enterprise_id,
                )
                await conn.execute(
                    "SELECT set_config('app.current_enterprise_id', $1, true)",
                    summary.enterprise_id,
                )
                summary.branch_id = await get_default_branch(conn, summary.enterprise_id)
        else:
            summary.workspace_id = "[dry-run-uuid-workspace]"
            summary.enterprise_id = "[dry-run-uuid-enterprise]"
            summary.branch_id = "[dry-run-uuid-branch]"

        for plan in OLIST_PLAN:
            csv_path = olist_dir / plan.filename
            if not csv_path.exists():
                print(f"  ⚠ {plan.filename}: file not found in {olist_dir}, skipping")
                continue
            print(f"→ {plan.filename} → dept={plan.dept_type} (domain={plan.domain})")

            sha = sha256_of_file(csv_path)
            size = csv_path.stat().st_size
            rows = list(iter_rows(csv_path, sample_rows))
            row_count = len(rows)

            if not dry_run:
                dept_id = await get_dept_id(conn, summary.enterprise_id, plan.dept_type)
                source_id = await get_default_source(conn, summary.enterprise_id, dept_id)
                async with conn.transaction():
                    await conn.execute(
                        "SELECT set_config('app.enterprise_id', $1, true)",
                        summary.enterprise_id,
                    )
                    await conn.execute(
                        "SELECT set_config('app.current_enterprise_id', $1, true)",
                        summary.enterprise_id,
                    )
                    run_id = await upsert_pipeline_run(
                        conn, summary.enterprise_id, plan.filename, sha
                    )
                    file_id = await insert_bronze_file(
                        conn,
                        enterprise_id=summary.enterprise_id,
                        branch_id=summary.branch_id,
                        dept_id=dept_id,
                        source_id=source_id,
                        run_id=run_id,
                        filename=plan.filename,
                        sha=sha,
                        row_count=row_count,
                    )
                    inserted = await insert_bronze_rows(
                        conn,
                        enterprise_id=summary.enterprise_id,
                        branch_id=summary.branch_id,
                        dept_id=dept_id,
                        source_id=source_id,
                        file_id=file_id,
                        rows=rows,
                    )
                    print(f"    file_id={file_id} rows_inserted≈{inserted}")

            summary.add_file(plan.dept_type, row_count, size)
    finally:
        if conn is not None:
            await conn.close()

    return summary


# ─── CLI ─────────────────────────────────────────────────────────────


def main() -> int:
    # PowerShell on Windows defaults to cp1252; reconfigure stdout so
    # arrow + box-drawing characters in our progress output don't crash.
    try:
        sys.stdout.reconfigure(encoding="utf-8")  # type: ignore[attr-defined]
        sys.stderr.reconfigure(encoding="utf-8")  # type: ignore[attr-defined]
    except AttributeError:
        pass  # older Python or non-text stream

    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument(
        "--olist-dir",
        type=Path,
        default=Path(__file__).resolve().parent.parent / "data" / "kaggle" / "olist",
        help="Folder containing olist_*_dataset.csv files",
    )
    parser.add_argument(
        "--sample-rows",
        type=int,
        default=1000,
        help="Cap rows per CSV. 0 = all rows. Default 1000 (~5MB bronze_rows total).",
    )
    grp = parser.add_mutually_exclusive_group(required=True)
    grp.add_argument("--dry-run", action="store_true", help="Print summary, no DB writes")
    grp.add_argument("--real", action="store_true", help="Insert into Postgres")
    parser.add_argument(
        "--database-url",
        help="Postgres URL. Default = DATABASE_URL env / localhost:5432/kaori",
    )
    args = parser.parse_args()

    if not args.olist_dir.exists():
        print(f"ERROR: --olist-dir not found: {args.olist_dir}", file=sys.stderr)
        return 2

    summary = asyncio.run(
        seed(
            args.olist_dir,
            dry_run=args.dry_run,
            sample_rows=args.sample_rows,
            database_url=args.database_url,
        )
    )
    summary.print()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
