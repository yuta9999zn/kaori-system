# Phase 2.8 — FE Implementation Spec (thin)

> **Purpose**: Bridge giữa **UX spec** (feature-screens.html + workflow-builder-ux.html) và **code FE** (Next.js 16 + TS). Mỗi màn priority có: route, component tree, state, API, permission gates, empty/loading/error states. FE team có thể implement theo spec này khi anh restructure FE template xong (CLAUDE.md §2 hiện ĐANG TẠM DỪNG).
>
> **Audience**: FE engineers cài đặt portal P2 lần đầu. Không cover P1/P3/P4/Billing/Shared.
>
> **Source of truth**:
> - `docs/sprint/feature-screens.html` — full screen catalog (72 màn, 11 priority)
> - `docs/sprint/workflow-builder-ux.html` — Workflow Builder mockup (4-step builder-only post-bootstrap)
> - `docs/sprint/feature-workflows.html` — Internal workflow catalog (KHÔNG dành cho khách, tham khảo cho dev)
> - `docs/specs/UI_SCREENS_INVENTORY.md` — design templates location pointers
> - `docs/specs/VALIDATION_RULES.md` — per-field input constraints
> - `docs/specs/MESSAGE_DEFINITIONS.md` — error codes (SYS-ERR* / USR-ERR*) + RFC 7807 wiring
>
> **Tech stack** (per CLAUDE.md §2):
> - Next.js 16 (App Router) + TypeScript
> - Design templates ở `D:\Kaori Document\frontend template\` — FE team check trước khi build
> - Server state: TanStack Query (React Query v5)
> - Form: react-hook-form + zod (validation per `VALIDATION_RULES.md`)
> - i18n: Vietnamese default, English Phase 2 (P2-S23)
> - Routing: file-based `/p2/...` (per `API_CATALOG_V4.md`)

---

## Scope

**11 màn priority Phase 2.8 + 2 NEW**: P2-02 · P2-03 · P2-04 · P2-11 · P2-15 · P2-20 · P2-26 · P2-27 · P2-28 · P2-31 (NEW) · P2-32 (NEW).

Các màn còn lại (P2-01/05/06/07/08/09/10/12/13/14/16/17/18/19/21/22/23/24/25/29/30) defer sau khi 11 priority này có FE production.

---

## Shared / Common (mandatory before per-screen work)

### Layout shell

```
<RootLayout>                              # app/(p2)/layout.tsx
├── <AuthGuard>                           # gates by JWT; redirects /p2/login if expired
│   ├── <TenantContext>                   # X-Enterprise-ID + tenant_id + role claim
│   ├── <TopNav>                          # Business IA only — see §Navigation IA below
│   │   ├── <BrandLogo>                   # tenant-customized (P2-05)
│   │   ├── <PrimaryMenu>                 # role-gated items
│   │   └── <UserMenu>                    # avatar + logout + MFA
│   ├── <BreadcrumbBar>                   # auto-generated từ route segments
│   ├── <main>{children}</main>
│   └── <Toaster>                         # global RFC 7807 errors + success toasts
```

### Top Nav — Business IA (per `feature-screens.html § Navigation IA`)

| Section | Items | Role gate |
|---|---|---|
| Workspace | Dashboard · Org · Branding | All roles |
| Workflows | Builder · Testing · Industry Library · Bootstrap Preview | OPERATOR+ |
| Data | Upload (2-mode) · Mapping · Clean · Bronze · Silver · Gold | OPERATOR+ |
| Insights | Analysis · Results · Insights List · Insight Detail · Process Mining (Discovery) | VIEWER+ |
| Reports | Charts · Reports List · Builder · Distribution | VIEWER+ |
| OKR / Strategy | OKR Workspace | MANAGER+ |
| Admin | Onboarding (re-run) · Users · Roles · Subscription | MANAGER+ |

**Platform/Internal IA** (Audit · Observability · DLQ · MCP · Guardrails) — ẨN khỏi customer top nav. Gated qua JWT permission claim (`view_audit_log` / `view_observability` / `manage_dlq` / `view_mcp` / `review_guardrails` / `platform_admin`). **Anti-pattern**: KHÔNG render menu "Permission denied" — hide hoàn toàn nếu không có permission claim.

### RBAC route guard

```ts
// lib/auth/use-role.ts
export const ROLE_HIERARCHY = ['VIEWER', 'OPERATOR', 'ANALYST', 'MANAGER'] as const;

