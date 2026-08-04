/* ============================================================
   NEXUS Dashboard — 1672 x 941  (recreated from reference PNG)
   ============================================================ */

var root, cur = [];

function section(name, fn) {
  var before = root.children.length;
  fn();
  var nodes = [];
  for (var i = before; i < root.children.length; i++) nodes.push(root.children[i]);
  if (nodes.length > 1) { var g = figma.group(nodes, root); g.name = name; }
  else if (nodes.length === 1) nodes[0].name = name;
}

/* =========================================================== */
function buildSidebar() {
  box(root, { name: 'sidebar bg', x: 0, y: 0, w: 168, h: 941, fill: C.sidebar });
  box(root, { name: 'divider', x: 168, y: 0, w: 1, h: 941, fill: C.divider });

  /* logo */
  box(root, {
    name: 'logo glow', x: 17, y: 16, w: 24, h: 24, r: 8,
    grad: lin(135, [['#8B5CF6', 0], ['#3B82F6', 1]]), op: 0.25,
    effects: [glow('#8B5CF6', 14, 0.7)]
  });
  icon(root, { i: 'hexagon-node', cx: 29, cy: 28, s: 26, c: '#9B8CFF', sw: 1.6 });
  txt(root, { x: 45, cy: 28, t: 'NEXUS', s: 15.5, w: B, ls: 0.8, c: C.white });

  /* active nav item */
  box(root, {
    name: 'nav active', x: 8, y: 65, w: 151, h: 43, r: 10,
    grad: lin(0, [['#16325F', 0], ['#0A1B37', 1]]), stroke: '#1E3A6B'
  });
  box(root, {
    name: 'accent', x: 8, y: 65, w: 3, h: 43, r: [2, 0, 0, 2], fill: '#4F7DF3',
    effects: [glow('#4F7DF3', 8, 0.8)]
  });
  icon(root, { i: 'layout-dashboard', cx: 26, cy: 86, s: 15, c: '#8FB4FF', sw: 1.8 });
  txt(root, { x: 43, cy: 86, t: 'Dashboard', s: 11.5, w: SB, c: '#E5E8EC' });
  icon(root, { i: 'chevron-right', cx: 137, cy: 86, s: 11, c: '#6E86B5', sw: 2 });

  /* nav groups */
  txt(root, { x: 20, cy: 130, t: 'MANAGEMENT', s: 7.5, w: SB, ls: 0.7, c: C.section });
  var g1 = [
    ['image-chart', 'Analytics', 162], ['projects', 'Projects', 198],
    ['users', 'Users', 235], ['ai-agent', 'AI Agents', 271],
    ['finances', 'Finances', 308], ['file-text', 'Reports', 344]
  ];
  txt(root, { x: 20, cy: 389, t: 'OPERATIONS', s: 7.5, w: SB, ls: 0.7, c: C.section });
  var g2 = [
    ['clipboard-list', 'Tasks', 421], ['calendar', 'Calendar', 457],
    ['file', 'Documents', 493], ['server', 'Data Center', 530],
    ['settings', 'Settings', 566]
  ];
  g1.concat(g2).forEach(function (it) {
    icon(root, { i: it[0], cx: 27, cy: it[2], s: 15, c: '#8E9AB0', sw: 1.7 });
    txt(root, { x: 43, cy: it[2], t: it[1], s: 11, c: C.nav });
  });

  /* system status card */
  box(root, {
    name: 'system status', x: 8, y: 613, w: 151, h: 154, r: 12,
    grad: lin(90, [['#03102A', 0], ['#020C1E', 1]]), stroke: '#0E2039'
  });
  txt(root, { x: 20, cy: 630, t: 'SYSTEM STATUS', s: 7.5, w: SB, ls: 0.6, c: C.section });
  txt(root, { x: 20, cy: 658, t: 'AI Systems Operational', s: 9.5, w: SB, c: '#16C79A' });
  txt(root, { x: 20, cy: 683, t: '98.6%', s: 10.5, w: B, c: C.sky });

  /* sparkline — toạ độ trace trực tiếp từ ảnh gốc */
  var pts = SPARK, x0 = 21, x1 = 147, yb = 757;
  path(root, {
    name: 'spark area', wind: 'NONZERO',
    d: poly(pts) + ' L ' + x1 + ' ' + yb + ' L ' + x0 + ' ' + yb + ' Z',
    grad: lin(90, [['#3B82F6', 0, 0.32], ['#3B82F6', 1, 0]])
  });
  path(root, {
    name: 'spark line', wind: 'NONE', d: poly(pts), stroke: '#3E8BFF', sw: 1.6,
    effects: [glow('#3B82F6', 6, 0.7)]
  });

  /* time card */
  box(root, {
    name: 'time card', x: 8, y: 774, w: 151, h: 84, r: 12,
    grad: lin(90, [['#030F26', 0], ['#020B1C', 1]]), stroke: '#0D1C33'
  });
  txt(root, { x: 19, cy: 795, t: 'Time & Date', s: 8.5, c: '#7A87A0' });
  txt(root, { x: 20, cy: 814, t: '15:42:30', s: 14, w: B, c: '#FAFBFC' });
  txt(root, { x: 20, cy: 835, t: 'May 24, 2025', s: 9, c: '#7A87A0' });
}

