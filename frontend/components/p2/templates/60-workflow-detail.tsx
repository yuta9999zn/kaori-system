// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 60. /p2/workflows/[id] — Workflow Builder + Tree Viewer
//                          (P15-S11 Tuần 8 — anh's pivot 2026-05-15)
// ----------------------------------------------------------------------------
// Two-tab page on the same workflow:
//
//   TAB "Builder" — vertical chain of CARDS (steps). Click → edit drawer
//     with title + Vietnamese title + note + hashtags + required documents.
//     Reorder via up/down chevrons (drag-drop is Phase 2 polish).
//
//   TAB "Cây tài liệu" — same chain but each card shows attached_documents[]
//     pulled from GET /workflows/{id}/tree. This is anh's "sơ đồ tree" —
//     where uploaded files live attached to the workflow step they came from.
//
// Backend (ai-orchestrator/routers/workflow_builder.py):
//   GET  /api/v1/workflows/{id}                    — workflow header
//   GET  /api/v1/workflows/{id}/tree               — nested workflow → cards → docs
//   POST /api/v1/workflows/{id}/nodes              — add card
//   PUT  /api/v1/workflows/{id}/nodes/{nid}        — edit card
//   DELETE /api/v1/workflows/{id}/nodes/{nid}      — remove card
//   POST /api/v1/workflows/{id}/edges              — connect cards (sequence)
// ============================================================================

import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Workflow as WorkflowIcon, ArrowLeft, Save, Plus,
  ArrowDown, Trash2, Hash, FileText, ChevronUp, ChevronDown,
  Layers, Upload, ExternalLink, Loader2, X, Tag, FilePlus, Edit3,
  GitBranch, ArrowRight, Network, Building2, Briefcase,
  PlayCircle, PauseCircle, Archive, RotateCcw, CheckCircle2,
} from 'lucide-react';

