import * as THREE from 'three';
import { MB, surf } from './kit.js';
import { HP, TAU, mkRng } from './util.js';
import { crew, held, mast as flagmast } from './units/flags.js';
import { battery } from './buildings/battery.js';
import { landpad } from './buildings/landpad.js';
import { ALPINE, alpineFoot, STRONGHOLDS } from './models_alpine.js';
import { MATERIALS } from './models_materials.js';
import { lockhouse } from './models_canal.js';
import { PANAMA, panamaFoot } from './models_panama.js';

/* ---------- San Francisco ----------
   Front on +z, y up. Windows are single panes, a third of them lit: at night they are the light. The desktop draws a room
   behind each pane on a grid of 1.55 x 2.65 m starting at y = .35, so floors and windows follow that grid. */
const FH = 2.65, F0 = .35, PW = 1.55;
const GL = 'g', LIT = [0xffdc98, 0, 0, 0, .42, .4], LAMP = [0xffd49a, 0, 0, 0, .8, .4], RED = [0xff3a20, 0, 0, 0, .9, .4], SKY = [0x7a6242, 0, 0, 0, .07, .35], DIM = [0x3c4850, 0, 0, .1, 0, .3], IRON = 0x3a3d40, STEEL = 0x7c8388;
/* letters as strokes: [x, y, x, y] in a unit box */
const GLYPH = { H: [[0, 0, 0, 1], [1, 0, 1, 1], [0, .5, 1, .5]], O: [[0, 0, 0, 1], [1, 0, 1, 1], [0, 0, 1, 0], [0, 1, 1, 1]], T: [[.5, 0, .5, 1], [0, 1, 1, 1]], E: [[0, 0, 0, 1], [0, 0, 1, 0], [0, .5, .8, .5], [0, 1, 1, 1]], L: [[0, 0, 0, 1], [0, 0, 1, 0]], C: [[0, 0, 0, 1], [0, 0, 1, 0], [0, 1, 1, 1]], A: [[0, 0, 0, 1], [1, 0, 1, 1], [0, 1, 1, 1], [0, .5, 1, .5]], F: [[0, 0, 0, 1], [0, .5, .8, .5], [0, 1, 1, 1]], R: [[0, 0, 0, 1], [0, 1, 1, 1], [1, .5, 1, 1], [0, .5, 1, .5], [.4, .5, 1, 0]], B: [[0, 0, 0, 1], [0, 0, 1, 0], [0, .5, 1, .5], [0, 1, .9, 1], [1, 0, 1, .5], [.9, .5, .9, 1]] };
const TAR = 0x5d5e60, GRAVEL = 0x77746c, STONE = 0x8a867c;
surf([TAR], 'tarmac'); surf([GRAVEL, STONE], 'concrete');

/* flat faces with corners in counter-clockwise order seen from outside */
function solid(b, polys, col, o) {
  const pos = [];
  for (const p of polys) for (let i = 2; i < p.length; i++) pos.push(...p[0], ...p[i - 1], ...p[i]);
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.computeVertexNormals();
  b._add(g, col, 0, 0, 0, 1, 1, 1, o);
}
/* a wall frame: u along it, y up, n out of it */
function at(b, ox, oy, oz, th = 0) {
  const c = Math.cos(th), s = Math.sin(th), P = (u, y, n) => [ox + u * c + n * s, oy + y, oz - u * s + n * c];
  const f = { b, P, sub: (u, y, n, a = 0) => at(b, ...P(u, y, n), th + a) };
  f.poly = (pts, col, o) => (solid(b, [pts.map(q => P(...q))], col, o), f);
  f.polys = (list, col, o) => (solid(b, list.map(p => p.map(q => P(...q))), col, o), f);
  /* upright pane, u its middle and y its foot */
  f.pane = (u, y, w, h, n, col, o) => f.poly([[u - w / 2, y, n], [u + w / 2, y, n], [u + w / 2, y + h, n], [u - w / 2, y + h, n]], col, o);
  /* plan outline from front left to front right and round the back, walls from y0 to y1; o.to is the outline at the top */
  f.prism = (pts, y0, y1, col, o = {}) => {
    const q = o.to || pts, n = pts.length, L = [], m = o.open ? n - 1 : n;
    for (let i = 0; i < m; i++) { const j = (i + 1) % n; L.push([[pts[i][0], y0, pts[i][1]], [pts[j][0], y0, pts[j][1]], [q[j][0], y1, q[j][1]], [q[i][0], y1, q[i][1]]]); }
    f.polys(L, col, o); if (o.top !== null) f.lid(q, y1, o.top ?? col, o); return f;
  };
  f.lid = (q, y, col, o) => { const c = mid(q); return q.length < 9 ? f.poly(q.map(k => [k[0], y, k[1]]), col, o) : f.polys(q.map((k, i) => { const j = q[(i + 1) % q.length]; return [[k[0], y, k[1]], [j[0], y, j[1]], [c[0], y, c[1]]]; }), col, o); };
  /* block standing on y, without a floor */
  f.block = (w, h, d, u, y, n, col, o) => f.prism(ring(w, d, u, n), y, y + h, col, o);
  /* the same against a wall at n = 0: no back either */
  f.trim = (w, h, d, u, y, col, o = {}) => { const n = o.n ?? 0, a = u - w / 2, c = u + w / 2, t = y + h, e = n + d; return f.polys([[[a, y, e], [c, y, e], [c, t, e], [a, t, e]], [[a, t, e], [c, t, e], [c, t, n], [a, t, n]], [[a, y, n], [a, y, e], [a, t, e], [a, t, n]], [[c, y, e], [c, y, n], [c, t, n], [c, t, e]]], col, o); };
  f.cyl = (r, h, u, y, n, col, o = {}) => { const p = P(u, y + h / 2, n); b.cyl(r, h, p[0], p[1], p[2], col, { seg: 8, ...o, ry: th + (o.ry || 0) }); return f; };
  f.rod = (p, q, r, col, o) => { b.tube([P(...p), P(...q)], r, col, { n: 1, seg: 4, ...o }); return f; };
  return f;
}
const mid = pts => pts.reduce((a, q) => [a[0] + q[0] / pts.length, a[1] + q[1] / pts.length], [0, 0]);
/* a convex outline moved out by e */
const grow = (pts, e) => { const c = mid(pts); return pts.map(q => { const l = Math.hypot(q[0] - c[0], q[1] - c[1]), k = 1 + e * 1.3 / l; return [c[0] + (q[0] - c[0]) * k, c[1] + (q[1] - c[1]) * k]; }); };
const ring = (w, d, u = 0, n = 0) => [[u - w / 2, n + d / 2], [u + w / 2, n + d / 2], [u + w / 2, n - d / 2], [u - w / 2, n - d / 2]];
/* square with its corners cut by c */
const cut = (w, d, c) => [[-w / 2 + c, d / 2], [w / 2 - c, d / 2], [w / 2, d / 2 - c], [w / 2, -d / 2 + c], [w / 2 - c, -d / 2], [-w / 2 + c, -d / 2], [-w / 2, -d / 2 + c], [-w / 2, d / 2 - c]];
const shade = (c, f) => { const k = s => Math.min(255, (c >> s & 255) * f) | 0; return k(16) << 16 | k(8) << 8 | k(0); };
/* one frame per side of an outline: { F, L } with F in the middle of the side */
const sides = (G, pts, y = 0) => pts.map((p, i) => { const q = pts[(i + 1) % pts.length], du = q[0] - p[0], dn = q[1] - p[1]; return { F: G.sub((p[0] + q[0]) / 2, y, (p[1] + q[1]) / 2, Math.atan2(-dn, du)), L: Math.hypot(du, dn) }; });
/* n places over a length, pitch apart */
const row = (n, p) => Array.from({ length: n }, (_, i) => (i - (n - 1) / 2) * p);

function kit(b, v, salt) {
  const R = mkRng(v * 977 + salt), K = { b, R, G: at(b, 0, 0, 0) };
  const pick = K.pick = (k = .34) => (R() < k ? LIT : GL);
  /* sash window: frame, glass, meeting rail, sill */
  K.win = (F, u, y, w, h, tr, o = {}) => {
    const n = o.n ?? 0; F.pane(u, y - .09, w + .24, h + .22, n + .03, tr); F.pane(u, y, w, h, n + .07, o.g ?? pick(o.lit));
    if (o.rail !== 0) F.pane(u, y + h * .5 - .03, w, .06, n + .09, tr); if (o.mid) F.pane(u, y, .06, h, n + .09, tr);
    if (o.sill) F.trim(w + .4, .1, .16, u, y - .18, tr, { n });
  };
  /* flat roof behind a parapet: coping, the inner faces and the deck */
  K.roof = (F, pts, y, h, col, cope, deck = GRAVEL, t = .22) => {
    const i = grow(pts, -t), n = pts.length, A = [], B = [];
    for (let j = 0; j < n; j++) { const m = (j + 1) % n; A.push([[pts[j][0], y + h, pts[j][1]], [pts[m][0], y + h, pts[m][1]], [i[m][0], y + h, i[m][1]], [i[j][0], y + h, i[j][1]]]); B.push([[i[m][0], y, i[m][1]], [i[j][0], y, i[j][1]], [i[j][0], y + h, i[j][1]], [i[m][0], y + h, i[m][1]]]); }
    F.polys(A, cope); F.polys(B, shade(col, .8)); F.lid(i, y, deck);
  };
  /* ---- things on roofs ---- */
  K.vent = (F, u, y, n, h = .5) => F.cyl(.1, h, u, y, n, STEEL, { seg: 5, metal: .4 });
  K.chimney = (F, u, y, n, h, col = 0x7d5244) => { F.block(.6, h, .5, u, y, n, col); F.block(.76, .12, .66, u, y + h, n, shade(col, .8)); };
  K.skylight = (F, u, y, n, w = 1.1, d = 1.5, lit) => { F.block(w + .16, .3, d + .16, u, y, n, 0x6d6f70); F.poly([[u - w / 2, y + .32, n + d / 2], [u + w / 2, y + .32, n + d / 2], [u + w / 2, y + .32, n - d / 2], [u - w / 2, y + .32, n - d / 2]], lit ? SKY : DIM); const m = Math.round(d / .9); if (w > 1.3) { for (const q of row(m - 1, d / m)) F.poly([[u - w / 2, y + .35, n + q + .04], [u + w / 2, y + .35, n + q + .04], [u + w / 2, y + .35, n + q - .04], [u - w / 2, y + .35, n + q - .04]], 0x55595b); F.poly([[u - .04, y + .35, n + d / 2], [u + .04, y + .35, n + d / 2], [u + .04, y + .35, n - d / 2], [u - .04, y + .35, n - d / 2]], 0x55595b); } };
  K.hvac = (F, u, y, n, s = 1) => { F.block(1.5 * s, 1.0 * s, 1.1 * s, u, y + .12, n, 0x93989a, { metal: .3 }); F.cyl(.4 * s, .1, u - .3 * s, y + .12 + s, n, IRON, { seg: 8 }); };
  /* stair head with a door and a lamp over it */
  K.hut = (F, u, y, n, w, d, h, col) => { F.block(w, h, d, u, y, n, col, { top: TAR }); F.pane(u, y, .9, 1.9, n + d / 2 + .03, 0x55595c); F.pane(u, y + 2.0, .3, .16, n + d / 2 + .04, LAMP); };
  K.beacon = (F, u, y, n, h = 1.6) => { F.rod([u, y, n], [u, y + h, n], .04, IRON); F.block(.22, .26, .22, u, y + h, n, RED); };
  /* a line of light under the coping, on the wall and along the top */
  K.crown = (F, pts, y, col = [0xffc98a, 0, 0, 0, .8, .4], h = .16) => { const o = grow(pts, .06); F.prism(o, y - h, y, col, { top: null }); const i = grow(pts, -.1), n = o.length; F.polys(o.map((p, j) => { const m = (j + 1) % n; return [[p[0], y + .02, p[1]], [o[m][0], y + .02, o[m][1]], [i[m][0], y + .02, i[m][1]], [i[j][0], y + .02, i[j][1]]]; }), col); };
  /* standing letters on a frame, read from the front */
  K.sign = (F, text, u, y, h, n, col) => {
    const w = h * .62, g = h * .3, t = h * .15, q = [], W = text.length * (w + g) - g; let x = u - W / 2;
    for (const c of text) { for (const [a, b0, c0, d] of GLYPH[c]) { const p = [x + a * w, y + b0 * h], e = [x + c0 * w, y + d * h], L = Math.hypot(e[0] - p[0], e[1] - p[1]), dx = (e[0] - p[0]) / L * t / 2, dy = (e[1] - p[1]) / L * t / 2, k = [[p[0] - dx + dy, p[1] - dy - dx, n], [e[0] + dx + dy, e[1] + dy - dx, n], [e[0] + dx - dy, e[1] + dy + dx, n], [p[0] - dx - dy, p[1] - dy + dx, n]]; q.push(k, [...k].reverse().map(([a1, b1]) => [a1, b1, n - .05])); } x += w + g; }
    F.polys(q, [col, 0, 0, 0, .85, .4]); F.block(W + .2, .07, .07, u, y - t, n - .03, IRON); for (const e of row(3, W / 2)) F.block(.07, .5, .07, u + e, y - t - .5, n - .03, IRON);
  };
  /* steps up to y at the wall n = 0, running out to the front */
  K.stoop = (F, u, y, w, run, col, m = 7, n0 = 0) => {
    const T = [], q = run / m, h = y / m, a = u - w / 2, c = u + w / 2;
    for (let i = 0; i < m; i++) { const t = y - h * i, z = n0 + q * i; T.push([[a, t, z + q], [c, t, z + q], [c, t, z], [a, t, z]], [[a, t - h, z + q], [c, t - h, z + q], [c, t, z + q], [a, t, z + q]]); }
    F.polys(T, col); for (const s of [-1, 1]) { const x = u + s * (w / 2 + .09), L = .09; F.polys([[[x - L, 0, n0 + run], [x + L, 0, n0 + run], [x + L, .5, n0 + run], [x - L, .5, n0 + run]], [[x - L, .5, n0 + run], [x + L, .5, n0 + run], [x + L, y + .5, n0], [x - L, y + .5, n0]], s > 0 ? [[x + L, 0, n0 + run], [x + L, 0, n0], [x + L, y + .5, n0], [x + L, .5, n0 + run]] : [[x - L, 0, n0], [x - L, 0, n0 + run], [x - L, .5, n0 + run], [x - L, y + .5, n0]]], shade(col, 1.06)); }
  };
  /* bay window over floors [y of the glass, its height], dep deep, cut back by k at the sides (0 = square) */
  K.bay = (F, u, w, y0, y1, dep, k, wall, tr, floors, o = {}) => {
    const out = (e = 0) => [[u - w / 2 - e, 0], [u - w / 2 + k - e * .5, dep + e], [u + w / 2 - k + e * .5, dep + e], [u + w / 2 + e, 0]], p = out();
    F.prism(p, y0, y1, wall, { open: 1, top: o.top ?? tr });
    const S = [0, 1, 2].map(i => { const a = p[i], c = p[i + 1], du = c[0] - a[0], dn = c[1] - a[1]; return [F.sub((a[0] + c[0]) / 2, 0, (a[1] + c[1]) / 2, Math.atan2(-dn, du)), Math.hypot(du, dn)]; });
    for (const [y, h] of floors) {
      S.forEach(([Q, L], i) => { if (i === 1 && L > 1.7) for (const g of [-1, 1]) K.win(Q, g * L / 4, y, L / 2 - .34, h, tr, { lit: o.lit }); else K.win(Q, 0, y, L - .36, h, tr, { lit: o.lit }); });
      F.prism(out(.1), y + h + .2, y + h + .36, o.belt ?? tr, { open: 1 });
      if (o.panel != null) { const [Q, L] = S[1]; Q.pane(0, y - .68, L - .3, .42, .03, o.panel); }
    }
  };
  return K;
}

