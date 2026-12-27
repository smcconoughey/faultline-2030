import * as THREE from 'three';
import { uvOf } from '../skins.js';
import { HP, sstep, lerp } from '../util.js';

/* People. A figure is posed as a skeleton first; cloth, boots and vests are then sculpted around the posed bones as
   signed distance fields and meshed, so joints and folds flow into each other. Facing +z, right hand at -x. */

/* ---------------- vectors ---------------- */
export const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], sub = (a, b) => add(a, b, -1), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], len = a => Math.hypot(a[0], a[1], a[2]), unit = a => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const mixv = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
const _v = new THREE.Vector3();
export const at = (m, x, y, z) => _v.set(x, y, z).applyMatrix4(m).toArray(), dirOf = (m, x, y, z) => _v.set(x, y, z).transformDirection(m).toArray();
export const frame = (p, yaw = 0, pitch = 0, roll = 0) => new THREE.Matrix4().compose(new THREE.Vector3(...p), new THREE.Quaternion().setFromEuler(new THREE.Euler(pitch, yaw, roll, 'YXZ')), new THREE.Vector3(1, 1, 1));
/* frame with +z along `z` and +y as near `y` as it can be */
export const aim = (p, z, y = [0, 1, 0]) => { z = unit(z); let x = cross(y, z); if (len(x) < 1e-4) x = [1, 0, 0]; x = unit(x); y = cross(z, x); return new THREE.Matrix4().makeBasis(new THREE.Vector3(...x), new THREE.Vector3(...y), new THREE.Vector3(...z)).setPosition(...p); };

/* ---------------- distance fields ---------------- */
const smin = (a, b, k) => { const h = Math.max(k - Math.abs(a - b), 0) / k; return Math.min(a, b) - h * h * k * .25; };
/* capsule with a different radius at each end */
export function cone(a, b, r1, r2) {
  const bx = b[0] - a[0], by = b[1] - a[1], bz = b[2] - a[2], l2 = bx * bx + by * by + bz * bz, rr = r1 - r2, a2 = l2 - rr * rr, il = 1 / l2;
  const f = (x, y, z) => {
    const px = x - a[0], py = y - a[1], pz = z - a[2], t = px * bx + py * by + pz * bz, w = t - l2, ex = px * l2 - bx * t, ey = py * l2 - by * t, ez = pz * l2 - bz * t, x2 = ex * ex + ey * ey + ez * ez, y2 = t * t * l2, z2 = w * w * l2, k = Math.sign(rr) * rr * rr * x2;
    if (Math.sign(w) * a2 * z2 > k) return Math.sqrt(x2 + z2) * il - r2;
    if (Math.sign(t) * a2 * y2 < k) return Math.sqrt(x2 + y2) * il - r1;
    return (Math.sqrt(x2 * a2 * il) + t * rr) * il - r1;
  };
  const r = Math.max(r1, r2); f.lo = [0, 1, 2].map(i => Math.min(a[i], b[i]) - r); f.hi = [0, 1, 2].map(i => Math.max(a[i], b[i]) + r); return f;
}
const inv = m => new THREE.Matrix4().copy(m).invert().elements;
export function ell(m, c, r) {
  const e = inv(m), R = Math.max(...r), w = at(m, ...c);
  const f = (x, y, z) => {
    const X = e[0] * x + e[4] * y + e[8] * z + e[12] - c[0], Y = e[1] * x + e[5] * y + e[9] * z + e[13] - c[1], Z = e[2] * x + e[6] * y + e[10] * z + e[14] - c[2];
    const k0 = Math.hypot(X / r[0], Y / r[1], Z / r[2]), k1 = Math.hypot(X / (r[0] * r[0]), Y / (r[1] * r[1]), Z / (r[2] * r[2])); return k1 < 1e-6 ? -Math.min(...r) : k0 * (k0 - 1) / k1;
  };
  f.lo = w.map(v => v - R); f.hi = w.map(v => v + R); return f;
}
/* rounded box in a frame */
export function slab(m, c, h, rad = .02) {
  const e = inv(m), R = Math.hypot(...h), w = at(m, ...c);
  const f = (x, y, z) => {
    const X = Math.abs(e[0] * x + e[4] * y + e[8] * z + e[12] - c[0]) - h[0] + rad, Y = Math.abs(e[1] * x + e[5] * y + e[9] * z + e[13] - c[1]) - h[1] + rad, Z = Math.abs(e[2] * x + e[6] * y + e[10] * z + e[14] - c[2]) - h[2] + rad;
    return Math.hypot(Math.max(X, 0), Math.max(Y, 0), Math.max(Z, 0)) + Math.min(Math.max(X, Y, Z), 0) - rad;
  };
  f.lo = w.map(v => v - R); f.hi = w.map(v => v + R); return f;
}
const bounds = fs => { const lo = [9, 9, 9], hi = [-9, -9, -9]; for (const f of fs) for (let i = 0; i < 3; i++) { lo[i] = Math.min(lo[i], f.lo[i]); hi[i] = Math.max(hi[i], f.hi[i]); } return { lo, hi }; };
export const blend = (fs, k = .03) => { const f = (x, y, z) => { let d = 9; for (const q of fs) d = smin(d, q(x, y, z), q.k || k); return d; }; return Object.assign(f, bounds(fs)); };
export const wrap = (src, fn) => Object.assign(fn, { lo: src.lo, hi: src.hi });

const hsh = (x, y, z) => { let n = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 1274126177); n = Math.imul(n ^ (n >>> 13), 1103515245); return ((n ^ (n >>> 16)) >>> 0) / 4294967295; };
export function noise(x, y, z) {
  const i = Math.floor(x), j = Math.floor(y), k = Math.floor(z); let u = x - i, v = y - j, w = z - k; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); w = w * w * (3 - 2 * w);
  return lerp(lerp(lerp(hsh(i, j, k), hsh(i + 1, j, k), u), lerp(hsh(i, j + 1, k), hsh(i + 1, j + 1, k), u), v), lerp(lerp(hsh(i, j, k + 1), hsh(i + 1, j, k + 1), u), lerp(hsh(i, j + 1, k + 1), hsh(i + 1, j + 1, k + 1), u), v), w);
}
/* cut a field along planes [point, outward normal]; the mesher snaps to them so hems and cuffs come out straight */
export const clipped = (f, clip) => Object.assign(wrap(f, (x, y, z) => { let d = f(x, y, z); for (const [q, n] of clip) d = Math.max(d, (x - q[0]) * n[0] + (y - q[1]) * n[1] + (z - q[2]) * n[2]); return d; }), { raw: f, clip });
/* creases in cloth: shallow everywhere, deeper where it bunches at a joint; `run` is the direction the limb hangs */
const ridge = (x, y, z) => { const n = Math.abs(noise(x, y, z) * 2 - 1); return n * n * (3 - 2 * n); };
function creased(f, joints, amp = .0045, seed = 0) {
  if (f.clip) return clipped(creased(f.raw, joints, amp, seed), f.clip);
  return wrap(f, (x, y, z) => {
    const d = f(x, y, z); if (d > .05 || d < -.06) return d;
    let k = amp; for (const j of joints) { const q = Math.hypot(x - j[0], y - j[1], z - j[2]); if (q < j[3]) k += j[4] * (1 - q / j[3]); }
    return d + k * (ridge(x * 13 + seed, y * 19 + x * 7, z * 13 - seed) * -1.1 + .55);
  });
}

