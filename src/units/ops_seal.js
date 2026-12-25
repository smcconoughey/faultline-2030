/* Combat swimmer just out of the water: camouflaged neoprene with a hood, mask on, oxygen breathing set on the chest and its
   mouthpiece in his teeth, pair of fins low on the back, blade on the shin. Shapes and sizes from Navy photographs.
   J is the posed skeleton, f the surface a load rests on. */
import * as THREE from 'three';
import { HP, TAU, lerp, sstep } from '../util.js';
import { add, sub, unit, dot, at, dirOf, aim, frame, leave, put, noise, tubeMesh, shell, skullOf, rimAt, ring, pillow, carry, cord, lin, on, cloth } from './figure.js';
import { spot, belt, strap, T4 } from './gear.js';
import { backZ } from './soldier_kit.js';

const BK = 0x131416, RUB = [0x1b1e21, 0, 0, .12, 0, .3], DULL = [0x202326, 0, 0, .05, 0, .5], STEEL = [0x7c8084, 0, 0, .85, 0, .25], NYL = 0x8a8f9a, WEB = ['sas', 'web'];
const mix = (a, b, t) => add(a, sub(b, a), t), box = (b, w, h, d, x, y, z, c, o) => b.box(w, h, d, x, y, z, c, { bevel: 0, ...o });
/* squarer behind the rifle than the others, stock in the shoulder, so that the chest set has room */
export const STANCE = { yaw: -.2, twist: -.1 }, HOLD = [[-.138, 1.29, .262], .03, .08];

/* round-cornered rows [y, width, depth, z of the back], stacked upwards */
const stack = (b, rows, x, col, e = 4, n = 16) => b.loft(rows.map(([y, w, d, z]) => ({ at: y, pts: Array.from({ length: n }, (_, i) => { const a = -(i + .5) / n * TAU, q = v => Math.sign(v) * Math.abs(v) ** (2 / e); return [x + q(Math.cos(a)) * w / 2, z + d / 2 + q(Math.sin(a)) * d / 2]; }) })), 0, 0, 0, col, { axis: 'y', crease: .75 });
/* paint and tape in the side's colour, rubbed thin at the edges */
const worn = (p, mid) => (mid ? .22 : .05) + (mid ? .42 : .24) * sstep(.3, .62, noise(p[0] * 85, p[1] * 85, p[2] * 85));
function tape(b, pts, w, off, lit = 1) {
  const P = [], N = [], I = [], m = pts.length;
  pts.forEach((q, i) => { const d = unit(sub(pts[Math.min(i + 1, m - 1)].p, pts[Math.max(i - 1, 0)].p)), s = unit([d[1] * q.n[2] - d[2] * q.n[1], d[2] * q.n[0] - d[0] * q.n[2], d[0] * q.n[1] - d[1] * q.n[0]]); for (const [k, u] of [[-.5, -.004], [-.45, off], [-.16, off], [.18, off], [.45, off], [.5, -.004]]) { P.push(add(add(q.p, s, w * k), q.n, u)); N.push(unit(add(q.n, s, k * 1.2))); } });
  for (let i = 0; i < m - 1; i++) for (let k = 0; k < 5; k++) { const A = i * 6 + k; I.push(A, A + 7, A + 1, A, A + 6, A + 7); }
  put(b, { P, N, I }, (p, n, i) => { const v = Math.min(1, lit * worn(p, i % 6 === 2 || i % 6 === 3)); return [v, v, v]; }, { mat: () => T4, rough: .92 });
}
/* narrow band round a limb */
function band(b, f, a, c, cap) {
  const d = unit(sub(c, a)), u = unit(Math.abs(d[1]) > .9 ? [d[1], -d[0], 0] : [d[2], 0, -d[0]]), v = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]], q = [];
  for (let i = 0; i <= 15; i++) { const g = i / 15 * TAU, m = add([u[0] * Math.cos(g), u[1] * Math.cos(g), u[2] * Math.cos(g)], v, Math.sin(g)), h = leave(f, mix(a, c, .5), m, cap); q.push({ p: h.p, n: m }); }
  tape(b, q, Math.hypot(...sub(c, a)), .0055);
}

