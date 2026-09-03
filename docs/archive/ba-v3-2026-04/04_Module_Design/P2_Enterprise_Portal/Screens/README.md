---
sidebar_position: 0
title: P2 · Screens & Sub-features — Overview
description: Hierarchical breakdown Module → Screen → Sub-feature cho P2 Enterprise Portal
---

# 🏢 P2 · Screens & Sub-features

Chi tiết cấp 3 cho Enterprise Portal: từ **Module** (nghiệp vụ) → **Screen** (route UI) → **Sub-feature** (leaf action có thể implement).

Cùng format như [P1_Screens/](../../P1_Platform_Manager/Screens/README.md): Full spec (10 trường) cho leaf trọng yếu · Compact spec (5 trường) cho leaf phụ · Hybrid screen grouping (route-based + user flow annotation).

**Đối chiếu với:**
- Module-level design: [../Module_Design.md](../Module_Design.md)
- Leaf + router source: [../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md](../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md)
- Entity schema: [../../../Domain%20Entity/](../../../Domain%20Entity/)

## 📂 Danh sách file (theo phase implementation)

### Phase 1 MVP (core Data Intelligence flow)

| Module | File | Leaves | Trạng thái |
|---|---|---:|---|
| 2.0 | [Authentication](./2.0_Authentication.md) | 11 | ✅ Complete |
| 2.0a | [Authorization (RBAC+ABAC+Hybrid)](./2.0a_Authorization.md) | 56 | ✅ Complete |
| 2.1 | [Organization Branding](./2.1_Organization_Branding.md) | 8 | ✅ Complete |
| 2.2 | [Onboarding + Pilot Flow](./2.2_Onboarding_Pilot_Flow.md) | 12 | ✅ Complete |
| 2.3 | [Enterprise Dashboard](./2.3_Enterprise_Dashboard.md) | 10 | ✅ Complete |
| 2.4 | [User & Role Management](./2.4_User_Role_Management.md) | 8 | ✅ Complete |
| 2.5 | [Data Medallion (Bronze/Silver/Gold)](./2.5_Medallion_Data_Architecture.md) | 27 | ✅ Complete |
| 2.6 | [Data Pipeline Wizard (5 bước)](./2.6_Pipeline_Wizard.md) | 45 | ✅ Complete |
| 2.7 | [Auto Database Design](./2.7_Auto_Database_Design.md) | 12 | ✅ Complete |
| 2.13 | [Reports Management](./2.13_Reports_Management.md) | 30 | ✅ Complete |
| 2.15 | [AI Decision Log](./2.15_AI_Decision_Log.md) | 7 | ✅ Complete |
| 2.16 | [Decision Detail & Override](./2.16_Decision_Detail_Override.md) | 6 | ✅ Complete |
| 2.18 | [Alert Rules](./2.18_Alert_Rules.md) | 6 | ✅ Complete |
| 2.19 | [Subscription & Quota](./2.19_Subscription_Quota.md) | 8 | ✅ Complete |

### Phase 1-2 Analysis & Intelligence

| Module | File | Leaves | Trạng thái |
|---|---|---:|---|
| 2.8 | [Multi-tier Analysis](./2.8_Multi_tier_Analysis.md) | 29 | ✅ Complete |
| 2.9 | [Analysis Frameworks](./2.9_Analysis_Frameworks.md) | 25 | ✅ Complete |
| 2.10 | [Insights Engine](./2.10_Insights_Engine.md) | 16 | ✅ Complete |
| 2.11 | [Risk Management](./2.11_Risk_Management.md) | 10 | ✅ Complete |
| 2.12 | [Strategy Builder](./2.12_Strategy_Builder.md) | 10 | ✅ Complete |
| 2.14 | [Chart & Visualization Library](./2.14_Chart_Visualization_Library.md) | ~100 | ✅ Complete |

### Phase 2 Advanced

| Module | File | Leaves | Trạng thái |
|---|---|---:|---|
| 2.17 | [Workflow Builder](./2.17_Workflow_Builder.md) | 8 | ✅ Complete |
| 2.20 | [ROI Billing Report](./2.20_ROI_Billing_Report.md) | 4 | ✅ Complete |
| 2.21 | [Data Knowledge Graph](./2.21_Knowledge_Graph.md) | 45 | ✅ Complete |
| 2.22 | [Blast Radius / Impact Analysis](./2.22_Blast_Radius.md) | 25 | ✅ Complete |

**Tổng: 24 modules · ~579 leaves**

## 📐 Format quy ước

Giống hệt P1_Screens (xem [P1_Screens/README.md](../../P1_Platform_Manager/Screens/README.md)):
- Screen header với route, layout, primary role, user flow annotation.
- Sub-feature FULL 10 trường, COMPACT 5 trường.

## 🏷 User flow tags (P2-specific)

- `Onboarding` — setup workspace + first user.
- `Daily Data Ops` — routine pipeline, dashboard.
- `Analysis Cycle` — weekly/monthly analysis review.
- `Insight Generation` — data → insight → action.
- `Strategic Planning` — OKR/OGSM setup, review.
- `Incident Response` — alert, risk escalation, blast radius.
- `Compliance Review` — audit, access, privacy.
- `Financial Close` — billing, quota, report.
- `Knowledge Governance` — data catalog, lineage, blast.
- `AI Operations` — model override, prompt tuning.
