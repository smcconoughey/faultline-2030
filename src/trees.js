/* Trees: crowns built from clumps of leaf cards, with the light each card gets from the open sky painted in. */
import * as THREE from 'three';
import { TAU, mkRng } from './util.js';
import { lump, limb, trunk, nz, crs, TILE, leaf, last } from './models_world.js';

const lin = hex => { const c = new THREE.Color(hex); return [c.r, c.g, c.b]; };
/* a leaf colour at light l (0 deep inside, 1 on top): dull and bluish in the shade, warmer in the sun */
const tone = (c, l, k = 1) => { const v = (.2 + .95 * Math.pow(l, 1.25)) * k, w = l - .55; return [c[0] * v * (1 + .22 * w), c[1] * v * (1 + .06 * w), c[2] * v * (1 - .3 * w)]; };

/* light from the upper sky at a point among clumps [x, y, z, r, sy] */
const SKY = []; for (let i = 0; i < 26; i++) { const e = .12 + .86 * (i + .5) / 26, a = i * 2.39996, q = Math.sqrt(1 - e * e); SKY.push([Math.cos(a) * q, e, Math.sin(a) * q]); }
function sky(p, K, thick = .82) {
  let s = 0, w = 0;
  for (const d of SKY) {
    let t = 1;
    for (const [x, y, z, R, sy = .8] of K) {
      const r = R * thick, dy = d[1] / sy, o = [p[0] - x, (p[1] - y) / sy, p[2] - z], A = d[0] * d[0] + dy * dy + d[2] * d[2], B = o[0] * d[0] + o[1] * dy + o[2] * d[2], C = o[0] * o[0] + o[1] * o[1] + o[2] * o[2] - r * r, D = B * B - A * C;
      if (D > 0) { const f = (-B + Math.sqrt(D)) / A, n = Math.max(0, (-B - Math.sqrt(D)) / A); if (f > n) t *= Math.exp(-(f - n) * 1.5 / Math.max(.6, R)); }
    }
    s += t * d[1]; w += d[1];
  }
  return s / w;
}

/* many leaf cards as one piece, each corner with its own colour */
class Leaves {
  constructor() { this.pos = []; this.uv = []; this.nrm = []; this.rgb = []; this.sw = []; }
  /* corners in the order (u0 v0) (u1 v0) (u1 v1) (u0 v1), seen from both sides */
  quad(P, T, n, C, sw) {
    const uv = [[T[0], T[1]], [T[2], T[1]], [T[2], T[3]], [T[0], T[3]]];
    for (const i of [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]) { this.pos.push(...P[i]); this.uv.push(...uv[i]); this.nrm.push(...(n.length === 4 ? n[i] : n)); this.rgb.push(...C[i]); this.sw.push(typeof sw === 'number' ? sw : sw[i]); }
  }
  /* the same seen from one side only */
  quad1(P, T, n, C, sw) { const uv = [[T[0], T[1]], [T[2], T[1]], [T[2], T[3]], [T[0], T[3]]]; for (const i of [0, 1, 2, 0, 2, 3]) { this.pos.push(...P[i]); this.uv.push(...uv[i]); this.nrm.push(...n[i]); this.rgb.push(...C[i]); this.sw.push(sw); } }
  card(c, U, V, tile, n, C, sw) { this.quad([[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, d]) => [0, 1, 2].map(k => c[k] + U[k] * a + V[k] * d)), TILE(tile), n, C, sw); }
  /* one side only, facing U x V: for the outside of a crown */
  face(c, U, V, T, n, C, sw) {
    const P = [[-1, -1], [1, -1], [1, 1], [-1, 1]], uv = [[T[0], T[1]], [T[2], T[1]], [T[2], T[3]], [T[0], T[3]]];
    for (const i of [0, 1, 2, 0, 2, 3]) { this.pos.push(...[0, 1, 2].map(k => c[k] + U[k] * P[i][0] + V[k] * P[i][1])); this.uv.push(...uv[i]); this.nrm.push(...n); this.rgb.push(...C[i]); this.sw.push(sw); }
  }
  put(b) {
    const g = new THREE.BufferGeometry(), N = this.sw.length;
    g.setAttribute('position', new THREE.Float32BufferAttribute(this.pos, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(this.nrm, 3));
    b._add(g, leaf(0xffffff, .5), 0, 0, 0, 1, 1, 1);
    const q = last(b), m = q.attributes.aMat, c = q.attributes.color;
    for (let i = 0; i < N; i++) { m.setXYZW(i, this.uv[i * 2], this.uv[i * 2 + 1], 1, this.sw[i]); c.setXYZ(i, ...[0, 1, 2].map(k => Math.min(1, this.rgb[i * 3 + k]))); }
  }
}
const sway = y => Math.min(.95, .12 + y * .11);

