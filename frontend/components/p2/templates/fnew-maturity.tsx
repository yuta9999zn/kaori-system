'use client';

// ============================================================================
// /p2/maturity — Sức khoẻ doanh nghiệp
// ----------------------------------------------------------------------------
// Dựng theo thiết kế 11/08 (D:\thiết kế\nexus-figma-plugin\màn sức khỏe
// doanh nghiệp.png): vòng điểm tổng + 5 thẻ trục có delta/sparkline + biểu
// đồ doanh thu + phân nhóm khách + so sánh ngành + nhận định AI + khuyến
// nghị có mức tác động + cảnh báo.
//
// Mọi số đến từ BE (Python tính). Khối nào BE nói "chưa đủ dữ liệu" thì
// hiện đúng lời giải thích đó — không vẽ số 0 cho đầy màn (K-3, |OR|).
//
//   POST /api/v1/maturity/assess   → 202 {assessment_id, status}
//   GET  /api/v1/maturity/latest   → toàn bộ khối của màn
// ============================================================================

import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  HeartPulse, RefreshCw, Sparkles, TrendingUp, TrendingDown, Users, Database,
  BookOpen, Workflow, CircleHelp, ShieldCheck, AlertTriangle, Info,
} from 'lucide-react';
import {
  Area, AreaChart, Cell, Pie, PieChart, ResponsiveContainer, Tooltip, XAxis,
  YAxis,
} from 'recharts';

