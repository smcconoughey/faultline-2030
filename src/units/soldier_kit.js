import { HP, lerp } from '../util.js';
import { add, sub, unit, dot, cross, at, dirOf, aim, frame, leave, put, noise, tubeMesh, shell, rimAt, pillow, carry, lin, on } from './figure.js';
import { strap, T4, TEAM } from './gear.js';

/* What tells soldiers apart from above: one big load for each job, and the one place where each army wears its team colour.
   J is the posed skeleton, f the surface the load rests on; loads return how far they stand off the back. */
const BK = 0x1b1c1e, RED = 0xb81c16, WHT = 0xd6d3c8, HC = [0, .012, -.008], ID = frame([0, 0, 0]);
const box = (b, w, h, d, x, y, z, col, o) => b.box(w, h, d, x, y, z, col, { bevel: 0, ...o });
const backZ = (J, f) => { const F = J.F.chest, o = at(F, 0, .2, 0); return -Math.hypot(...sub(leave(f, o, dirOf(F, 0, 0, -1), .45).p, o)); };
const slings = (b, J, f, hex = 0x4a4636) => { for (const s of [-1, 1]) strap(b, J, f, s * .1, s * .1, .045, .012, hex, { a0: .1, a1: 2.7 }); };
/* cloth sheet over fn(u, v) in frame F, lit from outside c; back: seen from both sides */
function sheet(b, F, nu, nv, fn, hex, o = {}) {
  const P = [], N = [], I = [], K = [], c = lin(hex), e = .01, m = nu + 1;
  for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) { const u = i / nu, v = j / nv, p = fn(u, v), n = unit(cross(sub(fn(u + e, v), fn(u - e, v)), sub(fn(u, v + e), fn(u, v - e)))), q = dot(n, sub(p, o.c || [0, 0, 0])) < 0 ? -1 : 1; P.push(at(F, ...p)); N.push(dirOf(F, n[0] * q, n[1] * q, n[2] * q)); K.push(o.shade ? o.shade(u, v) : 1); }
  for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) { const A = j * m + i; I.push(A, A + 1, A + m + 1, A, A + m + 1, A + m); }
  const w = { mat: o.mat ? () => o.mat : null, tile: o.tile ? () => o.tile : null, rough: o.rough ?? .92 }; put(b, { P, N, I }, (p, n, i) => c.map(q => q * K[i]), w);
  if (o.back) put(b, { P: P.map((p, i) => add(p, N[i], -.005)), N: N.map(n => n.map(q => -q)), I }, (p, n, i) => c.map(q => q * K[i] * .6), w);
}
const redCross = (b, M, k, plate) => carry(b, M, () => { if (plate) box(b, k * 1.35, k * 1.35, .008, 0, 0, 0, WHT); box(b, k, k * .32, .01, 0, 0, .004, RED); box(b, k * .32, k, .01, 0, 0, .004, RED); });

