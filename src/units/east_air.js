/* Aircraft of China, Russia and North Korea. Registers into the tables of air.js under its own type names. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { HELI, JET, DRONE, PLANE, foil, fin, fus, slab, tyre, missile, rocketPod, rotor, tailRotor, prop, spl, lens, mix, BLD, glow } from './air.js';
import { bar } from './wheeled.js';
import './east_jets.js';
import './east_uav.js';
import './east_helo.js';
import { TAU, PD, PDD, IRON, LAMP, LENS, blk, chunk, plate, bx, pane, onq, mouth, auto, whip, flat, grow } from './east_kit.js';

const NZ = [0x5c5f60, 0, 0, .8, 0, .42], NZ2 = [0x2a2c2e, 0, 0, .8, 0, .45], WH = [0xd8dde2, 0, 0, .2, 0, .5], SMOKE = [0x3a4a52, 0, 0, .95, 0, .08], RED = [0xff2a18, 0, 0, 0, .8, .4], GRN = [0x20e050, 0, 0, 0, .8, .4];
const met = (hex, m = .35, r = .5) => [hex, 0, 0, m, 0, r, 0];
/* painted panel on a wing or fin: span a..c of root to tip, chord range r, a hair above the skin */
const patch = (f, b, R, T, a, c, r, col, d = .006) => f(b, [a, c].map(u => { const q = mix(R, T, u); q.t += d; return q; }), col, { r });
/* chined body from rows [z, width, height above, height below, centre line, exponent] */
const chine = (rows, k = 3) => spl(rows, k).map(([z, w, hu, hl, cy, e]) => ({ at: z, pts: lens(w, hu, hl, cy, e, e, 0, 28) }));
/* paint lying on such a body between section angles a0..a1 (HP = top) */
const coat = (b, rows, z0, z1, a0, a1, col, d = .012) => {
  const R = spl(rows, 3).sort((p, q) => q[0] - p[0]), row = z => { let i = 0; while (i < R.length - 2 && R[i + 1][0] > z) i++; const p = R[i], q = R[i + 1], t = Math.min(1, Math.max(0, (z - p[0]) / (q[0] - p[0]))); return p.map((v, k) => v + (q[k] - v) * t); };
  const zs = [z0, ...R.map(q => q[0]).filter(z => z < z0 - .02 && z > z1 + .02), z1], m = 8;
  b.loft(zs.map(z => { const [, w, hu, hl, cy, e] = row(z), pts = []; for (let i = 0; i <= m; i++) { const a = a0 + (a1 - a0) * i / m, c = Math.cos(a), s = Math.sin(a); pts.push([Math.sign(c) * Math.abs(c) ** (2 / e) * (w / 2 + d), cy + Math.sign(s) * Math.abs(s) ** (2 / e) * ((s > 0 ? hu : hl) + d)]); } for (let i = m; i >= 0; i--) pts.push([pts[i][0] * .96, pts[i][1] - .03]); return { at: z, pts }; }), 0, 0, 0, col, { crease: 1.0 });
};
/* jet nozzle at the end of an engine bay: petals, flame holder, hot core */
const nozzle = (b, x, y, z, r, L = .75, col = NZ) => {
  b.lathe([[r * .8, -.05], [r * .8, -L * .5], [r * .7, -L], [r * .77, -L], [r * .95, -L * .6], [r * 1.02, -L * .3], [r * 1.02, -.12], [r * 1.08, -.08], [r * 1.08, .06], [r * .98, .12]], x, y, z, col, { seg: 18, crease: .35 });
  b.lathe([[r * .985, -L * .5], [r * 1.02, -L * .46], [r * 1.02, -L * .4], [r * 1.02, -L * .38]], x, y, z, NZ2, { seg: 18, crease: .5 });
  b.cyl(r * .78, .03, x, y, z - .16, [0xff7a30, 0, 0, 0, 1.0, .3], { rx: HP, seg: 14 }); b.cyl(r * .3, .05, x, y, z - .18, NZ2, { rx: HP, seg: 8 });
};
/* two-dimensional raked intake: outer shell and dark throat, side profile [[z, y]…] given clockwise */
const intake = (b, x0, x1, prof, col, k = .05) => {
  chunk(b, prof.flatMap(([z, y]) => [[x0, y, z], [x1, y, z]]), col, .02); const cz = prof.reduce((a, q) => a + q[0], 0) / prof.length, cy = prof.reduce((a, q) => a + q[1], 0) / prof.length, t = Math.sign(x1 - x0) * k;
  chunk(b, prof.flatMap(([z, y]) => { const f = 1 - 2 * k / .8; return [[x0 + t, cy + (y - cy) * f, z + (z > cz ? .03 : 0)], [x1 - t, cy + (y - cy) * f, z + (z > cz ? .03 : 0)]]; }), 'k', .01);
};