/* the clumps of a crown: rings of [height, distance out, radius, how many] */
function rings(r, L, o = {}) {
  const K = []; let j = 0;
  for (const [y, d, q, n] of L) {
    for (let i = 0; i < n; i++) { const a = (i + r.range(-.3, .3)) / n * TAU + j * 1.37, e = d * r.range(.8, 1.16); K.push([Math.cos(a) * e + (o.lean || 0) * y, y + r.range(-.22, .22) * (o.jy ?? 1), Math.sin(a) * e, q * r.range(.82, 1.16), o.sy ?? .8]); }
    j++;
  }
  return K;
}

/* clumps as dark hearts shingled with leaf cards */
function canopy(b, r, K, cols, o = {}) {
  const C = cols.map(lin), n = o.n ?? 9, F = new Leaves(), thick = o.thick ?? .82, mid = K.reduce((s, k) => [s[0] + k[0] / K.length, s[1] + k[1] / K.length, s[2] + k[2] / K.length], [0, 0, 0]), mr = K.reduce((s, k) => s + k[3] / K.length, 0);
  K.forEach(([x, y, z, R, sy], ki) => {
    const base = C[ki % C.length], l0 = sky([x, y + R * sy * .4, z], K, thick);
    if (o.core !== 0) {
      lump(b, x, y, z, R * (o.core ?? .66), leaf(0xffffff, sway(y)), { sy, det: 2, seed: x * 1.7 + y + z * 2.3, amp: .2, lo: 1, hi: 1 });
      const c = last(b).attributes.color, nn = last(b).attributes.normal;
      for (let i = 0; i < c.count; i++) { const t = tone(base, Math.max(.05, l0 * (.45 + .4 * nn.getY(i))), .62); c.setXYZ(i, ...t); }
    }
    /* two shells: a few wide sprays deep in the shade, many small ones over them */
    const w = Math.pow(R / mr, 1.3), T = TILE(o.tile ?? 0), a0 = r() * TAU, hid = (c, q) => K.some((k, kj) => kj !== ki && Math.hypot(c[0] - k[0], (c[1] - k[1]) / (k[4] ?? .8), c[2] - k[2]) < k[3] * q);
    for (const [m, at, size, wob, dim] of [[Math.max(3, Math.round(n * .55 * w)), .52, .66, .3, .72], [Math.max(6, Math.round(n * 1.7 * w)), .8, .47, .55, 1]]) for (let i = 0; i < m; i++) {
      const e = 1 - (i + .5) / m * (1 - (o.low ?? -.45)), a = a0 + at * 9 + i * 2.39996, q = Math.sqrt(1 - e * e), d = [Math.cos(a) * q, e, Math.sin(a) * q], D = at * R * r.range(.9, 1.1), c = [x + d[0] * D, y + d[1] * D * sy, z + d[2] * D];
      if (hid(c, .56)) continue;
      const f = nz([d[0] + r.range(-wob, wob), d[1] + r.range(-.1, .5), d[2] + r.range(-wob, wob)]), s = R * size * r.range(.85, 1.2) * (o.cs ?? 1), sp = r.range(.88, 1.14);
      const U = nz(crs([.02, 1, .03], f)), V = nz(crs(f, U)), roll = r.range(-.6, .6), cr = Math.cos(roll), sr = Math.sin(roll), U1 = U.map((v, k) => (v * cr + V[k] * sr) * s * sp), V1 = V.map((v, k) => (v * cr - U[k] * sr) * s / sp);
      const out = nz([c[0] - mid[0], (c[1] - mid[1]) * .8, c[2] - mid[2]]), nr = nz([d[0] * .75 + out[0] * .35 + r.range(-.12, .12), d[1] * .75 + out[1] * .35 + .26, d[2] * .75 + out[2] * .35 + r.range(-.12, .12)]);
      const lt = v => sky([c[0] + d[0] * R * .12, c[1] + d[1] * R * .12 + s * v, c[2] + d[2] * R * .12], K, thick), k = r.range(.8, 1.18) * dim, col = C[(ki + (r() < .35 ? 1 : 0)) % C.length], th = tone(col, lt(.5), k), tl = tone(col, lt(-.5) * .82, k);
      F.face(c, U1, V1, r() < .5 ? T : [T[2], T[1], T[0], T[3]], nr, [tl, tl, th, th], sway(c[1]));
    }
    /* sprigs that stand out past the rest and break the outline */
    for (let i = 0, m = Math.max(2, Math.round(n * .5 * w)); i < m; i++) {
      const e = 1 - (i + .5) / m * (.9 - (o.low ?? -.45) * .5), a = a0 + 2 + i * 2.39996 + r.range(-.4, .4), q = Math.sqrt(Math.max(0, 1 - e * e)), d = nz([Math.cos(a) * q, e + .15, Math.sin(a) * q]), c = [x + d[0] * R * .92, y + d[1] * R * .92 * sy, z + d[2] * R * .92];
      if (hid(c, .8)) continue;
      const tg = nz(crs(d, [r.range(-.5, .5), 1, r.range(-.5, .5)])), s = R * r.range(.3, .42) * (o.cs ?? 1), l = sky(c, K, thick), k = r.range(.9, 1.2), col = C[(ki + i) % C.length], tl = tone(col, l * .6, k), th = tone(col, l, k);
      F.card(c, tg.map(v => v * s * .85), d.map(v => v * s), o.tile ?? 0, nz([d[0], d[1] + .3, d[2]]), [tl, tl, th, th], sway(c[1]));
    }
  });
  F.put(b);
}
/* boughs from the stem to every clump low or far enough out to show one */
function boughs(b, K, from, r0, col, o = {}) {
  for (const [x, y, z, R] of K) { if (Math.hypot(x, z) < (o.min ?? .5)) continue; const y0 = Math.max(from, y - Math.hypot(x, z) * (o.rise ?? .8) - R * .2), m = [x * .5, y0 + (y - y0) * .45, z * .5]; limb(b, [(o.lean || 0) * y0, y0, 0], m, r0, r0 * .7, col, 4); limb(b, m, [x * .92, y - R * .1, z * .92], r0 * .7, r0 * .3, col, 4); }
}

