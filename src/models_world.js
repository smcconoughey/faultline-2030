import * as THREE from 'three';
import { MB, S } from './kit.js';
import { HP, TAU, mkRng } from './util.js';
import { TREES } from './trees.js';

export const leaf = (hex, sway) => [hex, 0, 0, 0, sway, .9];
const BARK = 0x5a4632;
const ICO = [1, 2, 0].map(d => { const g = new THREE.IcosahedronGeometry(1, d); g.deleteAttribute('uv'); g.deleteAttribute('normal'); return g; });
export const last = b => b.parts.get(b.cur).at(-1);
const ring = (y, r, cx = 0, cz = 0, n = 7, e = 2) => ({ at: y, pts: S.sup(r * 2, r * 2, e, cz, cx, n) });
/* multiply the vertex colours of the last piece: darker underneath, lighter on top, with a little mottling */
function grade(b, lo, hi, mot = .12) {
  const g = last(b), c = g.attributes.color, n = g.attributes.normal, p = g.attributes.position;
  for (let i = 0; i < c.count; i++) { const k = (lo + (hi - lo) * (n.getY(i) * .5 + .5)) * (1 + mot * Math.sin(p.getX(i) * 9.1 + p.getY(i) * 7.3 + p.getZ(i) * 8.7)); c.setXYZ(i, c.getX(i) * k, c.getY(i) * k, c.getZ(i) * k); }
}
/* irregular foliage mass with soft outward normals */
export function lump(b, x, y, z, r, col, o = {}) {
  const g = ICO[o.det ?? 0].clone(), p = g.attributes.position, s = o.seed ?? x * 3.1 + y * 5.7 + z * 7.3, amp = o.amp ?? .3, nr = new Float32Array(p.count * 3);
  for (let i = 0; i < p.count; i++) {
    const X = p.getX(i), Y = p.getY(i), Z = p.getZ(i), n = Math.sin(2.3 * X + s) * .5 + Math.sin(2.9 * Y + 1.7 * s) * Math.cos(2.1 * Z + s * .6) * .5 + Math.sin(5.1 * (X + Y) + s) * Math.sin(4.7 * Z - s) * .35, k = 1 + n * amp;
    p.setXYZ(i, X * k, Y * k, Z * k); nr[i * 3] = X; nr[i * 3 + 1] = Y * 1.3 + .25; nr[i * 3 + 2] = Z;
  }
  g.setAttribute('normal', new THREE.BufferAttribute(nr, 3)); g.normalizeNormals();
  b._add(g, col, x, y, z, r * (o.sx ?? 1), r * (o.sy ?? 1), r * (o.sz ?? 1), o); grade(b, o.lo ?? .5, o.hi ?? 1.18);
}
/* tapered limb between two points */
export function limb(b, a, c, r0, r1, col, seg = 5) {
  const d = new THREE.Vector3(c[0] - a[0], c[1] - a[1], c[2] - a[2]), L = d.length(); let g = new THREE.CylinderGeometry(r1, r0, L, seg, 1, false); g.deleteAttribute('uv'); g = g.toNonIndexed();
  g.translate(0, L / 2, 0); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize())); b._add(g, col, a[0], a[1], a[2], 1, 1, 1);
}
/* atlas tiles, 4 x 4 (leafTex in kit.js): 0 leaves, 1 conifer bough, 2 palm frond, 3 loose leaves, 4 grass, 5 weeds, 6 dry brush, 7 fern,
   8 willow strand, 9 big leaves, 10 paddle leaf, 11 needle puff, 12 fine foliage, 13 flowers, 14 crop, 15 small leaves */
export const TILE = i => { const c = ((i & 7) < 4 ? 0 : 2) + i % 2, r = ((i & 3) >> 1) + (i > 7 ? 2 : 0); return [c * .25 + .003, 1 - r * .25 - .248, c * .25 + .247, 1 - r * .25 - .002]; };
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
export const nz = v => { const l = Math.hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; }, crs = (a, c) => [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]];
export function trunk(b, st, col, n = 7) { b.loft(st.map(q => ring(q[0], q[1], q[2] || 0, q[3] || 0, n)), 0, 0, 0, col, { axis: 'y', crease: 1.2 }); grade(b, .8, 1.05, .16); }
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
  /* sage-green cargo canopy: ribbed gores over a doughnut crown pulled down to the vent, a skirt band, lines to one riser */
  const b = new MB(0x3a3a3a, 0), n = 18, R = 3.3, C = [[.24, 7.62], [1.1, 8.3], [2.1, 8.62], [3.02, 8.12], [3.3, 7.25], [3.12, 6.55], [3.0, 6.3]], SG = [[0x8b9680, 0, 0, 0, 0, .85], [0x7b8671, 0, 0, 0, 0, .85], [0x66705c, 0, 0, 0, 0, .85]], out = [[], [], []];
  for (let i = 0; i < n; i++) for (let k = 0; k < 2; k++) for (let j = 0; j < 6; j++) {
    const at = (kk, jj) => { const a = (i + kk / 2) / n * TAU, q = C[jj], f = kk === 1 ? 1.03 : .965; return [Math.cos(a) * q[0] * f, q[1] + (kk === 1 ? .07 : -.03) * (jj > 0 && jj < 5), Math.sin(a) * q[0] * f]; }, p = at(k, j), q = at(k + 1, j), u = at(k + 1, j + 1), v = at(k, j + 1);
    out[j === 5 ? 2 : k].push(...p, ...u, ...q, ...p, ...v, ...u, ...p, ...q, ...u, ...p, ...u, ...v);
  }
  out.forEach((q, i) => { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(q, 3)); g.computeVertexNormals(); b._add(g, SG[i], 0, 0, 0, 1, 1, 1); });
  for (let i = 0; i < n; i += 1.5) { const a = i / n * TAU; b.tube([[Math.cos(a) * R * .9, 6.32, Math.sin(a) * R * .9], [Math.cos(a) * .06, 2.3, Math.sin(a) * .06]], .014, 0xd8d8d0, { seg: 3, n: 1 }); }
  b.cyl(.035, 1.3, 0, 1.7, 0, 0xc9c6b4, { seg: 4 }); for (const x of [-1, 1]) for (const z of [-1, 1]) b.tube([[0, 1.1, 0], [x * .38, .62, z * .38]], .018, 0xc9c6b4, { seg: 3, n: 1 }); b.rbox(.5, .26, .36, 0, .98, 0, 't', { r: .05 });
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
