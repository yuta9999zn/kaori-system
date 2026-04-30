FROM python:3.14-slim
WORKDIR /app

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Copy service source as the 'ai_orchestrator' Python package
# Build context is ./services/ai-orchestrator (set in docker-compose)
COPY . /app/ai_orchestrator/

# config/, utils/, etl/ are volume-mounted from repo root at runtime
ENV PYTHONPATH=/app

EXPOSE 8093

# B3 PR #9 — bounded request concurrency. Same rationale as
# data-pipeline/Dockerfile. ai-orchestrator's chat SSE endpoints
# can hold connections open for tens of seconds; the per-worker
# concurrency cap stops a flood of long-lived chats from starving
# the request executor.
CMD ["uvicorn", "ai_orchestrator.main:app", "--host", "0.0.0.0", "--port", "8093", "--workers", "2", "--limit-concurrency", "100"]
