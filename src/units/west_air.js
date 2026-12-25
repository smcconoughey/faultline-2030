/* Aircraft of the United States and the United Kingdom, registered under their own type names. Forward is +z. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { RUB, CRATE, CANVAS } from './common.js';
import { HELI, JET, DRONE, naca, foil, fin, fus, slab, missile, prop, spl, lens, mix, glow } from './air.js';
import { TAU, lat, P2, P3, LAMP, GUNM, HOLE, CHROME, SENS, OPT, cv, cvm, cv2, bar, rail, ball, whip, pane, grow } from './west_kit.js';

/* ---------------- skinning helpers ---------------- */
const A = (hex, m = .35, r = .5) => [hex, 0, 0, m, 0, r], RED = [0xff2a18, 0, 0, 0, .8, .4], GRN = [0x20e050, 0, 0, 0, .8, .4], WHT = [0xfff2c0, 0, 0, 0, 1, .3];
const NOZ = A(0x3b3f43, .85, .4), NOZ2 = A(0x55504a, .85, .45), INK = [0x1b1e21, 0, 0, .3, 0, .7];
/* fuselage rows: [z, w, up, down, cy, eu, el], a chined or round section by its exponents */
const N = 28, sec = q => ({ at: q[0], pts: lens(q[1], q[2], q[3], q[4], q[5] ?? 2.2, q[6] ?? q[5] ?? 2.2, q[7] ?? 0, N) });
const at = (rows, z) => { let i = 0; while (i < rows.length - 2 && rows[i + 1][0] > z) i++; const a = rows[i], c = rows[i + 1], t = Math.min(1, Math.max(0, (z - a[0]) / (c[0] - a[0]))); return a.map((v, k) => v + ((c[k] ?? v) - v) * t); };
const hull = (b, rows, col, o) => b.loft(rows.map(sec), 0, 0, 0, col, { crease: 1.0, ...o });
/* point on the skin at station z and section angle a (0 = +x side, HP = top), lifted by d */
const onSkin = (rows, z, a, d = 0) => { const p = sec(at(rows, z)).pts, u = ((a / TAU * N) % N + N) % N, i = Math.floor(u), f = u - i, q = p[i], r = p[(i + 1) % N], tx = r[0] - q[0], ty = r[1] - q[1], l = Math.hypot(tx, ty) || 1; return [q[0] + tx * f + ty / l * d, q[1] + ty * f - tx / l * d]; };
/* raised panel over part of the skin: z0 back to z1 between angles a0 and a1 */
const skin = (b, rows, z0, z1, a0, a1, col, o = {}) => {
  const d = o.d ?? .01, m = Math.max(2, Math.ceil(Math.abs(a1 - a0) / .15)), zs = [z0, ...rows.map(q => q[0]).filter(z => z < z0 - .01 && z > z1 + .01), z1], sl = o.slant || 0;
  return b.loft(zs.map((z, k) => { const pts = []; for (let i = 0; i <= m; i++) pts.push(onSkin(rows, z, a0 + (a1 - a0) * i / m, d)); for (let i = m; i >= 0; i--) pts.push(onSkin(rows, z, a0 + (a1 - a0) * i / m, -.02)); return { at: z, pts }; }), 0, 0, 0, col, { crease: 1.0, ...(sl ? { warp: (x, y, z) => [x, y, z - Math.abs(x) * sl] } : 0), ...o });
};
/* holder's paint over a stretch of the body, in pieces under 1.35 m high: the client leaves only the rim of a taller one in that colour */
const mark = (b, rows, z0, z1, a0 = 0, a1 = TAU) => {
  const n = Math.ceil((z0 - z1) / 1.7), m = Math.ceil((a1 - a0) / .15); let odd = 0;
  for (let k = 0; k < n; k++) {
    const p = z0 + (z1 - z0) * k / n, q = z0 + (z1 - z0) * (k + 1) / n, ys = i => [p, q].map(z => onSkin(rows, z, a0 + (a1 - a0) * i / m, 0)[1]);
    for (let i = 0, j; i < m; i = j) { let y = ys(i); for (j = i + 1; j < m; j++) { const w = [...y, ...ys(j + 1)]; if (Math.max(...w) - Math.min(...w) > 1.35) break; y = w; } skin(b, rows, p, q, a0 + (a1 - a0) * i / m, a0 + (a1 - a0) * j / m, 't', { d: .022, rough: odd++ % 2 ? .58 : .62 }); }
  }
};
const skin2 = (b, rows, z0, z1, a0, a1, col, o) => { skin(b, rows, z0, z1, a0, a1, col, o); skin(b, rows, z0, z1, PI - a1, PI - a0, col, o); };
/* window of any four-cornered shape on the skin, each corner [z, angle]: low front, high front, high back, low back */
const glass = (b, rows, s, [A, B, C, D], col = SENS, d = .012, n = 6) => {
  const L = (p, q, t) => p + (q - p) * t, st = []; for (let j = 0; j <= n; j++) { const p = []; for (let i = 0; i <= n; i++) p.push([i / n, 1]); for (let i = n; i >= 0; i--) p.push([i / n, 0]); st.push({ at: j / n, pts: s > 0 ? p : p.reverse() }); }
  return b.loft(st, 0, 0, 0, col, { crease: 1.0, warp: (u, k, v) => { const z = L(L(A[0], B[0], u), L(D[0], C[0], u), v), q = onSkin(rows, z, L(L(A[1], B[1], u), L(D[1], C[1], u), v), k > .5 ? d : -.02); return [s * q[0], q[1], z]; } });
};
/* panel break round the body, sawtoothed doors get their own */
const seam = (b, rows, z, a0, a1, col = INK, w = .012) => skin(b, rows, z + w, z - w, a0, a1, col, { d: .005 });
/* painted patch on a wing or fin: span a..c of root to tip, chord range r */
const patch = (f, b, R, T, a, c, r, col, k = .006) => f(b, [a, c].map(u => { const q = mix(R, T, u); q.t += k; return q; }), col, { r });
/* chordwise line at span u, spanwise line at chord c */
const rib = (f, b, R, T, u, r = [.02, .98], col = INK, k = .003) => patch(f, b, R, T, u - .004, u + .004, r, col, k);
const spar = (f, b, R, T, c, a, e, col = INK, w = .004) => patch(f, b, R, T, a, e, [c - w, c + w], col, .003);
/* disc painted on top of a wing, centred at span u and chord c; rings listed from the outside in */
const disc = (b, R, T, u, c, rings) => rings.forEach(([rad, col], k) => { const w = mix(R, T, u), zc = w.z - w.c * c, L = []; for (let i = 0; i <= 8; i++) { const a = PI * (i * .96 + .16) / 8, q = mix(R, T, u + Math.cos(a) * rad / Math.abs(T.x - R.x)), h = Math.sin(a) * rad; L.push({ at: q.x, pts: naca(q.z, q.c, q.t + .0095 + k * .003, q.y, -1, 0, (q.z - zc - h) / q.c, (q.z - zc + h) / q.c) }); } b.loft(L, 0, 0, 0, col, { axis: 'x', crease: 1.1 }); });
/* afterburner: petals, liner, glow */
function nozzle(b, x, y, z, r, L, o = {}) {
  lat(b, [[r * 1.04, .16], [r * 1.08, 0], [r * 1.04, -L * .3], [r * .82, -L], [r * .76, -L], [r * .92, -L * .4], [r * .88, .05]], x, y, z, o.col || NOZ, { seg: 24, crease: .4 });
  for (let i = 0; i < 12; i++) { const a = i / 12 * TAU, q = r * .97; bar(b, [x + Math.cos(a) * q * 1.08, y + Math.sin(a) * q * 1.08, z - L * .06], [x + Math.cos(a) * r * .83, y + Math.sin(a) * r * .83, z - L * .96], r * .035, NOZ2, 4); }
  b.cyl(r * .86, .02, x, y, z - L * .25, INK, { rx: HP, seg: 18 }); lat(b, [[r * .5, 0], [r * .56, -.02], [r * .5, -.04], [r * .3, -.03], [r * .25, 0]], x, y, z - L * .27, glow(0xff8a30), { seg: 16 });
}
/* bubble canopy with its bow frame; rows [z, w, yb, yt] */
function canopy(b, rows, col, frames, fcol) {
  const q = spl(rows, 4); b.loft(q.map(([z, w, yb, yt]) => fus(z, w, yb, yt, 2.1, 0, 26)), 0, 0, 0, col, { crease: 1.2 });
  for (const [z, r = .02, lean = 0] of frames) { const [, w, yb, yt] = at(q, z), pts = []; for (let i = 0; i <= 12; i++) { const a = -.1 + (PI + .2) * i / 12; pts.push([Math.cos(a) * (w / 2 + .004), (yb + yt) / 2 + Math.sin(a) * ((yt - yb) / 2 + .004), z + lean * Math.sin(a)]); } b.tube(pts, r, fcol, { seg: 5, n: 18 }); }
}
/* rotor with its own planform: stations [r, chord, sweep], coloured tip caps */
function blades(b, name, x, y, z, R, n, c, st, o = {}) {
  const d = o.dir ?? 1, dr = o.droop ?? .028, hr = o.hub ?? .2, col = o.col || [0x24272a, 0, 0, .5, 0, .5];
  b.part(name, [x, y, z], o.parent || null);
  lat(b, [[.09, -(o.mast ?? .45)], [.09, -.1], [hr * .9, -.08], [hr, -.02], [hr, .07], [hr * .62, .12], [hr * .42, .2], [.001, .22]], x, y, z, 'd', { axis: 'y', seg: 16, metal: .6, rough: .5 });
  lat(b, [[.06, -.32], [.23, -.29], [.23, -.25], [.06, -.22]], x, y, z, 'm', { axis: 'y', seg: 14 });
  const foilAt = ([r, k, sw, t = .11, lift = 0]) => ({ at: r * R, pts: naca(d * (sw - .3 * k) * c, k * c, t, .05 - dr * R * r * r + lift, d) });
  for (let i = 0; i < n; i++) {
    const a = (o.a0 ?? .4) + i * TAU / n, L = [...(o.root || [[.05, .5, 0, .4], [.11, .5, 0, .4], [.14, 1, 0, .16]]), ...st], k = L.length - (o.cap || 2);
    b.loft(L.slice(0, k + 1).map(foilAt), x, y, z, col, { axis: 'x', ry: a, crease: 1.1 }); b.loft(L.slice(k).map(foilAt), x, y, z, o.tip || 0xb9b48a, { axis: 'x', ry: a, crease: 1.1 });
    /* grips long enough go out of sight with the blades at speed (rotor.rs keeps what is within .14 of the radius) */
    const [gl, ga, gp, gk] = o.long ? [.14, .1, .16, .05] : [.09, .085, .12, .08];
    b.box(R * gl, .11, c * .6, x + Math.cos(a) * R * ga, y + .05, z - Math.sin(a) * R * ga, 'm', { ry: a, bevel: .02 }); bar(b, [x + Math.cos(a + .5) * hr * 1.1, y - .26, z - Math.sin(a + .5) * hr * 1.1], [x + Math.cos(a + .22) * R * gk, y + .02, z - Math.sin(a + .22) * R * gk], .018, 's', 5);
    b.cyl(.03, c * .7, x + Math.cos(a) * R * gp, y + .06, z - Math.sin(a) * R * gp, 's', { rx: HP, ry: a, seg: 6 });
  }
}
function tailBlades(b, x, y, z, R, n, c, s = 1, o = {}) {
  b.part('tailrotor', [x, y, z]); b.cyl(.1, .16, x + s * .02, y, z, 'd', { rz: HP, seg: 12 }); b.cyl(.05, .26, x + s * .04, y, z, 's', { rz: HP, seg: 8 });
  for (let i = 0; i < n; i++) { const a = (o.angs ? o.angs[i] : i * TAU / n) + .3; b.loft([[.06, .5, .4], [.18, 1, .14], [.82, 1, .11], [.84, 1, .11], [1, .8, .1]].map(([r, k, t]) => ({ at: r * R, pts: naca(k * c * .35, k * c, t, s * .06).map(q => [q[1], q[0]]) })), x, y, z, [0x26292c, 0, 0, .5, 0, .5], { axis: 'y', rx: a, crease: 1.1 }); }
}
/* pylon from the wing down to a store */
const pylon = (b, x, y, z, L, h, col, t = .05) => cv(b, [[x - t, y, z + L * .5], [x + t, y, z + L * .5], [x - t, y, z - L * .5], [x + t, y, z - L * .5], [x - t, y - h, z + L * .32], [x + t, y - h, z + L * .32], [x - t, y - h, z - L * .42], [x + t, y - h, z - L * .42]], col, { bv: .012 });
/* wheel with a plain treaded tyre for aircraft */
const wheel = (b, x, y, z, r, w) => { lat(b, [[r * .5, -w * .44], [r * .84, -w / 2], [r * .97, -w * .34], [r, -w * .1], [r, w * .1], [r * .97, w * .34], [r * .84, w / 2], [r * .5, w * .44]], x, y, z, RUB, { axis: 'x', seg: 18, crease: .9 }); lat(b, [[.001, -w * .42], [r * .3, -w * .5], [r * .52, -w * .3], [r * .52, w * .3], [r * .3, w * .5], [.001, w * .42]], x, y, z, CHROME, { axis: 'x', seg: 12, crease: .5 }); };

/* ---------------------------------------------------------------- jets */
/* F-35: one fat engine body, clipped wing, canted fins. stovl = the B: humped lift-fan bay behind a short canopy, stores under the wings.
   Outline solved from three photos (below, side, above); .54 units a metre */