/* ---------------- team colour ---------------- */
/* recognition panel over the top of a pack: z its front face, d deep, yt the lid, w wide, hanging L down the back */
export const panel = (b, J, q, w) => { const n = q.length - 1; sheet(b, J.F.chest, 6, n, (u, v) => { const t = Math.min(n - .001, Math.max(0, v * n)), i = t | 0, k = t - i; return [(u - .5) * w, lerp(q[i][1], q[i + 1][1], k) - .012 * (2 * u - 1) ** 4, lerp(q[i][0], q[i + 1][0], k)]; }, 0xffffff, { mat: T4, c: [0, q[0][1] - .3, (q[0][0] + q[n][0]) / 2], shade: (u, v) => 1 - .1 * noise(u * 9, v * 5, 1), rough: .75, back: 1 }); };
export const drape = (b, J, z, d, yt, w, L = .13) => panel(b, J, [[z - .005, yt - .01], [z - .03, yt + .008], [z - d * .9, yt + .006], [z - d - .012, yt - .035], [z - d - .022, yt - .03 - L]], w);
/* patches lying over both shoulders */
export function caps(b, J, o = {}) {
  for (const [n, s] of [['L', 1], ['R', -1]]) { const F = J.F.chest, S = J[n], ax = unit(add(dirOf(F, s * .8, .75, 0), unit(sub(S.elbow, S.sh)), .3)), e1 = unit(cross(ax, dirOf(F, 0, 0, 1))), e2 = cross(ax, e1); on(b, J, 'arm' + n);
    sheet(b, ID, 12, 4, (u, v) => { const a = u * Math.PI * 2, t = .04 + v * (o.r || 1.2), d = add(add([ax[0] * Math.cos(t), ax[1] * Math.cos(t), ax[2] * Math.cos(t)], e1, Math.cos(a) * Math.sin(t)), e2, Math.sin(a) * Math.sin(t)); return add(leave(J.sleeve[n], S.sh, d, .3).p, d, v > .97 ? -.004 : o.off || .012); }, 0xffffff, { mat: T4, c: S.sh, rough: .75 }); }
  on(b, J, 'body');
}
/* panel on the crown of a helmet or cap with the half axes r */
export const crown = (b, J, r, hw = .08, hl = .105, off = .008) => { on(b, J, 'head'); sheet(b, J.F.head, 6, 8, (u, v) => { const d = unit([(u - .5) * 2 * Math.tan(hw / .12), 1, (v - .5) * 2 * Math.tan(hl / .13)]), k = 1 / Math.hypot(d[0] / r[0], d[1] / r[1], d[2] / r[2]) + (u < .02 || u > .98 || v < .02 || v > .98 ? -.004 : off); return add(HC, d, k); }, 0xffffff, { mat: T4, c: HC, rough: .7 }); on(b, J, 'body'); };
/* two broad bands from the chest over the shoulders and down the back */
export const yoke = (b, J, f, w = .085) => { for (const s of [-1, 1]) strap(b, J, f, s * .105, s * .1, w, .021, 0xffffff, { a0: .3, a1: 2.75, mat: T4, rough: .75 }); };
/* blanket roll over the left shoulder, tied at the right hip */
export function roll(b, J, r = .05) {
  const F = J.F.chest, pts = [], n = 24; for (let i = 0; i <= n; i++) { const a = i / n * Math.PI * 2, d = dirOf(F, ...unit([-Math.sin(a) * .8, Math.sin(a) * -.95, Math.cos(a)])), h = leave(J.trunk, at(F, 0, .16, 0), d, .5); pts.push(add(h.p, h.n, r * .8 + .008)); }
  put(b, tubeMesh(pts, pts.map((p, i) => r * (.94 + .1 * noise(i * 2.3, 1, 4))), 8), (p, q) => { const k = .74 + .3 * noise(p[0] * 40, p[1] * 40, p[2] * 40); return [k, k, k]; }, { mat: () => T4, rough: .9 });
  for (const i of [3, 9, 15, 21]) { const d = unit(sub(pts[i + 1], pts[i - 1])); put(b, tubeMesh([add(pts[i], d, -.012), add(pts[i], d, .012)], [r * 1.07, r * 1.07], 8), () => lin(0x2e2618), { rough: .9 }); }
}
/* cloth wound round the head in the team colour; long: hangs over the neck and shoulders */
export function wrapHead(b, J, o = {}) {
  on(b, J, 'head');
  if (o.long) { shell(b, J, { hex: 0xffffff, mat: () => T4, edge: th => { const c = Math.cos(th); return c > .5 ? rimAt(HC, .045, .1) : 2.3 + .35 * Math.min(1, .5 - c); }, off: (d, th, t) => .018 + .05 * t * t * (1 - Math.max(0, d[2])) + .008 * Math.sin(th * 9) * t, lip: .92, nl: 26, nr: 10, vary: 1, rough: .92 }); for (const y of [.07, .088]) { const p = []; for (let i = 0; i <= 16; i++) { const a = i / 16 * Math.PI * 2; p.push(at(J.F.head, Math.sin(a) * .103, y - .006 * Math.cos(a), Math.cos(a) * .123 - .01)); } put(b, tubeMesh(p, p.map(() => .01), 5), () => lin(BK), { rough: .8 }); } }
  else { shell(b, J, { hex: 0xffffff, mat: () => T4, edge: th => rimAt(HC, lerp(-.035, .04, Math.max(0, Math.min(1, (Math.cos(th) + .4) / 1.1)))), off: (d, th, t) => .02 + .038 * Math.abs(Math.sin(t * 6.5 + Math.sin(th) * 1.6 + th * .5)) * (1 - t * .3), lip: .92, nl: 22, nr: 13, vary: 1, rough: .95 });
    if (o.tail !== 0) sheet(b, J.F.head, 4, 5, (u, v) => [.03 + (u - .5) * (.09 + v * .05), .02 - v * .3, -.125 - .05 * Math.sin(v * 2.4) - .012 * Math.sin(u * 7 + v * 4)], 0xffffff, { mat: T4, c: [0, 0, 0], back: 1 }); }
  on(b, J, 'body');
}

