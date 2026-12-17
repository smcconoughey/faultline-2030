import * as THREE from 'three';

/* Painted texture atlas for characters: each kit owns a 512×512 block holding front, back, side and top views of the
   whole figure plus a sleeve strip and a weapon profile. Magenta marks team colour, pure green is cut out.
   The sheet is 4×4 blocks; the first four kits keep the top-left quarter, the next four the top-right, the national
   kits (each drawn over the figure of its `like` kit) fill the lower half. */
const SW = 2048, SZ = 2048, PX = 160 / .9;
const KITS = ['ranger', 'conscript', 'militia', 'worker', 'engineer', 'hacker', 'saboteur', 'tommy', 'sas', 'ratnik', 'spetsnaz', 'kpa', 'stormcorps'];
const ORG = i => [((i & 1) + ((i >> 2) & 1) * 2) * 512, (((i >> 1) & 1) + (i >> 3) * 2) * 512];
/* the figure each kit is modelled on (infantry.js shapes follow it) */
export const LIKE = { tommy: 'ranger', sas: 'engineer', ratnik: 'ranger', spetsnaz: 'engineer', kpa: 'conscript', stormcorps: 'conscript' };
export const REG = { front: [0, 0, 160, 352], back: [160, 0, 160, 352], side: [320, 0, 160, 352], sleeve: [480, 0, 32, 352], top: [0, 352, 160, 160], gun: [160, 352, 320, 100] };
export const uvOf = (kit, reg, u, v) => { const o = ORG(Math.max(0, KITS.indexOf(kit))), r = REG[reg]; return [(o[0] + r[0] + 1.5 + Math.min(1, Math.max(0, u)) * (r[2] - 3)) / SW, 1 - (o[1] + r[1] + 1.5 + (1 - Math.min(1, Math.max(0, v))) * (r[3] - 3)) / SZ]; };

const LOOK = {
  ranger: { base: '#b3a47c', camo: ['#7d6a4a', '#8a9062', '#d3c8a4', '#564c3a'], vest: '#8c7e58', vestD: '#6e6244', boot: '#7a6a50', skin: '#c99a78', head: 'helmet', hc: ['#a89a72', '#7d6a4a', '#8a9062', '#d3c8a4'], glove: '#4c483c', eyes: 'shades', pack: '#84764f', gun: 'm4' },
  conscript: { base: '#566640', camo: ['#36462c', '#6a5636', '#84905a', '#2a3424'], vest: '#3c4630', vestD: '#2c3424', boot: '#1e1e1c', skin: '#c9a080', head: 'helmet', hc: ['#4a5a38', '#36462c', '#6a5636', '#7c8a52'], glove: '#2a2c26', eyes: 'eyes', pack: null, gun: 'ak' },
  militia: { base: '#a8946c', camo: ['#9c8860', '#b4a078', '#94805a'], vest: '#5a442e', vestD: '#3e2e1e', boot: '#3a3028', skin: '#b98a64', head: 'wrap', hc: ['#8e3230', '#a84844', '#d8c8b0', '#6a2422'], glove: null, eyes: 'eyes', pack: null, gun: 'ak', legs: '#4c463e' },
  worker: { base: '#7c766a', camo: ['#746e62', '#868074'], vest: '#e88a1c', vestD: '#b86810', boot: '#2e2a26', skin: '#c49670', head: 'cap', hc: ['#e8b820', '#f0c838', '#c89810'], glove: '#d07818', eyes: 'eyes', pack: null, gun: null },
  engineer: { base: '#a39266', camo: ['#94865a', '#b0a074', '#877c52', '#9a9468'], vest: '#666b45', vestD: '#4b5133', boot: '#6e5e44', skin: '#c49670', head: 'helmet', hc: ['#74784f', '#5c6240', '#888a5e', '#666b45'], glove: '#b8923c', eyes: 'eyes', pack: '#5d623f', gun: 'mk18', knee: '#25262a' },
  hacker: { base: '#72845a', camo: ['#46593a', '#98a678', '#2e3a2a', '#5c7046'], digi: 1, vest: '#39432f', vestD: '#2a3224', boot: '#1e1e1c', skin: '#d2aa88', head: 'pcap', hc: ['#72845a', '#46593a', '#98a678', '#2e3a2a', '#5c7046'], glove: null, eyes: 'glasses', pack: null, radio: '#3a4432', gun: 'tablet', knee: 0 },
  /* British Army MTP, Osprey vest, Mk7 helmet */
  tommy: { base: '#a39a72', camo: ['#7a6e4c', '#5c6440', '#c4b88e', '#4a4232'], vest: '#857a56', vestD: '#675e40', boot: '#6e5c44', skin: '#d2a684', head: 'helmet', hc: ['#8c8460', '#6a6044', '#5c6440', '#b0a47c'], glove: '#3c3a32', eyes: 'eyes', pack: '#7c7250', gun: 'm4' },
  /* SAS: Crye multicam, plate carrier, ops-core helmet with NVG mount */
  sas: { base: '#8f8a6a', camo: ['#6c6448', '#a39c78', '#4f5038', '#b8ae8a'], vest: '#5c5a40', vestD: '#45442f', boot: '#4a4034', skin: '#c99a78', head: 'helmet', hc: ['#6e6a50', '#504c38', '#8c8664', '#5c5a40'], glove: '#26262a', eyes: 'shades', pack: '#5c5a40', gun: 'mk18', knee: '#2a2a26' },
  /* Ratnik: EMR digital flora, 6B45 vest, 6B47 helmet cover */
  ratnik: { base: '#6a7452', camo: ['#3e4a30', '#8a8e64', '#2c3424', '#5a5038'], digi: 1, vest: '#4c5638', vestD: '#38402a', boot: '#1e1e1c', skin: '#d0a888', head: 'helmet', hc: ['#5c664a', '#3e4a30', '#8a8e64', '#2c3424'], glove: '#2a2c26', eyes: 'eyes', pack: '#4c5638', gun: 'ak' },
  /* Spetsnaz: brown-green Gorka smock, balaclava under the helmet */
  spetsnaz: { base: '#5e5a40', camo: ['#4a4630', '#6e6848', '#3a3a28'], vest: '#3c3e2c', vestD: '#2c2e20', boot: '#1c1c1a', skin: '#2a2a28', head: 'helmet', hc: ['#4a4c38', '#3a3c2c', '#5c5e46', '#2e3024'], glove: '#1e1e1c', eyes: 'shades', pack: '#3c3e2c', gun: 'ak', knee: '#262620' },
  /* Korean People's Army: plain olive tunic, chest rig, steel helmet */
  kpa: { base: '#6c6c44', camo: ['#62623e', '#74744a'], vest: '#5a5232', vestD: '#463e24', boot: '#24201a', skin: '#d4ae8a', head: 'helmet', hc: ['#585a36', '#4a4c2e', '#666842', '#52542f'], glove: null, eyes: 'eyes', pack: null, gun: 'ak' },
  /* KPA storm troops: leaf-pattern camouflage, light rig */
  stormcorps: { base: '#6e6a48', camo: ['#3e4a2c', '#8a7a4e', '#2e3420', '#9a9464'], vest: '#4a4630', vestD: '#38341f', boot: '#24201a', skin: '#d4ae8a', head: 'helmet', hc: ['#4e5a34', '#3e4a2c', '#8a7a4e', '#2e3420'], glove: null, eyes: 'eyes', pack: null, gun: 'ak' },
  saboteur: { base: '#2d3037', camo: ['#272a30', '#353941', '#22242a'], vest: '#8a7a52', vestD: '#6a5c3c', boot: '#191817', skin: '#b98a64', head: 'hood', hc: ['#33363e', '#3d414a', '#26282e'], glove: '#17181a', eyes: 'eyes', pack: null, gun: null, legs: '#3f3a32', knee: 0, wrap: '#6e2a28' },
};
const HIVIS = '#d8e020', CORD = '#e87a1a';
const TEAM = '#e000e0', TEAMD = '#a000a0', KEY = '#00ff00';

