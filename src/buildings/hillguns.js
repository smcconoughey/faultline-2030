/* Howitzers dug in to command the ground below. The guns are drawn in metres: muzzle at +z, ground at y = 0, +x on the gun's left, bore level.
   Parts: turret (the whole gun, its crew swing it round), barrel (everything that elevates), tube (what runs back in the cradle). */
import { G, WOOD, OD, CAMO, bagWall, flag } from '../models_bld.js';
import { S2, flat, bx, chunk, plate, whip } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';
import { gunhand } from '../units/people.js';
import { stand, lightgun } from './launchers.js';
import { vn, hill, boulder, portal, smooth } from './eastkit.js';
import { surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';

const OG = flat(0x3c4836, .7, .08), OGD = flat(0x2a2e25, .74, .08), OGT = flat(0x575340, .9, .02), TUBE = flat(0x75756a, .55, .2), SLEEVE = [0xa3a6a6, 0, 0, .8, 0, .34], BARE = [0xb4b8bb, 0, 0, .85, 0, .3], BLK = flat(0x1d1f1f, .8, .1), RUBR = flat(0x17181a, .85, 0), LABEL = flat(0xe4e0d6, .5, 0), REDL = flat(0xb03426, .5, 0), GLS = [0x1c2a30, 0, 0, .7, 0, .12],
  LINER = 0xcdb98c, LINER2 = 0xbda878, FILL = 0x8a7450, SOILT = 0x93805c, STONE = 0xada48f, WIRE = 0x9ea6a8, BRASS = [0xb08a3e, 0, 0, .8, 0, .35];
surf([LINER, LINER2], 'fabric'); surf([STONE, SOILT, FILL], 'tarmac');

/* ---------- common ground ---------- */
/* round pad of trodden earth, its edge uneven and running down into the ground on all sides */
function pad(b, r, top, side, o = {}) {
  const n = 28, w = Array.from({ length: n }, (_, i) => { const a = i / n * TAU; return 1 + (vn(Math.sin(a) * 2.1 + 9, Math.cos(a) * 2.1 + (o.seed || 0)) - .5) * .12; }), ring = (k, y) => ({ at: y, pts: w.map((q, i) => { const a = i / n * TAU; return [Math.sin(a) * k * q, Math.cos(a) * k * q]; }) });
  b.loft([ring(r + 1.3, -1.6), ring(r + .55, -.45), ring(r + .22, -.06), ring(r, .035)], 0, 0, 0, side, { axis: 'y', crease: 1.2, rough: 1 }); b.lathe([[r * .97, .03], [r * .9, .05], [.001, .055]], 0, 0, 0, top, { axis: 'y', seg: n, crease: 1, rough: 1 });
}
const hose = (b, pts, r, col) => b.tube(pts, r, col, { seg: 4, n: pts.length * 2, tension: .4 });
/* thin flat ring standing across the gun: handwheels */
const wheel = (b, r, x, y, z, w = .02) => b.lathe([[r - w, -w / 2], [r + w, -w / 2], [r + w, w / 2], [r - w, w / 2], [r - w, -w / 2]], x, y, z, BLK, { axis: 'x', seg: 16, crease: .3 });
/* 155 mm shell standing on its base */
const round = (b, x, y, z, k, col = OD, tip = 'm') => { b.lathe([[.075, 0], [.0775, .42], [.06, .62], [.026, .76]].map(q => [q[0] * k, q[1] * k]), x, y, z, col, { axis: 'y', seg: 8, crease: .6 }); b.cyl(.026 * k, .08 * k, x, y + .8 * k, z, tip, { seg: 6, rt: .5 }); };
/* road wheel: ribbed tyre and a dished hub showing on side s */
function tyre(b, s, x, y, z, r, w, h, rim) {
  b.lathe([[h, -w / 2], [r * .9, -w / 2], [r, -w * .36], [r, -.02], [r - .014, -.012], [r - .014, .012], [r, .02], [r, w * .36], [r * .9, w / 2], [h, w / 2]], s * x, y, z, RUBR, { axis: 'x', seg: 20, crease: .5 });
  const p = [[.001, .03], [h * .3, .03], [h * .36, -.03], [h * .84, -.05], [h, .01], [h * 1.04, -.06]].map(([q, t]) => [q, s * (w / 2 + t)]); b.lathe(s > 0 ? p.reverse() : p, s * x, y, z, rim, { axis: 'x', seg: 16, crease: .4 }); b.cyl(h, .02, s * x, y, z, BLK, { rz: HP, seg: 14 });
}
const hand = gunhand;

/* ---------- M777A2 ----------
   Measured from photographs in profile: 10.7 m from spades to muzzle, wheels 2.9 m ahead of the base plate, trunnions low behind the breech */
export function m777(b) {
  b.part('turret', [0, 0, 1.15]);
  /* base plate with its ring of holes, lower carriage */
  b.lathe([[.001, 0], [.56, 0], [.6, .03], [.6, .15], [.55, .17], [.55, .27], [.5, .31], [.001, .31]], 0, 0, 0, OG, { axis: 'y', seg: 24, crease: .4 }); for (let i = 0; i < 16; i++) { const a = i * TAU / 16; b.box(.045, .06, .02, Math.sin(a) * .598, .09, Math.cos(a) * .598, 'k', { ry: a, bevel: 0 }); }
  S2(s => bx(b, .17, .3, 2.15, s * .43, .4, 1.05, OG, .02)); bx(b, 1.0, .22, .34, 0, .38, 2.0, OG, .03); bx(b, .6, .12, 1.5, 0, .32, 1.0, OGD, .02); for (const z of [.55, 1.2]) bx(b, .3, .16, .4, 0, .44, z, OGD, .02);
  S2(s => {
    /* front stabiliser: deep box beam from the hinge, knuckle, long tapering toe */
    const X = z => .86 + (z - .55) * .27, sec = (z, y0, y1, w = .1) => [-w, w].flatMap(o => [[s * (X(z) + o), y0, z], [s * (X(z) + o), y1, z]]);
    bx(b, .34, .34, .4, s * .66, .36, .55, OG, .03); b.cyl(.09, .48, s * .84, .36, .55, OGD, { seg: 10 }); chunk(b, [...sec(.55, .12, .46), ...sec(1.9, .06, .54)], OG, .02); chunk(b, [...sec(1.93, .06, .55, .115), ...sec(2.12, .06, .55, .115)], OG, .015); chunk(b, [...sec(2.1, .06, .54, .095), ...sec(2.8, .05, .47, .095), ...sec(3.85, .03, .2, .085)], OGT, .02); chunk(b, [...sec(3.86, .0, .17, .17), ...sec(4.3, 0, .03, .17)], OGT, .01);
    b.cyl(.04, .26, s * X(1.3), .32, 1.3, BARE, { rz: HP, seg: 8 }); b.cyl(.045, .24, s * X(2.9), .28, 2.9, OGD, { rz: HP, seg: 8 }); bar(b, [s * .8, .78, .9], [s * 1.12, .56, 2.0], .075, OG, 12); bar(b, [s * 1.0, .64, 1.6], [s * 1.18, .5, 2.2], .04, BARE, 8); b.box(.2, .24, .24, s * .74, .72, .9, OGD, { bevel: 0 });
    /* wheel up on its arm */
    tyre(b, s, 1.19, .5, 2.91, .47, .34, .3, OGT); for (let i = 0; i < 10; i++) { const a = i * TAU / 10; b.box(.03, .05, .05, s * 1.33, .5 + Math.sin(a) * .22, 2.91 + Math.cos(a) * .22, OGD, { rx: -a, bevel: 0 }); } chunk(b, [[s * .5, .36, 1.75], [s * .72, .36, 1.75], [s * .5, .58, 1.75], [s * .72, .58, 1.75], [s * .8, .4, 2.95], [s * 1.0, .4, 2.95], [s * .8, .6, 2.95], [s * 1.0, .6, 2.95]], OG, .02);
    /* trail: short arm up from the base plate, then down to the spade dug in behind */
    const h = [s * .52, .24, -.12], n = [s * 1.02, .52, -.82], e = [s * 1.34, .1, -1.72]; const link = (p, q, w0, h0, w1, h1, col) => chunk(b, [[p, w0, h0], [q, w1, h1]].flatMap(([c, w, t]) => [-1, 1].flatMap(o => [[c[0] + o * w * .82, c[1] - t, c[2] + o * w * s * .5], [c[0] + o * w * .82, c[1] + t, c[2] + o * w * s * .5]])), col, .02);
    link(h, n, .15, .13, .13, .14, OG); link(n, e, .13, .14, .11, .1, OGT); b.cyl(.1, .34, ...n, OGD, { rz: HP, ry: -s * .55, seg: 12 }); b.torus(.07, .022, n[0] + s * .06, n[1] + .16, n[2], 'm', { seg: 8 }); bar(b, [s * .72, .52, -.3], [s * 1.2, .34, -1.35], .05, OGD, 8);
    b.at(e[0], 0, e[2], s * -.32, () => { chunk(b, [[-.52, .36, .05], [.52, .36, .05], [-.52, .36, 0], [.52, .36, 0], [-.52, -.14, -.22], [.52, -.14, -.22], [-.52, -.14, -.26], [.52, -.14, -.26]], OGT, .01); for (const x of [-.42, -.14, .14, .42]) chunk(b, [[x - .015, .34, .04], [x + .015, .34, .04], [x - .015, .34, .16], [x + .015, .34, .16], [x - .015, -.12, -.22], [x + .015, -.12, -.22]], OGD, .003); b.sph(.5, 0, -.12, -.35, SOILT, { sy: .42, sx: 1.25, seg: 9, rough: 1 }); });
    /* gunner's side: column, sight on its mount, handwheels, seat of the elevating gear */
    chunk(b, [[s * .3, .3, -.4], [s * .52, .3, -.4], [s * .3, .3, .28], [s * .52, .3, .28], [s * .34, .98, -.3], [s * .52, .98, -.3], [s * .34, .98, .1], [s * .52, .98, .1]], OG, .02); b.cyl(.13, .06, s * .55, .65, -.02, OGD, { rz: HP, seg: 14 }); bx(b, .2, .44, .24, s * .56, 1.12, -.36, OG, .02); bx(b, .26, .2, .3, s * .6, 1.42, -.4, BLK, .02); b.cyl(.05, .3, s * .62, 1.62, -.36, BLK, { rx: HP, seg: 10 }); b.cyl(.055, .012, s * .62, 1.62, -.52, GLS, { rx: HP, seg: 10 }); b.box(.1, .16, .12, s * .62, 1.76, -.34, BLK, { bevel: 0 });
    wheel(b, .2, s * .74, 1.02, -.08); for (const a of [0, 1, 2]) b.box(.018, .38, .025, s * .74, 1.02, -.08, BLK, { rx: a * PI / 3, bevel: 0 }); b.cyl(.03, .26, s * .64, 1.02, -.08, 'm', { rz: HP, seg: 7 }); wheel(b, .13, s * .7, .74, -.42); b.cyl(.025, .2, s * .62, .74, -.42, 'm', { rz: HP, seg: 6 }); b.box(.2, .2, .16, s * .58, .86, .22, OGD, { bevel: 0 });
  });
  whip(b, 1.62, .1, 3.72, 2.3);

  /* ---- elevating mass: rails back to the trunnions, cradle of four tubes, gear on top ---- */
  const Y = 1.01; b.part('barrel', [0, .65, -.05], 'turret'); S2(s => {
    plate(b, [[-.18, .56], [.1, .52], [1.7, .74], [2.35, .74], [2.35, 1.2], [1.5, 1.12], [.1, .84], [-.18, .74]], s * .235, s * .285, OG, .012); b.cyl(.12, .08, s * .27, .65, -.05, OGD, { rz: HP, seg: 14 });
    for (const [y, z0, z1] of [[1.195, 1.85, 4.98], [.795, 2.0, 5.0]]) b.lathe([[.001, z0], [.05, z0], [.082, z0 + .05], [.084, z0 + .1], [.084, z1 - .1], [.07, z1 - .03], [.03, z1], [.001, z1]], s * .27, y, 0, OGD, { seg: 12, crease: .6 });
    /* side panel with its oval holes, two straps */
    bx(b, .04, .36, 2.55, s * .315, Y - .01, 3.6, OG, .01); for (let i = 0; i < 6; i++) b.cyl(.062, .006, s * .338, Y - .02, 2.62 + i * .33, BLK, { rz: HP, seg: 8, sz: 1.7 }); b.box(.006, .13, .24, s * .338, Y + .02, 4.62, BLK, { bevel: 0 }); for (const z of [2.95, 4.05]) b.box(.03, .58, .06, s * .352, Y - .015, z, OGD, { bevel: .008 });
    hose(b, [[s * .37, .74, 2.6], [s * .38, .68, 3.2], [s * .36, .7, 3.9], [s * .37, .62, 4.5], [s * .3, .76, 4.95]], .02, RUBR); hose(b, [[s * .36, 1.12, 2.4], [s * .4, .98, 2.2], [s * .4, .8, 1.7], [s * .5, .7, 1.1]], .022, RUBR);
    /* balancing cylinders: fat housings with a warning label, bright rods to the trunnion frame */
    b.lathe([[.001, 1.02], [.1, 1.02], [.125, 1.06], [.125, 1.9], [.135, 1.92], [.135, 2.0], [.1, 2.03], [.001, 2.03]], s * .43, 1.14, 0, OG, { seg: 14, crease: .5 }); b.lathe([[.128, 1.25], [.13, 1.25], [.13, 1.62], [.128, 1.62]], s * .43, 1.14, 0, LABEL, { seg: 14, crease: .4 }); for (const z of [1.3, 1.42, 1.54]) b.lathe([[.129, z], [.133, z], [.133, z + .035], [.129, z + .035]], s * .43, 1.14, 0, REDL, { seg: 14, crease: .4 }); bar(b, [s * .43, 1.14, 1.04], [s * .42, .98, .2], .045, BARE, 8);
  });
  for (const [z, h] of [[4.86, .56], [2.3, .5]]) { b.box(.56, .06, .1, 0, Y + .2, z, OG, { bevel: .01 }); b.box(.56, .08, .1, 0, Y - .24, z, OG, { bevel: .01 }); } S2(s => b.box(.05, .42, .06, s * .2, Y, 4.93, OG, { bevel: .01 })); bx(b, .4, .1, 2.3, 0, .76, 3.55, OGD, .02);
  /* recuperator along the top, muzzle velocity radar, fire control and power boxes */
  b.lathe([[.001, 2.42], [.07, 2.42], [.092, 2.46], [.092, 3.68], [.075, 3.74], [.001, 3.74]], -.1, 1.385, 0, OGD, { seg: 14, crease: .5 }); for (const z of [2.6, 3.55]) b.box(.3, .16, .07, -.08, 1.31, z, OGD, { bevel: 0 }); b.cyl(.045, .5, .1, 1.36, 3.2, OG, { rx: HP, seg: 8 });
  bx(b, .3, .16, .3, .12, 1.36, 2.45, OG, .02); b.cyl(.17, .2, .12, 1.56, 2.45, OGD, { seg: 16 }); b.cyl(.15, .02, .12, 1.67, 2.45, BLK, { seg: 16 }); bx(b, .36, .28, .4, .12, 1.5, 3.02, OG, .02); b.box(.24, .16, .006, .12, 1.52, 2.815, BLK, { bevel: 0 }); bx(b, .24, .22, .18, .14, 1.44, 3.62, OG, .02, { rx: -.3 }); bx(b, .3, .1, .5, -.12, 1.3, 2.05, OGD, .02);
  /* loading tray under the breech opening */
  b.ext([[-.16, .07], [-.115, -.045], [0, -.1], [.115, -.045], [.16, .07], [.145, .075], [.1, -.03], [0, -.082], [-.1, -.03], [-.145, .075]], 1.25, 0, Y - .06, .98, BARE, { ry: HP, bevel: 0 }); for (const z of [.5, 1.4]) b.box(.5, .06, .08, 0, Y - .2, z, OGD, { bevel: 0 }); b.box(.46, .05, .06, 0, .66, .12, OG, { bevel: .01 });

  /* ---- tube: breech ring and screw, bright sleeve, collar, tapering tube, double-baffle brake ---- */
  b.part('tube', [0, .65, -.05], 'barrel'); b.lathe([[.08, 1.62], [.2, 1.62], [.225, 1.66], [.225, 2.02], [.19, 2.06], [.155, 2.08], [.155, 6.16], [.17, 6.18], [.17, 6.3], [.145, 6.33]], 0, Y, 0, SLEEVE, { seg: 18, crease: .4 }); b.lathe([[.0, 1.6], [.21, 1.6], [.232, 1.65], [.232, 1.98], [.2, 2.03]], 0, Y, 0, OGD, { seg: 20, crease: .4 }); bx(b, .16, .2, .1, .16, Y + .16, 1.62, OG, .015); b.cyl(.07, .02, 0, Y, 1.594, 'k', { rx: HP, seg: 12 });
  b.lathe([[.158, 6.12], [.174, 6.16], [.174, 6.33], [.15, 6.37], [.118, 7.9], [.112, 8.08], [.135, 8.1], [.14, 8.13], [.14, 8.2], [.0, 8.2]], 0, Y, 0, TUBE, { seg: 18, crease: .4 });
  for (const [z, l, r] of [[8.33, .055, .155], [8.5, .21, .165]]) b.lathe([[.08, z], [r - .01, z], [r, z + .02], [r, z + l - .02], [r - .01, z + l], [.08, z + l], [.08, z]], 0, Y, 0, OGD, { seg: 16, crease: .4, sx: 1.16, sy: .92 }); S2(e => chunk(b, [[-.1, e * .085, 8.16], [.1, e * .085, 8.16], [-.1, e * .13, 8.16], [.1, e * .13, 8.16], [-.13, e * .08, 8.56], [.13, e * .08, 8.56], [-.12, e * .148, 8.56], [.12, e * .148, 8.56]], OGD, .01, { y: Y })); b.cyl(.079, .5, 0, Y, 8.45, 'k', { rx: HP, seg: 12 });
  b.part('body'); b.meta.muzzle = [0, Y, 8.75]; b.meta.elev = .72; b.meta.h = 5.2;
}

/* ---------- Howitzer Firebase ---------- */
export function usHowitzer(b) {
  const k = .47, y = .06; pad(b, 2.2, STONE, SOILT, { seed: 3 });
  /* ring of filled wire baskets, open behind; the owner's marker sheet lies over two of them */
  const n = 13, gap = .36; for (let i = 0; i < n; i++) { const a = -PI + gap + (i + .5) * (TAU - 2 * gap) / n; b.at(Math.sin(a) * 2.02, y - .1, Math.cos(a) * 2.02, a, () => basket(b, .88, .56, .42, i)); }
  for (const s of [-1, 1]) b.at(Math.sin(PI - s * .3) * 2.02, y, Math.cos(PI - s * .3) * 2.02, PI - s * .3, () => bagWall(b, .5, 2));
  stand(b, y, k, 0, m777, { dz: -1.15, grime: .15 }); b.meta.recoil = .5;
  /* section of the gun: chief, gunner, assistant gunner and two loaders move with it */
  b.part('turret'); const q = .56, Z = -1.15 * k; hand(b, 'c_ranger', .52, y, Z - .2, -.35, q, 1); hand(b, 'c_javelin', -.5, y, Z - .14, .4, q, 1); hand(b, 'c_ranger', -.1, y, Z - .86, .1, q, 1); b.part('body');
  /* ready rounds on planks, charge canisters under a cover, Excalibur in its long containers */
  b.at(-1.72, y - .06, -1.78, PI / 4 + PI, () => { b.box(.86, .05, .44, 0, .03, 0, WOOD, { bevel: 0 }); for (let i = 0; i < 10; i++) round(b, (i % 5 - 2) * .16, .055, (i < 5 ? -.1 : .1), .48, i > 7 ? 0xd9d6c8 : OD); });
  b.at(1.74, y - .06, -1.76, -PI / 4 - PI, () => { b.box(.8, .05, .56, 0, .03, 0, WOOD, { bevel: 0 }); for (let j = 0; j < 2; j++) for (let i = 0; i < 4 - j; i++) b.cyl(.09, .5, (i - (3 - j) / 2) * .19, .14 + j * .16, 0, j ? 0x55603f : OD, { rx: HP, seg: 10 }); bx(b, .84, .03, .4, 0, .4, -.02, 0x5a5842, .01, { rz: .04, surf: 'fabric' }); });
  b.meta.h = 3.4;
}
/* one filled basket: liner folded over the wire, soil inside; every fourth one of a ring carries the owner's marker panel */
function basket(b, w, h, d, i) {
  b.box(w, h, d, 0, h / 2, 0, i % 3 === 1 ? LINER2 : LINER, { rough: .95, bevel: .045 }); b.box(w - .12, .05, d - .1, 0, h, 0, FILL, { rough: 1, bevel: 0 });
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.box(.028, h + .03, .028, x * (w / 2 - .01), h / 2, z * d / 2, WIRE, { bevel: 0 }); for (const z of [-1, 1]) for (const v of [.5, .99]) b.box(w, .016, .016, 0, h * v, z * (d / 2 + .006), WIRE, { bevel: 0 });
  if (i === 7 || i === 8) { const o = { bevel: .01, rough: .9, surf: 'fabric' }; b.box(w * 1.04, .03, d + .1, 0, h + .035, 0, 't', o); b.box(w * 1.04, h * .62, .03, 0, h * .72, d / 2 + .035, 't', o); }
}

/* ---------- 2A36 Giatsint-B ----------
   12.3 m from spades to muzzle, 2.76 m high, tandem wheels 1.26 m across. Origin on the ground between the wheels */
const RG = flat(0x4c4f39, .68, .1), RGD = flat(0x35392a, .72, .1), RGT = flat(0x5d583f, .9, .02), IRN = flat(0x33372f, .6, .3);
/* a trail or beam between two stations [z, x, y0, y1, half width] */
const girder = (b, p, q, col, c = .03) => chunk(b, [p, q].flatMap(([z, x, y0, y1, w]) => [-w, w].flatMap(o => [[x + o, y0, z], [x + o, y1, z]])), col, c);
const slots = (b, z0, n, step, w, h, d, Y) => { for (let i = 0; i < n; i++) b.box(w, h, d, 0, Y, z0 + i * step, 'k', { bevel: 0 }); };
export function giatsint(b) {
  const Y = 2.08, TZ = -1.35; b.part('turret', [0, 0, -1.7]);
  /* firing jack, lower carriage, walking beams with two wheels each */
  b.lathe([[.001, 0], [.62, 0], [.66, .04], [.5, .12], [.2, .2], [.001, .2]], 0, 0, -.35, RGD, { axis: 'y', seg: 18, crease: .5 }); b.cyl(.17, .7, 0, .5, -.35, IRN, { seg: 12 }); girder(b, [-1.95, 0, .72, 1.12, .62], [.35, 0, .66, 1.05, .5], RG); bx(b, 1.0, .24, .5, 0, .7, .45, RGD, .04); b.cyl(.13, 1.9, 0, .7, 0, RGD, { rz: HP, seg: 10 });
  S2(s => {
    girder(b, [-.8, s * .84, .5, .74, .07], [0, s * .84, .56, .88, .09], RG); girder(b, [0, s * .84, .56, .88, .09], [.8, s * .84, .5, .74, .07], RG); for (const z of [-.7, .7]) { tyre(b, s, 1.17, .63, z, .63, .42, .33, RGT); for (let i = 0; i < 8; i++) { const a = i * TAU / 8; b.box(.03, .06, .06, s * 1.35, .63 + Math.sin(a) * .2, z + Math.cos(a) * .2, RGD, { bevel: 0 }); } }
    /* split trail: deep box at the hinge, long taper to the spade; walkway strip, pins, lifting bar */
    const X = z => s * (.55 + (-1.75 - z) * .36), st = (z, y0, y1, w) => [z, X(z), y0, y1, w]; b.cyl(.13, .66, s * .6, .92, -1.75, IRN, { seg: 10 }); girder(b, st(-1.8, .66, 1.18, .2), st(-3.7, .3, .84, .19), RG); girder(b, st(-3.68, .3, .84, .19), st(-6.0, .02, .42, .15), RGT);
    for (const z of [-2.3, -3.1, -4.1, -4.9, -5.6]) { const t = z > -3.7 ? 1.18 + (z + 1.8) * .179 : .84 + (z + 3.7) * .181; b.box(.44, .05, .09, X(z), t, z, RGD, { ry: s * .345, bevel: 0 }); } bar(b, [X(-3.0) + s * .24, .74, -3.0], [X(-4.5) + s * .22, .5, -4.5], .035, IRN, 6); bar(b, [X(-5.2), .56, -5.2], [X(-5.2), 1.05, -5.25], .03, IRN, 6);
    b.at(X(-6.05), 0, -6.05, s * .35, () => { chunk(b, [[-.55, .5, .1], [.55, .5, .1], [-.55, .5, .04], [.55, .5, .04], [-.6, -.1, -.3], [.6, -.1, -.3], [-.6, -.1, -.36], [.6, -.1, -.36]], RGT, .01); for (const x of [-.3, .3]) chunk(b, [[x - .02, .48, .08], [x + .02, .48, .08], [x - .02, .48, .3], [x + .02, .48, .3], [x - .02, -.06, -.28], [x + .02, -.06, -.28]], RGD, .004); });
    /* upper carriage: side frame to the trunnion, balance cylinder, raked shield with its outer wing over the wheels */
    plate(b, [[-1.95, 1.08], [-.55, 1.08], [-1.05, 1.95], [-1.2, 2.24], [-1.55, 2.24], [-1.85, 1.6]], s * .34, s * .43, RG, .015); b.cyl(.15, .1, s * .46, Y, TZ, RGD, { rz: HP, seg: 14 }); bar(b, [s * .3, 1.12, -.55], [s * .3, 1.5, -.1], .1, RG, 10); bar(b, [s * .3, 1.5, -.1], [s * .28, 1.78, .22], .055, BARE, 8);
    const zs = (y, x) => -.25 - (y - 1.2) * .82 - Math.max(0, Math.abs(x) - .5) * .32, sh = p => chunk(b, p.flatMap(([x, y]) => [[s * x, y, zs(y, x)], [s * x, y + .015, zs(y, x) - .04]]), RG, .008); sh([[.45, 1.12], [.72, 1.3], [.72, 2.46], [.45, 2.6]]); sh([[.72, 1.62], [1.3, 1.62], [1.44, 1.78], [1.44, 2.18], [1.32, 2.3], [.72, 2.42]]); for (const [x, y] of [[.6, 1.5], [.6, 2.3], [.95, 1.75], [.95, 2.2], [1.3, 1.8], [1.3, 2.15]]) b.sph(.025, s * x, y, zs(y, x) + .012, RGD, { seg: 5 });
    bar(b, [s * .45, 1.9, -1.2], [s * 1.1, 2.0, zs(2.0, 1.1) - .03], .03, IRN, 6);
  });
  /* layer's side: sights, handwheels, seat; rammer drive on the other */
  bx(b, .16, .3, .2, .62, 2.12, -1.75, RGD, .02); bx(b, .2, .2, .26, .64, 2.36, -1.72, BLK, .02); b.cyl(.045, .24, .64, 2.56, -1.7, BLK, { seg: 8 }); b.cyl(.06, .014, .64, 2.38, -1.86, GLS, { rx: HP, seg: 10 }); for (const [x, y, z, r] of [[.6, 1.62, -2.05, .2], [.66, 1.36, -1.72, .15], [-.62, 1.6, -1.95, .17]]) { wheel(b, r, x, y, z); b.box(.016, r * 1.9, .022, x, y, z, BLK, { bevel: 0 }); b.box(.016, .022, r * 1.9, x, y, z, BLK, { bevel: 0 }); b.cyl(.025, .24, x * .8, y, z, 'm', { rz: HP, seg: 6 }); } bx(b, .3, .06, .34, .74, 1.12, -2.35, IRN, .02); bx(b, .26, .36, .5, -.62, 1.4, -1.55, RGD, .03);

  /* ---- elevating mass: trough, sleeve with collars, sheet cover over the recoil gear ---- */
  b.part('barrel', [0, Y, TZ], 'turret'); bx(b, .44, .3, 2.5, 0, Y - .3, -.75, RG, .03); bx(b, .34, .16, 1.0, 0, Y - .26, .98, RGD, .03); bar(b, [0, Y - .3, 1.4], [0, Y - .26, 1.9], .05, IRN, 8);
  b.lathe([[.18, -.62], [.23, -.6], [.23, .42], [.25, .44], [.25, .56], [.18, .58]], 0, Y, 0, RG, { seg: 18, crease: .4 }); b.loft([[-1.32, .27, .5], [-1.2, .31, .56], [.36, .31, .56], [.42, .27, .5]].map(([z, w, h]) => ({ at: z, pts: [[-w, .16], [w, .16], [w, h - .14], [w * .62, h], [-w * .62, h], [-w, h - .14]] })), 0, Y, 0, RG, { crease: .4 }); for (const z of [-.9, -.3, .2]) b.loft([z, z + .05].map(q => ({ at: q, pts: [[-.32, .16], [.32, .16], [.32, .43], [.2, .575], [-.2, .575], [-.32, .43]] })), 0, Y, 0, RGD, { crease: .3 });
  S2(s => { b.cyl(.095, .1, s * .13, Y + .34, .46, IRN, { rx: HP, seg: 10 }); b.lathe([[.001, -2.4], [.07, -2.4], [.09, -2.35], [.09, -1.3], [.001, -1.3]], s * .14, Y + .38, 0, RG, { seg: 10, crease: .5 }); b.box(.05, .5, 1.1, s * .27, Y - .02, -1.75, RG, { bevel: .012 }); }); for (const z of [-2.2, -1.6]) b.box(.48, .12, .07, 0, Y + .3, z, RGD, { bevel: 0 });
  /* loading tray and rammer behind the breech */
  b.ext([[-.17, .06], [-.12, -.05], [0, -.1], [.12, -.05], [.17, .06], [.15, .065], [.1, -.035], [0, -.08], [-.1, -.035], [-.15, .065]], .75, -.34, Y - .16, -2.55, BARE, { ry: HP, bevel: 0 }); b.box(.4, .08, .5, -.2, Y - .4, -2.3, RGD, { bevel: .01 });

  /* ---- tube: breech block, sleeve, two steps, five-slot brake ---- */
  b.part('tube', [0, Y, TZ], 'barrel'); bx(b, .5, .52, .62, 0, Y - .02, -2.32, IRN, .04); b.cyl(.1, .02, 0, Y, -2.64, 'k', { rx: HP, seg: 12 }); b.box(.1, .3, .1, -.27, Y + .12, -2.45, 'm', { bevel: .01 });
  b.lathe([[.2, -2.02], [.2, .58], [.182, .62], [.178, 2.0], [.19, 2.02], [.19, 2.1], [.158, 2.14], [.128, 5.02], [.15, 5.04], [.15, 5.13], [.128, 5.16], [.142, 5.2], [.15, 5.24], [.15, 5.95], [.142, 5.99], [.09, 5.99]], 0, Y, 0, RG, { seg: 20, crease: .4 }); slots(b, 5.36, 5, .125, .312, .13, .066, Y); b.cyl(.078, .02, 0, Y, 5.985, 'k', { rx: HP, seg: 12 });
  b.part('body'); b.meta.muzzle = [0, Y, 6.0]; b.meta.elev = .7; b.meta.h = 6;
}

/* ring-shaped earth bank: crest height by angle from hf(a), a = 0 ahead of the gun */
function bank(b, r0, r1, r2, hf, cols, o = {}) {
  const R = r2 + .12; b.at(0, .01 - G, 0, 0, () => hill(b, -R, -R, R, R, (x, z) => { const r = Math.hypot(x, z) + (vn(x * 1.4 + 5, z * 1.4) - .5) * .22, a = Math.atan2(x, z); return hf(a) * smooth(r0, r1, r) * (1 - smooth(r1 + .1, r2, r)) - .12 * smooth(r2 - .15, r2, r); }, { st: o.st ?? .27, rug: .14, cols }));
}
const LOG = 0x6a5338, LOG2 = 0x7b6345, CLAY = [0x6f6044, 0x756641, 0x69663f];
export function ruGiatsint(b) {
  const k = .43, y = .05; pad(b, 2.4, 0x766545, 0x6c5c40, { seed: 8 });
  /* deep bank, lower in front and open behind, held inside by stacked logs */
  bank(b, 2.1, 2.36, 2.98, a => (.98 - .42 * smooth(.9, .1, Math.abs(a))) * smooth(2.72, 2.42, Math.abs(a)), CLAY);
  for (let i = 0; i < 16; i++) { const a = -2.42 + (i + .5) * 4.84 / 16, h = .8 - .4 * smooth(.95, .1, Math.abs(a)); b.at(Math.sin(a) * 2.18, y, Math.cos(a) * 2.18, a, () => { const n = Math.round(h / .19); for (let j = 0; j < n; j++) b.cyl(.095, .74, 0, .09 + j * .185, (j % 2) * .02, (i + j) % 3 ? LOG : LOG2, { rz: HP, seg: 6, rough: 1 }); b.cyl(.05, h + .22, .37, (h + .1) / 2, -.09, LOG2, { seg: 5, rough: 1 }); }); }
  stand(b, y, k, 0, giatsint, { dz: 1.7, grime: .35 }); b.meta.recoil = .55;
  /* dugout in the bank behind the gun: log roof under earth, stove pipe, the owner's sheet over the door */
  b.at(-1.5, y, -2.2, .6, () => { b.box(1.24, .66, .5, 0, .33, -.2, 0x1c1a16, { bevel: 0 }); for (const x of [-.62, 0, .62]) b.cyl(.07, .72, x, .36, .08, LOG2, { seg: 6 }); for (let i = 0; i < 5; i++) b.cyl(.085, 1.5, 0, .76, .1 - i * .165, i % 2 ? LOG : LOG2, { rz: HP, seg: 6, rough: 1 }); b.sph(.78, 0, .78, -.24, 0x6b6440, { half: 1, sy: .36, sz: .62, seg: 10, rough: 1 }); b.cyl(.04, .5, .42, 1.12, -.3, IRN, { seg: 6 }); b.box(.6, .5, .03, -.3, .42, .13, 't', { surf: 'fabric', rough: .9, bevel: 0 }); });
  /* shells on a rack of poles, brass cases beside them */
  b.at(1.5, y, -2.05, -.64, () => { for (const z of [-.16, .18]) b.cyl(.035, 1.0, 0, .05, z, LOG, { rz: HP, seg: 5 }); for (let i = 0; i < 9; i++) { const u = i < 5 ? (i - 2) * .18 : (i - 6.5) * .18; b.at(u, i < 5 ? .13 : .27, .2, [-HP, 0, 0], () => round(b, 0, -.28, 0, .72, 0x707a72, i % 3 ? 'm' : 0x8a3b2c)); } });
  b.at(.86, y, -2.42, .3, () => { for (let i = 0; i < 6; i++) b.cyl(.052, .5, (i % 3 - 1) * .13, .25, Math.floor(i / 3) * .13, BRASS, { seg: 8 }); });
  b.part('turret'); const q = .53, Z = 1.7 * k; hand(b, 'r_motor', .56, y, Z - 2.2 * k, 2.8, q, 2); hand(b, 'r_kornet', -.44, y, Z - 3.05 * k, .3, q, 1); b.part('body'); hand(b, 'r_motor', 1.3, y, -1.42, -2.2, q, 1);
  b.at(-2.16, .62, -1.2, 0, () => flag(b, 1.7, .62)); b.meta.h = 3.6;
}

/* ---------- PL-66, 152 mm ----------
   8.7 m on the road; 6.2 m of barrel from breech to brake, wavy two-piece shield, wheels 1.2 m across. Origin under the axle */
const CG = flat(0x474d34, .66, .1), CGD = flat(0x32372a, .7, .1), CGT = flat(0x5a573f, .9, .02), CRED = flat(0x9c2d22, .55, .1);
export function pl66(b) {
  const Y = 1.45, TZ = -.6; b.part('turret', [0, 0, -.9]);
  b.lathe([[.001, .02], [.5, .02], [.53, .05], [.53, .1], [.3, .15], [.001, .15]], 0, 0, .2, CG, { axis: 'y', seg: 20, crease: .4 }); b.lathe([[.5, .0], [.545, .0], [.545, .07], [.5, .07]], 0, 0, .2, CRED, { axis: 'y', seg: 20, crease: .3 }); b.cyl(.11, .5, 0, .36, .2, IRN, { seg: 10 });
  girder(b, [-1.0, 0, .5, .86, .42], [.3, 0, .46, .8, .36], CG); b.cyl(.09, 1.8, 0, .6, 0, CGD, { rz: HP, seg: 10 }); bx(b, 1.1, .16, .2, 0, .5, .34, CGD, .03);
  S2(s => {
    tyre(b, s, 1.0, .6, 0, .6, .35, .31, CGT); for (let i = 0; i < 6; i++) { const a = i * TAU / 6; b.box(.03, .1, .1, s * 1.15, .6 + Math.sin(a) * .2, Math.cos(a) * .2, CGD, { rx: -a, bevel: 0 }); }
    /* trails: lattice-braced boxes, a caster wheel folded on top, broad spade */
    const X = z => s * (.36 + (-.75 - z) * .54), st = (z, y0, y1, w) => [z, X(z), y0, y1, w]; b.cyl(.09, .5, s * .4, .68, -.75, IRN, { seg: 10 }); girder(b, st(-.8, .48, .84, .13), st(-2.6, .24, .56, .12), CG); girder(b, st(-2.58, .24, .56, .12), st(-4.1, .03, .32, .1), CGT); for (const z of [-1.3, -2.0, -2.8, -3.5]) { const t = z > -2.6 ? .84 + (z + .8) * .156 : .56 + (z + 2.6) * .16; b.box(.3, .04, .08, X(z), t, z, CGD, { ry: s * .5, bevel: 0 }); }
    b.at(X(-3.35), .56, -3.35, s * .5, () => { b.cyl(.17, .1, 0, .1, 0, RUBR, { rz: HP, seg: 12 }); b.cyl(.08, .12, 0, .1, 0, CG, { rz: HP, seg: 8 }); b.box(.04, .24, .06, s * .08, .02, 0, CGD, { bevel: 0 }); }); bar(b, [X(-1.2) - s * .1, .82, -1.2], [X(-2.4) - s * .1, .62, -2.4], .025, WOOD, 5);
    b.at(X(-4.12), 0, -4.12, s * .5, () => { chunk(b, [[-.4, .4, .08], [.4, .4, .08], [-.4, .4, .03], [.4, .4, .03], [-.44, -.08, -.2], [.44, -.08, -.2], [-.44, -.08, -.25], [.44, -.08, -.25]], CGT, .01); b.box(.05, .3, .26, 0, .2, .02, CGD, { bevel: 0 }); });
    /* side frame, balance column, shield: wavy along the top, cut out over the wheel */
    plate(b, [[-1.05, .8], [-.15, .8], [-.35, 1.3], [-.48, 1.56], [-.75, 1.56], [-.98, 1.2]], s * .28, s * .35, CG, .012); b.cyl(.11, .08, s * .38, Y, TZ, CGD, { rz: HP, seg: 12 }); bar(b, [s * .24, .82, -.05], [s * .22, 1.24, .36], .06, CG, 8);
    const zs = (y, x) => -.02 - (y - .85) * .5 - Math.max(0, Math.abs(x) - .35) * .22, sh = p => chunk(b, p.flatMap(([x, y]) => [[s * x, y, zs(y, x)], [s * x, y + .012, zs(y, x) - .035]]), CG, .006); sh([[.3, .82], [.62, .86], [.62, 1.98], [.44, 2.05], [.3, 1.94]]); sh([[.62, 1.34], [.95, 1.42], [1.06, 1.54], [1.08, 1.78], [.62, 1.98]]); sh([[.62, 1.9], [1.08, 1.7], [1.05, 1.94], [.86, 1.92], [.72, 2.02], [.62, 1.98]]); for (const [x, y] of [[.42, 1.0], [.42, 1.8], [.8, 1.55], [.98, 1.82], [.55, 1.4]]) b.sph(.02, s * x, y, zs(y, x) + .01, CGD, { seg: 5 }); bar(b, [s * .36, 1.3, -.6], [s * .8, 1.6, zs(1.6, .8) - .03], .024, IRN, 6);
  });
  bx(b, .13, .24, .16, .48, 1.5, -.95, CGD, .02); bx(b, .16, .17, .2, .5, 1.7, -.95, BLK, .02); b.cyl(.035, .2, .5, 1.87, -.93, BLK, { seg: 8 }); b.cyl(.045, .012, .5, 1.71, -1.056, GLS, { rx: HP, seg: 8 }); for (const [x, y, z, r] of [[.48, 1.12, -1.12, .16], [.52, .94, -.86, .12], [-.48, 1.14, -1.05, .14]]) { wheel(b, r, x, y, z); b.box(.014, r * 1.9, .02, x, y, z, BLK, { bevel: 0 }); b.box(.014, .02, r * 1.9, x, y, z, BLK, { bevel: 0 }); b.cyl(.02, .2, x * .78, y, z, 'm', { rz: HP, seg: 6 }); }

  b.part('barrel', [0, Y, TZ], 'turret'); bx(b, .36, .22, 2.3, 0, Y - .27, .15, CG, .03); b.lathe([[.17, -.5], [.225, -.48], [.225, 1.02], [.245, 1.04], [.245, 1.16], [.17, 1.18]], 0, Y, 0, CG, { seg: 18, crease: .4 });
  /* recuperator and buffer side by side on top, held by the bracket at the front */
  S2(s => { b.lathe([[.001, -1.25], [.07, -1.25], [.088, -1.2], [.088, .92], [.07, 1.0], [.001, 1.0]], s * .13, Y + .31, 0, CG, { seg: 12, crease: .5 }); b.box(.05, .44, .86, s * .23, Y - .04, -1.02, CG, { bevel: .012 }); }); bx(b, .46, .24, .16, 0, Y + .27, .84, CGD, .02); bx(b, .24, .1, .2, 0, Y + .42, .84, CG, .02); for (const z of [-.95, -.2]) b.box(.44, .1, .07, 0, Y + .29, z, CGD, { bevel: 0 }); bx(b, .06, .4, .5, -.27, Y - .1, -1.62, CGD, .015);

  b.part('tube', [0, Y, TZ], 'barrel'); bx(b, .42, .44, .5, 0, Y - .01, -1.52, IRN, .035); b.cyl(.09, .02, 0, Y, -1.78, 'k', { rx: HP, seg: 12 }); b.box(.08, .24, .08, .22, Y + .14, -1.6, 'm', { bevel: .01 });
  b.lathe([[.18, -1.28], [.18, 1.2], [.2, 1.24], [.2, 1.72], [.205, 1.74], [.205, 1.8], [.158, 1.84], [.128, 3.34], [.146, 3.38], [.146, 3.44]], 0, Y, 0, CG, { seg: 18, crease: .4 });
  /* big double-baffle brake: solid above and below, two windows right through */
  b.cyl(.078, .96, 0, Y, 3.92, 'k', { rx: HP, seg: 12 }); for (const [z0, z1, r] of [[3.42, 3.56, .19], [3.88, 3.97, .215], [4.27, 4.4, .215]]) b.lathe([[.08, z0], [r - .015, z0], [r, z0 + .02], [r, z1 - .02], [r - .015, z1], [.08, z1]], 0, Y, 0, CG, { seg: 18, crease: .4 }); for (const e of [-1, 1]) chunk(b, [[-.13, e * .12, 3.5], [.13, e * .12, 3.5], [-.12, e * .186, 3.5], [.12, e * .186, 3.5], [-.17, e * .12, 4.34], [.17, e * .12, 4.34], [-.13, e * .214, 4.34], [.13, e * .214, 4.34]], CG, .01, { y: Y });
  b.part('body'); b.meta.muzzle = [0, Y, 4.42]; b.meta.elev = .72; b.meta.h = 4.4;
}
const GRY = 0x8f8b7e, GRY2 = 0x7b776b, ROCK = [0x77705f, 0x7c7257, 0x706f50], GOLD = 0xe0b13c;
export function chMountain(b) {
  const k = .47, y = .05; pad(b, 2.2, 0x86806c, 0x776c55, { seed: 21 });
  /* rock knoll with a steel-doored shelter the gun can be hauled into */
  b.at(0, .01 - G, 0, 0, () => hill(b, -2.8, -3.1, 2.8, -1.1, (x, z) => { const n = vn(x * 1.1 + 2, z * 1.3 + 7); return (1.4 + .35 * n) * smooth(-1.6, -2.15, z + .22 * Math.abs(x) - .1) * smooth(-3.05, -2.4, z) * smooth(2.75, 1.4, Math.abs(x)) - .1 * smooth(2.5, 2.8, Math.abs(x)); }, { st: .27, rug: .5, cols: ROCK, cut: (x, z, h) => Math.abs(x) < .6 && h < 1.1 && z > -2.4 }));
  b.at(0, y - .04, -2.0, 0, () => { portal(b, .9, .92, .42, { col: GRY, cap: GRY2, t: .34, jamb: .5, head: .32, open: 2.85, door: 0x4f5a44 }); b.box(1.26, .24, .04, 0, 1.1, .2, 0xa3271f, { bevel: 0 }); b.extUp(Array.from({ length: 10 }, (_, i) => { const a = i * PI / 5, q = i % 2 ? .04 : .1; return [Math.sin(a) * q, Math.cos(a) * q]; }), .03, 0, 1.1, .215, GOLD, { rx: -HP, bevel: 0 }); for (const v of [-.1, .1]) b.box(1.16, .018, .02, 0, 1.1 + v, .215, GOLD, { bevel: 0 }); });
  /* breastwork: dressed stone under a concrete coping, the owner's colour on two of its panels */
  for (let i = 0; i < 12; i++) { const a = -2.02 + (i + .5) * 4.04 / 12, h = .5 + .06 * (i % 2); b.at(Math.sin(a) * 2.0, 0, Math.cos(a) * 2.0, a, () => { chunk(b, [[-.37, -.3, .24], [.37, -.3, .24], [-.35, h, .13], [.35, h, .13], [-.33, -.3, -.14], [.33, -.3, -.14], [-.33, h, -.13], [.33, h, -.13]], i % 3 ? GRY : GRY2, .03, { rough: 1 }); for (const [x, v, w] of [[-.2, .14, .24], [.12, .16, .3], [-.06, .34, .32], [.25, .36, .16]]) b.box(w, .14, .06, x, v, .215 - v * .15, (i + v * 9 | 0) % 2 ? 0x9b9582 : 0x857d68, { rough: 1, bevel: .02 }); bx(b, .74, .1, .38, 0, h + .04, 0, GRY2, .02, { rough: .95 }); if (i === 4 || i === 7) b.box(.6, .24, .03, 0, h - .16, -.15, 't', { bevel: 0 }); }); }
  for (const [x, z, r] of [[2.3, -.9, .32], [2.48, -.4, .19], [-2.34, -.85, .28], [-2.4, .1, .16], [1.6, 1.9, .17], [2.1, -1.5, .4], [-2.15, -1.45, .38], [-.65, 2.38, .15]]) boulder(b, x, -.04, z, r, 0x7a7260);
  stand(b, y, k, 0, pl66, { dz: .9, grime: .3 }); b.meta.recoil = .5;
  /* shells in open crates, propellant boxes; the section leader waves the loaders on */
  b.at(1.7, y, -1.25, -.75, () => { for (let j = 0; j < 2; j++) { b.box(.42, .12, .62, j * .46 - .23, .06, 0, 0x6d7046, { bevel: .01 }); for (let i = 0; i < 3; i++) b.at(j * .46 - .23 + (i - 1) * .12, .14, .26, [-HP, 0, 0], () => round(b, 0, 0, 0, .66, 0x59624a, i ? 'm' : GOLD)); } });
  b.at(-1.72, y, -1.2, .7, () => { for (let i = 0; i < 4; i++) { b.box(.6, .2, .3, (i % 2) * .05, .1 + Math.floor(i / 2) * .21, (i % 2) * .33 - .16, i % 3 ? 0x6d7046 : 0x5c5f3b, { bevel: .015 }); b.box(.14, .1, .31, 0, .1 + Math.floor(i / 2) * .21, (i % 2) * .33 - .16, 0xd8d2bd, { bevel: 0 }); } });
  b.part('turret'); const q = .56, Z = .9 * k; hand(b, 'm_conscript', .44, y, Z - 1.35 * k, 2.8, q, 2); hand(b, 'm_kornet', -.36, y, Z - 2.35 * k, .2, q, 1); b.part('body'); hand(b, 'm_conscript', 1.18, y, -1.36, .2, q, 1);
  b.at(-1.4, .95, -2.25, 0, () => flag(b, 1.9, .66)); b.meta.h = 3.4;
}

/* ---------- D-30, 122 mm ----------
   Three trails with the gun turning on the hub, wheels lifted clear, recoil housing over the barrel. 4.9 m of barrel; origin at the hub */
const DG = flat(0x5d5e48, .75, .08), DGD = flat(0x43453a, .78, .08), DGT = flat(0x79704f, .92, .02), RSTY = flat(0x7a4d33, .85, .1), DUN = flat(0x9a8258, .8, .05);
export function d30(b) {
  const Y = 1.02, TZ = -.42;
  b.lathe([[.001, 0], [.42, 0], [.46, .04], [.46, .1], [.3, .16], [.26, .34], [.001, .34]], 0, 0, 0, DGD, { axis: 'y', seg: 18, crease: .5 });
  for (let k = 0; k < 3; k++) b.at(0, 0, 0, PI + k * TAU / 3, () => {
    girder(b, [.12, 0, .16, .4, .15], [1.5, 0, .12, .34, .13], DG); girder(b, [1.48, 0, .12, .34, .13], [2.85, 0, .06, .22, .1], k === 1 ? DUN : DGT); for (const z of [.5, 1.1, 1.8, 2.4]) b.box(.3, .03, .07, 0, .415 - z * .07, z, DGD, { bevel: 0 });
    /* foot plate, picket with its holes, rope */
    b.lathe([[.001, 0], [.2, 0], [.22, .03], [.1, .08], [.001, .08]], 0, 0, 2.8, DGD, { axis: 'y', seg: 12, crease: .5 }); b.box(.1, .62, .05, .06, .42, 2.62, k ? DG : RSTY, { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.04, .05, .06, .06, .26 + i * .13, 2.62, 'k', { bevel: 0 }); hose(b, [[-.12, .26, 1.7], [-.18, .2, 2.1], [-.1, .24, 2.5]], .025, 0x8f8161);
  });
  b.part('turret', [0, 0, 0]); b.cyl(.3, .12, 0, .42, 0, DG, { seg: 18 }); girder(b, [-.62, 0, .46, .72, .3], [.42, 0, .46, .7, .26], DG);
  S2(s => {
    /* wheels up on their swing arms, spring housings below */
    girder(b, [-.05, s * .42, .5, .68, .1], [.32, s * .6, .56, .74, .1], DG); b.cyl(.06, .3, s * .66, .76, .28, DGD, { rz: HP, seg: 8 }); tyre(b, s, .84, .78, .28, .52, .25, .29, s > 0 ? DGT : DUN); for (let i = 0; i < 6; i++) { const a = i * TAU / 6; b.box(.025, .07, .07, s * .945, .78 + Math.sin(a) * .16, .28 + Math.cos(a) * .16, DGD, { bevel: 0 }); } b.cyl(.07, .5, s * .42, .42, -.5, DGD, { rx: HP, rz: 0, seg: 8 });
    plate(b, [[-.85, .68], [.05, .68], [-.12, .98], [-.3, 1.14], [-.55, 1.14], [-.8, .95]], s * .26, s * .32, DG, .01); b.cyl(.09, .06, s * .35, Y, TZ, DGD, { rz: HP, seg: 12 }); bar(b, [s * .4, .52, -.72], [s * .38, .86, -.2], .06, DG, 8); bar(b, [s * .38, .86, -.2], [s * .36, 1.12, .2], .035, BARE, 6);
    const zs = y => .36 - (y - .8) * .5, sh = (p, c) => chunk(b, p.flatMap(([x, y]) => [[s * x, y, zs(y)], [s * x, y + .01, zs(y) - .025]]), c, .005); sh([[.27, .78], [.56, .84], [.62, 1.2], [.56, 1.42], [.27, 1.46]], s > 0 ? DG : RSTY); b.sph(.018, s * .42, 1.3, zs(1.3) + .008, DGD, { seg: 5 });
  });
  bx(b, .12, .2, .14, .44, 1.14, -.72, DGD, .015); bx(b, .13, .15, .17, .46, 1.31, -.72, BLK, .015); b.cyl(.03, .16, .46, 1.45, -.7, BLK, { seg: 8 }); for (const [x, y, z, r] of [[.42, .84, -.86, .13], [-.42, .86, -.78, .12]]) { wheel(b, r, x, y, z); b.box(.014, r * 1.9, .02, x, y, z, BLK, { bevel: 0 }); b.box(.014, .02, r * 1.9, x, y, z, BLK, { bevel: 0 }); b.cyl(.02, .16, x * .8, y, z, 'm', { rz: HP, seg: 6 }); }

  b.part('barrel', [0, Y, TZ], 'turret'); bx(b, .3, .16, 1.5, 0, Y - .2, -.1, DG, .025); b.lathe([[.12, -.3], [.165, -.28], [.165, .74], [.18, .76], [.18, .84], [.12, .86]], 0, Y, 0, DG, { seg: 16, crease: .4 });
  b.loft([[-1.2, .19, .34], [-1.12, .215, .38], [.82, .215, .5], [.95, .18, .46], [.96, .1, .4]].map(([z, w, h]) => ({ at: z, pts: [[-w, .13], [w, .13], [w, h - .1], [w * .7, h - .02], [w * .3, h], [-w * .3, h], [-w * .7, h - .02], [-w, h - .1]] })), 0, Y, 0, DG, { crease: .5 }); for (const z of [-.6, 0, .55]) b.box(.45, .28 + (z + .6) * .05, .05, 0, Y + .3 + (z + .6) * .025, z, DGD, { bevel: 0 }); b.box(.3, .015, .7, 0, Y + .47, .3, DUN, { bevel: 0, rx: -.06 }); S2(s => b.box(.05, .62, .72, s * .25, Y + .02, -1.08, s > 0 ? DG : DUN, { bevel: .012 })); bx(b, .06, .34, .44, .31, Y - .06, -1.4, DGD, .01, { ry: -.3 });

  b.part('tube', [0, Y, TZ], 'barrel'); bx(b, .36, .38, .44, 0, Y - .01, -1.14, IRN, .03); b.cyl(.075, .02, 0, Y, -1.37, 'k', { rx: HP, seg: 10 });
  b.lathe([[.135, -.92], [.135, .9], [.118, .94], [.098, 2.9], [.115, 2.92], [.115, 2.98]], 0, Y, 0, DG, { seg: 16, crease: .4 }); b.lathe([[.112, 1.7], [.12, 1.7], [.118, 1.95], [.11, 1.95]], 0, Y, 0, 't', { seg: 16, crease: .4 });
  b.cyl(.064, .56, 0, Y, 3.24, 'k', { rx: HP, seg: 10 }); for (const [z0, z1, r] of [[2.96, 3.06, .15], [3.22, 3.28, .165], [3.42, 3.52, .165]]) b.lathe([[.066, z0], [r - .012, z0], [r, z0 + .015], [r, z1 - .015], [r - .012, z1], [.066, z1]], 0, Y, 0, DG, { seg: 14, crease: .4, sx: 1.1, sy: .95 }); for (const e of [-1, 1]) chunk(b, [[-.1, e * .09, 3.0], [.1, e * .09, 3.0], [-.09, e * .145, 3.0], [.09, e * .145, 3.0], [-.13, e * .09, 3.48], [.13, e * .09, 3.48], [-.1, e * .157, 3.48], [.1, e * .157, 3.48]], DG, .008, { y: Y }); b.torus(.06, .018, 0, Y - .22, 3.46, IRN, { ry: HP, seg: 8 });
  b.part('body'); b.meta.muzzle = [0, Y, 3.54]; b.meta.elev = .66; b.meta.h = 3.4;
}
const ASHG = [0x8c7a58, 0x93805a, 0x857a50];
export function ashHowitzer(b) {
  const k = .5, y = .05; pad(b, 2.25, 0x9a865f, 0x8a7550, { seed: 33 });
  bank(b, 2.0, 2.32, 2.92, a => (.52 + .16 * vn(a * 2 + 9, 3)) * smooth(2.72, 2.42, Math.abs(a)), ASHG);
  /* ring of old tyres and stones, open behind */
  for (let i = 0; i < 13; i++) { const a = -2.36 + (i + .5) * 4.72 / 13, x = Math.sin(a) * 1.94, z = Math.cos(a) * 1.94; if (i % 4 === 3) { boulder(b, x, y + .02, z, .27, 0x8d7c60); boulder(b, x * 1.06, y + .3, z * 1.06, .17, 0x7d6e56); } else for (let j = 0; j < 2 + (i % 3 === 1); j++) b.torus(.27, .1, x + ((i * 7 + j * 3) % 5 - 2) * .015, y + .1 + j * .185, z + ((i * 3 + j) % 3 - 1) * .02, (i + j) % 5 ? RUBR : 0x3a3834, { rx: HP, seg: 10, rough: .95 }); }
  /* net on poles all round, its hem pegged down outside, clear of the turning gun */
  const n = 13;
  for (let i = 0; i < n; i++) { const a0 = -2.34 + i * 4.68 / n, a1 = a0 + 4.68 / n, hi = 1.16 + .1 * Math.sin(i * 2.3), hj = 1.16 + .1 * Math.sin((i + 1) * 2.3), at = (a, r, h) => [Math.sin(a) * r, h, Math.cos(a) * r]; if (i % 5 === 3) continue;
    const q = [at(a0, 1.82, hi), at(a1, 1.82, hj), at(a0, 2.28, hi * .74), at(a1, 2.28, hj * .74), at(a0, 2.8, .02), at(a1, 2.8, .02)], th = p => [p, [p[0], p[1] - .03, p[2]]]; chunk(b, [q[0], q[1], q[2], q[3]].flatMap(th), CAMO, .004, { surf: 'fabric', rough: 1 }); chunk(b, [q[2], q[3], q[4], q[5]].flatMap(th), CAMO, .004, { surf: 'fabric', rough: 1 });
    if (i % 2 === 0) { const p = at(a0, 1.85, 0); b.cyl(.03, hi + .06, p[0], y + hi / 2, p[2], WOOD, { seg: 5 }); } }
  stand(b, y, k, 0, d30, { grime: .5 }); b.meta.recoil = .45;
  /* shells off the back of a pickup, one crate broken open; a militiaman's scarf-coloured pennant */
  b.at(-1.26, y, -1.5, .6, () => { b.box(.62, .22, .42, 0, .11, 0, 0x6f6440, { bevel: .015 }); b.box(.64, .03, .42, .08, .3, -.24, 0x7d7048, { bevel: 0, rx: -1.1 }); for (let i = 0; i < 4; i++) b.at((i - 1.5) * .13, .24, .18, [-HP, 0, 0], () => round(b, 0, 0, 0, .52, 0x5c6248, 'm')); });
  b.at(1.16, y, -1.62, -.4, () => { b.box(.9, .02, .56, 0, .02, 0, 't', { surf: 'fabric', rough: 1, bevel: 0 }); for (let i = 0; i < 5; i++) b.at((i - 2) * .15, .08, .2, [-HP, 0, i * .1], () => round(b, 0, 0, 0, .52, i % 2 ? 0x5c6248 : 0x75573a, i % 2 ? 'm' : RSTY)); });
  b.part('turret'); const q = .56; hand(b, 'a_militia', .5, y, -.52, 2.6, q, 2); hand(b, 'a_rpg', -.3, y, -1.02, .3, q, 1); b.part('body'); hand(b, 'a_mortar', 1.0, y, -1.32, .3, q, 1);
  b.at(-2.0, .3, -1.32, 0, () => flag(b, 1.5, .56)); b.meta.h = 2.8;
}

/* ---------- Commando Battery: two light guns in a line, their command post raised behind them ---------- */
const DRY = [0x8e8b80, 0x7b786c, 0x9b978a, 0x6d6b60], TURF = [0x6f6c58, 0x6a6a45, 0x5c6b3c], MTP = [0x7c7555, 0x676446, 0x736c4e, 0x5c5b40];
/* fewer sides on everything round and no tyre lugs: two guns at the price of one */
function coarse(b, k, fn) {
  const M = ['lathe', 'cyl', 'torus', 'tube', 'sph'], box = b.box; b.box = (w, h, d, ...a) => (Math.max(w, h, d) < .1 ? b : box.call(b, w, h, d, ...a)); for (const m of M) { const f = b[m]; b[m] = (...a) => { const o = a.at(-1); if (o && o.seg > 10) a[a.length - 1] = { ...o, seg: Math.max(10, Math.round(o.seg * k)) }; return f.apply(b, a); }; }
  fn(); for (const m of [...M, 'box']) delete b[m];
}
/* dry stone wall along points on the ground, `n` courses */
function drystone(b, pts, y, n, seed = 0) {
  const L = [0]; for (let i = 1; i < pts.length; i++) L.push(L[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1])); const len = L.at(-1);
  const at = d => { let i = 1; while (i < L.length - 1 && L[i] < d) i++; const u = (d - L[i - 1]) / (L[i] - L[i - 1]), p = pts[i - 1], q = pts[i]; return [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u, Math.atan2(q[0] - p[0], q[1] - p[1]) - HP]; };
  for (let j = 0; j < n; j++) { const m = Math.round(len / .4) - (j % 2); for (let i = 0; i < m; i++) { const u = (i * 37 + j * 17 + seed * 5) % 11 / 11, [x, z, a] = at((i + .5) * len / m); b.at(x, y + .02 + j * .165, z, a + (u - .5) * .16, () => chunk(b, [-1, 1].flatMap(e => [[e * (.19 + u * .04), 0, -.14], [e * (.2 - u * .03), 0, .14], [e * (.17 + u * .03), .16 + u * .03, -.12], [e * .17, .17 - u * .02, .11]]), DRY[(i * 3 + j) % 4], .02)); } }
}
export function ukCommando(b) {
  const k = .44, y = .05, X = .87, Z = -.04; pad(b, 2.12, 0x7a7458, 0x66603f, { seed: 14 });
  bank(b, 1.98, 2.12, 2.6, a => .3 * smooth(1.5, 1.2, Math.abs(a)), TURF, { st: .24 });
  /* one bay for each gun: a wall round the front, a low one between them */
  drystone(b, Array.from({ length: 13 }, (_, i) => { const a = -1.32 + i * .22; return [Math.sin(a) * 1.96, Math.cos(a) * 1.93]; }), y, 2); drystone(b, [[-1.9, .5], [-1.66, 1.02], [-1.3, 1.46]], y + .33, 1, 3); drystone(b, [[1.3, 1.46], [1.66, 1.02], [1.9, .5]], y + .33, 1, 5); drystone(b, [[0, .72], [0, 1.86]], y, 2, 2);
  /* the guns, each on its own platform, firing in turn */
  const mz = ['', '2'].map((s, i) => { coarse(b, .62, () => stand(b, y, k, 0, q => lightgun(q, { tube: 1, s }), { x: i ? -X : X, z: Z, grime: .3 })); return b.meta.muzzle; }); [b.meta.muzzle, b.meta.muzzle2] = mz;
  const q = .56, c = .085; b.part('turret'); hand(b, 'b_rifle', X + .4, y, Z - .36, 2.7, q, 2, c); hand(b, 'b_nlaw', X - .36, y, Z - .56, .4, q, 1, c); b.part('turret2'); hand(b, 'b_rifle', -X + .38, y, Z - .5, -.4, q, 1, c); hand(b, 'b_nlaw', -X - .36, y, Z - .34, 3.3, q, 2, c); b.part('body');
  /* command post: ridge tent on a stone footing, its front open on a lit map table, a fly in the owner's colour */
  const T = -1.02, B = -1.82, F = y + .34; drystone(b, [[T - .92, B + .44], [T + .92, B + .44]], y, 2, 4); drystone(b, [[T - .94, B - .42], [T - .94, B + .4]], y, 2, 6); drystone(b, [[T + .94, B + .4], [T + .94, B - .42]], y, 2, 7); b.box(1.8, .3, .8, T, y + .16, B, 0x7a7458, { rough: 1, bevel: 0 });
  const w = .84, d = .4, top = .84, eave = .42; for (const s of [-1, 1]) { chunk(b, [[-w, top, 0], [w, top, 0], [-w, eave, s * d], [w, eave, s * d]].flatMap(p => [p, [p[0], p[1] - .025, p[2]]]).map(p => [p[0] + T, p[1] + F, p[2] + B]), MTP[s > 0 ? 0 : 1], .004, { surf: 'fabric', rough: 1 }); chunk(b, [[s * w, 0, -d], [s * w, 0, d], [s * w, eave, -d], [s * w, eave, d], [s * w, top - .02, 0]].flatMap(p => [p, [p[0] - s * .025, p[1], p[2]]]).map(p => [p[0] + T, p[1] + F, p[2] + B]), MTP[2], .004, { surf: 'fabric', rough: 1 }); }
  chunk(b, [[-w, 0], [w, 0], [-w, eave], [w, eave]].flatMap(p => [[p[0] + T, p[1] + F, B - d], [p[0] + T, p[1] + F, B - d + .025]]), MTP[3], .004, { surf: 'fabric', rough: 1 });
  for (const s of [-1, 1]) chunk(b, [[-.34, top + .02, 0], [.34, top + .02, 0], [-.34, eave + .1, s * .31], [.34, eave + .1, s * .31]].flatMap(p => [p, [p[0], p[1] - .02, p[2]]]).map(p => [p[0] + T, p[1] + F, p[2] + B]), 't', .004, { surf: 'fabric', rough: 1 });
  for (const s of [-1, 0, 1]) b.cyl(.02, eave, T + s * w * .96, F + eave / 2, B + d, WOOD, { seg: 5 }); b.box(.8, .03, .34, T, F + .24, B + .02, 0x9b8a5f, { bevel: 0 }); b.box(.62, .006, .26, T, F + .26, B + .02, [0xe9e2c8, 0, 0, 0, .35, .9], { bevel: 0 }); for (const s of [-1, 1]) b.box(.03, .24, .3, T + s * .36, F + .12, B + .02, WOOD, { bevel: 0 }); bx(b, .2, .16, .14, T + .56, F + .1, B - .1, 0x4c5238, .015);
  whip(b, T - .8, F + .3, B - .3, 1.5); whip(b, T + .74, F + .3, B - .34, 1.15);
  /* net on poles over the ready rounds, its hem down behind */
  const N = 1.12, C = -1.72, P = (u, v) => [N + u * 1.0 + .05 * Math.sin(v * 9), y + (v < .62 ? 1.08 - .1 * Math.cos(u * 5.2) - .16 * Math.abs(u) ** 3 - v * .22 : .94 - (v - .62) * 2.2 - .08 * Math.cos(u * 5.2)), C + .46 - v * 1.02 - .04 * Math.cos(u * 7)], V = [0, .32, .62, 1];
  for (let i = 0; i < 5; i++) for (let j = 0; j < 3; j++) { if (i === 3 && j === 0) continue; const u = -1 + i * .4; chunk(b, [P(u, V[j]), P(u + .4, V[j]), P(u, V[j + 1]), P(u + .4, V[j + 1])].flatMap(p => [p, [p[0], p[1] - .025, p[2]]]), CAMO, .004, { surf: 'fabric', rough: 1 }); }
  for (const [u, v] of [[-.96, .02], [0, .02], [.96, .02], [-.96, .62], [.96, .62]]) { const p = P(u, v); b.cyl(.024, p[1] - y + .05, p[0], (p[1] + y) / 2, p[2], WOOD, { seg: 5 }); }
  b.at(N - .3, y, C - .02, 0, () => { b.box(1.0, .05, .4, 0, .03, 0, WOOD, { bevel: 0 }); for (let i = 0; i < 12; i++) round(b, (i % 6 - 2.5) * .15, .055, i < 6 ? -.09 : .09, .4, OD, i % 4 ? 'm' : 0xc8b04a); }); b.at(N + .56, y, C, .15, () => { bx(b, .34, .26, .34, 0, .13, 0, 0x4c5238, .02); b.box(.35, .04, .35, 0, .2, 0, 0xc9a93c, { bevel: 0 }); bx(b, .3, .24, .3, .02, .38, 0, 0x555b3e, .02); });
  b.at(.0, .3, -2.08, 0, () => flag(b, 1.5, .54)); b.meta.h = 2.6;
}
