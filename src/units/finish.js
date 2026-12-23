/* Kit for the crewless force: finishes the desktop shader works out per pixel (finish_of in
   rust/desktop/src/shader.wgsl), chamfered armour plate, sculpted shells, stencils and stripes. */
import * as THREE from 'three';
import { ConvexHull } from 'three/addons/math/ConvexHull.js';
import { toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js';
import { MB } from '../kit.js';
import { HP, PI } from '../util.js';
import { add, sub, dot, cross, unit, len, mesh, put, lin, leave, wrap } from './figure.js';

/* surface numbers past the painted sheets of surfaces.js */
export const FIN = { satin: 11, carbon: 12, gloss: 13, solar: 14, clad: 15, grille: 16, soft: 17, matt: 18 };
/* [hex, team, camo, metal, emissive, rough, finish] */
export const satin = (hex, rough = .34, metal = 1) => [hex, 0, 0, metal, 0, rough, FIN.satin];
export const carbon = (hex = 0x1c1e20, rough = .42) => [hex, 0, 0, .25, 0, rough, FIN.carbon];
export const gloss = (hex = 0x060708, rough = .08) => [hex, 0, 0, .1, 0, rough, FIN.gloss];
export const soft = (hex = 0x191a1c, rough = .82) => [hex, 0, 0, 0, 0, rough, FIN.soft];
export const matt = (hex, rough = .74) => [hex, 0, 0, .05, 0, rough, FIN.matt];
export const clad = (hex = 0xd4d7d6, rough = .5) => [hex, 0, 0, .1, 0, rough, FIN.clad];
export const grille = (hex = 0x2a2d30) => [hex, 0, 0, .5, 0, .5, FIN.grille];
export const solar = (hex = 0x0a2668) => [hex, 0, 0, .3, 0, .2, FIN.solar];
export const lamp = (hex, k = 1) => [hex, 0, 0, 0, k, .3];
export const steel = (hex = 0x8b9094, rough = .3) => [hex, 0, 0, .95, 0, rough];
export const TEAM = [0xffffff, 1, 0, .2, 0, .45, -1];
export const GREEN = matt(0x4b5540), BLACK = matt(0x1f2123, .62), GUN = steel(0x3a3e42, .38), CHROME = steel(0xc6cace, .16), RUBBER = [0x17181a, 0, 0, 0, 0, .9, -1];

/* MB without the painted-on ground shade: these models carry baked occlusion (tools/ao.js) */
export class RB extends MB {
  constructor(dark) { super(dark, -1e9); }
  _add(...a) { super._add(...a); const l = this.parts.get(this.cur), g = l[l.length - 1], c = g.attributes.color.array; if (!g.userData.raw) { for (let i = 0; i < c.length; i++) c[i] /= .62; g.userData.raw = 1; } return this; }
}

/* a ready geometry in place */
export const raw = (b, g, col, o = {}) => b._add(g, col, 0, 0, 0, 1, 1, 1, o);
const buf = (pos, nor) => { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); if (nor) g.setAttribute('normal', new THREE.Float32BufferAttribute(nor, 3)); return g; };
/* tube between two points; r2 tapers it */
export function rod(b, p, q, r, col, o = {}) {
  const d = sub(q, p), L = len(d), h = new THREE.CylinderGeometry(o.r2 ?? r, r, L, o.seg || 8).toNonIndexed(); h.deleteAttribute('uv');
  h.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), new THREE.Vector3(...unit(d)))); h.translate(...add(p, d, .5)); return raw(b, h, col, o);
}
/* disc or drum facing along `n` */
export const drum = (b, c, n, r, w, col, o = {}) => rod(b, add(c, unit(n), -w / 2), add(c, unit(n), w / 2), r, col, { seg: 16, ...o });

/* convex plate through `pts` with every edge chamfered by `c`. The chamfer keeps the normals of the faces either side,
   so it catches the light like a rolled edge. */
