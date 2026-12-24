import { HP, PI } from '../util.js';
import { S2, bx, rod, TAU } from '../units/east_kit.js';
import { raw } from './eastkit.js';

/* Yaogan on Long March 4C at pad 94, Jiuquan. Rocket 47.98 x 3.35 m with the 4.2 m fairing; the tower measured against it in three launch
   photos. Metres, rocket axis at the origin, tower along +x with its lettered sides to front and back */
const WHT = [0xeceae4, 0, 0, .05, 0, .5], NAVY = [0x24336e, 0, 0, .1, 0, .55], REDP = [0xc9281e, 0, 0, .05, 0, .5], STAR = [0xf0c63a, 0, 0, 0, 0, .5], GRY = [0x9a9c98, 0, 0, .1, 0, .6];
const CONC = [0xcfcaba, 0, 0, 0, 0, .9], CONC2 = [0xb5b0a1, 0, 0, 0, 0, .92], PAVE = [0xb9b3a4, 0, 0, 0, 0, .95], TURQ = [0x2c9aad, 0, 0, .15, 0, .55], TURQ2 = [0x23788c, 0, 0, .15, 0, .6], SLATE = [0x2b4a5c, 0, 0, .2, 0, .6], CURT = [0xe4e8e6, 0, 0, 0, 0, .7], LIME = [0x8fae3c, 0, 0, .1, 0, .6], BLU = [0x1f3f9e, 0, 0, .15, 0, .5], TXT = [0xc4524a, 0, 0, 0, 0, .7], GOLD = [0xc9a95a, 0, 0, .1, 0, .6], STEEL = [0x767d80, 0, 0, .4, 0, .5], TILE = [0xa5492f, 0, 0, 0, 0, .85];
const box = (b, w, h, d, x, y, z, c, o) => b.box(w, h, d, x, y, z, c, { bevel: 0, ...o });
/* brush strokes in a unit square, y down */
const GLY = {
  zhong: [[.18, .28, .82, .28], [.18, .64, .82, .64], [.18, .28, .18, .64], [.82, .28, .82, .64], [.5, 0, .5, 1]],
  guo: [[.1, .05, .9, .05], [.1, .95, .9, .95], [.1, .05, .1, .95], [.9, .05, .9, .95], [.3, .27, .7, .27], [.32, .5, .68, .5], [.27, .74, .73, .74], [.5, .27, .5, .74]],
  jiu: [[.05, .12, .17, .24], [.02, .4, .15, .5], [.03, .95, .2, .68], [.3, .1, .95, .1], [.36, .36, .92, .36], [.36, .36, .36, .95], [.92, .36, .92, .95], [.36, .95, .92, .95], [.36, .72, .92, .72], [.54, .1, .52, .58], [.74, .1, .76, .58]],
  quan: [[.5, 0, .42, .1], [.26, .1, .74, .1], [.26, .28, .74, .28], [.26, .46, .74, .46], [.26, .1, .26, .46], [.74, .1, .74, .46], [.5, .46, .5, .98], [.12, .6, .38, .6], [.38, .6, .08, .92], [.88, .56, .6, .7], [.58, .62, .95, .95]],
  wei: [[.15, .1, .84, .1], [.84, .1, .8, .52], [.5, .1, .5, .92], [.05, .92, .95, .92]],
  xing: [[.28, .02, .72, .02], [.28, .22, .72, .22], [.28, .42, .72, .42], [.28, .02, .28, .42], [.72, .02, .72, .42], [.32, .47, .12, .7], [.2, .62, .85, .62], [.5, .42, .5, .97], [.25, .79, .78, .79], [.08, .97, .93, .97]],
  fa: [[.3, .06, .2, .32], [.08, .32, .92, .32], [.5, .02, .1, .95], [.36, .55, .8, .55], [.8, .55, .34, .96], [.42, .6, .93, .95], [.66, .06, .8, .2]],
  she: [[.28, 0, .2, .1], [.12, .12, .45, .12], [.12, .12, .12, .65], [.45, .12, .45, .95], [.12, .3, .45, .3], [.12, .47, .45, .47], [.02, .66, .45, .66], [.42, .64, .05, .95], [.55, .3, 1, .3], [.82, .05, .82, .95], [.62, .5, .7, .65]],
  xin: [[.1, .48, .02, .78], [.3, .38, .34, .85], [.34, .87, .72, .9], [.72, .9, .76, .68], [.48, .18, .58, .4], [.82, .4, .95, .68]],
  hang: [[.24, 0, .18, .12], [.1, .14, .42, .14], [.1, .14, .06, .95], [.42, .14, .42, .95], [.0, .5, .5, .5], [.72, .04, .76, .16], [.54, .24, .98, .24], [.62, .42, .86, .42], [.62, .42, .52, .95], [.86, .42, .88, .92], [.88, .92, 1, .84]],
  J: [[.75, 0, .75, .95], [.75, .95, .25, .95], [.25, .95, .25, .7]], S: [[.85, .05, .15, .05], [.15, .05, .15, .5], [.15, .5, .85, .5], [.85, .5, .85, .95], [.85, .95, .15, .95]], L: [[.2, 0, .2, .95], [.2, .95, .85, .95]], C: [[.85, .05, .15, .05], [.15, .05, .15, .95], [.15, .95, .85, .95]],
  tian: [[.12, .1, .88, .1], [.05, .45, .95, .45], [.5, .1, .06, .95], [.5, .45, .95, .95]],
};
export function glyph(b, g, s, x, y, z, c, t = .12) { for (const [a, e, f, h] of GLY[g] || g) { const u = (f - a) * s, v = (e - h) * s, l = Math.hypot(u, v) + t * s; b.box(l, t * s, .08, x + ((a + f) / 2 - .5) * s, y + (.5 - (e + h) / 2) * s, z, c, { bevel: 0, rz: Math.atan2(v, u) }); } }

