/* pieces shared by the building sets of the different sides */
import { WOOD, rod, bar, sheet, tyre } from '../models_bld.js';
import * as THREE from 'three';
import { HP, PI, TAU } from '../util.js';
import { U } from '../data.js';
import { unitMB } from '../models_units.js';

export const WF = 0xf1eee4, FLAT = { bevel: 0 }, rect = (w, d) => [[w / 2, -d / 2], [w / 2, d / 2], [-w / 2, d / 2], [-w / 2, -d / 2]];
export const oct = r => { const p = []; for (let k = 0; k < 8; k++) { const a = (k + .5) * TAU / 8, q = r / Math.cos(TAU / 16); p.push([Math.cos(a) * q, Math.sin(a) * q]); } return p; };
export const hex = (r, o = 0) => Array.from({ length: 6 }, (_, k) => { const a = k * TAU / 6 + o; return [Math.cos(a) * r, Math.sin(a) * r]; });
export const slope = (d, he, rise, q, s = 1) => { const a = Math.atan2(rise, d / 2); return [he + rise + .1 - Math.sin(a) * q, s * Math.cos(a) * q, s * a]; };
/* four-legged steel tower: thicker members than lattice(), so it reads from far away */
export function mast(b, h, w0, w1, n, col, t = .07) {
  const c = [[1, 1], [1, -1], [-1, -1], [-1, 1]], W = y => (w0 + (w1 - w0) * (y / h) ** .82) / 2, at = (q, y) => [q[0] * W(y), y, q[1] * W(y)];
  for (let i = 0; i < n; i++) { const y0 = h * i / n, y1 = h * (i + 1) / n; for (let k = 0; k < 4; k++) { const p = c[k], q = c[(k + 1) % 4]; bar(b, at(p, y0), at(p, y1), t * 1.7, t * 1.7, col); rod(b, at(p, y1), at(q, y1), t * .5, col, 4); rod(b, at(p, y0), at(q, y1), t * .42, col, 4); rod(b, at(q, y0), at(p, y1), t * .42, col, 4); } }
}
/* panelled white radome: r radius, centre at y */
export function golf(b, r, y, col = 0xf0efe8) {
  const p = []; for (let i = 0; i <= 10; i++) { const a = -.95 + (HP + .95) * i / 10; p.push([Math.max(.001, Math.cos(a) * r), Math.sin(a) * r]); } b.lathe(p, 0, y, 0, col, { axis: 'y', seg: 26, rough: .4, crease: 1 });
  for (const a of [-.45, .1, .62, 1.08]) b.torus(Math.cos(a) * r + .004, .018, 0, y + Math.sin(a) * r, 0, 0xb2b6b4, { rx: HP, seg: 26 });
  for (let k = 0; k < 5; k++) b.torus(r + .004, .016, 0, y, 0, 0xb2b6b4, { ry: k * PI / 5 + .2, seg: 30 });
}
export function wheelOf(b, r, w, x, y, z, col = 'p') { tyre(b, x, y, z, r, w); b.cyl(r * .5, w * .9, x, y, z, col, { rz: HP, seg: 10 }); b.cyl(r * .16, w * 1.05, x, y, z, 'm', { rz: HP, seg: 6 }); }
/* folded camouflage net on poles with scrim strips */
export function camnet(b, w, d, h, o = {}) {
  const e = o.edge ?? .5, hf = (u, v) => { const m = Math.max(Math.abs(u), Math.abs(v)); return e + (h - e) * (1 - m ** 4) * (.94 + .06 * Math.cos(u * 6.3) * Math.cos(v * 5.2)) + .02 * Math.sin(u * 11 + v * 7); };
  sheet(b, w, d, hf, [0xffffff, 0, 1, 0, 0, 1, 8], { nx: 12, nz: 9, jag: .03, surf: 'fabric' });
  for (let i = 0, n = Math.round(w * d * 2.2); i < n; i++) { const u = -.66 + (i * 37 % 29) / 21.4, v = -.66 + (i * 53 % 31) / 22.8; b.box(.2 + (i % 3) * .1, .02, .13 + (i % 2) * .1, u * w / 2, hf(u, v) + .025, v * d / 2, [0x55673a, 0x2c3320, 0x6d7a45, 0x3f4f2b][i % 4], { ry: i * 1.3, rx: v * .3, rz: -u * .3, rough: 1, bevel: 0 }); }
  for (const [x, z] of [[-.42, -.4], [.42, -.4], [-.42, .4], [.42, .4]]) { b.cyl(.035, h * .86, x * w, h * .43, z * d, WOOD, { seg: 5 }); rod(b, [x * w, h * .7, z * d], [x * w * 1.24, 0, z * d * 1.24], .01, 0xcfc8a8, 3); }
}
/* white railing: posts, top rail, one lower rail */
export function wrail(b, pts, h = .7, col = WF) {
  for (let i = 1; i < pts.length; i++) {
    const p = pts[i - 1], q = pts[i], L = Math.hypot(q[0] - p[0], q[2] - p[2]), a = Math.atan2(q[2] - p[2], q[0] - p[0]), n = Math.max(1, Math.round(L / .75));
    b.at((p[0] + q[0]) / 2, p[1], (p[2] + q[2]) / 2, -a, () => { b.box(L + .08, .07, .09, 0, h, 0, col, FLAT); for (const k of [.36, .68]) b.box(L, .035, .04, 0, h * k, 0, col, FLAT); for (let j = 0; j <= n; j++) b.box(.06, h, .06, (j / n - .5) * L, h / 2, 0, col, FLAT); });
  }
}
/* a real unit standing in a bay: scale k, turn a, without crew, aerials, flags or fittings smaller than `min`; only: which parts, tur/el: gun lay */
const parked = new Map();
/* a wheel or hub remade with few faces: tyres keep both walls, the rest only the outer face */
function wheelLow(g, tyre) {
  const B = g.boundingBox, c = B.getCenter(new THREE.Vector3()), h = (B.max.x - B.min.x) / 2, r = (B.max.y - B.min.y) / 2, p = g.attributes.position; let i0 = r; for (let i = 0; i < p.count; i++) i0 = Math.min(i0, Math.hypot(p.getY(i) - c.y, p.getZ(i) - c.z)); if (i0 < r * .25) i0 = 0;
  const L = new THREE.LatheGeometry([...(tyre ? [[i0, -h], [r * .9, -h], [r, -h * .7], [r, h * .7], [r * .9, h]] : [[r, -h], [r, h]]), [i0, h]].map(v => new THREE.Vector2(...v)), tyre ? 14 : 12).rotateZ(c.x > 0 ? -HP : HP).toNonIndexed(), n = L.attributes.position.count; if (!tyre) L.computeVertexNormals(); L.translate(c.x, c.y, c.z);
  for (const k in g.attributes) if (k !== 'position' && k !== 'normal') { const A = g.attributes[k], z = A.itemSize, d = new A.array.constructor(n * z); for (let i = 0; i < n * z; i++) d[i] = A.array[i % z]; L.setAttribute(k, new THREE.BufferAttribute(d, z, A.normalized)); }
  return L;
}
export function park(b, id, k, x, y, z, a = 0, o = {}) {
  if (!parked.has(id)) parked.set(id, unitMB(U[id])); const q = parked.get(id), out = b.parts.get(b.cur), M0 = new THREE.Matrix4().makeTranslation(x, y, z).multiply(new THREE.Matrix4().makeRotationY(a)).multiply(new THREE.Matrix4().makeScale(k, k, k)), s = new THREE.Vector3(), T = p => new THREE.Matrix4().makeTranslation(...p), hub = q.info.turret?.pivot;
  for (const [X, Y, Z, ry, rx, rz] of (b.xf || []).slice().reverse()) M0.premultiply(new THREE.Matrix4().makeRotationFromEuler(new THREE.Euler(rx, ry, rz, 'YXZ')).setPosition(X, Y, Z));
  for (const [n, l] of q.parts) { if (o.only && !o.only.includes(n) || o.skip?.includes(n)) continue; const p = q.info[n].pivot, M = M0.clone(); if (hub && o.tur && (n === 'turret' || q.info[n].parent === 'turret')) M.multiply(T(hub)).multiply(new THREE.Matrix4().makeRotationY(o.tur)).multiply(T(hub.map(v => -v))); M.multiply(T(p)); if (o.spin && /rotor|prop/.test(n)) M.multiply(new THREE.Matrix4().makeRotationY(o.spin));
    for (const g of l) { const w = g.attributes.uv, t = g.attributes.position.count / 3; if (w && w.getX(0) >= 0 && g.attributes.aMat.getZ(0) < .05) continue; g.computeBoundingBox(); g.boundingBox.getSize(s); const v = [s.x, s.y, s.z].sort((c, d) => d - c), disc = t > 60 && s.x < .75 * s.y && Math.abs(s.y - s.z) < .05 * s.y && s.y > .2, m = (o.min ?? .3) / k * (disc ? .5 : t <= 44 ? .6 : 1); if (t <= 12 && v[1] * k < .055 && v[0] * k < .5 || Math.abs(g.attributes.aRough.getX(0) - .95) < .001 && Math.abs(g.attributes.aMat.getZ(0) - .05) < .001 && v[0] < .8) continue; if (v[0] < m || v[1] < m * .22 || v[1] < .06 || s.y > .7 && s.x < .16 && s.z < .16) continue; out.push((disc ? wheelLow(g, t > 280) : g.clone()).applyMatrix4(M)); } }
}
/* undercarriage for a parked jet: half track, main and nose wheel stations, leg length, wheel radius */
export function legs(b, x, zm, zn, h, r) {
  const L = [0xd9dcda, 0, 0, .2, 0, .5]; for (const [X, Z, k] of [[x, zm, 1], [-x, zm, 1], [0, zn, .72]]) { b.cyl(r * k, r * .62, X, r * k, Z, 'k', { rz: HP, seg: 12 }); b.cyl(r * k * .5, r * .66, X, r * k, Z, L, { rz: HP, seg: 8 }); rod(b, [X * .86, h, Z], [X, r * k, Z], r * .16, L, 6); rod(b, [X * .86, h, Z + r * 1.6], [X, r * k * 1.6, Z], r * .09, L, 4); b.box(r * .12, r * 1.5, r * 1.9, X * 1.0 + (X ? Math.sign(X) * r * .55 : r * .6), h - r * .5, Z, 0x8f969b, { bevel: 0 }); }
}
/* white turret basket under a lifted turret: y0 its floor, y1 the ring */
export function basketOf(b, x, z, r, y0, y1) {
  const W = [0xe4e3dc, 0, 0, .1, 0, .6]; b.cyl(r * 1.12, .05, x, y1, z, 'd', { seg: 20 }); b.cyl(r * .92, .05, x, y0, z, W, { seg: 18 }); for (let i = 0; i < 7; i++) { const a = i * TAU / 7; b.box(.05, y1 - y0, .05, x + Math.cos(a) * r * .86, (y0 + y1) / 2, z + Math.sin(a) * r * .86, W, FLAT); } for (const [u, v, w, h] of [[-.3, .2, .42, .8], [.35, -.1, .36, .62], [.05, -.4, .5, .9]]) b.box(w * r, (y1 - y0) * h, .4 * r, x + u * r, y0 + (y1 - y0) * h / 2, z + v * r, W, FLAT);
}

