/* Helicopters of Gen. Halden's special operations force, in metres, z 0 at the rotor mast. Forward is +z. */
import * as THREE from 'three';
import { toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js';
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { HELI, foil, spl } from './air.js';
import { TAU, lat, GUNM, HOLE, SENS, OPT, cv, cvm, bar, rail, grow } from './west_kit.js';
import { A, RED, GRN, at, hull, rib, chinook } from './west_air.js';
import { add, sub, dot, cross, len, unit } from './figure.js';

const M = A(0x3e454d, .15, .62), D = A(0x292e33, .2, .6), L = A(0x515962, .15, .62), OLD = A(0x4d5440, .1, .6);

/* ---------------- Little Bird: a skin with holes in it, and what lies on that skin ---------------- */
const FRM = A(0x33393f, .3, .5), PLEX = [0x4d606c, 0, 0, .6, 0, .1], GLOSS = [0x647d8b, 0, 0, .75, 0, .08], TINT = [0x1c303e, 0, 0, .9, 0, .08], LENS = [0xc8c4b0, 0, 0, .3, 0, .15], CLAMP = A(0x8b8f90, .7, .45), WORN = A(0x7c7f80, .75, .42), BURNT = A(0x5b4334, .8, .42), RUBR = A(0x17181a, 0, .9), BALL = [0x151718, 0, 0, .4, 0, .25];
const STEELD = A(0x4a4d50, .8, .38), OLDD = A(0x3c4232, .1, .65), PAD = A(0x3d3f40, .05, .92), STRAP = A(0x776b50, 0, .95), ROPE = A(0x3f4a30, 0, .95), BRASS = A(0xb59a5a, .8, .4), INK = A(0x15171a, .1, .8), LATCH = A(0x596066, .5, .5), FORM = [0xffffff, 1, 0, 0, .13, .4], BAND = [0xbcbcbc, 1, 0, .1, .03, .6];
/* smooth curve through points of two or three numbers, asked for by its share of the way; less tension keeps closer to the straight line */
const path = (P, k = .5) => { const c = new THREE.CatmullRomCurve3(P.map(q => new THREE.Vector3(q[0], q[1], q[2] || 0)), false, 'catmullrom', k), n = P[0].length; return t => { const u = Math.min(.99999, Math.max(0, t)) * (P.length - 1), v = c.getPoint(u / (P.length - 1)); return [v.x, v.y, v.z].slice(0, n); }; };
const keel = path([[.8, 1.62], [.9, 1.8], [1.05, 1.95], [1.2, 2.03], [1.33, 2.05], [1.46, 2.02], [1.6, 1.94]]);
/* faces listed as four corners and the way they look */
const solid = (b, F, col, crease = .7) => { const pos = []; for (const [p, q, r, s, n] of F) for (const t of [[p, q, r], [p, r, s]]) { const c = cross(sub(t[1], t[0]), sub(t[2], t[0])); if (len(c) < 1e-9) continue; for (const v of dot(c, n) < 0 ? [t[0], t[2], t[1]] : t) pos.push(...v); } const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); return b._add(toCreasedNormals(g, crease), col, 0, 0, 0, 1, 1, 1); };
/* body of fuselage rows [z, w, up, down, cy, eu, el]: a point on it with its normal, by station and angle or by the ray from C */
const body = (rows, C) => {
  const F = (x, y, z) => { if (z > rows[0][0]) return 2; const [, w, u, d, c, eu, el] = at(rows, z), q = y - c, e = q < 0 ? el : eu; return Math.abs(2 * x / w) ** e + Math.abs(q / (q < 0 ? d : u)) ** e; };
  const on = p => { const e = .006, n = [0, 1, 2].map(i => { const a = p.slice(), c = p.slice(); a[i] += e; c[i] -= e; return F(...a) - F(...c); }); return [p, unit(n)]; };
  return {
    ang: (z, y) => { const [, , u, d, c, eu, el] = at(rows, z), q = y - c; return q > 0 ? Math.asin(Math.min(1, q / u) ** (eu / 2)) : -Math.asin(Math.min(1, -q / d) ** (el / 2)); },
    pt: (z, a) => { const [, w, u, d, c, eu, el] = at(rows, z), C = Math.cos(a), S = Math.sin(a), k = 2 / (S < 0 ? el : eu); return on([Math.sign(C) * Math.abs(C) ** k * w / 2, c + Math.sign(S) * Math.abs(S) ** k * (S < 0 ? d : u), z]); },
    ray: p => { const d = unit(sub(p, C)); let a = 0, c = 3; for (let i = 0; i < 24; i++) { const m = (a + c) / 2; F(...add(C, d, m)) < 1 ? a = m : c = m; } return on(add(C, d, a)); },
  };
};
/* plate of skin with a thickness, over f(s, t) = [point, normal]; one: without its inner face */
const shell = (b, f, n, m, col, o = {}) => {
  const d = o.d ?? 0, t = o.t ?? .025, G = [0, 1].map(k => Array.from({ length: n + 1 }, (_, i) => Array.from({ length: m + 1 }, (_, j) => { const [p, q] = f(i / n, j / m); return [add(p, q, k ? -t : d), q]; }))), L = [], P = (k, i, j) => G[k][i][j][0];
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) { const q = G[0][i][j][1]; L.push([P(0, i, j), P(0, i + 1, j), P(0, i + 1, j + 1), P(0, i, j + 1), q]); if (!o.one) L.push([P(1, i, j), P(1, i + 1, j), P(1, i + 1, j + 1), P(1, i, j + 1), q.map(v => -v)]); }
  for (const [j, c] of [[0, 1], [m, m - 1]]) for (let i = 0; i < n; i++) L.push([P(0, i, j), P(0, i + 1, j), P(1, i + 1, j), P(1, i, j), sub(P(0, i, j), P(0, i, c))]);
  for (const [i, c] of [[0, 1], [n, n - 1]]) for (let j = 0; j < m; j++) L.push([P(0, i, j), P(0, i, j + 1), P(1, i, j + 1), P(1, i, j), sub(P(0, i, j), P(0, c, j))]);
  return solid(b, L, col, .8);
};
/* strip along points of a skin, w wide (or a width for each) and h proud of it; on: no back; flat: only its face, for lines and light */
const ribbon = (b, Q, w, h, col, o = {}) => {
  const n = Q.length, L = [], W = typeof w === 'function' ? w : () => w, up = h + (o.lift || 0), dn = -(o.d0 ?? .014);
  const R = Q.map(([p, q], i) => { const a = Q[i ? i - 1 : o.loop ? n - 2 : 0][0], c = Q[i < n - 1 ? i + 1 : o.loop ? 1 : n - 1][0], s = unit(cross(unit(sub(c, a)), q)); return [-1, 1].map(k => add(p, s, k * W(i) / 2)).map(v => [add(v, q, up), add(v, q, dn), s, q]); });
  for (let i = 0; i < n - 1; i++) { const [a, c] = R[i], [e, f] = R[i + 1], q = Q[i][1], s = a[2]; L.push([a[0], c[0], f[0], e[0], q]); if (o.flat) continue; if (!o.on) L.push([a[1], c[1], f[1], e[1], q.map(v => -v)]); L.push([a[0], a[1], e[1], e[0], s.map(v => -v)], [c[0], c[1], f[1], f[0], s]); }
  if (!o.flat && !o.loop) for (const [i, j] of [[0, 1], [n - 1, n - 2]]) L.push([R[i][0][0], R[i][1][0], R[i][1][1], R[i][0][1], sub(Q[i][0], Q[j][0])]);
  return solid(b, L, col, o.flat ? 1.2 : .6);
};
/* rivet heads along a line of the skin, st apart */
const studs = (b, Q, st, r = .009) => { const L = []; let left = st / 2; for (let i = 1; i < Q.length; i++) { const [p, n] = Q[i - 1], q = Q[i][0], l = len(sub(q, p)), t = unit(sub(q, p)); for (; left < l; left += st) { const c = add(p, t, left), m = unit(add(n, sub(Q[i][1], n), left / l)), s = cross(t, m), e = add(c, m, .0075), K = [[1, 0], [-.5, .87], [-.5, -.87]].map(([u, v]) => add(add(add(c, t, u * r), s, v * r), m, .001)); K.forEach((k, j) => L.push([k, K[(j + 1) % 3], e, e, m])); } left -= l; } return solid(b, L, A(0x565b5e, .4, .5), 1.4); };
const sheet = (b, f, n, m, up, col) => { const L = []; for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) L.push([f(i / n, j / m), f((i + 1) / n, j / m), f((i + 1) / n, (j + 1) / m), f(i / n, (j + 1) / m), up]); return solid(b, L, col, .4); };
/* round thing along points with a radius at each */
const hose = (b, P, R, col, seg = 8, o = {}) => { const n = P.length, r = typeof R === 'function' ? R : i => (Array.isArray(R) ? R[i] : R), ref = o.ref || [0, 0, 1], T = P.map((p, i) => { const t = unit(sub(P[Math.min(n - 1, i + 1)], P[Math.max(0, i - 1)])); let u = cross(t, ref); u = unit(len(u) < .05 ? cross(t, [1, 0, 0]) : u); return [u, cross(u, t)]; }); return b.loft(P.map((_, k) => ({ at: k, pts: Array.from({ length: seg }, (_, i) => [Math.cos(i / seg * TAU), Math.sin(i / seg * TAU)]) })), 0, 0, 0, col, { crease: 1.1, warp: (u, v, k) => add(add(P[k], T[k][0], u * r(k)), T[k][1], v * r(k) * (o.flat ?? 1)) }); };
/* ammunition chute: links laid along a path */
const belt = (b, f, n) => { for (let i = 0; i < n; i++) { const p = f(i / (n - 1)), q = f(Math.min(1, (i + .5) / (n - 1))), a = f(Math.max(0, (i - .5) / (n - 1))), d = sub(q, a), l = len(d); b.box(.05, l * .8, .1, ...p, i % 2 ? STEELD : GUNM, { bevel: 0, rx: Math.acos(d[1] / l), ry: Math.atan2(d[0], d[2]) }); } };
/* wear on the piece just added, by vertex. 1: skin, soot round and behind the exhaust, dust under the belly, sun on top; 2: skid tubes
   rubbed bare; 3: pod, burnt at both ends */
