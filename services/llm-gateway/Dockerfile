FROM python:3.11-slim
WORKDIR /app

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Source as the `llm_gateway` package, matching how other Python services
# are mounted (data-pipeline, ai-orchestrator).
COPY . /app/llm_gateway/

ENV PYTHONPATH=/app

EXPOSE 8095

CMD ["uvicorn", "llm_gateway.main:app", "--host", "0.0.0.0", "--port", "8095"]
