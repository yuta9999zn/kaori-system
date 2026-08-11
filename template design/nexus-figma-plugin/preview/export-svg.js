/* Xuất mỗi board ra một file .svg độc lập, kéo thả thẳng vào Figma là ra layer thật. */
const fs = require('fs');
const path = require('path');
const H = require('./harness');

const ROOT = path.join(__dirname, '..');
const FONT = 'Inter';
const WEIGHT = { 'Regular': 400, 'Medium': 500, 'Semi Bold': 600, 'Bold': 700 };

function esc(s) {
  return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}
function rgb(c) {
  return '#' + [c.r, c.g, c.b].map(v => Math.round(v * 255).toString(16).padStart(2, '0')).join('');
}
function alpha(c, extra) {
  const a = (c.a === undefined ? 1 : c.a) * (extra === undefined ? 1 : extra);
  return a;
}

let defs = [];
function paintRef(n, f, id) {
  if (!f) return { fill: 'none', op: 1 };
  if (f.type === 'SOLID') return { fill: rgb(f.color), op: f.opacity === undefined ? 1 : f.opacity };
  if (f.type === 'GRADIENT_LINEAR') {
    const m = f.gradientTransform;
    const ang = Math.atan2(m[0][1], m[0][0]);
    const x1 = (0.5 - Math.cos(ang) / 2).toFixed(4), y1 = (0.5 - Math.sin(ang) / 2).toFixed(4);
    const x2 = (0.5 + Math.cos(ang) / 2).toFixed(4), y2 = (0.5 + Math.sin(ang) / 2).toFixed(4);
    const stops = f.gradientStops.map(s =>
      `<stop offset="${s.position}" stop-color="${rgb(s.color)}" stop-opacity="${alpha(s.color)}"/>`).join('');
    defs.push(`<linearGradient id="${id}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${stops}</linearGradient>`);
    return { fill: `url(#${id})`, op: 1 };
  }
  return { fill: 'none', op: 1 };
}

function roundedPath(x, y, w, h, r) {
  const [a, b, c, d] = r.map(v => Math.min(v, Math.min(w, h) / 2));
  return `M${x + a},${y}H${x + w - b}A${b},${b} 0 0 1 ${x + w},${y + b}` +
    `V${y + h - c}A${c},${c} 0 0 1 ${x + w - c},${y + h}` +
    `H${x + d}A${d},${d} 0 0 1 ${x},${y + h - d}` +
    `V${y + a}A${a},${a} 0 0 1 ${x + a},${y}Z`;
}

function arcPath(n) {
  const a = n.arcData, rx = n.width / 2, ry = n.height / 2;
  const cx = n.x + rx, cy = n.y + ry, ir = a.innerRadius;
  let s = a.startingAngle, e = a.endingAngle;
  if (e - s >= Math.PI * 2 - 0.02) e = s + Math.PI * 1.999;
  const P = (ang, k) => [(cx + Math.cos(ang) * rx * k).toFixed(2), (cy + Math.sin(ang) * ry * k).toFixed(2)];
  const large = (e - s) > Math.PI ? 1 : 0;
  const o1 = P(s, 1), o2 = P(e, 1), i2 = P(e, ir), i1 = P(s, ir);
  return `M${o1} A${rx},${ry} 0 ${large} 1 ${o2} L${i2} A${(rx * ir).toFixed(2)},${(ry * ir).toFixed(2)} 0 ${large} 0 ${i1} Z`;
}

function textEl(n) {
  const o = n.meta || {};
  const size = n.fontSize;
  const weight = WEIGHT[n.fontName.style] || 400;
  const p = paintRef(n, n.fills[0], n.id + 'f');
  const ls = n.letterSpacing ? ` letter-spacing="${n.letterSpacing.value}"` : '';
  const common = `font-family="${FONT}, sans-serif" font-size="${size}" font-weight="${weight}"` +
    ` fill="${p.fill}" fill-opacity="${p.op}"${ls} xml:space="preserve"`;

  /* nhiều dòng */
  if (n.lines && n.lines.length > 1) {
    const lh = n.lineHeight ? n.lineHeight.value : size * 1.21;
    const first = n.y + lh / 2 + size * 0.355;
    const spans = n.lines.map((l, i) =>
      `<tspan x="${n.x.toFixed(2)}" y="${(first + i * lh).toFixed(2)}">${esc(l)}</tspan>`).join('');
    return `<text ${common}>${spans}</text>`;
  }

  /* một dòng: neo theo đúng ý định gốc (trái / phải / giữa) */
  let x = n.x, anchor = 'start';
  if (o.right !== undefined) { x = o.right; anchor = 'end'; }
  else if (o.centerX !== undefined) { x = o.centerX; anchor = 'middle'; }
  else if (o.wd && o.align === 'RIGHT') { x = n.x + n.width; anchor = 'end'; }
  else if (o.wd && o.align === 'CENTER') { x = n.x + n.width / 2; anchor = 'middle'; }
  const baseline = (o.cy !== undefined ? o.cy : n.y + n.height / 2) + size * 0.355;
  const txt = n.lines ? n.lines[0] : n.characters;
  return `<text x="${x.toFixed(2)}" y="${baseline.toFixed(2)}" text-anchor="${anchor}" ${common}>${esc(txt)}</text>`;
}