/* surface nets over a distance field: h is the cell size */
export function mesh(f, h, o = {}) {
  const lo = f.lo.map(v => v - h * 1.5), n = [0, 1, 2].map(i => Math.ceil((f.hi[i] + h * 1.5 - lo[i]) / h) + 1), [nx, ny, nz] = n, G = new Float32Array(nx * ny * nz), id = (i, j, k) => (k * ny + j) * nx + i;
  for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) G[id(i, j, k)] = f(lo[0] + i * h, lo[1] + j * h, lo[2] + k * h);
  const vi = new Int32Array(nx * ny * nz).fill(-1), P = [], N = [], I = [], E = [];
  for (let a = 0; a < 8; a++) for (const s of [1, 2, 4]) if (!(a & s)) E.push([a, a | s]);
  const e = o.eps || .006, grad = p => unit([f(p[0] + e, p[1], p[2]) - f(p[0] - e, p[1], p[2]), f(p[0], p[1] + e, p[2]) - f(p[0], p[1] - e, p[2]), f(p[0], p[1], p[2] + e) - f(p[0], p[1], p[2] - e)]);
  for (let k = 0; k < nz - 1; k++) for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
    const c = []; let m = 0; for (let a = 0; a < 8; a++) { c[a] = G[id(i + (a & 1), j + (a >> 1 & 1), k + (a >> 2))]; if (c[a] < 0) m |= 1 << a; }
    if (!m || m === 255) continue;
    let x = 0, y = 0, z = 0, q = 0; for (const [a, b] of E) if ((c[a] < 0) !== (c[b] < 0)) { const t = c[a] / (c[a] - c[b]); x += lerp(a & 1, b & 1, t); y += lerp(a >> 1 & 1, b >> 1 & 1, t); z += lerp(a >> 2, b >> 2, t); q++; }
    let p = [lo[0] + (i + x / q) * h, lo[1] + (j + y / q) * h, lo[2] + (k + z / q) * h];
    for (let r = 0; r < 2; r++) { const g = grad(p), d = Math.max(-h * .5, Math.min(h * .5, f(...p))); p = add(p, g, -d * .8); }
    let g = null; if (f.clip) for (const [q, n] of f.clip) { const d = dot(sub(p, q), n); if (Math.abs(d) < h * .55) { p = add(p, n, -d); g = f.raw; } }
    vi[id(i, j, k)] = P.length; P.push(p); N.push(g ? unit([g(p[0] + e, p[1], p[2]) - g(p[0] - e, p[1], p[2]), g(p[0], p[1] + e, p[2]) - g(p[0], p[1] - e, p[2]), g(p[0], p[1], p[2] + e) - g(p[0], p[1], p[2] - e)]) : grad(p));
  }
  const quad = (a, b, c, d, flip) => { if (a < 0 || b < 0 || c < 0 || d < 0) return; const D = (p, q) => len(sub(P[p], P[q])); const t = D(a, c) < D(b, d) ? [[a, b, c], [a, c, d]] : [[a, b, d], [b, c, d]]; for (const s of t) I.push(...(flip ? [s[0], s[2], s[1]] : s)); };
  for (let k = 1; k < nz - 1; k++) for (let j = 1; j < ny - 1; j++) for (let i = 1; i < nx - 1; i++) {
    const s = G[id(i, j, k)] < 0;
    if (s !== G[id(i + 1, j, k)] < 0) quad(vi[id(i, j - 1, k - 1)], vi[id(i, j, k - 1)], vi[id(i, j, k)], vi[id(i, j - 1, k)], !s);
    if (s !== G[id(i, j + 1, k)] < 0) quad(vi[id(i - 1, j, k - 1)], vi[id(i - 1, j, k)], vi[id(i, j, k)], vi[id(i, j, k - 1)], !s);
    if (s !== G[id(i, j, k + 1)] < 0) quad(vi[id(i - 1, j - 1, k)], vi[id(i, j - 1, k)], vi[id(i, j, k)], vi[id(i - 1, j, k)], !s);
  }
  return { P, N, I };
}
/* point and normal where a ray from `o` along `d` leaves the field */
export function leave(f, o, d, far = .5) { let t = far; for (let i = 0; i < 48 && t > 0; i++) { const v = f(o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t); if (v < .0008) break; t -= Math.max(.001, v * .8); } const p = add(o, d, t), e = .012; return { p, n: unit([f(p[0] + e, p[1], p[2]) - f(p[0] - e, p[1], p[2]), f(p[0], p[1] + e, p[2]) - f(p[0], p[1] - e, p[2]), f(p[0], p[1], p[2] + e) - f(p[0], p[1], p[2] - e)]), t }; }

