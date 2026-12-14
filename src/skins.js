import * as THREE from 'three';

/* Painted texture atlas for characters: each kit owns a 512×512 block holding front, back, side and top views of the
   whole figure plus a sleeve strip and a weapon profile. Magenta marks team colour, pure green is cut out. */
const SZ = 1024, PX = 160 / .9;
const KITS = ['ranger', 'conscript', 'militia', 'worker'];
export const REG = { front: [0, 0, 160, 352], back: [160, 0, 160, 352], side: [320, 0, 160, 352], sleeve: [480, 0, 32, 352], top: [0, 352, 160, 160], gun: [160, 352, 320, 100] };
export const uvOf = (kit, reg, u, v) => { const i = Math.max(0, KITS.indexOf(kit)), r = REG[reg]; return [((i % 2) * 512 + r[0] + Math.min(1, Math.max(0, u)) * r[2]) / SZ, 1 - ((i >> 1) * 512 + r[1] + (1 - Math.min(1, Math.max(0, v))) * r[3]) / SZ]; };

const LOOK = {
  ranger: { base: '#b3a47c', camo: ['#7d6a4a', '#8a9062', '#d3c8a4', '#564c3a'], vest: '#8c7e58', vestD: '#6e6244', boot: '#7a6a50', skin: '#c99a78', head: 'helmet', hc: ['#a89a72', '#7d6a4a', '#8a9062', '#d3c8a4'], glove: '#4c483c', eyes: 'shades', pack: '#84764f', gun: 'm4' },
  conscript: { base: '#566640', camo: ['#36462c', '#6a5636', '#84905a', '#2a3424'], vest: '#3c4630', vestD: '#2c3424', boot: '#1e1e1c', skin: '#c9a080', head: 'helmet', hc: ['#4a5a38', '#36462c', '#6a5636', '#7c8a52'], glove: '#2a2c26', eyes: 'eyes', pack: null, gun: 'ak' },
  militia: { base: '#a8946c', camo: ['#9c8860', '#b4a078', '#94805a'], vest: '#5a442e', vestD: '#3e2e1e', boot: '#3a3028', skin: '#b98a64', head: 'wrap', hc: ['#8e3230', '#a84844', '#d8c8b0', '#6a2422'], glove: null, eyes: 'eyes', pack: null, gun: 'ak', legs: '#4c463e' },
  worker: { base: '#7c766a', camo: ['#746e62', '#868074'], vest: '#e88a1c', vestD: '#b86810', boot: '#2e2a26', skin: '#c49670', head: 'cap', hc: ['#e8b820', '#f0c838', '#c89810'], glove: '#d07818', eyes: 'eyes', pack: null, gun: null },
};
const TEAM = '#e000e0', TEAMD = '#a000a0', KEY = '#00ff00';