/* arched frond with a V section, lighter along the crest and toward the tip */
function frond(F, at, ang, len, w, c, o = {}) {
  const n = o.n || 5, rise = o.rise ?? .3, droop = o.droop ?? .9, ca = Math.cos(ang), sa = Math.sin(ang), T = TILE(o.tile ?? 2), P = [];
  for (let j = 0; j <= n; j++) { const t = j / n, out = len * (t - .12 * t * t * droop), y = Math.sin(t * 2.1) * rise * len - t * t * droop * len * .82; P.push([at[0] + ca * out, at[1] + y, at[2] + sa * out, t]); }
  const side = (p, s) => { const hw = w * .5 * s, dz = (o.vee ?? .32) * w * .5 * (1 + p[3] * .8); return [p[0] - sa * hw, p[1] - dz, p[2] + ca * hw]; };
  for (let j = 0; j < n; j++) {
    const p = P[j], q = P[j + 1], u0 = T[0] + (T[2] - T[0]) * p[3], u1 = T[0] + (T[2] - T[0]) * q[3], vm = (T[1] + T[3]) / 2, sl = Math.atan2(q[1] - p[1], len / n), nu = [-ca * Math.sin(sl), Math.cos(sl), -sa * Math.sin(sl)];
    const L = t => (o.lo ?? .4) + ((o.hi ?? 1) - (o.lo ?? .4)) * Math.min(1, t * 1.7), c0 = tone(c, L(p[3])), c1 = tone(c, L(q[3])), e0 = c0.map(v => v * .72), e1 = c1.map(v => v * .72), s0 = sway(at[1]) * (.4 + p[3] * .6), s1 = sway(at[1]) * (.4 + q[3] * .6);
    for (const s of [1, -1]) {
      const v = s > 0 ? T[1] : T[3], nn = nz([nu[0] - sa * .5 * s, nu[1], nu[2] + ca * .5 * s]), A = p.slice(0, 3), B = q.slice(0, 3), C = side(q, s), D = side(p, s);
      const V = [[A, u0, vm, c0, s0], [B, u1, vm, c1, s1], [C, u1, v, e1, s1], [D, u0, v, e0, s0]];
      for (const i of [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]) { F.pos.push(...V[i][0]); F.uv.push(V[i][1], V[i][2]); F.nrm.push(...nn); F.rgb.push(...V[i][3]); F.sw.push(V[i][4]); }
    }
  }
}

