import * as THREE from 'three';
import { mergeGeometries, toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { sstep, lerp, HP } from './util.js';
import { skinTex } from './skins.js';
import { surfMaps, SURF, SURF_SCALE } from './surfaces.js';

/* colours registered here get a painted surface sheet wherever a model uses them */
const SREG = new Map();
export const surf = (hexes, name) => { for (const h of [].concat(hexes)) SREG.set(h, SURF[name]); };
export const surfLike = (to, from) => { if (SREG.has(from) && !SREG.has(to)) SREG.set(to, SREG.get(from)); };

/* surface tokens: [hex, team, camo, metal, emissive, rough] */
const TOK = {
  p: [0xffffff, 0, 1, .15, 0, .62], d: null, t: [0xffffff, 1, 0, .2, 0, .5],
  m: [0x34383c, 0, 0, .85, 0, .34], s: [0x8a9097, 0, 0, .9, 0, .3], k: [0x141516, 0, 0, 0, 0, .88],
  g: [0x182a36, 0, 0, .9, 0, .08], c: [0x9c9a94, 0, 0, 0, 0, .7], w: [0xe4e6e8, 0, 0, .1, 0, .55],
};
const _c = new THREE.Color(), _m = new THREE.Matrix4(), _q = new THREE.Quaternion(), _e = new THREE.Euler(), _v = new THREE.Vector3(), _s = new THREE.Vector3();
const strip = g => { const n = g.index ? g.toNonIndexed() : g; n.deleteAttribute("uv"); return n; };
const G_BOX = strip(new THREE.BoxGeometry(1, 1, 1));
/* box with a one-segment chamfer on every edge; the chamfer faces are flagged so they can carry edge wear */
const chCache = new Map();
function chamferBox(w, h, d, c) {
  const k = [w, h, d, c].map(v => v.toFixed(3)).join(); let g = chCache.get(k); if (g) return g;
  const hw = w / 2, hh = h / 2, hd = d / 2, pos = [], ed = [], S = [-1, 1];
  const X = (a, b, e) => [a * hw, b * (hh - c), e * (hd - c)], Y = (a, b, e) => [a * (hw - c), b * hh, e * (hd - c)], Z = (a, b, e) => [a * (hw - c), b * (hh - c), e * hd];
  const tri = (p, q, r, f) => { const ux = q[0] - p[0], uy = q[1] - p[1], uz = q[2] - p[2], vx = r[0] - p[0], vy = r[1] - p[1], vz = r[2] - p[2], out = (uy * vz - uz * vy) * (p[0] + q[0] + r[0]) + (uz * vx - ux * vz) * (p[1] + q[1] + r[1]) + (ux * vy - uy * vx) * (p[2] + q[2] + r[2]); (out < 0 ? [p, r, q] : [p, q, r]).forEach(v => { pos.push(v[0], v[1], v[2]); ed.push(f); }); };
  const quad = (p, q, r, t, f) => { tri(p, q, r, f); tri(p, r, t, f); };
  for (const a of S) { quad(X(a, -1, -1), X(a, 1, -1), X(a, 1, 1), X(a, -1, 1), 0); quad(Y(-1, a, -1), Y(1, a, -1), Y(1, a, 1), Y(-1, a, 1), 0); quad(Z(-1, -1, a), Z(1, -1, a), Z(1, 1, a), Z(-1, 1, a), 0); }
  for (const a of S) for (const b of S) { quad(X(a, b, -1), X(a, b, 1), Y(a, b, 1), Y(a, b, -1), 1); quad(X(a, -1, b), X(a, 1, b), Z(a, 1, b), Z(a, -1, b), 1); quad(Y(-1, a, b), Y(1, a, b), Z(1, a, b), Z(-1, a, b), 1); for (const e of S) tri(X(a, b, e), Y(a, b, e), Z(a, b, e), 1); }
  g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('aEdge', new THREE.Float32BufferAttribute(ed, 1)); g.computeVertexNormals(); chCache.set(k, g); return g;
}
const cylCache = new Map(), sphCache = new Map(), rbCache = new Map();

export class MB {
  constructor(dark = 0x2e3236, grime = 1.1) { this.parts = new Map(); this.info = {}; this.dark = dark; this.grime = grime; this.meta = {}; this.part('body'); }
  part(name, pivot = [0, 0, 0], parent = null) { if (!this.parts.has(name)) { this.parts.set(name, []); this.info[name] = { pivot, parent }; } this.cur = name; return this; }
  _add(geo, col, x, y, z, sx, sy, sz, o = {}) {
    const g = geo.clone();
    const ed = g.attributes.aEdge ? g.attributes.aEdge.array : null; if (ed) g.deleteAttribute('aEdge');
    _e.set(o.rx || 0, o.ry || 0, o.rz || 0, 'YXZ'); _q.setFromEuler(_e);
    _m.compose(_v.set(x, y, z), _q, _s.set(sx, sy, sz)); g.applyMatrix4(_m);
    let t = typeof col === 'string' ? (col === 'd' ? [this.dark, 0, 0, .2, 0, .7] : col === 'p' && this.pov ? [this.pov, 0, 0, .15, 0, .62] : TOK[col]) : Array.isArray(col) ? col : [col, 0, 0, o.metal ?? .05, o.emis ?? 0, o.rough ?? .78];
    if (o.rough != null || o.metal != null || o.emis != null) t = [t[0], t[1], t[2], o.metal ?? t[3], o.emis ?? t[4], o.rough ?? t[5]];
    const pos = g.attributes.position, n = pos.count, c = new Float32Array(n * 3), m = new Float32Array(n * 4), r = new Float32Array(n);
    _c.setHex(t[0]);
    for (let i = 0; i < n; i++) {
      const ao = t[4] ? 1 : lerp(.62, 1, sstep(-.1, this.grime, pos.getY(i)));
      const ew = ed && ed[i] ? 1.2 : 1;
      c[i * 3] = Math.min(1, _c.r * ao * ew); c[i * 3 + 1] = Math.min(1, _c.g * ao * ew); c[i * 3 + 2] = Math.min(1, _c.b * ao * ew);
      m[i * 4] = t[1]; m[i * 4 + 1] = t[2]; m[i * 4 + 2] = t[3]; m[i * 4 + 3] = t[4]; r[i] = ew > 1 ? t[5] * .72 : t[5];
    }
    const pv = this.info[this.cur].pivot; if (pv[0] || pv[1] || pv[2]) g.translate(-pv[0], -pv[1], -pv[2]);
    g.setAttribute('color', new THREE.BufferAttribute(c, 3)); g.setAttribute('aMat', new THREE.BufferAttribute(m, 4)); g.setAttribute('aRough', new THREE.BufferAttribute(r, 1));
    /* uv is only meaningful on pieces painted from the skin atlas (o.uv); everything else carries -1 */
    if (!o.uv || !g.attributes.uv) {
      const sid = o.surf != null ? (typeof o.surf === 'string' ? SURF[o.surf] : o.surf === false ? -1 : o.surf) : t[4] > 0 ? -1 : t[6] != null ? t[6] : typeof col === 'string' ? (col === 'p' || col === 't' ? 0 : col === 'c' ? 2 : -1) : Array.isArray(col) ? (t[2] > .5 ? 0 : -1) : SREG.has(col) ? SREG.get(col) : -1;
      const uv = new Float32Array(n * 2).fill(-1), sv = Number.isFinite(sid) ? sid : -1; for (let i = 0; i < n; i++) uv[i * 2 + 1] = sv; g.setAttribute('uv', new THREE.BufferAttribute(uv, 2));
    }
    this.parts.get(this.cur).push(g); return this;
  }
  box(w, h, d, x, y, z, col, o) {
    const aw = Math.abs(w), ah = Math.abs(h), ad = Math.abs(d), mn = Math.min(aw, ah, ad), bv = o && o.bevel != null ? o.bevel : mn >= .1 && Math.max(aw, ah, ad) >= .25 ? Math.min(.16, Math.max(.018, mn * .13)) : 0;
    return bv > 0 && bv < mn * .45 ? this._add(chamferBox(aw, ah, ad, bv), col, x, y, z, 1, 1, 1, o) : this._add(G_BOX, col, x, y, z, w, h, d, o);
  }
  rbox(w, h, d, x, y, z, col, o = {}) {
    const rad = o.r ?? Math.min(w, h, d) * .22, k = [w, h, d, rad].map(v => v.toFixed(2)).join();
    let g = rbCache.get(k); if (!g) { g = strip(new RoundedBoxGeometry(w, h, d, 2, rad)); rbCache.set(k, g); }
    return this._add(g, col, x, y, z, 1, 1, 1, o);
  }
  cyl(r, h, x, y, z, col, o = {}) {
    const rt = o.rt ?? 1, seg = o.seg || 12, k = rt + '_' + seg;
    let g = cylCache.get(k); if (!g) { g = strip(new THREE.CylinderGeometry(.5 * rt, .5, 1, seg)); cylCache.set(k, g); }
    return this._add(g, col, x, y, z, r * 2, h, r * 2, o);
  }
  sph(r, x, y, z, col, o = {}) {
    const k = (o.half ? 'h' : 'f') + (o.seg || 12);
    let g = sphCache.get(k); if (!g) { g = strip(new THREE.SphereGeometry(.5, o.seg || 12, o.half ? 5 : 8, 0, Math.PI * 2, 0, o.half ? HP : Math.PI)); sphCache.set(k, g); }
    return this._add(g, col, x, y, z, r * 2 * (o.sx || 1), r * 2 * (o.sy || 1), r * 2 * (o.sz || 1), o);
  }
  /* side profile [[z,y]...] extruded across the X axis */
  ext(profile, width, x, y, z, col, o = {}) {
    const b = o.bevel ?? Math.min(.08, width * .1), sh = new THREE.Shape();
    profile.forEach((p, i) => (i ? sh.lineTo(p[0], p[1]) : sh.moveTo(p[0], p[1])));
    const g = new THREE.ExtrudeGeometry(sh, { depth: Math.max(.01, width - 2 * b), bevelEnabled: b > 0, bevelThickness: b, bevelSize: b, bevelOffset: -b, bevelSegments: 2, curveSegments: 6 });
    g.rotateY(-HP); g.translate(width / 2 - b, 0, 0);
    return this._add(toCreasedNormals(strip(g), o.crease ?? .75), col, x, y, z, 1, 1, 1, o);
  }
  /* plan outline [[x,z]...] extruded upward */
  extUp(outline, height, x, y, z, col, o = {}) {
    const b = o.bevel ?? Math.min(.08, height * .15), sh = new THREE.Shape();
    outline.forEach((p, i) => (i ? sh.lineTo(p[0], -p[1]) : sh.moveTo(p[0], -p[1])));
    const g = new THREE.ExtrudeGeometry(sh, { depth: Math.max(.01, height - 2 * b), bevelEnabled: b > 0, bevelThickness: b, bevelSize: b, bevelOffset: -b, bevelSegments: 2 });
    g.rotateX(-HP); g.translate(0, b, 0);
    return this._add(toCreasedNormals(strip(g), o.crease ?? .75), col, x, y, z, 1, 1, 1, o);
  }
  /* Skin stretched through cross-sections. Each station is { at, pts }: `at` is the position along the axis and
     `pts` a closed outline of [u, v] points, the same count in every station.
     axis 'z': [u,v] = [x,y] · axis 'x': [u,v] = [z,y] · axis 'y': [u,v] = [x,z]. o.warp(x, y, z) -> [x, y, z] bends every point. */
  loft(st, x, y, z, col, o = {}) {
    const ax = o.axis || 'z', n = st[0].pts.length, pos = [];
    const P0 = (s, i) => { const q = s.pts[i % n]; return ax === 'z' ? [q[0], q[1], s.at] : ax === 'x' ? [s.at, q[1], q[0]] : [q[0], s.at, q[1]]; }, P = o.warp ? (s, i) => o.warp(...P0(s, i)) : P0;
    const tri = (a, b, c) => pos.push(a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]);
    for (let k = 0; k < st.length - 1; k++) for (let i = 0; i < n; i++) { const a = P(st[k], i), b = P(st[k], i + 1), c = P(st[k + 1], i + 1), d = P(st[k + 1], i); tri(a, b, c); tri(a, c, d); }
    if (!o.open) [st[0], st[st.length - 1]].forEach((s, e) => {
      let cu = 0, cv = 0; for (const q of s.pts) { cu += q[0] / n; cv += q[1] / n; }
      const c = P({ at: s.at, pts: [[cu, cv]] }, 0); for (let i = 0; i < n; i++) e ? tri(c, P(s, i), P(s, i + 1)) : tri(c, P(s, i + 1), P(s, i));
    });
    let vol = 0; for (let i = 0; i < pos.length; i += 9) vol += pos[i] * (pos[i + 4] * pos[i + 8] - pos[i + 5] * pos[i + 7]) - pos[i + 1] * (pos[i + 3] * pos[i + 8] - pos[i + 5] * pos[i + 6]) + pos[i + 2] * (pos[i + 3] * pos[i + 7] - pos[i + 4] * pos[i + 6]);
    if (vol < 0) for (let i = 0; i < pos.length; i += 9) for (let k = 0; k < 3; k++) { const t = pos[i + 3 + k]; pos[i + 3 + k] = pos[i + 6 + k]; pos[i + 6 + k] = t; }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
    return this._add(toCreasedNormals(g, o.crease ?? .7), col, x, y, z, 1, 1, 1, o);
  }
  /* Profile [[radius, t]...] spun around an axis ('z' forward by default). */
  lathe(profile, x, y, z, col, o = {}) {
    let g = new THREE.LatheGeometry(profile.map(q => new THREE.Vector2(Math.max(q[0], 1e-4), q[1])), o.seg || 16); g.deleteAttribute('uv');
    const ax = o.axis || 'z'; if (ax === 'z') g.rotateX(HP); else if (ax === 'x') g.rotateZ(-HP);
    return this._add(toCreasedNormals(g, o.crease ?? .6), col, x, y, z, 1, 1, 1, o);
  }
  /* Tapered airfoil between a root and a tip, each { x, y, z, c, t }: z is the leading edge, c the chord (toward -z), t the thickness ratio. */
  wing(root, tip, col, o = {}) {
    const m = o.m || 7, sec = w => {
      const up = [], dn = [], t = w.t ?? .09;
      for (let i = 0; i <= m; i++) { const xc = (1 - Math.cos(Math.PI * i / m)) / 2, yt = 5 * t * (.2969 * Math.sqrt(xc) - .126 * xc - .3516 * xc * xc + .2843 * xc ** 3 - .1015 * xc ** 4) * w.c; up.push([w.z - xc * w.c, w.y + yt]); if (i && i < m) dn.push([w.z - xc * w.c, w.y - yt]); }
      return { at: w.x, pts: up.concat(dn.reverse()) };
    };
    return this.loft([sec(root), sec(tip)], 0, 0, 0, col, { axis: 'x', crease: 1.0, ...o });
  }
  /* Round tube through points [[x,y,z]...]. */
  tube(pts, r, col, o = {}) {
    const g = new THREE.TubeGeometry(new THREE.CatmullRomCurve3(pts.map(q => new THREE.Vector3(q[0], q[1], q[2])), false, 'catmullrom', o.tension ?? .5), o.n || pts.length * 4, r, o.seg || 6, false);
    return this._add(strip(g), col, 0, 0, 0, 1, 1, 1, o);
  }
  /* Closed belt of a given thickness following a side outline [[z,y]...], extruded across X. Used for tracks. */
  band(outline, thick, width, x, col, o = {}) {
    const cz = outline.reduce((a, q) => a + q[0], 0) / outline.length, cy = outline.reduce((a, q) => a + q[1], 0) / outline.length;
    const sh = new THREE.Shape(), hole = new THREE.Path();
    outline.forEach((q, i) => (i ? sh.lineTo(q[0], q[1]) : sh.moveTo(q[0], q[1])));
    outline.forEach((q, i) => { const dz = q[0] - cz, dy = q[1] - cy, L = Math.hypot(dz, dy) || 1, k = (L - thick) / L; i ? hole.lineTo(cz + dz * k, cy + dy * k) : hole.moveTo(cz + dz * k, cy + dy * k); });
    sh.holes.push(hole);
    const g = new THREE.ExtrudeGeometry(sh, { depth: width, bevelEnabled: false, curveSegments: 4 }); g.rotateY(-HP); g.translate(width / 2, 0, 0);
    return this._add(toCreasedNormals(strip(g), .5), col, x, 0, 0, 1, 1, 1, o);
  }
  torus(R, r, x, y, z, col, o = {}) { return this._add(strip(new THREE.TorusGeometry(R, r, 6, o.seg || 14)), col, x, y, z, 1, 1, 1, o); }
  /* mirrored pair across X */
  sym(fn) { fn(1); fn(-1); return this; }
  build() {
    const out = { parts: [], meta: this.meta };
    for (const [name, list] of this.parts) { if (!list.length) continue; const geo = mergeGeometries(list, false); geo.computeBoundingSphere(); out.parts.push({ name, geo, ...this.info[name] }); }
    return out;
  }
}

