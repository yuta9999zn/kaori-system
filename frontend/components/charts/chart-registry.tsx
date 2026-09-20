"use client";

/**
 * Chart registry — 15 kinds, 8 data shapes, recharts renderers.
 * Import FlexibleChart (not this file directly) in product code.
 */

import {
  BarChart, Bar,
  LineChart, Line,
  AreaChart, Area,
  PieChart, Pie, Cell,
  ScatterChart, Scatter,
  RadarChart, Radar, PolarGrid, PolarAngleAxis, PolarRadiusAxis,
  Treemap,
  XAxis, YAxis, CartesianGrid, Tooltip, Legend,
  ResponsiveContainer,
} from "recharts";
import { ReactNode } from "react";
import { useT } from "@/lib/i18n/provider";
import { fmtAxis, fmtTooltip } from "@/lib/format";

// ── Types ─────────────────────────────────────────────────────────────────────

export type ChartKind =
  | "bar" | "horizontal_bar" | "stacked_bar"
  | "line" | "area"
  | "pie" | "donut"
  | "scatter" | "bubble"
  | "heatmap"
  | "treemap"
  | "radar"
  | "funnel"
  | "histogram"
  | "gauge";

export type DataShape =
  | "categorical_count"
  | "percentage_breakdown"
  | "time_series"
  | "scatter_2d"
  | "ranked_list"
  | "multi_dimensional"
  | "funnel_stages"
  | "single_value";

/**
 * W6 — hợp đồng TRỤC giữa backend và biểu đồ.
 *
 * Trước W6 renderer tự đoán trục bằng `firstStringKey`/`firstNumericKey`,
 * tức là theo THỨ TỰ KHOÁ của object — đúng lớp lỗi `num_cols[0]` mà W1
 * đã diệt ở backend, chỉ là sống tiếp ở frontend. `meta` do backend gửi
 * (`column_picker.axis_meta`) nói thẳng khoá nào là trục nào, tên trục
 * đọc được, và đơn vị để format. Còn `firstStringKey` chỉ là lưới an
 * toàn cho khối cũ chưa có meta.
 */
export interface ChartAxisMeta {
  x_axis?: string;        // tên trường trong data cho trục hoành
  y_axis?: string;        // tên trường trong data cho trục tung
  value?: string;         // heatmap: trường giá trị ô
  x_label?: string;       // nhãn hiển thị trục hoành
  y_label?: string;       // nhãn hiển thị trục tung
  x_unit?: string;        // 'vnd' | 'count' | 'ratio' | 'date' | 'plain'
  y_unit?: string;
  value_format?: string;
}

export interface ChartBlock {
  id: string;
  type: "chart" | "stats_card" | "narrative";
  title?: string;
  data_shape?: DataShape;
  default_chart?: ChartKind;
  data?: Record<string, unknown>[];
  meta?: ChartAxisMeta;
  text?: string;                   // for narrative blocks
  provider?: string;               // "qwen" | "claude"
}

export interface ChartMeta {
  label: string;
  description: string;
}

// ── Colors ────────────────────────────────────────────────────────────────────

/** Dải màu biểu đồ — lấy từ token NEXUS nên đổi theme là đổi theo.
 *  Recharts nhận chuỗi màu CSS nên `var(--…)` dùng thẳng được. */
export const CHART_COLORS = [
  "var(--color-chart-1)", "var(--color-chart-2)", "var(--color-chart-3)",
  "var(--color-chart-4)", "var(--color-chart-5)", "var(--color-chart-6)",
  "var(--color-info-500)",
];

// ── Registry metadata ─────────────────────────────────────────────────────────

