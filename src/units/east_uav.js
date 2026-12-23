/* Uncrewed aircraft of China, Russia and North Korea, in metres from maker's boards, drawings and photographs. Stations are metres
   back from the nose; grow() sets the size at the end. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { DRONE, PLANE, naca, foil, fin, fus, missile, spl, prop, mix } from './air.js';
import { TAU, IRON, LENS, chunk, blk, plate, flat, grow, S2, rod } from './east_kit.js';
import { hull, body, paint, panel, post, part, lift, seams, met, WH, EYE, NZ2, RED } from './east_jets.js';

const GRN = [0x20e050, 0, 0, 0, .8, .4], Y = 1.55, CAP = met(0xaab4b6, .15, .5);
const at = (z0, rows, n = 22, k = 3) => spl(rows, k).map(([s, w, yb, yt, e]) => fus(z0 - s, w, Y + yb, Y + yt, e ?? 2.2, 0, n));
/* blade of a cruciform set: sections [radius, leading edge, trailing edge, thickness] turned by a round the body axis */
const vane = (b, z0, y, a, rows, col, o = {}) => b.loft(rows.map(([r, l, t, q = .08]) => ({ at: r, pts: naca(z0 - l, t - l, q, 0, -1, 0, ...(o.r || [])) })), 0, y, 0, col, { axis: 'x', crease: 1.1, rz: a });
const four = (f, a0 = PI / 4) => { for (let i = 0; i < 4; i++) f(a0 + i * HP, i); };
const ball = (b, x, y, z, r) => { b.cyl(r * .72, r * .7, x, y + r * .8, z, 'd', { seg: 14 }); b.sph(r, x, y, z, CAP, { seg: 18 }); b.box(r * .9, r * .75, r * .1, x, y - r * .1, z + r * .93, EYE, { bevel: 0 }); b.box(r * .3, r * .3, r * .06, x + r * .22, y, z + r, LENS, { bevel: 0 }); };
const hang = (b, x, y, z, L, col, d = .22) => plate(b, [[z + L / 2, y], [z - L / 2, y], [z - L * .38, y - d], [z + L * .3, y - d]], x - .04, x + .04, col, .012);
const pusher = (b, y, z, r, n, c) => { b.lathe([[c * 1.05, .2], [c, 0], [c * .7, -c * 1.1], [c * .3, -c * 1.9], [.001, -c * 2.2]], 0, y, z, CAP, { seg: 16, crease: 1 }); prop(b, 0, y, z - c * .5, r, n, r * .17, 'k'); };