/* heights from the engine bells; markings on both faces */
export function changzheng(b) {
  const L = (r, c, seg = 20) => b.lathe(r, 0, 0, 0, c, { axis: 'y', seg, crease: .5 }), R = 1.675;
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.lathe([[.62, 0], [.5, .6], [.3, 1.05]], x * .72, 0, z * .72, 'd', { axis: 'y', seg: 10, crease: .6 });
  L([[R - .1, .9], [R + .02, .95], [R + .02, 2], [R, 2.02]], NAVY); L([[R, 2], [R, 23.5], [R - .1, 23.55]], WHT, 24); for (const y of [8.2, 15.4]) L([[R + .012, y], [R + .012, y + .1]], GRY, 24);
  b.cyl(1.15, 1.5, 0, 24.2, 0, 'k', { seg: 10 }); for (let i = 0; i < 10; i++) { const q = (t, y) => [Math.sin(t * TAU / 10) * 1.58, y, Math.cos(t * TAU / 10) * 1.58]; rod(b, q(i, 23.5), q(i + .5, 24.9), .16, .16, WHT); rod(b, q(i + 1, 23.5), q(i + .5, 24.9), .16, .16, WHT); }
  L([[R - .1, 24.8], [R + .02, 24.85], [R + .02, 25.4], [R, 25.42]], NAVY, 24); L([[R, 25.4], [R, 37.3]], WHT, 24); L([[R + .02, 37.25], [R + .02, 37.8]], NAVY, 24); for (const [y, a] of [[33.5, .5], [35.6, -1.6], [35.2, 2.4], [30.2, 1.7], [32, -2.3]]) b.at(0, y, 0, a, () => bx(b, .5, 1.1, .3, 0, 0, R, WHT, .06));
  L([[R, 37.8], [2.1, 39.5], [2.1, 44.2], [1.96, 45.2], [1.62, 46.35], [1.08, 47.35], [.7, 47.75], [.001, 47.98]], WHT, 28); for (const y of [39.45, 44.1]) L([[2.12, y], [2.15, y + .04], [2.15, y + .2], [2.1, y + .24]], WHT, 28);
  /* four stub fins */
  for (let k = 0; k < 4; k++) b.at(0, 0, 0, PI / 4 + k * HP, () => b.ext([[R - .1, 3.6], [R + 1.15, 1.7], [R + 1.15, .75], [R - .1, .75]], .16, 0, 0, 0, WHT, { bevel: .02 }));
  for (const f of [0, PI]) b.at(0, 0, 0, f, () => {
    b.at(0, 0, 0, .32, () => { for (const y of [3.6, 5.8, 8, 10.2, 12.4, 14.6, 16.8, 19, 21.2, 27, 29.2, 31.4]) box(b, .56, 1.2, .05, 0, y, R, REDP); });
    b.at(0, 42, 0, 0, () => { box(b, 2.3, 1.55, .05, 0, 0, 2.08, REDP); box(b, .42, .42, .07, -.72, .36, 2.08, STAR, { rz: .4 }); });
    b.at(0, 0, 0, -.3, () => { b.cyl(.5, .05, 0, 21, R, NAVY, { rx: HP, seg: 12 }); ['zhong', 'guo', 'hang', 'tian'].forEach((g, i) => glyph(b, g, 1.15, 0, 19.3 - i * 1.55, R + .02, NAVY, .15)); });
  });
}

