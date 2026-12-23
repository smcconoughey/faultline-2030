// Ambient occlusion baked into the vertex colours of a built model ({ parts }):
// long edges are split first so the shade has somewhere to live, then every
// vertex looks out over its hemisphere at the model itself (and the ground).
import * as THREE from 'three';
import { MeshoptSimplifier } from './vendor/meshopt_simplifier.js';
await MeshoptSimplifier.ready;

const STILL = /^(rotor|prop|tailrotor|rot\d|radar)/;

/* drop vertices a flat or evenly curved surface does not need, moving it `err` metres at most */
export function slim(model, err) {
  for (const p of model.parts) {
    const g = p.geo, names = Object.keys(g.attributes), P = g.attributes.position, map = new Map(), pick = [], idx = new Uint32Array(P.count), A = names.map(n => g.attributes[n]);
    for (let i = 0; i < P.count; i++) { let k = ''; A.forEach((a, m) => { const n = names[m], q = n === 'position' ? 2e4 : n === 'normal' ? 40 : 250; for (let j = 0; j < a.itemSize; j++) k += Math.round(a.array[i * a.itemSize + j] * q) + ','; }); let j = map.get(k); if (j === undefined) { j = pick.length; pick.push(i); map.set(k, j); } idx[i] = j; }
    const n = pick.length, pos = new Float32Array(n * 3), at = new Float32Array(n * 11), N = g.attributes.normal, C = g.attributes.color, M = g.attributes.aMat, R = g.attributes.aRough, U = g.attributes.uv;
    pick.forEach((i, k) => { pos.set([P.getX(i), P.getY(i), P.getZ(i)], k * 3); at.set([N.getX(i), N.getY(i), N.getZ(i), C.getX(i), C.getY(i), C.getZ(i), M.getX(i) + M.getY(i) * .5, M.getZ(i), M.getW(i), R.getX(i), U.getY(i)], k * 11); });
    const [r] = MeshoptSimplifier.simplifyWithAttributes(idx, pos, 3, at, 11, [.3, .3, .3, 1, 1, 1, 1, 1, 1, .5, 1], null, 0, err, ['ErrorAbsolute', 'Prune']);
    const h = new THREE.BufferGeometry(); names.forEach((m, k) => { const a = A[k], w = a.itemSize, o = new Float32Array(r.length * w); for (let i = 0; i < r.length; i++) for (let j = 0; j < w; j++) o[i * w + j] = a.array[pick[r[i]] * w + j]; h.setAttribute(m, new THREE.BufferAttribute(o, w)); }); p.geo = h;
  }
  return model;
}

/* halve every edge longer than `max`; neighbours agree because the choice depends on the edge alone */
function split(g, max, flat) {
  const names = Object.keys(g.attributes), S = names.map(n => g.attributes[n].itemSize), P = g.attributes.position; let tris = [];
  const row = i => names.map((n, k) => { const a = g.attributes[n]; return Array.from({ length: S[k] }, (_, j) => a.array[i * S[k] + j]); }), pi = names.indexOf('position'), ni = names.indexOf('normal');
  for (let i = 0; i < P.count; i += 3) tris.push([row(i), row(i + 1), row(i + 2)]);
  const mid = (a, c) => a.map((v, k) => v.map((x, j) => (x + c[k][j]) / 2)).map((v, k) => { if (k !== ni) return v; const l = Math.hypot(...v) || 1; return v.map(x => x / l); }), L = (a, c) => Math.hypot(a[pi][0] - c[pi][0], a[pi][1] - c[pi][1], a[pi][2] - c[pi][2]);
  for (let pass = 0; pass < 6; pass++) {
    const out = []; let any = 0;
    for (const [a, c, d] of tris) {
      const e = [L(a, c) > max, L(c, d) > max, L(d, a) > max], n = e.filter(Boolean).length; if (!n) { out.push([a, c, d]); continue; } any++;
      const m = e[0] && mid(a, c), p = e[1] && mid(c, d), q = e[2] && mid(d, a);
      if (n === 3) out.push([a, m, q], [m, c, p], [q, p, d], [m, p, q]);
      else if (n === 1) m ? out.push([a, m, d], [m, c, d]) : p ? out.push([a, c, p], [a, p, d]) : out.push([a, c, q], [q, c, d]);
      else if (!e[2]) out.push([m, c, p], [a, m, p], [a, p, d]); else if (!e[0]) out.push([p, d, q], [a, c, p], [a, p, q]); else out.push([a, m, q], [m, c, d], [m, d, q]);
    }
    tris = out; if (!any) break;
  }
  const h = new THREE.BufferGeometry(); names.forEach((n, k) => { const a = new Float32Array(tris.length * 3 * S[k]); let w = 0; for (const t of tris) for (const v of t) for (const x of v[k]) a[w++] = x; h.setAttribute(n, new THREE.BufferAttribute(a, S[k])); }); return h;
}

