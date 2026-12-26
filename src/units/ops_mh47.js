/* The Chinook of Gen. Halden's night raids, in metres, z 0 halfway between the rotors, +z forward, +x its left side.
   Lengths from a long-lens side view turned back by its own wheel pairs, widths from one from straight ahead, the ramp from one
   at its own height in flight. Brought to game size at the end. */
import * as THREE from 'three';
import { S } from '../kit.js';
import { flagUV } from '../skins.js';
import { HP, PI } from '../util.js';
import { HELI, naca, spl } from './air.js';
import { TAU, lat, GUNM, HOLE, SENS, cv, bar, rail, grow } from './west_kit.js';
import { A, RED, GRN, at, onSkin } from './west_air.js';

/* paints: dull infrared black-grey, its faded and its fresh patches, bare metal, soot, oil */
/* the paint has a trace of glow: that keeps desert grime and plates off other vehicles away from it */
const P0 = (hex, m, r) => [hex, 0, 0, m, .03, r], M = P0(0x3e454d, .15, .62), D = P0(0x292e33, .2, .6), L = P0(0x515962, .15, .62), DARK = P0(0x343a41, .12, .68), BARE = A(0x8b9299, .75, .4), WORN = A(0x68717a, .45, .5), SOOT = A(0x15171a, 0, .95), OIL = A(0x1a1d21, .1, .22), DUST = A(0x5b564e, 0, .95);
const LINE = A(0x20242a, .1, .8), RIV = A(0x646d76, .2, .55), GL = [0x1c2429, 0, 0, .85, 0, .1], SKY = [0x586873, 0, 0, .9, 0, .12], BUB = [0x65747f, 0, 0, .9, 0, .07], PALE = A(0x9aa3a6, 0, .6), BLK = A(0x191c20, .1, .8), YEL = A(0xb0832a, .1, .5), GLOW = [0x767f78, 0, 0, 0, .1, .7], LENS = [0x2e3940, 0, 0, .8, 0, .12], TYRE = [0x1d1e20, 0, 0, 0, 0, .92];
/* inside: quilted lining, deck, red seat webbing, all faintly lit by the green cabin lamps */
const LIN = [0x39423d, 0, 0, 0, .12, .95], RIB = [0x59645d, 0, 0, .1, .12, .7], DECK = [0x2b302e, 0, 0, .1, .11, .8], SEAT = [0x451a18, 0, 0, 0, .05, .9], WEB = [0x23282a, 0, 0, 0, .06, .9], EDGE = [0x35b08a, 0, 0, 0, .35, .4], LAMP = [0x4dffc0, 0, 0, 0, .9, .4], COCK = [0x1a1f1e, 0, 0, 0, .02, .9], SCREEN = [0x58e08a, 0, 0, 0, .5, .4], NVG = [0x1d5238, 0, 0, 0, .04, .3];
const CLOTH = [0x5b5642, 0, 0, 0, .05, .95], VEST = [0x2d2f28, 0, 0, 0, .05, .95], POUCH = [0x43432f, 0, 0, 0, .05, .95], HELM = [0x33363a, 0, 0, .1, .05, .6], GLOVE = [0x1f1f1d, 0, 0, 0, .05, .95], BOOT = [0x51462f, 0, 0, 0, .05, .95];
/* the holder's colour, off the sheet of flags: as plain side colour the game flakes it down to desert tan */
const SIDE = [0xc4c4c4, 0, 0, .2, .03, .6], side = (b, m) => { const n = m.P.length / 3, [u, v] = flagUV('team', .5, .5), g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(m.P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(m.Q, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(Array.from({ length: n * 2 }, (_, i) => i & 1 ? v : u), 2)); b._add(g, SIDE, 0, 0, 0, 1, 1, 1, { uv: 1 }); };

/* ---------------- surfaces ---------------- */
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const crs = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], uni = a => { const l = Math.hypot(...a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
/* triangles wound to face along the normals they are given */
const sheet = () => { const P = [], Q = []; return { P, Q, tri(a, b, c, n, m = n, o = n) { if (dot(crs(sub(b, a), sub(c, a)), add(add(n, m), o)) < 0) { [b, c] = [c, b];[m, o] = [o, m]; } P.push(...a, ...b, ...c); Q.push(...n, ...m, ...o); }, quad(a, b, c, d, n) { this.tri(a, b, c, n); this.tri(a, c, d, n); } }; };
const put = (b, m, col, o) => { if (!m.P.length) return; const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(m.P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(m.Q, 3)); b._add(g, col, 0, 0, 0, 1, 1, 1, o); };
/* F(u, v, d): any skin as a function, d metres off it. Joint between two points of it, row of rivets, patch of other paint */
const up = (F, u, v) => uni(sub(F(u, v, .05), F(u, v, 0)));
/* F.U, F.V: where its facets meet, so that whatever is laid on it bends where it does */
const knots = (F, p, q) => { const T = [0, 1]; [F.U, F.V].forEach((K, i) => { if (Math.abs(q[i] - p[i]) > 1e-6) for (const k of K || []) { const t = (k - p[i]) / (q[i] - p[i]); if (t > .002 && t < .998) T.push(t); } }); return T.sort((a, c) => a - c).filter((t, i) => !i || t - T[i - 1] > 1e-3); };
const joint = (m, F, p, q, w = .008, d = .012) => { let o = null; const f = (t, h) => F(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, h); for (const t of knots(F, p, q)) { const c = f(t, d), k = uni(sub(f(t, .05), f(t, 0))), s = uni(crs(k, uni(sub(f(t + .01, d), f(t - .01, d))))), a = add(c, s, w), z = add(c, s, -w); if (o) m.quad(o[0], a, z, o[1], k); o = [a, z]; } };
const rivets = (m, F, p, q, n, r = .014, d = .006) => { for (let i = 0; i < n; i++) { const t = (i + .5) / n, u = p[0] + (q[0] - p[0]) * t, v = p[1] + (q[1] - p[1]) * t, k = up(F, u, v), c = F(u, v, d), s = uni(crs(k, Math.abs(k[2]) < .9 ? [0, 0, 1] : [0, 1, 0])), y = crs(k, s); m.tri(add(c, s, r), add(add(c, s, -r * .5), y, r * .87), add(add(c, s, -r * .5), y, -r * .87), k); } };
const patch = (m, F, u0, u1, v0, v1, d = .008) => { const us = knots(F, [u0, v0], [u1, v0]).map(t => u0 + (u1 - u0) * t), vs = knots(F, [u0, v0], [u0, v1]).map(t => v0 + (v1 - v0) * t), g = us.map(u => vs.map(v => [F(u, v, d), up(F, u, v)])); for (let i = 1; i < us.length; i++) for (let j = 1; j < vs.length; j++) { const [a, A] = g[i - 1][j - 1], [c, C] = g[i][j - 1], [e, E] = g[i][j], [h, H] = g[i - 1][j]; m.tri(a, c, e, A, C, E); m.tri(a, e, h, A, E, H); } };
/* soot, dust and wear run out softly: the colour of the piece just added goes over into another, by f(x, y, z) from 0 to 1 */
const LIN3 = new THREE.Color(), tint = (b, col, f) => { const g = b.parts.get(b.cur).at(-1).attributes, p = g.position.array, c = g.color.array; LIN3.setHex(col); for (let i = 0; i < p.length; i += 3) { const k = Math.min(1, Math.max(0, f(p[i], p[i + 1], p[i + 2]))); c[i] += (LIN3.r - c[i]) * k; c[i + 1] += (LIN3.g - c[i + 1]) * k; c[i + 2] += (LIN3.b - c[i + 2]) * k; } };
const ease = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
/* cheap long rollers: a flat ridge each */
const ridge = (m, T, x0, x1, z, r) => { const n = uni(sub(T(0, 1, 0), T(0, 0, 0))), f = uni(sub(T(0, 0, 1), T(0, 0, 0))); m.quad(T(x0, r, z), T(x1, r, z), T(x1, 0, z + r), T(x0, 0, z + r), uni(add(n, f))); m.quad(T(x0, r, z), T(x1, r, z), T(x1, 0, z - r), T(x0, 0, z - r), uni(add(n, f, -1))); };

/* angles of n facets, from -1 to 2 turns */
const around = n => Array.from({ length: 3 * n }, (_, i) => (i - n) / n * TAU);

/* what is left of convex P outside convex H, in convex pieces, and the part inside */
const area = p => p.reduce((s, a, i) => { const c = p[(i + 1) % p.length]; return s + a[0] * c[1] - c[0] * a[1]; }, 0) / 2;
function minus(P, H) {
  const out = []; let q = P;
  for (let i = 0; i < H.length; i++) {
    const a = H[i], c = H[(i + 1) % H.length], f = p => (c[0] - a[0]) * (p[1] - a[1]) - (c[1] - a[1]) * (p[0] - a[0]);
    const cut = k => { const r = []; q.forEach((p, j) => { const n = q[(j + 1) % q.length], s = f(p) * k, t = f(n) * k; if (s >= -1e-9) r.push(p); if ((s > 1e-9 && t < -1e-9) || (s < -1e-9 && t > 1e-9)) { const u = s / (s - t); r.push([p[0] + (n[0] - p[0]) * u, p[1] + (n[1] - p[1]) * u]); } }); return r.length > 2 && Math.abs(area(r)) > 1e-6 ? r : null; };
    const o = cut(-1), k = cut(1); if (o) out.push(o); if (!k) return { out: [P] }; q = k;
  }
  return { out, in: q };
}
const N = 28, STEP = TAU / N;
/* the body's skin over stations zs with openings cut clean out of it: { p: convex outline of [z, angle], glass, d: how far off the
   skin the pane sits, rim: colour, deep, lip } */
function shell(b, R, zs, holes, col, o = {}) {
  const F = (z, a, d = 0) => { const p = [...onSkin(R, z, a, d), z]; if (o.bend) p[2] += o.bend(p); return p; }, nrm = (z, a) => { const n = uni(crs(sub(F(z, a + .12), F(z, a - .12)), sub(F(z - .08, a), F(z + .08, a)))), k = dot(n, sub(F(z, a), [0, at(R, z)[4], z])) < 0 ? -1 : 1; return n.map(v => v * k * (o.flip ? -1 : 1)); };
  const m = sheet(), g = new Map(), st = STEP * (o.step || 1), /* points on a cut edge stay on the straight line its neighbour draws, or light falls through between them */
    on = o.step ? (z, a) => { const i = Math.floor((a + HP) / st + 1e-6), a0 = i * st - HP, t = (a - a0) / st, p = F(z, a0), q = F(z, a0 + st); return p.map((v, k) => v + (q[k] - v) * t); } : F, lay = (s, p, d) => { const q = p.map(([z, a]) => [on(z, a, d), nrm(z, a)]); for (let i = 1; i < q.length - 1; i++) s.tri(q[0][0], q[i][0], q[i + 1][0], q[0][1], q[i][1], q[i + 1][1]); };
  F.n = nrm; F.U = R.map(r => r[0]); F.V = Array.from({ length: 57 }, (_, i) => (i - 14) * STEP);
  for (const h of holes) { if (area(h.p) < 0) h.p.reverse(); h.b = [0, 1].map(k => [Math.min(...h.p.map(p => p[k])), Math.max(...h.p.map(p => p[k]))]); }
  for (let k = 0; k < zs.length - 1; k++) for (let i = 0; i < Math.round(TAU / st); i++) {
    const a0 = -HP + i * st, a1 = a0 + st; let P = [[[zs[k], a0], [zs[k], a1], [zs[k + 1], a1], [zs[k + 1], a0]]];
    for (const h of holes) if (h.b[0][1] > zs[k + 1] && h.b[0][0] < zs[k] && h.b[1][1] > a0 && h.b[1][0] < a1) { const n = []; for (const p of P) { const r = minus(p, h.p); n.push(...r.out); if (r.in && h.glass && !o.flip) lay(g.get(h.glass) || g.set(h.glass, sheet()).get(h.glass), r.in, h.d ?? -.03); } P = n; }
    for (const p of P) lay(m, p, 0);
  }
  put(b, m, col); if (o.tint) for (const t of o.tint) tint(b, ...t); for (const [c, s] of g) { put(b, s, c); tint(b, 0x7f909c, (x, y) => .5 * (y < 1.9 ? ease(1.1, 1.85, y) : ease(2, 2.6, y))); } if (o.flip) return F;
  /* every opening has its thickness and a frame round it */
  const rims = new Map();
  for (const h of holes) if (h.rim) {
    const s = rims.get(h.rim) || rims.set(h.rim, sheet()).get(h.rim), c = h.p.reduce((q, p) => [q[0] + p[0] / h.p.length, q[1] + p[1] / h.p.length], [0, 0]), C = F(...c), w = h.lip ?? .03, E = [];
    h.p.forEach((p, i) => { const q = h.p[(i + 1) % h.p.length], T = knots(F, p, q); for (const t of T.slice(0, -1)) E.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]); });
    const big = ([z, a]) => { const x = z - c[0], y = (a - c[1]) * 1.3, l = Math.hypot(x, y) || 1; return [c[0] + x * (1 + w / l), c[1] + y * (1 + w / l) / 1.3]; };
    E.forEach((p, i) => { const q = E[(i + 1) % E.length], a = F(...p, .012), e = F(...q, .012), k = uni(sub(C, F(...p))); if (h.deep !== 0) s.quad(a, e, F(...q, -(h.deep ?? .08)), F(...p, -(h.deep ?? .08)), k); s.quad(a, e, F(...big(q), .012), F(...big(p), .012), nrm(...p)); });
  }
  for (const [c, s] of rims) put(b, s, c); return F;
}

