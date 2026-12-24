import * as THREE from 'three';
import { S as K } from '../kit.js';
import { HP, PI, TAU } from '../util.js';
import { G, rod, bar, lamp, GL, WARM, CONC2 } from '../models_bld.js';

/* pieces shared by the Russian, Korean and Chinese buildings */

/* like b.at, for things standing on roofs: no ground grime at their feet */
export const hi = (b, x, y, z, r, fn) => { const g = b.grime; b.grime = -.09; b.at(x, y, z, r, fn); b.grime = g; };
/* triangles from a flat list of coordinates; `soft(x, y, z)` may give the normals */
export function raw(b, pos, col, o = {}, nrm = null) {
  if (!pos.length) return; const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
  if (nrm) g.setAttribute('normal', new THREE.Float32BufferAttribute(nrm, 3)); else g.computeVertexNormals(); b._add(g, col, 0, 0, 0, 1, 1, 1, o);
}
/* block with sloping walls: w × d at the foot, pulled in by ix, iz on every side at height h (negative flares out) */
export function batter(b, w, d, h, ix, iz, x, y, z, col, o = {}) { b.loft([{ at: 0, pts: K.rr(w, d, o.r ?? .07, 0, 0, 1) }, { at: h, pts: K.rr(w - ix * 2, d - iz * 2, o.r ?? .07, 0, 0, 1) }], x, y, z, col, { axis: 'y', crease: .3, rough: .93, ...o }); }
/* buttress standing on a wall plane z = 0: sticks out `f` at the foot, `t` at the top, wall leaning back by `lean` over h */
export const fin = (b, w, h, f, t, x, col, lean = 0, o = {}) => b.ext([[-.3, 0], [f, 0], [f - lean * .15, h * .15], [t - lean * .9, h * .9], [t - lean - .1, h], [-lean - .3, h]], w, x, 0, 0, col, { bevel: .03, rough: .93, ...o });
/* polyline with a triangular section, for tile ribs and ridges; `up` is the raised side */
export function crest(b, pts, w, h, col, o = {}) {
  const out = [], q = pts.map((p, i) => { const a = pts[Math.max(0, i - 1)], c = pts[Math.min(pts.length - 1, i + 1)], dx = c[0] - a[0], dz = c[2] - a[2], L = Math.hypot(dx, dz) || 1; return [[p[0] - dz / L * w / 2, p[1], p[2] + dx / L * w / 2], [p[0], p[1] + h, p[2]], [p[0] + dz / L * w / 2, p[1], p[2] - dx / L * w / 2]]; });
  const quad = (A, B, C, D) => out.push(...A, ...B, ...C, ...A, ...C, ...D);
  for (let i = 0; i < q.length - 1; i++) { quad(q[i][0], q[i + 1][0], q[i + 1][1], q[i][1]); quad(q[i][1], q[i + 1][1], q[i + 1][2], q[i][2]); }
  raw(b, out, col, o);
}
/* hipped tile roof with hollow slopes and lifted corners. Eave at y = 0, w along x, d along z, ridge length rl at height h */
export function hipRoof(b, w, d, h, rl, col, o = {}) {
  const N = 6, n = 7, lift = o.lift ?? .4, hx = t => w / 2 + (rl / 2 - w / 2) * t, hz = t => d / 2 * (1 - t) + .05 * t, top = t => h * (.52 * t + .48 * t * t);
  const at = (x, t, z) => { const u = Math.min(1, Math.abs(x) / hx(t)), v = Math.min(1, Math.abs(z) / hz(t)); return [x, top(t) + lift * (1 - t) ** 2 * (Math.min(u, v) ** 3) * Math.max(u, v) ** 4, z]; };
  const ring = t => { const p = [], X = hx(t), Z = hz(t); for (const [ax, az, bx, bz] of [[-1, 1, 1, 1], [1, 1, 1, -1], [1, -1, -1, -1], [-1, -1, -1, 1]]) for (let i = 0; i < n; i++) { const k = i / n; p.push([(ax + (bx - ax) * k) * X, (az + (bz - az) * k) * Z]); } return p; };
  const st = []; for (let i = 0; i <= N; i++) st.push({ at: i / N, pts: ring(i / N) }); const tk = o.thick ?? .16;
  b.loft([{ at: -1, pts: ring(0).map(q => [q[0] * .97, q[1] * .97]) }, ...st], 0, 0, 0, col, { axis: 'y', crease: .45, rough: o.rough ?? .5, metal: .1, warp: (x, t, z) => { if (t < 0) { const p = at(x, 0, z); p[1] -= tk; return p; } return at(x, t, z); } });
  /* ribs of round tiles down every slope */
  const rc = o.rib ?? col, step = o.step ?? .36, S = [0, .25, .5, .75, 1], run = (f, lim) => { const p = []; for (const s of S) p.push(f(s * lim)); crest(b, p, .15, .075, rc, { rough: o.rough ?? .5 }); };
  if (o.ribs !== 0) {
    for (let x = -w / 2 + step / 2; x < w / 2; x += step) { const lim = Math.min(.98, (w / 2 - Math.abs(x)) / ((w - rl) / 2)); if (lim > .06) for (const s of [-1, 1]) run(t => { const p = at(x, t, s * hz(t)); p[1] += .01; return p; }, lim); }
    for (let z = -d / 2 + step / 2; z < d / 2; z += step) { const lim = Math.min(.98, 1 - Math.abs(z) / (d / 2)); if (lim > .06) for (const s of [-1, 1]) run(t => { const p = at(s * hx(t), t, z); p[1] += .01; return p; }, lim); }
  }
  /* ridge and hips, with upswept ends */
  const c = o.ridge ?? col; b.box(rl + .3, .26, .2, 0, h + .1, 0, c, { rough: .6 });
  for (const s of [-1, 1]) { b.ext([[-.1, 0], [.18, 0], [.3, .42], [.2, .46], [.02, .22], [-.1, .2]], .2, s * (rl / 2 + .12), h - .02, 0, c, { ry: s * HP, bevel: .02 }); for (const u of [-1, 1]) { const p = []; for (let i = 0; i <= 6; i++) { const t = 1 - i / 6, q = at(s * hx(t), t, u * hz(t)); q[1] += .02; p.push(q); } const e = p[6]; p.push([e[0] * 1.02, e[1] + .16, e[2] * 1.02]); crest(b, p, .24, .2, c, { rough: .6 }); if (o.glow) crest(b, p.map(q => [q[0], q[1] + .18, q[2]]), .09, .07, o.glow); } }
  if (o.glow) b.box(rl + .1, .06, .07, 0, h + .25, 0, o.glow, { bevel: 0 });
}
/* value noise on a plane, 0..1 */
const h2 = (x, z) => { const s = Math.sin(x * 127.1 + z * 311.7) * 43758.5453; return s - Math.floor(s); };
export function vn(x, z) { const i = Math.floor(x), j = Math.floor(z), f = x - i, g = z - j, u = f * f * (3 - 2 * f), v = g * g * (3 - 2 * g); return (h2(i, j) * (1 - u) + h2(i + 1, j) * u) * (1 - v) + (h2(i, j + 1) * (1 - u) + h2(i + 1, j + 1) * u) * v; }
export const smooth = (a, c, x) => { const t = Math.min(1, Math.max(0, (x - a) / (c - a))); return t * t * (3 - 2 * t); };
/* hillside over a rectangle: hf(x, z) is the height above the slab. Steep faces turn to rock, flat ones to turf */
export function hill(b, x0, z0, x1, z1, hf, o = {}) {
  const st = o.st ?? .42, nx = Math.round((x1 - x0) / st), nz = Math.round((z1 - z0) / st), P = [], cut = o.cut, put = [[], [], []], nr = [[], [], []];
  const H = (x, z) => { const h = hf(x, z); return h <= 0 ? -.05 : h + (vn(x * 1.9 + 7, z * 1.9) - .5) * (o.rug ?? .5) * Math.min(1, h); };
  for (let j = 0; j <= nz; j++) for (let i = 0; i <= nx; i++) { const e = i && j && i < nx && j < nz ? .3 : 0, x = x0 + (i + (h2(i, j) - .5) * e) * (x1 - x0) / nx, z = z0 + (j + (h2(j + 9, i) - .5) * e) * (z1 - z0) / nz; P.push([x, H(x, z), z]); }
  const nm = p => { const e = .3, dx = H(p[0] + e, p[2]) - H(p[0] - e, p[2]), dz = H(p[0], p[2] + e) - H(p[0], p[2] - e), L = Math.hypot(dx, 2 * e, dz); return [-dx / L, 2 * e / L, -dz / L]; };
  const tri = (p, q, r) => {
    if (Math.max(p[1], q[1], r[1]) <= 0) return; const cx = (p[0] + q[0] + r[0]) / 3, cz = (p[2] + q[2] + r[2]) / 3; if (cut && cut(cx, cz, (p[1] + q[1] + r[1]) / 3)) return;
    const ux = q[0] - p[0], uy = q[1] - p[1], uz = q[2] - p[2], vx = r[0] - p[0], vy = r[1] - p[1], vz = r[2] - p[2], X = uy * vz - uz * vy, Y = uz * vx - ux * vz, Z = ux * vy - uy * vx, ny = Y / Math.hypot(X, Y, Z), n = ny + (vn(cx * 1.3, cz * 1.3 + 40) - .5) * .3;
    const k = n > .8 ? 2 : n > .62 ? 1 : 0; put[k].push(...p, ...q, ...r); const L = Math.hypot(X, Y, Z), f = [X / L, Y / L, Z / L]; for (const v of [p, q, r]) { const m = k ? nm(v) : f; nr[k].push(...(m[0] * f[0] + m[1] * f[1] + m[2] * f[2] > .6 ? m : f)); }
  };
  for (let j = 0; j < nz; j++) for (let i = 0; i < nx; i++) { const a = P[j * (nx + 1) + i], c = P[j * (nx + 1) + i + 1], d = P[(j + 1) * (nx + 1) + i], e = P[(j + 1) * (nx + 1) + i + 1]; if ((i + j) % 2) { tri(a, d, c); tri(c, d, e); } else { tri(a, d, e); tri(a, e, c); } }
  const cl = o.cols ?? [0x7d7466, 0x86714a, 0x66703c]; b.at(0, G, 0, 0, () => put.forEach((p, k) => raw(b, p, cl[k], { rough: 1, surf: false }, nr[k])));
}
export function boulder(b, x, y, z, r, col = 0x7d7466) { b.sph(r, x, y + r * .35, z, col, { sy: .7, sx: 1 + .3 * Math.sin(x * 9), seg: 6, ry: x * 3 + z, rough: 1 }); }
/* small dark mountain pine */
export function pine(b, x, y, z, h = 1.5, col = 0x37492c) { b.cyl(h * .05, h * .4, x, y + h * .2, z, 0x4e3b28, { seg: 5 }); for (let i = 0; i < 3; i++) b.cyl(h * (.3 - i * .075), h * .42, x + Math.sin(i * 2 + x) * .03, y + h * (.42 + i * .22), z, col, { seg: 7, rt: .08, rough: 1, ry: i + x }); }
/* missile standing on y = 0: r radius, L length, o.nose shape, o.bands [[y, h, colour]...], o.fins count */
export function missile(b, r, L, col, o = {}) {
  const n = o.nose ?? 3.2; b.lathe([[r * .72, 0], [r * .8, r * .5], [r, r * .8], [r, L - r * n], [r * .86, L - r * n * .62], [r * .5, L - r * n * .25], [r * .12, L - r * .12], [.001, L]], 0, 0, 0, col, { axis: 'y', seg: o.seg ?? 16, rough: .45, metal: .15, crease: .5 });
  for (const [y, h, c] of o.bands || []) b.cyl(r + .012, h, 0, y, 0, c, { seg: o.seg ?? 16, rough: .5 });
  const f = o.fins ?? 4; for (let k = 0; k < f; k++) b.at(0, 0, 0, k * TAU / f + (o.fa ?? .78), () => b.ext([[0, 0], [r * 1.1, 0], [r * 1.1, r * .8], [0, r * 2.6]], .06, 0, r * .3, r * .7, o.fc ?? 'd', { bevel: .012 }));
}
/* heavy four-axle carrier, nose at +z, bed top at y = 1.05 */
export function carrier(b, L = 4.6, col = 'p', o = {}) {
  const w = o.w ?? 1.5, n = o.axles ?? 4, z0 = -L / 2 + .5, z1 = L / 2 - .62; b.box(w * .62, .26, L - .2, 0, .66, 0, 'd');
  for (let i = 0; i < n; i++) { const z = z0 + (z1 - z0) * (n === 4 ? [0, .28, .7, .98][i] : i / (n - 1)); for (const s of [-1, 1]) { b.lathe([[.16, -.15], [.34, -.15], [.38, -.09], [.38, .09], [.34, .15], [.16, .15]], s * (w / 2 - .12), .38, z, 'k', { axis: 'x', seg: 10, rough: .95 }); b.cyl(.2, .2, s * (w / 2 - .1), .38, z, 'd', { rz: HP, seg: 6 }); } }
  for (const s of [-1, 1]) b.box(.2, .14, L - .5, s * (w / 2 - .1), .84, -.05, col); b.box(w, .16, L - 1.3, 0, .95, -.55, col);
  b.loft([{ at: L / 2 - 1.15, pts: K.rr(w, .98, .1, 1.24, 0, 2) }, { at: L / 2 - .3, pts: K.rr(w, .98, .1, 1.24, 0, 2) }, { at: L / 2, pts: K.rr(w * .94, .7, .1, 1.08, 0, 2) }], 0, 0, 0, col, { crease: .4 });
  b.box(w * .84, .34, .04, 0, 1.5, L / 2 - .22, GL, { rx: -.4 }); for (const s of [-1, 1]) { b.box(.03, .3, .42, s * (w / 2 + .005), 1.44, L / 2 - .62, GL); b.box(.18, .12, .05, s * w * .34, .86, L / 2 + .005, lamp(0xfff0c8)); } b.box(w * 1.0, .16, .14, 0, .62, L / 2 - .04, 'd');
}
/* rows of windows on a wall plane z = 0: cols × rows, frames cw × ch, pitch px, py */
export function grid(b, cols, rows, px, py, y0, w, h, o = {}) {
  for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) { if (o.skip && o.skip(i, j)) continue; const x = (i - (cols - 1) / 2) * px, y = y0 + j * py, k = (i * 7 + j * 5 + (o.seed || 0)) % 11; b.box(w + .1, h + .1, .06, x, y, .015, o.frame ?? 'd', { bevel: 0 }); b.box(w, h, .05, x, y, .035, k < (o.lit ?? 4) ? o.glow ?? WARM : GL, { bevel: 0 }); if (o.mull) b.box(.035, h, .055, x, y, .04, o.frame ?? 'd', { bevel: 0 }); if (o.sill) b.box(w + .16, .05, .14, x, y - h / 2 - .06, .05, o.sill, { bevel: 0 }); }
}
/* pipeline through points, with collars at every joint */
export function pipe(b, pts, r, col, o = {}) { for (let i = 1; i < pts.length; i++) rod(b, pts[i - 1], pts[i], r, col, o.seg ?? 8); for (let i = 1; i < pts.length - 1; i++) b.sph(r * 1.12, ...pts[i], col, { seg: 8 }); if (o.ring) for (let i = 1; i < pts.length; i++) { const a = pts[i - 1], c = pts[i], L = Math.hypot(c[0] - a[0], c[1] - a[1], c[2] - a[2]), n = Math.floor(L / o.ring); for (let k = 1; k <= n; k++) { const t = k / (n + 1), p = a.map((v, j) => v + (c[j] - v) * t), e = .05 / L; rod(b, p, p.map((v, j) => v + (c[j] - a[j]) * e), r * 1.22, o.ringCol ?? 'd', o.seg ?? 8); } } }
/* the four aircraft stands of an airfield, where the simulation parks its jets */
export const PADS = [[-.6, -5.76], [2.3, -1.92], [-.6, 1.92], [2.3, 5.76]];
/* concrete tank obstacle */
export const tooth = (b, x, z, r = .5, h = .95, col = CONC2, y = G) => b.cyl(r, h, x, y + h / 2, z, col, { seg: 4, rt: .3, ry: PI / 4, rough: .95 });
/* concrete tunnel mouth facing +z, w × h clear, lined L deep, blast doors swung open by `open` radians (0 shut) */
export function portal(b, w, h, L, o = {}) {
  const c = o.col ?? 0x9a9484, W = w + (o.jamb ?? 1.3), H = h + (o.head ?? .9), T = o.t ?? .7, n = 12, r = w / 2, sp = h - r * .7, a = []; for (let i = 0; i <= n; i++) { const q = PI * i / n; a.push([Math.cos(q) * r, sp + Math.sin(q) * r * .7]); }
  b.at(0, 0, 0, HP, () => b.ext([[-W / 2, 0], [-r, 0], ...a.slice().reverse(), [r, 0], [W / 2, 0], [W / 2 - .12, H], [-W / 2 + .12, H]], T, 0, 0, 0, c, { bevel: .04, rough: .95, crease: .5 }));
  b.box(W + .3, .26, T + .3, 0, H + .1, 0, o.cap ?? c, { rough: .95 });
  /* dark lining with a string of lamps, floor */
  const p = [[r - .02, 0], ...a.map(q => [q[0] * .99, q[1] - .01]), [-r + .02, 0]], tri = []; for (let i = 0; i < p.length - 1; i++) { const [x0, y0] = p[i], [x1, y1] = p[i + 1]; tri.push(x0, y0, 0, x1, y1, -L, x1, y1, 0, x0, y0, 0, x0, y0, -L, x1, y1, -L); } raw(b, tri, [0x24221f, 0, 0, 0, 0, .95]); b.box(W, .4, L - T / 2, 0, h + .24, -T / 2 - (L - T / 2) / 2, o.cap ?? c, { bevel: 0 });
  b.at(0, 0, -L, HP, () => b.ext([[-r, 0], ...a.slice().reverse(), [r, 0]], .06, 0, 0, 0, 'k', { bevel: 0 })); if (o.floor !== 0) b.box(w - .06, .03, L - .3, 0, .075, -L / 2 - .2, 0x1d1c1a, { bevel: 0 });
  for (let z = -.7; z > -L + .3; z -= .9) b.box(.5, .06, .14, 0, sp + r * .7 - .1, z, lamp(0xffd08a), { bevel: 0 });
  /* leaves: thick steel, ribbed inside, hinged on the jambs */
  const op = o.open ?? 1.9, dc = o.door ?? 0x5b6150; if (o.doors !== 0) for (const s of [-1, 1]) b.at(s * (r + .06), 0, T / 2 + .06, s * op, () => { b.box(r, h - .06, .26, -s * r / 2, h / 2, .1, dc, { metal: .4, rough: .6 }); for (const y of [.18, .5, .82]) b.box(r - .1, .1, .1, -s * r / 2, h * y, -.06, 'd', { bevel: 0 }); for (const y of [.3, .7]) b.cyl(.09, .3, 0, h * y, .1, 'm', { seg: 6 }); if (o.stripe) b.box(r - .1, .3, .03, -s * r / 2, h * .62, .245, o.stripe, { bevel: 0 }); b.torus(.16, .03, -s * r * .7, h * .48, .28, 'm', { seg: 8 }); });
}
/* mast with horn loudspeakers */
export function horns(b, h = 4.4, col = 0xb9b7a6) { b.box(.4, .24, .4, 0, .12, 0, CONC2); b.cyl(.07, h, 0, h / 2, 0, 0x6c6a5e, { seg: 6, rt: .7 }); for (let k = 0; k < 4; k++) b.at(0, h - .15 - (k % 2) * .5, 0, k * HP + .4, () => { b.lathe([[.05, 0], [.07, .16], [.13, .34], [.27, .5], [.25, .5], [.1, .3], [.001, .2]], 0, 0, .1, col, { seg: 10, crease: 1 }); b.box(.14, .14, .16, 0, 0, .06, 'd'); }); }
/* plain hanging banner: pole-top bar, cloth with a slight belly */
export function banner(b, w, h, x, y, z, col, ry = 0) { b.at(x, y, z, ry, () => { const st = []; for (let i = 0; i <= 4; i++) { const t = i / 4, q = .05 * Math.sin(t * 5); st.push({ at: -h * t, pts: [[-w / 2, q - .015], [w / 2, q - .015 + .03 * Math.sin(t * 4)], [w / 2, q + .015 + .03 * Math.sin(t * 4)], [-w / 2, q + .015]] }); } b.loft(st, 0, 0, 0, col, { axis: 'y', crease: 1, rough: .9 }); b.box(w + .16, .06, .06, 0, .02, 0, 'd', { bevel: 0 }); b.box(w + .04, .07, .06, 0, -h, 0, 'd', { bevel: 0 }); }); }
/* draws `rig` in metres (nose toward +z), then stands it on the pad: k units a metre, turned by `a`, the point z = `mid` at the centre. Gives back where a point of the rig ends up */
export function stand(b, rig, k, a, mid = 0, y = .06, x = 0, z = 0) {
  const n = new Map([...b.parts].map(([q, l]) => [q, l.length])), g = b.grime; b.grime = .5; rig(b); b.grime = g;
  const M = new THREE.Matrix4().makeTranslation(x, y, z).multiply(new THREE.Matrix4().makeRotationY(a)).multiply(new THREE.Matrix4().makeScale(k, k, k)).multiply(new THREE.Matrix4().makeTranslation(0, 0, -mid));
  for (const [q, l] of b.parts) for (let i = n.get(q) || 0; i < l.length; i++) l[i].applyMatrix4(M);
  return (...p) => new THREE.Vector3(...p).applyMatrix4(M).toArray();
}
