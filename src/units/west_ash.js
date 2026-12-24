/* Ashfall Front: civilian trucks and Cold War relics rebuilt out of scrap. Forward is +z, ground at y = 0. */
import { HP, PI } from '../util.js';
import { CRATE, TAN, CANVAS, RUST, RUB } from './common.js';
import { TANK } from './armor.js';
import { CAR, TRUCK } from './wheeled.js';
import { DRONE, foil, fin, fus, naca, spl, prop } from './air.js';
import { gunner } from './people.js';
import {
  TAU, lat, P2, P3, LAMP, TAIL, AMB, GUNM, HOLE, CHROME, SENS, cv, cvm, cv2, gear, tyre, frame, bar, rail, grille, hatch, cupola, lampSet, tail, eye, whip, jerry, roll, crate, lump, cannon, mg, lean, pane, pane2, groove2, sitter, grow, M_LORRY, M_TANK,
} from './west_kit.js';

const PL = [0x6a6459, 0, 0, .35, 0, .7], RST = [0x8a4a2a, 0, 0, .1, 0, .95], CREAM = 0x948a70, BLU = 0x44708a, OLV = 0x565c3c, WIRE = 0xb0281e, SACK = 0xa08a5c, RED = 0x9c2f22, OCH = 0xb07c2c, YEL2 = 0xd8a818;
const arch = (zc, yc, r, n = 9) => Array.from({ length: n + 1 }, (_, i) => [zc - Math.cos(i / n * PI) * r, yc + Math.sin(i / n * PI) * r]);
/* 200-litre drum with rolling hoops */
const drum = (b, x, y, z, c, o = {}) => lat(b, [[.001, 0], [.26, 0], [.27, .03], [.26, .25], [.28, .27], [.26, .29], [.26, .53], [.28, .55], [.26, .57], [.26, .78], [.25, .8], [.001, .79]], x, y, z, c, { axis: 'y', seg: 14, crease: .5, rough: .8, ...o });
/* drum lying across the hull */
const drum2 = (b, x, y, z, c) => lat(b, [[.001, -.5], [.24, -.5], [.27, -.46], [.27, -.17], [.285, -.15], [.27, -.13], [.27, .13], [.285, .15], [.27, .17], [.27, .46], [.24, .5], [.001, .5]], x, y, z, c, { axis: 'x', seg: 16 }), OPTB = [0x2a1210, 0, 0, .9, 0, .1];
/* gas bottle, standing or lying */
const bottle = (b, x, y, z, c, o = {}) => lat(b, [[.001, 0], [.16, 0], [.17, .04], [.17, .62], [.13, .74], [.06, .78], [.06, .88], [.001, .88]], x, y, z, c, { axis: 'y', seg: 12, crease: .7, ...o });
/* irregular welded plate with bolt heads, lying in the x-plane of a flank */
const patchPlate = (b, s, x, y, z, h, l, col, tilt = 0) => { b.box(.045, h, l, s * x, y, z, col, { rz: s * tilt, bevel: .012 }); for (const u of [-1, 1]) for (const v of [-1, 1]) b.sph(.022, s * (x + .03), y + v * (h / 2 - .06), z + u * (l / 2 - .07), 'd', { seg: 5 }); };

/* long-wheelbase desert pickup in metres, solved from two maker's photos: 5.25 x 1.8 x 1.96, axles at 1.83 and -1.35.
   C body, D odd door, o.team = bonnet panel, o.bull, o.snork */
const WR = .405, FLARE = [[1.3, .58], [1.42, .87], [1.56, .95], [2.03, .95], [2.16, .87], [2.21, .77], [2.28, .77], [2.22, .93], [2.06, 1.02], [1.53, 1.02], [1.35, .91], [1.22, .56]];
function rig(b, C, D, o = {}) {
  for (const s of [-1, 1]) for (const z of [-1.35, 1.83]) tyre(b, s * .74, WR, z, WR, .25, { rim: o.rim || (z > 0 && s > 0 ? RST : 'd'), lugs: 14, q: .6 });
  b.sym(s => { b.box(.1, .16, 4.7, s * .42, .64, -.05, 'k', { bevel: .015 }); for (const z of [-1.35, 1.83]) b.tube([[s * .5, .62, z - .55], [s * .5, .47, z - .2], [s * .5, .47, z + .2], [s * .5, .6, z + .55]], .035, 'k', { seg: 4, n: 6 }); }); for (const z of [-1.35, 1.83]) { b.cyl(.05, 1.3, 0, WR, z, 'k', { rz: HP, seg: 7 }); b.sph(.15, z < 0 ? 0 : .2, WR, z, 'k', { seg: 8 }); } b.box(.9, .3, 1.5, 0, .72, 1.6, 'k', { bevel: .04 });
  /* cab tub, wing tops tapering to the nose, valance, flares */
  cvm(b, [-.2, 1.14].flatMap(z => [[.8, .55, z], [.835, .72, z], [.84, .98, z], [.82, 1.27, z], [.78, 1.3, z]]), C, { bv: .02 });
  cvm(b, [[.83, .93, 1.12], [.83, 1.22, 1.12], [.77, 1.29, 1.12], [.73, .93, 2.44], [.72, 1.06, 2.46], [.67, 1.1, 2.42]], C, { bv: .035 }); cvm(b, [[.74, .78, 2.24], [.74, .95, 2.24], [.7, .78, 2.47], [.71, .95, 2.5]], C, { bv: .02 });
  cv2(b, [[.6, .56, 1.1], [.83, .56, 1.1], [.6, .56, 1.31], [.83, .56, 1.31], [.6, .95, 1.1], [.83, .95, 1.1], [.6, .95, 1.55], [.82, .95, 1.55]], C, { bv: .01 });
  b.sym(s => b.ext(FLARE, .09, s * .84, 0, 0, s > 0 ? 'd' : C, { bevel: .015 }));
  /* bonnet with its raised middle, shut lines, wipers */
  cvm(b, [[.63, 1.27, 1.17], [.56, 1.345, 1.22], [.5, 1.17, 2.36], [.6, 1.07, 2.45]], C, { bv: .03 }); if (o.team !== 0) b.box(.92, .03, .86, 0, 1.283, 1.76, 't', { rx: .152, bevel: .01 }); else b.box(.6, .025, .5, .16, 1.285, 1.72, RST, { rx: .152, bevel: .01 });
  /* nose: black panel, round lamps, bars, corner lamps, slots */
  b.box(1.38, .2, .05, 0, .96, 2.49, 'k', { bevel: .015 }); for (let i = 0; i < 4; i++) b.box(.8, .018, .03, 0, .9 + i * .042, 2.52, 'm', { bevel: 0 }); b.sym(s => { lat(b, [[.082, 0], [.1, .02], [.1, .05], [.082, .06]], s * .55, .96, 2.49, 'd', { seg: 14 }); b.cyl(.08, .03, s * .55, .96, 2.525, LAMP, { rx: HP, seg: 14 }); b.box(.05, .13, .17, s * .735, .99, 2.36, AMB, { ry: -s * .08, bevel: .012 }); b.box(.3, .035, .02, s * .2, .815, 2.49, HOLE, { bevel: 0 }); });
  /* steel bumper wrapping back to the arches */
  cvm(b, [[.72, .5, 2.64], [.72, .74, 2.63], [.7, .48, 2.52], [.7, .77, 2.5]], PL, { bv: .02 }); cv2(b, [[.7, .5, 2.64], [.7, .74, 2.63], [.7, .5, 2.52], [.7, .77, 2.5], [.88, .53, 2.24], [.88, .73, 2.24], [.8, .53, 2.24], [.8, .73, 2.24]], PL, { bv: .02 }); b.sym(s => b.torus(.05, .014, s * .42, .49, 2.63, 'm', { seg: 10, ry: HP }));
  if (o.bull !== 0) { b.tube([[-.5, .6, 2.69], [-.5, 1.06, 2.72], [-.38, 1.18, 2.7], [.38, 1.18, 2.7], [.5, 1.06, 2.72], [.5, .6, 2.69]], .03, 'k', { seg: 7, tension: .2 }); bar(b, [-.5, .87, 2.71], [.5, .87, 2.71], .024, 'k', 6); }
  /* glasshouse: dark block, pillars, solid rear quarter, crowned roof */
  cvm(b, [[.75, 1.27, -.12], [.7, 1.27, 1.12], [.75, 1.32, -.12], [.7, 1.32, 1.12], [.655, 1.86, -.12], [.61, 1.86, .74]], SENS, { bv: .012 });
  cvm(b, [[.8, 1.27, -.2], [.8, 1.27, .08], [.7, 1.86, -.2], [.7, 1.86, .1], [.79, 1.33, -.2], [.79, 1.33, .1]], C, { bv: .015 }); b.box(.94, .32, .02, 0, 1.6, -.205, SENS, { bevel: .01 }); b.box(1.0, .38, .012, 0, 1.6, -.2, 'k', { bevel: 0 });
  cvm(b, [[.71, 1.82, -.2], [.67, 1.82, .79], [.7, 1.88, -.2], [.65, 1.88, .74], [.55, 1.955, -.14], [.5, 1.945, .58]], C, { bv: .03 });
  b.sym(s => { const q = (x, y, z) => [s * x, y, z]; bar(b, q(.755, 1.29, 1.13), q(.64, 1.84, .76), .035, C, 7); bar(b, q(.775, 1.31, .12), q(.685, 1.83, .1), .03, C, 6); bar(b, q(.8, 1.3, -.1), q(.77, 1.3, 1.1), .03, C, 6); bar(b, q(.765, 1.33, .9), q(.7, 1.68, .82), .012, 'k', 4); bar(b, q(.1, 1.36, 1.1), q(.42, 1.42, 1.06), .01, 'k', 4);
    /* door lines, handle, vent, step, mirror, mud guard behind the front wheel */
    for (const z of [1.1, .09]) b.box(.012, .7, .018, s * .84, .92, z, HOLE, { bevel: 0 }); b.box(.022, .035, .15, s * .84, 1.16, .22, 'k', { bevel: .006 }); b.box(.016, .09, .2, s * .828, 1.17, -.07, 'k', { bevel: 0 }); b.box(.14, .045, 1.24, s * .84, .515, .5, 'k', { bevel: .012 }); b.box(.02, .15, .5, s * .836, .66, .3, RST, { bevel: .006 }); b.box(.018, .1, .3, s * .8, 1.02, 2.0, RST, { ry: -s * .08, bevel: .006 });
    rail(b, [[s * .8, 1.3, 1.02], [s * .94, 1.36, 1.0], [s * .94, 1.42, .98]], .014, 'k', 4); b.box(.17, .25, .08, s * .97, 1.44, .97, 'k', { bevel: .02 }); b.box(.13, .2, .01, s * .97, 1.44, .927, SENS, { bevel: 0 }); b.box(.24, .3, .02, s * .74, .42, 1.3, 'k', { rx: .12, bevel: 0 }); });
  b.box(.02, .62, .96, .84, .93, .6, D, { bevel: .006 });
  /* raised air intake up the right-hand windscreen pillar */
  if (o.snork !== 0) { cv(b, [[-.8, 1.2, 1.24], [-.68, 1.24, 1.24], [-.8, 1.32, 1.24], [-.7, 1.35, 1.24], [-.79, 1.14, 1.9], [-.68, 1.16, 1.9]], 'k', { bv: .02 }); b.tube([[-.76, 1.26, 1.36], [-.78, 1.38, 1.18], [-.74, 1.7, .95], [-.73, 1.86, .9]], .05, 'k', { seg: 8, tension: .3 }); lat(b, [[.05, 0], [.1, .02], [.1, .05], [.07, .07], [.06, .16], [.001, .17]], -.73, 1.85, .9, 'k', { axis: 'y', seg: 12, crease: .6 }); }
}
/* drop-side bed behind it: floor .82, rim 1.26, square arches, loading frame against the cab, spare wheel */
function bed(b, C, o = {}) {
  b.box(1.62, .05, 2.36, 0, .8, -1.39, 'd', { bevel: .01 }); for (let i = 0; i < 7; i++) b.box(.07, .02, 2.32, -.66 + i * .22, .832, -1.39, 'k', { bevel: 0 }); b.box(1.64, .46, .05, 0, 1.03, -.22, C, { bevel: .012 });
  b.sym(s => { b.ext([[-2.58, .75], [-1.8, .75], [-1.63, 1.0], [-1.07, 1.0], [-.93, .73], [-.2, .72], [-.2, 1.26], [-2.58, 1.26]], .06, s * .82, 0, 0, C, { bevel: .015 }); b.box(.09, .05, 2.4, s * .835, 1.255, -1.39, C, { bevel: .012 }); for (let i = 0; i < 5; i++) b.box(.02, .07, .035, s * .885, 1.21, -.45 - i * .47, 'k', { bevel: 0 });
    b.ext([[-1.8, .75], [-1.63, 1.0], [-1.07, 1.0], [-.93, .73], [-.86, .73], [-1.03, 1.06], [-1.67, 1.06], [-1.87, .75]], .05, s * .855, 0, 0, s < 0 ? 'd' : C, { bevel: .01 }); b.box(.26, .2, .8, s * .68, .92, -1.35, 'd', { bevel: .03 }); b.box(.02, .035, 2.3, s * .853, 1.12, -1.39, C, { bevel: 0 });
    b.box(.26, .09, .03, s * .66, .765, -2.61, TAIL, { bevel: 0 }); b.box(.26, .36, .02, s * .72, .5, -1.84, 'k', { rx: -.1, bevel: 0 }); b.cyl(.045, .66, s * .46, .66, -2.67, 'm', { rz: HP, seg: 8 }); b.box(.06, .1, .2, s * .4, .67, -2.58, 'k', { bevel: 0 }); });
  b.box(1.62, .14, .05, 0, .765, -2.58, C, { bevel: .01 }); if (o.gate !== 0) { b.box(1.6, .42, .05, 0, 1.05, -2.6, o.gate || 't', { bevel: .012 }); b.box(1.64, .04, .07, 0, 1.262, -2.6, C, { bevel: .01 }); }
  if (o.rack !== 0) { b.tube([[-.72, 1.26, -.27], [-.68, 1.8, -.27], [-.56, 1.93, -.27], [.56, 1.93, -.27], [.68, 1.8, -.27], [.72, 1.26, -.27]], .026, 'k', { seg: 6, n: 20, tension: .2 }); for (const x of [-.4, -.13, .13, .4]) bar(b, [x, 1.26, -.27], [x, 1.93, -.27], .018, 'k', 5); }
  if (o.spare !== 0) lat(b, [[.001, -.02], [.1, -.02], [.24, .03], [.26, -.08], [.36, -.1], [.4, -.05], [.4, .07], [.36, .11], [.26, .1]], o.spare ?? -.2, 1.24, -.44, RUB, { axis: 'z', seg: 20, crease: .6 });
}

