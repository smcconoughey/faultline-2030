/* Ashfall Front: a desert stronghold put together from whatever was there. Mud brick with whitewashed windows, patched tin, cloth awnings, cut-up containers, car wrecks for walls. */
import {
  G, P, GL, lamp, RED, CRATE, WOOD, OLV, OD,
  rod, bar, rb, corr as ribbed, dish, whip, tyre, bagWall, bagRing, crates, pallet, drum, tires, flag, ladder, genset, scrap, crewRider,
} from '../models_bld.js';
import { FLAT, rect, mast } from './parts.js';
import { S as K, surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';

const MUD = 0xc79e68, MUD2 = 0xad7648, LIM = 0xeae1ca, RST = 0x9e5232, RST2 = 0x6f402c, TN = 0x918e84, YLW = 0xd99e2b, TEAL = 0x4b918d, OCH = 0xd2a340, PLUM = 0x84485a, SOIL = 0x9a7b51, SOIL2 = 0x6d563b, BERM = 0x8f7047, STEEL = 0x5b5f61, LOG = 0x75583c, PV = [0x142a4e, 0, 0, .75, 0, .16];
const CARS = [0x9a4a36, 0x4d7f8c, 0xc9a84e, 0xb9b4a6, 0x6d7a52, 0x7c5a6e, 0x3f5f7a], CL = { surf: 'fabric' };
surf([MUD, MUD2, SOIL, BERM], 'adobe'); surf([RST, TN], 'corrugated'); surf(SOIL2, 'plaster'); surf(LOG, 'wood'); surf([TEAL, OCH, PLUM], 'fabric');

/* ---------- ground, mud brick ---------- */
/* worn patch of ground with a ragged edge instead of a slab */
function pad(b, S, seed = 1, col = SOIL) {
  const n = 22, p = []; for (let i = 0; i < n; i++) { const a = i / n * TAU, c = Math.abs(Math.cos(a)), s = Math.abs(Math.sin(a)), r = S * .49 / (c ** 6 + s ** 6) ** (1 / 6), k = .93 + .07 * Math.sin(i * 2.3 + seed * 1.7) * Math.cos(i * 1.1 + seed); p.push([Math.cos(a) * r * k, Math.sin(a) * r * k]); }
  b.extUp(p, 2.2, 0, -2.1, 0, col, { bevel: 0, rough: 1 });
}
function patch(b, x, z, rx, rz, col, y = .02, seed = 1) { const p = []; for (let i = 0; i < 14; i++) { const a = i / 14 * TAU, k = .86 + .14 * Math.sin(i * 2.7 + seed); p.push([Math.cos(a) * rx * k, Math.sin(a) * rz * k]); } b.extUp(p, y, x, G, z, col, { bevel: 0, rough: 1 }); }
/* mud-brick block: leaning walls, soft corners, parapet round a sunk roof. Returns a placer for wall k (0 front, 1 right, 2 back, 3 left) */
function mud(b, w, d, h, col, o = {}) {
  const r = o.r ?? .26, bt = o.bt ?? .24, p = o.par ?? .4, w1 = w - bt, d1 = d - bt, q = (i, a, R = r) => ({ at: a, pts: K.rr(w1 - i, d1 - i, R, 0, 0, 2) });
  b.loft([{ at: 0, pts: K.rr(w, d, r, 0, 0, 2) }, q(0, h), q(.03, h + p * .75), q(.14, h + p), q(.36, h + p), q(.46, h + p * .7, r * .6), q(.46, h + .03, r * .6)], 0, 0, 0, col, { axis: 'y', rough: 1, crease: .8 });
  if (o.horn !== 0) for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.lathe([[.2, 0], [.17, .16], [.08, .34], [.001, .4]], sx * (w1 / 2 - .22), h + p - .05, sz * (d1 / 2 - .22), o.cap ?? col, { axis: 'y', seg: 6, rough: 1 });
  const f = { h, at(k, x, y, fn) { const a = k * HP, D = (k % 2 ? w : d) / 2 - bt / 2 * Math.min(1, y / h); b.at(Math.sin(a) * D + Math.cos(a) * x, y, Math.cos(a) * D - Math.sin(a) * x, a, fn); } };
  /* roof beams through the front wall */
  for (let i = 0, n = o.beams || 0; i < n; i++) f.at(o.bk ?? 0, (i - (n - 1) / 2) * (w1 - .8) / Math.max(1, n - 1), h - .14, () => b.cyl(.075, .5, 0, 0, .12, LOG, { rx: HP, seg: 6 }));
  /* whitewashed bands */
  for (const y of o.bands || []) { const k = bt * y / h; b.loft([y, y + .13].map(a => ({ at: a, pts: K.rr(w - k + .07, d - k + .07, r, 0, 0, 2) })), 0, 0, 0, LIM, { axis: 'y', crease: .8, rough: 1 }); }
  return f;
}
/* arched window in a whitewashed surround; lit gives the colour of the fanlight */
function win(b, x, y, lit = 0, s = 1, sh = TEAL) { b.at(x, y, 0, 0, () => { b.box(.6 * s, .62 * s, .08, 0, 0, 0, LIM, FLAT); b.cyl(.3 * s, .08, 0, .31 * s, 0, LIM, { rx: HP, seg: 10 }); b.box(.38 * s, .5 * s, .06, 0, -.01, .03, lit === 1 ? [0xf0c878, 0, 0, 0, .3, .4] : 'k', FLAT); b.cyl(.19 * s, .06, 0, .3 * s, .03, lit ? lamp([0xffd070, 0xffb45a, 0x5ad0b8, 0xff7a5a][lit % 4]) : GL, { rx: HP, seg: 8 }); if (sh) for (const q of [-1, 1]) b.box(.2 * s, .5 * s, .035, q * .37 * s, -.01, .09, sh, { ry: q * .45, bevel: 0 }); }); }
function door(b, x, w = .9, h = 1.6, col = TEAL) { b.at(x, 0, 0, 0, () => { b.box(w + .3, h, .1, 0, h / 2, 0, LIM, FLAT); b.cyl(w / 2 + .15, .1, 0, h, 0, LIM, { rx: HP, seg: 12 }); b.box(w, h, .08, 0, h / 2, .03, 'k', FLAT); b.cyl(w / 2, .08, 0, h, .03, LOG, { rx: HP, seg: 12 }); for (const s of [-1, 1]) { b.box(w / 2 - .04, h - .06, .06, s * w / 4, h / 2, .06, col, FLAT); b.box(w / 2 - .18, .06, .03, s * w / 4, h * .3, .1, LIM, FLAT); b.box(w / 2 - .18, .06, .03, s * w / 4, h * .72, .1, LIM, FLAT); } }); }
/* garden wall through a list of points, round stumps where it turns */
function wall(b, pts, h = 1.7, t = .42, col = MUD) {
  for (let i = 0; i < pts.length; i++) { const p = pts[i], H = h + .1 * Math.sin(i * 2.6); b.lathe([[t * .72, 0], [t * .6, H], [t * .42, H + .2], [.001, H + .27]], p[0], G, p[1], col, { axis: 'y', seg: 8, rough: 1, crease: 1 }); if (!i) continue; const q = pts[i - 1], L = Math.hypot(p[0] - q[0], p[1] - q[1]), h1 = h - .12 + .12 * Math.sin(i * 1.9);
    b.at((p[0] + q[0]) / 2, G, (p[1] + q[1]) / 2, -Math.atan2(p[1] - q[1], p[0] - q[0]), () => { b.ext([[-t / 2, 0], [t / 2, 0], [t * .4, h1 - .14], [t * .2, h1], [-t * .2, h1], [-t * .4, h1 - .14]], L, 0, 0, 0, col, { bevel: 0, rough: 1, crease: .9 }); }); }
}

/* ---------- cloth, lights ---------- */
/* cloth between four corners, a-b along the front, d-c along the back; several colours give stripes. po: which corners stand on poles */
function sail(b, A, B, C, D, cols, sag = .3, po = '') {
  const N = cols.length, nz = 5, nx = N > 2 ? 1 : N > 1 ? 3 : 6, W = v => 1 - (2 * v - 1) ** 2, at = (u, v, dn) => { const k = i => (A[i] * (1 - u) + B[i] * u) * (1 - v) + (D[i] * (1 - u) + C[i] * u) * v; return [k(0), k(1) - sag * (W(u) + W(v)) / 2 + .025 * Math.sin(u * 11 + v * 7) + dn * .035, k(2)]; };
  const top = [], bot = []; for (let j = 0; j <= nx; j++) { top.push([j, 0]); bot.unshift([j, -1]); } const st = []; for (let k = 0; k <= nz; k++) st.push({ at: k, pts: top.concat(bot) });
  cols.forEach((c, i) => b.loft(st, 0, 0, 0, c, { rough: 1, crease: 1.3, ...CL, warp: (x, y, z) => at((i + x / nx) / N, z / nz, y) }));
  const mx = (A[0] + B[0] + C[0] + D[0]) / 4, mz = (A[2] + B[2] + C[2] + D[2]) / 4; for (const k of po) { const q = [A, B, C, D][+k], ox = Math.sign(q[0] - mx) * .12, oz = Math.sign(q[2] - mz) * .12; rod(b, [q[0] + ox, 0, q[2] + oz], [q[0], q[1] + .12, q[2]], .05, LOG, 5); }
}
/* wall-hung cloth, top edge at y = 0 */
function banner(b, w, h, col = 't', band = 1) {
  const s = (i, z = 0, W = w) => ({ at: -h * i / 5, pts: rect(W * (1 - .015 * i), .05).map(q => [q[0], q[1] + z + .035 * Math.sin(i * 1.7)]) }); const st = [5, 4, 3, 2, 1, 0].map(i => s(i)); b.loft(st, 0, 0, .1, col, { axis: 'y', rough: 1, crease: 1.2, ...CL }); b.cyl(.045, w + .3, 0, .02, .1, LOG, { rz: HP, seg: 5 });
  if (band) { b.box(w * .97, .16, .07, 0, -h * .84, .12, LIM, FLAT); b.box(w * .97, .08, .07, 0, -h * .92, .12, LIM, FLAT); }
}
function bulbs(b, a, c, sag = .4) {
  const L = Math.hypot(c[0] - a[0], c[2] - a[2]), n = Math.max(4, Math.round(L / .55)), at = t => [a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t - Math.sin(t * PI) * sag, a[2] + (c[2] - a[2]) * t]; for (let i = 0; i < 5; i++) rod(b, at(i / 5), at((i + 1) / 5), .012, 'k', 3);
  for (let i = 1; i < n; i++) { const p = at(i / n); b.box(.1, .13, .1, p[0], p[1] - .08, p[2], lamp([0xffd890, 0xffd890, 0xff7a4a, 0xffd890, 0x7ad8b0][i % 5]), FLAT); }
}

/* ---------- scrapyard pieces ---------- */
const corr = (b, w, d, x, y, z, col, o) => ribbed(b, w, d, x, y, z, col, { p: .42, a: .06, surf: 'steel', ...o });
/* saloon car, front +z; o.up 0 leaves off the wheels, o.k squashes it */
function car(b, col, o = {}) {
  const k = o.k ?? 1, s = (z, w, a, c) => ({ at: z, pts: [[-w * .45, a * k], [w * .45, a * k], [w * .5, (a + c) / 2 * k], [w * .45, c * k], [-w * .45, c * k], [-w * .5, (a + c) / 2 * k]] });
  b.loft([s(-1.75, 1.3, .36, .78), s(-1.5, 1.46, .24, .86), s(1.2, 1.46, .24, .84), s(1.72, 1.3, .34, .68)], 0, 0, 0, col, { crease: .5, rough: .6, metal: .3 }); const r = (w, d, z) => rect(w, d).map(q => [q[0], q[1] + z]);
  b.loft([{ at: .84 * k, pts: r(1.3, 1.95, -.3) }, { at: 1.24 * k, pts: r(1.08, 1.2, -.36) }], 0, 0, 0, 'k', { axis: 'y', crease: .3 }); b.box(1.12, .07, 1.26, 0, 1.27 * k, -.36, col, { rough: .6, metal: .3, bevel: .02 }); for (const x of [-1, 1]) for (const [z, z1] of [[.66, .22], [-1.26, -.94]]) bar(b, [x * .63, .84 * k, z], [x * .53, 1.25 * k, z1], .07, .07, col);
  /* seams, bumpers, a door off another car */
  for (const z of [-1, 1]) b.box(1.36, .13 * k, .12, 0, .42 * k, z * 1.74, 'd', FLAT); for (const x of [-1, 1]) { b.box(.05, .36 * k, .84, x * .705, .58 * k, .06, x > 0 ? o.c2 ?? RST2 : col, { bevel: 0, rough: .8 }); for (const z of [.5, -.38, -1.1]) b.box(.04, .44 * k, .03, x * .72, .56 * k, z, 'k', FLAT); } b.box(1.02, .03, .84, .04, .79 * k, 1.26, o.c2 ?? RST2, { rx: .2 * k, bevel: 0, rough: .9 });
  b.box(1.0, .16, .05, 0, .58 * k, 1.7, 'k', FLAT); for (const x of [-1, 1]) { b.box(.2, .13, .05, x * .5, .6 * k, 1.68, LIM, FLAT); for (const z of [-1.1, 1.05]) if (o.up !== 0) { b.cyl(.29, .22, x * .68, .29, z, 'k', { rz: HP, seg: 10 }); b.cyl(.15, .24, x * .68, .29, z, STEEL, { rz: HP, seg: 6 }); } else b.cyl(.27, .06, x * .71, .36 * k, z, 'k', { rz: HP, seg: 8 }); }
}
/* gun truck, front +z */
function technical(b, col, gun = 1) {
  for (const x of [-1, 1]) for (const z of [-1.2, 1.25]) tyre(b, x * .62, .34, z, .34, .26); b.box(1.1, .2, 3.8, 0, .5, 0, 'd'); const s = (z, a, c, w = 1.42) => ({ at: z, pts: [[-w / 2, a], [w / 2, a], [w * .47, c], [-w * .47, c]] });
  b.loft([s(.2, .5, 1.0), s(1.0, .5, 1.0), s(1.9, .5, .88, 1.34)], 0, 0, 0, col, { crease: .4, rough: .6, metal: .3 }); const r = (w, d, z) => rect(w, d).map(q => [q[0], q[1] + z]); b.loft([{ at: .98, pts: r(1.34, 1.35, .3) }, { at: 1.46, pts: r(1.12, .86, .2) }], 0, 0, 0, 'k', { axis: 'y', crease: .3 }); b.box(1.16, .07, .92, 0, 1.49, .2, 't', { bevel: .02 }); for (const x of [-1, 1]) for (const [z, z1] of [[.94, .6], [-.34, -.2]]) bar(b, [x * .64, .98, z], [x * .55, 1.47, z1], .08, .08, col);
  b.box(1.4, .08, 1.7, 0, .68, -1.05, 'd', FLAT); for (const x of [-1, 1]) b.box(.08, .42, 1.7, x * .69, .86, -1.05, col, { bevel: .02 }); b.box(1.4, .42, .08, 0, .86, -1.88, col, { bevel: .02 }); b.box(1.0, .2, .05, 0, .66, 1.88, 'k', FLAT); for (const x of [-1, 1]) b.cyl(.09, .04, x * .5, .74, 1.89, lamp(0xfff0c8), { rx: HP, seg: 6 });
  if (gun) { b.cyl(.06, .9, 0, 1.15, -1.0, 'm', { seg: 6 }); b.box(.16, .2, .8, 0, 1.68, -.95, 'k'); b.cyl(.045, 1.3, 0, 1.7, .05, 'k', { rx: HP, seg: 6 }); for (const x of [-1, 1]) b.box(.4, .5, .04, x * .28, 1.72, -.5, RST, { ry: x * .3, bevel: 0 }); b.box(.2, .26, .3, -.2, 1.62, -.9, OD); }
}
/* container with one long side cut out (+z) and propped up as a roof; long axis x */
function shop(b, col, L = 3.6, o = {}) {
  const W = 1.55, H = 1.62, m = { rough: .7, metal: .25 }; b.box(L, .12, W, 0, .06, 0, 'd'); b.box(L, .08, W, 0, H, 0, col, m); b.box(L, H, .08, 0, H / 2, -W / 2 + .04, col, m); for (const s of [-1, 1]) { b.box(.08, H, W, s * (L / 2 - .04), H / 2, 0, col, m); for (let i = 0; i < 4; i++) b.box(.05, H - .2, .16, s * (L / 2 + .015), H / 2, -.54 + i * .36, col, { ...m, bevel: 0 }); for (const z of [-1, 1]) b.box(.12, H + .05, .12, s * (L / 2 - .05), H / 2, z * (W / 2 - .04), 'd', FLAT); }
  for (let i = 0, n = Math.round(L / .45); i < n; i++) { b.box(.2, .05, W - .1, -L / 2 + (i + .5) * L / n, H + .055, 0, col, { ...m, bevel: 0 }); b.box(.2, H - .2, .05, -L / 2 + (i + .5) * L / n, H / 2, -W / 2 - .015, col, { ...m, bevel: 0 }); } for (const y of [.06, H]) b.box(L, .1, .1, 0, y, W / 2 - .04, 'd', FLAT);
  b.at(0, H - .04, W / 2, [-.38, 0, 0], () => { b.box(L - .3, .06, 1.15, 0, 0, .58, o.flap ?? col, { ...m, bevel: 0, ...(o.flap === 't' ? CL : {}) }); }); for (const s of [-1, 1]) rod(b, [s * (L / 2 - .3), .1, W / 2 + .12], [s * (L / 2 - .3), H + .32, W / 2 + 1.0], .03, 'm', 4);
  b.box(L - .4, .07, .1, 0, H - .13, -.1, lamp(0xffd08a), FLAT); b.box(L - .3, .5, .05, 0, 1.05, -W / 2 + .12, 0x4a3a2a, FLAT); for (const y of [.62, 1.1]) b.box(L - .3, .05, .4, 0, y, -W / 2 + .3, WOOD, FLAT); for (let i = 0, n = Math.round(L / .5); i < n; i++) { const x = -L / 2 + .4 + i * (L - .8) / (n - 1); b.box(.3, .26, .28, x, .78, -W / 2 + .3, [CRATE, OD, RED, OCH][(i + (o.seed || 0)) % 4], FLAT); b.box(.26, .22, .26, x + .08, 1.24, -W / 2 + .3, [OCH, TEAL, CRATE, OLV][(i * 3 + (o.seed || 0)) % 4], FLAT); }
  if (o.bench !== 0) { b.box(L - .8, .1, .5, 0, .86, W / 2 - .2, LOG, FLAT); for (const s of [-1, 1]) b.box(.1, .82, .4, s * (L / 2 - .6), .45, W / 2 - .2, LOG, FLAT); }
}
/* market stall under striped cloth */
function stall(b, w, d, h, cols, seed = 0) {
  sail(b, [-w / 2, h - .5, d / 2], [w / 2, h - .45, d / 2], [w / 2, h, -d / 2], [-w / 2, h + .1, -d / 2], cols, .28, '0123'); const n = cols.length; cols.forEach((c, i) => b.box(w / n - .02, .26, .04, -w / 2 + (i + .5) * w / n, h - .66, d / 2 + .03, c, { rough: 1, bevel: 0, ...CL }));
  b.box(w - .5, .1, .8, 0, .78, d / 2 - .65, LOG, FLAT); for (const s of [-1, 1]) b.box(.1, .75, .7, s * (w / 2 - .4), .38, d / 2 - .65, LOG, FLAT); for (let i = 0, m = Math.round((w - .6) / .55); i < m; i++) { const x = (i - (m - 1) / 2) * .55; b.box(.44, .22, .6, x, .92, d / 2 - .65, WOOD, FLAT); b.sph(.24, x, 1.0, d / 2 - .65, [0xc8642e, 0xd8b23c, 0x6f8a3e, 0xa63a34, 0xe0d4b4][(i + seed) % 5], { half: 1, sy: .6, sz: 1.15, seg: 6, rough: .9 }); }
  for (let i = 0; i < 3; i++) rb(b, .62, .34, .46, -.8 + i * .75, .18 + (i % 2) * .3, -.35, [0xcab990, 0xa98e62][i % 2], .13, { rough: 1 });
}
function palm(b, h = 3.6, lean = .5, s = 1) {
  b.tube([[0, 0, 0], [lean * .25, h * .4, 0], [lean * .7, h * .75, .05], [lean, h, .08]], .13, 0x7b6244, { seg: 6, n: 6 }); for (let i = 1; i < 7; i++) { const t = i / 7; b.cyl(.165, .06, lean * t ** 1.6, h * t, .05 * t, 0x695136, { seg: 6 }); }
  const st = [0, 1, 2, 3, 4].map(k => ({ at: k, pts: [[-1, 0], [0, 1], [1, 0], [0, .6]] })); for (let i = 0; i < 10; i++) { const a = i * TAU / 10 + .2, L = (1.35 + .2 * (i % 3)) * s, up = i % 2 ? .28 : .62; b.loft(st, lean, h, .08, i % 3 ? 0x6e8440 : 0x55692f, { crease: .5, rough: .9, warp: (x, y, z) => { const t = z / 4, w = .24 * s * Math.sin(Math.PI * (.12 + t * .86)), r = t * L; return [Math.sin(a) * r + Math.cos(a) * x * w, up * Math.sin(t * 2.4) - t * t * .85 + y * .07 - Math.abs(x) * .05, Math.cos(a) * r - Math.sin(a) * x * w]; } }); }
  for (const s of [-1, 1]) b.sph(.13, lean + s * .14, h - .16, .2, 0xb0702c, { seg: 6 });
}
/* pole scaffold, w x d x h in n lifts */
function scaff(b, w, d, h, n, col = LOG, r = .06) {
  const c = [[1, 1], [1, -1], [-1, -1], [-1, 1]].map(q => [q[0] * w / 2, q[1] * d / 2]); c.forEach((q, i) => rod(b, [q[0] * 1.08, 0, q[1] * 1.08], [q[0], h + .1 + (i % 3) * .12, q[1]], r, col, 5));
  for (let i = 0; i < n; i++) { const y0 = h * i / n + .1, y1 = h * (i + 1) / n; for (let k = 0; k < 4; k++) { const p = c[k], q = c[(k + 1) % 4], f = (i + k) % 2; rod(b, [p[0], y1, p[1]], [q[0], y1, q[1]], r * .8, col, 4); rod(b, [(f ? p : q)[0], y0, (f ? p : q)[1]], [(f ? q : p)[0], y1, (f ? q : p)[1]], r * .6, col, 4); } }
}
/* plastic water tank on a stand */
function water(b, r = .6, h = 1.0, col = TEAL, leg = 0) { if (leg) scaff(b, r * 1.7, r * 1.7, leg, 1, LOG, .055); b.box(r * 2.1, .08, r * 2.1, 0, leg + .02, 0, LOG, FLAT); b.lathe([[r, 0], [r, h * .3], [r * .95, h * .34], [r, h * .38], [r, h * .7], [r * .95, h * .74], [r, h * .78], [r * .92, h], [r * .3, h * 1.16], [r * .3, h * 1.24], [.001, h * 1.24]], 0, leg + .06, 0, [col, 0, 0, .1, 0, .5], { axis: 'y', seg: 14, crease: .5 }); }
/* chimney of oil drums welded end to end, black with soot at the top */
function flue(b, n = 4, r = .3, col = RST2) { for (let i = 0; i < n; i++) { b.cyl(r, .82, 0, .41 + i * .84, 0, i > n - 2 ? 0x2c2723 : i % 2 ? col : 0x84583c, { seg: 10, metal: .3 }); b.cyl(r + .03, .06, 0, .83 + i * .84, 0, 0x3a322c, { seg: 10 }); } b.cyl(r * .8, .02, 0, n * .84 + .03, 0, 'k', { seg: 8 }); }
/* delta-winged one-way drone, nose +z, length about 2.1 */
function delta(b, col = 0xcfc9b6) {
  b.extUp([[0, 1.0], [.16, .55], [1.15, -.62], [1.15, -.86], [.3, -.86], [-.3, -.86], [-1.15, -.86], [-1.15, -.62], [-.16, .55]], .09, 0, -.045, 0, col, { bevel: .025 }); b.lathe([[.001, -.95], [.12, -.9], [.17, -.5], [.17, .5], [.11, .98], [.001, 1.16]], 0, .05, 0, col, { seg: 10, crease: .8 }); b.cyl(.12, .1, 0, .05, 1.02, 'k', { rx: HP, seg: 8, rt: .7 });
  for (const s of [-1, 1]) { b.ext([[-.92, -.2], [-.48, -.2], [-.66, .36], [-.92, .36]], .05, s * 1.15, 0, 0, 't', FLAT); b.box(.34, .02, .3, s * .72, .055, -.62, 't', FLAT); } b.cyl(.13, .16, 0, .05, -1.0, 'm', { rx: HP, seg: 8 }); b.box(.86, .03, .08, 0, .05, -1.1, LOG, FLAT);
}
function speaker(b, r = .8, L = 1.3, col = LIM) { b.lathe([[r * .16, 0], [r * .2, L * .28], [r * .4, L * .62], [r, L], [r * 1.05, L + .03], [r * .96, L + .03], [r * .36, L * .66], [.001, L * .56]], 0, 0, 0, col, { seg: 14, rough: .6, crease: .6 }); b.cyl(r * .3, .04, 0, 0, L * .62, 'k', { rx: HP, seg: 10 }); b.cyl(r * .26, .3, 0, 0, -.12, STEEL, { rx: HP, seg: 8 }); }

/* ---------- safehouse ---------- */
function hq(b, S) {
  /* mud-brick tower house over a walled yard, dishes and a flag on its roof */
  pad(b, S, 1); patch(b, .6, 2.2, 4.0, 2.6, 0xb08e5e); P(b, -2.7, -2.8, 0, () => {
    const f = mud(b, 4.5, 4.3, 6.3, MUD2, { bt: .8, par: .5, bands: [2.05, 3.45, 4.85, 6.0], cap: LIM }); for (const [i, y] of [2.75, 4.15, 5.5].entries()) { for (const x of [-1.32, 1.32]) f.at(0, x, y, () => win(b, 0, 0, (i + (x > 0)) % 3 ? 0 : 1 + i, 1.15)); for (const x of [-1.15, 0, 1.15]) f.at(1, x, y, () => win(b, 0, 0, (i * 2 + x) % 3 ? 0 : 1 + i, 1.05)); for (const x of [-.9, .9]) { f.at(3, x, y, () => win(b, 0, 0, 0, 1.05)); f.at(2, x, y, () => win(b, 0, 0, i === 1 ? 2 : 0, 1.05)); } }
    f.at(0, 0, 0, () => door(b, .0, 1.0, 1.55)); for (const x of [-1.4, 1.4]) f.at(0, x, 1.25, () => { b.box(.5, .3, .08, 0, 0, 0, LIM, FLAT); b.box(.36, .16, .06, 0, 0, .03, 'k', FLAT); }); f.at(0, 0, 6.05, () => b.at(0, 0, 0, [-.06, 0, 0], () => banner(b, 1.35, 3.7))); for (let i = 0; i < 9; i++) for (const k of [0, 1]) f.at(k, -1.5 + i * .375, 3.32, () => b.box(.17, .17, .05, 0, 0, 0, LIM, { rz: PI / 4, bevel: 0 }));
    /* top room, dishes */
    b.at(-.75, 6.34, -.7, 0, () => { const r = mud(b, 1.95, 1.9, 1.4, LIM, { bt: .1, par: .24, r: .16 }); for (const k of [0, 1]) r.at(k, 0, .72, () => win(b, 0, 0, 1 + k, 1.25, 0)); b.at(-.45, 1.55, -.4, 0, () => { b.cyl(.06, 3.1, 0, 1.55, 0, LOG, { seg: 6 }); const st = []; for (let i = 0; i <= 5; i++) { const z = Math.sin(i * 1.5) * .1; st.push({ at: i * .4, pts: [[z - .02, -.62], [z + .02, -.62], [z + .02, .62], [z - .02, .62]] }); } b.loft(st, .06, 2.4, 0, 't', { axis: 'x', crease: 1.3, rough: 1, ...CL }); }); });
    for (const [x, z, r, a, h] of [[1.05, .9, .78, .5, .5], [1.2, -.55, .56, .9, .35], [-.35, 1.1, .5, -.2, .4], [.45, .1, .42, 1.6, .8]]) b.at(x, 6.36, z, a, () => { b.cyl(.05, h, 0, h / 2, 0, STEEL, { seg: 5 }); b.at(0, h - .1, 0, 0, () => dish(b, r, .75, 0xe3e0d6)); }); whip(b, 1.5, 6.7, -1.4, 1.8);
  });
  /* guest house with a shaded roof */
  P(b, 2.9, -3.6, .06, () => {
    const f = mud(b, 4.0, 3.3, 2.5, MUD, { beams: 7 }); f.at(0, -.9, 0, () => door(b, 0, .9, 1.4, OCH)); for (const x of [.35, 1.25]) f.at(0, x, 1.35, () => win(b, 0, 0, x > 1 ? 1 : 0)); for (const z of [-.7, .5]) f.at(1, z, 1.35, () => win(b, 0, 0, 0));
    b.at(0, 2.5, 0, 0, () => { sail(b, [-1.75, 1.45, 1.35], [.65, 1.3, 1.4], [.8, 1.7, -1.2], [-1.7, 1.8, -1.25], ['t', LIM, 't', LIM, 't'], .25, '0123'); b.at(1.3, .02, -.7, 0, () => water(b, .48, .9, TEAL, .35)); b.box(1.3, .07, 1.0, -.7, .07, .1, PLUM, FLAT); b.box(.3, .5, .3, 1.35, .28, .8, LIM, FLAT); });
  });
  for (let i = 0; i < 7; i++) b.box(.8, .36 * (i + 1), .36, 5.25, G + .18 * (i + 1), -1.0 - i * .35, MUD2, { rough: 1, bevel: .03 });
  /* yard wall, gate, a wreck in the gap */
  wall(b, [[-5.05, -.55], [-5.5, 1.7], [-5.0, 4.4], [-3.2, 5.45], [-1.55, 5.35]], 1.7); wall(b, [[1.75, 5.4], [3.4, 5.5], [4.75, 4.85]], 1.6); P(b, 5.05, 2.75, .12, () => { car(b, CARS[0], { up: 0 }); b.at(0, 1.26, -.35, HP, () => bagWall(b, 1.5, 2)); }); P(b, 5.15, .25, .3, () => tires(b, 4, .4)); P(b, 5.35, -.55, 0, () => tires(b, 3, .38));
  for (const x of [-1.25, 1.45]) P(b, x, 5.35, 0, () => mud(b, .8, .8, 2.3, MUD2, { par: .16, bt: .16, r: .14, horn: 0, bands: [1.95] })); b.box(3.4, .22, .26, .1, G + 2.62, 5.35, LOG); b.at(.1, G + 2.5, 5.38, 0, () => banner(b, 1.9, .62, 't', 0)); for (const s of [-1, 1]) b.at(.1 + s * 1.0, G, 5.2, PI / 2 - s * .35, () => { b.box(1.1, 1.75, .08, .55, .95, 0, s > 0 ? RST : TN); for (const y of [.45, 1.45]) b.box(1.1, .1, .14, .55, y, 0, 'm', FLAT); });
  sail(b, [-4.8, G + 1.95, 3.5], [-1.7, G + 2.2, 3.1], [-1.4, G + 3.0, -.35], [-4.75, G + 2.7, -.5], [LIM, TEAL, 't', 't', 't', TEAL, LIM], .4, '1'); P(b, -3.3, 1.6, .1, () => { b.box(2.4, .04, 1.7, 0, .03, 0, 0x8c2f2c, FLAT); b.box(2.0, .045, 1.3, 0, .035, 0, OCH, FLAT); b.box(.9, .3, .6, 0, .18, 0, LOG); for (const s of [-1, 1]) rb(b, .6, .24, .5, s * .85, .16, 0, s > 0 ? PLUM : TEAL, .1); }); P(b, -4.3, 3.6, .3, () => crates(b, 2, 1));
  P(b, 1.9, 1.6, -.25, () => technical(b, 0xc7b48c)); P(b, 3.75, 3.7, 0, () => palm(b, 3.7, -.5)); P(b, .55, -1.6, 0, () => { drum(b, 0, 0, RST); drum(b, .62, .1, 0x3f6f80); drum(b, .2, .62, OLV); }); P(b, 3.6, -.8, 0, () => pallet(b, OCH, .7));
  bulbs(b, [-1.0, G + 5.6, -.9], [1.45, G + 2.5, 5.2], .9); bulbs(b, [-1.0, G + 5.6, -.9], [3.0, G + 3.7, -2.3], .5); b.meta.h = 8;
}

/* ---------- hideout ---------- */
/* long goat-hair tent: peaks along the ridge, back pegged down, front held open on poles */
function tent(b, w, d, h, cols, pk = 3) {
  const N = cols.length, nz = 7, nx = Math.max(2, Math.round(12 / N)), hy = (u, v) => { const e = Math.abs(2 * u - 1), r = h * (.74 + .26 * Math.abs(Math.sin(PI * pk * u)) ** 1.6) * (1 - .3 * e ** 5), f = h * .62 - .12 * Math.abs(Math.cos(PI * pk * u)); return v < .5 ? .06 + (r - .06) * Math.sin(v * PI) ** .85 : r + (f - r) * ((v - .5) * 2) ** 1.25; };
  const X = (u, v) => (u - .5) * w * (1 + .05 * Math.sin(v * 5)), Z = v => (v - .5) * d, top = [], bot = []; for (let j = 0; j <= nx; j++) { top.push([j, 0]); bot.unshift([j, -1]); } const st = []; for (let k = 0; k <= nz; k++) st.push({ at: k, pts: top.concat(bot) });
  cols.forEach((c, i) => b.loft(st, 0, 0, 0, c, { rough: 1, crease: 1.2, ...CL, warp: (x, y, z) => { const u = (i + x / nx) / N, v = z / nz; return [X(u, v), hy(u, v) + y * .04, Z(v)]; } }));
  for (const u of [0, 1]) { const p = [[Z(1), 0], [Z(0), 0]]; for (let k = 1; k <= nz; k++) p.push([Z(k / nz), hy(u, k / nz) - .03]); b.ext(p, .04, (u - .5) * (w - .1), 0, 0, cols[u ? N - 1 : 0], { bevel: 0, rough: 1, ...CL }); }
  for (let k = 0; k <= pk; k++) { const u = k / pk, uu = Math.min(.985, Math.max(.015, u)); rod(b, [X(uu, 1), 0, Z(1) + .05], [X(uu, 1), hy(uu, 1), Z(1)], .045, LOG, 5); rod(b, [X(uu, 1), hy(uu, 1), Z(1)], [X(uu, 1), 0, Z(1) + .75], .012, LIM, 3); } for (let k = 0; k < pk; k++) { const u = (k + .5) / pk; b.cyl(.05, .34, X(u, .5), h + .1, Z(.5), LOG, { seg: 5 }); }
  b.box(w - .4, .05, d - .5, 0, .03, 0, 0x8a302c, { bevel: 0, rough: 1 }); b.box(w - .8, .055, d - 1.1, 0, .035, .1, 0xc07a3a, { bevel: 0, rough: 1 }); for (let i = 0, n = Math.round(w / .9); i < n; i++) rb(b, .62, .26, .42, (i - (n - 1) / 2) * .86, .18, -.1, [TEAL, PLUM, OCH][i % 3], .1, { rough: 1 });
}
function barracks(b, S) {
  /* tents pitched round a fire, a guard post on the corner */
  pad(b, S, 4); patch(b, .1, .7, 1.75, 1.7, 0xb5925f); const H = 0x4a3a30, H2 = 0x6b5341; P(b, -.3, -2.45, .04, () => tent(b, 6.2, 2.6, 2.5, [H, LIM, 't', 't', LIM, H2], 3)); P(b, -2.75, 1.15, HP - .08, () => tent(b, 3.7, 2.1, 2.0, [H2, 't', LIM, H], 2));
  P(b, 2.75, .35, -HP + .1, () => tent(b, 3.1, 2.1, 2.0, [H, LIM, 't', H2], 2));
  P(b, .05, .75, 0, () => { for (let i = 0; i < 9; i++) { const a = i * TAU / 9; b.box(.24, .18, .2, Math.sin(a) * .48, .08, Math.cos(a) * .48, 0x8b8172, { ry: a, bevel: 0 }); } b.lathe([[.3, 0], [.2, .3], [.06, .62], [.001, .72]], 0, .05, 0, lamp(0xff7a22), { axis: 'y', seg: 6 }); for (let k = 0; k < 3; k++) rod(b, [Math.sin(k * TAU / 3) * .62, 0, Math.cos(k * TAU / 3) * .62], [0, 1.25, 0], .025, 'm', 4); b.sph(.17, 0, .86, 0, 'k', { seg: 8 }); for (const a of [.5, 2.6, 4.2]) b.cyl(.13, .9, Math.sin(a) * 1.05, .13, Math.cos(a) * 1.05, LOG, { rx: HP, ry: a + HP, seg: 6 }); });
  P(b, 2.75, 2.85, -.08, () => { const f = mud(b, 1.8, 1.7, 1.9, MUD, { beams: 4, par: .3 }); f.at(0, 0, 0, () => door(b, 0, .75, 1.2)); f.at(3, 0, 1.2, () => win(b, 0, 0, 1, .8)); b.at(0, 1.95, 0, 0, () => { bagRing(b, .72, -HP, HP, 3); sail(b, [-.8, 1.5, .75], [.8, 1.4, .8], [.8, 1.75, -.75], [-.8, 1.8, -.75], ['t'], .15, '0123'); }); }); b.at(-3.6, G, -3.55, 0, () => flag(b, 5.0, 1.4));
  P(b, -1.5, 3.45, HP + .1, () => { car(b, CARS[1], { up: 0 }); b.at(0, .88, 1.15, HP, () => bagWall(b, 1.2, 2)); }); P(b, .75, 3.6, 0, () => tires(b, 3, .36)); P(b, -3.5, 3.4, 0, () => water(b, .4, .8, 0x35404a, .7)); P(b, 1.35, 3.1, .2, () => { b.box(.9, .3, .4, 0, .15, 0, OD); b.box(.9, .3, .4, .06, .45, .02, 0x5d6a42, { ry: .15 }); });
  bulbs(b, [-1.4, G + 2.6, -2.4], [2.0, G + 3.4, 2.3], .5); bulbs(b, [-2.7, G + 2.1, .6], [1.6, G + 2.5, -2.4], .3); b.meta.h = 3.4;
}

/* ---------- chop shop ---------- */
function factory(b, S) {
  /* open shed under patched tin, walls of crushed cars, a crawler crane swinging one more in */
  pad(b, S, 2); patch(b, -.4, 2.6, 4.6, 2.7, SOIL2, .02, 3); const cols = [RST, TN, OCH, RST2, 0x7f8a72, RST, TN, 0x6f8792];
  const roof = (x, z, w, d, h0, h1, n, s, ry) => P(b, x, z, ry, () => { const a = Math.atan2(h0 - h1, d), L = Math.hypot(d, h0 - h1); for (const sx of [-1, 1]) for (const sz of [-1, 0, 1]) { const t = (sz + 1) / 2; rod(b, [sx * (w / 2 - .25), 0, sz * (d / 2 - .25)], [sx * (w / 2 - .25), h0 + (h1 - h0) * t - .12, sz * (d / 2 - .25)], .1, LOG, 6); } for (const t of [.06, .5, .94]) b.cyl(.09, w - .2, 0, h0 + (h1 - h0) * t - .1, (t - .5) * d, LOG, { rz: HP, seg: 6 });
    for (let i = 0; i < n; i++) { const j = ((i * 7 + s) % 5 - 2), wx = w / n; corr(b, wx + .16, L * .54 + j * .06, (i + .5) * wx - w / 2, (h0 * 3 + h1) / 4 + .06 + (i % 2) * .05, -d / 4 + j * .05, cols[(i * 3 + s) % 8], { rx: a, ry: j * .025 }); corr(b, wx + .16, L * .54 - j * .08, (i + .5) * wx - w / 2, (h0 + h1 * 3) / 4 + .02 + ((i + 1) % 2) * .05, d / 4 - j * .05, cols[(i * 5 + s + 2) % 8], { rx: a, ry: -j * .03 }); } });
  roof(-3.1, -2.9, 5.0, 4.9, 4.7, 3.8, 4, 0, .05); roof(1.35, -3.3, 4.3, 4.1, 3.5, 2.9, 3, 3, -.06);
  /* cloth lashed over the leaks, tyres to hold it */
  b.at(-3.7, G + 4.4, -3.0, [.182, .05, 0], () => { sail(b, [-1.6, .16, 1.6], [1.2, .14, 1.75], [1.35, .12, -1.5], [-1.5, .18, -1.6], ['t'], .02); for (const [x, z] of [[-1.1, 1.0], [.8, -.9]]) b.torus(.3, .13, x, .26, z, 'k', { rx: HP, seg: 10 }); }); b.at(1.7, G + 3.25, -3.5, [.145, -.06, 0], () => { sail(b, [-1.3, .16, 1.0], [1.4, .14, 1.15], [1.3, .13, -1.1], [-1.35, .17, -1.0], ['t'], .02); b.torus(.3, .13, .7, .26, .2, 'k', { rx: HP, seg: 10 }); });
  b.box(4.7, .5, .06, -3.05, G + 3.45, -.35, 't', { ...CL, rough: 1, bevel: 0, ry: .05 });
  /* containers close the back and the left side */
  P(b, -3.2, -5.0, 0, () => shop(b, 0x7a4a36, 4.2, { bench: 0 })); b.at(-5.05, G, -2.3, HP + .03, () => shop(b, 0x47707c, 4.0, { seed: 1 })); P(b, 1.4, -5.1, 0, () => { b.box(4.2, 1.7, .2, 0, .85, 0, LOG); for (let i = 0; i < 5; i++) b.box(.72, 2.0 + (i % 2) * .2, .1, -1.7 + i * .85, 1.05, .15, cols[(i * 3) % 8], { rz: (i % 3 - 1) * .03, bevel: 0 }); });
  P(b, -2.9, -2.0, .05, () => { technical(b, 0xa7a394, 0); for (const s of [-1, 1]) b.box(.07, .8, 1.8, s * .82, 1.05, -.95, RST); b.box(.14, .14, .14, .9, 1.0, .3, lamp(0xbfe8ff), FLAT); }); P(b, 1.2, -3.0, -.1, () => { b.box(2.4, .1, .8, 0, .9, -.9, LOG); for (const s of [-1, 1]) b.box(.1, .9, .7, s * 1.05, .45, -.9, LOG); b.box(.5, .3, .3, -.6, 1.1, -.9, RED); rb(b, .6, .5, .8, .5, 1.2, -.9, 0x4c5054, .1); car(b, CARS[2], { up: 0 }); b.box(1.2, .06, .9, 0, 1.15, 1.0, CARS[2], { rx: -.95, bevel: 0 }); });
  /* stacked wrecks */
  for (const [x, z, n, r] of [[4.95, -3.95, 3, .05], [4.95, -.6, 2, -.06]]) for (let i = 0; i < n; i++) b.at(x + (i % 2) * .12, G + i * .86, z + (i % 2) * .14, r + (i % 2 ? PI : 0) + i * .07, () => car(b, CARS[(i * 2 + (z > -3 ? 3 : 0) + 4) % 7], { up: 0, k: .72 })); P(b, 3.7, -4.0, .02, () => { for (let i = 0; i < 2; i++) b.at(0, i * .86, 0, i * PI, () => car(b, CARS[(i * 3 + 1) % 7], { up: 0, k: .72 })); });
  /* crane */
  P(b, 3.6, 1.15, -.32, () => { for (const s of [-1, 1]) { rb(b, .5, .6, 2.7, s * .85, .32, 0, 'k', .24); for (let i = 0; i < 4; i++) b.cyl(.2, .1, s * 1.1, .32, -.9 + i * .6, STEEL, { rz: HP, seg: 8 }); } b.cyl(.6, .2, 0, .72, 0, 'd', { seg: 14 }); b.box(1.7, 1.1, 2.0, 0, 1.36, -.35, YLW, { bevel: .08 }); b.box(1.72, .7, .5, 0, 1.2, -1.4, STEEL, { bevel: .05 }); b.box(.72, .8, .8, -.5, 1.55, .85, 'k'); b.box(.8, .08, .9, -.5, 1.99, .85, YLW); b.box(1.3, .05, 1.0, 0, 1.94, -.7, 't', FLAT); b.cyl(.08, .8, .5, 2.2, -1.0, 0x2c2723, { seg: 6 });
    b.at(.35, 1.2, .7, [.5, 0, 0], () => mast(b, 6.3, .7, .34, 6, YLW, .075)); const T = [.35, 1.2 + Math.cos(.5) * 6.3, .7 + Math.sin(.5) * 6.3]; b.cyl(.18, .3, T[0], T[1], T[2], 'k', { rz: HP, seg: 8 }); for (const s of [-1, 1]) rod(b, [T[0] + s * .2, T[1], T[2]], [s * .6, 2.0, -1.3], .025, 'k', 3); const y = 3.55; rod(b, T, [T[0], y + .3, T[2]], .03, 'k', 3); b.cyl(.5, .24, T[0], y + .16, T[2], STEEL, { seg: 12 }); b.at(T[0], y - 1.3, T[2], [.1, 1.15, .13], () => car(b, CARS[4], { up: 0 })); });
  P(b, -4.35, 4.1, .4, () => scrap(b, 1.25, 20, 5)); P(b, -4.9, 1.75, 0, () => { tires(b, 5, .4); b.at(.95, 0, .2, 0, () => tires(b, 4, .4)); b.at(.3, 0, .9, 0, () => tires(b, 3, .4)); }); P(b, .5, -.35, 0, () => { for (const x of [0, .34]) b.lathe([[.13, 0], [.13, 1.15], [.05, 1.3], [.05, 1.4]], x, 0, 0, x ? 0x3f6f80 : 0x9a8f3a, { axis: 'y', seg: 8, metal: .4 }); });
  P(b, -2.6, 5.1, 0, () => { drum(b, 0, 0, RST); drum(b, .64, .06, 0x3f6f80); }); b.at(-5.4, G, -5.3, 0, () => flue(b, 7, .27)); bulbs(b, [-.6, G + 3.7, -.5], [3.4, G + 2.0, .4], .25); bulbs(b, [-5.4, G + 3.7, -.3], [-.7, G + 3.75, -.5], .3); b.meta.h = 5.4;
}

/* ---------- scrap market ---------- */
function depot(b, S) {
  /* a mountain of scrap ringed by striped stalls, weighed on a big dial scale at the gate */
  pad(b, S, 3); patch(b, .5, 2.6, 3.4, 2.0, 0xaf8f60); P(b, .15, -.95, 0, () => { scrap(b, 2.5, 40, 3); b.at(-.1, .75, -.25, 0, () => scrap(b, 1.75, 26, 8)); b.at(-.25, 1.4, -.4, 0, () => scrap(b, 1.05, 14, 2)); b.at(1.15, .5, .85, [.42, .75, .3], () => car(b, CARS[0], { up: 0, k: .74 })); b.at(-1.35, .5, .55, [.35, -.9, -.25], () => car(b, CARS[2], { up: 0, k: .74, c2: CARS[1] })); b.at(.35, 1.75, -.75, [.8, .4, .5], () => { b.box(.9, .6, .7, 0, 0, 0, LIM); b.cyl(.24, .03, 0, 0, .36, 'k', { rx: HP, seg: 10 }); }); b.torus(.42, .18, -.3, 1.45, .7, 'k', { rx: .9, ry: .4, seg: 12 }); });
  P(b, -3.15, -3.55, .12, () => stall(b, 3.0, 2.2, 2.6, ['t', LIM, 't', LIM, 't', LIM], 0)); P(b, .55, -4.0, -.05, () => stall(b, 2.6, 1.5, 2.9, [OCH, RST2, OCH, RST2, OCH], 1)); P(b, 3.45, -3.35, -.35, () => stall(b, 2.7, 2.1, 2.4, [TEAL, LIM, TEAL, LIM, TEAL], 2)); P(b, 3.75, -.35, -HP - .06, () => stall(b, 2.9, 2.0, 2.7, [LIM, 't', LIM, 't', LIM, 't'], 3));
  P(b, -3.95, -.15, HP + .08, () => stall(b, 2.6, 1.8, 2.35, [PLUM, OCH, PLUM, OCH, PLUM], 1));
  /* weighbridge and dial */
  P(b, 1.0, 3.35, 0, () => { b.box(2.7, .14, 2.5, 0, .07, 0, STEEL, { surf: 'steel', bevel: .03 }); for (const s of [-1, 1]) b.box(.16, .04, 2.5, s * 1.26, .15, 0, OCH, FLAT); b.at(1.95, 0, -.3, -.2, () => { b.box(.5, .2, .5, 0, .1, 0, 0x8b8172); b.box(.24, 1.6, .24, 0, .9, 0, TEAL); b.cyl(.86, .24, 0, 2.35, 0, RST, { rx: HP, seg: 22, surf: false }); b.cyl(.74, .04, 0, 2.35, .125, LIM, { rx: HP, seg: 22 }); for (let i = 0; i < 9; i++) { const a = -2.1 + i * .525; b.box(.05, .16, .03, Math.sin(a) * .6, 2.35 + Math.cos(a) * .6, .15, 'k', { rz: -a, bevel: 0 }); } b.box(.07, .62, .03, .17, 2.55, .16, RED, { rz: -.7, bevel: 0 }); b.cyl(.09, .05, 0, 2.35, .16, 'k', { rx: HP, seg: 8 }); }); pallet(b, 0xb8a888, .7); });
  P(b, -2.95, 3.0, .16, () => { shop(b, 0x47707c, 3.4, { flap: 't', seed: 2 }); b.at(-.7, 1.68, 0, 0, () => tires(b, 2, .4)); b.at(.6, 1.68, -.1, .2, () => { rb(b, 1.2, .34, .8, 0, .18, 0, 0xcab990, .13); rb(b, .8, .3, .7, 0, .48, 0, 0xa98e62, .12); }); });
  P(b, 4.3, 2.0, 0, () => tires(b, 4, .4)); P(b, 4.35, 3.75, 0, () => { drum(b, 0, 0, RST); drum(b, -.3, .6, 0x3f6f80); }); P(b, -.95, 2.4, -.5, () => { b.box(.9, .1, 1.5, 0, .5, 0, LOG); for (const s of [-1, 1]) { b.cyl(.32, .08, s * .52, .32, -.2, 'k', { rz: HP, seg: 10 }); rod(b, [s * .4, .5, .7], [s * .4, .72, 1.5], .03, LOG, 4); } b.box(.7, .4, .9, 0, .75, -.1, CRATE); });
  for (const x of [-4.55, 4.5]) b.cyl(.05, 3.2, x, G + 1.6, 4.55, LOG, { seg: 5 }); bulbs(b, [-4.55, G + 3.1, 4.55], [4.5, G + 3.1, 4.55], .55); bulbs(b, [-4.55, G + 3.1, 4.55], [-3.2, G + 2.5, .6], .3); bulbs(b, [4.5, G + 3.1, 4.55], [2.9, G + 2.6, -.4], .4); b.meta.h = 3.4;
}

/* ---------- drone workshop ---------- */
/* small racing-frame drone */
function quad(b, s = 1, col = 'd') { b.box(.16 * s, .08 * s, .3 * s, 0, .05 * s, 0, col, FLAT); for (const r of [-1, 1]) { b.box(.72 * s, .03, .06 * s, 0, .05 * s, 0, 'k', { ry: r * .785, bevel: 0 }); for (const t of [-1, 1]) b.cyl(.15 * s, .015, r * .25 * s, .1 * s, t * .25 * s, 0x9aa0a0, { seg: 8 }); } }
function tech(b, S) {
  /* mud-brick workshop with aerials on a scaffold; a heavy six-rotor bomber stands ready in the yard */
  pad(b, S, 5); P(b, -1.35, -2.15, .03, () => {
    const f = mud(b, 4.6, 3.1, 2.4, MUD, { beams: 8 }); f.at(0, -1.15, 0, () => { b.box(1.9, 1.95, .1, 0, .97, 0, LIM, FLAT); b.box(1.65, 1.8, .08, 0, .9, .03, 'k', FLAT); b.box(1.5, .1, .06, 0, 1.6, .07, lamp(0xbfe8ff), FLAT); b.box(.8, 1.75, .07, 1.25, .88, .2, TEAL, { ry: -.5, bevel: 0 }); }); f.at(0, 1.45, 1.35, () => win(b, 0, 0, 3)); for (const z of [-.7, .6]) f.at(1, z, 1.35, () => win(b, 0, 0, z > 0 ? 1 : 0)); f.at(3, 0, 1.35, () => win(b, 0, 0, 0));
    for (let i = 0; i < 3; i++) b.at(-.35 + i * .95, 2.72, -.2, [.35, 0, 0], () => { b.box(.86, .06, 1.6, 0, .1, 0, 0xb9bdbb, FLAT); b.box(.78, .04, 1.5, 0, .14, 0, PV, FLAT); b.box(.03, .05, 1.5, 0, .14, 0, 0xb9bdbb, FLAT); b.box(.78, .05, .03, 0, .14, 0, 0xb9bdbb, FLAT); });
  });
  P(b, -3.05, -2.9, 0, () => { scaff(b, 1.0, 1.0, 4.6, 3, STEEL, .06); b.box(1.3, .08, 1.3, 0, 4.62, 0, LOG); b.at(0, 4.3, .56, 0, () => banner(b, .9, 1.5, 't', 0)); }); const Y = G + 4.7; b.part('radar', [-3.05, Y, -2.9]); b.at(-3.05, Y, -2.9, 0, () => { b.cyl(.07, .8, 0, .4, 0, STEEL, { seg: 6 }); b.box(.3, .26, .3, 0, .8, 0, 'd'); b.box(2.0, .08, .08, 0, 1.0, 0, STEEL, FLAT); b.at(.85, 1.0, .1, [-.35, 0, 0], () => { b.lathe([[.001, -.03], [.35, .03], [.62, .2], [.66, .25], [.6, .25], [.34, .09], [.001, .03]], 0, 0, 0, 0xe3e0d6, { seg: 14 }); rod(b, [0, 0, 0], [0, 0, .55], .02, 'm', 4); b.box(.1, .1, .1, 0, 0, .56, 'k', FLAT); }); for (const y of [0, .45]) b.at(-.85, .85 + y, 0, [-.2, 0, 0], () => { b.box(.05, .05, 1.7, 0, 0, .4, STEEL, FLAT); for (let k = 0; k < 7; k++) b.box(.8 - k * .07, .04, .04, 0, 0, -.35 + k * .25, STEEL, FLAT); }); }); b.part('body');
  /* bench under cloth */
  sail(b, [1.15, G + 2.15, -.4], [3.75, G + 2.0, -.5], [3.8, G + 2.7, -3.6], [1.15, G + 2.95, -3.65], ['t', 't', LIM, 't', 't'], .35, '012'); P(b, 2.5, -2.0, .04, () => { b.box(2.1, .1, 1.3, 0, .85, -.3, LOG); for (const s of [-1, 1]) for (const z of [-.8, .2]) b.box(.12, .82, .12, s * .92, .42, z, LOG, FLAT); for (const [x, z, a] of [[-.6, -.4, .3], [.2, -.1, 1.0], [.75, -.5, .1]]) b.at(x, .92, z, a, () => quad(b, 1.1)); b.box(.5, .32, .05, -.1, 1.1, -.8, [0x8fd0ff, 0, 0, 0, .5, .2], FLAT); });
  for (const [x, z, c] of [[3.25, .35, OCH], [2.35, .15, LIM]]) P(b, x, z, .4, () => { for (const s of [-1, 1]) b.cyl(.42, .07, s * .24, .42, 0, LOG, { rz: HP, seg: 14 }); b.cyl(.31, .42, 0, .42, 0, c, { rz: HP, seg: 12 }); });
  P(b, .95, 2.05, .3, () => { b.lathe([[1.55, 0], [1.8, 0], [1.8, .03], [1.55, .03]], 0, .01, 0, 't', { axis: 'y', seg: 30 }); b.cyl(1.5, .02, 0, .01, 0, 0xb6b0a2, { seg: 24 }); const y = .95; b.cyl(.42, .3, 0, y, 0, 0x34383b, { seg: 6 }); b.cyl(.36, .1, 0, y + .2, 0, 't', { seg: 6 }); b.box(.3, .1, .5, 0, y + .3, 0, 'k'); for (let k = 0; k < 6; k++) { const a = k * TAU / 6, c = [Math.sin(a), Math.cos(a)]; bar(b, [c[0] * .3, y, c[1] * .3], [c[0] * 1.3, y + .1, c[1] * 1.3], .09, .09, 0x34383b); b.cyl(.12, .22, c[0] * 1.32, y + .16, c[1] * 1.32, k % 3 ? 'k' : RED, { seg: 8 }); b.box(1.15, .025, .12, c[0] * 1.32, y + .29, c[1] * 1.32, 0x1d2022, { ry: k * 1.3, bevel: 0 }); } for (const s of [-1, 1]) { rod(b, [s * .3, y, .3], [s * .55, .05, .55], .04, 'm', 5); rod(b, [s * .3, y, -.3], [s * .55, .05, -.55], .04, 'm', 5); rod(b, [s * .55, .05, -.8], [s * .55, .05, .8], .04, 'm', 5); b.lathe([[.001, 0], [.1, .08], [.12, .4], [.05, .62], [.09, .66], [.09, .78], [.001, .78]], s * .2, y - .78, 0, OLV, { axis: 'y', seg: 8 }); } });
  P(b, -2.6, 1.1, .1, () => { for (const s of [-1, 1]) b.box(.08, 1.9, .6, s * 1.05, .95, 0, LOG, FLAT); for (const y of [.35, .95, 1.55]) { b.box(2.1, .06, .6, 0, y, 0, LOG, FLAT); for (let i = 0; i < 3; i++) b.at(-.68 + i * .68, y + .04, 0, i * .3 + y, () => quad(b, .85, i % 2 ? RED : 'd')); } corr(b, 2.5, .95, 0, 2.02, 0, RST, { rx: .12 }); }); P(b, -2.9, 2.95, .2, () => genset(b, OLV)); P(b, -1.4, 3.2, 0, () => { drum(b, 0, 0, RED); drum(b, .3, -.6, RST); }); P(b, 3.3, 3.3, 0, () => tires(b, 3, .36));
  bulbs(b, [-3.0, G + 4.4, -2.3], [3.7, G + 2.0, -.5], .8); b.meta.h = 4.8;
}

/* ---------- black market ---------- */
function market(b, S) {
  /* containers stacked across a corner and opened as shops, cloth strips slung over the alley, a neon arrow on top */
  pad(b, S, 6); patch(b, .8, .8, 2.4, 2.4, 0xaf8f60); P(b, -.9, -3.0, 0, () => shop(b, 0x47707c, 4.6, { seed: 0 })); P(b, -3.0, .85, HP, () => shop(b, 0x8a4c34, 3.8, { flap: 't', seed: 2 }));
  b.at(-2.15, G + 1.72, -2.25, .62, () => { shop(b, 0xb98a34, 3.4, { seed: 1, bench: 0 }); b.box(3.2, .08, 1.0, 0, .02, 1.2, LOG, FLAT); for (let i = 0; i < 6; i++) b.box(.05, .6, .05, -1.5 + i * .6, .32, 1.66, 'm', FLAT); b.box(3.1, .06, .06, 0, .64, 1.66, 'm', FLAT);
    b.at(.7, 1.68, 0, 0, () => { b.cyl(.05, 1.5, 0, .75, 0, LOG, { seg: 5 }); for (let k = 0; k < 8; k++) { const a = k * TAU / 8, c = a + TAU / 8, r = 1.15; b.loft([{ at: 0, pts: [[0, 1.6], [.01, 1.6], [.01, 1.55], [0, 1.55]] }, { at: 1, pts: [[Math.sin(a) * r, Math.cos(a) * r], [Math.sin(c) * r, Math.cos(c) * r], [Math.sin(c) * r, Math.cos(c) * r], [Math.sin(a) * r, Math.cos(a) * r]] }], 0, 0, 0, k % 2 ? LIM : 't', { crease: .3, rough: 1, ...CL, warp: (x, y, z) => z ? [x, 1.12, y] : [0, y, 0] }); } });
    b.at(-1.05, 1.68, .3, 0, () => { for (const x of [-.4, .4]) b.box(.07, 1.3, .07, x, .65, 0, STEEL, FLAT); const L = lamp(0xff4f8a), M = lamp(0x54e0d0); b.box(1.7, 1.15, .1, 0, 1.35, 0, 0x2b2724, FLAT); b.box(.16, .62, .08, 0, 1.42, .07, L, FLAT); for (const s of [-1, 1]) b.box(.14, .56, .08, s * .17, 1.16, .07, L, { rz: s * -.8, bevel: 0 }); for (const y of [.84, 1.86]) b.box(1.56, .06, .08, 0, y, .07, M, FLAT); for (const x of [-.76, .76]) b.box(.06, 1.05, .08, x, 1.35, .07, M, FLAT); }); });
  /* cloth over the alley */
  for (const [x, z] of [[3.6, -3.0], [3.65, .2], [3.55, 3.4], [-.6, 3.65]]) b.cyl(.06, 3.1, x, G + 1.55, z, LOG, { seg: 5 }); sail(b, [-2.35, G + 2.6, 1.5], [3.65, G + 2.95, 1.0], [3.65, G + 3.05, -.45], [-2.35, G + 2.7, .1], ['t'], .7); for (const z of [.1, 1.5]) rod(b, [-2.4, G + 1.65, z], [-2.35, G + 2.72, z], .05, LOG, 5); sail(b, [1.5, G + 2.35, -1.2], [3.6, G + 2.5, -1.2], [3.65, G + 2.9, -3.1], [1.5, G + 2.75, -3.2], [TEAL, LIM, TEAL, LIM, TEAL], .25, '03'); 
  P(b, 2.5, -2.3, 0, () => { b.box(1.8, .1, .8, 0, .8, .4, LOG); for (const s of [-1, 1]) b.box(.1, .8, .7, s * .8, .4, .4, LOG, FLAT); for (let i = 0; i < 4; i++) { b.box(.1, .1, 1.0, -.6 + i * .4, .92, .4, 'k', { ry: .1 * i }); } });
  /* stock: a rocket on a trolley, ammunition, fuel */
  P(b, 2.75, 1.35, .22, () => { b.box(1.0, .14, 2.6, 0, .42, 0, STEEL, { surf: 'steel' }); for (const s of [-1, 1]) for (const z of [-.85, .85]) b.cyl(.27, .16, s * .52, .27, z, 'k', { rz: HP, seg: 10 }); for (const z of [-.7, .7]) b.box(.8, .24, .2, 0, .6, z, LOG); b.lathe([[.001, -1.7], [.2, -1.7], [.26, -1.5], [.26, .9], [.18, 1.4], [.001, 1.85]], 0, .92, 0, OLV, { seg: 12, crease: .7 }); b.cyl(.27, .24, 0, .92, .5, OCH, { rx: HP, seg: 12, surf: false }); for (let k = 0; k < 4; k++) b.at(0, .92, -1.4, [0, 0, k * HP + PI / 4], () => b.ext([[-.3, .2], [.3, .2], [-.05, .62], [-.3, .62]], .05, 0, 0, 0, OLV, FLAT)); });
  P(b, .55, -1.3, .1, () => { for (let i = 0; i < 2; i++) for (let j = 0; j < 3; j++) b.box(.66, .28, .42, i * .7 - .35, .15 + j * .29, 0, (i + j) % 2 ? OD : 0x5d6a42); b.box(.66, .28, .42, -.35, .15, .5, OD); }); P(b, .6, 1.2, .3, () => { b.box(1.9, .04, 1.3, 0, .05, 0, 0x8c2f2c, FLAT); b.box(1.55, .045, .95, 0, .055, 0, OCH, FLAT); b.box(.8, .32, .5, 0, .2, 0, LOG); for (let i = 0; i < 3; i++) b.box(.16, .08, .26, -.22 + i * .22, .4, 0, 0xe6b93c, { metal: .8, rough: .3, bevel: 0 }); for (const s of [-1, 1]) rb(b, .5, .2, .42, s * .72, .16, 0, s > 0 ? TEAL : PLUM, .08); });
  P(b, 1.55, 3.0, 0, () => { drum(b, 0, 0, RED); drum(b, .64, .08, 0x3f6f80); drum(b, .3, .62, RST); }); P(b, -3.4, 3.35, 0, () => tires(b, 4, .38)); b.at(-3.3, G + 1.7, 1.9, .9, () => dish(b, .5, .8, 0xe3e0d6)); bulbs(b, [3.6, G + 3.0, -3.0], [-.6, G + 3.0, 3.65], .6); bulbs(b, [3.55, G + 3.0, 3.4], [-1.6, G + 3.3, -1.1], .55); bulbs(b, [-.6, G + 3.0, 3.65], [3.55, G + 3.0, 3.4], .35);
  b.meta.h = 4;
}

/* ---------- swarm foundry ---------- */
function foundry(b, S) {
  /* long launch ramp dug into a bermed pit, racks of delta drones either side */
  pad(b, S, 7); patch(b, 0, .4, 4.5, 4.6, 0x5d4a35, .03, 2); const n = 28, sup = (a, r) => { const c = Math.abs(Math.cos(a)), s = Math.abs(Math.sin(a)); return r / (c ** 4 + s ** 4) ** .25; }, st = [0, 1, 2, 3, 4].map(k => ({ at: k, pts: Array.from({ length: n }, (_, i) => [i, 0]) }));
  const hB = a => { const f = Math.max(0, Math.sin(a)) ** 14; return 1.45 * (1 - .8 * f) * (1 + .12 * Math.sin(a * 5 + 1)); }; b.loft(st, 0, G, 0, BERM, { axis: 'y', open: 1, crease: 1.1, rough: 1, warp: (i, k) => { const a = i / n * TAU, w = 1 + .025 * Math.sin(i * 2.9), r = sup(a, [5.55, 5.05, 4.65, 4.35, 4.15][k]) * (k < 2 ? w : 1), h = hB(a); return [Math.cos(a) * r, [0, .72, 1, .82, 0][k] * h, Math.sin(a) * r]; } });
  /* tin and boards hold the pit wall */
  for (let i = 0; i < 26; i++) { const a = (i + .5) / 26 * TAU, r = sup(a, 4.12), h = hB(a) * (.86 + .1 * Math.sin(i * 2.1)); if (Math.sin(a) > .9) continue; b.box(1.06, h, .07, Math.cos(a) * r, G + h / 2, Math.sin(a) * r, [RST, TN, LOG, RST2, LOG][i % 5], { ry: HP - a, bevel: 0 }); if (i % 2) b.cyl(.06, h + .3, Math.cos(a) * (r - .1), G + h / 2 + .1, Math.sin(a) * (r - .1), LOG, { seg: 5 }); }
  /* ramp */
  const A = .4, L = 9.4, k = 2.3; P(b, 0, 0, 0, () => { b.at(0, .5, -4.1, [-A, 0, 0], () => { for (const s of [-1, 1]) { b.box(.26, .34, L, s * .62, 0, L / 2, YLW, { bevel: .03 }); b.box(.12, .12, L, s * .62, .23, L / 2, STEEL, FLAT); } for (let i = 0; i < 9; i++) b.box(1.1, .12, .2, 0, -.05, .4 + i * 1.07, STEEL, FLAT);
      const add = b._add; b._add = function (g, col, x, y, z, sx, sy, sz, o) { return add.call(this, g, col, x * k, y * k + .72, z * k + 5.2, sx * k, sy * k, sz * k, o); }; delta(b, 0xd9d3c0); delete b._add; for (const z of [4.0, 6.0]) b.box(.8, .4, .3, 0, .4, z, 'd'); });
    for (const [t, w] of [[.42, 1.15], [.9, 1.6]]) { const y = .4 + Math.sin(A) * L * t, z = -4.1 + Math.cos(A) * L * t; for (const s of [-1, 1]) { rod(b, [s * .62, y, z], [s * w, 0, z + .5], .11, STEEL, 6); rod(b, [s * .62, y, z], [s * w, 0, z - .8], .08, STEEL, 6); } rod(b, [-w * .8, y * .45, z + .25], [w * .8, y * .45, z + .25], .07, STEEL, 5); } b.box(2.2, 1.5, .18, 0, .75, -4.0, 0x2c2723, { rx: -.3 }); b.at(0, .5 + Math.sin(A) * L, -4.1 + Math.cos(A) * L, 0, () => { for (const s of [-1, 1]) { b.cyl(.05, 1.6, s * .8, .5, -.1, LOG, { seg: 5 }); b.box(.05, .85, 1.0, s * .8, .85, -.62, 't', { ...CL, rough: 1, bevel: 0 }); } }); });
  /* loaded racks */
  for (const s of [-1, 1]) for (let j = 0; j < 2; j++) P(b, s * 2.75, -1.6 + j * 2.8, s * -.1, () => { for (const x of [-1.0, 1.0]) for (const z of [-.95, .95]) b.box(.1, z < 0 ? 1.0 : 2.0, .1, x, z < 0 ? .5 : 1.0, z, STEEL, FLAT); for (let i = 0; i < 3; i++) { b.at(0, .5 + i * .55, 0, [-.45, 0, 0], () => { for (const x of [-.35, .35]) b.box(.07, .07, 2.1, x, -.08, 0, STEEL, FLAT); b.at(0, .1, 0, 0, () => delta(b)); }); } });
  /* assembly shed cut into the bank, net over the fuel */
  P(b, -3.75, -4.35, .1, () => { mud(b, 3.4, 2.2, 1.9, MUD2, { par: 0, horn: 0 }); corr(b, 3.9, 2.8, 0, 2.18, .05, RST, { rx: .1 }); sail(b, [-1.6, 2.2, 1.3], [.6, 2.2, 1.35], [.7, 2.44, -1.2], [-1.6, 2.44, -1.2], ['t'], .0); b.box(1.7, 1.5, .08, .4, .75, 1.1, 'k', FLAT); b.box(1.5, .09, .06, .4, 1.4, 1.15, lamp(0xffd08a), FLAT); b.at(-1.45, .2, -1.0, 0, () => flue(b, 4, .24)); });
  sail(b, [2.4, G + 2.2, -2.9], [5.0, G + 2.0, -3.0], [5.2, G + 1.9, -5.2], [2.2, G + 2.4, -5.2], ['t', LIM, 't'], .3, '0123'); P(b, 3.7, -4.1, 0, () => { for (let i = 0; i < 5; i++) drum(b, -1.0 + i * .62, (i % 2) * .3, [RST, 0x3f6f80, OLV][i % 3]); }); P(b, -4.75, 4.6, 0, () => { scaff(b, .8, .8, 4.4, 3, STEEL, .05); for (const y of [3.6, 4.6]) b.at(0, y, 0, .6, () => { b.box(.05, .05, 1.8, 0, 0, .4, STEEL, FLAT); for (let k = 0; k < 6; k++) b.box(.9 - k * .1, .04, .04, 0, 0, -.35 + k * .3, STEEL, FLAT); }); }); P(b, 4.2, 4.85, 0, () => flag(b, 5.0, 1.5)); bulbs(b, [-4.4, G + 4.2, 4.3], [-1.3, G + 2.2, -3.2], .5);
  b.meta.h = 5;
}

/* ---------- propaganda tower ---------- */
function tower2(b, S) {
  /* scaffold hung with four great horns, a wall of mismatched screens and two long banners */
  pad(b, S, 8); const x = 1.35, z = -1.75; P(b, x, z, 0, () => {
    b.box(3.0, .5, 3.0, 0, .25, 0, 0x8b8172, { rough: 1 }); scaff(b, 2.3, 2.3, 7.4, 4, RST2, .09); mast(b, 11.2, .9, .5, 9, STEEL, .06); for (const y of [3.7, 7.4]) b.box(2.8, .1, 2.8, 0, y + .06, 0, LOG); for (let k = 0; k < 4; k++) { b.at(0, 9.9, 0, [0, k * HP, 0], () => b.at(0, 0, .55, [.12, 0, 0], () => speaker(b, 1.0, 1.5))); b.at(0, 8.35, 0, [0, k * HP + PI / 4, 0], () => b.at(0, 0, .45, [.1, 0, 0], () => speaker(b, .55, 1.0, 0xa9a79c))); } b.box(.9, .1, .9, 0, 11.2, 0, LOG); b.cyl(.05, 1.6, 0, 12, 0, STEEL, { seg: 5 }); b.box(.18, .18, .18, 0, 12.8, 0, lamp(0xff3020), FLAT);
    b.at(0, 3.85, 1.32, [.06, 0, 0], () => { b.box(3.0, 3.1, .16, 0, 1.6, -.06, 0x2b2724, FLAT); const T = [[-.95, .62, .9, .8], [.05, .55, .9, .66], [1.0, .68, .8, .9], [-.72, 1.62, 1.3, .98], [.72, 1.7, 1.36, 1.0], [-1.02, 2.6, .8, .7], [-.05, 2.62, .98, .76], [.98, 2.64, .84, .7]]; T.forEach(([px, y, w, h], i) => { b.box(w, h, .2, px, y, .06, 'k', { bevel: .03 }); b.box(w - .14, h - .14, .03, px, y, .165, [[0xf0a040, 0x7fd0e8, 0xf2e2b0, 0xe05a3a, 0xf0a040, 0x7fd0e8, 0xe05a3a, 0xf2e2b0][i], 0, 0, 0, .55, .3], FLAT); }); });
    b.at(0, 3.75, 1.3, 0, () => banner(b, 2.3, 3.0)); for (const k of [1, 3]) b.at(0, 7.2, 0, k * HP, () => { b.box(.12, .12, .8, 0, 0, 1.4, LOG, FLAT); b.at(0, 0, 1.42, 0, () => banner(b, 1.5, 4.6)); }); b.at(0, 0, -1.3, PI, () => ladder(b, 7.4, .5));
  });
  /* studio */
  P(b, -2.85, .6, .05, () => { const f = mud(b, 3.4, 3.6, 2.4, MUD, { beams: 6 }); f.at(0, -.6, 0, () => door(b, 0, .9, 1.45)); f.at(0, .75, 1.35, () => win(b, 0, 0, 1)); f.at(1, 0, 1.35, () => win(b, 0, 0, 3)); for (const q of [-.8, .8]) f.at(3, q, 1.35, () => win(b, 0, 0, 0)); b.at(-.2, 2.45, -.5, .7, () => dish(b, 1.35, .75, 0xe3e0d6)); b.at(.9, 2.45, 1.0, 0, () => { b.box(.7, .5, .6, 0, .28, 0, 0xb9b4a6); b.cyl(.2, .03, 0, .54, 0, 'k', { seg: 10 }); }); });
  /* outside-broadcast van */
  P(b, 2.75, 2.75, -HP - .2, () => { for (const s of [-1, 1]) for (const q of [-1.15, 1.1]) tyre(b, s * .62, .34, q, .34, .24); const c = (a, t) => [[-.7, a], [.7, a], [.66, t], [-.66, t]]; b.loft([{ at: -1.8, pts: c(.4, 1.78) }, { at: .9, pts: c(.4, 1.8) }, { at: 1.25, pts: c(.4, 1.25) }, { at: 1.85, pts: c(.4, .95) }], 0, 0, 0, 0xc9c3b2, { crease: .4, rough: .6 }); b.box(1.42, .3, 2.7, 0, 1.0, -.45, 't', { bevel: .02 }); b.box(1.1, .4, .05, 0, 1.52, 1.08, GL, { rx: -.6 }); for (const s of [-1, 1]) b.box(.04, .36, .6, s * .69, 1.46, .5, GL, FLAT); b.at(0, 1.8, -.8, .5, () => dish(b, .62, .9, 0xe3e0d6)); b.cyl(.05, 2.2, .4, 2.9, .2, STEEL, { seg: 5 }); });
  P(b, -3.2, 3.55, .1, () => { for (let i = 0; i < 2; i++) { b.box(2.2, .1, .4, 0, .42, i * .8 - .3, LOG); for (const s of [-1, 1]) b.box(.1, .4, .34, s * .9, .2, i * .8 - .3, LOG, FLAT); } }); P(b, -.35, 2.7, .3, () => { pallet(b, LIM, .5); b.at(1.3, 0, .1, .2, () => pallet(b, OCH, .7)); }); P(b, 3.9, .3, 0, () => genset(b, RST)); P(b, 4.1, -3.7, 0, () => { drum(b, 0, 0, RST); drum(b, .1, .64, 0x3f6f80); }); P(b, -3.5, -3.3, .3, () => { car(b, CARS[5], { up: 0 }); }); P(b, -1.0, -3.6, 0, () => palm(b, 3.3, -.3, .9));
  b.tube([[x - 1.2, G + .5, z + 1.0], [-.4, G + .06, .6], [-1.1, G + .5, .4]], .05, 'k', { seg: 5 }); bulbs(b, [x - 1.2, G + 3.8, z + 1.2], [-3.9, G + 2.9, 2.2], .5); bulbs(b, [x + 1.2, G + 3.8, z + 1.2], [2.9, G + 2.9, 2.2], .3); b.meta.h = 11;
}

/* ---------- guns ---------- */
const gunner = (b, h, r) => crewRider(b, 'a_militia', 0, 0, 0, h, r, { seat: .62, back: -.02, lean: .06 });
function nest(b, S) {
  /* twin machine gun behind welded plate, tyres and a car door for cover, a cloth for shade */
  pad(b, S, 9); b.cyl(1.35, .05, 0, G + .02, .1, SOIL2, { seg: 16 }); P(b, 0, 0, 0, () => bagRing(b, 1.6, -PI + .75, PI - .75, 4)); for (const [a, k] of [[.78, 3], [-.78, 3], [1.75, 2], [-1.75, 2]]) P(b, Math.sin(a) * 1.72, Math.cos(a) * 1.72, a, () => tires(b, k, .27)); P(b, 0, 1.72, 0, () => { b.box(1.25, .8, .08, 0, .42, 0, 't', { rx: -.16, surf: 'steel' }); b.box(.9, .3, .05, 0, .6, .05, 'k', { rx: -.16, bevel: 0 }); });
  sail(b, [-1.45, G + 1.95, -.35], [1.45, G + 1.85, -.4], [1.5, G + 2.35, -1.75], [-1.5, G + 2.45, -1.75], ['t', LIM, 't', LIM, 't'], .18, '0123'); P(b, -1.05, -1.15, .3, () => { b.box(.7, .3, .4, 0, .15, 0, OD); b.box(.7, .3, .4, .06, .45, .03, 0x5d6a42, { ry: .2 }); }); P(b, 1.1, -1.2, 0, () => { b.box(.32, .32, .5, 0, .16, 0, 0x5d6a42); b.box(.32, .32, .5, .06, .48, 0, OD, { ry: .2 }); });
  b.part('turret', [0, .2, 0]); b.cyl(.46, .1, 0, .2, 0, 'd', { seg: 12 }); for (let k = 0; k < 3; k++) rod(b, [0, .65, 0], [Math.sin(k * TAU / 3) * .8, .14, Math.cos(k * TAU / 3 + PI) * .8], .05, 'd', 5); b.cyl(.1, .7, 0, .55, 0, 'd', { seg: 8 }); b.box(.56, .12, .34, 0, .78, 0, 'm'); for (const s of [-1, 1]) { b.box(.07, .32, .32, s * .3, .88, 0, 'm'); b.box(.46, .8, .06, s * .62, 1.05, .34, RST, { ry: s * .35, bevel: .012 }); b.box(.3, .16, .07, s * .62, 1.24, .35, 'k', { ry: s * .35, bevel: 0 }); } b.box(.4, .34, .06, 0, .56, .42, STEEL, FLAT);
  b.box(.36, .07, .36, 0, .52, -.72, 'k'); rod(b, [0, .5, -.7], [0, .5, -.1], .045, 'd', 5); b.at(0, 0, -.72, 0, () => gunner(b, [.16, .84, .42], [.16, .04, .48]));
  b.part('barrel', [0, .94, 0], 'turret'); b.box(.6, .08, .5, 0, .9, -.05, 'm'); for (const s of [-1, 1]) { b.box(.14, .18, .84, s * .18, .96, -.05, 'k'); b.lathe([[.045, 0], [.045, .3], [.075, .32], [.075, .85], [.045, .87], [.04, 1.45], [.075, 1.48], [.088, 1.7], [.04, 1.7]], s * .18, .96, .33, 'k', { seg: 8, metal: .7, rough: .45 }); for (let k = 0; k < 5; k++) b.cyl(.085, .025, s * .18, .96, .7 + k * .1, STEEL, { rx: HP, seg: 8 }); b.box(.24, .3, .38, s * .42, .88, .02, OD); rod(b, [s * .18, .96, -.45], [s * .2, 1.04, -.62], .022, 'k', 4); } b.torus(.13, .016, 0, 1.26, .25, 'm', { seg: 10 });
  b.meta.muzzle = [.18, .96, 2.04]; b.meta.muzzle2 = [-.18, .96, 2.04]; b.meta.recoil = .08; b.meta.h = 2.5;
}
function flak(b, S) {
  /* four-barrelled gun on its road carriage, dug in behind an earth ring with a row of drums */
  pad(b, S, 10); b.lathe([[1.2, 0], [1.28, .5], [1.45, .74], [1.64, .66], [1.93, 0]], 0, G, 0, BERM, { axis: 'y', seg: 20, rough: 1, crease: 1 }); b.cyl(1.24, .04, 0, G + .02, 0, SOIL2, { seg: 18 }); P(b, 0, 0, 0, () => { bagRing(b, 1.48, -1.0, 1.0, 1, .7); bagRing(b, 1.48, PI - .9, PI + .9, 1, .7); }); for (const s of [-1, 1]) P(b, s * 1.55, 0, 0, () => { for (let k = -1; k <= 1; k++) b.at(-Math.abs(k) * s * .22, 0, k * .62, 0, () => { b.cyl(.27, .95, 0, .5, 0, k ? RST : 't', { seg: 10, surf: false }); b.cyl(.285, .05, 0, .66, 0, STEEL, { seg: 10 }); b.cyl(.24, .03, 0, .98, 0, SOIL, { seg: 10 }); }); }); P(b, 0, -1.72, 0, () => { b.cyl(.05, 2.7, -.75, 1.35, 0, LOG, { seg: 5 }); b.cyl(.05, 2.6, .75, 1.3, 0, LOG, { seg: 5 }); b.at(0, 2.5, -.1, 0, () => banner(b, 1.45, 1.25)); });
  b.part('turret', [0, .2, 0]); for (const r of [0, HP]) b.box(2.1, .12, .18, 0, .24, 0, 'd', { ry: r + .78 }); for (let k = 0; k < 4; k++) b.cyl(.15, .07, Math.sin(k * HP + .78) * 1.0, .17, Math.cos(k * HP + .78) * 1.0, 'm', { seg: 8 }); b.lathe([[.001, 0], [.56, 0], [.56, .12], [.34, .2], [.001, .2]], 0, .28, 0, 'd', { axis: 'y', seg: 14 }); for (const s of [-1, 1]) { b.ext([[-.42, .44], [.36, .44], [.13, 1.16], [-.13, 1.16]], .08, s * .36, 0, 0, OLV, FLAT); b.box(.32, .06, .32, s * .66, .55, -.5, 'k'); b.box(.32, .36, .06, s * .66, .74, -.68, 'k'); rod(b, [s * .66, .52, -.5], [s * .3, .4, -.2], .035, 'd', 4); } b.at(-.66, .05, -.5, 0, () => gunner(b, [.16, .84, .42], [.16, .04, .48])); b.box(.54, .05, .44, 0, 1.36, -.12, 't'); b.box(.14, .24, .18, 0, 1.24, -.12, 'm');
  const E = .92; b.part('barrel', [0, 1.02, 0], 'turret'); b.at(0, 1.02, 0, [-E, 0, 0], () => { b.box(.76, .14, .7, 0, 0, -.1, 'm'); b.cyl(.07, .86, 0, 0, 0, 'm', { rz: HP, seg: 8 }); for (const s of [-1, 1]) { for (const y of [-.13, .13]) { b.box(.12, .16, .74, s * .23, y, -.1, 'k'); b.lathe([[.05, 0], [.05, 1.4], [.038, 1.42], [.038, 1.72], [.062, 1.75], [.1, 1.96], [.05, 1.96]], s * .23, y, .22, 'k', { seg: 8, metal: .7, rough: .45 }); } b.box(.28, .46, .4, s * .54, 0, -.02, OD); b.box(.24, .06, .34, s * .54, .26, -.02, 't'); } b.torus(.16, .016, 0, .4, .3, 'm', { seg: 10 }); });
  const m = s => [s * .23, 1.02 + Math.sin(E) * 2.18, Math.cos(E) * 2.18]; b.meta.muzzle = m(1); b.meta.muzzle2 = m(-1); b.meta.recoil = .08; b.meta.h = 2.7;
}

/* ---------- strong points ---------- */
function dugout(b, S) {
  /* log and earth roof over a firing slit, a car bonnet and bags on top */
  pad(b, S, 11); P(b, 0, 0, 0, () => {
    const st = [0, 1, 2, 3, 4].map(k => ({ at: k, pts: Array.from({ length: 20 }, (_, i) => [i, 0]) })); b.loft(st, 0, 0, 0, BERM, { axis: 'y', crease: 1.1, rough: 1, warp: (i, k) => { if (k > 4) k = 4; const a = i / 20 * TAU, q = Math.max(0, Math.sin(a)) ** 6, r = [1.95, 1.7, 1.35, .8, .01][k] * (1 + .04 * Math.sin(i * 2.7)), z = Math.sin(a) * r; return [Math.cos(a) * r * 1.0, [0, .55, .98, 1.18, 1.22][k] - (k === 1 ? q * .1 : 0), Math.min(z, .95 - k * .02) - .02]; } });
    b.box(2.6, 1.02, .5, 0, .5, .86, 'k', FLAT); for (const y of [.12, .32]) b.cyl(.13, 2.9, 0, y, 1.14, LOG, { rz: HP, seg: 7 }); for (const y of [.9, 1.1]) b.cyl(.14, 3.1, 0, y, 1.12, LOG, { rz: HP, seg: 7 }); for (const x of [-1.35, -.45, .45, 1.35]) b.box(.18, 1.0, .2, x, .52, 1.12, LOG, FLAT); for (const x of [-.9, 0, .9]) { b.box(.12, .12, .5, x, .6, 1.1, 'k'); b.cyl(.04, .7, x, .62, 1.55, 'k', { rx: HP, seg: 6 }); } for (const s of [-1, 1]) b.at(s * 1.42, 0, 1.35, s * .7, () => bagWall(b, 1.0, 4)); b.at(0, 0, 1.62, 0, () => bagWall(b, 1.7, 1));
    for (let i = -3; i <= 3; i++) b.cyl(.09, 1.9, i * .4, 1.16 - Math.abs(i) * .035, .1, i % 2 ? LOG : WOOD, { rx: HP, seg: 6 }); b.at(-.1, 1.28, -.05, .12, () => sail(b, [-1.0, 0, .75], [.9, .0, .8], [.85, .06, -.75], [-.95, .04, -.75], ['t'], -.05)); b.at(0, 1.22, .72, 0, () => bagWall(b, 2.5, 2)); b.at(1.0, 1.02, -.7, 0, () => { b.cyl(.09, .8, 0, .4, 0, 0x2c2723, { seg: 7 }); b.cyl(.15, .06, 0, .84, 0, STEEL, { seg: 7 }); }); b.at(-1.1, 1.05, -.6, 0, () => b.torus(.28, .13, 0, .1, 0, 'k', { rx: HP, seg: 10 })); }); whip(b, .5, G + 1.2, -.9, 1.5); b.meta.h = 1.8;
}
function lookout(b, S) {
  /* crow's nest of sandbags on crooked poles */
  pad(b, S, 12); P(b, 0, 0, 0, () => { scaff(b, 1.9, 1.9, 4.7, 3, LOG, .085); b.box(2.5, .12, 2.5, 0, 4.72, 0, LOG); for (let i = 0; i < 5; i++) b.box(.42, .06, 2.7, -1.0 + i * .5, 4.8, (i % 2) * .08 - .04, i % 2 ? WOOD : LOG, FLAT); b.at(0, 4.82, 0, 0, () => { for (let k = 0; k < 4; k++) b.at(Math.sin(k * HP) * 1.08, 0, Math.cos(k * HP) * 1.08, k * HP, () => bagWall(b, 2.1, k === 2 ? 2 : 4)); for (const x of [-1, 1]) for (const z of [-1, 1]) rod(b, [x * .95, 0, z * .95], [x * .95, 1.75 + (z < 0) * .3, z * .95], .06, LOG, 5); corr(b, 2.7, 2.7, 0, 1.98, 0, RST, { rx: .11 }); b.at(-.3, 2.06, -.1, [.11, 0, 0], () => sail(b, [-.8, 0, .9], [.9, 0, .95], [.85, .02, -.9], [-.85, .02, -.9], ['t'], -.04)); b.cyl(.05, 1.1, .3, .95, 1.2, 'k', { rx: HP, seg: 6 }); b.box(.12, .16, .6, .3, .95, .7, 'k'); b.at(-.55, .9, .95, 0, () => { b.cyl(.16, .3, 0, 0, 0, STEEL, { rx: HP, seg: 10 }); b.cyl(.13, .02, 0, 0, .16, lamp(0xfff0c8), { rx: HP, seg: 10 }); }); });
    b.at(0, 4.55, 1.06, [.05, 0, 0], () => banner(b, 1.35, 2.5)); b.at(1.1, 0, .0, HP, () => ladder(b, 4.9, .5)); }); P(b, -1.35, 1.35, 0, () => tires(b, 3, .3)); P(b, 1.4, -1.35, 0, () => { drum(b, 0, 0, RST); drum(b, -.62, .05, 0x3f6f80); }); P(b, -1.45, -1.2, .8, () => bagWall(b, 1.0, 3)); P(b, 1.25, 1.55, -.5, () => bagWall(b, 1.0, 2)); b.meta.h = 6.6;
}
function traps(b) {
  /* hedgehogs welded from rail, rags tied on; tyres and a lump of concrete between */
  const rail = (a, c, col) => { bar(b, a, c, .2, .07, col); bar(b, a, c, .07, .2, col); }; const hog = (x, z, r, s, col, rag) => b.at(x, 0, z, r, () => { const c = s * .58, h = s * .5; for (let k = 0; k < 3; k++) { const a = k * TAU / 3; rail([Math.cos(a) * c, .04, Math.sin(a) * c], [-Math.cos(a) * c, h * 2, -Math.sin(a) * c], col); } b.box(.34, .34, .34, 0, h, 0, STEEL, { ry: .5 }); b.at(-c, h * 2 - .05, 0, 0, () => b.box(.05, .42, .5, -.06, -.22, 0, rag, { ...CL, rough: 1, rz: .15, bevel: 0 })); });
  hog(-1.0, .85, .3, 1.35, RST2, 't'); hog(1.05, .95, 1.2, 1.2, 0x84583c, LIM); hog(1.0, -1.0, 2.2, 1.35, RST2, 't'); hog(-1.0, -.95, 1.0, 1.15, 0x84583c, LIM); b.at(1.5, 0, .1, .3, () => { b.torus(.3, .13, 0, .14, 0, 'k', { rx: HP, seg: 10 }); b.torus(.3, .13, .05, .38, .03, 'k', { rx: HP, seg: 10 }); }); b.at(.05, 0, .05, .4, () => { b.loft([{ at: 0, pts: rect(.8, .8) }, { at: .75, pts: rect(.34, .34) }], 0, 0, 0, 0x9b9588, { axis: 'y', crease: .3, surf: 'concrete' }); b.torus(.12, .025, 0, .78, 0, 'm', { ry: .4, seg: 8 }); }); b.at(.25, 0, 1.6, 0, () => b.torus(.3, .13, 0, .14, 0, 'k', { rx: HP, seg: 10 })); b.meta.h = 1.3;
}

export const ASHFALL = { slab: false, hq, barracks, factory, depot, tech, market, super: foundry, intel: tower2, turret: nest, aa: flak, bunker: dugout, tower: lookout, traps };
