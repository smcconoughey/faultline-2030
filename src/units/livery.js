/* National markings on vehicles and aircraft: roundels, painted flags and flags on aerials, laid onto whatever surface the model
   has there. Each spot is searched for near a guess, so a reshaped hull keeps its markings. +z is forward, +x the vehicle's left. */
import * as THREE from 'three';
import { flagUV } from '../skins.js';
import { nation, aspect, staff } from './flags.js';

const T = Math.PI * 2, dab = hex => [hex, 0, 0, .05, 0, .6];
const ring = (r, n = 14) => Array.from({ length: n }, (_, i) => [Math.sin(i / n * T) * r, Math.cos(i / n * T) * r]);
const star = r => Array.from({ length: 10 }, (_, i) => [Math.sin(i / 10 * T) * (i & 1 ? r * .382 : r), Math.cos(i / 10 * T) * (i & 1 ? r * .382 : r)]);
const bar = (w, h) => [[-w, -h], [w, -h], [w, h], [-w, h]];
/* layers from the skin outward, for a mark one unit in radius */
const MARKS = {
  coalition: [[ring(1), 0x50565c], [[...bar(2, .32)], 0x50565c], [star(.94), 0xa9aeb1]],
  uk: [[ring(1), 0x5f7597], [ring(.45), 0xb27a74]],
  meridian: [[bar(1.75, .27), 0xd9b93a], [star(1.12), 0xd9b93a], [bar(1.68, .17), 0xb8272b], [star(.92), 0xb8272b]],
  russia: [[star(1.24), 0x2b4f96], [star(1.12), 0xe6e4de], [star(.94), 0xb8272b]],
  korea: [[ring(1.12, 20), 0x2b5296], [ring(.97, 20), 0xe6e4de], [ring(.9, 20), 0xb8272b], [ring(.76, 20), 0xe6e4de], [star(.72), 0xb8272b]],
};

