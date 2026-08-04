'use client';

// ============================================================================
// Các khối trang chủ theo bộ thiết kế NEXUS — phần không có sẵn endpoint cũ.
// ----------------------------------------------------------------------------
// Tất cả đọc từ GET /api/v1/dashboard/widgets (routers/dashboard_widgets.py),
// một lần gọi cho sáu khối. Khối nào không có dữ liệu thì tự nói "chưa có"
// thay vì dựng số mẫu — trang chủ bịa số là thứ giết niềm tin nhanh nhất.
// ============================================================================

import React from 'react';
import Link from 'next/link';
import {
  Globe2, Cpu, BellRing, CalendarClock, FolderKanban, Gauge, ChevronRight,
} from 'lucide-react';

import { cn } from '@/components/p2/foundation';
import { fmtVNDShort } from '@/lib/format';
import { Badge } from '@/components/ui/badge';
import { Panel, PanelEmpty, ProgressBar, GaugeRing, Delta, IconTile } from './primitives';

// ── kiểu dữ liệu (khớp routers/dashboard_widgets.py) ───────────────────────
export interface Region {
  slug: string; label_vi: string; active_users: number;
  delta_pct: number | null; x_pct: number | null; y_pct: number | null;
}
export interface ResourceUse {
  slug: string; label_vi: string; usage_pct: number; delta_pct: number | null;
}
export interface AiModelRow {
  display_name: string; provider: string; calls: number;
  avg_latency_ms: number | null; ok_rate_pct: number | null;
}
export interface AlertRow {
  name: string; metric_type: string; threshold: number | null; value: number | null;
  pct_of_threshold: number | null; severity: 'high' | 'medium'; fired_at: string | null;
}
export interface EventRow {
  title: string; gate_kind: string | null; due_at: string | null; created_at: string | null;
}
export interface ProjectRow {
  dossier_id: string; name_vi: string; stage: string; status: string;
  member_count: number; readiness_pct: number | null;
}
export interface RevenueSlice {
  slug: string; label_vi: string; value_vnd: number | null; delta_pct: number | null;
}
export interface CallBucket { hour: string; calls: number }
export interface WidgetsResponse {
  regions: Region[];
  resources: ResourceUse[];
  revenue_breakdown: RevenueSlice[];
  ai_monitor: {
    models_active: number; requests_per_min: number | null;
    accuracy_pct: number | null; models: AiModelRow[];
    calls_series: CallBucket[];
  };
  alerts: AlertRow[];
  events: EventRow[];
  projects: ProjectRow[];
  system_status?: {
    runs_7d: number; ok_7d: number; failed_7d: number;
    ok_rate_pct: number | null; last_run_at: string | null;
  };
}

/** Đường sóng lưu lượng gọi AI 24 giờ — vẽ thuần SVG, không thêm thư viện. */
function CallsWave({ series }: { series: CallBucket[] }) {
  if (series.length < 2) return null;
  const W = 320, H = 72;
  const max = Math.max(...series.map((s) => s.calls), 1);
  const x = (i: number) => (i * W) / (series.length - 1);
  const y = (v: number) => H - 4 - (v / max) * (H - 12);
  const line = series.map((s, i) => `${i === 0 ? 'M' : 'L'}${x(i).toFixed(1)},${y(s.calls).toFixed(1)}`).join(' ');
  return (
    <svg viewBox={`0 0 ${W} ${H}`} className="w-full h-[72px]" role="img"
         aria-label="Lưu lượng gọi AI 24 giờ qua">
      <defs>
        <linearGradient id="callsFill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="var(--color-chart-2)" stopOpacity="0.4" />
          <stop offset="100%" stopColor="var(--color-chart-2)" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={`${line} L${W},${H} L0,${H} Z`} fill="url(#callsFill)" />
      <path d={line} fill="none" stroke="var(--color-chart-2)" strokeWidth="1.5"
            strokeLinejoin="round" strokeLinecap="round" />
    </svg>
  );
}

function fmtNum(n: number): string {
  return new Intl.NumberFormat('vi-VN').format(n);
}