/* one house of a row, W wide, front wall at n = 0 and dp deep: garage, stoop, porch on one side and a bay on the other.
   kind: gable (Queen Anne), flat (Italianate with a bracketed false front), tower (gable with a round corner turret) */
function lady(K, F, W, dp, m, kind, wall, tr, acc, roof) {
  const { R } = K, H1 = 1.95, w1 = [3.12, 1.5], w2 = [5.86, 1.42], E = 7.5, hw = W / 2, bw = W * .5, bu = -m * (hw - bw / 2 - .16), pu = m * (hw - W * .19 - .16), pw = W * .34, body = ring(W, dp, 0, -dp / 2);
  F.prism(body, 0, kind === 'flat' ? E + 1.05 : E, wall, { top: null });
  for (const e of [-1, 1]) F.trim(.16, E - .3, .07, e * (hw - .08), .3, tr);
  /* bay, garage below it */
  const turret = kind === 'tower';
  if (turret) { const T = F.sub(bu, 0, .05), o8 = r => Array.from({ length: 8 }, (_, i) => { const a = (i + .5) * TAU / 8 + HP; return [Math.cos(a) * r, -Math.sin(a) * r]; }), r = bw / 2; T.prism(o8(r), .2, E + 1.5, wall, { top: null }); T.prism(o8(r + .22), E + 1.4, E + 1.62, tr); T.prism(o8(r + .2), E + 1.62, E + 4.1, roof, { to: o8(.03), top: null }); T.rod([0, E + 4, 0], [0, E + 4.9, 0], .05, IRON);
    for (const y of [2.75, 5.5]) T.prism(o8(r + .1), y - .1, y + .08, tr); for (const { F: S, L } of sides(T, o8(r))) if (S.P(0, 0, 1)[2] - S.P(0, 0, 0)[2] > -.2) { for (const [y, h] of [w1, w2]) K.win(S, 0, y, L - .34, h, tr); S.pane(0, E + .35, L - .4, .7, .05, K.pick(.2)); } }
  else K.bay(F, bu, bw, .25, E - .12, .78, .46, wall, tr, [w1, w2], { panel: acc });
  F.pane(bu, .1, bw - .5, 1.62, turret ? bw / 2 + .1 : .82, tr); F.pane(bu, .1, bw - .74, 1.5, turret ? bw / 2 + .14 : .86, shade(tr, .74)); for (const y of [.5, .9, 1.3]) F.pane(bu, y, bw - .74, .04, turret ? bw / 2 + .16 : .88, shade(tr, .5));
  /* porch */
  K.stoop(F, pu, H1, pw, 1.75, 0x8d877c, 6, .62); F.block(pw + .18, H1, .64, pu, 0, .31, wall, { top: 0x8d877c });
  F.pane(pu, H1, pw - .3, 2.5, .03, shade(wall, .5)); F.pane(pu - .02, H1 + .03, .86, 1.95, .06, acc); F.pane(pu - .02, H1 + 2.06, .86, .34, .06, LIT);
  for (const e of [-1, 1]) F.block(.15, 2.4, .15, pu + e * (pw / 2 - .05), H1, .55, tr); F.trim(pw + .34, .3, .82, pu, H1 + 2.4, tr); F.pane(pu, H1 + 2.05, pw - .24, .36, .64, tr);
  F.polys([[[pu - pw / 2 - .1, H1 + 2.7, .8], [pu + pw / 2 + .1, H1 + 2.7, .8], [pu, H1 + 3.2, .8]], [[pu + pw / 2 + .1, H1 + 2.7, .8], [pu + pw / 2 + .1, H1 + 2.7, 0], [pu, H1 + 3.2, 0], [pu, H1 + 3.2, .8]], [[pu - pw / 2 - .1, H1 + 2.7, 0], [pu - pw / 2 - .1, H1 + 2.7, .8], [pu, H1 + 3.2, .8], [pu, H1 + 3.2, 0]]], acc);
  F.pane(pu + pw * .3, H1 + 1.75, .16, .24, .1, LAMP);
  K.win(F, pu, w2[0], W * .19, w2[1], tr, { sill: 1 });
  /* top */
  if (kind === 'flat') {
    F.prism([[-hw, 0], [-hw + .02, .95], [hw - .02, .95], [hw, 0]], E, E + .42, tr, { open: 1 }); F.prism([[-hw, 0], [-hw + .02, .62], [hw - .02, .62], [hw, 0]], E - .42, E, acc, { open: 1 });
    for (const u of row(6, (W - .5) / 5)) F.trim(.13, .5, .84, u, E - .5, tr);
    F.prism([[-hw, .55], [hw, .55], [hw, 0], [-hw, 0]], E + .42, E + 1.35, roof, { to: [[-hw + .12, .2], [hw - .12, .2], [hw - .12, 0], [-hw + .12, 0]], top: tr });
    K.roof(F, body, E + .3, .75, wall, tr, TAR, .16); K.skylight(F, m * .7, E + .3, -dp * .42, .9, 1.3, R() < .5); K.vent(F, -m * 1.1, E + .3, -dp * .7, .7); K.chimney(F, -m * (hw - .5), E + .3, -dp * .3, 1.2); F.block(.9, .5, .7, m * 1.0, E + .3, -dp * .78, 0x8f9496);
  } else {
    const A = E + W * (turret ? .36 : .5), oh = .92, bk = -dp - .15, gw = hw + .06, lift = .06;
    F.trim(W + .04, .3, .95, 0, E - .15, tr); for (const u of row(5, (W - .6) / 4)) F.trim(.12, .34, .8, u, E - .48, tr);
    F.poly([[-hw, E + .15, .84], [hw, E + .15, .84], [0, A - .04, .84]], shade(wall, .93)); F.poly([[-W * .13, A - W * .16, .86], [W * .13, A - W * .16, .86], [0, A - .14, .86]], acc);
    for (const u of [-.42, .42]) K.win(F, u, E + .55, .56, Math.min(1.0, A - E - 1.35), tr, { n: .84, rail: 0 });
    F.polys([[[gw, E + .02, oh], [gw, E + .02, bk], [0, A + lift, bk], [0, A + lift, oh]], [[-gw, E + .02, bk], [-gw, E + .02, oh], [0, A + lift, oh], [0, A + lift, bk]]], roof);
    for (const e of [-1, 1]) { const q = [[e * gw, E - .02, oh + .02], [e * gw, E + .3, oh + .02], [0, A + .14, oh + .02], [0, A - .28, oh + .02]]; F.poly(e < 0 ? q.reverse() : q, tr); }
    F.poly([[hw, E, -dp], [-hw, E, -dp], [0, A - .04, -dp]], wall); F.rod([0, A, oh - .1], [0, A + .75, oh - .1], .045, tr);
    K.chimney(F, m * W * .3, E + .4, -dp * .34, 1.9); K.vent(F, -m * W * .18, A - .9, -dp * .62, .8);
    const z = -dp * .6, s = m, t = f => E + (A - E) * (1 - f / hw) + .1; F.poly(s > 0 ? [[.5, t(.5), z + .6], [1.4, t(1.4), z + .6], [1.4, t(1.4), z - .6], [.5, t(.5), z - .6]] : [[-1.4, t(1.4), z + .6], [-.5, t(.5), z + .6], [-.5, t(.5), z - .6], [-1.4, t(1.4), z - .6]], DIM);
  }
  /* back: a lower wing with a deck, plain windows */
  const B = F.sub(0, 0, -dp, Math.PI), X = m * W * .2;
  B.block(W * .56, 4.3, 1.0, X, 0, .5, shade(wall, .92), { top: TAR }); K.win(B, X, w1[0], 1.1, 1.0, tr, { n: 1.0, rail: 0 }); B.block(W * .4, 1.9, .95, X - m * W * .47, 0, .48, 0x6f5f4c); B.pane(X - m * W * .47, H1, .85, 1.95, .04, acc);
  for (const u of [-W * .24, W * .24]) K.win(B, u, w2[0], .95, 1.25, tr, { rail: 0 });
}
const CREAM = 0xd6cfbd, DARKTILE = 0x4f5154, BROWNTILE = 0x5e4c44, SLATE = 0x596069;
/* [kind, wall, trim, accent, roof] from the houses round Alamo Square */
const LADIES = [
  [['gable', 0xc5b49a, CREAM, 0x7c4a3e, DARKTILE], ['gable', 0x8fa088, 0xd2ccb6, 0x5d6b52, DARKTILE], ['gable', 0xd3c188, CREAM, 0x9a5440, 0x6c655a], ['gable', 0x8fa9bd, 0xd6d6cc, 0x4d6780, BROWNTILE]],
  [['flat', 0x7e939c, 0xc3cbc8, 0x3f525c, SLATE], ['flat', 0x9b8375, 0xd0bfa6, 0x6a4438, DARKTILE], ['flat', 0xc79f94, 0xddd2c2, 0x7d4a48, SLATE], ['flat', 0x7fa39a, 0xd5d4c4, 0x35605a, DARKTILE]],
  [['tower', 0xa9b8c4, 0xd6d6cc, 0x4a5a70, SLATE], ['gable', 0xcabfa0, CREAM, 0x5f7a5a, BROWNTILE], ['flat', 0xb48a96, 0xdccfc6, 0x6b3f50, DARKTILE]],
  [['gable', 0xa7a0bd, 0xd8d4d0, 0x5e5480, DARKTILE], ['flat', 0xcdb48c, 0xdcd2ba, 0x8a5a34, SLATE], ['gable', 0x9fb39a, 0xd8d5c2, 0x7c4640, 0x5b5a56], ['flat', 0xc08a6c, 0xdacdb8, 0x5a3a34, DARKTILE]],
];
for (const r of LADIES) for (const [, w, , a, t] of r) { surf([w, shade(w, .92), shade(w, .93), a], 'wood'); surf(t, 'tile'); }

function terrace(K, v) {
  const L = LADIES[v], W = 17.7 / L.length, F = K.G.sub(0, 0, 2.55); L.forEach((q, i) => lady(K, F.sub((i - (L.length - 1) / 2) * W, (v * 3 + i * 5) % 4 * .07, 0), W, 6.45, (i + v) & 1 ? -1 : 1, ...q));
  for (const g of [-1, 1]) { const S = F.sub(g * 8.85, 0, -3.2, g * HP), t = L[g < 0 ? 0 : L.length - 1][2]; for (const [u, y] of [[-1.5, 3.3], [1.1, 5.95], [-1.5, 5.95]]) K.win(S, u, y, .8, 1.15, t, { rail: 0 }); }
}

/* ---- flats: garages at street level, bays over them ---- */
const TILE = 0x8d4a38;
/* wall colours of the four, trim, accent */
const FLAT = [[0xd0b49a, 0xa9bfae, 0xdcd3bf, 0x6b4a3c], [0xb9ad98, 0xb9ad98, 0xd9d0bc, 0x51606a], [0xa8705a, 0xa8705a, 0xd2c4aa, 0x2f5a55], [0xc9c6bb, 0xc7a79a, 0xdfdacd, 0x456a72]];
for (const [a, c, t] of FLAT) surf([a, c, t], 'plaster'); surf(TILE, 'tile'); surf(FLAT[2][0], 'brick');