/* flat pouch with a flap and one buckle */
const bag = (b, J, f, F, y, a, w, h, d, c = 0x7c818c) => carry(b, spot(J, f, F, y, a, d * .3), () => { pillow(b, w, h, d, 0, 0, 0, c, { e: 5 }); box(b, w * 1.02, h * .36, .008, 0, h * .3, d * .52, 0x2b2d32); }, WEB);
/* panel lying on a limb from a to c, `wide` radians to either side of `dir` */
function panel(b, f, a, c, dir, wide, off, hex, nu = 5, nv = 4, cap = .13) {
  const d = unit(sub(c, a)), o = unit(add(dir, d, -dot(dir, d))), s = [d[1] * o[2] - d[2] * o[1], d[2] * o[0] - d[0] * o[2], d[0] * o[1] - d[1] * o[0]], P = [], N = [], I = [], k = lin(hex);
  for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) { const g = (i / nu * 2 - 1) * wide * (j % nv ? 1 : .72), n = add([o[0] * Math.cos(g), o[1] * Math.cos(g), o[2] * Math.cos(g)], s, Math.sin(g)); P.push(add(leave(f, mix(a, c, j / nv), n, cap).p, n, j === nv || !(i % nu) ? .002 : j ? off : -.006)); N.push(unit(add(n, d, (j / nv - .5) * .5))); }
  for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) { const A = j * (nu + 1) + i; I.push(A, A + 1, A + nu + 2, A, A + nu + 2, A + nu + 1); } put(b, { P, N, I }, () => k, { rough: .36 });
}

export function bands(b, J) { for (const [n, w] of [['L', .15], ['R', .13]]) { const S = J[n]; on(b, J, 'arm' + n); band(b, J.sleeve[n], mix(S.sh, S.elbow, .69 - w), mix(S.sh, S.elbow, .69), .09); } on(b, J, 'body'); }

/* ---------------- suit ---------------- */
/* soaked up to the chest: darker and glossier there than on the shoulders. Call it with only the clothes on him */
export function soak(b) {
  if (b.meta.rig) b.meta.rig.look = .45;   /* hoses to his mouth: he turns the head less than others */
  for (const [name, list] of b.parts) for (const g of list) { const { position: P, color: C, aRough: R, uv: U } = g.attributes, y0 = b.info[name].pivot[1]; if (!R || !U) continue;
    for (let i = 0; i < P.count; i++) { if (U.getX(i) < 0) continue; const k = sstep(1.12, 1.44, P.getY(i) + y0 + .05 * noise(P.getX(i) * 22, 1, P.getZ(i) * 22)), c = lerp(.66, .86, k); R.setX(i, lerp(.3, name === 'head' ? .34 : .46, k)); C.setXYZ(i, C.getX(i) * c, C.getY(i) * c, C.getZ(i) * c); } }
}
/* glued and stitched seams, rubber on the knees, rolled tops of the boots */
export function seams(b, J) {
  const line = (f, a, c, dir, cap = .14) => { const p = []; for (let i = 0; i <= 6; i++) p.push(add(leave(f, mix(a, c, i / 6), dir, cap).p, dir, -.0035)); cord(b, p, .0055, 0x0e0f10, 3, { rough: .5 }); }, X = J.F.pelvis;
  for (const [n, s] of [['L', 1], ['R', -1]]) {
    const S = J[n], up = unit(sub(S.knee, S.ankle));
    on(b, J, 'leg' + n); line(J.leg[n], mix(S.hip, S.knee, .2), mix(S.hip, S.knee, .92), dirOf(X, s, 0, .1));
    on(b, J, 'shin' + n); panel(b, J.leg[n], mix(S.knee, S.hip, .07), mix(S.knee, S.ankle, .34), dirOf(S.foot, 0, .05, 1), .95, .014, 0x1f2125);
    ring(b, wrapBoot(J, n), add(S.ankle, up, .12), add(S.ankle, up, .138), 0x101113, { n: 10, off: .006, rough: .5 });
  }
  on(b, J, 'body');
}
const wrapBoot = (J, n) => { const S = J[n], u = unit(sub(S.knee, S.ankle)); return (x, y, z) => { const p = [x - S.ankle[0], y - S.ankle[1], z - S.ankle[2]], t = dot(p, u); return Math.hypot(...add(p, u, -t)) - .048; }; };