/* bounding volume tree over triangles; the returned function gives the distance to the nearest one along a ray */
function tree(T) {
  const n = T.length / 9, ids = Uint32Array.from({ length: n }, (_, i) => i), C = new Float32Array(n * 3); for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) C[i * 3 + k] = (T[i * 9 + k] + T[i * 9 + 3 + k] + T[i * 9 + 6 + k]) / 3;
  const B = new Float64Array(n * 12 + 12), L = new Int32Array(n * 2 + 2), R = new Int32Array(n * 2 + 2); let used = 0;   /* leaf: L = ~first, R = end */
  (function make(a, e) {
    const me = used++, lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (let q = a; q < e; q++) for (let v = 0; v < 9; v++) { const x = T[ids[q] * 9 + v], k = v % 3; if (x < lo[k]) lo[k] = x; if (x > hi[k]) hi[k] = x; } B.set(lo, me * 6); B.set(hi, me * 6 + 3);
    if (e - a <= 4) { L[me] = ~a; R[me] = e; return me; }
    const ext = hi.map((v, k) => v - lo[k]), ax = ext.indexOf(Math.max(...ext)), s = ids.subarray(a, e).sort((p, q) => C[p * 3 + ax] - C[q * 3 + ax]), m = a + (s.length >> 1), l = make(a, m); R[me] = make(m, e); L[me] = l; return me;
  })(0, n);
  const G = new Float64Array(n * 9); for (let i = 0; i < n; i++) { const t = ids[i] * 9, g = i * 9; for (let k = 0; k < 3; k++) { G[g + k] = T[t + k]; G[g + 3 + k] = T[t + 3 + k] - T[t + k]; G[g + 6 + k] = T[t + 6 + k] - T[t + k]; } }
  const st = new Int32Array(128);
  return (ox, oy, oz, dx, dy, dz, far) => {
    let sp = 1, best = far; st[0] = 0; const ix = 1 / dx, iy = 1 / dy, iz = 1 / dz;
    while (sp) {
      const k = st[--sp], b = k * 6, ax = (B[b] - ox) * ix, bx = (B[b + 3] - ox) * ix, ay = (B[b + 1] - oy) * iy, by = (B[b + 4] - oy) * iy, az = (B[b + 2] - oz) * iz, bz = (B[b + 5] - oz) * iz;
      let t0 = ax < bx ? ax : bx, t1 = ax < bx ? bx : ax, u0 = ay < by ? ay : by, u1 = ay < by ? by : ay; if (u0 > t0) t0 = u0; if (u1 < t1) t1 = u1; u0 = az < bz ? az : bz; u1 = az < bz ? bz : az; if (u0 > t0) t0 = u0; if (u1 < t1) t1 = u1; if (t1 < 0 || t0 > t1 || t0 > best) continue;
      if (L[k] >= 0) { st[sp++] = L[k]; st[sp++] = R[k]; continue; }
      for (let i = ~L[k], e = R[k]; i < e; i++) {
        const t = i * 9, e1x = G[t + 3], e1y = G[t + 4], e1z = G[t + 5], e2x = G[t + 6], e2y = G[t + 7], e2z = G[t + 8];
        const px = dy * e2z - dz * e2y, py = dz * e2x - dx * e2z, pz = dx * e2y - dy * e2x, det = e1x * px + e1y * py + e1z * pz; if (det < 1e-14 && det > -1e-14) continue;
        const inv = 1 / det, sx = ox - G[t], sy = oy - G[t + 1], sz = oz - G[t + 2], u = (sx * px + sy * py + sz * pz) * inv; if (u < 0 || u > 1) continue;
        const qx = sy * e1z - sz * e1y, qy = sz * e1x - sx * e1z, qz = sx * e1y - sy * e1x, v = (dx * qx + dy * qy + dz * qz) * inv; if (v < 0 || u + v > 1) continue;
        const h = (e2x * qx + e2y * qy + e2z * qz) * inv; if (h > 0 && h < best) best = h;
      }
    }
    return best;
  };
}

