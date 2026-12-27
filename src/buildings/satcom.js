/* Satellite ground stations in metres: the 14 m dish and radome at Oakhanger, and the US Army's 12.2 m AN/GSC-52B with a geodesic radome.
   A dish looks along +z from its elevation axis and is a part of its own ('dish'). */
import * as THREE from 'three';
import { HP, PI, TAU } from '../util.js';
import { surf } from '../kit.js';
import { flat, S2, bx, plate, rod } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';

const WH = flat(0xeff0ec, .42, .05), WH2 = flat(0xdadcd8, .5, .05), SEAM = flat(0xb9bdbc, .6, .05), STEEL = flat(0x8f9aa2, .5, .35), GRAT = flat(0x5f686e, .6, .4), DARK = flat(0x1a1d1f, .8, .05), REDL = flat(0xb0352a, .6, .1), CONC = 0xa9a596, TIMB = 0x8a7a60, GLASS = 0x2b3a44, FRM = 0xeceae2;
const BRICK = 0x8a4a35, CLAD = 0xd8c8a0, TAN = 0xb8a27e, TAND = 0x8f7d5f, BASE = 0x7d5a4c, GRN = flat(0x37452f, .7, .1);
surf(BRICK, 'brick'); surf([CLAD, TAN], 'corrugated'); surf([CONC, BASE], 'concrete');

const at = (a, r, z) => [Math.cos(a) * r, Math.sin(a) * r, z];
/* thin paraboloid shell, rim plane at z = zr */
const bowl = (b, R, zr, d, col, seg = 48) => { const f = r => zr - d + d * (r / R) ** 2, p = []; for (let i = 0; i <= 9; i++) p.push([Math.max(.001, R * i / 9), f(R * i / 9) - .1]); for (let i = 9; i >= 0; i--) p.push([Math.max(.001, R * i / 9), f(R * i / 9)]); b.lathe(p, 0, 0, 0, col, { seg, crease: .9 }); return f; };
const seams = (b, f, R, n, r0) => { for (let k = 0; k < n; k++) for (let i = 0; i < 4; i++) { const r = r0 + (R - r0) * i / 4, q = r0 + (R - r0) * (i + 1) / 4, a = k * TAU / n; rod(b, at(a, r, f(r) + .015), at(a, q, f(q) + .015), .02, .045, SEAM); } };
const rail = (b, pts, y, h = 1.1) => { for (let i = 0; i < pts.length; i++) { const p = pts[i]; bar(b, [p[0], y, p[1]], [p[0], y + h, p[1]], .035, STEEL, 4); if (i) for (const k of [.5, 1]) bar(b, [pts[i - 1][0], y + h * k, pts[i - 1][1]], [p[0], y + h * k, p[1]], .03, STEEL, 4); } };
/* steep open stair from p (foot) to q (head) */
const stair = (b, p, q, w, n) => { const L = Math.hypot(q[0] - p[0], q[2] - p[2]), u = [(q[2] - p[2]) / L * w / 2, -(q[0] - p[0]) / L * w / 2]; for (const s of [-1, 1]) { const o = v => [v[0] + s * u[0], v[1], v[2] + s * u[1]], up = v => [v[0], v[1] + .95, v[2]]; rod(b, o(p), o(q), .2, .06, STEEL); bar(b, up(o(p)), up(o(q)), .03, STEEL, 4); for (const k of [0, .33, .67, 1]) { const m = o(p.map((v, i) => v + (q[i] - v) * k)); bar(b, m, up(m), .03, STEEL, 4); } } for (let i = 1; i < n; i++) { const m = p.map((v, j) => v + (q[j] - v) * i / n); rod(b, [m[0] - u[0], m[1], m[2] - u[1]], [m[0] + u[0], m[1], m[2] + u[1]], .04, .24, GRAT); } };