/* =========================================================== */
function buildTopbar() {
  box(root, { name: 'topbar bg', x: 169, y: 0, w: 1503, h: 57, fill: '#00040F' });
  box(root, { name: 'topbar border', x: 169, y: 56, w: 1503, h: 1, fill: '#09122A' });

  txt(root, { x: 194, cy: 18.5, t: 'Welcome back,', s: 9.5, c: '#9AA1BA' });
  txt(root, { x: 194, cy: 35.5, t: 'Alex Johnson', s: 16, w: B, c: C.white });

  box(root, {
    name: 'badge', x: 303, y: 27, w: 54, h: 15, r: 7.5,
    fill: '#2C4CD4', effects: [glow('#3B5BE0', 7, 0.3)]
  });
  txt(root, { centerX: 330, cy: 34.5, t: 'Super Admin', s: 7.5, w: SB, c: '#E9EEFF' });

  /* search */
  box(root, {
    name: 'search', x: 635, y: 14, w: 293, h: 29, r: 14.5,
    fill: '#040F20', stroke: '#152238'
  });
  icon(root, { i: 'search', cx: 650, cy: 29, s: 13, c: '#6C7A99', sw: 2 });
  txt(root, { x: 663, cy: 29, t: 'Search everything...', s: 11, c: '#717A97' });
  box(root, { name: 'kbd', x: 898, y: 21, w: 25, h: 15, r: 5, fill: '#0C1830' });
  txt(root, { centerX: 910.5, cy: 28.5, t: '⌘K', s: 8, c: '#8895B0' });

  /* icon buttons */
  [['hexagon', 1312], ['mail', 1346], ['contact', 1380]].forEach(function (b) {
    box(root, {
      name: b[0] + ' btn', x: b[1], y: 15, w: 28, h: 28, r: 9,
      fill: '#050F22', stroke: '#16223C'
    });
    icon(root, { i: b[0], cx: b[1] + 14, cy: 29, s: 14, c: '#A8B4C8', sw: 1.7 });
  });
  ell(root, {
    name: 'notif dot', x: 1330, y: 13, w: 7, fill: C.purple,
    effects: [glow(C.purple, 7, 0.9)]
  });

  box(root, { name: 'sep', x: 1421, y: 15, w: 1, h: 26, fill: '#1B2740' });
  imageBox(root, { name: 'avatar', x: 1435, y: 14, w: 28, h: 28, r: 14, b64: ASSETS.avatar });
  ell(root, { name: 'online', x: 1453, y: 33, w: 9, fill: '#22C55E', stroke: '#00040F', sw: 1.6 });
  txt(root, { x: 1472, cy: 24, t: 'Alex Johnson', s: 11, w: SB, c: C.white });
  txt(root, { x: 1472, cy: 37, t: 'Super Admin', s: 9, c: '#7A87A0' });
  icon(root, { i: 'chevron-down', cx: 1558, cy: 29, s: 13, c: '#7A87A0', sw: 2 });
}

/* =========================================================== */
function buildKPI() {
  box(root, {
    name: 'kpi container', x: 180, y: 57, w: 1176, h: 87, r: 14,
    grad: lin(90, [['#04112A', 0], ['#020B1C', 1]]), stroke: '#0E1B33'
  });
  var cards = [
    { x: 188, w: 206, label: 'Total Revenue', val: '$ 8,547,896', d: '12.5%',
      i: 'dollar-badge', g: ['#5236C8', '#3A1F9E'] },
    { x: 404, w: 222, label: 'Active Users', val: '24,789', d: '8.2%',
      i: 'users-solid', g: ['#1E3BC0', '#12269A'] },
    { x: 636, w: 204, label: 'Total Projects', val: '1,247', d: '15.3%', help: true,
      i: 'calendar-check', g: ['#0A5EA0', '#023F72'] },
    { x: 850, w: 210, label: 'System Uptime', val: '99.99%', d: '0.01%',
      i: 'shield-down', g: ['#046A72', '#01444C'] },
    { x: 1070, w: 274, label: 'AI Processing', val: '2.4 Petaflops', d: '18.7%',
      i: 'cpu', g: ['#5537C6', '#3D25A0'] }
  ];
  cards.forEach(function (c) {
    box(root, {
      name: c.label, x: c.x, y: 66, w: c.w, h: 70, r: 12,
      grad: lin(135, [['#04122A', 0], ['#030E20', 1]]), stroke: '#111F39'
    });
    box(root, {
      name: 'tile', x: c.x + 11, y: 82, w: 36, h: 36, r: 10,
      grad: lin(135, [[c.g[0], 0], [c.g[1], 1]]),
      effects: [glow(c.g[0], 10, 0.5, 1)]
    });
    icon(root, { i: c.i, cx: c.x + 29, cy: 100, s: 18, c: ON_ACCENT, sw: 1.8 });
    txt(root, { x: c.x + 60, cy: 80, t: c.label, s: 9, c: C.mut2 });
    if (c.help) icon(root, { i: 'help-circle', cx: c.x + 134, cy: 80, s: 9, c: '#5D6B87', sw: 2 });
    txt(root, { x: c.x + 60, cy: 101, t: c.val, s: 15, w: B, c: C.white });
    delta(root, { x: c.x + 60, cy: 123, t: c.d });
    txt(root, { x: c.x + 97, cy: 123, t: 'from last month', s: 9, c: '#808B9E' });
  });
}

/* =========================================================== */
function panel(x, y, w, h, name) {
  return box(root, {
    name: name, x: x, y: y, w: w, h: h, r: 14,
    grad: lin(90, [['#041126', 0], ['#020C1E', 1]]), stroke: '#0E1B33'
  });
}

