/* Signature machines of the US, UK and Ashfall generals: one of each, nobody else gets them. Drawn in metres, forward is +z. */
import { HP, PI } from '../util.js';
import { RUB } from './common.js';
import { HELI, foil, missile, spl, mix } from './air.js';
import { TANK } from './armor.js';
import { TAU, lat, P2, P3, LAMP, GUNM, HOLE, CHROME, SENS, OPT, cv, cvm, cv2, bar, rail, ball, whip, hatch, cupola, smokes, mg, crate, roll, groove, bolts, sight, grow, M_TANK } from './west_kit.js';
import { A, RED, GRN, hull, skin, skin2, seam, patch, rib, blades, tailBlades, pylon, wheel } from './west_air.js';
import { abramsHull } from './west_us.js';

/* square beam between two points, w across and h deep */
const beam = (b, p, q, w, h, col, o = {}) => {
  const d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]], L = Math.hypot(...d), t = d.map(v => v / L), u = o.side || (Math.abs(t[1]) > .95 ? [1, 0, 0] : [t[2], 0, -t[0]]), ul = Math.hypot(...u), x = u.map(v => v / ul), y = [t[1] * x[2] - t[2] * x[1], t[2] * x[0] - t[0] * x[2], t[0] * x[1] - t[1] * x[0]];
  cv(b, [p, q].flatMap(e => [-1, 1].flatMap(i => [-1, 1].map(j => e.map((v, k) => v + x[k] * i * w / 2 + y[k] * j * h / 2)))), col, { bv: o.bv ?? .015 });
};

