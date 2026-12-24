/* Field works in metres, from photographs and HESCO's own drawings: gabion walls, sangars, precast bunker, guard tower, wire, hedgehogs. */
import * as THREE from 'three';
import { HP, PI, TAU } from '../util.js';
import { flat, S2, bx, rod } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';

const GEO = [flat(0xbfac86, .95, 0), flat(0xb5a27c, .95, 0)], MESH = flat(0x7f817a, .55, .5), SOILT = flat(0x94805c, 1, 0), BAGS = [flat(0xb7a67f, .97, 0), flat(0xa89870, .97, 0), flat(0xc2b28d, .97, 0)], GAL = [0x9aa0a1, 0, 0, .55, 0, .45], GALD = [0x6f7577, 0, 0, .55, 0, .5], PLYW = flat(0xb99c6b, .85, 0), PLK = flat(0x7a6242, .95, 0), CONK = flat(0xa7a294, .95, 0), DARK = flat(0x14150f, 1, 0), GLS = [0x1f5a41, 0, 0, .5, 0, .12];
const rnd = i => { const s = Math.sin(i * 127.1 + 311.7) * 43758.5; return s - Math.floor(s); };
const raw = (b, q, col) => { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(q, 3)); g.computeVertexNormals(); b._add(g, col, 0, 0, 0, 1, 1, 1); };
const quad = (o, p, q, r, s) => o.push(...p, ...q, ...r, ...p, ...r, ...s);
/* one bulged, wire-meshed face of a gabion cell, looking along +z */
function face(b, w, h, z, i, pitch = .125, n = 6) {
  const P = (u, v, e = 0) => [u * w / 2, v * h, z - .1 * w * u ** 4 + .03 * w * (1 - u * u) + e], c = [], m = [], t = .008, U = k => Math.sin((k / n * 2 - 1) * HP * .92) / Math.sin(HP * .92); for (let k = 0; k < n; k++) quad(c, P(U(k), 0), P(U(k + 1), 0), P(U(k + 1), 1), P(U(k), 1));
  const nv = Math.round(w / pitch), nh = Math.round(h / pitch); for (let k = 1; k < nv; k++) { const u = -1 + 2 * k / nv, d = t * 2 / w; quad(m, P(u - d, 0, .014), P(u + d, 0, .014), P(u + d, 1, .014), P(u - d, 1, .014)); } for (let j = 1; j <= nh; j++) { const v = Math.min(j / nh, 1 - t / h), d = t / h; for (let k = 0; k < n; k++) quad(m, P(U(k), v - d, .014), P(U(k + 1), v - d, .014), P(U(k + 1), v + d, .014), P(U(k), v + d, .014)); }
  raw(b, c, GEO[i % 2]); raw(b, m, MESH);
}
/* heaped fill */
function heap(b, w, d, y, i, k = .07) { const n = 4, H = (a, c) => { const e = a === 0 || c === 0 || a === n || c === n; return [(a / n - .5) * w, y + (e ? -.03 : k * (.5 + rnd(i * 31 + a * 7 + c))), (c / n - .5) * d]; }, q = []; for (let a = 0; a < n; a++) for (let c = 0; c < n; c++) quad(q, H(a, c), H(a, c + 1), H(a + 1, c + 1), H(a + 1, c)); raw(b, q, SOILT); }
/* sides: which faces show, f b l r */
export function cell(b, w, h, d, i, sides = 'fblr', top = 1, pitch, n) {
  b.box(w - .06, h - .05, d - .12, 0, (h - .05) / 2, 0, GEO[i % 2], { bevel: 0 }); const F = { f: [0, w, d], b: [PI, w, d], l: [-HP, d, w], r: [HP, d, w] }; for (const s of sides) { const [a, W, D] = F[s]; b.at(0, 0, 0, a, () => face(b, W, h, D / 2, i, pitch, n)); } if (top) heap(b, w - .04, d - .04, h, i);
  S2(s => S2(t => { if (sides.includes(t > 0 ? 'f' : 'b')) b.cyl(.022, h, s * w / 2, h / 2, t * (d / 2 - .06), MESH, { seg: 4 }); }));
}
/* square ring of cells, side 2R, minus the ones in `gap` */
function ring(b, R, h, d, n, gap = [], top = 1) { const w = 2 * R / n; for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (let i = 0; i < n - 1; i++) { if (gap.includes(k * n + i)) continue; const x = -R + w * (i + .5), a = gap.includes(k * n + i + 1) || (i === n - 2 && gap.includes(((k + 1) % 4) * n)), c = gap.includes(k * n + i - 1); b.at(x, 0, R - d / 2, 0, () => cell(b, w, h, d, k + i, 'f' + (i === 0 || c ? 'l' : '') + (a ? 'r' : ''), top, .2, 4)); } }); }
/* filled bag, 50 x 28 x 14 cm, slumped at the ends */
export function sack(b, x, y, z, a = 0, i = 0, lean = 0) { const S = (w, h, y0) => [[-w, y0], [-w * .8, y0 + h * .8], [0, y0 + h], [w * .8, y0 + h * .8], [w, y0], [0, y0 - h * .55]], e = rnd(i) * .02; b.at(x, y, z, a, () => b.loft(lean ? [{ at: -.25, pts: S(.11, .05, .04) }, { at: 0, pts: S(.15, .115 + e, .05) }, { at: .25, pts: S(.11, .05, .04) }] : [{ at: -.255, pts: S(.09, .035, .03) }, { at: -.17, pts: S(.145, .1 + e, .05) }, { at: .17, pts: S(.14, .105 - e, .05) }, { at: .255, pts: S(.085, .035, .03) }], 0, 0, 0, BAGS[i % 3], { axis: 'x', crease: .9, open: lean })); }
const course = (b, L, y, z, k, o = 0) => { const n = Math.round(L / .5); for (let i = 0; i < n - (o ? 1 : 0); i++) sack(b, (i + .5 + o) * L / n - L / 2, y, z + (rnd(k * 9 + i) - .5) * .03, (rnd(k * 5 + i) - .5) * .12, k * 3 + i, 1); };