function nodeEl(n) {
  if (n.type === 'TEXT') return textEl(n);

  if (n.type === 'SVG') {
    const s = n.scale || 1;
    const inner = n.svg.replace(/^<svg[^>]*>/, '').replace(/<\/svg>$/, '');
    const stroke = (n.svg.match(/stroke="([^"]+)"/) || [])[1] || '#fff';
    const sw = (n.svg.match(/stroke-width="([^"]+)"/) || [])[1] || 2;
    return `<g transform="translate(${n.x.toFixed(2)},${n.y.toFixed(2)}) scale(${s.toFixed(4)})" ` +
      `fill="none" stroke="${stroke}" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round" ` +
      `opacity="${n.opacity}">${inner}</g>`;
  }

  if (n.type === 'VECTOR') {
    const f = n.fills && n.fills[0] ? paintRef(n, n.fills[0], n.id + 'f') : { fill: 'none', op: 1 };
    const st = n.strokes && n.strokes[0] ? paintRef(n, n.strokes[0], n.id + 's') : null;
    const dash = n.dashPattern ? ` stroke-dasharray="${n.dashPattern.join(' ')}"` : '';
    return `<g transform="translate(${n.x.toFixed(2)},${n.y.toFixed(2)})"><path d="${n.vectorPaths[0].data}" fill="${f.fill}" fill-opacity="${f.op}"` +
      (st ? ` stroke="${st.fill}" stroke-opacity="${st.op}" stroke-width="${n.strokeWeight}"` : ' stroke="none"') +
      ` stroke-linecap="round" stroke-linejoin="round"${dash} opacity="${n.opacity}"/></g>`;
  }

  if (n.type === 'ELLIPSE' && n.arcData) {
    const f = paintRef(n, n.fills[0], n.id + 'f');
    return `<path d="${arcPath(n)}" fill="${f.fill}" fill-opacity="${f.op}" opacity="${n.opacity}"/>`;
  }

  if (n.type === 'ELLIPSE') {
    const f = paintRef(n, n.fills[0], n.id + 'f');
    const st = n.strokes && n.strokes[0] ? paintRef(n, n.strokes[0], n.id + 's') : null;
    return `<ellipse cx="${(n.x + n.width / 2).toFixed(2)}" cy="${(n.y + n.height / 2).toFixed(2)}" ` +
      `rx="${(n.width / 2).toFixed(2)}" ry="${(n.height / 2).toFixed(2)}" fill="${f.fill}" fill-opacity="${f.op}"` +
      (st ? ` stroke="${st.fill}" stroke-opacity="${st.op}" stroke-width="${n.strokeWeight}"` : '') +
      ` opacity="${n.opacity}"/>`;
  }

  /* FRAME */
  const isImg = n.fills && n.fills[0] && n.fills[0].type === 'IMAGE';
  const r = n.radii || [n.cornerRadius, n.cornerRadius, n.cornerRadius, n.cornerRadius];
  const hasR = r.some(v => v > 0);
  if (isImg) {
    const idx = parseInt(n.fills[0].imageHash.replace('img', ''), 10);
    const cid = n.id + 'c';
    let clip = '';
    if (hasR) {
      defs.push(`<clipPath id="${cid}"><path d="${roundedPath(n.x, n.y, n.width, n.height, r)}"/></clipPath>`);
      clip = ` clip-path="url(#${cid})"`;
    }
    return `<image href="data:image/png;base64,${H.imgStore[idx]}" x="${n.x}" y="${n.y}" ` +
      `width="${n.width}" height="${n.height}" preserveAspectRatio="xMidYMid slice"${clip}/>`;
  }
  const f = n.fills && n.fills[0] ? paintRef(n, n.fills[0], n.id + 'f') : { fill: 'none', op: 1 };
  const st = n.strokes && n.strokes[0] ? paintRef(n, n.strokes[0], n.id + 's') : null;
  const inset = st ? n.strokeWeight / 2 : 0;
  const attrs = (st ? ` stroke="${st.fill}" stroke-opacity="${st.op}" stroke-width="${n.strokeWeight}"` : '') +
    ` opacity="${n.opacity}"`;
  if (hasR) {
    const d = roundedPath(n.x + inset, n.y + inset, n.width - inset * 2, n.height - inset * 2, r);
    return `<path d="${d}" fill="${f.fill}" fill-opacity="${f.op}"${attrs}/>`;
  }
  return `<rect x="${n.x + inset}" y="${n.y + inset}" width="${Math.max(0, n.width - inset * 2)}" ` +
    `height="${Math.max(0, n.height - inset * 2)}" fill="${f.fill}" fill-opacity="${f.op}"${attrs}/>`;
}

H.ready.then(() => {
  const list = H.boards();
  const names = ['NEXUS-dashboard-DARK.svg', 'NEXUS-dashboard-LIGHT.svg'];
  list.forEach((b, i) => {
    defs = [];
    const body = b.nodes.map(nodeEl).join('\n');
    const bg = paintRef(b.root, b.root.fills[0], 'bg');
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1672" height="941" ` +
      `viewBox="0 0 1672 941" fill="none">\n<defs>\n${defs.join('\n')}\n</defs>\n` +
      `<rect width="1672" height="941" fill="${bg.fill}"/>\n${body}\n</svg>`;
    const p = path.join(ROOT, names[i] || ('board' + i + '.svg'));
    fs.writeFileSync(p, svg);
    console.log(names[i], (svg.length / 1024).toFixed(0) + ' KB,', b.nodes.length, 'nodes');
  });
});