/* cross-section outlines for loft(), all counter-clockwise */
export const S = {
  /* rounded rectangle w×h centred on (cx, cy); `seg` points per corner */
  rr(w, h, r = .1, cy = 0, cx = 0, seg = 3) {
    const out = [], hw = w / 2, hh = h / 2; r = Math.min(r, hw, hh);
    for (const [sx, sy, a0] of [[1, -1, -HP], [1, 1, 0], [-1, 1, HP], [-1, -1, Math.PI]]) for (let i = 0; i <= seg; i++) { const a = a0 + HP * i / seg; out.push([cx + sx * (hw - r) + Math.cos(a) * r, cy + sy * (hh - r) + Math.sin(a) * r]); }
    return out;
  },
  /* superellipse: e = 2 is an ellipse, larger is boxier */
  sup(w, h, e = 2.5, cy = 0, cx = 0, n = 16) {
    const out = []; for (let i = 0; i < n; i++) { const a = Math.PI * 2 * i / n, c = Math.cos(a), s = Math.sin(a); out.push([cx + Math.sign(c) * Math.abs(c) ** (2 / e) * w / 2, cy + Math.sign(s) * Math.abs(s) ** (2 / e) * h / 2]); }
    return out;
  },
  /* left-right symmetric outline from its right half, listed bottom to top: [[halfWidth, y]...] */
  mirror(half) { return half.concat(half.slice().reverse().map(q => [-q[0], q[1]])); },
  lerp(a, b, t) { return a.map((q, i) => [q[0] + (b[i][0] - q[0]) * t, q[1] + (b[i][1] - q[1]) * t]); },
};

