"""
Process Mining connector router — P15-S10 D1+D2 HTTP surface.

Two endpoints register a per-tenant metadata connector for Process
Mining session reconstruction:

  POST /process-mining/connectors/gmail-outlook   PM-EVT-004 (D1)
  POST /process-mining/connectors/calendar        PM-EVT-005 (D2)

Both endpoints validate the config + return a session-id handle.
Actual long-running polling is the Temporal worker's job
(workflow_runtime/workflows/process_mining_session.py — slated for
P15-S11 wire-up); these endpoints provide the registration surface so
FE can ship the "Connect Gmail / Calendar" wizard without waiting on
the worker.

Auth + tenant scoping via X-Enterprise-Id header (K-12 / K-16).
"""
from __future__ import annotations

from typing import Annotated, Optional
from uuid import UUID, uuid4

import structlog
from fastapi import APIRouter, Header, HTTPException
from pydantic import BaseModel, Field

from ..ingestion.connectors.gmail_outlook.connector import (
    GmailOutlookConnector,
)
from ..ingestion.connectors.calendar_metadata.connector import (
    CalendarMetadataConnector,
)

log = structlog.get_logger()

router = APIRouter()


# ---------------------------------------------------------------------------
# Wire shapes
# ---------------------------------------------------------------------------


class GmailOutlookRegisterRequest(BaseModel):
    """POST body. enterprise_id is NEVER from here — K-12 header only."""

    channel: str = Field(..., description="'gmail' or 'outlook'")
    tenant_mailbox: str = Field(
        ...,
        min_length=6,
        max_length=255,
        description="The mailbox to poll (also derives received vs sent direction)",
    )
    oauth_credential_path: Optional[str] = Field(
        default=None,
        description=(
            "Vault path 'secret/tenant/{id}/connectors/gmail_oauth' in prod; "
            "env override in dev. Real adapters land P15-S11."
        ),
    )
    poll_interval_seconds: int = Field(default=300, ge=60, le=3600)


class CalendarRegisterRequest(BaseModel):
    channel: str = Field(..., description="'google_calendar' or 'outlook_calendar'")
    tenant_calendar_id: str = Field(
        ...,
        min_length=1,
        max_length=255,
        description="Calendar id ('primary' for default user calendar)",
    )
    tenant_mailbox: str = Field(
        ...,
        min_length=6,
        max_length=255,
        description="Calendar owner email (OAuth principal)",
    )
    oauth_credential_path: Optional[str] = None
    poll_interval_seconds: int = Field(default=300, ge=60, le=3600)


class ConnectorRegisterResponse(BaseModel):
    """Response shape for both endpoints. session_id is a stable handle
    that the Temporal Process Mining worker uses for cursor state."""

    session_id: str
    connector_source: str    # 'gmail_outlook' | 'calendar_metadata'
    channel: str
    status: str              # 'registered' (always; real poll is async)
    next_poll_at: Optional[str] = None  # ISO timestamp once worker enabled


# ---------------------------------------------------------------------------
# Endpoints
# ---------------------------------------------------------------------------


@router.post(
    "/process-mining/connectors/gmail-outlook",
    response_model=ConnectorRegisterResponse,
    tags=["Process Mining"],
)
async def register_gmail_outlook(
    body: GmailOutlookRegisterRequest,
    x_enterprise_id: Annotated[str, Header()],
):
    """Register a Gmail / Outlook metadata connector for this tenant.

    Validates channel + mailbox via the connector's own __init__ so any
    misconfig surfaces as 422 immediately. Returns a session_id that
    the worker uses as cursor key. Real polling fires when the
    `TEMPORAL_ENABLE_WORKER=true` flag is set (default false P15-S10).
    """
    enterprise_id = _parse_enterprise_id(x_enterprise_id)
    config = {
        "channel": body.channel.lower(),
        "tenant_mailbox": body.tenant_mailbox,
        "oauth_credential_path": body.oauth_credential_path,
        "poll_interval_seconds": body.poll_interval_seconds,
    }
    try:
        connector = GmailOutlookConnector(tenant_id=enterprise_id, config=config)
    except ValueError as exc:
        raise HTTPException(
            status_code=422,
            detail={
                "type": "https://kaori.ai/errors/bad-connector-config",
                "title": "Gmail/Outlook connector config invalid",
                "detail": str(exc),
                "errcode": "USR-ERR4",
            },
        )

    session_id = str(uuid4())
    log.info(
        "process_mining.connector.registered",
        tenant_id=str(enterprise_id),
        source=connector.source,
        channel=connector.channel,
        session_id=session_id,
    )
    return ConnectorRegisterResponse(
        session_id=session_id,
        connector_source=connector.source,
        channel=connector.channel,
        status="registered",
    )


@router.post(
    "/process-mining/connectors/calendar",
    response_model=ConnectorRegisterResponse,
    tags=["Process Mining"],
)
async def register_calendar(
    body: CalendarRegisterRequest,
    x_enterprise_id: Annotated[str, Header()],
):
    """Register a Calendar metadata connector for this tenant."""
    enterprise_id = _parse_enterprise_id(x_enterprise_id)
    config = {
        "channel": body.channel.lower(),
        "tenant_calendar_id": body.tenant_calendar_id,
        "tenant_mailbox": body.tenant_mailbox,
        "oauth_credential_path": body.oauth_credential_path,
        "poll_interval_seconds": body.poll_interval_seconds,
    }
    try:
        connector = CalendarMetadataConnector(tenant_id=enterprise_id, config=config)
    except ValueError as exc:
        raise HTTPException(
            status_code=422,
            detail={
                "type": "https://kaori.ai/errors/bad-connector-config",
                "title": "Calendar connector config invalid",
                "detail": str(exc),
                "errcode": "USR-ERR4",
            },
        )

    session_id = str(uuid4())
    log.info(
        "process_mining.connector.registered",
        tenant_id=str(enterprise_id),
        source=connector.source,
        channel=connector.channel,
        session_id=session_id,
    )
    return ConnectorRegisterResponse(
        session_id=session_id,
        connector_source=connector.source,
        channel=connector.channel,
        status="registered",
    )


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def _parse_enterprise_id(header_value: str) -> UUID:
    try:
        return UUID(header_value)
    except (ValueError, TypeError):
        raise HTTPException(
            status_code=400,
            detail={
                "type": "https://kaori.ai/errors/bad-enterprise-id",
                "title": "X-Enterprise-Id must be a UUID",
                "detail": f"got {header_value!r}",
                "errcode": "USR-ERR4",
            },
        )
