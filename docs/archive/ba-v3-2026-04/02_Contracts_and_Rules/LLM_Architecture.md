---
sidebar_position: 4
title: LLM Architecture — Qwen + vLLM + Agents + Guardrails
description: Kiến trúc LLM end-to-end cho Kaori AI — self-hosted Qwen qua vLLM + external AI gateway + multi-agent orchestration + Guardrails validation
tags: ['llm', 'qwen', 'vllm', 'agent', 'guardrails', 'architecture']
---

# LLM Architecture — Kaori AI

> Version: 1.0 · Ngày: 2026-04-19 · Trạng thái: Draft
>
> Kiến trúc LLM end-to-end cho Kaori AI: self-hosted **Qwen** qua **vLLM** + external AI (OpenAI/Claude/Gemini) + multi-agent orchestration + **Guardrails** validation layer.

---

## 1. Mục tiêu & Ràng buộc

| Mục tiêu | Ràng buộc |
|----------|-----------|
| Privacy-first — data không rời tenant trừ khi user opt-in | Internal LLM mặc định, External opt-in |
| Multilingual — tiếng Việt business fluent | Qwen 2.5+ hỗ trợ VN tốt nhất trong OSS LLM |
| Cost-efficient — token budget per enterprise plan | vLLM batching + quantization giảm 60-80% cost |
| Explainable — mọi insight phải cite data | Guardrails enforce citations ≥1 |
| Safe — không leak PII, không toxic output | Guardrails Input/Output Guards |
| Scalable — hỗ trợ 100+ enterprise đồng thời | vLLM tensor parallel + continuous batching |

---

## 2. Stack Components

### 🦙 2.1 vLLM — LLM Serving Engine

