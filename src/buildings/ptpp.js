import { surf } from '../kit.js';
import { HP, PI } from '../util.js';
import { lamp, lattice, xfmr } from '../models_bld.js';
import { S2, rod } from '../units/east_kit.js';
import { hi, raw } from './eastkit.js';
import { bays, holes, seq } from './ndmc.js';

/* Pyongyang thermal power complex, cut to two short boiler houses. Plan and heights from Maxar pictures of 2019 and 2020 and
   from the chimney rings in an AP photo: chimney 1, boiler houses .4 of its height, foot 1/11 of it, rings every quarter.
   Generator hall and switchyard to the front (+z), flues and chimneys at the back, y = 0 is the yard */
const SOOT = 0x67635b, SOOT2 = 0x524f49, FLAT = 0x74716a, DUCT = 0x5a564f, STACK = 0xb3b1aa, STACK2 = 0x95938d, PLAS = 0xb9b09c, ROOFR = 0xc4504a, YARD = 0x5e564b;
surf([SOOT, SOOT2, FLAT, STACK, STACK2, YARD], 'concrete'); surf([DUCT], 'steel'); surf([PLAS], 'plaster'); surf([ROOFR], 'corrugated');
const COAL = [0x121214, 0, 0, 0, 0, .7], INS = [0x7a4630, 0, 0, 0, 0, .4], WIRE = 'm', SMK = [0x1a1a1a, 0, 0, 0, 0, .9];
const box = (b, w, h, d, x, y, z, c, o) => b.box(w, h, d, x, y, z, c, { bevel: 0, ...o });
const H = 5.7;

/* concrete chimney with four walkways, the lip blackened */
function chimney(b) {
  const r = t => .255 - .085 * t; b.lathe([[.34, 0], [.34, .14], [r(0), .2], [r(.5), H * .5], [r(1), H], [r(1) - .04, H], [r(1) - .05, H - .3]], 0, 0, 0, STACK, { axis: 'y', seg: 18, crease: .5 }); b.lathe([[r(.975) + .006, H * .975], [r(1) + .006, H + .005]], 0, 0, 0, SMK, { axis: 'y', seg: 18 }); b.cyl(r(1) - .04, .02, 0, H - .2, 0, 'k', { seg: 14 });
  for (const t of [.94, .685, .43]) { const q = r(t); b.lathe([[q, t * H], [q + .09, t * H], [q + .09, t * H + .025], [q, t * H + .025]], 0, 0, 0, STACK2, { axis: 'y', seg: 16 }); for (const y of [.07, .14]) b.torus(q + .085, .008, 0, t * H + y, 0, 'm', { rx: HP, seg: 16 }); }
  rod(b, [r(0) + .03, .3, 0], [r(1) + .03, H - .1, 0], .035, .02, 'm');
}
/* boiler house w long: panel walls, strip windows on the ends, roof monitors, rows of flues down the back */
function boiler(b, w) {
  const d = 1.34, h = H * .4; box(b, w, h, d, 0, h / 2, 0, SOOT); box(b, w + .06, .1, d + .06, 0, h + .01, 0, SOOT2); box(b, w - .06, .05, d - .06, 0, h + .05, 0, FLAT);
  S2(s => b.at(s * w / 2, 0, 0, s * HP, () => { bays(b, -.5, -.02, .35, h - .3, 2, 6, SOOT, { pier: .4, sill: .5 }); holes(b, seq(5, i => [.32, .5 + i * .35, .2, .16])); }));
  b.at(0, 0, d / 2, 0, () => bays(b, -w / 2 + .12, w / 2 - .12, 1.78, h - .14, 11, 1, SOOT, { pier: .4, sill: .3 }));
  hi(b, 0, h + .07, 0, 0, () => { for (const x of [-w * .27, w * .2]) { b.box(w * .36, .16, .46, x, .08, -.06, SOOT2, { bevel: .02 }); box(b, w * .34, .03, .4, x, .17, -.06, FLAT); } for (const [x, z] of [[-w * .02, .4], [w * .43, -.3]]) b.cyl(.06, .22, x, .1, z, 'm', { seg: 7 }); });
  /* back wall: two tiers of bent flues, a pipe bridge, then the dust chambers */
  b.at(0, 0, -d / 2, PI, () => {
    box(b, w - .1, .08, .2, 0, 1.28, .1, DUCT); box(b, w - .1, .06, .14, 0, .74, .16, DUCT);
    for (const g of [-1, 0, 1]) for (let i = 0; i < 5; i++) { const x = g * w * .315 + (i - 2) * .17; rod(b, [x, 1.86, .02], [x, 1.72, .22], .1, .1, DUCT); rod(b, [x, 1.74, .2], [x, 1.32, .3], .1, .1, DUCT); rod(b, [x, 1.24, .24], [x, .76, .62], .1, .1, DUCT); }
    for (const g of [-1, 0, 1]) { b.box(w * .27, .62, .56, g * w * .315, .31, .8, SOOT2, { bevel: .02 }); for (let i = 0; i < 4; i++) b.box(.11, .2, .24, g * w * .315 + (i - 1.5) * .2, .7, .86, FLAT, { bevel: 0 }); }
    box(b, w, .34, .26, 0, .17, 1.36, SOOT2); box(b, w, .04, .3, 0, .36, 1.36, FLAT);
  });
}