/* storefront: lit glass, a sign band and a striped awning */
function shop(K, F, u, w, y, h, col, aw) {
  F.pane(u, y, w, h, .05, LIT); for (const q of row(Math.max(3, Math.round(w / 1.3) + 1), w / Math.round(w / 1.3))) F.pane(u + q, y, .07, h, .08, col); F.trim(w + .3, .45, .14, u, y + h, col);
  if (aw != null) { const m = Math.max(2, Math.round(w / .8)), q = w / m, e = .75, A = [[], []]; for (let i = 0; i < m; i++) { const a = u - w / 2 + q * i, c = a + q; A[i & 1].push([[a, y + h - .45, e], [c, y + h - .45, e], [c, y + h + .05, .12], [a, y + h + .05, .12]], [[a, y + h - .65, e], [c, y + h - .65, e], [c, y + h - .45, e], [a, y + h - .45, e]]); } F.polys(A[0], aw); F.polys(A[1], 0xcfc8b6); }
}
/* wooden back stairs, the way every San Francisco block has them */
function backstairs(K, B, u, w, nf, y0) {
  const W = 0x7b6a55; for (let j = 0; j < nf; j++) { const y = y0 + j * FH; B.trim(w, .14, 1.0, u, y - .14, W); B.pane(u, y + .85, w, .08, 1.0, W); B.pane(u, y + .42, w, .06, 1.0, W); if (j) { const e = j & 1 ? 1 : -1, x = w / 2 - .3; const q = [[u - e * x, y - FH, .98], [u - e * x, y - FH + .3, .98], [u + e * x, y + .1, .98], [u + e * x, y - .2, .98]]; B.poly(e < 0 ? q : q.reverse(), shade(W, .85)); } }
  for (const e of [-1, 0, 1]) B.pane(u + e * (w / 2 - .06), 0, .12, y0 + (nf - 1) * FH + .9, 1.02, W);
}
function flats(K, v) {
  const { R } = K, [c0, c1, tr, acc] = FLAT[v], pair = v === 0 || v === 3, z1 = 3.98, dp = 8.35, F = K.G.sub(0, 0, z1), nF = [3, 4, 3, 4][v], wn = y => [y + .62, 1.5];
  const body = (W, u, n, col, ph) => { const o = ring(W, dp, u, -dp / 2), H = F0 + n * FH; F.prism(o, 0, H + ph, col, { top: null }); K.roof(F, o, H, ph, col, tr); return H; };
  const garage = (u, w) => { F.pane(u, .1, w + .28, 2.3, .03, tr); F.pane(u, .1, w, 2.14, .06, shade(tr, .7)); for (let i = 1; i < 4; i++) F.pane(u, .1 + i * .54, w, .05, .08, shade(tr, .48)); F.pane(u, 2.42, .34, .16, .1, LAMP); };
  const back = (n, col, W, u) => { const B = F.sub(u, 0, -dp, Math.PI); for (let j = 1; j < n; j++) for (const x of [-W * .32, W * .32]) K.win(B, x, F0 + j * FH + .75, 1.1, 1.3, tr, { rail: 0 }); };
  const flank = (n, g, x) => { const S = F.sub(x, 0, -dp / 2, g * HP); for (let j = 1; j < n; j++) for (const u of [-3.1, -.775, 2.325]) K.win(S, u, F0 + j * FH + .75, .85, 1.25, tr, { rail: 0 }); };
  if (pair) {
    const W = 5.85, ns = v ? [4, 3] : [3, 3];
    ns.forEach((n, i) => { const u = (i - .5) * W, col = i ? c1 : c0, m = i ? 1 : -1, H = body(W - .02, u, n, col, v ? 1.0 : .5), fl = Array.from({ length: n - 1 }, (_, j) => wn(F0 + (j + 1) * FH));
      garage(u - m * .95, 2.5); const e = u + m * 1.75; F.pane(e, .1, 1.5, 2.45, .03, shade(tr, .95)); F.pane(e, .25, 1.1, 2.15, .06, 0x4c443c); F.pane(e, .25, .8, 1.95, .08, acc); F.pane(e, 2.1, 1.1, .3, .09, LIT); F.trim(1.7, .2, .5, e, .05, STONE); F.pane(e + .68, 1.7, .16, .26, .1, LAMP);
      if (!v) {
        K.bay(F, u, 4.7, F0 + FH - .12, H, .72, .42, col, tr, fl, { panel: shade(col, .8), top: TILE });
        /* a lip of red tiles in front of the roof */
        F.polys([[[u - W / 2 + .05, H - .02, 1.0], [u + W / 2 - .05, H - .02, 1.0], [u + W / 2 - .05, H + .78, .02], [u - W / 2 + .05, H + .78, .02]]], TILE); F.trim(W - .1, .14, .94, u, H - .16, tr);
        for (const x of row(6, (W - .5) / 5)) F.trim(.12, .22, .85, u + x, H - .36, 0x6b5442);
      } else {
        /* Moderne: corner windows, ribs and a stepped top */
        for (const [y, h] of fl) { K.win(F, u - m * .75, y, 3.1, h, tr, { rail: 0 }); for (const x of [-.52, .52]) F.pane(u - m * .75 + x, y, .07, h, .1, tr); K.win(F, u + m * 1.95, y, .9, h, tr); F.trim(W - .3, .09, .1, u, y - .4, shade(col, 1.12)); F.trim(W - .3, .09, .1, u, y - .24, shade(col, 1.12)); }
        F.block(1.7, 1.1, .5, u - m * .75, H + .75, -.2, col, { top: tr }); F.block(.9, .5, .44, u - m * .75, H + 1.85, -.2, tr); for (const x of [-.45, 0, .45]) F.trim(.12, H - 1.6, .12, u + m * 1.05 + x * .25, 2.9, acc);
      }
      back(n, col, W, u); K.hut(F, u + m * 1.4, H, -dp * .62, 1.7, 2.1, 2.0, col); K.skylight(F, u - m * 1.2, H, -dp * .36, 1.2, 1.5, R() < .5); K.vent(F, u - m * 1.9, H, -dp * .7); K.vent(F, u - m * .6, H, -dp * .8, .8); K.chimney(F, u + m * 2.4, H, -dp * .28, 1.1); });
    flank(ns[0], -1, -W + .01); flank(ns[1], 1, W - .01); if (v) { const S = F.sub(.01, 0, -dp / 2, HP); for (const u of [-3.1, 2.325]) K.win(S, u, F0 + 3 * FH + 1.25, .85, .95, tr, { rail: 0 }); }
    backstairs(K, F.sub(0, 0, -dp, Math.PI), 0, 3.0, 3, F0 + .3);
  } else {
    const W = 11.3, H = body(W, 0, nF, c0, .75), fl = Array.from({ length: nF - 1 }, (_, j) => wn(F0 + (j + 1) * FH)), out = e => [[-W / 2 - e * .3, 0], [-W / 2 - e * .3, e], [W / 2 + e * .3, e], [W / 2 + e * .3, 0]];
    for (const g of [-1, 1]) K.bay(F, g * 3.5, 3.5, F0 + FH - .1, H + .1, .85, .6, v === 2 ? c0 : c0, tr, fl, { panel: v === 1 ? acc : null });
    for (const [y, h] of fl) { K.win(F, 0, y, 1.35, h, tr, { mid: 1, sill: 1 }); }
    /* cornice on brackets */
    F.prism(out(.62), H - .3, H, acc, { open: 1 }); F.prism(out(1.02), H, H + .34, tr, { open: 1 }); for (const u of row(11, 1.14)) F.trim(.16, .36, .95, u, H - .36, tr);
    if (v === 1) {
      garage(-3.9, 2.6); garage(3.9, 2.6); F.trim(2.7, 2.75, .3, 0, 0, STONE); F.pane(0, .55, 1.7, 2.0, .33, 0x4c443c); for (const g of [-1, 1]) { F.pane(g * .42, .55, .68, 1.7, .36, LIT); F.trim(.2, 2.3, .42, g * 1.0, .3, tr); F.pane(g * 1.18, 1.5, .18, .3, .34, LAMP); } F.trim(2.9, .3, .6, 0, 2.6, tr); K.stoop(F, 0, .5, 1.9, .9, STONE, 3, .3);
      /* fire escape down the middle */
      for (let j = 1; j < nF; j++) { const y = F0 + j * FH + .3; F.trim(2.2, .08, .95, 0, y, IRON); for (const t of [.45, .9]) F.pane(0, y + t, 2.2, .06, .95, IRON); if (j > 1) { const e = j & 1 ? 1 : -1, q = [[-e * .85, y - FH, .9], [-e * .85, y - FH + .22, .9], [e * .85, y + .1, .9], [e * .85, y - .12, .9]]; F.poly(e < 0 ? q : q.reverse(), IRON); } }
    } else {
      shop(K, F, -2.7, 5.4, .45, 2.1, acc, 0x8f3f34); shop(K, F, 3.6, 3.7, .45, 2.1, acc, 0x3e6a5c); F.pane(.95, .1, 1.0, 2.4, .04, tr); F.pane(.95, .1, .76, 2.15, .07, 0x4a5a52); F.pane(.95, 2.3, .3, .16, .1, LAMP);
      F.trim(.16, 2.2, .7, -5.45, 3.3, 0x7e332c); F.pane(-5.45, 3.4, .1, 2.0, .72, [0xff8a5a, 0, 0, 0, .8, .4]);
      const S = F.sub(-W / 2, 0, -1.5, -HP); shop(K, S, 0, 2.6, .45, 2.1, acc); K.sign(F, 'CAFE', -2.7, 3.15, .62, 1.2, 0xffb45a);
    }
    back(nF, c0, W, 0); backstairs(K, F.sub(0, 0, -dp, Math.PI), 0, 3.2, nF, F0 + .3); for (const g of [-1, 1]) flank(nF, g, g * W / 2);
    K.hut(F, 1.2, H, -dp * .5, 2.2, 2.4, 2.1, c0); K.skylight(F, -2.6, H, -dp * .35, 1.4, 1.8, 1); K.skylight(F, 3.6, H, -dp * .3, 1.2, 1.5); K.hvac(F, -3.6, H, -dp * .72); K.vent(F, -1.2, H, -dp * .8, .8); K.vent(F, 4.4, H, -dp * .75); K.vent(F, 3.6, H, -dp * .8, .7); K.chimney(F, -5.2, H, -dp * .5, 1.3);
    if (v === 2) { F.block(3.4, .12, 2.6, 3.4, H, -dp * .62, 0x7b6a55); for (const g of [-1, 1]) F.rod([1.8, H + 2.1, -dp * .62 + g * 1.25], [5.1, H + 2.1, -dp * .62 + g * 1.25], .02, IRON); for (const g of [-1, 1]) for (const u of row(4, .95)) F.block(.13, .16, .13, 3.45 + u, H + 1.95, -dp * .62 + g * 1.25, LAMP); }
  }
}

/* ---- downtown towers, 14 to 22 m ---- */
/* panes round an outline over nf floors from y0. Offices light up by the floor: some full, most a few rooms.
   o: w, h pane; up from the floor; n(L) panes on a side of length L; pier [every, width, depth, colour]; from/to skip sides */
function glaze(K, G, pts, y0, nf, o) {
  const { R } = K, S = sides(G, pts), k = Array.from({ length: nf }, () => (R() < .17 ? .8 : R() < .35 ? .06 : .22));
  S.forEach(({ F, L }, i) => {
    if (o.skip && o.skip.includes(i)) return; let n = o.n ? o.n(L) : 2 * Math.floor((L - .5) / PW / 2); if (n < 1) return; const p = Math.min(PW, (L - .3) / n), w = Math.min(o.w ?? 1.1, p - .12);
    for (let j = 0; j < nf; j++) for (const u of row(n, p)) F.pane(u, y0 + j * FH + (o.up ?? .6), w, o.h ?? 1.6, o.at ?? .04, K.pick(k[j]));
    if (o.pier) { const [e, pw, pd, c] = o.pier, m = Math.round(n / e); for (const u of row(m + 1, p * e)) F.trim(pw, nf * FH + (o.over ?? 0), pd, u, y0, c); }
  });
}
/* street floor: lit lobby glass between piers, a canopy with lamps */
function lobby(K, G, pts, h, col, o = {}) {
  sides(G, pts).forEach(({ F, L }, i) => { if (L < 2.4) return; const n = Math.max(1, Math.round((L - .6) / 2.4)), p = (L - .4) / n; for (const u of row(n, p)) F.pane(u, .35, p - .5, h - .55, .04, i && K.R() < .5 ? GL : LIT); if (i === 0 && o.canopy !== 0) { F.trim(o.cw ?? 4.2, .22, .5, 0, h - .35, col); for (const u of row(3, 1.2)) F.pane(u, h - .33, .5, .16, .53, LAMP); } });
}
/* plant on a flat roof */
function plant(K, G, y, w, d, col, o = {}) {
  G.block(w, 1.9, d, o.u ?? 0, y, o.z ?? 0, col, { top: TAR }); const x = o.u ?? 0, z = o.z ?? 0; for (const g of [-1, 1]) { G.pane(x + g * w * .25, y + .4, w * .36, 1.0, z + d / 2 + .03, 0x55595c); G.cyl(Math.min(.75, d * .22), .3, x + g * w * .24, y + 1.9, z, IRON, { seg: 8 }); } K.beacon(G, x + w * .42, y + 1.9, z - d * .4, .9);
}
const TERRA = 0xb5a283, TERRA2 = 0xa08c6e, GRANITE = 0x9a958b, BUFF = 0xb59c79, REDB = 0x8c5848, IVORY = 0xc3b9a2, COPPER = 0x6d8f7f, BRONZE = 0x5c5147, CONC = 0xa8a297, CONC2 = 0x968f83, NIGHT = 0x3f4c57, SEAG = 0x5b7075, ALU = 0xa3abaf;
surf([TERRA, TERRA2, IVORY, GRANITE, CONC, CONC2], 'concrete'); surf([REDB], 'brick'); surf([BUFF], 'concrete'); surf([COPPER], 'corrugated');