/* sharp-edged unless told otherwise */
const box = (b, w, h, d, x, y, z, col, o) => b.box(w, h, d, x, y, z, col, { bevel: 0, ...o });

/* ---------------- people and guns ---------------- */
/* crewman: hips at p, looking along ry; helmet with its mask down and goggles, no face to be seen */
/* sleeve or trouser leg through the given points, its width changing from ring to ring like folded cloth */
function limb(b, pts, r, col) {
  const m = sheet(), n = 6, rows = pts.map((p, i) => { const t = uni(sub(pts[Math.min(pts.length - 1, i + 1)], pts[Math.max(0, i - 1)])), u = uni(crs(t, Math.abs(t[1]) > .8 ? [0, 0, 1] : [0, 1, 0])), v = crs(t, u); return Array.from({ length: n + 1 }, (_, k) => { const a = (k + i % 2 * .5) / n * TAU, d = add([u[0] * Math.cos(a), u[1] * Math.cos(a), u[2] * Math.cos(a)], v, Math.sin(a)); return [add(p, d, r[i]), d]; }); });
  for (let i = 1; i < rows.length; i++) for (let k = 0; k < n; k++) { const [a, c, d, e] = [rows[i - 1][k], rows[i - 1][k + 1], rows[i][k + 1], rows[i][k]]; m.tri(a[0], c[0], d[0], a[1], c[1], d[1]); m.tri(a[0], d[0], e[0], a[1], d[1], e[1]); }
  put(b, m, col); tint(b, 0x34352a, blot);
}
/* on both knees behind a door gun */
const kneel = [[[-.1, 0, 0], [-.13, -.34, .16], [-.13, -.36, -.26]], [[.1, 0, 0], [.13, -.34, .1], [.13, -.36, -.3]]];
const blot = (x, y, z) => Math.sin(x * 41 + y * 17) * Math.sin(z * 37 - y * 29 + 1) > .12 ? .75 : 0;
/* crewman: folded suit, dark vest with pouches and shoulder straps, belt, gloves, helmet with night glasses over a covered face */
function man(b, p, ry, o = {}) {
  const c = Math.cos(ry), s = Math.sin(ry), T = ([x, y, z]) => [p[0] + x * c + z * s, p[1] + y, p[2] - x * s + z * c], bx = (w, h, d, x, y, z, col, bv = 0, rx = 0) => box(b, w, h, d, ...T([x, y, z]), col, { ry, rx, bevel: bv }), ln = o.lean || 0, mid = (a, c, t) => a.map((v, i) => v + (c[i] - v) * t);
  b.loft([[-.08, .3, .24], [.04, .35, .26], [.25, .37, .26], [.46, .45, .25], [.56, .24, .18], [.62, .15, .15]].map(([t, w, d]) => ({ at: t, pts: S.sup(w, d, 2.6, 0, 0, 10) })), ...p, CLOTH, { axis: 'y', crease: 1.1, ry, rx: ln }); tint(b, 0x34352a, blot);
  bx(.36, .32, .32, 0, .31, ln * .3, VEST, o.legs === kneel || o.lite ? 0 : .045, ln); for (const k of [-.13, .13]) bx(.06, .16, .3, k, .5, ln * .48, VEST, 0, ln);
  if (!o.lite) { for (const k of [-.115, 0, .115]) bx(.095, .14, .07, k, .24, .185 + ln * .24, POUCH, 0, ln); bx(.24, .2, .09, 0, .36, -.18 + ln * .36, POUCH, 0, ln); bx(.39, .06, .31, 0, .05, ln * .05, GLOVE); bx(.07, .11, .1, .2, .0, .03, POUCH); }
  const hy = .74 - ln * .06, hz = .02 + ln * .7; b.sph(.14, ...T([0, hy, hz]), HELM, { seg: o.lite ? 7 : 9, sz: 1.14, ry }); bx(.16, .14, .13, 0, hy - .085, hz + .08, BLK, o.legs === kneel || o.lite ? 0 : .035); if (!o.lite) { bx(.2, .05, .06, 0, hy + .08, hz + .125, D, o.legs === kneel ? 0 : .02); for (const k of [-.135, .135]) bx(.04, .11, .1, k, hy - .02, hz, D); } const lens = sheet(); for (const k of [-.04, .04]) { b.cyl(.025, .1, ...T([k, hy + .02, hz + .19]), BLK, { rx: HP, ry, seg: 6 }); lens.quad(...[[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([u, v]) => T([k + u * .015, hy + .02 + v * .015, hz + .242])), [s, 0, c]); }
  put(b, lens, NVG);
  if (!o.lite) for (const [k, h] of [[-1, 0], [1, 1]]) { const H = (o.hands || [[-.12, .2, .42], [.12, .2, .42]])[h], U = [k * .19, .5, ln * .5], E = [k * .3, .25, .06 + ln * .3]; limb(b, [U, mid(U, E, .4), mid(U, E, .7), E, mid(E, H, .3), mid(E, H, .6), H].map(T), [.075, .077, .062, .066, .06, .048, .046], CLOTH); bx(.085, .08, .11, ...H, GLOVE); }
  if (o.legs) for (const [A0, K, F] of o.legs) { limb(b, [A0, mid(A0, K, .4), mid(A0, K, .75), K, mid(K, F, .35), mid(K, F, .65), F].map(T), [.1, .1, .083, .088, .082, .066, .07], CLOTH); bx(.13, .13, .06, K[0], K[1], K[2] + .075, VEST); bx(.1, .1, .26, F[0], F[1] - .02, F[2] + .05, BOOT); }
}
/* six-barrelled gun on its arm in a window, pointing along ry and a little down */
function minigun(b, x, y, z, ry) {
  const c = Math.cos(ry), s = Math.sin(ry), dip = .12, T = (u, v, w) => { const f = w * Math.cos(dip) + v * Math.sin(dip), h = -w * Math.sin(dip) + v * Math.cos(dip); return [x + u * c + f * s, y + h, z - u * s + f * c]; }, o = { rx: dip, ry };
  lat(b, [[.001, -.36], [.05, -.35], [.06, -.2], [.1, -.17], [.1, .1], [.075, .13], [.001, .13]], x, y, z, GUNM, { seg: 6, crease: .5, ...o });
  for (let i = 0; i < 6; i++) { const a = i / 6 * TAU, p = [Math.cos(a) * .042, Math.sin(a) * .042]; bar(b, T(...p, .1), T(...p, .74), .013, WORN, 4); }
  for (const w of [.3, .56]) b.cyl(.064, .035, ...T(0, 0, w), GUNM, { seg: 7, ry, rx: HP + dip }); lat(b, [[.052, .72], [.062, .7], [.066, .86], [.056, .86]], x, y, z, WORN, { seg: 8, crease: .5, ...o });
  box(b, .1, .1, .2, ...T(.04, .13, -.08), GUNM, { ...o, bevel: .02 }); box(b, .05, .14, .03, ...T(0, .16, .1), D, o); for (const k of [-1, 1]) bar(b, T(k * .07, .04, -.36), T(k * .07, -.1, -.42), .016, BLK, 5);
  for (const k of [-1, 1]) bar(b, T(k * .13, .02, 0), T(k * .1, -.3, -.04), .02, WORN, 5); b.cyl(.13, .07, ...T(0, -.34, -.04), D, { seg: 8 }); b.tube([T(-.1, -.02, -.06), T(-.26, -.16, -.12), T(-.3, -.42, -.3)], .045, DARK, { seg: 5, n: 5 });
}
/* belt-fed gun on a pintle */
function mg240(b, x, y, z, ry, dip = .1) {
  const c = Math.cos(ry), s = Math.sin(ry), T = (u, v, w) => { const f = w * Math.cos(dip) + v * Math.sin(dip), h = -w * Math.sin(dip) + v * Math.cos(dip); return [x + u * c + f * s, y + h, z - u * s + f * c]; }, o = { rx: dip, ry };
  box(b, .085, .12, .42, ...T(0, 0, -.06), GUNM, o); box(b, .07, .025, .2, ...T(0, .07, -.02), D, { ...o, bevel: 0 }); lat(b, [[.034, .15], [.034, .3], [.017, .33], [.016, .74], [.026, .75], [.026, .84], [.01, .84]], x, y, z, GUNM, { seg: 6, crease: .5, ...o });
  box(b, .13, .17, .22, ...T(.13, -.06, -.02), A(0x4a5038, 0, .9), o); for (const k of [-.05, .05]) box(b, .026, .11, .03, ...T(k, -.01, -.31), BLK, o); bar(b, T(0, -.06, .02), [x, y - .3, z], .022, D, 6);
}

/* ---------------- rotors ---------------- */
/* three-bladed head: each arm with its flapping pin across, a yellow band, the upright lag pin in its two caps, damper and pitch
   link. All of it stays inside a seventh of the radius, which is what is still drawn when the blades are a blur. */
function head(b, name, y, z, dir, a0) {
  const R = 9.144, C = .81; b.part(name, [0, y, z]); box(b, .001, .001, .001, 0, y, z, D);
  lat(b, [[.17, -.45], [.17, -.24], [.3, -.21], [.3, -.16], [.19, -.14], [.25, -.09], [.25, .07], [.15, .09], [.13, .15], [.001, .16]], 0, y, z, D, { axis: 'y', seg: 12, crease: .5 });
  const fo = ([r, k, sw, t, l = 0]) => ({ at: r * R, pts: naca(dir * (sw - .3 * k) * C, k * C, t, .02 - .36 * r * r + l, dir, 0, 0, 1, 5) });
  for (let i = 0; i < 3; i++) {
    const a = a0 + i * TAU / 3, c = Math.cos(a), s = Math.sin(a), T = (r, t, v) => [r * c + t * s, y + v, z - r * s + t * c], o = { ry: a };
    cv(b, [[.18, .13, .1], [.18, -.13, .1], [.18, .13, -.1], [.18, -.13, -.1], [.9, .085, .075], [.9, -.085, .075], [.9, .085, -.09], [.9, -.085, -.09]].map(q => T(...q)), D, { bv: .025 });
    b.cyl(.075, .44, ...T(.36, 0, 0), DARK, { rx: HP, ry: a, seg: 7 }); b.cyl(.098, .035, ...T(.72, 0, -.005), YEL, { rz: HP, ry: a, seg: 8 });
    b.cyl(.1, .28, ...T(1.0, 0, -.01), DARK, { seg: 7 }); for (const v of [.14, -.16]) { b.cyl(.135, .055, ...T(1.0, 0, v), D, { seg: 7 }); box(b, .045, .045, .05, ...T(1.08, .08 * dir, v), YEL, o); } b.cyl(.05, .02, ...T(1.0, 0, .175), BARE, { seg: 5 });
    bar(b, T(.4, -.2 * dir, .03), T(.98, -.2 * dir, .0), .036, DARK, 6); bar(b, T(.46, .2 * dir, -.3), T(.5, .2 * dir, -.02), .026, DARK, 5); box(b, .05, .05, .05, ...T(.5, .2 * dir, .03), YEL, o); box(b, .22, .06, .1, ...T(.84, .14 * dir, -.05), D, o); bar(b, T(1.0, 0, -.01), T(1.26, 0, -.012), .1, D, 6);
    const l = [[.137, .28, 0, .6], [.2, .3, 0, .52], [.25, .62, .02, .24], [.285, 1, .02, .14], [.6, 1, 0, .12], [.93, 1, 0, .1], [1, .7, -.2, .08]].map(fo); b.loft(l.slice(0, 6), 0, y, z, [0x2a2f35, 0, 0, .1, 0, .68], { axis: 'x', ry: a, crease: 1 }); b.loft(l.slice(5), 0, y, z, DARK, { axis: 'x', ry: a, crease: 1 });
  }
}

Object.assign(HELI, {
  mh47g(b) {
    const fr = spl([[7.9, .3, .12, .14, 1.6, 2.2, 2.2], [7.8, .92, .3, .36, 1.58, 2.2, 2.4], [7.58, 1.46, .46, .52, 1.56, 2.2, 2.6], [7.3, 1.84, .56, .62, 1.55, 2.3, 2.9], [7.08, 2.02, .64, .66, 1.55, 2.4, 3.1], [6.64, 2.28, 1.16, .74, 1.62, 2.5, 3.5], [6.4, 2.4, 1.22, .84, 1.7, 2.6, 3.8], [6.0, 2.56, 1.23, .95, 1.8, 2.6, 4], [5.4, 2.68, 1.24, 1.08, 1.92, 2.6, 4.4], [4.6, 2.7, 1.25, 1.12, 1.95, 2.6, 4.6], [-4.4, 2.7, 1.25, 1.12, 1.95, 2.6, 4.6], [-5.4, 2.69, 1.24, 1.1, 1.95, 2.7, 4.6], [-6.2, 2.66, 1.23, 1.08, 1.95, 2.9, 4.4], [-7.0, 2.6, 1.16, 1.0, 1.95, 3.0, 4.2], [-7.6, 2.5, .98, .9, 1.95, 2.9, 4], [-7.95, 2.38, .79, .8, 1.95, 2.8, 3.6]], 2);
    const an = (z, y) => { const [, , u, d, c, eu, el] = at(fr, z), q = y - c; return q > 0 ? Math.asin(Math.min(1, q / u) ** (eu / 2)) : -Math.asin(Math.min(1, -q / d) ** (el / 2)); };
    const q4 = (l, s) => l.map(([z, y]) => [z, s > 0 ? an(z, y) : PI - an(z, y)]), win = (s, l, o) => ({ p: q4(l, s), rim: D, ...o }), arch = (l, s) => l.map(([z, a]) => [z, s > 0 ? a : PI - a]);
    const round = (z, y, r, o) => [1, -1].map(s => ({ p: Array.from({ length: 10 }, (_, i) => { const t = i / 10 * TAU, Z = z + Math.cos(t) * r, a = an(z, y + Math.sin(t) * r); return [Z, s > 0 ? a : PI - a]; }), rim: BLK, deep: 0, lip: .04, ...o }));

    /* ---- body: windows, doors and the whole tail cut open ---- */
    const CUT = [[-5.06, .8], [-5.1, 1.1], [-5.6, 1.36], [-6.15, 1.64], [-6.65, 1.88], [-7.2, 2.1], [-7.7, 2.3], [-7.96, 2.4]], holes = [];
    for (let i = 0; i < CUT.length - 1; i++) for (const s of [1, -1]) { const [p, q] = [CUT[i], CUT[i + 1]], e = s > 0 ? -HP - .01 : 3 * HP + .01; holes.push({ p: [[p[0], e], ...q4([p, q], s), [q[0], e]] }); }
    holes.push({ p: [[7.05, HP - .27], [7.05, HP + .27], [6.7, HP + .27], [6.7, HP - .27]], rim: D, lip: .025, deep: .06 });
    for (const s of [1, -1]) {
      holes.push({ p: arch([[7.05, HP - .33], [6.7, HP - .33], [6.5, .9], [6.87, .54]], s), rim: D, lip: .025, deep: .06 }, { p: arch([[6.61, HP - .37], [6.42, .87], [6.13, .77], [6.17, 1.12]], s), rim: D, glass: GL, d: -.01, lip: .02 });
      holes.push(win(s, [[6.76, 1.98], [6.5, 2.55], [6.39, 2.57], [6.52, 1.98]], { lip: .022 }), win(s, [[6.46, 1.98], [6.33, 2.57], [6.08, 2.48], [6.2, 1.99]], { glass: GL, d: -.01, lip: .022 }));
      holes.push(win(s, [[7.42, 1.44], [7.0, 1.84], [6.95, 1.26], [7.14, 1.1]], { glass: GL, d: .015, lip: .03 }), win(s, [[6.88, 1.84], [6.46, 1.85], [6.52, 1.26], [6.88, 1.24]], { glass: GL, d: -.01, lip: .03 }));
      holes.push(win(s, [[-2.74, 1.9], [-2.74, 2.45], [-3.58, 2.45], [-3.58, 1.9]], { rim: L, lip: .03, deep: .1 }));
    }
    holes.push(win(1, [[5.5, 1.74], [5.5, 2.6], [4.84, 2.6], [4.84, 1.74]], { rim: L, deep: .1 }), win(-1, [[5.2, 1.62], [5.2, 2.68], [4.38, 2.68], [4.38, 1.62]], { rim: L, deep: .1 }));
    for (const z of [2.78, .86, -1.12]) holes.push(...round(z, 2.17, .2));
    /* seen from above the end of the tail is round: its corners lie further forward */
    const bend = p => .66 * ease(-6.2, -7.95, p[2]) * Math.min(1, Math.abs(p[0]) / 1.15) ** 2, soiled = (x, y, z) => .62 * ease(-5.6, -7.3, z) * ease(.7, 1.15, Math.abs(x)) * ease(2.3, 2.75, y), zs = fr.map(r => r[0]), F = shell(b, fr, zs, holes, M, { bend, tint: [[0x15171a, soiled], [0x575146, (x, y) => .55 * ease(1.25, .8, y)], [0x59626b, (x, y, z) => .4 * ease(2.85, 3.15, y) * ease(-4.4, -2.6, z)]] }), LR = fr.map(r => [r[0], r[1] - .18, Math.max(.02, r[2] - .08), Math.max(.02, r[3] - .08), ...r.slice(4)]);
    shell(b, LR, zs.filter(z => z <= 7.3 && z >= 5.9), holes, COCK, { flip: 1, step: 2 }); const G = shell(b, LR, zs.filter(z => z <= 6), holes, LIN, { bend, flip: 1, step: 2 });
    { const m = sheet(); for (let i = 0; i < N; i++) { const f = k => F.n(7.9, k * STEP); m.tri([0, 1.6, 7.94], F(7.9, i * STEP), F(7.9, (i + 1) * STEP), [0, 0, 1], f(i), f(i + 1)); } put(b, m, M); }
    /* thick frame round the open tail, one bead from sill to sill over the top */
    { const m = sheet(), w = sheet(), E = CUT.slice(1).map(([z, y]) => [Math.max(z, -7.95), an(z, y)]), way = [...E, ...E.slice().reverse().map(([z, a]) => [z, PI - a])], ring = [way[0]];
      for (let i = 1; i < way.length; i++) for (const t of knots(F, way[i - 1], way[i]).slice(1)) ring.push([way[i - 1][0] + (way[i][0] - way[i - 1][0]) * t, way[i - 1][1] + (way[i][1] - way[i - 1][1]) * t]);
      /* a bead of three faces: out over the skin, the blunt edge, back inside */
      const row = p => { const c = F(...p), n = up(F, ...p), d = p[0] < -7.94 ? [0, 0, -1] : uni([0, -.9, -.45]); return [F(p[0] + .06, p[1], .02), add(add(c, n, .035), d, .02), add(add(c, n, -.05), d, .03), add(c, n, -.14), n, d]; };
      for (let i = 1; i < ring.length; i++) { const p = row(ring[i - 1]), q = row(ring[i]); for (let k = 0; k < 3; k++) (k < 2 ? w : m).quad(p[k], q[k], q[k + 1], p[k + 1], k ? k > 1 ? uni(add(p[5], p[4], -1)) : p[5] : p[4]); } put(b, m, RIB); put(b, w, D); }

    /* ---- its surface: frames, stringers, rivets, repaired and faded panels ---- */
    { const m = sheet(), panes = [[[7.05, HP - .27], [7.05, HP + .27], [6.7, HP + .27], [6.7, HP - .27], .24, .02]];
      for (const s of [1, -1]) { const q = (l, ...o) => [...l.map(([z, a]) => [z, s > 0 ? a : PI - a]), ...o], y = l => l.map(([z, v]) => [z, an(z, v)]);
        panes.push(q([[7.05, HP - .33], [6.87, .54], [6.5, .9], [6.7, HP - .33]], .24, .02), q(y([[7.14, 1.1], [6.95, 1.26], [7.0, 1.84], [7.42, 1.44]]), .3, .006), q(y([[6.88, 1.24], [6.52, 1.26], [6.46, 1.85], [6.88, 1.84]]), .26, .006), q(y([[6.46, 1.98], [6.2, 1.99], [6.08, 2.48], [6.33, 2.57]]), .3, .006)); }
      for (const [a, c, d, e, k, h] of panes) { const mix = (p, q, t) => [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t], n = 3; for (let i = 0; i < n; i++) { const [t, u] = [i / n, (i + 1) / n], lo = (p, q, v) => mix(p, q, 1 - k * (.7 + .6 * v)), P = v => [mix(lo(a, e, v), lo(c, d, v), v), mix(e, d, v)], [p, q] = [P(t), P(u)]; m.quad(F(...p[0], -h), F(...q[0], -h), F(...q[1], -h), F(...p[1], -h), up(F, ...p[0])); } }
      put(b, m, SKY); }
    const J = sheet(), V = sheet(), fade = sheet(), fresh = sheet(), oil = sheet(), both = f => { for (const s of [1, -1]) f(s, a => s > 0 ? a : PI - a); };
    for (let z of [5.74, 4.62, 3.55, 1.85, -.1, -2.55, -4.4, -5.45]) both((s, a) => { if (z === 4.62 && s < 0) z = 4.12; const lo = z < -5 ? an(z, 1.42) : z > 4.5 ? -.7 : .02; joint(J, F, [z, a(lo)], [z, a(1.26)]); rivets(V, F, [z + .04, a(lo)], [z + .04, a(1.26)], 11); });
    for (const [y, z0, z1] of [[2.53, 4.6, -4.4], [2.88, 5.7, -6.9]]) both((s, a) => { const f = z => a(an(z, y)); joint(J, F, [z0, f(z0)], [z1, f(z1)]); rivets(V, F, [Math.min(z0, 4.6), f(0)], [Math.max(z1, -4.4), f(0)], 24); });
    joint(J, F, [7.42, -.9], [7.42, PI + .9]); rivets(V, F, [7.36, -.7], [7.36, PI + .7], 18); rivets(V, F, [6.6, HP - .3], [6.6, HP + .3], 7);
    both((s, a) => {
      patch(fade, F, 3.5, 1.9, a(.62), a(.98)); patch(fresh, F, -.14, -2.5, a(.6), a(.98)); patch(fade, F, -4.44, -5.4, a(.5), a(.95)); patch(fresh, F, 4.05, 3.3, a(.32), a(.56)); patch(fade, F, 7.36, 7.12, a(.32), a(.72)); patch(fade, F, .3, -.5, a(.1), a(.3));
      if (s < 0) patch(fresh, F, -5.5, -6.1, a(.24), a(.62)); else patch(fade, F, 6.05, 5.78, a(-.5), a(.2));
      /* soot under the exhausts, oil run down from both rotor posts */
      joint(oil, F, [3.95, a(1.24)], [3.88, a(.72)], .03, .014); joint(oil, F, [4.3, a(1.2)], [4.26, a(.9)], .018, .014);
    });
    const walk = sheet(); both((s, a) => patch(walk, F, 3.7, -2.7, a(1.0), a(1.29), .006)); put(b, walk, A(0x272b30, 0, .98));
    /* round windows: bulging panes that catch the sky */
    for (const z of [2.78, .86, -1.12]) both((s, a) => { const u = a(an(z, 2.17)), p = F(z, u, -.012), n = up(F, z, u); lat(b, [[.222, 0], [.165, z < 0 ? .1 : .05], [.001, z < 0 ? .13 : .07]], ...p, BUB, { ry: Math.atan2(n[0], n[2]), rx: -Math.asin(n[1]), seg: 10, crease: 1.4 }); });

    /* ---- rotor posts ---- */
    /* front one: upright, with a rounded cap reaching far back over an air outlet; tail one: raked in front, a flat strip behind */
    const post = (rows, sh, col, warp) => { const K = (y, t, d = 0) => { const r = at(rows.map(q => [-q[0], ...q.slice(1)]), -y), s = t < 0 ? -1 : 1, u = Math.abs(t), h = v => { let i = 1; while (i < sh.length - 1 && sh[i][0] < v) i++; const [p, q] = [sh[i - 1], sh[i]], k = Math.min(1, Math.max(0, (v - p[0]) / (q[0] - p[0]))); return p[1] + (q[1] - p[1]) * k; }, W = r[3] / 2, X = h(u) * W, Z = r[1] + (r[2] - r[1]) * u, dx = (h(u + .02) - h(u - .02)) * W, dz = (r[2] - r[1]) * .04, l = Math.hypot(dx, dz) || 1, p = [s * (X - dz / l * d), y, Z + dx / l * d]; return warp ? warp(...p) : p; };
      const pts = [...sh.map(q => [q[0], q[1]]), ...sh.slice(1, -1).reverse().map(q => [q[0], -q[1]])]; if (sh[sh.length - 1][1] > .01) pts.splice(sh.length, 0, [1, -sh[sh.length - 1][1]]);
      b.loft(rows.map(([y, f, r, w]) => ({ at: y, pts: pts.map(([t, h]) => [h * w / 2, f + (r - f) * t]) })), 0, 0, 0, col, { axis: 'y', crease: .9, warp }); K.U = rows.map(q => q[0]); K.V = [...sh.slice(1).map(q => -q[0]).reverse(), ...sh.map(q => q[0])]; return K; };
    const egg = [[0, 0], [.02, .3], [.06, .52], [.14, .78], [.26, .95], [.42, 1], [.6, .94], [.76, .8], [.88, .58], [.96, .32], [1, 0]], fin = [[0, 0], [.015, .2], [.05, .38], [.12, .6], [.24, .86], [.4, 1], [.72, 1], [.84, .93], [1, .33]];
    const capped = (x, y, z) => [x, y + (z < 5.5 ? (z - 5.5) * .185 * ease(3.35, 3.86, y) : 0), z];
    const K1 = post([[2.6, 6.62, 3.2, 1.5], [2.95, 6.56, 3.4, 1.26], [3.18, 6.52, 3.62, 1.16], [3.28, 6.5, 4.02, 1.1], [3.46, 6.5, 4.22, 1.08], [3.84, 6.5, 4.24, 1.12], [3.88, 6.46, 4.05, 1.2], [3.94, 6.42, 3.98, 1.24], [4.0, 6.36, 4.06, 1.16], [4.06, 6.1, 4.6, .8]], egg, M, capped);
    /* its sides are black behind the exhausts, dull and pale near the top */
    const K2 = post([[2.7, -2.76, -7.72, 1.55], [3.0, -2.81, -7.7, 1.38], [3.35, -2.88, -7.66, 1.24], [3.95, -2.97, -7.58, 1.17], [4.4, -3.05, -7.52, 1.15], [4.66, -3.2, -7.49, 1.14], [4.84, -3.4, -7.46, 1.12], [4.98, -3.68, -7.42, 1.1], [5.08, -4.02, -7.32, 1.08], [5.2, -4.45, -7.02, 1.05], [5.33, -4.9, -6.7, .98]], fin, M); tint(b, 0x15171a, (x, y, z) => .75 * ease(-6.0, -7.4, z) * ease(4.3, 3.8, y)); const te = (y, d = 0) => K2(y, 1)[2] - d;
    for (const [y, z, k] of [[4.07, 5.93, .94], [5.42, -5.93, .96]]) lat(b, [[.5, -.2], [.61, -.12], [.65, -.02], [.6, .06], [.34, .1], [.001, .1]].map(q => [q[0] * k, q[1] * k]), 0, y, z, M, { axis: 'y', seg: 18, crease: 1 });
    both(s => {
      joint(J, K1, [3.0, s * .2], [3.84, s * .2]); rivets(V, K1, [3.0, s * .215], [3.84, s * .215], 9);
      joint(J, K1, [3.24, s * .03], [3.24, s * .2]); rivets(V, K1, [3.21, s * .03], [3.21, s * .2], 6); rivets(V, K1, [3.92, s * .2], [3.92, s * .97], 14);
      for (const t of [.3, .52, .82]) { joint(J, K2, [3.1, s * t], [t < .4 ? 4.9 : 5.2, s * t]); rivets(V, K2, [3.1, s * (t + .012)], [t < .4 ? 4.9 : 5.2, s * (t + .012)], 11); }
      for (const y of [3.95, 4.4]) { joint(J, K2, [y, s * .08], [y, s * .98]); rivets(V, K2, [y + .035, s * .1], [y + .035, s * .97], 20); }
      patch(fade, K2, 3.98, 4.47, s * .53, s * .81); patch(fade, K2, 3.4, 3.92, s * .33, s * .5);
       for (const [t, y] of [[.55, 4.2], [.6, 4.55], [.47, 4.4]]) joint(oil, K2, [5.2, s * t], [y, s * (t + .004)], .02, .014);
      const m = sheet(), chip = sheet(); patch(m, K2, 4.46, 4.78, 0, s * .985, .026); patch(m, K2, 4.93, 5.2, 0, s * .03, .026); if (s > 0) m.quad([.185, 4.46, te(4.46, .026)], [-.185, 4.46, te(4.46, .026)], [-.185, 4.78, te(4.78, .026)], [.185, 4.78, te(4.78, .026)], [0, .13, -.99]); side(b, m); for (const [y, t, w, h] of [[4.46, .1, .02, .03], [4.46, .27, .035, .022], [4.755, .34, .025, .025], [4.46, .52, .02, .035], [4.75, .6, .04, .03], [4.46, .74, .03, .025], [4.6, .82, .008, .06], [4.74, .9, .025, .04], [4.46, .93, .02, .03]]) patch(chip, K2, y, y + h, s * t, s * (t + w), .036); put(b, chip, D);
      /* formation light strips: one a side on the post's shoulder, one a side along the edge of the roof */
      const g0 = sheet(), a = v => s > 0 ? v : PI - v; joint(g0, K2, [5.0, s * .42], [5.0, s * .6], .032, .026); joint(g0, F, [1.6, a(.96)], [.8, a(.96)], .032, .022); put(b, g0, GLOW);
      /* air outlets under the front cap, cooler intake with its slats in the raked front edge */
      const g = sheet(), f = sheet(); patch(g, K1, 3.6, 3.77, s * .24, s * .41, .01); patch(g, K2, 3.42, 3.92, s * .02, s * .13, .008); for (const y of [3.42, 3.55, 3.68, 3.81, 3.92]) joint(f, K2, [y, s * .015], [y, s * .135], .014, .03); joint(f, K2, [3.42, s * .135], [3.92, s * .135], .016, .03); for (const y of [3.59, 3.78]) joint(f, K1, [y, s * .23], [y, s * .42], .014, .012); for (const t of [.23, .42]) joint(f, K1, [3.59, s * t], [3.78, s * t], .014, .012); put(b, g, HOLE); put(b, f, WORN);
      /* hand grips up the tail post, box and lamp on it */
      for (const y of [3.5, 4.1]) { const p = K2(y, s * .9, .07), q = K2(y, s * .9, 0), r = K2(y, s * .84, .07), t = K2(y, s * .84, 0); rail(b, [q, p, r, t], .014, WORN, 3); }
      box(b, .07, .34, .2, ...K2(4.72, s * .7, .03), D, { bevel: .015 }); box(b, .03, .12, .06, ...K2(4.68, s * .72, .07), PALE); lat(b, [[.001, .1], [.05, .1], [.07, .06], [.07, -.03], [.001, -.03]], ...K2(4.28, s * .72, .03), WORN, { axis: 'x', seg: 8 });
      /* missile warners: two a side on the tail strip, two a side on the front post */
      for (const [y, r] of [[4.2, .07], [3.82, .1]]) { const p = K2(y, s * .97, -.06); lat(b, [[r, -.14], [r, .1], [r * .8, .12], [.001, .12]], ...p, D, { rx: 0, ry: PI - s * .75, seg: 8, crease: .5 }); lat(b, [[r * .7, .125], [.001, .14]], ...p, y > 4.2 ? BLK : LENS, { ry: PI - s * .75, seg: 8 }); }
      for (const [x, y, z, r] of [[.44, 3.08, 6.46, .095]]) { lat(b, [[r, -.16], [r, .09], [r * .85, .11], [.001, .11]], s * x, y, z, D, { ry: s * .5, seg: 8, crease: .5 }); lat(b, [[r * .72, .115], [.001, .135]], s * x, y, z, LENS, { ry: s * .5, seg: 8 }); }
    });
    { const m = sheet(); box(b, .4, .24, .06, 0, 3.42, 6.5, D, { bevel: .015 }); box(b, .34, .18, .02, 0, 3.42, 6.535, [0x8b979c, 0, 0, .85, 0, .12]); box(b, .012, .18, .012, -.06, 3.42, 6.55, D);
      /* tail strip: formation lights, cooling screens, the auxiliary engine's pipe over a shelf with three warners */
      box(b, .05, .16, .02, .02, 4.93, te(4.93, .004), PALE); for (const y of [3.42, 3.66]) { box(b, .3, .19, .02, 0, y, te(y, -.002), HOLE); for (let i = -2; i < 3; i++) box(b, .31, .012, .02, 0, y + i * .038, te(y, .01), WORN); }
      lat(b, [[.085, .2], [.1, -.14], [.085, -.14], [.07, .1], [.001, .1]], 0, 3.12, -7.76, A(0x5a4b3e, .35, .55), { seg: 12, crease: .5, rx: -.45 }); cv(b, [[-.27, 2.93, -7.66], [.27, 2.93, -7.66], [-.3, 2.93, -8.02], [.3, 2.93, -8.02], [-.27, 2.87, -7.66], [.27, 2.87, -7.66], [-.3, 2.89, -8.02], [.3, 2.89, -8.02]], D, { bv: .008 }); cv(b, [[-.2, 2.87, -7.66], [.2, 2.87, -7.66], [-.18, 2.85, -7.88], [.18, 2.85, -7.88], [-.2, 2.56, -7.76], [.2, 2.56, -7.76], [-.16, 2.58, -8.00], [.16, 2.58, -8.00]], M, { bv: .02 }); for (const [x, y] of [[-.1, 2.79], [.1, 2.79], [0, 2.67]]) lat(b, [[.06, -.04], [.06, .02], [.035, .055], [.001, .06]], x, y, -7.95, D, { rx: PI, seg: 6 });
      b.cyl(.07, .1, 0, 5.36, -6.62, WORN, { seg: 10 }); b.cyl(.045, .09, 0, 5.43, -6.62, RED, { seg: 8 }); }

    /* ---- roof: shaft tunnel in lifted covers, aerials ---- */
    b.loft([[3.9, .46, .24], [3.6, .56, .3], [-2.9, .56, .3], [-3.2, .5, .3]].map(([z, w, h]) => ({ at: z, pts: S.rr(w, h, .09, 3.08 + h / 2, 0, 2) })), 0, 0, 0, DARK, { crease: 1 }); for (const z of [2.7, 1.5, .3, -.9, -2.1]) { box(b, .585, .33, .035, 0, 3.225, z, D, { bevel: 0 }); for (const s of [1, -1]) box(b, .03, .05, .09, s * .29, 3.2, z - .3, WORN); }
    for (const z of [3.3, 2.1, .9, -.3, -1.5, -2.6]) box(b, .572, .312, .012, 0, 3.23, z, PALE, { bevel: 0 });
    /* bent rod aerials on their blades, shark fins, whips, loops */
    for (const [x, z] of [[.42, 3.05], [.42, 1.6], [.42, .15], [.42, -2.35]]) { cv(b, [[-.012, 0, .09], [.012, 0, .09], [-.012, 0, -.09], [.012, 0, -.09], [-.01, .46, .05], [.01, .46, .05], [-.01, .46, -.06], [.01, .46, -.06]].map(q => [q[0] + x, 3.12 + q[1], q[2] + z]), D, { bv: 0 }); bar(b, [x, 3.57, z + .04], [x, 3.55, z - .52], .013, D, 5); box(b, .12, .02, .4, x, 3.13, z, D, { bevel: 0 }); }
    for (const [x, z] of [[-.42, 2.55], [.42, 2.35], [-.42, -1.2]]) cv(b, [[-.03, 0, .2], [.03, 0, .2], [-.03, 0, -.22], [.03, 0, -.22], [-.012, .17, -.02], [.012, .17, -.02], [-.012, .17, -.2], [.012, .17, -.2]].map(q => [q[0] + x, 3.12 + q[1], q[2] + z]), D, { bv: 0 });
    for (const [x, z] of [[-.42, 1.7], [-.42, -.4]]) { bar(b, [x, 3.1, z], [x, 3.62, z], .016, D, 5); b.torus(.11, .016, x, 3.5, z, D, { seg: 8, ry: HP }); } for (const [x, z] of [[-.42, 3.4], [.42, .9], [.42, -.9], [-.42, -2.1]]) bar(b, [x, 3.1, z], [x, 3.42, z], .02, WORN, 5);
    /* long rod aerial down the left side on slanted struts */
    { const X = 1.62, Y = 2.8; rail(b, [[1.28, 2.78, 5.52], [X, Y, 5.4], [X, Y, -1.0]], .016, D, 5); for (const z of [5.35, 4.1, 3.0, 1.9, .8, -.3]) { bar(b, [X, Y, z], [1.24, 2.84, z], .012, D, 4); bar(b, [X, Y, z], [1.33, 2.4, z - .8], .009, D, 4); box(b, .04, .04, .05, X, Y, z, WORN); } }

    /* ---- inside ---- */
    box(b, 2.3, .06, 9.95, 0, .95, -.05, DECK, { bevel: 0 }); { const m = sheet(), P = (u, v, d = 0) => [v, .981 + d, u]; for (const x of [-.72, -.36, 0, .36, .72]) joint(m, P, [3, x], [-5, x], .012); put(b, m, [0x6a6f6a, 0, 0, .5, .03, .4]); }
    for (const x of [-.54, .54]) { box(b, .36, .03, 7.0, x, .995, -1.45, RIB); { const m = sheet(), T = (u, v, w) => [u, 1.01 + v, w]; for (let i = 0; i < 17; i++) ridge(m, T, x - .15, x + .15, 1.9 - i * .4, .03); put(b, m, WORN); } }
    for (const z of [2.0, .2, -1.6, -2.6, -4.3, -5.5, -6.6]) { const m = sheet(), lo = z < -5 ? an(z, CUT.find(c => c[0] < z)[1] - .02) : -.55, n = 8; for (let i = 0; i < n; i++) { const p = lo + (PI - 2 * lo) * i / n, q = lo + (PI - 2 * lo) * (i + 1) / n, k = up(G, z, (p + q) / 2).map(v => -v), a = G(z, p, -.07), c = G(z, q, -.07); m.quad(a, c, add(c, [0, 0, .07]), add(a, [0, 0, .07]), k); m.quad(a, c, G(z, q), G(z, p), [0, 0, -1]); } put(b, m, RIB); }
    b.sym(s => {
      /* seats folded up along the walls, straps, light strips, pipes under the roof */
      for (const [d, z, col] of [[2.3, 1.05, WEB], [1.9, -1.05, SEAT], [1.4, -2.7, WEB]]) { box(b, .05, .5, d, s * 1.02, 1.42, z, col, { bevel: 0, rz: s * .12 }); box(b, .04, .42, d, s * 1.13, 2.0, z, col, { bevel: 0 }); } for (let i = 0; i < 5; i++) box(b, .025, 1.1, .05, s * 1.06, 1.72, 1.9 - i * 1.15, BLK, { bevel: 0, rz: s * .08 }); bar(b, [s * .98, 1.68, 2.3], [s * .98, 1.68, -3.5], .025, BARE, 5); bar(b, [s * 1.0, 1.18, 2.3], [s * 1.0, 1.18, -3.5], .025, BARE, 5);
      for (const z of [3, 1, -1, -3, -5]) box(b, .06, .035, .5, s * .62, 2.93, z, LAMP, { bevel: 0 }); rail(b, [[s * .86, 2.78, 4], [s * .86, 2.78, -5.4], [s * .84, 2.72, -7.2]], .025, RIB, 5); rail(b, [[s * 1.14, 1.5, -4.6], [s * 1.15, 1.95, -5.5], [s * 1.08, 2.3, -6.6]], .03, RIB, 5);
      box(b, .2, .34, .5, s * 1.02, 2.2, -5.0, [0x4a514c, 0, 0, .2, .04, .7]); b.cyl(.07, .4, s * 1.06, 1.75, -4.75, s > 0 ? A(0x8c1f18, .2, .5) : RIB, { seg: 8 });
      /* cockpit end: bulkhead with the way through, racks behind the pilots */
       box(b, .5, .7, .4, s * .92, 1.4, 5.3, [0x2c312f, 0, 0, .1, .03, .8]); box(b, .3, .1, .02, s * .76, 2.3, 5.68, SCREEN);
      box(b, .46, .74, .1, s * .54, 1.95, 5.98, BLK, { bevel: .03 }); man(b, [s * .54, 1.68, 6.18], 0, { lite: 1 });
    });
    { const m = sheet(), w = sheet(), n = 24, P = i => G(5.72, i / n * TAU), Q = p => [Math.max(-.4, Math.min(.4, p[0])), Math.max(.98, Math.min(2.7, p[1])), 5.72]; for (let i = 0; i < n; i++) { const p = P(i), q = P(i + 1); m.quad(p, q, Q(q), Q(p), [0, 0, -1]); w.quad(p, q, Q(q), Q(p), [0, 0, 1]); } put(b, m, LIN); put(b, w, COCK); }
    box(b, 1.9, .24, .26, 0, 1.86, 6.86, BLK, { bevel: .05 }); box(b, .3, .5, .6, 0, 1.6, 6.4, BLK, { bevel: .04 }); box(b, .36, .1, .03, 0, 2.74, 6.42, SCREEN); for (const x of [-.75, -.4, .4, .75]) box(b, .26, .16, .02, x, 1.93, 6.72, SCREEN, { rx: .3 });

    /* ---- ramp, let down to the height of the deck and a little lower ---- */
    const dr = -.11, H = [0, .93, -5.03], Rm = (x, y, z) => [x, H[1] + y * Math.cos(dr) - z * Math.sin(dr), H[2] + y * Math.sin(dr) + z * Math.cos(dr)], rb = (w, h, d, x, y, z, col, bv = 0) => box(b, w, h, d, ...Rm(x, y, z), col, { rx: dr, bevel: bv });
    b.loft([[-.02, 2.1, .14], [-.4, 2.24, .3], [-1.0, 2.26, .42], [-1.6, 2.2, .42], [-1.96, 2.1, .34], [-2.06, 2.02, .24]].map(([z, w, h]) => { const p = [[w / 2, 0], [w / 2, -.12]]; for (let i = 1; i < 8; i++) { const t = i / 8 * PI, c = Math.cos(t); p.push([Math.sign(c) * Math.abs(c) ** .55 * (w / 2 - .02), -.12 - Math.sin(t) ** .6 * (h - .12)]); } p.push([-w / 2, -.12], [-w / 2, 0]); return { at: z, pts: p }; }), ...H, M, { rx: dr, crease: .6 });
    /* middle one of its three end flaps folded out, clear of the ropes to both sides; the outer two lie on top */
    rb(.7, .05, .66, 0, -.03, -2.42, WORN); rb(.6, .012, .56, 0, .0, -2.42, DECK); for (const x of [-.24, 0, .24]) rb(.05, .02, .54, x, .012, -2.42, WORN); for (const x of [-.31, .31]) rb(.045, .03, .1, x, .012, -2.68, EDGE);
    rb(2.04, .03, 1.98, 0, .012, -1.03, DECK); for (const x of [-.54, .54]) { rb(.5, .035, 1.96, x, .035, -1.03, A(0x35393a, .2, .75)); { const m = sheet(), T = (u, v, w) => Rm(u, .052 + v, w); for (let i = 0; i < 6; i++) ridge(m, T, x - .17, x + .17, -.2 - i * .28, .028); put(b, m, WORN); } rb(.52, .03, .34, x, .05, -1.88, WORN); } for (const s of [1, -1]) { rb(.06, .13, 2.0, s * 1.08, .03, -1.03, WORN, .012); for (let i = 0; i < 5; i++) rb(.045, .02, .1, s * 1.08, .105, -.3 - i * .36, EDGE); }
    { const m = sheet(), E = (u, v, d = 0) => Rm(u, v, -2.075 - d); rb(2.02, .12, .03, 0, -.055, -2.06, WORN); rivets(m, E, [-.96, -.02], [.96, -.02], 24, .012, .012); rivets(m, E, [-.96, -.09], [.96, -.09], 24, .012, .012); put(b, m, D); }
    b.sym(s => { const p = Rm(s * 1.07, .06, -1.1), q = [s * 1.17, 1.72, -5.72]; bar(b, p, add(p, sub(q, p), .55), .022, BARE, 6); bar(b, add(p, sub(q, p), .5), q, .036, D, 6); });
    /* gunner kneeling on its end behind a belt-fed gun, tied to a ring in the deck */
    { const g = Rm(0, .06, -1.42), k = Rm(.02, .06, -1.78); man(b, [g[0], g[1] + .42, g[2]], PI, { lean: .18, hands: [[-.07, .24, .42], [.1, .2, .5]], legs: [[[-.1, 0, 0], [-.16, -.1, .42], [-.17, -.36, .36]], [[.1, 0, 0], [.17, -.36, .18], [.17, -.36, -.26]]] }); mg240(b, 0, k[1] + .62, k[2] - .13, PI, .16); bar(b, [0, k[1], k[2] - .13], [0, k[1] + .34, k[2] - .13], .03, D, 6); b.cyl(.13, .04, 0, k[1] + .01, k[2] - .13, D, { seg: 10 }); b.tube([[.1, g[1] + .5, g[2] + .1], [.3, g[1] + .1, g[2] + .5], [.42, .99, -4.8]], .014, YEL, { seg: 4, n: 6 }); }
    /* rope bar under the lip: beam, two hangers, a hook and the bound head of a rope on each side */
    bar(b, [-1.0, 2.3, -7.3], [1.0, 2.3, -7.3], .045, WORN, 8); b.sym(s => { bar(b, [s * .86, 2.3, -7.3], [s * .9, 2.58, -7.3], .035, D, 6); bar(b, [s * .3, 2.3, -7.3], [s * .3, 2.86, -7.2], .03, D, 6); box(b, .09, .14, .11, s * .72, 2.28, -7.3, YEL, { bevel: .015 }); b.cyl(.035, .3, s * .72, 2.1, -7.3, A(0x3f4a30, 0, .95), { seg: 7 }); });

    /* ---- side guns ---- */
    b.part('gunL', [1.42, 2.12, 5.16]); minigun(b, 1.42, 2.12, 5.16, HP - .1); b.part('gunR', [-1.42, 2.08, 4.77]); minigun(b, -1.42, 2.08, 4.77, -HP + .1); b.part('body');
    man(b, [.78, 1.42, 5.22], HP - .1, { lean: .12, legs: kneel, hands: [[-.08, .52, .4], [.1, .5, .4]] }); man(b, [-.78, 1.42, 4.73], -HP + .1, { lean: .12, legs: kneel, hands: [[-.1, .5, .4], [.08, .52, .4]] });
    b.sym(s => { mg240(b, s * 1.36, 2.18, -3.2, s * (HP + .35), .22); box(b, .05, .05, .84, s * 1.24, 1.93, -3.16, WORN); });

    /* ---- fat tanks and the fairings behind them ---- */
    b.sym(s => {
      const rows = [[4.2, .13, .95, 1.66, 1.295], [4.17, .23, .82, 1.78, 1.345], [4.08, .4, .7, 1.88, 1.43], [3.92, .61, .64, 1.93, 1.535], [3.7, .82, .62, 1.94, 1.64], [3.4, 1.0, .62, 1.94, 1.73], [3.0, 1.12, .62, 1.94, 1.79], [-1.75, 1.12, .62, 1.94, 1.79], [-1.79, 1.05, .67, 1.88, 1.77], [-3.1, 1.05, .67, 1.89, 1.76], [-4.0, .97, .7, 1.91, 1.69], [-4.6, .86, .8, 1.93, 1.61], [-5.2, .7, 1.05, 1.95, 1.5], [-5.8, .48, 1.42, 1.97, 1.38], [-6.5, .2, 1.8, 1.98, 1.28]], pts = ([, w, y0, y1, x]) => S.sup(w, y1 - y0, 3.4, (y0 + y1) / 2, x, 16);
      const T = (z, a, d = 0) => { const r = at(rows, z), w = r[1] / 2 + d, h = (r[3] - r[2]) / 2 + d, c = Math.cos(a), e = Math.sin(a); return [s * (r[4] + Math.sign(c) * Math.abs(c) ** (2 / 3.4) * w), (r[2] + r[3]) / 2 + Math.sign(e) * Math.abs(e) ** (2 / 3.4) * h, z]; }; T.U = rows.map(r => r[0]); T.V = around(16);
      b.loft(rows.map(r => ({ at: r[0], pts: pts(r).map(p => [s * p[0], p[1]]) })), 0, 0, 0, M, { crease: 1 });
      for (const z of [2.92, -1.42, -1.75, -2.95]) { joint(J, T, [z, -1.3], [z, 2.2], .014, .007); rivets(V, T, [z + (z > -1.5 ? -.07 : .07), -1.2], [z + (z > -1.5 ? -.07 : .07), 2.1], 13, .014, .007); } joint(J, T, [-3.9, -1.2], [-3.9, 2.0], .008, .01); joint(J, T, [2.92, -.5], [2.2, -.5], .008, .01); joint(J, T, [2.2, -.5], [2.2, 1.0], .008, .01);
      { const w0 = sheet(); for (const z of [-1.58, 2.8]) joint(w0, T, [z, -1.3], [z, 2.2], .04, .014); put(b, w0, DARK); for (const z of [-1.58, 2.8]) { const p = T(z, .9, .02); box(b, .035, .07, .1, ...p, WORN, { rz: s * -.6 }); } }
      /* access door round the front cap, step wells in worn frames */
      for (const [p, q] of [[[3.7, -.5], [3.7, .6]], [[4.12, -.5], [4.12, .6]], [[4.12, .6], [3.7, .6]], [[4.12, -.5], [3.7, -.5]]]) joint(J, T, p, q, .01, .007);
      const h = sheet(), w = sheet(); for (const [z, a, e] of [[-3.15, -.02, .16], [-2.72, -.62, .2], [-4.3, -.2, .18]]) { patch(h, T, z + .11, z - .11, a, a + e, .012); joint(w, T, [z + .13, a - .012], [z - .13, a - .012], .016, .02); joint(w, T, [z + .13, a + e + .012], [z - .13, a + e + .012], .016, .02); joint(w, T, [z + .12, a], [z + .12, a + e], .016, .02); joint(w, T, [z - .12, a], [z - .12, a + e], .016, .02); } put(b, h, HOLE); put(b, w, WORN);
      /* one fuel cap in its well on top, a pressure fuelling point on the front cap */
      { const p = T(.7, HP, 0); b.cyl(.17, .02, p[0], p[1] + .004, .7, D, { seg: 12 }); b.cyl(.062, .06, p[0], p[1] + .035, .7, A(0xa01c1c, .1, .5), { seg: 7 }); b.cyl(.045, .05, p[0] + s * .1, p[1] + .03, .64, BARE, { seg: 6 }); } { const p = T(3.39, -.06, .006); b.cyl(.042, .02, ...p, A(0xa01c1c, .1, .5), { rz: HP, seg: 9 }); }
      bar(b, [s * 2.14, .82, -3.26], [s * 2.44, .74, -3.58], .04, WORN, 7); b.cyl(.13, .03, s * 2.2, .82, -3.3, D, { rz: HP, ry: s * -.5, seg: 10 });
      /* countermeasure pod low on the tank's shoulder: warner at each end, jammer head below */
      box(b, .34, .32, .86, s * 2.34, .82, -2.42, D, { bevel: .05 }); for (const k of [1, -1]) lat(b, [[.07, .2], [.07, .3], [.04, .34], [.001, .35]], s * 2.4, .86, -2.42 + k * .2, D, { ry: k > 0 ? s * .5 : PI - s * .5, seg: 8 }); b.cyl(.09, .1, s * 2.38, .66, -2.55, D, { seg: 10 }); lat(b, [[.085, .06], [.08, -.02], [.05, -.065], [.001, -.085]], s * 2.38, .6, -2.55, BLK, { axis: 'y', seg: 9, crease: 1.4 });
      box(b, .03, .07, .1, ...T(3.06, -.28, .01), D); box(b, .03, .045, .07, ...T(3.06, -.28, .02), s > 0 ? RED : GRN);

      /* ---- wheels ---- */
      const wh = (x, y, z, r, w) => { lat(b, [[r * .5, -w * .4], [r * .86, -w / 2], [r * .98, -w * .32], [r, 0], [r * .98, w * .32], [r * .86, w / 2], [r * .5, w * .4]], s * x, y, z, TYRE, { axis: 'x', seg: 12, crease: .9 }); tint(b, 0x5b564e, (X, Y, Z) => .7 * ease(r * .84, r, Math.hypot(Y - y, Z - z))); lat(b, [[.001, -w * .45], [r * .27, -w * .24], [r * .58, -w * .37], [r * .58, w * .37], [r * .27, w * .24], [.001, w * .45]], s * x, y, z, DARK, { axis: 'x', seg: 6, crease: .5 }); };
      const f = 3.12; bar(b, [s * 1.6, .8, f], [s * 1.6, .42, f], .085, D, 6); bar(b, [s * 1.6, .46, f], [s * 1.6, .24, f], .052, BARE, 6); bar(b, [s * 1.6, .82, f - .42], [s * 1.6, .36, f - .04], .035, D, 5); bar(b, [s * 1.36, .24, f], [s * 1.84, .24, f], .05, D, 6); for (const x of [1.4, 1.8]) wh(x, .24, f, .31, .2);
      const r = -4.78; bar(b, [s * 1.62, 1.0, r + .06], [s * 1.62, .56, r + .06], .085, D, 6); bar(b, [s * 1.62, .6, r + .06], [s * 1.62, .3, r + .02], .05, BARE, 6); bar(b, [s * 1.62, .92, r + .42], [s * 1.62, .34, r + .06], .035, D, 5); bar(b, [s * 1.58, .24, r], [s * 1.84, .24, r], .05, D, 6); box(b, .1, .2, .16, s * 1.62, .28, r + .02, D, { bevel: .02 }); wh(1.74, .24, r, .31, .2);

      /* ---- engines: pleated dust filter, cowling, hot ribs, then the big hollow pipe that hides the heat ---- */
      const X = s * 1.14, Y = 3.38, E = pr => Object.assign((z, a, d = 0) => { const q = at(pr, z); return [X + Math.cos(a) * (q[1] + d), Y + Math.sin(a) * (q[1] + d), z]; }, { U: pr.map(q => q[0]), V: around(20) });
      lat(b, [[.001, -3.02], [.36, -3.02], [.4, -3.06], [.4, -3.4], [.47, -3.41], [.47, -3.46], [.38, -3.47]], X, Y, 0, A(0x3a3431, .2, .85), { seg: 20, crease: .5 });
      /* fine mesh over the mouth, four clamping rings and their straps round the pleats */
      { const m = sheet(), f1 = E([[-3.0, .4], [-3.4, .4]]), g = sheet(), P = (u, v, d = 0) => [X + u, Y + v, -3.02 + d]; for (const z of [-3.1, -3.34]) joint(m, f1, [z, 0], [z, TAU], .024, .016); for (let i = 0; i < 9; i++) joint(m, f1, [-3.08, i / 9 * TAU], [-3.37, i / 9 * TAU], .01, .012); for (let i = -4; i < 5; i++) { const c = i * .079, h = Math.sqrt(.355 ** 2 - c * c); joint(g, P, [c, -h], [c, h], .006); joint(g, P, [-h, c], [h, c], .006); } put(b, m, D); put(b, g, A(0x4a433e, .3, .7)); joint(g, P, [0, 0], [0, .01]); box(b, .03, .72, .02, X, Y, -3.01, D); box(b, .72, .03, .02, X, Y, -3.01, D, { rz: .35 });  }
      const nac = [[-3.44, .4], [-4.3, .385], [-4.66, .35], [-4.74, .32]]; lat(b, nac.map(q => [q[1], q[0]]), X, Y, 0, M, { seg: 20, crease: .6 }); const En = E(nac); for (const z of [-3.54, -4.28]) { joint(J, En, [z, 0], [z, TAU]); rivets(V, En, [z - .04, 0], [z - .04, TAU], 14); } joint(J, En, [-3.54, HP], [-4.6, HP]);
      { const h = sheet(), o = sheet(), a0 = s > 0 ? -.9 : PI + .2; patch(h, En, -3.7, -4.0, a0, a0 + .7, .004); for (let i = 0; i < 4; i++) joint(o, En, [-3.73 - i * .08, a0], [-3.73 - i * .08, a0 + .7], .007, .01); put(b, h, HOLE); put(b, o, WORN); }
      /* hot swirl ribs in the gap, then the big pipe: thick lip, black inside, twelve lobes deep down */
      lat(b, [[.3, -4.7], [.35, -4.74], [.35, -5.0], [.3, -5.02]], X, Y, 0, A(0x4a4039, .6, .5), { seg: 14, crease: .6 }); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU, c = a + .28; bar(b, [X + Math.cos(a) * .365, Y + Math.sin(a) * .365, -4.73], [X + Math.cos(c) * .4, Y + Math.sin(c) * .4, -5.0], .02, BLK, 3); }
      const jet = [[-4.86, .41], [-4.95, .425], [-6.36, .425]], Ej = E(jet); lat(b, [[.36, -5.05], [.395, -4.86], [.425, -4.95], [.425, -5.8], [.425, -6.36], [.4, -6.37]], X, Y, 0, DARK, { seg: 20, crease: .6 }); tint(b, 0x15171a, (x, y, z) => .8 * ease(-5.75, -6.36, z)); b.lathe([[.001, -5.4], [.385, -5.45], [.402, -6.368]], X, Y, 0, SOOT, { seg: 20, crease: .7 });
      for (const z of [-5.1, -6.2]) { joint(J, Ej, [z, 0], [z, TAU]); rivets(V, Ej, [z + .04, 0], [z + .04, TAU], 14); }
      lat(b, [[.001, -5.8], [.09, -5.77], [.15, -5.6], [.17, -5.4], [.001, -5.4]], X, Y, 0, A(0x2c2826, .6, .5), { seg: 8, crease: .8 }); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; bar(b, [X + Math.cos(a) * .2, Y + Math.sin(a) * .2, -5.4], [X + Math.cos(a) * .26, Y + Math.sin(a) * .26, -5.74], .04, A(0x3d342e, .6, .55), 3); }
      cv(b, [[.42, 3.15, -3.5], [.42, 3.62, -3.5], [.42, 3.15, -4.3], [.42, 3.62, -4.3], [1.0, 3.2, -3.6], [1.0, 3.54, -3.6], [1.0, 3.2, -4.2], [1.0, 3.54, -4.2]].map(q => [s * q[0], q[1], q[2]]), M, { bv: .04 }); for (const z of [-5.2, -6.0]) for (const k of [-.2, .2]) bar(b, [X + s * .1, Y - .43, z], [s * 1.2, 2.66, z + k], .018, D, 4); box(b, .16, .12, .3, s * 1.16, 2.8, -4.1, D, { bevel: .03 });

      /* ---- flare boxes on their brackets, cables between them ---- */
      const flare = (x, y, z, ry, rx, rz) => { box(b, .26, .3, .34, x, y, z, D, { ry, rx, rz }); const e = new THREE.Euler(rx, ry, rz, 'YXZ'), T = (u, v, w) => { const p = new THREE.Vector3(u, v, w).applyEuler(e); return [x + p.x, y + p.y, z + p.z]; }; box(b, .22, .26, .02, ...T(0, 0, -.176), HOLE, { ry, rx, rz }); { const m = sheet(), P = (u, v, d = 0) => T(u, v, -.186 - d); for (const k of [-.11, -.055, 0, .055, .11]) { joint(m, P, [k, -.13], [k, .13], .007); joint(m, P, [-.11, k * 1.18], [.11, k * 1.18], .007); } put(b, m, WORN); } box(b, .3, .02, .16, ...T(0, .16, -.14), D, { ry, rx, rz }); };
      flare(s * 1.44, 2.5, -5.36, s * -.7, -.5, 0); flare(s * 1.42, 2.28, -6.16, s * -.7, -.5, 0); b.tube([[s * 1.38, 2.6, -5.54], [s * 1.44, 2.52, -5.76], [s * 1.38, 2.44, -5.96]], .014, BLK, { seg: 4, n: 5 }); box(b, .1, .06, .7, s * 1.32, 2.36, -2.0, D); for (const z of [-1.82, -2.18]) flare(s * 1.45, 2.2, z, s * -1.25, -.25, 0);
      /* warner boxes over the cockpit, small aerial fairings, grips by the doors, steps under them */
      box(b, .16, .26, .24, ...F(5.95, s > 0 ? .86 : PI - .86, .05), D, { bevel: .03 }); box(b, .05, .1, .08, ...F(6.08, s > 0 ? .84 : PI - .84, .13), LENS); box(b, .07, .24, .14, ...F(.1, s > 0 ? .62 : PI - .62, .03), D, { bevel: .02 }); lat(b, [[.09, 0], [.09, .1], [.07, .12], [.001, .12]], ...F(5.98, s > 0 ? .1 : PI - .1, 0), D, { axis: 'x', rz: s > 0 ? 0 : PI, seg: 10 });
      for (const z of s > 0 ? [5.62, 4.7] : [5.34, 4.25]) { const a = y => s > 0 ? an(z, y) : PI - an(z, y); rail(b, [F(z, a(1.95), 0), F(z, a(1.95), .06), F(z, a(2.35), .06), F(z, a(2.35), 0)], .015, BARE, 3); }
      { const m = sheet(), a = y => s > 0 ? an(5.2, y) : PI - an(5.2, y); joint(m, F, [s > 0 ? 5.6 : 5.26, a(1.6)], [s > 0 ? 4.76 : 4.32, a(1.6)], .03, .014); put(b, m, BARE); }
      /* nose: black-ringed warners under the windscreens, pitot tubes, lamps and domes below the chin */
      lat(b, [[.1, -.12], [.1, .07], [.08, .09], [.001, .09]], s * .72, 2.12, 7.06, D, { ry: s * .7, rx: -.1, seg: 10, crease: .5 }); lat(b, [[.072, .092], [.001, .11]], s * .72, 2.12, 7.06, BLK, { ry: s * .7, rx: -.1, seg: 10 }); bar(b, [s * .5, 1.98, 7.2], [s * .54, 2.02, 7.52], .026, D, 6); bar(b, [s * .54, 2.02, 7.5], [s * .55, 2.03, 7.9], .013, WORN, 5);
      lat(b, [[.12, -.3], [.12, .1], [.09, .13], [.001, .13]], s * .42, 1.12, 7.36, M, { rx: .12, seg: 9, crease: .5 }); lat(b, [[.08, -.04], [.075, .03], [.045, .07], [.001, .085]], s * .42, 1.1, 7.5, D, { seg: 9, crease: 1.4 }); box(b, .13, .1, .03, s * .36, .93, 7.2, PALE, { rx: .5 }); box(b, .16, .13, .03, s * .36, .935, 7.19, D, { rx: .5 });
    });

    /* ---- nose: jammer window in its pale frame, sight turret, radar pod to the left, probe to the right ---- */
    box(b, .5, .48, .5, -.3, 1.7, 7.62, M, { bevel: .08 }); box(b, .4, .4, .05, -.3, 1.71, 7.86, D, { bevel: .015 }); box(b, .26, .26, .08, -.3, 1.71, 7.88, BLK, { bevel: .03 }); lat(b, [[.09, 0], [.09, .03], [.07, .035], [.001, .02]], -.33, 1.71, 7.915, LENS, { seg: 10 }); { const P = (u, v, d = 0) => [-.3 + u, 1.71 + v, 7.886 + d]; for (const k of [-.17, .17]) { rivets(V, P, [-.19, k], [.19, k], 6, .014, .002); rivets(V, P, [k, -.17], [k, .17], 5, .014, .002); } } box(b, .2, .18, .12, -.74, 1.14, 7.22, A(0x33262a, .4, .5), { bevel: .02 }); for (let i = -2; i < 3; i++) box(b, .02, .15, .02, -.74 + i * .035, 1.14, 7.285, HOLE);
    lat(b, [[.26, .2], [.25, .06], [.18, .02], [.18, -.05]], 0, .86, 7.0, M, { axis: 'y', seg: 14, crease: .7 }); lat(b, [[.001, .11], [.19, .11], [.225, .04], [.225, -.09], [.19, -.19], [.1, -.245], [.001, -.26]], 0, .74, 7.0, BLK, { axis: 'y', seg: 13, crease: .9 }); cv(b, [[-.16, .74, 7.14], [.16, .74, 7.14], [-.16, .57, 7.11], [.16, .57, 7.11], [-.15, .73, 7.232], [.15, .73, 7.232], [-.135, .58, 7.205], [.135, .58, 7.205]], D, { bv: .012 }); box(b, .13, .115, .02, .05, .655, 7.226, [0x4a3a66, 0, 0, .9, 0, .08], { rx: .17 }); b.cyl(.032, .02, -.08, .66, 7.226, SENS, { rx: HP, seg: 8 }); box(b, .3, .13, .02, 0, .7, 6.7, D);
    { const X = 1.52, Y = 1.14, m = sheet(), rows = [[6.94, .46, .5, .02], [6.82, .58, .62, 0], [5.0, .62, .66, 0], [4.55, .5, .56, .02], [4.3, .3, .36, .04]], P = (z, a, d = 0) => { const r = at(rows, z), c = Math.cos(a), e = Math.sin(a); return [X + Math.sign(c) * Math.abs(c) ** .6 * (r[1] / 2 + d), Y + r[3] + Math.sign(e) * Math.abs(e) ** .6 * (r[2] / 2 + d), z]; };
      b.loft(rows.map(([z, w, h, c]) => ({ at: z, pts: S.sup(w, h, 3.3, Y + c, X, 16) })), 0, 0, 0, M, { crease: .9 }); lat(b, [[.215, -.06], [.225, 0], [.2, .1], [.12, .2], [.001, .235]], X, Y + .04, 6.94, DARK, { seg: 14, crease: 1.2 }); joint(m, (z, a, d = 0) => [X + Math.cos(a) * (.23 + d), Y + .04 + Math.sin(a) * (.23 + d), z], [6.96, 0], [6.96, TAU], .014, .002); put(b, m, PALE);
      for (const z of [6.2, 5.2]) { joint(J, P, [z, -1.2], [z, 2.2]); rivets(V, P, [z + .04, -1.2], [z + .04, 2.2], 14); } cv(b, [[X - .12, .9, 6.3], [X + .12, .9, 6.3], [X - .12, .9, 5.7], [X + .12, .9, 5.7], [X - .08, .76, 6.24], [X + .08, .76, 6.24], [X - .08, .8, 5.86], [X + .08, .8, 5.86]], M, { bv: .02 }); lat(b, [[.08, .04], [.07, -.03], [.001, -.08]], X, .77, 6.22, D, { axis: 'y', seg: 8, crease: 1.4 }); cv(b, [[1.02, 1.5, 6.3], [1.1, 1.5, 4.9], [1.02, 1.2, 6.3], [1.1, 1.2, 4.9], [1.4, 1.42, 6.2], [1.4, 1.42, 5.0], [1.4, 1.26, 6.2], [1.4, 1.26, 5.0]], DARK, { bv: .02 }); }
    { const X = -1.74, Y = 1.12; lat(b, [[.001, 3.9], [.17, 3.92], [.19, 4.5], [.19, 5.5], [.22, 5.52], [.22, 5.62], [.17, 5.66], [.165, 6.3], [.2, 6.32], [.2, 6.44], [.135, 6.5], [.135, 11.3], [.125, 11.55], [.07, 11.62], [.001, 11.62]], X, Y, 0, M, { seg: 10, crease: .75 }); lat(b, [[.128, 11.5], [.134, 11.5], [.134, 11.56], [.124, 11.58]], X, Y, 0, PALE, { seg: 10 }); lat(b, [[.066, 11.6], [.066, 11.82], [.08, 11.83], [.08, 11.88], [.062, 11.9], [.06, 12.0], [.04, 12.1], [.001, 12.14]], X, Y, 0, BARE, { seg: 8, crease: .6 });
      { const m = sheet(), P = (z, a, d = 0) => [X + Math.cos(a) * (.135 + d), Y + Math.sin(a) * (.135 + d), z]; for (const z of [8.1, 9.7]) joint(J, P, [z, 0], [z, TAU], .008, .003); patch(m, P, 7.2, 7.5, 0, TAU, .003); put(b, m, D); } for (const z of [5.57, 6.38]) { bar(b, [-1.2, 1.42, z], [X, Y + .05, z], .05, D, 6); bar(b, [-1.16, 1.1, z], [X, Y - .05, z], .05, D, 6); } b.tube([[-1.52, .96, 5.3], [-1.45, .84, 5.9], [-1.24, .92, 6.3]], .03, BLK, { seg: 5, n: 6 }); }

    /* ---- hoist on its frame over the right-hand door, belly gear ---- */
    lat(b, [[.001, -.42], [.12, -.4], [.19, -.32], [.2, -.2], [.2, .2], [.19, .32], [.12, .4], [.001, .42]], -2.02, 2.98, 4.95, D, { seg: 10, crease: .9 }); for (const z of [5.3, 4.62]) { bar(b, [-1.0, 3.1, z], [-1.95, 3.06, z * .6 + 1.98], .028, D, 5); bar(b, [-1.26, 2.62, z], [-1.95, 2.9, z * .6 + 1.98], .024, D, 5); } bar(b, [-2.02, 2.8, 4.95], [-2.02, 2.46, 4.95], .01, BARE, 4); box(b, .05, .11, .04, -2.02, 2.42, 4.95, BARE);
    for (const z of [2.6, 0, -2.5]) { box(b, .2, .12, .24, 0, .77, z, D); box(b, .04, .12, .1, 0, .66, z, BARE); } for (const [x, z] of [[.42, 4.6], [-.36, 1.4], [.3, -3.6]]) box(b, .025, .2, .2, x, .74, z, D); { const m = sheet(); patch(m, F, 4.4, -4.3, -HP - .62, -HP + .62, .005); put(b, m, A(0x3f3d38, 0, .9)); for (const z of [3.2, 1.2, -.8, -2.9]) joint(J, F, [z, -HP - .7], [z, -HP + .7], .01, .009); }
    put(b, J, LINE); put(b, V, RIV); put(b, fade, L); put(b, fresh, DARK); put(b, oil, OIL);

    head(b, 'rotor', 4.3, 5.93, 1, .4); head(b, 'rotor2', 5.68, -5.93, -1, .4 + PI / 3); b.part('body');
    b.meta.mh = 6.1; b.bare = true; b.meta.crew = { yaw: HP - .1, out: .47 }; b.meta.exhaust = [[1.14, 3.38, -6.38], [-1.14, 3.38, -6.38]]; b.meta.doors = [[.72, 2.25, -7.3], [-.72, 2.25, -7.3]]; grow(b, .55, -.65);
  },
});