Object.assign(PLANE, {
  /* Jiu Tian: 16.35 m by 25 m. Pale nose and brow on a dark slab-sided body, launch cells for the swarm in both flanks, turbofan on the
     back, gear pods under a long wing, tall fins on the ends of the tailplane */
  jiutian2(b) {
    const G = met(0x59636b, .25, .5), U = met(0x78838a, .25, .5), D = met(0x3e474d, .25, .5), L = met(0xb4bcbd, .15, .5), z0 = 7.8;
    const F = hull(z0, { round: 1, w: [[0, .1], [.25, .5], [.8, .8], [1.6, .96], [2.8, 1.02], [9.5, 1.02], [11.5, .88], [13.4, .6], [14.7, .3], [15, .16]], u: [[0, .06], [.25, .42], [.8, .85], [1.7, 1.22], [2.8, 1.32], [4.2, 1.1], [5.6, .92], [9.5, .92], [11.5, .8], [13.4, .5], [15, .16]], l: [[0, .06], [.25, .4], [.8, .68], [1.6, .84], [2.8, .86], [9.3, .86], [11.5, .62], [13.4, .36], [15, .1]], c: [[0, -.38], [2, -.32], [9.5, -.3], [11.5, -.1], [13.4, .16], [15, .34]], e: [[0, 2], [1.6, 2.5], [4, 3.6], [9.5, 3.6], [13, 2.6], [15, 2.2]], f: [[0, 2], [1.6, 3], [4, 4.5], [9.5, 4], [15, 2.2]] });
    body(b, F, 0, .8, L, .2); body(b, F, .8, 15, G); paint(b, F, .95, 4.1, s => { const k = s < 1.5 ? .95 - (s - .95) * .9 : s > 3.2 ? .46 + (s - 3.2) * .75 : .46; return [k, PI - k]; }, L, .02, .3); paint(b, F, 4.4, 14, () => [.75, PI - .75], U, .012);
    for (const s of [4.25, 10.4]) paint(b, F, s, s + .04, () => [-HP + .05, HP * 3 - .05], D, .012, 1); ball(b, 0, Y - 1.35, z0 - 1.15, .27); b.box(.7, .1, 1.5, 0, Y - 1.2, z0 - 2.6, D, { bevel: .02 }); b.box(.04, .36, .3, 0, Y + 1.1, z0 - 4.7, D, { bevel: 0, rx: -.3 });
    /* engine: long cowl with a bright lip, saddled onto the spine */
    b.lathe([[.55, -.1], [.6, .02], [.68, .0], [.74, -.25], [.76, -1], [.75, -2.4], [.64, -3.6], [.5, -4.4], [.45, -4.42], [.42, -4.1]], 0, Y + 1.5, z0 - 6.1, G, { seg: 24, crease: .7 }); b.lathe([[.55, -.12], [.6, .03], [.665, .02], [.705, -.1]], 0, Y + 1.5, z0 - 6.09, L, { seg: 24, crease: .9 }); b.lathe([[.56, -.08], [.54, -.5], [.001, -.52]], 0, Y + 1.5, z0 - 6.1, 'k', { seg: 20 }); b.lathe([[.001, -.12], [.1, -.22], [.16, -.5]], 0, Y + 1.5, z0 - 6.1, 'd', { seg: 12 }); b.cyl(.44, .02, 0, Y + 1.5, z0 - 10.4, 'k', { rx: HP, seg: 18 }); b.lathe([[.001, -.5], [.14, -.2], [.2, 0]], 0, Y + 1.5, z0 - 10.4, NZ2, { seg: 12 });
    b.loft([[6.7, .3, .55, .9], [7.3, .9, .5, 1.2], [9, 1.0, .5, 1.3], [10.4, .7, .5, 1.25], [11.6, .3, .5, .8]].map(([s, w, p, q]) => fus(z0 - s, w, Y + p, Y + q, 3, 0, 16)), 0, 0, 0, G, { crease: 1 });
    S2(s => {
      /* swarm cells */
      b.box(.06, 1.02, 4.3, s * 1.015, Y - .42, z0 - 6.75, D, { bevel: 0 }); for (let i = 0; i < 10; i++) for (let j = 0; j < 3; j++) { b.box(.05, .27, .36, s * 1.03, Y - .1 - j * .32, z0 - 4.87 - i * .42, 'k', { bevel: 0 }); b.box(.09, .025, .4, s * 1.04, Y + .055 - j * .32, z0 - 4.87 - i * .42, U, { bevel: 0, rz: -s * .35 }); }
      const W = panel(z0, s, [[.5, .6, 6.3, 8.8, .14], [3, .63, 6.6, 8.6, .14], [12.1, .82, 7.72, 8.78, .12]]); foil(b, part(W, 0, .86), G); foil(b, part(W, .86, 1), 't'); seams(b, foil, W, [[.74, .08, .84]]); foil(b, lift(part(W, .48, .482), .003), NZ2, { r: [.74, 1] });
      fin(b, post(z0, s, [[.82, 12.1, 7.72, 8.78, .1], [.95, 12.25, 7.85, 8.82, .1], [1.8, 12.6, 8.6, 9.05, .09]]), 't'); b.box(.05, .05, .12, s * 12.2, Y + .86, z0 - 7.7, s > 0 ? RED : GRN);
      /* gear pod, stores outboard */
      b.lathe([[.001, 2.0], [.2, 1.88], [.33, 1.5]], s * 2.7, Y + .1, z0 - 7.7, L, { seg: 16, crease: 1.2 }); b.lathe([[.33, 1.5], [.42, .8], [.42, -.8], [.24, -1.9], [.001, -2.3]], s * 2.7, Y + .1, z0 - 7.7, G, { seg: 16, crease: 1 }); plate(b, [[z0 - 6.8, Y + .62], [z0 - 8.7, Y + .62], [z0 - 8.9, Y + .3], [z0 - 6.6, Y + .3]], s * 2.7 - .14, s * 2.7 + .14, G, .03);
      for (const x of [4.7, 6.5]) { hang(b, s * x, Y + .56, z0 - 7.7, 1.4, D, .3); missile(b, s * x, Y + .12, z0 - 9.3, 3.4, .11, WH, [[.02, 2.8, .1], [.5, 2.8, .12]]); }
      const T = panel(z0, s, [[.1, .34, 13.6, 15.05, .1], [3.3, .42, 14.35, 15.35, .1]]); foil(b, T, G); seams(b, foil, T, [[.68, .1, .95]]);
      const V = post(z0, s, [[-.5, 3.3, 14.5, 15.7, .09], [.45, 3.32, 14.35, 15.95, .09], [2.75, 3.38, 15.25, 16.32, .08]]); fin(b, part(V, 0, .68), G); fin(b, part(V, .68, 1), 't'); seams(b, fin, V, [[.7, .1, .68]]);
    });
    b.meta.muzzle = [0, Y - .5, .8]; b.meta.mh = 4.6; b.meta.exhaust = [[0, Y + 1.5, z0 - 10.7]]; grow(b, .47);
  },
});

