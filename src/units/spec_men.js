/* Kit of Gen. Halden's men: what the assault team wears from helmet to boots, and the swimmers' breathing set, mask and fins.
   Shapes and sizes from photos of the real things. J is the posed skeleton, f the surface a load rests on. */
import { HP, TAU, lerp, sstep } from '../util.js';
import { at, dirOf, aim, carry, cord, pillow, on, add, sub, unit, dot, cross, cone, blend, clipped, wrap, mesh, noise, leave, put, lin, tubeMesh, shell, rimAt, skullOf, torso, jacketField, legField, frame } from './figure.js';
import { strap, belt, ribbon, spot } from './gear.js';
import { uvOf } from '../skins.js';
import { signal, backZ } from './soldier_kit.js';

const BK = 0x17181a, RUB = [0x191b1d, 0, 0, .05, 0, .5], TEAM = [0xffffff, 1, 0, .1, 0, .7], STEEL = [0x4a4c4e, 0, 0, .7, 0, .4];
/* round-cornered rows [y, width, depth, z of the back], stacked upwards */
const stack = (b, rows, x, col, e = 4) => b.loft(rows.map(([y, w, d, z]) => ({ at: y, pts: Array.from({ length: 16 }, (_, i) => { const a = -i / 16 * TAU, q = v => Math.sign(v) * Math.abs(v) ** (2 / e); return [x + q(Math.cos(a)) * w / 2, z + d / 2 + q(Math.sin(a)) * d / 2]; }) })), 0, 0, 0, col, { axis: 'y', crease: .9 });

/* ---------------- the assault team ----------------
   combat shirt with the sleeves rolled, camouflage trousers over low boots, slim plate carrier, high-cut helmet */
