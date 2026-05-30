'use client';

// Linear card-chain workflow builder (anh's "Linear Flow với Mũi Tên" spec,
// 2026-05-30). Default builder for SMEs: every step is a card, every step is
// joined by a labelled arrow (incl. if/else branches), config edited IN-PLACE.
// Reads the same workflow_nodes/edges and persists via the page's existing
// handlers — no new API. bpmn-js stays on the separate "BPMN" tab.
//
// Render is a SINGLE synchronous pass: flow() recurses INLINE (no deferred
// child component) so the visited-set is deterministic and branch columns
// always render.

import { useEffect, useMemo, useRef, useState } from 'react';
import {
  KAORI_ACTIONS, KAORI_ACTION_BY_KEY, ACTION_GROUP_LABEL,
} from '@/lib/bpmn/bpmn-elements';

interface Card {
  node_id: string;
  title: string;
  title_vi?: string | null;
  node_type: string;
  node_type_catalog_key?: string | null;
  category?: string;
  decision_config?: Record<string, any>;
  sequence_order?: number;
}
interface Edge {
  edge_id: string;
  source_node_id: string;
  target_node_id: string;
  condition?: string | null;
  label?: string | null;
  port_type?: string;
}
type SetEdgeFn = (args: {
  sourceId: string; oldTarget?: string | null; newTarget: string | null;
  condition?: string | null; label?: string | null;
}) => void;

const ICON: Record<string, string> = {
  step: '📋', decision_if_else: '🔀', decision_switch: '🔀', approval_gate: '👆',
  notification: '📧', wait_event: '⏳', sla_timer: '⏰',
  parallel_split: '🔱', parallel_join: '⊕', subworkflow: '📦',
};
const TYPE_LABEL: Record<string, string> = {
  step: 'Bước nghiệp vụ', decision_if_else: 'Điểm kiểm tra điều kiện',
  decision_switch: 'Điểm rẽ nhiều trường hợp', approval_gate: 'Phê duyệt',
  notification: 'Thông báo', wait_event: 'Chờ sự kiện', sla_timer: 'Hạn xử lý',
  parallel_split: 'Chạy song song', parallel_join: 'Hợp nhánh', subworkflow: 'Quy trình con',
};
const DECISIONS = new Set(['decision_if_else', 'decision_switch', 'parallel_split']);
const ACTION_OPTS = KAORI_ACTIONS.filter((a) => !a.trigger && a.group !== 'control');
const ACTION_GROUPS = ACTION_OPTS.reduce<Record<string, typeof ACTION_OPTS>>((acc, a) => {
  (acc[a.group] = acc[a.group] || []).push(a); return acc;
}, {});

const isMain = (e: Edge) => (e.port_type ?? 'main') === 'main';
const arrowColor = (label?: string | null) => {
  const t = (label || '').toLowerCase();
  if (/khô|khong|\bno\b|else|từ chối|tu choi|reject|fail|0/.test(t)) return 'reject';
  if (/bổ sung|bo sung|ngoại lệ|ngoai le|chờ|cho|retry|lại|lai/.test(t)) return 'excep';
  return 'main';
};
const COLORS: Record<string, string> = { main: '#2f7dd1', excep: '#c8861a', reject: '#c0392b' };
const nodeDomId = (id: string) => 'wfnode-' + id;

// Tree-style fork connector (org-chart CSS): stem from the parent card down to a
// horizontal bus that spans the children's centres (auto-adapts to differing
// child widths), then a coloured vertical drop into each branch.
const CONNECTOR_CSS = `
.lbw-fork{display:flex;flex-direction:column;align-items:center}
.lbw-stem{width:2px;height:14px}
.lbw-children{display:flex;justify-content:center;align-items:flex-start}
.lbw-child{position:relative;display:flex;flex-direction:column;align-items:center;padding:0 14px}
.lbw-child::before{content:"";position:absolute;top:0;left:0;right:0;height:2px;background:#cbd5e1}
.lbw-child:first-child::before{left:50%}
.lbw-child:last-child::before{right:50%}
.lbw-child:only-child::before{display:none}
.lbw-drop{width:2px;height:16px}
`;

