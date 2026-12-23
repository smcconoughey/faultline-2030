/* Aircraft of China, Russia and North Korea. Registers into the tables of air.js under its own type names. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { HELI, JET, DRONE, PLANE, foil, fin, fus, slab, tyre, missile, rocketPod, rotor, tailRotor, prop, spl, lens, mix, BLD, glow } from './air.js';
import { bar } from './wheeled.js';
import { TAU, PD, PDD, IRON, LAMP, blk, chunk, plate, bx, pane, mouth, auto, whip, flat, grow } from './east_kit.js';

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
