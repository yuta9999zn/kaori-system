// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 59. /p2/workflows — Workflows Hub (F-065 🔵 Phase 2)
// ----------------------------------------------------------------------------
// Catalog workflow + lịch sử run gần nhất:
//   - 4 KPI tile (tổng workflow / đang chạy / lỗi 24h / chưa chạy 7 ngày).
//   - Grid workflow card với trạng thái, ETA, lần run cuối.
//   - Filter trigger type (cron/event/manual) + status (active/paused/draft).
//   - AI suggestion: "Workspace có 12 lần Pipeline trùng pattern — tự động hoá?"
//
// Phase 2 (F-065). Backend Phase 2 dùng Temporal.io 3-node cluster (CLAUDE.md
// §2). Wire `GET /api/v1/workflows` + `POST /api/v1/workflows/{id}/run`.
// ============================================================================

import React, { useEffect, useMemo, useState } from 'react';
import {
  Workflow, Plus, Search, Sparkles, ArrowRight, Clock,
  CheckCircle2, AlertTriangle, PlayCircle, PauseCircle,
  ChevronDown, Loader2, Cpu, Zap, ShieldCheck,
} from 'lucide-react';

import {
  Button, Badge, ErrorBanner, api, cn, type ProblemDetails,
} from '@/components/p2/foundation';
import { AppShell, PageHeader } from '@/components/p2/shell';

// ============================================================================
// Types
// ============================================================================

type Trigger = 'cron' | 'event' | 'manual';
type WorkflowStatus = 'active' | 'paused' | 'draft';
type RunStatus = 'success' | 'running' | 'failed' | null;

interface WorkflowRow {
  id:           string;
  name:         string;
  description:  string;
  trigger:      Trigger;
  trigger_meta: string;        // cron expr / event name / —
  status:       WorkflowStatus;
  steps_count:  number;
  last_run_at:  string | null;
  last_run_status: RunStatus;
  next_run_at:  string | null;
}

const TRIGGER_META: Record<Trigger, { label: string; icon: any }> = {
  cron:    { label: 'Cron',    icon: Clock },
  event:   { label: 'Event',   icon: Zap },
  manual:  { label: 'Thủ công', icon: PlayCircle },
};

const STATUS_META: Record<WorkflowStatus, { label: string; variant: 'success' | 'default' | 'warning' }> = {
  active: { label: 'Đang chạy', variant: 'success' },
  paused: { label: 'Tạm dừng',  variant: 'warning' },
  draft:  { label: 'Bản nháp',  variant: 'default' },
};

const MOCK_WORKFLOWS: WorkflowRow[] = [
  { id: 'wf_001', name: 'Auto-cleanse weekly Bronze',           description: 'Mỗi Chủ nhật 23:00 — chạy cleaning rule mới nhất trên Bronze tuần.',  trigger: 'cron',   trigger_meta: '0 23 * * 0',          status: 'active', steps_count: 5, last_run_at: '2026-04-28T23:00:00+07:00', last_run_status: 'success', next_run_at: '2026-05-05T23:00:00+07:00' },
  { id: 'wf_002', name: 'Insight digest hằng ngày',             description: 'Tổng hợp insight 24h gần nhất + email cho MANAGER.',                  trigger: 'cron',   trigger_meta: '0 8 * * *',           status: 'active', steps_count: 3, last_run_at: '2026-05-01T08:00:00+07:00', last_run_status: 'success', next_run_at: '2026-05-02T08:00:00+07:00' },
  { id: 'wf_003', name: 'Retrigger pipeline khi schema thay đổi', description: 'Khi schema Bronze thay đổi, chạy lại pipeline downstream.',         trigger: 'event',  trigger_meta: 'kaori.schema.changed', status: 'active', steps_count: 4, last_run_at: '2026-04-30T14:32:00+07:00', last_run_status: 'failed',  next_run_at: null },
  { id: 'wf_004', name: 'Quota alert 80% / 95%',                description: 'Cảnh báo email khi sắp chạm trần quota tháng (K-11).',                trigger: 'event',  trigger_meta: 'kaori.billing.threshold', status: 'active', steps_count: 2, last_run_at: '2026-04-30T08:00:00+07:00', last_run_status: 'success', next_run_at: null },
  { id: 'wf_005', name: 'Backfill Gold dataset cuối tháng',     description: 'Tính lại metric Gold cho dataset doanh thu mỗi cuối tháng.',          trigger: 'cron',   trigger_meta: '0 2 1 * *',           status: 'paused', steps_count: 6, last_run_at: '2026-04-01T02:00:00+07:00', last_run_status: 'success', next_run_at: null },
  { id: 'wf_006', name: 'Onboarding workflow khi user mời vào',   description: 'Gửi welcome email + tạo dashboard mặc định.',                          trigger: 'event',  trigger_meta: 'kaori.user.invited',   status: 'draft',  steps_count: 4, last_run_at: null,                          last_run_status: null,      next_run_at: null },
];

