'use client';

// ============================================================================
// /p2/dossiers/[id] — Bộ hồ sơ gọi vốn: gắn tài liệu → phân tích → báo cáo
// ----------------------------------------------------------------------------
// Màn hình chính của lõi mới (mig 145). Ba khối theo đúng thứ tự người dùng
// đi qua:
//
//   1. Bản đồ hồ sơ  — 6 ô loại tài liệu, mỗi ô gắn đúng MỘT bản hiện hành.
//                      Gắn bản mới cho loại đã có = thay bản cũ (BE upsert
//                      theo (dossier_id, doc_kind)), đúng quy tắc tài liệu tĩnh.
//   2. Phân tích     — POST /analyze trả 202, việc chạy nền. Vì thế màn hình
//                      POLL trạng thái, KHÔNG chờ response. Qwen chạy local
//                      trên máy pilot mất vài phút cho một bộ đầy đủ, nên có
//                      đồng hồ đếm để người dùng biết máy vẫn đang chạy.
//   3. Báo cáo A-F   — mâu thuẫn chéo lên trước tiên vì đó là thứ khách trả
//                      tiền để thấy; phần "chưa đủ căn cứ" (F) không giấu đi,
//                      thà nói thiếu còn hơn đoán (K-3).
//
// Danh sách 6 loại lấy từ GET /dossier-kinds — FE không giữ bản sao.
// Tài liệu chọn từ Kho (GET /document-repository/search), không upload lại:
// text đã trích ở Stage 6 nằm sẵn trong bronze_files.metadata.docsage_text,
// BE phân tích đọc từ đó.
// ============================================================================

import React, { useCallback, useEffect, useRef, useState } from 'react';
import Link from 'next/link';
import { useParams } from 'next/navigation';
import {
  ChevronLeft, RefreshCw, Sparkles, Search, X, Paperclip, Replace, Trash2,
  AlertTriangle, ShieldAlert, Grid2x2, ListChecks, HelpCircle, Quote,
  CheckCircle2, Circle, Clock,
} from 'lucide-react';