export const CHART_META: Record<ChartKind, ChartMeta> = {
  bar:            { label: "Cột dọc",       description: "So sánh các nhóm" },
  horizontal_bar: { label: "Cột ngang",     description: "Xếp hạng, tên dài" },
  stacked_bar:    { label: "Cột xếp chồng", description: "Nhóm + thành phần" },
  line:           { label: "Đường",         description: "Xu hướng thời gian" },
  area:           { label: "Miền",          description: "Đường + nhấn volume" },
  pie:            { label: "Bánh tròn",     description: "Tỷ trọng ≤5 nhóm" },
  donut:          { label: "Donut",         description: "Pie có lỗ + total" },
  scatter:        { label: "Phân tán",      description: "Tương quan 2 biến" },
  bubble:         { label: "Bong bóng",     description: "Phân tán + kích thước" },
  heatmap:        { label: "Heatmap",       description: "Ma trận cường độ" },
  treemap:        { label: "Treemap",       description: "Tỷ trọng dạng ô" },
  radar:          { label: "Radar",         description: "So sánh đa chiều" },
  funnel:         { label: "Phễu",          description: "Chuyển đổi theo bước" },
  histogram:      { label: "Histogram",     description: "Phân phối tần suất" },
  gauge:          { label: "Đồng hồ",       description: "Một giá trị / target" },
};

// ── Compatibility matrix ──────────────────────────────────────────────────────

export const COMPATIBLE_CHARTS: Record<DataShape, ChartKind[]> = {
  categorical_count:    ["bar", "horizontal_bar", "pie", "donut", "treemap", "histogram"],
  percentage_breakdown: ["donut", "pie", "bar", "treemap", "stacked_bar"],
  time_series:          ["line", "area", "bar", "stacked_bar"],
  scatter_2d:           ["scatter", "bubble", "heatmap"],
  ranked_list:          ["horizontal_bar", "bar", "treemap", "funnel"],
  multi_dimensional:    ["radar", "scatter", "bubble"],
  funnel_stages:        ["funnel", "bar", "horizontal_bar"],
  single_value:         ["gauge"],
};

// ── Smart default ─────────────────────────────────────────────────────────────

export function smartDefault(data: unknown[], shape: DataShape): ChartKind {
  const n = data.length;
  if (shape === "categorical_count")    return n > 8 ? "horizontal_bar" : "bar";
  if (shape === "percentage_breakdown") return n <= 5 ? "donut" : "treemap";
  if (shape === "time_series")          return n > 30 ? "area" : "line";
  if (shape === "ranked_list")          return "horizontal_bar";
  if (shape === "multi_dimensional")    return "radar";
  if (shape === "funnel_stages")        return "funnel";
  if (shape === "single_value")         return "gauge";
  return COMPATIBLE_CHARTS[shape][0];
}

// ── Helpers ───────────────────────────────────────────────────────────────────

function firstStringKey(row: Record<string, unknown>): string {
  return Object.entries(row).find(([, v]) => typeof v === "string")?.[0] ?? Object.keys(row)[0];
}

function firstNumericKey(row: Record<string, unknown>, exclude: string[] = []): string {
  return (
    Object.entries(row).find(
      ([k, v]) => !exclude.includes(k) && (typeof v === "number" || !isNaN(Number(v)))
    )?.[0] ?? Object.keys(row)[1] ?? Object.keys(row)[0]
  );
}

const H = 300; // standard chart height
// Chừa chỗ cho nhãn trục — không nới lề thì chữ bị cắt mất.
const AXIS_MARGIN = { top: 8, right: 16, bottom: 22, left: 12 };

/** Trục đã giải quyết cho một khối: khoá lấy dữ liệu + nhãn + đơn vị. */
interface Axes {
  xKey: string; yKey: string;
  xLabel?: string; yLabel?: string;
  xUnit?: string; yUnit?: string;
}

/**
 * Ưu tiên `meta` do backend gửi; chỉ đoán khi khối chưa có meta.
 * `fallbackX`/`fallbackY` cho renderer đã có quy ước riêng (scatter dùng
 * x/y, time series dùng date/value).
 */