/* the HESCO kit roof both sangars share: posts, twin beams, twelve joists, ply, ballast, tilted armoured glass; y is the floor */
function sangarTop(b, y) {
  const H = 1.37, R = 2.75; b.at(0, y, 0, 0, () => {
    ring(b, R, H, 1.06, 5, [1]); b.box(3.3, .03, 3.3, 0, .02, 0, PLYW, { bevel: 0 });
    S2(s => S2(t => { bx(b, .16, 2.72, .16, s * 1.62, 1.36, t * 1.72, GAL, .02); b.box(.26, .03, .26, s * 1.62, 2.7, t * 1.72, GALD, { bevel: 0 }); })); S2(s => { S2(t => b.box(4.5, .19, .05, 0, 2.815, s * 1.72 + t * .055, GALD, { bevel: 0 })); });
    for (let i = 0; i < 12; i++) { const x = -2.12 + i * 4.24 / 11; b.box(.09, .018, 4.62, x, 2.92, 0, GAL, { bevel: 0 }); b.box(.02, .13, 4.62, x, 2.99, 0, GAL, { bevel: 0 }); }
    b.box(4.75, .035, 4.75, 0, 3.09, 0, PLYW, { bevel: 0 }); b.at(0, 3.105, 0, 0, () => ring(b, 2.02, .61, .66, 6, [], 0)); b.at(0, 3.105, 0, 0, () => heap(b, 3.98, 3.98, .6, 3, .05)); b.box(2.3, .03, 2.3, 0, 3.81, 0, 't', { bevel: 0 });
    for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { b.at(0, 1.95, 1.66, [.12, 0, 0], () => { b.box(2.86, .78, .05, 0, 0, 0, GLS, { bevel: 0 }); for (const x of [-1.44, 0, 1.44]) b.box(.06, .84, .08, x, 0, 0, GALD, { bevel: 0 }); S2(s => b.box(2.94, .06, .08, 0, s * .41, 0, GALD, { bevel: 0 })); }); });
    b.box(.95, 1.25, .05, 1.65 - R, .64, 1.72, PLYW, { bevel: 0 });
  });
}
export function groundSangar(b) { sangarTop(b, 0); }
/* same kit on a Cuplok scaffold, deck at 3.70 m */
export function highSangar(b) {
  const D = 3.7, R = 2.68, T = (p, q, r = .036, c = GAL) => bar(b, p, q, r * 2, c, 4), g = [-1, -.5, 0, .5, 1].map(v => v * R); for (const x of g) for (const z of g) { const e = Math.abs(x) === R || Math.abs(z) === R, X = e && Math.abs(x) === R ? x * 1.045 : x, Z = e && Math.abs(z) === R ? z * 1.045 : z, h = e ? D + 1.55 : D - .2; T([X, .06, Z], [X, h, Z], .034); if (e) for (const y of [2.0, 4.55]) b.box(.11, .08, .11, X, y, Z, GALD, { bevel: 0, ry: .78 }); }
  const Q = R * 1.045; for (const v of g) { b.box(5.6, .045, .24, 0, .022, v, PLK, { bevel: 0 }); b.box(.24, .045, 5.6, v, .05, 0, PLK, { bevel: 0 }); for (const y of [.35, 2.0]) { T([-Q, y, v], [Q, y, v], .03); T([v, y + .07, -Q], [v, y + .07, Q], .03); } } for (const y of [4.1, 4.55, 5.0]) S2(s => { T([-Q, y, s * Q], [Q, y, s * Q], .03); T([s * Q, y, -Q], [s * Q, y, Q], .03); });
  for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { T([-Q, .4, Q], [-R / 2, 1.95, Q], .028); T([-R / 2, 2.05, Q], [-Q, 3.5, Q], .028); T([Q, .4, Q], [R / 2, 1.95, Q], .028); T([R / 2, 2.05, Q], [Q, 3.5, Q], .028); T([0, 2.05, Q], [R / 2, 3.5, Q], .028); });
  b.box(5.62, .16, 5.62, 0, D - .1, 0, GAL, { bevel: 0 }); for (let i = 0; i < 9; i++) b.box(.07, .16, 5.5, -2.4 + i * .6, D - .26, 0, GALD, { bevel: 0 }); S2(s => S2(t => bx(b, .16, D - .2, .16, s * 1.62, D / 2 - .1, t * 1.72, GAL, .02)));
  b.at(-.55, 0, 0, 0, () => { S2(s => { b.at(0, 1.8, s * .42, [0, 0, .98], () => b.box(4.25, .2, .05, 0, 0, 0, GAL, { bevel: 0 })); T([-1.2, .95, s * .46], [1.05, 4.3, s * .46], .024); }); for (let i = 0; i < 12; i++) b.box(.24, .04, .8, -1.16 + i * .2, .16 + i * .3, 0, GAL, { bevel: 0 }); }); sangarTop(b, D);
}
/* precast box shelter behind a gabion wall, loopholes on three sides, the roof heaped with sandbags that have weathered into one crust */
export function bunkerUS(b) {
  const H = 1.37, d = 1.0, R = 2.72; ring(b, R, H, d, 5, [2, 5 + 2, 15 + 2, 10 + 1, 10 + 2]); b.box(3.7, 1.9, 3.7, 0, .95, 0, CONK, { bevel: 0 });
  for (const k of [0, 1, 3]) b.at(0, 0, 0, k * HP, () => { bx(b, 1.06, .92, .5, 0, .46, 1.98, CONK, .03); b.box(1.06, .62, .4, 0, 1.2, 1.84, DARK, { bevel: 0 }); bx(b, 1.3, .24, .62, 0, 1.6, 2.02, CONK, .03); S2(s => bx(b, .14, .6, .5, s * .55, 1.2, 1.98, CONK, .02)); course(b, 1.05, .92, 2.12, k); });
  b.at(0, 0, 0, PI, () => { b.box(1.0, 1.62, .06, .55, .81, 1.86, DARK, { bevel: 0 }); bx(b, 1.5, .22, .9, .55, 1.74, 2.2, CONK, .03); S2(s => bx(b, .2, 1.64, .85, .55 + s * .65, .82, 2.18, CONK, .02)); });
  /* roof: a slumped skirt of bags, then courses stepping in */
  let n = 0; for (const [q, y, o] of [[2.28, 1.72, 0], [2.02, 1.86, .5], [1.92, 2.0, 0], [1.55, 2.14, .5]]) for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { const m = Math.round(q * 2 / .52); for (let i = 0; i < m; i++) sack(b, (i + .5) * q * 2 / m - q + (o ? .02 : -.02), y, q + (rnd(n) - .5) * .06, (rnd(n + 3) - .5) * .2, n++, 1); });
  b.box(4.2, .3, 4.2, 0, 1.92, 0, SOILT, { bevel: .08 }); b.at(0, 0, 0, 0, () => heap(b, 3.2, 3.2, 2.2, 5, .1)); b.box(2.0, .03, 2.0, 0, 2.39, 0, 't', { bevel: 0 });
}
/* steel guard tower: tan cabin on a braced galvanised frame, stair with one landing */
export function guardTower(b) {
  const D = 6, TN = flat(0xc9ae8b, .7, .1), RST = flat(0x5e3a2a, .8, .3), ST = GAL, x0 = .02, x1 = 3.24, z0 = -2.28, z1 = 1.06, col = (x, z, h) => { S2(s => b.box(.24, h, .035, x, h / 2, z + s * .1, ST, { bevel: 0 })); b.box(.03, h, .2, x, h / 2, z, ST, { bevel: 0 }); bx(b, .5, .14, .5, x, .07, z, CONK, .02); };
  for (const x of [x0 + .12, x1 - .12]) for (const z of [z0 + .12, z1 - .12]) col(x, z, D - .3); const X = [x0 + .12, x1 - .12], Z = [z0 + .12, z1 - .12], br = (p, q, w = .1) => bar(b, p, q, w, GALD, 4);
  for (const [a, c] of [[.35, 2.9], [3.0, D - .4]]) { for (const z of Z) { br([X[0], a, z], [X[1], c, z]); br([X[1], a, z], [X[0], c, z]); br([X[0], c, z], [X[1], c, z], .13); } for (const x of X) { br([x, a, Z[0]], [x, c, Z[1]]); br([x, a, Z[1]], [x, c, Z[0]]); br([x, c, Z[0]], [x, c, Z[1]], .13); } }
  const cx = (x0 + x1) / 2, cz = (z0 + z1) / 2; for (const z of [z0, z1]) b.box(x1 - x0, .34, .06, cx, D - .17, z, ST, { bevel: 0 }); for (const x of [x0, x1]) b.box(.06, .34, z1 - z0, x, D - .17, cz, ST, { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.08, .2, z1 - z0 - .1, x0 + .35 + i * .5, D - .16, cz, TN, { bevel: 0 }); b.box(x1 - x0, .05, z1 - z0, cx, D, cz, GALD, { bevel: 0 });
  /* cabin 2.4 m square: door and window in front, windows on the other sides, parapet, roof ladder */
  b.at(1.95, D + .02, -1.05, 0, () => { bx(b, 2.4, 2.3, 2.4, 0, 1.15, 0, TN, .02); bx(b, 2.52, .3, 2.52, 0, 2.3, 0, TN, .02); b.box(2.0, .03, 2.0, 0, 2.46, 0, 't', { bevel: 0 }); const win = (x, w, z = 1.2) => { b.box(w + .12, 1.12, .04, x, 1.42, z + .015, GALD, { bevel: 0 }); b.box(w, 1.0, .05, x, 1.42, z + .02, 'g', { bevel: 0 }); };
    win(.52, 1.0); b.box(.92, 2.0, .05, -.62, 1.02, 1.2, DARK, { bevel: 0 }); b.at(-1.1, 1.02, 1.6, -HP + .3, () => bx(b, .85, 1.98, .05, 0, 0, 0, TN, .01)); for (const k of [1, 2, 3]) b.at(0, 0, 0, k * HP, () => { win(-.56, .9); win(.56, .9); b.box(2.1, .4, .03, 0, .52, 1.21, k === 1 ? 't' : TN, { bevel: 0 }); });
    S2(s => bar(b, [.62 + s * .2, .1, 1.5], [.62 + s * .2, 2.75, 1.28], .05, RST, 4)); for (let i = 0; i < 8; i++) b.box(.4, .04, .04, .62, .35 + i * .31, 1.48 - i * .026, RST, { bevel: 0 }); b.cyl(.045, 2.0, -1.05, 3.3, .2, GALD, { seg: 6 }); b.cyl(.02, 1.3, .7, 3.0, -.9, GALD, { seg: 5 }); b.box(.16, .16, .16, -1.05, 4.32, .2, [0xff4a2a, 0, 0, 0, .6, .5], { bevel: 0 }); });
  const rail = P => { for (let i = 1; i < P.length; i++) { const p = P[i - 1], q = P[i]; for (const h of [.55, 1.08]) bar(b, [p[0], p[1] + h, p[2]], [q[0], q[1] + h, q[2]], .05, ST, 5); } for (const p of P) bar(b, p, [p[0], p[1] + 1.1, p[2]], .055, ST, 5); };
  rail([[x0, D, z0], [x0, D, .1]]); rail([[x0, D, z1], [x1 / 2, D, z1], [x1, D, z1], [x1, D, .2]]);
  const flight = (xa, ya, xb, yb, z) => { const n = 13, a = Math.atan2(yb - ya, xb - xa), L = Math.hypot(xb - xa, yb - ya); S2(s => { b.at((xa + xb) / 2, (ya + yb) / 2 - .05, z + s * .43, [0, 0, a], () => b.box(L, .24, .05, 0, 0, 0, ST, { bevel: 0 })); rail([[xa, ya, z + s * .45], [(xa + xb) / 2, (ya + yb) / 2, z + s * .45], [xb, yb, z + s * .45]]); }); for (let i = 0; i < n; i++) b.box(.25, .035, .82, xa + (xb - xa) * (i + .5) / n, ya + (yb - ya) * (i + .7) / n, z, GALD, { bevel: 0 }); };
  flight(-2.25, 3, x0, D, .58); flight(.05, .05, -2.25, 3, 1.6); const lx = -2.75; b.box(1.0, .3, 2.05, lx, 2.86, 1.08, ST, { bevel: 0 }); b.box(1.0, .04, 2.05, lx, 3.02, 1.08, GALD, { bevel: 0 }); rail([[-2.28, 3, .06], [-3.24, 3, .06], [-3.24, 3, 2.1], [-2.28, 3, 2.1]]); for (const z of [.16, 2.0]) { bar(b, [-3.15, 0, z], [-3.15, 2.8, z], .13, ST, 4); bar(b, [-2.35, 0, z], [-2.35, 2.8, z], .13, ST, 4); br([-3.15, .3, z], [-2.35, 2.6, z], .07); }
}
/* triple standard concertina: two coils on the ground, one on top, long pickets either side */
export function concertina(b, o = {}) {
  const W = flat(0xb9bec0, .35, .75), PK = o.picket || flat(0x3a4030, .7, .3), r = .44, L = 3.8, acc = [], coil = (y, z, ph) => { for (const s of [-1, 1]) { const n = 11, m = n * 8, p = []; for (let i = 0; i <= m; i++) { const a = i / 8 * TAU * s + ph, e = 1 + .05 * Math.sin(i * 1.7); p.push([-L / 2 + L * i / m, y + Math.sin(a) * r * e, z + Math.cos(a) * r * e]); } for (let i = 0; i < m; i++) wire2(acc, p[i], p[i + 1], .013); } };
  coil(.46, -.45, 0); coil(.46, .45, 1); coil(1.2, 0, 2); raw(b, acc, W); for (const x of [-1.5, 0, 1.5]) for (const z of [-.45, .45]) { const X = x + (z > 0 ? .35 : -.35) * (Math.abs(x) > 1 ? 0 : 1); b.box(.07, 1.55, .014, X, .77, z - .02, PK, { bevel: 0 }); S2(s => b.box(.012, 1.55, .04, X + s * .032, .77, z, PK, { bevel: 0 })); } for (const z of [-.45, .45]) rod(b, [-L / 2, .92, z], [L / 2, .92, z], .014, .014, W);
}
const wire2 = (o, p, q, t) => { const u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]], l = Math.hypot(...u), k = u.map(v => v / l), a = Math.abs(k[1]) > .8 ? [1, 0, 0] : [0, 1, 0], x = [k[1] * a[2] - k[2] * a[1], k[2] * a[0] - k[0] * a[2], k[0] * a[1] - k[1] * a[0]], y = [k[1] * x[2] - k[2] * x[1], k[2] * x[0] - k[0] * x[2], k[0] * x[1] - k[1] * x[0]], v = i => { const g = i * TAU / 3; return x.map((e, j) => (e * Math.cos(g) + y[j] * Math.sin(g)) * t); }; for (let i = 0; i < 3; i++) { const e = v(i), f = v(i + 1), A = p.map((m, j) => m + e[j]), B = p.map((m, j) => m + f[j]), C = q.map((m, j) => m + f[j]), D = q.map((m, j) => m + e[j]); quad(o, A, D, C, B); } };
/* Czech hedgehog: three 2.1 m beams at right angles, 1.4 m high, riveted gussets at the crossing */
export function hedgehog(b, tip, col = flat(0x6b4a36, .85, .3)) {
  const L = 2.1, w = .15, el = Math.asin(1 / Math.sqrt(3)), H = L / 2 * Math.sin(el) + w * .5; for (let k = 0; k < 3; k++) b.at(0, H, 0, k * TAU / 3, () => b.at(0, 0, 0, [-el, 0, 0], () => { const o = .075; S2(s => b.box(w, .02, L, o, s * (w / 2 - .01), 0, col, { bevel: 0 })); b.box(.02, w - .03, L, o, 0, 0, col, { bevel: 0 }); b.box(.34, .34, .022, o * .4, .0, .02, flat(0x5a3d2d, .85, .3), { ry: HP, bevel: 0 }); for (const [x, y] of [[-.1, -.1], [.1, -.1], [-.1, .1], [.1, .1]]) b.cyl(.022, .05, o * .4, y, .02 + x, 'd', { rz: HP, seg: 6 }); if (tip) S2(s => { S2(t => b.box(w + .008, .028, .34, o, t * (w / 2 - .01), s * (L / 2 - .168), tip, { bevel: 0 })); b.box(.03, w - .02, .34, o, 0, s * (L / 2 - .168), tip, { bevel: 0 }); }); }));
}
export { course };
