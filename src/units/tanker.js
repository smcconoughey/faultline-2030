/* KC-46A on the 767-200 airframe, in metres off photographs taken beside it: round nose, low wing with two big fans,
   refuelling pods under the outer wing, the boom folded up under the tail with its little H tail behind the cone.
   s runs back from the nose, C is the height of the fuselage's middle. */
import { HP, PI } from '../util.js';
import { S } from '../kit.js';
import { PLANE, foil, fin, fus, spl, mix, naca } from './air.js';
import { fan } from './powers_models.js';
import { grow } from './east_kit.js';

const K = .31, C = 3, Z0 = 24.5, paint = (hex, metal = .15, rough = .55) => [hex, 0, 0, metal, 0, rough];
const G = paint(0x737c82), G2 = paint(0x5f686e), G3 = paint(0x474f55), D = paint(0x24282b, .2, .6), SEAM = paint(0x626b71), YL = paint(0xc49a2a, .05), NZ = [0x3e4246, 0, 0, .85, 0, .4];
const RED = [0xff2a18, 0, 0, 0, .8, .4], GRN = [0x20e050, 0, 0, 0, .8, .4];
/* [s, width, bottom, top, exponent] */
const HULL = [[0, .3, -1.12, -.82, 2], [.35, 1.4, -1.78, -.2, 2], [1, 2.4, -2.14, .4, 2], [2, 3.34, -2.43, 1.04, 2], [3.2, 4.08, -2.6, 1.86, 2.05], [4.6, 4.62, -2.68, 2.4, 2.1], [6.5, 4.95, -2.7, 2.65, 2.1], [8.5, 5.03, -2.7, 2.7, 2.1], [31, 5.03, -2.7, 2.7, 2.1], [34, 4.9, -2.48, 2.7, 2.1], [37, 4.45, -1.84, 2.7, 2.1], [40, 3.65, -.9, 2.64, 2.05], [43, 2.6, .14, 2.5, 2], [45.5, 1.6, .96, 2.3, 2], [47, .74, 1.42, 2.06, 2], [47.24, .46, 1.52, 1.96, 2]];
const F = spl(HULL.map(([s, w, p, q, e]) => [Z0 - s, w, C + p, C + q, e]));
const row = s => { const z = Z0 - s; let i = 0; while (i < F.length - 2 && F[i + 1][0] > z) i++; const a = F[i], c = F[i + 1], t = Math.min(1, Math.max(0, (z - a[0]) / (c[0] - a[0]))); return a.map((v, k) => v + (c[k] - v) * t); };
/* point on the skin at s and section angle a (0 its left side, HP on top), d proud of it */
const on = (s, a, d = 0) => { const [, w, p, q, e] = row(s), c = Math.cos(a), n = Math.sin(a); return [Math.sign(c) * Math.abs(c) ** (2 / e) * (w / 2 + d), (p + q) / 2 + Math.sign(n) * Math.abs(n) ** (2 / e) * ((q - p) / 2 + d)]; };
/* angle at which the skin is y above the middle line */
const at = (s, y) => { const [, , p, q, e] = row(s), v = Math.max(-1, Math.min(1, (C + y - (p + q) / 2) / ((q - p) / 2))); return Math.asin(Math.sign(v) * Math.abs(v) ** (e / 2)); };
/* coat of paint from s0 to s1 between angles f(s) */
const coat = (b, s0, s1, f, col, d = .02, n = 5, m = 12) => b.loft(Array.from({ length: n + 1 }, (_, i) => { const s = s0 + (s1 - s0) * i / n, [a, c] = f(s); return { at: Z0 - s, pts: Array.from({ length: m + 1 }, (_, j) => on(s, a + (c - a) * j / m, d)) }; }), 0, 0, 0, col, { crease: 1.1 });
const sided = (k, a, c) => k > 0 ? [a, c] : [PI - c, PI - a];
const ring = (b, s, col = SEAM, w = .025, a0 = -1.2) => coat(b, s - w, s + w, () => [a0, PI - a0], col, .012, 1, 24);
/* outline of a door between heights y0 and y1 */
const door = (b, k, s0, s1, y0, y1, col = SEAM, w = .035) => {
  for (const y of [y0, y1]) coat(b, s0, s1, s => sided(k, at(s, y - w), at(s, y + w)), col, .014, 2, 1);
  for (const s of [s0, s1]) coat(b, s - w, s + w, () => sided(k, at(s, y0), at(s, y1)), col, .014, 1, 8);
};
/* wing: 767 planform, straight trailing edge as far as the engine */
const W = x => { const a = Math.abs(x), s = 14.2 + .6745 * a, e = a < 8 ? 26.1 + (a - 2.5) * .055 : 26.4 + (a - 8) * .385; return { x, y: C - 1.72 + (a - 2.5) * .105 + .0019 * a * a, z: Z0 - s, c: e - s, t: .145 - .0019 * a }; };
const Tp = x => { const a = Math.abs(x); return { x, y: C + .72 + a * .12, z: Z0 - 39.3 - a * .75, c: 6.0 - a * .43, t: .095 }; };
const run = (b, x0, x1, r, col, n = 4) => foil(b, Array.from({ length: n + 1 }, (_, i) => W(x0 + (x1 - x0) * i / n)), col, { r });
const lift = (q, d = .006) => ({ ...q, t: q.t + d });
const TILT = .3, PV = [0, C - 1.98, Z0 - 37.5]; // the boom folded away, and its hinge

