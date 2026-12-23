/* Building blocks for the vehicles and aircraft of China, Russia and North Korea (east_ground.js, east_air.js). */
import * as THREE from 'three';
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { RUB, STEEL } from './common.js';

export const TAU = PI * 2;
/* darker and lighter coats of the camouflage: skirts and undersides, raised lids */
export const PD = [0xa8a8a8, 0, 1, .15, 0, .72], PDD = [0x787878, 0, 1, .15, 0, .78], IRON = [0x4a4d50, 0, 0, .75, 0, .45];
export const LAMP = [0xd8cfae, 0, 0, 0, .22, .25], TAIL = [0x7c1510, 0, 0, 0, .1, .35], AMBER = [0xb4641e, 0, 0, 0, .08, .4], LENS = [0x2c1913, 0, 0, .6, 0, .12];
export const flat = (hex, rough = .62, metal = .15) => [hex, 0, 0, metal, 0, rough];

/* ---------------- faceted armour: a convex solid through a handful of points, its edges chamfered by c.
   The chamfers are shaded from face to face, so they catch the light like a rolled weld, and carry edge wear. */
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], len = a => Math.hypot(a[0], a[1], a[2]);
const unit = a => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }, at = (p, d, k) => [p[0] + d[0] * k, p[1] + d[1] * k, p[2] + d[2] * k];
const solids = new Map();
function convex(P, c) {
  const key = c + '|' + P.map(p => p.map(v => v.toFixed(3))).join(), hit = solids.get(key); if (hit) return hit;
  P = P.filter((p, i) => P.findIndex(q => len(sub(p, q)) < 1e-3) === i);
  const n = P.length; let F, edge;
  /* nearly flat corners are taken as one face; if the faces then do not meet all round, look closer */
  for (const E of [.012, .004, .001, 1e-5]) {
    F = []; edge = new Map();
    for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) for (let k = j + 1; k < n; k++) {
      let m = cross(sub(P[j], P[i]), sub(P[k], P[i])); if (len(m) < 2e-5) continue; m = unit(m);
      const h = P.map(p => dot(m, p) - dot(m, P[i])), hi = Math.max(...h), lo = Math.min(...h);
      if (hi > E && lo < -E) continue; if (hi > E) m = m.map(v => -v);
      const on = P.map((_, q) => q).filter(q => Math.abs(h[q]) <= E); if (on.length === n) continue;
      const same = F.findIndex(f => dot(f.m, m) > .9 && (on.every(q => f.on.includes(q)) || f.on.every(q => on.includes(q))));
      if (same < 0) F.push({ m, on }); else if (on.length > F[same].on.length) F[same] = { m, on };
    }
    for (const f of F) {
      const o = f.on.reduce((a, q) => at(a, P[q], 1 / f.on.length), [0, 0, 0]), u = unit(sub(P[f.on[0]], o)), v = cross(f.m, u);
      f.on.sort((a, b) => Math.atan2(dot(sub(P[a], o), v), dot(sub(P[a], o), u)) - Math.atan2(dot(sub(P[b], o), v), dot(sub(P[b], o), u)));
      /* corners lying inside the face or along its side are not corners */
      for (let i = 0, k = 0; k < f.on.length && f.on.length > 3; ) { const L = f.on, N = L.length, q = P[L[i % N]]; if (dot(cross(sub(q, P[L[(i + N - 1) % N]]), sub(P[L[(i + 1) % N]], q)), f.m) < 1e-6) { L.splice(i % N, 1); k = 0; i = (i % N) + L.length - 1; } else { i++; k++; } }
      const N = f.on.length, ed = f.on.map((q, i) => len(sub(P[f.on[(i + 1) % N]], P[q]))), k = Math.min(c, .3 * Math.min(...ed)); f.in = {};
      f.on.forEach((q, i) => { const a = cross(f.m, unit(sub(P[q], P[f.on[(i + N - 1) % N]]))), b = cross(f.m, unit(sub(P[f.on[(i + 1) % N]], P[q]))); f.in[q] = at(P[q], [a[0] + b[0], a[1] + b[1], a[2] + b[2]], k / (1 + dot(a, b))); });
    }
    for (const f of F) f.on.forEach((q, i) => edge.set(q + '_' + f.on[(i + 1) % f.on.length], f));
    if ([...edge.keys()].every(k => edge.has(k.split('_').reverse().join('_')))) break; if (globalThis.CRACKS) globalThis.CRACKS.push([E, P]);
  }
  const pos = [], nor = [], eg = [];
  const tri = (a, b, d, na, nb, nd, e) => { const f = dot(cross(sub(b, a), sub(d, a)), [na[0] + nb[0] + nd[0], na[1] + nb[1] + nd[1], na[2] + nb[2] + nd[2]]) < 0; pos.push(...a, ...(f ? d : b), ...(f ? b : d)); nor.push(...na, ...(f ? nd : nb), ...(f ? nb : nd)); eg.push(e, e, e); };
  for (const f of F) { const L = f.on; for (let i = 1; i < L.length - 1; i++) tri(f.in[L[0]], f.in[L[i]], f.in[L[i + 1]], f.m, f.m, f.m, 0); }
  for (const [k, f] of edge) { const [a, b] = k.split('_').map(Number), g = edge.get(b + '_' + a); if (!g || a > b) continue; const e = dot(f.m, g.m) < .985 ? 1 : 0; tri(f.in[a], f.in[b], g.in[b], f.m, f.m, g.m, e); tri(f.in[a], g.in[b], g.in[a], f.m, g.m, g.m, e); }
  for (let q = 0; q < n; q++) {
    const f0 = F.find(f => f.on.includes(q)); if (!f0) continue; const ring = [f0]; let f = f0;
    for (let i = 0; i < 12; i++) { const L = f.on, p = L[(L.indexOf(q) + L.length - 1) % L.length]; f = edge.get(q + '_' + p); if (!f || f === f0) break; ring.push(f); }
    for (let i = 1; i < ring.length - 1; i++) tri(ring[0].in[q], ring[i].in[q], ring[i + 1].in[q], ring[0].m, ring[i].m, ring[i + 1].m, 1);
  }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(nor, 3)); g.setAttribute('aEdge', new THREE.Float32BufferAttribute(eg, 1));
  solids.set(key, g); return g;
}
/* solid as given, at o.x, o.y, o.z */
export const chunk = (b, pts, col = 'p', c = .035, o = {}) => b._add(convex(pts, c), col, o.x || 0, o.y || 0, o.z || 0, 1, 1, 1, o);
/* solid from its right half [[x, y, z]…], mirrored across X */
export const blk = (b, half, col = 'p', c = .035, o) => chunk(b, half.flatMap(p => p[0] ? [p, [-p[0], p[1], p[2]]] : [p]), col, c, o);
/* side profile [[z, y]…] pulled across X from x0 to x1; o.in narrows the listed profile points */
export const plate = (b, prof, x0, x1, col = 'p', c = .03, o) => chunk(b, prof.flatMap(([z, y, k = 0]) => [[x0 + Math.sign(x1 - x0) * k * (Math.abs(x0) > Math.abs(x1) ? 1 : 0), y, z], [x1 - Math.sign(x1 - x0) * k * (Math.abs(x0) > Math.abs(x1) ? 0 : 1), y, z]]), col, c, o);
/* box with a smooth chamfer */
export const bx = (b, w, h, d, x, y, z, col = 'p', c = .03, o = {}) => chunk(b, [[1, 1, 1], [1, 1, -1], [1, -1, 1], [1, -1, -1], [-1, 1, 1], [-1, 1, -1], [-1, -1, 1], [-1, -1, -1]].map(q => [q[0] * w / 2, q[1] * h / 2, q[2] * d / 2]), col, c, { ...o, x, y, z });
/* round tube along Z from z0 to z1, hollow at the front when o.open is set */
export const pipe = (b, x, y, z0, z1, r, col, o = {}) => b.lathe(o.open ? [[.001, z0], [r * .94, z0], [r, z0 + r * .12], [r, z1], [r * .84, z1], [r * .82, z1 - r * .7], [.001, z1 - r * .7]] : [[.001, z0], [r * .94, z0], [r, z0 + r * .12], [r, z1 - r * .12], [r * .94, z1], [.001, z1]], x, y, o.z || 0, col, { seg: o.seg || 12, crease: .6, ...o });

