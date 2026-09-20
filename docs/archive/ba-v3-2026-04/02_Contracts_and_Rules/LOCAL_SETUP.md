---
sidebar_position: 5
title: Local MVP Setup — Single Tenant
description: Hướng dẫn chạy Kaori AI trên laptop cá nhân — single tenant, no GPU, simplified stack
tags: ['local', 'mvp', 'ollama', 'single-tenant', 'dev-setup']
---

# Local MVP Setup — Kaori AI Single-Tenant

> Version: 1.0 · Ngày: 2026-04-19
>
> Hướng dẫn chạy toàn bộ Kaori AI trên **1 laptop cá nhân** cho phase MVP: single tenant (1 enterprise), không GPU dedicated, simplified stack. Multi-tenant + production scale sẽ migrate sau.

---

## 🎯 Mục tiêu phase local MVP

- ✅ Chạy được trên **Intel i9-13900H + 16GB RAM + Intel Iris Xe (no dedicated GPU)**
- ✅ Single enterprise hardcoded (không cần tenant isolation strict)
- ✅ 4 priority features: Data Pipeline · LLM Insights · Frontend UI · Authentication
- ⚠️ **Skip tạm thời**: Kafka, PgBouncer, K8s, multi-GPU, ROI Hybrid billing, MCP server, Knowledge Graph (Phase 2+)
- 🎯 Target resource usage: **≤ 10GB RAM**, **≤ 50GB disk**

---

## 📊 Resource Budget

| Component | RAM | CPU | Disk | Notes |
|-----------|-----|-----|------|-------|
| Postgres 16 | ~500MB | 1-2 cores | ~2GB | Docker |
| Redis 7 | ~50MB | <1 core | ~500MB | Docker |
| Ollama + Qwen 3B Q4 | ~3-4GB | 4-8 cores | ~2GB | Native host |
| FastAPI backend | ~500MB | 1-2 cores | ~500MB | Python venv |
| Next.js dev | ~800MB | 1-2 cores | ~500MB | `npm run dev` |
| VS Code / IDE | ~1-2GB | — | — | Free RAM |
| OS Windows | ~3-4GB | — | — | Background |
| **Total** | **~9-10GB** | 8-14 cores OK | ~6GB | Còn ~6GB headroom |

**Quan trọng:** Skip Java backend + Kafka ở MVP local. Tất cả feature dồn vào FastAPI Python để tiết kiệm RAM. Java sẽ add lại khi scale lên nhiều tenant/service.

---

## 🏗 Simplified Architecture

```
┌────────────────────────────────────────────────┐
│  Browser http://localhost:3000                 │
└───────────────────┬────────────────────────────┘
                    │
┌───────────────────▼────────────────────────────┐
│  Next.js 14 (dev mode)                         │
│  - 4 portals (P1/P2/P3/P4 routed by role)      │
│  - API proxy /api/* → FastAPI :8082            │
└───────────────────┬────────────────────────────┘
                    │
┌───────────────────▼────────────────────────────┐
│  FastAPI Python :8082 (single backend)         │
│  - Auth (JWT)                                  │
│  - Pipeline (upload/clean/analyze)             │
│  - Insights (LLM client)                       │
│  - Single tenant hardcoded                     │
└──┬────────────┬──────────────────┬─────────────┘
   │            │                  │
   ▼            ▼                  ▼
┌──────┐   ┌───────┐         ┌────────────┐
│ PG   │   │ Redis │         │ Ollama     │
│ :5432│   │ :6379 │         │ :11434     │
│docker│   │docker │         │ native     │
└──────┘   └───────┘         │ Qwen 3B    │
                             └────────────┘
```

**Không chạy:** kafka-ui, pgbouncer, vLLM, Java Spring Boot, k8s, Prometheus, Grafana.

---

## 📦 Bước 1 — Cài đặt phần mềm

### 1.1 Docker Desktop (cho Postgres + Redis)