const mid = (a, b, t) => add(a, sub(b, a), t), COY = ['ranger', 'web'], BAG = ['militia', 'cloth'], GLOVE = 0x51452f, KHA = 0xf2ecdf, SAND = 0xeadbbd, DUN = 0xc4b69c, TAN = 0xb4a78c, STRAP = 0x38352a;
/* pieces fn() adds take the shadow of the body they hang on */
function shaded(b, J, fn, k = .75) {
  const was = new Map([...b.parts].map(([n, l]) => [n, l.length])); fn();
  for (const [n, l] of b.parts) for (let i = was.get(n) || 0; i < l.length; i++) {
    const { position: P, normal: N, color: C } = l[i].attributes, o = b.info[n].pivot;
    for (let v = 0; v < P.count; v++) { const m = [N.getX(v), N.getY(v), N.getZ(v)], q = lerp(1, J.ao(add([P.getX(v) + o[0], P.getY(v) + o[1], P.getZ(v) + o[2]], m, .012), m), k) * lerp(.8, 1, m[1] * .5 + .5); C.setXYZ(v, C.getX(v) * q, C.getY(v) * q, C.getZ(v) * q); }
  }
}
/* how cloth bunches round a limb from a to c: sharp valleys between soft ridges, deep(s) metres at s along it */
function bunched(a, c, deep, fr, seed, end) {
  const d = unit(sub(c, a)), u = unit(cross(Math.abs(d[1]) > .9 ? [0, 0, 1] : [0, 1, 0], d)), v = cross(d, u);
  return (x, y, z) => { const p = [x - a[0], y - a[1], z - a[2]], s = dot(p, d), i = dot(p, u), j = dot(p, v), r = Math.hypot(i, j) || 1; return [Math.min(1, 1.7 * Math.abs(noise(s * fr + 1.5 * i / r + seed, 1.4 * i / r + 7, 1.4 * j / r + seed) * 2 - 1)), end ? deep(s) * sstep(.05, .11, Math.hypot(x - end[0], y - end[1], z - end[2])) : deep(s)]; };
}
const folded = (f, k) => (f.clip ? clipped(folded(f.raw, k), f.clip) : wrap(f, (x, y, z) => { const d = f(x, y, z); if (d > .05 || d < -.05) return d; const [q, w] = k(x, y, z); return d - w * (q - .45); }));
const SOLE = [[.03, -.095], [.038, -.06], [.033, 0], [.043, .08], [.041, .135], [.027, .176], [0, .186], [-.025, .176], [-.038, .135], [-.038, .08], [-.03, 0], [-.036, -.06], [-.028, -.095], [0, -.103]];
/* the clothed body, in place of body() */
export function fatigues(b, J, o) {
  const F = J.F, T0 = torso(J, {}), jk = jacketField(J, { loose: .008 }), arm = {}, leg = {}, cuff = n => mid(J[n].elbow, J[n].wrist, .4);
  for (const n of ['L', 'R']) { const S = J[n], c = cuff(n); const d = unit(sub(c, S.elbow)), fore = cone(S.elbow, add(c, d, .04), .05, .046); arm[n] = blend([cone(S.sh, S.elbow, .07, .05), wrap(fore, (x, y, z) => Math.max(fore(x, y, z), dot(sub([x, y, z], c), d) + .014))], .03); leg[n] = legField(J, n, { loose: .015, cut: .03, leg: .049 }); }
  const all = blend([jk, arm.L, arm.R, leg.L, leg.R], .02), ao = J.ao = (p, n) => { let q = 0; for (const [t, w] of [[.03, .5], [.075, .35], [.15, .22]]) q += w * Math.max(0, t - all(p[0] + n[0] * t, p[1] + n[1] * t, p[2] + n[2] * t)) / t; return Math.max(.32, 1 - q); };
  Object.assign(J, { skin: jk, all, leg, sleeve: arm, trunk: wrap(T0, (x, y, z) => T0(x, y, z) - .008) });
  const e = F.pelvis.clone().invert().elements, py = p => e[1] * p[0] + e[5] * p[1] + e[9] * p[2] + e[13], top = lin(o.top), low = lin(o.legs);
  const chest = F.chest.clone().invert(), under = T => T.every(p => { const [x, y] = at(chest, ...p); return Math.abs(x) < .11 && y > .035 && y < .29; });
  const sew = (f, k, h, c, tile, keep) => put(b, mesh(folded(f, k), h, { eps: .008 }), (p, n) => { const q = ao(p, n) * lerp(.6, 1.06, sstep(.03, .5, k(...p)[0])) * lerp(.86, 1, sstep(0, .5, p[1])), m = c || (py(p) < .07 ? low : top); return m.map(v => Math.min(1, v * q)); }, { tile, keep, rough: .93 });
  b.part('body'); sew(jk, bunched(at(F.pelvis, 0, -.12, 0), at(F.chest, 0, .4, 0), s => .009 - .004 * sstep(.1, .3, s), 17, 3), .045, null, p => (py(p) < .07 ? o.legTile : o.tile), T => !under(T));
  for (const [n, k] of [['L', 5.3], ['R', 11.7]]) {
    const S = J[n], near = (s, c, r) => Math.max(0, 1 - Math.abs(s - c) / r), L = .285, T = Math.hypot(...sub(S.knee, S.hip)), H = Math.hypot(...sub(S.ankle, S.knee)), s = n === 'L' ? 1 : -1;
    on(b, J, 'arm' + n); const c = cuff(n), d = unit(sub(c, S.elbow)), fa = bunched(S.sh, S.elbow, q => .005 + .009 * near(q, L, .13) + .003 * near(q, .05, .1), 21, k, c); sew(arm[n], fa, .033, top, () => o.tile, T => T.every(p => dot(sub(p, c), d) < 0 || Math.hypot(...sub(p, c)) > .12));
    /* rolled cuff, bare forearm */
    const sk = lin(o.skin).map(v => v * .86), r = [-.031, -.03, -.016, .003, .012, .013]; put(b, tubeMesh(r.map(q => add(c, d, q)), [.044, .054, .059, .058, .052, .038], 11), (p, m) => top.map(v => v * ao(p, m) * (.86 + .2 * noise(p[0] * 60, p[1] * 60, p[2] * 60))), { tile: () => o.tile, rough: .93 });
    const a = add(c, d, -.02), w = S.wrist; put(b, tubeMesh([a, mid(a, w, .3), mid(a, w, .7), w], [.0415, .041, .034, .0285], 10), (p, m) => sk.map(v => v * lerp(.75, 1, m[1] * .5 + .5)), { rough: .6 });
    const gl = lin(GLOVE), z = unit(sub(w, a)); put(b, tubeMesh([add(w, z, -.034), add(w, z, -.004), add(w, z, .012)], [.0375, .038, .033], 8), (p, m) => gl.map(v => v * lerp(.75, 1, m[1] * .5 + .5)), { rough: .85 });
    on(b, J, 'leg' + n); const ft = bunched(S.hip, S.knee, q => .006 + .011 * near(q, .03, .15) + .013 * near(q, T, .13), 15, k); sew(legField(J, n, { loose: .015, seg: 'thigh' }), ft, .038, low, () => o.legTile);
    on(b, J, 'shin' + n); const fs = bunched(S.knee, S.ankle, q => .006 + .01 * near(q, .05, .1) + .015 * near(q, H - .04, .14), 21, k + 3); sew(legField(J, n, { loose: .015, seg: 'shin', cut: .03, leg: .049 }), fs, .0345, low, () => o.legTile);
    boot(b, J, n, o.boot, s, ao);
  }
  b.part('body');
}
/* low hiking boot: rubber cup round the toe, pale midsole, treaded sole */
function boot(b, J, n, o, s, ao) {
  const S = J[n], F = S.foot, up = unit(sub(S.knee, S.ankle)), e = F.clone().invert().elements, f = blend([cone(at(F, -.004 * s, -.052, -.052), at(F, .003 * s, -.054, .1), .041, .046), cone(at(F, 0, -.02, .02), at(F, .002 * s, -.052, .146), .043, .037), cone(at(F, 0, -.03, -.038), at(F, 0, 0, -.022), .04, .045), cone(S.ankle, add(S.ankle, up, .085), .046, .05)], .028), hex = lin(o.hex), cup = lin(o.cup);
  const loc = p => [e[0] * p[0] + e[4] * p[1] + e[8] * p[2] + e[12], e[1] * p[0] + e[5] * p[1] + e[9] * p[2] + e[13], e[2] * p[0] + e[6] * p[1] + e[10] * p[2] + e[14]];
  put(b, mesh(wrap(f, (x, y, z) => Math.max(f(x, y, z), -.066 - (e[1] * x + e[5] * y + e[9] * z + e[13]))), .032), (p, m) => { const q = loc(p), c = q[2] > .118 && q[1] < -.034 || q[2] < -.05 && q[1] < -.02 ? cup : hex; return c.map(v => v * ao(p, m) * lerp(.8, 1.05, noise(p[0] * 30, p[1] * 30, p[2] * 30))); }, { rough: .85 });
  carry(b, F, () => { const out = k => SOLE.map(q => [q[0] * s * k, q[1] * .96 + .003]); b.extUp(out(.96), .017, 0, -.077, 0, o.mid, { bevel: 0, rough: .9 }); b.extUp(out(.98), .015, 0, -.091, 0, o.sole, { bevel: 0, rough: .95 }); for (let i = 0; i < 4; i++) b.box(.05, .008, .008, 0, .003 + i * .0075, .098 - i * .021, o.lace, { rx: .3, bevel: 0 });  });
}