/* ---------------- loads ---------------- */
/* white medical pack: its sloping back carries a red cross that reads from above. side: colour of the side pouches */
export function medpack(b, J, f, o = {}) {
  const F = J.F.chest, z = backZ(J, f), w = .4, h = o.hex ?? 0x6a6a52;
  carry(b, F, () => {
    b.ext([[z + .015, -.07], [z - .18, -.07], [z - .23, -.02], [z - .23, .17], [z - .11, .43], [z + .015, .43]], w, 0, 0, 0, [WHT, 0, 0, 0, 0, .9], { bevel: .016 });
    for (const s of [-1, 1]) { b.box(.022, .025, .2, s * .155, .435, z - .05, BK, { bevel: 0 }); box(b, .03, .2, .008, s * .16, .07, z - .233, 0x33342c); }
    box(b, .3, .012, .006, 0, .165, z - .235, 0x33342c);
  });
  carry(b, F, () => { for (const s of [-1, 1]) pillow(b, .1, .3, .17, s * (w / 2 + .035), .07, z - .11, h, { e: 5, n: 12 }); pillow(b, .24, .16, .06, 0, .045, z - .245, h, { e: 5 }); }, o.tile);
  const n = unit([0, .12, -.26]); redCross(b, aim(at(F, 0, .3 + n[1] * .004, z - .17 + n[2] * .004), dirOf(F, ...n), dirOf(F, 0, .26, .12)), .25);
  slings(b, J, f, o.strap); if (o.panel) drape(b, J, z, .1, .438, .36, .02); return .23;
}
/* moulded equipment case on a pack frame, the engineer's mark */
export function hardcase(b, J, f, o = {}) {
  const F = J.F.chest, z = backZ(J, f), w = o.w || .44, h = o.h || .5, d = .2, y = .16, Z = z - d / 2 - .012, hx = [o.hex || 0xc28d18, 0, 0, 0, 0, .55];
  carry(b, F, () => {
    b.box(w, h, d, 0, y, Z, hx, { bevel: .022 }); box(b, w + .008, h + .008, .014, 0, y, Z + .02, BK);
    for (const x of [-.13, 0, .13]) box(b, .035, h * .8, .012, x, y, Z - d / 2 - .004, hx); for (const x of [-1, 1]) for (const q of [-1, 1]) box(b, .075, .075, .06, x * (w / 2 - .032), y + q * (h / 2 - .032), Z - d / 2 + .024, BK);
    for (const x of [-.13, .13]) box(b, .05, .02, .05, x, y + h / 2 + .006, Z + .02, 0x3a3b3d); b.tube([[-.08, y + h / 2, Z + .02], [-.06, y + h / 2 + .05, Z + .02], [.06, y + h / 2 + .05, Z + .02], [.08, y + h / 2, Z + .02]], .011, BK, { seg: 5, n: 8, tension: .2 });
    box(b, .2, .1, .006, 0, y + .06, Z - d / 2 - .012, BK); box(b, .17, .03, .006, 0, y + .075, Z - d / 2 - .014, WHT); box(b, .11, .02, .006, -.03, y + .035, Z - d / 2 - .014, WHT);
  });
  slings(b, J, f, o.strap); if (o.panel) drape(b, J, z - .012, d, y + h / 2 + .012, .26, .1); return d + .04;
}
/* folding spade and a coil of firing cable hung on a load that stands d off the back */
export const digger = (b, J, f, d) => { const F = J.F.chest, z = backZ(J, f) - .1, st = [0x3d4042, 0, 0, .6, 0, .4]; carry(b, aim(at(F, -.28, .12, z), dirOf(F, -.3, 0, -1), dirOf(F, 0, 1, 0)), () => { box(b, .17, .22, .014, 0, .2, 0, st); b.box(.12, .12, .014, 0, .09, 0, st, { bevel: 0, rz: Math.PI / 4 }); b.cyl(.016, .42, 0, -.1, .008, 0x23241f, { seg: 7 }); box(b, .12, .024, .026, 0, -.31, .008, 0x23241f); }); carry(b, aim(at(F, .275, .1, z), dirOf(F, 1, 0, -.2), dirOf(F, 0, 1, 0)), () => { for (const [r, q] of [[.075, 0], [.09, .014], [.08, .03]]) b.torus(r, .013, 0, 0, q, 0xc8641a, { seg: 12 }); }); };
/* mine detector stowed upright on the left of the load, search ring above the head */
export function detector(b, J, f) {
  const F = J.F.chest, z = backZ(J, f), c = [0xb4a878, 0, 0, 0, 0, .7];
  carry(b, aim(at(F, .27, .1, z - .1), dirOf(F, .06, 1, -.12), dirOf(F, 0, 0, -1)), () => { b.cyl(.014, .95, 0, 0, .1, 0x2f302d, { rx: HP, seg: 7 }); b.torus(.16, .022, 0, .02, .6, c, { seg: 18, rx: .55 }); b.torus(.075, .012, 0, .02, .6, BK, { seg: 14, rx: .55 }); box(b, .3, .022, .02, 0, .02, .6, BK, { rx: .55 }); box(b, .022, .3, .02, 0, .02, .6, BK, { rx: .55 }); box(b, .07, .08, .16, 0, .03, -.16, 0x4a5238); box(b, .02, .06, .03, 0, .02, -.36, BK); });
}
/* flat aerial on a short mast beside the hacker's head */
export function aerial(b, J, f) {
  const F = J.F.chest, z = -.2, M = aim(at(F, -.2, .72, z - .04), dirOf(F, -.12, .75, -.66), dirOf(F, 0, .66, .75)); carry(b, F, () => { b.cyl(.014, .4, -.2, .5, z - .02, 0x2c2e30, { seg: 7 }); box(b, .1, .05, .06, -.17, .3, z - .02, 0x2c2e30); });
  carry(b, M, () => { b.box(.38, .38, .045, 0, 0, 0, [0xb9beb8, 0, 0, .1, 0, .5], { bevel: .012 }); box(b, .34, .34, .006, 0, 0, .024, 0x8e958f); for (const x of [-1, 0, 1]) for (const y of [-1, 0, 1]) box(b, .085, .085, .008, x * .108, y * .108, .027, 0xd0d4cd); box(b, .3, .012, .01, 0, -.18, .028, [0x40e8d8, 0, 0, 0, .8, .4]); });
}
/* demolition satchels stacked on the back, red cord looped through the tops */
export function satchels(b, J, f) {
  const F = J.F.chest, z = backZ(J, f) - .085, c = [0xa08a58, 0, 0, 0, 0, .95]; carry(b, F, () => {
    for (let i = 0; i < 4; i++) { const x = (i % 2 - .5) * .22, y = .02 + (i >> 1) * .24; b.box(.2, .215, .16, x, y, z, c, { bevel: .02 }); b.box(.206, .08, .168, x, y + .074, z, 0x86723f, { bevel: .015, rough: .95 }); for (const q of [-.05, .05]) box(b, .026, .22, .172, x + q, y, z, 0x3a2f1c); box(b, .07, .05, .006, x, y - .04, z - .087, WHT); }
    b.tube([[-.17, .36, z], [-.12, .46, z - .02], [-.04, .39, z], [.05, .48, z - .01], [.12, .4, z], [.18, .36, z - .02]], .011, 0xc22a1e, { seg: 5, n: 18 }); box(b, .46, .03, .175, 0, .14, z, 0x3a2f1c);
  }); slings(b, J, f, 0x43371f); return .2;
}
/* sawn planks roped across the back */
export function planks(b, J, f) {
  const F = J.F.chest, z = backZ(J, f) - .05; carry(b, aim(at(F, .02, .24, z), dirOf(F, .42, 1, -.1), dirOf(F, 0, 0, -1)), () => { [[-.115, 0, 1.5, .02], [0, .004, 1.62, -.03], [.115, 0, 1.44, .05], [-.06, .04, 1.4, .06], [.062, .042, 1.52, 0]].forEach(([x, y, L, o], i) => box(b, .108, .034, L, x, y, o, [[0xb98d52, 0xa97c44, 0xc49a60][i % 3], 0, 0, 0, 0, .85])); for (const q of [-.3, .22]) box(b, .36, .09, .03, 0, .02, q, 0x4a3a22); }); slings(b, J, f, 0x4a3a22); return .12;
}
/* wooden carrying frame with a load of cement sacks */
export function aframe(b, J, f) {
  const F = J.F.chest, z = backZ(J, f) - .03, w = 0x7a5a34; for (const s of [-1, 1]) { carry(b, aim(at(F, s * .16, .2, z), dirOf(F, -s * .09, 1, -.05), dirOf(F, 0, 0, -1)), () => b.cyl(.019, 1.15, 0, 0, .02, w, { rx: HP, seg: 7, rough: .8 })); carry(b, F, () => b.cyl(.016, .36, s * .17, -.1, z - .17, w, { rx: HP + .25, seg: 6, rough: .8 })); }
  carry(b, F, () => { for (const y of [-.02, .3, .62]) b.cyl(.013, .34 - y * .14, 0, y, z, w, { rz: HP, seg: 6 }); [[0, 0xb5ab93], [.13, 0xa99e84], [.26, 0xc0b69e], [.385, 0xafa48b]].forEach(([y, c], i) => pillow(b, .46 - i * .012, .135, .27, (i % 2 - .5) * .03, y, z - .17, c, { e: 3.4, n: 12, ry: (i % 2 - .5) * .12 })); for (const x of [-.12, .12]) box(b, .016, .56, .29, x, .18, z - .17, 0x8a7a50); }); slings(b, J, f, 0x4e3a22); return .32;
}