export default function LinearBuilderView({
  cards, edges, onAddCard, onUpdate, onDelete, onSetEdge, deptName,
}: {
  cards: Card[];
  edges: Edge[];
  onAddCard: () => void;
  onUpdate: (id: string, patch: Record<string, any>) => void;
  onDelete: (id: string) => void;
  onSetEdge: SetEdgeFn;
  deptName?: string | null;
}) {
  const [openId, setOpenId] = useState<string | null>(null);
  const [zoom, setZoom] = useState(100);
  const [savedAt, setSavedAt] = useState(0);
  const flash = () => setSavedAt(Date.now());

  const upd = (id: string, patch: Record<string, any>) => { onUpdate(id, patch); flash(); };
  const setEdge: SetEdgeFn = (a) => { onSetEdge(a); flash(); };
  const toggleOpen = (id: string) => {
    const willOpen = openId !== id;
    setOpenId(willOpen ? id : null);
    if (willOpen && typeof document !== 'undefined')
      setTimeout(() => document.getElementById(nodeDomId(id))
        ?.scrollIntoView({ behavior: 'smooth', block: 'center' }), 60);
  };

  const byId = useMemo(() => new Map(cards.map((c) => [c.node_id, c])), [cards]);
  const mainOut = useMemo(() => {
    const m = new Map<string, Edge[]>();
    for (const e of edges) {
      if (!isMain(e)) continue;
      (m.get(e.source_node_id) ?? m.set(e.source_node_id, []).get(e.source_node_id)!).push(e);
    }
    return m;
  }, [edges]);
  const incoming = useMemo(
    () => new Set(edges.filter(isMain).map((e) => e.target_node_id)),
    [edges],
  );
  const roots = useMemo(() => {
    const r = cards.filter((c) => !incoming.has(c.node_id));
    const list = r.length ? r : cards.slice(0, 1);
    return [...list].sort((a, b) => (a.sequence_order ?? 0) - (b.sequence_order ?? 0));
  }, [cards, incoming]);

  // Sequential step numbers in the SAME DFS order the flow renders (top→down,
  // branch by branch) so the numbers read naturally on the diagram.
  const stepNo = useMemo(() => {
    const m = new Map<string, number>();
    const seen = new Set<string>();
    let n = 0;
    const walk = (id: string) => {
      if (seen.has(id) || !byId.has(id)) return;
      seen.add(id); m.set(id, ++n);
      for (const e of (mainOut.get(id) ?? [])) walk(e.target_node_id);
    };
    roots.forEach((r) => walk(r.node_id));
    cards.forEach((c) => { if (!m.has(c.node_id)) m.set(c.node_id, ++n); });
    return m;
  }, [mainOut, roots, cards, byId]);

  const status = (c: Card) => {
    const outs = mainOut.get(c.node_id) ?? [];
    if (c.node_type === 'decision_if_else' && outs.length < 2) return warn('Cần 2 nhánh');
    if (c.node_type === 'decision_switch' && outs.length < 2) return warn('Cần nhánh + mặc định');
    if (c.node_type === 'parallel_split' && outs.length < 2) return warn('Cần ≥2 nhánh');
    if (!DECISIONS.has(c.node_type) && c.node_type !== 'parallel_join' && !c.node_type_catalog_key)
      return warn('Chưa gán hành động');
    return { kind: 'ok', text: '✓ Sẵn sàng' };
  };
  function warn(t: string) { return { kind: 'warn', text: '⚠ ' + t }; }

  // ── single-pass synchronous recursive render ──
  function renderFlow() {
    const rendered = new Set<string>();

    function flow(id: string, color: string, key: string): React.ReactNode {
      // The INCOMING connector to this node is drawn by the caller (straight
      // arrow or fork drop). flow() only draws the card + its OUTGOING links.
      const c = byId.get(id);
      if (!c) return null;
      if (rendered.has(id)) {
        return (
          <div key={key} className="text-[11px] text-[var(--text-secondary)] rounded-full border border-dashed border-[var(--border-color)] px-3 py-1 bg-white">
            ⊕ Gộp về “{c.title_vi || c.title}”
          </div>
        );
      }
      rendered.add(id);
      const outs = mainOut.get(id) ?? [];

      let outgoing: React.ReactNode;
      if (outs.length === 0) {
        outgoing = (
          <>
            <Arrow color={color} />
            <Terminal kind={color === 'reject' ? 'reject' : 'end'} text="■ Kết thúc" />
          </>
        );
      } else if (outs.length === 1) {
        outgoing = (
          <>
            <Arrow color={color} onAdd={onAddCard} />
            {flow(outs[0].target_node_id, color, key + '>' + outs[0].edge_id)}
          </>
        );
      } else {
        // FORK — a real tree connector: stem → horizontal bus → per-branch
        // coloured drop + label + arrow into each child card.
        outgoing = (
          <div className="lbw-fork">
            <div className="lbw-stem" style={{ background: COLORS[color] }} />
            <div className="lbw-children">
              {outs.map((e) => {
                const bc = arrowColor(e.label || e.condition);
                const col = COLORS[bc];
                return (
                  <div key={e.edge_id} className="lbw-child">
                    <div className="lbw-drop" style={{ background: col, ['--bc' as any]: col }} />
                    <span className="text-[11px] font-semibold px-2.5 py-0.5 rounded-full border my-1"
                      style={{ color: col, borderColor: col + '55', background: col + '12' }}>
                      {bc === 'reject' ? '❌' : bc === 'excep' ? '⚠' : '✅'} {e.label || e.condition || 'Nhánh'}
                    </span>
                    <Arrow color={bc} />
                    {flow(e.target_node_id, bc, key + '|' + e.edge_id)}
                  </div>
                );
              })}
            </div>
          </div>
        );
      }

      return (
        <div key={key} className="flex flex-col items-center">
          {renderCard(c)}
          {outgoing}
        </div>
      );
    }

    // Leading arrow connects ▶ BẮT ĐẦU → first card of each root chain.
    return roots.map((r, i) => (
      <div key={'r' + i} className="flex flex-col items-center">
        <Arrow color="main" />
        {flow(r.node_id, 'main', 'root' + i)}
      </div>
    ));
  }

  function renderCard(c: Card) {
    const st = status(c);
    const open = openId === c.node_id;
    const isDecision = DECISIONS.has(c.node_type);
    const actionVi = c.node_type_catalog_key
      ? (KAORI_ACTION_BY_KEY[c.node_type_catalog_key]?.vi ?? c.node_type_catalog_key) : null;
    const outs = mainOut.get(c.node_id) ?? [];
    return (
      <div id={nodeDomId(c.node_id)}
        className={'w-[280px] bg-white border rounded-xl shadow-sm overflow-hidden transition scroll-mt-24 '
          + (open ? 'border-[var(--primary-gold)] ring-1 ring-[var(--primary-gold)]/30'
                  : 'border-[var(--border-color)] hover:border-[var(--primary-gold)]')}>
        {/* header — the click target to expand */}
        <button type="button" onClick={() => toggleOpen(c.node_id)}
          className="w-full flex items-center gap-2 px-3 pt-2.5 pb-2 text-left hover:bg-black/[0.025] transition">
          <span className="w-5 h-5 rounded-full bg-[var(--primary-gold)] text-white text-[11px] font-bold grid place-items-center shrink-0">
            {stepNo.get(c.node_id) ?? '•'}
          </span>
          <span className="w-7 h-7 rounded-lg grid place-items-center text-base bg-[var(--bg-app)] shrink-0">
            {ICON[c.node_type] ?? '📋'}
          </span>
          <span className="flex-1 font-bold text-[13.5px] leading-tight">{c.title_vi || c.title}</span>
          <span className="text-[var(--text-secondary)] text-xs shrink-0">{open ? '▾' : '▸'}</span>
        </button>
        <div className="px-3 pb-1.5 text-[11.5px] text-[var(--text-secondary)] leading-relaxed">
          Loại: <b className="text-[var(--text-primary)]">{TYPE_LABEL[c.node_type] ?? c.node_type}</b>
          {deptName ? <> · Người: <b className="text-[var(--text-primary)]">{deptName}</b></> : null}
          <br />
          {!isDecision && (
            <>Hành động Kaori: {actionVi
              ? <b className="text-[var(--text-primary)]">{actionVi}</b>
              : <b className="text-amber-700">⚠ chưa gán</b>}</>
          )}
        </div>
        <div className="flex items-center justify-between px-3 py-1.5 border-t border-[#f1eee7] bg-[#fcfbf8]">
          <span className={'text-[11px] font-semibold px-2 py-0.5 rounded-full '
            + (st.kind === 'ok' ? 'bg-emerald-50 text-emerald-700' : 'bg-amber-50 text-amber-700')}>
            {st.text}
          </span>
          <div className="flex items-center gap-2">
            <button onClick={() => toggleOpen(c.node_id)}
              className="text-[11px] text-[var(--primary-gold-dark)] hover:underline">
              {open ? 'Thu gọn' : 'Sửa ▾'}
            </button>
            <button onClick={() => onDelete(c.node_id)}
              className="text-[11px] text-rose-500/80 hover:text-rose-600">Xoá</button>
          </div>
        </div>

        {open && (
          <div className="border-t border-dashed border-[var(--border-color)] bg-[#fbfaf6] p-3 space-y-2">
            <Field label="Tên bước">
              <input defaultValue={c.title_vi || c.title}
                onBlur={(e) => { const v = e.target.value.trim(); if (v && v !== (c.title_vi || c.title)) upd(c.node_id, { title: v, title_vi: v }); }}
                className="w-full rounded border border-[var(--border-color)] px-2 py-1 text-sm" />
            </Field>

            {!isDecision && (
              <Field label="Hành động Kaori">
                <select value={c.node_type_catalog_key ?? ''}
                  onChange={(e) => upd(c.node_id, { node_type_catalog_key: e.target.value })}
                  className="w-full rounded border border-[var(--border-color)] px-2 py-1 text-sm bg-white">
                  <option value="">— Chưa gán (chỉ thiết kế) —</option>
                  {Object.entries(ACTION_GROUPS).map(([g, items]) => (
                    <optgroup key={g} label={ACTION_GROUP_LABEL[g as keyof typeof ACTION_GROUP_LABEL] ?? g}>
                      {items.map((a) => <option key={a.key} value={a.key}>{a.vi}</option>)}
                    </optgroup>
                  ))}
                </select>
              </Field>
            )}

            {isDecision && (
              <Field label="Các nhánh (đi tới bước nào)">
                <div className="space-y-1.5">
                  {outs.map((e) => (
                    <div key={e.edge_id} className="flex items-center gap-1.5">
                      <input defaultValue={e.label ?? ''} placeholder="nhãn / điều kiện"
                        onBlur={(ev) => setEdge({ sourceId: c.node_id, oldTarget: e.target_node_id, newTarget: e.target_node_id, label: ev.target.value, condition: e.condition })}
                        className="w-24 rounded border border-[var(--border-color)] px-1.5 py-1 text-xs" />
                      <span className="text-xs">→</span>
                      <select value={e.target_node_id}
                        onChange={(ev) => setEdge({ sourceId: c.node_id, oldTarget: e.target_node_id, newTarget: ev.target.value, label: e.label, condition: e.condition })}
                        className="flex-1 rounded border border-[var(--border-color)] px-1.5 py-1 text-xs bg-white">
                        {cards.filter((x) => x.node_id !== c.node_id).map((x) =>
                          <option key={x.node_id} value={x.node_id}>{x.title_vi || x.title}</option>)}
                      </select>
                      <button className="text-rose-500 text-xs px-1"
                        onClick={() => setEdge({ sourceId: c.node_id, oldTarget: e.target_node_id, newTarget: null })}>✕</button>
                    </div>
                  ))}
                  <AddBranch sourceId={c.node_id} cards={cards} onSetEdge={setEdge} />
                </div>
              </Field>
            )}
            {c.node_type === 'decision_if_else' && (
              <p className="text-[11px] text-[var(--text-secondary)]">
                Đặt điều kiện vào ô nhãn của nhánh, ví dụ: <b>điểm ≥ 80</b> hoặc <b>hồ sơ hợp lệ</b>.
                Nhánh còn lại để trống = trường hợp mặc định.
              </p>
            )}
          </div>
        )}
      </div>
    );
  }

  const jump = (id: string) => {
    const el = typeof document !== 'undefined' ? document.getElementById(nodeDomId(id)) : null;
    el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
  };

  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom shadow-soft-sm overflow-hidden relative">
      <style>{CONNECTOR_CSS}</style>
      {/* top status bar */}
      <div className="flex items-center gap-2 flex-wrap border-b border-[var(--border-color)] px-4 py-2 bg-[#fffdf7] text-xs">
        <span className="font-medium uppercase tracking-wider text-[var(--text-secondary)] mr-1">Luồng</span>
        <Chip onClick={() => jump(roots[0]?.node_id ?? '')}>▶ Bắt đầu</Chip>
        <Sep />
        <Chip>{cards.filter((c) => !DECISIONS.has(c.node_type)).length} bước</Chip>
        {cards.filter((c) => DECISIONS.has(c.node_type)).map((d) => (
          <span key={d.node_id} className="contents">
            <Sep /><Chip branch onClick={() => jump(d.node_id)}>🔀 #{stepNo.get(d.node_id)} {d.title_vi || d.title}</Chip>
          </span>
        ))}
        <span className="flex-1" />
        <button onClick={onAddCard}
          className="rounded-md-custom bg-[var(--primary-gold)] text-white px-3 py-1.5 font-medium hover:opacity-90">
          + Thêm bước
        </button>
      </div>

      {/* canvas (vertical grow → internal scroll; zoom) */}
      <div className="overflow-auto" style={{ maxHeight: 'calc(100vh - 250px)', minHeight: 460 }}>
        <div className="p-6 flex flex-col items-center origin-top"
             style={{ transform: `scale(${zoom / 100})`, transformOrigin: 'top center', minWidth: 'max-content' }}>
          <Terminal kind="start" text="▶ BẮT ĐẦU" />
          {cards.length === 0 ? (
            <div className="text-sm text-[var(--text-secondary)] my-12 text-center">
              <p className="mb-3">Workflow trống — bấm “Thêm bước” ở trên.</p>
            </div>
          ) : renderFlow()}
        </div>
      </div>

      {/* zoom controls */}
      <div className="absolute bottom-3 right-3 flex items-center gap-1 bg-white/95 border border-[var(--border-color)] rounded-lg px-1 py-0.5 shadow">
        <button onClick={() => setZoom((z) => Math.max(60, z - 10))} className="w-7 h-6 text-sm">−</button>
        <span className="text-[11px] w-9 text-center text-[var(--text-secondary)]">{zoom}%</span>
        <button onClick={() => setZoom((z) => Math.min(140, z + 10))} className="w-7 h-6 text-sm">+</button>
      </div>

      {/* saved micro-toast */}
      <SavedToast at={savedAt} />
    </div>
  );
}

