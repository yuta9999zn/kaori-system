/* Renders the SAME plugin source into an HTML preview so the layout can be
   eyeballed against the reference screenshot without opening Figma. */
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..');
const out = [];              // flat list of drawables, in z-order
let idc = 0;

/* ---------- text width estimator (Inter-ish) ---------- */
const NARROW = "iljI.,:;'|!ft ";
const WIDE = "MWmw@%";
function estWidth(s, size, weight) {
  let w = 0;
  for (const ch of s) {
    let f = 0.545;
    if (ch >= '0' && ch <= '9') f = 0.58;
    else if (NARROW.indexOf(ch) >= 0) f = ch === ' ' ? 0.27 : 0.31;
    else if (WIDE.indexOf(ch) >= 0) f = 0.87;
    else if (ch >= 'A' && ch <= 'Z') f = 0.67;
    else if (ch.codePointAt(0) > 0x2000) f = 1.0;
    w += f * size;
  }
  if (weight === 'Bold') w *= 1.03;
  else if (weight === 'Semi Bold') w *= 1.02;
  return w;
}

/* ---------- mock nodes ---------- */
class Node {
  constructor(type) {
    this.type = type; this.id = 'n' + (++idc);
    this.name = ''; this.x = 0; this.y = 0; this.width = 0; this.height = 0;
    this.fills = []; this.strokes = []; this.strokeWeight = 1; this.strokeAlign = 'INSIDE';
    this.effects = []; this.opacity = 1; this.children = [];
    this.cornerRadius = 0; this.radii = null;
    out.push(this);
  }
  resizeWithoutConstraints(w, h) { this.width = w; this.height = h; }
  resize(w, h) { this.width = w; this.height = h; }
  appendChild(n) { if (this.children.indexOf(n) < 0) this.children.push(n); n.parent = this; }
  rescale(s) {
    this.scale = (this.scale || 1) * s;
    this.width *= s; this.height *= s;
  }
  set topLeftRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[0] = v; }
  set topRightRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[1] = v; }
  set bottomRightRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[2] = v; }
  set bottomLeftRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[3] = v; }
  get topLeftRadius() { return this.radii ? this.radii[0] : this.cornerRadius; }
}
class TextNode extends Node {
  constructor() { super('TEXT'); this.fontSize = 12; this.fontName = { style: 'Regular' }; this._t = ''; this.mode = 'AUTO'; }
  set characters(v) { this._t = v; this._m(); }
  get characters() { return this._t; }
  set textAutoResize(v) { this.autoResize = v; this._m(); }
  get textAutoResize() { return this.autoResize; }
  _m() {
    if (this.autoResize === 'NONE' || this.autoResize === 'HEIGHT') return;
    this.width = estWidth(this._t, this.fontSize, this.fontName.style);
    this.height = this.fontSize * 1.21;
  }
  resize(w, h) {
    this.width = w;
    if (this.autoResize === 'HEIGHT') {
      const per = Math.max(1, Math.ceil(estWidth(this._t, this.fontSize, this.fontName.style) / w));
      this.height = per * (this.lineHeight ? this.lineHeight.value : this.fontSize * 1.21);
    } else this.height = h;
  }
  resizeWithoutConstraints(w, h) { this.resize(w, h); }
}

const figma = {
  loadFontAsync: async () => { },
  createFrame: () => new Node('FRAME'),
  createEllipse: () => new Node('ELLIPSE'),
  createVector: () => new Node('VECTOR'),
  createText: () => { const t = new TextNode(); t.fontSize = 12; return t; },
  createNodeFromSvg: (svg) => { const n = new Node('SVG'); n.svg = svg; n.width = 24; n.height = 24; return n; },
  createImage: (bytes) => ({ hash: 'img' + (imgStore.push(bytes) - 1) }),
  base64Decode: (s) => s,
  group: (nodes, parent) => { const g = { name: '', type: 'GROUP' }; return g; },
  currentPage: { appendChild() { }, set selection(v) { } },
  viewport: { center: { x: 836, y: 470 }, scrollAndZoomIntoView() { } },
  closePlugin: (m) => console.log('plugin:', m)
};
const imgStore = [];

/* ---------- run the plugin source ---------- */
const src = [
  fs.readFileSync(path.join(ROOT, 'src', 'icons.js'), 'utf8'),
  fs.readFileSync(path.join(ROOT, 'src', 'chart-data.js'), 'utf8'),
  fs.readFileSync(path.join(ROOT, 'src', 'theme-light.js'), 'utf8'),
  fs.readFileSync(path.join(ROOT, 'src', 'lib.js'), 'utf8'),
  fs.readFileSync(path.join(ROOT, 'src', 'main.js'), 'utf8')
].join('\n');