/* wheel face profile [[radius, depth]…] from the hub outward, turned to face side s at x offset e */
const face = (prof, s, e) => { const q = prof.map(([r, t]) => [r, s * (e + t)]); return s > 0 ? q.reverse() : q; };

/* ---------------- running gear ---------------- */
/* Track belt round wheels: W between track centres, L long, h high, n road wheels a side of radius r at the stations o.zs (front
   to back, else evenly spaced); o.sk hides the return run behind a skirt. The drive sprocket is at the back unless o.fd. */
export function trk(b, W, L, h = .84, n = 6, tw = .58, o = {}) {
  const rs = Math.min(.3, h * .36), zs = L / 2 - rs - .02, ys = h - rs, r = o.r || Math.min(.37, (L - 1.2) / n * .5), z1 = o.zs ? o.zs[0] : zs - .3 - r * .8, z0 = o.zs ? o.zs[n - 1] : -z1, yw = r + .07;
  const T = [], arc = (z, y, R, a0, a1, k) => { for (let i = 0; i <= k; i++) { const a = a0 + (a1 - a0) * i / k; T.push([z + Math.cos(a) * R, y + Math.sin(a) * R]); } };
  T.push([z0 - r * .2, 0], [z1 + r * .2, 0]); arc(zs, ys, rs, -1.05, HP, 6); T.push([zs * .33, h - .05], [-zs * .33, h - .05]); arc(-zs, ys, rs, HP, PI + 1.05, 6);
  for (const s of [-1, 1]) {
    const x = s * W / 2; b.band(T, .09, tw, x, RUB, { rough: .92 });
    for (let i = 0, acc = 0; i < T.length; i++) {
      const p = T[i], q = T[(i + 1) % T.length], dz = q[0] - p[0], dy = q[1] - p[1], l = Math.hypot(dz, dy), an = Math.atan2(dy, dz);
      for (acc += l; acc >= .2; acc -= .2) { const t = Math.min(1, Math.max(0, 1 - (acc - .2) / l)), y = p[1] + dy * t; if (o.sk && y > h - .12) continue; b.box(tw + .04, .05, .11, x, y, p[0] + dz * t, STEEL, { rx: -an, bevel: 0 }); }
    }
    for (let i = 0; i < n; i++) {
      const z = o.zs ? o.zs[i] : z0 + (z1 - z0) * i / (n - 1);
      b.lathe([[r * .72, -tw * .4], [r, -tw * .4], [r, tw * .4], [r * .72, tw * .4]], x, yw, z, RUB, { axis: 'x', seg: 16, crease: .5 });
      b.lathe(face([[.001, 0], [r * .2, 0], [r * .24, -tw * .06], [r * .5, -tw * .12], [r * .74, 0], [r * .74, -tw * .4]], s, tw * .42), x, yw, z, PD, { axis: 'x', seg: 14, crease: .5 });
      for (let k = 0; k < 5; k++) { const a = k * TAU / 5 + .3; b.box(.03, r * .13, r * .13, x + s * tw * .36, yw + Math.sin(a) * r * .5, z + Math.cos(a) * r * .5, 'k', { rx: -a, bevel: 0 }); }
      b.cyl(r * .13, .03, x + s * tw * .43, yw, z, 'm', { rz: HP, seg: 6 });
    }
    for (const [z, rr] of [[zs, o.fd ? 1 : 0], [-zs, o.fd ? 0 : 1]]) {
      b.lathe(face([[.001, 0], [rs * .34, 0], [rs * .4, -.05], [rs * .82, -.05], [rs * .82, -tw * .7], [.001, -tw * .7]], s, tw * .4), x, ys, z, rr ? IRON : PD, { axis: 'x', seg: 12, crease: .5 });
      if (rr) for (let k = 0; k < 10; k++) { const a = k * TAU / 10; b.box(tw * .3, rs * .2, rs * .24, x + s * tw * .22, ys + Math.sin(a) * rs * .92, z + Math.cos(a) * rs * .92, IRON, { rx: -a, bevel: 0 }); }
    }
  }
}
/* off-road truck wheel: fat lugged tyre, painted dished rim with a deep hub; s is the side it shows */
export function tire(b, x, y, z, r = .5, w = .4, s = Math.sign(x) || 1, rim = PD) {
  b.lathe([[r * .5, -w / 2], [r * .88, -w / 2], [r * .985, -w * .4], [r * .985, w * .4], [r * .88, w / 2], [r * .5, w / 2]], x, y, z, RUB, { axis: 'x', seg: 22, crease: .6 });
  for (let i = 0; i < 12; i++) { const a = i * TAU / 12; for (const k of [-1, 1]) b.box(w * .4, r * .08, r * .2, x + k * w * .21, y + Math.sin(a + k * .13) * r * .963, z + Math.cos(a + k * .13) * r * .963, RUB, { rx: -a - k * .13, bevel: 0 }); }
  b.lathe(face([[.001, .02], [r * .16, .02], [r * .2, -.03], [r * .24, -w * .2], [r * .42, -w * .22], [r * .52, -.02], [r * .57, 0], [r * .57, -w * .3]], s, w * .5), x, y, z, rim, { axis: 'x', seg: 14, crease: .5 });
  for (let i = 0; i < 6; i++) { const a = i * TAU / 6; b.box(.03, r * .08, r * .08, x + s * (w * .3), y + Math.sin(a) * r * .33, z + Math.cos(a) * r * .33, 'm', { rx: -a, bevel: 0 }); }
}

