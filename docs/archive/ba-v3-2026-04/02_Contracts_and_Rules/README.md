---
sidebar_position: 0
title: 02 · Contracts & Rules — Overview
description: Standards, contracts và infrastructure guide áp dụng cross-team
---

# 📐 02 · Contracts & Rules

Các chuẩn bắt buộc áp dụng cho toàn bộ Kaori AI — validation rules, message/API contracts, LLM stack, và setup guide local.

## 📄 File trong folder này

| File | Mô tả | Version |
|---|---|---|
| **[Validation_Rules_Kaori_AI_v1.0.docx](./Validation_Rules_Kaori_AI_v1.0.docx)** | 35 business rules + 25 SQL Antipatterns (Bill Karwin) + Kise AP numbering (AP-1 → AP-17) | v1.0 |
| **[Message_Definition_Kaori_AI_v1.0.docx](./Message_Definition_Kaori_AI_v1.0.docx)** | 14 Kafka topic catalog + REST API format + 13 error code standards | v1.0 |
| **[LLM_Architecture.md](./LLM_Architecture.md)** | Qwen + vLLM + Microsoft Agent Framework + Guardrails stack + production deployment guide | v1.0 |
| **[LOCAL_SETUP.md](./LOCAL_SETUP.md)** ⭐ | Single-tenant local deployment cho Intel i9 + 16GB (dùng Ollama + Qwen 3B) — current dev target | v1.0 |

## 🎯 Dùng khi nào?

- **Dev** trước khi code → đọc Validation Rules + Message Definition tương ứng domain.
- **Architect** thiết kế feature mới → kiểm tra không vi phạm SQL Antipatterns + Kise AP.
- **DevOps** dựng môi trường → LOCAL_SETUP.md cho dev, LLM_Architecture.md cho prod.
- **Compliance / Audit** review → Validation Rules (SQL Antipatterns section) + audit policy.

## 🔗 Liên quan

- Feature spec → **[01 · Product Design](../01_Product_Design/README.md)**
- Entity schema chi tiết → **[03 · Domain Entity](../Domain%20Entity/00_Overview.md)**
- Module UX → **[04 · Module Design](../04_Module_Design/README.md)**
