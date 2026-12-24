/* Ship kit in real metres. A ship is drawn at full size with z = 0 at the stern, z = length at the stem head and y = 0 the
   waterline; launch() moves it amidships and shrinks it to the length the game gives that unit. */
import * as THREE from 'three';
import { toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js';
import { HP, PI } from '../util.js';
import { cloth, nation, pennant } from './flags.js';

export const c = (hex, metal = .08, rough = .6) => [hex, 0, 0, metal, 0, rough];
export const METAL = 'm', TEAM = 't', BLACK = 'k', GLASS = 'g';
export const LINE = c(0xdcdcd4, 0, .65), YEL = c(0xd2a42c, 0, .6), RED = c(0xa8301f, 0, .6), ORANGE = c(0xd4591f, 0, .65), SOOT = c(0x1b1d1f, .05, .85), EDGE = c(0xdfe2e0, 0, .55), DOME = c(0xdfe1de, .02, .5), DARK = c(0x363b40, .15, .65), CANIS = c(0xd8d8d0, .03, .6), TUBE = c(0x3a3d3f, 0, .85);
const lerp = (a, b, t) => a + (b - a) * t, clamp = (v, a, b) => Math.max(a, Math.min(b, v));

/* smooth curve through [[x, y]...] that never overshoots its points; a plain number is a constant */
export function curve(P) {
  if (typeof P === 'function') return P; if (typeof P === 'number') return () => P;
  const n = P.length, d = [], m = []; for (let i = 0; i < n - 1; i++) d.push((P[i + 1][1] - P[i][1]) / (P[i + 1][0] - P[i][0]));
  for (let i = 0; i < n; i++) m.push(i === 0 ? d[0] : i === n - 1 ? d[n - 2] : d[i - 1] * d[i] <= 0 ? 0 : 2 * d[i - 1] * d[i] / (d[i - 1] + d[i]));
  return x => {
    if (x <= P[0][0]) return P[0][1]; if (x >= P[n - 1][0]) return P[n - 1][1]; let i = 0; while (P[i + 1][0] < x) i++;
    const h = P[i + 1][0] - P[i][0], t = (x - P[i][0]) / h, a = t * t, e = a * t;
    return (2 * e - 3 * a + 1) * P[i][1] + (e - 2 * a + t) * h * m[i] + (3 * a - 2 * e) * P[i + 1][1] + (e - a) * h * m[i + 1];
  };
}
/* straight runs between points: decks that step and slope */
export const line = P => x => { if (x <= P[0][0]) return P[0][1]; for (let i = 1; i < P.length; i++) if (x <= P[i][0]) return lerp(P[i - 1][1], P[i][1], (x - P[i - 1][0]) / Math.max(1e-6, P[i][0] - P[i - 1][0])); return P[P.length - 1][1]; };

/* skin over a grid of points; `flip` turns it inside out */
export function skin(b, G, col, o = {}) {
  const pos = [], tri = (p, q, r) => { const u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]], v = [r[0] - p[0], r[1] - p[1], r[2] - p[2]]; if (Math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]) > 1e-5) pos.push(...p, ...q, ...r); };
  for (let i = 0; i < G.length - 1; i++) for (let j = 0; j < G[i].length - 1; j++) { const p = G[i][j], q = G[i + 1][j], r = G[i + 1][j + 1], s = G[i][j + 1]; if (o.flip) { tri(p, q, r); tri(p, r, s); } else { tri(p, r, q); tri(p, s, r); } }
  if (!pos.length) return; const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
  b._add(toCreasedNormals(g, o.crease ?? .5), col, 0, 0, 0, 1, 1, 1);
}

/* skin with blotches of other colours on top. layers: [colour, threshold, seed]; the pattern lives in space, so it runs on from panel to panel */
const cloud = ([x, y, z], s) => Math.sin(.52 * z + 1.5 * Math.sin(.6 * y + s) + s * 1.7) * Math.cos(.62 * y + .9 * Math.sin(.37 * z + s * 2.3) + .3 * x) + .55 * Math.sin(.8 * x + .31 * z + s);
export function camo(b, G, base, layers, o = {}) {
  skin(b, G, base, o); const mix = (p, q, t) => p.map((v, i) => lerp(v, q[i], t)), dist = (p, q) => Math.hypot(...p.map((v, i) => v - q[i])), st = o.step || .8;
  layers.forEach(([col, cut, seed], n) => {
    const pos = [], tri = T => { const v = T.map(p => cloud(p.at, seed) - cut), R = []; for (let i = 0; i < 3; i++) { const j = (i + 1) % 3; if (v[i] > 0) R.push(T[i].p); if (v[i] > 0 !== v[j] > 0) R.push(mix(T[i].p, T[j].p, v[i] / (v[i] - v[j]))); } for (let i = 1; i < R.length - 1; i++) pos.push(...R[0], ...R[i], ...R[i + 1]); };
    for (let i = 0; i < G.length - 1; i++) for (let j = 0; j < G[i].length - 1; j++) {
      const p = G[i][j], q = G[i + 1][j], r = G[i + 1][j + 1], s = G[i][j + 1], u = r.map((v, k) => v - p[k]), w = q.map((v, k) => v - s[k]), N = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]], l = Math.hypot(...N); if (l < 1e-6) continue;
      const k = (o.flip ? -.03 : .03) * (n + 1) / l, a = Math.max(1, Math.ceil(Math.max(dist(p, q), dist(s, r)) / st)), e = Math.max(1, Math.ceil(Math.max(dist(p, s), dist(q, r)) / st));
      const P = (f, g) => { const at = mix(mix(p, q, f / a), mix(s, r, f / a), g / e); return { at, p: at.map((v, m) => v + N[m] * k) }; };
      for (let f = 0; f < a; f++) for (let g = 0; g < e; g++) { const A = P(f, g), B = P(f + 1, g), C = P(f + 1, g + 1), D = P(f, g + 1); if (o.flip) { tri([A, B, C]); tri([A, C, D]); } else { tri([A, C, B]); tri([A, D, C]); } }
    }
    if (!pos.length) return; const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); b._add(toCreasedNormals(g, .5), col, 0, 0, 0, 1, 1, 1);
  });
}