const NOISE = `
float h31(vec3 p){p=fract(p*.3183099+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
float vn3(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);
 return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fb3(vec3 p){return vn3(p)*.6+vn3(p*2.1+3.)*.28+vn3(p*4.3+7.)*.12;}`;

/* Foliage atlas, 2×2 tiles: broadleaf clump, conifer bough, palm frond, sparse small leaves. Drawn once, near-neutral so vertex colour sets the species tint. */
let _leaf;
export function leafTex() {
  if (_leaf) return _leaf;
  const cv = document.createElement('canvas'); cv.width = 1024; cv.height = 512; const g = cv.getContext('2d'); let sd = 7;
  const R = () => (sd = (sd * 16807) % 2147483647) / 2147483647, shade = (lo = 52) => `hsl(${70 + R() * 45},${14 + R() * 14}%,${lo + R() * (96 - lo)}%)`;
  const lf = (x, y, a, l, w, lo) => { g.save(); g.translate(x, y); g.rotate(a); g.fillStyle = shade(lo); g.beginPath(); g.moveTo(-l, 0); g.quadraticCurveTo(0, -w, l, 0); g.quadraticCurveTo(0, w, -l, 0); g.fill(); g.strokeStyle = 'rgba(40,50,30,.3)'; g.lineWidth = 1; g.beginPath(); g.moveTo(-l, 0); g.lineTo(l, 0); g.stroke(); g.restore(); };
  for (let i = 0; i < 330; i++) { const a = R() * 6.283, d = Math.pow(R(), .62) * 104; lf(128 + Math.cos(a) * d, 128 + Math.sin(a) * d * .94, R() * 6.283, 13 + R() * 9, 7 + R() * 4, i < 130 ? 34 : 54); }
  const twig = (x0, y0, a, L, k) => { const n = Math.floor(L / 3); for (let i = 0; i < n; i++) { const t = i / n, x = x0 + Math.cos(a) * L * t, y = y0 + Math.sin(a) * L * t; for (const s of [-1, 1]) { const na = a + s * (.7 + R() * .35), nl = (8 + R() * 6) * (1 - t * .4) * k; g.strokeStyle = shade(44); g.beginPath(); g.moveTo(x, y); g.lineTo(x + Math.cos(na) * nl, y + Math.sin(na) * nl); g.stroke(); } } };
  g.lineWidth = 2.6; g.lineCap = 'round'; twig(262, 128, 0, 236, 1.25);
  for (let i = 0; i < 10; i++) { const t = .05 + i * .09, L = (1 - t) * 96 + 12; for (const s of [-1, 1]) twig(262 + 236 * t, 128, s * (.6 + R() * .22), L, .95); }
  for (let i = 0; i < 80; i++) { const t = i / 80, x = 8 + t * 240, L = 112 * Math.sin(Math.PI * (t * .86 + .1)), an = 1.2 - t * .55; for (const s of [-1, 1]) { g.fillStyle = shade(50); g.beginPath(); g.moveTo(x - 2.2, 384); g.lineTo(x + 2.2, 384); g.lineTo(x + Math.cos(an) * L, 384 + s * Math.sin(an) * L); g.fill(); } }
  g.strokeStyle = 'hsl(80,20%,62%)'; g.lineWidth = 4; g.beginPath(); g.moveTo(4, 384); g.lineTo(250, 384); g.stroke();
  g.strokeStyle = 'rgb(120,104,84)'; g.lineWidth = 1.6; for (let i = 0; i < 9; i++) { const a = i * .7 + R(); g.beginPath(); g.moveTo(384, 384); g.quadraticCurveTo(384 + Math.cos(a + .4) * 50, 384 + Math.sin(a + .4) * 50, 384 + Math.cos(a) * 104, 384 + Math.sin(a) * 104); g.stroke(); }
  for (let i = 0; i < 210; i++) { const a = R() * 6.283, d = (.1 + .9 * Math.sqrt(R())) * 106; lf(384 + Math.cos(a) * d, 384 + Math.sin(a) * d, R() * 6.283, 9 + R() * 5, 6 + R() * 3, i < 70 ? 40 : 58); }
  /* ground clutter tiles: grass tuft, flowering weeds, dry brush, fern */
  const blade = (x0, y0, x1, y1, w, col) => { g.fillStyle = col; g.beginPath(); g.moveTo(x0 - w, y0); g.quadraticCurveTo(x0 + (x1 - x0) * .15, y0 + (y1 - y0) * .6, x1, y1); g.quadraticCurveTo(x0 + (x1 - x0) * .3, y0 + (y1 - y0) * .5, x0 + w, y0); g.fill(); };
  for (let i = 0; i < 46; i++) { const x = 640 + (R() - .5) * 90; blade(x, 254, x + (R() - .5) * 150, 254 - 90 - R() * 150, 3.5 + R() * 2.5, shade(i < 16 ? 36 : 54)); }
  for (let i = 0; i < 30; i++) { const x = 896 + (R() - .5) * 80, tx = x + (R() - .5) * 150, ty = 254 - 80 - R() * 150; blade(x, 254, tx, ty, 2.2 + R() * 1.5, shade(48)); if (i % 2) { g.fillStyle = i % 4 === 1 ? 'hsl(52,80%,78%)' : 'hsl(0,0%,96%)'; g.beginPath(); g.arc(tx, ty, 5 + R() * 4, 0, 6.3); g.fill(); } else lf(tx, ty, R() * 6.3, 10, 5, 56); }
  g.lineCap = 'round'; const bush = (x, y, a, L, w, d) => { const x1 = x + Math.cos(a) * L, y1 = y + Math.sin(a) * L; g.strokeStyle = `hsl(${40 + R() * 25},${12 + R() * 10}%,${58 + R() * 30}%)`; g.lineWidth = w; g.beginPath(); g.moveTo(x, y); g.lineTo(x1, y1); g.stroke(); if (d > 0) { const n = 2 + (R() > .5 ? 1 : 0); for (let i = 0; i < n; i++) bush(x1, y1, a + (R() - .5) * 1.5, L * (.55 + R() * .25), Math.max(1.4, w * .65), d - 1); } else if (R() > .4) lf(x1, y1, R() * 6.3, 7, 4, 60); };
  for (let i = 0; i < 7; i++) bush(640 + (R() - .5) * 30, 510, -HP + (i - 3) * .3 + (R() - .5) * .2, 62 + R() * 26, 4.5, 3);
  for (let i = 0; i < 9; i++) { const a = -HP + (i - 4) * .33, L = 170 + R() * 60, n = 26; for (let j = 2; j < n; j++) { const t = j / n, bx = 896 + Math.cos(a) * L * t * (1 - t * .12), by = 510 + Math.sin(a) * L * t + t * t * 40 * Math.abs(Math.cos(a)), ll = 34 * Math.sin(Math.PI * (t * .9 + .08)); for (const sdn of [-1, 1]) { const na = a + sdn * 1.25; g.fillStyle = shade(46); g.beginPath(); g.moveTo(bx - 2.5, by); g.lineTo(bx + 2.5, by); g.lineTo(bx + Math.cos(na) * ll, by + Math.sin(na) * ll); g.fill(); } } }
  _leaf = new THREE.CanvasTexture(cv); _leaf.colorSpace = THREE.SRGBColorSpace; _leaf.anisotropy = 4; _leaf.needsUpdate = true; return _leaf;
}
/* shadow-pass material that cuts leaf cards out the same way */
export function leafDepthMat() {
  const m = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking });
  m.onBeforeCompile = s => {
    s.uniforms.tLeaf = { value: leafTex() };
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nattribute vec4 aMat;varying vec4 vMat;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvMat=aMat;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nuniform sampler2D tLeaf;varying vec4 vMat;').replace('#include <alphatest_fragment>', 'if(vMat.z>.5&&texture2D(tLeaf,vMat.xy).a<.3)discard;\n#include <alphatest_fragment>');
  };
  m.customProgramCacheKey = () => 'leafdepth'; return m;
}

