#!/usr/bin/env node
// ============================================================================
// Quét màu viết cứng của bộ "Warm Boutique" (kem/vàng) → design token NEXUS.
// ----------------------------------------------------------------------------
// Vì sao cần công cụ thay vì sửa tay: đổi design system 2026-08-04 chỉ đổi
// GIÁ TRỊ token, nên ~2.000 chỗ viết cứng mã màu trong ~150 file không đổi
// theo và biến thành mảng sáng chói trên nền tối. Đếm ra thì thấy chúng là
// một TẬP ĐÓNG 25 mã của bảng màu cũ — ánh xạ được, không phải sửa mò.
//
// Nguyên tắc ánh xạ: giữ đúng VAI của màu, không giữ sắc độ.
//   #8C8173 (chữ phụ)  → var(--color-ink-muted)  chứ không phải "một màu xám"
//   #F3F9F5 (nền pha xanh lá) → var(--color-success-50)
// Nhờ vậy nền sáng/tối cùng đúng từ một chỗ khai báo.
//
// KHÔNG đụng tới:
//   * #FFFFFF dạng `text-white` / `text-[#FFFFFF]` — gần như luôn là chữ nằm
//     TRÊN nền màu đậm (nút, badge), đổi thành --color-ink là mất chữ.
//   * Mã màu thương hiệu bên thứ ba (Google #4285F4, Microsoft #F25022…) —
//     không có trong bảng nên tự động bỏ qua.
//   * File trong `components/p2/templates/*` KHÔNG phải bản đang chạy thì vẫn
//     quét: rẻ, và tránh việc sau này ai đó wire vào lại kéo màu cũ về.
//
// Dùng:
//   node scripts/sweep-nexus-colors.mjs --check components/ui      # xem trước
//   node scripts/sweep-nexus-colors.mjs components/ui components/p2
// ============================================================================

import { readFileSync, writeFileSync, readdirSync, statSync } from 'node:fs';
import { join, resolve, extname } from 'node:path';

const ROOT = resolve(process.argv[1], '..', '..');

/** Mã màu bộ kem cũ → token. Khoá viết HOA, so sánh không phân biệt hoa thường. */
const HEX_MAP = {
  // nền + viền
  '#FAF7F2': 'var(--color-canvas)',
  '#FCFBF9': 'var(--color-surface)',
  '#F5F1EA': 'var(--color-sidebar)',
  '#F4EFE6': 'var(--color-sand)',
  '#E9E7E2': 'var(--color-subtle)',
  // chữ
  '#2F2F2F': 'var(--color-ink)',
  '#2E2A24': 'var(--color-ink)',
  '#3B3631': 'var(--color-ink)',
  '#8C8173': 'var(--color-ink-muted)',
  '#736A5E': 'var(--color-ink-muted)',
  '#7A7266': 'var(--color-ink-muted)',
  '#B0A698': 'var(--color-ink-muted)',
  '#A89F90': 'var(--color-ink-muted)',
  // thương hiệu
  '#D4B88A': 'var(--color-brand-500)',
  '#BFA88C': 'var(--color-brand-600)',
  '#9E814D': 'var(--color-warning-700)',   // chữ đậm trên nền vàng pha
  '#7A6438': 'var(--color-warning-700)',
  '#4F4126': 'var(--color-warning-700)',
  // thành công
  '#8FBFA0': 'var(--color-success-500)',
  '#5C856A': 'var(--color-success-700)',
  '#427A5B': 'var(--color-success-700)',
  '#F3F9F5': 'var(--color-success-50)',
  '#ECF5EF': 'var(--color-success-50)',
  '#D4E8DA': 'var(--color-success-100)',
  // cảnh báo
  '#E6C07B': 'var(--color-warning-500)',
  '#FDF9F0': 'var(--color-warning-50)',
  '#FDF6E5': 'var(--color-warning-50)',
  '#F8E6BB': 'var(--color-warning-100)',
  // lỗi
  '#D97C7C': 'var(--color-danger-500)',
  '#C26B6B': 'var(--color-danger-600)',
  '#9B5050': 'var(--color-danger-700)',
  '#864545': 'var(--color-danger-800)',
  '#FDF8F8': 'var(--color-danger-50)',
  '#FBE9E9': 'var(--color-danger-50)',
  '#F2C8C8': 'var(--color-danger-100)',
  // thông tin
  '#A5B4CB': 'var(--color-info-500)',
  '#4A648A': 'var(--color-info-700)',
  '#52647D': 'var(--color-info-700)',
  '#6F7E97': 'var(--color-info-600)',
  '#515E73': 'var(--color-info-700)',
  '#F4F7FB': 'var(--color-info-50)',
  '#EEF1F6': 'var(--color-info-50)',
  '#D7DEEA': 'var(--color-info-100)',
};

