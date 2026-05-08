"""
Excel filesystem watcher connector — PM-EVT-002 (Sprint P1-S3 skeleton, full impl P1-S7).

Watches a shared folder for new/modified Excel files. Reads OneDrive /
SharePoint revision metadata to detect WHO edited the file WHEN. Critical
Vietnam SME pattern: most ops still happen in Excel files on shared drives.

Config keys:
  watch_path        — UNC or local mount of the shared folder
  file_pattern      — glob pattern (e.g. '*.xlsx')
  revision_provider — 'onedrive' / 'sharepoint' / 'local_fs_mtime'
  oauth_credential_path — Vault path for revision provider OAuth token

Phase 1 v4 (this file): skeleton only. Sprint P1-S7 ships watchdog +
revision API integration.
"""
from __future__ import annotations

from datetime import datetime
from typing import AsyncIterator, Optional

from ...base import Connector, NormalizedEvent


class ExcelFilesystemConnector(Connector):
    """File watcher + Excel revision metadata reader."""

    source = "excel_filesystem"

    async def extract_events(
        self,
        *,
        since: Optional[datetime] = None,
        until: Optional[datetime] = None,
    ) -> AsyncIterator[NormalizedEvent]:
        raise NotImplementedError(
            "ExcelFilesystemConnector.extract_events lands Sprint P1-S7 "
            "(Process Mining v1 / PM-EVT-002 implementation). Phase 1 "
            "v4 P1-S3 ships skeleton only."
        )
        yield  # pragma: no cover
