/* Starship on its second Starbase pad, drawn in metres: 124.4 m stack (booster 72.3, ship 52.1), 9 m across, tower 147 m.
   The pad lies off one corner of the tower; the flame trench runs along z under the launch mount. */
import * as THREE from 'three';
import { HP, PI } from '../util.js';
import { chunk, bx, rod, flat, S2 } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';

const TAU = PI * 2, X = 12, Z = 9, TX = X - 31.4, D = 15.3, B0 = 12, S0 = B0 + 72.3, AY = 75.4, HX = TX + 10.6;
const STEEL = h => [h, 0, 0, .62, 0, .24], TILE = flat(0x1c1e21, .72, .1), TILE2 = flat(0x24272b, .72, .1), BLK = flat(0x17191b, .6, .3), COL = flat(0x9aa0a4, .5, .35), GAL = flat(0x82898d, .5, .35), BRC = flat(0x474d52, .55, .35), DRK = flat(0x34383b, .6, .3), PLT = flat(0x74797c, .55, .35), CON = flat(0x8d8980, .95, 0), CON2 = flat(0x7a766e, .95, 0), CON3 = flat(0xa29e95, .95, 0), BLU = flat(0x8ea0a8, .45, .35), APR = flat(0xaaa8a1, .95, 0), DIRT = flat(0x9b8a6d, 1, 0), WHT = flat(0xe6e4dc, .5, .05), SEAM = flat(0x6d675d, .95, 0);
const box = (b, w, h, d, x, y, z, c, o = {}) => b.box(w, h, d, x, y, z, c, { bevel: 0, ...o });
/* lathe over part of a turn; profile [[radius, height]...] bottom to top, angles from +z toward +x */
function wrap(b, prof, a0, a1, x, y, z, col, seg = 14) {
  const g = new THREE.LatheGeometry(prof.map(p => new THREE.Vector2(Math.max(p[0], 1e-3), p[1])), seg, a0, a1 - a0).toNonIndexed(); g.deleteAttribute('uv'); b._add(g, col, x, y, z, 1, 1, 1, {});
}

/* rolled steel shell: soft upright streaks stand in for the reflections of polished sheet */
const STREAK = [1, .84, .95, .74, .98, .88, .78, .93], shell = (b, prof, a0, a1, y, k, seg) => { const n = Math.round(seg / 4), da = (a1 - a0) / n; for (let i = 0; i < n; i++) { const v = Math.round(236 * k * STREAK[i % 8]); wrap(b, prof, a0 + i * da, a0 + (i + 1) * da, X, y, Z, STEEL(v << 16 | Math.min(255, v + 2) << 8 | Math.min(255, v + 3)), 4); } };

