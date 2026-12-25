import * as THREE from 'three';
import { toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js';
import { surf } from '../kit.js';
import { HP, PI, TAU, mkRng } from '../util.js';
import { chunk, bx, rod, S2 } from '../units/east_kit.js';
import { staff } from '../units/flags.js';
import { carry } from './guns.js';

/* The capturable heavy battery: a battleship's turret set up ashore, old and brought back into service.
   Turret after the triple 28 cm SK C/34 of the Gneisenau that stands at Austratt in Norway (10.2 m barbette, guns 2.75 m
   apart and 15.4 m long, 10.5 m rangefinder across the back), written in metres and drawn at K. Concrete after the gun
   blocks of battery 30 at Sevastopol and the 16-inch batteries at the Golden Gate.
   Parts: turret (yaw) > gun0..2 (elevation about the trunnions, gun0 on the left seen from behind) > tube0..2 (recoil along z).
   Only while somebody holds it: flag and mark (his colours, on the turret), lamps. */
const K = .64, UP = 1.98, TY = 1.5, TZ = 1.45, MZ = 11.5, BORE = 2.75;
const HULL = 0x5f665d, ROOF = 0x7d8276, TUBE = 0x565b5a, WORN = 0x4b5049, SOOT = 0x1f2021, RUST = 0x7d4a2b, RUST2 = 0x5f3b27, STEEL = 0x43474a;
const CON = [0x8b8578, 0x837e72, 0x918b7e, 0x7e796e], WET = 0x57534a, SALT = 0xb9b3a4, MOSS = 0x565c3c, SOIL = 0x6b5c45;
surf([HULL, ROOF, WORN, STEEL], 'steel'); surf([...CON, WET], 'concrete');
const F0 = { bevel: 0 }, NB = { bevel: 0, rough: .95 };

/* flat polygons, corners counter-clockwise seen from outside */
function faces(b, polys, col, o) {
  const pos = []; for (const p of polys) for (let i = 2; i < p.length; i++) pos.push(...p[0], ...p[i - 1], ...p[i]);
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.computeVertexNormals(); b._add(g, col, 0, 0, 0, 1, 1, 1, o);
}

/* sheet of nu x nv patches, P(u, v) with both 0..1, u to the right and v up seen from outside. tint(u, v, p) gives layers of
   weathering as [colour, amount], mixed into the paint corner by corner */
const C0 = new THREE.Color(), lin = new Map(), rgb = h => { if (!lin.has(h)) { C0.setHex(h); lin.set(h, [C0.r, C0.g, C0.b]); } return lin.get(h); };
function skin(b, nu, nv, P, col, tint, o = {}) {
  const pos = [], uv = []; for (let i = 0; i < nu; i++) for (let j = 0; j < nv; j++) for (const [a, c] of [[0, 0], [1, 0], [1, 1], [0, 0], [1, 1], [0, 1]]) { const u = (i + a) / nu, v = (j + c) / nv; pos.push(...P(u, v)); uv.push([u, v]); }
  let g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g = toCreasedNormals(g, o.crease ?? .5); b._add(g, col, 0, 0, 0, 1, 1, 1, o);
  const c = b.parts.get(b.cur).at(-1).attributes.color, base = rgb(col); uv.forEach(([u, v], i) => { const q = [0, 1, 2].map(k => c.array[i * 3 + k] / base[k]), m = [...base]; for (const [h, t] of tint(u, v, [pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]])) { const w = rgb(h), a = Math.min(1, Math.max(0, t)); for (let k = 0; k < 3; k++) m[k] += (w[k] - m[k]) * a; } for (let k = 0; k < 3; k++) c.array[i * 3 + k] = Math.min(1, m[k] * q[k]); });
}
/* smooth noise along a line, 0..1 */
const h1 = i => { const q = Math.sin(i * 127.1 + 311.7) * 43758.5453; return q - Math.floor(q); }, n1 = x => { const i = Math.floor(x), f = x - i, e = f * f * (3 - 2 * f); return h1(i) + (h1(i + 1) - h1(i)) * e; }, ss = (a, c, x) => { const t = Math.min(1, Math.max(0, (x - a) / (c - a))); return t * t * (3 - 2 * t); };