/* ---------------- putting meshes on a model ---------------- */
const _c = new THREE.Color();
export const lin = hex => { _c.setHex(hex); return [_c.r, _c.g, _c.b]; };
const tri = t => { t = Math.abs(t) % 2; return t > 1 ? 2 - t : t; };
/* cloth is mapped by projecting along the nearest axis and mirroring the tile, so camouflage never shows a seam */
export const cloth = (kit, reg, u, v) => { const r = SIZE[reg]; return uvOf(kit, reg, tri(u / r[0] + .5), tri(v / r[1] + .5)); };
/* metres covered by a tile of each atlas region */
const SIZE = { cloth: [.8, .8], legs: [.8, .36], web: [.24, .24], cover: [.3, .3], denim: [.5, .5], knit: [.3, .3], check: [.42, .42], weave: [.5, .5], hair: [.16, .16], stripe: [.4, .4] };
/* paint(p, n) -> { c: linear rgb, tile: [kit, region], uv } per vertex; flat attributes from o */
export function put(b, m, paint, o = {}) {
  const n = m.I.length, pos = new Float32Array(n * 3), nor = new Float32Array(n * 3), col = new Float32Array(n * 3), mat = new Float32Array(n * 4), rough = new Float32Array(n).fill(o.rough ?? .88), uv = new Float32Array(n * 2).fill(-1), pv = b.info[b.cur].pivot, V = m.P.map((p, i) => paint(p, m.N[i], i));
  let w = 0;
  for (let t = 0; t < n; t += 3) {
    const T = [m.I[t], m.I[t + 1], m.I[t + 2]]; if (o.keep && !o.keep(T.map(i => m.P[i]))) continue;
    const fn = cross(sub(m.P[T[1]], m.P[T[0]]), sub(m.P[T[2]], m.P[T[0]])), ax = Math.abs(fn[0]), ay = Math.abs(fn[1]), az = Math.abs(fn[2]), c0 = m.P[T[0]], tile = o.tile && o.tile(c0, unit(fn));
    const nn = add(add(m.N[T[0]], m.N[T[1]]), m.N[T[2]]); if (!o.both && dot(fn, nn) < 0) T.reverse();
    for (const i of T) {
      const p = m.P[i], q = m.N[i], c = V[i], M = o.mat ? o.mat(c0) : null; pos.set([p[0] - pv[0], p[1] - pv[1], p[2] - pv[2]], w * 3); nor.set(q, w * 3); col.set(c, w * 3); if (M) mat.set(M, w * 4);
      if (tile) uv.set(tile.uv ? tile.uv(p) : ay > ax && ay > az ? cloth(tile[0], tile[1], p[0], p[2]) : az > ax ? cloth(tile[0], tile[1], p[0], p[1]) : cloth(tile[0], tile[1], p[2] + .3, p[1]), w * 2);
      w++;
    }
  }
  const g = new THREE.BufferGeometry(), S = (k, a, s) => g.setAttribute(k, new THREE.BufferAttribute(a.slice(0, w * s), s)); S('position', pos, 3); S('normal', nor, 3); S('color', col, 3); S('aMat', mat, 4); S('aRough', rough, 1); S('uv', uv, 2);
  g.userData.raw = 1; b.parts.get(b.cur).push(g); return g;
}
/* pieces added by fn() are built around the origin, optionally clothed in an atlas tile, then carried by matrix m */
export function carry(b, m, fn, tile) {
  const l = b.parts.get(b.cur), n0 = l.length, pv = b.info[b.cur].pivot; b.info[b.cur].pivot = [0, 0, 0]; const G = b.grime; b.grime = -1e9; fn(); b.grime = G; b.info[b.cur].pivot = pv;
  const M = m.clone().premultiply(new THREE.Matrix4().makeTranslation(-pv[0], -pv[1], -pv[2]));
  for (let i = n0; i < l.length; i++) {
    const g = l[i]; if (g.userData.done) { g.applyMatrix4(M); continue; }
    const c = g.attributes.color, uv = g.attributes.uv, P = g.attributes.position, A = g.attributes.aMat; if (!g.userData.raw) for (let k = 0; k < c.array.length; k++) c.array[k] /= .62;
    if (tile) for (let k = 0; k < P.count; k += 3) {
      if (A.getX(k) > .5 || A.getZ(k) > .3 || A.getW(k) > 0 || uv.getX(k) > -.5) continue;
      const q = [0, 1, 2].map(j => [P.getX(k + j), P.getY(k + j), P.getZ(k + j)]), f = cross(sub(q[1], q[0]), sub(q[2], q[0])), ax = Math.abs(f[0]), ay = Math.abs(f[1]), az = Math.abs(f[2]);
      q.forEach((p, j) => { const t = ay > ax && ay > az ? cloth(tile[0], tile[1], p[0], p[2]) : az > ax ? cloth(tile[0], tile[1], p[0], p[1]) : cloth(tile[0], tile[1], p[2], p[1]); uv.setXY(k + j, t[0], t[1]); });
    }
    g.userData.done = 1; g.applyMatrix4(M);
  }
}

/* ---------------- skeleton ---------------- */
/* two bones from a to t, bending toward `hint` */
function ik(a, t, l1, l2, hint) {
  let d = sub(t, a), L = len(d); const max = (l1 + l2) * .995, miss = Math.max(0, L - max); if (L > max) { t = add(a, d, max / L); L = max; } d = unit(d);
  const x = (l1 * l1 - l2 * l2 + L * L) / (2 * L), y = Math.sqrt(Math.max(0, l1 * l1 - x * x)), h = unit(sub(hint, [d[0] * dot(hint, d), d[1] * dot(hint, d), d[2] * dot(hint, d)]));
  return { j: add(add(a, d, x), h, y), e: t, miss };
}
/* q: hip [x,y,z], yaw/lean of the pelvis; twist/bend/roll of the chest; look {yaw,pitch,roll} of the head in the world;
   feet { L, R: { p: ankle, yaw, pitch, knee } }; hands { L, R: { w: wrist, elbow } }; build = girth; tall = height scale */
export function skeleton(q) {
  const k = q.tall || 1, F = {}, J = { q, F };
  F.pelvis = frame(q.hip || [0, .955, 0], q.yaw || 0, q.lean || 0, q.sway || 0);
  F.chest = frame(at(F.pelvis, 0, .1, 0), (q.yaw || 0) + (q.twist || 0), (q.lean || 0) + (q.bend || 0), q.roll || 0);
  const nk = at(F.chest, 0, .405, -.012), lk = q.look || {}; F.head = frame(add(add(nk, dirOf(F.chest, 0, 1, 0), .06), [Math.sin(lk.yaw || 0) * .02, .115, .022 * Math.cos(lk.yaw || 0)]), lk.yaw || 0, lk.pitch || 0, lk.roll || 0); J.neck = nk;
  const W = q.fem ? .155 : .178;
  for (const [n, s] of [['L', 1], ['R', -1]]) {
    const ft = q.feet[n], hd = q.hands[n], hip = at(F.pelvis, s * .086, -.045, 0), sh = at(F.chest, s * W, .335 + (hd.lift || 0), -.012);
    const lg = ik(hip, ft.p, .42 * k, .405 * k, ft.knee || [s * .15 + Math.sin(ft.yaw || 0) * .6, 0, 1]), am = ik(sh, hd.w, .285, .262, hd.elbow || [s * .5, -1, -.35]);
    J[n] = { hip, knee: lg.j, ankle: lg.e, sh, elbow: am.j, wrist: am.e, miss: am.miss, foot: frame(lg.e, ft.yaw || 0, ft.pitch || 0) };
  }
  return J;
}

/* Figures that move are split so they can bend: body, thighs (legL/R) and shins with the boots (shinL/R), then either one
   piece for both arms and the weapon they hold plus a loose head (`arms`, 'both'), or an arm each side with the head left on
   the body (`armL/R`, 'pair'; with `fore` they bend at the elbow too, `foreL/R`). Neighbouring pieces share a ball at the joint, so nothing opens up when they turn about it.
   Crews on vehicles have no rig and stay in one piece. meta.rig tells the client how the figure was standing. */