function booster(b) {
  b.part('booster', [X, B0, Z]); const R = 4.5, top = 68.6;
  /* rolled rings and their welds */
  for (let i = 0, y = 3.4; y < top - .1; i++) { const h = Math.min(3.62, top - y); shell(b, [[R, 0], [R, h - .09]], 0, TAU, B0 + y, 1 - .03 * (i * 7 % 3), 32); wrap(b, [[R + .03, 0], [R + .03, .09]], 0, TAU, X, B0 + y + h - .09, Z, STEEL(0xb4b8ba), 32); y += h; }
  /* engine section: pipe hoops, square boxes, thrust ring and 33 bells */
  for (const [y, r] of [[4.4, .16], [5.0, .1], [6.6, .1]]) b.cyl(R + .08 + r, r * 2, X, B0 + y, Z, DRK, { seg: 24 }); for (let i = 0; i < 28; i++) { const a = i * TAU / 28; box(b, .42, 1.0, .2, X + Math.sin(a) * 4.58, B0 + 5.7, Z + Math.cos(a) * 4.58, STEEL(0xd3d5d5), { ry: a }); } b.cyl(R - .05, .5, X, B0 + 3.2, Z, BLK, { seg: 32 }); b.cyl(4.1, .5, X, B0 + 2.9, Z, BLK, { seg: 24 });
  for (const [n, r, o] of [[20, 3.75, 0], [10, 2.1, .3], [3, .72, .5]]) for (let i = 0; i < n; i++) { const a = o + i * TAU / n; b.lathe(n > 10 ? [[.62, 0], [.56, .8], [.4, 1.5], [.24, 1.9], [.24, 2.8]] : [[.62, 0], [.5, 1.2], [.24, 1.9]], X + Math.sin(a) * r, B0, Z + Math.cos(a) * r, BLK, { axis: 'y', seg: n > 10 ? 9 : 7, crease: 1 }); }
  /* chines in two pairs, white-capped with the flag decal; raceway; common dome band */
  for (const a of [HP - 1.22, HP + 1.22, -HP - 1.22, -HP + 1.22]) b.at(X, B0, Z, a, () => { chunk(b, [[-1.05, 3.6, 4.2], [1.05, 3.6, 4.2], [-1.05, 3.6, 5.35], [1.05, 3.6, 5.35], [-1.05, 30.6, 5.35], [1.05, 30.6, 5.35], [-1.05, 33.8, 4.3], [1.05, 33.8, 4.3]], [0xc9c9c4, 0, 0, .6, 0, .34], .06); for (let i = 0; i < 9; i++) box(b, 2.14, .16, .1, 0, 5.2 + i * 3.1, 5.34, [0xe4e4e0, 0, 0, .4, 0, .4]); });
  for (const s of [-1, 1]) b.at(X, B0, Z, HP - s * 1.22, () => b.at(0, 32.1, 4.86, [-.33, 0, 0], () => { box(b, 1.9, 1.2, .05, 0, 0, .06, flat(0xf0eee8)); for (let i = 0; i < 4; i++) box(b, 1.9, .13, .06, 0, -.46 + i * .3, .065, flat(0xb02a30)); box(b, .8, .66, .07, -.55, .27, .07, flat(0x25356b)); }));
  for (const a of [HP, 0]) b.at(X, B0, Z, a, () => { for (let i = 0; i < 16; i++) box(b, .28, 1.5, .08, 0, 10 + i * 3.62, 4.53, DRK); }); wrap(b, [[R, 0], [R + .1, .1], [R + .1, 1.3], [R, 1.4]], 0, TAU, X, B0 + 45, Z, STEEL(0x949799), 32);
  /* three grid fins in a T, clear of the tower */
  for (const a of [0, HP, PI]) b.at(X, B0 + 65.2, Z, a, () => {
    b.cyl(.62, 1.2, 0, 0, 4.8, BLK, { rx: HP, seg: 10 }); box(b, 1.7, .7, .3, 0, 0, 4.6, DRK); const w = 1.95, z0 = 5.3, z1 = 9.0; for (const s of [-1, 1]) { box(b, .16, .95, z1 - z0 - .7, s * w, 0, (z0 + z1) / 2, BLK); rod(b, [s * w, 0, z1 - .4], [s * 1.0, 0, z1 + .1], .95, .16, BLK); rod(b, [s * w, 0, z0 + .4], [s * .7, 0, z0 - .2], .95, .16, BLK); } box(b, 2.1, .95, .16, 0, 0, z1 + .08, BLK);
    for (let i = -4; i <= 4; i++) { rod(b, [Math.max(-w, i * .55 - 1.9), 0, i * .55 < 0 ? z0 - i * .1 : z0], [Math.min(w, i * .55 + 1.9), 0, z1], .85, .07, BLK); rod(b, [Math.min(w, i * .55 + 1.9), 0, z0], [Math.max(-w, i * .55 - 1.9), 0, z1], .85, .07, BLK); }
  });
  /* open hot-stage truss over the forward dome */
  b.lathe([[R - .1, 0], [R - .5, .5], [3.0, 1.7], [1.4, 2.3], [.001, 2.45]], X, B0 + top, Z, STEEL(0x888b8d), { axis: 'y', seg: 28, crease: 1 }); for (let i = 0; i < 24; i++) { const a = i * TAU / 24, c = (i + .5) * TAU / 24, e = (i - .5) * TAU / 24, p = q => [X + Math.sin(q) * 4.4, 0, Z + Math.cos(q) * 4.4]; for (const q of [c, e]) { const u = p(a), v = p(q); bar(b, [u[0], B0 + top - .1, u[2]], [v[0], B0 + 71.9, v[2]], .13, STEEL(0xdcdfe0), 4); } }
  wrap(b, [[4.2, 0], [4.55, 0], [4.55, .45], [4.2, .45]], 0, TAU, X, B0 + 71.85, Z, STEEL(0xe6e8e8), 32);
}

