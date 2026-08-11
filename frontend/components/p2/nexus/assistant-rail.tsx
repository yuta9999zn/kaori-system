'use client';

// ============================================================================
// Cột "AI Assistant" của trang chủ — khối chiếm 1/4 màn hình bên phải trong
// bộ thiết kế NEXUS.
// ----------------------------------------------------------------------------
// Đây KHÔNG phải khung trang trí: nó chạy đúng con chatbot thật của sản phẩm
// qua `useChatStream('enterprise')` — cùng hook mà ChatPanel (ngăn kéo bên
// phải) đang dùng, nên câu hỏi ở đây đi qua đúng đường tool-calling, đúng
// kiểm soát quyền theo JWT (K-16), và trả lời theo dòng (SSE) y như trong
// ngăn kéo.
//
// Ba nút hành động nhanh nối sang chức năng có thật, không phải nút chết:
//   Hỏi AI      → gửi thẳng câu hỏi ở ô nhập bên dưới
//   Tạo báo cáo → /p2/reports (module báo cáo)
//   Chạy phân tích → /p2/analysis/hub (chọn tầng phân tích)
//
// Cuối cột là thẻ trạng thái hệ thống: tỷ lệ chạy trót lọt 7 ngày tính trên
// số lần chạy THẬT, không phải một con "uptime 99,99%" tự khai.
// ============================================================================

import React, { useState } from 'react';
import Link from 'next/link';
import {
  Sparkles, Send, Bot, User as UserIcon, AlertTriangle, FileText,
  FlaskConical, RotateCcw, Activity,
} from 'lucide-react';

import { cn } from '@/components/p2/foundation';
import { Badge } from '@/components/ui/badge';
import { useChatStream } from '@/components/chat/useChatStream';
import { useT } from '@/lib/i18n/provider';

export interface SystemStatus {
  runs_7d: number;
  ok_7d: number;
  failed_7d: number;
  ok_rate_pct: number | null;
  last_run_at: string | null;
}

const SUGGESTIONS = [
  'Doanh thu tháng này so với tháng trước thế nào?',
  'Bộ hồ sơ nào đang thiếu tài liệu bắt buộc?',
  'Khách hàng nào có doanh thu rủi ro cao nhất?',
  'Chi phí AI tháng này đã dùng bao nhiêu?',
];