Object.assign(JET, {
  /* Su-57: flat blended body with wide-set engines and a tunnel between them, movable root extensions, small canted fins; dark upper coat with pale edges */
  felon(b) {
    const D = met(0x46545f), M = met(0x73838d), L = met(0xb4bfc4), Y = .74;
    const nose = [[5.35, .03, .02, .02, .68, 1.7], [5.0, .28, .13, .11, .69, 1.7], [4.5, .56, .25, .2, .71, 1.7], [3.9, .82, .36, .28, .73, 1.7], [3.2, 1.02, .46, .34, Y, 1.8], [2.4, 1.12, .53, .38, Y, 1.9], [1.5, 1.08, .52, .36, Y, 2], [.3, .96, .44, .3, Y, 2], [-1.2, .8, .34, .24, Y, 2], [-2.8, .64, .25, .2, Y, 2], [-4.2, .5, .15, .13, Y, 2.2], [-5.0, .3, .06, .06, Y, 2.2]];
    b.loft(chine(nose).filter(q => q.at >= 4.5), 0, 0, 0, L, { crease: 1 }); b.loft(chine(nose).filter(q => q.at <= 4.5), 0, 0, 0, M, { crease: 1 });
    coat(b, nose, 4.45, -4.6, .5, PI - .5, D);
    const mid = [[2.0, 1.7, .06, .08, Y, 2.2], [1.3, 2.4, .14, .16, Y, 2.4], [.3, 2.7, .2, .22, Y, 2.6], [-1.4, 2.8, .2, .22, Y, 2.8], [-3.0, 2.84, .16, .18, Y, 2.8], [-4.0, 2.8, .1, .12, Y, 2.8], [-4.35, 2.7, .05, .06, Y, 2.8]];
    b.loft(chine(mid), 0, 0, 0, M, { crease: 1 }); coat(b, mid, 1.6, -4.1, .42, PI - .42, D);
    /* canopy with a mid frame, sensor ball ahead of it, spine fairing and second ball behind */
    b.loft(spl([[3.75, .1, 1.0, 1.07], [3.4, .5, .98, 1.4], [2.9, .66, 1.0, 1.62], [2.4, .66, 1.04, 1.66], [1.9, .56, 1.08, 1.56], [1.45, .3, 1.14, 1.36]]).map(q => fus(...q, 2, 0, 24)), 0, 0, 0, [0x6a5a34, 0, 0, .95, 0, .08], { crease: 1.2 });
    b.tube([[-.34, 1.06, 2.62], [-.28, 1.44, 2.6], [0, 1.68, 2.58], [.28, 1.44, 2.6], [.34, 1.06, 2.62]], .024, D, { seg: 5 }); b.sph(.09, -.12, 1.08, 3.86, 'g', { seg: 10 }); b.sph(.08, 0, 1.36, 1.2, 'g', { seg: 8 });
    b.cyl(.014, .5, 0, .68, 5.58, 'm', { rx: HP, seg: 5 }); for (const z of [.4, -.9]) b.box(.34, .02, .5, 0, 1.2 - (.4 - z) * .1, z, M, { rx: .1, bevel: 0 });
    b.sym(s => {
      /* root extension ahead of the intake, trapezoid wing */
      foil(b, [{ x: s * .42, y: Y + .02, z: 2.95, c: 2.2, t: .035 }, { x: s * 1.3, y: Y, z: 1.95, c: 1.1, t: .05 }], L); foil(b, [{ x: s * .5, y: Y + .02, z: 2.62, c: 1.9, t: .046 }, { x: s * 1.26, y: Y, z: 1.76, c: .9, t: .066 }], D);
      const R = { x: s * 1.25, y: Y, z: 1.15, c: 4.0, t: .045 }, T = { x: s * 3.85, y: Y - .06, z: -1.72, c: .9, t: .045 }, K = mix(R, T, .8);
      foil(b, [R, K], L, { r: [0, .1] }); foil(b, [R, K], D, { r: [.104, .74] }); foil(b, [mix(R, T, .04), mix(R, T, .42)], M, { r: [.745, 1] }); foil(b, [mix(R, T, .43), K], L, { r: [.745, 1] }); foil(b, [K, T], 't');
      patch(foil, b, R, T, .3, .56, [.1, .4], M); patch(foil, b, R, T, .62, .79, [.12, .66], M);
      /* engine: raked intake under the extension, round bay humped above and below the body, nozzle */
      intake(b, s * .44, s * 1.2, [[1.2, 0], [1.72, 0], [2.2, Y - .05], [1.2, Y - .05]], M);
      b.loft(spl([[1.25, .74, .0, .8, 6], [.4, .8, -.02, .92, 4], [-.8, .88, .0, 1.06, 2.6], [-2.4, .9, .06, 1.1, 2.2], [-3.6, .84, .16, 1.04, 2], [-4.05, .78, .2, .98, 2]], 2).map(q => fus(...q, s * .82)), 0, 0, 0, M, { crease: 1 });
      b.loft(spl([[-.6, .3, .9, 1.02], [-1.2, .56, .9, 1.1], [-2.4, .62, .9, 1.14], [-3.5, .56, .9, 1.08], [-3.95, .5, .86, 1.0]], 2).map(q => fus(...q, 2.2, s * .82, 14)), 0, 0, 0, D, { crease: 1 });
      nozzle(b, s * .82, .59, -4.08, .38, .78); b.box(.24, .03, .34, s * .82, 1.13, -1.9, 'k', { bevel: 0 });
      /* side bay blister, boom, all-moving tailplane and small canted fin */
      b.loft([{ at: 1.5, pts: S.rr(.1, .06, .02, .6, s * 1.3) }, { at: .9, pts: S.rr(.26, .22, .06, .58, s * 1.34) }, { at: -.7, pts: S.rr(.26, .22, .06, .58, s * 1.36) }, { at: -1.2, pts: S.rr(.1, .06, .02, .6, s * 1.36) }], 0, 0, 0, L, { crease: 1 });
      b.loft([{ at: -2.2, pts: S.rr(.36, .28, .1, Y, s * 1.3) }, { at: -3.8, pts: S.rr(.34, .24, .08, Y - .02, s * 1.36) }, { at: -4.6, pts: S.rr(.1, .07, .03, Y - .02, s * 1.38) }], 0, 0, 0, M, { crease: 1 });
      const A = { x: s * 1.42, y: Y - .04, z: -2.78, c: 1.75, t: .045 }, B = { x: s * 3.0, y: Y - .04, z: -4.2, c: .72, t: .045 }; foil(b, [A, B], L, { r: [0, .12] }); foil(b, [A, B], D, { r: [.125, .78] }); foil(b, [A, B], M, { r: [.785, 1] });
      const FR = { y: .92, x: s * 1.34, z: -2.0, c: 1.9, t: .055 }, FT = { y: 2.25, x: s * 2.0, z: -3.3, c: .82, t: .05 }, FK = mix(FR, FT, .55); fin(b, [FR, FK], L, { r: [0, .1] }); fin(b, [FR, FK], D, { r: [.104, 1] }); fin(b, [FK, FT], 't');
      b.box(.03, .03, .07, s * 3.86, Y - .06, -2.0, s > 0 ? RED : GRN);
    });
    b.meta.muzzle = [.3, .3, 1.4]; b.meta.muzzle2 = [-.3, .3, 1.4]; b.meta.mh = 2.5; b.meta.exhaust = [[.82, .59, -4.9], [-.82, .59, -4.9]];
  },
  /* MiG-29: drooped nose, ogival root extensions with louvred auxiliary intakes, wide-set engines, fin roots carried forward over the wing */
  fulcrum(b) {
    const B = met(0xa9bcc0, .15, .55), G = met(0x7d8a86, .3), Y = .8;
    const fz = [[4.85, .03, .56, .59, 2], [4.55, .28, .43, .72, 2], [4.0, .56, .36, .96, 2], [3.4, .74, .34, 1.14, 2.1], [2.7, .84, .38, 1.24, 2.2], [1.8, .86, .5, 1.32, 2.4], [.8, .8, .6, 1.32, 2.4], [-.6, .72, .66, 1.24, 2.4], [-2.2, .58, .7, 1.1, 2.4], [-3.6, .46, .68, .96, 2.6], [-4.35, .4, .74, .86, 3]];
    const fd = spl(fz); b.loft(fd.filter(q => q[0] >= 4.0).map(q => fus(...q)), 0, 0, 0, G, { crease: 1.1 }); b.loft(fd.filter(q => q[0] <= 4.0).map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 }); b.cyl(.014, .6, 0, .58, 5.1, 'm', { rx: HP, seg: 5 });
    b.loft(spl([[3.45, .1, 1.04, 1.12], [3.1, .48, 1.02, 1.42], [2.6, .62, 1.08, 1.62], [2.1, .6, 1.16, 1.62], [1.65, .46, 1.2, 1.52], [1.2, .24, 1.24, 1.38]]).map(q => fus(...q, 2, 0, 24)), 0, 0, 0, [0x7fb0c8, 0, 0, .95, 0, .1], { crease: 1.2 });
    b.tube([[-.27, 1.12, 2.92], [-.22, 1.38, 2.88], [0, 1.54, 2.86], [.22, 1.38, 2.88], [.27, 1.12, 2.92]], .024, 'p', { seg: 5 }); b.tube([[0, 1.61, 2.6], [0, 1.64, 2.1], [0, 1.54, 1.65]], .016, 'p', { seg: 4 }); b.sph(.085, -.13, 1.12, 3.6, 'g', { seg: 10 });
    b.loft(spl([[1.4, .3, 1.2, 1.36], [.6, .44, 1.2, 1.44], [-1.0, .4, 1.1, 1.36], [-2.4, .2, 1.0, 1.16]], 2).map(q => fus(...q, 2.2, 0, 14)), 0, 0, 0, 'p', { crease: 1 });
    /* root extensions curving out into the wing */
    b.loft(spl([[2.75, .74, .04, .05, Y + .02, 1.5], [2.3, .98, .06, .07, Y, 1.5], [1.7, 1.46, .1, .1, Y, 1.6], [1.1, 1.92, .12, .13, Y, 1.8], [.6, 2.2, .14, .15, Y, 2], [-1.0, 2.3, .16, .18, Y, 2.4], [-2.8, 2.3, .15, .16, Y, 2.4], [-3.7, 2.2, .1, .1, Y, 2.4]], 2).map(([z, w, hu, hl, cy, e]) => ({ at: z, pts: lens(w, hu, hl, cy, e, e, 0, 28) })), 0, 0, 0, 'p', { crease: 1 });
    b.sym(s => {
      for (let i = 0; i < 6; i++) b.box(.4, .03, .075, s * .7, Y + .125 + i * .004, 1.42 - i * .15, i % 2 ? 'k' : 'd', { ry: s * .12, bevel: 0 });
      /* rectangular intakes with a sharp overhanging ramp, engine bays bulging above the tail */
      intake(b, s * .36, s * 1.06, [[.6, .02], [1.12, .02], [1.62, Y - .06], [.6, Y - .06]], B);
      b.loft(spl([[.7, .7, .02, .8, 6], [-.2, .74, .02, .92, 4], [-1.4, .78, .06, 1.02, 2.4], [-2.8, .78, .12, 1.04, 2], [-3.55, .72, .16, .96, 2]], 2).map(q => fus(...q, s * .72)), 0, 0, 0, 'p', { crease: 1 });
      nozzle(b, s * .72, .56, -3.58, .355, .8);
      /* wing: slats, flaps, team tips and a short-range missile; pylons with a radar missile and a bomb */
      const R = { x: s * 1.08, y: Y, z: .52, c: 2.95, t: .05 }, T = { x: s * 3.35, y: Y - .1, z: -1.75, c: .95, t: .05 }, K = mix(R, T, .78);
      foil(b, [R, K], G, { r: [0, .09] }); foil(b, [R, K], 'p', { r: [.094, .74] }); foil(b, [mix(R, T, .03), mix(R, T, .42)], PD, { r: [.747, 1] }); foil(b, [mix(R, T, .43), K], PD, { r: [.747, 1] }); foil(b, [K, T], 't');
      plate(b, [[-.2, Y - .02], [-1.3, Y - .02], [-1.15, Y - .24], [-.35, Y - .24]], s * 1.92, s * 2.0, G, .012); missile(b, s * 1.96, Y - .34, -1.55, 2.0, .075, WH, [[.02, 3.2, .13], [.5, 3.4, .13]]);
      plate(b, [[-.95, Y - .06], [-1.8, Y - .06], [-1.7, Y - .22], [-1.05, Y - .22]], s * 2.62, s * 2.69, G, .012); missile(b, s * 2.655, Y - .3, -2.0, 1.5, .05, WH, [[.02, 3.6, .14], [.74, 3, .08]]);
      /* tail: booms, swept tailplanes reaching past the nozzles, fins with the long forward root */
      b.loft([{ at: -1.7, pts: S.rr(.34, .3, .1, Y, s * 1.12) }, { at: -3.4, pts: S.rr(.32, .26, .08, Y - .02, s * 1.14) }, { at: -4.1, pts: S.rr(.1, .08, .03, Y - .02, s * 1.16) }], 0, 0, 0, 'p', { crease: 1 });
      const A = { x: s * 1.2, y: Y - .04, z: -2.55, c: 1.55, t: .05 }, E = { x: s * 2.5, y: Y - .06, z: -3.95, c: .75, t: .05 }; foil(b, [A, E], 'p', { r: [0, .72] }); foil(b, [A, E], PD, { r: [.727, 1] });
      fin(b, [{ y: .92, x: s * 1.1, z: .05, c: 2.6, t: .04 }, { y: 1.2, x: s * 1.12, z: -1.35, c: 1.2, t: .06 }], 'p');
      const FR = { y: .95, x: s * 1.1, z: -1.2, c: 2.3, t: .06 }, FT = { y: 2.85, x: s * 1.34, z: -3.0, c: .85, t: .05 }, FK = mix(FR, FT, .6); fin(b, [FR, FK], 'p', { r: [0, .72] }); fin(b, [FR, FK], PD, { r: [.727, 1] }); fin(b, [FK, FT], 't'); b.box(.05, .1, .5, s * 1.35, 2.86, -3.45, G, { bevel: 0 });
      fin(b, [{ y: .12, x: s * 1.18, z: -2.7, c: .6, t: .06 }, { y: .7, x: s * 1.12, z: -2.3, c: 1.2, t: .06 }], G);
    });
    b.meta.muzzle = [1.96, .4, .5]; b.meta.muzzle2 = [-1.96, .4, .5]; b.meta.mh = 3.0; b.meta.exhaust = [[.72, .56, -4.4], [-.72, .56, -4.4]];
  },
});

