from contextlib import asynccontextmanager

import structlog
from fastapi import FastAPI, HTTPException
from prometheus_fastapi_instrumentator import Instrumentator

from config import get_settings
from errors import register_problem_handlers
from models import SendRequest, SendResponse
from smtp_client import SmtpClient
from tracing import configure_structlog_with_trace, setup_tracing

# Phase 2 #2/#5 — structlog with trace_id/span_id enrichment.
configure_structlog_with_trace("kaori-notification-service")

log = structlog.get_logger()
_client: SmtpClient | None = None


@asynccontextmanager
async def lifespan(app: FastAPI):
    global _client
    settings = get_settings()
    _client = SmtpClient(settings)
    log.info("notification_service.started", smtp_host=settings.smtp_host)
    yield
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
