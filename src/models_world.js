import * as THREE from 'three';
import { MB, S } from './kit.js';
import { HP, TAU, mkRng } from './util.js';

const leaf = (hex, sway) => [hex, 0, 0, 0, sway, .9];
const BARK = 0x5a4632;
const ICO = [1, 2].map(d => { const g = new THREE.IcosahedronGeometry(1, d); g.deleteAttribute('uv'); g.deleteAttribute('normal'); return g; });
const last = b => b.parts.get(b.cur).at(-1);
const ring = (y, r, cx = 0, cz = 0, n = 7, e = 2) => ({ at: y, pts: S.sup(r * 2, r * 2, e, cz, cx, n) });
/* multiply the vertex colours of the last piece: darker underneath, lighter on top, with a little mottling */
function grade(b, lo, hi, mot = .12) {
  const g = last(b), c = g.attributes.color, n = g.attributes.normal, p = g.attributes.position;
  for (let i = 0; i < c.count; i++) { const k = (lo + (hi - lo) * (n.getY(i) * .5 + .5)) * (1 + mot * Math.sin(p.getX(i) * 9.1 + p.getY(i) * 7.3 + p.getZ(i) * 8.7)); c.setXYZ(i, c.getX(i) * k, c.getY(i) * k, c.getZ(i) * k); }
}
/* irregular foliage mass with soft outward normals */
function lump(b, x, y, z, r, col, o = {}) {
  const g = ICO[o.det ?? 0].clone(), p = g.attributes.position, s = o.seed ?? x * 3.1 + y * 5.7 + z * 7.3, amp = o.amp ?? .3, nr = new Float32Array(p.count * 3);
  for (let i = 0; i < p.count; i++) {
    const X = p.getX(i), Y = p.getY(i), Z = p.getZ(i), n = Math.sin(2.3 * X + s) * .5 + Math.sin(2.9 * Y + 1.7 * s) * Math.cos(2.1 * Z + s * .6) * .5 + Math.sin(5.1 * (X + Y) + s) * Math.sin(4.7 * Z - s) * .35, k = 1 + n * amp;
    p.setXYZ(i, X * k, Y * k, Z * k); nr[i * 3] = X; nr[i * 3 + 1] = Y * 1.3 + .25; nr[i * 3 + 2] = Z;
  }
  g.setAttribute('normal', new THREE.BufferAttribute(nr, 3)); g.normalizeNormals();
  b._add(g, col, x, y, z, r * (o.sx ?? 1), r * (o.sy ?? 1), r * (o.sz ?? 1), o); grade(b, o.lo ?? .5, o.hi ?? 1.18);
}
/* tapered limb between two points */
function limb(b, a, c, r0, r1, col, seg = 5) {
  const d = new THREE.Vector3(c[0] - a[0], c[1] - a[1], c[2] - a[2]), L = d.length(); let g = new THREE.CylinderGeometry(r1, r0, L, seg, 1, false); g.deleteAttribute('uv'); g = g.toNonIndexed();
  g.translate(0, L / 2, 0); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize())); b._add(g, col, a[0], a[1], a[2], 1, 1, 1);
}
const mul = (hex, k) => (Math.min(255, Math.round((hex >> 16 & 255) * k)) << 16) | (Math.min(255, Math.round((hex >> 8 & 255) * k)) << 8) | Math.min(255, Math.round((hex & 255) * k));
const TILE = i => { const c = (i < 4 ? 0 : 2) + i % 2, r = (i % 4) >> 1; return [c * .25 + .003, 1 - r * .5 - .496, c * .25 + .247, 1 - r * .5 - .004]; };
/* textured leaf geometry: aMat.xy carries the atlas uv, aMat.z flags it for the foliage shader */
function leafGeo(b, pos, uv, nrm, col) {
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
  if (nrm) g.setAttribute('normal', new THREE.Float32BufferAttribute(nrm, 3)); else g.computeVertexNormals();
  b._add(g, col, 0, 0, 0, 1, 1, 1); const m = last(b).attributes.aMat; for (let k = 0; k < m.count; k++) m.setXYZ(k, uv[k * 2], uv[k * 2 + 1], 1);
}
/* leaf card: centre c, half-extent vectors U (texture u) and V, shading normal n */
function card(b, c, U, V, n, tile, col) {
  const T = TILE(tile), P = [[-1, -1], [1, -1], [1, 1], [-1, 1]], pos = [], uv = [], nr = [];
  for (const i of [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]) { const [a, d] = P[i]; pos.push(c[0] + U[0] * a + V[0] * d, c[1] + U[1] * a + V[1] * d, c[2] + U[2] * a + V[2] * d); uv.push(a < 0 ? T[0] : T[2], d < 0 ? T[1] : T[3]); nr.push(n[0], n[1], n[2]); }
  leafGeo(b, pos, uv, nr, col);
}
const nz = v => { const l = Math.hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; }, crs = (a, c) => [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]];
/* crown mass: a dark core wrapped in leaf cards */
function crown(b, r, x, y, z, R, cols, sway, o = {}) {
  const n = o.n || 9, sy = o.sy ?? .8, tile = o.tile ?? 0, core = o.core ?? .6;
  if (core) lump(b, x, y, z, R * core, leaf(mul(cols[0], .8), sway), { sy, seed: x * 1.7 + y + z * 2.3, lo: .5, hi: 1.05 });
  for (let i = 0; i < n; i++) {
    const a = r() * TAU, e = r.range(-.3, 1), q = Math.sqrt(1 - e * e), d = [Math.cos(a) * q, e, Math.sin(a) * q], c = [x + d[0] * R * .5, y + d[1] * R * .5 * sy, z + d[2] * R * .5];
    const f = nz([d[0] * .7 + r.range(-.6, .6), d[1] * .7 + r.range(-.2, .8), d[2] * .7 + r.range(-.6, .6)]), U = nz(crs(f, [.3, 1, .2])), V = crs(f, U), sz = R * r.range(.72, .98) * (o.cs ?? 1);
    card(b, c, U.map(v => v * sz), V.map(v => v * sz), nz([d[0], d[1] + .55, d[2]]), tile, leaf(mul(cols[i % cols.length], .78 + .4 * (e * .5 + .5)), sway));
  }
}
/* arched, drooping palm-style leaf with a V cross-section, both faces */
function frond(b, x, y, z, ang, len, w, col, o = {}) {
  const n = o.n || 6, rise = o.rise ?? .25, droop = o.droop ?? .9, c = Math.cos(ang), s = Math.sin(ang), T = TILE(2), pos = [], uv = [], M = [], Lf = [], Rt = [];
  for (let j = 0; j <= n; j++) {
    const t = j / n, out = t * len, up = Math.sin(t * 2.2) * rise * len - t * t * droop * len, hw = w * .5, dz = .3 * hw, u = T[0] + (T[2] - T[0]) * t;
    M.push([x + c * out, y + up, z + s * out, u, (T[1] + T[3]) / 2]); Lf.push([x + c * out - s * hw, y + up - dz, z + s * out + c * hw, u, T[1]]); Rt.push([x + c * out + s * hw, y + up - dz, z + s * out - c * hw, u, T[3]]);
  }
  const quad = (p, q, r, t) => { for (const v of [p, q, r, p, r, t, p, r, q, p, t, r]) { pos.push(v[0], v[1], v[2]); uv.push(v[3], v[4]); } };
  for (let j = 0; j < n; j++) { quad(M[j], Lf[j], Lf[j + 1], M[j + 1]); quad(M[j], M[j + 1], Rt[j + 1], Rt[j]); }
  leafGeo(b, pos, uv, null, col);
}
/* one whorl of conifer boughs: a dark drooping skirt for mass, needle cards for the outline */
function skirt(b, r, y, R, h, col, rot, o = {}) {
  const n = o.n || 7, pos = [], P = [], apex = [0, y + h, 0], under = [0, y + h * .12, 0];
  for (let i = 0; i < n * 2; i++) { const a = rot + i / (n * 2) * TAU, tip = !(i & 1), rr = R * .62 * (tip ? 1 : .6); P.push([Math.cos(a) * rr, y + (tip ? -h * .06 : h * .16), Math.sin(a) * rr]); }
  for (let i = 0; i < n * 2; i++) { const p = P[i], q = P[(i + 1) % (n * 2)]; pos.push(...apex, ...q, ...p, ...under, ...p, ...q); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.computeVertexNormals(); b._add(g, leaf(mul(o.core || col[0], .6), col[4]), 0, 0, 0, 1, 1, 1); grade(b, .55, 1.0, .08);
  for (let i = 0; i < n; i++) {
    const a = rot + i / n * TAU + r.range(-.12, .12), c = Math.cos(a), s = Math.sin(a), dr = r.range(.28, .46), L = R * r.range(.5, .6), U = [c * L * Math.cos(dr), -L * Math.sin(dr), s * L * Math.cos(dr)], V = [-s * R * .4, 0, c * R * .4], m = R * .52;
    card(b, [c * m, y + h * .3 - Math.sin(dr) * m * .5, s * m], U, V, nz([c * .5, 1, s * .5]), 1, [mul(col[0], r.range(.85, 1.2)), 0, 0, 0, col[4], .9]);
    if (o.snow) card(b, [c * m * .96, y + h * .3 - Math.sin(dr) * m * .5 + .07, s * m * .96], U.map(v => v * .8), V.map(v => v * .62), [0, 1, 0], 1, leaf(0xf2f6f8, col[4]));
  }
}
function trunk(b, st, col, n = 7) { b.loft(st.map(q => ring(q[0], q[1], q[2] || 0, q[3] || 0, n)), 0, 0, 0, col, { axis: 'y', crease: 1.2 }); grade(b, .8, 1.05, .16); }
const GRN = { oak: [0x5a8236, 0x66903c, 0x4e7630, 0x6f9a42, 0x5e8838], birch: [0x8eac4a, 0x82a244, 0x9ab856, 0xa2c05e, 0xb0c052], jungle: [0x2f6a34, 0x34743a, 0x3f8440, 0x397c3c, 0x2d743e], scrub: [0x858a50, 0x948e56, 0x767e4a, 0x90945e] };

const TREES = {
  oak(b) {
    const r = mkRng(11), C = GRN.oak;
    trunk(b, [[0, .62], [.18, .4], [.7, .3, .02], [1.6, .26, .06, .03], [2.5, .22, .1, .05]], BARK);
    for (let i = 0; i < 5; i++) { const a = i / 5 * TAU + .4; limb(b, [Math.cos(a) * .2, .35, Math.sin(a) * .2], [Math.cos(a) * .85, -.05, Math.sin(a) * .85], .15, .05, BARK, 4); }
    for (let i = 0; i < 5; i++) { const a = i / 5 * TAU + r() * .6, d = r.range(1.1, 1.6), y = r.range(3.0, 3.6); limb(b, [.08, 2.0 + i * .1, .04], [Math.cos(a) * d * .55, y - .5, Math.sin(a) * d * .55], .15, .1, BARK); limb(b, [Math.cos(a) * d * .55, y - .5, Math.sin(a) * d * .55], [Math.cos(a) * d, y + .2, Math.sin(a) * d], .1, .04, BARK, 4); }
    crown(b, r, 0, 3.95, 0, 1.6, C, .62, { n: 10, core: .72 });
    for (let i = 0; i < 8; i++) { const a = i / 8 * TAU + r() * .4, d = r.range(1.15, 1.6), y = r.range(3.1, 4.1); crown(b, r, Math.cos(a) * d, y, Math.sin(a) * d, r.range(.9, 1.2), C, y / 6, { n: 8 }); }
    for (let i = 0; i < 4; i++) { const a = i / 4 * TAU + .9, d = r.range(.5, .9); crown(b, r, Math.cos(a) * d, r.range(4.6, 5.0), Math.sin(a) * d, r.range(.8, 1.0), C, .82, { n: 7 }); }
  },
  pine(b, snow) {
    const r = mkRng(snow ? 41 : 17);
    trunk(b, [[0, .4], [.2, .26], [1.2, .2], [3.4, .12], [6.1, .03]], 0x4a3a2a, 6);
    for (let i = 0; i < 9; i++) { const t = i / 8, y = 1.1 + t * 4.5, R = 2.2 - t * 1.85, h = 1.5 - t * .6; skirt(b, r, y, R, h, [i & 1 ? 0x3a6a40 : 0x447a48, 0, 0, 0, y / 9], i * 2.4, { n: i > 6 ? 5 : 7, snow }); }
    b.cyl(.06, .7, 0, 6.5, 0, leaf(snow ? 0xe9eff3 : 0x35633a, .7), { rt: .1, seg: 5 });
  },
  snowpine(b) { TREES.pine(b, true); },
  birch(b) {
    const r = mkRng(23), C = GRN.birch, W = 0xdcd8cc;
    trunk(b, [[0, .24], [.15, .15], [1.5, .13, .05], [3.0, .1, .12, .04], [4.4, .06, .16, .08], [5.2, .025, .14, .1]], W, 6);
    for (const y of [.5, .95, 1.3, 1.9, 2.6, 3.1, 3.7]) b.cyl(.145 - y * .014, .05 + (y * 7 % 1) * .06, y * .035, y, y * .012, 0x2a2a28, { seg: 6 });
    for (let i = 0; i < 5; i++) { const a = i * 2.4 + .5, y = 2.4 + i * .5; limb(b, [y * .035, y, y * .012], [Math.cos(a) * .9, y + .9, Math.sin(a) * .9], .05, .02, W, 4); }
    for (let i = 0; i < 11; i++) { const a = i * 2.4 + r() * .5, t = i / 10, y = 3.0 + t * 2.5, d = (1 - t * .75) * r.range(.55, 1.0); crown(b, r, Math.cos(a) * d + .1, y, Math.sin(a) * d + .05, r.range(.62, .85), C, y / 6, { n: 7, sy: 1.15, tile: 3, core: .3, cs: 1.2 }); }
  },
  palm(b) {
    const st = []; let x = 0, y = 0;
    for (let i = 0; i <= 12; i++) { const lean = .055 * i; st.push([y, (i ? .2 - i * .006 : .32) * (i & 1 ? 1 : .88), x]); x += Math.sin(lean) * .46; y += Math.cos(lean) * .46; }
    x -= Math.sin(.66) * .46; y -= Math.cos(.66) * .46;
    trunk(b, st, 0x74604a, 7); lump(b, x, y + .05, 0, .3, [0x5a6a34, 0, 0, 0, 0, .9], { sy: 1.2, seed: 3 });
    for (let i = 0; i < 13; i++) { const a = i / 13 * TAU + (i & 1 ? .12 : 0), up = i % 3 === 0; frond(b, x, y + .15, 0, a, up ? 2.6 : 3.2, up ? 1.2 : 1.5, leaf(i & 1 ? 0x5a8a3a : 0x689840, .9), { rise: up ? .5 : .28, droop: up ? .55 : .85 }); }
    for (let i = 0; i < 4; i++) frond(b, x, y - .05, 0, i * 1.6 + .7, 2.2, 1.0, leaf(0xa8985a, .6), { rise: 0, droop: 1.1, n: 4 });
    for (let i = 0; i < 4; i++) b.sph(.17, x + Math.cos(i * 1.7) * .2, y - .16, Math.sin(i * 1.7) * .2, 0x4a3524, { seg: 6 });
  },
  scrub(b) {
    const r = mkRng(5), C = GRN.scrub;
    for (let i = 0; i < 6; i++) { const a = i * 1.9, d = i ? r.range(.35, .75) : 0; limb(b, [0, 0, 0], [Math.cos(a) * d, r.range(.5, .9), Math.sin(a) * d], .04, .015, 0x5a4c3e, 4); crown(b, r, Math.cos(a) * d, r.range(.34, .52), Math.sin(a) * d, r.range(.45, .7), C, .3, { n: 5, sy: .7, tile: 3, core: .5, cs: 1.1 }); }
  },
  dead(b) {
    const K = 0x5a4c3e, K2 = 0x4f4236;
    trunk(b, [[0, .42], [.2, .24], [1.4, .2, .06], [2.6, .15, .16, .05], [3.5, .08, .2, .1]], K, 6);
    const br = [[1.7, .9, .0, 1.5], [2.2, 2.6, .3, 1.3], [2.7, 4.2, -.2, 1.2], [3.1, 5.5, .1, .9], [3.45, 1.9, .4, .8]];
    for (const [y, a, lift, L] of br) { const p = [y * .05, y, y * .02], q = [p[0] + Math.cos(a) * L * .6, y + L * .45 + lift, p[2] + Math.sin(a) * L * .6], e = [q[0] + Math.cos(a + .5) * L * .5, q[1] + L * .4, q[2] + Math.sin(a + .5) * L * .5], f = [q[0] + Math.cos(a - .7) * L * .4, q[1] + L * .2, q[2] + Math.sin(a - .7) * L * .4]; limb(b, p, q, .09, .05, K2); limb(b, q, e, .05, .015, K2, 4); limb(b, q, f, .04, .012, K, 4); }
  },
  jungle(b) {
    const r = mkRng(31), C = GRN.jungle, K = 0x4f4030;
    trunk(b, [[0, .5], [.5, .34], [2.5, .3, .05], [4.6, .26, .1, .04], [5.9, .22, .12, .06]], K, 7);
    for (let i = 0; i < 5; i++) { const a = i / 5 * TAU; b.loft([{ at: 0, pts: [[.0, 0], [1.15, 0], [.1, 1.5]] }, { at: .09, pts: [[.0, 0], [1.1, 0], [.1, 1.4]] }], 0, 0, -.045, K, { ry: -a }); }
    for (let i = 0; i < 6; i++) { const a = i / 6 * TAU + .3; limb(b, [.1, 5.3, .05], [Math.cos(a) * 1.7, 5.9, Math.sin(a) * 1.7], .13, .05, K); }
    crown(b, r, .1, 6.5, 0, 2.3, C, .85, { n: 12, sy: .5, core: .8, cs: .75 });
    for (let i = 0; i < 9; i++) { const a = i / 9 * TAU + r() * .3, d = r.range(1.7, 2.3), y = r.range(5.8, 6.4); crown(b, r, Math.cos(a) * d, y, Math.sin(a) * d, r.range(1.1, 1.5), C, y / 7, { n: 8, sy: .55 }); }
    for (let i = 0; i < 4; i++) { const a = i * 1.7 + .4, d = 1.5; b.tube([[Math.cos(a) * d, 5.9, Math.sin(a) * d], [Math.cos(a) * d * .9, 4.2, Math.sin(a) * d * .95], [Math.cos(a) * d * .75, 2.9 + i * .3, Math.sin(a) * d * .8]], .025, leaf(0x3a5a2a, .4), { seg: 3, n: 6 }); }
    for (let i = 0; i < 7; i++) frond(b, 0, .5, 0, i / 7 * TAU, 1.8, 1.0, leaf(i & 1 ? 0x4a9a44 : 0x3f8840, .45), { rise: .55, droop: .7, n: 4 });
  },
};
const cache = new Map();
/* ground clutter: three crossed cards from the atlas */
export function clutterGeo(kind, hex) {
  const k = 'cl' + kind + hex; let g = cache.get(k); if (g) return g;
  const b = new MB(0x2a2a2a, 0), tile = { grass: 4, weed: 5, dry: 6, fern: 7 }[kind] || 4, h = kind === 'fern' ? .6 : kind === 'dry' ? .55 : .5, w = kind === 'fern' ? .95 : .75;
  for (let i = 0; i < 3; i++) { const a = i * 1.05 + .3; card(b, [0, h * .94, 0], [Math.cos(a) * w, 0, Math.sin(a) * w], [0, h, 0], [0, 1, 0], tile, leaf(hex, .45)); }
  g = b.build().parts[0].geo; cache.set(k, g); return g;
}
export function treeGeo(type) { let g = cache.get(type); if (!g) { const b = new MB(0x2a2a2a, 3); (TREES[type] || TREES.oak)(b); g = b.build().parts[0].geo; cache.set(type, g); } return g; }

/* boulder: displaced sphere chiselled flat by random planes */
function boulder(b, r, x, y, z, sx, sy, sz, ry, shade) {
  const g = ICO[1].clone(), p = g.attributes.position, cuts = [], s = r() * 20;
  for (let i = 0; i < 9; i++) { const a = r() * TAU, e = r.range(-.5, 1); cuts.push([Math.cos(a) * Math.sqrt(1 - e * e), e, Math.sin(a) * Math.sqrt(1 - e * e), r.range(.62, .86)]); }
  for (let i = 0; i < p.count; i++) {
    let X = p.getX(i), Y = p.getY(i), Z = p.getZ(i); const k = 1 + .16 * Math.sin(3.1 * X + s) * Math.cos(2.7 * Z - s) + .1 * Math.sin(5.3 * Y + s * 1.7);
    X *= k; Y *= k; Z *= k;
    for (const c of cuts) { const d = X * c[0] + Y * c[1] + Z * c[2] - c[3]; if (d > 0) { X -= c[0] * d; Y -= c[1] * d; Z -= c[2] * d; } }
    p.setXYZ(i, X, Y, Z);
  }
  g.computeVertexNormals(); b._add(g, [shade, 0, 0, 0, 0, .95], x, y, z, sx, sy, sz, { ry }); grade(b, .62, 1.12, .1);
}
export function rockGeo(v) {
  const k = 'rock' + v; let g = cache.get(k); if (g) return g;
  const r = mkRng(v * 131 + 7), b = new MB(0x2a2a2a, 2.4);
  boulder(b, r, 0, .42, 0, r.range(1.0, 1.25), r.range(.6, .85), r.range(.85, 1.1), r() * 3, 0xd8d8d8);
  boulder(b, r, r.range(.7, 1.0), .22, r.range(.3, .7), .58, .42, .5, r() * 3, 0xc4c4c4);
  if (v !== 1) boulder(b, r, -r.range(.6, .95), .18, -r.range(.2, .7), .45, .32, .52, r() * 3, 0xcccccc);
  if (v === 2) boulder(b, r, .1, .95, -.15, .55, .42, .5, r() * 3, 0xd0d0d0);
  g = b.build().parts[0].geo; cache.set(k, g); return g;
}

export { civModel, pileModel } from './models_civ.js';

export function chuteModel() {
  let m = cache.get('chute'); if (m) return m;
  const b = new MB(0x3a3a3a, 0), n = 12, R = 3.3;
  for (let i = 0; i < n; i++) {
    const a0 = i / n * TAU, a1 = (i + 1) / n * TAU, am = (a0 + a1) / 2, st = [];
    for (let j = 0; j <= 5; j++) { const t = j / 5, r = R * Math.sin(t * HP * .98 + .03), y = 6.4 + Math.cos(t * HP) * 2.3, bulge = 1 + .07 * Math.sin(t * Math.PI); st.push([[Math.cos(a0) * r, y, Math.sin(a0) * r], [Math.cos(am) * r * bulge, y + .1 * Math.sin(t * Math.PI), Math.sin(am) * r * bulge], [Math.cos(a1) * r, y, Math.sin(a1) * r]]); }
    const pos = []; for (let j = 0; j < 5; j++) for (let k = 0; k < 2; k++) { const p = st[j][k], q = st[j][k + 1], r2 = st[j + 1][k + 1], t2 = st[j + 1][k]; pos.push(...p, ...r2, ...q, ...p, ...t2, ...r2, ...p, ...q, ...r2, ...p, ...r2, ...t2); }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.computeVertexNormals(); b._add(g, i % 3 === 0 ? 't' : [i & 1 ? 0x8a9070 : 0x7c8466, 0, 0, 0, 0, .85], 0, 0, 0, 1, 1, 1);
    b.tube([[Math.cos(a0) * R, 6.42, Math.sin(a0) * R], [Math.cos(a0) * R * .5, 3.4, Math.sin(a0) * R * .5], [Math.cos(a0) * .25, 1.0, Math.sin(a0) * .25]], .014, 0xd8d8d0, { seg: 3, n: 4 });
  }
  b.cyl(.12, .5, 0, .85, 0, 'm', { seg: 6 });
  m = b.build(); cache.set('chute', m); return m;
}

/* burnt-out vehicle wreck: gutted hull, dislodged turret with a drooping gun tube, a thrown wheel, torn plates on scorched ground */
export function scrapPile() {
  let m = cache.get('scrap'); if (m) return m;
  const b = new MB(0x242220, 1.3), r = mkRng(77), CHAR = 0x3d3833, SOOT = 0x1f1d1b, ASH = 0x77726a, RST = 0x8c4f2b, RST2 = 0x5f3b27, K = 0x0a0908, M = { metal: .4, rough: .85 }, o = [];
  for (let i = 0; i < 11; i++) { const a = i / 11 * TAU, q = 1.36 + .22 * Math.sin(i * 2.7) + .1 * Math.cos(i * 4.1); o.push([Math.cos(a) * q, Math.sin(a) * q * .94]); }
  b.extUp(o, .025, 0, 0, 0, 0x151312, { bevel: 0, rough: 1 }); b.cyl(.6, .02, .75, .03, .7, ASH, { seg: 7, rough: 1 }); b.cyl(.4, .02, -.85, .03, -.75, 0x4a4641, { seg: 6, rough: 1 });
  /* hull tub sagging to one side, roof gone so the black interior shows */
  const HZ = .1, hull = (fn) => { const q = b.box; b.box = (w, h, d, x, y, z, c, oo = {}) => q.call(b, w, h, d, x * Math.cos(HZ) - y * Math.sin(HZ) - .15, x * Math.sin(HZ) + y * Math.cos(HZ) + .06, z - .1, c, { rz: HZ, bevel: 0, ...oo }); fn(); delete b.box; };
  b.ext([[-1.1, .2], [.8, .2], [1.15, .42], [.82, .66], [-1.1, .66]], 1.2, -.15, .06, -.1, CHAR, { bevel: 0, rz: HZ, ...M });
  hull(() => {
    b.box(.98, .02, 1.5, 0, .665, -.22, K); b.box(1.2, .02, .3, 0, .668, -1.0, RST2, M); b.box(.5, .2, .4, .12, .7, -.6, SOOT, { ry: .3, ...M }); b.box(.3, .26, .05, -.25, .74, .2, RST2, { rx: .5, ...M });
    b.box(.07, .3, .9, .6, .8, -.2, CHAR, { rz: HZ - .55, ...M }); b.box(.9, .22, .05, .05, .76, .52, RST, { rx: -.5, ...M }); b.box(.5, .02, .3, -.2, .5, .86, RST, { rx: -.63, ...M });
  });
  for (const [x, z, c] of [[.5, -.7, RST2], [.5, .45, RST], [-.82, -.6, RST2], [-.82, .55, SOOT]]) b.cyl(.25, .13, x, x > 0 ? .34 : .22, z, c, { rz: HP + HZ, seg: 7, ...M });
  b.box(.05, .1, 1.9, -.86, .03, -.1, SOOT, { bevel: 0, ry: .06 });
  /* turret blown half off the ring, gun tube drooping to the ground */
  b.cyl(.56, .3, .5, .78, .3, CHAR, { seg: 8, rt: .7, rz: -.42, rx: .12, ...M }); b.cyl(.17, .03, .57, .94, .32, K, { seg: 6, rz: -.42, rx: .12 }); b.box(.24, .03, .24, .45, 1.02, .08, RST2, { rz: .5, rx: -.5, bevel: 0, ...M });
  b.tube([[.62, .72, .7], [.8, .62, 1.05], [.92, .3, 1.3], [1.0, .07, 1.62]], .065, SOOT, { seg: 5, n: 6, metal: .6, rough: .6 }); b.cyl(.085, .2, 1.01, .08, 1.6, RST, { rx: 1.3, ry: .25, seg: 6, ...M });
  /* thrown road wheel with what is left of its tyre */
  b.torus(.3, .12, -1.05, .16, .95, 0x121110, { rx: HP - .3, ry: .5, seg: 8, rough: 1 }); b.cyl(.2, .12, -1.05, .17, .95, RST, { rx: -.3, ry: .5, seg: 7, ...M });
  /* torn, curled plates */
  const strip = (x, y, z, L, w, tw, col, ry, rz) => { const st = []; for (let k = 0; k <= 3; k++) { const a = tw * k / 3, c = Math.cos(a), s = Math.sin(a), up = Math.sin(k / 3 * 2.4) * L * .24; st.push({ at: (k / 3 - .5) * L, pts: [[-w / 2 * c, up - w / 2 * s], [w / 2 * c, up + w / 2 * s], [w / 2 * c - .03 * s, up + w / 2 * s + .03 * c], [-w / 2 * c - .03 * s, up - w / 2 * s + .03 * c]] }); } b.loft(st, x, y, z, col, { ry, rz, crease: .4, ...M }); };
  strip(-.5, .1, -1.15, 1.2, .5, 1.1, RST2, .5, 0); strip(1.1, .1, -.55, 1.1, .45, -1.3, RST, -1.3, .1); strip(-1.2, .16, .1, .8, .34, .9, CHAR, 1.5, .3);
  for (let i = 0; i < 6; i++) { const a = i / 6 * TAU + r() * .5, q = r.range(1.0, 1.4); b.box(r.range(.14, .36), r.range(.03, .1), r.range(.12, .3), Math.cos(a) * q, r.range(.04, .08), Math.sin(a) * q, [CHAR, RST2, SOOT, RST][i % 4], { ry: r() * 3, rx: r.range(-.35, .35), rz: r.range(-.35, .35), bevel: 0, ...M }); }
  b.meta.h = 1.1; m = b.build(); cache.set('scrap', m); return m;
}

/* off-map support aircraft used by generals powers */
export function planeModel(kind) {
  let m = cache.get('pl' + kind); if (m) return m;
  const b = new MB(0x3a3a3a, 0), G = kind === 'bomber' ? 0x6a7076 : 0x8a9096, D = kind === 'bomber' ? 0x4a4e52 : 0x5a5e62;
  const F = (z, w, h, cy = 0) => ({ at: z, pts: S.sup(w, h, 2.5, cy, 0, 14) }), fin = (o, w = .14) => b.loft([{ at: -w, pts: o }, { at: w, pts: o }], 0, 0, 0, G, { axis: 'x' });
  if (kind === 'bomber') {
    b.loft([F(-13.6, .4, .7, .5), F(-11, 1.5, 2.0, .25), F(-6, 2.3, 2.6), F(6, 2.3, 2.6), F(9.6, 2.2, 2.4), F(11.7, 1.5, 1.6, -.15), F(12.7, .4, .5, -.3)], 0, 0, 0, G, { crease: 1.3 });
    b.loft([{ at: 9.6, pts: S.rr(1.7, .5, .2, .98) }, { at: 11.3, pts: S.rr(1.3, .4, .15, .55) }], 0, 0, 0, 'g'); b.rbox(1.0, .3, 3.4, 0, -1.25, 1, D, { r: .1 });
    b.sym(s => {
      b.wing({ x: s * .9, y: 1.0, z: 4.0, c: 6.4, t: .1 }, { x: s * 17.5, y: 1.35, z: -5.0, c: 2.0, t: .08 }, G); b.lathe([[.05, -1.6], [.22, -1.0], [.22, 1.0], [.05, 1.6]], s * 17.2, 1.2, -5.6, G, { seg: 8 });
      for (const k of [.33, .64]) {
        const x = s * 17.5 * k, z = 4.0 - 9.0 * k - .6;
        b.rbox(.16, .9, 2.4, x, .45 + k * .3, z - .2, G, { r: .05 });
        for (const d of [-.55, .55]) { b.lathe([[.3, -1.5], [.46, -1.0], [.5, .6], [.44, 1.35], [.36, 1.5]], x + d, -.05 + k * .3, z + .5, D, { seg: 10 }); b.cyl(.34, .04, x + d, -.05 + k * .3, z + 1.98, 'k', { rx: HP, seg: 10 }); }
      }
      b.wing({ x: s * .3, y: .55, z: -10.0, c: 3.4, t: .08 }, { x: s * 6.6, y: .6, z: -12.6, c: 1.4, t: .07 }, G);
    });
    fin([[-13.4, .9], [-9.2, .9], [-12.2, 6.6], [-13.8, 6.6]]);
    b.rbox(.6, .04, 2.2, 0, 1.31, 6, 't', { r: .01 }); b.sym(s => b.rbox(1.6, .03, 1.2, s * 8, 1.3, -.9, 't', { r: .01 }));
  } else {
    b.loft([F(-10.6, .5, .8, 1.9), F(-7.4, 2.2, 2.4, 1.1), F(-3.4, 3.6, 3.8, .1), F(6, 3.6, 3.8, 0), F(8.2, 3.2, 3.3, -.15), F(9.7, 1.8, 1.8, -.55), F(10.3, .4, .5, -.75)], 0, 0, 0, G, { crease: 1.3 });
    b.loft([{ at: 7.9, pts: S.rr(2.7, .7, .25, 1.05) }, { at: 9.1, pts: S.rr(2.0, .5, .2, .45) }], 0, 0, 0, 'g'); b.lathe([[.001, 0], [.5, .25], [.62, .8]], 0, -.75, 10.2, 'k', { seg: 8 });
    b.sym(s => {
      b.wing({ x: s * 1.0, y: 1.9, z: 3.0, c: 4.4, t: .15 }, { x: s * 15.2, y: 2.15, z: 1.5, c: 1.9, t: .12 }, G);
      for (const x of [4.7, 9.3]) {
        b.lathe([[.22, -2.0], [.6, -1.3], [.7, .5], [.52, 1.7], [.3, 2.05]], s * x, 1.55, 2.2, D, { seg: 10 }); b.lathe([[.3, 0], [.2, .3], [.001, .5]], s * x, 1.55, 4.25, 'k', { seg: 8 });
        for (let i = 0; i < 4; i++) b.box(.16, 3.5, .05, s * x, 1.55, 4.36, [0x202224, 0, 0, .3, 0, .5], { rz: i * HP / 2 + (x > 5 ? .4 : 0) });
      }
      b.wing({ x: s * .4, y: 2.3, z: -7.4, c: 3.2, t: .1 }, { x: s * 6.4, y: 2.35, z: -9.0, c: 1.5, t: .09 }, G);
      b.loft([{ at: -3.2, pts: S.sup(1.0, 1.5, 2.4, -1.25, s * 1.75, 10) }, { at: 2.6, pts: S.sup(1.0, 1.5, 2.4, -1.25, s * 1.75, 10) }], 0, 0, 0, G, { crease: 1.3 });
      b.rbox(1.8, .03, 1.2, s * 8, 2.36, 1.2, 't', { r: .01 });
    });
    fin([[-10.7, 2.1], [-6.0, 2.1], [-9.2, 8.0], [-10.9, 8.0]], .16); b.rbox(.8, .04, 2.4, 0, 1.93, -1, 't', { r: .01 });
  }
  m = b.build(); cache.set('pl' + kind, m); return m;
}
