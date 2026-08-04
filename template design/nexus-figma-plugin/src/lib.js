/* ============================================================
   NEXUS Dashboard — helper library
   ============================================================ */

var FONT = 'Inter';
var R = 'Regular', M = 'Medium', SB = 'Semi Bold', B = 'Bold';

/* ---------- colours ---------- */
var C = {
  page:      '#000718',
  sidebar:   '#000516',
  topbar:    '#00040F',
  card:      '#030F21',
  cardTop:   '#061631',
  cardBot:   '#020D1F',
  inner:     '#04122A',
  innerTop:  '#071831',
  border:    '#101E38',
  border2:   '#16243F',
  divider:   '#0C1730',

  white:     '#FFFFFF',
  txt:       '#F2F5FA',
  txt2:      '#C3CCDC',
  nav:       '#A3AEBF',
  mut:       '#8A94AC',
  mut2:      '#78839A',
  mut3:      '#5D6B87',
  section:   '#52648A',
  faint:     '#3F4E6F',

  blue:      '#3B82F6',
  blue2:     '#2563EB',
  blueLt:    '#7FB0F5',
  indigo:    '#6366F1',
  purple:    '#A855F7',
  purple2:   '#8B5CF6',
  cyan:      '#22D3EE',
  teal:      '#2DD4BF',
  green:     '#10B981',
  greenBr:   '#12D394',
  red:       '#EF4444',
  redSoft:   '#E05A4E',
  orange:    '#F97316',
  amber:     '#F59E0B',
  sky:       '#22B8F0'
};

/* ---------- theme ---------- */
var THEME = 'dark';
function mapc(h) {
  if (THEME !== 'light') return h;
  var k = h.toUpperCase();
  return (typeof LIGHT !== 'undefined' && LIGHT[k]) ? LIGHT[k] : h;
}

/* ---------- colour utils ---------- */
function hx(h) {
  h = mapc(h).replace('#', '');
  return {
    r: parseInt(h.substring(0, 2), 16) / 255,
    g: parseInt(h.substring(2, 4), 16) / 255,
    b: parseInt(h.substring(4, 6), 16) / 255
  };
}
function solid(h, o) {
  return { type: 'SOLID', color: hx(h), opacity: o === undefined ? 1 : o };
}
function gt(deg) {
  var a = deg * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
  return [[c, s, (1 - c - s) / 2], [-s, c, (1 + s - c) / 2]];
}
/* stops: [[hex, pos, opacity], ...] */
function lin(deg, stops) {
  return {
    type: 'GRADIENT_LINEAR',
    gradientTransform: gt(deg),
    gradientStops: stops.map(function (s) {
      var col = hx(s[0]);
      col.a = s[2] === undefined ? 1 : s[2];
      return { color: col, position: s[1] };
    })
  };
}
function rad(stops) {
  return {
    type: 'GRADIENT_RADIAL',
    gradientTransform: [[1, 0, 0], [0, 1, 0]],
    gradientStops: stops.map(function (s) {
      var col = hx(s[0]);
      col.a = s[2] === undefined ? 1 : s[2];
      return { color: col, position: s[1] };
    })
  };
}
function glow(h, radius, opacity, dy) {
  var col = hx(h);
  col.a = opacity === undefined ? 0.5 : opacity;
  if (THEME === 'light') col.a *= 0.32;   /* nền sáng: hạ quầng sáng xuống */
  return {
    type: 'DROP_SHADOW', color: col, offset: { x: 0, y: dy === undefined ? 0 : dy },
    radius: radius, spread: 0, visible: true, blendMode: 'NORMAL'
  };
}

/* ---------- nodes ---------- */
/* o = {x,y,w,h,fill,grad,r,stroke,sw,name,clip,effects,op} */
function box(parent, o) {
  var f = figma.createFrame();
  f.name = o.name || 'Frame';
  f.resizeWithoutConstraints(Math.max(0.01, o.w), Math.max(0.01, o.h));
  f.x = o.x; f.y = o.y;
  f.clipsContent = o.clip === undefined ? false : o.clip;
  if (o.grad) f.fills = [o.grad];
  else if (o.fill) f.fills = [solid(o.fill, o.fo)];
  else f.fills = [];
  if (o.r !== undefined) {
    if (typeof o.r === 'number') f.cornerRadius = o.r;
    else {
      f.topLeftRadius = o.r[0]; f.topRightRadius = o.r[1];
      f.bottomRightRadius = o.r[2]; f.bottomLeftRadius = o.r[3];
    }
  }
  if (o.stroke) {
    f.strokes = [typeof o.stroke === 'string' ? solid(o.stroke, o.so) : o.stroke];
    f.strokeWeight = o.sw || 1;
    f.strokeAlign = o.sa || 'INSIDE';
  }
  if (o.effects) f.effects = o.effects;
  if (o.op !== undefined) f.opacity = o.op;
  if (parent) parent.appendChild(f);
  return f;
}