/* ---------------- clothing ---------------- */
/* torn camouflage cape down the back, open at the front, over a hood; cols: cape, then strips */
export function cape(b, J, cols, o = {}) {
  const F = J.F.chest, L = o.len || .78, W = o.w || 1, A = o.open || 1.9, S = (a, v) => { const q = Math.min(1, v / .22), r = v < .22 ? lerp(.1, .25, Math.sin(q * HP)) : lerp(.25, .34 * W, (v - .22) / .78), k = 1 + .05 * Math.sin(a * 7) * v; return [Math.sin(a) * r * k, .435 - (v < .22 ? .055 * (1 - Math.cos(q * HP)) : .055 + (v - .22) / .78 * L), -.02 - Math.cos(a) * (v < .22 ? lerp(.1, .2, q) : lerp(.2, .29 * W, (v - .22) / .78)) * k - (v > .22 ? .03 : .03 * q)]; };
  sheet(b, F, 16, 7, (u, v) => S(lerp(-A, A, u), v), cols[0], { c: [0, .1, 0], back: 1, tile: o.tile, shade: (u, v) => .72 + .4 * noise(u * 14, v * 6, 3) });
  const C = cols.map(lin), n = o.n ?? 110, P = [], N = [], I = [], K = []; for (let i = 0; i < n; i++) {
    const h = k => noise(i * 5.31 + k * 17.7, i * 2.93 + .5, k * 3.1) * 1.24 - .12, hem = i % 3 === 0, a = lerp(-A, A, (i * .618) % 1), v = hem ? .93 : .12 + .8 * h(2), p = S(a, v), d = unit([Math.sin(a), .1, -Math.cos(a)]), skip = o.clear && Math.abs(a) < .6 && p[1] > .05, t = unit([Math.cos(a), (h(4) - .5) * .8, Math.sin(a)]), l = (hem ? .1 : .13) + h(3) * .12, w = .035 + h(1) * .035, q = add(p, d, .008), e = add(add(q, d, l * (hem ? .35 : .28)), [0, -1, 0], l), j = P.length; if (skip) continue;
    for (const x of [add(q, t, -w / 2), add(q, t, w / 2), add(e, t, -w * .4), add(e, t, w * .3)]) { P.push(at(F, ...x)); N.push(dirOf(F, ...unit(add(d, [0, .5, 0])))); K.push(C[i % C.length].map(c => c * (P.length - j > 2 ? .85 : 1.12))); } I.push(j, j + 1, j + 2, j + 1, j + 3, j + 2, j, j + 2, j + 1, j + 1, j + 2, j + 3);
  }
  if (n) put(b, { P, N, I }, (p, m, i) => K[i].map(c => Math.min(1, c)), { rough: .95, both: 1 });
}
/* strips of cloth tied into a helmet net; H is what helmet() returned */
export function scrim(b, J, H, cols, n = 44) { on(b, J, 'head'); const F = J.F.head, C = cols.map(lin), P = [], N = [], I = [], K = []; for (let i = 0; i < n; i++) { const h = v => noise(i * 7.13 + v * 31, i * 3.7, v) * 1.2 - .1, m = H.P(i * 2.4, .004 + Math.sqrt(Math.max(0, h(2))) * .115, .001), a = h(4) * 6, t = unit([Math.cos(a), 0, Math.sin(a)]), l = .045 + h(3) * .035, w = .026, e = add(add(m.p, m.n, l * .55), [0, -1, 0], l * .8), j = P.length; for (const x of [m.p, add(m.p, t, w), e, add(e, t, w)]) { P.push(at(F, ...x)); N.push(dirOf(F, ...unit(add(m.n, [0, .6, 0])))); K.push(C[i % C.length].map(c => c * (P.length - j > 2 ? .85 : 1.1))); } I.push(j, j + 1, j + 2, j + 1, j + 3, j + 2, j, j + 2, j + 1, j + 1, j + 2, j + 3); } put(b, { P, N, I }, (p, m, i) => K[i], { rough: .95, both: 1 }); on(b, J, 'body'); }
/* big ear defenders worn under a cut-away helmet */
export const cups = (b, J, hex) => { on(b, J, 'head'); carry(b, J.F.head, () => { for (const s of [-1, 1]) { b.lathe([[.001, -.02], [.036, -.02], [.046, -.004], [.043, .016], [.028, .03], [.001, .031]], s * .092, -.01, -.008, hex, { axis: 'x', seg: 12, crease: .8, rough: .6, rz: s < 0 ? Math.PI : 0 }); box(b, .012, .05, .02, s * .106, .045, -.008, BK); } }); const p = [[.1, -.022, .012], [.08, -.06, .066], [.026, -.072, .104]].map(q => at(J.F.head, ...q)); put(b, tubeMesh(p, p.map(() => .004), 4), () => lin(BK), {}); on(b, J, 'body'); };
/* beret pulled down to the right */
export function beret(b, J, hex, badge) { on(b, J, 'head'); const f = J.F.head, M = f.clone().multiply(frame([-.012, .062, -.008], 0, -.06, .2)).scale({ x: 1, y: 1, z: 1.12 }); carry(b, M, () => { b.lathe([[.098, -.02], [.101, -.004], [.13, .018], [.136, .034], [.115, .052], [.06, .06], [.001, .061]], 0, 0, 0, [hex, 0, 0, 0, 0, .95], { axis: 'y', seg: 18, crease: 1 }); b.lathe([[.097, -.026], [.103, -.026], [.103, -.006], [.097, -.006]], 0, 0, 0, 0x2a2620, { axis: 'y', seg: 18, crease: .5 }); }); carry(b, f, () => box(b, .03, .035, .008, .04, .078, .118, badge || 0x3a4a6a, { rx: -.1, ry: .3 })); on(b, J, 'body'); }
/* peaked service cap: wide flat crown, dark band, black peak */
export function visorCap(b, J, hex, band) {
  on(b, J, 'head'); const f = J.F.head, M = f.clone().scale({ x: 1, y: 1, z: 1.18 }); carry(b, M, () => { b.lathe([[.099, .034], [.1, .072], [.142, .112], [.144, .122], [.128, .134], [.001, .14]], 0, 0, -.006, [hex, 0, 0, 0, 0, .92], { axis: 'y', seg: 20, crease: .6 }); b.lathe([[.1005, .036], [.103, .037], [.103, .068], [.1005, .07]], 0, 0, -.006, band, { axis: 'y', seg: 20, crease: .5 }); });
  sheet(b, f, 10, 3, (u, v) => { const a = lerp(-1.1, 1.1, u), e = Math.sqrt(Math.max(0, 1 - (a / 1.1) ** 2)); return [Math.sin(a) * (.1 + v * .035 * e), .04 - v * .03 * e, -.007 + Math.cos(a) * .118 + v * .065 * e]; }, 0x18181a, { c: [0, -.3, 0], back: 1, rough: .25 }); carry(b, f, () => { b.cyl(.017, .008, 0, .088, .13, 0xb89a3c, { rx: HP - .5, seg: 10, metal: .5 }); b.cyl(.01, .012, 0, .088, .131, RED, { rx: HP - .5, seg: 5 }); }); on(b, J, 'body');
}
/* steel face shield on an assault helmet */
export function visor(b, J, hex) {
  on(b, J, 'head'); const f = J.F.head, S = (A, y0, y1, k) => (u, v) => { const a = lerp(-A, A, u), y = lerp(y0, y1, v); return [Math.sin(a) * (.128 + k), y, Math.cos(a) * (.15 + k) - .008 + .012 * Math.sin(v * Math.PI)]; };
  sheet(b, f, 12, 5, S(1.05, .062, -.1, 0), hex, { mat: [0, 0, .35, 0], rough: .5, back: 1, c: [0, 0, 0] }); sheet(b, f, 8, 2, S(.6, .032, -.022, .006), 0x141a1c, { mat: [0, 0, .85, 0], rough: .08, c: [0, 0, 0] }); carry(b, f, () => { for (const s of [-1, 1]) b.cyl(.022, .02, s * .12, .045, .06, 0x2e3130, { rz: HP, seg: 10 }); }); on(b, J, 'body');
}
/* hard or quilted plates over the upper arms */
export const pads = (b, J, hex, tile) => { for (const [n, s] of [['L', 1], ['R', -1]]) { const S = J[n], F = J.F.chest, d = unit(sub(S.elbow, S.sh)), o = unit(add(dirOf(F, s * .95, .5, 0), d, -dot(dirOf(F, s * .95, .5, 0), d))); on(b, J, 'arm' + n); carry(b, aim(add(add(S.sh, d, .055), o, .075), o, d.map(v => -v)), () => { pillow(b, .17, .2, .05, 0, .01, 0, hex, { e: 5, n: 12 }); pillow(b, .15, .07, .04, 0, -.12, -.004, hex, { e: 5 }); }, tile); } on(b, J, 'body'); };
export { redCross, backZ };