function f35x(b, stovl) {
  const G1 = A(0x62686c, .45, .5), G2 = A(0x474d52, .4, .5), G3 = A(0x363c41, .4, .5), GE = A(0x858c90, .4, .48), Y = .63;
  const fr = spl([[4.21, .03, .02, .02, .62, 1.5], [3.9, .35, .14, .14, .62, 1.55], [3.43, .59, .25, .22, Y, 1.65], [3.0, .72, .33, .29, Y, 1.75], [2.5, .84, .4, .32, Y, 1.85], [1.8, 1.04, .5, .35, Y, 1.95], [1.0, 1.2, .58, .4, Y, 2.1], [0, 1.28, .59, .46, Y, 2.2], [-1.2, 1.22, .55, .46, Y, 2.2], [-2.0, 1.06, .5, .48, Y, 2.2], [-2.5, .92, .43, .41, .66, 2.2], [-2.88, .78, .35, .36, .73, 2.1]]);
  hull(b, fr.filter(q => q[0] >= 3.42), GE); hull(b, fr.filter(q => q[0] <= 3.44), G1); skin(b, fr, 3.46, 3.39, .04, PI - .04, G3, { d: .006, slant: -.3 });
  const sl = spl([[1.4, 1.6, .16, .34, Y, 2.3, 4], [1.0, 1.78, .27, .39, Y, 2.3, 4], [.2, 1.86, .34, .43, Y, 2.3, 4], [-.6, 1.94, .36, .44, Y, 2.3, 4], [-1.6, 1.94, .35, .43, Y, 2.3, 4], [-2.3, 1.84, .3, .38, Y, 2.3, 4], [-2.75, 1.66, .22, .26, Y, 2.3, 4]]); hull(b, sl, G1);
  /* canopy: long and faired on the A, chopped short on the B */
  canopy(b, stovl ? [[3.2, .07, .9, .97], [2.96, .42, .87, 1.11], [2.65, .61, .88, 1.28], [2.3, .67, .91, 1.38], [1.98, .6, .97, 1.36], [1.84, .44, 1.0, 1.31]] : [[3.2, .07, .9, .97], [2.96, .42, .87, 1.11], [2.65, .61, .88, 1.28], [2.35, .67, .91, 1.37], [2.0, .65, .95, 1.365], [1.6, .5, 1.02, 1.33], [1.36, .32, 1.06, 1.28]], [0x20262c, 0, 0, .95, 0, .08], [[2.64, .02, -.05]], G3); b.box(.28, .36, .15, 0, 1.04, 2.08, 'k', { rx: -.2, bevel: .04 }); b.sph(.1, 0, 1.18, 2.22, 0x4a5244, { seg: 10 });
  if (stovl) {
    /* lift-fan bay: broad hump, two-piece door outlined in black, auxiliary intake louvres behind it */
    const hp = spl([[1.88, .6, .17, .3, 1.13, 2.6], [1.5, .86, .29, .3, 1.13, 2.8], [1.0, .94, .33, .3, 1.12, 3], [.4, .94, .3, .3, 1.11, 3], [-.3, .84, .22, .3, 1.08, 2.8], [-1.6, .66, .14, .3, 1.06, 2.6], [-2.9, .44, .05, .2, .98, 2.4]]); hull(b, hp, G1);
    skin(b, hp, 1.62, .42, HP - .95, HP - .02, G2, { d: .012 }); skin(b, hp, 1.62, .42, HP + .02, HP + .95, G2, { d: .012 }); seam(b, hp, 1.64, .55, PI - .55, INK, .018); seam(b, hp, .4, .55, PI - .55, INK, .018); skin(b, hp, 1.6, .44, HP - .025, HP + .025, INK, { d: .014 });
    skin(b, hp, .3, -.42, HP - .8, HP + .8, HOLE, { d: .008 }); for (let i = 0; i < 6; i++) skin(b, hp, .28 - i * .12, .22 - i * .12, HP - .8, HP + .8, GE, { d: .035 }); skin(b, hp, .33, .29, HP - .86, HP + .86, G2, { d: .03 }); skin(b, hp, -.42, -.46, HP - .86, HP + .86, G2, { d: .03 }); skin(b, hp, -1.0, -1.6, HP - .8, HP + .8, 't', { d: .012 });
  } else {
    const hp = spl([[1.45, .48, .16, .3, 1.13, 2.6], [.75, .66, .19, .3, 1.12, 2.6], [-.4, .7, .13, .3, 1.1, 2.6], [-1.8, .6, .12, .3, 1.07, 2.6], [-2.9, .44, .04, .2, .98, 2.4]]); hull(b, hp, G1); skin(b, hp, .9, -1.8, HP - .9, HP + .9, G2, { d: .01 }); skin(b, hp, .5, -.1, HP - .5, HP + .5, GE, { d: .02, slant: .3 }); seam(b, hp, -.8, .5, PI - .5, G3);
  }
  cvm(b, [[.14, .42, 3.36], [.14, .36, 3.02], [.08, .31, 3.26], [.08, .3, 3.02]], SENS, { bv: .008 }); skin2(b, sl, .8, -.3, .45, .95, G2, { d: .01, slant: .15 });
  b.sym(s => {
    /* intake: upper outer corner furthest forward, lower lip raked back, smooth bump on the body side */
    cv(b, [[.44, .87, 1.8], [.79, .84, 1.88], [.93, .62, 1.55], [.82, .27, 1.3], [.46, .25, 1.4], [.44, .92, .7], [.84, .88, .7], [.95, .62, .7], [.86, .22, .7], [.46, .2, .7]].map(q => [s * q[0], q[1], q[2]]), G1, { bv: .012 }); pane(b, [[s * .52, .32, 1.445], [s * .79, .335, 1.375], [s * .8, .76, 1.83], [s * .52, .8, 1.785]], 0, 1, 0, 1, { col: HOLE, fcol: GE, fw: .03, fh: .02, h: .012, in: [s * .66, .56, .9] }); b.sph(.13, s * .47, .58, 1.72, G2, { seg: 14, sz: 1.6 });
    const R = { x: s * .88, y: .66, z: .1, c: 2.61, t: .05 }, T = { x: s * 2.86, y: .64, z: -1.33, c: .81, t: .045 }, K = mix(R, T, .8), K0 = mix(R, T, .06);
    foil(b, [R, K], G1, { r: [.085, .74] }); foil(b, [R, K0], G1, { r: [0, .085] }); foil(b, [K0, K], GE, { r: [0, .078] }); foil(b, [R, K0], G1, { r: [.74, 1] }); foil(b, [K0, K], G2, { r: [.75, 1] }); foil(b, [mix(R, T, .803), T], 't'); patch(foil, b, R, T, .14, .46, [.2, .56], G2); patch(foil, b, R, T, .54, .76, [.3, .66], G2); rib(foil, b, R, T, .5, [.09, .74], G3); b.box(.04, .04, .1, s * 2.88, .64, -1.6, s > 0 ? RED : GRN); 
    const SR = { x: s * .86, y: .72, z: -2.56, c: 1.61, t: .04 }, ST = { x: s * 1.81, y: .75, z: -3.23, c: .73, t: .04 }; foil(b, [{ x: s * .53, y: .72, z: -3.3, c: .92, t: .05 }, { x: s * .87, y: .72, z: -3.3, c: .87, t: .05 }], G1); cv(b, [-1, 1].flatMap(k => [[.5, .63 + k * .2, -2.3], [.93, .66 + k * .14, -2.3], [.55, .72 + k * .07, -3.5], [.84, .72 + k * .05, -3.5]]).map(q => [s * q[0], q[1], q[2]]), G1, { bv: .025 }); foil(b, [SR, ST], G1, { r: [.07, 1] }); foil(b, [SR, ST], GE, { r: [0, .065] }); patch(foil, b, SR, ST, .2, .74, [.3, .72], G2);
    const FR = { y: .82, x: s * .74, z: -1.98, c: 1.27, t: .055 }, FT = { y: 1.92, x: s * 1.155, z: -3.1, c: .665, t: .05 }, FK = mix(FR, FT, .6); fin(b, [FR, FK], G1, { r: [.06, .7] }); fin(b, [FR, FK], GE, { r: [0, .055] }); fin(b, [FR, FK], G2, { r: [.71, 1] }); fin(b, [mix(FR, FT, .605), FT], 't', { r: [0, .7] }); fin(b, [mix(FR, FT, .605), FT], G2, { r: [.71, 1] }); patch(fin, b, FR, FT, .1, .42, [.2, .58], G2);
    b.box(.4, .014, 1.9, s * .28, .168, -.35, G2);
    if (stovl) {
      { const w = mix(R, T, .34); pylon(b, w.x, w.y - .06, -1.0, 1.1, .2, G2); lat(b, [[.001, -1.0], [.09, -.98], [.14, -.7], [.15, .3], [.11, .62], [.07, .74], [.07, .9], [.04, .96], [.001, .97]], w.x, w.y - .4, -1.0, A(0x5c6650, .1), { seg: 14, crease: .8 }); for (const a of [PI / 4, -PI / 4]) { b.box(.62, .02, .24, w.x, w.y - .4, -1.88, A(0x5c6650, .1), { rz: a }); b.box(.4, .02, .16, w.x, w.y - .4, -.24, G2, { rz: a }); } b.cyl(.05, .03, w.x, w.y - .4, -.02, SENS, { rx: HP, seg: 10 }); }
      { const w = mix(R, T, .66); pylon(b, w.x, w.y - .04, -1.4, .8, .12, G2); missile(b, w.x, w.y - .22, -2.25, 1.8, .05, A(0xd6d8d4, .1), [[.0, 3.8, .1], [.8, 2.6, .05]], G3); }
    }
  });
  nozzle(b, 0, .75, -2.82, .34, .72);
  b.meta.muzzle = [.3, .16, .5]; b.meta.muzzle2 = [-.3, .16, .5]; b.meta.mh = 2.4; b.meta.exhaust = [[0, .75, -3.54]];
}