/* triangles of the body near a window, flattened to the two axes across the view */
function facing(b, part, ax, sgn) {
  const L = [], u = ax === 0 ? 2 : 0, v = ax === 1 ? 2 : 1, pv = b.info[part].pivot;
  for (const g of b.parts.get(part)) {
    const p = g.attributes.position.array, I = g.index ? g.index.array : null, n = I ? I.length : p.length / 3;
    for (let i = 0; i < n; i += 3) { const q = [0, 1, 2].map(k => (I ? I[i + k] : i + k) * 3), t = q.map(k => [p[k + u] + pv[u], p[k + v] + pv[v], (p[k + ax] + pv[ax]) * sgn]);
      const A = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0]); if (Math.abs(A) < 1e-9) continue;
      L.push([Math.min(t[0][0], t[1][0], t[2][0]), Math.max(t[0][0], t[1][0], t[2][0]), Math.min(t[0][1], t[1][1], t[2][1]), Math.max(t[0][1], t[1][1], t[2][1]), t, A]); }
  }
  return L;
}
const hit = (L, a, c) => { let d = -1e9; for (const [x0, x1, y0, y1, t, A] of L) { if (a < x0 || a > x1 || c < y0 || c > y1) continue; const w1 = ((a - t[0][0]) * (t[2][1] - t[0][1]) - (c - t[0][1]) * (t[2][0] - t[0][0])) / A, w2 = ((t[1][0] - t[0][0]) * (c - t[0][1]) - (t[1][1] - t[0][1]) * (a - t[0][0])) / A; if (w1 < -1e-6 || w2 < -1e-6 || w1 + w2 > 1.000001) continue; const q = t[0][2] + (t[1][2] - t[0][2]) * w1 + (t[2][2] - t[0][2]) * w2; if (q > d) d = q; } return d; };
/* flattest place for a w × h mark around (a, c): [a, c, size kept] */
function fit(L, a, c, w, h, da, dc, soft = .1) {
  for (const k of [1, .82, .66, .52]) {
    let best = null; const W = w * k / 2, H = h * k / 2;
    for (let i = -4; i <= 4; i++) for (let j = -4; j <= 4; j++) {
      const x = a + i / 4 * da, y = c + j / 4 * dc, m = hit(L, x, y); if (m < -1e8) continue; let lo = m, hi = m, ok = true;
      for (const [p, q] of [[-1, -1], [0, -1], [1, -1], [-1, 0], [1, 0], [-1, 1], [0, 1], [1, 1]]) { const d = hit(L, x + p * W, y + q * H); if (d < -1e8) { ok = false; break; } lo = Math.min(lo, d); hi = Math.max(hi, d); }
      if (!ok || hi - lo > soft * Math.max(W, H) * 2 + .01) continue; const s = (hi - lo) / Math.max(W, H) + (Math.abs(i) + Math.abs(j)) * .035; if (!best || s < best[3]) best = [x, y, k, s];
    }
    if (best) return best;
  }
  return null;
}
const point = (ax, sgn, a, c, d) => (ax === 0 ? [d * sgn, c, a] : [a, d * sgn, c]);
function lay(b, part, L, ax, sgn, tris, lift, col, uvs) {
  const pos = [], at = tris.map(t => t.map(([a, c]) => hit(L, a, c))), some = at.flat().find(d => d > -1e8); if (some == null) return;
  for (const [i, t] of tris.entries()) { let q = t.map(([a, c], j) => point(ax, sgn, a, c, (at[i][j] < -1e8 ? some : at[i][j]) + lift)); const n = [0, 1, 2].map(i => 0), e = q[1].map((v, i) => v - q[0][i]), f = q[2].map((v, i) => v - q[0][i]); n[0] = e[1] * f[2] - e[2] * f[1]; n[1] = e[2] * f[0] - e[0] * f[2]; n[2] = e[0] * f[1] - e[1] * f[0]; if (n[ax] * sgn < 0) q = [q[0], q[2], q[1]], t.flip = true; pos.push(...q[0], ...q[1], ...q[2]); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); if (uvs) g.setAttribute('uv', new THREE.Float32BufferAttribute(tris.flatMap((t, i) => { const [p, q, r] = uvs[i]; return t.flip ? [...p, ...r, ...q] : [...p, ...q, ...r]; }), 2)); g.computeVertexNormals();
  const cur = b.cur; b.part(part); b._add(g, col, 0, 0, 0, 1, 1, 1, uvs ? { uv: 1 } : {}); b.cur = cur;
}
/* roundel or star: ax 1 on top of a wing with its head forward, ax 0 on a side with its head up */
function badge(b, part, L, ax, sgn, a, c, r, layers, k = 1) {
  layers.forEach(([pts, hex], i) => { const n = pts.length, tr = []; pts.forEach((p, k) => { const q = pts[(k + 1) % n], A = [a + p[0] * r, c + p[1] * r], B = [a + q[0] * r, c + q[1] * r], m = [a + p[0] * r * .5, c + p[1] * r * .5], w = [a + q[0] * r * .5, c + q[1] * r * .5]; tr.push([[a, c], m, w], [m, A, B], [m, B, w]); }); lay(b, part, L, ax, sgn, tr, (.006 + i * .005) * k, dab(hex)); });
}
/* flag painted on a side; on American vehicles the hoist always leads */
function painted(b, part, L, sgn, z, y, w, n) {
  const h = w / aspect(n), tr = [], uv = [], N = 4, m = n === 'usa' || sgn > 0 ? 1 : -1; for (let i = 0; i < N; i++) { const s = i / N, e = (i + 1) / N, P = (u, v) => [z + w * m * (.5 - u), y + h * (v - .5)]; tr.push([P(s, 0), P(e, 0), P(e, 1)], [P(s, 0), P(e, 1), P(s, 1)]); uv.push([[s, 0], [e, 0], [e, 1]], [[s, 0], [e, 1], [s, 1]]); }
  lay(b, part, L, 0, sgn, tr, .008, [0xc4c4c2, 0, 0, .2, 0, .6], uv.map(t => t.map(q => flagUV(n, ...q))));
}
const bounds = (b, part) => { const B = new THREE.Box3(), q = new THREE.Box3(), pv = new THREE.Vector3(...b.info[part].pivot); for (const g of b.parts.get(part)) { g.computeBoundingBox(); q.copy(g.boundingBox).translate(pv); B.union(q); } return B; };

