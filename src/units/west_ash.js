/* Ashfall Front: civilian trucks and Cold War relics rebuilt out of scrap. Forward is +z, ground at y = 0. */
import { HP, PI } from '../util.js';
import { CRATE, TAN, CANVAS, RUST, RUB } from './common.js';
import { TANK } from './armor.js';
import { CAR, TRUCK } from './wheeled.js';
import { DRONE, foil, fin, fus, naca, spl, prop } from './air.js';
import { gunner } from './people.js';
import {
  TAU, lat, P2, P3, LAMP, TAIL, AMB, GUNM, HOLE, CHROME, SENS, cv, cvm, cv2, gear, tyre, frame, bar, rail, grille, hatch, cupola, lampSet, tail, eye, whip, jerry, roll, crate, lump, cannon, mg, lean, pane, pane2, groove2, sitter,
} from './west_kit.js';

const PL = [0x6a6459, 0, 0, .35, 0, .7], RST = [0x8a4a2a, 0, 0, .1, 0, .95], CREAM = 0xb9b09a, BLU = 0x44708a, OLV = 0x565c3c, WIRE = 0xb0281e, SACK = 0xa08a5c, RED = 0x9c2f22, OCH = 0xb07c2c;
const arch = (zc, yc, r, n = 9) => Array.from({ length: n + 1 }, (_, i) => [zc - Math.cos(i / n * PI) * r, yc + Math.sin(i / n * PI) * r]);
/* 200-litre drum with rolling hoops */
const drum = (b, x, y, z, c, o = {}) => lat(b, [[.001, 0], [.26, 0], [.27, .03], [.26, .25], [.28, .27], [.26, .29], [.26, .53], [.28, .55], [.26, .57], [.26, .78], [.25, .8], [.001, .79]], x, y, z, c, { axis: 'y', seg: 14, crease: .5, rough: .8, ...o });
/* gas bottle, standing or lying */
const bottle = (b, x, y, z, c, o = {}) => lat(b, [[.001, 0], [.16, 0], [.17, .04], [.17, .62], [.13, .74], [.06, .78], [.06, .88], [.001, .88]], x, y, z, c, { axis: 'y', seg: 12, crease: .7, ...o });
/* irregular welded plate with bolt heads, lying in the x-plane of a flank */
const patchPlate = (b, s, x, y, z, h, l, col, tilt = 0) => { b.box(.045, h, l, s * x, y, z, col, { rz: s * tilt, bevel: .012 }); for (const u of [-1, 1]) for (const v of [-1, 1]) b.sph(.022, s * (x + .03), y + v * (h / 2 - .06), z + u * (l / 2 - .07), 'd', { seg: 5 }); };

/* light truck up to the back of the cab: arches, bonnet, glasshouse. C body, D odd door, o.open = roof cut off, o.team = bonnet panel */
function rig(b, C, D, o = {}) {
  const r = .46, X = .84, zf = 1.42, zr = o.zr ?? -1.4; for (const s of [-1, 1]) for (const z of o.axles || [zr, zf]) tyre(b, s * X, r, z, r, .34, { rim: o.rim || (z === zf && s > 0 ? RST : 'd'), lugs: 13, q: .54 });
  b.box(1.1, .34, 4.5, 0, .66, -.1, 'k', { bevel: .03 }); for (const z of o.axles || [zr, zf]) b.cyl(.06, 1.5, 0, r, z, 'k', { rz: HP, seg: 7 });
  b.ext([[-.5, .5], ...arch(zf, .46, .58), [2.12, .54], [2.32, .64], [2.34, 1.0], [2.18, 1.14], [1.02, 1.26], [-.5, 1.26]], 1.9, 0, 0, 0, C, { bevel: .06 });
  b.sym(s => b.ext([...arch(zf, .46, .56), ...arch(zf, .46, .66).reverse()], .16, s * .95, 0, 0, s > 0 ? 'd' : C, { bevel: .015 }));
  /* bonnet with its bulge and team panel, scuttle */
  cvm(b, [[.7, 1.24, 1.0], [.62, 1.32, 1.08], [.6, 1.2, 2.2], [.66, 1.1, 2.24]], C, { bv: .03 }); if (o.team !== 0) b.box(1.0, .035, .84, 0, 1.31, 1.62, 't', { rx: .105, bevel: .012 }); else { b.box(.7, .03, .6, .18, 1.305, 1.6, RST, { rx: .105, bevel: .01 }); }
  /* cab */
  const w = .9, t = .74, y0 = 1.24, y1 = 1.94, S0 = [w, y0, -.42], S1 = [w, y0, 1.06], T0 = [t, y1, -.36], T1 = [t, y1, .5];
  if (!o.open) {
    cvm(b, [S0, S1, T0, T1].map(([x, y, z]) => [x - .03, y, z]), SENS, { bv: .02 }); b.sym(s => { const q = p => [s * p[0], p[1], p[2]]; bar(b, q(S1), q(T1), .045, C, 7); bar(b, q(S0), q(T0), .06, C, 7); bar(b, [s * w, y0, .16], [s * t, y1, .16], .035, C, 6); bar(b, q(T0), q(T1), .045, C, 6); bar(b, q(S0), q(S1), .035, C, 6); });
    cvm(b, [[t + .02, y1 - .02, -.42], [t + .02, y1 - .02, .56], [t - .06, y1 + .07, -.36], [t - .06, y1 + .07, .48]], C, { bv: .02 }); cvm(b, [[w - .02, y0, -.42], [w - .02, y0, -.48], [t, y1, -.36], [t, y1, -.44]], C, { bv: .01 }); b.box(.9, .36, .03, 0, 1.6, -.47, SENS); b.box(.05, .7, .04, 0, 1.6, .78, C, { rx: -.67 });
  } else {
    /* roof cut away: seats, wheel, a man driving, plate where the windscreen was */
    b.box(1.6, .1, 1.3, 0, 1.0, .25, 'k'); b.sym(s => { b.box(.5, .14, .5, s * .42, 1.2, .1, 'k', { bevel: .04 }); b.box(.5, .56, .12, s * .42, 1.5, -.2, 'k', { rx: -.12, bevel: .04 }); }); sitter(b, .42, 1.2, .08, 0x7a6a48, 0x4a4a36, [.38, .5], { hat: SACK }); b.torus(.17, .022, .42, 1.62, .62, 'k', { rx: -.5, seg: 14 });
    cv(b, [[-.88, 1.24, 1.02], [-.88, 1.24, .96], [.88, 1.24, 1.02], [.88, 1.24, .96], [-.78, 1.74, .8], [-.78, 1.74, .74], [.8, 1.66, .84], [.8, 1.66, .78]], PL, { bv: .012 }); b.box(.42, .13, .05, .42, 1.55, .9, HOLE, { rx: -.42 }); b.sym(s => b.box(.08, .1, 1.4, s * .92, 1.28, .3, C, { bevel: .025 }));
  }
  /* doors, odd panel, rust, sills, mirrors, lamps */
  b.box(.025, .62, 1.16, .955, .92, .3, D, { bevel: .008 }); b.sym(s => { for (const z of [.9, -.3]) b.box(.02, .64, .026, s * .957, .92, z, HOLE); b.box(.035, .035, .16, s * .975, 1.1, -.16, 'k'); b.box(.02, .16, .6, s * .957, .62, .24, RST); b.box(.02, .14, .4, s * .957, .72, 2.02, RST); b.box(.2, .05, 1.2, s * .98, .5, .3, 'k'); rail(b, [[s * .92, 1.34, .92], [s * 1.12, 1.42, .98], [s * 1.12, 1.52, .98]], .016, 'k', 4); b.box(.04, .22, .16, s * 1.12, 1.54, .98, 'k', { bevel: .01 }); lat(b, [[.11, 0], [.13, .02], [.13, .05], [.11, .06]], s * .68, .92, 2.31, 'd', { seg: 12 }); b.cyl(.105, .03, s * .68, .92, 2.34, LAMP, { rx: HP, seg: 12 }); b.box(.12, .1, .04, s * .88, .92, 2.3, AMB); });
  b.box(1.0, .3, .05, 0, .92, 2.32, HOLE); for (let i = 0; i < 4; i++) b.box(1.0, .028, .05, 0, .82 + i * .07, 2.345, CHROME);
  /* bumper made of channel iron, bull bar */
  b.box(1.96, .2, .16, 0, .62, 2.42, PL, { bevel: .03 }); if (o.bull !== 0) { b.tube([[-.6, .5, 2.54], [-.6, 1.1, 2.58], [-.46, 1.24, 2.58], [.46, 1.24, 2.58], [.6, 1.1, 2.58], [.6, .5, 2.54]], .04, 'k', { seg: 7, tension: .2 }); bar(b, [-.6, .86, 2.57], [.6, .86, 2.57], .03, 'k', 6); }
}
/* styleside bed behind it: floor at y .84, rim at 1.26 */
function bed(b, C, o = {}) {
  const z0 = -.54, z1 = -2.42; b.box(1.74, .06, 1.88, 0, .82, (z0 + z1) / 2, 'd'); for (let i = 0; i < 8; i++) b.box(.07, .025, 1.84, -.7 + i * .2, .86, (z0 + z1) / 2, 'k'); b.box(1.84, .46, .07, 0, 1.03, z0, C, { bevel: .015 });
  b.sym(s => { b.ext([[z1, .62], [z1 + .06, .52], ...arch(-1.4, .46, .58), [z0, .5], [z0, 1.26], [z1, 1.26]], .1, s * .9, 0, 0, C, { bevel: .025 }); b.ext([...arch(-1.4, .46, .56), ...arch(-1.4, .46, .66).reverse()], .16, s * .95, 0, 0, s < 0 ? 'd' : C, { bevel: .015 }); b.box(.34, .3, 1.1, s * .72, 1.0, -1.4, 'd', { bevel: .06 }); b.box(.1, .28, .05, s * .88, .96, z1 - .02, TAIL); b.box(.32, .3, .025, s * .84, .36, -2.0, 'k'); bar(b, [s * .9, 1.28, z0], [s * .9, 1.28, z1], .035, 'k', 6); });
  if (o.gate !== 0) { b.box(1.74, .52, .07, 0, 1.0, z1, o.gate || 't', { bevel: .015 }); b.box(.34, .05, .03, 0, 1.12, z1 - .05, 'k'); } b.box(1.8, .13, .14, 0, .56, z1 - .06, 'd', { bevel: .02 });
}

