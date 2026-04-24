"""
Kaori Data Pipeline — FastAPI service
Wraps existing ETL scripts (etl/ingest.py, utils/excel_parser.py)
and exposes them as REST endpoints with Bronze/Silver/Gold layers.
"""
import asyncio
import os
import sys
from contextlib import asynccontextmanager

import structlog
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from prometheus_fastapi_instrumentator import Instrumentator

# Add parent dir to path so we can import existing etl/ and utils/
sys.path.insert(0, "/app")

from .routers import upload, schema, clean, analyze, results, health
from .shared.db import init_db_pool, close_db_pool
from .shared.kafka_producer import init_kafka, close_kafka

log = structlog.get_logger()


@asynccontextmanager
async def lifespan(app: FastAPI):
    log.info("kaori.pipeline.starting")
    await init_db_pool()
    await init_kafka()
    yield
    log.info("kaori.pipeline.stopping")
    await close_db_pool()
    await close_kafka()


app = FastAPI(
    title="Kaori Data Pipeline",
    description="File upload, column detection, data cleaning, and analysis pipeline",
    version="1.0.0",
    lifespan=lifespan,
    docs_url="/docs",
    redoc_url=None,
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],  # Gateway handles CORS; pipeline is internal
    allow_methods=["*"],
    allow_headers=["*"],
)

Instrumentator().instrument(app).expose(app)

# Routers
app.include_router(health.router)
app.include_router(upload.router,  prefix="/upload",  tags=["Bronze — Upload"])
app.include_router(schema.router,  prefix="/schema",  tags=["Canonical — Schema"])
app.include_router(clean.router,   prefix="/clean",   tags=["Silver — Cleaning"])
app.include_router(analyze.router, prefix="/analyze", tags=["Gold — Analysis"])
app.include_router(results.router, prefix="/results", tags=["Results"])