function ship(b) {
  b.part('ship', [X, S0, Z]); const R = 4.5;
  /* tiles wrap the side away from the tower and all of the nose tip; bare steel faces the tower */
  const N = [[R, 37.9], [4.42, 40.2], [4.16, 42.6], [3.72, 45], [3.1, 47.2], [2.3, 49.2], [1.35, 50.9], [.55, 51.8], [0, 52.1]], cut = N.slice(0, 6), tip = N.slice(5), a0 = -.24, a1 = PI + .24;
  for (let i = 0, y = 0; i < 6; i++) { const h = 37.9 / 6; wrap(b, [[R, 0], [R, h]], a0, a1, X, S0 + y, Z, i % 2 ? TILE : TILE2, 18); y += h; } wrap(b, cut, a0, a1, X, S0, Z, TILE, 18); wrap(b, tip, 0, TAU, X, S0, Z, TILE2, 28);
  for (let i = 0, y = 0; y < 37.8; i++) { const h = Math.min(3.79, 37.9 - y); shell(b, [[R, 0], [R, h - .08]], a1, TAU + a0, S0 + y, 1 - .03 * (i % 3), 16); wrap(b, [[R + .02, 0], [R + .02, .08]], a1, TAU + a0, X, S0 + y + h - .08, Z, STEEL(0x8b8e90), 12); y += h; } shell(b, cut, a1, TAU + a0, S0, 1, 16);
  /* tower side: payload slot, tile patches, header lines, vents, catch pins */
  b.at(X, S0, Z, -HP, () => { box(b, 5.6, .9, .12, 0, 34.6, 4.02, DRK); for (const s of [-1, 1]) { box(b, 1.5, 2.2, .1, s * 2.4, 29.5, 3.86, TILE, { ry: s * .56 }); box(b, .34, 24, .3, s * 1.0, 18, 4.42, STEEL(0xa8abac)); box(b, 1.4, 2.0, .1, s * 2.4, 13.5, 3.86, TILE, { ry: s * .56 }); b.cyl(.34, .1, s * 1.6, 41, 4.02, BLK, { rx: HP, seg: 8 }); } for (let i = 0; i < 5; i++) b.cyl(.2, .08, -2 + i, 36.4, 4.4 - Math.abs(i - 2) * .22, BLK, { rx: HP, seg: 7 }); });
  b.cyl(4.3, .3, X, S0 + .1, Z, BLK, { seg: 28 }); for (const [n, r, k] of [[3, 2.9, 1.15], [3, 1.0, .6]]) for (let i = 0; i < n; i++) { const a = i * TAU / 3 + (n * r % 1); b.cyl(k * .7, 1.6, X + Math.sin(a) * r, S0 - .6, Z + Math.cos(a) * r, BLK, { seg: 9, rt: .5 }); }
  /* flaps: aft pair out to 8 m, forward pair raked under the nose; tiles outboard of the windward face, steel behind */
  for (const s of [-1, 1]) {
    const f = (P, t, h) => { for (const [d, c] of [[1, TILE], [-1, STEEL(0x8f9294)]]) chunk(b, P.flatMap(([r, y]) => [[X + h, S0 + y, Z + s * r], [X + h + d * t, S0 + y, Z + s * r]]), c, .05); };
    f([[4.2, .3], [8.1, .3], [8.1, 7.8], [4.4, 13.6]], .32, .6); f([[3.9, 41.4], [6.9, 41.4], [6.9, 43.5], [2.7, 47.9]], .26, 1.0);
    rod(b, [X + .5, S0 + .5, Z + s * 4.55], [X + .5, S0 + 13.2, Z + s * 4.55], .5, .7, TILE); rod(b, [X + .9, S0 + 41.4, Z + s * 4.25], [X + .9, S0 + 47.4, Z + s * 2.85], .4, .6, TILE);
    b.cyl(.3, .7, X - .8, S0 + 36.6, Z + s * 4.75, STEEL(0xd6d8d8), { rx: HP, seg: 8 });
  }
}

/* one catching arm, reaching +x from its hinge at the origin; s is the side it flanks */
function arm(b, s) {
  const p = (x, y, k) => [x, y, s * (x < 5 ? x / 5 * 3 + k * (1.3 + x * .26) : 3 + k * 2.6)], t = (a, c, r = .36) => bar(b, a, c, r, BLK, 6);
  b.cyl(.62, 18.6, 0, -8.8, 0, BLK, { seg: 10 }); for (const k of [0, 1]) {
    const U = [0, 5, 9, 13, 17, 21, 24.4].map(x => p(x, 0, k)), L = [p(0, -17.6, k * .2), p(8.4, -8.8, k), p(11, -6.8, k), p(16, -6.8, k), p(21.4, -6.8, k)]; for (let i = 0; i < 6; i++) t(U[i], U[i + 1], .42); for (let i = 0; i < 4; i++) t(L[i], L[i + 1], .44);
    for (const [i, j, r] of [[1, 0, .5], [1, 1, .42], [2, 1], [3, 2], [3, 3], [4, 3], [5, 3], [5, 4], [6, 4]]) t(U[i], L[j], r || .32); if (k) for (let i = 0; i < 5; i++) t(L[i], p([0, 8.4, 11, 16, 21.4][i], [-17.6, -8.8, -6.8, -6.8, -6.8][i], 0), .26);
  }
  /* walkway, handrail and the landing rail along the inner edge */
  for (const [x0, x1] of [[.8, 5], [5, 24.4]]) { const m = q => p(q, .5, .5), a = m(x0), c = m(x1); rod(b, a, c, .16, 2.5, DRK); const u = p(x0, 1.5, 1.05), v = p(x1, 1.5, 1.05); rod(b, u, v, .1, .1, GAL); } for (let i = 0; i < 6; i++) { const q = p(5.4 + i * 3.7, 0, 1.05); box(b, .1, 1.5, .1, q[0], .8, q[2], GAL); } box(b, 14.6, 1.0, .9, 16.8, .55, s * 2.75, BLK); box(b, 14.6, .16, .7, 16.8, 1.12, s * 2.75, GAL); box(b, 1.4, 1.6, 1.2, 1.6, -.2, s * 1.1, CON3); for (const x of [13, 21.4]) rod(b, p(x, 0, 1.02), p(x, -6.6, 1.02), .12, .7, GAL);
}