import {
  Button, Badge, Input, ErrorBanner, SuccessBanner, api, cn,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { AppShell, PageHeader } from '@/components/p2/shell';
import { SkeletonWorkflowDetail, SkeletonTreeTab, SkeletonReportsTab } from '@/components/p2/skeleton';
import { formatProblem, SUCCESS } from '@/lib/i18n/messages';

// ─── Shapes mirror BE response ───────────────────────────────────

interface WorkflowOut {
  workflow_id:      string;
  enterprise_id:    string;
  department_id:    string;
  branch_id:        string | null;
  name:             string;
  name_vi:          string | null;
  description:      string | null;
  category:         string | null;
  state:            string;
  version:          number;
  source:           string;
  created_at:       string;
  last_modified_at: string;
}

interface RequiredDoc { kind: string; name: string; required: boolean }

type WorkflowNodeType = 'step' | 'decision_if_else' | 'decision_switch' | 'approval_gate';

interface CardNode {
  node_id:                 string;
  workflow_id:             string;
  title:                   string;
  title_vi:                string | null;
  note:                    string | null;
  hashtags:                string[];
  required_document_types: RequiredDoc[];
  expected_mapping_template_id: string | null;
  node_type:               WorkflowNodeType | string;
  category:                string;
  side_effect_class:       string;
  position_x:              number;
  position_y:              number;
  sequence_order:          number;
  decision_config?:        Record<string, any>;
  attached_documents?:     AttachedDoc[];   // only present in tree response
}

interface AttachedDoc {
  attachment_id: string;
  file_id:       string;
  filename:      string;
  row_count:     number;
  sha256:        string;
  document_kind: string | null;
  uploaded_at:   string | null;
  uploaded_by:   string | null;
  notes:         string | null;
}

interface EdgeOut {
  edge_id:        string;
  source_node_id: string;
  target_node_id: string;
  condition:      string | null;
  label:          string | null;
}

interface TreeResponse {
  workflow: WorkflowOut;
  nodes:    CardNode[];
  edges:    EdgeOut[];
}

// ─── Page ────────────────────────────────────────────────────────

export default function WorkflowDetailPage({ workflowId }: { workflowId: string }) {
  const [tab, setTab] = useState<'builder' | 'tree' | 'reports'>('builder');
  const [tree, setTree] = useState<TreeResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [problem, setProblem] = useState<ProblemDetails | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [selectedCardId, setSelectedCardId] = useState<string | null>(null);

  const loadTree = useCallback(async () => {
    setLoading(true);
    try {
      const t = await api<TreeResponse>(`/api/v1/workflows/${workflowId}/tree`);
      setTree(t);
      if (!selectedCardId && t.nodes.length > 0) setSelectedCardId(t.nodes[0].node_id);
    } catch (e: any) {
      setProblem(e);
    } finally {
      setLoading(false);
    }
  }, [workflowId, selectedCardId]);

  useEffect(() => { loadTree(); }, [loadTree]);

  const cards = tree?.nodes ?? [];
  const sortedCards = useMemo(
    () => [...cards].sort((a, b) => a.sequence_order - b.sequence_order),
    [cards],
  );
  const selected = useMemo(
    () => sortedCards.find((n) => n.node_id === selectedCardId) ?? null,
    [sortedCards, selectedCardId],
  );

  // ─── card mutations ─────────────────────────────────────

  async function addCard() {
    const nextOrder = (sortedCards.at(-1)?.sequence_order ?? 0) + 1;
    try {
      const created = await api<CardNode>(`/api/v1/workflows/${workflowId}/nodes`, {
        method: 'POST',
        body: JSON.stringify({
          title: `Bước ${nextOrder}`,
          title_vi: `Bước ${nextOrder}`,
          note: '',
          hashtags: [],
          required_document_types: [],
          sequence_order: nextOrder,
          position_x: 100 + (nextOrder - 1) * 220,
          position_y: 100,
        }),
      });
      // If we have a previous card, auto-edge previous → new for sequencing.
      const prev = sortedCards.at(-1);
      if (prev) {
        try {
          await api(`/api/v1/workflows/${workflowId}/edges`, {
            method: 'POST',
            body: JSON.stringify({
              source_node_id: prev.node_id,
              target_node_id: created.node_id,
              label: 'next',
            }),
          });
        } catch { /* edge add is best-effort */ }
      }
      await loadTree();
      setSelectedCardId(created.node_id);
      setSuccess(SUCCESS.node_added);
    } catch (e: any) {
      setProblem(e);
    }
  }

  // Debounced node-update with optimistic local apply.
  //
  // Each onChange in the CardEditor fires updateCard → we (a) apply the
  // patch locally so the UI stays responsive, (b) accumulate patches
  // per node in a ref, (c) restart a 600ms timer that flushes the
  // accumulated patch to BE. This collapses bursts of keystrokes into
  // a single PUT — avoids the gateway rate limit (60/min) tripping and
  // avoids race conditions where mid-edit empty strings reach BE.
  const pendingPatchesRef = useRef<Record<string, Partial<CardNode>>>({});
  const debounceTimerRef  = useRef<Record<string, ReturnType<typeof setTimeout>>>({});
  const DEBOUNCE_MS = 600;

  const flushPatch = useCallback(async (nodeId: string) => {
    const patch = pendingPatchesRef.current[nodeId];
    if (!patch || Object.keys(patch).length === 0) return;
    delete pendingPatchesRef.current[nodeId];
    try {
      await api(`/api/v1/workflows/${workflowId}/nodes/${nodeId}`, {
        method: 'PUT',
        body: JSON.stringify(patch),
      });
      // Light reload — fetches latest server state including sequence_order.
      await loadTree();
    } catch (e: any) {
      setProblem(e);
    }
  }, [workflowId, loadTree]);

  function updateCard(nodeId: string, patch: Partial<CardNode>) {
    // 1. Optimistic local apply so the form field stays responsive.
    setTree((prev) => {
      if (!prev) return prev;
      return {
        ...prev,
        nodes: prev.nodes.map((n) =>
          n.node_id === nodeId ? { ...n, ...patch } : n,
        ),
      };
    });

    // 2. Accumulate patch fields per node.
    pendingPatchesRef.current[nodeId] = {
      ...(pendingPatchesRef.current[nodeId] ?? {}),
      ...patch,
    };

    // 3. Restart debounce timer.
    const existing = debounceTimerRef.current[nodeId];
    if (existing) clearTimeout(existing);
    debounceTimerRef.current[nodeId] = setTimeout(() => {
      void flushPatch(nodeId);
    }, DEBOUNCE_MS);
  }

  async function deleteCard(nodeId: string) {
    if (!confirm('Xoá bước này khỏi workflow? Tài liệu đã upload không bị xoá khỏi Bronze.')) return;
    try {
      await api(`/api/v1/workflows/${workflowId}/nodes/${nodeId}`, { method: 'DELETE' });
      await loadTree();
      if (selectedCardId === nodeId) setSelectedCardId(null);
      setSuccess(SUCCESS.node_deleted);
    } catch (e: any) {
      setProblem(e);
    }
  }

  async function transitionState(targetState: string) {
    setSuccess(null); setProblem(null);
    try {
      await api(`/api/v1/workflows/${workflowId}`, {
        method: 'PUT',
        body: JSON.stringify({ state: targetState }),
      });
      await loadTree();
      const label: Record<string, string> = {
        DRAFT: 'Đã chuyển về bản nháp.',
        TESTING: 'Đã chuyển sang trạng thái Test.',
        ACTIVE_BASELINE: 'Đã kích hoạt workflow.',
        ARCHIVED: 'Đã lưu trữ workflow.',
      };
      setSuccess(label[targetState] || 'Đã cập nhật trạng thái.');
    } catch (e: any) {
      setProblem(e);
    }
  }

  async function moveCard(nodeId: string, dir: -1 | 1) {
    const idx = sortedCards.findIndex((n) => n.node_id === nodeId);
    const swap = sortedCards[idx + dir];
    if (!swap) return;
    const a = sortedCards[idx];
    try {
      await Promise.all([
        api(`/api/v1/workflows/${workflowId}/nodes/${a.node_id}`, {
          method: 'PUT',
          body: JSON.stringify({ sequence_order: swap.sequence_order }),
        }),
        api(`/api/v1/workflows/${workflowId}/nodes/${swap.node_id}`, {
          method: 'PUT',
          body: JSON.stringify({ sequence_order: a.sequence_order }),
        }),
      ]);
      await loadTree();
    } catch (e: any) {
      setProblem(e);
    }
  }

  if (loading && !tree) {
    return (
      <AppShell currentPath="/p2/workflows">
        <PageHeader title="Đang tải workflow…" description="" />
        <div className="px-6 lg:px-8 py-6 max-w-[1500px] mx-auto">
          <SkeletonWorkflowDetail />
        </div>
      </AppShell>
    );
  }

  if (!tree) {
    return (
      <AppShell currentPath="/p2/workflows">
        <PageHeader title="Không mở được workflow" description="" />
        <div className="px-6 lg:px-8 py-6 max-w-2xl mx-auto">
          <ErrorBanner
            problem={problem || { title: formatProblem({ status: 404 }) }}
          />
          <div className="mt-4 text-center">
            <a href="/p2/workflows">
              <Button variant="primary" size="md">
                <ArrowLeft className="w-4 h-4 mr-2" /> Quay lại danh sách
              </Button>
            </a>
          </div>
        </div>
      </AppShell>
    );
  }

  const wf = tree.workflow;

  return (
    <AppShell currentPath="/p2/workflows">
      <PageHeader
        title={wf.name_vi || wf.name}
        description={wf.description || `Workflow · ${sortedCards.length} bước · v${wf.version}`}
        actions={
          <>
            <Badge variant={
              wf.state === 'ACTIVE_BASELINE' ? 'success' :
              wf.state === 'TESTING'         ? 'warning' :
              wf.state === 'ARCHIVED'        ? 'default' :
              wf.state === 'BROKEN'          ? 'destructive' :
                                                'default'
            }>
              {wf.state === 'DRAFT'           ? 'Bản nháp' :
               wf.state === 'TESTING'         ? 'Đang test' :
               wf.state === 'ACTIVE_BASELINE' ? 'Đang chạy' :
               wf.state === 'ARCHIVED'        ? 'Đã lưu trữ' :
               wf.state}
            </Badge>

            {wf.state === 'DRAFT' && (
              <>
                <Button
                  variant="secondary" size="md"
                  onClick={() => transitionState('TESTING')}
                  title="Chuyển sang trạng thái test trước khi kích hoạt"
                >
                  <PlayCircle className="w-4 h-4 mr-2" /> Chạy thử
                </Button>
                <Button
                  variant="primary" size="md"
                  onClick={() => transitionState('ACTIVE_BASELINE')}
                  title="Kết thúc thiết kế và kích hoạt workflow"
                >
                  <CheckCircle2 className="w-4 h-4 mr-2" /> Kết thúc & Kích hoạt
                </Button>
              </>
            )}

            {wf.state === 'TESTING' && (
              <>
                <Button
                  variant="tertiary" size="md"
                  onClick={() => transitionState('DRAFT')}
                >
                  <RotateCcw className="w-4 h-4 mr-2" /> Quay lại nháp
                </Button>
                <Button
                  variant="primary" size="md"
                  onClick={() => transitionState('ACTIVE_BASELINE')}
                >
                  <CheckCircle2 className="w-4 h-4 mr-2" /> Hoàn tất Test → Kích hoạt
                </Button>
              </>
            )}

            {wf.state === 'ACTIVE_BASELINE' && (
              <>
                <Button
                  variant="tertiary" size="md"
                  onClick={() => transitionState('DRAFT')}
                  title="Tạm dừng để chỉnh sửa"
                >
                  <PauseCircle className="w-4 h-4 mr-2" /> Tạm dừng
                </Button>
                <Button
                  variant="secondary" size="md"
                  onClick={() => {
                    if (confirm('Lưu trữ workflow này? Sẽ ẩn khỏi danh sách chính nhưng dữ liệu giữ nguyên.'))
                      transitionState('ARCHIVED');
                  }}
                >
                  <Archive className="w-4 h-4 mr-2" /> Lưu trữ
                </Button>
              </>
            )}

            {wf.state === 'ARCHIVED' && (
              <Button
                variant="secondary" size="md"
                onClick={() => transitionState('DRAFT')}
                title="Khôi phục workflow đã lưu trữ"
              >
                <RotateCcw className="w-4 h-4 mr-2" /> Khôi phục
              </Button>
            )}

            <a href="/p2/workflows">
              <Button variant="tertiary" size="md"><ArrowLeft className="w-4 h-4 mr-2" /> Danh sách</Button>
            </a>
          </>
        }
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1500px] mx-auto space-y-4">
        {problem && <ErrorBanner problem={problem} />}
        {success && <SuccessBanner message={success} />}

        <Tabs tab={tab} onChange={setTab} />

        {tab === 'builder' && (
          <BuilderView
            cards={sortedCards}
            selected={selected}
            onSelect={(id) => setSelectedCardId(id)}
            onAddCard={addCard}
            onUpdate={updateCard}
            onDelete={deleteCard}
            onMove={moveCard}
          />
        )}

        {tab === 'tree' && (
          <TreeView
            workflowId={wf.workflow_id}
            cards={sortedCards}
          />
        )}

        {tab === 'reports' && (
          <ReportsTab workflowId={wf.workflow_id} />
        )}
      </div>
    </AppShell>
  );
}