function resolveAxes(
  row: Record<string, unknown> | undefined,
  meta?: ChartAxisMeta,
  fallbackX?: string,
  fallbackY?: string,
): Axes {
  const hasX = meta?.x_axis && row && meta.x_axis in row;
  const hasY = meta?.y_axis && row && meta.y_axis in row;
  const xKey = (hasX ? meta!.x_axis! : undefined)
    ?? (fallbackX && row && fallbackX in row ? fallbackX : undefined)
    ?? (row ? firstStringKey(row) : "x");
  const yKey = (hasY ? meta!.y_axis! : undefined)
    ?? (fallbackY && row && fallbackY in row ? fallbackY : undefined)
    ?? (row ? firstNumericKey(row, [xKey]) : "y");
  return {
    xKey, yKey,
    xLabel: meta?.x_label, yLabel: meta?.y_label,
    xUnit: meta?.x_unit, yUnit: meta?.y_unit,
  };
}

/** Nhãn trục dưới — recharts nhận object `label`. */
function xLabelProp(a: Axes) {
  return a.xLabel
    ? { value: a.xLabel, position: "insideBottom" as const, offset: -14,
        style: { fontSize: 11, fill: "var(--color-ink-muted)" } }
    : undefined;
}

/** Nhãn trục trái, xoay dọc. */
function yLabelProp(a: Axes) {
  return a.yLabel
    ? { value: a.yLabel, angle: -90, position: "insideLeft" as const,
        style: { fontSize: 11, fill: "var(--color-ink-muted)",
                 textAnchor: "middle" as const } }
    : undefined;
}

/** Tooltip hiện giá trị đầy đủ + đúng đơn vị, thay vì số trần. */
function tooltipFormatter(a: Axes) {
  return (value: unknown, name: unknown) =>
    [fmtTooltip(value, a.yUnit), a.yLabel || String(name)] as [string, string];
}

/** Điểm cực đoan do backend đánh dấu (W7) — tô khác để mắt bắt được ngay. */
function hasOutlierFlag(data: Record<string, unknown>[]): boolean {
  return data.length > 0 && "is_outlier" in data[0];
}

// Mixed-magnitude guard: when a bar chart compares metrics whose values span
// >100× (e.g. unit_price 25M next to age 30 / quantity 5), a linear axis makes
// the small bars invisible. Switch that axis to a log scale so every metric is
// readable. Only valid when ALL plotted values are strictly positive (log of
// 0/negative is undefined) — otherwise keep linear.
export function spansLargeMagnitude(values: number[]): boolean {
  const v = values.filter((x) => Number.isFinite(x));
  if (v.length < 2 || v.some((x) => x <= 0)) return false;
  return Math.max(...v) / Math.min(...v) > 100;
}

function barValues(data: Record<string, unknown>[], valueKey: string): number[] {
  return data.map((d) => Number(d[valueKey]));
}

// ── Renderers ─────────────────────────────────────────────────────────────────

function RBar({ data, stacked, meta }: {
  data: Record<string, unknown>[]; stacked?: boolean; meta?: ChartAxisMeta;
}) {
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta);
  const useLog = !stacked && spansLargeMagnitude(barValues(data, a.yKey));
  return (
    <ResponsiveContainer width="100%" height={H}>
      <BarChart data={data} margin={AXIS_MARGIN}>
        <CartesianGrid strokeDasharray="3 3" stroke="var(--color-subtle)" />
        <XAxis dataKey={a.xKey} tick={{ fontSize: 11 }} label={xLabelProp(a)} />
        <YAxis tick={{ fontSize: 11 }} label={yLabelProp(a)}
          tickFormatter={(v) => fmtAxis(v, a.yUnit)}
          scale={useLog ? "log" : "auto"}
          domain={useLog ? ["auto", "auto"] : undefined}
          allowDataOverflow={useLog} />
        <Tooltip formatter={tooltipFormatter(a)} />
        <Bar dataKey={a.yKey} stackId={stacked ? "a" : undefined}
          fill={CHART_COLORS[0]} radius={[3, 3, 0, 0]} />
      </BarChart>
    </ResponsiveContainer>
  );
}

