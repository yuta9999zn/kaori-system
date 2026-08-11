/* Chạy chính source của plugin trong một môi trường giả lập Figma API,
   trả về danh sách node phẳng để render ra HTML hoặc xuất SVG. */
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..');
const out = [];
const imgStore = [];
let idc = 0;

/* ---------- ước lượng bề rộng chữ (theo advance width của Inter) ---------- */
const ADV = {
  ' ': .276, '!': .29, '"': .40, '#': .66, '$': .582, '%': .86, '&': .70, "'": .22,
  '(': .34, ')': .34, '*': .46, '+': .60, ',': .28, '-': .34, '.': .28, '/': .44,
  ':': .28, ';': .28, '<': .60, '=': .60, '>': .60, '?': .50, '@': .95,
  a: .556, b: .586, c: .522, d: .586, e: .554, f: .354, g: .586, h: .570, i: .246,
  j: .246, k: .524, l: .246, m: .876, n: .582, o: .585, p: .586, q: .586, r: .368,
  s: .501, t: .360, u: .570, v: .514, w: .792, x: .514, y: .514, z: .478,
  A: .663, B: .642, C: .680, D: .706, E: .598, F: .586, G: .734, H: .730, I: .282,
  J: .487, K: .646, L: .560, M: .870, N: .740, O: .787, P: .630, Q: .787, R: .646,
  S: .585, T: .611, U: .717, V: .663, W: .980, X: .638, Y: .615, Z: .592
};
function adv(ch) {
  if (ADV[ch] !== undefined) return ADV[ch];
  if (ch >= '0' && ch <= '9') return .582;
  if (ch.codePointAt(0) > 0x2000) return 1.0;
  return .55;
}
function estWidth(s, size, weight, ls) {
  let w = 0;
  for (const ch of s) w += adv(ch) * size + (ls || 0);
  if (weight === 'Bold') w *= 1.035;
  else if (weight === 'Semi Bold') w *= 1.02;
  else if (weight === 'Medium') w *= 1.008;
  return w;
}
function wrap(s, size, weight, maxW) {
  const words = s.split(' ');
  const lines = []; let cur = '';
  for (const w of words) {
    const t = cur ? cur + ' ' + w : w;
    if (estWidth(t, size, weight, 0) > maxW && cur) { lines.push(cur); cur = w; }
    else cur = t;
  }
  if (cur) lines.push(cur);
  return lines;
}

/* ---------- node giả lập ---------- */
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
  rescale(s) { this.scale = (this.scale || 1) * s; this.width *= s; this.height *= s; }
  set topLeftRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[0] = v; }
  set topRightRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[1] = v; }
  set bottomRightRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[2] = v; }
  set bottomLeftRadius(v) { this.radii = this.radii || [0, 0, 0, 0]; this.radii[3] = v; }
  get topLeftRadius() { return this.radii ? this.radii[0] : this.cornerRadius; }
}
class TextNode extends Node {
  constructor() { super('TEXT'); this.fontSize = 12; this.fontName = { style: 'Regular' }; this._t = ''; }
  set characters(v) { this._t = v; this._m(); }
  get characters() { return this._t; }
  set textAutoResize(v) { this.autoResize = v; this._m(); }
  get textAutoResize() { return this.autoResize; }
  _ls() { return this.letterSpacing ? this.letterSpacing.value : 0; }
  _m() {
    if (this.autoResize === 'NONE' || this.autoResize === 'HEIGHT') return;
    this.width = estWidth(this._t, this.fontSize, this.fontName.style, this._ls());
    this.height = this.fontSize * 1.21;
  }
  resize(w, h) {
    this.width = w;
    if (this.autoResize === 'HEIGHT') {
      this.lines = wrap(this._t, this.fontSize, this.fontName.style, w);
      this.height = this.lines.length * (this.lineHeight ? this.lineHeight.value : this.fontSize * 1.21);
    } else this.height = h;
  }
  resizeWithoutConstraints(w, h) { this.resize(w, h); }
}

const figma = {
  loadFontAsync: async () => { },
  createFrame: () => new Node('FRAME'),
  createEllipse: () => new Node('ELLIPSE'),
  createVector: () => new Node('VECTOR'),
  createText: () => new TextNode(),
  createNodeFromSvg: (svg) => { const n = new Node('SVG'); n.svg = svg; n.width = 24; n.height = 24; return n; },
  createImage: (b) => ({ hash: 'img' + (imgStore.push(b) - 1) }),
  base64Decode: (s) => s,
  group: () => ({ name: '', type: 'GROUP' }),
  currentPage: { appendChild() { }, set selection(v) { } },
  viewport: { center: { x: 836, y: 470 }, scrollAndZoomIntoView() { } },
  closePlugin: () => { }
};

const src = ['icons.js', 'chart-data.js', 'theme-light.js', 'lib.js', 'main.js']
  .map(f => fs.readFileSync(path.join(ROOT, 'src', f), 'utf8')).join('\n');

const b64 = f => fs.readFileSync(path.join(ROOT, 'assets', f)).toString('base64');
const assets = {
  map: b64('map.png'), wave: b64('wave.png'), avatar: b64('avatar.png'),
  mapLight: b64('map_light.png'), waveLight: b64('wave_light.png'), reference: ''
};

const ctx = vm.createContext({
  figma, ASSETS: assets, console, Promise, Math, JSON, parseInt, String, Array, Object,
  TEXTMETA: (t, o) => { t.meta = o; }
});
vm.runInContext(src, ctx);

/* tách danh sách node phẳng thành các "board" (mỗi board bắt đầu bằng frame 1672x941) */
function boards() {
  const starts = [];
  out.forEach((n, i) => {
    if (n.type === 'FRAME' && n.width === 1672 && n.height === 941 && !n.parent
      && n.fills && n.fills[0] && n.fills[0].type !== 'IMAGE') starts.push(i);
  });
  return starts.map((s, k) => ({
    root: out[s],
    nodes: out.slice(s + 1, k + 1 < starts.length ? starts[k + 1] : out.length)
  }));
}

module.exports = { out, imgStore, boards, estWidth, wrap, ready: new Promise(r => setTimeout(r, 200)) };