/** Lớp tiện ích Tailwind mặc định → token. Thứ tự có ý nghĩa (khớp dài trước). */
const CLASS_RULES = [
  // nền trắng = mặt thẻ, không phải "màu trắng"
  [/\bbg-white\b/g, 'bg-surface'],
  [/\bbg-gray-(50|100)\b/g, 'bg-muted'],
  [/\bbg-slate-(50|100)\b/g, 'bg-muted'],
  [/\bbg-gray-200\b/g, 'bg-[var(--color-subtle)]'],
  [/\bbg-slate-200\b/g, 'bg-[var(--color-subtle)]'],
  [/\bborder-gray-(100|200|300)\b/g, 'border-subtle'],
  [/\bborder-slate-(100|200|300)\b/g, 'border-subtle'],
  [/\btext-gray-(400|500|600)\b/g, 'text-ink-muted'],
  [/\btext-slate-(400|500|600)\b/g, 'text-ink-muted'],
  [/\btext-gray-(700|800|900)\b/g, 'text-ink'],
  [/\btext-slate-(700|800|900)\b/g, 'text-ink'],
  // divide-* dùng chung màu viền
  [/\bdivide-gray-(100|200)\b/g, 'divide-[var(--color-subtle)]'],
];

const check = process.argv.includes('--check');
const targets = process.argv.slice(2).filter((a) => !a.startsWith('--'));
if (targets.length === 0) {
  console.error('usage: sweep-nexus-colors.mjs [--check] <thư mục…>');
  process.exit(1);
}

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    if (name === 'node_modules' || name === '.next') continue;
    const p = join(dir, name);
    const st = statSync(p);
    if (st.isDirectory()) walk(p, out);
    else if (['.tsx', '.ts', '.css'].includes(extname(p))) out.push(p);
  }
  return out;
}

let filesTouched = 0, hexHits = 0, classHits = 0;
const perFile = [];

for (const target of targets) {
  const abs = resolve(ROOT, target);
  for (const file of walk(abs)) {
    const before = readFileSync(file, 'utf8');
    let after = before;
    let fHex = 0, fCls = 0;

    // Mã hex — bỏ qua khi nó đang là chữ trắng trên nền màu.
    after = after.replace(/#[0-9A-Fa-f]{6}\b/g, (m) => {
      const token = HEX_MAP[m.toUpperCase()];
      if (!token) return m;
      fHex++;
      return token;
    });

    for (const [re, repl] of CLASS_RULES) {
      after = after.replace(re, () => { fCls++; return repl; });
    }

    if (after !== before) {
      filesTouched++; hexHits += fHex; classHits += fCls;
      perFile.push(`${file.slice(ROOT.length + 1)}  (hex ${fHex}, class ${fCls})`);
      if (!check) writeFileSync(file, after, 'utf8');
    }
  }
}

console.log(perFile.join('\n'));
console.log(`\n${check ? '[XEM TRƯỚC] ' : ''}${filesTouched} file · ${hexHits} mã hex · ${classHits} lớp tiện ích`);