function fmtWhen(iso?: string | null): string {
  if (!iso) return '—';
  try {
    const d = new Date(iso);
    const mins = Math.round((Date.now() - d.getTime()) / 60000);
    if (mins >= 0 && mins < 60) return `${mins} phút trước`;
    if (mins < 0 && mins > -1440) return `còn ${Math.abs(Math.round(mins / 60))} giờ`;
    return d.toLocaleString('vi-VN', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  } catch { return iso; }
}

// ── Bản đồ người dùng theo vùng ────────────────────────────────────────────
export function GlobalOverviewPanel({ regions, loading }: { regions: Region[]; loading?: boolean }) {
  return (
    <Panel
      title={<span className="inline-flex items-center gap-2">
        <Globe2 className="w-4 h-4 text-brand-500" />Người dùng theo khu vực
      </span>}
      subtitle="Số người hoạt động 30 ngày gần nhất, tổng hợp ở tầng Gold"
      bodyClassName="p-0"
    >
      {loading ? (
        <div className="h-[280px] animate-pulse bg-[var(--surface-muted)]" />
      ) : regions.length === 0 ? (
        <PanelEmpty>Chưa có số liệu người dùng theo khu vực.</PanelEmpty>
      ) : (
        <>
          <div className="relative">
            {/* Ảnh nền lấy từ chính bộ thiết kế; bản sáng/tối đổi theo theme.
                Chấm định vị bằng phần trăm nên đổi ảnh không phải sửa toạ độ. */}
            <picture>
              <source srcSet="/nexus/map-light.png" media="(prefers-color-scheme: light)" />
              <img src="/nexus/map-dark.png" alt=""
                   className="w-full h-[248px] object-cover opacity-90" />
            </picture>
            {regions.map((r) => (
              r.x_pct === null || r.y_pct === null ? null : (
                <span key={r.slug}
                      title={`${r.label_vi}: ${fmtNum(r.active_users)}`}
                      className="absolute -translate-x-1/2 -translate-y-1/2"
                      style={{ left: `${r.x_pct}%`, top: `${r.y_pct}%` }}>
                  <span className="block w-2.5 h-2.5 rounded-full bg-brand-500 shadow-[0_0_12px_2px_var(--brand-500)]" />
                </span>
              )
            ))}
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-5 divide-x divide-y sm:divide-y-0 divide-[var(--border-color)] border-t border-[var(--border-color)]">
            {regions.map((r) => (
              <div key={r.slug} className="px-3 py-2.5">
                <div className="text-[11px] text-ink-muted truncate">{r.label_vi}</div>
                <div className="text-sm font-semibold text-ink tabular-nums">{fmtNum(r.active_users)}</div>
                <Delta pct={r.delta_pct} />
              </div>
            ))}
          </div>
        </>
      )}
    </Panel>
  );
}

// ── Giám sát mô hình AI ────────────────────────────────────────────────────
export function AiMonitorPanel({
  monitor, loading,
}: { monitor: WidgetsResponse['ai_monitor'] | undefined; loading?: boolean }) {
  const models = monitor?.models ?? [];
  return (
    <Panel
      title={<span className="inline-flex items-center gap-2">
        <Cpu className="w-4 h-4 text-brand-500" />Giám sát mô hình AI
      </span>}
      subtitle="Lưu lượng và độ trễ tính từ nhật ký gọi AI 30 ngày (K-6)"
      bodyClassName="p-0"
    >
      {loading ? (
        <div className="h-[280px] animate-pulse bg-[var(--surface-muted)]" />
      ) : models.length === 0 ? (
        <PanelEmpty>Chưa có lần gọi AI nào được ghi nhận.</PanelEmpty>
      ) : (
        <>
          <div className="grid grid-cols-3 divide-x divide-[var(--border-color)]">
            {[
              { label: 'Mô hình đang dùng', value: fmtNum(monitor!.models_active) },
              { label: 'Lượt gọi / phút', value: monitor!.requests_per_min !== null ? fmtNum(monitor!.requests_per_min) : '—' },
              { label: 'Tỷ lệ đạt', value: monitor!.accuracy_pct !== null ? `${monitor!.accuracy_pct}%` : '—' },
            ].map((s) => (
              <div key={s.label} className="px-4 py-3">
                <div className="text-[11px] text-ink-muted">{s.label}</div>
                <div className="text-xl font-semibold text-ink tabular-nums">{s.value}</div>
              </div>
            ))}
          </div>
          {/* Đường sóng lưu lượng 24h — dấu hiệu nhận dạng của bản thiết kế,
              nhưng vẽ trên số lần gọi có thật theo từng giờ. */}
          <div className="px-2 pt-1 border-t border-[var(--border-color)]">
            <CallsWave series={monitor?.calls_series ?? []} />
          </div>
          <ul className="divide-y divide-[var(--border-color)] border-t border-[var(--border-color)]">
            {models.map((m) => (
              <li key={m.display_name} className="flex items-center gap-3 px-4 py-2.5">
                <span className="w-1.5 h-1.5 rounded-full bg-success-500 shrink-0" />
                <span className="text-[13px] text-ink flex-1 truncate">{m.display_name}</span>
                <span className="text-[11px] text-ink-muted tabular-nums w-20 text-right">
                  {m.ok_rate_pct !== null ? `${m.ok_rate_pct}%` : '—'}
                </span>
                <span className="text-[11px] text-ink-muted tabular-nums w-24 text-right">
                  {m.avg_latency_ms !== null ? `${fmtNum(Math.round(m.avg_latency_ms))} ms` : '—'}
                </span>
                <span className="text-[11px] text-ink-muted tabular-nums w-20 text-right">
                  {fmtNum(m.calls)} lượt
                </span>
              </li>
            ))}
          </ul>
        </>
      )}
    </Panel>
  );
}

// ── Cảnh báo hệ thống ──────────────────────────────────────────────────────
export function AlertsPanel({ alerts, loading }: { alerts: AlertRow[]; loading?: boolean }) {
  const critical = alerts.filter((a) => a.severity === 'high').length;
  return (
    <Panel
      tone={critical ? 'danger' : undefined}
      title={<span className="inline-flex items-center gap-2">
        <BellRing className="w-4 h-4 text-brand-500" />Cảnh báo hệ thống
      </span>}
      action={critical ? <Badge tone="danger">{critical} nghiêm trọng</Badge> : undefined}
      bodyClassName="p-0"
    >
      {loading ? (
        <div className="h-32 animate-pulse bg-[var(--surface-muted)]" />
      ) : alerts.length === 0 ? (
        <PanelEmpty>Không có cảnh báo nào đang bật.</PanelEmpty>
      ) : (
        <ul className="divide-y divide-[var(--border-color)]">
          {alerts.map((a, i) => (
            <li key={`${a.name}-${i}`} className="px-4 py-2.5">
              <div className="flex items-center gap-2">
                <IconTile icon={BellRing} hue={a.severity === 'high' ? 'danger' : 'warning'} size="sm" />
                <div className="min-w-0 flex-1">
                  <div className="text-[13px] text-ink truncate">{a.name}</div>
                  <div className="text-[11px] text-ink-muted">{fmtWhen(a.fired_at)}</div>
                </div>
                <span className="text-[11px] tabular-nums text-ink-muted">
                  {a.value !== null ? `${a.value}%` : '—'}
                </span>
              </div>
              {a.pct_of_threshold !== null && (
                <div className="mt-1.5 pl-9">
                  <ProgressBar pct={Math.min(a.pct_of_threshold, 100)}
                               hue={a.severity === 'high' ? 'danger' : 'warning'} />
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}

// ── Việc sắp tới ───────────────────────────────────────────────────────────
export function EventsPanel({ events, loading }: { events: EventRow[]; loading?: boolean }) {
  return (
    <Panel
      title={<span className="inline-flex items-center gap-2">
        <CalendarClock className="w-4 h-4 text-brand-500" />Việc sắp tới
      </span>}
      subtitle="Các bước đang chờ người duyệt, xếp theo hạn"
      bodyClassName="p-0"
    >
      {loading ? (
        <div className="h-28 animate-pulse bg-[var(--surface-muted)]" />
      ) : events.length === 0 ? (
        <PanelEmpty>Không có việc nào đang chờ duyệt.</PanelEmpty>
      ) : (
        <ul className="divide-y divide-[var(--border-color)]">
          {events.map((e, i) => (
            <li key={`${e.title}-${i}`} className="flex items-center gap-3 px-4 py-2.5">
              <div className="min-w-0 flex-1">
                <div className="text-[13px] text-ink truncate">{e.title}</div>
                <div className="text-[11px] text-ink-muted">{e.gate_kind ?? '—'}</div>
              </div>
              <span className="text-[11px] text-ink-muted whitespace-nowrap">{fmtWhen(e.due_at)}</span>
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}

// ── Dự án đang chạy (bộ hồ sơ) ─────────────────────────────────────────────
export function ProjectsPanel({ projects, loading }: { projects: ProjectRow[]; loading?: boolean }) {
  return (
    <Panel
      title={<span className="inline-flex items-center gap-2">
        <FolderKanban className="w-4 h-4 text-brand-500" />Bộ hồ sơ đang chạy
      </span>}
      subtitle="Điểm sẵn sàng theo lần phân tích gần nhất"
      action={<Link href="/p2/dossiers" className="text-[11px] text-ink-muted hover:text-ink">Xem tất cả</Link>}
      bodyClassName="p-0"
    >
      {loading ? (
        <div className="h-40 animate-pulse bg-[var(--surface-muted)]" />
      ) : projects.length === 0 ? (
        <PanelEmpty>Chưa có bộ hồ sơ nào.</PanelEmpty>
      ) : (
        <ul className="divide-y divide-[var(--border-color)]">
          {projects.map((p) => (
            <li key={p.dossier_id} className="px-4 py-2.5">
              <Link href={`/p2/dossiers/${p.dossier_id}`} className="block">
                <div className="flex items-center gap-2">
                  <IconTile icon={FolderKanban} hue="violet" size="sm" />
                  <span className="text-[13px] text-ink truncate flex-1">{p.name_vi}</span>
                  <span className="text-[11px] text-ink-muted tabular-nums">
                    {p.readiness_pct === null ? 'chưa phân tích' : `${p.readiness_pct}%`}
                  </span>
                  <ChevronRight className="w-3.5 h-3.5 text-ink-muted" />
                </div>
                <div className="mt-1.5 pl-9">
                  <ProgressBar
                    pct={p.readiness_pct ?? 0}
                    hue={p.readiness_pct === null ? 'brand'
                         : p.readiness_pct >= 80 ? 'success'
                         : p.readiness_pct >= 50 ? 'warning' : 'danger'} />
                </div>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}

// ── Mức dùng tài nguyên ────────────────────────────────────────────────────
export function ResourcesPanel({
  resources, quotaPct, planCode, loading,
}: {
  resources: ResourceUse[]; quotaPct?: number; planCode?: string; loading?: boolean;
}) {
  const ring = resources.find((r) => r.slug === 'cpu')?.usage_pct ?? quotaPct ?? 0;
  return (
    <Panel
      title={<span className="inline-flex items-center gap-2">
        <Gauge className="w-4 h-4 text-brand-500" />Mức sử dụng
      </span>}
      subtitle={planCode ? `Gói ${planCode}` : undefined}
    >
      {loading ? (
        <div className="h-40 animate-pulse bg-[var(--surface-muted)]" />
      ) : resources.length === 0 ? (
        <PanelEmpty>Chưa có số liệu sử dụng tài nguyên.</PanelEmpty>
      ) : (
        <div className="flex items-center gap-5">
          <GaugeRing pct={ring} label="tổng mức dùng" />
          <ul className="flex-1 space-y-2 min-w-0">
            {resources.map((r) => (
              <li key={r.slug}>
                <div className="flex items-center justify-between gap-2 text-[12px]">
                  <span className="text-ink-muted truncate">{r.label_vi}</span>
                  <span className="text-ink tabular-nums">{r.usage_pct}%</span>
                  <Delta pct={r.delta_pct} />
                </div>
                <ProgressBar pct={r.usage_pct}
                             hue={r.usage_pct >= 85 ? 'danger' : r.usage_pct >= 70 ? 'warning' : 'brand'} />
              </li>
            ))}
          </ul>
        </div>
      )}
    </Panel>
  );
}

// ── Ba nguồn doanh thu (dòng dưới biểu đồ) ─────────────────────────────────
export function RevenueBreakdown({ slices }: { slices: RevenueSlice[] }) {
  if (slices.length === 0) return null;
  return (
    <div className="grid grid-cols-3 divide-x divide-[var(--border-color)] border-t border-[var(--border-color)] mt-3 pt-3">
      {slices.map((s) => (
        <div key={s.slug} className="px-3 first:pl-0">
          <div className="text-[11px] text-ink-muted">{s.label_vi}</div>
          <div className="text-sm font-semibold text-ink tabular-nums">
            {s.value_vnd !== null ? fmtVNDShort(s.value_vnd) : '—'}
          </div>
          <Delta pct={s.delta_pct} />
        </div>
      ))}
    </div>
  );
}