// ============================================================================
// Page
// ============================================================================

export default function WorkflowsHubPage() {
  const [workflows, setWorkflows] = useState<WorkflowRow[]>([]);
  const [loading, setLoading] = useState(true);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);

  const [search, setSearch] = useState('');
  const [triggerFilter, setTriggerFilter] = useState<'all' | Trigger>('all');
  const [statusFilter, setStatusFilter] = useState<'all' | WorkflowStatus>('all');

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const data = await api<{ items: WorkflowRow[] }>('/api/v1/workflows?limit=200');
        if (!cancelled) setWorkflows(data.items ?? []);
      } catch (e: any) {
        if (!cancelled) {
          setProblem(e);
          setWorkflows(MOCK_WORKFLOWS);
        }
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => { cancelled = true; };
  }, []);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return workflows.filter((w) => {
      if (triggerFilter !== 'all' && w.trigger !== triggerFilter) return false;
      if (statusFilter !== 'all' && w.status !== statusFilter) return false;
      if (q && !w.name.toLowerCase().includes(q) && !w.description.toLowerCase().includes(q)) return false;
      return true;
    });
  }, [workflows, search, triggerFilter, statusFilter]);

  const stats = useMemo(() => {
    const sevenDaysAgo = new Date();
    sevenDaysAgo.setDate(sevenDaysAgo.getDate() - 7);
    return {
      total:    workflows.length,
      active:   workflows.filter((w) => w.status === 'active').length,
      failed24: workflows.filter((w) => w.last_run_status === 'failed' && w.last_run_at && (Date.now() - +new Date(w.last_run_at)) < 86_400_000).length,
      stale:    workflows.filter((w) => w.last_run_at && new Date(w.last_run_at) < sevenDaysAgo && w.status === 'active').length,
    };
  }, [workflows]);

  return (
    <AppShell currentPath="/p2/workflows">
      <PageHeader
        title="Workflow"
        description="Tự động hoá tác vụ định kỳ + event-driven. Backend chạy trên Temporal.io (Phase 2)."
        actions={
          <>
            <Badge variant="info">Phase 2 · F-065</Badge>
            <a href="/p2/workflows/new"><Button variant="primary" size="md"><Plus className="w-4 h-4 mr-2" /> Tạo workflow</Button></a>
          </>
        }
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1400px] mx-auto space-y-6">
        {problem && (
          <ErrorBanner
            problem={{
              ...problem,
              title:  'Đang dùng dữ liệu mẫu',
              detail: `${problem.title}${problem.detail ? ' — ' + problem.detail : ''}. Hiển thị fixture cho tới khi /api/v1/workflows sẵn sàng.`,
            }}
          />
        )}

        {/* KPI tiles */}
        <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
          <StatTile label="Tổng workflow" value={stats.total} icon={Workflow} tone="text-[var(--text-primary)]" />
          <StatTile label="Đang chạy"     value={stats.active} icon={CheckCircle2} tone="text-[var(--state-success)]" />
          <StatTile label="Lỗi 24h"       value={stats.failed24} icon={AlertTriangle} tone="text-[var(--state-error)]" />
          <StatTile label="Chưa chạy 7 ngày" value={stats.stale} icon={Clock} tone="text-[var(--state-warning)]" />
        </div>

        {/* AI suggestion */}
        <SuggestionBanner />

        {/* Toolbar */}
        <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-3 flex flex-col lg:flex-row items-stretch lg:items-center gap-3 shadow-soft-sm">
          <div className="relative flex-1 min-w-[200px]">
            <Search className="w-4 h-4 text-[var(--text-secondary)] absolute left-3 top-1/2 -translate-y-1/2" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Tìm workflow theo tên/mô tả..."
              className="w-full pl-9 pr-3 py-2 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-sm placeholder:text-[var(--text-secondary)]/60 focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 focus:border-[var(--primary-gold)] transition-all"
            />
          </div>
          <FilterPill label="Trigger" value={triggerFilter} onChange={setTriggerFilter} options={[
            { value: 'all',    label: 'Tất cả' },
            { value: 'cron',   label: 'Cron' },
            { value: 'event',  label: 'Event' },
            { value: 'manual', label: 'Thủ công' },
          ]} />
          <FilterPill label="Trạng thái" value={statusFilter} onChange={setStatusFilter} options={[
            { value: 'all',    label: 'Tất cả' },
            { value: 'active', label: 'Đang chạy' },
            { value: 'paused', label: 'Tạm dừng' },
            { value: 'draft',  label: 'Bản nháp' },
          ]} />
        </div>

        {/* Grid */}
        {loading ? (
          <div className="flex items-center justify-center py-16 text-[var(--text-secondary)]">
            <Loader2 className="w-5 h-5 animate-spin mr-2" /> Đang tải workflow...
          </div>
        ) : filtered.length === 0 ? (
          <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom py-16 text-center">
            <Workflow className="w-12 h-12 mx-auto text-[var(--text-secondary)]/40 mb-3" />
            <p className="text-sm text-[var(--text-secondary)]">Không có workflow nào khớp bộ lọc.</p>
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {filtered.map((w) => <WorkflowCard key={w.id} wf={w} />)}
          </div>
        )}

        <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Mỗi run của workflow ghi vào <span className="font-mono">decision_audit_log</span> (K-6) + Kafka topic
            <span className="font-mono"> kaori.pipeline.events</span>. Failure tự động retry 5 lần (1s→2s→4s→8s→16s) trước khi đẩy DLQ.
          </p>
        </div>
      </div>
    </AppShell>
  );
}