// ── small pieces ──
function Arrow({ color = 'main', onAdd }: { color?: string; onAdd?: () => void }) {
  const c = COLORS[color] ?? COLORS.main;
  return (
    <div className="relative w-px my-0.5 group" style={{ height: 32, background: c }}>
      <div className="absolute left-1/2 -translate-x-1/2"
        style={{ bottom: -1, width: 0, height: 0, borderLeft: '5px solid transparent', borderRight: '5px solid transparent', borderTop: `7px solid ${c}` }} />
      {onAdd && (
        <div className="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 opacity-0 group-hover:opacity-100 transition">
          <button onClick={onAdd}
            className="whitespace-nowrap text-[11px] border border-[var(--primary-gold)] text-[var(--primary-gold-dark)] bg-white rounded-full px-2.5 py-0.5 shadow-sm">
            + Thêm bước
          </button>
        </div>
      )}
    </div>
  );
}
function Terminal({ kind, text }: { kind: string; text: string }) {
  const cls = kind === 'start' ? 'bg-blue-50 text-blue-700 border-blue-200'
    : kind === 'reject' ? 'bg-rose-50 text-rose-700 border-rose-200'
    : 'bg-emerald-50 text-emerald-700 border-emerald-200';
  return <div className={'inline-flex items-center gap-2 font-bold text-[13px] px-4 py-2 rounded-full border ' + cls}>{text}</div>;
}
function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div>
      <label className="block text-[11px] uppercase tracking-wide text-[var(--text-secondary)] mb-1">{label}</label>
      {children}
    </div>
  );
}
function Chip({ children, branch, onClick }: { children: React.ReactNode; branch?: boolean; onClick?: () => void }) {
  return <button onClick={onClick}
    className={'inline-flex items-center gap-1 px-2.5 py-1 rounded-full border bg-white transition '
      + (branch ? 'border-[#f0d8a0] bg-[#fff7e6]' : 'border-[var(--border-color)]')
      + (onClick ? ' hover:shadow cursor-pointer' : '')}>{children}</button>;
}
function Sep() { return <span className="text-gray-300 mx-0.5">→</span>; }

