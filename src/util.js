export const PI = Math.PI, TAU = Math.PI * 2, HP = Math.PI / 2;
export const lerp = (a, b, t) => a + (b - a) * t;
export const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
export const sstep = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
export const angDiff = (a, b) => { let d = (a - b) % TAU; if (d > PI) d -= TAU; if (d < -PI) d += TAU; return d; };
export const turnTo = (c, w, m) => { const d = angDiff(w, c); return Math.abs(d) <= m ? w : c + Math.sign(d) * m; };
/* Math.hypot differs between browsers in the last bit (V8 scales and Kahan-sums, Firefox calls fdlibm, Safari its own libm), and the lockstep
   sim must come out the same everywhere. These repeat V8's algorithm with plain arithmetic and sqrt, which IEEE fixes exactly in every engine,
   so results stay bit-identical to Chrome's Math.hypot (existing replays still match) and they skip the builtin's argument array. */
export function hyp(x, y) {
  x = Math.abs(x); y = Math.abs(y); const m = x > y ? x : y;
  if (x === Infinity || y === Infinity) return Infinity; if (x !== x || y !== y) return NaN; if (m === 0) return 0;
  const a = x / m, b = y / m; return Math.sqrt(a * a + b * b) * m;
}
export function hyp3(x, y, z) {
  x = Math.abs(x); y = Math.abs(y); z = Math.abs(z); let m = x > y ? x : y; if (z > m) m = z;
  if (x === Infinity || y === Infinity || z === Infinity) return Infinity; if (x !== x || y !== y || z !== z) return NaN; if (m === 0) return 0;
  const a = x / m, b = y / m, c = z / m, s1 = a * a, s2 = b * b, p2 = s1 + s2, k = (p2 - s1) - s2;
  return Math.sqrt(p2 + (c * c - k)) * m;
}
export const dist = (ax, az, bx, bz) => hyp(ax - bx, az - bz);
export const $ = s => document.querySelector(s);

export function mkRng(seed) {
  let s = seed | 0;
  const r = () => { s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  r.range = (a, b) => a + (b - a) * r();
  r.int = (a, b) => Math.floor(a + (b - a + 1) * r());
  r.pick = arr => arr[Math.floor(r() * arr.length)];
  return r;
}

export const hash2 = (x, z) => { const n = Math.sin(x * 127.1 + z * 311.7) * 43758.5453; return n - Math.floor(n); };
export function vnoise(x, z) {
  const ix = Math.floor(x), iz = Math.floor(z), fx = x - ix, fz = z - iz;
  const u = fx * fx * (3 - 2 * fx), v = fz * fz * (3 - 2 * fz);
  const a = hash2(ix, iz), b = hash2(ix + 1, iz), c = hash2(ix, iz + 1), d = hash2(ix + 1, iz + 1);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}
export const fbm = (x, z, o = 4) => { let s = 0, a = .5, f = 1, n = 0; for (let i = 0; i < o; i++) { s += vnoise(x * f, z * f) * a; n += a; a *= .5; f *= 2.03; } return s / n; };
export const ridge = (x, z) => 1 - Math.abs(fbm(x, z, 3) * 2 - 1);

export function segDist(px, pz, ax, az, bx, bz) {
  const dx = bx - ax, dz = bz - az, l2 = dx * dx + dz * dz;
  const t = l2 ? clamp(((px - ax) * dx + (pz - az) * dz) / l2, 0, 1) : 0;
  return hyp(px - ax - dx * t, pz - az - dz * t);
}
export function polyDist(px, pz, pts) {
  let m = 1e9;
  for (let i = 0; i < pts.length - 1; i++) m = Math.min(m, segDist(px, pz, pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1]));
  return m;
}
export const rot2 = (x, z, a) => { const c = Math.cos(a), s = Math.sin(a); return [x * c - z * s, x * s + z * c]; };
export const fmtTime = t => Math.floor(t / 60) + ':' + String(Math.floor(t % 60)).padStart(2, '0');

export class Heap {
  constructor() { this.f = []; this.i = []; }
  clear() { this.f.length = 0; this.i.length = 0; }
  get size() { return this.f.length; }
  push(f, i) { const F = this.f, I = this.i; let k = F.length; F.push(f); I.push(i); while (k > 0) { const q = (k - 1) >> 1; if (F[q] <= f) break; F[k] = F[q]; I[k] = I[q]; k = q; } F[k] = f; I[k] = i; }
  pop() { const F = this.f, I = this.i, top = I[0], f = F.pop(), i = I.pop(), n = F.length; if (n) { let k = 0; for (;;) { let c = 2 * k + 1; if (c >= n) break; if (c + 1 < n && F[c + 1] < F[c]) c++; if (F[c] >= f) break; F[k] = F[c]; I[k] = I[c]; k = c; } F[k] = f; I[k] = i; } return top; }
}
