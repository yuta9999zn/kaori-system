"""
Kaori AI Orchestrator — FastAPI service
Handles analysis execution, strategy frameworks, dashboard aggregation,
and AI-powered insights. Consumes pipeline events from Kafka.

K-3: All LLM calls route through engine/llm_router.py
K-10: Framework selection is deterministic — 1 question = 1 framework
"""
import asyncio
import os
from contextlib import asynccontextmanager

import structlog
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from prometheus_fastapi_instrumentator import Instrumentator

from .shared.db import init_db_pool, close_db_pool
from .shared.kafka_producer import init_kafka, close_kafka
from .consumers.pipeline_consumer import start_pipeline_consumer, stop_pipeline_consumer
from .routers import analytics, strategy, dashboard, health

log = structlog.get_logger()


@asynccontextmanager
async def lifespan(app: FastAPI):
    log.info("kaori.orchestrator.starting")
    await init_db_pool()
    await init_kafka()
    consumer_task = asyncio.create_task(start_pipeline_consumer())
    yield
    log.info("kaori.orchestrator.stopping")
    await stop_pipeline_consumer()
    consumer_task.cancel()
    await close_kafka()
    await close_db_pool()


app = FastAPI(
    title="Kaori AI Orchestrator",
    description="Analysis execution, strategy frameworks, dashboard, insights",
    version="1.0.0",
    lifespan=lifespan,
    docs_url="/docs",
    redoc_url=None,
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],   # Gateway handles CORS; this service is internal
    allow_methods=["*"],
    allow_headers=["*"],
)

Instrumentator().instrument(app).expose(app)

app.include_router(health.router)
app.include_router(analytics.router, prefix="/api/v1/analytics", tags=["Analytics"])
app.include_router(strategy.router,  prefix="/api/v1",           tags=["Strategy & AI"])
app.include_router(dashboard.router, prefix="/api/v1",           tags=["Dashboard & Insights"])