Object.assign(HELI, {
  /* MH-60M Direct Action Penetrator: black Black Hawk with armament wings, refuelling probe, radar ball and sensor turret on the nose */
  dap(b) {
    const M = A(0x2f3230, .15, .62), D = A(0x232624, .2, .6), L = A(0x3d413d, .15, .62), OLD = A(0x4d5440, .1, .6);
    const fr = spl([[4.56, .62, .24, .22, 1.0, 2.6, 2.6], [4.4, 1.06, .37, .38, 1.0, 3, 3], [4.1, 1.56, .47, .5, 1.0, 3.2, 3.2], [3.7, 1.92, .55, .57, 1.0, 3.6, 3.4], [3.36, 2.12, .66, .6, 1.0, 4, 3.8], [2.62, 2.3, 1.16, .62, 1.0, 5, 4], [2.2, 2.36, 1.2, .62, 1.0, 5, 4], [-1.5, 2.36, 1.2, .62, 1.0, 5, 4], [-2.3, 2.12, 1.14, .54, 1.02, 4, 3.6], [-3.6, 1.42, .96, .34, 1.14, 3.2, 3], [-5.4, 1.02, .66, .28, 1.36, 2.8, 2.8], [-7.4, .7, .46, .24, 1.54, 2.6, 2.6], [-8.5, .46, .4, .18, 1.62, 2.4, 2.4]], 3);
    hull(b, fr, M);
    /* windscreen: two big panes and the narrow one between, corner posts, door glass */
    const G = [0x1d2c34, 0, 0, .85, 0, .12]; skin(b, fr, 3.26, 2.74, HP - .16, HP + .16, G, { d: .014 }); skin2(b, fr, 3.28, 2.7, .74, HP - .24, G, { d: .014 });
    b.sym(s => {
      for (const [z0, z1, y0, y1, zt] of [[3.22, 2.5, 1.38, 2.0, 2.84], [2.36, 2.08, 1.36, 2.0, 2.36], [2.0, 1.72, 1.36, 2.0, 2.0], [.62, .02, 1.4, 1.92, .62], [-.12, -.72, 1.4, 1.92, -.12]]) cv(b, [[s * 1.05, y0, z0], [s * 1.196, y0, z0], [s * 1.05, y1, zt], [s * 1.19, y1, zt], [s * 1.05, y0, z1], [s * 1.196, y0, z1], [s * 1.05, y1, z1], [s * 1.19, y1, z1]].map(([x, y, z]) => [z > 2.9 ? x * .965 : x, y, z]), G, { bv: .01 });
      /* chin window, cockpit door and cabin door outlines, sliding rail */
      cv(b, [[s * .62, .86, 4.13], [s * .84, .84, 3.86], [s * .9, 1.2, 3.86], [s * .66, 1.2, 4.17], [s * .5, .86, 3.9], [s * .6, 1.2, 3.8]], G, { bv: .01 });
      for (const [z, y0, y1] of [[2.44, .6, 2.1], [1.56, .6, 2.1], [.86, .52, 2.1], [-.94, .52, 2.1]]) b.box(.012, y1 - y0, .03, s * 1.183, (y0 + y1) / 2, z, HOLE); b.box(.04, .05, 3.6, s * 1.18, 2.02, -.8, D); b.box(.012, .03, 1.8, s * 1.183, .54, -.04, HOLE); b.box(.03, .05, .16, s * 1.19, 1.24, -.78, L);
      b.box(.3, .05, 1.5, s * 1.16, .47, 2.0, D, { bevel: .015 });
      /* engine nacelle, particle separator intake, upturned exhaust box */
      b.loft(spl([[1.08, .3], [.9, .35], [.2, .37], [-.9, .37], [-1.3, .33]], 2).map(([z, r]) => ({ at: z, pts: Array.from({ length: 22 }, (_, i) => [s * .92 + Math.cos(i / 22 * TAU) * r, 2.5 + Math.sin(i / 22 * TAU) * r]) })), 0, 0, 0, M, { crease: 1 }); lat(b, [[.3, 1.06], [.33, 1.12], [.27, 1.14], [.2, 1.0]], s * .92, 2.5, 0, D, { seg: 20 }); b.cyl(.24, .03, s * .92, 2.5, 1.05, HOLE, { rx: HP, seg: 18 }); b.sph(.12, s * .92, 2.5, 1.04, D, { seg: 10, sz: 1.3 });
      cv(b, [[s * .56, 2.18, -1.15], [s * .56, 2.84, -1.15], [s * 1.28, 2.2, -1.15], [s * 1.28, 2.84, -1.15], [s * .72, 2.2, -2.05], [s * .66, 2.8, -2.3], [s * 1.34, 2.26, -1.95], [s * 1.48, 2.92, -2.16]], D, { bv: .05 }); cv(b, [[s * 1.06, 2.9, -1.55], [s * 1.34, 2.9, -1.5], [s * 1.08, 2.93, -2.12], [s * 1.44, 2.97, -2.02], [s * 1.06, 2.72, -1.6], [s * 1.34, 2.72, -1.6], [s * 1.1, 2.72, -2.05], [s * 1.36, 2.72, -2.0]], HOLE, { bv: .01 }); bar(b, [s * 1.06, 2.95, -1.82], [s * 1.42, 2.99, -1.76], .02, L, 5);
      for (const z of [.55, -.35]) b.box(.02, .42, .7, s * 1.285, 2.5, z, D, { bevel: .006 });
      /* main gear: fairing low on the flank, drag beam, shock strut up the side */
      cv(b, [[s * 1.0, .5, 2.55], [s * 1.0, .8, 2.45], [s * 1.36, .52, 2.35], [s * 1.36, .78, 2.3], [s * 1.0, .5, 1.45], [s * 1.0, .8, 1.45], [s * 1.36, .52, 1.55], [s * 1.36, .78, 1.55]], M, { bv: .05 }); bar(b, [s * 1.24, .62, 1.9], [s * 1.26, .36, 1.12], .075, D, 8); bar(b, [s * 1.26, .4, 1.14], [s * 1.2, 1.35, 1.36], .06, D, 8); bar(b, [s * 1.26, .42, 1.14], [s * 1.235, .8, 1.23], .036, CHROME, 8); wheel(b, s * 1.42, .33, 1.12, .33, .22);
      /* infrared jammer turrets under the windscreen, fixed lamps outboard, flare boxes on the tail */
      lat(b, [[.001, .2], [.1, .19], [.115, .1], [.115, -.12], [.08, -.4], [.001, -.5]], s * .6, 1.62, 3.55, M, { seg: 14 }); b.cyl(.075, .02, s * .6, 1.62, 3.75, SENS, { rx: HP, seg: 12 }); lat(b, [[.001, .1], [.075, .09], [.09, 0], [.07, -.3], [.001, -.4]], s * 1.05, 1.36, 3.42, D, { seg: 12 }); b.box(.12, .26, .34, s * .62, 1.6, -4.6, D, { bevel: .015 }); for (let i = 0; i < 6; i++) b.box(.01, .06, .07, s * .684, 1.52 + (i % 2) * .13, -4.7 + (i >> 1) * .1, HOLE);
      /* armament wing: strut off the roof edge, level outer panel, brace from the floor */
      const R = { x: s * 1.86, y: 1.74, z: 1.34, c: .7, t: .2 }, T = { x: s * 2.96, y: 1.72, z: 1.32, c: .66, t: .2 }; foil(b, [{ x: s * .95, y: 2.2, z: 1.26, c: .62, t: .24 }, R], M); foil(b, [R, T], M); lat(b, [[.001, .5], [.07, .46], [.13, .3], [.13, -.26], [.08, -.4], [.001, -.42]], s * 2.98, 1.72, 1.0, M, { seg: 14 }); bar(b, [s * 1.14, 1.24, 1.0], [s * 1.8, 1.68, 1.04], .045, D, 8); bar(b, [s * 1.14, 1.24, 1.24], [s * 1.8, 1.68, 1.2], .035, D, 8); b.sph(.035, s * 3.1, 1.72, 1.2, s > 0 ? RED : GRN, { seg: 8 });
      pylon(b, s * 2.02, 1.7, 1.0, .72, .24, D, .06); pylon(b, s * 2.68, 1.7, 1.0, .72, .24, D, .06);
      { const x = s * 2.68; b.box(.46, .09, 1.2, x, 1.42, .98, D, { bevel: .015 }); b.box(.09, .46, 1.05, x, 1.2, .98, D, { bevel: .015 }); for (const dx of [-.19, .19]) for (const y of [1.28, .95]) missile(b, x + dx, y, .18, 1.63, .089, OLD, [[.02, 1.85, .12], [.5, 1.7, .1]], 'g'); }
      /* door minigun on its swing arm at the gunner's window */
      b.box(.3, .05, .1, s * 1.32, 1.2, 1.86, L); b.cyl(.03, .16, s * 1.44, 1.27, 1.86, D, { seg: 6 }); b.box(.13, .16, .3, s * 1.44, 1.38, 1.8, D, { bevel: .02 }); b.cyl(.085, .16, s * 1.44, 1.39, 2.0, GUNM, { rx: HP, seg: 12 }); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; b.cyl(.014, .6, s * 1.44 + Math.cos(a) * .045, 1.39 + Math.sin(a) * .045, 2.32, GUNM, { rx: HP, seg: 5 }); } b.cyl(.062, .03, s * 1.44, 1.39, 2.42, D, { rx: HP, seg: 12 }); b.tube([[s * 1.44, 1.3, 1.72], [s * 1.36, 1.0, 1.7], [s * 1.2, .98, 1.72]], .045, 'k', { seg: 7, n: 8 });
    });
    /* chain gun on the left inner station, rocket pod on the right one */
    b.box(.26, .3, .92, 2.02, 1.28, 1.02, GUNM, { bevel: .05 }); b.box(.34, .34, .4, 2.02, 1.3, .62, D, { bevel: .05 }); lat(b, [[.07, 0], [.07, .42], [.042, .46], [.042, 1.1], [.065, 1.14], [.065, 1.26], [.02, 1.26]], 2.02, 1.2, 1.4, GUNM, { seg: 12 }); b.tube([[2.02, 1.4, .6], [1.84, 1.42, .7], [1.6, 1.3, .8], [1.2, 1.3, .8]], .07, 'k', { seg: 7, n: 12 });
    lat(b, [[.001, -.8], [.13, -.8], [.2, -.62], [.2, .8], [.18, .84], [.001, .84]], -2.02, 1.26, 1.0, OLD, { seg: 20, crease: .7 }); b.cyl(.185, .02, -2.02, 1.26, 1.85, L, { rx: HP, seg: 18 }); for (const [n, q] of [[11, .145], [6, .078], [1, 0]]) for (let i = 0; i < n; i++) { const a = i / n * TAU; b.cyl(.027, .03, -2.02 + Math.cos(a) * q, 1.26 + Math.sin(a) * q, 1.86, HOLE, { rx: HP, seg: 6 }); }
    /* refuelling probe down the right side */
    cv(b, [[-1.0, .74, 2.9], [-1.0, 1.1, 2.9], [-1.4, .8, 2.9], [-1.4, 1.06, 2.9], [-1.1, .8, 1.5], [-1.1, 1.02, 1.5], [-1.24, .84, 1.5], [-1.24, 1.0, 1.5]], M, { bv: .05 }); lat(b, [[.001, 0], [.12, 0], [.13, .1], [.13, 2.4], [.1, 2.46], [.07, 2.5], [.07, 4.0], [.1, 4.04], [.1, 4.22], [.055, 4.3], [.045, 4.44], [.001, 4.46]], -1.36, .94, 2.6, M, { seg: 14, crease: .6 }); for (const z of [3.4, 4.2, 4.9]) b.cyl(.145, .05, -1.36, .94, z, D, { rx: HP, seg: 14 }); b.cyl(.075, .16, -1.36, .94, 6.93, CHROME, { rx: HP, seg: 12 });
    /* nose: radar ball in its cradle, sensor turret hung below, small camera beside it */
    b.box(.5, .56, .34, 0, 1.2, 4.52, M, { bevel: .08 }); b.sph(.215, 0, 1.34, 4.68, [0x151718, 0, 0, .4, 0, .25], { seg: 20 }); b.box(.44, .2, .34, 0, .92, 4.6, D, { bevel: .04 }); b.rbox(.44, .42, .4, 0, .68, 4.62, D, { r: .1 }); b.box(.2, .22, .02, -.07, .68, 4.825, SENS, { bevel: .01 }); b.cyl(.06, .02, .13, .74, 4.825, OPT, { rx: HP, seg: 12 }); b.box(.2, .2, .2, -.46, 1.02, 4.42, L, { bevel: .03 }); b.cyl(.06, .02, -.46, 1.02, 4.53, SENS, { rx: HP, seg: 10 }); b.box(.34, .3, .04, .5, .98, 4.36, D, { bevel: .01, ry: .35 });
    b.box(.34, .06, .16, 0, 2.2, 2.62, D, { bevel: .02 }); for (const x of [-.13, 0, .13]) b.sph(.06, x, 2.27, 2.64, SENS, { seg: 10 }); b.sym(s => { bar(b, [s * .22, 1.72, 3.3], [s * .58, 1.98, 3.03], .014, 'k', 4); b.sph(.045, s * .8, .52, 3.4, LAMP, { seg: 8 }); }); b.box(.05, .5, .05, .16, 2.4, 2.3, D, { rx: .3 });
    /* rotor pylon fairing running back over the cabin and down to the boom */
    const dg = spl([[2.2, .7, .08, .5, 2.12, 3], [1.7, 1.0, .42, .5, 2.14, 3], [1.1, 1.24, .62, .5, 2.16, 3.2], [-1.0, 1.24, .66, .5, 2.16, 3.2], [-2.2, 1.0, .46, .5, 2.12, 3], [-3.4, .66, .2, .4, 2.0, 2.6], [-4.2, .4, .08, .3, 1.86, 2.4]], 2); hull(b, dg, M); seam(b, dg, .9, .2, PI - .2); seam(b, dg, -1.3, .2, PI - .2); skin(b, dg, .74, -1.16, HP - .6, HP + .6, L, { d: .012 }); for (let i = 0; i < 4; i++) b.box(.4, .02, .05, 0, 2.68 - i * .035, -1.8 - i * .12, HOLE, { rx: -.3 });
    b.cyl(.2, .5, -1.3, 2.36, .55, D, { rz: HP - .1, seg: 14 }); b.sph(.19, -1.56, 2.36, .55, D, { seg: 14 }); bar(b, [-1.56, 2.2, .55], [-1.56, 1.98, .55], .02, CHROME, 5);
    /* boom: join, team panel, aerials */
    seam(b, fr, -2.4, 0, TAU - .01); seam(b, fr, -6.9, 0, TAU - .01); skin(b, fr, -4.95, -6.6, -.5, PI + .5, 't', { d: .014 }); for (const z of [-3.0, -4.2]) b.box(.04, .22, .2, 0, .8, z, D); b.box(.05, .02, 2.6, .5, .74, -4.4, D); whip(b, 0, 2.02, -5.0, .7, -.3); b.box(.04, .18, .24, 0, 2.2, -4.5, D);
    /* swept fin with the cambered trailing edge, all-moving stabilator, tail wheel on its long leg */
    cvm(b, [[.16, 1.5, -7.6], [.16, 1.5, -8.9], [.17, 2.06, -7.9], [.13, 2.0, -9.3], [.1, 3.62, -9.5], [.07, 3.74, -10.42], [.08, 3.8, -9.7], [.06, 3.8, -10.4]], M, { bv: .04 }); b.box(.3, .26, .34, -.12, 3.55, -9.93, D, { bevel: .06 }); b.box(.05, .05, .05, 0, 3.84, -10.3, RED); for (const y of [2.3, 2.9]) b.box(.2, .02, .5, 0, y, -8.75 - (y - 2.3) * .75, HOLE);
    for (const k of [-1, 1]) { const R = { x: 0, y: 1.56, z: -8.6, c: 1.06, t: .14 }, T = { x: k * 2.19, y: 1.56, z: -8.66, c: .96, t: .12 }; foil(b, [R, T], M); patch(foil, b, R, T, .5, .985, [.12, .9], 't', .012); rib(foil, b, R, T, .28); }
    bar(b, [0, 1.42, -7.35], [0, .5, -7.68], .06, D, 8); bar(b, [0, .7, -7.61], [0, .3, -7.72], .04, CHROME, 8); b.sym(s => b.box(.03, .3, .07, s * .1, .32, -7.72, D)); wheel(b, 0, .19, -7.72, .19, .13);
    blades(b, 'rotor', 0, 3.36, 0, 8.18, 4, .56, [[.55, 1, 0], [.93, 1, 0], [.935, 1, 0], [1, .66, -.5, .08, -.12]], { hub: .4, mast: .7, tip: L, cap: 2, droop: .02 });
    tailBlades(b, -.42, 3.56, -9.93, 1.675, 4, .25, -1);
    b.meta.muzzle = [2.68, 1.1, 1.8]; b.meta.muzzle2 = [-2.68, 1.1, 1.8]; b.meta.muzzleB = [2.02, 1.2, 2.7]; b.meta.mh = 4.1; grow(b, .7, -1.25);
  },
});