Object.assign(JET, {
  /* Eurofighter Typhoon: small foreplanes ahead of a cropped delta set low on the body, smiling chin intake, one tall fin right aft.
     Outline solved from three photos (side, below, dead front); .655 units a metre */
  typhoon2(b) {
    const RND = [[.36, A(0x2f4a78, .1)], [.15, A(0xb03a34, .1)]], G1 = A(0x98a1a8), G2 = A(0x7a848c), G3 = A(0x59636b), GL = A(0xb4bcc2), MIS = A(0xd6d8d4, .1), DK = A(0x3a4248);
    const fr = spl([[5.3, .03, .015, .015, .6, 2], [5.05, .18, .1, .08, .62, 2], [4.55, .43, .23, .2, .67, 2.1], [3.9, .64, .33, .29, .75, 2.2], [3.5, .72, .36, .33, .8, 2.4], [2.6, .88, .4, .42, .84, 2.6], [1.8, 1.06, .44, .5, .86, 2.6], [.8, 1.27, .47, .52, .86, 2.8], [0, 1.34, .46, .54, .86, 2.8], [-1.2, 1.45, .42, .54, .84, 2.8], [-2.4, 1.52, .38, .5, .8, 2.8], [-3.1, 1.46, .36, .42, .75, 2.6], [-3.62, 1.28, .34, .33, .7, 2.5]]);
    hull(b, fr.filter(q => q[0] >= 3.9), GL); hull(b, fr.filter(q => q[0] <= 3.9), G1);
    /* humped spine from the canopy to the fin, airbrake panel */
    const sp = spl([[1.95, .4, .2, .3, 1.18, 2.4], [1.25, .52, .27, .3, 1.18, 2.4], [.5, .54, .2, .3, 1.17, 2.5], [-.3, .48, .13, .3, 1.16, 2.5], [-1.1, .4, .1, .3, 1.15, 2.5], [-2.3, .32, .1, .3, 1.13, 2.4], [-3.4, .26, .1, .2, 1.1, 2.3], [-4.2, .18, .1, .2, 1.08, 2.2]]); hull(b, sp, G1);
    skin(b, sp, 1.05, -.2, HP - .6, HP + .6, G2, { d: .008 }); seam(b, sp, -.5, .3, PI - .3); seam(b, sp, -1.8, .3, PI - .3);
    canopy(b, [[3.64, .1, 1.08, 1.15], [3.38, .42, 1.04, 1.34], [3.0, .6, 1.02, 1.51], [2.5, .66, 1.05, 1.61], [2.1, .62, 1.1, 1.6], [1.6, .48, 1.16, 1.53], [1.2, .3, 1.22, 1.45]], [0x39474f, 0, 0, .95, 0, .08], [[2.88, .022, -.06]], G2);
    b.sph(.055, .15, 1.13, 3.68, SENS, { seg: 10 }); for (const z of [3.76, 4.55]) seam(b, fr, z, 0, TAU - .001);
    skin2(b, fr, 3.2, 2.5, -.1, .3, G2, { d: .006 }); skin2(b, fr, .4, -.8, .35, .75, G2, { d: .006 });
    /* the intake: a wide box slung under the body, lower lip curved into a smile, splitter down the middle */
    const sm = (z, w, yt, yb, up) => { const p = [], m = 10; for (let i = 0; i <= m; i++) { const u = 1 - 2 * i / m; p.push([u * w / 2 * (1 - .05 * Math.abs(u) ** 6), yb + up * Math.abs(u) ** 2.2]); } for (let i = 0; i <= 5; i++) p.push([(-1 + 2 * i / 5) * w / 2 * .98, yt]); return { at: z, pts: p }; };
    b.loft([sm(2.22, 1.12, .52, .04, .13), sm(2.1, 1.2, .55, -.01, .14), sm(1.4, 1.26, .6, 0, .15), sm(.2, 1.3, .6, .03, .16), sm(-1.6, 1.32, .5, .12, .13), sm(-2.8, 1.24, .5, .25, .08)], 0, 0, 0, G1, { crease: .8 });
    b.sym(s => { const p = sm(0, 1.0, .47, .08, .125).pts.filter(q => q[0] * s > .035 || Math.abs(q[0]) < .001).map(q => [Math.abs(q[0]) < .001 ? s * .035 : q[0], q[1]]); b.loft([{ at: 2.16, pts: p }, { at: 2.232, pts: p }], 0, 0, 0, HOLE); });
    cvm(b, [[.5, .55, 2.5], [.57, .59, 1.8], [.5, .51, 2.48], [.57, .51, 1.8]], G2, { bv: .01 }); b.box(.05, .38, .3, 0, .28, 2.15, G1);
    b.sym(s => {
      const R = { x: s * .5, y: .46, z: 1.73, c: 4.83, t: .04 }, T = { x: s * 3.42, y: .46, z: -2.1, c: 1.0, t: .04 }, K0 = mix(R, T, .1), K1 = mix(R, T, .52), K = mix(R, T, .868);
      /* delta wing: slats, two elevons, access panels */
      foil(b, [R, K], G1, { r: [.05, .8] }); foil(b, [R, K0], G1, { r: [0, .05] }); foil(b, [mix(R, T, .16), K], GL, { r: [0, .048] }); foil(b, [R, mix(R, T, .16)], G1, { r: [0, .05] });
      foil(b, [R, K0], G1, { r: [.8, 1] }); foil(b, [mix(R, T, .11), mix(R, T, .5)], G2, { r: [.808, 1] }); foil(b, [K1, K], G2, { r: [.808, 1] }); foil(b, [mix(R, T, .872), T], 't');
      patch(foil, b, R, T, .14, .44, [.3, .62], G2); patch(foil, b, R, T, .52, .82, [.26, .66], G2); rib(foil, b, R, T, .48, [.06, .8], G3); spar(foil, b, R, T, .18, .1, .95, G3); 
      for (const u of [.2, .42, .62, .86]) { const w = mix(R, T, u); b.box(.07, .07, w.c * .22, w.x, w.y - w.t * w.c * .3 - .02, w.z - w.c * .84, G2, { bevel: .015 }); }
      /* wingtip pods in the team colour */
      lat(b, [[.001, .77], [.05, .68], [.09, .5], [.105, .26], [.105, -.5], [.075, -.72], [.001, -.79]], s * 3.51, .48, -2.5, 't', { seg: 14, crease: 1 }); lat(b, [[.001, .78], [.052, .68], [.072, .58], [.001, .57]], s * 3.51, .48, -2.5, DK, { seg: 12, crease: 1 }); b.box(.03, .04, .08, s * 3.61, .5, -2.3, s > 0 ? RED : GRN);
      /* foreplanes: close to the nose, drooped */
      const CR = { x: s * .3, y: .69, z: 3.8, c: .92, t: .05 }, CT = { x: s * 1.28, y: .55, z: 2.91, c: .28, t: .05 }; foil(b, [CR, CT], G1, { r: [.12, 1] }); foil(b, [CR, CT], GL, { r: [0, .12] }); patch(foil, b, CR, CT, .25, .8, [.36, .82], G2); b.cyl(.08, .1, s * .38, .68, 3.32, G2, { rz: HP, seg: 12 });
      /* strakes behind the cockpit, nozzles */
      foil(b, [{ x: s * .4, y: .98, z: 2.5, c: .85, t: .05 }, { x: s * .56, y: 1.03, z: 2.2, c: .48, t: .05 }], G2); nozzle(b, s * .335, .68, -3.56, .3, .82);
      /* Meteor missiles tucked under the body edge, a triple rack of Brimstone inboard, Meteor and short-range missile outboard */
      for (const z of [-.2, -2.6]) missile(b, s * .6, .08, z - .3, 2.0, .06, MIS, [[.0, 3.2, .12], [.52, 2.6, .1]], G3);
      { const w = mix(R, T, .3); pylon(b, w.x, w.y - .06, -.4, 1.4, .22, G2); b.box(.42, .06, .9, w.x, w.y - .3, -.36, G3, { bevel: .015 }); for (const [dx, dy] of [[-.2, -.4], [.2, -.4], [0, -.54]]) missile(b, w.x + dx, w.y + dy, -.95, 1.35, .062, DK, [[.02, 2.8, .12], [.6, 2.4, .1]], MIS); }
      { const w = mix(R, T, .56); pylon(b, w.x, w.y - .05, -1.0, 1.0, .16, G2); missile(b, w.x, w.y - .3, -2.05, 2.3, .062, MIS, [[.0, 3.6, .12], [.5, 3, .1]], G3); }
      { const w = mix(R, T, .82); pylon(b, w.x, w.y - .04, -1.7, .7, .1, G2); missile(b, w.x, w.y - .2, -2.55, 1.75, .045, MIS, [[.0, 4.2, .1], [.8, 3, .05]], DK); }
    });
    /* tall fin: cooling scoop at its root, dielectric cap, rudder, a wide team band */
    const FR = { y: 1.12, x: 0, z: -1.92, c: 2.24, t: .055 }, FT = { y: 3.04, x: 0, z: -4.6, c: .53, t: .05 };
    fin(b, [FR, mix(FR, FT, .92)], G1, { r: [0, .74] }); fin(b, [FR, mix(FR, FT, .92)], G2, { r: [.748, 1] }); fin(b, [mix(FR, FT, .92), FT], G3); fin(b, [mix(FR, FT, .55), mix(FR, FT, .9)].map(q => ({ ...q, t: q.t + .012 })), 't', { r: [.03, .72] }); rib(fin, b, FR, FT, .3, [.02, .74]);
    b.loft([[-2.02, .17, 1.12, 1.42], [-2.14, .21, 1.12, 1.45], [-2.95, .14, 1.12, 1.42]].map(q => fus(...q, 3, 0, 12)), 0, 0, 0, G2, { crease: .8 }); b.box(.13, .15, .02, 0, 1.31, -2.015, HOLE);
    b.box(.13, .12, .5, 0, 1.14, -4.22, G2, { bevel: .025 }); b.box(.05, .05, .05, 0, 1.15, -4.49, WHT);
    b.meta.muzzle = [1.38, .06, .5]; b.meta.muzzle2 = [-1.38, .06, .5]; b.meta.mh = 2.6; b.meta.exhaust = [[.335, .68, -4.4], [-.335, .68, -4.4]];
  },
  /* F-22: gold canopy, chined nose, diamond wing and tail, two tall canted fins, flat slit nozzles */
  raptor2(b) {
    const G1 = A(0xa3a8aa, .2, .45), G2 = A(0x505659, .2, .5), G3 = A(0x404447, .2, .5), GE = A(0xc6cacc, .2, .45), Y = .64, LN = G3;
    /* chined forebody flowing into the spine; radome a shade lighter */
    const fr = spl([[4.99, .03, .02, .02, .59, 1.5], [4.7, .27, .1, .11, .6, 1.55], [4.46, .47, .17, .2, .61, 1.6], [4.2, .61, .23, .27, .62, 1.6], [3.8, .7, .31, .34, .63, 1.6], [3.25, .84, .38, .38, Y, 1.6], [2.65, .9, .44, .4, Y, 1.7], [2.1, .92, .47, .4, Y, 1.85], [1.4, .94, .48, .4, Y, 2], [.6, .9, .46, .4, Y, 2], [-.4, .8, .43, .33, Y, 2], [-1.4, .66, .4, .3, Y, 2], [-2.4, .46, .33, .26, Y, 2], [-3.1, .22, .2, .18, Y, 2]]);
    hull(b, fr.filter(q => q[0] >= 4.19), GE); hull(b, fr.filter(q => q[0] <= 4.21), G1); skin(b, fr, 4.21, 4.15, .04, PI - .04, LN, { d: .006, slant: -.3 });
    /* wide engine slab under it */
    const sl = spl([[1.98, 1.96, .05, .34, .62, 2.3, 4], [1.5, 2.06, .18, .43, Y, 2.3, 4], [.54, 2.26, .33, .46, Y, 2.3, 4], [-.6, 2.34, .37, .46, Y, 2.3, 4], [-2.0, 2.24, .35, .44, Y, 2.3, 4], [-2.8, 2.02, .3, .36, Y, 2.3, 4], [-3.15, 1.9, .27, .28, Y, 2.3, 4]]); hull(b, sl, G1);
    canopy(b, [[3.74, .06, .88, .94], [3.4, .4, .86, 1.13], [3.0, .57, .87, 1.29], [2.6, .61, .9, 1.35], [2.2, .56, .93, 1.29], [1.82, .34, .96, 1.16]], [0xc8942a, 0, 0, .95, 0, .08], [[3.36, .02, -.05], [2.08, .018, 0]], G3);
    b.box(.24, .1, .3, 0, .96, 3.24, 'k', { bevel: .03 }); b.box(.3, .4, .16, 0, 1.06, 2.42, 'k', { rx: -.2, bevel: .04 }); b.sph(.1, 0, 1.17, 2.6, 0x4a5244, { seg: 10 });
    /* darker saddle down the back, sawtooth panels, refuelling door, spine lights */
    skin(b, fr, 1.45, -1.9, HP - .5, HP + .5, G2, { d: .012 }); skin2(b, sl, .95, .1, .5, 1.05, G2, { d: .012 }); skin2(b, sl, -.1, -1.9, .42, 1.02, G2, { d: .01, slant: -.1 }); seam(b, fr, .35, .5, PI - .5, LN); seam(b, fr, -.75, .5, PI - .5, LN); b.box(.2, .02, .34, 0, 1.105, .8, G3, { rx: .05 }); for (const z of [2.9, 2.2]) { seam(b, fr, z, .03, .75, LN, .01); seam(b, fr, z, PI - .75, PI - .03, LN, .01); }
    b.sym(s => {
      /* caret intakes: raked trapezoid mouth, light lip, deep black throat */
      const up = [[s * .42, .72, 2.5], [s * .985, .6, 2.0]], lo = [[s * .42, .24, 2.2], [s * .9, .2, 1.72]];
      cv(b, [...up, ...lo, [s * .42, .21, 1.1], [s * .42, .78, 1.1], [s * .98, .2, 1.1], [s * 1.07, .68, 1.1]], G1, { bv: .012 });
      const q = [[s * .5, .285, 2.17], [s * .86, .25, 1.79], [s * .93, .56, 1.99], [s * .5, .655, 2.37]]; pane(b, q, 0, 1, 0, 1, { col: HOLE, fcol: GE, fw: .035, fh: .02, h: .006, in: [s * .7, .48, 1] });
      /* nacelle bulges and nozzles: upper and lower wedge flaps with sawtooth lips, hot throat between */
      b.loft(spl([[-.7, .4, .72, .94], [-1.8, .62, .72, 1.02], [-2.5, .62, .72, 1.0], [-3.0, .54, .7, .95]], 2).map(r => fus(...r, 2.8, s * .35, 20)), 0, 0, 0, G1, { crease: 1.0 }); b.loft(spl([[-1.7, .42, .8, 1.035], [-2.5, .44, .8, 1.02], [-2.94, .4, .8, .98]], 2).map(r => fus(...r, 3, s * .35, 16)), 0, 0, 0, G2, { crease: 1.0 });
      const X = [s * .1, s * .59], N = s * .345; cv(b, X.flatMap(x => [[x, .95, -2.9], [x, .82, -2.9], [x, .74, -3.57], [x, .7, -3.57]]).concat([[N, .72, -3.78], [N, .69, -3.78]]), NOZ, { bv: .012 }); cv(b, X.flatMap(x => [[x, .38, -2.9], [x, .48, -2.9], [x, .56, -3.48], [x, .53, -3.48]]).concat([[N, .55, -3.68], [N, .52, -3.68]]), NOZ, { bv: .012 });
      for (const dx of [-.24, .24]) cv(b, [-.015, .015].flatMap(t => [[N + dx + t, .4, -2.9], [N + dx + t, .92, -2.9], [N + dx + t, .74, -3.5], [N + dx + t, .55, -3.42]]), NOZ2, { bv: .006 }); b.box(.46, .36, .04, N, .65, -2.96, HOLE); b.box(.4, .2, .03, N, .65, -3.0, glow(0xff8a30)); for (let i = 0; i < 3; i++) b.box(.014, .02, .5, s * (.21 + i * .135), .838, -3.24, G3, { rx: -.304 });
      /* tail boom out to the stabilator hinge */
      b.loft([{ at: -2.7, pts: S.rr(.42, .34, .12, Y, s * .8) }, { at: -3.6, pts: S.rr(.36, .2, .07, Y, s * .8) }, { at: -4.24, pts: S.rr(.26, .06, .02, Y, s * .8) }], 0, 0, 0, G1, { crease: 1 });
      /* wing: light leading-edge flap, separate flaperon and aileron, dark mid panels, big team tip */
      const R = { x: s * 1.13, y: Y, z: .55, c: 3.77, t: .045 }, T = { x: s * 3.08, y: .59, z: -1.21, c: 1.42, t: .045 }, V = { x: s * 3.55, y: .57, z: -1.63, c: .58, t: .04 }, K = mix(R, T, .93), K0 = mix(R, T, .06), KM = mix(R, T, .53);
      foil(b, [R, K], G1, { r: [.075, .77] }); foil(b, [R, K0], G1, { r: [0, .075] }); foil(b, [K0, K], GE, { r: [0, .068] }); foil(b, [R, K0], G1, { r: [.77, 1] }); foil(b, [K0, mix(R, T, .52)], G2, { r: [.778, 1] }); foil(b, [KM, K], G2, { r: [.778, 1] }); foil(b, [mix(R, T, .935), T, V], 't');
      patch(foil, b, R, T, .06, .44, [.14, .52], G2); patch(foil, b, R, T, .5, .84, [.2, .7], G2); patch(foil, b, R, T, .1, .3, [.56, .72], GE, .005); rib(foil, b, R, T, .525, [.08, .76], LN); spar(foil, b, R, T, .53, .06, .46, LN); b.box(.04, .04, .1, s * 3.56, .57, -1.85, s > 0 ? RED : GRN);
      /* stabilators and fins */
      const SI = { x: s * .98, y: .62, z: -2.76, c: 1.77, t: .04 }, SR = { x: s * 1.46, y: .62, z: -3.2, c: 1.75, t: .04 }, ST = { x: s * 2.31, y: .62, z: -3.97, c: .69, t: .035 }; foil(b, [SI, SR], G1, { r: [.07, 1] }); foil(b, [SI, SR], GE, { r: [0, .065] }); foil(b, [SR, ST], G1, { r: [.07, 1] }); foil(b, [SR, ST], GE, { r: [0, .065] }); patch(foil, b, SR, ST, .16, .74, [.3, .74], G2);
      const FR = { y: .84, x: s * .775, z: -1.81, c: 2.13, t: .05 }, FT = { y: 2.17, x: s * 1.566, z: -2.54, c: .69, t: .045 }, FK = mix(FR, FT, .62); fin(b, [FR, FK], G1, { r: [.06, .7] }); fin(b, [FR, FK], GE, { r: [0, .055] }); fin(b, [FR, FK], G2, { r: [.71, 1] }); fin(b, [mix(FR, FT, .625), mix(FR, FT, .94)], 't', { r: [0, .7] }); fin(b, [mix(FR, FT, .625), mix(FR, FT, .94)], G2, { r: [.71, 1] }); fin(b, [mix(FR, FT, .942), FT], G3); patch(fin, b, FR, FT, .1, .46, [.2, .58], G2); patch(fin, b, FR, FT, .5, .56, [.12, .5], [0xcfd88a, 0, 0, 0, .4, .5]);
      /* belly: weapon bay doors with toothed edges */
      cv(b, [[.05, 1.0], [.5, 1.0], [.05, 1.2], [.05, -1.1], [.5, -1.1], [.5, 1.1]].flatMap(([x, z]) => [[s * x, .2, z], [s * x, .165, z]]), G2, { bv: .006 });
    });
    b.box(.17, .2, .9, 0, .68, -3.2, G2, { bevel: .04 }); b.box(.04, .03, .08, 0, .785, -3.56, WHT);
    b.meta.muzzle = [.8, .3, 1.6]; b.meta.muzzle2 = [-.8, .3, 1.6]; b.meta.mh = 2.5; b.meta.exhaust = [[.345, .63, -3.75], [-.345, .63, -3.75]];
  },
  f35a2(b) { f35x(b); },
  f35b2(b) { f35x(b, 1); },
  /* YFQ-44: slim uncrewed jet, no canopy, chin scoop, mid-set swept wings and tailplanes, one tall fin */
  fury2(b) {
    const F1 = A(0xa9b0b4, .3), F2 = A(0x838b91, .3), F3 = A(0x4b5359, .35), BLK = A(0x23282c, .4, .4), MIS = A(0xd8d9d4, .1);
    const fr = spl([[3.35, .02, .02, .02, .66, 2], [3.15, .2, .1, .1, .66, 2], [2.6, .46, .22, .2, .66, 2.1], [1.9, .66, .3, .28, .66, 2.2], [1.1, .8, .37, .34, .66, 2.4], [0, .88, .42, .4, .66, 2.5], [-1.2, .84, .42, .4, .66, 2.4], [-2.2, .68, .34, .32, .66, 2.2], [-2.9, .52, .27, .26, .66, 2]]); hull(b, fr.filter(q => q[0] >= 2.6), F3); hull(b, fr.filter(q => q[0] <= 2.6), F1);
    /* sensor windows where a cockpit would be, spine doors, team band */
    skin(b, fr, 2.5, 1.86, HP - .62, HP + .62, BLK, { d: .012, slant: .5 }); skin(b, fr, 1.5, .5, HP - .5, HP + .5, F2, { d: .01 }); skin(b, fr, -.5, -1.0, .05, PI - .05, 't', { d: .012 }); skin2(b, fr, 1.2, .4, -.1, .5, F2, { d: .008 }); for (const z of [1.7, .2, -1.6]) seam(b, fr, z, 0, TAU - .01, F3); b.sph(.075, .0, .92, 2.62, SENS, { seg: 12 });
    b.box(.03, .16, .22, 0, 1.12, .2, F3); b.box(.03, .14, .2, 0, .2, -1.2, F3); b.cyl(.01, .4, 0, .66, 3.5, 'm', { rx: HP, seg: 5 });
    /* chin intake */
    b.loft([[1.75, .62, .3, .06, 3], [1.6, .7, .4, .02, 3], [.6, .74, .5, .08, 3], [-.8, .5, .5, .22, 2.6]].map(([z, w, yt, yb, e]) => fus(z, w, yb, yt, e, 0, 20)), 0, 0, 0, F2, { crease: .8 }); b.loft([[1.76, .52, .26, .1, 3], [1.71, .52, .26, .1, 3]].map(([z, w, yt, yb, e]) => fus(z, w, yb, yt, e, 0, 16)), 0, 0, 0, HOLE);
    b.sym(s => {
      const R = { x: s * .32, y: .64, z: 1.15, c: 2.15, t: .05 }, T = { x: s * 2.7, y: .58, z: -.95, c: .72, t: .05 }, K = mix(R, T, .8), K0 = mix(R, T, .1);
      foil(b, [R, K], F1, { r: [.07, .76] }); foil(b, [R, K], BLK, { r: [0, .065] }); foil(b, [R, K0], F1, { r: [.76, 1] }); foil(b, [K0, K], F2, { r: [.768, 1] }); foil(b, [K, T], 't'); patch(foil, b, R, T, .2, .66, [.26, .6], F2); rib(foil, b, R, T, .44, [.08, .76], F3);
      { const w = mix(R, T, .46); pylon(b, w.x, w.y - .03, -.1, .9, .14, F3); missile(b, w.x, w.y - .27, -1.2, 2.2, .07, MIS, [[.0, 3.4, .12], [.5, 3.4, .12]], F3); }
      const SR = { x: s * .22, y: .72, z: -1.75, c: 1.15, t: .05 }, ST = { x: s * 1.5, y: .84, z: -2.7, c: .48, t: .05 }; foil(b, [SR, ST], F1, { r: [.07, .68] }); foil(b, [SR, ST], BLK, { r: [0, .065] }); foil(b, [SR, ST], F2, { r: [.69, 1] });
    });
    const FR = { y: .96, x: 0, z: -1.0, c: 1.9, t: .06 }, FT = { y: 2.35, x: 0, z: -2.45, c: .66, t: .05 }, FK = mix(FR, FT, .5); fin(b, [FR, FK], F1, { r: [.05, .7] }); fin(b, [FR, FK], BLK, { r: [0, .05] }); fin(b, [FR, FK], F2, { r: [.71, 1] }); fin(b, [FK, FT], 't');
    nozzle(b, 0, .66, -2.85, .27, .5); b.meta.muzzle = [1.4, .34, .9]; b.meta.muzzle2 = [-1.4, .34, .9]; b.meta.mh = 2.1; b.meta.exhaust = [[0, .66, -3.35]];
  },
});

