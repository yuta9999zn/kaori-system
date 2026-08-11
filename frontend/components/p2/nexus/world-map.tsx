'use client';

// ============================================================================
// Bản đồ thế giới dạng lưới chấm — vẽ bằng SVG, không dùng ảnh bitmap.
// ----------------------------------------------------------------------------
// Vì sao không dùng ảnh map.png của bộ thiết kế:
//   1. Ảnh đó IN CỨNG một chú thích giả ("New York, US — Active Users 2,847").
//      Số bịa nằm trong ảnh thì không lớp kiểm chứng nào của hệ thống chạm
//      tới được, mà người dùng vẫn đọc nó như số thật.
//   2. Ảnh có hai bản sáng/tối riêng, chọn bằng `prefers-color-scheme` là
//      theo cài đặt HỆ ĐIỀU HÀNH — trong khi app tự quyết theme qua
//      data-theme. Máy để chế độ sáng mà app đang tối thì lòi ra một mảng
//      trắng giữa nền navy.
// Vẽ bằng SVG thì màu đi qua token, đổi theme là đổi theo, và không có chữ
// nào không kiểm chứng được.
//
// Lưới chấm là phép chiếu equirectangular thô 60x28 ô: cột 0 = 180°T,
// cột 59 = 180°Đ; hàng 0 ≈ 72°B, hàng 27 ≈ -50°N. Đủ để nhận ra hình dạng
// các châu lục ở kích thước một panel dashboard — không dùng để định vị.
// ============================================================================

import React from 'react';

/** Dải ô là đất liền: [hàng, cột đầu, cột cuối]. */
const LAND: Array<[number, number, number]> = [
  [0, 14, 24], [0, 28, 31], [0, 36, 56],
  [1, 8, 12], [1, 13, 25], [1, 28, 32], [1, 33, 36], [1, 37, 57],
  [2, 8, 25], [2, 28, 32], [2, 33, 57],
  [3, 10, 25], [3, 31, 31], [3, 33, 57],
  [4, 9, 24], [4, 31, 40], [4, 41, 57],
  [5, 9, 23], [5, 31, 40], [5, 41, 56],
  [6, 9, 23], [6, 31, 39], [6, 41, 55],
  [7, 9, 23], [7, 31, 38], [7, 40, 55], [7, 56, 56],
  [8, 10, 22], [8, 31, 38], [8, 39, 54], [8, 56, 56],
  [9, 11, 17], [9, 30, 38], [9, 39, 50], [9, 50, 55],
  [10, 12, 16], [10, 29, 38], [10, 44, 47], [10, 50, 54],
  [11, 14, 17], [11, 28, 38], [11, 44, 47], [11, 50, 53],
  [12, 16, 19], [12, 27, 39], [12, 44, 47], [12, 50, 53],
  [13, 18, 21], [13, 27, 40], [13, 45, 46], [13, 51, 53],
  [14, 18, 23], [14, 28, 41], [14, 52, 54],
  [15, 18, 24], [15, 29, 40], [15, 51, 55],
  [16, 19, 25], [16, 30, 39], [16, 51, 56],
  [17, 19, 26], [17, 30, 38], [17, 52, 56],
  [18, 19, 26], [18, 30, 37], [18, 56, 56],
  [19, 19, 26], [19, 30, 37], [19, 53, 58],
  [20, 20, 26], [20, 30, 36], [20, 52, 58],
  [21, 20, 25], [21, 31, 36], [21, 52, 58],
  [22, 20, 24], [22, 32, 35], [22, 53, 57],
  [23, 20, 23], [23, 32, 34], [23, 54, 56], [23, 59, 59],
  [24, 20, 23], [24, 34, 34], [24, 59, 59],
  [25, 20, 22], [25, 59, 59],
  [26, 21, 21],
  [27, 21, 21],
];

const COLS = 60;
const ROWS = 28;

export interface MapMarker {
  slug: string;
  label: string;
  x_pct: number;
  y_pct: number;
  emphasis?: boolean;
}

export function WorldDotMap({
  markers = [], height = 248,
}: { markers?: MapMarker[]; height?: number }) {
  const cells: Array<{ x: number; y: number }> = [];
  for (const [row, from, to] of LAND) {
    for (let col = from; col <= to; col++) {
      cells.push({ x: (col / (COLS - 1)) * 100, y: (row / (ROWS - 1)) * 100 });
    }
  }

  // Cung nối giữa các điểm đánh dấu — nét nhận dạng của bản thiết kế. Chỉ là
  // trang trí nên vẽ mờ, không mang thông tin nào ngoài "các vùng có liên hệ".
  const arcs = markers.slice(0, -1).map((m, i) => {
    const n = markers[i + 1];
    const [x1, y1] = [m.x_pct, m.y_pct];
    const [x2, y2] = [n.x_pct, n.y_pct];
    const cx = (x1 + x2) / 2;
    const cy = Math.min(y1, y2) - 14;   // vồng lên trên
    return `M${x1},${y1} Q${cx},${cy} ${x2},${y2}`;
  });

  return (
    <div className="relative w-full" style={{ height }}>
      <svg viewBox="0 0 100 100" preserveAspectRatio="none"
           className="w-full h-full" aria-hidden="true">
        {cells.map((c, i) => (
          // Ô vuông nhỏ thay vì hình tròn: khung nhìn bị kéo giãn không đều
          // (preserveAspectRatio="none") nên hình tròn sẽ méo thành bầu dục,
          // còn ô vuông kéo giãn vẫn ra ô vuông.
          <rect key={i} x={c.x - 0.34} y={c.y - 0.9} width="0.68" height="1.8"
                rx="0.3" fill="var(--color-ink-muted)" opacity="0.55" />
        ))}
        {arcs.map((d, i) => (
          <path key={i} d={d} fill="none" stroke="var(--brand-500)"
                strokeWidth="0.25" opacity="0.35" />
        ))}
      </svg>

      {/* Chấm khu vực — toạ độ lấy từ DB, không phải vẽ chết vào ảnh */}
      {markers.map((m) => (
        <span key={m.slug} title={m.label}
              className="absolute -translate-x-1/2 -translate-y-1/2"
              style={{ left: `${m.x_pct}%`, top: `${m.y_pct}%` }}>
          <span className="relative flex items-center justify-center">
            <span className="absolute w-6 h-6 rounded-full bg-brand-500/20 animate-pulse" />
            <span className="block w-2 h-2 rounded-full bg-brand-500 shadow-[0_0_10px_2px_var(--brand-500)]" />
          </span>
        </span>
      ))}
    </div>
  );
}