export function useRequireRole(min: Role) {
  const { role } = useTenant();
  if (ROLE_HIERARCHY.indexOf(role) < ROLE_HIERARCHY.indexOf(min)) {
    throw new ForbiddenError('USR-ERR-403-ROLE');
  }
}
```

Page-level guard via `app/(p2)/<screen>/page.tsx` calling `useRequireRole` in metadata or top-level component. Lower-role users SEE màn nhưng hidden CTA per-component qua `<RoleGate min="MANAGER">` wrapper.

### Error handling (RFC 7807)

```ts
// lib/api/error.ts — global response interceptor
type ProblemDetails = {
  type: string;     // e.g. "https://kaori.ai/errors/IND-001"
  title: string;
  status: number;
  code: string;     // SYS-ERR-* / USR-ERR-*
  detail?: string | object;
  instance: string;
  hints?: string[]; // per MESSAGE_DEFINITIONS.md
  issues?: Array<{ field: string; code: string }>; // 422 only
};
```

- 4xx → render toast hoặc inline error theo `code`; lookup `MESSAGE_DEFINITIONS.md` cho VN/EN string.
- 5xx → red toast + "Retry" button + Sentry capture.
- 401 → redirect `/p2/login?return=<current>`.
- 403 → màn "Permission denied — liên hệ admin" (KHÔNG redirect).
- 409 (duplicate / already-bootstrapped) → modal "Resource conflict" + recovery CTAs.

### Loading + Empty + Error states (baseline)

- **Loading**: skeleton per tile/row, NOT full-page spinner (UX 2026-05-20 chốt).
- **Empty**: text + CTA "Bắt đầu...". Tone friendly, kéo user vào action gần nhất.
- **Error**: red banner inline (tile-level) ưu tiên hơn full-page red. Toast cho transient.
- **Permission**: gate component renders nothing (preferred) hoặc faded chip "Cần MANAGER+ để xem" nếu UX explainability tốt hơn.

---

## P2-02 Onboarding Wizard (7-step Industry-first)

**Route**: `/p2/onboarding`
**Permission**: MANAGER+ only (Step 7 confirm). Step 1-6 OPERATOR+ có thể preview.
**Reference**: `feature-screens.html § P2-02`

**Component tree**:
```
<OnboardingPage>
├── <StepperBar>                          # 7 steps, current highlighted
├── <StepIndustryPicker step={1} />       # P2-31 reused as embedded
├── <StepBootstrapPreview step={2} />     # P2-32 reused as embedded
├── <StepDepartmentSelect step={3} />     # checkboxes per dept
├── <StepWorkflowSelect step={4} />       # per-dept workflow tiles
├── <StepInviteUsers step={5} />          # CSV upload + role suggest
├── <StepUploadData step={6} />           # schema-typed file slots
├── <StepConfirm step={7} />              # final summary + diff vs Step 2
├── <StepNav>                             # Back / Save draft / Continue
└── <SkipModal>                           # confirm khi click "Skip for now"
```

**State**:
- Local (Zustand `onboardingStore`): `currentStep`, `selectedIndustry`, `selectedDepts[]`, `selectedWorkflows[]`, `inviteCsv`, `uploadedFiles[]`. Persists localStorage + backend draft.
- Server (React Query): `['industries']` · `['industries', id]` · `['enterprise-bootstrap-status', enterpriseId]`.

**API**:
- `GET /industries` — overview list (8 industries, 3 seeded)
- `GET /industries/{id}` — full bundle (depts + workflows + KPIs + schemas + roles)
- `POST /enterprises/{id}/bootstrap-from-industry?dry_run=true` — Step 2 preview compute
- `POST /enterprise-users/onboard-from-csv` — Step 5 bulk invite (mig 061)
- `POST /v1/upload` — Step 6 first data upload (`X-Workflow-Step-ID` omitted)
- `POST /enterprises/{id}/bootstrap-from-industry?dry_run=false` — Step 7 final destructive write

**States**:
- Empty (no industry picked): full-screen "Doanh nghiệp của bạn thuộc mảng nào?" với 8 industry cards.
- Loading: dry_run spinner "Đang tính toán cấu hình..."
- Error: industry not seeded (F&B/Logistics/Healthcare/Manufacturing/Education) → RFC 7807 "Ngành chưa available, chọn ngành khác."
- Permission: VIEWER/OPERATOR thấy stepper read-only đến Step 6; Step 7 CTA disabled với tooltip "Cần MANAGER+".
- Already bootstrapped: redirect `/p2` + toast "Workspace đã sẵn sàng."

**Cross-link**: P2-31 (industry library standalone), P2-32 (bootstrap preview standalone), P2-04 sau bootstrap complete.

---

## P2-03 Enterprise Dashboard (action-first)

**Route**: `/p2`
**Permission**: VIEWER+. Quick action CTAs MANAGER+ only.

**Component tree**:
```
<DashboardPage>
├── <TodayQueue priority="top" />         # 4 action chips: approvals/wf-failures/docs-need-map/insights
├── <NsmTile />                           # Revenue at risk actioned (North Star)
├── <KpiStrip>                            # ROI / NOV / Health / Workflows / Alerts / Quota
├── <InsightFeed limit={3} />             # top 3 từ P2-19
├── <WhatChangedTimeline window="24h" />  # last 24h decisions + interventions
├── <DepartmentHealthSnapshot />          # mig 090 adoption_health_snapshots
├── <CalendarWidget />                    # upcoming workflow runs + reports
└── <QuickActions>                        # + Upload · + Workflow · View report
```

**State**:
- Server: `['today-queue', enterpriseId]` (poll 60s) · `['nsm', enterpriseId]` (poll 5m) · `['kpi-strip', enterpriseId]` · `['insight-feed', enterpriseId, limit=3]` · `['adoption-snapshots', enterpriseId]`.
- Local: filter chips state on insight feed.

**API**:
- `GET /p2/dashboard/today-queue` — aggregate 4 categories
- `GET /p2/dashboard/nsm` — North Star tile
- `GET /p2/dashboard/kpi-strip`
- `GET /insights?limit=3&order=recent`
- `GET /adoption/snapshots?enterprise_id=` (mig 090)

**States**:
- Empty (chưa bootstrap): full-screen "Hoàn tất Onboarding để xem dashboard" → CTA P2-02.
- Empty (bootstrap rồi, chưa có data): Today Queue ẩn; "Upload dữ liệu đầu tiên" prominent.
- Loading: skeleton per tile; Today Queue ưu tiên load trước (priority hint).
- Error: per-tile retry; KHÔNG break full dashboard.
- Permission: VIEWER không thấy QuickActions; MANAGER thấy full.

---

## P2-04 Organization / Departments (3-view)

**Route**: `/p2/org`
**Permission**: VIEWER+. View 2 (Org Tree) bulk-move MANAGER+ only.

**Component tree**:
```
<OrgPage>
├── <ViewToggle>                          # [Cards | Tree | Cross-WF] persistent
├── <ViewCards>                           # default
│   └── <DepartmentCard /> × N
├── <ViewOrgTree>                         # for corporate group
│   ├── <TreePane />                      # drag-drop nodes
│   └── <NodeDetailPane />
└── <ViewCrossWorkflows>                  # spanning ≥2 dept
    └── <WorkflowCrossLinkTable />        # mig 057
