import { HP, lerp, sstep } from '../util.js';
import { add, sub, unit, at, dirOf, aim, frame, leave, wrap, mesh, put, carry, cone, ell, blend, dome, shell, rimAt, torso, lin, pillow, cord, tubeMesh, noise, skullOf, ring, clipped, on } from './figure.js';

/* Things worn on a figure: J is the posed skeleton with J.skin, the surface of the clothing. */
const BK = 0x1b1c1e, TEAM = [0xffffff, 1, 0, .1, 0, .7], T4 = [1, 0, 0, 0];
const mixv = (a, b, t) => add(a, sub(b, a), t);
/* frame on the clothing: z out of the surface, y up; ang 0 is the front, HP the left side */
export function spot(J, f, F, y, ang, off = 0) { const o = at(F, 0, y, 0), d = dirOf(F, Math.sin(ang), 0, Math.cos(ang)), h = leave(f, o, d, .45), n = unit(add(d, [h.n[0], h.n[1] * .4, h.n[2]], .6)); return aim(add(h.p, n, off), n, dirOf(F, 0, 1, 0)); }
/* band of cloth lying on the clothing through points { p, n } */
export function ribbon(b, pts, w, off, hex, o = {}) {
  const P = [], N = [], I = [], c = lin(hex), m = pts.length;
  pts.forEach((q, i) => { const d = unit(sub(pts[Math.min(i + 1, m - 1)].p, pts[Math.max(i - 1, 0)].p)), s = unit([d[1] * q.n[2] - d[2] * q.n[1], d[2] * q.n[0] - d[0] * q.n[2], d[0] * q.n[1] - d[1] * q.n[0]]); for (const [k, u, v] of [[-.5, 0, -.8], [-.46, 1, -.3], [.46, 1, .3], [.5, 0, .8]]) { P.push(add(add(q.p, s, w * k), q.n, u ? off : -.006)); N.push(unit(add(q.n, s, v))); } });
  for (let i = 0; i < m - 1; i++) for (let k = 0; k < 3; k++) { const A = i * 4 + k; I.push(A, A + 5, A + 1, A, A + 4, A + 5); }
  put(b, { P, N, I }, (p, n) => c, { tile: o.tile ? () => o.tile : null, mat: o.mat ? () => o.mat : null, rough: o.rough ?? .85 });
}
/* belt round the body in frame F */
export function belt(b, J, f, F, y, w, off, hex, o = {}) { if (f === J.skin && F === J.F.chest) f = J.trunk; const n = o.n || 14, pts = []; for (let i = 0; i <= n; i++) { const a = i / n * Math.PI * 2, d = dirOf(F, Math.sin(a), 0, Math.cos(a)), h = leave(f, at(F, 0, y + (o.tilt || 0) * Math.sin(a), 0), d, .45); pts.push({ p: h.p, n: d }); } ribbon(b, pts, w, off, hex, o); }
/* strap from the front over the shoulder at x and down the back */
export function strap(b, J, f, x, x2, w, off, hex, o = {}) { const F = J.F.chest, pts = [], n = 11, a0 = o.a0 ?? -.35, a1 = o.a1 ?? 3.4; for (let i = 0; i <= n; i++) { const t = i / n, a = lerp(a0, a1, t), h = leave(f, at(F, lerp(x, x2, t), .24, 0), dirOf(F, 0, Math.sin(a), Math.cos(a)), .45); pts.push({ p: h.p, n: h.n }); } ribbon(b, pts, w, off, hex, o); }
/* sling or satchel strap running across the body */
export function bandolier(b, J, f, w, off, hex, o = {}) { if (f === J.skin) { f = J.trunk; off += .005; } const F = J.F.chest, s = o.s || 1, pts = [], n = 22; for (let i = 0; i <= n; i++) { const a = i / n * Math.PI * 2, d = dirOf(F, ...unit([Math.sin(a) * .8 * s, Math.sin(a) * -.95, Math.cos(a)])), h = leave(f, at(F, 0, .16, 0), d, .5); pts.push({ p: h.p, n: h.n }); } ribbon(b, pts, w, off, hex, o); }

