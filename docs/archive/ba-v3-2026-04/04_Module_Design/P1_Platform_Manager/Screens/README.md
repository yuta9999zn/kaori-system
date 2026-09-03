---
sidebar_position: 0
title: P1 · Screens & Sub-features — Overview
description: Hierarchical breakdown Module → Screen → Sub-feature cho P1 Platform Manager
---

# 🖥 P1 · Screens & Sub-features

Chi tiết cấp 3 cho Platform Manager: từ **Module** (nghiệp vụ) → **Screen** (route UI) → **Sub-feature** (leaf action có thể implement).

**Đối chiếu với:**
- Module-level design (7 khía cạnh): [../Module_Design.md](../Module_Design.md)
- Leaf + router source: [../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md](../../../01_Product_Design/Feature_Tree_Kaori_AI_with_Routes.md)
- Entity schema: [../../../Domain%20Entity/](../../../Domain%20Entity/)

## 📂 Danh sách file

| Module | File | Leaves | Screens |
|---|---|---:|---:|
| 1.0 | [Authentication](./1.0_Authentication.md) | 10 | 4 |
| 1.1 | [Workspace Management](./1.1_Workspace_Management.md) | 7 | 4 |
| 1.2 | [Private Key Management](./1.2_Private_Key_Management.md) | 5 | 3 |
| 1.3 | [Platform Admin Management](./1.3_Platform_Admin_Management.md) | 6 | 4 |
| 1.4 | [Billing Monitor](./1.4_Billing_Monitor.md) | 7 | 4 |
| 1.5 | [Pilot Conversion Tracking](./1.5_Pilot_Conversion_Tracking.md) | 7 | 3 |
| 1.6 | [Platform Health Dashboard](./1.6_Platform_Health_Dashboard.md) | 5 | 2 |
| 1.7 | [Subscription Plans Config](./1.7_Subscription_Plans_Config.md) | 5 | 3 |
| 1.8 | [LLM & AI Provider Management](./1.8_LLM_AI_Provider_Management.md) | 30 | 7 |
| — | **Tổng** | **82** | **34** |

## 📐 Quy ước format

### Screen header

```markdown
### Screen N · [Tên Screen] — `/route`
**Purpose:** Mô tả 1 câu screen làm gì.
**Part of user flow:** Onboarding · Incident response · ...
**Layout type:** List / Detail / Wizard / Dashboard / Modal
**Primary role:** ADMIN / SUPER_ADMIN / SUPPORT
```

### Sub-feature (FULL spec — leaf trọng yếu)

```markdown
##### 🔹 [FULL] Tên sub-feature — `route`
- **Goal:** Giá trị nghiệp vụ.
- **Trigger:** User click? auto-load? webhook?
- **Input:** User input + data request.
- **Output:** UI change + side effect.
- **UI component:** DataTable / Modal / FilterBar / ...
- **Validation:** Client + server rules.
- **API:** `METHOD /api/v1/...`
- **Role:** Role + MFA requirement.
- **States:** loading · empty · error · success · edge.
- **Edge cases:** Tricky scenarios.
- **Dependencies:** Upstream/downstream.
```

### Sub-feature (COMPACT spec — leaf phụ)

```markdown
##### 🔹 [COMPACT] Tên sub-feature — `route`
- **Goal / UI / API / Role / Notes** — 1-2 dòng mỗi trường.
```

### Depth classification

| Loại | Ví dụ | Depth |
|---|---|---|
| Primary CRUD, state transition, destructive action | Tạo workspace, Deactivate admin, Publish plan | **FULL** |
| Gateway action (MFA, payment, reset) | Login, Reset password, Verify MFA | **FULL** |
| Display-oriented action | List, Filter, Search, Sort, Export, Pagination | **COMPACT** |
| Policy/infra action | Rate limit, IP whitelist, Session lookup | **COMPACT** |

## 🏷 User flow annotation

Mỗi screen gắn tag user flow để trace journey:
- `Daily Operations` — routine admin task.
- `Onboarding` — cấp workspace + key cho khách mới.
- `Incident Response` — khi có alert/outage.
- `Compliance Review` — audit/SOC2 prep.
- `Sales Ops` — pilot pipeline.
- `Financial Close` — monthly billing/invoice.
- `LLM Operations` — provider/model/cost management.
- `Identity Recovery` — password/MFA reset.
