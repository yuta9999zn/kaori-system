'use client';

// Client-only BPMN editor — wraps bpmn-js (Camunda's bpmn.io modeler) + a
// Vietnamese Kaori properties panel that assigns a KAORI_ACTION to the
// selected element via the `kaori:nodeType` extension attribute.
//
// MUST be loaded with next/dynamic { ssr:false } (see BpmnPanel) — bpmn-js
// touches `window`/DOM at import time and cannot be server-rendered.
//
// License: bpmn-js keeps the "bpmn.io" watermark (anh chốt giữ 2026-05-29).

import { useCallback, useEffect, useRef, useState } from 'react';
import BpmnModeler from 'bpmn-js/lib/Modeler';
import 'bpmn-js/dist/assets/diagram-js.css';
import 'bpmn-js/dist/assets/bpmn-js.css';
import 'bpmn-js/dist/assets/bpmn-font/css/bpmn.css';

import { kaoriModdle } from '@/lib/bpmn/kaori-moddle';
import {
  ACTION_GROUP_LABEL,
  KAORI_ACTION_BY_KEY,
  KAORI_NODETYPE_ATTR,
  actionsForBpmnType,
  isExecutable,
  type KaoriAction,
} from '@/lib/bpmn/bpmn-elements';

const KAORI_ATTR = KAORI_NODETYPE_ATTR; // 'kaori:nodeType'

// Minimal valid diagram for a brand-new workflow (one start event + DI).
const EMPTY_DIAGRAM = `<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL"
  xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI"
  xmlns:dc="http://www.omg.org/spec/DD/20100524/DC"
  xmlns:kaori="http://kaori.ai/bpmn"
  id="Definitions_kaori" targetNamespace="http://kaori.ai/bpmn">
  <bpmn:process id="Process_1" isExecutable="true">
    <bpmn:startEvent id="StartEvent_1" name="Bắt đầu" />
  </bpmn:process>
  <bpmndi:BPMNDiagram id="BPMNDiagram_1">
    <bpmndi:BPMNPlane id="BPMNPlane_1" bpmnElement="Process_1">
      <bpmndi:BPMNShape id="StartEvent_1_di" bpmnElement="StartEvent_1">
        <dc:Bounds x="180" y="160" width="36" height="36" />
      </bpmndi:BPMNShape>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>`;

export interface BpmnEditorProps {
  initialXml: string | null;
  /** Fires (debounced) with the current BPMN XML on every diagram change. */
  onChange?: (xml: string) => void;
}

function readNodeType(bo: any): string | null {
  if (!bo) return null;
  // moddle stores the extension attr both as a typed prop and in $attrs.
  return bo.get?.(KAORI_ATTR) ?? bo.nodeType ?? bo.$attrs?.[KAORI_ATTR] ?? null;
}