/* narrow band of worn cloth in the side's colour, laid on field f round the axis from a to c */
function tape(b, f, a, c, cap = .09) {
  const d = unit(sub(c, a)), u = unit(cross(Math.abs(d[1]) > .9 ? [0, 0, 1] : [0, 1, 0], d)), v = cross(d, u), n = 16, P = [], N = [], I = [];
  for (const [t, e] of [[0, -.003], [.08, .005], [.92, .005], [1, -.003]]) for (let i = 0; i < n; i++) { const g = i / n * TAU, m = add([u[0] * Math.cos(g), u[1] * Math.cos(g), u[2] * Math.cos(g)], v, Math.sin(g)), q = mid(a, c, t + .12 * Math.sin(g * 2 + 1)), h = leave(f, q, m, cap); P.push(add(h.p, m, e)); N.push(unit(add(m, d, t ? (t === 1 ? .7 : 0) : -.7))); }
  for (let k = 0; k < 3; k++) for (let i = 0; i < n; i++) { const A = k * n + i, B = k * n + (i + 1) % n; I.push(A, B, B + n, A, B + n, A + n); }
  put(b, { P, N, I }, wear, { mat: () => [1, 0, 0, 0], rough: .95 });
}
/* strips fn() lays down, worn like the rest */
const worn = (b, fn) => { const l = b.parts.get(b.cur), n = l.length; fn(); for (const g of l.slice(n)) { const { position: p, color: c } = g.attributes; for (let i = 0; i < c.count; i++) c.setXYZ(i, ...wear([p.getX(i), p.getY(i), p.getZ(i)])); } };
const wear = p => { const q = .36 + .58 * noise(p[0] * 48, p[1] * 48, p[2] * 48); return [q, q, q]; };

/* plate with rounded edges and cut upper corners: rows [y, width, depth, z of the face against the body], stacked upwards */
const plate = (b, rows, col, bow, e = 5) => b.loft(rows.map(([y, w, d, z]) => ({ at: y, pts: Array.from({ length: 14 }, (_, i) => { const a = -(i + .5) / 14 * TAU, q = v => Math.sign(v) * Math.abs(v) ** (2 / e), x = q(Math.cos(a)) * w / 2; return [x, z + d / 2 + q(Math.sin(a)) * Math.abs(d) / 2 - Math.sign(d) * x * x * bow]; }) })), 0, 0, 0, col, { axis: 'y', crease: .9 });
const box = (b, w, h, d, x, y, z, col, o) => { b.box(w, h, d, x, y, z, col, { bevel: 0, ...o }); b.parts.get(b.cur).at(-1).userData = {}; };
/* webbing that runs level round the chest */
const round = (F, k) => { const m = F.clone().invert(), t = v => { v = Math.abs(v) % 2; return v > 1 ? 2 - v : v; }; return { uv: p => { const [x, y, z] = at(m, ...p); return uvOf(k, 'web', t(Math.abs(Math.atan2(x, z)) * .15 / .24), t(y / .24 + .5)); } }; };
const GUNMET = [0x222427, 0, 0, .45, 0, .45], MAG = [0x2a2b2d, 0, 0, .15, 0, .6], WORN = [0x5b5a55, 0, 0, .8, 0, .38];

