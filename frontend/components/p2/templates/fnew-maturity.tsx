'use client';

// ============================================================================
// /p2/maturity — Sức khoẻ doanh nghiệp (GĐ1b, spec 2026-08-11)
// ----------------------------------------------------------------------------
// Bản đồ sức khoẻ: Python chấm 5 trục từ dữ liệu THẬT của tenant, LLM chỉ
// viết nhận định từ số đã tính (K-3), gợi ý do Python sinh từ trục yếu.
// Trục thiếu dữ liệu hiện "Chưa đủ dữ liệu" + cách bổ sung — không chấm 0.
//
//   POST /api/v1/maturity/assess   → 202 {assessment_id, status: queued}
//   GET  /api/v1/maturity/latest   → kỳ mới nhất (404 khi chưa có)
//   GET  /api/v1/maturity/history  → chuỗi kỳ (sparkline tiến bộ)
// ============================================================================

import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  HeartPulse, RefreshCw, Sparkles, TrendingUp, Users, Database,
  BookOpen, Workflow, CircleHelp,
} from 'lucide-react';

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
}

interface Assessment {
  id:            string;
  status:        'running' | 'done' | 'error';
  stage:         string | null;
  scores:        AxisScore[];
  narrative:     string | null;
  suggestions:   Array<{ axis: string; text: string }>;
  error_message: string | null;
  created_at:    string | null;
  completed_at:  string | null;
}

const AXIS_ICONS: Record<string, React.ComponentType<{ className?: string }>> = {
  revenue: TrendingUp, customer: Users, data_quality: Database,
  knowledge: BookOpen, operations: Workflow,
};

const STAGE_ORDER = ['so_khai', 'van_hanh', 'tang_truong', 'toi_uu'];

