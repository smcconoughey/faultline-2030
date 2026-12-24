/* Uncrewed aircraft of China, Russia and North Korea, in metres from maker's boards, drawings and photographs. Stations are metres
   back from the nose; grow() sets the size at the end. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { DRONE, PLANE, naca, foil, fin, fus, missile, spl, prop, mix } from './air.js';
import { IRON, LENS, plate, flat, grow, S2 } from './east_kit.js';
import { hull, body, paint, panel, post, part, lift, seams, met as met0, WH, EYE, NZ2, RED } from './east_jets.js';

/* smooth composite skin, without the plates and louvres of steel */
const met = (...a) => [...met0(...a).slice(0, 6), -1];
const GRN = [0x20e050, 0, 0, 0, .8, .4], Y = 1.55, CAP = met(0xaab4b6, .15, .5);
const at = (z0, rows, n = 22, k = 3) => spl(rows, k).map(([s, w, yb, yt, e]) => fus(z0 - s, w, Y + yb, Y + yt, e ?? 2.2, 0, n));
/* blade of a cruciform set: sections [radius, leading edge, trailing edge, thickness] turned by a round the body axis */
const vane = (b, z0, y, a, rows, col, o = {}) => b.loft(rows.map(([r, l, t, q = .08]) => ({ at: r, pts: naca(z0 - l, t - l, q, 0, -1, 0, ...(o.r || [])) })), 0, y, 0, col, { axis: 'x', crease: 1.1, rz: a });
const four = (f, a0 = PI / 4) => { for (let i = 0; i < 4; i++) f(a0 + i * HP, i); };
const ball = (b, x, y, z, r) => { b.cyl(r * .72, r * .7, x, y + r * .8, z, 'd', { seg: 14 }); b.sph(r, x, y, z, CAP, { seg: 18 }); b.box(r * .9, r * .75, r * .1, x, y - r * .1, z + r * .93, EYE, { bevel: 0 }); b.box(r * .3, r * .3, r * .06, x + r * .22, y, z + r, LENS, { bevel: 0 }); };
const hang = (b, x, y, z, L, col, d = .22) => plate(b, [[z + L / 2, y], [z - L / 2, y], [z - L * .38, y - d], [z + L * .3, y - d]], x - .04, x + .04, col, .012);
const pusher = (b, y, z, r, n, c, k = 1) => { b.lathe([[c * 1.05, .2], [c, 0], [c * .7, -c * 1.1 * k], [c * .3, -c * 1.9 * k], [.001, -c * 2.2 * k]], 0, y, z, CAP, { seg: 16, crease: 1 }); prop(b, 0, y, z - c * .5, r, n, r * .17, 'k'); };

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
  /* Wing Loong II: 11 m by 20.5 m, from the maker's board and two photographs, one of each side. Humped nose with a chine, pale above it
     and grey below, slim body, swept V tail over one keel fin, tapered winglets, long spinner. The wing is level as in flight */
  wingloong2(b) {
    const G = met(0x8a949a, .25, .5), U = met(0xb0b8bb, .2, .5), D = met(0x6d777d, .25, .5), z0 = 5.4;
    const F = hull(z0, { round: 1, w: [[0, .03], [.12, .15], [.35, .29], [.8, .42], [1.5, .52], [2.3, .55], [3.6, .54], [6.6, .52], [7.8, .47], [8.8, .39], [9.6, .3], [10.24, .21]], u: [[0, .03], [.25, .16], [.6, .33], [1, .54], [1.55, .74], [2.1, .81], [2.7, .74], [3.3, .64], [4, .6], [7.4, .62], [8.6, .5], [9.5, .28], [10.24, .19]], l: [[0, .03], [.12, .14], [.35, .3], [1, .37], [2.8, .36], [4.4, .34], [6.3, .29], [7.4, .24], [8.6, .2], [10.24, .19]], c: [[0, -.25], [.6, -.2], [7.4, -.2], [8.6, -.09], [9.5, .11], [10.24, .25]], e: [[0, 2], [2, 2.1], [4, 2.5], [8, 2.5], [10.24, 2]], f: [[0, 2], [1, 2.8], [7, 2.8], [9, 2.3], [10.24, 2]] });
    body(b, F, 0, 10.24, U, .3); paint(b, F, .1, 9.4, () => [-PI + .03, -.03], G, .012, .4); for (const s of [4.3, 7.4, 9.4]) paint(b, F, s, s + .025, () => [-HP + .02, HP * 3 - .02], D, .014, 1, 24);
    ball(b, 0, Y - .8, z0 - 1.68, .24); b.cyl(.05, .03, 0, Y - .16, z0 - .13, EYE, { rx: HP, seg: 10 }); b.box(.1, .05, .22, 0, Y + .415, z0 - 5.2, D, { bevel: .015 });
    b.lathe([[.085, -.1], [.1, 0], [.12, -.01], [.125, -.3], [.1, -.75], [.04, -1.1]], 0, Y + .43, z0 - 8.08, U, { seg: 16, crease: .8 }); b.cyl(.09, .02, 0, Y + .43, z0 - 8.13, 'k', { rx: HP, seg: 14 });
    S2(s => {
      const W = panel(z0, s, [[.3, -.16, 4.4, 6.75, .13], [.9, -.15, 4.86, 6.62, .14], [4, -.1, 5.1, 6.46, .14], [10, .02, 5.58, 6.28, .12]]); foil(b, part(W, 0, .84), U); foil(b, part(W, .84, 1), 't'); seams(b, foil, W, [[.72, .1, .82]]); foil(b, lift(part(W, .45, .4525), .003), NZ2, { r: [.72, 1] });
      const L = post(z0, s, [[.02, 9.98, 5.58, 6.28, .1], [.1, 10.08, 5.6, 6.26, .1], [.92, 10.48, 5.81, 5.99, .1]]); fin(b, L, 't'); b.box(.05, .05, .1, s * 10.05, Y + .04, z0 - 5.58, s > 0 ? RED : GRN);
      const V = panel(z0, s, [[.24, .1, 8.27, 9.64, .1], [3.3, 2.22, 9.02, 9.8, .1]]); foil(b, part(V, 0, .7), U); foil(b, part(V, .7, 1), 't'); seams(b, foil, V, [[.72, .08, .95]]);
      b.cyl(.085, .34, s * .27, Y + .27, z0 - 9.95, IRON, { rx: HP, ry: -s * .4, seg: 12 }); b.cyl(.065, .02, s * .338, Y + .27, z0 - 10.11, 'k', { rx: HP, ry: -s * .4, seg: 10 });
      for (const [x, k] of [[1.4, 1], [2.35, 1], [3.3, 0]]) { hang(b, s * x, Y - .2, z0 - 5.6, .9, D); if (k) { b.box(.4, .05, .7, s * x, Y - .46, z0 - 5.6, 'd', { bevel: 0 }); for (const q of [-.14, .14]) missile(b, s * x + q, Y - .59, z0 - 6.5, 1.75, .075, WH, [[.03, 2.6, .12], [.45, 2.6, .1]]); } else { b.lathe([[.001, -.8], [.1, -.76], [.14, -.3], [.14, .4], [.08, .74], [.001, .82]], s * x, Y - .58, z0 - 5.6, flat(0x6f7a66, .6, .1), { seg: 12, crease: .9 }); for (const a of [PI / 4, -PI / 4]) b.box(.5, .02, .22, s * x, Y - .58, z0 - 6.24, 'd', { rz: a, bevel: 0 }); } }
    });
    fin(b, post(z0, 1, [[-.93, 0, 8.72, 9.44, .08], [-.2, 0, 8.24, 9.52, .08]]), G); pusher(b, Y + .25, z0 - 10.3, 1.05, 3, .2, 1.6);
    b.part('body'); b.meta.muzzle = [1.4, Y - .59, .6]; b.meta.muzzle2 = [-1.4, Y - .59, .6]; b.meta.mh = 3.6; grow(b, .44);
  },
  /* Saetbyol-9: about 9 m by 20 m, proportions measured from a display picture and a parade picture. Swollen nose on a shallow body, grey
     above the chine and pale below, engine nacelle riding on the tail, wide V tail with a keel fin, aerial ball on a mast */
  saetbyol9(b) {
    const G = met(0x8f9794, .2, .55), P = met(0xc4cac7, .2, .55), D = met(0x6b7370, .2, .55), M = met(0x272b2e, .3, .5), z0 = 4.6;
    const F = hull(z0, { round: 1, w: [[0, .04], [.12, .2], [.35, .34], [.75, .45], [1.4, .5], [2.5, .48], [6.3, .44], [7.5, .36], [8.3, .27], [8.72, .2]], u: [[0, .04], [.12, .15], [.35, .27], [.65, .41], [1.05, .54], [1.45, .57], [2.05, .45], [2.65, .28], [3.3, .25], [6.2, .28], [8.72, .2]], l: [[0, .04], [.12, .16], [.35, .25], [.8, .28], [2.7, .23], [4.8, .2], [6.5, .23], [7.3, .25], [8.72, .15]], c: [[0, -.3], [2, -.34], [3.7, -.24], [6.5, -.1], [8.72, .08]], e: [[0, 2], [2, 2.1], [3.5, 2.6], [8.72, 2.1]], f: [[0, 2], [1, 2.6], [7, 2.6], [8.72, 2]] });
    body(b, F, 0, 8.72, G, .3); paint(b, F, .08, 8.5, () => [-PI + .03, -.03], P, .012, .4); paint(b, F, 2.75, 2.775, () => [-HP + .02, HP * 3 - .02], D, .014, 1, 24);
    b.loft(spl([[6.36, .27, .25, .51, 2], [6.6, .4, .1, .57, 2.2], [7.4, .56, .02, .66, 2.4], [8.2, .48, -.02, .56, 2.3], [8.76, .34, -.06, .32, 2]], 3).map(([s, w, p, q, e]) => fus(z0 - s, w, Y + p, Y + q, e, 0, 22)), 0, 0, 0, G, { crease: 1 }); b.cyl(.105, .02, 0, Y + .38, z0 - 6.355, 'k', { rx: HP, seg: 14 });
    ball(b, 0, Y - .87, z0 - 1.3, .23); b.cyl(.05, .03, 0, Y - .24, z0 - .1, EYE, { rx: HP, seg: 10 }); b.lathe([[.001, .1], [.13, .05], [.19, -.04], [.16, -.14], [.001, -.2]], 0, Y - .52, z0 - 3.25, P, { axis: 'y', seg: 16, crease: 1.2 }); b.cyl(.035, .3, 0, Y + .12, z0 - 3.35, D, { seg: 8 }); b.sph(.15, 0, Y + .33, z0 - 3.35, P, { seg: 16 }); plate(b, [[z0 - 3.72, Y], [z0 - 3.92, Y], [z0 - 4.16, Y + .5], [z0 - 4.05, Y + .5]], -.015, .015, D, .005);
    S2(s => {
      const W = panel(z0, s, [[.3, -.07, 3.7, 5.65, .13], [.8, -.05, 3.9, 5.6, .14], [3.5, -.03, 4.08, 5.45, .14], [9.95, .04, 4.58, 5.1, .12]]); foil(b, part(W, 0, .8), G); foil(b, part(W, .8, 1), 't'); seams(b, foil, W, [[.74, .1, .78]]); foil(b, lift(part(W, .45, .4525), .003), NZ2, { r: [.74, 1] }); b.box(.05, .05, .1, s * 9.93, Y + .04, z0 - 4.58, s > 0 ? RED : GRN);
      const V = panel(z0, s, [[.24, .1, 6.85, 7.75, .1], [3.2, 1.79, 7.9, 8.47, .1]]); foil(b, part(V, 0, .66), G); foil(b, part(V, .66, 1), 't'); seams(b, foil, V, [[.7, .1, .95]]);
      for (const [x, n] of [[1.4, 1], [2.15, 2]]) { hang(b, s * x, Y - .1, z0 - 4.7, .9, P, .4); if (n > 1) b.box(.42, .05, .6, s * x, Y - .5, z0 - 4.7, 'd', { bevel: 0 }); for (const q of n > 1 ? [-.15, .15] : [0]) missile(b, s * x + q, Y - .62, z0 - 5.6, 1.75, .085, M, [[.03, 2.6, .12], [.45, 2.6, .1]]); }
    });
    fin(b, post(z0, 1, [[-.95, 0, 7.42, 8.2, .08], [-.15, 0, 7.02, 8.24, .08]]), P); pusher(b, Y + .11, z0 - 8.78, 1.05, 3, .19);
    b.part('body'); b.meta.muzzle = [2.15, Y - .62, .6]; b.meta.muzzle2 = [-2.15, Y - .62, .6]; b.meta.mh = 3.4; grow(b, .45);
  },
  /* Orlan-10: 2 m by 3.1 m, measured in four photographs. Flat-nosed cowl with a cylinder showing in a teardrop opening, round vent, flat
     back over a rising belly, straight trailing edges, big fin with a long fillet, small tailplane */
  orlan10(b) {
    const G = flat(0xa3aaa8, .6, .1), D = flat(0x6b7472, .6, .12), z0 = .82, y = .36;
    const R = spl([[.02, .1, -.095, .035, 2.6], [.04, .15, -.118, .055, 3.2], [.12, .172, -.126, .066, 3.2], [.3, .185, -.124, .075, 3], [.6, .195, -.106, .085, 2.8], [.8, .185, -.098, .088, 2.6], [1.0, .16, -.083, .082, 2.4], [1.17, .13, -.059, .075, 2.2], [1.4, .092, -.035, .074, 2], [1.64, .064, -.015, .056, 2], [1.94, .04, .0, .038, 2]], 4).map(([s, w, p, q, e]) => fus(z0 - s, w, y + p, y + q, e, 0, 22)); b.loft(R, 0, 0, 0, G, { crease: 1 });
    for (const [s, k] of [[.257, 1.014], [1.126, 1.03], [1.16, 1.03]]) { const a = R.reduce((m, c) => Math.abs(c.at - z0 + s) < Math.abs(m.at - z0 + s) ? c : m), m = a.pts.reduce((v, p) => v + p[1], 0) / a.pts.length; b.loft([0, .006].map(d => ({ at: a.at - d, pts: a.pts.map(p => [p[0] * k, m + (p[1] - m) * k]) })), 0, 0, 0, D, { crease: 1 }); }
    b.lathe([[.026, -.03], [.026, .005], [.02, .025], [.001, .035]], 0, y, z0, 'm', { seg: 12 }); prop(b, 0, y, z0 - .012, .17, 2, .034, 'k'); b.part('body');
    S2(s => {
      b.cyl(.036, .012, s * .091, y - .014, z0 - .305, D, { rz: HP, seg: 16 }); b.cyl(.03, .013, s * .092, y - .014, z0 - .305, 'k', { rz: HP, seg: 16 }); for (let i = 0; i < 4; i++) b.box(.016, .005, .062, s * .092, y - .014, z0 - .305, G, { rx: i * PI / 4, bevel: 0 });
      plate(b, [[z0 - .15, y - .062], [z0 - .165, y - .078], [z0 - .21, y - .07], [z0 - .238, y - .034], [z0 - .22, y - .026]], s * .07, s * .0925, 'k', .002); b.cyl(.017, .022, s * .087, y - .05, z0 - .196, IRON, { rz: HP, seg: 10 }); for (let i = 0; i < 3; i++) b.cyl(.021, .003, s * (.085 + i * .006), y - .05, z0 - .196, 'm', { rz: HP, seg: 10 });
      const P = [[0, .082, .45, .775, .12], [.36, .094, .46, .775, .12], [1.0, .112, .52, .77, .12], [1.38, .124, .572, .755, .11], [1.49, .128, .605, .75, .1], [1.545, .13, .655, .74, .09]].map(([x, h, a, c, t]) => ({ x: s * x, y: y + h, z: z0 - a, c: c - a, t })); foil(b, part(P, 0, .54), G); foil(b, part(P, .54, .84), 't'); foil(b, part(P, .84, 1), G); seams(b, foil, P, [[.78, .24, .66]], D); foil(b, lift(part(P, .23, .234), .0015), NZ2);
      const T = [[0, .01, 1.68, 1.87], [.34, .015, 1.71, 1.87], [.4, .016, 1.735, 1.868], [.435, .017, 1.78, 1.86]].map(([x, h, a, c]) => ({ x: s * x, y: y + h, z: z0 - a, c: c - a, t: .09 })); foil(b, T, G); seams(b, foil, T, [[.7, .1, .85]], D);
    });
    const V = [[.02, 1.26, 1.915, .025], [.07, 1.375, 1.905, .035], [.124, 1.465, 1.89, .05], [.2, 1.556, 1.87, .06], [.28, 1.655, 1.852, .06], [.305, 1.69, 1.845, .06], [.315, 1.725, 1.83, .06]].map(([h, a, c, t]) => ({ y: y + h, x: 0, z: z0 - a, c: c - a, t })); fin(b, part(V, 0, .4), G); fin(b, part(V, .4, 1), 't'); b.cyl(.013, .03, 0, y + .086, z0 - .315, 'k', { seg: 10 }); b.cyl(.026, .03, 0, y - .145, z0 - .34, 'k', { rz: HP, seg: 14 }); b.cyl(.012, .034, 0, y - .145, z0 - .34, LENS, { rz: HP, seg: 10 }); b.box(.02, .04, .03, 0, y - .128, z0 - .36, G, { bevel: 0 });
    b.meta.mh = .85; grow(b, 1.35);
  },
  /* Lancet-3: 1.65 m long, 0.9 m across, from the maker's drawing and two photographs. Rounded square tube, ball seeker on a black collar,
     two X wing sets laid 31 degrees from level: straight broad ones in front, larger ones with clipped corners behind, bare motor */
  lancet3(b) {
    const G = flat(0x929c9f, .5, .15), YL = 0xc9a22c, z0 = .82, y = .42, sq = (a, r, k = .036) => ({ at: z0 - a, pts: S.rr(r * 2, r * 2, k, y, 0, 2) });
    b.loft([sq(.165, .05, .044), sq(.24, .058, .046), sq(.31, .065), sq(1.18, .065), sq(1.44, .05, .032), sq(1.5, .034, .03)], 0, 0, 0, G, { crease: .5 }); b.cyl(.0545, .035, 0, y, z0 - .165, 'k', { rx: HP, seg: 20 });
    b.lathe([[.048, -.075], [.059, -.055], [.0645, -.025], [.0645, .005], [.059, .035], [.049, .058], [.036, .074], [.001, .075]], 0, y, z0 - .08, G, { seg: 24, crease: .8 }); b.cyl(.034, .008, 0, y - .004, z0 - .006, EYE, { rx: HP, seg: 18 }); b.box(.024, .018, .005, 0, y + .004, z0 - .002, LENS, { bevel: 0 });
    for (const [a, r] of [[.252, .061], [.812, .0665]]) b.loft([sq(a, r, a < .5 ? .045 : .036), sq(a + .011, r + (a < .5 ? .001 : 0), a < .5 ? .045 : .036)], 0, 0, 0, YL, { crease: .5 }); for (const [a, L] of [[.41, .27], [1.0, .3]]) b.box(.07, .006, L, 0, y + .0645, z0 - a, flat(0x7b8588, .5, .15), { bevel: 0 }); for (const a of [.41, 1.275]) b.cyl(.016, .036, 0, y + .076, z0 - a, 'k', { seg: 12 });
    for (const a of [.54, PI - .54, PI + .54, -.54]) {
      const f = [[.05, .528, .782, .06], [.43, .513, .781, .07], [.45, .53, .775, .05]], r = [[.05, 1.19, 1.443, .06], [.45, 1.205, 1.475, .06], [.5, 1.232, 1.463, .055], [.53, 1.265, 1.42, .05]], cut = (q, u) => { const [p, n] = q; return p.map((v, i) => v + (n[i] - v) * u); };
      vane(b, z0, y, a, [f[0], cut(f, .62)], G); vane(b, z0, y, a, [cut(f, .62), f[1], f[2]], 't'); vane(b, z0, y, a, r, G);
      vane(b, z0, y, a, [cut(f, .22), cut(f, .225)].map(q => [...q.slice(0, 3), .068]), NZ2, { r: [.9, 1] }); for (const u of [.2, .72]) vane(b, z0, y, a, [cut(r, u), cut(r, u + .006)].map(q => [...q.slice(0, 3), .066]), NZ2, { r: [.86, 1] });
    }
    b.box(.05, .005, .075, 0, y + .0535, z0 - 1.4, met(0x8f9392, .5, .4), { rx: -.058, bevel: 0 }); b.cyl(.036, .014, 0, y, z0 - 1.51, 0xa83226, { rx: HP, seg: 16 }); b.cyl(.031, .09, 0, y, z0 - 1.56, 'k', { rx: HP, seg: 14 }); b.cyl(.011, .06, 0, y, z0 - 1.63, 'm', { rx: HP, seg: 8 }); prop(b, 0, y, z0 - 1.63, .185, 2, .034, [0x6f7064, 0, 0, 0, 0, .5]); b.part('body'); b.meta.mh = .95; grow(b, 1.52);
  },
  /* North Korean X-wing munition. The state photographs are blurred, so only what they show: white tube, black dome, large X wing ahead of a small X tail */
  kamik2(b) {
    const G = flat(0xd3d6d2, .55, .08), D = flat(0x8d938f, .6, .1), z0 = .95, y = .5; b.lathe([[.001, -1.78], [.05, -1.78], [.075, -1.6], [.088, -1.2], [.088, -.2], [.08, -.13], [.001, -.13]], 0, y, z0, G, { seg: 20, crease: .7 }); b.lathe([[.081, -.14], [.076, -.06], [.045, -.012], [.001, 0]], 0, y, z0, 'k', { seg: 18, crease: 1 }); for (const a of [.3, 1.05]) b.lathe([[.086, -a - .02], [.0895, -a - .02], [.0895, -a], [.086, -a]], 0, y, z0, D, { seg: 20, crease: .4 });
    four(a => { const q = [[.06, .52, .84, .06], [.36, .56, .83, .06], [.56, .585, .82, .06]]; vane(b, z0, y, a, q.slice(0, 2), G); vane(b, z0, y, a, q.slice(1), 't'); vane(b, z0, y, a, [[.05, 1.4, 1.62, .06], [.29, 1.45, 1.62, .06]], G); });
    b.cyl(.036, .08, 0, y, z0 - 1.82, 'k', { rx: HP, seg: 12 }); b.cyl(.013, .09, 0, y, z0 - 1.88, 'm', { rx: HP, seg: 8 }); prop(b, 0, y, z0 - 1.88, .2, 2, .036, 'k'); b.part('body'); b.meta.mh = 1.1; grow(b, 1.45);
  },
  /* Geran-2: 3.4 m by 2.5 m, checked against three photographs. Dark delta on a fat body that thins towards the engine, straight trailing
     edge with elevons, fins hanging as far below the tips as above, engine and wooden propeller out in the open behind */
  geran3(b) {
    const K = flat(0x30363a, .6, .15), K2 = flat(0x475056, .6, .15), GR = flat(0x5d666a, .6, .12), z0 = 1.75, y = .44, q = y - .055;
    const R = spl([[0, .02, -.035, -.015], [.03, .13, -.09, .035], [.1, .215, -.135, .075], [.22, .3, -.175, .12], [.4, .352, -.2, .148], [.6, .372, -.211, .16], [.85, .37, -.211, .16], [1.3, .345, -.2, .15], [2, .3, -.18, .125], [2.6, .25, -.155, .095], [2.92, .22, -.135, .08]], 3).map(([s, w, p, u]) => fus(z0 - s, w, y + p, y + u, 2.1, 0, 26));
    b.loft(R.filter(c => c.at >= z0 - .86), 0, 0, 0, GR, { crease: 1.1 }); b.loft(R.filter(c => c.at <= z0 - .84), 0, 0, 0, K, { crease: 1.1 }); b.loft([.8, .86].map(a => fus(z0 - a, .382, y - .217, y + .166, 2.1, 0, 26)), 0, 0, 0, 'k', { crease: .4 });
    S2(s => {
      const P = [[.08, .84, 2.9, .06], [.24, 1.0, 2.9, .075], [.28, 1.065, 3.08, .075], [1.17, 2.53, 3.08, .11], [1.235, 2.665, 3.06, .1], [1.25, 2.73, 3.04, .09]].map(([x, a, c, t]) => ({ x: s * x, y: q, z: z0 - a, c: c - a, t })); foil(b, part(P, 0, .74), K); foil(b, part(P, .74, 1), 't'); b.box(.86, .034, .012, s * .72, q, z0 - 2.885, K2, { bevel: 0 }); b.box(.012, .03, .18, s * .72, q, z0 - 2.98, K2, { bevel: 0 }); b.cyl(.012, .22, s * .74, q - .01, z0 - 1.68, 'm', { rx: HP, seg: 6 });
      fin(b, [[-.27, 2.84, 3.17, .06], [-.04, 2.7, 3.15, .07], [.155, 2.86, 3.19, .06]].map(([h, a, c, t]) => ({ y: y + h, x: s * 1.245, z: z0 - a, c: c - a, t })), 't');
      for (const a of [2.99, 3.13]) { b.cyl(.045, .13, s * .12, y - .015, z0 - a, IRON, { rz: HP, seg: 10 }); for (let i = 0; i < 4; i++) b.cyl(.06, .009, s * (.09 + i * .027), y - .015, z0 - a, 'm', { rz: HP, seg: 12 }); } b.cyl(.018, .06, s * .05, y + .07, z0 - 3.0, 'k', { seg: 8 });
    });
    b.box(.12, .02, .28, 0, y + .143, z0 - 1.5, K2, { bevel: 0, rx: -.03 }); b.box(.08, .03, .08, 0, y + .118, z0 - 2.1, 'k', { bevel: 0 }); b.box(.08, .03, .08, 0, y + .107, z0 - 2.35, 'k', { bevel: 0 }); b.cyl(.06, .3, 0, y - .015, z0 - 3.04, IRON, { rx: HP, seg: 14 }); prop(b, 0, y - .015, z0 - 3.21, .4, 2, .075, [0x7d5b36, 0, 0, 0, 0, .6]); b.lathe([[.055, .05], [.055, -.05], [.03, -.09], [.001, -.1]], 0, y - .015, z0 - 3.21, 'd', { seg: 12 });
    b.part('body'); b.meta.mh = 1; grow(b, 1.22);
  },
});
