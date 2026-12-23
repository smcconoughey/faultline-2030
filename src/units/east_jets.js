/* Fighters of China, Russia and North Korea, in metres. Stations are metres back from the radome tip, read off three-view drawings
   and photographs taken from above; heights count from the wing plane. grow() sets the size at the end. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { JET, foil as foil0, fin as fin0, fus, missile, spl, lens, mix } from './air.js';
import { chunk, plate, flat, grow, S2 } from './east_kit.js';

const TAU = PI * 2, Y = 1.55, JK = .54, N = 28;
export const met = (hex, m = .3, r = .52) => [hex, 0, 0, m, 0, r, 0];
/* wings, fins and radomes have smooth skins: no plates or louvres on them */
const bare = c => c === 't' ? [0xffffff, 1, 0, .2, 0, .5, -1] : c === 'p' ? [0xffffff, 0, 1, .15, 0, .62, -1] : Array.isArray(c) ? [...c.slice(0, 6), -1] : c;
const foil = (b, R, c, o) => foil0(b, R, bare(c), o), fin = (b, R, c, o) => fin0(b, R, bare(c), o);
const NZ = met(0x5c5f60, .8, .42);
export const NZ2 = met(0x2a2c2e, .8, .45), WH = met(0xd8dde2, .2, .5), RED = [0xff2a18, 0, 0, 0, .8, .4], GRN = [0x20e050, 0, 0, 0, .8, .4], GLASS = [0x35434b, 0, 0, .95, 0, .09], EYE = [0x1c2226, 0, 0, .8, 0, .12];

/* value at s of keys [[s, v]…]: straight for plan outlines, eased for heights */
const lin = (K, s) => { if (s <= K[0][0]) return K[0][1]; for (let i = 1; i < K.length; i++) if (s <= K[i][0]) { const [a, p] = K[i - 1], [c, q] = K[i]; return p + (q - p) * (s - a) / (c - a); } return K.at(-1)[1]; };
/* body from keyed curves: w half width, u and l height above and below the widest line, c its height, e / f roundness above and below */
export const hull = (z0, o) => { const D = {}; for (const k of ['u', 'l', 'c', 'e', 'f']) D[k] = typeof o[k] === 'number' ? [[0, o[k]]] : o[k] ? spl(o[k], 5) : k === 'c' ? [[0, 0]] : D.e; D.w = o.round ? spl(o.w, 5) : o.w; return { z0, D, at: s => Object.fromEntries(Object.entries(D).map(([k, v]) => [k, lin(v, s)])) }; };
const cuts = (H, s0, s1, step) => { const q = [s0, s1, ...H.D.w.map(k => k[0])]; for (let s = s0 + step; s < s1; s += step) q.push(s); return q.filter(s => s >= s0 && s <= s1).sort((a, c) => a - c).filter((s, i, a) => !i || s - a[i - 1] > .02 || s === s1); };
export const body = (b, H, s0, s1, col, step = .6) => b.loft(cuts(H, s0, s1, step).map(s => { const q = H.at(s); return { at: H.z0 - s, pts: lens(q.w * 2, q.u, q.l, Y + q.c, q.e, q.f, 0, N) }; }), 0, 0, 0, col, { crease: .9 });
/* paint on such a body: edge(s) gives the two section angles, HP is the top */
export const paint = (b, H, s0, s1, edge, col, d = .014, step = .5) => b.loft(cuts(H, s0, s1, step).map(s => {
  const q = H.at(s), [a0, a1] = edge(s), up = [], dn = [], m = 9; for (let i = 0; i <= m; i++) { const a = a0 + (a1 - a0) * i / m, c = Math.cos(a), n = Math.sin(a), e = 2 / (n >= 0 ? q.e : q.f), P = k => [Math.sign(c) * Math.abs(c) ** e * (q.w + k), Y + q.c + Math.sign(n) * Math.abs(n) ** e * ((n >= 0 ? q.u : q.l) + k)]; up.push(P(d)); dn.push(P(-.03)); } return { at: H.z0 - s, pts: up.concat(dn.reverse()) };
}), 0, 0, 0, col, { crease: .9 });
/* wing sections from [half span, height, leading edge, trailing edge, thickness] */
export const panel = (z0, s, rows) => rows.map(([x, y, a, c, t = .042]) => ({ x: s * x, y: Y + y, z: z0 - a, c: c - a, t }));
/* upright surface sections from [height, half span, leading edge, trailing edge, thickness] */
export const post = (z0, s, rows) => rows.map(([y, x, a, c, t = .05]) => ({ x: s * x, y: Y + y, z: z0 - a, c: c - a, t }));
/* sections of a surface between shares u0..u1 of its height or span, cut at every section in between */
export const part = (R, u0, u1) => { const k = R[0].x === R.at(-1).x || Math.abs(R[0].y - R.at(-1).y) > Math.abs(R[0].x - R.at(-1).x) ? 'y' : 'x', a = R[0][k], L = R.at(-1)[k] - a, f = u => { let i = 0; while (i < R.length - 2 && (R[i + 1][k] - a) / L < u) i++; const p = (R[i][k] - a) / L, q = (R[i + 1][k] - a) / L; return mix(R[i], R[i + 1], (u - p) / (q - p)); }; return [f(u0), ...R.filter(q => { const u = (q[k] - a) / L; return u > u0 + .01 && u < u1 - .01; }), f(u1)]; };
export const lift = (R, d = .004) => R.map(q => ({ ...q, t: q.t + d }));
/* thin dark lines across the span at shares of the chord, the seams of slats and flaps */
export const seams = (b, f, R, rs, col = NZ2) => { for (const [r, u0, u1] of rs) f(b, lift(part(R, u0, u1), .0025), col, { r: [r, r + .006] }); };

