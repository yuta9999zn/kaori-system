---
sidebar_position: 0
title: Shared Infra + Payment — Overview
description: Cross-portal services — Billing Engine, Tenant Isolation, Audit, LLM Stack, Medallion Engine, Chart Renderer, MCP Server, Payment
---

# 🔧 Shared Infra + Payment

Cross-portal infrastructure services — backend systems consumed by P1/P2/P3/P4. Plus Payment & Subscription (§6) cross-portal flows.

## 📄 Tài liệu

| File | Mô tả |
|---|---|
| **[Module_Design.md](./Module_Design.md)** | Module-level design 7-section cho 15 module (§5.1-5.10 + §6.1-6.3) |
| **[Surfaces/](./Surfaces/README.md)** | Surface breakdown — 49 surfaces (UI/API/Worker), 205 sub-features |

## 🗺 15 Modules

### §5 Shared / System (12 modules)

| # | Module | Type |
|---|---|---|
| 5.1 | Unique Billing Engine | Backend |
| 5.2 | Multi-tenant Isolation | Backend middleware |
| 5.3 | Explainability Layer | Backend + inline UI |
| 5.4 | Audit Log | Backend + Query UI |
| 5.5 | Internal LLM (Qwen + vLLM) | Service + Console |
| 5.6 | External AI Gateway | Service + Console |
| 5.6a | Guardrails Validation | Service + Console |
| 5.6b | Agent Framework (Phase 2) | Service + Console |
| 5.7 | Medallion Engine | Backend storage |
| 5.8 | Chart Rendering Engine | Backend |
| 5.9 | ROI Hybrid Billing (Phase 2) | Backend |
| 5.10 | Kaori MCP Server | Service + External clients |

### §6 Payment & Subscription (3 modules)

| # | Module | Type |
|---|---|---|
| 6.1 | Payment Methods | Cross-portal UI |
| 6.2 | Invoice & Billing | Cross-portal UI + VN e-invoice |
| 6.3 | Subscription Lifecycle | Cross-portal UI + provider |

## 🎯 Format note

Vì nhiều module backend-only, "Screen" được generalize thành **"Surface"** có thể là Admin Console, API endpoint, Background worker, Inline widget, hoặc Cross-portal UI. Xem [Surfaces/README.md](./Surfaces/README.md) cho chi tiết.