/* ---------------- fittings ---------------- */
/* hatch with a rim, a domed lid and its handle */
export const lid = (b, x, y, z, r = .27, col = 'p', o = {}) => { b.lathe([[r * 1.2, 0], [r * 1.2, r * .14], [r * 1.04, r * .16], [r, r * .1], [.001, r * .1]], x, y, z, 'd', { axis: 'y', seg: 14, crease: .5, ...o }); b.lathe([[r * .94, r * .1], [r * .92, r * .24], [r * .7, r * .34], [.001, r * .38]], x, y, z, col, { axis: 'y', seg: 14, crease: .9, ...o }); };
/* commander's cupola: vision blocks round a drum, lid on top */
export const cup = (b, x, y, z, r = .33, h = .2, n = 8) => {
  b.lathe([[r * 1.12, 0], [r * 1.08, h * .75], [r * .96, h], [.001, h]], x, y, z, 'p', { axis: 'y', seg: 16, crease: .5 }); lid(b, x, y + h, z, r * .74);
  for (let i = 0; i < n; i++) { const a = i * TAU / n; b.box(r * .46, h * .5, .06, x + Math.sin(a) * r * 1.08, y + h * .52, z + Math.cos(a) * r * 1.08, 'g', { ry: a, bevel: 0 }); }
};
/* sight head: armoured box with a hooded window; o.ry turns it, o.gl picks the glass */
export const eye = (b, x, y, z, w = .3, h = .3, d = .34, o = {}) => {
  const c = Math.cos(o.ry || 0), s = Math.sin(o.ry || 0), P = (dx, dz) => [x + dx * c + dz * s, z - dx * s + dz * c];
  bx(b, w, h, d, x, y, z, o.col || 'p', .03, { ry: o.ry }); const [gx, gz] = P(0, d / 2 + .004), [hx, hz] = P(0, d / 2 + .03);
  b.box(w * .74, h * .56, .02, gx, y + h * .04, gz, 'k', { ry: o.ry, bevel: 0 }); b.box(w * .62, h * .42, .03, gx, y + h * .04, gz, o.gl || 'g', { ry: o.ry, bevel: 0 }); b.box(w * .96, .025, .1, hx, y + h * .4, hz, o.col || 'p', { ry: o.ry, bevel: 0 });
};
/* smoke dischargers: a bank of n stubby tubes on a bracket, fanned outward on side s */
export const smk = (b, x, y, z, n, s, o = {}) => { const dz = o.dz ?? -.14, r = o.r ?? .058; b.box(.05, .08, Math.abs(dz) * n, x - s * .05, y - .1, z + dz * (n - 1) / 2, 'd', { bevel: 0 }); for (let i = 0; i < n; i++) { const e = { rx: o.tilt ?? .8, rz: -s * ((o.fan ?? .3) + i * .05), seg: 7 }; b.cyl(r, .28, x, y, z + i * dz, 'd', e); b.cyl(r * .7, .286, x, y, z + i * dz, 'k', e); } };
/* engine deck: dark well with louvres across it */
export const deck = (b, w, d, x, y, z, n = 6, o = {}) => { b.box(w, .04, d, x, y, z, 'k', { bevel: 0, rx: o.rx }); const c = Math.cos(o.rx || 0), s = Math.sin(o.rx || 0); for (let i = 0; i < n; i++) { const q = -d / 2 + (i + .5) * d / n; b.box(w * .97, .025, d / n * .52, x, y + .035 - s * q, z + c * q, o.col || PD, { rx: (o.rx || 0) + .42, bevel: 0 }); } for (const k of [-1, 1]) b.box(.05, .07, d + .06, x + k * w / 2, y + .015, z, 'p', { bevel: 0, rx: o.rx }); };
/* the same louvres on a side wall, facing s */
export const vent = (b, x, y, z, h, d, s, n = 5) => { b.box(.03, h, d, x, y, z, 'k', { bevel: 0 }); for (let i = 0; i < n; i++) b.box(.05, h / n * .5, d * .96, x + s * .012, y - h / 2 + (i + .5) * h / n, z, PD, { rz: s * .5, bevel: 0 }); };
/* headlamp in a dished housing, tail lamp, tow shackle, whip aerial on its base, heavy cable */
export const beam = (b, x, y, z, r = .09) => { b.lathe([[.001, -.1], [r * .7, -.09], [r * 1.12, -.01], [r * 1.12, .035], [r * .95, .035], [r * .9, .01]], x, y, z, 'd', { seg: 10, crease: .6 }); b.cyl(r * .92, .02, x, y, z + .012, LAMP, { rx: HP, seg: 10 }); };
export const tail = (b, x, y, z, w = .16) => { b.box(w * 1.2, .13, .05, x, y, z, 'd', { bevel: 0 }); b.box(w, .09, .05, x, y, z - .012, TAIL, { bevel: 0 }); };
export const hook = (b, x, y, z) => { b.box(.08, .12, .1, x, y + .03, z, 'm', { bevel: 0 }); b.torus(.07, .022, x, y - .03, z + .04 * Math.sign(z), 'm', { seg: 8 }); };
export const whip = (b, x, y, z, h = 1.7) => { b.cyl(.05, .1, x, y + .05, z, 'd', { seg: 8 }); b.cyl(.03, .14, x, y + .16, z, 'k', { seg: 6 }); b.cyl(.014, h, x, y + .2 + h / 2, z, 'm', { seg: 4 }); };
export const cable = (b, pts, r = .024, col = IRON) => b.tube(pts, r, col, { seg: 5, n: pts.length * 3, tension: .4 });
/* stowage bin with a lid seam and latches on side s */
export const bin = (b, w, h, d, x, y, z, s = 1, col = 'p') => { bx(b, w, h, d, x, y, z, col, .03); b.box(w + .012, .018, d + .012, x, y + h * .22, z, 'k', { bevel: 0 }); for (const k of [-.3, .3]) b.box(.03, .07, .05, x + s * (w / 2 + .01), y + h * .2, z + k * d, 'm', { bevel: 0 }); };
/* fuel drum across the hull with ribs and straps */
export const barrel2 = (b, x, y, z, r = .27, l = .95, col = 'p') => { b.lathe([[.001, -l / 2], [r * .8, -l / 2], [r * .86, -l * .47], [r, -l * .47], [r, l * .47], [r * .86, l * .47], [r * .8, l / 2], [.001, l / 2]], x, y, z, col, { axis: 'x', seg: 14, crease: .5 }); for (const k of [-.24, .24]) b.lathe([[r, -.03], [r * 1.05, -.025], [r * 1.05, .025], [r, .03]], x + k * l, y, z, 'd', { axis: 'x', seg: 14, crease: .5 }); };
/* heavy machine gun on a pintle, pointing +Z: receiver, jacket, muzzle, ammunition box; o.sh adds a shield */
export const kord = (b, x, y, z, L = 1.05, o = {}) => {
  b.cyl(.04, .24, x, y - .16, z, 'm', { seg: 6 }); bx(b, .12, .16, .5, x, y, z - .05, 'k', .02); b.box(.05, .08, .16, x, y + .02, z - .34, 'k', { bevel: 0 });
  b.lathe([[.045, 0], [.045, .3], [.026, .34], [.026, L - .16], [.045, L - .14], [.045, L], [.02, L]], x, y + .02, z + .2, IRON, { seg: 8, crease: .5 }); bx(b, .18, .2, .28, x + .17, y - .03, z, o.box || PDD, .02);
  if (o.sh) for (const s of [-1, 1]) b.box(.3, .4, .035, x + s * .24, y + .02, z + .3 - .06, 'p', { ry: s * .3, bevel: 0 });
};
/* Tank or howitzer gun along +Z in the part `barrel`. st lists [radius, distance] from the trunnion; o.sl marks thermal sleeve bands,
   o.ev = [from, to] a bore evacuator, o.br a muzzle brake (1 double baffle, 2 multi-slot), o.m the mantlet outline [w, h, depth]. */
