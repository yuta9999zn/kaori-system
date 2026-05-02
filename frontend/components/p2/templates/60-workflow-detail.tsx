// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 60. /p2/workflows/[id] — Workflow Detail (F-065 🔵 Phase 2)
// ----------------------------------------------------------------------------
// Visual builder DAG-style cho workflow:
//   - Header: tên + status pill + trigger config (cron/event).
//   - Canvas trung tâm: list step dạng vertical chain (start → step1 → step2 → end).
//     Mỗi step có icon theo kind (data/llm/condition/notification/wait), config
//     inline khi chọn.
//   - Right panel: inspector chỉnh thuộc tính step được chọn.
//   - Footer: Save / Test (mở file 61) / Pause/Resume.
//
// Wire (Phase 2): `GET/PATCH /api/v1/workflows/{id}`. Backend Temporal.io
// chuyển payload step → workflow definition.
// ============================================================================

import React, { useMemo, useState } from 'react';
import {
  Workflow, ArrowLeft, Save, PlayCircle, PauseCircle, Plus,
  ArrowDown, Trash2, Database, Brain, GitBranch, Bell, Clock,
  Settings as SettingsIcon, GripVertical, ShieldCheck, FlaskConical,
} from 'lucide-react';

import {
  Button, Badge, Input, ErrorBanner, SuccessBanner, api, cn,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { AppShell, PageHeader } from '@/components/p2/shell';

// ============================================================================
// Step schema
// ============================================================================

type StepKind = 'data_query' | 'llm_call' | 'condition' | 'notification' | 'wait';

interface StepMeta {
  kind:        StepKind;
  label:       string;
  icon:        any;
  description: string;
}

const STEP_PALETTE: StepMeta[] = [
  { kind: 'data_query',   label: 'Truy vấn dữ liệu', icon: Database,    description: 'SELECT từ Gold dataset.' },
  { kind: 'llm_call',     label: 'Gọi LLM',           icon: Brain,        description: 'Gọi llm_router (K-3).' },
  { kind: 'condition',    label: 'Điều kiện',         icon: GitBranch,   description: 'If/then nhánh logic.' },
  { kind: 'notification', label: 'Thông báo',         icon: Bell,         description: 'Email · in-app · Kafka.' },
  { kind: 'wait',         label: 'Chờ',                icon: Clock,        description: 'Sleep N giây/giờ.' },
];

interface WorkflowStep {
  id:    string;
  kind:  StepKind;
  name:  string;
  // Polymorphic config — kept loose for template.
  query?:           string;
  prompt?:          string;
  consent_external?: boolean;
  condition?:       string;
  channel?:         'email' | 'in_app' | 'kafka';
  recipients?:      string;
  wait_seconds?:    number;
}

let _seq = 0;
function newStep(kind: StepKind): WorkflowStep {
  _seq += 1;
  const id = `st_${Date.now()}_${_seq}`;
  switch (kind) {
    case 'data_query':   return { id, kind, name: 'Truy vấn doanh thu', query: 'SELECT month, revenue FROM monthly_revenue_gold WHERE month >= NOW() - INTERVAL 90 DAY' };
    case 'llm_call':     return { id, kind, name: 'Tóm tắt insight', prompt: 'Tóm tắt xu hướng doanh thu 90 ngày qua.', consent_external: false };
    case 'condition':    return { id, kind, name: 'Doanh thu giảm > 10%?', condition: 'revenue_change_pct < -10' };
    case 'notification': return { id, kind, name: 'Email cho MANAGER', channel: 'email', recipients: 'manager@acme.vn' };
    case 'wait':         return { id, kind, name: 'Chờ 5 phút', wait_seconds: 300 };
  }
}

// ============================================================================
// Page
// ============================================================================

export default function WorkflowDetailPage() {
  const [name, setName] = useState('Insight digest hằng ngày');
  const [status, setStatus] = useState<'active' | 'paused' | 'draft'>('active');
  const [trigger, setTrigger] = useState<'cron' | 'event' | 'manual'>('cron');
  const [triggerMeta, setTriggerMeta] = useState('0 8 * * *');

  const [steps, setSteps] = useState<WorkflowStep[]>([
    { id: 'st_1', kind: 'data_query',   name: 'Lấy insight 24h',         query: 'SELECT * FROM insights WHERE created_at > NOW() - INTERVAL 1 DAY' },
    { id: 'st_2', kind: 'llm_call',     name: 'Tóm tắt 3 insight chính', prompt: 'Tóm tắt 3 insight quan trọng nhất, tone executive.', consent_external: false },
    { id: 'st_3', kind: 'notification', name: 'Email MANAGER',            channel: 'email', recipients: 'manager@acme.vn' },
  ]);

  const [selectedId, setSelectedId] = useState<string | null>(steps[0]?.id ?? null);
  const [submitting, setSubmitting] = useState(false);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const selected = useMemo(() => steps.find((s) => s.id === selectedId) ?? null, [steps, selectedId]);

  function addStep(kind: StepKind) {
    const st = newStep(kind);
    setSteps((prev) => [...prev, st]);
    setSelectedId(st.id);
  }

  function patchStep(id: string, patch: Partial<WorkflowStep>) {
    setSteps((prev) => prev.map((s) => s.id === id ? { ...s, ...patch } : s));
  }

  function deleteStep(id: string) {
    setSteps((prev) => prev.filter((s) => s.id !== id));
    if (selectedId === id) setSelectedId(null);
  }

  async function onSave() {
    setSubmitting(true);
    setProblem(null);
    setSuccess(null);
    try {
      await api(`/api/v1/workflows/wf_002`, {
        method: 'PATCH',
        body: JSON.stringify({ name, trigger, trigger_meta: triggerMeta, steps, status }),
      });
      setSuccess('Đã lưu workflow.');
    } catch (e: any) {
      setProblem(e);
    } finally {
      setSubmitting(false);
    }
  }

  function onTogglePause() {
    setStatus((prev) => (prev === 'active' ? 'paused' : 'active'));
  }

  return (
    <AppShell currentPath="/p2/workflows">
      <PageHeader
        title={name}
        description={`Workflow ID: wf_002 · ${steps.length} bước`}
        actions={
          <>
            <Badge variant={status === 'active' ? 'success' : status === 'paused' ? 'warning' : 'default'}>
              {status === 'active' ? 'Đang chạy' : status === 'paused' ? 'Tạm dừng' : 'Bản nháp'}
            </Badge>
            <a href="/p2/workflows"><Button variant="tertiary" size="md"><ArrowLeft className="w-4 h-4 mr-2" /> Danh sách</Button></a>
            <a href="/p2/workflows/wf_002/test">
              <Button variant="secondary" size="md"><FlaskConical className="w-4 h-4 mr-2" /> Test</Button>
            </a>
            <Button variant="secondary" size="md" onClick={onTogglePause}>
              {status === 'active' ? <PauseCircle className="w-4 h-4 mr-2" /> : <PlayCircle className="w-4 h-4 mr-2" />}
              {status === 'active' ? 'Tạm dừng' : 'Kích hoạt'}
            </Button>
            <Button variant="primary" size="md" onClick={onSave} isLoading={submitting}>
              <Save className="w-4 h-4 mr-2" /> Lưu
            </Button>
          </>
        }
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1500px] mx-auto space-y-4">
        {problem && <ErrorBanner problem={problem} />}
        {success && <SuccessBanner message={success} />}

        {/* Header card: name + trigger */}
        <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm grid grid-cols-1 md:grid-cols-3 gap-4">
          <Input label="Tên workflow" value={name} onChange={(e) => setName(e.target.value)} />
          <div className="space-y-2">
            <label className="text-sm font-medium text-[var(--text-primary)]">Trigger</label>
            <select
              value={trigger}
              onChange={(e) => setTrigger(e.target.value as any)}
              className="w-full h-10 px-3 bg-white border border-[var(--border-color)] rounded-md-custom text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 focus:border-[var(--primary-gold)]"
            >
              <option value="cron">Cron (định kỳ)</option>
              <option value="event">Event (Kafka topic)</option>
              <option value="manual">Thủ công</option>
            </select>
          </div>
          <Input
            label={trigger === 'cron' ? 'Cron expression' : trigger === 'event' ? 'Tên topic / event' : 'Ghi chú'}
            value={triggerMeta}
            onChange={(e) => setTriggerMeta(e.target.value)}
            placeholder={trigger === 'cron' ? '0 8 * * *' : trigger === 'event' ? 'kaori.user.invited' : 'Mô tả khi nào trigger thủ công'}
            disabled={trigger === 'manual'}
          />
        </div>

        <div className="grid grid-cols-1 xl:grid-cols-[260px_1fr_320px] gap-4 min-h-[600px]">
          {/* Left palette */}
          <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-4 shadow-soft-sm">
            <div className="flex items-center gap-2 mb-3">
              <Plus className="w-4 h-4 text-[var(--primary-gold-dark)]" />
              <h3 className="font-serif text-sm text-[var(--text-primary)]">Thêm bước</h3>
            </div>
            <div className="space-y-1.5">
              {STEP_PALETTE.map((p) => {
                const Icon = p.icon;
                return (
                  <button
                    key={p.kind}
                    onClick={() => addStep(p.kind)}
                    className="w-full flex items-start gap-2 p-2 rounded-md-custom border border-transparent hover:border-[var(--primary-gold)]/30 hover:bg-[var(--bg-app)] transition-colors text-left"
                  >
                    <Icon className="w-4 h-4 text-[var(--primary-gold-dark)] mt-0.5 shrink-0" />
                    <div className="min-w-0">
                      <p className="text-sm font-medium text-[var(--text-primary)]">{p.label}</p>
                      <p className="text-[11px] text-[var(--text-secondary)] mt-0.5 leading-snug">{p.description}</p>
                    </div>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Center DAG canvas */}
          <DagCanvas
            steps={steps}
            selectedId={selectedId}
            onSelect={setSelectedId}
            onDelete={deleteStep}
          />

          {/* Right inspector */}
          <Inspector step={selected} onChange={(p) => selected && patchStep(selected.id, p)} />
        </div>

        <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Step kind <span className="font-mono">llm_call</span> luôn đi qua <span className="font-mono">llm_router.py</span> (K-3).
            <span className="font-mono"> consent_external=true</span> chỉ được phép khi workspace đã opt-in (K-4).
          </p>
        </div>
      </div>
    </AppShell>
  );
}

// ============================================================================
// Sub-components
// ============================================================================

function DagCanvas({
  steps, selectedId, onSelect, onDelete,
}: {
  steps:      WorkflowStep[];
  selectedId: string | null;
  onSelect:   (id: string) => void;
  onDelete:   (id: string) => void;
}) {
  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom shadow-soft-sm overflow-hidden">
      <div className="border-b border-[var(--border-color)] px-4 py-2 flex items-center justify-between bg-[var(--bg-app)]">
        <div className="flex items-center gap-2">
          <Workflow className="w-4 h-4 text-[var(--primary-gold-dark)]" />
          <span className="text-xs font-medium text-[var(--text-secondary)] uppercase tracking-wider">Canvas</span>
        </div>
        <span className="text-[11px] text-[var(--text-secondary)]">{steps.length} bước</span>
      </div>
      <div className="p-6 lg:p-8 min-h-[480px] flex flex-col items-center">
        {/* Start node */}
        <div className="w-32 h-12 rounded-full bg-[var(--state-success)]/15 border-2 border-[var(--state-success)]/40 flex items-center justify-center text-sm font-medium text-[#5C856A]">
          ▶ Bắt đầu
        </div>

        {steps.length === 0 ? (
          <p className="text-sm text-[var(--text-secondary)] my-12">Workflow trống — thêm bước ở cột trái.</p>
        ) : (
          steps.map((s, i) => (
            <React.Fragment key={s.id}>
              <Connector />
              <StepNode
                step={s}
                index={i}
                active={s.id === selectedId}
                onClick={() => onSelect(s.id)}
                onDelete={() => onDelete(s.id)}
              />
            </React.Fragment>
          ))
        )}

        <Connector />
        <div className="w-32 h-12 rounded-full bg-[var(--text-secondary)]/15 border-2 border-[var(--text-secondary)]/40 flex items-center justify-center text-sm font-medium text-[var(--text-secondary)]">
          ■ Kết thúc
        </div>
      </div>
    </div>
  );
}

function Connector() {
  return (
    <div className="flex flex-col items-center my-1">
      <div className="w-px h-6 bg-[var(--border-color)]" />
      <ArrowDown className="w-3 h-3 text-[var(--text-secondary)]" />
    </div>
  );
}

function StepNode({
  step: s, index, active, onClick, onDelete,
}: {
  step:    WorkflowStep;
  index:   number;
  active:  boolean;
  onClick: () => void;
  onDelete: () => void;
}) {
  const meta = STEP_PALETTE.find((p) => p.kind === s.kind)!;
  const Icon = meta.icon;
  return (
    <div
      onClick={onClick}
      className={cn(
        'group relative w-[360px] max-w-full rounded-md-custom border-2 cursor-pointer transition-all p-3',
        active
          ? 'border-[var(--primary-gold)] bg-[var(--primary-gold)]/8 shadow-soft-md'
          : 'border-[var(--border-color)] bg-[var(--bg-app)] hover:border-[var(--primary-gold)]/40',
      )}
    >
      <div className="flex items-start gap-3">
        <div className="w-9 h-9 rounded-md-custom bg-[var(--primary-gold)]/15 flex items-center justify-center shrink-0">
          <Icon className="w-4 h-4 text-[var(--primary-gold-dark)]" />
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2">
            <span className="text-[10px] uppercase tracking-wider text-[var(--text-secondary)] font-medium">Bước {index + 1} · {meta.label}</span>
          </div>
          <p className="text-sm font-medium text-[var(--text-primary)] mt-0.5 line-clamp-1">{s.name}</p>
        </div>
        <button
          onClick={(e) => { e.stopPropagation(); onDelete(); }}
          className="opacity-0 group-hover:opacity-100 p-1 text-[var(--text-secondary)] hover:text-[var(--state-error)] transition-all"
          aria-label="Xoá bước"
        >
          <Trash2 className="w-3.5 h-3.5" />
        </button>
      </div>
    </div>
  );
}

function Inspector({
  step, onChange,
}: { step: WorkflowStep | null; onChange: (patch: Partial<WorkflowStep>) => void }) {
  if (!step) {
    return (
      <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm">
        <div className="flex flex-col items-center justify-center py-12 text-center">
          <SettingsIcon className="w-10 h-10 text-[var(--text-secondary)]/30 mb-2" />
          <p className="text-sm text-[var(--text-secondary)]">Chọn 1 bước để chỉnh thuộc tính.</p>
        </div>
      </div>
    );
  }

  const meta = STEP_PALETTE.find((m) => m.kind === step.kind)!;
  const Icon = meta.icon;

  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm space-y-4">
      <div className="flex items-center gap-2 pb-3 border-b border-[var(--border-color)]/60">
        <Icon className="w-4 h-4 text-[var(--primary-gold-dark)]" />
        <h3 className="font-serif text-sm text-[var(--text-primary)]">{meta.label}</h3>
      </div>

      <Input label="Tên bước" value={step.name} onChange={(e) => onChange({ name: e.target.value })} />

      {step.kind === 'data_query' && (
        <div className="space-y-2">
          <label className="text-sm font-medium text-[var(--text-primary)]">SQL query</label>
          <textarea
            value={step.query ?? ''}
            onChange={(e) => onChange({ query: e.target.value })}
            rows={5}
            className="w-full px-3 py-2 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs font-mono text-[var(--text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 focus:border-[var(--primary-gold)] transition-all resize-none"
          />
          <p className="text-[11px] text-[var(--text-secondary)]">Chỉ chạy trên Gold dataset. RLS tự áp tenant_id (K-1).</p>
        </div>
      )}

      {step.kind === 'llm_call' && (
        <>
          <div className="space-y-2">
            <label className="text-sm font-medium text-[var(--text-primary)]">Prompt</label>
            <textarea
              value={step.prompt ?? ''}
              onChange={(e) => onChange({ prompt: e.target.value })}
              rows={5}
              className="w-full px-3 py-2 bg-white border border-[var(--border-color)] rounded-md-custom text-sm text-[var(--text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 focus:border-[var(--primary-gold)] transition-all resize-none"
            />
          </div>
          <label className="flex items-start gap-2 p-3 rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-app)]/40 cursor-pointer">
            <input
              type="checkbox"
              checked={!!step.consent_external}
              onChange={(e) => onChange({ consent_external: e.target.checked })}
              className="mt-0.5 w-4 h-4 accent-[var(--primary-gold)]"
            />
            <div>
              <p className="text-xs font-medium text-[var(--text-primary)]">Cho phép AI ngoài</p>
              <p className="text-[11px] text-[var(--text-secondary)] mt-0.5">K-4: yêu cầu workspace bật consent. K-5: PII tự che.</p>
            </div>
          </label>
        </>
      )}

      {step.kind === 'condition' && (
        <Input
          label="Biểu thức điều kiện"
          value={step.condition ?? ''}
          onChange={(e) => onChange({ condition: e.target.value })}
          placeholder="VD: revenue_change_pct < -10"
          helperText="JS expression — biến lấy từ output các bước trước."
        />
      )}

      {step.kind === 'notification' && (
        <>
          <div className="space-y-2">
            <label className="text-sm font-medium text-[var(--text-primary)]">Kênh</label>
            <select
              value={step.channel ?? 'email'}
              onChange={(e) => onChange({ channel: e.target.value as any })}
              className="w-full h-10 px-3 bg-white border border-[var(--border-color)] rounded-md-custom text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30 focus:border-[var(--primary-gold)]"
            >
              <option value="email">Email (notification-service)</option>
              <option value="in_app">In-app (Bell icon)</option>
              <option value="kafka">Kafka topic</option>
            </select>
          </div>
          <Input
            label="Người nhận"
            value={step.recipients ?? ''}
            onChange={(e) => onChange({ recipients: e.target.value })}
            placeholder="manager@acme.vn"
          />
        </>
      )}

      {step.kind === 'wait' && (
        <Input
          label="Số giây chờ"
          type="number"
          value={step.wait_seconds ?? 0}
          onChange={(e) => onChange({ wait_seconds: Number(e.target.value) })}
          helperText="Tối đa 86400 (1 ngày). Phase 2 hỗ trợ wait dài hơn qua Temporal Timer."
        />
      )}
    </div>
  );
}