/* ------------------------------------------------------------- hull */
/* o: L; deck and wl half-breadths, sheer height and flare exponent as curves over 0 (stern) .. 1 (stem); rake: how far the stem at the
   waterline sits behind the stem head (o.stem bends it), tr the same for the transom; d draught; boot: [height, colour], foul colour;
   bul: bulwark height over 0..1. Returns the deck: y(z), b(z) half-breadth, side(z, y) */
export function hull(b, o, v) {
  const { L } = o, W = curve(o.wl), D = curve(o.deck), Y = curve(o.sheer), E = curve(o.flare ?? [[0, 1], [.6, 1], [.8, 1.6], [1, 2.2]]), Q = o.bul ? line(o.bul) : () => 0, d = o.d ?? 3, yb = Y(1), ys = Y(0), sp = o.stem ?? 1;
  const zb = y => L - (o.rake || 0) * (y >= yb ? 0 : y >= 0 ? (1 - y / yb) ** sp : 1 - .15 * y / d), zs = y => (o.tr || 0) * clamp(1 - y / ys, 0, 1.3);
  const X = (u, y) => { const w = W(u), k = Y(u); return y >= 0 ? w + (D(u) - w) * clamp(y / k, 0, 1) ** E(u) : w * Math.sqrt(Math.max(0, 1 - (-y / d) ** 2.4 * .9)); };
  const U = []; for (let i = 0; i <= 22; i++) U.push(i / 22 * .72); for (let i = 1; i <= 16; i++) U.push(.72 + .28 * (1 - (1 - i / 16) ** 1.35));
  const at = (u, y) => { const a = zs(y), e = zb(y); return [X(u, y), y, a + u * (e - a)]; }, bt = o.boot?.[0] ?? .7, bc = o.boot?.[1] || v.boot || SOOT, T = [0, .12, .28, .46, .64, .82, .93, 1];
  const up = (y0, f) => U.map(u => T.map(t => at(u, lerp(y0, f(u), t))));
  for (const s of [1, -1]) {
    const m = G => G.map(r => r.map(p => [p[0] * s, p[1], p[2]])), fl = { flip: s < 0 };
    const ed = o.line ?? .5; skin(b, m(up(bt + ed, Y)), v.hull, { ...fl, crease: .35 }); if (ed) skin(b, m(U.map(u => [bt, bt + ed].map(y => at(u, y)))), v.line || EDGE, fl);
    skin(b, m(U.map(u => [-.35, 0, bt].map(y => at(u, y)))), bc, fl);
    skin(b, m(U.map(u => [-d, -d * .9, -d * .6, -.35].map(y => { const p = at(u, y); return y === -d ? [0, p[1], p[2]] : p; }))), o.foul || v.foul || c(0x6b2320, .02, .8), fl);
    if (o.bul) { const n = 26, G = []; for (let i = 0; i <= n; i++) { const u = lerp(o.bul[0][0], o.bul[o.bul.length - 1][0], i / n), p = at(u, Y(u)), x = Math.max(0, p[0] - .22); G.push([[p[0], p[1], p[2]], [x, p[1], p[2] - (u > .97 ? .3 : 0)], [x, p[1] - Q(u), p[2] - (u > .97 ? .3 : 0)]]); } skin(b, m(G), v.hull, fl); }
  }
  /* transom, then the deck */
  const el = o.line ?? .5, S = [-d, -d * .6, 0, bt, bt + el, ...[.35, .6, .8, 1].map(t => lerp(bt, ys, t))], F = S.map(y => [-1, 0, 1].map(k => [k * (y === -d ? 0 : X(0, y)), y, zs(y)]));
  const aft = { flip: true }; skin(b, F.slice(0, 3), o.foul || v.foul || c(0x6b2320, .02, .8), aft); skin(b, F.slice(2, 4), bc, aft); skin(b, F.slice(3, 5), el ? v.line || EDGE : v.hull, aft); skin(b, F.slice(4), v.hull, aft);
  const N = 40; skin(b, Array.from({ length: N + 1 }, (_, i) => { const u = i / N, y0 = Y(u) - Q(u), p = at(u, y0), x = Math.max(0, p[0] - (Q(u) ? .12 : .02)), y = y0 + .01; return [-1, 0, 1].map(k => [k * x, y + (k ? 0 : (o.camber ?? .12) * Math.min(1, x / 5)), p[2]]); }), o.deckCol || v.deck, { flip: true, crease: .9 });
  const uz = (z, y) => clamp((z - zs(y)) / (zb(y) - zs(y)), 0, 1);
  return { L, z0: 0, z1: L, y: z => Y(clamp(z / L, 0, 1)) - Q(clamp(z / L, 0, 1)), top: z => Y(clamp(z / L, 0, 1)), b: z => D(clamp(z / L, 0, 1)), side: (z, y) => X(uz(z, y), y) };
}

