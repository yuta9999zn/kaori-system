// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 21. /p2/pipelines/{id}/step-2-columns — Step 2 Schema Review (F-018)
// ----------------------------------------------------------------------------
// GET  /api/v1/schema/{runId}              → suggested column mapping
// POST /api/v1/schema/{runId}/confirm      → user-edited mapping → unlocks Step 3
//
// Mapping confidence (CLAUDE.md §5):
//   exact 1.0          (config/language_dictionary.json hit) — green
//   fuzzy 0.65–0.95    (Levenshtein / synonym match)         — gold
//   LLM   0.4–0.7      (model fallback)                       — info
//
// Each row: detected name, suggested canonical (editable), confidence, type,
// null %, override dropdown. Decision audit log entry per confirm (K-6).
// ============================================================================

import React, { useState, useEffect } from 'react';
import { useParams } from 'next/navigation';
import {
  CheckCircle2, AlertCircle, ChevronLeft, ChevronRight, ShieldCheck,
  Sparkles, Brain, Type, Hash, Calendar, ToggleLeft, Mail,
} from 'lucide-react';

import {
  Button, Badge, ErrorBanner, cn,
  api,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { WizardStepper } from '@/components/p2/foundation-wizard';

type ColumnType = 'string' | 'integer' | 'numeric' | 'date' | 'boolean' | 'email' | 'phone' | 'currency';
type SourceKind = 'exact' | 'fuzzy' | 'llm' | 'manual';

interface ColumnMapping {
  detected_name:    string;
  canonical_name:   string;
  type:             ColumnType;
  confidence:       number;
  source:           SourceKind;
  null_pct:         number;
  sample_values:    string[];
  is_pii:           boolean;
}

const TYPE_ICON: Record<ColumnType, any> = {
  string:   Type,     integer: Hash,    numeric: Hash,    date: Calendar,
  boolean:  ToggleLeft, email: Mail,     phone: Mail,      currency: Hash,
};

const SOURCE_BADGE: Record<SourceKind, { variant: any; label: string }> = {
  exact:  { variant: 'success', label: 'Exact 1.0' },
  fuzzy:  { variant: 'current', label: 'Fuzzy' },
  llm:    { variant: 'info',    label: 'AI gợi ý' },
  manual: { variant: 'default', label: 'Thủ công' },
};

const TYPE_OPTIONS: ColumnType[] = ['string', 'integer', 'numeric', 'date', 'boolean', 'email', 'phone', 'currency'];

// ── BE↔FE field mapping. The data-pipeline /schema contract is
//   POST /schema {run_id} → {sheets:[{mappings:[{source_column, canonical_name,
//   data_type, confidence, method, uncertainty_flags, alternatives}]}]}.
//   We flatten the sheets + translate field names to this component's shape. ──
function _mapType(dt: string): ColumnType {
  const t = (dt || '').toLowerCase();
  if (t === 'text' || t === 'string') return 'string';
  return (['integer', 'numeric', 'date', 'boolean', 'email', 'phone', 'currency'].includes(t)
    ? t : 'string') as ColumnType;
}
function _mapSource(method: string): SourceKind {
  const m = (method || '').toLowerCase();
  if (m === 'exact') return 'exact';
  if (m === 'fuzzy') return 'fuzzy';
  if (m.includes('llm') || m === 'no_match') return 'llm';
  return 'manual';
}

export default function PipelineStep2Columns() {
  const params = useParams<{ id: string }>();
  const pipelineId = params?.id ?? '';

  const [mappings, setMappings] = useState<ColumnMapping[]>([]);
  const [loading,  setLoading]  = useState(true);
  const [problem,  setProblem]  = useState<ProblemDetails | null>(null);
  const [confirming, setConfirming] = useState(false);

  async function load() {
    setLoading(true);
    setProblem(null);
    try {
      // Real BE contract: POST /schema {run_id} → {sheets:[{mappings:[...]}]}.
      const res = await api<{ sheets: any[] }>(`/api/v1/schema`, {
        method: 'POST',
        body: JSON.stringify({ run_id: pipelineId }),
      });
      const flat: ColumnMapping[] = (res.sheets ?? []).flatMap((s: any) =>
        (s.mappings ?? []).map((m: any) => ({
          detected_name:  m.source_column,
          canonical_name: m.canonical_name,
          type:           _mapType(m.data_type),
          confidence:     m.confidence ?? 0,
          source:         _mapSource(m.method),
          null_pct:       0,
          sample_values:  [],
          is_pii:         (m.uncertainty_flags ?? []).some((f: string) => String(f).includes('PII')),
        })),
      );
      setMappings(flat);
    } catch (err: any) {
      setProblem(err);
    } finally {
      setLoading(false);
    }
  }
  useEffect(() => { if (pipelineId) load(); }, [pipelineId]);

  function update(idx: number, patch: Partial<ColumnMapping>) {
    setMappings((prev) => prev.map((m, i) => (i === idx ? { ...m, ...patch, source: 'manual' } : m)));
  }

  async function confirm() {
    setConfirming(true);
    setProblem(null);
    try {
      // Real BE contract: POST /schema/confirm {run_id, overrides:[{source_column,
      // canonical_name, data_type}]}.
      await api(`/api/v1/schema/confirm`, {
        method: 'POST',
        body: JSON.stringify({
          run_id: pipelineId,
          overrides: mappings.map((m) => ({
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

  const lowConfCount = mappings.filter((m) => m.source === 'llm' || m.confidence < 0.7).length;

  return (
    <>
      <PageHeader
        title="Cấu hình cột"
        description="Bước 2 / 5 — Kaori đã suy luận cột canonical, hãy duyệt + chỉnh sửa nếu cần."
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1200px] mx-auto space-y-6">
        <WizardStepper current={2} pipelineId={pipelineId} />

        <ErrorBanner problem={problem} />

        {lowConfCount > 0 && (
          <div className="rounded-md-custom bg-[var(--state-warning)]/10 border border-[var(--state-warning)]/30 p-3 flex items-start gap-3">
            <AlertCircle className="w-4 h-4 text-[var(--state-warning)] shrink-0 mt-0.5" />
            <div className="flex-1">
              <p className="text-sm font-medium text-[#9E814D]">
                {lowConfCount} cột có confidence thấp (LLM gợi ý hoặc fuzzy &lt; 0.7)
              </p>
              <p className="text-xs text-[#9E814D]/90 mt-0.5">
                Vui lòng kiểm tra trước khi confirm — chọn nhầm canonical sẽ làm sai phân tích ở Bước 4.
              </p>
            </div>
          </div>
        )}

        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] overflow-hidden shadow-soft-sm">
          {loading ? (
            <div className="p-6 space-y-3">
              {[1,2,3,4,5].map((i) => <div key={i} className="h-12 rounded-md-custom bg-[var(--bg-app)]/60 animate-pulse" />)}
            </div>
          ) : mappings.length === 0 ? (
            <p className="p-12 text-center text-[var(--text-secondary)]">Chưa có cột nào được phát hiện. Kiểm tra lại file ở Bước 1.</p>
          ) : (
            <table className="w-full">
              <thead className="bg-[var(--bg-app)]/50 border-b border-[var(--border-color)]">
                <tr>
                  <Th>Cột phát hiện</Th>
                  <Th>Canonical</Th>
                  <Th>Kiểu</Th>
                  <Th>Nguồn / confidence</Th>
                  <Th>Null %</Th>
                  <Th>Mẫu</Th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-color)]/60">
                {mappings.map((m, idx) => {
                  const TypeIcon = TYPE_ICON[m.type] ?? Type;
                  const srcMeta = SOURCE_BADGE[m.source];
                  return (
                    <tr key={m.detected_name} className="hover:bg-[var(--bg-app)]/40">
                      <Td>
                        <div className="flex items-center gap-2">
                          <span className="text-sm font-mono text-[var(--text-primary)]">{m.detected_name}</span>
                          {m.is_pii && (
                            <Badge variant="current" className="text-[10px]">PII</Badge>
                          )}
                        </div>
                      </Td>
                      <Td>
                        <input
                          type="text"
                          value={m.canonical_name}
                          onChange={(e) => update(idx, { canonical_name: e.target.value })}
                          className="w-full h-9 rounded-md-custom border border-[var(--border-color)] bg-white px-3 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 focus:border-[var(--primary-gold)]"
                        />
                      </Td>
                      <Td>
                        <div className="flex items-center gap-2">
                          <TypeIcon className="w-4 h-4 text-[var(--text-secondary)] shrink-0" />
                          <select
                            value={m.type}
                            onChange={(e) => update(idx, { type: e.target.value as ColumnType })}
                            className="h-9 rounded-md-custom border border-[var(--border-color)] bg-white px-2 text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
                          >
                            {TYPE_OPTIONS.map((t) => <option key={t} value={t}>{t}</option>)}
                          </select>
                        </div>
                      </Td>
                      <Td>
                        <div className="flex items-center gap-2">
                          <Badge variant={srcMeta.variant}>
                            {m.source === 'llm' && <Brain className="w-3 h-3 mr-1 inline" />}
                            {m.source === 'fuzzy' && <Sparkles className="w-3 h-3 mr-1 inline" />}
                            {srcMeta.label}
                          </Badge>
                          {m.source !== 'manual' && (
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
                          {m.null_pct.toFixed(1)}%
                        </span>
                      </Td>
                      <Td>
                        <span className="text-xs text-[var(--text-secondary)] font-mono truncate block max-w-[180px]" title={m.sample_values.join(' · ')}>
                          {m.sample_values.slice(0, 3).join(' · ')}
                        </span>
                      </Td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>

        <div className="flex items-start gap-3 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Mỗi lần confirm tạo một entry trong <span className="font-medium text-[var(--text-primary)]">decision_audit_log</span> (K-6) —
            Kaori ghi lại canonical đã chọn, source (exact/fuzzy/llm/manual), và confidence để có thể truy ngược nếu phân tích sai.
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
          <Button onClick={confirm} isLoading={confirming} disabled={mappings.length === 0}>
            Xác nhận + sang Bước 3
            <ChevronRight className="w-4 h-4 ml-1" />
          </Button>
        </div>
      </div>
    </>
  );
}

function Th({ children }: any) {
  return <th className="px-5 py-3 text-left text-[11px] font-semibold uppercase tracking-wider text-[var(--text-secondary)]">{children}</th>;
}
function Td({ children, className }: any) {
  return <td className={cn('px-5 py-3', className)}>{children}</td>;
}
