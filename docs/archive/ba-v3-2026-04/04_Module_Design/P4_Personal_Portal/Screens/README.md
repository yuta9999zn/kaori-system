---
sidebar_position: 0
title: P4 · Screens & Sub-features — Overview
description: Hierarchical breakdown Module → Screen → Sub-feature cho P4 Personal Portal
---

# 👤 P4 · Screens & Sub-features

Chi tiết cấp 3 cho Personal Portal: **Module** (nghiệp vụ) → **Screen** (route UI) → **Sub-feature** (leaf action).

Cùng format như [P1_Screens](../../P1_Platform_Manager/Screens/README.md), [P2_Screens](../../P2_Enterprise_Portal/Screens/README.md), [P3_Screens](../../P3_Studio/Screens/README.md): FULL spec (10 trường) cho leaf trọng yếu · COMPACT spec (5 trường) cho leaf phụ.

**Đối chiếu với:**
- Module-level design: [../Module_Design.md](../Module_Design.md)
- Leaf + router source: [../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md](../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md)

## 📂 Danh sách file

| Module | File | Leaves |
|---|---|---:|
| 4.0 | [Authentication](./4.0_Authentication.md) | 11 |
| 4.1 | [Personal Dashboard](./4.1_Personal_Dashboard.md) | 6 |
| 4.2 | [Data Upload](./4.2_Data_Upload.md) | 6 |
| 4.3 | [Data Library](./4.3_Data_Library.md) | 4 |
| 4.4 | [Personal Data Pipeline](./4.4_Personal_Pipeline.md) | 3 |
| 4.5 | [Goals & Plans Hierarchy](./4.5_Goals_Plans.md) | 8 |
| 4.6 | [Goal Detail & Tracking](./4.6_Goal_Detail.md) | 5 |
| 4.7 | [Performance Tracking](./4.7_Performance_Tracking.md) | 6 |
| 4.8 | [AI Suggestions](./4.8_AI_Suggestions.md) | 5 |
| 4.9 | [Personal Customization](./4.9_Personal_Customization.md) | 4 |
| **Tổng** | | **58** |

## 🏷 User flow tags (P4-specific)

- `Daily Check-in` — login + streak + quick-log + AI suggestions.
- `Onboarding` — self-signup + welcome tour + first goal.
- `Goal Setting` — create goal/plan/strategy hierarchy.
- `Performance Tracking` — daily quick-log + chart review.
- `Insight Discovery` — browse AI suggestions + accept actions.
- `Data Management` — upload + library + pipeline.
- `Account Management` — customization + delete account (GDPR).
- `Identity Recovery` — password reset + MFA recovery.

## 📱 Mobile-first principle

P4 thiết kế mobile-first vì B2C user. Touch targets ≥ 44px; offline-tolerant cho quick-log; PWA support khuyến khích cài app.