Object.assign(HELI, {
  /* Ka-52: two rotors on one tall mast, wide side-by-side cockpit behind flat glass, engines in pods beside the mast, no tail rotor */
  hokum(b) {
    const H = met(0x4e5a54, .2, .55), H2 = met(0x6c7a71, .2, .55), HD = met(0x343c39, .2, .55);
    b.loft(spl([[3.62, .28, .74, .98, 2], [3.46, .7, .56, 1.14, 2.2], [3.05, 1.16, .4, 1.3, 2.6], [2.4, 1.5, .3, 1.42, 3], [1.5, 1.66, .27, 1.5, 3.4], [.5, 1.66, .3, 1.7, 3.6], [-.8, 1.54, .42, 1.8, 3.4], [-1.6, 1.16, .7, 1.76, 3], [-2.4, .74, 1.0, 1.68, 2.6]], 3).map(q => fus(...q)), 0, 0, 0, H, { crease: 1.1 });
    b.loft([[-2.3, .78, .98, 1.69, 2.6], [-3.2, .6, 1.08, 1.64, 2.5]].map(q => fus(...q)), 0, 0, 0, H, { crease: 1.1 }); b.loft([[-3.2, .62, 1.07, 1.65, 2.5], [-3.75, .54, 1.12, 1.62, 2.5]].map(q => fus(...q)), 0, 0, 0, 't', { crease: 1.1 }); b.loft([[-3.75, .52, 1.13, 1.61, 2.5], [-5.1, .3, 1.24, 1.54, 2.4]].map(q => fus(...q)), 0, 0, 0, H, { crease: 1.1 });
    b.lathe([[.25, 0], [.25, .06], [.2, .2], [.1, .28], [.001, .3]], 0, .86, 3.5, 'd', { seg: 14, crease: 1.2 });
    /* cockpit: flat armoured panes in a heavy frame */
    blk(b, [[.7, 1.3, 2.78], [.84, 1.32, .95], [.52, 2.08, 1.98], [.58, 2.14, .95]], H, .04);
    b.sym(s => {
      pane(b, [[s * .05, 1.44, 2.67], [s * .62, 1.44, 2.67], [s * .47, 2.0, 2.09], [s * .05, 2.0, 2.09]]); pane(b, [[s * .722, 1.44, 2.55], [s * .815, 1.44, 1.9], [s * .625, 2.0, 1.84], [s * .55, 2.0, 2.05]]); pane(b, [[s * .818, 1.44, 1.78], [s * .825, 1.44, 1.08], [s * .625, 2.02, 1.08], [s * .622, 2.0, 1.72]]);
      b.box(.4, .02, .56, s * .28, 2.125, 1.46, 'g', { bevel: 0, rx: .06 }); b.tube([[s * .5, 1.3, 2.95], [s * .52, 1.72, 2.7]], .012, 'm', { seg: 4, n: 1 });
      /* engine pod: rounded intake with its dust ball, long barrel, turned-out exhaust shroud */
      b.lathe([[.001, -.95], [.24, -.9], [.33, -.5], [.36, .2], [.35, 1.3], [.31, 1.5], [.24, 1.55]], s * .84, 1.98, -.35, H2, { seg: 16, crease: .7 }); b.cyl(.25, .02, s * .84, 1.98, 1.14, 'k', { rx: HP, seg: 14 }); b.lathe([[.18, 1.42], [.2, 1.56], [.17, 1.7], [.09, 1.8], [.001, 1.83]], s * .84, 1.98, -.35, IRON, { seg: 12, crease: 1.2 });
      b.loft([{ at: -1.85, pts: S.rr(.34, .36, .1, 2.04, s * 1.26) }, { at: -.75, pts: S.rr(.44, .46, .14, 1.99, s * 1.06) }], 0, 0, 0, HD, { crease: 1 }); b.box(.25, .27, .03, s * 1.262, 2.04, -1.85, 'k', { bevel: 0 });
      /* stub wing: rocket pod, block of six guided missiles, countermeasure pod on the tip */
      foil(b, [{ x: s * .75, y: 1.3, z: .62, c: 1.3, t: .15 }, { x: s * 2.7, y: 1.12, z: .3, c: .95, t: .14 }], H); patch(foil, b, { x: s * .75, y: 1.3, z: .62, c: 1.3, t: .15 }, { x: s * 2.7, y: 1.12, z: .3, c: .95, t: .14 }, .28, .92, [.66, .97], HD, .012);
      for (const [px, py] of [[1.4, 1.2], [2.1, 1.14]]) plate(b, [[.3, py], [-.45, py], [-.36, py - .22], [.2, py - .22]], s * px - .045, s * px + .045, H, .015);
      rocketPod(b, s * 1.4, .74, -.1, .27, 1.5, 'd'); for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) { const x = s * 2.1 + (i - 1) * .19, y = .83 - j * .19; b.lathe([[.001, -.95], [.075, -.95], [.085, -.9], [.085, .92], [.07, .95], [.06, .9], [.001, .9]], x, y, -.1, H, { seg: 8, crease: .6 }); b.cyl(.058, .02, x, y, .82, 'k', { rx: HP, seg: 8 }); } for (const z of [-.6, .4]) b.box(.62, .42, .06, s * 2.1, .74, z, 'd', { bevel: 0 });
      b.lathe([[.001, -.8], [.08, -.78], [.12, -.6], [.12, .5], [.07, .68], [.001, .72]], s * 2.76, 1.12, -.12, 'd', { seg: 10, crease: 1 }); b.box(.04, .04, .07, s * 2.86, 1.12, .3, s > 0 ? RED : GRN);
      /* undercarriage, tailplane with endplate fins */
      bx(b, .14, .3, .16, s * .84, .42, -.72, H, .02); b.tube([[s * .8, .5, -.72], [s * 1.08, .28, -.78]], .05, 'm', { seg: 6, n: 1 }); tyre(b, s * 1.14, .1, -.78, .3, .18);
      foil(b, [{ x: 0, y: 1.42, z: -4.15, c: .75, t: .1 }, { x: s * 1.45, y: 1.42, z: -4.25, c: .62, t: .1 }], H); const F0 = { y: .98, x: s * 1.45, z: -4.2, c: .7, t: .09 }, F1 = { y: 1.5, x: s * 1.45, z: -4.0, c: .95, t: .09 }, F2 = { y: 2.2, x: s * 1.45, z: -4.4, c: .6, t: .09 }; fin(b, [F0, F1], H); fin(b, [F1, F2], 't');
      b.box(.02, .7, .02, s * .845, 1.0, .9, 'k', { bevel: 0 }); vent2(b, s, -.1);
    });
    fin(b, [{ y: 1.3, x: 0, z: -4.2, c: 1.5, t: .1 }, { y: 2.0, x: 0, z: -4.75, c: 1.2, t: .1 }, { y: 2.75, x: 0, z: -5.2, c: .85, t: .1 }], H, { r: [0, .7] }); fin(b, [{ y: 1.36, x: 0, z: -4.2, c: 1.5, t: .1 }, { y: 2.0, x: 0, z: -4.75, c: 1.2, t: .1 }, { y: 2.7, x: 0, z: -5.2, c: .85, t: .1 }], HD, { r: [.708, 1] }); fin(b, [{ y: .72, x: 0, z: -4.5, c: .5, t: .1 }, { y: 1.3, x: 0, z: -4.3, c: .9, t: .1 }], H);
    /* mast fairing between the pods, nose sight ball, nose wheel, 30 mm cannon on the right cheek */
    blk(b, [[.42, 1.7, 1.0], [.5, 1.7, -1.7], [.34, 2.34, .5], [.34, 2.4, -.7], [.24, 2.0, -1.9]], H2, .06); b.lathe([[.36, 0], [.28, .16], [.2, .32], [.001, .32]], 0, 2.34, -.1, 'd', { axis: 'y', seg: 14 }); deck2(b);
    b.cyl(.2, .14, 0, .42, 3.0, 'd', { seg: 12 }); b.sph(.24, 0, .26, 3.0, 'd', { seg: 14 }); b.box(.2, .16, .03, 0, .25, 3.235, 'g', { bevel: 0 }); b.tube([[0, .4, 2.0], [0, .16, 2.1]], .05, 'm', { seg: 6, n: 1 }); b.sym(s => tyre(b, s * .11, .06, 2.1, .2, .12));
    b.part('turret', [-.9, .66, .5]); bx(b, .34, .36, 1.0, -.95, .66, .35, 'd', .05); b.part('barrel', [-.95, .66, .8], 'turret'); auto(b, -.95, .66, .8, 1.75, .045);
    rotor(b, 'rotor', 0, 2.98, -.1, 5.4, 3, null, { hub: .26, mast: .5, c: .33 }); rotor(b, 'rotor2', 0, 3.86, -.1, 5.4, 3, null, { dir: -1, mast: .9, a0: PI / 3, hub: .26, c: .33 });
    b.meta.muzzle = [2.1, .74, .9]; b.meta.muzzle2 = [-2.1, .74, .9]; b.meta.muzzleB = [-.95, .66, 2.5]; b.meta.mh = 4.0; grow(b, 1.12);
  },
  /* An-2: fat radial-engined biplane, greenhouse cockpit, one strut a side, fixed gear; band across the upper wing */
  colt(b) {
    const BL = met(0x9db4b8, .1, .6), y0 = 1.34;
    b.loft(spl([[2.75, 1.26, .72, 1.98, 2.2], [2.2, 1.36, .56, 2.08, 2.8], [1.2, 1.4, .52, 2.12, 3.2], [-.6, 1.34, .56, 2.1, 3.2], [-1.8, 1.06, .74, 1.98, 3], [-3.0, .66, 1.06, 1.84, 2.6], [-4.3, .26, 1.4, 1.72, 2.2]]).map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 });
    /* cowling with a dark mouth, cylinders, cowl flaps, exhaust */
    b.lathe([[.5, 0], [.7, 0], [.74, .06], [.74, .7], [.7, .9], [.62, 1.0], [.52, .98]], 0, y0, 2.72, 'p', { seg: 20, crease: .8 }); b.lathe([[.52, .98], [.56, .6], [.001, .6]], 0, y0, 2.72, 'k', { seg: 18 });
    for (let i = 0; i < 9; i++) { const a = i * TAU / 9; b.box(.17, .26, .16, Math.sin(a) * .37, y0 + Math.cos(a) * .37, 3.42, IRON, { rz: -a, bevel: 0 }); } b.lathe([[.2, .6], [.2, .74], [.12, .92], [.001, .95]], 0, y0, 2.72, 'd', { seg: 12, crease: 1 });
    for (let i = 0; i < 8; i++) { const a = -1.7 + i * .485; b.box(.26, .02, .22, Math.sin(a) * .755, y0 + Math.cos(a) * .755, 2.7, PD, { rz: -a, bevel: 0 }); } b.tube([[-.5, .82, 2.9], [-.66, .66, 2.5], [-.68, .6, 2.0]], .09, IRON, { seg: 8 });
    /* greenhouse cockpit bulging past the fuselage sides */
    blk(b, [[.5, 1.9, 2.56], [.76, 1.86, 2.3], [.76, 1.86, 1.3], [.5, 2.46, 1.98], [.56, 2.5, 1.3]], 'p', .03);
    b.sym(s => { pane(b, [[s * .03, 1.98, 2.52], [s * .48, 1.98, 2.52], [s * .46, 2.4, 2.1], [s * .03, 2.4, 2.1]]); pane(b, [[s * .56, 1.96, 2.44], [s * .74, 1.96, 2.24], [s * .58, 2.4, 1.98], [s * .52, 2.4, 2.06]]); pane(b, [[s * .75, 1.96, 2.14], [s * .75, 1.96, 1.4], [s * .6, 2.42, 1.4], [s * .575, 2.4, 1.94]]); });
    b.sym(s => {
      /* upper wing: slat, ailerons and flaps, broad team band; lower wing */
      const U = (x, d = 0) => { const a = Math.abs(x), u = Math.max(0, a - 5.0) / .75; return { x: s * a, y: 2.52 + a * .025 + d, z: 1.62 - u * u * .4, c: 1.62 - u * u * .95, t: .13 }; };
      foil(b, [U(0), U(3.5)], 'p', { r: [0, .76] }); foil(b, [U(3.5), U(4.7)], 't', { r: [0, .76] }); foil(b, [4.7, 5.0, 5.35, 5.6, 5.75].map(x => U(x)), 'p'); foil(b, [U(0), U(.5)], 'p', { r: [.76, 1] }); foil(b, [U(.5), U(2.4)], PD, { r: [.77, 1] }); foil(b, [U(2.42), U(4.7)], PD, { r: [.77, 1] });
      for (const x of [.9, 1.8, 2.7]) b.box(.03, .02, 1.2, s * x, 2.645 + x * .025, .92, PD, { bevel: 0 });
      const W = x => { const a = Math.abs(x), u = Math.max(0, a - 3.7) / .6; return { x: s * a, y: .7 + a * .035, z: 1.4 - u * u * .3, c: 1.3 - u * u * .7, t: .13 }; };
      foil(b, [W(.4), W(3.7)], 'p', { r: [0, .72] }); foil(b, [W(.5), W(3.7)], PD, { r: [.73, 1] }); foil(b, [3.7, 4.0, 4.2, 4.3].map(W), 'p');
      /* interplane strut, bracing wires, gear legs and wheels */
      chunk(b, [[s * 3.3, .82, 1.1], [s * 3.36, .82, .75], [s * 3.42, .82, 1.1], [s * 3.36, .82, .5], [s * 3.3, 2.58, 1.15], [s * 3.42, 2.58, 1.15], [s * 3.36, 2.58, .55]], PD, .015); for (const [p, q] of [[[.66, 1.0], [3.3, 2.5]], [[.6, 2.5], [3.3, .84]]]) for (const z of [1.05, .62]) bar(b, [s * p[0], p[1], z], [s * q[0], q[1], z], .014, 'm', 4);
      bar(b, [s * .5, .74, 1.9], [s * 1.12, .44, 1.62], .06, PD, 8); bar(b, [s * .5, .74, 1.1], [s * 1.12, .44, 1.62], .045, PD, 6); bar(b, [s * .68, 1.2, 1.62], [s * 1.12, .5, 1.62], .05, 'm', 6); tyre(b, s * 1.24, .42, 1.62, .42, .24);
      for (let i = 0; i < 4; i++) b.cyl(.13, .03, s * .7, 1.56, .5 - i * .5, 'g', { rz: HP, seg: 12 });
      const H = x => { const a = Math.abs(x), u = Math.max(0, a - 1.5) / .6; return { x: s * a, y: 1.66, z: -3.05 - a * .05 - u * u * .3, c: 1.1 - u * u * .65, t: .1 }; }; foil(b, [0, 1.5, 1.8, 2.0, 2.1].map(H), 'p', { r: [0, .6] }); foil(b, [.15, 1.5, 1.8, 2.0].map(H), PD, { r: [.62, 1] }); bar(b, [s * .3, 1.22, -3.4], [s * 1.2, 1.6, -3.5], .025, 'm', 5);
    });
    const FS = [[1.66, -2.55, 1.9], [2.3, -2.9, 1.6], [2.85, -3.14, 1.3], [3.15, -3.4, .95], [3.28, -3.62, .55]].map(([y, z, c]) => ({ y, x: 0, z, c, t: .09 })); fin(b, FS, 'p', { r: [0, .56] }); fin(b, FS.map(q => ({ ...q, t: .1 })), 't', { r: [.575, 1] });
    b.box(.03, .9, .72, .705, 1.2, -.9, PD, { bevel: 0 }); bar(b, [0, 1.36, -3.9], [0, .92, -4.2], .04, 'm', 6); tyre(b, 0, .78, -4.24, .2, .12); whip(b, 0, 2.62, .3, .6); b.box(.02, .02, 1, 0, 2.66, .9, 'k', { bevel: 0 });
    prop(b, 0, y0, 3.86, 1.36, 4, .3, [0x2a2c2e, 0, 0, .5, 0, .45]); b.lathe([[.13, -.12], [.13, .08], [.08, .2], [.001, .22]], 0, y0, 3.86, IRON, { seg: 10, crease: 1 }); for (let i = 0; i < 4; i++) b.box(.16, .16, .03, Math.sin(i * HP) * 1.24, y0 + Math.cos(i * HP) * 1.24, 3.87, 0xd9a520, { bevel: 0 });
    b.part('body'); b.meta.muzzle = [0, 1.3, 3.0]; b.meta.mh = 3.4; grow(b, 1.2);
  },
});
/* cooling louvres on the Ka-52's flank and mast fairing */
function vent2(b, s, z) { for (let i = 0; i < 4; i++) b.box(.03, .03, .5, s * .845, 1.36 - i * .09, z - .3, 'k', { bevel: 0 }); }
function deck2(b) { b.box(.4, .03, .5, 0, 2.375, -.95, 'k', { bevel: 0, rx: .28 }); for (let i = 0; i < 4; i++) b.box(.38, .03, .05, 0, 2.42 - i * .035, -.78 - i * .12, PD, { bevel: 0, rx: .6 }); }