**Chọn:** [vllm-project/vllm](https://github.com/vllm-project/vllm)

| Feature | Benefit cho Kaori |
|---------|-------------------|
| PagedAttention | Memory-efficient serving, nhiều concurrent users |
| Continuous batching | Throughput cao với variable-length requests |
| Quantization (AWQ, GPTQ, FP8) | Qwen 14B chạy trên single L4 GPU (24GB) |
| OpenAI-compatible API | Drop-in replacement cho external AI |
| Tensor parallelism | Qwen 32B/72B split multi-GPU |
| Structured outputs (xgrammar/guidance) | JSON schema enforcement |
| LoRA multi-adapter | Fine-tuned models per-industry |

### 🧠 2.2 Qwen — Internal LLM Model

**Chọn:** Qwen 2.5 series (Alibaba Cloud, Apache 2.0)

Lý do chọn Qwen:
- **Multilingual** strong — VN và Trung văn tốt hơn Llama 3
- **Business/reasoning** benchmarks cao với size tương đương
- **Apache 2.0** — commercial-friendly, không restriction như Llama Community License
- **Sizes flexible** — 0.5B, 1.5B, 3B, 7B, 14B, 32B, 72B + MoE variants
- **Structured output** support native (function calling)

Kaori deployment tiers:

| Tier | Model | GPU cần | Use case |
|------|-------|---------|----------|
| Dev | Qwen 2.5-3B-Instruct (AWQ) | 1× T4 16GB | Unit test, CI |
| Staging | Qwen 2.5-7B-Instruct (AWQ) | 1× L4 24GB | Integration env |
| Prod (base) | Qwen 2.5-14B-Instruct (AWQ) | 1× L40S 48GB | Phase 1 MVP |
| Prod (scale) | Qwen 2.5-32B-Instruct (AWQ) | 2× A100 80GB (TP=2) | Phase 2 Scale |
| Prod (max) | Qwen 2.5-72B-Instruct (FP8) | 4× H100 80GB (TP=4) | Phase 3 Enterprise |

### 🤖 2.3 Agent Framework — Microsoft Agent Framework (MAF)

**Chọn:** [microsoft/agent-framework](https://github.com/microsoft/agent-framework) (thay cho AutoGen)

> ⚠️ **Lưu ý quan trọng:** Microsoft đã chuyển AutoGen sang **maintenance mode** (tháng 10/2024) và khuyến nghị projects mới dùng **Microsoft Agent Framework (MAF)** — enterprise-ready successor với stable APIs, long-term support, built-in A2A và MCP interoperability.

Kaori AI mới build → dùng **MAF**. Giữ AutoGen làm reference patterns.

Alternative được xem xét:
- **LangGraph** (LangChain) — popular nhưng lock-in framework
- **CrewAI** — đơn giản nhưng ít enterprise features
- **Custom lightweight orchestration** — chi phí maintain cao

**Kaori Agents design:**

| Agent | Role | Khi dùng |
|-------|------|----------|
| **Planner Agent** | Phân tách task phức tạp | "Phân tích toàn diện doanh số Q1" → sub-tasks |
| **Retriever Agent** | RAG — pull data + docs | Fetch Gold views + knowledge_base_chunks |
| **Analyzer Agent** | Chạy analysis (stats/ML) | Churn prediction, segmentation |
| **Critic Agent** | Validate output | Check explain top_factors ≥3, business language |
| **Explainer Agent** | Convert sang tiếng Việt business | "feature_42=0.73" → "Khách không mua 60 ngày" |
| **Strategy Agent** | Generate action plan | "Nên làm gì?" — strategy recommendations |
| **BA Agent** | Translate ideas → specs | Auto-generate requirements doc |

### 🛡 2.4 Guardrails — LLM Validation Layer

**Chọn:** [guardrails-ai/guardrails](https://github.com/guardrails-ai/guardrails) (Apache 2.0)

Input Guards (chạy TRƯỚC khi gọi LLM):
- **PII Detection** — scan prompt có PII không, mask nếu External AI
- **Prompt Injection Detection** — chống jailbreak attempts
- **Topic Restriction** — reject off-topic (VD: user hỏi non-business)
- **Rate Limit** — per-user, per-enterprise

Output Guards (chạy SAU khi LLM trả):
- **JSON Schema Validation** — enforce output đúng schema Pydantic
- **Citations Required** — validate insights có ≥1 citation (rule 17 Karwin: See No Evil)
- **Top Factors ≥3** — churn_predictions.top_factors array length ≥ 3
- **Business Language** — detect jargon ("SHAP", "ETL", "API calls") + retry
- **Toxic Content Filter** — block offensive output
- **Hallucination Detection** — cross-check claims against data citations
- **Competitor Mention Block** — không quảng bá competitor

Deployment mode:
- **Inline library** (Python) cho internal LLM + external AI calls
- **Standalone server** (Flask/Docker) cho cross-service validation (Phase 2)

---

## 3. Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────────┐
│                       Kaori Web (Next.js)                           │
│                User request → Insight / Report / MCP                │
└────────────────────────────┬────────────────────────────────────────┘
                             │
┌────────────────────────────▼────────────────────────────────────────┐
│            Python Backend (FastAPI) — LLM Gateway Service           │
│                                                                     │
│  ┌─ Input Guardrails ────────────────────────────────────┐         │
│  │  PII Detect · Prompt Injection · Topic · Rate Limit  │         │
│  └────────────────────────────┬──────────────────────────┘         │
│                               ▼                                     │
│  ┌─ Privacy Router ──────────────────────────────────────┐         │
│  │  Enterprise config:                                    │         │
│  │   - INTERNAL_ONLY   → Qwen via vLLM                    │         │
│  │   - EXTERNAL_ALLOW  → User choice OpenAI/Claude/Gemini │         │
│  │   - HYBRID          → Internal for PII, External OK   │         │
│  └────────┬──────────────────────────────────────────┬───┘         │
│           │                                          │             │
│  ┌────────▼──────────────┐           ┌──────────────▼──────────┐  │
│  │  Agent Orchestration  │           │  Direct LLM Call        │  │
│  │  (Microsoft Agent     │           │  (single prompt/completion)│  │
│  │   Framework)          │           └──────────┬───────────────┘  │
│  │  Planner → Retriever  │                      │                  │
│  │  → Analyzer → Critic  │                      │                  │
│  │  → Explainer          │                      │                  │
│  └────────┬──────────────┘                      │                  │
│           │                                      │                  │
│  ┌────────▼──────────────────────────────────────▼───────────┐   │
│  │              LLM Client (OpenAI-compatible)                │   │
│  │  Switches between vLLM endpoint and external providers    │   │
│  └────────┬───────────────────────────────────────┬───────────┘   │
└───────────┼───────────────────────────────────────┼────────────────┘
            │                                        │
            ▼                                        ▼
  ┌──────────────────────┐              ┌──────────────────────────┐
  │  vLLM Server (GPU)   │              │  External AI Providers   │
  │  Qwen 2.5-14B AWQ    │              │  OpenAI · Claude · Gemini│
  │  OpenAI-compat API   │              │  Azure OpenAI            │
  │  :8000               │              └──────────────────────────┘
  └──────────┬───────────┘
             │
             ▼ response
┌────────────────────────────────────────────────────────────────────┐
│            Python Backend (LLM Gateway continues)                  │
│                                                                     │
│  ┌─ Output Guardrails ────────────────────────────────────┐        │
│  │  JSON Schema · Citations ≥1 · Top factors ≥3          │        │
│  │  Business language · Toxic filter · Hallucination     │        │
│  └────────────────────────────┬───────────────────────────┘        │
│                               │                                    │
│  ┌─ Post-processing ──────────▼───────────────────────────┐        │
│  │  Explainability translation (en → vi business)          │        │
│  │  Citation enrichment (link tới Knowledge Graph)         │        │
│  └────────────────────────────┬───────────────────────────┘        │
│                               │                                    │
│  ┌─ Logging & Billing ────────▼───────────────────────────┐        │
│  │  inference_logs (PARTITIONED)                           │        │
│  │  token_usage_daily → billing.enterprise_monthly_billing │        │
│  │  guardrail_violations                                   │        │
│  └─────────────────────────────────────────────────────────┘        │
└────────────────────────────────────────────────────────────────────┘
```

---

## 4. Deployment

### 4.1 Local Dev (docker-compose)

Thêm vào `kaori-infra/docker-compose.yml`:

```yaml
  vllm-qwen:
    image: vllm/vllm-openai:latest
    container_name: kaori-vllm-qwen
    runtime: nvidia
    deploy:
      resources:
        reservations:
          devices:
            - driver: nvidia
              count: 1
              capabilities: [gpu]
    environment:
      HUGGING_FACE_HUB_TOKEN: ${HF_TOKEN}
    command:
      - "--model"
      - "Qwen/Qwen2.5-3B-Instruct-AWQ"
      - "--quantization"
      - "awq_marlin"
      - "--max-model-len"
      - "8192"
      - "--gpu-memory-utilization"
      - "0.85"
      - "--port"
      - "8000"
    ports:
      - "8000:8000"
    volumes:
      - hf_cache:/root/.cache/huggingface

  guardrails-server:
    image: kaori/guardrails:latest  # build từ Dockerfile custom
    container_name: kaori-guardrails
    ports:
      - "8001:8000"
    environment:
      GUARDRAILS_CONFIG: /app/config.py
```

### 4.2 Production (Kubernetes)

**vLLM Qwen — GPU node:**
```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: vllm-qwen
spec:
  replicas: 2
  template:
    spec:
      nodeSelector:
        accelerator: nvidia-l40s
      containers:
        - name: vllm
          image: vllm/vllm-openai:latest
          resources:
            limits:
              nvidia.com/gpu: 1
              memory: 64Gi
          args:
            - "--model=Qwen/Qwen2.5-14B-Instruct-AWQ"
            - "--quantization=awq_marlin"
            - "--tensor-parallel-size=1"
            - "--max-num-seqs=128"
            - "--enable-prefix-caching"
            - "--enable-chunked-prefill"
```

**Horizontal scaling:**
- Per-request routing qua LiteLLM hoặc custom load balancer
- Shared KV cache (vLLM v1 supports disaggregated prefill/decode)
- Prefix caching cho system prompts chung

### 4.3 GPU Cost Estimate (Phase 1 MVP)

| Provider | GPU | $/giờ | $/tháng (24/7) |
|----------|-----|-------|----------------|
| Runpod | 1× L40S | ~$1.20 | ~$864 |
| Lambda Labs | 1× A6000 | ~$0.80 | ~$576 |
| AWS g6.2xlarge | 1× L4 | $1.08 | ~$778 |
| Bare-metal VN | 1× RTX 4090 | ~$0.50 | ~$360 |

**Recommendation Phase 1:** Bare-metal VN hoặc Runpod spot (~$400/tháng cho Qwen 14B).

---

## 5. Agent Workflows

### 5.1 Insight Generation (Multi-agent)

User request: *"Phân tích tình hình khách hàng Q1 2026"*

```
1. Planner Agent nhận task
   → Phân tách: (a) Fetch churn data, (b) Fetch revenue data,
                 (c) Run SWOT, (d) Generate insights

2. Retriever Agent (cho mỗi sub-task)
   → Query Gold views, graph_nodes liên quan
   → Fetch knowledge_base_chunks semantic search

3. Analyzer Agent
   → Run Basic/Intermediate analysis tương ứng
   → Compute framework results (SWOT cells fill)

4. Explainer Agent
   → Translate SHAP → tiếng Việt business
   → Top factors ≥3 enforcement

5. Critic Agent
   → Validate: citations có link tới data thật?
   → Confidence score hợp lý?
   → Output đúng JSON schema?
   → Nếu fail → retry với feedback

6. Insight Engine
   → Trả về user: "Chuyện gì · Tại sao · Nên làm gì"
```

### 5.2 Auto DB Design (EP-F07)

User flow: sau khi chạy pipeline 5 bước thành công.

```
1. Schema Analyzer Agent
   → Analyze column patterns, cardinality, null rates

2. Normalization Agent
   → Propose 3NF schema hoặc star schema tuỳ use case

3. Validator Agent (Critic)
   → Check Karwin antipatterns (FLOAT→NUMERIC, ENUM→lookup, ...)
   → Flag violations + suggest fix

4. Migration Generator
   → Emit CREATE TABLE + indexes + FK scripts
   → Preview ERD
```

### 5.3 MCP Tool Calling

MCP client (Claude Desktop, Cursor) gọi Kaori tool qua MCP protocol.

```
1. MCP request với tenant JWT
2. Authz PDP check (RBAC + ABAC)
3. If tool = semantic_search or query_dataset → retrieve data
4. Pass through Guardrails output (PII masking nếu external)
5. Return JSON-RPC response
```

---

## 6. Guardrails Policies

### 6.1 Input Guards (Hub validators to install)

```bash
guardrails hub install hub://guardrails/detect_pii
guardrails hub install hub://guardrails/prompt_injection_detector
guardrails hub install hub://guardrails/topic_restriction
guardrails hub install hub://guardrails/toxic_language
```

Config ví dụ:

```python
from guardrails import Guard, OnFailAction
from guardrails.hub import DetectPII, PromptInjectionDetector, ToxicLanguage

kaori_input_guard = Guard().use_many(
    DetectPII(pii_entities=["EMAIL_ADDRESS", "PHONE_NUMBER", "PERSON",
                            "VN_CCCD", "CREDIT_CARD"],
              on_fail=OnFailAction.FIX),  # Mask PII trước khi gửi LLM
    PromptInjectionDetector(threshold=0.8,
                             on_fail=OnFailAction.EXCEPTION),
    ToxicLanguage(threshold=0.7,
                  on_fail=OnFailAction.EXCEPTION),
)
```

### 6.2 Output Guards

```python
from guardrails.hub import (
    ValidJson, ValidLength, CompetitorCheck,
    ToxicLanguage, ProfanityFree
)
from kaori.guards import TopFactorsMinLength, CitationRequired, BusinessLanguage

kaori_output_guard = Guard().use_many(
    ValidJson(on_fail=OnFailAction.REASK),     # Retry nếu không phải JSON
    TopFactorsMinLength(min_count=3,           # Custom validator Kaori
                         on_fail=OnFailAction.REASK),
    CitationRequired(on_fail=OnFailAction.REASK),
    BusinessLanguage(banned_terms=["SHAP", "ETL", "API calls",
                                     "tokens", "dtype"],
                      on_fail=OnFailAction.FIX),
    ToxicLanguage(threshold=0.5, on_fail=OnFailAction.EXCEPTION),
)
```

### 6.3 Custom Validators (Kaori-specific)

Implement trong `kaori-backend-python/app/llm_gateway/guardrails/`:

- `TopFactorsMinLength` — check `top_factors` JSONB array ≥3
- `CitationRequired` — check output có `citations[]` ≥1
- `BusinessLanguage` — regex detect jargon + retry
- `NumericPrecisionCheck` — ensure probability [0,1]
- `PIIScanVN` — Vietnamese CCCD, SĐT, MST patterns

---

## 7. Privacy Flow

| Enterprise Privacy Config | Internal LLM (Qwen) | External AI |
|---------------------------|:-------------------:|:-----------:|
| **INTERNAL_ONLY** (default Ph1) | ✅ Always | ❌ Blocked |
| **HYBRID** | ✅ Default | ✅ Opt-in per analysis |
| **EXTERNAL_ALLOWED** | ✅ Fallback | ✅ Primary choice |

User-level override: individual user có thể force INTERNAL_ONLY cho 1 analysis specific (override enterprise default).

**PII Masking pipeline (trước khi gọi External AI):**

```
Input: "Khách hàng Nguyễn Văn A (email: a@example.com) đã..."
  ↓ DetectPII (on_fail=FIX)
Output: "Khách hàng [PERSON_1] (email: [EMAIL_1]) đã..."
  ↓ Gọi External AI
  ↓ Response
  ↓ Un-masking (restore original names nếu user is owner)
Final: "Khách hàng Nguyễn Văn A đã..."
```

---

## 8. Cost & Performance Targets

| Metric | Internal Qwen 14B | External GPT-4o |
|--------|-------------------|-----------------|
| Cost / 1M input tokens | ~$0.05 (amortized GPU) | $2.50 |
| Cost / 1M output tokens | ~$0.15 | $10.00 |
| Latency p50 (simple prompt) | ~800ms | ~1200ms |
| Latency p99 | ~3000ms | ~5000ms |
| Throughput (concurrent) | 50 req/s/GPU | Rate-limited |
| Context window | 32K (Qwen 14B) | 128K |

**Cost control mechanisms:**
- Per-enterprise monthly token quota (copy từ `subscription_plans.max_llm_tokens_per_month`)
- Per-request max_tokens cap (default 2000 output)
- Prompt caching (vLLM prefix cache) cho system prompts lớn
- Response caching Redis (TTL 1h) cho identical prompts + context

---

## 9. Public Deployment Guide (step-by-step)

### Bước 1 — Setup GPU host

Ví dụ dùng Runpod hoặc bare-metal VN:

```bash
# Verify CUDA + NVIDIA driver
nvidia-smi

# Install Docker + NVIDIA Container Toolkit
curl -fsSL https://get.docker.com | sh
distribution=$(. /etc/os-release;echo $ID$VERSION_ID) \
  && curl -s -L https://nvidia.github.io/libnvidia-container/gpgkey | sudo apt-key add - \
  && curl -s -L https://nvidia.github.io/libnvidia-container/$distribution/libnvidia-container.list | sudo tee /etc/apt/sources.list.d/nvidia-container-toolkit.list
sudo apt-get update && sudo apt-get install -y nvidia-container-toolkit
sudo systemctl restart docker
```

### Bước 2 — Pull Qwen qua vLLM

```bash
# Tạo HF token tại https://huggingface.co/settings/tokens
export HF_TOKEN="hf_..."

# Run vLLM với Qwen 2.5-14B AWQ (dev: 3B, prod: 14B/32B)
docker run --gpus all -d --name kaori-vllm \
  -v ~/.cache/huggingface:/root/.cache/huggingface \
  -e HUGGING_FACE_HUB_TOKEN=$HF_TOKEN \
  -p 8000:8000 \
  vllm/vllm-openai:latest \
  --model Qwen/Qwen2.5-14B-Instruct-AWQ \
  --quantization awq_marlin \
  --max-model-len 16384 \
  --gpu-memory-utilization 0.9 \
  --enable-prefix-caching \
  --served-model-name kaori-qwen-14b

# Test
curl http://localhost:8000/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "kaori-qwen-14b",
    "messages": [{"role": "user", "content": "Xin chào"}]
  }'
```

### Bước 3 — Guardrails setup

```bash
# Trong kaori-backend-python venv
pip install "guardrails-ai>=0.6.0"
guardrails configure  # enter API key (có free tier)

# Install validators
guardrails hub install hub://guardrails/detect_pii
guardrails hub install hub://guardrails/prompt_injection_detector
guardrails hub install hub://guardrails/toxic_language
guardrails hub install hub://guardrails/valid_json

# Optional: chạy Guardrails server (Phase 2)
guardrails create --validators=hub://guardrails/detect_pii \
                  --guard-name=kaori-input-guard
guardrails start --config=./config.py --port 8001
```

### Bước 4 — Agent framework install (MAF)

```bash
pip install agent-framework  # Microsoft Agent Framework 1.0+
# Hoặc nếu muốn dùng AutoGen (maintenance mode)
# pip install "autogen-agentchat" "autogen-ext[openai]"
```

Agent example (trong `kaori-backend-python/app/llm_gateway/agents/`):

```python
# insight_agent.py
from agent_framework import AgentWorkflow, Agent
from kaori.llm_gateway.clients import vllm_client, external_client

async def generate_insight(tenant_id, analysis_run_id, privacy_mode):
    llm = vllm_client if privacy_mode == "INTERNAL_ONLY" else external_client

    planner = Agent(name="planner", llm=llm, system_prompt=PLANNER_PROMPT)
    retriever = Agent(name="retriever", llm=llm, tools=[fetch_gold_data, rag_query])
    analyzer = Agent(name="analyzer", llm=llm, tools=[run_analysis])
    explainer = Agent(name="explainer", llm=llm, system_prompt=VIETNAMESE_EXPLAIN_PROMPT)
    critic = Agent(name="critic", llm=llm, system_prompt=CRITIC_PROMPT)

    workflow = AgentWorkflow(
        agents=[planner, retriever, analyzer, explainer, critic],
        flow="planner -> retriever -> analyzer -> explainer -> critic",
    )
    return await workflow.run(
        input={"tenant_id": tenant_id, "analysis_run_id": analysis_run_id}
    )
```

### Bước 5 — Wire Guardrails vào LLM calls

```python
# kaori-backend-python/app/llm_gateway/client.py
from guardrails import Guard
from openai import AsyncOpenAI

vllm_client = AsyncOpenAI(base_url="http://vllm:8000/v1", api_key="not-used")

async def call_llm_with_guards(messages, schema, tenant_config):
    # Input guards
    masked_messages = kaori_input_guard.validate(messages)

    # Route based on privacy
    client = vllm_client if tenant_config.privacy == "INTERNAL_ONLY" else external_client

    # Call with schema enforcement
    response = await client.chat.completions.create(
        model=tenant_config.model_code,
        messages=masked_messages,
        response_format={"type": "json_schema", "json_schema": schema}
    )

    # Output guards
    validated = kaori_output_guard.parse(response.choices[0].message.content)
    return validated
```

### Bước 6 — Observability

- **Prometheus metrics:** vLLM exposes `/metrics` endpoint — scrape vào Grafana
- **Token tracking:** log mọi inference vào `authz.llm_inference_logs` (xem entity file)
- **Guardrail violations:** log vào `authz.guardrail_violations` + alert khi spike

---

## 10. Roadmap rollout

| Phase | Milestone |
|-------|-----------|
| Phase 1 MVP | Qwen 2.5-7B dev + Guardrails basic (PII/toxic/JSON) + single-agent pattern |
| Phase 2 | Qwen 2.5-14B prod + multi-agent MAF + advanced guards + external AI opt-in flow |
| Phase 3 | Qwen 32B/72B tensor-parallel + fine-tune với domain data + custom Guardrails hub contributions |

---

## 11. Reference

- **vLLM:** [vllm-project/vllm](https://github.com/vllm-project/vllm) — Apache 2.0
- **Qwen:** [QwenLM/Qwen](https://github.com/QwenLM) — Apache 2.0, Alibaba Cloud
- **Microsoft Agent Framework:** [microsoft/agent-framework](https://github.com/microsoft/agent-framework) — MIT
- **AutoGen (maintenance):** [microsoft/autogen](https://github.com/microsoft/autogen) — MIT
- **Guardrails:** [guardrails-ai/guardrails](https://github.com/guardrails-ai/guardrails) — Apache 2.0
- **MCP protocol:** [modelcontextprotocol.io](https://modelcontextprotocol.io) — Anthropic
- **Domain Entity:** [17_LLM_Infrastructure.md](./Domain%20Entity/17_LLM_Infrastructure.md) — schemas
- **Feature Tree sections:** 1.8 (LLM Provider Mgmt) · 5.5 (Internal LLM) · 5.6 (External AI)

---

*Tạo bởi Business Analyst Team · 2026-04-19 · v1.0*