/* masonry: Gothic setbacks, a chateau roof, a brick block with a light court, a Deco tower of angled bays */
function high1(K, v) {
  const { G, R } = K;
  if (v === 0) {
    const a = ring(13.0, 10.8), c = ring(9.6, 7.6), y1 = F0 + 5 * FH, y2 = y1 + 2 * FH, sp = (u, y, z, h) => G.prism(ring(.5, .5, u, z), y, y + h, IVORY, { to: ring(.04, .04, u, z), top: null });
    G.prism(a, 0, y1, TERRA, { top: null }); K.roof(G, a, y1, .7, TERRA, IVORY); lobby(K, G, a, 2.8, TERRA2); glaze(K, G, a, F0 + FH, 4, { pier: [2, .5, .22, IVORY], over: .9 }); G.prism(grow(a, .3), F0 + FH - .1, F0 + FH + .25, IVORY);
    G.prism(c, y1, y2, TERRA, { top: null }); K.roof(G, c, y2, .7, TERRA, IVORY); glaze(K, G, c, y1, 2, { pier: [2, .46, .24, IVORY], over: 1.0 });
    for (const e of [-1, 1]) for (const g of [-1, 1]) { sp(e * 6.3, y1 + .7, g * 5.15, 1.4); sp(e * 4.6, y2 + .7, g * 3.6, 1.5); }
    G.block(5.4, 1.7, 4.2, 0, y2, 0, TERRA2, { top: null }); for (const g of [-1, 1]) for (const u of row(3, 1.55)) G.sub(0, y2, 0, g > 0 ? 0 : Math.PI).pane(u, .5, .7, 1.0, 2.14, K.pick(.5)); G.prism(ring(5.8, 4.6), y2 + 1.7, y2 + 3.0, COPPER, { to: ring(1.6, .5) }); K.beacon(G, 0, y2 + 3.0, 0, .6);
    K.crown(G, c, y2 + .7); K.hvac(G, 5.5, y1, 0, .9); K.hvac(G, -5.6, y1, 2.2, .8); K.skylight(G, 0, y1, 4.5, 2.4, .8, 1);
  } else if (v === 1) {
    const a = ring(12.8, 10.6), nf = 4, y1 = F0 + (nf + 1) * FH, t = ring(9.4, 6.4), yt = y1 + 4.4;
    G.prism(a, 0, y1, BUFF, { top: null }); lobby(K, G, a, 2.8, GRANITE); G.prism(grow(a, .22), 0, .7, GRANITE); G.prism(grow(a, .2), F0 + FH - .15, F0 + FH + .2, GRANITE); glaze(K, G, a, F0 + FH, nf, { pier: [2, .42, .16, BUFF] }); G.prism(grow(a, .5), y1 - .15, y1 + .35, GRANITE); G.prism(grow(a, .25), y1 - .5, y1 - .15, TERRA2);
    /* steep copper roof with two rows of dormers */
    G.prism(grow(a, .1), y1 + .35, yt, COPPER, { to: t, top: TAR }); sides(G, a).forEach(({ F, L }) => { for (const u of row(L > 11 ? 5 : 4, 2.32)) { F.block(1.1, 1.5, 1.3, u, y1 + .35, -.62, BUFF, { top: null }); F.pane(u, y1 + .6, .74, 1.1, .06, K.pick(.4)); F.polys([[[u - .68, y1 + 1.8, .12], [u + .68, y1 + 1.8, .12], [u, y1 + 2.4, .12]], [[u + .68, y1 + 1.8, .12], [u + .68, y1 + 1.8, -1.5], [u, y1 + 2.4, -1.9], [u, y1 + 2.4, .12]], [[u - .68, y1 + 1.8, -1.5], [u - .68, y1 + 1.8, .12], [u, y1 + 2.4, .12], [u, y1 + 2.4, -1.9]]], COPPER); } });
    for (const e of [-1, 1]) { G.block(1.2, 2.4, .8, e * 4.0, yt - .9, 0, BUFF); G.block(1.4, .2, 1.0, e * 4.0, yt + 1.5, 0, GRANITE); } K.hvac(G, 0, yt, .6); K.hut(G, -1.8, yt, -1, 1.8, 1.6, 1.5, 0x8d8f8c); K.beacon(G, 1.6, yt, -1.4, 1.4);
  } else if (v === 2) {
    /* U round a light court that opens to the street */
    const nf = 5, H = F0 + (nf + 1) * FH, bw = 5.0, U = [[ring(13.2, 5.2, 0, -2.9), [0]], [ring(bw, 5.2, -4.1, 2.3), [2]], [ring(bw, 5.2, 4.1, 2.3), [2]]];
    U.forEach(([o, skip], i) => { G.prism(o, 0, H, REDB, { top: null }); K.roof(G, o, H, .8, REDB, IVORY); glaze(K, G, o, F0 + FH, nf, { skip, w: .95, h: 1.55, n: L => (L > 12 ? 8 : L > 4.9 ? 2 : 0) }); });
    for (const x of [-.775, .775]) for (let j = 1; j <= nf; j++) K.win(G.sub(0, 0, -.3), x, F0 + j * FH + .6, .95, 1.5, IVORY, { rail: 0 });
    G.block(3.3, F0 + FH, 4.8, 0, 0, 2.2, GRANITE, { top: GRAVEL }); K.skylight(G, 0, F0 + FH, 2.2, 2.0, 2.8, 1); const f = G.sub(0, 0, 4.92); for (const u of [-4.1, 4.1]) shop(K, f, u, 4.2, .4, 2.0, GRANITE, u < 0 ? 0x4c5f73 : null); f.pane(0, .3, 2.2, 2.3, -.27, LIT); f.trim(3.0, .3, 1.0, 0, 2.6, IVORY, { n: -.3 });
    for (const [o] of U) sides(G, o).forEach(({ F, L }, i) => { if (L > 4.9 && (F.P(0, 0, 1)[2] - F.P(0, 0, 0)[2] > .5 ? o !== U[0][0] : 1)) { F.trim(L + .4, .3, .36, 0, H - .1, IVORY); F.trim(L, .3, .2, 0, H - .4, TERRA2); F.trim(L, .25, .16, 0, F0 + FH - .1, IVORY); } });
    K.sign(G, 'HOTEL', 0, H + 1.5, 1.15, -.55, 0xff6a3c); K.hut(G, -3, H, -2.9, 2.2, 2.2, 2.1, REDB); K.hvac(G, 3.6, H, -3.2); K.hvac(G, 4.2, H, 2.4, .9); K.vent(G, -4.6, H, 2.0, .8); K.vent(G, -3.4, H, 3.4); /* roof tank on legs */
    for (const e of [-1, 1]) for (const g of [-1, 1]) G.rod([.6 + e * .7, H, -3 + g * .7], [.6 + e * .6, H + 1.5, -3 + g * .6], .07, IRON); G.cyl(1.0, 1.9, .6, H + 1.5, -3, 0x7b6350, { seg: 10 }); G.cyl(1.1, .7, .6, H + 3.4, -3, 0x5d5148, { seg: 10, rt: .08 });
  } else {
    /* bays folded round the whole tower */
    const nf = 6, H = F0 + (nf + 1) * FH, o = [], X = 5.9, Z = 4.9, d = .75, edge = (a, c, n) => { const L = Math.hypot(c[0] - a[0], c[1] - a[1]), t = [(c[0] - a[0]) / L, (c[1] - a[1]) / L], nr = [-t[1], t[0]], q = L / n; for (let i = 0; i < n; i++) for (const [s, e] of [[.02, 0], [.3, d], [.7, d], [.98, 0]]) o.push([a[0] + t[0] * q * (i + s) + nr[0] * e, a[1] + t[1] * q * (i + s) + nr[1] * e]); };
    edge([-X, Z], [X, Z], 4); edge([X, Z], [X, -Z], 3); edge([X, -Z], [-X, -Z], 4); edge([-X, -Z], [-X, Z], 3);
    G.prism(o, F0 + FH, H, IVORY, { top: null }); K.roof(G, o, H - .5, .5, IVORY, 0xd0c8b4, GRAVEL, .3); G.prism(ring(12.6, 10.6), 0, F0 + FH, BRONZE, { top: IVORY }); lobby(K, G, ring(12.6, 10.6), 2.9, BRONZE);
    glaze(K, G, o, F0 + FH, nf, { n: L => (L > .6 ? 1 : 0), w: 1.25, h: 1.65, up: .55 }); G.prism(ring(6.6, 5.0), H - .5, H + 1.6, IVORY, { top: TAR }); G.prism(ring(4.4, 3.2), H + 1.6, H + 2.4, 0xd0c8b4, { top: TAR }); for (const g of [-1, 1]) G.cyl(.7, .3, g * 1.1, H + 2.4, 0, IRON); K.beacon(G, 0, H + 2.4, -1.2, .6); K.hvac(G, 4.4, H - .5, 0, .8);
  }
}
/* glass: chamfered with a sloping crown, a stepped drum, a tapering needle with a lit top, two facetted slabs */
function high2(K, v) {
  const { G, R } = K, P = { w: 1.42, h: 1.95, up: .42, at: .05 };
  const crown = (o, y, h, col) => { G.prism(o, y, y + h, col, { top: null }); K.roof(G, o, y, h, col, ALU, TAR, .2); };
  if (v === 0) {
    const o = cut(11.0, 10.8, 1.6), nf = 6, H = F0 + (nf + 1) * FH - .1; G.prism(o, 0, H, NIGHT, { top: null }); lobby(K, G, o, 2.8, ALU); glaze(K, G, o, F0 + FH, nf, { ...P, n: L => (L > 5 ? 2 * Math.floor(L / PW / 2) : 1) });
    for (let j = 1; j < nf + 1; j += 3) G.prism(grow(o, .14), F0 + j * FH - .16, F0 + j * FH + .12, ALU);
    /* glass wedge on top, with the plant deck lit behind it */
    const hy = z => H + .7 + (5.4 - z) * .2, T = o.map(([x, z]) => [x, hy(z), z]), n = o.length; G.polys(o.map((p, i) => { const q = o[(i + 1) % n]; return [[p[0], H, p[1]], [q[0], H, q[1]], [q[0], hy(q[1]), q[1]], [p[0], hy(p[1]), p[1]]]; }), [0x24343f, 0, 0, .9, 0, .2]);
    G.poly(T, 0x4a5259); for (let j = 0; j < 4; j++) { const a = 4.1 - j * 2.1, c = a - 1.75, k = j === 0 || j === 3 ? 3.4 : 4.6; G.poly([[-k, hy(a) + .05, a], [k, hy(a) + .05, a], [k, hy(c) + .05, c], [-k, hy(c) + .05, c]], j === 2 ? [0x4d5c64, 0, 0, 0, .05, .3] : DIM); } for (const u of [-1.55, 1.55]) G.poly([[u - .09, hy(4.4) + .1, 4.4], [u + .09, hy(4.4) + .1, 4.4], [u + .09, hy(-4.4) + .1, -4.4], [u - .09, hy(-4.4) + .1, -4.4]], ALU);
    sides(G, o).forEach(({ F, L }) => F.trim(.14, H, .1, -L / 2, 0, ALU)); K.beacon(G, 0, hy(-5) - .1, -5, .8);
  } else if (v === 1) {
    const N = 12, q = Array.from({ length: N }, (_, i) => { const a = (i - .5) * TAU / N; return [Math.sin(a) * 5.7, Math.cos(a) * 5.7]; }), nf = 6, H = F0 + (nf + 1) * FH;
    G.prism(q, 0, H, SEAG, { top: null }); glaze(K, G, q, F0 + FH, nf, { ...P, h: 1.75, w: 1.3, n: () => 2 }); for (let j = 1; j <= nf + 1; j++) G.prism(grow(q, .1), F0 + j * FH - .3, F0 + j * FH + .1, 0xa49c90, { top: null }); K.roof(G, q, H - .1, .8, SEAG, 0xa49c90); G.prism(q, H, H + .7, 0xa49c90, { top: null });
    sides(G, q).forEach(({ F, L }, i) => { for (const u of row(2, 1.35)) F.pane(u, .4, 1.15, 2.0, .04, i < 2 || i > 9 ? LIT : K.pick(.4)); if (i < 2 || i > 9) F.trim(L + .1, .2, .28, 0, 2.55, ALU); });
    plant(K, G, H - .1, 4.6, 3.4, 0x8a8d8c); K.crown(G, ring(4.5, 3.3), H + 1.82, [0x58c8d8, 0, 0, 0, .7, .4], .14);
  } else if (v === 2) {
    /* one smooth skin that leans in as it rises */
    const nf = 6, H = F0 + (nf + 1) * FH, o = j => { const w = 11.0 - .06 * j * j; return cut(w, w, 2.5 + .02 * j * j); }, ring3 = (q, y) => q.map(([x, z]) => [x, y, z]), mix = (a, c, t) => a.map((x, k) => x + (c[k] - x) * t);
    G.prism(o(0), 0, F0 + FH, NIGHT, { top: null }); lobby(K, G, o(0), 2.8, ALU);
    for (let j = 1; j <= nf + 1; j++) {
      const top = j > nf, y0 = F0 + j * FH, A = ring3(o(j - 1), y0), C = ring3(o(j), y0 + (top ? 1.7 : FH)), k = R() < .25 ? .8 : .25, n = A.length; if (!top) G.prism(o(j - 1), y0, y0 + FH, 0x4b5a66, { to: o(j), top: null }); else G.prism(o(j - 1), y0, y0 + 1.7, 0x4b5a66, { to: o(j), top: null });
      for (let i = 0; i < n; i++) {
        const m = (i + 1) % n, L = Math.hypot(A[m][0] - A[i][0], A[m][2] - A[i][2]), c = Math.max(2, Math.round(L / PW)), nx = -(A[m][2] - A[i][2]) / L, nz = (A[m][0] - A[i][0]) / L, P4 = (u, t) => { const q = mix(mix(A[i], A[m], u), mix(C[i], C[m], u), t); return [q[0] + nx * .05, q[1], q[2] + nz * .05]; };
        /* the crown glows */
        if (top) { G.poly([P4(.03, .12), P4(.97, .12), P4(.97, .86), P4(.03, .86)], [0xaec6d6, 0, 0, 0, .7, .4]); continue; }
        for (let q = 0; q < c; q++) { const a = (q + .05) / c, e = (q + .95) / c; G.poly([P4(a, .14), P4(e, .14), P4(e, .9), P4(a, .9)], K.pick(k)); }
      }
    }
    K.roof(G, o(nf + 1), H + 1.2, .5, 0x4b5a66, ALU, TAR); G.block(3.0, 1.0, 3.0, 0, H + 1.2, 0, 0x7f8588, { top: TAR }); K.beacon(G, 0, H + 2.2, 0, .8);
  } else {
    /* two slabs with folded faces, one taller */
    const A = [[-5.6, 4.4], [-2.4, 5.6], [.3, 4.6], [.3, -5.0], [-5.6, -5.0]], C = [[.3, 3.4], [3.4, 4.6], [5.7, 3.2], [5.7, -5.5], [.3, -5.5]], hA = F0 + 7 * FH, hC = F0 + 5 * FH;
    for (const [o, H, n, skip] of [[A, hA, 6, []], [C, hC, 4, [4]]]) { G.prism(o, 0, H, o === A ? 0x566b72 : NIGHT, { top: null }); K.roof(G, o, H - .5, .5, SEAG, ALU, GRAVEL, .2); lobby(K, G, o, 2.8, ALU, { canopy: 0 }); glaze(K, G, o, F0 + FH, n, { ...P, skip, n: L => Math.max(1, Math.floor(L / PW)) }); sides(G, o).forEach(({ F, L }, i) => { if (!skip.includes(i)) F.trim(.16, H, .14, -L / 2, 0, ALU); }); }
    G.block(3.2, .24, 1.0, -2.4, 2.6, 5.4, ALU); plant(K, G, hA - .5, 3.0, 4.0, 0x8a8d8c, { u: -2.7, z: -1.4 }); K.hvac(G, 3, hC - .5, -2.8, 1.1); K.hvac(G, 3, hC - .5, 0, 1.1); K.vent(G, 4.6, hC - .5, -4.4);
  }
}
/* concrete: staggered slabs in bands, an egg crate, bronze with diagonal bracing, a hotel stepping back in terraces */
function high3(K, v) {
  const { G, R } = K, P = { w: 1.3, h: 1.6, up: .75, at: .04 };
  if (v === 0) {
    const L = [[ring(5.2, 9.0, -5.1, -.6), 5], [ring(5.0, 10.6, 0, 0), 6], [ring(5.2, 9.0, 5.1, .7), 4]]; G.prism(ring(15.4, 10.9), 0, F0 + FH - .2, CONC2, { top: GRAVEL }); lobby(K, G, ring(15.4, 10.9), 2.5, CONC2);
    for (const [o, nf] of L) { const y0 = F0 + FH, H = y0 + nf * FH; G.prism(o, y0 - .3, H, 0x5e5a53, { top: null }); K.roof(G, o, H, .6, CONC, CONC); G.prism(grow(o, .16), H, H + .62, CONC, { top: null }); for (let j = 0; j < nf; j++) G.prism(grow(o, .18), y0 + j * FH - .1, y0 + j * FH + .62, CONC); glaze(K, G, o, y0, nf, { ...P, skip: o === L[1][0] ? [] : o === L[0][0] ? [1] : [3], n: q => (q > 7 ? 6 : 2) }); }
    plant(K, G, F0 + 7 * FH, 3.0, 4.4, CONC2, { z: -1.6 }); K.hvac(G, -5.1, F0 + 6 * FH, 0, 1.1); K.hvac(G, 5.1, F0 + 5 * FH, 1.4, 1.1); K.hvac(G, 5.1, F0 + 5 * FH, -1.4, 1.1);
  } else if (v === 1) {
    const o = ring(15.0, 10.8), nf = 6, y0 = F0 + FH, H = y0 + nf * FH; G.prism(o, y0, H, 0x57534c, { top: null }); K.roof(G, o, H, .8, CONC, CONC); G.prism(grow(o, .42), H, H + .8, CONC, { top: null });
    G.prism(ring(12.6, 8.6), 0, y0, 0x4e4a45, { top: null }); lobby(K, G, ring(12.6, 8.6), 2.8, CONC2, { cw: 5 }); sides(G, o).forEach(({ F, L }) => { for (const u of row(L > 12 ? 5 : 4, L > 12 ? 3.6 : 3.4)) F.sub(0, 0, -.35).block(.6, y0, .6, u, 0, 0, CONC); });
    for (let j = 0; j <= nf; j++) G.prism(grow(o, .4), y0 + j * FH - .16, y0 + j * FH + .12, CONC); glaze(K, G, o, y0, nf, { ...P, h: 1.95, up: .4, n: L => (L > 12 ? 8 : 6), pier: [1, .24, .4, CONC] });
    plant(K, G, H, 6.4, 4.2, CONC2, { z: -1 }); K.hvac(G, 5.4, H, 2.6); K.skylight(G, -4.8, H, 2.8, 2.6, 1.6, 1);
  } else if (v === 2) {
    const nf = 6, y0 = F0 + FH + .1, H = y0 + nf * FH, B = ring(13.0, 8.8), T = ring(12.4, 8.2); G.prism(ring(15.6, 10.9), 0, 2.6, CONC2, { top: 0x7b776d }); lobby(K, G, ring(15.6, 10.9), 2.4, CONC2); G.prism(B, 2.6, H, 0x40403f, { to: T, top: null }); K.roof(G, T, H, .6, BRONZE, BRONZE, TAR); G.prism(T, H, H + .6, BRONZE, { top: null });
    glaze(K, G, T, y0, nf, { ...P, at: .3, h: 1.75, up: .5, n: L => (L > 10 ? 8 : 4) }); for (let j = 0; j <= nf; j++) G.prism(grow(T, .32 + .2 * (1 - j / nf)), y0 + j * FH - .14, y0 + j * FH + .14, BRONZE, { top: j === nf ? null : BRONZE });
    sides(G, T).forEach(({ F, L }) => { const m = L > 10 ? 3 : 2, q = L / m; for (let i = 0; i < m; i++) { const a = -L / 2 + q * i; for (const [y, h] of [[y0, 3 * FH], [y0 + 3 * FH, 3 * FH]]) for (const s of [0, 1]) { const x0 = a + (s ? q : 0), x1 = a + (s ? 0 : q), t = .16 * (s ? -1 : 1); F.poly(s ? [[x0 + t, y, .62], [x0, y, .62], [x1, y + h, .5], [x1 + t, y + h, .5]] : [[x0, y, .62], [x0 + t, y, .62], [x1, y + h, .5], [x1 - t, y + h, .5]], 0x857868); } } for (const u of row(m + 1, q)) F.trim(.24, H - 2.6, .5, u, 2.6, 0x857868); });
    K.crown(G, T, H + .6); plant(K, G, H, 5.6, 3.6, 0x6a6660); for (const g of [-1, 1]) for (const z of [-4.8, 4.8]) G.block(2.2, .5, .7, g * 5.6, 2.6, z, 0x5b6b45);
  } else {
    const nf = 6, y0 = F0 + FH; G.prism(ring(15.4, 10.9), 0, y0, CONC2, { top: GRAVEL }); lobby(K, G, ring(15.4, 10.9), 2.7, CONC2, { cw: 6 });
    for (let j = 0; j < nf; j++) { const back = 1.05 * j, d = 10.6 - back, z = -5.4 + d / 2, y = y0 + j * FH, F = G.sub(0, y, -5.4 + d); G.prism(ring(14.8, d, 0, z), y, y + FH, CONC, { top: GRAVEL }); F.pane(0, .28, 14.2, 2.05, .03, 0x4a4742); const k = R() < .2 ? .75 : .22; for (const u of row(8, 1.75)) { F.pane(u, .35, 1.35, 1.85, .06, K.pick(k)); } for (const u of row(9, 1.75)) F.pane(u, 0, .2, FH, .09, CONC); if (j) F.trim(14.8, .8, .16, 0, 0, CONC2, { n: .92 }); if (j && j % 2 === 0) for (const u of [-5, 1.5]) F.block(2.2, .34, .3, u, .78, 1.0, 0x5b6b45); for (const g of [-1, 1]) { const S = G.sub(g * 7.4, y, -5.4 + d / 2, g * HP); for (const u of row(2, 1.55)) S.pane(u + g * (d / 2 - 2.2) * -1, .75, 1.0, 1.4, .04, K.pick(.25)); } }
    const B = G.sub(0, y0, -5.4, Math.PI); for (let j = 0; j < nf; j++) for (const u of row(8, 1.55)) B.pane(u, j * FH + .7, 1.0, 1.4, .04, K.pick(.25)); const H = y0 + nf * FH, z = -2.9;
    /* revolving restaurant */
    G.cyl(1.3, .8, -2.6, H, z, CONC2, { seg: 10 }); G.cyl(2.35, .3, -2.6, H + .8, z, CONC, { seg: 14 }); G.cyl(2.2, 1.0, -2.6, H + 1.1, z, 0x54514b, { seg: 14 }); for (let i = 0; i < 14; i++) G.sub(-2.6, H + 1.1, z, (i + .5) * TAU / 14).pane(0, .1, .86, .8, 2.17, LIT); G.cyl(2.4, .34, -2.6, H + 2.1, z, CONC, { seg: 14, rt: .8 }); K.beacon(G, -2.6, H + 2.4, z, .5); K.hut(G, 3.4, H, z, 3.4, 2.6, 1.9, CONC2);
  }
}

