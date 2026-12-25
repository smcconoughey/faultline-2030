/* Howitzers dug in to command the ground below. The guns are drawn in metres: muzzle at +z, ground at y = 0, +x on the gun's left, bore level.
   Parts: turret (the whole gun, its crew swing it round), barrel (everything that elevates), tube (what runs back in the cradle). */
import { G, P, WOOD, BAG, OD, bagWall, bagRing, crewGunner } from '../models_bld.js';
import { S2, flat, bx, chunk, plate, whip } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';
import { deckhand } from '../units/people.js';
import { stand } from './launchers.js';
import { vn } from './eastkit.js';
import { surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';

const OG = flat(0x59664c, .58, .15), OGD = flat(0x424d39, .66, .15), BARE = [0xb4b8bb, 0, 0, .85, 0, .3], BLK = flat(0x1d1f1f, .8, .1), RUBR = flat(0x17181a, .85, 0), LABEL = flat(0xe4e0d6, .5, 0), REDL = flat(0xb03426, .5, 0), GLS = [0x1c2a30, 0, 0, .7, 0, .12],
  LINER = 0xcdb98c, LINER2 = 0xbda878, FILL = 0x8a7450, SOILT = 0x93805c, STONE = 0xa3947a, WIRE = 0x9ea6a8, BRASS = [0xb08a3e, 0, 0, .8, 0, .35];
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
const round = (b, x, y, z, k, col = OD, tip = 'm') => { b.lathe([[.075, 0], [.0775, .42], [.06, .62], [.026, .76]], x, y, z, col, { axis: 'y', seg: 8, crease: .6, sx: k, sy: k, sz: k }); b.cyl(.026 * k, .08 * k, x, y + .8 * k, z, tip, { seg: 6, rt: .5 }); };
/* road wheel: ribbed tyre and a dished hub showing on side s */
function tyre(b, s, x, y, z, r, w, h, rim) {
  b.lathe([[h, -w / 2], [r * .9, -w / 2], [r, -w * .36], [r, -.02], [r - .014, -.012], [r - .014, .012], [r, .02], [r, w * .36], [r * .9, w / 2], [h, w / 2]], s * x, y, z, RUBR, { axis: 'x', seg: 20, crease: .5 });
  const p = [[.001, .03], [h * .3, .03], [h * .36, -.03], [h * .84, -.05], [h, .01], [h * 1.04, -.06]].map(([q, t]) => [q, s * (w / 2 + t)]); b.lathe(s > 0 ? p.reverse() : p, s * x, y, z, rim, { axis: 'x', seg: 16, crease: .4 }); b.cyl(h, .02, s * x, y, z, BLK, { rz: HP, seg: 14 });
}
/* figure of the gun crew, k life size: pose 1 has both hands out in front */
const hand = (b, x, y, z, ry, k, look, pose) => deckhand(b, x, y, z, look[0], look[1], { scale: k, ry, pose, legs: look[2], vest: look[3], cell: .1 });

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
    bx(b, .34, .34, .4, s * .66, .36, .55, OG, .03); b.cyl(.09, .48, s * .84, .36, .55, OGD, { seg: 10 }); chunk(b, [...sec(.55, .12, .46), ...sec(1.9, .06, .54)], OG, .02); chunk(b, [...sec(1.93, .06, .55, .115), ...sec(2.12, .06, .55, .115)], OG, .015); chunk(b, [...sec(2.1, .06, .54, .095), ...sec(2.8, .05, .47, .095), ...sec(3.85, .03, .2, .085)], OG, .02); chunk(b, [...sec(3.86, .0, .17, .17), ...sec(4.3, 0, .03, .17)], OG, .01);
    b.cyl(.04, .26, s * X(1.3), .32, 1.3, BARE, { rz: HP, seg: 8 }); b.cyl(.045, .24, s * X(2.9), .28, 2.9, OGD, { rz: HP, seg: 8 }); bar(b, [s * .8, .78, .9], [s * 1.12, .56, 2.0], .075, OG, 12); bar(b, [s * 1.0, .64, 1.6], [s * 1.18, .5, 2.2], .04, BARE, 8); b.box(.2, .24, .24, s * .74, .72, .9, OGD, { bevel: 0 });
    /* wheel up on its arm */
    tyre(b, s, 1.19, .5, 2.91, .47, .34, .3, OG); for (let i = 0; i < 10; i++) { const a = i * TAU / 10; b.box(.03, .05, .05, s * 1.33, .5 + Math.sin(a) * .22, 2.91 + Math.cos(a) * .22, OGD, { rx: -a, bevel: 0 }); } chunk(b, [[s * .5, .36, 1.75], [s * .72, .36, 1.75], [s * .5, .58, 1.75], [s * .72, .58, 1.75], [s * .8, .4, 2.95], [s * 1.0, .4, 2.95], [s * .8, .6, 2.95], [s * 1.0, .6, 2.95]], OG, .02); 
    /* trail: short arm up from the base plate, then down to the spade dug in behind */
    const h = [s * .52, .24, -.12], n = [s * 1.02, .52, -.82], e = [s * 1.34, .1, -1.72]; const link = (p, q, w0, h0, w1, h1) => chunk(b, [[p, w0, h0], [q, w1, h1]].flatMap(([c, w, t]) => [-1, 1].flatMap(o => [[c[0] + o * w * .82, c[1] - t, c[2] + o * w * s * .5], [c[0] + o * w * .82, c[1] + t, c[2] + o * w * s * .5]])), OG, .02);
    link(h, n, .15, .13, .13, .14); link(n, e, .13, .14, .11, .1); b.cyl(.1, .34, ...n, OGD, { rz: HP, ry: -s * .55, seg: 12 }); b.torus(.07, .022, n[0] + s * .06, n[1] + .16, n[2], 'm', { seg: 8 }); bar(b, [s * .72, .52, -.3], [s * 1.2, .34, -1.35], .05, OGD, 8);
    b.at(e[0], 0, e[2], s * -.32, () => { chunk(b, [[-.52, .36, .05], [.52, .36, .05], [-.52, .36, 0], [.52, .36, 0], [-.52, -.14, -.22], [.52, -.14, -.22], [-.52, -.14, -.26], [.52, -.14, -.26]], OG, .01); for (const x of [-.42, -.14, .14, .42]) chunk(b, [[x - .015, .34, .04], [x + .015, .34, .04], [x - .015, .34, .16], [x + .015, .34, .16], [x - .015, -.12, -.22], [x + .015, -.12, -.22]], OGD, .003); b.sph(.5, 0, -.12, -.35, SOILT, { sy: .42, sx: 1.25, seg: 9, rough: 1 }); });
    /* gunner's side: column, sight on its mount, handwheels, seat of the elevating gear */
    chunk(b, [[s * .3, .3, -.4], [s * .52, .3, -.4], [s * .3, .3, .28], [s * .52, .3, .28], [s * .34, .98, -.3], [s * .52, .98, -.3], [s * .34, .98, .1], [s * .52, .98, .1]], OG, .02); b.cyl(.13, .06, s * .55, .65, -.02, OGD, { rz: HP, seg: 14 }); bx(b, .2, .44, .24, s * .56, 1.12, -.36, OG, .02); bx(b, .26, .2, .3, s * .6, 1.42, -.4, BLK, .02); b.cyl(.05, .3, s * .62, 1.62, -.36, BLK, { rx: HP, seg: 10 }); b.cyl(.055, .012, s * .62, 1.62, -.52, GLS, { rx: HP, seg: 10 }); b.box(.1, .16, .12, s * .62, 1.76, -.34, BLK, { bevel: 0 });
    wheel(b, .2, s * .74, 1.02, -.08); for (const a of [0, 1, 2]) b.box(.018, .38, .025, s * .74, 1.02, -.08, BLK, { rx: a * PI / 3, bevel: 0 }); b.cyl(.03, .26, s * .64, 1.02, -.08, 'm', { rz: HP, seg: 7 }); wheel(b, .13, s * .7, .74, -.42); b.cyl(.025, .2, s * .62, .74, -.42, 'm', { rz: HP, seg: 6 }); b.box(.2, .2, .16, s * .58, .86, .22, OGD, { bevel: 0 });
  });
  whip(b, 1.62, .1, 3.72, 2.3);

  /* ---- elevating mass: rails back to the trunnions, cradle of four tubes, gear on top ---- */
  const Y = 1.01; b.part('barrel', [0, .65, -.05], 'turret'); S2(s => {
    plate(b, [[-.18, .56], [.1, .52], [1.7, .74], [2.35, .74], [2.35, 1.2], [1.5, 1.12], [.1, .84], [-.18, .74]], s * .235, s * .285, OG, .012); b.cyl(.12, .08, s * .27, .65, -.05, OGD, { rz: HP, seg: 14 });
    for (const [y, z0, z1] of [[1.195, 1.85, 4.98], [.795, 2.0, 5.0]]) b.lathe([[.001, z0], [.05, z0], [.082, z0 + .05], [.084, z0 + .1], [.084, z1 - .1], [.07, z1 - .03], [.03, z1], [.001, z1]], s * .27, y, 0, OG, { seg: 12, crease: .6 });
    /* side panel with its oval holes, two straps */
    bx(b, .04, .36, 2.55, s * .315, Y - .01, 3.6, OG, .01); for (let i = 0; i < 6; i++) b.cyl(.062, .006, s * .338, Y - .02, 2.62 + i * .33, BLK, { rz: HP, seg: 8, sz: 1.7 }); b.box(.006, .13, .24, s * .338, Y + .02, 4.62, BLK, { bevel: 0 }); for (const z of [2.95, 4.05]) b.box(.03, .58, .06, s * .352, Y - .015, z, OGD, { bevel: .008 });
    hose(b, [[s * .37, .74, 2.6], [s * .38, .68, 3.2], [s * .36, .7, 3.9], [s * .37, .62, 4.5], [s * .3, .76, 4.95]], .02, RUBR); hose(b, [[s * .36, 1.12, 2.4], [s * .4, .98, 2.2], [s * .4, .8, 1.7], [s * .5, .7, 1.1]], .022, RUBR);
    /* balancing cylinders: fat housings with a warning label, bright rods to the trunnion frame */
    b.lathe([[.001, 1.02], [.1, 1.02], [.125, 1.06], [.125, 1.9], [.135, 1.92], [.135, 2.0], [.1, 2.03], [.001, 2.03]], s * .43, 1.14, 0, OG, { seg: 14, crease: .5 }); b.lathe([[.128, 1.25], [.13, 1.25], [.13, 1.62], [.128, 1.62]], s * .43, 1.14, 0, LABEL, { seg: 14, crease: .4 }); for (const z of [1.3, 1.42, 1.54]) b.lathe([[.129, z], [.133, z], [.133, z + .035], [.129, z + .035]], s * .43, 1.14, 0, REDL, { seg: 14, crease: .4 }); bar(b, [s * .43, 1.14, 1.04], [s * .42, .98, .2], .045, BARE, 8);
  });
  for (const [z, h] of [[4.86, .56], [2.3, .5]]) { b.box(.56, .06, .1, 0, Y + .2, z, OG, { bevel: .01 }); b.box(.56, .08, .1, 0, Y - .24, z, OG, { bevel: .01 }); } S2(s => b.box(.05, .42, .06, s * .2, Y, 4.93, OG, { bevel: .01 })); bx(b, .4, .1, 2.3, 0, .76, 3.55, OGD, .02);
  /* recuperator along the top, muzzle velocity radar, fire control and power boxes */
  b.lathe([[.001, 2.42], [.07, 2.42], [.092, 2.46], [.092, 3.68], [.075, 3.74], [.001, 3.74]], -.1, 1.385, 0, OG, { seg: 14, crease: .5 }); for (const z of [2.6, 3.55]) b.box(.3, .16, .07, -.08, 1.31, z, OGD, { bevel: 0 }); b.cyl(.045, .5, .1, 1.36, 3.2, OG, { rx: HP, seg: 8 });
  bx(b, .3, .16, .3, .12, 1.36, 2.45, OG, .02); b.cyl(.17, .2, .12, 1.56, 2.45, OGD, { seg: 16 }); b.cyl(.15, .02, .12, 1.67, 2.45, BLK, { seg: 16 }); bx(b, .36, .28, .4, .12, 1.5, 3.02, OG, .02); b.box(.24, .16, .006, .12, 1.52, 2.815, BLK, { bevel: 0 }); bx(b, .24, .22, .18, .14, 1.44, 3.62, OG, .02, { rx: -.3 }); bx(b, .3, .1, .5, -.12, 1.3, 2.05, OGD, .02);
  /* loading tray under the breech opening */
  b.ext([[-.16, .07], [-.115, -.045], [0, -.1], [.115, -.045], [.16, .07], [.145, .075], [.1, -.03], [0, -.082], [-.1, -.03], [-.145, .075]], 1.25, 0, Y - .06, .98, BARE, { ry: HP, bevel: 0 }); for (const z of [.5, 1.4]) b.box(.5, .06, .08, 0, Y - .2, z, OGD, { bevel: 0 }); b.box(.46, .05, .06, 0, .66, .12, OG, { bevel: .01 });

  /* ---- tube: breech ring and screw, bright sleeve, collar, tapering tube, double-baffle brake ---- */
  b.part('tube', [0, .65, -.05], 'barrel'); b.lathe([[.08, 1.62], [.2, 1.62], [.225, 1.66], [.225, 2.02], [.19, 2.06], [.155, 2.08], [.155, 6.16], [.17, 6.18], [.17, 6.3], [.145, 6.33]], 0, Y, 0, BARE, { seg: 18, crease: .4 }); b.lathe([[.0, 1.6], [.21, 1.6], [.232, 1.65], [.232, 1.98], [.2, 2.03]], 0, Y, 0, OGD, { seg: 20, crease: .4 }); bx(b, .16, .2, .1, .16, Y + .16, 1.62, OG, .015); b.cyl(.07, .02, 0, Y, 1.594, 'k', { rx: HP, seg: 12 });
  b.lathe([[.158, 6.12], [.174, 6.16], [.174, 6.33], [.15, 6.37], [.118, 7.9], [.112, 8.08], [.135, 8.1], [.14, 8.13], [.14, 8.2], [.0, 8.2]], 0, Y, 0, OG, { seg: 18, crease: .4 });
  for (const [z, l, r] of [[8.33, .055, .155], [8.5, .21, .165]]) b.lathe([[.08, z], [r - .01, z], [r, z + .02], [r, z + l - .02], [r - .01, z + l], [.08, z + l], [.08, z]], 0, Y, 0, OG, { seg: 16, crease: .4, sx: 1.16, sy: .92 }); S2(e => chunk(b, [[-.1, e * .085, 8.16], [.1, e * .085, 8.16], [-.1, e * .13, 8.16], [.1, e * .13, 8.16], [-.13, e * .08, 8.56], [.13, e * .08, 8.56], [-.12, e * .148, 8.56], [.12, e * .148, 8.56]], OG, .01, { y: Y })); b.cyl(.079, .5, 0, Y, 8.45, 'k', { rx: HP, seg: 12 });
  b.part('body'); b.meta.muzzle = [0, Y, 8.75]; b.meta.elev = .72; b.meta.h = 5.2;
}