/* ------------------------------------------------------------- superstructure */
/* walls that carry the hull side on upward and inward from the deck edge, z0 to z1, up to the height `top` (over z);
   lean: metres in per metre up; lb, lf: the same for the after and forward ends; drop: deck sunk behind the side */
export function upper(b, H, o, v) {
  const { z0, z1 } = o, top = typeof o.top === 'number' ? () => o.top : line(o.top), lean = typeof o.lean === 'function' ? o.lean : line([[0, o.lean ?? .12], [1, o.lean ?? .12]]), dr = o.drop ? line(o.drop) : () => 0, lb = o.lb ?? .1, lf = o.lf ?? .1;
  const y0 = z => H.top ? H.top(z) - .02 : H.y(z) - .02, B = z => H.b(z), zz = (z, y) => { const a = z0 + lb * Math.max(0, y - y0(z0)), e = z1 - lf * Math.max(0, y - y0(z1)); return a + (z - z0) / (z1 - z0) * (e - a); };
  const ks = new Set([z0, z1]); const n = Math.max(2, Math.round((z1 - z0) / 4)); for (let i = 1; i < n; i++) ks.add(lerp(z0, z1, i / n)); if (typeof o.top !== 'number') for (const [z] of o.top) if (z > z0 && z < z1) ks.add(z); if (o.drop) for (const [z] of o.drop) if (z > z0 && z < z1) ks.add(z);
  const Z = [...ks].sort((p, q) => p - q), hy = z => top(z), pt = (z, y) => [B(z) - lean(z) * (y - y0(z)), y, zz(z, y)], col = o.col || v.up;
  for (const s of [1, -1]) {
    const m = G => G.map(r => r.map(p => [p[0] * s, p[1], p[2]]));
    skin(b, m(Z.map(z => [y0(z), lerp(y0(z), hy(z), .5), hy(z)].map(y => pt(z, y)))), col, { flip: s < 0 });
    if (o.drop) skin(b, m(Z.map(z => { const p = pt(z, hy(z)); return [p, [p[0] - .25, p[1], p[2]], [p[0] - .25, p[1] - dr(z), p[2]]]; })), col, { flip: s < 0 });
  }
  const end = (z, f) => { const ys = [y0(z), hy(z) - dr(z)]; skin(b, ys.map(y => [-1, 1].map(k => { const p = pt(z, y); return [k * p[0], p[1], p[2]]; })), col, { flip: f }); }; end(z0, true); end(z1, false);
  if (o.roof !== 0) skin(b, Z.map(z => { const p = pt(z, hy(z)); return [-1, 1].map(k => [k * (p[0] - (o.drop ? .24 : .12)), p[1] - dr(z) + .015, p[2]]); }), o.roof || v.roof || v.deck, { flip: true, crease: .9 });
  if (!o.drop) skin(b, Z.map(z => { const p = pt(z, hy(z)); return [-1, 1].map(k => [k * p[0], p[1], p[2]]); }), col, { flip: true, crease: .9 });
  const inv = (z, y) => { const a = z0 + lb * Math.max(0, y - y0(z0)), e = z1 - lf * Math.max(0, y - y0(z1)); return clamp(z0 + (z - a) / (e - a) * (z1 - z0), z0, z1); };
  /* flat panel on the after (0) or forward (1) end wall */
  const panel = (f, xa, xb, ya, yb, cl, off = .06) => { const zq = y => f ? z1 - lf * (y - y0(z1)) + off : z0 + lb * (y - y0(z0)) - off; skin(b, [ya, yb].map(y => [xa, xb].map(x => [x, y, zq(y)])), cl, { flip: !f }); };
  return { L: H.L, z0, z1, panel, y: z => hy(z) - dr(z), top: hy, b: z => { const q = inv(z, hy(z)); return pt(q, hy(q))[0]; }, side: (z, y) => { const q = inv(z, y); return B(q) - lean(q) * (y - y0(q)); }, lean, H };
}
/* solid on a plan outline: bot and top are lists of [x, z] for the right-hand side running from aft to forward */
export function mass(b, o, col) {
  const { y0, y1 } = o, full = P => P.concat(P.slice().reverse().map(([x, z]) => [-x, z])).map(([x, z]) => [x + (o.x || 0), z]), A = full(o.bot), B = full(o.top), h = y1 - y0, n = A.length, F = [];
  b.loft([{ at: y0, pts: A }, { at: y1, pts: B }], 0, 0, 0, col, { axis: 'y', crease: .35 });
  for (let i = 0; i < n; i++) {
    const p = A[i], q = A[(i + 1) % n], r = B[i], s = B[(i + 1) % n], l0 = Math.hypot(q[0] - p[0], q[1] - p[1]), l1 = Math.hypot(s[0] - r[0], s[1] - r[1]); if (l0 + l1 < .2) continue;
    let nx, nz; const [e, f, l] = l0 > l1 ? [p, q, l0] : [r, s, l1]; nx = (f[1] - e[1]) / l; nz = -(f[0] - e[0]) / l; const m0 = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2], m1 = [(r[0] + s[0]) / 2, (r[1] + s[1]) / 2], cx = o.x || 0, mz = (Math.min(...A.map(w => w[1])) + Math.max(...A.map(w => w[1]))) / 2;
    if ((m0[0] + m1[0]) / 2 * nx - cx * nx + ((m0[1] + m1[1]) / 2 - mz) * nz < 0) { nx = -nx; nz = -nz; }
    F.push({ n: [nx, nz], m0, m1, l0, l1, ry: Math.atan2(nx, nz), rx: -Math.atan2((m0[0] - m1[0]) * nx + (m0[1] - m1[1]) * nz, h) });
  }
  const cz = (Math.min(...A.map(w => w[1])) + Math.max(...A.map(w => w[1]))) / 2, T = { y0, y1, F, col, top: B }, pick = (nx, nz) => F.reduce((r, f) => (f.n[0] * nx + f.n[1] * nz > r.n[0] * nx + r.n[1] * nz + 1e-6 ? f : r));
  /* spot on the wall facing (nx, nz); u runs along it, forward on the flanks and to +x on the ends */
  T.at = (nx, nz, y, u = 0, f = pick(nx, nz)) => { const q = (y - y0) / h, tx = f.n[1], tz = -f.n[0], s = Math.abs(f.n[0]) > .75 ? Math.sign(tz) : Math.sign(tx) || 1; return { x: lerp(f.m0[0], f.m1[0], q) + tx * u * s, y, z: lerp(f.m0[1], f.m1[1], q) + tz * u * s, ry: f.ry, rx: f.rx, n: f.n, len: lerp(f.l0, f.l1, q) }; };
  T.put = (nx, nz, y, u, w, hh, t, cl, e = {}) => { const p = T.at(nx, nz, y, u, e.f); b.box(w, hh, t, p.x + p.n[0] * t * .3, y + (p.rx < 0 ? -p.rx * t * .3 : 0), p.z + p.n[1] * t * .3, cl, { ry: p.ry, rx: p.rx, bevel: 0 }); return T; };
  /* bridge windows round every wall that looks forward or sideways: glass band, mullions and a brow */
  T.glaze = (y, gh, e = {}) => {
    for (const f of F) {
      if (f.n[1] < (e.back ?? -.2) || Math.min(f.l0, f.l1) < .4) continue; const side = Math.abs(f.n[1]) < .25, p0 = T.at(0, 0, y, 0, f), len = p0.len * (side ? e.side ?? .6 : .97), off = side ? (p0.len - len) / 2 * (f.n[0] > 0 ? 1 : 1) : 0, p = T.at(0, 0, y, off, f), r = { ry: p.ry, rx: p.rx, bevel: 0 }, tx = p.n[1], tz = -p.n[0];
      b.box(len, gh, .08, p.x + p.n[0] * .02, y, p.z + p.n[1] * .02, GLASS, r); const n = Math.max(1, Math.round(len / (e.pane || 1.15)));
      for (let i = 0; i <= n; i++) { const u = -len / 2 + len * i / n; b.box(.16, gh, .07, p.x + tx * u + p.n[0] * .06, y, p.z + tz * u + p.n[1] * .06, col, r); }
      if (e.brow !== 0) { const k = gh / 2 + .08, q = Math.tan(p.rx) * k; b.box(len + .3, .14, .5, p.x + p.n[0] * (.12 + q), y + k, p.z + p.n[1] * (.12 + q), col, { ry: p.ry, bevel: 0 }); }
    }
    return T;
  };
  T.roof = (cl, i = .2) => { const xs = B.map(p => p[0]), zs = B.map(p => p[1]), cx = (Math.min(...xs) + Math.max(...xs)) / 2, cz = (Math.min(...zs) + Math.max(...zs)) / 2, a = Math.max(.1, 1 - i / (Math.max(...xs) - cx)), e = Math.max(.1, 1 - i / (Math.max(...zs) - cz)); skin(b, [0, 1].map(k => B.slice(0, n / 2).map((p, j) => { const q = k ? B[n - 1 - j] : p; return [cx + (q[0] - cx) * a, y1 + .03, cz + (q[1] - cz) * e]; })), cl, { crease: .9, flip: true }); return T; };
  T.door = (nx, nz, u, cl) => { T.put(nx, nz, y0 + 1.25, u, 1, 2.1, .1, cl); T.put(nx, nz, y0 + 1.25, u, .78, 1.86, .16, col); return T; };
  T.vent = (nx, nz, y, u, w, hh, cl = SOOT, n = 4) => { T.put(nx, nz, y, u, w, hh, .1, cl); for (let i = 1; i < n; i++) T.put(nx, nz, y - hh / 2 + hh * i / n, u, w, .09, .2, col); return T; };
  T.wrap = (ya, yb, cl, d = .05) => { const at = y => { const q = (y - y0) / h; return A.map((p, i) => { const x = lerp(p[0], B[i][0], q), z = lerp(p[1], B[i][1], q), l = Math.hypot(x - (o.x || 0), z - cz) || 1; return [x + (x - (o.x || 0)) / l * d * 1.5, z + (z - cz) / l * d * 1.5]; }); }; b.loft([{ at: ya, pts: at(ya) }, { at: yb, pts: at(yb) }], 0, 0, 0, cl, { axis: 'y', crease: .5, open: true }); return T; };
  T.seam = (y, cl) => T.wrap(y, y + .14, cl);
  return T;
}
/* block with leaning walls: z0..z1, half width w (wf at the front), y0..y1; la, lf, lb the lean of flanks, front and back;
   cf, cb: corner cuts [dx, dz] front and back, which may widen toward the top with cft, cbt */