/* hood with the face left free, and its collar */
export function hood(b, J, K) {
  on(b, J, 'head'); const o = [0, -.012, -.01], F = J.F.head, dye = 0x7a90a6;
  shell(b, J, { hex: dye, tile: K.cloth, c: o, edge: th => lerp(2.78 - .22 * Math.max(0, Math.cos(th)), rimAt(o, .05, .1), sstep(.52, .74, Math.cos(th))), off: (d, th, t) => .0085 + .0015 * Math.sin(th * 3) + .02 * sstep(.72, 1, t) * Math.max(0, .25 - Math.cos(th)), lip: .9, nl: 26, nr: 9, rough: K.rough });
  /* bound edge round the face */
  { const q = []; for (let i = 0; i <= 18; i++) { const th = lerp(-1.03, 1.03, i / 18), h = lerp(2.3, rimAt(o, .05, .1), sstep(.52, .74, Math.cos(th))), d = [Math.sin(h) * Math.sin(th), Math.cos(h), Math.sin(h) * Math.cos(th)]; q.push(at(F, ...add(leave(skullOf({}), o, d, .2).p, d, .008))); } cord(b, q, .0045, 0x0e0f11, 4, { rough: .45 }); }
  const p = [at(J.F.chest, 0, .345, -.016), at(J.F.chest, 0, .385, -.01), at(J.F.chest, 0, .42, -.004), at(F, 0, -.116, -.026), at(F, 0, -.084, -.03), at(F, 0, -.054, -.01)], c = lin(dye);
  put(b, tubeMesh(p, [.108, .083, .069, .066, .071, .073], 14, 1.12), (v, n) => { const k = .62 + .38 * Math.max(0, n[1] * .6 + .5); return c.map(w => w * k); }, { tile: () => K.cloth, rough: K.rough }); on(b, J, 'body');
}

/* mask over eyes and nose: soft skirt, pale rim, glass in two lobes either side of the nose. The strap is the side's colour.
   Nothing here is see-through, so the glass is only the streak of sky in its upper part and the eyes lie open behind it */
export function mask(b, J) {
  on(b, J, 'head'); const F = J.F.head, M = aim(at(F, 0, .006, .114), dirOf(F, 0, -.04, 1), dirOf(F, 0, 1, .04)), n = 28, P = [], N = [], I = [], C = [];
  const out = i => { const a = i / n * TAU, c = Math.cos(a), s = Math.sin(a), x = Math.sign(c) * Math.abs(c) ** .66 * .083, y = Math.sign(s) * Math.abs(s) ** .78 * (s > 0 ? .041 : .05); return [x, s < 0 ? y + .034 * Math.exp(-((x / .022) ** 2)) : y - .005 * Math.exp(-((x / .02) ** 2))]; };
  const rows = [[.9, -.06, BK], [1.0, -.016, BK], [1.03, .004, BK], [1.012, .012, 0x585d5e], [.984, .013, 0x585d5e], [.98, .0125, BK], [.93, .007, BK], [.86, -.03, 0x0c0d0e]], bow = (x, r) => (r < 2 ? 4.6 : 1.5) * x * x;
  rows.forEach(([k, z, c], r) => { for (let i = 0; i < n; i++) { const [x, y] = out(i); P.push(at(M, x * k, y * k, z - bow(x, r))); N.push(dirOf(M, ...unit(r > 5 ? [-x * 12, -y * 20, .4] : r > 2 ? [0, 0, 1] : [x * 12, y * 20, r === 2 ? .7 : .1]))); C.push(lin(c)); } });
  for (let r = 0; r < rows.length - 1; r++) for (let i = 0; i < n; i++) { const A = r * n + i, B = r * n + (i + 1) % n; I.push(A, B, B + n, A, B + n, A + n); }
  put(b, { P, N, I }, (p, v, i) => C[i], { rough: .32 });
  for (const s of [-1, 1]) { const G = [], GN = [], T = [], m = 6; for (let i = 0; i <= m; i++) { const x = lerp(.008, .076, i / m), top = .037 * (1 - Math.max(0, (x - .03) / .052) ** 3), h = .026 * Math.sin(lerp(.55, 2.75, i / m)); for (const y of [top, top - h]) { G.push(at(M, s * x, y, .006 - bow(x, 3))); GN.push(dirOf(M, ...unit([s * x * 4, y * 5, 1]))); } if (i < m) T.push(i * 2, i * 2 + 1, i * 2 + 3, i * 2, i * 2 + 3, i * 2 + 2); } put(b, { P: G, N: GN, I: T }, () => lin(0x6f8f9e), { rough: .05, mat: () => [0, 0, .85, 0] }); }
  carry(b, M, () => { pillow(b, .034, .05, .05, 0, -.026, -.006, RUB, { e: 2.6 }); box(b, .011, .042, .012, 0, .016, .006, BK); for (const s of [-1, 1]) box(b, .012, .02, .03, s * .086, .006, -.034, BK); });
  const o = [0, .0, -.01], f = skullOf({}), q = []; for (let i = 0; i <= 15; i++) { const th = lerp(1.12, TAU - 1.12, i / 15), y = lerp(.5, .06, sstep(-.9, .4, Math.cos(th))), d = unit([Math.sin(th), y, Math.cos(th)]); q.push({ p: at(F, ...add(leave(f, o, d, .2).p, d, .0075)), n: dirOf(F, ...d) }); } tape(b, q, .026, .0035, 2);
  /* second strap over the crown, down to the first: the one the player's camera sees */
  const t = []; for (let i = 0; i <= 7; i++) { const d = [0, Math.sin(lerp(.4, 2.62, i / 7)), Math.cos(lerp(.4, 2.62, i / 7))]; t.push({ p: at(F, ...add(leave(f, o, d, .2).p, d, .0085)), n: dirOf(F, ...d) }); } tape(b, t, .03, .004, 2); on(b, J, 'body');
}