/* everything worn between neck and knees */
export function carrier(b, J) {
  const F = J.F.chest, P = J.F.pelvis, t = J.trunk, far = (y, s, x = .05) => Math.abs(leave(t, at(F, x, y, 0), dirOf(F, 0, 0, s), .4).t), zf = Math.max(far(.1, 1), far(.26, 1)) - .004, zb = -Math.max(far(.1, -1), far(.27, -1)) + .004;
  shaded(b, J, () => {
    /* cummerbund and shoulder straps first, the plates close over their ends */
    belt(b, J, t, F, .1, .14, .02, KHA, { n: 18, tile: round(F, 'ranger') }); for (const s of [-1, 1]) { strap(b, J, t, s * .084, s * .088, .05, .012, STRAP, { a0: .2, a1: 2.8 }); strap(b, J, t, s * .086, s * .087, .062, .024, SAND, { a0: 1.15, a1: 2.05, tile: BAG }); }
    carry(b, F, () => {
      plate(b, [[.012, .2, .02, zf], [.026, .266, .046, zf], [.13, .272, .044, zf], [.19, .268, .031, zf], [.262, .24, .028, zf], [.322, .165, .024, zf - .004], [.337, .14, .014, zf - .002]], SAND, 2.4);
      plate(b, [[.0, .2, -.02, zb], [.014, .27, -.044, zb], [.21, .276, -.046, zb], [.275, .24, -.044, zb], [.342, .17, -.036, zb + .006], [.356, .14, -.014, zb + .004]], SAND, 1.6);
    }, BAG);
    for (const a of [1.5, -1.5]) carry(b, spot(J, t, F, .1, a, .03), () => pillow(b, .15, .155, .034, 0, 0, 0, KHA, { e: 6 }), COY);
    const z = zf + .046; carry(b, F, () => {
      for (const x of [-.082, 0, .082]) { pillow(b, .077, .115, .04, x, .075, z + .012 - x * x * 2.4, SAND, { e: 6, ry: x * 4 }); box(b, .078, .016, .042, x, .118, z + .012 - x * x * 2.4, DUN, { ry: x * 4 }); }
      box(b, .1, .07, .02, .036, .235, z - .014, SAND); box(b, .103, .02, .024, .036, .262, z - .014, DUN);
    }, BAG);
    carry(b, F, () => {
      [[-.082, .012, .05], [0, -.03, 0], [.082, .02, -.05]].forEach(([x, dy, r], i) => { const q = z + .012 - x * x * 2.4; box(b, .058, .06, .023, x, .15 + dy * .3, q, i === 1 ? [0x6b5c40, 0, 0, 0, 0, .7] : MAG, { rz: r, ry: x * 4 }); box(b, .012, .075, .004, x, .12, q + .0225, STRAP); box(b, .02, .012, .008, x, .085, q + .023, STRAP); });
      for (const x of [.012, .056]) b.cyl(.0065, .055, x, .235, z + .001, x > .03 ? 0x7d8a45 : 0x26282a, { seg: 6 });
    });
    /* tourniquet with its red tab, talk button on the strap */
    carry(b, spot(J, J.skin, P, .062, -.5, .05).multiply(frame([0, 0, 0], 0, 0, HP)), () => { box(b, .034, .115, .022, 0, 0, 0, 0x1d1e20, { bevel: .006 }); b.cyl(.0045, .075, .008, 0, .014, 0x34363a, { seg: 5 }); box(b, .036, .016, .025, 0, -.03, 0, 0x9a9078); box(b, .02, .022, .02, 0, .062, 0, 0xa02c22); });
    carry(b, spot(J, t, F, .3, .38, .016), () => { b.cyl(.02, .014, 0, 0, .004, 0x26282a, { rx: HP, seg: 9 }); b.cyl(.011, .008, 0, 0, .013, 0x3c3e40, { rx: HP, seg: 7 }); });
    /* radio in the left side, its aerial laid back over the shoulder blade */
    const R = spot(J, t, F, .1, 2.12, .03); carry(b, R, () => pillow(b, .07, .125, .044, 0, -.01, .006, SAND, { e: 6 }), BAG); carry(b, R, () => { box(b, .056, .14, .032, 0, .04, .006, [0x3a3d34, 0, 0, .1, 0, .6], { bevel: .005 }); for (const x of [-.016, .002]) b.cyl(.007, .018, x, .118, .006, 0x17181a, { seg: 7 }); });
    const r0 = at(R, .02, .11, .004), turn = (x, y, z) => add(r0, sub(at(F, x, y, z), at(F, 0, 0, 0))); cord(b, [r0, turn(-.004, .06, -.035), turn(-.03, .13, -.075), turn(-.06, .23, -.1)], .0052, 0x17181a, 5); cord(b, [at(R, -.016, .12, .004), at(F, .15, .29, .05), at(F, .085, .315, zf + .01)], .0036, 0x17181a, 4);
    back(b, J, F, zb - .044);
    /* war belt: spare magazines on the left, first-aid pouch behind */
    belt(b, J, J.skin, P, .066, .054, .028, TAN, { n: 18, tile: round(P, 'ranger') }); belt(b, J, J.skin, P, .066, .028, .034, 0x26261f, { n: 14 });
    carry(b, spot(J, J.skin, P, .066, 0, .038), () => { box(b, .052, .036, .012, 0, 0, 0, WORN, { bevel: .003 }); box(b, .016, .038, .014, 0, 0, 0, 0x2a2b2c); });
    for (const a of [.62, .9]) { const M = spot(J, J.skin, P, .05, a, .046); carry(b, M, () => pillow(b, .038, .09, .028, 0, -.006, 0, SAND, { e: 6 }), BAG); carry(b, M, () => box(b, .028, .03, .018, 0, .045, 0, MAG)); }
    const A = spot(J, J.skin, P, .055, Math.PI - .35, .05); carry(b, A, () => { pillow(b, .125, .085, .05, 0, 0, 0, SAND, { e: 5, n: 10 }); }, BAG); carry(b, A, () => { box(b, .13, .01, .052, 0, .012, 0, STRAP); box(b, .016, .03, .006, .05, -.012, .027, 0xa02c22); });
    carry(b, spot(J, J.skin, P, .04, 1.45, .05), () => { pillow(b, .095, .1, .046, 0, 0, 0, SAND, { e: 5 }); pillow(b, .1, .04, .052, 0, .034, .001, DUN, { e: 5 }); }, BAG);
    side(b, J);
  });
  b.part('body');
}
/* back panel: flat pouch with two charges below it, the entry tool strapped on */
function back(b, J, F, z) {
  carry(b, F, () => { pillow(b, .225, .2, .042, 0, .215, z - .016, KHA, { e: 6, n: 14 }); for (const x of [-.078, 0, .078]) pillow(b, .066, .105, .05, x, .052, z - .02, KHA, { e: 3.4 }); }, COY);
  carry(b, F, () => { for (const x of [-.078, 0, .078]) box(b, .02, .06, .006, x, .07, z - .046, STRAP); b.tube([[-.035, .345, z + .012], [-.03, .385, z + .004], [.03, .385, z + .004], [.035, .345, z + .012]], .008, STRAP, { seg: 5, n: 8, tension: .3 }); });
  /* short entry tool: fork below, blade and spike on the head */
  const y = z - .052; carry(b, aim(at(F, .03, .165, y), dirOf(F, -.1, 1, 0), dirOf(F, 0, 0, -1)), () => {
    b.cyl(.0115, .34, 0, 0, .02, WORN, { rx: HP, seg: 6 }); for (const s of [-1, 1]) { b.ext([[-.245, .004], [-.245, -.001], [-.155, -.012], [-.145, .012]], .014, s * .0125, 0, 0, WORN, { bevel: 0 }); } box(b, 0.042, .026, .03, 0, 0, -.147, WORN, { bevel: .006 });
    box(b, .04, .03, .046, 0, 0, .205, WORN, { bevel: .006 }); b.ext([[-.022, .012], [-.022, -.012], [.022, -.012], [.022, .012]], .03, .03, 0, .205, WORN, { bevel: 0 }); b.loft([[.02, .022, .03], [.065, .008, .058], [.085, .002, .062]].map(([q, h, w]) => ({ at: q, pts: [[-w / 2, -h / 2], [w / 2, -h / 2], [w / 2, h / 2], [-w / 2, h / 2]] })), 0, 0, .205, WORN, { axis: 'x', crease: .5 }); b.cyl(.011, .085, -.058, 0, .205, WORN, { rz: HP, seg: 6, rt: .12 });
    for (const q of [-.11, .1]) { box(b, .045, .03, .024, 0, -.004, q, 0x26261f, { bevel: .004 }); }
  });
  carry(b, F, () => { for (const [h, w] of [[.262, .2], [.105, .21]]) { box(b, w, .02, .006, 0, h, z - .041, STRAP); box(b, .026, .026, .01, -.06, h, z - .044, 0x1c1d1f); } });
}
/* pistol on the right hip and the slack bag for empty magazines on the left, both on the thigh so that they follow it when he sits */
function side(b, J) {
  { const S = J.R, y = unit(sub(S.hip, S.knee)), M = aim(mid(S.hip, S.knee, .13), [-1, 0, .08], y); on(b, J, 'legR'); carry(b, M, () => {
    box(b, .05, .12, .012, .0, .055, .102, 0x25261f); box(b, .062, .13, .036, .004, -.02, .12, [0x23241f, 0, 0, .05, 0, .6], { bevel: .009 }); box(b, .034, .05, .034, .012, -.1, .12, [0x23241f, 0, 0, .05, 0, .6], { bevel: .007 });
    box(b, .03, .088, .026, -.034, .062, .12, GUNMET, { bevel: .004, rz: -1.15 }); box(b, .034, .04, .026, .006, .058, .12, GUNMET); box(b, .02, .014, .026, .016, .084, .12, GUNMET); }); const a = mid(S.hip, S.knee, .3); ringed(b, J.leg.R, a, y, .012); }
  { const S = J.L, y = unit(sub(S.hip, S.knee)), M = aim(mid(S.hip, S.knee, .16), [1, 0, -.28], y); on(b, J, 'legL'); carry(b, M, () => { pillow(b, .15, .15, .062, .01, -.02, .118, SAND, { e: 3.2, n: 10 }); pillow(b, .163, .024, .074, .01, .055, .119, SAND, { e: 3.2 }); }, BAG); carry(b, M, () => { box(b, .12, .004, .046, .01, .068, .119, 0x191a17); box(b, .034, .1, .008, 0, .06, .092, STRAP); }); }
  for (const n of ['L', 'R']) { const S = J[n], up = unit(sub(S.hip, S.knee)), m = mid(S.hip, S.ankle, .5), fw = Math.hypot(...sub(S.knee, m)) < .03 ? dirOf(S.foot, 0, 0, 1) : unit(sub(S.knee, m)); on(b, J, 'shin' + n);
    carry(b, aim(S.knee, fw, unit(add(up, unit(sub(S.knee, S.ankle))))), () => { pillow(b, .1, .15, .034, 0, -.018, .058, 0x5d5847, { e: 3.4 }); pillow(b, .072, .092, .03, 0, -.004, .07, 0x35342d, { e: 3 }); }); ringed(b, J.leg[n], add(S.knee, unit(sub(S.ankle, S.knee)), .075), unit(sub(S.knee, S.ankle)), .01); }
}
const ringed = (b, f, c, d, w) => { const u = unit(cross(Math.abs(d[1]) > .9 ? [0, 0, 1] : [0, 1, 0], d)), v = cross(d, u), pts = []; for (let i = 0; i <= 10; i++) { const g = i / 10 * TAU, m = add([u[0] * Math.cos(g), u[1] * Math.cos(g), u[2] * Math.cos(g)], v, Math.sin(g)); pts.push({ p: leave(f, c, m, .13).p, n: m }); } ribbon(b, pts, w * 2, .006, STRAP); };
/* the side's colour besides the helmet: one narrow band on the left arm */
export function bands(b, J) { on(b, J, 'armL'); tape(b, J.sleeve.L, mid(J.L.sh, J.L.elbow, .46), mid(J.L.sh, J.L.elbow, .62)); on(b, J, 'body'); }