PLANE.kc46 = b => {
  b.grime = -9;
  b.loft(F.map(q => fus(...q, 0, 28)), 0, 0, 0, G, { crease: 1.1 });
  /* flight deck: two windscreens and two panes a side, dark round the frames */
  const sill = s => .62 + .05 * (s - 1.6), lid = s => Math.min(1.62, .84 + (s - 1.7) * .9);
  coat(b, 1.62, 2.72, s => [at(s, sill(s) - .08), PI - at(s, sill(s) - .08)], G3, .012, 5, 20);
  coat(b, 1.72, 2.62, s => [at(s, sill(s)), PI - at(s, sill(s))], 'g', .03, 5, 20);
  b.sym(k => { coat(b, 2.55, 3.95, s => sided(k, at(s, sill(s) - .06), at(s, 1.66)), G3, .012, 5, 6); coat(b, 2.72, 3.85, s => sided(k, at(s, sill(s)), at(s, Math.min(1.58, 1.62 - (s - 3.2) * .5))), 'g', .03, 5, 6); for (const s of [2.67, 3.24]) coat(b, s - .045, s + .045, () => sided(k, at(s, .6), at(s, 1.64)), G, .05, 1, 5); });
  coat(b, 1.68, 2.66, () => [HP - .035, HP + .035], G, .05, 4, 1);
  /* radome seam, frames, doors: the crew's, the big cargo door on the left, the ones at the back */
  coat(b, .02, .98, () => [-PI, PI - .001], G2, .008, 4, 28); for (const s of [7.6, 13.4, 28.6, 36.2, 42.6]) ring(b, s); door(b, 1, 5.5, 6.55, -.75, 1.12); door(b, -1, 5.5, 6.55, -.75, 1.12); door(b, 1, 9.0, 12.5, -.7, 2.05); b.sym(k => { door(b, k, 33.9, 34.9, -.7, 1.1); door(b, k, 36.7, 37.9, -.1, .75, SEAM, .03); });
  coat(b, 3.95, 6.4, () => [HP - .1, HP + .1], G3, .014, 3, 2); coat(b, 6.6, 7.35, () => [HP - .2, HP + .2], D, .018, 2, 3); for (const e of [1, -1]) coat(b, 6.5, 8.4, () => [HP + e * .3 - .012, HP + e * .3 + .012], YL, .02, 2, 1);
  /* aerials and the satellite humps along the back */
  for (const [s, w, l, h] of [[10.4, .9, 1.9, .34], [30.6, .8, 2.0, .3]]) b.loft(spl([[l, .1, 0, .1], [l * .7, w * .8, -.05, h * .8], [0, w, -.05, h], [-l * .8, w * .7, -.05, h * .6], [-l * 1.2, .1, 0, .08]]).map(([z, u, p, q]) => fus(Z0 - s + z, u, C + 2.62 + p, C + 2.66 + q, 2, 0, 12)), 0, 0, 0, G2, { crease: 1.1 });
  for (const [s, y] of [[8.4, 1], [14.6, 1], [26.4, 1], [9.4, -1], [30.4, -1]]) b.box(.07, .5, .55, 0, C + y * 2.88, Z0 - s, G2, { rx: y * -.35, bevel: 0 }); b.box(.2, .12, .34, 0, C + 2.76, Z0 - 21, RED); b.box(.2, .12, .34, 0, C - 3.36, Z0 - 21.5, RED);
  /* belly: wing fairing, yellow line and the two rows of lamps a receiver steers by, drogue bay */
  b.loft(spl([[-12.6, .8, -2.72, -1.9, 2.4], [-14.6, 4.6, -3.0, -1.0, 2.6], [-17.5, 5.7, -3.2, -.7, 2.8], [-24.5, 5.7, -3.2, -.7, 2.8], [-27.6, 4.5, -3.0, -1.1, 2.6], [-29.8, .9, -2.72, -1.9, 2.4]]).map(([z, w, p, q, e]) => fus(Z0 + z, w, C + p, C + q, e, 0, 22)), 0, 0, 0, G, { crease: 1.1 });
  coat(b, 5, 12.4, () => [-HP - .055, -HP + .055], D, .016, 3, 2); coat(b, 5, 12.4, () => [-HP - .03, -HP + .03], YL, .024, 3, 1); b.sym(k => { b.box(.24, .06, 4.6, k * 1.05, C - 2.5, Z0 - 9.2, D, { rz: k * .42, bevel: 0 }); for (let i = 0; i < 7; i++) b.box(.16, .03, .3, k * 1.06, C - 2.54, Z0 - 7.4 - i * .6, [i === 3 ? 0x60e070 : i < 3 ? 0xe0c040 : 0xe05030, 0, 0, 0, .5, .4], { rz: k * .42, bevel: 0 }); });
  b.loft(spl([[2.0, .2, -2.75, -2.6], [1.3, 1.1, -3.04, -2.5], [-1.0, 1.1, -3.04, -2.5], [-2.0, .2, -2.72, -2.5]]).map(([z, w, p, q]) => fus(Z0 - 31.8 + z, w, C + p, C + q, 2.6, 0, 14)), 0, 0, 0, G2, { crease: 1 }); b.cyl(.3, .1, 0, C - 2.78, Z0 - 33.4, 'k', { rx: HP, seg: 12 });
  /* cameras of the boom operator, who sits up front */
  b.loft(spl([[1.1, .1, -.1, 0], [.5, .8, -.36, .1], [-.5, .8, -.36, .1], [-1.0, .1, -.1, .1]]).map(([z, w, p, q]) => fus(Z0 - 35.3 + z, w, C - 2.22 + p, C - 2.1 + q, 2.4, 0, 12)), 0, 0, 0, G3, { crease: 1 });
  b.sym(k => {
    /* wing in its pieces: slats, box, flaps, ailerons; tip in the side's colour */
    run(b, 0, k * 23.1, [.085, .7], G, 8); run(b, 0, k * 23.1, [0, .08], G2, 8); run(b, 0, k * 2.4, [.7, 1], G, 1); run(b, k * 2.5, k * 7.0, [.71, 1], G2, 3); run(b, k * 7.05, k * 8.9, [.715, 1], G3, 2); run(b, k * 8.95, k * 17.4, [.72, 1], G2, 4); run(b, k * 17.5, k * 22.4, [.72, 1], G3, 2); run(b, k * 22.4, k * 23.1, [.7, 1], G, 1);
    const T = W(k * 23.1), E = { ...W(k * 23.78), c: 1.5, t: .07 }; E.z -= .55; foil(b, [W(k * 21.2), T].map(q => lift(q, .012)), 't', { r: [.02, .7] }); foil(b, [T, E], 't'); b.box(.14, .12, .34, k * 23.7, E.y, E.z - .3, k > 0 ? RED : GRN);
    /* spoilers and walkway line on top */
    for (const [x0, x1] of [[3.6, 6.6], [9.4, 12.4], [12.6, 15.6]]) foil(b, [lift(W(k * x0)), lift(W(k * x1))], G2, { r: [.58, .69] }); foil(b, [lift(W(k * 3), .004), lift(W(k * 20.5), .004)], G3, { r: [.17, .178] });
    for (const x of [5.0, 10.9, 14.9]) { const w = W(k * x), r = x < 6 ? .42 : .34; b.lathe([[.001, 2.0], [r * .7, 1.2], [r, 0], [r * .9, -1.3], [.001, -2.9]].reverse(), w.x, w.y - r * .9, w.z - w.c + 1.5, G2, { seg: 10, crease: 1.1 }); }
    /* engine: long fan cowl, bright core, its pylon and the strakes */
    const e = W(k * 7.92), y = e.y - 1.86, z = Z0 - 15.0; fan(b, k * 7.92, y, z, 1.4, 6.0, G, .56); b.lathe([[1.462, -1.05], [1.462, -.95]], k * 7.92, y, z, SEAM, { seg: 20 }); b.lathe([[1.36, -3.82], [1.4, -3.6], [1.36, -3.6]], k * 7.92, y, z, SEAM, { seg: 20 });
    b.ext([[z - 1.6, y + 1.36], [z - 3.6, y + 1.86], [e.z - .6, e.y + .22], [e.z - 4.6, e.y - .16], [z - 7.4, y + .95], [z - 5.8, y + .6]], .42, k * 7.92, 0, 0, G, { bevel: .08 }); for (const q of [1, -1]) b.box(.05, .55, 1.0, k * 7.92 + q * 1.22, y + .92, z - 1.5, G2, { rz: -q * .9, bevel: 0 });
    /* pod with its hose, a small windmill at the nose */
    const p = W(k * 16.9), py = p.y - 1.02, pz = p.z - .35; b.lathe([[.001, 2.0], [.2, 1.86], [.36, 1.2], [.4, .2], [.4, -1.9], [.33, -2.7], [.27, -2.75]].reverse(), p.x, py, pz, G, { seg: 16, crease: 1 }); b.cyl(.25, .06, p.x, py, pz - 2.74, 'k', { rx: HP, seg: 14 }); b.lathe([[.41, -1.95], [.41, -2.2]].reverse(), p.x, py, pz, D, { seg: 16 }); for (const a of [.4, .4 + HP]) b.box(.72, .07, .06, p.x, py, pz + 1.9, 'm', { rz: a, bevel: 0 });
    b.ext([[pz + .9, py + .3], [p.z - .3, p.y + .02], [p.z - 2.2, p.y - .08], [pz - 1.9, py + .34]], .2, p.x, 0, 0, G, { bevel: .04 });
    /* tailplane */
    foil(b, [.6, 3, 6, 9.0].map(x => Tp(k * x)), G, { r: [.07, .7] }); foil(b, [.6, 9.0].map(x => Tp(k * x)), G2, { r: [0, .065] }); foil(b, [Tp(k * 1.5), Tp(k * 8.6)], G3, { r: [.715, 1] }); foil(b, [Tp(k * .6), Tp(k * 1.45)], G, { r: [.7, 1] }); foil(b, [Tp(k * 8.62), Tp(k * 9.0)], G, { r: [.7, 1] }); foil(b, [Tp(k * 9.0), { ...Tp(k * 9.31), c: 1.5, z: Tp(9.31).z - .4, t: .06 }], G);
  });
  /* fin with its fillet, rudder, and a band in the side's colour near the top */
  const R = { y: C + 2.2, x: 0, z: Z0 - 36.9, c: 8.5, t: .105 }, T = { y: C + 11.05, x: 0, z: Z0 - 45.4, c: 2.95, t: .09 }, M = u => mix(R, T, u);
  fin(b, [R, M(.8)], G, { r: [.05, .69] }); fin(b, [R, M(.8)], G2, { r: [0, .045] }); fin(b, [R, M(.8)], G2, { r: [.7, 1] }); fin(b, [M(.8), M(.965)], 't'); fin(b, [M(.965), { ...M(1), z: M(1).z - .25, c: 2.5, t: .05 }], G3); fin(b, [M(.46), M(.462)].map(q => lift(q, .004)), G3, { r: [.7, .99] });
  b.loft([{ at: C + 2.4, pts: naca(Z0 - 33.6, 6, .04, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }, { at: C + 4.1, pts: naca(Z0 - 38.2, 2, .1, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }], 0, 0, 0, G, { axis: 'y', crease: 1.1 });
  b.cyl(.2, .08, 0, C + 1.74, Z0 - 47.24, 'k', { rx: HP, seg: 12 }); b.box(.14, .14, .2, 0, C + 2.12, Z0 - 47, [0xfff2c0, 0, 0, 0, 1, .3]);
  /* hinge fairing, then the boom: a flattened tube with its flying tail, and the tube that runs out of it */
  b.loft(spl([[3.2, .3, -.3, .2], [1.6, 1.3, -.52, .3], [-.6, 1.3, -.46, .4], [-2.4, .5, .1, .7]]).map(([z, w, p, q]) => fus(PV[2] + z, w, PV[1] + p, PV[1] + q, 2.4, 0, 16)), 0, 0, 0, G2, { crease: 1 });
  const tilt = { warp: (x, y, z) => { const c = Math.cos(TILT), n = Math.sin(TILT); return [x, PV[1] + y * c - z * n, PV[2] + y * n + z * c]; } }, tube = (rows, col, n = 14) => b.loft(rows.map(([z, w, h]) => ({ at: -z, pts: S.sup(w, h, 2.2, 0, 0, n) })), 0, 0, 0, col, { crease: 1, ...tilt });
  b.part('boom', PV); tube([[-.4, .3, .4], [.2, .62, .8], [2.2, .56, .84], [9.4, .5, .72], [11.4, .44, .56], [11.7, .36, .4]], G); tube([[3.4, .6, .87], [3.9, .6, .87]], D); tube([[7.6, .56, .8], [7.75, .56, .8]], YL);
  const wing2 = (x, s) => ({ at: x, pts: naca(-s, 1.35, .13, .1) }); b.loft([wing2(-1.75, 9.75), wing2(0, 9.55), wing2(1.75, 9.75)], 0, 0, 0, G2, { axis: 'x', crease: 1.1, ...tilt });
  b.sym(k => { const f = (y, s, c) => ({ at: y, pts: naca(-s, c, .1).map(q => [k * 1.78 + q[1], q[0]]) }); b.loft([f(-.95, 9.95, 1.0), f(.1, 9.6, 1.6), f(1.15, 9.9, 1.15)], 0, 0, 0, G3, { axis: 'y', crease: 1.1, ...tilt }); });
  b.part('boomtube', PV, 'boom'); tube([[5.2, .2, .2], [12.4, .2, .2]], G2); for (const [a, c] of [[6.0, 0x3f9f4a], [7.4, YL], [8.8, 0xc4632a]]) tube([[a, .225, .225], [a + 1.3, .225, .225]], Array.isArray(c) ? c : paint(c, .05), 10); tube([[12.3, .24, .24], [12.5, .36, .36], [12.9, .32, .32], [13.0, .16, .16]], NZ);
  b.part('body'); b.meta.mh = 9; grow(b, K);
  const w = W(16.9), q = v => v.map(p => +(p * K).toFixed(3)); b.meta.pods = [q([w.x, w.y - 1.02, w.z - 3.1]), q([-w.x, w.y - 1.02, w.z - 3.1])]; b.meta.boom = { at: q(PV), tilt: TILT, long: +(13 * K).toFixed(3) };
};
