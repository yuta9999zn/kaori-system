from contextlib import asynccontextmanager

import structlog
from fastapi import FastAPI, HTTPException
from prometheus_fastapi_instrumentator import Instrumentator

from config import get_settings
from db import close_db_pool, init_db_pool
from errors import register_problem_handlers
from log_context import LogContextMiddleware
from models import SendRequest, SendResponse
from outbox_poller import OutboxPoller
from smtp_client import SmtpClient
from tracing import configure_structlog_with_trace, setup_tracing

# Phase 2 #2/#5 — structlog with trace_id/span_id enrichment.
configure_structlog_with_trace("kaori-notification-service")

log = structlog.get_logger()
_client: SmtpClient | None = None
_poller: OutboxPoller | None = None


@asynccontextmanager
async def lifespan(app: FastAPI):
    global _client, _poller
    settings = get_settings()
    _client = SmtpClient(settings)

    # Issue #6 outbox — start the poller after the SMTP client + DB
    # pool are ready. Gated by ``OUTBOX_POLL_ENABLED`` so a one-off
    # debug deploy can keep the legacy direct-HTTP endpoint alive
    # without burning DB connections on a poll loop nothing reads.
    if settings.outbox_poll_enabled:
        await init_db_pool(settings)
        _poller = OutboxPoller(settings, _client)
        _poller.start()
    else:
        log.info("outbox.poller.disabled_by_config")

    log.info("notification_service.started", smtp_host=settings.smtp_host)
    yield

    if _poller is not None:
        await _poller.stop()
        await close_db_pool()
    log.info("notification_service.stopped")


app = FastAPI(
    title="Kaori Notification Service",
    version="1.0.0",
    docs_url="/docs",
    redoc_url=None,
    lifespan=lifespan,
)

# Phase 2 #2/#5 — OpenTelemetry to Tempo. notification-service has no
# Kafka dep (HTTP only), so we skip the aiokafka instrumentor.
setup_tracing("kaori-notification-service", app, instrument_kafka=False)

# P1-S1 (OBS-012 / K-19) — bind gateway-trusted X-* headers into structlog
# scope so every log line carries tenant_id / user_id / role / session_id.
# notification-service receives internal HTTP from auth-service with X-*
# forwarded by gateway, so middleware applies same way.
app.add_middleware(LogContextMiddleware)

Instrumentator().instrument(app).expose(app)

# K-14: RFC 7807 error envelope on every error path.
register_problem_handlers(app)


@app.post("/internal/notifications/send", response_model=SendResponse, status_code=200)
async def send_notification(req: SendRequest):
    if _client is None:
        raise HTTPException(status_code=503, detail="SMTP client not ready")
    try:
        msg_id = await _client.send(req.to, req.template.value, req.context)
        return SendResponse(success=True, message_id=msg_id)
    except Exception as exc:
        log.error("notification.send.failed", to=req.to, template=req.template, error=str(exc))
        raise HTTPException(
            status_code=500,
            detail={"success": False, "error": f"Failed to send notification: {exc}"},
        )


@app.get("/health")
async def health():
    return {"status": "ok", "service": "notification-service"}