/* aerials with a flag: [x, z] as shares of the part's half-width and half-length from its middle, staff height, flag width */
const AERIAL = {
  c_paladin: ['turret', .3, -.84, 1.1, .7], c_abrams: ['turret', .62, -.72, 1.25, .8], c_abv: ['turret', .66, -.93, 1.5, .8], b_rch: ['turret', -.5, -.82, 1.25, .8], b_bush: ['body', .5, -.6, 1.35, .62], c_humvee: ['body', .7, -.86, 1.3, .6], c_bradley: ['turret', .55, -.6, 1.0, .62], b_challenger: ['turret', -.6, -.74, 1.25, .8], b_jackal: ['body', .6, -.86, 1.35, .62], b_warrior: ['turret', .5, -.6, 1.0, .62],
  m_armata: ['turret', .55, -.72, 1.2, .74], m_command: ['body', -.6, -.8, 1.3, .66], m_t90: ['turret', .6, -.7, 1.1, .7], r_t14: ['turret', .5, -.8, 1.2, .74], r_t90m: ['turret', .55, -.72, 1.1, .7], r_tigr: ['body', .65, -.86, 1.3, .6], r_t72: ['turret', .5, -.7, 1.0, .62],
  m_99a: ['turret', .55, -.7, 1.2, .74], r_bmd4: ['turret', .45, -.7, 1.0, .6], r_sprut: ['turret', -.4, -.62, 1.3, .7], c_lav: ['turret', .6, -.5, 1.0, .62], b_viking: ['body', .7, -.12, 1.3, .7], m_zbd03: ['body', -.95, -.12, 1.1, .66], k_tractor: ['body', 1.0, -.3, 1.4, .8], a_safir: ['body', -.8, -.86, 1.7, .8], k_chonma: ['turret', .55, -.74, 1.2, .74], k_pokpung: ['turret', .55, -.72, 1.1, .7], a_technical: ['body', .72, -.62, 1.5, .8], a_t55: ['turret', .55, -.7, 1.2, .8], a_scud: ['body', .7, .55, 1.0, .6],
};
/* flags painted on doors and sides: [z share, y share, width] */
const DOOR = { k_hs17: [.25, .47, .62], c_himars: [.6, .28, .34], c_avenger: [-.17, .28, .36], b_archer: [.42, .4, .5], b_ajax: [-.2, .255, .46], b_mlrs: [.72, .6, .44], b_stormer: [-.5, .5, .4], b_dragonfire: [.72, .55, .46], m_truck: [.7, .6, .46], m_smerch: [.6, .33, .46], m_phl: [.6, .33, .46], m_msta: [-.5, .5, .46], m_btr: [-.5, .55, .42], r_kamaz: [.7, .6, .46], r_btr: [-.55, .55, .42], r_msta: [-.5, .5, .46], r_tornado: [.74, .6, .46], r_krasukha: [.74, .6, .46], k_koksan: [-.4, .5, .46], k_truck: [.7, .6, .46] };
/* big transports wear the flag on the fin */
const FIN = { c_cargo: .9, c_chinook: .5, c_gunship: .7, c_tanker: .7, r_atlant: .8 };

/* where the mark goes on a helicopter's side when the usual spot is no good, or on a big aircraft that wears one there: [z share, y share, bend allowed, search, largest radius] */
const SIDE = { c_chinook: [.486, .396, .2, .015, .19], k_md500: [.555, .46, .7, .015], r_ka52: [.42, .4, .7, .02], m_kj500: [.388, .22, .8, .012], c_tanker: [.252, .32, .4, .012, .27], r_atlant: [.39, .74, .6, .02, .56] };