/* ---- the turret, metres, ring at y = 0 ---- */
const PLAN = [[3.75, 4.9], [4.95, 1.6], [4.95, -3.4], [3.9, -7.2], [-3.9, -7.2], [-4.95, -3.4], [-4.95, 1.6], [-3.75, 4.9]];
/* the plan with its sides moved in: off = [front quarter, side, rear quarter, back, front] */
function inset(off) {
  const o = [off[0], off[1], off[2], off[3], off[2], off[1], off[0], off[4]], n = PLAN.length, L = PLAN.map((p, i) => { const q = PLAN[(i + 1) % n], dx = q[0] - p[0], dz = q[1] - p[1], l = Math.hypot(dx, dz), nx = dz / l, nz = -dx / l; return { p: [p[0] + nx * o[i], p[1] + nz * o[i]], d: [dx / l, dz / l] }; });
  return L.map((b, i) => { const a = L[(i + n - 1) % n], c = a.d[0] * b.d[1] - a.d[1] * b.d[0], t = ((b.p[0] - a.p[0]) * b.d[1] - (b.p[1] - a.p[1]) * b.d[0]) / c; return [a.p[0] + a.d[0] * t, a.p[1] + a.d[1] * t]; });
}
const LV = [[0, PLAN], [2.1, inset([.3, .2, .22, .2, .72])], [3.1, inset([1.35, 1.15, 1.05, .95, 3.1])]];
const V = (l, i) => [LV[l][1][i][0], LV[l][0], LV[l][1][i][1]], mix = (a, c, t) => a.map((v, k) => v + (c[k] - v) * t), cutZ = (a, c, z) => mix(a, c, (z - a[2]) / (c[2] - a[2]));