export function rig(b, J, kind, o = {}) {
  const q = J.q, sh = mixv(J.L.sh, J.R.sh, .5), r1 = v => v.map(x => +x.toFixed(4)), turn = f => { const k = f.knee || [0, 0, 1]; return +Math.atan2(k[0], k[2]).toFixed(4); };
  J.parts = { body: ['body'] };
  for (const [n, s] of [['L', 1], ['R', -1]]) { const S = J[n]; J.parts['leg' + n] = ['leg' + n, S.hip]; J.parts['shin' + n] = ['shin' + n, S.knee, 'leg' + n]; J.parts['arm' + n] = kind === 'both' ? ['arms', sh, 'body'] : ['arm' + n, S.sh, 'body']; J.parts['fore' + n] = o.fore ? ['fore' + n, S.elbow, 'arm' + n] : J.parts['arm' + n]; q.feet[n] = { ...q.feet[n], knee: q.feet[n].knee || [s * .15 + Math.sin(q.feet[n].yaw || 0) * .6, 0, 1] }; }
  J.parts.head = kind === 'both' ? ['head', J.neck, 'body'] : ['body'];
  for (const k of ['legL', 'shinL', 'legR', 'shinR', 'armL', 'armR', ...(o.fore ? ['foreL', 'foreR'] : []), 'head', 'body']) on(b, J, k);
  b.meta.rig = { hip: r1(q.hip || [0, .955, 0]), lean: +((q.lean || 0) + (q.bend || 0)).toFixed(4), turn: +((q.yaw || 0) + (q.twist || 0)).toFixed(4), ankle: [r1(J.L.ankle), r1(J.R.ankle)], foot: ['L', 'R'].map(n => [+(q.feet[n].yaw || 0).toFixed(4), +(q.feet[n].pitch || 0).toFixed(4)]), knee: ['L', 'R'].map(n => turn(q.feet[n])), ...o, ...(o.fore ? { fore: [r1(J.L.wrist), r1(J.R.wrist)] } : {}) };
}
/* switch to the part that carries this piece of the body */
export function on(b, J, k) { const r = J.parts && J.parts[k]; if (r) b.part(r[0], r[1] && r[1].slice(), r[2] || null); else if (k.startsWith('leg') || k.startsWith('shin')) { const n = k.slice(-1); b.part('leg' + n, J[n].hip.slice()); } else b.part('body'); }

/* ---------------- body ---------------- */
export function torso(J, o = {}) {
  const { pelvis: p, chest: c } = J.F, g = o.girth || 1, f = J.q.fem, I = 1;
  const fs = f ? [ell(p, [0, -.01, -.008], [.158 * g, .13, .112 * g]), ell(c, [0, .02, .004], [.118 * g, .16, .09 * g]), ell(c, [0, .2, 0], [.142 * g, .19, .104 * g]), ell(c, [.062, .235, .068], [.064, .062, .056]), ell(c, [-.062, .235, .068], [.064, .062, .056])]
    : [ell(p, [0, -.005, 0], [.158 * g, .13, .116 * g]), ell(c, [0, .02, .008], [.142 * g, .17, .108 * g]), ell(c, [0, .2, 0], [.166 * g, .2, .122 * g]), ell(c, [.075, .275, .058], [.082, .07, .056]), ell(c, [-.075, .275, .058], [.082, .07, .056])];
  for (const s of ['L', 'R']) { const S = J[s], x = s === 'L' ? 1 : -1; fs.push(ell(p, [x * .068, -.065, -.045], [.088 * g, .095, .085 * g]), cone(at(c, x * .07, .335, -.018), S.sh, .066, f ? .054 : .066), cone(at(c, 0, .415, -.016), at(c, x * .12, .35, -.022), .048, .042), ell(c, [x * .085, .22, -.055], [.085, .13, .055])); }
  return blend(fs, .045 * I);
}
const sleeve = (S, o, r = .06) => { const l = o.loose ?? .006, a = o.arm || 1, w = o.cuff ?? .034; return [Object.assign(cone(S.sh, S.elbow, r * a + l, .044 * a + l), { k: .035 }), Object.assign(cone(S.elbow, add(S.wrist, unit(sub(S.wrist, S.elbow)), o.short ? 0 : -.012), .045 * a + l, w + l * .5), { k: .02 })]; };
/* jacket or shirt with its sleeves; opts: girth, loose, arm, hem (metres below the hip joint line), flare, short sleeves */
export function jacketField(J, o = {}) {
  const t = torso(J, o), L = o.short ? null : 0, fs = [wrap(t, (x, y, z) => t(x, y, z) - (o.loose ?? .006))];
  if (!J.parts) for (const s of ['L', 'R']) { const S = J[s]; if (o.short) { const m = mixv(S.sh, S.elbow, .72); fs.push(Object.assign(cone(S.sh, m, .066, .06), { k: .035 })); } else fs.push(...sleeve(S, o)); }
  if (o.stub !== 0) for (const n of ['L', 'R']) { const S = J[n]; fs.push(Object.assign(cone(S.hip, mixv(S.hip, S.knee, J.parts ? .06 : .2), .087 * (o.girth || 1) + .008, .078 * (o.girth || 1) + .006), { k: .035 })); }
  if (J.parts && o.hem > .12) o = { ...o, hem: .12, cut: 1 };
  if (o.hem != null) { const p = J.F.pelvis, w = o.flare || 1, g = o.girth || 1, e = inv(p), H = Math.max(.06, (o.hem + .12) / 2), y0 = .1 - H; const sk = (x, y, z) => { const X = e[0] * x + e[4] * y + e[8] * z + e[12], Y = e[1] * x + e[5] * y + e[9] * z + e[13], Z = e[2] * x + e[6] * y + e[10] * z + e[14], t = 1 + (w - 1) * sstep(.08, -o.hem, Y), a = .17 * g * t, c = .134 * g * t, r = Math.hypot(X / a, Z / c); return Math.max((r - 1) * Math.min(a, c), Math.abs(Y - y0) - H); }; const q = at(p, 0, y0, 0), R = Math.max(H, .2 * w * g); sk.lo = q.map(v => v - R); sk.hi = q.map(v => v + R); sk.k = .03; fs.push(sk);
    if (o.hem > .15 || o.cut) { if (!J.parts) for (const n of ['L', 'R']) { const S = J[n]; fs.push(Object.assign(cone(S.hip, mixv(S.hip, S.knee, Math.min(1, o.hem / .42 + .12)), .1 * g + .012, (o.drape || .098) * g * Math.sqrt(w)), { k: .06 })); } let f = blend(fs, .03); if (o.neck) { const q = f, k = cone(at(J.F.chest, 0, .425, .004), at(J.F.chest, 0, .56, .05), .062, .09); f = wrap(q, (x, y, z) => Math.max(q(x, y, z), -k(x, y, z))); } return clipped(f, [[at(p, 0, -o.hem, 0), dirOf(p, 0, -1, 0)]]); } }
  return blend(fs, .03);
}
/* one sleeve on its own, for arms that move */
export function sleeveField(J, n, o = {}) { const S = J[n]; return o.short ? cone(S.sh, mixv(S.sh, S.elbow, .72), .066 + (o.loose ?? .006), .06) : blend(sleeve(S, o, J.q.fem ? .06 : .066), .03); }
/* the skirt of a long coat, half on each thigh */
export function flapField(J, n, o = {}) { const S = J[n], p = J.F.pelvis, g = o.girth || 1, s = n === 'L' ? 1 : -1, m = mixv(J.L.hip, J.R.hip, .5), e = mixv(S.hip, S.knee, Math.min(1, o.hem / .42 + .12)), f = blend([cone(S.hip, e, .1 * g + .012, .112 * g * Math.sqrt(o.flare || 1)), Object.assign(cone(add(m, [s * .03, 0, 0]), add(m, sub(e, S.hip)), .1 * g, .1 * g), { k: .07 })], .06); return clipped(f, [[at(p, 0, -o.hem, 0), dirOf(p, 0, -1, 0)]]); }
export const bunch = J => [[...J.L.elbow, .12, .009], [...J.R.elbow, .12, .009], [...at(J.F.chest, .13, .27, .03), .12, .006], [...at(J.F.chest, -.13, .27, .03), .12, .006], [...at(J.F.pelvis, 0, .1, .05), .17, .006]];
/* one trouser leg, cut at `cut` metres above the ankle; blouse > 0 gathers it over the boot; seg: only the thigh or the shin */
export function legField(J, n, o = {}) {
  const S = J[n], g = o.girth || 1, l = o.loose ?? .008, up = unit(sub(S.knee, S.ankle)), th = mixv(S.hip, S.knee, .45), cf = mixv(S.knee, S.ankle, .32), s = n === 'L' ? 1 : -1, cut = o.cut ?? .1;
  const up2 = o.seg === 'thigh', lo2 = o.seg === 'shin', kn = .053 * g + l;
  if (o.robe && o.seg) { const m = mixv(J.L.hip, J.R.hip, .5), a = mixv(J.L.ankle, J.R.ankle, .5), k = mixv(m, a, .5), r = lerp(.115 * g, o.robe, .5), F = up2 ? blend([cone(S.hip, S.knee, .115 * g, r), Object.assign(cone(m, k, .1 * g, r * .95), { k: .09 })], .02) : clipped(blend([cone(S.knee, S.ankle, r, o.robe), Object.assign(cone(k, a, r * .95, o.robe * .92), { k: .09 })], .02), [[add(S.ankle, up, cut), up.map(v => -v)]]); return F; }
  if (up2) { const fs = [cone(S.hip, S.knee, .083 * g + l, kn)]; if (o.pocket !== 0) fs.push(pocketOf()); return blend(fs, .02); }
  function pocketOf() { const F = aim(mixv(S.hip, S.knee, .56), unit(sub(S.hip, S.knee)), [s, 0, 0]); return Object.assign(slab(F, [0, .068, 0], [.055, .024, .075], .018), { k: .012 }); }
  const fs = [cone(S.hip, S.knee, .083 * g + l, .053 * g + l), cone(S.knee, cf, .053 * g + l, .053 * g + l), cone(cf, add(S.ankle, up, cut), .053 * g + l, (o.leg || .043) + l)];
  if (o.blouse) fs.push(cone(add(S.ankle, up, cut + .035), add(S.ankle, up, cut + .07), .05 + l * .5, .054 + l));
  if (o.robe) { fs.length = 0; fs.push(cone(S.hip, S.ankle, .115 * g, o.robe), Object.assign(cone(mixv(J.L.hip, J.R.hip, .5), mixv(J.L.ankle, J.R.ankle, .5), .1 * g, o.robe * .92), { k: .09 })); }
  if (lo2) fs.shift(); else if (o.pocket !== 0) fs.push(pocketOf());
  const f = blend(fs, .02), c = add(S.ankle, up, cut); return clipped(f, [[c, up.map(v => -v)]]);
}
/* boot or shoe on the foot frame: `shaft` metres of leg above the ankle */
function bootField(J, n, o) {
  const S = J[n], F = S.foot, up = unit(sub(S.knee, S.ankle)), k = o.size || 1, h = o.shaft ?? .17, e = inv(F);
  const fs = [cone(at(F, 0, -.045, -.03), at(F, 0, -.046, .1 * k), .043, .04), cone(at(F, 0, -.02, .02), at(F, .004, -.05, .15 * k), .042, .032), cone(at(F, 0, -.035, -.035), at(F, 0, -.01, -.02), .042, .044)]; if (h > .02) fs.push(cone(S.ankle, add(S.ankle, up, h), .044, o.top || .052));
  const f = blend(fs, .03); return wrap(f, (x, y, z) => Math.max(f(x, y, z), -.068 - (e[1] * x + e[5] * y + e[9] * z + e[13])));
}
const SOLE = [[.028, -.092], [.036, -.06], [.031, .0], [.041, .08], [.04, .135], [.026, .178], [0, .188], [-.024, .178], [-.036, .135], [-.036, .08], [-.028, 0], [-.034, -.06], [-.026, -.092], [0, -.1]];