export default function BpmnEditor({ initialXml, onChange }: BpmnEditorProps) {
  const canvasRef = useRef<HTMLDivElement | null>(null);
  const modelerRef = useRef<any>(null);
  const readyRef = useRef(false);
  const [selected, setSelected] = useState<any | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [, force] = useState(0);

  useEffect(() => {
    if (!canvasRef.current) return;
    const modeler = new BpmnModeler({
      container: canvasRef.current,
      moddleExtensions: { kaori: kaoriModdle },
    });
    modelerRef.current = modeler;

    const onSel = (e: any) => setSelected(e.newSelection?.[0] ?? null);
    modeler.on('selection.changed', onSel);

    const onChanged = async () => {
      if (!readyRef.current) return; // ignore the import's own command
      try {
        const { xml } = await modeler.saveXML({ format: true });
        if (xml) onChange?.(xml);
        force((n) => n + 1);
      } catch {
        /* transient export error — ignored, next change retries */
      }
    };
    modeler.on('commandStack.changed', onChanged);

    (async () => {
      try {
        await modeler.importXML(
          initialXml && initialXml.trim() ? initialXml : EMPTY_DIAGRAM,
        );
        (modeler.get('canvas') as any).zoom('fit-viewport');
        readyRef.current = true;
      } catch (e: any) {
        setErr(e?.message || 'Không mở được sơ đồ BPMN');
      }
    })();

    return () => {
      readyRef.current = false;
      modeler.destroy();
    };
    // Mount once. Re-loading a different diagram is done by remounting with a
    // new React key (BpmnPanel bumps it on Load), which is simpler + safer than
    // re-importing into a live modeler.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const setName = useCallback((name: string) => {
    const m = modelerRef.current;
    if (!m || !selected) return;
    m.get('modeling').updateProperties(selected, { name });
    force((n) => n + 1);
  }, [selected]);

  const setAction = useCallback((key: string) => {
    const m = modelerRef.current;
    if (!m || !selected) return;
    // empty string clears the attribute (undefined removes it on serialize)
    m.get('modeling').updateProperties(selected, { [KAORI_ATTR]: key || undefined });
    force((n) => n + 1);
  }, [selected]);

  const bo = selected?.businessObject;
  const bpmnType: string | undefined = bo?.$type;
  const currentKey = readNodeType(bo);
  const actions: KaoriAction[] = bpmnType ? actionsForBpmnType(bpmnType) : [];
  const grouped = actions.reduce<Record<string, KaoriAction[]>>((acc, a) => {
    (acc[a.group] = acc[a.group] || []).push(a);
    return acc;
  }, {});
  const execOk = bpmnType ? isExecutable(bpmnType, currentKey) : false;
  const isTaskCarrier =
    !!bpmnType && (bpmnType.endsWith('Task') || bpmnType === 'bpmn:CallActivity');

  return (
    <div className="flex h-[640px] gap-0 rounded-md-custom border border-[var(--border-color)] overflow-hidden bg-white">
      {/* Canvas */}
      <div className="relative flex-1 min-w-0">
        <div ref={canvasRef} className="absolute inset-0" />
        {err && (
          <div className="absolute top-2 left-2 right-2 rounded bg-rose-50 border border-rose-200 px-3 py-2 text-xs text-rose-700">
            {err}
          </div>
        )}
      </div>

      {/* Kaori properties panel (VN) */}
      <aside className="w-72 shrink-0 border-l border-[var(--border-color)] bg-[var(--bg-subtle,#fafafa)] overflow-y-auto p-3 text-sm">
        <h3 className="font-semibold text-[var(--text-primary)] mb-2">Thuộc tính</h3>
        {!selected ? (
          <p className="text-xs text-[var(--text-secondary)]">
            Chọn một phần tử trên sơ đồ để cấu hình. Kéo-thả từ bảng công cụ
            bên trái để thêm bước / cổng / sự kiện.
          </p>
        ) : (
          <div className="space-y-3">
            <div>
              <label className="block text-[11px] uppercase tracking-wide text-[var(--text-secondary)] mb-1">
                Loại BPMN
              </label>
              <div className="text-xs font-mono text-[var(--text-primary)]">{bpmnType}</div>
            </div>

            <div>
              <label className="block text-[11px] uppercase tracking-wide text-[var(--text-secondary)] mb-1">
                Tên hiển thị
              </label>
              <input
                value={bo?.name ?? ''}
                onChange={(e) => setName(e.target.value)}
                placeholder="Đặt tên bước…"
                className="w-full rounded border border-[var(--border-color)] px-2 py-1 text-sm"
              />
            </div>

            {/* Kaori action — only for task carriers (events/gateways map
                structurally; assigning an action is meaningless for them). */}
            {isTaskCarrier && (
              <div>
                <label className="block text-[11px] uppercase tracking-wide text-[var(--text-secondary)] mb-1">
                  Hành động Kaori
                </label>
                <select
                  value={currentKey ?? ''}
                  onChange={(e) => setAction(e.target.value)}
                  className="w-full rounded border border-[var(--border-color)] px-2 py-1 text-sm bg-white"
                >
                  <option value="">— Chưa gán (chỉ thiết kế) —</option>
                  {Object.entries(grouped).map(([group, items]) => (
                    <optgroup key={group} label={ACTION_GROUP_LABEL[group as keyof typeof ACTION_GROUP_LABEL] ?? group}>
                      {items.map((a) => (
                        <option key={a.key} value={a.key}>{a.vi}</option>
                      ))}
                    </optgroup>
                  ))}
                </select>
                {currentKey && KAORI_ACTION_BY_KEY[currentKey]?.desc && (
                  <p className="mt-1 text-[11px] text-[var(--text-secondary)]">
                    {KAORI_ACTION_BY_KEY[currentKey].desc}
                  </p>
                )}
              </div>
            )}

            {/* Executable badge */}
            <div
              className={
                'inline-flex items-center gap-1 rounded px-2 py-1 text-[11px] font-medium ' +
                (execOk
                  ? 'bg-emerald-50 text-emerald-700'
                  : 'bg-amber-50 text-amber-700')
              }
            >
              {execOk ? '✓ Thực thi được' : '⚙ Thiết kế — chưa thực thi'}
            </div>
          </div>
        )}
      </aside>
    </div>
  );
}