// ============================================================================
// Sub-components
// ============================================================================

function StatTile({
  label, value, icon: Icon, tone,
}: { label: string; value: number; icon: any; tone: string }) {
  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm">
      <div className="flex items-center justify-between mb-2">
        <span className="text-[11px] uppercase tracking-wider font-medium text-[var(--text-secondary)]">{label}</span>
        <Icon className={cn('w-5 h-5', tone)} />
      </div>
      <p className="font-serif text-3xl text-[var(--text-primary)]">{value}</p>
    </div>
  );
}

function FilterPill({
  label, value, onChange, options,
}: { label: string; value: string; onChange: (v: any) => void; options: { value: string; label: string }[] }) {
  return (
    <div className="relative">
      <select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="appearance-none h-9 pl-3 pr-9 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs font-medium text-[var(--text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 cursor-pointer hover:bg-[var(--bg-card)]"
      >
        {options.map((o) => <option key={o.value} value={o.value}>{label}: {o.label}</option>)}
      </select>
      <ChevronDown className="w-3.5 h-3.5 text-[var(--text-secondary)] absolute right-2 top-1/2 -translate-y-1/2 pointer-events-none" />
    </div>
  );
}

function SuggestionBanner() {
  return (
    <div className="bg-gradient-to-br from-[var(--primary-gold)]/10 to-[var(--bg-card)] border border-[var(--primary-gold)]/30 rounded-lg-custom p-5 shadow-soft-sm">
      <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
        <div className="flex items-start gap-3">
          <div className="w-10 h-10 rounded-md-custom bg-[var(--primary-gold)]/15 flex items-center justify-center shrink-0">
            <Sparkles className="w-5 h-5 text-[var(--primary-gold-dark)]" />
          </div>
          <div>
            <h3 className="font-serif text-base text-[var(--text-primary)]">Đề xuất tự động hoá</h3>
            <p className="text-xs text-[var(--text-secondary)] mt-1 leading-relaxed max-w-2xl">
              Kaori phát hiện 12 lần pipeline cùng pattern (upload → cleansing rule X → analyze framework Y) trong 30 ngày qua.
              Cân nhắc tạo workflow để tự động hoá.
            </p>
          </div>
        </div>
        <a href="/p2/workflows/new?suggestion=pipeline-pattern">
          <Button variant="primary" size="sm">
            Xem đề xuất <ArrowRight className="w-3.5 h-3.5 ml-1.5" />
          </Button>
        </a>
      </div>
    </div>
  );
}

