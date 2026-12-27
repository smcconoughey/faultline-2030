/* Shared parts for the US, UK and Ashfall models in west_ground.js, west_air.js and west_ash.js. */
import * as THREE from 'three';
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { RUB, STEEL } from './common.js';

export const TAU = PI * 2;
/* faction paint at full, three-quarter and half strength: tops, flanks, recesses */
export const P2 = [0xd2d2d2, 0, 1, .15, 0, .66], P3 = [0xa2a2a2, 0, 1, .15, 0, .7];
export const LAMP = [0xfff2c0, 0, 0, 0, 1, .3], TAIL = [0xd8200e, 0, 0, 0, .5, .4], AMB = [0xff9a20, 0, 0, 0, .5, .4], BEACON = [0xffa020, 0, 0, 0, 1.4, .3];
export const GUNM = [0x26282a, 0, 0, .75, 0, .42], HOLE = [0x08090a, 0, 0, 0, 0, .95], CHROME = [0xa9afb4, 0, 0, .9, 0, .25];
export const SENS = [0x16242e, 0, 0, .9, 0, .08], OPT = [0x3a1a14, 0, 0, .9, 0, .1];

/* lathe with its profile put in the winding order that faces outward, whichever way it was listed */
export const lat = (b, pr, x, y, z, col, o) => { let A = 0; pr.forEach((p, i) => { const q = pr[(i + 1) % pr.length]; A += p[0] * q[1] - q[0] * p[1]; }); return b.lathe(A < 0 ? pr.slice().reverse() : pr, x, y, z, col, o); };