function buildGlobalOverview() {
  panel(180, 150, 545, 378, 'Global Overview');
  txt(root, { x: 197, cy: 172, t: 'Global Overview', s: 11.5, w: SB, c: C.txt });
  txt(root, { right: 710, cy: 174, t: 'Real-time data synchronization', s: 9.5, c: '#7D859E' });
  imageBox(root, { name: 'world map', x: 180, y: 186, w: 545, h: 269, b64: THEME === 'light' ? ASSETS.mapLight : ASSETS.map });

  var regions = [
    ['North America', '8,847', '12.5%', false],
    ['Europe', '6,392', '8.7%', false],
    ['Asia Pacific', '7,541', '16.2%', true],
    ['South America', '1,247', '4.3%', false],
    ['Africa', '762', '2.1%', false]
  ];
  regions.forEach(function (rg, i) {
    var x = 192 + i * 105.4, w = 98;
    box(root, {
      name: rg[0], x: x, y: 458, w: w, h: 55, r: 10,
      grad: lin(135, [['#04122A', 0], ['#030E20', 1]]), stroke: '#111F39'
    });
    txt(root, { centerX: x + w / 2, cy: 473, t: rg[0], s: 9, c: rg[3] ? '#5B94E0' : '#7D859E' });
    var v = txt(root, { x: 0, cy: 494, t: rg[1], s: 14, w: B, c: C.white });
    var dw = 40;
    var total = v.width + 6 + dw;
    v.x = x + (w - total) / 2;
    var dx = v.x + v.width + 8;
    delta(root, { x: dx, cy: 496, t: rg[2], s: 8.5, ts: 8.5 });
  });
}

/* =========================================================== */
function buildAIPerf() {
  panel(729, 150, 398, 378, 'AI Performance Monitor');
  txt(root, { x: 746, cy: 172, t: 'AI Performance Monitor', s: 11.5, w: SB, c: C.txt });
  box(root, {
    name: 'dropdown', x: 1028, y: 164, w: 84, h: 24, r: 7,
    fill: '#101B33', stroke: '#1E2E4C'
  });
  txt(root, { x: 1038, cy: 176, t: 'All Models', s: 9.5, c: '#B8C2D4' });
  icon(root, { i: 'chevron-down', cx: 1101, cy: 176, s: 11, c: '#7D859E', sw: 2 });
  box(root, { name: 'rule', x: 745, y: 201, w: 367, h: 1, fill: '#0E1B33' });

  var stats = [
    [745, 'AI Models', '23', null, 'Active'],
    [851, 'Requests/Min', '24,847', '18.8%', null],
    [984, 'Accuracy Rate', '98.7%', '0.8%', null]
  ];
  stats.forEach(function (s) {
    txt(root, { x: s[0], cy: 218, t: s[1], s: 9.5, c: '#7D859E' });
    if (s[1] === 'Requests/Min') icon(root, { i: 'help-circle', cx: s[0] + 75, cy: 218, s: 9, c: '#4E5C78', sw: 2 });
    txt(root, { x: s[0], cy: 240, t: s[2], s: 16.5, w: M, c: C.white });
    if (s[3]) delta(root, { x: s[0], cy: 262, t: s[3], s: 9, ts: 9.5 });
    if (s[4]) txt(root, { x: s[0], cy: 262, t: s[4], s: 9.5, c: '#7D859E' });
  });

  imageBox(root, { name: 'ai wave', x: 729, y: 270, w: 398, h: 136, b64: THEME === 'light' ? ASSETS.waveLight : ASSETS.wave });
  box(root, { name: 'rule2', x: 745, y: 406, w: 367, h: 1, fill: '#0E1B33' });

  var models = [
    ['GPT-4.1', '98.7%', '24,847 req/min'],
    ['Claude-3.5', '97.2%', '18,382 req/min'],
    ['Gemini Pro', '96.8%', '15,673 req/min'],
    ['Llama-3.1', '95.1%', '12,428 req/min']
  ];
  models.forEach(function (m, i) {
    var cy = 419 + i * 27;
    if (i === 0) box(root, { name: 'row hl', x: 737, y: cy - 13, w: 383, h: 26, r: 7, fill: '#07172F' });
    txt(root, { x: 745, cy: cy, t: m[0], s: 10, c: '#DDE3EE' });
    txt(root, { x: 851, cy: cy, t: m[1], s: 10, c: '#C3CCDC' });
    txt(root, { x: 941, cy: cy, t: m[2], s: 10, c: '#8A94AC' });
    ell(root, { name: 'dot', x: 1058, y: cy - 3, w: 6, fill: C.greenBr, effects: [glow(C.greenBr, 5, 0.8)] });
    txt(root, { x: 1070, cy: cy, t: 'Active', s: 10, w: M, c: C.greenBr });
  });
}