function tower(b) {
  const H = 147, y0 = 11.3, n = 17, q = (H - y0) / n, c = 5.25; b.at(TX, 0, Z, PI / 4, () => {
    /* plinth with the winch bay wrapped round its two far sides */
    bx(b, 13.4, y0, 13.4, 0, y0 / 2, 0, CON2, .12); const o = -14.6, w = 6.7, m = o + 5; chunk(b, [[o, 0, m], [m, 0, o], [w, 0, o], [o, 0, w], [w, 0, w], [o, 6.4, m], [m, 6.4, o], [w, 6.4, o], [o, 6.4, w], [w, 6.4, w]], CON, .1); chunk(b, [[o, 6.4, m], [m, 6.4, o], [w, 6.4, o], [o, 6.4, w], [w, 6.4, w], [-w, y0, -w], [w, y0, -w], [-w, y0, w], [w, y0, w]], 't', .1);
    for (const f of [0, 1]) b.at(0, 0, 0, f ? HP : 0, () => { const e = f ? -1 : 1; box(b, 11.5, 4.2, .3, e * .4, 3.0, o - .02, BLK); for (let i = 0; i < 5; i++) box(b, .5, 4.4, .5, e * .4 - 5.8 + i * 2.9, 3.1, o - .1, CON3); box(b, 11.5, .3, .5, e * .4, 3.0, o - .1, GAL); b.cyl(1.0, 3.2, e * .4, 1.6, o + .1, DRK, { rz: HP, seg: 12 }); });
    /* four columns, floor beams, vee bracing with pale gussets */
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) { box(b, 1.5, H - y0, 1.5, sx * c, (H + y0) / 2, sz * c, COL); if (sx + sz > -2) box(b, .3, H - y0 - 6, 1.0, sx * (c + .85), (H + y0) / 2 - 3, sz * c, GAL); }
    for (let i = 0; i < n; i++) { const y = y0 + i * q; for (let k = 0; k < 4; k++) b.at(0, y, 0, k * HP, () => { const plated = i < 6 && k < 2; box(b, 9.2, .5, .6, 0, q - .25, c, i % 2 ? COL : BRC); if (plated) return; for (const s of [-1, 1]) rod(b, [s * 4.5, q - .5, c], [s * .3, .4, c], .6, .6, BRC); box(b, 2.4, 1.2, .16, 0, .6, c + .36, COL); }); if (i % 2) box(b, 9.6, .16, 9.6, 0, y + q - .5, 0, DRK); }
    /* plated lower faces toward the pad */
    for (const k of [0, 1]) b.at(0, y0, 0, k * HP, () => { box(b, 9.2, 6 * q, .3, 0, 3 * q, c + .1, PLT); for (let i = 0; i < 6; i++) { box(b, 9.2, .2, .12, 0, (i + 1) * q - .1, c + .3, DRK); for (const x of [-3, 0, 3]) box(b, .12, q, .08, x, (i + .5) * q, c + .28, flat(i % 2 ? 0x60656a : 0x8a8d8e, .6, .3)); } });
    /* stair and lift core, risers up one face */
    box(b, 3.2, H - y0 - 4, 3.2, -1.6, (H + y0) / 2 - 2, -1.2, DRK); for (let i = 0; i < 17; i++) box(b, 3.5, .2, 3.5, -1.6, y0 + 4 + i * q, -1.2, GAL); for (const [x, r, col] of [[1.6, .5, WHT], [2.9, .4, GAL], [3.9, .3, WHT]]) b.cyl(r, 96, x, y0 + 48, -c + .9, col, { seg: 8 });
    /* carriage collars */
    for (const y of [AY - .4, AY - 17.8]) for (let k = 0; k < 4; k++) b.at(0, y, 0, k * HP, () => { box(b, 14.4, 1.1, .7, 0, 0, 6.85, BLK); if (k < 2) box(b, 14.4, .2, 2.0, 0, .7, 7.6, DRK); });
    /* head: roof deck, grid, rail */
    box(b, 13, .8, 13, 0, H + .1, 0, GAL); for (let i = -2; i <= 2; i++) box(b, 12.6, .5, .4, 0, H + .7, i * 2.6, COL); box(b, 12.4, .2, 12.4, 0, H + .55, 0, DRK);
  });
  b.at(TX, 0, Z, 0, () => {
    /* hoist housing out over the pad corner, falls down to the travelling block, carriage truss at the corner */
    bx(b, 9.5, 6.4, 9.2, 8.6, H - 3.6, 0, PLT, .12); for (let i = -1; i <= 1; i++) box(b, .1, 6.2, .14, 13.36, H - 3.6, i * 2.9, DRK); box(b, 9.7, .3, 9.4, 8.6, H - .3, 0, COL); for (const z of [-.8, .8]) for (const x of [11.2, 12.2]) b.cyl(.13, H - AY - 11, x, (H + AY) / 2 - 1, z, BLK, { seg: 5 }); b.cyl(1.5, 1.2, 11.7, AY + 3.4, 0, BLK, { rx: HP, seg: 14 }); box(b, 1.6, 2.4, 1.6, 11.7, AY + 1.2, 0, BLK);
    for (const z of [-2.6, 2.6]) { box(b, 2.6, 1.4, 1.8, 9.8, AY - .4, z, BLK); box(b, 2.6, 1.4, 1.8, 9.8, AY - 17.6, z, BLK); b.cyl(.35, 17.4, 9.2, AY - 9, z, BLK, { seg: 8 }); } for (let i = 0; i < 4; i++) for (const s of [-1, 1]) rod(b, [9.2, AY - 1 - i * 4.2, s * 2.6], [9.2, AY - 5.2 - i * 4.2, -s * 2.6], .3, .3, BLK);
    /* mast and beacon */
    b.cyl(.16, 9, -3, H + 5, 3, GAL, { seg: 6 }); b.sph(.5, -3, H + 9.6, 3, [0xff3020, 0, 0, 0, 1.4, .4], { seg: 8 });
    /* ship umbilical arm, swung clear of the stack */
    b.at(3.2, S0 + 3, 7.0, -.56, () => { const t = (a, c, r = .3) => bar(b, a, c, r, BLK, 6); for (const z of [-1.7, 1.7]) { t([0, 0, z], [18, 0, z], .4); t([18, 0, z], [25, 2.6, z], .4); t([0, -9.6, z * .5], [7, -7.6, z], .4); t([7, -7.6, z], [18.5, -2.0, z], .4); t([18.5, -2, z], [25, 1.4, z], .4); t([0, -9.6, z * .5], [0, 0, z], .5); for (const [x, y, u] of [[0, -9.6, 4.5], [7, -7.6, 4.5], [7, -7.6, 9.5], [12, -5.2, 9.5], [12, -5.2, 14], [18.5, -2, 14], [18.5, -2, 18]]) t([x, y, z * (x ? 1 : .5)], [u, 0, z], .26); }
      rod(b, [0, .6, 0], [18, .6, 0], .3, 3.8, GAL); rod(b, [18, .6, 0], [25.4, 3.3, 0], .3, 3.8, GAL); for (const z of [-1.8, 1.8]) { rod(b, [0, 1.9, z], [18, 1.9, z], .12, .12, WHT); rod(b, [18, 1.9, z], [25.4, 4.6, z], .12, .12, WHT); for (let i = 0; i < 9; i++) box(b, .1, 1.3, .1, i * 2.2, 1.2, z, WHT); } box(b, 15, 1.6, .2, 8.4, -.9, 1.95, flat(0xb9bdbd, .6, .2)); bx(b, 2.2, 3.0, 3.0, 25.4, 3.2, 0, DRK, .1); box(b, 1.4, 9.8, 2.6, -.9, -4.6, 0, BLK); });
  });
  b.part('armR', [HX, AY, Z + 2.6]); b.at(HX, AY, Z + 2.6, 0, () => arm(b, 1)); b.part('armL', [HX, AY, Z - 2.6]); b.at(HX, AY, Z - 2.6, 0, () => arm(b, -1)); b.part('body');
}

