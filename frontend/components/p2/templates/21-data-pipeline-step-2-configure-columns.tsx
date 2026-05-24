// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 21. /p2/pipelines/{id}/step-2-columns — Step 2 Schema Review (F-018)
// ----------------------------------------------------------------------------
// POST /api/v1/schema          {run_id} → {sheets:[{mappings:[...]}]}
// POST /api/v1/schema/confirm  {run_id, overrides:[{source_column, canonical_name, data_type}]}
//
// UX rebuild (anh's review 2026-05-24): a普通 user (kế toán / sales) was
// overwhelmed by a flat 124-row table of technical terms. We now:
//   • group columns into 🔴 cần xác nhận / 🟡 kiểm tra nhanh / 🟢 đã chuẩn,
//   • collapse blank "Unnamed" columns into one "bỏ qua tất cả" section,
//   • show REAL sample values + % ô trống (BE now returns them),
//   • label everything in business Vietnamese (no "canonical"/"string"),
//   • stop showing "AI gợi ý 0%" for columns the AI couldn't identify.
// The BE value-sniffs number/date types so "Định dạng" isn't always "Chữ".
// ============================================================================

import React, { useState, useEffect, useMemo } from 'react';
import { useParams } from 'next/navigation';
import {
  CheckCircle2, AlertCircle, AlertTriangle, ChevronLeft, ChevronRight,
  ChevronDown, HelpCircle, Sparkles, Brain, Trash2, Undo2,
  Type, Hash, Calendar, ToggleLeft, Mail, Phone, Coins,
} from 'lucide-react';