/* ---------------- shared occlusion and colour ---------------- */
const shadeOf = all => (p, n) => { let o = 0; for (const [t, w] of [[.03, .5], [.075, .35], [.15, .22]]) o += w * Math.max(0, t - all(p[0] + n[0] * t, p[1] + n[1] * t, p[2] + n[2] * t)) / t; return Math.max(.32, 1 - o); };

/* the clothed body: J skeleton; o: { kit, legTile, top, legs (hex tints), jacket, leg, boot: {hex, sole, shaft}, h } */
export function body(b, J, o) {
  const jk = jacketField(J, o.jacket), lf = { L: legField(J, 'L', o.leg), R: legField(J, 'R', o.leg) }, sl = J.sleeve = J.parts ? { L: sleeveField(J, 'L', o.jacket), R: sleeveField(J, 'R', o.jacket) } : { L: jk, R: jk }, all = blend(J.parts ? [jk, sl.L, sl.R, lf.L, lf.R] : [jk, lf.L, lf.R], .02), ao = J.ao = shadeOf(wrap(all, all)); J.skin = jk; J.all = all; J.leg = lf; J.trunk = wrap(torso(J, o.jacket), ((t, q) => (x, y, z) => t(x, y, z) - q)(torso(J, o.jacket), o.jacket.loose ?? .006));
  const h = o.h || .036, topC = lin(o.top ?? 0xffffff), legC = lin(o.legs ?? 0xffffff), e = inv(J.F.pelvis), low = o.jacket.hem != null ? -9 : .02;
  const shade = (c, p, n) => { const a = ao(p, n), d = lerp(.8, 1, sstep(0, .6, p[1])); return [c[0] * a * d, c[1] * a * d, c[2] * a * d]; };
  b.part('body'); const jf = creased(jk, bunch(J), o.crease ?? .0045, o.seed || 0), py = p => e[1] * p[0] + e[5] * p[1] + e[9] * p[2] + e[13];
  put(b, mesh(jf, h), (p, n) => shade(o.paint ? o.paint(p, n, topC, py(p)) : py(p) < low ? legC : topC, p, n), { tile: p => (py(p) < low ? o.legTile || o.tile : o.tile), rough: o.rough });
  if (o.jacket.cut) { const p = J.F.pelvis, g = (o.leg && o.leg.girth) || 1, st = blend([ell(p, [0, -.03, 0], [.146 * g, .11, .11 * g]), ...['L', 'R'].map(n => cone(J[n].hip, mixv(J[n].hip, J[n].knee, .16), .088 * g, .086 * g))], .04); put(b, mesh(st, h * 1.1), (p, n) => shade(legC, p, n), { tile: () => o.legTile || o.tile }); }
  for (const n of ['L', 'R']) {
    const S = J[n], bends = [[...S.knee, .13, .009], [...S.hip, .15, .005], [...add(S.ankle, unit(sub(S.knee, S.ankle)), .14), .1, .008]], cloth = f => put(b, mesh(creased(f, bends, o.crease ?? .0045, 7), h), (p, q) => shade(legC, p, q), { tile: () => o.legTile || o.tile, rough: o.rough });
    if (J.parts) {
      const cut = J.parts['fore' + n][0] !== J.parts['arm' + n][0] && !o.jacket.short, sew = f => put(b, mesh(creased(f, bunch(J), o.crease ?? .0045, o.seed || 0), h), (p, q) => shade(topC, p, q), { tile: () => o.tile, rough: o.rough });
      on(b, J, 'arm' + n); if (!cut) sew(sl[n]); else { const [hi, lo] = sleeve(S, o.jacket, J.q.fem ? .06 : .066); sew(blend([hi], .03)); on(b, J, 'fore' + n); sew(blend([lo], .03)); }
      on(b, J, 'leg' + n); cloth(legField(J, n, { ...o.leg, seg: 'thigh' })); if (o.jacket.hem > .15 && !(o.leg && o.leg.robe)) put(b, mesh(creased(flapField(J, n, o.jacket), bends, o.crease ?? .0045, 3), h), (p, q) => shade(topC, p, q), { tile: () => o.tile, rough: o.rough });
      on(b, J, 'shin' + n); cloth(legField(J, n, { ...o.leg, seg: 'shin' }));
    } else { on(b, J, 'leg' + n); cloth(lf[n]); }
    if (!o.boot) continue; const lite = o.lite;
    const bc = lin(o.boot.hex); put(b, mesh(bootField(J, n, o.boot), o.boot.h || .031), (p, q) => shade(bc, p, q), { rough: o.boot.rough ?? .7 });
    if (!lite) carry(b, S.foot, () => { b.extUp(SOLE.map(q => [q[0] * (n === 'L' ? 1 : -1) * 1.12, q[1] * (o.boot.size || 1)]), .03, 0, -.09, 0, o.boot.sole ?? 0x1c1a18, { bevel: 0, rough: .95 }); if (o.boot.lace) for (let i = 0; i < 4; i++) b.box(.05, .006, .008, 0, -.012 + i * .017, .078 - i * .021, o.boot.lace, { rx: -.75, bevel: 0 }); });
  }
  b.part('body');
}

