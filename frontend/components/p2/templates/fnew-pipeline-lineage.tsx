'use client';

// ============================================================================
// /p2/pipelines/[id]/lineage — W2 "Dấu vết làm sạch"
// ----------------------------------------------------------------------------
// Từng lần áp luật của lần làm sạch MỚI NHẤT, theo đúng thứ tự chạy: luật nào,
// cột nào, chạm bao nhiêu dòng, mất bao lâu, kèm tối đa 3 mẫu trước/sau.
// BE: GET /api/v1/pipelines/{run_id}/lineage (data-pipeline, mig 151).
// Tên + mô tả luật lấy từ API (rule catalog), không map cứng ở FE.
// ============================================================================

import React, { useEffect, useState } from 'react';
import { useParams } from 'next/navigation';
import { ChevronLeft, ChevronDown, ChevronRight, History, Info, Loader2 } from 'lucide-react';

import { Button, Badge, ErrorBanner, api, type ProblemDetails } from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { fmtInt } from '@/lib/format';
import { useT } from '@/lib/i18n/provider';

interface Sample {
  row: number;
  column: string | null;
  before: unknown;
  after: unknown;
}

interface Step {
  seq: number;
  file_id: string;
  sheet_name: string | null;
  rule_id: string;
  rule_name: string;
  rule_description: string | null;
  category: string;
  column: string | null;
  rows_touched: number;
  duration_ms: number | null;
  samples: Sample[];
}

interface Lineage {
  run_id: string;
  filename: string | null;
  status: string;
  row_count_bronze: number | null;
  row_count_silver: number | null;
  apply_id: string | null;
  applied_at: string | null;
  legacy: boolean;
  steps: Step[];
  totals: { steps: number; rules: number; files: number; rows_touched: number; duration_ms: number | null };
}

// ∅ = ô trống (null). Chuỗi rỗng "" là một GIÁ TRỊ khác — TRIM_WHITESPACE
// đổi "" → ô trống, gộp cả hai thành ∅ thì mẫu đọc như "không đổi gì".
function show(v: unknown): string {
  if (v === null || v === undefined) return '∅';
  if (v === '') return '""';
  if (typeof v === 'object') return JSON.stringify(v);
  return String(v);
}

function fmtMs(ms: number | null | undefined): string {
  if (ms == null) return '—';
  return ms >= 1000 ? `${(ms / 1000).toLocaleString('vi-VN', { maximumFractionDigits: 1 })} s` : `${fmtInt(ms)} ms`;
}

