import * as THREE from 'three';
import { MB, surf } from './kit.js';
import { HP, TAU, mkRng } from './util.js';

/* ---------- San Francisco ----------
   Front on +z, y up. Windows are single panes, a third of them lit: at night they are the light. The desktop draws a room
   behind each pane on a grid of 1.55 x 2.65 m starting at y = .35, so floors and windows follow that grid. */
const FH = 2.65, F0 = .35, PW = 1.55;
const GL = 'g', LIT = [0xffdc98, 0, 0, 0, .42, .4], LAMP = [0xffd49a, 0, 0, 0, .8, .4], RED = [0xff3a20, 0, 0, 0, .9, .4], IRON = 0x3a3d40, STEEL = 0x7c8388;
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
  K.skylight = (F, u, y, n, w = 1.1, d = 1.5, lit) => { F.block(w + .16, .3, d + .16, u, y, n, 0x6d6f70); F.poly([[u - w / 2, y + .32, n + d / 2], [u + w / 2, y + .32, n + d / 2], [u + w / 2, y + .32, n - d / 2], [u - w / 2, y + .32, n - d / 2]], lit ? [0xffdc98, 0, 0, 0, .3, .4] : GL); };
  K.hvac = (F, u, y, n, s = 1) => { F.block(1.5 * s, 1.0 * s, 1.1 * s, u, y + .12, n, 0x93989a, { metal: .3 }); F.cyl(.4 * s, .1, u - .3 * s, y + .12 + s, n, IRON, { seg: 8 }); };
  /* stair head with a door and a lamp over it */
  K.hut = (F, u, y, n, w, d, h, col) => { F.block(w, h, d, u, y, n, col, { top: TAR }); F.pane(u, y, .9, 1.9, n + d / 2 + .03, 0x55595c); F.pane(u, y + 2.0, .3, .16, n + d / 2 + .04, LAMP); };
  K.beacon = (F, u, y, n, h = 1.6) => { F.rod([u, y, n], [u, y + h, n], .04, IRON); F.block(.22, .26, .22, u, y + h, n, RED); };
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
    const z = -dp * .6, s = m, t = f => E + (A - E) * (1 - f / hw) + .1; F.poly(s > 0 ? [[.5, t(.5), z + .6], [1.4, t(1.4), z + .6], [1.4, t(1.4), z - .6], [.5, t(.5), z - .6]] : [[-1.4, t(1.4), z + .6], [-.5, t(.5), z + .6], [-.5, t(.5), z - .6], [-1.4, t(1.4), z - .6]], GL);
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
      const S = F.sub(-W / 2, 0, -1.5, -HP); shop(K, S, 0, 2.6, .45, 2.1, acc);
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
const TERRA = 0xb5a283, TERRA2 = 0xa08c6e, GRANITE = 0x9a958b, BUFF = 0xb39a78, REDB = 0x8c5848, IVORY = 0xc3b9a2, COPPER = 0x6c8f80, BRONZE = 0x5c5147, CONC = 0xa8a297, CONC2 = 0x968f83, NIGHT = 0x3f4c57, SEAG = 0x5b7075, ALU = 0xa3abaf;
surf([TERRA, TERRA2, IVORY, GRANITE, CONC, CONC2], 'concrete'); surf([BUFF, REDB], 'brick'); surf([COPPER], 'tile');