/* spruce or fir: whorls of long drooping boughs, dark next to the stem, light at the tips; tile 13 is a bough under snow */
function spire(b, r, o) {
  const F = new Leaves(), C = o.cols.map(lin), H = o.h, W = o.whorls;
  trunk(b, [[0, o.stem ?? .3], [.25, (o.stem ?? .3) * .62], [H * .5, .1], [H * .95, .02]], o.bark ?? 0x54463a, 6);
  const heart = [[o.y0 + .35, o.R * .04], [o.y0 + 1.1, o.R * .27], [o.y0 + (H - o.y0) * .55, o.R * .2], [H * .97, .02]];
  b.loft(heart.map(([y, q]) => ({ at: y, pts: Array.from({ length: 6 }, (_, i) => [Math.cos(i / 6 * TAU) * q, Math.sin(i / 6 * TAU) * q]) })), 0, 0, 0, leaf(0xffffff, .3), { axis: 'y', crease: 1.4 });
  const hc = last(b).attributes.color; for (let i = 0; i < hc.count; i++) hc.setXYZ(i, ...tone(C[0], .12, .6));
  for (let i = 0; i < W; i++) {
    const t = i / (W - 1), y = o.y0 + (H - o.y0 - .3) * Math.pow(t, .9), R = (o.R * Math.pow(1 - t, .8) + .26) * r.range(.88, 1.12), n = Math.max(4, Math.round((o.n ?? 8) * (1 - t * .42))), a0 = i * 2.4 + r() * .5;
    for (let j = 0; j < n; j++) {
      /* each bough leaves the stem a little upward and bends over under its own weight */
      const a = a0 + j / n * TAU + r.range(-.2, .2), L = R * r.range(.72, 1.18), dr = (o.droop ?? .38) * r.range(.75, 1.3) * (1 - t * .75) - t * .35, ca = Math.cos(a), sa = Math.sin(a), hw = Math.min(L * .5, .92) * r.range(.88, 1.12), roll = r.range(-.16, .16), yy = y + r.range(-.12, .12);
      const at = (u, d, s) => [ca * L * u - sa * hw * s, yy + d + roll * hw * s - .06 * Math.abs(s) * L, sa * L * u + ca * hw * s];
      /* the lowest rest their tips on the ground, not in it */
      const d0 = .02, h1 = .04 * L - Math.sin(dr * .55) * L * .5, h2 = h1 - Math.sin(dr * 1.35) * L * .52, d1 = Math.max(h1, .4 - yy), d2 = Math.max(h2, .3 - yy), T = TILE(o.snow && r() < o.snow + (1 - o.snow) * t ? 13 : 1), um = T[0] + (T[2] - T[0]) * .5, snow = T[0] > .7, flip = r() < .5, v0 = flip ? T[3] : T[1], v1 = flip ? T[1] : T[3];
      const col = snow ? [1, 1, 1] : C[(i + j) % C.length], k = r.range(.85, 1.15), li = snow ? .34 + .2 * t : .1 + .22 * t, lm = snow ? .68 : .46 + .22 * t, lo = (snow ? .98 : .86 + .14 * t) * r.range(.94, 1.06);
      const c = l => snow ? [l * .97, l * .985, l] : tone(col, l, k), ci = c(li), cm = c(lm), co = c(lo), nr = q => nz([ca * q, .82, sa * q]), sw = sway(y) * .5;
      F.quad1([at(.05, d0, 1), at(.5, d1, 1), at(.5, d1, -1), at(.05, d0, -1)], [T[0], v0, um, v1], [nr(.25), nr(.55), nr(.55), nr(.25)], [ci, cm, cm, ci], sw * .5);
      F.quad1([at(.5, d1, 1), at(1, d2, 1), at(1, d2, -1), at(.5, d1, -1)], [um, v0, T[2], v1], [nr(.55), nr(.9), nr(.9), nr(.55)], [cm, co, co, cm], sw);
    }
  }
  F.put(b);
}

const G = {
  oak: [0x74803f, 0x6a773b, 0x7e8947, 0x64723a], lime: [0x81944a, 0x788b44, 0x8b9d52], beech: [0x5f7038, 0x6a7a3e, 0x56663a], ash: [0x8d9b52, 0x97a35a, 0x83914c],
  birch: [0x97a45a, 0x8c9a52, 0xa3ae62], willow: [0x7d8b54, 0x72814c, 0x87935c], poplar: [0x788845, 0x6d7d40, 0x82914c],
  spruce: [0x5b6f4e, 0x526646, 0x647857], fir: [0x566c55, 0x4d6350, 0x60765e], scots: [0x6f8056, 0x64764e, 0x798a5e],
  rain: [0x5f7a3a, 0x557036, 0x6b8542, 0x7a8f48], bread: [0x4f6c34, 0x5a7739, 0x46612f], figs: [0x68803e, 0x5c7438, 0x748b46],
  palm: [0x85954a, 0x788a44, 0x909e52], date: [0x7c8860, 0x717d56, 0x868f66], scrub: [0x8b8a58, 0x97935f, 0x7d7f50, 0xa09a68], acacia: [0x8a8f56, 0x7e844e, 0x969a60],
};
const BARK = 0x6a5c4c;

