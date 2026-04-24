FROM python:3.11-slim
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    libmagic1 \
    && rm -rf /var/lib/apt/lists/*

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Copy service source as the 'data_pipeline' Python package
# Build context is ./services/data-pipeline (set in docker-compose)
COPY . /app/data_pipeline/

# config/, etl/, utils/ are volume-mounted from repo root at runtime
ENV PYTHONPATH=/app

EXPOSE 8092
CMD ["uvicorn", "data_pipeline.main:app", "--host", "0.0.0.0", "--port", "8092"]
