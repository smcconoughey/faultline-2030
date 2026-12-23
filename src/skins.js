import * as THREE from 'three';
import { flagAt, paintFlags } from './flagart.js';

/* Painted atlas for people. Each kit owns a 512×512 block of tiling materials: uniform cloth, trousers, webbing, helmet cover
   and a screen. Two shared blocks hold faces (multiplied by the skin colour) and civilian cloth (multiplied by the dye).
   Magenta marks team colour, pure green is cut out. */
const SW = 2048, SZ = 2048;
const KITS = ['ranger', 'conscript', 'militia', 'worker', 'engineer', 'hacker', 'saboteur', 'tommy', 'sas', 'ratnik', 'spetsnaz', 'kpa', 'stormcorps', 'faces', 'civ'];
const ORG = i => [(i & 3) * 512, (i >> 2) * 512];
const FACES = ['plain', 'm1', 'm2', 'm3', 'beard', 'paint', 'bala', 'f1', 'f2', 'old', 'grey', 'young'], FW = 128, FH = 170;
const REG = { cloth: [0, 0, 352, 352], legs: [0, 352, 352, 160], web: [352, 0, 160, 160], cover: [352, 160, 160, 160], gun: [352, 320, 160, 110] };
['denim', 'knit', 'check', 'weave', 'hair', 'stripe'].forEach((n, i) => { REG[n] = [(i % 3) * 170, (i / 3 | 0) * 170, 170, 170]; });
FACES.forEach((n, i) => { REG[n] = [(i & 3) * FW, (i >> 2) * FH, FW, FH]; });
export const uvOf = (kit, reg, u, v) => { const o = ORG(Math.max(0, KITS.indexOf(kit))), r = REG[reg]; return [(o[0] + r[0] + 2 + Math.min(1, Math.max(0, u)) * (r[2] - 4)) / SW, 1 - (o[1] + r[1] + 2 + (1 - Math.min(1, Math.max(0, v))) * (r[3] - 4)) / SZ]; };

/* u along the fly, v up from the foot of the flag */
export const flagUV = (n, u, v) => { const o = flagAt(n); return [(o[0] + 2 + u * 252) / SW, 1 - (o[1] + 2 + (1 - v) * 124) / SZ]; };

/* pat: multi = brushed multi-terrain, digi = pixel, flora = Russian pixel flora, leaf = leaf print, plain */
const LOOK = {
  ranger: { pat: 'multi', base: '#b9a67c', camo: ['#9c8a62', '#83845c', '#cfc19a', '#6b5840', '#ded3b4'], web: '#9a875c' },
  conscript: { pat: 'digi', base: '#76795c', camo: ['#56633f', '#a9a588', '#3f4630', '#6a4a37'], web: '#5a5f46' },
  militia: { pat: 'plain', base: '#a08c66', camo: ['#94805a', '#ad9a74'], web: '#5e472f', legs: '#544c40' },
  worker: { pat: 'plain', base: '#55657a', camo: ['#4c5b70', '#5f7086'], web: '#e07a1a', legs: '#4a4a48' },
  engineer: { pat: 'multi', base: '#b9a67c', camo: ['#9c8a62', '#83845c', '#cfc19a', '#6b5840', '#ded3b4'], web: '#8d7a50' },
  hacker: { pat: 'digi', base: '#76795c', camo: ['#56633f', '#a9a588', '#3f4630', '#6a4a37'], web: '#4c5140' },
  tommy: { pat: 'multi', base: '#8f8a62', camo: ['#57603a', '#5f4c36', '#b3a67c', '#38331f', '#c6bb92'], web: '#797058' },
  sas: { pat: 'multi', base: '#857f5a', camo: ['#525a38', '#594833', '#a89c74', '#34301e', '#b9ae86'], web: '#4b4a36' },
  ratnik: { pat: 'flora', base: '#6b7346', camo: ['#454c2a', '#8f9860', '#2c3020', '#5e4a34'], web: '#4a4d34' },
  spetsnaz: { pat: 'plain', base: '#857647', camo: ['#7a6b3f', '#918251'], web: '#292b25', legs: '#6f6340' },
  kpa: { pat: 'plain', base: '#6f6040', camo: ['#645636', '#7a6b48'], web: '#4f4326' },
  stormcorps: { pat: 'leaf', base: '#5c6440', camo: ['#2a3020', '#7d7a52', '#1c1e17', '#574631'], web: '#6e6c56' },
  saboteur: { pat: 'plain', base: '#33363d', camo: ['#2c2f35', '#3b3f47'], web: '#7d6e4a', legs: '#4a4238' },
};