/* ---------------------------------------------------------------- helicopters */
/* AH-64E: stepped flat-glass cockpits, shoulder engines, stub wings. uk = mast radar, sixteen missiles, striped paint; else rocket pods and air-to-air tips */
/* Apache, metres from the ground up: 14.6 m rotor, 15 m from sight to tailplane, 5.2 m stub wings. uk = E with the mast radar; without it the common radar-less fit */
function ah64(b, uk) {
  const OD2 = A(0x565d46, .1, .6), DK = A(0x2b2f2c, .3, .5), CAP = A(0xb9b08a, .1, .5), C1 = 1.72;
  const fr = spl([[4.72, .34, .16, .2, 1.56, 3, 3], [4.45, .56, .32, .36, 1.6, 3.4, 3.4], [3.9, .86, .4, .52, 1.68, 4, 4], [3.0, 1.06, .48, .64, C1, 4, 4], [1.5, 1.12, .6, .68, C1, 4, 4], [.6, 1.12, .62, .68, C1, 3.2, 4], [-1.5, 1.08, .62, .66, C1, 2.6, 3.6], [-2.8, 1.06, .72, .64, 1.7, 2.6, 3], [-3.8, .98, .66, .6, 1.62, 2.6, 2.8], [-5.8, .74, .43, .44, 1.51, 2.6, 2.6], [-7.8, .48, .27, .25, 1.45, 2.6, 2.6], [-8.7, .3, .2, .15, 1.44, 2.4, 2.4]], 2); hull(b, fr, 'p');
  /* cockpits: flat panes in a heavy frame, rear seat higher */
  const C = [[[.42, 2.06, 3.8], [.34, 2.24, 3.7]], [[.54, 2.1, 3.1], [.31, 2.84, 2.74]], [[.56, 2.16, 2.42], [.32, 2.98, 2.4]], [[.57, 2.18, 2.2], [.33, 3.06, 2.16]], [[.58, 2.24, 1.62], [.34, 3.2, 1.36]]]; for (let i = 0; i < 4; i++) cvm(b, [...C[i], ...C[i + 1]].concat([[.36, 1.95, C[i][0][2] - .1], [.36, 1.95, C[i + 1][0][2]]]), SENS, { bv: .008 });
  b.sym(s => { const q = p => [s * p[0], p[1], p[2]]; for (const k of [0, 1]) rail(b, C.map(c => q(c[k])), .038, 'p', 6); C.forEach(c => bar(b, q(c[0]), q(c[1]), .036, 'p', 6));  }); for (const c of C) bar(b, [-c[1][0], c[1][1], c[1][2]], [c[1][0], c[1][1], c[1][2]], .036, 'p', 6); bar(b, [-.42, 2.1, 3.72], [.42, 2.1, 3.72], .042, 'p', 6);
  /* target sight drum with day and night windows, pilot's turret above it */
  lat(b, [[.001, -.36], [.22, -.36], [.28, -.28], [.28, .28], [.22, .36], [.001, .36]], 0, 1.48, 4.84, DK, { axis: 'x', seg: 20 }); b.box(.26, .36, .05, .19, 1.48, 5.125, SENS, { bevel: .015 }); b.box(.22, .3, .05, -.18, 1.48, 5.125, SENS, { bevel: .015 }); b.sym(s => b.box(.07, .4, .36, s * .39, 1.5, 4.66, 'p', { bevel: .025 })); b.cyl(.2, .2, 0, 1.84, 4.6, 'p', { seg: 16 }); b.box(.34, .2, .28, 0, 1.99, 4.62, DK, { bevel: .05 }); b.box(.2, .12, .02, 0, 2.0, 4.77, SENS);
  b.sym(s => {
    /* avionics bays along the lower flanks */
    cv(b, [[s * .4, 1.2, 4.3], [s * .42, 1.78, 4.3], [s * .8, 1.12, 3.7], [s * .82, 1.88, 3.6], [s * 1.12, 1.1, 2.9], [s * 1.12, 1.78, 2.9], [s * 1.12, 1.1, -1.2], [s * 1.12, 1.78, -1.2], [s * .85, 1.0, 2.6], [s * .85, 1.0, -1.2], [s * .9, 1.92, 2.6], [s * .9, 1.92, -1.2], [s * .5, 1.2, -2.5], [s * .5, 1.88, -2.5]], 'p', { bv: .04 }); for (const z of [2.3, 1.5, .7]) b.box(.02, .44, .7, s * 1.125, 1.48, z, P2, { bevel: .006 }); b.box(.3, .5, .62, s * .8, 1.55, -1.95, P2, { bevel: .04, ry: s * -.3 });
    /* engine nacelle on its short stub, round intake, suppressor box kicked outward */
    b.loft(spl([[-.1, .4, 2.18, 2.58], [-.25, .58, 2.06, 2.7], [-.7, .7, 1.96, 2.76], [-1.7, .72, 1.94, 2.8], [-2.15, .66, 1.98, 2.76]], 2).map(([z, w, y0, y1]) => fus(z, w, y0, y1, 3, s * 1.08, 20)), 0, 0, 0, 'p', { crease: 1.0 }); b.cyl(.19, .03, s * 1.08, 2.38, -.09, HOLE, { rx: HP, seg: 16 }); b.sph(.1, s * 1.08, 2.38, -.08, 'd', { seg: 10, sz: 1.3 }); b.box(.46, .2, .9, s * .58, 2.08, -1.45, P2, { bevel: .04 }); for (const z of [-.8, -1.52]) b.box(.03, .44, .62, s * 1.435, 2.36, z, P2, { bevel: .01 });
    cv(b, [[s * .76, 2.04, -2.1], [s * .76, 2.74, -2.1], [s * 1.38, 2.04, -2.0], [s * 1.4, 2.76, -2.0], [s * .82, 1.92, -2.5], [s * .74, 2.76, -2.86], [s * 1.2, 1.92, -2.42], [s * 1.42, 2.78, -2.74]], P2, { bv: .035 }); cv(b, [[s * .84, 2.73, -2.24], [s * 1.34, 2.74, -2.2], [s * .82, 2.8, -2.78], [s * 1.36, 2.81, -2.68], [s * .86, 2.8, -2.28], [s * 1.32, 2.81, -2.24]], HOLE, { bv: .006 }); for (let i = 0; i < 3; i++) bar(b, [s * (.94 + i * .15), 2.82, -2.26], [s * (.94 + i * .15), 2.82, -2.74 + i * .02], .02, 'd', 5);
    /* stub wing and pylons */
    const R = { x: s * .5, y: 1.8, z: .3, c: 1.5, t: .15 }, T = { x: s * 2.62, y: 1.76, z: .06, c: 1.12, t: .13 }; foil(b, [R, T], 'p'); patch(foil, b, R, T, .5, .99, [.1, .82], 't', .012); rib(foil, b, R, T, .46); for (const px of [1.62, 2.4]) pylon(b, s * px, 1.74, -.42, 1.0, .37, 'p', .08); b.box(.07, .1, .5, s * 2.66, 1.76, -.4, 'd', { bevel: .02 }); b.box(.05, .06, .1, s * 2.7, 1.76, -.12, s > 0 ? RED : GRN); b.box(.1, .12, .16, s * 2.62, 1.9, -.6, 'd', { bevel: .02 });
    const quad = (x, m) => { b.box(.46, .09, 1.2, x, 1.34, -.4, 'd', { bevel: .015 }); b.box(.09, .46, 1.05, x, 1.11, -.42, 'd', { bevel: .015 }); for (const dx of [-.19, .19]) for (const y of [1.2, .86]) missile(b, x + dx, y, -1.2, 1.63, .089, m, [[.02, 1.85, .12], [.5, 1.7, .1]], uk ? CAP : 'g'); };
    const pod = x => { lat(b, [[.001, -.84], [.13, -.84], [.205, -.66], [.205, .76], [.19, .82], [.001, .82]], x, 1.14, -.36, OD2, { seg: 20, crease: .7 }); b.cyl(.185, .02, x, 1.14, .465, GUNM, { rx: HP, seg: 18 }); for (const [n, q] of [[11, .145], [6, .078], [1, 0]]) for (let i = 0; i < n; i++) { const a = i / n * TAU; b.cyl(.027, .03, x + Math.cos(a) * q, 1.14 + Math.sin(a) * q, .475, HOLE, { rx: HP, seg: 6 }); } };
    quad(s * 1.62, OD2); if (uk) quad(s * 2.4, OD2); else pod(s * 2.4);
    /* trailing-arm main gear */
    bar(b, [s * .6, 1.15, 2.25], [s * .98, .34, 1.42], .07, 'p', 8); bar(b, [s * .62, 1.3, 1.75], [s * .92, .5, 1.5], .05, CHROME, 8); wheel(b, s * 1.03, .3, 1.4, .3, .21);
    b.sph(.09, s * .5, 2.02, 3.3, 'd', { seg: 8 }); bar(b, [s * 1.1, 2.75, -.7], [s * 1.62, 2.84, -.62], .022, 'd', 5); b.sph(.05, s * 1.64, 2.84, -.62, 'd', { seg: 8 });
  });
  /* transmission housing sloping down into the boom */
  const dg = spl([[1.42, .36, .12, .8, 3.08, 3], [1.1, .54, .22, .85, 3.03, 3], [.4, .74, .38, .9, 2.89, 3], [-.8, .8, .4, .9, 2.86, 3], [-2.0, .66, .2, .8, 2.7, 3], [-3.3, .42, .04, .5, 2.42, 2.6], [-4.7, .18, .01, .2, 2.12, 2.4]]); hull(b, dg, 'p'); seam(b, dg, -.5, .3, PI - .3); seam(b, dg, -1.8, .3, PI - .3); for (let i = 0; i < 4; i++) b.box(.02, .2, .08, .44, 2.98, -.55 - i * .14, HOLE);
  for (const z of [-3.6, -7.2]) seam(b, fr, z, 0, TAU - .01); skin(b, fr, -5.5, -6.9, -.5, PI + .5, 't', { d: .014 }); b.sym(s => { b.box(.02, .22, .3, s * .465, 1.62, -4.1, P2); b.sph(.09, s * .33, 1.42, -6.9, 'd', { seg: 8 }); }); b.box(.05, .26, .3, 0, .92, -3.9, 'd'); b.box(.6, .18, 1.3, 0, 1.0, -2.6, P2, { bevel: .06 }); b.box(.05, .2, .2, 0, 2.16, -4.7, 'd');
  /* swept fin, tailplane, tail wheel */
  cvm(b, [[.13, 1.45, -7.4], [.13, 1.45, -8.7], [.1, 2.05, -7.6], [.1, 2.05, -8.78], [.06, 4.06, -8.72], [.06, 4.06, -9.54]], 'p', { bv: .035 }); b.box(.14, .1, .8, 0, 4.08, -9.13, 'd', { bevel: .04 }); b.box(.05, .02, .02, 0, 4.12, -9.54, WHT); whip(b, 0, 4.12, -8.86, 1.1, 0); cvm(b, [[.13, 3.3, -8.2], [.13, 3.9, -8.5], [.15, 3.34, -8.6], [.15, 3.86, -8.9]], 'p', { bv: .04 }); for (const k of [-1, 1]) { foil(b, [{ x: 0, y: 1.96, z: -8.2, c: 1.25, t: .1 }, { x: k * 1.7, y: 1.96, z: -8.38, c: .98, t: .09 }], 'p', { r: [0, .72] }); foil(b, [{ x: k * .2, y: 1.96, z: -8.22, c: 1.22, t: .1 }, { x: k * 1.7, y: 1.96, z: -8.38, c: .98, t: .09 }], P2, { r: [.735, 1] }); }
  bar(b, [0, 1.36, -8.3], [0, .8, -9.06], .06, 'p', 8); bar(b, [0, 1.4, -8.72], [0, .92, -9.0], .035, CHROME, 7); wheel(b, 0, .74, -9.14, .2, .14); b.box(.5, .3, .24, .22, 3.6, -8.98, 'd', { bevel: .06 });
  /* chain gun under the front seat */
  b.part('turret', [0, 1.06, 2.5]); lat(b, [[.001, 0], [.3, 0], [.3, -.1], [.18, -.17], [.001, -.17]], 0, 1.08, 2.5, 'd', { axis: 'y', seg: 16 }); b.sym(s => b.box(.07, .48, .28, s * .2, .78, 2.5, 'd', { bevel: .015 }));
  b.part('barrel', [0, .64, 2.5], 'turret'); b.box(.26, .28, .95, 0, .64, 2.45, GUNM, { bevel: .05 }); lat(b, [[.07, 0], [.07, .5], [.042, .54], [.042, 1.2], [.065, 1.24], [.065, 1.36], [.02, 1.36]], 0, .64, 2.85, GUNM, { seg: 12 });
  if (uk) { b.part('body'); b.cyl(.17, .5, 0, 4.1, .2, 'd', { seg: 14 }); b.cyl(.24, .2, 0, 4.4, .2, 'p', { seg: 14 }); lat(b, [[.001, 0], [.44, 0], [.57, .06], [.64, .2], [.64, .37], [.57, .5], [.42, .56], [.001, .57]], 0, 4.49, .2, A(0x5f6758, .1), { axis: 'y', seg: 28, crease: 1 }); lat(b, [[.63, .21], [.652, .23], [.652, .34], [.63, .36]], 0, 4.49, .2, 't', { axis: 'y', seg: 28 }); }
  blades(b, 'rotor', 0, 3.8, .2, 7.31, 4, .53, [[.6, 1, 0], [.92, 1, 0, .1], [.925, 1, 0, .1], [1, .7, -.42, .08]], { hub: .36, mast: .74, tip: uk ? 0xd0c89a : 0xd8a020, cap: 2 });
  tailBlades(b, .4, 3.6, -8.98, 1.4, 4, .25, 1, { angs: [0, .96, PI, PI + .96] });
  b.meta.muzzle = [1.62, 1.06, .5]; b.meta.muzzle2 = [-1.62, 1.06, .5]; b.meta.muzzleB = [0, .64, 4.3]; b.meta.mh = uk ? 5.1 : 4.2; grow(b, .7, -1.25);
}