export function cannon(b, r, L, y, z, o = {}) {
  const col = o.col || 'p', P = [0, y, z]; b.part('barrel', P, o.on || 'turret');
  if (o.m) { const [w, h, d] = o.m; blk(b, [[w / 2, -h / 2, -.15], [w / 2, h / 2, -.15], [w * .36, h * .36, d], [w * .36, -h * .36, d]], o.mc || 'p', .04, { y, z }); b.lathe([[r * 1.9, d - .02], [r * 1.9, d + .14], [r * 1.5, d + .2]], 0, y, z, 'd', { seg: 14, crease: .5 }); }
  const e = L - (o.br ? r * 5 : 0), pr = [[r * 1.34, 0], [r * 1.3, L * .2], [r * 1.12, L * .24], [r * 1.02, e - .02]]; if (!o.br) pr.push([r * 1.02, L - r * 2.4], [r * 1.34, L - r * 2.2], [r * 1.34, L - .01], [r * .78, L], [r * .7, L - r * 2]);
  b.lathe(pr, 0, y, z, col, { seg: 16, crease: .5 });
  if (o.ev) { const [a, c] = o.ev; b.lathe([[r * 1.05, a * L], [r * 1.62, a * L + r * 1.1], [r * 1.7, (a + c) / 2 * L], [r * 1.62, c * L - r * 1.1], [r * 1.05, c * L]], 0, y, z, o.ec || col, { seg: 16, crease: .5 }); }
  for (const [a, c] of o.sl || []) { b.lathe([[r, a * L], [r * 1.4, a * L + .01], [r * 1.4, c * L - .01], [r, c * L]], 0, y, z, o.sc || col, { seg: 16, crease: .5 }); for (const q of [a * L + .03, c * L - .07]) b.lathe([[r * 1.4, q], [r * 1.5, q], [r * 1.5, q + .045], [r * 1.4, q + .045]], 0, y, z, 'd', { seg: 14, crease: .5 }); }
  if (o.br) {
    const R = r * (o.br === 2 ? 1.5 : 1.75); if (o.br === 2) { b.lathe([[r, e], [R, e + r * .4], [R, L - .01], [r * .76, L], [r * .7, L - r * 1.5]], 0, y, z, col, { seg: 14, crease: .5 }); for (let i = 0; i < 4; i++) for (const s of [-1, 1]) b.box(r * .5, r * 1.6, r * .5, s * R * .86, y, z + e + r * (1.1 + i * 1.05), 'k', { bevel: 0 }); }
    else b.lathe([[r, e], [R, e + r * .5], [R, e + r * 1.9], [r * 1.06, e + r * 2.1], [r * 1.06, e + r * 2.9], [R, e + r * 3.1], [R, L - .02], [r * .78, L], [r * .7, L - r * 1.5]], 0, y, z, col, { seg: 14, crease: .5 });
  }
  b.cyl(r * .72, .02, 0, y, z + L - r * 1.4, 'k', { rx: HP, seg: 12 }); b.meta.muzzle = [0, y, z + L]; b.meta.recoil = o.rc ?? .35;
}
/* autocannon barrel along +Z: jacket, tube, flash hider */
export const auto = (b, x, y, z, L, r = .05, col = IRON) => b.lathe([[r * 1.7, 0], [r * 1.7, L * .22], [r * 1.1, L * .26], [r, L - r * 4.4], [r * 1.7, L - r * 4], [r * 1.7, L - .01], [r * .8, L]], x, y, z, col, { seg: 10, crease: .5 });
/* open muzzle plug for a launch tube facing +Z */
export const mouth = (b, x, y, z, r, col = 'k') => { b.lathe([[r * 1.16, -.05], [r * 1.16, .02], [r, .02], [r * .96, -.03]], x, y, z, 'd', { seg: 12, crease: .5 }); b.cyl(r * .97, .02, x, y, z - .03, col, { rx: HP, seg: 12 }); };
/* flat glass pane between four corners, set in a dark frame */
export const pane = (b, q, d = .03, col = 'g', out) => {
  let m = unit(cross(sub(q[1], q[0]), sub(q[3], q[0]))); const o = q.reduce((a, p) => at(a, p, 1 / q.length), [0, 0, 0]); if (dot(m, out || [Math.sign(o[0]), 1, 1]) < 0) m = m.map(v => -v);
  const k = (f, e) => q.map(p => at([o[0] + (p[0] - o[0]) * f, o[1] + (p[1] - o[1]) * f, o[2] + (p[2] - o[2]) * f], m, e));
  chunk(b, [...k(1.07, -d), ...k(1.07, d * .5)], 'k', .008); chunk(b, [...k(.97, -d), ...k(.97, d)], col, .008);
};
/* raise everything a function draws by the angle a about the X axis through (y, z): a launcher or gun at its firing elevation */
export function raise(b, a, y, z, fn) {
  const n = new Map([...b.parts].map(([k, l]) => [k, l.length])); fn(); const M = new THREE.Matrix4();
  for (const [k, l] of b.parts) { const p = b.info[k].pivot; M.makeTranslation(-p[0], y - p[1], z - p[2]).multiply(new THREE.Matrix4().makeRotationX(-a)).multiply(new THREE.Matrix4().makeTranslation(p[0], p[1] - y, p[2] - z)); for (let i = n.get(k) || 0; i < l.length; i++) l[i].applyMatrix4(M); }
  const c = Math.cos(a), s = Math.sin(a); return q => [q[0], y + (q[1] - y) * c + (q[2] - z) * s, z + (q[2] - z) * c - (q[1] - y) * s];
}