import {
  Button, Badge, ErrorBanner, cn, api, type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { useT } from '@/lib/i18n/provider';
import { safeRandomUUID } from '@/lib/uuid';

interface AxisScore {
  axis:         string;
  score:        number | null;
  insufficient: boolean;
  evidence:     Record<string, unknown>;
  how_to_fill:  string | null;
  delta?:       number | null;
  sparkline?:   number[];
}

interface Assessment {
  id:             string;
  status:         'running' | 'done' | 'error';
  stage:          string | null;
  overall_score:  number | null;
  health_label:   string | null;
  overall_delta:  number | null;
  scores:         AxisScore[];
  narrative:      string | null;
  suggestions:    Array<{ axis: string; text: string; impact?: string }>;
  highlights?:    { strength?: { axis: string; label: string; score: number } | null;
                    risk?:     { axis: string; label: string; score: number } | null };
  alerts?:        Array<{ code: string; severity: string; message: string }>;
  charts?: {
    revenue_series?:    Array<{ period: string; value: number }>;
    customer_segments?: Array<{ key: string; label: string; count: number }>;
    customer_total?:    number;
  };
  benchmark?: {
    available: boolean; note: string;
    median: number | null; p75: number | null;
    tenant_count: number; my_score: number | null; percentile: number | null;
  };
  error_message:  string | null;
  created_at:     string | null;
  completed_at:   string | null;
}

const AXIS_ICONS: Record<string, React.ComponentType<{ className?: string }>> = {
  revenue: TrendingUp, customer: Users, data_quality: Database,
  knowledge: BookOpen, operations: Workflow,
};

const SEGMENT_COLORS: Record<string, string> = {
  healthy: 'var(--state-success)', at_risk: 'var(--state-warning)',
  high_risk: 'var(--state-error)',
};

/** Thanh điểm tròn cho điểm tổng — SVG thuần, không cần thư viện. */
function ScoreRing({ score, label }: { score: number | null; label: string | null }) {
  const pct = Math.max(0, Math.min(100, score ?? 0));
  const r = 54, c = 2 * Math.PI * r;
  return (
    <div className="relative h-36 w-36 shrink-0">
      <svg viewBox="0 0 128 128" className="h-full w-full -rotate-90">
        <circle cx="64" cy="64" r={r} fill="none" strokeWidth="11"
                className="stroke-[var(--bg-app)]" />
        <circle cx="64" cy="64" r={r} fill="none" strokeWidth="11"
                strokeLinecap="round" className="stroke-[var(--state-info)]"
                strokeDasharray={c}
                strokeDashoffset={c - (pct / 100) * c} />
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center">
        <span className="font-serif text-3xl tabular-nums text-[var(--text-primary)]">
          {score == null ? '—' : Math.round(score)}
        </span>
        <span className="text-[11px] text-[var(--text-secondary)]">/100</span>
        {label && (
          <span className="text-xs font-medium text-[var(--state-success)] mt-0.5">
            {label}
          </span>
        )}
      </div>
    </div>
  );
}

/** Sparkline mini cho từng trục — cột nhỏ, không trục toạ độ. */
function Sparkline({ values }: { values: number[] }) {
  if (!values || values.length < 2) return null;
  const max = Math.max(...values, 1);
  return (
    <div className="flex items-end gap-[2px] h-7">
      {values.slice(-14).map((v, i) => (
        <span key={i} className="w-[3px] rounded-sm bg-[var(--state-info)]/60"
              style={{ height: `${Math.max((v / max) * 100, 6)}%` }} />
      ))}
    </div>
  );
}

function DeltaTag({ delta }: { delta?: number | null }) {
  const t = useT();
  if (delta == null) {
    return <span className="text-xs text-[var(--text-secondary)]">
      {t('maturityPage.noPrevious')}
    </span>;
  }
  const up = delta >= 0;
  const Icon = up ? TrendingUp : TrendingDown;
  return (
    <span className={cn('text-xs inline-flex items-center gap-1',
      up ? 'text-[var(--color-success-700)]' : 'text-[var(--color-danger-700)]')}>
      <Icon className="h-3 w-3" />
      {up ? '+' : ''}{delta.toFixed(1)} {t('maturityPage.vsPrevious')}
    </span>
  );
}

export default function MaturityPage() {
  const t = useT();
  const [current, setCurrent]   = useState<Assessment | null>(null);
  const [loading, setLoading]   = useState(true);
  const [starting, setStarting] = useState(false);
  const [error, setError]       = useState<ProblemDetails | null>(null);
  const pollRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const load = useCallback(async () => {
    try {
      const latest = await api<Assessment>('/api/v1/maturity/latest');
      setCurrent(latest);
      setError(null);
      return latest;
    } catch (e) {
      const p = e as ProblemDetails;
      if (p?.status !== 404) setError(p);
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void load(); }, [load]);

  useEffect(() => {
    if (current?.status === 'running' && !pollRef.current) {
      pollRef.current = setInterval(async () => {
        const latest = await load();
        if (latest && latest.status !== 'running' && pollRef.current) {
          clearInterval(pollRef.current); pollRef.current = null;
        }
      }, 5000);
    }
    return () => {
      if (pollRef.current) { clearInterval(pollRef.current); pollRef.current = null; }
    };
  }, [current?.status, load]);

  const startAssess = useCallback(async () => {
    setStarting(true); setError(null);
    try {
      await api('/api/v1/maturity/assess', {
        method: 'POST',
        headers: { 'Idempotency-Key': safeRandomUUID() },
      });
      await load();
    } catch (e) {
      setError(e as ProblemDetails);
    } finally {
      setStarting(false);
    }
  }, [load]);

  const segments = current?.charts?.customer_segments ?? [];
  const revenue = current?.charts?.revenue_series ?? [];
  const bench = current?.benchmark;

  return (
    <div className="space-y-5">
      <PageHeader
        title={t('maturityPage.title')}
        description={t('maturityPage.description')}
        actions={
          <Button onClick={startAssess} disabled={starting || current?.status === 'running'}>
            {current?.status === 'running'
              ? (<><RefreshCw className="h-4 w-4 mr-2 animate-spin" />{t('maturityPage.assessing')}</>)
              : (<><HeartPulse className="h-4 w-4 mr-2" />{t('maturityPage.assessBtn')}</>)}
          </Button>
        }
      />

      {error && <ErrorBanner problem={error} />}

      {loading ? (
        <div className="text-sm text-[var(--text-secondary)]">{t('maturityPage.loading')}</div>
      ) : !current ? (
        <div className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-10 text-center space-y-3">
          <HeartPulse className="h-10 w-10 mx-auto text-[var(--state-info)]" />
          <p className="font-medium">{t('maturityPage.emptyTitle')}</p>
          <p className="text-sm text-[var(--text-secondary)]">{t('maturityPage.emptyDesc')}</p>
        </div>
      ) : (
        <>
          {/* Vòng điểm tổng */}
          <div className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-5
                          flex flex-wrap items-center gap-6">
            <ScoreRing score={current.overall_score} label={current.health_label} />
            <div className="space-y-1.5">
              <p className="text-sm text-[var(--text-secondary)]">
                {t('maturityPage.overallTitle')}
              </p>
              <DeltaTag delta={current.overall_delta} />
              {current.stage && (
                <Badge variant="success">{t(`maturityPage.stage_${current.stage}`)}</Badge>
              )}
              {current.status === 'error' && (
                <p className="text-sm text-[var(--color-danger-700)]">{current.error_message}</p>
              )}
            </div>
            {current.completed_at && (
              <span className="text-xs text-[var(--text-secondary)] ml-auto self-start">
                {t('maturityPage.assessedAt')} {new Date(current.completed_at).toLocaleString()}
              </span>
            )}
          </div>

          {/* 5 thẻ trục: điểm + delta + sparkline */}
          <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-5">
            {current.scores.map((a) => {
              const Icon = AXIS_ICONS[a.axis] ?? CircleHelp;
              return (
                <div key={a.axis}
                     className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-4 space-y-2">
                  <div className="flex items-center gap-2">
                    <Icon className="h-4 w-4 text-[var(--state-info)]" />
                    <span className="text-sm font-medium">{t(`maturityPage.axis_${a.axis}`)}</span>
                  </div>
                  {a.insufficient ? (
                    <>
                      <p className="text-sm italic text-[var(--text-secondary)]">
                        {t('maturityPage.insufficient')}
                      </p>
                      {a.how_to_fill && (
                        <p className="text-xs text-[var(--text-secondary)]">→ {a.how_to_fill}</p>
                      )}
                    </>
                  ) : (
                    <>
                      <div className="flex items-end justify-between gap-2">
                        <span className="font-serif text-2xl tabular-nums">
                          {a.score?.toFixed(0)}
                          <span className="text-xs text-[var(--text-secondary)]"> /100</span>
                        </span>
                        <Sparkline values={a.sparkline ?? []} />
                      </div>
                      <DeltaTag delta={a.delta} />
                    </>
                  )}
                </div>
              );
            })}
          </div>

          <div className="grid gap-4 xl:grid-cols-3">
            {/* Doanh thu theo thời gian */}
            {revenue.length > 1 && (
              <div className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-5 xl:col-span-2">
                <p className="font-medium mb-3">{t('maturityPage.revenueChartTitle')}</p>
                <div className="h-56">
                  <ResponsiveContainer width="100%" height="100%">
                    <AreaChart data={revenue}>
                      <defs>
                        <linearGradient id="revFill" x1="0" y1="0" x2="0" y2="1">
                          <stop offset="0%" stopColor="var(--state-info)" stopOpacity={0.45} />
                          <stop offset="100%" stopColor="var(--state-info)" stopOpacity={0} />
                        </linearGradient>
                      </defs>
                      <XAxis dataKey="period" tick={{ fontSize: 10 }} tickLine={false} />
                      <YAxis tick={{ fontSize: 10 }} tickLine={false} width={48}
                             tickFormatter={(v) => Number(v ?? 0).toLocaleString('vi-VN')} />
                      <Tooltip formatter={(v) => Number(v ?? 0).toLocaleString('vi-VN')} />
                      <Area type="monotone" dataKey="value" stroke="var(--state-info)"
                            strokeWidth={2} fill="url(#revFill)" />
                    </AreaChart>
                  </ResponsiveContainer>
                </div>
              </div>
            )}

            {/* Phân nhóm khách hàng */}
            {segments.length > 0 && (
              <div className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-5">
                <p className="font-medium mb-3">{t('maturityPage.customerSegmentsTitle')}</p>
                <div className="h-40">
                  <ResponsiveContainer width="100%" height="100%">
                    <PieChart>
                      <Pie data={segments} dataKey="count" nameKey="label"
                           innerRadius={44} outerRadius={64} paddingAngle={2}>
                        {segments.map((s) => (
                          <Cell key={s.key} fill={SEGMENT_COLORS[s.key] ?? 'var(--state-info)'} />
                        ))}
                      </Pie>
                      <Tooltip formatter={(v) => Number(v ?? 0).toLocaleString('vi-VN')} />
                    </PieChart>
                  </ResponsiveContainer>
                </div>
                <ul className="space-y-1.5 mt-2">
                  {segments.map((s) => (
                    <li key={s.key} className="flex items-center gap-2 text-sm">
                      <span className="h-2.5 w-2.5 rounded-full shrink-0"
                            style={{ background: SEGMENT_COLORS[s.key] ?? 'var(--state-info)' }} />
                      <span className="flex-1">{s.label}</span>
                      <span className="tabular-nums font-medium">
                        {s.count.toLocaleString('vi-VN')}
                      </span>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>

          {/* So sánh ngành — nền dựng GĐ1f, bật thật khi đủ dữ liệu */}
          {bench && (
            <div className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-5 space-y-3">
              <p className="font-medium">{t('maturityPage.benchmarkTitle')}</p>
              {!bench.available ? (
                <p className="flex gap-2 text-sm text-[var(--text-secondary)]">
                  <Info className="h-4 w-4 shrink-0 mt-0.5" />
                  <span>{bench.note}</span>
                </p>
              ) : (
                <>
                  {[
                    { label: t('maturityPage.benchmarkYou'), value: bench.my_score, mine: true },
                    { label: t('maturityPage.benchmarkMedian'), value: bench.median },
                    { label: t('maturityPage.benchmarkTop25'), value: bench.p75 },
                  ].map((row) => (
                    <div key={row.label} className="flex items-center gap-3">
                      <span className="w-40 text-sm">{row.label}</span>
                      <div className="flex-1 h-2.5 rounded-full bg-[var(--bg-app)] overflow-hidden">
                        <div className={cn('h-full rounded-full',
                          row.mine ? 'bg-[var(--state-info)]' : 'bg-[var(--text-secondary)]/40')}
                          style={{ width: `${Math.min(row.value ?? 0, 100)}%` }} />
                      </div>
                      <span className="w-16 text-right tabular-nums text-sm">
                        {row.value == null ? '—' : `${Math.round(row.value)}/100`}
                      </span>
                    </div>
                  ))}
                  <p className="text-xs text-[var(--text-secondary)]">{bench.note}</p>
                </>
              )}
            </div>
          )}

          {/* Nhận định + điểm mạnh / rủi ro */}
          <div className="grid gap-4 xl:grid-cols-3">
            <div className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-5 space-y-2 xl:col-span-2">
              <div className="flex items-center gap-2">
                <Sparkles className="h-4 w-4 text-[var(--state-info)]" />
                <span className="font-medium">{t('maturityPage.narrativeTitle')}</span>
                <Badge variant="info" className="text-xs">{t('maturityPage.aiBadge')}</Badge>
              </div>
              <p className="text-sm leading-relaxed whitespace-pre-wrap">
                {current.narrative ?? t('maturityPage.narrativePending')}
              </p>
            </div>
            <div className="space-y-3">
              {current.highlights?.strength && (
                <div className="rounded-xl border border-[var(--state-success)]/40 bg-[var(--state-success)]/10 p-4">
                  <p className="text-xs uppercase tracking-wide text-[var(--text-secondary)] flex items-center gap-1.5">
                    <ShieldCheck className="h-3.5 w-3.5" />{t('maturityPage.strengthTitle')}
                  </p>
                  <p className="font-medium mt-1">{current.highlights.strength.label}</p>
                </div>
              )}
              {current.highlights?.risk && (
                <div className="rounded-xl border border-[var(--state-error)]/40 bg-[var(--state-error)]/10 p-4">
                  <p className="text-xs uppercase tracking-wide text-[var(--text-secondary)] flex items-center gap-1.5">
                    <AlertTriangle className="h-3.5 w-3.5" />{t('maturityPage.riskTitle')}
                  </p>
                  <p className="font-medium mt-1">{current.highlights.risk.label}</p>
                </div>
              )}
            </div>
          </div>

          {/* Khuyến nghị + cảnh báo */}
          <div className="grid gap-4 xl:grid-cols-3">
            {current.suggestions.length > 0 && (
              <div className="xl:col-span-2 space-y-3">
                <p className="font-medium">{t('maturityPage.suggestionsTitle')}</p>
                <div className="grid gap-3 md:grid-cols-3">
                  {current.suggestions.map((s, i) => (
                    <div key={i}
                         className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-4 space-y-2">
                      <span className="text-xs uppercase tracking-wide text-[var(--text-secondary)]">
                        {t(`maturityPage.axis_${s.axis}`)}
                      </span>
                      <p className="text-sm">{s.text}</p>
                      {s.impact && (
                        <Badge variant={s.impact === 'high' ? 'warning' : 'default'}
                               className="text-xs">
                          {t(`maturityPage.impact_${s.impact}`)}
                        </Badge>
                      )}
                    </div>
                  ))}
                </div>
              </div>
            )}

            <div className="space-y-3">
              <p className="font-medium">{t('maturityPage.alertsTitle')}</p>
              <div className="rounded-xl border border-[var(--border-color)] bg-[var(--bg-card)] p-4 space-y-3">
                {(current.alerts ?? []).length === 0 ? (
                  <p className="text-sm text-[var(--text-secondary)]">
                    {t('maturityPage.alertsEmpty')}
                  </p>
                ) : (
                  current.alerts!.map((a, i) => (
                    <div key={i} className="flex gap-2 text-sm">
                      <AlertTriangle className={cn('h-4 w-4 shrink-0 mt-0.5',
                        a.severity === 'high' ? 'text-[var(--state-error)]'
                          : a.severity === 'medium' ? 'text-[var(--state-warning)]'
                          : 'text-[var(--text-secondary)]')} />
                      <span className="flex-1">{a.message}</span>
                    </div>
                  ))
                )}
              </div>
            </div>
          </div>
        </>
      )}
    </div>
  );
}