function ell(parent, o) {
  var e = figma.createEllipse();
  e.name = o.name || 'Ellipse';
  e.resizeWithoutConstraints(o.w, o.h === undefined ? o.w : o.h);
  e.x = o.x; e.y = o.y;
  if (o.grad) e.fills = [o.grad];
  else if (o.fill) e.fills = [solid(o.fill, o.fo)];
  else e.fills = [];
  if (o.stroke) {
    e.strokes = [typeof o.stroke === 'string' ? solid(o.stroke, o.so) : o.stroke];
    e.strokeWeight = o.sw || 1;
    e.strokeAlign = o.sa || 'CENTER';
  }
  if (o.arc) e.arcData = o.arc;
  if (o.effects) e.effects = o.effects;
  if (o.op !== undefined) e.opacity = o.op;
  if (parent) parent.appendChild(e);
  return e;
}

/* Ring arc: cx, cy, rOuter, thickness, from/sweep degrees (0 = 12 o'clock, clockwise) */
function ring(parent, o) {
  var rOut = o.rOut, th = o.th;
  var e = ell(parent, {
    name: o.name || 'Arc', x: o.cx - rOut, y: o.cy - rOut, w: rOut * 2, h: rOut * 2,
    fill: o.fill, grad: o.grad, effects: o.effects, op: o.op
  });
  var start = (o.from - 90) * Math.PI / 180;
  var end = (o.from + o.sweep - 90) * Math.PI / 180;
  e.arcData = { startingAngle: start, endingAngle: end, innerRadius: (rOut - th) / rOut };
  return e;
}

/* text: o = {x, cy | y, t, s, w(style), c, op, wd, align, ls, lh, name} */
function txt(parent, o) {
  var t = figma.createText();
  t.name = o.name || (o.t.length > 24 ? o.t.substring(0, 24) : o.t);
  t.fontName = { family: FONT, style: o.w || R };
  t.textAutoResize = 'WIDTH_AND_HEIGHT';
  t.characters = o.t;
  t.fontSize = o.s === undefined ? 12 : o.s;
  t.fills = [solid(o.c || C.white, o.op)];
  if (o.ls !== undefined) t.letterSpacing = { unit: 'PIXELS', value: o.ls };
  if (o.lh !== undefined) t.lineHeight = { unit: 'PIXELS', value: o.lh };
  if (o.wd) {
    t.textAutoResize = o.grow ? 'HEIGHT' : 'NONE';
    t.resize(o.wd, o.grow ? t.height : (o.ht || t.height));
    t.textAlignHorizontal = o.align || 'LEFT';
    if (!o.grow) t.textAlignVertical = 'CENTER';
  }
  if (parent) parent.appendChild(t);
  t.x = o.x;
  t.y = (o.cy !== undefined) ? (o.cy - t.height / 2) : o.y;
  if (o.right !== undefined) t.x = o.right - t.width;
  if (o.centerX !== undefined) t.x = o.centerX - t.width / 2;
  /* hook chỉ dùng cho bộ xuất SVG ngoài Figma; trong plugin nó không tồn tại */
  if (typeof TEXTMETA === 'function') TEXTMETA(t, o);
  return t;
}

/* ---------- icons ---------- */
function icon(parent, o) {
  var d = ICONS[o.i];
  if (!d) { console.log('missing icon ' + o.i); d = ICONS.circle; }
  var sw = o.sw === undefined ? 2 : o.sw;
  var svg = '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" ' +
    'fill="none" stroke="' + mapc(o.c || C.white) + '" stroke-width="' + sw +
    '" stroke-linecap="round" stroke-linejoin="round">' + d + '</svg>';
  var n = figma.createNodeFromSvg(svg);
  n.name = o.i;
  n.rescale(o.s / 24);
  if (parent) parent.appendChild(n);
  if (o.cx !== undefined) { n.x = o.cx - o.s / 2; } else { n.x = o.x; }
  if (o.cy !== undefined) { n.y = o.cy - o.s / 2; } else { n.y = o.y; }
  if (o.op !== undefined) n.opacity = o.op;
  if (o.effects) n.effects = o.effects;
  return n;
}