function paint(cv) {
  const g = cv.getContext('2d'); let sd = 12345;
  const R = () => (sd = (sd * 16807) % 2147483647) / 2147483647, rr = (a, b) => a + (b - a) * R();
  const blob = (x, y, r, col) => { const n = 9, p = []; for (let i = 0; i < n; i++) { const a = i / n * 6.2832, q = r * rr(.55, 1.25); p.push([x + Math.cos(a) * q * 1.35, y + Math.sin(a) * q]); } g.fillStyle = col; g.beginPath(); g.moveTo((p[0][0] + p[n - 1][0]) / 2, (p[0][1] + p[n - 1][1]) / 2); for (let i = 0; i < n; i++) { const q = p[(i + 1) % n]; g.quadraticCurveTo(p[i][0], p[i][1], (p[i][0] + q[0]) / 2, (p[i][1] + q[1]) / 2); } g.fill(); };
  const camo = (w, h, base, cols, dens = 1, rs = 1) => { g.fillStyle = base; g.fillRect(0, 0, w, h); const n = Math.round(w * h / 170 * dens); for (let i = 0; i < n; i++) blob(R() * w, R() * h, rr(4, 11) * rs * (i % 5 === 4 ? .5 : 1), cols[i % cols.length]); };
  const digi = (w, h, base, cols, c = 3) => { g.fillStyle = base; g.fillRect(0, 0, w, h); const n = Math.round(w * h / 330); for (let i = 0; i < n; i++) { let x = Math.floor(R() * w / c), y = Math.floor(R() * h / c); g.fillStyle = cols[i % cols.length]; for (let k = i % 3 ? 7 : 3; k--;) { g.fillRect(x * c, y * c, c * (R() < .4 ? 2 : 1), c); R() < .5 ? x += R() < .5 ? 1 : -1 : y += R() < .5 ? 1 : -1; } } };
  const box = (x, y, w, h, r, fill, o = {}) => { g.save(); if (o.sh !== 0) { g.shadowColor = 'rgba(0,0,0,.55)'; g.shadowBlur = o.sh ?? 5; g.shadowOffsetY = o.sy ?? 2; } g.fillStyle = fill; g.beginPath(); g.roundRect(x, y, w, h, r); g.fill(); g.restore(); if (o.line !== 0) { g.strokeStyle = o.line || 'rgba(0,0,0,.45)'; g.lineWidth = 1; g.beginPath(); g.roundRect(x + .5, y + .5, w - 1, h - 1, r); g.stroke(); } if (o.hi !== 0) { g.strokeStyle = 'rgba(255,255,255,.22)'; g.beginPath(); g.moveTo(x + r, y + 1.5); g.lineTo(x + w - r, y + 1.5); g.stroke(); } };
  const round = (x0, x1, y0, y1, a = .4) => { const gr = g.createLinearGradient(x0, 0, x1, 0); gr.addColorStop(0, `rgba(0,0,0,${a})`); gr.addColorStop(.28, 'rgba(0,0,0,0)'); gr.addColorStop(.5, `rgba(255,255,255,${a * .28})`); gr.addColorStop(.72, 'rgba(0,0,0,0)'); gr.addColorStop(1, `rgba(0,0,0,${a})`); g.fillStyle = gr; g.fillRect(x0, y0, x1 - x0, y1 - y0); };
  const fade = (x, y, w, h, a0, a1) => { const gr = g.createLinearGradient(0, y, 0, y + h); gr.addColorStop(0, `rgba(0,0,0,${a0})`); gr.addColorStop(1, `rgba(0,0,0,${a1})`); g.fillStyle = gr; g.fillRect(x, y, w, h); };
  const line = (pts, col, w = 1) => { g.strokeStyle = col; g.lineWidth = w; g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); g.stroke(); };
  const pouch = (x, y, w, h, col) => { box(x, y, w, h, 2.5, col); g.fillStyle = 'rgba(0,0,0,.22)'; g.fillRect(x + 1, y + h * .36, w - 2, 1.4); g.fillStyle = 'rgba(0,0,0,.5)'; g.fillRect(x + w / 2 - 1.5, y + h * .36, 3, 4); };
  const molle = (x, y, w, h) => { for (let yy = y + 5; yy < y + h - 2; yy += 7) { g.fillStyle = 'rgba(0,0,0,.2)'; g.fillRect(x + 2, yy, w - 4, 1.2); g.fillStyle = 'rgba(255,255,255,.1)'; g.fillRect(x + 2, yy + 1.2, w - 4, 1); } };
  const Y = y => (1.98 - y) * PX, D = v => v * PX;
  const HS = .84, head = cx => { g.save(); g.translate(cx, Y(1.55)); g.scale(HS, HS); g.translate(-cx, -Y(1.55)); };
  g.fillStyle = '#7a756a'; g.fillRect(0, 0, SW, SZ); let sd4 = 0;
  const region = (r, fn) => { g.save(); g.beginPath(); g.rect(r[0], r[1], r[2], r[3]); g.clip(); g.translate(r[0], r[1]); fn(r[2], r[3]); g.restore(); };

  KITS.forEach((name, ki) => {
    const L = LOOK[name], kit = LIKE[name] || name, legsCol = L.legs;
    g.save(); g.translate(...ORG(ki));
    const fabric = (w, h) => { if (L.digi) digi(w, h, L.base, L.camo); else camo(w, h, L.base, L.camo, kit === 'ranger' || kit === 'conscript' ? 1 : .35, kit === 'conscript' ? .8 : 1); if (legsCol) { g.fillStyle = legsCol; g.fillRect(0, Y(.9), w, h); for (let i = 0; i < 30; i++) { g.fillStyle = `rgba(${i & 1 ? '255,255,255,.05' : '0,0,0,.1'})`; g.fillRect(R() * w, Y(.9) + R() * D(.9), rr(2, 5), rr(10, 40)); } } };
    const headgear = (cx, rx, view) => {
      const yb = Y(view === 'front' ? 1.745 : 1.72), yt = Y(1.935);
      if (L.head === 'pcap') {
        /* soft patrol cap: straight crown, flat top, stitched band */
        const yc = Y(1.895); g.save(); g.beginPath(); g.roundRect(cx - rx, yc, rx * 2, yb - yc, [7, 7, 0, 0]); g.clip(); digi(160, 80, L.hc[0], L.hc.slice(1));
        round(cx - rx, cx + rx, yc, yb, .45); fade(cx - rx, yc, rx * 2, yb - yc, 0, .22); g.fillStyle = 'rgba(0,0,0,.22)'; g.fillRect(cx - rx, yc + 5, rx * 2, 1.2); g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(cx - rx, yb - 4, rx * 2, 4);
        if (view === 'front') box(cx - 5.5, yc + 9, 11, 8, 1.5, TEAM, { sh: 0, line: 'rgba(0,0,0,.5)' });
        if (view === 'back') { g.fillStyle = 'rgba(0,0,0,.55)'; g.beginPath(); g.ellipse(cx, yb, 9, 7, 0, Math.PI, 0); g.fill(); g.fillStyle = L.vestD; g.fillRect(cx - 9, yb - 3, 18, 3); }
        g.restore(); line([[cx - rx, yb], [cx + rx, yb]], 'rgba(0,0,0,.6)', 1.6); return;
      }
      g.save(); g.beginPath(); g.ellipse(cx, yb, rx, yb - yt, 0, Math.PI, 0); g.closePath(); g.clip();
      if (L.head === 'helmet') { camo(160, 80, L.hc[0], L.hc.slice(1), 1.2, .7); }
      else if (L.head === 'wrap') { g.fillStyle = L.hc[0]; g.fillRect(0, 0, 160, 80); for (let i = -6; i < 30; i++) { line([[i * 7, yt - 4], [i * 7 + 40, yb + 6]], L.hc[1], 1.2); line([[i * 7 + 40, yt - 4], [i * 7, yb + 6]], L.hc[3], 1); } for (let i = 0; i < 5; i++) line([[cx - rx, yt + 6 + i * 7 + R() * 3], [cx + rx, yt + 4 + i * 7 + R() * 3]], 'rgba(0,0,0,.25)', 1.2); }
      else { g.fillStyle = L.hc[0]; g.fillRect(0, 0, 160, 80); g.fillStyle = L.hc[1]; g.fillRect(cx - 5, yt, 10, yb - yt); g.fillStyle = L.hc[2]; g.fillRect(cx - rx, yb - 5, rx * 2, 5); }
      round(cx - rx, cx + rx, yt, yb, .5); fade(cx - rx, yt, rx * 2, (yb - yt), 0, .28);
      g.fillStyle = TEAM; g.fillRect(cx - rx, yb - (L.head === 'cap' ? 12 : 9.5), rx * 2, 5.5); g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(cx - rx, yb - 3.5, rx * 2, 3.5);
      g.restore(); line([[cx - rx, yb], [cx + rx, yb]], 'rgba(0,0,0,.6)', 1.6);
    };
    /* hood drawn up over the head; from the front only the eyes show between its rim and the face wrap */
    const hood = (cx, cy, view) => {
      const ey = cy - 5, hy0 = Y(1.72), side = view === 'side', ox = side ? cx - 10 : cx, rx = D(side ? .2 : .175), ry = D(.24);
      if (view === 'front') {
        g.fillStyle = 'rgba(0,0,0,.42)'; g.beginPath(); g.ellipse(cx, ey - 6.5, 20, 5.5, 0, 0, 6.3); g.fill();
        g.fillStyle = L.wrap; g.beginPath(); g.moveTo(cx - 21, ey + 5.5); g.quadraticCurveTo(cx, ey + 1, cx + 21, ey + 5.5); g.lineTo(cx + 19, ey + 29); g.lineTo(cx - 19, ey + 29); g.closePath(); g.fill();
        for (let i = 0; i < 8; i++) line([[cx - 22 + i * 6, ey + 4], [cx - 19 + i * 6, ey + 29]], 'rgba(255,255,255,.1)', 1);
        for (let i = 0; i < 4; i++) line([[cx - 20, ey + 10 + i * 5 + R() * 2], [cx + 20, ey + 9 + i * 5 + R() * 2]], 'rgba(0,0,0,.32)', 1.2);
        line([[cx, ey + 4], [cx, ey + 13]], 'rgba(255,255,255,.12)', 2.4);
      }
      g.save(); g.beginPath(); g.ellipse(ox, hy0, rx, ry, 0, 0, 6.3); if (view === 'front') g.ellipse(cx, ey + 9, 19.5, 18, 0, 0, 6.3); g.clip('evenodd');
      g.fillStyle = L.hc[0]; g.fillRect(ox - rx, hy0 - ry, rx * 2, ry * 2);
      for (const s of [-1, 1]) for (let i = 0; i < 3; i++) { g.strokeStyle = i & 1 ? 'rgba(255,255,255,.09)' : 'rgba(0,0,0,.32)'; g.lineWidth = 1.4; g.beginPath(); g.moveTo(ox + s * (4 + i * 6), hy0 - ry + 3); g.quadraticCurveTo(ox + s * rx * (.72 + i * .12), hy0, ox + s * (10 + i * 7), hy0 + ry); g.stroke(); }
      round(ox - rx, ox + rx, hy0 - ry, hy0 + ry, .5); fade(ox - rx, hy0 - ry, rx * 2, ry * 2, 0, .3);
      if (view !== 'side') line([[ox, hy0 - ry], [ox, view === 'front' ? ey - 9 : hy0 + ry]], 'rgba(0,0,0,.38)', 1.3);
      if (side) {
        g.fillStyle = 'rgba(0,0,0,.6)'; g.beginPath(); g.ellipse(cx + 21, ey + 1, 7, 12, 0, 0, 6.3); g.fill(); g.fillStyle = L.skin; g.fillRect(cx + 17, ey - 5, 9, 8); g.fillStyle = '#22160f'; g.fillRect(cx + 19, ey - 3, 3.5, 2.6);
        g.fillStyle = L.wrap; g.fillRect(cx + 13, ey + 3, 14, 24); line([[cx + 13, ey + 3], [cx + 12, Y(1.5)]], 'rgba(0,0,0,.5)', 1.4);
      }
      g.restore();
      if (view === 'front') { g.strokeStyle = 'rgba(0,0,0,.7)'; g.lineWidth = 2.6; g.beginPath(); g.ellipse(cx, ey + 9, 20, 18.5, 0, 0, 6.3); g.stroke(); g.strokeStyle = 'rgba(255,255,255,.1)'; g.lineWidth = 1; g.beginPath(); g.ellipse(cx, ey + 9, 22.5, 21, 0, 0, 6.3); g.stroke(); }
    };
    /* ribbed hem of the saboteur's jacket hanging over the trousers */
    const hem = (x0, w) => { g.fillStyle = L.base; g.fillRect(x0, Y(.97), w, D(.14)); g.fillStyle = 'rgba(0,0,0,.28)'; g.fillRect(x0, Y(.9), w, D(.07)); for (let x = x0 + 2; x < x0 + w; x += 4) line([[x, Y(.9)], [x, Y(.83)]], 'rgba(255,255,255,.07)', 1); line([[x0, Y(.9)], [x0 + w, Y(.9)]], 'rgba(0,0,0,.5)', 1.3); line([[x0, Y(.83)], [x0 + w, Y(.83)]], 'rgba(0,0,0,.7)', 2); };
    const boots = (x0, x1) => { g.fillStyle = L.boot; g.fillRect(x0, Y(.21), x1 - x0, D(.21)); g.fillStyle = 'rgba(0,0,0,.6)'; g.fillRect(x0, Y(.035), x1 - x0, D(.035)); g.fillStyle = 'rgba(0,0,0,.35)'; g.fillRect(x0, Y(.215), x1 - x0, 2); };

    region(REG.front, (w, h) => {
      const X = x => (x + .45) * PX;
      fabric(w, h);
      for (const s of [-1, 1]) {
        const cx = X(s * .13); round(X(s * .13 - .12), X(s * .13 + .12), Y(.9), Y(.18), .45);
        for (let i = 0; i < 4; i++) line([[cx - 14, Y(.62 - i * .07) + R() * 3], [cx + 12, Y(.6 - i * .07) + R() * 4]], 'rgba(0,0,0,.16)', 1.3);
        if (L.knee !== 0) { box(cx - 11, Y(.59), 22, D(.17), 5, '#3c3b36'); line([[cx - 8, Y(.53)], [cx + 8, Y(.53)]], 'rgba(255,255,255,.14)', 1); line([[cx - 11, Y(.47)], [cx + 11, Y(.47)]], 'rgba(0,0,0,.4)', 2); }
        if (kit === 'engineer') { box(cx - 15, Y(.605), 30, D(.21), 7, L.knee, { sh: 4 }); g.fillStyle = '#46484c'; g.beginPath(); g.ellipse(cx, Y(.51), 9.5, 10.5, 0, 0, 6.3); g.fill(); g.fillStyle = 'rgba(255,255,255,.16)'; g.beginPath(); g.ellipse(cx - 2, Y(.53), 4.5, 4, 0, 0, 6.3); g.fill(); for (const yy of [.59, .43]) line([[cx - 15, Y(yy)], [cx + 15, Y(yy)]], L.vestD, 2.4); }
        box(cx + s * 9 - 6, Y(.8), 12, D(.16), 2, 'rgba(0,0,0,.12)', { sh: 0, hi: 0 });
      }
      g.fillStyle = 'rgba(0,0,0,.7)'; g.fillRect(X(-.022), Y(.8), D(.044), D(.8)); boots(0, w);
      for (const s of [-1, 1]) { const cx = X(s * .13); for (let i = 0; i < 4; i++) line([[cx - 6, Y(.17 - i * .035)], [cx + 6, Y(.17 - i * .035)]], 'rgba(255,255,255,.3)', 1); round(cx - 16, cx + 16, Y(.21), Y(0), .4); }
      round(X(-.27), X(.27), Y(1.52), Y(.86), .38);
      if (kit === 'worker') {
        box(X(-.25), Y(1.5), D(.5), D(.52), 5, L.vest); g.fillStyle = L.base; g.beginPath(); g.moveTo(X(-.07), Y(1.5) - 1); g.lineTo(X(0), Y(1.2)); g.lineTo(X(.07), Y(1.5) - 1); g.fill(); line([[X(0), Y(1.2)], [X(0), Y(.98)]], 'rgba(0,0,0,.5)', 1.4);
        for (const yy of [1.12, 1.3]) { g.fillStyle = '#e8e8dc'; g.fillRect(X(-.25), Y(yy), D(.5), 6); g.fillStyle = 'rgba(0,0,0,.2)'; g.fillRect(X(-.25), Y(yy) + 6, D(.5), 1.5); }
        box(X(.06), Y(1.08), 20, 16, 2, L.vestD); round(X(-.25), X(.25), Y(1.5), Y(.98), .3);
      } else if (kit === 'militia') {
        for (let i = 0; i < 7; i++) line([[X(-.2 + R() * .4), Y(1.45)], [X(-.22 + R() * .44), Y(.96)]], 'rgba(0,0,0,.12)', 1.6);
        line([[X(0), Y(1.5)], [X(0), Y(1.3)]], 'rgba(0,0,0,.45)', 1.4); for (let i = 0; i < 3; i++) { g.fillStyle = '#d8d0b8'; g.fillRect(X(0) - 1.2, Y(1.46 - i * .06), 2.4, 2.4); }
        for (const s of [-1, 1]) box(X(s * .15) - 5, Y(1.5), 10, D(.36), 2, L.vest, { sh: 3 });
        box(X(-.24), Y(1.2), D(.48), D(.2), 3, L.vest); for (let i = 0; i < 4; i++) { const px = X(-.21 + i * .14) - 8; box(px, Y(1.24), 17, D(.26), 3, i & 1 ? L.vest : L.vestD); line([[px + 1, Y(1.24) + 12], [px + 16, Y(1.24) + 12]], 'rgba(0,0,0,.4)', 1.2); g.fillStyle = '#c8b070'; g.fillRect(px + 7, Y(1.24) + 11, 3, 3); }
      } else if (kit === 'hacker') {
        /* field blouse: open collar, placket, flapped chest pockets; the radio harness runs over it */
        for (let i = 0; i < 6; i++) line([[X(-.2 + R() * .4), Y(1.45)], [X(-.22 + R() * .44), Y(.98)]], 'rgba(0,0,0,.14)', 1.5);
        line([[X(0), Y(1.5)], [X(0), Y(.96)]], 'rgba(0,0,0,.5)', 1.4); for (let i = 0; i < 4; i++) { g.fillStyle = '#263020'; g.fillRect(X(0) - 1.4, Y(1.4 - i * .11), 2.8, 2.8); }
        for (const s of [-1, 1]) { const px = X(s * .12) - 12, py = Y(1.37); box(px, py, 24, D(.15), 2, 'rgba(0,0,0,.17)', { sh: 2, hi: 0 }); g.fillStyle = 'rgba(0,0,0,.3)'; g.beginPath(); g.moveTo(px, py); g.lineTo(px + 24, py); g.lineTo(px + 24, py + 6); g.lineTo(px + 12, py + 10); g.lineTo(px, py + 6); g.fill(); g.fillStyle = '#1e261a'; g.fillRect(px + 10.8, py + 5, 2.6, 2.6); }
        box(X(.065), Y(1.455), D(.11), D(.05), 1, TEAM, { sh: 0, line: 'rgba(0,0,0,.5)' }); box(X(-.175), Y(1.455), D(.11), D(.05), 1, '#c8c0a0', { sh: 0 }); for (let i = 0; i < 4; i++) { g.fillStyle = '#3a4030'; g.fillRect(X(-.165) + i * 4.4, Y(1.455) + 3, 2.6, 3); }
        for (const s of [-1, 1]) { box(X(s * .195) - 5.5, Y(1.53), 11, D(.57), 2, L.vest, { sh: 3 }); for (let i = 0; i < 5; i++) { g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(X(s * .195) - 4.5, Y(1.46 - i * .1), 9, 1.3); } }
        box(X(-.195), Y(1.2), D(.39), 7, 2, L.vest, { sh: 2 }); box(X(0) - 6, Y(1.2) - 1.5, 12, 10, 1.5, '#191b19'); g.fillStyle = '#8a8c84'; g.fillRect(X(0) - 1, Y(1.2), 2, 7);
        box(X(.195) - 7, Y(1.42), 14, 22, 3, '#17181a'); g.fillStyle = '#3c3e42'; g.fillRect(X(.195) - 4, Y(1.42) + 4, 8, 6); for (let i = 0; i < 7; i++) line([[X(.195) - 3 + (i & 1) * 6, Y(1.42) + 22 + i * 3], [X(.195) + 3 - (i & 1) * 6, Y(1.42) + 25 + i * 3]], '#101112', 1.3);
        for (const s of [-1, 1]) { g.fillStyle = L.camo[0]; g.beginPath(); g.moveTo(X(0), Y(1.43)); g.lineTo(X(s * .12), Y(1.55)); g.lineTo(X(s * .04), Y(1.565)); g.closePath(); g.fill(); line([[X(0), Y(1.43)], [X(s * .12), Y(1.55)]], 'rgba(0,0,0,.45)', 1.2); }
        g.fillStyle = L.skin; g.beginPath(); g.moveTo(X(-.045), Y(1.57)); g.lineTo(X(0), Y(1.46)); g.lineTo(X(.045), Y(1.57)); g.fill();
      } else if (kit === 'saboteur') {
        /* hooded jacket: zip, drawcords, slanted pockets; the satchel strap crosses to the hip */
        for (let i = 0; i < 10; i++) line([[X(-.22 + R() * .44), Y(1.46)], [X(-.22 + R() * .44), Y(.92)]], i & 1 ? 'rgba(255,255,255,.06)' : 'rgba(0,0,0,.28)', 1.6);
        line([[X(0), Y(1.5)], [X(0), Y(.84)]], 'rgba(0,0,0,.65)', 2.4); line([[X(0) + 1.5, Y(1.5)], [X(0) + 1.5, Y(.84)]], 'rgba(160,160,170,.4)', .8);
        for (const s of [-1, 1]) { line([[X(s * .2), Y(1.13)], [X(s * .09), Y(.98)]], 'rgba(0,0,0,.55)', 1.8); line([[X(s * .2), Y(1.13) - 1.6], [X(s * .09), Y(.98) - 1.6]], 'rgba(255,255,255,.08)', 1); line([[X(s * .03), Y(1.5)], [X(s * .045), Y(1.32)]], '#96948c', 1.4); g.fillStyle = '#b8b6ae'; g.fillRect(X(s * .045) - 1.3, Y(1.32), 2.6, 4.5); }
        line([[X(.2), Y(1.53)], [X(-.26), Y(.93)]], 'rgba(0,0,0,.5)', 11); line([[X(.2), Y(1.53)], [X(-.26), Y(.93)]], L.vest, 7.5); line([[X(.2) - 2.6, Y(1.53)], [X(-.26) - 2.6, Y(.93)]], 'rgba(0,0,0,.25)', 1); line([[X(.2) + 2.6, Y(1.53)], [X(-.26) + 2.6, Y(.93)]], 'rgba(255,255,255,.2)', 1);
        box(X(.02) - 6, Y(1.28) - 6, 12, 12, 2, '#3a3428', { sh: 2 }); box(X(.02) - 3.5, Y(1.28) - 3.5, 7, 7, 1, '#a8a498', { sh: 0 });
      } else {
        for (const s of [-1, 1]) box(X(s * .15) - 8, Y(1.53), 16, D(.14), 3, L.vest, { sh: 3 });
        box(X(-.235), Y(1.45), D(.47), D(.47), 6, L.vest); molle(X(-.235), Y(1.45), D(.47), D(.2));
        for (let i = -1; i <= 1; i++) pouch(X(i * .145) - 11, Y(1.2), 22, D(.2), i ? L.vest : L.vestD);
        box(X(-.02), Y(1.4), D(.2), D(.14), 2, L.vestD); box(X(-.21), Y(1.4), D(.14), D(.1), 1.5, TEAM, { line: 'rgba(0,0,0,.5)' });
        if (kit === 'ranger') { box(X(.15), Y(1.5), 9, D(.2), 2, '#2c2d2a'); line([[X(.17), Y(1.5)], [X(.19), Y(1.74)]], '#1a1a18', 1.4); }
        g.fillStyle = L.skin; g.beginPath(); g.moveTo(X(-.06), Y(1.53)); g.lineTo(X(0), Y(1.45)); g.lineTo(X(.06), Y(1.53)); g.fill();
        if (kit === 'engineer') {
          /* pack straps over the plate carrier, a marker strip, a roll of tape and cutters where a rifleman has magazines */
          for (const s of [-1, 1]) { box(X(s * .205) - 5, Y(1.53), 10, D(.5), 2, L.pack, { sh: 3 }); g.fillStyle = '#1e1f1c'; g.fillRect(X(s * .205) - 4, Y(1.31), 8, 5); }
          box(X(-.02), Y(1.4) - 6, D(.2), 5, 1, HIVIS, { sh: 0, line: 'rgba(0,0,0,.45)' });
          g.fillStyle = CORD; g.beginPath(); g.arc(X(-.145), Y(1.31), 6.5, 0, 6.3); g.fill(); g.strokeStyle = 'rgba(0,0,0,.4)'; g.lineWidth = 1; g.stroke(); g.fillStyle = '#2a2a24'; g.beginPath(); g.arc(X(-.145), Y(1.31), 2.6, 0, 6.3); g.fill();
          for (const dx of [-3, 3]) line([[X(.145) + dx, Y(1.2) - 7], [X(.145) + dx * .4, Y(1.2) + 3]], '#b83a28', 2.4);
        }
      }
      if (kit === 'saboteur') { hem(X(-.25), D(.5)); g.fillStyle = L.vest; g.fillRect(X(.3), Y(.97), w - X(.3), D(.33)); fade(X(.3), Y(.97), w - X(.3), D(.33), 0, .3); }
      else { box(X(-.24), Y(.95), D(.48), D(.085), 2, '#2e2c26', { sh: 3 }); box(X(-.03), Y(.945), D(.06), D(.075), 1, '#6a665a'); pouch(X(-.23), Y(.96), 15, 18, L.vestD); pouch(X(.15), Y(.96), 15, 18, L.vestD); }
      /* neck and face */
      head(X(0));
      g.fillStyle = L.skin; g.fillRect(X(-.07), Y(1.62), D(.14), D(.1)); fade(X(-.07), Y(1.62), D(.14), D(.1), .45, .1);
      const hx = X(0), hy = Y(1.69); g.fillStyle = L.skin; g.beginPath(); g.ellipse(hx, hy, D(.118), D(.15), 0, 0, 6.3); g.fill();
      const fg = g.createRadialGradient(hx - 3, hy - 4, 2, hx, hy, D(.16)); fg.addColorStop(0, 'rgba(255,235,215,.28)'); fg.addColorStop(.6, 'rgba(0,0,0,0)'); fg.addColorStop(1, 'rgba(60,20,10,.5)'); g.fillStyle = fg; g.fillRect(hx - 30, hy - 30, 60, 60);
      g.fillStyle = 'rgba(70,30,20,.3)'; g.fillRect(hx - 1.5, hy - 3, 3.4, 10); g.fillStyle = 'rgba(255,230,210,.3)'; g.fillRect(hx - 2.4, hy - 2, 1.4, 8); line([[hx - 4, hy + 9], [hx + 4, hy + 9]], 'rgba(40,10,5,.35)', 1.4);
      line([[hx - 6.5, hy + 14.5], [hx + 6.5, hy + 14.5]], 'rgba(60,20,15,.65)', 1.5); g.fillStyle = 'rgba(40,25,20,.22)'; g.beginPath(); g.ellipse(hx, hy + 17, D(.1), D(.06), 0, 0, 3.15); g.fill();
      if (L.eyes === 'shades') { box(hx - 17, hy - 9, 34, 9.5, 3.5, '#141516', { sh: 2 }); g.fillStyle = 'rgba(160,200,230,.5)'; g.fillRect(hx - 13, hy - 7.5, 7, 2); g.fillRect(hx + 4, hy - 7.5, 6, 2); }
      else for (const s of [-1, 1]) { g.fillStyle = 'rgba(50,25,18,.38)'; g.beginPath(); g.ellipse(hx + s * 8.5, hy - 5.5, 6.5, 4, 0, 0, 6.3); g.fill(); g.fillStyle = 'rgba(35,20,14,.75)'; g.fillRect(hx + s * 8.5 - 5.5, hy - 9.5, 11, 1.8); g.fillStyle = '#d8cfc2'; g.beginPath(); g.ellipse(hx + s * 8.5, hy - 5, 3.1, 1.35, 0, 0, 6.3); g.fill(); g.fillStyle = '#22160f'; g.beginPath(); g.arc(hx + s * 8.5, hy - 5, 1.35, 0, 6.3); g.fill(); }
      if (L.eyes === 'glasses') { for (const s of [-1, 1]) { g.fillStyle = 'rgba(200,225,240,.16)'; g.strokeStyle = '#121314'; g.lineWidth = 1.7; g.beginPath(); g.roundRect(hx + s * 8.7 - 7, hy - 10, 14, 10, 2.5); g.fill(); g.stroke(); line([[hx + s * 8.7 - 4, hy - 8], [hx + s * 8.7, hy - 8]], 'rgba(255,255,255,.5)', 1); } line([[hx - 2, hy - 6.5], [hx + 2, hy - 6.5]], '#121314', 1.7); }
      if (kit === 'conscript' || kit === 'militia') { g.fillStyle = 'rgba(30,22,18,.3)'; g.beginPath(); g.ellipse(hx, hy + 14, D(.105), D(.08), 0, 0, 3.15); g.fill(); }
      if (kit === 'worker') { g.fillStyle = 'rgba(50,40,34,.75)'; g.fillRect(hx - 8, hy + 10.5, 16, 3.2); }
      if (L.head === 'wrap') { box(hx - 23, Y(1.62), 46, D(.11), 6, L.hc[0], { sh: 4 }); for (let i = 0; i < 9; i++) line([[hx - 22 + i * 5.5, Y(1.62)], [hx - 18 + i * 5.5, Y(1.51)]], L.hc[1], 1); line([[hx - 22, Y(1.565)], [hx + 22, Y(1.575)]], 'rgba(0,0,0,.3)', 1.2); }
      else if (L.head === 'helmet' || L.head === 'cap') { line([[hx - 19, Y(1.745)], [hx - 13, hy + 20], [hx, hy + 25]], 'rgba(20,20,18,.7)', 1.6); line([[hx + 19, Y(1.745)], [hx + 13, hy + 20], [hx, hy + 25]], 'rgba(20,20,18,.7)', 1.6); }
      if (L.head === 'hood') hood(hx, hy, 'front'); else headgear(hx, D(.158), 'front');
      if (kit === 'engineer') { g.fillStyle = '#232427'; g.fillRect(hx - 26, Y(1.85), 52, 5.5); box(hx - 18, Y(1.872), 36, 12.5, 5, '#18191b', { sh: 2 }); for (const s of [-1, 1]) { box(hx + s * 8.2 - 6.6, Y(1.872) + 2.2, 13.2, 8, 3.2, '#9a7a34', { sh: 0, hi: 0 }); g.fillStyle = 'rgba(255,255,255,.5)'; g.fillRect(hx + s * 8.2 - 4, Y(1.872) + 3.6, 5, 1.5); } } if (kit === 'ranger') box(hx - 6, Y(1.86), 12, 10, 2, '#22231f', { sh: 2 }); if (kit === 'worker') box(hx - 7, Y(1.86), 14, 9, 1.5, TEAM, { sh: 0 }); g.restore();
    });

    region(REG.back, (w, h) => {
      const X = x => (.45 - x) * PX;
      fabric(w, h);
      for (const s of [-1, 1]) { const cx = X(s * .13); round(X(s * .13 + .12), X(s * .13 - .12), Y(.9), Y(.18), .45); for (let i = 0; i < 3; i++) line([[cx - 12, Y(.52 - i * .05)], [cx + 12, Y(.5 - i * .05) + R() * 3]], 'rgba(0,0,0,.2)', 1.3); if (L.knee !== 0) { line([[cx - 11, Y(.56)], [cx + 11, Y(.56)]], 'rgba(0,0,0,.35)', 2); line([[cx - 11, Y(.45)], [cx + 11, Y(.45)]], 'rgba(0,0,0,.35)', 2); } box(cx - 8, Y(.84), 16, D(.13), 2, 'rgba(0,0,0,.13)', { sh: 0, hi: 0 }); }
      g.fillStyle = 'rgba(0,0,0,.7)'; g.fillRect(X(.022), Y(.8), D(.044), D(.8)); boots(0, w); for (const s of [-1, 1]) round(X(s * .13) - 16, X(s * .13) + 16, Y(.21), Y(0), .4);
      round(X(.27), X(-.27), Y(1.52), Y(.86), .38);
      if (kit === 'worker') { box(X(.25), Y(1.5), D(.5), D(.52), 5, L.vest); for (const yy of [1.12, 1.3]) { g.fillStyle = '#e8e8dc'; g.fillRect(X(.25), Y(yy), D(.5), 6); } box(X(.1), Y(1.46), D(.2), D(.13), 2, TEAM, { line: 'rgba(0,0,0,.4)' }); round(X(.25), X(-.25), Y(1.5), Y(.98), .3); }
      else if (kit === 'militia') { for (let i = 0; i < 7; i++) line([[X(-.2 + R() * .4), Y(1.45)], [X(-.22 + R() * .44), Y(.96)]], 'rgba(0,0,0,.12)', 1.6); for (const s of [-1, 1]) line([[X(s * .15), Y(1.52)], [X(-s * .12), Y(1.02)]], L.vest, 9); box(X(.24), Y(1.2), D(.48), D(.14), 3, L.vest); box(X(.11), Y(1.44), D(.22), D(.14), 2, TEAM, { line: 'rgba(0,0,0,.45)' }); }
      else if (kit === 'hacker') {
        for (let i = 0; i < 6; i++) line([[X(-.2 + R() * .4), Y(1.45)], [X(-.22 + R() * .44), Y(.98)]], 'rgba(0,0,0,.14)', 1.5);
        for (const s of [-1, 1]) box(X(s * .195) - 5.5, Y(1.53), 11, D(.2), 2, L.vest, { sh: 3 });
        /* manpack radio: control panel on top, ribbed body with the team plate, battery box clipped on below */
        const rx0 = X(.16), rw = D(.32), ry0 = Y(1.42);
        box(rx0, ry0, rw, D(.44), 3, L.radio, { sh: 7 }); box(rx0 + 2, ry0 + 2, rw - 4, D(.1), 2, '#1e231b');
        for (let i = 0; i < 3; i++) { g.fillStyle = '#0c0d0c'; g.beginPath(); g.arc(rx0 + 9 + i * 10.5, ry0 + 10.5, 3.4, 0, 6.3); g.fill(); g.fillStyle = 'rgba(255,255,255,.3)'; g.fillRect(rx0 + 8.5 + i * 10.5, ry0 + 7.5, 1.2, 3); }
        g.fillStyle = '#58f078'; g.fillRect(rx0 + rw - 9, ry0 + 6, 3.4, 3.4); g.fillStyle = '#f0a030'; g.fillRect(rx0 + rw - 15, ry0 + 6, 3.4, 3.4); g.fillStyle = '#0c0d0c'; g.fillRect(rx0 + rw - 16, ry0 + 12, 11, 4);
        for (let i = 0; i < 7; i++) { g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(rx0 + 3, Y(1.31) + i * 4.6, rw - 6, 1.6); g.fillStyle = 'rgba(255,255,255,.09)'; g.fillRect(rx0 + 3, Y(1.31) + i * 4.6 + 1.6, rw - 6, 1); }
        box(rx0 + rw / 2 - D(.09), Y(1.285), D(.18), D(.1), 1.5, TEAM, { line: 'rgba(0,0,0,.5)' });
        box(rx0 + 1, Y(1.11), rw - 2, D(.125), 2, '#2a3125'); for (const s of [-1, 1]) { g.fillStyle = '#8c8e86'; g.fillRect(rx0 + rw / 2 + s * 16 - 2.5, Y(1.11) - 3, 5, 7); } line([[rx0 + 6, Y(1.04)], [rx0 + rw - 6, Y(1.04)]], 'rgba(0,0,0,.35)', 1.2);
        round(X(.16), X(-.16), ry0, Y(.98), .32);
      } else if (kit === 'saboteur') {
        for (let i = 0; i < 10; i++) line([[X(-.22 + R() * .44), Y(1.46)], [X(-.22 + R() * .44), Y(.92)]], i & 1 ? 'rgba(255,255,255,.06)' : 'rgba(0,0,0,.28)', 1.6);
        line([[X(0), Y(1.4)], [X(0), Y(.9)]], 'rgba(0,0,0,.4)', 1.4);
        line([[X(.2), Y(1.53)], [X(-.26), Y(.93)]], 'rgba(0,0,0,.5)', 11); line([[X(.2), Y(1.53)], [X(-.26), Y(.93)]], L.vest, 7.5); line([[X(.2) - 2.6, Y(1.53)], [X(-.26) - 2.6, Y(.93)]], 'rgba(255,255,255,.2)', 1); line([[X(.2) + 2.6, Y(1.53)], [X(-.26) + 2.6, Y(.93)]], 'rgba(0,0,0,.25)', 1);
        box(X(-.02), Y(1.38), D(.15), D(.085), 2, TEAM, { line: 'rgba(0,0,0,.5)' });
      }
      else {
        for (const s of [-1, 1]) box(X(s * .15) - 8, Y(1.53), 16, D(.14), 3, L.vest, { sh: 3 });
        box(X(.235), Y(1.45), D(.47), D(.47), 6, L.vest); molle(X(.235), Y(1.45), D(.47), D(.47)); box(X(.05), Y(1.47), D(.1), 7, 2, L.vestD);
        if (kit === 'engineer') {
          /* tool pack: lid with the team panel, compression straps, a reflective band; the shovel and det-cord ride on it */
          box(X(.24), Y(1.535), D(.48), D(.61), 10, L.pack, { sh: 7 }); molle(X(.24), Y(1.34), D(.48), D(.4)); box(X(.24), Y(1.535), D(.48), D(.17), 8, L.vestD); box(X(.12), Y(1.5), D(.24), D(.095), 2, TEAM, { line: 'rgba(0,0,0,.5)' });
          for (const s of [-1, 1]) { line([[X(s * .15), Y(1.37)], [X(s * .15), Y(.94)]], 'rgba(0,0,0,.45)', 3.4); g.fillStyle = '#1c1d1a'; g.fillRect(X(s * .15) - 3.5, Y(1.34), 7, 5.5); }
          g.fillStyle = HIVIS; g.fillRect(X(.24), Y(1.0), D(.48), 5.5); g.fillStyle = 'rgba(0,0,0,.35)'; g.fillRect(X(.24), Y(1.0) + 5.5, D(.48), 1.6); g.fillRect(X(.24), Y(1.0) - 1.4, D(.48), 1.4);
          round(X(.24), X(-.24), Y(1.535), Y(.925), .36);
        } else if (L.pack) { box(X(.2), Y(1.5), D(.4), D(.52), 8, L.pack, { sh: 7 }); box(X(.2), Y(1.5), D(.4), D(.15), 6, L.vestD); for (const s of [-1, 1]) line([[X(s * .1), Y(1.5)], [X(s * .1), Y(1.0)]], 'rgba(0,0,0,.4)', 3); pouch(X(.12), Y(1.26), D(.24), D(.2), L.vest); box(X(.1), Y(1.47), D(.2), D(.09), 2, TEAM, { line: 'rgba(0,0,0,.5)' }); round(X(.2), X(-.2), Y(1.5), Y(.98), .35); }
        else box(X(.13), Y(1.38), D(.26), D(.16), 2, TEAM, { line: 'rgba(0,0,0,.5)' });
      }
      if (kit === 'saboteur') { hem(X(.25), D(.5)); g.fillStyle = L.vest; g.fillRect(0, Y(.97), X(.3), D(.33)); fade(0, Y(.97), X(.3), D(.33), 0, .3); }
      else { box(X(.24), Y(.95), D(.48), D(.085), 2, '#2e2c26', { sh: 3 }); pouch(X(.2), Y(.97), 18, 20, L.vestD); pouch(X(-.08), Y(.97), 18, 20, L.vestD); }
      const hx = X(0), hy = Y(1.69); head(hx); g.fillStyle = L.skin; g.fillRect(X(.07), Y(1.62), D(.14), D(.1)); g.beginPath(); g.ellipse(hx, hy, D(.118), D(.15), 0, 0, 6.3); g.fill(); g.fillStyle = 'rgba(40,28,20,.7)'; g.beginPath(); g.ellipse(hx, hy - 3, D(.12), D(.13), 0, 0, 6.3); g.fill(); fade(X(.07), Y(1.62), D(.14), D(.1), .5, .15);
      if (L.head === 'wrap') { box(hx - 23, Y(1.64), 46, D(.14), 6, L.hc[0], { sh: 4 }); box(hx - 9, Y(1.56), 15, D(.26), 3, L.hc[0]); for (let i = 0; i < 4; i++) line([[hx - 8 + i * 4, Y(1.56)], [hx - 6 + i * 4, Y(1.31)]], L.hc[1], 1); }
      if (L.head === 'hood') hood(hx, hy, 'back'); else headgear(hx, D(.158), 'back');
      if (kit === 'engineer') { g.fillStyle = '#232427'; g.fillRect(hx - 26, Y(1.85), 52, 5.5); box(hx - 4, Y(1.855), 8, 7.5, 1.5, '#3a3c40', { sh: 0 }); }
      g.restore();
    });

    region(REG.side, (w, h) => {
      const Z = z => (z + .55) * PX;
      fabric(w, h);
      round(Z(-.14), Z(.14), Y(.9), Y(.18), .45); for (let i = 0; i < 4; i++) line([[Z(-.1), Y(.6 - i * .06)], [Z(.1), Y(.56 - i * .06) + R() * 3]], 'rgba(0,0,0,.16)', 1.3);
      box(Z(-.085), Y(.78), D(.17), D(.2), 2.5, 'rgba(0,0,0,.14)', { sh: 3, hi: 0 }); line([[Z(-.085), Y(.72)], [Z(.085), Y(.72)]], 'rgba(0,0,0,.35)', 1.2); g.fillStyle = 'rgba(0,0,0,.45)'; g.fillRect(Z(0) - 1.5, Y(.715), 3, 3);
      if (L.knee !== 0) { box(Z(.03), Y(.59), D(.11), D(.17), 5, '#3c3b36'); line([[Z(-.13), Y(.47)], [Z(.13), Y(.47)]], 'rgba(0,0,0,.4)', 2); }
      if (kit === 'engineer') { box(Z(.0), Y(.605), D(.15), D(.21), 7, L.knee, { sh: 4 }); for (const yy of [.59, .43]) line([[Z(-.13), Y(yy)], [Z(.13), Y(yy)]], L.vestD, 2.4); g.fillStyle = '#46484c'; g.beginPath(); g.ellipse(Z(.09), Y(.51), 6, 10.5, 0, 0, 6.3); g.fill(); }
      boots(0, w); g.fillStyle = 'rgba(0,0,0,.25)'; g.fillRect(Z(.1), Y(.1), D(.12), D(.07)); round(Z(-.13), Z(.24), Y(.21), Y(0), .3);
      round(Z(-.16), Z(.17), Y(1.52), Y(.86), .4);
      if (kit === 'worker') { box(Z(-.16), Y(1.5), D(.33), D(.52), 4, L.vest); for (const yy of [1.12, 1.3]) { g.fillStyle = '#e8e8dc'; g.fillRect(Z(-.16), Y(yy), D(.33), 6); } }
      else if (kit === 'militia') { box(Z(-.15), Y(1.2), D(.32), D(.14), 3, L.vest); pouch(Z(.0), Y(1.24), 17, D(.26), L.vestD); }
      else if (kit === 'hacker') {
        for (let i = 0; i < 4; i++) line([[Z(-.12 + R() * .24), Y(1.45)], [Z(-.12 + R() * .24), Y(.98)]], 'rgba(0,0,0,.14)', 1.5);
        box(Z(-.13), Y(1.53), D(.27), D(.07), 3, L.vest, { sh: 3 }); line([[Z(-.13), Y(1.22)], [Z(.16), Y(1.2)]], L.vest, 6.5); line([[Z(-.12), Y(1.36)], [Z(-.06), Y(1.5)]], L.vest, 6);
        box(Z(-.31), Y(1.42), D(.19), D(.44), 3, L.radio, { sh: 6 }); box(Z(-.31) + 2, Y(1.42) + 2, D(.19) - 4, D(.1), 2, '#1e231b'); for (let i = 0; i < 7; i++) { g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(Z(-.31) + 3, Y(1.31) + i * 4.6, D(.19) - 6, 1.6); }
        box(Z(-.31) + 1, Y(1.11), D(.19) - 2, D(.125), 2, '#2a3125'); g.fillStyle = '#8c8e86'; g.fillRect(Z(-.215) - 2.5, Y(1.11) - 3, 5, 7); box(Z(-.27), Y(1.27), D(.1), D(.07), 1, TEAM, { sh: 0, line: 'rgba(0,0,0,.5)' });
      } else if (kit === 'saboteur') {
        for (let i = 0; i < 6; i++) line([[Z(-.13 + R() * .26), Y(1.46)], [Z(-.13 + R() * .26), Y(.92)]], i & 1 ? 'rgba(255,255,255,.06)' : 'rgba(0,0,0,.28)', 1.6);
        line([[Z(.02), Y(1.5)], [Z(-.02), Y(.93)]], 'rgba(0,0,0,.35)', 1.3);
        /* the satchel charge, painted clear of the figure and hung at the hip by the model */
        const sx = Z(-.535), sw = D(.29), sy = Y(.94), sh = D(.26);
        box(sx, sy, sw, sh, 4, L.vest, { sh: 4 }); for (let i = 0; i < 5; i++) line([[sx + 3 + R() * (sw - 6), sy + sh * .5], [sx + 3 + R() * (sw - 6), sy + sh - 3]], 'rgba(0,0,0,.15)', 1.3);
        g.fillStyle = L.vestD; g.beginPath(); g.moveTo(sx + 1, sy + 1); g.lineTo(sx + sw - 1, sy + 1); g.lineTo(sx + sw - 1, sy + sh * .42); g.quadraticCurveTo(sx + sw / 2, sy + sh * .62, sx + 1, sy + sh * .42); g.fill(); g.strokeStyle = 'rgba(0,0,0,.45)'; g.lineWidth = 1; g.stroke();
        for (const k of [.24, .76]) { box(sx + sw * k - 3, sy + 2, 6, sh - 5, 1, '#43371f', { sh: 0 }); g.fillStyle = '#c0b8a4'; g.fillRect(sx + sw * k - 3.5, sy + sh * .6, 7, 4.5); g.fillStyle = '#43371f'; g.fillRect(sx + sw * k - 1.5, sy + sh * .6 + 1.2, 3, 2); }
        box(sx + sw / 2 - 7, sy + 5, 14, 9, 1.5, TEAM, { sh: 0, line: 'rgba(0,0,0,.5)' });
        line([[sx + sw / 2 - 5, sy + sh * .56], [sx + sw / 2 - 2, sy + sh * .8], [sx + sw / 2 + 5, sy + sh * .7]], '#c83228', 1.6); line([[sx + sw / 2 + 4, sy + sh * .52], [sx + sw / 2 + 1, sy + sh * .78]], '#e8c828', 1.4);
      }
      else { box(Z(-.16), Y(1.42), D(.33), D(.44), 4, L.vest); molle(Z(-.16), Y(1.42), D(.33), D(.44)); pouch(Z(-.06), Y(1.2), 22, D(.2), L.vestD); box(Z(-.14), Y(1.53), D(.29), D(.1), 4, L.vest, { sh: 3 }); }
      if (kit === 'engineer') {
        box(Z(-.48), Y(1.535), D(.35), D(.61), 9, L.pack, { sh: 6 }); molle(Z(-.48), Y(1.34), D(.35), D(.4)); box(Z(-.48), Y(1.535), D(.35), D(.17), 7, L.vestD); pouch(Z(-.42), Y(1.3), D(.22), D(.24), L.vestD);
        g.fillStyle = HIVIS; g.fillRect(Z(-.48), Y(1.0), D(.35), 5.5); g.fillStyle = 'rgba(0,0,0,.35)'; g.fillRect(Z(-.48), Y(1.0) + 5.5, D(.35), 1.6); line([[Z(-.13), Y(1.5)], [Z(-.09), Y(1.08)]], L.pack, 5); line([[Z(-.105), Y(1.5)], [Z(-.065), Y(1.08)]], 'rgba(0,0,0,.4)', 1.2);
      } else if (L.pack) { box(Z(-.44), Y(1.5), D(.3), D(.52), 8, L.pack, { sh: 6 }); box(Z(-.44), Y(1.5), D(.3), D(.15), 6, L.vestD); pouch(Z(-.4), Y(1.26), D(.2), D(.2), L.vest); line([[Z(-.14), Y(1.48)], [Z(-.1), Y(1.1)]], 'rgba(0,0,0,.45)', 3); }
      if (kit === 'saboteur') hem(Z(-.17), D(.35)); else { box(Z(-.16), Y(.95), D(.33), D(.085), 2, '#2e2c26', { sh: 3 }); pouch(Z(-.07), Y(.97), 18, 20, L.vestD); }
      const hx = Z(.0), hy = Y(1.69); head(hx); g.fillStyle = L.skin; g.fillRect(Z(-.07), Y(1.62), D(.13), D(.1)); fade(Z(-.07), Y(1.62), D(.13), D(.1), .45, .1); g.beginPath(); g.ellipse(hx, hy, D(.132), D(.15), 0, 0, 6.3); g.fill();
      g.fillStyle = 'rgba(40,28,20,.7)'; g.beginPath(); g.ellipse(hx - 9, hy - 5, D(.085), D(.12), 0, 0, 6.3); g.fill(); g.fillStyle = 'rgba(120,60,45,.55)'; g.beginPath(); g.ellipse(hx - 2, hy, 3.6, 5.5, 0, 0, 6.3); g.fill();
      if (L.eyes === 'shades') { box(hx + 9, hy - 9, 14, 9, 3, '#141516', { sh: 0 }); line([[hx - 2, hy - 5], [hx + 10, hy - 5]], '#141516', 1.6); } else { g.fillStyle = '#2a1c14'; g.fillRect(hx + 14, hy - 6, 3.5, 3); }
      if (L.head === 'wrap') { box(hx - 24, Y(1.64), 46, D(.13), 6, L.hc[0], { sh: 4 }); for (let i = 0; i < 9; i++) line([[hx - 22 + i * 5.5, Y(1.64)], [hx - 18 + i * 5.5, Y(1.51)]], L.hc[1], 1); }
      else if (L.head === 'helmet' || L.head === 'cap') line([[hx - 3, Y(1.72)], [hx + 5, hy + 20], [hx + 12, hy + 24]], 'rgba(20,20,18,.7)', 1.6);
      if (L.eyes === 'glasses') { line([[hx - 3, hy - 5.5], [hx + 12, hy - 5.5]], '#121314', 1.5); box(hx + 11, hy - 10, 8, 10, 2, 'rgba(20,22,24,.75)', { sh: 0, hi: 0 }); }
      if (L.head === 'hood') hood(hx, hy, 'side'); else headgear(hx - 2, D(.168), 'side');
      if (kit === 'engineer') { g.fillStyle = '#232427'; g.fillRect(hx - 30, Y(1.85), 56, 5.5); box(hx + 14, Y(1.872), 13, 12.5, 4, '#18191b', { sh: 2 }); g.fillStyle = '#9a7a34'; g.fillRect(hx + 21, Y(1.872) + 2.5, 5, 7.5); } if (kit === 'ranger') { box(hx - 16, Y(1.78), 26, 5, 1, '#22231f', { sh: 0 }); box(hx - 9, Y(1.745), 12, 14, 4, '#2a2b27', { sh: 2 }); } g.restore();
    });

    region(REG.sleeve, (w, h) => {
      if (L.digi) digi(w, h, L.base, L.camo); else camo(w, h, L.base, L.camo, kit === 'ranger' || kit === 'conscript' ? 1 : .35); g.fillStyle = TEAM; g.fillRect(0, 26, w, 26); g.fillStyle = TEAMD; g.fillRect(0, 48, w, 4); g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(0, 24, w, 2);
      for (let i = 0; i < 6; i++) line([[0, 90 + i * 34 + R() * 8], [w, 96 + i * 34 + R() * 8]], 'rgba(0,0,0,.16)', 1.4);
      if (kit !== 'militia' && kit !== 'worker' && L.knee !== 0) { box(2, 162, w - 4, 40, 6, L.knee || '#3c3b36', { sh: 3 }); }
      if (kit === 'hacker') { g.fillStyle = L.camo[0]; g.fillRect(0, 236, w, 18); g.fillStyle = 'rgba(0,0,0,.35)'; g.fillRect(0, 234, w, 2); g.fillRect(0, 254, w, 2); }
      if (kit === 'saboteur') { for (let i = 0; i < 9; i++) line([[R() * w, 60], [R() * w, 290]], 'rgba(0,0,0,.22)', 1.5); g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(0, 280, w, 20); for (let x = 1; x < w; x += 4) line([[x, 280], [x, 300]], 'rgba(255,255,255,.07)', 1); }
      if (L.glove) { g.fillStyle = L.glove; g.fillRect(0, 300, w, 52); g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(0, 298, w, 3); } else { g.fillStyle = L.skin; g.fillRect(0, 262, w, 90); g.fillStyle = L.base; g.fillRect(0, 252, w, 12); g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(0, 262, w, 2.5); }
      if (kit === 'hacker') { g.fillStyle = '#17181a'; g.fillRect(0, 278, w, 9); g.fillStyle = '#58f078'; g.fillRect(12, 280, 8, 5); }
      fade(0, 0, w, 20, .3, 0);
    });

    region(REG.top, (w, h) => {
      const X = x => (x + .45) * PX, Z = z => (.35 - z) * PX;
      fabric(w, h); if (legsCol) { camo(w, h, L.base, L.camo, .35); }
      for (const s of [-1, 1]) { g.fillStyle = L.boot; g.beginPath(); g.ellipse(X(s * .13), Z(.1), D(.085), D(.14), 0, 0, 6.3); g.fill(); }
      if (kit === 'worker') box(X(-.26), Z(.15), D(.52), D(.3), 10, L.vest); else if (kit === 'militia') { for (const s of [-1, 1]) box(X(s * .15) - 5, Z(.15), 10, D(.3), 2, L.vest, { sh: 3 }); }
      else if (kit === 'hacker') {
        for (const s of [-1, 1]) box(X(s * .195) - 5.5, Z(.15), 11, D(.3), 2, L.vest, { sh: 3 });
        box(X(-.16), Z(-.125), D(.32), D(.18), 2, '#1e231b', { sh: 5 }); for (let i = 0; i < 3; i++) { g.fillStyle = '#0c0d0c'; g.beginPath(); g.arc(X(-.11 + i * .06), Z(-.2), 3.2, 0, 6.3); g.fill(); }
        box(X(.055), Z(-.17), 13, 13, 6.5, '#0c0d0c', { sh: 0 }); g.fillStyle = TEAM; g.fillRect(X(-.15), Z(-.255), D(.18), 5);
      } else if (kit === 'saboteur') { g.fillStyle = L.vest; g.fillRect(X(.3), Z(-.23), w - X(.3), D(.33)); line([[X(.3), Z(-.39)], [w, Z(-.39)]], '#43371f', 5); }
      else { box(X(-.26), Z(.15), D(.52), D(.3), 10, L.vest); molle(X(-.26), Z(.15), D(.52), D(.3)); }
      for (const s of [-1, 1]) box(X(s * .225) - 9, Z(.07), 18, D(.15), 3, TEAM, { line: 'rgba(0,0,0,.5)', sh: 2 });
      if (kit === 'engineer') { box(X(-.235), Z(-.11), D(.47), D(.36), 9, L.vestD, { sh: 5 }); box(X(-.14), Z(-.18), D(.28), D(.17), 3, TEAM, { line: 'rgba(0,0,0,.5)' }); for (const s of [-1, 1]) line([[X(s * .15), Z(-.11)], [X(s * .15), Z(-.47)]], 'rgba(0,0,0,.4)', 3); }
      else if (L.pack) { box(X(-.2), Z(-.14), D(.4), D(.3), 8, L.pack, { sh: 5 }); box(X(-.13), Z(-.2), D(.26), D(.18), 3, TEAM, { line: 'rgba(0,0,0,.5)' }); }
      const cx = X(0), cz = Z(-.01), r = D(.17 * HS); g.save(); g.beginPath(); g.arc(cx, cz, r, 0, 6.3); g.clip();
      if (L.head === 'helmet') camo(w, h, L.hc[0], L.hc.slice(1), 1.2, .7); else if (L.head === 'pcap') digi(w, h, L.hc[0], L.hc.slice(1)); else { g.fillStyle = L.hc[0]; g.fillRect(0, 0, w, h); if (L.head === 'wrap') for (let i = 0; i < 9; i++) { g.strokeStyle = i & 1 ? L.hc[1] : L.hc[3]; g.lineWidth = 1.6; g.beginPath(); g.arc(cx + 2, cz - 1, 4 + i * 3.4, i, i + 4.6); g.stroke(); } else { g.fillStyle = L.hc[1]; g.fillRect(cx - 4, 0, 8, h); } }
      g.fillStyle = TEAM; if (L.head === 'wrap') { g.lineWidth = 5; g.strokeStyle = TEAM; g.beginPath(); g.arc(cx, cz, r - 5, 0, 6.3); g.stroke(); } else if (L.head === 'hood') { g.fillRect(cx - 3.5, cz - r * .2, 7, r * 1.2); line([[cx, cz - r], [cx, cz + r]], 'rgba(0,0,0,.4)', 1.3); } else g.fillRect(cx - 5, cz - r, 10, r * 2);
      const hg = g.createRadialGradient(cx - 3, cz - 4, 2, cx, cz, r); hg.addColorStop(0, 'rgba(255,255,255,.22)'); hg.addColorStop(.6, 'rgba(0,0,0,0)'); hg.addColorStop(1, 'rgba(0,0,0,.5)'); g.fillStyle = hg; g.fillRect(0, 0, w, h); g.restore();
      g.strokeStyle = 'rgba(0,0,0,.55)'; g.lineWidth = 1.5; g.beginPath(); g.arc(cx, cz, r, 0, 6.3); g.stroke(); if (kit === 'ranger') box(cx - 6, cz - r - 3, 12, 8, 2, '#22231f', { sh: 2 });
      if (kit === 'engineer') { g.strokeStyle = '#232427'; g.lineWidth = 4; g.beginPath(); g.arc(cx, cz, r - 3.5, 0, 6.3); g.stroke(); box(cx - 18, cz - r - 5, 36, 10, 4, '#18191b', { sh: 2 }); for (const s of [-1, 1]) { g.fillStyle = '#9a7a34'; g.fillRect(cx + s * 8.2 - 6, cz - r - 3.5, 12, 4); } }
    });

    region(REG.gun, (w, h) => {
      g.fillStyle = KEY; g.fillRect(0, 0, w, h); if (!L.gun) return;
      const dk = '#1d1e20', md = '#34363a', P = (pts, col) => { g.fillStyle = col; g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); g.closePath(); g.fill(); };
      if (L.gun === 'm4') {
        P([[6, 38], [58, 36], [60, 60], [40, 62], [8, 64]], '#6e6248'); P([[20, 44], [52, 42], [52, 50], [22, 54]], '#5a5038'); g.fillStyle = dk; g.fillRect(56, 38, 34, 9);
        P([[88, 30], [176, 30], [176, 54], [150, 56], [88, 52]], dk); g.fillStyle = md; g.fillRect(92, 33, 80, 3); P([[104, 52], [122, 52], [116, 86], [100, 84]], dk);
        P([[138, 54], [160, 54], [166, 96], [146, 98]], md); for (let i = 0; i < 4; i++) { g.fillStyle = 'rgba(0,0,0,.35)'; g.fillRect(141 + i * .8, 62 + i * 9, 21, 1.5); }
        g.fillStyle = '#6e6248'; g.fillRect(176, 29, 84, 22); for (let i = 0; i < 12; i++) { g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(180 + i * 6.6, 26, 3.4, 4); g.fillRect(180 + i * 6.6, 49, 3.4, 4); } for (let i = 0; i < 4; i++) { g.fillStyle = 'rgba(0,0,0,.3)'; g.beginPath(); g.ellipse(194 + i * 17, 40, 5, 3, 0, 0, 6.3); g.fill(); }
        P([[214, 51], [228, 51], [226, 78], [215, 78]], dk); g.fillStyle = dk; g.fillRect(260, 36, 44, 7); g.fillRect(272, 24, 6, 14); g.fillStyle = md; g.fillRect(302, 34, 16, 11);
        g.fillStyle = dk; g.beginPath(); g.roundRect(108, 12, 54, 16, 4); g.fill(); g.fillRect(118, 26, 34, 5); g.fillStyle = 'rgba(190,60,40,.8)'; g.beginPath(); g.arc(160, 20, 4, 0, 6.3); g.fill();
        g.fillStyle = 'rgba(255,255,255,.12)'; g.fillRect(88, 30, 88, 1.5); g.fillRect(176, 29, 84, 1.5);
      } else if (L.gun === 'mk18') {
        /* short carbine: collapsed stock, stubby rail, fat muzzle can */
        P([[14, 38], [50, 37], [52, 59], [36, 61], [16, 62]], '#565b3c'); P([[24, 44], [46, 43], [46, 50], [26, 53]], '#454a30'); g.fillStyle = dk; g.fillRect(48, 39, 30, 9);
        P([[76, 30], [152, 30], [152, 54], [130, 56], [76, 52]], dk); g.fillStyle = md; g.fillRect(80, 33, 68, 3); P([[90, 52], [107, 52], [101, 85], [86, 83]], dk);
        P([[122, 54], [143, 54], [149, 95], [130, 97]], md); for (let i = 0; i < 4; i++) { g.fillStyle = 'rgba(0,0,0,.35)'; g.fillRect(125 + i * .8, 62 + i * 9, 20, 1.5); }
        g.fillStyle = '#565b3c'; g.fillRect(152, 29, 58, 22); for (let i = 0; i < 8; i++) { g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(156 + i * 6.6, 26, 3.4, 4); g.fillRect(156 + i * 6.6, 49, 3.4, 4); } for (let i = 0; i < 3; i++) { g.fillStyle = 'rgba(0,0,0,.3)'; g.beginPath(); g.ellipse(166 + i * 16, 40, 5, 3, 0, 0, 6.3); g.fill(); }
        P([[178, 51], [191, 51], [189, 76], [179, 76]], dk); g.fillStyle = dk; g.fillRect(210, 36, 12, 7); g.fillStyle = md; g.beginPath(); g.roundRect(220, 32, 30, 15, 3); g.fill(); g.fillStyle = 'rgba(255,255,255,.14)'; g.fillRect(222, 34, 26, 1.5);
        g.fillStyle = dk; g.beginPath(); g.roundRect(98, 13, 30, 15, 4); g.fill(); g.fillRect(104, 26, 18, 5); g.fillStyle = 'rgba(190,60,40,.8)'; g.beginPath(); g.arc(126, 20, 3.5, 0, 6.3); g.fill(); g.fillStyle = dk; g.fillRect(172, 21, 22, 8); g.fillStyle = '#8a8c90'; g.fillRect(192, 23, 3, 4);
        g.fillStyle = 'rgba(255,255,255,.12)'; g.fillRect(76, 30, 76, 1.5); g.fillRect(152, 29, 58, 1.5);
      } else if (L.gun === 'tablet') {
        /* the tablet's screen (left 150 px): terminal lines, a network map with the target ringed, an upload bar */
        g.fillStyle = '#03141a'; g.fillRect(0, 0, 150, h); g.fillStyle = '#0b4d52'; g.fillRect(0, 0, 150, 11); g.fillStyle = '#48e8d8'; g.fillRect(5, 3.5, 34, 4); g.fillStyle = '#f04838'; g.fillRect(138, 3, 6, 5); g.fillStyle = '#f0c040'; g.fillRect(129, 3, 6, 5);
        for (let i = 0; i < 10; i++) { g.fillStyle = i % 4 === 2 ? '#f0c040' : '#40e878'; g.fillRect(6 + (i % 3) * 5, 17 + i * 6.6, 16 + R() * 40, 3); }
        const nd = [[98, 30], [126, 24], [136, 50], [110, 56], [86, 62], [124, 74]]; for (const [a, c] of [[0, 1], [1, 2], [0, 3], [3, 2], [3, 4], [3, 5], [2, 5]]) line([nd[a], nd[c]], '#1c98a8', 1.4);
        nd.forEach((q, i) => { g.fillStyle = i === 2 ? '#ff5040' : '#58f0e8'; g.beginPath(); g.arc(q[0], q[1], i === 2 ? 4 : 3, 0, 6.3); g.fill(); }); g.strokeStyle = '#ff5040'; g.lineWidth = 1.4; g.beginPath(); g.arc(136, 50, 8, 0, 6.3); g.stroke();
        g.strokeStyle = '#48e8d8'; g.lineWidth = 1; g.strokeRect(6.5, 87.5, 137, 7); g.fillStyle = '#40e878'; g.fillRect(8, 89, 92, 4);
      } else {
        const wd = '#7c4c28', wl = '#96602f'; P([[4, 44], [84, 36], [86, 54], [44, 66], [6, 70]], wd); P([[14, 48], [78, 41], [78, 45], [16, 54]], wl);
        P([[84, 32], [196, 32], [196, 54], [84, 56]], '#2a2b2d'); g.fillStyle = '#3c3e42'; g.fillRect(90, 30, 96, 5); g.fillStyle = '#1b1c1e'; g.fillRect(150, 38, 30, 5);
        P([[98, 55], [116, 55], [108, 88], [92, 86]], wd); g.fillStyle = '#2a2b2d'; g.beginPath(); g.moveTo(140, 54); g.lineTo(166, 54); g.quadraticCurveTo(180, 80, 202, 96); g.lineTo(182, 99); g.quadraticCurveTo(156, 84, 140, 54); g.fill(); for (let i = 0; i < 4; i++) line([[150 + i * 9, 62 + i * 9], [168 + i * 9, 58 + i * 10]], 'rgba(0,0,0,.4)', 1.4);
        g.fillStyle = wd; g.fillRect(196, 36, 66, 18); g.fillStyle = wl; g.fillRect(200, 39, 58, 4); g.fillStyle = wd; g.fillRect(200, 24, 54, 9); g.fillStyle = '#2a2b2d'; g.fillRect(196, 32, 70, 4);
        g.fillStyle = '#1b1c1e'; g.fillRect(262, 40, 50, 6); g.fillRect(254, 26, 44, 5); g.fillRect(290, 22, 7, 20); g.fillRect(308, 38, 10, 10); g.fillRect(186, 24, 8, 8);
      }
    });
    g.restore(); if (ki === 3) sd4 = sd;
  });
  /* cloth grain everywhere except the key colours (the first four kits keep the noise they always had) */
  const im = g.getImageData(0, 0, SW, SZ), d = im.data, sd8 = sd; sd = sd4;
  const grain = (x0, y0, w, h) => { for (let y = y0; y < y0 + h; y++) for (let i = (y * SW + x0) * 4, e = i + w * 4; i < e; i += 4) { const r = d[i], gg = d[i + 1], b = d[i + 2]; if ((gg > 200 && r < 60 && b < 60) || (Math.min(r, b) - gg > 70)) continue; const n = .9 + .2 * R(); d[i] = r * n; d[i + 1] = gg * n; d[i + 2] = b * n; } };
  grain(0, 0, 1024, 1024); sd = sd8; grain(1024, 0, 1024, 1024); grain(0, 1024, SW, SZ - 1024);
  g.putImageData(im, 0, 0);
}

let _skin, _cv;
export function skinCanvas() { if (!_cv) { _cv = document.createElement('canvas'); _cv.width = SW; _cv.height = SZ; paint(_cv); } return _cv; }
export function skinTex() {
  if (_skin) return _skin;
  _skin = new THREE.CanvasTexture(skinCanvas()); _skin.colorSpace = THREE.SRGBColorSpace; _skin.anisotropy = 8; _skin.needsUpdate = true; return _skin;
}
