---
sidebar_position: 0
title: Shared · Screens & API Catalog — Overview
description: Hierarchical breakdown Module → Screen/API → Sub-feature cho Shared Infrastructure + Payment
---

# 🔧 Shared · Screens & API Catalog

Chi tiết cấp 3 cho Shared Infrastructure + Payment. **Format hybrid** — vì nhiều module là backend-only (no UI riêng), section "Screen" được generalize thành **"Surface"** có thể là:
- **Admin Console** (UI trong P1)
- **API endpoint catalog** (REST/internal)
- **Background worker** (cron + Kafka consumer)
- **Inline widget** (embedded in P2/P3/P4 portals)
- **Cross-portal UI** (Payment flows)

**Đối chiếu với:**
- Module-level design: [../Module_Design.md](../Module_Design.md)
- Leaf + router source: [../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md](../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md)

## 📂 Danh sách file

### §5 Shared / System

| Module | File | Type | Leaves |
|---|---|---|---:|
| 5.1 | [Unique Billing Engine](./5.1_Unique_Billing_Engine.md) | Backend | 6 |
| 5.2 | [Multi-tenant Isolation](./5.2_Multi_tenant_Isolation.md) | Backend | 5 |
| 5.3 | [Explainability Layer](./5.3_Explainability.md) | Backend + inline UI | 5 |
| 5.4 | [Audit Log](./5.4_Audit_Log.md) | Backend + Query UI | 5 |
| 5.5 | [Internal LLM (Qwen + vLLM)](./5.5_Internal_LLM.md) | Service + Console | 28 |
| 5.6 | [External AI Gateway](./5.6_External_AI_Gateway.md) | Service + Console | 17 |
| 5.6a | [Guardrails Validation](./5.6a_Guardrails.md) | Service + Console | 21 |
| 5.6b | [Agent Framework](./5.6b_Agents.md) | Service + Console | 22 |
| 5.7 | [Medallion Engine](./5.7_Medallion_Engine.md) | Backend | 6 |
| 5.8 | [Chart Rendering Engine](./5.8_Chart_Renderer.md) | Backend | 5 |
| 5.9 | [ROI Hybrid Billing](./5.9_ROI_Billing.md) | Backend | 5 |
| 5.10 | [Kaori MCP Server](./5.10_MCP_Server.md) | Service + External clients | 45 |

### §6 Payment & Subscription

| Module | File | Type | Leaves |
|---|---|---|---:|
| 6.1 | [Payment Methods](./6.1_Payment_Methods.md) | Cross-portal UI | 6 |
| 6.2 | [Invoice & Billing](./6.2_Invoice_Billing.md) | Cross-portal UI | 6 |
| 6.3 | [Subscription Lifecycle](./6.3_Subscription_Lifecycle.md) | Cross-portal UI | 6 |

**Tổng: 15 modules · ~188 leaves**

## 📐 Format quy ước (Shared-specific)

Mỗi sub-feature giữ format FULL/COMPACT như P1-P4. Surface header thay vì "Screen N" sẽ là:

```markdown
### Surface N · [Tên] — `<route or "API endpoint" or "Background worker">`
**Type:** Admin Console / API endpoint / Background worker / Inline widget / Cross-portal UI
**Purpose:** ...
**Consumed by:** P1/P2/P3/P4 (which portals call/use this)
```

## 🏷 User flow tags (Shared-specific)

- `Cross-portal Service` — service được nhiều portal call.
- `Backend Aggregation` — cron/scheduled jobs.
- `Compliance Audit` — SOC 2 / GDPR.
- `LLM Operations` — model deploy, monitor, fine-tune.
- `Integration Setup` — payment provider, MCP client.
- `Realtime Stream` — Kafka events, WebSocket.