/* ---------------- breathing set and harness ---------------- */
/* corrugated hose through points of frame F: smooth tube, its ribs come from the striped cloth in the atlas */
function hose(b, F, pts, n, r) {
  const c = new THREE.CatmullRomCurve3(pts.map(p => new THREE.Vector3(...p)), false, 'catmullrom', .5), P = [], m = 7; for (let i = 0; i <= n; i++) P.push(at(F, ...c.getPointAt(i / n).toArray()));
  const T = tubeMesh(P, P.map(() => r), m), uv = new Map(T.P.map((p, i) => [p, cloth('civ', 'stripe', ((i / m | 0) * .2 - .5) * .4, 0)])), C = lin(0x24282a); put(b, T, () => C, { rough: .42, tile: () => ({ uv: p => uv.get(p) }) });
}
export function breather(b, J) {
  const F = J.F.chest, z = .112, x0 = .008, D = .102;
  carry(b, F, () => {
    stack(b, [[.05, .2, .05, z], [.06, .264, .088, z], [.084, .288, D, z], [.17, .284, D, z], [.24, .258, D - .002, z], [.3, .206, D - .006, z - .004], [.34, .158, D - .02, z - .01], [.358, .116, D - .05, z - .012]], x0, RUB, 5, 16);
    /* joint of the shell, screws, blanking cap, compass, sockets of the hoses */
    box(b, .272, .006, .006, x0, .106, z + D, 0x0a0b0c); for (const x of [-.009, .009]) for (const y of [.236, .254]) box(b, .006, .006, .004, x0 + x, y, z + D - .001, STEEL);
    b.cyl(.026, .014, x0, .292, z + D - .01, BK, { rx: HP, seg: 12 }); b.cyl(.018, .014, x0, .292, z + D - .006, DULL, { rx: HP, seg: 10 }); for (const s of [-1, 1]) b.cyl(.026, .04, x0 + s * .083, .318, z + .044, DULL, { rz: -s * .5, seg: 9 });
    b.cyl(.031, .016, x0 + .07, .15, z + D + .002, BK, { rx: HP, seg: 12 }); b.cyl(.025, .004, x0 + .07, .15, z + D + .011, [0x565b52, 0, 0, 0, 0, .3], { rx: HP, seg: 12 }); box(b, .005, .036, .003, x0 + .07, .15, z + D + .014, BK, { rz: .5 }); box(b, .006, .018, .004, x0 + .066, .158, z + D + .0145, [0xa02a1c, 0, 0, 0, 0, .4], { rz: .5 });
    /* oxygen bottle on the belt line, as thick as the mask is wide, with its valve, clamps and label */
    const y = -.012, Z = z + .066, r = .062, X = x0 + .014; b.lathe([[.001, -.158], [.03, -.155], [.052, -.143], [r, -.12], [r, .118], [.05, .142], [.026, .154], [.015, .158], [.015, .17], [.001, .17]], X, y, Z, [0x23272b, 0, 0, .3, 0, .3], { axis: 'x', seg: 14, crease: .8 });
    for (const x of [-.07, .076]) b.cyl(r + .0025, .024, X + x, y, Z, BK, { rz: HP, seg: 14 }); b.cyl(r + .0015, .034, X + .03, y, Z, [0x7d6b24, 0, 0, 0, 0, .5], { rz: HP, seg: 14 }); box(b, .034, .034, .034, X - .172, y, Z, STEEL); b.cyl(.02, .028, X - .203, y, Z, BK, { rz: HP, seg: 9 }); b.tube([[X - .172, y + .017, Z], [X - .184, y + .075, Z], [X - .158, y + .11, Z - .008]], .006, BK, { seg: 5, n: 6 });
  });
  /* from its shoulders out round the neck; the ends lie well inside the mouthpiece, which turns with the head */
  const e = J.F.chest.clone().invert(), H = (x, y, w) => at(e, ...at(J.F.head, x, y, w));
  for (const s of [-1, 1]) hose(b, F, [[x0 + s * .08, .312, z + .044], [x0 + s * .108, .362, z + .046], [s * .168, .412, .142], [s * .19, .468, .12], H(s * .128, -.066, .084), H(s * .078, -.063, .114), H(s * .028, -.064, .118)], 20, .0205);
  on(b, J, 'head'); carry(b, J.F.head, () => { b.cyl(.0245, .096, 0, -.064, .12, BK, { rz: HP, seg: 10 }); for (const s of [-1, 1]) b.cyl(.0285, .014, s * .048, -.064, .12, DULL, { rz: HP, seg: 10 }); pillow(b, .052, .034, .05, 0, -.066, .094, RUB, { e: 3 }); b.cyl(.0095, .014, 0, -.064, .147, [0x501d14, 0, 0, 0, 0, .5], { rx: HP, seg: 8 }); }); on(b, J, 'body');
}
export function harness(b, J, f) {
  const F = J.F.chest, Z = backZ(J, f), w = { tile: WEB };
  belt(b, J, f, F, .07, .125, .015, NYL, { n: 20, ...w }); belt(b, J, f, F, .115, .024, .019, BK, { n: 20 });
  for (const s of [-1, 1]) { strap(b, J, f, s * .112, s * .085, .052, .014, NYL, { a0: .15, a1: 2.95, ...w }); }
  carry(b, F, () => pillow(b, .25, .29, .034, 0, .175, Z - .012, NYL, { e: 6, n: 12 }), WEB); carry(b, F, () => { for (const y of [.275]) box(b, .2, .018, .004, 0, y, Z - .031, BK); });
  /* magazines on the left, life vest pouches on the sides with a pull toggle */
  for (const [a, W, H, D] of [[1.02, .075, .13, .04], [1.62, .1, .12, .048], [-1.5, .11, .12, .048], [-2.15, .08, .11, .04], [2.2, .08, .11, .04]]) bag(b, J, f, F, .075, a, W, H, D);
  carry(b, spot(J, f, F, .15, 1.02, .02), () => box(b, .056, .04, .022, 0, 0, 0, BK)); carry(b, spot(J, f, F, .0, 1.62, .05), () => { box(b, .006, .05, .006, 0, .02, 0, 0x9a8a5a); b.cyl(.009, .022, 0, -.012, 0, [0xa8461c, 0, 0, 0, 0, .5], { seg: 6 }); });
  belt(b, J, f, J.F.pelvis, .078, .046, .012, 0x1a1c1e); carry(b, spot(J, f, J.F.pelvis, .078, .5, .016), () => box(b, .05, .04, .01, 0, 0, 0, STEEL));
}