/* ---------- a works that shows whether it is at work ---------- */
/* part `name`, hung at (x, y, z) of the frame we are in */
export function hung(b, name, x, y, z, draw) {
  const was = b.cur; let q = [x, y, z];
  for (const t of [...(b.xf || [])].reverse()) {
    const spin = (i, j, a) => { const c = Math.cos(a), s = Math.sin(a), u = q[i], w = q[j]; q[i] = u * c - w * s; q[j] = u * s + w * c; };
    spin(0, 1, t[5]); spin(1, 2, t[4]); spin(2, 0, t[3]); q = q.map((v, i) => v + t[i]);
  }
  b.part(name, q); draw(); b.part(was);
}
/* the lit floor behind a door w wide and h high, z in front of the wall: a hull on the line under the crane. The client shows it only while something is being made */
export function shopfloor(b, w, h, z, k = 1) {
  const WALL = [0xc48f50, 0, 0, 0, .3, .9], DUSK = [0x7a5630, 0, 0, 0, .14, .9], TUBE = [0xfff0cc, 0, 0, 0, 1.2, .4], INK = [0x15110d, 0, 0, 0, 0, .95], F = { bevel: 0 }, m = Math.min(w, 3.4);
  hung(b, 'lit', 0, 0, 0, () => {
    b.box(w, h * .62, .01, 0, h * .62 + h * .07, z, WALL, F); b.box(w, h * .4, .01, 0, h * .2, z, DUSK, F); b.box(w, h * .31, .01, 0, h * .845, z, DUSK, F);
    for (const x of w > 4 ? [-.32, 0, .32] : [-.24, .24]) b.box(m * .26, .07, .02, x * w, h * .84, z + .006, TUBE, F);
    b.box(w, .16, .012, 0, h * .73, z + .004, INK, F); b.box(.26, .3, .012, w * .16 * k, h * .66, z + .004, INK, F); b.box(.03, h * .2, .012, w * .16 * k, h * .55, z + .004, INK, F);
    b.box(m * .64, .34, .012, 0, .56, z + .006, INK, F); b.box(m * .74, .16, .012, 0, .72, z + .006, INK, F); b.box(m * .36, .26, .012, m * .02 * k, .92, z + .006, INK, F); b.box(.1, .1, .02, m * .02 * k, .95, z + .012, DUSK, F); for (const s of [-1, 1]) b.box(m * .15, .5, .014, s * m * .29, .27, z + .007, INK, F);
    if (w > 4) for (const s of [-1, 1]) { b.box(.36, 1.1, .012, s * w * .36, .55, z + .005, INK, F); b.box(.5, .1, .012, s * w * .33, 1.1, z + .005, INK, F); }
  });
}