export const TREES = {
  /* broad and heavy, on a short thick stem */
  oak(b) {
    const r = mkRng(11), K = rings(r, [[2.55, 1.75, .95, 6], [3.5, 1.5, 1.12, 5], [4.35, .8, 1.1, 3], [4.95, .1, .95, 1]]);
    trunk(b, [[0, .6], [.18, .4], [.7, .31, .02], [1.6, .27, .06, .03], [2.6, .2, .1, .05]], BARK); boughs(b, K.slice(0, 11), 1.15, .13, BARK); canopy(b, r, K, G.oak, { n: 9 });
  },
  /* tall even dome */
  oak2(b) {
    const r = mkRng(29), K = rings(r, [[1.9, 1.05, .8, 5], [2.9, 1.45, .95, 6], [4.1, 1.2, 1.0, 5], [5.2, .7, .95, 3], [6.0, .05, .8, 1]], { sy: .95 });
    trunk(b, [[0, .42], [.2, .28], [1.4, .24], [3.0, .17]], 0x5f5448); boughs(b, K.slice(0, 5), .9, .1, 0x5f5448); canopy(b, r, K, G.lime, { n: 8, tile: 15 });
  },
  /* several stems, open crown with sky between the clumps */
  oak3(b) {
    const r = mkRng(53), K = [[1.5, 3.4, .4, 1.15, .7], [-1.2, 3.9, 1.0, 1.1, .7], [-.6, 4.4, -1.3, 1.15, .7], [.7, 5.2, -.3, 1.05, .7], [1.7, 4.3, -1.3, .85, .7], [-1.9, 3.0, -.6, .85, .7], [.3, 3.3, 1.8, .85, .7], [-.2, 5.7, .6, .75, .7]];
    limb(b, [0, -.1, 0], [.35, 1.5, .1], .24, .19, 0x72685a, 6); for (const [i, j] of [[0, 4], [1, 5], [2, 7], [3, 3], [6, 1]]) { const p = K[i]; limb(b, [.3, 1.35, .1], [p[0] * .6 + .1, p[1] * .68, p[2] * .6], .14, .09, 0x72685a); limb(b, [p[0] * .6 + .1, p[1] * .68, p[2] * .6], [p[0], p[1], p[2]], .09, .04, 0x72685a, 4); const q = K[j]; limb(b, [p[0] * .6 + .1, p[1] * .68, p[2] * .6], [q[0], q[1] - .2, q[2]], .07, .03, 0x72685a, 4); }
    canopy(b, r, K, G.ash, { n: 12, tile: 12, core: .5, cs: 1.08 });
  },
  /* small rounded tree or tall shrub */
  oak4(b) {
    const r = mkRng(71), K = rings(r, [[1.3, .75, .7, 4], [2.1, .65, .75, 4], [2.85, .1, .7, 1]]);
    trunk(b, [[0, .2], [.2, .13], [1.6, .09]], BARK, 5); canopy(b, r, K, G.beech, { n: 8, tile: 15, low: -.6 });
  },
  /* narrow column */
  poplar(b) {
    const r = mkRng(83), K = []; for (let i = 0; i < 9; i++) { const t = i / 8, a = i * 2.4; K.push([Math.cos(a) * .32 * (1 - t * .6), 1.5 + t * 6.2, Math.sin(a) * .32 * (1 - t * .6), .92 - Math.abs(t - .35) * .75, 1.25]); }
    trunk(b, [[0, .3], [.2, .2], [2.0, .16], [6.5, .05]], 0x7a7263, 6); canopy(b, r, K, G.poplar, { n: 9, tile: 15, low: -.7, core: .7 });
  },
  birch(b) {
    const r = mkRng(23), W = 0xdcd8cc, K = [];
    trunk(b, [[0, .22], [.15, .14], [1.5, .12, .05], [3.0, .09, .12, .04], [4.4, .06, .16, .08], [5.4, .025, .14, .1]], W, 6);
    for (const y of [.5, .95, 1.3, 1.9, 2.6]) b.cyl(.132 - y * .014, .05 + (y * 7 % 1) * .06, y * .035, y, y * .012, 0x2a2a28, { seg: 6 });
    for (let i = 0; i < 12; i++) { const t = i / 11, a = i * 2.4 + r() * .5, d = (1 - Math.pow(t, 1.5) * .85) * r.range(.6, 1.05); K.push([Math.cos(a) * d + .1, 2.5 + t * 3.2, Math.sin(a) * d + .05, r.range(.6, .8) * (1.08 - t * .3), 1.1]); }
    boughs(b, K.slice(0, 7), 1.7, .05, W, { min: .3 }); canopy(b, r, K, G.birch, { n: 8, tile: 12, core: .45, cs: 1.12, low: -.6 });
  },
  /* weeping crown: strands arch out of every bough and fall in bunches, with gaps between them and an uneven hem */
  willow(b) {
    const r = mkRng(97), K = [[1.25, 4.0, .3, .85, .75], [-1.0, 4.3, .85, .9, .75], [-.55, 4.0, -1.25, .85, .75], [.65, 4.75, -.7, .95, .75], [-.2, 5.15, .25, .9, .75], [.45, 4.2, 1.35, .75, .75], [-1.6, 3.7, -.3, .7, .75]], F = new Leaves(), C = G.willow.map(lin);
    trunk(b, [[0, .55], [.2, .38], [1.2, .32, .06], [2.4, .24, .12, .04]], 0x6e6355); for (const [x, y, z] of K) { limb(b, [.1, 1.9, .03], [x * .5, y * .78, z * .5], .15, .1, 0x6e6355, 5); limb(b, [x * .5, y * .78, z * .5], [x, y + .1, z], .1, .04, 0x6e6355, 4); }
    canopy(b, r, K, G.willow, { n: 3, tile: 12, cs: .95, core: .36, low: .1 });
    const T = TILE(8);
    K.forEach(([x, y, z, R], ki) => {
      for (let i = 0; i < 12; i++) {
        const a = (i >> 1) * 1.05 + ki * 1.7 + (i % 2) * .34 + r.range(-.12, .12), ca = Math.cos(a), sa = Math.sin(a), d = R * r.range(.7, 1.15), y0 = y + R * r.range(.45, .7), y1 = y + r.range(-.1, .2), L = Math.min(y1 - .3, r.range(.9, 2.7)), w = r.range(.2, .32), k = r.range(.76, 1.16);
        const l = Math.min(1, .5 + Math.hypot(x + ca * d, z + sa * d) * .22), c = C[(i + ki) % 3], hi = tone(c, l, k), md = tone(c, l * .8, k), lo = tone(c, l * .55, k), in0 = tone(c, l * .7, k);
        const at = (e, h, s, q) => [x + ca * e - sa * w * q * s, h, z + sa * e + ca * w * q * s], u0 = T[0] + (T[2] - T[0]) * r.range(0, .5), u1 = u0 + (T[2] - T[0]) * .5, V = [0, .24, .62, 1].map(t => T[3] - (T[3] - T[1]) * t * r.range(.94, 1));
        const nr = (o, h) => nz([ca * o, h, sa * o]), e1 = d + .12, e2 = d + .2;
        F.quad1([at(d, y1, -1, 1), at(d, y1, 1, 1), at(R * .1, y0, 1, .7), at(R * .1, y0, -1, .7)].reverse(), [u0, V[0], u1, V[1]], [nr(.2, 1), nr(.2, 1), nr(.8, .7), nr(.8, .7)], [in0, in0, hi, hi], .2);
        F.quad([at(e1, y1 - L * .5, -1, 1), at(e1, y1 - L * .5, 1, 1), at(d, y1, 1, 1), at(d, y1, -1, 1)], [u0, V[2], u1, V[1]], nr(1, .5), [md, md, hi, hi], [.45, .45, .2, .2]);
        F.quad([at(e2, y1 - L, -1, .9), at(e2, y1 - L, 1, .9), at(e1, y1 - L * .5, 1, 1), at(e1, y1 - L * .5, -1, 1)], [u0, V[3], u1, V[2]], nr(1, .25), [lo, lo, md, md], [.85, .85, .45, .45]);
      }
    });
    F.put(b);
  },
  pine(b) { spire(b, mkRng(17), { h: 7.2, y0: .7, R: 2.15, whorls: 13, n: 9, cols: G.spruce }); },
  /* slimmer and taller */
  pine2(b) { spire(b, mkRng(37), { h: 8.8, y0: 1.2, R: 1.75, whorls: 15, n: 8, cols: G.fir, droop: .55 }); },
  /* long bare reddish stem with flat plates of needles at the top */
  pine3(b) {
    const r = mkRng(61), K = [[.9, 4.7, .5, .95, .5], [-1.0, 5.2, .3, 1.0, .5], [.1, 5.6, -1.05, 1.0, .5], [.75, 6.2, -.1, .95, .5], [-.35, 6.7, .1, .85, .55], [-.7, 4.3, -.9, .7, .5]];
    trunk(b, [[0, .34], [.2, .24], [1.6, .2, .04], [3.6, .17, .1, .04], [5.2, .12, .06, .02], [6.5, .05, 0, .02]], 0x6e5a4a, 7); boughs(b, K, 3.7, .08, 0x7a6352, { min: .3, rise: .5 }); canopy(b, r, K, G.scots, { n: 11, tile: 11, core: .5, low: -.3 });
  },
  snowpine(b) { spire(b, mkRng(41), { h: 7.2, y0: .7, R: 2.1, whorls: 13, n: 9, cols: G.fir, snow: .78, droop: .5 }); },
  snowpine2(b) { spire(b, mkRng(43), { h: 9.0, y0: 1.0, R: 1.7, whorls: 15, n: 8, cols: G.fir, snow: .7, droop: .62 }); },
  snowpine3(b) { spire(b, mkRng(47), { h: 4.2, y0: .3, R: 1.55, whorls: 9, n: 8, cols: G.spruce, snow: .85, droop: .45, stem: .18 }); },
  /* coconut palm on a leaning, curved stem */
  palm(b) { palmTree(b, mkRng(3), { lean: .055, step: .5, stem: .2, cols: G.palm, n: 19, len: 2.9, w: 1.15 }); },
  /* nearly straight and taller */
  palm2(b) { palmTree(b, mkRng(9), { lean: .018, step: .62, stem: .17, cols: G.palm, n: 17, len: 2.6, w: 1.05, droop: .95 }); },
  /* young palm: fronds from the ground */
  palm3(b) { palmTree(b, mkRng(21), { lean: .03, step: .09, stem: .24, cols: G.palm, n: 13, len: 2.7, w: 1.05, up: .25, dead: 0 }); },
  /* date palm: thick stem, dense ball of stiff grey-green fronds */
  date(b) { palmTree(b, mkRng(27), { lean: .012, step: .43, stem: .27, cols: G.date, n: 26, len: 2.45, w: .8, droop: .7, bark: 0x7a6650, dead: 9 }); },
  /* wide umbrella on buttressed roots, well above the rest */
  jungle(b) {
    const r = mkRng(31), T = 0x7d7160, K = rings(r, [[5.5, 1.95, 1.0, 7], [6.2, 1.15, 1.15, 5], [6.6, .1, 1.1, 1]], { sy: .6, jy: .8 });
    trunk(b, [[0, .55], [.5, .34], [2.5, .28, .05], [4.6, .24, .1, .04], [5.9, .18, .12, .06]], T, 7);
    for (let i = 0; i < 5; i++) { const a = i / 5 * TAU; b.loft([{ at: 0, pts: [[0, 0], [1.15, 0], [.1, 1.5]] }, { at: .09, pts: [[0, 0], [1.1, 0], [.1, 1.4]] }], 0, 0, -.045, T, { ry: -a }); }
    boughs(b, K.slice(0, 7), 4.2, .13, T, { rise: .5 }); canopy(b, r, K, G.rain, { n: 9, core: .7, low: -.25 });
  },
  /* breadfruit: dense dark dome of big leaves */
  jungle2(b) {
    const r = mkRng(33), T = 0x6d5f4e, K = rings(r, [[2.0, 1.35, .95, 5], [3.0, 1.6, 1.0, 6], [4.0, 1.05, 1.1, 4], [4.8, .1, .95, 1]]);
    trunk(b, [[0, .4], [.2, .27], [1.3, .23, .03], [2.8, .16, .05]], T, 6); boughs(b, K.slice(0, 5), .9, .1, T); canopy(b, r, K, G.bread, { n: 8, tile: 9, cs: 1.08 });
  },
  /* slender forest tree in two tiers */
  jungle3(b) {
    const r = mkRng(39), T = 0x857866, K = [...rings(r, [[3.4, .95, .75, 4]], { sy: .65 }), ...rings(r, [[5.0, 1.15, .95, 5], [5.8, .3, .95, 2]], { sy: .7 })];
    trunk(b, [[0, .3], [.3, .19], [2.8, .15, .08], [5.2, .1, .14, .05]], T, 6); boughs(b, K, 2.4, .07, T); canopy(b, r, K, G.figs, { n: 9, core: .6 });
  },
  /* bananas: a few stems of paddle leaves */
  banana(b) {
    const r = mkRng(45), F = new Leaves(), C = [0x8c9c4a, 0x7d8f42, 0x9aa856].map(lin);
    for (const [x, z, h] of [[0, 0, 2.3], [.75, .35, 1.7], [-.45, .7, 1.5]]) {
      limb(b, [x, -.05, z], [x * 1.05, h, z * 1.05], .14, .08, 0x8b8a55, 6);
      for (let i = 0; i < 8; i++) frond(F, [x, h - .05, z], i * 2.4 + r() * .4, r.range(1.5, 2.1), .62, C[i % 3], { n: 4, rise: i < 3 ? .65 : .4, droop: i < 3 ? .5 : .85, tile: 10, vee: .25, lo: .5 });
    }
    F.put(b);
  },
  /* hazel or hawthorn: many stems from one root, leafy to the ground */
  bush(b) { shrub(b, 101, [[0, .74, 0, .44], [.42, .5, .12, .38], [-.36, .52, .26, .4], [-.1, .46, -.42, .38], [.3, .4, -.36, .32], [.12, .38, .48, .34]], G.beech, 15); },
  /* taller and looser */
  bush2(b) { shrub(b, 103, [[.05, 1.05, 0, .4], [.36, .74, -.2, .36], [-.32, .8, .16, .38], [.1, .62, .38, .36], [-.2, .5, -.36, .36], [.46, .42, .26, .3], [-.48, .4, -.02, .32]], G.ash, 3); },
  /* low and spreading */
  bush3(b) { shrub(b, 107, [[.1, .42, .06, .4], [-.46, .34, .2, .36], [.52, .32, -.16, .34], [-.1, .32, -.48, .34], [.26, .3, .5, .32]], G.oak, 12); },
  /* sagebrush: grey, twiggy, open underneath */
  sage(b) { shrub(b, 109, [[0, .5, 0, .34], [.3, .4, .16, .3], [-.28, .42, .14, .3], [.05, .38, -.32, .28]], [0x949670, 0x8a8c68, 0xa09f7a], 12, { core: .34, stems: 9, bark: 0x7d6e58 }); },
  scrub(b) {
    const r = mkRng(5), K = []; for (let i = 0; i < 6; i++) { const a = i * 1.9, d = i ? r.range(.35, .72) : 0; K.push([Math.cos(a) * d, r.range(.34, .55), Math.sin(a) * d, r.range(.42, .6), .8]); limb(b, [0, 0, 0], [Math.cos(a) * d, .5, Math.sin(a) * d], .035, .015, 0x6b5d4c, 3); }
    canopy(b, r, K, G.scrub, { n: 7, tile: 12, core: .5, cs: 1.1 });
  },
  /* low, spread out and half bare */
  scrub2(b) {
    const r = mkRng(7), K = [[-.55, .3, .1, .45, .6], [.4, .26, -.35, .42, .6], [.35, .34, .5, .4, .6]];
    for (let i = 0; i < 9; i++) { const a = i / 9 * TAU + r() * .3, d = r.range(.6, 1.0); limb(b, [0, 0, 0], [Math.cos(a) * d, r.range(.35, .7), Math.sin(a) * d], .03, .008, 0x85755f, 3); }
    canopy(b, r, K, G.scrub, { n: 7, tile: 12, core: .35, cs: 1.15 });
  },
  /* flat-topped thorn tree */
  acacia(b) {
    const r = mkRng(13), K = rings(r, [[2.9, 1.55, .78, 6], [3.2, .65, .85, 3]], { sy: .42, jy: .7, lean: .05 }), T = 0x6d5c4a;
    trunk(b, [[0, .28], [.2, .18], [.9, .14, .08], [1.5, .12, .18]], T, 6); for (const k of K.slice(0, 6)) { const m = [k[0] * .45 + .15, 2.1, k[2] * .45]; limb(b, [.17, 1.35, 0], m, .09, .06, T, 4); limb(b, m, [k[0] * .9, k[1] - .1, k[2] * .9], .055, .02, T, 4); }
    canopy(b, r, K, G.acacia, { n: 8, tile: 12, core: .5, low: -.15, cs: 1.08 });
  },
  dead(b) { snag(b, [[1.7, .9, .0, 1.5], [2.2, 2.6, .3, 1.3], [2.7, 4.2, -.2, 1.2], [3.1, 5.5, .1, .9], [3.45, 1.9, .4, .8]], 3.5, 0x77695a); },
  /* broken off short */
  dead2(b) { snag(b, [[1.3, .4, -.1, 1.1], [1.7, 3.3, .1, 1.3], [2.1, 5.0, .3, .7]], 2.3, 0x857868); },
};