/* ---------- the ones everybody knows ---------- */
const QUARTZ = 0xb9b7ae, SANDST = 0xaeb0a6, GRAN = 0xb3aea2, LEAD = 0x5f7a78, GOLD = [0xb08a3c, 0, 0, .7, 0, .4], CAST = 0xb9b19c, PRISON = 0xb0a890, OCHRE = 0xa98b6b, ROSE = 0x98705b, FRIEZE = 0x9a8c70, ORANGE = 0xa8452c, GREY = 0x878f92, PIER = 0x8d887c, DIAL = [0xe8d9ae, 0, 0, 0, .7, .4], GLOW = [0xc98f4e, 0, 0, 0, .7, .4];
surf([QUARTZ, SANDST, GRAN, CAST, PRISON, OCHRE, FRIEZE, PIER, ROSE], 'concrete'); surf([ORANGE, GREY], 'steel');
export const ngon = (r, n, u = 0, z = 0, a0 = .5) => Array.from({ length: n }, (_, i) => { const a = (i - a0) * TAU / n; return [u + Math.sin(a) * r, z + Math.cos(a) * r]; });
/* opening with a round head */
const archPane = (F, u, y, w, h, n, col, m = 5) => F.poly([[u - w / 2, y, n], [u + w / 2, y, n], ...Array.from({ length: m + 1 }, (_, i) => { const a = Math.PI * i / m; return [u + Math.cos(a) * w / 2, y + h - w / 2 + Math.sin(a) * w / 2, n]; })], col);
const disc = (F, u, y, r, n, col, m = 14) => F.poly(Array.from({ length: m }, (_, i) => { const a = i * TAU / m; return [u + Math.cos(a) * r, y + Math.sin(a) * r, n]; }), col);
const pole = (F, r, h, u, y, n, col, m = 6, r1 = r * .86) => F.prism(ngon(r, m, u, n), y, y + h, col, { to: ngon(r1, m, u, n), top: null });
/* rounded shapes: [radius, height] profile */
const spin = (F, prof, u, n, m, col, o) => { for (let i = 1; i < prof.length; i++) F.prism(ngon(Math.max(prof[i - 1][0], .02), m, u, n), prof[i - 1][1], prof[i][1], Array.isArray(col) && Array.isArray(col[0]) ? col[i - 1] : col, { to: ngon(Math.max(prof[i][0], .02), m, u, n), top: null, ...o }); };