/* Chinook, 15.5 m body and two 18.3 m rotors. o: main and second paint, what the blade tips wear, where the side's colour runs along the roof */
function chinook(b, o = {}) {
  const C = o.col || 'p', C2 = o.col2 || P2;
  const fr = spl([[7.67, .2, .1, .12, 1.4, 2.2, 2.2], [7.55, .84, .24, .32, 1.42, 2.2, 2.4], [7.35, 1.32, .42, .4, 1.44, 2.2, 2.6], [7.08, 1.76, .55, .48, 1.47, 2.3, 3], [6.98, 1.84, .62, .5, 1.48, 2.4, 3.2], [6.62, 2.2, 1.15, .65, 1.58, 2.5, 3.6], [6.4, 2.34, 1.2, .8, 1.68, 2.6, 3.8], [6.0, 2.56, 1.23, .94, 1.8, 2.6, 4], [5.4, 2.68, 1.24, 1.08, 1.92, 2.6, 4.4], [4.6, 2.7, 1.25, 1.12, 1.95, 2.6, 4.6], [-4.4, 2.7, 1.25, 1.12, 1.95, 2.6, 4.6], [-5.4, 2.62, 1.21, 1.08, 1.95, 2.6, 4.4], [-6.2, 2.5, .9, .75, 2.17, 2.6, 4], [-7.0, 2.24, .52, .5, 2.44, 2.8, 3.6], [-7.6, 1.9, .24, .24, 2.6, 2.8, 3], [-7.86, 1.5, .1, .1, 2.64, 2.6, 2.6]]);
  const an = (z, y) => { const [, , u, d, c, eu, el] = at(fr, z), q = y - c; return q > 0 ? Math.asin(Math.min(1, q / u) ** (eu / 2)) : -Math.asin(Math.min(1, -q / d) ** (el / 2)); };
  const win = (q, d) => { for (const s of [1, -1]) glass(b, fr, s, q.map(([z, y]) => [z, an(z, y)]), SENS, d); };
  hull(b, fr, C);
  /* three windscreens with posts, eyebrow glass, two side windows, the big chin bubbles either side of the nose strip */
  skin(b, fr, 6.98, 6.66, HP - .3, HP + .3, SENS, { d: .012 }); for (const s of [1, -1]) glass(b, fr, s, [[6.98, HP - .36], [6.66, HP - .36], [6.7, an(6.7, 2.44)], [6.88, an(6.88, 2.05)]]); skin2(b, fr, 6.52, 6.12, .72, 1.02, SENS, { d: .012 });
  win([[6.86, 1.96], [6.66, 2.41], [6.54, 2.43], [6.64, 1.97]]); win([[6.58, 1.97], [6.46, 2.43], [6.28, 2.4], [6.36, 1.99]]); win([[7.12, 1.47], [6.95, 1.83], [6.5, 1.86], [6.68, 1.47]]); win([[7.6, 1.28], [7.6, 1.5], [6.97, 1.93], [7.22, 1.1]], .02);
  for (const z of [5.72, 4.66, -4.7]) { seam(b, fr, z, -.6, 1.1); seam(b, fr, z, PI - 1.1, PI + .6); } if (o.roof) mark(b, fr, ...o.roof); else skin(b, fr, 3.3, .3, .72, PI - .72, 't', { d: .014 });
  skin(b, fr, -5.6, -7.2, -HP - .85, -HP + .85, C2, { d: .012 }); for (const a of [-HP - .85, -HP + .85]) skin(b, fr, -5.5, -7.3, a - .02, a + .02, INK, { d: .016 });
  /* upright pylons lofted up from the roof: y, front, back, width */
  const mast = (rows, col) => b.loft(rows.map(([y, f, r, w, e = 2.6]) => ({ at: y, pts: Array.from({ length: 28 }, (_, i) => { const a = -i / 28 * TAU, c = Math.cos(a), s = Math.sin(a), q = v => Math.sign(v) * Math.abs(v) ** (2 / e); return [q(c) * w / 2, (f + r) / 2 + q(s) * (f - r) / 2]; }) })), 0, 0, 0, col, { axis: 'y', crease: 1.0 });
  mast([[2.6, 6.62, 3.6, 1.44], [2.95, 6.58, 3.9, 1.26], [3.15, 6.54, 4.12, 1.18], [3.32, 6.5, 4.08, 1.14, 2.3], [3.48, 6.48, 4.12, 1.16, 2.2], [3.62, 6.46, 4.6, 1.14, 2.2], [3.7, 6.42, 5.2, 1.08, 2.1]], C);
  mast([[2.7, -3.8, -7.35, 1.5, 3], [3.2, -3.88, -7.28, 1.36, 3], [3.8, -4.0, -7.22, 1.24, 3], [4.4, -4.2, -7.15, 1.18, 3], [4.85, -4.68, -7.1, 1.14, 3], [5.22, -5.2, -7.02, 1.08, 3], [5.34, -5.42, -6.9, .96, 2.8]], C);
  for (const [y, z] of [[3.7, 5.93], [5.34, -5.93]]) lat(b, [[.001, 0], [.6, 0], [.62, .03], [.5, .09], [.3, .12], [.001, .12]], 0, y, z, 'k', { axis: 'y', seg: 22, crease: .7 });
  cv2(b, [[-.27, 2.95, -3.72], [.27, 2.95, -3.72], [-.24, 3.62, -3.86], [.24, 3.62, -3.86], [-.27, 2.95, -4.1], [.27, 2.95, -4.1], [-.24, 3.62, -4.1], [.24, 3.62, -4.1]], HOLE);
  /* drive shaft tunnel along the roof */
  b.loft([[3.9, .5, .24], [3.6, .56, .3], [-3.7, .56, .3], [-4.0, .5, .3]].map(([z, w, h]) => ({ at: z, pts: S.rr(w, h, .09, 3.08 + h / 2) })), 0, 0, 0, C2, { crease: 1 }); for (const z of [2.2, .7, -.8, -2.3]) b.box(.58, .32, .03, 0, 3.23, z, 'd', { bevel: .01 });
  b.sym(s => {
    b.box(.03, .34, .46, s * .555, 3.44, 5.55, HOLE, { rz: s * .03, bevel: .01 }); b.box(.02, .62, 1.0, s * .585, 4.72, -6.25, 't', { rz: s * .05, bevel: .008 });
    for (const z of [2.76, .88, -1.1, -3.12]) { b.cyl(.215, .03, s * 1.342, 2.12, z, SENS, { rz: HP, seg: 18 }); b.torus(.225, .022, s * 1.348, 2.12, z, C2, { ry: HP, seg: 20 }); }
    b.box(.03, .5, .74, s * 1.338, 2.06, 5.12, s > 0 ? HOLE : SENS, { bevel: .01 }); for (const [y, h, z, d] of [[2.32, .04, 5.12, .8], [1.8, .04, 5.12, .8], [2.06, .54, 5.5, .04], [2.06, .54, 4.74, .04]]) b.box(.05, h, d, s * 1.34, y, z, C2, { bevel: .008 });
    /* fuel tanks down each side, rounded at the front, tucked in at the tail */
    if (o.fat) o.fat(s); else b.loft([[4.78, .1, 1.0, 1.55, 1.3], [4.6, .34, .9, 1.68, 1.4], [4.2, .56, .82, 1.75, 1.52], [3.7, .7, .79, 1.77, 1.52], [-4.2, .7, .79, 1.77, 1.52], [-4.7, .6, .82, 1.74, 1.47], [-5.1, .36, .92, 1.62, 1.33]].map(([z, w, y0, y1, x]) => ({ at: z, pts: S.rr(w, y1 - y0, Math.min(.24, w * .45), (y0 + y1) / 2, s * x) })), 0, 0, 0, C, { crease: 1 });
    if (!o.fat) { for (const z of [3.55, 1.7, -.3, -2.3, -4.0]) b.box(.02, .7, .02, s * 1.868, 1.28, z, INK, { bevel: 0 }); b.cyl(.07, .02, s * 1.872, 1.42, 2.6, 'd', { rz: HP, seg: 10 }); } b.sph(.11, s * 1.36, 1.66, 5.0, C, { seg: 10 });
    /* engine: big round particle filter, cowling, black exhaust mixer; short drive housing into the pylon */
    const X = s * 1.28, Y = 3.47;
    lat(b, [[.001, 1.42], [.16, 1.4], [.3, 1.3], [.39, 1.12], [.42, .9], [.42, .3], [.38, .16], [.34, .1], [.34, -.7], [.3, -.9], [.001, -.9]], X, Y, -4.5, C, { seg: 22, crease: .7 }); lat(b, [[.422, .86], [.43, .84], [.43, .8], [.422, .78]], X, Y, -4.5, INK, { seg: 22 }); lat(b, [[.422, .4], [.43, .38], [.43, .34], [.422, .32]], X, Y, -4.5, INK, { seg: 22 });
    lat(b, [[.29, .02], [.37, -.02], [.38, -.3], [.35, -.34], [.38, -.38], [.38, -.68], [.35, -.72], [.36, -.92], [.31, -.94], [.29, -.8], [.001, -.8]], X, Y, -5.3, GUNM, { seg: 20, crease: .6 }); b.cyl(.28, .02, X, Y, -6.12, HOLE, { rx: HP, seg: 16 });
    cvm(b, [[.5, 3.32, -3.95], [.5, 3.62, -3.95], [.5, 3.32, -4.6], [.5, 3.62, -4.6], [1.1, 3.34, -4.05], [1.1, 3.6, -4.05], [1.1, 3.34, -4.5], [1.1, 3.6, -4.5]].map(q => [s * q[0], q[1], q[2]]), C2, { bv: .03 }); bar(b, [s * .9, 2.98, -4.9], [X, 3.15, -4.9], .05, 'd');
    /* twin front wheels, single castoring back ones */
    const f = o.fat ? 3.12 : 2.1; bar(b, [s * 1.46, .9, f], [s * 1.46, .24, f], .06, 'd', 8); bar(b, [s * 1.46, .85, f - .35], [s * 1.46, .3, f - .02], .035, 'd'); bar(b, [s * 1.2, .24, f], [s * 1.72, .24, f], .05, 'k', 8); for (const x of [1.24, 1.68]) wheel(b, s * x, .24, f, .31, .2);
    bar(b, [s * 1.56, 1.0, -4.72], [s * 1.56, .3, -4.72], .06, 'd', 8); bar(b, [s * 1.56, .95, -4.4], [s * 1.56, .4, -4.7], .035, 'd'); wheel(b, s * 1.56, .24, -4.78, .31, .22);
    b.sph(.09, s * .42, 1.66, 7.42, 'd', { seg: 10 }); b.box(.12, .2, .16, s * 1.12, 2.9, 5.9, 'd', { ry: s * .4, bevel: .02 }); b.box(.1, .3, .22, s * 1.24, 2.35, -6.0, 'd', { bevel: .03 }); b.box(.03, .05, .09, s * 1.9, 1.5, 3.9, s > 0 ? RED : GRN);
  });
  /* long radio aerial on stand-offs, probe, blade aerials, hooks under the belly */
  rail(b, [[.95, 2.86, 4.7], [1.2, 3.02, 4.1], [1.2, 3.02, -2.2], [.95, 2.86, -2.6]], .018, 'k', 5); for (const z of [3.1, 2.0, .9, -.2, -1.3]) bar(b, [1.2, 3.02, z], [1.0, 2.8, z], .014, 'k', 4); bar(b, [-.1, 1.62, 7.5], [-.1, 1.7, 8.1], .025, 'm', 5);
  for (const z of [4.4, -.2, -3.3]) b.box(.03, .24, .22, z > 4 ? .3 : 0, .72, z, 'd'); for (const z of [2.4, 0, -2.4]) b.box(.16, .14, .16, 0, .78, z, 'k', { bevel: .02 }); b.cyl(.05, .1, 0, 5.4, -6.75, RED, { seg: 10 });
  const st = [[.27, 1, 0, .13], [.6, 1, 0, .11], [.93, 1, 0, .09], [.94, 1, 0, .09], [1, .72, -.16, .08]], root = o.long ? [[.04, .34, 0, .5], [.16, .34, 0, .5], [.19, .5, 0, .24]] : [[.05, .34, 0, .5], [.12, .34, 0, .5], [.19, .5, 0, .24]];
  blades(b, 'rotor', 0, 4.11, 5.93, 9.144, 3, .81, st, { root, long: o.long, hub: .3, mast: .3, droop: .012, tip: o.tip || [0x24272a, 0, 0, .5, 0, .5] }); blades(b, 'rotor2', 0, 5.6, -5.93, 9.144, 3, .81, st, { root, long: o.long, hub: .3, mast: .3, droop: .012, tip: o.tip || [0x24272a, 0, 0, .5, 0, .5], dir: -1, a0: .4 + PI / 3 });
  b.meta.mh = 6.1;
}