function shrub(b, seed, L, cols, tile, o = {}) {
  const r = mkRng(seed), K = L.map(k => [...k, .9]), N = o.stems ?? K.length;
  for (let i = 0; i < N; i++) { const k = K[i % K.length], j = i < K.length ? 0 : .22; limb(b, [k[0] * .12, -.05, k[2] * .12], [k[0] * .95 + r.range(-j, j), k[1] * .95, k[2] * .95 + r.range(-j, j)], .035, .012, o.bark ?? 0x5f5444, 3); }
  canopy(b, r, K, cols, { n: 6, tile, core: o.core ?? .6, cs: 1.12, low: -.75 });
}

function snag(b, br, H, K) {
  trunk(b, [[0, .42], [.2, .24], [H * .4, .2, .06], [H * .75, .15, .16, .05], [H, .08, .2, .1]], K, 6);
  for (const [y, a, lift, L] of br) { const p = [y * .05, y, y * .02], q = [p[0] + Math.cos(a) * L * .6, y + L * .45 + lift, p[2] + Math.sin(a) * L * .6], e = [q[0] + Math.cos(a + .5) * L * .5, q[1] + L * .4, q[2] + Math.sin(a + .5) * L * .5], f = [q[0] + Math.cos(a - .7) * L * .4, q[1] + L * .2, q[2] + Math.sin(a - .7) * L * .4]; limb(b, p, q, .09, .05, K); limb(b, q, e, .05, .015, K, 4); limb(b, q, f, .04, .012, K, 4); }
}