function RHorizontalBar({ data, meta }: {
  data: Record<string, unknown>[]; meta?: ChartAxisMeta;
}) {
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta);
  const dynH = Math.max(H, data.length * 28);
  const useLog = spansLargeMagnitude(barValues(data, a.yKey));
  return (
    <ResponsiveContainer width="100%" height={dynH}>
      <BarChart data={data} layout="vertical" margin={AXIS_MARGIN}>
        <CartesianGrid strokeDasharray="3 3" stroke="var(--color-subtle)" />
        {/* Cột ngang: giá trị nằm trên trục HOÀNH, nên nhãn trục tung của
            meta (tên đại lượng) đi xuống dưới cùng với formatter. */}
        <XAxis type="number" tick={{ fontSize: 11 }}
          tickFormatter={(v) => fmtAxis(v, a.yUnit)}
          label={a.yLabel ? { value: a.yLabel, position: "insideBottom",
            offset: -14, style: { fontSize: 11, fill: "var(--color-ink-muted)" } } : undefined}
          scale={useLog ? "log" : "auto"}
          domain={useLog ? ["auto", "auto"] : undefined}
          allowDataOverflow={useLog} />
        <YAxis type="category" dataKey={a.xKey} tick={{ fontSize: 11 }} width={120} />
        <Tooltip formatter={tooltipFormatter(a)} />
        <Bar dataKey={a.yKey} fill={CHART_COLORS[0]} radius={[0, 3, 3, 0]} />
      </BarChart>
    </ResponsiveContainer>
  );
}

/** Chấm tô đỏ cho kỳ bị đánh dấu cực đoan (W7). */
function outlierDot(props: Record<string, unknown>) {
  const { cx, cy, payload, index } = props as {
    cx?: number; cy?: number; payload?: Record<string, unknown>; index?: number;
  };
  if (!payload?.is_outlier || cx == null || cy == null) {
    return <g key={`d-${index}`} />;
  }
  return (
    <circle key={`d-${index}`} cx={cx} cy={cy} r={4}
      fill="var(--color-danger-500, #C24747)" stroke="var(--color-surface)" strokeWidth={1.5} />
  );
}

function RLine({ data, meta }: {
  data: Record<string, unknown>[]; meta?: ChartAxisMeta;
}) {
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta, "date", "value");
  const marked = hasOutlierFlag(data);
  return (
    <ResponsiveContainer width="100%" height={H}>
      <LineChart data={data} margin={AXIS_MARGIN}>
        <CartesianGrid strokeDasharray="3 3" stroke="var(--color-subtle)" />
        <XAxis dataKey={a.xKey} tick={{ fontSize: 11 }} label={xLabelProp(a)} />
        <YAxis tick={{ fontSize: 11 }} label={yLabelProp(a)}
          tickFormatter={(v) => fmtAxis(v, a.yUnit)} />
        <Tooltip formatter={tooltipFormatter(a)} />
        <Line type="monotone" dataKey={a.yKey} stroke={CHART_COLORS[0]}
          strokeWidth={2} dot={marked ? outlierDot : false} />
      </LineChart>
    </ResponsiveContainer>
  );
}

function RArea({ data, meta }: {
  data: Record<string, unknown>[]; meta?: ChartAxisMeta;
}) {
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta, "date", "value");
  const marked = hasOutlierFlag(data);
  return (
    <ResponsiveContainer width="100%" height={H}>
      <AreaChart data={data} margin={AXIS_MARGIN}>
        <CartesianGrid strokeDasharray="3 3" stroke="var(--color-subtle)" />
        <XAxis dataKey={a.xKey} tick={{ fontSize: 11 }} label={xLabelProp(a)} />
        <YAxis tick={{ fontSize: 11 }} label={yLabelProp(a)}
          tickFormatter={(v) => fmtAxis(v, a.yUnit)} />
        <Tooltip formatter={tooltipFormatter(a)} />
        <defs>
          <linearGradient id="grad0" x1="0" y1="0" x2="0" y2="1">
            <stop offset="5%" stopColor={CHART_COLORS[0]} stopOpacity={0.3} />
            <stop offset="95%" stopColor={CHART_COLORS[0]} stopOpacity={0} />
          </linearGradient>
        </defs>
        <Area type="monotone" dataKey={a.yKey} stroke={CHART_COLORS[0]}
          fill="url(#grad0)" strokeWidth={2} dot={marked ? outlierDot : false} />
      </AreaChart>
    </ResponsiveContainer>
  );
}

