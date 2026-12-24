import { HP, PI } from '../util.js';
import { S2, bx, chunk, rod, TAU } from '../units/east_kit.js';

/* Bars-M on Soyuz-2.1a, service booms swung open. Pad and booms solved from three photos of the twin pad at Baikonur, colours and the
   rocket's markings from the Plesetsk launch. Metres; heights Y count from the rocket's tail, which hangs D below the deck (y = 0) */
const D = 6.95, PX = 8.44, PY = 9.68, OPEN = .69;
const BLU = [0x2a56a4, 0, 0, .15, 0, .6], BLU2 = [0x3f70bd, 0, 0, .15, 0, .6], BLU3 = [0x1e3d78, 0, 0, .15, 0, .7], YEL = [0xe2a81c, 0, 0, .1, 0, .55], RED = [0xb03226, 0, 0, .1, 0, .6], SILV = [0xb9bfc4, 0, 0, .7, 0, .35];
const WHT = [0xe9e9e3, 0, 0, .05, 0, .5], ORG = [0xd96a1e, 0, 0, .05, 0, .5], GRY = [0x85887f, 0, 0, .15, 0, .5], DECK = [0x70777c, 0, 0, .3, 0, .75], CON = [0xb9b3a5, 0, 0, 0, 0, .92], LINE = [0x8d897e, 0, 0, 0, 0, .95], TIN = [0xa3abb0, 0, 0, .35, 0, .6];
const box = (b, w, h, d, x, y, z, c) => b.box(w, h, d, x, y, z, c, { bevel: 0 });

/* four boosters round the tapered core, open truss, third stage and the fat fairing */
export function soyuz(b) {
  const L = (r, c, seg = 18) => b.lathe(r.map(([q, Y]) => [q, Y - D]), 0, 0, 0, c, { axis: 'y', seg, crease: .5 });
  L([[1.03, D], [1.05, 10.9]], ORG); L([[1.05, 10.9], [1.1, 13.9]], GRY); L([[1.1, 13.9], [1.35, 19.6], [1.475, 21.3], [1.33, 27.1], [.9, 27.3]], WHT, 22);
  b.cyl(.95, 1.3, 0, 27.7 - D, 0, 'k', { seg: 10 }); for (let i = 0; i < 10; i++) { const a = i / 10 * TAU, c = (i + .5) / 10 * TAU, e = (i + 1) / 10 * TAU, q = (t, Y) => [Math.sin(t) * 1.27, Y - D, Math.cos(t) * 1.27]; rod(b, q(a, 27.1), q(c, 28.25), .12, .12, GRY); rod(b, q(c, 28.25), q(e, 27.1), .12, .12, GRY); }
  L([[.9, 28.2], [1.33, 28.2], [1.33, 30.6]], ORG, 22); L([[1.33, 30.6], [1.33, 34.3]], WHT, 22); L([[1.33, 34.3], [1.33, 35.6], [1.86, 36.7]], GRY, 22); L([[1.86, 36.7], [1.86, 38.5]], ORG, 22);
  L([[1.86, 38.5], [1.86, 41.9], [.62, 45.75], [.36, 46.2], [.001, 46.3]], WHT, 24); L([[1.865, 41.75], [1.93, 41.78], [1.93, 42.0], [1.84, 42.05]], RED, 24);
  for (let k = 0; k < 4; k++) b.at(0, 0, 0, PI / 4 + k * HP, () => b.at(0, 0, 2.29, [-.0545, 0, 0], () => {
    const l = (r, c) => b.lathe(r, 0, 0, 0, c, { axis: 'y', seg: 16, crease: .5 }); l([[1.24, 0], [1.09, 2.85]], ORG); l([[1.09, 2.85], [.97, 4.75]], GRY); l([[.97, 4.75], [.74, 9.4], [.5, 11.3], [.2, 12.45], [.001, 12.65]], WHT);
  }));
}

