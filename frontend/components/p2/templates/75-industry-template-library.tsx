// @ts-nocheck — template wiring; tighten when proper component lib lands.
'use client';

// ============================================================================
// P2-31 — Industry Template Library
// ----------------------------------------------------------------------------
// Phase 2.8 NEW (Round 3, baseline 2026-05-21). ADR-0026 Industry Template
// 3-Tier Bootstrap. Catalog 8 ngành kinh doanh; 3 seeded (Retail / Finance /
// Generic SME) + 5 deferred Phase 3 (F&B / Logistics / Healthcare /
// Manufacturing / Education).
//
// Route:        /p2/templates/industries
// Permission:   VIEWER+ xem; MANAGER+ click "Bootstrap với ngành này".
// URD US-ID:    (mới — chưa formal US, link CR-0011)
// BE routes:
//   GET  /api/v1/industries
//   GET  /api/v1/industries/{id}
//   GET  /api/v1/enterprises/{id}/bootstrap-status
//   POST /api/v1/industries/{id}/notify-when-available
// ============================================================================

import React, { useState } from 'react';
import { Search, Building2, ChevronRight, BellRing, Loader2 } from 'lucide-react';

import {
  Button, Badge, ErrorBanner, api, cn,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';

// ─── Types mirror BE shapes ──────────────────────────────────────────

type IndustryStatus = 'active' | 'deferred';

interface IndustryCard {
  industry_id:           string;
  key:                   string;        // 'retail' / 'finance' / 'generic_sme' / ...
  icon:                  string;        // emoji
  name_en:               string;
  name_vi:               string;
  status:                IndustryStatus;
  department_count:      number;
  workflow_count:        number;
  kpi_count:             number;
  data_schema_count:     number;
  suggested_pricing_plan: string;       // 'PILOT' | 'ENT_BASIC' | 'ENT_MID' | 'ENT_MAX' | 'ENT_ROI'
  in_use_by_tenant:      boolean;       // computed per enterprise
}

interface IndustryDetail extends IndustryCard {
  departments:    Array<{ key: string; name_vi: string; recommendation_level: 'core' | 'suggested' | 'advanced' }>;
  workflows:      Array<{ key: string; name_vi: string; department_keys: string[]; recommendation_level: string }>;
  kpis:           Array<{ key: string; name_vi: string; primary: boolean; department_key: string | null }>;
  data_schemas:   Array<{ key: string; name_vi: string; sample_file_url: string }>;
}

// ─── Page component ──────────────────────────────────────────────────

export default function IndustryTemplateLibraryPage() {
  const [search, setSearch] = useState('');
  const [seededOnly, setSeededOnly] = useState(false);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [notifyForKey, setNotifyForKey] = useState<string | null>(null);

  // TODO P2-31-DATA: replace stub with useQuery hook.
  const industries: IndustryCard[] = []; // GET /industries
  const isLoading = false;
  const error: ProblemDetails | null = null;

  const filtered = industries.filter(i => {
    if (seededOnly && i.status !== 'active') return false;
    if (search && !i.name_vi.toLowerCase().includes(search.toLowerCase())
        && !i.name_en.toLowerCase().includes(search.toLowerCase())) return false;
    return true;
  });

  return (
    <div className="space-y-6">
      <PageHeader
        title="Industry Template Library"
        subtitle="Catalog 8 ngành kinh doanh — chọn ngành phù hợp với doanh nghiệp anh để bootstrap nhanh."
      />

      {/* Filter bar */}
      <div className="flex items-center gap-3 rounded-lg border bg-white px-4 py-3">
        <Search className="size-4 text-muted-foreground" />
        <input
          className="flex-1 bg-transparent outline-none text-sm"
          placeholder="Tìm theo tên ngành..."
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />
        <label className="flex items-center gap-2 text-sm">
          <input type="checkbox" checked={seededOnly} onChange={(e) => setSeededOnly(e.target.checked)} />
          Chỉ ngành sẵn sàng
        </label>
      </div>

      {/* Industry grid */}
      {error && <ErrorBanner message={error.detail ?? 'Không tải được catalog.'} />}
      {isLoading && (
        <div className="grid grid-cols-3 gap-4">
          {Array.from({ length: 8 }).map((_, i) => (
            <div key={i} className="h-40 animate-pulse rounded-lg bg-gray-100" />
          ))}
        </div>
      )}
      {!isLoading && filtered.length === 0 && (
        <div className="rounded-lg border border-dashed p-12 text-center text-muted-foreground">
          Không có ngành nào khớp bộ lọc.
        </div>
      )}
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
        {filtered.map(industry => (
          <IndustryCardView
            key={industry.industry_id}
            industry={industry}
            onClick={() => industry.status === 'active' ? setSelectedId(industry.industry_id) : setNotifyForKey(industry.key)}
          />
        ))}
      </div>

      {/* Detail drawer */}
      {selectedId && (
        <IndustryDetailDrawer
          industryId={selectedId}
          onClose={() => setSelectedId(null)}
        />
      )}

      {/* Notify form for deferred industry */}
      {notifyForKey && (
        <BootstrapNotifyDialog
          industryKey={notifyForKey}
          onClose={() => setNotifyForKey(null)}
        />
      )}
    </div>
  );
}

// ─── Subcomponents (stubs — flesh out per spec when wiring) ──────────

function IndustryCardView({ industry, onClick }: { industry: IndustryCard; onClick: () => void }) {
  const deferred = industry.status === 'deferred';
  return (
    <button
      onClick={onClick}
      className={cn(
        'flex flex-col items-start gap-3 rounded-lg border bg-white p-4 text-left transition hover:border-primary-gold',
        deferred && 'opacity-60'
      )}
    >
      <div className="flex w-full items-center justify-between">
        <span className="text-2xl">{industry.icon}</span>
        {industry.in_use_by_tenant && <Badge variant="default">Đang dùng</Badge>}
        {deferred && <Badge variant="secondary">Sắp có Phase 3</Badge>}
      </div>
      <div>
        <div className="font-medium">{industry.name_vi}</div>
        <div className="text-xs text-muted-foreground">{industry.name_en}</div>
      </div>
      <div className="text-xs text-muted-foreground">
        {industry.department_count} dept · {industry.workflow_count} wf · {industry.kpi_count} KPI
      </div>
      <Badge variant="outline">{industry.suggested_pricing_plan}</Badge>
    </button>
  );
}

function IndustryDetailDrawer({ industryId, onClose }: { industryId: string; onClose: () => void }) {
  // TODO P2-31-DATA: useQuery(['industry-detail', industryId])
  void industryId;
  return (
    <div className="fixed inset-y-0 right-0 w-full max-w-2xl border-l bg-white shadow-lg overflow-y-auto">
      <div className="flex items-center justify-between border-b px-6 py-4">
        <h2 className="text-lg font-medium">Chi tiết ngành</h2>
        <Button variant="ghost" onClick={onClose}>Đóng</Button>
      </div>
      <div className="space-y-6 px-6 py-4">
        <section>
          <h3 className="text-sm font-medium text-muted-foreground">Phòng ban</h3>
          <div className="mt-2 rounded border bg-gray-50 p-4 text-sm text-muted-foreground">[TODO: dept list]</div>
        </section>
        <section>
          <h3 className="text-sm font-medium text-muted-foreground">Workflow mẫu</h3>
          <div className="mt-2 rounded border bg-gray-50 p-4 text-sm text-muted-foreground">[TODO: workflow list]</div>
        </section>
        <section>
          <h3 className="text-sm font-medium text-muted-foreground">KPI</h3>
          <div className="mt-2 rounded border bg-gray-50 p-4 text-sm text-muted-foreground">[TODO: KPI list]</div>
        </section>
        <section>
          <h3 className="text-sm font-medium text-muted-foreground">Data schema</h3>
          <div className="mt-2 rounded border bg-gray-50 p-4 text-sm text-muted-foreground">[TODO: schema list]</div>
        </section>
        {/* TODO P2-31-PERM: gate "Bootstrap" CTA on MANAGER+ */}
        <Button>Bootstrap với ngành này <ChevronRight className="size-4" /></Button>
      </div>
    </div>
  );
}

function BootstrapNotifyDialog({ industryKey, onClose }: { industryKey: string; onClose: () => void }) {
  const [submitted, setSubmitted] = useState(false);
  // TODO P2-31-DATA: POST /industries/{key}/notify-when-available
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40">
      <div className="w-full max-w-md rounded-lg bg-white p-6 shadow-lg">
        <div className="flex items-center gap-2">
          <BellRing className="size-5 text-primary-gold" />
          <h3 className="text-lg font-medium">Đăng ký nhận thông báo</h3>
        </div>
        <p className="mt-2 text-sm text-muted-foreground">
          Ngành <code>{industryKey}</code> sẽ ra mắt Phase 3. Em thông báo khi sẵn sàng.
        </p>
        {!submitted ? (
          <div className="mt-4 flex justify-end gap-2">
            <Button variant="ghost" onClick={onClose}>Huỷ</Button>
            <Button onClick={() => setSubmitted(true)}>Đăng ký</Button>
          </div>
        ) : (
          <div className="mt-4 rounded bg-green-50 px-4 py-3 text-sm text-green-700">
            Đã ghi nhận. Em sẽ liên hệ khi ngành available.
            <div className="mt-2 flex justify-end">
              <Button variant="ghost" onClick={onClose}>Đóng</Button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