/* band round a limb from a to c, lying on the cloth */
export function ring(b, f, a, c, hex, o = {}) {
  const d = unit(sub(c, a)), u = unit(cross(Math.abs(d[1]) > .9 ? [0, 0, 1] : [0, 1, 0], d)), v = cross(d, u), n = o.n || 12, P = [], N = [], I = [], C = lin(hex), off = o.off ?? .009, cap = o.cap || .1;
  for (const [t, e] of [[0, -.004], [.06, off], [.94, off], [1, -.004]]) for (let i = 0; i < n; i++) { const g = i / n * Math.PI * 2, m = add([u[0] * Math.cos(g), u[1] * Math.cos(g), u[2] * Math.cos(g)], v, Math.sin(g)), q = mixv(a, c, t); let r = .03; for (let k = 0; k < 24 && r < cap; k++) { const w = f(...add(q, m, r)); if (w > -.001) break; r += Math.max(.0015, -w * .8); } P.push(add(q, m, Math.min(r, cap) + e)); N.push(unit(add(m, d, t ? (t === 1 ? .8 : 0) : -.8))); }
  for (let k = 0; k < 3; k++) for (let i = 0; i < n; i++) { const A = k * n + i, B = k * n + (i + 1) % n; I.push(A, B, B + n, A, B + n, A + n); }
  put(b, { P, N, I }, (p, q) => C.map(w => w * (.8 + .2 * q[1])), { mat: o.mat ? () => o.mat : null, rough: o.rough ?? .8, tile: o.tile ? () => o.tile : null });
}

/* ---------------- hands ---------------- */
/* w wrist, f where the knuckles point, n palm normal, curl 0 open .. 1 fist; `thumb` side is worked out from the hand */
export function hand(b, side, w, f, n, curl, hex, o = {}) {
  const F = aim(w, f, n), s = side === 'L' ? 1 : -1, c = hex, r = o.glove ? .0118 : .0104, k = o.scale || 1.06, P = [], N = [], I = [];
  /* local: z along the hand, y out of the palm, x across */
  const tx = s, seg = (p, q, r0, r1) => { const d = unit(sub(q, p)), u = unit(cross(Math.abs(d[1]) > .9 ? [1, 0, 0] : [0, 1, 0], d)), v = cross(d, u), i0 = P.length; for (const [c0, rr, e] of [[p, r0, 0], [q, r1, 1]]) for (let i = 0; i < 4; i++) { const a = i / 4 * Math.PI * 2 + .785, m = add([u[0] * Math.cos(a), u[1] * Math.cos(a), u[2] * Math.cos(a)], v, Math.sin(a)); P.push(add(c0, m, rr)); N.push(unit(add(m, d, e ? .3 : -.2))); } for (let i = 0; i < 4; i++) { const j = (i + 1) % 4; I.push(i0 + i, i0 + j, i0 + 4 + j, i0 + i, i0 + 4 + j, i0 + 4 + i); } P.push(add(q, d, r1 * .7)); N.push(d); for (let i = 0; i < 4; i++) I.push(i0 + 4 + i, i0 + 4 + (i + 1) % 4, P.length - 1); };
  for (let i = 0; i < 4; i++) { const x = tx * (.03 - i * .02), L = [.04, .044, .041, .033][i], z0 = [.088, .092, .089, .082][i]; let p = [x, -.002, z0], a = curl * .75; for (const [l, da, rr] of [[L, curl * 1.25, r], [L * .66, curl * .95, r * .92], [L * .52, 0, r * .84]]) { const q = [p[0], p[1] + Math.sin(a) * l, p[2] + Math.cos(a) * l]; seg(p, q, rr, rr * .92); p = q; a += da; } }
  { const p = [tx * .03, .004, .022], q = [tx * (.055 - curl * .006), .018 + curl * .014, .058], t = [tx * (.054 - curl * .022), .026 + curl * .02, .088]; seg(p, q, .0145, .0115); seg(q, t, .0112, .0095); }
  const pm = [[-.004, .024, .017], [.02, .034, .0185], [.06, .041, .0165], [.094, .039, .0125]], i0 = P.length, m = 8; pm.forEach(([z, a, c0]) => { for (let i = 0; i < m; i++) { const t = i / m * Math.PI * 2, x = Math.cos(t), y = Math.sin(t); P.push([Math.sign(x) * Math.abs(x) ** .75 * a, Math.sign(y) * Math.abs(y) ** .8 * c0, z]); N.push(unit([x / a, y / c0, 0])); } });
  for (let q = 0; q < 3; q++) for (let i = 0; i < m; i++) { const A = i0 + q * m + i, B = i0 + q * m + (i + 1) % m; I.push(A, B, B + m, A, B + m, A + m); } P.push([0, 0, .1]); N.push([0, 0, 1]); for (let i = 0; i < m; i++) I.push(i0 + 3 * m + i, i0 + 3 * m + (i + 1) % m, P.length - 1);
  const col = o.glove ? lin(c) : lin(c).map(v => v * .86), M = F.clone().scale(new THREE.Vector3(k, k, k)); put(b, { P: P.map(p => at(M, ...p)), N: N.map(v => dirOf(F, ...v)), I }, (p, q) => { const a = .82 + .18 * Math.max(0, q[1] * .5 + .5); return col.map(v => v * a); }, { rough: o.glove ? .85 : .62 });
  if (o.cuff) { const d = unit(f); carry(b, aim(add(w, d, -.012), f, n), () => b.cyl(.034, .03, 0, 0, 0, o.cuff, { rx: HP, seg: 10, rt: 1.06 })); }
}