/* =========================================================== */
function buildActivity() {
  panel(1133, 150, 224, 326, 'Real-time Activity');
  txt(root, { x: 1148, cy: 173, t: 'Real-time Activity', s: 11.5, w: SB, c: C.txt });
  box(root, { name: 'live', x: 1302, y: 165, w: 40, h: 17, r: 8.5, fill: '#08281F', stroke: '#12503C' });
  ell(root, { name: 'dot', x: 1308, y: 170.5, w: 6, fill: C.greenBr, effects: [glow(C.greenBr, 5, 0.9)] });
  txt(root, { x: 1317, cy: 173.5, t: 'Live', s: 8.5, w: SB, c: C.greenBr });

  var items = [
    ['user-plus', 'New user registered', '5 minutes ago', ['#1A88C4', '#0E4A73']],
    ['package', 'Project "Phoenix" deployed', '12 minutes ago', ['#14B08C', '#0B5347']],
    ['brain', 'AI model training completed', '18 minutes ago', ['#8B5CF6', '#4C1D95']],
    ['credit-card', 'Payment received', '25 minutes ago', ['#10B981', '#0B5347']],
    ['database-refresh', 'System backup completed', '32 minutes ago', ['#A855F7', '#5B21B6']]
  ];
  items.forEach(function (it, i) {
    var y = 195 + i * 47.5;
    box(root, {
      name: it[1], x: 1141, y: y, w: 207, h: 38, r: 9,
      grad: lin(135, [['#04122A', 0], ['#030E20', 1]]), stroke: '#101C34'
    });
    box(root, {
      name: 'tile', x: 1149, y: y + 7, w: 24, h: 24, r: 7,
      grad: lin(135, [[it[3][0], 0, 0.35], [it[3][1], 1, 0.35]]), stroke: it[3][0], so: 0.35
    });
    icon(root, { i: it[0], cx: 1161, cy: y + 19, s: 13, c: it[3][0], sw: 1.9 });
    txt(root, { x: 1181, cy: y + 13, t: it[1], s: 10, c: '#CFD5E0' });
    txt(root, { x: 1181, cy: y + 27, t: it[2], s: 8.5, c: '#5B6881' });
    icon(root, { i: 'chevron-right', cx: 1334, cy: y + 19, s: 11, c: '#4E5C78', sw: 2 });
  });

  box(root, {
    name: 'view all activities', x: 1148, y: 437, w: 193, h: 26, r: 8,
    fill: '#061530', stroke: '#182946'
  });
  txt(root, { centerX: 1244.5, cy: 450, t: 'View all activities', s: 9.5, c: '#93A0BC' });
}

/* =========================================================== */
function buildAlerts() {
  panel(1133, 481, 224, 220, 'System Alerts');
  txt(root, { x: 1148, cy: 504, t: 'System Alerts', s: 11.5, w: SB, c: C.txt });
  box(root, { name: 'critical', x: 1288, y: 495, w: 54, h: 17, r: 8.5, fill: '#2B0F14', stroke: '#5A1D22' });
  txt(root, { centerX: 1315, cy: 503.5, t: '3 Critical', s: 8.5, w: SB, c: C.redSoft });

  var alerts = [
    ['alert-triangle', 'High CPU Usage', 'Server Cluster Alpha', '82%', 0.82, ['#EF4444', '#B91C1C'], '#3A1116'],
    ['alert-octagon', 'Database Connection', 'Primary Database', 'Error', -1, ['#F87171', '#B91C1C'], '#3A1116'],
    ['archive', 'Storage Space', 'Backup Server 02', '85%', 0.85, ['#F59E0B', '#B45309'], '#331F08']
  ];
  alerts.forEach(function (a, i) {
    var y = 527 + i * 46.5;
    box(root, { name: 'tile', x: 1148, y: y, w: 28, h: 28, r: 8, fill: a[6], stroke: a[5][0], so: 0.35 });
    icon(root, { i: a[0], cx: 1162, cy: y + 14, s: 15, c: a[5][0], sw: 1.9 });
    txt(root, { x: 1183, cy: y + 8, t: a[1], s: 10, w: M, c: '#E4E9F2' });
    txt(root, { x: 1183, cy: y + 22, t: a[2], s: 8.5, c: '#5B6881' });
    if (a[4] < 0) {
      txt(root, { right: 1342, cy: y + 14, t: a[3], s: 9.5, w: SB, c: '#F05A4E' });
    } else {
      txt(root, { right: 1342, cy: y + 5, t: a[3], s: 9.5, w: SB, c: C.white });
      bar(root, { x: 1280, y: y + 17, w: 62, h: 4, p: a[4], c1: a[5][1], c2: a[5][0] });
    }
    if (i < 2) box(root, { name: 'rule', x: 1148, y: y + 36, w: 194, h: 1, fill: '#0E1B33' });
  });

  box(root, {
    name: 'view all alerts', x: 1148, y: 662, w: 193, h: 26, r: 8,
    fill: '#061530', stroke: '#182946'
  });
  txt(root, { centerX: 1244.5, cy: 675, t: 'View all alerts', s: 9.5, c: '#93A0BC' });
}

/* =========================================================== */
function buildEvents() {
  panel(1133, 702, 224, 178, 'Upcoming Events');
  txt(root, { x: 1148, cy: 725, t: 'Upcoming Events', s: 11.5, w: SB, c: C.txt });
  box(root, { name: 'view cal', x: 1280, y: 715, w: 62, h: 19, r: 6, fill: '#0F2249', stroke: '#1E3A6B' });
  txt(root, { centerX: 1311, cy: 724.5, t: 'View calendar', s: 8, w: M, c: C.blueLt });

  var events = [
    ['presentation', 'Team Standup', 'May 24, 2025 - 10:00 AM', 'in 18 min', ['#8B5CF6', '#4C1D95']],
    ['zap', 'Product Launch', 'May 25, 2025 - 9:00 AM', 'in 23h', ['#F59E0B', '#78350F']],
    ['users', 'Board Meeting', 'May 27, 2025 - 2:00 PM', 'in 2 days', ['#22B8F0', '#0E4A73']],
    ['target', 'Quarterly Review', 'May 29, 2025 - 11:00 AM', 'in 5 days', ['#6366F1', '#312E81']]
  ];
  events.forEach(function (e, i) {
    var y = 742 + i * 29.5;
    box(root, { name: 'tile', x: 1148, y: y, w: 24, h: 24, r: 7, fill: e[4][1], fo: 0.55, stroke: e[4][0], so: 0.3 });
    icon(root, { i: e[0], cx: 1160, cy: y + 12, s: 12, c: e[4][0], sw: 1.9 });
    txt(root, { x: 1179, cy: y + 6, t: e[1], s: 9.5, w: M, c: '#E4E9F2' });
    txt(root, { x: 1179, cy: y + 18, t: e[2], s: 8.5, c: '#5B6881' });
    txt(root, { right: 1342, cy: y + 13, t: e[3], s: 9, w: M, c: C.blueLt });
  });
}