/* Oakhanger: white tapered pedestal, equipment cabin and platform behind it, lattice-backed dish with its cone feed */
export const SKY = { Y: 8, Z: -.8, E: .47 };
export function skyDish(b) {
  const { Y, Z, E } = SKY, R = 7, zr = 5.6; b.cyl(2.3, .16, 0, .08, 0, CONC, { seg: 24 });
  b.lathe([[1.62, 0], [1.62, 2.86], [1.54, 2.98], [.9, 5.2], [1.04, 5.24], [1.04, 5.46], [.001, 5.46]], 0, 0, 0, WH, { axis: 'y', seg: 32, crease: .5 }); for (const y of [.18, 1.85, 2.88]) b.torus(1.625, .03, 0, y, 0, SEAM, { rx: HP, seg: 28 }); for (let k = 0; k < 16; k++) { const a = k * TAU / 16; b.cyl(.05, .12, Math.cos(a) * 1.75, .2, Math.sin(a) * 1.75, STEEL, { seg: 5 }); } b.at(0, 0, 0, 2.4, () => { bx(b, .8, 1.8, .1, 0, 1.1, 1.6, WH2, .02); b.cyl(.04, .06, .28, 1.1, 1.67, DARK, { rx: HP, seg: 6 }); });
  /* azimuth housing with the cabin on its tail */
  plate(b, [[1.0, 5.46], [-1.5, 5.46], [-4.2, 6.32], [-4.2, 6.5], [1.0, 6.5]], -1.1, 1.1, WH, .03); S2(s => plate(b, [[.5, 6.4], [-1.6, 6.4], [-1.5, 8.5], [-.3, 8.6]], s * .72, s * 1.1, WH, .03)); bx(b, 2.2, 2.65, 2.6, 0, 7.75, -2.95, WH, .04); bx(b, 2.36, .12, 2.76, 0, 9.12, -2.95, WH2, .02); S2(s => { b.box(.02, 1.9, .8, s * 1.11, 7.6, -3.4, WH2, { bevel: 0 }); b.box(.02, .1, .12, s * 1.13, 7.6, -3.12, DARK, { bevel: 0 }); bar(b, [s * 1.0, 5.6, .3], [s * 1.0, 6.4, -2.0], .05, DARK, 6); });
  b.box(3.3, .1, 3.9, 0, 6.36, -3.7, GRAT, { bevel: 0 }); rail(b, [[1.62, -1.8], [1.62, -3.1], [1.62, -4.3], [1.62, -5.6], [.55, -5.6]], 6.4); rail(b, [[-1.62, -1.8], [-1.62, -3.1], [-1.62, -4.3], [-1.62, -5.6], [-.55, -5.6]], 6.4);
  S2(s => { for (const z of [-4.35, -5.6]) bar(b, [s * 1.1, 6.4, z], [s * 1.1, 9.4, z], .06, STEEL, 5); for (const y of [7.9, 9.4]) bar(b, [s * 1.1, y, -4.35], [s * 1.1, y, -5.6], .05, STEEL, 4); bar(b, [s * 1.1, 7.9, -4.35], [s * 1.1, 9.4, -5.6], .04, STEEL, 4); bar(b, [s * 1.1, 9.4, -5.6], [s * .4, 9.5, -6.7], .06, STEEL, 4); }); for (const [y, z] of [[9.4, -4.35], [9.4, -5.6]]) bar(b, [-1.1, y, z], [1.1, y, z], .05, STEEL, 4); bx(b, .9, .3, .4, 0, 9.35, -6.6, REDL, .03);
  stair(b, [0, .1, -3.3], [0, 6.35, -5.3], .9, 22); S2(s => { bar(b, [s * .9, .1, -3.2], [s * .9, 6.3, -3.2], .06, STEEL, 5); bar(b, [s * .8, 5.3, -.5], [s * .9, 3.4, -3.2], .05, STEEL, 5); });
  b.part('dish', [0, Y, Z]); b.at(0, Y, Z, [-E, 0, 0], () => {
    const f = bowl(b, R, zr, 2.4, WH); b.torus(R, .08, 0, 0, zr - .02, WH2, { seg: 48 }); seams(b, f, R, 24, 1.1);
    /* lattice back: 24 trusses with rings and bracing */
    const N = 24, B = [6.1, 4.3], C = [4.4, 2.6], D = [2.9, 1.4]; for (let k = 0; k < N; k++) { const a = k * TAU / N + .13, c = a + TAU / N; for (const [p, q, r] of [[at(a, R - .05, zr - .15), at(a, ...B), .055], [at(a, ...B), at(a, ...C), .055], [at(a, ...C), at(a, ...D), .055], [at(a, ...B), at(a, B[0], f(B[0]) - .1), .04], [at(a, ...C), at(a, C[0], f(C[0]) - .1), .04], [at(a, ...B), at(a, 5.2, f(5.2) - .1), .035], [at(a, ...C), at(a, 3.5, f(3.5) - .1), .035], [at(a, ...B), at(c, ...B), .05], [at(a, ...C), at(c, ...C), .05], [at(a, ...B), at(c, ...C), .035], [at(a, ...D), at(a, D[0], f(D[0]) - .1), .045]]) bar(b, p, q, r, STEEL, 4); }
    b.lathe([[.001, 1.3], [2.95, 1.3], [2.95, 1.55], [2.2, 1.6], [2.2, 3.2], [.001, 3.2]], 0, 0, 0, WH2, { seg: 24, crease: .4 });
    /* side frames to the axis, counterweight arms */
    S2(s => { plate(b, [[1.4, 2.9], [1.4, -2.9], [.2, -.75], [-.5, 0], [.2, .75]], s * 1.16, s * 1.34, WH, .02); plate(b, [[.5, .5], [.5, -.45], [-3.3, -.3], [-3.3, .6]], s * 1.36, s * 1.72, WH, .03); b.cyl(.34, .16, s * 1.8, 0, 0, STEEL, { rz: HP, seg: 16 }); b.cyl(.16, .2, s * 1.84, 0, 0, DARK, { rz: HP, seg: 10 }); });
    /* cone feed and the flared subreflector */
    b.lathe([[1.0, 3.18], [.92, 3.7], [.24, 7.7], [.001, 7.7]], 0, 0, 0, WH, { seg: 20, crease: .6 }); b.lathe([[.001, 7.62], [.22, 7.62], [.8, 9.2], [.74, 9.26], [.001, 9.3]], 0, 0, 0, WH, { seg: 20, crease: .5 }); b.torus(.24, .05, 0, 0, 7.66, SEAM, { seg: 14 });
  }); b.part('body'); b.meta.h = 17;
}
/* smooth fabric radome on a low brick ring */
export function skyDome(b) {
  const R = 5.3, y = 5.2, p = []; b.cyl(4.05, 1.5, 0, .75, 0, BRICK, { seg: 28 }); b.cyl(4.15, .16, 0, 1.56, 0, CONC, { seg: 28 }); for (let i = 0; i <= 14; i++) { const a = -.74 + (HP + .74) * i / 14; p.push([Math.max(.001, Math.cos(a) * R), Math.sin(a) * R]); } b.lathe(p, 0, y, 0, flat(0xf4f4f1, .5, 0), { axis: 'y', seg: 36, crease: 1 }); for (let k = 0; k < 9; k++) b.torus(R + .004, .016, 0, y, 0, flat(0xdfe1df, .6, 0), { ry: k * PI / 9, seg: 40 });
  b.at(0, 0, 0, .7, () => { bx(b, 1.3, 2.3, .8, 0, 1.15, 3.95, WH2, .03); b.box(1.0, 1.95, .04, 0, 1.05, 4.37, STEEL, { bevel: 0 }); }); b.cyl(.06, .7, 0, y + R + .3, 0, STEEL, { seg: 5 }); b.sph(.12, 0, y + R + .7, 0, REDL, { seg: 6 });
}
/* brick range with a shallow clad roof, a gabled store behind it and a rounded canopy over the door */
export function skyRange(b) {
  const roof = (w, d, y, r, x, z, o = .3) => { for (const s of [-1, 1]) { const L = Math.hypot(d / 2 + o, r), a = Math.atan2(r, d / 2); b.box(w + .5, .12, L, x, y + r / 2 - .04, z + s * (d / 4 + o / 2), CLAD, { rx: s * a, bevel: 0 }); } };
  const gab = (w, d, y, r, x, z, col) => S2(s => plate(b, [[z - d / 2, y], [z + d / 2, y], [z, y + r]], x + s * (w / 2 - .12), x + s * w / 2, col, 0));
  b.box(11, 2.6, 5.4, 0, 1.3, 0, BRICK, { bevel: 0 }); gab(11, 5.4, 2.6, 1.35, 0, 0, BRICK); roof(11, 5.4, 2.6, 1.35, 0, 0); b.box(11.1, .22, .1, 0, 2.52, 2.74, FRM, { bevel: 0 });
  for (const x of [-4.4, -2.7, 3.0, 4.6]) { b.box(1.15, 1.05, .06, x, 1.5, 2.72, FRM, { bevel: 0 }); b.box(.98, .88, .06, x, 1.5, 2.735, GLASS, { bevel: 0 }); b.box(.98, .05, .07, x, 1.68, 2.74, FRM, { bevel: 0 }); b.box(1.3, .1, .16, x, .92, 2.76, CONC, { bevel: 0 }); } b.box(2.0, 2.1, .06, .3, 1.05, 2.72, FRM, { bevel: 0 }); S2(s => b.box(.88, 1.9, .06, .3 + s * .47, 1.0, 2.735, GLASS, { bevel: 0 }));
  { const p = []; for (let i = 0; i <= 8; i++) { const a = HP * i / 8; p.push([2.7 + Math.sin(a) * 1.5, 2.15 + Math.cos(a) * .95]); } for (let i = 0; i < 8; i++) rod(b, [.3, p[i][1], p[i][0]], [.3, p[i + 1][1], p[i + 1][0]], .07, 3.6, 't'); S2(s => { bar(b, [.3 + s * 1.7, 0, 4.1], [.3 + s * 1.7, 2.15, 4.1], .05, STEEL, 5); }); }
  b.box(5.6, 3.7, 4.6, 2.6, 1.85, -4.6, CLAD, { bevel: 0 }); gab(5.6, 4.6, 3.7, 1.5, 2.6, -4.6, CLAD); roof(5.6, 4.6, 3.7, 1.5, 2.6, -4.6, .25); b.box(3.2, .14, 2.2, 2.6, 4.72, -3.34, 't', { rx: Math.atan2(1.5, 2.3), bevel: 0 });
  b.box(.1, 2.7, 2.6, 5.42, 1.35, -4.6, STEEL, { bevel: 0 }); bx(b, 1.1, .8, .9, -3.6, 3.75, -.9, WH2, .03);
}
/* cranked concrete fence posts and wires, timber rail in front */
export function skyFence(b, L) { const n = Math.round(L / 3); for (let i = 0; i <= n; i++) { const x = -L / 2 + i * L / n; rod(b, [x, 0, 0], [x, 2.6, 0], .14, .14, CONC); rod(b, [x, 2.55, 0], [x, 2.95, .38], .1, .1, CONC); } for (const [y, z] of [[.3, 0], [.9, 0], [1.5, 0], [2.1, 0], [2.55, 0], [2.75, .19], [2.92, .36]]) rod(b, [-L / 2, y, z], [L / 2, y, z], .025, .025, STEEL); const m = Math.round(L / 2.2); for (let i = 0; i <= m; i++) rod(b, [-L / 2 + i * L / m, 0, 1.2], [-L / 2 + i * L / m, 1.15, 1.2], .11, .11, TIMB); for (const y of [.55, .98]) rod(b, [-L / 2, y, 1.27], [L / 2, y, 1.27], .1, .04, TIMB); }