import {
  Button, Badge, ErrorBanner, cn,
  api,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { WizardStepper } from '@/components/p2/foundation-wizard';

type ColumnType = 'string' | 'integer' | 'numeric' | 'date' | 'boolean' | 'email' | 'phone' | 'currency';
type Tier = 'confirm' | 'review' | 'ok' | 'empty';

interface ColumnMapping {
  detected_name:    string;
  canonical_name:   string;
  type:             ColumnType;
  confidence:       number;
  method:           string;        // raw BE method (exact_match/fuzzy_match/no_match/llm_*)
  null_pct:         number;
  sample_values:    string[];
  is_pii:           boolean;
  is_empty:         boolean;
  looks_unnamed:    boolean;
  header_looks_like_data: boolean;
  sniffed:          boolean;        // type guessed from values, worth a glance
  tier:             Tier;           // frozen at load so rows don't jump while editing
  edited:           boolean;
  skipped:          boolean;
}

// Business-language type labels — never show "string"/"numeric" to users.
const TYPE_VI: Record<ColumnType, string> = {
  string: 'Chữ', integer: 'Số', numeric: 'Số', currency: 'Tiền',
  date: 'Ngày', phone: 'SĐT', email: 'Email', boolean: 'Đúng/Sai',
};
const TYPE_ICON: Record<ColumnType, any> = {
  string: Type, integer: Hash, numeric: Hash, currency: Coins,
  date: Calendar, phone: Phone, email: Mail, boolean: ToggleLeft,
};
const TYPE_OPTIONS: { value: ColumnType; label: string }[] = [
  { value: 'string',   label: 'Chữ (văn bản)' },
  { value: 'integer',  label: 'Số nguyên' },
  { value: 'numeric',  label: 'Số thập phân' },
  { value: 'currency', label: 'Tiền tệ' },
  { value: 'date',     label: 'Ngày tháng' },
  { value: 'phone',    label: 'Số điện thoại' },
  { value: 'email',    label: 'Email' },
  { value: 'boolean',  label: 'Đúng / Sai' },
];

function _mapType(dt: string): ColumnType {
  const t = (dt || '').toLowerCase();
  if (t === 'text' || t === 'string') return 'string';
  return (['integer', 'numeric', 'date', 'boolean', 'email', 'phone', 'currency'].includes(t)
    ? t : 'string') as ColumnType;
}

function _computeTier(m: { method: string; is_empty: boolean; looks_unnamed: boolean; header_looks_like_data: boolean; sniffed: boolean; confidence: number; }): Tier {
  if (m.is_empty || m.looks_unnamed) return 'empty';
  if (m.method === 'no_match' || m.header_looks_like_data) return 'confirm';
  if (m.method === 'exact_match' && m.confidence >= 0.99 && !m.sniffed) return 'ok';
  return 'review'; // fuzzy / llm / value-sniffed / mid-confidence
}

const TIER_META: Record<Tier, { label: string; hint: string; icon: any; dot: string; defaultOpen: boolean }> = {
  confirm: { label: 'Cần bạn xác nhận', hint: 'Kaori chưa nhận diện chắc chắn — hãy đặt tên/định dạng đúng', icon: AlertCircle,   dot: 'bg-[var(--state-error)]',   defaultOpen: true },
  review:  { label: 'Kiểm tra nhanh',   hint: 'Kaori đã đoán — liếc qua, sai thì sửa, đúng thì để nguyên',   icon: Sparkles,      dot: 'bg-[#C9A227]',              defaultOpen: true },
  ok:      { label: 'Đã chuẩn',          hint: 'Khớp chính xác với từ điển — thường không cần đụng đến',     icon: CheckCircle2,  dot: 'bg-[var(--state-success)]', defaultOpen: false },
  empty:   { label: 'Cột trống / không tên', hint: 'Cột rỗng trong file gốc — có thể bỏ qua an toàn',        icon: Trash2,        dot: 'bg-[var(--text-secondary)]', defaultOpen: false },
};

export default function PipelineStep2Columns() {
  const params = useParams<{ id: string }>();
  const pipelineId = params?.id ?? '';

  const [mappings, setMappings] = useState<ColumnMapping[]>([]);
  const [loading,  setLoading]  = useState(true);
  const [problem,  setProblem]  = useState<ProblemDetails | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [open, setOpen] = useState<Record<Tier, boolean>>({
    confirm: true, review: true, ok: false, empty: false,
  });

  async function load() {
    setLoading(true);
    setProblem(null);
    try {
      const res = await api<{ sheets: any[] }>(`/api/v1/schema`, {
        method: 'POST',
        body: JSON.stringify({ run_id: pipelineId }),
      });
      const flat: ColumnMapping[] = (res.sheets ?? []).flatMap((s: any) =>
        (s.mappings ?? []).map((m: any) => {
          const flags = (m.uncertainty_flags ?? []).map((f: any) => String(f));
          const base = {
            detected_name:  m.source_column,
            canonical_name: m.canonical_name,
            type:           _mapType(m.data_type),
            confidence:     m.confidence ?? 0,
            method:         m.method ?? 'no_match',
            null_pct:       m.null_pct ?? 0,
            sample_values:  m.sample_values ?? [],
            is_pii:         flags.some((f: string) => f.includes('PII')),
            is_empty:       !!m.is_empty,
            looks_unnamed:  !!m.looks_unnamed,
            header_looks_like_data: !!m.header_looks_like_data,
            sniffed:        flags.includes('VALUE_SNIFFED_TYPE'),
          };
          return { ...base, tier: _computeTier(base), edited: false, skipped: false };
        }),
      );
      setMappings(flat);
    } catch (err: any) {
      setProblem(err);
    } finally {
      setLoading(false);
    }
  }
  useEffect(() => { if (pipelineId) load(); }, [pipelineId]);

  function update(detected: string, patch: Partial<ColumnMapping>) {
    setMappings((prev) => prev.map((m) =>
      m.detected_name === detected ? { ...m, ...patch, edited: true } : m));
  }

  function skipAllEmpty() {
    setMappings((prev) => prev.map((m) => (m.tier === 'empty' ? { ...m, skipped: true } : m)));
  }
  function undoSkipEmpty() {
    setMappings((prev) => prev.map((m) => (m.tier === 'empty' ? { ...m, skipped: false } : m)));
  }

  async function confirm() {
    setConfirming(true);
    setProblem(null);
    try {
      // Skipped (blank) columns are omitted — they carry no data, so leaving
      // them out keeps the canonical schema clean without affecting analysis.
      await api(`/api/v1/schema/confirm`, {
        method: 'POST',
        body: JSON.stringify({
          run_id: pipelineId,
          overrides: mappings.filter((m) => !m.skipped).map((m) => ({
            source_column:  m.detected_name,
            canonical_name: m.canonical_name,
            data_type:      m.type,
          })),
        }),
      });
      window.location.href = `/p2/pipelines/${pipelineId}/step-3-clean`;
    } catch (err: any) {
      setProblem(err);
    } finally {
      setConfirming(false);
    }
  }

  const groups = useMemo(() => {
    const g: Record<Tier, ColumnMapping[]> = { confirm: [], review: [], ok: [], empty: [] };
    mappings.forEach((m) => g[m.tier].push(m));
    return g;
  }, [mappings]);

  const total = mappings.length;
  const confirmCount = groups.confirm.length;
  const emptyCount = groups.empty.length;
  const skippedCount = groups.empty.filter((m) => m.skipped).length;

  return (
    <>
      <PageHeader
        title="Cấu hình cột"
        description="Bước 2 / 5 — Kaori đã đọc file và nhận diện các cột. Bạn chỉ cần xác nhận."
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1200px] mx-auto space-y-5">
        <WizardStepper current={2} pipelineId={pipelineId} />

        <ErrorBanner problem={problem} />

        {/* Friendly intro — replaces the dev-speak "suy luận canonical" copy */}
        {!loading && total > 0 && (
          <div className="rounded-lg-custom bg-[var(--bg-card)] border border-[var(--border-color)] p-4 shadow-soft-sm">
            <p className="text-sm text-[var(--text-primary)]">
              Chúng tôi đã tự động nhận diện <b>{total} cột</b> trong file của bạn.{' '}
              {confirmCount > 0
                ? <>Có <b className="text-[var(--state-error)]">{confirmCount} cột cần bạn xác nhận</b> trước khi tiếp tục.</>
                : <>Mọi thứ trông ổn — bạn có thể tiếp tục ngay.</>}
            </p>
          </div>
        )}

        {loading ? (
          <div className="space-y-3">
            {[1, 2, 3].map((i) => <div key={i} className="h-28 rounded-lg-custom bg-[var(--bg-card)] border border-[var(--border-color)] animate-pulse" />)}
          </div>
        ) : total === 0 ? (
          <p className="p-12 text-center text-[var(--text-secondary)] bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)]">
            Chưa có cột nào được phát hiện. Kiểm tra lại file ở Bước 1.
          </p>
        ) : (
          (['confirm', 'review', 'ok', 'empty'] as Tier[]).map((tier) => {
            const rows = groups[tier];
            if (rows.length === 0) return null;
            return (
              <TierSection
                key={tier}
                tier={tier}
                rows={rows}
                isOpen={open[tier]}
                onToggle={() => setOpen((o) => ({ ...o, [tier]: !o[tier] }))}
                onUpdate={update}
                onSkipAll={skipAllEmpty}
                onUndoSkip={undoSkipEmpty}
                skippedCount={skippedCount}
              />
            );
          })
        )}

        {/* User-speak footer — no decision_audit_log / K-6 jargon */}
        <div className="flex items-start gap-3 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <CheckCircle2 className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Mỗi lựa chọn của bạn được lưu lại. Nếu kết quả phân tích ở Bước 4 chưa đúng,
            bạn có thể quay lại đây chỉnh sửa và chạy lại — dữ liệu gốc luôn được giữ nguyên.
          </p>
        </div>

        <div className="flex items-center justify-between">
          <Button
            variant="secondary"
            onClick={() => (window.location.href = `/p2/pipelines/${pipelineId}/step-1-upload`)}
            disabled={confirming}
          >
            <ChevronLeft className="w-4 h-4 mr-1" />
            Quay lại
          </Button>
          <Button onClick={confirm} isLoading={confirming} disabled={total === 0}>
            {confirmCount > 0 ? `Xác nhận ${confirmCount} cột + sang Bước 3` : 'Xác nhận + sang Bước 3'}
            <ChevronRight className="w-4 h-4 ml-1" />
          </Button>
        </div>
      </div>
    </>
  );
}