// ─── Tabs ────────────────────────────────────────────────────────

function Tabs({ tab, onChange }: { tab: 'builder' | 'tree' | 'reports'; onChange: (t: any) => void }) {
  return (
    <div className="flex items-center gap-1 border-b border-[var(--border-color)]">
      {[
        { key: 'builder', label: 'Builder', icon: Edit3 },
        { key: 'tree',    label: 'Cây tài liệu', icon: Layers },
        { key: 'reports', label: 'Báo cáo',     icon: GitBranch },
      ].map((t) => {
        const Icon = t.icon;
        const active = tab === t.key;
        return (
          <button
            key={t.key}
            onClick={() => onChange(t.key)}
            className={cn(
              'inline-flex items-center gap-2 px-4 py-2 text-sm font-medium border-b-2 -mb-px transition-colors',
              active
                ? 'border-[var(--primary-gold)] text-[var(--primary-gold-dark)]'
                : 'border-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]',
            )}
          >
            <Icon className="w-4 h-4" /> {t.label}
          </button>
        );
      })}
    </div>
  );
}

// ─── BuilderView ─────────────────────────────────────────────────

function BuilderView({
  cards, selected, onSelect, onAddCard, onUpdate, onDelete, onMove,
}: {
  cards: CardNode[];
  selected: CardNode | null;
  onSelect: (id: string) => void;
  onAddCard: () => void;
  onUpdate: (id: string, patch: Partial<CardNode>) => void;
  onDelete: (id: string) => void;
  onMove: (id: string, dir: -1 | 1) => void;
}) {
  return (
    <div className="grid grid-cols-1 xl:grid-cols-[1fr_380px] gap-4">
      <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom shadow-soft-sm overflow-hidden">
        <div className="border-b border-[var(--border-color)] px-4 py-2 flex items-center justify-between bg-[var(--bg-app)]">
          <span className="text-xs font-medium uppercase tracking-wider text-[var(--text-secondary)]">
            <WorkflowIcon className="w-4 h-4 inline mr-1.5" /> Luồng bước
          </span>
          <Button size="sm" variant="primary" onClick={onAddCard}>
            <Plus className="w-3.5 h-3.5 mr-1" /> Thêm bước
          </Button>
        </div>
        <div className="p-6 min-h-[480px] flex flex-col items-center">
          <div className="w-32 h-12 rounded-full bg-emerald-100 border-2 border-emerald-300 flex items-center justify-center text-sm font-medium text-emerald-800">
            ▶ Bắt đầu
          </div>

          {cards.length === 0 ? (
            <div className="text-sm text-[var(--text-secondary)] my-12 text-center">
              <p className="mb-3">Workflow trống — bấm "Thêm bước" ở trên.</p>
              <Button size="sm" variant="secondary" onClick={onAddCard}>
                <Plus className="w-3.5 h-3.5 mr-1" /> Thêm bước đầu tiên
              </Button>
            </div>
          ) : (
            cards.map((c, i) => (
              <React.Fragment key={c.node_id}>
                <Connector from={i === 0 ? undefined : cards[i - 1]} />
                <CardBox
                  card={c}
                  index={i}
                  total={cards.length}
                  active={selected?.node_id === c.node_id}
                  onClick={() => onSelect(c.node_id)}
                  onDelete={() => onDelete(c.node_id)}
                  onMoveUp={() => onMove(c.node_id, -1)}
                  onMoveDown={() => onMove(c.node_id, 1)}
                />
              </React.Fragment>
            ))
          )}

          {cards.length > 0 && <Connector from={cards[cards.length - 1]} />}
          <div className="w-32 h-12 rounded-full bg-gray-100 border-2 border-gray-300 flex items-center justify-center text-sm font-medium text-gray-700">
            ■ Kết thúc
          </div>
        </div>
      </div>

      <CardEditor card={selected} onUpdate={onUpdate} />
    </div>
  );
}

// ─── Node-type visual style table ────────────────────────────────
//
// Anh's feedback 2026-05-15: if_else + switch trông giống step. Tách ra:
//   • icon riêng (GitBranch / Network / CheckCircle2 / numbered)
//   • accent border bên trái 4px theo màu node_type
//   • badge nhỏ ghi loại bước (Quyết định / Chọn nhánh / Cần duyệt)
//   • hint dòng tóm tắt decision_config / approver

const NODE_TYPE_STYLES: Record<string, {
  icon: React.ElementType | null;
  label: string;
  accent: string;       // tailwind class — left border + bg tint
  iconBg: string;
  iconText: string;
  badgeBg: string;
  badgeText: string;
}> = {
  decision_if_else: {
    icon: GitBranch,
    label: 'Quyết định ĐÚNG / SAI',
    accent: 'border-l-4 border-l-amber-500',
    iconBg: 'bg-amber-100',
    iconText: 'text-amber-700',
    badgeBg: 'bg-amber-50',
    badgeText: 'text-amber-800',
  },
  decision_switch: {
    icon: Network,
    label: 'Chọn nhánh (switch)',
    accent: 'border-l-4 border-l-violet-500',
    iconBg: 'bg-violet-100',
    iconText: 'text-violet-700',
    badgeBg: 'bg-violet-50',
    badgeText: 'text-violet-800',
  },
  approval_gate: {
    icon: CheckCircle2,
    label: 'Cần phê duyệt',
    accent: 'border-l-4 border-l-emerald-500',
    iconBg: 'bg-emerald-100',
    iconText: 'text-emerald-700',
    badgeBg: 'bg-emerald-50',
    badgeText: 'text-emerald-800',
  },
  step: {
    icon: null,
    label: 'Bước thường',
    accent: '',
    iconBg: 'bg-[var(--primary-gold)]/15',
    iconText: 'text-[var(--primary-gold-dark)]',
    badgeBg: 'bg-slate-50',
    badgeText: 'text-slate-600',
  },
};

