import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { antenna, CRATE, CANVAS, RUB } from './common.js';

/* ---------------- shared aircraft parts ---------------- */
const TAU = PI * 2, glow = c => [c, 0, 0, 0, 1.6, .3], BLD = [0x232527, 0, 0, .7, 0, .5], OD = 0x3d4236, RED = [0xff2a18, 0, 0, 0, .8, .4], GRN = [0x20e050, 0, 0, 0, .8, .4];
/* airfoil outline [chordwise, thickness]: le = leading edge, c = chord running toward d, t = thickness ratio, o = thickness-axis offset, tw = twist */
const naca = (le, c, t = .09, o = 0, d = -1, tw = 0, r0 = 0, r1 = 1, m = 7) => {
  const up = [], dn = [], cs = Math.cos(tw), sn = Math.sin(tw);
  for (let i = 0; i <= m; i++) { const xc = r0 + (r1 - r0) * (1 - Math.cos(PI * i / m)) / 2, yt = 5 * t * (.2969 * Math.sqrt(xc) - .126 * xc - .3516 * xc * xc + .2843 * xc ** 3 - .1015 * xc ** 4) * c; up.push([d * xc * c, yt]); if (i ? i < m || r1 < 1 : r0 > 0) dn.push([d * xc * c, -yt]); }
  return up.concat(dn.reverse()).map(q => [le + q[0] * cs - q[1] * sn, o + q[0] * sn + q[1] * cs]);
};
/* wing through sections { x, y, z, c, t } along X; fin through sections { y, x, z, c, t } along Y; o.r = [from, to] keeps only that part of the chord */
const foil = (b, secs, col, o = {}) => b.loft(secs.map(w => ({ at: w.x, pts: naca(w.z, w.c, w.t, w.y, -1, 0, ...(o.r || [])) })), 0, 0, 0, col, { axis: 'x', crease: 1.1, ...o });
const fin = (b, secs, col, o = {}) => b.loft(secs.map(w => ({ at: w.y, pts: naca(w.z, w.c, w.t, w.x, -1, 0, ...(o.r || [])).map(q => [q[1], q[0]]) })), 0, 0, 0, col, { axis: 'y', crease: 1.1, ...o });
const mix = (a, c, t) => { const q = {}; for (const k in a) q[k] = a[k] + (c[k] - a[k]) * t; return q; };
/* painted panel on a wing or fin: the span a..c of root→tip and chord range r, raised a hair above the skin */
const patch = (f, b, R, T, a, c, r, col) => f(b, [a, c].map(u => { const q = mix(R, T, u); q.t += .006; return q; }), col, { r });
/* chined section: upper and lower superellipse arcs of different depth meeting in a hard edge at the sides */
const lens = (w, hu, hl, cy = 0, eu = 2, el = eu, cx = 0, n = 20) => { const out = []; for (let i = 0; i < n; i++) { const a = TAU * i / n, c = Math.cos(a), s = Math.sin(a), e = s >= 0 ? eu : el; out.push([cx + Math.sign(c) * Math.abs(c) ** (2 / e) * w / 2, cy + (s >= 0 ? hu : hl) * Math.sign(s) * Math.abs(s) ** (2 / e)]); } return out; };
/* densify loft rows [z, ...params]: monotone cubic through every column, k steps per span */
const spl = (rows, k = 3) => {
  const n = rows.length, d = [], t = [], out = [];
  for (let i = 0; i < n - 1; i++) d.push(rows[i].map((v, c) => (rows[i + 1][c] - v) / (rows[i + 1][0] - rows[i][0])));
  for (let i = 0; i < n; i++) t.push(rows[i].map((v, c) => !i ? d[0][c] : i === n - 1 ? d[n - 2][c] : d[i - 1][c] * d[i][c] <= 0 ? 0 : 2 * d[i - 1][c] * d[i][c] / (d[i - 1][c] + d[i][c])));
  for (let i = 0; i < n - 1; i++) { const h = rows[i + 1][0] - rows[i][0]; for (let j = 0; j < k; j++) { const u = j / k, u2 = u * u, u3 = u2 * u; out.push(rows[i].map((v, c) => c ? (2 * u3 - 3 * u2 + 1) * v + (u3 - 2 * u2 + u) * h * t[i][c] + (3 * u2 - 2 * u3) * rows[i + 1][c] + (u3 - u2) * h * t[i + 1][c] : v + h * u)); } }
  out.push(rows[n - 1]); return out;
};
/* box rounded about one axis only (default Z): a fraction of the triangles of rbox */
const slab = (b, w, h, d, x, y, z, col, o = {}) => { const ax = o.axis || 'z', [u, v, l] = ax === 'z' ? [w, h, d] : ax === 'y' ? [w, d, h] : [d, h, w], pts = S.rr(u, v, o.r ?? Math.min(u, v) * .25, 0, 0, 2); return b.loft([{ at: -l / 2, pts }, { at: l / 2, pts }], x, y, z, col, { crease: .8, ...o }); };
/* fuselage station: superellipse w wide between yb and yt */
const fus = (z, w, yb, yt, e = 2.4, cx = 0, n = 18) => ({ at: z, pts: S.sup(w, yt - yb, e, (yt + yb) / 2, cx, n) });
/* fuselage row [z, w, yb, yt, e] at any z, from rows listed nose to tail */
const rowAt = (rows, z) => { let i = 0; while (i < rows.length - 2 && rows[i + 1][0] > z) i++; const a = rows[i], c = rows[i + 1], t = Math.min(1, Math.max(0, (z - a[0]) / (c[0] - a[0]))); return a.map((v, k) => v + (c[k] - v) * t); };
/* panel lying on a fuselage lofted from such rows: the skin from z0 back to z1 between section angles a0..a1 (0 = +X side, HP = top), raised by o.d */
const skin = (b, rows, z0, z1, a0, a1, col, o = {}) => {
  const d = o.d ?? .012, m = o.m || Math.max(2, Math.ceil(Math.abs(a1 - a0) / .16)), zs = [z0, ...rows.map(q => q[0]).filter(z => z < z0 - .01 && z > z1 + .01), z1];
  return b.loft(zs.map(z => { const [, w, yb, yt, e = 2.4] = rowAt(rows, z), pts = []; for (let i = 0; i <= m; i++) { const a = a0 + (a1 - a0) * i / m, c = Math.cos(a), sn = Math.sin(a); pts.push([Math.sign(c) * Math.abs(c) ** (2 / e) * (w / 2 + d), (yt + yb) / 2 + Math.sign(sn) * Math.abs(sn) ** (2 / e) * ((yt - yb) / 2 + d)]); } return { at: z, pts }; }), 0, 0, 0, col, { crease: 1.1, ...o });
};
/* the same panel on both sides */
const skin2 = (b, rows, z0, z1, a0, a1, col, o) => { skin(b, rows, z0, z1, a0, a1, col, o); skin(b, rows, z0, z1, PI - a1, PI - a0, col, o); };
const tyre = (b, x, y, z, r, w) => {
  b.lathe([[r * .46, -w / 2], [r * .86, -w / 2], [r, -w * .24], [r, w * .24], [r * .86, w / 2], [r * .46, w / 2]], x, y, z, RUB, { axis: 'x', seg: 14, crease: .9 });
  b.lathe([[.001, -w * .56], [r * .3, -w * .56], [r * .5, -w * .36], [r * .5, w * .36], [r * .3, w * .56], [.001, w * .56]], x, y, z, 'd', { axis: 'x', seg: 10, metal: .5, rough: .5 });
};
/* guided missile pointing +Z from its tail at z: body, seeker dome, cruciform fins at the given stations [t, span, chord] */
const missile = (b, x, y, z, L, r, col, fins = [[.04, 2.6, .16]], nose = 'g') => {
  b.lathe([[.001, 0], [r * .8, 0], [r, L * .03], [r, L * .86], [r * .82, L * .93]], x, y, z, col, { seg: 8, crease: .9 });
  b.lathe([[r * .82, L * .93], [r * .6, L * .975], [.001, L]], x, y, z, nose, { seg: 8, crease: 1.2 });
  for (const [t, sp, ch] of fins) for (const a of [PI / 4, -PI / 4]) b.box(r * 2 * sp, r * .14, L * ch, x, y, z + L * (t + ch / 2), col, { rz: a });
};
/* unguided rocket pod pointing +Z, centred at z */
const rocketPod = (b, x, y, z, r, L, col = 'd') => {
  b.lathe([[.001, -L * .5], [r * .5, -L * .5], [r, -L * .3], [r, L * .44], [r * .92, L * .5], [.001, L * .5]], x, y, z, col, { seg: 12, crease: .8 });
  b.cyl(r * .86, .012, x, y, z + L * .5, 'm', { rx: HP, seg: 12 });
  for (let i = 0; i < 7; i++) { const a = i * TAU / 6, q = i < 6 ? r * .56 : 0; b.cyl(r * .2, .02, x + Math.cos(a) * q, y + Math.sin(a) * q, z + L * .5 + .004, 'k', { rx: HP, seg: 6 }); }
};