/* =========================================================== */
function buildRevenue() {
  panel(180, 534, 318, 337, 'Revenue Analytics');
  txt(root, { x: 196, cy: 561, t: 'Revenue Analytics', s: 11.5, w: SB, c: C.txt });
  box(root, { name: 'dropdown', x: 405, y: 549, w: 79, h: 23, r: 7, fill: '#101B33', stroke: '#1E2E4C' });
  txt(root, { x: 414, cy: 560.5, t: 'This Month', s: 9, c: '#B8C2D4' });
  icon(root, { i: 'chevron-down', cx: 474, cy: 560.5, s: 10, c: '#7D859E', sw: 2 });

  txt(root, { x: 196, cy: 597, t: '$ 8,547,896', s: 18.5, w: B, c: C.white });
  delta(root, { x: 195, cy: 620, t: '12.5%', s: 9.5, ts: 9.5 });
  txt(root, { x: 236, cy: 620, t: 'from last month', s: 9.5, c: '#8A94AC' });

  /* grid + axis */
  var gx0 = 225, gx1 = 495;
  var ylabels = [['$10M', 646], ['$7.5M', 671], ['$5M', 696], ['$2.5M', 721], ['$0', 746]];
  ylabels.forEach(function (l) {
    box(root, { name: 'grid', x: gx0, y: l[1], w: gx1 - gx0, h: 1, fill: '#0D1930' });
    txt(root, { right: 218, cy: l[1], t: l[0], s: 8, c: '#6B7A96' });
  });
  [['May 1', 245], ['May 8', 297], ['May 15', 352], ['May 22', 408], ['May 29', 464]].forEach(function (l) {
    txt(root, { centerX: l[1], cy: 763, t: l[0], s: 8.5, c: '#6B7A96' });
  });

  /* đường doanh thu — toạ độ trace trực tiếp từ ảnh gốc */
  var pts = REV, base = 748;
  var px0 = pts[0][0], px1 = pts[pts.length - 1][0];
  path(root, {
    name: 'area', d: poly(pts) + ' L ' + px1 + ' ' + base + ' L ' + px0 + ' ' + base + ' Z',
    grad: lin(90, [['#2F63EE', 0, 0.6], ['#1E3A8A', 0.55, 0.24], ['#0B1E44', 1, 0.02]])
  });
  path(root, { name: 'line', wind: 'NONE', d: poly(pts), stroke: '#3B6FF6', sw: 1.8, effects: [glow('#3B82F6', 7, 0.6)] });

  /* marker */
  var mx = 431, my = 662.5;
  path(root, {
    name: 'marker line', wind: 'NONE', d: 'M ' + mx + ' ' + (my + 4) + ' L ' + mx + ' ' + base,
    stroke: '#4B7BE8', sw: 1, dash: [3, 3], op: 0.7
  });
  ell(root, { name: 'marker glow', x: mx - 6, y: my - 6, w: 12, fill: '#3B82F6', fo: 0.22 });
  ell(root, { name: 'marker', x: mx - 3, y: my - 3, w: 6, fill: '#DCE9FF', stroke: '#3B82F6', sw: 1.2, effects: [glow('#60A5FA', 6, 0.8)] });

  box(root, {
    name: 'tooltip', x: 390, y: 607, w: 63, h: 38, r: 8,
    grad: lin(135, [['#12203C', 0], ['#0A1730', 1]]), stroke: '#22314F',
    effects: [glow('#000000', 10, 0.5, 3)]
  });
  txt(root, { x: 398, cy: 618, t: 'May 24', s: 8.5, c: '#8A94AC' });
  txt(root, { x: 398, cy: 634, t: '$ 8.54M', s: 11.5, w: B, c: C.white });

  /* footer stats */
  box(root, { name: 'rule', x: 195, y: 782, w: 288, h: 1, fill: '#0E1B33' });
  var st = [['Subscribers', '$4,847,292', '12.3%', C.green], ['Services', '$2,847,591', '11.7%', '#B8C2D4'],
  ['Products', '$853,013', '8.4%', C.green]];
  st.forEach(function (s, i) {
    var x = 202 + i * 105;
    if (i > 0) box(root, { name: 'sep', x: x - 22, y: 790, w: 1, h: 62, fill: '#0E1B33' });
    txt(root, { x: x, cy: 799, t: s[0], s: 9.5, c: '#7D859E' });
    txt(root, { x: x, cy: 818, t: s[1], s: 13, w: B, c: C.white });
    delta(root, { x: x, cy: 839, t: s[2], s: 9, ts: 9.5, c: s[3] === C.green ? C.green : '#B8C2D4' });
  });
}