import {
  Button, Badge, Input, ErrorBanner, cn, api, type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { useT } from '@/lib/i18n/provider';

// ─────────────────────────── types ──────────────────────────────────────
type DossierStatus = 'draft' | 'analyzing' | 'ready' | 'failed';
type Severity      = 'high' | 'medium' | 'low';

interface KindItem {
  doc_kind:          string;
  label_vi:          string;
  required:          boolean;
  expected_sections: string[];
}

interface Member {
  doc_id:         string;
  doc_kind:       string;
  doc_kind_label: string;
  name_vi:        string;
}

interface DossierDetail {
  dossier_id:   string;
  external_ref: string;
  name_vi:      string;
  stage:        string;
  status:       DossierStatus;
  note:         string | null;
  created_at:   string;
  members:      Member[];
}

interface ClaimSource {
  doc_id:         string;
  doc_kind:       string;
  doc_kind_label: string;
  value_text:     string;
  quote:          string;
}

interface Finding {
  type:      'contradiction' | 'unverifiable';
  kind:      'cross_document' | 'derived';
  severity:  Severity;
  claim_key: string;
  label_vi:  string;
  message:   string;
  gap_pct?:  number;
  sources:   ClaimSource[];
}

interface Claim {
  key:        string;
  doc_id:     string;
  doc_kind:   string;
  value_num:  number | null;
  value_text: string;
  unit:       string;
  quote:      string;
}

interface Report {
  report_id: string;
  readiness: number;
  coverage: {
    items: Array<KindItem & { present: boolean }>;
    present_count: number;
    total_count: number;
    missing_required: string[];
  };
  claims:         Claim[];
  contradictions: Finding[];
  risks:          Array<{ keyword: string; severity: Severity; snippet: string; doc_kind: string }>;
  framework:      { primary?: string; strengths?: string[]; weaknesses?: string[];
                    opportunities?: string[]; threats?: string[] };
  next_steps:     Array<{ priority: number; action: string; why: string; fixes: string }>;
  gaps:           Array<{ kind: string; label_vi: string; message: string }>;
  model:          string;
  degraded:       boolean;
  created_at:     string;
}

interface RepoDoc {
  doc_id:   string;
  name_vi:  string;
  doc_type: string | null;
  path:     string;
}

const STATUS_VARIANT: Record<DossierStatus, 'default' | 'warning' | 'success' | 'error'> = {
  draft: 'default', analyzing: 'warning', ready: 'success', failed: 'error',
};

const SEVERITY_VARIANT: Record<Severity, 'error' | 'warning' | 'default'> = {
  high: 'error', medium: 'warning', low: 'default',
};

function stageKey(stage: string): string {
  switch (stage) {
    case 'pre_seed': return 'templatesFnewDossierHub.stagePreSeed';
    case 'seed':     return 'templatesFnewDossierHub.stageSeed';
    case 'series_a': return 'templatesFnewDossierHub.stageSeriesA';
    default:         return 'templatesFnewDossierHub.stageOther';
  }
}

/** Ngưỡng màu điểm sẵn sàng — chỉ để đọc nhanh, con số vẫn hiện nguyên. */
function readinessTone(pct: number): string {
  if (pct >= 80) return 'text-[var(--color-success-700)]';
  if (pct >= 50) return 'text-[var(--color-warning-700)]';
  return 'text-[var(--color-danger-700)]';
}

function Section({
  icon: Icon, title, hint, children, tone,
}: {
  icon: React.ElementType; title: string; hint?: string;
  children: React.ReactNode; tone?: 'danger';
}) {
  return (
    <section className={cn(
      'rounded-md-custom border bg-[var(--bg-card)] overflow-hidden',
      tone === 'danger' ? 'border-[var(--state-error)]/40' : 'border-[var(--border-color)]',
    )}>
      <div className="flex items-start gap-2 px-4 py-3 border-b border-[var(--border-color)]">
        <Icon className="w-4 h-4 mt-0.5 text-[var(--text-secondary)] shrink-0" />
        <div className="min-w-0">
          <h2 className="text-sm font-medium text-[var(--text-primary)]">{title}</h2>
          {hint && <p className="text-xs text-[var(--text-secondary)] mt-0.5">{hint}</p>}
        </div>
      </div>
      {children}
    </section>
  );
}

// ─────────────────────────── doc picker ─────────────────────────────────
function DocPicker({
  kind, onPick, onClose,
}: {
  kind: KindItem;
  onPick: (doc: RepoDoc) => void;
  onClose: () => void;
}) {
  const t = useT();
  const [q, setQ]             = useState('');
  const [docs, setDocs]       = useState<RepoDoc[] | null>(null);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);

  useEffect(() => {
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void api<{ items: RepoDoc[] }>(
        `/api/v1/document-repository/search?q=${encodeURIComponent(q.trim())}&limit=50`)
        .then((r) => { if (!cancelled) { setDocs(r.items ?? []); setProblem(null); } })
        .catch((err) => { if (!cancelled) setProblem(err as ProblemDetails); });
    }, q ? 300 : 0);   // gõ tới đâu tìm tới đó, nhưng đừng bắn mỗi phím một request
    return () => { cancelled = true; window.clearTimeout(timer); };
  }, [q]);

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/30 p-4"
         role="dialog" aria-modal="true" onClick={onClose}>
      <div className="w-full max-w-lg rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] shadow-lg"
           onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center gap-2 px-4 py-3 border-b border-[var(--border-color)]">
          <Paperclip className="w-4 h-4 text-[var(--text-secondary)]" />
          <h3 className="text-sm font-medium text-[var(--text-primary)] flex-1 truncate">
            {t('templatesFnewDossierDetail.pickerTitle', { kind: kind.label_vi })}
          </h3>
          <button onClick={onClose} aria-label={t('common.close')}
                  className="text-[var(--text-secondary)] hover:text-[var(--text-primary)]">
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="p-4 space-y-3">
          <div className="relative">
            <Search className="w-4 h-4 absolute left-3 top-3 text-[var(--text-secondary)]" />
            <Input
              value={q}
              autoFocus
              onChange={(e) => setQ(e.target.value)}
              placeholder={t('templatesFnewDossierDetail.pickerSearch')}
              className="pl-9"
            />
          </div>

          <ErrorBanner problem={problem} />

          <div className="max-h-72 overflow-y-auto -mx-1">
            {docs === null ? (
              <p className="px-3 py-6 text-center text-sm text-[var(--text-secondary)]">
                {t('common.loading')}
              </p>
            ) : docs.length === 0 ? (
              <p className="px-3 py-6 text-center text-sm text-[var(--text-secondary)]">
                {t('templatesFnewDossierDetail.pickerEmpty')}
              </p>
            ) : (
              <ul className="divide-y divide-[var(--border-color)]">
                {docs.map((d) => (
                  <li key={d.doc_id}>
                    <button
                      onClick={() => onPick(d)}
                      className="w-full text-left px-3 py-2.5 hover:bg-[var(--bg-app)] transition-colors">
                      <div className="text-sm text-[var(--text-primary)] truncate">{d.name_vi}</div>
                      <div className="text-xs text-[var(--text-secondary)] truncate">{d.path}</div>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>

          <p className="text-xs text-[var(--text-secondary)]">
            {t('templatesFnewDossierDetail.pickerHint')}{' '}
            <Link href="/p2/documents" className="underline">
              {t('templatesFnewDossierDetail.pickerRepoLink')}
            </Link>
          </p>
        </div>
      </div>
    </div>
  );
}

// ─────────────────────────── page ───────────────────────────────────────
export default function DossierDetailPage() {
  const t = useT();
  const params = useParams<{ id: string }>();
  const dossierId = params?.id;

  const [dossier, setDossier] = useState<DossierDetail | null>(null);
  const [kinds, setKinds]     = useState<KindItem[]>([]);
  const [report, setReport]   = useState<Report | null>(null);
  const [loading, setLoading] = useState(true);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);
  const [busyKind, setBusyKind]   = useState<string | null>(null);
  const [pickerKind, setPicker]   = useState<KindItem | null>(null);
  const [elapsed, setElapsed]     = useState(0);
  const pollRef = useRef<number | null>(null);

  const loadDossier = useCallback(async () => {
    if (!dossierId) return;
    try {
      const d = await api<DossierDetail>(`/api/v1/dossiers/${dossierId}`);
      setDossier(d);
      setProblem(null);
    } catch (err) {
      setProblem(err as ProblemDetails);
    } finally {
      setLoading(false);
    }
  }, [dossierId]);

  // 404 = chưa phân tích lần nào, không phải lỗi — nuốt và để report = null.
  const loadReport = useCallback(async () => {
    if (!dossierId) return;
    try {
      setReport(await api<Report>(`/api/v1/dossiers/${dossierId}/report`));
    } catch {
      setReport(null);
    }
  }, [dossierId]);

  useEffect(() => {
    void loadDossier();
    void loadReport();
    void api<{ items: KindItem[] }>('/api/v1/dossier-kinds')
      .then((r) => setKinds(r.items ?? []))
      .catch(() => setKinds([]));
  }, [loadDossier, loadReport]);

  // Phân tích chạy nền → poll cho tới khi trạng thái thôi 'analyzing'. 5s/lần:
  // một bộ 6 tài liệu qua Qwen local mất vài phút, poll dày hơn chỉ tốn request.
  useEffect(() => {
    const analyzing = dossier?.status === 'analyzing';
    if (!analyzing) {
      if (pollRef.current) { window.clearInterval(pollRef.current); pollRef.current = null; }
      setElapsed(0);
      return;
    }
    if (pollRef.current) return;
    const startedAt = Date.now();
    pollRef.current = window.setInterval(() => {
      setElapsed(Math.floor((Date.now() - startedAt) / 1000));
      void loadDossier();
    }, 5000);
    return () => {
      if (pollRef.current) { window.clearInterval(pollRef.current); pollRef.current = null; }
    };
  }, [dossier?.status, loadDossier]);

  // Vừa chạy xong → kéo báo cáo mới về.
  const prevStatus = useRef<DossierStatus | null>(null);
  useEffect(() => {
    const now = dossier?.status ?? null;
    if (prevStatus.current === 'analyzing' && now === 'ready') void loadReport();
    prevStatus.current = now;
  }, [dossier?.status, loadReport]);

  async function attach(kind: KindItem, doc: RepoDoc) {
    setPicker(null);
    setBusyKind(kind.doc_kind);
    setProblem(null);
    try {
      await api(`/api/v1/dossiers/${dossierId}/members`, {
        method: 'POST',
        body: JSON.stringify({ doc_id: doc.doc_id, doc_kind: kind.doc_kind }),
      });
      await loadDossier();
    } catch (err) {
      setProblem(err as ProblemDetails);
    } finally {
      setBusyKind(null);
    }
  }

  async function detach(kind: KindItem) {
    setBusyKind(kind.doc_kind);
    setProblem(null);
    try {
      await api(`/api/v1/dossiers/${dossierId}/members/${kind.doc_kind}`, { method: 'DELETE' });
      await loadDossier();
    } catch (err) {
      setProblem(err as ProblemDetails);
    } finally {
      setBusyKind(null);
    }
  }

  async function analyze() {
    setProblem(null);
    try {
      await api(`/api/v1/dossiers/${dossierId}/analyze`, { method: 'POST' });
      // 202 — BE đã chuyển sang 'analyzing'; kéo về để bật vòng poll.
      await loadDossier();
    } catch (err) {
      setProblem(err as ProblemDetails);
    }
  }

  const memberByKind = new Map((dossier?.members ?? []).map((m) => [m.doc_kind, m]));
  const attachedCount = dossier?.members.length ?? 0;
  const analyzing = dossier?.status === 'analyzing';

  if (loading && !dossier) {
    return <p className="px-6 py-10 text-sm text-[var(--text-secondary)]">{t('common.loading')}</p>;
  }

  return (
    <>
      <PageHeader
        title={dossier?.name_vi ?? t('templatesFnewDossierDetail.title')}
        description={dossier
          ? `${dossier.external_ref} · ${t(stageKey(dossier.stage))}`
          : undefined}
        actions={
          <>
            <Link href="/p2/dossiers">
              <Button variant="tertiary" size="sm">
                <ChevronLeft className="w-4 h-4 mr-1" />{t('common.back')}
              </Button>
            </Link>
            <Button variant="secondary" size="sm"
                    onClick={() => { void loadDossier(); void loadReport(); }}>
              <RefreshCw className="w-4 h-4 mr-1.5" />{t('common.refresh')}
            </Button>
            <Button size="sm" onClick={() => void analyze()}
                    disabled={analyzing || attachedCount === 0}>
              <Sparkles className={cn('w-4 h-4 mr-1.5', analyzing && 'animate-pulse')} />
              {analyzing
                ? t('templatesFnewDossierDetail.analyzing')
                : t('templatesFnewDossierDetail.analyze')}
            </Button>
          </>
        }
      />

      <div className="px-6 lg:px-8 py-6 space-y-6 max-w-5xl">
        <ErrorBanner problem={problem} />

        {dossier && (
          <div className="flex items-center gap-2 text-xs text-[var(--text-secondary)]">
            <Badge variant={STATUS_VARIANT[dossier.status] ?? 'default'}>
              {t(`templatesFnewDossierHub.status_${dossier.status}`)}
            </Badge>
            {analyzing && (
              <span className="inline-flex items-center gap-1">
                <Clock className="w-3 h-3" />
                {t('templatesFnewDossierDetail.elapsed', { s: elapsed })}
                {' · '}{t('templatesFnewDossierDetail.analyzingHint')}
              </span>
            )}
            {dossier.status === 'failed' && (
              <span>{t('templatesFnewDossierDetail.failedHint')}</span>
            )}
          </div>
        )}

        {/* ── A. Bản đồ hồ sơ ─────────────────────────────────────────── */}
        <Section icon={ListChecks}
                 title={t('templatesFnewDossierDetail.coverageTitle')}
                 hint={t('templatesFnewDossierDetail.coverageHint',
                         { n: attachedCount, total: kinds.length || 6 })}>
          <ul className="divide-y divide-[var(--border-color)]">
            {kinds.map((k) => {
              const m = memberByKind.get(k.doc_kind);
              const busy = busyKind === k.doc_kind;
              return (
                <li key={k.doc_kind} className="flex items-start gap-3 px-4 py-3">
                  {m
                    ? <CheckCircle2 className="w-4 h-4 mt-0.5 text-[var(--color-success-700)] shrink-0" />
                    : <Circle className="w-4 h-4 mt-0.5 text-[var(--text-secondary)]/50 shrink-0" />}
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="text-sm text-[var(--text-primary)]">{k.label_vi}</span>
                      {k.required
                        ? <Badge variant="default">{t('templatesFnewDossierDetail.required')}</Badge>
                        : <Badge variant="default">{t('templatesFnewDossierDetail.optional')}</Badge>}
                    </div>
                    <div className="text-xs text-[var(--text-secondary)] truncate mt-0.5">
                      {m ? m.name_vi : k.expected_sections.join(' · ')}
                    </div>
                  </div>
                  <div className="flex items-center gap-1 shrink-0">
                    <Button variant="tertiary" size="sm" isLoading={busy}
                            onClick={() => setPicker(k)}>
                      {m
                        ? <><Replace className="w-3.5 h-3.5 mr-1" />{t('templatesFnewDossierDetail.replace')}</>
                        : <><Paperclip className="w-3.5 h-3.5 mr-1" />{t('templatesFnewDossierDetail.attach')}</>}
                    </Button>
                    {m && (
                      <Button variant="tertiary" size="sm" disabled={busy}
                              onClick={() => void detach(k)}
                              aria-label={t('templatesFnewDossierDetail.remove')}>
                        <Trash2 className="w-3.5 h-3.5" />
                      </Button>
                    )}
                  </div>
                </li>
              );
            })}
          </ul>
        </Section>

        {!report ? (
          <div className="rounded-md-custom border border-dashed border-[var(--border-color)] px-4 py-10 text-center">
            <p className="text-sm text-[var(--text-primary)]">
              {t('templatesFnewDossierDetail.noReportTitle')}
            </p>
            <p className="text-xs text-[var(--text-secondary)] mt-1 max-w-md mx-auto">
              {t('templatesFnewDossierDetail.noReportBody')}
            </p>
          </div>
        ) : (
          <>
            {/* Điểm sẵn sàng */}
            <div className="rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] px-4 py-4 flex items-center gap-4">
              <div>
                <div className={cn('font-serif text-3xl', readinessTone(report.readiness * 100))}>
                  {Math.round(report.readiness * 100)}%
                </div>
                <div className="text-xs text-[var(--text-secondary)]">
                  {t('templatesFnewDossierDetail.readinessLabel')}
                </div>
              </div>
              <p className="text-xs text-[var(--text-secondary)] flex-1">
                {t('templatesFnewDossierDetail.readinessHint')}
                {report.degraded && (
                  <>
                    {' '}
                    <span className="text-[var(--color-warning-700)]">
                      {t('templatesFnewDossierDetail.degradedNote')}
                    </span>
                  </>
                )}
              </p>
              <span className="text-xs text-[var(--text-secondary)] whitespace-nowrap">
                {report.model}
              </span>
            </div>

            {/* ── B. Mâu thuẫn chéo ─────────────────────────────────── */}
            <Section icon={AlertTriangle}
                     tone={report.contradictions.length ? 'danger' : undefined}
                     title={t('templatesFnewDossierDetail.contradictionsTitle',
                              { n: report.contradictions.length })}
                     hint={t('templatesFnewDossierDetail.contradictionsHint')}>
              {report.contradictions.length === 0 ? (
                <p className="px-4 py-6 text-sm text-[var(--text-secondary)]">
                  {t('templatesFnewDossierDetail.contradictionsEmpty')}
                </p>
              ) : (
                <ul className="divide-y divide-[var(--border-color)]">
                  {report.contradictions.map((c, i) => (
                    <li key={`${c.claim_key}-${i}`} className="px-4 py-3">
                      <div className="flex items-center gap-2">
                        <Badge variant={SEVERITY_VARIANT[c.severity] ?? 'default'}>
                          {t(`templatesFnewDossierDetail.severity_${c.severity}`)}
                        </Badge>
                        <span className="text-sm font-medium text-[var(--text-primary)]">
                          {c.label_vi}
                        </span>
                        <span className="text-xs text-[var(--text-secondary)]">
                          {t(`templatesFnewDossierDetail.findingKind_${c.kind}`)}
                        </span>
                      </div>
                      <p className="text-sm text-[var(--text-primary)] mt-1">{c.message}</p>
                      {c.sources?.length > 0 && (
                        <ul className="mt-2 space-y-1">
                          {c.sources.map((s, j) => (
                            <li key={`${s.doc_id}-${j}`}
                                className="text-xs text-[var(--text-secondary)] flex items-start gap-1.5">
                              <Quote className="w-3 h-3 mt-0.5 shrink-0" />
                              <span>
                                <span className="font-medium">{s.doc_kind_label}</span>
                                {s.quote ? ` — “${s.quote}”` : ` — ${s.value_text}`}
                              </span>
                            </li>
                          ))}
                        </ul>
                      )}
                    </li>
                  ))}
                </ul>
              )}
            </Section>

            {/* ── E. Việc nên làm tiếp ──────────────────────────────── */}
            {report.next_steps.length > 0 && (
              <Section icon={ListChecks}
                       title={t('templatesFnewDossierDetail.nextStepsTitle')}
                       hint={t('templatesFnewDossierDetail.nextStepsHint')}>
                <ol className="divide-y divide-[var(--border-color)]">
                  {report.next_steps.map((s) => (
                    <li key={s.priority} className="flex gap-3 px-4 py-3">
                      <span className="text-xs text-[var(--text-secondary)] w-5 shrink-0 pt-0.5">
                        {s.priority}.
                      </span>
                      <div className="min-w-0">
                        <div className="text-sm text-[var(--text-primary)]">{s.action}</div>
                        <div className="text-xs text-[var(--text-secondary)] mt-0.5">{s.why}</div>
                      </div>
                    </li>
                  ))}
                </ol>
              </Section>
            )}

            {/* ── D. SWOT ───────────────────────────────────────────── */}
            {report.framework?.primary && (
              <Section icon={Grid2x2}
                       title={t('templatesFnewDossierDetail.swotTitle')}
                       hint={t('templatesFnewDossierDetail.swotHint')}>
                <div className="grid grid-cols-1 sm:grid-cols-2 divide-y sm:divide-y-0 sm:divide-x divide-[var(--border-color)]">
                  {(['strengths', 'weaknesses', 'opportunities', 'threats'] as const).map((q) => (
                    <div key={q} className="px-4 py-3">
                      <div className="text-xs font-medium text-[var(--text-secondary)] mb-1">
                        {t(`templatesFnewDossierDetail.swot_${q}`)}
                      </div>
                      {(report.framework[q] ?? []).length === 0 ? (
                        <p className="text-xs text-[var(--text-secondary)]/70">
                          {t('templatesFnewDossierDetail.swotEmptyQuadrant')}
                        </p>
                      ) : (
                        <ul className="list-disc pl-4 space-y-0.5">
                          {(report.framework[q] ?? []).map((line, i) => (
                            <li key={i} className="text-sm text-[var(--text-primary)]">{line}</li>
                          ))}
                        </ul>
                      )}
                    </div>
                  ))}
                </div>
              </Section>
            )}

            {/* ── C. Rủi ro trong văn bản ───────────────────────────── */}
            {report.risks.length > 0 && (
              <Section icon={ShieldAlert}
                       title={t('templatesFnewDossierDetail.risksTitle', { n: report.risks.length })}
                       hint={t('templatesFnewDossierDetail.risksHint')}>
                <ul className="divide-y divide-[var(--border-color)]">
                  {report.risks.map((r, i) => (
                    <li key={`${r.keyword}-${i}`} className="px-4 py-2.5">
                      <div className="flex items-center gap-2">
                        <Badge variant={SEVERITY_VARIANT[r.severity] ?? 'default'}>
                          {t(`templatesFnewDossierDetail.severity_${r.severity}`)}
                        </Badge>
                        <span className="text-sm text-[var(--text-primary)]">{r.keyword}</span>
                      </div>
                      <p className="text-xs text-[var(--text-secondary)] mt-0.5">…{r.snippet}…</p>
                    </li>
                  ))}
                </ul>
              </Section>
            )}

            {/* ── F. Chưa đủ căn cứ ─────────────────────────────────── */}
            {report.gaps.length > 0 && (
              <Section icon={HelpCircle}
                       title={t('templatesFnewDossierDetail.gapsTitle')}
                       hint={t('templatesFnewDossierDetail.gapsHint')}>
                <ul className="divide-y divide-[var(--border-color)]">
                  {report.gaps.map((g, i) => (
                    <li key={`${g.kind}-${i}`} className="px-4 py-2.5">
                      <div className="text-sm text-[var(--text-primary)]">{g.label_vi}</div>
                      <div className="text-xs text-[var(--text-secondary)] mt-0.5">{g.message}</div>
                    </li>
                  ))}
                </ul>
              </Section>
            )}

            {/* Số liệu đã trích — để founder tự soát máy đọc đúng chưa */}
            {report.claims.length > 0 && (
              <details className="rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)]">
                <summary className="px-4 py-3 text-sm text-[var(--text-primary)] cursor-pointer">
                  {t('templatesFnewDossierDetail.claimsTitle', { n: report.claims.length })}
                </summary>
                <div className="overflow-x-auto border-t border-[var(--border-color)]">
                  <table className="w-full text-sm">
                    <thead>
                      <tr className="text-left text-xs text-[var(--text-secondary)]">
                        <th className="px-4 py-2 font-medium">{t('templatesFnewDossierDetail.claimKey')}</th>
                        <th className="px-4 py-2 font-medium">{t('templatesFnewDossierDetail.claimValue')}</th>
                        <th className="px-4 py-2 font-medium">{t('templatesFnewDossierDetail.claimSource')}</th>
                        <th className="px-4 py-2 font-medium">{t('templatesFnewDossierDetail.claimQuote')}</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-[var(--border-color)]">
                      {report.claims.map((c, i) => (
                        <tr key={`${c.key}-${i}`}>
                          <td className="px-4 py-2 text-[var(--text-primary)] whitespace-nowrap">{c.key}</td>
                          <td className="px-4 py-2 text-[var(--text-primary)] whitespace-nowrap">
                            {c.value_text}{c.unit ? ` ${c.unit}` : ''}
                          </td>
                          <td className="px-4 py-2 text-[var(--text-secondary)] whitespace-nowrap">{c.doc_kind}</td>
                          <td className="px-4 py-2 text-[var(--text-secondary)]">{c.quote}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </details>
            )}
          </>
        )}
      </div>

      {pickerKind && (
        <DocPicker kind={pickerKind}
                   onPick={(doc) => void attach(pickerKind, doc)}
                   onClose={() => setPicker(null)} />
      )}
    </>
  );
}