export function plate(b, pts, c, col, o = {}) {
  const V = q => new THREE.Vector3(...q), h = new ConvexHull().setFromPoints(pts.map(V)), F = [];
  for (const f of h.faces) {
    const n = f.normal, tri = []; let e = f.edge; do { tri.push(e.head().point.toArray()); e = e.next; } while (e !== f.edge);
    const k = F.find(q => dot(q.n, n.toArray()) > .9995 && Math.abs(q.d - f.constant) < 1e-3); (k || (F.push({ n: n.toArray(), d: f.constant, v: [] }), F[F.length - 1])).v.push(...tri);
  }
  const out = [], own = new Map(), key = p => p.map(v => Math.round(v * 2e4)).join();
  for (const f of F) {
    const u = []; for (const p of f.v) if (!u.some(q => len(sub(p, q)) < 1e-4)) u.push(p);
    const m = u.reduce((a, p) => add(a, p, 1 / u.length), [0, 0, 0]), ax = unit(sub(u[0], m)), ay = cross(f.n, ax); u.sort((p, q) => Math.atan2(dot(sub(p, m), ay), dot(sub(p, m), ax)) - Math.atan2(dot(sub(q, m), ay), dot(sub(q, m), ax)));
    const L = Math.min(...u.map((p, i) => len(sub(u[(i + 1) % u.length], p)))), k = Math.min(c, L * .34);
    u.forEach((p, i) => { const a = unit(cross(f.n, sub(p, u[(i + u.length - 1) % u.length]))), d = unit(cross(f.n, sub(u[(i + 1) % u.length], p))), q = add(p, add(a, d), k / Math.max(.25, 1 + dot(a, d))); out.push(q); own.set(key(q), f.n); });
  }
  const g = new ConvexHull().setFromPoints(out.map(V)), pos = [], nor = [];
  for (const f of g.faces) { const v = []; let e = f.edge; do { v.push(e.head().point.toArray()); e = e.next; } while (e !== f.edge); for (let i = 1; i < v.length - 1; i++) for (const p of [v[0], v[i], v[i + 1]]) { pos.push(...p); nor.push(...(own.get(key(p)) || f.normal.toArray())); } }
  return raw(b, buf(pos, nor), col, o);
}
/* the plate and its mirror image */
export const plate2 = (b, pts, c, col, o) => { plate(b, pts, c, col, o); plate(b, pts.map(p => [-p[0], p[1], p[2]]), c, col, o); };
/* box as a plate: corners from-to, with optional insets of the top face [x, z front, z back] */
export const block = (b, x0, x1, y0, y1, z0, z1, c, col, t = [0, 0, 0], o = {}) => plate(b, [[x0, y0, z0], [x1, y0, z0], [x0, y0, z1], [x1, y0, z1], [x0 + t[0], y1, z0 + t[2]], [x1 - t[0], y1, z0 + t[2]], [x0 + t[0], y1, z1 - t[1]], [x1 - t[0], y1, z1 - t[1]]], c, col, o);