/* engine bay from rows [s, half width, bottom, top, roundness, centre x] */
const bay = (b, z0, s, rows, col, k = 3) => b.loft(spl(rows, k).map(([a, w, yb, yt, e, x]) => fus(z0 - a, w * 2, Y + yb, Y + yt, e, s * x, 22)), 0, 0, 0, col, { crease: .9 });
const petals = (b, x, y, z, r, L, col = NZ) => {
  b.lathe([[r * .8, -.1], [r * .72, -L * .55], [r * .74, -L], [r * .8, -L], [r * .96, -L * .55], [r, -L * .3], [r * 1.02, 0]], x, y, z, col, { seg: 20, crease: .4 }); b.lathe([[r * .97, -L * .52], [r * .99, -L * .49], [r * .99, -L * .45], [r * .97, -L * .42]], x, y, z, NZ2, { seg: 20, crease: .5 });
  for (let i = 0; i < 12; i++) { const a = i * TAU / 12; b.box(.012, .02, L * .5, x + Math.sin(a) * r * .885, y + Math.cos(a) * r * .885, z - L * .76, NZ2, { rz: -a, bevel: 0 }); } b.cyl(r * .76, .03, x, y, z - L * .5, [0xff7a30, 0, 0, 0, .7, .3], { rx: HP, seg: 16 }); b.cyl(r * .3, .06, x, y, z - L * .52, NZ2, { rx: HP, seg: 8 });
};
/* raked box intake: shell with a dark throat, side outline [[s, y]…] */
const inlet = (b, z0, x0, x1, P, col, lip = .06) => {
  chunk(b, P.flatMap(([a, y]) => [[x0, Y + y, z0 - a], [x1, Y + y, z0 - a]]), col, .025); const m = P.reduce((q, v) => q + v[1], 0) / P.length, cs = P.reduce((q, v) => q + v[0], 0) / P.length, d = Math.sign(x1 - x0) * lip, h = Math.max(...P.map(q => Math.abs(q[1] - m)));
  chunk(b, P.flatMap(([a, y]) => [[x0 + d, Y + m + (y - m) * (1 - lip / h), z0 - a + (a < cs ? .035 : -.2)], [x1 - d, Y + m + (y - m) * (1 - lip / h), z0 - a + (a < cs ? .035 : -.2)]]), 'k', .01);
};
/* canopy bow: the glass outline at s, from rows [s, width, bottom, top] */
export const bow = (b, z0, R, s, col, r = .035) => { const q = R.reduce((a, c) => Math.abs(c[0] - s) < Math.abs(a[0] - s) ? c : a), w = q[1] / 2, h = q[3] - q[2]; b.tube([-1.25, -.95, -.6, -.3, 0, .3, .6, .95, 1.25].map(a => [Math.sin(a) * (w + .008), Y + q[2] + h / 2 + Math.cos(a) * (h / 2 + .008), z0 - q[0]]), r, col, { seg: 5, n: 16 }); };
export const glass = (b, z0, rows, col) => { const R = spl(rows, 4); b.loft(R.map(([s, w, yb, yt]) => fus(z0 - s, w, Y + yb, Y + yt, 2, 0, 26)), 0, 0, 0, col, { crease: 1.2 }); return R; };
const pylon = (b, x, y, z, L, col, d = .3) => plate(b, [[z + L / 2, y], [z - L / 2, y], [z - L * .38, y - d], [z + L * .3, y - d]], x - .055, x + .055, col, .015);
const lamps = (b, s, x, y, z) => b.box(.05, .05, .14, s * x, Y + y, z, s > 0 ? RED : GRN);

