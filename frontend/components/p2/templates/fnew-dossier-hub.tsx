'use client';

// ============================================================================
// /p2/dossiers — Bộ hồ sơ gọi vốn (danh sách + tạo mới)
// ----------------------------------------------------------------------------
// Lõi sản phẩm sau re-core 2026-08-03 (mig 145): founder nộp đủ 6 loại tài
// liệu tĩnh, hệ thống đọc CẢ BỘ rồi chỉ ra chỗ các con số đá nhau giữa các
// tài liệu — kèm trích dẫn nguồn.
//
// Trang này chỉ làm hai việc: liệt kê các bộ đã có và tạo bộ mới. Mọi thao
// tác gắn tài liệu / phân tích / đọc báo cáo nằm ở trang chi tiết.
//
//   GET  /api/v1/dossiers        → danh sách (kèm member_count + readiness)
//   GET  /api/v1/dossier-kinds   → hợp đồng đầu vào (6 loại + danh sách stage)
//   POST /api/v1/dossiers        → tạo, rồi nhảy thẳng sang trang chi tiết
//
// 6 loại tài liệu và danh sách giai đoạn KHÔNG hardcode ở FE — cả hai lấy từ
// /dossier-kinds để BE là nơi duy nhất khoá hợp đồng đầu vào.
// ============================================================================