/* ---------------- on arms and legs ---------------- */
export function limbs(b, J) {
  /* depth gauge and compass on the left forearm */
  { const S = J.L, d = unit(sub(S.elbow, S.wrist)), e = [.75, .62, .1], o = unit(add(e, d, -dot(e, d))), p = add(S.wrist, d, .062); on(b, J, 'armL'); ring(b, J.sleeve.L, add(p, d, -.014), add(p, d, .014), BK, { n: 10, off: .005, rough: .5 });
    carry(b, aim(add(p, o, .05), o, d), () => { b.cyl(.031, .018, 0, 0, 0, DULL, { rx: HP, seg: 12 }); b.cyl(.0245, .004, 0, 0, .009, [0x0c1213, 0, 0, .2, 0, .18], { rx: HP, seg: 12 }); for (const [w, x, q] of [[.018, .002, .006], [.012, -.002, -.004]]) box(b, w, .003, .003, x, q, .012, [0x2c6a5e, 0, 0, 0, .25, .5]); }); }
  /* blade in its sheath on the left calf, day and night flare taped to it */
  { const S = J.L, up = unit(sub(S.knee, S.ankle)), o = unit(add([.97, 0, .22], up, -dot([.97, 0, .22], up))), m = mix(S.knee, S.ankle, .5); on(b, J, 'shinL'); const h = leave(J.leg.L, m, o, .13).p;
    carry(b, aim(add(h, o, .013), o, up), () => { b.ext([[-.011, .07], [.011, .07], [.011, -.09], [0, -.112], [-.011, -.09]], .034, 0, 0, 0, RUB, { bevel: 0 }); b.cyl(.0125, .1, 0, .12, 0, DULL, { seg: 8 }); box(b, .046, .01, .02, 0, .071, 0, STEEL); b.cyl(.0145, .012, 0, .174, 0, STEEL, { seg: 8 }); b.cyl(.0125, .13, .001, -.02, .022, [0x3c4230, 0, 0, 0, 0, .5], { seg: 8 }); b.cyl(.0132, .022, .001, .046, .022, [0xb4481c, 0, 0, 0, 0, .5], { seg: 8 }); });
    for (const y of [.052, -.055]) ring(b, J.leg.L, add(m, up, y - .011), add(m, up, y + .011), BK, { n: 10, off: .007 }); }
  /* pistol on the right thigh with its lanyard */
  { const S = J.R, y = unit(sub(S.hip, S.knee)); on(b, J, 'legR'); const p = mix(S.hip, S.knee, .36), M = aim(p, [-1, 0, .05], y), h = Math.hypot(...sub(leave(J.leg.R, p, dirOf(M, 0, 0, 1), .2).p, p)); carry(b, M, () => { box(b, .085, .13, .012, 0, .0, h + .006, DULL); pillow(b, .046, .15, .034, .004, -.012, h + .026, RUB, { e: 5 }); box(b, .028, .064, .026, -.012, .085, h + .028, [0x17181a, 0, 0, .4, 0, .3], { rx: -.08 }); box(b, .046, .018, .028, .002, .062, h + .028, BK); b.tube([[-.012, .115, h + .028], [-.03, .15, h + .02], [-.02, .19, h + .01]], .0035, BK, { seg: 3, n: 4 }); }); for (const k of [.26, .46]) { const c = mix(S.hip, S.knee, k); ring(b, J.leg.R, add(c, y, -.011), add(c, y, .011), BK, { n: 10, off: .007, cap: .13 }); } }
  on(b, J, 'body');
}

