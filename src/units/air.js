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
function prop(b, x, y, z, R, n, c, col = BLD) {
  b.part('prop', [x, y, z]);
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