Object.assign(HELI, {
  ah64d2(b) { ah64(b); },
  ah64uk(b) { ah64(b, 1); },
  /* CH-47F, solved from three photos: 15.5 m body only 2.7 wide, 3.7 over the tanks, rotors 18.3 across set 11.9 apart, back one 1.5 m higher */
  chinook2(b) {
    chinook(b);
    grow(b, .503, -.65);
    b.part('cargo'); b.cyl(.02, .9, 0, -.35, 0, 'k', { seg: 4 }); for (const [x, z] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) b.tube([[0, -.8, 0], [x * .7, -1.22, z * .7]], .015, 'k', { seg: 4, n: 1 });
    slab(b, 1.5, 1.2, 1.5, 0, -1.8, 0, CRATE, { r: .06, axis: 'y' }); b.box(1.56, .1, 1.56, 0, -1.5, 0, CANVAS); b.box(.1, 1.24, 1.56, 0, -1.8, 0, CANVAS); b.box(1.56, 1.24, .1, 0, -1.8, 0, CANVAS); b.box(1.6, .08, 1.6, 0, -2.42, 0, 0x6a5630);
  },
  /* AW159 Wildcat HMA2 in metres, z 0 at the rotor mast; body, tail and gear solved from three photos: sight on top of the nose, radar drum below it, upturned exhausts, outrigger gear, low tailplane with bent end plates, Martlet on both flanks */
  wildcat2(b) {
    const MART = A(0x8d9378, .15), CAP = 0xc9c3a4, RD = A(0x6d7778, .1, .5);
    const fr = spl([[4.3, .92, .06, .42, 1.3, 3, 3], [4.02, 1.12, .38, .5, 1.3, 2.6, 3.4], [3.5, 1.48, .48, .62, 1.3, 2.6, 3.6], [3.06, 1.74, .56, .7, 1.3, 2.8, 4], [2.76, 1.82, .9, .74, 1.3, 3, 4], [2.44, 1.88, 1.22, .78, 1.3, 3.4, 4.4], [1.74, 1.9, 1.38, .85, 1.3, 3.6, 4.6], [1.14, 1.92, 1.4, .9, 1.3, 3.6, 4.6], [0, 1.92, 1.2, .9, 1.3, 3.6, 4.6], [-1.0, 1.92, .95, .88, 1.3, 3.8, 4.6], [-1.72, 1.88, .86, .84, 1.3, 3.8, 4.6], [-1.86, 1.86, .85, .62, 1.3, 3.8, 4.6], [-2.4, 1.62, .86, .54, 1.3, 3.4, 4.2], [-2.95, 1.12, .86, .34, 1.3, 3, 3.8], [-3.4, .74, .86, .18, 1.3, 2.8, 3.6], [-4.2, .64, .83, .13, 1.3, 2.8, 3.6], [-5.05, .56, .7, .1, 1.3, 2.8, 3.6], [-6.4, .46, .48, .08, 1.3, 2.8, 3.6], [-7.3, .3, .3, .12, 1.3, 2.6, 3], [-7.75, .12, .2, .06, 1.3, 2.4, 2.6]]);
    hull(b, fr, 'p');
    /* two windscreens with a post between, split door glass, chin windows, a sliding cabin door with one window on an outside rail */
    skin(b, fr, 3.0, 2.46, .74, HP - .05, SENS, { d: .012 }); skin(b, fr, 3.0, 2.46, HP + .05, PI - .74, SENS, { d: .012 }); skin2(b, fr, 2.42, 2.03, .235, .6, SENS, { d: .014 }); skin2(b, fr, 2.54, 2.06, .1, .2, SENS, { d: .014 }); skin2(b, fr, 3.22, 2.84, -.34, .1, SENS, { d: .012 });
    skin2(b, fr, 1.84, .42, -.17, .42, P2, { d: .03 }); skin2(b, fr, 1.55, .87, .018, .26, SENS, { d: .044 }); skin2(b, fr, -1.61, -2.32, -.11, .29, P2, { d: .008 }); skin2(b, fr, -2.56, -3.03, -.06, .25, SENS, { d: .012 });
    for (const z of [2.58, 1.94, -.97, -3.38]) { seam(b, fr, z, -.7, .95); seam(b, fr, z, PI - .95, PI + .7); }
    b.sym(s => { bar(b, [s * .93, 2.3, 1.8], [s * .955, 1.98, -1.0], .03, 'd'); for (const [y, z] of [[1.2, 2.08], [1.64, 1.72]]) b.box(.05, .035, .14, s * .975, y, z, 'm'); });
    skin(b, fr, -4.35, -5.15, -.5, PI + .5, 't', { d: .014 });
    /* gearbox fairing, then the broad engine deck with a round intake mouth on each side */
    const gb = spl([[1.0, .5, .1, .3, 2.6, 2.6], [.7, .9, .24, .3, 2.66, 2.6], [.3, 1.14, .33, .4, 2.68, 2.8], [-.2, 1.24, .36, .5, 2.68, 2.8], [-.7, 1.3, .37, .5, 2.68, 2.8]]); hull(b, gb, 'p');
    const en = spl([[-.5, 1.72, .56, .5, 2.42, 2.5], [-.9, 1.8, .62, .5, 2.42, 2.6], [-1.4, 1.78, .59, .5, 2.41, 2.6], [-1.9, 1.66, .5, .5, 2.38, 2.6], [-2.4, 1.36, .34, .5, 2.34, 2.5], [-2.9, .9, .14, .5, 2.2, 2.4], [-3.4, .5, .04, .4, 2.06, 2.4]]); hull(b, en, P2); skin(b, en, -.95, -1.85, HP - .62, HP + .62, 't', { d: .014 }); for (const z of [-.88, -1.92]) seam(b, en, z, .1, PI - .1);
    b.sym(s => {
      lat(b, [[.24, -.06], [.31, .02], [.33, .1], [.3, .13], [.25, .08], [.22, -.02]], s * .56, 2.36, -.47, 'd', { seg: 18, crease: .8 }); b.cyl(.25, .02, s * .56, 2.36, -.42, HOLE, { rx: HP, seg: 16 }); b.sph(.1, s * .56, 2.36, -.4, 'd', { seg: 10 });
      cv2(b, [[s * .87, 2.1, -.62], [s * .84, 2.1, -1.0], [s * .82, 2.72, -.72], [s * .8, 2.68, -1.0], [s * .895, 2.4, -.6], [s * .89, 2.4, -1.02]], HOLE);
      /* exhaust: elbow swelling out of the deck, dark flared lip facing the sky */
      const up = (o, col) => b.loft(o.map(([y, x, z, r, rz = r]) => ({ at: y, pts: Array.from({ length: 20 }, (_, i) => { const a = -i / 20 * TAU; return [s * x + Math.cos(a) * r, z + Math.sin(a) * rz]; }) })), 0, 0, 0, col, { axis: 'y', crease: 1.1, warp: (x, y, z) => [x, y - (Math.abs(x) - .72) * .28, z + (y - 2.6) * .1] });
      up([[1.92, .5, -2.42, .2, .34], [2.02, .56, -2.5, .3, .46], [2.2, .63, -2.62, .34, .46], [2.4, .69, -2.74, .345, .4], [2.56, .72, -2.79, .36, .37]], 'p'); up([[2.54, .72, -2.79, .365, .375], [2.62, .72, -2.8, .385, .385]], GUNM); up([[2.615, .72, -2.8, .33], [2.628, .72, -2.8, .33]], HOLE);
      /* outrigger with its oleo leg and big wheel; twin nose wheels below */
      cv(b, [[.8, 1.04, -.42], [.8, .46, -.5], [.8, 1.0, -1.95], [.8, .5, -1.9], [1.24, .99, -.72], [1.24, .56, -.68], [1.22, .95, -1.62], [1.22, .54, -1.78], [1.38, .84, -.86], [1.38, .6, -.84], [1.36, .8, -1.5], [1.36, .56, -1.56]].map(q => [s * q[0], q[1], q[2]]), 'p', { bv: .035 }); b.box(.02, .16, .16, s * 1.375, .73, -1.02, HOLE);
      bar(b, [s * 1.27, .62, -1.01], [s * 1.27, .26, -1.01], .075, 'd', 10); bar(b, [s * 1.27, .3, -1.01], [s * 1.27, -.02, -1.01], .045, 'k', 10); bar(b, [s * 1.27, .5, -1.16], [s * 1.27, .2, -1.24], .025, 'd'); bar(b, [s * 1.27, .2, -1.24], [s * 1.27, .04, -1.04], .025, 'd'); bar(b, [s * 1.24, .05, -1.01], [s * 1.4, .05, -1.01], .04, 'k'); wheel(b, s * 1.45, .05, -1.01, .27, .19); wheel(b, s * .16, .05, 2.09, .235, .14);
      /* weapon wing with two five-round Martlet launchers, pale caps */
      cv(b, [[.88, .86, .5], [.88, 1.0, .5], [.88, .86, -.2], [.88, 1.0, -.2], [2.14, .95, .38], [2.14, 1.03, .38], [2.14, .95, -.08], [2.14, 1.03, -.08]].map(q => [s * q[0], q[1], q[2]]), P2, { bv: .02 }); bar(b, [s * .88, .56, .3], [s * 1.42, .88, .24], .03, 'd'); bar(b, [s * .88, .56, 0], [s * 1.42, .88, .06], .03, 'd');
      for (const x of [1.52, 2.0]) {
        const X = s * x; b.box(.08, .18, .5, X, .88, .15, 'd'); lat(b, [[.18, -.8], [.2, -.76], [.2, -.62], [.175, -.6], [.175, .6], [.2, .62], [.2, .76], [.18, .8], [.001, .8], [.001, -.8]], X, .64, .15, MART, { seg: 16, crease: .5 }); b.cyl(.16, .02, X, .64, -.65, HOLE, { rx: HP, seg: 14 });
        for (let i = 0; i < 5; i++) { const a = i / 5 * TAU + HP, q = .108; b.cyl(.052, .05, X + Math.cos(a) * q, .64 + Math.sin(a) * q, .96, 'k', { rx: HP, seg: 10 }); b.sph(.043, X + Math.cos(a) * q, .64 + Math.sin(a) * q, .98, CAP, { seg: 8 }); }
      }
      /* bent end plates on the low tailplane */
      foil(b, [{ x: 0, y: 1.08, z: -5.92, c: .56, t: .13 }, { x: s * 1.23, y: 1.08, z: -5.96, c: .52, t: .12 }], P2);
      cv(b, [1.215, 1.265].flatMap(x => [[1.11, -5.89], [.76, -6.18], [.87, -6.61], [1.57, -6.9], [1.7, -6.76], [1.73, -6.41]].map(q => [s * x, q[0], q[1]])), 'p', { bv: .008 });
      b.box(.05, .14, .16, s * .37, 1.12, 4.5, HOLE, { ry: s * .42, bevel: .01 }); b.box(.03, .04, .08, s * .9, 1.28, 3.1, s > 0 ? RED : GRN); b.sph(.085, s * .84, 2.0, -2.35, 'd', { seg: 10 });
    });
    bar(b, [0, .55, 2.09], [0, .22, 2.09], .075, 'd', 10); bar(b, [0, .24, 2.09], [0, .02, 2.09], .045, 'k', 10); bar(b, [-.13, .05, 2.09], [.13, .05, 2.09], .035, 'k'); bar(b, [0, .5, 1.86], [0, .12, 2.05], .025, 'd');
    /* nose shelf with the sight ball on it, radar drum underneath */
    cv(b, [[.22, .99, 4.82], [.22, 1.25, 4.82], [.37, .91, 4.66], [.37, 1.32, 4.66], [.55, .82, 4.14], [.55, 1.37, 4.14]].flatMap(q => [q, [-q[0], q[1], q[2]]]), 'p', { bv: .02 }); lat(b, [[.001, 1.3], [.2, 1.3], [.2, 1.44], [.15, 1.47], [.001, 1.47]], 0, 0, 4.5, 'p', { axis: 'y', seg: 18, crease: .8 }); b.sph(.215, 0, 1.565, 4.51, A(0x5d6468, .4), { seg: 20 }); b.sym(s => b.box(.05, .26, .16, s * .205, 1.5, 4.5, A(0x767d80, .3), { bevel: .015 })); b.cyl(.1, .02, -.05, 1.52, 4.71, SENS, { rx: HP, seg: 16 }); b.cyl(.05, .02, .09, 1.62, 4.7, OPT, { rx: HP, seg: 12 });
    lat(b, [[.001, 1.0], [.48, 1.0], [.52, .94], [.535, .7], [.5, .59], [.4, .52], [.2, .5], [.001, .5]], 0, 0, 3.83, RD, { axis: 'y', seg: 28, crease: .7 }); lat(b, [[.5, .9], [.535, .9], [.535, .93], [.5, .93]], 0, 0, 3.83, INK, { axis: 'y', seg: 28 });
    /* swept fin; tail rotor to the left, tapered stub to the right, lamp on top */
    fin(b, [{ y: 1.2, x: 0, z: -6.55, c: 1.12, t: .2 }, { y: 1.6, x: 0, z: -6.5, c: 1.28, t: .19 }, { y: 1.86, x: 0, z: -6.74, c: 1.16, t: .19 }, { y: 2.11, x: 0, z: -7.18, c: .82, t: .22 }, { y: 2.5, x: 0, z: -7.52, c: .62, t: .26 }], 'p'); cv(b, [-.1, .1].flatMap(x => [[1.95, -7.0], [2.12, -7.23], [2.46, -7.55], [2.46, -7.98], [1.95, -7.86]].map(q => [x, q[0], q[1]])), 't', { bv: .012 });
    lat(b, [[.001, -.24], [.17, -.22], [.21, -.1], [.21, .12], [.15, .27], [.001, .29]], 0, 2.44, -7.66, P2, { axis: 'x', seg: 16, crease: .7 }); lat(b, [[.18, -.12], [.15, -.3], [.095, -.62], [.07, -.65], [.001, -.65], [.001, -.12]], 0, 2.47, -7.66, 'p', { axis: 'x', seg: 14, crease: .8 }); b.cyl(.05, .16, -.08, 2.68, -7.66, RED, { seg: 10 });
    /* rescue hoist over the right door, blade and whip aerials, slab under the boom */
    lat(b, [[.001, -.32], [.1, -.3], [.14, -.2], [.14, .2], [.1, .3], [.001, .32]], -1.32, 2.42, 1.3, 'd', { axis: 'y', seg: 12, crease: .9 }); bar(b, [-.8, 2.52, 1.3], [-1.24, 2.4, 1.3], .04, 'd'); bar(b, [-.93, 1.7, 1.15], [-1.28, 2.2, 1.26], .035, 'd');
    b.box(.03, .22, .16, 0, 2.8, 1.9, 'd', { rx: -.4 }); b.box(.03, .16, .24, 0, .36, .9, 'd'); b.cyl(.13, .03, 0, .84, -5.1, 'd', { seg: 14 }); b.cyl(.04, .3, 0, 1.0, -5.1, 'd', { seg: 8 }); bar(b, [.12, .93, -3.3], [.1, .98, -6.0], .018, 'd', 5); whip(b, 0, 1.98, -5.3, .7, -.4);
    blades(b, 'rotor', 0, 3.37, 0, 6.4, 4, .4, [[.6, 1, 0], [.84, 1, 0, .1], [.875, 1.08, .16, .1], [.9, 1.55, .3, .09], [.965, 1.5, .1, .08], [.995, .95, -.3, .08]], { cap: 4, hub: .32, mast: .5, tip: 0xc8c39a });
    tailBlades(b, .36, 2.44, -7.66, 1.18, 4, .2);
    b.meta.muzzle = [1.76, .64, 1.0]; b.meta.muzzle2 = [-1.76, .64, 1.0]; b.meta.mh = 3.3; grow(b, .742, -.378);
  },
});

