'use client';

/**
 * P2-03 — Trang chủ doanh nghiệp (F-028), dựng theo bộ thiết kế NEXUS
 * (`template design/nexus-figma-plugin`, anh gửi 2026-08-04).
 *
 * Bố cục bám bản gốc: hàng KPI trên cùng → panel lớn bên trái + cột hoạt
 * động bên phải → hàng tiến độ/vòng tròn/nhận định → thanh trạng thái chân
 * trang. Khác bản gốc đúng một điểm: MỌI Ô ĐỀU ĐỔ DỮ LIỆU THẬT của tenant,
 * không có số mẫu. Ô nào backend chưa có dữ liệu thì nói thẳng là chưa có —
 * dashboard bịa số là thứ giết niềm tin nhanh nhất (K-3, tenet 3).
 *
 * Ánh xạ khối thiết kế → dữ liệu Kaori:
 *   KPI row           → /dashboard/north-star + /billing/summary + /dossiers
 *   Revenue Analytics → /economics/nov/trend  (giá trị ròng AI theo tháng)
 *   Real-time Activity→ /analysis/runs        (lần phân tích gần nhất)
 *   Top Projects      → /dossiers             (bộ hồ sơ + điểm sẵn sàng)
 *   Resource Utiliz.  → /billing/summary      (hạn mức khách K-11)
 *   System Alerts     → /dashboard/state      (máy trạng thái pipeline)
 *   AI Assistant      → /insights/feed        (nhận định AI)
 *
 * Mỗi query độc lập (tenet 13): insights chạy qua LLM nên chậm, không được
 * chặn mấy ô SQL rẻ tiền.
 */

import Link from 'next/link';
import {
  TrendingUp, AlertTriangle, CheckCircle2, Users, FolderKanban,
  Activity, Sparkles, ShieldAlert, RefreshCw, UploadCloud, ArrowRight,
  ChevronRight, Gauge, LineChart as LineChartIcon,
} from 'lucide-react';

import {
  useDashboardState, useNorthStar, useBillingSummary, useInsightsFeed,
  type DashboardStateName,
} from '@/lib/hooks';
import { useApiQuery } from '@/lib/hooks/use-api-query';
import { useT } from '@/lib/i18n/provider';
import { useChromeT } from '@/lib/i18n/chrome-i18n';
import { EmptyState } from '@/components/ui/empty-state';
import { Skeleton } from '@/components/ui/skeleton';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { fmtVNDShort } from '@/lib/format';
import {
  Panel, KpiTile, IconTile, ProgressBar, GaugeRing, Row, PanelEmpty, Delta,
} from '@/components/p2/nexus/primitives';

// ── Kiểu dữ liệu của các endpoint chưa có hook riêng ────────────────────────
interface NovMonth {
  month_start: string;
  nov_vnd: string;
  revenue_vnd: string;
  cost_vnd: string;
  is_negative: boolean;
}
interface DossierRow {
  dossier_id: string; name_vi: string; status: string;
  member_count: number; readiness: number | null;
}
interface AnalysisRun {
  id: string; tier: string; status: string;
  question: string | null; framework: string | null;
  started_at: string | null; completed_at: string | null;
}

const PROGRESS_COPY: Record<
  Exclude<DashboardStateName, 'no_data' | 'results_ready'>,
  { label: string; tone: BadgeTone; cta: { href: string; label: string } }
> = {
  first_upload:   { label: 'overviewPage.stateFirstUpload',   tone: 'info',    cta: { href: '/p2/pipelines', label: 'overviewPage.ctaViewProgress' } },
  pending_review: { label: 'overviewPage.statePendingReview', tone: 'warning', cta: { href: '/p2/pipelines', label: 'overviewPage.ctaConfirmColumns' } },
  analysis_ready: { label: 'overviewPage.stateAnalysisReady', tone: 'brand',   cta: { href: '/p2/analysis/hub', label: 'overviewPage.ctaStartAnalysis' } },
};

const INSIGHT_TONE: Record<string, BadgeTone> = {
  trend: 'info', opportunity: 'success', anomaly: 'warning', risk: 'danger',
};

const RUN_TONE: Record<string, BadgeTone> = {
  done: 'success', running: 'warning', queued: 'neutral', error: 'danger',
};