function turret(b) {
  b.part('turret', [0, 0, 0]);
  const R = mkRng(28), ZC = 2.3, SL = .6, cut = [cutZ(V(0, 0), V(0, 1), ZC), cutZ(V(1, 0), V(1, 1), ZC), cutZ(V(1, 0), V(2, 0), ZC)], m = p => [-p[0], p[1], p[2]], topY = cut[2][1], zf = y => 4.9 - .72 * y / 2.1;
  /* house: one hull behind the gun ports, the thick front plate in four pieces before it */
  chunk(b, [...cut, ...cut.map(m), ...[1, 2, 3, 4, 5, 6].flatMap(i => [V(0, i), V(1, i)]), ...LV[2][1].map((_, i) => V(2, i))], HULL, .05);
  S2(s => { const f = p => [s * p[0], p[1], p[2]], x = BORE + SL; chunk(b, [...cut, V(0, 0), V(1, 0), [x, 0, ZC], [x, 0, 4.9], [x, 2.1, zf(2.1)], [x, topY, ZC]].map(f), HULL, .05); });
  S2(s => chunk(b, [SL, BORE - SL].flatMap(x => [[s * x, 0, ZC], [s * x, 0, 4.9], [s * x, 2.1, zf(2.1)], [s * x, topY, ZC]]), HULL, .05));
  for (const x of [-BORE, 0, BORE]) { chunk(b, [-SL, SL].flatMap(q => [[x + q, 0, ZC], [x + q, 0, 4.88], [x + q, .6, zf(.6) - .02], [x + q, .6, ZC]]), WORN, .03); b.box(SL * 2, topY - .6, .04, x, (topY + .6) / 2, ZC + .02, 'k', F0); }
  /* skirt over the ring */
  b.loft([-.14, .02].map(y => ({ at: y, pts: LV[0][1].map(p => [p[0] * .95, p[1] * .95]) })), 0, 0, 0, 'k', { axis: 'y', crease: .3 });

  /* roof plates laid on the house, joints open between them */
  const top = inset([1.47, 1.27, 1.17, 1.07, 3.25]), wAt = z => { for (let i = 0; i < 3; i++) { const p = top[i], q = top[i + 1]; if (z <= p[1] && z >= q[1]) return p[0] + (q[0] - p[0]) * (z - p[1]) / (q[1] - p[1]); } return z > 0 ? top[0][0] : top[3][0]; };
  const zs = top.slice(0, 4).map(p => p[1]);
  for (const [z1, z0, y] of [[zs[0], -.62, .07], [-.68, -3.3, .06], [-3.36, zs[3], .07]]) {
    const pz = [z1, ...zs.filter(z => z < z1 - .01 && z > z0 + .01), z0]; chunk(b, pz.flatMap(z => [-1, 1].flatMap(s => [[s * wAt(z), 3.08, z], [s * wAt(z), 3.1 + y, z]])), ROOF, .025);
    skin(b, 10, 3, (u, v) => { const z = z1 + (z0 - z1) * v - .03 * (1 - 2 * v), x = (.985 - 1.97 * u) * wAt(z); return [-x, 3.112 + y, z]; }, ROOF, (u, v, p) => [[0x9a9d90, .5 * ss(.45, .8, n1(p[0] * 1.3 + p[2] * .9 + 40))], [RUST2, .75 * ss(.6, .85, n1(p[0] * 2.1 - p[2] * 1.7 + 9)) * ss(.25, .5, Math.abs(v - .5) + .5 * Math.abs(u - .5))], [HULL, .5 * ss(.55, .9, n1(p[2] * 2.3 + p[0] * .4))]]);
    for (const z of [z1 - .16, z0 + .16]) for (let x = -3.3; x <= 3.31; x += .6) if (Math.abs(x) < wAt(z) - .15) b.box(.11, .05, .11, x, 3.12 + y, z, WORN, { bevel: 0, ry: .4 });
  }

  /* walls: a frame on each side, s along it, t up from the ring to the knuckle, n out */
  const wall = i => { const A = V(0, i), B = V(0, (i + 1) % 8), C = V(1, i), D = V(1, (i + 1) % 8), dx = B[0] - A[0], dz = B[2] - A[2], l = Math.hypot(dx, dz); return { l, a: Math.atan2(-dz, dx), P: (s, t, n) => { const p = mix(mix(A, B, s), mix(C, D, s), t); return [p[0] - dz / l * n, p[1], p[2] + dx / l * n]; } }; };
  for (const i of [0, 1, 2, 3, 4, 5, 6]) {
    const w = wall(i), nb = Math.round(w.l / .62), nu = Math.round(w.l / .42), j = (i + 1) % 8;
    /* plates: rust weeps from the bolts and the knuckle, dirt sits at the foot */
    const weep = (x, y) => ss(.56, .8, n1(x * 2.6 + i * 31)) * (1 - ss(.1, .5 + 1.5 * n1(x * 2.6 + i * 31 + 500), y));
    skin(b, nu, 5, (u, v) => w.P(.015 + .97 * u, .02 + .965 * v, .014), HULL, (u, v) => { const x = u * w.l, y = (1 - v) * 2.1; return [[0x7c8276, .55 * ss(.5, .85, n1(x * .7 + i * 17 + v))], [RUST, .85 * weep(x, y)], [RUST2, .7 * ss(.62, .9, n1(x * 4.1 + i * 7)) * (1 - ss(.0, .8, y))], [0x35362f, .6 * ss(1.5, 2.1, y)]]; });
    skin(b, nu, 2, (u, v) => { const p = mix(mix(V(1, i), V(1, j), .02 + .96 * u), mix(V(2, i), V(2, j), .02 + .96 * u), .03 + .93 * v), n = [Math.sin(w.a) * .012, .01, Math.cos(w.a) * .012]; return p.map((q, k) => q + n[k]); }, HULL, (u, v) => [[ROOF, .35 + .3 * v], [RUST2, .8 * ss(.6, .85, n1(u * w.l * 1.9 + i * 13)) * (.35 + .65 * v)]]);
    /* foot strap and bolts */
    { const m = w.P(.5, .065, .025); b.box(w.l, .15, .07, ...m, WORN, { ry: w.a, bevel: 0 }); }
    for (let k = 0; k < nb; k++) { const s = (k + .5) / nb, p = w.P(s, .065, .08), q = w.P(s, .945, .035); b.box(.1, .1, .07, ...p, STEEL, { ry: w.a, bevel: 0 }); b.box(.09, .09, .06, ...q, WORN, { ry: w.a, bevel: 0 }); }
  }

  /* rangefinder: armoured arms out of both sides, windows looking forward */
  S2(s => {
    const X = (x0, x1, h0, h1, c) => chunk(b, [[x0, h0], [x1, h1]].flatMap(([x, q]) => [[x, 1.75 - .5 * q, -5.1 - .62 * q], [x, 1.75 - .5 * q, -5.1 + .62 * q], [x, 1.75 + .32 * q, -5.1 - .62 * q], [x, 1.75 + .32 * q, -5.1 + .62 * q], [x, 1.75 + .55 * q, -5.1 - .34 * q], [x, 1.75 + .55 * q, -5.1 + .34 * q]].map(p => [s * p[0], p[1], p[2]])), c, .04);
    X(3.9, 4.95, 1.5, 1.2, HULL); X(4.9, 6.05, 1.32, 1.18, ROOF); bx(b, .1, .86, 1.0, s * 6.08, 1.74, -5.1, WORN, .03);
    b.box(.62, .5, .05, s * 5.55, 1.8, -4.35, 'k', F0); b.box(.44, .32, .05, s * 5.55, 1.8, -4.32, 'g', F0); bx(b, .84, .08, .36, s * 5.55, 2.12, -4.24, WORN, .02); S2(q => b.box(.06, .5, .28, s * 5.55 + q * .37, 1.86, -4.26, WORN, F0));
    for (const z of [-5.55, -4.65]) for (const y of [1.45, 2.0]) b.box(.06, .1, .1, s * 6.15, y, z, STEEL, F0);
  });

  /* roof: sighting hoods over the outer guns, commander's cupola, hatches, ventilators */
  S2(s => { chunk(b, [[-.42, -.6], [.42, -.6], [.42, .5], [-.42, .5]].flatMap(([x, z]) => [[s * 2.7 + x, 3.12, .1 + z], [s * 2.7 + x * .8, 3.52, .02 + z * .72]]), HULL, .04); b.box(.5, .12, .04, s * 2.7, 3.36, .48, 'g', F0); b.box(.62, .05, .16, s * 2.7, 3.46, .5, WORN, { bevel: 0, rx: .2 }); });
  b.lathe([[.86, 0], [.86, .34], [.78, .46], [.66, .5], [.3, .58], [.001, .6]], 0, 3.14, -4.55, HULL, { axis: 'y', seg: 18, crease: .5 }); for (let i = 0; i < 7; i++) { const a = (i - 3) * .5; b.box(.26, .1, .05, Math.sin(a) * .86, 3.36, -4.55 + Math.cos(a) * .86, 'g', { ry: a, bevel: 0 }); } b.torus(.5, .03, 0, 3.72, -4.55, STEEL, { rx: HP, seg: 12 });
  for (const [x, z, a] of [[1.95, -2.1, .2], [-1.95, -2.1, -.2], [2.35, -5.0, 1.2]]) b.at(x, 3.16, z, a, () => { b.lathe([[.5, 0], [.5, .1], [.44, .15], [.001, .17]], 0, 0, 0, WORN, { axis: 'y', seg: 14, crease: .5 }); b.box(.5, .08, .14, 0, .12, -.48, STEEL, F0); b.torus(.12, .025, 0, .2, .2, STEEL, { rx: HP, seg: 8 }); });
  for (const [x, z] of [[.95, -1.0], [-.95, -1.0], [-2.5, -4.9]]) { b.cyl(.17, .3, x, 3.3, z, HULL, { seg: 10 }); b.lathe([[.36, 0], [.38, .08], [.24, .2], [.001, .24]], x, 3.42, z, HULL, { axis: 'y', seg: 12, crease: .7 }); }
  for (const [x, z] of [[2.9, -1.7], [-2.9, -1.7], [2.55, -3.9], [-2.4, -3.75]]) b.torus(.14, .035, x, 3.24, z, STEEL, { seg: 8, ry: z });
  /* new on the old: camera head, aerials and a cable run */
  b.cyl(.06, .8, -1.5, 3.5, -5.6, 'm', { seg: 6 }); bx(b, .5, .36, .42, -1.5, 4.05, -5.6, 0xb4b6ac, .05); b.cyl(.13, .05, -1.6, 4.06, -5.37, 'g', { rx: HP, seg: 10 }); b.cyl(.07, .05, -1.33, 4.06, -5.37, 'g', { rx: HP, seg: 8 });
  b.cyl(.03, 2.6, 1.35, 4.4, -5.7, 'k', { seg: 4 }); b.cyl(.08, .3, 1.35, 3.3, -5.7, 'm', { seg: 6 }); b.tube([[-1.5, 3.2, -5.6], [-1.1, 3.2, -4.0], [-1.25, 3.2, -1.8], [-1.6, 3.2, .4], [-2.4, 3.2, .3]], .05, 'k', { n: 12, seg: 4 });
  /* door in the back wall, rungs beside it, rungs up the right side */
  { const w = wall(3), D = (s, t, W, H, n, c, o) => { const p = w.P(s, t, n); b.box(W, H, .1, ...p, c, { ry: PI, bevel: .03, ...o }); }; D(.3, .47, 1.15, 1.6, .02, 'k'); D(.3, .47, 1.0, 1.46, .07, WORN); D(.3, .47, .7, .06, .14, STEEL, F0); D(.36, .47, .06, .5, .15, STEEL, F0); for (let k = 0; k < 6; k++) D(.72, .12 + k * .15, .5, .05, .12, STEEL, F0); }
  { const w = wall(1); for (let k = 0; k < 6; k++) { const p = w.P(.62, .12 + k * .15, .1); b.box(.5, .05, .06, ...p, STEEL, { ry: w.a, bevel: 0 }); } }

  /* three guns, gun0 on the left seen from behind */
  [BORE, 0, -BORE].forEach((x, i) => {
    b.part('gun' + i, [x, TY, TZ], 'turret'); const arc = Array.from({ length: 15 }, (_, k) => { const a = -1.08 + k / 14 * 1.42; return [Math.cos(a) * 1.8, Math.sin(a) * 1.8]; }), at = (r, col, o = {}) => b.lathe(r, x, TY, TZ, col, { seg: 22, crease: .45, ...o });
    b.loft([{ at: -.55, pts: [[0, 0], ...arc] }, { at: .55, pts: [[0, 0], ...arc] }], x, TY, TZ, WORN, { axis: 'x', crease: .4 });
    at([[.3, 1.5], [.57, 1.5], [.57, 2.7], [.64, 2.73], [.64, 2.98], [.56, 3.01], [.55, 4.05], [.62, 4.08], [.62, 4.32], [.5, 4.36], [.3, 4.36]], HULL); for (let k = 0; k < 10; k++) { const a = k * TAU / 10; b.box(.09, .09, .06, x + Math.cos(a) * .55, TY + Math.sin(a) * .55, TZ + 4.35, STEEL, { bevel: 0, rz: a }); }
    b.part('tube' + i, [x, TY, TZ], 'gun' + i);
    at([[.2, 2.4], [.475, 2.4], [.475, 6.0], [.45, 6.06], [.44, 8.2], [.41, 8.28], [.36, 10.35]], TUBE, { metal: .35, rough: .6 });
    at([[.36, 10.35], [.335, 11.2]], 0x34373a, { rough: .9 }); at([[.335, 11.2], [.35, 11.24], [.35, MZ - .03], [.33, MZ], [.2, MZ], [.19, MZ - .5], [.001, MZ - .5]], SOOT, { rough: .95 }); b.cyl(.195, .02, x, TY, TZ + MZ - .3, 'k', { rx: HP, seg: 14 });
    /* the old paint has gone where the jackets meet */
    for (const [z, r, w] of [[6.0, .477, .05], [8.22, .443, .05]]) at([[r, z - w], [r + .012, z - w], [r + .012, z], [r - .02, z]], 0x46382e, { rough: .9 });
  });
  b.part('body');
}