export default function MaturityPage() {
  const t = useT();
  const [current, setCurrent]   = useState<Assessment | null>(null);
  const [history, setHistory]   = useState<Assessment[]>([]);
  const [loading, setLoading]   = useState(true);
  const [starting, setStarting] = useState(false);
  const [error, setError]       = useState<ProblemDetails | null>(null);
  const pollRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const load = useCallback(async () => {
    try {
      const latest = await api<Assessment>('/api/v1/maturity/latest');
      setCurrent(latest);
      const h = await api<{ items: Assessment[] }>('/api/v1/maturity/history?limit=12');
      setHistory(h.items);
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

  // Poll 5s khi đang chạy — dừng khi terminal.
  useEffect(() => {
    if (current?.status === 'running' && !pollRef.current) {
      pollRef.current = setInterval(async () => {
        const latest = await load();
        if (latest && latest.status !== 'running' && pollRef.current) {
          clearInterval(pollRef.current);
          pollRef.current = null;
        }
      }, 5000);
    }
    return () => {
      if (pollRef.current) { clearInterval(pollRef.current); pollRef.current = null; }
    };
  }, [current?.status, load]);

  const startAssess = useCallback(async () => {
    setStarting(true);
    setError(null);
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

  const stageLabel = (stage: string | null) =>
    stage ? t(`maturityPage.stage_${stage}`) : t('maturityPage.stageUnknown');

  return (
    <div className="space-y-6">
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
        <div className="text-sm text-muted-foreground">{t('maturityPage.loading')}</div>
      ) : !current ? (
        <div className="rounded-xl border border-border bg-card p-10 text-center space-y-3">
          <HeartPulse className="h-10 w-10 mx-auto text-primary" />
          <p className="font-medium">{t('maturityPage.emptyTitle')}</p>
          <p className="text-sm text-muted-foreground">{t('maturityPage.emptyDesc')}</p>
        </div>
      ) : (
        <>
          {/* Stage badge + progress dots */}
          <div className="rounded-xl border border-border bg-card p-5 flex flex-wrap items-center gap-4">
            <Badge variant={current.stage ? 'success' : 'default'} className="text-sm px-3 py-1">
              {stageLabel(current.stage)}
            </Badge>
            <div className="flex items-center gap-1.5">
              {STAGE_ORDER.map((s) => (
                <span key={s} title={t(`maturityPage.stage_${s}`)}
                  className={cn('h-2 w-8 rounded-full',
                    current.stage && STAGE_ORDER.indexOf(s) <= STAGE_ORDER.indexOf(current.stage)
                      ? 'bg-primary' : 'bg-muted')} />
              ))}
            </div>
            {current.status === 'error' && (
              <span className="text-sm text-destructive">{current.error_message}</span>
            )}
            {current.completed_at && (
              <span className="text-xs text-muted-foreground ml-auto">
                {t('maturityPage.assessedAt')} {new Date(current.completed_at).toLocaleString()}
              </span>
            )}
          </div>

          {/* 5 trục */}
          <div className="grid gap-3">
            {current.scores.map((a) => {
              const Icon = AXIS_ICONS[a.axis] ?? CircleHelp;
              return (
                <div key={a.axis} className="rounded-xl border border-border bg-card p-4">
                  <div className="flex items-center gap-3">
                    <Icon className="h-5 w-5 text-primary shrink-0" />
                    <span className="font-medium min-w-44">{t(`maturityPage.axis_${a.axis}`)}</span>
                    {a.insufficient ? (
                      <span className="text-sm text-muted-foreground italic" title={a.how_to_fill ?? ''}>
                        {t('maturityPage.insufficient')}
                      </span>
                    ) : (
                      <>
                        <div className="flex-1 h-2.5 rounded-full bg-muted overflow-hidden">
                          <div className="h-full rounded-full bg-primary transition-all"
                               style={{ width: `${a.score ?? 0}%` }} />
                        </div>
                        <span className="font-semibold tabular-nums w-12 text-right">
                          {a.score?.toFixed(0)}
                        </span>
                      </>
                    )}
                  </div>
                  {a.insufficient && a.how_to_fill && (
                    <p className="text-sm text-muted-foreground mt-2 ml-8">→ {a.how_to_fill}</p>
                  )}
                </div>
              );
            })}
          </div>

          {/* Nhận định AI (K-24 disclosure) */}
          <div className="rounded-xl border border-border bg-card p-5 space-y-2">
            <div className="flex items-center gap-2">
              <Sparkles className="h-4 w-4 text-primary" />
              <span className="font-medium">{t('maturityPage.narrativeTitle')}</span>
              <Badge variant="info" className="text-xs">{t('maturityPage.aiBadge')}</Badge>
            </div>
            <p className="text-sm leading-relaxed whitespace-pre-wrap">
              {current.narrative ?? t('maturityPage.narrativePending')}
            </p>
          </div>

          {/* Gợi ý hướng đi */}
          {current.suggestions.length > 0 && (
            <div className="grid gap-3 md:grid-cols-3">
              {current.suggestions.map((s, i) => (
                <div key={i} className="rounded-xl border border-border bg-card p-4 space-y-1.5">
                  <span className="text-xs uppercase tracking-wide text-muted-foreground">
                    {t('maturityPage.suggestionLabel')} {i + 1} · {t(`maturityPage.axis_${s.axis}`)}
                  </span>
                  <p className="text-sm">{s.text}</p>
                </div>
              ))}
            </div>
          )}

          {/* Lịch sử kỳ */}
          {history.length > 1 && (
            <div className="rounded-xl border border-border bg-card p-5">
              <p className="font-medium mb-3">{t('maturityPage.historyTitle')}</p>
              <div className="flex items-end gap-2 h-20">
                {[...history].reverse().map((h) => {
                  const scored = h.scores.filter((a) => !a.insufficient && a.score !== null);
                  const avg = scored.length
                    ? scored.reduce((s, a) => s + (a.score ?? 0), 0) / scored.length : 0;
                  return (
                    <div key={h.id}
                      title={`${stageLabel(h.stage)} — ${h.created_at ? new Date(h.created_at).toLocaleDateString() : ''}`}
                      className={cn('w-6 rounded-t', h.id === current.id ? 'bg-primary' : 'bg-muted-foreground/40')}
                      style={{ height: `${Math.max(avg, 4)}%` }} />
                  );
                })}
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}