/* wing marks that need another spot or size: [span share, largest radius as a share of the half-span] */
const WING = { c_f35: [.67, .085], c_f47: [.5, .08], b_f35b: [.66, .125] };

export function livery(b, def) {
  if (def.armor === 'inf' || !b.parts.has('body')) return; const id = def.id, n = nation(def.f);
  const A = AERIAL[id]; if (A && b.parts.has(A[0])) {
    const B = bounds(b, A[0]), L = facing(b, A[0], 1, 1), cx = (B.min.x + B.max.x) / 2, cz = (B.min.z + B.max.z) / 2, hx = (B.max.x - B.min.x) / 2, hz = (B.max.z - B.min.z) / 2;
    const s = fit(L, cx + hx * A[1] * .8, cz + hz * A[2] * .9, .12, .12, hx * .25, hz * .2, .5); if (s) { const cur = b.cur; b.part(A[0]); staff(b, n, s[0], hit(L, s[0], s[1]) - .03, s[1], A[3], A[4], { r: .009 }); b.cur = cur; }
  }
  const B = bounds(b, 'body'), H = B.max.y - B.min.y, len = B.max.z - B.min.z;
  const D = DOOR[id]; if (D) for (const s of [1, -1]) { const L = facing(b, 'body', 0, s), q = fit(L, B.min.z + len * (.5 + D[0] / 2), B.min.y + H * D[1], D[2], D[2] / aspect(n), len * .09, H * .14); if (q) painted(b, 'body', L, s, q[0], q[1], D[2] * q[2], n); }
  if (!def.fly) return;
  if (FIN[id]) for (const s of [1, -1]) { const L = facing(b, 'body', 0, s), q = fit(L, B.min.z + len * .09, B.min.y + H * .84, FIN[id], FIN[id] / aspect(n), len * .08, H * .1); if (q) painted(b, 'body', L, s, q[0], q[1], FIN[id] * q[2], n); }
  const M = MARKS[def.f]; if (!M || b.bare || (def.hp || 0) < 100) return;
  if (def.fw) {
    const L = facing(b, 'body', 1, 1), half = (B.max.x - B.min.x) / 2, [wx, wr] = WING[id] || [.6, .16];
    for (const s of def.f === 'coalition' ? [1] : [1, -1]) {
      const x = s * half * wx, zs = []; for (let i = 0; i <= 60; i++) { const z = B.min.z + len * i / 60; if (hit(L, x, z) > -1e8) zs.push(z); } if (zs.length < 3) continue;
      let lo = 0, hi = 0; for (let i = 1, st = zs[0]; i <= zs.length; i++) if (i === zs.length || zs[i] - zs[i - 1] > len * .03) { if (zs[i - 1] - st > hi - lo) { lo = st; hi = zs[i - 1]; } st = zs[i]; } const ch = hi - lo, r = Math.min(ch * .3, half * wr), wide = def.f === 'coalition' || def.f === 'meridian' ? 3.6 : 2;
      const q = fit(L, x, lo + ch * .5, r * wide, r * 2, half * .12, ch * .14, .12); if (q) badge(b, 'body', L, 1, 1, q[0], q[1], r * q[2], M);
    }
  }
  if (!def.fw || SIDE[id]) for (const s of [1, -1]) {
    const [sz, sy, bend, go, cap = .26] = SIDE[id] || [.36, .5, .16, .14];
    const L = facing(b, 'body', 0, s), r = Math.min(H * .1, cap), wide = def.f === 'coalition' || def.f === 'meridian' ? 3.6 : 2, q = fit(L, B.min.z + len * sz, B.min.y + H * sy, r * wide, r * 2, len * go, H * go, bend); if (q) badge(b, 'body', L, 0, s, q[0], q[1], r * q[2], M, cap / .26);
  }
}