const assets = {
  map: fs.readFileSync(path.join(ROOT, 'assets', 'map.png')).toString('base64'),
  wave: fs.readFileSync(path.join(ROOT, 'assets', 'wave.png')).toString('base64'),
  avatar: fs.readFileSync(path.join(ROOT, 'assets', 'avatar.png')).toString('base64'),
  mapLight: fs.readFileSync(path.join(ROOT, 'assets', 'map_light.png')).toString('base64'),
  waveLight: fs.readFileSync(path.join(ROOT, 'assets', 'wave_light.png')).toString('base64'),
  reference: ''
};

const ctx = vm.createContext({ figma, ASSETS: assets, console, Promise, Math, JSON, parseInt, String, Array, Object });
vm.runInContext(src, ctx);

setTimeout(emit, 300);

/* ---------- emit HTML ---------- */
function css(c) {
  const a = c.a === undefined ? 1 : c.a;
  return `rgba(${Math.round(c.r * 255)},${Math.round(c.g * 255)},${Math.round(c.b * 255)},${a})`;
}
function paint(f) {
  if (!f) return 'none';
  if (f.type === 'SOLID') {
    const o = f.opacity === undefined ? 1 : f.opacity;
    return `rgba(${Math.round(f.color.r * 255)},${Math.round(f.color.g * 255)},${Math.round(f.color.b * 255)},${o})`;
  }
  if (f.type === 'GRADIENT_LINEAR') {
    const m = f.gradientTransform;
    const deg = Math.round(Math.atan2(m[0][1], m[0][0]) * 180 / Math.PI) + 90;
    return `linear-gradient(${deg}deg, ` + f.gradientStops.map(s => `${css(s.color)} ${(s.position * 100).toFixed(1)}%`).join(', ') + ')';
  }
  return 'none';
}
function shadow(effects) {
  if (!effects || !effects.length) return '';
  return effects.filter(e => e.type === 'DROP_SHADOW')
    .map(e => `0 ${e.offset.y}px ${e.radius}px ${css(e.color)}`).join(', ');
}
function radius(n) {
  if (n.radii) return n.radii.map(v => v + 'px').join(' ');
  return (n.cornerRadius || 0) + 'px';
}

function arcPath(n) {
  const a = n.arcData, rx = n.width / 2, ry = n.height / 2;
  const cx = rx, cy = ry, ir = a.innerRadius;
  let s = a.startingAngle, e = a.endingAngle;
  if (e - s >= Math.PI * 2 - 0.01) e = s + Math.PI * 1.9999;
  const P = (ang, r) => [cx + Math.cos(ang) * rx * r, cy + Math.sin(ang) * ry * r];
  const large = (e - s) > Math.PI ? 1 : 0;
  const o1 = P(s, 1), o2 = P(e, 1), i2 = P(e, ir), i1 = P(s, ir);
  return `M ${o1} A ${rx} ${ry} 0 ${large} 1 ${o2} L ${i2} A ${rx * ir} ${ry * ir} 0 ${large} 0 ${i1} Z`;
}

function emit() {
  // split the flat node list into boards (each board starts with a 1672x941 root frame)
  const starts = [];
  out.forEach((n, i) => {
    if (n.type === 'FRAME' && n.width === 1672 && n.height === 941 && !n.parent
      && n.fills && n.fills[0] && n.fills[0].type !== 'IMAGE') starts.push(i);
  });
  let page = '';
  starts.forEach((s, k) => {
    const e = k + 1 < starts.length ? starts[k + 1] : out.length;
    const rootNode = out[s];
    page += `<div class="board" style="background:${paint(rootNode.fills[0])}">${emitSeg(out.slice(s + 1, e), rootNode)}</div>`;
  });
  fs.writeFileSync(path.join(__dirname, 'preview.html'),
    `<!doctype html><meta charset="utf-8">
<style>
*{margin:0;padding:0;box-sizing:border-box}
body{background:#111;font-family:Inter,"Segoe UI",system-ui,sans-serif;-webkit-font-smoothing:antialiased}
.board{position:relative;width:1672px;height:941px;overflow:hidden}
.t{position:absolute}
</style>${page}`);
  console.log('preview.html written,', out.length, 'nodes,', starts.length, 'boards');
}