// ── Collapsible tier section ─────────────────────────────────────────────────
function TierSection({ tier, rows, isOpen, onToggle, onUpdate, onSkipAll, onUndoSkip, skippedCount }: any) {
  const meta = TIER_META[tier as Tier];
  const Icon = meta.icon;
  const allSkipped = tier === 'empty' && skippedCount === rows.length;

  return (
    <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] shadow-soft-sm overflow-hidden">
      <button
        onClick={onToggle}
        className="w-full px-5 py-3.5 flex items-center gap-3 bg-[var(--bg-app)]/30 border-b border-[var(--border-color)]/60 text-left hover:bg-[var(--bg-app)]/50 transition-colors"
      >
        <span className={cn('w-2.5 h-2.5 rounded-full shrink-0', meta.dot)} />
        <Icon className="w-4 h-4 text-[var(--text-secondary)] shrink-0" />
        <div className="flex-1 min-w-0">
          <span className="text-sm font-medium text-[var(--text-primary)]">{meta.label}</span>
          <span className="ml-2 text-sm text-[var(--text-secondary)]">({rows.length})</span>
          <p className="text-xs text-[var(--text-secondary)] mt-0.5">{meta.hint}</p>
        </div>
        {tier === 'empty' && (
          <span
            role="button"
            tabIndex={0}
            onClick={(e) => { e.stopPropagation(); allSkipped ? onUndoSkip() : onSkipAll(); }}
            className="text-xs px-3 py-1.5 rounded-md-custom border border-[var(--border-color)] bg-white hover:bg-[var(--bg-app)] text-[var(--text-secondary)] inline-flex items-center gap-1.5 shrink-0"
          >
            {allSkipped ? <><Undo2 className="w-3 h-3" /> Hoàn tác</> : <><Trash2 className="w-3 h-3" /> Bỏ qua tất cả</>}
          </span>
        )}
        <ChevronDown className={cn('w-4 h-4 text-[var(--text-secondary)] shrink-0 transition-transform', isOpen ? '' : '-rotate-90')} />
      </button>

      {isOpen && (
        <table className="w-full">
          <thead className="bg-[var(--bg-app)]/20 border-b border-[var(--border-color)]/40">
            <tr>
              <Th>Tên cột trong file</Th>
              <Th>
                <span className="inline-flex items-center gap-1">
                  Trường chuẩn
                  <HelpTip text="Tên thống nhất Kaori dùng nội bộ. Ví dụ 'Họ tên', 'Họ và tên', 'Full name' trong file đều quy về cùng một trường — để phân tích nhất quán." />
                </span>
              </Th>
              <Th>Định dạng</Th>
              <Th>Độ tin cậy</Th>
              <Th>% ô trống</Th>
              <Th>Ví dụ dữ liệu</Th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[var(--border-color)]/60">
            {rows.map((m: ColumnMapping) => (
              <ColumnRow key={m.detected_name} m={m} onUpdate={onUpdate} />
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function ColumnRow({ m, onUpdate }: { m: ColumnMapping; onUpdate: any }) {
  const TypeIcon = TYPE_ICON[m.type] ?? Type;
  const src = sourceBadge(m);
  const showPct = (n: number) => `${n.toFixed(1)}%`;

  return (
    <tr className={cn('hover:bg-[var(--bg-app)]/40', m.skipped && 'opacity-40')}>
      <Td>
        <div className="flex items-center gap-2 flex-wrap">
          <span className="text-sm font-medium text-[var(--text-primary)] break-all">{m.detected_name || '(trống)'}</span>
          {m.is_pii && <Badge variant="current" className="text-[10px]">Nhạy cảm</Badge>}
          {m.header_looks_like_data && (
            <span className="inline-flex items-center gap-1 text-[10px] text-[var(--state-warning)]" title="Tên cột này trông giống một dòng dữ liệu — có thể file bị nhầm header.">
              <AlertTriangle className="w-3 h-3" /> giống dữ liệu?
            </span>
          )}
        </div>
      </Td>
      <Td>
        <input
          type="text"
          value={m.canonical_name}
          disabled={m.skipped}
          placeholder={m.method === 'no_match' ? 'Đặt tên cho cột này…' : ''}
          onChange={(e) => onUpdate(m.detected_name, { canonical_name: e.target.value })}
          className={cn(
            'w-full h-9 rounded-md-custom border bg-white px-3 text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 focus:border-[var(--primary-gold)]',
            m.method === 'no_match' && !m.edited ? 'border-[var(--state-error)]/50 placeholder:text-[var(--state-error)]/60' : 'border-[var(--border-color)]',
          )}
        />
      </Td>
      <Td>
        <div className="flex items-center gap-2">
          <TypeIcon className="w-4 h-4 text-[var(--text-secondary)] shrink-0" />
          <select
            value={m.type}
            disabled={m.skipped}
            onChange={(e) => onUpdate(m.detected_name, { type: e.target.value as ColumnType })}
            className="h-9 rounded-md-custom border border-[var(--border-color)] bg-white px-2 text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
          >
            {TYPE_OPTIONS.map((t) => <option key={t.value} value={t.value}>{t.label}</option>)}
          </select>
        </div>
      </Td>
      <Td>
        <div className="flex items-center gap-2">
          <Badge variant={src.variant}>
            {src.icon}
            {src.label}
          </Badge>
          {src.showPct && (
            <span className="text-[11px] font-mono text-[var(--text-secondary)]">
              {(m.confidence * 100).toFixed(0)}%
            </span>
          )}
        </div>
      </Td>
      <Td>
        <span className={cn(
          'text-sm font-mono',
          m.null_pct >= 25 ? 'text-[var(--state-error)]'
          : m.null_pct >= 5 ? 'text-[#9E814D]'
          : 'text-[var(--text-primary)]',
        )}>
          {showPct(m.null_pct)}
        </span>
      </Td>
      <Td>
        {m.sample_values.length > 0 ? (
          <div className="flex flex-col gap-0.5 max-w-[200px]">
            {m.sample_values.slice(0, 3).map((v, i) => (
              <span key={i} className="text-xs text-[var(--text-primary)] truncate" title={v}>{v}</span>
            ))}
          </div>
        ) : (
          <span className="text-xs text-[var(--text-secondary)] italic">(không có dữ liệu)</span>
        )}
      </Td>
    </tr>
  );
}

// Confidence/source badge — fixes "AI gợi ý 0%" for no-match columns.
function sourceBadge(m: ColumnMapping): { variant: any; label: string; showPct: boolean; icon: any } {
  if (m.edited)                    return { variant: 'success', label: 'Bạn đã sửa',     showPct: false, icon: <CheckCircle2 className="w-3 h-3 mr-1 inline" /> };
  if (m.method === 'no_match')     return { variant: 'warning', label: 'Chưa nhận diện',  showPct: false, icon: <AlertCircle className="w-3 h-3 mr-1 inline" /> };
  if (m.method === 'exact_match' && !m.sniffed) return { variant: 'success', label: 'Khớp chính xác', showPct: false, icon: null };
  if (m.sniffed)                   return { variant: 'info',    label: 'Đoán từ dữ liệu', showPct: false, icon: <Sparkles className="w-3 h-3 mr-1 inline" /> };
  if (m.method === 'fuzzy_match')  return { variant: 'current', label: 'Khớp gần đúng',   showPct: true,  icon: <Sparkles className="w-3 h-3 mr-1 inline" /> };
  return { variant: 'info', label: 'AI gợi ý', showPct: true, icon: <Brain className="w-3 h-3 mr-1 inline" /> };
}

function Th({ children }: any) {
  return <th className="px-5 py-2.5 text-left text-[11px] font-semibold uppercase tracking-wider text-[var(--text-secondary)]">{children}</th>;
}
function Td({ children, className }: any) {
  return <td className={cn('px-5 py-3 align-top', className)}>{children}</td>;
}

// Lightweight hover tooltip (no popover lib in foundation).
function HelpTip({ text }: { text: string }) {
  return (
    <span className="relative group inline-flex">
      <HelpCircle className="w-3.5 h-3.5 text-[var(--text-secondary)] cursor-help" />
      <span className="pointer-events-none absolute left-1/2 -translate-x-1/2 top-full mt-1.5 z-20 hidden group-hover:block w-64 rounded-md-custom bg-[var(--text-primary)] text-white text-[11px] leading-relaxed normal-case font-normal px-3 py-2 shadow-soft-md">
        {text}
      </span>
    </span>
  );
}