function paint(cv) {
  const g = cv.getContext('2d'); let sd = 12345;
  const R = () => (sd = (sd * 16807) % 2147483647) / 2147483647, rr = (a, b) => a + (b - a) * R();
  const blob = (x, y, r, col) => { const n = 9, p = []; for (let i = 0; i < n; i++) { const a = i / n * 6.2832, q = r * rr(.55, 1.25); p.push([x + Math.cos(a) * q * 1.35, y + Math.sin(a) * q]); } g.fillStyle = col; g.beginPath(); g.moveTo((p[0][0] + p[n - 1][0]) / 2, (p[0][1] + p[n - 1][1]) / 2); for (let i = 0; i < n; i++) { const q = p[(i + 1) % n]; g.quadraticCurveTo(p[i][0], p[i][1], (p[i][0] + q[0]) / 2, (p[i][1] + q[1]) / 2); } g.fill(); };
  const camo = (w, h, base, cols, dens = 1, rs = 1) => { g.fillStyle = base; g.fillRect(0, 0, w, h); const n = Math.round(w * h / 170 * dens); for (let i = 0; i < n; i++) blob(R() * w, R() * h, rr(4, 11) * rs * (i % 5 === 4 ? .5 : 1), cols[i % cols.length]); };
  const box = (x, y, w, h, r, fill, o = {}) => { g.save(); if (o.sh !== 0) { g.shadowColor = 'rgba(0,0,0,.55)'; g.shadowBlur = o.sh ?? 5; g.shadowOffsetY = o.sy ?? 2; } g.fillStyle = fill; g.beginPath(); g.roundRect(x, y, w, h, r); g.fill(); g.restore(); if (o.line !== 0) { g.strokeStyle = o.line || 'rgba(0,0,0,.45)'; g.lineWidth = 1; g.beginPath(); g.roundRect(x + .5, y + .5, w - 1, h - 1, r); g.stroke(); } if (o.hi !== 0) { g.strokeStyle = 'rgba(255,255,255,.22)'; g.beginPath(); g.moveTo(x + r, y + 1.5); g.lineTo(x + w - r, y + 1.5); g.stroke(); } };
  const round = (x0, x1, y0, y1, a = .4) => { const gr = g.createLinearGradient(x0, 0, x1, 0); gr.addColorStop(0, `rgba(0,0,0,${a})`); gr.addColorStop(.28, 'rgba(0,0,0,0)'); gr.addColorStop(.5, `rgba(255,255,255,${a * .28})`); gr.addColorStop(.72, 'rgba(0,0,0,0)'); gr.addColorStop(1, `rgba(0,0,0,${a})`); g.fillStyle = gr; g.fillRect(x0, y0, x1 - x0, y1 - y0); };
  const fade = (x, y, w, h, a0, a1) => { const gr = g.createLinearGradient(0, y, 0, y + h); gr.addColorStop(0, `rgba(0,0,0,${a0})`); gr.addColorStop(1, `rgba(0,0,0,${a1})`); g.fillStyle = gr; g.fillRect(x, y, w, h); };
  const line = (pts, col, w = 1) => { g.strokeStyle = col; g.lineWidth = w; g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); g.stroke(); };
  const pouch = (x, y, w, h, col) => { box(x, y, w, h, 2.5, col); g.fillStyle = 'rgba(0,0,0,.22)'; g.fillRect(x + 1, y + h * .36, w - 2, 1.4); g.fillStyle = 'rgba(0,0,0,.5)'; g.fillRect(x + w / 2 - 1.5, y + h * .36, 3, 4); };
  const molle = (x, y, w, h) => { for (let yy = y + 5; yy < y + h - 2; yy += 7) { g.fillStyle = 'rgba(0,0,0,.2)'; g.fillRect(x + 2, yy, w - 4, 1.2); g.fillStyle = 'rgba(255,255,255,.1)'; g.fillRect(x + 2, yy + 1.2, w - 4, 1); } };
  const Y = y => (1.98 - y) * PX, D = v => v * PX;
  const region = (r, fn) => { g.save(); g.beginPath(); g.rect(r[0], r[1], r[2], r[3]); g.clip(); g.translate(r[0], r[1]); fn(r[2], r[3]); g.restore(); };

  KITS.forEach((kit, ki) => {
    const L = LOOK[kit], legsCol = L.legs;
    g.save(); g.translate((ki % 2) * 512, (ki >> 1) * 512);
    const fabric = (w, h) => { camo(w, h, L.base, L.camo, kit === 'ranger' || kit === 'conscript' ? 1 : .35, kit === 'conscript' ? .8 : 1); if (legsCol) { g.fillStyle = legsCol; g.fillRect(0, Y(.9), w, h); for (let i = 0; i < 30; i++) { g.fillStyle = `rgba(${i & 1 ? '255,255,255,.05' : '0,0,0,.1'})`; g.fillRect(R() * w, Y(.9) + R() * D(.9), rr(2, 5), rr(10, 40)); } } };
    const headgear = (cx, rx, view) => {
      const yb = Y(view === 'front' ? 1.745 : 1.72), yt = Y(1.935);
      g.save(); g.beginPath(); g.ellipse(cx, yb, rx, yb - yt, 0, Math.PI, 0); g.closePath(); g.clip();
      if (L.head === 'helmet') { camo(160, 80, L.hc[0], L.hc.slice(1), 1.2, .7); }
      else if (L.head === 'wrap') { g.fillStyle = L.hc[0]; g.fillRect(0, 0, 160, 80); for (let i = -6; i < 30; i++) { line([[i * 7, yt - 4], [i * 7 + 40, yb + 6]], L.hc[1], 1.2); line([[i * 7 + 40, yt - 4], [i * 7, yb + 6]], L.hc[3], 1); } for (let i = 0; i < 5; i++) line([[cx - rx, yt + 6 + i * 7 + R() * 3], [cx + rx, yt + 4 + i * 7 + R() * 3]], 'rgba(0,0,0,.25)', 1.2); }
      else { g.fillStyle = L.hc[0]; g.fillRect(0, 0, 160, 80); g.fillStyle = L.hc[1]; g.fillRect(cx - 5, yt, 10, yb - yt); g.fillStyle = L.hc[2]; g.fillRect(cx - rx, yb - 5, rx * 2, 5); }
      round(cx - rx, cx + rx, yt, yb, .5); fade(cx - rx, yt, rx * 2, (yb - yt), 0, .28);
      g.fillStyle = TEAM; g.fillRect(cx - rx, yb - (L.head === 'cap' ? 12 : 9.5), rx * 2, 5.5); g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(cx - rx, yb - 3.5, rx * 2, 3.5);
      g.restore(); line([[cx - rx, yb], [cx + rx, yb]], 'rgba(0,0,0,.6)', 1.6);
    };
    const boots = (x0, x1) => { g.fillStyle = L.boot; g.fillRect(x0, Y(.21), x1 - x0, D(.21)); g.fillStyle = 'rgba(0,0,0,.6)'; g.fillRect(x0, Y(.035), x1 - x0, D(.035)); g.fillStyle = 'rgba(0,0,0,.35)'; g.fillRect(x0, Y(.215), x1 - x0, 2); };

    region(REG.front, (w, h) => {
      const X = x => (x + .45) * PX;
      fabric(w, h);
      for (const s of [-1, 1]) {
        const cx = X(s * .13); round(X(s * .13 - .12), X(s * .13 + .12), Y(.9), Y(.18), .45);
        for (let i = 0; i < 4; i++) line([[cx - 14, Y(.62 - i * .07) + R() * 3], [cx + 12, Y(.6 - i * .07) + R() * 4]], 'rgba(0,0,0,.16)', 1.3);
        box(cx - 11, Y(.59), 22, D(.17), 5, '#3c3b36'); line([[cx - 8, Y(.53)], [cx + 8, Y(.53)]], 'rgba(255,255,255,.14)', 1); line([[cx - 11, Y(.47)], [cx + 11, Y(.47)]], 'rgba(0,0,0,.4)', 2);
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
      } else {
        for (const s of [-1, 1]) box(X(s * .15) - 8, Y(1.53), 16, D(.14), 3, L.vest, { sh: 3 });
        box(X(-.235), Y(1.45), D(.47), D(.47), 6, L.vest); molle(X(-.235), Y(1.45), D(.47), D(.2));
        for (let i = -1; i <= 1; i++) pouch(X(i * .145) - 11, Y(1.2), 22, D(.2), i ? L.vest : L.vestD);
        box(X(-.02), Y(1.4), D(.2), D(.14), 2, L.vestD); box(X(-.21), Y(1.4), D(.14), D(.1), 1.5, TEAM, { line: 'rgba(0,0,0,.5)' });
        if (kit === 'ranger') { box(X(.15), Y(1.5), 9, D(.2), 2, '#2c2d2a'); line([[X(.17), Y(1.5)], [X(.19), Y(1.74)]], '#1a1a18', 1.4); }
        g.fillStyle = L.skin; g.beginPath(); g.moveTo(X(-.06), Y(1.53)); g.lineTo(X(0), Y(1.45)); g.lineTo(X(.06), Y(1.53)); g.fill();
      }
      box(X(-.24), Y(.95), D(.48), D(.085), 2, '#2e2c26', { sh: 3 }); box(X(-.03), Y(.945), D(.06), D(.075), 1, '#6a665a'); pouch(X(-.23), Y(.96), 15, 18, L.vestD); pouch(X(.15), Y(.96), 15, 18, L.vestD);
      /* neck and face */
      g.fillStyle = L.skin; g.fillRect(X(-.07), Y(1.62), D(.14), D(.1)); fade(X(-.07), Y(1.62), D(.14), D(.1), .45, .1);
      const hx = X(0), hy = Y(1.69); g.fillStyle = L.skin; g.beginPath(); g.ellipse(hx, hy, D(.118), D(.15), 0, 0, 6.3); g.fill();
      const fg = g.createRadialGradient(hx - 3, hy - 4, 2, hx, hy, D(.16)); fg.addColorStop(0, 'rgba(255,235,215,.28)'); fg.addColorStop(.6, 'rgba(0,0,0,0)'); fg.addColorStop(1, 'rgba(60,20,10,.5)'); g.fillStyle = fg; g.fillRect(hx - 30, hy - 30, 60, 60);
      g.fillStyle = 'rgba(70,30,20,.3)'; g.fillRect(hx - 1.5, hy - 3, 3.4, 10); g.fillStyle = 'rgba(255,230,210,.3)'; g.fillRect(hx - 2.4, hy - 2, 1.4, 8); line([[hx - 4, hy + 9], [hx + 4, hy + 9]], 'rgba(40,10,5,.35)', 1.4);
      line([[hx - 6.5, hy + 14.5], [hx + 6.5, hy + 14.5]], 'rgba(60,20,15,.65)', 1.5); g.fillStyle = 'rgba(40,25,20,.22)'; g.beginPath(); g.ellipse(hx, hy + 17, D(.1), D(.06), 0, 0, 3.15); g.fill();
      if (L.eyes === 'shades') { box(hx - 17, hy - 9, 34, 9.5, 3.5, '#141516', { sh: 2 }); g.fillStyle = 'rgba(160,200,230,.5)'; g.fillRect(hx - 13, hy - 7.5, 7, 2); g.fillRect(hx + 4, hy - 7.5, 6, 2); }
      else for (const s of [-1, 1]) { g.fillStyle = 'rgba(40,20,15,.45)'; g.fillRect(hx + s * 9 - 6, hy - 9.5, 12, 2.2); g.fillStyle = '#e8e0d4'; g.beginPath(); g.ellipse(hx + s * 9, hy - 4.5, 4.2, 2.4, 0, 0, 6.3); g.fill(); g.fillStyle = '#2a1c14'; g.beginPath(); g.arc(hx + s * 9, hy - 4.5, 2.1, 0, 6.3); g.fill(); }
      if (kit === 'conscript' || kit === 'militia') { g.fillStyle = 'rgba(30,22,18,.3)'; g.beginPath(); g.ellipse(hx, hy + 14, D(.105), D(.08), 0, 0, 3.15); g.fill(); }
      if (kit === 'worker') { g.fillStyle = 'rgba(50,40,34,.75)'; g.fillRect(hx - 8, hy + 10.5, 16, 3.2); }
      if (L.head === 'wrap') { box(hx - 23, Y(1.62), 46, D(.11), 6, L.hc[0], { sh: 4 }); for (let i = 0; i < 9; i++) line([[hx - 22 + i * 5.5, Y(1.62)], [hx - 18 + i * 5.5, Y(1.51)]], L.hc[1], 1); line([[hx - 22, Y(1.565)], [hx + 22, Y(1.575)]], 'rgba(0,0,0,.3)', 1.2); }
      else { line([[hx - 19, Y(1.745)], [hx - 13, hy + 20], [hx, hy + 25]], 'rgba(20,20,18,.7)', 1.6); line([[hx + 19, Y(1.745)], [hx + 13, hy + 20], [hx, hy + 25]], 'rgba(20,20,18,.7)', 1.6); }
      headgear(hx, D(.158), 'front'); if (kit === 'ranger') box(hx - 6, Y(1.86), 12, 10, 2, '#22231f', { sh: 2 }); if (kit === 'worker') box(hx - 7, Y(1.86), 14, 9, 1.5, TEAM, { sh: 0 });
    });

    region(REG.back, (w, h) => {
      const X = x => (.45 - x) * PX;
      fabric(w, h);
      for (const s of [-1, 1]) { const cx = X(s * .13); round(X(s * .13 + .12), X(s * .13 - .12), Y(.9), Y(.18), .45); for (let i = 0; i < 3; i++) line([[cx - 12, Y(.52 - i * .05)], [cx + 12, Y(.5 - i * .05) + R() * 3]], 'rgba(0,0,0,.2)', 1.3); line([[cx - 11, Y(.56)], [cx + 11, Y(.56)]], 'rgba(0,0,0,.35)', 2); line([[cx - 11, Y(.45)], [cx + 11, Y(.45)]], 'rgba(0,0,0,.35)', 2); box(cx - 8, Y(.84), 16, D(.13), 2, 'rgba(0,0,0,.13)', { sh: 0, hi: 0 }); }
      g.fillStyle = 'rgba(0,0,0,.7)'; g.fillRect(X(.022), Y(.8), D(.044), D(.8)); boots(0, w); for (const s of [-1, 1]) round(X(s * .13) - 16, X(s * .13) + 16, Y(.21), Y(0), .4);
      round(X(.27), X(-.27), Y(1.52), Y(.86), .38);
      if (kit === 'worker') { box(X(.25), Y(1.5), D(.5), D(.52), 5, L.vest); for (const yy of [1.12, 1.3]) { g.fillStyle = '#e8e8dc'; g.fillRect(X(.25), Y(yy), D(.5), 6); } box(X(.1), Y(1.46), D(.2), D(.13), 2, TEAM, { line: 'rgba(0,0,0,.4)' }); round(X(.25), X(-.25), Y(1.5), Y(.98), .3); }
      else if (kit === 'militia') { for (let i = 0; i < 7; i++) line([[X(-.2 + R() * .4), Y(1.45)], [X(-.22 + R() * .44), Y(.96)]], 'rgba(0,0,0,.12)', 1.6); for (const s of [-1, 1]) line([[X(s * .15), Y(1.52)], [X(-s * .12), Y(1.02)]], L.vest, 9); box(X(.24), Y(1.2), D(.48), D(.14), 3, L.vest); box(X(.11), Y(1.44), D(.22), D(.14), 2, TEAM, { line: 'rgba(0,0,0,.45)' }); }
      else {
        for (const s of [-1, 1]) box(X(s * .15) - 8, Y(1.53), 16, D(.14), 3, L.vest, { sh: 3 });
        box(X(.235), Y(1.45), D(.47), D(.47), 6, L.vest); molle(X(.235), Y(1.45), D(.47), D(.47)); box(X(.05), Y(1.47), D(.1), 7, 2, L.vestD);
        if (L.pack) { box(X(.2), Y(1.5), D(.4), D(.52), 8, L.pack, { sh: 7 }); box(X(.2), Y(1.5), D(.4), D(.15), 6, L.vestD); for (const s of [-1, 1]) line([[X(s * .1), Y(1.5)], [X(s * .1), Y(1.0)]], 'rgba(0,0,0,.4)', 3); pouch(X(.12), Y(1.26), D(.24), D(.2), L.vest); box(X(.1), Y(1.47), D(.2), D(.09), 2, TEAM, { line: 'rgba(0,0,0,.5)' }); round(X(.2), X(-.2), Y(1.5), Y(.98), .35); }
        else box(X(.13), Y(1.38), D(.26), D(.16), 2, TEAM, { line: 'rgba(0,0,0,.5)' });
      }
      box(X(.24), Y(.95), D(.48), D(.085), 2, '#2e2c26', { sh: 3 }); pouch(X(.2), Y(.97), 18, 20, L.vestD); pouch(X(-.08), Y(.97), 18, 20, L.vestD);
      const hx = X(0), hy = Y(1.69); g.fillStyle = L.skin; g.fillRect(X(.07), Y(1.62), D(.14), D(.1)); g.beginPath(); g.ellipse(hx, hy, D(.118), D(.15), 0, 0, 6.3); g.fill(); g.fillStyle = 'rgba(40,28,20,.7)'; g.beginPath(); g.ellipse(hx, hy - 3, D(.12), D(.13), 0, 0, 6.3); g.fill(); fade(X(.07), Y(1.62), D(.14), D(.1), .5, .15);
      if (L.head === 'wrap') { box(hx - 23, Y(1.64), 46, D(.14), 6, L.hc[0], { sh: 4 }); box(hx - 9, Y(1.56), 15, D(.26), 3, L.hc[0]); for (let i = 0; i < 4; i++) line([[hx - 8 + i * 4, Y(1.56)], [hx - 6 + i * 4, Y(1.31)]], L.hc[1], 1); }
      headgear(hx, D(.158), 'back');
    });

    region(REG.side, (w, h) => {
      const Z = z => (z + .55) * PX;
      fabric(w, h);
      round(Z(-.14), Z(.14), Y(.9), Y(.18), .45); for (let i = 0; i < 4; i++) line([[Z(-.1), Y(.6 - i * .06)], [Z(.1), Y(.56 - i * .06) + R() * 3]], 'rgba(0,0,0,.16)', 1.3);
      box(Z(-.085), Y(.78), D(.17), D(.2), 2.5, 'rgba(0,0,0,.14)', { sh: 3, hi: 0 }); line([[Z(-.085), Y(.72)], [Z(.085), Y(.72)]], 'rgba(0,0,0,.35)', 1.2); g.fillStyle = 'rgba(0,0,0,.45)'; g.fillRect(Z(0) - 1.5, Y(.715), 3, 3);
      box(Z(.03), Y(.59), D(.11), D(.17), 5, '#3c3b36'); line([[Z(-.13), Y(.47)], [Z(.13), Y(.47)]], 'rgba(0,0,0,.4)', 2);
      boots(0, w); g.fillStyle = 'rgba(0,0,0,.25)'; g.fillRect(Z(.1), Y(.1), D(.12), D(.07)); round(Z(-.13), Z(.24), Y(.21), Y(0), .3);
      round(Z(-.16), Z(.17), Y(1.52), Y(.86), .4);
      if (kit === 'worker') { box(Z(-.16), Y(1.5), D(.33), D(.52), 4, L.vest); for (const yy of [1.12, 1.3]) { g.fillStyle = '#e8e8dc'; g.fillRect(Z(-.16), Y(yy), D(.33), 6); } }
      else if (kit === 'militia') { box(Z(-.15), Y(1.2), D(.32), D(.14), 3, L.vest); pouch(Z(.0), Y(1.24), 17, D(.26), L.vestD); }
      else { box(Z(-.16), Y(1.42), D(.33), D(.44), 4, L.vest); molle(Z(-.16), Y(1.42), D(.33), D(.44)); pouch(Z(-.06), Y(1.2), 22, D(.2), L.vestD); box(Z(-.14), Y(1.53), D(.29), D(.1), 4, L.vest, { sh: 3 }); }
      if (L.pack) { box(Z(-.44), Y(1.5), D(.3), D(.52), 8, L.pack, { sh: 6 }); box(Z(-.44), Y(1.5), D(.3), D(.15), 6, L.vestD); pouch(Z(-.4), Y(1.26), D(.2), D(.2), L.vest); line([[Z(-.14), Y(1.48)], [Z(-.1), Y(1.1)]], 'rgba(0,0,0,.45)', 3); }
      box(Z(-.16), Y(.95), D(.33), D(.085), 2, '#2e2c26', { sh: 3 }); pouch(Z(-.07), Y(.97), 18, 20, L.vestD);
      const hx = Z(.0), hy = Y(1.69); g.fillStyle = L.skin; g.fillRect(Z(-.07), Y(1.62), D(.13), D(.1)); fade(Z(-.07), Y(1.62), D(.13), D(.1), .45, .1); g.beginPath(); g.ellipse(hx, hy, D(.132), D(.15), 0, 0, 6.3); g.fill();
      g.fillStyle = 'rgba(40,28,20,.7)'; g.beginPath(); g.ellipse(hx - 9, hy - 5, D(.085), D(.12), 0, 0, 6.3); g.fill(); g.fillStyle = 'rgba(120,60,45,.55)'; g.beginPath(); g.ellipse(hx - 2, hy, 3.6, 5.5, 0, 0, 6.3); g.fill();
      if (L.eyes === 'shades') { box(hx + 9, hy - 9, 14, 9, 3, '#141516', { sh: 0 }); line([[hx - 2, hy - 5], [hx + 10, hy - 5]], '#141516', 1.6); } else { g.fillStyle = '#2a1c14'; g.fillRect(hx + 14, hy - 6, 3.5, 3); }
      if (L.head === 'wrap') { box(hx - 24, Y(1.64), 46, D(.13), 6, L.hc[0], { sh: 4 }); for (let i = 0; i < 9; i++) line([[hx - 22 + i * 5.5, Y(1.64)], [hx - 18 + i * 5.5, Y(1.51)]], L.hc[1], 1); }
      else line([[hx - 3, Y(1.72)], [hx + 5, hy + 20], [hx + 12, hy + 24]], 'rgba(20,20,18,.7)', 1.6);
      headgear(hx - 2, D(.168), 'side'); if (kit === 'ranger') { box(hx - 16, Y(1.78), 26, 5, 1, '#22231f', { sh: 0 }); box(hx - 9, Y(1.745), 12, 14, 4, '#2a2b27', { sh: 2 }); }
    });

    region(REG.sleeve, (w, h) => {
      camo(w, h, L.base, L.camo, kit === 'ranger' || kit === 'conscript' ? 1 : .35); g.fillStyle = TEAM; g.fillRect(0, 26, w, 26); g.fillStyle = TEAMD; g.fillRect(0, 48, w, 4); g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(0, 24, w, 2);
      for (let i = 0; i < 6; i++) line([[0, 90 + i * 34 + R() * 8], [w, 96 + i * 34 + R() * 8]], 'rgba(0,0,0,.16)', 1.4);
      if (kit !== 'militia' && kit !== 'worker') { box(2, 162, w - 4, 40, 6, '#3c3b36', { sh: 3 }); }
      if (L.glove) { g.fillStyle = L.glove; g.fillRect(0, 300, w, 52); g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(0, 298, w, 3); } else { g.fillStyle = L.skin; g.fillRect(0, 262, w, 90); g.fillStyle = L.base; g.fillRect(0, 252, w, 12); g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(0, 262, w, 2.5); }
      fade(0, 0, w, 20, .3, 0);
    });

    region(REG.top, (w, h) => {
      const X = x => (x + .45) * PX, Z = z => (.35 - z) * PX;
      fabric(w, h); if (legsCol) { camo(w, h, L.base, L.camo, .35); }
      for (const s of [-1, 1]) { g.fillStyle = L.boot; g.beginPath(); g.ellipse(X(s * .13), Z(.1), D(.085), D(.14), 0, 0, 6.3); g.fill(); }
      if (kit === 'worker') box(X(-.26), Z(.15), D(.52), D(.3), 10, L.vest); else if (kit === 'militia') { for (const s of [-1, 1]) box(X(s * .15) - 5, Z(.15), 10, D(.3), 2, L.vest, { sh: 3 }); } else { box(X(-.26), Z(.15), D(.52), D(.3), 10, L.vest); molle(X(-.26), Z(.15), D(.52), D(.3)); }
      for (const s of [-1, 1]) box(X(s * .225) - 9, Z(.07), 18, D(.15), 3, TEAM, { line: 'rgba(0,0,0,.5)', sh: 2 });
      if (L.pack) { box(X(-.2), Z(-.14), D(.4), D(.3), 8, L.pack, { sh: 5 }); box(X(-.13), Z(-.2), D(.26), D(.18), 3, TEAM, { line: 'rgba(0,0,0,.5)' }); }
      const cx = X(0), cz = Z(-.012), r = D(.17); g.save(); g.beginPath(); g.arc(cx, cz, r, 0, 6.3); g.clip();
      if (L.head === 'helmet') camo(w, h, L.hc[0], L.hc.slice(1), 1.2, .7); else { g.fillStyle = L.hc[0]; g.fillRect(0, 0, w, h); if (L.head === 'wrap') for (let i = 0; i < 9; i++) { g.strokeStyle = i & 1 ? L.hc[1] : L.hc[3]; g.lineWidth = 1.6; g.beginPath(); g.arc(cx + 2, cz - 1, 4 + i * 3.4, i, i + 4.6); g.stroke(); } else { g.fillStyle = L.hc[1]; g.fillRect(cx - 4, 0, 8, h); } }
      g.fillStyle = TEAM; if (L.head === 'wrap') { g.lineWidth = 5; g.strokeStyle = TEAM; g.beginPath(); g.arc(cx, cz, r - 5, 0, 6.3); g.stroke(); } else g.fillRect(cx - 5, cz - r, 10, r * 2);
      const hg = g.createRadialGradient(cx - 3, cz - 4, 2, cx, cz, r); hg.addColorStop(0, 'rgba(255,255,255,.22)'); hg.addColorStop(.6, 'rgba(0,0,0,0)'); hg.addColorStop(1, 'rgba(0,0,0,.5)'); g.fillStyle = hg; g.fillRect(0, 0, w, h); g.restore();
      g.strokeStyle = 'rgba(0,0,0,.55)'; g.lineWidth = 1.5; g.beginPath(); g.arc(cx, cz, r, 0, 6.3); g.stroke(); if (kit === 'ranger') box(cx - 6, cz - r - 3, 12, 8, 2, '#22231f', { sh: 2 });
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
      } else {
        const wd = '#7c4c28', wl = '#96602f'; P([[4, 44], [84, 36], [86, 54], [44, 66], [6, 70]], wd); P([[14, 48], [78, 41], [78, 45], [16, 54]], wl);
        P([[84, 32], [196, 32], [196, 54], [84, 56]], '#2a2b2d'); g.fillStyle = '#3c3e42'; g.fillRect(90, 30, 96, 5); g.fillStyle = '#1b1c1e'; g.fillRect(150, 38, 30, 5);
        P([[98, 55], [116, 55], [108, 88], [92, 86]], wd); g.fillStyle = '#2a2b2d'; g.beginPath(); g.moveTo(140, 54); g.lineTo(166, 54); g.quadraticCurveTo(180, 80, 202, 96); g.lineTo(182, 99); g.quadraticCurveTo(156, 84, 140, 54); g.fill(); for (let i = 0; i < 4; i++) line([[150 + i * 9, 62 + i * 9], [168 + i * 9, 58 + i * 10]], 'rgba(0,0,0,.4)', 1.4);
        g.fillStyle = wd; g.fillRect(196, 36, 66, 18); g.fillStyle = wl; g.fillRect(200, 39, 58, 4); g.fillStyle = wd; g.fillRect(200, 24, 54, 9); g.fillStyle = '#2a2b2d'; g.fillRect(196, 32, 70, 4);
        g.fillStyle = '#1b1c1e'; g.fillRect(262, 40, 50, 6); g.fillRect(254, 26, 44, 5); g.fillRect(290, 22, 7, 20); g.fillRect(308, 38, 10, 10); g.fillRect(186, 24, 8, 8);
      }
    });
    g.restore();
  });
  /* cloth grain everywhere except the key colours */
  const im = g.getImageData(0, 0, SZ, SZ), d = im.data;
  for (let i = 0; i < d.length; i += 4) { const r = d[i], gg = d[i + 1], b = d[i + 2]; if ((gg > 200 && r < 60 && b < 60) || (Math.min(r, b) - gg > 70)) continue; const n = .9 + .2 * R(); d[i] = r * n; d[i + 1] = gg * n; d[i + 2] = b * n; }
  g.putImageData(im, 0, 0);
}