export function blk(b, o, col) {
  const { z0, z1, w, y0, y1 } = o, h = y1 - y0, la = o.la ?? .1, lf = o.lf ?? .1, lb = o.lb ?? .08, wf = o.wf ?? w, cf = o.cf || [0, 0], cb = o.cb || [0, 0], cft = o.cft || cf, cbt = o.cbt || cb;
  const P = (a, e, wb, wF, f, k) => [[wb - k[0], a], [wb, a + k[1]], [wF, e - f[1]], [wF - f[0], e]];
  return mass(b, { bot: P(z0, z1, w, wf, cf, cb), top: P(z0 + lb * h, z1 - lf * h, w - la * h, wf - la * h, cft, cbt), y0, y1, x: o.x }, col);
}

/* ------------------------------------------------------------- paint on the plating */
export function plate(b, H, s, z0, z1, y0, y1, col, o = {}) {
  const off = o.off ?? .05, sh = o.shear || 0, m = (y0 + y1) / 2, n = Math.max(1, Math.ceil((z1 - z0) / 3)), G = [];
  for (let i = 0; i <= n; i++) G.push([y0, m, y1].map(y => { const z = lerp(z0, z1, i / n) + sh * (y - m); return [s * (H.side(z, y) + off), y, z]; }));
  skin(b, G, col, { flip: s < 0 });
}
const SEG = { 0: 'abcdef', 1: 'bc', 2: 'abdeg', 3: 'abcdg', 4: 'bcfg', 5: 'acdfg', 6: 'acdefg', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg', D: 'abcdef', F: 'aefg', P: 'abefg' };
/* pennant number on both bows; sh leans it, shade draws a drop shadow */
export function number(b, H, txt, zc, yc, h, col, o = {}) {
  const S = String(txt), w = h * .55, t = h * .17, gap = h * .24, W = [...S].map(k => k === '1' ? t : w), all = W.reduce((a, q) => a + q, gap * (S.length - 1)), X = W.map((q, i) => W.slice(0, i).reduce((a, e) => a + e + gap, 0) + q / 2 - all / 2);
  const put = (s, cl, dz, dy, off) => S.split('').forEach((ch, i) => {
    const dir = s > 0 ? -1 : 1, z = zc + dir * X[i] + dz, seg = (za, zb, ya, yb) => plate(b, H, s, z + Math.min(dir * za, dir * zb), z + Math.max(dir * za, dir * zb), yc + ya + dy, yc + yb + dy, cl, { off, shear: 0 });
    const lean = (y) => (o.lean || 0) * y * dir;
    for (const g of SEG[ch] || '') { const hy = { a: h / 2 - t / 2, d: -h / 2 + t / 2, g: 0 }[g]; if (hy != null) { const k = lean(hy) * dir; seg(-w / 2 + k, w / 2 + k, hy - t / 2, hy + t / 2); } else { const r = ch !== '1' && (g === 'b' || g === 'c'), one = ch === '1', hi = g === 'b' || g === 'f', k = lean(hi ? h / 4 : -h / 4) * dir; seg((one ? -t / 2 : r ? w / 2 - t : -w / 2) + k, (one ? t / 2 : r ? w / 2 : -w / 2 + t) + k, hi ? 0 : -h / 2, hi ? h / 2 : 0); } }
  });
  for (const s of [1, -1]) { if (o.shade) put(s, o.shade, -.09 * h, -.06 * h, .04); put(s, col, 0, 0, .08); }
}

/* ------------------------------------------------------------- fittings */
export function rod(b, p, q, r, col, seg = 5) { b.tube([p, q], r, col, { n: 1, seg }); }
export const post = (b, x, y, z, h, r, col, o = {}) => b.cyl(r, h, x, y + h / 2, z, col, { seg: 6, rt: o.rt ?? .6, ...o });
export const whip = (b, x, y, z, h, col = METAL) => { b.cyl(.09, .8, x, y + .4, z, DOME, { seg: 5 }); b.cyl(.045, h, x, y + h / 2, z, col, { seg: 3 }); };
export const ball = (b, r, x, y, z, col = DOME, sy = 1) => { const n = r > 1 ? 14 : 9; b.lathe(Array.from({ length: n + 1 }, (_, i) => [r * Math.sin(PI * i / n), -r * sy * Math.cos(PI * i / n)]), x, y, z, col, { axis: 'y', seg: r > 1 ? 22 : 12, crease: 1.2 }); };
/* radome on its stalk; y is the deck it stands on */
export const dome = (b, x, y, z, r, col = DOME, st = r * .5, base = DARK) => { b.cyl(r * .62, st + r * .5, x, y + (st + r * .5) / 2, z, base, { seg: 10, rt: .9 }); ball(b, r, x, y + st + r, z, col); };
/* drum with a domed head, the usual satellite-antenna cover */
export const bin = (b, x, y, z, r, h, col = DOME) => { b.cyl(r, h - r * .6, x, y + (h - r * .6) / 2, z, col, { seg: 14 }); b.sph(r, x, y + h - r * .6, z, col, { half: 1, seg: 14, sy: .6 }); };
/* guard rail along points [x, y, z], both sides unless o.one */
export function rail(b, P, o = {}) {
  const h = o.h || 1.05, r = o.r || .035, col = o.col || c(0x9aa0a4, .3, .5), sd = o.one ? [1] : [1, -1];
  for (const s of sd) for (let i = 0; i < P.length - 1; i++) {
    const p = P[i], q = P[i + 1], l = Math.hypot(q[0] - p[0], q[2] - p[2]), n = Math.max(1, Math.round(l / (o.step || 3)));
    for (const k of o.mid === 0 ? [1] : [.5, 1]) rod(b, [s * p[0], p[1] + h * k, p[2]], [s * q[0], q[1] + h * k, q[2]], r, col, 3);
    for (let j = i ? 1 : 0; j <= n; j++) { const t = j / n; b.box(.07, h, .07, s * lerp(p[0], q[0], t), lerp(p[1], q[1], t) + h / 2, lerp(p[2], q[2], t), col, { bevel: 0 }); }
  }
}
export const edge = (H, z0, z1, n = 6, inset = .15) => Array.from({ length: n + 1 }, (_, i) => { const z = lerp(z0, z1, i / n); return [Math.max(.05, H.b(z) - inset), H.top(z), z]; });
/* vertical launch cells in their coaming: n modules' rows along the ship, m cells across; gap adds the uptake strips between pairs */
export function cells(b, w, l, x, y, z, n, m, v, o = {}) {
  b.box(w + .7, .5, l + .7, x, y + .2, z, o.frame || v.trim, { bevel: .08 }); b.box(w, .05, l, x, y + .47, z, SOOT, { bevel: 0 });
  const g = o.pairs === 0 ? 0 : .22; for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) b.box(w / m * .84, .1, l / n * (.86 - g * .2), x + w * ((j + .5) / m - .5), y + .52, z + l * ((i + .5) / n - .5) + (i % 2 ? -g : g) * .5, o.lid || v.lid, { bevel: 0 });
}
/* flat paint strip on a deck */
const strip = (b, x, y, z, w, l, col = LINE, ry = 0) => b.box(w, .03, l, x, y, z, col, { ry, bevel: 0 });
export { strip };
/* flight deck: dark non-skid with the navy's own markings, a spot in team colour, nets turned out over the side */
export function flight(b, H, z0, z1, v, o = {}) {
  const n = 8, y = z => H.y(z) + .06, w = z => H.b(z) - .3, zc = o.zc ?? (z0 + z1) / 2, r = o.r || 4, Y = y(zc) + .15;
  skin(b, Array.from({ length: n + 1 }, (_, i) => { const z = lerp(z0, z1, i / n); return [-1, 0, 1].map(k => [k * w(z), y(z) + (k ? 0 : .12), z]); }), o.pad || v.pad, { flip: true, crease: .9 });
  b.cyl(r, .06, 0, Y, zc, TEAM, { seg: 30 }); b.torus(r, .16, 0, Y + .02, zc, LINE, { rx: HP, seg: 30 });
  if (o.mark === 'us') { b.sym(s => strip(b, s * w(zc) * .5, Y, zc - .5, .22, (z1 - z0) * .8, LINE, s * .16)); strip(b, 0, Y + .05, zc, .22, z1 - z0 - 2); strip(b, 0, Y + .05, z1 - 3, w(z1) * 1.5, .22); }
  else if (o.mark === 'cn') { b.torus(r * .5, .13, 0, Y + .06, zc, LINE, { rx: HP, seg: 24 }); strip(b, 0, Y + .06, zc, .25, r * 3); strip(b, 0, Y + .06, zc, r * 2.6, .25); strip(b, 0, Y, zc + r * 1.75, w(zc) * 1.9, .3); strip(b, 0, Y, zc + r * 2.05, w(zc) * 1.9, .3, YEL); }
  else if (o.mark === 'uk') { strip(b, 0, Y + .06, zc + r * .2, .25, (z1 - z0) * .85); b.sym(s => { strip(b, s * r * .8, Y + .06, zc + r * .9, .25, r * 1.6, LINE, s * .7); }); strip(b, 0, Y, z1 - 2.2, w(z1) * 1.7, .25); }
  else { b.torus(r * .42, .14, 0, Y + .06, zc, LINE, { rx: HP, seg: 20 }); for (const e of [z0 + .8, z1 - .8]) strip(b, 0, Y - .06, e, w(e) * 1.8, .22); b.sym(s => strip(b, s * (w(zc) - .5), Y - .06, zc, .22, z1 - z0 - 1.6)); }
  if (o.net !== 0) b.sym(s => { const G = []; for (let i = 0; i <= n; i++) { const z = lerp(z0 + .3, z1 - .5, i / n), x = H.b(z); G.push([[s * x, H.top(z) - .1, z], [s * (x + 1.25), H.top(z) + .2, z]]); } skin(b, G, v.net || DARK, { flip: s < 0, crease: .9 }); skin(b, G, v.net || DARK, { flip: s > 0, crease: .9 }); const e = G.map(q => q[1]); for (let i = 0; i < n; i++) rod(b, e[i], e[i + 1], .05, v.trim, 3); });
}
/* rigid inflatable, 7 m unless k says otherwise */
export function rib(b, x, y, z, k = 1, tube = TUBE, ry = 0) {
  const c0 = Math.cos(ry), s0 = Math.sin(ry), R = (px, py, pz) => [x + px * c0 + pz * s0, y + py, z - px * s0 + pz * c0], L = 3.4 * k, W = .95 * k;
  b.tube([R(-W, .55, -L), R(-W, .55, L * .4), R(-W * .55, .68, L * .85), R(0, .78, L), R(W * .55, .68, L * .85), R(W, .55, L * .4), R(W, .55, -L)], .27 * k, tube, { n: 14, seg: 6 });
  b.box(W * 1.9, .35 * k, L * 1.7, ...R(0, .38, -.3 * k), c(0x54595c, 0, .8), { ry, bevel: .1 }); b.box(.8 * k, .8 * k, .7 * k, ...R(0, .95, -.3 * k), c(0xb9bcb9, 0, .7), { ry, bevel: .08 }); b.box(.7 * k, .9 * k, .5 * k, ...R(0, .85, -L), SOOT, { ry, bevel: .08 });
}
/* row of life-raft canisters lying fore and aft, n of them from z along x */
export function rafts(b, x, y, z, n, o = {}) { b.sym(s => { for (let i = 0; i < n; i++) { const p = z + i * (o.step || 1.6); b.box(.75, .25, .5, s * x, y + .15, p, DARK, { bevel: 0 }); b.cyl(.36, 1.3, s * x, y + .6, p, CANIS, { rx: HP, seg: 10 }); } }); }
export const buoy = (b, x, y, z, ry = HP) => b.torus(.36, .1, x, y, z, ORANGE, { ry, seg: 10 });
/* bollards, capstans, chains and breakwater of a fo'c'sle */
export function anchors(b, H, z, y, v, o = {}) {
  const w = o.k || .8; b.sym(s => { const x = H.side(z, y), T = (dx, dy, dz) => [s * (x + dx), y + dy, z + dz]; plate(b, H, s, z - .75 * w, z + .75 * w, y - .35 * w, y + .95 * w, v.trim, { off: .05 }); b.cyl(.34 * w, .12, ...T(.08, .5 * w, 0), SOOT, { rz: HP, seg: 10 }); b.box(.26, 1.7 * w, .3 * w, ...T(.2, -.25 * w, 0), METAL, { bevel: 0 }); for (const k of [-1, 1]) b.box(.3, 1 * w, .26 * w, ...T(.22, -.75 * w, k * .42 * w), METAL, { rx: -k * .75, bevel: 0 }); });
}
export function capstans(b, H, z, v, x = 1.3) { const y = H.y(z); b.sym(s => { b.cyl(.45, 1, s * x, y + .5, z, v.trim, { seg: 10 }); b.cyl(.6, .15, s * x, y + 1, z, v.trim, { seg: 10 }); const f = z + 7; rod(b, [s * x * .9, y + .12, z + .5], [s * x * .55, H.y(f) + .14, f], .11, SOOT, 4); b.box(.5, .4, 1, s * (H.b(z) - 1), y + .2, z + 1.4, METAL, { bevel: 0 }); b.box(.5, .4, 1, s * (H.b(z + 6) - .9), H.y(z + 6) + .2, z + 6, METAL, { bevel: 0 }); }); }
/* ensign on the stern staff and a jack staff on the stem; size in metres, a little larger than life so it can be read */
export function colours(b, H, o = {}) {
  const f = nation(b.fac, 1), z = o.z ?? .8, y = H.y(z), h = o.h || 6; post(b, 0, y, z, h, .09, c(0xb9bcb9, .2, .5)); flag(b, f, 0, y + h - .1, z, o.w || 4.4);
  if (o.jack !== 0) post(b, 0, H.top(H.L - 1.2), H.L - 1.2, o.jh || 3.6, .07, METAL);
}
/* cloth ripples by its size in the game, so flags wait until the ship has shrunk */
export const flag = (b, n, x, y, z, w) => (b.late ||= []).push((k, L) => n ? cloth(b, n, x * k, y * k, (z - L / 2) * k, w * k, PI) : pennant(b, x * k, y * k, (z - L / 2) * k, w * k, PI, w * k * .42));
export const streamer = (b, x, y, z, w = 5) => flag(b, null, x, y, z, w);

