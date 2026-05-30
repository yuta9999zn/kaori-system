'use client';

// Linear card-chain workflow builder (anh's "Linear Flow với Mũi Tên" spec,
// 2026-05-30). Replaces the bpmn-js canvas as the DEFAULT builder for SMEs:
// every step is a card, every step is joined by a labelled arrow (incl. the
// if/else branches), config is edited IN-PLACE (no hidden side panel).
//
// Reads the same workflow_nodes/edges as the rest of the page and persists via
// the same handlers (onUpdate / onSetEdge / onAddCard / onDelete) — no new API.
// bpmn-js stays available on the separate "BPMN" tab for standard export.

import { useMemo, useState } from 'react';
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
  step: 'Bước nghiệp vụ', decision_if_else: 'Rẽ nhánh (Nếu / Khác)',
  decision_switch: 'Phân loại nhiều nhánh', approval_gate: 'Phê duyệt',
  notification: 'Thông báo', wait_event: 'Chờ sự kiện', sla_timer: 'Hạn xử lý',
  parallel_split: 'Chạy song song', parallel_join: 'Hợp nhánh', subworkflow: 'Quy trình con',
};
const DECISIONS = new Set(['decision_if_else', 'decision_switch', 'parallel_split']);
const ACTION_OPTS = KAORI_ACTIONS.filter((a) => !a.trigger && a.group !== 'control');