/* ---------- Howitzer Firebase ---------- */
const TAN = [0x8a7d5b, 0x5d5b43, 0x7a6e50, 0x5b5a40];
export function usHowitzer(b) {
  const k = .47, y = .06; pad(b, 2.2, STONE, SOILT, { seed: 3 });
  /* ring of filled wire baskets, open behind; two of them carry the owner's marker panels */
  const n = 13, gap = .36; for (let i = 0; i < n; i++) { const a = -PI + gap + (i + .5) * (TAU - 2 * gap) / n; b.at(Math.sin(a) * 2.02, y - .1, Math.cos(a) * 2.02, a, () => basket(b, .88, .56, .42, i)); }
  for (const s of [-1, 1]) b.at(Math.sin(PI - s * .3) * 2.02, y, Math.cos(PI - s * .3) * 2.02, PI - s * .3, () => bagWall(b, .5, 2));
  stand(b, y, k, 0, m777, { dz: -1.15, grime: .3 }); b.meta.recoil = .5;
  /* section of the gun: chief, gunner, assistant gunner and two loaders move with it */
  b.part('turret'); const q = .56, Z = -1.15 * k; hand(b, .52, y, Z - .2, -.35, q, TAN, 1); hand(b, -.5, y, Z - .14, .4, q, TAN, 1); hand(b, -.1, y, Z - .86, .1, q, TAN, 1); b.part('body');
  /* ready rounds on planks, charge canisters under a cover, Excalibur in its long containers */
  b.at(-1.72, y - .06, -1.78, PI / 4 + PI, () => { b.box(.86, .05, .44, 0, .03, 0, WOOD, { bevel: 0 }); for (let i = 0; i < 10; i++) round(b, (i % 5 - 2) * .16, .055, (i < 5 ? -.1 : .1), .48, i > 7 ? 0xd9d6c8 : OD); });
  b.at(1.74, y - .06, -1.76, -PI / 4 - PI, () => { b.box(.8, .05, .56, 0, .03, 0, WOOD, { bevel: 0 }); for (let j = 0; j < 2; j++) for (let i = 0; i < 4 - j; i++) b.cyl(.09, .5, (i - (3 - j) / 2) * .19, .14 + j * .16, 0, j ? 0x55603f : OD, { rx: HP, seg: 10 }); bx(b, .84, .03, .4, 0, .4, -.02, 't', .01, { rz: .04, surf: 'fabric' }); });
  b.meta.h = 3.4;
}
/* one filled basket: liner folded over the wire, soil inside; every fourth one of a ring carries the owner's marker panel */
function basket(b, w, h, d, i) {
  b.box(w, h, d, 0, h / 2, 0, i % 3 === 1 ? LINER2 : LINER, { rough: .95, bevel: .045 }); b.box(w - .12, .05, d - .1, 0, h, 0, FILL, { rough: 1, bevel: 0 });
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.box(.028, h + .03, .028, x * (w / 2 - .01), h / 2, z * d / 2, WIRE, { bevel: 0 }); for (const z of [-1, 1]) for (const v of [.5, .99]) b.box(w, .016, .016, 0, h * v, z * (d / 2 + .006), WIRE, { bevel: 0 });
  if (i % 4 === 2) { const o = { bevel: .01, rough: .9, surf: 'fabric' }; b.box(w * .8, .03, d + .1, 0, h + .035, 0, 't', o); b.box(w * .8, h * .5, .03, 0, h * .78, d / 2 + .035, 't', o); }
}