function WorkflowCard({ wf: w }: { wf: WorkflowRow }) {
  const trig = TRIGGER_META[w.trigger];
  const TrigIcon = trig.icon;
  const stt = STATUS_META[w.status];

  return (
    <a
      href={`/p2/workflows/${w.id}`}
      className="group block bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] hover:border-[var(--primary-gold)]/50 hover:shadow-soft-md transition-all p-5"
    >
      <div className="flex items-start justify-between gap-2 mb-3">
        <div className="w-10 h-10 rounded-md-custom bg-[var(--primary-gold)]/10 flex items-center justify-center shrink-0">
          <Workflow className="w-5 h-5 text-[var(--primary-gold-dark)]" />
        </div>
        <Badge variant={stt.variant}>{stt.label}</Badge>
      </div>

      <h3 className="font-serif text-base text-[var(--text-primary)] group-hover:text-[var(--primary-gold-dark)] transition-colors line-clamp-1">{w.name}</h3>
      <p className="text-xs text-[var(--text-secondary)] mt-1 leading-relaxed line-clamp-2">{w.description}</p>

      <div className="mt-3 pt-3 border-t border-[var(--border-color)]/60 space-y-1.5">
        <div className="flex items-center justify-between text-[11px] text-[var(--text-secondary)]">
          <span className="inline-flex items-center gap-1">
            <TrigIcon className="w-3 h-3" /> {trig.label}
          </span>
          <span className="font-mono truncate ml-2">{w.trigger_meta || '—'}</span>
        </div>
        <div className="flex items-center justify-between text-[11px] text-[var(--text-secondary)]">
          <span className="inline-flex items-center gap-1">
            <Cpu className="w-3 h-3" /> {w.steps_count} bước
          </span>
          {w.last_run_at && (
            <span className={cn('inline-flex items-center gap-1',
              w.last_run_status === 'failed' ? 'text-[var(--state-error)]' :
              w.last_run_status === 'success' ? 'text-[var(--state-success)]' :
              'text-[var(--text-secondary)]',
            )}>
              {w.last_run_status === 'failed'  && <AlertTriangle className="w-3 h-3" />}
              {w.last_run_status === 'success' && <CheckCircle2 className="w-3 h-3" />}
              {w.last_run_status === 'running' && <Loader2 className="w-3 h-3 animate-spin" />}
              {new Date(w.last_run_at).toLocaleString('vi-VN', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' })}
            </span>
          )}
        </div>
      </div>

      <div className="mt-3 inline-flex items-center text-xs font-medium text-[var(--primary-gold-dark)] group-hover:translate-x-0.5 transition-transform">
        Mở workflow <ArrowRight className="w-3 h-3 ml-1" />
      </div>
    </a>
  );
}