export default function PipelineLineage() {
  const t = useT();
  const params = useParams();
  const runId = String(params?.id ?? '');
  const [data, setData] = useState<Lineage | null>(null);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);
  const [open, setOpen] = useState<Set<number>>(new Set());
  // Mặc định chỉ hiện bước có thay đổi — một luật theo cột chạy trên mọi cột
  // nên phần lớn dòng là "không đổi" và che mất các bước đáng xem. Một nút
  // hiện lại toàn bộ: không bước nào bị giấu hẳn.
  const [showIdle, setShowIdle] = useState(false);

  useEffect(() => {
    if (!runId) return;
    api<Lineage>(`/api/v1/pipelines/${runId}/lineage`)
      .then((d) => {
        setData(d);
        // Mở sẵn bước chạm nhiều dòng nhất (có mẫu) để người xem thấy ngay mẫu
        // trông thế nào — thường là bước đổi định dạng ngày/tiền, đáng xem nhất.
        const top = d.steps
          .filter((s) => s.rows_touched > 0 && s.samples.length > 0)
          .sort((a, b) => b.rows_touched - a.rows_touched)[0];
        if (top) setOpen(new Set([top.seq]));
      })
      .catch((e: ProblemDetails) => setProblem(e));
  }, [runId]);

  const toggle = (seq: number) =>
    setOpen((prev) => {
      const next = new Set(prev);
      if (next.has(seq)) next.delete(seq); else next.add(seq);
      return next;
    });

  const multiFile = (data?.totals.files ?? 0) > 1;
  const idleCount = data ? data.steps.filter((s) => s.rows_touched === 0).length : 0;
  const visibleSteps = data ? data.steps.filter((s) => showIdle || s.rows_touched > 0) : [];

  return (
    <>
      <PageHeader
        title={t('pipelineLineage.title')}
        description={t('pipelineLineage.description')}
        actions={
          <Button variant="secondary" onClick={() => (window.location.href = `/p2/pipelines/${runId}/step-3-clean`)}>
            <ChevronLeft className="w-4 h-4 mr-1" /> {t('pipelineLineage.back')}
          </Button>
        }
      />

      <div className="px-6 lg:px-8 py-6 max-w-6xl mx-auto space-y-4">
        {problem && <ErrorBanner problem={problem} />}

        {!data && !problem && (
          <p className="text-[12px] text-[var(--text-secondary)] flex items-center gap-1.5">
            <Loader2 className="w-3 h-3 animate-spin" /> {t('pipelineLineage.loading')}
          </p>
        )}

        {data && (
          <>
            <section className="grid grid-cols-2 md:grid-cols-4 gap-3">
              {[
                { k: 'pipelineLineage.statSteps', v: fmtInt(data.totals.steps) },
                { k: 'pipelineLineage.statRules', v: fmtInt(data.totals.rules) },
                { k: 'pipelineLineage.statRowsTouched', v: fmtInt(data.totals.rows_touched) },
                { k: 'pipelineLineage.statDuration', v: fmtMs(data.totals.duration_ms) },
              ].map((x) => (
                <div key={x.k} className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-4">
                  <p className="text-[11px] text-[var(--text-secondary)]">{t(x.k)}</p>
                  <p className="text-xl font-serif text-[var(--text-primary)] tabular-nums mt-1">{x.v}</p>
                </div>
              ))}
            </section>

            <p className="text-[12px] text-[var(--text-secondary)]">
              {data.filename && <span className="font-medium text-[var(--text-primary)]">{data.filename}</span>}
              {data.filename && ' · '}
              {t('pipelineLineage.rowFlow', {
                bronze: fmtInt(data.row_count_bronze),
                silver: fmtInt(data.row_count_silver),
              })}
              {data.applied_at && ` · ${t('pipelineLineage.appliedAt', { when: new Date(data.applied_at).toLocaleString('vi-VN') })}`}
            </p>

            {data.legacy && (
              <div className="flex items-start gap-2 rounded-lg-custom border border-[var(--state-warning)]/30 bg-[var(--state-warning)]/10 p-3 text-[12px] text-[var(--text-primary)]">
                <Info className="w-4 h-4 mt-0.5 shrink-0" /> {t('pipelineLineage.legacyNote')}
              </div>
            )}

            {data.steps.length === 0 ? (
              <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-8 text-center">
                <History className="w-8 h-8 mx-auto text-[var(--text-secondary)] mb-2" />
                <p className="text-sm text-[var(--text-primary)]">{t('pipelineLineage.emptyTitle')}</p>
                <p className="text-[12px] text-[var(--text-secondary)] mt-1">{t('pipelineLineage.emptyHint')}</p>
              </div>
            ) : (
              <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom overflow-x-auto">
                <table className="w-full text-[13px]">
                  <thead>
                    <tr className="text-left text-[11px] text-[var(--text-secondary)] border-b border-[var(--border-color)]">
                      <th className="px-3 py-2 w-10">#</th>
                      <th className="px-3 py-2">{t('pipelineLineage.colRule')}</th>
                      <th className="px-3 py-2">{t('pipelineLineage.colColumn')}</th>
                      {multiFile && <th className="px-3 py-2">{t('pipelineLineage.colSheet')}</th>}
                      <th className="px-3 py-2 text-right">{t('pipelineLineage.colRowsTouched')}</th>
                      <th className="px-3 py-2 text-right">{t('pipelineLineage.colDuration')}</th>
                      <th className="px-3 py-2">{t('pipelineLineage.colSamples')}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {visibleSteps.map((s) => {
                      const isOpen = open.has(s.seq);
                      const idle = s.rows_touched === 0;
                      return (
                        <React.Fragment key={s.seq}>
                          <tr className={`border-b border-[var(--border-color)]/60 align-top ${idle ? 'text-[var(--text-secondary)]' : 'text-[var(--text-primary)]'}`}>
                            <td className="px-3 py-2 tabular-nums">{s.seq}</td>
                            <td className="px-3 py-2">
                              <div className="font-medium" title={s.rule_description ?? undefined}>{s.rule_name}</div>
                              <div className="text-[11px] text-[var(--text-secondary)] font-mono">{s.rule_id}</div>
                            </td>
                            <td className="px-3 py-2 font-mono text-[12px]">{s.column ?? t('pipelineLineage.wholeRow')}</td>
                            {multiFile && <td className="px-3 py-2">{s.sheet_name ?? '—'}</td>}
                            <td className="px-3 py-2 text-right tabular-nums">
                              {idle ? <Badge variant="default">{t('pipelineLineage.noChange')}</Badge> : fmtInt(s.rows_touched)}
                            </td>
                            <td className="px-3 py-2 text-right tabular-nums">{fmtMs(s.duration_ms)}</td>
                            <td className="px-3 py-2">
                              {s.samples.length > 0 ? (
                                <button
                                  onClick={() => toggle(s.seq)}
                                  className="inline-flex items-center gap-1 text-[12px] text-[var(--primary-gold-dark)] hover:underline"
                                  aria-expanded={isOpen}
                                >
                                  {isOpen ? <ChevronDown className="w-3.5 h-3.5" /> : <ChevronRight className="w-3.5 h-3.5" />}
                                  {t('pipelineLineage.sampleCount', { count: s.samples.length })}
                                </button>
                              ) : (
                                <span className="text-[12px] text-[var(--text-secondary)]">—</span>
                              )}
                            </td>
                          </tr>
                          {isOpen && s.samples.length > 0 && (
                            <tr className="border-b border-[var(--border-color)]/60 bg-[var(--bg-inner)]">
                              <td />
                              <td colSpan={multiFile ? 6 : 5} className="px-3 py-2">
                                <ul className="space-y-1.5">
                                  {s.samples.map((x, i) => (
                                    <li key={i} className="text-[12px] flex flex-wrap items-baseline gap-x-2 gap-y-0.5">
                                      <span className="text-[var(--text-secondary)] tabular-nums">
                                        {t('pipelineLineage.sampleRow', { row: fmtInt(x.row) })}
                                        {x.column && s.column === null ? ` · ${x.column}` : ''}
                                      </span>
                                      {x.after === null && x.column === null ? (
                                        <>
                                          <Badge variant="warning">{t('pipelineLineage.rowRemoved')}</Badge>
                                          <code className="font-mono text-[11px] break-all text-[var(--text-secondary)]">{show(x.before)}</code>
                                        </>
                                      ) : (
                                        <>
                                          <code className="font-mono text-[11px] break-all line-through decoration-[var(--state-error)]/60 text-[var(--text-secondary)]">{show(x.before)}</code>
                                          <span aria-hidden className="text-[var(--text-secondary)]">→</span>
                                          <code className="font-mono text-[11px] break-all text-[var(--text-primary)]">{show(x.after)}</code>
                                        </>
                                      )}
                                    </li>
                                  ))}
                                </ul>
                              </td>
                            </tr>
                          )}
                        </React.Fragment>
                      );
                    })}
                  </tbody>
                </table>
                {idleCount > 0 && (
                  <div className="px-3 py-2 border-t border-[var(--border-color)]/60">
                    <button
                      onClick={() => setShowIdle((v) => !v)}
                      className="text-[12px] text-[var(--primary-gold-dark)] hover:underline"
                    >
                      {showIdle
                        ? t('pipelineLineage.hideIdle')
                        : t('pipelineLineage.showIdle', { count: idleCount })}
                    </button>
                  </div>
                )}
              </div>
            )}

            <p className="text-[11px] text-[var(--text-secondary)]">{t('pipelineLineage.footnote')}</p>
          </>
        )}
      </div>
    </>
  );
}