Object.assign(TANK, {
  /* M1150 Assault Breacher Vehicle: Abrams hull, low tiled superstructure, two line-charge rails raised at the back, full-width plow */
  abv(b) {
    const STL = [0x4a4743, 0, 0, .55, 0, .55], NET = 0x6f6a4c; abramsHull(b);
    /* plow: frame on the nose, two boards sweeping back from the middle, teeth below */
    b.cyl(.13, 2.3, 0, 1.12, 4.3, 'p', { rz: HP, seg: 12 }); b.sym(s => { beam(b, [s * .62, .8, 3.7], [s * .62, 1.0, 5.0], .16, .26, 'p'); beam(b, [s * 1.05, 1.1, 4.2], [s * 1.5, .9, 4.5], .14, .2, P2); bar(b, [s * .35, 1.2, 4.25], [s * .3, .85, 5.2], .06, CHROME, 8); });
    b.sym(s => {
      const P = [s * .12, 5.52], Q = [s * 2.22, 3.9], n = 13, L = Math.hypot(Q[0] - P[0], Q[1] - P[1]), ux = (Q[0] - P[0]) / L, uz = (Q[1] - P[1]) / L, fx = -s * uz * s, fz = s * ux * 1, f = (t, y, k) => [P[0] + ux * t * L + s * -uz * k, y, P[1] + uz * t * L + s * ux * k];
      cv(b, [0, 1].flatMap(t => [f(t, .5, 0), f(t, .5, -.09), f(t, .82, -.1), f(t, .82, -.19), f(t, 1.22, .06), f(t, 1.22, -.03)]), STL, { bv: .015 }); cv(b, [.02, .98].flatMap(t => [f(t, 1.2, .06), f(t, 1.2, -.08), f(t, 1.27, .06), f(t, 1.27, -.08)]), 'p', { bv: .012 }); for (const t of [.12, .4, .68, .94]) cv(b, [f(t - .02, .5, -.09), f(t + .02, .5, -.09), f(t - .02, 1.2, -.03), f(t + .02, 1.2, -.03), f(t - .02, .6, -.34), f(t + .02, .6, -.34)], 'p', { bv: .008 });
      cv(b, [0, 1].flatMap(t => [f(t, .4, -.16), f(t, .56, -.16), f(t, .4, .06), f(t, .56, .06)]), STL, { bv: .015 });
      for (let i = 0; i < n; i++) { const t = (i + .5) / n; cv(b, [f(t - .014, .5, .02), f(t + .014, .5, .02), f(t - .014, .36, 0), f(t + .014, .36, 0), f(t - .009, .14, .62), f(t + .009, .14, .62), f(t - .01, .24, .4), f(t + .01, .24, .4)], STL, { bv: .008 }); }
      /* arched skid leg outside the board */
      const K = [[s * .95, 1.05, 4.7], [s * 1.2, 1.98, 4.9], [s * 1.8, 1.98, 5.36], [s * 2.12, .3, 6.06]]; for (let i = 1; i < 4; i++) beam(b, K[i - 1], K[i], .2, .28, 'p', i === 2 ? {} : { side: [s * uz, 0, -s * ux] }); for (const q of [K[1], K[2]]) b.box(.26, .3, .3, ...q, 'p', { ry: Math.atan2(K[2][0] - K[1][0], K[2][2] - K[1][2]), bevel: .06 });
      cv(b, [[-.16, .1, -.62], [.16, .1, -.62], [-.16, .1, .5], [.16, .1, .5], [-.16, .22, -.62], [.16, .22, -.62], [-.13, .3, .78], [.13, .3, .78], [-.13, .36, .72], [.13, .36, .72]].map(([x, y, z]) => [s * 2.12 + x, y, 6.06 + z]), 'p', { bv: .02 });
    });
    beam(b, [0, 1.0, 5.0], [0, 1.02, 5.9], .22, .26, 'p'); beam(b, [0, 1.02, 5.86], [0, .26, 6.56], .22, .24, 'p'); cv(b, [[-.16, .1, 6.0], [.16, .1, 6.0], [-.16, .1, 6.9], [.16, .1, 6.9], [-.16, .24, 6.0], [.16, .24, 6.0], [-.13, .3, 7.14], [.13, .3, 7.14], [-.13, .36, 7.08], [.13, .36, 7.08]], 'p', { bv: .02 });
    b.sym(s => { b.cyl(.05, .34, s * 1.16, 1.4, 3.3, 'd', { seg: 8 }); b.cyl(.1, .14, s * 1.16, 1.62, 3.32, 'p', { rx: HP, seg: 12 }); b.cyl(.075, .02, s * 1.16, 1.62, 3.4, LAMP, { rx: HP, seg: 10 }); });
    b.part('turret', [0, 1.46, 0]);
    lat(b, [[1.08, 0], [1.12, .1], [.9, .1], [.9, 0]], 0, 1.45, 0, 'd', { axis: 'y', seg: 28 });
    /* tiled front body like a low turret, tall square box behind it */
    cvm(b, [[1.1, 1.54, 1.86], [1.46, 1.54, 1.2], [1.62, 1.54, -.5], [.95, 2.2, 1.3], [1.24, 2.2, .82], [1.36, 2.24, -.5]], 'p', { bv: .04 }); cvm(b, [[1.38, 1.54, -.2], [1.38, 1.54, -2.96], [1.38, 2.62, -.62], [1.38, 2.78, -1.1], [1.38, 2.78, -2.96]], 'p', { bv: .04 }); cvm(b, [[.98, 1.56, 0], [.98, 2.4, .5], [.98, 2.5, -.5], [.98, 1.56, -1]], P2, { bv: .03 });
    /* reactive tiles: three blocks over the front, two by three down each cheek */
    { const tile = (A, B, C, D, nu, nv) => { const at = (u, v, h) => [0, 1, 2].map(i => (A[i] * (1 - u) + B[i] * u) * (1 - v) + (D[i] * (1 - u) + C[i] * u) * v), a = at(0, 0), e = at(1, 0), g = at(0, 1), U = e.map((v, i) => v - a[i]), V = g.map((v, i) => v - a[i]); let N = [U[1] * V[2] - U[2] * V[1], U[2] * V[0] - U[0] * V[2], U[0] * V[1] - U[1] * V[0]]; const l = Math.hypot(...N) * (N[1] < 0 ? -1 : 1); N = N.map(v => v / l); for (let i = 0; i < nu; i++) for (let j = 0; j < nv; j++) { const q = [[i + .04, j + .05], [i + .96, j + .05], [i + .96, j + .95], [i + .04, j + .95]].map(([u, v]) => at(u / nu, v / nv)); cv(b, q.flatMap(p => [p.map((v, k) => v + N[k] * .0), p.map((v, k) => v + N[k] * .13)]), (i + j) % 2 ? P2 : 'p', { bv: .014 }); } };
      tile([-1.02, 1.56, 1.86], [1.02, 1.56, 1.86], [.92, 2.16, 1.32], [-.92, 2.16, 1.32], 6, 2); for (const s of [1, -1]) { tile([s * 1.14, 1.56, 1.8], [s * 1.46, 1.56, 1.22], [s * 1.24, 2.16, .88], [s * .98, 2.16, 1.3], 2, 2); tile([s * 1.48, 1.58, 1.1], [s * 1.6, 1.58, -.34], [s * 1.36, 2.18, -.34], [s * 1.26, 2.18, .76], 4, 2); } }
    b.box(1.5, .035, .5, 0, 2.2, .98, 't', { bevel: .01 });
    /* commander's gun mount, driver's mate hatch open, white marker lamp */
    cupola(b, .48, 2.24, .3, .36, .2, 8); mg(b, .48, 2.68, .5, { len: 1.35, r: .03 }); b.box(.34, .3, .03, .48, 2.68, .78, 'p', { bevel: .01 }); sight(b, .24, .3, .3, .02, 2.42, .42); hatch(b, -.5, 2.24, .22, .34); b.cyl(.34, .06, -.5, 2.52, -.24, 'p', { rx: -1.25, seg: 18 }); b.cyl(.27, .02, -.5, 2.53, -.2, 'k', { rx: -1.25, seg: 18 });
    b.sym(s => {
      smokes(b, s * 1.24, 2.5, -.36, s, 3, { rows: 2, ry: .75 }); smokes(b, s * 1.66, 1.86, -1.5, s, 3, { rows: 2, ry: 1.0 });
      /* hose drum on the flank and the stowage bins round the back */
      cv(b, [[1.36, 1.6, -1.0], [1.66, 1.6, -1.1], [1.36, 2.2, -.9], [1.62, 2.2, -1.0], [1.36, 1.6, -3.0], [1.7, 1.6, -3.0], [1.36, 2.0, -3.0], [1.7, 2.0, -3.0]].map(([x, y, z]) => [s * x, y, z]), P2, { bv: .03 }); lat(b, [[.3, -.5], [.39, -.5], [.39, .42], [.35, .5], [.27, .48], [.25, .3], [.25, -.46]], s * 1.62, 2.36, -2.2, 'p', { seg: 20, crease: .6 }); b.torus(.33, .06, s * 1.62, 2.36, -1.7, RUB, { seg: 20 }); b.cyl(.26, .02, s * 1.62, 2.36, -2.0, HOLE, { rx: HP, seg: 18 }); for (const z of [-2.5, -2.0]) b.cyl(.405, .06, s * 1.62, 2.36, z, 'd', { rx: HP, seg: 20 });
      /* lane-marking dart boxes on their outriggers */
      b.box(.5, .1, .3, s * 1.86, 1.86, -3.2, 'p', { bevel: .02 }); b.box(.28, .74, .34, s * 2.06, 2.72, -3.2, 'p', { bevel: .025 }); b.box(.2, .42, .24, s * 2.06, 2.16, -3.2, P3, { bevel: .015 }); for (let i = 0; i < 4; i++) b.cyl(.022, .5, s * (2.0 + (i % 2) * .12), 2.12, -3.26 + (i >> 1) * .12, 'g', { seg: 6 }); b.box(.02, .3, .22, s * 2.21, 2.72, -3.2, 'd');
      /* open launcher bay: line charge folded in its box */
      const X = s * .69; b.box(1.1, .02, 1.66, X, 2.79, -1.98, HOLE); for (const [w, d, x, z] of [[.07, 1.74, X - .57, -1.98], [.07, 1.74, X + .57, -1.98], [1.2, .07, X, -1.12], [1.2, .07, X, -2.84]]) b.box(w, .16, d, x, 2.83, z, 'p', { bevel: .012 }); for (let i = 0; i < 6; i++) b.tube([-.44, -.2, .1, .44].map((u, k) => [X + u, 2.83, -1.3 - i * .24 - (k % 2) * .05]), .075, 0xb9b594, { seg: 7, n: 6, rough: 1 });
      /* raised rail: folded plate hinged at the back, rocket lying on top, struts under it */
      const h = [2.86, -2.78], c = Math.cos(.87), n = Math.sin(.87), at = (x, l, u) => [X + x, h[0] + l * n + u * c, h[1] + l * c - u * n];
      cv(b, [0, 2.2].flatMap(l => [at(-.4, l, 0), at(.4, l, 0), at(-.4, l, .05), at(.4, l, .05)]), 'p', { bv: .012 }); for (const k of [-1, 1]) cv(b, [0, 2.2].flatMap(l => [at(k * .38, l, 0), at(k * .38, l, .05), at(k * .62, l, -.24), at(k * .62, l, -.19)]), P2, { bv: .012 });
      cv(b, [.5, 2.12].flatMap(l => [at(-.36, l, .05), at(.36, l, .05), at(-.36, l, .066), at(.36, l, .066)]), 't', { bv: .004 }); for (const k of [-.13, .13]) beam(b, at(k, .1, .1), at(k, 2.15, .1), .05, .09, 'd'); { const p = at(0, .25, .24), q = at(0, 1.75, .24), t = at(0, 1.98, .24); bar(b, p, q, .085, 0xd8d6c8, 12); bar(b, q, t, .05, 'g', 10); for (const l of [.5, 1.4]) { const r = at(0, l, .2); b.box(.3, .07, .09, ...r, 'd', { rx: -.87 }); } }
      for (const k of [-.3, .3]) for (const l of [.35, .9, 1.5]) b.box(.06, .07, .4, ...at(k, l, -.04), P3, { rx: -.87 }); bar(b, at(-.3, .9, -.05), [X - .3, 2.84, -1.5], .035, CHROME, 7); bar(b, at(.3, .9, -.05), [X + .3, 2.84, -1.5], .035, CHROME, 7); bar(b, at(0, 1.5, -.05), [X, 2.84, -1.3], .045, 'd', 7); for (const k of [-.4, 0, .4]) b.cyl(.045, .16, ...at(k, 0, 0), 'd', { rz: HP, seg: 8 });
    });
    /* rear stowage doors and rolled kit */
    for (const [x, w] of [[-.86, .82], [0, .84], [.86, .82]]) { b.box(w, .86, .16, x, 2.22, -3.04, 'p', { bevel: .025 }); b.box(.05, .5, .03, x + w * .36, 2.22, -3.13, 'd'); } groove(b, [[-1.3, 1.72, -3.13], [1.3, 1.72, -3.13]]); whip(b, 0, 2.8, -1.0, 1.4); whip(b, 1.2, 2.78, -2.9, 1.8); roll(b, -.7, 2.36, -.5, .7, .15, NET); crate(b, .4, .24, .3, .62, 2.36, -.42, 0x5d5c40);
    b.meta.muzzle = [.69, 4.4, -1.2]; b.meta.muzzle2 = [-.69, 4.4, -1.2]; b.meta.recoil = 0; b.meta.mh = 5.0; grow(b, M_TANK);
  },
});
