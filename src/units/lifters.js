/* The helicopters that bring vehicles to a Reinforcement Pad, in metres and brought to one common size at the end, wheels at the origin:
   CH-53K, Chinook, Mi-26 and Mi-17, from side views, three-view drawings and photographs. Forward is +z, z = 0 under the (front) mast's hook.
   meta.hook is where the sling hangs. */
import * as THREE from 'three';
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { HELI, foil, fin, spl } from './air.js';
import { A, INK, RED, GRN, at, hull, onSkin, skin, skin2, seam, blades, tailBlades, wheel, glass, chinook } from './west_air.js';
import { TAU, lat, GUNM, HOLE, SENS, bar, rail, grow } from './west_kit.js';

const K = .6, F0 = { bevel: 0 }, STRUT = A(0xa6acae, .4, .45), FAN = A(0x1d2022, .3, .7), LEG = A(0x6d7375, .4, .5);
/* fuselage from side-view heights: rows [z, width, top, bottom, roundness above, below, widest line as a share of the height] */
const side = (rows, k = 3) => spl(rows.map(([z, w, t, u, a = 2.6, c = a, f = .5]) => { const cy = u + (t - u) * f; return [z, w, t - cy, cy - u, cy, a, c]; }), k);
/* section angle on the skin at height y */
const ang = (fr, z, y) => { const [, , u, d, c, eu, el] = at(fr, z), q = y - c; return q > 0 ? Math.asin(Math.min(1, q / u) ** (eu / 2)) : -Math.asin(Math.min(1, -q / d) ** (el / 2)); };
/* four-cornered patch on the flanks, corners [z, y] running low front, high front, high back, low back */
const pane = (b, fr, q, col = SENS, d = .015, sides = [1, -1], n = 5) => { for (const s of sides) glass(b, fr, s, q.map(([z, y]) => [z, ang(fr, z, y)]), col, d, n); };
/* painted band of height h following [[z, y]...] along both flanks */
const belt = (b, fr, pts, h, col, d = .012, sides) => { for (let i = 1; i < pts.length; i++) { const [p, q] = [pts[i - 1], pts[i]], hp = p[2] ?? h, hq = q[2] ?? h; pane(b, fr, [[p[0], p[1] - hp / 2], [p[0], p[1] + hp / 2], [q[0], q[1] + hq / 2], [q[0], q[1] - hq / 2]], col, d, sides, 4); } };
/* rounded blot of camouflage round station z and section angle a, half as long as l and as wide as w */
const rnd = (i, j) => { const s = Math.sin(i * 127.1 + j * 311.7) * 43758.5; return s - Math.floor(s); };
function blot(b, fr, z, a, l, w, col, id = 0, d = .01) {
  const n = 18, pos = [], P = (i, f) => { const t = i / n * TAU, k = f * (.74 + .45 * rnd(i % n, id) + .14 * Math.sin(2 * t + id)), Z = z + Math.cos(t) * l * k, q = onSkin(fr, Z, a + Math.sin(t) * w * k, d); return [q[0], q[1], Z]; }, R = [0, .3, .6, .82, 1];
  for (let i = 0; i < n; i++) for (let j = 0; j < 4; j++) { const [u, v] = [R[j], R[j + 1]]; if (j) pos.push(...P(i, u), ...P(i + 1, u), ...P(i + 1, v)); pos.push(...P(i, u), ...P(i + 1, v), ...P(i, v)); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.computeVertexNormals(); b._add(g, col, 0, 0, 0, 1, 1, 1);
}
/* body of an upright fairing or cowl: rows [z, width, bottom, top, roundness] */
const cowl = (b, rows, x, col, k = 4) => b.loft(spl(rows.map(q => q.length < 5 ? [...q, 3] : q), k).map(([z, w, u, t, e]) => ({ at: z, pts: S.sup(w, t - u, e, (t + u) / 2, x, 22) })), 0, 0, 0, col, { crease: 1 });
const port = (b, fr, z, y, r, rim) => { for (const s of [1, -1]) { const p = onSkin(fr, z, ang(fr, z, y), .0), a = ang(fr, z, y) * .6; b.cyl(r, .05, s * p[0], p[1], z, SENS, { rz: HP + s * a, seg: 14 }); b.torus(r * 1.08, .022, s * (p[0] + .012), p[1], z, rim, { ry: HP, seg: 14 }); } };
const done = (b, hook, mh) => { b.meta.hook = [0, hook * K, 0]; b.meta.mh = mh; grow(b, K); };

/* CH-53K: 22.3 m body, seven wide blades on a 24.1 m rotor, long rounded sponsons, two slotted engine pods on stub pylons and a third engine
   behind the mast, fin leaning to port with a one-sided braced tailplane, long probe on the starboard bow. Light grey */
function stallion(b) {
  const G = A(0x8e979c, .12, .6), G2 = A(0x7b848a, .12, .62), G3 = A(0x646d73, .15, .62);
  const fr = side([[7.8, .5, 2.2, 1.66, 2], [7.58, 1.62, 2.74, .92, 2.3, 2.8], [7.1, 2.15, 3.12, .75, 2.5, 3.4], [6.4, 2.62, 3.55, .67, 2.7, 4], [5.55, 2.95, 3.68, .63, 3.2, 4.6], [4.2, 3.05, 3.6, .62, 4, 5], [-5.1, 3.05, 3.55, .72, 4, 5], [-6.8, 2.95, 3.54, 1.42, 4, 4.4], [-8.3, 2.6, 3.51, 2.08, 3.8, 4], [-8.95, 2.32, 3.5, 2.36, 3.6, 4], [-9.9, 1.9, 3.48, 2.6, 3.4, 3.6], [-11.2, 1.34, 3.45, 2.65, 3, 3.2], [-12.3, 1.0, 3.4, 2.68, 2.8, 3], [-13.1, .5, 3.28, 2.86, 2.6]]);
  hull(b, fr, G); skin(b, fr, 6.0, -8.8, HP - .62, HP + .62, G2, { d: .008 });
  /* three windscreens, side windows, chin glass */
  const an = (z, y) => ang(fr, z, y); skin(b, fr, 7.4, 6.62, HP - .42, HP + .42, SENS, { d: .014 }); for (const s of [1, -1]) glass(b, fr, s, [[7.42, HP - .5], [6.62, HP - .5], [6.5, an(6.5, 2.98)], [7.12, an(7.12, 2.62)]]);
  pane(b, fr, [[6.72, 2.22], [6.52, 3.18], [5.65, 3.28], [5.62, 1.98]]); pane(b, fr, [[7.62, 1.78], [7.5, 2.28], [6.95, 2.3], [6.9, 1.72]]); belt(b, fr, [[6.12, 2.0], [6.12, 3.24]], 0, G);
  for (const s of [1, -1]) glass(b, fr, s, [[6.16, an(6.16, 2.08)], [6.1, an(6.1, 3.26)], [6.04, an(6.04, 3.26)], [6.1, an(6.1, 2.08)]], G, .022);
  pane(b, fr, [[4.6, 2.22], [4.6, 3.02], [3.72, 3.02], [3.72, 2.22]], HOLE); pane(b, fr, [[-4.35, 2.05], [-4.35, 2.85], [-5.1, 2.85], [-5.1, 2.05]], HOLE);
  for (const z of [5.2, 1.0, -3.4, -5.35, -7.9, -10.4]) { seam(b, fr, z, -.5, 1.0); seam(b, fr, z, PI - 1.0, PI + .5); } skin(b, fr, -5.6, -8.0, .55, 1.05, 't', { d: .014 }); skin(b, fr, -5.6, -8.0, PI - 1.05, PI - .55, 't', { d: .014 });
  skin(b, fr, -5.3, -8.8, -HP - .8, -HP + .8, G2, { d: .012 }); for (const a of [-HP - .8, -HP + .8]) skin(b, fr, -5.25, -8.8, a - .02, a + .02, INK, { d: .016 });
  /* fairing over the gearbox, cooling grille, mast collar, third engine's pipe to port */
  cowl(b, [[5.9, 1.2, 3.3, 3.72, 2.4], [5.0, 1.8, 3.2, 4.28, 2.6], [4.2, 2.1, 3.2, 4.58, 2.8], [2.6, 2.3, 3.2, 4.84, 3.2], [-1.4, 2.3, 3.2, 4.84, 3.4], [-3.0, 2.0, 3.2, 4.66, 3.2], [-4.4, 1.6, 3.2, 4.36, 3], [-5.2, 1.3, 3.2, 3.9, 2.8], [-6.4, .8, 3.2, 3.58, 2.6]], 0, G); b.box(1.1, .02, .9, 0, 4.855, 2.1, FAN, F0); for (let i = 0; i < 5; i++) b.box(1.12, .03, .05, 0, 4.868, 1.75 + i * .18, G3, F0);
  lat(b, [[.95, 0], [.86, .12], [.5, .2], [.34, .5], [.001, .5]], 0, 4.82, 0, G3, { axis: 'y', seg: 22, crease: .7 }); b.box(2.2, .7, .5, 0, 4.3, -1.5, 't', { bevel: .1 });
  lat(b, [[.34, .3], [.42, 0], [.42, -1.0], [.36, -1.02], [.34, -.7], [.001, -.7]], .78, 4.08, -4.0, GUNM, { seg: 18, crease: .6 }); b.box(.5, .7, .9, -.98, 4.1, -2.9, G2, { bevel: .08 }); for (let i = 0; i < 3; i++) b.box(.02, .5, .1, -1.24, 4.1, -2.62 - i * .24, HOLE, F0);
  b.sym(s => {
    const X = s * 2.12, Y = 3.92; lat(b, [[.001, 4.5], [.3, 4.46], [.52, 4.3], [.62, 4.0], [.68, 3.4], [.69, 1.2], [.64, .4], [.52, -.02], [.5, -.02]], X, Y, 0, G, { seg: 24, crease: .7 });
    lat(b, [[.5, .06], [.44, .06], [.4, -.5], [.4, -1.35], [.35, -1.37], [.33, -.9], [.001, -.9]], X, Y, 0, GUNM, { seg: 20, crease: .6 }); for (const z of [3.72, 1.3]) lat(b, [[.665, z + .03], [.705, z + .02], [.705, z - .02], [.665, z - .03]], X, Y, 0, G3, { seg: 24 });
    for (const z of [3.42, 3.1, 2.72, 2.4]) for (const a of [-.62, 0, .62]) b.box(.03, .34, .2, X + s * Math.cos(a) * .675, Y + Math.sin(a) * .675, z, HOLE, { rz: s * a, bevel: 0 });
    b.loft([[3.3, .9], [1.4, 1.1], [-.1, .7]].map(([z, h]) => ({ at: z, pts: S.rr(1.0, h * .62, .12, 3.86, s * 1.25) })), 0, 0, 0, G2, { crease: 1 });
    /* sponson with the wheel bay at its back */
    b.loft(spl([[3.62, .3, 1.35, 1.75, 2], [3.4, .74, .95, 2.08, 2.4], [2.9, 1.0, .7, 2.3, 2.8], [1.8, 1.16, .62, 2.42, 3.2], [-2.8, 1.16, .62, 2.42, 3.2], [-4.4, 1.06, .72, 2.12, 3], [-5.2, .74, .98, 1.72, 2.6], [-5.5, .3, 1.25, 1.5, 2]], 3).map(([z, w, u, t, e]) => ({ at: z, pts: S.sup(w * 1.2, t - u, e, (t + u) / 2, s * (1.46 + w * .52), 20) })), 0, 0, 0, G, { crease: 1 });
    for (const z of [2.2, .7, -2.5]) b.box(.02, 1.3, .02, s * 2.69, 1.52, z, INK, F0); b.cyl(.09, .02, s * 2.695, 2.0, .6, G3, { rz: HP, seg: 10 }); b.box(.03, .06, .12, s * 2.66, 1.8, 2.9, s > 0 ? RED : GRN, F0);
    b.box(.6, .3, 1.1, s * 2.0, .68, -3.3, HOLE, F0); bar(b, [s * 1.95, 1.0, -3.2], [s * 1.95, .42, -3.3], .09, STRUT, 8); bar(b, [s * 1.7, .42, -3.3], [s * 2.22, .42, -3.3], .06, LEG, 8); for (const x of [1.66, 2.24]) wheel(b, s * x, .42, -3.3, .42, .28);
    wheel(b, s * .24, .36, 6.96, .36, .24); b.box(.05, .14, .3, s * 1.1, 3.62, 6.1, G3, { bevel: .02 }); b.box(.26, .28, .5, s * 1.56, 1.8, -7.0, G3, { bevel: .06 });
  });
  bar(b, [0, .8, 6.9], [0, .36, 6.96], .08, STRUT, 8); bar(b, [-.3, .36, 6.96], [.3, .36, 6.96], .05, LEG, 6);
  /* refuelling probe */
  bar(b, [-.86, 1.24, 6.6], [-.86, 1.24, 9.2], .11, G2, 10); bar(b, [-.86, 1.24, 9.2], [-.86, 1.26, 11.3], .07, G2, 8); lat(b, [[.001, .28], [.06, .2], [.1, 0], [.07, -.06]], -.86, 1.26, 11.3, STRUT, { seg: 10 });
  /* tail: fin leaning to port, rotor on its left, braced tailplane on its right */
  const V = [[3.0, .05, -10.9, 2.4, .2], [3.5, .12, -11.4, 2.15, .18], [5.0, .55, -12.5, 1.8, .17], [6.35, .95, -13.45, 1.55, .17], [6.62, 1.02, -13.72, 1.1, .16]].map(([y, x, z, c, t]) => ({ y, x, z, c, t })); fin(b, V, G); fin(b, V.slice(2, 4).map(q => ({ ...q, t: q.t + .012 })), 't', { r: [.1, .42] });
  lat(b, [[.001, .75], [.26, .6], [.34, .2], [.3, -.5], [.12, -.8], [.001, -.82]], 1.12, 6.2, -14.85, G2, { seg: 16, crease: .8 }); b.cyl(.2, .5, 1.42, 6.12, -15.0, G3, { rz: HP, seg: 12 });
  foil(b, [{ x: .7, y: 6.3, z: -13.3, c: 1.7, t: .13 }, { x: -1.6, y: 6.28, z: -13.35, c: 1.55, t: .12 }, { x: -4.7, y: 6.62, z: -13.75, c: 1.05, t: .11 }], G); bar(b, [.42, 4.7, -13.1], [-1.9, 6.24, -13.9], .06, G2, 6);
  for (const s of [1, -1]) bar(b, [s * .28, 2.76, -12.3], [0, 1.98, -13.5], .035, STRUT, 5); bar(b, [0, 2.9, -13.0], [0, 1.95, -13.55], .03, STRUT, 5); b.box(.16, .07, .3, 0, 1.94, -13.55, G3, { bevel: .02 });
  for (const z of [-5.6, -7.6, -9.4]) b.cyl(.1, .06, 0, at(fr, z)[2] + at(fr, z)[4] + .03, z, G3, { seg: 8 }); b.box(.03, .3, .3, .5, 3.7, -8.5, G3, F0); rail(b, [[1.0, 3.4, -3.6], [1.1, 3.6, -6], [.6, 3.6, -10.4]], .016, 'k', 4); for (const z of [2.6, 0, -2.4]) b.box(.2, .16, .24, 0, .58, z, 'k', { bevel: .03 });
  const st = [[.24, 1, 0, .13], [.55, 1, 0, .11], [.9, 1, 0, .09], [.91, 1, 0, .09], [1, .62, -.3, .08, -.12]]; blades(b, 'rotor', 0, 5.62, 0, 12.04, 7, .9, st, { root: [[.05, .3, 0, .6], [.11, .3, 0, .6], [.17, .5, 0, .26]], hub: .55, mast: .7, droop: .014, col: A(0x33383c, .3, .6), tip: A(0x7d868b, .2, .6) });
  tailBlades(b, 1.75, 6.12, -15.0, 3.05, 4, .42, 1); done(b, .5, 6.6);
}

/* Mi-26: 32 m rotor with eight long blades, five on the tail; two huge intake balls over the cockpit, a tall gearbox house, black heat
   patches round the exhausts, deep belly swept up to a straight boom. Russia's is grey-green over pale blue, China's wears the red and
   white of the state fire service */
function halo(b, cn) {
  const M = cn ? A(0xc23d1c, .1, .5) : [0x6f7a62, 0, 0, .1, 0, .66], M2 = cn ? A(0xa63216, .1, .55) : A(0x5e6854, .1, .68), BEL = cn ? M : A(0x7d97a6, .1, .62), DRK = A(0x3f4a38, .08, .72), SAND = A(0x9b8f68, .08, .72), WH = A(0xe4e2da, .08, .5), SOOT = A(0x1e1f20, .1, .8);
  const fr = side([[11.94, .16, 2.58, 2.42, 2], [11.6, .84, 2.88, 2.08, 2.1], [10.8, 1.72, 3.28, 1.78, 2.2, 2.4], [10.07, 2.44, 3.94, 1.57, 2.3, 2.7], [9.45, 2.98, 4.29, 1.47, 2.4, 3], [8.4, 3.5, 4.54, 1.33, 2.5, 3.2], [7.3, 3.82, 4.68, 1.24, 2.6, 3.4], [5.6, 3.98, 4.86, 1.1, 2.7, 3.5], [2.1, 4.0, 4.92, .98, 2.8, 3.5], [-1.6, 4.0, 5.02, .89, 2.8, 3.5], [-4.2, 3.95, 5.4, .8, 2.7, 3.4, .46], [-5.4, 3.84, 5.6, .92, 2.6, 3.3, .47], [-7.0, 3.5, 5.58, 1.42, 2.6, 3, .5], [-8.5, 2.96, 5.5, 2.16, 2.6, 2.8, .52], [-9.9, 2.36, 5.42, 3.14, 2.5, 2.6, .52], [-11.1, 1.86, 5.34, 3.92, 2.5], [-13.4, 1.46, 5.18, 3.98, 2.4], [-15.9, 1.12, 5.04, 3.96, 2.4], [-17.6, .72, 4.8, 3.92, 2.4], [-18.5, .3, 4.5, 3.98, 2.2]], 2);
  hull(b, fr, M); if (cn) { skin(b, fr, 11.93, 11.15, 0, TAU, SOOT, { d: .012 }); } else skin(b, fr, 11.3, -16, PI + .36, TAU - .36, BEL, { d: .008 });
  /* windscreens, door windows, portholes */
  skin(b, fr, 10.5, 9.66, HP - .3, HP + .3, SENS, { d: .014 }); for (const s of [1, -1]) glass(b, fr, s, [[10.52, HP - .36], [9.62, HP - .36], [9.62, ang(fr, 9.62, 3.72)], [10.34, ang(fr, 10.34, 3.12)]]);
  pane(b, fr, [[10.16, 3.0], [9.58, 3.68], [8.86, 3.92], [8.94, 2.96]]); pane(b, fr, [[8.3, 3.0], [8.28, 3.74], [7.68, 3.78], [7.7, 3.0]]); for (const z of [6.7, 5.3, 2.85, .3, -3.9]) port(b, fr, z, z > 6 ? 3.45 : 2.75, .22, M2);
  for (const z of [8.62, 6.1, 3.7, -1.9, -5.0, -7.7, -11.2, -13.6]) { seam(b, fr, z, -.7, 1.1); seam(b, fr, z, PI - 1.1, PI + .7); } for (const s of [1, -1]) glass(b, fr, s, [[7.56, ang(fr, 7.56, 1.8)], [7.5, ang(fr, 7.5, 3.95)], [7.44, ang(fr, 7.44, 3.95)], [7.5, ang(fr, 7.5, 1.8)]], INK, .012);
  skin(b, fr, -4.6, -10.6, -HP - .014, -HP + .014, INK, { d: .016 }); skin2(b, fr, -4.6, -10.4, -.9, -.86, INK, { d: .014 });
  if (cn) {
    /* broad white band from the roof edge back over the boom, twin lines low along the body and up the ramp */
    belt(b, fr, [[9.2, 4.28, .16], [7.0, 4.36, .3], [3.6, 4.4, .44], [.4, 4.42, .5], [-3.2, 4.56, .6], [-7.0, 4.66, .74], [-10.9, 4.6, .84], [-13.4, 4.6, .74], [-16.6, 4.5, .56]], .5, WH, .018); for (const o of [0, .26]) belt(b, fr, [[8.8, 2.3 + o], [3.2, 2.12 + o], [-4.4, 2.05 + o], [-6.6, 2.5 + o], [-9.0, 3.42 + o], [-10.4, 4.0 + o * .8]], .1, WH, .018);
  } else {
    let i = 0; for (const [z, a, l, w, c] of [[7.4, 1.25, 1.5, .5, 0], [4.9, .35, 1.7, .42, 0], [6.2, 2.5, 1.6, .5, 0], [1.2, 2.9, 1.9, .4, 0], [-.4, .3, 1.6, .5, 0], [-5.9, .75, 1.8, .55, 0], [-4.4, 2.6, 2.0, .5, 0], [-9.4, 1.7, 1.7, .9, 0], [-13.8, 1.3, 1.4, 1.1, 0], [2.6, .45, .9, .36, 1], [6.6, .45, .8, .3, 1], [-2.9, .5, 1.0, .4, 1], [3.6, 2.75, .9, .34, 1], [-7.8, 2.6, 1.1, .4, 1], [-11.8, .7, .9, .7, 1], [-1.6, 2.6, .9, .36, 1]]) blot(b, fr, z, a, l, w, c ? SAND : DRK, i++, .02 + c * .008);
  }
  /* gearbox house with its fan intake, engines side by side ahead of it */
  cowl(b, [[3.7, 2.2, 4.6, 6.3, 3], [3.0, 2.5, 4.6, 7.0, 3.4], [2.2, 2.6, 4.6, 7.3, 3.6], [-.6, 2.6, 4.6, 7.44, 3.6], [-2.2, 2.4, 4.7, 7.4, 3.4], [-3.4, 1.9, 4.9, 7.2, 3], [-4.3, 1.3, 5.0, 6.5, 2.8], [-6.0, .8, 5.2, 5.72, 2.6]], 0, M); b.box(1.7, .18, 1.9, 0, 7.44, -1.5, M2, { bevel: .06 });
  lat(b, [[.5, .3], [.62, .3], [.66, .1], [.62, -.3], [.001, -.3]], 0, 6.86, 3.28, M2, { seg: 20, crease: .7 }); b.cyl(.48, .02, 0, 6.86, 3.36, FAN, { rx: HP, seg: 18 }); for (let k = 0; k < 6; k++) b.box(.06, .44, .02, Math.sin(k * TAU / 6) * .24, 6.86 + Math.cos(k * TAU / 6) * .24, 3.38, M2, { rz: -k * TAU / 6, bevel: 0 });
  b.sym(s => {
    const X = s * .98, Y = 5.5; lat(b, [[.4, 5.35], [.56, 5.3], [.66, 5.0], [.7, 4.4], [.7, 2.4], [.6, 2.0]], X, Y, 0, M, { seg: 24, crease: .8 }); b.sph(.56, X, Y, 5.62, cn ? M : M2, { seg: 20 }); lat(b, [[.565, .05], [.6, .03], [.6, -.03], [.565, -.05]], X, Y, 5.55, INK, { seg: 24 }); b.cyl(.42, .05, X, Y, 5.32, HOLE, { rx: HP, seg: 18 });
    for (const z of [4.5, 3.3]) lat(b, [[.7, .02], [.715, .015], [.715, -.015], [.7, -.02]], X, Y, z, INK, { seg: 24 }); b.box(.02, .3, .7, s * 1.685, Y + .1, 3.9, M2, F0);
    /* heat patch and the big round exhaust in it */
    pane(b, fr, [[2.4, 3.95], [1.9, 4.72], [-1.3, 4.86], [-1.3, 3.95]], SOOT, .02, [s]); b.ext([[2.3, 4.5], [1.7, 6.1], [-1.3, 6.1], [-1.3, 4.5]], .06, s * 1.3, 0, 0, SOOT, { bevel: 0 }); lat(b, [[.5, 0], [.62, .02], [.62, .6], [.56, .64], [.5, .5], [.001, .3]].map(([r, t]) => [r, t * s]), s * 1.16, 5.5, 1.45, FAN, { axis: 'x', seg: 20, crease: .6 });
    /* main gear: twin wheels on splayed struts */
    for (const x of [3.02, 3.62]) wheel(b, s * x, .58, -1.64, .58, .36); bar(b, [s * 2.9, .58, -1.64], [s * 3.76, .58, -1.64], .07, LEG, 8); bar(b, [s * 1.7, 1.42, -1.64], [s * 3.3, .6, -1.64], .11, STRUT, 8); bar(b, [s * 1.92, 2.6, -1.5], [s * 3.2, .74, -1.62], .1, STRUT, 8); bar(b, [s * 1.7, 1.3, .3], [s * 3.2, .62, -1.55], .06, STRUT, 6); b.box(.5, .3, .7, s * 1.9, 2.6, -1.5, M2, { bevel: .08 });
    wheel(b, s * .3, .48, 7.24, .48, .28); b.box(.03, .07, .14, s * 1.96, 3.3, 7.05, s > 0 ? RED : GRN, F0);
    foil(b, [{ x: s * .3, y: 5.12, z: -15.5, c: 1.7, t: .13 }, { x: s * 3.1, y: 5.24, z: -15.85, c: 1.15, t: .11 }], M);
  });
  bar(b, [0, 1.5, 7.1], [0, .48, 7.24], .1, STRUT, 8); bar(b, [-.4, .48, 7.24], [.4, .48, 7.24], .06, LEG, 6); bar(b, [0, 1.3, 8.0], [0, .7, 7.3], .05, STRUT, 6);
  /* boom cap, swept fin, tail rotor on its starboard side */
  skin(b, fr, -11.6, -12.8, .1, PI - .1, 't', { d: .02 }); b.box(1.5, .06, 1.7, 0, 7.55, -1.5, 't', { bevel: .02 });
  const V = [[4.1, -15.1, 3.4, .16], [5.0, -15.8, 2.95, .16], [7.7, -19.1, 2.5, .15], [8.1, -19.75, 1.9, .14]].map(([y, z, c, t]) => ({ y, x: 0, z, c, t })); fin(b, V, M); fin(b, V.slice(1, 3).map(q => ({ ...q, t: q.t + .012 })), cn ? WH : 't', { r: cn ? [.05, .22] : [.05, .3] }); if (cn) fin(b, [V[1], V[2]].map(q => ({ ...q, t: q.t + .012 })), 't', { r: [.24, .4] });
  b.cyl(.3, .7, -.42, 7.72, -20.05, M2, { rz: HP, seg: 14 }); for (const s of [1, -1]) bar(b, [s * .16, 3.95, -16.4], [0, 3.1, -17.5], .05, STRUT, 5); bar(b, [0, 3.95, -17.9], [0, 3.06, -17.6], .05, STRUT, 5);
  rail(b, [[-.9, 5.2, -5.2], [-.8, 5.75, -6], [-.3, 5.3, -14.4]], .02, 'k', 4); b.box(.04, .5, .5, 0, 5.75, -8.2, M2, F0); b.box(.05, .34, .34, .5, .72, 5.2, 'd', F0); b.box(.6, .3, .8, 0, 1.3, 9.0, M2, { bevel: .1 }); for (const z of [3.2, -.6]) b.box(.24, .2, .3, 0, .84, z, 'k', { bevel: .03 });
  const st = [[.16, 1, 0, .16], [.5, 1, 0, .12], [.95, .92, 0, .09], [.96, .92, 0, .09], [1, .7, 0, .08]]; blades(b, 'rotor', 0, 7.98, 0, 16, 8, .92, st, { root: [[.04, .36, 0, .6], [.08, .36, 0, .6], [.12, .6, 0, .3]], hub: .7, mast: .8, droop: .016, col: cn ? A(0xaeb1ad, .2, .55) : A(0x2a2d2e, .3, .6), tip: cn ? A(0xb8331c, .1, .5) : A(0xc7a53c, .1, .6) });
  b.cyl(.3, .5, 0, 8.35, 0, LEG, { seg: 14 }); tailBlades(b, -.85, 7.72, -20.05, 3.8, 5, .5, -1); const T = b.info.tailrotor.pivot, W = cn ? A(0xd9d8d2, .1, .5) : null; if (W) for (let i = 0; i < 5; i++) { const a = i * TAU / 5 + .3, u = [Math.sin(a), Math.cos(a)]; b.box(.1, 1.5, .56, T[0] - .05, T[1] + u[1] * 2.1, T[2] + u[0] * 2.1, W, { rx: a, bevel: 0 }); }
  for (let i = 0; i < 5; i++) { const a = i * TAU / 5 + .3; b.box(.11, .5, .54, T[0] - .05, T[1] + Math.cos(a) * 3.45, T[2] + Math.sin(a) * 3.45, A(0xb8281c, .1, .6), { rx: a, bevel: 0 }); } b.part('body'); done(b, .85, 9.0);
}

/* Mi-17: 18.4 m body, five blades on a 21.3 m rotor, three on the tail; round glazed nose, two dust balls on the engine deck, drum tanks
   down the sides, braced main wheels. The Korean one is freshly painted in ochre and green over blue, the Ashfall one an old airliner
   kept flying with whatever panels could be found */
function hip(b, ash) {
  const M = ash ? A(0xc9c3b2, .12, .66) : A(0xa58a4c, .08, .68), M2 = ash ? A(0xaea892, .12, .7) : A(0x8c7440, .08, .7), BEL = ash ? A(0xa8a497, .1, .7) : A(0x7f9db0, .08, .62), GR = A(0x3f5231, .08, .7), RUST = A(0x7c4226, .15, .85), PRIM = A(0x9a4a30, .1, .8), OCH = A(0xa87f3e, .08, .75), BLU = A(0x3e6488, .1, .65), GREY = A(0x5f686b, .15, .65), SOOT = A(0x1e1f20, .1, .8);
  const fr = side([[5.86, .14, 1.36, 1.22, 2], [5.72, .8, 1.62, 1.08, 2.1], [5.52, 1.2, 1.78, 1.02, 2.2], [5.19, 1.62, 2.0, .92, 2.2, 2.4], [4.74, 2.02, 2.36, .82, 2.2, 2.6], [4.4, 2.24, 2.56, .76, 2.3, 2.7], [3.6, 2.46, 2.74, .7, 2.4, 2.8], [2.5, 2.5, 2.8, .7, 2.5, 2.9], [-2.3, 2.5, 2.9, .7, 2.5, 2.9], [-3.2, 2.38, 3.2, 1.16, 2.4, 2.7], [-3.8, 2.14, 3.4, 1.58, 2.4, 2.6], [-4.4, 1.76, 3.43, 1.98, 2.3], [-4.95, 1.38, 3.42, 2.32, 2.2], [-5.7, 1.08, 3.41, 2.46, 2.1], [-7.1, .88, 3.38, 2.58, 2.1], [-9.4, .68, 3.34, 2.72, 2.1], [-10.6, .58, 3.32, 2.8, 2.1], [-11.7, .42, 3.26, 2.84, 2.1], [-12.3, .16, 3.16, 2.96, 2]]);
  hull(b, fr, M); skin(b, fr, 5.5, -11, PI + .42, TAU - .42, BEL, { d: .008 });
  /* glazed nose: windscreens, chin panes, sliding side windows; portholes and door */
  skin(b, fr, 5.02, 4.36, HP - .36, HP + .36, SENS, { d: .014 }); for (const s of [1, -1]) glass(b, fr, s, [[5.04, HP - .42], [4.34, HP - .42], [4.34, ang(fr, 4.34, 2.1)], [5.0, ang(fr, 5.0, 1.72)]]);
  pane(b, fr, [[4.94, 1.62], [4.26, 2.2], [3.86, 2.24], [3.9, 1.58]]); pane(b, fr, [[5.5, 1.2], [5.42, 1.6], [5.0, 1.62], [5.04, 1.16]]); pane(b, fr, [[4.9, 1.16], [4.86, 1.5], [4.5, 1.5], [4.52, 1.14]]); for (const z of [2.72, 1.13, .19, -.51, -1.5]) port(b, fr, z, 1.84, .19, ash ? M2 : M2);
  for (const z of [3.3, 2.15, -2.45, -5.1, -7.4, -9.6]) { seam(b, fr, z, -.6, 1.2); seam(b, fr, z, PI - 1.2, PI + .6); } skin(b, fr, -2.6, -4.9, -HP - .014, -HP + .014, INK, { d: .014 });
  if (ash) {
    /* what is left of the airline's blue line, then the borrowed panels */
    belt(b, fr, [[4.9, 1.36, .1], [3.9, 1.4, .3], [.7, 1.4, .32], [-2.4, 1.5, .3]], .3, BLU, .012); belt(b, fr, [[-3.4, 2.4, .26], [-5.6, 2.9, .22], [-8.0, 2.98, .18]], .2, BLU, .012);
    pane(b, fr, [[1.9, .96], [1.9, 2.5], [.75, 2.52], [.75, .96]], RUST, .02, [1]); pane(b, fr, [[-.9, 1.5], [-.9, 2.66], [-2.3, 2.7], [-2.3, 1.5]], OCH, .02, [1]); pane(b, fr, [[3.5, 1.0], [3.45, 2.3], [2.3, 2.3], [2.3, 1.0]], GREY, .02, [-1]); pane(b, fr, [[.6, 1.66], [.6, 2.6], [-1.9, 2.66], [-1.9, 1.66]], PRIM, .02, [-1]);
    skin(b, fr, -2.6, -4.6, -.5, 1.0, GR, { d: .016 }); skin(b, fr, -5.3, -6.9, 0, PI, PRIM, { d: .016 }); skin(b, fr, -8.6, -9.7, -.8, PI + .8, OCH, { d: .016 }); skin(b, fr, 4.1, 2.9, HP - .8, HP + .3, RUST, { d: .016 }); let i = 40; for (const [z, a, l, w] of [[2.0, .1, .5, .3], [-1.2, 3.2, .5, .3], [-3.6, 2.2, .6, .4], [-6.0, -.2, .5, .6], [-10.2, 1, .4, .8]]) blot(b, fr, z, a, l, w, RUST, i++, .026);
  } else { let i = 20; for (const [z, a, l, w] of [[2.9, 3.05, .8, .45], [3.0, .8, .9, .55], [.9, .1, .9, .34], [1.4, 2.7, 1.2, .5], [-1.2, .75, 1.1, .6], [-1.5, 3.0, 1.0, .42], [-3.9, .7, 1.0, .75], [-4.4, 2.6, 1.1, .7], [-6.6, 1.4, .8, 1.5], [-9.2, 1.7, .8, 1.5]]) blot(b, fr, z, a, l, w, GR, i++, .016); }
  /* engine deck, gearbox house and the exhausts either side of it */
  const D = ash ? GREY : M, Ek = [ash ? OCH : GR, ash ? M : GR]; cowl(b, [[2.0, 1.5, 2.6, 3.62, 3], [1.3, 1.6, 2.6, 3.82, 3.2], [.2, 1.6, 2.6, 4.0, 3.2], [-.9, 1.5, 2.7, 4.02, 3.2], [-1.7, 1.3, 2.8, 3.96, 3], [-2.4, 1.0, 2.9, 3.62, 2.8], [-3.4, .7, 3.0, 3.44, 2.6]], 0, D);
  b.sym(s => {
    const X = s * .44, Y = 3.16, E = Ek[s > 0 ? 0 : 1]; lat(b, [[.3, 2.86], [.38, 2.8], [.41, 2.4], [.42, 1.6], [.36, 1.0]], X, Y, 0, E, { seg: 20, crease: .8 }); lat(b, [[.001, .36], [.18, .32], [.3, .2], [.34, .04], [.3, -.08], [.16, -.12], [.16, -.26]], X, Y, 3.1, ash ? 'd' : M2, { seg: 20, crease: .8 });
    lat(b, [[.4, 0], [.44, .02], [.44, .34], [.38, .36], [.34, .2], [.001, .1]].map(([r, t]) => [r, t * s]), s * .72, 3.22, .66, FAN, { axis: 'x', seg: 18, crease: .6 }); b.box(.02, .7, 1.5, s * .815, 3.2, -.55, SOOT, F0); b.box(.04, .34, .3, s * .62, 3.75, -1.55, HOLE, F0);
    /* drum tanks, straps, struts and wheels */
    b.loft(spl([[2.0, .1, 1.0, 1.24, 2], [1.86, .36, .84, 1.4, 2.4], [1.5, .52, .76, 1.5, 2.8], [-.6, .52, .76, 1.5, 2.8], [-.95, .36, .84, 1.42, 2.4], [-1.1, .1, 1.02, 1.26, 2]], 2).map(([z, w, u, t, e]) => ({ at: z, pts: S.sup(w * 1.3, t - u, e, (t + u) / 2, s * (1.16 + w * .55), 16) })), 0, 0, 0, ash ? (s > 0 ? GREY : M) : M2, { crease: 1 }); for (const z of [1.2, .2]) b.box(.05, .8, .07, s * 1.795, 1.13, z, 'd', F0);
    wheel(b, s * 2.25, .43, -1.28, .43, .3); bar(b, [s * 1.0, .82, -1.28], [s * 2.1, .43, -1.28], .06, STRUT, 8); bar(b, [s * 1.18, 2.3, -.9], [s * 2.08, .48, -1.25], .07, STRUT, 8); bar(b, [s * 1.0, .8, -.2], [s * 2.06, .44, -1.2], .045, STRUT, 6);
    wheel(b, s * .17, .3, 3.02, .3, .16); foil(b, [{ x: s * .2, y: 3.06, z: -9.95, c: .78, t: .12 }, { x: s * 1.85, y: 3.06, z: -10.05, c: .66, t: .11 }], ash && s > 0 ? PRIM : M); b.box(.03, .05, .1, s * 1.24, 2.1, 3.3, s > 0 ? RED : GRN, F0);
    bar(b, [s * .2, 2.84, -10.2], [0, 1.98, -10.95], .025, STRUT, 5); b.box(.05, .3, .2, s * 1.0, 2.55, 4.1, 'd', { ry: s * .5, bevel: .02 });
  });
  bar(b, [0, .8, 2.95], [0, .3, 3.02], .06, STRUT, 8); bar(b, [-.24, .3, 3.02], [.24, .3, 3.02], .035, LEG, 6); bar(b, [0, 2.84, -10.95], [0, 1.96, -10.98], .025, STRUT, 5); b.box(.12, .05, .2, 0, 1.96, -10.96, 'd', F0);
  skin(b, fr, -7.3, -8.3, -.4, PI + .4, 't', { d: .02 }); b.box(1.0, .05, 1.2, 0, 4.04, -.95, 't', { bevel: .02 }); b.box(.34, .2, .5, 0, 2.6, -8.7, M2, { bevel: .05 }); b.box(.03, .22, .24, 0, 3.5, -5.6, M2, F0); bar(b, [-.5, 1.2, 5.4], [-.5, 1.2, 6.5], .025, 'm', 5);
  const V = [[2.86, -10.9, 1.25, .16], [3.3, -11.35, 1.1, .16], [4.55, -12.3, .82, .16], [4.8, -12.55, .6, .15]].map(([y, z, c, t]) => ({ y, x: 0, z, c, t })); fin(b, V, ash ? RUST : M); if (!ash) fin(b, V.slice(1, 3).map(q => ({ ...q, t: q.t + .014 })), 't', { r: [.1, .5] }); b.cyl(.15, .42, .22, 4.6, -12.73, M2, { rz: HP, seg: 12 });
  rail(b, [[.6, 3.1, -3], [.7, 3.6, -3.6], [.2, 3.45, -9.4]], .013, 'k', 4); for (const z of [1.4, -.6]) b.box(.18, .14, .2, 0, .62, z, 'k', { bevel: .02 });
  const st = [[.2, 1, 0, .14], [.6, 1, 0, .12], [.95, 1, 0, .1], [.96, 1, 0, .1], [1, .9, 0, .09]]; blades(b, 'rotor', 0, 4.56, 0, 10.65, 5, .56, st, { root: [[.05, .4, 0, .5], [.1, .4, 0, .5], [.15, .6, 0, .24]], hub: .36, mast: .62, droop: .017, col: ash ? A(0x6d6f6a, .2, .65) : A(0x2a2d2e, .3, .6), tip: ash ? A(0x8d3a22, .1, .7) : A(0xc7a53c, .1, .6) }); b.cyl(.22, .16, 0, 4.86, 0, LEG, { seg: 12 });
  tailBlades(b, .5, 4.6, -12.73, 1.955, 3, .3, 1); done(b, .6, 5.6);
}

Object.assign(HELI, {
  c_stallion: stallion,
  b_chinook(b) { chinook(b, { col: A(0x4a5340, .1, .66), col2: A(0x3a4233, .1, .7), tip: A(0xc9a83e, .1, .6) }); b.meta.hook = [0, .7 * K, 0]; grow(b, K, .07); },
  r_halo(b) { halo(b); },
  m_halo(b) { halo(b, 1); },
  k_mi17(b) { hip(b); },
  a_mi17(b) { hip(b, 1); },
});
