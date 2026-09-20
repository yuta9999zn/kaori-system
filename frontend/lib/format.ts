/**
 * Vietnamese business formatters. Single source of truth — NEVER
 * hardcode "VND" or "₫" in components.
 */

const VND = new Intl.NumberFormat('vi-VN', {
  style: 'currency',
  currency: 'VND',
  maximumFractionDigits: 0,
});

const INT = new Intl.NumberFormat('vi-VN');

const PCT = new Intl.NumberFormat('vi-VN', {
  style: 'percent',
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});

export const fmtVND = (n: number | null | undefined) =>
  n == null ? '—' : VND.format(n);

export const fmtInt = (n: number | null | undefined) =>
  n == null ? '—' : INT.format(n);

export const fmtPct = (n: number | null | undefined) =>
  n == null ? '—' : PCT.format(n);

export function fmtVNDShort(n: number | null | undefined): string {
  if (n == null) return '—';
  if (n >= 1_000_000_000) return `${(n / 1_000_000_000).toFixed(1)} tỷ ₫`;
  if (n >= 1_000_000)     return `${(n / 1_000_000).toFixed(1)} triệu ₫`;
  if (n >= 1_000)         return `${(n / 1_000).toFixed(0)} nghìn ₫`;
  return `${n} ₫`;
}

export const fmtQuotaVi = (billed: number, quota: number) =>
  `${fmtInt(billed)}/${fmtInt(quota)} bộ dữ liệu đã phân tích`;

export const RISK_VI: Record<string, string> = {
  HIGH:   'Nguy cơ cao',
  MEDIUM: 'Nguy cơ vừa',
  LOW:    'Nguy cơ thấp',
};
export const fmtRisk = (k: string) => RISK_VI[k] ?? k;

export function fmtDate(d: string | Date | null | undefined): string {
  if (!d) return '—';
  const dt = typeof d === 'string' ? new Date(d) : d;
  return dt.toLocaleDateString('vi-VN');
}

export function fmtDateTime(d: string | Date | null | undefined): string {
  if (!d) return '—';
  const dt = typeof d === 'string' ? new Date(d) : d;
  return dt.toLocaleString('vi-VN', {
    year: 'numeric', month: '2-digit', day: '2-digit',
    hour: '2-digit', minute: '2-digit',
  });
}

/**
 * W6 — format giá trị trên TRỤC biểu đồ.
 *
 * Trục khác ô bảng: chỗ hẹp, nhiều nhãn cạnh nhau, nên tiền phải rút gọn
 * ("25 triệu ₫") chứ không in đủ chữ số. `unit` do backend gửi kèm khối
 * biểu đồ (meta.y_unit) — suy từ TÊN cột ở `column_picker.measure_unit`,
 * không đoán theo khoảng giá trị.
 */
export type AxisUnit = 'vnd' | 'count' | 'ratio' | 'percent' | 'date' | 'plain';

export function fmtAxis(v: unknown, unit?: string): string {
  if (v == null || v === '') return '';
  if (typeof v === 'string' && isNaN(Number(v))) return v;
  const n = Number(v);
  if (!Number.isFinite(n)) return String(v);

  switch (unit) {
    case 'vnd':
      return fmtVNDShort(n);
    case 'count':
      return fmtInt(n);
    case 'ratio':
    case 'percent':
      // Hệ số tương quan chạy -1..1, tỉ lệ giữ 0..1 — cả hai đọc theo %.
      return `${(n * 100).toFixed(0)}%`;
    default:
      return Math.abs(n) >= 1_000_000
        ? `${(n / 1_000_000).toFixed(1)}tr`
        : Math.abs(n) >= 1_000
          ? `${(n / 1_000).toFixed(0)}k`
          : INT.format(n);
  }
}

/** Giá trị đầy đủ cho tooltip — ở đây có chỗ nên không rút gọn. */
export function fmtTooltip(v: unknown, unit?: string): string {
  if (v == null || v === '') return '—';
  if (typeof v === 'string' && isNaN(Number(v))) return v;
  const n = Number(v);
  if (!Number.isFinite(n)) return String(v);
  switch (unit) {
    case 'vnd':   return fmtVND(n);
    case 'count': return fmtInt(n);
    case 'ratio':
    case 'percent': return `${(n * 100).toFixed(1)}%`;
    default:      return INT.format(n);
  }
}