/* Sukhoi heavy-fighter airframe behind the cockpit: blended centre body, wide-set engines, wings, twin fins, tail sting.
   C = { top, mid, edge, flap }, o.sting radius of the tail boom, o.fin fin height */
function suk(b, C, o = {}) {
  const Y = .84, r = o.sting || .16;
  b.loft(spl([[3.3, .8, .05, .06, Y, 1.5], [2.7, 1.12, .08, .09, Y, 1.5], [2.1, 1.6, .11, .12, Y, 1.6], [1.5, 2.1, .14, .15, Y, 1.8], [1.0, 2.36, .15, .16, Y, 2], [-1.0, 2.42, .17, .18, Y, 2.4], [-3.0, 2.42, .16, .16, Y, 2.4], [-3.8, 2.36, .1, .1, Y, 2.4]], 2).map(([z, w, hu, hl, cy, e]) => ({ at: z, pts: lens(w, hu, hl, cy, e, e, 0, 28) })), 0, 0, 0, C.top, { crease: 1 });
  b.loft(spl([[-2.6, .4, Y - .16, Y + .2], [-3.8, r * 2.3, Y - r, Y + r], [-4.9, r * 2, Y - r * .9, Y + r * .9], [-5.35, r * .9, Y - r * .3, Y + r * .5]], 2).map(q => fus(...q, 2, 0, 16)), 0, 0, 0, C.mid, { crease: 1 });
  b.sym(s => {
    intake(b, s * .34, s * 1.06, [[.7, .04], [1.24, .04], [1.8, Y - .06], [.7, Y - .06]], C.mid);
    b.loft(spl([[.8, .72, .04, .82, 6], [-.2, .76, .04, .94, 4], [-1.4, .82, .06, 1.06, 2.4], [-3.0, .82, .1, 1.08, 2], [-3.85, .76, .14, 1.0, 2]], 2).map(q => fus(...q, s * .72)), 0, 0, 0, C.top, { crease: 1 }); nozzle(b, s * .72, .57, -3.88, .37, .82);
    const R = { x: s * 1.14, y: Y, z: .82, c: 3.1, t: .05 }, T = { x: s * 3.7, y: Y - .04, z: -1.62, c: 1.02, t: .05 }, K = mix(R, T, .8);
    foil(b, [R, K], C.edge, { r: [0, .1] }); foil(b, [R, K], C.top, { r: [.104, .74] }); foil(b, [mix(R, T, .03), mix(R, T, .44)], C.flap, { r: [.747, 1] }); foil(b, [mix(R, T, .45), K], C.flap, { r: [.747, 1] }); foil(b, [K, T], 't'); b.lathe([[.001, -.9], [.03, -.86], [.045, -.6], [.045, .3], [.001, .46]], s * 3.76, Y - .04, -1.98, C.flap, { seg: 7, crease: .8 });
    if (C.spot) { patch(foil, b, R, T, .16, .4, [.16, .5], C.spot); patch(foil, b, R, T, .5, .74, [.3, .7], C.spot); }
    b.loft([{ at: -1.8, pts: S.rr(.32, .28, .1, Y, s * 1.24) }, { at: -3.5, pts: S.rr(.3, .24, .08, Y - .02, s * 1.26) }, { at: -4.3, pts: S.rr(.1, .08, .03, Y - .02, s * 1.28) }], 0, 0, 0, C.mid, { crease: 1 });
    const A = { x: s * 1.3, y: Y - .04, z: -2.75, c: 1.55, t: .05 }, E = { x: s * 2.72, y: Y - .06, z: -4.15, c: .78, t: .05 }; foil(b, [A, E], C.edge, { r: [0, .12] }); foil(b, [A, E], C.top, { r: [.125, 1] });
    const h = o.fin || 2.75, FR = { y: .92, x: s * 1.22, z: -1.7, c: 2.05, t: .06 }, FT = { y: h, x: s * 1.3, z: -3.15, c: .98, t: .05 }, FK = mix(FR, FT, .58); fin(b, [FR, FK], C.top, { r: [0, .72] }); fin(b, [FR, FK], C.flap, { r: [.727, 1] }); fin(b, [FK, FT], 't'); fin(b, [{ y: .1, x: s * 1.22, z: -2.95, c: .6, t: .06 }, { y: .7, x: s * 1.22, z: -2.5, c: 1.2, t: .06 }], C.mid);
    b.box(.03, .03, .07, s * 3.78, Y - .02, -1.5, s > 0 ? RED : GRN);
  });
  b.meta.exhaust = [[.72, .57, -4.75], [-.72, .57, -4.75]];
}
/* pylon with a store under it */
const pylon = (b, x, y, z, L, col, d = .24) => plate(b, [[z + L / 2, y], [z - L / 2, y], [z - L * .36, y - d], [z + L * .32, y - d]], x - .035, x + .035, col, .012);

