---
sidebar_position: 0
title: 01 · Product Design — Overview
description: Artifact định hướng sản phẩm cho Kaori AI Platform
---

# 🎯 01 · Product Design

Artifact mô tả "Kaori AI làm gì" và "Kaori AI trông như thế nào" — từ cây tính năng đầy đủ đến thiết kế module chi tiết.

## 📄 File trong folder này

| File | Mô tả | Version |
|---|---|---|
| **[Feature_Tree_Kaori_AI.md](./Feature_Tree_Kaori_AI.md)** | Cây tính năng gốc (~986 leaf actions) với progress tracker `[0%]` — source of truth | v2.4 |
| **[Feature_Tree_Kaori_AI_with_Routes.md](./Feature_Tree_Kaori_AI_with_Routes.md)** | Feature Tree kèm router (Hybrid `/p{n}/<area>/<slug>`) + definition ngắn cho mỗi feature | v2.5 |
| **[Feature_Tree_Kaori_AI_with_Routes.xlsx](./Feature_Tree_Kaori_AI_with_Routes.xlsx)** | Bản Excel 3 sheet: Features flat (986 rows), Groups Summary (67 groups), Portal Overview — dùng cho tracking & assignment | v2.5 |
| **[FDD_Kaori_AI_v1.0.docx](./FDD_Kaori_AI_v1.0.docx)** | Functional Design Document — 61 pages, 50 features chi tiết cho Phase 1 MVP | v1.0 |

## 🎯 Dùng khi nào?

- **Product Manager / BA** sắp xếp roadmap → đọc Feature Tree (with Routes).
- **Frontend dev** build route map → mở `.xlsx` filter theo Portal.
- **Backend dev** confirm feature spec → đọc FDD.
- **Sales / CS** training → đọc FDD section tương ứng.

## 🔗 Liên quan

- Module design chi tiết (P1 — Platform Manager, …) nằm ở **[04 · Module Design](../04_Module_Design/README.md)**.
- Schema entities nằm ở **[03 · Domain Entity](../Domain%20Entity/00_Overview.md)**.
- Business rules nằm ở **[02 · Contracts & Rules](../02_Contracts_and_Rules/README.md)**.