Tải [Docker Desktop for Windows](https://www.docker.com/products/docker-desktop) → cài đặt.

Mở PowerShell kiểm tra:
```powershell
docker --version
docker compose version
```

Vào Docker Desktop → Settings → Resources → set **Memory = 4GB** (đủ cho Postgres + Redis), **CPUs = 4**.

### 1.2 Ollama (LLM server native)

Tải [Ollama Windows](https://ollama.com/download/windows) → cài đặt. Chạy sau khi cài:

```powershell
# Verify
ollama --version

# Pull Qwen 2.5-3B quantized (2GB download)
ollama pull qwen2.5:3b-instruct-q4_K_M

# Test
ollama run qwen2.5:3b-instruct-q4_K_M "Xin chào, bạn là ai?"
```

**Alternatives nếu RAM quá tight:**
- `qwen2.5:1.5b-instruct-q4_K_M` — nhẹ hơn (~1.5GB RAM), response kém hơn
- `qwen2.5:7b-instruct-q4_K_M` — tốt hơn nhưng cần ~6GB RAM (không khuyến nghị với 16GB)

Ollama expose OpenAI-compatible API ở `http://localhost:11434/v1`.

### 1.3 Python 3.12 + Node 20 + JDK 21 (optional)

```powershell
# Python
winget install Python.Python.3.12

# Node
winget install OpenJS.NodeJS.LTS

# JDK (chỉ cần nếu tương lai dùng Java backend — skip MVP)
# winget install Microsoft.OpenJDK.21
```

---

## 🐳 Bước 2 — Simplified docker-compose

Tạo file mới **`D:\Kaori AI\codebase\kaori-infra\docker-compose.local.yml`**:

```yaml
# Simplified local MVP — chỉ Postgres + Redis
# Skip Kafka, PgBouncer, Kafka UI (add later khi multi-tenant)

services:
  postgres:
    image: postgres:16-alpine
    container_name: kaori-pg-local
    environment:
      POSTGRES_USER: kaori
      POSTGRES_PASSWORD: kaori_local_dev
      POSTGRES_DB: kaori
    ports:
      - "5432:5432"
    volumes:
      - pg_local_data:/var/lib/postgresql/data
      - ./postgres/init:/docker-entrypoint-initdb.d:ro
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U kaori"]
      interval: 5s
      retries: 10
    deploy:
      resources:
        limits:
          memory: 1G
          cpus: '2'

  redis:
    image: redis:7-alpine
    container_name: kaori-redis-local
    command: redis-server --requirepass kaori_local_redis
    ports:
      - "6379:6379"
    volumes:
      - redis_local_data:/data
    deploy:
      resources:
        limits:
          memory: 128M
          cpus: '0.5'

volumes:
  pg_local_data:
  redis_local_data:
```

Khởi động:
```powershell
cd "D:\Kaori AI\codebase\kaori-infra"
docker compose -f docker-compose.local.yml up -d

# Check
docker ps
# Expect: kaori-pg-local + kaori-redis-local
```

---

## 🗃 Bước 3 — Simplified DB schema

Với single tenant, không cần 13 schemas + role isolation. Tạo file **`D:\Kaori AI\codebase\kaori-infra\postgres\init\02_local_single_tenant.sql`**:

```sql
-- Single tenant local: tất cả trong public schema, 1 enterprise hardcoded
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- Seed 1 enterprise duy nhất cho local dev
INSERT INTO platform.enterprises (id, workspace_id, legal_name, display_name, industry_code)
VALUES (
  '00000000-0000-0000-0000-000000000001',
  '00000000-0000-0000-0000-000000000001',
  'Kaori Local Dev',
  'Kaori Dev',
  'RETAIL'
) ON CONFLICT DO NOTHING;

-- Default admin user (password: admin123 — CHỈ DEV!)
INSERT INTO identity.enterprise_users (id, enterprise_id, email, full_name, password_hash, is_active, activated_at)
VALUES (
  '00000000-0000-0000-0000-000000000100',
  '00000000-0000-0000-0000-000000000001',
  'admin@kaori.local',
  'Local Admin',
  '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN5tyG9zHJK6X0xS8FXay', -- bcrypt of "admin123"
  true,
  now()
) ON CONFLICT DO NOTHING;

-- Grant MANAGER role
INSERT INTO identity.enterprise_user_roles (user_id, role_code)
VALUES ('00000000-0000-0000-0000-000000000100', 'MANAGER')
ON CONFLICT DO NOTHING;
```

Restart Postgres để apply init script:
```powershell
docker compose -f docker-compose.local.yml down
docker volume rm kaori-infra_pg_local_data  # wipe data
docker compose -f docker-compose.local.yml up -d
```

**Dev credentials:**
- Email: `admin@kaori.local`
- Password: `admin123`
- Tenant ID hardcoded: `00000000-0000-0000-0000-000000000001`

---

## 🐍 Bước 4 — FastAPI backend (single-backend merged)

### 4.1 Thêm module `ollama_client` vào Python backend

File mới **`D:\Kaori AI\codebase\kaori-backend-python\app\llm_gateway\ollama_client.py`**:

```python
"""Ollama client — OpenAI-compatible adapter cho local dev.

Production sẽ swap sang vLLM khi có GPU dedicated.
"""
from openai import AsyncOpenAI

from app.shared.config import settings

# Ollama expose OpenAI-compat API ở /v1
ollama_client = AsyncOpenAI(
    base_url=settings.ollama_base_url,  # http://localhost:11434/v1
    api_key="ollama-not-used",  # Ollama không check API key
)

DEFAULT_MODEL = "qwen2.5:3b-instruct-q4_K_M"


async def chat(messages: list[dict], model: str = DEFAULT_MODEL, **kwargs) -> str:
    """Simple chat wrapper."""
    response = await ollama_client.chat.completions.create(
        model=model,
        messages=messages,
        **kwargs,
    )
    return response.choices[0].message.content or ""


async def generate_json(messages: list[dict], schema: dict, model: str = DEFAULT_MODEL) -> dict:
    """JSON-mode structured output. Qwen 2.5 supports native."""
    import json
    response = await ollama_client.chat.completions.create(
        model=model,
        messages=messages,
        response_format={"type": "json_object"},
    )
    return json.loads(response.choices[0].message.content or "{}")
```

Thêm vào `app/shared/config.py`:

```python
# Trong class Settings:
ollama_base_url: str = "http://localhost:11434/v1"
ollama_default_model: str = "qwen2.5:3b-instruct-q4_K_M"

# Disable Kafka cho local
kafka_enabled: bool = False
```

### 4.2 Skip Kafka consumers cho local

Thêm guard trong `app/main.py`:

```python
from app.shared.config import settings

@asynccontextmanager
async def lifespan(app: FastAPI):
    # Start Kafka consumers only if enabled
    if settings.kafka_enabled:
        # start consumers...
        pass
    else:
        print("⚠️  Kafka disabled — local MVP mode (single tenant)")
    yield
```

### 4.3 Single-tenant middleware simplify

File **`app/shared/tenant/middleware.py`** — thêm mode simple:

```python
LOCAL_TENANT_ID = UUID("00000000-0000-0000-0000-000000000001")

class TenantMiddleware(BaseHTTPMiddleware):
    async def dispatch(self, request: Request, call_next):
        if settings.single_tenant_mode:
            # Skip JWT check cho endpoint public; vẫn verify cho protected
            if request.url.path.startswith(("/healthz", "/docs", "/openapi.json")):
                return await call_next(request)
            # Hardcode tenant = local enterprise
            TenantContext.set(LOCAL_TENANT_ID, user_id=LOCAL_TENANT_ID)
            try:
                return await call_next(request)
            finally:
                TenantContext.clear()
        else:
            # Production path — full JWT check (code hiện tại)
            return await super().dispatch(request, call_next)
```

Thêm `single_tenant_mode: bool = True` vào `Settings`.

### 4.4 Run

```powershell
cd "D:\Kaori AI\codebase\kaori-backend-python"

# Setup venv nếu chưa
python -m venv .venv
.venv\Scripts\Activate.ps1
pip install -e ".[dev]"

# Env
Copy-Item .env.example .env
# Edit .env: thêm dòng
#   DB_URL=postgresql+asyncpg://kaori:kaori_local_dev@localhost:5432/kaori
#   REDIS_URL=redis://:kaori_local_redis@localhost:6379/0
#   OLLAMA_BASE_URL=http://localhost:11434/v1
#   SINGLE_TENANT_MODE=true
#   KAFKA_ENABLED=false

# Migrate
alembic upgrade head

# Run
uvicorn app.main:app --reload --port 8082
```

Test LLM integration:
```powershell
# Healthcheck
curl http://localhost:8082/healthz

# Test Ollama chat (trong Python REPL hoặc curl)
curl http://localhost:11434/v1/chat/completions `
  -H "Content-Type: application/json" `
  -d '{\"model\":\"qwen2.5:3b-instruct-q4_K_M\",\"messages\":[{\"role\":\"user\",\"content\":\"Tại sao khách hàng rời bỏ?\"}]}'
```

---

## 🎨 Bước 5 — Frontend Next.js

```powershell
cd "D:\Kaori AI\codebase\kaori-web"

# Install
npm install

# Env
Copy-Item .env.example .env.local
# Edit .env.local — đổi JAVA_API_URL thành Python (local không có Java)
#   PYTHON_API_URL=http://localhost:8082
#   JAVA_API_URL=http://localhost:8082   # cùng port — bridge tới Python khi không có Java
#   NEXTAUTH_SECRET=change_me_32_chars_local_dev_only_secret

# Run dev
npm run dev
```

Mở http://localhost:3000 — landing page Kaori.

---

## ✅ Bước 6 — Smoke test end-to-end

```powershell
# 1. Check Postgres
docker exec -it kaori-pg-local psql -U kaori -c "SELECT count(*) FROM platform.enterprises;"
# Expect: 1

# 2. Check Redis
docker exec -it kaori-redis-local redis-cli -a kaori_local_redis PING
# Expect: PONG

# 3. Check Ollama
ollama list
# Expect: qwen2.5:3b-instruct-q4_K_M listed

# 4. Check FastAPI
curl http://localhost:8082/healthz
# Expect: {"status":"ok"}

# 5. Check Next.js
# Browser http://localhost:3000 — see Kaori landing
```

---

## 🚀 Bước 7 — First Insight demo

Khi đã có data pipeline cơ bản, test tích hợp LLM:

```python
# In Python REPL hoặc test file
import asyncio
from app.llm_gateway.ollama_client import chat

async def test_insight():
    messages = [
        {"role": "system", "content": "Bạn là trợ lý phân tích dữ liệu kinh doanh. Trả lời bằng tiếng Việt business, không dùng thuật ngữ kỹ thuật."},
        {"role": "user", "content": "Dữ liệu: 100 khách hàng, 30 khách không mua trong 60 ngày, tổng doanh thu giảm 15%. Hãy giải thích Chuyện gì · Tại sao · Nên làm gì?"},
    ]
    result = await chat(messages)
    print(result)

asyncio.run(test_insight())
```

Expected output (tiếng Việt, khoảng 10-30 giây trên CPU i9):
```
**Chuyện gì đang xảy ra:** 30% khách hàng không mua trong 60 ngày, doanh thu giảm 15%...
**Tại sao:** Có thể do chu kỳ mua thưa, sản phẩm kém hấp dẫn, hoặc cạnh tranh...
**Nên làm gì:** (1) Gửi voucher cho 30 khách; (2) Phân tích sản phẩm top; (3) Khảo sát NPS...
```

---

## ⚡ Tips tối ưu hiệu suất laptop

### Giảm tải CPU
- Ollama chạy CPU-intensive khi inference → **đóng Chrome tabs không cần**, đóng apps nặng khi test LLM
- Setting Windows Power → "Best Performance" khi dev
- Qwen 3B response time ~15-30s trên i9 CPU-only. Chấp nhận được cho dev.

### Giảm Docker RAM
- Giới hạn Postgres memory 1GB (đã set trong docker-compose.local.yml)
- Docker Desktop Settings → WSL 2 → `.wslconfig` với `memory=4GB`

### Background Ollama
- Ollama chạy daemon, không cần mở GUI mỗi lần
- Dừng khi không dùng: `ollama stop qwen2.5:3b-instruct-q4_K_M`

### Dev without Ollama (mock mode)
Khi UI/API dev mà không cần LLM thật, set env `LLM_MOCK_MODE=true` — trả fake response instant:

```python
# app/llm_gateway/client.py
if settings.llm_mock_mode:
    return "[MOCK] Qwen 3B response placeholder for dev."
```

---

## 🗺 Roadmap migrate từ local → production

| Phase | Trigger | Migration action |
|-------|---------|------------------|
| Local MVP (hiện tại) | 1 enterprise | Hardcoded tenant, Ollama CPU, no Kafka |
| Staging (2nd enterprise) | 2-3 enterprises | Enable tenant middleware, add Kafka, thuê GPU cloud cho vLLM |
| Production scale | 10+ enterprises | K8s deploy, dedicated GPU node, PgBouncer, Prometheus, full Java backend for enterprise features |

---

## ⚠️ Những gì SKIP ở local MVP (add lại sau)

| Feature | Why skip | When to add |
|---------|----------|-------------|
| Kafka event bus | Quá nặng RAM cho 1 tenant | Khi cần async giữa 2+ services |
| Java Spring Boot backend | Duplicate với Python cho single tenant | Khi cần Spring Security enterprise/Spring Batch |
| Multi-tenant strict isolation | Hardcode 1 enterprise dễ hơn | Khi onboard 2nd enterprise |
| PgBouncer | < 100 connections không cần | Khi > 100 concurrent users |
| vLLM + GPU | Laptop không có GPU | Khi deploy cloud với GPU node |
| Knowledge Graph (2.21) | Phase 2 feature | Khi có lineage needs |
| MCP Server (5.10) | Phase 3 feature | Khi muốn Claude Desktop integration |
| ROI Hybrid billing | Phase 2 add-on | Khi có enterprise opt-in |
| Kubernetes | Overkill cho 1 laptop | Khi cần HA + auto-scale |
| Prometheus + Grafana | Nice-to-have, không critical | Khi cần ops monitoring |
| Guardrails full server | Inline library đủ | Khi có cross-service validation |
| Multi-agent framework | Single-prompt đủ cho MVP | Khi Insight engine cần multi-step |
| Partition tables | Data < 1M rows không cần | Khi > 10M rows |

---

## 🎯 Definition of Done — Local MVP

Hoàn thành local MVP khi:

- [ ] Docker Postgres + Redis chạy ổn định
- [ ] Ollama + Qwen 2.5-3B response được tiếng Việt
- [ ] FastAPI `/healthz` + 1 endpoint upload file test passed
- [ ] Next.js `/` trang landing load được
- [ ] Login với `admin@kaori.local` / `admin123` thành công
- [ ] Upload 1 file CSV test → thấy được kết quả schema detection
- [ ] 1 insight demo từ Qwen trả lời tiếng Việt business
- [ ] Total RAM usage khi chạy đủ stack < 12GB

Khi đạt, bạn đã có MVP chạy local — đủ để showcase, dev feature tiếp, hoặc onboard beta user đầu tiên.

---

*Liên quan:* [LLM_Architecture.md](./LLM_Architecture.md) (production-grade full stack) · [Feature_Tree_Kaori_AI.md](./Feature_Tree_Kaori_AI.md) (full feature catalog)