/* ---------------- faceted armour ---------------- */
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], len = a => Math.hypot(...a);
const crs = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], unit = a => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }, mad = (a, b, k) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
/* faces of the convex hull of a handful of points: outward normal and corner indices in order */
function hullFaces(P) {
  const n = P.length, F = [], E = 4e-4;
  for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) for (let k = j + 1; k < n; k++) {
    let N = crs(sub(P[j], P[i]), sub(P[k], P[i])); if (len(N) < 1e-7) continue; N = unit(N); let d = dot(N, P[i]), a = 0, c = 0;
    for (const q of P) { const s = dot(N, q) - d; if (s > E) a++; else if (s < -E) c++; if (a && c) break; }
    if (a && c) continue; if (a) { N = N.map(v => -v); d = -d; }
    if (F.some(f => dot(f.N, N) > .99999 && [i, j, k].every(q => Math.abs(dot(f.N, P[q]) - f.d) < E * 2))) continue;
    /* corners: gift-wrapped in the plane */
    const u = unit(sub(P[j], P[i])), v = crs(N, u), q = P.map((p, id) => ({ id, x: dot(p, u), y: dot(p, v), on: Math.abs(dot(N, p) - d) < E * 2 })).filter(p => p.on).sort((p, r) => p.x - r.x || p.y - r.y);
    const half = l => { const o = []; for (const p of l) { while (o.length > 1 && (o[o.length - 1].x - o[o.length - 2].x) * (p.y - o[o.length - 2].y) - (o[o.length - 1].y - o[o.length - 2].y) * (p.x - o[o.length - 2].x) <= 1e-7) o.pop(); o.push(p); } o.pop(); return o; };
    F.push({ N, d, v: half(q).concat(half(q.slice().reverse())).map(p => p.id) });
  }
  return F;
}
/* convex solid through the given corners with every edge chamfered by `bv` */
export function cv(b, pts, col, o = {}) {
  const P = []; for (const p of pts) if (!P.some(q => len(sub(p, q)) < 1e-3)) P.push(p);
  const F = hullFaces(P), bv = o.bv ?? .025, pos = [], ed = [], tri = (p, q, r, f) => { pos.push(...p, ...q, ...r); ed.push(f, f, f); };
  const poly = (L, N, f) => { const m = dot(crs(sub(L[1], L[0]), sub(L[2], L[0])), N) < 0 ? L.slice().reverse() : L; for (let i = 1; i < m.length - 1; i++) tri(m[0], m[i], m[i + 1], f); };
  for (const f of F) {
    const n = f.v.length; let c = [0, 0, 0]; for (const i of f.v) c = mad(c, P[i], 1 / n);
    const e = f.v.map((i, k) => { const t = unit(sub(P[f.v[(k + 1) % n]], P[i])); return crs(f.N, t); }); let r = 1e9; f.v.forEach((i, k) => { r = Math.min(r, Math.abs(dot(e[k], sub(c, P[i])))); });
    const w = Math.min(bv, r * .55); f.in = {};
    f.v.forEach((i, k) => { const a = e[(k + n - 1) % n], q = e[k], D = 1 + dot(a, q); f.in[i] = D < .08 ? mad(P[i], unit(sub(c, P[i])), w) : mad(mad(P[i], a, w / D), q, w / D); });
    poly(f.v.map(i => f.in[i]), f.N, 0);
  }
  const E = new Map(), V = new Map();
  for (const f of F) f.v.forEach((i, k) => { const j = f.v[(k + 1) % f.v.length], K = i < j ? i + '_' + j : j + '_' + i; (E.get(K) || E.set(K, []).get(K)).push(f); (V.get(i) || V.set(i, []).get(i)).push(f); });
  if (bv) for (const [K, fs] of E) { if (fs.length !== 2) continue; const [i, j] = K.split('_').map(Number), [A, B] = fs; poly([A.in[i], A.in[j], B.in[j], B.in[i]], unit(mad(A.N, B.N, 1)), 1); }
  if (bv) for (const [i, fs] of V) { if (fs.length < 3) continue; let N = [0, 0, 0]; for (const f of fs) N = mad(N, f.N, 1); N = unit(N); const u = unit(crs(N, Math.abs(N[1]) < .9 ? [0, 1, 0] : [1, 0, 0])), v = crs(N, u); poly(fs.map(f => ({ p: f.in[i], a: Math.atan2(dot(f.N, v), dot(f.N, u)) })).sort((p, q) => p.a - q.a).map(q => q.p), N, 1); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('aEdge', new THREE.Float32BufferAttribute(ed, 1)); g.computeVertexNormals();
  return b._add(g, col, o.x || 0, o.y || 0, o.z || 0, 1, 1, 1, o);
}
/* corners given for the right side only: the solid spans both sides / one solid each side */
export const mir = pts => pts.concat(pts.map(q => [-q[0], q[1], q[2]]));
export const cvm = (b, pts, col, o) => cv(b, mir(pts), col, o);
export const cv2 = (b, pts, col, o) => { for (const s of [1, -1]) cv(b, pts.map(q => [s * q[0], q[1], q[2]]), col, o); };
/* side outline [[z, y]...] given a width that may change per corner: x = half width of that corner */
export const slabX = (b, prof, x0, x1, col, o) => cv(b, prof.flatMap(([z, y, a = x0, c = x1]) => [[a, y, z], [c, y, z]]), col, o);
/* flat plate lying on a sloped plane: centre c, along-slope tilt rx */
export const plate = (b, w, d, x, y, z, col, o = {}) => b.box(w, o.h ?? .03, d, x, y, z, col, { bevel: Math.min(.01, (o.h ?? .03) * .4), ...o });

/* ---------------- running gear ---------------- */
/* belt wrapped round pulleys [[z, y, r]...] listed rear-bottom, front-bottom, then back over the top */
export function belt(b, x, tw, pul, th = .075, pitch = .16, sag = 0) {
  const n = pul.length, loop = [], T = pul.map((p, i) => { const q = pul[(i + 1) % n], dz = q[0] - p[0], dy = q[1] - p[1]; return Math.atan2(dy, dz) + Math.asin((p[2] - q[2]) / Math.hypot(dz, dy)) - HP; });
  pul.forEach((p, i) => { let a0 = T[(i + n - 1) % n], a1 = T[i]; while (a1 < a0 - 1e-6) a1 += TAU; const k = Math.max(1, Math.ceil((a1 - a0) / .32)); for (let j = 0; j <= k; j++) { const a = a0 + (a1 - a0) * j / k; loop.push([p[0] + Math.cos(a) * p[2], p[1] + Math.sin(a) * p[2]]); } });
  if (sag) { const y1 = Math.max(...loop.map(p => p[1])), k = loop.findIndex((p, i) => { const q = loop[(i + 1) % loop.length]; return p[1] > sag && q[1] > sag && p[0] - q[0] > 1; }), A = loop[k], B = loop[(k + 1) % loop.length], add = []; for (let i = 1; i < 12; i++) { const t = i / 12, e = Math.min(1, t * 4.2, (1 - t) * 4.2), h = A[1] + (B[1] - A[1]) * t; add.push([A[0] + (B[0] - A[0]) * t, h + (sag - h) * e * e * (3 - 2 * e)]); } loop.splice(k + 1, 0, ...add); }
  b.band(loop, th, tw, x, RUB, { rough: .92 });
  let acc = 0;
  for (let i = 0; i < loop.length; i++) {
    const p = loop[i], q = loop[(i + 1) % loop.length], dz = q[0] - p[0], dy = q[1] - p[1], L = Math.hypot(dz, dy), ang = Math.atan2(dy, dz);
    for (acc += L; acc >= pitch; acc -= pitch) { const t = Math.min(1, Math.max(0, 1 - (acc - pitch) / L)); b.box(tw + .04, .045, pitch * .56, x, p[1] + dy * t, p[0] + dz * t, STEEL, { rx: -ang }); }
  }
}
/* rubber-tyred steel road wheel with a dished disc, hub and bolt ring; lo = the cheap one for behind skirts */
export function road(b, x, y, z, r, w, s, col = P2, lo) {
  lat(b, [[r * .76, -w / 2], [r * .96, -w / 2], [r, -w * .4], [r, w * .4], [r * .96, w / 2], [r * .76, w / 2]], x, y, z, RUB, { axis: 'x', seg: lo ? 14 : 20, crease: .6 });
  const f = s * w; lat(b, [[r * .78, -w * .4], [r * .78, w * .4]].map(([a, t]) => [a, t]).concat([[r * .7, w * .44], [r * .52, w * .2], [r * .3, w * .16], [r * .26, w * .4], [.001, w * .44]]).map(([a, t]) => [a, t * s]), x, y, z, col, { axis: 'x', seg: lo ? 12 : 18, crease: .5 });
  if (!lo) for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; b.cyl(r * .05, .03, x + f * .24, y + Math.sin(a) * r * .41, z + Math.cos(a) * r * .41, 'm', { rz: HP, seg: 5 }); }
  b.cyl(r * .12, w * .3, x + f * .4, y, z, 'm', { rz: HP, seg: 8 });
}
export function drive(b, x, y, z, r, w, s, col = P2) {
  lat(b, [[r * .5, -w * .36], [r * .9, -w * .36], [r * .9, w * .36], [r * .66, w * .4], [r * .56, w * .2], [r * .3, w * .18], [r * .24, w * .42], [.001, w * .46]].map(([a, t]) => [a, t * s]), x, y, z, col, { axis: 'x', seg: 16, crease: .5 });
  for (let i = 0; i < 13; i++) { const a = i / 13 * TAU; for (const k of [-.24, .24]) b.box(w * .12, r * .2, r * .17, x + k * w, y + Math.sin(a) * r * .96, z + Math.cos(a) * r * .96, STEEL, { rx: -a }); }
}
/* full set: o.wheels = z of the road wheels, r their radius, o.top = height of the return run, drive at the front (1) or rear (-1) */
export function gear(b, o) {
  const { x, tw, wheels, r } = o, zf = o.zf, zr = o.zr, yf = o.yf ?? .62, yr = o.yr ?? .62, rf = o.rf ?? .3, rr = o.rr ?? .3, w0 = Math.min(...wheels), w1 = Math.max(...wheels), th = .075;
  for (const s of [1, -1]) {
    const top = o.top ? [[zf * .35 + zr * .65, o.top - .1, .1]] : []; const X = s * x;
    belt(b, X, tw, [[w0, r + th, r + th], [w1, r + th, r + th], [zf, yf, rf + th * .6], ...top, [zr, yr, rr + th * .6]], th, o.pitch, o.sag);
    for (const z of wheels) { road(b, X + s * tw * .27, r + th, z, r, tw * .36, s, o.col, o.lo); if (!o.lo) b.cyl(r * .9, tw * .3, X - s * tw * .27, r + th, z, RUB, { rz: HP, seg: 14 }); }
    const F = (o.drive ?? -1) > 0, D = F ? [zf, yf, rf] : [zr, yr, rr], I = F ? [zr, yr, rr] : [zf, yf, rf];
    drive(b, X, D[1], D[0], D[2], tw * .8, s, o.col); road(b, X, I[1], I[0], I[2], tw * .62, s, o.col, 1);
    for (const z of o.rollers || []) b.cyl(.085, tw * .7, X, (o.top || yf + rf) - .13, z, 'm', { rz: HP, seg: 8 });
  }
}
/* cross-country truck wheel: deep chevron lugs that read from above, dished rim, hub and nuts */
export function tyre(b, x, y, z, r = .56, w = .44, o = {}) {
  const s = Math.sign(x) || 1, n = o.lugs || 20, rim = o.rim ?? P2, q = o.q ?? .56;
  lat(b, [[r * q, -w * .46], [r * .72, -w / 2], [r * .9, -w * .48], [r * .975, -w * .38], [r * .975, w * .38], [r * .9, w * .48], [r * .72, w / 2], [r * q, w * .46]], x, y, z, RUB, { axis: 'x', seg: 22, crease: .7 });
  for (let i = 0; i < n; i++) for (const k of [-1, 1]) { const a = (i + (k > 0 ? .5 : 0)) / n * TAU; b.box(w * .41, r * .05, r * 3.4 / n, x + k * w * .21, y + Math.sin(a) * r * .97, z + Math.cos(a) * r * .97, RUB, { rx: HP - a, bevel: 0 }); }
  lat(b, [[r * q, -w * .4], [r * q, w * .42], [r * (q - .06), w * .44], [r * (q - .12), w * .2], [r * .3, w * .12], [r * .26, w * .34], [r * .16, w * .4], [.001, w * .4]].map(([a, t]) => [a, t * s]), x, y, z, rim, { axis: 'x', seg: 18, crease: .5 });
  for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; b.cyl(r * .04, .04, x + s * w * .17, y + Math.sin(a) * r * .36, z + Math.cos(a) * r * .36, 'm', { rz: HP, seg: 5 }); }
}
/* ladder frame, axles, springs and shaft; axles listed rear to front */
export function frame(b, z0, z1, axles, x, r, w, o = {}) {
  for (const z of axles) { for (const s of [-1, 1]) { tyre(b, s * x, r, z, r, w, o); b.box(.1, .08, 1.0, s * .56, r + .2, z, 'k'); } b.cyl(.09, 2 * x - w, 0, r, z, 'k', { rz: HP, seg: 8 }); b.sph(.24, 0, r, z, 'k', { seg: 8 }); }
  b.sym(s => b.box(.12, .26, z1 - z0, s * .44, o.fy ?? r + .4, (z0 + z1) / 2, 'k')); b.cyl(.06, axles[axles.length - 1] - axles[0], 0, r + .08, (axles[0] + axles[axles.length - 1]) / 2, 'm', { rx: HP, seg: 6 });
}

