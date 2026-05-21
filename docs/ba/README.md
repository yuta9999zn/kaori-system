# Kaori AI — Bộ tài liệu BA v2 (Business Analyst Documentation)

**Bản v2** căn chỉnh lại sau đối chiếu chéo với code repo `D:\Kaori System\` state 2026-05-20. Đã fix các điểm lệch giữa BA layer và code reality + bổ sung phần thiếu theo feedback.

```
Kaori_BA_Documentation_v2/
├── 01_Business_Requirement/
│   ├── 1.1_MRD_Market_Requirements_Document.md           (giữ v1.0)
│   ├── 1.2_BRD_Business_Requirements_Document.md         ✅ v4.2 (NEW: 1.143→1.147 CS vertical delta CR-0011). v4.1: +Phase 1.5, +EPIC-12/13/14, 986→1.143
│   ├── 1.3_Product_Vision.md                              ✅ v1.1 (NEW: +Pillar K/L/M, +Anti-Vision, +Trade-off, +Success Ladder)
│   └── 1.4_Business_Case_and_Scope.md                     ✅ v1.1 (NEW: NOV ROI model + Phase entry/exit + RACI CR)
│
├── 02_Stakeholder_Requirement/
│   ├── 2.1_URD_User_Requirements_Document.md             ✅ v2.0 (NEW: Given/When/Then + 4 negative scenarios cho mọi US)
│   ├── 2.2_FRD_Functional_Requirements_Document.md       (giữ v1.0)
│   └── 2.3_PRD_Product_Requirements_Document.md           ✅ v6.1 (NEW: GAP status update + Product Behavior 4 state)
│
├── 03_Solution_Requirement/
│   ├── 3.1_SRS_Software_Requirements_Specification.md    (giữ v1.0 — đã có Medallion 3 lớp + 2 loại doc + Use Case TO-BE)
│   ├── 3.2_NFRS_Non_Functional_Requirements.md           (giữ v1.0)
│   ├── 3.3_Wireframes_and_Screen_Spec.md                  POINTER (cần dev sync — xem REVIEW_NOTES)
│   ├── 3.4_API_Contract.md                                POINTER (cần dev sync — xem REVIEW_NOTES)
│   ├── 3.5_Data_Dictionary_and_Event_Schema.md            POINTER (cần dev sync — xem REVIEW_NOTES)
│   └── 3.6_UAT_Test_Cases_and_Acceptance_Criteria.md      POINTER (cần dev sync — xem REVIEW_NOTES)
│
├── 04_Governance/
│   ├── 4.1_RACI_and_Delivery_Governance.md               ✅ v1.1 (NEW: fix typo 4.3→3.4, +Phase 1.5 cadence, +G8/G9 gates)
│   └── 4.2_Change_Request_Register.md                     ✅ v2.0 (NEW: CR-0001/02/03 status update, +CR-0006..0010)
│
├── 90_Day_Delivery_Process_v4.md                         (giữ v4.0)
├── Kaori_AI_Feature_Tree_v4_1.xlsx                       (Excel đã fix v4.0 → v4.1)
├── REVIEW_NOTES_for_Code_Repo.md                         ✅ MỚI (7 nhóm fix dev cần làm)
└── README.md                                              (file này)
```

## Trạng thái batch update v1 → v2

| File | v1 | v2 | Thay đổi cốt lõi |
|---|---|---|---|
| 1.1 MRD | 1.0 | 1.0 | (không sửa) — phần sources/competitor depth có thể bổ sung sau |
| 1.2 BRD | 4.1 | **4.2** | feature count 1.143→1.147 (Round 4-5 CS vertical delta, CR-0011) |
| 1.2 BRD | 4.0 | 4.1 | +Phase 1.5, +EPIC-12/13/14, +BO-7, +BR-13..16, +R13/R14, fix 986→1.143 |
| 1.3 Product Vision | 1.0 | **1.1** | +Anti-Vision, +Trade-off, +MVP Wedge, +Success Ladder, +Pillar K/L/M |
| 1.4 Business Case + Scope | 1.0 | **1.1** | +NOV ROI worked example, +Phase entry/exit criteria, +CR RACI, GAP status update |
| 2.1 URD | 1.0 | **2.0** | Mọi US có Given/When/Then + 4 negative scenarios (~100+ AC) |
| 2.2 FRD | 1.0 | 1.0 | (không sửa) — đã có Backlog 4 phase đầy đủ |
| 2.3 PRD | 6.0 | **6.1** | §7 GAP status update, +Product Behavior 4-state, Release Criteria 12 điểm |
| 3.1 SRS | 1.0 | 1.0 | (không sửa) — đã có Medallion 3 lớp đầy đủ + Use Case AS-IS/TO-BE + 2 loại doc |
| 3.2 NFRS | 1.0 | 1.0 | (không sửa) |
| 3.3–3.6 | POINTER 0.1 | POINTER 0.1 | (giữ pointer — fix detail nằm bên dev, xem REVIEW_NOTES) |
| 4.1 RACI | 1.0 | **1.1** | Fix typo 4.3→3.4, +Phase 1.5 cadence row, +G8/G9 entry/exit gates, +Adoption AT_RISK + NOV anomaly trigger |
| 4.2 CR Register | 1.0 | **2.0** | CR-0001→IMPLEMENTING, CR-0002→IMPLEMENTED, CR-0003→IMPLEMENTING, +CR-0006..0010, governance finding (process tightening) |
| 90-Day Process | 4.0 | 4.0 | (không sửa) |
| Excel | 4.1 | 4.1 | (đã fix batch trước) |
| REVIEW_NOTES | — | **NEW** | 7 nhóm fix dev cần làm, ưu tiên + effort estimate |

## Top findings đã được phản ánh trong v2

1. **BA layer ↔ code repo drift** — Phát hiện chính: code repo Phase 2.5/2.6/2.7 đã shipped trong khi BA docs nói "Phase 2 future". v2 đã đồng bộ status, CR registry phản ánh thực tế, dev fix list tách riêng để team code repo theo dõi.
2. **BRD thiếu Process Mining / Adoption / NOV / Phase 1.5** — Đã thêm EPIC-12/13/14 + Phase 1.5 vào BRD v4.1, lan toả Pillar K/L/M trong Product Vision v1.1.
3. **URD AC chưa Given/When/Then** — Đã apply G/W/T + 4 negative scenarios cho tất cả ~24 user story trong URD v2.0.
4. **GAP-01/02/03 status sai lệch** — Đã update reflect code reality: GAP-01 IMPLEMENTING, GAP-02 IMPLEMENTED, GAP-03 IMPLEMENTING.
5. **Typo "4.3 API Contract"** trong 4.1 §8 — Đã fix thành "3.4 API Contract".

## Việc tiếp theo

Phía BA: review v2 + chốt 5 CR mới (CR-0006..0010) trong CR Review Board kế.
Phía dev (xem **REVIEW_NOTES_for_Code_Repo.md**): 7 nhóm fix, ưu tiên HIGH = UI Screens + OpenAPI regen.

## Nguồn dữ liệu

BRD v3.0 Unified · PRD v5.0 · 90-Day Playbook v3.0 · **Feature Tree v4.1** (đã fix) · pointer files 3.3/3.4/3.5/3.6 tham chiếu code repo `D:\Kaori System\` state 2026-05-20 · review 3 HTML files (feature-screens · feature-workflows · workflow-builder-ux).