```

**State**:
- Local: `viewMode` ('cards' | 'tree' | 'cross-wf') persistent localStorage + backend pref.
- Server: `['departments', enterpriseId]` · `['org-tree', enterpriseId]` · `['workflow-cross-links', enterpriseId]`.

**API**:
- `GET /enterprises/{id}/departments`
- `GET /enterprises/{id}/org-tree` — corporate hierarchy mig 055/056
- `GET /workflow-cross-links?enterprise_id=` mig 057
- `POST /enterprises/{id}/departments/{did}/move` — View 2 bulk move
- `POST /workflow-templates/{tid}/clone-to-department` — dept template clone

**States**:
- Empty: chỉ có "Management" dept default → "Bootstrap industry chưa chạy" → CTA P2-02.
- Loading: skeleton cards (View 1) hoặc skeleton tree nodes (View 2).
- Error: per-dept tile retry.
- Permission: View 2 drag-drop chỉ MANAGER+; VIEWER thấy tree read-only.

---

## P2-11 Upload (2-mode + legacy wizard)

**Routes** (3):
- `/p2/data-inbox` — Mode 1 Quick Upload
- `/p2/workflows/{id}/steps/{sid}/upload` — Mode 2 Workflow Step Upload
- `/p2/pipeline/upload` — Mode 3 Pipeline Wizard (legacy)

**Permission**: OPERATOR+ upload to inbox. MANAGER+ map vào workflow step.

**Component tree**:
```
<UploadShell mode="quick|step|wizard">
├── <ModeTabs>                            # 3 tabs: Quick · Step · Wizard
├── <ContextHeader />                     # Mode 2: workflow + step + dept (BẮT BUỘC visible)
├── <RequiredDocsChecklist />             # Mode 2: từ workflow_nodes.required_document_types
├── <DropZone>                            # resumable chunked (tus)
│   ├── <PreflightChecker />              # magic-byte detect, size, spoof guard
│   └── <DedupHandler />                  # SHA-256 K-8 hit modal
├── <UploadProgress />                    # per-file status pills
└── <InboxTable mode="quick">             # Mode 1 only
    └── <BulkMapDrawer />                 # 3-level picker dept→workflow→step