const weather = (b, kind) => {
  const g = b.parts.get(b.cur).at(-1), P = g.attributes.position, N = g.attributes.normal, C = g.attributes.color, R = g.attributes.aRough, sm = (a, c, v) => { const t = Math.min(1, Math.max(0, (v - a) / (c - a))); return t * t * (3 - 2 * t); };
  for (let i = 0; i < P.count; i++) {
    const x = P.getX(i), y = P.getY(i), z = P.getZ(i), ny = N.getY(i); let c = [C.getX(i), C.getY(i), C.getZ(i)], r = R.getX(i); const to = (q, k) => { c = c.map((v, j) => v + (q[j] - v) * k); };
    if (kind === 1) {
      const d = Math.hypot(x, (y - 1.28) * .8, z + 1.9 + Math.max(0, -1.9 - z) * .55), s = sm(.75, .18, d) * .8; to([.062, .06, .056], sm(.9, .55, y) * sm(.3, -.5, ny) * .5); to([.044, .052, .062], sm(.55, 1, ny) * .45); to([.006, .006, .006], s); r += s * .25;
    } else if (kind === 2) to([.2, .2, .2], sm(.2, -.8, ny) * .7 + sm(.16, .06, y) * sm(.5, 1, ny) * .15); else to([.012, .012, .012], sm(-.72, -.98, z) * .8 + sm(.4, .56, z) * .35);
    C.setXYZ(i, ...c); R.setX(i, Math.min(1, r));
  }
};
/* broken camouflage, laid over the last n pieces face by face */
const broken = (b, n) => { const K = [0x565641, 0x3b4231, 0x453a2b, 0x67604a].map(h => new THREE.Color(h).toArray()); for (const g of b.parts.get(b.cur).slice(-n)) { const P = g.attributes.position, C = g.attributes.color; for (let i = 0; i < P.count; i += 3) { const [x, y, z] = [0, 1, 2].map(a => (P.array[i * 3 + a] + P.array[i * 3 + 3 + a] + P.array[i * 3 + 6 + a]) / 3), v = Math.sin(x * 31 + 2 * Math.sin(y * 23)) + Math.sin(y * 27 + z * 19 + 1.5 * Math.sin(x * 17)), k = v < -.7 ? 1 : v < .25 ? 0 : v < 1 ? 3 : 2; for (let j = 0; j < 3; j++) C.setXYZ(i + j, ...K[k]); } } };
/* pads of the bench, polished where the men sit and slide off */
const rubbed = b => { const g = b.parts.get(b.cur).at(-1), P = g.attributes.position, C = g.attributes.color; for (let i = 0; i < P.count; i++) { const x = Math.abs(P.getX(i)), z = P.getZ(i), k = Math.max(...[.42, -.62].map(q => Math.exp(-(((z - q) / .2) ** 2)))) * Math.min(1, Math.max(.25, (x - .8) / .35)); C.setXYZ(i, ...[C.getX(i), C.getY(i), C.getZ(i)].map((v, j) => v + ([.19, .185, .17][j] - v) * k * .8)); } };
/* seats, panel, console, sticks and pedals between a floor and the back wall */
const cockpit = b => {
  const Q = A(0x565b5d, .02, .9), P2 = A(0x34393e, .15, .6), WEB = A(0x938a70, 0, .95), IN = A(0x5f676b, .05, .85), FLR = A(0x474d51, .1, .85), SCR = (c, e) => [c, 0, 0, 0, e, .3];
  cv(b, [[-.2, 1.56], [.2, 1.56], [-.38, 1.36], [.38, 1.36], [-.55, .95], [.55, .95], [-.56, -.69], [.56, -.69]].flatMap(([x, z]) => [[x, .86, z], [x, .895, z]]), FLR, { bv: 0 }); for (const z of [.1, -.12, -.34, -.56]) b.box(.96, .006, .1, 0, .897, z, PAD, { bevel: 0 });
  cv(b, [[-.6, .9, .3], [.6, .9, .3], [-.52, 1.62, .06], [.52, 1.62, .06], [-.6, .9, .26], [.6, .9, .26], [-.52, 1.62, .02], [.52, 1.62, .02]], IN, { bv: 0 }); b.box(.9, .9, .02, 0, 1.4, -.688, IN, { bevel: 0 }); for (const x of [-.3, 0, .3]) b.box(.025, .88, .02, x, 1.4, -.675, FRM, { bevel: 0 });
  b.cyl(.045, .26, -.5, 1.28, -.62, A(0x55231f, .1, .6), { seg: 8 }); b.cyl(.02, .06, -.5, 1.44, -.62, P2, { seg: 6 }); b.box(.02, .02, .09, -.5, 1.46, -.59, P2, { bevel: 0 });
  b.sym(s => {
    const x = s * .33; b.box(.42, .16, .5, x, .97, .6, P2, { bevel: 0 }); b.box(.42, .07, .46, x, 1.08, .6, Q, { bevel: .025, rx: -.08 }); b.box(.42, .66, .08, x, 1.42, .29, Q, { bevel: .03, rx: -.16 }); for (const k of [-.1, .1]) b.box(.045, .6, .085, x + k, 1.42, .294, WEB, { bevel: 0, rx: -.16 }); b.box(.24, .16, .07, x, 1.82, .22, P2, { bevel: .025, rx: -.16 });
    bar(b, [x, .9, 1.02], [x, 1.18, .93], .013, P2, 5); bar(b, [x, 1.18, .93], [x, 1.35, .9], .022, RUBR, 6); b.box(.05, .055, .045, x, 1.375, .895, P2, { bevel: 0, rx: .2 }); bar(b, [x + .235, 1.05, .45], [x + .235, 1.24, .8], .016, P2, 5); bar(b, [x + .235, 1.24, .8], [x + .235, 1.272, .86], .025, RUBR, 6); for (const k of [-.1, .1]) b.box(.09, .1, .02, x + k, 1.02, 1.36, CLAMP, { bevel: 0, rx: .5 });
  });
  /* panel on its column in a quilted cover, its face to the crew; console between the seats */
  cvm(b, [[.1, 1.36, 1.33], [.17, 1.36, 1.2], [.15, 1.6, 1.33], [.2, 1.6, 1.2], [.14, 1.69, 1.28], [.19, 1.7, 1.19]], A(0x3a3f44, 0, .95), { bv: .03 }); cvm(b, [[.08, .95, 1.36], [.11, .95, 1.22], [.08, 1.4, 1.31], [.11, 1.4, 1.2]], P2, { bv: .02 }); for (const x of [-.06, .06]) b.box(.008, .22, .008, x, 1.48, 1.336, P2, { bevel: 0 }); cvm(b, [[.12, .88, 1.3], [.12, 1.08, 1.24], [.12, .88, .5], [.12, 1.0, .5]], P2, { bv: .015 }); b.box(.37, .02, .11, 0, 1.705, 1.2, RUBR, { bevel: 0, rx: .12 });
  for (const [y, h, c, e] of [[1.55, .11, 0x27434c, .02], [1.41, .13, 0x264a39, .02], [1.25, .09, 0x2b3a4e, .02]]) b.box(.13, h, .012, 0, y, 1.192 + (1.6 - y) * .03, SCR(c, e), { bevel: 0 }); b.sym(s => { for (const y of [1.6, 1.5, 1.41]) b.cyl(.036, .014, s * .118, y, 1.194 + (1.6 - y) * .03, CLAMP, { rx: HP, seg: 8 }); }); for (const z of [1.1, .96, .82]) b.box(.2, .012, .1, 0, 1.085 - (1.24 - z) * .11, z, FRM, { bevel: 0, rx: -.1 });
};
/* pilot strapped in: flight suit, vest, helmet with goggles down, hands on the sticks, feet on the pedals; turn = where he looks */
const pilot = (b, x, turn, suit) => {
  const VST = A(0x262a24, 0, .95), HLM = A(0x2f352e, .1, .6), GLV = A(0x3a3c36, 0, .9), BT = A(0x3a3226, 0, .95), BLK = A(0x18191b, .1, .6);
  b.loft([[1.1, .37, .28, .52], [1.24, .36, .27, .47], [1.4, .4, .26, .43], [1.56, .46, .24, .4], [1.66, .36, .2, .39], [1.72, .15, .14, .4]].map(([y, w, d, z]) => ({ at: y, pts: S.sup(w, d, 2.6, z, x, 10) })), 0, 0, 0, suit, { axis: 'y', crease: 1.1 }); broken(b, 1);
  b.loft([[1.2, .385, .31, .49], [1.34, .42, .32, .455], [1.5, .42, .3, .42], [1.58, .34, .26, .41]].map(([y, w, d, z]) => ({ at: y, pts: S.sup(w, d, 3, z, x, 10) })), 0, 0, 0, VST, { axis: 'y', crease: .9 }); for (const k of [-.11, 0, .11]) b.box(.085, .11, .05, x + k, 1.3, .62, OLDD, { bevel: 0, rx: -.15 }); for (const k of [-1, 1]) ribbon(b, [[1.665, .435, .3], [1.61, .488, .6], [1.565, .534, .8], [1.47, .572, .95], [1.36, .605, .95]].map(([y, z, w], i) => [[x + k * (.1 - i * .01), y, z], unit([0, 1 - w, w])]), .04, .006, STRAP, { on: 1 });
  /* lap belt and buckle, board on the thigh, pistol and radio on the vest, cuffs */
  ribbon(b, [[-.2, 1.13, .5], [-.17, 1.2, .62], [-.08, 1.215, .69], [.08, 1.215, .69], [.17, 1.2, .62], [.2, 1.13, .5]].map(([u, y, z]) => [[x + u, y, z], unit([u * 2, .6, .5])]), .045, .006, STRAP, { on: 1 }); b.box(.05, .045, .02, x, 1.222, .7, CLAMP, { bevel: 0, rx: -.8 }); b.box(.1, .012, .15, x - .15, 1.345, .9, BLK, { bevel: 0, rx: .1 }); b.box(.075, .004, .11, x - .15, 1.353, .9, A(0xa8a48e, 0, .9), { bevel: 0, rx: .1 });
  b.box(.055, .15, .045, x + .12, 1.45, .585, BLK, { bevel: 0, rx: -.2, rz: .5 }); b.box(.05, .1, .04, x - .14, 1.53, .555, OLDD, { bevel: 0, rx: -.35 }); bar(b, [x - .155, 1.57, .55], [x - .17, 1.72, .5], .005, BLK, 3);
  const c = Math.cos(turn), s = Math.sin(turn), h = (u, v, w) => [x + u * c + w * s, 1.88 + v, .43 - u * s + w * c], R = { ry: turn };
  const fist = (x, y, z, s) => { cv(b, [[.026, .03, -.06], [.034, .042, -.01], [.03, .04, .024]].flatMap(([u, v, w]) => [[x - u, y - v, z + w], [x + u, y - v, z + w], [x - u, y + v, z + w], [x + u, y + v, z + w]]), GLV, { bv: 0 }); for (let i = 0; i < 4; i++) b.box(.07, .017, .034, x, y + .031 - i * .021, z + .026, GLV, { bevel: 0, ry: s * .15 }); b.box(.02, .022, .06, x + s * .036, y + .034, z + .008, GLV, { bevel: 0, ry: -s * .4 }); };
  b.cyl(.06, .12, x, 1.76, .41, A(0x9a785c, 0, .8), { seg: 6 }); b.cyl(.085, .05, x, 1.715, .405, VST, { seg: 8, rt: .8 }); b.sph(.088, ...h(0, -.035, .05), A(0xb08a6c, 0, .8), { seg: 9, sy: 1.2, ...R }); b.sph(.138, ...h(0, .03, -.01), HLM, { seg: 11, sy: .98, sz: 1.12, ...R }); for (const k of [-1, 1]) b.cyl(.058, .05, ...h(k * .118, -.015, .0), BLK, { rz: HP, ry: turn, seg: 8 }); b.box(.19, .05, .06, ...h(0, .05, .125), BLK, { bevel: 0, ...R });
  const face = A(0xa8805f, 0, .8); cv(b, [[.032, -.142, .1], [.05, -.125, .035], [.046, -.085, .128], [.075, -.06, .04]].flatMap(([u, v, w]) => [h(-u, v, w), h(u, v, w)]), face, { bv: 0 }); b.box(.044, .007, .012, ...h(0, -.098, .124), A(0x6b4034, 0, .8), { bevel: 0, ...R }); b.box(.02, .034, .02, ...h(0, -.054, .137), face, { bevel: 0, ry: turn, rx: -.25 });
  hose(b, [[-.115, -.03, .02], [-.075, -.115, .06], [0, -.15, .085], [.075, -.115, .06], [.115, -.03, .02]].map(q => h(...q)), .009, BLK, 3, { ref: [0, .3, 1] });
  for (const k of [-1, 1]) { b.cyl(.021, .1, ...h(k * .034, -.005, .185), BLK, { rx: HP, ry: turn, seg: 7 }); b.cyl(.019, .006, ...h(k * .034, -.005, .237), [0x4f8f66, 0, 0, .7, 0, .1], { rx: HP, ry: turn, seg: 7 }); } b.box(.03, .06, .03, ...h(0, .035, .155), BLK, { bevel: 0, ...R }); b.box(.02, .012, .1, ...h(.09, -.09, .08), BLK, { bevel: 0, ...R });
  hose(b, [[x - .1, 1.645, .4], [x - .2, 1.6, .4], [x - .265, 1.44, .45], [x - .25, 1.325, .57], [x - .18, 1.31, .69], [x - .05, 1.31, .85]], [.04, .078, .066, .062, .055, .038], suit, 7, { ref: [1, 0, 0] }); broken(b, 1); fist(x - .01, 1.305, .895, 1); hose(b, [[x + .1, 1.645, .4], [x + .2, 1.6, .4], [x + .275, 1.44, .44], [x + .28, 1.31, .53], [x + .265, 1.275, .65], [x + .238, 1.27, .79]], [.04, .078, .066, .062, .055, .038], suit, 7, { ref: [1, 0, 0] }); broken(b, 1); fist(x + .235, 1.268, .835, -1);
  for (const k of [-1, 1]) { hose(b, [[x + k * .09, 1.17, .5], [x + k * .13, 1.24, .76], [x + k * .15, 1.27, .97], [x + k * .14, 1.18, 1.07], [x + k * .115, 1.02, 1.2]], [.095, .085, .07, .066, .052], suit, 7, { ref: [1, 0, 0] }); broken(b, 1); b.box(.085, .11, .2, x + k * .11, .975, 1.27, BT, { bevel: .025, rx: -.35 }); }
};