const RAYS = 24, DIRS = Array.from({ length: RAYS }, (_, i) => { const u = (i + .5) / RAYS, a = i * 2.399963, r = Math.sqrt(u); return [Math.cos(a) * r, Math.sin(a) * r, Math.sqrt(1 - u)]; });

/* o.ground: the model stands on y = 0; o.floor: darkest a vertex gets; o.eps: paint raised less than this casts no shade */
export function bakeAO(model, o = {}) {
  const at = {}, off = p => { if (!p) return [0, 0, 0]; return p.pivot || [0, 0, 0]; }; for (const p of model.parts) at[p.name] = off(p);
  const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (const p of model.parts) { p.geo.computeBoundingBox(); const q = at[p.name], bb = p.geo.boundingBox; ['x', 'y', 'z'].forEach((k, i) => { lo[i] = Math.min(lo[i], bb.min[k] + q[i]); hi[i] = Math.max(hi[i], bb.max[k] + q[i]); }); }
  const size = Math.cbrt(hi.reduce((a, h, k) => a * Math.max(h - lo[k], .1), 1)), far = o.far ?? Math.min(1.5, Math.max(.12, size * .3)), max = o.edge ?? size * .11;
  for (const p of model.parts) if (!STILL.test(p.name)) p.geo = split(p.geo, max);
  const T = []; for (const p of model.parts) if (!STILL.test(p.name)) { const a = p.geo.attributes.position.array, q = at[p.name]; for (let i = 0; i < a.length; i++) T.push(a[i] + q[i % 3]); }
  const hit = tree(Float32Array.from(T)), seen = new Map(), eps = o.eps ?? size * 6e-4;
  for (const p of model.parts) {
    if (STILL.test(p.name)) continue; const P = p.geo.attributes.position, N = p.geo.attributes.normal, C = p.geo.attributes.color, M = p.geo.attributes.aMat, q = at[p.name];
    for (let i = 0; i < P.count; i++) {
      if (M.getW(i) > .01) continue;
      const x = P.getX(i) + q[0], y = P.getY(i) + q[1], z = P.getZ(i) + q[2], nx = N.getX(i), ny = N.getY(i), nz = N.getZ(i), key = `${Math.round(x * 2e3)},${Math.round(y * 2e3)},${Math.round(z * 2e3)},${Math.round(nx * 12)},${Math.round(ny * 12)},${Math.round(nz * 12)}`;
      let k = seen.get(key);
      if (k === undefined) {
        const s = nz < 0 ? -1 : 1, a = -1 / (s + nz), b = nx * ny * a, tx = [1 + s * nx * nx * a, s * b, -s * nx], ty = [b, s + ny * ny * a, -ny], w = ((Math.imul(Math.round(x * 997) ^ Math.round(z * 1013), 374761393) >>> 8) % 628) / 100, cs = Math.cos(w), sn = Math.sin(w), ox = x + nx * eps, oy = y + ny * eps, oz = z + nz * eps; let occ = 0;
        for (const r of DIRS) {
          const u = r[0] * cs - r[1] * sn, v = r[0] * sn + r[1] * cs, dx = tx[0] * u + ty[0] * v + nx * r[2] || 1e-9, dy = tx[1] * u + ty[1] * v + ny * r[2] || 1e-9, dz = tx[2] * u + ty[2] * v + nz * r[2] || 1e-9;
          let f = 1 - hit(ox, oy, oz, dx, dy, dz, far) / far; if (o.ground && dy < 0) { const gt = Math.max(0, oy) / -dy; if (gt < far) f = Math.max(f, .7 * (1 - gt / far)); } occ += f > 0 ? Math.sqrt(f) : 0;
        }
        k = Math.max(o.floor ?? .22, 1 - occ / RAYS * 1.05); seen.set(key, k);
      }
      C.setXYZ(i, C.getX(i) * k, C.getY(i) * k, C.getZ(i) * k);
    }
    p.geo.computeBoundingSphere();
  }
  return model;
}