/* ---------------- fins ---------------- */
/* one fin, heel strap at the origin, blade along -y, z out of its upper side */
const EDGE = [0x9a9f92, 0, 0, 0, 0, .6], WORN = [0x5d625a, 0, 0, 0, 0, .55];
function fin(b, swim) {
  stack(b, [[-.55, .17, .006, -.046], [-.532, .2, .01, -.046], [-.38, .162, .012, -.02], [-.215, .124, .015, .002], [-.18, .104, .03, -.002], [-.09, .1, .047, -.006], [-.012, .084, .038, -.004]], 0, RUB, 4.5, swim ? 8 : 10);
  /* rails and tip worn down to the pale rubber: that is what shows of them from above */
  for (const q of [-1, 1]) { b.box(.016, .175, .024, q * .071, -.29, .0, WORN, { bevel: 0, rz: q * .108, rx: .135 }); b.box(.018, .175, .022, q * .09, -.455, -.028, EDGE, { bevel: 0, rz: q * .108, rx: .165 }); } b.box(.18, .016, .02, 0, -.543, -.046, EDGE, { bevel: 0 }); if (swim) return;
  for (const q of [-1, 1]) box(b, .012, .03, .02, q * .05, -.022, .018, STEEL);
  for (let i = 0; i < 3; i++) box(b, .064 - i * .004, .008, .008, 0, -.075 - i * .024, .039, 0x0b0c0d); b.tube([[-.046, -.03, .016], [-.05, .012, .012], [0, .034, .008], [.05, .012, .012], [.046, -.03, .016]], .0075, BK, { seg: 4, n: 8 });
}
/* The pair low on the back, blades down along the seat and strapped to the belt, with the charges in their bag on the left hip.
   A part of its own: in the water it is off his back. */