import React, { useCallback, useEffect, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import {
  FolderKanban, Plus, RefreshCw, ChevronRight, FileStack, GitCompareArrows,
  ClipboardCheck,
} from 'lucide-react';

import {
  Button, Badge, Input, Label, ErrorBanner, cn, api, type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { useT } from '@/lib/i18n/provider';

type DossierStatus = 'draft' | 'analyzing' | 'ready' | 'failed';

interface DossierRow {
  dossier_id:   string;
  external_ref: string;
  name_vi:      string;
  stage:        string;
  status:       DossierStatus;
  member_count: number;
  readiness:    number | null;
  created_at:   string;
}

interface KindsResponse {
  items:  Array<{ doc_kind: string; label_vi: string; required: boolean }>;
  stages: string[];
}

const STATUS_VARIANT: Record<DossierStatus, 'default' | 'warning' | 'success' | 'error'> = {
  draft: 'default', analyzing: 'warning', ready: 'success', failed: 'error',
};

/** Nhãn giai đoạn — key do BE trả về, chữ hiển thị do FE dịch. */
function stageKey(stage: string): string {
  switch (stage) {
    case 'pre_seed': return 'templatesFnewDossierHub.stagePreSeed';
    case 'seed':     return 'templatesFnewDossierHub.stageSeed';
    case 'series_a': return 'templatesFnewDossierHub.stageSeriesA';
    default:         return 'templatesFnewDossierHub.stageOther';
  }
}

function fmtDate(iso?: string | null): string {
  if (!iso) return '—';
  try {
    return new Date(iso).toLocaleDateString('vi-VN', {
      day: '2-digit', month: '2-digit', year: 'numeric',
    });
  } catch { return iso; }
}

export default function DossierHubPage() {
  const t = useT();
  const router = useRouter();

  const [rows, setRows]       = useState<DossierRow[] | null>(null);
  const [kinds, setKinds]     = useState<KindsResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);

  const [showForm, setShowForm] = useState(false);
  const [name, setName]         = useState('');
  const [stage, setStage]       = useState('pre_seed');
  const [note, setNote]         = useState('');
  const [creating, setCreating] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const r = await api<{ items: DossierRow[] }>('/api/v1/dossiers?limit=50');
      setRows(r.items ?? []);
      setProblem(null);
    } catch (err) {
      setProblem(err as ProblemDetails);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void load(); }, [load]);

  // Hợp đồng đầu vào degrade độc lập với danh sách (tenet 13): /dossier-kinds
  // hỏng thì vẫn xem được các bộ đã có, chỉ mất phần chọn giai đoạn.
  useEffect(() => {
    void api<KindsResponse>('/api/v1/dossier-kinds')
      .then(setKinds)
      .catch(() => setKinds(null));
  }, []);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    if (!name.trim() || creating) return;
    setCreating(true);
    setProblem(null);
    try {
      const created = await api<DossierRow>('/api/v1/dossiers', {
        method: 'POST',
        body: JSON.stringify({
          name_vi: name.trim(),
          stage,
          note: note.trim() || null,
        }),
      });
      router.push(`/p2/dossiers/${created.dossier_id}`);
    } catch (err) {
      setProblem(err as ProblemDetails);
      setCreating(false);
    }
  }

  const totalKinds = kinds?.items.length ?? 6;
  const stages     = kinds?.stages ?? ['pre_seed', 'seed', 'series_a', 'khac'];

  return (
    <>
      <PageHeader
        title={t('templatesFnewDossierHub.title')}
        description={t('templatesFnewDossierHub.description')}
        actions={
          <>
            <Button variant="secondary" size="sm" onClick={() => void load()} disabled={loading}>
              <RefreshCw className={cn('w-4 h-4 mr-1.5', loading && 'animate-spin')} />
              {t('common.refresh')}
            </Button>
            <Button size="sm" onClick={() => setShowForm((s) => !s)}>
              <Plus className="w-4 h-4 mr-1.5" />
              {t('templatesFnewDossierHub.newDossier')}
            </Button>
          </>
        }
      />

      <div className="px-6 lg:px-8 py-6 space-y-6 max-w-5xl">
        <ErrorBanner problem={problem} />

        {/* Ba bước — nói thẳng sản phẩm làm gì, tránh người dùng đoán */}
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
          {[
            { icon: FileStack,        key: 'step1' },
            { icon: GitCompareArrows, key: 'step2' },
            { icon: ClipboardCheck,   key: 'step3' },
          ].map(({ icon: Icon, key }, i) => (
            <div key={key}
                 className="rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] p-4">
              <div className="flex items-center gap-2 mb-1">
                <Icon className="w-4 h-4 text-[var(--primary-gold-dark)]" />
                <span className="text-xs font-medium text-[var(--text-secondary)]">
                  {t('templatesFnewDossierHub.stepIndex', { n: i + 1 })}
                </span>
              </div>
              <p className="text-sm text-[var(--text-primary)]">
                {t(`templatesFnewDossierHub.${key}`)}
              </p>
            </div>
          ))}
        </div>

        {showForm && (
          <form onSubmit={handleCreate}
                className="rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] p-5 space-y-4">
            <h2 className="font-serif text-lg text-[var(--text-primary)]">
              {t('templatesFnewDossierHub.formTitle')}
            </h2>

            <Input
              label={t('templatesFnewDossierHub.formName')}
              placeholder={t('templatesFnewDossierHub.formNamePlaceholder')}
              value={name}
              maxLength={300}
              onChange={(e) => setName(e.target.value)}
            />

            <div className="space-y-2 w-full">
              <Label>{t('templatesFnewDossierHub.formStage')}</Label>
              <select
                value={stage}
                onChange={(e) => setStage(e.target.value)}
                className="flex h-10 w-full rounded-md-custom border border-[var(--border-color)] bg-surface px-3 py-2 text-sm text-[var(--text-primary)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--primary-gold)]/40"
              >
                {stages.map((s) => (
                  <option key={s} value={s}>{t(stageKey(s))}</option>
                ))}
              </select>
            </div>

            <div className="space-y-2 w-full">
              <Label>{t('templatesFnewDossierHub.formNote')}</Label>
              <textarea
                value={note}
                rows={2}
                onChange={(e) => setNote(e.target.value)}
                placeholder={t('templatesFnewDossierHub.formNotePlaceholder')}
                className="flex w-full rounded-md-custom border border-[var(--border-color)] bg-surface px-3 py-2 text-sm text-[var(--text-primary)] placeholder:text-[var(--text-secondary)]/60 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--primary-gold)]/40"
              />
            </div>

            <div className="flex items-center gap-2">
              <Button type="submit" size="sm" isLoading={creating} disabled={!name.trim()}>
                {t('templatesFnewDossierHub.create')}
              </Button>
              <Button type="button" variant="tertiary" size="sm"
                      onClick={() => setShowForm(false)} disabled={creating}>
                {t('common.cancel')}
              </Button>
            </div>
          </form>
        )}

        {/* Danh sách */}
        <div className="rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] overflow-hidden">
          <div className="flex items-center gap-2 px-4 py-3 border-b border-[var(--border-color)]">
            <FolderKanban className="w-4 h-4 text-[var(--text-secondary)]" />
            <h2 className="text-sm font-medium text-[var(--text-primary)]">
              {t('templatesFnewDossierHub.listTitle')}
            </h2>
          </div>

          {loading && rows === null ? (
            <p className="px-4 py-8 text-center text-sm text-[var(--text-secondary)]">
              {t('common.loading')}
            </p>
          ) : (rows ?? []).length === 0 ? (
            <div className="px-4 py-10 text-center">
              <p className="text-sm text-[var(--text-primary)]">
                {t('templatesFnewDossierHub.emptyTitle')}
              </p>
              <p className="text-xs text-[var(--text-secondary)] mt-1 max-w-md mx-auto">
                {t('templatesFnewDossierHub.emptyBody')}
              </p>
              <Button size="sm" className="mt-4" onClick={() => setShowForm(true)}>
                <Plus className="w-4 h-4 mr-1.5" />
                {t('templatesFnewDossierHub.newDossier')}
              </Button>
            </div>
          ) : (
            <ul className="divide-y divide-[var(--border-color)]">
              {(rows ?? []).map((d) => (
                <li key={d.dossier_id}>
                  <Link href={`/p2/dossiers/${d.dossier_id}`}
                        className="flex items-center gap-3 px-4 py-3 hover:bg-[var(--bg-app)] transition-colors">
                    <div className="flex-1 min-w-0">
                      <div className="text-sm text-[var(--text-primary)] truncate">{d.name_vi}</div>
                      <div className="text-xs text-[var(--text-secondary)] truncate">
                        {d.external_ref} · {t(stageKey(d.stage))} · {fmtDate(d.created_at)}
                      </div>
                    </div>
                    <span className="text-xs text-[var(--text-secondary)] whitespace-nowrap">
                      {t('templatesFnewDossierHub.memberCount',
                         { n: d.member_count, total: totalKinds })}
                    </span>
                    <span className="text-xs text-[var(--text-secondary)] whitespace-nowrap w-28 text-right">
                      {d.readiness === null
                        ? t('templatesFnewDossierHub.notAnalyzed')
                        : t('templatesFnewDossierHub.readiness',
                             { pct: Math.round(d.readiness * 100) })}
                    </span>
                    <Badge variant={STATUS_VARIANT[d.status] ?? 'default'}>
                      {t(`templatesFnewDossierHub.status_${d.status}`)}
                    </Badge>
                    <ChevronRight className="w-4 h-4 text-[var(--text-secondary)] shrink-0" />
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>
    </>
  );
}