/* ---------------- armour in rows ---------------- */
const mid = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
/* one cross-section A swept to a matching one B and cut into n pieces with a gap between them: ERA rows, skirts, side modules */
export const tiles = (b, A, B, n, col = 'p', c = .03, gap = .025) => { const L = len(sub(A[0], B[0])) || 1, g = gap / L / 2; for (let i = 0; i < n; i++) { const t0 = i / n + g, t1 = (i + 1) / n - g; chunk(b, [...A.map((p, k) => mid(p, B[k], t0)), ...A.map((p, k) => mid(p, B[k], t1))], typeof col === 'function' ? col(i) : col, c); } };
/* side skirt on side s at x, from y0 to y1, z0 to z1, in n panels of thickness t */
export const skirt = (b, s, x, y0, y1, z0, z1, n, col = PD, t = .06, c = .02) => tiles(b, [[s * x, y0, z0], [s * (x + t), y0 + .03, z0], [s * (x + t), y1, z0], [s * x, y1, z0]], [[s * x, y0, z1], [s * (x + t), y0 + .03, z1], [s * (x + t), y1, z1], [s * x, y1, z1]], n, col, c);
/* a plane sloping down toward +Z from (z0, y0) to (z1, y1): bricks laid on it in rows, or one plate; d runs down the slope */
export const slope = (z0, y0, z1, y1) => {
  const a = Math.atan2(y0 - y1, z1 - z0), c = Math.cos(a), s = Math.sin(a), P = (d, n = 0) => [y0 - s * d + c * n, z0 + c * d + s * n];
  return { a, P, L: Math.hypot(z1 - z0, y1 - y0), put: (b, w, h, l, x, d, n, col, k = .02, o = {}) => { const [y, z] = P(d, n); bx(b, w, h, l, x, y, z, col, k, { rx: a, ...o }); },
    grid: (b, x0, x1, nx, d0, d1, nd, h, col, skip) => { for (let i = 0; i < nx; i++) for (let j = 0; j < nd; j++) { if (skip && skip(i, j)) continue; const [y, z] = P(d0 + (j + .5) * (d1 - d0) / nd, h / 2 - .01); bx(b, (x1 - x0) / nx - .025, h, (d1 - d0) / nd - .025, x0 + (i + .5) * (x1 - x0) / nx, y, z, col, .018, { rx: a }); } } };
};
/* part of a four-cornered face, u along the first edge, v along the second */
export const onq = (Q, u0, u1, v0, v1) => { const P = (u, v) => mid(mid(Q[0], Q[1], u), mid(Q[3], Q[2], u), v); return [P(u0, v0), P(u1, v0), P(u1, v1), P(u0, v1)]; };
/* tank hull: tub between the tracks, deck out over them, glacis, mudguards.
   w half width, wi half tub width, y0..y1 belly to deck, fy fender underside, zb back, zg top of the glacis, [zn, yn] its foot */