/* the MQ-9 pair in metres, y 0 on the paint break along the flank: bulged nose, flat-bellied body, straight tapered wing, wide V tail with a belly fin, pusher propeller */
function mq9(b, B) {
  const UP = B ? A(0x8a959d, .2, .5) : A(0xa9b3ba, .2, .48), LO = B ? A(0x4a5761, .2, .52) : A(0x75818b, .2, .5), W3 = A(0x3b4348, .3, .5), HNG = B ? A(0x7c8890, .2, .5) : A(0x99a4ab, .2, .5), OL = A(0x59614a, .1, .6), SIL = A(0xb9bdc0, .85, .3), BR = A(0x3b423a, .1, .5), LT = A(0xc3c7c4, .1, .5), D = B ? -.35 : 0, H = B ? .09 : 0;
  const nose = B ? .35 : 0, fr = spl([[5.5, .05, .03, .03, -.07, 2, 2], [5.36, .42, .2, .14, -.05, 2, 2.2], [5.0, .82, .45, .27, -.03, 2, 2.5], [4.6, 1.06, .69 + H * .6, .36, 0, 2, 2.1], [4.05, 1.16, .83 + H, .41, 0, 2, 2.1], [3.45, 1.13, .77 + H, .42, 0, 2, 2.1], [2.75, 1.02, .62 + H * .5, .42, 0, 2.1, 2.1], [2.05, .97, .53, .42, 0, 2.2, 2.1], [0, .97, .52, .42, 0, 2.2, 2.1], [-1.6, .97, .52, .4, 0, 2.2, 2.1], [-2.7, .95, .52, .34, 0, 2.2, 2.1], [-3.5, .9, .5, .31, .08, 2.3, 2.4], [-4.3, .84, .42, .36, .22, 2.1, 2.1], [-4.86, .74, .37, .37, .3, 2, 2]].map(q => [q[0] + (q[0] > 1 ? nose : q[0] < -1 ? D : 0), ...q.slice(1)]));
  hull(b, fr, UP); skin(b, fr, 5.42 + nose, -4.84 + D, PI + .02, TAU - .02, LO, { d: .012 }); for (const z of [3.0 + nose, 1.2, -2.0]) seam(b, fr, z, .06, PI - .06); b.sph(.05, 0, .2, 5.36 + nose, SENS, { seg: 8 }); b.cyl(.014, .62, 0, -.06, 5.75 + nose, 'm', { rx: HP, seg: 6 });
  /* silver spinner behind the pusher propeller; intake hump on the back */
  lat(b, [[.36, 0], [.33, -.14], [.2, -.46], [.001, -.68]], 0, .3, -4.94 + D, SIL, { seg: 20, crease: 1 });
  b.loft(spl([[-2.2, .44, .5, .94], [-2.36, .56, .44, 1.0], [-2.9, .78, .34, 1.03], [-3.5, .86, .26, 1.0], [-4.2, .82, .2, .88], [-4.84, .72, .1, .69]], 3).map(([z, ...q]) => fus(z + D, ...q, 2.2, 0, 24)), 0, 0, 0, UP, { crease: 1 }); b.cyl(.185, .02, 0, .72, -2.2 + D, HOLE, { rx: HP, seg: 20 }); b.box(.035, .36, .03, 0, .72, -2.185 + D, UP); b.box(.22, .02, .2, 0, 1.03, -2.62 + D, HOLE);
  b.sym(s => { cv(b, [[s * .24, .62, -4.3 + D], [s * .4, .5, -4.3 + D], [s * .2, .6, -4.78 + D], [s * .37, .44, -4.78 + D], [s * .3, .72, -4.4 + D], [s * .27, .66, -4.78 + D]], GUNM, { bv: .015 }); });
  /* aerials: satcom dome or disc, swept blade, belly aerial, sight ball */
  if (B) lat(b, [[.36, 0], [.36, .16], [.31, .3], [.18, .39], [.001, .41]], 0, .5, 1.72, UP, { axis: 'y', seg: 22, crease: 1.1 }); else { b.cyl(.05, .2, 0, .6, 2.25, W3, { seg: 8 }); lat(b, [[.001, 0], [.12, .02], [.21, .1], [.12, .17], [.001, .18]], 0, .66, 2.25, UP, { axis: 'y', seg: 18, crease: 1 }); cvm(b, [[.03, .5, 1.75], [.03, .5, 1.3], [.02, .92, 1.45], [.02, .92, 1.2]], UP, { bv: .008 }); b.box(.05, .03, .62, 0, .94, 1.28, UP, { bevel: .01 }); }
  if (B) { cvm(b, [[.03, .5, .75], [.03, .5, .45], [.02, .74, .55], [.02, .74, .38]], W3, { bv: .008 }); } lat(b, [[.001, -.36], [.05, -.34], [.18, -.2], [.2, -.12], [.08, 0], [.001, 0]], 0, -.4, 2.7 + nose, LO, { axis: 'y', seg: 16, crease: .9 }); ball(b, .27, 0, -.66, (B ? 4.45 : 4.27) + nose, LO, { ball: W3, tilt: .2 });
  b.sym(s => {
    /* skins in two tones: a pale top and a darker copy a hair lower */
    const two = (f, S, r, c = UP) => { f(b, S, c, { r }); f(b, S.map(q => ({ ...q, y: q.y - .024, t: q.t * .9 })), LO, { r: [r[0] ? r[0] : .02, r[1] === 1 ? .985 : r[1]] }); };
    const X = B ? 11.62 : 10.05, R0 = { x: 0, y: .14, z: B ? .4 : .76, c: B ? 1.98 : 1.88, t: .15 }, T = { x: s * X, y: B ? .5 : .44, z: B ? -.28 : .12, c: .62, t: .12 }, q = u => mix(R0, T, u), e = B ? .93 : .85;
    foil(b, [{ ...R0, x: s * .36, z: R0.z + .22, c: R0.c + .4, t: .19 }, { ...q(.05), z: q(.05).z + .06, c: q(.05).c + .1, t: .16 }, q(.09)], UP); two(foil, [R0, q(e)], [.0, .735]); two(foil, [R0, q(.07)], [.735, 1]); two(foil, [q(.072), q(.48)], [.75, 1], HNG); two(foil, [q(.485), q(.55)], [.735, 1]); two(foil, [q(.555), q(e)], [.75, 1], HNG); foil(b, [q(e + .002), T], 't'); for (const u of [.2, .55, .75]) rib(foil, b, R0, T, u, [.03, .73], INK, .02);
    for (const u of [.12, .3, .44, .6, .78]) { const w = q(u), z = w.z - w.c * .74; cv(b, [[w.x - .035, w.y - .05, z + .34], [w.x + .035, w.y - .05, z + .34], [w.x - .035, w.y - .04, z - .3], [w.x + .035, w.y - .04, z - .3], [w.x - .03, w.y - .2, z + .1], [w.x + .03, w.y - .2, z + .1], [w.x - .03, w.y - .19, z - .16], [w.x + .03, w.y - .19, z - .16]], LO, { bv: .01 }); }
    if (B) { const F = [{ y: T.y - .01, x: T.x, z: T.z, c: .62, t: .1 }, { y: T.y + .1, x: s * 11.78, z: -.36, c: .57, t: .1 }, { y: T.y + .4, x: s * 11.88, z: -.58, c: .45, t: .1 }, { y: T.y + 1.26, x: s * 12.0, z: -1.02, c: .27, t: .1 }]; fin(b, F, 't'); } else { lat(b, [[.001, .3], [.035, .22], [.05, .05], [.045, -.3], [.02, -.56], [.001, -.6]], s * (X + .02), T.y, T.z - .06, UP, { seg: 10, crease: 1 }); for (const [h, z] of [[.36, -.24], [-.44, -.2]]) fin(b, [{ y: T.y, x: s * (X + .03), z: T.z - .08, c: .54, t: .08 }, { y: T.y + h, x: s * (X + .1), z: T.z - .08 + z, c: .46, t: .08 }], W3); } b.box(.05, .05, .1, s * (X + .04), T.y, T.z - .04, s > 0 ? RED : GRN);
    /* V tail 30 degrees up, with rudders and hinge blisters */
    const V0 = B ? { x: s * .22, y: .46, z: -2.75 + D, c: 1.42, t: .11 } : { x: s * .3, y: .18, z: -2.72, c: 1.36, t: .11 }, V1 = B ? { x: s * 2.78, y: 1.98, z: -3.42 + D, c: .7, t: .1 } : { x: s * 3.16, y: 2.06, z: -3.48, c: .62, t: .1 }, v = u => mix(V0, V1, u); two(foil, [V0, v(.72)], [0, .64]); two(foil, [v(.06), v(.72)], [.655, 1], HNG); foil(b, [v(.722), V1], 't'); for (const u of [.2, .62]) { const w = v(u); b.box(.05, .1, .5, w.x, w.y - .06, w.z - w.c * .62, LO, { bevel: .02, rz: s * .53 }); }
    /* bomb inboard, missiles outboard */
    const w1 = q(B ? .19 : .195), w2 = q(B ? .34 : .32), zc = w1.z - w1.c * .4; pylon(b, w1.x, w1.y - .06, zc, 1.3, .3, UP, .06); pylon(b, w2.x, w2.y - .05, zc, 1.0, .24, UP, .05);
    { const y = w1.y - .5; if (B) { lat(b, [[.001, -1.5], [.09, -1.5], [.135, -1.1], [.14, .8], [.12, 1.1], [.07, 1.42], [.001, 1.55]], w1.x, y, zc, BR, { seg: 16, crease: .8 }); for (const a of [PI / 4, -PI / 4]) { b.box(.62, .02, .3, w1.x, y, zc - 1.3, BR, { rz: a }); b.box(.4, .02, 1.1, w1.x, y, zc + .1, BR, { rz: a }); } } else { lat(b, [[.001, -1.6], [.09, -1.55], [.1, -.95], [.137, -.55], [.137, .55], [.09, .95], [.075, 1.02], [.075, 1.35], [.05, 1.4], [.055, 1.6], [.001, 1.66]], w1.x, y, zc, OL, { seg: 16, crease: .8 }); lat(b, [[.077, 1.05], [.079, 1.05], [.079, 1.34], [.077, 1.34]], w1.x, y, zc, LT, { seg: 16 }); for (const a of [PI / 4, -PI / 4]) { b.box(.62, .022, .5, w1.x, y, zc - 1.28, LT, { rz: a }); b.box(.42, .022, .24, w1.x, y, zc + 1.2, LT, { rz: a }); } } }
    { const y = w2.y - .3; b.box(.5, .07, 1.1, w2.x, y, zc, W3, { bevel: .015 }); for (const [dx, dy] of B ? [[-.24, -.12], [.24, -.12], [0, -.24]] : [[-.22, -.13], [.22, -.13]]) missile(b, w2.x + dx, y + dy, zc - (B ? 1.0 : .85), B ? 1.8 : 1.63, .09, B ? BR : OL, [[.02, 1.85, .12], [.5, 1.7, .1]], B ? LT : 'g'); }
  });
  const V = [{ y: -.2, x: 0, z: -2.72 + D, c: B ? 1.24 : 1.36, t: .11 }, { y: -1.38, x: 0, z: -3.28 + D, c: .74, t: .1 }]; fin(b, V, LO, { r: [0, .66] }); fin(b, [mix(...V, .16), V[1]], W3, { r: [.675, 1] });
  prop(b, 0, .3, -4.96 + D, 1.4, 3, .2, [0x2c2f31, 0, 0, .3, 0, .5]);
  b.meta.muzzle = [3.4, -.4, 1.2]; b.meta.muzzle2 = [-3.4, -.4, 1.2]; b.meta.mh = 2.2; grow(b, .46);
}