function fmtTime(iso?: string | null): string {
  if (!iso) return '—';
  try {
    return new Date(iso).toLocaleString('vi-VN',
      { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  } catch { return iso; }
}

function fmtMonth(iso: string): string {
  try {
    const d = new Date(iso);
    return `${String(d.getMonth() + 1).padStart(2, '0')}/${String(d.getFullYear()).slice(2)}`;
  } catch { return iso; }
}

/** Biểu đồ vùng thuần SVG — không kéo thêm thư viện cho một đường 12 điểm. */
function NovAreaChart({ months }: { months: NovMonth[] }) {
  const pts = months.map((m) => ({ label: fmtMonth(m.month_start), v: Number(m.nov_vnd) || 0 }));
  const W = 640, H = 180, PAD = 8;
  const max = Math.max(...pts.map((p) => p.v), 1);
  const min = Math.min(...pts.map((p) => p.v), 0);
  const span = max - min || 1;
  const x = (i: number) => PAD + (i * (W - PAD * 2)) / Math.max(pts.length - 1, 1);
  const y = (v: number) => H - PAD - ((v - min) / span) * (H - PAD * 2);
  const line = pts.map((p, i) => `${i === 0 ? 'M' : 'L'}${x(i).toFixed(1)},${y(p.v).toFixed(1)}`).join(' ');
  const area = `${line} L${x(pts.length - 1).toFixed(1)},${H - PAD} L${x(0).toFixed(1)},${H - PAD} Z`;

  return (
    <div className="w-full overflow-x-auto">
      <svg viewBox={`0 0 ${W} ${H}`} className="w-full h-[180px]" role="img"
           aria-label="Giá trị ròng AI theo tháng">
        <defs>
          <linearGradient id="novFill" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%"   stopColor="var(--brand-500)" stopOpacity="0.35" />
            <stop offset="100%" stopColor="var(--brand-500)" stopOpacity="0" />
          </linearGradient>
        </defs>
        {/* lưới ngang mờ, đúng kiểu bản gốc */}
        {[0, 0.25, 0.5, 0.75, 1].map((f) => (
          <line key={f} x1={PAD} x2={W - PAD}
                y1={PAD + f * (H - PAD * 2)} y2={PAD + f * (H - PAD * 2)}
                stroke="var(--border-color)" strokeWidth="1" />
        ))}
        <path d={area} fill="url(#novFill)" />
        <path d={line} fill="none" stroke="var(--brand-500)" strokeWidth="2"
              strokeLinejoin="round" strokeLinecap="round" />
        {pts.map((p, i) => (
          <circle key={i} cx={x(i)} cy={y(p.v)} r="2.5" fill="var(--brand-500)" />
        ))}
      </svg>
      <div className="flex justify-between text-[10px] text-ink-muted px-2">
        {pts.map((p, i) => <span key={i}>{p.label}</span>)}
      </div>
    </div>
  );
}

export default function DashboardOverviewPage() {
  const t = useT();
  const cT = useChromeT();

  const stateQ     = useDashboardState();
  const northStarQ = useNorthStar();
  const billingQ   = useBillingSummary();
  const insightsQ  = useInsightsFeed(4);
  const novQ       = useApiQuery<{ months: NovMonth[] }>(['economics', 'nov-trend'], '/api/v1/economics/nov/trend');
  const dossiersQ  = useApiQuery<{ items: DossierRow[] }>(['dossiers', 'recent'], '/api/v1/dossiers?limit=5');
  const runsQ      = useApiQuery<{ items: AnalysisRun[] }>(['analysis', 'recent'], '/api/v1/analysis/runs?limit=6');

  if (stateQ.isLoading) {
    return (
      <div className="space-y-4">
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-5">
          {[0, 1, 2, 3, 4].map((i) => <Skeleton key={i} className="h-[68px] w-full rounded-xl" />)}
        </div>
        <Skeleton className="h-64 w-full rounded-xl" />
      </div>
    );
  }

  if (stateQ.isError) {
    return (
      <Panel tone="danger" title={t('overviewPage.errLoadFailed')}>
        <div className="flex flex-col items-start gap-3">
          <div className="flex items-center gap-2 text-danger-700">
            <ShieldAlert className="h-5 w-5" />
            <span className="text-sm">{stateQ.error.message}</span>
          </div>
          {stateQ.error.trace_id && (
            <p className="text-xs text-ink-muted">
              {t('overviewPage.errTraceId', { traceId: stateQ.error.trace_id })}
            </p>
          )}
          <button onClick={() => stateQ.refetch()}
                  className="inline-flex items-center gap-1.5 rounded-lg border border-subtle px-3 py-1.5 text-sm hover:bg-muted">
            <RefreshCw className="h-4 w-4" /> {t('overviewPage.retry')}
          </button>
        </div>
      </Panel>
    );
  }

  const state = stateQ.data!;

  if (state.state === 'no_data') {
    return (
      <EmptyState
        icon={UploadCloud}
        title={t('overviewPage.emptyTitle')}
        description={t('overviewPage.emptyDescription')}
        action={{ href: '/p2/pipelines/new/upload', label: t('overviewPage.emptyActionLabel') }}
      />
    );
  }

  const progress = state.state !== 'results_ready' ? PROGRESS_COPY[state.state] : null;
  const ns = northStarQ.data;
  const billing = billingQ.data;
  const months = novQ.data?.months ?? [];
  const dossiers = dossiersQ.data?.items ?? [];
  const runs = runsQ.data?.items ?? [];

  // Biến động NOV tháng này so với tháng trước — tính trên số thật; không có
  // tháng trước thì để null (Delta hiện gạch, không hiện 0%).
  const novDelta = (() => {
    if (months.length < 2) return null;
    const cur = Number(months[months.length - 1].nov_vnd) || 0;
    const prev = Number(months[months.length - 2].nov_vnd) || 0;
    if (prev === 0) return null;
    return ((cur - prev) / Math.abs(prev)) * 100;
  })();

  return (
    <div className="space-y-4">
      {/* ── Hàng KPI ────────────────────────────────────────────────────── */}
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-5">
        <KpiTile
          icon={TrendingUp} hue="brand"
          label={cT('Doanh thu đã cứu (North Star)')}
          value={fmtVNDShort(ns?.resolved_vnd)}
          delta={ns?.resolution_rate_pct ?? null}
          loading={northStarQ.isLoading}
        />
        <KpiTile
          icon={AlertTriangle} hue="warning"
          label={cT('Doanh thu rủi ro')}
          value={fmtVNDShort(ns?.total_at_risk_vnd)}
          hint={ns ? t('overviewPage.hintAtRiskCount', { count: ns.at_risk_count }) : undefined}
          loading={northStarQ.isLoading}
        />
        <KpiTile
          icon={CheckCircle2} hue="success"
          label={cT('Khách đã xử lý')}
          value={ns?.actioned_count ?? 0}
          loading={northStarQ.isLoading}
        />
        <KpiTile
          icon={Users} hue="info"
          label={cT('Hạn mức khách / tháng (K-11)')}
          value={`${billing?.unique_customers ?? 0}${billing?.monthly_quota ? ` / ${billing.monthly_quota}` : ''}`}
          hint={billing ? billing.plan_code : undefined}
          loading={billingQ.isLoading}
        />
        <KpiTile
          icon={FolderKanban} hue="violet"
          label={t('overviewPage.kpiDossiers')}
          value={dossiers.length}
          hint={t('overviewPage.kpiDossiersHint')}
          loading={dossiersQ.isLoading}
        />
      </div>

      {/* Băng trạng thái pipeline (máy trạng thái 5 bước) */}
      {progress && (
        <div className="nx-panel flex flex-wrap items-center justify-between gap-3 px-4 py-3">
          <div className="flex items-center gap-2 text-sm text-ink">
            <Activity className="h-4 w-4 text-brand-500" />
            {t('overviewPage.pipelineStepPrefix')}{' '}
            <strong>{state.pipeline_status ?? state.state}</strong>
            <Badge tone={progress.tone}>{t(progress.label)}</Badge>
          </div>
          <Link href={progress.cta.href}
                className="inline-flex items-center gap-1 rounded-lg bg-brand-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-brand-700">
            {t(progress.cta.label)} <ArrowRight className="h-4 w-4" />
          </Link>
        </div>
      )}

      {/* ── Hàng chính: biểu đồ lớn + hoạt động ─────────────────────────── */}
      <div className="grid grid-cols-1 gap-3 xl:grid-cols-3">
        <Panel
          className="xl:col-span-2"
          title={
            <span className="inline-flex items-center gap-2">
              <LineChartIcon className="w-4 h-4 text-brand-500" />
              {t('overviewPage.novTitle')}
            </span>
          }
          subtitle={t('overviewPage.novSubtitle')}
          action={<Delta pct={novDelta} suffix={t('overviewPage.vsLastMonth')} />}
        >
          {novQ.isLoading ? (
            <Skeleton className="h-[180px] w-full" />
          ) : months.length === 0 ? (
            <PanelEmpty>{t('overviewPage.novEmpty')}</PanelEmpty>
          ) : (
            <>
              <div className="mb-2">
                <div className="text-2xl font-semibold text-ink tabular-nums">
                  {fmtVNDShort(Number(months[months.length - 1].nov_vnd))}
                </div>
                <div className="text-[11px] text-ink-muted">
                  {t('overviewPage.novLatestMonth',
                     { month: fmtMonth(months[months.length - 1].month_start) })}
                </div>
              </div>
              <NovAreaChart months={months} />
            </>
          )}
        </Panel>

        <Panel
          title={t('overviewPage.activityTitle')}
          subtitle={t('overviewPage.activitySubtitle')}
          bodyClassName="p-0"
          action={
            <Link href="/p2/analysis" className="text-[11px] text-ink-muted hover:text-ink">
              {t('overviewPage.viewAll')}
            </Link>
          }
        >
          {runsQ.isLoading ? (
            <div className="p-4 space-y-2">
              <Skeleton className="h-10 w-full" /><Skeleton className="h-10 w-full" />
            </div>
          ) : runs.length === 0 ? (
            <PanelEmpty>{t('overviewPage.activityEmpty')}</PanelEmpty>
          ) : (
            <ul className="divide-y divide-[var(--border-color)]">
              {runs.map((r) => (
                <li key={r.id}>
                  <Row
                    href={`/p2/analysis/runs/${r.id}`}
                    leading={<IconTile icon={Activity} hue="brand" size="sm" />}
                    title={r.question || r.framework || r.tier}
                    subtitle={fmtTime(r.completed_at ?? r.started_at)}
                    trailing={
                      <>
                        <Badge tone={RUN_TONE[r.status] ?? 'neutral'}>{r.status}</Badge>
                        <ChevronRight className="w-4 h-4 text-ink-muted" />
                      </>
                    }
                  />
                </li>
              ))}
            </ul>
          )}
        </Panel>
      </div>

      {/* ── Hàng dưới: hồ sơ · hạn mức · nhận định AI ───────────────────── */}
      <div className="grid grid-cols-1 gap-3 xl:grid-cols-3">
        <Panel
          title={t('overviewPage.dossiersTitle')}
          subtitle={t('overviewPage.dossiersSubtitle')}
          bodyClassName="p-0"
          action={
            <Link href="/p2/dossiers" className="text-[11px] text-ink-muted hover:text-ink">
              {t('overviewPage.viewAll')}
            </Link>
          }
        >
          {dossiersQ.isLoading ? (
            <div className="p-4 space-y-2">
              <Skeleton className="h-10 w-full" /><Skeleton className="h-10 w-full" />
            </div>
          ) : dossiers.length === 0 ? (
            <div className="px-4 py-6 text-center">
              <p className="text-[13px] text-ink-muted">{t('overviewPage.dossiersEmpty')}</p>
              <Link href="/p2/dossiers"
                    className="mt-3 inline-flex items-center gap-1 rounded-lg bg-brand-600 px-3 py-1.5 text-[13px] font-medium text-white hover:bg-brand-700">
                {t('overviewPage.dossiersCta')} <ArrowRight className="h-3.5 w-3.5" />
              </Link>
            </div>
          ) : (
            <ul className="divide-y divide-[var(--border-color)]">
              {dossiers.map((d) => {
                const pct = d.readiness === null ? null : Math.round(d.readiness * 100);
                return (
                  <li key={d.dossier_id} className="px-4 py-2.5">
                    <Link href={`/p2/dossiers/${d.dossier_id}`} className="block">
                      <div className="flex items-center gap-2">
                        <IconTile icon={FolderKanban} hue="violet" size="sm" />
                        <span className="text-[13px] text-ink truncate flex-1">{d.name_vi}</span>
                        <span className="text-[11px] text-ink-muted tabular-nums">
                          {pct === null ? t('overviewPage.notAnalyzed') : `${pct}%`}
                        </span>
                      </div>
                      <div className="mt-1.5 pl-9">
                        <ProgressBar
                          pct={pct ?? 0}
                          hue={pct === null ? 'brand' : pct >= 80 ? 'success' : pct >= 50 ? 'warning' : 'danger'}
                        />
                      </div>
                    </Link>
                  </li>
                );
              })}
            </ul>
          )}
        </Panel>

        <Panel
          title={
            <span className="inline-flex items-center gap-2">
              <Gauge className="w-4 h-4 text-brand-500" />{t('overviewPage.quotaTitle')}
            </span>
          }
          subtitle={t('overviewPage.quotaSubtitle')}
        >
          {billingQ.isLoading ? (
            <Skeleton className="h-[148px] w-full" />
          ) : !billing ? (
            <PanelEmpty>{t('overviewPage.quotaEmpty')}</PanelEmpty>
          ) : (
            <div className="flex items-center gap-4">
              <GaugeRing pct={billing.usage_pct ?? 0}
                         label={t('overviewPage.quotaRingLabel')}
                         sublabel={billing.plan_code} />
              <dl className="text-[12px] space-y-1.5 min-w-0">
                <div className="flex justify-between gap-4">
                  <dt className="text-ink-muted">{t('overviewPage.quotaUsed')}</dt>
                  <dd className="text-ink tabular-nums">{billing.unique_customers}</dd>
                </div>
                <div className="flex justify-between gap-4">
                  <dt className="text-ink-muted">{t('overviewPage.quotaLimit')}</dt>
                  <dd className="text-ink tabular-nums">{billing.monthly_quota ?? '—'}</dd>
                </div>
                <div className="flex justify-between gap-4">
                  <dt className="text-ink-muted">{t('overviewPage.quotaMonth')}</dt>
                  <dd className="text-ink">{billing.month ?? '—'}</dd>
                </div>
              </dl>
            </div>
          )}
        </Panel>

        <Panel
          title={
            <span className="inline-flex items-center gap-2">
              <Sparkles className="w-4 h-4 text-brand-500" />{t('overviewPage.insightsTitle')}
            </span>
          }
          bodyClassName="p-0"
        >
          {insightsQ.isLoading ? (
            <div className="p-4 space-y-2">
              <Skeleton className="h-12 w-full" /><Skeleton className="h-12 w-full" />
            </div>
          ) : insightsQ.isError ? (
            <PanelEmpty>{t('overviewPage.insightsErrorPrefix')} {insightsQ.error.message}</PanelEmpty>
          ) : (insightsQ.data?.insights.length ?? 0) === 0 ? (
            <PanelEmpty>{insightsQ.data?.note ?? t('overviewPage.insightsEmptyDefault')}</PanelEmpty>
          ) : (
            <ul className="divide-y divide-[var(--border-color)]">
              {insightsQ.data!.insights.map((ins) => (
                <li key={ins.id} className="px-4 py-3">
                  <div className="flex items-center gap-2 mb-1">
                    <Badge tone={INSIGHT_TONE[ins.category] ?? 'neutral'}>{ins.category}</Badge>
                    <span className="text-[13px] font-medium text-ink truncate">{ins.title}</span>
                  </div>
                  <p className="text-[12px] text-ink-muted">{ins.body}</p>
                </li>
              ))}
            </ul>
          )}
        </Panel>
      </div>

      {/* ── Thanh trạng thái chân trang (bản gốc có) ────────────────────── */}
      <div className="nx-panel flex flex-wrap items-center gap-x-6 gap-y-1 px-4 py-2.5 text-[11px] text-ink-muted">
        <span className="inline-flex items-center gap-1.5">
          <span className="w-1.5 h-1.5 rounded-full bg-success-500" />
          {t('overviewPage.footerState')}:{' '}
          <strong className="text-ink font-medium">{state.pipeline_status ?? state.state}</strong>
        </span>
        {billing?.month && <span>{t('overviewPage.footerBillingMonth')}: {billing.month}</span>}
        {state.run_id && <span>{t('overviewPage.footerRun')}: {state.run_id.slice(0, 8)}</span>}
      </div>
    </div>
  );
}