/* =========================================================== */
function buildTopProjects() {
  panel(504, 534, 307, 337, 'Top Projects');
  txt(root, { x: 521, cy: 561, t: 'Top Projects', s: 11.5, w: SB, c: C.txt });
  box(root, { name: 'view all', x: 752, y: 550, w: 44, h: 20, r: 6, fill: '#0F2249', stroke: '#1E3A6B' });
  txt(root, { centerX: 774, cy: 560, t: 'View all', s: 8.5, w: M, c: C.blueLt });

  var projects = [
    ['folder-code', 'Project Phoenix', 0.89, '89%', '2 days left', ['#1D4ED8', '#4C9BFF'], ['#003C70', '#002A4E']],
    ['git-branch', 'AI Platform Migration', 0.76, '76%', '1 week left', ['#7C3AED', '#B478FF'], ['#1A1950', '#0E1035']],
    ['smartphone', 'Mobile App Redesign', 0.64, '64%', '3 days left', ['#0E9488', '#22E5B4'], ['#06342F', '#04231F']],
    ['bar-chart-3', 'Data Analytics Engine', 0.91, '91%', '5 days left', ['#4338CA', '#7C7FFF'], ['#161A4E', '#0E1036']],
    ['cloud-grid', 'Cloud Infrastructure', 0.58, '58%', '2 weeks left', ['#EA580C', '#FF9A4D'], ['#2E2420', '#1A1616']]
  ];
  projects.forEach(function (p, i) {
    var top = 591 + i * 51.5;
    box(root, {
      name: 'tile', x: 520, y: top + 2, w: 30, h: 30, r: 9,
      grad: lin(135, [[p[6][0], 0], [p[6][1], 1]]), stroke: p[5][1], so: 0.3
    });
    icon(root, { i: p[0], cx: 535, cy: top + 17, s: 16, c: p[5][1], sw: 1.9 });
    txt(root, { x: 559, cy: top + 12, t: p[1], s: 11, c: '#EAEFF7' });
    txt(root, { right: 736, cy: top + 12, t: p[3], s: 10, w: M, c: '#B8C2D4' });
    txt(root, { right: 796, cy: top + 12, t: p[4], s: 8.5, c: '#6B7A96' });
    bar(root, { x: 559, y: top + 26, w: 179, h: 4, p: p[2], c1: p[5][0], c2: p[5][1] });
    if (i < 4) box(root, { name: 'rule', x: 520, y: top + 41, w: 275, h: 1, fill: '#0D1930' });
  });
}

/* =========================================================== */
function buildResource() {
  panel(817, 534, 310, 337, 'Resource Utilization');
  txt(root, { x: 836, cy: 561, t: 'Resource Utilization', s: 11.5, w: SB, c: C.txt });

  var cx = 900, cy = 681;
  ell(root, { name: 'donut glow', x: cx - 82, y: cy - 82, w: 164, fill: '#1E3A8A', fo: 0.14 });
  var rings = [
    { rOut: 71.5, th: 7.5, from: -4, sweep: 210, g: lin(60, [['#3B82F6', 0], ['#6366F1', 0.5], ['#A855F7', 1]]), gl: '#7C4DF0' },
    { rOut: 59, th: 8, from: 185, sweep: 315, g: lin(60, [['#2F7BF6', 0], ['#4F6BF6', 0.5], ['#6366F1', 1]]), gl: '#3B82F6' },
    { rOut: 47, th: 8, from: 210, sweep: 285, g: lin(200, [['#22D3EE', 0], ['#38BDF8', 0.45], ['#3B82F6', 1]]), gl: '#22D3EE' }
  ];
  rings.forEach(function (r) {
    ring(root, { name: 'track', cx: cx, cy: cy, rOut: r.rOut, th: r.th, from: 0, sweep: 359.9, fill: '#0C1B33' });
  });
  rings.forEach(function (r) {
    ring(root, {
      name: 'arc', cx: cx, cy: cy, rOut: r.rOut, th: r.th, from: r.from, sweep: r.sweep,
      grad: r.g, effects: [glow(r.gl, 10, 0.35)]
    });
  });
  ell(root, { name: 'hub', x: cx - 39, y: cy - 39, w: 78, fill: '#030F1F' });
  txt(root, { centerX: cx, cy: cy - 8, t: '78%', s: 19, w: B, c: C.white });
  txt(root, { centerX: cx, cy: cy + 14, t: 'Total Usage', s: 9, c: '#7D859E' });

  var legend = [
    ['CPU Usage', '78%', '12%', false, '#4F6BF6', 615],
    ['Memory Usage', '65%', '8 %', false, '#C084FC', 662],
    ['Storage Usage', '89%', '15%', false, '#93B4F8', 711],
    ['Network Usage', '45%', '5 %', true, '#E9A8F0', 760]
  ];
  legend.forEach(function (l) {
    ell(root, { name: 'dot', x: 985, y: l[5] - 4, w: 8, fill: l[4], effects: [glow(l[4], 6, 0.7)] });
    txt(root, { x: 1000, cy: l[5], t: l[0], s: 10, c: '#C3CCDC' });
    txt(root, { x: 1000, cy: l[5] + 18, t: l[1], s: 11, w: M, c: '#EAEFF7' });
    delta(root, { x: 1063, cy: l[5] + 18, t: l[2], s: 9, ts: 9.5, down: l[3] });
  });
}

