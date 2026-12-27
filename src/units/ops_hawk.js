/* MH-60M Direct Action Penetrator of the 160th. Drawn in metres, forward is +z, the ground at 0.
   Stations and heights were read off a photograph of an MH-60M with its camera solved from wheels, mast and tail rotor; nose, doors,
   wings and weapons follow photographs of the armed ones. */
import * as THREE from 'three';
import { S } from '../kit.js';
import { toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js';
import { HP, PI } from '../util.js';
import { HELI, foil, fin, naca, spl } from './air.js';
import { TAU, lat, GUNM, HOLE, CHROME, SENS, OPT, cv, cvm, bar, rail, whip, grow } from './west_kit.js';
import { A, INK, hull, onSkin, patch, rib, pylon } from './west_air.js';

/* infrared paint: dull, a little lighter where a panel was replaced, bare where hands and boots rub */
const M = A(0x3e454d, .15, .62), M2 = A(0x444b54, .15, .64), D = A(0x292e33, .2, .6), L = A(0x515962, .15, .62), RUBBED = A(0x7d8388, .5, .5), SOOT = A(0x17181a, 0, .95);
const EDGE = A(0x84877e, .1, .6), PORT = [0x9c1a12, 0, 0, 0, .12, .25], STBD = [0x14703a, 0, 0, 0, .1, .25], GLOW = [0xffffff, 1, 0, 0, .16, .4];
const OLD = A(0x484d3b, .08, .72), PANE = [0x25323b, 0, 0, .6, 0, .12], SKY = [0x64747f, 0, 0, .4, 0, .2], SMOKE = [0x1d2832, 0, 0, .9, 0, .08], SIDE = [0xe0e0e0, 1, 0, .1, .03, .6];
const FLOOR = [0x55595b, 0, 0, .2, .03, .7], QUILT = [0x46494a, 0, 0, 0, .05, .95], CANVAS = [0x5e5540, 0, 0, 0, 0, .95], STRAP = [0x8a7a4e, 0, 0, 0, 0, .9], CAN = A(0x4b5337, .1, .7);
const CLOTH = [0x6f684f, 0, 0, 0, 0, .95], VEST = [0x4a4937, 0, 0, 0, 0, .95], SKIN = [0xa87a58, 0, 0, 0, 0, .8], HELM = A(0x4b4f48, .05, .6), GLOVE = [0x33342c, 0, 0, 0, 0, .9];

const TYRE = [0x1c1c1b, 0, 0, 0, 0, .93], RIM = A(0x3a3e41, .15, .8);

const STEP = TAU / 28, B0 = { bevel: 0 };
/* angle at which the skin passes height y, or half-width x over its upper half, on the left side */
const find = (f, a, c) => { for (let i = 0; i < 22; i++) { const m = (a + c) / 2; if (f(m)) a = m; else c = m; } return (a + c) / 2; };
const ay = (rows, z, y) => find(a => onSkin(rows, z, a)[1] < y, -HP, HP), ax = (rows, z, x) => find(a => onSkin(rows, z, a)[0] > x, .02, HP);
/* open grid of points as a surface facing away from the middle of the body */
function sheet(b, G, col, o = {}) {
  const pos = [], c = o.c || [0, 1.2], sub = (p, q) => p.map((v, i) => v - q[i]), add = (p, q, r) => pos.push(...p, ...q, ...r); let vol = 0;
  for (let i = 0; i < G.length - 1; i++) for (let k = 0; k < G[i].length - 1; k++) { const p = G[i][k], q = G[i][k + 1], r = G[i + 1][k + 1], t = G[i + 1][k]; add(p, q, r); add(p, r, t); const u = sub(r, p), v = sub(t, q); vol += (u[1] * v[2] - u[2] * v[1]) * (p[0] - c[0]) + (u[2] * v[0] - u[0] * v[2]) * (p[1] - c[1]); }
  if ((vol < 0) !== !!o.flip) for (let i = 0; i < pos.length; i += 9) for (let k = 0; k < 3; k++) { const t = pos[i + 3 + k]; pos[i + 3 + k] = pos[i + 6 + k]; pos[i + 6 + k] = t; }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); b._add(toCreasedNormals(g, .9), col, 0, 0, 0, 1, 1, 1, o);
}
/* a stretch of the skin between the angles lo(z) and hi(z), lifted by d; with t its edges are folded in that deep */
function shell(b, rows, zs, lo, hi, col, o = {}) {
  const d = o.d ?? 0, t = o.t ?? .05, F = zs.map(lo), H = zs.map(hi), K = []; for (let k = Math.ceil(Math.min(...F) / STEP + .02); k * STEP < Math.max(...H) - .02; k++) K.push(k * STEP);
  const row = (z, i, e) => { const as = [F[i], ...K.map(a => Math.min(H[i], Math.max(F[i], a))), H[i]].map(a => [...onSkin(rows, z, a, e ? -t : d), z]); return t ? [[...onSkin(rows, z, F[i], -t), z], ...as, [...onSkin(rows, z, H[i], -t), z]] : as; };
  const G = zs.map((z, i) => row(z, i)); if (t) { G.unshift(row(zs[0], 0, 1)); G.push(row(zs.at(-1), zs.length - 1, 1)); } sheet(b, G, col, o);
}
const between = (rows, z0, z1) => [z0, ...rows.map(q => q[0]).filter(z => z < z0 - .02 && z > z1 + .02), z1];
const skin = (b, rows, z0, z1, a0, a1, col, o) => shell(b, rows, between(rows, z0, z1), () => a0, () => a1, col, { d: .01, t: .004, ...o });
const seam = (b, rows, z, a0, a1, w = .009) => skin(b, rows, z + w, z - w, a0, a1, INK, { d: .005, t: 0 });
/* pane with four corners [z, angle] on the skin */
const glass = (b, rows, s, [P, Q, U, V], col, n) => { const L = (p, q, t) => p + (q - p) * t, G = []; for (let j = 0; j <= n; j++) G.push(Array.from({ length: n + 1 }, (_, i) => { const u = i / n, v = j / n, z = L(L(P[0], Q[0], u), L(V[0], U[0], u), v), q = onSkin(rows, z, L(L(P[1], Q[1], u), L(V[1], U[1], u), v), .01); return [s * q[0], q[1], z]; })); sheet(b, G, col); };
/* open ring round a tube */
const hoop = (b, x, y, z, l, r, col, seg = 12) => lat(b, [[r - .014, 0], [r, .004], [r, l - .004], [r - .014, l]], x, y, z, col, { seg }), stripe = (b, x, y, z, l, r, col, seg = 8) => b.lathe([[r, 0], [r, l]], x, y, z, col, { seg });
/* turned part whose open side faces s along x: profile from the rim inward */
const face = (b, pr, x, y, z, s, col, seg) => b.lathe((s > 0 ? pr : pr.slice().reverse()).map(([r, t]) => [r, t * s]), x, y, z, col, { axis: 'x', seg, crease: .5 });
const wheel = (b, x, y, z, r, w, s, seg = 16) => { b.lathe([[r * .5, -w * .4], [r * .84, -w / 2], [r * .98, -w * .26], [r * .98, w * .26], [r * .84, w / 2], [r * .5, w * .4]], x, y, z, TYRE, { axis: 'x', seg, crease: .9 }); for (const k of [-1, 1]) face(b, k === s || !s ? [[r * .54, w * .4], [r * .48, w * .2], [r * .24, w * .24], [r * .2, w * .42], [0, w * .44]] : [[r * .54, w * .3], [0, w * .3]], x, y, z, k, RIM, k === s || !s ? 12 : 9); };