/* ---------------- heads ---------------- */
const ID = new THREE.Matrix4();
function skull(o) {
  const w = o.fem ? .94 : 1, j = o.fem ? .9 : 1, fs = [ell(ID, [0, .04, -.014], [.076 * w, .088, .096]), ell(ID, [0, -.03, .022], [.0605 * w, .085, .066]), cone([-.047 * j, -.052, .004], [-.012, -.096, .06], .021, .02 * j), cone([.047 * j, -.052, .004], [.012, -.096, .06], .021, .02 * j), Object.assign(cone([-.034, .018, .07], [.034, .018, .07], .015, .015), { k: .02 }), Object.assign(ell(ID, [.037, -.022, .058], [.024, .02, .026]), { k: .022 }), Object.assign(ell(ID, [-.037, -.022, .058], [.024, .02, .026]), { k: .022 })];
  const f = blend(fs, .03), so = [ell(ID, [.031, -.002, .097], [.017, .012, .014]), ell(ID, [-.031, -.002, .097], [.017, .012, .014])], nose = blend([cone([0, .006, .084], [0, -.027, .102 + (o.nose || 0)], .0085, .0115), cone([-.0095, -.031, .092], [.0095, -.031, .092], .0085, .0085), cone([-.012, -.06, .083], [.012, -.06, .083], .0088, .0088), cone([-.01, -.068, .081], [.01, -.068, .081], .0088, .0088)], .008);
  return wrap(f, (x, y, z) => { let d = f(x, y, z); for (const q of so) d = -smin(-d, q(x, y, z), .016); return smin(d, nose(x, y, z), .012); });
}
const skullCache = {};
export const skullOf = o => (skullCache[(o.fem ? 'f' : 'm') + (o.nose || 0)] ||= skull(o));
/* star-shaped surface around `c`: rows of longitude, from the pole down to rim(th); r(dir, th, t) is the distance */
export function dome(c, nl, nr, rim, rad, o = {}) {
  const P = [], N = [], I = [], pole = o.pole || 0;
  for (let k = 0; k <= nr; k++) for (let i = 0; i < nl; i++) { const th = (o.th ? o.th(i / nl) : i / nl * Math.PI * 2), t = k / nr, ph = pole + (rim(th) - pole) * (o.ease ? o.ease(t) : t), d = [Math.sin(ph) * Math.sin(th), Math.cos(ph), Math.sin(ph) * Math.cos(th)]; P.push(add(c, d, rad(d, th, t, ph))); }
  const Q = (k, i) => k * nl + (i + nl) % nl;
  for (let k = 0; k < nr; k++) for (let i = 0; i < nl; i++) { if (o.gap && o.gap(k, i)) continue; I.push(Q(k, i), Q(k + 1, i), Q(k + 1, i + 1), Q(k, i), Q(k + 1, i + 1), Q(k, i + 1)); }
  for (let i = 0; i < P.length; i++) N.push([0, 0, 0]); for (let t = 0; t < I.length; t += 3) { const f = cross(sub(P[I[t + 1]], P[I[t]]), sub(P[I[t + 2]], P[I[t]])); for (let k = 0; k < 3; k++) N[I[t + k]] = add(N[I[t + k]], f); }
  if (!pole) { const s = [0, 1, 0]; for (let i = 0; i < nl; i++) N[i] = s; } const NN = N.map(unit); if (o.nrm) P.forEach((p, i) => { NN[i] = o.nrm(p, NN[i]); }); return { P, N: NN, I, nl, nr };
}
const ray = (f, c, d, far = .2) => leave(f, c, d, far).t;
/* rim of a shell turned inward so it has a visible edge */
function lip(m, c, k = .9) { const i0 = m.P.length, r = m.nr * m.nl; for (let i = 0; i < m.nl; i++) { const p = m.P[r + i]; m.P.push(p); m.N.push([0, -1, 0]); } for (let i = 0; i < m.nl; i++) { const p = m.P[r + i]; m.P.push([c[0] + (p[0] - c[0]) * k, p[1] + .004, c[2] + (p[2] - c[2]) * k]); m.N.push([0, -1, 0]); } for (let i = 0; i < m.nl; i++) { const j = (i + 1) % m.nl; m.I.push(i0 + i, i0 + m.nl + i, i0 + m.nl + j, i0 + i, i0 + m.nl + j, i0 + j); } return m; }
const xform = (m, F) => ({ P: m.P.map(p => at(F, ...p)), N: m.N.map(n => dirOf(F, ...n)), I: m.I });
/* bare head: o { skin hex, face: name of a face in the atlas, fem, top: hide rows above this height } */
export function head(b, J, o) {
  const f = skullOf(o), c = [0, -.012, .006], F = J.F.head, nl = o.lite ? 12 : 24, nr = o.lite ? 8 : 17, sk = lin(o.skin).map(v => v * .86);
  const warp = u => { const t = u * 2 - 1; return Math.PI * Math.sign(t) * Math.abs(t) ** 1.35; }, m = dome(c, nl, nr, () => Math.PI * .985, d => ray(f, c, d), { th: warp, nrm: p => { const e = .004; return unit([f(p[0] + e, p[1], p[2]) - f(p[0] - e, p[1], p[2]), f(p[0], p[1] + e, p[2]) - f(p[0], p[1] - e, p[2]), f(p[0], p[1], p[2] + e) - f(p[0], p[1], p[2] - e)]); } });
  const L = m.P, X = xform(m, F), face = o.face || 'plain', pi = new Map(X.P.map((p, i) => [p, i]));
  put(b, X, (p, n, i) => { const q = L[i], k = lerp(.62, 1, sstep(-.115, -.05, q[1])) * lerp(.84, 1, sstep(-.06, .04, q[2])); return sk.map(v => v * k); }, { rough: .58, keep: o.top != null ? T => T.some(p => L[pi.get(p)][1] < o.top) : null, tile: o.lite ? null : (p, n) => { const fz = dirOf(new THREE.Matrix4().copy(F).invert(), ...n)[2]; return { uv: q => { const l = L[pi.get(q)]; return fz > .12 ? uvOf('faces', face, .5 + l[0] / .16, (l[1] + .118) / .225) : uvOf('faces', face, .02, .5); } }; } });
  if (!o.noears) for (const s of [-1, 1]) carry(b, F, () => b.sph(.021, s * .0765, -.008, -.012, o.skin, { seg: o.lite ? 5 : 8, sx: .45, sy: 1.45, sz: .85, rx: -.2, ry: s * .35, rough: .6 }));
  /* neck */
  const a = add(J.neck, dirOf(J.F.chest, 0, 1, 0), -.03), t = at(F, 0, -.05, -.02), r = o.fem ? .044 : .053; const nm = tubeMesh([a, mixv(a, t, .5), t], [r * 1.14, r, r], o.lite ? 6 : 9); put(b, nm, (p, n) => { const k = .74 + .2 * Math.max(0, n[2]); return sk.map(v => v * k); }, { rough: .62 });
}
/* standing collar round the neck; `open` leaves a gap at the throat */
export function collar(b, J, hex, o = {}) { const n = 12, c = add(J.neck, dirOf(J.F.chest, 0, 1, 0), o.y ?? -.004), R = o.r || .068, pts = [], a0 = o.open || 0; for (let i = 0; i <= n; i++) { const a = a0 + (Math.PI * 2 - a0 * 2) * i / n; pts.push(add(c, sub(at(J.F.chest, Math.sin(a) * R, -.026 * Math.cos(a) + .006, Math.cos(a) * R * .96 + .004), at(J.F.chest, 0, 0, 0)))); } const C = lin(hex); put(b, tubeMesh(pts, pts.map(() => o.t || .024), 6, .55), (p, q) => C.map(v => v * (.72 + .28 * Math.max(0, q[1]))), { tile: o.tile ? () => o.tile : null }); }
/* smooth tube through points with a radius at each */
export function tubeMesh(pts, rs, n = 8, flat = 1) {
  const P = [], N = [], I = []; let u0 = null;
  pts.forEach((p, k) => { const d = unit(sub(pts[Math.min(k + 1, pts.length - 1)], pts[Math.max(k - 1, 0)])); let u = u0 ? sub(u0, [d[0] * dot(u0, d), d[1] * dot(u0, d), d[2] * dot(u0, d)]) : cross(Math.abs(d[1]) > .95 ? [0, 0, 1] : [0, 1, 0], d); u = unit(u); u0 = u; const v = cross(d, u); for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2, c = Math.cos(a), s = Math.sin(a), m = add([u[0] * c, u[1] * c, u[2] * c], v, s * flat); P.push(add(p, m, rs[k] ?? rs[0])); N.push(unit(add([u[0] * c * flat, u[1] * c * flat, u[2] * c * flat], v, s))); } });
  for (let k = 0; k < pts.length - 1; k++) for (let i = 0; i < n; i++) { const A = k * n + i, B = k * n + (i + 1) % n; I.push(A, B, B + n, A, B + n, A + n); } return { P, N, I };
}
export const cord = (b, pts, r, hex, n = 4, o = {}) => { const c = lin(hex); return put(b, tubeMesh(pts, pts.map(() => r), n, o.flat), () => c, { rough: o.rough ?? .85, mat: o.mat ? () => o.mat : null }); };
/* shell over the skull: hair, caps, hoods. edge(th) gives how far below the pole it reaches (radians), off(d, th, t) how far off the skin it stands */
export function shell(b, J, o) {
  const f = skullOf(o), c = o.c || [0, .012, -.008], F = J.F.head, m = dome(c, o.nl || 24, o.nr || 9, o.edge, (d, th, t, ph) => (o.rad ? o.rad(d, th, t, ph) : ray(f, c, d)) + o.off(d, th, t, ph)), L = m.P; if (o.lip) lip(m, c, o.lip);
  const col = lin(o.hex), X = xform(m, F); put(b, X, (p, n, i) => { const q = L[i], k = (o.vary ? .78 + .4 * noise(q[0] * 60, q[1] * 14, q[2] * 60) : 1) * lerp(.72, 1, sstep(-.08, .06, q[1])); return col.map(v => Math.min(1, v * k)); }, { rough: o.rough ?? .85, tile: o.tile ? () => o.tile : null, mat: o.mat }); return { m, L };
}
/* height above the ear line of a rim, as an angle below the pole for shell() */
export const rimAt = (c, y, R = .115) => HP - Math.atan2(y - c[1], R);