const T0 = 8.5, H = 64, SX = 18.6, Z = 5.25, ARM = 6.5;
/* half of the enclosure, swung right back against the side of the tower: turquoise lattice, then the open floors with their white curtains */
const FL = [11.2, 14.1, 16.5, 19.2, 21.7, 24.3, 26.5, 28.9, 31.4, 34, 36.6, 39.4, 51.6].map(v => H - v);
function arm(b, s) {
  const z0 = s * Z, z1 = s * (Z + ARM), y0 = 3, y1 = H - 9.7, X = [T0 - 1.3, T0 + 4.6, T0 + 11.8], r = (p, q, w, c = TURQ) => rod(b, p, q, w, w, c);
  for (const x of X) r([x, 0, z1], [x, y1, z1], .5, x === X[2] ? TURQ2 : TURQ); for (const x of [X[0], X[1]]) r([x, 0, z0], [x, y1, z0], .5, TURQ2);
  const n = 11, q = (y1 - y0) / n; for (let i = 0; i < n; i++) { const a = y0 + i * q, c = a + q, u = i % 2; r([X[0], c, z1], [X[1], c, z1], .34); r([X[u], a, z1], [X[1 - u], c, z1], .28); r([X[0], a + q / 2, z1], [X[1], a + q / 2, z1], .2, TURQ2); r([X[0], c, z0], [X[0], c, z1], .34); r([X[0], a, u ? z0 : z1], [X[0], c, u ? z1 : z0], .28); box(b, 5.4, .12, ARM - .6, (X[0] + X[1]) / 2, c, (z0 + z1) / 2, SLATE); }
  /* stair flights inside the lattice show as light treads */
  for (let i = 0; i < n; i++) rod(b, [X[0] + 1.2, y0 + i * q + .2, z1 - s * 1.3], [X[1] - 1.2, y0 + (i + 1) * q - .3, z1 - s * 1.3], .16, .9, i % 3 ? STEEL : WHT);
  /* recess: curtain bent round the rocket's half circle, door slits, floor plates with a kerb */
  const xm = (X[1] + X[2]) / 2, m = 8, cur = (y, Y, c, k = 0) => { const p = []; for (let i = 0; i < m; i++) { const f = t => [xm + Math.cos(t * PI / m) * (3.1 - k), z1 - s * (.25 + Math.sin(t * PI / m) * (4.4 - k))], [a, d] = [f(i), f(i + 1)], Q = [[a[0], y, a[1]], [d[0], y, d[1]], [d[0], Y, d[1]], [a[0], Y, a[1]]], w = s < 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]; for (const j of w) p.push(...Q[j]); } raw(b, p, c); };
  cur(y0, y1, CURT); box(b, .5, y1, ARM - .8, X[1] + .1, y1 / 2, (z0 + z1) / 2, SLATE); box(b, .4, y1, ARM - .4, X[2], y1 / 2, (z0 + z1) / 2, SLATE); for (const x of [-2.6, 2.6]) r([xm + x, y0, z1 - s * .5], [xm + x, y1, z1 - s * .5], .22, LIME);
  FL.concat(y0).forEach((y, i) => { box(b, 7.2, .3, 1.7, xm, y, z1 - s * .75, i % 3 === 1 ? LIME : TURQ2); for (const x of [-1, 1]) box(b, 1.3, .3, ARM - 1.6, xm + x * 2.9, y, (z0 + z1) / 2, SLATE); r([X[1], y + 1.1, z1], [X[2], y + 1.1, z1], .12); box(b, 1, 1.9, .2, xm, y + 1.25, z1 - s * 4.55, 'k'); if (i % 4 === 1) box(b, 1.5, .8, .6, xm - 2, y + .55, z1 - s * .5, REDP); });
  /* truss across the head */
  const h0 = H - 9.7, h1 = H - 8.2; for (const y of [h0, h1]) { r([X[0], y, z1], [X[2], y, z1], .4); r([X[0], y, z0], [X[0], y, z1], .4); r([X[2], y, z0], [X[2], y, z1], .4); } for (let i = 0; i < 12; i++) { const x = X[0] + (X[2] - X[0]) * i / 12, e = X[0] + (X[2] - X[0]) * (i + 1) / 12; r([x, i % 2 ? h1 : h0, z1], [e, i % 2 ? h0 : h1, z1], .22); } box(b, X[2] - X[0], .15, ARM, (X[0] + X[2]) / 2, h1, (z0 + z1) / 2, SLATE);
}
/* tower crane folded on the roof */
function crane(b) {
  const r = (p, q, w = .24, c = TURQ) => rod(b, p, q, w, w, c), w = y => 1.75 - .75 * (y - 3) / 9.8;
  b.cyl(1.2, 2.6, 0, 1.3, 0, 'd', { seg: 10 }); b.cyl(1.9, .5, 0, 2.7, 0, TURQ2, { seg: 14 }); bx(b, 2.5, 3.6, 2.8, -3.1, 4.1, 0, BLU, .12); box(b, 3.2, .3, 2.2, -2.6, 2.2, 0, TURQ2);
  for (const x of [-1, 1]) for (const z of [-1, 1]) r([x * w(3), 3, z * w(3)], [x * w(12.8), 12.8, z * w(12.8)], .34); for (let i = 0; i < 5; i++) { const a = 3 + i * 1.96, c = a + 1.96, u = i % 2 ? 1 : -1; for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { r([-u * w(a), a, w(a)], [u * w(c), c, w(c)], .18); r([-w(c), c, w(c)], [w(c), c, w(c)], .18); }); }
  for (const z of [-.9, .9]) { r([1.4, 3.4, z], [4.6, 4.2, z], .3); r([4.6, 4.2, z], [3.4, 7, z], .3); r([3.4, 7, z], [1.2, 5.2, z], .3); r([2.6, 3.8, z], [3.4, 7, z], .2); r([4.5, 4.4, z], [w(12), 12.4, z * .8], .1); r([-4.2, 5.8, z], [-w(12), 12.4, z * .8], .1); } bx(b, 3.4, 1.1, 1.6, 1.6, 2.7, .4, REDP, .08);
  const v = y => 1 - .55 * (y - 12.8) / 6.8; for (const x of [-1, 1]) for (const z of [-1, 1]) r([x * v(12.8), 12.8, z * v(12.8)], [x * v(19.6), 19.6, z * v(19.6)], .16, STEEL); for (let i = 0; i < 4; i++) { const a = 12.8 + i * 1.7, c = a + 1.7, u = i % 2 ? 1 : -1; for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => r([-u * v(a), a, v(a)], [u * v(c), c, v(c)], .11, STEEL)); }
  box(b, 1.9, .2, 1.9, 0, 19.6, 0, STEEL); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { r([-.95, 20.7, .95], [.95, 20.7, .95], .1, STEEL); r([.95, 19.6, .95], [.95, 20.7, .95], .1, STEEL); }); b.cyl(.07, 2.4, 0, 21.6, 0, 'm', { seg: 5 });
}
export function pad94(b) {
  /* apron, launch table over its flame trench, trench running out to -x */
  box(b, 64, .3, 64, 9.4, .0, 0, PAVE); for (const x of [-12, 9, 30]) box(b, .3, .05, 64, x, .16, 0, CONC2); for (const z of [-20, 20]) box(b, 64, .05, .3, 9.4, .16, z, CONC2);
  box(b, 20, .1, 9, -12, .15, 0, 'k'); S2(s => { box(b, 20, 1.4, 1, -12, .7, s * 5, CONC); box(b, 20, .05, .5, -12, 1.42, s * 5, GOLD); }); b.ext([[-4, 0], [4, 0], [4, .4], [-4, 4]], 8.6, 3, .1, 0, CONC2, { ry: -HP, bevel: 0 });
  for (const x of [-1, 1]) for (const z of [-1, 1]) box(b, .9, 3.4, .9, x * 3, 1.8, z * 3, STEEL); b.lathe([[3.9, 3.4], [3.9, 4.2], [2.0, 4.2], [2.0, 3.4]], 0, 0, 0, STEEL, { axis: 'y', seg: 16, crease: .3 }); b.lathe([[6.2, .16], [6.2, .24], [5.2, .24], [5.2, .16]], 0, 0, 0, 't', { axis: 'y', seg: 28, crease: .3 });
  /* tower: shaft, overhanging head, balconies up the back */
  box(b, SX - 1, H - 11, Z * 2 - .1, T0 + 1 + (SX - 1) / 2, (H - 11) / 2, 0, CONC); b.ext([[0, H - 10], [0, H], [21.7, H], [21.7, H - 8.2], [SX, H - 11.6], [0, H - 11.6]], Z * 2, T0, 0, 0, CONC, { ry: HP, bevel: .06 });
  box(b, 20.5, .5, Z * 2 - 1, T0 + 10.9, H + .25, 0, CONC2); box(b, 9, .3, Z * 2 - 2.4, T0 + 16, H + .6, 0, 't'); box(b, .5, H - 12, 7, T0 - .1, H / 2 - 6, 0, SLATE);
  for (let i = 0; i < 9; i++) { const y = 6 + i * 5.3; box(b, 1.6, 1, 7, T0 + SX + .8, y, 0, CONC); box(b, .1, 2.6, 4.6, T0 + SX + .03, y + 2.1, 0, 'g'); }
  S2(s => b.at(0, 0, 0, 0, () => {
    const z = s * (Z + .04), wx = x => T0 + x, face = f => b.at(0, 0, 0, s > 0 ? 0 : PI, () => f(x => s * wx(x)));
    b.cyl(2.6, .1, wx(14.8), H - 5.9, z, SLATE, { rx: HP, seg: 24 }); for (const q of [-.9, .9]) { box(b, .16, 4.9, .14, wx(14.8 + q), H - 5.9, z + s * .02, CONC2); box(b, 4.9, .16, .14, wx(14.8), H - 5.9 + q, z + s * .02, CONC2); }
    for (const x of [2.2, 3.4, 5.2, 6.3]) box(b, .8, 1.5, .1, wx(x), H - 3.8, z, 'k');
    face(X => { const M = q => q * s, g = (n, k, x, y) => glyph(b, n, k, X(x), H - y, Z + .06, TXT, .13); g('zhong', 1.9, s > 0 ? 17.2 : 13.4, 14.1); g('guo', 1.9, s > 0 ? 17.2 : 13.4, 16.9); g('jiu', 1.9, s > 0 ? 13.4 : 17.2, 14.1); g('quan', 1.9, s > 0 ? 13.4 : 17.2, 16.9); ['wei', 'xing', 'fa', 'she', 'zhong', 'xin'].forEach((n, i) => g(n, 2.9, 15.2, 21.8 + i * 5.1)); ['J', 'S', 'L', 'C'].forEach((n, i) => glyph(b, n, .8, X(16) + (i - 1.5) * .95, H - 10.7, Z + .06, TXT, .2)); });
    for (const x of [13.6, 16.9]) { box(b, 2.7, 5.6, .06, wx(x), H - 55.4, z, GOLD); for (let i = 1; i < 6; i++) box(b, 2.7, .12, .08, wx(x), H - 58.2 + i * .93, z, CONC); } arm(b, s);
  }));
  /* swing platforms at the front, dark against the rest */
  for (const z of [-3.5, 3.5]) rod(b, [T0 - 3.6, 0, z], [T0 - 3.6, H - 12, z], .4, .4, SLATE); for (let i = 1; i < 11; i++) { const y = i * 4.9; box(b, 3.4, .2, 7.4, T0 - 2, y, 0, SLATE); rod(b, [T0 - 3.6, y - 4.9, i % 2 ? 3.5 : -3.5], [T0 - 3.6, y, i % 2 ? -3.5 : 3.5], .22, .22, SLATE); if (i > 2 && i < 9) box(b, 1.6, .7, 2, T0 - 2.6, y + .5, i % 2 ? 1.6 : -1.6, i % 3 ? [0xb8512c, 0, 0, .1, 0, .6] : BLU); }
  b.at(T0 + 5.7, H + .5, 0, 0, () => crane(b));
  /* floodlight lattices at the corners of the apron */
  for (const [x, z] of [[-19, -27], [-19, 27], [38, -27]]) b.at(x, 0, z, 0, () => { const h = 19, w = 1.1; for (const x of [-1, 1]) for (const z of [-1, 1]) rod(b, [x * w, 0, z * w], [x * w * .8, h, z * w * .8], .2, .2, STEEL); for (let i = 0; i < 5; i++) for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => rod(b, [i % 2 ? w : -w, i * 3.8, w], [i % 2 ? -w * .9 : w * .9, i * 3.8 + 3.8, w * .92], .14, .14, STEEL)); for (const y of [-2.4, 0]) { box(b, 4.4, .3, 1.4, 0, h + y, 0, STEEL); for (let i = 0; i < 4; i++) box(b, .8, .8, .5, -1.6 + i * 1.07, h + y + .7, .5, [0xfff2cf, 0, 0, 0, .7, .4]); } });
  /* white service block under a red tile roof, store beside it */
  b.at(-8, 0, 23.5, 0, () => { box(b, 16, 4.6, 8, 0, 2.3, 0, WHT); box(b, 16.1, .9, 8.1, 0, .45, 0, CONC2); b.loft([{ at: 4.6, pts: [[-8.8, -4.8], [8.8, -4.8], [8.8, 4.8], [-8.8, 4.8]] }, { at: 7.4, pts: [[-4.6, -.2], [4.6, -.2], [4.6, .2], [-4.6, .2]] }], 0, 0, 0, TILE, { axis: 'y', crease: .2 }); S2(s => { for (let i = 0; i < 5; i++) box(b, 1.5, 1.6, .1, -6 + i * 3, 2.7, s * 4.02, 'g'); }); box(b, 1.5, 2.6, .14, 0, 1.4, 4.02, 'd'); });
  b.at(27, 0, 23.5, 0, () => { box(b, 18, 4.2, 8, 0, 2.1, 0, WHT); box(b, 18.6, .5, 8.6, 0, 4.4, 0, CONC2); box(b, 16.6, .2, 6.6, 0, 4.7, 0, 't'); for (let i = 0; i < 4; i++) box(b, 3, 3.2, .14, -6.3 + i * 4.2, 1.7, 4.02, i % 2 ? BLU : GRY); S2(s => { for (let i = 0; i < 2; i++) box(b, .1, 1.3, 1.6, s * 9.02, 2.6, -1.6 + i * 3.2, 'g'); }); });
}
