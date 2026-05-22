// @ts-nocheck — template wiring; tighten when proper component lib lands.
'use client';

// ============================================================================
// P2-32 — Bootstrap Preview (dry-run before commit)
// ----------------------------------------------------------------------------
// Phase 2.8 NEW. ADR-0026 Industry Template 3-Tier Bootstrap step 2/2.
// Khách xem trước CHÍNH XÁC những gì hệ thống sẽ tạo trước khi confirm.
// 2-step type-to-confirm gate (anh's pattern, mirrors workspace destruction).
//
// Route:        /p2/onboarding/bootstrap-preview
// Permission:   MANAGER+ only.
// URD US-ID:    US-A3 (extension)
// BE routes:
//   POST /api/v1/enterprises/{id}/bootstrap-from-industry?dry_run=true
//        body { industry_id, dept_keys_to_skip[] }
//   POST /api/v1/enterprises/{id}/bootstrap-from-industry?dry_run=false  (final)
//   GET  /api/v1/industry-data-schema-templates/{schema_id}/sample-file
// ============================================================================

import React, { useState, useMemo } from 'react';
import { AlertTriangle, FolderTree, Workflow, BarChart3, Database, Download } from 'lucide-react';

import {
  Button, Badge, ErrorBanner, Input, api, cn,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';

// ─── Types mirror BE shapes ──────────────────────────────────────────

interface PreviewEntity {
  key:                  string;
  name_vi:              string;
  recommendation_level: 'core' | 'suggested' | 'advanced';
  required:             boolean;       // false = TUỲ CHỌN; checkbox unchecks
  depends_on:           string[];      // dept_keys for workflows/kpis
}

interface PreviewBundle {
  industry_id:   string;
  industry_name: string;
  depts:         PreviewEntity[];
  workflows:     PreviewEntity[];
  kpis:          PreviewEntity[];
  schemas:       PreviewEntity[];
}

// ─── Page component ──────────────────────────────────────────────────

export default function BootstrapPreviewPage() {
  // TODO P2-32-DATA: read industry_id from query param + useQuery dry-run preview.
  const preview: PreviewBundle | null = null;
  const isLoading = false;
  const error: ProblemDetails | null = null;

  const [selectedSkips, setSelectedSkips] = useState<Set<string>>(new Set());
  const [confirmStep, setConfirmStep] = useState<0 | 1 | 2>(0);
  const [typedName, setTypedName] = useState('');

  const toggleSkip = (key: string) =>
    setSelectedSkips(prev => {
      const next = new Set(prev);
      next.has(key) ? next.delete(key) : next.add(key);
      return next;
    });

  if (isLoading) return <div className="h-64 animate-pulse rounded bg-gray-100" />;
  if (error) return <ErrorBanner message={error.detail ?? 'Không tải được preview.'} />;
  if (!preview) return <div className="rounded border border-dashed p-12 text-center">Đang tải bootstrap preview...</div>;

  const skipCount = selectedSkips.size;

  return (
    <div className="space-y-6">
      <PageHeader
        title="Bootstrap Preview"
        subtitle={`Industry: ${preview.industry_name} — xem trước hệ thống sẽ tạo gì cho doanh nghiệp anh.`}
      />

      {/* Header summary */}
      <div className="rounded-lg border bg-white p-4">
        <div className="flex flex-wrap gap-6 text-sm">
          <div><FolderTree className="inline size-4" /> <strong>{preview.depts.length}</strong> phòng ban</div>
          <div><Workflow className="inline size-4" /> <strong>{preview.workflows.length}</strong> workflow</div>
          <div><BarChart3 className="inline size-4" /> <strong>{preview.kpis.length}</strong> KPI</div>
          <div><Database className="inline size-4" /> <strong>{preview.schemas.length}</strong> data schema</div>
        </div>
      </div>

      {/* Destructive banner */}
      <div className="flex gap-3 rounded-lg border border-amber-200 bg-amber-50 p-4 text-sm">
        <AlertTriangle className="size-5 shrink-0 text-amber-600" />
        <div>
          <div className="font-medium text-amber-900">Lưu ý không thể hoàn tác</div>
          <div className="text-amber-800">
            Sau khi tạo, không thể bootstrap lại trừ khi <code>force=true</code> (admin only).
            Toàn bộ workflow + KPI + schema sẽ được khởi tạo cho tenant.
          </div>
        </div>
      </div>

      {/* 4-panel preview grid */}
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <PreviewPanel title="Phòng ban" icon={<FolderTree className="size-4" />}
          entities={preview.depts} selectedSkips={selectedSkips} toggleSkip={toggleSkip} canSkip />
        <PreviewPanel title="Workflow mẫu" icon={<Workflow className="size-4" />}
          entities={preview.workflows} selectedSkips={selectedSkips} toggleSkip={toggleSkip} />
        <PreviewPanel title="KPI" icon={<BarChart3 className="size-4" />}
          entities={preview.kpis} selectedSkips={selectedSkips} toggleSkip={toggleSkip} />
        <PreviewPanel title="Data schema" icon={<Database className="size-4" />}
          entities={preview.schemas} selectedSkips={selectedSkips} toggleSkip={toggleSkip} hasDownload />
      </div>

      {/* Action footer */}
      <div className="sticky bottom-0 -mx-6 border-t bg-white px-6 py-4 shadow-lg">
        <div className="flex items-center justify-between">
          <div className="text-sm text-muted-foreground">
            {skipCount > 0 ? `${skipCount} mục đã bỏ chọn` : 'Bootstrap với cấu hình mặc định'}
          </div>
          <Button onClick={() => setConfirmStep(1)}>Tiếp tục → Confirm</Button>
        </div>
      </div>

      {/* 2-step confirm modal */}
      {confirmStep === 1 && (
        <ConfirmModalStep1
          onCancel={() => setConfirmStep(0)}
          onNext={() => setConfirmStep(2)}
        />
      )}
      {confirmStep === 2 && (
        <ConfirmModalStep2
          enterpriseName={preview.industry_name}  // TODO: actual enterprise name from tenant context
          typedName={typedName}
          onTypedNameChange={setTypedName}
          onCancel={() => setConfirmStep(0)}
          onConfirm={() => {
            // TODO P2-32-DATA: POST .../?dry_run=false
            // On 409 already-bootstrapped → show modal "đã bootstrap rồi"
            // On success → redirect to /p2 (P2-03 dashboard)
          }}
        />
      )}
    </div>
  );
}

// ─── Subcomponents ───────────────────────────────────────────────────

function PreviewPanel({
  title, icon, entities, selectedSkips, toggleSkip, canSkip = false, hasDownload = false,
}: {
  title: string; icon: React.ReactNode; entities: PreviewEntity[];
  selectedSkips: Set<string>; toggleSkip: (k: string) => void;
  canSkip?: boolean; hasDownload?: boolean;
}) {
  return (
    <div className="rounded-lg border bg-white">
      <div className="flex items-center gap-2 border-b px-4 py-3">
        {icon}
        <span className="font-medium">{title}</span>
        <Badge variant="outline">{entities.length}</Badge>
      </div>
      <ul className="divide-y">
        {entities.map(e => {
          const skipped = selectedSkips.has(e.key);
          return (
            <li key={e.key} className={cn('flex items-center justify-between px-4 py-2', skipped && 'opacity-50')}>
              <div className="flex items-center gap-2">
                {canSkip && !e.required && (
                  <input type="checkbox" checked={!skipped} onChange={() => toggleSkip(e.key)} />
                )}
                <span className="text-sm">{e.name_vi}</span>
                <Badge variant={e.recommendation_level === 'core' ? 'default' : 'outline'}>
                  {e.recommendation_level}
                </Badge>
              </div>
              {hasDownload && (
                <Button variant="ghost" size="sm">
                  <Download className="size-4" />
                </Button>
              )}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

function ConfirmModalStep1({ onCancel, onNext }: { onCancel: () => void; onNext: () => void }) {
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40">
      <div className="w-full max-w-md rounded-lg bg-white p-6 shadow-lg">
        <h3 className="text-lg font-medium">Xác nhận hành động</h3>
        <p className="mt-2 text-sm text-muted-foreground">
          Bước 1/2 — Em sẽ tạo toàn bộ phòng ban + workflow + KPI + schema cho doanh nghiệp anh.
          Hành động này không thể hoàn tác. Tiếp tục?
        </p>
        <div className="mt-6 flex justify-end gap-2">
          <Button variant="ghost" onClick={onCancel}>Huỷ (ESC)</Button>
          <Button onClick={onNext}>Tiếp →</Button>
        </div>
      </div>
    </div>
  );
}

function ConfirmModalStep2({
  enterpriseName, typedName, onTypedNameChange, onCancel, onConfirm,
}: {
  enterpriseName: string; typedName: string;
  onTypedNameChange: (v: string) => void;
  onCancel: () => void; onConfirm: () => void;
}) {
  const match = typedName.trim() === enterpriseName.trim();
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40">
      <div className="w-full max-w-md rounded-lg bg-white p-6 shadow-lg">
        <h3 className="text-lg font-medium">Gõ tên doanh nghiệp</h3>
        <p className="mt-2 text-sm text-muted-foreground">
          Bước 2/2 — Gõ chính xác tên doanh nghiệp <strong>{enterpriseName}</strong> để xác nhận.
        </p>
        <Input
          className="mt-4"
          value={typedName}
          onChange={(e) => onTypedNameChange(e.target.value)}
          placeholder={enterpriseName}
        />
        <div className="mt-6 flex justify-end gap-2">
          <Button variant="ghost" onClick={onCancel}>Huỷ</Button>
          <Button disabled={!match} onClick={onConfirm}>Xác nhận Bootstrap</Button>
        </div>
      </div>
    </div>
  );
}
