/* Helicopters of Russia and China in metres, from three-view drawings and photographs. Stations are metres back from the nose. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { HELI, foil, fin, fus, spl, tyre, rocketPod, rotor, tailRotor } from './air.js';
import { bar } from './wheeled.js';
import { TAU, PD, IRON, LENS, blk, bx, chunk, plate, pane, onq, auto, flat, grow, S2 } from './east_kit.js';
import { hull, body, paint, panel, post, part, lift, seams, met, NZ2, RED } from './east_jets.js';

const Y = 1.55, GRN = [0x20e050, 0, 0, 0, .8, .4], BALL = met(0x23282a, .3, .4);
/* fuselage from side-view heights: rows [s, half width, bottom, widest line, top, roundness] */
const side = (z0, R) => { const k = f => R.map(q => [q[0], f(q)]); return hull(z0, { round: 1, w: k(q => q[1]), l: k(q => q[3] - q[2]), c: k(q => q[3] - Y), u: k(q => q[4] - q[3]), e: k(q => q[5]), f: k(q => q[6] ?? q[5]) }); };
/* flat window on the face q of a solid */
const win = (b, q, o, u0, u1, v0, v1, col = 'g') => pane(b, onq(q, u0, u1, v0, v1), .024, col, o);
const tubes = (b, x, y, z, L, r, nx, ny, px, py, cols) => { for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) { const u = x + (i - (nx - 1) / 2) * px, v = y - j * py; b.lathe([[.001, -L / 2], [r * .9, -L / 2], [r, -L / 2 + .06], [r, L / 2 - .08], [r * .92, L / 2], [r * .8, L / 2], [r * .75, L / 2 - .05], [.001, L / 2 - .05]], u, v, z, cols[(i + j) % cols.length], { seg: 10, crease: .6 }); b.cyl(r * .7, .02, u, v, z + L / 2 - .035, 'k', { rx: HP, seg: 10 }); } };