function RPie({ data, inner, meta }: {
  data: Record<string, unknown>[]; inner?: boolean; meta?: ChartAxisMeta;
}) {
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta);
  const nameKey = a.xKey;
  const valKey  = a.yKey;
  const centreText = inner
    ? fmtAxis(data.reduce((s, r) => s + Number(r[valKey] ?? 0), 0), a.yUnit)
    : undefined;
  return (
    <ResponsiveContainer width="100%" height={H}>
      <PieChart>
        {inner && centreText && (
          <text x="50%" y="50%" textAnchor="middle" dominantBaseline="middle"
            style={{ fontSize: 16, fontWeight: 600, fill: "#374151" }}>
            {centreText}
          </text>
        )}
        <Pie
          data={data}
          cx="50%" cy="50%"
          innerRadius={inner ? 68 : 0}
          outerRadius={110}
          dataKey={valKey}
          nameKey={nameKey}
          label={({ name, percent }) => {
  if (!percent) return "";
  return percent > 0.04
    ? `${name} ${(percent * 100).toFixed(0)}%`
    : "";
}}
          labelLine={false}
        >
          {data.map((_, i) => (
            <Cell key={i} fill={CHART_COLORS[i % CHART_COLORS.length]} />
          ))}
        </Pie>
        <Tooltip formatter={(v: unknown, n: unknown) =>
          [fmtTooltip(v, a.yUnit), String(n)] as [string, string]} />
        <Legend />
      </PieChart>
    </ResponsiveContainer>
  );
}

function RScatter({ data, meta }: {
  data: Record<string, unknown>[]; meta?: ChartAxisMeta;
}) {
  const t = useT();
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta, "x", "y");
  // Scatter có hai trục số khác đơn vị nhau (vd: doanh thu vs số lần
  // mua), nên tooltip phải format theo ĐÚNG trục của từng giá trị —
  // dùng chung một đơn vị là ghi "₫" lên cả số lần mua.
  const scatterTooltip = (value: unknown, name: unknown) => {
    const key = String(name);
    const unit = key === a.yKey ? a.yUnit : key === a.xKey ? a.xUnit : undefined;
    const label = key === a.yKey ? (a.yLabel ?? key)
      : key === a.xKey ? (a.xLabel ?? key) : key;
    return [fmtTooltip(value, unit), label] as [string, string];
  };
  const clusters = data[0]["cluster"] !== undefined
    ? [...new Set(data.map((r) => String(r["cluster"])))]
    : null;

  if (clusters) {
    return (
      <ResponsiveContainer width="100%" height={H}>
        <ScatterChart margin={AXIS_MARGIN}>
          <CartesianGrid strokeDasharray="3 3" stroke="var(--color-subtle)" />
          <XAxis type="number" dataKey={a.xKey} name={a.xLabel ?? a.xKey}
            tick={{ fontSize: 11 }} label={xLabelProp(a)}
            tickFormatter={(v) => fmtAxis(v, a.xUnit)} />
          <YAxis type="number" dataKey={a.yKey} name={a.yLabel ?? a.yKey}
            tick={{ fontSize: 11 }} label={yLabelProp(a)}
            tickFormatter={(v) => fmtAxis(v, a.yUnit)} />
          <Tooltip cursor={{ strokeDasharray: "3 3" }} formatter={scatterTooltip} />
          <Legend />
          {clusters.map((cl, i) => (
            <Scatter
              key={cl}
              name={t('chartsChartRegistry.groupLabel', { cluster: cl })}
              data={data.filter((r) => String(r["cluster"]) === cl)}
              fill={CHART_COLORS[i % CHART_COLORS.length]}
            />
          ))}
        </ScatterChart>
      </ResponsiveContainer>
    );
  }

  return (
    <ResponsiveContainer width="100%" height={H}>
      <ScatterChart margin={AXIS_MARGIN}>
        <CartesianGrid strokeDasharray="3 3" stroke="var(--color-subtle)" />
        <XAxis type="number" dataKey={a.xKey} name={a.xLabel ?? a.xKey}
          tick={{ fontSize: 11 }} label={xLabelProp(a)}
          tickFormatter={(v) => fmtAxis(v, a.xUnit)} />
        <YAxis type="number" dataKey={a.yKey} name={a.yLabel ?? a.yKey}
          tick={{ fontSize: 11 }} label={yLabelProp(a)}
          tickFormatter={(v) => fmtAxis(v, a.yUnit)} />
        <Tooltip cursor={{ strokeDasharray: "3 3" }} formatter={scatterTooltip} />
        <Scatter data={data} fill={CHART_COLORS[0]} />
      </ScatterChart>
    </ResponsiveContainer>
  );
}