/* service boom, drawn closed on the +x side and mirrored by s, swung out by a about the pivot at its foot */
const RING = [[.25, 1.9], [.25, 3], [1.9, 3], [3.3, 1.7], [3.3, -1.7], [1.9, -3], [.25, -3], [.25, -1.9], [1.45, -1.45], [2.05, -.7], [2.05, .7], [1.45, 1.45]];
function boom(b, s, a) {
  b.at(s * PX, PY - D, 0, [0, 0, -s * a], () => {
    const p = (x, Y, z) => [s * (x - PX), Y - PY, z], r = (u, v, w, c, w2 = w) => rod(b, p(...u), p(...v), w, w2, c), c = (P, col, e = .04) => chunk(b, P.map(q => p(...q)), col, e), n = 10, y0 = 9.7, y1 = 43.7, q = (y1 - y0) / n;
    /* lattice mast */
    for (const x of [2.8, 4.5]) S2(z => r([x, y0, z * 1.5], [x, y1, z * 1.5], .42, BLU));
    for (let i = 0; i < n; i++) { const A = y0 + i * q, B = A + q; S2(z => { r(i % 2 ? [2.8, A, z * 1.5] : [4.5, A, z * 1.5], i % 2 ? [4.5, B, z * 1.5] : [2.8, B, z * 1.5], .2, BLU2); r([2.8, B, z * 1.5], [4.5, B, z * 1.5], .2, BLU2); }); r([4.5, A, i % 2 ? 1.5 : -1.5], [4.5, B, i % 2 ? -1.5 : 1.5], .2, BLU2); r([4.5, B, -1.5], [4.5, B, 1.5], .2, BLU2); }
    /* nine half-ring platforms with handrails */
    for (const Y of [43.4, 41.7, 39.4, 37.4, 35.6, 32.9, 30.6, 28.5, 26.2]) {
      b.ext(RING.map(([x, z]) => [z, -s * (x - PX)]), .5, 0, Y - PY - .25, 0, Y > 43 || Y < 27 ? BLU : BLU2, { rz: HP, bevel: 0 });
      S2(z => { const T = [[.35, 2.9], [1.9, 2.9], [3.2, 1.7]]; for (let i = 0; i < 2; i++) r([T[i][0], Y + 1.1, z * T[i][1]], [T[i + 1][0], Y + 1.1, z * T[i + 1][1]], .1, BLU2); for (const [x, w] of T) r([x, Y, z * w], [x, Y + 1.1, z * w], .1, BLU2); });
    }
    /* outer galleries on their skirts, elbow, the two pierced legs */
    for (const Y of s > 0 ? [41.1, 37.3, 35.4] : [39.2, 37.3, 35.4]) S2(z => c([[4.4, Y, 0], [4.4, Y, z * 2.7], [5.6, Y, 0], [5.6, Y, z * 1.8], [4.4, Y - 1.3, 0], [4.4, Y - 1.3, z * 1.9], [5.6, Y - .45, 0], [5.6, Y - .45, z * 1.8]], BLU));
    c([-1, 1].flatMap(z => [[4.3, 25.4, z * 2.3], [5.4, 25.4, z * 2.3], [5.4, 23.5, z * 2.3], [4.3, 22.4, z * 2.3]]), BLU3);
    S2(z => { const A = [4.9, 24.3, z * 2.2], B = [8.3, 10, z * 2.2]; r(A, B, 1.05, BLU, .5); for (const t of [.3, .5, .7]) { const m = A.map((v, i) => v + (B[i] - v) * t), h = p(...m); b.cyl(.27, .06, h[0], h[1], h[2] + z * .26, 'k', { rx: HP, seg: 8 }); } r([2.8, 9.9, z * 1.5], [8.4, 9.7, z * 2.1], .7, BLU3); r([4.5, 15.5, z * 1.5], [7.1, 14.8, z * 2.1], .3, BLU); });
    c([[1.6, 16.6, 1.6], [1.6, 16.6, -1.6], [2.8, 16.6, 1.6], [2.8, 16.6, -1.6], [1.6, 16.3, 1.6], [1.6, 16.3, -1.6], [2.8, 15.6, 1.6], [2.8, 15.6, -1.6]], BLU);
    if (s > 0) { r([5.0, 13.5, 0], [5.0, 34.0, 0], .85, BLU2); r([5.0, 37.4, -.2], [5.0, 41, -.2], 1, BLU2); r([2.6, 26, 2.7], [8.2, 11.4, 2.7], .8, SILV); r([2.6, 44, 0], [4.5, 46.2, 0], .25, BLU2); }
  });
}