/* ---------------- helicopters ---------------- */
/* main rotor: mast and hub, then n tapered blades with cuffs, swept tips and a little droop; o.dir = -1 for a rotor that turns the other way */
function rotor(b, name, x, y, z, R, n, parent = null, o = {}) {
  const c = o.c ?? R * .056, d = o.dir ?? 1, dr = o.droop ?? .03, hr = o.hub ?? .17;
  b.part(name, [x, y, z], parent);
  b.lathe([[.08, -(o.mast ?? .42)], [.08, -.1], [hr * .8, -.07], [hr, -.02], [hr, .07], [hr * .6, .11], [hr * .4, .17], [.001, .18]], x, y, z, 'd', { axis: 'y', seg: 12, metal: .6, rough: .5 });
  b.lathe([[.05, -.3], [.2, -.27], [.2, -.24], [.05, -.21]], x, y, z, 'm', { axis: 'y', seg: 10 });
  for (let i = 0; i < n; i++) {
    const a = (o.a0 ?? 0) + i * TAU / n, st = [[.03, .4, .42, 0], [.1, .4, .42, 0], [.125, 1, .15, 0], [.5, 1, .12, 0], [.94, 1, .11, 0], [1, .55, .1, .7]].map(([r, k, t, sw]) => ({ at: r * R, pts: naca(d * (sw - .3 * k) * c, k * c, t, .05 - dr * R * r * r, d) }));
    b.loft(st, x, y, z, BLD, { axis: 'x', ry: a, crease: 1.1 });
    b.box(R * .07, .09, c * .62, x + Math.cos(a) * R * .075, y + .05, z - Math.sin(a) * R * .075, 'm', { ry: a }); b.tube([[x + Math.cos(a + .5) * hr * 1.1, y - .2, z - Math.sin(a + .5) * hr * 1.1], [x + Math.cos(a + .25) * R * .07, y + .02, z - Math.sin(a + .25) * R * .07]], .014, 's', { seg: 4, n: 1 });
  }
}
/* tail rotor spinning about X: blades at the given angles */
function tailRotor(b, x, y, z, R, angs, c = R * .16, s = 1) {
  b.part('tailrotor', [x, y, z]);
  b.lathe([[.001, -.14], [.05, -.14], [.05, -.02], [.09, 0], [.09, .08], [.04, .12], [.001, .12]], x, y, z, 'm', { axis: 'x', seg: 8 });
  for (const a of angs) b.loft([[.06, .5, .4], [.2, 1, .14], [.95, 1, .11], [1, .7, .1]].map(([r, k, t]) => ({ at: r * R, pts: naca(k * c * .35, k * c, t, s * .05).map(q => [q[1], q[0]]) })), x, y, z, BLD, { axis: 'y', rx: a, crease: 1.1 });
}
/* pusher / tractor propeller spinning about Z */
function prop(b, x, y, z, R, n, c, col = BLD, name = 'prop') {
  b.part(name, [x, y, z]);
  for (let i = 0; i < n; i++) b.loft([[.08, .5, .3, .9], [.3, 1, .14, .7], [.7, .9, .11, .42], [1, .45, .1, .3]].map(([r, k, t, tw]) => ({ at: r * R, pts: naca(k * c * .4, k * c, t, 0, -1, tw) })), x, y, z, col, { axis: 'y', rz: i * TAU / n, crease: 1.1 });
}
export const HELI = {
  apache(b) {
    /* fuselage tub and tail boom, flat-paned stepped canopy with frames */
    b.loft(spl([[2.96, .26, .3, .6, 3], [2.7, .62, .16, .8, 3.4], [2.3, .86, .04, .9, 3.8], [1.7, .96, 0, 1.0, 4], [1.0, 1.0, -.02, 1.12, 4], [.35, 1.02, -.02, 1.3, 4], [0, 1.04, 0, 1.56, 3.6], [-1.0, 1.0, .02, 1.56, 3.4], [-1.7, .8, .15, 1.5, 3], [-2.3, .56, .42, 1.36, 2.6], [-3.6, .42, .66, 1.26, 2.4], [-5.0, .3, .86, 1.2, 2.4], [-5.6, .18, .92, 1.16, 2.4]], 2).map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 });
    const cs = [[2.44, .72, .84, .36, .88], [1.86, .9, .96, .48, 1.34], [1.22, .94, 1.06, .5, 1.42], [.8, .96, 1.12, .54, 1.6], [.04, .98, 1.3, .56, 1.62]];
    b.loft(cs.map(([z, ws, ys, wt, yt]) => ({ at: z, pts: S.mirror([[ws / 2 - .03, ys - .14], [ws / 2, ys], [wt / 2, yt]]) })), 0, 0, 0, 'g', { crease: .3 });
    b.sym(s => { b.tube(cs.map(([z, ws, ys, wt, yt]) => [s * wt / 2, yt, z]), .026, 'p', { seg: 4, tension: .05 }); b.tube(cs.map(([z, ws, ys]) => [s * ws / 2, ys, z]), .026, 'p', { seg: 4, tension: .05 }); });
    for (const [z, ws, ys, wt, yt] of cs.slice(1)) b.tube([[-ws / 2, ys, z], [-wt / 2, yt, z], [wt / 2, yt, z], [ws / 2, ys, z]], .026, 'p', { seg: 4, tension: .02 });
    b.tube([[0, .88, 2.44], [0, 1.34, 1.86], [0, 1.42, 1.22], [0, 1.6, .8], [0, 1.62, .04]], .02, 'p', { seg: 4, tension: .05 }); b.ext([[1.7, 1.33], [1.45, 1.38], [1.5, 1.56]], .02, 0, 0, 0, 'd', { bevel: 0 });
    /* nose sensors: TADS drum and PNVS turret */
    b.lathe([[.001, -.27], [.17, -.27], [.21, -.2], [.21, .2], [.17, .27], [.001, .27]], 0, .36, 2.96, 'p', { axis: 'x', seg: 14, crease: .8 }); b.sym(s => { slab(b, .15, .17, .04, s * .1, .36, 3.16, 'g', { r: .03 }); slab(b, .08, .46, .3, s * .3, .56, 2.84, 'p', { r: .03 }); });
    b.lathe([[.001, 0], [.1, 0], [.11, .04], [.11, .15], [.07, .19], [.001, .19]], 0, .64, 2.84, 'p', { axis: 'y', seg: 10 }); slab(b, .13, .1, .05, 0, .76, 2.94, 'g', { r: .03 });
    b.sym(s => {
      /* cheek avionics bays, engine nacelles with intakes and outward-kicked suppressor exhausts */
      b.loft(spl([[2.4, .16, .26, .5, .5], [2.1, .36, .16, .62, .6], [.2, .4, .12, .64, .62], [-.9, .4, .14, .62, .62], [-1.35, .2, .24, .56, .54]], 2).map(([z, w, yb, yt, cx]) => ({ at: z, pts: S.rr(w, yt - yb, .07, (yt + yb) / 2, s * cx) })), 0, 0, 0, 'p', { crease: .9 });
      b.loft(spl([[.44, .26, .3], [.34, .42, .46], [0, .52, .56], [-1.0, .54, .58], [-1.5, .5, .52], [-1.72, .36, .4]], 2).map(([z, w, h]) => fus(z, w, 1.2 - h / 2, 1.2 + h / 2, 3, s * .8, 14)), 0, 0, 0, 'p', { crease: 1.1 });
      b.cyl(.12, .02, s * .8, 1.2, .445, 'k', { rx: HP, seg: 10 }); b.sph(.07, s * .8, 1.2, .44, 'd', { seg: 8, sz: 1.4 }); for (let i = 0; i < 3; i++) b.box(.012, .2, .035, s * 1.068, 1.2, -.5 - i * .09, 'k');
      slab(b, .4, .42, .56, s * 1.0, 1.22, -1.5, 'd', { r: .09, ry: s * .5 }); for (let i = -1; i < 2; i++) b.box(.07, .3, .03, s * (.87 + i * .1), 1.22, -1.75 - i * .055, 'k', { ry: s * .5 });
      /* stub wing, Hellfire rack inboard, rocket pod outboard */
      foil(b, [{ x: s * .46, y: .68, z: .12, c: 1.0, t: .12 }, { x: s * 2.0, y: .66, z: -.02, c: .72, t: .11 }], 'p'); slab(b, .06, .16, .7, s * 2.02, .66, -.36, 'p', { r: .025 }); b.box(.03, .03, .06, s * 2.05, .66, -.04, s > 0 ? RED : GRN);
      for (const px of [1.08, 1.68]) b.ext([[.1, 0], [-.55, 0], [-.45, -.2], [.0, -.2]], .07, s * px, .64, -.05, 'p', { bevel: .015 });
      b.box(.34, .05, .7, s * 1.08, .42, -.25, 'd'); b.box(.06, .3, .5, s * 1.08, .3, -.25, 'd');
      for (const [dx, dy] of [[-.13, .33], [.13, .33], [-.13, .14], [.13, .14]]) missile(b, s * 1.08 + dx, dy, -.7, 1.0, .055, OD, [[.02, 2.4, .12], [.5, 2.2, .1]]);
      rocketPod(b, s * 1.68, .26, -.2, .19, 1.1, OD);
      /* main gear: trailing arm, shock strut, wheel */
      b.tube([[s * .46, .3, 1.5], [s * .78, -.1, 1.2], [s * .92, -.42, .95]], .05, 'p', { seg: 6 }); b.tube([[s * .5, .62, 1.05], [s * .84, -.2, 1.06]], .035, 's', { seg: 5, n: 1 }); tyre(b, s * 1.0, -.44, .95, .23, .15);
    });
    /* doghouse, mast fairing, mast-mounted radar */
    b.loft(spl([[.3, .5, 1.5, 1.62, 3], [0, .62, 1.5, 1.76, 3], [-.9, .6, 1.5, 1.72, 3], [-1.9, .3, 1.4, 1.5, 3]], 2).map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 }); slab(b, .36, .03, .6, 0, 1.732, -.52, 't', { r: .01, rx: -.045 });
    b.cyl(.05, .5, 0, 2.28, -.3, 'd', { seg: 8 }); b.lathe([[.001, 0], [.3, 0], [.42, .08], [.44, .16], [.4, .25], [.2, .32], [.001, .33]], 0, 2.4, -.3, 'p', { axis: 'y', seg: 18, crease: 1 });
    /* swept fin, stabilator, tailwheel */
    fin(b, [{ y: 1.0, x: 0, z: -4.85, c: 1.0, t: .1 }, { y: 2.42, x: 0, z: -5.6, c: .6, t: .1 }], 'p'); slab(b, .09, .08, .64, 0, 2.44, -5.9, 'p', { r: .035 });
    foil(b, [{ x: -1.05, y: .98, z: -5.4, c: .46, t: .1 }, { x: 0, y: .98, z: -5.3, c: .6, t: .1 }, { x: 1.05, y: .98, z: -5.4, c: .46, t: .1 }], 'p'); b.sym(s => b.box(.2, .012, .44, s * .93, 1.0, -5.63, 't'));
    b.tube([[0, .95, -5.3], [0, .6, -5.5], [0, .42, -5.62]], .04, 'p', { seg: 5 }); tyre(b, 0, .36, -5.64, .14, .1);
    b.box(.03, .2, .3, 0, 1.36, -3.0, 'd'); b.box(.03, .16, .22, 0, .62, -3.2, 'd'); antenna(b, 0, 1.3, -4.2, .5); b.box(.03, .03, .06, 0, 2.5, -6.2, [0xfff2c0, 0, 0, 0, 1, .3]);
    /* chin 30 mm chain gun */
    b.part('turret', [0, -.02, 1.55]); b.lathe([[.001, 0], [.17, 0], [.17, -.06], [.1, -.1], [.001, -.1]], 0, -.02, 1.55, 'd', { axis: 'y', seg: 10 }); b.sym(s => b.box(.04, .3, .16, s * .12, -.22, 1.55, 'd'));
    b.part('barrel', [0, -.3, 1.55], 'turret'); slab(b, .17, .17, .56, 0, -.3, 1.5, 'm', { r: .04 }); b.lathe([[.045, 0], [.045, .5], [.032, .52], [.032, .92], [.045, .94], [.045, 1.04], [.02, 1.04]], 0, -.3, 1.7, 'm', { seg: 8 });
    rotor(b, 'rotor', 0, 1.98, -.3, 4.7, 4); tailRotor(b, .2, 2.02, -5.68, .8, [0, .96, PI, PI + .96]);
    b.meta.muzzle = [1.08, .24, .4]; b.meta.muzzle2 = [-1.08, .24, .4]; b.meta.muzzleB = [0, -.3, 2.75]; b.meta.mh = 2.7;
  },
  hind(b) {
    /* fuselage: narrow tandem nose, wide cabin, slender boom; engine cowling on top */
    b.loft(spl([[3.36, .16, .38, .58, 2.2], [3.1, .6, .2, .86, 2.4], [2.6, .9, .1, .98, 2.6], [1.9, 1.05, .02, 1.22, 2.8], [1.2, 1.25, 0, 1.62, 3], [.7, 1.4, 0, 1.92, 3], [-.6, 1.45, 0, 2.0, 3], [-1.8, 1.35, .05, 1.96, 3], [-2.4, 1.0, .3, 1.88, 2.6], [-3.0, .62, .76, 1.74, 2.2], [-4.5, .42, 1.05, 1.6, 2], [-6.0, .3, 1.25, 1.55, 2], [-6.5, .18, 1.32, 1.5, 2]], 2).map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 });
    b.loft(spl([[1.05, .7, 1.5, 1.98, 3], [.7, 1.2, 1.6, 2.25, 3], [-.4, 1.26, 1.7, 2.32, 3], [-1.4, 1.1, 1.7, 2.26, 3], [-2.3, .7, 1.6, 2.02, 2.6], [-2.95, .3, 1.55, 1.76, 2.4]], 2).map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 });
    /* double-bubble canopies with frames */
    for (const [y, z, rx, ry, rz] of [[.94, 2.5, .42, .44, .64], [1.48, 1.42, .47, .47, .68]]) {
      b.sph(rx, 0, y, z, 'g', { sy: ry / rx, sz: rz / rx, seg: 14 });
      const arc = (f, a0 = .12, a1 = PI - .12) => { const q = []; for (let i = 0; i <= 6; i++) q.push(f(a0 + (a1 - a0) * i / 6)); return q; };
      b.tube(arc(a => [0, y + Math.sin(a) * ry * 1.02, z + Math.cos(a) * rz * 1.02], .2, PI - .5), .024, 'p', { seg: 4 });
      for (const dz of [-.36, .22]) { const k = Math.sqrt(1 - dz * dz); b.tube(arc(a => [Math.cos(a) * rx * k * 1.02, y + Math.sin(a) * ry * k * 1.02, z + dz * rz]), .024, 'p', { seg: 4 }); }
    }
    slab(b, .5, .3, .04, 0, 1.0, 3.02, 'g', { r: .04, rx: -.75 }); slab(b, .56, .32, .04, 0, 1.56, 2.0, 'g', { r: .04, rx: -.8 });
    b.sym(s => {
      /* intakes with dust-filter domes, side exhausts, cabin windows and door seams */
      b.lathe([[.2, 0], [.27, .02], [.29, .22], [.25, .42], [.2, .42]], s * .34, 1.94, .72, 'p', { seg: 14, crease: .9 }); b.cyl(.2, .02, s * .34, 1.94, 1.06, 'k', { rx: HP, seg: 12 });
      b.lathe([[.19, .3], [.2, .4], [.17, .52], [.09, .62], [.001, .65]], s * .34, 1.94, .72, 'd', { seg: 12, crease: 1.2, metal: .5, rough: .5 });
      b.lathe([[.17, 0], [.18, .16], [.15, .2], [.13, .2]], s * .6, 2.04, -.15, 'm', { axis: 'x', seg: 10 }); b.lathe([[.17, 0], [.18, -.16], [.15, -.2], [.13, -.2]], s * .6, 2.04, -.15, 'm', { axis: 'x', seg: 10 }); b.cyl(.13, .02, s * .8, 2.04, -.15, 'k', { rz: HP, seg: 10 });
      for (let i = 0; i < 3; i++) slab(b, .04, .26, .3, s * .716, 1.3, .52 - i * .46, 'g', { r: .06, axis: 'x' });
      b.box(.012, 1.1, .02, s * .728, 1.0, .76, 'k'); b.box(.012, 1.1, .02, s * .728, 1.0, -.18, 'k'); b.box(.012, .02, .94, s * .728, 1.55, .29, 'k');
      /* anhedral stub wing: two pylons with rocket pods, tip endplate with twin missile tubes */
      foil(b, [{ x: s * .62, y: 1.28, z: -.55, c: 1.2, t: .13 }, { x: s * 2.0, y: .96, z: -.8, c: .86, t: .12 }], 'p');
      for (const [px, py] of [[1.02, 1.17], [1.52, 1.05]]) { b.ext([[.05, 0], [-.6, 0], [-.5, -.24], [-.05, -.24]], .08, s * px, py, -.85, 'p', { bevel: .015 }); rocketPod(b, s * px, py - .46, -1.02, .23, 1.25, 'd'); }
      b.ext([[-.4, .1], [-1.2, .1], [-1.3, -.4], [-.5, -.4]], .07, s * 2.0, .92, -.3, 'p', { bevel: .02 }); b.box(.4, .05, .5, s * 2.0, .5, -1.2, 'd'); b.box(.03, .03, .06, s * 2.04, .96, -.84, s > 0 ? RED : GRN);
      for (const dx of [-.12, .12]) { b.cyl(.065, 1.15, s * 2.0 + dx, .42, -1.05, OD, { rx: HP, seg: 8 }); b.cyl(.05, .02, s * 2.0 + dx, .42, -.47, 'k', { rx: HP, seg: 8 }); }
      b.loft([{ at: -.9, pts: S.rr(.34, .2, .08, .06, s * .52) }, { at: .2, pts: S.rr(.4, .3, .1, .03, s * .5) }, { at: .8, pts: S.rr(.3, .16, .07, .05, s * .5) }], 0, 0, 0, 'p', { crease: 1 });
      tyre(b, s * .09, .0, 2.02, .17, .12); b.box(.2, .012, .5, s * 1.0, 1.515, -6.15, 't');
    });
    /* chin sight and guidance pods, mast fairing, tail: fin, stabilator, bumper */
    b.loft([{ at: 2.0, pts: S.rr(.3, .3, .1, .1, -.36) }, { at: 2.9, pts: S.rr(.34, .32, .1, .1, -.36) }, { at: 3.05, pts: S.rr(.22, .2, .08, .12, -.36) }], 0, 0, 0, 'p', { crease: 1 }); b.box(.2, .14, .02, -.36, .12, 3.055, 'g');
    b.lathe([[.001, 0], [.1, .05], [.14, .3], [.1, .55], [.001, .62]], .4, .06, 2.2, 'p', { seg: 10, crease: 1.2 }); b.cyl(.014, .8, -.3, .62, 3.5, 'm', { rx: HP, seg: 5 }); b.box(.1, .01, .06, -.3, .62, 3.7, 'm'); b.tube([[.4, .2, 2.5], [.4, .34, 2.5]], .03, 'p', { seg: 4, n: 1 });
    b.lathe([[.3, 0], [.22, .14], [.16, .2], [.001, .2]], 0, 2.3, -.4, 'p', { axis: 'y', seg: 12 }); slab(b, .7, .03, .7, 0, 2.275, -1.3, 't', { r: .01, rx: .04 });
    slab(b, .36, .16, .5, 0, 2.24, -1.95, 'p', { r: .06, rx: .25 }); b.cyl(.07, .06, 0, 2.17, -2.2, 'k', { rx: HP + .25, seg: 8 });
    fin(b, [{ y: 1.4, x: 0, z: -5.55, c: 1.4, t: .1 }, { y: 2.3, x: 0, z: -6.2, c: 1.05, t: .1 }, { y: 3.05, x: 0, z: -6.75, c: .7, t: .1 }], 'p'); b.box(.014, .4, .5, 0, 2.2, -6.75, 't'); 
    foil(b, [{ x: -1.25, y: 1.5, z: -5.95, c: .5, t: .1 }, { x: 0, y: 1.5, z: -5.8, c: .72, t: .1 }, { x: 1.25, y: 1.5, z: -5.95, c: .5, t: .1 }], 'p');
    b.tube([[0, 1.32, -6.1], [0, 1.0, -6.55], [0, .92, -6.7]], .03, 'd', { seg: 5 }); b.box(.03, .2, .3, 0, 1.68, -3.9, 'd'); antenna(b, 0, 1.6, -4.8, .5); b.tube([[.3, 1.45, -3.2], [.34, 1.5, -4.4], [.2, 1.56, -5.6]], .012, 'k', { seg: 4 });
    /* chin turret with four-barrel 12.7 mm */
    b.part('turret', [0, .1, 3.0]); b.sph(.2, 0, .12, 2.98, 'd', { sy: .8, seg: 10 });
    b.part('barrel', [0, .04, 3.0], 'turret'); for (let i = 0; i < 4; i++) b.cyl(.016, .62, Math.cos(i * HP + .78) * .032, .04 + Math.sin(i * HP + .78) * .032, 3.42, 'm', { rx: HP, seg: 5 }); b.cyl(.058, .05, 0, .04, 3.68, 'm', { rx: HP, seg: 8 }); b.cyl(.058, .16, 0, .04, 3.2, 'm', { rx: HP, seg: 8 });
    rotor(b, 'rotor', 0, 2.75, -.4, 5.2, 5, null, { hub: .22, mast: .5 }); tailRotor(b, .26, 2.8, -6.95, 1.05, [0, TAU / 3, 2 * TAU / 3], .19);
    b.meta.muzzle = [1.27, .65, -.35]; b.meta.muzzle2 = [-1.27, .65, -.35]; b.meta.muzzleB = [0, .04, 3.75]; b.meta.mh = 3.2;
  },
  chinook(b) {
    /* fuselage with wraparound cockpit glazing, rear ramp */
    const fs = spl([[4.02, .6, .62, 1.3, 2.4], [3.86, 1.2, .36, 1.56, 2.8], [3.45, 1.6, .18, 1.82, 3.4], [2.8, 1.72, .1, 1.9, 4], [-2.6, 1.72, .1, 1.9, 4], [-3.3, 1.66, .3, 1.9, 4], [-3.9, 1.5, .92, 1.9, 3.6], [-4.16, 1.2, 1.28, 1.84, 3]]);
    b.loft(fs.map(q => fus(...q)), 0, 0, 0, 'p', { crease: 1.1 });
    const gl = fs.filter(q => q[0] > 2.9).map(([z, w, yb, yt, e]) => { const u = (4.02 - z) / 1.1; return fus(z + .014 - u * .014, w + .016 * Math.min(1, u * 3) - .02 * (1 - Math.min(1, u * 3)), .96 + u * .14, yt - u * u * .18, e + 1 + u); });
    b.loft(gl, 0, 0, 0, 'g', { crease: 1.1 });
    for (const i of [1, 3, 6, 8]) b.tube(gl.filter(q => q.at > 3.4).map(q => [q.pts[i][0], q.pts[i][1], q.at]), .02, 'p', { seg: 4 });
    for (const k of [gl.length - 1, gl.length - 5]) b.tube([17, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(i => [gl[k].pts[i][0], gl[k].pts[i][1], gl[k].at]), .022, 'p', { seg: 4, tension: .2 });
    b.sym(s => b.sph(.23, s * .34, .7, 3.8, 'g', { sy: .8, seg: 10 }));
    slab(b, 1.26, .04, 1.02, 0, .7, -3.67, 'd', { r: .015, rx: .85 }); b.box(.02, .03, 1.0, 0, .73, -3.7, 'k', { rx: .85 }); slab(b, .6, .3, .03, 0, 1.56, -4.19, 'g', { r: .06, rx: .35 });
    /* forward pylon, drive-shaft tunnel, tall aft pylon */
    b.loft(spl([[3.62, .44, 1.55, 1.84], [3.2, .8, 1.7, 2.3], [2.7, .86, 1.7, 2.52], [2.2, .8, 1.7, 2.42], [1.5, .6, 1.7, 2.04], [1.05, .4, 1.7, 1.94]], 2).map(q => fus(...q, 2.6)), 0, 0, 0, 'p', { crease: 1.1 });
    b.loft([{ at: 1.3, pts: S.rr(.5, .3, .1, 1.88) }, { at: -2.1, pts: S.rr(.5, .3, .1, 1.88) }], 0, 0, 0, 'p'); slab(b, .4, .03, 1.5, 0, 2.03, -.3, 't', { r: .01 });
    b.loft(spl([[-1.75, .46, 1.7, 1.96], [-2.2, .72, 1.7, 2.7], [-2.6, .8, 1.7, 3.26], [-3.4, .8, 1.7, 3.36], [-3.9, .62, 1.6, 3.3], [-4.2, .36, 1.5, 2.9], [-4.32, .18, 1.6, 2.4]], 2).map(q => fus(...q, 2.6)), 0, 0, 0, 'p', { crease: 1.1 });
    slab(b, .3, .26, .05, 0, 2.6, -2.2, 'k', { r: .04, rx: -.9 }); slab(b, .3, .03, .5, 0, 3.365, -3.0, 't', { r: .01 });
    b.sym(s => {
      /* portholes, fuel sponsons, gear, engine pods */
      for (let i = 0; i < 5; i++) { b.cyl(.15, .03, s * .858, 1.34, 1.6 - i * .95, 'g', { rz: HP, seg: 12 }); b.torus(.15, .018, s * .868, 1.34, 1.6 - i * .95, 'p', { ry: HP, seg: 12 }); }
      b.loft([[2.45, .16, .3, .56, .9], [2.0, .46, .12, .76, 1.0], [-2.5, .46, .12, .76, 1.0], [-3.05, .2, .26, .66, .92]].map(([z, w, yb, yt, cx]) => ({ at: z, pts: S.rr(w, yt - yb, .14, (yt + yb) / 2, s * cx) })), 0, 0, 0, 'p', { crease: 1 });
      b.cyl(.05, .3, s * 1.06, .1, 1.85, 's', { seg: 6 }); tyre(b, s * .96, -.12, 1.85, .24, .15); tyre(b, s * 1.16, -.12, 1.85, .24, .15); b.cyl(.05, .3, s * 1.06, .1, -2.3, 's', { seg: 6 }); tyre(b, s * 1.06, -.12, -2.3, .26, .18);
      b.lathe([[.001, -.04], [.13, 0], [.24, .12], [.27, .5], [.27, 1.1], [.23, 1.3], [.17, 1.4]], s * 1.0, 2.12, -3.75, 'p', { seg: 14, crease: 1 }); b.lathe([[.17, 1.4], [.13, 1.5], [.001, 1.56]], s * 1.0, 2.12, -3.75, 'm', { seg: 12, crease: 1.2 }); b.cyl(.12, .02, s * 1.0, 2.12, -3.79, 'k', { rx: HP, seg: 10 });
      slab(b, .3, .2, .7, s * .82, 2.0, -3.1, 'p', { r: .06 }); b.box(.02, .36, .56, s * .405, 2.84, -3.15, 't');
      b.cyl(.012, .3, s * .5, 1.75, 3.7, 'm', { rx: HP, seg: 4 }); b.box(.012, .9, .02, s * .864, .95, 2.55, 'k'); b.box(.012, .02, .8, s * .864, 1.62, 2.15, 'k');
    });
    antenna(b, 0, 2.0, .9, .4); b.box(.03, .18, .3, 0, 2.1, -1.2, 'd'); b.cyl(.06, .14, 0, .06, 0, 'm', { seg: 6 });
    rotor(b, 'rotor', 0, 2.75, 2.7, 4.6, 3, null, { c: .38, hub: .22, mast: .3 }); rotor(b, 'rotor2', 0, 3.55, -3.2, 4.6, 3, null, { c: .38, hub: .22, mast: .3, dir: -1, a0: PI / 3 });
    /* sling load */
    b.part('cargo'); b.cyl(.02, .9, 0, -.35, 0, 'k', { seg: 4 }); for (const [x, z] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) b.tube([[0, -.8, 0], [x * .7, -1.22, z * .7]], .015, 'k', { seg: 4, n: 1 });
    slab(b, 1.5, 1.2, 1.5, 0, -1.8, 0, CRATE, { r: .06, axis: 'y' }); b.box(1.56, .1, 1.56, 0, -1.5, 0, CANVAS); b.box(.1, 1.24, 1.56, 0, -1.8, 0, CANVAS); b.box(1.56, 1.24, .1, 0, -1.8, 0, CANVAS); b.box(1.6, .08, 1.6, 0, -2.42, 0, 0x6a5630);
    b.meta.mh = 3.8;
  },
  valor(b) {
    /* slim fuselage: glazed nose, long cabin under the wing, boom rising to the V-tail */
    const fs = spl([[4.3, .16, .5, .66, 2], [4.1, .56, .3, .84, 2.2], [3.7, .92, .14, 1.04, 2.4], [3.2, 1.12, .05, 1.22, 2.8], [2.6, 1.22, .01, 1.34, 3.2], [1.8, 1.26, 0, 1.38, 3.6], [-.9, 1.26, 0, 1.38, 3.6], [-1.6, 1.14, .1, 1.38, 3.2], [-2.4, .84, .42, 1.36, 2.8], [-3.2, .56, .74, 1.34, 2.4], [-3.9, .4, .94, 1.32, 2.2], [-4.4, .2, 1.06, 1.28, 2]]);
    b.loft(fs.map(q => fus(...q, 0, 20)), 0, 0, 0, 'p', { crease: 1.1 });
    /* windscreen with posts, cockpit side and chin windows */
    skin(b, fs, 4.0, 3.3, .32, PI - .32, 'g'); skin(b, fs, 4.02, 3.28, HP - .05, HP + .05, 'p', { d: .024 }); skin2(b, fs, 4.02, 3.28, .86, .94, 'p', { d: .024 });
    skin2(b, fs, 3.24, 2.6, .14, .86, 'g'); skin2(b, fs, 3.9, 3.5, -.95, -.4, 'g');
    /* big sliding cabin doors with windows, rails and seams; aft cabin window */
    skin2(b, fs, 1.9, .5, -.62, .8, 'p', { d: .022 }); skin2(b, fs, 1.7, 1.3, .12, .62, 'g', { d: .034 }); skin2(b, fs, 1.1, .7, .12, .62, 'g', { d: .034 });
    for (const z of [1.92, .5]) skin2(b, fs, z + .012, z - .012, -.64, .82, 'k', { d: .026 }); skin2(b, fs, 2.0, -.9, .86, .9, 'd', { d: .03 }); skin2(b, fs, .2, -.25, .14, .6, 'g');
    /* wing fairing over the cabin, thick straight wing with flaperon seams */
    b.loft(spl([[1.3, .44, 1.3, 1.4], [.8, .9, 1.3, 1.64], [.1, 1.0, 1.3, 1.7], [-.9, .94, 1.3, 1.64], [-1.7, .6, 1.3, 1.48], [-2.3, .3, 1.3, 1.38]], 2).map(q => fus(...q, 3, 0, 14)), 0, 0, 0, 'p', { crease: 1.1 });
    const WT = s => ({ x: s * 3.5, y: 1.56, z: .46, c: 1.08, t: .16 }), WR = { x: 0, y: 1.56, z: .5, c: 1.2, t: .17 };
    foil(b, [WT(-1), WR, WT(1)], 'p'); patch(foil, b, mix(WR, WT(-1), .16), mix(WR, WT(1), .16), 0, 1, [.3, .62], 't');
    b.sym(s => {
      b.box(2.5, .01, .014, s * 2.05, 1.6, -.36, 'k'); for (const x of [.8, 2.0, 3.3]) b.box(.014, .01, .3, s * x, 1.59, -.5, 'k');
      /* fixed engine pod at the tip with the proprotor pylon turned up for the hover */
      const nx = s * 3.74;
      b.lathe([[.15, .94], [.23, .9], [.3, .62], [.32, .1], [.31, -.6], [.26, -1.15], [.2, -1.42], [.17, -1.42]], nx, 1.42, 0, 'p', { seg: 14, crease: .9 });
      b.cyl(.2, .02, nx, 1.42, .915, 'k', { rx: HP, seg: 12 }); b.cyl(.185, .02, nx, 1.42, -1.41, 'k', { rx: HP, seg: 12 }); b.lathe([[.2, -1.3], [.21, -1.44], [.18, -1.47]], nx, 1.42, 0, 'm', { seg: 12 });
      b.lathe([[.33, 1.3], [.33, 1.86], [.3, 2.2], [.25, 2.38], [.2, 2.44], [.001, 2.44]], nx, 0, .3, 'p', { axis: 'y', seg: 14, crease: .9 });
      b.box(.03, .03, .06, nx + s * .32, 1.44, .1, s > 0 ? RED : GRN);
      /* V-tail with ruddervators */
      const VR = { x: s * .1, y: 1.2, z: -3.15, c: 1.15, t: .1 }, VT = { x: s * 1.5, y: 2.5, z: -3.95, c: .6, t: .09 }, VK = mix(VR, VT, .84);
      foil(b, [VR, VK], 'p'); foil(b, [VK, VT], 't'); b.box(.014, .2, .012, s * .8, 1.9, -4.0, 'k');
      /* stowed gear doors */
      b.box(.3, .012, .7, s * .34, .012, .3, 'd'); b.box(.012, .014, .72, s * .5, .01, .3, 'k');
    });
    /* nose sensor ball, pitots, antennas, tail bumper */
    b.cyl(.1, .06, 0, .15, 3.62, 'd', { seg: 10 }); b.sph(.13, 0, .06, 3.62, 'd', { seg: 10 }); b.cyl(.06, .02, 0, .04, 3.74, 'g', { rx: HP - .2, seg: 8 });
    b.sym(s => b.cyl(.01, .3, s * .2, .5, 4.3, 'm', { rx: HP, seg: 4 })); b.box(.03, .18, .28, 0, 1.76, -1.2, 'd'); b.box(.03, .16, .24, 0, -.05, -1.0, 'd'); antenna(b, 0, 1.3, -2.9, .4);
    fin(b, [{ y: .56, x: 0, z: -3.75, c: .3, t: .1 }, { y: 1.0, x: 0, z: -3.3, c: .8, t: .1 }], 'p'); b.box(.03, .03, .06, 0, 1.3, -4.42, [0xfff2c0, 0, 0, 0, 1, .3]);
    /* handed three-blade proprotors with spinners */
    for (const s of [1, -1]) { rotor(b, s > 0 ? 'rotor' : 'rotor2', s * 3.74, 2.6, .3, 2.9, 3, null, { c: .3, hub: .19, mast: .2, droop: .012, dir: s, a0: s > 0 ? 0 : PI / 3 }); b.lathe([[.21, .0], [.2, .14], [.13, .3], [.001, .38]], s * 3.74, 2.6, .3, 'p', { axis: 'y', seg: 12, crease: 1 }); }
    b.meta.mh = 3.1;
  },
};

