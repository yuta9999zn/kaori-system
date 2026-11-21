'use client';

// ============================================================================
// W4 — khối "Kiểm chứng mô hình" (backtest churn: chấm điểm RFM vs học máy)
// ----------------------------------------------------------------------------
// Mọi con số đọc thẳng từ block `model_report` mà ai-orchestrator ghi vào
// analysis_results (churn_ml.backtest_and_score). Màn KHÔNG tự tính lại chỉ
// số nào; phép tính duy nhất là phép chia hiển thị "gấp mấy lần đoán bừa"
// (precision / tỉ lệ rời bỏ thật) — vì precision đứng một mình nói dối khi
// gần như ai cũng rời đi.
//
// Dùng chung cho trang kết quả phân tích (/p2/analysis/runs/[id]) và bước 5
// wizard pipeline — trước W4 hai nơi tự render khối này thành thẻ số rời.
// ============================================================================

import React from 'react';
import { ShieldCheck, AlertTriangle, Info } from 'lucide-react';
import { Badge, cn } from '@/components/p2/foundation';
import { useLocale } from '@/lib/i18n/provider';

type Method = 'rfm' | 'ml';
type TFn = ReturnType<typeof useLocale>['t'];

export interface BacktestReport {
  method_used?: Method;
  trustworthy?: boolean | null;
  trust_note?: string;
  reason?: string;
  declined?: 'short_history' | 'few_customers' | 'one_outcome' | 'error';
  auc_ml?: number;
  auc_rfm?: number;
  churn_rate_test?: number;
  precision_ml?: number | null;
  recall_ml?: number | null;
  flagged_share_ml?: number | null;
  precision_rfm?: number | null;
  recall_rfm?: number | null;
  flagged_share_rfm?: number | null;
  data_start?: string;
  train_cutoff?: string;
  test_cutoff?: string;
  data_end?: string;
  n_train?: number;
  n_test?: number;
  horizon_days?: number;
  min_edge?: number;
  min_trust_auc?: number;
  // Lần chạy trước W4: precision/recall chỉ của ML, ngưỡng xác suất 0,5.
  precision?: number;
  recall?: number;
}

export function isBacktestBlock(b: { id?: string } | null | undefined): boolean {
  return b?.id === 'model_report';
}

const DAY_MS = 86_400_000;
// Đoạn "xem ai rời đi" chỉ dài 1 chu kỳ (90 ngày) — trên lịch sử nhiều năm
// nó mảnh tới mức không thấy. Giữ tối thiểu chừng này bề ngang; ngày ghi
// dưới trục nên trục không theo tỉ lệ cũng không làm sai thông tin.
const MIN_OUTCOME_SHARE = 0.14;