const isMain = (e: Edge) => (e.port_type ?? 'main') === 'main';
const arrowColor = (label?: string | null) => {
  const t = (label || '').toLowerCase();
  if (/khô|khong|no|else|từ chối|tu choi|reject|fail/.test(t)) return 'reject';
  if (/bổ sung|bo sung|ngoại lệ|ngoai le|chờ|cho|retry|lại/.test(t)) return 'excep';
  return 'main';
};
const COLORS: Record<string, string> = { main: '#2f7dd1', excep: '#c8861a', reject: '#c0392b' };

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

  const byId = useMemo(() => new Map(cards.map((c) => [c.node_id, c])), [cards]);
  const mainOut = useMemo(() => {
    const m = new Map<string, Edge[]>();
    for (const e of edges) {
      if (!isMain(e)) continue;
      const a = m.get(e.source_node_id) ?? [];
      a.push(e); m.set(e.source_node_id, a);
    }
    return m;
  }, [edges]);
  const incoming = useMemo(
    () => new Set(edges.filter(isMain).map((e) => e.target_node_id)),
    [edges],
  );
  const roots = useMemo(() => {
    const r = cards.filter((c) => !incoming.has(c.node_id));
    const list = (r.length ? r : cards.slice(0, 1));
    return [...list].sort((a, b) => (a.sequence_order ?? 0) - (b.sequence_order ?? 0));
  }, [cards, incoming]);

  const status = (c: Card) => {
    const outs = mainOut.get(c.node_id) ?? [];
    if (c.node_type === 'decision_if_else' && outs.length < 2)
      return { kind: 'warn', text: '⚠ Cần 2 nhánh' };
    if (c.node_type === 'decision_switch' && outs.length < 2)
      return { kind: 'warn', text: '⚠ Cần nhánh + mặc định' };
    if (c.node_type === 'parallel_split' && outs.length < 2)
      return { kind: 'warn', text: '⚠ Cần ≥2 nhánh' };
    if (!DECISIONS.has(c.node_type) && c.node_type !== 'parallel_join'
        && !c.node_type_catalog_key)
      return { kind: 'warn', text: '⚠ Chưa gán hành động' };
    return { kind: 'ok', text: '✓ Sẵn sàng' };
  };

  // ── recursive render (fresh visited set per pass) ──
  const rendered = new Set<string>();

  function flow(id: string, color: string, key: string): React.ReactNode {
    const c = byId.get(id);
    if (!c) return null;
    if (rendered.has(id)) {
      return (
        <div key={key} className="flex flex-col items-center">
          <Arrow color={color} />
          <div className="text-[11px] text-[var(--text-secondary)] rounded-full border border-dashed border-[var(--border-color)] px-3 py-1 bg-white">
            ⊕ Gộp về “{c.title_vi || c.title}”
          </div>
        </div>
      );
    }
    rendered.add(id);
    const outs = mainOut.get(id) ?? [];
    return (
      <div key={key} className="flex flex-col items-center">
        <Arrow color={color} onAdd={onAddCard} />
        {renderCard(c)}
        {outs.length === 0 ? (
          <>
            <Arrow color={color} />
            <Terminal kind={color === 'reject' ? 'reject' : 'end'} text="■ Kết thúc" />
          </>
        ) : outs.length === 1 ? (
          flow(outs[0].target_node_id, color, key + '>' + outs[0].edge_id)
        ) : (
          <Branches outs={outs} parentKey={key} />
        )}
      </div>
    );
  }

  function Branches({ outs, parentKey }: { outs: Edge[]; parentKey: string }) {
    return (
      <>
        <div className="flex justify-center gap-16 mt-1">
          {outs.map((e) => {
            const col = arrowColor(e.label || e.condition);
            return (
              <span key={e.edge_id}
                className="text-xs font-semibold px-3 py-1 rounded-full border"
                style={{ color: COLORS[col], borderColor: COLORS[col] + '55', background: COLORS[col] + '12' }}>
                {col === 'reject' ? '❌' : col === 'excep' ? '⚠' : '✅'} {e.label || e.condition || 'Nhánh'}
              </span>
            );
          })}
        </div>
        <div className="flex justify-center gap-12 items-start">
          {outs.map((e) => (
            <div key={e.edge_id} className="flex flex-col items-center">
              {flow(e.target_node_id, arrowColor(e.label || e.condition), parentKey + '|' + e.edge_id)}
            </div>
          ))}
        </div>
      </>
    );
  }

  function renderCard(c: Card) {
    const st = status(c);
    const open = openId === c.node_id;
    const isDecision = DECISIONS.has(c.node_type);
    const actionVi = c.node_type_catalog_key
      ? (KAORI_ACTION_BY_KEY[c.node_type_catalog_key]?.vi ?? c.node_type_catalog_key)
      : null;
    const outs = mainOut.get(c.node_id) ?? [];
    return (
      <div
        className={'w-[260px] bg-white border rounded-xl shadow-sm overflow-hidden transition '
          + (open ? 'border-[var(--primary-gold)]' : 'border-[var(--border-color)] hover:border-[var(--primary-gold)]')}
      >
        <div className="flex items-center gap-2.5 px-3 pt-2.5 pb-2 cursor-pointer"
             onClick={() => setOpenId(open ? null : c.node_id)}>
          <div className="w-8 h-8 rounded-lg grid place-items-center text-base bg-[var(--bg-app)] shrink-0">
            {ICON[c.node_type] ?? '📋'}
          </div>
          <div className="flex-1 font-bold text-[13.5px] leading-tight">{c.title_vi || c.title}</div>
          <button className="text-rose-500/70 hover:text-rose-600 text-xs shrink-0"
                  onClick={(ev) => { ev.stopPropagation(); onDelete(c.node_id); }}>✕</button>
        </div>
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
          <span className="text-[11px] text-[var(--text-secondary)]">{open ? 'thu gọn' : 'sửa tại chỗ'}</span>
        </div>

        {/* in-place config */}
        {open && (
          <div className="border-t border-dashed border-[var(--border-color)] bg-[#fbfaf6] p-3 space-y-2">
            <Field label="Tên bước">
              <input defaultValue={c.title_vi || c.title}
                     onBlur={(e) => { const v = e.target.value.trim(); if (v && v !== (c.title_vi || c.title)) onUpdate(c.node_id, { title: v, title_vi: v }); }}
                     className="w-full rounded border border-[var(--border-color)] px-2 py-1 text-sm" />
            </Field>

            {!isDecision && (
              <Field label="Hành động Kaori">
                <select value={c.node_type_catalog_key ?? ''}
                        onChange={(e) => onUpdate(c.node_id, { node_type_catalog_key: e.target.value })}
                        className="w-full rounded border border-[var(--border-color)] px-2 py-1 text-sm bg-white">
                  <option value="">— Chưa gán (chỉ thiết kế) —</option>
                  {Object.entries(groupActions()).map(([g, items]) => (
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
                      <input defaultValue={e.label ?? ''} placeholder="nhãn"
                             onBlur={(ev) => onSetEdge({ sourceId: c.node_id, oldTarget: e.target_node_id, newTarget: e.target_node_id, label: ev.target.value, condition: e.condition })}
                             className="w-20 rounded border border-[var(--border-color)] px-1.5 py-1 text-xs" />
                      <span className="text-xs">→</span>
                      <select value={e.target_node_id}
                              onChange={(ev) => onSetEdge({ sourceId: c.node_id, oldTarget: e.target_node_id, newTarget: ev.target.value, label: e.label, condition: e.condition })}
                              className="flex-1 rounded border border-[var(--border-color)] px-1.5 py-1 text-xs bg-white">
                        {cards.filter((x) => x.node_id !== c.node_id).map((x) =>
                          <option key={x.node_id} value={x.node_id}>{x.title_vi || x.title}</option>)}
                      </select>
                      <button className="text-rose-500 text-xs px-1"
                              onClick={() => onSetEdge({ sourceId: c.node_id, oldTarget: e.target_node_id, newTarget: null })}>✕</button>
                    </div>
                  ))}
                  <AddBranch sourceId={c.node_id} cards={cards} onSetEdge={onSetEdge} />
                </div>
              </Field>
            )}
            {c.node_type === 'decision_if_else' && (
              <p className="text-[11px] text-[var(--text-secondary)]">
                Điều kiện đặt ở nhãn nhánh (vd <code>{'${score >= 80}'}</code>); nhánh còn lại để trống = mặc định.
              </p>
            )}
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="bg-[var(--bg-card)] border border-[var(--border-color)] rounded-lg-custom shadow-soft-sm overflow-hidden">
      {/* top status bar */}
      <div className="flex items-center gap-2 flex-wrap border-b border-[var(--border-color)] px-4 py-2 bg-[#fffdf7] text-xs">
        <span className="font-medium uppercase tracking-wider text-[var(--text-secondary)] mr-1">Luồng</span>
        <Chip>▶ Bắt đầu</Chip>
        <Sep />
        <Chip>{cards.filter((c) => !DECISIONS.has(c.node_type)).length} bước</Chip>
        {cards.filter((c) => DECISIONS.has(c.node_type)).map((d) => (
          <span key={d.node_id} className="contents"><Sep /><Chip branch>🔀 {d.title_vi || d.title}</Chip></span>
        ))}
        <span className="flex-1" />
        <button onClick={onAddCard}
                className="rounded-md-custom bg-[var(--primary-gold)] text-white px-3 py-1.5 font-medium hover:opacity-90">
          + Thêm bước
        </button>
      </div>

      {/* canvas */}
      <div className="p-6 min-h-[480px] overflow-auto flex flex-col items-center">
        <Terminal kind="start" text="▶ BẮT ĐẦU" />
        {cards.length === 0 ? (
          <div className="text-sm text-[var(--text-secondary)] my-12 text-center">
            <p className="mb-3">Workflow trống — bấm “Thêm bước” ở trên.</p>
          </div>
        ) : (
          roots.map((r, i) => flow(r.node_id, 'main', 'root' + i))
        )}
      </div>
    </div>
  );
}

// ── small pieces ──
function Arrow({ color = 'main', onAdd }: { color?: string; onAdd?: () => void }) {
  const c = COLORS[color] ?? COLORS.main;
  return (
    <div className="relative w-px my-0.5" style={{ height: 32, background: c }}>
      <div className="absolute left-1/2 -translate-x-1/2"
           style={{ bottom: -1, width: 0, height: 0, borderLeft: '5px solid transparent', borderRight: '5px solid transparent', borderTop: `7px solid ${c}` }} />
      {onAdd && (
        <div className="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 opacity-0 hover:opacity-100 transition">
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
function Chip({ children, branch }: { children: React.ReactNode; branch?: boolean }) {
  return <span className={'inline-flex items-center gap-1 px-2.5 py-1 rounded-full border bg-white '
    + (branch ? 'border-[#f0d8a0] bg-[#fff7e6]' : 'border-[var(--border-color)]')}>{children}</span>;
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
              className="text-xs text-[var(--gold-dark)] disabled:opacity-40 px-1">Thêm</button>
    </div>
  );
}

function groupActions() {
  return ACTION_OPTS.reduce<Record<string, typeof ACTION_OPTS>>((acc, a) => {
    (acc[a.group] = acc[a.group] || []).push(a); return acc;
  }, {});
}