function palmTree(b, r, o) {
  const st = [], C = o.cols.map(lin), F = new Leaves(), dry = lin(0xa08a5c); let x = 0, y = 0;
  for (let i = 0; i <= 11; i++) { st.push([y, (i ? o.stem - i * .005 : o.stem * 1.7) * (i & 1 ? 1 : .87), x]); const l = o.lean * i; if (i < 11) { x += Math.sin(l) * o.step; y += Math.cos(l) * o.step; } }
  trunk(b, st, o.bark ?? 0x857560, 7); lump(b, x, y + .02, 0, o.stem * 1.35, [0x6d7040, 0, 0, 0, 0, .9], { sy: 1.3, seed: 3 });
  for (let i = 0; i < o.n; i++) {
    const t = (i + .5) / o.n, a = i * 2.39996 + r.range(-.15, .15), L = o.len * r.range(.88, 1.1) * (.82 + .22 * Math.sin(t * 3.1)), old = t > .8;
    frond(F, [x, y + .12 - t * .1, 0], a, L, o.w * r.range(.88, 1.12), old ? C[i % 3].map((v, k) => v * .6 + dry[k] * .35) : C[i % 3], { rise: .62 - t * .72 + (o.up || 0), droop: (o.droop ?? .85) * (.5 + t * .75), lo: .55 - t * .25, hi: 1.02 - t * .38 });
  }
  for (let i = 0; i < (o.dead ?? 4); i++) frond(F, [x, y - .08, 0], i * 1.7 + .7, o.len * .62, o.w * .7, dry, { rise: -.1, droop: 1.5, n: 3, lo: .4, hi: .75 });
  F.put(b);
  if (o.step > .2) for (let i = 0; i < 4; i++) b.sph(.15, x + Math.cos(i * 1.7) * .22, y - .14, Math.sin(i * 1.7) * .22, 0x5a4530, { seg: 5 });
}
