"""Health check — liveness and readiness."""
from fastapi import APIRouter
from ..shared.db import get_pool
from ..engine.llm_router import OLLAMA_HOST
import httpx

router = APIRouter()


@router.get("/health")
async def health():
    return {"status": "ok", "service": "kaori-ai-orchestrator"}


@router.get("/health/ready")
async def readiness():
    checks: dict[str, str] = {}

    # DB
    try:
        pool = get_pool()
        await pool.fetchval("SELECT 1")
        checks["db"] = "ok"
    except Exception as exc:
        checks["db"] = f"error: {exc}"

    # Ollama
    try:
        async with httpx.AsyncClient(timeout=3.0) as client:
            r = await client.get(f"{OLLAMA_HOST}/api/tags")
            checks["ollama"] = "ok" if r.status_code == 200 else f"http_{r.status_code}"
    except Exception as exc:
        checks["ollama"] = f"error: {exc}"

    all_ok = all(v == "ok" for v in checks.values())
    return {"ready": all_ok, "checks": checks}