function nodeStyle(t: string) {
  return NODE_TYPE_STYLES[t] ?? NODE_TYPE_STYLES.step;
}

function isDecisionType(t: string) {
  return t === 'decision_if_else' || t === 'decision_switch';
}

function decisionSummary(card: CardNode): string | null {
  if (card.node_type === 'decision_if_else') {
    const cond = card.decision_config?.condition || card.decision_config?.expression;
    return cond ? `Nếu: ${String(cond)}` : 'Chưa cấu hình điều kiện';
  }
  if (card.node_type === 'decision_switch') {
    const cases = card.decision_config?.cases;
    const n = Array.isArray(cases) ? cases.length : 0;
    return n > 0 ? `${n} nhánh case` : 'Chưa cấu hình case';
  }
  if (card.node_type === 'approval_gate') {
    const role = card.decision_config?.approver_role;
    return role ? `Phê duyệt bởi: ${String(role)}` : 'Chưa chỉ định người duyệt';
  }
  return null;
}

// Smart connector — vẽ nhánh out cho decision/approval node
function Connector({ from }: { from?: CardNode }) {
  // Default plain connector (step → next)
  if (!from || from.node_type === 'step' || !from.node_type) {
    return (
      <div className="flex flex-col items-center my-1.5">
        <div className="w-px h-6 bg-[var(--border-color)]" />
        <ArrowDown className="w-3 h-3 text-[var(--text-secondary)]" />
      </div>
    );
  }

  // if_else — 2 dashed branches stacked
  if (from.node_type === 'decision_if_else') {
    return (
      <div className="flex flex-col items-center my-1.5 gap-0.5">
        <div className="flex gap-3">
          <span className="inline-flex items-center text-[10px] font-medium text-emerald-700 bg-emerald-50 px-1.5 py-0.5 rounded border border-emerald-200">
            ✓ ĐÚNG
          </span>
          <span className="inline-flex items-center text-[10px] font-medium text-rose-700 bg-rose-50 px-1.5 py-0.5 rounded border border-rose-200">
            ✗ SAI
          </span>
        </div>
        <div className="w-px h-4 bg-amber-300 border-l-2 border-dashed border-amber-400" />
        <ArrowDown className="w-3 h-3 text-amber-500" />
      </div>
    );
  }

  // switch — show N case labels
  if (from.node_type === 'decision_switch') {
    const cases = Array.isArray(from.decision_config?.cases)
      ? (from.decision_config!.cases as any[]).slice(0, 4)
      : [];
    return (
      <div className="flex flex-col items-center my-1.5 gap-0.5">
        {cases.length > 0 ? (
          <div className="flex flex-wrap gap-1 justify-center max-w-[400px]">
            {cases.map((c, i) => (
              <span key={i}
                    className="inline-flex items-center text-[10px] font-medium text-violet-700 bg-violet-50 px-1.5 py-0.5 rounded border border-violet-200">
                ⇢ {String(c?.label || c?.value || `case ${i + 1}`)}
              </span>
            ))}
          </div>
        ) : (
          <span className="text-[10px] text-violet-500 italic">Switch — chưa có case</span>
        )}
        <div className="w-px h-4 bg-violet-300 border-l-2 border-dashed border-violet-400" />
        <ArrowDown className="w-3 h-3 text-violet-500" />
      </div>
    );
  }

  if (from.node_type === 'approval_gate') {
    return (
      <div className="flex flex-col items-center my-1.5 gap-0.5">
        <span className="inline-flex items-center text-[10px] font-medium text-emerald-700 bg-emerald-50 px-1.5 py-0.5 rounded border border-emerald-200">
          ✓ Sau khi duyệt
        </span>
        <div className="w-px h-4 bg-emerald-300 border-l-2 border-dashed border-emerald-400" />
        <ArrowDown className="w-3 h-3 text-emerald-500" />
      </div>
    );
  }

  // fallback
  return (
    <div className="flex flex-col items-center my-1.5">
      <div className="w-px h-6 bg-[var(--border-color)]" />
      <ArrowDown className="w-3 h-3 text-[var(--text-secondary)]" />
    </div>
  );
}

function CardBox({
  card, index, total, active, onClick, onDelete, onMoveUp, onMoveDown,
}: {
  card: CardNode; index: number; total: number; active: boolean;
  onClick: () => void; onDelete: () => void;
  onMoveUp: () => void; onMoveDown: () => void;
}) {
  const style = nodeStyle(card.node_type || 'step');
  const Icon = style.icon;
  const summary = decisionSummary(card);
  const isDecision = isDecisionType(card.node_type || '');

  return (
    <div
      onClick={onClick}
      className={cn(
        'group relative w-full max-w-[460px] rounded-md-custom border-2 cursor-pointer transition-all p-3.5',
        style.accent,
        active
          ? 'border-[var(--primary-gold)] bg-[var(--primary-gold)]/8 shadow-soft-md'
          : 'border-[var(--border-color)] bg-[var(--bg-app)] hover:border-[var(--primary-gold)]/40',
      )}
    >
      <div className="flex items-start gap-3">
        <div className={cn(
          'w-9 h-9 rounded-md-custom flex items-center justify-center shrink-0',
          style.iconBg, style.iconText,
          'text-sm font-bold',
        )}>
          {Icon ? <Icon className="w-4 h-4" strokeWidth={2.25} /> : (index + 1)}
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-1.5 flex-wrap">
            <p className="text-sm font-medium text-[var(--text-primary)] line-clamp-1">
              {card.title_vi || card.title}
            </p>
            <span className={cn(
              'inline-flex items-center text-[10px] font-medium px-1.5 py-0.5 rounded',
              style.badgeBg, style.badgeText,
            )}>
              {style.label}
            </span>
          </div>
          {card.note && <p className="text-[11px] text-[var(--text-secondary)] line-clamp-1 mt-0.5">{card.note}</p>}
          {summary && (
            <p className={cn(
              'text-[11px] mt-1 font-medium line-clamp-1',
              isDecision ? 'text-amber-700' : 'text-emerald-700',
              card.node_type === 'decision_switch' ? 'text-violet-700' : '',
            )}>
              {summary}
            </p>
          )}
          <div className="flex flex-wrap gap-1 mt-1.5">
            {card.hashtags.slice(0, 3).map((h) => (
              <span key={h} className="inline-flex items-center text-[10px] font-medium text-blue-700 bg-blue-50 px-1.5 py-0.5 rounded">
                #{h}
              </span>
            ))}
            {card.required_document_types.length > 0 && (
              <span className="inline-flex items-center text-[10px] text-amber-700 bg-amber-50 px-1.5 py-0.5 rounded">
                <FileText className="w-2.5 h-2.5 mr-0.5" />
                {card.required_document_types.length} tài liệu
              </span>
            )}
          </div>
        </div>
        <div className="opacity-0 group-hover:opacity-100 flex flex-col gap-1 transition-opacity">
          <button onClick={(e) => { e.stopPropagation(); onMoveUp(); }}  disabled={index === 0}
                  className="p-0.5 hover:bg-[var(--bg-card)] rounded disabled:opacity-30">
            <ChevronUp className="w-3 h-3" />
          </button>
          <button onClick={(e) => { e.stopPropagation(); onMoveDown(); }} disabled={index === total - 1}
                  className="p-0.5 hover:bg-[var(--bg-card)] rounded disabled:opacity-30">
            <ChevronDown className="w-3 h-3" />
          </button>
          <button onClick={(e) => { e.stopPropagation(); onDelete(); }}
                  className="p-0.5 hover:bg-rose-50 rounded text-[var(--text-secondary)] hover:text-rose-600">
            <Trash2 className="w-3 h-3" />
          </button>
        </div>
      </div>
    </div>
  );
}