/* ---------- head ---------- */
const HC = [0, .012, -.008], RA = [.123, .147, .147];
/* rim above the ear line: level over the brow, arched over the ear defenders, down to the nape */
const rimY = th => { const c = Math.cos(th); return c > 0 ? lerp(.056, .042, Math.min(1, c * 1.5)) : lerp(.056, -.03, sstep(.05, .85, -c)); };
const lidR = d => (Math.abs(d[0] / RA[0]) ** 2.3 + Math.abs(d[1] / RA[1]) ** 2.3 + Math.abs(d[2] / RA[2]) ** 2.3) ** (-1 / 2.3);
/* on the shell along direction d; or `up` metres above the rim at th */
const onLid = (d, out = 0) => { d = unit(d); return { p: add(HC, d, lidR(d) + out), n: unit([d[0] / RA[0] ** 2, d[1] / RA[1] ** 2, d[2] / RA[2] ** 2]) }; };
const overRim = (th, up, out) => { const h = rimY(th) + up - HC[1], q = Math.sqrt(Math.max(.02, 1 - (h / RA[1]) ** 2)); return onLid([RA[0] * Math.sin(th) * q, h, RA[2] * Math.cos(th) * q], out); };
export function lid(b, J) {
  const F = J.F.head, line = (pts, w, off, hex, o) => ribbon(b, pts.map(q => ({ p: at(F, ...q.p), n: dirOf(F, ...q.n) })), w, off, hex, o), arc = (n, f) => Array.from({ length: n + 1 }, (_, i) => f(i / n)), LOOP = 0x4a4736, PL = [0x222325, 0, 0, .1, 0, .6];
  on(b, J, 'head');
  shell(b, J, { hex: 0x84795a, edge: th => rimAt(HC, rimY(th), Math.hypot(RA[0] * Math.sin(th), RA[2] * Math.cos(th)) * .97), rad: (d, th, t) => lidR(d) * (1 + .025 * t ** 8), off: () => 0, lip: .92, nl: 24, nr: 7, rough: .72 });
  /* loop fields for patches, the side's band round the back half */
  for (const s of [-1, 0, 1]) line(arc(5, t => { const a = lerp(s ? -.6 : -.95, s ? .8 : .28, t), q = s ? .87 : 1; return onLid([s * .49, Math.cos(a) * q, -Math.sin(a) * q]); }), s ? .034 : .042, .0036, LOOP, { rough: 1 });
  worn(b, () => line(arc(14, t => { const th = lerp(1.62, TAU - 1.62, t); return overRim(th, lerp(.098, .066, -Math.cos(th)) - rimY(th)); }), .03, .0035, KHA, { mat: [1, 0, 0, 0], rough: .95 }));
  /* rails */
  for (const s of [-1, 1]) { line(arc(6, t => overRim(s * lerp(.8, 2.2, t), .017)), .021, .0075, PL[0], { rough: .6 }); line(arc(4, t => overRim(s * lerp(.95, 1.95, t), .017)), .007, .011, 0x3a3b3d, { rough: .6 }); }
  const cb = (pts, r, hex) => cord(b, pts.map(q => at(F, ...(q.p || q))), r, hex, 4);
  for (const s of [-1, 1]) { const j = [s * .063, -.06, .012]; cb([overRim(s * 1.0, .003, -.005), j, [s * .024, -.106, .06], [0, -.113, .069]], .0046, 0x3a3626); cb([overRim(s * 2.35, .003, -.005), [s * .078, -.03, -.03], j], .0042, 0x3a3626); }
  cb([...arc(8, t => { const a = lerp(1.62, -1.0, t); return onLid([.17 - .05 * t, Math.cos(a), -Math.sin(a)], .004); }), [.012, .092, .15]], .0034, 0x1b1c1e);
  carry(b, F, () => {
    /* battery and counterweight behind, strobe on the crown, plate for the goggles at the brow */
    const r = overRim(Math.PI, .038, .013); box(b, .082, .05, .028, r.p[0], r.p[1], r.p[2], [0x3b3a2e, 0, 0, 0, 0, .9], { bevel: .007, rx: .32 }); box(b, .086, .008, .03, r.p[0], r.p[1] + .004, r.p[2] - .0015, 0x24241d, { rx: .32 });
    const s = onLid([0, Math.cos(.62), -Math.sin(.62)], .01); box(b, .03, .019, .052, ...s.p, [0x2a2c29, 0, 0, .1, 0, .5], { bevel: .005, rx: -.62 }); box(b, .012, .008, .014, s.p[0], s.p[1] + .008, s.p[2] - .012, [0xb8beb2, 0, 0, .2, 0, .2], { rx: -.62 });
    const f = overRim(0, .032, .004); box(b, .05, .056, .012, ...f.p, PL, { bevel: .003, rx: -.32 });
  });
  cups(b, F); quad(b, J); beard(b, F, 0x3a2a1d); on(b, J, 'body');
}
/* full beard: a lump of hair on the jaw that thins out to the skin at its edges */
function beard(b, F, hex) {
  const f = skullOf({}), C = lin(hex), c = [0, -.035, .012], P = [], N = [], I = [], K = [], grow = (nu, nv, A, hi, lo, thick) => { const i0 = P.length, m = nu + 1; for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) { const u = i / nu * 2 - 1, v = j / nv, a = u * A, y = lerp(hi(Math.abs(u)), lo(Math.abs(u)), v), d = unit([Math.sin(a), Math.tan(y), Math.cos(a)]), h = leave(f, c, d, .2), e = Math.min(1, 3.2 * (1 - Math.abs(u))) * Math.min(1, 3 * v) * (.75 + .5 * noise(i * 3.1, j * 2.3, 4)); P.push(add(h.p, h.n, -.002 + thick * e)); N.push(unit(add(h.n, [0, .3 - v * .5, 0]))); K.push(lerp(1.5, .8, v) * (.75 + .5 * noise(i * 1.7, j * 5.1, 1))); } for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) { const A = i0 + j * m + i; I.push(A, A + 1, A + m + 1, A, A + m + 1, A + m); } };
  grow(12, 4, 1.62, u => lerp(-.46, .2, u ** 1.4), u => lerp(-1.05, -.55, u ** 2), .013); grow(6, 2, .34, () => -.13, u => -.27 - .12 * u, .007);
  put(b, { P: P.map(p => at(F, ...p)), N: N.map(n => dirOf(F, ...n)), I }, (p, n, i) => C.map(v => v * K[i]), { rough: .9 });
}
/* ear defenders on arms from the rails, microphone on the left */
function cups(b, F) {
  const PL = 0x1f2022; carry(b, F, () => { for (const s of [-1, 1]) {
    b.lathe([[.039, -.026], [.045, -.014], [.041, 0]], s * .092, -.008, -.008, 0x1b1b1a, { axis: 'x', seg: 10, crease: .8, rough: .9, rz: s < 0 ? Math.PI : 0 }); b.lathe([[.045, 0], [.045, .021], [.03, .034], [.001, .035]], s * .092, -.008, -.008, 0x5c5641, { axis: 'x', seg: 10, crease: .7, rough: .65, rz: s < 0 ? Math.PI : 0 });
    box(b, .007, .062, .016, s * .13, .026, -.012, PL, { rz: s * .1 }); box(b, .012, .02, .03, s * .129, .06, -.012, PL); box(b, .006, .026, .03, s * .128, -.01, -.008, 0x3c382b);
  } }); cord(b, [[.115, -.034, .008], [.104, -.06, .05], [.06, -.072, .092], [.024, -.07, .106]].map(q => at(F, ...q)), .0032, PL, 4); carry(b, F, () => b.box(.018, .013, .013, .02, -.069, .106, 0x1a1a1a, { bevel: .004 }));
}
/* four-tube goggles: the inner pair looks ahead, the outer pair outwards; hung from the brow plate on a hinged arm */
export function quad(b, J) {
  const F = J.F.head, G = [0x1d1f21, 0, 0, .25, 0, .5], lens = [0x2b5a50, 0, 0, .55, 0, .08];
  for (const [x, z, yaw] of [[-.073, .131, -.46], [-.0275, .143, -.02], [.0275, .143, .02], [.073, .131, .46]]) carry(b, aim(at(F, x, .002, z), dirOf(F, Math.sin(yaw), -.04, Math.cos(yaw))), () => { b.lathe([[.001, -.03], [.0168, -.028], [.0175, .013], [.0212, .017], [.0212, .036], [.0172, .031]], 0, 0, 0, G, { seg: 10, crease: .6 }); b.lathe([[.0176, .031], [.001, .032]], 0, 0, 0, lens, { seg: 10 }); });
  carry(b, F, () => { for (const s of [-1, 1]) { box(b, .05, .02, .034, s * .049, .021, .129, G, { bevel: .004, ry: s * .26 }); box(b, .012, .02, .024, s * .02, .031, .133, G); } box(b, .062, .015, .022, 0, .038, .137, G, { bevel: .003 }); box(b, .024, .042, .016, 0, .06, .152, G, { bevel: .003, rx: -.12 }); box(b, .032, .022, .026, 0, .078, .149, G, { bevel: .003, rx: -.3 }); });
}
/* oxygen breathing set on the front: black shell, narrow at the top, the bottle across below it, hoses up to the mouthpiece */
export function rebreather(b, J, f) {
  const F = J.F.chest; let z = .1; carry(b, F, () => {
    stack(b, [[-.17, .2, .06, z], [-.155, .29, .115, z], [-.07, .32, .135, z], [.03, .29, .135, z], [.11, .23, .115, z], [.14, .16, .06, z]], 0, RUB); b.cyl(.026, .012, 0, .05, z + .138, BK, { rx: HP, seg: 12 });
    b.cyl(.045, .25, 0, -.215, z + .055, BK, { rz: HP, seg: 12 }); b.sph(.045, .125, -.215, z + .055, BK, { seg: 10 }); b.cyl(.0465, .025, .05, -.215, z + .055, 0xb89a2a, { rz: HP, seg: 12 }); b.box(.04, .04, .05, -.15, -.215, z + .055, STEEL, { bevel: 0 });
    b.tube([[-.09, .1, z + .06], [-.17, .2, z + .07], [-.15, .33, z + .07], [-.06, .385, z + .085], [.06, .385, z + .085], [.15, .33, z + .07], [.17, .2, z + .07], [.09, .1, z + .06]], .021, RUB, { seg: 8, n: 26 }); b.box(.07, .045, .05, 0, .385, z + .085, BK, { bevel: .008 });
  });
  for (const s of [-1, 1]) strap(b, J, f, s * .1, s * .1, .045, .01, 0x24262a, { a0: -.2, a1: 3.4 });
}
/* pair of long fins strapped to the back, blades up, a band of the side's colour round each */
export function fins(b, J, f) {
  signal(b, J, f); const F = J.F.chest, z = backZ(J, f) - .07;
  for (const s of [-1, 1]) carry(b, aim(at(F, s * .075, .02, z), dirOf(F, 0, 0, 1), dirOf(F, s * .16, 1, 0)), () => {
    stack(b, [[-.17, .06, .05, -.025], [-.14, .105, .07, -.035], [0, .11, .075, -.038], [.05, .115, .035, -.018], [.12, .14, .02, -.01], [.5, .2, .014, -.007], [.56, .17, .01, -.005]], 0, RUB, 5);
    for (const q of [-1, 1]) b.box(.014, .46, .034, q * .078, .27, 0, BK, { bevel: 0, rz: -q * .065 }); b.box(.19, .06, .03, 0, .4, 0, TEAM, { bevel: 0 });
  });
}
/* dive mask over the eyes */
export function mask(b, J) {
  on(b, J, 'head'); const F = J.F.head; carry(b, F, () => { pillow(b, .152, .09, .05, 0, .004, .098, BK, { e: 4, n: 12 }); b.box(.122, .056, .008, 0, .008, .124, [0x3b5560, 0, 0, .8, 0, .05], { bevel: .003 }); pillow(b, .04, .04, .04, 0, -.03, .122, BK, { e: 3 }); });
  for (const s of [-1, 1]) cord(b, [[s * .072, .006, .085], [s * .1, .012, .02], [s * .085, .02, -.07], [0, .022, -.128]].map(p => at(F, ...p)), .009, BK, 5);
}