/* =========================================================== */
function buildAssistant() {
  box(root, {
    name: 'AI Assistant panel', x: 1363, y: 60, w: 298, h: 821, r: 14,
    grad: lin(90, [['#041126', 0], ['#020C1E', 1]]), stroke: '#132238'
  });
  icon(root, { i: 'assistant', cx: 1391, cy: 89, s: 21, c: '#5B9DF9', sw: 1.8, effects: [glow('#3B82F6', 8, 0.6)] });
  txt(root, { x: 1411, cy: 89, t: 'AI Assistant', s: 13, w: SB, c: C.white });
  box(root, { name: 'beta', x: 1489, y: 82, w: 42, h: 15, r: 7.5, fill: '#101A44', stroke: '#33409B' });
  txt(root, { x: 1494, cy: 89.5, t: 'BETA', s: 7.5, w: SB, ls: 0.6, c: '#8B9BFF' });
  icon(root, { i: 'chevron-down', cx: 1524, cy: 90, s: 7, c: '#8B9BFF', sw: 2.6 });
  icon(root, { i: 'chevron-up', cx: 1630, cy: 89, s: 14, c: '#93A0BC', sw: 2 });

  /* greeting */
  box(root, {
    name: 'greeting', x: 1375, y: 119, w: 274, h: 58, r: 10,
    grad: lin(135, [['#071731', 0], ['#040F23', 1]]), stroke: '#132039'
  });
  icon(root, { i: 'hexagon-node', cx: 1404, cy: 148, s: 34, c: '#8B5CF6', sw: 1.4, effects: [glow('#8B5CF6', 12, 0.8)] });
  txt(root, { x: 1432, cy: 137, t: 'Hello Alex! 👋', s: 10.5, w: SB, c: C.white });
  txt(root, { x: 1432, cy: 153, t: "I'm your AI assistant. How can I help you today?", s: 9, c: '#93A0BC', wd: 208, grow: true });

  /* chat bubbles */
  bubbleUser(1421, 189, 228, 45, 'Show me revenue trends for the last 6 months.', '15.41');
  botBubble(1375, 244, 215, 68, "Here's the revenue trend for the last 6 months.",
    'View Revenue Report', 'trending-up', '#A855F7', '15.41', 276, 151);
  bubbleUser(1453, 324, 196, 45, 'Which projects are at risk this month?', '15.42');
  botBubble(1375, 376, 205, 84, "I've identified 3 projects at risk based on current metrics.",
    'View At-Risk Projects', 'alert-triangle', '#F5B31B', '15.42', 422, 157);

  /* quick actions */
  var qa = [
    ['sparkles', 'Ask AI', '#22D3EE'],
    ['file-text', 'Generate Report', '#C084FC'],
    ['settings', 'Run Simulation', '#2DD4BF']
  ];
  qa.forEach(function (q, i) {
    var x = 1375 + i * 93;
    box(root, {
      name: q[1], x: x, y: 484, w: 88, h: 74, r: 10,
      grad: lin(135, [['#071731', 0], ['#040F23', 1]]), stroke: '#132039'
    });
    icon(root, { i: q[0], cx: x + 44, cy: 512, s: 24, c: q[2], sw: 1.7, effects: [glow(q[2], 10, 0.55)] });
    txt(root, { centerX: x + 44, cy: 540, t: q[1], s: 10, w: M, c: '#E4E9F2' });
  });

  /* suggested prompts */
  box(root, {
    name: 'suggested', x: 1375, y: 566, w: 274, h: 172, r: 10,
    grad: lin(135, [['#051328', 0], ['#030D1F', 1]]), stroke: '#111E36'
  });
  txt(root, { x: 1389, cy: 590, t: 'Suggested Prompts', s: 11.5, w: SB, c: C.white });
  var prompts = [
    ['sparkles', 'Analyze system performance over time', '#8B9BFF'],
    ['clock', 'Forecast revenue for next quarter', '#8B9BFF'],
    ['users-solid', 'Show top performing AI models', '#8B9BFF'],
    ['clipboard-list', 'Identify cost optimization opportunities', '#8B9BFF']
  ];
  prompts.forEach(function (p, i) {
    var y = 610 + i * 31.5;
    box(root, { name: p[1], x: 1387, y: y, w: 250, h: 25, r: 7, fill: '#0A1831', stroke: '#16253F' });
    icon(root, { i: p[0], cx: 1399, cy: y + 12.5, s: 11, c: p[2], sw: 1.8 });
    txt(root, { x: 1413, cy: y + 12.5, t: p[1], s: 9, c: '#B8C2D4' });
  });

  /* input */
  box(root, {
    name: 'input', x: 1375, y: 805, w: 274, h: 36, r: 10,
    fill: '#07172F', stroke: '#17283F'
  });
  txt(root, { x: 1388, cy: 823, t: 'Ask anything...', s: 9.5, c: '#6B7A96' });
  icon(root, { i: 'mic', cx: 1601, cy: 823, s: 15, c: '#93A0BC', sw: 1.8 });
  ell(root, { name: 'send', x: 1616, y: 809, w: 28, fill: '#2563EB', effects: [glow('#2563EB', 10, 0.7)] });
  icon(root, { i: 'send-arrow', cx: 1630, cy: 823, s: 14, c: ON_ACCENT, sw: 2.1 });
  txt(root, { centerX: 1512, cy: 856, t: 'AI responses may be inaccurate. Verify important information.', s: 8, c: '#46536F' });
}