export function BacktestPanel({ data }: { data: BacktestReport }) {
  const { t, locale } = useLocale();
  const r = data ?? {};
  const pct = (v: number | null | undefined) =>
    v == null ? '—' : new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 1 }).format(v);
  const int = (v: number | null | undefined) =>
    v == null ? '—' : new Intl.NumberFormat(locale).format(v);
  const date = (iso?: string) =>
    iso ? new Date(`${iso}T00:00:00`).toLocaleDateString(locale) : '—';

  const declined = !!r.declined || (r.auc_ml == null && r.auc_rfm == null);
  const legacy = !declined && r.precision_ml === undefined && (r.precision != null || r.recall != null);
  const methodName = (m: Method) => t(m === 'ml' ? 'backtestPanel.methodMl' : 'backtestPanel.methodRfm');

  return (
    <div className="space-y-4">
      <div>
        <p className="font-serif text-base text-[var(--text-primary)]">{t('backtestPanel.title')}</p>
        <p className="text-xs text-[var(--text-secondary)] mt-0.5 leading-relaxed">
          {t('backtestPanel.subtitle')}
          {r.horizon_days != null && <> {t('backtestPanel.churnDefinition', { days: int(r.horizon_days) })}</>}
        </p>
      </div>

      {r.trust_note && <TrustBanner trustworthy={r.trustworthy} note={r.trust_note} />}

      {declined ? (
        <div className="p-3 rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-app)]/40 text-sm">
          <p className="font-medium text-[var(--text-primary)]">{t('backtestPanel.declinedTitle')}</p>
          {r.reason && <p className="text-[var(--text-secondary)] mt-1 leading-relaxed">{r.reason}</p>}
        </div>
      ) : (
        <>
          {r.data_start && r.train_cutoff && r.test_cutoff && r.data_end && (
            <Timeline r={r} date={date} int={int} t={t} />
          )}

          {r.churn_rate_test != null && (
            <p className="text-xs text-[var(--text-secondary)] leading-relaxed">
              {t('backtestPanel.baseRate', {
                pct: pct(r.churn_rate_test),
                n: int(r.n_test != null ? Math.round(r.churn_rate_test * r.n_test) : null),
              })}
            </p>
          )}

          <div className="overflow-x-auto">
            <table className="w-full text-sm border-collapse min-w-[520px]">
              <thead>
                <tr className="text-left text-[11px] uppercase tracking-wider text-[var(--text-secondary)]">
                  <th className="py-2 pr-3 font-medium">{t('backtestPanel.colMetric')}</th>
                  {(['rfm', 'ml'] as Method[]).map((m) => (
                    <th key={m} className="py-2 px-3 font-medium text-right whitespace-nowrap">
                      {methodName(m)}
                      {r.method_used === m && <Badge variant="current" className="ml-1.5 normal-case tracking-normal">{t('backtestPanel.inUse')}</Badge>}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-color)]/60">
                <MetricRow
                  label={t('backtestPanel.rowAuc')}
                  hint={[t('backtestPanel.rowAucCoin'),
                    r.min_trust_auc != null ? t('backtestPanel.rowAucTrust', { trust: pct(r.min_trust_auc) }) : null]
                    .filter(Boolean).join(' · ')}
                  rfm={pct(r.auc_rfm)} ml={pct(r.auc_ml)}
                />
                {!legacy && (
                  <MetricRow
                    label={t('backtestPanel.rowFlagged')}
                    rfm={pct(r.flagged_share_rfm)} ml={pct(r.flagged_share_ml)}
                  />
                )}
                <MetricRow
                  label={t('backtestPanel.rowPrecision')}
                  hint={r.churn_rate_test != null ? t('backtestPanel.rowPrecisionHint', { base: pct(r.churn_rate_test) }) : undefined}
                  rfm={legacy ? '—' : <PrecisionCell p={r.precision_rfm} flagged={r.flagged_share_rfm} base={r.churn_rate_test} pct={pct} t={t} locale={locale} />}
                  ml={legacy ? pct(r.precision) : <PrecisionCell p={r.precision_ml} flagged={r.flagged_share_ml} base={r.churn_rate_test} pct={pct} t={t} locale={locale} />}
                />
                <MetricRow
                  label={t('backtestPanel.rowRecall')}
                  rfm={legacy ? '—' : pct(r.recall_rfm)}
                  ml={pct(legacy ? r.recall : r.recall_ml)}
                />
              </tbody>
            </table>
          </div>

          {legacy && (
            <p className="text-xs text-[var(--color-warning-700)] leading-relaxed">{t('backtestPanel.legacyNote')}</p>
          )}

          {r.reason && (
            <p className="text-xs text-[var(--text-secondary)] leading-relaxed">
              <span className="font-medium text-[var(--text-primary)]">{t('backtestPanel.whyLabel')}</span> {r.reason}
            </p>
          )}
          {r.min_edge != null && (
            <p className="text-[11px] text-[var(--text-secondary)]">
              {t('backtestPanel.edgeNote', { edge: int(Math.round(r.min_edge * 100)) })}
            </p>
          )}
        </>
      )}
    </div>
  );
}

function TrustBanner({ trustworthy, note }: { trustworthy?: boolean | null; note: string }) {
  const tone = trustworthy === true ? 'good' : trustworthy === false ? 'bad' : 'unknown';
  const Icon = tone === 'good' ? ShieldCheck : tone === 'bad' ? AlertTriangle : Info;
  return (
    <div className={cn(
      'flex gap-2 p-3 rounded-md-custom border text-xs leading-relaxed',
      tone === 'good' && 'border-[var(--state-success)]/40 bg-[var(--state-success)]/10 text-[var(--color-success-700)]',
      tone === 'bad' && 'border-[var(--state-warning)]/40 bg-[var(--state-warning)]/10 text-[var(--color-warning-700)]',
      tone === 'unknown' && 'border-[var(--state-info)]/40 bg-[var(--state-info)]/10 text-[var(--color-info-700)]',
    )}>
      <Icon className="h-4 w-4 shrink-0 mt-px" />
      <span>{note}</span>
    </div>
  );
}