/* ---------------- fixed wing ---------------- */
export const JET = {
  raptor(b) {
    const G1 = [0x8a9299, 0, 0, .5, 0, .45], G2 = [0x6d757c, 0, 0, .5, 0, .45], NZ = [0x4a4f54, 0, 0, .8, 0, .4], Y = .62;
    /* chined forebody running back into the spine, domed engine slab */
    b.loft(spl([[4.62, .03, .02, .02, .56, 1.6], [4.3, .3, .12, .1, .58, 1.6], [3.8, .62, .24, .2, .6, 1.6], [3.3, .86, .32, .26, Y, 1.6], [2.7, 1.06, .38, .3, Y, 1.7], [2.1, 1.2, .46, .32, Y, 1.8], [1.6, 1.2, .52, .32, Y, 2], [.9, 1.1, .47, .32, Y, 2], [0, .9, .41, .32, Y, 2], [-1.0, .7, .36, .3, Y, 2], [-2.2, .5, .3, .28, Y, 2], [-3.0, .3, .2, .2, Y, 2]]).map(([z, w, hu, hl, cy, e]) => ({ at: z, pts: lens(w, hu, hl, cy, e, e, 0, 24) })), 0, 0, 0, G1, { crease: 1.0 });
    b.loft(spl([[1.92, 2.3, .07, .3], [1.5, 2.3, .2, .34], [.8, 2.36, .36, .34], [-.5, 2.44, .38, .34], [-2.0, 2.5, .34, .3], [-3.2, 2.44, .28, .24], [-3.62, 2.36, .25, .2]]).map(([z, w, hu, hl]) => ({ at: z, pts: lens(w, hu, hl, Y, 2.3, 4, 0, 28) })), 0, 0, 0, G1, { crease: 1.0 });
    b.loft(spl([[3.52, .08, .88, .94], [3.2, .46, .84, 1.17], [2.8, .62, .88, 1.35], [2.4, .66, .9, 1.37], [2.0, .6, .92, 1.28], [1.72, .4, .94, 1.14]]).map(q => fus(...q, 2, 0, 24)), 0, 0, 0, [0xc89a30, 0, 0, .95, 0, .1], { crease: 1.2 });
    b.tube([[-.24, .96, 3.2], [-.2, 1.1, 3.16], [0, 1.2, 3.14], [.2, 1.1, 3.16], [.24, .96, 3.2]], .016, G2, { seg: 4 }); b.box(.16, .012, .3, -.2, 1.075, .9, 'k', { rx: .05 }); b.box(.3, .012, .5, 0, 1.0, -1.0, G2);
    b.sym(s => {
      /* caret intakes: the upper lip carries the chine line back to the wing */
      const A = [[1.5, .28], [2.14, .28], [2.44, .68], [1.5, .68]], C = [[1.5, .4], [1.9, .42], [2.06, .67], [1.5, .67]], L = (t, k, dz) => { const q = S.lerp(A, C, t); return [q[1][0] + (q[2][0] - q[1][0]) * k + dz, q[1][1] + (q[2][1] - q[1][1]) * k]; };
      b.loft([{ at: s * .5, pts: A }, { at: s * 1.16, pts: C }], 0, 0, 0, G1, { axis: 'x', crease: .5 });
      b.loft([.1, .9].map(t => ({ at: s * (.5 + .66 * t), pts: [L(t, .12, -.2), L(t, .12, .012), L(t, .88, .012), L(t, .88, -.2)] })), 0, 0, 0, 'k', { axis: 'x', crease: .5 });
      b.loft(spl([[-1.0, .5, .7, .9], [-2.2, .8, .7, .985], [-3.0, .8, .7, .96], [-3.52, .72, .7, .92]], 2).map(q => fus(...q, 2.6, s * .54)), 0, 0, 0, G1, { crease: 1.0 });
      /* 2D vectoring nozzles and tail booms */
      b.ext([[-3.45, .9], [-3.45, .8], [-4.1, .67], [-4.12, .7]], .7, s * .54, 0, 0, NZ, { bevel: .01 }); b.ext([[-3.45, .34], [-3.45, .44], [-3.95, .55], [-3.97, .52]], .7, s * .54, 0, 0, NZ, { bevel: .01 });
      for (const dx of [-.34, .34]) b.ext([[-3.45, .36], [-3.45, .88], [-4.0, .7], [-3.9, .53]], .03, s * .54 + dx, 0, 0, NZ, { bevel: .005 }); b.box(.62, .3, .04, s * .54, .62, -3.66, glow(0xff8a30)); b.box(.66, .42, .04, s * .54, .62, -3.6, 'k');
      b.loft([{ at: -3.3, pts: S.rr(.34, .3, .1, Y, s * 1.08) }, { at: -3.9, pts: S.rr(.26, .16, .06, Y, s * 1.12) }, { at: -4.3, pts: S.rr(.08, .05, .02, Y, s * 1.16) }], 0, 0, 0, G1, { crease: 1 });
      /* diamond wing with leading-edge flap, flaperon and aileron panels; team-colour tip */
      const R = { x: s * 1.12, y: Y, z: 1.32, c: 3.78, t: .045 }, T = { x: s * 3.4, y: .55, z: -.85, c: .8, t: .045 }, K = mix(R, T, .82), K0 = mix(R, T, .07), K1 = mix(R, T, .5);
      foil(b, [R, K], G1, { r: [.09, .76] }); foil(b, [R, K0], G1, { r: [0, .09] }); foil(b, [K0, K], G2, { r: [0, .085] }); foil(b, [R, K0], G1, { r: [.76, 1] }); foil(b, [K0, mix(R, T, .49)], G2, { r: [.765, 1] }); foil(b, [mix(R, T, .5), K], G2, { r: [.765, 1] }); foil(b, [K, T], 't'); patch(foil, b, R, T, .16, .5, [.2, .52], G2); patch(foil, b, R, T, .56, .78, [.36, .7], G2);
      /* tailplanes and canted fins with rudders */
      const SR = { x: s * 1.2, y: .6, z: -2.52, c: 1.86, t: .04 }, ST = { x: s * 2.22, y: .6, z: -3.44, c: .64, t: .04 }; foil(b, [SR, ST], G1); patch(foil, b, SR, ST, .2, .7, [.3, .7], G2);
      const FR = { y: .84, x: s * 1.0, z: -1.45, c: 2.15, t: .05 }, FT = { y: 2.22, x: s * 1.74, z: -2.36, c: .86, t: .045 }, FK = mix(FR, FT, .8); fin(b, [FR, FK], G1, { r: [0, .7] }); fin(b, [FR, FK], G2, { r: [.708, 1] }); fin(b, [FK, FT], 't'); patch(fin, b, FR, FT, .3, .36, [.14, .5], [0xcfd88a, 0, 0, 0, .5, .5]); patch(fin, b, FR, FT, .08, .26, [.2, .6], G2);
    });
    b.meta.muzzle = [1.0, .34, 1.5]; b.meta.muzzle2 = [-1.0, .34, 1.5]; b.meta.mh = 2.2; b.meta.exhaust = [[.54, .62, -4.1], [-.54, .62, -4.1]];
  },
  flanker(b) {
    const B1 = [0x7890a4, 0, 0, .45, 0, .5], B2 = [0x55697c, 0, 0, .45, 0, .5], W = [0xd8dde2, 0, 0, .2, 0, .5], NZ = [0x3e4246, 0, 0, .85, 0, .4], Y = .86;
    /* drooped radome and forward fuselage running back over the spine into the tail sting */
    const fz = [[5.46, .03, .68, .71], [5.3, .14, .62, .8], [5.0, .28, .56, .9], [4.6, .46, .5, 1.02], [4.0, .66, .46, 1.18], [3.4, .78, .46, 1.26], [2.6, .82, .5, 1.3], [1.8, .8, .6, 1.36], [.8, .74, .7, 1.3], [-.5, .66, .74, 1.2], [-2.0, .54, .74, 1.08], [-3.5, .42, .72, 1.0], [-4.6, .32, .74, .94], [-5.3, .1, .8, .88]];
    const fd = spl(fz); b.loft(fd.filter(q => q[0] >= 4.6).map(q => fus(...q, 2)), 0, 0, 0, W, { crease: 1.1 }); b.loft(fd.filter(q => q[0] <= 4.6).map(q => fus(...q, 2.2)), 0, 0, 0, B1, { crease: 1.1 }); b.cyl(.012, .5, 0, .69, 5.68, 'm', { rx: HP, seg: 5 });
    b.loft(spl([[3.96, .1, 1.1, 1.16], [3.6, .46, 1.08, 1.43], [3.1, .56, 1.12, 1.58], [2.6, .54, 1.18, 1.56], [2.2, .4, 1.22, 1.46], [1.86, .2, 1.26, 1.38]]).map(q => fus(...q, 2, 0, 24)), 0, 0, 0, [0x7fb0c8, 0, 0, .95, 0, .1], { crease: 1.2 });
    b.tube([[-.24, 1.16, 3.58], [-.19, 1.34, 3.54], [0, 1.45, 3.52], [.19, 1.34, 3.54], [.24, 1.16, 3.58]], .018, B2, { seg: 4 }); b.sph(.065, 0, 1.17, 4.02, 'g', { seg: 8 }); b.rbox(.36, .02, 1.1, 0, 1.325, 1.0, B2, { r: .008, rx: .05 });
    /* lifting body: ogival LERX widening into the centre section */
    b.loft(spl([[3.5, .7, .05, 1.5], [3.0, .86, .06, 1.5], [2.5, 1.1, .08, 1.5], [2.0, 1.46, .1, 1.6], [1.6, 1.86, .12, 1.8], [1.3, 2.14, .13, 2], [-1.0, 2.16, .15, 2.4], [-3.0, 2.2, .14, 2.4], [-3.75, 2.2, .1, 2.4]], 2).map(([z, w, h, e]) => ({ at: z, pts: lens(w, h, h, Y, e, e, 0, 24) })), 0, 0, 0, B1, { crease: 1.0 });
    b.sym(s => {
      /* widely spaced nacelles: raked wedge intakes, round engine bays, petal nozzles */
      b.loft(spl([[1.3, .68, .08, .8, 6], [.3, .72, .04, .86, 4], [-1.0, .78, .04, .9, 2.2], [-3.3, .78, .06, .9, 2], [-3.95, .72, .1, .86, 2]], 2).map(q => fus(...q, s * .64)), 0, 0, 0, B1, { crease: 1.0 });
      for (const [x0, x1, d, c] of [[.3, .98, 0, B1], [.34, .94, .045, 'k']]) b.loft([x0, x1].map(x => ({ at: s * x, pts: [[1.2, .09 + d], [1.3 + d, .09 + d], [1.86 - d * .4, .8 - d], [1.2, .8 - d]] })), 0, 0, 0, c, { axis: 'x', crease: .5 });
      b.lathe([[.36, 0], [.38, -.12], [.36, -.4], [.3, -.7], [.275, -.7], [.3, -.4], [.28, -.1]], s * .64, .48, -3.9, NZ, { seg: 16, crease: .3 }); b.cyl(.26, .03, s * .64, .48, -4.04, [0xff7a30, 0, 0, 0, 1.0, .3], { rx: HP, seg: 12 });
      /* tail booms carrying fins, ventral fins and tailplanes */
      b.loft([{ at: -2.4, pts: S.rr(.3, .28, .1, Y - .04, s * 1.0) }, { at: -3.9, pts: S.rr(.3, .24, .08, Y - .06, s * 1.06) }, { at: -4.6, pts: S.rr(.1, .08, .03, Y - .06, s * 1.1) }], 0, 0, 0, B1, { crease: 1 });
      const FR = { y: .92, x: s * 1.05, z: -2.15, c: 2.05, t: .05 }, FT = { y: 2.6, x: s * 1.05, z: -3.5, c: .8, t: .045 }, FK = mix(FR, FT, .82); fin(b, [FR, FK], B1, { r: [0, .68] }); fin(b, [mix(FR, FT, .08), FK], B2, { r: [.69, 1] }); fin(b, [FR, mix(FR, FT, .08)], B1, { r: [.68, 1] }); fin(b, [FK, { ...FT, c: .6 }], 't'); patch(fin, b, FR, FT, .12, .5, [.12, .46], B2);
      fin(b, [{ y: .32, x: s * 1.1, z: -3.5, c: .55, t: .05 }, { y: .76, x: s * 1.08, z: -3.2, c: 1.0, t: .05 }], B2);
      foil(b, [{ x: s * 1.12, y: .8, z: -3.02, c: 1.62, t: .04 }, { x: s * 2.4, y: .8, z: -4.22, c: .56, t: .04 }], B1);
      /* swept wing: leading-edge flap, flaperon, tip rail with a short-range missile; two pylons with radar missiles */
      const R = { x: s * 1.04, y: Y, z: 1.26, c: 3.0, t: .045 }, T = { x: s * 3.7, y: Y - .05, z: -1.12, c: .95, t: .045 }, K = mix(R, T, .82), K0 = mix(R, T, .04), K1 = mix(R, T, .6);
      foil(b, [R, K], B1, { r: [.1, .76] }); foil(b, [R, K0], B1, { r: [0, .1] }); foil(b, [K0, K], B2, { r: [0, .092] }); foil(b, [R, K0], B1, { r: [.76, 1] }); foil(b, [K0, K1], B2, { r: [.768, 1] }); foil(b, [K1, K], B1, { r: [.76, 1] }); foil(b, [K, T], 't'); patch(foil, b, R, T, .1, .36, [.3, .72], B2); patch(foil, b, R, T, .46, .78, [.14, .5], B2);
      slab(b, .07, .07, 1.25, s * 3.74, Y - .06, -1.55, B2, { r: .02 }); missile(b, s * 3.74, Y - .13, -2.2, 1.4, .04, W, [[.02, 3.4, .12], [.72, 3, .08]], B2);
      for (const [px, pz] of [[1.75, -.55], [2.6, -1.3]]) { b.ext([[.75, 0], [-.3, 0], [-.2, -.16], [.65, -.16]], .06, s * px, Y - .05, pz, B2, { bevel: .012 }); missile(b, s * px, Y - .29, pz - .75, 1.95, .055, W, [[.02, 3.4, .14], [.5, 4, .16]]); }
    });
    b.meta.muzzle = [1.75, .57, .7]; b.meta.muzzle2 = [-1.75, .57, .7]; b.meta.mh = 2.6; b.meta.exhaust = [[.64, .48, -4.65], [-.64, .48, -4.65]];
  },
  j20(b) {
    const G1 = [0x596067, 0, 0, .5, 0, .45], G2 = [0x4a5056, 0, 0, .5, 0, .45], GE = [0x7b838b, 0, 0, .5, 0, .45], NZ = [0x34383c, 0, 0, .85, 0, .4], Y = .7;
    /* long chined forebody with a lighter radome, running back into the spine; wide flat centre body */
    const fd = spl([[5.3, .03, .02, .02, .62, 1.6], [5.0, .26, .11, .1, .63, 1.6], [4.5, .54, .22, .2, .65, 1.6], [3.9, .78, .31, .27, .68, 1.6], [3.3, .96, .38, .32, Y, 1.7], [2.7, 1.1, .44, .36, Y, 1.8], [2.0, 1.16, .5, .38, Y, 2], [1.0, 1.1, .5, .36, Y, 2], [0, 1.0, .46, .34, Y, 2], [-1.5, .8, .4, .3, Y, 2], [-3.0, .5, .3, .26, Y, 2], [-3.8, .3, .2, .2, Y, 2]]).map(([z, w, hu, hl, cy, e]) => ({ at: z, pts: lens(w, hu, hl, cy, e, e, 0, 24) }));
    b.loft(fd.filter(q => q.at >= 4.5), 0, 0, 0, GE, { crease: 1.0 }); b.loft(fd.filter(q => q.at <= 4.5), 0, 0, 0, G1, { crease: 1.0 });
    b.loft(spl([[1.75, 2.04, .08, .46], [1.2, 2.1, .2, .48], [.3, 2.2, .32, .48], [-1.0, 2.34, .36, .44], [-2.4, 2.46, .33, .38], [-3.5, 2.44, .27, .32], [-4.05, 2.36, .23, .27]]).map(([z, w, hu, hl]) => ({ at: z, pts: lens(w, hu, hl, Y, 2.3, 4, 0, 28) })), 0, 0, 0, G1, { crease: 1.0 });
    /* one-piece gold-tinted canopy with a bow frame, chin sensor window, spine panels */
    b.loft(spl([[3.85, .08, .9, .99], [3.5, .48, .88, 1.27], [3.1, .62, .9, 1.45], [2.7, .64, .94, 1.5], [2.3, .56, 1.0, 1.44], [1.9, .3, 1.08, 1.3]]).map(q => fus(...q, 2, 0, 24)), 0, 0, 0, [0xc89a30, 0, 0, .95, 0, .1], { crease: 1.2 });
    b.tube([[-.27, 1.04, 2.95], [-.22, 1.34, 2.93], [0, 1.49, 2.92], [.22, 1.34, 2.93], [.27, 1.04, 2.95]], .016, G2, { seg: 4 }); b.box(.2, .07, .26, 0, .4, 4.2, 'g', { bevel: .02 }); b.box(.3, .012, .6, 0, 1.165, .2, G2); b.box(.24, .012, .5, 0, 1.085, -1.2, G2);
    b.sym(s => {
      /* diverterless intakes: forward-raked lip under the chine with the compression bump on the fuselage side */
      const A = [[1.7, .24], [2.4, .24], [2.72, Y - .01], [1.7, Y - .01]], C = [[1.7, .3], [2.2, .32], [2.46, Y - .03], [1.7, Y - .03]], L = (t, k, dz) => { const q = S.lerp(A, C, t); return [q[1][0] + (q[2][0] - q[1][0]) * k + dz, q[1][1] + (q[2][1] - q[1][1]) * k]; };
      b.loft([{ at: s * .46, pts: A }, { at: s * 1.02, pts: C }], 0, 0, 0, G1, { axis: 'x', crease: .5 });
      b.loft([.14, .9].map(t => ({ at: s * (.46 + .56 * t), pts: [L(t, .12, -.2), L(t, .12, .012), L(t, .88, .012), L(t, .88, -.2)] })), 0, 0, 0, 'k', { axis: 'x', crease: .5 });
      b.sph(.2, s * .52, .47, 2.52, G1, { sx: .6, sy: .95, sz: 2.4, seg: 10 });
      /* canards with a little dihedral, leading-edge extension into the delta wing */
      const CR = { x: s * .9, y: Y + .03, z: 2.1, c: 1.5, t: .04 }, CT = { x: s * 2.04, y: Y + .17, z: .98, c: .5, t: .04 }; foil(b, [CR, CT], G1, { r: [.1, 1] }); foil(b, [CR, CT], GE, { r: [0, .1] }); patch(foil, b, CR, CT, .25, .8, [.4, .8], G2);
      foil(b, [{ x: s * .96, y: Y - .01, z: 1.0, c: 1.6, t: .025 }, { x: s * 1.42, y: Y - .025, z: -.07, c: .6, t: .04 }], G1);
      const R = { x: s * 1.0, y: Y - .01, z: .4, c: 4.05, t: .04 }, T = { x: s * 3.2, y: Y - .1, z: -2.15, c: .66, t: .04 }, K = mix(R, T, .86), K0 = mix(R, T, .05), K1 = mix(R, T, .5);
      foil(b, [R, K], G1, { r: [.07, .78] }); foil(b, [R, K0], G1, { r: [0, .07] }); foil(b, [K0, K], GE, { r: [0, .066] }); foil(b, [R, K0], G1, { r: [.78, 1] }); foil(b, [K0, mix(R, T, .49)], G2, { r: [.785, 1] }); foil(b, [K1, K], G2, { r: [.785, 1] }); foil(b, [K, T], 't'); patch(foil, b, R, T, .12, .44, [.24, .58], G2); patch(foil, b, R, T, .54, .8, [.3, .66], G2);
      /* engine bays, petal nozzles */
      b.loft(spl([[-.8, .5, .7, .98], [-2.0, .74, .6, 1.07], [-3.2, .78, .44, 1.06], [-4.12, .72, .36, 1.02]], 2).map(q => fus(...q, 2.4, s * .43)), 0, 0, 0, G1, { crease: 1.0 });
      b.lathe([[.345, 0], [.36, -.12], [.34, -.4], [.285, -.74], [.26, -.74], [.285, -.4], [.27, -.1]], s * .43, .69, -4.08, NZ, { seg: 16, crease: .3 }); b.cyl(.25, .03, s * .43, .69, -4.24, [0xff7a30, 0, 0, 0, 1.0, .3], { rx: HP, seg: 12 });
      /* tail booms, small all-moving fins canted outward, ventral strakes */
      b.loft([{ at: -2.4, pts: S.rr(.32, .3, .1, Y - .02, s * 1.14) }, { at: -3.8, pts: S.rr(.3, .24, .08, Y - .04, s * 1.18) }, { at: -4.45, pts: S.rr(.1, .07, .03, Y - .04, s * 1.2) }], 0, 0, 0, G1, { crease: 1 });
      const FR = { y: .78, x: s * 1.16, z: -2.35, c: 1.6, t: .05 }, FT = { y: 2.15, x: s * 1.9, z: -3.45, c: .5, t: .045 }, FK = mix(FR, FT, .8); fin(b, [FR, FK], G1, { r: [.08, 1] }); fin(b, [FR, FK], GE, { r: [0, .08] }); fin(b, [FK, FT], 't'); patch(fin, b, FR, FT, .1, .5, [.3, .7], G2);
      fin(b, [{ y: .1, x: s * 1.5, z: -3.55, c: .7, t: .05 }, { y: .5, x: s * 1.26, z: -2.95, c: 1.4, t: .05 }], G2);
    });
    b.meta.muzzle = [.8, .3, 1.2]; b.meta.muzzle2 = [-.8, .3, 1.2]; b.meta.mh = 2.3; b.meta.exhaust = [[.43, .69, -4.85], [-.43, .69, -4.85]];
  },
  fury(b) {
    const F1 = [0x8d959c, 0, 0, .4, 0, .45], F2 = [0x737b82, 0, 0, .4, 0, .45], F3 = [0x5d646b, 0, 0, .4, 0, .45], NZ = [0x3e4246, 0, 0, .85, 0, .4], Y = .58;
    /* small uncrewed jet: smooth pointed nose with no canopy, humped spine over the engine */
    const fs = spl([[2.9, .04, .5, .54, 2], [2.62, .24, .41, .65, 2], [2.15, .44, .31, .79, 2.1], [1.45, .6, .24, .9, 2.2], [1.4, .62, .03, .9, 2.6], [.8, .7, -.01, .97, 2.6], [0, .74, 0, .99, 2.6], [-1.0, .72, .08, .99, 2.5], [-1.9, .62, .22, .95, 2.2], [-2.5, .5, .33, .9, 2]]);
    b.loft(fs.filter(q => q[0] >= 2.15).map(q => fus(...q, 0, 18)), 0, 0, 0, F3, { crease: 1.1 }); b.loft(fs.filter(q => q[0] <= 2.15).map(q => fus(...q, 0, 18)), 0, 0, 0, F1, { crease: 1.1 });
    /* sensor window under the nose, datalink panels where a canopy would be */
    skin(b, fs, 2.05, 1.7, -HP - .5, -HP + .5, 'g', { d: .01 }); skin(b, fs, 1.5, .6, HP - .34, HP + .34, F2, { d: .008 }); skin(b, fs, -.2, -1.2, HP - .3, HP + .3, F2, { d: .008 }); b.box(.03, .12, .2, 0, 1.03, .2, F3); b.box(.03, .1, .16, 0, .06, -1.2, F3);
    /* chin intake: the belly steps down behind the nose into a scoop */
    b.loft([[1.44, .5, .05, .25, 3], [1.39, .5, .05, .25, 3]].map(q => fus(...q, 0, 14)), 0, 0, 0, 'k'); b.loft([[1.52, .56, .235, .27, 3], [1.39, .56, .235, .27, 3]].map(q => fus(...q, 0, 10)), 0, 0, 0, F2);
    b.sym(s => {
      /* mid-set swept wing with flaperon and team tip, one missile on a pylon */
      const R = { x: s * .3, y: Y, z: .7, c: 1.75, t: .05 }, T = { x: s * 2.3, y: Y - .04, z: -.75, c: .55, t: .05 }, K = mix(R, T, .86), K0 = mix(R, T, .1);
      foil(b, [R, K], F1, { r: [.07, .76] }); foil(b, [R, K], F2, { r: [0, .07] }); foil(b, [R, K0], F1, { r: [.76, 1] }); foil(b, [K0, K], F2, { r: [.765, 1] }); foil(b, [K, T], 't');
      b.ext([[.3, 0], [-.4, 0], [-.32, -.12], [.22, -.12]], .04, s * 1.25, Y - .04, -.25, F2, { bevel: .01 }); missile(b, s * 1.25, Y - .22, -1.05, 1.7, .05, F3, [[.02, 3, .12], [.48, 3.4, .14]], F2);
      /* swept tailplanes carried on the fin */
      const SR = { x: s * .03, y: 1.28, z: -1.72, c: .95, t: .05 }, ST = { x: s * 1.08, y: 1.28, z: -2.42, c: .4, t: .05 }; foil(b, [SR, ST], F1, { r: [0, .68] }); foil(b, [SR, ST], F2, { r: [.685, 1] });
    });
    /* cruciform tail: swept fin with rudder and team cap; round nozzle */
    const FR = { y: .92, x: 0, z: -1.15, c: 1.55, t: .06 }, FT = { y: 2.1, x: 0, z: -2.2, c: .62, t: .05 }, FK = mix(FR, FT, .84); fin(b, [FR, FK], F1, { r: [0, .7] }); fin(b, [mix(FR, FT, .34), FK], F2, { r: [.705, 1] }); fin(b, [FR, mix(FR, FT, .34)], F1, { r: [.7, 1] }); fin(b, [FK, FT], 't');
    b.lathe([[.24, .12], [.25, 0], [.235, -.14], [.2, -.3], [.18, -.3], [.2, -.12], [.19, .05]], 0, .62, -2.5, NZ, { seg: 14, crease: .3 }); b.cyl(.17, .03, 0, .62, -2.6, [0xff7a30, 0, 0, 0, 1.0, .3], { rx: HP, seg: 12 });
    b.cyl(.008, .3, 0, .52, 3.02, 'm', { rx: HP, seg: 4 });
    b.meta.muzzle = [1.25, .36, .6]; b.meta.muzzle2 = [-1.25, .36, .6]; b.meta.mh = 1.9; b.meta.exhaust = [[0, .62, -2.85]];
  },
  f35(b) {
    const G1 = [0x767d83, 0, 0, .5, 0, .5], G2 = [0x5f666c, 0, 0, .5, 0, .5], NZ = [0x3c4044, 0, 0, .85, 0, .4], Y = .62;
    /* short chined nose swelling into one deep engine body, wide shoulders over the intake trunks */
    const body = spl([[3.9, .03, .02, .02, .58, 1.6], [3.6, .3, .13, .12, .6, 1.6], [3.1, .62, .26, .24, Y, 1.7], [2.5, .9, .36, .32, Y, 1.8], [1.8, 1.1, .46, .38, Y, 2], [1.0, 1.2, .52, .42, Y, 2.1], [0, 1.2, .52, .44, Y, 2.2], [-1.2, 1.1, .48, .42, Y, 2.2], [-2.4, .95, .42, .36, Y, 2.2], [-3.1, .8, .36, .32, Y, 2.2]]);
    b.loft(body.map(([z, w, hu, hl, cy, e]) => ({ at: z, pts: lens(w, hu, hl, cy, e, e, 0, 24) })), 0, 0, 0, G1, { crease: 1.0 });
    b.loft(spl([[1.5, 1.7, .1, .28], [1.0, 2.0, .24, .34], [.2, 2.12, .32, .36], [-1.0, 2.12, .34, .36], [-2.1, 2.0, .3, .32], [-2.9, 1.7, .24, .26]]).map(([z, w, hu, hl]) => ({ at: z, pts: lens(w, hu, hl, Y, 2.3, 4, 0, 28) })), 0, 0, 0, G1, { crease: 1.0 });
    /* one-piece canopy set well forward, raised spine running back to the nozzle */
    b.loft(spl([[3.05, .08, .8, .86], [2.8, .44, .8, 1.1], [2.4, .6, .86, 1.3], [2.0, .62, .9, 1.36], [1.6, .56, .94, 1.3], [1.3, .36, .98, 1.18]]).map(q => fus(...q, 2, 0, 24)), 0, 0, 0, [0x8f7430, 0, 0, .95, 0, .1], { crease: 1.2 });
    b.tube([[-.27, .98, 2.2], [-.22, 1.2, 2.2], [0, 1.37, 2.2], [.22, 1.2, 2.2], [.27, .98, 2.2]], .016, G2, { seg: 4 });
    b.loft(spl([[1.5, .5, .9, 1.22], [.8, .62, .9, 1.2], [-.5, .68, .9, 1.15], [-2.0, .62, .85, 1.05], [-3.0, .5, .8, .96]]).map(q => fus(...q, 2.6)), 0, 0, 0, G1, { crease: 1.0 });
    /* sensor window under the chin, weapons-bay doors on the belly */
    b.ext([[.16, 0], [-.16, 0], [-.1, -.07], [.1, -.07]], .2, 0, .385, 2.95, 'g', { bevel: .01 });
    b.sym(s => {
      b.box(.4, .012, 1.8, s * .3, .168, -.1, G2);
      /* forward-swept inlet lips with the diverterless bump inside */
      const A = [[1.0, .34], [1.75, .34], [1.95, .8], [1.0, .8]], C = [[1.0, .42], [1.42, .44], [1.56, .78], [1.0, .78]], L = (t, k, dz) => { const q = S.lerp(A, C, t); return [q[1][0] + (q[2][0] - q[1][0]) * k + dz, q[1][1] + (q[2][1] - q[1][1]) * k]; };
      b.loft([{ at: s * .46, pts: A }, { at: s * 1.04, pts: C }], 0, 0, 0, G1, { axis: 'x', crease: .5 });
      b.loft([.12, .9].map(t => ({ at: s * (.46 + .58 * t), pts: [L(t, .12, -.2), L(t, .12, .012), L(t, .88, .012), L(t, .88, -.2)] })), 0, 0, 0, 'k', { axis: 'x', crease: .5 });
      b.sph(.13, s * .47, .58, 1.74, G2, { seg: 10 });
      /* trapezoid wing with leading-edge flap and flaperon; team-colour tip */
      const R = { x: s * 1.0, y: Y, z: 1.0, c: 3.05, t: .045 }, T = { x: s * 2.75, y: Y - .04, z: -1.0, c: .82, t: .045 }, K = mix(R, T, .84), K0 = mix(R, T, .06);
      foil(b, [R, K], G1, { r: [.09, .74] }); foil(b, [R, K0], G1, { r: [0, .09] }); foil(b, [K0, K], G2, { r: [0, .085] }); foil(b, [R, K0], G1, { r: [.74, 1] }); foil(b, [K0, K], G2, { r: [.745, 1] }); foil(b, [K, T], 't'); patch(foil, b, R, T, .2, .6, [.22, .56], G2);
      /* all-moving tailplanes reaching past the nozzle, canted fins with rudders */
      const SR = { x: s * .98, y: .6, z: -2.15, c: 1.75, t: .04 }, ST = { x: s * 2.05, y: .6, z: -3.2, c: .62, t: .04 }; foil(b, [SR, ST], G1); patch(foil, b, SR, ST, .2, .7, [.3, .7], G2);
      const FR = { y: .84, x: s * .7, z: -1.15, c: 1.95, t: .05 }, FT = { y: 2.02, x: s * 1.3, z: -2.3, c: .76, t: .045 }, FK = mix(FR, FT, .82); fin(b, [FR, FK], G1, { r: [0, .7] }); fin(b, [FR, FK], G2, { r: [.708, 1] }); fin(b, [FK, FT], 't'); patch(fin, b, FR, FT, .1, .3, [.2, .6], G2);
    });
    /* one big round nozzle with serrated petals */
    b.lathe([[.4, .22], [.43, 0], [.41, -.26], [.35, -.56], [.32, -.56], [.35, -.2], [.33, .1]], 0, Y, -3.2, NZ, { seg: 16, crease: .3 }); b.cyl(.31, .03, 0, Y, -3.4, glow(0xff7a30), { rx: HP, seg: 14 });
    b.meta.muzzle = [.3, .16, .5]; b.meta.muzzle2 = [-.3, .16, .5]; b.meta.mh = 2.2; b.meta.exhaust = [[0, Y, -3.8]];
  },
};
export const DRONE = {
  reaper(b) {
    const W = [0xa9b0b6, 0, 0, .3, 0, .4], W2 = [0x8d949b, 0, 0, .3, 0, .4];
    /* slender fuselage with the satcom bulge over the nose, engine cowl aft */
    b.loft(spl([[2.79, .05, -.07, -.02], [2.62, .32, -.2, .13], [2.25, .54, -.28, .37], [1.7, .62, -.3, .5], [1.1, .58, -.3, .4], [.5, .54, -.3, .28], [-.5, .54, -.3, .26], [-1.6, .52, -.28, .26], [-2.3, .44, -.22, .24], [-2.72, .28, -.13, .15]]).map(q => fus(...q, 2.2)), 0, 0, 0, W, { crease: 1.1 });
    b.loft([[-.9, .1, .2, .26], [-1.2, .22, .2, .36], [-1.9, .2, .18, .32], [-2.3, .08, .18, .24]].map(q => fus(...q, 2.6)), 0, 0, 0, W, { crease: 1 }); b.box(.16, .08, .02, 0, .29, -.99, 'k', { rx: .5 });
    b.sym(s => { b.cyl(.03, .16, s * .2, -.12, -2.56, 'm', { rz: s * 1.1, seg: 6 }); b.box(.02, .1, .14, s * .1, .5, 1.5, W2); });
    /* chin sensor ball */
    b.cyl(.13, .06, 0, -.3, 2.0, W2, { seg: 12 }); b.sph(.19, 0, -.44, 2.0, W2, { seg: 12 }); b.cyl(.09, .03, 0, -.47, 2.17, 'g', { rx: HP - .15, seg: 10 }); b.cyl(.04, .03, .1, -.38, 2.15, 'g', { rx: HP, seg: 8 });
    b.cyl(.008, .3, 0, -.05, 2.9, 'm', { rx: HP, seg: 4 }); b.box(.02, .12, .16, 0, -.36, .9, W2); b.box(.02, .12, .16, 0, .34, -.2, W2);
    b.sym(s => {
      /* long high-aspect wing with flap and aileron panels, upturned team-colour tip */
      const R = { x: 0, y: -.12, z: .42, c: .84, t: .13 }, T = { x: s * 4.5, y: .1, z: .22, c: .3, t: .11 }, K = mix(R, T, .9), K0 = mix(R, T, .08), K1 = mix(R, T, .55);
      foil(b, [R, K], W, { r: [0, .74] }); foil(b, [R, K0], W, { r: [.74, 1] }); foil(b, [K0, mix(R, T, .54)], W2, { r: [.75, 1] }); foil(b, [K1, K], W2, { r: [.75, 1] }); foil(b, [K, T, { x: s * 4.62, y: .34, z: .12, c: .16, t: .1 }], 't');
      /* V-tail */
      const VR = { x: s * .08, y: .12, z: -1.82, c: .66, t: .1 }, VT = { x: s * 1.3, y: 1.18, z: -2.24, c: .34, t: .1 }, VK = mix(VR, VT, .85); foil(b, [VR, VK], W, { r: [0, .68] }); foil(b, [mix(VR, VT, .12), VK], W2, { r: [.69, 1] }); foil(b, [VK, VT], 't');
      /* stores: guided bomb inboard, twin missile rail outboard */
      b.ext([[.2, 0], [-.3, 0], [-.24, -.14], [.14, -.14]], .04, s * 1.15, -.14, .1, W2, { bevel: .01 }); missile(b, s * 1.15, -.37, -.52, 1.1, .085, 0x596150, [[0, 3.2, .16]], W2); b.cyl(.03, .1, s * 1.15, -.37, .63, 'g', { rx: HP, seg: 6 });
      b.ext([[.2, 0], [-.3, 0], [-.24, -.14], [.14, -.14]], .04, s * 1.95, -.1, .08, W2, { bevel: .01 }); b.box(.3, .04, .5, s * 1.95, -.25, -.02, W2);
      for (const dx of [-.11, .11]) missile(b, s * 1.95 + dx, -.33, -.42, .88, .05, OD, [[.02, 2.4, .12], [.5, 2.2, .1]]);
    });
    fin(b, [{ y: -.82, x: 0, z: -2.26, c: .3, t: .1 }, { y: -.2, x: 0, z: -1.9, c: .62, t: .1 }], W);
    /* pusher propeller with spinner */
    prop(b, 0, 0, -2.84, .66, 3, .13); b.lathe([[.14, 0], [.13, -.1], [.08, -.22], [.001, -.28]], 0, 0, -2.72, W2, { seg: 10, crease: 1.2 });
    b.meta.muzzle = [1.95, -.33, .5]; b.meta.muzzle2 = [-1.95, -.33, .5]; b.meta.mh = 1.2;
  },
  wingloong(b) {
    const W = [0x7c8891, 0, 0, .3, 0, .42], W2 = [0x5f6971, 0, 0, .3, 0, .42], RD = [0xbcc2c6, 0, 0, .1, 0, .5];
    /* deep fuselage: bulbous satcom nose pinched in behind the dome, turboprop cowl aft */
    const fs = spl([[2.74, .05, .1, .18, 2.2], [2.62, .3, -.04, .38, 2.2], [2.36, .52, -.18, .58, 2.2], [1.95, .64, -.27, .7, 2.2], [1.5, .64, -.3, .66, 2.3], [1.05, .58, -.3, .48, 2.4], [.5, .54, -.3, .36, 2.6], [-.6, .54, -.3, .34, 2.6], [-1.5, .52, -.28, .34, 2.4], [-2.1, .42, -.2, .3, 2.2], [-2.46, .28, -.1, .2, 2]]);
    b.loft(fs.filter(q => q[0] >= 2.36).map(q => fus(...q)), 0, 0, 0, RD, { crease: 1.1 }); b.loft(fs.filter(q => q[0] <= 2.36).map(q => fus(...q)), 0, 0, 0, W, { crease: 1.1 });
    skin(b, fs, 2.36, 1.3, .55, PI - .55, RD, { d: .008 }); skin(b, fs, 1.29, 1.26, .5, PI - .5, W2, { d: .01 });
    /* dorsal engine intake, exhaust stubs, antennas */
    b.loft([[-.7, .1, .28, .34], [-1.0, .24, .28, .46], [-1.7, .22, .26, .44], [-2.1, .1, .22, .32]].map(q => fus(...q, 2.6)), 0, 0, 0, W, { crease: 1 }); b.box(.17, .1, .02, 0, .38, -.86, 'k', { rx: .5 });
    b.sym(s => { b.cyl(.035, .2, s * .24, -.02, -2.02, 'm', { rz: s * 1.2, rx: -.3, seg: 6 }); b.box(.02, .1, .14, s * .12, .62, 1.7, W2); });
    b.box(.02, .14, .18, 0, .41, .2, W2); b.box(.02, .12, .16, 0, -.36, .6, W2); b.cyl(.008, .3, 0, .14, 2.86, 'm', { rx: HP, seg: 4 });
    /* big electro-optical ball on a chin mount */
    b.cyl(.14, .08, 0, -.28, 1.85, W2, { seg: 12 }); b.sph(.21, 0, -.46, 1.85, W2, { seg: 12 }); b.cyl(.1, .03, 0, -.5, 2.035, 'g', { rx: HP - .2, seg: 10 }); b.cyl(.045, .03, .11, -.4, 2.02, 'g', { rx: HP, seg: 8 });
    /* belly radar fairing */
    b.loft([[.5, .1, -.36, -.28], [.2, .3, -.44, -.26], [-.5, .3, -.44, -.26], [-.8, .1, -.36, -.28]].map(q => fus(...q, 2.4, 0, 12)), 0, 0, 0, W2, { crease: 1 });
    b.sym(s => {
      /* long mid-set wing with flap and aileron panels and a tall raked winglet */
      const R = { x: 0, y: .02, z: .55, c: .84, t: .13 }, T = { x: s * 4.25, y: .15, z: .3, c: .3, t: .11 }, K0 = mix(R, T, .08), K1 = mix(R, T, .55), K = mix(R, T, .96);
      foil(b, [R, T], W, { r: [0, .74] }); foil(b, [R, K0], W, { r: [.74, 1] }); foil(b, [K0, mix(R, T, .54)], W2, { r: [.75, 1] }); foil(b, [K1, K], W2, { r: [.75, 1] }); foil(b, [K, T], W, { r: [.74, 1] });
      fin(b, [{ y: .13, x: s * 4.24, z: .3, c: .3, t: .1 }, { y: .34, x: s * 4.29, z: .2, c: .24, t: .1 }], W); fin(b, [{ y: .34, x: s * 4.29, z: .2, c: .24, t: .1 }, { y: .72, x: s * 4.4, z: .0, c: .14, t: .1 }], 't');
      /* wide V-tail with ruddervators */
      const VR = { x: s * .1, y: .2, z: -1.5, c: .76, t: .1 }, VT = { x: s * 1.3, y: 1.3, z: -2.02, c: .38, t: .1 }, VK = mix(VR, VT, .86); foil(b, [VR, VK], W, { r: [0, .66] }); foil(b, [mix(VR, VT, .1), VK], W2, { r: [.67, 1] }); foil(b, [VK, VT], 't');
      /* three pylons a side: twin small missiles on the inner pair, a single one outboard */
      [.95, 1.65, 2.35].forEach((x, i) => {
        const y = .02 + x * .03 - .045, z = .34 - x * .06;
        b.ext([[.16, 0], [-.3, 0], [-.24, -.13], [.1, -.13]], .04, s * x, y, z, W2, { bevel: .01 });
        if (i < 2) b.box(.26, .035, .44, s * x, y - .145, z - .08, W2);
        for (const dx of i < 2 ? [-.095, .095] : [0]) missile(b, s * x + dx, y - .21, z - .5, .82, .042, RD, [[.02, 2.6, .12], [.5, 2.2, .1]], 'd');
      });
    });
    fin(b, [{ y: -.88, x: 0, z: -2.2, c: .3, t: .1 }, { y: -.2, x: 0, z: -1.78, c: .68, t: .1 }], W);
    /* three-blade pusher propeller with spinner */
    prop(b, 0, .05, -2.56, .66, 3, .13); b.lathe([[.14, .1], [.13, 0], [.08, -.14], [.001, -.2]], 0, .05, -2.56, W2, { seg: 10, crease: 1.2 });
    b.meta.muzzle = [1.65, -.28, .4]; b.meta.muzzle2 = [-1.65, -.28, .4]; b.meta.mh = 1.3;
  },
  altius(b) {
    const A1 = [0xb4b9b6, 0, 0, .2, 0, .45], A2 = [0x6e757a, 0, 0, .3, 0, .45], CF = [0x202225, 0, 0, .35, 0, .4];
    /* launch-tube body: rounded seeker nose, payload and battery sections, motor cone */
    b.lathe([[.001, 1.42], [.05, 1.4], [.1, 1.33], [.13, 1.22], [.14, 1.08], [.14, -1.06], [.125, -1.24], [.09, -1.36], [.06, -1.38]], 0, 0, 0, A1, { seg: 16, crease: .8 });
    b.lathe([[.001, 1.425], [.05, 1.405], [.1, 1.335], [.132, 1.225], [.142, 1.12], [.14, 1.12]], 0, 0, 0, A2, { seg: 16, crease: .8 });
    for (const [z, w, c] of [[.72, .03, A2], [-.34, .03, A2], [-1.0, .1, CF], [.5, .012, 'k'], [-.62, .012, 'k']]) b.lathe([[.14, z], [.144, z], [.144, z - w], [.14, z - w]], 0, 0, 0, c, { seg: 16, crease: .5 });
    /* gimballed sensor ball under the nose, antennas, pitot */
    b.cyl(.06, .04, 0, -.14, .98, A2, { seg: 10 }); b.sph(.095, 0, -.21, .98, CF, { seg: 12 }); b.cyl(.05, .02, 0, -.24, 1.06, 'g', { rx: HP - .35, seg: 8 });
    b.box(.014, .1, .1, 0, .19, -.7, A2); b.box(.014, .07, .08, 0, -.17, -.2, A2); b.cyl(.005, .16, 0, .0, 1.5, 'm', { rx: HP, seg: 4 }); b.box(.1, .012, .16, 0, .141, .62, CF);
    /* pop-out wing swung out on its pivot plate: long, straight, narrow chord */
    slab(b, .2, .035, .4, 0, .15, .12, A2, { r: .015, axis: 'y' }); b.cyl(.05, .03, 0, .18, .12, CF, { seg: 10 });
    const WS = x => ({ x, y: .185 + Math.abs(x) * .012, z: .27 - Math.abs(x) * .012, c: .3 - Math.abs(x) * .05, t: .12 });
    foil(b, [-1.9, 0, 1.9].map(WS), A1, { r: [0, .72] });
    b.sym(s => { foil(b, [WS(0), WS(s * .5)], A1, { r: [.72, 1] }); foil(b, [WS(s * .5), WS(s * 1.75)], A2, { r: [.73, 1] }); foil(b, [WS(s * 1.75), WS(s * 1.9)], A1, { r: [.72, 1] }); foil(b, [WS(s * 1.9), { x: s * 1.96, y: .225, z: .22, c: .14, t: .1 }], 't'); b.box(.012, .006, .26, s * .55, .204, .13, 'k'); });
    b.sym(s => {
      /* spring-out inverted V tail */
      const VR = { x: s * .07, y: -.03, z: -.9, c: .26, t: .1 }, VT = { x: s * .62, y: -.52, z: -.98, c: .17, t: .1 }, VK = mix(VR, VT, .8); foil(b, [VR, VK], A1, { r: [0, .64] }); foil(b, [mix(VR, VT, .12), VK], A2, { r: [.65, 1] }); foil(b, [VR, mix(VR, VT, .12)], A1, { r: [.64, 1] }); foil(b, [VK, VT], 't');
      b.cyl(.03, .05, s * .1, -.07, -1.0, CF, { rx: HP, seg: 8 });
    });
    /* folding two-blade pusher propeller */
    prop(b, 0, 0, -1.42, .3, 2, .075, CF); b.lathe([[.06, .04], [.06, -.02], [.035, -.08], [.001, -.1]], 0, 0, -1.42, A2, { seg: 10, crease: 1 });
    b.meta.muzzle = [0, -.12, 1.3]; b.meta.mh = .6;
  },
  quad(b) {
    const CF = [0x17181a, 0, 0, .35, 0, .38], ALU = [0xb23a2a, 0, 0, .7, 0, .35], ZIP = 0xe8e8e2;
    /* carbon plates on standoffs, flight stack, battery under a strap, tilted camera */
    slab(b, .34, .03, .86, 0, 0, 0, CF, { r: .08, axis: 'y' }); slab(b, .3, .025, .64, 0, .135, -.02, CF, { r: .07, axis: 'y' }); for (const [x, z] of [[-1, -1], [1, -1], [-1, 1], [1, 1], [-1, 0], [1, 0]]) b.cyl(.016, .12, x * .125, .07, z * .27 - .02, ALU, { seg: 6 });
    b.box(.18, .03, .18, 0, .04, -.05, 0x1f5a34); b.box(.18, .03, .18, 0, .085, -.05, 0x24262a); b.box(.12, .05, .16, 0, .05, -.3, 'k');
    slab(b, .22, .14, .5, 0, .225, -.05, 't', { r: .035 }); b.box(.235, .15, .09, 0, .226, -.05, 'k'); b.box(.1, .06, .04, .03, .21, -.32, 0xd9a520); b.tube([[.03, .21, -.34], [.06, .14, -.42], [.04, .08, -.34]], .012, 0xb02a20, { seg: 4 });
    b.sym(s => b.box(.025, .13, .12, s * .09, .09, .4, 'k', { rx: -.45 })); slab(b, .13, .13, .1, 0, .1, .42, 0x2a2c30, { r: .03, rx: -.45 }); b.cyl(.042, .07, 0, .125, .47, 'm', { rx: HP - .45, seg: 10 }); b.cyl(.032, .012, 0, .142, .503, 'g', { rx: HP - .45, seg: 10 });
    b.tube([[.07, .15, -.34], [.08, .3, -.44], [.08, .46, -.48]], .012, 'k', { seg: 4 }); b.cyl(.035, .07, .08, .5, -.49, 0xb02a20, { seg: 8 }); b.sym(s => b.tube([[s * .1, .14, -.3], [s * .26, .26, -.42]], .006, 'k', { seg: 3, n: 1 }));
    /* warhead slung underneath on zip ties, contact wires ahead of the fuze */
    b.lathe([[.001, -.5], [.04, -.5], [.045, -.02], [.06, 0], [.115, .2], [.125, .3], [.118, .34]], 0, -.17, 0, 0x4d5a3c, { seg: 12, crease: .9 }); b.lathe([[.118, .34], [.09, .5], [.035, .78], [.03, .86], [.001, .87]], 0, -.17, 0, [0x9a8440, 0, 0, .7, 0, .35], { seg: 12, crease: .9 });
    for (let i = 0; i < 4; i++) b.box(.004, .12, .12, 0, -.17, -.44, 0x4d5a3c, { rz: i * PI / 4 });
    for (const [z, R] of [[-.3, .1], [.22, .15]]) { b.torus(R, .009, 0, -.02 - R * .55, z, ZIP, { seg: 12 }); b.box(.012, .008, .1, R * .6, .03, z, ZIP, { rz: .6, ry: .3 }); }
    b.sym(s => b.tube([[s * .02, -.17, .85], [s * .05, -.16, .98], [s * .09, -.15, 1.06]], .005, [0xb87333, 0, 0, .8, 0, .3], { seg: 3 }));
    /* arms, motors and three-blade props */
    let i = 0; for (const [x, z] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
      b.part('body'); slab(b, .1, .04, .92, x * .37, .0, z * .37, CF, { r: .015, ry: x * z * .785 });
      b.lathe([[.001, 0], [.075, 0], [.075, .02], [.06, .03], [.085, .04], [.085, .11], [.06, .13], [.001, .13]], x * .7, .02, z * .7, 'm', { axis: 'y', seg: 12, crease: .7 }); b.cyl(.087, .025, x * .7, .1, z * .7, ALU, { seg: 12 });
      b.part('rot' + i, [x * .7, .16, z * .7]); b.cyl(.025, .05, x * .7, .17, z * .7, ALU, { seg: 6 });
      for (let k = 0; k < 3; k++) b.loft([[.06, .5, .2, .6], [.35, 1, .1, .42], [.75, .95, .08, .25], [1, .4, .08, .16]].map(([r, c, t, tw]) => ({ at: r * .36, pts: naca(-c * .04 * (i & 1 ? -1 : 1), c * .1, t, 0, i & 1 ? -1 : 1, tw * (i & 1 ? 1 : -1)) })), x * .7, .17, z * .7, [0x30343a, 0, 0, .3, 0, .4], { axis: 'x', ry: k * TAU / 3, crease: 1.1 });
      i++;
    }
    b.meta.mh = .6;
  },
  shahed(b) {
    const C = [0xc8c4b4, 0, 0, .1, 0, .5], C2 = [0xa9a696, 0, 0, .1, 0, .5], Y = .06;
    /* round central body with a darker nose cap, blended into the delta */
    const fz = [[1.93, .03], [1.84, .2], [1.62, .36], [1.3, .48], [.8, .56], [0, .58], [-.9, .56], [-1.3, .48], [-1.48, .38]];
    const fd = spl(fz); b.loft(fd.filter(q => q[0] >= 1.62).map(([z, d]) => fus(z, d, Y - d / 2, Y + d / 2, 2, 0, 16)), 0, 0, 0, C2, { crease: 1.1 }); b.loft(fd.filter(q => q[0] <= 1.62).map(([z, d]) => fus(z, d, Y - d / 2, Y + d / 2, 2, 0, 16)), 0, 0, 0, C, { crease: 1.1 });
    const D = x => ({ x, y: Y - .02, ...(Math.abs(x) < .3 ? { z: 1.3 - Math.abs(x) * 1.1, t: .1 - Math.abs(x) * .09 } : Math.abs(x) < .52 ? { z: .97 - (Math.abs(x) - .3) * 1.6, t: .073 - (Math.abs(x) - .3) * .06 } : { z: .62 - (Math.abs(x) - .52) * 1.42, t: .06 }) }), DS = x => { const q = D(x); q.c = q.z + 1.32; return q; };
    b.loft([-1.4, -1.16].map(x => DS(x)).map(w => ({ at: w.x, pts: naca(w.z, w.c, w.t, w.y) })), 0, 0, 0, 't', { axis: 'x', crease: 1.1 }); b.loft([1.16, 1.4].map(x => DS(x)).map(w => ({ at: w.x, pts: naca(w.z, w.c, w.t, w.y) })), 0, 0, 0, 't', { axis: 'x', crease: 1.1 });
    foil(b, [-1.16, -.52, -.3, 0, .3, .52, 1.16].map(DS), C);
    b.sym(s => {
      /* elevon seams, tip fins above and below */
      b.box(.6, .008, .012, s * .82, Y + .012, -1.06, 'k'); b.box(.012, .008, .26, s * .5, Y + .012, -1.19, 'k');
      fin(b, [{ y: -.34, x: s * 1.4, z: -.9, c: .4, t: .07 }, { y: Y, x: s * 1.4, z: -.56, c: .78, t: .07 }, { y: .38, x: s * 1.4, z: -.86, c: .46, t: .07 }, { y: .52, x: s * 1.4, z: -.96, c: .36, t: .07 }], C);
      /* flat-four engine: cylinder heads, exhaust stubs */
      slab(b, .18, .13, .18, s * .2, Y, -1.45, 'm', { r: .03, axis: 'x' }); for (let i = 0; i < 4; i++) b.box(.19, .14, .012, s * .21, Y, -1.51 + i * .04, 'k'); b.cyl(.025, .2, s * .26, Y - .12, -1.5, 'd', { rx: .5, seg: 6 });
    });
    b.cyl(.1, .16, 0, Y, -1.52, 'm', { rx: HP, seg: 10 }); b.cyl(.006, .2, 0, Y, 2.0, 'm', { rx: HP, seg: 4 }); for (const [x, z] of [[-.08, .5], [.08, .5], [-.08, .3], [.08, .3]]) b.cyl(.045, .02, x, Y + .29, z, C2, { seg: 8 }); b.box(.02, .08, .14, 0, Y + .32, -.5, C2);
    /* two-blade wooden pusher prop */
    prop(b, 0, Y, -1.64, .46, 2, .1, [0x7a5a34, 0, 0, .1, 0, .5]); b.lathe([[.06, .04], [.06, -.03], [.03, -.08], [.001, -.09]], 0, Y, -1.64, 'm', { seg: 8 });
    b.meta.mh = .7;
  },
};
/* ---------------- large aircraft, modelled at game scale ---------------- */
export const PLANE = {
  ac130(b) {
    const G = [0x4a4f55, 0, 0, .3, 0, .5], G2 = [0x3b4045, 0, 0, .3, 0, .5], GK = [0x26292d, 0, 0, .2, 0, .6];
    /* Hercules fuselage: blunt drooped radome, stepped flight deck, constant barrel, upswept tail with the ramp */
    const fs = spl([[4.25, .12, .36, .5, 2], [4.12, .5, .2, .7, 2.2], [3.85, .86, .08, .92, 2.4], [3.5, 1.12, .02, 1.16, 2.4], [3.1, 1.24, 0, 1.3, 2.5], [2.6, 1.28, 0, 1.34, 2.6], [-1.0, 1.28, 0, 1.34, 2.6], [-1.8, 1.24, .12, 1.34, 2.5], [-2.6, 1.04, .42, 1.34, 2.3], [-3.4, .74, .78, 1.33, 2.2], [-4.0, .46, 1.0, 1.3, 2], [-4.45, .16, 1.12, 1.26, 2]]);
    b.loft(fs.filter(q => q[0] >= 3.85).map(q => fus(...q, 0, 20)), 0, 0, 0, GK, { crease: 1.1 }); b.loft(fs.filter(q => q[0] <= 3.85).map(q => fus(...q, 0, 20)), 0, 0, 0, G, { crease: 1.1 });
    /* wraparound flight-deck glazing in framed panes, lower quarter windows */
    skin(b, fs, 3.74, 3.3, .34, PI - .34, 'g'); for (const a of [HP, HP - .42, HP + .42, HP - .84, HP + .84]) skin(b, fs, 3.76, 3.28, a - .035, a + .035, G, { d: .022 }); skin2(b, fs, 3.7, 3.4, -.02, .2, 'g');
    /* ramp seams under the tail, crew door, wheel-well sponsons */
    skin(b, fs, -1.5, -3.6, -HP - .5, -HP + .5, G2, { d: .008 }); skin(b, fs, 2.75, 2.35, PI - .55, PI + .2, G2, { d: .008 });
    b.sym(s => b.loft(spl([[1.15, .1, .1, .32, .58], [.75, .36, .0, .56, .62], [-.7, .36, .0, .56, .62], [-1.2, .1, .12, .36, .58]], 2).map(([z, w, yb, yt, cx]) => ({ at: z, pts: S.rr(w, yt - yb, .12, (yt + yb) / 2, s * cx) })), 0, 0, 0, G, { crease: 1 }));
    /* high straight wing: constant centre section, tapered outer panels, flaps and ailerons */
    const WS = x => { const a = Math.abs(x), u = Math.max(0, (a - 2.0) / 3.8); return { x, y: 1.43 + a * .024, z: 1.2 - u * .2, c: 1.5 - u * .8, t: .16 - u * .04 }; };
    foil(b, [-5.8, -2, 0, 2, 5.8].map(WS), G); b.loft(spl([[1.6, .5, 1.25, 1.36], [1.2, .86, 1.25, 1.52], [.4, .92, 1.25, 1.57], [-.3, .8, 1.25, 1.48], [-.9, .4, 1.25, 1.38]], 2).map(q => fus(...q, 3, 0, 14)), 0, 0, 0, G, { crease: 1.1 });
    b.sym(s => { patch(foil, b, WS(s * .7), WS(s * 2), 0, 1, [.72, 1], G2); patch(foil, b, WS(s * 2), WS(s * 5.8), 0, .42, [.72, 1], G2); patch(foil, b, WS(s * 2), WS(s * 5.8), .44, .97, [.74, 1], G2); foil(b, [WS(s * 5.8), { x: s * 5.88, y: 1.57, z: .92, c: .5, t: .08 }], G); b.box(.03, .03, .06, s * 5.88, 1.57, .7, s > 0 ? RED : GRN); });
    /* four turboprops: slim nacelles slung under the wing with chin intakes, six-blade propellers */
    [1.5, 2.95, -1.5, -2.95].forEach((x, i) => {
      b.part('body'); const y = 1.2 + Math.abs(x) * .024;
      b.lathe([[.15, 2.0], [.2, 1.9], [.24, 1.55], [.25, 1.1], [.24, .6], [.17, .1], [.07, -.25], [.001, -.3]], x, y, 0, G, { seg: 14, crease: .9 });
      b.loft([[1.96, .14, -.32, -.2], [1.7, .22, -.36, -.12], [1.1, .2, -.33, -.1], [.6, .1, -.26, -.1]].map(([z, w, yb, yt]) => fus(z, w, y + yb, y + yt, 2.6, x, 12)), 0, 0, 0, G, { crease: 1 }); b.box(.12, .08, .02, x, y - .27, 1.965, 'k');
      b.cyl(.07, .3, x, y - .22, .2, GK, { rx: HP - .2, seg: 8 });
      prop(b, x, y, 2.04, .64, 6, .17, BLD, i ? 'prop' + (i + 1) : 'prop'); b.lathe([[.15, -.05], [.14, .06], [.08, .22], [.001, .28]], x, y, 2.04, GK, { seg: 12, crease: 1.2 });
    });
    b.part('body');
    /* tail: dorsal fillet, tall fin with rudder, tailplane with elevators, black de-icing boots */
    b.ext([[-1.1, 1.3], [-2.75, 1.86], [-2.75, 1.3]], .07, 0, 0, 0, G, { bevel: .02 });
    const FR = { y: 1.28, x: 0, z: -2.4, c: 1.95, t: .1 }, FT = { y: 3.3, x: 0, z: -3.52, c: .9, t: .1 }, FK = mix(FR, FT, .88); fin(b, [FR, FK], G, { r: [.06, .64] }); fin(b, [FR, FK], GK, { r: [0, .06] }); fin(b, [FR, FK], G2, { r: [.645, 1] }); fin(b, [FK, mix(FR, FT, .95)], 't'); fin(b, [mix(FR, FT, .95), FT], G);
    const TS = x => ({ x, y: 1.38, z: -3.12 - Math.abs(x) * .17, c: 1.2 - Math.abs(x) * .26, t: .1 }); foil(b, [-2.45, 0, 2.45].map(TS), G, { r: [.07, 1] }); foil(b, [-2.45, 0, 2.45].map(TS), GK, { r: [0, .07] }); b.sym(s => patch(foil, b, TS(s * .3), TS(s * 2.45), 0, .96, [.66, 1], G2));
    /* port-side battery: 30 mm cannon ahead of the wheel well, 105 mm howitzer in the aft door */
    skin(b, fs, 1.72, 1.3, -.2, .34, 'k', { d: .008 }); b.lathe([[.085, 0], [.085, .16], [.05, .2], [.05, .3], [.03, .32], [.03, .86], [.04, .88], [.04, .96], [.018, .96]], .58, .62, 1.5, GK, { axis: 'x', rz: -.12, seg: 8, metal: .7 }); slab(b, .2, .26, .3, .62, .64, 1.5, G2, { r: .05, axis: 'x' });
    skin(b, fs, -1.35, -2.0, -.34, .42, 'k', { d: .008 }); slab(b, .3, .4, .42, .6, .68, -1.68, G2, { r: .06, axis: 'x' });
    b.lathe([[.12, 0], [.12, .2], [.075, .24], [.07, .62], [.06, .64], [.058, 1.12], [.075, 1.14], [.075, 1.26], [.04, 1.26]], .55, .68, -1.68, GK, { axis: 'x', rz: -.14, seg: 10, metal: .7 });
    /* sensor turrets under the nose and the port sponson, satcom hump, antennas, wing racks with small bombs */
    for (const [x, y, z] of [[-.22, .05, 3.35], [.66, .02, .95]]) { b.cyl(.1, .06, x, y + .02, z, G2, { seg: 10 }); b.sph(.14, x, y - .1, z, GK, { seg: 10 }); b.cyl(.06, .02, x + (x > 0 ? .1 : 0), y - .13, z + (x > 0 ? .06 : .12), 'g', { rx: HP - .2, ry: x > 0 ? .9 : 0, seg: 8 }); }
    b.lathe([[.001, 0], [.3, 0], [.3, .06], [.2, .11], [.001, .12]], 0, 1.32, 2.6, G2, { axis: 'y', seg: 14 }); b.box(.03, .16, .26, 0, 1.4, -.9, G2); b.box(.03, .16, .26, 0, 1.4, -1.9, G2); antenna(b, 0, 1.3, 2.0, .3);
    b.sym(s => { const w = WS(s * 4.0); b.ext([[.2, 0], [-.3, 0], [-.24, -.14], [.14, -.14]], .05, s * 4.0, w.y - .06, w.z - .45, G2, { bevel: .01 }); b.box(.3, .04, .5, s * 4.0, w.y - .22, w.z - .5, G2); for (const dx of [-.1, .1]) missile(b, s * 4.0 + dx, w.y - .3, w.z - .85, .7, .05, GK, [[0, 2.6, .14]], G2); });
    b.box(.03, .03, .06, 0, 1.3, -4.47, [0xfff2c0, 0, 0, 0, 1, .3]);
    b.meta.muzzle = [.55 + 1.26 * Math.cos(.14), .68 - 1.26 * Math.sin(.14), -1.68]; b.meta.muzzleB = [.58 + .96 * Math.cos(.12), .62 - .96 * Math.sin(.12), 1.5]; b.meta.mh = 2.4;
  },
  c17(b) {
    const L1 = [0x929aa1, 0, 0, .3, 0, .5], L2 = [0x7b838a, 0, 0, .3, 0, .5], L3 = [0x676e75, 0, 0, .3, 0, .5], NZ = [0x3e4246, 0, 0, .85, 0, .4];
    /* fat fuselage: drooped nose with a darker radome, long hold, flat upswept tail carrying the ramp */
    const fs = spl([[4.6, .1, .46, .58, 2], [4.46, .5, .3, .82, 2.2], [4.15, .92, .14, 1.08, 2.3], [3.75, 1.2, .05, 1.3, 2.4], [3.25, 1.36, .01, 1.42, 2.5], [2.7, 1.42, 0, 1.46, 2.6], [-1.4, 1.42, 0, 1.46, 2.6], [-2.2, 1.36, .14, 1.46, 2.5], [-3.0, 1.12, .5, 1.44, 2.4], [-3.7, .74, .86, 1.42, 2.2], [-4.15, .4, 1.1, 1.38, 2], [-4.35, .16, 1.2, 1.34, 2]]);
    b.loft(fs.filter(q => q[0] >= 4.15).map(q => fus(...q, 0, 20)), 0, 0, 0, L3, { crease: 1.1 }); b.loft(fs.filter(q => q[0] <= 4.15).map(q => fus(...q, 0, 20)), 0, 0, 0, L1, { crease: 1.1 });
    /* flight-deck windows with posts, eyebrow panes, crew and troop doors, ramp and pressure-door seams */
    skin(b, fs, 4.06, 3.72, .46, PI - .46, 'g'); for (const a of [HP, HP - .36, HP + .36, HP - .72, HP + .72]) skin(b, fs, 4.08, 3.7, a - .03, a + .03, L1, { d: .022 }); skin2(b, fs, 3.66, 3.5, .95, 1.25, 'g');
    skin(b, fs, 3.1, 2.7, PI - .3, PI + .5, L2, { d: .006 }); skin2(b, fs, -1.5, -1.9, -.4, .3, L2, { d: .006 }); skin(b, fs, -1.9, -3.75, -HP - .55, -HP + .55, L2, { d: .008 }); skin(b, fs, -2.9, -2.93, -HP - .56, -HP + .56, L3, { d: .012 });
    b.sym(s => {
      /* gear sponsons */
      b.loft(spl([[1.25, .12, .08, .4, .62], [.8, .5, -.06, .66, .68], [-1.3, .5, -.06, .66, .68], [-2.0, .12, .12, .44, .62]], 2).map(([z, w, yb, yt, cx]) => ({ at: z, pts: S.rr(w, yt - yb, .16, (yt + yb) / 2, s * cx) })), 0, 0, 0, L1, { crease: 1 });
      /* swept high wing with anhedral: slats, flaps, ailerons, tall winglet */
      const WS = x => { const a = Math.abs(x), u = a / 4.5, k = Math.min(1, a / 1.7); return { x, y: 1.52 - u * .3, z: 1.6 - a * .53, c: a < 1.7 ? 2.0 - k * .75 : 1.25 - (a - 1.7) / 2.8 * .75, t: .13 - u * .03 }; };
      const A = WS(0), K = WS(s * 1.7), T = WS(s * 4.5); foil(b, [A, K, T], L1, { r: [.08, .72] }); foil(b, [A, K, T], L2, { r: [0, .08] }); foil(b, [A, WS(s * .7)], L1, { r: [.72, 1] }); foil(b, [WS(s * .7), K], L2, { r: [.725, 1] }); foil(b, [K, mix(K, T, .6)], L2, { r: [.725, 1] }); foil(b, [mix(K, T, .61), mix(K, T, .97)], L3, { r: [.74, 1] }); foil(b, [mix(K, T, .97), T], L1, { r: [.72, 1] });
      fin(b, [{ y: T.y - .03, x: s * 4.48, z: T.z - .04, c: .46, t: .09 }, { y: T.y + .2, x: s * 4.54, z: T.z - .2, c: .36, t: .08 }, { y: T.y + .62, x: s * 4.68, z: T.z - .5, c: .2, t: .08 }], L1); b.box(.03, .03, .06, s * 4.53, T.y, T.z + .02, s > 0 ? RED : GRN);
      /* flap-track fairings */
      for (const x of [1.1, 2.1, 3.0]) { const w = WS(s * x); b.loft([[.1, .04, -.12, -.04], [-.2, .1, -.2, -.02], [-.6, .1, -.2, -.02], [-.86, .03, -.1, -.04]].map(([z, d, yb, yt]) => fus(w.z - w.c + .6 + z, d, w.y + yb, w.y + yt, 2.4, s * x, 10)), 0, 0, 0, L2, { crease: 1 }); }
      /* four turbofans on forward-swept pylons: fan cowl, core and plug */
      for (const x of [1.5, 2.7]) {
        const w = WS(s * x), y = w.y - .46, z = w.z + .35, px = s * x;
        b.lathe([[.2, .5], [.215, .54], [.245, .5], [.265, .3], [.265, -.1], [.235, -.42], [.21, -.44]], px, y, z, L1, { seg: 16, crease: .7 }); b.lathe([[.2, .5], [.19, .2], [.19, -.3]], px, y, z, L3, { seg: 16, crease: .7 });
        b.cyl(.19, .02, px, y, z + .3, 'k', { rx: HP, seg: 14 }); b.lathe([[.001, .44], [.05, .38], [.08, .3]], px, y, z, L3, { seg: 10, crease: 1.2 });
        b.lathe([[.21, -.4], [.17, -.44], [.15, -.7], [.11, -.84], [.1, -.84]], px, y, z, NZ, { seg: 14, crease: .7 }); b.lathe([[.09, -.8], [.05, -.96], [.001, -1.04]], px, y, z, NZ, { seg: 10, crease: 1.2 });
        b.ext([[z + .32, y + .24], [w.z - .1, w.y - .02], [w.z - .75, w.y - .02], [z - .5, y + .2], [z - .3, y + .1]], .07, px, 0, 0, L1, { bevel: .02 });
      }
    });
    /* wing box fairing */
    b.loft(spl([[2.1, .5, 1.36, 1.48], [1.6, .96, 1.36, 1.62], [.7, 1.06, 1.36, 1.66], [-.3, .96, 1.36, 1.6], [-1.2, .6, 1.36, 1.5], [-1.8, .3, 1.36, 1.46]], 2).map(q => fus(...q, 3, 0, 14)), 0, 0, 0, L1, { crease: 1.1 });
    /* T-tail: swept fin with a team flash, bullet fairing, swept tailplane with elevators */
    b.ext([[-1.5, 1.44], [-2.8, 1.84], [-2.8, 1.44]], .08, 0, 0, 0, L1, { bevel: .02 });
    const FR = { y: 1.4, x: 0, z: -2.35, c: 1.85, t: .11 }, FT = { y: 3.0, x: 0, z: -3.62, c: 1.2, t: .1 }; fin(b, [FR, FT], L1, { r: [0, .66] }); fin(b, [FR, FT], L2, { r: [.665, 1] }); patch(fin, b, FR, FT, .7, .8, [.04, .64], 't');
    const TS = x => ({ x, y: 3.0, z: -3.42 - Math.abs(x) * .42, c: 1.1 - Math.abs(x) * .36, t: .1 }); foil(b, [-1.75, 0, 1.75].map(TS), L1, { r: [0, .68] }); b.sym(s => { foil(b, [TS(s * .12), TS(s * 1.7)], L2, { r: [.685, 1] }); foil(b, [TS(0), TS(s * .12)], L1, { r: [.68, 1] }); foil(b, [TS(s * 1.7), TS(s * 1.75)], L1, { r: [.68, 1] }); });
    b.lathe([[.001, .5], [.07, .36], [.11, .1], [.11, -.7], [.06, -1.1], [.001, -1.25]], 0, 3.0, -3.6, L1, { seg: 12, crease: 1 });
    /* refuelling receptacle, antennas, beacons */
    b.box(.16, .012, .4, 0, 1.47, 3.0, L3); b.box(.03, .14, .24, 0, 1.52, 2.5, L2); b.box(.03, .14, .24, 0, -.06, 2.0, L2); b.box(.03, .14, .24, 0, 1.5, -1.9, L2); b.box(.03, .03, .06, 0, 3.12, -3.4, RED);
    b.meta.mh = 2.6;
  },
  jiutian(b) {
    const J1 = [0x7d8891, 0, 0, .3, 0, .48], J2 = [0x626c74, 0, 0, .3, 0, .48], J3 = [0xa3aaae, 0, 0, .1, 0, .5], NZ = [0x3e4246, 0, 0, .85, 0, .4];
    /* windowless fuselage: rounded nose with a lighter radome, slab-sided hold, tapered tail */
    const fs = spl([[4.3, .1, .62, .74, 2], [4.15, .46, .44, .98, 2.2], [3.8, .84, .3, 1.24, 2.4], [3.3, 1.08, .22, 1.42, 2.6], [2.6, 1.2, .2, 1.5, 3], [-1.6, 1.2, .2, 1.5, 3], [-2.4, 1.08, .34, 1.48, 2.8], [-3.2, .8, .62, 1.44, 2.6], [-3.8, .54, .86, 1.4, 2.4], [-4.1, .3, 1.0, 1.34, 2.2]]);
    b.loft(fs.filter(q => q[0] >= 3.8).map(q => fus(...q, 0, 20)), 0, 0, 0, J3, { crease: 1.1 }); b.loft(fs.filter(q => q[0] <= 3.8).map(q => fus(...q, 0, 20)), 0, 0, 0, J1, { crease: 1.1 });
    /* satcom hump over the nose, access panels, chin sensor ball */
    b.loft(spl([[3.7, .3, 1.1, 1.26], [3.3, .66, 1.2, 1.62], [2.7, .74, 1.3, 1.76], [2.0, .64, 1.3, 1.68], [1.5, .3, 1.3, 1.54]], 2).map(q => fus(...q, 2.2, 0, 14)), 0, 0, 0, J3, { crease: 1.1 });
    skin2(b, fs, 3.2, 2.5, -.3, .5, J2, { d: .006 }); skin2(b, fs, -1.9, -2.6, -.3, .5, J2, { d: .006 });
    b.cyl(.13, .08, 0, .3, 3.5, J2, { seg: 12 }); b.sph(.18, 0, .16, 3.5, J2, { seg: 12 }); b.cyl(.09, .03, 0, .12, 3.66, 'g', { rx: HP - .2, seg: 10 });
    /* belly hive module: rows of open launch cells on both flanks and underneath */
    b.loft([[2.25, .7, -.02, .3], [1.95, 1.34, -.3, .42], [-1.65, 1.34, -.3, .42], [-2.05, .7, -.02, .3]].map(([z, w, yb, yt]) => ({ at: z, pts: S.rr(w, yt - yb, .07, (yt + yb) / 2, 0, 2) })), 0, 0, 0, J2, { crease: .8 });
    for (let i = 0; i < 9; i++) { const z = 1.6 - i * .385; b.sym(s => { for (const y of [.2, -.07]) { b.box(.02, .2, .3, s * .664, y, z, 'k'); b.box(.03, .05, .3, s * .668, y - .12, z, J1); } }); for (const x of [-.4, 0, .4]) b.box(.3, .02, .3, x, -.294, z, 'k'); }
    b.sym(s => { b.box(.03, .56, .03, s * .668, .06, 1.8, J1); b.box(.03, .56, .03, s * .668, .06, -1.67, J1); });
    /* long straight high wing: flaps, ailerons, raked team tips; two store pylons a side */
    const WS = x => { const a = Math.abs(x), u = a / 6; return { x, y: 1.58 + a * .02, z: .95 - a * .045, c: 1.36 - u * .78, t: .15 - u * .04 }; };
    foil(b, [-6, 0, 6].map(WS), J1, { r: [0, .72] }); b.loft(spl([[1.5, .5, 1.4, 1.5], [1.0, .9, 1.4, 1.7], [.3, .96, 1.4, 1.74], [-.5, .8, 1.4, 1.62], [-1.2, .4, 1.4, 1.5]], 2).map(q => fus(...q, 3, 0, 14)), 0, 0, 0, J1, { crease: 1.1 });
    b.sym(s => {
      foil(b, [WS(0), WS(s * .6)], J1, { r: [.72, 1] }); foil(b, [WS(s * .6), WS(s * 3.2)], J2, { r: [.725, 1] }); foil(b, [WS(s * 3.25), WS(s * 5.7)], J2, { r: [.74, 1] }); foil(b, [WS(s * 5.7), WS(s * 6)], J1, { r: [.72, 1] }); foil(b, [WS(s * 3.2), WS(s * 3.25)], J1, { r: [.72, 1] });
      foil(b, [WS(s * 6), { x: s * 6.1, y: 1.74, z: .6, c: .4, t: .09 }], 't'); b.box(.03, .03, .06, s * 6.1, 1.74, .5, s > 0 ? RED : GRN);
      for (const x of [2.0, 3.3]) { const w = WS(s * x); b.ext([[.2, 0], [-.4, 0], [-.32, -.16], [.12, -.16]], .05, s * x, w.y - .07, w.z - .3, J2, { bevel: .01 }); missile(b, s * x, w.y - .33, w.z - 1.0, 1.3, .08, J3, [[0, 2.6, .14], [.45, 3.6, .1]], J2); }
      /* H-tail: endplate fins with rudders on a wide tailplane */
      const FR = { y: .86, x: s * 1.9, z: -3.52, c: .8, t: .09 }, FM = { y: 1.3, x: s * 1.9, z: -3.3, c: 1.1, t: .09 }, FT = { y: 2.5, x: s * 1.9, z: -3.82, c: .62, t: .08 }, FK = mix(FM, FT, .82);
      fin(b, [FR, FM], J1); fin(b, [FM, FK], J1, { r: [0, .66] }); fin(b, [FM, FK], J2, { r: [.665, 1] }); fin(b, [FK, FT], 't');
    });
    const TS = x => ({ x, y: 1.3, z: -3.25 - Math.abs(x) * .04, c: 1.1 - Math.abs(x) * .06, t: .1 }); foil(b, [-1.9, 0, 1.9].map(TS), J1, { r: [0, .68] }); b.sym(s => { foil(b, [TS(s * .3), TS(s * 1.84)], J2, { r: [.685, 1] }); foil(b, [TS(0), TS(s * .3)], J1, { r: [.68, 1] }); });
    /* single turbofan on a pylon above the rear fuselage */
    b.lathe([[.27, .7], [.29, .76], [.33, .7], [.36, .4], [.36, -.2], [.32, -.62], [.28, -.66]], 0, 2.16, -1.9, J1, { seg: 18, crease: .7 }); b.lathe([[.27, .7], [.26, .3], [.26, -.4]], 0, 2.16, -1.9, J2, { seg: 18, crease: .7 });
    b.cyl(.26, .02, 0, 2.16, -1.48, 'k', { rx: HP, seg: 16 }); b.lathe([[.001, .62], [.07, .54], [.11, .42]], 0, 2.16, -1.9, J2, { seg: 10, crease: 1.2 });
    b.lathe([[.28, -.6], [.23, -.68], [.2, -1.0], [.15, -1.16], [.13, -1.16]], 0, 2.16, -1.9, NZ, { seg: 16, crease: .7 }); b.lathe([[.12, -1.1], [.06, -1.3], [.001, -1.4]], 0, 2.16, -1.9, NZ, { seg: 10, crease: 1.2 });
    b.ext([[-1.25, 2.0], [-1.6, 1.42], [-2.75, 1.4], [-2.5, 2.0]], .16, 0, 0, 0, J1, { bevel: .04 });
    b.box(.03, .16, .26, 0, 1.56, -.9, J2); b.box(.03, .14, .24, 0, .12, 2.9, J2); antenna(b, 0, 1.72, 2.4, .3); b.box(.03, .03, .06, 0, 1.36, -4.12, [0xfff2c0, 0, 0, 0, 1, .3]);
    b.meta.muzzle = [0, -.3, .5]; b.meta.mh = 2.5;
  },
};
/* shared with the national aircraft in nations.js */
export { naca, foil, fin, fus, slab, skin, skin2, tyre, missile, rocketPod, rotor, tailRotor, prop, spl, lens, mix, BLD, glow };