Object.assign(DRONE, {
  /* Wing Loong II: 11 m by 20.5 m from the maker's board. Humped nose, slim body, wide shallow V tail over one keel fin, tall winglets, pusher propeller */
  wingloong2(b) {
    const G = met(0x8d979d, .25, .5), U = met(0xa9b2b6, .2, .5), D = met(0x6d777d, .25, .5), z0 = 5.4;
    const R = at(z0, [[0, .06, -.3, -.22, 2], [.25, .4, -.46, -.04, 2], [.8, .74, -.58, .24, 2.1], [1.5, .98, -.62, .5, 2.2], [2.25, 1.08, -.63, .61, 2.3], [3.2, 1.05, -.63, .48, 2.4], [4.1, 1.02, -.63, .36, 2.5], [7.2, 1.0, -.62, .35, 2.5], [8.6, .88, -.48, .35, 2.4], [9.7, .62, -.24, .32, 2.2], [10.2, .46, -.14, .3, 2]]);
    b.loft(R.filter(q => q.at > z0 - 3.25), 0, 0, 0, U, { crease: 1.1 }); b.loft(R.filter(q => q.at < z0 - 3.18), 0, 0, 0, G, { crease: 1.1 }); for (const s of [1.05, 4.3, 7.4]) b.loft([s, s + .02].map(q => { const a = R.reduce((m, c) => Math.abs(c.at - z0 + q) < Math.abs(m.at - z0 + q) ? c : m), m = a.pts.reduce((v, p) => v + p[1], 0) / a.pts.length; return { at: z0 - q, pts: a.pts.map(p => [p[0] * 1.008, m + (p[1] - m) * 1.008]) }; }), 0, 0, 0, D, { crease: 1 });
    ball(b, 0, Y - .9, z0 - 1.8, .3); b.cyl(.06, .03, 0, Y - .1, z0 - .16, EYE, { rx: HP, seg: 10 }); b.box(.03, .3, .22, 0, Y + .5, z0 - 4.6, D, { bevel: 0, rx: -.3 });
    blk(b, [[.16, Y + .34, z0 - 7.5], [.2, Y + .34, z0 - 9], [.13, Y + .56, z0 - 7.6], [.1, Y + .42, z0 - 9]], G, .03); b.box(.22, .14, .02, 0, Y + .47, z0 - 7.53, 'k', { bevel: 0 });
    S2(s => {
      const W = panel(z0, s, [[.3, -.22, 4.45, 6.75, .13], [.9, -.2, 4.88, 6.62, .14], [4, -.14, 5.12, 6.46, .14], [10.05, .0, 5.62, 6.32, .12]]); foil(b, part(W, 0, .84), G); foil(b, part(W, .84, 1), 't'); seams(b, foil, W, [[.72, .1, .82]]); foil(b, lift(part(W, .45, .4525), .003), NZ2, { r: [.72, 1] });
      const L = post(z0, s, [[.0, 10.05, 5.62, 6.32, .1], [.1, 10.16, 5.66, 6.34, .1], [.98, 10.3, 6.12, 6.42, .09]]); fin(b, L, 't'); b.box(.05, .05, .1, s * 10.1, Y + .02, z0 - 5.62, s > 0 ? RED : GRN);
      const V = panel(z0, s, [[.24, .12, 8.35, 9.6, .1], [3.32, 2.24, 8.95, 9.68, .1]]); foil(b, part(V, 0, .7), G); foil(b, part(V, .7, 1), 't'); seams(b, foil, V, [[.72, .08, .95]]);
      b.cyl(.09, .34, s * .3, Y + .02, z0 - 9.95, IRON, { rx: HP + .1, ry: -s * .5, seg: 10 }); b.cyl(.07, .02, s * .36, Y + .02, z0 - 10.12, 'k', { rx: HP, seg: 10 });
      for (const [x, k] of [[1.4, 1], [2.35, 1], [3.3, 0]]) { hang(b, s * x, Y - .24, z0 - 5.6, .9, D); if (k) { b.box(.4, .05, .7, s * x, Y - .5, z0 - 5.6, 'd', { bevel: 0 }); for (const q of [-.14, .14]) missile(b, s * x + q, Y - .63, z0 - 6.5, 1.75, .075, WH, [[.03, 2.6, .12], [.45, 2.6, .1]]); } else { b.lathe([[.001, -.8], [.1, -.76], [.14, -.3], [.14, .4], [.08, .74], [.001, .82]], s * x, Y - .62, z0 - 5.6, flat(0x6f7a66, .6, .1), { seg: 12, crease: .9 }); for (const a of [PI / 4, -PI / 4]) b.box(.5, .02, .22, s * x, Y - .62, z0 - 6.24, 'd', { rz: a, bevel: 0 }); } }
    });
    fin(b, post(z0, 1, [[-1.2, 0, 8.25, 8.98, .09], [-.4, 0, 8.02, 8.95, .09]]), G); pusher(b, Y + .08, z0 - 10.25, 1.05, 3, .2);
    b.part('body'); b.meta.muzzle = [1.4, Y - .63, .6]; b.meta.muzzle2 = [-1.4, Y - .63, .6]; b.meta.mh = 3.6; grow(b, .44);
  },
  /* Saetbyol-9: about 9.5 m by 20 m. Swollen satellite nose, slim body, straight wing, V tail with a keel fin; plain pale grey as displayed */
  saetbyol9(b) {
    const G = met(0x99a19d, .2, .55), D = met(0x737b78, .2, .55), z0 = 4.6;
    const R = at(z0, [[0, .14, -.12, .06, 2], [.2, .6, -.34, .34, 2], [.7, .98, -.46, .62, 2.1], [1.4, 1.16, -.5, .74, 2.2], [2.3, 1.12, -.5, .64, 2.3], [3.2, 1.02, -.5, .38, 2.4], [4.2, .96, -.5, .3, 2.5], [6.6, .88, -.46, .3, 2.5], [7.8, .68, -.32, .28, 2.4], [8.6, .5, -.2, .24, 2.2]]); b.loft(R, 0, 0, 0, G, { crease: 1.1 });
    ball(b, 0, Y - .78, z0 - 1.55, .28); b.cyl(.05, .03, 0, Y + .04, z0 - .12, EYE, { rx: HP, seg: 10 }); b.box(.03, .3, .2, 0, Y + .42, z0 - 4.4, D, { bevel: 0, rx: -.3 }); blk(b, [[.15, Y + .28, z0 - 6.1], [.2, Y + .28, z0 - 7.6], [.13, Y + .52, z0 - 6.2], [.1, Y + .36, z0 - 7.6]], G, .03); b.box(.22, .14, .02, 0, Y + .41, z0 - 6.13, 'k', { bevel: 0 });
    S2(s => {
      const W = panel(z0, s, [[.3, -.2, 3.75, 5.35, .14], [3, -.12, 3.95, 5.2, .14], [10, .06, 4.45, 5.1, .12]]); foil(b, part(W, 0, .8), G); foil(b, part(W, .8, 1), 't'); seams(b, foil, W, [[.72, .1, .78]]); foil(b, lift(part(W, .45, .4525), .003), NZ2, { r: [.72, 1] }); b.box(.05, .05, .1, s * 9.98, Y + .06, z0 - 4.45, s > 0 ? RED : GRN);
      const V = panel(z0, s, [[.2, .1, 7.1, 8.3, .1], [2.5, 1.85, 7.6, 8.35, .1]]); foil(b, part(V, 0, .62), G); foil(b, part(V, .62, 1), 't'); seams(b, foil, V, [[.7, .08, .95]]);
      for (const [x, n] of [[1.6, 2], [2.8, 1]]) { hang(b, s * x, Y - .22, z0 - 4.6, .9, D); if (n > 1) b.box(.42, .05, .6, s * x, Y - .46, z0 - 4.6, 'd', { bevel: 0 }); for (const q of n > 1 ? [-.15, .15] : [0]) missile(b, s * x + q, Y - .59, z0 - 5.5, 1.75, .08, WH, [[.03, 2.6, .12], [.45, 2.6, .1]]); }
    });
    fin(b, post(z0, 1, [[-1.05, 0, 7.45, 8.05, .09], [-.3, 0, 7.05, 8.1, .09]]), G); pusher(b, Y + .02, z0 - 8.65, .95, 3, .2);
    b.part('body'); b.meta.muzzle = [1.6, Y - .59, .6]; b.meta.muzzle2 = [-1.6, Y - .59, .6]; b.meta.mh = 3.4; grow(b, .45);
  },
  /* Orlan-10: 3.1 m by 1.85 m. Closed square-shouldered cowl with one cylinder showing, cooling vent, tapering tail cone, big fin with a
     long fillet, low tailplane, one small round camera under the nose */
  orlan10(b) {
    const G = flat(0xa3aaa8, .6, .1), D = flat(0x6b7472, .6, .12), z0 = .82, y = .36;
    const R = spl([[.05, .1, -.07, .05, 2.6], [.07, .19, -.105, .085, 3.2], [.2, .22, -.12, .1, 3.2], [.5, .235, -.125, .115, 2.8], [.85, .22, -.115, .11, 2.4], [1.1, .16, -.075, .085, 2.2], [1.5, .1, -.04, .05, 2], [1.82, .055, -.025, .025, 2]], 4).map(([s, w, p, q, e]) => fus(z0 - s, w, y + p, y + q, e, 0, 22)); b.loft(R, 0, 0, 0, G, { crease: 1 });
    for (const [s, k] of [[.3, 1.012], [.92, 1.02], [1.12, 1.03]]) { const a = R.reduce((m, c) => Math.abs(c.at - z0 + s) < Math.abs(m.at - z0 + s) ? c : m), m = a.pts.reduce((v, p) => v + p[1], 0) / a.pts.length; b.loft([0, .008].map(d => ({ at: a.at - d, pts: a.pts.map(p => [p[0] * k, m + (p[1] - m) * k]) })), 0, 0, 0, D, { crease: 1 }); }
    b.cyl(.045, .02, 0, y - .02, z0 - .05, 'k', { rx: HP, seg: 12 }); b.lathe([[.034, -.01], [.03, .03], [.001, .055]], 0, y, z0 + .01, 'd', { seg: 10 }); prop(b, 0, y, z0, .24, 2, .045, 'k'); b.part('body');
    S2(s => {
      b.cyl(.036, .014, s * .114, y + .02, z0 - .34, D, { rz: HP, seg: 14 }); b.cyl(.012, .02, s * .114, y + .02, z0 - .34, 'k', { rz: HP, seg: 8 }); for (let i = 0; i < 4; i++) b.box(.017, .006, .064, s * .114, y + .02, z0 - .34, 'k', { rx: i * PI / 4, bevel: 0 });
      b.box(.016, .05, .085, s * .108, y - .01, z0 - .19, 'k', { bevel: 0 }); for (let i = 0; i < 3; i++) b.box(.024, .007, .06, s * .108, y - .025 + i * .016, z0 - .19, IRON, { bevel: 0 });
      const P = [[0, .115, .46, .84, .12], [.95, .135, .48, .82, .12], [1.35, .15, .52, .78, .12], [1.5, .155, .57, .75, .11], [1.55, .16, .63, .72, .1]].map(([x, h, a, c, t]) => ({ x: s * x, y: y + h, z: z0 - a, c: c - a, t })); foil(b, part(P, 0, .5), G); foil(b, part(P, .5, .82), 't'); foil(b, part(P, .82, 1), G); seams(b, foil, P, [[.76, .1, .8]], D); foil(b, lift(part(P, .36, .366), .0015), NZ2);
      const T = [[0, .0, 1.56, 1.84], [.5, .02, 1.64, 1.84], [.57, .025, 1.7, 1.82]].map(([x, h, a, c]) => ({ x: s * x, y: y + h, z: z0 - a, c: c - a, t: .08 })); foil(b, T, G); seams(b, foil, T, [[.68, .08, .85]], D);
    });
    const V = [[.02, 1.08, 1.84, .03], [.07, 1.32, 1.845, .045], [.15, 1.48, 1.85, .06], [.27, 1.61, 1.85, .07], [.31, 1.67, 1.84, .07]].map(([h, a, c, t]) => ({ y: y + h, x: 0, z: z0 - a, c: c - a, t })); fin(b, part(V, 0, .4), G); fin(b, part(V, .4, 1), 't'); b.cyl(.004, .2, .03, y + .2, z0 - 1.0, 'm', { seg: 4 }); b.cyl(.026, .03, 0, y - .14, z0 - .36, 'k', { rz: HP, seg: 14 }); b.cyl(.012, .034, 0, y - .14, z0 - .36, LENS, { rz: HP, seg: 10 }); b.box(.02, .04, .03, 0, y - .12, z0 - .38, G, { bevel: 0 });
    b.meta.mh = .85; grow(b, 1.35);
  },
  /* Lancet-3: 1.65 m by about 1 m. Chamfered square tube, ball seeker with a flat face on a black collar, two broad X wing sets of equal
     size, bare motor and a small pusher propeller */
  lancet3(b) {
    const G = flat(0x929c9f, .5, .15), YL = 0xc9a22c, z0 = .82, y = .42, sq = (a, r, k = .042) => ({ at: z0 - a, pts: S.rr(r * 2, r * 2, k, y, 0, 2) });
    b.loft([sq(.2, .05, .04), sq(.24, .066), sq(1.28, .066), sq(1.42, .05, .036), sq(1.47, .036, .03)], 0, 0, 0, G, { crease: .5 }); b.cyl(.056, .05, 0, y, z0 - .185, 'k', { rx: HP, seg: 18 });
    b.lathe([[.04, -.078], [.06, -.062], [.078, -.034], [.084, 0], [.08, .03], [.069, .054], [.055, .07], [.001, .071]], 0, y, z0 - .1, G, { seg: 22, crease: .8 }); b.cyl(.044, .008, 0, y, z0 - .028, EYE, { rx: HP, seg: 18 }); b.box(.028, .022, .005, 0, y + .01, z0 - .023, LENS, { bevel: 0 });
    for (const a of [.3, .87]) b.loft([sq(a, .0675), sq(a + .014, .0675)], 0, 0, 0, YL, { crease: .5 }); b.box(.06, .008, .5, 0, y + .068, z0 - .55, flat(0x7b8588, .5, .15), { bevel: 0 }); b.cyl(.016, .04, 0, y + .085, z0 - .42, 'k', { seg: 10 });
    four(a => {
      const f = [[.04, .53, .8, .06], [.4, .55, .8, .07], [.46, .6, .79, .06]], r = [[.04, 1.17, 1.49, .05], [.38, 1.2, 1.47, .06], [.46, 1.27, 1.42, .05]]; const cut = (q, u) => { const [p, n] = q, k = u; return p.map((v, i) => v + (n[i] - v) * k); };
      vane(b, z0, y, a, [f[0], cut(f, .62)], G); vane(b, z0, y, a, [cut(f, .62), f[1], f[2]], 't'); vane(b, z0, y, a, r, G); vane(b, z0, y, a, [[.12, .5, .806, .002], [.123, .5, .806, .002]], NZ2, { r: [.8, 1] });
    });
    b.cyl(.034, .1, 0, y, z0 - 1.53, 'k', { rx: HP, seg: 14 }); b.cyl(.04, .014, 0, y, z0 - 1.475, 0xa83226, { rx: HP, seg: 14 }); b.cyl(.012, .09, 0, y, z0 - 1.61, 'm', { rx: HP, seg: 8 }); prop(b, 0, y, z0 - 1.61, .165, 2, .032, 'k'); b.part('body'); b.meta.mh = .95; grow(b, 1.52);
  },
  /* North Korean X-wing munition. The state photographs are blurred, so only what they show: white tube, black dome, large X wing ahead of a small X tail */
  kamik2(b) {
    const G = flat(0xd3d6d2, .55, .08), D = flat(0x8d938f, .6, .1), z0 = .95, y = .5; b.lathe([[.001, -1.78], [.05, -1.78], [.075, -1.6], [.088, -1.2], [.088, -.2], [.08, -.13], [.001, -.13]], 0, y, z0, G, { seg: 20, crease: .7 }); b.lathe([[.081, -.14], [.076, -.06], [.045, -.012], [.001, 0]], 0, y, z0, 'k', { seg: 18, crease: 1 }); for (const a of [.3, 1.05]) b.lathe([[.086, -a - .02], [.0895, -a - .02], [.0895, -a], [.086, -a]], 0, y, z0, D, { seg: 20, crease: .4 });
    four(a => { const q = [[.06, .52, .84, .06], [.36, .56, .83, .06], [.56, .585, .82, .06]]; vane(b, z0, y, a, q.slice(0, 2), G); vane(b, z0, y, a, q.slice(1), 't'); vane(b, z0, y, a, [[.05, 1.4, 1.62, .06], [.29, 1.45, 1.62, .06]], G); });
    b.cyl(.036, .08, 0, y, z0 - 1.82, 'k', { rx: HP, seg: 12 }); b.cyl(.013, .09, 0, y, z0 - 1.88, 'm', { rx: HP, seg: 8 }); prop(b, 0, y, z0 - 1.88, .2, 2, .036, 'k'); b.part('body'); b.meta.mh = 1.1; grow(b, 1.45);
  },
  /* Geran-2: 3.5 m by 2.5 m. Dark delta on a fat body, straight trailing edge, tall fins above and below the tips, engine and wooden
     propeller out in the open behind */
  geran3(b) {
    const K = flat(0x30363a, .6, .15), K2 = flat(0x475056, .6, .15), GR = flat(0x5d666a, .6, .12), z0 = 1.75, y = .36;
    b.lathe([[.001, -3.02], [.12, -3.02], [.17, -2.8], [.2, -2.2], [.21, -1.1], [.205, -.62]], 0, y, z0, K, { seg: 24, crease: .8 }); b.lathe([[.205, -.63], [.19, -.35], [.14, -.14], [.07, -.03], [.001, 0]], 0, y, z0, GR, { seg: 22, crease: 1.1 }); b.lathe([[.2, -.66], [.212, -.66], [.212, -.6], [.2, -.6]], 0, y, z0, 'k', { seg: 24, crease: .4 });
    S2(s => {
      const P = [[.1, .66, 2.98, .075], [.3, 1.02, 2.98, .085], [1.24, 2.5, 2.95, .11]].map(([x, a, c, t]) => ({ x: s * x, y: y - .05, z: z0 - a, c: c - a, t })); foil(b, part(P, 0, .74), K); foil(b, part(P, .74, 1), 't'); for (const [u, v] of [[.26, .7], [.76, 1.18]]) b.box((v - u), .052, .012, s * (u + v) / 2, y - .05, z0 - 2.74, K2, { bevel: 0 }); b.box(.012, .06, .2, s * .73, y - .05, z0 - 2.85, K2, { bevel: 0 });
      fin(b, [[-.32, 2.76, 2.98, .08], [-.05, 2.48, 2.96, .1], [.36, 2.72, 3.02, .08]].map(([h, a, c, t]) => ({ y: y + h, x: s * 1.25, z: z0 - a, c: c - a, t })), 't');
      for (const q of [3.0, 3.18]) { b.cyl(.05, .17, s * .14, y + .02, z0 - q, IRON, { rz: HP, seg: 10 }); for (let i = 0; i < 4; i++) b.cyl(.066, .009, s * (.1 + i * .033), y + .02, z0 - q, 'm', { rz: HP, seg: 12 }); }
    });
    b.box(.13, .03, .34, 0, y + .205, z0 - 1.5, K2, { bevel: 0 }); b.box(.09, .035, .09, 0, y + .215, z0 - 2.1, 'k', { bevel: 0 }); b.box(.09, .035, .09, 0, y + .205, z0 - 2.35, 'k', { bevel: 0 }); b.cyl(.06, .36, 0, y, z0 - 3.16, IRON, { rx: HP, seg: 12 }); prop(b, 0, y, z0 - 3.36, .4, 2, .075, [0x7d5b36, 0, 0, 0, 0, .6]); b.lathe([[.05, .05], [.05, -.05], [.001, -.12]], 0, y, z0 - 3.36, 'd', { seg: 10 });
    b.part('body'); b.meta.mh = 1; grow(b, 1.22);
  },
});