/* one of the four trusses that carry the rocket at its waist, with its counterweights; along +z, turned to each diagonal */
function arm(b) {
  const T = [[1.3, 19.9, 2.9], [1.1, 18.4, 2.6]], F = [[1.75, 12.5, 11.6], [1.5, 11.6, 6.2]], n = 5, at = (k, s, t) => [s * (T[k][0] + (F[k][0] - T[k][0]) * t), T[k][1] + (F[k][1] - T[k][1]) * t - D, T[k][2] + (F[k][2] - T[k][2]) * t];
  for (const k of [0, 1]) S2(s => rod(b, at(k, s, 0), at(k, s, 1), .3, .3, BLU2));
  for (let i = 0; i < n; i++) { const t = i / n, u = (i + 1) / n; S2(s => { rod(b, at(0, s, t), at(1, s, u), .17, .17, BLU2); rod(b, at(0, s, u), at(1, s, u), .17, .17, BLU2); }); const s = i % 2 ? 1 : -1; for (const k of [0, 1]) { rod(b, at(k, s, t), at(k, -s, u), .17, .17, BLU2); rod(b, at(k, -1, u), at(k, 1, u), .17, .17, BLU2); } }
  S2(s => { b.cyl(.55, 1.75, s * 1.05, 11.93 - D, 12.5, YEL, { rz: HP, seg: 12 }); rod(b, [s * 1.6, 0, 10.6], [s * 1.7, 12.4 - D, 11.5], .5, .5, BLU); rod(b, [s * 1.6, 0, 9], [s * 1.7, 12.4 - D, 11.4], .3, .3, BLU); }); rod(b, [-.9, 11.93 - D, 12.5], [.9, 11.93 - D, 12.5], .3, .3, BLU3);
  chunk(b, [-1, 1].flatMap(s => [[s * 1.9, 0, 4.9], [s * 1.9, 0, 9.6], [s * 1.9, 3.4, 9.6], [s * 1.9, 4.9, 7.6], [s * 1.6, 4.9, 5.6], [s * 1.6, 3, 4.9]]), BLU3, .12); for (const [x, y, w] of [[-.9, 1.3, 1.4], [.9, 1.0, 1.3]]) bx(b, w, 2, .5, x, y, 9.8, BLU, .05);
}