/* ---- the concrete, game metres ---- */
/* section of the ring [radius, height] from the foot in the soil to the lip of the well */
const RING = [[6.95, -.5], [6.62, -.1], [6.3, .16], [5.98, .33], [5.45, .41], [5.0, .47], [4.95, .62], [4.92, .82], [4.89, 1.03], [4.8, 1.13], [4.42, 1.17], [4.03, 1.2], [3.99, 1.36], [3.96, 1.58], [3.89, 1.67], [3.74, 1.69]];
const on = (a, r, y) => [Math.sin(a) * r, y, Math.cos(a) * r];
function concrete(b) {
  const R = mkRng(305), N = 12, W = TAU / N, foot = a => .13 * Math.sin(a * 3 + 1) + .1 * Math.sin(a * 7 + 2) + .07 * Math.sin(a * 13), M = RING.length - 1;
  for (let i = 0; i < N; i++) {
    const a0 = i * W + .004, sink = (R() - .5) * .05, col = CON[(i * 7 + 3) % 4];
    skin(b, 7, M, (u, v) => { const [r, y] = RING[Math.round(v * M)], a = a0 + (W - .008) * u; return on(a, r + foot(a) * ss(5.0, 6.3, r), y + (y > .3 ? sink : 0)); }, col, (u, v, p) => {
      const a = a0 + W * u, r = Math.hypot(p[0], p[2]), y = p[1], q = a * 15, low = r > 4.88, d = low ? 1.15 - y : 1.69 - y, wall = low ? ss(5.02, 4.94, r) : ss(4.06, 3.99, r), top = 1 - wall, near = low ? ss(5.6, 5.0, r) : ss(4.5, 4.05, r), back = .5 - .5 * Math.cos(a - .3);
      const joint = ss(.12, 0, Math.min(u, 1 - u));
      return [[SALT, .5 * ss(.5, .85, n1(a * 6 + 90)) * (wall * .8 + top * .35)], [WET, wall * (.35 + .5 * ss(.45, .75, n1(q))) * ss(.0, .25, d) * (1 - .5 * ss(.3, .6, d) * h1(Math.round(q)))], [WET, .7 * near * top * (.4 + .6 * n1(q * .6 + 7))], [RUST, .55 * wall * ss(.72, .9, n1(q * 1.3 + 50))], [MOSS, .75 * back * (low ? 1 : .5) * near * top * ss(.35, .7, n1(q * .5 + 20))], [WET, .45 * joint], [SOIL, .85 * ss(.36, .02, y) * (.6 + .4 * n1(q * .8 + 3))]];
    }, { rough: .95, crease: .5 });
  }
  b.lathe([[6.3, -.4], [5.9, .08], [4.88, .3], [4.78, .98], [3.96, 1.08], [3.86, 1.5]], 0, 0, 0, 0x26251f, { axis: 'y', seg: 36, rough: 1 }); b.lathe([[3.76, 1.69], [3.72, 1.1]], 0, 0, 0, CON[3], { axis: 'y', seg: 36, rough: 1 });
  /* a corner shot away long ago, its reinforcement bare */
  b.at(0, 0, 0, -1.72, () => { chunk(b, [[-.5, 1.28, 4.35], [.46, 1.27, 4.3], [.6, 1.12, 4.92], [-.42, 1.05, 4.96], [-.3, .72, 4.97], [.36, .66, 4.98], [0, .9, 4.4]], WET, .03, { rough: 1 }); for (const x of [-.24, -.04, .17]) b.tube([[x, .95, 4.8], [x + .03, 1.12, 5.05], [x + .08, 1.1 + x * .3, 5.28]], .018, RUST, { n: 3, seg: 4 }); for (const [x, z, k] of [[-.3, 5.3, .2], [.1, 5.45, .13], [.42, 5.22, .16]]) b.box(k * 1.3, k * .8, k, x, .47 + k * .3, z, CON[1], { ry: x * 5, rx: .3, bevel: k * .2 }); });
  /* well, and the steel barbette standing in it */
  b.lathe([[3.72, 1.2], [3.3, 1.2]], 0, 0, 0, 'k', { axis: 'y', seg: 36 });
  b.lathe([[3.5, 1.1], [3.5, 1.78], [3.56, 1.8], [3.56, 1.95], [3.4, 1.97], [2.6, 1.97]], 0, 0, 0, WORN, { axis: 'y', seg: 48, crease: .4 }); b.lathe([[3.512, 1.24], [3.512, 1.4]], 0, 0, 0, RUST2, { axis: 'y', seg: 48, rough: .95 });
  for (let i = 0; i < 36; i++) { const a = i / 36 * TAU; b.box(.09, .09, .06, ...on(a, 3.57, 1.875), STEEL, { ry: a, bevel: 0 }); }
}