/* ---------- vector paths ----------
   Figma chuẩn hoá vectorPaths về gốc toạ độ của node khi gán, nên KHÔNG được
   dùng toạ độ tuyệt đối rồi ép x/y = 0 (đường sẽ nhảy về góc trên trái).
   Cách an toàn: tự dời path về 0,0 rồi đặt node đúng vị trí — đúng trong cả
   hai trường hợp Figma có chuẩn hoá hay không. */
function pathBBox(d) {
  var nums = d.match(/-?\d+(\.\d+)?/g) || [];
  var minX = 1e9, minY = 1e9, maxX = -1e9, maxY = -1e9;
  for (var i = 0; i + 1 < nums.length; i += 2) {
    var x = parseFloat(nums[i]), y = parseFloat(nums[i + 1]);
    if (x < minX) minX = x; if (x > maxX) maxX = x;
    if (y < minY) minY = y; if (y > maxY) maxY = y;
  }
  return { minX: minX, minY: minY, maxX: maxX, maxY: maxY };
}
function shiftPath(d, dx, dy) {
  var i = 0;
  return d.replace(/-?\d+(\.\d+)?/g, function (m) {
    var v = parseFloat(m) - ((i++ % 2 === 0) ? dx : dy);
    return String(Math.round(v * 100) / 100);
  });
}

function path(parent, o) {
  var bb = pathBBox(o.d);
  var v = figma.createVector();
  v.name = o.name || 'Vector';
  v.vectorPaths = [{ windingRule: o.wind || 'NONZERO', data: shiftPath(o.d, bb.minX, bb.minY) }];
  v.x = bb.minX; v.y = bb.minY;
  if (o.grad) v.fills = [o.grad];
  else if (o.fill) v.fills = [solid(o.fill, o.fo)];
  else v.fills = [];
  if (o.stroke) {
    v.strokes = [typeof o.stroke === 'string' ? solid(o.stroke, o.so) : o.stroke];
    v.strokeWeight = o.sw || 1;
    v.strokeCap = o.cap || 'ROUND';
    v.strokeJoin = 'ROUND';
  }
  if (o.dash) v.dashPattern = o.dash;
  if (o.effects) v.effects = o.effects;
  if (o.op !== undefined) v.opacity = o.op;
  if (parent) parent.appendChild(v);
  return v;
}

/* smooth-ish polyline through points */
function poly(pts) {
  var d = 'M ' + pts[0][0] + ' ' + pts[0][1];
  for (var i = 1; i < pts.length; i++) d += ' L ' + pts[i][0] + ' ' + pts[i][1];
  return d;
}

/* progress bar */
function bar(parent, o) {
  box(parent, { name: 'track', x: o.x, y: o.y, w: o.w, h: o.h, r: o.h / 2, fill: o.trackFill || '#132038' });
  var f = box(parent, {
    name: 'fill', x: o.x, y: o.y, w: Math.max(0.5, o.w * o.p), h: o.h, r: o.h / 2,
    grad: o.grad || lin(0, [[o.c1, 0], [o.c2 || o.c1, 1]]),
    effects: o.noGlow ? [] : [glow(o.c2 || o.c1, 4, 0.28)]
  });
  return f;
}

/* base64 -> Uint8Array (uses figma.base64Decode when available) */
var B64CHARS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
function b64bytes(s) {
  if (typeof figma !== 'undefined' && figma.base64Decode) return figma.base64Decode(s);
  s = s.replace(/=+$/, '');
  var out = new Uint8Array(Math.floor(s.length * 3 / 4)), p = 0, buf = 0, bits = 0;
  for (var i = 0; i < s.length; i++) {
    buf = (buf << 6) | B64CHARS.indexOf(s.charAt(i));
    bits += 6;
    if (bits >= 8) { bits -= 8; out[p++] = (buf >> bits) & 255; }
  }
  return out;
}

/* image fill from base64 */
function imageBox(parent, o) {
  var img = figma.createImage(b64bytes(o.b64));
  var f = box(parent, {
    name: o.name, x: o.x, y: o.y, w: o.w, h: o.h, r: o.r === undefined ? 0 : o.r, clip: true
  });
  f.fills = [{ type: 'IMAGE', scaleMode: o.mode || 'FILL', imageHash: img.hash }];
  return f;
}

/* delta label: "↑ 12.5%" */
function delta(parent, o) {
  var col = o.down ? C.red : (o.c || C.green);
  icon(parent, { i: o.down ? 'arrow-down' : 'arrow-up', x: o.x, cy: o.cy, s: o.s || 9, c: col, sw: 2.6 });
  return txt(parent, {
    x: o.x + (o.s || 9) + 2, cy: o.cy, t: o.t, s: o.ts || 9, w: o.w || SB, c: col
  });
}