export function plesetsk(b) {
  /* concrete apron, steel deck, rails to the assembly hall */
  box(b, 56, .3, 56, 0, .15 - .3, 0, CON); for (const x of [-18.6, 18.6]) box(b, .25, .04, 56, x, .01, 0, LINE); for (const z of [-18.6, 18.6]) box(b, 56, .04, .25, 0, .01, z, LINE);
  box(b, 27, .12, 26, 0, .04, 1, DECK); b.cyl(4.4, .1, 0, .1, 0, 'k', { seg: 24 }); b.lathe([[3.75, .1], [3.75, .85], [3.45, .95], [3.3, .85], [3.3, .1]], 0, 0, 0, WHT, { axis: 'y', seg: 24, crease: .4 });
  S2(s => box(b, .18, .26, 24, s * 1.6, .13, 16, 'k')); for (let i = 0; i < 9; i++) box(b, 4.4, .08, .7, 0, .1, 15.5 + i * 1.5, LINE);
  S2(s => { box(b, 5.4, .1, 12.5, s * 8.6, .1, 20.6, 't'); for (const y of [.75, 1.3]) { rod(b, [s * 5.2, y, 5.6], [s * 1.9, y, 5.6], .1, .1, RED); rod(b, [s * 5.2, y, 5.6], [s * 5.2, y, -5.6], .1, .1, RED); } for (const z of [5.6, 0, -5.6]) box(b, .12, 1.3, .12, s * 5.2, .65, z, RED); });
  boom(b, 1, OPEN); boom(b, -1, OPEN);
  for (let k = 0; k < 4; k++) b.at(0, 0, 0, PI / 4 + k * HP, () => arm(b));
  /* yellow pierced gallery at the waist, red rail above */
  for (let k = 0; k < 4; k++) b.at(0, 20.4 - D, 0, k * HP, () => { S2(s => { box(b, 2.35, .8, .22, s * 1.48, 0, 2.6, YEL); for (let i = 0; i < 5; i++) box(b, .24, .3, .24, s * (.65 + i * .42), 0, 2.61, 'k'); box(b, .1, 1.2, .1, s * 2.55, 1, 2.55, RED); }); for (const y of [.95, 1.55]) box(b, 5.1, .09, .09, 0, y, 2.55, RED); });
  /* cable mast behind */
  b.at(-.2, 0, -14.4, 0, () => {
    const H = 21.7, n = 6, w = t => 1.9 - .5 * t; for (const x of [-1, 1]) for (const z of [-1, 1]) rod(b, [x * 1.9, 0, z * 1.9], [x * 1.4, H, z * 1.4], .38, .38, BLU);
    for (let i = 0; i < n; i++) { const t = i / n, u = (i + 1) / n; for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { const s = i % 2 ? 1 : -1; rod(b, [s * w(t), t * H, w(t)], [-s * w(u), u * H, w(u)], .18, .18, BLU2); rod(b, [-w(u), u * H, w(u)], [w(u), u * H, w(u)], .18, .18, BLU2); }); }
    bx(b, 4, .5, 4, 0, H, 0, BLU, .05); bx(b, 1.6, 1.6, 1.4, .9, H + 1, .3, YEL, .06); S2(s => rod(b, [-1.4, H, s * .8], [-1.7, H + 4.6, s * .5], .35, .35, BLU)); for (const y of [1.4, 2.8, 4.2]) bx(b, .9, .8, 1.5, -1.6, H + y, 0, y > 2 && y < 3 ? YEL : BLU3, .05);
  });
  /* floodlight masts at the back, corrugated sheds by the rails */
  S2(s => b.at(s * 25, 0, -24, 0, () => {
    const H = 26; for (const x of [-1, 1]) for (const z of [-1, 1]) rod(b, [x * 1.5, 0, z * 1.5], [x * .8, H, z * .8], .24, .24, WHT); for (let i = 0; i < 6; i++) for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { const w = t => 1.5 - .7 * t, t = i / 6, u = (i + 1) / 6, q = (i + k) % 2 ? 1 : -1; rod(b, [q * w(t), t * H, w(t)], [-q * w(u), u * H, w(u)], .14, .14, WHT); });
    bx(b, 3.6, .3, 2.2, 0, H, 0, WHT, .05); for (const y of [.9, 1.9]) for (let i = 0; i < 4; i++) box(b, .75, .7, .4, -1.45 + i * .97, H + y, .5, [0xfff2cf, 0, 0, 0, .7, .4]); S2(q => rod(b, [q * 1.7, H, .3], [q * 1.7, H + 2.4, .3], .15, .15, WHT));
  }));
  for (const [x, z, w, d] of [[-22, 14, 8, 12], [22.5, 16, 7, 9]]) b.at(x, 0, z, 0, () => { bx(b, w, 3.9, d, 0, 1.95, 0, TIN, .08); for (let i = 0; i < w / .8 - 1; i++) box(b, .22, 3.7, .14, -w / 2 + .8 + i * .8, 1.95, d / 2 + .04, LINE); S2(s => { for (let i = 0; i < d / .8 - 1; i++) box(b, .14, 3.7, .22, s * (w / 2 + .04), 1.95, -d / 2 + .8 + i * .8, LINE); }); chunk(b, [-1, 1].flatMap(s => [[-w / 2 - .4, 3.9, s * (d / 2 + .4)], [w / 2 + .4, 3.9, s * (d / 2 + .4)], [w / 2 + .4, 4.2, s * (d / 2 + .4)], [-w / 2 - .4, 4.9, s * (d / 2 + .4)]]), 't', .05); box(b, 2.4, 2.8, .1, .8, 1.4, d / 2 + .1, 'd'); });
  /* switch cabinets on the deck */
  for (const [x, z, w, h] of [[-5.4, 9.8, 1.5, 2.6], [6.4, 10.2, 2.2, 1.9], [9.8, 9.2, 1.4, 2.6], [-10.5, 10, 2.6, 1.6]]) bx(b, w, h, 1.1, x, h / 2, z, [0x8b9195, 0, 0, .3, 0, .6], .06);
}