function fmtWhen(iso: string | null): string {
  if (!iso) return '—';
  try {
    return new Date(iso).toLocaleString('vi-VN',
      { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  } catch { return iso; }
}

export function AssistantRail({ status }: { status?: SystemStatus }) {
  const t = useT();
  const [draft, setDraft] = useState('');
  const { messages, status: chatStatus, send, reset } = useChatStream('enterprise');
  const streaming = chatStatus === 'streaming';

  function submit(text: string) {
    const trimmed = text.trim();
    if (!trimmed || streaming) return;
    send(trimmed);
    setDraft('');
  }

  return (
    <aside className="nx-panel flex flex-col h-full min-h-[520px] overflow-hidden">
      <header className="flex items-center gap-2 px-4 py-3 border-b border-[var(--border-color)]">
        <Sparkles className="w-4 h-4 text-brand-500" />
        <h2 className="text-sm font-medium text-ink flex-1">Trợ lý Kaori</h2>
        <Badge tone="brand">BETA</Badge>
        {messages.length > 0 && (
          <button onClick={reset} aria-label="Xoá hội thoại"
                  className="text-ink-muted hover:text-ink">
            <RotateCcw className="w-3.5 h-3.5" />
          </button>
        )}
      </header>

      {/* Hội thoại */}
      <div className="flex-1 overflow-y-auto px-4 py-3 space-y-3">
        {messages.length === 0 ? (
          <div className="flex gap-2">
            <span className="w-7 h-7 rounded-md-custom bg-brand-50 text-brand-500 flex items-center justify-center shrink-0">
              <Bot className="w-4 h-4" />
            </span>
            <p className="text-[13px] text-ink-muted">
              Chào anh/chị. Hỏi em bất cứ điều gì về dữ liệu của doanh nghiệp —
              em chỉ trả lời dựa trên số liệu trong hệ thống.
            </p>
          </div>
        ) : (
          messages.map((m) => {
            if (m.role === 'error') {
              return (
                <div key={m.id} className="flex gap-2 text-[12px] text-danger-700">
                  <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
                  <div>
                    <div className="font-medium">{m.title}</div>
                    {m.detail && <div className="opacity-80">{m.detail}</div>}
                  </div>
                </div>
              );
            }
            const mine = m.role === 'user';
            return (
              <div key={m.id} className={cn('flex gap-2', mine && 'flex-row-reverse')}>
                <span className={cn(
                  'w-7 h-7 rounded-md-custom flex items-center justify-center shrink-0',
                  mine ? 'bg-[var(--surface-muted)] text-ink-muted' : 'bg-brand-50 text-brand-500',
                )}>
                  {mine ? <UserIcon className="w-3.5 h-3.5" /> : <Bot className="w-4 h-4" />}
                </span>
                <p className={cn(
                  'text-[13px] rounded-md-custom px-3 py-2 max-w-[85%] whitespace-pre-wrap',
                  mine ? 'bg-brand-600 text-white' : 'bg-[var(--surface-muted)] text-ink',
                )}>
                  {m.content || (streaming ? '…' : '')}
                </p>
              </div>
            );
          })
        )}
      </div>

      {/* Ba hành động nhanh — đều dẫn tới chức năng có thật */}
      <div className="grid grid-cols-3 gap-2 px-4 pb-3">
        <button
          onClick={() => submit(SUGGESTIONS[0])}
          disabled={streaming}
          className="flex flex-col items-center gap-1 rounded-md-custom border border-[var(--border-color)] py-2.5 text-[11px] text-ink-muted hover:text-ink hover:border-brand-500/50 transition-colors disabled:opacity-50">
          <Sparkles className="w-4 h-4 text-brand-500" /> Hỏi AI
        </button>
        <Link href="/p2/reports"
              className="flex flex-col items-center gap-1 rounded-md-custom border border-[var(--border-color)] py-2.5 text-[11px] text-ink-muted hover:text-ink hover:border-brand-500/50 transition-colors">
          <FileText className="w-4 h-4 text-[var(--color-chart-2)]" /> Tạo báo cáo
        </Link>
        <Link href="/p2/analysis/hub"
              className="flex flex-col items-center gap-1 rounded-md-custom border border-[var(--border-color)] py-2.5 text-[11px] text-ink-muted hover:text-ink hover:border-brand-500/50 transition-colors">
          <FlaskConical className="w-4 h-4 text-[var(--color-chart-3)]" /> Chạy phân tích
        </Link>
      </div>

      {/* Câu gợi ý — bấm là hỏi luôn */}
      {messages.length === 0 && (
        <div className="px-4 pb-3 space-y-1.5">
          <div className="text-[11px] text-ink-muted">Gợi ý câu hỏi</div>
          {SUGGESTIONS.map((s) => (
            <button key={s} onClick={() => submit(s)} disabled={streaming}
                    className="w-full text-left text-[12px] text-ink rounded-md-custom border border-[var(--border-color)] px-3 py-2 hover:border-brand-500/50 hover:bg-[var(--surface-muted)] transition-colors disabled:opacity-50">
              {s}
            </button>
          ))}
        </div>
      )}

      {/* Ô nhập */}
      <form
        onSubmit={(e) => { e.preventDefault(); submit(draft); }}
        className="px-4 pb-3">
        <div className="flex items-center gap-2 rounded-md-custom border border-[var(--border-color)] bg-[var(--surface-muted)] px-3 py-2">
          <input
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            disabled={streaming}
            placeholder={streaming ? 'Đang trả lời…' : 'Hỏi bất cứ điều gì…'}
            className="flex-1 bg-transparent text-[13px] text-ink placeholder:text-ink-muted focus:outline-none disabled:opacity-60"
          />
          <button type="submit" disabled={streaming || !draft.trim()}
                  aria-label="Gửi"
                  className="text-brand-500 disabled:opacity-40">
            <Send className="w-4 h-4" />
          </button>
        </div>
        <p className="mt-1.5 text-[10px] text-ink-muted">
          Câu trả lời do AI tạo, có thể sai — đối chiếu số liệu trước khi quyết định.
        </p>
      </form>

      {/* Trạng thái hệ thống — số thật, không phải "uptime 99,99%" tự khai */}
      {status && (
        <div className="border-t border-[var(--border-color)] px-4 py-3">
          <div className="flex items-center gap-2 mb-1.5">
            <Activity className="w-3.5 h-3.5 text-ink-muted" />
            <span className="text-[11px] text-ink-muted flex-1">Trạng thái hệ thống</span>
            <span className={cn(
              'w-1.5 h-1.5 rounded-full',
              status.failed_7d === 0 ? 'bg-success-500' : 'bg-warning-500',
            )} />
          </div>
          <div className="text-lg font-semibold text-ink tabular-nums">
            {status.ok_rate_pct === null ? '—' : `${status.ok_rate_pct}%`}
          </div>
          <div className="text-[11px] text-ink-muted">
            {status.runs_7d === 0
              ? 'Chưa có lần chạy nào trong 7 ngày'
              : `${status.ok_7d}/${status.runs_7d} lần chạy trót lọt · 7 ngày`}
          </div>
          <div className="text-[11px] text-ink-muted mt-0.5">
            Gần nhất: {fmtWhen(status.last_run_at)}
          </div>
        </div>
      )}
    </aside>
  );
}