function bubbleUser(x, y, w, h, text, time) {
  box(root, {
    name: 'user msg', x: x, y: y, w: w, h: h, r: [10, 10, 3, 10],
    grad: lin(135, [['#0D2452', 0], ['#0A1B3E', 1]]),
    stroke: '#1C3568'
  });
  txt(root, { x: x + 11, y: y + 8, t: text, s: 9.5, c: '#EAEFF7', wd: w - 22, grow: true, lh: 14 });
  txt(root, { right: x + w - 22, cy: y + h - 10, t: time, s: 7.5, c: '#8FA8D8' });
  icon(root, { i: 'check-check', cx: x + w - 14, cy: y + h - 10, s: 10, c: C.greenBr, sw: 2.4 });
}

function botBubble(x, y, w, h, text, btnLabel, btnIcon, btnColor, time, btnY, btnW) {
  box(root, {
    name: 'bot msg', x: x, y: y, w: w, h: h, r: [10, 10, 10, 3],
    grad: lin(135, [['#071731', 0], ['#040F23', 1]]), stroke: '#13223C'
  });
  txt(root, { x: x + 10, y: y + 8, t: text, s: 9, c: '#C3CCDC', wd: w - 18, grow: true, lh: 14 });
  box(root, {
    name: btnLabel, x: x + 9, y: btnY, w: btnW, h: 24, r: 7,
    fill: '#0C1D3D', stroke: '#1E3562'
  });
  icon(root, { i: btnIcon, cx: x + 24, cy: btnY + 12, s: 13, c: btnColor, sw: 1.9 });
  txt(root, { x: x + 36, cy: btnY + 12, t: btnLabel, s: 9.5, w: M, c: '#EAEFF7' });
  txt(root, { right: x + w - 10, cy: y + h - 10, t: time, s: 7.5, c: '#7D8AA6' });
}

/* =========================================================== */
function buildFooter() {
  box(root, { name: 'footer bg', x: 169, y: 881, w: 1503, h: 60, fill: C.page });
  box(root, { name: 'rule', x: 180, y: 881, w: 1480, h: 1, fill: '#08121F' });
  ell(root, { name: 'dot', x: 187, y: 903, w: 6, fill: C.greenBr, effects: [glow(C.greenBr, 6, 0.9)] });
  txt(root, { x: 198, cy: 906, t: 'System Status:', s: 9, c: '#586881' });
  txt(root, { x: 262, cy: 906, t: 'AI Systems Operational', s: 9, w: M, c: '#16C79A' });
  txt(root, { x: 420, cy: 906, t: 'Last Backup:', s: 9, c: '#586881' });
  txt(root, { x: 476, cy: 906, t: '2 minutes ago', s: 9, c: '#93A0BC' });
  txt(root, { x: 598, cy: 906, t: 'Next Maintenance:', s: 9, c: '#586881' });
  txt(root, { x: 678, cy: 906, t: 'May 25, 2025 - 02:00 AM', s: 9, c: '#93A0BC' });
  txt(root, { x: 858, cy: 906, t: 'Timezone:', s: 9, c: '#586881' });
  txt(root, { x: 903, cy: 906, t: 'UTC - 0', s: 9, c: '#93A0BC' });
  txt(root, { right: 1610, cy: 906, t: '© 2025 Nexus Dashboard. All rights reserved.', s: 9, c: C.faint });
}

/* =========================================================== */
function buildBoard(theme, name, px, py) {
  THEME = theme;
  root = figma.createFrame();
  root.name = name;
  root.resizeWithoutConstraints(1672, 941);
  root.x = px;
  root.y = py;
  root.clipsContent = true;
  root.fills = [lin(120, [['#010818', 0], ['#000512', 1]])];
  figma.currentPage.appendChild(root);

  section('Sidebar', buildSidebar);
  section('Top bar', buildTopbar);
  section('KPI row', buildKPI);
  section('Global Overview', buildGlobalOverview);
  section('AI Performance Monitor', buildAIPerf);
  section('Real-time Activity', buildActivity);
  section('System Alerts', buildAlerts);
  section('Upcoming Events', buildEvents);
  section('Revenue Analytics', buildRevenue);
  section('Top Projects', buildTopProjects);
  section('Resource Utilization', buildResource);
  section('AI Assistant', buildAssistant);
  section('Footer', buildFooter);
  return root;
}

/* =========================================================== */
async function main() {
  await Promise.all([
    figma.loadFontAsync({ family: FONT, style: R }),
    figma.loadFontAsync({ family: FONT, style: M }),
    figma.loadFontAsync({ family: FONT, style: SB }),
    figma.loadFontAsync({ family: FONT, style: B })
  ]);

  var ox = Math.round(figma.viewport.center.x - 836);
  var oy = Math.round(figma.viewport.center.y - 470);

  var dark = buildBoard('dark', 'NEXUS Dashboard — Dark — 1672x941', ox, oy);
  var light = buildBoard('light', 'NEXUS Dashboard — Light — 1672x941', ox, oy + 1041);
  THEME = 'dark';

  /* reference screenshot next to the design */
  var refImg = figma.createImage(b64bytes(ASSETS.reference));
  var ref = figma.createFrame();
  ref.name = 'REFERENCE (anh goc) — de doi chieu, co the xoa';
  ref.resizeWithoutConstraints(1672, 941);
  ref.x = ox + 1792;
  ref.y = oy;
  ref.fills = [{ type: 'IMAGE', scaleMode: 'FILL', imageHash: refImg.hash }];
  figma.currentPage.appendChild(ref);

  figma.currentPage.selection = [dark, light];
  figma.viewport.scrollAndZoomIntoView([dark, light]);
  figma.closePlugin('Da tao xong 2 frame: Dark + Light.');
}

main().catch(function (e) {
  console.log(e);
  figma.closePlugin('Loi: ' + e.message);
});
