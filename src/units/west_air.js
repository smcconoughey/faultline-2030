/* Aircraft of the United States and the United Kingdom, registered under their own type names. Forward is +z. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { RUB } from './common.js';
import { HELI, JET, DRONE, naca, foil, fin, fus, slab, missile, prop, spl, lens, mix, glow } from './air.js';
import { TAU, lat, P2, P3, LAMP, GUNM, HOLE, CHROME, SENS, OPT, cv, cvm, cv2, bar, rail, ball, whip, pane } from './west_kit.js';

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
const skin2 = (b, rows, z0, z1, a0, a1, col, o) => { skin(b, rows, z0, z1, a0, a1, col, o); skin(b, rows, z0, z1, PI - a1, PI - a0, col, o); };
/* panel break round the body, sawtoothed doors get their own */
const seam = (b, rows, z, a0, a1, col = INK, w = .012) => skin(b, rows, z + w, z - w, a0, a1, col, { d: .005 });
/* painted patch on a wing or fin: span a..c of root to tip, chord range r */
const patch = (f, b, R, T, a, c, r, col, k = .006) => f(b, [a, c].map(u => { const q = mix(R, T, u); q.t += k; return q; }), col, { r });
/* chordwise line at span u, spanwise line at chord c */
const rib = (f, b, R, T, u, r = [.02, .98], col = INK) => patch(f, b, R, T, u - .004, u + .004, r, col, .003);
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
    const a = (o.a0 ?? .4) + i * TAU / n, L = [[.05, .5, 0, .4], [.11, .5, 0, .4], [.14, 1, 0, .16], ...st], k = L.length - (o.cap || 2);
    b.loft(L.slice(0, k + 1).map(foilAt), x, y, z, col, { axis: 'x', ry: a, crease: 1.1 }); b.loft(L.slice(k).map(foilAt), x, y, z, o.tip || 0xb9b48a, { axis: 'x', ry: a, crease: 1.1 });
    b.box(R * .09, .11, c * .6, x + Math.cos(a) * R * .085, y + .05, z - Math.sin(a) * R * .085, 'm', { ry: a, bevel: .02 }); bar(b, [x + Math.cos(a + .5) * hr * 1.1, y - .26, z - Math.sin(a + .5) * hr * 1.1], [x + Math.cos(a + .22) * R * .08, y + .02, z - Math.sin(a + .22) * R * .08], .018, 's', 5);
    b.cyl(.03, c * .7, x + Math.cos(a) * R * .12, y + .06, z - Math.sin(a) * R * .12, 's', { rx: HP, ry: a, seg: 6 });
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
/* F-35: one fat engine body, clipped wing, canted fins. stovl = the B: humped lift-fan bay behind a short canopy, stores under the wings */
function f35x(b, stovl) {
  const G1 = stovl ? A(0x7d868d, .45, .46) : A(0x8b9399, .45, .44), G2 = stovl ? A(0x575f66, .4, .5) : A(0x676f76, .45, .46), G3 = A(0x434a50, .4, .5), GE = stovl ? A(0xa3abb0, .4, .45) : A(0xb9c0c4, .4, .42), Y = .64;
  const fr = spl([[4.0, .03, .02, .02, .58, 1.5], [3.7, .34, .15, .13, .6, 1.5], [3.15, .7, .3, .26, .62, 1.6], [2.5, 1.0, .42, .35, Y, 1.75], [1.8, 1.2, .52, .42, Y, 1.95], [1.0, 1.3, .6, .46, Y, 2.1], [0, 1.32, .6, .48, Y, 2.2], [-1.2, 1.22, .56, .46, Y, 2.2], [-2.4, 1.04, .48, .4, Y, 2.2], [-3.1, .9, .42, .36, Y, 2.2]]);
  hull(b, fr.filter(q => q[0] >= 3.14), GE); hull(b, fr.filter(q => q[0] <= 3.16), G1); skin(b, fr, 3.18, 3.1, .04, PI - .04, G3, { d: .006, slant: -.3 });
  const sl = spl([[1.62, 1.85, .1, .32, Y, 2.3, 4], [1.0, 2.14, .28, .4, Y, 2.3, 4], [.2, 2.26, .38, .42, Y, 2.3, 4], [-1.0, 2.28, .4, .42, Y, 2.3, 4], [-2.1, 2.14, .35, .37, Y, 2.3, 4], [-3.0, 1.8, .27, .3, Y, 2.3, 4]]); hull(b, sl, G1);
  /* canopy: long and faired on the A, chopped short on the B */
  canopy(b, stovl ? [[3.15, .08, .86, .92], [2.86, .48, .84, 1.2], [2.5, .66, .88, 1.42], [2.12, .68, .92, 1.46], [1.86, .6, .98, 1.42], [1.72, .44, 1.0, 1.36]] : [[3.15, .08, .86, .92], [2.86, .48, .84, 1.18], [2.46, .66, .88, 1.4], [2.05, .68, .92, 1.45], [1.62, .6, .98, 1.38], [1.2, .36, 1.02, 1.26]], [0x8f6e28, 0, 0, .95, 0, .08], [[2.62, .02, -.05]], G3); b.box(.3, .4, .16, 0, 1.08, 2.05, 'k', { rx: -.2, bevel: .04 }); b.sph(.12, 0, 1.24, 2.2, 0x4a5244, { seg: 10 });
  if (stovl) {
    /* lift-fan bay: broad hump, two-piece door outlined in black, auxiliary intake louvres behind it */
    const hp = spl([[1.86, .62, .2, .3, 1.16, 2.6], [1.5, .98, .42, .3, 1.16, 2.8], [1.0, 1.08, .47, .3, 1.14, 3], [.4, 1.06, .42, .3, 1.12, 3], [-.3, .9, .28, .3, 1.08, 2.8], [-1.6, .72, .14, .3, 1.04, 2.6], [-3.0, .5, .06, .2, .98, 2.4]]); hull(b, hp, G1);
    skin(b, hp, 1.62, .42, HP - .95, HP - .02, G2, { d: .012 }); skin(b, hp, 1.62, .42, HP + .02, HP + .95, G2, { d: .012 }); seam(b, hp, 1.64, .55, PI - .55, INK, .018); seam(b, hp, .4, .55, PI - .55, INK, .018); skin(b, hp, 1.6, .44, HP - .025, HP + .025, INK, { d: .014 });
    skin(b, hp, .3, -.42, HP - .8, HP + .8, HOLE, { d: .008 }); for (let i = 0; i < 6; i++) skin(b, hp, .28 - i * .12, .22 - i * .12, HP - .8, HP + .8, GE, { d: .035 }); skin(b, hp, .33, .29, HP - .86, HP + .86, G2, { d: .03 }); skin(b, hp, -.42, -.46, HP - .86, HP + .86, G2, { d: .03 }); skin(b, hp, -1.0, -1.6, HP - .8, HP + .8, 't', { d: .012 });
  } else {
    const hp = spl([[1.5, .5, .16, .3, 1.14, 2.6], [.8, .68, .18, .3, 1.13, 2.6], [-.5, .74, .16, .3, 1.1, 2.6], [-2.0, .68, .1, .3, 1.02, 2.6], [-3.0, .52, .04, .2, .98, 2.4]]); hull(b, hp, G1); skin(b, hp, .9, -1.8, HP - .9, HP + .9, G2, { d: .01 }); skin(b, hp, .5, -.1, HP - .5, HP + .5, GE, { d: .02, slant: .3 }); seam(b, hp, -.8, .5, PI - .5, G3);
  }
  cvm(b, [[.14, .4, 3.1], [.14, .36, 2.8], [.08, .3, 2.98], [.08, .28, 2.78]], SENS, { bv: .008 }); skin2(b, sl, .8, -.3, .45, .95, G2, { d: .01, slant: .15 });
  b.sym(s => {
    /* swept-forward intake lip over a smooth bump */
    cv(b, [[s * .5, .3, 1.95], [s * .5, .84, 2.18], [s * 1.1, .4, 1.58], [s * 1.12, .82, 1.74], [s * .5, .26, .9], [s * .5, .86, .9], [s * 1.12, .34, .9], [s * 1.14, .84, .9]], G1, { bv: .015 }); pane(b, [[s * .56, .36, 1.95], [s * 1.05, .44, 1.62], [s * 1.06, .79, 1.75], [s * .56, .8, 2.11]], 0, 1, 0, 1, { col: HOLE, fcol: GE, fw: .035, fh: .02, h: .006, in: [s * .8, .6, 1] }); b.sph(.15, s * .53, .6, 1.95, G2, { seg: 14, sz: 1.5 });
    const R = { x: s * 1.05, y: Y, z: 1.15, c: 3.3, t: .045 }, T = { x: s * 2.95, y: Y - .04, z: -1.05, c: .95, t: .045 }, K = mix(R, T, .8), K0 = mix(R, T, .06);
    foil(b, [R, K], G1, { r: [.085, .74] }); foil(b, [R, K0], G1, { r: [0, .085] }); foil(b, [K0, K], GE, { r: [0, .078] }); foil(b, [R, K0], G1, { r: [.74, 1] }); foil(b, [K0, K], G2, { r: [.75, 1] }); foil(b, [mix(R, T, .803), T], 't'); patch(foil, b, R, T, .14, .46, [.2, .56], G2); patch(foil, b, R, T, .54, .76, [.3, .66], G2); rib(foil, b, R, T, .5, [.09, .74], G3); b.box(.04, .04, .1, s * 2.97, Y - .04, -1.35, s > 0 ? RED : GRN); if (stovl) disc(b, R, T, .64, .44, [[.3, A(0x2f4a78, .1)], [.125, A(0xb03a34, .1)]]);
    const SR = { x: s * 1.0, y: .62, z: -2.2, c: 1.9, t: .04 }, ST = { x: s * 2.2, y: .62, z: -3.35, c: .7, t: .04 }; foil(b, [SR, ST], G1, { r: [.07, 1] }); foil(b, [SR, ST], GE, { r: [0, .065] }); patch(foil, b, SR, ST, .2, .74, [.3, .72], G2);
    const FR = { y: .86, x: s * .74, z: -1.1, c: 2.15, t: .05 }, FT = { y: 2.24, x: s * 1.42, z: -2.4, c: .88, t: .045 }, FK = mix(FR, FT, .6); fin(b, [FR, FK], G1, { r: [.06, .7] }); fin(b, [FR, FK], GE, { r: [0, .055] }); fin(b, [FR, FK], G2, { r: [.71, 1] }); fin(b, [mix(FR, FT, .605), FT], 't', { r: [0, .7] }); fin(b, [mix(FR, FT, .605), FT], G2, { r: [.71, 1] }); patch(fin, b, FR, FT, .1, .42, [.2, .58], G2);
    b.box(.42, .014, 1.9, s * .32, .15, -.1, G2);
    if (stovl) {
      { const w = mix(R, T, .34); pylon(b, w.x, w.y - .06, -.2, 1.1, .2, G2); lat(b, [[.001, -1.0], [.09, -.98], [.14, -.7], [.15, .3], [.11, .62], [.07, .74], [.07, .9], [.04, .96], [.001, .97]], w.x, w.y - .4, -.2, A(0x5c6650, .1), { seg: 14, crease: .8 }); for (const a of [PI / 4, -PI / 4]) { b.box(.62, .02, .24, w.x, w.y - .4, -1.08, A(0x5c6650, .1), { rz: a }); b.box(.4, .02, .16, w.x, w.y - .4, .56, G2, { rz: a }); } b.cyl(.05, .03, w.x, w.y - .4, .78, SENS, { rx: HP, seg: 10 }); }
      { const w = mix(R, T, .66); pylon(b, w.x, w.y - .04, -.85, .8, .12, G2); missile(b, w.x, w.y - .22, -1.75, 1.8, .05, A(0xd6d8d4, .1), [[.0, 3.8, .1], [.8, 2.6, .05]], G3); }
    }
  });
  nozzle(b, 0, Y, -3.05, .42, .78);
  b.meta.muzzle = [.3, .16, .5]; b.meta.muzzle2 = [-.3, .16, .5]; b.meta.mh = 2.4; b.meta.exhaust = [[0, Y, -3.85]];
}