function paint(cv) {
  const g = cv.getContext('2d'); let sd = 12345;
  const R = () => (sd = (sd * 16807) % 2147483647) / 2147483647, rr = (a, b) => a + (b - a) * R();
  const line = (pts, col, w = 1) => { g.strokeStyle = col; g.lineWidth = w; g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); g.stroke(); };
  const blob = (x, y, r, col, sx = 1.4) => { const n = 11, p = []; for (let i = 0; i < n; i++) { const a = i / n * 6.2832, q = r * rr(.5, 1.3); p.push([x + Math.cos(a) * q * sx, y + Math.sin(a) * q / sx * 1.2]); } g.fillStyle = col; g.beginPath(); g.moveTo((p[0][0] + p[n - 1][0]) / 2, (p[0][1] + p[n - 1][1]) / 2); for (let i = 0; i < n; i++) { const q = p[(i + 1) % n]; g.quadraticCurveTo(p[i][0], p[i][1], (p[i][0] + q[0]) / 2, (p[i][1] + q[1]) / 2); } g.fill(); };
  const PAT = {
    multi(w, h, L, k = 1) { const n = w * h / 1000; for (let i = 0; i < n * .55; i++) { g.globalAlpha = .75; blob(R() * w, R() * h, rr(14, 26) * k, L.camo[i % 3], 1.8); } g.globalAlpha = .92; for (let i = 0; i < n * .8; i++) blob(R() * w, R() * h, rr(5, 12) * k, L.camo[[0, 1, 3, 2][i & 3]], 2); g.globalAlpha = 1; for (let i = 0; i < n * .8; i++) blob(R() * w, R() * h, rr(2, 5) * k, L.camo[i % 3 ? 3 : 4], 2.2); },
    digi(w, h, L, k = 1) { const c = Math.max(2, Math.round(4 * k)); for (let i = 0, n = w * h / 520 / k; i < n; i++) { let x = Math.floor(R() * w / c), y = Math.floor(R() * h / c); g.fillStyle = L.camo[i % L.camo.length]; for (let q = i % 3 ? 14 : 6; q--;) { g.fillRect(x * c, y * c, c * (R() < .5 ? 3 : 1), c); R() < .6 ? x += R() < .5 ? 2 : -2 : y += R() < .5 ? 1 : -1; } } },
    flora(w, h, L, k = 1) { const c = 3; for (let i = 0, n = w * h / 420 / k; i < n; i++) { let x = Math.floor(R() * w / c), y = Math.floor(R() * h / c); g.fillStyle = L.camo[[0, 1, 0, 2, 3][i % 5]]; for (let q = i % 4 ? 16 : 6; q--;) { g.fillRect(x * c, y * c, c, c * (R() < .5 ? 3 : 1)); R() < .35 ? x += R() < .5 ? 1 : -1 : y += R() < .5 ? 2 : -1; } } },
    leaf(w, h, L, k = 1) { for (let i = 0, n = w * h / 420 / k; i < n; i++) { const x = R() * w, y = R() * h, a = R() * 6.3, l = rr(9, 17) * k; g.save(); g.translate(x, y); g.rotate(a); g.fillStyle = L.camo[i & 3]; g.beginPath(); g.moveTo(-l, 0); g.quadraticCurveTo(-l * .2, -l * .7, l, 0); g.quadraticCurveTo(-l * .2, l * .7, -l, 0); g.fill(); g.restore(); } },
    plain(w, h, L) { for (let i = 0; i < 40; i++) { g.globalAlpha = .3; blob(R() * w, R() * h, rr(12, 34), L.camo[i & 1], 1); } g.globalAlpha = 1; },
  };
  /* soft creases, worn patches and thread */
  const worn = (w, h, k = 1) => { g.lineCap = 'round'; for (let i = 0, n = w * h / 5200; i < n; i++) { const x = R() * w, y = R() * h, l = rr(18, 60) * k, a = 1.57 + rr(-.6, .6), dx = Math.cos(a) * l, dy = Math.sin(a) * l; for (const [o, c, q] of [[0, 'rgba(0,0,0,.085)', 7], [0, 'rgba(0,0,0,.1)', 3], [-4, 'rgba(255,255,255,.07)', 4]]) { g.strokeStyle = c; g.lineWidth = q * k; g.beginPath(); g.moveTo(x + o, y); g.quadraticCurveTo(x + o + dx * .5 + rr(-8, 8), y + dy * .5, x + o + dx, y + dy); g.stroke(); } } };
  const region = (r, fn) => { g.save(); g.beginPath(); g.rect(r[0], r[1], r[2], r[3]); g.clip(); g.translate(r[0], r[1]); fn(r[2], r[3]); g.restore(); };
  g.fillStyle = '#7a756a'; g.fillRect(0, 0, SW, SZ);

  KITS.forEach((name, ki) => {
    const L = LOOK[name]; if (!L) return; g.save(); g.translate(...ORG(ki));
    region(REG.cloth, (w, h) => { g.fillStyle = L.base; g.fillRect(0, 0, w, h); PAT[L.pat](w, h, L); worn(w, h); });
    region(REG.legs, (w, h) => { g.fillStyle = L.legs || L.base; g.fillRect(0, 0, w, h); if (!L.legs) PAT[L.pat](w, h, L); worn(w, h); });
    region(REG.cover, (w, h) => { g.fillStyle = L.base; g.fillRect(0, 0, w, h); PAT[L.pat](w, h, L, .75); for (let i = 0; i < 24; i++) { const x = R() * w, y = R() * h; g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(x, y, 11, 2); g.fillStyle = 'rgba(255,255,255,.1)'; g.fillRect(x, y + 2, 11, 1); } });
    /* nylon with rows of webbing stitched every 38 mm */
    region(REG.web, (w, h) => { g.fillStyle = L.web; g.fillRect(0, 0, w, h); for (let y = 0; y < h; y += 2) { g.fillStyle = y & 2 ? 'rgba(255,255,255,.03)' : 'rgba(0,0,0,.05)'; g.fillRect(0, y, w, 1); } if (name !== 'worker') for (let y = 6; y < h; y += 20) { g.fillStyle = 'rgba(255,255,255,.13)'; g.fillRect(0, y, w, 1.5); g.fillStyle = 'rgba(255,255,255,.05)'; g.fillRect(0, y + 1.5, w, 8); g.fillStyle = 'rgba(0,0,0,.3)'; g.fillRect(0, y + 10, w, 2); for (let x = 9; x < w; x += 19) { g.fillStyle = 'rgba(0,0,0,.2)'; g.fillRect(x, y, 1.4, 10); } } });
    if (name === 'hacker') region(REG.gun, (w, h) => {
      g.fillStyle = '#03141a'; g.fillRect(0, 0, w, h); g.fillStyle = '#0b4d52'; g.fillRect(0, 0, w, 11); g.fillStyle = '#48e8d8'; g.fillRect(5, 3.5, 34, 4); g.fillStyle = '#f04838'; g.fillRect(w - 12, 3, 6, 5); g.fillStyle = '#f0c040'; g.fillRect(w - 21, 3, 6, 5);
      for (let i = 0; i < 10; i++) { g.fillStyle = i % 4 === 2 ? '#f0c040' : '#40e878'; g.fillRect(6 + (i % 3) * 5, 18 + i * 7, 16 + R() * 40, 3); }
      const nd = [[104, 32], [132, 26], [142, 52], [116, 58], [92, 66], [130, 78]]; for (const [a, c] of [[0, 1], [1, 2], [0, 3], [3, 2], [3, 4], [3, 5], [2, 5]]) line([nd[a], nd[c]], '#1c98a8', 1.4);
      nd.forEach((q, i) => { g.fillStyle = i === 2 ? '#ff5040' : '#58f0e8'; g.beginPath(); g.arc(q[0], q[1], i === 2 ? 4 : 3, 0, 6.3); g.fill(); }); g.strokeStyle = '#ff5040'; g.lineWidth = 1.4; g.beginPath(); g.arc(142, 52, 8, 0, 6.3); g.stroke(); g.strokeStyle = '#48e8d8'; g.lineWidth = 1; g.strokeRect(6.5, 95.5, w - 13, 7); g.fillStyle = '#40e878'; g.fillRect(8, 97, 92, 4);
    });
    g.restore();
  });

  /* ---------- faces: x is metres from the nose line, y metres above the ear line ---------- */
  g.save(); g.translate(...ORG(KITS.indexOf('faces')));
  FACES.forEach(name => region(REG[name], (w, h) => {
    const X = x => w / 2 + x * w / .16, Y = y => (1 - (y + .118) / .225) * h, K = w / .16, soft = (x, y, rx, ry, c, a) => { g.save(); g.translate(X(x), Y(y)); g.scale(rx * K, ry * K); const q = g.createRadialGradient(0, 0, 0, 0, 0, 1); q.addColorStop(0, `rgba(${c},${a})`); q.addColorStop(1, `rgba(${c},0)`); g.fillStyle = q; g.fillRect(-1, -1, 2, 2); g.restore(); };
    g.fillStyle = '#dedad6'; g.fillRect(0, 0, w, h); if (name === 'plain') return;
    const fem = name[0] === 'f', old = name === 'old' || name === 'grey', hair = old ? '#8a857e' : '#2a1c12';
    if (name === 'bala') { g.fillStyle = '#2c2c2a'; g.fillRect(0, 0, w, h); for (let x = 0; x < w; x += 3) { g.fillStyle = 'rgba(255,255,255,.05)'; g.fillRect(x, 0, 1, h); } soft(0, -.06, .03, .016, '0,0,0', .5); g.fillStyle = '#dedad6'; g.beginPath(); g.ellipse(X(0), Y(.002), .056 * K, .0165 * K, 0, 0, 6.3); g.fill(); }
    else { soft(0, .06, .07, .035, '255,250,240', .35); for (const s of [-1, 1]) { soft(s * .036, -.03, .024, .02, '205,110,90', fem ? .34 : .24); soft(s * .064, -.05, .02, .05, '70,30,20', .28); } soft(0, -.026, .013, .02, '210,120,100', .3); soft(0, -.082, .03, .009, '60,25,15', .35); }
    for (const s of [-1, 1]) {
      const ex = X(s * .031), ey = Y(-.001), rw = .0128 * K; soft(s * .031, .002, .021, .015, '60,28,20', .5); soft(s * .012, .004, .008, .012, '60,28,20', .4);
      g.save(); g.beginPath(); g.moveTo(ex - rw, ey + 1); g.quadraticCurveTo(ex, ey - (fem ? 7.5 : 6), ex + rw, ey + 1); g.quadraticCurveTo(ex, ey + 5, ex - rw, ey + 1); g.clip(); g.fillStyle = '#fff'; g.fillRect(ex - 12, ey - 9, 24, 18); g.fillStyle = '#4a2c18'; g.beginPath(); g.arc(ex, ey - .4, 3.9, 0, 6.3); g.fill(); g.fillStyle = '#0c0806'; g.beginPath(); g.arc(ex, ey - .4, 2, 0, 6.3); g.fill(); g.fillStyle = 'rgba(0,0,0,.28)'; g.fillRect(ex - 12, ey - 8, 24, 5); g.restore();
      g.strokeStyle = '#1c0f0a'; g.lineWidth = fem ? 2.4 : 1.7; g.beginPath(); g.moveTo(ex - rw - .5, ey + 1); g.quadraticCurveTo(ex, ey - (fem ? 8 : 6.5), ex + rw + .5, ey + 1); g.stroke(); line([[ex - rw * .7, ey + 4], [ex, ey + 5.2], [ex + rw * .7, ey + 4]], 'rgba(70,30,20,.45)', 1);
      if (name !== 'bala') { const by = Y(.0165); g.strokeStyle = hair; g.globalAlpha = .85; g.lineWidth = fem ? 2.4 : name === 'm3' ? 5 : 4; g.beginPath(); g.moveTo(X(s * .0145), by + 1.5); g.quadraticCurveTo(X(s * .034), by - 3.5, X(s * .049), by + 3); g.stroke(); g.globalAlpha = 1; }
    }
    if (name === 'bala') return;
    for (const s of [-1, 1]) { g.fillStyle = 'rgba(50,18,12,.75)'; g.beginPath(); g.ellipse(X(s * .0068), Y(-.0405), 2.6, 1.5, 0, 0, 6.3); g.fill(); line([[X(s * .014), Y(-.036)], [X(s * .026), Y(-.056)]], `rgba(80,35,25,${old ? .5 : .24})`, 1.6); }
    g.fillStyle = fem ? 'rgba(175,58,58,.75)' : 'rgba(165,85,72,.6)'; g.beginPath(); g.moveTo(X(-.0205), Y(-.0635)); g.quadraticCurveTo(X(-.007), Y(-.0565), X(0), Y(-.0595)); g.quadraticCurveTo(X(.007), Y(-.0565), X(.0205), Y(-.0635)); g.quadraticCurveTo(X(0), Y(-.0775), X(-.0205), Y(-.0635)); g.fill(); line([[X(-.021), Y(-.0637)], [X(-.007), Y(-.0628)], [X(.007), Y(-.0628)], [X(.021), Y(-.0637)]], 'rgba(60,15,12,.85)', 1.5);
    if (old) for (let i = 0; i < 3; i++) line([[X(-.035), Y(.034 + i * .011)], [X(0), Y(.037 + i * .011)], [X(.035), Y(.034 + i * .011)]], 'rgba(80,40,30,.28)', 1.2);
    const fuzz = (n, a, y0, col, moust) => { for (let i = 0; i < n; i++) { const x = rr(-.075, .075), y = rr(-.118, y0), ax = Math.abs(x), jaw = y < -.03 - (.066 - ax) * .55 || (ax > .053 && ax < .064 && y < -.004), m = moust && y < -.046 && y > -.058 && ax < .026; if (!(jaw || m) || (y > -.079 && y < -.054 && ax < .023 && !m)) continue; g.fillStyle = col; g.globalAlpha = a; g.fillRect(X(x), Y(y), 1.2, rr(1.5, 3.6)); } g.globalAlpha = 1; };
    if (name === 'm2') fuzz(2600, .22, -.01, hair, 1); if (name === 'm3') { fuzz(1500, .18, -.02, hair, 1); g.strokeStyle = hair; g.lineWidth = 5.5; g.beginPath(); g.moveTo(X(-.025), Y(-.058)); g.quadraticCurveTo(X(0), Y(-.044), X(.025), Y(-.058)); g.stroke(); } if (name === 'beard' || name === 'grey') fuzz(11000, .6, 0, hair, 1); if (name === 'm1') fuzz(900, .12, -.03, hair, 1);
    if (name === 'paint') { fuzz(900, .15, -.03, hair, 1); g.globalAlpha = .7; for (let i = 0; i < 9; i++) blob(X(rr(-.07, .07)), Y(-.1 + i * .02), rr(9, 17), ['#5a6a48', '#6a5a44', '#4a5440'][i % 3], 2); g.globalAlpha = 1; for (const s of [-1, 1]) { g.fillStyle = '#fff'; g.beginPath(); g.ellipse(X(s * .031), Y(-.001), 7, 2.6, 0, 0, 6.3); g.fill(); g.fillStyle = '#1a0f0a'; g.beginPath(); g.arc(X(s * .031), Y(-.001), 3.1, 0, 6.3); g.fill(); } }
  })); g.restore();

  /* ---------- civilian cloth, near white so vertex colour dyes it ---------- */
  g.save(); g.translate(...ORG(KITS.indexOf('civ')));
  region(REG.denim, (w, h) => { g.fillStyle = '#d6d6d8'; g.fillRect(0, 0, w, h); for (let i = -h; i < w; i += 3) line([[i, 0], [i + h, h]], 'rgba(255,255,255,.16)', 1); for (let i = 0; i < 14; i++) { g.globalAlpha = .16; blob(R() * w, R() * h, rr(10, 26), '#fff', .7); } g.globalAlpha = 1; worn(w, h, .7); });
  region(REG.knit, (w, h) => { g.fillStyle = '#d2d2d2'; g.fillRect(0, 0, w, h); for (let x = 0; x < w; x += 7) for (let y = 0; y < h; y += 6) { line([[x, y], [x + 3.5, y + 5]], 'rgba(255,255,255,.4)', 1.6); line([[x + 7, y], [x + 3.5, y + 5]], 'rgba(0,0,0,.18)', 1.6); } });
  region(REG.check, (w, h) => { g.fillStyle = '#e4e0da'; g.fillRect(0, 0, w, h); for (let i = 0; i < w; i += 34) { g.fillStyle = 'rgba(20,20,40,.36)'; g.fillRect(i, 0, 14, h); g.fillRect(0, i, w, 14); g.fillStyle = 'rgba(255,255,255,.5)'; g.fillRect(i + 23, 0, 2, h); g.fillRect(0, i + 23, w, 2); } worn(w, h, .7); });
  region(REG.weave, (w, h) => { g.fillStyle = '#dedcd8'; g.fillRect(0, 0, w, h); for (let i = 0; i < w; i += 2) { g.fillStyle = i & 2 ? 'rgba(255,255,255,.1)' : 'rgba(0,0,0,.05)'; g.fillRect(i, 0, 1, h); g.fillRect(0, i, w, 1); } worn(w, h, .8); });
  region(REG.hair, (w, h) => { g.fillStyle = '#b8b4b0'; g.fillRect(0, 0, w, h); for (let i = 0; i < 520; i++) { const x = R() * w, y = R() * h; line([[x, y], [x + rr(-5, 5), y + rr(22, 60)]], i & 1 ? 'rgba(255,255,255,.3)' : 'rgba(0,0,0,.26)', rr(.8, 2)); } });
  region(REG.stripe, (w, h) => { g.fillStyle = '#e2e0dc'; g.fillRect(0, 0, w, h); for (let x = 0; x < w; x += 14) { g.fillStyle = 'rgba(30,40,80,.32)'; g.fillRect(x, 0, 4, h); } worn(w, h, .7); });
  g.restore();
  paintFlags(g);
  /* thread grain on the cloth, coarse steps so the sheet still packs well */
  const im = g.getImageData(0, 0, SW, SZ), d = im.data, fx = ORG(13);
  for (let y = 0; y < SZ; y++) for (let x = 0; x < SW; x++) { if (y >= fx[1] && x >= fx[0] && x < fx[0] + 512) continue; const i = (y * SW + x) * 4, n = [.94, 1, 1.05][R() * 3 | 0]; d[i] *= n; d[i + 1] *= n; d[i + 2] *= n; }
  g.putImageData(im, 0, 0);
}

let _skin, _cv;
export function skinCanvas() { if (!_cv) { _cv = document.createElement('canvas'); _cv.width = SW; _cv.height = SZ; paint(_cv); } return _cv; }
export function skinTex() {
  if (_skin) return _skin;
  _skin = new THREE.CanvasTexture(skinCanvas()); _skin.colorSpace = THREE.SRGBColorSpace; _skin.anisotropy = 8; _skin.needsUpdate = true; return _skin;
}
