# Kaori AI — Bộ tài liệu BA (mirror)

> **MIRROR — KHÔNG SỬA file ở đây.** Source-of-truth: `D:\Tài liệu dự án\`.
> Mirror snapshot 2026-05-20 — sync khi BA folder có rev mới hoặc PROJECT_STATUS rev kế.
> `files*.zip` ở source folder KHÔNG mirror (có secret `.env` bên trong).

---

# Kaori AI — Bộ tài liệu BA (Business Analyst Documentation)

Bộ tài liệu được tổ chức theo 3 cấp yêu cầu chuẩn BA, đóng gói trong 3 folder:

```
Kaori_BA_Documentation/
├── 01_Business_Requirement/          ← Folder 1 (sẽ update theo feedback)
│   ├── 1.1_MRD_Market_Requirements_Document.md
│   ├── 1.2_BRD_Business_Requirements_Document.md   (kèm Epics)
│   ├── 1.3_Product_Vision.md                        (kèm Features)
│   └── 1.4_Business_Case_and_Scope.md               (kèm Scope Document)
│
├── 02_Stakeholder_Requirement/       ← Folder 2 (sẽ update theo feedback)
│   ├── 2.1_URD_User_Requirements_Document.md        (kèm User Stories)
│   ├── 2.2_FRD_Functional_Requirements_Document.md  (kèm Backlog 4 phase + GAP)
│   └── 2.3_PRD_Product_Requirements_Document.md
│
├── 03_Solution_Requirement/          ← Folder 3 (đang viết)
│   ├── 3.1_SRS_Software_Requirements_Specification.md  ✅ rev 1.1 (Use Cases AS-IS + PARTIAL + TO-BE, Medallion 3 lớp, §9+§10 Phase 2.7 mới)
│   ├── 3.2_NFRS_Non_Functional_Requirements.md         ✅ (Performance/Security/Privacy/AI Quality + AC)
│   ├── 3.3_Wireframes_and_Screen_Spec.md               🔗 POINTER 2026-05-20 → `D:\Kaori System\docs\specs\UI_SCREENS_INVENTORY.md` (70 screens)
│   ├── 3.4_API_Contract.md                             🔗 POINTER 2026-05-20 → `D:\Kaori System\docs\API_CATALOG_V4.md` (169 endpoint) + `docs/api-specs/*.openapi.json`
│   ├── 3.5_Data_Dictionary_and_Event_Schema.md         🔗 POINTER 2026-05-20 → `D:\Kaori System\docs\specs\MEDALLION_CONTRACT.md` + 99 mig SQL
│   └── 3.6_UAT_Test_Cases_and_Acceptance_Criteria.md   🔗 POINTER 2026-05-20 → `D:\Kaori System\docs\uat\`
│
├── 04_Governance/                    ← Folder 4
│   ├── 4.1_RACI_and_Delivery_Governance.md             ✅
│   └── 4.2_Change_Request_Register.md                  ✅ rev 1.1 (CR-0001/02/03 → PARTIAL; CR-0006 đồng bộ baseline IMPLEMENTED; CR-0007 secret rotation PENDING)
│
├── PROJECT_STATUS_2026-05-20.md         ⭐ rev 1 (sáng — BA sync, lệch BA/GitHub/code)
├── PROJECT_STATUS_2026-05-20-rev2.md    ⭐ rev 2 (EOD — Excel v4.2, đóng CR-0004/0005)
├── 90_Day_Delivery_Process_v4.md     ✅
├── Kaori_AI_Feature_Tree_v4_1.xlsx   📦 history baseline (2026-05-08 — KHÔNG sửa nữa)
└── Kaori_AI_Feature_Tree_v4_2.xlsx   ✅ CURRENT baseline (2026-05-20) — CR-0004 + CR-0005 FIXED, Issues sheet đánh dấu
```

## Trạng thái theo Batch

| Batch | Nội dung | Trạng thái 2026-05-20 |
|---|---|---|
| 1 | Excel v4.1 + 4.1 RACI + 4.2 CR Register + 3.2 NFRS | ✅ Hoàn tất |
| 2 | 3.4 API Contract + 3.5 Data Dictionary + 3.6 UAT | 🔗 **POINTER hoá** (refer code-repo docs có sẵn); native BA file đợi consolidator round |
| 3 | 3.3 Wireframes & Screen Spec | 🔗 **POINTER hoá** (UI_SCREENS_INVENTORY 70 screens); per-screen mockup đợi FE restructure |
| 4 | Update Folder 1 (MRD/BRD/Vision/Business Case) | ⏳ |
| 5 | Update Folder 2 + SRS + 90-Day Process | 🟡 SRS + FRD + CR Register đã rev 1.1 đồng bộ Phase 2.7; URD/PRD chưa |
| 6 | Viết lại docx → v6.0 đồng bộ Excel v4.1 | ⏳ (đợi Excel v4.2 fix CR-0004/0005) |
| ⭐ 7 (mới) | PROJECT_STATUS rev hàng tuần | ✅ `PROJECT_STATUS_2026-05-20.md` |

## Hướng đặc tả đã chọn
- **CẢ HAI**: tài liệu hoá AS-IS (Phase 1 hiện có) + tách riêng phần GAP cần bổ sung để đạt happy case (cơ cấu tổ chức đa cấp + workflow builder + card đính tài liệu).
- **Cập nhật 2026-05-20**: thực tế code đã đi xa hơn — GAP-01 PARTIAL · GAP-02 PARTIAL IMPLEMENTED · GAP-03 PARTIAL IMPLEMENTED. Đọc `PROJECT_STATUS_2026-05-20.md` trước khi update BA file để biết delta.
- Thứ tự: Folder 1 → 2 → 3 → 4 → PROJECT_STATUS rev hàng tuần.

## Nguồn
BRD v3.0 Unified · PRD v5.0 (EN + Unified VN) · 90-Day Playbook v3.0 · **Feature Tree v4.0** · **CLAUDE.md v3.8.1 code repo** (`D:\Kaori System\CLAUDE.md`). Tài liệu Folder 02 trở đi căn chỉnh theo v4.0; rev 1.1 ngày 2026-05-20 căn thêm theo code Phase 2.7.

## Quy ước khi chỉnh sửa tài liệu BA

1. **Source of truth code** = `D:\Kaori System\CLAUDE.md` + `docs/BACKLOG_V4.md`.
2. **Source of truth governance** = `4.2_Change_Request_Register.md` (CR Register, không phải Excel).
3. **Source of truth status lệch giữa BA/GitHub/code** = `PROJECT_STATUS_2026-05-20.md` (rev theo ngày).
4. Khi đọc số liệu "tests pass / commits ahead / phase status" trong CLAUDE.md → đọc đúng là **local pytest claimed pass, CI pending GitHub Actions quota reset** (xem PROJECT_STATUS §2.3).
5. KHÔNG copy nội dung trong `D:\Kaori System\docs\` vào BA folder — chỉ tạo pointer (3.3/3.4/3.5/3.6) để tránh drift hai chiều.