Object.assign(CAR, {
  /* scrap hauler: cream body, tall timber stake sides round the bed */
  pickup2(b) {
    rig(b, CREAM, BLU); bed(b, CREAM, { gate: 0 });
    b.sym(s => { for (let j = 0; j < 4; j++) b.box(.05, .15, 2.06, s * .99, 1.4 + j * .23, -1.5, j % 2 ? TAN : CRATE, { rough: 1, bevel: .012 }); for (let i = 0; i < 4; i++) b.box(.07, 1.0, .1, s * 1.04, 1.7, -.58 - i * .62, 0x5f4426, { rough: 1, bevel: .015 }); });
    for (let j = 0; j < 4; j++) { b.box(1.98, .15, .05, 0, 1.4 + j * .23, -.5, j % 2 ? CRATE : TAN, { rough: 1, bevel: .012 }); b.box(1.98, .15, .05, 0, 1.0 + j * .33, -2.56, j % 2 ? CRATE : TAN, { rough: 1, bevel: .012 }); } b.sym(s => b.box(.1, 1.4, .07, s * .8, 1.5, -2.62, 0x5f4426, { rough: 1, bevel: .015 })); b.box(1.2, .34, .04, 0, 1.5, -2.63, 't', { bevel: .01 });
    /* spare wheel and roll on the roof */
    lat(b, [[.17, 0], [.38, 0], [.43, .06], [.43, .17], [.38, .23], [.17, .23]], -.24, 2.03, .06, RUB, { axis: 'y', seg: 18, crease: .7 }); b.cyl(.17, .14, -.24, 2.13, .06, RST, { seg: 12 }); roll(b, .1, 2.12, -.3, 1.1, .12, CANVAS); whip(b, -.86, 1.24, 1.1, 1.3);
    b.part('cargo');
    for (const [x, y, z, w, h, d, c, a] of [[-.42, 1.12, -.95, .8, .5, .7, RST, .1], [.45, 1.1, -1.0, .7, .46, .8, PL, -.2], [.3, 1.52, -.95, .9, .1, .7, BLU, .5], [-.4, 1.08, -2.1, .7, .44, .56, 0x7a7466, .3]]) b.box(w, h, d, x, y, z, c, { ry: a, rx: a * .4, bevel: .02 });
    drum(b, .5, .86, -2.05, BLU); drum(b, -.05, .86, -1.6, RST, { rz: .25 }); lat(b, [[.17, 0], [.38, 0], [.43, .06], [.43, .17], [.38, .23], [.17, .23]], -.4, 1.42, -1.7, RUB, { axis: 'y', seg: 16, rx: .3 }); for (let i = 0; i < 4; i++) b.cyl(.05, 2.3, -.2 + i * .16, 1.75 + (i & 1) * .08, -1.45, i & 1 ? RST : CHROME, { rx: HP + .24, ry: (i - 1.5) * .06, seg: 7 }); b.box(.6, .5, .5, -.36, 1.75, -1.1, 0xd0cbb8, { ry: .5, rx: .4, bevel: .03 });
    b.meta.mh = 2.5;
  },
  /* gun truck: patchwork paint, roof sawn off, sandbagged bed, heavy gun behind a big welded shield */
  technical2(b) {
    rig(b, 'p', RED, { open: 1, team: 0 }); bed(b, 'p', { gate: 't' });
    b.box(1.5, .03, .9, 0, 1.325, 1.6, 't', { rx: .105, bevel: .01 }); b.sym(s => { patchPlate(b, s, .985, .95, -1.0, .6, .8, s > 0 ? PL : RST, .03); patchPlate(b, s, .985, .98, -1.95, .5, .8, s > 0 ? RST : PL, -.02); });
    /* sandbag parapet, two courses */
    const bag = (x, y, z, ry) => b.sph(.21, x, y, z, SACK, { seg: 10, sx: .8, sy: .5, sz: 1.35, ry, rough: 1 }); for (let j = 0; j < 2; j++) { b.sym(s => { for (let i = 0; i < 4; i++) bag(s * (.86 - j * .03), 1.36 + j * .18, -.82 - i * .48 - j * .2, .06 * (i % 2 ? 1 : -1)); }); for (let i = 0; i < 4 - j; i++) bag(-.66 + i * .44 + j * .22, 1.36 + j * .18, -2.42, HP); }
    crate(b, .5, .3, .3, -.5, 1.0, -.8, OLV); jerry(b, .62, .86, -.82, RED, {}); whip(b, -.86, 1.28, -.6, 2.2); b.box(.02, .42, .7, -.86, 2.9, -1.02, 't', { ry: .1 });
    b.part('turret', [0, .88, -1.45]);
    b.cyl(.5, .05, 0, .88, -1.45, 'm', { seg: 20 }); b.cyl(.08, 1.0, 0, 1.36, -1.45, 'm', { seg: 10 }); for (let k = 0; k < 4; k++) { const a = k * HP + .78; bar(b, [0, 1.4, -1.45], [Math.sin(a) * .42, .9, -1.45 + Math.cos(a) * .42], .03, 'm', 6); }
    gunner(b, 'a_militia', 0, .88, -2.28, [1.3, .4]);
    b.part('barrel', [0, 1.98, -1.45], 'turret');
    b.box(.2, .22, .8, 0, 2.0, -1.4, GUNM, { bevel: .03 }); b.box(.26, .3, .42, .26, 1.94, -1.3, OLV, { bevel: .03 }); lat(b, [[.07, 0], [.075, .04], [.075, .7], [.045, .74], [.045, 1.55], [.085, 1.58], [.085, 1.8], [.03, 1.8]], 0, 2.03, -1.05, GUNM, { seg: 12 }); for (let i = 0; i < 6; i++) b.torus(.078, .014, 0, 2.03, -.98 + i * .11, 'm', { seg: 10 }); b.sym(s => b.box(.035, .16, .05, s * .07, 2.02, -1.82, 'k'));
    /* shield: two crooked plates, a slot for the barrel */
    b.sym(s => { cv(b, [[.1, 1.62, -.82], [.72, 1.58, -1.0], [.1, 2.52, -.94], [.62, 2.42, -1.1]].flatMap(([x, y, z]) => [[s * x, y, z], [s * x, y, z - .04]]), s > 0 ? PL : RST, { bv: .008 }); for (const [x, y, z] of [[.2, 1.72, -.8], [.6, 1.68, -.92], [.2, 2.4, -.9], [.52, 2.34, -1.02]]) b.sph(.028, s * x, y, z, 'd', { seg: 6 }); }); b.box(.24, .1, .05, 0, 2.46, -.93, 't', { bevel: .01 });
    b.meta.muzzle = [0, 2.03, .8]; b.meta.recoil = .1; b.meta.mh = 2.9;
  },
  /* flak truck: dropside deck wider than the cab, twin 23 mm reared up on its ring carriage */
  flak2(b) {
    rig(b, 'p', BLU, { axles: [-2.0, -1.12, 1.42], team: 0 });
    /* deck, folded-down sides, props */
    b.box(2.3, .1, 2.7, 0, 1.08, -1.72, 'd', { bevel: .02 }); for (let i = 0; i < 9; i++) b.box(.235, .035, 2.64, -.98 + i * .245, 1.145, -1.72, i % 3 ? CRATE : TAN, { rough: 1 }); b.sym(s => { b.box(.06, .42, 2.6, s * 1.21, .88, -1.72, s > 0 ? 'p' : RST, { rz: s * .1, bevel: .015 }); for (const z of [-.62, -1.72, -2.82]) b.box(.09, .16, .1, s * 1.18, 1.1, z, 'k'); b.box(.1, .26, .05, s * .8, .9, -3.05, TAIL); b.cyl(.05, .7, s * 1.08, .7, -2.95, 'm', { seg: 7 }); b.cyl(.16, .05, s * 1.08, .32, -2.95, 'm', { seg: 10 }); });
    b.box(2.3, .3, .06, 0, 1.0, -3.08, 't', { bevel: .015 }); b.box(2.2, .7, .06, 0, 1.5, -.44, PL, { bevel: .015 }); b.box(1.3, .03, .5, 0, 2.03, .06, 't', { bevel: .01 }); crate(b, .4, .28, .5, .86, 1.3, -.8, OLV); crate(b, .4, .28, .5, -.86, 1.3, -.8, OLV); crate(b, .4, .26, .5, .84, 1.57, -.8, OLV, { ry: .15 }); whip(b, -.86, 1.24, 1.1, 1.3);
    b.part('turret', [0, 1.16, -1.85]);
    lat(b, [[.62, 0], [.84, 0], [.84, .07], [.62, .07]], 0, 1.17, -1.85, 'd', { axis: 'y', seg: 26 }); for (const a of [0, HP]) b.box(1.5, .07, .12, 0, 1.24, -1.85, 'd', { ry: a, bevel: .015 }); cv2(b, [[.2, 1.24, -1.4], [.3, 1.24, -1.4], [.2, 1.24, -2.3], [.3, 1.24, -2.3], [.2, 2.0, -1.7], [.3, 2.0, -1.7], [.2, 2.0, -2.02], [.3, 2.0, -2.02]], 'p', { bv: .02 });
    /* layer's seat and the man on it, ammunition cans outboard */
    b.box(.4, .08, .4, -.62, 1.5, -2.2, 'k', { bevel: .02 }); bar(b, [-.62, 1.5, -2.2], [-.3, 1.26, -1.95], .04, 'm'); sitter(b, -.62, 1.56, -2.22, 0x6a5a3c, 0x58502f, [.42, .5], { hat: SACK }); b.sym(s => { b.box(.24, .44, .6, s * .62, 1.72, -1.75, OLV, { bevel: .03 }); });
    b.part('barrel', [0, 1.92, -1.85], 'turret');
    const up = lean(b, -.6, 1.92, -1.85, () => {
      b.cyl(.09, 1.1, 0, 1.92, -1.85, 'm', { rz: HP, seg: 10 }); b.box(.36, .2, .9, 0, 1.98, -1.8, GUNM, { bevel: .03 }); b.box(.2, .14, .16, 0, 2.16, -1.5, 'd', { bevel: .02 }); b.torus(.13, .012, 0, 2.28, -1.2, 'm', { seg: 14 });
      b.sym(s => { b.box(.17, .26, 1.3, s * .3, 1.94, -1.55, 'p', { bevel: .03 }); lat(b, [[.08, 0], [.08, .3], [.055, .34], [.05, 1.75], [.1, 2.05], [.1, 2.1], [.05, 2.1]], s * .3, 1.97, -.95, GUNM, { seg: 12 }); for (const z of [-.3, .2]) b.torus(.062, .012, s * .3, 1.97, z, 'm', { seg: 10 }); }); b.box(.66, .06, .08, 0, 1.97, -.4, 'd');
    }); b.meta.muzzle = up([.3, 1.97, 1.15]); b.meta.muzzle2 = up([-.3, 1.97, 1.15]); b.meta.recoil = .06; b.meta.mh = 3.6;
  },
  /* car bomb: the hauler's body gone to rust, bed crammed with drums and bottles under straps, wires run to the cab */
  vbied2(b) {
    rig(b, CREAM, RST, { team: 0, bull: 0 }); bed(b, CREAM, { gate: 't' });
    b.box(1.76, .62, .05, 0, 1.0, 2.5, PL, { rx: -.12, bevel: .012 }); b.box(1.5, .42, .05, 0, 1.6, .84, PL, { rx: -.68, bevel: .012 }); b.box(.4, .08, .06, .36, 1.64, .85, HOLE, { rx: -.68 }); b.sym(s => patchPlate(b, s, .99, 1.02, .3, .66, 1.1, s > 0 ? PL : RST));
    const DR = [RED, BLU, RED, OCH, RED, BLU]; DR.forEach((c, i) => drum(b, (i % 3 - 1) * .57, .86, i < 3 ? -.86 : -1.46, c)); for (const [x, z, c] of [[-.6, -2.02, OCH], [-.2, -2.08, 0x8a939a], [.2, -2.02, OCH], [.6, -2.08, 0x8a939a]]) bottle(b, x, .86, z, c);
    for (const x of [-.28, .28]) lat(b, [[.001, -.5], [.17, -.46], [.18, -.4], [.18, .4], [.13, .5], [.06, .54], [.001, .55]], x, 1.86, -1.2, x > 0 ? RED : 0x8a939a, { seg: 12, crease: .7 });
    for (const z of [-.86, -1.46]) b.tube([[-.92, 1.28, z], [-.84, 1.7, z], [0, 1.74 + (z > -1 ? .02 : 0), z], [.84, 1.7, z], [.92, 1.28, z]], .03, 'k', { seg: 5, n: 18, tension: .3 }); b.box(.34, .16, .26, 0, 2.12, -1.2, 'k', { bevel: .02 }); b.sph(.05, .1, 2.22, -1.2, [0xff2a18, 0, 0, 0, 1.6, .3], { seg: 8 });
    for (const q of [[[0, 2.16, -1.08], [.1, 2.3, -.7], [.3, 2.05, -.3], [.4, 2.03, .1]], [[-.1, 2.14, -1.2], [-.5, 2.0, -1.0], [-.57, 1.7, -.86]], [[.1, 2.14, -1.3], [.5, 2.0, -1.6], [.6, 1.76, -2.08]], [[-.1, 2.14, -1.3], [-.4, 2.0, -1.7], [-.6, 1.76, -2.02]]]) b.tube(q, .026, WIRE, { seg: 6, n: 14 }); whip(b, -.5, 2.0, -.2, 1.6); b.box(1.0, .03, .4, .1, 2.03, .12, RST, { bevel: .01 });
    b.meta.mh = 2.6;
  },
  /* jammer van: high-roof delivery van, a scavenged dish and a thicket of aerials bolted to the roof */
  van2(b) {
    const r = .42; for (const s of [-1, 1]) for (const z of [-1.5, 1.45]) tyre(b, s * .84, r, z, r, .3, { rim: s > 0 ? 'd' : RST, lugs: 13 }); b.box(1.2, .3, 4.3, 0, .56, 0, 'k');
    b.ext([[-2.4, .62], [-2.34, .46], ...arch(-1.5, .42, .54), ...arch(1.45, .42, .54), [2.24, .46], [2.38, .62], [2.42, 1.08], [2.2, 1.28], [1.6, 2.02], [1.3, 2.16], [-2.3, 2.2], [-2.42, 2.06]], 1.94, 0, 0, 0, 0xa8a08c, { bevel: .08 });
    const F = [[-.86, 1.3, 2.2], [.86, 1.3, 2.2], [.8, 2.0, 1.64], [-.8, 2.0, 1.64]]; pane(b, F, .02, .98, .04, .92, { fcol: 'k', fw: .035 }); const Q = [[.975, 1.28, 1.84], [.975, 1.28, .8], [.975, 1.92, .8], [.975, 1.92, 1.42]]; pane2(b, Q, .04, .96, .06, .94, { fcol: 'k', fw: .03 });
    /* mismatched panels: ochre side door, primer wing, faded stripe, team belt */
    b.box(.03, 1.3, 1.24, .985, 1.36, -.02, OCH, { bevel: .01 }); b.box(.03, 1.26, 1.2, -.985, 1.36, -.02, BLU, { bevel: .01 }); b.sym(s => { b.box(.02, 1.3, .026, s * .99, 1.36, -.68, HOLE); b.box(.035, .36, 1.5, s * .985, 1.62, -1.56, 't', { bevel: .01 }); b.box(.03, .4, .56, s * .98, .96, 2.0, s > 0 ? RST : 0x7a5a48, { bevel: .01 }); b.box(.02, .14, .9, s * .982, .62, .1, RST); lat(b, [[.11, 0], [.13, .02], [.13, .05], [.11, .06]], s * .7, .92, 2.4, 'd', { seg: 12 }); b.cyl(.105, .03, s * .7, .92, 2.43, LAMP, { rx: HP, seg: 12 }); b.box(.1, .3, .04, s * .84, 1.0, -2.44, TAIL); b.box(.62, .5, .03, s * .4, 1.7, -2.43, SENS); rail(b, [[s * .96, 1.5, 1.66], [s * 1.16, 1.56, 1.76], [s * 1.16, 1.68, 1.76]], .016, 'k', 4); b.box(.04, .28, .16, s * 1.16, 1.68, 1.76, 'k', { bevel: .01 }); });
    b.box(1.0, .16, .04, 0, .92, 2.42, HOLE); b.box(1.96, .18, .14, 0, .58, 2.42, PL, { bevel: .03 }); b.box(1.9, .16, .12, 0, .56, -2.44, 'd', { bevel: .02 }); b.box(.02, 1.4, .03, 0, 1.3, -2.44, HOLE);
    /* roof frame, generator, cable, aerials in all sizes */
    rail(b, [[-.84, 2.34, 1.1], [.84, 2.34, 1.1], [.84, 2.34, -2.2], [-.84, 2.34, -2.2], [-.84, 2.34, 1.1]], .03, 'k', 6); for (const z of [1.1, 0, -1.1, -2.2]) { b.box(1.7, .035, .06, 0, 2.33, z, 'k'); b.sym(s => b.cyl(.024, .2, s * .82, 2.25, z, 'k', { seg: 5 })); } b.box(.62, .4, .5, .46, 2.55, -1.85, RED, { bevel: .04 }); grille(b, .4, .3, .46, 2.76, -1.85, 4, { col: 'd' }); b.box(1.2, .035, .6, -.0, 2.37, .76, 't', { bevel: .012 });
    const spike = (x, z, h, r2, c) => { b.cyl(.07, .12, x, 2.42, z, 'k', { seg: 8 }); b.cyl(r2, h, x, 2.42 + h / 2, z, c, { seg: 9 }); b.sph(r2 * 1.2, x, 2.42 + h, z, 'k', { seg: 8 }); }; spike(-.7, -2.05, 1.3, .045, CREAM); spike(-.36, -2.05, 1.0, .055, CREAM); spike(0, -2.05, 1.5, .04, CREAM); spike(-.7, -1.62, .9, .06, OCH); spike(.7, .3, .8, .055, CREAM); spike(-.7, .3, 1.1, .045, OCH); b.tube([[.4, 2.4, -1.6], [.1, 2.42, -1.2], [-.2, 2.4, -1.3], [-.1, 2.42, -.7]], .035, 'k', { seg: 6 }); whip(b, .8, 2.2, 1.24, 1.8);
    /* dish */
    b.part('radar', [0, 2.4, -.6]); b.cyl(.09, .6, 0, 2.66, -.6, 'm', { seg: 10 }); b.box(.26, .22, .3, 0, 2.98, -.62, 'd', { bevel: .03 });
    lat(b, [[.001, -.06], [.3, -.02], [.6, .1], [.86, .27], [.9, .28], [.9, .24], [.62, .05], [.3, -.07], [.001, -.12]], 0, 3.2, -.48, 0xc2bca8, { rx: -.62, seg: 26, crease: .6 }); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU, c = Math.cos(-.62), q = Math.sin(-.62), P = (R, d) => { const X = Math.cos(a) * R, Y = Math.sin(a) * R; return [X, 3.2 + Y * c - d * q, -.48 + Y * q + d * c]; }; bar(b, P(.1, -.03), P(.86, .285), .014, 'd', 4); if (i % 3 === 0) bar(b, P(.8, .28), [0, 3.2 + .62 * .581, -.48 + .62 * .814], .016, 'k', 5); } b.cyl(.075, .2, 0, 3.2 + .64 * .581, -.48 + .64 * .814, RED, { rx: HP - .62, seg: 10 });
    b.meta.mh = 4.0;
  },
});
Object.assign(TANK, {
  /* T-55: low round-domed relic under a welded lattice roof, log and drums behind, scrap plates down its flanks */
  t55b(b) {
    gear(b, { x: 1.18, tw: .52, wheels: [-1.95, -1.05, -.15, .75, 1.78], r: .44, zf: 2.56, zr: -2.66, yf: .72, yr: .7, rf: .28, rr: .3, drive: -1 });
    cvm(b, [[.9, .4, -2.8], [.9, .4, 1.9], [.9, .74, 2.62], [.9, 1.3, 1.62], [.9, 1.3, -2.7], [.9, .8, -2.95]], 'p', { bv: .04 }); b.sym(s => { b.box(.58, .05, 5.2, s * 1.2, 1.1, -.05, 'p', { bevel: .012 }); cv(b, [[s * .92, 1.1, 2.55], [s * 1.48, 1.1, 2.55], [s * .92, 1.06, 2.55], [s * 1.48, 1.06, 2.55], [s * .92, .82, 2.94], [s * 1.48, .82, 2.94], [s * .92, .8, 2.9], [s * 1.48, .8, 2.9]], 'd', { bv: .008 }); });
    /* hull front plates, splash board, lamps, driver */
    cvm(b, [[.8, .84, 2.6], [.8, .92, 2.64], [.76, 1.26, 1.86], [.76, 1.2, 1.8]], RST, { bv: .015 }); b.box(1.5, .14, .05, 0, 1.24, 2.06, 'd', { rx: -.4 }); hatch(b, -.44, 1.29, 1.2, .26); b.sym(s => { lat(b, [[.1, 0], [.13, .03], [.13, .1], [.1, .11]], s * .66, 1.2, 2.28, 'd', { seg: 12 }); b.cyl(.095, .03, s * .66, 1.2, 2.37, LAMP, { rx: HP, seg: 12 }); eye(b, s * .5, .66, 2.76); tail(b, s * .78, 1.12, -2.92); });
    /* fender load: fuel cells, tool box, scrap skirts hung at angles */
    b.sym(s => { crate(b, .46, .3, .84, s * 1.22, 1.28, 1.15, s > 0 ? OLV : RST); b.box(.46, .28, .9, s * 1.22, 1.27, .1, s > 0 ? 'p' : 'd', { bevel: .05 }); crate(b, .46, .3, .8, s * 1.22, 1.28, -.9, s > 0 ? RST : OLV); patchPlate(b, s, 1.52, .86, 1.9, .62, .96, s > 0 ? RST : PL, .06); patchPlate(b, s, 1.54, .84, .85, .66, 1.02, s > 0 ? PL : 'p', -.04); patchPlate(b, s, 1.52, .86, -.25, .62, 1.04, s > 0 ? 'p' : RST, .05); patchPlate(b, s, 1.54, .85, -1.36, .6, 1.02, s > 0 ? RST : PL, 0); });
    grille(b, 1.5, .6, 0, 1.31, -1.9, 6); b.box(1.5, .05, .5, 0, 1.32, -1.2, P2, { bevel: .012 }); for (const s of [1, -1]) { lat(b, [[.001, -.55], [.24, -.55], [.27, -.5], [.27, -.18], [.285, -.16], [.27, -.14], [.27, .14], [.285, .16], [.27, .18], [.27, .5], [.24, .55], [.001, .55]], s * .6, 1.36, -3.0, s > 0 ? BLU : RST, { axis: 'x', seg: 16 }); } b.cyl(.13, 2.6, 0, .98, -3.06, 0x6a4a2a, { rz: HP, seg: 9, rough: 1 });
    b.part('turret', [0, 1.3, .05]);
    lat(b, [[.001, 0], [1.08, 0], [1.14, .08], [1.12, .24], [1.0, .5], [.78, .7], [.44, .82], [.001, .86]], 0, 1.32, 0, 'p', { axis: 'y', seg: 30, crease: 1.2, }); hatch(b, .38, 2.12, -.18, .28); cupola(b, -.4, 2.06, -.16, .3, .16, 6); b.tube([[-1.06, 1.62, -.5], [-1.16, 1.72, .1], [-.92, 1.76, .62]], .024, 'k', { seg: 5 }); lump(b, 1.3, .4, .42, 0, 1.68, -1.2, CANVAS); b.sym(s => jerry(b, s * .92, 1.42, -.92, s > 0 ? RED : OLV, { ry: s * -.5 })); mg(b, .42, 2.52, .1, { len: 1.0, r: .026 });
    /* lattice canopy on four posts, tarpaulin and team panel tied over it */
    const Y = 2.95; b.sym(s => { bar(b, [s * .86, 1.86, .4], [s * 1.2, Y, .95], .035, 'd', 6); bar(b, [s * .86, 1.86, -.6], [s * 1.2, Y, -1.4], .035, 'd', 6); }); rail(b, [[-1.28, Y, 1.1], [1.28, Y, 1.1], [1.28, Y, -1.55], [-1.28, Y, -1.55], [-1.28, Y, 1.1]], .042, 'd', 6); for (let i = 1; i < 8; i++) b.box(.045, .03, 2.65, -1.28 + i * .32, Y, -.22, PL); for (let i = 1; i < 7; i++) b.box(2.56, .03, .04, 0, Y + .03, 1.1 - i * .38, PL); b.box(1.24, .045, 1.1, -.6, Y + .06, -.92, 't', { bevel: .015, rz: .01 }); b.box(.94, .045, .9, .74, Y + .06, .56, RST, { bevel: .015, ry: .06 }); b.sym(s => { for (let i = 0; i < 6; i++) bar(b, [s * 1.28, Y, .9 - i * .45], [s * 1.36, Y - .46, .9 - i * .45], .014, 'd', 4); }); whip(b, -.8, 2.0, -.6, 1.9);
    b.part('barrel', [0, 1.66, .9], 'turret'); b.box(.44, .4, .4, 0, 1.66, 1.02, P2, { bevel: .08 }); lat(b, [[.17, 0], [.13, .1], [.1, .5], [.085, 2.5], [.135, 2.54], [.14, 2.95], [.09, 3.0], [.09, 3.12], [.055, 3.12]], 0, 1.66, 1.1, 'p', { seg: 16, crease: .5 }); b.box(.25, .03, .5, 0, 1.79, 1.9, RST); b.cyl(.055, .02, 0, 1.66, 4.21, HOLE, { rx: HP, seg: 10 }); lat(b, [[.142, 1.0], [.15, 1.0], [.15, 1.3], [.142, 1.3]], 0, 1.66, 1.1, 't', { seg: 16 });
    b.meta.muzzle = [0, 1.66, 4.25]; b.meta.recoil = .3; b.meta.mh = 3.5;
  },
});
/* long-nosed six-wheel lorry front shared by the rocket trucks */
function lorry(b, zr, axles, C, D) {
  frame(b, zr, 2.9, axles, 1.02, .56, .42, { fy: .98, rim: RST });
  cvm(b, [[.62, 1.04, 1.5], [.62, 1.04, 3.05], [.56, 1.5, 3.02], [.62, 1.66, 1.5], [.5, 1.6, 2.98], [.5, 1.76, 1.5]], C, { bv: .05 }); b.sym(s => { cv(b, [[s * .56, 1.2, 3.1], [s * 1.24, 1.2, 3.0], [s * .56, 1.32, 2.7], [s * 1.24, 1.32, 2.7], [s * .56, 1.32, 1.7], [s * 1.24, 1.32, 1.7], [s * .56, 1.02, 3.12], [s * 1.24, 1.02, 3.04], [s * .56, 1.2, 1.7], [s * 1.24, 1.2, 1.7]], s > 0 ? C : RST, { bv: .03 }); lat(b, [[.12, 0], [.15, .03], [.15, .1], [.12, .11]], s * .86, 1.34, 3.0, 'd', { seg: 14 }); b.cyl(.115, .03, s * .86, 1.34, 3.1, LAMP, { rx: HP, seg: 14 }); });
  b.box(.92, .5, .05, 0, 1.26, 3.06, HOLE); for (let i = 0; i < 6; i++) b.box(.04, .5, .05, -.38 + i * .152, 1.26, 3.09, C); b.box(2.4, .24, .16, 0, .88, 3.16, PL, { bevel: .03 }); b.box(.8, .03, 1.0, 0, 1.715, 2.24, 't', { rx: .1, bevel: .012 });
  cvm(b, [[1.12, 1.06, .42], [1.12, 1.06, 1.66], [1.12, 1.74, .42], [1.12, 1.74, 1.66], [.98, 2.5, .48], [.98, 2.5, 1.34]], C, { bv: .05 }); pane(b, [[-1.12, 1.74, 1.66], [1.12, 1.74, 1.66], [.98, 2.5, 1.34], [-.98, 2.5, 1.34]], .06, .48, .08, .86); pane(b, [[-1.12, 1.74, 1.66], [1.12, 1.74, 1.66], [.98, 2.5, 1.34], [-.98, 2.5, 1.34]], .52, .94, .08, .86); pane2(b, [[1.12, 1.74, 1.66], [1.12, 1.74, .42], [.98, 2.5, .48], [.98, 2.5, 1.34]], .12, .82, .08, .82); b.box(.03, .64, 1.0, 1.135, 1.38, 1.06, D, { bevel: .01 }); b.box(.03, .64, 1.0, -1.135, 1.38, 1.06, P2, { bevel: .01 }); b.box(1.3, .04, .6, .1, 2.52, .9, RST, { bevel: .012 });
  b.sym(s => { b.box(.5, .05, .8, s * 1.1, .72, 1.1, 'k'); rail(b, [[s * 1.02, 2.2, 1.5], [s * 1.34, 2.3, 1.62], [s * 1.34, 1.9, 1.62]], .02, 'k'); b.box(.05, .42, .2, s * 1.35, 2.06, 1.62, 'k', { bevel: .012 }); tail(b, s * .95, .98, zr - .04); b.box(.46, .4, .03, s * 1.02, .66, zr + .1, 'k'); }); whip(b, -.9, 2.5, .6, 1.6);
}
Object.assign(TRUCK, {
  /* Grad: forty welded tubes the width of the lorry, reared up behind a plated cab */
  grad2(b) {
    lorry(b, -3.2, [-2.45, -1.2, 2.3], 'p', BLU);
    b.box(2.3, .1, 3.4, 0, 1.14, -1.5, 'd', { bevel: .02 }); for (let i = 0; i < 7; i++) b.box(.3, .03, 3.3, -.96 + i * .32, 1.2, -1.5, i % 3 ? CRATE : TAN, { rough: 1 }); b.box(2.2, 1.2, .06, 0, 1.8, .2, PL, { bevel: .015 }); b.box(.9, .5, .05, -.5, 1.9, .16, RST, { bevel: .012 }); b.sym(s => { crate(b, .36, .3, 1.0, s * 1.02, 1.36, -.55, s > 0 ? OLV : CRATE); jerry(b, s * 1.1, 1.18, -2.95, s > 0 ? RED : OLV); });
    b.part('turret', [0, 1.2, -1.75]);
    lat(b, [[.001, 0], [.8, 0], [.8, .12], [.66, .2], [.001, .2]], 0, 1.2, -1.75, 'd', { axis: 'y', seg: 22 }); cv2(b, [[.66, 1.38, -1.2], [.8, 1.38, -1.2], [.66, 1.38, -2.6], [.8, 1.38, -2.6], [.66, 2.1, -2.1], [.8, 2.1, -2.1], [.66, 2.1, -2.5], [.8, 2.1, -2.5]], 'p', { bv: .025 }); b.box(1.4, .14, 1.3, 0, 1.44, -1.9, 'd', { bevel: .03 });
    b.part('barrel', [0, 1.95, -2.35], 'turret');
    const up = lean(b, -.62, 1.95, -2.35, () => {
      const z0 = -3.1, z1 = .15, L = z1 - z0; b.box(2.42, .08, L * .8, 0, 1.76, (z0 + z1) / 2 - .1, 'd', { bevel: .015 });
      for (let j = 0; j < 4; j++) for (let i = 0; i < 10; i++) { const x = -1.08 + i * .24, y = 1.92 + j * .24, k = (i * 7 + j * 3) % 9; b.cyl(.108, L, x, y, (z0 + z1) / 2, k === 0 ? RST : k === 4 ? PL : 'p', { rx: HP, seg: 10 }); b.cyl(.088, .02, x, y, z1 + .006, HOLE, { rx: HP, seg: 10 }); if (k !== 2) b.sph(.066, x, y, z1 - .0, OCH, { seg: 7 }); b.cyl(.088, .02, x, y, z0 - .006, HOLE, { rx: HP, seg: 8 }); }
      for (const z of [z0 + .35, -1.5, z1 - .3]) { for (const y of [1.77, 2.79]) b.box(2.5, .06, .14, 0, y, z, 'd', { bevel: .015 }); b.sym(s => b.box(.06, 1.08, .14, s * 1.23, 2.28, z, 'd', { bevel: .015 })); } b.box(1.9, .04, .9, 0, 2.84, -.95, 't', { bevel: .012 }); b.sym(s => b.box(.04, .8, 1.0, s * 1.27, 2.28, -.7, s > 0 ? RST : PL, { bevel: .012 }));
    }); b.sym(s => bar(b, [s * .4, 1.5, -1.4], [s * .4, 1.98, -1.3], .06, CHROME, 8)); b.meta.muzzle = up([.4, 2.3, .2]); b.meta.muzzle2 = up([-.4, 2.3, .2]); b.meta.recoil = 0; b.meta.mh = 3.9;
  },
  /* Scud: patched-up eight-wheel transporter with the whole missile, striped nose and all, tilted over its cabs */
  scud2(b) {
    frame(b, -4.35, 4.2, [-3.1, -1.6, 1.5, 3.0], 1.2, .66, .5, { fy: 1.0, rim: RST });
    cvm(b, [[1.46, 1.14, -4.3], [1.46, 1.14, 4.3], [1.46, 1.5, -4.3], [1.46, 1.5, 4.25]], 'p', { bv: .05 }); b.box(2.96, .26, .16, 0, 1.06, 4.38, PL, { bevel: .03 });
    /* split cabs either side of the nose, unequal paint */
    for (const s of [1, -1]) { const C = s > 0 ? 'p' : 0x6d6a58, q = l => l.map(([x, y, z]) => [s * x, y, z]); cv(b, q([[.48, 1.46, 2.5], [1.46, 1.46, 2.5], [.48, 1.46, 4.3], [1.46, 1.46, 4.3], [.48, 1.92, 4.24], [1.46, 1.92, 4.24], [.5, 2.62, 2.56], [1.36, 2.62, 2.56], [.5, 2.62, 3.86], [1.36, 2.62, 3.86]]), C, { bv: .05 }); pane(b, q([[.48, 1.92, 4.24], [1.46, 1.92, 4.24], [1.36, 2.62, 3.86], [.5, 2.62, 3.86]]), .08, .92, .06, .86); pane(b, q([[1.46, 1.92, 4.24], [1.46, 1.92, 2.5], [1.36, 2.62, 2.56], [1.36, 2.62, 3.86]]), .1, .5, .08, .84); b.box(.03, .6, .9, s * 1.475, 1.66, 3.3, s > 0 ? BLU : RST, { bevel: .01 }); hatch(b, s * .94, 2.62, 3.2, .24); b.sym(k => { lat(b, [[.09, 0], [.12, .03], [.12, .08], [.09, .09]], s * .97 + k * .24, 1.66, 4.27, 'd', { seg: 12 }); b.cyl(.088, .03, s * .97 + k * .24, 1.66, 4.35, LAMP, { rx: HP, seg: 12 }); }); b.box(.62, .035, .44, s * .94, 2.635, 2.78, 't', { bevel: .01 }); }
    /* side lockers, walkway, rear jacks */
    b.sym(s => { for (let i = 0; i < 4; i++) { const z = 1.8 - i * 1.34, h = [.62, .8, .5, .7][i]; b.box(.5, h, 1.26, s * 1.18, 1.5 + h / 2, z, [['p', RST, PL, 'p'], [PL, 'p', 'p', RST]][s > 0 ? 0 : 1][i], { bevel: .04 }); b.box(.03, h * .7, .5, s * 1.44, 1.5 + h / 2, z, 'd', { bevel: .01 }); } b.cyl(.09, .8, s * 1.24, .96, -4.42, CHROME, { seg: 9 }); b.cyl(.24, .07, s * 1.24, .5, -4.42, 'm', { seg: 12 }); b.box(.34, .5, .34, s * 1.24, 1.5, -4.36, 'd', { bevel: .04 }); tail(b, s * .7, 1.3, -4.34); jerry(b, s * 1.2, 2.32 - .32, .46, s > 0 ? RED : OLV); });
    b.box(1.2, .1, 7.0, 0, 1.54, -.8, 'd', { bevel: .02 }); whip(b, 1.3, 2.6, 2.6, 1.8);
    b.part('turret', [0, 1.5, -3.8]);
    b.part('barrel', [0, 1.75, -3.8], 'turret');
    const up = lean(b, -.17, 1.75, -3.8, () => {
      /* cradle, clamps, missile: olive body, team band, white and red nose */
      b.sym(s => b.box(.12, .26, 6.2, s * .4, 1.78, -1.0, 'd', { bevel: .02 })); for (let i = 0; i < 8; i++) b.box(.8, .1, .12, 0, 1.76, -3.8 + i * .82, 'd'); for (const z of [-3.0, -.6, 1.4]) { b.torus(.52, .05, 0, 2.38, z, 'd', { seg: 22 }); b.box(.9, .3, .16, 0, 1.94, z, 'd', { bevel: .03 }); }
      const M = 0x5f6844; lat(b, [[.001, .1], [.32, .04], [.48, .14], [.48, 5.7]], 0, 2.38, -4.7, M, { seg: 26, crease: .5, rough: .6 }); lat(b, [[.48, 5.7], [.48, 6.2], [.44, 6.5]], 0, 2.38, -4.7, 0xc9c4b0, { seg: 26, crease: .8 }); lat(b, [[.44, 6.5], [.36, 6.95], [.24, 7.4], [.1, 7.8], [.001, 7.95]], 0, 2.38, -4.7, RED, { seg: 26, crease: 1.2 }); for (const [z, w, c] of [[-1.7, .5, 't'], [.3, .16, OCH], [.75, .05, 'k'], [-3.6, .05, 'k'], [-.9, .05, 'k']]) lat(b, [[.483, 0], [.492, .005], [.492, w - .005], [.483, w]], 0, 2.38, z, c, { seg: 26 });
      b.box(.1, .07, 4.9, 0, 2.88, -1.9, M); for (let k = 0; k < 4; k++) { const a = k * HP + PI / 4, c = Math.cos(a), q = Math.sin(a), f = (r, z, t) => [c * r - q * t, 2.38 + q * r + c * t, z]; cv(b, [-.025, .025].flatMap(t => [f(.44, -4.66, t), f(1.0, -4.66, t), f(1.0, -4.2, t), f(.44, -3.7, t)]), k % 2 ? M : RST, { bv: .01 }); }
      lat(b, [[.3, 0], [.4, -.2], [.36, -.2], [.26, 0]], 0, 2.38, -4.62, GUNM, { seg: 20 });
    }); b.meta.muzzle = up([0, 2.38, 3.2]); b.meta.recoil = 0; b.meta.mh = 4.0;
  },
});
Object.assign(DRONE, {
  /* FPV quad: X of pale arms, red motors, strapped battery on top, long RPG warhead below */
  fpv2(b) {
    const ARM = [0x33363a, 0, 0, .3, 0, .45], MOT = [0xc0321f, 0, 0, .6, 0, .35], WH = [0x5a6640, 0, 0, .1, 0, .6], BR = [0xb08a34, 0, 0, .7, 0, .35];
    cvm(b, [[.13, -.03, .5], [.2, -.03, .3], [.2, -.03, -.36], [.13, -.03, -.5], [.13, .02, .5], [.2, .02, .3], [.2, .02, -.36], [.13, .02, -.5]], ARM, { bv: .01 }); cvm(b, [[.12, .15, .42], [.17, .15, .26], [.17, .15, -.34], [.12, .15, -.42], [.12, .185, .42], [.17, .185, .26], [.17, .185, -.34], [.12, .185, -.42]], ARM, { bv: .008 }); b.sym(s => { for (const z of [-.3, 0, .3]) b.cyl(.02, .16, s * .13, .09, z, MOT, { seg: 7 }); }); b.box(.22, .08, .26, 0, .07, -.05, 0x2c5a3a);
    b.box(.28, .17, .62, 0, .275, -.06, 't', { bevel: .035 }); for (const z of [-.24, .1]) b.box(.3, .19, .06, 0, .275, z, 'k'); b.tube([[.06, .3, -.36], [.12, .2, -.5], [.05, .1, -.4]], .02, WIRE, { seg: 6 });
    b.box(.2, .2, .14, 0, .12, .5, 'k', { rx: -.45, bevel: .03 }); b.cyl(.065, .08, 0, .155, .57, GUNM, { rx: HP - .45, seg: 12 }); b.cyl(.05, .02, 0, .172, .61, SENS, { rx: HP - .45, seg: 12 }); b.tube([[.1, .18, -.4], [.13, .36, -.54], [.13, .56, -.58]], .018, 'k', { seg: 6 }); b.cyl(.05, .1, .13, .6, -.58, MOT, { seg: 10 });
    lat(b, [[.001, -.74], [.05, -.74], [.055, -.1], [.08, -.06], [.15, .2], [.165, .32], [.155, .38]], 0, -.2, .05, WH, { seg: 18, crease: .8 }); lat(b, [[.155, .38], [.12, .6], [.045, .96], [.035, 1.06], [.001, 1.07]], 0, -.2, .05, BR, { seg: 18, crease: .9 }); for (const a of [.78, -.78]) b.box(.34, .012, .18, 0, -.2, -.6, WH, { rz: a }); for (const z of [-.28, .24]) b.torus(.19, .016, 0, -.1, z, 0xe0dcc8, { seg: 14 });
    let i = 0; for (const [x, z] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
      b.part('body'); const X = x * .78, Z = z * .78; cv(b, [[.1, .1], [.1, -.02]].flatMap(([k]) => [-1, 1].flatMap(t => [[x * .1 + z * t * .05, -.035, z * .1 - x * t * .05], [x * .1 + z * t * .05, .025, z * .1 - x * t * .05], [X + z * t * .035, -.03, Z - x * t * .035], [X + z * t * .035, .02, Z - x * t * .035]])), ARM, { bv: .008 }); b.cyl(.05, .16, x * .5, .0, z * .5, z > 0 ? 't' : 0xb8ae92, { rz: HP, ry: Math.atan2(-z, x), seg: 10 });
      lat(b, [[.001, 0], [.09, 0], [.09, .03], [.07, .04], [.105, .055], [.105, .14], [.07, .17], [.001, .17]], X, .02, Z, MOT, { axis: 'y', seg: 14, crease: .7 }); b.cyl(.02, .2, X, -.12, Z, 'k', { seg: 6 });
      b.part('rot' + i, [X, .2, Z]); b.cyl(.035, .07, X, .21, Z, CHROME, { seg: 8 });
      for (let k = 0; k < 3; k++) b.loft([[.06, .5, .2, .6], [.3, 1.1, .1, .42], [.75, 1.1, .08, .25], [1, .5, .08, .16]].map(([r, c, t, tw]) => ({ at: r * .46, pts: naca(-c * .06 * (i & 1 ? -1 : 1), c * .15, t, 0, i & 1 ? -1 : 1, tw * (i & 1 ? 1 : -1)) })), X, .21, Z, [0x8c8f8a, 0, 0, .2, 0, .4], { axis: 'x', ry: k * TAU / 3, crease: 1.1 });
      i++;
    }
    b.meta.mh = .8;
  },
  /* Shahed: thick delta with upright tip fins, patched in scrap colours, wooden propeller */
  shahed2(b) {
    const C = [0xbdb69e, 0, 0, .1, 0, .6], C2 = [0x8d8872, 0, 0, .1, 0, .65], R = [0x8a4a2a, 0, 0, .1, 0, .85], G = [0x5c6b66, 0, 0, .1, 0, .7], Y = .08;
    const fz = spl([[2.1, .04], [2.0, .24], [1.76, .44], [1.4, .58], [.85, .68], [0, .7], [-.95, .66], [-1.4, .54], [-1.58, .42]]), sh = q => q.map(([z, d]) => fus(z, d, Y - d / 2, Y + d / 2, 2.1, 0, 22)); b.loft(sh(fz.filter(q => q[0] >= 1.75)), 0, 0, 0, R, { crease: 1.1 }); b.loft(sh(fz.filter(q => q[0] <= 1.77 && q[0] >= .84)), 0, 0, 0, C, { crease: 1.1 }); b.loft(sh(fz.filter(q => q[0] <= .86)), 0, 0, 0, G, { crease: 1.1 });
    for (const [z, w, c] of [[.92, .1, 'k'], [.2, .42, 't'], [-.98, .05, 'k']]) b.loft([z, z - w].map(Z => { let k = 0; while (k < fz.length - 2 && fz[k + 1][0] > Z) k++; const t = (Z - fz[k][0]) / (fz[k + 1][0] - fz[k][0]), d = fz[k][1] + (fz[k + 1][1] - fz[k][1]) * t + .024; return fus(Z, d, Y - d / 2, Y + d / 2, 2.1, 0, 22); }), 0, 0, 0, c, { crease: 1.1 });
    const D = x => { const a = Math.abs(x), z = a < .56 ? 1.24 - a * 1.0 : .68 - (a - .56) * 1.36; return { x, y: Y - .03, z, c: z + 1.42, t: .1 - Math.min(a, .8) * .045 }; };
    foil(b, [-1.62, -.56, -.3, 0, .3, .56, 1.62].map(D), C, { r: [0, .85] }); foil(b, [-.42, 0, .42].map(D), C, { r: [.85, 1] });
    b.sym(s => {
      foil(b, [D(s * .46), D(s * 1.5)], C2, { r: [.862, 1] }); foil(b, [D(s * 1.24), D(s * 1.63)].map(q => ({ ...q, t: q.t + .018 })), 't', { r: [0, .85] }); foil(b, [D(s * .62), D(s * 1.02)].map(q => ({ ...q, t: q.t + .012 })), s > 0 ? R : G, { r: [.3, .74] }); foil(b, [D(s * .9), D(s * 1.2)].map(q => ({ ...q, t: q.t + .012 })), s > 0 ? C2 : R, { r: [.08, .26] });
      fin(b, [{ y: -.42, x: s * 1.64, z: -.95, c: .46, t: .08 }, { y: Y, x: s * 1.64, z: -.6, c: .92, t: .08 }, { y: .46, x: s * 1.64, z: -.95, c: .54, t: .08 }, { y: .64, x: s * 1.64, z: -1.08, c: .4, t: .08 }], s > 0 ? C : R);
      b.box(.22, .17, .24, s * .27, Y, -1.56, GUNM, { bevel: .02 }); for (let i = 0; i < 4; i++) b.box(.24, .19, .016, s * .28, Y, -1.64 + i * .055, 'k'); b.cyl(.035, .3, s * .3, Y - .16, -1.64, RST, { rx: .6, seg: 8 });
    });
    b.cyl(.14, .24, 0, Y, -1.64, 'm', { rx: HP, seg: 12 }); b.cyl(.01, .28, 0, Y, 2.2, 'm', { rx: HP, seg: 5 }); for (const x of [-.1, .1]) for (const z of [.55, .32]) b.cyl(.055, .03, x, Y + .345, z, C2, { seg: 10 }); b.box(.024, .12, .2, 0, Y + .39, -.62, 'k'); b.box(.3, .03, .26, .02, Y + .345, -.5, R, { bevel: .008, ry: .2 });
    prop(b, 0, Y, -1.8, .56, 2, .15, [0x8a6236, 0, 0, .1, 0, .5]); lat(b, [[.08, .05], [.08, -.04], [.04, -.11], [.001, -.12]], 0, Y, -1.8, 'm', { seg: 10 });
    b.meta.mh = .9;
  },
});