function emitSeg(nodes) {
  let html = '';
  for (const n of nodes) {
    const base = `left:${n.x}px;top:${n.y}px;width:${n.width}px;height:${n.height}px;opacity:${n.opacity};`;
    const bg = n.fills && n.fills.length ? paint(n.fills[0]) : 'none';
    const bd = n.strokes && n.strokes.length ? `box-shadow:${n.strokeAlign === 'INSIDE' ? 'inset ' : ''}0 0 0 ${n.strokeWeight}px ${paint(n.strokes[0])}${shadow(n.effects) ? ',' + shadow(n.effects) : ''};` : (shadow(n.effects) ? `box-shadow:${shadow(n.effects)};` : '');

    if (n.type === 'TEXT') {
      const w = { 'Regular': 400, 'Medium': 500, 'Semi Bold': 600, 'Bold': 700 }[n.fontName.style] || 400;
      const align = n.textAlignHorizontal || 'left';
      const lh = n.lineHeight ? n.lineHeight.value + 'px' : 'normal';
      const ls = n.letterSpacing ? n.letterSpacing.value + 'px' : 'normal';
      const st = n.autoResize === 'NONE' || n.autoResize === 'HEIGHT'
        ? `left:${n.x}px;top:${n.y}px;width:${n.width}px;text-align:${align.toLowerCase()};`
        : `left:${n.x}px;top:${n.y}px;white-space:pre;`;
      html += `<div class="t" style="${st}font-size:${n.fontSize}px;font-weight:${w};color:${paint(n.fills[0])};line-height:${lh};letter-spacing:${ls};">${esc(n.characters)}</div>`;
    } else if (n.type === 'SVG') {
      const s = n.scale || 1;
      html += `<div style="position:absolute;${base}transform-origin:0 0;"><div style="transform:scale(${s});transform-origin:0 0;width:24px;height:24px;">${n.svg}</div></div>`;
    } else if (n.type === 'ELLIPSE' && n.arcData) {
      html += `<svg style="position:absolute;${base}overflow:visible" viewBox="0 0 ${n.width} ${n.height}"><defs>${gdef(n)}</defs><path d="${arcPath(n)}" fill="${grefOr(n, bg)}" style="filter:${n.effects && n.effects.length ? `drop-shadow(0 0 ${n.effects[0].radius / 2}px ${css(n.effects[0].color)})` : 'none'}"/></svg>`;
    } else if (n.type === 'ELLIPSE') {
      html += `<div style="position:absolute;${base}border-radius:50%;background:${bg};${bd}"></div>`;
    } else if (n.type === 'VECTOR') {
      const d = n.vectorPaths[0].data;
      const fill = n.fills && n.fills.length ? grefOr(n, bg) : 'none';
      const stroke = n.strokes && n.strokes.length ? paint(n.strokes[0]) : 'none';
      html += `<svg style="position:absolute;left:${n.x}px;top:${n.y}px;width:1672px;height:941px;overflow:visible;opacity:${n.opacity}"><defs>${gdef(n)}</defs><path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${n.strokeWeight}" stroke-linecap="round" stroke-linejoin="round" ${n.dashPattern ? `stroke-dasharray="${n.dashPattern.join(' ')}"` : ''} style="filter:${n.effects && n.effects.length ? `drop-shadow(0 0 ${n.effects[0].radius / 2}px ${css(n.effects[0].color)})` : 'none'}"/></svg>`;
    } else {
      const isImg = n.fills && n.fills[0] && n.fills[0].type === 'IMAGE';
      if (isImg) {
        const idx = parseInt(n.fills[0].imageHash.replace('img', ''), 10);
        html += `<div style="position:absolute;${base}border-radius:${radius(n)};overflow:hidden;${bd}"><img src="data:image/png;base64,${imgStore[idx]}" style="width:100%;height:100%;object-fit:cover"></div>`;
      } else {
        html += `<div style="position:absolute;${base}border-radius:${radius(n)};background:${bg};${bd}"></div>`;
      }
    }
  }
  return html;
}
function gdef(n) {
  const f = n.fills && n.fills[0];
  if (!f || f.type !== 'GRADIENT_LINEAR') return '';
  const m = f.gradientTransform;
  const ang = Math.atan2(m[0][1], m[0][0]);
  const x1 = 0.5 - Math.cos(ang) / 2, y1 = 0.5 - Math.sin(ang) / 2;
  const x2 = 0.5 + Math.cos(ang) / 2, y2 = 0.5 + Math.sin(ang) / 2;
  return `<linearGradient id="g${n.id}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">` +
    f.gradientStops.map(s => `<stop offset="${s.position}" stop-color="${css(s.color)}"/>`).join('') + '</linearGradient>';
}
function grefOr(n, bg) {
  const f = n.fills && n.fills[0];
  if (f && f.type === 'GRADIENT_LINEAR') return `url(#g${n.id})`;
  return bg;
}
function esc(s) { return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;'); }