// ─── CardEditor ──────────────────────────────────────────────────

function CardEditor({
  card, onUpdate,
}: { card: CardNode | null; onUpdate: (id: string, patch: Partial<CardNode>) => void }) {
  if (!card) {
    return (
      <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm">
        <div className="flex flex-col items-center justify-center py-12 text-center">
          <Edit3 className="w-10 h-10 text-[var(--text-secondary)]/30 mb-2" />
          <p className="text-sm text-[var(--text-secondary)]">Chọn 1 bước để chỉnh nội dung.</p>
        </div>
      </div>
    );
  }

  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm space-y-4 max-h-[760px] overflow-y-auto">
      <div className="flex items-center gap-2 pb-3 border-b border-[var(--border-color)]/60">
        <Edit3 className="w-4 h-4 text-[var(--primary-gold-dark)]" />
        <h3 className="font-serif text-sm text-[var(--text-primary)]">Chỉnh bước</h3>
      </div>

      <Input
        label="Tên bước (English / internal)"
        value={card.title}
        onChange={(e) => onUpdate(card.node_id, { title: e.target.value })}
      />
      <Input
        label="Tên bước (Tiếng Việt)"
        value={card.title_vi ?? ''}
        onChange={(e) => onUpdate(card.node_id, { title_vi: e.target.value })}
      />

      <div className="space-y-1.5">
        <label className="text-sm font-medium text-[var(--text-primary)]">Loại bước</label>
        <select
          value={card.node_type}
          onChange={(e) => onUpdate(card.node_id, { node_type: e.target.value as any })}
          className="w-full h-9 px-3 bg-white border border-[var(--border-color)] rounded-md-custom text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
        >
          <option value="step">Step — bước thường (mặc định)</option>
          <option value="decision_if_else">If/Else — rẽ nhánh đúng/sai</option>
          <option value="decision_switch">Switch — rẽ nhiều case</option>
          <option value="approval_gate">Approval gate — chờ duyệt</option>
        </select>
        <p className="text-[10px] text-[var(--text-secondary)]">
          Phase 2: runtime sẽ evaluate condition + chuyển workflow theo nhánh.
          Hiện tại lưu metadata để hiển thị + audit.
        </p>
      </div>

      {card.node_type === 'decision_if_else' && (
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-[var(--text-primary)]">Điều kiện (if/else)</label>
          <input
            type="text"
            value={card.decision_config?.condition ?? ''}
            onChange={(e) => onUpdate(card.node_id, {
              decision_config: { ...(card.decision_config ?? {}), condition: e.target.value },
            })}
            placeholder="VD: revenue_change_pct < -10"
            className="w-full h-9 px-3 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs font-mono focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
          />
          <p className="text-[10px] text-[var(--text-secondary)]">
            Biểu thức JS — biến lấy từ output bước trước. Phase 2 evaluate; Phase 1 chỉ lưu.
          </p>
        </div>
      )}

      {card.node_type === 'decision_switch' && (
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-[var(--text-primary)]">Switch field</label>
          <input
            type="text"
            value={card.decision_config?.switch_field ?? ''}
            onChange={(e) => onUpdate(card.node_id, {
              decision_config: { ...(card.decision_config ?? {}), switch_field: e.target.value },
            })}
            placeholder="VD: customer_segment"
            className="w-full h-9 px-3 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs font-mono focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
          />
          <p className="text-[10px] text-[var(--text-secondary)]">
            Tên field → mỗi giá trị rẽ sang 1 nhánh. Phase 2 wire cases[].
          </p>
        </div>
      )}

      {card.node_type === 'approval_gate' && (
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-[var(--text-primary)]">Role duyệt</label>
          <select
            value={card.decision_config?.approver_role ?? 'MANAGER'}
            onChange={(e) => onUpdate(card.node_id, {
              decision_config: { ...(card.decision_config ?? {}), approver_role: e.target.value },
            })}
            className="w-full h-9 px-3 bg-white border border-[var(--border-color)] rounded-md-custom text-sm focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
          >
            <option value="MANAGER">MANAGER</option>
            <option value="ANALYST">ANALYST</option>
            <option value="OPERATOR">OPERATOR</option>
          </select>
        </div>
      )}

      <div className="space-y-1.5">
        <label className="text-sm font-medium text-[var(--text-primary)]">Ghi chú</label>
        <textarea
          value={card.note ?? ''}
          onChange={(e) => onUpdate(card.node_id, { note: e.target.value })}
          rows={3}
          placeholder="Mô tả công việc, người chịu trách nhiệm, lưu ý đặc biệt…"
          className="w-full px-3 py-2 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs text-[var(--text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
        />
      </div>

      <HashtagsEditor
        hashtags={card.hashtags}
        onChange={(v) => onUpdate(card.node_id, { hashtags: v })}
      />

      <DocsEditor
        docs={card.required_document_types}
        onChange={(v) => onUpdate(card.node_id, { required_document_types: v })}
      />
    </div>
  );
}