/* AN/GSC-52B: pedestal with its fork, platforms and stair tower, reflector in a closed panelled drum */
export const GSC = { Y: 6.9, E: .72 };
export function gscDish(b) {
  const { Y, E } = GSC, R = 6.1, zr = 5.2, n = 24; b.cyl(3.4, .3, 0, .15, 0, CONC, { seg: 8 }); b.torus(3.0, .1, 0, .32, 0, 't', { rx: HP, seg: 32 });
  b.lathe([[1.53, 0], [1.53, 2.1], [1.1, 4.35], [1.34, 4.4], [1.34, 4.72], [.001, 4.72]], 0, .25, 0, WH, { axis: 'y', seg: 28, crease: .5 }); b.torus(1.535, .035, 0, 2.3, 0, SEAM, { rx: HP, seg: 26 }); b.at(0, 0, 0, .9, () => { b.cyl(.3, .08, 0, 3.55, 1.27, WH2, { rx: HP - .19, seg: 16 }); b.cyl(.24, .1, 0, 3.55, 1.275, DARK, { rx: HP - .19, seg: 16 }); S2(s => rod(b, [s * .22, .3, 1.75], [s * .22, 3.1, 1.42], .05, .05, REDL)); for (let i = 0; i < 9; i++) rod(b, [-.22, .5 + i * .3, 1.73 - i * .034], [.22, .5 + i * .3, 1.73 - i * .034], .035, .035, REDL); });
  /* fork: flared box with an arm each side */
  b.ext([[-1.35, 4.97], [1.35, 4.97], [2.05, 5.7], [2.05, 6.1], [-2.05, 6.1], [-2.05, 5.7]], 1.8, 0, 0, 0, WH, { bevel: .04 }); S2(s => { b.ext([[s * 1.4, 6.0], [s * 2.05, 6.0], [s * 2.05, 7.2], [s * 1.86, 7.4], [s * 1.55, 7.4], [s * 1.4, 7.2]].sort(() => 0), 1.2, 0, 0, 0, WH, { bevel: .03 }); b.cyl(.36, .2, s * 2.12, Y, 0, WH2, { rz: HP, seg: 16 }); b.cyl(.2, .26, s * 2.14, Y, 0, STEEL, { rz: HP, seg: 12 }); bx(b, .5, .5, .5, s * .7, 6.3, -.5, WH2, .03);
    b.box(1.5, .08, 2.8, s * 2.95, 5.35, 0, GRAT, { bevel: 0 }); rail(b, [[s * 2.25, -1.38], [s * 3.65, -1.38], [s * 3.65, 0], [s * 3.65, 1.38], [s * 2.25, 1.38]], 5.4); for (const z of [-1.1, 1.1]) bar(b, [s * 1.6, 5.2, z * .7], [s * 3.4, 5.32, z], .06, STEEL, 5); });
  { const X = [3.0, 4.7], Q = [-.7, .7]; for (const x of X) for (const z of Q) bar(b, [x, 0, z], [x * .985, 5.32, z], .07, STEEL, 5); for (let i = 0; i < 3; i++) { const y0 = i * 1.77, y1 = y0 + 1.77; for (const z of Q) { bar(b, [X[0], y1, z], [X[1], y1, z], .045, STEEL, 4); bar(b, [X[i % 2], y0, z], [X[1 - i % 2], y1, z], .04, STEEL, 4); } for (const x of X) { bar(b, [x, y1, Q[0]], [x, y1, Q[1]], .045, STEEL, 4); bar(b, [x, y0, Q[i % 2]], [x, y1, Q[1 - i % 2]], .04, STEEL, 4); } } b.box(1.2, .08, 1.5, 4.1, 5.35, 0, GRAT, { bevel: 0 }); stair(b, [6.6, .1, 0], [4.5, 5.35, 0], .8, 18); }
  b.part('dish', [0, Y, 0]); b.at(0, Y, 0, [-E, 0, 0], () => {
    const f = bowl(b, R - .06, zr, 2.2, WH); seams(b, f, R - .06, 24, 1.2); 
    b.lathe([[.001, .7], [2.15, .7], [R, 3.3]], 0, 0, 0, WH2, { seg: n, crease: .2 }); b.lathe([[R, 3.3], [R, zr], [R - .1, zr], [R - .1, zr - .1]], 0, 0, 0, WH, { seg: n, crease: .2 });
    const cone = r => .7 + 2.6 * (r - 2.15) / (R - 2.15); for (let k = 0; k < n; k++) { const a = k * TAU / n, c = a + TAU / n; for (const [p, w] of [[at(a, R + .01, 3.3), at(a, R + .01, zr)], [at(a, 2.15, .69), at(a, R, 3.29)]]) rod(b, p, w, .05, .05, SEAM); for (const [r, z] of [[R + .01, 4.25], [5.0, cone(5.0) - .02], [3.7, cone(3.7) - .02]]) rod(b, at(a, r, z), at(c, r, z), .04, .04, SEAM); if (k % 4 === 1) rod(b, at(a, R, zr - .3), at(a, R + .5, zr + .8), .04, .04, STEEL); }
    b.cyl(2.2, .12, 0, 0, .66, WH, { rx: HP, seg: 24 }); b.torus(2.0, .05, 0, 0, .58, STEEL, { seg: 24 }); b.box(1.5, 1.1, .3, 0, 0, .5, WH2, { bevel: .03 });
    /* hatch, two climate boxes and their black ducts on the lower back */
    const on = (a, r, fn) => b.at(...at(a, r, cone(r)), [0, 0, a - HP], () => b.at(0, 0, 0, [Math.atan2(2.6, 3.95), 0, 0], fn)); on(-1.2, 4.2, () => b.box(.9, 1.7, .06, 0, 0, -.03, DARK, { bevel: 0 })); on(.9, 4.4, () => b.box(.7, .35, .06, 0, 0, -.03, DARK, { bevel: 0 })); for (const a of [-1.95, -2.35]) { on(a, 3.5, () => { bx(b, .85, .8, .7, 0, 0, -.45, WH, .03); b.box(.5, .4, .03, 0, 0, -.82, DARK, { bevel: 0 }); }); const p = at(a, 3.9, cone(3.9) - .4), w = at(a, 4.9, cone(4.9)); b.tube([p, at(a, 4.3, cone(4.3) - .9), at(a, 4.8, cone(4.8) - .7), w], .17, DARK, { seg: 7, n: 8 }); }
    S2(s => { plate(b, [[.72, 1.2], [.72, -1.2], [0, -.42], [-.4, 0], [0, .42]], s * 1.0, s * 1.3, WH, .03); b.cyl(.24, .5, s * 1.36, 0, 0, STEEL, { rz: HP, seg: 12 }); });
    /* subreflector on four struts over the feed */
    b.lathe([[.55, 2.98], [.5, 3.4], [.34, 5.0], [.001, 5.0]], 0, 0, 0, WH, { seg: 18, crease: .5 }); b.cyl(.34, .05, 0, 0, 5.01, STEEL, { rx: HP, seg: 16 }); b.lathe([[.001, 7.1], [.55, 7.22], [.8, 7.4], [.8, 7.52], [.4, 7.8], [.001, 7.8]], 0, 0, 0, WH, { seg: 20, crease: .5 }); for (let k = 0; k < 4; k++) { const a = k * HP + PI / 4; bar(b, at(a, 4.1, f(4.1)), at(a, .66, 7.5), .06, WH, 6); }
  }); b.part('body'); bar(b, [0, 5.9, .7], [0, Y + .1, 1.6], .13, STEEL, 10); b.meta.h = 15;
}
/* triangulated radome on an eight-sided plinth */
export function geoDome(b, R = 6.4) {
  const r0 = R * .8, h = 1.9, y = h + Math.sqrt(R * R - r0 * r0), yc = h - y, g = new THREE.IcosahedronGeometry(R, 3); g.rotateX(.31); g.rotateZ(.17); b.cyl(r0 + .45, h, 0, h / 2, 0, BASE, { seg: 8, ry: PI / 8 }); b.cyl(r0 + .6, .18, 0, h + .02, 0, CONC, { seg: 8, ry: PI / 8 });
  const s = g.attributes.position.array, out = [], E = new Map(), V = new Map(), K = v => v.map(q => q.toFixed(2)).join(); for (let i = 0; i < s.length; i += 9) { const t = [0, 3, 6].map(k => [s[i + k], s[i + k + 1], s[i + k + 2]]); if (t.every(v => v[1] <= yc)) continue; for (const v of t) if (v[1] < yc) { const l = r0 / Math.hypot(v[0], v[2]); v[0] *= l; v[2] *= l; v[1] = yc; } out.push(...t.flat()); t.forEach((v, k) => { const w = t[(k + 1) % 3]; V.set(K(v), v); E.set([K(v), K(w)].sort().join(';'), [v, w]); }); }
  const m = new THREE.BufferGeometry(); m.setAttribute('position', new THREE.BufferAttribute(new Float32Array(out), 3)); m.computeVertexNormals(); b._add(m, flat(0xf0efea, .5, 0), 0, y, 0, 1, 1, 1); b.at(0, y, 0, 0, () => { for (const [p, q] of E.values()) if (p[1] + q[1] > 2 * yc + .01) rod(b, p, q, .05, .05, flat(0xcfcdc4, .6, 0)); for (const v of V.values()) if (v[1] > yc + .01) b.sph(.13, ...v, flat(0xd9d2b8, .6, 0), { seg: 5 }); });
  b.at(0, 0, 0, .6, () => { bx(b, 1.5, 2.2, .7, 0, 1.1, r0 + .35, TAND, .03); b.box(1.1, 1.9, .05, 0, 1.0, r0 + .72, STEEL, { bevel: 0 }); });
}
/* ribbed tan metal building */
export function gscHall(b) {
  const w = 11.5, d = 5.6, h = 4.2; b.box(w + .2, .3, d + .2, 0, .15, 0, CONC, { bevel: 0 }); b.box(w, h, d, 0, h / 2, 0, TAN, { bevel: 0 }); S2(s => { b.box(w + .5, .1, d / 2 + .32, 0, h + .16, s * (d / 4 + .1), FRM, { rx: s * .07, bevel: 0 }); b.box(w + .54, .22, .08, 0, h - .02, s * (d / 2 + .26), TAND, { bevel: 0 }); plate(b, [[-d / 2, h], [d / 2, h], [0, h + .26]], s * (w / 2 - .1), s * w / 2, TAN, 0); }); b.box(5.4, .06, 2.4, -2.2, h + .25, 1.42, 't', { rx: .07, bevel: 0 });
  b.box(3.2, 3.2, .08, 3.2, 1.75, d / 2 + .02, TAND, { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(3.1, .04, .1, 3.2, .55 + i * .5, d / 2 + .03, FRM, { bevel: 0 }); b.box(1.05, 2.15, .08, -.4, 1.3, d / 2 + .02, FRM, { bevel: 0 }); b.box(.88, 2.0, .08, -.4, 1.25, d / 2 + .035, TAND, { bevel: 0 }); for (const x of [-4.4, -2.5]) { b.box(1.2, .9, .06, x, 2.0, d / 2 + .02, FRM, { bevel: 0 }); b.box(1.04, .74, .06, x, 2.0, d / 2 + .035, GLASS, { bevel: 0 }); } for (const x of [1.2, 3.8]) { bx(b, 1.5, 1.0, 1.3, x, h + .75, -1.0, WH2, .04); b.cyl(.45, .08, x, h + 1.28, -1.0, DARK, { seg: 14 }); }
}
/* transportable dish parked zenith-up on its splayed legs */
export function tacDish(b) { for (let k = 0; k < 3; k++) { const a = k * TAU / 3 + .4; bar(b, [0, 1.9, 0], [Math.cos(a) * 1.7, .06, Math.sin(a) * 1.7], .06, GRN, 5); b.cyl(.22, .06, Math.cos(a) * 1.7, .03, Math.sin(a) * 1.7, GRN, { seg: 8 }); } b.cyl(.16, .9, 0, 1.9, 0, GRN, { seg: 8 }); b.at(0, 2.3, 0, [-HP + .25, 0, 0], () => { const R = 2.4, f = bowl(b, R, .85, .75, GRN, 20); for (let k = 0; k < 10; k++) { const a = k * TAU / 10; bar(b, at(a, .3, -.1), at(a, R * .9, f(R * .9) - .12), .035, GRN, 4); } b.lathe([[.2, .1], [.14, 1.4], [.24, 1.5], [.001, 1.6]], 0, 0, 0, GRN, { seg: 10 }); }); }
