/* Helicopters of Russia and China in metres, from three-view drawings and photographs. Stations are metres back from the nose. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { HELI, foil, fin, fus, lens, spl, tyre, rocketPod, rotor, tailRotor } from './air.js';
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
    const z0 = 6.4, U = met(0x8d9a96, .15, .55), G = met(0x343b3a, .2, .5), BK = met(0x14181a, .3, .28);
    const F = side(z0, [[0, .1, 1.05, 1.14, 1.2, 2], [.15, .4, .96, 1.16, 1.27, 2.2], [.5, .62, .84, 1.2, 1.4, 2.4], [1.0, .76, .7, 1.28, 1.57, 2.6], [1.6, .84, .6, 1.38, 1.78, 3], [2.4, .89, .54, 1.5, 2.0, 3.6], [3.6, .9, .5, 1.6, 2.5, 4], [4.6, .9, .5, 1.64, 2.74, 4], [5.8, .9, .54, 1.66, 2.8, 3.8], [7, .88, .74, 1.74, 2.82, 3.6], [8.4, .74, 1.05, 1.9, 2.8, 3.2], [10, .54, 1.42, 2.1, 2.78, 3], [11.6, .36, 1.72, 2.24, 2.74, 2.8], [12.9, .2, 1.92, 2.3, 2.66, 2.4]]);
    body(b, F, 0, 8.7, 'p', .5); body(b, F, 8.7, 9.6, 't', .5); body(b, F, 9.6, 12.9, 'p', .7);
    paint(b, F, .02, 1.7, s => [.34, PI - .34], BK, .012, .3); paint(b, F, .3, 8.6, () => [-PI + .5, -.5], U, .01, .6); for (const s of [1.75, 4.32, 6.9]) paint(b, F, s, s + .03, () => [-.55, PI + .55], NZ2, .008, 1);
    /* cabin: rounded, two arched windscreens with a centre post, a door window and a small rear one on each side */
    const C = side(z0, [[1.45, .5, 1.55, 1.66, 1.74, 2.4], [1.75, .7, 1.55, 1.68, 1.98, 2.5], [2.1, .8, 1.55, 1.7, 2.32, 2.5], [2.5, .85, 1.55, 1.7, 2.64, 2.6], [2.95, .87, 1.55, 1.72, 2.87, 2.7], [3.5, .88, 1.6, 1.74, 2.97, 2.8], [4.45, .88, 1.6, 1.76, 3.02, 2.8]]);
    body(b, C, 1.45, 4.45, 'p', .3); const arc = q => .1 + .98 * Math.max(0, (q - 1.7) / 1.3) ** 1.7;
    for (const m of [0, 1]) { const g = (q0, q1, f) => paint(b, C, q0, q1, q => { const [p, w] = f(q); return m ? [PI - w, PI - p] : [p, w]; }, 'g', .012, .17); g(1.72, 2.88, q => [arc(q), HP - .035]); g(2.2, 2.94, q => [.08, Math.max(.1, Math.min(arc(q) - .09, .86))]); g(3.0, 3.72, q => [.08 + Math.max(0, q - 3.5) * .5, .86 - Math.max(0, q - 3.4) * .9]); }
    S2(s => {
      b.tube([[s * .42, 1.66, z0 - 1.05], [s * .46, 1.86, z0 - .85], [s * .46, 1.88, z0 - .5]], .016, 'm', { seg: 5, n: 4 }); b.box(.02, .05, .3, s * .885, 1.7, z0 - 3.75, NZ2, { bevel: 0 });
      /* engine: dust ball, cowl, louvred exhaust box turned outward */
      b.loft(spl([[4.4, .34, 2.2, 2.86, 2], [4.7, .42, 2.12, 2.98, 2.2], [5.6, .44, 2.1, 3.0, 2.4], [6.5, .4, 2.14, 2.94, 2.4], [7.2, .28, 2.24, 2.8, 2.2]], 3).map(([a, w, p, q, e]) => fus(z0 - a, w * 2, p, q, e, s * 1.12, 20)), 0, 0, 0, 'p', { crease: 1 }); b.lathe([[.31, -.1], [.34, 0], [.33, .06], [.2, .1]], s * 1.12, 2.53, z0 - 4.42, NZ2, { seg: 18, crease: .7 }); b.sph(.29, s * 1.12, 2.53, z0 - 4.26, BALL, { seg: 18 }); b.lathe([[.445, -.03], [.452, -.03], [.452, .03], [.445, .03]], s * 1.12, 2.55, z0 - 5.4, NZ2, { seg: 20, crease: .4 });
      b.loft([{ at: z0 - 6.45, pts: S.rr(.6, .66, .16, 2.55, s * 1.2) }, { at: z0 - 7.0, pts: S.rr(.62, .72, .14, 2.6, s * 1.36) }, { at: z0 - 7.45, pts: S.rr(.46, .74, .1, 2.64, s * 1.5) }], 0, 0, 0, G, { crease: .9 }); for (let i = 0; i < 5; i++) chunk(b, [[s * 1.42, 2.32 + i * .15, z0 - 6.95], [s * 1.74, 2.35 + i * .15, z0 - 7.1], [s * 1.42, 2.36 + i * .16, z0 - 7.62], [s * 1.7, 2.42 + i * .16, z0 - 7.66], [s * 1.42, 2.34 + i * .15, z0 - 6.95], [s * 1.6, 2.39 + i * .16, z0 - 7.4]], G, .006); b.box(.03, .56, .4, s * 1.665, 2.64, z0 - 7.24, 'k', { ry: s * .34, bevel: 0 });
      /* stub wing with a dispenser pod on its tip: rocket pod inboard, six guided missiles outboard */
      const W = [[.8, 2.08, 4.5, 6.0, .16], [3.5, 1.96, 4.75, 5.75, .15]].map(([x, y, a, c, t]) => ({ x: s * x, y, z: z0 - a, c: c - a, t })); foil(b, W, 'p'); seams(b, foil, W, [[.7, .1, .96]]); b.lathe([[.001, -.85], [.1, -.82], [.17, -.55], [.18, .3], [.13, .62], [.001, .74]], s * 3.62, 1.94, z0 - 5.55, G, { seg: 14, crease: .9 }); b.box(.05, .05, .1, s * 3.8, 1.94, z0 - 5.3, s > 0 ? RED : GRN);
      for (const x of [1.9, 2.8]) plate(b, [[z0 - 4.7, 2.0], [z0 - 5.9, 2.0], [z0 - 5.7, 1.62], [z0 - 4.95, 1.62]], s * x - .06, s * x + .06, 'p', .015);
      rocketPod(b, s * 1.9, 1.22, z0 - 5.0, .27, 1.75, 'd'); b.box(.09, .86, .7, s * 2.8, 1.3, z0 - 5.4, G, { bevel: .01 }); for (const y of [1.53, 1.22, .91]) b.box(.32, .05, .5, s * 2.8, y, z0 - 5.4, G, { bevel: 0 }); tubes(b, s * 2.8, 1.53, z0 - 5.5, 2.45, .08, 2, 3, .32, .31, [flat(0x4a5240, .6, .1)]);
      /* tailplane with end plates, main gear */
      const P = panel(z0, s, [[.2, .85, 10.05, 11.0, .1], [1.62, .85, 10.2, 10.95, .1]]); foil(b, P, 'p'); fin(b, [[1.72, 10.45, 11.0, .09], [2.3, 10.08, 11.02, .09], [3.05, 10.5, 11.05, .08]].map(([y, a, c, t]) => ({ y, x: s * 1.64, z: z0 - a, c: c - a, t })), 't');
      bar(b, [s * .84, 1.0, z0 - 6.0], [s * 1.16, .46, z0 - 6.35], .065, 'd', 8); bar(b, [s * .84, 1.35, z0 - 6.45], [s * 1.12, .5, z0 - 6.38], .04, 'm', 6); b.cyl(.06, .3, s * 1.14, .42, z0 - 6.36, 'm', { rz: HP, seg: 8 }); tyre(b, s * 1.3, .42, z0 - 6.36, .42, .24); tyre(b, s * .16, .27, z0 - 1.62, .27, .15); for (let i = 0; i < 4; i++) b.box(.02, .035, .5, s * .888, 1.36 - i * .09, z0 - 5.4, 'k', { bevel: 0 });
    });
    /* fin: upright trailing edge, long sloping front */
    const V = [[1.92, 12.35, 13.45, .1], [2.8, 11.85, 13.52, .1], [3.3, 12.5, 13.55, .1], [5.12, 13.14, 13.62, .09]].map(([y, a, c, t]) => ({ y, x: 0, z: z0 - a, c: c - a, t })); fin(b, V, 'p'); fin(b, lift(part(V, .3, .97), .003), NZ2, { r: [.66, .675] }); b.box(.05, .06, .07, 0, 2.2, z0 - 13.5, [0x8a1410, 0, 0, 0, .3, .4], { bevel: 0 });
    /* rotor housing and mast */
    blk(b, [[.36, 2.72, z0 - 3.9], [.6, 2.72, z0 - 4.6], [.6, 2.76, z0 - 6.6], [.3, 2.76, z0 - 7.7], [.3, 3.04, z0 - 4.05], [.44, 3.2, z0 - 4.5], [.44, 3.2, z0 - 5.7], [.26, 3.0, z0 - 7.0]], 'p', .06); b.lathe([[.4, 3.1], [.34, 3.3], [.22, 3.5], [.17, 3.62], [.001, 3.62]], 0, 0, z0 - 4.93, G, { axis: 'y', seg: 18, crease: .8 }); b.box(.42, .03, .5, 0, 3.12, z0 - 6.35, 'k', { rx: -.15, bevel: 0 });
    /* mast between the rotors: swashplate and control rods */
    b.lathe([[.17, 3.6], [.15, 4.1], [.13, 4.3], [.13, 5.3]], 0, 0, z0 - 4.93, IRON, { axis: 'y', seg: 14, crease: .6 }); b.lathe([[.13, 4.56], [.34, 4.58], [.36, 4.64], [.34, 4.7], [.13, 4.72]], 0, 0, z0 - 4.93, G, { axis: 'y', seg: 18, crease: .5 }); for (let i = 0; i < 6; i++) { const a = i * TAU / 6, lo = i % 2; bar(b, [Math.sin(a) * .32, lo ? 3.95 : 4.68, z0 - 4.93 + Math.cos(a) * .32], [Math.sin(a) * .24, lo ? 4.6 : 5.36, z0 - 4.93 + Math.cos(a) * .24], .022, IRON, 5); }
    /* sight ball, nose leg, cannon on the right flank */
    b.cyl(.27, .24, 0, .74, z0 - .98, G, { seg: 20 }); b.sph(.33, 0, .5, z0 - .98, BALL, { seg: 22 }); b.cyl(.16, .02, .05, .5, z0 - .66, LENS, { rx: HP, seg: 16 }); b.box(.12, .1, .03, -.16, .56, z0 - .7, 'g', { bevel: 0, ry: -.5 }); bar(b, [0, .62, z0 - 1.75], [0, .27, z0 - 1.62], .05, 'm', 8); b.cyl(.04, .3, 0, .27, z0 - 1.62, 'm', { rz: HP, seg: 8 });
    b.part('turret', [-1.05, 1.02, z0 - 4.5]); bx(b, .32, .42, 1.3, -1.05, 1.02, z0 - 4.65, G, .06); bx(b, .2, .3, .5, -.95, 1.2, z0 - 5.0, 'p', .03); b.part('barrel', [-1.07, 1.02, z0 - 4.0], 'turret'); auto(b, -1.07, 1.02, z0 - 4.0, 2.0, .05);
    rotor(b, 'rotor', 0, 3.86, z0 - 4.93, 7.25, 3, null, { hub: .32, mast: .5, c: .5, droop: .012 }); rotor(b, 'rotor2', 0, 5.5, z0 - 4.93, 7.25, 3, null, { dir: -1, mast: 1.7, a0: PI / 3, hub: .32, c: .5, droop: .012 });
    b.meta.muzzle = [2.8, 1.4, 2.6]; b.meta.muzzle2 = [-2.8, 1.4, 2.6]; b.meta.muzzleB = [-1.07, 1.02, z0 - 2]; b.meta.mh = 5.4; grow(b, .834);
  },
  /* Z-10, 14.1 m from muzzle to fin with a 13 m five-blade rotor, solved from three photos of one machine: plain dark olive, two stepped
     cockpits, drop-shaped engine pods with the exhaust straight aft, an oval drum under the mast, a drum-shaped sight on the nose */
  z10b(b) {
    const z0 = 6.2, OL = [0x454a3c, 0, 0, .08, 0, .7, 0], G = met(0x24282a, .2, .55), V = (x, y, q) => [x, y, z0 - q];
    const F = side(z0, [[.95, .24, 1.06, 1.42, 1.58, 2.6], [1.15, .36, .98, 1.46, 1.7, 3], [1.7, .46, .88, 1.45, 1.8, 3.4], [2.5, .56, .8, 1.42, 1.85, 3.8], [3.4, .6, .75, 1.5, 1.95, 4], [4.6, .62, .73, 1.68, 2.1, 4], [6.6, .62, .71, 1.7, 2.24, 3.8], [8.3, .55, .87, 1.68, 2.32, 3.6], [9.6, .46, 1.03, 1.66, 2.23, 3.4], [10.8, .37, 1.16, 1.64, 2.16, 3.2], [11.7, .27, 1.28, 1.65, 2.1, 2.8], [12.4, .18, 1.44, 1.68, 1.95, 2.5], [12.95, .08, 1.62, 1.72, 1.84, 2]]);
    body(b, F, .95, 9.5, OL, .6); body(b, F, 9.5, 10.4, 't', .5); body(b, F, 10.4, 12.95, OL, .6); for (const q of [3.35, 4.75, 7.1, 8.4, 11.2]) paint(b, F, q, q + .025, () => [-1.2, PI + 1.2], NZ2, .007, 1);
    /* stepped cockpits and the spine behind them */
    const f = [V(.4, 1.72, 1.32), V(.53, 1.68, 3.2), V(.27, 2.36, 2.13), V(.33, 2.52, 2.76), V(.36, 2.54, 3.3)], r = [V(.36, 2.4, 2.72), V(.55, 1.9, 2.8), V(.58, 1.9, 4.8), V(.29, 2.96, 3.72), V(.33, 3.08, 4.79)]; blk(b, f, OL, .02); blk(b, r, OL, .02);
    blk(b, [V(.33, 3.07, 4.76), V(.3, 2.96, 6.4), V(.56, 1.95, 4.76), V(.56, 2.0, 6.6), V(.2, 2.36, 8.2), V(.34, 2.1, 8.2)], OL, .05);
    win(b, [V(-.4, 1.79, 1.4), V(.4, 1.79, 1.4), V(.27, 2.36, 2.13), V(-.27, 2.36, 2.13)], [0, .7, .7], .08, .92, .1, .95); win(b, [V(-.35, 2.44, 2.77), V(.35, 2.44, 2.77), V(.29, 2.96, 3.72), V(-.29, 2.96, 3.72)], [0, .8, .5], .1, .9, .1, .95);
    /* side windows: five-cornered, cut to the photo's outline */
    S2(s => { const x = (y, a, c, w0, w1) => s * (w0 + (w1 - w0) * (y - a) / (c - a) + .012); for (const [Q, a, c, w0, w1] of [[[[2.03, 2.08], [2.3, 2.35], [3.06, 2.43], [3.22, 1.98], [2.29, 1.67]], 1.7, 2.45, .5, .345], [[[3.55, 2.66], [3.74, 2.88], [4.62, 2.98], [4.56, 2.54], [3.87, 2.27]], 1.9, 3.02, .575, .335]]) {
      const O = Q.map(([q, y]) => [x(y, a, c, w0, w1), y, z0 - q]); chunk(b, O.concat(O.map(p => [p[0] - s * .05, p[1], p[2]])), 'g', .004); for (let i = 0; i < 5; i++) bar(b, O[i], O[(i + 1) % 5], .018, G, 5); } });
    for (const [y, q] of [[2.58, 2.55], [3.02, 3.8]]) chunk(b, [[.012, y, z0 - q], [-.012, y, z0 - q], [.012, y, z0 - q - .22], [-.012, y, z0 - q - .22], [.008, y + .2, z0 - q + .06], [-.008, y + .2, z0 - q + .06]], G, .003);
    /* sight: wide drum below, small ball above */
    bx(b, .3, .5, .24, 0, 1.36, z0 - .98, OL, .04); b.lathe([[.001, -.43], [.17, -.42], [.25, -.35], [.27, -.2], [.27, .2], [.25, .35], [.17, .42], [.001, .43]], 0, 1.24, z0 - .8, G, { axis: 'x', seg: 20, crease: .8 }); for (const [x, w] of [[-.2, .2], [.13, .26]]) b.box(w, .2, .03, x, 1.26, z0 - .537, LENS, { bevel: 0 }); b.cyl(.13, .14, 0, 1.5, z0 - .84, G, { seg: 14 }); b.sph(.18, 0, 1.64, z0 - .85, BALL, { seg: 18 }); b.box(.15, .12, .03, 0, 1.65, z0 - .675, LENS, { bevel: 0 });
    b.part('turret', [0, .8, z0 - 1.66]); b.cyl(.21, .44, 0, .74, z0 - 1.66, G, { seg: 18 }); plate(b, [[z0 - .6, .7], [z0 - .75, .8], [z0 - 1.75, .72], [z0 - 1.85, .56], [z0 - 1.6, .46], [z0 - .8, .58]], -.13, .13, G, .03); b.part('barrel', [0, .7, z0 - .7], 'turret'); auto(b, 0, .7, z0 - .7, 1.04, .03); b.part('body');
    /* drum under the mast, hub cap */
    b.loft([[2.75, .4, .84], [3.0, .38, .86], [3.36, .35, .84], [3.38, .3, .78]].map(([y, w, l]) => ({ at: y, pts: lens(w * 2, l, l, z0 - 5.62, 2.2) })), 0, 0, 0, OL, { axis: 'y', crease: .8 }); for (let i = 0; i < 3; i++) b.box(.012, .012, 1.2, .37, 2.95 + i * .13, z0 - 5.62, NZ2, { bevel: 0 });
    S2(s => {
      /* engine pod: pointed front, round side intake, plain round exhaust */
      b.loft(spl([[4.5, .02, 2.41, 2.45, 2], [4.75, .17, 2.22, 2.6, 2.1], [5.3, .34, 2.03, 2.76, 2.3], [6.2, .41, 1.97, 2.83, 2.4], [7.0, .38, 1.98, 2.75, 2.4], [7.55, .29, 2.04, 2.57, 2.1], [7.75, .26, 2.06, 2.54, 2]], 3).map(([a, w, p, q, e]) => fus(z0 - a, w * 2, p, q, e, s * .52, 22)), 0, 0, 0, OL, { crease: 1 });
      b.lathe([[.19, .1], [.2, -.36], [.235, -.37], [.25, -.3], [.255, .05]], s * .53, 2.3, z0 - 7.72, met(0x4a443c, .6, .45), { seg: 20, crease: .5 }); b.cyl(.2, .02, s * .53, 2.3, z0 - 7.78, 'k', { rx: HP, seg: 18 });
      b.cyl(.27, .12, s * .8, 2.4, z0 - 5.55, OL, { rz: HP, ry: -s * .2, seg: 22 }); b.cyl(.2, .02, s * .866, 2.4, z0 - 5.535, 'k', { rz: HP, ry: -s * .2, seg: 20 }); b.cyl(.08, .03, s * .868, 2.4, z0 - 5.535, G, { rz: HP, ry: -s * .2, seg: 12 }); for (const q of [6.55, 7.2]) b.box(.012, .5, .02, s * (q > 7 ? .885 : .935), 2.4, z0 - q, NZ2, { bevel: 0 });
      /* side box of the avionics bay, small openings */
      b.box(.02, .3, .34, s * .612, 1.3, z0 - 4.35, NZ2, { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.03, .025, .3, s * .612, 1.41 - i * .07, z0 - 4.35, OL, { bevel: 0 }); for (const [q, y] of [[1.9, 1.3], [8.9, 1.5], [10.0, 1.52]]) b.cyl(.08, .02, s * (F.at(q).w - .004), y, z0 - q, G, { rz: HP, seg: 12 });
      /* stub wing, rocket pod, four guided missiles on a two-storey rack */
      const W = [[.5, 1.72, 4.75, 6.6, .24], [.95, 1.64, 5.0, 6.3, .17], [2.46, 1.42, 5.26, 5.9, .13]].map(([x, y, a, c, t]) => ({ x: s * x, y, z: z0 - a, c: c - a, t })); foil(b, part(W, 0, .7), OL); foil(b, part(W, .7, 1), 't'); seams(b, foil, W, [[.72, .24, .7]]); b.box(.05, .1, .7, s * 2.48, 1.42, z0 - 5.58, G, { bevel: .01 });
      plate(b, [[z0 - 5.1, 1.62], [z0 - 6.15, 1.62], [z0 - 5.95, 1.32], [z0 - 5.3, 1.32]], s * 1.2 - .05, s * 1.2 + .05, OL, .012); rocketPod(b, s * 1.2, 1.12, z0 - 5.6, .2, 1.5, 'd'); plate(b, [[z0 - 5.35, 1.46], [z0 - 6.0, 1.46], [z0 - 5.9, .66], [z0 - 5.45, .66]], s * 1.89 - .03, s * 1.89 + .03, G, .01);
      for (const y of [1.18, .76]) b.box(.4, .05, .5, s * 1.89, y, z0 - 5.65, G, { bevel: 0 }); tubes(b, s * 1.89, 1.06, z0 - 5.65, 1.8, .085, 2, 2, .36, .42, [flat(0xa8ab9a, .5, .1)]);
      /* gear: two struts to each wheel */
      bar(b, [s * .56, 1.07, z0 - 3.32], [s * 1.0, .32, z0 - 3.8], .05, G, 8); bar(b, [s * .52, .82, z0 - 3.05], [s * 1.0, .24, z0 - 3.8], .06, G, 8); tyre(b, s * 1.09, .27, z0 - 3.82, .27, .18);
      const T = panel(z0, s, [[.12, .13, 11.42, 12.4, .1], [1.57, .13, 11.7, 12.28, .08]]); foil(b, T, OL); seams(b, foil, T, [[.68, .1, .95]]);
    });
    /* swept fin with a broad gearbox cap, tail rotor on the right, wedge below, blades above and below the boom, tail wheel */
    const N = [[1.9, 11.2, 12.82, .12], [2.17, 11.55, 12.98, .13], [3.28, 12.62, 13.6, .15]].map(([y, a, c, t]) => ({ y, x: 0, z: z0 - a, c: c - a, t })); fin(b, N, OL); fin(b, lift(part(N, .24, .95), .003), NZ2, { r: [.7, .714] }); b.loft(spl([[12.5, .05, 3.18, 3.3, 2], [12.8, .24, 3.12, 3.48, 2.2], [13.3, .29, 3.18, 3.56, 2.3], [13.76, .1, 3.44, 3.58, 2]], 3).map(([a, w, p, q, e]) => fus(z0 - a, w * 2, p, q, e, 0, 16)), 0, 0, 0, OL, { crease: 1.1 });
    chunk(b, [[.1, 1.3, z0 - 10.3], [-.1, 1.3, z0 - 10.3], [.05, 1.07, z0 - 10.52], [-.05, 1.07, z0 - 10.52], [.035, 1.04, z0 - 12.32], [-.035, 1.04, z0 - 12.32], [.06, 1.6, z0 - 12.6], [-.06, 1.6, z0 - 12.6]], OL, .015); b.box(.05, .06, .06, 0, 1.73, z0 - 12.96, [0x8a1410, 0, 0, 0, .3, .4], { bevel: 0 });
    bar(b, [0, 1.12, z0 - 11.0], [0, .28, z0 - 11.58], .045, G, 8); bar(b, [0, 1.08, z0 - 11.55], [0, .55, z0 - 11.38], .03, 'm', 6); tyre(b, 0, .2, z0 - 11.62, .2, .13); plate(b, [[z0 - 9.2, 1.02], [z0 - 9.42, 1.02], [z0 - 9.56, .62], [z0 - 9.38, .62]], -.02, .02, G, .005); plate(b, [[z0 - 10.68, 2.12], [z0 - 10.9, 2.12], [z0 - 10.9, 2.52], [z0 - 10.72, 2.52]], -.02, .02, G, .005);
    rotor(b, 'rotor', 0, 3.72, z0 - 5.36, 6.5, 5, null, { hub: .36, mast: .4, c: .42, droop: .012 }); b.lathe([[.38, .12], [.36, .18], [.2, .26], [.001, .28]], 0, 3.72, z0 - 5.36, G, { axis: 'y', seg: 20, crease: 1 }); tailRotor(b, -.42, 3.43, z0 - 13.14, 1.2, [0, .89, PI, PI + .89], .2, -1); b.part('body'); bar(b, [-.42, 3.4, z0 - 13.14], [-.1, 3.38, z0 - 13.14], .06, G, 8);
    b.meta.muzzle = [1.89, 1.0, z0 - 4.7]; b.meta.muzzle2 = [-1.89, 1.0, z0 - 4.7]; b.meta.muzzleB = [0, .7, z0 + .34]; b.meta.mh = 4.0; grow(b, .785);
  },
});