/* masonry: Gothic setbacks, a chateau roof, a brick block with a light court, a Deco tower of angled bays */
function high1(K, v) {
  const { G, R } = K;
  if (v === 0) {
    const a = ring(13.0, 10.8), c = ring(9.6, 7.6), y1 = F0 + 5 * FH, y2 = y1 + 2 * FH, sp = (u, y, z, h) => G.prism(ring(.5, .5, u, z), y, y + h, IVORY, { to: ring(.04, .04, u, z), top: null });
    G.prism(a, 0, y1, TERRA, { top: null }); K.roof(G, a, y1, .7, TERRA, IVORY); lobby(K, G, a, 2.8, TERRA2); glaze(K, G, a, F0 + FH, 4, { pier: [2, .5, .22, IVORY], over: .9 }); G.prism(grow(a, .3), F0 + FH - .1, F0 + FH + .25, IVORY);
    G.prism(c, y1, y2, TERRA, { top: null }); K.roof(G, c, y2, .7, TERRA, IVORY); glaze(K, G, c, y1, 2, { pier: [2, .46, .24, IVORY], over: 1.0 });
    for (const e of [-1, 1]) for (const g of [-1, 1]) { sp(e * 6.3, y1 + .7, g * 5.15, 1.4); sp(e * 4.6, y2 + .7, g * 3.6, 1.5); }
    G.block(5.4, 1.7, 4.2, 0, y2, 0, TERRA2, { top: null }); for (const g of [-1, 1]) for (const u of row(3, 1.55)) G.sub(0, y2, 0, g > 0 ? 0 : Math.PI).pane(u, .5, .7, 1.0, 2.14, K.pick(.5)); G.prism(ring(5.8, 4.6), y2 + 1.7, y2 + 3.0, COPPER, { to: ring(1.6, .5) }); K.beacon(G, 0, y2 + 3.0, 0, .6);
    K.hvac(G, 5.5, y1, 0, .9); K.hvac(G, -5.6, y1, 2.2, .8); K.skylight(G, 0, y1, 4.5, 2.4, .8, 1);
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
    K.hut(G, -3, H, -2.9, 2.2, 2.2, 2.1, REDB); K.hvac(G, 3.6, H, -3.2); K.hvac(G, 4.2, H, 2.4, .9); K.vent(G, -4.6, H, 2.0, .8); K.vent(G, -3.4, H, 3.4); /* roof tank on legs */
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
    G.poly(T, 0x4a5259); for (let j = 0; j < 4; j++) { const a = 4.1 - j * 2.1, c = a - 1.75, k = j === 0 || j === 3 ? 3.4 : 4.6; G.poly([[-k, hy(a) + .05, a], [k, hy(a) + .05, a], [k, hy(c) + .05, c], [-k, hy(c) + .05, c]], j === 2 ? [0xb9cfda, 0, 0, 0, .3, .4] : GL); } for (const u of [-1.55, 1.55]) G.poly([[u - .09, hy(4.4) + .1, 4.4], [u + .09, hy(4.4) + .1, 4.4], [u + .09, hy(-4.4) + .1, -4.4], [u - .09, hy(-4.4) + .1, -4.4]], ALU);
    sides(G, o).forEach(({ F, L }) => F.trim(.14, H, .1, -L / 2, 0, ALU)); K.beacon(G, 0, hy(-5) - .1, -5, .8);
  } else if (v === 1) {
    const N = 12, q = Array.from({ length: N }, (_, i) => { const a = (i - .5) * TAU / N; return [Math.sin(a) * 5.7, Math.cos(a) * 5.7]; }), nf = 6, H = F0 + (nf + 1) * FH;
    G.prism(q, 0, H, SEAG, { top: null }); glaze(K, G, q, F0 + FH, nf, { ...P, h: 1.75, w: 1.3, n: () => 2 }); for (let j = 1; j <= nf + 1; j++) G.prism(grow(q, .1), F0 + j * FH - .3, F0 + j * FH + .1, 0xa49c90, { top: null }); K.roof(G, q, H - .1, .8, SEAG, 0xa49c90); G.prism(q, H, H + .7, 0xa49c90, { top: null });
    sides(G, q).forEach(({ F, L }, i) => { for (const u of row(2, 1.35)) F.pane(u, .4, 1.15, 2.0, .04, i < 2 || i > 9 ? LIT : K.pick(.4)); if (i < 2 || i > 9) F.trim(L + .1, .2, .28, 0, 2.55, ALU); });
    plant(K, G, H - .1, 4.6, 3.4, 0x8a8d8c);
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
    plant(K, G, H, 5.6, 3.6, 0x6a6660); for (const g of [-1, 1]) for (const z of [-4.8, 4.8]) G.block(2.2, .5, .7, g * 5.6, 2.6, z, 0x5b6b45);
  } else {
    const nf = 6, y0 = F0 + FH; G.prism(ring(15.4, 10.9), 0, y0, CONC2, { top: GRAVEL }); lobby(K, G, ring(15.4, 10.9), 2.7, CONC2, { cw: 6 });
    for (let j = 0; j < nf; j++) { const back = 1.05 * j, d = 10.6 - back, z = -5.4 + d / 2, y = y0 + j * FH, F = G.sub(0, y, -5.4 + d); G.prism(ring(14.8, d, 0, z), y, y + FH, CONC, { top: GRAVEL }); F.pane(0, .28, 14.2, 2.05, .03, 0x4a4742); const k = R() < .2 ? .75 : .22; for (const u of row(8, 1.75)) { F.pane(u, .35, 1.35, 1.85, .06, K.pick(k)); } for (const u of row(9, 1.75)) F.pane(u, 0, .2, FH, .09, CONC); if (j) F.trim(14.8, .8, .16, 0, 0, CONC2, { n: .92 }); if (j && j % 2 === 0) for (const u of [-5, 1.5]) F.block(2.2, .34, .3, u, .78, 1.0, 0x5b6b45); for (const g of [-1, 1]) { const S = G.sub(g * 7.4, y, -5.4 + d / 2, g * HP); for (const u of row(2, 1.55)) S.pane(u + g * (d / 2 - 2.2) * -1, .75, 1.0, 1.4, .04, K.pick(.25)); } }
    const B = G.sub(0, y0, -5.4, Math.PI); for (let j = 0; j < nf; j++) for (const u of row(8, 1.55)) B.pane(u, j * FH + .7, 1.0, 1.4, .04, K.pick(.25)); const H = y0 + nf * FH, z = -2.9;
    /* revolving restaurant */
    G.cyl(1.3, .8, -2.6, H, z, CONC2, { seg: 10 }); G.cyl(2.35, .3, -2.6, H + .8, z, CONC, { seg: 14 }); G.cyl(2.2, 1.0, -2.6, H + 1.1, z, 0x54514b, { seg: 14 }); for (let i = 0; i < 14; i++) G.sub(-2.6, H + 1.1, z, (i + .5) * TAU / 14).pane(0, .1, .86, .8, 2.17, LIT); G.cyl(2.4, .34, -2.6, H + 2.1, z, CONC, { seg: 14, rt: .8 }); K.beacon(G, -2.6, H + 2.4, z, .5); K.hut(G, 3.4, H, z, 3.4, 2.6, 1.9, CONC2);
  }
}

const CITY = { terrace: [18, 10, terrace], flats: [12, 11, flats], high1: [14, 12, high1], high2: [12, 12, high2], high3: [16, 12, high3] };
const made = new Map();
export const isCity = type => type in CITY;
export function cityModel(type, seed) {
  const v = seed % 4, k = type + v; let m = made.get(k); if (m) return m;
  const b = new MB(0x3a3a3a, 2.2), [, , fn] = CITY[type]; fn(kit(b, v, type.length * 31 + type.charCodeAt(0)), v);
  m = b.build(); m.meta.h = 5; made.set(k, m); return m;
}
