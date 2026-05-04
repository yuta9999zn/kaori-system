// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 38. /p2/analysis/advanced — Advanced Analysis (F-033 PR A — surface only)
// ----------------------------------------------------------------------------
// Cohort cross-workspace + AI bên ngoài (consent K-4) + MANAGER approval gate.
//
// PR A status: BE returns 501 if a body is POSTed at tier='advanced'. The FE
// renders the form so users can see the shape that ships in PR B, but the
// run button surfaces the 501 response as an explanatory banner instead of
// pretending the call works.
// ============================================================================

import React, { useEffect, useState } from 'react';
import {
  ChevronLeft, FlaskConical, Globe, Sparkles, ArrowRight, ShieldCheck,
  AlertTriangle, Lock, CheckCircle2, Activity, Users, Calendar,
} from 'lucide-react';

import {
  Button, Badge, ErrorBanner, Checkbox, cn,
  api, type ProblemDetails,
} from '@/components/p2/foundation';
import { AppShell, PageHeader } from '@/components/p2/shell';

interface Workspace { id: string; name: string; can_include: boolean; member_role: 'MANAGER' | 'ANALYST'; }
interface Quota     { external_calls_used: number; external_calls_limit: number; }

export default function AnalystAdvancedPage() {
  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [includes,   setIncludes]   = useState<Set<string>>(new Set());
  const [quota,      setQuota]      = useState<Quota | null>(null);
  const [consent,    setConsent]    = useState(false);
  const [question,   setQuestion]   = useState('');
  const [requireManager, setRequireManager] = useState(true);
  const [problem,    setProblem]    = useState<ProblemDetails | null>(null);

  useEffect(() => {
    Promise.all([
      api<{ items: Workspace[] }>('/api/v1/analysis/cross-workspaces'),
      api<Quota>('/api/v1/analysis/quota/external-ai').then((r) => ({
        external_calls_used:  r.external_calls_used,
        external_calls_limit: r.external_calls_limit,
      })),
    ])
      .then(([w, q]) => {
        setWorkspaces(w.items);
        setQuota(q);
      })
      .catch((err) => setProblem(err));
  }, []);

  async function handleDispatch() {
    setProblem(null);
    try {
      // PR A returns 501 here on purpose. We surface that as the
      // RFC-7807 banner so the user understands the gap.
      await api('/api/v1/analysis/runs', {
        method: 'POST',
        body: JSON.stringify({
          tier:             'advanced',
          framework:        'swot',
          question:         question.trim() || 'placeholder',
          source_ids:       [{ layer: 'gold', id: 'placeholder' }],
          consent_external: true,
          workspace_ids:    Array.from(includes),
        }),
      });
    } catch (err: any) {
      setProblem(err);
    }
  }

  function toggle(id: string) {
    setIncludes((s) => {
      const n = new Set(s);
      if (n.has(id)) n.delete(id); else n.add(id);
      return n;
    });
  }

  const quotaPct = quota ? Math.round((quota.external_calls_used / Math.max(1, quota.external_calls_limit)) * 100) : 0;

  return (
    <AppShell currentPath="/p2/analysis/advanced">
      <PageHeader
        title="Phân tích nâng cao"
        description="Cohort cross-workspace · AI bên ngoài · cần MANAGER duyệt nếu workspace ở chế độ strict."
        actions={
          <>
            <Badge variant="info">Phase 2 · F-033</Badge>
            <Button variant="tertiary" onClick={() => (window.location.href = '/p2/analysis')}>
              <ChevronLeft className="w-4 h-4 mr-1" />
              Hub
            </Button>
          </>
        }
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1100px] mx-auto space-y-5">
        <ErrorBanner problem={problem} />

        {/* Tier strip + quota */}
        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-4 shadow-soft-sm">
          <div className="flex items-center justify-between gap-3 flex-wrap">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-md-custom bg-[var(--primary-gold)]/10 flex items-center justify-center">
                <FlaskConical className="w-5 h-5 text-[var(--primary-gold-dark)]" />
              </div>
              <div>
                <h3 className="font-serif text-base text-[var(--text-primary)]">Nâng cao</h3>
                <p className="text-xs text-[var(--text-secondary)]">Cross-workspace · AI bên ngoài</p>
              </div>
            </div>
            {quota && (
              <div className="flex items-center gap-2">
                <Badge variant={quotaPct >= 80 ? 'warning' : 'default'}>
                  AI ngoài: {quota.external_calls_used} / {quota.external_calls_limit}
                </Badge>
                {consent && <Badge variant="warning"><Globe className="w-3 h-3 mr-1 inline" />Sẽ trừ quota</Badge>}
              </div>
            )}
          </div>
        </div>

        {/* Workspace cohort picker */}
        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] shadow-soft-sm overflow-hidden">
          <div className="px-5 py-4 border-b border-[var(--border-color)]/60">
            <h4 className="font-serif text-sm text-[var(--text-primary)]">Workspace tham gia cohort</h4>
            <p className="text-xs text-[var(--text-secondary)] mt-0.5">Bạn chỉ thấy workspace có vai trò ≥ ANALYST. RLS được giữ nguyên ở mọi query.</p>
          </div>
          <div className="p-3 space-y-1.5 max-h-[280px] overflow-y-auto">
            {workspaces.length === 0 ? (
              <p className="text-sm text-[var(--text-secondary)] text-center py-6">— Bạn chỉ thuộc 1 workspace —</p>
            ) : workspaces.map((w) => (
              <div
                key={w.id}
                className={cn(
                  'flex items-center justify-between gap-3 p-2.5 rounded-md-custom border',
                  includes.has(w.id)
                    ? 'border-[var(--primary-gold)] bg-[var(--primary-gold)]/5'
                    : 'border-[var(--border-color)] bg-[var(--bg-card)]',
                  !w.can_include && 'opacity-60',
                )}
              >
                <Checkbox
                  checked={includes.has(w.id)}
                  disabled={!w.can_include}
                  onChange={() => toggle(w.id)}
                  label={
                    <span className="inline-flex items-center gap-2">
                      <Users className="w-3.5 h-3.5 text-[var(--primary-gold-dark)]" />
                      <span className="text-[var(--text-primary)]">{w.name}</span>
                    </span>
                  }
                />
                <Badge variant={w.member_role === 'MANAGER' ? 'success' : 'default'}>{w.member_role}</Badge>
              </div>
            ))}
          </div>
        </div>

        {/* Privacy + question */}
        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-5 shadow-soft-sm space-y-4">
          <div className={cn(
            'p-3 rounded-md-custom border-2 transition-colors',
            consent
              ? 'border-[var(--state-warning)]/60 bg-[var(--state-warning)]/5'
              : 'border-[var(--state-success)]/40 bg-[var(--state-success)]/5',
          )}>
            <Checkbox
              checked={consent}
              onChange={() => setConsent(!consent)}
              label={
                <span className="inline-flex items-center gap-2">
                  {consent ? <Globe className="w-4 h-4 text-[var(--state-warning)]" /> : <Lock className="w-4 h-4 text-[var(--state-success)]" />}
                  <span className="text-[var(--text-primary)]">
                    {consent ? 'Đồng ý gọi AI bên ngoài (Claude / GPT-4o) sau khi PII-mask (K-5)' : 'Chỉ dùng Qwen 2.5 nội bộ'}
                  </span>
                </span>
              }
            />
            {consent && (
              <p className="text-xs text-[#9E814D] mt-2 ml-6">
                Sẽ trừ vào quota external AI tháng. PII (email/SĐT/ID) được mask trước khi gửi.
              </p>
            )}
          </div>

          {requireManager && consent && (
            <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--state-warning)]/10 border border-[var(--state-warning)]/30 text-xs text-[#9E814D]">
              <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
              <p>
                Workspace của bạn ở chế độ <span className="font-mono">privacy=strict</span>. Run sẽ vào hàng đợi và chờ MANAGER duyệt trước khi dispatch.
              </p>
            </div>
          )}

          <div>
            <label className="text-sm font-medium text-[var(--text-primary)]">Câu hỏi cohort</label>
            <textarea
              value={question}
              onChange={(e) => setQuestion(e.target.value)}
              rows={3}
              placeholder="Ví dụ: So sánh churn rate Q1/Q2 giữa các workspace bán lẻ thuộc cohort SMB."
              className="mt-1 w-full px-3 py-2 text-sm bg-white border border-[var(--border-color)] rounded-md-custom focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
            />
          </div>

          <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--state-info)]/10 border border-[var(--state-info)]/30 text-xs text-[#52647D]">
            <ShieldCheck className="w-4 h-4 shrink-0 mt-0.5" />
            <p>
              <span className="font-medium">F-033 PR B</span> sẽ wire engine cross-workspace + dispatch tới Claude/GPT-4o (sau PII mask K-5) + approval queue. Hiện tại button bên dưới sẽ trả 501 RFC 7807 banner — đó là gate có chủ ý của PR A.
            </p>
          </div>

          <Button onClick={handleDispatch} className="w-full">
            <Sparkles className="w-4 h-4 mr-2" />
            Dispatch (sẽ trả 501 — PR A gate)
            <ArrowRight className="w-4 h-4 ml-2" />
          </Button>
        </div>

        {/* Footer */}
        <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Mọi cohort run đi qua <span className="font-mono">llm_router.py</span> (K-3) → <span className="font-mono">llm-gateway:8095</span>. Audit log K-6 ghi
            đầy đủ workspace_ids + provider + prompt_hash.
          </p>
        </div>
      </div>
    </AppShell>
  );
}