Object.assign(HELI, {
  /* MH-6M / AH-6M: egg of a cabin with the whole front in glass, doors left at home, short mast fairing cut off square, thin boom,
     T-tail, six main and four tail blades. Side outline solved from a photo of the export AH-6 (same airframe, longer nose), frames,
     benches, rope arms and cockpit from photos of the Army's own. Two kits, as on the real one, never both: guns and rockets, or
     benches for four. */
  littlebird(b) {
    const fr = spl([[2.05, .12, .07, .07, 1.33, 2, 2], [2.0, .42, .23, .21, 1.33, 2, 2], [1.8, .8, .45, .42, 1.34, 2.05, 2.05], [1.5, 1.08, .67, .58, 1.35, 2.1, 2.2], [1.1, 1.27, .82, .7, 1.36, 2.2, 2.4], [.6, 1.37, .92, .79, 1.37, 2.3, 2.6], [.1, 1.38, .93, .81, 1.37, 2.35, 2.6], [-.4, 1.35, .9, .8, 1.37, 2.3, 2.5], [-.9, 1.22, .82, .74, 1.38, 2.2, 2.3], [-1.3, 1.03, .73, .77, 1.43, 2.2, 2.2], [-1.6, .86, .62, .75, 1.52, 2.1, 2.1], [-1.84, .64, .5, .6, 1.6, 2, 2], [-1.93, .52, .45, .3, 1.64, 2, 2], [-2.15, .42, .33, .25, 1.73, 2, 2], [-2.4, .33, .2, .17, 1.83, 2, 2], [-2.7, .28, .15, .135, 1.845, 2, 2], [-4.5, .18, .09, .09, 1.785, 2, 2], [-4.68, .1, .05, .05, 1.78, 2, 2]], 3);
    const K = body(fr, [0, 1.36, .55]), Y0 = .92, both = f => { f(1); f(-1); }, side = (Q, s) => (s > 0 ? Q : Q.map(([p, n]) => [[-p[0], p[1], p[2]], [-n[0], n[1], n[2]]]));
    /* edges as [z, y] or [z, angle], low to high: front of the cockpit door, back of the glass, back of the cockpit door, the cabin door */
    const E1 = path([[1.12, Y0], [1.2, 1.2], [1.18, 1.5], [1.05, 1.8], [.83, 1.97], [.64, 2.03], [.46, 2.02]]), E2 = path([[1.24, -.86], [1.32, -.35], [1.29, .12], [1.19, .55], [1.0, .9], [.74, 1.22], [.52, 1.45], [.42, HP]]);
    const zf = y => .3 + .34 * Math.max(0, (1.7 - y) / (1.7 - Y0)) + .16 * Math.max(0, (y - 1.74) / .28) ** 2.2 + .08 * Math.max(0, (1.06 - y) / .14) ** 2, zb = y => .33 - .31 * (y - Y0) / 1.1, E3 = path([[.46, 2.02], [0, 2.02], [-.35, 2.0], [-.55, 1.9], [-.66, 1.66], [-.7, 1.36]]), sy = (z, y) => K.pt(z, K.ang(z, y));

    /* shell: tail end closed, then belly, roof, front arch and door posts round the openings */
    hull(b, [at(fr, -.7), ...fr.filter((q, i) => q[0] < -.72 && (q[0] > -2.5 ? i % 3 !== 1 : i % 3 === 0 || q[0] < -4.6))], M); weather(b, 1);
    const low = path([[-.7, K.ang(-.7, Y0)], [-.2, K.ang(-.2, Y0)], [.4, K.ang(.4, Y0)], [.8, K.ang(.8, Y0)], [1.12, K.ang(1.12, Y0)], [1.24, -.86], [1.38, -1.02], [1.5, -1.18], [1.6, -1.32]], .2);
    shell(b, (s, t) => { const [z, a] = low(s); return K.pt(z, a + (-PI - 2 * a) * t); }, 12, 11, M, { one: 1 }); weather(b, 1);
    shell(b, (s, t) => { const [z, y] = E3(s), a = K.ang(z, y); return K.pt(z - .04 * (1 - Math.abs(2 * t - 1)) * (1 - s) ** 3, a + (PI - 2 * a) * t); }, 8, 11, M); weather(b, 1);
    both(s => {
      shell(b, (u, t) => { const [z, y] = E1(u), [g, a] = E2(u); return side([K.pt(z + (g - z) * t, K.ang(z, y) * (1 - t) + a * t)], s)[0]; }, 14, 2, M, { d: .004 }); weather(b, 1);
      shell(b, (u, t) => { const y = Y0 + 1.1 * u; return side([sy(zf(y) + (zb(y) - zf(y)) * t, y)], s)[0]; }, 9, 1, M, { d: .004 }); weather(b, 1);
      /* a lip round each opening, sill plate, the clear wind deflector in front of the cockpit door */
      const up = [...Array(13)].map((_, i) => E1(i / 12)), rim = [...up, ...[1.97, 1.9, 1.8, 1.68, 1.35, 1.05, .97].map(y => [zf(y), y]), [.72, Y0], [.92, Y0], [1.12, Y0]].map(([z, y]) => sy(z, y)); ribbon(b, side(rim, s), .03, .02, FRM, { loop: 1, on: 1 });
      ribbon(b, side([[.33, Y0], [.252, 1.195], [.175, 1.47], [.097, 1.745], [.02, 2.02], ...[.3, .4, .5, .6, .7, .8, .9, 1].map(E3), [-.7, 1.21], [-.7, 1.06], [-.7, Y0], [-.2, Y0], [.33, Y0]].map(([z, y]) => sy(z, y)), s), .03, .02, FRM, { loop: 1, on: 1 });
      ribbon(b, side(up.slice(0, 11).map(([z, y], i) => { const [p, n] = sy(z + .04, y); return [add(p, n, .03), n]; }), s), .042, .006, PLEX, { d0: 0 });
      for (const Z of [[.22, 0, -.22, -.44, -.62], [1.04, .9, .76]]) ribbon(b, side(Z.map(z => sy(z, Y0 - .012)), s), i => (i % 2 ? .02 : .013), .008, WORN, { on: 1 });
      /* frames of the glass */
      const pane = [...Array(8)].map((_, i) => { const k = 1 - i / 7, [y, z] = keel(k), p = K.ray([.14, y - .01, z])[0], q = K.pt(...E2(.4 * k))[0]; return [...Array(7)].map((_, j) => { const t = j / 6, m = add(p, sub(q, p), t); m[1] -= (q[1] - p[1]) * (t - t ** 1.9) * k; return K.ray(m); }); });
      ribbon(b, side(pane[0], s), .036, .016, FRM);
      ribbon(b, side([...Array(13)].map((_, i) => K.pt(...E2(i / 12))), s), .045, .02, FRM);
      ribbon(b, side([[1.24, -.86], [1.33, -.965], [1.43, -1.09], [1.53, -1.23], [1.6, -1.36]].map(q => K.pt(...q)), s), .045, .014, FRM);
      /* panes: tinted overhead and where the glass turns away along the arch, two streaks of sky down each */
      const flat = (Q, w, c) => ribbon(b, side(Q, s), w, 0, c, { flat: 1, lift: .002 }), fade = (w, n) => i => w * Math.min(1, .25 + 1.5 * Math.min(i, n - i)), at_x = (x, z) => { const q = at(fr, z); return K.pt(z, Math.acos(Math.min(1, 2 * x / q[1]) ** (q[5] / 2))); };
      shell(b, (u, t) => { const [z, a] = E2(.6 + .4 * u); return side([K.pt(z + .02 + (.06 + .45 * u * u) * t, a)], s)[0]; }, 6, 2, TINT, { t: .004, one: 1 }); flat([...Array(9)].map((_, i) => { const [z, a] = E2(.42 + i * .0255); return K.pt(z + .045, a); }), .05, TINT);
      const post = (z, w) => { const u = (1.8 - z) / 1.05; return at_x(.036 + w * u * u, z); }; shell(b, (u, t) => side([post(1.8 - 1.05 * u, .15 * t)], s)[0], 7, 1, TINT, { t: .004, one: 1 });
      flat([1.52, 1.4, 1.27, 1.14, 1.02].map(z => post(z, .185)), fade(.014, 4), GLOSS); flat([...Array(8)].map((_, i) => { const [z, a] = E2(.44 + i * .032); return K.pt(z + .11 + .02 * i / 7, a); }), fade(.03, 7), GLOSS);
      { const L = [], top = pane[0].map(([p]) => [p[0], p[1]]); for (let i = 0; i < 7; i++) for (let j = 0; j < 6; j++) L.push([...[[i, j], [i, j + 1], [i + 1, j + 1], [i + 1, j]].map(([u, v]) => side([pane[u][v]], s)[0][0]), side([pane[i][j]], s)[0][1]]); solid(b, L, TINT, 1.4);
        /* sky at the top with a soft bright streak, the men's knees faint behind it, dark towards the floor */
        const g = b.parts.get(b.cur).at(-1), P = g.attributes.position, N = g.attributes.normal; for (let i = 0; i < P.count; i++) { const x = Math.abs(P.getX(i)), y = P.getY(i), d = at(top, x)[1] - y, k = Math.min(1, Math.max(0, 1 - d / .6)) ** 2, m = .13 * Math.exp(-(((d - .1) / .055) ** 2)), l = .035 * Math.exp(-(((x - .4) / .12) ** 2) - ((y - 1.18) / .12) ** 2); N.setXYZ(i, ...unit([N.getX(i), N.getY(i) + .62 * (1 - k), N.getZ(i)])); g.attributes.color.setXYZ(i, .012 + .035 * k + m * .7 + l, .013 + .05 * k + m * .9 + l * .95, .014 + .065 * k + m + l * .6); } }
      /* seams and rivets: arch, sill, tail cone, engine doors under the exhaust */
      const row = (Q, st = .055, w = 0) => { Q = side(Q, s); if (w) ribbon(b, Q, w, 0, INK, { flat: 1, lift: .004 }); studs(b, Q, st * 1.9); }, vert = (z, y0, y1, n = 8) => [...Array(n + 1)].map((_, i) => sy(z, y0 + (y1 - y0) * i / n)), hor = (y, zs) => zs.map(z => sy(z, y));
      row([...Array(13)].map((_, i) => { const [z, a] = E2(i / 12); return K.pt(z - .045, a); })); row(hor(.86, [1.05, .6, .1, -.4, -.9]), .07); row(vert(-.79, .9, 2.1, 9), .06, .008); row(vert(-1.2, .96, 2.02), .07, .008); row(hor(1.5, [-.8, -1.0, -1.2, -1.45, -1.7, -1.9]), .07, .008); row(hor(1.0, [-.8, -1.0, -1.2, -1.4, -1.55]), .06, .009);
      row([...Array(6)].map((_, i) => sy(-1.9 - i * .15, 1.92 - i * .012)), .08); for (const z of [-2.62, -4.2]) row([...Array(7)].map((_, i) => K.pt(z, -HP + PI * i / 6)), .05, .008);
    });
    /* the sky mirrored across the panes, falling the same way on both sides */
    for (const [p, q, w] of [[[.14, 2.2, 1.02], [.45, 1.75, 1.38], .036], [[.2, 2.2, 1.02], [.48, 1.8, 1.3], .012], [[-.3, 2.17, .98], [-.09, 2.0, 1.4], .036], [[-.25, 2.18, 1.0], [-.09, 2.06, 1.3], .012], ...[-1, 1].flatMap(k => [[[k * .25, 1.56, 1.78], [k * .4, 1.24, 1.56], .034], [[k * .33, 1.56, 1.7], [k * .44, 1.32, 1.5], .011]])])
      ribbon(b, [0, .08, .3, .55, .8, .93, 1].map(t => K.ray(add(p, sub(q, p), t))), i => w * [.3, .8, 1, 1, .9, .7, .25][i], 0, GLOSS, { flat: 1, lift: .009 });
    /* nose keel with its camera window and lamp, centre post up to the mast */
    shell(b, (u, t) => { const [y, z] = keel(u); return K.ray([(t - .5) * .31, y, z]); }, 9, 4, M, { d: .012 }); weather(b, 1);
    ribbon(b, [K.ray([0, 1.58, 1.95]), ...[1.86, 1.76, 1.62, 1.45, 1.25, 1.0, .75, .55, .4].map(z => K.pt(z, HP))], .075, .016, FRM);
    both(s => { ribbon(b, [...Array(9)].map((_, i) => { const [y, z] = keel(i / 8); return K.ray([s * .15, y, z]); }), .035, .022, FRM); studs(b, [...Array(9)].map((_, i) => { const [y, z] = keel(i / 8), [p, n] = K.ray([s * .15, y, z]); return [add(p, n, .02), n]; }), .075); });
    { const [p, n] = K.ray([0, 1.5, 2.0]), q = add(p, n, .012); bar(b, p, add(p, n, .024), .062, FRM, 14); bar(b, p, add(p, n, .03), .044, SENS, 14); const [e, m] = K.ray([0, 1.16, 1.98]); bar(b, e, add(e, m, .04), .06, D, 12); bar(b, e, add(e, m, .046), .046, LENS, 12); }

    cockpit(b, HOLE);
    pilot(b, .33, -.35, A(0x465040, 0, .95)); pilot(b, -.33, .12, A(0x4b4e3e, 0, .95));

    b.sym(s => {
      /* skids: flattened legs raked out of a faired root, tubes turned up in front with clamps and worn shoes, step with a lamp on the forward leg */
      for (const [z, zk] of [[.8, .72], [-.72, -.76]]) {
        hose(b, [[.36, .8, z], [.47, .7, z], [.56, .6, z], [.62, .52, z + (zk - z) * .2], [.8, .32, z + (zk - z) * .6], [1.0, .09, zk]].map(q => [s * q[0], q[1], q[2]]), [.12, .108, .082, .066, .058, .05], M, 9, { flat: 1.55 });
        cv(b, [[.93, .15], [1.05, .13], [1.07, .03], [.96, .02]].flatMap(([x, y]) => [[s * x, y, zk - .13], [s * x, y, zk + .13]]), D, { bv: .015 });
      }
      hose(b, [[.27, 1.85], [.2, 1.74], [.125, 1.58], [.075, 1.42], [.057, 1.24], [.055, 1.05], [.055, -.9]].map(([y, z]) => [s * 1.02, y, z]), .045, D, 9, { ref: [1, 0, 0] }); weather(b, 2);
      for (const z of [1.1, .45, .1, -.25, -.55]) b.cyl(.052, .022, s * 1.02, .056, z, CLAMP, { rx: HP, seg: 9 }); b.box(.05, .016, 1.4, s * 1.02, .012, .16, WORN, { bevel: 0 });
      bar(b, [s * .8, .35, .72], [s * .8, .35, 1.0], .032, D, 8); b.sph(.031, s * .8, .35, 1.0, LENS, { seg: 7 });
      { const [p, n] = side([sy(-1.05, 1.24)], s)[0]; b.box(.03, .05, .09, ...p, D, { bevel: 0 }); b.sph(.026, ...add(p, n, .02), s > 0 ? RED : GRN, { seg: 7 }); }
      /* T-tail: tailplane with a cut-cornered plate at each end */
      const R = { x: 0, y: 2.86, z: -4.6, c: .4, t: .13 }, T = { x: s * .82, y: 2.86, z: -4.66, c: .36, t: .12 }; foil(b, [R, T], M); rib(foil, b, R, T, .3);
      cv(b, [[3.05, -4.66], [3.05, -4.82], [2.92, -5.05], [2.66, -5.03], [2.66, -4.82], [2.86, -4.63]].flatMap(([y, z]) => [[s * .82, y, z], [s * .85, y, z]]), M, { bv: .008 }); for (let i = 0; i < 3; i++) b.sph(.012, s * .852, 2.8 + i * .025, -4.85 - i * .05, CLAMP, { seg: 5 });
      /* blade aerials beside the fairing, grab bar behind them */
      for (const [z, h, c] of [[.13, .27, .15], [-.17, .33, .21]]) cv(b, [[.36, 2.16, z + c / 2], [.38, 2.16, z + c / 2], [.36, 2.16, z - c / 2], [.38, 2.16, z - c / 2], [.42, 2.16 + h, z - .02], [.43, 2.16 + h, z - .02], [.42, 2.14 + h, z - c * .62], [.43, 2.14 + h, z - c * .62]].map(q => [s * q[0], q[1], q[2]]), D, { bv: .005 }); rail(b, [[s * .425, 2.42, -.28], [s * .4, 2.3, -.72], [s * .32, 2.2, -.78]], .014, D, 5);
    });

    /* mast fairing: open in front round the controls, square sides, cut off slanting at the back */
    const dg = [[-.04, .56, .25, .3, 2.26, 4], [-.14, .58, .27, .3, 2.26, 4], [-.9, .58, .24, .3, 2.26, 4], [-1.22, .57, .2, .3, 2.25, 4], [-1.42, .53, .17, .3, 2.24, 4]], tilt = { warp: (x, y, z) => [x, y, z < -1.3 ? z - (y - 2.2) * .4 : z] }; hull(b, dg, M, tilt); weather(b, 1);
    b.sym(s => cv(b, [[.25, .3], [.4, .22], [.49, .13], [.53, .02], [.53, -.12], [0, -.12], [0, .3]].flatMap(([y, z]) => [[s * (.232 + y * .02), 2 + y, z], [s * (.29 - (y > .5 ? .012 : 0)), 2 + y, z]]), M, { bv: .012 })); b.box(.47, .34, .02, 0, 2.36, -.03, HOLE, { bevel: 0 });
    lat(b, [[.001, 0], [.18, 0], [.2, .025], [.17, .05], [.001, .06]], 0, 2.4, 0, GUNM, { axis: 'y', seg: 14 }); lat(b, [[.09, 0], [.115, .03], [.085, .055], [.115, .085], [.085, .11], [.115, .14], [.09, .18]], 0, 2.45, 0, RUBR, { axis: 'y', seg: 10, crease: .3 }); for (const [x, u] of [[-.13, -.1], [-.03, .02], [.09, .12]]) bar(b, [x, 2.16, .2], [u, 2.41, .12], .013, CLAMP, 4); bar(b, [-.2, 2.27, .1], [.2, 2.3, .13], .016, D, 5);
    b.sym(s => { b.box(.012, .22, .34, s * .291, 2.36, -.42, D, { bevel: 0 }); b.box(.014, .16, .22, s * .29, 2.35, -1.12, D, { bevel: 0 }); for (let i = 0; i < 5; i++) b.box(.016, .012, .19, s * .294, 2.29 + i * .03, -1.12, HOLE, { bevel: 0 }); b.box(.02, .03, .05, s * .297, 2.36, -.585, CLAMP, { bevel: 0 }); });
    /* formation light strips, one on each shoulder of the fairing and of the boom */
    { const F = body(dg, [0, 2.26, -.5]); both(s => { ribbon(b, side([-.4, -.58, -.76].map(z => F.pt(z, 1.07)), s), .065, .005, FORM, { on: 1 }); ribbon(b, side([-3.0, -3.16, -3.32].map(z => K.pt(z, .8)), s), .06, .005, FORM, { on: 1 }); }); }
    /* oil cooler's vent below the exhaust */
    ribbon(b, [-1.5, -1.6, -1.7].map(z => K.pt(z, -HP)), .26, 0, HOLE, { flat: 1, lift: .003 }); for (const z of [-1.54, -1.6, -1.66]) { const [p, n] = K.pt(z, -HP); b.box(.26, .008, .012, ...add(p, n, .003), D, { bevel: 0, rx: -.5 }); }
    /* engine: one short pipe under the root of the boom, blued and burnt, in a dark gap */
    lat(b, [[.001, .12], [.215, .12], [.215, -.03], [.2, -.03], [.001, .02]], 0, 1.165, -1.88, HOLE, { seg: 20, rx: .1 }); lat(b, [[.16, .15], [.178, 0], [.182, -.13], [.172, -.145], [.158, -.13], [.15, .02], [.001, .02]], 0, 1.165, -1.9, BURNT, { seg: 20, crease: .6, rx: .1 }); b.cyl(.15, .012, 0, 1.17, -1.93, HOLE, { rx: HP + .1, seg: 16 });
    b.sym(s => { for (const [z, y] of [[-1.5, 1.0], [-.95, 1.0], [-1.2, 1.38], [-.79, 1.2], [-.79, 1.75]]) { const [q, m] = side([sy(z, y)], s)[0]; b.box(.018, .036, .05, ...add(q, m, .003), LATCH, { bevel: 0, ry: s * Math.atan2(-m[2], Math.abs(m[0])) * -1 }); } const [p, n] = side([sy(-1.0, 1.64)], s)[0]; bar(b, add(p, n, -.01), add(p, n, .012), .055, D, 12); bar(b, add(p, n, -.01), add(p, n, .018), .03, CLAMP, 8); });
    /* boom: the holder's colour round it (the trace of glow keeps the game from rubbing a thin tube down to bare metal), aerial on a post, loop aerial, tail light */
    shell(b, (u, t) => { const i = Math.round(u * 16) % 16; return K.pt(-3.42 - .5 * t + (Math.sin(i * 5.1 + t * 4) + Math.sin(i * 2.3)) * .012, u * TAU); }, 16, 1, BAND, { d: .007, t: .003, one: 1 }); bar(b, [0, 1.98, -2.2], [0, 2.34, -2.2], .02, D, 6); for (const z of [-2.1, -2.3]) bar(b, [-.18, 2.35, z], [.18, 2.35, z], .014, D, 5); b.box(.05, .02, .24, 0, 2.345, -2.2, D, { bevel: 0 }); b.box(.09, .03, .24, 0, 2.045, -2.2, D, { bevel: 0, rx: .28 });
    /* swept fin above and below the boom, tail skid, gearbox out to the left */
    cvm(b, [[.02, 1.78, -4.28], [.05, 1.78, -4.42], [.008, 1.78, -4.8], [.015, 2.86, -4.74], [.035, 2.86, -4.84], [.006, 2.86, -5.06]], M, { bv: 0 }); cvm(b, [[.018, 1.8, -4.3], [.045, 1.8, -4.42], [.008, 1.8, -4.76], [.012, 1.02, -4.58], [.026, 1.02, -4.64], [.006, 1.02, -4.75]], M, { bv: 0 }); b.tube([[0, 1.06, -4.64], [0, .82, -4.72], [0, .74, -4.84], [0, .8, -4.94]], .016, D, { seg: 6, n: 10 }); b.box(.05, .03, .1, 0, 1.33, -4.76, D, { bevel: 0 }); b.cyl(.022, .05, 0, 1.37, -4.78, RED, { seg: 7 });
    const fin = (s, y, k) => { const u = (y - 1.78) / 1.08, m = -4.42 - .42 * u, e = -4.8 - .26 * u; return [[s * ((.05 - .015 * u) * (1 - k) + .008 * k), y, m + (e - m) * k], [s, 0, 0]]; };
    both(s => { studs(b, [...Array(6)].map((_, i) => fin(s, 1.95 + i * .17, .55)), .08); ribbon(b, [0, 1, 2, 3].map(i => fin(s, 1.9 + i * .3, .68)), .01, 0, INK, { flat: 1, lift: .003 }); });
    b.cyl(.08, .3, 0, 1.75, -4.82, D, { rx: HP, seg: 11 }); b.cyl(.095, .03, 0, 1.75, -4.8, FRM, { rx: HP, seg: 11 }); lat(b, [[.001, -.08], [.07, -.08], [.09, -.03], [.09, .09], [.065, .13], [.065, .17], [.075, .175], [.075, .2], [.04, .22], [.055, .24], [.036, .26], [.055, .28], [.036, .3], [.03, .42], [.001, .42]], 0, 1.72, -5.0, GUNM, { axis: 'x', seg: 10, crease: .5 }); bar(b, [.12, 1.6, -5.04], [.38, 1.66, -5.05], .011, CLAMP, 4); bar(b, [.0, 1.66, -5.0], [.13, 1.59, -5.04], .02, D, 5);
    /* sensor ball under the chin on its yoke, belly aerials and hook */
    b.box(.2, .1, .26, 0, .8, 1.42, D, { bevel: .025 }); b.sym(s => b.box(.03, .2, .11, s * .158, .7, 1.45, D, { bevel: 0 })); b.sph(.145, 0, .63, 1.46, BALL, { seg: 14 }); b.cyl(.075, .02, -.045, .62, 1.592, SENS, { rx: HP + .08, seg: 14 }); b.cyl(.032, .02, .07, .655, 1.582, OPT, { rx: HP, seg: 10 }); b.cyl(.024, .02, .065, .585, 1.58, SENS, { rx: HP + .2, seg: 8 });
    b.box(.02, .2, .13, 0, .49, .35, D, { bevel: 0 }); b.box(.07, .012, .2, 0, .39, .33, D, { bevel: 0 }); bar(b, [.18, .6, .1], [.18, .535, .1], .028, LENS, 8); b.box(.34, .06, .4, 0, .575, -.35, D, { bevel: 0 }); b.box(.1, .09, .16, 0, .52, -.75, GUNM, { bevel: 0 }); bar(b, [.3, 2.2, .52], [.34, 2.44, .42], .008, D, 4); bar(b, [-.3, 2.2, .52], [-.34, 2.44, .42], .008, D, 4);

    b.part('guns');
    /* attack kit: beam through the cabin, a six-barrelled gun inboard and a seven-tube pod outboard on each side, belts out of two
       boxes on the cabin floor */
    b.box(2.96, .07, .16, 0, 1.0, -.28, D, { bevel: 0 }); b.box(2.9, .05, .08, 0, .99, .02, D, { bevel: 0 });
    b.sym(s => {
      const X = s * .99, Y = .78, P = s * 1.42; bar(b, [s * .6, .74, -.12], [s * .98, .97, -.12], .025, D, 6); for (const x of [.78, 1.2]) b.box(.05, .075, .34, s * x, .99, -.13, FRM, { bevel: 0 });
      /* gun: cradle, housing, drive motor, feeder, barrels in their clamps */
      b.box(.05, .16, .24, X, .93, -.13, D, { bevel: 0 }); lat(b, [[.001, -.42], [.05, -.42], [.078, -.38], [.078, -.12], [.088, -.1], [.088, .1], [.07, .13], [.001, .13]], X, Y, 0, GUNM, { seg: 14, crease: .5 }); b.cyl(.042, .24, X - s * .1, Y + .05, -.2, D, { rx: HP, seg: 10 }); b.box(.12, .12, .17, X - s * .06, Y + .1, -.02, GUNM, { bevel: 0 }); b.box(.05, .05, .2, X + s * .085, Y - .03, -.16, D, { bevel: 0 });
      for (let i = 0; i < 6; i++) { const a = i / 6 * TAU + .3; b.cyl(.0135, .72, X + Math.cos(a) * .043, Y + Math.sin(a) * .043, .49, STEELD, { rx: HP, seg: 5 }); } b.cyl(.018, .6, X, Y, .4, HOLE, { rx: HP, seg: 5 }); for (const [z, r, w] of [[.19, .066, .05], [.52, .06, .022], [.75, .062, .03]]) b.cyl(r, w, X, Y, z, GUNM, { rx: HP, seg: 12 });
      belt(b, path([[X - s * .07, Y + .16, -.02], [s * .86, 1.08, -.06], [s * .74, 1.2, -.16], [s * .58, 1.24, -.3], [s * .44, 1.18, -.38]]), 12); b.box(.3, .3, .52, s * .38, 1.06, -.4, OLD, { bevel: .02 }); b.box(.31, .025, .53, s * .38, 1.2, -.4, D, { bevel: 0 }); for (const z of [-.24, -.56]) b.box(.02, .07, .04, s * .535, 1.17, z, CLAMP, { bevel: 0 });
      /* pod: shackle, bands, tubes with the rockets' heads in them */
      b.box(.06, .16, .6, P, .93, -.2, D, { bevel: 0 }); for (const z of [-.02, -.38]) b.box(.09, .05, .05, P, .885, z, GUNM, { bevel: 0 }); lat(b, [[.001, -.7], [.07, -.7], [.08, -.8], [.095, -.8], [.124, -.64], [.124, .7], [.118, .72], [.001, .715]], P, .76, -.18, OLD, { seg: 16, crease: .7 }); weather(b, 3); b.cyl(.1275, .03, P, .76, .44, OLDD, { rx: HP, seg: 16 });
      for (let i = 0; i < 7; i++) { const a = i / 6 * TAU, q = i < 6 ? .0775 : 0, x = P + Math.cos(a) * q, y = .76 + Math.sin(a) * q; b.cyl(.0315, .02, x, y, .536, HOLE, { rx: HP, seg: 8 }); b.cyl(.024, .04, x, y, .556, i % 3 ? STEELD : CLAMP, { rx: HP, rt: .3, seg: 5 }); }
    });

    b.part('bench');
    /* assault kit: long folding board with grip pads, its ribs and net underneath, straps on the outer edge, the rope arm over it */
    b.sym(s => {
      const x0 = .69, x1 = 1.32; cv(b, [[x0, .84], [x1 - .04, .84], [x1, .8], [x1, -1.06], [x1 - .04, -1.1], [x0, -1.1]].flatMap(([x, z]) => [[s * x, .965, z], [s * x, .998, z]]), D, { bv: .01 });
      for (const [z0, z1] of [[.78, .42], [.38, -.1], [-.14, -.62], [-.66, -1.04]]) { sheet(b, (u, v) => [s * (.75 + .5 * u), 1.0 + .004 * (u > 0 && u < 1 && v > 0 && v < 1 ? 1 : 0), z0 + (z1 - z0) * v], 5, 4, [0, 1, 0], PAD); rubbed(b, s); }
      b.box(.02, .045, 1.86, s * 1.325, .98, -.13, WORN, { bevel: 0 }); for (const z of [.62, .1, -.42, -.94]) { cv(b, [[.52, .7], [.6, .7], [.66, .965], [1.28, .965], [1.28, .945]].flatMap(([x, y]) => [[s * x, y, z - .012], [s * x, y, z + .012]]), D, { bv: 0 }); b.box(.03, .012, .05, s * 1.345, .972, z + .1, CLAMP, { bevel: 0 }); }
      for (let i = 0; i < 5; i++) { const z = .74 - i * .36; bar(b, [s * 1.3, .95, z], [s * .57, .7, z - .36], .005, CLAMP, 3); bar(b, [s * 1.3, .95, z - .36], [s * .57, .7, z], .005, CLAMP, 3); }
      for (const z of [.42, -.62]) { ribbon(b, [[.71, 1.012], [.82, 1.03], [1.0, 1.026], [1.2, 1.018], [1.33, 1.0], [1.36, .93], [1.352, .84]].map(([x, y], i) => [[s * x, y, z + .26 - i * .012], [i > 4 ? s : 0, i > 4 ? 0 : 1, 0]]), .035, .006, STRAP, { d0: 0 }); b.box(.02, .05, .05, s * 1.355, .83, z + .188, CLAMP, { bevel: 0 }); }
      /* rope arm: three tubes to one head, rope through it and down into the cabin */
      const H = [s * 1.38, 2.42, -.14]; rail(b, [[s * .28, 2.38, -.12], [s * .5, 2.42, -.12], H], .028, D, 8); bar(b, [s * .63, 1.78, -.72], H, .026, D, 8); bar(b, [s * .56, 2.0, .16], H, .026, D, 8); cv(b, [[1.3, 2.38], [1.3, 2.46], [1.4, 2.5], [1.46, 2.43], [1.42, 2.35]].flatMap(([x, y]) => [[s * x, y, -.2], [s * x, y, -.08]]), D, { bv: .01 }); b.cyl(.055, .03, s * 1.4, 2.31, -.14, WORN, { rx: HP, seg: 11 }); for (const z of [-.18, -.1]) b.box(.05, .16, .012, s * 1.4, 2.33, z, D, { bevel: 0 }); hose(b, [[1.36, 2.49, -.1], [1.1, 2.4, -.06], [.8, 2.41, -.07], [.5, 2.36, -.06], [.28, 2.42, -.1]].map(q => [s * q[0], q[1], q[2]]), .009, RUBR, 4, { ref: [0, 1, 0] }); b.box(.07, .06, .03, s * .64, 1.79, -.72, CLAMP, { bevel: 0 });
      const rp = path([[1.41, 2.28, -.14], [1.39, 2.05, -.13], [1.25, 1.72, -.12], [.98, 1.38, -.11], [.72, 1.16, -.13], [.55, 1.02, -.2]]); for (const k of [0, PI]) hose(b, [...Array(18)].map((_, i) => { const p = rp(i / 17), a = k + i * 1.6; return [s * p[0] + Math.cos(a) * .016, p[1], p[2] + Math.sin(a) * .016]; }), .021, ROPE, 4); lat(b, [[.08, 0], [.16, 0], [.18, .035], [.165, .07], [.175, .1], [.155, .135], [.09, .135]], s * .38, .905, -.3, ROPE, { axis: 'y', seg: 12, crease: .4 });
    });
    /* hard case behind the left-hand bench with its brass handle */
    b.box(.32, .78, .2, .42, 1.32, -.58, D, { bevel: .02 }); b.box(.012, .74, .03, .585, 1.32, -.58, FRM, { bevel: 0 }); b.tube([[.585, 1.42, -.53], [.62, 1.38, -.54], [.62, 1.38, -.62], [.585, 1.42, -.63]], .011, BRASS, { seg: 5, n: 6 });

    /* rotor: shallow cap over a flat hub, six short grips with a damper beside each, links straight down to the swashplate */
    b.part('rotor', [0, 2.7, 0], 'body'); lat(b, [[.001, .125], [.1, .118], [.19, .09], [.255, .045], [.25, .034], [.001, .05]], 0, 2.7, 0, D, { axis: 'y', seg: 20, crease: .8 }); lat(b, [[.001, -.09], [.13, -.085], [.2, -.05], [.32, -.02], [.32, .01], [.2, .035], [.001, .035]], 0, 2.7, 0, GUNM, { axis: 'y', seg: 12, crease: .5 });
    for (let i = 0; i < 6; i++) {
      const a = .3 + i * TAU / 6, C = Math.cos(a), k = Math.sin(a), q = (r, v, y) => [C * r + k * v, 2.7 + y, -k * r + C * v], P = [[-.55, .12, .3], [-.62, .19, .15], [-2.3, .19, .12], [-3.9, .19, .11], [-4.17, .125, .1]].map(([x, c, t], j) => ({ x, y: 2.695 - .0055 * x * x + (j > 3 ? .012 : 0), z: j > 3 ? -.01 : .057, c, t }));
      foil(b, P.reverse(), [0x26292d, 0, 0, .5, 0, .5], { ry: a + PI });
      cv(b, [[.24, .055, .035], [.24, .055, -.045], [.4, .07, .04], [.4, .07, -.05], [.57, .055, .028], [.57, .055, -.03]].flatMap(([r, v, y]) => [q(r, v, y), q(r, -v, y)]), GUNM, { bv: 0 }); for (const v of [-.035, .035]) bar(b, q(.52, v, -.045), q(.52, v, .055), .016, CLAMP, 4);
      bar(b, q(.3, .1, .0), q(.46, .1, .0), .034, D, 7); bar(b, q(.46, .1, 0), q(.475, .1, 0), .03, BRASS, 7); bar(b, q(.24, -.09, -.02), q(.18, -.09, -.27), .01, CLAMP, 4);
    }
    /* tail rotor: drive shaft out of the gearbox, bellows, two pairs of blades one outside the other */
    b.part('tailrotor', [.45, 1.72, -5.0]); b.cyl(.032, .2, .44, 1.72, -5.0, STEELD, { rz: HP, seg: 8 });
    for (const [a, o] of [[.3, .035], [.3 + PI, .035], [1.35, -.035], [1.35 + PI, -.035]]) {
      const c = Math.cos(a), k = Math.sin(a), at = (r, w, t) => [.45 + o + t + w * .16, 1.72 + r * c - w * k, -5.0 + r * k + w * c], sec = (r, w, t) => [at(r, -w * .5, 0), at(r, -w * .25, t), at(r, -w * .25, -t), at(r, w * .1, t * .8), at(r, w * .1, -t * .8), at(r, w * .5, 0)];
      cv(b, [at(-.03, .035, .022), at(-.03, .035, -.022), at(-.03, -.035, .022), at(-.03, -.035, -.022), at(.2, .035, .018), at(.2, .035, -.018), at(.2, -.035, .018), at(.2, -.035, -.018)], GUNM, { bv: 0 }); cv(b, [...sec(.17, .1, .011), ...sec(.25, .135, .01)], [0x26292d, 0, 0, .5, 0, .5], { bv: 0 }); cv(b, [...sec(.25, .135, .01), ...sec(.73, .135, .008)], [0x26292d, 0, 0, .5, 0, .5], { bv: 0 }); bar(b, at(.12, .055, .03), at(.12, .055, -.03), .012, CLAMP, 4);
    }
    b.bare = true;
    b.meta.muzzle = [.99, .78, .85]; b.meta.muzzle2 = [-.99, .78, .85]; b.meta.muzzleB = [1.42, .76, .56]; b.meta.mh = 3;
    b.meta.seats = [[-.93, 1.14, .42], [.93, 1.14, .42], [-.93, 1.14, -.62], [.93, 1.14, -.62]]; b.meta.doors = [[1.4, 2.34, -.14], [-1.4, 2.34, -.14]]; b.meta.man = .95; grow(b, .9);
  },
  /* MH-47G: the Chinook with tanks half as high as its body, front wheels a metre further forward, a probe reaching six metres
     past the front rotor on the right and a radar pod on the left. Lengths off a side view, widths off one from the front. */
  mh47g(b) {
    const tank = s => {
      b.loft([[4.95, .24, 1.0, 1.5, 1.5], [4.8, .62, .84, 1.72, 1.62], [4.5, .94, .7, 1.88, 1.74], [4.0, 1.12, .62, 1.94, 1.79], [-3.5, 1.12, .62, 1.94, 1.79], [-4.2, .94, .7, 1.88, 1.7], [-4.9, .56, .86, 1.72, 1.5], [-5.3, .24, 1.0, 1.55, 1.34]].map(([z, w, y0, y1, x]) => ({ at: z, pts: S.rr(w, y1 - y0, Math.min(.42, w * .46), (y0 + y1) / 2, s * x) })), 0, 0, 0, M, { crease: 1 });
      for (const z of [3.7, 1.3, -1.1, -3.3]) b.box(.02, .8, .025, s * 2.352, 1.28, z, D, { bevel: 0 }); b.cyl(.09, .02, s * 2.35, 1.5, 2.6, D, { rz: HP, seg: 10 });
    };
    chinook(b, { col: M, col2: D, tip: L, long: 1, fat: tank });
    lat(b, [[.001, 0], [.15, 0], [.16, .12], [.16, 3.3], [.12, 3.4], [.09, 3.44], [.09, 6.5], [.125, 6.54], [.125, 6.78], [.07, 6.88], [.05, 7.06], [.001, 7.08]], -1.7, 1.2, 5.0, M, { seg: 16, crease: .6 }); for (const z of [5.3, 6.3]) bar(b, [-1.1, 1.3, z], [-1.62, 1.22, z], .06, D, 7);
    lat(b, [[.001, 1.95], [.16, 1.9], [.27, 1.72], [.31, 1.45], [.31, .2], [.24, 0], [.001, 0]], 1.52, 1.22, 5.0, M, { seg: 18, crease: .7 }); bar(b, [1.1, 1.34, 5.9], [1.4, 1.26, 5.9], .09, D, 7);
    b.box(.3, .16, .3, 0, 1.0, 7.0, D, { bevel: .03 }); b.sph(.21, 0, .8, 7.02, [0x151718, 0, 0, .4, 0, .25], { seg: 18 }); b.box(.16, .15, .02, 0, .8, 7.225, SENS, { bevel: .01 });
    /* hoist over the right-hand door, warning sensors on the front mast */
    for (const y of [2.5, 2.95]) bar(b, [-1.05, y, 5.3], [-1.9, 2.98, 5.3], .035, D, 5); lat(b, [[.001, -.2], [.15, -.18], [.15, .18], [.001, .2]], -1.92, 2.92, 5.3, D, { seg: 12 }); b.sym(s => { b.sph(.1, s * .3, 3.02, 6.62, SENS, { seg: 9 }); b.sph(.08, s * .42, 3.36, 6.45, SENS, { seg: 9 }); });
    b.meta.exhaust = [[1.28, 3.47, -6.2], [-1.28, 3.47, -6.2]]; b.meta.doors = [[.45, 1.1, -7.0], [-.45, 1.1, -7.0]]; grow(b, .55, -.65);
  },
});