export function ptpp(b) {
  box(b, 7.76, .04, 7.76, 0, .02, 0, YARD);
  /* generator hall: tall windows, low pitched roof, one half red and the other in the owner's colour */
  const zg = 1.87, W = 7.5, D = 1.75, h = 1.34, rise = .17;
  b.at(0, 0, zg, 0, () => {
    box(b, W, h, D, 0, h / 2, 0, PLAS); box(b, W + .04, .2, D + .04, 0, .1, 0, SOOT2); b.ext([[-D / 2, h], [D / 2, h], [0, h + rise]], W, 0, 0, 0, PLAS, { bevel: 0 });
    b.at(0, 0, D / 2, 0, () => { bays(b, -W / 2 + .14, W / 2 - .14, .38, 1.14, 22, 2, PLAS, { pier: .36, sill: .16 }); }); S2(s => b.at(s * W / 2, 0, 0, s * HP, () => bays(b, -.7, .7, .38, 1.14, 4, 2, PLAS, { pier: .36, sill: .16 })));
    const a = Math.atan2(rise, D / 2), L = Math.hypot(rise, D / 2) + .1; S2(s => { for (const [x, c] of [[-W / 4, 't'], [W / 4, ROOFR]]) { b.box(W / 2 + .05, .05, L, x + Math.sign(x) * .02, h + rise / 2 + .035, s * D / 4 + s * .03, c, { rx: s * a, bevel: 0 }); for (let i = 0; i < 9; i++) b.box(.03, .03, L, x + (i - 4) * W / 18, h + rise / 2 + .07, s * D / 4 + s * .03, c, { rx: s * a, bevel: 0 }); } });
    box(b, W + .1, .05, .12, 0, h + rise + .06, 0, SOOT2); for (const x of [-2.9, -1.1, .8, 2.6]) hi(b, x, h + rise + .06, 0, 0, () => b.cyl(.09, .16, 0, .08, 0, 'm', { seg: 8 }));
  });
  /* deaerator bay between hall and boilers, its roof crowded with tanks and pipes */
  b.at(0, 0, .43, 0, () => { box(b, W, 1.7, 1.16, 0, .85, 0, SOOT); box(b, W, .05, 1.14, 0, 1.72, 0, FLAT); b.at(0, 0, .58, 0, () => holes(b, seq(18, i => [(i - 8.5) * .41, 1.58, .2, .12])));
    hi(b, 0, 1.75, 0, 0, () => { for (let i = 0; i < 8; i++) b.cyl(.13, .56, -3.2 + i * .9, .17, .2 - (i % 3) * .06, i % 3 ? 'm' : STACK2, { rz: HP, seg: 8 }); for (const z of [-.12, -.26]) b.cyl(.04, W - .4, 0, .1, z, DUCT, { rz: HP, seg: 6 }); for (let i = 0; i < 10; i++) rod(b, [-3.4 + i * .74, 0, -.05], [-3.4 + i * .74, .36, -.05], .025, .025, 'm'); }); });
  /* two boiler houses with a gap, a chimney behind each */
  S2(s => b.at(s * 2.08, 0, -.82, 0, () => boiler(b, 3.34))); box(b, .84, 1.1, .9, 0, .55, -.62, SOOT2); box(b, .84, .04, .9, 0, 1.12, -.62, FLAT);
  for (const x of [-2.5, 1.75]) { b.at(x, 0, -3.5, 0, () => chimney(b)); b.box(.36, .34, .5, x, .26, -3.02, SOOT2, { bevel: .02 }); }
  /* coal: transfer tower and an inclined gallery up to the bunkers, heaps along the back */
  b.at(-3.42, 0, -3.35, 0, () => { b.box(.6, 1.05, .6, 0, .52, 0, SOOT, { bevel: .02 }); box(b, .66, .05, .66, 0, 1.07, 0, FLAT); }); rod(b, [-3.6, .84, -3.05], [-3.6, 2.42, -.75], .28, .26, FLAT); for (const [z, y] of [[-2.5, 1.05], [-1.8, 1.5]]) S2(s => rod(b, [-3.6 + s * .1, 0, z], [-3.6 + s * .1, y, z], .05, .05, 'm')); b.box(.42, .4, .5, -3.6, 2.5, -.6, SOOT2, { bevel: .02 });
  for (const [x, z, r, y, a] of [[-.55, -3.35, .5, .3, 0], [.3, -3.4, .58, .36, 1], [3.2, -3.35, .5, .32, 2]]) { const q = seq(11, i => { const t = i / 11 * PI * 2, k = r * (1 + .13 * Math.sin(i * 2.3 + a * 5)); return [Math.cos(t) * k, Math.sin(t) * k * .8]; }); b.loft([[0, 1], [y * .55, .62], [y * .9, .26], [y, .04]].map(([at, k]) => ({ at, pts: q.map(p => [p[0] * k, p[1] * k]) })), x, .03, z, COAL, { axis: 'y', crease: .6 }); }
  /* control house with its red roof, linked to the hall */
  b.at(2.55, 0, 3.32, 0, () => { box(b, 1.5, .92, .82, 0, .46, 0, PLAS); b.at(0, 0, .41, 0, () => { holes(b, [...seq(6, i => [(i - 2.5) * .23, .66, .13, .2]), ...seq(6, i => [(i - 2.5) * .23, .3, .13, .2])]); }); b.at(-.75, 0, 0, -HP, () => holes(b, seq(3, i => [(i - 1) * .24, .66, .12, .2]))); S2(s => b.box(1.62, .05, .5, 0, 1.0, s * .22, ROOFR, { rx: s * .3, bevel: 0 })); b.at(0, 0, 0, HP, () => b.ext([[-.41, .92], [.41, .92], [0, 1.04]], 1.5, 0, 0, 0, PLAS, { ry: HP, bevel: 0 })); });
  /* transformers along the hall, two gantries of the switchyard */
  for (let i = 0; i < 3; i++) hi(b, -3.3 + i * .92, .04, 3.0, 0, () => { const n = b.parts.get('body').length; xfmr(b); shrink(b, n, .4, -3.3 + i * .92, .04, 3.0); });
  for (const z of [3.68]) { for (const x of [-3.75, -2.35, -.95]) b.at(x, .04, z, 0, () => lattice(b, 1.3, .16, .08, 4, 'm')); rod(b, [-3.75, 1.34, z], [-.95, 1.34, z], .05, .07, 'm'); for (let i = 0; i < 6; i++) { const x = -3.5 + i * .46; b.cyl(.035, .2, x, 1.22, z, INS, { seg: 6 }); rod(b, [x, 1.12, z], [x, .78, 3.0], .014, .014, WIRE); } }
  for (const x of [1.35, 3.62]) { b.cyl(.022, 1.2, x, .6, 3.75, 'm', { seg: 5 }); b.box(.2, .05, .1, x, 1.2, 3.72, lamp(0xfff0c8), { bevel: 0 }); }
  b.meta.h = H; b.meta.smoke = [[-2.5, H + .2, -3.5], [1.75, H + .2, -3.5]];
}
/* scales what was drawn since part n of the body about a point */
const shrink = (b, n, k, x, y, z) => { for (const g of b.parts.get('body').slice(n)) { g.translate(-x, -y, -z); g.scale(k, k, k); g.translate(x, y, z); } };