function mount(b) {
  b.at(X, 0, Z, 0, () => {
    /* two battered piers with the trench between them, deck across the top */
    for (const s of [-1, 1]) {
      chunk(b, [[s * 6.8, 0, -18], [s * 18.6, 0, -18], [s * 6.8, 0, 18], [s * 18.6, 0, 18], [s * 6.8, D, -11.6], [s * 12.2, D, -11.6], [s * 6.8, D, 11.6], [s * 12.2, D, 11.6]], CON2, .12);
      /* cladding: raised ribs up the slopes, courses between them */
      const F = (u, v) => [s * (18.72 - 6.4 * v), D * v, (18 - 6.4 * v) * u], E = (u, v, e) => [s * (6.8 + (11.8 - 6.4 * v) * u), D * v, e * (18.12 - 6.4 * v)]; for (const u of [-1, -.5, .5, 1]) rod(b, F(u * .96, 0), F(u * .96, 1), .4, 1.7, CON); for (const v of [.17, .34, .51, .68, .85]) rod(b, F(-1, v), F(1, v), .1, .16, SEAM); for (const e of [-1, 1]) { for (const u of [.07, .94]) rod(b, E(u, 0, e), E(u, 1, e), .4, 1.5, CON3); for (const v of [.2, .4, .6, .8]) rod(b, E(0, v, e), E(1, v, e), .1, .16, SEAM); }
      if (s > 0) for (const z of [-4.4, 4.4]) { box(b, 1.6, 3.4, 2.4, 17.4, 1.7, z, BLU); chunk(b, [[18.9, 4.0, z - 1.6], [18.9, 4.0, z + 1.6], [18.9, 3.6, z - 1.6], [18.9, 3.6, z + 1.6], [16.4, 5.4, z - 1.6], [16.4, 5.4, z + 1.6], [16.6, 3.6, z - 1.6], [16.6, 3.6, z + 1.6]], BLU, .05); }
    }
    box(b, 24.4, 2.4, 23.2, 0, D - 1.2, 0, CON2); box(b, 23.4, .2, 22.2, 0, D + .08, 0, CON); for (const e of [-1, 1]) { box(b, 13.6, 5.4, .8, 0, D - 5.0, e * 12.2, BLU); for (const x of [-3.4, 3.4]) box(b, .12, 5.4, .1, x, D - 5, e * 12.64, DRK); box(b, 13.6, .4, 1.4, 0, D - 7.8, e * 12.2, DRK); b.cyl(.75, 15.6, 0, D - .9, e * 13.0, GAL, { rz: HP, seg: 8 }); }
    /* water-cooled flame ridge */
    chunk(b, [[-6.7, 0, -11], [6.7, 0, -11], [-6.7, 0, 11], [6.7, 0, 11], [-6.7, 4.8, -.5], [6.7, 4.8, -.5], [-6.7, 4.8, .5], [6.7, 4.8, .5]], flat(0x59666b, .5, .4), .1);
    /* launch ring with its hold-down clamps */
    b.lathe([[4.75, .1], [7.0, .1], [7.0, .75], [6.4, 1.0], [5.0, 1.0], [4.75, .7]], 0, D, 0, DRK, { axis: 'y', seg: 28, crease: .5 }); for (let i = 0; i < 20; i++) { const a = (i + .5) * TAU / 20; box(b, .7, 1.1, 1.2, Math.sin(a) * 5.5, D + 1.2, Math.cos(a) * 5.5, BLK, { ry: a }); }
    /* booster umbilical hoods on the far side, as wide apart as the deck: concrete back, angular steel shell hanging over the edge */
    for (const s of [-1, 1]) b.at(0, D, 0, HP - s * .92, () => { chunk(b, [[-2.5, 0, 7.4], [2.5, 0, 7.4], [-2.9, 5.2, 7.4], [2.9, 5.2, 7.4], [-2.9, 5.4, 9.2], [2.9, 5.4, 9.2], [-3.2, 1.7, 13.5], [3.2, 1.7, 13.5], [-3.2, -2.8, 13.5], [3.2, -2.8, 13.5], [-3.0, -2.8, 12.2], [3.0, -2.8, 12.2]], BLU, .08); bx(b, 4.6, 5.0, 2.2, 0, 2.5, 6.4, CON3, .08); box(b, 3.0, 3.4, .2, 0, 2.3, 5.25, BLK); rod(b, [-2.9, 5.45, 9.2], [2.9, 5.45, 9.2], .14, .14, DRK); });
    for (const s of [-1, 1]) chunk(b, [[13.6, D - 7.5, s * 8.2 - 1.8], [13.6, D - 7.5, s * 8.2 + 1.8], [15.7, D - 7.5, s * 8.2 - 1.8], [15.7, D - 7.5, s * 8.2 + 1.8], [10, D + .6, s * 8.2 - 1.8], [10, D + .6, s * 8.2 + 1.8], [13.4, D + 1.4, s * 8.2 - 1.8], [13.4, D + 1.4, s * 8.2 + 1.8]], BLU, .06);
    for (const s of [-1, 1]) for (const e of [-1, 1]) { rod(b, [s * 11.8, D + 1.2, e * 11.2], [s * 11.8, D + 1.2, e * 2], .1, .1, GAL); rod(b, [s * 11.8, D + 1.2, e * 11.2], [s * 3, D + 1.2, e * 11.2], .1, .1, GAL); for (let i = 0; i < 4; i++) box(b, .1, 1.1, .1, s * 11.8, D + .7, e * (2.6 + i * 2.8), GAL); }
  });
  /* trench floor and its walls falling away to the apron */
  box(b, 13.4, .12, 54, X, .06, 14, flat(0x6f6a61, .95, 0)); for (const s of [-1, 1]) for (const [za, zb, h] of [[Z + 17.6, 40.6, 3.4], [Z - 17.6, -13, 2.4]]) chunk(b, [[X + s * 6.8, 0, za], [X + s * 8, 0, za], [X + s * 6.8, h, za], [X + s * 8, h, za], [X + s * 6.8, 0, zb], [X + s * 8, 0, zb], [X + s * 6.8, .5, zb], [X + s * 8, .5, zb]], CON3, .05); for (let i = 0; i < 4; i++) box(b, 13.2, .04, .3, X, .14, 24 + i * 5, SEAM);
}