export function slung(b, J, f) {
  const F = J.F.chest, e = F.clone().invert(), y0 = .225, k = .9, Z = backZ(J, f) - .036, seat = at(e, ...leave(f, at(F, 0, -.12, 0), dirOf(F, 0, 0, -1), .4).p)[2] - .036, up = [0, 1, (Z - seat) / (y0 + .12)]; b.part('slung', [0, 0, 0], 'body');
  const hang = (x, z, a) => { const M = aim(at(F, x, y0, Z + z), dirOf(F, 0, up[2], -1), dirOf(F, a, up[1], up[2])); return M.scale(new THREE.Vector3(k, k, k)); };
  for (const s of [-1, 1]) carry(b, hang(s * .066, s > 0 ? 0 : -.016, -s * .16), () => { fin(b); box(b, .108, .026, .004, 0, -.07, .043, BK); box(b, .134, .026, .004, 0, -.2, .025, BK); });
  carry(b, hang(0, -.008, 0), () => box(b, .034, .034, .006, 0, -.2, .03, STEEL));
  carry(b, spot(J, f, J.F.pelvis, .03, 1.66, .035), () => { pillow(b, .14, .15, .062, 0, 0, 0, 0x34372e, { e: 5 }); pillow(b, .146, .062, .068, 0, .048, .002, 0x2b2e26, { e: 5 }); for (const x of [-.038, .038]) { box(b, .018, .13, .006, x, -.005, .034, BK); box(b, .024, .014, .01, x, .012, .037, STEEL); } });
  b.part('body');
}

/* the same pair on his feet: parts of their own, there only while he swims */
export function swimFins(b, J) {
  for (const n of ['L', 'R']) { const S = J[n], F = S.foot; b.part('fin' + n, S.ankle.slice(), 'shin' + n); carry(b, aim(at(F, 0, -.05, -.1), dirOf(F, 0, 1, 0), dirOf(F, 0, 0, -1)), () => fin(b, 1)); } b.part('body');
}

/* ---------------- the charge he leaves behind ---------------- */
/* satchel half a metre wide, its back at z = 0; `lamp` is a part of its own so that it can blink */
export function charge(b) {
  const CL = 0xa4b08a, FL = 0x86926e, Z = .02;
  for (const x of [-.17, .17]) for (const y of [.05, .27]) b.cyl(.04, .024, x, y, .012, STEEL, { rx: HP, seg: 12 });
  carry(b, frame([0, 0, 0]), () => { pillow(b, .48, .33, .16, 0, .165, Z + .08, CL, { e: 6, n: 20 }); pillow(b, .492, .13, .17, 0, .268, Z + .082, FL, { e: 6, n: 20 }); for (const s of [-1, 1]) pillow(b, .05, .2, .12, s * .25, .14, Z + .075, FL, { e: 5, n: 12 }); }, WEB);
  carry(b, frame([0, 0, 0]), () => {
    for (const x of [-.15, .15]) { box(b, .034, .3, .008, x, .155, Z + .166, BK); box(b, .046, .026, .014, x, .185, Z + .17, STEEL); }
    b.tube([[-.1, .325, Z + .08], [-.08, .39, Z + .08], [.08, .39, Z + .08], [.1, .325, Z + .08]], .012, BK, { seg: 6, n: 12, tension: .2 });
    /* timer: keys, green figures, cord to the caps */
    b.box(.17, .12, .05, 0, .155, Z + .185, [0x24272a, 0, 0, .2, 0, .4], { bevel: .008 }); box(b, .1, .032, .006, -.02, .186, Z + .211, [0x0b120d, 0, 0, .5, 0, .15]); for (let i = 0; i < 4; i++) box(b, .013, .02, .004, -.058 + i * .024 + (i > 1 ? .006 : 0), .186, Z + .215, [0x40e060, 0, 0, 0, .35, .4]);
    for (let i = 0; i < 6; i++) box(b, .018, .014, .008, -.055 + (i % 3) * .028, .146 - (i / 3 | 0) * .022, Z + .212, 0x8c9090); b.tube([[.085, .15, Z + .19], [.15, .12, Z + .2], [.2, .2, Z + .19], [.13, .3, Z + .17], [.05, .34, Z + .1]], .0065, [0x86612a, 0, 0, 0, 0, .6], { seg: 5, n: 22 });
  });
  b.part('lamp', [.055, .186, Z + .215]); b.sph(.021, .055, .186, Z + .215, [0xff1408, 0, 0, 0, .5, .3], { seg: 8 }); b.part('body');
}
