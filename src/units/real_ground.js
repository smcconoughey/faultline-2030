/* Vehicles redrawn from photographs and measurements; loaded after east_ground.js and west_ground.js and replaces the ones of the same name. */
import { HP } from '../util.js';
import { TANK } from './armor.js';
import { bar } from './wheeled.js';
import { cv, cvm } from './west_kit.js';
import { PD, PDD, IRON, LAMP, flat, chunk, blk, plate, bx, trk, lid, deck, tail, hook, whip, cannon } from './east_kit.js';

const DG = [0x141a1e, 0, 0, .8, 0, .12], RG = flat(0x515c46, .5, .35), RADAR = [0x2a3236, 0, 0, .3, 0, .4];

Object.assign(TANK, {
  /* T-14: hull 8.7 m by 3.9 over the side armour, 1.8 to the deck; turret casing four fifths of the hull's width, 2.7 to the roof, with a
     thin bustle hung over the engine deck. Seven wheels, two hatches under the gun, five launch tubes low on each side, no fume extractor. */
  t14(b) {
    trk(b, 2.42, 5.92, .84, 7, .46, { sk: 1, r: .3 });
    const W = 1.0, O = 1.5, X = 1.6, Y = 1.43;
    blk(b, [[W, .36, -3.25], [W, .36, 2.65], [W, .6, 3.16], [W, .92, 3.36], [W, 1.02, 3.3], [W, Y - .03, 1.86], [W, Y - .03, -3.36], [W, .72, -3.45]], 'p', .04);
    /* glacis in broad flat plates, driver's camera, dozer blade folded under the nose */
    const gy = z => Y - .03 - (z - 1.86) * (Y - 1.05) / 1.44, ga = Math.atan2(Y - 1.05, 1.44); for (const s of [-1, 1]) for (const [z, d] of [[2.2, .6], [2.86, .62]]) bx(b, .92, .05, d, s * .49, gy(z) + .02, z, 'p', .018, { rx: ga }); bx(b, .26, .13, .24, .05, gy(2.0) + .08, 2.02, PD, .03); b.box(.18, .06, .02, .05, gy(2.0) + .09, 2.145, DG, { bevel: 0 });
    bx(b, 1.7, .3, .05, 0, .66, 3.3, PDD, .015, { rx: -.62 }); for (const s of [-1, 1]) hook(b, s * .62, .82, 3.38);
    for (const s of [-1, 1]) {
      /* long armour box over the front two thirds, blunt wedge nose, five bolted-on panels */
      plate(b, [[3.45, .78], [3.45, 1.03], [3.04, 1.35], [2.6, Y], [-1.0, Y], [-1.0, .66], [3.2, .66]], s * (W - .02), s * O, 'p', .035);
      const zs = [2.92, 2.2, 1.42, .62, -.2, -1.0]; for (let i = 0; i < 5; i++) plate(b, [[zs[i] - .012, .41], [zs[i] - .012, Y - .05], [zs[i + 1] + .012, Y - .05], [zs[i + 1] + .012, .41]], s * O, s * X, 'p', .022);
      plate(b, [[3.38, .8], [3.38, 1.0], [3.0, 1.3], [2.93, 1.34], [2.93, .43], [3.02, .46]], s * O, s * X, 'p', .022); for (const z of zs.slice(1, 5)) for (const y of [.62, 1.2]) b.box(.03, .07, .05, s * (X + .005), y, z, PDD, { bevel: 0 });
      bx(b, .44, .02, 2.9, s * 1.27, Y + .012, .75, PD, .01); b.box(.02, .012, 3.3, s * 1.03, Y + .012, .8, 'k', { bevel: 0 });
      /* lamps in the nose of each box behind a guard, tail lamps */
      { const q = [s * 1.26, 1.24, 3.17]; bx(b, .4, .14, .16, q[0], q[1], q[2], PDD, .03, { rx: .3 }); for (const k of [-.1, .1]) b.box(.15, .075, .03, q[0] + k, q[1] + .005, q[2] + .085, LAMP, { bevel: 0, rx: .3 }); bar(b, [q[0] - .2, q[1] - .03, q[2] + .1], [q[0] - .2, q[1] + .12, q[2] + .06], .012, 'd', 4); bar(b, [q[0] + .2, q[1] - .03, q[2] + .1], [q[0] + .2, q[1] + .12, q[2] + .06], .012, 'd', 4); bar(b, [q[0] - .2, q[1] + .12, q[2] + .06], [q[0] + .2, q[1] + .12, q[2] + .06], .012, 'd', 4); }
      /* engine end: sponson, exhaust box, slat screens standing off the side, fuel boxes at the corners */
      plate(b, [[-1.0, .98], [-1.0, Y - .02], [-3.4, Y - .02], [-3.42, 1.0], [-3.2, .9]], s * (W - .02), s * 1.42, 'p', .03); plate(b, [[-1.0, .5], [-1.0, .98], [-2.9, .98], [-2.7, .5]], s * 1.36, s * 1.42, PDD, .015);
      bx(b, .16, .26, .74, s * 1.5, 1.22, -1.5, PD, .03); b.box(.02, .17, .6, s * 1.585, 1.22, -1.5, 'k', { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.03, .02, .6, s * 1.592, 1.155 + i * .045, -1.5, PDD, { bevel: 0, rz: s * .5 });
      for (let i = 0; i < 8; i++) b.box(.022, .03, 1.36, s * 1.6, .5 + i * .118, -2.66, IRON, { bevel: 0 }); b.box(.022, .03, .86, s * 1.6, .5, -1.52, IRON, { bevel: 0 }); for (let i = 1; i < 5; i++) b.box(.022, .03, .86, s * 1.6, .5 + i * .118, -1.52, IRON, { bevel: 0 }); for (const z of [-2.04, -2.66, -3.28]) { b.box(.03, .86, .035, s * 1.59, .91, z, 'd', { bevel: 0 }); bar(b, [s * 1.42, 1.1, z], [s * 1.59, 1.1, z], .014, 'd', 4); }
      bx(b, .44, .14, 1.02, s * 1.2, Y + .05, -2.84, 'p', .03); b.box(.46, .012, .012, s * 1.2, Y + .075, -2.84, 'k', { bevel: 0 }); bx(b, .4, .09, .5, s * 1.2, Y + .03, -1.9, PD, .025); tail(b, s * 1.24, 1.18, -3.43, .22); hook(b, s * .62, .62, -3.46);
      /* the two hatches lie in front of the turret, periscopes ahead of them */
      lid(b, s * .56, Y - .035, 1.3, .27); for (const k of [-1, 0, 1]) b.box(.15, .07, .06, s * .56 + k * .18, Y + .015, 1.64 - Math.abs(k) * .05, DG, { ry: k * .4, bevel: 0 });
    }
    deck(b, 1.5, .42, 0, Y - .02, -3.08, 4); deck(b, .7, .5, -.42, Y - .02, -2.46, 4); deck(b, .7, .5, .42, Y - .02, -2.46, 4); b.box(1.9, .5, .03, 0, 1.02, -3.46, PDD, { bevel: 0 }); bx(b, .62, .34, .08, 0, 1.02, -3.5, PD, .02); for (const s of [-1, 1]) bx(b, .3, .34, .08, s * .64, 1.02, -3.5, PD, .02);

    /* turret: armour drum inside a faceted sheet casing whose widest line runs a third of the way up */
    const T = -.12; b.part('turret', [0, Y, T]); b.lathe([[1.0, 0], [1.0, .1], [.9, .3], [.001, .3]], 0, Y - .02, T, PDD, { axis: 'y', seg: 26 });
    const ym = 1.76, yr = 2.14, M = [[.22, .94], [.7, .74], [1.23, .02], [1.23, -.52], [.8, -1.24]], F = [[.2, .5], [.54, .42], [.78, .0], [.8, -.56], [.72, -1.2]], B = [[.3, .72], [.6, .56], [.92, .02], [.92, -.5], [.64, -1.1]], bv = .012;
    cvm(b, [...M.map(([x, z]) => [x, ym, z]), ...B.map(([x, z]) => [x, 1.5, z])], 'p', { bv }); cvm(b, [...M.map(([x, z]) => [x, ym, z]), ...F.map(([x, z], i) => [x, yr - [.09, .06, 0, 0, 0][i], z])], 'p', { bv });
    /* bustle, stepped in under the roof line, rail round its edge */
    blk(b, [[.72, 1.8, -1.1], [.72, 2.1, -1.1], [.7, 2.1, -2.1], [.6, 2.08, -2.2], [.7, 1.84, -2.04], [.6, 1.86, -2.2]], 'p', .03); b.box(1.2, .2, .03, 0, 1.97, -2.215, PDD, { bevel: 0 }); bx(b, 1.02, .03, .6, 0, 2.115, -1.74, 't', .01);
    b.tube([[-.7, 2.1, -1.3], [-.7, 2.2, -1.4], [-.7, 2.2, -2.08], [-.6, 2.2, -2.2], [.6, 2.2, -2.2], [.7, 2.2, -2.08], [.7, 2.2, -1.4], [.7, 2.1, -1.3]], .014, 'd', { seg: 5, n: 26, tension: .05 }); for (const s of [-1, 1]) for (const z of [-1.7, -2.1]) b.cyl(.012, .1, s * .69, 2.15, z, 'd', { seg: 4 });
    for (const s of [-1, 1]) {
      const m = ([x, z], y) => [s * x, y, z];
      /* cheek niches cut in like open triangles, their floors catching the light; sensor windows, radar panels, tall cut-out over the rear tubes */
      const lerp = (p, q, t) => p.map((v, i) => v + (q[i] - v) * t), on = (Q, u, v) => lerp(lerp(Q[0], Q[1], u), lerp(Q[3], Q[2], u), v), out = (p, n, d) => p.map((v, i) => v + n[i] * d);
      const nrm = Q => { const a = Q[1].map((v, i) => v - Q[0][i]), c = Q[3].map((v, i) => v - Q[0][i]), n = [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]], l = Math.hypot(...n) * (n[0] * s < 0 ? -1 : 1); return n.map(v => v / l); };
      const cut = (Q, uv, col, d) => { const n = nrm(Q), P = uv.map(([u, v]) => on(Q, u, v)); cv(b, [...P.map(p => out(p, n, d)), ...P.map(p => out(p, n, -.04))], col, { bv: 0 }); };
      const ck = [m(M[1], ym), m(M[2], ym), m(F[2], yr), m(F[1], yr - .06)], sd = [m(M[2], ym), m(M[3], ym), m(F[3], yr), m(F[2], yr)], rr = [m(M[3], ym), m(M[4], ym), m(F[4], yr), m(F[3], yr)];
      cut(ck, [[.1, .84], [.74, .84], [.74, .3], [.6, .16]], 'k', .006); cut(ck, [[.34, .3], [.6, .16], [.74, .3], [.72, .42]], PD, .012); cut(ck, [[.5, .74], [.7, .74], [.7, .5], [.58, .5]], s < 0 ? DG : PDD, .014);
      cut(sd, [[.1, .9], [.42, .9], [.42, .5], [.12, .5]], RADAR, .012); cut(sd, [[.18, .34], [.5, .34], [.36, .06]], 'k', .006); cut(sd, [[.66, .86], [.97, .86], [.97, .02], [.6, .02]], 'k', .006); cut(rr, [[.16, .84], [.46, .84], [.46, .44], [.16, .44]], RADAR, .012);
      for (const z of [.02, -.52]) b.box(.012, .012, .012, s * 1.232, ym, z, 'k', { bevel: 0 });
      /* five fixed launch tubes under the edge of the casing, fanned from the front quarter to the beam */
      for (let i = 0; i < 5; i++) { const a = .42 + i * .17, x = .86 + Math.min(i, 3) * .07, z = .5 - i * .235, e = { rx: HP, ry: s * a, seg: 12 }; b.cyl(.078, .46, s * x, 1.575, z, PDD, e); b.cyl(.064, .466, s * x, 1.575, z, 'k', e); }
      /* turning pack of twelve small charges on each rear shoulder */
      bx(b, .3, .24, .24, s * .74, 2.24, -.86, PD, .025, { ry: s * .9 }); for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) { const c = Math.cos(s * .9), n = Math.sin(s * .9), dx = -.105 + i * .07; b.cyl(.025, .02, s * .74 + dx * c + .125 * n, 2.165 + j * .072, -.86 - dx * n + .125 * c, 'k', { rx: HP, ry: s * .9, seg: 7 }); }
      whip(b, s * .62, 2.1, s > 0 ? -2.02 : .1, s > 0 ? 1.35 : .5);
    }
    /* roof plates */
    for (const z of [0, -.56]) b.box(1.5, .008, .014, 0, yr + .003, z, 'k', { bevel: 0 }); for (const x of [-.34, .34]) b.box(.014, .008, 1.2, x, yr + .003, -.3, 'k', { bevel: 0 }); bx(b, .5, .03, .42, .06, yr + .014, -.16, PD, .01);
    /* weapon station: commander's sight on the drum, machine gun box beside it */
    const rx = -.16, rz = -.92; b.lathe([[.31, 0], [.31, .07], [.24, .1], [.24, .16], [.001, .16]], rx, yr, rz, PD, { axis: 'y', seg: 20, crease: .5 }); b.lathe([[.17, .16], [.17, .2], [.001, .2]], rx, yr, rz, 'd', { axis: 'y', seg: 16 });
    bx(b, .27, .27, .3, rx - .04, yr + .33, rz + .03, 'p', .03); b.box(.17, .15, .02, rx - .04, yr + .35, rz + .185, 'k', { bevel: 0 }); b.box(.13, .11, .03, rx - .04, yr + .35, rz + .185, DG, { bevel: 0 });
    chunk(b, [[.1, .2, .2], [.3, .2, .2], [.1, .44, .1], [.3, .44, .1], [.1, .2, -.34], [.34, .2, -.34], [.1, .46, -.34], [.34, .46, -.34]].map(q => [rx + q[0], yr + q[1], rz + q[2]]), 'p', .025); b.lathe([[.026, 0], [.026, .28], [.016, .3], [.016, .6], [.024, .61], [.024, .68]], rx + .2, yr + .33, rz + .16, IRON, { seg: 8 });
    /* weather mast */
    b.cyl(.05, .1, .52, yr + .05, -.02, 'd', { seg: 10 }); b.cyl(.024, .3, .52, yr + .24, -.02, 'm', { seg: 6 }); b.cyl(.042, .09, .52, yr + .42, -.02, 'd', { seg: 10 }); b.cyl(.016, .08, .52, yr + .5, -.02, 'm', { seg: 5 });
    /* 2A82: faceted mantlet collar, plain sleeve in four lengths, no fume extractor; muzzle 2.1 m past the nose */
    cannon(b, .098, 4.46, 1.76, .64, { sl: [], col: RG, mc: 'p', rc: .5 }); const bm = [[.3, .27, .06], [.34, .1, .02], [.26, -.2, .1], [.17, .2, .46], [.19, .04, .5], [.15, -.13, .44]]; blk(b, bm.map(([x, y, z]) => [x, 1.76 + y, .64 + z]), 'p', .022); for (const q of [.24, .42, .6, .78]) b.lathe([[.1, 0], [.118, .008], [.118, .05], [.1, .058]], 0, 1.76, .64 + q * 4.46, 'd', { seg: 16, crease: .5 });
    b.box(.09, .06, .1, 0, 1.9, 5.0, 'd'); b.meta.mh = 2.75;
  },
});