function farm(b) {
  /* ground: apron slabs round the pad, graded dirt under the tanks */
  box(b, 81, .08, 54, 0, .04, 13.5, APR); box(b, 81, .06, 25.4, 0, .03, -27.8, DIRT); for (let i = 1; i < 6; i++) box(b, .2, .04, 53, -40.5 + i * 13.5, .1, 13.6, SEAM); for (const z of [0, 13.5, 27]) box(b, 80.6, .04, .2, 0, .1, z, SEAM);
  /* team markings at the corners of the apron */
  for (const s of [-1, 1]) { box(b, 12, .06, 1.6, s * 33.8, .13, 39.4, 't'); box(b, 1.6, .06, 12, s * 39, .13, 34.2, 't'); } box(b, 1.6, .06, 26, 39, .13, 8, 't');
  const cap = (r, L, x, y, z, up) => { b.lathe([[.001, -L / 2], [r * .6, -L / 2 + r * .2], [r * .9, -L / 2 + r * .5], [r, -L / 2 + r * .85], [r, L / 2 - r * .85], [r * .9, L / 2 - r * .5], [r * .6, L / 2 - r * .2], [.001, L / 2]], x, y, z, WHT, { axis: up ? 'y' : 'x', seg: 13, crease: .9 }); };
  /* horizontal tanks: four long, five shorter, on saddles with a header along their ends */
  for (const [n, x, L, r, z0, dz] of [[4, -25, 28, 1.95, -37.6, 4.6], [5, 3, 18, 1.6, -37.9, 3.9]]) { for (let i = 0; i < n; i++) { const z = z0 + i * dz; cap(r, L, x, r + 1.1, z); for (const k of [-.33, 0, .33]) box(b, .8, 1.8, r * 1.7, x + k * L, .9, z, CON3); b.cyl(.16, 1.6, x + L * .36, r * 2 + 1.7, z, GAL, { seg: 6 }); b.cyl(.2, 1.4, x + L / 2 + .5, r + .6, z, GAL, { rz: HP, seg: 6 }); } const zc = z0 + (n - 1) * dz / 2, l = (n - 1) * dz + 3; b.cyl(.42, l, x + L / 2 + 1.2, r + .6, zc, WHT, { rx: HP, seg: 8 }); b.cyl(.3, l, x + L * .36, r * 2 + 2.4, zc, GAL, { rx: HP, seg: 7 }); }
  /* upright tanks and the chiller hall with its fan row */
  for (const [x, r, h] of [[18.4, 1.65, 19], [23, 1.65, 19], [28.4, 1.35, 14], [32.4, 1.35, 14]]) { cap(r, h, x, h / 2 + 1, -36, 1); for (let k = 0; k < 4; k++) box(b, .4, 1.8, .4, x + Math.cos(k * HP + .78) * r * .8, .9, -36 + Math.sin(k * HP + .78) * r * .8, DRK); box(b, 4, .4, 4, x, .2, -36, CON3); b.cyl(.14, h - 1, x + r + .2, h / 2 + .6, -36, GAL, { seg: 5 }); }
  bx(b, 23, 5.4, 7.6, 26.6, 2.7, -25.4, flat(0x55595b, .7, .2), .1); bx(b, 23.6, .5, 8.2, 26.6, 5.6, -25.4, 't', .08); for (let i = 0; i < 8; i++) { box(b, 2.3, 3.6, .9, 16.9 + i * 2.77, 2.2, -21.4, GAL); b.cyl(.95, .1, 16.9 + i * 2.77, 2.4, -20.92, BLK, { rx: HP, seg: 10 }); }
  /* pipe rack along the farm, branches to the mount and the tower */
  const rack = (x0, x1, z) => { const n = Math.round((x1 - x0) / 6); for (let i = 0; i <= n; i++) { const x = x0 + (x1 - x0) * i / n; for (const s of [-1.6, 1.6]) box(b, .4, 5.4, .4, x, 2.7, z + s, DRK); for (const y of [3.0, 5.2]) box(b, .4, .4, 3.6, x, y, z, DRK); } for (const s of [-1.6, 1.6]) box(b, x1 - x0, .36, .36, (x0 + x1) / 2, 5.4, z + s, DRK); for (const [y, s, r, c] of [[5.9, -.9, .42, WHT], [5.9, .1, .5, WHT], [5.8, 1.0, .3, GAL], [3.5, -.8, .4, GAL], [3.5, .4, .45, WHT]]) b.cyl(r, x1 - x0, (x0 + x1) / 2, y, z + s, c, { rz: HP, seg: 8 }); }; rack(-37, 37, -16);
  for (const [x, r] of [[2.4, .5], [3.8, .4], [21, .5]]) { bar(b, [x, 5.9, -16], [x, 5.9, -9.4], r, WHT, 8); bar(b, [x, 5.9, -9.4], [x, .8, -7.6], r, WHT, 8); } for (const x of [-20.6, -19.2]) { bar(b, [x, 5.9, -16], [x, 5.9, -4.6], .42, WHT, 8); }
  /* deluge water tank with its overflow pipes */
  b.lathe([[.001, 0], [3.0, 0], [3.0, 12.6], [2.7, 13.1], [.001, 13.4]], -34.6, .2, -9.6, WHT, { axis: 'y', seg: 20, crease: .6 }); for (const y of [4.2, 8.4]) b.cyl(3.04, .14, -34.6, y, -9.6, flat(0xa07a52, .8, .1), { seg: 20 }); for (let i = 0; i < 4; i++) b.tube([[-36.4 + i * 1.2, 12.8, -9.6], [-36.4 + i * 1.2, 14.8, -9.6], [-36.4 + i * 1.2, 14.8, -7.6], [-36.4 + i * 1.2, 12.6, -7.0]], .22, GAL, { seg: 5, n: 6, tension: .2 });
  /* floodlight masts, pickups */
  for (const [x, z, r] of [[37.6, -11, -2.2], [-38, 30, 1.0], [37.6, 25, -1.4]]) b.at(x, 0, z, r, () => { b.cyl(.22, 22, 0, 11, 0, GAL, { seg: 6 }); box(b, 1.2, .5, 1.2, 0, .25, 0, CON3); box(b, 3.2, .3, .3, 0, 21.6, .2, GAL); for (const u of [-1.2, -.4, .4, 1.2]) box(b, .62, .8, .4, u, 21.8, .5, [0xfff0cc, 0, 0, 0, .9, .4], { rx: .5 }); });
  for (const [x, z, r, c] of [[-28, 34, .2, 0xdedcd6], [-23.6, 34.4, .1, 0xe6e4de], [-19.4, 34, 0, 0x7f2a26], [-11, 33.6, -.2, 0xdad8d2], [35, 16, 1.4, 0xe4e2dc], [35.6, 4, 1.7, 0x2f3a4a]]) b.at(x, .1, z, r, () => { box(b, 2.1, .9, 5.6, 0, .95, 0, c); box(b, 1.9, .85, 2.3, 0, 1.8, .2, c); box(b, 1.95, .55, 1.9, 0, 1.85, .2, 'g'); box(b, 1.8, .3, 1.8, 0, 1.35, -1.8, BLK); for (const s of [-1, 1]) for (const u of [-1.7, 1.7]) b.cyl(.42, .3, s * .95, .42, u, BLK, { rz: HP, seg: 8 }); });
}

export function starship(b) { farm(b); mount(b); tower(b); booster(b); ship(b); b.part('body'); b.meta.h = S0 + 52.1; b.meta.pad = [X, B0, Z]; }
