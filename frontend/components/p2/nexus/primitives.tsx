'use client';

// ============================================================================
// NEXUS primitives — khối dựng lại từ `template design/nexus-figma-plugin`
// ----------------------------------------------------------------------------
// Bản thiết kế lặp đi lặp lại đúng 5 khối: panel viền mảnh nền dốc, ô icon
// bo góc có màu riêng, KPI tile, thanh tiến độ, và hàng "nhãn — số — biến
// động". Tách ra đây để trang chủ (và các màn chuyển sau) dùng chung thay vì
// mỗi chỗ chép lại một bộ class.
//
// Mọi màu đi qua design token, KHÔNG viết cứng mã màu: đó là điều kiện để
// nền sáng/tối cùng chạy được từ một bộ mã (bản thiết kế có cả hai).
// ============================================================================

import React from 'react';
import { cn } from '@/components/p2/foundation';

/** Panel chuẩn: nền dốc trên→dưới + viền mảnh, giống mọi card trong bản gốc. */
export function Panel({
  title, subtitle, action, children, className, bodyClassName, tone,
}: {
  title?: React.ReactNode;
  subtitle?: React.ReactNode;
  action?: React.ReactNode;
  children: React.ReactNode;
  className?: string;
  bodyClassName?: string;
  tone?: 'danger';
}) {
  return (
    <section className={cn('nx-panel overflow-hidden', tone === 'danger' && 'border-danger-500/40', className)}>
      {(title || action) && (
        <header className="flex items-center gap-3 px-4 py-3 border-b border-[var(--border-color)]">
          <div className="min-w-0 flex-1">
            {title && <h2 className="text-sm font-medium text-ink truncate">{title}</h2>}
            {subtitle && <p className="text-[11px] text-ink-muted truncate mt-0.5">{subtitle}</p>}
          </div>
          {action}
        </header>
      )}
      <div className={cn('p-4', bodyClassName)}>{children}</div>
    </section>
  );
}

/** Ô icon bo góc có nền pha màu — bản gốc dùng cho KPI, hoạt động, dự án. */
export function IconTile({
  icon: Icon, hue = 'brand', size = 'md',
}: {
  icon: React.ElementType;
  hue?: 'brand' | 'success' | 'warning' | 'danger' | 'info' | 'violet';
  size?: 'sm' | 'md';
}) {
  const hues: Record<string, string> = {
    brand:   'bg-brand-50 text-brand-500',
    success: 'bg-success-50 text-success-700',
    warning: 'bg-warning-50 text-warning-700',
    danger:  'bg-danger-50 text-danger-700',
    info:    'bg-info-50 text-info-700',
    violet:  'bg-[var(--color-chart-2)]/15 text-[var(--color-chart-2)]',
  };
  return (
    <span className={cn(
      'inline-flex items-center justify-center rounded-md-custom shrink-0',
      size === 'sm' ? 'w-7 h-7' : 'w-9 h-9',
      hues[hue],
    )}>
      <Icon className={size === 'sm' ? 'w-3.5 h-3.5' : 'w-4 h-4'} />
    </span>
  );
}

/** Biến động so với kỳ trước. `null` = chưa đủ dữ liệu → hiện gạch, không hiện 0%. */
export function Delta({ pct, suffix }: { pct?: number | null; suffix?: string }) {
  if (pct === null || pct === undefined || Number.isNaN(pct)) {
    return <span className="text-[11px] text-ink-muted">—</span>;
  }
  const up = pct >= 0;
  return (
    <span className={cn('text-[11px] font-medium', up ? 'text-success-700' : 'text-danger-700')}>
      {up ? '▲' : '▼'} {Math.abs(pct).toFixed(1)}%{suffix ? ` ${suffix}` : ''}
    </span>
  );
}

