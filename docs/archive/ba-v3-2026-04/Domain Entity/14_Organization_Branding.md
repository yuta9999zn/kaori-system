---
sidebar_position: 14
title: Organization Branding
description: organization_branding 1:1, branding_asset_versions
tags: ['branding', 'theming', 'white-label']
---

# 14 — Organization Branding

**Schema:** `platform` (cùng schema với Workspace — reference lightweight)
**Owner:** Java backend
**Phase:** Phase 1 (basic), Phase 2 (custom subdomain, full white-label)

Entities cho Organization Branding & Customization (EP-F00 Feature Tree Section 2.1).

**Note:** `organization_branding` 1:1 chính đã định nghĩa ở [02_Platform_Workspace.md](./02_Platform_Workspace.md) §4. File này mô tả thêm entities phụ trợ cho branding advanced.

---

## Entity list

| # | Entity | Type | Mutability | Phase |
|---|--------|------|-----------|-------|
| 1 | `organization_branding` | 1:1 (AP-5) | Mutable | 1 |
| 2 | `branding_asset_versions` | event log | Append-only | 2 |

---

### 1. organization_branding (recap)

Xem [02_Platform_Workspace.md](./02_Platform_Workspace.md) §4.

**Key points:**
- Primary Key = `enterprise_id` (AP-5)
- Hex colors CHECK format
- Custom subdomain Phase 2
- PDF/email header branding

### 2. branding_asset_versions — Phase 2

**Purpose:** Version hóa logo/assets khi enterprise upload nhiều lần.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| asset_type | VARCHAR(30) | LOGO / FAVICON / EMAIL_HEADER / PDF_COVER (AP-8) |
| storage_url | VARCHAR(500) | — |
| checksum_sha256 | CHAR(64) | **AP-6** |
| file_size_bytes | INTEGER | — |
| mime_type | VARCHAR(100) | image/png, image/svg+xml |
| dimensions_px | VARCHAR(20) | "256x256" |
| uploaded_by | UUID FK | — |
| is_current | BOOLEAN | 1 current per asset_type per enterprise |
| uploaded_at | TIMESTAMPTZ | — |

**Unique:** `(enterprise_id, asset_type) WHERE is_current = true` — partial unique.

---

## Validation Rules áp dụng

- Logo: ≤ 2MB, formats PNG/SVG/JPG
- Hex color: `^#[0-9A-Fa-f]{6}$` CHECK
- Subdomain (Phase 2): ^[a-z0-9-]+$, 3-63 chars, không bắt đầu/kết thúc bằng hyphen, không có reserved words

## Branding auto-apply

Branding CSS variables được frontend fetch từ API `/v1/organization/branding` khi load app, inject vào:
- Tailwind CSS variables (`--primary`, `--secondary`, `--accent`)
- Email template rendering
- PDF report header

Cache: client-side 5 phút + ETag để invalidate nhanh khi admin đổi.

## Notes

- **#11 Phantom Files** — Logo/asset binary ở object storage + checksum (AP-6).
- **#8 Metadata Tribbles fix** — Không tạo bảng `logo_assets`, `favicon_assets` riêng biệt — 1 bảng `branding_asset_versions` với `asset_type` column (AP-8 lookup).
- **#23 Diplomatic Immunity** — Branding versioning để rollback được khi đổi nhầm logo.