/* soft rectangular shape: pouches, packs, rolls */
export function pillow(b, w, h, d, x, y, z, col, o = {}) {
  const e = o.e || 4.5, n = o.n || 8, P = [], N = [], I = [], st = o.n ? [[-.5, .8], [-.42, .97], [0, 1.02], [.42, .97], [.5, .8]] : [[-.5, .84], [-.4, 1], [.4, 1], [.5, .84]], ns = st.length - 1;
  st.forEach(([v, s]) => { for (let i = 0; i < n; i++) { const a = (i + .5) / n * Math.PI * 2, c = Math.cos(a), q = Math.sin(a), px = Math.sign(c) * Math.abs(c) ** (2 / e) * w / 2 * s, pz = Math.sign(q) * Math.abs(q) ** (2 / e) * d / 2 * s; P.push([px, v * h, pz]); N.push(unit([Math.sign(c) * Math.abs(c) ** 1.4 / w, v * Math.abs(v) * 5 / h, Math.sign(q) * Math.abs(q) ** 1.4 / d])); } });
  for (let k = 0; k < ns; k++) for (let i = 0; i < n; i++) { const A = k * n + i, B = k * n + (i + 1) % n; I.push(A, A + n, B + n, A, B + n, B); }
  for (const [k, u] of [[0, -1], [ns, 1]]) { const c = P.length; P.push([0, u * h * .505, 0]); N.push([0, u, 0]); for (let i = 0; i < n; i++) { const A = k * n + i, B = k * n + (i + 1) % n; u > 0 ? I.push(c, B, A) : I.push(c, A, B); } }
  const t = Array.isArray(col) ? col : [col, 0, 0, 0, 0, .88], c = lin(t[0]), M = frame([x, y, z], o.ry || 0, o.rx || 0, o.rz || 0);
  const g = put(b, xform({ P, N, I }, M), (p, n) => { const k = lerp(.74, 1, n[1] * .5 + .5); return c.map(v => v * k); }, { rough: t[5], mat: () => [t[1], t[2], t[3], t[4]] }); return g;
}