/* Transamerica Pyramid: raked struts at the foot, floors of ribbon glass, two wings from half way up, a pale spire */
function pyramid(K) {
  const { G, R } = K, H = 34, B = 4.9, w = y => B * (1 - y / (H + .4)), y0 = 3.1, fh = FH / 2, nf = 17, y1 = y0 + nf * fh, sq = y => ring(2 * w(y), 2 * w(y));
  G.prism(cut(13.4, 13.4, 1.4), -.8, .22, 0x7f7b72, { top: 0x8f8a7f }); G.block(6.6, y0 - .2, 6.6, 0, .2, 0, 0x4a4d4f, { top: null });
  for (let k = 0; k < 4; k++) {
    const F = G.sub(0, 0, 0, k * HP), n = 5, q = 2 * w(0) / n; for (const u of row(3, 2.1)) F.pane(u, .4, 1.8, 2.1, 3.33, LIT);
    for (let i = 0; i < n; i++) { const a = -w(0) + q * i, m = (a + q / 2) * w(y0) / w(0); beam(F, [a + .14, .2, w(0) - .1], [m, y0, w(y0) - .12], [.34, .3], QUARTZ); beam(F, [a + q - .14, .2, w(0) - .1], [m, y0, w(y0) - .12], [.34, .3], QUARTZ); }
  }
  G.prism(sq(y0 - .1), y0 - .1, y1, QUARTZ, { to: sq(y1), top: null });
  for (let k = 0; k < 4; k++) for (let j = 0; j < nf; j++) {
    const F = G.sub(0, 0, 0, k * HP), a = y0 + j * fh + .42, c = a + .62, W = 2 * w(a), n = Math.max(2, Math.round((W - .5) / 1.05)), p = (W - .5) / n, lk = R() < .16 ? .8 : .25; if (k & 1 && j > 9 && n < 3) continue;
    for (const u of row(n, p)) { if (k & 1 && j > 9 && Math.abs(u) < 1.0) continue; F.poly([[u - p * .46, a, w(a) + .05], [u + p * .46, a, w(a) + .05], [u + p * .46, c, w(c) + .05], [u - p * .46, c, w(c) + .05]], K.pick(lk)); }
  }
  /* wings */
  const yw = y0 + 10 * fh; for (const g of [-1, 1]) { const x = w(yw) + .12, d = 1.75; G.block(x, y1 + .5 - yw, d, g * x / 2, yw, 0, shade(QUARTZ, 1.04)); const F = G.sub(g * x, yw, 0, g * HP); for (let j = 0; j < 7; j++) F.pane(0, .4 + j * fh, .5, .62, .04, K.pick(.4)); }
  G.prism(grow(sq(y1), .08), y1 - .1, y1 + .2, shade(QUARTZ, .8), { top: null });
  /* spire: louvred aluminium, a lamp at the tip */
  G.prism(sq(y1 + .2), y1 + .2, H - 1.2, 0xa9b0b2, { to: sq(H - 1.2), top: null, metal: .4 }); for (let y = y1 + .9; y < H - 1.6; y += .85) G.prism(grow(sq(y), .03), y, y + .12, 0x7d8588, { to: grow(sq(y + .12), .03), top: null });
  G.prism(sq(H - 1.2), H - 1.2, H, [0xd8e4ea, 0, 0, 0, .85, .4], { to: ring(.05, .05), top: null }); for (const g of [-1, 1]) G.block(.2, .22, .2, g * (w(yw) - .1), y1 + .5, .6, RED);
  for (const e of [-1, 1]) for (const g of [-1, 1]) { G.block(1.6, .45, 1.6, e * 5.4, .22, g * 5.4 * .98, 0x6d6a62, { top: 0x4c5a3c }); G.block(.16, .16, .16, e * 4.4, .22, g * 5.9, LAMP); }
}
/* Ferry Building: arcades either side of a pavilion, a skylit nave, the clock tower */
function ferry(K) {
  const { G } = K, C = SANDST, W = 25.2, D = 6.8, H = 5.3, z = -.4, body = ring(W, D, 0, z); G.block(25.8, .9, 8.8, 0, -.7, 0, 0x7d796f);
  G.prism(body, .2, H, C, { top: null }); K.roof(G, body, H, .55, C, shade(C, 1.08), TAR); G.prism(grow(body, .16), H - .15, H + .12, shade(C, 1.08), { top: null }); G.prism(grow(body, .1), 2.75, 2.95, shade(C, 1.08), { top: null });
  for (const g of [1, -1]) {
    const F = G.sub(0, 0, z + g * D / 2, g > 0 ? 0 : Math.PI); for (const u of row(16, PW)) { const mid = Math.abs(u) < 3; if (g > 0 && mid) continue; archPane(F, u, .3, 1.1, 2.25, .05, Math.abs(u) > 9 ? K.pick(.5) : LIT); archPane(F, u, 3.2, .95, 1.6, .05, K.pick(.4)); } for (const u of row(9, 3.1)) if (g < 0 || Math.abs(u) > 3) F.trim(.3, H - .2, .16, u, .2, shade(C, 1.05));
  }
  for (const g of [-1, 1]) { const S = G.sub(g * W / 2, 0, z, g * HP); for (const u of row(4, PW)) { archPane(S, u, .3, 1.0, 2.2, .05, K.pick(.5)); archPane(S, u, 3.2, .9, 1.55, .05, K.pick(.3)); } }
  /* pavilion */
  const P = G.sub(0, 0, z + D / 2); P.block(6.6, 6.1, .9, 0, .2, .45, C, { top: TAR }); P.trim(7.0, .35, .3, 0, 5.8, shade(C, 1.08), { n: .9 }); for (const u of [-1.9, 0, 1.9]) { archPane(P, u, .3, 1.5, 3.4, .95, LIT); P.pane(u, 4.25, 1.3, 1.0, .95, K.pick(.5)); } for (const u of [-2.95, -.95, .95, 2.95]) P.trim(.34, 5.6, .16, u, .2, shade(C, 1.05), { n: .9 }); P.block(8.6, .16, .35, 0, .2, 1.1, 0x7d796f); for (const u of [-3.05, 3.05]) P.pane(u, 2.2, .2, .34, 1.1, LAMP);
  /* skylight over the nave */
  for (const g of [-1, 1]) { const x = g * 7.3; G.block(9.6, .6, 2.6, x, H, z - .3, shade(C, .9), { top: null }); for (const [e, f] of [[1, 1.3], [-1, -1.3]]) { const q = [[x - 4.7, H + .62, z - .3 + f], [x + 4.7, H + .62, z - .3 + f], [x + 4.7, H + 1.3, z - .3], [x - 4.7, H + 1.3, z - .3]]; G.poly(e > 0 ? q : q.reverse(), SKY); } for (const u of row(7, 1.55)) G.block(.09, .1, 2.6, x + u, H + .95, z - .3, IRON); for (const e of [-1, 1]) G.poly(e > 0 ? [[x + 4.7, H + .6, z + 1.0], [x + 4.7, H + .6, z - 1.6], [x + 4.7, H + 1.3, z - .3]] : [[x - 4.7, H + .6, z - 1.6], [x - 4.7, H + .6, z + 1.0], [x - 4.7, H + 1.3, z - .3]], C); }
  /* tower */
  const T = G.sub(0, 0, z + .9), L = 0xb9bab0, yb = H, y1 = 10.4, sq = (s, y, h, c = L, t = null) => T.prism(ring(s, s), y, y + h, c, { top: t }), sd = i => T.sub(0, 0, 0, i * HP); surf(L, 'concrete');
  T.prism(ring(2.9, 2.9), yb, y1, L, { to: ring(2.7, 2.7), top: L }); for (let i = 0; i < 4; i++) { const F = sd(i); for (const e of [-1, 1]) F.trim(.3, y1 - yb, .12, e * 1.2, yb, shade(L, 1.04), { n: 1.36 }); disc(F, 0, 8.7, 1.02, 1.5, 0x4c4a44); disc(F, 0, 8.7, .9, 1.53, DIAL); F.poly([[-.05, 8.7, 1.56], [.05, 8.7, 1.56], [.44, 9.28, 1.56], [.36, 9.33, 1.56]], 0x2c2a28); F.poly([[-.05, 8.72, 1.56], [-.5, 8.42, 1.56], [-.44, 8.34, 1.56], [.05, 8.65, 1.56]].reverse(), 0x2c2a28); F.pane(0, 6.2, .34, .8, 1.5, K.pick(.6)); for (const u of row(4, .5)) F.pane(u, 10.0, .28, .24, 1.42, GL); }
  sq(3.3, y1, .3, shade(L, 1.05), L); let y = y1 + .3; for (const [s, h, m] of [[2.3, 1.5, 4], [1.6, 1.15, 3]]) { sq(s - .7, y, h, GLOW); for (let i = 0; i < 4; i++) for (const u of row(m, (s - .24) / (m - 1))) sd(i).block(.22, h, .22, u, y, s / 2 - .12, L); y += h; sq(s + .35, y, .26, shade(L, 1.05), L); y += .26; }
  T.prism(ngon(.42, 8), y, y + 1.0, GLOW, { top: null }); for (const [u, n] of ngon(.6, 8)) pole(T, .08, 1.0, u, y, n, L, 4); spin(T, [[.78, y + 1], [.78, y + 1.16], [.6, y + 1.4], [.36, y + 1.62], [.08, y + 1.75]], 0, 0, 8, 0x8b7f63); T.rod([0, y + 1.7, 0], [0, y + 3.6, 0], .04, STEEL); T.polys([[[0, y + 3.0, .02], [.95, y + 2.9, .02], [.95, y + 3.4, .02], [0, y + 3.5, .02]], [[.95, y + 2.9, .01], [0, y + 3.0, .01], [0, y + 3.5, .01], [.95, y + 3.4, .01]]], 0x9c5a4e);
  for (const u of [-12.2, -8.6, -5, 5, 8.6, 12.2]) { G.rod([u, .1, 4.1], [u, 2.4, 4.1], .05, 0x35505a, { seg: 5 }); G.block(.26, .34, .26, u, 2.4, 4.1, LAMP); }
}
/* City Hall: a colonnaded block with a pedimented centre, light courts, and the great dome */
function cityhall(K) {
  const { G } = K, C = GRAN, W = 19.2, D = 11.8, H = 6.0, z = -.5, body = ring(W, D, 0, z), LT = shade(C, 1.07); G.block(19.8, .9, 13.6, 0, -.7, 0, 0x7d796f);
  G.prism(body, .2, H, C, { top: null }); K.roof(G, body, H, .6, C, LT, TAR, .3); G.prism(grow(body, .22), 2.05, 2.3, LT, { top: null }); G.prism(grow(body, .3), H - .3, H + .05, LT, { top: null });
  sides(G, body).forEach(({ F, L }, i) => { const n = 2 * Math.floor((L - .5) / PW / 2); for (const u of row(n, PW)) { if ((i === 0 || i === 2) && Math.abs(u) < 3.2) continue; F.pane(u, .55, .8, 1.15, .04, K.pick(.35)); F.pane(u, 2.6, .8, 1.5, .04, K.pick(.4)); F.pane(u, 4.45, .8, .85, .04, K.pick(.25)); } for (const u of row(n + 1, PW)) { if ((i === 0 || i === 2) && Math.abs(u) < 3.2) continue; pole(F, .2, 3.4, u, 2.3, .2, LT, 5); } });
  /* centre with steps, columns and pediment, front and back */
  for (const g of [1, -1]) {
    const F = G.sub(0, 0, z + g * D / 2, g > 0 ? 0 : Math.PI), dp = g > 0 ? 1.0 : .6; F.block(6.6, H + .5, dp, 0, .2, dp / 2, C, { top: TAR }); for (const u of row(4, 1.5)) { F.pane(u, 2.65, .84, 2.6, dp + .05, LIT); } for (const u of row(3, 1.9)) archPane(F, u, .3, 1.2, 1.6, dp + .05, LIT); for (const u of row(5, 1.5)) pole(F, .24, 3.7, u, 2.25, dp + .22, LT, 6);
    F.block(7.0, .4, dp + .5, 0, 5.95, dp / 2 + .1, LT); F.poly([[-3.5, 6.35, dp + .3], [3.5, 6.35, dp + .3], [0, 7.6, dp + .3]], C); F.poly([[-2.4, 6.5, dp + .33], [2.4, 6.5, dp + .33], [0, 7.35, dp + .33]], GOLD); F.polys([[[3.5, 6.35, dp + .4], [3.5, 6.35, -1.2], [0, 7.7, -1.2], [0, 7.7, dp + .4]], [[-3.5, 6.35, -1.2], [-3.5, 6.35, dp + .4], [0, 7.7, dp + .4], [0, 7.7, -1.2]], [[3.5, 6.35, -1.2], [-3.5, 6.35, -1.2], [0, 7.7, -1.2]]], 0x6f7678); F.block(7.0, .5, 1.4, 0, 5.86, -.6, C); if (g > 0) K.stoop(F, 0, .6, 5.6, .9, PLAZA, 3, dp);
  }
  for (const g of [-1, 1]) { K.skylight(G, g * 6.6, H, z, 3.0, 5.0, 1); for (const e of [-1, 1]) G.block(1.4, .8, 1.0, g * 8.6, H, z + e * 4.0, shade(C, .85)); }
  /* dome: plinth, colonnaded drum, ribbed lead and gilt lantern */
  const Q = G.sub(0, 0, z); Q.prism(cut(7.6, 7.6, 1.4), H, 7.7, C, { top: LT }); Q.prism(ngon(2.55, 16), 7.7, 10.1, C, { top: null }); for (let i = 0; i < 16; i++) { const F = Q.sub(0, 0, 0, i * TAU / 16); F.pane(0, 8.1, .5, 1.55, 2.58, i & 1 ? GLOW : LIT); } for (const [u, n] of ngon(3.05, 16, 0, 0, 0.5)) pole(Q, .15, 2.1, u, 7.8, n, LT, 5);
  Q.prism(ngon(3.35, 16), 9.9, 10.25, LT, { top: LT }); Q.prism(ngon(2.7, 16), 10.25, 10.95, C, { top: null }); Q.prism(ngon(2.85, 16), 10.95, 11.1, GOLD, { top: null }); const dm = Array.from({ length: 7 }, (_, i) => { const a = i / 6 * 1.36; return [2.68 * Math.cos(a), 11.1 + 3.0 * Math.sin(a)]; }); spin(Q, dm, 0, 0, 16, LEAD);
  for (let i = 0; i < 8; i++) { const F = Q.sub(0, 0, 0, (i + .5) * TAU / 8); for (let j = 1; j < dm.length; j++) { const [r0, a] = dm[j - 1], [r1, c] = dm[j]; F.poly([[-.09, a + .02, r0 + .05], [.09, a + .02, r0 + .05], [.07, c + .02, r1 + .05], [-.07, c + .02, r1 + .05]], GOLD); } }
  Q.prism(ngon(.62, 8), 14.0, 14.2, GOLD, { top: LT }); Q.prism(ngon(.36, 8), 14.2, 15.0, [0xffe0a0, 0, 0, 0, .8, .4], { top: null }); for (const [u, n] of ngon(.5, 8)) pole(Q, .06, .8, u, 14.2, n, GOLD, 4); spin(Q, [[.6, 15.0], [.5, 15.2], [.2, 15.6], [.03, 16.6]], 0, 0, 8, GOLD);
  for (const u of [-8, -5, 5, 8]) { G.rod([u, .1, 6.4], [u, 2.0, 6.4], .05, IRON, { seg: 5 }); G.block(.26, .34, .26, u, 2.0, 6.4, LAMP); }
}
/* Coit Tower: a fluted shaft with an arcade round the top, floodlit from its base */
function coit(K) {
  const { G } = K, C = CAST, fl = (r, n = 18) => Array.from({ length: n * 2 }, (_, i) => { const a = (i - .5) * TAU / n / 2, k = i & 1 ? r : r * .91; return [Math.sin(a) * k, Math.cos(a) * k]; });
  G.prism(cut(6.8, 6.8, 1.2), -.8, .5, 0x7d796f, { top: PLAZA }); G.prism(ring(4.6, 4.6), .5, 2.2, C, { top: shade(C, 1.05) }); G.prism(ring(3.9, 3.9), 2.2, 2.8, C); const F = G.sub(0, 0, 2.3); F.pane(0, .5, .9, 1.4, .04, LIT); for (const u of [-1.35, 1.35]) { F.pane(u, .8, .6, .9, .04, K.pick(.6)); G.sub(2.3, 0, 0, HP).pane(u, .8, .6, .9, .04, K.pick(.6)); G.sub(-2.3, 0, 0, -HP).pane(u, .8, .6, .9, .04, K.pick(.6)); } K.stoop(F, 0, .5, 1.4, .8, PLAZA, 3);
  G.prism(fl(1.62), 2.8, 11.0, C, { to: fl(1.5), top: null }); G.prism(ngon(1.66, 18), 11.0, 11.25, shade(C, 1.06), { top: C }); G.prism(ngon(1.2, 12), 11.25, 14.0, GLOW, { top: null });
  /* arcade: piers with tall arches, a ring of small openings above */
  for (let i = 0; i < 12; i++) { const S = G.sub(0, 0, 0, i * TAU / 12), hw = .42; S.trim(.3, 1.75, .3, -hw, 11.25, C, { n: 1.3 }); S.pane(0, 11.25, .58, .42, 1.55, C); S.block(.86, .3, .34, 0, 12.85, 1.42, C); for (const u of [-.2, .2]) S.block(.13, .4, .3, u, 13.15, 1.42, C); }
  G.prism(ngon(1.64, 12), 13.5, 14.0, C, { top: null }); K.roof(G, ngon(1.64, 12), 13.7, .3, C, shade(C, 1.06), TAR, .25); K.beacon(G, 0, 13.7, 0, .5);
  for (const e of [-1, 1]) for (const g of [-1, 1]) { const S = G.sub(e * 2.75, .5, g * 2.75, Math.atan2(-e, -g)); S.block(.42, .2, .34, 0, 0, 0, IRON); S.poly([[-.17, .22, .15], [.17, .22, .15], [.17, .46, -.02], [-.17, .46, -.02]], FLOOD); }
}
/* Alcatraz: the cellhouse with its tall barred windows, the offices at one end, the lighthouse at the other */
function cellhouse(K) {
  const { G } = K, C = PRISON, cx = -1.2, W = 18.2, D = 9.4, H = 7.6, z = -.4, body = ring(W, D, cx, z), DK = 0x6d675a; G.prism(ring(25.8, 10.8), -.9, .15, 0x77736a, { top: 0x858075 });
  G.prism(body, .1, H, C, { top: null }); K.roof(G, body, H, .55, C, shade(C, 1.06), TAR); G.prism(grow(body, .12), H - .35, H - .1, shade(C, 1.06), { top: null }); G.prism(grow(body, .06), .1, .9, DK, { top: null });
  for (const g of [1, -1]) { const F = G.sub(cx, 0, z + g * D / 2, g > 0 ? 0 : Math.PI); for (const u of row(10, 1.75)) { const c = K.pick(.3); for (const [y, h] of [[1.5, 1.35], [2.95, 1.35], [4.4, 1.35]]) { F.pane(u, y, 1.05, h, .05, c); } for (const q of [-.26, 0, .26]) F.pane(u + q, 1.5, .05, 4.25, .08, 0x55564f); F.trim(1.35, .12, .14, u, 1.34, shade(C, 1.06)); F.pane(u, 6.2, .8, .5, .05, GL); } for (const u of row(11, 1.75)) F.trim(.32, H - .5, .14, u, .1, shade(C, .96)); /* rust under the sills */ for (const u of [-6.1, -.9, 4.3]) F.pane(u, .95, .7, .38, .1, 0x7d6248); }
  { const S = G.sub(cx - W / 2, 0, z, -HP); for (const u of row(4, 1.75)) S.pane(u, 4.2, .95, 1.7, .05, K.pick(.3)); }
  /* monitors, ventilators, lift house */
  for (const n of [-2.3, 1.5]) { G.block(13.6, .7, 1.5, cx - .6, H, z + n, shade(C, .86), { top: null }); for (const e of [1, -1]) { const q = [[cx - 7.4, H + .7, z + n + e * .82], [cx + 6.2, H + .7, z + n + e * .82], [cx + 6.2, H + 1.25, z + n], [cx - 7.4, H + 1.25, z + n]]; G.poly(e > 0 ? q : q.reverse(), n > 0 ? SKY : DIM); } for (const u of row(9, 1.6)) G.block(.09, .1, 1.7, cx - .6 + u, H + .92, z + n, DK); }
  for (const u of row(5, 3.2)) G.cyl(.3, .7, cx + u, H + .35, z - .4, 0x7f8480, { seg: 7 }); K.hut(G, cx + 7.4, H, z - .4, 1.9, 2.4, 2.0, C);
  /* offices with the barred front door */
  const ax = cx - W / 2 - 1.2, A = ring(2.4, 7.6, ax, z); G.prism(A, .1, 5.0, shade(C, 1.04), { top: null }); K.roof(G, A, 4.6, .5, C, shade(C, 1.08), TAR); { const S = G.sub(ax - 1.2, 0, z, -HP); S.pane(0, .15, 1.2, 2.2, .06, LIT); S.trim(2.0, .3, .3, 0, 2.5, shade(C, 1.08)); for (const u of [-2.6, 2.6]) for (const y of [.9, 3.0]) S.pane(u, y, 1.0, 1.2, .05, K.pick(.5)); S.pane(0, 3.0, 1.0, 1.2, .05, LIT); const F = G.sub(ax, 0, z + 3.8); for (const y of [.9, 3.0]) F.pane(0, y, 1.1, 1.2, .05, K.pick(.5)); }
  /* lighthouse */
  const L = G.sub(10.2, 0, .6), LC = 0xb4b0a2; surf(LC, 'plaster'); L.block(2.9, 1.5, 2.9, 0, .1, 0, LC); L.prism(ngon(1.05, 8), 1.6, 11.6, LC, { to: ngon(.78, 8), top: null }); for (const [k, y] of [[0, 3.2], [2, 5.6], [0, 8.0], [6, 9.8]]) L.sub(0, 0, 0, k * TAU / 8).pane(0, y, .3, .6, 1.0 - y * .02, LIT); L.sub(0, 0, 1.45).pane(0, .15, .7, 1.25, .04, 0x5a4a3c);
  L.prism(ngon(1.35, 8), 11.6, 11.8, LC, { top: DK }); for (const y of [12.15, 12.5]) L.prism(ngon(1.3, 8), y, y + .05, IRON, { top: null }); L.prism(ngon(.62, 8), 11.8, 12.3, IRON, { top: null }); L.prism(ngon(.58, 8), 12.3, 13.2, [0xffe8b8, 0, 0, 0, .95, .4], { top: null }); for (const [u, n] of ngon(.62, 8)) pole(L, .04, .9, u, 12.3, n, IRON, 3); spin(L, [[.78, 13.2], [.5, 13.6], [.08, 13.9]], 0, 0, 8, IRON); L.rod([0, 13.8, 0], [0, 14.7, 0], .03, IRON);
  /* roofless walls of the warden's house beside it */
  for (const [u, n, w, d, h] of [[10.6, -3.9, 4.0, .3, 2.6], [8.8, -2.8, .3, 2.5, 3.2], [12.4, -2.6, .3, 2.9, 1.9]]) G.block(w, h, d, u, .1, n, 0x8f8874); for (const u of [9.9, 11.4]) G.sub(0, 0, -3.75).pane(u, .8, .7, 1.1, .02, 0x4c4a42);
}
/* Palace of Fine Arts: an open rotunda of eight arches under a rose dome, columns at the corners */
function palace(K) {
  const { G } = K, C = OCHRE, LT = 0xb39a78, r = 4.9, oc = q => ngon(q, 8), O = oc(r), I = oc(r - .9), sp = 4.3, top = 6.8; surf(LT, 'concrete'); G.prism(ngon(6.9, 16), -.8, .3, 0x8a8172, { top: 0x978d7c }); G.prism(ngon(5.9, 16), .3, .5, 0x8a8172, { top: 0x9c927f });
  sides(G, O).forEach(({ F, L }) => {
    const a = 1.22, A = Array.from({ length: 7 }, (_, i) => { const t = Math.PI * (1 - i / 6); return [Math.cos(t) * a, sp + Math.sin(t) * a]; }), q = [];
    for (const [n, inn] of [[0, 0], [-.85, 1]]) { const f = p => (inn ? p.reverse() : p), e = L / 2 - (inn ? .36 : 0); q.push(f([[-e, .5, n], [-a, .5, n], [-a, top, n], [-e, top, n]]), f([[a, .5, n], [e, .5, n], [e, top, n], [a, top, n]])); for (let i = 0; i < 6; i++) q.push(f([[A[i][0], A[i][1], n], [A[i + 1][0], A[i + 1][1], n], [A[i + 1][0], top, n], [A[i][0], top, n]])); }
    q.push([[-a, .5, 0], [-a, .5, -.85], [-a, sp, -.85], [-a, sp, 0]], [[a, .5, -.85], [a, .5, 0], [a, sp, 0], [a, sp, -.85]]); F.polys(q, C);
    F.trim(L - .5, .2, .14, 0, sp + 1.45, LT); F.pane(0, 5.95, L - .9, .6, .05, FRIEZE);
  });
  /* columns standing free in pairs at each corner, each pair under a break in the cornice */
  for (let i = 0; i < 8; i++) { const F = G.sub(0, 0, 0, (i + .5) * TAU / 8); F.block(1.7, .6, .8, 0, .4, r + .35, LT); for (const u of [-.5, .5]) { pole(F, .27, 4.9, u, 1.0, r + .38, ROSE, 7); F.block(.62, .42, .62, u, 5.85, r + .38, LT); } F.block(1.8, .55, .95, 0, 6.27, r + .3, LT); F.block(.5, .8, .5, 0, 7.6, r + .1, FRIEZE); F.block(.2, .16, .2, 0, .5, r - 1.3, LAMP); }
  G.prism(oc(r + .35), top, top + .45, LT, { top: LT }); G.prism(oc(r - .2), top + .45, 8.4, C, { top: null }); sides(G, oc(r - .2)).forEach(({ F, L }) => { F.pane(0, 7.45, L - .8, .75, .05, FRIEZE); }); G.prism(oc(r + .05), 8.4, 8.7, LT, { top: LT });
  spin(G, [[4.4, 8.7], [4.4, 9.2], [4.15, 10.0], [3.5, 10.9], [2.5, 11.6], [1.3, 12.0], [.1, 12.15]], 0, 0, 16, ROSE); G.prism(ngon(4.5, 16), 9.05, 9.25, LT, { top: null }); spin(G, [[.5, 12.05], [.42, 12.4], [.1, 12.9]], 0, 0, 8, LT);
  /* warm light from under the dome */
  G.prism(ngon(1.5, 8), .5, .62, GLOW); for (let i = 0; i < 8; i++) { const F = G.sub(0, 0, 0, i * TAU / 8); F.poly([[.6, .66, 3.2], [-.6, .66, 3.2], [-.45, .66, 2.5], [.45, .66, 2.5]].reverse(), GLOW); }
}
/* Sutro Tower: three braced legs pinched at the waist, three masts, red and white bands, aviation lamps */
function sutro(K) {
  const { G } = K, RW = [0x9c4030, 0xb8b4aa], lv = [[.3, 4.5], [6.2, 3.35], [12.4, 2.35], [17.8, 2.0], [24.2, 3.3]], at_ = (k, y) => { let i = 1; while (i < lv.length - 1 && y > lv[i][0]) i++; const [y0, r0] = lv[i - 1], [y1, r1] = lv[i], r = r0 + (r1 - r0) * (y - y0) / (y1 - y0), a = k * TAU / 3 + Math.PI / 3; return [Math.sin(a) * r, y, Math.cos(a) * r]; };
  G.prism(ngon(4.9, 9), -.8, .3, 0x7d796f, { top: 0x837e73 }); G.block(2.6, 1.7, 2.0, 0, .3, 0, 0x8d8f8a, { top: TAR }); G.sub(0, 0, 1.0).pane(-.6, .5, .7, 1.3, .03, LIT);
  for (let k = 0; k < 3; k++) {
    const m = (k + 1) % 3; G.block(1.1, .7, 1.1, at_(k, .3)[0], .3, at_(k, .3)[2], PIER);
    /* each leg in coloured lengths, as three tubes with ties */
    const ys = [.8, 3.4, 6.2, 9.3, 12.4, 15.1, 17.8, 21, 24.2]; for (let j = 1; j < ys.length; j++) { const p = at_(k, ys[j - 1]), q = at_(k, ys[j]), c = RW[j & 1]; for (const [ex, ez] of [[-.2, -.12], [.2, -.12], [0, .24]]) beam(G, [p[0] + ex, p[1], p[2] + ez], [q[0] + ex, q[1], q[2] + ez], .13, c); beam(G, [p[0] - .2, p[1], p[2] - .12], [q[0] + .2, q[1], q[2] - .12], .06, c); beam(G, [p[0] + .2, p[1], p[2] - .12], [q[0], q[1], q[2] + .24], .06, c); }
    /* level trusses and the diagonals between them */
    for (let i = 1; i < lv.length; i++) { const y = lv[i][0], p = at_(k, y), q = at_(m, y), c = RW[i & 1], h = i === 4 ? 1.0 : .7; beam(G, p, q, .16, c); beam(G, [p[0], y - h, p[2]], [q[0], y - h, q[2]], .13, c); const n = 5; for (let j = 0; j < n; j++) { const t = (j + (j & 1 ? 0 : 1)) / n, u = (j + (j & 1 ? 1 : 0)) / n, L = (t0, dy) => [p[0] + (q[0] - p[0]) * t0, y - dy, p[2] + (q[2] - p[2]) * t0]; beam(G, L(u, h), L(t, 0), .07, c); } }
    for (let i = 1; i < lv.length; i++) { const a = at_(k, lv[i - 1][0] + .4), c = at_(m, lv[i][0] - .7), d = at_(m, lv[i - 1][0] + .4), e = at_(k, lv[i][0] - .7); G.rod(a, c, .035, 0x8d8a82, { seg: 3 }); G.rod(d, e, .035, 0x8d8a82, { seg: 3 }); }
    /* masts */
    const p = at_(k, 24.2); for (const [a, c, w, col] of [[24.2, 26.6, .5, RW[0]], [26.6, 28.8, .4, RW[1]], [28.8, 30.8, .3, RW[0]], [30.8, 32.0, .12, RW[1]]]) beam(G, [p[0], a, p[2]], [p[0], c, p[2]], w, col); for (const y of [25.6, 27.6, 29.6]) G.prism(ngon(.42, 6, p[0], p[2]), y, y + .5, 0xaaa79d, { top: 0xaaa79d });
    G.block(.26, .28, .26, p[0], 32.0, p[2], RED); G.block(.3, .3, .3, p[0] * 1.06, 24.3, p[2] * 1.06, RED); const w = at_(k, 12.4), l = at_(k, 6.2); G.block(.24, .26, .24, w[0] * 1.14, 12.4, w[2] * 1.14, RED); G.block(.24, .26, .24, l[0] * 1.1, 6.2, l[2] * 1.1, RED);
  }
}

