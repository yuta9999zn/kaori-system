// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 36. /p2/analysis/basic — Basic Analysis (F-033 🔵 Phase 2)
// ----------------------------------------------------------------------------
// 1 pipeline + 1 template + Qwen nội bộ → narrative + chart + 3 khuyến nghị.
// Phase 1 alternative: dùng Pipeline Wizard step-4 để chạy template tương tự.
//
// Endpoint khi F-033 ship: POST /api/v2/enterprise/analysis/run
//   body: { tier: 'basic', source_id, template_id, question }
// ============================================================================

import React, { useEffect, useState } from 'react';
import {
  ChevronLeft, FlaskConical, Lightbulb, ShieldCheck, Lock, ArrowRight,
  Database, Layers, Sparkles,
} from 'lucide-react';

import { Button, Badge, ErrorBanner, cn, api, type ProblemDetails } from '@/components/p2/foundation';
import { AppShell, PageHeader } from '@/components/p2/shell';

interface PipelineRun  { id: string; title: string; finished_at: string; }
interface Template     { id: string; name: string; description: string; }

export default function AnalystBasicPage() {
  const params    = new URLSearchParams(window.location.search);
  const initialScope = (params.get('scope') ?? 'single') as 'single' | 'multi' | 'cross';

  const [pipelines, setPipelines] = useState<PipelineRun[]>([]);
  const [templates, setTemplates] = useState<Template[]>([]);
  const [pipelineId, setPipelineId] = useState<string>('');
  const [templateId, setTemplateId] = useState<string>('');
  const [question, setQuestion]   = useState('');
  const [problem, setProblem]     = useState<ProblemDetails | null>(null);

  useEffect(() => {
    Promise.all([
      api<{ items: PipelineRun[] }>('/api/v1/pipelines?status=analysis_complete&limit=20'),
      api<{ items: Template[] }>('/api/v2/enterprise/analysis/templates?tier=basic'),
    ])
      .then(([p, t]) => {
        setPipelines(p.items);
        setTemplates(t.items);
        if (p.items[0]) setPipelineId(p.items[0].id);
        if (t.items[0]) setTemplateId(t.items[0].id);
      })
      .catch((err) => setProblem(err));
  }, []);

  return (
    <AppShell currentPath="/p2/analysis/basic">
      <PageHeader
        title="Phân tích cơ bản"
        description="1 pipeline · 1 template · Qwen nội bộ. Phù hợp câu hỏi nhanh."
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

      <div className="px-6 lg:px-8 py-6 max-w-[900px] mx-auto space-y-5">
        <ErrorBanner problem={problem} />

        {/* Tier strip */}
        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-4 shadow-soft-sm">
          <div className="flex items-center justify-between gap-3 flex-wrap">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-md-custom bg-[var(--primary-gold)]/10 flex items-center justify-center">
                <FlaskConical className="w-5 h-5 text-[var(--primary-gold-dark)]" />
              </div>
              <div>
                <h3 className="font-serif text-base text-[var(--text-primary)]">Cơ bản</h3>
                <p className="text-xs text-[var(--text-secondary)]">Scope: {initialScope === 'single' ? 'Single pipeline' : initialScope === 'multi' ? 'Multi pipeline' : 'Cross workspace'}</p>
              </div>
            </div>
            <Badge variant="success">
              <Lock className="w-3 h-3 mr-1 inline" />
              Qwen 2.5 nội bộ
            </Badge>
          </div>
        </div>

        {/* Form */}
        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-5 shadow-soft-sm space-y-4">
          <div>
            <label className="text-sm font-medium text-[var(--text-primary)]">Pipeline nguồn</label>
            <div className="relative mt-1">
              <Database className="w-4 h-4 text-[var(--text-secondary)] absolute left-3 top-1/2 -translate-y-1/2" />
              <select
                value={pipelineId}
                onChange={(e) => setPipelineId(e.target.value)}
                className="w-full pl-9 pr-3 py-2 bg-white border border-[var(--border-color)] rounded-md-custom text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
              >
                {pipelines.length === 0 && <option value="">— Chưa có pipeline đã chạy xong —</option>}
                {pipelines.map((p) => <option key={p.id} value={p.id}>{p.title}</option>)}
              </select>
            </div>
          </div>

          <div>
            <label className="text-sm font-medium text-[var(--text-primary)]">Template phân tích</label>
            <div className="relative mt-1">
              <Layers className="w-4 h-4 text-[var(--text-secondary)] absolute left-3 top-1/2 -translate-y-1/2" />
              <select
                value={templateId}
                onChange={(e) => setTemplateId(e.target.value)}
                className="w-full pl-9 pr-3 py-2 bg-white border border-[var(--border-color)] rounded-md-custom text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
              >
                {templates.length === 0 && <option value="">— Chưa có template —</option>}
                {templates.map((t) => <option key={t.id} value={t.id}>{t.name}</option>)}
              </select>
            </div>
            {templateId && (
              <p className="text-xs text-[var(--text-secondary)] mt-1.5 leading-relaxed">
                {templates.find((t) => t.id === templateId)?.description}
              </p>
            )}
          </div>

          <div>
            <label className="text-sm font-medium text-[var(--text-primary)]">Câu hỏi cụ thể</label>
            <textarea
              value={question}
              onChange={(e) => setQuestion(e.target.value)}
              rows={3}
              placeholder="Ví dụ: Top 3 yếu tố ảnh hưởng doanh thu tháng 4?"
              className="mt-1 w-full px-3 py-2 text-sm bg-white border border-[var(--border-color)] rounded-md-custom focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
            />
          </div>

          <Button
            disabled
            title="Phase 2 — Sắp ra mắt"
            className="w-full"
          >
            <Sparkles className="w-4 h-4 mr-2" />
            Chạy phân tích cơ bản
            <ArrowRight className="w-4 h-4 ml-2" />
          </Button>
        </div>

        {/* What you'll get */}
        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-4 shadow-soft-sm">
          <p className="font-serif text-sm text-[var(--text-primary)] mb-3">Kết quả sẽ gồm</p>
          <ul className="space-y-1.5 text-sm">
            <li className="flex items-start gap-2"><Lightbulb className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" /><span className="text-[var(--text-primary)]">Narrative tóm tắt 3-5 câu</span></li>
            <li className="flex items-start gap-2"><Lightbulb className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" /><span className="text-[var(--text-primary)]">1 chart minh hoạ</span></li>
            <li className="flex items-start gap-2"><Lightbulb className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" /><span className="text-[var(--text-primary)]">3 khuyến nghị hành động (có thể chuyển thành quyết định)</span></li>
          </ul>
        </div>

        {/* Phase 1 alternative */}
        <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Phase 1 đã có <a href="/p2/pipelines/new" className="text-[var(--primary-gold-dark)] underline">Pipeline Wizard</a> + <span className="font-medium text-[var(--text-primary)]">ChatPanel</span> (Sprint 8) cho luồng tương tự — anh có thể dùng ngay.
          </p>
        </div>
      </div>
    </AppShell>
  );
}
