---
sidebar_position: 0
title: P3 · Screens & Sub-features — Overview
description: Hierarchical breakdown Module → Screen → Sub-feature cho P3 Studio
---

# 🎓 P3 · Screens & Sub-features

Chi tiết cấp 3 cho Studio: **Module** (nghiệp vụ) → **Screen** (route UI) → **Sub-feature** (leaf action).

Cùng format như [P1_Screens](../../P1_Platform_Manager/Screens/README.md) và [P2_Screens](../../P2_Enterprise_Portal/Screens/README.md): FULL spec (10 trường) cho leaf trọng yếu · COMPACT spec (5 trường) cho leaf phụ.

**Đối chiếu với:**
- Module-level design: [../Module_Design.md](../Module_Design.md)
- Leaf + router source: [../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md](../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md)

## 📂 Danh sách file

| Module | File | Leaves |
|---|---|---:|
| 3.0 | [Authentication](./3.0_Authentication.md) | 9 |
| 3.1 | [Studio Home](./3.1_Studio_Home.md) | 6 |
| 3.2 | [Project List](./3.2_Project_List.md) | 6 |
| 3.3 | [Project Detail](./3.3_Project_Detail.md) | 8 |
| 3.4 | [Model Registry & Version](./3.4_Model_Registry.md) | 8 |
| 3.5 | [Training Log](./3.5_Training_Log.md) | 5 |
| 3.6 | [Report Composer & Delivery](./3.6_Report_Composer.md) | 9 |
| 3.7 | [Custom LLM Prompt Tuning](./3.7_Prompt_Tuning.md) | 5 |
| 3.8 | [Studio Settings](./3.8_Studio_Settings.md) | 6 |
| **Tổng** | | **62** |

## 🏷 User flow tags (P3-specific)

- `Daily Studio Ops` — routine project work, model train, report compose.
- `Project Setup` — create project + assign members.
- `Model Lifecycle` — train → register → promote → rollback.
- `Report Delivery` — compose + fan-out send.
- `Prompt Engineering` — tune + test + share + A/B.
- `Studio Admin` — invite member, change type/scope.
- `Identity Recovery` — password/MFA reset.
- `Cross-portal Sync` — model deployed → P2 Analysis; report sent → P2 Reports inbox.