/* ---------- bridge towers: the deck runs along x through an 11 m opening, water at y = 0 ---------- */
/* Golden Gate: legs stepping in at each of four fluted struts, on a concrete pier with its fender ring */
function ggTower() {
  const b = new MB(0x3a3a3a, .02), K = kit(b, 0, 81), { G } = K, C = ORANGE, D = shade(C, .8), LT = shade(C, 1.1), Z = 6.9, st = [[1.6, 8.6, 2.6, 3.5], [8.6, 15.4, 2.4, 3.1], [15.4, 21.6, 2.2, 2.75], [21.6, 27.2, 2.0, 2.4], [27.2, 29.4, 1.8, 2.1]];
  /* pier */
  const ov = (a, c) => Array.from({ length: 16 }, (_, i) => { const t = (i - .5) * TAU / 16; return [Math.sin(t) * a, Math.cos(t) * c]; }); G.prism(ov(5.1, 11.9), -6, -.3, PIER, { top: null }); G.prism(ov(5.1, 11.9), -.3, .9, PIER, { to: ov(4.1, 10.9), top: shade(PIER, .9) }); for (const g of [-1, 1]) G.prism(ring(4.7, 3.9, 0, g * Z), .9, 1.6, PIER, { to: ring(3.7, 3.4, 0, g * Z) });
  for (const g of [-1, 1]) for (const [y0, y1, w, d] of st) {
    const o = cut(d, w, .32), L = G.sub(0, 0, g * Z); L.prism(o, y0, y1, C, { top: LT }); L.prism(grow(o, .1), y1 - .35, y1 - .12, LT, { top: LT });
    /* cells: raised ribs up every face */
    sides(L, ring(d, w)).forEach(({ F, L: l }) => { const m = l > 2.3 ? 3 : 2; for (const u of row(m, (l - .7) / (m - 1 || 1))) F.trim(.26, y1 - y0 - .4, .09, u, y0, LT); for (const u of row(m - 1, (l - .7) / (m - 1 || 1))) F.pane(u, y0 + .3, .3, y1 - y0 - 1.1, .02, D); });
  }
  /* struts: fluted panel, stepped brackets below, warm light on them */
  for (const [y, h, w, d] of [[7.5, 2.1, 2.4, 2.6], [14.2, 1.9, 2.2, 2.35], [20.5, 1.8, 2.0, 2.1], [26.2, 1.8, 1.8, 1.8]]) {
    const s = 2 * (Z - w / 2) + .1; for (const g of [0, 1]) { const F = G.sub(0, 0, 0, g ? -HP : HP).sub(0, 0, d / 2 - .25); F.trim(s, h, .06, 0, y, C, { n: -.06 }); for (const u of row(9, s / 9.6)) F.trim(.42, h - .5, .12, u, y + .25, u ? C : LT); F.trim(s, .24, .2, 0, y + h - .1, LT); F.trim(s, .2, .16, 0, y - .1, LT); for (const e of [-1, 1]) for (const [q, k] of [[.55, 1.5], [1.15, .85], [1.7, .4]]) F.trim(.62, k, .14, e * (s / 2 - q + .28), y - k, C); F.pane(0, y + h - .02, s - 1, .13, .22, LAMP); }
    G.block(d - .5, .1, s, 0, y + h, 0, LT); G.polys([[[d / 2 - .25, y, -s / 2], [d / 2 - .25, y, s / 2], [-d / 2 + .25, y, s / 2], [-d / 2 + .25, y, -s / 2]]], D);
  }
  /* saddles and lamps */
  for (const g of [-1, 1]) { G.prism(ring(2.6, 1.1, 0, g * Z), 29.4, 30, D, { to: ring(1.2, .8, 0, g * Z) }); G.block(.36, .42, .36, 0, 30, g * Z, RED); for (const e of [-1, 1]) { const S = G.sub(e * 2.9, .92, g * Z, e > 0 ? -HP : HP); S.poly([[-.4, .05, .3], [.4, .05, .3], [.4, .45, .05], [-.4, .45, .05]], FLOOD); } }
  return b.build();
}
/* Bay Bridge: plain grey legs joined by crossed bracing */
function bayTower() {
  const b = new MB(0x3a3a3a, .02), K = kit(b, 0, 82), { G } = K, C = GREY, D = shade(C, .78), LT = shade(C, 1.1), H = 25.4, zc = y => 6.55 - .35 * y / H, lv = [7.4, 13.4, 19.2, 24.6];
  G.prism(ring(6.8, 18), -6, -.3, PIER, { top: null }); G.prism(ring(6.8, 18), -.3, .5, PIER, { to: ring(6, 17.2), top: shade(PIER, .9) }); G.prism(ring(4.8, 16.6), .5, 1.3, PIER, { to: ring(4, 15.8) });
  for (const g of [-1, 1]) {
    const o = (y, k = 1) => ring(2.2 * k, 1.5 * k, 0, g * zc(y)); G.prism(o(1.3), 1.3, H, C, { to: o(H, .84), top: LT }); for (const y of [4.4, ...lv]) G.prism(grow(o(y, 1 - .16 * y / H), .1), y - .2, y + .2, LT, { top: LT });
    for (const e of [-1, 1]) { G.polys([e > 0 ? [[1.13, 1.4, g * zc(0) + .45], [1.13, 1.4, g * zc(0) - .45], [.96, H - .3, g * zc(H) - .36], [.96, H - .3, g * zc(H) + .36]] : [[-1.13, 1.4, g * zc(0) - .45], [-1.13, 1.4, g * zc(0) + .45], [-.96, H - .3, g * zc(H) + .36], [-.96, H - .3, g * zc(H) - .36]]], D); }
    G.prism(ring(2.5, 1.0, 0, g * zc(H)), H, 26, D, { to: ring(1.3, .8, 0, g * zc(H)) }); G.block(.34, .4, .34, 0, 26, g * zc(H), RED); G.block(.24, .26, .24, 1.2, 13.6, g * zc(13), RED);
    for (const e of [-1, 1]) { const S = G.sub(e * 2.7, .52, g * 6.6, e > 0 ? -HP : HP); S.poly([[-.35, .05, .3], [.35, .05, .3], [.35, .4, .05], [-.35, .4, .05]], FLOOD); }
  }
  for (const x of [-.72, .72]) {
    for (const y of lv) { beam(G, [x, y, -zc(y) + .4], [x, y, zc(y) - .4], [.34, .6], C); }
    for (let i = 1; i < lv.length; i++) { const a = lv[i - 1] + .3, c = lv[i] - .3; for (const s of [-1, 1]) beam(G, [x + s * .03, a, -s * (zc(a) - .6)], [x + s * .03, c, s * (zc(c) - .6)], [.3, .34], C); G.block(.5, .9, .9, x, (a + c) / 2 - .45, 0, LT); }
  }
  for (const y of lv) for (const z of row(4, 2.6)) G.block(1.3, .1, .14, 0, y + .1, z, D); for (const z of row(3, 3.4)) G.block(.3, .12, .3, 0, 7.0, z, LAMP);
  return b.build();
}
export const CITY_PROPS = { gg_tower: ggTower, bay_tower: bayTower };

const CITY = { terrace: [18, 10, terrace], flats: [12, 11, flats], high1: [14, 12, high1], high2: [12, 12, high2], high3: [16, 12, high3],
  pyramid: [14, 14, pyramid], ferry: [26, 9, ferry], cityhall: [20, 14, cityhall], coit: [7, 7, coit], cellhouse: [26, 11, cellhouse], palace: [14, 14, palace], sutro: [10, 10, sutro] };
/* foundations: the wall below the ground floor that shows where a street drops away */
const FOOT = { terrace: ring(17.6, 6.4, 0, -.67), flats: ring(11.2, 8.25, 0, -.2), high1: ring(12.5, 10.2), high2: cut(10, 10, 2.9), high3: ring(14.6, 10.4), pyramid: cut(13.3, 13.3, 1.4), ferry: ring(25.7, 8.7), cityhall: ring(19.7, 13.5), coit: cut(6.7, 6.7, 1.2), cellhouse: ring(25.7, 10.7), palace: ngon(6.8, 16), sutro: ngon(4.8, 9) };
const made = new Map();
export const isCity = type => type in CITY || type in ALPINE || type in PANAMA;
export function cityModel(type, seed) {
  const v = seed % 4, k = type + v; let m = made.get(k); if (m) return m;
  const b = new MB(0x3a3a3a, 2.2), [, , fn] = CITY[type] || ALPINE[type] || PANAMA[type], K = kit(b, v, type.length * 31 + type.charCodeAt(0)); fn(K, v); K.G.prism(FOOT[type] || panamaFoot(type) || alpineFoot(type), -2.4, .02, 0x7a756b, { top: null });
  m = b.build(); m.meta.h = 5; made.set(k, m); return m;
}

/* ---------- places troops can take: 't' is painted in the owner's colour ---------- */
const TEAM = ['t', { surf: false }], BARE = 0x8b9190, WHITE = 0xb9bcb6, SAFE = 0xb8902f, PLAZA = 0x9a9488, PLAZA2 = 0x7d776c, BRZ = 0x7c5a34, STONE2 = 0x6d6960;
surf([PLAZA, PLAZA2, STONE2], 'concrete'); surf(WHITE, 'steel');
const FLOOD = [0xfff0d0, 0, 0, 0, .95, .4], CORR = [0x8c3d2c, 0x2f5878, 0x3f6a50, 0xa8842f, 0x74797c, 0xa39f92, 0x63352a, 0x2b4660];
/* shipping container, long side along u, standing on y */
function box20(F, u, y, n, col, L = 4.9) {
  const W = 1.95, H = 2.0, d = shade(col, .62); F.block(L, H, W, u, y, n, col, { surf: 'corrugated', metal: .3, rough: .6 });
  for (const e of [-1, 1]) for (const g of [-1, 1]) F.block(.14, H + .04, .14, u + e * (L / 2 - .05), y, n + g * (W / 2 - .05), d); const E = F.sub(u + L / 2, y, n, HP); E.pane(0, .12, W - .3, H - .24, .02, shade(col, .86)); for (const q of [-.5, -.18, .18, .5]) E.pane(q, .1, .05, H - .2, .05, 0x8f9496);
}
/* square girder between two points of a frame, t thick (or [across, deep]) */
function beam(F, p, q, t, col, o) {
  const [a, c] = Array.isArray(t) ? t : [t, t], d = q.map((v, i) => v - p[i]), L = Math.hypot(...d), z = d.map(v => v / L), up = Math.abs(z[1]) > .95 ? [0, 0, 1] : [0, 1, 0];
  const cr = (m, n) => [m[1] * n[2] - m[2] * n[1], m[2] * n[0] - m[0] * n[2], m[0] * n[1] - m[1] * n[0]], nm = m => { const l = Math.hypot(...m); return m.map(v => v / l); }, x = nm(cr(up, z)), y = cr(z, x);
  const C = k => [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([i, j]) => k.map((v, m) => v + x[m] * i * a / 2 + y[m] * j * c / 2)), A = C(p), B = C(q);
  F.polys([...A.map((v, i) => { const j = (i + 1) % 4; return [v, A[j], B[j], B[i]]; }), [B[0], B[1], B[2], B[3]], [A[3], A[2], A[1], A[0]]], col, o);
}
/* lamps on a mast */
function mast(F, u, y, n, h, k = 4) { F.rod([u, y, n], [u, y + h, n], .08, 0x7c8388, { seg: 5 }); F.block(.36 * k, .1, .5, u, y + h, n, IRON); for (const q of row(k, .36)) for (const g of [-1, 1]) F.poly(g > 0 ? [[u + q - .13, y + h - .16, n + .34], [u + q + .13, y + h - .16, n + .34], [u + q + .13, y + h + .1, n + .42], [u + q - .13, y + h + .1, n + .42]] : [[u + q + .13, y + h - .16, n - .34], [u + q - .13, y + h - .16, n - .34], [u + q - .13, y + h + .1, n - .42], [u + q + .13, y + h + .1, n - .42]], FLOOD); }