function RBubble({ data, meta }: { data: Record<string, unknown>[]; meta?: ChartAxisMeta }) {
  const a = resolveAxes(data[0], meta, "x", "y");
  if (!data.length) return <Empty />;
  const zKey = Object.keys(data[0]).find(
    (k) => !["x", "y", "cluster"].includes(k) && typeof data[0][k] === "number"
  ) ?? "x";
  return (
    <ResponsiveContainer width="100%" height={H}>
      <ScatterChart>
        <CartesianGrid strokeDasharray="3 3" stroke="var(--color-subtle)" />
        <XAxis type="number" dataKey="x" tick={{ fontSize: 11 }} />
        <YAxis type="number" dataKey="y" tick={{ fontSize: 11 }} />
        <Tooltip />
        <Scatter data={data} fill={CHART_COLORS[0]}>
          {data.map((row, i) => (
            <Cell
              key={i}
              fill={CHART_COLORS[i % CHART_COLORS.length]}
            />
          ))}
        </Scatter>
      </ScatterChart>
    </ResponsiveContainer>
  );
}

function RHeatmap({
  data,
  meta,
}: {
  data: Record<string, unknown>[];
  meta?: ChartAxisMeta;
}) {
  if (!data.length) return <Empty />;
  const rowKey = meta?.y_axis ?? "cohort";
  const colKey = meta?.x_axis ?? "period";
  const valKey = meta?.value  ?? "retention";
  // Ma trận tương quan chạy -1..1 (âm là nghịch biến); cohort chạy 0..1.
  const signed = meta?.value_format === "signed_ratio";

  const rows = [...new Set(data.map((d) => String(d[rowKey])))];
  const cols = [...new Set(data.map((d) => String(d[colKey])))].sort((a, b) => {
    const na = Number(a), nb = Number(b);
    return Number.isFinite(na) && Number.isFinite(nb) ? na - nb : a.localeCompare(b);
  });
  // Cohort đánh số kỳ nên đọc là "M0/M1/…"; ma trận tương quan thì tiêu
  // đề cột là TÊN CỘT, thêm "M" vào là ra "MDoanh thu".
  const numericCols = cols.every((c) => Number.isFinite(Number(c)));

  const lookup: Record<string, number> = {};
  data.forEach((d) => {
    lookup[`${d[rowKey]}__${d[colKey]}`] = Number(d[valKey] ?? 0);
  });

  const toColor = (v: number) => {
    // Với thang có dấu, -1 → đỏ, 0 → giữa, +1 → xanh; đưa về 0..1 trước.
    const pct = signed
      ? Math.min(1, Math.max(0, (v + 1) / 2))
      : Math.min(1, Math.max(0, v));
    const r = Math.round(194 + (71 - 194) * pct);   // #C24747 → #477FC2
    const g = Math.round(103 + (127 - 103) * pct);
    const b = Math.round(99  + (194 - 99)  * pct);
    return `rgb(${r},${g},${b})`;
  };

  return (
    <div className="overflow-x-auto">
      <table className="text-xs border-collapse">
        <thead>
          <tr>
            <th className="p-1.5 text-left text-ink-muted font-medium">
              {meta?.y_label ?? rowKey}
            </th>
            {cols.map((c) => (
              <th key={c} className="p-1.5 text-center text-ink-muted font-medium min-w-[48px]">
                {numericCols ? `M${c}` : c}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={row}>
              <td className="p-1.5 font-medium text-ink-muted whitespace-nowrap">{row}</td>
              {cols.map((col) => {
                const v = lookup[`${row}__${col}`] ?? 0;
                return (
                  <td
                    key={col}
                    className="p-1.5 text-center rounded text-white font-medium"
                    style={{ backgroundColor: toColor(v) }}
                  >
                    {/* Thang có dấu: 0 và số ÂM đều là giá trị thật, gạch
                        nối chỉ dành cho ô thiếu dữ liệu. */}
                    {signed
                      ? (Number.isFinite(v) ? v.toFixed(2) : "—")
                      : (v > 0 ? `${(v * 100).toFixed(0)}%` : "—")}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function RTreemap({ data, meta }: { data: Record<string, unknown>[]; meta?: ChartAxisMeta }) {
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta);
  const nameKey = a.xKey;
  const valueKey = a.yKey;

  const normalized = data.map((r, i) => ({
    name: String(r[nameKey] ?? `Item ${i}`),
    value: Number(r[valueKey] ?? 0),
    fill: CHART_COLORS[i % CHART_COLORS.length],
  }));

  return (
    <ResponsiveContainer width="100%" height={H}>
      <Treemap
        data={normalized}
        dataKey="value"
        nameKey="name"
        aspectRatio={4 / 3}
        stroke="#fff"
        content={({ x, y, width, height, name, fill }: Record<string, unknown>) => {
          const px = Number(x), py = Number(y), pw = Number(width), ph = Number(height);
          return (
            <g>
              <rect x={px} y={py} width={pw} height={ph}
                style={{ fill: fill as string, stroke: "#fff", strokeWidth: 2 }} />
              {pw > 40 && ph > 20 && (
                <text x={px + pw / 2} y={py + ph / 2}
                  textAnchor="middle" dominantBaseline="middle"
                  style={{ fontSize: 11, fill: "#fff", fontWeight: 500 }}>
                  {String(name)}
                </text>
              )}
            </g>
          );
        }}
      />
    </ResponsiveContainer>
  );
}

function RRadar({ data, meta }: { data: Record<string, unknown>[]; meta?: ChartAxisMeta }) {
  if (!data.length) return <Empty />;
  const labelKey = resolveAxes(data[0], meta).xKey;
  const numKeys = Object.keys(data[0]).filter(
    (k) => k !== labelKey && !isNaN(Number(data[0][k]))
  );
  if (!numKeys.length) return <RBar data={data} meta={meta} />;

  // Pivot: subjects = numeric columns, series = label values
  const subjects = numKeys.map((k) => {
    const entry: Record<string, unknown> = { subject: k };
    data.forEach((row) => {
      entry[String(row[labelKey])] = Number(row[k] ?? 0);
    });
    return entry;
  });

  const seriesKeys = data.map((r) => String(r[labelKey]));

  return (
    <ResponsiveContainer width="100%" height={H}>
      <RadarChart data={subjects}>
        <PolarGrid />
        <PolarAngleAxis dataKey="subject" tick={{ fontSize: 11 }} />
        <PolarRadiusAxis tick={{ fontSize: 10 }} />
        {seriesKeys.map((k, i) => (
          <Radar
            key={k}
            name={k}
            dataKey={k}
            stroke={CHART_COLORS[i % CHART_COLORS.length]}
            fill={CHART_COLORS[i % CHART_COLORS.length]}
            fillOpacity={0.25}
          />
        ))}
        <Legend />
        <Tooltip />
      </RadarChart>
    </ResponsiveContainer>
  );
}

function RFunnel({ data, meta }: { data: Record<string, unknown>[]; meta?: ChartAxisMeta }) {
  // Render as horizontal_bar — recharts FunnelChart API varies across versions
  if (!data.length) return <Empty />;
  const a = resolveAxes(data[0], meta);
  const nameKey = a.xKey;
  const valueKey = a.yKey;
  const max = Math.max(...data.map((r) => Number(r[valueKey] ?? 0)));

  return (
    <div className="space-y-2 py-2">
      {data.map((row, i) => {
        const val = Number(row[valueKey] ?? 0);
        const pct = max > 0 ? val / max : 0;
        return (
          <div key={i} className="flex items-center gap-3">
            <span className="text-xs text-ink-muted w-36 truncate text-right">
              {String(row[nameKey])}
            </span>
            <div className="flex-1 bg-muted rounded-full h-6 overflow-hidden">
              <div
                className="h-6 rounded-full flex items-center justify-end pr-2 transition-all"
                style={{
                  width: `${pct * 100}%`,
                  backgroundColor: CHART_COLORS[i % CHART_COLORS.length],
                }}
              >
                <span className="text-xs text-white font-medium">
                  {fmtAxis(val, a.yUnit)}
                </span>
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}

function RHistogram({ data, meta }: { data: Record<string, unknown>[]; meta?: ChartAxisMeta }) {
  // Data already bucketed by backend: [{label, count}]
  return <RBar data={data} meta={meta} />;
}

function RGauge({ data, meta }: { data: Record<string, unknown>[]; meta?: ChartAxisMeta }) {
  if (!data.length) return <Empty />;
  const single = data[0];
  const a = resolveAxes(single, meta);
  const valKey = meta?.y_axis && meta.y_axis in single ? meta.y_axis : firstNumericKey(single);
  const val  = Number(single[valKey] ?? 0);
  const max = Number((single["max"] ?? single["target"] ?? (val * 1.5)) || 100);
  const pct  = Math.min(1, val / (max || 1));
  const label = String(single[firstStringKey(single)] ?? valKey);

  return (
    <div className="flex flex-col items-center justify-center py-8 gap-4">
      <div className="text-3xl font-bold text-ink">
        {fmtAxis(val, a.yUnit)}
      </div>
      <div className="text-sm text-ink-muted">{a.yLabel ?? label}</div>
      <div className="w-48 bg-muted rounded-full h-3">
        <div
          className="h-3 rounded-full"
          style={{
            width: `${pct * 100}%`,
            backgroundColor: pct > 0.75 ? CHART_COLORS[0] : pct > 0.4 ? CHART_COLORS[1] : CHART_COLORS[3],
          }}
        />
      </div>
      <div className="text-xs text-ink-muted">{(pct * 100).toFixed(0)}% của {fmtAxis(max, a.yUnit)}</div>
    </div>
  );
}

function Empty() {
  const t = useT();
  return (
    <div className="flex items-center justify-center h-32 text-ink-muted text-sm">
      {t('chartsChartRegistry.noData')}
    </div>
  );
}

// ── Dispatch ──────────────────────────────────────────────────────────────────

export function renderChart(
  kind: ChartKind,
  data: Record<string, unknown>[],
  meta?: ChartAxisMeta
): ReactNode {
  switch (kind) {
    case "bar":            return <RBar data={data} meta={meta} />;
    case "horizontal_bar": return <RHorizontalBar data={data} meta={meta} />;
    case "stacked_bar":    return <RBar data={data} stacked meta={meta} />;
    case "line":           return <RLine data={data} meta={meta} />;
    case "area":           return <RArea data={data} meta={meta} />;
    case "pie":            return <RPie data={data} meta={meta} />;
    case "donut":          return <RPie data={data} inner meta={meta} />;
    case "scatter":        return <RScatter data={data} meta={meta} />;
    case "bubble":         return <RBubble data={data} meta={meta} />;
    case "heatmap":        return <RHeatmap data={data} meta={meta} />;
    case "treemap":        return <RTreemap data={data} meta={meta} />;
    case "radar":          return <RRadar data={data} meta={meta} />;
    case "funnel":         return <RFunnel data={data} meta={meta} />;
    case "histogram":      return <RHistogram data={data} meta={meta} />;
    case "gauge":          return <RGauge data={data} meta={meta} />;
  }
}