Object.assign(HELI, {
  /* Ka-52: 13.5 m body, 14.5 m rotors one above the other. Beaked spade nose with a black top, two crew abreast behind flat panes, sight ball
     under the chin, engines high beside the mast with big dust balls, deep boom, swept fin, end plates on the tailplane */
  ka52(b) {
    const z0 = 6.4, U = met(0x8d9a96, .15, .55), G = met(0x343b3a, .2, .5);
    const F = side(z0, [[0, .1, 1.05, 1.14, 1.2, 2], [.15, .4, .96, 1.16, 1.27, 2.2], [.5, .62, .84, 1.2, 1.4, 2.4], [1.0, .76, .7, 1.28, 1.57, 2.6], [1.6, .84, .6, 1.38, 1.78, 3], [2.4, .89, .54, 1.5, 2.0, 3.6], [3.6, .9, .5, 1.6, 2.5, 4], [4.6, .9, .5, 1.64, 2.74, 4], [5.8, .9, .54, 1.66, 2.8, 3.8], [7, .88, .74, 1.74, 2.82, 3.6], [8.4, .74, 1.05, 1.9, 2.8, 3.2], [10, .54, 1.42, 2.1, 2.78, 3], [11.6, .36, 1.72, 2.24, 2.74, 2.8], [12.9, .2, 1.92, 2.3, 2.66, 2.4]]);
    body(b, F, 0, 8.7, 'p', .5); body(b, F, 8.7, 9.6, 't', .5); body(b, F, 9.6, 12.9, 'p', .7);
    paint(b, F, .02, 1.7, s => [.34, PI - .34], G, .012, .3); paint(b, F, .3, 8.6, () => [-PI + .5, -.5], U, .01, .6); for (const s of [1.75, 4.32, 6.9]) paint(b, F, s, s + .03, () => [-.55, PI + .55], NZ2, .008, 1);
    /* cabin of flat panes under a rounded roof */
    const A = [.62, 1.72, z0 - 1.52], B = [.85, 1.72, z0 - 2.05], C = [.87, 1.76, z0 - 4.35], D = [.46, 2.8, z0 - 2.62], E = [.64, 2.8, z0 - 3.0], H = [.66, 2.86, z0 - 4.35], T = [.4, 2.98, z0 - 3.05], T2 = [.42, 3.02, z0 - 4.35]; blk(b, [A, B, C, D, E, H, T, T2], 'p', .035);
    S2(s => {
      const m = q => [q[0] * s, q[1], q[2]], z = q => [0, q[1], q[2]]; win(b, [z(A), m(A), m(D), z(D)], [0, .5, .9], .05, .93, .08, .93); win(b, [m(A), m(B), m(E), m(D)], [s * .7, .4, .6], .12, .9, .08, .92); win(b, [m(B), [s * .86, 1.74, z0 - 3.55], [s * .65, 2.83, z0 - 3.55], m(E)], [s, .25, 0], .06, .93, .12, .9); win(b, [z(T), [s * .38, 2.985, z0 - 3.1], [s * .4, 3.0, z0 - 3.75], [0, 3.0, z0 - 3.75]], [0, 1, 0], .1, .92, .06, .94);
      for (const [p, q] of [[A, D], [B, E]]) bar(b, m(p), m(q), .022, G, 6); b.tube([[s * .42, 1.66, z0 - 1.05], [s * .46, 1.86, z0 - .85], [s * .46, 1.88, z0 - .5]], .016, 'm', { seg: 5, n: 4 }); b.box(.02, .05, .3, s * .885, 1.7, z0 - 3.75, NZ2, { bevel: 0 });
      /* engine: dust ball, cowl, louvred exhaust box turned outward */
      b.loft(spl([[4.4, .34, 2.2, 2.86, 2], [4.7, .42, 2.12, 2.98, 2.2], [5.6, .44, 2.1, 3.0, 2.4], [6.5, .4, 2.14, 2.94, 2.4], [7.2, .28, 2.24, 2.8, 2.2]], 3).map(([a, w, p, q, e]) => fus(z0 - a, w * 2, p, q, e, s * 1.12, 20)), 0, 0, 0, 'p', { crease: 1 }); b.lathe([[.31, -.1], [.34, 0], [.33, .06], [.2, .1]], s * 1.12, 2.53, z0 - 4.42, NZ2, { seg: 18, crease: .7 }); b.sph(.29, s * 1.12, 2.53, z0 - 4.26, BALL, { seg: 18 }); b.lathe([[.445, -.03], [.452, -.03], [.452, .03], [.445, .03]], s * 1.12, 2.55, z0 - 5.4, NZ2, { seg: 20, crease: .4 });
      b.loft([{ at: z0 - 6.45, pts: S.rr(.6, .66, .16, 2.55, s * 1.2) }, { at: z0 - 7.0, pts: S.rr(.62, .72, .14, 2.6, s * 1.36) }, { at: z0 - 7.45, pts: S.rr(.46, .74, .1, 2.64, s * 1.5) }], 0, 0, 0, G, { crease: .9 }); for (let i = 0; i < 5; i++) chunk(b, [[s * 1.42, 2.32 + i * .15, z0 - 6.95], [s * 1.74, 2.35 + i * .15, z0 - 7.1], [s * 1.42, 2.36 + i * .16, z0 - 7.62], [s * 1.7, 2.42 + i * .16, z0 - 7.66], [s * 1.42, 2.34 + i * .15, z0 - 6.95], [s * 1.6, 2.39 + i * .16, z0 - 7.4]], G, .006); b.box(.03, .56, .4, s * 1.665, 2.64, z0 - 7.24, 'k', { ry: s * .34, bevel: 0 });
      /* stub wing with a dispenser pod on its tip: rocket pod inboard, six guided missiles outboard */
      const W = [[.8, 2.08, 4.5, 6.0, .16], [3.5, 1.96, 4.75, 5.75, .15]].map(([x, y, a, c, t]) => ({ x: s * x, y, z: z0 - a, c: c - a, t })); foil(b, W, 'p'); seams(b, foil, W, [[.7, .1, .96]]); b.lathe([[.001, -.85], [.1, -.82], [.17, -.55], [.18, .3], [.13, .62], [.001, .74]], s * 3.62, 1.94, z0 - 5.2, G, { seg: 14, crease: .9 }); b.box(.05, .05, .1, s * 3.8, 1.94, z0 - 4.95, s > 0 ? RED : GRN);
      for (const x of [1.9, 2.8]) plate(b, [[z0 - 4.7, 2.0], [z0 - 5.9, 2.0], [z0 - 5.7, 1.62], [z0 - 4.95, 1.62]], s * x - .06, s * x + .06, 'p', .015);
      rocketPod(b, s * 1.9, 1.36, z0 - 5.25, .27, 1.75, 'd'); b.box(.6, .07, 1.0, s * 2.8, 1.6, z0 - 5.3, G, { bevel: .01 }); tubes(b, s * 2.8, 1.47, z0 - 5.1, 2.45, .075, 3, 2, .19, .2, [flat(0x4a5240, .6, .1)]);
      /* tailplane with end plates, main gear */
      const P = panel(z0, s, [[.2, .85, 10.05, 11.0, .1], [1.62, .85, 10.2, 10.95, .1]]); foil(b, P, 'p'); fin(b, [[1.72, 10.45, 11.0, .09], [2.3, 10.08, 11.02, .09], [3.05, 10.5, 11.05, .08]].map(([y, a, c, t]) => ({ y, x: s * 1.64, z: z0 - a, c: c - a, t })), 't');
      bar(b, [s * .84, 1.0, z0 - 6.0], [s * 1.16, .46, z0 - 6.35], .065, 'd', 8); bar(b, [s * .84, 1.35, z0 - 6.45], [s * 1.12, .5, z0 - 6.38], .04, 'm', 6); b.cyl(.06, .3, s * 1.14, .42, z0 - 6.36, 'm', { rz: HP, seg: 8 }); tyre(b, s * 1.3, .42, z0 - 6.36, .42, .24); tyre(b, s * .16, .27, z0 - 1.62, .27, .15); for (let i = 0; i < 4; i++) b.box(.02, .035, .5, s * .888, 1.36 - i * .09, z0 - 5.4, 'k', { bevel: 0 });
    });
    /* fin: upright trailing edge, long sloping front */
    const V = [[1.92, 12.35, 13.45, .1], [2.7, 11.85, 13.5, .1], [3.2, 12.35, 13.5, .1], [5.02, 13.0, 13.53, .09]].map(([y, a, c, t]) => ({ y, x: 0, z: z0 - a, c: c - a, t })); fin(b, V, 'p'); fin(b, lift(part(V, .3, .97), .003), NZ2, { r: [.66, .675] }); b.box(.05, .06, .07, 0, 2.2, z0 - 13.5, [0x8a1410, 0, 0, 0, .3, .4], { bevel: 0 });
    /* rotor housing and mast */
    blk(b, [[.36, 2.72, z0 - 3.9], [.6, 2.72, z0 - 4.6], [.6, 2.76, z0 - 6.6], [.3, 2.76, z0 - 7.7], [.3, 3.04, z0 - 4.05], [.44, 3.2, z0 - 4.5], [.44, 3.2, z0 - 5.7], [.26, 3.0, z0 - 7.0]], 'p', .06); b.lathe([[.4, 3.1], [.34, 3.3], [.22, 3.5], [.17, 3.62], [.001, 3.62]], 0, 0, z0 - 4.93, G, { axis: 'y', seg: 18, crease: .8 }); b.box(.42, .03, .5, 0, 3.12, z0 - 6.35, 'k', { rx: -.15, bevel: 0 });
    /* sight ball, nose leg, cannon on the right flank */
    b.cyl(.27, .24, 0, .74, z0 - .98, G, { seg: 20 }); b.sph(.33, 0, .5, z0 - .98, BALL, { seg: 22 }); b.cyl(.16, .02, .05, .5, z0 - .66, LENS, { rx: HP, seg: 16 }); b.box(.12, .1, .03, -.16, .56, z0 - .7, 'g', { bevel: 0, ry: -.5 }); bar(b, [0, .62, z0 - 1.75], [0, .27, z0 - 1.62], .05, 'm', 8); b.cyl(.04, .3, 0, .27, z0 - 1.62, 'm', { rz: HP, seg: 8 });
    b.part('turret', [-1.05, 1.02, z0 - 4.5]); bx(b, .32, .42, 1.3, -1.05, 1.02, z0 - 4.65, G, .06); bx(b, .2, .3, .5, -.95, 1.2, z0 - 5.0, 'p', .03); b.part('barrel', [-1.07, 1.02, z0 - 4.0], 'turret'); auto(b, -1.07, 1.02, z0 - 4.0, 2.0, .05);
    rotor(b, 'rotor', 0, 3.86, z0 - 4.93, 7.25, 3, null, { hub: .32, mast: .5, c: .5, droop: .012 }); rotor(b, 'rotor2', 0, 5.5, z0 - 4.93, 7.25, 3, null, { dir: -1, mast: 1.7, a0: PI / 3, hub: .32, c: .5, droop: .012 });
    b.meta.muzzle = [2.8, 1.4, 2.6]; b.meta.muzzle2 = [-2.8, 1.4, 2.6]; b.meta.muzzleB = [-1.07, 1.02, z0 - 2]; b.meta.mh = 5.4; grow(b, .834);
  },
  /* Z-10: 14.15 m with a 13 m five-blade rotor. Slab body no wider than a man's shoulders, two flat-glazed cockpits in steps, sight ball on the
     very nose, chin gun, deep boom to a swept fin with the tail rotor on the right, tail wheel */
  z10b(b) {
    const z0 = 6.2, G = met(0x2f3534, .2, .5);
    const F = side(z0, [[.42, .2, .92, 1.3, 1.66, 2.4], [.7, .36, .74, 1.3, 1.78, 2.8], [1.2, .47, .6, 1.32, 1.88, 3.4], [2.2, .53, .54, 1.4, 1.96, 4], [3.4, .55, .52, 1.45, 2.1, 4], [4.6, .58, .52, 1.5, 2.32, 4], [6.4, .6, .52, 1.5, 2.36, 3.8], [7.8, .55, .55, 1.48, 2.33, 3.6], [9.4, .45, .68, 1.52, 2.29, 3.4], [11.2, .33, .86, 1.6, 2.25, 3.2], [12.6, .22, 1.18, 1.72, 2.16, 2.8], [13.5, .14, 1.45, 1.76, 2.0, 2.4], [14.0, .08, 1.62, 1.75, 1.88, 2]]);
    body(b, F, .42, 10.1, 'p', .6); body(b, F, 10.1, 11.0, 't', .5); body(b, F, 11.0, 14, 'p', .7); for (const s of [2.95, 4.62, 7.6, 11.3]) paint(b, F, s, s + .03, () => [-1.2, PI + 1.2], NZ2, .008, 1);
    /* stepped cockpits */
    const f = [[.4, 1.84, z0 - 1.32], [.5, 1.9, z0 - 3.05], [.27, 2.42, z0 - 2.4], [.3, 2.5, z0 - 3.05]], r = [[.46, 2.06, z0 - 2.85], [.53, 2.2, z0 - 4.75], [.29, 3.2, z0 - 3.95], [.34, 3.3, z0 - 4.75]]; blk(b, f, 'p', .025); blk(b, [...r, [.49, 2.1, z0 - 4.75]], 'p', .025);
    S2(s => { for (const [c, m] of [[f, .93], [r, .8]]) { const q = c.map(v => [v[0] * s, v[1], v[2]]); win(b, [[0, q[0][1], q[0][2]], q[0], q[2], [0, q[2][1], q[2][2]]], [0, .6, 1], .06, .92, .1, .93); win(b, [q[0], q[1], q[3], q[2]], [s, .35, 0], .12, m, .16, .88); bar(b, q[0], q[2], .02, PD, 6); } });
    b.box(.03, .2, .16, 0, 3.42, z0 - 4.3, G, { bevel: 0, rx: -.3 });
    /* sight: big ball with the pilot's smaller one above it */
    b.box(.3, .7, .16, 0, 1.28, z0 - .46, G, { bevel: .03 }); b.sph(.33, 0, 1.05, z0 - .33, BALL, { seg: 22 }); b.cyl(.36, .3, 0, 1.05, z0 - .36, G, { rz: HP, seg: 18 }); b.box(.24, .2, .03, .04, 1.08, z0 - .015, LENS, { bevel: 0 }); b.cyl(.07, .02, -.17, 1.0, z0 - .06, 'g', { rx: HP, seg: 12 }); b.cyl(.17, .26, 0, 1.55, z0 - .38, G, { seg: 16 }); b.sph(.17, 0, 1.68, z0 - .38, BALL, { seg: 16 }); b.box(.15, .13, .03, 0, 1.57, z0 - .215, LENS, { bevel: 0 });
    b.part('turret', [0, .55, z0 - 1.25]); b.cyl(.26, .16, 0, .56, z0 - 1.25, G, { seg: 18 }); plate(b, [[z0 - .55, .44], [z0 - .75, .54], [z0 - 1.75, .54], [z0 - 1.85, .42], [z0 - 1.5, .3], [z0 - .85, .34]], -.14, .14, G, .03); b.part('barrel', [0, .43, z0 - .7], 'turret'); auto(b, 0, .43, z0 - .75, 1.75, .032); b.part('body');
    /* gearbox housing up to the mast */
    blk(b, [[.33, 3.26, z0 - 4.55], [.52, 2.3, z0 - 4.6], [.5, 2.34, z0 - 7.2], [.34, 3.36, z0 - 4.8], [.32, 3.44, z0 - 5.9], [.3, 3.0, z0 - 6.6], [.24, 2.4, z0 - 8.1]], 'p', .05); b.lathe([[.38, 3.36], [.3, 3.52], [.2, 3.66], [.001, 3.66]], 0, 0, z0 - 5.36, G, { axis: 'y', seg: 18, crease: .8 });
    S2(s => {
      /* engine cowl: rounded intake, long oval barrel, exhaust turned out at the back */
      b.loft(spl([[4.78, .2, 2.4, 2.88, 2], [4.9, .3, 2.3, 3.0, 2.2], [5.4, .38, 2.24, 3.08, 2.4], [6.8, .38, 2.24, 3.06, 2.4], [7.7, .3, 2.32, 2.94, 2.2], [8.2, .16, 2.44, 2.76, 2]], 3).map(([a, w, p, q, e]) => fus(z0 - a, w * 2, p, q, e, s * .62, 20)), 0, 0, 0, 'p', { crease: 1 }); b.cyl(.19, .05, s * .66, 2.64, z0 - 4.79, 'k', { rx: HP, seg: 16 }); b.lathe([[.19, 0], [.15, .1], [.001, .14]], s * .66, 2.64, z0 - 4.78, IRON, { seg: 14, crease: 1 });
      b.tube([[s * .72, 2.62, z0 - 7.3], [s * .95, 2.66, z0 - 7.62], [s * 1.12, 2.7, z0 - 7.95]], .19, G, { seg: 14 }); b.cyl(.155, .03, s * 1.125, 2.7, z0 - 7.965, 'k', { rx: HP, ry: -s * .48, seg: 14 }); for (let i = 0; i < 4; i++) b.box(.02, .03, .42, s * 1.0, 2.86 - i * .08, z0 - 6.4, 'k', { bevel: 0 }); b.box(.02, .3, .34, s * .59, 1.35, z0 - 3.55, NZ2, { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.03, .025, .3, s * .59, 1.46 - i * .07, z0 - 3.55, 'p', { bevel: 0 });
      /* stub wing, rocket pod, four guided missiles */
      const W = [[.5, 1.78, 4.6, 6.15, .16], [2.68, 1.6, 5.0, 6.0, .15]].map(([x, y, a, c, t]) => ({ x: s * x, y, z: z0 - a, c: c - a, t })); foil(b, part(W, 0, .72), 'p'); foil(b, part(W, .72, 1), 't'); seams(b, foil, W, [[.72, .1, .7]]); for (const x of [1.3, 2.05]) plate(b, [[z0 - 4.95, 1.66], [z0 - 6.0, 1.66], [z0 - 5.8, 1.32], [z0 - 5.15, 1.32]], s * x - .05, s * x + .05, 'p', .012);
      rocketPod(b, s * 1.3, 1.12, z0 - 5.45, .21, 1.5, 'd'); b.box(.14, .5, .8, s * 2.05, 1.12, z0 - 5.5, G, { bevel: .02 }); tubes(b, s * 2.05, 1.22, z0 - 5.5, 2.1, .085, 2, 2, .34, .3, [flat(0xa8ab9a, .5, .1)]);
      /* gear, tailplane */
      bar(b, [s * .42, .72, z0 - 3.15], [s * .86, .3, z0 - 3.62], .06, 'd', 8); bar(b, [s * .54, 1.05, z0 - 4.15], [s * .86, .36, z0 - 3.66], .05, 'm', 8); tyre(b, s * .98, .27, z0 - 3.64, .27, .17);
      const T = panel(z0, s, [[.15, .24, 11.85, 12.8, .1], [1.72, .24, 12.05, 12.75, .1]]); foil(b, T, 'p'); seams(b, foil, T, [[.68, .1, .95]]);
    });
    /* fin with a fat gearbox tip, wedge under the tail, tail wheel */
    const V = [[2.0, 11.3, 13.35, .1], [2.35, 11.75, 13.3, .11], [3.62, 12.95, 13.85, .13]].map(([y, a, c, t]) => ({ y, x: 0, z: z0 - a, c: c - a, t })); fin(b, V, 'p'); fin(b, lift(part(V, .2, .95), .003), NZ2, { r: [.7, .714] }); b.loft(spl([[12.8, .06, 3.62, 3.76, 2], [13.1, .15, 3.54, 3.88, 2], [13.7, .16, 3.54, 3.9, 2], [14.15, .05, 3.66, 3.8, 2]], 3).map(([a, w, p, q, e]) => fus(z0 - a, w * 2, p, q, e, 0, 14)), 0, 0, 0, 'p', { crease: 1.1 }); chunk(b, [[.1, 1.35, z0 - 11.6], [-.1, 1.35, z0 - 11.6], [.09, 1.4, z0 - 13.2], [-.09, 1.4, z0 - 13.2], [.05, .6, z0 - 12.0], [-.05, .6, z0 - 12.0], [.05, .64, z0 - 12.45], [-.05, .64, z0 - 12.45]], 'p', .02); b.box(.05, .06, .06, 0, 1.76, z0 - 14.0, [0x8a1410, 0, 0, 0, .3, .4], { bevel: 0 });
    bar(b, [0, 1.0, z0 - 11.0], [0, .24, z0 - 11.5], .05, 'd', 8); bar(b, [0, .95, z0 - 11.7], [0, .4, z0 - 11.42], .035, 'm', 6); tyre(b, 0, .19, z0 - 11.52, .19, .12); plate(b, [[z0 - 8.3, .7], [z0 - 8.5, .7], [z0 - 8.75, .32], [z0 - 8.62, .32]], -.02, .02, G, .005); b.box(.03, .3, .1, 0, 2.42, z0 - 9.95, G, { bevel: 0, rx: -.2 });
    rotor(b, 'rotor', 0, 3.95, z0 - 5.36, 6.5, 5, null, { hub: .36, mast: .5, c: .42, droop: .012 }); tailRotor(b, -.32, 3.72, z0 - 13.6, 1.42, [0, .75, PI, PI + .75], .2, -1);
    b.meta.muzzle = [2.05, 1.1, 1.8]; b.meta.muzzle2 = [-2.05, 1.1, 1.8]; b.meta.muzzleB = [0, .43, z0 + 1]; b.meta.mh = 4.1; grow(b, .785);
  },
});