/* container terminal: a ship-to-shore crane with its boom out over the water (+z), stacks and an office behind it */
function port(b) {
  const K = kit(b, 0, 71), { G } = K, T = .36, C = WHITE, X = 2.35, Zf = 4.5, Zb = -.9, top = 9.0;
  G.block(11.9, .9, 11.9, 0, T - .9, 0, PLAZA); G.trim(11.9, .3, .16, 0, T - .3, 0x4a4540, { n: 5.95 }); for (const u of row(6, 2.1)) { G.cyl(.22, .7, u, T - .62, 6.05, 0x232425, { seg: 7 }); G.cyl(.14, .34, u + .9, T, 5.55, 0x2c2f31, { seg: 6, rt: 1.3 }); }
  for (const z of [Zb, Zf]) { G.poly([[-5.9, T + .02, z + .14], [5.9, T + .02, z + .14], [5.9, T + .02, z - .14], [-5.9, T + .02, z - .14]], 0x3b3d3f); } G.poly([[-5.9, T + .015, 5.3], [5.9, T + .015, 5.3], [5.9, T + .015, 5.12], [-5.9, T + .015, 5.12]], SAFE);
  /* portal: bogies, sill beams, legs, ties */
  for (const s of [-1, 1]) {
    for (const z of [Zb, Zf]) { G.block(1.5, .5, .5, s * X, T + .08, z, 0x44494c); for (const q of [-.45, .45]) G.cyl(.2, .56, s * X + q, T + .02, z, 0x232527, { seg: 7, rx: HP }); beam(G, [s * X, T + .5, z], [s * X * .92, top, z], .46, C); }
    beam(G, [s * X, T + .72, Zb], [s * X, T + .72, Zf], .42, C); beam(G, [s * X * .96, 4.6, Zb], [s * X * .96, 4.6, Zf], .34, C); beam(G, [s * X * .96, 4.7, Zf], [s * X * .92, top - .2, Zb + .3], .22, C); beam(G, [s * X * .92, top, Zb - 2.4], [s * X * .92, top, Zf + .3], .4, C);
    /* back stay frame up to the apex */
    beam(G, [s * X * .92, top, Zf], [s * .5, 13.1, Zf - .9], .3, C); beam(G, [s * X * .92, top, Zb], [s * .5, 13.1, Zf - .9], .2, C);
  }
  for (const z of [Zb, Zf]) { beam(G, [-X * .96, 4.6, z], [X * .96, 4.6, z], .34, C); beam(G, [-X * .92, top, z], [X * .92, top, z], .4, C); } beam(G, [-.5, 13.1, Zf - .9], [.5, 13.1, Zf - .9], .3, C);
  /* boom: two girders with ties, stays, walkway lamps */
  const z0 = Zb - 2.6, z1 = 13.4, by = top - .55;
  for (const s of [-1, 1]) { const g = G.sub(s * .78, 0, 0); g.block(.3, .72, z1 - z0, 0, by, (z0 + z1) / 2, C); held(b, 'side', () => g.block(.36, .26, z1 - z0 - .3, 0, by + .48, (z0 + z1) / 2, ...TEAM)); beam(G, [s * .5, 13.1, Zf - .9], [s * .78, by + .7, 11.6], .1, 0x8f9698); beam(G, [s * .5, 13.1, Zf - .9], [s * .78, by + .7, 7.6], .1, 0x8f9698); beam(G, [s * .5, 13.1, Zf - .9], [s * .78, by + .7, z0 + .5], .1, 0x8f9698); G.sub(s * 1.0, 0, 0).polys([[[-.18, by + .3, z1 - .4], [.18, by + .3, z1 - .4], [.18, by + .3, z0], [-.18, by + .3, z0]]], 0x6c7376); }
  for (let i = 0; i < 8; i++) { const z = z0 + .3 + (z1 - z0 - .6) * i / 7; G.block(1.5, .16, .16, 0, by + .1, z, C); if (i > 2) G.block(.34, .1, .2, 0, by - .06, z, FLOOD); }
  G.block(2.5, 1.5, 2.3, 0, top + .1, Zb - 1.1, BARE); G.pane(0, top + .5, 1.6, .7, Zb + .08, 0x3d4347); G.block(2.62, .12, 2.42, 0, top + 1.6, Zb - 1.1, C); held(b, 'side', () => { for (const s of [-1, 1]) G.block(.34, .06, 2.44, s * 1.16, top + 1.7, Zb - 1.1, ...TEAM); }); K.beacon(G, 0, 13.2, Zf - .9, .7); K.beacon(G, 0, by + .7, z1 - .3, .3);
  /* trolley with the driver's cab, and a box on the spreader */
  const zt = 8.6; G.block(1.9, .26, 1.5, 0, by - .24, zt, 0x4a4f52); G.block(.9, 1.0, 1.0, -.95, by - 1.3, zt - .9, SAFE); G.sub(-.95, by - 1.3, zt - .9).pane(0, .3, .76, .6, .52, LIT); G.block(1.5, .2, 2.1, 0, 5.2, zt, SAFE); for (const e of [-1, 1]) for (const g of [-1, 1]) G.rod([e * .6, 5.4, zt + g * .9], [e * .5, by - .2, zt + g * .5], .025, 0x202224, { seg: 3 }); box20(G.sub(0, 0, zt, HP), 0, 3.18, 0, CORR[1]);
  /* stairs up the leg */
  for (let i = 0; i < 4; i++) { const y = T + .7 + i * 2.05, a = i & 1; G.block(.7, .08, .7, X + .62, y + 2.05, a ? Zb + .5 : Zb + 2.3, 0x767d80); beam(G, [X + .62, y, a ? Zb + 2.2 : Zb + .6], [X + .62, y + 2.05, a ? Zb + .6 : Zb + 2.2], .09, 0x767d80); }
  /* stacks */
  const S = [[-3.35, -4.9, [0, 3, 1]], [-3.35, -2.85, [5, 2, 6]], [3.2, -4.85, [4]], [3.3, -2.6, [7]]]; for (const [u, n, l] of S) l.forEach((c, j) => box20(G, u + (j ? K.R.range(-.08, .08) : 0), T + j * 2.04, n, CORR[c]));
  /* office on the last box, reached by a stair */
  const O = G.sub(3.1, T + 2.04, -4.75); O.block(5.2, 2.4, 2.1, 0, 0, 0, 0xa7a79f, { top: 0x6d7072 }); O.block(5.4, .34, 2.3, 0, 2.12, 0, STONE2); held(b, 'side', () => { for (const s of [-1, 1]) O.block(5.44, .3, .26, 0, 2.2, s * 1.05, ...TEAM); }); for (const u of row(4, 1.25)) O.pane(u, .7, 1.0, 1.0, 1.08, Math.abs(u) < 1 ? LIT : K.pick(.5)); O.pane(2.35, .05, .44, 1.8, 1.08, 0x4d5357); K.hvac(O, -1.4, 2.36, 0, .8); O.trim(5.4, .1, .7, 0, -.1, 0x767d80, { n: 1.05 }); O.pane(0, .75, 5.4, .06, 1.75, SAFE); { const E = O.sub(2.6, 0, 0, HP); E.pane(0, .8, 1.4, .95, .04, LIT); }
  mast(G, 5.4, T, .6, 7.4); mast(G, -5.5, T, .6, 7.4); for (const [u, z] of [[4.4, 2.2], [5.1, 3.0]]) G.block(.9, .5, .9, u, T, z, 0x6f5a3c);
  flagmast(b, 4.4, T, 4.6, 7.8, 3.4); crew(b, T, [4.9, 1.45, 2.8], [-4.3, -1.2, .9]); b.meta.h = 9;
}
/* memorial plaza: a tall flag that can be seen from across the bay, a bronze plaque on a curved wall, floodlights */
function landmark(b) {
  const K = kit(b, 0, 72), { G } = K, T = .3, oct = r => Array.from({ length: 12 }, (_, i) => { const a = (i - .5) * TAU / 12; return [Math.sin(a) * r, Math.cos(a) * r]; });
  G.prism(cut(6.9, 6.9, .9), -.8, T, PLAZA2, { top: PLAZA }); held(b, 'side', () => G.lid(oct(2.95), T + .015, 't', { surf: false })); G.lid(oct(2.55), T + .02, PLAZA2); G.lid(oct(2.3), T + .03, PLAZA); for (let i = 0; i < 6; i++) { const S = G.sub(0, 0, 0, i * TAU / 6); S.poly([[-.12, T + .04, 2.3], [.12, T + .04, 2.3], [.05, T + .04, .8], [-.05, T + .04, .8]], PLAZA2); }
  G.prism(oct(1.05), T, T + .3, STONE2); G.prism(oct(.72), T + .3, T + .62, PLAZA2);
  /* wall round the back, plaque in the middle, colour on its ends */
  const n = 7, a0 = -1.15, W = Array.from({ length: n + 1 }, (_, i) => { const a = Math.PI + a0 + 2 * -a0 * i / n; return [Math.sin(a) * 3.0, Math.cos(a) * 3.0]; });
  for (let i = 0; i < n; i++) { const p = W[i + 1], q = W[i], du = q[0] - p[0], dn = q[1] - p[1], F = G.sub((p[0] + q[0]) / 2, T, (p[1] + q[1]) / 2, Math.atan2(-dn, du)), L = Math.hypot(du, dn) + .06, inn = F.P(0, 0, 1)[0] * F.P(0, 0, 0)[0] + F.P(0, 0, 1)[2] * F.P(0, 0, 0)[2] < 9 ? 1 : -1, H = 1.5 + .5 * Math.sin((i + .5) / n * Math.PI), Q = inn > 0 ? F : F.sub(0, 0, 0, Math.PI);
    Q.block(L, H, .4, 0, 0, 0, STONE2); Q.block(L + .04, .12, .56, 0, H, 0, PLAZA); if (i === 0 || i === n - 1) held(b, 'side', () => Q.pane(0, .3, L - .3, H - .5, .22, 't', { surf: false })); else { Q.pane(0, .42, L - .26, H - .8, .23, BRZ, { metal: .7, rough: .4 }); for (let j = 0; j < 3; j++) Q.pane(0, .56 + j * .2, L - .5, .06, .25, 0xa98a5a, { metal: .6 }); Q.block(.5, .1, .16, 0, 0, .52, IRON); Q.pane(0, .02, .4, .1, .61, FLOOD); } }
  /* banners either side of the wall, lit from the ground */
  for (const e of [-1, 1]) { const S = G.sub(e * 3.05, T, -.55, -e * .5); S.rod([0, 0, 0], [0, 4.3, 0], .06, STEEL, { seg: 5 }); S.rod([0, 4.15, 0], [e * -.95, 4.15, 0], .035, STEEL, { seg: 4 }); const q = [[-e * .5 - .42, 1.7, .02], [-e * .5 + .42, 1.7, .02], [-e * .5 + .42, 4.1, .02], [-e * .5 - .42, 4.1, .02]]; held(b, 'side', () => S.polys([q, [...q].reverse().map(([a, c]) => [a, c, -.02])], ...TEAM)); S.block(.3, .14, .22, -e * .5, 0, .7, IRON); S.lid([[-e * .5 - .12, .62], [-e * .5 - .12, .8], [-e * .5 + .12, .8], [-e * .5 + .12, .62]], .15, FLOOD); }
  /* floodlights at the corners, benches, coin telescopes */
  for (const e of [-1, 1]) for (const g of [-1, 1]) { const a = Math.atan2(-e, -g), S = G.sub(e * 2.75, T, g * 2.75, a); S.block(.5, .28, .4, 0, 0, 0, IRON); S.poly([[-.2, .3, .16], [.2, .3, .16], [.2, .58, -.02], [-.2, .58, -.02]], FLOOD); }
  for (const e of [-1, 1]) { const S = G.sub(e * 2.75, T, .5, e * HP); S.block(1.5, .12, .42, 0, .36, 0, 0x6f5a42); for (const u of [-.55, .55]) S.block(.12, .36, .36, u, 0, 0, STONE2); G.cyl(.05, 1.0, e * 1.5, T + .5, 3.0, 0x5b6468, { seg: 5 }); G.cyl(.16, .5, e * 1.5, T + 1.12, 3.0, 0x46606c, { seg: 7, rx: HP - .15 }); }
  flagmast(b, 0, T + .6, 0, 10.8, 4.6); b.meta.h = 5;
}
/* data center: a blank hall with a lit stair corner, chillers on the roof, a generator, a fence */
function datacenter(b) {
  const K = kit(b, 0, 73), { G } = K, T = .2, WALL = 0x8f9490, RIB = 0x7b807d; surf([WALL, RIB], 'corrugated'); G.prism(ring(6.96, 6.96), -.8, T, PLAZA2, { top: 0x807c73 });
  const o = ring(5.6, 3.9, -.35, -1.1), H = 3.5; G.prism(o, T, H, WALL, { top: null }); K.roof(G, o, H - .35, .5, WALL, STONE2, TAR, .34);
  sides(G, o).forEach(({ F, L }, i) => { held(b, 'side', () => { F.pane(0, H - .55, L + .1, .5, .05, 't', { surf: false }); F.poly([[-L / 2, H + .165, .05], [L / 2, H + .165, .05], [L / 2 - .34, H + .165, -.3], [-L / 2 + .34, H + .165, -.3]], 't', { surf: false }); }); F.pane(0, T, L, .5, .04, STONE2); for (const u of row(Math.round(L / .9), .9)) F.pane(u + .45 > L / 2 ? u : u + .45, T + .5, .1, 1.5, .05, RIB); });
  const F = G.sub(-.35, 0, .85); F.pane(2.0, T, 1.25, 2.4, .07, LIT); F.pane(2.0, T, .06, 2.4, .09, IRON); F.trim(1.6, .14, .5, 2.0, T + 2.42, IRON); F.pane(-.4, T, 1.5, 1.7, .07, 0x5d6467); for (const y of [.4, .8, 1.2]) F.pane(-.4, T + y, 1.5, .05, .08, 0x474d50); F.pane(-2.3, 1.2, .12, 1.3, .08, [0x7fc4ff, 0, 0, 0, .8, .4]); for (const u of [-1.6, .9]) F.pane(u, T + 2.1, .26, .14, .09, LAMP);
  /* chillers: a box on feet, two fans each */
  for (const u of [-2.3, -.85, .6]) { G.block(1.15, .95, 2.5, u, H - .15, -1.15, 0x8a9093, { metal: .3 }); G.block(.96, .05, .4, u, H + .8, -1.15, STEEL); G.pane(u, H + .1, .9, .5, .11, STEEL); for (const z of [-1.75, -.55]) { G.cyl(.43, .1, u, H + .8, z, 0x3a3f42, { seg: 10 }); G.cyl(.12, .14, u, H + .82, z, 0x7d8487, { seg: 6 }); } G.sub(u, 0, .1).pane(0, H + .05, .95, .6, .02, 0x4b5154); } G.rod([-2.6, H + .1, -2.7], [1.9, H + .1, -2.7], .08, 0xa0a5a7, { seg: 5 }); K.hut(G, 1.85, H - .35, -1.7, .9, 1.4, 1.5, WALL);
  /* generator, fuel tank, transformer */
  G.block(1.1, .9, 2.3, 2.75, T, -1.7, 0x6b7568, { top: 0x6b7568 }); G.block(1.14, .06, 2.0, 2.75, T + .9, -1.75, STEEL); G.cyl(.1, 1.1, 2.75, T + .9, -2.4, IRON, { seg: 6 }); G.block(.8, .5, .04, 2.75, T + .2, -.54, IRON); G.cyl(.36, 1.2, 2.7, T + .5, .35, 0xa3a69f, { seg: 9, rx: HP }); G.block(1.1, .9, .8, -2.5, T, 1.9, 0x647064); for (const u of [-2.8, -2.5, -2.2]) G.cyl(.06, .3, u, T + .9, 1.9, 0x9a5a3c, { seg: 5 });
  /* fence with a gate in front */
  const R = 3.38, posts = []; for (const [ax, az, cx, cz] of [[-R, R, -.9, R], [.9, R, R, R], [R, R, R, -R], [R, -R, -R, -R], [-R, -R, -R, R]]) { const L = Math.hypot(cx - ax, cz - az), m = Math.max(1, Math.round(L / 1.7)); for (let i = 0; i <= m; i++) posts.push([ax + (cx - ax) * i / m, az + (cz - az) * i / m]); for (const y of [.75, 1.55]) G.rod([ax, T + y, az], [cx, T + y, cz], .03, 0x80878a, { seg: 3 }); } for (const [x, z] of posts) G.block(.08, 1.7, .08, x, T, z, 0x80878a); for (const e of [-1, 1]) G.block(.26, 1.8, .26, e * .9, T, R, STONE2);
  mast(G, -3.0, T, 2.9, 4.6, 2); flagmast(b, 2.6, T, 2.6, 6.8, 3.0); crew(b, T, [1.0, 1.75, .3], [-1.5, 2.4, 2.2]); b.meta.h = 5;
}
const SF_SITES = { port, landmark, depot: datacenter, heavygun: battery, landpad, lockhouse };
export const siteOf = role => SF_SITES[role] || STRONGHOLDS[role] || MATERIALS[role];
export { kit, ring, cut, shade, sides, row, beam, spin, disc, archPane, pole, mast, grow, lobby, plant, box20 };