/* plate carrier cut from the shape of the chest itself; returns its surface so pouches can sit on it */
export function vest(b, J, o = {}) {
  const tint = o.hex ?? 0xffffff, c = J.F.chest, t = torso(J, { girth: o.girth }), y0 = o.y0 ?? .02, y1 = .375, e = c.clone().invert().elements, k = o.thick ?? .034, hole = [cone(at(c, .205, .32, -.01), at(c, .3, .28, 0), .1, .12), cone(at(c, -.205, .32, -.01), at(c, -.3, .28, 0), .1, .12), cone(at(c, 0, .43, -.01), at(c, 0, .5, .07), .072, .1)];
  const f = wrap(t, (x, y, z) => { const Y = e[1] * x + e[5] * y + e[9] * z + e[13]; let d = t(x, y, z) - k - .006 * sstep(.05, .2, Y); for (const h of hole) d = Math.max(d, -h(x, y, z)); return d; });
  f.lo = t.lo.map(v => v - .05); f.hi = t.hi.map(v => v + .05); const w = lin(tint), m = mesh(clipped(f, [[at(c, 0, y0, 0), dirOf(c, 0, -1, 0)], [at(c, 0, y1, 0), dirOf(c, 0, 1, 0)]]), o.h || .034);
  put(b, m, (p, n) => { const Y = e[1] * p[0] + e[5] * p[1] + e[9] * p[2] + e[13], a = lerp(.74, 1, sstep(y0, y0 + .1, Y)) * (J.ao ? Math.max(.6, J.ao(add(p, n, .03), n)) : 1); return w.map(v => v * a); }, { tile: o.tile ? () => o.tile : null, rough: .9 });
  const solid = wrap(t, (x, y, z) => t(x, y, z) - k - .004); solid.lo = f.lo; solid.hi = f.hi; J.vest = solid; return solid;
}
/* magazine pouches in a row across the stomach, magazines showing */
export function mags(b, J, f, tile, o = {}) {
  const n = o.n || 3, y = o.y ?? .1, sp = o.sp || .34, h = o.h || .125; for (let i = 0; i < n; i++) { const a = (i - (n - 1) / 2) * sp + (o.a || 0); carry(b, spot(J, f, J.F.chest, y, a, .012), () => { pillow(b, .074, h, .036, 0, 0, .006, o.hex || 0xffffff, { e: 6 }); b.box(.022, .05, .006, 0, h * .32, .027, BK, { bevel: 0 }); if (o.show !== 0) b.box(.056, .04, .022, 0, h * .5 + .012, .002, o.mag || BK, { bevel: 0 }); }, tile); }
}
export const pouch = (b, J, f, y, a, w, h, d, tile, o = {}) => carry(b, spot(J, f, o.F || J.F.chest, y, a, d * .3), () => { pillow(b, w, h, d, 0, 0, 0, o.hex || 0xffffff, { e: 5 }); pillow(b, w * 1.04, h * .4, d * 1.1, 0, h * .32, .002, o.lid || o.hex || 0xf0f0f0, { e: 5 }); b.box(.02, .022, .008, 0, h * .1, d * .54, BK, { bevel: 0 }); }, tile);
export const patch = (b, J, f, F, y, a, w, h, off = .008) => carry(b, spot(J, f, F, y, a, off), () => b.box(w, h, .006, 0, 0, 0, TEAM, { bevel: 0 }));
export function radio(b, J, f, a = .95, y = .27) { carry(b, spot(J, f, J.F.chest, y, a, .014), () => { b.box(.055, .12, .035, 0, 0, 0, [0x26282a, 0, 0, .2, 0, .6], { bevel: .006 }); b.cyl(.006, .3, .015, .2, -.004, BK, { seg: 5, rt: .5 }); b.cyl(.009, .02, -.012, .07, 0, BK, { seg: 6 }); }); }
/* rucksack: w,h,d; roll = bedroll under or over it; panel = team marker */
export function pack(b, J, f, tile, o = {}) {
  const c = k => { const h = o.hex ?? 0xffffff; return ((h >> 16) * k | 0) << 16 | ((h >> 8 & 255) * k | 0) << 8 | ((h & 255) * k | 0); };
  const F = J.F.chest, w = o.w || .3, h = o.h || .4, d = o.d || .17, y = o.y ?? .2, h0 = leave(f, at(F, 0, .2, 0), dirOf(F, 0, 0, -1), .45), z = -Math.hypot(...sub(h0.p, at(F, 0, .2, 0)));
  carry(b, F, () => {
    pillow(b, w, h, d, 0, y, z - d / 2 + .012, c(1), { e: 5, n: 16 }); pillow(b, w * 1.03, h * .3, d * 1.06, 0, y + h * .37, z - d / 2 + .008, c(.86), { e: 5, n: 16 });
    if (o.front !== 0) pillow(b, w * .66, h * .42, .07, 0, y - h * .16, z - d - .012, c(.94), { e: 5 }); if (o.side !== 0) for (const s of [-1, 1]) pillow(b, .075, h * .46, d * .66, s * (w / 2 + .024), y - h * .14, z - d / 2, c(.9), { e: 4 });
    for (const s of [-1, 1]) { b.box(.022, h * .5, .006, s * w * .26, y + h * .12, z - d - .001, BK, { bevel: 0 }); b.box(.028, .02, .012, s * w * .26, y + h * .2, z - d - .002, 0x35352f, { bevel: 0 }); }
    if (o.roll) b.lathe([[.001, -w * .56], [.05, -w * .56], [.062, -w * .5], [.062, w * .5], [.05, w * .56], [.001, w * .56]], 0, o.roll > 0 ? y + h * .56 : y - h * .56, z - d / 2 - .01, c(.8), { axis: 'x', seg: 12, crease: .7, rough: .95 });
    if (o.panel !== 0) b.box(w * .5, .07, .008, 0, y + h * .38, z - d - .012, TEAM, { bevel: 0 });
    if (o.whip) b.cyl(.006, .8, -w * .36, y + h * .5 + .4, z - d * .5, BK, { seg: 5, rt: .4 });
  }, tile);
  for (const s of [-1, 1]) strap(b, J, f, s * .1, s * .1, .045, .012, o.strap || 0x4a4636, { a0: .1, a1: 2.7 });
  return z - d;
}
export const armband = (b, J, n, t0 = .3, t1 = .52, o = {}) => { const S = J[n]; on(b, J, 'arm' + n); ring(b, J.sleeve[n], mixv(S.sh, S.elbow, t0), mixv(S.sh, S.elbow, t1), o.hex || 0xffffff, { mat: o.hex ? null : T4, rough: .75, cap: .086, off: o.off }); on(b, J, 'body'); };
export const kneepad = (b, J, n, hex) => { const S = J[n], up = unit(sub(S.hip, S.knee)), fw = unit(sub(S.knee, mixv(S.hip, S.ankle, .5))), z = Math.hypot(...sub(S.knee, mixv(S.hip, S.ankle, .5))) < .03 ? dirOf(S.foot, 0, 0, 1) : fw; on(b, J, 'shin' + n); carry(b, aim(S.knee, z, unit(add(up, unit(sub(S.knee, S.ankle))))), () => { pillow(b, .1, .135, .036, 0, -.01, .05, hex, { e: 3, n: 10 }); pillow(b, .066, .075, .028, 0, 0, .066, 0x35352f, { e: 3 }); }); for (const y of [.045, -.06]) { const c = add(S.knee, y > 0 ? up : unit(sub(S.ankle, S.knee)), Math.abs(y)); ring(b, J.leg[n], add(c, up, .011), add(c, up, -.011), 0x2a2a28, { n: 10, off: .007 }); } b.part('body'); };
export const holster = (b, J, n, hex) => { const S = J[n], s = n === 'L' ? 1 : -1, y = unit(sub(S.hip, S.knee)); on(b, J, 'leg' + n); carry(b, aim(mixv(S.hip, S.knee, .34), [s, 0, .05], y), () => { pillow(b, .07, .15, .035, 0, 0, .088, hex, { e: 5 }); b.box(.026, .06, .028, -.01, .09, .09, BK, { bevel: 0, rx: -.1 }); }); b.part('body'); };