Object.assign(JET, {
  /* Eurofighter Typhoon: long foreplanes ahead of a cropped delta, smiling chin intake, one tall fin */
  typhoon2(b) {
    const RND = [[.36, A(0x2f4a78, .1)], [.15, A(0xb03a34, .1)]], G1 = A(0x98a1a8), G2 = A(0x7a848c), G3 = A(0x59636b), GL = A(0xb4bcc2), MIS = A(0xd6d8d4, .1), DK = A(0x3a4248);
    const fr = spl([[5.3, .03, .015, .015, .6, 2], [5.05, .2, .1, .1, .6, 2], [4.5, .44, .22, .22, .63, 2.1], [3.9, .66, .32, .32, .68, 2.2], [3.3, .8, .37, .4, .74, 2.4], [2.6, .92, .4, .46, .8, 2.6], [1.8, 1.06, .42, .5, .82, 2.6], [.8, 1.24, .44, .52, .82, 2.8], [-.6, 1.42, .44, .54, .8, 2.8], [-2.2, 1.56, .42, .52, .78, 2.8], [-3.3, 1.5, .4, .46, .76, 2.6], [-4.0, 1.36, .36, .38, .74, 2.5]]);
    hull(b, fr.filter(q => q[0] >= 3.9), GL); hull(b, fr.filter(q => q[0] <= 3.9), G1); b.cyl(.012, .5, 0, .6, 5.5, 'm', { rx: HP, seg: 5 });
    /* humped spine from the canopy to the fin, airbrake panel */
    const sp = spl([[2.4, .5, .1, .3, 1.14, 2.4], [1.8, .62, .24, .3, 1.16, 2.4], [.6, .62, .24, .3, 1.16, 2.5], [-1.0, .54, .2, .3, 1.12, 2.5], [-2.6, .4, .14, .3, 1.06, 2.4], [-4.1, .24, .08, .2, 1.0, 2.2]]); hull(b, sp, G1);
    skin(b, sp, 1.5, .1, HP - .6, HP + .6, G2, { d: .008 }); seam(b, sp, -.5, .3, PI - .3); seam(b, sp, -1.8, .3, PI - .3);
    canopy(b, [[4.0, .1, .92, .98], [3.75, .4, .88, 1.2], [3.35, .6, .86, 1.46], [2.9, .68, .9, 1.58], [2.5, .64, .96, 1.54], [2.1, .46, 1.02, 1.4], [1.9, .3, 1.08, 1.34]], [0x39474f, 0, 0, .95, 0, .08], [[3.42, .022, -.06], [2.3, .02, 0]], G2);
    b.sph(.055, .16, 1.06, 4.0, SENS, { seg: 10 }); b.cyl(.05, .06, -.2, 1.02, 3.98, G2, { seg: 8 }); for (const z of [3.9, 4.55]) seam(b, fr, z, 0, TAU - .001);
    skin2(b, fr, 3.2, 2.5, -.1, .3, G2, { d: .006 }); skin2(b, fr, .4, -.8, .35, .75, G2, { d: .006 });
    /* the intake: a wide box slung under the body, lower lip curved into a smile, splitter down the middle */
    const sm = (z, w, yt, yb, up) => { const p = [], m = 10; for (let i = 0; i <= m; i++) { const u = 1 - 2 * i / m; p.push([u * w / 2 * (1 - .05 * Math.abs(u) ** 6), yb + up * Math.abs(u) ** 2.2]); } for (let i = 0; i <= 5; i++) p.push([(-1 + 2 * i / 5) * w / 2 * .98, yt]); return { at: z, pts: p }; };
    b.loft([sm(2.62, 1.34, .46, .02, .16), sm(2.5, 1.46, .5, -.06, .18), sm(1.6, 1.52, .6, -.1, .18), sm(.2, 1.54, .6, -.08, .2), sm(-1.6, 1.5, .5, .06, .16), sm(-2.8, 1.36, .5, .22, .1)], 0, 0, 0, G1, { crease: .8 });
    b.sym(s => { const p = sm(0, 1.2, .4, .05, .15).pts.filter(q => q[0] * s > .035 || Math.abs(q[0]) < .001).map(q => [Math.abs(q[0]) < .001 ? s * .035 : q[0], q[1]]); b.loft([{ at: 2.56, pts: p }, { at: 2.632, pts: p }], 0, 0, 0, HOLE); });
    cvm(b, [[.66, .5, 2.86], [.66, .55, 2.0], [.66, .46, 2.84], [.66, .46, 2.0]], G2, { bv: .01 }); b.box(.05, .4, .3, 0, .22, 2.56, G1);
    b.sym(s => {
      const R = { x: s * .56, y: .72, z: 2.15, c: 5.05, t: .04 }, T = { x: s * 3.45, y: .66, z: -1.75, c: .92, t: .04 }, K0 = mix(R, T, .1), K1 = mix(R, T, .52), K = mix(R, T, .985);
      /* delta wing: slats, two elevons, access panels */
      foil(b, [R, K], G1, { r: [.05, .8] }); foil(b, [R, K0], G1, { r: [0, .05] }); foil(b, [mix(R, T, .16), K], GL, { r: [0, .048] }); foil(b, [R, mix(R, T, .16)], G1, { r: [0, .05] });
      foil(b, [R, K0], G1, { r: [.8, 1] }); foil(b, [mix(R, T, .11), mix(R, T, .5)], G2, { r: [.808, 1] }); foil(b, [K1, mix(R, T, .95)], G2, { r: [.808, 1] }); foil(b, [mix(R, T, .95), K], G1, { r: [.8, 1] });
      patch(foil, b, R, T, .14, .44, [.3, .62], G2); patch(foil, b, R, T, .52, .82, [.26, .66], G2); rib(foil, b, R, T, .48, [.06, .8], G3); spar(foil, b, R, T, .18, .1, .95, G3); if (s < 0) disc(b, R, T, .67, .46, RND);
      for (const u of [.2, .42, .62, .86]) { const w = mix(R, T, u); b.box(.07, .07, w.c * .22, w.x, w.y - w.t * w.c * .3 - .02, w.z - w.c * .84, G2, { bevel: .015 }); }
      /* wingtip pods in the team colour */
      lat(b, [[.001, 1.35], [.05, 1.2], [.09, .9], [.105, .5], [.105, -.75], [.075, -1.0], [.001, -1.05]], s * 3.52, .65, -2.0, 't', { seg: 14, crease: 1 }); lat(b, [[.001, 1.36], [.052, 1.2], [.075, 1.02], [.001, 1.0]], s * 3.52, .65, -2.0, DK, { seg: 12, crease: 1 }); b.box(.03, .04, .08, s * 3.62, .66, -1.6, s > 0 ? RED : GRN);
      /* foreplanes: well forward, drooped a little */
      const CR = { x: s * .34, y: .84, z: 4.0, c: 1.28, t: .05 }, CT = { x: s * 1.72, y: .72, z: 2.75, c: .42, t: .05 }; foil(b, [CR, CT], G1, { r: [.12, 1] }); foil(b, [CR, CT], GL, { r: [0, .12] }); patch(foil, b, CR, CT, .25, .8, [.36, .82], G2); b.cyl(.1, .12, s * .4, .82, 3.36, G2, { rz: HP, seg: 12 });
      /* strakes behind the cockpit, nozzles */
      foil(b, [{ x: s * .44, y: .98, z: 2.6, c: 1.0, t: .05 }, { x: s * .64, y: 1.06, z: 2.2, c: .5, t: .05 }], G2); nozzle(b, s * .37, .74, -4.0, .35, .78);
      /* Meteor missiles tucked under the body edge, a triple rack of Brimstone inboard, Meteor and short-range missile outboard */
      for (const z of [-.2, -2.6]) missile(b, s * .66, .02, z - .3, 2.0, .06, MIS, [[.0, 3.2, .12], [.52, 2.6, .1]], G3);
      { const w = mix(R, T, .3); pylon(b, w.x, w.y - .06, -.4, 1.4, .22, G2); b.box(.42, .06, .9, w.x, w.y - .3, -.36, G3, { bevel: .015 }); for (const [dx, dy] of [[-.2, -.4], [.2, -.4], [0, -.54]]) missile(b, w.x + dx, w.y + dy, -.95, 1.35, .062, DK, [[.02, 2.8, .12], [.6, 2.4, .1]], MIS); }
      { const w = mix(R, T, .56); pylon(b, w.x, w.y - .05, -1.0, 1.0, .16, G2); missile(b, w.x, w.y - .3, -2.05, 2.3, .062, MIS, [[.0, 3.6, .12], [.5, 3, .1]], G3); }
      { const w = mix(R, T, .82); pylon(b, w.x, w.y - .04, -1.7, .7, .1, G2); missile(b, w.x, w.y - .2, -2.55, 1.75, .045, MIS, [[.0, 4.2, .1], [.8, 3, .05]], DK); }
    });
    /* tall fin: cooling scoop at its root, dielectric cap, rudder, a wide team band */
    const FR = { y: 1.08, x: 0, z: -.95, c: 3.05, t: .055 }, FT = { y: 3.15, x: 0, z: -3.35, c: .98, t: .05 };
    fin(b, [FR, mix(FR, FT, .92)], G1, { r: [0, .74] }); fin(b, [FR, mix(FR, FT, .92)], G2, { r: [.748, 1] }); fin(b, [mix(FR, FT, .92), FT], G3); fin(b, [mix(FR, FT, .55), mix(FR, FT, .9)].map(q => ({ ...q, t: q.t + .012 })), 't', { r: [.03, .72] }); rib(fin, b, FR, FT, .3, [.02, .74]);
    b.loft([[-.55, .2, 1.1, 1.36], [-.7, .26, 1.1, 1.42], [-1.6, .16, 1.1, 1.36]].map(q => fus(...q, 3, 0, 12)), 0, 0, 0, G2, { crease: .8 }); b.box(.16, .16, .02, 0, 1.26, -.545, HOLE);
    b.box(.14, .1, .3, 0, 1.1, -4.05, G2, { bevel: .02 }); b.box(.05, .05, .05, 0, 1.1, -4.22, WHT);
    b.meta.muzzle = [1.43, .3, .5]; b.meta.muzzle2 = [-1.43, .3, .5]; b.meta.mh = 2.6; b.meta.exhaust = [[.37, .74, -4.85], [-.37, .74, -4.85]];
  },
  /* F-22: gold canopy, chined nose, diamond wing and tail, two tall canted fins, flat slit nozzles */
  raptor2(b) {
    const G1 = A(0x929ba2, .45, .42), G2 = A(0x68727a, .45, .45), G3 = A(0x4c555c, .4, .5), GE = A(0xbcc4c9, .4, .42), Y = .64, LN = G3;
    /* chined forebody flowing into the spine; radome a shade lighter */
    const fr = spl([[4.95, .03, .02, .02, .58, 1.5], [4.6, .3, .13, .11, .6, 1.5], [4.0, .66, .26, .21, .62, 1.55], [3.4, .94, .36, .27, Y, 1.55], [2.7, 1.16, .44, .31, Y, 1.65], [2.1, 1.3, .52, .33, Y, 1.8], [1.5, 1.32, .58, .33, Y, 1.95], [.8, 1.2, .53, .33, Y, 2], [-.2, .98, .46, .33, Y, 2], [-1.2, .76, .41, .3, Y, 2], [-2.4, .54, .34, .28, Y, 2], [-3.2, .3, .22, .2, Y, 2]]);
    hull(b, fr.filter(q => q[0] >= 3.99), GE); hull(b, fr.filter(q => q[0] <= 4.01), G1); skin(b, fr, 4.0, 3.93, .04, PI - .04, LN, { d: .006, slant: -.35 }); b.cyl(.01, .32, 0, .58, 5.08, 'm', { rx: HP, seg: 5 });
    /* wide engine slab under it */
    const sl = spl([[2.02, 2.42, .07, .32, Y, 2.3, 4], [1.5, 2.46, .22, .36, Y, 2.3, 4], [.8, 2.52, .38, .36, Y, 2.3, 4], [-.6, 2.62, .41, .36, Y, 2.3, 4], [-2.1, 2.68, .37, .32, Y, 2.3, 4], [-3.3, 2.62, .3, .25, Y, 2.3, 4], [-3.72, 2.5, .27, .21, Y, 2.3, 4]]); hull(b, sl, G1);
    canopy(b, [[3.8, .08, .92, .98], [3.45, .48, .88, 1.24], [3.0, .68, .9, 1.47], [2.55, .72, .94, 1.52], [2.1, .64, .98, 1.42], [1.75, .4, 1.0, 1.26]], [0xc8942a, 0, 0, .95, 0, .08], [[3.36, .02, -.05], [2.02, .018, 0]], G3);
    b.box(.26, .1, .3, 0, 1.0, 3.3, 'k', { bevel: .03 }); b.box(.3, .4, .16, 0, 1.12, 2.35, 'k', { rx: -.2, bevel: .04 }); b.sph(.12, 0, 1.28, 2.5, 0x4a5244, { seg: 10 });
    /* darker saddle down the back, sawtooth panels, refuelling door, spine lights */
    skin(b, fr, 1.45, -1.9, HP - .5, HP + .5, G2, { d: .012 }); skin2(b, sl, 1.05, .1, .5, 1.05, G2, { d: .01, slant: .12 }); skin2(b, sl, -.1, -1.9, .42, 1.02, G2, { d: .01, slant: -.1 }); seam(b, fr, .35, .5, PI - .5, LN); seam(b, fr, -.75, .5, PI - .5, LN); b.box(.2, .02, .34, 0, 1.19, .85, G3, { rx: .05 }); for (const z of [2.9, 2.2]) { seam(b, fr, z, .03, .75, LN, .01); seam(b, fr, z, PI - .75, PI - .03, LN, .01); }
    b.sym(s => {
      /* caret intakes: raked trapezoid mouth, light lip, deep black throat */
      const L = (x, k) => [[2.38 - x * .52, .3 + x * .1, k], [2.72 - x * .5, .69, k]], a = L(.5, .52), c = L(1.2, 1.2);
      cv(b, [[s * .5, a[0][1], a[0][0]], [s * .5, a[1][1], a[1][0]], [s * 1.24, c[0][1], c[0][0]], [s * 1.28, c[1][1], c[1][0]], [s * .5, .28, 1.2], [s * .5, .7, 1.2], [s * 1.24, .32, 1.2], [s * 1.3, .7, 1.2]], G1, { bv: .012 });
      const q = [[s * .56, .355, 2.12], [s * 1.18, .43, 1.8], [s * 1.2, .66, 1.98], [s * .56, .655, 2.34]]; pane(b, q, 0, 1, 0, 1, { col: HOLE, fcol: GE, fw: .035, fh: .02, h: .006, in: [s * .85, .5, 1] }); skin(b, sl, 1.95, 1.15, s > 0 ? .1 : PI - .6, s > 0 ? .6 : PI - .1, G1, { d: .02 });
      /* nacelle bulges and nozzles: upper and lower wedge flaps with sawtooth lips, hot throat between */
      b.loft(spl([[-.9, .5, .72, .94], [-2.2, .86, .72, 1.03], [-3.1, .88, .72, 1.01], [-3.7, .8, .7, .95]], 2).map(r => fus(...r, 2.8, s * .58, 20)), 0, 0, 0, G1, { crease: 1.0 }); b.loft(spl([[-2.0, .56, .8, 1.045], [-3.1, .56, .8, 1.03], [-3.6, .5, .8, .985]], 2).map(r => fus(...r, 3, s * .58, 16)), 0, 0, 0, G2, { crease: 1.0 });
      const X = [s * .2, s * .96]; cv(b, X.flatMap(x => [[x, .95, -3.6], [x, .82, -3.6], [x, .74, -4.28], [x, .7, -4.28]]).concat([[s * .58, .72, -4.46], [s * .58, .69, -4.46]]), NOZ, { bv: .012 }); cv(b, X.flatMap(x => [[x, .36, -3.6], [x, .48, -3.6], [x, .56, -4.14], [x, .53, -4.14]]).concat([[s * .58, .55, -4.32], [s * .58, .52, -4.32]]), NOZ, { bv: .012 });
      for (const dx of [-.38, .38]) cv(b, [-.02, .02].flatMap(t => [[s * .58 + dx + t, .4, -3.6], [s * .58 + dx + t, .92, -3.6], [s * .58 + dx + t, .74, -4.16], [s * .58 + dx + t, .55, -4.08]]), NOZ2, { bv: .006 }); b.box(.72, .36, .04, s * .58, .65, -3.64, HOLE); b.box(.6, .2, .03, s * .58, .65, -3.68, glow(0xff8a30)); for (let i = 0; i < 4; i++) b.box(.014, .02, .56, s * (.3 + i * .185), .855, -3.95, G3, { rx: .22 });
      /* tail boom out to the stabilator hinge */
      b.loft([{ at: -3.2, pts: S.rr(.4, .32, .12, Y, s * 1.14) }, { at: -4.05, pts: S.rr(.3, .18, .07, Y, s * 1.2) }, { at: -4.6, pts: S.rr(.08, .05, .02, Y, s * 1.25) }], 0, 0, 0, G1, { crease: 1 });
      /* wing: light leading-edge flap, separate flaperon and aileron, dark mid panels, big team tip */
      const R = { x: s * 1.2, y: Y, z: 1.55, c: 4.15, t: .045 }, T = { x: s * 3.6, y: .56, z: -.85, c: .92, t: .045 }, K = mix(R, T, .8), K0 = mix(R, T, .06), KM = mix(R, T, .46);
      foil(b, [R, K], G1, { r: [.075, .77] }); foil(b, [R, K0], G1, { r: [0, .075] }); foil(b, [K0, K], GE, { r: [0, .068] }); foil(b, [R, K0], G1, { r: [.77, 1] }); foil(b, [K0, mix(R, T, .45)], G2, { r: [.778, 1] }); foil(b, [KM, K], G2, { r: [.778, 1] }); foil(b, [mix(R, T, .803), T], 't');
      patch(foil, b, R, T, .1, .42, [.2, .5], G2); patch(foil, b, R, T, .5, .76, [.3, .68], G2); patch(foil, b, R, T, .1, .3, [.56, .72], GE, .005); rib(foil, b, R, T, .46, [.08, .76], LN); spar(foil, b, R, T, .53, .06, .46, LN); b.box(.04, .04, .1, s * 3.62, .56, -1.15, s > 0 ? RED : GRN);
      /* stabilators and fins */
      const SR = { x: s * 1.26, y: .62, z: -2.75, c: 2.0, t: .04 }, ST = { x: s * 2.42, y: .62, z: -3.75, c: .7, t: .04 }; foil(b, [SR, ST], G1, { r: [.07, 1] }); foil(b, [SR, ST], GE, { r: [0, .065] }); patch(foil, b, SR, ST, .16, .74, [.3, .74], G2);
      const FR = { y: .86, x: s * 1.08, z: -1.35, c: 2.45, t: .05 }, FT = { y: 2.5, x: s * 1.92, z: -2.45, c: .98, t: .045 }, FK = mix(FR, FT, .62); fin(b, [FR, FK], G1, { r: [.06, .7] }); fin(b, [FR, FK], GE, { r: [0, .055] }); fin(b, [FR, FK], G2, { r: [.71, 1] }); fin(b, [mix(FR, FT, .625), mix(FR, FT, .94)], 't', { r: [0, .7] }); fin(b, [mix(FR, FT, .625), mix(FR, FT, .94)], G2, { r: [.71, 1] }); fin(b, [mix(FR, FT, .942), FT], G3); patch(fin, b, FR, FT, .1, .46, [.2, .58], G2); patch(fin, b, FR, FT, .5, .56, [.12, .5], [0xcfd88a, 0, 0, 0, .4, .5]);
      /* belly: weapon bay doors with toothed edges */
      cv(b, [[.05, 1.0], [.5, 1.0], [.05, 1.2], [.05, -1.1], [.5, -1.1], [.5, 1.1]].flatMap(([x, z]) => [[s * x, .29, z], [s * x, .262, z]]), G2, { bv: .006 });
    });
    b.box(.04, .04, .1, 0, 1.0, -2.9, WHT);
    b.meta.muzzle = [1.0, .34, 1.7]; b.meta.muzzle2 = [-1.0, .34, 1.7]; b.meta.mh = 2.5; b.meta.exhaust = [[.58, .64, -4.4], [-.58, .64, -4.4]];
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
function ah64(b, uk) {
  const OD2 = A(0x565d46, .1, .6), DK = A(0x2b2f2c, .3, .5), CAP = A(0xb9b08a, .1, .5);
  const fr = spl([[2.98, .3, .14, .14, .42, 3], [2.72, .64, .34, .3, .44, 3.4], [2.2, .92, .48, .46, .46, 4], [1.4, 1.02, .54, .5, .48, 4], [.5, 1.08, .74, .5, .5, 4], [0, 1.1, 1.0, .5, .52, 3.6], [-1.0, 1.06, 1.0, .46, .54, 3.4], [-1.7, .86, .86, .3, .6, 3], [-2.4, .58, .5, .2, .86, 2.8], [-3.8, .44, .34, .2, .94, 2.6], [-5.2, .34, .24, .14, 1.0, 2.6], [-5.7, .2, .16, .1, 1.04, 2.4]], 2); hull(b, fr, 'p');
  /* cockpits: flat panes in a heavy frame */
  const C = [[[.37, .84, 2.46], [.25, 1.34, 1.9]], [[.48, .94, 1.86], [.26, 1.46, 1.8]], [[.49, 1.0, 1.24], [.27, 1.5, 1.24]], [[.5, 1.08, .8], [.28, 1.8, .78]], [[.52, 1.24, .06], [.29, 1.84, .06]]]; for (let i = 0; i < 4; i++) cvm(b, [...C[i], ...C[i + 1]].concat([[.3, .7, C[i][0][2] - .1], [.3, .7, C[i + 1][0][2]]]), SENS, { bv: .006 });
  b.sym(s => { const q = p => [s * p[0], p[1], p[2]]; for (const k of [0, 1]) rail(b, C.map(c => q(c[k])), .032, 'p', 6); C.forEach(c => bar(b, q(c[0]), q(c[1]), .03, 'p', 6)); }); for (const c of C) bar(b, [-c[1][0], c[1][1], c[1][2]], [c[1][0], c[1][1], c[1][2]], .03, 'p', 6); bar(b, [-.37, .84, 2.46], [.37, .84, 2.46], .035, 'p', 6);
  /* nose sight: rotating drum with two big windows, pilot's ball on top */
  lat(b, [[.001, -.3], [.2, -.3], [.24, -.22], [.24, .22], [.2, .3], [.001, .3]], 0, .4, 3.0, DK, { axis: 'x', seg: 18 }); b.sym(s => { b.box(.2, .26, .05, s * .14, .4, 3.22, SENS, { bevel: .015 }); b.box(.08, .5, .34, s * .35, .56, 2.88, 'p', { bevel: .025 }); }); ball(b, .15, 0, .84, 2.92, 'd', { ball: DK });
  b.sym(s => {
    /* cheek bays, step plates */
    cv(b, [[s * .5, .14, 2.3], [s * .5, .62, 2.3], [s * .6, .1, 2.0], [s * .8, .2, 1.8], [s * .8, .6, 1.8], [s * .6, .68, 1.9], [s * .5, .1, -1.2], [s * .8, .2, -.8], [s * .8, .6, -.8], [s * .5, .68, -1.3], [s * .6, .1, -.9], [s * .6, .68, -.9]], 'p', { bv: .035 }); for (const z of [1.3, .6, -.1]) b.box(.02, .36, .5, s * .805, .4, z, P2, { bevel: .006 });
    /* engine nacelles, intakes, outward-kicked cooler boxes */
    b.loft(spl([[.5, .3, 1.08, 1.4], [.38, .5, 1.0, 1.5], [0, .62, .96, 1.56], [-1.0, .64, .96, 1.58], [-1.55, .56, .98, 1.52]], 2).map(([z, w, y0, y1]) => fus(z, w, y0, y1, 3, s * .86, 18)), 0, 0, 0, 'p', { crease: 1.0 }); b.cyl(.17, .03, s * .86, 1.25, .49, HOLE, { rx: HP, seg: 14 }); b.sph(.09, s * .86, 1.25, .5, 'd', { seg: 10, sz: 1.3 }); b.box(.46, .025, .8, s * .86, 1.585, -.5, P2, { bevel: .01 }); for (let i = 0; i < 4; i++) b.box(.02, .24, .06, s * 1.175, 1.27, -.2 - i * .14, HOLE);
    cv(b, [[s * .64, 1.02, -1.45], [s * .64, 1.52, -1.45], [s * 1.18, 1.02, -1.35], [s * 1.18, 1.52, -1.35], [s * .84, 1.04, -2.2], [s * .84, 1.5, -2.2], [s * 1.42, 1.04, -1.95], [s * 1.42, 1.5, -1.95]], 'd', { bv: .04 }); for (let i = 0; i < 3; i++) { const u = .16 + i * .2; b.box(.13, .36, .03, s * (.84 + u * .9 + .02), 1.27, -2.2 + u * .4, HOLE, { ry: s * -.42 }); }
    /* stub wing, pylons */
    foil(b, [{ x: s * .5, y: .72, z: .22, c: 1.15, t: .13 }, { x: s * 2.14, y: .68, z: .06, c: .84, t: .12 }], 'p'); patch(foil, b, { x: s * .5, y: .72, z: .22, c: 1.15, t: .13 }, { x: s * 2.14, y: .68, z: .06, c: .84, t: .12 }, .62, .97, [.12, .8], 't', .012); for (const px of [1.14, 1.76]) pylon(b, s * px, .62, -.3, .72, .18, 'p', .06); b.box(.03, .04, .08, s * 2.18, .7, -.1, s > 0 ? RED : GRN);
    const quad = (x, m, cap) => { b.box(.44, .07, .96, x, .4, -.28, 'd', { bevel: .015 }); b.box(.07, .5, .7, x, .18, -.28, 'd', { bevel: .015 }); for (const [dx, dy] of [[-.17, .27], [.17, .27], [-.17, .02], [.17, .02]]) { missile(b, x + dx, dy, -.9, 1.35, .078, m, [[.02, 2.2, .12], [.5, 2.0, .1]], cap); } };
    quad(s * 1.14, OD2, uk ? CAP : 'g');
    if (uk) quad(s * 1.78, OD2, CAP);
    else { lat(b, [[.001, -.75], [.14, -.75], [.26, -.5], [.26, .68], [.23, .74], [.001, .74]], s * 1.78, .2, -.24, OD2, { seg: 18, crease: .7 }); b.cyl(.225, .02, s * 1.78, .2, .505, GUNM, { rx: HP, seg: 16 }); for (let i = 0; i < 9; i++) { const a = i / 9 * TAU; b.cyl(.045, .03, s * 1.78 + Math.cos(a) * .165, .2 + Math.sin(a) * .165, .515, HOLE, { rx: HP, seg: 8 }); } for (let i = 0; i < 4; i++) { const a = i / 4 * TAU; b.cyl(.045, .03, s * 1.78 + Math.cos(a) * .07, .2 + Math.sin(a) * .07, .515, HOLE, { rx: HP, seg: 8 }); } }
    /* wingtip: countermeasure pod or twin air-to-air tubes */
    if (uk) { b.loft([[.3, .12, .6, .76], [.1, .22, .54, .8], [-.7, .22, .54, .8], [-1.0, .1, .62, .74]].map(q => fus(...q, 3, s * 2.2, 14)), 0, 0, 0, DK, { crease: .8 }); b.sph(.08, s * 2.2, .67, .3, SENS, { seg: 10 }); } else for (const dy of [.0, .2]) { b.cyl(.065, 1.3, s * 2.22, .6 + dy, -.3, DK, { rx: HP, seg: 10 }); b.sph(.06, s * 2.22, .6 + dy, .36, CAP, { seg: 8 }); }
    /* landing gear */
    bar(b, [s * .5, .3, 1.55], [s * .98, -.42, 1.0], .055, 'p', 8); bar(b, [s * .56, .6, 1.1], [s * .92, -.3, 1.08], .04, CHROME, 8); wheel(b, s * 1.06, -.44, .98, .25, .17);
    b.sph(.08, s * .5, .92, 2.05, 'd', { seg: 8 }); b.sph(.09, s * .3, 1.1, -3.0, 'd', { seg: 8 });
  });
  /* gearbox housing behind the canopy, team panel, tail boom band */
  const dg = spl([[.12, .5, .14, .3, 1.7, 3], [-.1, .7, .28, .3, 1.68, 3], [-1.0, .7, .26, .3, 1.66, 3], [-1.8, .44, .12, .3, 1.56, 3], [-2.3, .24, .02, .3, 1.4, 2.6]]); hull(b, dg, 'p'); skin(b, dg, -.62, -1.5, HP - .9, HP + .9, 't', { d: .012 }); skin(b, fr, -3.2, -3.9, -.6, PI + .6, 't', { d: .012 }); for (const z of [-2.6, -4.5]) seam(b, fr, z, 0, TAU - .01); for (let i = 0; i < 4; i++) b.box(.02, .16, .06, .36, 1.78, -.3 - i * .1, HOLE);
  /* swept fin, stabilator, tail wheel */
  cvm(b, [[.1, 1.0, -4.8], [.1, 1.0, -5.8], [.08, 1.6, -5.15], [.05, 2.6, -5.85], [.04, 2.62, -6.2], [.08, 1.5, -5.98]], 'p', { bv: .03 }); b.box(.13, .1, .7, 0, 2.62, -6.05, 'd', { bevel: .03 }); b.box(.13, .34, .5, 0, 2.3, -5.9, 't', { rx: .45, bevel: .02 }); foil(b, [{ x: -1.3, y: .92, z: -5.5, c: .52, t: .1 }, { x: 0, y: .92, z: -5.4, c: .7, t: .1 }, { x: 1.3, y: .92, z: -5.5, c: .52, t: .1 }], P2); bar(b, [0, .95, -5.3], [0, .42, -5.7], .045, 'p', 7); wheel(b, 0, .36, -5.74, .16, .11);
  b.box(.03, .2, .3, 0, 1.44, -3.0, 'd'); whip(b, 0, 1.28, -4.35, .7, -.5); b.box(.03, .16, .24, 0, .62, -3.2, 'd'); b.box(.04, .04, .08, 0, 2.7, -6.4, WHT);
  b.part('turret', [0, -.02, 1.6]); lat(b, [[.001, 0], [.2, 0], [.2, -.07], [.12, -.12], [.001, -.12]], 0, 0, 1.6, 'd', { axis: 'y', seg: 14 }); b.sym(s => b.box(.05, .34, .2, s * .14, -.22, 1.6, 'd', { bevel: .012 }));
  b.part('barrel', [0, -.32, 1.6], 'turret'); b.box(.2, .2, .66, 0, -.32, 1.55, GUNM, { bevel: .04 }); lat(b, [[.055, 0], [.055, .55], [.036, .58], [.036, 1.05], [.055, 1.08], [.055, 1.2], [.02, 1.2]], 0, -.32, 1.8, GUNM, { seg: 12 });
  if (uk) { b.part('body'); b.cyl(.06, .7, 0, 2.5, -.3, 'd', { seg: 10 }); lat(b, [[.001, 0], [.36, 0], [.56, .1], [.6, .22], [.54, .36], [.3, .46], [.001, .48]], 0, 2.64, -.3, A(0x6f7768, .1), { axis: 'y', seg: 26, crease: 1 }); lat(b, [[.595, .17], [.612, .19], [.612, .25], [.59, .27]], 0, 2.64, -.3, 't', { axis: 'y', seg: 26 }); }
  blades(b, 'rotor', 0, 2.12, -.3, 4.8, 4, .32, [[.6, 1, 0], [.9, 1, 0, .1], [.905, 1, 0, .1], [1, .55, -.55, .08]], { hub: .27, mast: .5, tip: uk ? 0xd0c89a : 0xd8a020, cap: 2 }); if (!uk) { lat(b, [[.001, .2], [.14, .2], [.14, .28], [.001, .32]], 0, 2.12, -.3, 't', { axis: 'y', seg: 14 }); }
  tailBlades(b, .24, 2.12, -5.86, .92, 4, .17, 1, { angs: [0, .96, PI, PI + .96] });
  b.meta.muzzle = [1.14, .24, .5]; b.meta.muzzle2 = [-1.14, .24, .5]; b.meta.muzzleB = [0, -.32, 3.0]; b.meta.mh = uk ? 3.3 : 2.8;
}

Object.assign(HELI, {
  ah64d2(b) { ah64(b); },
  ah64uk(b) { ah64(b, 1); },
  /* AW159 Wildcat: short square cabin, paddle-tipped rotor, sensor ball on the nose, Martlet racks on both flanks */
  wildcat2(b) {
    const MART = A(0x8d9378, .15), CAP = 0xc9c3a4;
    const fr = spl([[2.72, .1, .08, .08, .52, 2.2], [2.58, .56, .24, .22, .54, 2.4], [2.2, 1.06, .46, .42, .58, 2.8], [1.7, 1.38, .78, .56, .62, 3.4], [1.2, 1.5, .96, .6, .66, 4], [.6, 1.54, 1.0, .62, .68, 4.4], [-.9, 1.54, 1.0, .62, .68, 4.4], [-1.5, 1.4, .94, .5, .7, 3.6], [-2.1, .96, .72, .24, .8, 3], [-2.8, .56, .42, .2, 1.02, 3], [-4.4, .38, .26, .16, 1.12, 3.2], [-5.0, .3, .22, .14, 1.14, 3.2]]);
    hull(b, fr, 'p');
    /* windscreen in two panes, eyebrow windows, big door glass, cabin doors */
    skin(b, fr, 2.32, 1.36, .62, HP - .06, SENS, { d: .012 }); skin(b, fr, 2.32, 1.36, HP + .06, PI - .62, SENS, { d: .012 }); skin2(b, fr, 1.28, .92, .82, 1.3, SENS, { d: .012 });
    skin2(b, fr, 1.98, .98, .1, .56, SENS, { d: .012 }); skin2(b, fr, 2.4, 2.0, -.7, -.15, SENS, { d: .012 });
    skin2(b, fr, .74, -1.0, -.62, .62, P2, { d: .02 }); skin2(b, fr, .54, -.12, .06, .5, SENS, { d: .034 }); skin2(b, fr, -.3, -.84, .06, .5, SENS, { d: .034 }); for (const z of [.76, -1.02]) { seam(b, fr, z, -.66, .66); seam(b, fr, z, PI - .66, PI + .66); }
    b.sym(s => { b.box(.03, .04, 2.0, s * .79, 1.38, -.3, 'd'); b.box(.04, .03, .16, s * .8, .8, 1.06, 'm'); b.box(.04, .03, .16, s * .81, .8, .5, 'm'); });
    seam(b, fr, -2.4, 0, TAU - .01); skin(b, fr, -3.1, -3.75, -.5, PI + .5, 't', { d: .012 });
    /* engine deck: intakes either side of the gearbox, twin exhausts kicked out behind */
    const en = spl([[1.28, .5, .1, .2, 1.62, 3], [.95, 1.1, .34, .2, 1.66, 3], [.4, 1.3, .5, .2, 1.68, 3.4], [-.9, 1.3, .5, .2, 1.68, 3.4], [-1.6, 1.04, .34, .2, 1.62, 3], [-2.1, .5, .14, .2, 1.56, 2.6]]); hull(b, en, P2); skin(b, en, -.42, -1.45, HP - .8, HP + .8, 't', { d: .012 });
    b.sym(s => {
      lat(b, [[.17, 0], [.24, .02], [.26, .16], [.22, .3], [.17, .3]], s * .36, 1.94, .86, 'p', { seg: 16, crease: .7 }); b.cyl(.18, .02, s * .36, 1.94, 1.1, HOLE, { rx: HP, seg: 14 }); b.sph(.08, s * .36, 1.94, 1.08, 'd', { seg: 10 });
      cv(b, [[s * .5, 1.7, -1.2], [s * .5, 2.02, -1.2], [s * .84, 1.7, -1.3], [s * .84, 2.02, -1.3], [s * .78, 1.72, -2.05], [s * .78, 2.0, -2.05], [s * 1.12, 1.72, -1.9], [s * 1.12, 2.0, -1.9]], GUNM, { bv: .03 }); cv(b, [[s * .8, 1.75, -2.03], [s * .8, 1.97, -2.03], [s * 1.1, 1.75, -1.9], [s * 1.1, 1.97, -1.9], [s * .82, 1.75, -2.08], [s * .82, 1.97, -2.08], [s * 1.12, 1.75, -1.95], [s * 1.12, 1.97, -1.95]], HOLE, { bv: .004 });
      for (let i = 0; i < 4; i++) b.box(.02, .2, .06, s * .655, 1.84, .1 - i * .12, HOLE);
      /* weapon carrier: braced beam, two five-round Martlet launchers with pale caps */
      cv(b, [[s * .74, .5, .5], [s * .74, .72, .5], [s * .74, .5, -.5], [s * .74, .72, -.5], [s * 1.78, .66, .3], [s * 1.78, .78, .3], [s * 1.78, .66, -.36], [s * 1.78, .78, -.36]], 'p', { bv: .02 }); bar(b, [s * .72, .2, .2], [s * 1.2, .62, .1], .035, 'd'); bar(b, [s * .72, .2, -.3], [s * 1.2, .62, -.2], .035, 'd');
      for (const x of [1.16, 1.66]) {
        const X = s * x; b.box(.1, .14, .5, X, .62, 0, 'd'); lat(b, [[.21, -.8], [.225, -.76], [.225, -.6], [.2, -.58], [.2, .56], [.225, .58], [.225, .76], [.21, .8], [.001, .8]].concat([[.001, -.8]]).slice(0, 9), X, .36, .02, MART, { seg: 16, crease: .5 }); b.cyl(.2, .02, X, .36, -.79, HOLE, { rx: HP, seg: 14 });
        for (let i = 0; i < 5; i++) { const a = i / 5 * TAU + HP, q = .125; b.cyl(.06, .05, X + Math.cos(a) * q, .36 + Math.sin(a) * q, .82, 'k', { rx: HP, seg: 10 }); b.sph(.05, X + Math.cos(a) * q, .36 + Math.sin(a) * q, .84, CAP, { seg: 8 }); }
      }
      /* fixed gear on faired legs */
      cv(b, [[s * .6, .3, -.75], [s * .6, .5, -.75], [s * .6, .3, -1.2], [s * .6, .5, -1.2], [s * 1.12, .08, -.9], [s * 1.12, .2, -.9], [s * 1.12, .08, -1.1], [s * 1.12, .2, -1.1]], 'p', { bv: .02 }); b.cyl(.05, .4, s * 1.1, 0, -1.0, 's', { seg: 8 }); wheel(b, s * 1.24, -.22, -1.0, .24, .17); b.box(.03, .04, .08, s * .8, .3, 1.0, s > 0 ? RED : GRN);
      /* tailplane with upright end plates */
      foil(b, [{ x: 0, y: 1.06, z: -4.1, c: .66, t: .12 }, { x: s * 1.22, y: 1.06, z: -4.16, c: .56, t: .11 }], P2); fin(b, [{ y: .78, x: s * 1.24, z: -4.2, c: .56, t: .1 }, { y: 1.02, x: s * 1.24, z: -4.06, c: .74, t: .1 }, { y: 1.5, x: s * 1.24, z: -4.3, c: .44, t: .1 }], 'p');
    });
    b.cyl(.05, .34, 0, .02, 1.75, 's', { seg: 8 }); b.sym(s => wheel(b, s * .11, -.24, 1.75, .19, .1));
    /* raked fin with the tail rotor on its left */
    cvm(b, [[.09, 1.05, -4.55], [.09, 1.05, -5.35], [.05, 1.32, -4.5], [.07, 2.5, -5.5], [.03, 2.5, -5.15], [.06, 2.52, -5.82], [.05, 1.36, -5.4]], 'p', { bv: .02 }); b.box(.13, .3, .5, 0, 2.3, -5.52, 't', { rx: .3, bevel: .02 }); b.box(.05, .05, .08, 0, 2.6, -5.7, RED);
    /* nose sensor ball on its bracket, aerials, missile warners */
    cvm(b, [[.16, .74, 2.62], [.12, .98, 2.46], [.16, .74, 2.3], [.1, 1.0, 2.86], [.16, .72, 2.9]], 'd', { bv: .02 }); ball(b, .27, 0, .56, 2.98, A(0x767d80, .3), { ball: A(0x5d6468, .4) });
    b.box(.03, .2, .3, 0, 1.36, -2.8, 'd'); whip(b, 0, 1.42, -3.95, .7, -.4); b.box(.03, .16, .24, 0, .04, .1, 'd'); b.sym(s => { b.sph(.09, s * .66, 1.3, 1.62, 'd', { seg: 10 }); b.sph(.08, s * .44, 1.42, -2.1, 'd', { seg: 10 }); });
    blades(b, 'rotor', 0, 2.62, -.15, 4.75, 4, .3, [[.6, 1, 0], [.84, 1, 0, .1], [.875, 1.08, .16, .1], [.9, 1.55, .3, .09], [.965, 1.5, .1, .08], [.995, .95, -.3, .08]], { cap: 4, hub: .26, mast: .55, tip: 0xc8c39a });
    tailBlades(b, .22, 2.2, -5.42, .86, 4, .17);
    b.meta.muzzle = [1.4, .36, .9]; b.meta.muzzle2 = [-1.4, .36, .9]; b.meta.mh = 2.9;
  },
});

/* ---------------------------------------------------------------- drones */
Object.assign(DRONE, {
  /* MQ-9A Reaper: bulbous satcom nose, straight glider wing hung with missiles and bombs, upswept V tail over a belly fin */
  reaper2(b) {
    const W1 = A(0xaeb5ba, .25, .42), W2 = A(0x868f96, .25, .45), W3 = A(0x4c555b, .3, .5), OL = A(0x59614a, .1, .6), GB = A(0x8a8f86, .1, .5);
    const fr = spl([[2.95, .06, .03, .03, -.04, 2.1], [2.75, .4, .22, .18, 0, 2.2], [2.35, .64, .42, .32, 0, 2.2], [1.8, .72, .54, .36, 0, 2.3], [1.2, .68, .46, .36, 0, 2.4], [.5, .62, .33, .35, 0, 2.6], [-.6, .62, .31, .35, 0, 2.6], [-1.6, .58, .31, .32, 0, 2.4], [-2.35, .48, .27, .25, 0, 2.2], [-2.85, .32, .18, .16, 0, 2]]); hull(b, fr, W1);
    skin(b, fr, 2.7, 1.3, .5, PI - .5, W2, { d: .01 }); seam(b, fr, 1.0, 0, TAU - .01, W3); seam(b, fr, -1.0, 0, TAU - .01, W3); skin(b, fr, .1, -.55, -.35, PI + .35, 't', { d: .012 }); skin(b, fr, -2.0, -2.6, .2, PI - .2, W2, { d: .01 }); b.sph(.05, 0, .12, 2.84, SENS, { seg: 8 });
    /* engine scoop on the back, exhaust stubs, aerials */
    b.loft([[-1.0, .2, .22, .4], [-1.15, .3, .22, .48], [-2.0, .26, .2, .4], [-2.5, .1, .2, .28]].map(q => fus(...q, 3, 0, 16)), 0, 0, 0, W2, { crease: 1 }); b.box(.2, .13, .02, 0, .32, -.99, HOLE); b.sym(s => { b.cyl(.045, .24, s * .27, -.06, -2.3, GUNM, { rz: s * 1.1, rx: -.4, seg: 8 }); b.box(.02, .14, .18, s * .14, .56, 1.3, W3); }); b.box(.02, .16, .2, 0, .4, -.75, W3); b.box(.02, .14, .18, 0, -.42, .6, W3); b.cyl(.01, .36, 0, -.04, 3.1, 'm', { rx: HP, seg: 5 });
    ball(b, .24, 0, -.52, 1.95, W2, { ball: W3, tilt: .25 });
    const R0 = { x: 0, y: -.08, z: .56, c: 1.0, t: .13 }, W = s => ({ x: s * 4.4, y: .12, z: .3, c: .42, t: .11 });
    b.sym(s => {
      const T = W(s), K = mix(R0, T, .84), K0 = mix(R0, T, .08), K1 = mix(R0, T, .5); foil(b, [R0, K], W1, { r: [.06, .73] }); foil(b, [R0, K], W3, { r: [0, .055] }); foil(b, [R0, K0], W1, { r: [.73, 1] }); foil(b, [K0, mix(R0, T, .49)], W2, { r: [.74, 1] }); foil(b, [K1, K], W2, { r: [.74, 1] }); foil(b, [mix(R0, T, .842), T], 't'); for (const u of [.25, .5, .68]) rib(foil, b, R0, T, u, [.06, .73], W3);
      const VR = { x: s * .12, y: .16, z: -1.75, c: .86, t: .1 }, VT = { x: s * 1.5, y: 1.3, z: -2.35, c: .46, t: .1 }, VK = mix(VR, VT, .74); foil(b, [VR, VK], W1, { r: [0, .66] }); foil(b, [mix(VR, VT, .1), VK], W2, { r: [.67, 1] }); foil(b, [VK, VT], 't');
      /* Hellfire pairs outboard, guided bomb inboard */
      { const w = mix(R0, T, .27); pylon(b, w.x, w.y - .03, .1, .6, .16, W2, .04); lat(b, [[.001, -.75], [.06, -.72], [.115, -.5], [.12, .3], [.08, .52], [.055, .58], [.055, .7], [.001, .74]], w.x, w.y - .32, .06, OL, { seg: 14, crease: .9 }); for (const a of [PI / 4, -PI / 4]) b.box(.52, .02, .2, w.x, w.y - .32, -.58, OL, { rz: a }); }
      { const w = mix(R0, T, .48); pylon(b, w.x, w.y - .03, .06, .5, .12, W2, .04); b.box(.46, .05, .66, w.x, w.y - .17, .02, W3, { bevel: .012 }); for (const dx of [-.18, .18]) missile(b, w.x + dx, w.y - .29, -.52, 1.15, .07, OL, [[.02, 2.4, .12], [.5, 2.2, .1]], 'g'); }
    });
    fin(b, [{ y: -.98, x: 0, z: -2.3, c: .4, t: .1 }, { y: -.24, x: 0, z: -1.85, c: .8, t: .1 }], W2); prop(b, 0, 0, -2.98, .78, 3, .15, GUNM); lat(b, [[.17, .12], [.16, 0], [.1, -.2], [.001, -.3]], 0, 0, -2.96, W3, { seg: 14, crease: 1.2 });
    b.meta.muzzle = [2.1, -.3, .6]; b.meta.muzzle2 = [-2.1, -.3, .6]; b.meta.mh = 1.5;
  },
  /* Protector MQ-9B: longer wing with tall split winglets, belly radar drum, upright twin fins on a level tailplane, Brimstone racks */
  protector2(b) {
    const W1 = A(0x79848c, .25, .44), W2 = A(0x59646c, .25, .48), W3 = A(0x363d42, .3, .5), LT = A(0xb4bbbd, .2, .45), BR = A(0x3b423a, .1, .5);
    const fr = spl([[3.2, .06, .03, .03, .02, 2], [3.0, .34, .17, .15, .02, 2.1], [2.6, .56, .34, .28, .02, 2.2], [2.1, .64, .44, .34, .02, 2.4], [1.5, .64, .42, .36, .02, 2.6], [.6, .62, .34, .36, .02, 2.8], [-.8, .62, .33, .36, .02, 2.8], [-1.8, .56, .32, .32, .02, 2.5], [-2.6, .44, .26, .24, .02, 2.2], [-3.1, .3, .17, .15, .02, 2]]); hull(b, fr.filter(q => q[0] >= 2.59), LT); hull(b, fr.filter(q => q[0] <= 2.61), W1);
    skin(b, fr, 2.45, 1.6, .7, PI - .7, LT, { d: .012 }); seam(b, fr, 1.2, 0, TAU - .01, W3); seam(b, fr, -1.2, 0, TAU - .01, W3); skin(b, fr, -.5, -1.1, -.3, PI + .3, 't', { d: .012 }); skin(b, fr, 1.0, .75, .4, PI - .4, W2, { d: .01 });
    b.loft([[-1.3, .2, .24, .42], [-1.45, .3, .24, .5], [-2.2, .26, .22, .42], [-2.7, .1, .22, .3]].map(q => fus(...q, 3, 0, 16)), 0, 0, 0, W2, { crease: 1 }); b.box(.2, .13, .02, 0, .34, -1.29, HOLE); b.cyl(.01, .4, 0, .02, 3.36, 'm', { rx: HP, seg: 5 }); for (const z of [1.35, -.1]) b.box(.02, .18, .22, 0, .46, z, W3);
    ball(b, .22, 0, -.46, 2.3, W2, { ball: W3, tilt: .2 });
    /* belly radar */
    lat(b, [[.001, -.3], [.3, -.3], [.4, -.22], [.42, 0], [.36, .08], [.001, .08]], 0, -.4, .45, LT, { axis: 'y', seg: 24, crease: .8 }); lat(b, [[.418, -.1], [.428, -.09], [.428, -.03], [.418, -.02]], 0, -.4, .45, W3, { axis: 'y', seg: 24 });
    const R0 = { x: 0, y: .16, z: .72, c: .98, t: .13 }, T0 = s => ({ x: s * 5.3, y: .36, z: .4, c: .42, t: .11 });
    b.sym(s => {
      const T = T0(s), K = mix(R0, T, .87), K0 = mix(R0, T, .07), K1 = mix(R0, T, .5); foil(b, [R0, K], W1, { r: [.06, .73] }); foil(b, [R0, K], LT, { r: [0, .055] }); foil(b, [R0, K0], W1, { r: [.73, 1] }); foil(b, [K0, mix(R0, T, .49)], W2, { r: [.74, 1] }); foil(b, [K1, K], W2, { r: [.74, 1] }); foil(b, [mix(R0, T, .872), T], 't'); for (const u of [.3, .58]) rib(foil, b, R0, T, u, [.06, .73], W3); disc(b, R0, T, .66, .4, [[.2, A(0x24406e, .1)], [.085, A(0xb03a34, .1)]]);
      fin(b, [{ y: .34, x: T.x, z: .4, c: .42, t: .1 }, { y: .62, x: s * 5.42, z: .24, c: .34, t: .1 }, { y: 1.12, x: s * 5.62, z: -.04, c: .18, t: .1 }], 't'); fin(b, [{ y: .02, x: s * 5.44, z: .06, c: .16, t: .1 }, { y: .36, x: T.x, z: .32, c: .34, t: .1 }], W3);
      /* H tail */
      const SR = { x: 0, y: .16, z: -2.1, c: .74, t: .1 }, ST = { x: s * 1.5, y: .3, z: -2.25, c: .54, t: .1 }; foil(b, [SR, ST], W1, { r: [0, .66] }); foil(b, [mix(SR, ST, .16), ST], W2, { r: [.67, 1] });
      const FM = { y: .3, x: s * 1.52, z: -2.12, c: .78, t: .1 }, FT = { y: 1.24, x: s * 1.66, z: -2.6, c: .42, t: .1 }; fin(b, [{ y: -.16, x: s * 1.46, z: -2.4, c: .44, t: .1 }, FM, mix(FM, FT, .55)], W1, { r: [0, .68] }); fin(b, [FM, mix(FM, FT, .55)], W2, { r: [.69, 1] }); fin(b, [mix(FM, FT, .55), FT], 't');
      for (const u of [.24, .43]) { const w = mix(R0, T, u); pylon(b, w.x, w.y - .04, .2, .6, .15, W2, .04); b.box(.36, .06, .8, w.x, w.y - .22, .16, W3, { bevel: .012 }); for (const [dx, dy] of [[-.17, -.33], [.17, -.33], [0, -.45]]) missile(b, w.x + dx, w.y + dy, -.45, 1.25, .062, BR, [[.02, 2.6, .12], [.6, 2.2, .1]], LT); }
    });
    prop(b, 0, .02, -3.24, .76, 3, .15, GUNM); lat(b, [[.16, .12], [.15, 0], [.1, -.18], [.001, -.28]], 0, .02, -3.22, LT, { seg: 14, crease: 1.2 });
    b.meta.muzzle = [2.3, -.2, .7]; b.meta.muzzle2 = [-2.3, -.2, .7]; b.meta.mh = 1.5;
  },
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
  /* Altius: slim round tube under one long glider wing, big sensor ball, drooped V tail */
  altius2(b) {
    const A1 = A(0xb8beba, .15), A2 = A(0x8f979a, .2), A3 = A(0x4a5054, .3), CF = A(0x202225, .35, .4);
    lat(b, [[.001, 1.95], [.09, 1.92], [.17, 1.8], [.21, 1.6], [.215, 1.4], [.215, -1.3], [.19, -1.55], [.13, -1.72], [.08, -1.75]], 0, 0, 0, A1, { seg: 24, crease: .8 });
    lat(b, [[.001, 1.955], [.092, 1.925], [.174, 1.803], [.214, 1.603], [.219, 1.4], [.215, 1.38]], 0, 0, 0, A3, { seg: 24, crease: .8 });
    for (const [z, w, c, k = .006] of [[1.0, .02, INK], [.5, .02, INK], [-.44, .34, 't', .01], [-1.02, .02, INK], [-1.26, .14, CF, .008]]) lat(b, [[.21, z], [.215 + k, z], [.215 + k, z - w], [.21, z - w]], 0, 0, 0, c, { seg: 24, crease: .5 });
    /* sensor ball, satcom blister, aerials */
    ball(b, .15, 0, -.31, 1.2, A2, { ball: CF, tilt: .3 }); b.loft([[.98, .04, .16, .2], [.8, .22, .14, .3], [.42, .22, .14, .3], [.22, .06, .16, .22]].map(q => fus(...q, 2.6, 0, 14)), 0, 0, 0, A2, { crease: 1 }); b.box(.018, .16, .16, 0, .28, -.86, A3); b.box(.018, .12, .14, 0, -.26, -.2, A3); b.cyl(.007, .26, 0, 0, 2.06, 'm', { rx: HP, seg: 5 });
    /* wing on a pivot saddle */
    cvm(b, [[.13, .16, .42], [.13, .16, -.32], [.09, .33, .32], [.09, .33, -.24]], A2, { bv: .02 }); b.cyl(.08, .05, 0, .39, .06, CF, { seg: 14 });
    const W = x => ({ x, y: .33 + Math.abs(x) * .035, z: .3 - Math.abs(x) * .03, c: .46 - Math.abs(x) * .075, t: .13 });
    foil(b, [-2.9, 0, 2.9].map(W), A1, { r: [0, .72] });
    b.sym(s => {
      foil(b, [W(0), W(s * .5)], A1, { r: [.72, 1] }); foil(b, [W(s * .52), W(s * 1.7)], A2, { r: [.735, 1] }); foil(b, [W(s * 1.74), W(s * 2.6)], A3, { r: [.735, 1] }); foil(b, [W(s * 2.62), W(s * 2.9)], A1, { r: [.72, 1] });
      foil(b, [2.42, 2.9].map(x => ({ ...W(s * x), t: .17 })), 't'); fin(b, [{ y: .42, x: s * 2.91, z: .22, c: .26, t: .1 }, { y: .74, x: s * 2.98, z: .08, c: .13, t: .1 }], 't'); rib(foil, b, W(0), W(s * 2.9), .3, [.02, .72]);
      const VR = { x: s * .1, y: .06, z: -1.02, c: .5, t: .1 }, VT = { x: s * 1.0, y: .78, z: -1.24, c: .28, t: .1 }; foil(b, [VR, VT], A1, { r: [0, .62] }); foil(b, [mix(VR, VT, .1), VT], A3, { r: [.63, 1] }); foil(b, [mix(VR, VT, .8), VT].map(q => ({ ...q, t: .13 })), 't');
    });
    fin(b, [{ y: -.56, x: 0, z: -1.3, c: .22, t: .1 }, { y: -.1, x: 0, z: -1.08, c: .46, t: .1 }], A2);
    prop(b, 0, 0, -1.84, .5, 3, .11, CF); lat(b, [[.1, .1], [.1, -.02], [.06, -.12], [.001, -.17]], 0, 0, -1.84, A3, { seg: 14, crease: 1 });
    b.meta.muzzle = [0, -.12, 1.3]; b.meta.mh = .8;
  },
});