/* magazine entrance: a head-house let into the ring, splinter walls either side, steel doors */
function portal(b) {
  const C = CON[2], D = CON[1], half = [[1.52, -.3, 6.62], [1.3, 1.38, 6.56], [1.05, 1.66, 6.4], [1.52, -.3, 4.5], [1.3, 1.5, 4.5], [1.05, 1.78, 4.5]]; chunk(b, half.flatMap(p => [p, [-p[0], p[1], p[2]]]), C, .06, { rough: .95 });
  chunk(b, [[1.12, 1.5, 6.4], [1.12, 1.68, 6.4], [1.06, 1.5, 6.98], [1.06, 1.6, 6.98]].flatMap(p => [p, [-p[0], p[1], p[2]]]), D, .04, { rough: .95 });
  skin(b, 9, 4, (u, v) => { const x = (u - .5) * (2.84 - .42 * v); return [x, .02 + 1.36 * v, 6.632 - .05 * v]; }, C, (u, v) => [[WET, .75 * ss(.4, .75, n1(u * 11 + 5)) * ss(.0, .35, v)], [SALT, .5 * ss(.6, .85, n1(u * 7 + 60))], [SOIL, .8 * ss(.25, 0, v)]], { rough: .95 });
  S2(s => chunk(b, [[s * 1.02, -.3, 6.4], [s * 1.02, 1.36, 6.4], [s * 1.3, 1.36, 6.4], [s * 1.3, -.3, 6.4], [s * 1.5, -.3, 7.75], [s * 1.5, .3, 7.75], [s * 1.78, .3, 7.68], [s * 1.78, -.3, 7.68], [s * 1.4, .66, 7.5], [s * 1.66, .66, 7.44]], D, .04, { rough: .95 }));
  chunk(b, [[-1.02, -.3, 6.5], [1.02, -.3, 6.5], [-1.02, .1, 6.5], [1.02, .1, 6.5], [-1.4, -.3, 7.8], [1.4, -.3, 7.8], [-1.36, .02, 7.6], [1.36, .02, 7.6]], WET, .02, { rough: .95 });
  b.box(1.66, 1.4, .06, 0, .78, 6.62, 'k', F0); S2(s => { bx(b, .14, 1.44, .16, s * .84, .78, 6.66, STEEL, .02); bx(b, .74, 1.3, .1, s * .385, .76, 6.68, WORN, .025); for (const y of [.42, 1.12]) b.box(.62, .09, .05, s * .42, y, 6.75, STEEL, F0); faces(b, [[[s * .5 - .06, 1.08, 6.737], [s * .5 + .06, 1.08, 6.737], [s * .5 + .02, .2, 6.737], [s * .5 - .03, .2, 6.737]].reverse()].map(p => p.reverse()), RUST); }); bx(b, 1.86, .14, .18, 0, 1.53, 6.67, STEEL, .02);
  b.torus(.13, .025, .2, .8, 6.78, STEEL, { seg: 10 }); b.cyl(.025, .1, .2, .8, 6.74, STEEL, { rx: HP, seg: 5 }); 
  /* trolley on its rails, a shell on it */
  S2(s => b.box(.05, .05, 1.7, s * .24, .07, 7.35, RUST2, F0)); for (let k = 0; k < 4; k++) b.box(.72, .04, .1, 0, .045, 6.8 + k * .4, 0x4b3f33, F0);
  b.at(0, .06, 7.3, 0, () => { bx(b, .5, .09, .95, 0, .24, 0, WORN, .015); for (const z of [-.3, .3]) S2(s => b.cyl(.1, .05, s * .24, .1, z, 'k', { rz: HP, seg: 10 })); for (const z of [-.28, .22]) b.box(.36, .08, .06, 0, .31, z, 0x5d4a35, F0); shell(b, 0, .43, -.5, [HP, 0, 0]); });
}
/* 28 cm shell standing on its base at the given spot, .96 long */
const SHELL = 0x5b6664; function shell(b, x, y, z, r = 0) {
  b.at(x, y, z, r, () => { const L = (p, c, o) => b.lathe(p, 0, 0, 0, c, { axis: 'y', seg: 12, crease: .5, ...o }); L([[.001, 0], [.115, 0], [.115, .56], [.1, .7], [.062, .85], [.02, .94], [.001, .95]], SHELL, { rough: .55, metal: .2 }); L([[.12, .06], [.123, .06], [.123, .12], [.12, .12]], 0xa8743c, { metal: .7, rough: .4 }); L([[.119, .47], [.119, .53]], 0xc9a63a); });
}
/* fire-control post: a round pillbox with a vision slit, an armoured cupola and today's sensors on top */
function post(b) {
  const C = CON[2], n = 22; b.at(0, 0, 5.5, 0, () => {
    b.lathe([[1.16, -.5], [1.12, 1.02], [1.05, 1.08], [.9, 1.08]], 0, 0, 0, C, { axis: 'y', seg: n, crease: .5, rough: .95 }); b.lathe([[1.0, 1.0], [1.0, 1.34]], 0, 0, 0, 'k', { axis: 'y', seg: n });
    for (let i = 0; i < 6; i++) { const a = PI + (i - 2.5) * .5; b.box(.52, .32, .16, Math.sin(a) * .98, 1.2, Math.cos(a) * .98, C, { ry: a, bevel: 0 }); } for (const a of [-1.0, -.34, .34, 1.0]) b.box(.09, .3, .14, Math.sin(a) * 1.0, 1.2, Math.cos(a) * 1.0, WORN, { ry: a, bevel: 0 });
    b.lathe([[.9, 1.32], [1.26, 1.32], [1.28, 1.38], [1.24, 1.52], [1.1, 1.6], [.5, 1.64], [.001, 1.64]], 0, 0, 0, C, { axis: 'y', seg: n, crease: .5, rough: .95 });
    b.lathe([[.5, 1.6], [.5, 1.8], [.44, 1.92], [.26, 2.0], [.001, 2.02]], 0, 0, .05, WORN, { axis: 'y', seg: 16, crease: .6 }); for (const a of [-.9, 0, .9]) b.box(.18, .07, .04, Math.sin(a) * .5, 1.76, .05 + Math.cos(a) * .5, 'g', { ry: a, bevel: 0 });
    b.cyl(.045, .8, -.72, 1.95, -.3, 'm', { seg: 6 }); b.sph(.17, -.72, 2.38, -.3, 0xb4b6ac, { seg: 12 }); b.cyl(.09, .04, -.72, 2.38, -.14, 'g', { rx: HP, seg: 10 }); bx(b, .42, .3, .07, .7, 1.94, -.34, 0xb4b6ac, .015, { rx: -.3 }); b.cyl(.03, .3, .7, 1.75, -.4, 'm', { seg: 5 });
  });
  for (const s of [-.16, .16]) b.tube([[s - .4, 1.35, 4.6], [s - .5, 1.3, 4.35], [s - .5, 1.36, 4.05], [s - .52, 1.76, 3.88], [s - .5, 1.72, 3.66]], .035, 'k', { n: 10, seg: 5 });
}
/* ready rack: shells standing in a steel frame, a cover drawn over half of them */
function rack(b) {
  b.at(0, .47, 5.45, 0, () => {
    b.box(2.5, .07, .5, 0, .06, 0, WORN, F0); for (const y of [.36, .68]) S2(s => b.box(2.5, .05, .04, 0, y, s * .23, STEEL, F0)); for (const x of [-1.23, -.4, .43, 1.23]) S2(s => b.box(.06, .8, .06, x, .42, s * .23, STEEL, F0));
    for (let i = 0; i < 8; i++) if (i !== 2) shell(b, -1.04 + i * .29, .1, 0);
    b.loft([.36, .62, .9, 1.16, 1.3].map((x, i) => ({ at: x, pts: [[-.34 - (i & 1) * .05, .34], [-.29, .98], [0, 1.12 - (i & 1) * .04], [.29, .98], [.35 + (i & 1) * .04, .3], [.26, .3], [.22, .93], [0, 1.06], [-.22, .93], [-.27, .34]] })), 0, 0, 0, 0x5a5c43, { axis: 'x', crease: .8, surf: 'fabric', rough: 1 });
  });
}
/* ammunition hoist: hatch down to the shell room, davit over it with a shell on the hook */
function hoist(b) {
  b.at(0, .47, 5.45, 0, () => {
    bx(b, 1.3, .14, .95, 0, .06, 0, WORN, .03); b.box(1.04, .03, .7, 0, .14, 0, 'k', F0); bx(b, 1.16, .07, .84, 0, .5, -.68, STEEL, .02, { rx: -1.15 }); for (const x of [-.38, .38]) b.box(.08, .04, .7, x, .53, -.63, WORN, { bevel: 0, rx: -1.15 });
    b.cyl(.13, .12, .86, .1, 0, STEEL, { seg: 10 }); b.cyl(.075, 1.22, .86, .7, 0, 0x9a7a2c, { seg: 8 }); b.box(1.1, .11, .09, .38, 1.3, 0, 0x9a7a2c, F0); b.box(.5, .06, .06, .66, 1.1, 0, 0x9a7a2c, { bevel: 0, rz: -.75 }); b.box(.14, .18, .14, 0, 1.2, 0, STEEL, F0); b.cyl(.012, .16, 0, 1.06, 0, 'k', { seg: 4 }); shell(b, 0, .02, 0); b.box(.2, .24, .16, .86, .75, .13, STEEL, F0);
  });
}
/* the way up at the back: steps with a rail, and the magazine's ventilators */
function back(b) {
  for (let i = 0; i < 5; i++) b.box(1.1, .2 + i * .22, .34, 0, (.2 + i * .22) / 2 + .02, 6.42 - i * .32, CON[i & 1], NB); S2(s => { const Q = [[s * .52, .1, 6.5], [s * .52, 1.0, 6.5], [s * .52, 1.95, 5.05], [s * .52, 1.95, 4.5], [s * .52, 1.15, 4.5]]; for (let i = 1; i < Q.length; i++) rod(b, Q[i - 1], Q[i], .06, .06, STEEL); rod(b, [s * .52, 1.0, 5.2], [s * .52, 1.84, 5.2], .05, .05, STEEL); });
}
const vent = b => { b.cyl(.2, .6, 0, .72, 5.5, WORN, { seg: 12 }); b.lathe([[.36, 0], [.38, .1], [.26, .24], [.001, .28]], 0, .98, 5.5, WORN, { axis: 'y', seg: 14, crease: .7 }); b.cyl(.28, .1, 0, .5, 5.5, STEEL, { seg: 12 }); };