/* smooth sheet through fn(u, v) -> point, u and v from 0 to 1; o.flip turns it over, o.both shows both sides */
export function sheet(b, nu, nv, fn, col, o = {}) {
  const P = [], pos = [], nor = [], e = 1e-3, U = o.us || Array.from({ length: nu + 1 }, (_, i) => i / nu), W = o.vs || Array.from({ length: nv + 1 }, (_, i) => i / nv), s = o.flip ? -1 : 1;
  const N = (u, v) => { const a = fn(Math.min(1, u + e), v), c = fn(Math.max(0, u - e), v), d = fn(u, Math.min(1, v + e)), f = fn(u, Math.max(0, v - e)); return unit(cross(sub(a, c), sub(d, f)).map(q => q * s)); };
  for (const u of U) for (const v of W) P.push({ p: fn(u, v), n: N(u, v) });
  const w = W.length, T = (a, c, d) => { for (const i of s > 0 ? [a, c, d] : [a, d, c]) { pos.push(...P[i].p); nor.push(...P[i].n); } }, R = (a, c, d) => { for (const i of s > 0 ? [a, d, c] : [a, c, d]) { pos.push(...P[i].p); nor.push(...P[i].n.map(q => -q)); } };
  for (let i = 0; i < U.length - 1; i++) for (let j = 0; j < w - 1; j++) { const a = i * w + j, c = a + w; for (const t of [[a, c, c + 1], [a, c + 1, a + 1]]) { T(...t); if (o.both) R(...t); } }
  return raw(b, buf(pos, nor), col, o);
}
/* flat stripe `w` wide along points lying on a surface with the given normals, raised by `h` */
export function stripe(b, pts, nrm, w, col, h = .004, o = {}) {
  const pos = [], nor = [], E = pts.map((p, i) => { const t = unit(sub(pts[Math.min(pts.length - 1, i + 1)], pts[Math.max(0, i - 1)])), n = unit(Array.isArray(nrm[0]) ? nrm[i] : nrm), s = unit(cross(t, n)), q = add(p, n, h); return [add(q, s, w / 2), add(q, s, -w / 2), n]; });
  for (let i = 0; i < E.length - 1; i++) { const [a, c, n] = E[i], [d, f, m] = E[i + 1]; for (const [p, k] of [[a, n], [d, m], [f, m], [a, n], [f, m], [c, n]]) { pos.push(...p); nor.push(...k); } }
  return raw(b, buf(pos, nor), col, o);
}
/* flat polygon ([x, y] points, convex) lying in frame m, facing its +z */
export function decal(b, m, pts, col, o = {}) {
  const P = pts.map(q => new THREE.Vector3(q[0], q[1], 0).applyMatrix4(m).toArray()), n = new THREE.Vector3(0, 0, 1).transformDirection(m).toArray(), pos = [], nor = []; let A = 0; pts.forEach((p, i) => { const q = pts[(i + 1) % pts.length]; A += p[0] * q[1] - q[0] * p[1]; }); if (A < 0) P.reverse();
  for (let i = 1; i < P.length - 1; i++) for (const p of [P[0], P[i], P[i + 1]]) { pos.push(...p); nor.push(...n); } return raw(b, buf(pos, nor), col, o);
}
/* stencilled lettering: strokes on a 4 by 6 grid */
const GL = { 0: '0040 4046 4606 0600', 1: '1636 2620 1030', 2: '0646 4643 4303 0300 0040', 3: '0646 4640 4000 0343', 4: '0603 0343 4640', 5: '4606 0603 0343 4340 4000', 6: '4606 0600 0040 4043 4303', 7: '0646 4620', 8: '0040 4046 4606 0600 0343', 9: '4303 0306 0646 4640 4000', A: '0006 0646 4640 0343', X: '0046 0640', U: '0600 0040 4046', C: '4606 0600 0040', R: '0006 0646 4643 4303 1340', V: '0620 2046', M: '0006 0624 2446 4640', '-': '1333' };
export function stencil(b, text, m, h, col, o = {}) {
  const k = h / 6, w = o.w ?? h * .13, W = 5.6 * k, x0 = -(text.length * W - 1.6 * k) / 2;
  [...text].forEach((ch, i) => { for (const s of (GL[ch] || '').split(' ').filter(Boolean)) { const [x1, y1, x2, y2] = [...s].map(Number), p = [x0 + i * W + x1 * k, (y1 - 3) * k], q = [x0 + i * W + x2 * k, (y2 - 3) * k], d = Math.hypot(q[0] - p[0], q[1] - p[1]), t = [(q[0] - p[0]) / d, (q[1] - p[1]) / d], e = w * .5, n = [-t[1] * e, t[0] * e], a = [p[0] - t[0] * e, p[1] - t[1] * e], c = [q[0] + t[0] * e, q[1] + t[1] * e]; decal(b, m, [[a[0] + n[0], a[1] + n[1]], [a[0] - n[0], a[1] - n[1]], [c[0] - n[0], c[1] - n[1]], [c[0] + n[0], c[1] + n[1]]], col); } });
}
/* hazard chevrons over a w by h patch */
export const hazard = (b, m, w, h, n, c1 = 0xd8b93a, c2 = 0x17181a) => { const s = w / n; decal(b, m, [[-w / 2, -h / 2], [w / 2, -h / 2], [w / 2, h / 2], [-w / 2, h / 2]], [c2, 0, 0, 0, 0, .6, -1]); const up = m.clone().multiply(new THREE.Matrix4().makeTranslation(0, 0, .002)); for (let i = 0; i < n; i++) { const x = -w / 2 + i * s; decal(b, up, [[x, -h / 2], [x + s * .5, -h / 2], [Math.min(w / 2, x + s * .5 + h * .5), h / 2], [Math.min(w / 2, x + h * .5), h / 2]], [c1, 0, 0, 0, 0, .55, -1]); } };