export const fowU = { fowTex: { value: null }, uFowS: { value: 1 / 512 }, uTime: { value: 0 } };

/* faction paint patterns: uCamoS carries the pattern number in its tens */
const CAMO = `
vec3 camoAt(vec3 o){float pat=floor(uCamoS/10.),k=uCamoS-pat*10.;
if(pat<.5)return mix(uA,mix(uB,uC,smoothstep(.55,.7,fb3(o*k*1.6+31.))),.5*smoothstep(.42,.6,fb3(o*k+11.)));
if(pat<1.5){vec3 q=floor(o*7.+.013)/7.;float a=fb3(q*k*1.5+11.),b=fb3(q*k*2.1+31.);vec3 c=mix(uA,uB,step(.5,a));return mix(c,uC,step(.55,b));}
if(pat<2.5){float w=fb3(o*.5+5.)*3.2,b=sin(o.z*1.55+o.x*.75+o.y*.9+w*2.);return mix(uA,uB,smoothstep(.12,.2,b));}
if(pat<3.5){float a=fb3(o*k*1.73+80.),b=fb3(o*k*1.9+77.);vec3 c=mix(uA,uC,smoothstep(.52,.54,b));return mix(c,uB,smoothstep(.5,.52,a));}
if(pat<4.5){float a=fb3(o*k*1.3+11.);vec3 c=mix(uA,uB,smoothstep(.47,.5,a));return mix(c,uC,smoothstep(.57,.6,fb3(o*k*2.4+31.)));}
vec3 q=floor(o*vec3(1.1,1.7,.8)+.31);float a=h31(q+3.);vec3 c=a<.45?uA:a<.72?uB:uC;return mix(c,uB,.75*smoothstep(.55,.72,fb3(o*2.6+9.)));}
`;
/* One PBR material for every model: vertex colours carry albedo, aMat carries team / camo / metal / emissive masks. */
export function makeMat({ paint = [0x808080, 0x606060, 0x404040], team = 0xffffff, camoS = .55, pat = 0, tint = 0xffffff, wind = false, build = false, side = THREE.FrontSide, dust = 0x8a7a62, dusty = .5, tri = null } = {}) {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: .7, metalness: .1, side });
  const u = m.userData.u = {
    uA: { value: new THREE.Color(paint[0]) }, uB: { value: new THREE.Color(paint[1]) }, uC: { value: new THREE.Color(paint[2]) }, uTeam: { value: new THREE.Color(team) },
    uCamoS: { value: camoS + pat * 10 }, uTint: { value: new THREE.Color(tint) }, uBuild: { value: 1e4 }, uFlash: { value: 0 }, uDust: { value: new THREE.Color(dust) }, uDusty: { value: wind ? 0 : dusty },
  };
  if (wind) u.tLeaf = { value: leafTex() }; else { const sm = surfMaps(); Object.assign(u, { tSkin: { value: skinTex() }, tSurfA: { value: sm.a }, tSurfN: { value: sm.n }, uSurfS: { value: SURF_SCALE } }); }
  /* tri: photo texture projected along the three object axes, { a, n, mean, on, scale, amt } */
  if (tri) Object.assign(u, { tTriA: { value: tri.a }, tTriN: { value: tri.n }, uTriOn: tri.on, uTriS: { value: tri.scale || .3 }, uTriAmt: { value: tri.amt ?? 1 }, uTriK: { value: new THREE.Vector3(1 / Math.max(.05, tri.mean.r), 1 / Math.max(.05, tri.mean.g), 1 / Math.max(.05, tri.mean.b)) } });
  m.onBeforeCompile = s => {
    Object.assign(s.uniforms, u, fowU);
    s.vertexShader = s.vertexShader
      .replace('#include <common>', '#include <common>\nattribute vec4 aMat;attribute float aRough;varying vec4 vMat;varying float vRough;varying vec3 vObj;varying vec3 vON;varying vec2 vFow;varying vec2 vSk;varying float vSf;uniform float uFowS;uniform float uTime;')
      .replace('#include <begin_vertex>', `#include <begin_vertex>
vMat=aMat;vRough=aRough;vObj=position;vON=normal;vSk=uv;vSf=uv.x<-.5?uv.y:-1.;
${wind ? 'float sw=aMat.w*(sin(uTime*1.7+position.x*3.+instanceMatrix[3].x*.7)+sin(uTime*2.3+instanceMatrix[3].z*.9)*.6);transformed.x+=sw*.12;transformed.z+=sw*.08;' : ''}
vec4 fwp=vec4(transformed,1.0);
#ifdef USE_INSTANCING
fwp=instanceMatrix*fwp;
#endif
fwp=modelMatrix*fwp;vFow=fwp.xz*uFowS+0.5;`);
    s.fragmentShader = s.fragmentShader
      .replace('#include <common>', '#include <common>\nuniform sampler2D fowTex;uniform vec3 uA,uB,uC,uTeam,uTint,uDust;uniform float uCamoS,uBuild,uFlash,uDusty;varying vec4 vMat;varying float vRough;varying vec3 vObj;varying vec3 vON;varying vec2 vFow;varying vec2 vSk;varying float vSf;float gWr,gDu,gTm=0.,gSr=.5;vec3 gTn=vec3(0.);' + (wind ? 'uniform sampler2D tLeaf;' : `uniform sampler2D tSkin;uniform mediump sampler2DArray tSurfA,tSurfN;uniform float uSurfS[${SURF_SCALE.length}];uniform mat3 normalMatrix;`) + (tri ? 'uniform sampler2D tTriA,tTriN;uniform float uTriOn,uTriS,uTriAmt;uniform vec3 uTriK;' : '') + NOISE + CAMO)
      .replace('#include <color_fragment>', `#include <color_fragment>
${build ? 'if(vObj.y>uBuild)discard;' : ''}
vec3 camo=camoAt(vObj);
vec3 tn=mix(vec3(1.),camo,vMat.y);tn=mix(tn,uTeam,vMat.x);
vec3 skc=vec3(1.);
${wind ? '' : 'if(vSk.x>-.5){vec4 s4=texture2D(tSkin,vSk);if(s4.g-max(s4.r,s4.b)>.3)discard;float tk=clamp(min(s4.r,s4.b)-s4.g,0.,1.);skc=mix(max((s4.rgb-tk*vec3(1.,0.,1.))/max(1.-tk,.05),0.),uTeam*1.15,tk);}'}
${wind ? 'bool card=vMat.z>.5;if(card){vec4 lf=texture2D(tLeaf,vMat.xy);if(lf.a<.3)discard;diffuseColor.rgb*=lf.rgb;tn=vec3(1.);}' : ''}
float wr=vn3(vObj*7.)*.5+vn3(vObj*23.)*.5;gWr=wr;
float soft=1.-max(vMat.z,vMat.w);
float streak=vn3(vec3(vObj.x*9.,vObj.y*1.3,vObj.z*9.));
vec3 base=diffuseColor.rgb*tn*skc*uTint*(.84+.3*wr)*(1.-.22*soft*smoothstep(.55,.9,streak)*vMat.y);
${tri ? `{vec3 tp=vObj*uTriS,ta=abs(vON);float tl=ta.x+ta.y+ta.z;ta=tl>1e-5?ta/tl:vec3(0.,1.,0.);vec3 bw=pow(ta,vec3(4.));bw/=max(bw.x+bw.y+bw.z,1e-9);
vec3 tc=texture2D(tTriA,tp.zy).rgb*bw.x+texture2D(tTriA,tp.xz).rgb*bw.y+texture2D(tTriA,tp.xy).rgb*bw.z;
vec4 nx=texture2D(tTriN,tp.zy),ny=texture2D(tTriN,tp.xz),nzz=texture2D(tTriN,tp.xy);
gTm=uTriOn*uTriAmt*(1.-vMat.x)*(1.-vMat.z)*step(vMat.w,.01)*step(vSf,-.5);base*=mix(vec3(1.),tc*uTriK,gTm);
gTn=vec3(bw.x*vec3(0.,nx.y*2.-1.,nx.x*2.-1.)+bw.y*vec3(ny.x*2.-1.,0.,ny.y*2.-1.)+bw.z*vec3(nzz.x*2.-1.,nzz.y*2.-1.,0.));}` : ''}
${wind ? '' : `if(vSf>-.5){float L=floor(vSf+.5);vec3 an=abs(vON);float al=an.x+an.y+an.z;an=al>1e-5?an/al:vec3(0.,1.,0.);vec3 bw=pow(an,vec3(6.));bw/=max(bw.x+bw.y+bw.z,1e-9);vec3 tp=vObj*uSurfS[int(L)];bool sx=an.x>an.z;vec2 ty=sx?tp.zx:tp.xz;
vec4 sc=texture(tSurfA,vec3(tp.zy,L))*bw.x+texture(tSurfA,vec3(ty,L))*bw.y+texture(tSurfA,vec3(tp.xy,L))*bw.z;
vec3 n1=texture(tSurfN,vec3(tp.zy,L)).xyz,n2=texture(tSurfN,vec3(ty,L)).xyz,n3=texture(tSurfN,vec3(tp.xy,L)).xyz;
base=mix(sc.rgb*uTint*(.84+.3*wr),base*sc.rgb*2.19,sc.a);gSr=n1.z*bw.x+n2.z*bw.y+n3.z*bw.z;gTm=1.;
vec2 q2=n2.xy*2.-1.;gTn=bw.x*vec3(0.,n1.y*2.-1.,n1.x*2.-1.)+bw.y*(sx?vec3(q2.y,0.,q2.x):vec3(q2.x,0.,q2.y))+bw.z*vec3(n3.x*2.-1.,n3.y*2.-1.,0.);}`}
vec3 wnrm=normalize((vec4(normalize(vNormal),0.)*viewMatrix).xyz);
float du=uDusty*soft*clamp(smoothstep(1.5,.1,vObj.y)*.75+max(wnrm.y,0.)*.35,0.,1.)*smoothstep(.25,.75,fb3(vObj*2.3+5.));gDu=du;
${wind ? 'if(!card&&vMat.w<.001)base*=.7+.55*vn3(vec3(vObj.x*16.,vObj.y*1.6,vObj.z*16.));' : ''}
${wind ? '' : 'float lm=dot(base,vec3(.3,.59,.11));base=mix(vec3(lm),base,mix(.8,1.,max(vMat.x,step(.01,vMat.w))));'}
diffuseColor.rgb=mix(base,uDust*(.8+.3*wr),du*.7);`)
      .replace('#include <roughnessmap_fragment>', '#include <roughnessmap_fragment>\nroughnessFactor=clamp(mix(vRough+(gWr-.5)*.22+(gSr-.5)*.5,.95,gDu*.8),.08,1.);')
      .replace('#include <normal_fragment_maps>', `#include <normal_fragment_maps>
{float bat=clamp(1.-length(fwidth(vObj))*22.,0.,1.);float bh=(vn3(vObj*14.)*.65+vn3(vObj*33.)*.35)*bat;vec3 dpx=dFdx(-vViewPosition),dpy=dFdy(-vViewPosition);float hx=dFdx(bh),hy=dFdy(bh);
vec3 r1=cross(dpy,normal),r2=cross(normal,dpx);float det=dot(dpx,r1);vec3 gr=sign(det)*(hx*r1+hy*r2);
normal=normalize(abs(det)*normal-gr*.012*(1.-vMat.z*.6)*step(vMat.w,.01)*smoothstep(.1,.3,vRough));}${wind ? '' : 'normal=normalize(normal+normalMatrix*gTn*gTm*.8);'}`)
      .replace('#include <metalnessmap_fragment>', '#include <metalnessmap_fragment>\nmetalnessFactor=' + (wind ? '0.' : 'vMat.z') + ';')
      .replace('#include <emissivemap_fragment>', `#include <emissivemap_fragment>\ntotalEmissiveRadiance+=diffuseColor.rgb*${wind ? '0.' : 'vMat.w'}*3.5+vec3(1.,.85,.6)*uFlash;`)
      .replace('#include <dithering_fragment>', '#include <dithering_fragment>\ngl_FragColor.rgb=min(gl_FragColor.rgb,vec3(30.))*mix(.12,1.,texture2D(fowTex,vFow).r);');
  };
  m.customProgramCacheKey = () => 'fl6' + (wind ? 'w' : '') + (build ? 'b' : '') + (tri ? 't' : '') + side;
  return m;
}

export function assemble(model, mat, shadows = true) {
  const root = new THREE.Group(), by = {};
  for (const p of model.parts) {
    const mesh = new THREE.Mesh(p.geo, mat); mesh.castShadow = shadows; mesh.receiveShadow = true; by[p.name] = mesh; mesh.userData.pivot = p.pivot; if (p.name === 'slung') mesh.visible = false;
  }
  for (const p of model.parts) {
    const mesh = by[p.name], par = p.parent && by[p.parent], pp = par ? par.userData.pivot : [0, 0, 0];
    mesh.position.set(p.pivot[0] - pp[0], p.pivot[1] - pp[1], p.pivot[2] - pp[2]); (par || root).add(mesh);
  }
  root.userData.parts = by; root.userData.meta = model.meta;
  return root;
}