/* the same on one side between two heights, which may change along z */
const wall = (b, rows, s, zs, y0, y1, col, o) => { const f = (y, z) => ay(rows, z, typeof y === 'function' ? y(z) : y); return s > 0 ? shell(b, rows, zs, z => f(y0, z), z => f(y1, z), col, o) : shell(b, rows, zs, z => PI - f(y1, z), z => PI - f(y0, z), col, o); };
/* rivet heads: flat lozenges just off the surface, [place, normal] each */
function rivets(b, P, r = .011, col = L) {
  const pos = []; for (const [p, n] of P) { const u = Math.abs(n[1]) > .8 ? [1, 0, 0] : [0, 1, 0], c = [u[1] * n[2] - u[2] * n[1], u[2] * n[0] - u[0] * n[2], u[0] * n[1] - u[1] * n[0]], w = [n[1] * c[2] - n[2] * c[1], n[2] * c[0] - n[0] * c[2], n[0] * c[1] - n[1] * c[0]], q = [[1, 0], [0, 1], [-1, 0], [0, -1]].map(([i, j]) => p.map((v, k) => v + (c[k] * i + w[k] * j) * r + n[k] * .006)); pos.push(...q[0], ...q[1], ...q[2], ...q[0], ...q[2], ...q[3]); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.computeVertexNormals(); b._add(g, col, 0, 0, 0, 1, 1, 1, {});
}
const nrm = (rows, z, a, d = 0) => { const p = onSkin(rows, z, a, d), q = onSkin(rows, z, a, d + .1); return [[p[0], p[1], z], [(q[0] - p[0]) * 10, (q[1] - p[1]) * 10, 0]]; };
const line = (p, q, n, f) => Array.from({ length: n }, (_, i) => f(p + (q - p) * (n > 1 ? i / (n - 1) : 0)));
/* points of lathes on their axis and folded corners leave triangles of no width: out with them */
function slivers(b) {
  for (const L of b.parts.values()) L.forEach((g, i) => {
    const p = g.attributes.position.array, n = p.length / 9, d = (i, j) => Math.hypot(p[i] - p[j], p[i + 1] - p[j + 1], p[i + 2] - p[j + 2]), keep = []; for (let t = 0; t < n; t++) { const a = t * 9; if (Math.min(d(a, a + 3), d(a + 3, a + 6), d(a + 6, a)) > .0012) keep.push(t); }
    if (keep.length < n) for (const [k, v] of Object.entries(g.attributes)) { const s = v.itemSize * 3, q = new v.array.constructor(keep.length * s); keep.forEach((t, j) => q.set(v.array.subarray(t * s, t * s + s), j * s)); g.setAttribute(k, new THREE.BufferAttribute(q, v.itemSize, v.normalized)); }
  });
}
/* smooth fairing through sections [z, x, y, w, h] */
const fairing = (b, secs, col, n = 10) => b.loft(secs.map(([z, x, y, w, h, e = 2.6]) => ({ at: z, pts: S.sup(w, h, e, y, x, n) })), 0, 0, 0, col, { crease: 1.1 });
/* belt of links along a curve: ammunition chute */
function chute(b, pts, w, h, n, col, col2) {
  const c = new THREE.CatmullRomCurve3(pts.map(p => new THREE.Vector3(...p))), P = c.getSpacedPoints(n), l = c.getLength() / n;
  for (let i = 0; i < n; i++) { const p = P[i], q = P[i + 1], d = q.clone().sub(p).normalize(), k = i % 2 ? .9 : 1; b.box(w * k, h * k, l * 1.05, (p.x + q.x) / 2, (p.y + q.y) / 2, (p.z + q.z) / 2, i % 2 ? col2 : col, { rx: -Math.asin(d.y), ry: Math.atan2(d.x, d.z), bevel: 0 }); }
}
/* crewman on a seat whose pan is at y, facing +z: flight helmet with ear cups, goggles down before the eyes, vest, hands at o.hands */
function crewman(b, x, y, z, o = {}) {
  const t = o.turn || 0, u = t + (o.look || 0), rot = (a, i, j, k) => [x + i * Math.cos(a) + k * Math.sin(a), y + j, z - i * Math.sin(a) + k * Math.cos(a)], P = (...q) => rot(t, ...q), H = (...q) => rot(u, ...q), full = o.legs !== false;
  const bx = (w, h, d, i, j, k, col, q = {}) => b.box(w, h, d, ...P(i, j, k), col, { ry: t, bevel: 0, ...q }), hx = (w, h, d, i, j, k, col, q = {}) => b.box(w, h, d, ...H(i, j, k), col, { ry: u, bevel: 0, ...q });
  const body = (rows, col) => b.loft(rows.map(([h, w, d, k = 0]) => ({ at: h, pts: S.sup(w, d, 2.6, k, 0, 9) })), x, y, z, col, { axis: 'y', ry: t, crease: 1.1 });
  body([[0, .36, .28], [.22, .37, .27], [.44, .46, .26], [.56, .37, .2], [.64, .14, .13]], CLOTH); body([[.12, .4, .32, .01], [.36, .43, .33, .01], [.54, .35, .27]], VEST); if (full) for (const k of [-.1, 0, .1]) bx(.085, .12, .05, k, .22, .18, CANVAS); if (full) for (const k of [-.1, .1]) bx(.04, .28, .02, k, .43, .15, STRAP, { rx: -.2 });
  b.lathe([[0, -.115], [.05, -.108], [.082, -.05], [.09, .02]], ...H(0, .735, .045), SKIN, { axis: 'y', seg: 8, crease: 1.2 }); b.sph(.138, ...H(0, .785, -.01), HELM, { seg: 10, sy: .98, sz: 1.1, ry: u }); for (const k of [-1, 1]) b.cyl(.058, .05, ...H(k * .118, .735, 0), 'k', { rz: HP, ry: u, seg: 8 });
  hx(.19, .045, .06, 0, .81, .12, 'k'); hx(.03, .07, .03, 0, .79, .155, 'k'); for (const k of [-.036, .036]) { b.cyl(.024, .1, ...H(k, .748, .185), GUNM, { rx: HP, ry: u, seg: 7 }); if (full) b.cyl(.018, .006, ...H(k, .748, .237), [0x4f8f66, 0, 0, .7, 0, .1], { rx: HP, ry: u, seg: 6 }); } hx(.02, .012, .1, .085, .665, .08, 'k');
  for (const [k, h] of [[1, o.L || [.12, .2, .42]], [-1, o.R || [-.12, .2, .42]]]) { b.tube([P(k * .17, .51, 0), P(k * .265, .4, .02), P(k * .29, (h[1] + .4) / 2 - .08, h[2] * .45), P(...h)], .055, CLOTH, { seg: 6, n: 5 }); bx(.075, .07, .1, h[0], h[1], h[2] + .02, GLOVE); }
  if (full) for (const k of [-1, 1]) { b.tube([P(k * .1, .06, .02), P(k * .15, .15, .42), P(k * .15, .02, .56), P(k * .15, -.28, .62)], .075, CLOTH, { seg: 6, n: 5 }); bx(.1, .09, .24, k * .15, -.32, .68, GLOVE); }
}

Object.assign(HELI, {
  dap(b) {
    b.bare = 1;
    const fr = spl([[4.78, .5, .24, .19, 1.05, 2.4, 2.4], [4.68, .98, .41, .24, 1.04, 2.6, 2.6], [4.5, 1.38, .5, .25, 1.02, 2.8, 2.8], [4.2, 1.72, .54, .28, 1.0, 3, 3], [3.95, 1.9, .57, .32, 1.0, 3, 3.2], [3.55, 2.1, .86, .37, 1.0, 2.9, 4], [3.1, 2.24, 1.17, .4, 1.0, 3.5, 5], [2.6, 2.34, 1.2, .41, 1.0, 4.6, 6], [2.2, 2.36, 1.2, .41, 1.0, 5, 6], [-2.1, 2.34, 1.2, .41, 1.0, 5, 6], [-2.6, 2.18, 1.14, .38, 1.0, 4.4, 5], [-3.2, 1.8, 1.0, .36, 1.02, 3.6, 4], [-4.2, 1.34, .86, .38, 1.1, 3, 3], [-5.6, 1.04, .69, .38, 1.15, 2.8, 2.8], [-7.2, .75, .5, .34, 1.17, 2.6, 2.6], [-8.4, .5, .4, .16, 1.2, 2.4, 2.4], [-9.2, .26, .3, .1, 1.22, 2.2, 2.2]], 2);
    hull(b, fr.filter(q => q[0] >= 3.94), M); hull(b, fr.filter((q, i) => q[0] <= -1.49 && (q[0] > -4.3 || i % 2 === 0)), M);

    /* ---- shell of the cockpit and cabin: belly, roof and the posts between the openings ---- */
    const sill = z => z > 3.94 ? HP : z > 3.5 ? ax(fr, z, 1.0 * Math.sqrt(1 - ((z - 3.5) / .45) ** 2)) : ay(fr, z, z > 3.44 ? 1.46 : .95);
    shell(b, fr, [3.95, 3.92, 3.84, 3.7, 3.52, 3.46, 3.4, 3.0, 2.56], z => -PI - sill(z), sill, M);
    const low = y => z => ay(fr, z, y); shell(b, fr, [2.56, 2.2, .86], z => -PI - low(1.18)(z), low(1.18), M); b.sym(s => { wall(b, fr, s, [2.56, 2.2, .86], 1.92, 2.03, M); wall(b, fr, s, [2.56, 2.05], 1.17, 1.93, M); wall(b, fr, s, [1.34, .86], 1.17, 1.93, M); }); shell(b, fr, [.86, -.94], z => -PI - low(.66)(z), low(.66), M);
    const head = z => z > 3.13 ? ax(fr, z, .5) : z > 3.02 ? ax(fr, z, .84) : ay(fr, z, 2.03); shell(b, fr, [3.18, 3.1, 2.98, 2.6, 2.2, -.94], head, z => PI - head(z), M);
    shell(b, fr, [-.94, -1.5], z => -PI - low(2.03)(z), low(2.03), M);
    b.sym(s => { b.box(.04, .47, 1.6, s * 1.08, .925, 1.67, QUILT, B0); b.box(.04, .8, .46, s * 1.08, 1.54, 1.11, QUILT, B0); b.box(.04, .8, .4, s * 1.08, 1.54, 2.26, QUILT, B0); b.box(.04, 1.4, .5, s * 1.09, 1.39, -1.2, QUILT, B0); b.box(.05, 1.22, .16, s * 1.08, 1.31, 2.47, 'd', B0); });
    /* windscreen posts: two beside the narrow middle pane, one at each corner running down into the door frame */
    shell(b, fr, [3.93, 3.7, 3.4, 3.14], z => ax(fr, z, .26), z => ax(fr, z, .19), M, { d: .014, t: .05 }); shell(b, fr, [3.93, 3.7, 3.4, 3.14], z => PI - ax(fr, z, .19), z => PI - ax(fr, z, .26), M, { d: .014, t: .05 });
    skin(b, fr, 3.98, 3.9, ax(fr, 3.95, .72), PI - ax(fr, 3.95, .72), M, { d: .012 });
    b.sym(s => {
      wall(b, fr, s, [3.49, 3.4, 3.3, 3.2, 3.1], z => 1.44 + (3.49 - z) * 1.6 - .07, z => 1.44 + (3.49 - z) * 1.6 + .07, M, { d: .012, t: .05 });
      wall(b, fr, s, [3.5, 3.42], .93, 1.5, M, { d: .01 }); wall(b, fr, s, [2.6, 2.565], .93, 2.02, EDGE, { d: .012 }); wall(b, fr, s, [3.46, 2.58], .925, .95, L, { d: .008 }); wall(b, fr, s, [3.0, 2.56], 2.02, 2.07, M, { d: .012 });
    });
    const TINT = [0x2c3f49, 0, 0, .9, 0, .08]; skin(b, fr, 3.3, 3.16, ax(fr, 3.25, .22), PI - ax(fr, 3.25, .22), TINT, { d: -.004, t: 0 });
    b.sym(s => glass(b, fr, s, [[3.17, ax(fr, 3.17, .24)], [3.13, ay(fr, 3.13, 1.98)], [3.38, ay(fr, 3.38, 1.63)], [3.36, ax(fr, 3.36, .24)]], TINT, 3));
    skin(b, fr, 3.2, 3.12, ax(fr, 3.15, .8), PI - ax(fr, 3.15, .8), M, { d: .012 });

    /* ---- inside ---- */
    b.box(2.14, .03, 3.9, 0, .665, .45, FLOOR, B0); b.box(1.86, .04, 1.3, 0, .72, 3.1, D, B0); b.box(1.9, .03, 3.4, 0, 2.085, .2, QUILT, B0); b.box(1.8, .03, .72, 0, 2.07, 2.25, D, B0); b.box(1.3, .03, .44, 0, 2.07, 2.82, D, B0);
    for (const x of [-.7, -.23, .23, .7]) b.box(.03, .02, 2.4, x, .685, -.25, RUBBED, B0);
    /* rear bulkhead: quilted lining, four canvas seats with their belts */
    b.box(2.12, 1.42, .05, 0, 1.39, -1.47, QUILT, B0);
    for (let i = 0; i < 4; i++) { const x = -.78 + i * .52; b.box(.46, .035, .4, x, .98, -1.2, CANVAS, { rx: -.06, bevel: 0 }); b.box(.46, .6, .03, x, 1.34, -1.39, CANVAS, { rx: -.08, bevel: 0 }); for (const k of [-.11, .11]) { b.box(.045, .62, .012, x + k, 1.36, -1.365, STRAP, { rx: -.08, rz: k * .8, bevel: 0 }); bar(b, [x + k * 1.9, .97, -1.02], [x + k * 1.9, .68, -1.1], .012, 'm', 4); } }
    bar(b, [-1.04, .97, -1.01], [1.04, .97, -1.01], .018, 'm', 6); bar(b, [-1.04, 1.68, -1.42], [1.04, 1.68, -1.42], .018, 'm', 6);
    /* ammunition for the guns on the middle of the floor, belts over the ceiling, loose straps */
    for (const s of [-1, 1]) { b.box(.42, .42, .5, s * .27, .89, 1.02, CAN, B0); b.box(.44, .03, .52, s * .27, 1.11, 1.02, D, B0); b.box(.1, .06, .02, s * .27, .92, .765, 'm', B0); bar(b, [s * .72, 2.08, 1.3], [s * .72, 2.08, -1.4], .022, 'm', 5); for (const z of [.55, -.62]) b.box(.035, .34, .012, s * .72, 1.92, z, STRAP, { rz: s * .06, bevel: 0 }); }
    /* coiled rope, extinguisher, helmet bag, headset lead */
    b.torus(.23, .05, .3, .73, .28, [0x7d7a58, 0, 0, 0, 0, .95], { rx: HP, seg: 9 }); b.cyl(.06, .34, -.9, .86, .98, [0x7a231c, 0, 0, .2, 0, .5], { seg: 8 }); cv(b, [[-.5, .68, -.95], [-.1, .68, -.95], [-.5, .68, -.62], [-.1, .68, -.62], [-.42, .92, -.86], [-.2, .92, -.86], [-.42, .88, -.7], [-.2, .88, -.7]], VEST, { bv: 0 });
    b.box(.26, .05, 2.2, 0, 2.085, -.2, L, B0); b.box(.12, .03, .2, 0, 2.05, -.3, [0x3f6b52, 0, 0, 0, .15, .4], B0);
    /* bulkhead behind the pilots, radio rack between the two gunners, quilted curtain behind them */
    b.box(.46, 1.36, .92, 0, 1.38, 1.96, D, B0); b.box(2.1, 1.28, .04, 0, 1.32, 1.3, QUILT, B0);
    b.sym(s => { b.box(.86, 1.26, .05, s * .65, 1.31, 2.46, D, B0); b.box(.4, .26, .16, s * .62, 1.28, 2.34, D, B0); });

    /* ---- cockpit: instrument panel under its hood, two armoured seats, two pilots ---- */
    cv(b, [[-.86, 1.42, 3.72], [.86, 1.42, 3.72], [-.92, 1.44, 3.36], [.92, 1.44, 3.36], [-.8, .8, 3.7], [.8, .8, 3.7], [-.88, 1.1, 3.42], [.88, 1.1, 3.42]], 'k', { bv: .02 }); b.box(.34, .3, .8, 0, .86, 3.08, D, B0);
    for (const x of [-.66, -.34, .34, .66]) b.box(.25, .2, .012, x, 1.26, 3.372, [0x25443d, 0, 0, 0, .07, .3], { rx: -.17, bevel: 0 }); b.box(.26, .16, .012, 0, 1.27, 3.372, [0x2c4256, 0, 0, 0, .07, .3], { rx: -.17, bevel: 0 });
    const GUN = [1.46, 1.39, 1.82], OUT = .3;
    b.sym(s => {
      const x = s * .5; b.box(.5, .1, .48, x, .93, 2.98, D, B0); b.box(.5, .78, .07, x, 1.35, 2.74, D, { rx: -.08, bevel: 0 }); b.box(.3, .2, .06, x, 1.81, 2.7, 'k', B0); b.box(.05, .46, .3, x + s * .27, 1.2, 2.84, D, B0);
      crewman(b, x, .99, 2.93, { look: s > 0 ? -.3 : .12, L: [.06 + .12 * (s > 0), .16, .4], R: [-.06, .16, .4] }); bar(b, [x, .72, 3.2], [x, 1.1, 3.2], .02, 'k', 5);
      /* gunner on his stool at the open window */
      const mx = .84, mz = 1.57, t = s * 1.3, grip = k => { const w = s * (GUN[0] - .22 * Math.sin(OUT) + k * .07 * Math.cos(OUT) - mx), d = GUN[2] - .22 * Math.cos(OUT) - k * .07 * Math.sin(OUT) - mz; return [w * Math.cos(t) - d * Math.sin(t), GUN[1] + .03 - .9, w * Math.sin(t) + d * Math.cos(t) - .02]; };
      crewman(b, s * mx, .9, mz, { turn: t, look: -s * .6, legs: false, L: grip(s), R: grip(-s) }); b.box(.36, .22, .4, s * .8, .79, mz, D, B0);
    });

    /* ---- glass ---- */
    b.sym(s => {
      /* green panes in the roof over the pilots, big chin window */
      glass(b, fr, s, [[3.0, ax(fr, 3.0, .74)], [3.02, ax(fr, 3.02, .3)], [2.66, ax(fr, 2.66, .3)], [2.66, ax(fr, 2.66, .8)]], [0x1d3a34, 0, 0, .85, 0, .1], 3);
      for (const [e, d, col] of [[.045, .006, D], [0, .012, [0x3c4d5a, 0, 0, .75, 0, .1]]]) { const zs = [4.3 + e, 4.22, 4.08, 3.9, 3.7, 3.58 - e], lo = [1.18, 1.01, .9, .86, .93, 1.12].map(y => y - e), a = z => ay(fr, z, lo[zs.indexOf(z)]), h = z => ay(fr, z, 1.29 + e); shell(b, fr, zs, z => s > 0 ? a(z) : PI - h(z), z => s > 0 ? h(z) : PI - a(z), col, { d, t: .004 }); }
      /* gunner's window behind the cockpit door: forward pane shut, after one slid away, worn sill under the gun */
      const e = q => q > 2.35 || q < 2.12 ? .05 : 0; wall(b, fr, s, [2.42, 2.05], 1.18, 1.94, M2, { d: .022, t: .02 }); wall(b, fr, s, [2.39, 2.08], 1.22, 1.9, EDGE, { d: .026, t: 0 }); wall(b, fr, s, [2.37, 2.32, 2.15, 2.1], q => 1.25 + e(q), q => 1.87 - e(q), PANE, { d: .03, t: 0 }); wall(b, fr, s, [2.365, 2.105], 1.76, 1.795, SKY, { d: .033, t: 0 });
      wall(b, fr, s, [1.365, 1.335], 1.18, 1.93, EDGE, { d: .014, t: .06 }); wall(b, fr, s, [2.05, 1.335], 1.905, 1.935, EDGE, { d: .014, t: .06 }); wall(b, fr, s, [2.05, 1.335], 1.165, 1.2, RUBBED, { d: .014, t: .07 });
    });
    b.sym(s => {
      /* ---- cabin door slid back along the flank: curved like it, posts and panels round two light panes ---- */
      const dr = [[-.9, 2.36, 1.2, .41, 1.0, 5, 6], [-2.9, 2.36, 1.2, .41, 1.0, 5, 6]], leaf = (z0, z1, y0, y1, col, d = .075, t = .06) => wall(b, dr, s, [z0, z1], y0, y1, col, { d, t });
      leaf(-.97, -2.77, .67, 1.19, M); leaf(-.97, -2.77, 1.91, 2.09, M); for (const [z, w] of [[-.97, .15], [-1.78, .18], [-2.62, .15]]) leaf(z, z - w, 1.17, 1.93, M);
      for (const z of [-1.12, -1.96]) { leaf(z + .01, z - .67, 1.17, 1.93, EDGE, .058, 0); const e = q => q > z - .035 || q < z - .625 ? .05 : 0; wall(b, dr, s, [z - .03, z - .08, z - .58, z - .63], q => 1.23 + e(q), q => 1.87 - e(q), PANE, { d: .063, t: 0 }); leaf(z - .035, z - .625, 1.755, 1.8, SKY, .066, 0); }
      leaf(-.955, -.985, .67, 2.09, EDGE, .08); leaf(-.97, -2.77, .66, .69, D, .08); leaf(-1.0, -2.74, 2.0, 2.012, INK, .079, 0);
      rivets(b, [.74, 1.14].flatMap(y => line(-1.06, -2.68, 11, z => { const q = nrm(dr, z, ay(dr, z, y), .077); return [[q[0][0] * s, q[0][1], z], [q[1][0] * s, q[1][1], 0]]; })));
      b.box(.014, .13, .2, s * 1.258, 1.02, -1.16, D, B0); b.box(.03, .035, .15, s * 1.275, 1.02, -1.16, RUBBED, B0); b.box(.03, .16, .03, s * 1.262, 1.5, -1.045, RUBBED, B0);
      /* rails it runs on, upper one carried past the narrowing flank on brackets */
      b.box(.07, .045, 3.72, s * 1.17, 2.125, -.94, D, B0); b.box(.05, .035, 3.7, s * 1.13, .65, -.94, D, B0); for (const [y, x] of [[.65, 1.13], [2.125, 1.17]]) b.box(.3, .03, .06, s * (x - .15), y, -2.7, D, B0);
      /* sill with its worn tread, frame round the opening */
      b.box(.1, .02, 1.78, s * 1.095, .682, -.04, RUBBED, B0); wall(b, fr, s, [.89, .84], .66, 2.05, EDGE, { d: .01, t: .07 }); wall(b, fr, s, [-.92, -.965], .66, 2.05, EDGE, { d: .01, t: .07 }); wall(b, fr, s, [.86, -.94], 2.0, 2.05, L, { d: .01, t: .07 });
      
      /* padded post ahead of the door, carries the wing and the strut */
      cv(b, [[1.15, .74, 1.34], [1.15, .74, .9], [1.255, .82, 1.3], [1.255, .82, .96], [1.13, 2.04, 1.36], [1.13, 2.04, .9], [1.24, 1.98, 1.32], [1.24, 1.98, .94]].map(([x, y, z]) => [s * x, y, z]), M2, { bv: .02 });
      /* rope bar: beam through the cabin roof, mounting plate, brace to the roof, hook at the end */
      b.box(.05, .24, .32, s * 1.2, 2.13, -.04, L, B0); rivets(b, [[2.21, .08], [2.21, -.16], [2.05, .08], [2.05, -.16]].map(([y, z]) => [[s * 1.226, y, z], [s, 0, 0]]), .02, RUBBED);
      b.box(.3, .085, .09, s * 1.33, 2.125, -.04, D, B0); b.box(.19, .19, .62, s * 1.4, 2.29, -.04, OLD, { bevel: .03 }); for (const z of [-.24, .16]) b.box(.2, .03, .05, s * 1.23, 2.29, z, D, B0); b.box(.05, .1, .13, s * 1.455, 2.11, -.04, L, B0); b.torus(.034, .012, s * 1.44, 2.06, -.04, 'm', { seg: 6 });
    });

    /* ---- nose: snout with the radar ball, sensor turret below, lamps, cameras and warning receivers ---- */
    b.lathe([[.21, 4.84], [.268, 4.87], [.3, 4.83], [.345, 4.62], [.36, 4.35]].reverse(), 0, 1.27, 0, M2, { seg: 20, crease: .5 }); b.sph(.225, 0, 1.27, 4.88, [0x202428, 0, 0, .1, 0, .5], { seg: 16 });
    cvm(b, [[.3, 1.12, 4.45], [.24, 1.1, 4.86], [.22, .92, 4.86], [.3, .9, 4.45], [.26, 1.3, 4.5]], M, { bv: .03 });
    b.lathe([[.21, .86], [.228, .88], [.22, .98]], 0, 0, 4.72, D, { axis: 'y', seg: 14 }); lat(b, [[0, .54], [.13, .56], [.2, .63], [.225, .72], [.225, .82], [.2, .88], [0, .89]], 0, 0, 4.72, M2, { axis: 'y', seg: 14, crease: .7 });
    b.box(.17, .18, .1, -.07, .73, 4.9, D, { bevel: .015 }); b.box(.12, .13, .012, -.07, .73, 4.954, SENS, B0); b.cyl(.056, .1, .1, .755, 4.9, D, { rx: HP, seg: 10 }); b.cyl(.04, .012, .1, .755, 4.953, [0x1f5a3c, 0, 0, .85, 0, .1], { rx: HP, seg: 10 }); b.cyl(.022, .1, .085, .655, 4.89, OPT, { rx: HP, seg: 7 }); for (const k of [-1, 1]) b.box(.04, .2, .16, k * .235, .81, 4.7, D, B0);
    /* thermal camera with its cooling fins to starboard, equipment box to port */
    b.box(.26, .2, .34, -.47, 1.0, 4.62, L, { bevel: .025 }); for (let i = 0; i < 4; i++) b.box(.014, .15, .02, -.46 - i * .035, 1.0, 4.796, D, B0); b.cyl(.05, .03, -.4, 1.01, 4.795, SENS, { rx: HP, seg: 10 });
    b.box(.32, .3, .34, .47, .97, 4.6, D, { bevel: .03 }); b.box(.27, .25, .02, .47, .97, 4.775, M2, { bevel: .006 }); rivets(b, [[-.11, -.1], [.11, -.1], [.11, .1], [-.11, .1]].map(([x, y]) => [[.47 + x, .97 + y, 4.788], [0, 0, 1]]));
    b.sym(s => {
      lat(b, [[.055, .215], [.07, .235], [.095, .19], [.1, .02], [.06, -.34], [0, -.4]], s * .62, 1.52, 3.92, M2, { seg: 11, rx: -.06 }); b.cyl(.06, .012, s * .62, 1.532, 4.135, SENS, { rx: HP - .06, seg: 9 });
      lat(b, [[0, .2], [.05, .19], [.086, .06], [.07, -.34], [0, -.44]], s * 1.02, 1.42, 3.62, M2, { seg: 10, ry: s * .5 }); b.box(.05, .05, .05, s * 1.115, 1.42, 3.8, L, { ry: s * .5, bevel: .012 });
      for (let i = 0; i < 4; i++) b.box(.15, .008, .018, s * .4, 1.565 - i * .008, 4.18 + i * .038, HOLE, { rx: .2, bevel: 0 });
      /* wipers */
      const on = (z, x) => { const q = onSkin(fr, z, ax(fr, z, x), .025); return [s * q[0], q[1], z]; }; bar(b, on(3.95, .3), on(3.76, .56), .013, 'k', 4); bar(b, on(3.8, .3), on(3.7, .74), .018, 'k', 4);
      b.tube([[s * 1.2, 1.1, 2.3], [s * 1.33, .96, 2.14], [s * 1.42, 1.0, 1.96], [s * 1.44, 1.24, 1.8]], .02, 'k', { seg: 5, n: 8 });
      /* steps cut into the flank below the cockpit door, handle beside it */
      b.box(.03, .035, .2, s * 1.13, .8, 2.9, RUBBED, B0); bar(b, [s * 1.2, 1.2, 2.47], [s * 1.2, 1.55, 2.47], .014, RUBBED, 5);
    });
    b.cyl(.1, .03, .42, .685, 3.9, D, { seg: 12, rx: -.12 }); b.cyl(.08, .03, .42, .675, 3.9, [0xaab2b8, 0, 0, .6, 0, .2], { seg: 12, rx: -.12 });
    b.box(.4, .14, .2, 0, 2.225, 3.0, D, { bevel: .02 }); for (const x of [-.14, 0, .14]) b.sph(.062, x, 2.265, 3.09, SENS, { seg: 9 });
    b.sym(s => rivets(b, [...line(4.36, 3.52, 13, z => [z, 1.36]), ...line(4.2, 3.6, 9, z => [z, .78 + .55 * ((z - 3.88) / .5) ** 2]), ...line(1.02, 1.98, 9, y => [2.49, y]), ...line(2.4, 1.42, 9, z => [z, 1.12])].map(([z, y]) => { const q = nrm(fr, z, ay(fr, z, y), .004); return [[q[0][0] * s, q[0][1], z], [q[1][0] * s, q[1][1], 0]]; }), .011));
    /* wire cutters: hooked blade on the cockpit roof, another under the nose */
    cvm(b, [[.012, 2.2, 2.62], [.012, 2.2, 2.34], [.012, 2.56, 2.78], [.012, 2.6, 2.7]], D, { bv: .004 }); cvm(b, [[.014, 2.24, 2.56], [.014, 2.36, 2.66], [.014, 2.33, 2.72], [.014, 2.2, 2.68]], RUBBED, { bv: .004 }); cvm(b, [[.012, .62, 3.36], [.012, .62, 3.1], [.012, .36, 3.5], [.012, .34, 3.42]], D, { bv: .004 });

    /* ---- engines: round inlet behind the bullet of its gearbox, cowling, upturned suppressor ---- */
    b.sym(s => {
      const x = s * .93, sq = (z, w, h, e = .5, y = 2.52) => Array.from({ length: 18 }, (_, i) => { const a = i / 18 * TAU, c = Math.cos(a), t = Math.sin(a); return [x + Math.sign(c) * Math.abs(c) ** e * w / 2, y + Math.sign(t) * Math.abs(t) ** e * h / 2, z]; });
      const ring = (rows, col) => sheet(b, rows.map(q => { const p = sq(...q); return [...p, p[0]]; }), col, { c: [x, 2.52] });
      b.lathe([[.405, .3], [.385, .38], [.35, .375], [.3, .2]], x, 2.52, 0, M2, { seg: 18, crease: 1 }); b.lathe([[.3, .2], [.285, -.12], [0, -.12]], x, 2.52, 0, [0x23272b, 0, 0, .3, 0, .6], { seg: 14 }); for (let i = 0; i < 4; i++) b.box(.56, .05, .012, x, 2.52, -.1, L, { rz: i * PI / 4, bevel: 0 });
      b.lathe([[.11, -.1], [.12, .32], [.19, .5], [.2, .68], [.17, .84], [.1, .94], [0, .97]], x, 2.52, 0, D, { seg: 12, crease: 1.2 }); cv(b, [[.4, 2.34, .82], [.4, 2.68, .82], [.8, 2.4, .78], [.8, 2.62, .78], [.4, 2.34, .5], [.4, 2.68, .5], [.8, 2.4, .54], [.8, 2.62, .54]].map(([a, y, z]) => [s * a, y, z]), M, { bv: .02 });
      ring([[.31, .81, .81, 1], [.06, .84, .84, 1], [-.2, .82, .82, .86], [-.7, .79, .79, .66], [-1.2, .72, .74, .5]], M); for (const [z, w, e] of [[.07, .845, 1], [-.62, .8, .68]]) ring([[z + .008, w, w, e], [z - .008, w, w, e]], INK); ring([[.03, .85, .85, 1], [-.03, .847, .847, 1]], L);
      b.box(.006, .012, 1.0, x + s * .398, 2.44, -.6, INK, B0); for (const z of [-.3, -.52, -.78]) { b.box(.02, .09, .05, x + s * .395, 2.44, z, L, B0); b.box(.02, .03, .036, x + s * .403, 2.46, z, RUBBED, B0); } b.box(.014, .14, .3, x + s * .387, 2.64, -.86, D, B0); for (let i = 0; i < 3; i++) b.box(.02, .012, .28, x + s * .392, 2.6 + i * .04, -.86, L, B0);
      /* suppressor: the cowling carried on as a round-bottomed trough, open to the top with turning vanes, its stern rising to the rim */
      const U = [[-1.68, .555, 1.31, 2.87, 2.17, 0], [-2.1, .56, 1.32, 2.875, 2.2, 0], [-2.5, .57, 1.32, 2.88, 2.28, .2], [-2.82, .59, 1.315, 2.885, 2.42, .5], [-3.1, .63, 1.3, 2.89, 2.6, .95]], aft = (q, y) => q[0] - Math.max(0, y - 2.6) * q[5], tub = q => { const [z, a, o, yt, yb] = q; return [[s * a, yt, z], ...Array.from({ length: 9 }, (_, i) => { const t = PI * i / 8, c = -Math.cos(t); return [s * ((a + o) / 2 + (o - a) / 2 * Math.sign(c) * Math.abs(c) ** .5), 2.7 - (2.7 - yb) * Math.sin(t) ** .65, z]; }), [s * o, yt, z]].map(k => [k[0], k[1], aft(q, k[1])]); };
      ring([[-1.18, .74, .74, .5], [-1.45, .755, .73, .42], [-1.72, .76, .71, .36]], M); b.box(.7, .27, .03, x + s * .003, 2.735, -1.7, M2, B0);
      sheet(b, U.map(tub), M, { c: [x, 2.52] }); const E = tub(U[4]); sheet(b, [E, E.map(q => [q[0], U[4][3], aft(U[4], U[4][3])])], M, { c: [x, 2.52], flip: 1 }); b.box(.66, .4, .04, s * .965, 2.745, -3.205, D, { rx: -.76, bevel: 0 });
      sheet(b, U.map(q => [[q[1] + .05, q[3]], [q[1] + .07, 2.6], [q[2] - .07, 2.6], [q[2] - .05, q[3]]].map(([k, y]) => [s * k, y, aft(q, y)])), D, { c: [x, 2.52], flip: 1 }); for (const k of [1, 2]) sheet(b, U.map(q => { const e = q[k], d = k === 1 ? .055 : -.055; return [[s * e, q[3] + .003, aft(q, q[3])], [s * (e + d), q[3] + .003, aft(q, q[3])]]; }), L, { c: [x, 0] });
      b.box(.6, .3, .02, s * .96, 2.72, -1.735, SOOT, B0); for (let i = 0; i < 5; i++) b.box(.58 - i * .03, .26, .02, s * (.955 - i * .015), 2.7, -1.95 - i * .22, i % 2 ? SOOT : [0x2b2e30, 0, 0, .05, 0, .85], { rx: .75, bevel: 0 });
    });

    /* ---- fairing over the gearbox, from the cockpit roof back on to the boom ---- */
    const dg = spl([[2.72, .46, .06, .4, 2.2, 2.6], [2.4, .84, .25, .4, 2.2, 2.8], [1.8, 1.08, .5, .4, 2.2, 3], [1.1, 1.2, .68, .4, 2.2, 3.2], [.3, 1.22, .76, .5, 2.2, 3.2], [-.9, 1.22, .74, .5, 2.2, 3.2], [-2.0, 1.14, .62, .5, 2.16, 3], [-3.0, .94, .46, .5, 2.04, 2.6], [-4.4, .5, .14, .4, 1.9, 2.4]], 2); shell(b, dg, dg.map(q => q[0]), () => -.35, () => PI + .35, M, { t: 0 });
    for (const z of [1.55, .78, -1.0, -2.1]) seam(b, dg, z, .5, PI - .5); b.sym(s => { const k = s > 0 ? a => a : a => PI - a; const strip = (z0, z1, a, w, c, d, t) => skin(b, dg, z0, z1, Math.min(k(a), k(a + w)), Math.max(k(a), k(a + w)), c, t == null ? { d } : { d, t }); strip(-1.2, -1.9, .95, .42, M2, .01); strip(1.42, .92, 1.0, .1, GLOW, .012); });
    rivets(b, [1.62, .85, -.93].flatMap(z => line(.8, PI - .8, 13, a => nrm(dg, z, a))).concat([-1.07, -2.03].flatMap(z => line(.9, PI - .9, 11, a => nrm(dg, z, a)))));
    b.lathe([[.36, 0], [.34, .1], [.2, .14], [.14, .14]], 0, 2.92, 0, D, { axis: 'y', seg: 14 }); b.cyl(.135, .3, 0, 3.18, 0, [0x9aa0a4, 0, 0, .7, 0, .45], { seg: 12 });
    /* oil cooler outlets behind the engines */
    b.sym(s => { face(b, [[.14, -.06], [.128, .05], [.105, .02], [0, -.02]], s * .52, 2.04, -3.18, s, D, 12); });
    /* soot down the back of the fairing and over the root of the boom */
    b.sym(s => { const soot = (rows, zs, a, w, d) => { const k = z => Math.sin(PI * (.04 + .92 * ((zs[0] - z) / (zs[0] - zs.at(-1))) ** .7)) ** .8 * w / 2, lo = z => a + w / 2 - k(z), hi = z => a + w / 2 + k(z); shell(b, rows, zs, z => s > 0 ? lo(z) : PI - hi(z), z => s > 0 ? hi(z) : PI - lo(z), A(0x262a2e, 0, .95), { d, t: 0 }); }; soot(dg, [-2.95, -3.1, -3.35, -3.65, -4.0], .5, .5, .006); soot(fr, [-3.75, -3.95, -4.25, -4.6, -4.95, -5.25], .74, .42, .005); });

    /* ---- wings: gooseneck off the roof, level panel, fork of struts from the floor ---- */
    b.sym(s => {
      const S = [[.95, 2.26, 1.46, 1.0, .16], [1.24, 2.2, 1.44, .94, .2], [1.5, 2.02, 1.4, .84, .24], [1.74, 1.84, 1.36, .74, .24], [2.0, 1.74, 1.34, .7, .22], [2.92, 1.72, 1.32, .66, .2]].map(([x, y, z, c, t]) => ({ x: s * x, y, z, c, t })), R = S[4], T = S[5]; foil(b, S, M);
      rib(foil, b, R, T, .5); patch(foil, b, R, T, .56, .92, [.25, .75], M2, .004); rivets(b, [.2, .72].flatMap(c => line(2.05, 2.88, 7, x => [[s * x, 1.733 + .068, 1.33 - c * .68], [0, 1, 0]])));
      lat(b, [[0, .36], [.06, .34], [.1, .22], [.105, -.12], [.07, -.32], [0, -.38]], s * 2.93, 1.725, 1.0, L, { seg: 12, crease: .9 }); b.box(.03, .035, .07, s * 3.03, 1.735, 1.16, s > 0 ? PORT : STBD, B0);
      bar(b, [s * 1.2, .98, .98], [s * 1.84, 1.66, 1.06], .042, D, 7); bar(b, [s * 1.2, .98, 1.28], [s * 1.84, 1.66, 1.18], .034, D, 7); for (const z of [.98, 1.28]) b.box(.09, .1, .1, s * 1.23, .98, z, L, B0); b.box(.12, .1, .26, s * 1.85, 1.66, 1.12, L, B0);
      pylon(b, s * 2.02, 1.7, 1.0, .72, .24, D, .06); pylon(b, s * 2.68, 1.7, 1.0, .72, .24, D, .06);
      /* Hellfire: launcher with four rails, electronics box behind, missiles in olive with their bands */
      const x = s * 2.68; b.box(.3, .1, 1.0, x, 1.43, .95, D, { bevel: .02 }); b.box(.1, .44, .84, x, 1.18, .93, D, B0); b.box(.2, .18, .16, x, 1.36, .4, L, B0);
      for (const dx of [-.19, .19]) for (const y of [1.28, .95]) {
        const X = x + dx, k = Math.sign(dx); b.box(.09, .05, 1.2, X - k * .1, y + .03, .92, L, B0); b.box(.05, .1, .05, X - k * .075, y + .04, 1.36, RUBBED, B0);
        b.lathe([[0, 0], [.089, .01], [.089, 1.34], [.084, 1.47]], X, y, .18, OLD, { seg: 7, crease: .9 }); b.lathe([[.084, 1.47], [.066, 1.56], [0, 1.63]], X, y, .18, [0x1a2620, 0, 0, .9, 0, .08], { seg: 7, crease: 1.2 }); stripe(b, X, y, 1.26, .035, .0915, 0xa8892c, 7); stripe(b, X, y, .6, .03, .0915, 0x5f4226, 7);
        for (const a of [PI / 4, -PI / 4]) { b.box(.33, .012, .2, X, y, .3, D, { rz: a, bevel: 0 }); b.box(.25, .012, .1, X, y, 1.42, D, { rz: a, bevel: 0 }); }
      }

      /* ---- six-barrelled gun at the window: arm, cradle, motor, belt in, sleeve for the empties ---- */
      const g = 0, h = GUN[1], L0 = b.parts.get('body'), n0 = L0.length; b.box(.36, .07, .08, s * -.14, 1.18, 1.72, L, B0); b.cyl(.035, .15, g, 1.24, 1.72, 'm', { seg: 8 });
      const at = [s * GUN[0], h, GUN[2]], G0 = b.part(s > 0 ? 'gunL' : 'gunR', at).parts.get(b.cur), n1 = G0.length; b.box(.17, .035, .3, g, 1.3, 1.74, L, B0); for (const k of [-1, 1]) b.box(.018, .16, .1, g + k * .085, 1.37, 1.8, L, B0);
      b.cyl(.075, .24, g, h, 1.78, GUNM, { rx: HP, seg: 12 }); b.cyl(.09, .07, g, h, 1.93, D, { rx: HP, seg: 10 }); b.cyl(.04, .2, g + s * .1, h + .06, 1.7, D, { rx: HP, seg: 8 }); b.box(.12, .12, .16, g - s * .06, h + .07, 1.72, D, B0); for (const z of [2.12, 2.5]) b.cyl(.064, .028, g, h, z, D, { rx: HP, seg: 10 }); b.cyl(.02, .6, g, h, 2.24, HOLE, { rx: HP, seg: 6 });
      for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; b.cyl(.0135, .64, g + Math.cos(a) * .044, h + Math.sin(a) * .044, 2.26, GUNM, { rx: HP, seg: 4 }); } for (const k of [-1, 1]) bar(b, [g + k * .05, h, 1.66], [g + k * .07, h + .02, 1.5], .012, 'k', 5); b.box(.18, .02, .02, g, h + .02, 1.5, 'k', B0);
      b.lathe(Array.from({ length: 11 }, (_, i) => [.048 + (i % 2) * .012, -.7 + i * .07]), g + s * .02, h - .06, 1.86, D, { axis: 'y', seg: 6, crease: 1.2 });
      b.part('body'); for (const q of L0.slice(n0)) q.translate(0, 0, -1.72).rotateY(s * OUT).translate(s * GUN[0], 0, GUN[2]); for (const q of G0.slice(n1)) q.translate(at[0], h, at[2] - 1.72).rotateY(s * OUT).translate(0, -h, 0);
      chute(b, [[s * 1.42, h + .02, 1.82], [s * 1.26, 1.3, 1.78], [s * 1.04, 1.3, 1.74], [s * .5, 1.1, 1.5]], .1, .05, 9, 'k', L);
      /* ---- main gear: sponson, drag beam, shock strut ---- */
      fairing(b, [[2.92, s * 1.08, .82, .1, .1], [2.84, s * 1.12, .82, .32, .22], [2.6, s * 1.16, .82, .42, .3, 3.4], [2.02, s * 1.17, .81, .42, .3, 3.4], [1.84, s * 1.13, .8, .3, .22]], M);
      bar(b, [s * 1.2, .76, 2.0], [s * 1.27, .36, 1.14], .075, D, 7); bar(b, [s * 1.27, .38, 1.12], [s * 1.27, .74, 1.12], .042, CHROME, 8); bar(b, [s * 1.27, .72, 1.12], [s * 1.255, 1.5, 1.12], .062, D, 8); b.box(.1, .12, .14, s * 1.28, .34, 1.12, D, B0); wheel(b, s * 1.42, .33, 1.12, .33, .22, s);
      /* flare boxes on the flank of the boom, warning receivers */
      b.box(.08, .24, .34, s * .56, 1.3, -4.9, D, B0); for (let i = 0; i < 4; i++) b.box(.012, .07, .1, s * .602, 1.245 + (i % 2) * .11, -4.98 + (i >> 1) * .15, HOLE, B0); b.cyl(.09, .1, s * .55, 1.32, -5.35, D, { rz: HP, seg: 10 }); b.cyl(.065, .02, s * .605, 1.32, -5.35, L, { rz: HP, seg: 10 });
    });

    /* ---- 30 mm chain gun on the left inner station: cradle, receiver, drive motor, recoil sleeves, slotted muzzle ---- */
    const GX = 2.02, GY = 1.2; b.box(.2, .06, .7, GX, 1.44, .98, L, B0); for (const z of [.72, 1.24]) b.box(.24, .2, .05, GX, 1.34, z, D, B0);
    b.box(.17, .22, .66, GX, GY, .78, GUNM, { bevel: .03 }); b.box(.2, .12, .3, GX, GY - .1, .62, D, B0); b.cyl(.06, .34, GX + .13, GY + .06, .74, D, { rx: HP, seg: 10 }); b.box(.12, .2, .22, GX - .13, GY + .02, .86, L, B0); b.cyl(.085, .09, GX, GY, 1.15, D, { rx: HP, seg: 12 });
    for (const k of [-1, 1]) { b.cyl(.028, .5, GX + k * .1, GY - .07, 1.34, D, { rx: HP, seg: 8 }); b.cyl(.016, .1, GX + k * .1, GY - .07, 1.63, CHROME, { rx: HP, seg: 6 }); } b.box(.27, .07, .05, GX, GY - .05, 1.6, D, B0);
    b.lathe([[.05, 1.16], [.05, 1.62], [.032, 1.68], [.03, 2.42], [.054, 2.45], [.054, 2.69], [.02, 2.7], [.02, 2.55]], GX, GY, 0, GUNM, { seg: 10, crease: .6 }); for (let i = 0; i < 4; i++) { const a = (i + .5) * HP; b.box(.02, .008, .15, GX + Math.cos(a) * .054, GY + Math.sin(a) * .054, 2.57, HOLE, { rz: a + HP, bevel: 0 }); }
    chute(b, [[GX - .16, GY + .04, .86], [1.6, 1.06, .72], [1.28, 1.02, .7], [.95, 1.0, .74], [.4, 1.02, .86]], .15, .07, 11, D, L);
    /* ---- nineteen-tube rocket pod on the right one: bands, lugs, tubes with the noses of the rockets ---- */
    b.lathe([[0, -.84], [.1, -.84], [.16, -.78], [.2, -.62], [.2, .8], [.185, .84], [.17, .82], [.168, .75]], -GX, 1.26, 1.0, OLD, { seg: 16, crease: .6 }); for (const z of [-.25, .28]) hoop(b, -GX, 1.26, 1.0 + z, .05, .212, D, 16); for (const z of [.76, 1.26]) b.box(.07, .06, .09, -GX, 1.465, z, L, B0);
    b.cyl(.17, .02, -GX, 1.26, 1.75, L, { rx: HP, seg: 14 }); let n = 0; for (const [c, q] of [[12, .138], [6, .072], [1, 0]]) for (let i = 0; i < c; i++, n++) { const a = i / c * TAU + .2, px = -GX + Math.cos(a) * q, py = 1.26 + Math.sin(a) * q; if (n % 5 === 3) b.lathe([[.028, .764], [0, .765]], px, py, 1.0, HOLE, { seg: 6 }); else { b.lathe([[.029, .762], [.018, .787], [0, .8]], px, py, 1.0, 0x5c6146, { seg: 5 }); } }

    /* ---- refuelling probe: housing on the right flank, inner tube, straps, cable, tip ---- */
    fairing(b, [[3.2, -1.36, .94, .28, .28, 2], [2.95, -1.33, .94, .36, .34, 2.2], [2.55, -1.24, .92, .5, .38], [2.2, -1.14, .9, .4, .32], [1.95, -1.08, .88, .16, .14]], M);
    b.lathe([[0, 0], [.1, 0], [.135, .1], [.135, 2.38], [.085, 2.48], [.082, 4.0], [.1, 4.03], [.1, 4.2], [.05, 4.32], [.05, 4.44], [0, 4.46]], -1.36, .94, 2.6, M, { seg: 11, crease: .8 }); for (const z of [3.05, 3.75, 4.98]) hoop(b, -1.36, .94, z, .05, .143, D, 11);
    b.cyl(.086, .1, -1.36, .94, 6.98, RUBBED, { rx: HP, seg: 10, rt: .7 }); rail(b, [[-1.36, 1.085, 2.8], [-1.36, 1.085, 5.0], [-1.36, 1.03, 5.1], [-1.36, 1.03, 6.5]], .011, 'k', 4); b.box(.05, .09, .06, -1.36, 1.08, 6.2, D, B0); bar(b, [-1.36, .94, 3.8], [-.84, .86, 4.05], .03, D, 6);

    /* ---- roof and boom: aerials, cooling spine, drive shaft cover ---- */
    b.box(.05, .18, .24, .36, 2.32, 2.2, D, { bevel: .01 }); cv(b, [[-.01, 2.12, 2.5], [.01, 2.12, 2.5], [-.01, 2.12, 2.36], [.01, 2.12, 2.36], [-.01, 2.5, 2.1], [.01, 2.5, 2.1], [-.01, 2.5, 2.0], [.01, 2.5, 2.0]].map(([x, y, z]) => [x + .84, y, z]), D, { bv: .003 });
    bar(b, [-.3, 2.62, 1.5], [-.3, 2.86, 1.5], .016, 'k', 4); b.torus(.09, .014, -.3, 2.95, 1.5, 'k', { ry: HP, seg: 10 }); for (const z of [-2.75, -3.05]) b.box(.03, .06, .14, 0, 2.6 + (z + 2.75) * .28, z, D, B0);
    const cover = z => 2.07 + (z + 3.95) * .098; cvm(b, [[.13, 1.98, -3.9], [.1, 2.07, -3.95], [.1, 1.6, -7.9], [.07, 1.69, -7.8]], M2, { bv: .015 }); for (const z of [-4.7, -5.5, -7.1]) b.box(.225, .02, .03, 0, cover(z), z, D, B0);
    cvm(b, [[.012, 2.0, -4.25], [.012, 2.0, -4.5], [.01, 2.32, -4.4], [.01, 2.32, -4.52]], D, { bv: .003 }); b.box(.02, .02, .42, 0, 2.31, -4.6, D, B0); whip(b, .2, 1.76, -5.5, .75, -.35); b.box(.07, .1, .1, 0, 1.84, -6.75, D, B0);
    /* tube aerial on brackets along the left side of the boom */
    { const at = (z, d) => { const q = onSkin(fr, z, ay(fr, z, 1.12), d); return [...q, z]; }, zs = [-3.5, -4.4, -5.3, -6.1]; rail(b, zs.map(z => at(z, .07)), .011, 'k', 4); for (const z of zs) bar(b, at(z, -.02), at(z, .085), .014, L, 4); }
    for (const z of [-3.02, -4.3, -5.62, -7.1]) seam(b, fr, z, 0, TAU - .01); rivets(b, [-3.1, -4.38, -5.54, -7.02].flatMap(z => [0, PI].flatMap(o => line(-.5, 1.0, 8, a => nrm(fr, z, o ? PI - a : a))))); rivets(b, [1, -1].flatMap(s => line(-2.9, -5.4, 16, z => { const q = nrm(fr, z, ay(fr, z, 1.3)); return [[q[0][0] * s, q[0][1], z], [q[1][0] * s, q[1][1], 0]]; })));
    b.sym(s => { const a = s > 0 ? 0 : PI - .5; skin(b, fr, -3.3, -3.75, a, a + .5, M2, { d: .008 }); });
    rivets(b, [1, -1].flatMap(s => [.7, 1.1].flatMap(y => line(2.36, 1.45, 8, z => { const q = nrm(fr, z, ay(fr, z, y)); return [[q[0][0] * s, q[0][1], z], [q[1][0] * s, q[1][1], 0]]; }))));
    seam(b, fr, 4.42, -.9, 1.1); seam(b, fr, 4.42, PI - 1.1, PI + .9); rivets(b, [4.36, 3.99].flatMap(z => [0, PI].flatMap(o => line(-.7, 1.05, 9, a => nrm(fr, z, o ? PI - a : a)))).concat([1, -1].flatMap(s => line(3.3, 2.7, 6, z => { const q = nrm(fr, z, ay(fr, z, .68)); return [[q[0][0] * s, q[0][1], z], [q[1][0] * s, q[1][1], 0]]; }))));
    b.sym(s => { for (const [z, y] of [[4.02, 1.42], [4.24, 1.4]]) { const q = nrm(fr, z, ay(fr, z, y)); b.box(.03, .05, .1, s * q[0][0], y, z, L, { rz: s * -.6, bevel: 0 }); } });
    /* belly: aerials, hook hatch, drain mast */
    b.box(.5, .02, .6, 0, .586, .1, M2, B0); for (const z of [1.9, -1.0]) cvm(b, [[.01, .6, z], [.01, .6, z - .22], [.01, .41, z - .12], [.01, .41, z - .24]], D, { bv: .003 }); b.box(.12, .04, .12, .3, .58, -.6, D, B0); bar(b, [0, .6, -2.2], [0, .42, -2.26], .02, D, 5); b.box(.03, .03, .5, 0, .42, -2.45, D, B0);
    /* the holder's colour: one narrow, chipped band round the boom and over its shaft cover */
    b.sym(s => { const a = s > 0 ? .78 : PI - .92; skin(b, fr, -5.3, -5.8, a, a + .14, GLOW, { d: .012 }); });
    const BAND = [-5.95, -6.45]; skin(b, fr, ...BAND, -.6, PI + .6, SIDE, { d: .011 }); cvm(b, [[.135, 1.75, BAND[0]], [.105, cover(BAND[0]) + .012, BAND[0]], [.13, 1.72, BAND[1]], [.1, cover(BAND[1]) + .012, BAND[1]]], SIDE, { bv: .01 });
    for (const [z, w, a, c] of [[-5.97, .06, .5, .45], [-6.43, .07, .95, .4], [-6.0, .08, 1.95, .3], [-6.41, .06, 2.4, .5], [-6.2, .05, .1, .16], [-5.98, .05, -.3, .4]]) skin(b, fr, z + w / 2, z - w / 2, a, a + c, M, { d: .0135, t: 0 });

    /* ---- fin, tail rotor gearbox, stabilator, tail wheel ---- */
    const FL = [[.98, -8.35, 1.05, .16], [1.5, -7.86, 1.76, .15], [1.95, -8.22, 1.66, .14], [3.15, -9.3, 1.26, .17], [3.5, -9.55, 1.2, .19], [3.72, -9.75, .86, .16]].map(([y, z, c, t]) => ({ x: 0, y, z, c, t })); fin(b, FL, M);
    rib(fin, b, FL[2], FL[3], .72, [.04, .97], INK, .004); patch(fin, b, FL[2], FL[3], .36, .7, [.3, .62], M2, .006);
    b.sph(.27, -.03, 3.5, -9.93, M2, { seg: 12, sx: .85, sz: 1.35 }); b.cyl(.12, .3, -.24, 3.5, -9.93, D, { rz: HP, seg: 12 }); b.cyl(.045, .08, 0, 3.8, -10.1, PORT, { seg: 7, rt: .7 }); for (const y of [2.55, 2.75]) b.box(.09, .09, .2, 0, y, -10.35 - (y - 2.55) * .2, D, B0); for (const y of [2.1, 2.45, 2.8]) for (const s of [-1, 1]) b.box(.03, .025, .16, s * (.13 - (y - 2.1) * .02), y, -8.86 - (y - 2.1) * .92, RUBBED, B0);
    for (const k of [-1, 1]) { const R = { x: k * .06, y: 1.5, z: -8.6, c: 1.06, t: .13 }, T = { x: k * 2.19, y: 1.5, z: -8.66, c: .98, t: .11 }; foil(b, [R, T], M); rib(foil, b, R, T, .45); for (const u of [.45, .8]) patch(foil, b, R, T, u, u + .05, [.9, .94], L, .005); }
    b.box(.3, .1, .5, 0, 1.5, -9.0, D, { bevel: .03 });
    bar(b, [0, .98, -7.1], [0, .28, -7.66], .055, D, 6); bar(b, [0, 1.0, -7.62], [0, .56, -7.68], .06, D, 7); bar(b, [0, .58, -7.68], [0, .32, -7.7], .038, CHROME, 7); b.sym(s => b.box(.03, .26, .08, s * .1, .28, -7.71, D, B0)); b.box(.24, .05, .1, 0, .41, -7.7, D, B0); wheel(b, 0, .19, -7.72, .19, .13, 0, 12);

    /* ---- rotors ---- */
    /* head as in the photographs: barrel of a hub on a stepped bare mast, four stout arms with damper, pitch horn and rod, and between the
       blades the four box weights that take out the vibration; at speed the game keeps what is within .14 of the radius */
    {
      const HY = 3.42, RR = 8.18, C = .56, BL = A(0x363b41, .75, .7), HUB = A(0x24282c, .15, .6), PLATE = A(0x3b4146, .2, .55), BOX = A(0x42484d, .15, .6), STEEL = A(0xa6aaab, .85, .38); b.part('rotor', [0, HY, 0], null);
      b.lathe([[.15, -.5], [.15, -.33], [.185, -.3], [.185, -.16]], 0, HY, 0, STEEL, { axis: 'y', seg: 14, crease: .6 }); lat(b, [[.16, -.43], [.36, -.42], [.38, -.37], [.16, -.35]], 0, HY, 0, D, { axis: 'y', seg: 14 });
      b.lathe([[.18, -.22], [.36, -.18], [.41, -.08], [.41, .08], [.35, .17], [0, .19]], 0, HY, 0, HUB, { axis: 'y', seg: 16, crease: .5 }); b.lathe([[.2, .18], [.2, .33], [.15, .36], [0, .365]], 0, HY, 0, PLATE, { axis: 'y', seg: 12, crease: .5 }); b.cyl(.07, .03, 0, HY + .375, 0, STEEL, { seg: 8 });
      const cut = ([r, k, t = .11, sw = 0, lift = 0]) => ({ at: r * RR, pts: naca((sw - .3 * k) * C, k * C, t, .05 - .02 * RR * r * r + lift, 1) });
      for (let i = 0; i < 4; i++) {
        const a = i * HP + .4, c = Math.cos(a), n = Math.sin(a), P = (r, w, y) => [c * r + n * w, HY + y, -n * r + c * w], L = [[.128, .4, .28], [.155, 1, .15], [.55, 1], [.935, 1], [1, .66, .08, -.5, -.12]].map(cut);
        b.loft(L.slice(0, 4), 0, HY, 0, BL, { axis: 'x', ry: a, crease: 1.1 }); b.loft(L.slice(3), 0, HY, 0, A(0x454b52, .75, .7), { axis: 'x', ry: a, crease: 1.1 });
        /* arm, bearing housing on it, cuff with the two bolts that hold the blade */
        b.loft([[.3, .44, .32], [.52, .47, .31], [.78, .36, .26], [1.0, .25, .2]].map(([r, w, h]) => ({ at: r, pts: S.sup(w, h, 4, .02, 0, 8) })), 0, HY, 0, HUB, { axis: 'x', ry: a, crease: .7 }); b.box(.3, .07, .24, ...P(.56, 0, .19), PLATE, { ry: a, bevel: .02 }); b.box(.13, .24, .3, ...P(1.04, 0, .03), PLATE, { ry: a, bevel: 0 }); for (const w of [-.07, .07]) b.cyl(.035, .06, ...P(1.04, w, .17), STEEL, { seg: 6 });
        /* damper on the one side, horn and rod on the other, lead to the blade's heating */
        bar(b, P(.3, -.4, .06), P(.66, -.34, .06), .062, D, 7); bar(b, P(.64, -.34, .06), P(.97, -.2, .05), .032, STEEL, 6); b.box(.14, .1, .26, ...P(.74, .26, -.02), D, { ry: a, bevel: 0 }); bar(b, P(.72, .36, .02), P(.6, .34, -.5), .027, 'k', 5); b.tube([P(.24, .12, .24), P(.5, .2, .27), P(.78, .17, .2), P(1.0, .1, .19)], .016, 'k', { seg: 4, n: 5 });
        const e = a + PI / 4, q = r => [Math.cos(e) * r, -Math.sin(e) * r]; b.box(.62, .06, .15, q(.42)[0], HY + .28, q(.42)[1], D, { ry: e, bevel: 0 }); b.box(.27, .19, .46, q(.82)[0], HY + .29, q(.82)[1], BOX, { ry: e, bevel: .025 });
      }
    }
    b.part('tailrotor', [-.42, 3.5, -9.93]); b.cyl(.1, .16, -.44, 3.5, -9.93, D, { rz: HP, seg: 10 }); b.cyl(.05, .26, -.46, 3.5, -9.93, 'm', { rz: HP, seg: 7 });
    for (let i = 0; i < 4; i++) b.loft([[.06, .45, .4], [.2, 1, .14], [1, .9, .11]].map(([r, k, t]) => ({ at: r * 1.675, pts: naca(k * .0875, k * .25, t, -.06).map(q => [q[1], q[0]]) })), -.42, 3.5, -9.93, A(0x363b41, .75, .7), { axis: 'y', rx: i * HP + .3, crease: 1.1 });

    b.meta.muzzle = [2.68, 1.1, 1.8]; b.meta.muzzle2 = [-2.68, 1.1, 1.8]; b.meta.muzzleB = [2.02, 1.2, 2.7]; b.meta.mh = 4.1; b.meta.crew = { yaw: OUT, out: .6 };
    b.meta.seats = [[-1.08, .78, .44], [1.08, .78, .44], [-1.08, .78, -.5], [1.08, .78, -.5]]; b.meta.doors = [[1.44, 2.06, -.04], [-1.44, 2.06, -.04]]; b.meta.man = .78; slivers(b); grow(b, .7, -1.25);
  },
});