Object.assign(JET, {
  /* J-16: two-seat heavy fighter, long canopy over tandem cockpits, dark radome, a full load of long white missiles */
  j16(b) {
    const C = { top: met(0x6b757c), mid: met(0x8b959b), edge: met(0x4a5359), flap: met(0x7d878e), spot: met(0x59636a) };
    const fz = spl([[5.6, .03, .62, .65, 2], [5.3, .26, .5, .76, 2], [4.8, .5, .42, .96, 2], [4.55, .58, .4, 1.04, 2], [4.1, .72, .38, 1.16, 2], [3.4, .84, .38, 1.26, 2.1], [2.5, .88, .44, 1.32, 2.2], [1.4, .86, .52, 1.4, 2.4], [.2, .8, .6, 1.4, 2.4], [-1.2, .66, .66, 1.26, 2.4], [-2.8, .46, .68, 1.02, 2.4]]);
    b.loft(fz.filter(q => q[0] >= 4.55).map(q => fus(...q)), 0, 0, 0, C.edge, { crease: 1.1 }); b.loft(fz.filter(q => q[0] <= 4.55).map(q => fus(...q)), 0, 0, 0, C.mid, { crease: 1.1 }); b.cyl(.013, .5, 0, .64, 5.82, 'm', { rx: HP, seg: 5 });
    b.loft(spl([[4.2, .1, 1.08, 1.15], [3.85, .5, 1.06, 1.44], [3.3, .64, 1.1, 1.64], [2.7, .64, 1.16, 1.7], [2.1, .62, 1.22, 1.72], [1.5, .46, 1.28, 1.6], [1.05, .22, 1.32, 1.46]]).map(q => fus(...q, 2, 0, 24)), 0, 0, 0, SMOKE, { crease: 1.2 });
    for (const [z, h] of [[3.72, 1.55], [2.62, 1.72], [1.62, 1.62]]) b.tube([[-.3, 1.16, z], [-.25, h - .16, z - .03], [0, h, z - .05], [.25, h - .16, z - .03], [.3, 1.16, z]], .026, C.edge, { seg: 5 }); b.sph(.085, .13, 1.16, 4.28, 'g', { seg: 10 });
    b.loft(spl([[1.3, .34, 1.26, 1.46], [.4, .46, 1.26, 1.5], [-1.0, .38, 1.12, 1.36], [-2.4, .2, .96, 1.14]], 2).map(q => fus(...q, 2.2, 0, 14)), 0, 0, 0, C.top, { crease: 1 });
    suk(b, C); b.sym(s => { for (const [x, z, L] of [[1.75, -.3, 2.2], [2.45, -.9, 2.2], [3.12, -1.5, 1.6]]) { pylon(b, s * x, .78, z, .95, C.mid, .2); missile(b, s * x, .5, z - L * .5, L, L > 2 ? .075 : .055, WH, [[.02, 3.2, .13], [L > 2 ? .56 : .74, 2.9, .12]]); } }); for (const z of [-1.7, .3]) missile(b, 0, .42, z - .7, 1.7, .075, WH, [[.02, 3.0, .12], [.5, 3.0, .12]]);
    b.meta.muzzle = [1.75, .5, .9]; b.meta.muzzle2 = [-1.75, .5, .9]; b.meta.mh = 2.8;
  },
  /* Su-34: flat duck-bill nose under a wide two-abreast cockpit, foreplanes, thick tail boom, winged glide bombs; blue-green over dark patches */
  fullback(b) {
    const C = { top: met(0x4a7078, .3), mid: met(0x8fa9b0, .3), edge: met(0x37474d, .3), flap: met(0x3d5a62, .3), spot: met(0x2f4045, .3) }, Y = .84;
    const rows = [[5.86, .5, .02, .03, .72, 1.6], [5.72, .96, .05, .06, .73, 1.6], [5.45, 1.26, .1, .1, .75, 1.6], [5.0, 1.46, .18, .17, .79, 1.6], [4.4, 1.6, .31, .26, .83, 1.7], [3.8, 1.68, .44, .34, .86, 1.8], [3.0, 1.64, .54, .38, .86, 1.9], [2.0, 1.42, .58, .38, .86, 2.1], [1.0, 1.2, .56, .34, .86, 2.2], [-.4, 1.0, .5, .3, .86, 2.2], [-1.8, .7, .38, .26, .86, 2.2], [-3.0, .44, .2, .2, .86, 2.2]];
    b.loft(chine(rows).filter(q => q.at >= 5.0), 0, 0, 0, C.edge, { crease: 1 }); b.loft(chine(rows).filter(q => q.at <= 5.0), 0, 0, 0, C.mid, { crease: 1 }); coat(b, rows, 4.96, -2.6, .3, PI - .3, C.top); b.cyl(.014, .6, 0, .75, 6.0, 'm', { rx: HP, seg: 5 });
    /* cockpit: broad low canopy with a middle bar and flat front panes */
    b.loft(spl([[4.36, .7, 1.08, 1.17], [4.0, 1.16, 1.1, 1.42], [3.5, 1.28, 1.14, 1.62], [2.9, 1.2, 1.2, 1.68], [2.4, .9, 1.24, 1.62], [1.9, .5, 1.3, 1.5]]).map(q => fus(...q, 2.4, 0, 24)), 0, 0, 0, SMOKE, { crease: 1.2 }); for (const z of [3.62, 2.86]) b.tube([[-.63, 1.2, z], [-.56, 1.52, z - .03], [0, 1.68, z - .04], [.56, 1.52, z - .03], [.63, 1.2, z]], .032, C.top, { seg: 5 }); b.tube([[0, 1.36, 4.14], [0, 1.66, 3.5], [0, 1.73, 2.9], [0, 1.64, 2.3]], .03, C.top, { seg: 5 });
    b.loft(spl([[2.2, .5, 1.3, 1.6], [1.0, .74, 1.26, 1.62], [-.6, .66, 1.16, 1.5], [-2.2, .36, .98, 1.22]], 2).map(q => fus(...q, 2.4, 0, 14)), 0, 0, 0, C.spot, { crease: 1 });
    b.sym(s => { const A = { x: s * .7, y: 1.0, z: 3.0, c: 1.0, t: .05 }, B = { x: s * 1.86, y: .98, z: 2.2, c: .46, t: .05 }; foil(b, [A, B], C.edge, { r: [0, .16] }); foil(b, [A, B], C.top, { r: [.165, 1] }); });
    suk(b, C, { sting: .27, fin: 2.9 }); b.cyl(.1, .3, 0, .9, -5.4, 'd', { rx: HP, seg: 10 });
    const BM = flat(0x5a6450, .7, .1); b.sym(s => { for (const [x, z] of [[1.72, -.2], [2.42, -.85]]) { pylon(b, s * x, .78, z, 1.0, C.mid, .22); b.lathe([[.001, -1.05], [.09, -1.02], [.16, -.6], [.17, .3], [.13, .7], [.05, .96], [.001, 1.0]], s * x, .36, z, BM, { seg: 12, crease: .9 }); for (const k of [-1, 1]) foil(b, [{ x: s * x, y: .53, z: z + .3, c: .3, t: .1 }, { x: s * x + k * .62, y: .53, z: z - .02, c: .2, t: .1 }], WH); for (let i = 0; i < 4; i++) { const a = PI / 4 + i * HP; b.box(.24, .015, .24, s * x + Math.cos(a) * .2, .36 + Math.sin(a) * .2, z - .92, BM, { rz: a, bevel: 0 }); } } pylon(b, s * 3.12, .78, -1.5, .8, C.mid, .16); missile(b, s * 3.12, .56, -2.3, 1.6, .055, WH, [[.02, 3.6, .14], [.74, 3, .08]]); });
    b.meta.muzzle = [1.72, .36, .8]; b.meta.muzzle2 = [-1.72, .36, .8]; b.meta.mh = 3.0;
  },
});
Object.assign(HELI, {
  /* Z-10: slim body, two stepped cockpits of flat glass, chin gun, five-blade rotor, upturned exhausts, tail wheel */
  z10(b) {
    const D = PD; b.loft(spl([[4.5, .2, .62, .86, 2], [4.2, .54, .44, 1.02, 2.4], [3.6, .8, .34, 1.14, 2.8], [2.6, .94, .26, 1.3, 3], [1.4, 1.02, .22, 1.5, 3.2], [.2, 1.08, .24, 1.64, 3.2], [-1.0, 1.0, .36, 1.7, 3], [-2.0, .72, .7, 1.64, 2.8], [-2.9, .54, .92, 1.56, 2.5]], 3).map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 });
    b.loft([[-2.9, .56, .91, 1.57, 2.5], [-3.5, .48, .97, 1.54, 2.5]].map(q => fus(...q)), 0, 0, 0, 't', { crease: 1.1 }); b.loft([[-3.5, .46, .98, 1.53, 2.5], [-5.5, .28, 1.12, 1.46, 2.4]].map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 });
    /* cockpits, the back one well above the front */
    const c1 = [[.38, 1.04, 3.62], [.44, 1.16, 2.3], [.25, 1.7, 2.92], [.29, 1.74, 2.3]], c2 = [[.45, 1.18, 2.4], [.48, 1.4, .8], [.27, 2.2, 1.66], [.31, 2.26, .84]]; blk(b, c1, 'p', .03); blk(b, c2, 'p', .03); for (const c of [c1, c2]) b.sym(s => { const q = c.map(v => [v[0] * s, v[1], v[2]]); pane(b, onq([[0, q[0][1], q[0][2]], q[0], q[2], [0, q[2][1], q[2][2]]], .05, .92, .1, .92), .02, 'g', [0, .5, 1]); pane(b, onq([q[0], q[1], q[3], q[2]], .1, .9, .14, .88), .02, 'g', [s, .3, 0]); });
    /* sight turret on the nose, gun under the chin */
    b.cyl(.2, .3, 0, 1.0, 4.42, 'd', { seg: 14 }); b.sph(.21, 0, 1.17, 4.42, 'd', { seg: 14 }); b.box(.24, .16, .03, 0, 1.02, 4.625, LENS, { bevel: 0 });
    b.part('turret', [0, .3, 3.3]); b.cyl(.24, .2, 0, .28, 3.3, 'd', { seg: 14 }); bx(b, .24, .24, .6, 0, .16, 3.3, 'd', .04); b.part('barrel', [0, .16, 3.5], 'turret'); auto(b, 0, .16, 3.5, 1.35, .034); b.part('body');
    blk(b, [[.34, 1.6, .9], [.4, 1.6, -2.1], [.24, 2.3, .4], [.24, 2.34, -.7], [.18, 1.9, -2.2]], 'p', .06); b.lathe([[.3, 0], [.22, .14], [.15, .26], [.001, .26]], 0, 2.3, -.1, 'd', { axis: 'y', seg: 14 });
    b.sym(s => {
      /* engine: intake with a dust screen, square-shouldered cowl, exhaust turned up and out */
      b.loft(spl([[.86, .42, 1.62, 2.06, 3], [.4, .5, 1.58, 2.14, 3], [-.9, .5, 1.56, 2.14, 3], [-1.5, .4, 1.6, 2.06, 3]], 2).map(q => fus(...q, s * .56, 16)), 0, 0, 0, 'p', { crease: 1 }); b.cyl(.17, .06, s * .56, 1.84, .88, 'k', { rx: HP, seg: 14 }); b.lathe([[.17, .0], [.14, .16], [.001, .2]], s * .56, 1.84, .9, IRON, { seg: 12 }); for (let i = 0; i < 4; i++) b.box(.02, .04, .4, s * .818, 1.98 - i * .08, -.4, 'k', { bevel: 0 });
      b.tube([[s * .6, 1.86, -1.3], [s * .74, 1.98, -1.62], [s * .92, 2.24, -1.86]], .19, 'd', { seg: 12 }); b.cyl(.15, .04, s * .93, 2.26, -1.88, 'k', { rx: -.7, rz: -s * .6, seg: 12 });
      /* stub wing, rocket pod inboard, four guided missiles outboard */
      const W0 = { x: s * .46, y: 1.08, z: .7, c: 1.1, t: .15 }, W1 = { x: s * 2.24, y: .98, z: .46, c: .8, t: .14 }; foil(b, [W0, W1], 'p'); patch(foil, b, W0, W1, .72, .98, [.05, .95], 't', .012); for (const x of [1.16, 1.86]) pylon(b, s * x, 1.0, .1, .7, D, .18);
      rocketPod(b, s * 1.16, .62, .0, .24, 1.45, 'd'); b.box(.42, .06, .9, s * 1.86, .78, .1, 'd', { bevel: 0 }); for (const i of [-1, 1]) for (const j of [0, 1]) b.lathe([[.001, -.85], [.07, -.85], [.08, -.8], [.08, .7], [.06, .84], [.001, .88]], s * 1.86 + i * .13, .69 - j * .18, .05, i * s > 0 ? flat(0xb9bcae, .5, .1) : flat(0x8a9080, .5, .1), { seg: 8, crease: .8 });
      /* gear and tail */
      bar(b, [s * .46, .5, 1.5], [s * .86, .16, 1.3], .06, 'd', 6); bar(b, [s * .5, .7, .9], [s * .84, .2, 1.26], .035, 'm', 5); tyre(b, s * .94, -.02, 1.28, .27, .16); foil(b, [{ x: s * .1, y: 1.36, z: -4.35, c: .7, t: .1 }, { x: s * 1.35, y: 1.36, z: -4.5, c: .55, t: .1 }], 'p'); plate(b, [[-4.5, 1.2], [-5.02, 1.2], [-5.06, 1.62], [-4.62, 1.62]], s * 1.35, s * 1.39, D, .01); vent2(b, s * .62, .2);
    });
    fin(b, [{ y: 1.1, x: 0, z: -4.7, c: 1.1, t: .12 }, { y: 1.7, x: 0, z: -5.2, c: .95, t: .12 }, { y: 2.9, x: 0, z: -5.95, c: .6, t: .11 }], 'p', { r: [0, .72] }); fin(b, [{ y: 1.1, x: 0, z: -4.7, c: 1.1, t: .12 }, { y: 1.7, x: 0, z: -5.2, c: .95, t: .12 }, { y: 2.9, x: 0, z: -5.95, c: .6, t: .11 }], D, { r: [.727, 1] }); bar(b, [0, 1.1, -5.1], [0, .62, -5.5], .04, 'd', 6); tyre(b, 0, .5, -5.55, .18, .1);
    rotor(b, 'rotor', 0, 2.78, -.1, 5.1, 5, null, { hub: .28, mast: .5, c: .3 }); tailRotor(b, .3, 2.6, -6.05, 1.05, [0, .9, PI, PI + .9], .16, 1);
    b.meta.muzzle = [1.16, .62, .8]; b.meta.muzzle2 = [-1.16, .62, .8]; b.meta.muzzleB = [0, .16, 4.85]; b.meta.mh = 3.0;
  },
});