function HashtagsEditor({ hashtags, onChange }: { hashtags: string[]; onChange: (v: string[]) => void }) {
  const [draft, setDraft] = useState('');
  function addTag() {
    const t = draft.trim().replace(/^#/, '');
    if (!t) return;
    if (!hashtags.includes(t)) onChange([...hashtags, t]);
    setDraft('');
  }
  return (
    <div className="space-y-1.5">
      <label className="text-sm font-medium text-[var(--text-primary)]">
        <Hash className="w-3.5 h-3.5 inline mr-1" /> Hashtag
      </label>
      <div className="flex flex-wrap gap-1 mb-1.5">
        {hashtags.map((h) => (
          <span key={h} className="inline-flex items-center gap-1 text-[11px] font-medium text-blue-700 bg-blue-50 px-2 py-0.5 rounded">
            #{h}
            <button onClick={() => onChange(hashtags.filter((x) => x !== h))} className="text-blue-700 hover:text-blue-900">
              <X className="w-2.5 h-2.5" />
            </button>
          </span>
        ))}
      </div>
      <div className="flex gap-2">
        <input
          type="text"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); addTag(); } }}
          placeholder="prospect_data, q1_campaign…"
          className="flex-1 px-3 py-1.5 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
        />
        <button onClick={addTag} className="px-3 py-1.5 text-xs font-medium text-[var(--primary-gold-dark)] hover:bg-[var(--primary-gold)]/10 rounded-md-custom">
          + Thêm
        </button>
      </div>
    </div>
  );
}

function DocsEditor({
  docs, onChange,
}: { docs: RequiredDoc[]; onChange: (v: RequiredDoc[]) => void }) {
  function update(i: number, patch: Partial<RequiredDoc>) {
    onChange(docs.map((d, idx) => idx === i ? { ...d, ...patch } : d));
  }
  function add() {
    onChange([...docs, { kind: 'csv', name: 'Tài liệu mới', required: false }]);
  }
  return (
    <div className="space-y-1.5">
      <label className="text-sm font-medium text-[var(--text-primary)]">
        <FilePlus className="w-3.5 h-3.5 inline mr-1" /> Tài liệu cần nộp
      </label>
      {docs.length === 0 && (
        <p className="text-[11px] text-[var(--text-secondary)] italic">Chưa có tài liệu yêu cầu.</p>
      )}
      {docs.map((d, i) => (
        <div key={i} className="flex items-center gap-2">
          <select
            value={d.kind}
            onChange={(e) => update(i, { kind: e.target.value })}
            className="h-8 px-2 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs focus:outline-none"
          >
            <option value="csv">CSV</option>
            <option value="xlsx">Excel</option>
            <option value="docx">Word</option>
            <option value="pdf">PDF</option>
            <option value="image">Hình</option>
            <option value="json">JSON</option>
            <option value="other">Khác</option>
          </select>
          <input
            type="text"
            value={d.name}
            onChange={(e) => update(i, { name: e.target.value })}
            placeholder="Tên tài liệu"
            className="flex-1 h-8 px-2 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-xs focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
          />
          <label className="flex items-center gap-1 text-[11px] text-[var(--text-secondary)] cursor-pointer">
            <input
              type="checkbox"
              checked={d.required}
              onChange={(e) => update(i, { required: e.target.checked })}
              className="w-3.5 h-3.5 accent-[var(--primary-gold)]"
            />
            bắt buộc
          </label>
          <button onClick={() => onChange(docs.filter((_, idx) => idx !== i))}
                  className="p-1 text-[var(--text-secondary)] hover:text-rose-600">
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      ))}
      <button onClick={add} className="text-xs font-medium text-[var(--primary-gold-dark)] hover:underline">
        + Thêm tài liệu
      </button>
    </div>
  );
}

// ─── TreeView ────────────────────────────────────────────────────

interface CrossLink {
  link_id:                 string;
  source_workflow_id:      string;
  target_workflow_id:      string;
  link_type:               'triggers' | 'depends_on' | 'notifies' | 'data_handoff';
  condition:               string | null;
  label:                   string | null;
  is_active:               boolean;
  source_workflow_name:    string | null;
  source_workflow_name_vi: string | null;
  source_enterprise_name:  string | null;
  source_node_title:       string | null;
  source_node_title_vi:    string | null;
  source_department_name:  string | null;
  source_dept_type:        string | null;
  target_workflow_name:    string | null;
  target_workflow_name_vi: string | null;
  target_enterprise_name:  string | null;
  target_node_title:       string | null;
  target_node_title_vi:    string | null;
  target_department_name:  string | null;
  target_dept_type:        string | null;
  crosses_enterprise:      boolean;
  crosses_department:      boolean;
  crosses_branch:          boolean;
  crosses_division:        boolean;
  crosses_corporate_group: boolean;
}

function TreeView({ workflowId, cards }: { workflowId: string; cards: CardNode[] }) {
  const [crossLinks, setCrossLinks] = React.useState<CrossLink[]>([]);
  const [linksLoading, setLinksLoading] = React.useState(true);

  React.useEffect(() => {
    let cancelled = false;
    setLinksLoading(true);
    (async () => {
      try {
        const links = await api<CrossLink[]>(`/api/v1/workflow-cross-links?workflow_id=${workflowId}`);
        if (!cancelled) setCrossLinks(links ?? []);
      } catch {
        // Best-effort — cross-links section just renders empty on failure.
      } finally {
        if (!cancelled) setLinksLoading(false);
      }
    })();
    return () => { cancelled = true; };
  }, [workflowId]);

  return (
    <div className="space-y-4">
      <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm">
        <div className="flex items-center justify-between mb-4 pb-3 border-b border-[var(--border-color)]/60">
          <div>
            <h3 className="font-serif text-base text-[var(--text-primary)]">Cây tài liệu</h3>
            <p className="text-[11px] text-[var(--text-secondary)] mt-0.5">
              Workflow → Bước → Tài liệu đã upload. Click "Tải lên" để gắn file qua API.
            </p>
          </div>
          <Badge variant="default">{cards.reduce((s, c) => s + (c.attached_documents?.length ?? 0), 0)} file</Badge>
        </div>

        {cards.length === 0 ? (
          <p className="text-sm text-[var(--text-secondary)] py-8 text-center">Workflow chưa có bước nào.</p>
        ) : (
          <div className="space-y-3">
            {cards.map((c, i) => (
              <TreeStep key={c.node_id} index={i} card={c} workflowId={workflowId} />
            ))}
          </div>
        )}
      </div>

      <CrossLinksSection
        workflowId={workflowId}
        links={crossLinks}
        loading={linksLoading}
      />
    </div>
  );
}