let _skin, _cv;
export function skinCanvas() { if (!_cv) { _cv = document.createElement('canvas'); _cv.width = _cv.height = SZ; paint(_cv); } return _cv; }
export function skinTex() {
  if (_skin) return _skin;
  _skin = new THREE.CanvasTexture(skinCanvas()); _skin.colorSpace = THREE.SRGBColorSpace; _skin.anisotropy = 8; _skin.needsUpdate = true; return _skin;
}

/* Painted armour plate sheet for vehicles: seams, rivets, hatches, vents, stencils, chips and streaks, with a matching
   normal / roughness map built from a height pass. Tiles in both directions. */
let _armor;
export function armorMaps() {
  if (_armor) return _armor;
  const N = 512, C = document.createElement('canvas'), H = document.createElement('canvas'); C.width = C.height = H.width = H.height = N;
  const c = C.getContext('2d'), hh = H.getContext('2d', { willReadFrequently: true }); let sd = 777; const R = () => (sd = (sd * 16807) % 2147483647) / 2147483647;
  const plates = []; (function split(x, y, w, h, d) { if (d > 0 && (Math.max(w, h) > 170 || (R() < .75 && Math.max(w, h) > 96))) { if (w > h) { const k = Math.round(w * (.35 + R() * .3)); split(x, y, k, h, d - 1); split(x + k, y, w - k, h, d - 1); } else { const k = Math.round(h * (.35 + R() * .3)); split(x, y, w, k, d - 1); split(x, y + k, w, h - k, d - 1); } } else plates.push([x, y, w, h]); })(0, 0, N, N, 7);
  c.fillStyle = '#b6b6b6'; c.fillRect(0, 0, N, N); hh.fillStyle = '#c0c0c0'; hh.fillRect(0, 0, N, N);
  const rivet = (x, y) => { c.fillStyle = 'rgba(20,20,20,.55)'; c.beginPath(); c.arc(x, y, 2.6, 0, 6.3); c.fill(); c.fillStyle = 'rgba(255,255,255,.5)'; c.beginPath(); c.arc(x - .8, y - .8, 1.1, 0, 6.3); c.fill(); hh.fillStyle = '#ffffff'; hh.beginPath(); hh.arc(x, y, 2.6, 0, 6.3); hh.fill(); };
  for (const [x, y, w, h] of plates) {
    const t = 172 + R() * 26 | 0; c.fillStyle = `rgb(${t},${t},${t})`; c.fillRect(x, y, w, h); hh.fillStyle = `rgb(${196 + R() * 14 | 0},0,0)`; hh.fillRect(x, y, w, h);
    c.strokeStyle = 'rgba(255,255,255,.2)'; c.lineWidth = 1; c.strokeRect(x + 3, y + 3, w - 6, h - 6); c.strokeStyle = 'rgba(0,0,0,.14)'; c.beginPath(); c.moveTo(x + 3, y + h - 3); c.lineTo(x + w - 3, y + h - 3); c.lineTo(x + w - 3, y + 3); c.stroke();
    c.strokeStyle = 'rgba(16,16,16,.6)'; c.lineWidth = 2.4; c.strokeRect(x, y, w, h); hh.strokeStyle = '#3a0000'; hh.lineWidth = 3.4; hh.strokeRect(x, y, w, h);
    const nx = Math.max(1, Math.round(w / 34)), ny = Math.max(1, Math.round(h / 34)); for (let i = 0; i <= nx; i++) { rivet(x + 9 + (w - 18) * i / nx, y + 9); rivet(x + 9 + (w - 18) * i / nx, y + h - 9); } for (let i = 1; i < ny; i++) { rivet(x + 9, y + 9 + (h - 18) * i / ny); rivet(x + w - 9, y + 9 + (h - 18) * i / ny); }
    const f = R(), ix = x + 18, iy = y + 18, iw = w - 36, ih = h - 36;
    if (f < .16 && iw > 34 && ih > 34) { c.fillStyle = 'rgba(255,255,255,.07)'; c.strokeStyle = 'rgba(16,16,16,.6)'; c.lineWidth = 2; c.beginPath(); c.roundRect(ix, iy, iw, ih, 7); c.fill(); c.stroke(); hh.fillStyle = '#e4e4e4'; hh.strokeStyle = '#404040'; hh.lineWidth = 3; hh.beginPath(); hh.roundRect(ix, iy, iw, ih, 7); hh.fill(); hh.stroke(); c.fillStyle = 'rgba(20,20,20,.6)'; c.fillRect(ix + iw * .35, iy + ih * .5 - 2, iw * .3, 4); c.fillRect(ix - 3, iy + 6, 6, 10); c.fillRect(ix - 3, iy + ih - 16, 6, 10); }
    else if (f < .28 && iw > 30 && ih > 26) { const n = Math.floor(ih / 7); for (let i = 0; i < n; i++) { c.fillStyle = 'rgba(10,10,10,.62)'; c.fillRect(ix, iy + i * 7, iw, 3.4); c.fillStyle = 'rgba(255,255,255,.16)'; c.fillRect(ix, iy + i * 7 + 3.4, iw, 1.2); hh.fillStyle = '#505050'; hh.fillRect(ix, iy + i * 7, iw, 3.4); } }
    else if (f < .36 && iw > 40) { for (let r = 0; r < 2; r++) for (let i = 0, px = ix + 4; px < ix + iw * .7; i++) { const lw = 3 + R() * 7; c.fillStyle = 'rgba(245,245,240,.4)'; c.fillRect(px, iy + 6 + r * 9, lw, 5); px += lw + 2.5; } }
  }
  for (let i = 0; i < 70; i++) { const x = R() * N, y = R() * N, a = R() * 6.3, l = 6 + R() * 26; c.strokeStyle = `rgba(255,255,255,${.08 + R() * .12})`; c.lineWidth = .8; c.beginPath(); c.moveTo(x, y); c.lineTo(x + Math.cos(a) * l, y + Math.sin(a) * l); c.stroke(); }
  for (let i = 0; i < 260; i++) { const p = plates[R() * plates.length | 0], e = R() * 4 | 0, x = e < 2 ? p[0] + R() * p[2] : p[0] + (e === 2 ? 0 : p[2]) + (R() - .5) * 7, y = e < 2 ? p[1] + (e ? p[3] : 0) + (R() - .5) * 7 : p[1] + R() * p[3]; c.fillStyle = `rgba(${R() < .5 ? '30,24,20' : '235,235,230'},${.25 + R() * .3})`; c.fillRect(x, y, 1 + R() * 2.6, 1 + R() * 2.2); }
  for (let i = 0; i < 46; i++) { const p = plates[R() * plates.length | 0], x = p[0] + 6 + R() * (p[2] - 12), y = p[1] + 2, l = 30 + R() * Math.min(120, p[3]), gr = c.createLinearGradient(0, y, 0, y + l); gr.addColorStop(0, `rgba(30,22,16,${.1 + R() * .14})`); gr.addColorStop(1, 'rgba(30,22,16,0)'); c.fillStyle = gr; c.fillRect(x, y, 2 + R() * 5, l); }
  const src = hh.getImageData(0, 0, N, N).data, col = c.getImageData(0, 0, N, N).data, nd = new Uint8ClampedArray(N * N * 4), at = (x, y) => src[(((y + N) % N) * N + (x + N) % N) * 4]; let mean = 0;
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { const i = (y * N + x) * 4, dx = (at(x + 1, y) - at(x - 1, y)) / 255, dy = (at(x, y + 1) - at(x, y - 1)) / 255; nd[i] = 128 - dx * 300; nd[i + 1] = 128 + dy * 300; nd[i + 2] = at(x, y) < 120 ? 235 : 150 + (col[i] - 180) * .8; nd[i + 3] = 255; mean += col[i]; }
  const Nc = document.createElement('canvas'); Nc.width = Nc.height = N; Nc.getContext('2d').putImageData(new ImageData(nd, N, N), 0, 0);
  const set = (t, srgb) => { t.wrapS = t.wrapT = THREE.RepeatWrapping; t.anisotropy = 8; if (srgb) t.colorSpace = THREE.SRGBColorSpace; t.needsUpdate = true; return t; }, m = mean / (N * N * 255);
  _armor = { a: set(new THREE.CanvasTexture(C), true), n: set(new THREE.CanvasTexture(Nc), false), mean: new THREE.Color().setRGB(m, m, m, THREE.SRGBColorSpace), on: { value: 1 }, canvas: C }; return _armor;
}