export function tub(b, { w = 1.5, wi = .92, y0 = .42, y1 = 1.12, fy = .94, zb = -2.4, zg = 1.2, zn = 2.45, yn = .74, zf = 1.9, col = 'p' }) {
  blk(b, [[wi, y0, zb + .15], [wi, y0, zn - .55], [wi, yn - .14, zn - .06], [wi, yn, zn], [wi, y1 - .02, zg], [wi, y1 - .02, zb + .06], [wi, y0 + .3, zb]], col, .04);
  blk(b, [[w, fy, zb], [w, y1, zb + .06], [w, y1, zg - .1], [w, fy + .02, zf], [w, fy, zf]], col, .045);
  for (const s of [-1, 1]) { const a = Math.min(wi + .06, w), o = s * w; plate(b, [[zf - .1, fy - .01], [zf - .1, fy + .05], [zn - .14, fy + .01], [zn - .1, fy - .05]], s * a, o, col, .015); plate(b, [[zn - .16, fy], [zn - .1, fy], [zn + .1, fy - .24], [zn + .06, fy - .27]], s * a, o, col, .012); b.box(w - a - .04, .2, .03, s * (a + w) / 2, fy - .36, zn + .06, RUB, { bevel: 0 }); plate(b, [[zb + .05, fy], [zb + .05, fy + .06], [zb - .12, fy - .12], [zb - .1, fy - .18]], s * a, o, col, .012); }
  return slope(zg, y1, zn, yn);
}
/* bustle basket: rail frame open at the front, from half width w at z0 back to z1, y0 to y1 */
export const basket = (b, w, z0, z1, y0, y1, n = 3) => { for (let i = 0; i < n; i++) { const y = y0 + (y1 - y0) * i / (n - 1); b.tube([[-w, y, z0], [-w, y, z1 + .06], [-w + .06, y, z1], [w - .06, y, z1], [w, y, z1 + .06], [w, y, z0]], .022, 'd', { seg: 5, tension: .05, n: 14 }); } for (let i = 0; i < 6; i++) b.box(.03, y1 - y0, .03, -w + .1 + i * (2 * w - .2) / 5, (y0 + y1) / 2, z1, 'd', { bevel: 0 }); for (const s of [-1, 1]) b.box(.03, y1 - y0, .03, s * w, (y0 + y1) / 2, (z0 + z1) / 2, 'd', { bevel: 0 }); b.box(2 * w, .03, z0 - z1, 0, y0, (z0 + z1) / 2, 'd', { bevel: 0 }); };

/* both sides */
export const S2 = f => { for (const s of [-1, 1]) f(s); };
/* points mirrored to side s */
export const side = (s, P) => P.map(p => [s * p[0], p[1], p[2]]);
/* panel of team paint let into a flat top */
export const flash = (b, w, d, x, y, z, o = {}) => bx(b, w, .03, d, x, y + .015, z, 't', .01, o);