/* ------------------------------------------------------------- weapons */
/* a gun on the 'turret' and 'barrel' parts. shield(b): draws the house around [0, 0, 0] of the mount in ship coordinates */
export function mount(b, x, y, z, o, shield) {
  const t = o.part || 'turret', k = t === 'turret' ? 'barrel' : t.replace('turret', 'barrel'); b.part(t, [x, y, z]); shield();
  b.part(k, [x, y + o.h, z + o.f], t); const r = o.r, L = o.len, X = o.twin || 0;
  for (const s of X ? [-1, 1] : [0]) b.lathe(o.prof ? o.prof(r, L) : [[r * 2.1, 0], [r * 1.9, L * .1], [r * 1.35, L * .13], [r * 1.05, L * .75], [r, L * .97], [r * 1.25, L * .975], [r * 1.25, L]], x + s * X, y + o.h, z + o.f, o.bcol || METAL, { seg: 9 });
  if (o.extra) o.extra(); if (o.muzzle ?? true) { b.meta.muzzle = [x, y + o.h, z + o.f + L]; b.meta.recoil = .05; } b.part('body');
}
/* Phalanx: 4.7 m tall, white dome over the drum */
export function phalanx(b, x, y, z, dir, v) {
  b.cyl(1.25, .5, x, y + .25, z, v.trim, { seg: 14 }); b.sym(s => b.box(.35, 1.9, 1.3, x + s * .95, y + 1.4, z, v.up, { bevel: .1 })); b.cyl(.8, 1.9, x, y + 2.9, z, DOME, { seg: 16 }); b.sph(.8, x, y + 3.85, z, DOME, { half: 1, seg: 16 });
  b.box(1.4, 1, 1.5, x, y + 1.5, z + dir * .4, DARK, { bevel: .12 }); b.cyl(.2, 2.2, x, y + 1.6, z + dir * 2, METAL, { rx: HP, seg: 8 });
}
/* 30 mm mounts: a rounded house with one fat rotary gun */
export function rotary(b, x, y, z, dir, v, k = 1, o = {}) {
  b.cyl(1.3 * k, .4, x, y + .2, z, v.trim, { seg: 14 }); b.box(2.1 * k, 1.7 * k, 2.2 * k, x, y + .4 + .85 * k, z - dir * .2, v.up, { bevel: .35 * k }); b.cyl(.17 * k, 2.3 * k, x, y + 1.2 * k, z + dir * 1.9 * k, METAL, { rx: HP, seg: 9 });
  if (o.dish) { b.cyl(.55 * k, .35, x - .5 * k, y + 2.5 * k, z + dir * .4 * k, DOME, { rx: HP, seg: 12 }); ball(b, .5 * k, x + .5 * k, y + 2.5 * k, z, DOME); }
}
/* boxed missile launcher on a trunnion, k tubes wide and r high */
export function launcher(b, x, y, z, dir, k, r, v, o = {}) {
  const s = o.s || .42, w = k * s + .5, h = r * s + .4, rx = -dir * (o.el ?? .12); b.cyl(.7, .9, x, y + .45, z, v.trim, { seg: 10 }); b.sym(q => b.box(.25, h * .8, .9, x + q * (w / 2 + .15), y + 1.1, z, v.trim, { bevel: 0 })); b.box(w, h, o.l || 3, x, y + 1 + h * .45, z, v.up, { rx, bevel: .08 });
  for (let i = 0; i < r; i++) for (let j = 0; j < k; j++) b.cyl(s * .4, .08, x + (j - (k - 1) / 2) * s, y + 1 + h * .45 + (i - (r - 1) / 2) * s + Math.sin(o.el ?? .12) * (o.l || 3) / 2, z + dir * ((o.l || 3) / 2 + .02), DARK, { rx: HP + rx, seg: 7 });
}
/* decoy tubes in a fan */
export function decoys(b, x, y, z, v, n = 6) { b.sym(s => { b.box(1.4, .5, 1.6, s * x, y + .25, z, v.trim, { bevel: 0 }); for (let i = 0; i < n; i++) b.cyl(.13, 1.2, s * (x + (i % 2 - .5) * .6), y + 1, z + (Math.floor(i / 2) - n / 4 + .5) * .5, DARK, { rz: -s * .6, seg: 6 }); }); }
/* eight-sided radar face on a wall */
export function face(b, T, nx, nz, y, w, h, frame, panel, u = 0, k = .3) {
  const p = T.at(nx, nz, y, u), o = { ry: p.ry, rx: p.rx, crease: .5 }, oct = (a, e, q) => [[a, e - q], [a - q, e], [-a + q, e], [-a, e - q], [-a, -e + q], [-a + q, -e], [a - q, -e], [a, -e + q]];
  b.loft([{ at: -.1, pts: oct(w / 2, h / 2, w * k * .5) }, { at: .12, pts: oct(w / 2 - .06, h / 2 - .06, w * k * .5) }], p.x, y, p.z, frame, o); b.loft([{ at: .1, pts: oct(w * .44, h * .44, w * k * .44) }, { at: .17, pts: oct(w * .435, h * .435, w * k * .44) }], p.x, y, p.z, panel, o);
}
/* turning radar on the 'radar' part */
export function spin(b, x, y, z, draw) { b.part('radar', [x, y, z]); draw(); b.part('body'); }
/* yardarm: spar, end lamps and a few whips */
export function yard(b, x, y, z, w, col, o = {}) { b.box(w, .16, .2, x, y, z, col, { bevel: 0 }); b.sym(s => { if (o.brace !== 0) rod(b, [x + s * w * .32, y, z], [x + s * .2, y - w * .16, z], .06, col, 3); post(b, x + s * w * .48, y, z, 1.4, .06, METAL); b.box(.25, .35, .25, x + s * w * .36, y + .2, z, DOME, { bevel: 0 }); }); }

/* ------------------------------------------------------------- launching */
/* shift amidships and shrink to `len` game units */
export function launch(b, L, len) {
  const k = len / L; for (const [n, l] of b.parts) for (const g of l) { if (n === 'body') g.translate(0, 0, -L / 2); g.scale(k, k, k); }
  for (const [n, i] of Object.entries(b.info)) if (n !== 'body') i.pivot = [i.pivot[0] * k, i.pivot[1] * k, (i.pivot[2] - L / 2) * k];
  b.part('body'); for (const f of b.late || []) f(k, L);
  const m = b.meta.muzzle; if (m) b.meta.muzzle = [m[0] * k, m[1] * k, (m[2] - L / 2) * k];
}
export { lerp, clamp };