```

**State**:
- Local: `pendingFiles[]`, `uploadProgress` per file, `selectedRows` for bulk.
- Server: `['inbox', enterpriseId]` (poll 30s khi có pending) · `['workflow-step', wfId, stepId]` cho Mode 2 context.

**API**:
- `POST /v1/upload` — multipart, header `X-Workflow-Step-ID` optional (Mode 2 set)
- `GET /p2/data-inbox?status=UNMAPPED` — Mode 1 inbox table
- `POST /p2/workflows/{id}/steps/{sid}/documents` — Mode 2 dedicated router (mig 053)
- `POST /p2/data-inbox/{file_id}/map` — bulk-map inbox file → workflow step
- `GET /workflow-nodes/{nid}/required-document-types` — checklist source
- `GET /industry-data-schema-templates/{schema_id}/sample-file` — Mode 2 "Tải mẫu"

**States**:
- Empty (inbox): "Inbox trống. Upload file đầu tiên..."
- Loading: progress bar per file + total %.
- Error: per-file chip (size-limit / spoofed-ext / virus-scan-fail / pre-flight-reject); other files vẫn upload.
- Permission: VIEWER không upload; OPERATOR upload vào inbox only; MANAGER+ map.
- Mode 2 block state: "Tiếp tục" disabled + tooltip "Còn thiếu Quote (XLSX). [Tải mẫu]".
- Dedup hit: modal "File này đã upload ngày X vào WF Y. Mở file cũ / Upload lại?"

---

## P2-15 Results (workflow context-aware)

**Routes** (2):
- `/p2/pipeline/results` — legacy
- `/p2/workflows/{id}/runs/{rid}/results` — workflow-bound (Phase 2.8 chính)

**Permission**: VIEWER+ xem; trigger workflow / tạo task MANAGER+.

**Component tree**:
```
<ResultsPage>
├── <WorkflowContextHeader>               # BẮT BUỘC visible: WF name + version + run ID + duration + status
├── <SourceMetadata />                    # files uploaded + step trigger + actor + status
├── <ThreeTuyenInsight>                   # Stage 10
│   ├── <NarrativePanel />
│   ├── <DiagnosticPanel />               # chart + table breakdown
│   └── <PredictivePanel />               # 30-day forecast
├── <DiffPanel run="rid" prev="auto-pick">  # NEW Phase 2.8 — what changed
├── <ActionRail>                          # right rail
│   ├── <ActionRecommendation /> × 3      # high/med/low priority
│   ├── <Citations />                     # inline [1][2][3] with hover preview
│   ├── <ConfidenceBreakdown />           # aggregate + data + model + evidence
│   └── <LineageWalkButton />             # mig 097 → graph modal
├── <FeedbackBar>                         # 👍/👎 + comment → Stage 12
└── <ActionToolbar>                       # Re-run · Save · Export · Pin · Share
```

**State**:
- Server: `['workflow-run', rid]` · `['workflow-run-nodes', rid]` · `['workflow-run-prev', wfId, rid]` for diff · `['lineage', 'workflow_run', rid, 'upstream']` (lazy on Lineage button click) · `['similar-past', insightId]` for T-Cube similar runs.

**API**:
- `GET /workflow-runs/{rid}` — mig 088
- `GET /workflow-runs/{rid}/nodes`
- `GET /workflows/{wfId}/runs?before={rid}&limit=1` — prev run for diff
- `POST /rag/answer` — narrative compose
- `GET /lineage/{kind}/{id}/upstream` — mig 097 walk
- `POST /workflow-runs/{rid}/re-run?mode=same|new-data` — Phase 2.8 NEW CTA
- `POST /workflow-tasks` — "Tạo task" action
- `POST /insights/{id}/feedback` — 👍/👎 → Stage 12 loop

**States**:
- Empty (workflow chưa chạy lần nào): "Workflow này chưa có run nào." → CTA P2-27 Testing.
- Loading: skeleton 3-tuyến + action rail.
- Run still in progress: progress bar per card + "Đang ở card ③ ... ETA ~3 phút." (poll mig 094 event_store).
- Error (run failed): red banner "Run thất bại ở card ④ — timeout SLA 24h. Xem DLQ Console (admin) hoặc retry."
- Error (low confidence < threshold): big warning "AI tin cậy thấp — verify trước action." Hide actions.
- Permission: VIEWER không thấy Re-run / Trigger CTAs; MANAGER+ full.
- No previous run: diff panel ẩn → "Chạy lần đầu — không có data compare."

---

## P2-20 Insight Detail (drilldown)

**Route**: `/p2/insights/{id}`
**Permission**: VIEWER+ xem; action panel scoped theo role. "Permanently dismiss" MANAGER+ only.

**Component tree**:
```
<InsightDetailPage>
├── <InsightHeader>                       # severity · confidence · ago · workflow source
├── <ThreeSentenceSummary>                # Chuyện gì / Tại sao / Nên làm gì
├── <Tabs>
│   ├── <TabDescriptive />                # trend chart + numbers + period selector
│   ├── <TabDiagnostic />                 # breakdown + SHAP top-3 + Alt interpretations
│   └── <TabPrescriptive />               # actions priority + ROI estimate + WF template suggest
├── <ConfidenceBreakdown />               # right rail
├── <CitationsPanel />                    # inline numbered + hover preview + click → P2-08/09/10
├── <AlternativeInterpretations collapsible />  # TRUST builder
├── <ComparisonRuns />                    # NEW: 3 auto-suggest prior insights
├── <LineageTraceButton />                # NEW mig 097
├── <ActionPanel>
│   ├── <TriggerWorkflowBtn />
│   ├── <CreateTaskBtn />
│   ├── <MarkResolvedBtn />
│   ├── <EscalateBtn />
│   ├── <SnoozeBtn />                     # 7 ngày auto-reactivate
│   ├── <MarkNotActionableBtn />          # NEW: ẩn khỏi list + feed Stage 12
│   └── <PermanentlyDismissBtn />         # NEW: MANAGER+ confirm 1 lần, K-6 audit
├── <SimilarPastInsights />               # T-Cube recall — 3 prior
├── <K6AuditPanel />                      # mig 098 visible
└── <CommentThread />                     # mig 072 collab pattern
```

**State**:
- Server: `['insight', id]` · `['insight-alternatives', id]` · `['lineage', 'ai_decision', id, 'upstream']` · `['similar-past', id]` (T-Cube `POST /reasoning/similar-past` body) · `['ai-audit', id]` mig 098.

**API**:
- `GET /insights/{id}`
- `GET /insights/{id}/alternatives` — alt interpretations
- `POST /insights/{id}/comparison-runs` body `{ topic, limit=3 }`
- `GET /lineage/ai_decision/{id}/upstream`
- `POST /workflow-tasks` body `{ insight_id, assignee, due_date }`
- `POST /insights/{id}/action` body `{ action: 'trigger_workflow' | 'mark_resolved' | 'escalate' | 'snooze' | 'mark_not_actionable' | 'dismiss', reason }`
- `GET /reasoning/similar-past?insight_id=` — T-Cube
- `GET /ai-decision-audit/{id}` mig 098

**States**:
- Empty (insight 404): "Insight này đã xoá hoặc anh không có quyền xem."
- Loading: skeleton 3 tabs + right rail.
- Error (data source missing): red banner "Một số citation không truy cập được. Có thể do data đã archive."
- Low confidence (< 0.5): big yellow warning "AI tin cậy thấp." Action panel prompts confirm on click.
- Permission: VIEWER không thấy action panel; OPERATOR thấy Create task + Snooze; MANAGER+ full bao gồm Permanently dismiss.
- Snoozed: chip "Snoozed cho đến 2026-06-01" + unmute button.
- Resolved: chip "Đã giải quyết bởi X ngày Y" + archive read-only.
- Drilldown citation click: open modal/side panel với row data từ Bronze/Silver/Gold; không leave page.

---

## P2-26 Workflow Builder (3-mode)

**Route**: `/p2/workflows/{id}/builder`
**Permission**: VIEWER+ read. Edit theo mode + role + plan gate.

**Component tree**:
```
<WorkflowBuilderPage>
├── <ModeToggle>                          # Simple / Advanced / Developer, plan-gated buttons disabled
├── <WorkflowHeader />                    # name + version + dept + actions
├── <ActionToolbar>                       # Test · Send CR · Publish
├── {mode === 'simple' && (
│   <CardStackVertical>                   # NOT canvas
│     └── <Card editable={false}> × N    # click → CardEditorDrawer
│   </CardStackVertical>
│ )}
├── {mode === 'advanced' && (
│   <TwoPane>
│     <CardStackEditable />
│     <BranchInspectorPanel />            # right pane
│   </TwoPane>
│ )}
├── {mode === 'developer' && (
│   <CanvasDragDrop>                      # 45-node catalog mig 068
│     <NodePalette /> <Canvas /> <YamlExport />
│   </CanvasDragDrop>
│ )}
├── <CardEditorDrawer mode="simple">      # đặc tả ở workflow-builder-ux.html Step 4
│   ├── ... form fields
│   ├── <BranchActionRow>                 # 2 buttons NEW
│   │   ├── <ViewBranchLogicBtn read-only />
│   │   └── <SwitchToAdvancedBtn />
│   └── <AdvancedModeReference collapsible />
└── <CollabPresence />                    # editors + comments + locks mig 072
```

**State**:
- Local: `currentMode`, `selectedCard`, `unsavedChanges` flag (block route change if true).
- Server: `['workflow', wfId]` · `['workflow-nodes', wfId]` · `['workflow-mode', enterpriseId]` · `['workflow-collab-presence', wfId]` poll 5s when editing.

**API**:
- `GET /workflows/{wfId}` + `GET /workflows/{wfId}/nodes`
- `GET /enterprises/{id}/workflow-mode` — current mode + unlock flags
- `PATCH /enterprises/{id}/workflow-mode` — Switch to Advanced btn
- `POST /workflows/{wfId}/customize` body `{ operation, edit_mode, diff }`
- `POST /workflows/{wfId}/test-run` — Test với dữ liệu mẫu (delegated to P2-27)
- `POST /workflows/{wfId}/change-requests` — Send CR
- `POST /workflows/{wfId}/publish`
- `POST /workflows/{wfId}/collab/lock` + `DELETE .../lock` — mig 072 K-13 lock token

**States**:
- Empty: "Bootstrap industry chưa chạy hoặc bị skip → quay lại P2-02."
- Loading: skeleton cards.
- Error (save fail K-2 immutability): "Snapshot đã lưu, không thể sửa. Tạo version mới."
- Permission: VIEWER không thấy Publish CTA; Simple chỉ MANAGER+ publish; Developer chỉ Platform admin (Custom Implementation contract).
- Lock state: editor khác đang chỉnh → read-only với "Bạn đang xem version đang sửa của X" badge.
- Plan-gated mode: Advanced/Developer buttons disabled với tooltip "Cần plan ENT_BASIC+".

---

## P2-27 Workflow Testing (2-mode)

**Routes** (2):
- `/p2/workflows/{id}/test` — Mode 1 Test Run
- `/p2/workflows/{id}/parallel-run` — Mode 2 A/B Parallel-Run

**Permission**: MANAGER+ (cần `approve_workflow_promotion` claim cho Promote B).

**Component tree**:
```
<TestingPage>
├── <ModeTabs>                            # Test Run | A/B Parallel
├── {mode === 'test-run' && (
│   <TestRunShell>
│     <DatasetPicker />                   # sample Silver 50/100/500 hoặc custom upload
│     <SpeedToggle />                     # Quick / Step-through
│     <CardStackWithStatus />             # left pane execution status
│     <StateInspectorPane />              # right pane current sample input/output
│     <RunControls />                     # Tiếp / Bỏ qua / Breakpoint
│   </TestRunShell>
│ )}
└── {mode === 'parallel' && (
    <ParallelRunShell>
      <VariantPicker />                   # A baseline + B variant
      <SplitConfig />                     # 50/50 / 90/10 canary + duration 90d
      <MetricPicker />                    # NOV ROI / approval time / CSAT / cost
      <LiveDashboard>
        <VariantStatsCard variant="A" />
        <VariantStatsCard variant="B" />
        <LiftAndSignificance />           # CI excludes 0?
      </LiveDashboard>
      <PromoteControls />                 # Stop early / Continue / Discard
    </ParallelRunShell>
  )}