/* ---------------- trucks ---------------- */
/* rolled mudguard over a wheel, from angle a0 to a1 behind and ahead of the top */
export const arch = (b, x, y, z, R, w, col = 'k', a0 = -1.35, a1 = 1.35, n = 7) => { const d = (a1 - a0) / n; for (let i = 0; i < n; i++) { const a = a0 + (i + .5) * d; b.box(w, .04, R * d * 1.06, x, y + Math.cos(a) * R, z + Math.sin(a) * R, col, { rx: a, bevel: 0 }); } };
/* levelling jack: a square leg housing with its foot on the ground */
export const jack = (b, x, y0, y1, z, col = PD) => { bx(b, .17, y1 - y0, .19, x, (y0 + y1) / 2, z, col, .02); b.cyl(.055, y0, x, y0 / 2, z, 's', { seg: 8 }); b.cyl(.17, .05, x, .03, z, 'd', { seg: 10 }); };
/* spare wheel, flat side to +Z, or to the side with ax */
export const spare = (b, x, y, z, ax = 0) => { b.lathe([[.3, -.2], [.55, -.2], [.62, -.13], [.62, .13], [.55, .2], [.3, .2]], x, y, z, RUB, { axis: ax ? 'x' : 'z', seg: 18, crease: .6 }); b.lathe([[.001, -.05], [.3, -.05], [.34, .12]], x, y, z, PD, { axis: ax ? 'x' : 'z', seg: 14, crease: .5 }); };
/* arched mudguard over a wheel */
export const guard = (b, x, y, z, r, w, col = PD) => { const R = r + .1; for (const a of [-.85, 0, .85]) b.box(w, .035, R * .86, x, y + Math.cos(a) * R, z + Math.sin(a) * R, col, { rx: a, bevel: 0 }); };
/* ladder frame with wheels: axles at zs, track half width x, tyres r by w */
export function frame(b, z0, z1, zs, x, r, w, o = {}) {
  const y = r + .32; for (const s of [-1, 1]) { b.box(.14, .24, z1 - z0, s * .46, y, (z0 + z1) / 2, 'd'); for (const z of zs) { tire(b, s * x, r, z, r, w, s, o.rim || PD); b.box(.34, .1, .5, s * .62, r + .16, z, IRON, { bevel: 0 }); } }
  for (const z of zs) { b.cyl(.09, 2 * x - w, 0, r, z, IRON, { rz: HP, seg: 8 }); b.sph(.2, .1, r, z, IRON, { seg: 8 }); } for (let z = z0 + .1; z < z1; z += .9) b.box(.9, .14, .1, 0, y, z, 'd', { bevel: 0 });
}
/* cab: half width w at the belt and wt at the roof; floor y0, belt yb, roof y1; back z0, nose zb at the floor, zf at the belt, zt at the roof.
   o.win lists side windows as [from, to] along the cab, o.split puts a post in the windscreen */
