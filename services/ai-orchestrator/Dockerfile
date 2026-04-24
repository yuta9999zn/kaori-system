FROM python:3.11-slim
WORKDIR /app

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Copy service source as the 'ai_orchestrator' Python package
# Build context is ./services/ai-orchestrator (set in docker-compose)
COPY . /app/ai_orchestrator/

# config/, utils/, etl/ are volume-mounted from repo root at runtime
ENV PYTHONPATH=/app

EXPOSE 8093
CMD ["uvicorn", "ai_orchestrator.main:app", "--host", "0.0.0.0", "--port", "8093"]