Object.assign(CAR, {
  /* scrap hauler: cream body, tall timber stake sides round the bed */
  pickup2(b) {
    rig(b, CREAM, BLU); bed(b, CREAM, { gate: 0, rack: 0, spare: 0 });
    b.sym(s => { for (let j = 0; j < 4; j++) b.box(.04, .14, 2.36, s * .86, 1.36 + j * .2, -1.39, j % 2 ? TAN : CRATE, { rough: 1, bevel: .01 }); for (let i = 0; i < 4; i++) b.box(.05, .9, .08, s * .905, 1.62, -.34 - i * .7, 0x5f4426, { rough: 1, bevel: .012 }); });
    for (let j = 0; j < 4; j++) { b.box(1.72, .14, .04, 0, 1.36 + j * .2, -.26, j % 2 ? CRATE : TAN, { rough: 1, bevel: .01 }); b.box(1.72, .14, .04, 0, .94 + j * .29, -2.6, j % 2 ? CRATE : TAN, { rough: 1, bevel: .01 }); } b.sym(s => b.box(.08, 1.2, .05, s * .7, 1.4, -2.64, 0x5f4426, { rough: 1, bevel: .012 })); b.box(1.1, .3, .03, 0, 1.38, -2.67, 't', { bevel: .01 });
    /* spare wheel and roll on the roof */
    lat(b, [[.14, 0], [.34, 0], [.4, .05], [.4, .17], [.34, .22], [.14, .22]], -.18, 1.95, .16, RUB, { axis: 'y', seg: 18, crease: .7 }); b.cyl(.15, .12, -.18, 2.04, .16, RST, { seg: 12 }); roll(b, .06, 2.02, -.1 - .02, 1.0, .1, CANVAS); whip(b, .72, 1.28, 1.24, 1.2);
    b.part('cargo');
    for (const [x, y, z, w, h, d, c, a] of [[-.4, 1.08, -.72, .76, .48, .7, RST, .1], [.4, 1.06, -.76, .66, .44, .8, PL, -.2], [.26, 1.46, -.74, .86, .1, .66, BLU, .5], [-.38, 1.04, -2.1, .66, .42, .56, 0x7a7466, .3]]) b.box(w, h, d, x, y, z, c, { ry: a, rx: a * .4, bevel: .02 });
    drum(b, .46, .83, -2.05, BLU); drum(b, -.05, .83, -1.5, RST, { rz: .25 }); lat(b, [[.14, 0], [.34, 0], [.4, .05], [.4, .17], [.34, .22], [.14, .22]], -.36, 1.38, -1.55, RUB, { axis: 'y', seg: 16, rx: .3 }); for (let i = 0; i < 4; i++) b.cyl(.045, 2.1, -.18 + i * .15, 1.7 + (i & 1) * .07, -1.35, i & 1 ? RST : CHROME, { rx: HP + .2, ry: (i - 1.5) * .05, seg: 7 }); b.box(.54, .46, .46, -.34, 1.66, -.92, 0xd0cbb8, { ry: .5, rx: .4, bevel: .03 });
    b.meta.mh = 2.4; grow(b, M_TANK);
  },
  /* gun truck: patchwork paint, 12.7 mm on a pedestal amidships in the bed, firing over the cab from behind a small welded shield */
  technical2(b) {
    rig(b, 'p', RED, { team: 0 }); bed(b, 'p', { gate: 't' }); b.sym(s => patchPlate(b, s, .855, 1.0, s > 0 ? -.56 : -2.2, .36, .5, s > 0 ? PL : RST, .03)); b.box(.98, .025, .52, 0, 1.955, .2, 't', { bevel: .008 });
    /* fuel cans, ammunition boxes, bedding */
    jerry(b, .66, .83, -.42, RED, {}); jerry(b, .46, .83, -.42, OLV, {}); crate(b, .42, .24, .3, -.56, .95, -2.36, OLV); crate(b, .42, .24, .3, -.56, 1.19, -2.36, OLV, { ry: .12 }); crate(b, .3, .24, .42, .62, .95, -2.3, OLV); roll(b, .3, 1.36, -.2 - .2, .8, .09, CANVAS); whip(b, -.76, 1.28, -2.45, 1.9);
    b.part('turret', [0, .83, -1.35]);
    b.cyl(.34, .04, 0, .85, -1.35, 'm', { seg: 18 }); b.cyl(.06, 1.32, 0, 1.5, -1.35, 'm', { seg: 10 }); for (let k = 0; k < 4; k++) { const a = k * HP + .78; bar(b, [0, 1.4, -1.35], [Math.sin(a) * .32, .87, -1.35 + Math.cos(a) * .32], .024, 'm', 6); } b.box(.16, .14, .24, 0, 2.17, -1.35, 'd', { bevel: .02 });
    gunner(b, 'a_militia', 0, .83, -2.12, [1.42, .4]);
    /* gun: receiver, spade grips, finned barrel, flat muzzle brake, drum on its left; 1.63 m over all */
    b.part('barrel', [0, 2.26, -1.35], 'turret');
    b.box(.13, .17, .56, 0, 2.27, -1.4, GUNM, { bevel: .02 }); b.box(.1, .05, .3, 0, 2.375, -1.36, 'd', { bevel: .01 }); b.box(.2, .24, .3, .17, 2.24, -1.3, OLV, { bevel: .03 }); b.sym(s => { b.cyl(.02, .15, s * .07, 2.26, -1.74, 'k', { seg: 6 }); bar(b, [s * .07, 2.33, -1.74], [s * .05, 2.33, -1.66], .014, 'm', 5); bar(b, [s * .07, 2.2, -1.74], [s * .05, 2.2, -1.66], .014, 'm', 5); });
    lat(b, [[.05, 0], [.055, .03], [.034, .06], [.034, .5], [.024, .54], [.024, .84], [.06, .87], [.06, .98], [.02, .99]], 0, 2.28, -1.12, GUNM, { seg: 10 }); for (let i = 0; i < 9; i++) lat(b, [[.034, 0], [.052, .004], [.052, .018], [.034, .022]], 0, 2.28, -1.04 + i * .048, 'm', { seg: 10 }); b.cyl(.018, .56, 0, 2.225, -.84, 'm', { rx: HP, seg: 6 }); b.box(.012, .1, .012, 0, 2.36, -.33, 'm', { bevel: 0 });
    b.sym(s => { cv(b, [[.09, 1.94, -1.0], [.52, 1.9, -1.12], [.09, 2.6, -1.06], [.46, 2.54, -1.18]].flatMap(([x, y, z]) => [[s * x, y, z], [s * x, y, z - .03]]), s > 0 ? PL : RST, { bv: .006 }); for (const [x, y, z] of [[.16, 2.0, -.995], [.44, 1.98, -1.075], [.16, 2.52, -1.045], [.4, 2.48, -1.125]]) b.sph(.02, s * x, y, z, 'd', { seg: 5 }); bar(b, [s * .06, 2.2, -1.3], [s * .24, 2.2, -1.08], .016, 'm', 5); }); b.box(.2, .09, .04, 0, 2.54, -1.06, PL, { bevel: .008 });
    b.meta.muzzle = [0, 2.28, -.1]; b.meta.recoil = .05; b.meta.mh = 2.7; grow(b, M_TANK);
  },
  /* flak truck: dropside deck wider than the cab, twin 23 mm reared up on its ring carriage */
  flak2(b) {
    rig(b, 'p', BLU, { team: 0, bull: 0 });
    /* deck, folded-down sides, props */
    b.box(2.1, .09, 2.56, 0, 1.0, -1.52, 'd', { bevel: .02 }); b.sym(s => b.box(.12, .16, 2.5, s * .42, .86, -1.5, 'k', { bevel: .02 })); for (let i = 0; i < 9; i++) b.box(.215, .03, 2.5, -.9 + i * .225, 1.06, -1.52, i % 3 ? CRATE : TAN, { rough: 1, bevel: .008 }); b.sym(s => { b.box(.05, .36, 2.46, s * 1.1, .83, -1.52, s > 0 ? 'p' : RST, { rz: s * .1, bevel: .012 }); for (const z of [-.5, -1.52, -2.54]) b.box(.08, .14, .08, s * 1.07, 1.02, z, 'k'); b.box(.26, .09, .04, s * .7, .84, -2.8, TAIL, { bevel: 0 }); b.box(.26, .34, .02, s * .74, .5, -1.86, 'k', { bevel: 0 }); });
    b.box(2.1, .26, .05, 0, .92, -2.82, 't', { bevel: .012 }); b.box(1.7, .6, .05, 0, 1.36, -.26, PL, { bevel: .012 }); b.box(.98, .025, .52, 0, 1.955, .2, 't', { bevel: .008 }); crate(b, .36, .26, .46, .8, 1.2, -.56, OLV); crate(b, .36, .26, .46, -.8, 1.2, -.56, OLV); crate(b, .36, .24, .46, .78, 1.45, -.56, OLV, { ry: .15 }); whip(b, .72, 1.28, 1.24, 1.2);
    /* ZU-23-2: three-armed base bolted to the deck, two round side plates, both guns close together in one cradle, a box outside each plate that
       tilts with the guns, aimer and sight on the left */
    const D = 1.075, T = 1.69, Z = -1.55;
    for (const a of [1.05, -1.05, PI]) { const X = Math.sin(a), W = Math.cos(a); bar(b, [X * .3, D + .09, Z + W * .3], [X * .92, D + .06, Z + W * .92], .055, 'p', 8); b.cyl(.14, .03, X * .92, D + .015, Z + W * .92, 'd', { seg: 14 }); b.cyl(.03, .2, X * .92, D + .11, Z + W * .92, 'm', { seg: 8 }); }
    lat(b, [[.001, 0], [.46, 0], [.46, .1], [.38, .13], [.001, .13]], 0, D, Z, 'p', { axis: 'y', seg: 24 });
    b.part('turret', [0, D + .13, Z]);
    lat(b, [[.001, 0], [.4, 0], [.4, .05], [.001, .05]], 0, D + .13, Z, 'd', { axis: 'y', seg: 24 });
    b.sym(s => {
      cv2(b, [[.17, D + .17, Z + .26], [.23, D + .17, Z + .26], [.17, D + .17, Z - .3], [.23, D + .17, Z - .3], [.17, T, Z + .12], [.23, T, Z + .12], [.17, T, Z - .16], [.23, T, Z - .16]].map(q => [q[0] * s, q[1], q[2]]), 'p', { bv: .015 });
      for (const [r, w] of [[.25, .05], [.19, .066], [.08, .1]]) b.cyl(r, w, s * .215, T, Z, r > .2 ? 'p' : 'd', { rz: HP, seg: 24 });
      bar(b, [s * .22, D + .2, Z - .22], [s * .42, D + .26, Z - .52], .03, 'd'); b.box(.36, .05, .32, s * .42, D + .29, Z - .56, 'k', { bevel: .018 }); b.box(.34, .2, .04, s * .42, D + .5, Z - .76, 'k', { rx: -.15, bevel: .015 }); b.sym(k => bar(b, [s * .42 + k * .15, D + .28, Z - .7], [s * .42 + k * .15, D + .44, Z - .76], .014, 'd', 5));
    });
    bar(b, [.25, T + .1, Z - .08], [.34, T + .36, Z - .16], .028, 'p'); b.box(.16, .2, .24, .36, T + .45, Z - .16, 'd', { bevel: .02 }); b.box(.09, .1, .02, .36, T + .48, Z - .035, SENS, { bevel: 0 }); b.cyl(.03, .1, .36, T + .42, Z - .32, 'k', { rx: HP, seg: 8 }); b.torus(.1, .014, .3, T - .02, Z - .3, 'm', { seg: 14 });
    sitter(b, .42, D + .34, Z - .56, 0x6a5a3c, 0x58502f, [.34, .4], { hat: SACK });
    b.part('barrel', [0, T, Z], 'turret');
    const up = lean(b, -.6, T, Z, () => {
      b.cyl(.05, .5, 0, T, Z, 'm', { rz: HP, seg: 10 }); b.box(.3, .13, .82, 0, T - .1, Z + .04, 'p', { bevel: .025 }); bar(b, [0, T - .1, Z + .4], [0, T - .07, Z + 1.42], .045, 'p', 8);
      b.box(.27, .06, .05, 0, T - .02, Z + 1.42, 'd', { bevel: .01 });
      b.sym(s => {
        const x = s * .085; b.box(.12, .15, .74, x, T + .02, Z - .12, GUNM, { bevel: .02 }); b.box(.05, .05, .2, x, T + .11, Z - .3, 'k', { bevel: .01 });
        lat(b, [[.04, .24], [.04, .62], [.03, .66], [.024, 1.8], [.03, 1.83], [.042, 1.87], [.046, 2.1], [.034, 2.1], [.03, 2.0], [.001, 2.0]], x, T, Z, GUNM, { seg: 12 });
        b.box(.045, .05, .34, x + s * .012, T + .052, Z + .84, CRATE, { bevel: .012 }); b.tube([[x + s * .02, T, Z + 1.16], [x + s * .1, T, Z + 1.18], [x + s * .1, T, Z + 1.38], [x + s * .02, T, Z + 1.4]], .009, 'd', { seg: 5, n: 8, tension: .2 });
        b.box(.32, .32, .42, s * .44, T - .02, Z + .02, OLV, { bevel: .025 }); b.box(.34, .03, .44, s * .44, T + .15, Z + .02, 'd', { bevel: .01 }); b.box(.1, .1, .16, s * .27, T, Z, 'd', { bevel: .015 });
      });
    }); b.meta.muzzle = up([.085, T, Z + 2.12]); b.meta.muzzle2 = up([-.085, T, Z + 2.12]); b.meta.recoil = .06; b.meta.mh = 3.0; grow(b, M_TANK);
  },
  /* car bomb: the hauler's body gone to rust, bed crammed with drums and bottles under straps, wires run to the cab */
  vbied2(b) {
    const C = 0x56665f; rig(b, C, RST, { team: 0, bull: 0 }); bed(b, C, { gate: 't', rack: 0, spare: 0 });
    b.box(1.5, .5, .04, 0, .95, 2.58, PL, { rx: -.08, bevel: .01 }); b.box(1.32, .34, .04, 0, 1.6, .97, PL, { rx: -.6, bevel: .01 }); b.box(.36, .07, .05, -.36, 1.63, .985, HOLE, { rx: -.6 }); b.sym(s => patchPlate(b, s, .86, .95, .55, .6, .9, s > 0 ? PL : RST));
    const DR = [RED, BLU, RED, OCH, RED, BLU]; DR.forEach((c, i) => drum(b, (i % 3 - 1) * .53, .83, i < 3 ? -.54 : -1.12, c)); for (const [x, z, c] of [[-.56, -1.72, OCH], [-.19, -1.78, 0x8a939a], [.19, -1.72, OCH], [.56, -1.78, 0x8a939a], [-.4, -2.22, RED], [0, -2.26, OCH], [.4, -2.22, 0x8a939a]]) bottle(b, x, .83, z, c);
    for (const x of [-.27, .27]) lat(b, [[.001, -.5], [.17, -.46], [.18, -.4], [.18, .4], [.13, .5], [.06, .54], [.001, .55]], x, 1.81, -.86, x > 0 ? RED : 0x8a939a, { seg: 12, crease: .7 });
    for (const z of [-.54, -1.12]) b.tube([[-.84, 1.28, z], [-.78, 1.66, z], [0, 1.7 + (z > -.8 ? .02 : 0), z], [.78, 1.66, z], [.84, 1.28, z]], .026, 'k', { seg: 5, n: 18, tension: .3 }); b.box(.32, .15, .24, 0, 2.05, -.86, 'k', { bevel: .02 }); b.sph(.045, .1, 2.14, -.86, [0xff2a18, 0, 0, 0, 1.6, .3], { seg: 8 });
    for (const q of [[[0, 2.1, -.76], [.1, 2.22, -.5], [.3, 2.02, -.2], [.4, 1.97, .1]], [[-.1, 2.08, -.86], [-.48, 1.94, -.7], [-.53, 1.66, -.54]], [[.1, 2.08, -.96], [.48, 1.94, -1.3], [.56, 1.72, -1.78]], [[-.1, 2.08, -.96], [-.38, 1.94, -1.4], [-.56, 1.72, -1.72]]]) b.tube(q, .022, WIRE, { seg: 6, n: 14 }); whip(b, -.74, 1.28, -2.45, 1.8); b.box(1.0, .025, .6, 0, 1.955, .2, 't', { bevel: .01 });
    b.meta.mh = 2.5; grow(b, M_TANK);
  },
  /* jammer van: high-roof delivery van, a scavenged dish and a thicket of aerials bolted to the roof */
  van2(b) {
    const r = .335, W = [[.3, .94], [1.12, .942], [1.36, .918], [1.82, .862], [1.86, .85]], wx = y => { let i = 0; while (i < W.length - 2 && W[i + 1][0] < y) i++; const [a, u] = W[i], [c, v] = W[i + 1]; return u + (v - u) * Math.min(1, Math.max(0, (y - a) / (c - a))); };
    /* panel lying on the side: [z, y] corners, pushed out by h */
    const side = (s, q, col, h = .012) => cv(b, q.flatMap(([z, y]) => [[s * (wx(y) - .02), y, z], [s * (wx(y) + h), y, z]]), col, { bv: .005 }), sq = (z0, z1, y0, y1) => [[z0, y0], [z0, y1], [z1, y1], [z1, y0]], door = (s, z0, z1, y0, y1, col) => { for (const [a, c] of [[y0, 1.12], [1.12, 1.36], [1.36, y1]]) side(s, sq(z0, z1, a, c), col); };
    for (const s of [-1, 1]) for (const z of [-1.285, 1.285]) tyre(b, s * .82, r, z, r, .21, { rim: s > 0 ? 'd' : RST, lugs: 14, q: .62 }); b.box(1.3, .24, 4.2, 0, .42, 0, 'k');
    b.ext([[-2.36, .3], ...arch(-1.285, .36, .43), ...arch(1.285, .36, .43), [2.0, .32], [2.02, 1.14], [-2.36, 1.14]], 1.88, 0, 0, 0, 0x8b8570, { bevel: .03 });
    cvm(b, [[.92, .32, 1.96], [.92, 1.14, 1.96], [.62, .3, 2.3], [.62, 1.05, 2.3], [.3, .3, 2.38], [.3, 1.05, 2.37], [.86, 1.2, 1.98], [.45, 1.22, 2.24]], 0x8b8570, { bv: .008 });
    cvm(b, [[.94, 1.12, 2.0], [.94, 1.12, -2.36], [.6, 1.12, 2.28], [.3, 1.12, 2.35], [.915, 1.36, 1.86], [.915, 1.36, -2.37], [.8, 1.37, 1.99], [.45, 1.38, 2.08], [.862, 1.82, 1.32], [.862, 1.82, -2.3], [.66, 1.85, 1.36], [.35, 1.87, 1.43], [.8, 1.95, 1.0], [.8, 1.93, -2.24], [.6, 2.03, .92], [.6, 2.0, -2.2], [.3, 2.07, .9], [.3, 2.04, -2.22], [.5, 1.98, 1.14]], 0x8b8570, { bv: .008 });
    /* raked screen, dropped front door glass, black plastic nose with lamps wrapped round the corners */
    { const G = { fw: 0, h: .016, in: [0, 1, 0] }; pane(b, [[-.45, 1.38, 2.08], [.45, 1.38, 2.08], [.35, 1.87, 1.43], [-.35, 1.87, 1.43]], -.02, 1.02, .03, .97, G); pane2(b, [[.45, 1.38, 2.08], [.8, 1.37, 1.99], [.66, 1.85, 1.36], [.35, 1.87, 1.43]], -.03, .97, .03, .97, G); } b.sym(s => bar(b, [s * .81, 1.38, 1.985], [s * .67, 1.85, 1.36], .016, 'k', 5)); rail(b, [[-.8, 1.38, 2.0], [-.45, 1.39, 2.09], [.45, 1.39, 2.09], [.8, 1.38, 2.0]], .014, 'k', 5); for (const x of [-.36, .06]) bar(b, [x, 1.41, 2.08], [x + .36, 1.5, 1.97], .011, 'k', 4);
    for (const s of [1, -1]) { side(s, [[1.8, 1.33], [1.27, 1.8], [.86, 1.8], [.86, 1.42]], SENS, .016); side(s, [[1.86, 1.29], [1.3, 1.83], [1.26, 1.83], [1.76, 1.33]], 'k', .022); door(s, .675, .655, .34, 1.84, HOLE); side(s, [[-2.1, 1.08], [-2.1, 1.1], [1.6, 1.1], [1.6, 1.08]], 'd', .006); side(s, sq(1.05, .93, 1.2, 1.24), 'k', .03); }
    cvm(b, [[.935, .3, 1.92], [.945, .82, 1.92], [.9, .3, 2.06], [.92, .8, 2.06], [.62, .25, 2.36], [.62, .8, 2.36], [.3, .25, 2.43], [.3, .8, 2.42]], PL, { bv: .025 }); b.box(.96, .13, .03, 0, .59, 2.415, HOLE); b.box(.95, .16, .04, 0, .92, 2.365, 0x77725f, { bevel: .01 }); for (const y of [.88, .96]) b.box(.86, .045, .03, 0, y, 2.38, HOLE);
    b.sym(s => { cv(b, [[.5, .84, 2.33], [.5, 1.0, 2.33], [.62, .84, 2.31], [.62, 1.02, 2.3], [.925, .85, 2.03], [.925, 1.03, 2.01], [.6, .84, 2.2], [.9, .84, 1.96], [.6, 1.0, 2.2], [.9, 1.0, 1.96]].map(q => [s * q[0], q[1], q[2]]), LAMP, { bv: .015 }); b.box(.05, .47, .1, s * .9, .98, -2.36, TAIL, { bevel: .012 }); rail(b, [[s * .9, 1.4, 1.75], [s * 1.02, 1.42, 1.86]], .014, 'k', 4); b.box(.16, .24, .06, s * 1.06, 1.5, 1.88, 'k', { bevel: .02 }); });
    b.box(1.84, .22, .14, 0, .42, -2.37, 'd', { bevel: .025 }); b.box(1.4, .5, .03, 0, 1.55, -2.355, SENS, { rx: -.09, bevel: .01 }); b.box(1.5, .02, .02, 0, 1.18, -2.385, HOLE); b.box(.34, .13, .02, 0, .92, -2.375, CREAM);
    /* wrecker's parts: ochre sliding door, blue one opposite, primer wing, rust patches, team belt over the blanked windows */
    door(1, .64, -.7, .36, 1.8, OCH); door(-1, .64, -.7, .36, 1.8, BLU); for (const s of [1, -1]) { side(s, sq(-.78, -2.2, 1.34, 1.78), 't', .014); side(s, sq(.6, .5, 1.12, 1.26), 'k', .035); side(s, sq(2.0, 1.72, .84, 1.12), s > 0 ? RST : 0x7a5a48); side(s, sq(-.1, -.66, .3, .42), RST, .02); side(s, sq(-1.75, -2.2, .56, .8), RST); }
    /* roof frame, generator, cable, aerials in all sizes, all set down on the roof at the end */
    const n0 = b.parts.get('body').length;
    rail(b, [[-.78, 2.34, .8], [.78, 2.34, .8], [.78, 2.34, -2.2], [-.78, 2.34, -2.2], [-.78, 2.34, .8]], .03, 'k', 6); for (const z of [.8, -.2, -1.2, -2.2]) { b.box(1.58, .035, .06, 0, 2.33, z, 'k'); b.sym(s => b.cyl(.024, .24, s * .76, 2.23, z, 'k', { seg: 5 })); } b.box(.62, .4, .5, .46, 2.55, -1.85, RED, { bevel: .04 }); grille(b, .4, .3, .46, 2.76, -1.85, 4, { col: 'd' }); b.box(1.12, .035, .84, 0, 2.37, .36, 't', { bevel: .012 });
    const spike = (x, z, h, r2, c) => { b.cyl(.07, .12, x, 2.42, z, 'k', { seg: 8 }); b.cyl(r2, h, x, 2.42 + h / 2, z, c, { seg: 9 }); b.sph(r2 * 1.2, x, 2.42 + h, z, 'k', { seg: 8 }); }; spike(-.66, -2.05, 1.3, .045, CREAM); spike(-.36, -2.05, 1.0, .055, CREAM); spike(0, -2.05, 1.5, .04, CREAM); spike(-.66, -1.62, .9, .06, OCH); spike(.67, .6, .8, .055, CREAM); spike(-.67, .6, 1.1, .045, OCH); b.tube([[.4, 2.4, -1.6], [.1, 2.42, -1.2], [-.2, 2.4, -1.3], [-.1, 2.42, -.7]], .035, 'k', { seg: 6 }); whip(b, .74, 2.2, .86, 1.8);
    /* dish */
    b.part('radar', [0, 2.4, -.6]); b.cyl(.09, .6, 0, 2.66, -.6, 'm', { seg: 10 }); b.box(.26, .22, .3, 0, 2.98, -.62, 'd', { bevel: .03 });
    lat(b, [[.001, -.06], [.3, -.02], [.6, .1], [.86, .27], [.9, .28], [.9, .24], [.62, .05], [.3, -.07], [.001, -.12]], 0, 3.2, -.48, 0xc2bca8, { rx: -.62, seg: 26, crease: .6 }); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU, c = Math.cos(-.62), q = Math.sin(-.62), P = (R, d) => { const X = Math.cos(a) * R, Y = Math.sin(a) * R; return [X, 3.2 + Y * c - d * q, -.48 + Y * q + d * c]; }; bar(b, P(.1, -.03), P(.86, .285), .014, 'd', 4); if (i % 3 === 0) bar(b, P(.8, .28), [0, 3.2 + .62 * .581, -.48 + .62 * .814], .016, 'k', 5); } b.cyl(.075, .2, 0, 3.2 + .64 * .581, -.48 + .64 * .814, RED, { rx: HP - .62, seg: 10 });
    for (const g of b.parts.get('body').slice(n0)) g.translate(0, -.2, 0); b.shift('radar', [0, -.2, 0]); b.meta.mh = 3.8; grow(b, M_TANK);
  },
});
Object.assign(TANK, {
  /* T-55: 6.45 m hull, 9.0 m with the gun, 3.27 m wide; five wheels with the gap behind the first, low cast dome. Patched panels and hung stowage, nothing that hides the shape */
  t55b(b) {
    gear(b, { x: 1.32, tw: .58, wheels: [-2.02, -1.11, -.226, .672, 1.855], r: .405, zf: 2.72, zr: -2.76, yf: .93, yr: .84, rf: .25, rr: .29, drive: -1, sag: .95 });
    cvm(b, [[1.02, .43, -2.7], [1.02, .43, 1.9], [1.02, .84, 2.86], [1.02, 1.5, 1.72], [1.02, 1.5, -2.56], [1.02, 1.3, -3.05], [1.02, .8, -3.06]], 'p', { bv: .04 });
    /* fenders the length of the tank: flat run, rounded front guards, one replaced */
    b.sym(s => { const C = s > 0 ? 'p' : RST; b.box(.62, .04, 4.9, s * 1.32, 1.37, -.35, 'p', { bevel: .01 }); const g = [[2.1, 1.39], [2.46, 1.46], [2.78, 1.45], [3.02, 1.34], [3.16, 1.17], [3.2, 1.02]]; for (let i = 1; i < g.length; i++) { const [z0, y0] = g[i - 1], [z1, y1] = g[i]; cv(b, [1.02, 1.63].flatMap(x => [[s * x, y0, z0], [s * x, y1, z1], [s * x, y0 - .035, z0 - .01], [s * x, y1 - .03, z1 - .03]]), C, { bv: .008 }); } for (const x of [1.16, 1.32, 1.48]) b.box(.03, .02, .3, s * x, 1.42, 2.66, 'd', { rx: .1 }); cv(b, [1.02, 1.63].flatMap(x => [[s * x, 1.37, -2.8], [s * x, 1.12, -3.18], [s * x, 1.34, -2.8], [s * x, 1.1, -3.15]]), C, { bv: .008 }); });
    /* bow: splash board, lamps, hooks, driver on the left */
    b.box(1.7, .16, .04, 0, 1.44, 2.02, 'd', { rx: -.5 }); hatch(b, .52, 1.5, 1.42, .26); b.sym(s => { eye(b, s * .62, .92, 2.8); b.box(.12, .12, .16, s * .62, 1.02, 2.62, 'p', { bevel: .02 }); tail(b, s * .8, 1.36, -3.1); }); for (const x of [-.62, -.42]) { lat(b, [[.09, 0], [.12, .03], [.12, .1], [.09, .11]], x, 1.46, 1.98, 'd', { seg: 12 }); b.cyl(.088, .03, x, 1.46, 2.07, LAMP, { rx: HP, seg: 12 }); }
    /* flat fender tanks and boxes, stowed cable, odd scrap plate */
    { const box = (s, z, l, h, c) => { b.box(.5, h, l, s * 1.33, 1.39 + h / 2, z, c, { bevel: .03 }); b.box(.3, .02, l * .6, s * 1.33, 1.4 + h, z, 'd', { bevel: .005 }); }; box(-1, 1.38, .95, .22, 'p'); box(-1, .42, .5, .2, RST); box(-1, -1.2, .9, .22, OLV); box(-1, -2.16, .9, .22, 'p'); box(1, 1.1, 1.1, .24, OLV); box(1, -.55, 1.2, .18, 'p'); box(1, -1.5, .5, .2, 'd'); box(1, -2.2, .78, .22, RST); b.cyl(.09, .62, 1.52, 1.42, -1.5, 'k', { rx: HP, seg: 10 }); b.tube([[-1.6, 1.42, 1.7], [-1.62, 1.44, 0], [-1.6, 1.42, -2.6], [-1.3, 1.44, -3.1], [-.8, 1.3, -3.12]], .022, 'm', { seg: 5, n: 24 }); }
    grille(b, 1.8, .56, 0, 1.51, -1.82, 5); grille(b, 1.8, .42, 0, 1.51, -2.36, 4); b.cyl(.13, 2.5, 0, 1.12, -3.24, 0x6a4a2a, { rz: HP, seg: 9, rough: 1 }); for (const s of [1, -1]) { drum2(b, s * .56, 1.62, -3.12, s > 0 ? BLU : RST); b.box(.08, .4, .16, s * .56, 1.36, -3.1, 'd', { bevel: .015 }); }
    b.part('turret', [0, 1.5, 0]);
    /* cast dome: egg-shaped in plan, blunt at the back, drawn to the gun in front */
    { const R = [[0, 1], [.1, .985], [.26, .94], [.42, .86], [.56, .74], [.66, .6], [.73, .44], [.77, .25], [.785, .02]], n = 30, st = R.map(([h, k]) => ({ at: h, pts: Array.from({ length: n }, (_, i) => { const a = i / n * TAU, c = Math.cos(a), q = Math.sin(a); return [q * 1.25 * k * (c > 0 ? 1 - .16 * c * c : 1), c * (c > 0 ? 1.44 : 1.28) * k]; }) })); const at = h => { let k = 0; while (k < R.length - 2 && R[k + 1][0] < h) k++; const [h0, a0] = R[k], [h1, a1] = R[k + 1], t = (h - h0) / (h1 - h0), A = st[k].pts, B = st[k + 1].pts; return A.map(([x, z], i) => [x + (B[i][0] - x) * t, z + (B[i][1] - z) * t]); }; b.loft(st, 0, 1.56, 0, 'p', { axis: 'y', crease: 1.2, rough: .75 }); b.loft([.12, .2, .28].map(h => ({ at: h, pts: at(h).map(([x, z]) => [x * 1.006, z * 1.006]) })), 0, 1.565, 0, 't', { axis: 'y', crease: 1.2, cap: false }); }
    lat(b, [[.98, 0], [1.02, .08], [.8, .08], [.8, 0]], 0, 1.49, 0, 'd', { axis: 'y', seg: 26 });
    lat(b, [[.74, 0], [.72, .04], [.001, .07]], 0, 2.285, -.2, 't', { axis: 'y', seg: 28 }); cupola(b, .4, 2.3, -.42, .3, .13, 6); hatch(b, -.4, 2.32, -.36, .3); b.sym(s => b.tube([[s * 1.12, 1.98, .55], [s * 1.2, 2.02, .1], [s * 1.17, 1.98, -.45]], .02, 'k', { seg: 5 }));
    /* infra-red searchlight beside the gun, anti-aircraft gun on the loader's hatch, bundles behind */
    lat(b, [[.001, -.12], [.1, -.12], [.17, -.02], [.17, .1], [.15, .11]], -.5, 2.24, 1.1, 'd', { seg: 18 }); b.cyl(.15, .02, -.5, 2.24, 1.2, OPTB, { rx: HP, seg: 18 }); b.box(.06, .2, .1, -.5, 2.06, 1.0, 'd'); mg(b, -.42, 2.74, .0, { len: 1.15, r: .024 }); lump(b, 1.5, .42, .44, 0, 1.98, -1.32, CANVAS); b.sym(s => jerry(b, s * .92, 1.86, -1.12, s > 0 ? RED : OLV, { ry: s * -.5 })); roll(b, .3, 2.24, -1.3, 1.0, .13, SACK); whip(b, -.72, 2.26, -.75, 1.9);
    b.part('barrel', [0, 1.88, 1.1], 'turret'); cvm(b, [[.3, 1.68, .96], [.3, 2.12, .9], [.17, 1.72, 1.62], [.17, 2.05, 1.6]], P2, { bv: .05 }); lat(b, [[.001, 0], [.15, 0], [.15, .22], [.125, .26], [.086, 3.2], [.088, 3.22], [.115, 3.24], [.115, 3.94], [.088, 3.97], [.09, 4.06], [.052, 4.06], [.052, 3.9]], 0, 1.88, 1.6, 'p', { seg: 18, crease: .5 }); b.cyl(.052, .02, 0, 1.88, 5.62, HOLE, { rx: HP, seg: 12 }); lat(b, [[.117, 3.34], [.124, 3.345], [.124, 3.6], [.117, 3.605]], 0, 1.88, 1.6, RST, { seg: 18 });
    b.meta.muzzle = [0, 1.88, 5.66]; b.meta.recoil = .35; b.meta.mh = 3.3; grow(b, M_TANK);
  },
});
/* Ural-375D in metres, measured from three photos: axles at 2.2, -1.32 and -2.72, 2.4 m wide; C body, D odd door */
function ural(b, C, D) {
  frame(b, -3.35, 3.55, [-2.725, -1.325, 2.2], 1.0, .62, .37, { fy: 1.02, rim: RST, lugs: 17 });
  /* rounded bonnet, slotted nose, louvres; flat wings running down to the step */
  cvm(b, [[.5, 1.02, 3.36], [.56, 1.3, 3.4], [.5, 1.56, 3.38], [.3, 1.0, 3.5], [.32, 1.5, 3.54], [.3, 1.68, 3.42], [.76, 1.2, 2.05], [.8, 1.72, 2.05], [.68, 1.93, 2.05], [.34, 2.02, 2.03], [.62, 1.72, 2.95], [.36, 1.87, 2.92]], C, { bv: .035 }); b.box(.6, .5, .04, 0, 1.24, 3.52, HOLE, { rx: .06 }); for (let i = 0; i < 8; i++) b.box(.03, .5, .05, -.28 + i * .08, 1.24, 3.535, C, { rx: .06, bevel: 0 }); b.box(.16, .1, .03, 0, 1.58, 3.51, 'm', { bevel: .01 });
  b.sym(s => {
    b.ext([[3.15, 1.57], [1.97, 1.62], [1.77, 1.48], [1.37, .82], [1.29, .84], [1.69, 1.36], [1.92, 1.53], [3.1, 1.48]], .62, s * .92, 0, 0, s > 0 ? C : RST, { bevel: .015 }); b.box(.04, .46, 1.24, s * .64, 1.3, 2.46, C, { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.02, .13, .05, s * .775, 1.66, 2.68 - i * .105, HOLE, { rz: s * -.04, bevel: 0 });
    lat(b, [[.1, 0], [.13, .03], [.13, .1], [.1, .11]], s * .92, 1.28, 3.0, 'd', { seg: 14 }); b.cyl(.098, .03, s * .92, 1.28, 3.1, LAMP, { rx: HP, seg: 14 }); b.box(.06, .26, .05, s * .92, 1.4, 2.98, 'd'); b.cyl(.05, .04, s * .78, 1.4, 3.12, AMB, { rx: HP, seg: 10 });
    /* step, big square mirror */
    b.box(.36, .04, .5, s * 1.02, .84, 1.09, 'k'); b.box(.03, .34, .5, s * .86, 1.02, 1.09, 'k'); rail(b, [[s * 1.07, 2.44, 1.6], [s * 1.27, 2.36, 1.64], [s * 1.27, 1.96, 1.64], [s * 1.08, 1.96, 1.66]], .013, 'k'); b.box(.05, .42, .2, s * 1.28, 2.16, 1.64, 'k', { bevel: .012 });
  });
  cvm(b, [[.7, .87, 3.74], [.7, 1.1, 3.74], [1.08, .88, 3.6], [1.08, 1.1, 3.6], [1.08, .9, 3.5], [1.08, 1.1, 3.5], [.6, .87, 3.62], [.6, 1.1, 3.62]], PL, { bv: .015 }); b.box(1.5, .03, .24, 0, 1.08, 3.56, 'k'); b.sym(s => eye(b, s * .45, .84, 3.7, { r: .065, t: .02 }));
  /* cab: tub, scuttle, greenhouse with wrap-round screen, domed roof */
  cvm(b, [[1.04, 1.19, .82], [1.04, 1.19, 1.68], [1.09, 1.45, .82], [1.09, 1.45, 1.68], [1.08, 2.02, .83], [1.08, 2.02, 1.68]], C, { bv: .035 }); cvm(b, [[1.06, 1.24, 1.64], [1.07, 2.0, 1.64], [.8, 1.24, 2.07], [.8, 1.95, 2.07], [.55, 2.04, 1.97]], C, { bv: .03 });
  cvm(b, [[1.07, 2.0, .84], [1.07, 2.0, 1.67], [.72, 2.0, 1.95], [.96, 2.48, .87], [.96, 2.48, 1.53], [.62, 2.48, 1.72]], C, { bv: .02 }); cvm(b, [[1.0, 2.46, .83], [1.0, 2.46, 1.57], [.66, 2.46, 1.8], [.97, 2.53, .85], [.97, 2.53, 1.54], [.62, 2.53, 1.74], [.62, 2.62, .98], [.6, 2.62, 1.4]], C, { bv: .02 });
  const W = { in: [0, 2.2, 1.2], fw: .03, fh: .03 }; for (const [u, v] of [[.02, .49], [.51, .98]]) pane(b, [[-.72, 2.03, 1.955], [.72, 2.03, 1.955], [.62, 2.47, 1.725], [-.62, 2.47, 1.725]], u, v, .06, .94, W); pane2(b, [[.73, 2.03, 1.95], [1.075, 2.03, 1.67], [.965, 2.47, 1.535], [.63, 2.47, 1.72]], .1, .86, .06, .94, W); pane2(b, [[1.075, 2.03, 1.66], [1.075, 2.03, .84], [.965, 2.47, .87], [.965, 2.47, 1.53]], .2, .82, .08, .9, W);
  b.box(.025, .72, .74, 1.09, 1.64, 1.26, D, { bevel: .01 }); b.box(.025, .72, .74, -1.09, 1.64, 1.26, P2, { bevel: .01 }); b.sym(s => { b.box(.03, .03, .16, s * 1.115, 1.82, .98, 'k'); b.box(.42, .22, .03, s * .48, 2.24, .845, SENS, { rx: -.05, bevel: .01 }); }); b.box(1.2, .03, .56, 0, 2.63, 1.18, 't', { bevel: .01 }); b.box(.44, .02, .4, .62, 2.6, .98, RST, { rz: -.12, bevel: .006 }); whip(b, -.9, 2.02, 1.95, 1.5);
  /* deck behind the cab with the spare on its frame, tank left, locker right, rear wings */
  b.box(2.46, .05, 1.68, 0, 1.33, -.06, C, { bevel: .012 }); lat(b, [[.32, -.15], [.44, -.17], [.56, -.16], [.6, -.12], [.6, .12], [.56, .16], [.44, .17], [.32, .15]], .08, 1.96, .32, RUB, { seg: 22, crease: .7 }); lat(b, [[.001, -.04], [.2, -.05], [.33, -.14], [.33, .14], [.2, .05], [.001, .04]], .08, 1.96, .32, RST, { seg: 16, crease: .6 }); b.sym(s => { b.tube([[s * .34 + .08, 1.36, .05], [s * .3 + .08, 2.3, .1], [s * .12 + .08, 2.6, .3], [s * .12 + .08, 2.56, .5]], .022, 'd', { seg: 5, n: 10 }); });
  b.box(.42, .46, .78, 1.0, .92, .17, 'k', { bevel: .05 }); for (const z of [-.06, .4]) b.box(.45, .49, .04, 1.0, .92, z, 'd', { bevel: .01 }); b.cyl(.06, .05, .96, 1.17, .3, 'm', { seg: 10 }); b.box(.42, .52, .76, -1.0, 1.05, -.38, P2, { bevel: .02 }); bar(b, [-1.215, .82, -.7], [-1.215, 1.28, -.06], .012, 'd', 4); bar(b, [-1.215, 1.28, -.7], [-1.215, .82, -.06], .012, 'd', 4);
  b.sym(s => { b.ext([[-.84, 1.54], [-2.55, 1.54], [-3.03, 1.36], [-3.43, .92], [-3.4, .84], [-3.0, 1.31], [-2.54, 1.5], [-.9, 1.5], [-1.0, 1.36], [-1.04, 1.38]].slice(0, 8).concat([[-.86, 1.5]]), .54, s * .96, 0, 0, s > 0 ? C : PL, { bevel: .012 }); b.box(.5, .32, .025, s * .96, .74, -3.41, 'k', { rx: .1 }); tail(b, s * .8, 1.0, -3.46); b.box(.4, .24, .16, s * .42, .9, -3.36, 'd', { bevel: .02 }); });
  b.box(1.4, .07, 2.5, 0, 1.5, -2.1, 'd', { bevel: .015 }); b.box(1.5, .2, .08, 0, 1.12, -3.36, 'd', { bevel: .015 }); eye(b, 0, .8, -3.48, { r: .07, t: .025 });
}
Object.assign(TRUCK, {
  /* Grad: BM-21 on the Ural, launcher solved apart: 3.1 m tubes 13 cm apart in a pack 1.5 m wide, trunnion over the tail, wedge girders below */
  grad2(b) {
    ural(b, 'p', BLU);
    crate(b, .42, .28, .9, .98, 1.5, -.3, CRATE); crate(b, .4, .24, .66, -.98, 1.48, -.36, OLV); jerry(b, -1.02, 1.36, .3, RED); roll(b, -.55, 1.44, -.62, .5, .09, SACK);
    b.part('turret', [0, 1.54, -1.9]);
    lat(b, [[.001, 0], [.74, 0], [.74, .06], [.66, .1], [.001, .1]], 0, 1.54, -1.9, 'd', { axis: 'y', seg: 24 }); cv2(b, [.52, .66].flatMap(x => [[1.6, -.78], [1.84, -.76], [1.97, -1.35], [1.97, -2.0], [1.86, -3.02], [1.6, -3.08]].map(q => [x, q[0], q[1]])), 'p', { bv: .02 }); b.box(1.1, .1, 2.0, 0, 1.68, -1.9, 'd', { bevel: .02 }); b.box(.3, .3, .3, -.82, 1.78, -2.95, PL, { bevel: .02 });
    /* layer's handwheels and sight by the left trunnion */
    b.box(.16, .26, .3, .78, 1.84, -2.9, 'p', { bevel: .02 }); bar(b, [.84, 1.8, -2.95], [.98, 1.72, -3.3], .025, 'd'); b.torus(.11, .014, .98, 1.72, -3.32, 'k', { seg: 14 }); bar(b, [.8, 1.95, -3.0], [.84, 2.16, -3.1], .025, 'd'); b.box(.08, .14, .16, .84, 2.2, -3.1, 'd', { bevel: .015 });
    b.part('barrel', [0, 1.9, -3.05], 'turret');
    const up = lean(b, -.36, 1.9, -3.05, () => {
      const z0 = -3.55, z1 = -.45, L = z1 - z0, y0 = 2.04, P = .1336, H = .142;
      for (let j = 0; j < 4; j++) for (let i = 0; i < 10; i++) { const x = (i - 4.5) * P, y = y0 + j * H, k = (i * 7 + j * 3) % 11; b.cyl(.064, L - .06, x, y, (z0 + z1) / 2 + .03, k === 0 ? RST : k === 4 ? PL : 'p', { rx: HP, seg: 10 }); b.cyl(.058, .02, x, y, z1 + .004, k % 4 === 2 ? HOLE : RED, { rx: HP, seg: 10 }); }
      /* breech frame open at the back, clamp frames, girders */
      b.sym(s => b.box(.05, .64, .32, s * .73, y0 + .213, z0 + .16, 'p', { bevel: .01 })); for (const y of [y0 - .09, y0 + .515]) b.box(1.5, .035, .32, 0, y, z0 + .16, 'p', { bevel: .008 }); b.box(1.4, .56, .02, 0, y0 + .213, z0 + .06, HOLE, { bevel: 0 }); for (let i = 0; i < 9; i++) b.box(.014, .56, .03, (i - 4) * P, y0 + .213, z0 + .04, 'm', { bevel: 0 }); for (let j = 0; j < 3; j++) b.box(1.36, .014, .03, 0, y0 + (j + .5) * H, z0 + .04, 'm', { bevel: 0 });
      for (const z of [-1.15, -2.2]) { for (const y of [y0 - .085, y0 + .51]) b.box(1.46, .03, .07, 0, y, z, 'd', { bevel: .008 }); b.sym(s => b.box(.03, .62, .07, s * .72, y0 + .213, z, 'd', { bevel: .008 })); }
      cv2(b, [.5, .62].flatMap(x => [[1.95, -3.3], [1.95, -1.2], [1.86, -1.2], [1.66, -2.85], [1.74, -3.2]].map(q => [x, q[0], q[1]])), 'p', { bv: .012 }); b.box(1.0, .04, 1.7, 0, 1.93, -2.2, 'd'); b.box(1.46, .025, .72, 0, y0 + .54, -2.78, 't', { bevel: .008 }); b.box(.03, .4, .6, .75, y0 + .2, -2.75, RST, { bevel: .01 });
    }); b.sym(s => bar(b, [s * .3, 1.66, -1.5], [s * .3, 2.2, -1.75], .045, CHROME, 8)); b.meta.muzzle = up([.3, 2.25, -.4]); b.meta.muzzle2 = up([-.3, 2.25, -.4]); b.meta.recoil = 0; b.meta.mh = 3.9; grow(b, M_LORRY);
  },
  /* Scud: 9P117 launcher on the MAZ-543, from its drawing (13.58 x 3.0 m, axles 2.32, 3.48 and 2.30 m apart). Two cabs with the missile's nose between them, crew cabins amidships, launch table folded over the tail */
  scud2(b) {
    const ax = [4.08, 1.76, -1.72, -4.02], R = .77; for (const z of ax) { for (const s of [-1, 1]) tyre(b, s * 1.22, R, z, R, .52, { rim: z === 1.76 ? RST : 'd', q: .5, lugs: 20 }); b.cyl(.13, 1.9, 0, R, z, 'k', { rz: HP, seg: 10 }); b.sph(.28, 0, R, z, 'k', { seg: 10 }); }
    b.box(1.5, .7, 10.0, 0, 1.3, -.1, 'k', { bevel: .05 }); cvm(b, [[.56, .72, 5.1], [.56, .72, 4.6], [.6, 1.3, 6.05], [.6, 1.3, 4.6], [.56, .74, 5.3]], 'd', { bv: .03 });
    /* lower cab body, bumper, tall ribbed grille */
    cvm(b, [[1.5, 1.55, 6.5], [1.5, 1.26, 6.0], [1.5, 1.26, 4.94], [1.5, 1.72, 4.28], [1.5, 2.2, 6.5], [1.5, 2.2, 4.24]], 'p', { bv: .04 }); b.box(3.02, .22, .16, 0, 1.4, 6.56, PL, { bevel: .03 }); b.box(1.42, .74, .06, 0, 1.87, 6.53, HOLE); for (let i = 0; i < 15; i++) b.box(.045, .74, .06, -.68 + i * .097, 1.87, 6.565, 'p', { bevel: 0 });
    /* the two cabs, one from another wreck */
    for (const s of [1, -1]) {
      const C = s > 0 ? 'p' : [0x6d6a58, 0, 0, .1, 0, .85], q = l => l.map(([x, y, z]) => [s * x, y, z]), G = { in: [s * 1, 2.4, 5.2], fw: .05, bv: .004 }; cv(b, q([[.58, 2.16, 6.48], [1.49, 2.16, 6.48], [.58, 2.16, 4.24], [1.49, 2.16, 4.24], [.6, 2.76, 6.4], [1.42, 2.76, 6.4], [.6, 2.96, 5.2], [1.36, 2.96, 5.2], [.6, 2.96, 4.26], [1.36, 2.96, 4.26], [1.46, 2.74, 4.24], [1.46, 2.74, 6.38]]), C, { bv: .03 });
      pane(b, q([[.58, 2.18, 6.48], [1.49, 2.18, 6.48], [1.42, 2.76, 6.4], [.6, 2.76, 6.4]]), .07, .93, .04, .9, G); for (const [u, v] of [[.16, .49], [.54, .87]]) pane(b, q([[1.49, 2.16, 6.48], [1.49, 2.16, 4.24], [1.46, 2.74, 4.24], [1.46, 2.74, 6.4]]), u, v, .06, .92, G);
      for (const [u, v] of [[6.02, 5.36], [5.24, 4.58]]) rail(b, q([[1.51, 2.12, u], [1.51, 1.62, u], [1.51, 1.34, u - .3], [1.51, 1.34, v + (v > 5 ? 0 : .3)], [1.51, 1.62, v], [1.51, 2.12, v]]), .012, HOLE, 4); b.box(.02, .4, .5, s * 1.51, 1.84, 5.66, s > 0 ? BLU : RST, { bevel: .006 }); lat(b, [[.1, 0], [.135, .03], [.135, .08], [.1, .09]], s * 1.3, 1.82, 6.48, 'd', { seg: 16 }); b.cyl(.098, .03, s * 1.3, 1.82, 6.56, LAMP, { rx: HP, seg: 16 }); b.box(.16, .08, .04, s * 1.02, 1.95, 6.52, AMB); eye(b, s * .9, 1.36, 6.68);
      rail(b, [[s * 1.46, 2.5, 6.42], [s * 1.68, 2.52, 6.6], [s * 1.68, 2.3, 6.6]], .016, 'k'); b.cyl(.11, .03, s * 1.68, 2.42, 6.6, 'k', { rx: HP, seg: 12 }); hatch(b, s * 1.02, 2.95, 5.0, .22, C); b.box(.66, .035, .46, s * .98, 2.965, 4.5, 't', { bevel: .01 });
      /* engine housing with its louvre slots */
      cv(b, q([[.6, 1.8, 4.22], [1.5, 1.8, 4.22], [.6, 1.8, 1.46], [1.5, 1.8, 1.46], [.62, 2.88, 4.22], [1.44, 2.88, 4.22], [.62, 2.88, 1.46], [1.44, 2.88, 1.46], [1.49, 2.76, 4.22], [1.49, 2.76, 1.46]]), s > 0 ? 'p' : P2, { bv: .035 }); for (let i = 0; i < 7; i++) { b.box(.03, .3, .06, s * 1.49, 2.5, 3.76 - i * .14, HOLE, { bevel: 0 }); b.box(.03, .16, .06, s * 1.5, 2.14, 3.76 - i * .14, HOLE, { bevel: 0 }); } b.box(.03, .05, 2.6, s * 1.5, 2.28, 2.84, 'd'); b.box(.03, .5, .8, s * 1.505, 2.1, 2.0, s > 0 ? RST : PL, { bevel: .01 });
      cv(b, q([[1.44, 1.78, 3.5], [1.49, 1.78, 3.5], [1.44, 1.78, 2.62], [1.49, 1.78, 2.62], [1.44, 1.24, 3.0], [1.49, 1.24, 3.0], [1.44, 1.24, 2.62], [1.49, 1.24, 2.62]]), 'd', { bv: .01 });
      /* crew cabin: door and three portholes */
      cv(b, q([[.8, .76, .84], [1.5, .76, .84], [.8, .76, -.84], [1.5, .76, -.84], [.8, 1.7, 1.15], [1.5, 1.7, 1.15], [.8, 1.7, -1.5], [1.5, 1.7, -1.5], [.8, 2.55, 1.15], [1.46, 2.55, 1.15], [.8, 2.42, -1.55], [1.46, 2.42, -1.55]]), s > 0 ? PL : 'p', { bv: .05 }); rail(b, q([[1.51, 2.22, .06], [1.51, .82, .06], [1.51, .82, -.72], [1.51, 2.22, -.72], [1.51, 2.22, .06]]), .012, HOLE, 4); for (const z of [.44, -.33, -1.08]) { b.cyl(.22, .03, s * 1.5, 2.0, z, 'd', { rz: HP, seg: 18 }); b.cyl(.17, .03, s * 1.515, 2.0, z, SENS, { rz: HP, seg: 18 }); } b.box(.04, .04, .22, s * 1.52, 1.45, -.12, 'k'); lat(b, [[.001, 0], [.2, 0], [.2, .6], [.12, .68], [.001, .68]], s * 1.4, .8, .62, RED, { axis: 'y', seg: 12 });
      /* rear deck, its railing, stowage and the high locker beside the tail */
      b.box(.8, .1, 3.7, s * 1.1, 1.78, -3.35, 'd', { bevel: .02 }); rail(b, [[s * 1.44, 1.84, -1.65], [s * 1.44, 2.22, -1.65], [s * 1.44, 2.22, -3.0], [s * 1.44, 1.84, -3.0]], .022, 'd'); for (const z of [-2.1, -2.55]) bar(b, [s * 1.44, 1.84, z], [s * 1.44, 2.22, z], .018, 'd', 4); crate(b, .5, .36, 1.1, s * 1.12, 2.02, -2.3, s > 0 ? CRATE : OLV); jerry(b, s * 1.3, 1.83, -3.3, s > 0 ? RED : OLV);
      cv(b, q([[.76, 1.84, -3.8], [1.48, 1.84, -3.8], [.76, 1.84, -4.86], [1.48, 1.84, -4.86], [.76, 2.98, -3.86], [1.44, 2.98, -3.86], [.76, 2.98, -4.86], [1.44, 2.98, -4.86]]), s > 0 ? 'p' : RST, { bv: .035 }); rail(b, [[s * 1.49, 1.96, -3.95], [s * 1.465, 2.86, -4.75]], .014, 'd'); rail(b, [[s * 1.49, 1.96, -4.75], [s * 1.465, 2.86, -3.95]], .014, 'd');
      cv(b, q([[1.44, 1.74, -2.34], [1.49, 1.74, -2.34], [1.44, 1.74, -3.4], [1.49, 1.74, -3.4], [1.44, .98, -2.66], [1.49, .98, -2.66], [1.44, .98, -3.1], [1.49, .98, -3.1]]), 'd', { bv: .01 }); b.box(.5, 1.0, .06, s * 1.2, 1.3, -5.02, 'k', { bevel: .01 }); tail(b, s * 1.2, 1.64, -5.08);
      /* jacks */
      b.box(.34, .8, .36, s * 1.0, 1.6, -5.3, 'p', { bevel: .03 }); b.cyl(.09, .6, s * 1.0, 1.0, -5.34, CHROME, { rx: .16, seg: 10 }); b.cyl(.27, .06, s * 1.0, .72, -5.4, 'm', { seg: 14 });
    }
    whip(b, 1.3, 2.95, 4.4, 1.9);
    /* erector: side trusses, saddles and the clamp ring over the warhead joint */
    b.box(1.1, .16, 9.0, 0, 2.3, -.9, 'd', { bevel: .03 }); b.sym(s => { for (const y of [2.42, 2.86]) b.box(.1, .09, 6.4, s * .62, y, -1.9, 'p', { bevel: .015 }); for (let i = 0; i < 9; i++) { const z = 1.2 - i * .76; b.box(.07, .4, .07, s * .62, 2.64, z, 'p', { bevel: 0 }); if (i < 8) bar(b, [s * .62, i % 2 ? 2.44 : 2.84, z], [s * .62, i % 2 ? 2.84 : 2.44, z - .76], .02, 'p', 4); } bar(b, [s * .74, 2.0, -.4], [s * .74, 2.8, -3.6], .075, 'd', 10); bar(b, [s * .74, 2.4, -2.0], [s * .74, 2.86, -3.84], .05, CHROME, 8);
      b.tube([[s * .56, 2.5, 1.95], [s * .74, 2.9, 1.95], [s * .62, 3.36, 1.95], [s * .28, 3.54, 1.95]], .055, 'd', { seg: 7, n: 10 }); b.box(.14, .14, 1.3, s * .4, 3.5, 1.95, 'd', { bevel: .02 }); b.box(.16, .5, .2, s * .66, 2.7, 2.4, 'd', { bevel: .02 }); b.box(.1, .1, .5, s * .56, 3.42, 1.4, 'k', { bevel: .015 }); }); for (const z of [2.6, .3, -2.2, -4.3]) cvm(b, [[.5, 2.34, z - .08], [.5, 2.34, z + .08], [.56, 2.86, z - .08], [.56, 2.86, z + .08], [.1, 2.5, z - .08], [.1, 2.5, z + .08]], 'd', { bv: .02 });
    /* missile: 0.88 m thick, 11.25 m long, long straight cone, cropped cruciform fins */
    const M = 0x737a50, Y = 3.0, U = (pr, c, o = {}) => lat(b, pr, 0, Y, 0, c, { seg: 30, crease: .6, rough: .6, ...o }); U([[.001, -5.7], [.36, -5.74], [.44, -5.6], [.44, 2.94], [.001, 2.94]], M); U([[.44, 2.92], [.3, 3.75], [.301, 3.75], [.001, 3.75]], 0xc9c4b0, { crease: .9 }); U([[.3, 3.74], [.018, 5.44], [.001, 5.46]], RED, { crease: 1.2 });
    for (const [z, w, c] of [[-3.3, .95, 't'], [-.5, .9, 't'], [2.72, .1, 'k'], [.9, .05, 'k'], [-1.9, .05, 'k'], [-4.4, .05, 'k']]) U([[.442, z], [.452, z + .006], [.452, z + w - .006], [.442, z + w]], c); b.box(.12, .07, 6.6, 0, Y + .46, -1.7, M, { bevel: .015 }); for (let k = 0; k < 4; k++) { const a = k * HP + PI / 4, c = Math.cos(a), q = Math.sin(a), f = (r, z, t) => [c * r - q * t, Y + q * r + c * t, z]; cv(b, [-.03, .03].flatMap(t => [f(.42, -4.5, t), f(.9, -5.3, t), f(.9, -6.0, t), f(.42, -6.0, t)]), k % 2 ? M : RST, { bv: .012 }); }
    /* launch table swung up behind the tail inside its tubular guard */
    lat(b, [[.24, 0], [.5, 0], [.5, -.2], [.4, -.26], [.24, -.2]], 0, 2.92, -6.12, 'd', { seg: 26, crease: .5 }); b.box(1.1, .14, .3, 0, 2.4, -6.3, 'd', { bevel: .03 }); lat(b, [[.001, -.5], [.3, -.4], [.36, -.14], [.001, -.14]], 0, 2.92, -6.1, GUNM, { seg: 22 }); b.sym(s => { b.tube([[s * .5, 1.7, -6.72], [s * .78, 1.95, -6.8], [s * .8, 2.9, -6.8], [s * .7, 3.22, -6.8], [s * .4, 3.34, -6.8], [0, 3.36, -6.8]], .06, 'p', { seg: 8, n: 16 }); bar(b, [s * .6, 1.6, -5.2], [s * .56, 1.72, -6.7], .07, 'd', 8); bar(b, [s * .5, 2.4, -6.3], [s * .78, 2.4, -6.78], .045, 'd', 6); bar(b, [s * .6, 1.75, -5.3], [s * .5, 2.36, -6.2], .05, 'd', 6); }); b.box(1.1, .12, .12, 0, 1.7, -6.72, 'd', { bevel: .02 });
    b.meta.muzzle = [0, 3.0, 3.0]; b.meta.recoil = 0; b.meta.mh = 3.9;
    grow(b, M_LORRY);
  },
});
Object.assign(DRONE, {
  /* FPV quad: X of pale arms, red motors, strapped battery on top, long RPG warhead below */
  fpv2(b) {
    const ARM = [0x33363a, 0, 0, .3, 0, .45], MOT = [0x1f2225, 0, 0, .6, 0, .35], WH = [0x5a6640, 0, 0, .1, 0, .6], ZIP = 0xe0dcc8, PR = [0x6f6d66, 0, 0, .2, 0, .45], M = .15;
    /* frame plates on posts, electronics between, camera cage in front */
    cvm(b, [[.024, 0, .098], [.038, 0, .06], [.038, 0, -.075], [.024, 0, -.1], [.024, .005, .098], [.038, .005, .06], [.038, .005, -.075], [.024, .005, -.1]], ARM, { bv: .0015 }); cvm(b, [[.022, .036, .09], [.034, .036, .055], [.034, .036, -.07], [.022, .036, -.09], [.022, .041, .09], [.034, .041, .055], [.034, .041, -.07], [.022, .041, -.09]], ARM, { bv: .0015 });
    b.sym(s => { for (const z of [-.06, 0, .05]) b.cyl(.0035, .034, s * .028, .02, z, 'm', { seg: 6 }); b.box(.004, .04, .05, s * .026, .022, .085, ARM, { bevel: .001 }); }); b.box(.04, .014, .045, 0, .014, -.01, 0x2c5a3a, { bevel: .002 }); b.box(.04, .034, .026, 0, .02, .098, 'k', { rx: -.4, bevel: .005 }); b.cyl(.012, .016, 0, .024, .115, GUNM, { rx: HP - .4, seg: 12 }); b.cyl(.0095, .004, 0, .0275, .1235, SENS, { rx: HP - .4, seg: 12 });
    /* battery brick on top in team tape, two white straps, power lead */
    b.box(.076, .06, .135, 0, .072, -.012, 'k', { bevel: .008 }); b.box(.0775, .05, .11, 0, .0795, -.012, 't', { bevel: .007 }); for (const z of [-.05, .026]) b.box(.08, .064, .007, 0, .0735, z, ZIP, { bevel: .002 }); b.tube([[.018, .07, -.08], [.036, .05, -.1], [.02, .03, -.09]], .004, WIRE, { seg: 6 }); b.box(.012, .016, .02, .035, .045, -.1, YEL2, { bevel: .003 });
    b.tube([[-.016, .042, -.092], [-.018, .1, -.1], [-.018, .17, -.1]], .0035, 0x4a7ab0, { seg: 6 }); lat(b, [[.001, 0], [.012, 0], [.016, .008], [.016, .018], [.012, .024], [.001, .025]], -.018, .17, -.1, 'k', { axis: 'y', seg: 12 });
    /* PG-7 round slung under the plates: 85 mm warhead, brass nose, motor tube without its booster */
    lat(b, [[.001, -.235], [.017, -.235], [.02, -.225], [.02, -.085], [.026, -.08], [.026, -.065], [.021, -.06], [.03, -.03], [.0425, .02], [.0425, .062]], 0, -.05, .02, WH, { seg: 20, crease: .7 }); lat(b, [[.0425, .062], [.0385, .1], [.03, .145], [.018, .186]], 0, -.05, .02, WH, { seg: 20, crease: .8 }); lat(b, [[.018, .186], [.0155, .2], [.012, .222], [.007, .226], [.001, .227]], 0, -.05, .02, CHROME, { seg: 16, crease: .7 }); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; b.cyl(.0045, .008, Math.cos(a) * .024, -.05 + Math.sin(a) * .024, -.058, HOLE, { rx: HP, seg: 6 }); }
    for (const [z, r] of [[-.045, .032], [.055, .046]]) { b.torus(r, .003, 0, -.044, z, ZIP, { seg: 18 }); }
    let i = 0; for (const [x, z] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
      b.part('body'); const X = x * M, Z = z * M, q = (k, t, y) => [x * k + z * t, y, z * k - x * t];
      /* arm: two rails with cross pieces, clip-on landing strut */
      for (const t of [-1, 1]) cv(b, [q(.03, t * .013, .005), q(.03, t * .018, .005), q(.03, t * .013, .014), q(.03, t * .018, .014), q(M - .008, t * .009, .009), q(M - .008, t * .014, .009), q(M - .008, t * .009, .016), q(M - .008, t * .014, .016)], ARM, { bv: .001 }); for (const k of [.06, .09, .12]) bar(b, q(k, -.014, .011), q(k + .012, .014, .011), .003, ARM, 4); b.cyl(.019, .006, X, .012, Z, ARM, { seg: 14 }); b.cyl(.0155, .05, x * .1, .02, z * .1, z > 0 ? 't' : 'k', { rz: HP, ry: Math.atan2(-z, x), seg: 10, sx: .4 });
      bar(b, [X, .01, Z], [x * .165, -.1, z * .165], .0035, 'k', 5); bar(b, q(.12, 0, .008), [x * .165, -.1, z * .165], .0025, 'k', 4);
      lat(b, [[.001, 0], [.017, 0], [.017, .005], [.02, .008], [.02, .026], [.017, .03], [.001, .031]], X, .014, Z, MOT, { axis: 'y', seg: 16, crease: .7 }); b.cyl(.0202, .003, X, .036, Z, CHROME, { seg: 16 });
      b.part('rot' + i, [X, .049, Z]); b.cyl(.006, .014, X, .05, Z, CHROME, { seg: 8 }); b.cyl(.011, .007, X, .049, Z, PR, { seg: 10 });
      for (let k = 0; k < 3; k++) b.loft([[.05, .5, .2, .6], [.25, 1.1, .1, .42], [.7, 1.1, .08, .25], [1, .5, .08, .16]].map(([r, c, t, tw]) => ({ at: r * .127, pts: naca(-c * .017 * (i & 1 ? -1 : 1), c * .034, t, 0, i & 1 ? -1 : 1, tw * (i & 1 ? 1 : -1)) })), X, .049, Z, PR, { axis: 'x', ry: k * TAU / 3 + i * .5, crease: 1.1 });
      i++;
    }
    b.meta.mh = .17; grow(b, 5.0);
  },
  /* Shahed: thick delta with upright tip fins, patched in scrap colours, wooden propeller */
  shahed2(b) {
    const C = [0xbdb69e, 0, 0, .1, 0, .6], C2 = [0x8d8872, 0, 0, .1, 0, .65], R = [0x8a4a2a, 0, 0, .1, 0, .85], G = [0x5c6b66, 0, 0, .1, 0, .7], n = 1.7, y = .07, q = y - .05;
    /* body rows: distance behind the nose, width, bottom, top */
    const F = spl([[0, .02, -.035, -.015], [.03, .13, -.09, .035], [.1, .215, -.135, .075], [.22, .3, -.175, .12], [.4, .352, -.2, .148], [.6, .374, -.211, .16], [.82, .37, -.211, .16], [1.3, .345, -.2, .15], [2, .3, -.18, .125], [2.6, .25, -.155, .095], [2.84, .22, -.135, .08]], 3);
    const run = (u, v, c, d = 0) => { const at = s => { let k = 0; while (k < F.length - 2 && F[k + 1][0] < s) k++; const t = (s - F[k][0]) / (F[k + 1][0] - F[k][0]); return F[k].map((h, i) => h + (F[k + 1][i] - h) * t); }; b.loft([at(u), ...F.filter(r => r[0] > u + .004 && r[0] < v - .004), at(v)].map(([s, w, lo, hi]) => fus(n - s, w + d * 2, y + lo - d, y + hi + d, 2.1, 0, 22)), 0, 0, 0, c, { crease: 1.1 }); };
    run(0, .3, R); run(.3, .79, C); run(.79, 2.84, G); run(.76, .82, 'k', .006); run(1.25, 1.6, 't', .008); run(2.2, 2.23, 'k', .005);
    b.sym(s => {
      const W = [[.08, .84, .06], [.24, .99, .075], [.29, 1.07, .075], [1.2, 2.43, .1], [1.27, 2.56, .09], [1.3, 2.72, .07]], cut = (x0, x1, d = 0) => { const at = x => { let k = 0; while (k < W.length - 2 && W[k + 1][0] < x) k++; const t = (x - W[k][0]) / (W[k + 1][0] - W[k][0]); return [x, W[k][1] + (W[k + 1][1] - W[k][1]) * t, W[k][2] + (W[k + 1][2] - W[k][2]) * t]; }; return [at(x0), ...W.filter(w => w[0] > x0 + .001 && w[0] < x1 - .001), at(x1)].map(([x, a, t]) => ({ x: s * x, y: q, z: n - a, c: 2.98 - a, t: t + d })); };
      foil(b, cut(.08, 1.0), C); foil(b, cut(1.0, 1.3), 't'); foil(b, cut(.4, .8, .02), s > 0 ? R : G, { r: [.3, .74] });
      /* elevons behind a straight hinge, split once, and the probe on the leading edge */
      b.box(.84, .034, .014, s * .7, q, n - 2.8, 'k', { bevel: 0 }); b.box(.014, .03, .18, s * .84, q, n - 2.89, 'k', { bevel: 0 }); b.cyl(.012, .3, s * .73, q - .01, n - 1.62, 'm', { rx: HP, seg: 6 });
      fin(b, [[-.24, 2.8, 3.09, .05], [-.05, 2.64, 3.08, .06], [.17, 2.81, 3.09, .05]].map(([h, a, c, t]) => ({ y: y + h, x: s * 1.25, z: n - a, c: c - a, t })), s > 0 ? C2 : R);
      for (const a of [2.92, 3.06]) { b.cyl(.045, .13, s * .12, y, n - a, GUNM, { rz: HP, seg: 10 }); for (let i = 0; i < 4; i++) b.cyl(.06, .009, s * (.09 + i * .027), y, n - a, 'm', { rz: HP, seg: 12 }); b.cyl(.02, .14, s * .13, y - .1, n - a, RST, { seg: 7 }); }
    });
    b.cyl(.06, .3, 0, y, n - 2.96, GUNM, { rx: HP, seg: 14 }); b.cyl(.05, .02, 0, y + .162, n - .98, C2, { seg: 12 }); b.box(.13, .012, .2, 0, y + .128, n - 1.9, R, { bevel: 0 });
    prop(b, 0, y, n - 3.2, .4, 2, .075, [0x8a6236, 0, 0, .1, 0, .5]); lat(b, [[.055, .05], [.055, -.05], [.03, -.09], [.001, -.1]], 0, y, n - 3.2, 'm', { seg: 12 });
    b.part('body'); b.meta.mh = .74; grow(b, 1.22);
  },
});