/* ---------------- headgear ---------------- */
const HC = [0, .012, -.008];
const HEL = {
  /* rim height above the ear line at the brow, the ear and the nape; half width, height, depth; brim flare */
  ach: [.038, -.024, -.046, .114, .136, .13, .05], high: [.04, .03, -.034, .11, .134, .13, .02], mk7: [.036, -.012, -.046, .117, .139, .133, .06], b47: [.037, .004, -.04, .113, .136, .131, .03], steel: [.03, -.004, -.026, .121, .137, .136, .2], qgf: [.036, -.014, -.04, .116, .137, .131, .1],
};
export function helmet(b, J, type, o = {}) {
  const [f, s, k, ra, rb, rc, fl] = HEL[type], F = J.F.head, y = th => { const c = Math.cos(th); return c > 0 ? lerp(s, f, c ** (type === 'high' ? .55 : .9)) : lerp(s, k, (-c) ** (type === 'high' ? .5 : .8)); };
  const R = d => 1 / Math.hypot(d[0] / ra, d[1] / rb, d[2] / rc), rad = (d, th, t) => R(d) * (1 + fl * t ** 7), edge = th => rimAt(HC, y(th), Math.hypot(ra * Math.sin(th), rc * Math.cos(th)));
  const sh = shell(b, J, { hex: o.hex || 0xffffff, tile: o.tile, edge, rad, off: () => 0, lip: .93, nl: 22, nr: 7, rough: o.tile ? .9 : .5 });
  /* point on the shell: th round it, up = metres above the rim */
  const P = (th, up, out = 0) => { const h = y(th) + up, r0 = Math.hypot(ra * Math.sin(th), rc * Math.cos(th)), ph = Math.atan2(Math.sqrt(Math.max(.0004, 1 - ((h - HC[1]) / rb) ** 2)) * r0, h - HC[1]), d = [Math.sin(ph) * Math.sin(th), Math.cos(ph), Math.sin(ph) * Math.cos(th)], q = R(d) * (1 + fl * Math.min(1, ph / rimAt(HC, y(th), r0)) ** 7) + out; return { p: add(HC, d, q), n: unit([d[0] / ra / ra, d[1] / rb / rb, d[2] / rc / rc]) }; };
  const strip = (up, w, hex, mat, th0 = 0, th1 = Math.PI * 2, n = 18, off = .005) => { const c = []; for (let i = 0; i <= n; i++) c.push(P(lerp(th0, th1, i / n), up)); carryRibbon(b, F, c, w, off, hex, mat); };
  if (o.band !== 0) strip(o.goggles ? .078 : .034, o.goggles ? .034 : .042, 0xffffff, T4);
  const jaw = o.strap ?? 0x2b2a24; for (const q of [-1, 1]) { const a = P(q * 1.2, .004, -.006).p, c = P(q * 2.1, .004, -.006).p, j = [q * .062, -.062, .012], e = [q * .02, -.108, .064]; cord(b, [a, j, e, [0, -.114, .07]].map(v => at(F, ...v)), .0048, jaw, 4); cord(b, [c, j].map(v => at(F, ...v)), .0045, jaw, 4); }
  carry(b, F, () => {
    if (o.nvg) { const m = P(0, .045), g = 0x232426; b.box(.034, .04, .014, m.p[0], m.p[1], m.p[2] + .004, g, { bevel: 0, rx: -.45 }); if (o.nvg > 1) { b.box(.02, .02, .04, 0, m.p[1] + .024, m.p[2] + .018, g, { bevel: 0, rx: -.3 }); for (const q of [-1, 1]) { b.cyl(.017, .06, q * .023, m.p[1] + .04, m.p[2] + .035, g, { seg: 9, rx: HP - .5 }); b.cyl(.0145, .008, q * .023, m.p[1] + .053, m.p[2] + .062, [0x6a5a28, 0, 0, .9, 0, .1], { seg: 9, rx: HP - .5 }); } b.box(.05, .018, .022, 0, m.p[1] + .036, m.p[2] + .016, g, { bevel: 0, rx: -.4 }); } }
    if (o.rails) for (const q of [-1, 1]) { const m = P(q * HP, .02); b.box(.01, .02, .11, m.p[0] + q * .003, m.p[1], m.p[2], 0x2a2b2d, { bevel: 0, rz: q * .2 }); if (o.light && q > 0) b.cyl(.009, .055, m.p[0] + .014, m.p[1] + .004, m.p[2] + .045, BK, { seg: 7, rx: HP }); }
    if (o.box) { const m = P(Math.PI, .05); b.box(.06, .04, .024, 0, m.p[1], m.p[2] - .008, 0x2f302c, { bevel: 0, rx: .35 }); }
    if (o.star) { const m = P(0, .042); b.cyl(.015, .006, 0, m.p[1], m.p[2] + .002, 0xb8983c, { rx: HP - .3, seg: 12, metal: .4 }); b.cyl(.009, .008, 0, m.p[1], m.p[2] + .003, 0xa82018, { rx: HP - .3, seg: 5 }); }
    if (o.cross) for (const q of [HP, -HP]) { const m = P(q, .055), sx = Math.sign(q); b.box(.005, .052, .052, m.p[0] + sx * .003, m.p[1], m.p[2], 0xeceae2, { bevel: 0, rz: sx * .32 }); b.box(.006, .038, .012, m.p[0] + sx * .005, m.p[1], m.p[2], 0x12803c, { bevel: 0, rz: sx * .32 }); b.box(.006, .012, .038, m.p[0] + sx * .005, m.p[1], m.p[2], 0x12803c, { bevel: 0, rz: sx * .32 }); }
  });
  if (o.goggles) { strip(.036, .02, 0x1d1d1c, null, .55, Math.PI * 2 - .55, 20, .006); const c = []; for (let i = 0; i <= 8; i++) c.push(P(lerp(-.62, .62, i / 8), .038)); carryRibbon(b, F, c, .046, .02, 0x202122, null); const g = []; for (let i = 0; i <= 8; i++) g.push(P(lerp(-.5, .5, i / 8), .039, .001)); carryRibbon(b, F, g, .032, .023, o.goggles === 1 ? 0x59503a : o.goggles, [0, 0, .9, 0], .12); }
  /* loose strips of cloth tied into the cover */
  if (o.scrim) for (let i = 0; i < 46; i++) { const h = v => noise(i * 7.13 + v * 31, i * 3.7, v), m = P(h(1) * 9, .012 + h(2) * .1, .002), c = lin([0x5e6640, 0x8c8058, 0x4c5236, 0xa89a6c][i & 3]); tuft(b, F, m.p, m.n, .03 + h(3) * .025, .016, c, h(4) * 6); }
  return { P, rim: y };
}
function carryRibbon(b, F, pts, w, off, hex, mat, rough = .7) { ribbon(b, pts.map(q => ({ p: at(F, ...q.p), n: dirOf(F, ...q.n) })), w, off, hex, { mat, rough }); }
/* one hanging strip seen from both sides */
function tuft(b, F, p, n, L, w, c, a) { const t = unit([Math.cos(a), 0, Math.sin(a)]), q = [p, add(p, t, w), add(add(p, n, L * .45), [0, -1, 0], L), add(add(add(p, n, L * .35), t, w * .8), [0, -1, 0], L * .85)].map(v => (F ? at(F, ...v) : v)), nn = unit(add(F ? dirOf(F, ...n) : n, [0, .7, 0])); put(b, { P: q, N: [nn, nn, nn, nn], I: [0, 1, 2, 1, 3, 2, 0, 2, 1, 1, 2, 3] }, (v, m, i) => c.map(k => k * (i > 1 ? .8 : 1.1)), { rough: .95, both: 1 }); }
/* ghillie cape: strips of jute and scrim over the head, shoulders and back */
export function ghillie(b, J, cols, count = 300) {
  const c = J.F.chest, C = cols.map(lin), f = skullOf({}), over = J.parts ? blend([J.skin, J.sleeve.L, J.sleeve.R], .03) : J.skin; let k = 0;
  for (let i = 0; k < count && i < count * 3; i++) { const h = v => noise(i * 5.31 + v * 17.7, i * 2.93 + .5, v * 3.1) * 1.24 - .12, hd = i % 3 === 0, th = h(1) * 6.3 * 1.5, y = h(2); if (hd) { const d = unit([Math.sin(th), .15 + y * 1.5, Math.cos(th)]); if (d[2] > .55 && d[1] < .55) continue; const l = leave(f, [0, .012, -.008], d, .2); on(b, J, 'head'); tuft(b, J.F.head, add(l.p, d, .012), d, .06 + h(3) * .05, .02, C[i % C.length], h(4) * 6); } else { const d = dirOf(c, Math.sin(th), (y - .3) * 1.1, Math.cos(th)), l = leave(over, at(c, 0, .26, 0), d, .5); if (dirOf(c, 0, 0, 1)[2] * d[2] > .55 && y < .75) continue; const sd = J.sleeve.L(...l.p), se = J.sleeve.R(...l.p), bo = J.skin(...l.p); on(b, J, sd < bo && sd < se ? 'armL' : se < bo ? 'armR' : 'body'); tuft(b, null, add(l.p, l.n, .006), l.n, .08 + h(3) * .09, .026, C[i % C.length], h(4) * 6); } k++; }
  on(b, J, 'body');
}
export function cap(b, J, o) {
  /* patrol cap, flat cap or hard hat: crown plus a peak */
  const F = J.F.head, hard = o.hard, wide = o.flat && o.flat < .133, ra = hard ? .108 : wide ? .095 : .0855, rb = o.h || (hard ? .128 : .122), rc = hard ? .13 : wide ? .12 : .109, up = o.up ?? .036, y = th => up - .012 * (1 - Math.cos(th)) * .5, R = d => { const a = 1 / Math.hypot(d[0] / ra, d[2] / rc, 1e-3), q = 1 / Math.hypot(d[0] / ra, d[1] / rb, d[2] / rc); return o.flat ? Math.min(q * 1.14, (o.flat) / Math.max(.05, d[1])) : q; };
  shell(b, J, { hex: o.hex, tile: o.tile, edge: th => rimAt(HC, y(th), Math.hypot(ra * Math.sin(th), rc * Math.cos(th))), rad: R, off: () => 0, lip: .96, nl: 24, nr: 8, rough: hard ? .35 : .92, mat: o.mat });
  const P = [], N = [], I = [], n = 10, L = o.peak ?? .062, wA = o.wide || 1.05; for (let i = 0; i <= n; i++) { const a = lerp(-wA, wA, i / n), e = Math.sqrt(Math.max(0, 1 - (a / wA) ** 2)); for (const q of [0, 1]) { P.push([Math.sin(a) * (ra * .985 + q * L * e * .5), up - .001 - q * .02 * e - .006, HC[2] + Math.cos(a) * (rc * .985) + q * L * e]); N.push([0, 1, .15]); } } for (let i = 0; i < n; i++) { const A = i * 2; I.push(A, A + 1, A + 3, A, A + 3, A + 2); } const m = P.length; for (let i = 0; i < m; i++) { P.push(add(P[i], [0, -.005, 0])); N.push([0, -1, 0]); } for (let i = 0; i < n; i++) { const A = m + i * 2; I.push(A, A + 3, A + 1, A, A + 2, A + 3, i * 2 + 1, A + 1, A + 3, i * 2 + 1, A + 3, i * 2 + 3); }
  const c = lin(o.peakHex || o.hex); if (L) put(b, { P: P.map(p => at(F, ...p)), N: N.map(v => dirOf(F, ...unit(v))), I }, (p, q) => c.map(v => v * (q[1] < 0 ? .5 : 1)), { tile: o.tile ? () => o.tile : null, rough: hard ? .35 : .9 });
  if (o.band) { const pts = []; for (let i = 0; i <= 24; i++) { const th = i / 24 * Math.PI * 2, ph = rimAt(HC, y(th) + .014, Math.hypot(ra * Math.sin(th), rc * Math.cos(th))), d = [Math.sin(ph) * Math.sin(th), Math.cos(ph), Math.sin(ph) * Math.cos(th)]; pts.push({ p: add(HC, d, R(d)), n: unit([d[0], .1, d[2]]) }); } carryRibbon(b, F, pts, .028, .003, 0xffffff, o.band === 1 ? T4 : null); }
  if (hard) carry(b, F, () => { for (const x of [-.018, .018]) b.box(.008, .012, .15, x, .137, -.012, o.hex, { bevel: 0, rough: .35 }); });
}
/* wrapped cloth round the neck; k thickens it */
export function scarf(b, J, hex, o = {}) {
  const k = o.k || 1, c = add(J.neck, dirOf(J.F.chest, 0, 1, 0), o.y ?? .012), fs = []; for (let i = 0; i < 9; i++) { const a = i / 9 * 6.2832, a2 = (i + 1) / 9 * 6.2832, q = (t, i) => add(c, [Math.sin(t) * .068, (Math.cos(t) > 0 ? -.03 * Math.cos(t) : .012) + (i % 2) * .008, Math.cos(t) * .066 + .008]); fs.push(cone(q(a, i), q(a2, i + 1), .032 * k, .032 * k)); }
  if (o.bib) fs.push(cone(add(c, [0, -.05, .075]), add(c, [0, -.17, .1]), .055, .012)); if (o.tail) fs.push(cone(add(c, [.05, -.02, -.08]), add(c, [.08, -.24, -.13]), .034, .02));
  const f = blend(fs, .02), g = wrap(f, (x, y, z) => f(x, y, z) + .011 * (Math.abs(noise(x * 22, y * 42 + x * 12, z * 22) * 2 - 1) - .5)), C = lin(hex), D = lin(o.alt || hex);
  put(b, mesh(g, .028), (p, n) => { const q = o.alt && noise(p[0] * 70, p[1] * 70, p[2] * 70) > .55 ? D : C, a = .62 + .38 * noise(p[0] * 30, p[1] * 60, p[2] * 30); return q.map(v => v * a); }, { rough: .95, tile: o.tile ? () => o.tile : null, mat: o.mat ? () => o.mat : null });
}
/* cloth wound round the head, optionally over the mouth */
export function turban(b, J, hex, o = {}) {
  const c = J.F.head, f = (d, th, t) => .012 + .024 * Math.abs(Math.sin(t * 7.5 + Math.sin(th) * 1.6 + th * .5)) * (1 - t * .35); shell(b, J, { hex, edge: th => rimAt(HC, lerp(-.03, .036, sstep(-.4, .7, Math.cos(th)))), off: f, lip: .92, nl: 22, nr: 13, vary: 1, tile: o.tile, rough: .95 });
  if (o.veil) { const m = blend([cone([-.062, -.052, .01], [0, -.058, .1], .028, .022), cone([.062, -.052, .01], [0, -.058, .1], .028, .022), cone([-.045, -.095, .0], [0, -.105, .062], .034, .032), cone([.045, -.095, .0], [0, -.105, .062], .034, .032), cone([-.05, -.07, -.05], [.05, -.07, -.05], .036, .036)], .03), C = lin(hex), g = wrap(m, (x, y, z) => m(x, y, z) + .008 * (Math.abs(noise(x * 24, y * 50, z * 24) * 2 - 1) - .5)), k = mesh(g, .026); put(b, { P: k.P.map(p => at(c, ...p)), N: k.N.map(n => dirOf(c, ...n)), I: k.I }, (p, n) => { const a = .66 + .34 * noise(p[0] * 40, p[1] * 80, p[2] * 40); return C.map(v => v * a); }, { rough: .95, tile: o.tile ? () => o.tile : null }); }
}
export function hood(b, J, hex, o = {}) { shell(b, J, { hex, tile: o.tile, c: [0, .0, -.012], edge: th => { const c = Math.cos(th); return c > .72 ? lerp(1.32, .98, sstep(.72, 1, c)) : lerp(2.35, 1.32, sstep(.3, .72, c)); }, off: (d, th, t) => .026 + .02 * Math.max(0, d[2]) + .007 * Math.sin(th * 5 + t * 6) + .016 * t * Math.max(0, -d[2]), lip: .88, nl: 24, nr: 9, rough: .95 }); }
/* wraparound eye protection */
export function glasses(b, J, o = {}) {
  const F = J.F.head, n = 12, P = [], N = [], I = [], H = o.h || .0175, G = o.gog ? .012 : 0; for (let i = 0; i <= n; i++) { const x = lerp(-.066, .066, i / n), z = .1035 + G - Math.abs(x) ** 2.2 * 15, notch = Math.max(0, 1 - Math.abs(x) / .014); for (const [k, y] of [[0, .004 - H * (1 - notch * .75)], [1, .002], [2, .004 + H * .85]]) { P.push([x, y, z - (k === 1 ? 0 : .003)]); N.push(unit([x * 11, (k - 1) * .25, 1])); } }
  for (let i = 0; i < n; i++) for (const k of [0, 1]) { const A = i * 3 + k; I.push(A, A + 3, A + 4, A, A + 4, A + 1); } const c = lin(o.hex || 0x15171a);
  put(b, { P: P.map(p => at(F, ...p)), N: N.map(v => dirOf(F, ...v)), I }, () => c, { rough: .08, mat: () => [0, 0, .85, 0] }); for (const s of [-1, 1]) cord(b, [[s * .064, .008, .07], [s * .0785, .007, .03], [s * .079, .002, -.02]].map(p => at(F, ...p)), o.gog ? .007 : .0032, 0x17181a, 4);
}
export function headset(b, J, hex = 0x3e4235, o = {}) { carry(b, J.F.head, () => { for (const s of [-1, 1]) { b.lathe([[.001, -.016], [.03, -.016], [.036, -.004], [.034, .012], [.022, .022], [.001, .022]], s * .086, -.008, -.008, hex, { axis: 'x', seg: 10, crease: .8, rough: .7, rz: s < 0 ? Math.PI : 0 }); if (o.band) b.tube([[s * .088, .02, -.008], [s * .096, .09, -.008], [s * .06, .137, -.008], [0, .148, -.008]], .006, BK, { seg: 5, n: 8 }); } }); if (o.mic !== 0) cord(b, [[.09, -.022, .012], [.076, -.058, .064], [.026, -.07, .101]].map(p => at(J.F.head, ...p)), .0032, BK, 4); }
export { TEAM, T4 };