export function cabin(b, o) {
  const { w, wt = w - .1, y0, yb, y1, z0, zb, zf, zt, col = 'p', win = [[.08, .55]] } = o;
  blk(b, [[w, y0, z0], [w, y0, zb], [w, yb, zf], [w, yb, z0]], col, .06); blk(b, [[w, yb - .02, z0], [w, yb - .02, zf - .01], [wt, y1, zt], [wt, y1, z0]], col, .06);
  for (const s of [-1, 1]) {
    pane(b, onq([[0, yb, zf], [s * w, yb, zf], [s * wt, y1, zt], [0, y1, zt]], o.split ? .05 : .012, .9, .12, .84), .025, 'g', [0, .4, 1]);
    const Q = [[s * w, yb, zf], [s * w, yb, z0], [s * wt, y1, z0], [s * wt, y1, zt]]; for (const [a, c] of win) pane(b, onq(Q, a, c, .12, .82), .02, 'g', [s, 0, 0]);
    const L = zf - z0; for (const [a, c] of win) for (const u of [a - .03, c + .03]) b.box(.015, (yb - y0) * .86, .022, s * (w + .004), (y0 + yb) / 2, zf - u * L, 'k', { bevel: 0 }); b.box(.03, .035, .14, s * (w + .012), yb - .12, zf - win[0][1] * L + .1, 'k', { bevel: 0 });
    b.tube([[s * w, yb + .1, zf - .1], [s * (w + .24), yb + .22, zf + .12], [s * (w + .24), yb + .5, zf + .12]], .014, 'm', { seg: 4, tension: .1 }); bx(b, .16, .36, .06, s * (w + .24), yb + .3, zf + .1, 'd', .015);
  }
}
/* bumper with lamps and tow hooks */
export const bumper = (b, w, y, z, col = 'd', h = .24) => { blk(b, [[w, y - h / 2, z - .12], [w, y + h / 2, z - .12], [w - .14, y - h / 2, z + .08], [w - .14, y + h / 2, z + .08]], col, .03); for (const s of [-1, 1]) { beam(b, s * (w - .3), y + .01, z + .08, .1); b.box(.1, .07, .03, s * (w - .52), y + .02, z + .085, AMBER, { bevel: 0 }); hook(b, s * .42, y - .02, z + .1); } };
/* size the finished model by k, or only the parts named in o.only about the point o.at; call last, after the meta fields are set */
export const grow = (b, k, o = {}) => {
  const c = o.at || [0, 0, 0], f = v => Array.isArray(v[0]) ? v.map(f) : v.map((q, i) => c[i] + (q - c[i]) * k), m = b.meta;
  for (const [n, l] of b.parts) if (!o.only || o.only.includes(n)) { b.info[n].pivot = f(b.info[n].pivot); for (const g of l) g.scale(k, k, k); }
  for (const q of ['muzzle', 'muzzle2', 'muzzleB', 'exhaust']) if (m[q]) m[q] = f(m[q]); if (m.mh) m.mh = c[1] + (m.mh - c[1]) * k;
};
/* slat screen along the plan path [[x, z]…] from y0 to y1: n bars and a post at every corner */
export const slats = (b, path, y0, y1, n = 5, r = .018) => { for (let i = 0; i < n; i++) { const y = y0 + (y1 - y0) * i / (n - 1); for (let j = 0; j < path.length - 1; j++) rod(b, [path[j][0], y, path[j][1]], [path[j + 1][0], y, path[j + 1][1]], r * 2.2, r * 1.1); } for (const [x, z] of path) b.box(.035, y1 - y0 + .04, .035, x, (y0 + y1) / 2, z, 'd', { bevel: 0 }); };
/* thin square bar between two points */
export const rod = (b, p, q, h = .02, w = h, col = 'd') => { const d = sub(q, p), l = len(d); b.box(w, h, l, (p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2, col, { ry: Math.atan2(d[0], d[2]), rx: -Math.asin(d[1] / l), bevel: 0 }); };
/* hanging net below the edge [[x, y, z]…], h deep */
export const net = (b, edge, h, step = .13) => { for (let j = 0; j < edge.length - 1; j++) { const [p, q] = [edge[j], edge[j + 1]], L = len(sub(q, p)), n = Math.max(1, Math.round(L / step)); for (let i = 0; i <= n; i++) { const m = mid(p, q, i / n); b.box(.016, h, .016, m[0], m[1] - h / 2, m[2], 'k', { bevel: 0 }); } for (const k of [.3, .65, 1]) rod(b, [p[0], p[1] - h * k, p[2]], [q[0], q[1] - h * k, q[2]], .018, .018, 'k'); } };
/* bank of launch tubes in rows and columns on side s, aimed forward, outward and up */
export const bank = (b, x, y, z, rows, cols, s, o = {}) => { const r = o.r ?? .05, e = { rx: HP - (o.up ?? .5), ry: s * (o.out ?? .5), seg: 9 }; for (let i = 0; i < rows; i++) for (let j = 0; j < cols; j++) { const X = x + s * j * r * 2.3 * .75, Y = y + i * r * 2.3, Z = z - j * r * 2.3 * .7 - i * r * .9; b.cyl(r, o.l ?? .3, X, Y, Z, 'd', e); b.cyl(r * .78, (o.l ?? .3) + .008, X, Y, Z, 'k', e); } };
/* move a part with its children (o.d), or stretch its own shape about its pivot (o.s = [x, y, z]) */
export const shift = (b, name, o) => {
  const p0 = b.info[name].pivot.slice(), s = o.s || [1, 1, 1], d = o.d || [0, 0, 0], f = v => v.map((q, i) => p0[i] + (q - p0[i]) * s[i] + d[i]), kids = [...b.parts.keys()].filter(n => n === name || b.info[n].parent === name), bp = kids.includes('barrel') && b.info.barrel.pivot;
  for (const g of b.parts.get(name)) g.scale(...s); for (const n of kids) b.info[n].pivot = f(b.info[n].pivot);
  if (bp && b.meta.muzzle) b.meta.muzzle = b.meta.muzzle.map((q, i) => q + b.info.barrel.pivot[i] - bp[i]);
};
/* bulldozer blade of half width w across z, height h: rolled face with a steel lip, ribs behind, wings swept back by dz */
export function blade(b, z, w, h, o = {}) {
  const dz = o.dz || 0, A = [[0, .1], [.18, -.06], [.5, -.12], [.82, -.04], [1, .1]]; S2(s => { for (let i = 0; i < 4; i++) { const [u, p] = A[i], [v, q] = A[i + 1]; chunk(b, [[s * .01, .06 + u * h, z + p], [s * w, .06 + u * h, z + p - dz], [s * .01, .06 + v * h, z + q], [s * w, .06 + v * h, z + q - dz], [s * .01, .06 + u * h, z + p - .07], [s * w, .06 + u * h, z + p - dz - .07], [s * .01, .06 + v * h, z + q - .07], [s * w, .06 + v * h, z + q - dz - .07]], i === 0 ? IRON : o.col || 'p', .008); }
    for (const x of [.3, .62, .94]) { const e = dz * x; b.box(.06, h * .8, .2, s * x * w, .06 + h * .48, z - .2 - e, PD, { bevel: 0 }); } b.box(w, .1, .12, s * w * .5, .06 + h * .82, z - .13 - dz / 2, PD, { ry: s * Math.atan(dz / w), bevel: 0 }); chunk(b, [[s * w, .06, z + .12 - dz], [s * w, .06 + h, z + .12 - dz], [s * w, .06, z - .2 - dz], [s * w, .06 + h, z - .1 - dz], [s * (w + .05), .06, z + .12 - dz], [s * (w + .05), .06 + h, z + .12 - dz], [s * (w + .05), .06, z - .2 - dz], [s * (w + .05), .06 + h, z - .1 - dz]], PD, .008); });
}
/* engineer vehicles by type name */
export const DOZER = {};