/** KPI tile hàng trên cùng: ô icon bên trái, nhãn nhỏ, số lớn, biến động. */
export function KpiTile({
  icon, hue, label, value, delta, hint, loading,
}: {
  icon: React.ElementType;
  hue?: React.ComponentProps<typeof IconTile>['hue'];
  label: string;
  value: React.ReactNode;
  delta?: number | null;
  hint?: string;
  loading?: boolean;
}) {
  return (
    <div className="nx-panel flex items-center gap-3 px-4 py-3">
      <IconTile icon={icon} hue={hue} />
      <div className="min-w-0">
        <div className="text-[11px] text-ink-muted truncate">{label}</div>
        <div className="text-lg font-semibold text-ink tabular-nums truncate">
          {loading ? <span className="text-ink-muted">…</span> : value}
        </div>
        <div className="flex items-center gap-1.5">
          {delta !== undefined && <Delta pct={delta} />}
          {hint && <span className="text-[11px] text-ink-muted truncate">{hint}</span>}
        </div>
      </div>
    </div>
  );
}

/** Thanh tiến độ (Top Projects / System Alerts trong bản gốc). */
export function ProgressBar({
  pct, hue = 'brand',
}: { pct: number; hue?: 'brand' | 'success' | 'warning' | 'danger' }) {
  const bars: Record<string, string> = {
    brand: 'bg-brand-500', success: 'bg-success-500',
    warning: 'bg-warning-500', danger: 'bg-danger-500',
  };
  const safe = Math.max(0, Math.min(100, pct));
  return (
    <div className="h-1.5 w-full rounded-full bg-[var(--surface-subtle)] overflow-hidden"
         role="progressbar" aria-valuenow={Math.round(safe)} aria-valuemin={0} aria-valuemax={100}>
      <div className={cn('h-full rounded-full transition-all', bars[hue])} style={{ width: `${safe}%` }} />
    </div>
  );
}

/** Vòng tròn tiến độ — bản gốc dùng ở "Resource Utilization". */
export function GaugeRing({
  pct, label, sublabel, size = 148,
}: { pct: number; label: string; sublabel?: string; size?: number }) {
  const safe = Math.max(0, Math.min(100, pct));
  const r = size / 2 - 10;
  const circ = 2 * Math.PI * r;
  return (
    <div className="relative inline-flex items-center justify-center" style={{ width: size, height: size }}>
      <svg width={size} height={size} className="-rotate-90">
        <circle cx={size / 2} cy={size / 2} r={r} fill="none"
                stroke="var(--surface-subtle)" strokeWidth="10" />
        <circle cx={size / 2} cy={size / 2} r={r} fill="none"
                stroke="var(--brand-500)" strokeWidth="10" strokeLinecap="round"
                strokeDasharray={`${(circ * safe) / 100} ${circ}`} />
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center">
        <span className="text-2xl font-semibold text-ink tabular-nums">{Math.round(safe)}%</span>
        <span className="text-[11px] text-ink-muted">{label}</span>
        {sublabel && <span className="text-[10px] text-ink-muted">{sublabel}</span>}
      </div>
    </div>
  );
}

/** Hàng danh sách gọn: nhãn + phụ đề + phần đuôi tuỳ ý. */
export function Row({
  leading, title, subtitle, trailing, href,
}: {
  leading?: React.ReactNode;
  title: React.ReactNode;
  subtitle?: React.ReactNode;
  trailing?: React.ReactNode;
  href?: string;
}) {
  const body = (
    <div className="flex items-center gap-3 px-4 py-2.5 hover:bg-[var(--surface-muted)] transition-colors">
      {leading}
      <div className="min-w-0 flex-1">
        <div className="text-[13px] text-ink truncate">{title}</div>
        {subtitle && <div className="text-[11px] text-ink-muted truncate">{subtitle}</div>}
      </div>
      {trailing}
    </div>
  );
  return href ? <a href={href} className="block">{body}</a> : body;
}

/** Trạng thái rỗng trong panel — nói rõ vì sao trống, không để khung trắng. */
export function PanelEmpty({ children }: { children: React.ReactNode }) {
  return <p className="px-1 py-6 text-center text-[13px] text-ink-muted">{children}</p>;
}