```

**State**:
- Local: `dataset`, `speed`, `currentBreakpoint`, `mockExternalNodes` flag.
- Server: `['test-run', rid]` poll 1s during run · `['parallel-run', wfId]` poll 30s · `['parallel-run-stats', rid]` poll 60s.

**API**:
- `POST /workflows/{wfId}/test-run` body `{ dataset, speed, mock_external=true }` — in-process runner mig 088 with side_effect mock=TRUE
- `GET /workflow-runs/{rid}` poll
- `POST /workflows/{wfId}/parallel-run` body `{ baseline_version, variant_version, split, duration_days, metric }` — Stage 12 Loop
- `GET /workflows/{wfId}/parallel-run/{rid}/status` poll
- `POST /workflows/{wfId}/parallel-run/{rid}/promote` MANAGER+
- `POST /workflows/{wfId}/parallel-run/{rid}/discard`
- `POST /test-runs/{rid}/replay` mig 094 event_store replay

**States**:
- Empty (chưa có sample): "Workflow này chưa có Silver data. Upload file mẫu hoặc chạy pipeline trên data thật trước."
- Loading (run starting): spinner per card + ETA.
- Error (external node fail in dry-run): "external send_email không mock được — wire mock endpoint trong Developer mode."
- Permission: SME chỉ Mode 1; A/B chỉ MANAGER+ với `approve_workflow_promotion`.
- Mode 2 inconclusive @ 90d: yellow banner "Hết 90 ngày, CI không conclusive. Tiếp tục 30d / discard."
- Auto-stop early: green banner "B win conclusive @ Day 47. Có thể promote ngay."

---

## P2-28 Process Mining (2-mode)

**Routes** (2):
- `/p2/process-mining` — landing
- `/p2/process-mining/discover` — Mode 1 Discovery wizard
- (Mode 2 Analyst View qua tab toggle, same route)

**Permission**: OPERATOR+ Mode 1 discover. STUDIO_ANALYST mới mở Mode 2.

**Component tree**:
```
<ProcessMiningPage>
├── <ModeTabs>                            # Discovery | Analyst
├── {mode === 'discovery' && (
│   <DiscoveryShell>
│     <BigDiscoverCta />                  # "Phát hiện workflow của tôi"
│     <DiscoveryWizard>
│       <StepConnectSources />            # Gmail/Outlook/Calendar/Slack/Teams/SharePoint/CDC/Excel
│       <StepFilterRange />               # dept + 90 ngày default
│       <StepPrivacyConsent />            # K-5 PII redact MUST tick
│     </DiscoveryWizard>
│     <FindingsList>
│       <FindingCard /> × N               # NL findings + CTA "Tạo workflow chính thức"
│     </FindingsList>
│   </DiscoveryShell>
│ )}
└── {mode === 'analyst' && (
    <AnalystShell>
      <ConnectorStatusPanel />            # 8 sources throughput/lag/errors
      <ProcessTreeViz />                  # Inductive/Fuzzy/Heuristic Miner output
      <ConformanceCheck />                # actual vs documented side-by-side
      <AnomalyCatalog />                  # 5 detector: z-score/EWMA/token-replay/rework/bypass
      <CohortCompare />                   # AI-HSC-016 2-cohort
      <PerCaseDrilldown />                # timeline + actor + duration + outcome
    </AnalystShell>
  )}