/* flying wing set: n panels round the body from r0 to r1, turned by a0 */
const cross4 = (b, z, r0, r1, c0, c1, sw, col, tip, a0 = PI / 4, y = 0) => { for (let i = 0; i < 4; i++) { const a = a0 + i * HP, u = Math.cos(a), v = Math.sin(a), k = .78, L = (t0, t1, cl) => chunk(b, [t0, t1].flatMap(t => { const r = r0 + (r1 - r0) * t, c = c0 + (c1 - c0) * t, zl = z - sw * t; return [[zl, 0], [zl - c * .35, .022], [zl - c * .35, -.022], [zl - c, 0]].map(([zz, n]) => [u * r - v * n, y + v * r + u * n, zz]); }), cl, .004); L(0, tip ? k : 1, col); if (tip) L(k, 1, tip); } };
Object.assign(DRONE, {
  /* Orlan-10: tube body, tapered high wing with turned-up tips, open single-cylinder engine in the nose, camera bay underneath */
  orlan2(b) {
    const G = flat(0xa9b1ac, .6, .1), D = flat(0x5d6764, .6, .15); b.loft(spl([[1.15, .2, .2, .46], [.9, .34, .12, .54], [.3, .36, .1, .56], [-.4, .3, .18, .54], [-.9, .13, .3, .46], [-1.9, .09, .34, .43]]).map(q => fus(...q, 3, 0, 16)), 0, 0, 0, G, { crease: 1 });
    b.box(.26, .16, .16, 0, .34, 1.2, IRON); b.cyl(.07, .2, 0, .52, 1.2, IRON, { seg: 8 }); for (let i = 0; i < 4; i++) b.cyl(.1, .015, 0, .46 + i * .045, 1.2, 'm', { seg: 10 }); b.tube([[.08, .5, 1.2], [.2, .4, 1.12], [.22, .2, .7]], .035, IRON, { seg: 6 });
    b.box(.2, .1, .56, 0, .6, .1, D); b.sym(s => { const W = x => { const u = Math.max(0, x - 1.6) / .5; return { x: s * x, y: .66 + x * .03 + u * u * .22, z: .4 - x * .1 - u * .1, c: .56 - x * .13, t: .12 }; }; foil(b, [W(0), W(1.15)], G, { r: [0, .74] }); foil(b, [W(.2), W(1.15)], D, { r: [.76, 1] }); foil(b, [W(1.15), W(1.6)], 't'); foil(b, [1.6, 1.8, 1.95, 2.1].map(W), G); bar(b, [s * .16, .2, .2], [s * .8, .66, .12], .016, 'm', 4); foil(b, [{ x: 0, y: .42, z: -1.5, c: .4, t: .1 }, { x: s * .7, y: .46, z: -1.6, c: .26, t: .1 }], G); });
    fin(b, [{ y: .4, x: 0, z: -1.42, c: .5, t: .1 }, { y: 1.0, x: 0, z: -1.74, c: .28, t: .1 }], 't'); b.sph(.13, 0, .06, .5, 'd', { seg: 12 }); b.box(.1, .07, .03, 0, .05, .62, 'g', { bevel: 0 }); b.box(.2, .12, .4, 0, .08, -.05, D); b.cyl(.01, .4, .08, .76, -.5, 'm', { seg: 4 }); prop(b, 0, .36, 1.34, .52, 2, .1, 'k'); b.lathe([[.06, 0], [.05, .06], [.001, .12]], 0, .36, 1.34, 'd', { seg: 8 }); b.meta.mh = 1.1;
  },
  /* Lancet: thin tube with two sets of X wings, the front one larger, glass seeker nose, pusher propeller */
  lancet2(b) {
    const G = flat(0x8d9793, .55, .15), D = flat(0x4d5653, .55, .2); b.lathe([[.001, -1.12], [.09, -1.12], [.12, -1.0], [.13, -.5], [.15, .1], [.15, .8], [.13, 1.0], [.001, 1.0]], 0, .3, 0, G, { seg: 16, crease: .7 }); b.lathe([[.131, .98], [.125, 1.08], [.08, 1.18], [.001, 1.22]], 0, .3, 0, 'g', { seg: 14, crease: 1 }); for (const [q, c] of [[.86, D], [.2, 't'], [-.6, D]]) b.lathe([[.14, q], [.158, q], [.158, q + (c === 't' ? .3 : .08)], [.14, q + (c === 't' ? .3 : .08)]], 0, .3, 0, c, { seg: 16, crease: .4 });
    cross4(b, .62, .12, .98, .4, .26, .1, D, 't', PI / 4, .3); cross4(b, -.52, .1, .72, .36, .26, .08, D, null, PI / 4, .3); b.box(.1, .06, .7, 0, .47, -.1, D); b.cyl(.06, .1, 0, .3, -1.16, 'k', { rx: HP, seg: 8 }); prop(b, 0, .3, -1.24, .36, 2, .08, 'k'); b.meta.mh = .9;
  },
  /* North Korean cruciform drone: fat cream body with a black dome, upright cross of broad square wings, small tail cross */
  kamik(b) {
    const G = flat(0xd2ccb4, .6, .05), D = flat(0x6a6442, .6, .1); b.lathe([[.001, -1.2], [.1, -1.2], [.17, -.95], [.2, -.4], [.2, .75], [.18, .92], [.001, .92]], 0, .3, 0, G, { seg: 18, crease: .7 }); b.lathe([[.181, .91], [.17, 1.06], [.1, 1.2], [.001, 1.25]], 0, .3, 0, 'k', { seg: 16, crease: 1 }); for (const [q, w, c] of [[.6, .12, D], [-.5, .3, 't']]) b.lathe([[.19, q], [.21, q], [.21, q + w], [.19, q + w]], 0, .3, 0, c, { seg: 18, crease: .4 });
    cross4(b, .42, .16, 1.12, .52, .5, .0, G, 't', 0, .3); cross4(b, -.72, .13, .56, .34, .28, .06, D, null, PI / 4, .3); for (const s of [-1, 1]) for (const k of [.45, .75]) b.box(.02, .012, .5, s * k, .325, .17, D, { bevel: 0 }); b.cyl(.07, .1, 0, .3, -1.24, 'k', { rx: HP, seg: 8 }); prop(b, 0, .3, -1.32, .42, 2, .09, 'k'); b.meta.mh = 1.0;
  },
  /* Geran-2: black delta with a fat centre body, tip plates above and below, four-cylinder engine and wooden propeller out in the open */
  geran2(b) {
    const K = flat(0x33383a, .6, .2), K2 = flat(0x4a5153, .6, .2), GR = flat(0x767f80, .6, .1); b.lathe([[.001, -1.5], [.14, -1.5], [.24, -1.2], [.29, -.4], [.3, .7], [.27, 1.3], [.18, 1.8]], 0, .22, 0, K, { seg: 18, crease: .8 }); b.lathe([[.181, 1.79], [.1, 2.1], [.001, 2.24]], 0, .22, 0, GR, { seg: 18, crease: 1 }); b.lathe([[.28, 1.08], [.297, 1.08], [.292, 1.2], [.27, 1.2]], 0, .22, 0, K2, { seg: 18, crease: .4 });
    b.sym(s => { const P = (x, z, c, t) => ({ x: s * x, y: .16, z, c, t }), R = P(.1, 1.5, 2.8, .1), M = P(.62, .42, 1.76, .1), T = P(1.6, -.72, .66, .1); foil(b, [R, M], K, { r: [0, .82] }); foil(b, [M, mix(M, T, .62)], K, { r: [0, .78] }); foil(b, [mix(M, T, .62), T], 't', { r: [0, .78] }); foil(b, [mix(M, T, .04), mix(M, T, .5)], K2, { r: [.79, 1] }); foil(b, [mix(M, T, .52), T], K2, { r: [.79, 1] }); fin(b, [{ y: -.28, x: s * 1.6, z: -.95, c: .4, t: .1 }, { y: .16, x: s * 1.6, z: -.66, c: .78, t: .1 }, { y: .74, x: s * 1.6, z: -1.0, c: .4, t: .1 }], 't'); for (const z of [-1.28, -1.5]) { b.cyl(.075, .26, s * .22, .24, z, IRON, { rz: HP, seg: 8 }); for (let i = 0; i < 3; i++) b.cyl(.1, .014, s * (.2 + i * .05), .24, z, 'm', { rz: HP, seg: 10 }); } });
    b.box(.2, .04, .5, 0, .52, .2, K2, { bevel: 0 }); b.box(.1, .05, .1, 0, .54, -.6, 'k'); b.cyl(.09, .3, 0, .22, -1.62, IRON, { rx: HP, seg: 10 }); prop(b, 0, .22, -1.8, .56, 2, .13, [0x8a6238, 0, 0, 0, 0, .6]); b.cyl(.07, .1, 0, .22, -1.84, 'd', { rx: HP, seg: 8 }); b.meta.mh = .9;
  },
  /* Saetbyol-9: swollen satellite hump, long narrow wing, upright V tail with a keel fin, camouflaged on top */
  saetbyol(b) {
    const U = flat(0xa4ab98, .55, .15); b.loft(spl([[3.0, .16, .5, .72], [2.8, .46, .34, 1.0], [2.3, .66, .22, 1.2], [1.6, .66, .2, 1.18], [.8, .6, .2, .96], [-.6, .56, .22, .9], [-1.8, .46, .3, .86], [-2.7, .3, .4, .78], [-3.0, .16, .5, .7]]).map(q => fus(...q, 2.3, 0, 20)), 0, 0, 0, 'p', { crease: 1.1 }); b.loft(spl([[2.4, .3, .18, .3], [1.6, .5, .1, .3], [-.6, .46, .12, .3], [-1.8, .3, .24, .36]]).map(q => fus(...q, 2.6, 0, 14)), 0, 0, 0, U, { crease: 1 });
    b.sph(.2, 0, .14, 2.3, 'd', { seg: 14 }); b.box(.18, .12, .03, 0, .12, 2.49, LENS, { bevel: 0 }); b.box(.26, .16, .4, 0, .98, -1.5, 'k'); blk(b, [[.16, .86, -1.2], [.2, .84, -2.1], [.12, 1.12, -1.3], [.12, 1.02, -2.1]], 'p', .03);
    b.sym(s => {
      const W = x => ({ x: s * x, y: .5 + x * .03, z: .72 - x * .06, c: 1.0 - x * .125, t: .14 }); foil(b, [W(.1), W(3.4)], 'p', { r: [0, .74] }); foil(b, [W(.3), W(2.0)], PD, { r: [.75, 1] }); foil(b, [W(2.03), W(3.4)], PD, { r: [.75, 1] }); foil(b, [W(3.4), W(4.45)], 't'); fin(b, [{ y: .55 + 4.45 * .03, x: s * 4.46, z: .4, c: .42, t: .1 }, { y: 1.0, x: s * 4.52, z: .2, c: .26, t: .1 }], 't');
      const VA = { x: s * .14, y: .66, z: -1.95, c: .95, t: .11 }, VB = { x: s * 1.35, y: 1.62, z: -2.35, c: .55, t: .11 }, VK = mix(VA, VB, .5); foil(b, [VA, VK], 'p'); foil(b, [VK, VB], 't');
      for (const x of [1.1, 1.75]) { pylon(b, s * x, .48, .3, .5, U, .16); b.box(.34, .05, .5, s * x, .3, .3, 'd', { bevel: 0 }); for (const k of x < 1.5 ? [-.1, .1] : [0]) missile(b, s * x + k, .2, -.35, 1.3, .06, WH, [[.04, 2.8, .14], [.55, 2.6, .1]]); }
      bar(b, [s * .2, .26, -.3], [s * .62, -.42, -.42], .03, 'm', 5); tyre(b, s * .66, -.46, -.42, .17, .1);
    });
    fin(b, [{ y: -.14, x: 0, z: -2.5, c: .4, t: .1 }, { y: .44, x: 0, z: -2.0, c: .8, t: .1 }], 'p'); bar(b, [0, .26, 1.7], [0, -.42, 1.8], .03, 'm', 5); tyre(b, 0, -.46, 1.8, .15, .09); whip(b, 0, .94, .2, .4);
    b.cyl(.13, .2, 0, .6, -3.02, 'd', { rx: HP, seg: 12 }); prop(b, 0, .6, -3.14, .74, 3, .15, 'k'); b.meta.muzzle = [1.75, .2, .9]; b.meta.muzzle2 = [-1.75, .2, .9]; b.meta.mh = 1.7;
  },
});
Object.assign(DRONE, {
  /* swarm munition of the Jiu Tian: flat hexagonal pod with a dark dome, four rotors each in its own ring */
  swarm4(b) {
    const G = flat(0x9aa19a, .55, .15), D = flat(0x33383a, .5, .3); blk(b, [[.1, -.03, .46], [.24, -.03, .2], [.24, -.03, -.22], [.12, -.03, -.42], [.08, .12, .34], [.17, .14, .14], [.17, .14, -.18], [.09, .12, -.34]], G, .02); blk(b, [[.13, .142, .1], [.13, .142, -.2], [.1, .175, .06], [.1, .175, -.16]], 't', .01); b.sph(.1, 0, .0, .42, 'k', { seg: 14 }); b.cyl(.045, .02, 0, .0, .52, 'g', { rx: HP, seg: 10 });
    b.lathe([[.001, -.32], [.06, -.3], [.09, -.1], [.09, .2], [.05, .34], [.001, .38]], 0, -.12, 0, flat(0x55604a, .6, .2), { seg: 12, crease: .9 }); b.box(.03, .05, .1, 0, .2, -.26, 'd', { bevel: 0 });
    [[1, 1], [-1, 1], [1, -1], [-1, -1]].forEach(([s, f], i) => {
      const x = s * .52, z = f * .48; b.part('body'); bar(b, [s * .16, .05, f * .14], [x, .05, z], .035, D, 8); b.lathe([[.33, -.04], [.345, .06], [.37, .06], [.375, -.04]], x, .06, z, i < 2 ? 't' : G, { axis: 'y', seg: 26, crease: .6 }); b.cyl(.05, .1, x, .07, z, D, { seg: 10 }); for (const a of [.3, 1.87]) b.box(.68, .014, .02, x, .03, z, D, { ry: a, bevel: 0 });
      b.part('rot' + i, [x, .13, z]); b.cyl(.03, .03, x, .13, z, 'm', { seg: 8 }); for (const k of [0, 1, 2]) { const a = k * TAU / 3; b.box(.27, .008, .05, x + Math.cos(a) * .155, .135, z - Math.sin(a) * .155, 'k', { ry: a, rx: .16, bevel: 0 }); }
    }); b.part('body'); b.meta.mh = .5;
  },
});