function MetricRow({ label, hint, rfm, ml }: {
  label: string; hint?: string; rfm: React.ReactNode; ml: React.ReactNode;
}) {
  return (
    <tr className="align-top">
      <td className="py-2.5 pr-3">
        <p className="text-[var(--text-primary)]">{label}</p>
        {hint && <p className="text-[11px] text-[var(--text-secondary)] mt-0.5">{hint}</p>}
      </td>
      <td className="py-2.5 px-3 text-right font-serif tabular-nums text-[var(--text-primary)]">{rfm}</td>
      <td className="py-2.5 px-3 text-right font-serif tabular-nums text-[var(--text-primary)]">{ml}</td>
    </tr>
  );
}

function PrecisionCell({ p, flagged, base, pct, t, locale }: {
  p?: number | null; flagged?: number | null; base?: number;
  pct: (v: number | null | undefined) => string;
  t: TFn;
  locale: string;
}) {
  // Không gắn Cao cho ai ≠ cảnh báo toàn sai (BE trả null, không phải 0).
  if (p == null) {
    return flagged === 0
      ? <span className="text-xs font-sans text-[var(--text-secondary)]">{t('backtestPanel.noneFlagged')}</span>
      : <>—</>;
  }
  const lift = base ? p / base : null;
  return (
    <>
      {pct(p)}
      {lift != null && (
        <span className="block text-[11px] font-sans text-[var(--text-secondary)]">
          {t('backtestPanel.lift', {
            x: new Intl.NumberFormat(locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 }).format(lift),
          })}
        </span>
      )}
    </>
  );
}

function Timeline({ r, date, int, t }: {
  r: BacktestReport;
  date: (iso?: string) => string;
  int: (v: number | null | undefined) => string;
  t: TFn;
}) {
  const ms = (iso: string) => new Date(`${iso}T00:00:00`).getTime();
  const total = Math.max(1, (ms(r.data_end!) - ms(r.data_start!)) / DAY_MS);
  const horizon = (ms(r.data_end!) - ms(r.test_cutoff!)) / DAY_MS;
  const outcome = Math.max(MIN_OUTCOME_SHARE, horizon / total) * 100;
  const rows = [
    { key: 'learn', label: t('backtestPanel.learnRow'), n: r.n_train, history: 100 - 2 * outcome, cutoff: r.train_cutoff, tail: outcome },
    { key: 'test', label: t('backtestPanel.testRow'), n: r.n_test, history: 100 - outcome, cutoff: r.test_cutoff, tail: 0 },
  ];
  return (
    <div className="p-3 rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-app)]/30 space-y-2">
      <p className="text-xs font-medium text-[var(--text-primary)]">{t('backtestPanel.timelineTitle')}</p>
      {rows.map((row) => (
        <div key={row.key} className="grid grid-cols-[88px_1fr] gap-2 items-center">
          <div className="text-xs">
            <p className="text-[var(--text-primary)]">{row.label}</p>
            <p className="text-[10px] text-[var(--text-secondary)]">{t('backtestPanel.customers', { n: int(row.n) })}</p>
          </div>
          <div className="flex h-7 rounded overflow-hidden text-[10px] leading-7">
            <div style={{ width: `${row.history}%` }}
              className="bg-[var(--text-secondary)]/15 text-[var(--text-secondary)] px-2 truncate"
              title={`${date(r.data_start)} → ${date(row.cutoff)}`}>
              {t('backtestPanel.historySeg', { until: date(row.cutoff) })}
            </div>
            <div style={{ width: `${outcome}%` }}
              className={cn('px-2 truncate text-[var(--text-primary)]',
                row.key === 'test' ? 'bg-[var(--primary-gold)]/45' : 'bg-[var(--primary-gold)]/25')}
              title={t('backtestPanel.outcomeSeg', { days: int(r.horizon_days) })}>
              {t('backtestPanel.outcomeSeg', { days: int(r.horizon_days) })}
            </div>
            {row.tail > 0 && <div style={{ width: `${row.tail}%` }} />}
          </div>
        </div>
      ))}
      <div className="grid grid-cols-[88px_1fr] gap-2">
        <span />
        <div className="flex justify-between text-[10px] text-[var(--text-secondary)] tabular-nums">
          <span>{date(r.data_start)}</span>
          <span>{date(r.data_end)}</span>
        </div>
      </div>
      <p className="text-[11px] text-[var(--text-secondary)] leading-relaxed">{t('backtestPanel.timelineNote')}</p>
    </div>
  );
}
