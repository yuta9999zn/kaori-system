---
sidebar_position: 0
title: 04 · Module Design — Overview
description: Product Architect + UX Designer + Tech Lead design doc cho mọi portal. Per-portal subfolder với Module_Design.md + Screens/Surfaces.
---

# 🏗 04 · Module Design

Design doc cấp module cho cả 6 portal/segment của Kaori AI. Mỗi folder portal self-contained với:
- **`Module_Design.md`** — 7-section design per module (Functional / Flow / UX / Security / Data / Backend / Metrics).
- **`Screens/`** (hoặc `Surfaces/` cho Shared) — per-module screen-level breakdown với FULL/COMPACT spec cho mọi sub-feature.

Ready cho Figma design, API implementation, và engineering task breakdown.

## 📁 Folder structure

```
04_Module_Design/
├── README.md              ← bạn đang ở đây
├── _category_.json
│
├── P1_Platform_Manager/              (P1 — Kaori ops admin)
│   ├── Module_Design.md              (7-section cho 9 module)
│   └── Screens/                      (9 file screen-level)
│
├── P2_Enterprise_Portal/             (P2 — Data Intelligence core, largest)
│   ├── Module_Design.md              (7-section cho 24 module)
│   └── Screens/                      (24 file screen-level)
│
├── P3_Studio/                        (P3 — Kaori Staff + Enterprise Analyst)
│   ├── Module_Design.md              (7-section cho 9 module)
│   └── Screens/                      (9 file screen-level)
│
├── P4_Personal_Portal/               (P4 — B2C, self-signup, mobile-first)
│   ├── Module_Design.md              (7-section cho 10 module)
│   └── Screens/                      (10 file screen-level)
│
└── Shared_Infra/                     (§5 Shared + §6 Payment cross-portal)
    ├── Module_Design.md              (7-section cho 15 module)
    └── Surfaces/                     (15 file surface-level — UI/API/Worker)
```

## 📄 Các deliverable chính

| Portal / Segment | Module-level | Screens/Surfaces | Modules | Screens | Sub-features |
|---|---|---|---:|---:|---:|
| **P1 Platform Manager** | [Module_Design](./P1_Platform_Manager/Module_Design.md) | [Screens](./P1_Platform_Manager/Screens/) | 9 | 34 | 84 |
| **P2 Enterprise Portal** | [Module_Design](./P2_Enterprise_Portal/Module_Design.md) | [Screens](./P2_Enterprise_Portal/Screens/) | 24 | 96 | 471 |
| **P3 Studio** | [Module_Design](./P3_Studio/Module_Design.md) | [Screens](./P3_Studio/Screens/) | 9 | 20 | 63 |
| **P4 Personal Portal** | [Module_Design](./P4_Personal_Portal/Module_Design.md) | [Screens](./P4_Personal_Portal/Screens/) | 10 | 17 | 59 |
| **Shared Infra + Payment** | [Module_Design](./Shared_Infra/Module_Design.md) | [Surfaces](./Shared_Infra/Surfaces/) | 15 | 49 | 205 |
| **TỔNG** | | | **67** | **216** | **882** |

## 🎯 Dùng khi nào?

### Module-level (Module_Design.md)
- **PM** lên roadmap sprint → section "Functional Breakdown" (sub-modules).
- **Architect** thiết kế backend → section "Data Model" + "Backend Behavior".
- **SRE / DevOps** setup monitoring → section "Metrics & Observability".

### Screen/Surface-level (Screens/*.md)
- **Product Designer** dựng Figma frame per screen → Layout blocks + States.
- **Frontend Dev** code component cho 1 route → Sub-feature FULL spec (UI/API/States/Edge).
- **QA** viết test case → Edge cases + States matrix.
- **Dev Lead** break engineering ticket → tách 1 sub-feature = 1 ticket.
- **Backend dev** cho Shared Infra → API endpoint catalog + background workers.

## 🎨 Design principles (áp dụng cho mọi portal)

1. **Admin-first UX (P1/P3)** — dense, table-heavy, fast filtering.
2. **User-first UX (P2/P4)** — goal-oriented flows, mobile responsive.
3. **Zero ambiguity** — mọi row show status + last updated.
4. **Action-oriented** — mọi screen allow action, không chỉ display.
5. **Safe operations** — destructive action → confirm + impact summary.
6. **Consistency** — shared component kit cross-portal.
7. **Tenant isolation** — mọi query scope enterprise_id; Analyst single-enterprise; User single-account.
8. **Observability-first (Shared)** — Prometheus + Grafana + OpenTelemetry mandatory.

## 🧭 Cross-portal conventions

- **Depth tiering:** FULL (10-field spec) cho leaf trọng yếu · COMPACT (5-field) cho leaf phụ.
- **Hybrid screen grouping:** Route-based (mỗi screen = 1 route base) + user flow annotation (Daily / Incident / Compliance / etc.).
- **Color coding trong xlsx:** P1 xanh đậm · P2 xanh lá · P3 tím · P4 cam · Shared xám đen.
- **Cross-references:** Cross-link rõ giữa portals (e.g., P2 §2.5 Medallion → Shared §5.7 Engine).

## ✅ Status

Tất cả 5 portal/segment đã hoàn thành module-level + screen/surface-level design. Ready cho Figma + engineering breakdown.