function CrossLinksSection({
  workflowId, links, loading,
}: { workflowId: string; links: CrossLink[]; loading: boolean }) {
  const incoming = links.filter((l) => l.target_workflow_id === workflowId);
  const outgoing = links.filter((l) => l.source_workflow_id === workflowId);

  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm">
      <div className="flex items-center justify-between mb-4 pb-3 border-b border-[var(--border-color)]/60">
        <div>
          <h3 className="font-serif text-base text-[var(--text-primary)]">
            <Network className="w-4 h-4 inline mr-1.5 text-[var(--primary-gold-dark)]" />
            Workflow liên quan
          </h3>
          <p className="text-[11px] text-[var(--text-secondary)] mt-0.5">
            Liên kết workflow giữa phòng ban / công ty / mảng / tập đoàn — Phase 2 sẽ tự trigger qua Temporal.
          </p>
        </div>
        <Badge variant="default">{links.length} liên kết</Badge>
      </div>

      {loading ? (
        <div className="flex items-center justify-center py-4 text-[var(--text-secondary)] text-sm">
          <Loader2 className="w-4 h-4 animate-spin mr-2" /> Đang tải liên kết…
        </div>
      ) : links.length === 0 ? (
        <p className="text-[11px] italic text-[var(--text-secondary)] py-2">
          Workflow này chưa có liên kết. Tạo cross-link qua{' '}
          <code className="font-mono text-[10px] bg-[var(--bg-app)] px-1 py-0.5 rounded">
            POST /api/v1/workflow-cross-links
          </code>.
        </p>
      ) : (
        <div className="space-y-4">
          {incoming.length > 0 && (
            <CrossLinkList title="Workflow trigger workflow này (→)" direction="incoming" links={incoming} />
          )}
          {outgoing.length > 0 && (
            <CrossLinkList title="Workflow này trigger sang (←)" direction="outgoing" links={outgoing} />
          )}
        </div>
      )}
    </div>
  );
}

function CrossLinkList({
  title, direction, links,
}: { title: string; direction: 'incoming' | 'outgoing'; links: CrossLink[] }) {
  return (
    <div>
      <h4 className="text-[11px] uppercase tracking-wider text-[var(--text-secondary)] font-medium mb-2">
        {title}
      </h4>
      <div className="space-y-1.5">
        {links.map((l) => <CrossLinkRow key={l.link_id} link={l} direction={direction} />)}
      </div>
    </div>
  );
}

function CrossLinkRow({ link: l, direction }: { link: CrossLink; direction: 'incoming' | 'outgoing' }) {
  const otherWorkflow = direction === 'outgoing' ? l.target_workflow_id : l.source_workflow_id;
  const otherName = direction === 'outgoing'
    ? (l.target_workflow_name_vi || l.target_workflow_name || 'workflow')
    : (l.source_workflow_name_vi || l.source_workflow_name || 'workflow');
  const otherEnterprise = direction === 'outgoing' ? l.target_enterprise_name : l.source_enterprise_name;
  const otherDept = direction === 'outgoing' ? l.target_department_name : l.source_department_name;

  const linkTypeLabel: Record<CrossLink['link_type'], { vi: string; color: string }> = {
    triggers:      { vi: 'Trigger',     color: 'text-emerald-700 bg-emerald-50' },
    depends_on:    { vi: 'Phụ thuộc',   color: 'text-amber-700 bg-amber-50' },
    notifies:      { vi: 'Thông báo',   color: 'text-blue-700 bg-blue-50' },
    data_handoff:  { vi: 'Bàn giao DL', color: 'text-purple-700 bg-purple-50' },
  };
  const lt = linkTypeLabel[l.link_type];

  return (
    <div className="flex items-center gap-2 px-3 py-2 rounded-md-custom border border-[var(--border-color)] hover:bg-[var(--bg-app)]/50 text-sm">
      <span className={cn('text-[10px] font-medium px-1.5 py-0.5 rounded shrink-0', lt.color)}>
        {lt.vi}
      </span>
      <ArrowRight className="w-3 h-3 text-[var(--text-secondary)] shrink-0" />
      <div className="flex-1 min-w-0">
        <a
          href={`/p2/workflows/${otherWorkflow}`}
          className="text-sm font-medium text-[var(--text-primary)] hover:text-[var(--primary-gold-dark)] truncate block"
        >
          {otherName}
        </a>
        <p className="text-[10px] text-[var(--text-secondary)] truncate">
          {otherEnterprise || '—'}
          {otherDept ? ` · ${otherDept}` : ''}
        </p>
      </div>
      <CrossDimensionBadges link={l} />
    </div>
  );
}

function CrossDimensionBadges({ link: l }: { link: CrossLink }) {
  const flags: Array<{ on: boolean; label: string; color: string }> = [
    { on: l.crosses_department,      label: 'khác phòng',  color: 'text-blue-700 bg-blue-50' },
    { on: l.crosses_enterprise,      label: 'khác cty',    color: 'text-amber-700 bg-amber-50' },
    { on: l.crosses_branch,          label: 'khác CN',     color: 'text-teal-700 bg-teal-50' },
    { on: l.crosses_division,        label: 'khác mảng',   color: 'text-purple-700 bg-purple-50' },
    { on: l.crosses_corporate_group, label: 'khác T.đoàn', color: 'text-rose-700 bg-rose-50' },
  ];
  const visible = flags.filter((f) => f.on);
  if (visible.length === 0) {
    return <span className="text-[10px] text-[var(--text-secondary)] shrink-0">cùng phòng</span>;
  }
  return (
    <div className="flex items-center gap-1 shrink-0">
      {visible.map((f) => (
        <span key={f.label} className={cn('text-[10px] px-1 py-0.5 rounded', f.color)}>
          {f.label}
        </span>
      ))}
    </div>
  );
}