/* Flanker airframe shared by the J-16 and Su-34: root extensions, boxy bays hung under the wing plane, wing, tail and booms */
function flanker(b, z0, C) {
  const M = hull(z0, { w: [[5.4, .9], [7, 1.12], [8.9, 1.62], [10.4, 2.0], [12, 2.12], [16.4, 2.12], [17.6, 1.9]], u: [[5.4, .05], [7.5, .15], [10, .28], [13.5, .34], [15.4, .2], [17.6, .02]], l: [[5.4, .05], [8, .14], [11, .22], [17.6, .1]], e: [[5.4, 1.5], [9, 1.6], [11, 2.2], [17.6, 2.6]] });
  body(b, M, 5.4, 17.6, C.top);
  S2(s => {
    inlet(b, z0, s * .76, s * 1.72, [[9.0, -.24], [10.5, -1.4], [12, -1.4], [12, -.24]], C.low);
    bay(b, z0, s, [[11.8, .48, -1.4, .05, 7, 1.24], [13.5, .54, -1.42, .28, 4.5, 1.22], [15.5, .6, -1.38, .42, 2.8, 1.18], [17.2, .62, -1.34, .2, 2.2, 1.17], [18.2, .61, -1.31, -.02, 2, 1.17]], C.mid); bay(b, z0, s, [[14.6, .54, -.3, .42, 2.2, 1.2], [15.5, .59, -.35, .44, 2.2, 1.18], [17.2, .61, -.5, .22, 2.1, 1.17], [18.1, .6, -.6, .01, 2, 1.17]], C.top); bay(b, z0, s, [[18.1, .625, -1.32, .0, 2, 1.17], [18.7, .59, -1.31, -.1, 2, 1.18]], NZ, 1);
    petals(b, s * 1.18, Y - .71, z0 - 18.68, .59, 1.15);
    const R = panel(z0, s, [[1.9, 0, 10.4, 16.35], [7.08, -.06, 15.2, 17.42]]); foil(b, part(R, 0, .78), C.top, { r: [.09, 1] }); foil(b, part(R, 0, .78), C.edge, { r: [0, .09] }); foil(b, part(R, .78, 1), 't'); seams(b, foil, R, [[.155, .03, .78], [.79, .05, .9]]); for (const u of [.05, .5]) foil(b, lift(part(R, u, u + .006), .003), NZ2, { r: [.79, 1] });
    if (C.spot) for (const [u0, u1, r0, r1] of [[.1, .2, .2, .52], [.2, .3, .3, .66], [.42, .52, .1, .42], [.52, .64, .1, .6], [.64, .77, .34, .78]]) foil(b, lift(part(R, u0, u1)), C.spot, { r: [r0, r1] });
    if (C.pod) { b.lathe([[.001, -2.1], [.12, -2.06], [.165, -1.7], [.165, 1.8]], s * 7.24, Y - .04, z0 - 15.1, C.top, { seg: 12, crease: .8 }); b.lathe([[.165, 1.8], [.15, 2], [.09, 2.15], [.001, 2.2]], s * 7.24, Y - .04, z0 - 15.1, C.pod, { seg: 12, crease: 1 }); } else b.lathe([[.001, -1.85], [.05, -1.8], [.08, -1.4], [.08, 1.0], [.05, 1.5], [.001, 1.75]], s * 7.16, Y - .06, z0 - 15.6, C.low, { seg: 8, crease: .8 }); lamps(b, s, 7.2, .02, z0 - 15.1);
    /* boom, tailplane, fin with its cut-off tip, keel fin */
    b.loft([[14.6, .5, .44], [16.6, .62, .6], [18.6, .54, .52], [19.9, .16, .16]].map(([a, w, h]) => ({ at: z0 - a, pts: S.rr(w, h, h * .35, Y - .2, s * 2.16) })), 0, 0, 0, C.mid, { crease: .9 });
    const A = panel(z0, s, [[2.3, -.42, 16.75, 20.15], [4.25, -.55, 18.74, 20.5], [4.92, -.58, 19.42, 19.75]]); foil(b, A, C.top, { r: [.1, 1] }); foil(b, A, C.edge, { r: [0, .1] });
    const F = post(z0, s, C.fin); fin(b, part(F, 0, .6), C.top); fin(b, part(F, .6, 1), 't'); seams(b, fin, F, [[.7, .06, .88]]); fin(b, post(z0, s, [[.12, 2.1, 13.6, 16.5, .04], [.5, 2.11, 15.05, 16.5, .05]]), C.top);
    fin(b, post(z0, s, [[-1.68, 2.24, 16.4, 16.65], [-1.5, 2.24, 16.28, 17.66], [-.3, 2.2, 15.6, 17.7]]), C.mid);
  });
}
const flankerMeta = b => { b.meta.exhaust = [[1.18, Y - .71, b.z0 - 19.95], [-1.18, Y - .71, b.z0 - 19.95]]; };

