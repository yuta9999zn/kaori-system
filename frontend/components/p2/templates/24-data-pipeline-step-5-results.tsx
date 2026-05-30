// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 24. /p2/pipelines/{id}/step-5-results — Step 5 Results Dashboard (F-021)
// ----------------------------------------------------------------------------
// GET /api/v1/analytics/runs/:id  → ChartBlock[] payload
//
// ChartBlock[] payload (CLAUDE.md §5):
//   { type: 'chart',          chart_kind: 'bar'|'line'|..., data, x, y }
//   { type: 'stats',          kpis: [{ name, value, trend_pct, ... }] }
//   { type: 'narrative',      text, confidence }
//   { type: 'table',          columns, rows }
//   { type: 'recommendation', actions: [...] }
//
// Render is client-side via chart-registry (F-027). No /charts/render endpoint.
// CSV export uses fetch+Blob (no JWT in URL — Sprint 7 PR A).
// ============================================================================

import React, { useState, useEffect, useRef } from 'react';
import { useParams, useSearchParams } from 'next/navigation';
import {
  ChevronLeft, Sparkles, Download, Share2, Lightbulb, AlertCircle,
  CheckCircle2, ShieldCheck, Globe, Lock, Loader2,
} from 'lucide-react';

import {
  Button, Badge, ErrorBanner, cn,
  api, formatVND,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { WizardStepper, PIPELINE_STATUS_BADGE, type PipelineStatus } from '@/components/p2/foundation-wizard';
import FlexibleChart from '@/components/charts/FlexibleChart';

interface ChartBlock {
  type: 'chart' | 'stats' | 'narrative' | 'table' | 'recommendation';
  title?:        string;
  chart_kind?:   'bar' | 'line' | 'pie' | 'scatter' | 'time_series' | 'area';
  data?:         any;
  kpis?:         Array<{ name: string; value: string; trend_pct?: number; trend_is_good?: boolean }>;
  text?:         string;
  confidence?:   number;
  degraded?:     boolean;   // narrative: LLM unavailable → text is a graceful notice, not an insight
  reason?:       string;    // why it degraded (timeout / provider down) — diagnostic only
  provider?:     string;
  columns?:      string[];
  rows?:         any[][];
  actions?:      Array<{ title: string; description: string; impact_vnd?: number }>;
}

interface AnalysisRun {
  id:                string;
  status:            PipelineStatus;
  consent_external:  boolean;
  template_ids:      string[];
  blocks:            ChartBlock[];
  decision_audit_log_id?: string;
  finished_at?:      string;
}

export default function PipelineStep5Results() {
  const params = useParams<{ id: string }>();
  const search = useSearchParams();
  const pipelineId = params?.id ?? '';
  const runId = search?.get('run_id') ?? pipelineId;

  const [run,     setRun]     = useState<AnalysisRun | null>(null);
  const [loading, setLoading] = useState(true);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);
  const [exporting, setExporting] = useState(false);
  const [staleFinalizer, setStaleFinalizer] = useState(false);
  const startRef = useRef<number>(Date.now());

  async function load() {
    setLoading(true);
    setProblem(null);
    try {
      // Real BE: GET /analytics/runs/{id} → {id, run_id, templates, status,
      // overview, completed_at, template_results:[{status, results_payload}]}.
      // Flatten each template's results_payload.blocks into ChartBlock[].
      const raw = await api<any>(`/api/v1/analytics/runs/${runId}`);
      const be = String(raw.status || '');
      const trs = raw.template_results ?? [];

      // Best-effort: if every template has settled (done/failed) but the
      // run-level status hasn't flipped after 60s (finalizer lag), render the
      // results anyway with a warning rather than spin forever. The BE
      // finalizer fix makes this rare — this is the belt-and-suspenders.
      const allSettled = trs.length > 0 &&
        trs.every((t: any) => ['done', 'failed'].includes(String(t.status)));
      const lagged = (be === 'running' || be === 'queued' || be === '') &&
        allSettled && (Date.now() - startRef.current > 60_000);
      setStaleFinalizer(lagged);

      // NB: terminal status is 'analysis_complete' (PipelineStatus) — mapping
      // BE 'done' to 'completed' here was a bug: PIPELINE_STATUS_BADGE has no
      // 'completed' key, so the badge crashed and the export buttons / done
      // header never showed once the run finished.
      const status = (be === 'done' || be === 'analysis_complete' || be === 'completed' || lagged)
                       ? 'analysis_complete'
                   : be === 'failed' ? 'failed'
                   : 'analyzing';   // queued/running → keep polling
      const blocks: ChartBlock[] = trs.flatMap((tr: any) => {
        let p = tr.results_payload;
        if (typeof p === 'string') { try { p = JSON.parse(p); } catch { p = {}; } }
        return (p && p.blocks) ? p.blocks : [];
      });
      setRun({
        id:               raw.id ?? runId,
        status,
        consent_external: false,
        template_ids:     raw.templates ?? [],
        blocks,
        finished_at:      raw.completed_at ?? undefined,
      });
    } catch (err: any) {
      setProblem(err);
    } finally {
      setLoading(false);
    }
  }
  // Reset 60s đồng hồ + tắt warning cũ khi đổi runId (SPA navigation giữa
  // các run); nếu không reset, run mới bị thừa hưởng đồng hồ của run cũ →
  // staleFinalizer bật sớm dù run mới chỉ vừa poll vài giây.
  useEffect(() => {
    if (!runId) return;
    startRef.current = Date.now();
    setStaleFinalizer(false);
    load();
  }, [runId]);

  // Poll while still analyzing
  useEffect(() => {
    if (run?.status !== 'analyzing') return;
    const t = setInterval(load, 5000);
    return () => clearInterval(t);
  }, [run?.status]);

  async function exportCsv() {
    setExporting(true);
    try {
      // Sprint 7 PR A: fetch + Blob — never put JWT in URL
      const res = await fetch(`/api/v1/analytics/runs/${runId}/export.csv`, {
        headers: { Authorization: `Bearer ${window.localStorage.getItem('kaori.access_token') ?? ''}` },
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const blob = await res.blob();
      const url  = URL.createObjectURL(blob);
      const a    = document.createElement('a');
      a.href     = url;
      a.download = `analysis-${runId}.csv`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err: any) {
      setProblem({ title: 'Xuất CSV thất bại', detail: String(err?.message ?? err) });
    } finally {
      setExporting(false);
    }
  }

  return (
    <>
      <PageHeader
        title="Kết quả phân tích"
        description="Bước 5 / 5 — dashboard insight + biểu đồ + khuyến nghị hành động."
        actions={
          run && run.status === 'analysis_complete' ? (
            <>
              <Button variant="secondary" onClick={exportCsv} isLoading={exporting}>
                <Download className="w-4 h-4 mr-2" />
                Xuất CSV
              </Button>
              <Button variant="secondary" onClick={() => navigator.clipboard.writeText(window.location.href)}>
                <Share2 className="w-4 h-4 mr-2" />
                Chia sẻ link
              </Button>
            </>
          ) : null
        }
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1400px] mx-auto space-y-6">
        <WizardStepper current={5} pipelineId={pipelineId} />

        <ErrorBanner problem={problem} />

        {staleFinalizer && (
          <div className="rounded-md-custom bg-[var(--state-warning)]/10 border border-[var(--state-warning)]/30 p-3 flex items-start gap-3">
            <AlertCircle className="w-4 h-4 text-[var(--state-warning)] shrink-0 mt-0.5" />
            <p className="text-sm text-[#9E814D]">
              Các phân tích đã chạy xong và kết quả hiển thị bên dưới, nhưng hệ thống chưa kịp đánh dấu
              "hoàn tất". Đây là kết quả thật — bạn có thể tải lại trang sau ít phút nếu trạng thái chưa cập nhật.
            </p>
          </div>
        )}

        {run && (
          <div className="flex items-start gap-4 p-4 rounded-lg-custom bg-[var(--bg-card)] border border-[var(--border-color)] shadow-soft-sm">
            <div className={cn(
              'w-12 h-12 rounded-full flex items-center justify-center shrink-0',
              run.status === 'analysis_complete' ? 'bg-[var(--state-success)]/15 text-[var(--state-success)]'
              : run.status === 'failed'           ? 'bg-[var(--state-error)]/15 text-[var(--state-error)]'
              : 'bg-[var(--state-warning)]/15 text-[var(--state-warning)]',
            )}>
              {run.status === 'analysis_complete' ? <CheckCircle2 className="w-6 h-6" />
                : run.status === 'failed'         ? <AlertCircle  className="w-6 h-6" />
                : <Loader2 className="w-6 h-6 animate-spin" />}
            </div>
            <div className="flex-1 min-w-0">
              <div className="flex items-center gap-2 flex-wrap">
                <Badge variant={PIPELINE_STATUS_BADGE[run.status].variant}>
                  {PIPELINE_STATUS_BADGE[run.status].label}
                </Badge>
                <Badge variant={run.consent_external ? 'warning' : 'success'}>
                  {run.consent_external ? <><Globe className="w-3 h-3 mr-1 inline" /> AI bên ngoài</> : <><Lock className="w-3 h-3 mr-1 inline" /> Qwen nội bộ</>}
                </Badge>
                {run.template_ids.length > 0 && (
                  <span className="text-xs text-[var(--text-secondary)]">
                    {run.template_ids.length} template
                  </span>
                )}
              </div>
              {run.status === 'analyzing' && (
                <p className="text-sm text-[var(--text-secondary)] mt-2">
                  Đang chạy... Trang sẽ tự cập nhật mỗi 5 giây.
                </p>
              )}
              {run.status === 'analysis_complete' && run.finished_at && (
                <p className="text-xs text-[var(--text-secondary)] mt-1">
                  Hoàn tất: {run.finished_at}
                  {run.decision_audit_log_id && (
                    <> · <a href={`/p2/decisions/${run.decision_audit_log_id}`} className="text-[var(--primary-gold-dark)] underline">Xem audit log</a></>
                  )}
                </p>
              )}
            </div>
          </div>
        )}

        {loading && !run ? (
          <div className="space-y-4">
            {[1,2,3].map((i) => <div key={i} className="h-64 rounded-lg-custom bg-[var(--bg-card)] border border-[var(--border-color)] animate-pulse" />)}
          </div>
        ) : run?.blocks && run.blocks.length > 0 ? (
          <div className="space-y-6">
            {run.blocks.map((b, idx) => <BlockRenderer key={idx} block={b} />)}
          </div>
        ) : run?.status === 'analysis_complete' ? (
          <div className="p-12 text-center text-[var(--text-secondary)] bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)]">
            Pipeline hoàn tất nhưng không có block kết quả nào. Vui lòng liên hệ hỗ trợ.
          </div>
        ) : null}

        <div className="flex items-start gap-3 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Biểu đồ render <span className="font-medium text-[var(--text-primary)]">client-side</span> qua chart-registry (F-027) —
            không có endpoint /charts/render. CSV export dùng fetch + Blob, không leak JWT trong URL (Sprint 7 PR A).
          </p>
        </div>

        <div className="flex items-center justify-between">
          <Button
            variant="secondary"
            onClick={() => (window.location.href = `/p2/pipelines/${pipelineId}/step-4-analyze`)}
          >
            <ChevronLeft className="w-4 h-4 mr-1" />
            Quay lại Bước 4
          </Button>
          <Button onClick={() => (window.location.href = '/p2/pipelines')}>
            Về danh sách pipeline
          </Button>
        </div>
      </div>
    </>
  );
}

// ----------------------------------------------------------------------------
// Block renderers
// ----------------------------------------------------------------------------

function BlockRenderer({ block: b }: { block: ChartBlock }) {
  // BE emits 'stats_card' (a {key: value} summary object); the older FE vocab
  // only knew 'stats' (a kpis[] array). Handle both so the summary metrics
  // (total_rows / numeric_columns / null_rate, trend, etc.) actually render.
  if (b.type === 'stats' || b.type === 'stats_card') return <StatsBlock block={b} />;
  if (b.type === 'chart')          return <ChartBlockCard      block={b} />;
  if (b.type === 'narrative')      return <NarrativeBlock      block={b} />;
  if (b.type === 'table')          return <TableBlock          block={b} />;
  if (b.type === 'recommendation') return <RecommendationBlock block={b} />;
  return null;
}

// Friendly VN labels for the common BE stats_card keys; unknown keys show raw.
const STAT_LABEL: Record<string, string> = {
  total_rows: 'Số dòng', numeric_columns: 'Cột số', null_rate: 'Tỷ lệ trống',
  trend: 'Xu hướng', slope_per_period: 'Độ dốc/kỳ', periods_analysed: 'Số kỳ',
  forecast_horizon_days: 'Dự báo (ngày)', q1: 'Q1', median: 'Trung vị', q3: 'Q3',
  outlier_count: 'Số ngoại lệ', k: 'Số nhóm (k)', silhouette_score: 'Điểm silhouette',
  rows_clustered: 'Số dòng phân nhóm',
};

function StatsBlock({ block: b }: { block: ChartBlock }) {
  // Two shapes feed this: FE kpis[] (name/value/trend) or the BE 'stats_card'
  // data object ({total_rows: 10000, null_rate: 0.03, ...}). Normalise both
  // to a flat card list so summary metrics always render.
  // Chỉ giữ primitive (number/string/boolean/null) ở top-level data;
  // nested object / array là metadata (data_shape, meta, breakdown...) —
  // render thẳng sẽ ra "[object Object]" → bỏ qua thay vì hiện ô KPI rác.
  const kpis: any[] = (b.kpis && b.kpis.length)
    ? b.kpis
    : Object.entries(((b as any).data ?? {}) as Record<string, unknown>)
        .filter(([k, v]) =>
          !['id', 'type', 'title'].includes(k) &&
          (v === null || v === undefined ||
           typeof v === 'number' || typeof v === 'string' || typeof v === 'boolean'))
        .map(([k, v]) => ({
          name: STAT_LABEL[k] ?? k,
          value: v === null || v === undefined ? '—'
               : typeof v === 'number' ? v.toLocaleString('vi-VN') : String(v),
        }));
  return (
    <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-5 shadow-soft-sm">
      {b.title && <h3 className="font-serif text-base text-[var(--text-primary)] mb-4">{b.title}</h3>}
      <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
        {(kpis ?? []).map((k, i) => (
          <div key={i} className="rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)]/40 p-3">
            <p className="text-[11px] uppercase tracking-wider text-[var(--text-secondary)]">{k.name}</p>
            <p className="font-serif text-xl text-[var(--text-primary)] mt-1">{k.value}</p>
            {k.trend_pct != null && (
              <p className={cn(
                'text-xs mt-1',
                (k.trend_is_good ?? k.trend_pct >= 0) ? 'text-[#5C856A]' : 'text-[#9B5050]',
              )}>
                {k.trend_pct >= 0 ? '+' : ''}{k.trend_pct.toFixed(1)}%
              </p>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

function ChartBlockCard({ block: b }: { block: ChartBlock }) {
  // Real render via the F-027 chart-registry (recharts) — FlexibleChart picks
  // the kind from b.default_chart / b.data_shape and lets the user switch
  // compatible kinds. The BE block carries data_shape/default_chart/data/meta
  // at runtime even though this template's ChartBlock type predates them.
  //
  // Empty-chart collapse: a chart with no data points (e.g. the IQR-outlier
  // block when there are no outliers) used to render a full-height empty frame
  // saying "Không có dữ liệu" — visual noise that reads as a bug. Collapse it
  // to a one-line positive badge instead (an empty outlier chart = good news).
  const rows = Array.isArray((b as any).data) ? (b as any).data : null;
  if (rows !== null && rows.length === 0) {
    const isOutlier = /ngoại lệ|outlier|iqr/i.test(b.title ?? '');
    return (
      <div className="flex items-center gap-2.5 px-4 py-3 rounded-md-custom bg-[var(--state-success)]/8 border border-[var(--state-success)]/25 text-sm">
        <CheckCircle2 className="w-4 h-4 text-[var(--state-success)] shrink-0" />
        <span className="text-[var(--text-secondary)]">
          {b.title && <span className="font-medium text-[var(--text-primary)]">{b.title}: </span>}
          {isOutlier ? 'Không phát hiện giá trị bất thường trong dữ liệu.' : 'Không có dữ liệu để hiển thị.'}
        </span>
      </div>
    );
  }
  return (
    <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-5 shadow-soft-sm">
      {b.title && <h3 className="font-serif text-base text-[var(--text-primary)] mb-4">{b.title}</h3>}
      <FlexibleChart block={b as any} />
    </div>
  );
}

function NarrativeBlock({ block: b }: { block: ChartBlock }) {
  // Degraded path: the AI summary couldn't be generated (LLM timeout/offline —
  // common on the local pilot model). The numbers above are still complete; the
  // narrative is best-effort enrichment. Render it as a calm, muted "pending"
  // notice — NOT a red/broken-looking placeholder that makes a finished run read
  // as failed. The diagnostic reason is dev-only (title attr), not shouted at SME.
  if (b.degraded) {
    return (
      <div
        className="flex items-start gap-3 p-4 rounded-lg-custom bg-[var(--bg-app)]/40 border border-dashed border-[var(--border-color)] shadow-soft-sm"
        title={b.reason ? `AI narrative skipped: ${b.reason}` : undefined}
      >
        <div className="w-8 h-8 rounded-full bg-[var(--bg-card)] border border-[var(--border-color)] flex items-center justify-center shrink-0">
          <Loader2 className="w-4 h-4 text-[var(--text-secondary)]" />
        </div>
        <div className="flex-1 min-w-0">
          <p className="text-sm font-medium text-[var(--text-secondary)]">Nhận xét AI đang được tổng hợp</p>
          <p className="text-xs text-[var(--text-secondary)] mt-1 leading-relaxed">
            Các số liệu và biểu đồ bên dưới đã đầy đủ. Phần nhận xét bằng lời sẽ xuất hiện khi trợ lý AI sẵn sàng — bạn có thể tải lại trang sau ít phút.
          </p>
        </div>
      </div>
    );
  }
  return (
    <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-5 shadow-soft-sm">
      <div className="flex items-start gap-3 mb-3">
        <div className="w-8 h-8 rounded-full bg-[var(--primary-gold)]/15 flex items-center justify-center shrink-0">
          <Lightbulb className="w-4 h-4 text-[var(--primary-gold-dark)]" />
        </div>
        <div className="flex-1">
          {b.title && <h3 className="font-serif text-base text-[var(--text-primary)]">{b.title}</h3>}
          {b.confidence != null && (
            <p className="text-xs text-[var(--text-secondary)] mt-0.5">
              Độ tin cậy: <span className="font-medium text-[var(--text-primary)]">{(b.confidence * 100).toFixed(0)}%</span>
            </p>
          )}
        </div>
      </div>
      <p className="text-sm text-[var(--text-primary)] leading-relaxed whitespace-pre-line">{b.text}</p>
    </div>
  );
}

function TableBlock({ block: b }: { block: ChartBlock }) {
  return (
    <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] shadow-soft-sm overflow-hidden">
      {b.title && <h3 className="font-serif text-base text-[var(--text-primary)] px-5 py-4 border-b border-[var(--border-color)]/60">{b.title}</h3>}
      <div className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-[var(--bg-app)]/50">
            <tr>
              {(b.columns ?? []).map((c) => (
                <th key={c} className="px-4 py-2 text-left text-[11px] font-semibold uppercase tracking-wider text-[var(--text-secondary)]">
                  {c}
                </th>
              ))}
            </tr>
          </thead>
          <tbody className="divide-y divide-[var(--border-color)]/60">
            {(b.rows ?? []).map((row, i) => (
              <tr key={i}>
                {row.map((v: any, j: number) => (
                  <td key={j} className="px-4 py-2 font-mono text-xs text-[var(--text-primary)]">{String(v ?? '—')}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function RecommendationBlock({ block: b }: { block: ChartBlock }) {
  return (
    <div className="bg-[var(--primary-gold)]/4 rounded-lg-custom border border-[var(--primary-gold)]/30 p-5 shadow-soft-sm">
      <div className="flex items-center gap-2 mb-4">
        <Sparkles className="w-5 h-5 text-[var(--primary-gold-dark)]" />
        <h3 className="font-serif text-base text-[var(--text-primary)]">{b.title ?? 'Khuyến nghị hành động'}</h3>
      </div>
      <div className="space-y-3">
        {(b.actions ?? []).map((a, i) => (
          <div key={i} className="rounded-md-custom bg-[var(--bg-card)] border border-[var(--border-color)] p-3">
            <p className="text-sm font-medium text-[var(--text-primary)]">{a.title}</p>
            <p className="text-xs text-[var(--text-secondary)] mt-1 leading-relaxed">{a.description}</p>
            {a.impact_vnd != null && (
              <p className="text-xs mt-2 text-[var(--primary-gold-dark)] font-medium">
                Tác động ước tính: {formatVND(a.impact_vnd)}
              </p>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}