function TreeStep({ index, card, workflowId }: { index: number; card: CardNode; workflowId: string }) {
  const docs = card.attached_documents ?? [];
  return (
    <div className="border border-[var(--border-color)] rounded-md-custom overflow-hidden">
      <div className="flex items-center justify-between gap-3 px-3 py-2 bg-[var(--bg-app)] border-b border-[var(--border-color)]/60">
        <div className="flex items-center gap-2 min-w-0">
          <div className="w-6 h-6 rounded-md-custom bg-[var(--primary-gold)]/15 flex items-center justify-center text-xs font-bold text-[var(--primary-gold-dark)]">
            {index + 1}
          </div>
          <span className="text-sm font-medium text-[var(--text-primary)] truncate">
            {card.title_vi || card.title}
          </span>
          {card.hashtags.slice(0, 2).map((h) => (
            <span key={h} className="text-[10px] font-medium text-blue-700 bg-blue-50 px-1.5 py-0.5 rounded">
              #{h}
            </span>
          ))}
        </div>
        <div className="flex items-center gap-2">
          <span className="text-[11px] text-[var(--text-secondary)]">{docs.length} file</span>
          <UploadButton workflowId={workflowId} nodeId={card.node_id} />
        </div>
      </div>
      <div className="p-3 space-y-1.5">
        {docs.length === 0 ? (
          <p className="text-[11px] text-[var(--text-secondary)] italic">Chưa có file nào.</p>
        ) : (
          docs.map((d) => (
            <div key={d.attachment_id} className="flex items-center justify-between gap-2 text-xs px-2 py-1.5 hover:bg-[var(--bg-app)] rounded">
              <div className="flex items-center gap-2 min-w-0">
                <FileText className="w-3.5 h-3.5 text-[var(--text-secondary)] shrink-0" />
                <span className="text-[var(--text-primary)] truncate" title={d.filename}>{d.filename}</span>
                {d.document_kind && (
                  <span className="text-[10px] text-[var(--text-secondary)] uppercase">.{d.document_kind}</span>
                )}
              </div>
              <div className="flex items-center gap-3 text-[10px] text-[var(--text-secondary)] shrink-0">
                <span>{d.row_count} dòng</span>
                {d.uploaded_at && <span>{new Date(d.uploaded_at).toLocaleDateString('vi-VN')}</span>}
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}

function UploadButton({ workflowId, nodeId }: { workflowId: string; nodeId: string }) {
  // Build Week: simple link to the pipeline wizard pre-populated with the
  // workflow_step_id. The Pipeline Wizard (already wired Tuần 8 Step 4.1)
  // will pick up the header and pass it through ingest_file.
  // We use a query param so the pipeline-wizard FE can read it.
  const href = `/p2/pipelines/new?workflow_id=${workflowId}&workflow_step_id=${nodeId}`;
  return (
    <a href={href}>
      <Button size="sm" variant="secondary">
        <Upload className="w-3 h-3 mr-1" /> Tải lên
      </Button>
    </a>
  );
}

// ─── Reports tab — Phase 2 (mig 058 stats endpoint) ─────────────────

interface WorkflowStats {
  workflow_id:     string;
  workflow_name:   string;
  department_id:   string;
  node_count:      number;
  edge_count:      number;
  folder_count:    number;
  total_files:     number;
  files_per_step:  Record<string, number>;
  files_per_kind:  Record<string, number>;
  cross_links:     { incoming: number; outgoing: number };
  recent_kpis:     Array<{
    kpi_code: string; raw_value: number | null; classification: string | null;
    period_kind: string | null; period_end: string | null; computed_at: string | null;
  }>;
}

function ReportsTab({ workflowId }: { workflowId: string }) {
  const [stats, setStats] = React.useState<WorkflowStats | null>(null);
  const [loading, setLoading] = React.useState(true);
  const [problem, setProblem] = React.useState<ProblemDetails | null>(null);

  React.useEffect(() => {
    let cancelled = false;
    setLoading(true);
    (async () => {
      try {
        const s = await api<WorkflowStats>(`/api/v1/workflows/${workflowId}/stats`);
        if (!cancelled) setStats(s);
      } catch (e: any) {
        if (!cancelled) setProblem(e);
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => { cancelled = true; };
  }, [workflowId]);

  if (loading) {
    return <SkeletonReportsTab />;
  }
  if (problem || !stats) {
    return (
      <ErrorBanner
        problem={problem || { title: formatProblem({ status: 404 }) }}
      />
    );
  }

  return (
    <div className="space-y-4">
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        <StatBox label="Tổng bước"   value={stats.node_count}    icon={Layers}     tone="text-[var(--primary-gold-dark)]" />
        <StatBox label="Mũi tên nối" value={stats.edge_count}    icon={GitBranch}  tone="text-blue-700" />
        <StatBox label="Folder"      value={stats.folder_count}  icon={FilePlus}   tone="text-purple-700" />
        <StatBox label="Tổng file"   value={stats.total_files}   icon={FileText}   tone="text-emerald-700" />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
        <KvCard
          title="File theo loại tài liệu"
          icon={FileText}
          rows={Object.entries(stats.files_per_kind).map(([kind, count]) => ({
            label: `.${kind}`,
            value: `${count} file`,
          }))}
          emptyText="Chưa có file nào upload qua workflow này."
        />
        <KvCard
          title="Liên kết với workflow khác"
          icon={Network}
          rows={[
            { label: 'Trigger sang (outgoing)', value: `${stats.cross_links.outgoing}` },
            { label: 'Được trigger (incoming)', value: `${stats.cross_links.incoming}` },
          ]}
        />
      </div>

      <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-5 shadow-soft-sm">
        <h3 className="font-serif text-base text-[var(--text-primary)] mb-3">
          KPI gần nhất (theo phòng ban)
        </h3>
        {stats.recent_kpis.length === 0 ? (
          <p className="text-xs italic text-[var(--text-secondary)]">
            Chưa có lần compute KPI cho phòng ban này. Chạy <code className="text-[10px] font-mono bg-[var(--bg-app)] px-1 rounded">reasoning/kpi_engine/</code> rồi
            reload trang.
          </p>
        ) : (
          <div className="space-y-1.5">
            {stats.recent_kpis.slice(0, 10).map((k, i) => (
              <div key={i} className="flex items-center justify-between gap-2 px-2 py-1.5 rounded hover:bg-[var(--bg-app)]/50">
                <span className="text-sm font-medium text-[var(--text-primary)]">{k.kpi_code}</span>
                <div className="flex items-center gap-2 text-xs text-[var(--text-secondary)]">
                  <span className="font-mono">{k.raw_value !== null ? k.raw_value.toFixed(2) : 'N/A'}</span>
                  {k.classification && (
                    <span className={cn(
                      'px-1.5 py-0.5 rounded text-[10px]',
                      k.classification === 'good'     && 'bg-emerald-50 text-emerald-700',
                      k.classification === 'warning'  && 'bg-amber-50 text-amber-700',
                      k.classification === 'critical' && 'bg-rose-50 text-rose-700',
                    )}>
                      {k.classification}
                    </span>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

function StatBox({
  label, value, icon: Icon, tone,
}: { label: string; value: number; icon: any; tone: string }) {
  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-4 shadow-soft-sm">
      <div className="flex items-center justify-between mb-2">
        <span className="text-[10px] uppercase tracking-wider font-medium text-[var(--text-secondary)]">
          {label}
        </span>
        <Icon className={cn('w-4 h-4', tone)} />
      </div>
      <p className="font-serif text-2xl text-[var(--text-primary)]">{value}</p>
    </div>
  );
}

function KvCard({
  title, icon: Icon, rows, emptyText,
}: {
  title: string; icon: any;
  rows: Array<{ label: string; value: string }>;
  emptyText?: string;
}) {
  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom p-4 shadow-soft-sm">
      <h4 className="text-xs font-medium uppercase tracking-wider text-[var(--text-secondary)] mb-2">
        <Icon className="w-3.5 h-3.5 inline mr-1.5" /> {title}
      </h4>
      {rows.length === 0 ? (
        <p className="text-[11px] italic text-[var(--text-secondary)]">{emptyText || 'Chưa có dữ liệu.'}</p>
      ) : (
        <div className="space-y-1">
          {rows.map((r, i) => (
            <div key={i} className="flex items-center justify-between text-sm">
              <span className="text-[var(--text-secondary)]">{r.label}</span>
              <span className="font-medium text-[var(--text-primary)]">{r.value}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