Object.assign(JET, {
  /* Su-57: 19.8 m by 14.1 m. Broad flat body with movable root extensions, engines far apart with a tunnel between, bare burnt-metal
     engine shrouds, small canted all-moving fins, flat sting. Dark blue-grey above with stepped pale edges */
  su57b(b) {
    const D = met(0x44535f), P = met(0xa9b4ba), G = met(0x7f8d96), BZ = met(0x65503f, .75, .4), z0 = b.z0 = 9.7;
    const F = hull(z0, { round: 1, w: [[0, .02], [.4, .24], [1, .46], [2, .74], [3, .88], [4.5, .95], [7.5, 1], [10, .95], [14, .78], [17, .7], [18.6, .42], [19.8, .02]], u: [[0, .02], [1, .3], [2, .5], [3.2, .64], [5, .76], [7, .76], [9, .66], [12, .54], [15, .44], [18, .26], [19.8, .02]], l: [[0, .02], [1, .27], [2, .42], [4, .62], [6, .66], [9, .5], [14, .32], [18, .22], [19.8, .02]], c: [[0, -.46], [2, -.3], [4.5, -.08], [7, 0], [19.8, -.02]], e: 1.9 });
    body(b, F, 0, 2.05, bare(P), .3); body(b, F, 2.05, 19.8, G); const st = (s, a, c) => Math.floor(s / 1.1 + .3) % 2 ? a : c; for (let s = 2.3; s < 12.4; s += 1.02) paint(b, F, s, s + 1.02, () => [st(s, .3, .62), PI - st(s + 1.1, .3, .62)], D, .014, 1); paint(b, F, 12.5, 17.8, () => [.35, PI - .35], D);
    /* body with the root extensions and wing roots */
    const M = hull(z0, { c: [[5.7, -.34], [7.8, -.16], [10, -.02], [17.5, 0]], w: [[5.7, .95], [7.8, 2.5], [9.95, 3.1], [16.7, 3.05], [17.5, 2.95]], u: [[5.7, .04], [7.8, .13], [10, .34], [13, .44], [16, .36], [17.5, .14]], l: [[5.7, .05], [7.8, .12], [10, .24], [15, .26], [17.5, .12]], e: [[5.6, 1.5], [8, 1.55], [10.5, 2], [17.5, 2.5]] });
    body(b, M, 5.7, 17.5, P); paint(b, M, 8.4, 17.2, s => { const k = s < 9.9 ? .62 : .34; return [k, PI - k]; }, D);
    const R0 = glass(b, z0, [[2.75, .12, .22, .4], [3.1, .62, .15, .72], [3.7, .98, .15, 1.02], [4.4, 1.06, .2, 1.14], [5.1, .94, .3, 1.09], [5.8, .6, .4, .94], [6.3, .2, .5, .8]], [0x5b5036, 0, 0, .95, 0, .1]); bow(b, z0, R0, 3.95, D, .04); bow(b, z0, R0, 5.55, D, .03); b.sph(.14, -.2, Y + .38, z0 - 2.42, EYE, { seg: 12 }); b.sph(.12, 0, Y + .72, z0 - 6.75, EYE, { seg: 10 });
    b.cyl(.024, .7, 0, Y - .46, z0 + .3, 'm', { rx: HP, seg: 6 });
    S2(s => {
      inlet(b, z0, s * .84, s * 2.36, [[7.85, -.2], [9.0, -1.06], [10.4, -1.28], [10.4, -.1]], G);
      bay(b, z0, s, [[10.2, .76, -1.26, .1, 7, 1.6], [11.8, .76, -1.3, .3, 4.5, 1.56], [13.8, .74, -1.0, .52, 2.8, 1.5], [15, .7, -.8, .56, 2.2, 1.46]], G); bay(b, z0, s, [[14.2, .73, -.81, .6, 2.2, 1.47], [15.4, .68, -.7, .56, 2, 1.44], [17.4, .56, -.62, .46, 2, 1.42]], BZ); for (const a of [14.9, 15.7, 16.5]) b.lathe([[.55, -.03], [.69 - (a - 14.9) * .05, -.02], [.69 - (a - 14.9) * .05, .02], [.55, .03]], s * 1.45, Y - .08, z0 - a, NZ2, { seg: 22, crease: .4 }); petals(b, s * 1.42, Y - .08, z0 - 17.35, .555, 1.1, met(0x4d4640, .8, .4));
      b.box(.34, .04, .7, s * 1.5, Y + .58, z0 - 13.6, 'k', { rx: -.05, bevel: 0 });
      /* wing with cropped tips */
      const R = panel(z0, s, [[2.7, 0, 9.5, 16.65], [6.5, -.05, 13.88, 15.95], [6.98, -.06, 14.45, 15.45]]); foil(b, part(R, 0, .82), P); foil(b, part(R, .82, 1), 't');
      [[.06, .2, .92], [.2, .3, .84], [.3, .38, .9], [.38, .48, .74], [.48, .56, .8], [.56, .64, .58], [.64, .74, .44]].forEach(([u0, u1, r1], i) => foil(b, lift(part(R, u0, u1)), D, { r: [.12 + (i % 2) * .05, r1] })); seams(b, foil, R, [[.115, .1, .82], [.8, .12, .84]]); foil(b, lift(part(R, .5, .505), .003), NZ2, { r: [.8, 1] });
      /* weapon blister, boom, tailplane tucked in behind the flaps */
      b.loft([[9.6, .1, .08], [10.6, .4, .36], [13.4, .42, .36], [14.4, .1, .08]].map(([a, w, h]) => ({ at: z0 - a, pts: S.rr(w, h, h * .3, Y - .32, s * 2.72) })), 0, 0, 0, P, { crease: .9 });
      b.loft([[14.5, .5, .34], [16.5, .6, .42], [18.2, .46, .3], [19.1, .12, .08]].map(([a, w, h]) => ({ at: z0 - a, pts: S.rr(w, h, h * .4, Y - .06, s * 2.5) })), 0, 0, 0, G, { crease: .9 });
      const A = panel(z0, s, [[2.65, -.08, 16.75, 19.15], [3.8, -.08, 16.5, 18.95], [4.75, -.08, 17.72, 18.75], [4.98, -.08, 18.02, 18.55]]); foil(b, A, P); for (const [u0, u1, r0, r1] of [[.06, .5, .1, .86], [.5, .7, .14, .74], [.7, .86, .2, .6]]) foil(b, lift(part(A, u0, u1)), D, { r: [r0, r1] });
      /* fin: thick fixed root, swept, tip clipped, leaning out 26 degrees */
      const V = post(z0, s, [[.18, 2.45, 14.15, 17.3, .06], [1.96, 3.43, 15.84, 16.72], [2.15, 3.53, 16.03, 16.62]]); fin(b, part(V, 0, .62), D, { r: [.12, 1] }); fin(b, part(V, 0, .62), P, { r: [0, .12] }); fin(b, part(V, .62, 1), 't'); seams(b, fin, V, [[.12, .05, .62]]); b.loft(spl([[12.4, .1, .12, .3], [13.4, .4, .1, .56], [15, .4, .1, .62], [16.6, .2, .1, .4]], 3).map(([a, w, yb, yt]) => fus(z0 - a, w, Y + yb, Y + yt, 2.2, s * 2.46, 14)), 0, 0, 0, G, { crease: 1 });
      lamps(b, s, 6.98, -.04, z0 - 14.8);
    });
    b.meta.muzzle = [1.6, Y - .9, 1.5]; b.meta.muzzle2 = [-1.6, Y - .9, 1.5]; b.meta.mh = 4.4; b.meta.exhaust = [[1.42, Y - .08, z0 - 18.6], [-1.42, Y - .08, z0 - 18.6]]; grow(b, JK);
  },
  /* MiG-29: 16.4 m without its probe, span 11.36 m. Drooped nose, louvred root extensions, engines slung low, fins out on the booms */
  fulcrum2(b) {
    const G = met(0x7d8a86, .3), B = met(0xa9bcc0, .15, .55), PD = [0xa8a8a8, 0, 1, .15, 0, .72], z0 = b.z0 = 8.1;
    const rows = spl([[0, .03, -.24, -.18, 2], [.5, .44, -.4, .0, 2], [1.2, .78, -.49, .2, 2], [2.15, 1.04, -.54, .47, 2], [3.3, 1.24, -.56, .78, 2.1], [4.6, 1.36, -.52, .92, 2.2], [6.5, 1.36, -.4, .92, 2.4], [9, 1.24, -.3, .7, 2.6], [11, 1.1, -.26, .54, 2.8], [13, .8, -.24, .32, 3], [14.6, .56, -.12, .08, 3]], 3), st = (a, c, col) => b.loft(rows.filter(q => q[0] >= a && q[0] <= c).map(([s, w, yb, yt, e]) => fus(z0 - s, w, Y + yb, Y + yt, e, 0, 22)), 0, 0, 0, col, { crease: 1.1 });
    st(0, 1.76, bare(G)); st(1.74, 15, 'p'); b.cyl(.022, 1, 0, Y - .21, z0 + .45, 'm', { rx: HP, seg: 6 }); for (const k of [0, HP]) b.box(.16, .012, .07, 0, Y - .21, z0 + .35, 'm', { rz: k, bevel: 0 });
    b.loft(spl([[6.1, .5, .7, 1.2], [7.4, .84, .5, 1.17], [9.5, .84, .4, 1.0], [10.8, .66, .3, .78], [12.3, .3, .1, .4]], 3).map(([s, w, yb, yt]) => fus(z0 - s, w, Y + yb, Y + yt, 2.2, 0, 16)), 0, 0, 0, 'p', { crease: 1 });
    const R0 = glass(b, z0, [[3.15, .14, .62, .76], [3.55, .72, .58, 1.02], [4.2, .92, .62, 1.29], [4.9, .94, .68, 1.36], [5.5, .8, .74, 1.31], [6.0, .5, .8, 1.21], [6.35, .2, .86, 1.1]], [0x4c626c, 0, 0, .95, 0, .1]); bow(b, z0, R0, 4.15, 'p', .035); bow(b, z0, R0, 5.7, 'p', .025); b.sph(.14, -.2, Y + .72, z0 - 2.95, EYE, { seg: 12 });
    const M = hull(z0, { w: [[3.6, .56], [5, .93], [7.8, 1.66], [9, 1.72], [13.6, 1.7]], u: [[3.6, .03], [6, .13], [8, .24], [11, .32], [13.6, .16]], l: [[3.6, .04], [6, .12], [9, .2], [13.6, .12]], e: [[3.6, 1.5], [7.5, 1.6], [9, 2.2], [13.6, 2.6]] }); body(b, M, 3.6, 13.6, 'p');
    S2(s => {
      for (let i = 0; i < 5; i++) { const a = 6.05 + i * .28, u = M.at(a); b.box(.5, .02, .13, s * (.98 + i * .035), Y + u.u * .72 + .015, z0 - a, i % 2 ? 'k' : 'd', { bevel: 0, rz: -s * .13 }); }
      inlet(b, z0, s * .38, s * 1.32, [[5.85, -.1], [7.1, -1.0], [8.6, -1.0], [8.6, -.1]], B);
      bay(b, z0, s, [[8.4, .5, -1.0, .05, 7, .9], [10, .55, -1.02, .24, 4, .89], [11.6, .57, -.98, .32, 2.6, .86], [13, .54, -.88, .2, 2.1, .85], [13.85, .5, -.85, .13, 2, .86]], 'p'); petals(b, s * .86, Y - .36, z0 - 13.8, .49, 1.2);
      const R = panel(z0, s, [[1.6, 0, 7.75, 11.95, .045], [5.05, -.08, 10.78, 12.62], [5.45, -.09, 11.2, 12.72], [5.68, -.1, 11.7, 12.72]]); foil(b, part(R, 0, .72), 'p', { r: [.08, 1] }); foil(b, part(R, 0, .72), G, { r: [0, .08] }); foil(b, part(R, .72, 1), 't'); seams(b, foil, R, [[.145, .04, .72], [.77, .04, .82]]); foil(b, lift(part(R, .42, .428), .003), NZ2, { r: [.77, 1] });
      b.loft([[11.4, .44, .3], [13.2, .56, .42], [14.6, .5, .34], [15.5, .14, .1]].map(([a, w, h]) => ({ at: z0 - a, pts: S.rr(w, h, h * .35, Y - .04, s * 1.66) })), 0, 0, 0, 'p', { crease: .9 });
      const A = panel(z0, s, [[1.75, -.1, 13.0, 15.4], [3.35, -.13, 14.85, 15.98], [3.7, -.14, 15.4, 16.15], [3.88, -.14, 15.85, 16.2]]); foil(b, A, 'p'); seams(b, foil, A, [[.2, .02, .8]]);
      const V = post(z0, s, [[.1, 1.66, 11.66, 14.6, .055], [2.35, 1.93, 13.9, 14.68], [2.63, 1.96, 14.16, 14.26]]); fin(b, part(V, 0, .56), 'p'); fin(b, part(V, .56, 1), 't'); seams(b, fin, V, [[.68, .06, .7]]); fin(b, post(z0, s, [[.14, 1.62, 9.7, 13.2, .025], [.62, 1.7, 12.05, 13.4, .05]]), 'p');
      pylon(b, s * 2.6, Y - .06, z0 - 10.4, 1.7, G); missile(b, s * 2.6, Y - .46, z0 - 11.8, 4.0, .115, WH, [[.02, 3.2, .1], [.46, 3.6, .12]]); pylon(b, s * 3.7, Y - .1, z0 - 11.2, 1.3, G, .24); missile(b, s * 3.7, Y - .42, z0 - 11.9, 2.9, .085, WH, [[.02, 3.4, .12], [.76, 2.8, .07]]);
      lamps(b, s, 5.62, -.09, z0 - 11.85);
    });
    b.meta.muzzle = [2.6, Y - .46, 1.4]; b.meta.muzzle2 = [-2.6, Y - .46, 1.4]; b.meta.mh = 5.2; b.meta.exhaust = [[.86, Y - .36, z0 - 15.1], [-.86, Y - .36, z0 - 15.1]]; grow(b, JK + .02);
  },
  /* J-16: 21.9 m by 14.7 m. Two-seat Flanker in one plain grey, sighting ball ahead of the windscreen, long white missiles */
  j16b(b) {
    const C = { top: met(0x7c868d), mid: met(0x8b959b), low: met(0x98a2a8), edge: met(0x68737a), fin: [[.02, 2.2, 14.25, 18.1, .055], [3.52, 2.32, 17.42, 18.5], [3.84, 2.33, 17.71, 17.78]] }, z0 = b.z0 = 10.8;
    const rows = spl([[0, .03, -.28, -.22, 2], [.5, .48, -.46, -.02, 2], [1.2, .86, -.56, .2, 2], [2.1, 1.2, -.6, .45, 2], [2.9, 1.42, -.6, .66, 2], [4.2, 1.6, -.6, .92, 2.1], [6.5, 1.66, -.58, 1.1, 2.3], [8.5, 1.62, -.5, 1.05, 2.4], [11, 1.4, -.36, .74, 2.5], [13.5, 1.1, -.3, .5, 2.6], [15.5, .95, -.45, .3, 2.8], [17.5, .86, -.66, .1, 3.2], [20.8, .8, -.76, -.1, 3.6], [21.5, .56, -.66, -.2, 3], [21.9, .2, -.52, -.34, 2.4]], 3), st = (a, c, col) => b.loft(rows.filter(q => q[0] >= a && q[0] <= c).map(([s, w, yb, yt, e]) => fus(z0 - s, w, Y + yb, Y + yt, e, 0, 24)), 0, 0, 0, col, { crease: 1.1 });
    st(0, 2.91, bare(C.edge)); st(2.89, 22, C.mid); flanker(b, z0, C);
    b.loft(spl([[7, .7, 1, 1.72], [8, 1.0, .9, 1.68], [9.6, .98, .7, 1.36], [11.4, .84, .5, .98], [13.4, .6, .3, .6]], 3).map(([s, w, yb, yt]) => fus(z0 - s, w, Y + yb, Y + yt, 2.2, 0, 18)), 0, 0, 0, C.top, { crease: 1 });
    const R0 = glass(b, z0, [[3.5, .16, .72, .86], [3.95, .8, .66, 1.12], [4.7, 1.02, .74, 1.48], [5.6, 1.06, .82, 1.78], [6.5, 1.06, .9, 1.94], [7.2, .96, .96, 1.86], [7.8, .7, 1.1, 1.72]], GLASS); for (const q of [4.35, 5.75, 7.3]) bow(b, z0, R0, q, C.top, .04); b.sph(.15, -.24, Y + .84, z0 - 3.15, EYE, { seg: 12 }); b.loft([[3.2, .1, .08], [3.5, .22, .2], [4.1, .2, .16]].map(([a, w, h]) => ({ at: z0 - a, pts: S.rr(w, h, h * .4, Y + .78, -.24) })), 0, 0, 0, C.top, { crease: .9 }); b.box(.025, .16, .22, 0, Y + 1.19, z0 - 10.6, C.edge, { bevel: 0, rx: -.3 });
    S2(s => { for (const [x, a, L, r] of [[2.75, 12.6, 4.0, .105], [4.05, 13.5, 4.0, .105], [5.5, 14.9, 2.9, .08]]) { pylon(b, s * x, Y - .04, z0 - a, L * .42, C.low, .3); missile(b, s * x, Y - .46, z0 - a - L * .5, L, r, WH, [[.02, 3.0, .1], [L > 3 ? .56 : .76, 2.6, .09]]); } });
    b.meta.muzzle = [2.75, Y - .46, .4]; b.meta.muzzle2 = [-2.75, Y - .46, .4]; b.meta.mh = 5; flankerMeta(b); grow(b, JK);
  },
  /* Su-34: 23.3 m by 14.7 m. White pointed radome that is wider than deep, black collar round a side-by-side cockpit, foreplanes, fat sting */
  fullback2(b) {
    const C = { top: met(0x3f7f8a, .25), mid: met(0x5b98a6, .25), low: met(0x86b2c0, .25), edge: met(0x356b76, .25), spot: met(0x2c5a66, .25), pod: met(0xc6cbcd, .15, .5), fin: [[.02, 2.13, 14.9, 18.1, .055], [3.24, 2.12, 17.35, 18.5], [3.54, 2.12, 17.6, 17.68]] }, BK = met(0x1b2023, .2, .6), RW = met(0xc6cbcd, .15, .5), z0 = b.z0 = 11.2;
    const F = hull(z0, { round: 1, w: [[0, .02], [.4, .29], [1, .54], [2, .79], [3, .92], [4.4, 1.03], [6, 1.08], [8, 1.05], [11, .9], [14, .7], [16, .58], [21.4, .52], [22.8, .36], [23.3, .1]], u: [[0, .02], [1, .3], [2, .56], [3, .76], [4.5, .98], [6.5, 1.2], [8.5, 1.12], [11, .84], [14, .56], [16.5, .46], [21.4, .4], [22.8, .28], [23.3, .08]], l: [[0, .02], [1, .27], [2, .46], [3, .58], [5, .68], [8, .6], [11, .44], [14, .42], [16.5, .46], [21.4, .42], [23.3, .08]], c: [[0, -.5], [2, -.3], [4, -.1], [7, 0], [13, -.05], [16.5, -.16], [23.3, -.04]], e: [[0, 1.8], [3, 1.75], [6, 1.9], [10, 2.2], [23.3, 2.3]], f: [[0, 1.8], [4, 1.8], [10, 2.4], [23.3, 2.3]] });
    body(b, F, 0, 2.8, bare(RW), .35); body(b, F, 2.8, 23.3, C.mid); paint(b, F, 2.8, 5.9, () => [.52, PI - .52], BK); paint(b, F, 5.9, 22.6, s => { const k = s < 9 ? .3 : .15; return [k, PI - k]; }, C.top); for (const [a, c, p, q] of [[7.4, 8.8, .5, 1.5], [9.2, 10.8, 1.5, 2.7], [11.5, 13, .4, 1.6], [16.6, 18, .6, 2.5], [19.6, 20.8, .3, 1.8]]) paint(b, F, a, c, s => { const k = Math.sin((s - a) / (c - a) * PI) * .3; return [p - k + .3, q + k - .3]; }, C.spot, .02, .3);
    flanker(b, z0, C); b.cyl(.024, .8, 0, Y - .5, z0 + .35, 'm', { rx: HP, seg: 6 });
    /* broad cockpit: flat screens either side of a middle post, humped back behind */
    const R0 = glass(b, z0, [[3.1, .5, .34, .66], [3.5, 1.3, .3, 1.04], [4.1, 1.72, .4, 1.42], [4.8, 1.8, .5, 1.62], [5.4, 1.74, .6, 1.62], [5.9, 1.5, .7, 1.54], [6.3, 1.1, .8, 1.42]], [0x28333a, 0, 0, .95, 0, .09]); for (const q of [4.15, 5.0, 5.85]) bow(b, z0, R0, q, BK, .05); b.tube(R0.filter(q => q[0] > 3.3 && q[0] < 5.95).map(q => [0, Y + q[3] + .01, z0 - q[0]]), .04, BK, { seg: 5 });
    b.loft(spl([[5.7, 1.3, .7, 1.52], [6.6, 1.66, .6, 1.58], [8.2, 1.56, .5, 1.44], [10.5, 1.2, .4, 1.06], [13, .8, .2, .66]], 3).map(([s, w, yb, yt]) => fus(z0 - s, w, Y + yb, Y + yt, 2.4, 0, 20)), 0, 0, 0, C.top, { crease: 1 }); b.box(.03, .36, .3, 0, Y + 1.66, z0 - 7.4, C.edge, { bevel: 0, rx: -.3 }); b.cyl(.2, .02, 0, Y + 1.425, z0 - 8.9, RW, { seg: 14, rx: .16 });
    b.cyl(.3, .5, 0, Y - .04, z0 - 22.9, 'd', { rx: HP, seg: 12 });
    const BM = flat(0x5a6450, .7, .1); S2(s => {
      const K = panel(z0, s, [[1.0, .3, 7.4, 9.95, .05], [3.0, .28, 9.9, 10.55], [3.2, .28, 10.2, 10.6]]); foil(b, K, C.top, { r: [.12, 1] }); foil(b, K, C.edge, { r: [0, .12] });
      /* winged glide bombs, short missiles outboard */
      for (const [x, a] of [[3.0, 12.7], [4.4, 13.9]]) { pylon(b, s * x, Y - .04, z0 - a, 1.8, C.low, .34); b.lathe([[.001, -1.5], [.12, -1.46], [.2, -.9], [.2, .5], [.16, 1.0], [.07, 1.35], [.001, 1.4]], s * x, Y - .62, z0 - a, BM, { seg: 12, crease: .9 }); for (const k of [-1, 1]) foil(b, [{ x: s * x, y: Y - .39, z: z0 - a + .35, c: .36, t: .1 }, { x: s * x + k * .95, y: Y - .39, z: z0 - a - .1, c: .24, t: .1 }], WH); for (let i = 0; i < 4; i++) { const q = PI / 4 + i * HP; b.box(.34, .02, .36, s * x + Math.cos(q) * .24, Y - .62 + Math.sin(q) * .24, z0 - a - 1.3, BM, { rz: q, bevel: 0 }); } }
      pylon(b, s * 5.6, Y - .08, z0 - 15, 1.2, C.low, .24); missile(b, s * 5.6, Y - .42, z0 - 16.4, 2.9, .085, WH, [[.02, 3.4, .12], [.76, 2.8, .07]]);
    });
    b.meta.muzzle = [3.0, Y - .62, .2]; b.meta.muzzle2 = [-3.0, Y - .62, .2]; b.meta.mh = 5; flankerMeta(b); grow(b, JK);
  },
  /* J-20: 20.7 m by 13 m. Long chined nose, cheek intakes with a bump, foreplanes set level with the wing roots, broad delta, small canted
     fins over keel fins, pale edges on dark grey */
  j20b(b) {
    const D = met(0x5a626a), G = met(0x687179), L = met(0x98a19f), z0 = b.z0 = 10.2;
    const F = hull(z0, { round: 1, w: [[0, .02], [.4, .28], [1.5, .73], [2.9, .96], [4.2, 1.03], [6, 1.1], [9, 1.05], [13, .9], [17.8, .7]], u: [[0, .02], [.8, .22], [2, .46], [3.2, .62], [5, .78], [8, .8], [12, .66], [17.8, .4]], l: [[0, .02], [.8, .24], [2, .48], [4, .7], [6, .8], [9, .6], [17.8, .3]], c: [[0, -.3], [2, -.14], [4.5, .06], [8, .1], [17.8, 0]], e: 1.85 });
    body(b, F, 0, 1.75, bare(met(0x7d8686)), .3); body(b, F, 1.7, 17.8, G); paint(b, F, 6.4, 17.5, () => [.5, PI - .5], D);
    const T = hull(z0, { w: [[7, 1.87], [8.5, 1.9], [13, 1.96], [16, 1.86], [18.6, 1.42]], u: [[6.2, .5], [8, .56], [12, .58], [16, .52], [18.6, .4]], l: [[6.2, 1.02], [9, 1.08], [13, 1.05], [16, .92], [18.6, .72]], c: .1, e: [[6.2, 2.6], [18.6, 2.2]], f: [[6.2, 5], [13, 4.5], [18.6, 2.6]] }); body(b, T, 7, 18.6, G); paint(b, T, 7.2, 17.9, () => [.3, PI - .3], D);
    const M = hull(z0, { w: [[8.3, 1.86], [11.45, 2.62], [13, 2.66], [18.35, 2.5]], u: [[8.3, .05], [11.5, .2], [15, .24], [18.35, .08]], l: [[8.3, .05], [11.5, .16], [18.35, .08]], c: .1, e: [[8.3, 1.5], [12, 1.9], [18.35, 2.5]] }); body(b, M, 8.3, 18.35, D);
    const R0 = glass(b, z0, [[2.68, .12, .32, .5], [3.05, .64, .26, .76], [3.55, .98, .3, 1.0], [4.2, 1.06, .4, 1.16], [4.9, .94, .5, 1.13], [5.5, .6, .6, 1.02], [5.95, .2, .7, .93]], [0x6e5a2c, 0, 0, .95, 0, .1]); bow(b, z0, R0, 3.6, D, .03); b.loft([[.9, .02], [1.05, .2], [1.35, .22], [1.5, .06]].map(([a, h]) => ({ at: z0 - a, pts: S.rr(.36, h, h * .3, Y - .56 - h / 2, 0) })), 0, 0, 0, EYE, { crease: .6 });
    for (const a of [8.6, 10.4, 12.6]) b.box(.3, .02, .5, 0, Y + F.at(a).c + F.at(a).u + .012, z0 - a, a > 12 ? 'k' : G, { bevel: 0, rx: .03 });
    S2(s => {
      /* cheek intake: the lip runs forward and down to its outer corner, the lower one lies a metre behind, a bump sits against the nose */
      const lip = [[1.0, .34, 5.92], [1.72, .1, 5.46], [1.58, -.78, 6.72], [1.0, -.86, 6.82]], at = (k, d) => lip.map(([x, y, a]) => [s * (1.35 + (x - 1.35) * k), Y - .28 + (y + .28) * k, z0 - a - d]);
      chunk(b, [...at(1, 0), [s * 1.0, Y + .56, z0 - 7.3], [s * 1.86, Y + .2, z0 - 7.3], [s * 1.8, Y - .84, z0 - 7.3], [s * 1.0, Y - .94, z0 - 7.3]], G, .003); chunk(b, [...at(.86, -.025), ...at(.86, .3)], 'k', .008);
      b.sph(.36, s * 1.06, Y - .2, z0 - 6.25, G, { seg: 12, sx: .7, sz: 1.7, sy: 1.1 }); for (const e of [[lip[0], lip[1]], [lip[1], lip[2]]]) b.tube(e.map(([x, y, a]) => [s * x, Y + y, z0 - a - .02]), .028, L, { seg: 5 });
      petals(b, s * .76, Y - .12, z0 - 18.05, .54, 1.2, NZ2); bay(b, z0, s, [[15.5, .55, -.8, .5, 2.6, .78], [17.2, .56, -.7, .46, 2.1, .77], [18.15, .54, -.66, .42, 2, .76]], G);
      const R = panel(z0, s, [[2.4, .1, 11.2, 18.3], [6.05, .0, 15.55, 17.6], [6.5, -.02, 16.1, 17.35]]); foil(b, part(R, 0, .8), L, { r: [0, .05] }); foil(b, part(R, 0, .8), D, { r: [.05, .97] }); foil(b, part(R, 0, .8), L, { r: [.97, 1] }); foil(b, part(R, .8, 1), 't'); seams(b, foil, R, [[.13, .05, .8], [.78, .05, .88]]); foil(b, lift(part(R, .45, .455), .003), NZ2, { r: [.78, .97] });
      const K = panel(z0, s, [[1.84, .1, 6.2, 8.75, .045], [3.62, .55, 8.08, 9.14], [3.82, .6, 8.36, 9.06]]); foil(b, K, D, { r: [.1, .94] }); foil(b, K, L, { r: [0, .1] }); foil(b, K, L, { r: [.94, 1] });
      /* tail booms carrying the all-moving fins above and keel fins below */
      b.loft([[15.6, .3, .3], [17, .5, .5], [19.2, .46, .4], [20.45, .08, .07]].map(([a, w, h]) => ({ at: z0 - a, pts: S.rr(w, h, h * .3, Y - .02, s * 1.86) })), 0, 0, 0, G, { crease: .9 });
      const V = post(z0, s, [[.16, 1.97, 16.4, 18.95, .055], [2.1, 3.02, 18.42, 20.05], [2.4, 3.17, 18.77, 19.95]]); fin(b, part(V, 0, .64), D, { r: [.1, .9] }); fin(b, part(V, 0, .64), L, { r: [0, .1] }); fin(b, part(V, 0, .64), L, { r: [.9, 1] }); fin(b, part(V, .64, 1), 't'); fin(b, post(z0, s, [[-1.26, 2.24, 17.8, 18.85], [-.1, 1.88, 17.1, 19.35]]), G);
      lamps(b, s, 6.48, 0, z0 - 16.5);
    });
    b.meta.muzzle = [.9, Y - .95, 1.6]; b.meta.muzzle2 = [-.9, Y - .95, 1.6]; b.meta.mh = 4.4; b.meta.exhaust = [[.76, Y - .12, z0 - 19.4], [-.76, Y - .12, z0 - 19.4]]; grow(b, JK);
  },
});