function AddBranch({ sourceId, cards, onSetEdge }:
  { sourceId: string; cards: Card[]; onSetEdge: SetEdgeFn }) {
  const [t, setT] = useState('');
  const opts = cards.filter((x) => x.node_id !== sourceId);
  return (
    <div className="flex items-center gap-1.5 pt-1">
      <select value={t} onChange={(e) => setT(e.target.value)}
        className="flex-1 rounded border border-dashed border-[var(--primary-gold)] px-1.5 py-1 text-xs bg-white">
        <option value="">+ thêm nhánh → đi tới…</option>
        {opts.map((x) => <option key={x.node_id} value={x.node_id}>{x.title_vi || x.title}</option>)}
      </select>
      <button disabled={!t}
        onClick={() => { if (t) { onSetEdge({ sourceId, newTarget: t, label: 'Nhánh' }); setT(''); } }}
        className="text-xs text-[var(--primary-gold-dark)] disabled:opacity-40 px-1">Thêm</button>
    </div>
  );
}

function SavedToast({ at }: { at: number }) {
  const [show, setShow] = useState(false);
  useEffect(() => {
    if (!at) return;
    setShow(true);
    const t = setTimeout(() => setShow(false), 1500);
    return () => clearTimeout(t);
  }, [at]);
  if (!show) return null;
  return (
    <div className="fixed bottom-4 left-1/2 -translate-x-1/2 z-50 bg-emerald-600 text-white text-xs px-3 py-1.5 rounded-full shadow-lg">
      ✓ Đã lưu
    </div>
  );
}