/* ---------------- fittings ---------------- */
export const bar = (b, p, q, r, col, seg = 6) => { const d = sub(q, p), L = len(d); b.cyl(r, L, (p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2, col, { rx: Math.acos(d[1] / L), ry: Math.atan2(d[0], d[2]), seg }); };
export const rail = (b, pts, r, col, seg = 5) => { for (let i = 1; i < pts.length; i++) bar(b, pts[i - 1], pts[i], r, col, seg); };
/* louvred engine grille: dark well, raised frame, slats leaning back; tilt rx about its centre */
export function grille(b, w, d, x, y, z, n, o = {}) {
  const c = Math.cos(o.rx || 0), s = Math.sin(o.rx || 0), at = (u, h) => [y - s * u + c * h, z + c * u + s * h], R = { rx: o.rx || 0 }, col = o.col || 'p';
  { const [Y, Z] = at(0, .004); b.box(w, .012, d, x, Y, Z, HOLE, R); }
  for (const k of [-1, 1]) { const [Y, Z] = at(k * d / 2, .02); b.box(w + .07, .05, .05, x, Y, Z, col, R); const [Y2, Z2] = at(0, .02); b.box(.05, .05, d, x + k * w / 2, Y2, Z2, col, R); }
  for (let i = 0; i < n; i++) { const [Y, Z] = at(-d / 2 + (i + .5) * d / n, .025); b.box(w - .03, .012, d / n * .55, x, Y, Z, o.slat || P3, { rx: (o.rx || 0) - .5 }); }
  if (w > .9) { const [Y, Z] = at(0, .026); b.box(.05, .05, d, x, Y, Z, col, R); }
}
/* big cooling fan set in a deck: dark well, ring, blades, guard */
export function fan(b, x, y, z, r, col = 'p') {
  lat(b, [[r * .96, 0], [r * 1.12, 0], [r * 1.12, .05], [r * 1.04, .08], [r * .96, .05], [r * .96, 0]], x, y, z, col, { axis: 'y', seg: 22, crease: .5 }); b.cyl(r * .97, .01, x, y + .006, z, HOLE, { seg: 22 });
  for (let i = 0; i < 7; i++) { const a = i / 7 * TAU; b.box(r * .3, .012, r * .72, x + Math.sin(a) * r * .55, y + .03, z + Math.cos(a) * r * .55, GUNM, { ry: a, rz: .4 }); }
  b.cyl(r * .2, .05, x, y + .03, z, 'm', { seg: 10 }); for (let i = 0; i < 2; i++) b.box(r * 2, .014, .03, x, y + .066, z, 'm', { ry: i * HP + .4 });
}
export const hatch = (b, x, y, z, r = .27, col = 'p', o = {}) => { lat(b, [[.001, 0], [r * 1.12, 0], [r * 1.12, .035], [r, .04], [r, .075], [r * .9, .1], [.001, .11]], x, y, z, col, { axis: 'y', seg: 18, crease: .5 }); b.box(.06, .05, .12, x, y + .1, z - r * .95, 'd'); b.box(r * .7, .03, .03, x, y + .13, z + r * .2, 'm', o); };
/* commander's ring of vision blocks under a hatch */
export function cupola(b, x, y, z, r = .32, h = .17, n = 8) {
  lat(b, [[.001, 0], [r * 1.14, 0], [r * 1.14, h * .3], [r * .98, h * .36], [r * .98, h * .8], [r * 1.02, h * .86], [r * .8, h * 1.05], [.001, h * 1.1]], x, y, z, 'p', { axis: 'y', seg: 20, crease: .5 });
  for (let i = 0; i < n; i++) { const a = i / n * TAU; b.box(r * .42, h * .46, .04, x + Math.sin(a) * r * 1.0, y + h * .58, z + Math.cos(a) * r * 1.0, SENS, { ry: a }); }
  b.box(r * .8, .03, .04, x, y + h * 1.12, z, 'm');
}
export const lampSet = (b, x, y, z, s, r = .075) => { b.rbox(r * 5.4, r * 2.8, .12, x, y, z - .05, 'd', { r: .03 }); lat(b, [[r, 0], [r * 1.16, .01], [r * 1.16, .04], [r, .045]], x - s * r * 1.2, y, z, 'm', { seg: 12 }); b.cyl(r, .02, x - s * r * 1.2, y, z + .02, LAMP, { rx: HP, seg: 12 }); b.cyl(r * .6, .02, x + s * r * 1.3, y, z + .015, AMB, { rx: HP, seg: 8 }); };
export const tail = (b, x, y, z, w = .16) => { b.box(w + .06, .16, .05, x, y, z, 'd'); b.box(w * .55, .1, .03, x - w * .2, y, z - .03, TAIL); b.box(w * .3, .1, .03, x + w * .3, y, z - .03, AMB); };
export const eye = (b, x, y, z, o = {}) => b.torus(o.r || .075, o.t || .024, x, y, z, 'm', { seg: 10, ...o });
/* fanned smoke dischargers */
export const smokes = (b, x, y, z, s, n = 4, o = {}) => { const ry = s * (o.ry ?? .7), step = o.step ?? .13, rows = o.rows || 1, up = o.up ?? .82; for (let j = 0; j < rows; j++) for (let i = 0; i < n; i++) { const k = (i - (n - 1) / 2) * step, px = x + Math.cos(ry) * k * s * s, pz = z - Math.sin(ry) * k; b.cyl(.055, .26, px + Math.sin(ry) * j * .1, y + j * .13, pz + Math.cos(ry) * j * .1, 'd', { rx: up, ry, seg: 8 }); b.cyl(.044, .02, px + Math.sin(ry) * (j * .1 + .096), y + j * .13 + .092, pz + Math.cos(ry) * (j * .1 + .096), 'k', { rx: up, ry, seg: 8 }); } };
export const whip = (b, x, y, z, h = 1.6, lean = -.08) => { b.cyl(.045, .16, x, y + .08, z, 'd', { seg: 8 }); b.cyl(.03, .1, x, y + .2, z, 'k', { seg: 6 }); b.cyl(.014, h, x, y + .2 + h / 2 * Math.cos(lean), z + Math.sin(lean) * h / 2, 'k', { rx: lean, seg: 4 }); };
/* stowage */
export const jerry = (b, x, y, z, col = 0x4c5a3a, o = {}) => { b.rbox(.16, .4, .3, x, y + .2, z, col, { r: .035, ...o }); b.box(.05, .05, .2, x, y + .42, z, col, o); b.box(.165, .22, .02, x, y + .2, z, 'k', o); };
export const roll = (b, x, y, z, l, r, col, o = {}) => { const n = 9, pr = [[.001, -l / 2]]; for (let i = 0; i <= n; i++) pr.push([r * (1 - .1 * (i & 1)) * (i === 0 || i === n ? .82 : 1), -l / 2 + .01 + (l - .02) * i / n]); pr.push([.001, l / 2]); lat(b, pr, x, y, z, col, { axis: 'x', seg: 12, crease: 1.1, rough: 1, ...o }); for (const k of [-.28, .28]) { const c = Math.cos(o.ry || 0), s = Math.sin(o.ry || 0); b.cyl(r * 1.04, .05, x + c * k * l, y, z - s * k * l, 'k', { rz: HP, ry: o.ry || 0, seg: 12 }); } };
export const crate = (b, w, h, d, x, y, z, col, o = {}) => { b.box(w, h, d, x, y, z, col, { bevel: .025, rough: .95, ...o }); const c = Math.cos(o.ry || 0), s = Math.sin(o.ry || 0); for (const k of [-.3, .3]) b.box(.06, h + .03, d + .03, x + c * k * w, y, z - s * k * w, o.strap || 'k', { ry: o.ry || 0 }); b.box(w * .3, .05, .03, x + s * d * .5, y + h * .1, z + c * d * .5, 'm', { ry: o.ry || 0 }); };
/* soft lumpy load: tarp, scrim net, camouflage bundle */
export const lump = (b, w, h, d, x, y, z, col, o = {}) => { const sd = x * 7.1 + z * 3.3, n = 5, st = []; for (let i = 0; i <= n; i++) { const t = i / n, e = Math.sin(PI * Math.min(1, Math.max(0, t * 1.0))) ** .35, j = Math.sin(i * 2.4 + sd) * .06; st.push({ at: -d / 2 + d * t, pts: S.sup(Math.max(.02, w * (.35 + .65 * e) * (1 + j)), Math.max(.02, h * (.3 + .7 * e) * (1 - j)), 3, 0, j * .3, 14) }); } b.loft(st, x, y, z, col, { crease: 1.2, rough: 1, ...o }); };
/* wire stowage basket hung on a turret or hull */
export function basket(b, x0, x1, y0, y1, z0, z1, o = {}) {
  const c = o.col || 'd', r = o.r || .018, n = o.n || 3, nz = o.nz || Math.max(2, Math.round((z1 - z0) / .3)), nx = Math.max(2, Math.round((x1 - x0) / .35));
  for (let i = 0; i < n; i++) { const y = y0 + (y1 - y0) * i / (n - 1); rail(b, [[x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0]], r, c); }
  for (let i = 0; i <= nx; i++) for (const z of [z0, z1]) bar(b, [x0 + (x1 - x0) * i / nx, y0, z], [x0 + (x1 - x0) * i / nx, y1, z], r * .8, c, 4);
  for (let i = 1; i < nz; i++) for (const x of [x0, x1]) bar(b, [x, y0, z0 + (z1 - z0) * i / nz], [x, y1, z0 + (z1 - z0) * i / nz], r * .8, c, 4);
  b.box(x1 - x0, .02, z1 - z0, (x0 + x1) / 2, y0, (z0 + z1) / 2, 'd');
}
/* bar armour standing off a flank or the tail: bars run along u from u0 to u1 */
export function cage(b, axis, at, u0, u1, y0, y1, n, o = {}) {
  const c = o.col || 'd', L = u1 - u0, m = (u0 + u1) / 2, k = o.posts || Math.max(2, Math.round(L / .8));
  for (let i = 0; i < n; i++) { const y = y0 + (y1 - y0) * i / (n - 1); axis === 'x' ? b.box(.022, .055, L, at, y, m, c) : b.box(L, .055, .022, m, y, at, c); }
  for (let i = 0; i <= k; i++) { const u = u0 + L * i / k; axis === 'x' ? b.box(.05, y1 - y0 + .08, .05, at - Math.sign(at) * .035, (y0 + y1) / 2, u, c) : b.box(.05, y1 - y0 + .08, .05, u, (y0 + y1) / 2, at - Math.sign(at) * .035, c); }
}
/* optical sight head: armoured box, window behind a lip, half-open doors */
export function sight(b, w, h, d, x, y, z, o = {}) {
  const c = o.col || 'p'; b.box(w, h, d, x, y + h / 2, z, c, { bevel: .03, ry: o.ry || 0 }); const ry = o.ry || 0, f = (u, k) => [x + Math.cos(ry) * u + Math.sin(ry) * k, z - Math.sin(ry) * u + Math.cos(ry) * k];
  { const [X, Z] = f(0, d / 2 + .006); b.box(w * .74, h * .66, .02, X, y + h * .52, Z, SENS, { ry }); } { const [X, Z] = f(0, d / 2 + .04); b.box(w * .92, .03, .1, X, y + h * .92, Z, c, { ry }); }
}
/* ball turret: yoke, sphere, two lenses looking along +z */
export function ball(b, r, x, y, z, col, o = {}) {
  b.cyl(r * .72, r * .4, x, y + r * .9, z, col, { seg: 16 }); b.sym(s => b.box(r * .22, r * 1.1, r * .7, x + s * r * .98, y + r * .4, z, col, { bevel: r * .06 }));
  b.sph(r, x, y, z, o.ball || GUNM, { seg: 20 }); const t = o.tilt ?? .15; b.cyl(r * .5, .02, x - r * .3, y - r * .1, z + r * .86, SENS, { rx: HP + t, seg: 16 }); b.cyl(r * .24, .02, x + r * .42, y + r * .12, z + r * .86, OPT, { rx: HP + t, seg: 12 }); b.cyl(r * .16, .02, x + r * .4, y - r * .34, z + r * .84, SENS, { rx: HP + t, seg: 10 });
}
/* tank gun: thermal sleeve in clamped sections, bore evacuator, muzzle brake; tilt = angle it is carried at */
export function cannon(b, r, L, y, z, o = {}) {
  const T = o.tilt || 0, g = (pr, col, q = {}) => lat(b, pr, 0, y, z, col, { rx: -T, seg: 18, crease: .5, ...q }), at = t => [0, y + Math.sin(T) * t, z + Math.cos(T) * t];
  const ev = o.evac, end = o.brake ? L - r * 5.2 : L; g([[.001, -.1], [r * 1.5, -.1], [r * 1.5, L * .05], [r * 1.1, L * .055], [r * 1.0, end], [r * .62, end], [r * .62, end - .3]], 'p', { rough: .5, metal: .3 });
  if (o.sleeve !== 0) { const n = o.sleeves || 4, a = L * .07, e = ev ? L * (ev - .1) : end - r * 3; for (let i = 0; i < n; i++) { const p = a + (e - a) * i / n, q = a + (e - a) * (i + 1) / n - .03; g([[r * 1.05, p], [r * 1.3, p + .02], [r * 1.27, q - .02], [r * 1.05, q]], P2); g([[r * 1.36, q - .1], [r * 1.36, q - .06]].concat([[r * 1.2, q - .055], [r * 1.2, q - .105]]), 'd'); } }
  if (ev) { const a = L * (ev - .085), e = L * (ev + .085); g([[r, a - .04], [r * 1.75, a + .05], [r * 1.82, (a + e) / 2], [r * 1.75, e - .05], [r, e + .04]], 'p'); }
  if (o.brake) { const a = L - r * 5.4; g([[r, a - .02], [r * 1.35, a], [r * 1.9, a + r * .5], [r * 1.9, a + r * 1.6], [r * 1.2, a + r * 1.8], [r * 1.2, a + r * 2.6], [r * 1.9, a + r * 2.8], [r * 1.9, a + r * 3.9], [r * 1.2, a + r * 4.1], [r * 1.2, a + r * 4.7], [r * 1.7, a + r * 4.8], [r * 1.7, L], [r * .66, L], [r * .66, L - .3]], P3, { metal: .4 }); }
  else g([[r, L - r * 3], [r * 1.24, L - r * 2.8], [r * 1.24, L - .02], [r * 1.1, L + .004], [r * .66, L + .004]], 'p');
  { const [X, Y, Z] = at(L - .06); b.cyl(r * .64, .02, X, Y, Z, HOLE, { rx: HP - T, seg: 14 }); }
  b.meta.muzzle = at(L); b.meta.recoil = o.recoil ?? .35;
}
/* long autocannon barrel with a muzzle brake */
export function autogun(b, r, L, x, y, z, o = {}) {
  const T = o.tilt || 0; lat(b, [[.001, 0], [r * 1.9, 0], [r * 1.9, L * .1], [r * 1.35, L * .13], [r * 1.25, L * .34], [r, L * .37], [r * .92, L - r * 6], [r * 1.5, L - r * 5.6], [r * 1.5, L - r * 4], [r * 1.05, L - r * 3.8], [r * 1.05, L - r * 2.6], [r * 1.5, L - r * 2.4], [r * 1.5, L], [r * .6, L]], x, y, z, o.col || GUNM, { rx: -T, seg: 14, crease: .5 });
  b.meta.muzzle = [x, y + Math.sin(T) * L, z + Math.cos(T) * L]; b.meta.recoil = o.recoil ?? .1;
}
/* machine gun on a pintle: receiver, ammunition box, jacketed barrel */
export function mg(b, x, y, z, o = {}) {
  const L = o.len || .95, r = o.r || .024; b.cyl(.035, .24, x, y - .16, z, 'm', { seg: 6 }); b.box(.11, .14, .5, x, y, z - .04, GUNM, { bevel: .015 }); b.box(.12, .03, .22, x, y + .08, z, 'm'); lat(b, [[r * 1.7, 0], [r * 1.7, L * .34], [r, L * .38], [r * .95, L - .1], [r * 1.5, L - .09], [r * 1.5, L], [r * .6, L]], x, y + .01, z + .2, GUNM, { seg: 8, crease: .5 });
  b.box(.17, .2, .32, x + .17, y - .06, z, o.box || 0x4a5340, { bevel: .02 }); b.sym(s => b.box(.025, .1, .025, x + s * .04, y, z - .34, 'k'));
  if (o.shield) { b.sym(s => b.box(.26, .42, .03, x + s * .19, y + .04, z + .3, 'p', { bevel: .008 })); }
}
/* remote weapon station: base, cradle, sight and gun */
export function rws(b, x, y, z, o = {}) {
  const k = o.k || 1; lat(b, [[.001, 0], [.24 * k, 0], [.24 * k, .07], [.15 * k, .1], [.13 * k, .24 * k], [.001, .24 * k]], x, y, z, 'd', { axis: 'y', seg: 16 }); b.sym(s => b.box(.06, .3 * k, .3 * k, x + s * .17 * k, y + .34 * k, z, 'p', { bevel: .015 }));
  mg(b, x, y + .42 * k, z + .1, { len: o.len || .9, r: o.r || .026 }); sight(b, .2 * k, .24 * k, .3 * k, x - .3 * k, y + .28 * k, z + .05, { col: 'd' });
}
/* bend everything fn adds by rx about the line y, z: launchers and guns are modelled level and carried raised. Returns the same turn for points. */
const _m4 = new THREE.Matrix4();
export function lean(b, rx, y, z, fn) {
  const n = new Map([...b.parts].map(([k, l]) => [k, l.length])); fn(); const c = Math.cos(rx), s = Math.sin(rx);
  for (const [k, l] of b.parts) { const pv = b.info[k].pivot, Y = y - pv[1], Z = z - pv[2]; _m4.set(1, 0, 0, 0, 0, c, -s, Y - c * Y + s * Z, 0, s, c, Z - s * Y - c * Z, 0, 0, 0, 1); for (let i = n.get(k) || 0; i < l.length; i++) l[i].applyMatrix4(_m4); }
  return ([px, py, pz]) => [px, y + (py - y) * c - (pz - z) * s, z + (py - y) * s + (pz - z) * c];
}
/* one flat colour where the faction camouflage would go; call it last */
const _pc = new THREE.Color();
export function plain(b, hex) {
  _pc.setHex(hex); for (const l of b.parts.values()) for (const g of l) { const m = g.attributes.aMat, c = g.attributes.color; for (let i = 0; i < m.count; i++) if (m.getY(i) > .01) { m.setY(i, 0); c.setXYZ(i, c.getX(i) * _pc.r, c.getY(i) * _pc.g, c.getZ(i) * _pc.b); } }
}
/* framed panel on a flat quad A B C D (A-B the lower edge, D-C the upper): glass, plate or grille between u0..u1 and v0..v1 of it */
export function pane(b, [A, B, C, D], u0, u1, v0, v1, o = {}) {
  const at = (u, v) => [0, 1, 2].map(i => (A[i] * (1 - u) + B[i] * u) * (1 - v) + (D[i] * (1 - u) + C[i] * u) * v), q = [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)]; let N = unit(crs(sub(B, A), sub(D, A))); const I = o.in || [0, 1.2, 0]; if (dot(N, sub(q[0], I)) < 0) N = N.map(v => -v);
  const h = o.h ?? .012, w = o.fw ?? .045, fh = o.fh ?? .034, up = (p, k) => mad(p, N, k); cv(b, q.flatMap(p => [up(p, -.02), up(p, h)]), o.col || SENS, { bv: o.bv ?? .004 }); if (w <= 0) return;
  const c = q.reduce((a, p) => mad(a, p, .25), [0, 0, 0]);
  for (let i = 0; i < 4; i++) { const a = q[i], e = q[(i + 1) % 4], d = unit(sub(e, a)); let n = crs(N, d); if (dot(n, sub(c, a)) > 0) n = n.map(v => -v); const a1 = mad(mad(a, d, -w), n, w), e1 = mad(mad(e, d, w), n, w); cv(b, [a, e, a1, e1].flatMap(p => [up(p, -.02), up(p, fh)]), o.fcol || 'p', { bv: .008 }); }
}
export const quadS = (s, q) => q.map(p => [s * p[0], p[1], p[2]]);
export const pane2 = (b, q, ...r) => { for (const s of [1, -1]) pane(b, quadS(s, q), ...r); };
/* thin dark joint between two plates */
export const groove = (b, pts, r = .011) => rail(b, pts, r, HOLE, 4);
export const groove2 = (b, pts, r) => { for (const s of [1, -1]) groove(b, pts.map(p => [s * p[0], p[1], p[2]]), r); };
/* row of bolts */
export const bolts = (b, p, q, n, r = .022, col = 'd') => { for (let i = 0; i < n; i++) { const t = n > 1 ? i / (n - 1) : .5; b.sph(r, p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t, col, { seg: 6 }); } };
/* rocket pod: a ribbed box with nx by ny tubes along z from z0 to z1, pale covers proud of the front */
export function pod(b, x, y, z0, z1, w, h, nx, ny, col, cap, o = {}) {
  const L = z1 - z0, m = (z0 + z1) / 2, px = w / nx, py = h / ny, r = Math.min(px, py) * .42; b.box(w, h, L, x, y, m, col, { bevel: .03 });
  const k = o.ribs ?? 5; for (let i = 0; i < k; i++) b.box(w + .05, h + .05, .07, x, y, z0 + .06 + (L - .12) * i / (k - 1), o.rib || col, { bevel: .012 });
  for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) { const X = x - w / 2 + (i + .5) * px, Y = y - h / 2 + (j + .5) * py; b.cyl(r, .06, X, Y, z1 + .01, HOLE, { rx: HP, seg: 14 }); lat(b, [[.001, .05], [r * .55, .045], [r * .84, .02], [r * .84, -.03]], X, Y, z1 + .03, cap, { seg: 14, crease: .6 }); b.cyl(r * .8, .04, X, Y, z0 - .005, HOLE, { rx: HP, seg: 10 }); }
}
/* seated crewman seen from outside: torso, vest, helmet with goggles, arms reaching to a point ahead; y is the seat */
export function sitter(b, x, y, z, cloth, vest, hands, o = {}) {
  b.loft([[0, .4, .3], [.22, .4, .27], [.42, .46, .27], [.55, .34, .22], [.62, .15, .15]].map(([t, w, d]) => ({ at: t, pts: S.sup(w, d, 2.6, 0, 0, 14) })), x, y, z, cloth, { axis: 'y', crease: 1.1, rough: .95 }); b.box(.36, .34, .34, x, y + .3, z, vest, { bevel: .05, rough: .95 }); for (const k of [-.1, 0, .1]) b.box(.09, .13, .06, x + k, y + .22, z + .19, vest, { bevel: .015, rough: .95 });
  b.sph(.1, x, y + .7, z + .02, 0xb98f70, { seg: 12, sy: 1.15 }); b.sph(.145, x, y + .74, z - .01, o.hat || vest, { seg: 14, sy: .95, sz: 1.1 }); b.box(.2, .07, .06, x, y + .73, z + .12, SENS, { bevel: .015 }); b.box(.24, .03, .1, x, y + .78, z + .1, o.hat || vest, { bevel: .01 });
  for (const s of [-1, 1]) { b.tube([[x + s * .2, y + .5, z], [x + s * .3, y + .28, z + .1], [x + s * .24, y + .26, z + hands[1] * .6], [x + s * .13, y + hands[0], z + hands[1]]], .055, cloth, { seg: 7, n: 8, rough: .95 }); b.sph(.055, x + s * .13, y + hands[0], z + hands[1], 0x3a3d34, { seg: 8 }); b.tube([[x + s * .1, y + .04, z + .1], [x + s * .13, y + .1, z + .45], [x + s * .13, y - .3, z + .6]], .08, cloth, { seg: 7, n: 8, rough: .95 }); }
}
/* skirt of separate armour blocks down one flank: list of [z front, length, thickness, colour] */
export const skirt = (b, x, y0, y1, list) => b.sym(s => list.forEach(([z, l, t, c = 'p', d = .1]) => cv(b, [z, z - l + .035].flatMap(Z => [[s * x, y0 + d, Z], [s * (x + t), y0 + d + .02, Z], [s * x, y0, Z], [s * (x + t * .6), y0, Z], [s * x, y1, Z], [s * (x + t * .7), y1, Z], [s * (x + t), y1 - .1, Z]]), c, { bv: .02 })));
/* models drawn in real metres: bring the finished one to game size in one go, named points included */
export const M_TANK = .79, M_LORRY = .7;
export function grow(b, k, dy = 0) {
  const f = v => Array.isArray(v[0]) ? v.map(f) : v.map((q, i) => (q + (i === 1 ? dy : 0)) * k), m = b.meta;
  for (const [n, l] of b.parts) { if (n === 'body') for (const g of l) g.translate(0, dy, 0); else b.info[n].pivot = f(b.info[n].pivot); for (const g of l) g.scale(k, k, k); }
  for (const q of ['muzzle', 'muzzle2', 'muzzleB', 'exhaust', 'exhaust2', 'doors', 'seats']) if (m[q]) m[q] = f(m[q]); for (const q of ['mh', 'recoil']) if (m[q]) m[q] *= k;
}
/* flat bar screen between two plan points [x, z], bars from y0 to y1, posts every o.gap metres */
export function bars(b, p, q, y0, y1, n, o = {}) {
  const dx = q[0] - p[0], dz = q[1] - p[1], L = Math.hypot(dx, dz), ry = Math.atan2(dx, dz), mx = (p[0] + q[0]) / 2, mz = (p[1] + q[1]) / 2, c = o.col || P2, k = Math.max(1, Math.round(L / (o.gap || .75)));
  for (let i = 0; i < n; i++) b.box(o.t || .02, o.h || .05, L, mx, y0 + (y1 - y0) * i / (n - 1), mz, c, { ry, bevel: 0 });
  for (let i = 0; i <= k; i++) b.box(.045, y1 - y0 + .06, .045, p[0] + dx * i / k, (y0 + y1) / 2, p[1] + dz * i / k, 'p', { ry, bevel: 0 });
}
/* folded-plate mudguard along [[z, y]...] between x0 and x1 on both sides */
export const guard = (b, prof, x0, x1, col = 'p', t = .035) => { for (const s of [1, -1]) for (let i = 1; i < prof.length; i++) { const [z0, y0] = prof[i - 1], [z1, y1] = prof[i], l = Math.hypot(z1 - z0, y1 - y0), nz = -(y1 - y0) / l * t, ny = (z1 - z0) / l * t, k = ny < 0 ? -1 : 1; cv(b, [s * x0, s * x1].flatMap(x => [[x, y0, z0], [x, y1, z1], [x, y0 + ny * k, z0 + nz * k], [x, y1 + ny * k, z1 + nz * k]]), col, { bv: .008 }); } };