export function battery(b) {
  concrete(b); for (const [a, f] of [[-.62, portal], [.66, post], [1.62, rack], [-2.35, hoist], [2.85, back], [2.3, vent], [-2.86, vent]]) b.at(0, 0, 0, a, () => f(b));
  carry(b, turret, K, [0, UP, 0], ['turret', 'gun0', 'tube0', 'gun1', 'tube1', 'gun2', 'tube2']);

  /* a band over the turret in the holder's colour, and his flag at the back of the roof */
  b.part('mark', [0, UP, 0], 'turret'); const q = [V(0, 1), V(1, 1), V(2, 1)], z = [-1.55, -2.45], half = [[q[0][0] + .06, .42], [q[1][0] + .06, 2.1], [q[2][0] + .03, 3.12], [0, 3.2]], P = (p, s, Z) => [s * p[0] * K, UP + p[1] * K, Z * K], L = [];
  for (let i = 0; i < 3; i++) for (const s of [1, -1]) { const f = [P(half[i], s, z[0]), P(half[i], s, z[1]), P(half[i + 1], s, z[1]), P(half[i + 1], s, z[0])]; L.push(s > 0 ? f : f.reverse()); }
  faces(b, L, 't', { rough: .7 });
  b.part('flag', [0, UP + 3.1 * K, -6.0 * K], 'turret'); staff(b, 'usa', 0, UP + 3.1 * K, -6.0 * K, 3.1, 1.9, { r: .045, seg: 7, ball: 1, col: 's', dir: HP * 1.5 });
  /* working lights */
  const lamp = [0xffe2b0, 0, 0, 0, .9, .4]; b.part('lamps', [0, 0, 0]); b.at(0, 0, 0, -.62, () => b.box(.5, .05, .1, 0, 1.475, 6.86, lamp, F0)); b.at(0, 0, 0, .66, () => { for (const a of [-.62, 0, .62]) b.box(.3, .12, .03, Math.sin(a) * .99, 1.2, 5.5 + Math.cos(a) * .99, [0xffc26a, 0, 0, 0, .5, .4], { ry: a, bevel: 0 }); }); b.at(0, 0, 0, -2.35, () => b.box(.14, .06, .08, .5, 1.69, 5.45, lamp, F0));
  b.part('body');

  b.meta.h = 5; b.meta.barbette = UP; b.meta.gun = { y: +(UP + TY * K).toFixed(3), z: +(TZ * K).toFixed(3), reach: +(MZ * K).toFixed(3), gap: +(BORE * K).toFixed(3) };
}