/* distance field meshed at cell size h and painted with a token */
export function shell(b, f, h, col, o = {}) {
  const m = mesh(f, h, o), c = lin(col[0]), g = put(b, m, () => c, { mat: () => [col[1], col[2], col[3], col[4]], rough: col[5] }), uv = g.attributes.uv; for (let i = 0; i < uv.count; i++) uv.setY(i, col[6] ?? -1); return g;
}
export const grow = (f, d) => wrap(Object.assign((...p) => f(...p), { lo: f.lo.map(v => v - Math.max(d, 0)), hi: f.hi.map(v => v + Math.max(d, 0)) }), (x, y, z) => f(x, y, z) - d);
export const minus = (f, g) => wrap(f, (x, y, z) => Math.max(f(x, y, z), -g(x, y, z)));
export const ball = (c, r) => (x, y, z) => Math.hypot(x - c[0], y - c[1], z - c[2]) - r;
/* point just proud of a field, seen from o along d */
export const onto = (f, o, d, lift = .002, far = .4) => { const q = leave(f, o, unit(d), far); return { p: add(q.p, q.n, lift), n: q.n }; };

/* row of bolt heads between two points on a face with normal n */
export const bolts = (b, p, q, n, k, r = .012, col = GUN) => { for (let i = 0; i < k; i++) { const c = add(p, sub(q, p), k > 1 ? i / (k - 1) : .5); drum(b, add(c, unit(n), r * .3), n, r, r * .8, col, { seg: 6 }); } };
/* coil spring round the line p-q */
export function coil(b, p, q, R, r, turns, col) {
  const z = unit(sub(q, p)), x = unit(cross(Math.abs(z[1]) > .9 ? [1, 0, 0] : [0, 1, 0], z)), y = cross(z, x), n = Math.round(turns * 9), pts = [];
  for (let i = 0; i <= n; i++) { const t = i / n, a = t * turns * 2 * PI; pts.push(add(add(add(p, sub(q, p), t), x, Math.cos(a) * R), y, Math.sin(a) * R)); }
  return b.tube(pts, r, col, { seg: 5, n: n });
}
/* convex outline round circles [[z, y, r]...] in the side view, as [z, y] points at an even spacing, with headings */
export function belt(circles, step) {
  const P = []; for (const [z, y, r] of circles) for (let i = 0; i < 48; i++) { const a = i / 48 * 2 * PI; P.push([z + Math.cos(a) * r, y + Math.sin(a) * r]); }
  P.sort((a, c) => a[0] - c[0] || a[1] - c[1]); const cr = (o, a, c) => (a[0] - o[0]) * (c[1] - o[1]) - (a[1] - o[1]) * (c[0] - o[0]), half = q => { const h = []; for (const p of q) { while (h.length > 1 && cr(h[h.length - 2], h[h.length - 1], p) <= 0) h.pop(); h.push(p); } h.pop(); return h; };
  const H = half(P).concat(half(P.slice().reverse())), L = H.map((p, i) => { const q = H[(i + 1) % H.length]; return Math.hypot(q[0] - p[0], q[1] - p[1]); }), T = L.reduce((a, v) => a + v, 0), n = Math.round(T / step), out = [];
  let i = 0, acc = 0; for (let k = 0; k < n; k++) { const s = T * k / n; while (acc + L[i] < s) acc += L[i++]; const t = (s - acc) / L[i], p = H[i], q = H[(i + 1) % H.length]; out.push({ p: [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t], a: Math.atan2(q[1] - p[1], q[0] - p[0]) }); }
  return out;
}
/* hollow open cylinder: launch tubes, nozzles, intakes; mouth at z1 */
export const pipe = (b, x, y, z0, z1, r, t, col, inner = [0x08090a, 0, 0, 0, 0, .8, -1], o = {}) => { b.lathe([[r - t, z1], [r, z1 - t * .3], [r, z0], [.001, z0]], x, y, 0, col, { seg: o.seg || 18, crease: .7, ...o }); b.lathe([[.001, z0 + (z1 - z0) * (o.deep ?? .3)], [r - t, z0 + (z1 - z0) * (o.deep ?? .3)], [r - t, z1]], x, y, 0, inner, { seg: o.seg || 18, crease: .7 }); };
export { THREE, toCreasedNormals };