/* ---------------------------------------------------------------- drones */
Object.assign(DRONE, {
  /* MQ-9A Reaper: 11.0 x 20.1 m */
  reaper2(b) { mq9(b, 0); },
  /* Protector RG1 (MQ-9B): 11.7 x 24 m, tall upturned tips, satcom dome behind the nose, dark undersides */
  protector2(b) { mq9(b, 1); },
  /* Switchblade 600: square-shouldered tube with two pairs of straight wings in tandem, front low and rear high */
  switchblade(b) {
    const B1 = A(0x5c6250, .1, .6), WG = A(0xa9a890, .1, .6), B2 = A(0x3c4236, .1, .6), CF = A(0x1e2022, .3, .45);
    const rr = (z, w, h, r) => ({ at: z, pts: S.rr(w, h, r, 0, 0, 4) }); b.loft([rr(1.32, .2, .2, .1), rr(1.24, .3, .3, .12), rr(1.0, .36, .36, .09), rr(-1.0, .36, .36, .09), rr(-1.2, .28, .28, .1), rr(-1.28, .16, .16, .08)], 0, 0, 0, B1, { crease: .6 });
    for (const [z, w, c] of [[.9, .05, 'k'], [.44, .22, 't'], [-.3, .03, 'k'], [-.72, .1, B2]]) b.loft([rr(z, .372, .372, .09), rr(z - w, .372, .372, .09)], 0, 0, 0, c, { crease: .6 });
    /* blunt sensor nose */
    b.sph(.155, 0, -.03, 1.34, CF, { seg: 16 }); b.cyl(.08, .02, -.03, -.04, 1.475, SENS, { rx: HP, seg: 14 }); b.cyl(.035, .02, .085, .03, 1.45, OPT, { rx: HP, seg: 10 });
    b.sym(s => {
      foil(b, [{ x: 0, y: -.17, z: .62, c: .42, t: .11 }, { x: s * 1.7, y: -.1, z: .56, c: .36, t: .1 }], WG, { r: [0, .7] }); foil(b, [{ x: 0, y: -.17, z: .62, c: .42, t: .11 }, { x: s * 1.7, y: -.1, z: .56, c: .36, t: .1 }], B2, { r: [.71, 1] }); foil(b, [{ x: s * 1.28, y: -.117, z: .578, c: .378, t: .13 }, { x: s * 1.72, y: -.099, z: .562, c: .36, t: .13 }], 't');
      foil(b, [{ x: 0, y: .2, z: -.54, c: .42, t: .11 }, { x: s * 1.7, y: .28, z: -.6, c: .36, t: .1 }], WG, { r: [0, .7] }); foil(b, [{ x: 0, y: .2, z: -.54, c: .42, t: .11 }, { x: s * 1.7, y: .28, z: -.6, c: .36, t: .1 }], B2, { r: [.71, 1] }); foil(b, [{ x: s * 1.28, y: .26, z: -.582, c: .378, t: .13 }, { x: s * 1.72, y: .281, z: -.598, c: .36, t: .13 }], 't');
      fin(b, [{ y: .16, x: s * .14, z: -.94, c: .28, t: .1 }, { y: .54, x: s * .3, z: -1.06, c: .18, t: .1 }], B2);
    });
    for (const [y, z] of [[-.2, .42], [.215, -.75]]) b.cyl(.075, .05, 0, y, z, CF, { seg: 12 }); b.box(.016, .1, .12, 0, .23, .1, B2);
    prop(b, 0, 0, -1.34, .38, 2, .09, CF); lat(b, [[.07, .06], [.07, -.03], [.035, -.1], [.001, -.12]], 0, 0, -1.34, B2, { seg: 12, crease: 1 });
    b.meta.muzzle = [0, 0, 1.4]; b.meta.mh = .6;
  },
  /* Altius-600M in decimetres: 1.0 x 2.54 m. Fat nose tube waisting to a thin boom, two swung-out wings stacked on the back, drooped tail pair right ahead of the folding propeller */
  altius2(b) {
    const A1 = A(0xc9cdca, .12), A2 = A(0x9aa1a3, .15), A3 = A(0x43494c, .3), CF = A(0x24272a, .35, .45), CF2 = A(0x34383b, .35, .5);
    lat(b, [[.001, 5.0], [.32, 4.98], [.5, 4.9], [.62, 4.72], [.7, 4.4], [.76, 3.9], [.76, 3.2], [.001, 3.2]], 0, 0, 0, A3, { seg: 26, crease: .6 }); b.cyl(.2, .04, 0, 0, 5.0, SENS, { rx: HP, seg: 16 }); for (let i = 0; i < 4; i++) { const a = i * HP + .78; b.box(.16, .04, .4, Math.cos(a) * .7, Math.sin(a) * .7, 4.5, CF, { rz: a + HP }); } lat(b, [[.76, 3.5], [.775, 3.5], [.775, 3.36], [.76, 3.36]], 0, 0, 0, 0xc8a832, { seg: 26 });
    const fr = spl([[3.2, 1.5, -.75, .75, 2], [.9, 1.5, -.75, .75, 2], [.2, 1.36, -.6, .75, 2.1], [-.6, 1.02, -.22, .75, 2.3], [-1.2, .86, -.08, .74, 2.4], [-3.0, .84, -.06, .72, 2.4], [-4.1, .82, -.06, .7, 2.2], [-4.4, .74, -.02, .66, 2]], 3); b.loft(fr.map(q => fus(...q, 0, 24)), 0, 0, 0, A1, { crease: 1 });
    b.loft([[2.75, 1.53, -.765, .765, 2], [1.95, 1.53, -.765, .765, 2]].map(q => fus(...q, 0, 24)), 0, 0, 0, 't', { crease: .5 }); b.loft([[-1.9, .88, -.08, .74, 2.4], [-1.96, .88, -.08, .74, 2.4]].map(q => fus(...q, 0, 20)), 0, 0, 0, INK, { crease: .5 });
    lat(b, [[.36, 0], [.36, -.16], [.24, -.42], [.001, -.62]], 0, .32, -4.42, CF, { seg: 18, crease: .8 });
    /* wing pivots, left half riding over the right */
    b.box(.9, .2, 1.5, 0, .82, 1.1, A2, { bevel: .06 }); b.cyl(.24, .34, 0, .98, 1.1, CF, { seg: 16 }); b.box(.14, .4, .34, 0, 1.0, .1, A2, { bevel: .03 }); 
    b.sym(s => {
      const h = s > 0 ? 1.1 : .96, R = { x: s * -.3, y: h, z: 1.72, c: 1.2, t: .13 }, T = { x: s * 12.7, y: h + .4, z: 1.3, c: .84, t: .11 }, q = u => mix(R, T, u); foil(b, [R, q(.8)], CF, { r: [0, .72] }); foil(b, [R, q(.35)], CF, { r: [.72, 1] }); foil(b, [q(.355), q(.8)], CF2, { r: [.745, 1] }); foil(b, [q(.802), T], 't'); rib(foil, b, R, T, .35, [.02, .72], A2);
      const V0 = { x: s * .22, y: .22, z: -3.42, c: .78, t: .1 }, V1 = { x: s * 2.05, y: -2.55, z: -3.95, c: .64, t: .1 }, v = u => mix(V0, V1, u); fin(b, [V1, V0].map(z => ({ ...z })), A1, { r: [0, .66] }); fin(b, [v(.96), v(.12)], CF2, { r: [.68, 1] }); fin(b, [{ ...V1, t: .14 }, { ...v(.72), t: .14 }], 't'); b.box(.2, .24, .8, s * .3, .2, -3.8, A2, { bevel: .05 });
    });
    prop(b, 0, .32, -4.72, 1.2, 2, .3, CF);
    b.meta.muzzle = [0, 0, 5.2]; b.meta.mh = 2; grow(b, .26);
  },
});
export { A, NOZ, RED, GRN, WHT, INK, at, hull, onSkin, skin, skin2, mark, seam, patch, rib, disc, blades, tailBlades, pylon, wheel, glass, chinook };