```

**State**:
- Server: `['pm-sessions', enterpriseId]` · `['pm-findings', sessionId]` · `['pm-connectors-status', enterpriseId]` poll 60s · `['pm-process-tree', sessionId]`.

**API**:
- `POST /process-mining/sessions/start` body `{ sources[], date_range, dept_ids[] }`
- `GET /process-mining/sessions/{id}/findings`
- `POST /process-mining/findings/{id}/translate-to-workflow` — sinh workflows row source='process_mining_discovered' mig 053
- `GET /process-mining/connectors/status?enterprise_id=`
- `POST /process-mining/connectors/gmail-outlook` register (P15-S10 D1 ship)
- `POST /process-mining/connectors/calendar` (P15-S10 D2)
- `POST /process-mining/connectors/slack-teams` (P2-S13)
- `POST /process-mining/connectors/sharepoint` (P2-S13)
- `POST /process-mining/connectors/webhook` (P2-S13)

**States**:
- Empty (chưa connect): "Kết nối nguồn dữ liệu đầu tiên để bắt đầu phát hiện workflow." → wizard connect Gmail.
- Loading (mining): progress bar + "Đang phân tích 47k events từ 90 ngày qua... ETA 5 phút."
- Empty (mining done, no findings): "Không phát hiện workflow mới. Bạn đã có đầy đủ workflow rồi 🎉. Mở rộng date range?"
- Error (PII redact fail): "Một số event có PII không redact được — cần manual review trong Developer mode."
- Permission: VIEWER chỉ xem result; OPERATOR + MANAGER discover; STUDIO_ANALYST mới Mode 2.
- Consent gate: `data_residency_strict=true` tenant + external source (Gmail/Slack) → block với "cần consent_external=true (CSM liên hệ)."

---

## P2-31 Industry Template Library (NEW)

**Route**: `/p2/templates/industries`
**Permission**: VIEWER+ xem. "Bootstrap" CTA MANAGER+ only.

**Component tree**:
```
<IndustryLibraryPage>
├── <FilterBar />                         # search + seeded-only toggle + pricing plan
├── <IndustryGrid>
│   └── <IndustryCard active|deferred> × 8
│       # mỗi card: icon + name + VN name + 6 dept · 15 wf · 8 KPI · suggested_plan + chip "Đang dùng" / "Sắp có Phase 3"
├── <IndustryDetailDrawer>                # khi click card
│   ├── <DepartmentList />
│   ├── <WorkflowList />
│   ├── <KpiList />
│   └── <DataSchemaList />
└── <BootstrapNotifyForm />                # cho deferred industry: "Đăng ký nhận thông báo"
```

**State**:
- Server: `['industries']` 8 cards · `['industry-detail', id]` lazy on drawer open · `['bootstrap-status', enterpriseId]` để check chip "Đang dùng".

**API**:
- `GET /industries` — overview list
- `GET /industries/{id}` — full bundle for drawer
- `GET /enterprises/{id}/bootstrap-status` — for "Đang dùng" badge
- `POST /industries/{id}/notify-when-available` — deferred industry subscribe

**States**:
- Loading: skeleton 8 cards.
- Empty (network fail catalog): "Không tải được. Refresh."
- Permission: VIEWER xem được full; chỉ MANAGER+ click "Bootstrap với ngành này".
- Deferred industry click: form "Đăng ký nhận thông báo khi ngành X available" — submit creates Sentry tag for product team.

---

## P2-32 Bootstrap Preview (NEW)

**Route**: `/p2/onboarding/bootstrap-preview`
**Permission**: MANAGER+ only.

**Component tree**:
```
<BootstrapPreviewPage>
├── <HeaderSummary />                     # Industry name + counts (X depts + Y wf + Z KPI)
├── <PreviewGrid>
│   ├── <PreviewSection title="Phòng ban" entities=depts />     # checkbox uncheck cho TUỲ CHỌN
│   ├── <PreviewSection title="Workflow" entities=workflows />
│   ├── <PreviewSection title="KPI" entities=kpis />
│   └── <PreviewSection title="Data schema" entities=schemas /> # expand → column preview + sample download
├── <SkipOptionalToggle />
├── <DestructiveWarningBanner />          # "Sau khi tạo, không bootstrap lại được trừ khi force=true"
├── <ConfirmModal step={1 | 2}>            # NEW Phase 2.8 polish — 2-step
│   ├── <Modal1 title="Xác nhận hành động" />
│   └── <Modal2 title="Gõ tên doanh nghiệp" />  # type-to-confirm
└── <ActionFooter>                        # [← Library] [Tạo workspace config →]
```

**State**:
- Local: `selectedDeptSkips[]`, `confirmStep` (0 | 1 | 2), `typedEnterpriseName`.
- Server: `['bootstrap-preview', enterpriseId, industryId, deptSkips]` — invalidate khi deptSkips change.

**API**:
- `POST /enterprises/{id}/bootstrap-from-industry?dry_run=true` body `{ industry_id, dept_keys_to_skip[] }` — preview compute
- `POST /enterprises/{id}/bootstrap-from-industry?dry_run=false` — final destructive write (after both confirm modals)
- `GET /industry-data-schema-templates/{schema_id}/sample-file` — sample download per data schema

**States**:
- Loading dry-run: spinner "Đang chuẩn bị cấu hình..."
- Already bootstrapped: 409 từ BE → "Workspace của bạn đã bootstrap với ngành X. Muốn redo? Xác nhận destructive force=true."
- Permission: chỉ MANAGER+ thấy nút "Tạo workspace config"; VIEWER/OPERATOR redirect P2-31.
- Error (industry seed thiếu): "Ngành này chưa available, chọn ngành khác từ P2-31."
- Confirm modal 1/2: warning + explain destructive + [Hủy] / [Tiếp tục]. ESC = đóng.
- Confirm modal 2/2: gõ enterprise name match để unlock primary CTA. Backspace = clear, ESC = về modal 1.
- Sau confirm: full-page loader "Đang tạo config..." → success toast → redirect P2-03 Dashboard.

---

## Cross-cutting validation rules

Per `VALIDATION_RULES.md`. Tất cả form fields validated qua react-hook-form + zod. Inline error message từ `MESSAGE_DEFINITIONS.md` lookup theo error code.

**Common field constraints**:
- `enterprise_id`, `workflow_id`, etc. → UUID v4 pattern + path param validation
- `discount_pct`, `margin_pct` → NUMERIC(5,4) 0..1 range (CLAUDE.md K-9)
- VND amounts → integer ≥0, max 1 trillion VND
- Email → RFC 5322, max 254 chars
- VN phone → `+84` or `0` prefix, 9-10 digits after (vn_phone normalizer in BE mig 086)
- File upload → max 100MB per file, magic-byte verified per `MESSAGE_DEFINITIONS.md` SYS-ERR-006/007 mapping

---

## Permission claims reference

Per JWT `permissions[]` claim:

| Claim | Grants access to |
|---|---|
| `view_audit_log` | P2-21 AI Decision Log standalone |
| `view_observability` | P1-13 Platform Health (SRE only) |
| `manage_dlq` | SH-04 DLQ Console |
| `view_mcp` | SH-02 MCP Console (Studio analyst) |
| `review_guardrails` | SH-01 Guardrails Review |
| `platform_admin` | All P1 screens |
| `approve_workflow_promotion` | P2-27 Mode 2 "Promote B" button |

Default permissions per role:
- VIEWER: read-only on Business IA
- OPERATOR: + upload to inbox, mode 1
- ANALYST: + workflow customize advanced mode, model retrain
- MANAGER: + publish workflow, bulk user mgmt, bootstrap industry, dismiss insights permanently
- STUDIO_ANALYST (P3): cross-tenant scope per assigned enterprises

---

## Implementation phasing (suggested)

Phase 1 (1-2 sprint sau khi FE restructure resume):
- Shared / Layout / Auth / Error handling — week 1
- P2-31 + P2-32 + P2-02 (Industry-first bootstrap) — week 2
- P2-03 Dashboard + P2-04 Org — week 3

Phase 2:
- P2-11 Upload 2-mode + P2-15 Results context-aware — week 4
- P2-20 Insight Detail — week 5
- P2-26 Workflow Builder Simple mode only — week 6 (Advanced + Developer defer)

Phase 3:
- P2-27 Test Run mode (defer A/B Parallel-Run) — week 7
- P2-28 Discovery mode (defer Analyst view) — week 8

Total ~8 weeks for 11 priority + 2 NEW Phase 2.8 màn (Simple paths only).

---

## Open questions for FE team

1. **Component library choice**: shadcn/ui vs Mantine vs custom với Tailwind? Check `D:\Kaori Document\frontend template\` để align với anh's design system trước.
2. **State management**: Zustand vs Jotai cho local state across wizard steps (P2-02)? Recommendation: Zustand cho onboardingStore (predictable, devtools).
3. **Real-time updates** cho P2-15 run progress + P2-26 collab presence + P2-28 mining progress: poll 1-30s tuỳ tốc độ, hoặc WebSocket (defer Phase 3)?
4. **i18n loading strategy**: SSR per locale vs client-fetch on language switch?
5. **Test strategy**: Playwright E2E cho 11 màn priority (recommended) hoặc unit-only.

Resolve trong FE kickoff meeting trước khi implement.

---

*Document version 1.0 · 2026-05-20 EOD3 · sibling tới `feature-screens.html` + `workflow-builder-ux.html` + `feature-workflows.html`.*
