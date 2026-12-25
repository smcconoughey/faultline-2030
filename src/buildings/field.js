/* field works any side can build, and the neutral objectives everyone fights over */
import { lowtripod, mag, belt, ammoCan } from './crewguns.js';
import { stand } from './launchers.js';
import { concertina, sack } from './fieldworks.js';
import {
  G, P, LIT, lamp, CONC2, RED, WOOD, OD,
  rod, bar, rb, mdoor, ac, ladder, whip, dish, bagWall, bagRing, crewGunner, drum, flag, light, xfmr,
} from '../models_bld.js';
import { WF, FLAT, rect, mast, wrail } from './parts.js';
import { surf } from '../kit.js';
import { crew, held, mast as flagmast } from '../units/flags.js';
import { HP, PI, TAU } from '../util.js';

const ZN = 0x9ea6a8, STL = 0xc3c8c9, TNK = 0xece9df, GRV = 0x9a917d, OCH = 0xdba52c, IRON = 0x4b5257, REDP = 0xb23b26, BLK = 0xb7b2a4, BLK2 = 0x8d897c, SOIL = 0x86704e, YELM = 0xd2b03a;
surf(GRV, 'tarmac'); surf([BLK, BLK2], 'concrete'); surf(SOIL, 'plaster');

/* ---------- field works ---------- */
function mine(b) {
  /* M15 to its data sheet: 13.25 in across, 4.91 in high, pressure plate 7.7 in, arming plug 3.5 in; k is units to the inch */
  const k = .0669, y = G + .01, C = (r, q) => [r * k, q * k], MO = [OD, 0, 0, .25, 0, .55]; b.sph(.74, 0, G - .06, 0, SOIL, { half: 1, sy: .15, seg: 14, rough: 1 }); b.lathe([C(.01, 0), C(6.62, 0), C(6.62, .16), C(6.45, .22), C(6.45, 3.1), C(6.25, 3.55), C(5.8, 3.85), C(4.2, 3.9), C(4.2, 3.76), C(3.95, 3.76), C(3.95, 4.45), C(3.7, 4.68), C(1.9, 4.7), C(1.9, 4.62), C(1.75, 4.62), C(1.75, 4.91), C(.01, 4.91)], 0, y, 0, MO, { axis: 'y', seg: 30, crease: .55 });
  b.box(3.0 * k, .5 * k, .55 * k, 0, y + 5.05 * k, 0, 'd', { ry: .5, bevel: .006 }); b.cyl(.62 * k, .2 * k, 6.5 * k * Math.sin(.6), y + 1.9 * k, 6.5 * k * Math.cos(.6), 'd', { ry: .6, rx: HP, seg: 10 }); b.box(1.6 * k, .02, 1.0 * k, 0, y + 4.72 * k, 2.8 * k, 't', FLAT); for (let i = 0; i < 5; i++) b.box(.5 * k, .55 * k, .01, 6.47 * k * Math.sin(-.5 + i * .11), y + 2.2 * k, 6.47 * k * Math.cos(-.5 + i * .11), YELM, { ry: -.5 + i * .11, bevel: 0 });
  b.tube([[-5.2 * k, y + .1 * k, 1.4 * k], [-7.6 * k, y + .5 * k, 1.2 * k], [-7.9 * k, y + .5 * k, -1.2 * k], [-5.2 * k, y + .1 * k, -1.4 * k]], .014, 'm', { seg: 5 });
  b.meta.h = .4;
}
function sandbag(b) {
  /* curved breastwork, five courses two bags thick, a firing notch at each end of the crest */
  const R = 3.0, n = 9; for (let r = 0; r < 5; r++) for (const d of r < 3 ? [0, .3] : [.06]) for (let i = 0; i < n - r % 2; i++) { const a = (i + .5 + (r % 2) * .5 - n / 2) * .162; if (r === 4 && (i === 1 || i === n - 3)) continue; sack(b, Math.sin(a) * (R - d), G + r * .135, Math.cos(a) * (R - d) - 2.45, a, r * 11 + i); }
  b.at(0, G + .74, R - 2.5, 0, () => { b.box(.9, .02, .5, 0, 0, -.02, 't', { bevel: 0 }); b.box(.9, .34, .02, 0, -.17, .235, 't', { bevel: 0 }); }); b.meta.h = .9;
}
function wire(b) {
  stand(b, G, 1, 0, concertina, { grime: .2 }); b.at(0, G + .98, .52, 0, () => b.box(.46, .32, .025, 0, 0, 0, 't', FLAT)); b.meta.h = 1.6;
}
function mgnest(b) {
  /* heavy machine gun on a tripod behind a horseshoe of bags */
  b.cyl(1.9, .05, 0, G + .025, 0, GRV, { seg: 26 }); P(b, 0, 0, 0, () => { bagRing(b, 1.52, -2.35, 2.35, 4); bagRing(b, 1.52, -2.35, -.5, 1, .76); bagRing(b, 1.52, .5, 2.35, 1, .76); });
  for (const s of [-1, 1]) b.at(Math.sin(s * .82) * 1.84, G + .42, Math.cos(s * .82) * 1.84, s * .82, () => b.box(.95, .62, .05, 0, 0, 0, 't', { rx: -.12, bevel: .01 })); P(b, -.72, -.72, .6, () => { b.box(.5, .3, .28, 0, .15, 0, OD); b.box(.5, .3, .28, .03, .46, 0, 0x4a5638, { ry: .12 }); });
  /* gun on its low tripod on a round bag table the gunner stands dug in behind */
  const Y = G + .66, z0 = .3; b.at(0, 0, z0, 0, () => { b.cyl(.5, .6, 0, G + .33, 0, SOIL, { seg: 14, rough: 1 }); P(b, 0, 0, 0, () => bagRing(b, .5, -PI, PI, 4)); lowtripod(b, Y, undefined, .46); b.at(.4, Y, -.2, .3, () => ammoCan(b, .1, .19, .28, 0x4b5338, 1)); });
  b.part('turret', [0, Y, z0]); b.at(0, 0, z0 - .82, 0, () => crewGunner(b, 'c_ranger', 0, G - .3, 0, [1.3, .36])); b.at(0, 0, z0, 0, () => { mag(b, Y, 1); belt(b, [[.04, Y + .43, .02], [.12, Y + .42, .0], [.2, Y + .3, -.03], [.3, Y + .16, -.1], [.38, Y + .2, -.18]], 15, .07, .008); }); b.meta.muzzle[2] += z0; b.meta.recoil = .03; b.meta.h = 1.7;
}

/* ---------- oil derrick ---------- */
function derrick(b, S) {
  /* beam pump: broad yellow walking beam and horsehead over a dark A-frame, swinging red counterweights, two stock tanks */
  const T = .25; b.box(S * 1.2, .3, S * 1.2, 0, .1, 0, CONC2, { rough: .95 }); b.box(S * 1.12, .02, S * 1.12, 0, T + .01, 0, GRV, { rough: 1, bevel: 0 });
  for (const s of [-1, 1]) { b.box(.22, .26, 4.4, s * .58, T + .13, -.05, IRON, { metal: .4 }); for (const z of [.72, -.62]) bar(b, [s * .56, T + .24, z], [s * .17, 3.24, z * .12], .17, .17, IRON); bar(b, [s * .46, T + 1.1, .52], [s * .46, T + 1.1, -.45], .1, .1, IRON); bar(b, [s * .32, T + 2.1, .3], [s * .32, T + 2.1, -.26], .09, .09, IRON); }
  for (const z of [-1.95, -.6, .75, 1.85]) b.box(1.38, .16, .2, 0, T + .08, z, IRON, { metal: .4 }); for (const [y, w, zf] of [[1.1, .84, .52], [2.1, .58, .3]]) for (const q of [zf, -zf * .86]) b.box(w, .1, .1, 0, T + y, q, IRON); b.box(.62, .2, .5, 0, 3.24, 0, IRON); b.cyl(.13, .72, 0, 3.4, 0, 'm', { rz: HP, seg: 10 }); b.at(0, T, -.68, PI, () => ladder(b, 2.7, .34));
  b.part('beam', [0, 3.4, 0]); b.box(.2, .42, 4.1, 0, 3.55, -.2, OCH, { bevel: .03 }); for (const y of [3.33, 3.78]) b.box(.4, .07, 4.1, 0, y, -.2, OCH, { bevel: .015 }); b.box(.44, .28, .5, 0, 3.4, 0, IRON);
  b.part('sidebeam', [0, 3.4, 0], 'beam'); for (const s of [-1, 1]) b.box(.05, .34, 2.6, s * .125, 3.555, -.5, 't', FLAT); b.box(.42, .03, 2.6, 0, 3.83, -.5, 't', FLAT); b.part('beam');
  b.ext([[1.45, 2.42], [1.95, 2.3], [2.22, 2.7], [2.36, 3.2], [2.36, 3.75], [2.22, 4.2], [1.85, 4.52], [1.45, 3.95]], .44, 0, 0, 0, OCH, { bevel: .04 }); for (const s of [-1, 1]) { b.ext([[1.6, 2.72], [1.92, 2.62], [2.1, 3.2], [2.1, 3.75], [1.82, 4.16], [1.6, 3.82]], .03, s * .235, 0, 0, 'k', FLAT); rod(b, [s * .12, 4.15, 2.33], [s * .12, 1.7, 2.36], .018, 'k', 4); } b.box(.44, .1, .14, 0, 1.68, 2.36, 'm');
  b.box(1.1, .22, .28, 0, 3.24, -2.02, IRON); for (const s of [-1, 1]) rod(b, [s * .5, 3.2, -2.02], [s * .5, 1.62, -1.85], .06, IRON, 6);
  b.part('body'); b.box(1.1, .36, 1.4, 0, T + .36, -1.6, IRON); rb(b, .72, .9, 1.05, 0, T + .98, -1.6, 0x5b7463, .1, { metal: .3 }); b.cyl(.11, 1.5, 0, T + 1.05, -1.6, 'm', { rz: HP, seg: 10 });
  for (const s of [-1, 1]) { b.ext([[-.16, -.7], [.16, -.7], [.13, .62], [-.13, .62]].map(q => [q[1], q[0]]), .12, s * .6, T + 1.05, -1.6, REDP, FLAT); b.at(s * .7, T + 1.05, -1.6, 0, () => b.ext([[.1, -.3], [.62, -.5], [.95, -.28], [.95, .28], [.62, .5], [.1, .3]], .2, 0, 0, 0, REDP, { bevel: .03 })); }
  rb(b, .5, .5, .66, -.02, T + .8, -2.42 + .1, 0x3f6587, .1); rail2(b, [[1.02, T, -.5], [1.02, T, -2.55], [-1.02, T, -2.55], [-1.02, T, -.5]], .95);
  /* wellhead */
  b.cyl(.24, .5, 0, T + .25, 2.36, IRON, { seg: 10 }); b.cyl(.3, .09, 0, T + .5, 2.36, 'm', { seg: 10 }); b.cyl(.14, .5, 0, T + .75, 2.36, REDP, { seg: 8 }); b.cyl(.13, .72, 0, T + .68, 2.36, REDP, { rz: HP, seg: 8 }); for (const s of [-1, 1]) b.torus(.14, .03, s * .42, T + .68, 2.36, IRON, { ry: HP, seg: 10 }); b.cyl(.03, 1.0, 0, T + 1.4, 2.36, STL, { seg: 6 }); b.cyl(.1, .16, 0, T + 1.05, 2.36, 'm', { seg: 8 });
  /* separator, stock tanks, flowlines */
  b.at(-1.72, T, -.9, 0, () => { b.lathe([[.001, -1.0], [.28, -.92], [.4, -.7], [.4, .7], [.28, .92], [.001, 1.0]], 0, .7, 0, TNK, { seg: 16, rough: .4 }); for (const z of [-.5, .5]) b.box(.6, .4, .14, 0, .2, z, IRON); held(b, 'side', () => b.cyl(.41, .3, 0, .7, 0, 't', { rx: HP, seg: 16 })); b.cyl(.06, .5, 0, 1.3, .4, IRON, { seg: 6 }); });
  for (const z of [-1.5, .22]) b.at(1.72, T, z, 0, () => { b.lathe([[.66, 0], [.66, 1.7], [.6, 1.76], [.24, 1.92], [.001, 1.94]], 0, 0, 0, TNK, { axis: 'y', seg: 20, rough: .5, crease: .4 }); held(b, 'side', () => { b.cyl(.672, .26, 0, 1.42, 0, 't', { seg: 20 }); b.lathe([[.62, 1.755], [.4, 1.86]], 0, .012, 0, 't', { axis: 'y', seg: 20 }); }); for (const y of [.06, .7]) b.cyl(.68, .05, 0, y, 0, STL, { seg: 20 }); b.cyl(.13, .12, 0, 1.96, 0, IRON, { seg: 8 }); if (z > 0) b.at(0, 0, .64, 0, () => ladder(b, 1.75, .3)); }); b.at(1.72, T + 1.78, -.64, 0, () => b.box(.5, .05, .7, 0, 0, 0, IRON, FLAT));
  b.tube([[-.35, T + .68, 2.36], [-1.0, T + .16, 2.1], [-1.72, T + .14, 1.3], [-1.72, T + .4, .1]], .07, REDP, { seg: 6 }); b.tube([[.35, T + .68, 2.36], [1.1, T + .14, 2.1], [1.72, T + .14, 1.5], [1.72, T + .3, .86]], .07, STL, { seg: 6 }); b.at(1.6, T, 2.2, -.5, () => { b.box(.1, 1.0, .1, 0, .5, 0, IRON, FLAT); b.box(.6, .7, .24, 0, 1.2, 0, STL, { bevel: .03 }); b.box(.12, .12, .04, .12, 1.34, .13, lamp(0x60ff90), FLAT); });
  b.at(-S * .47, .2, -S * .47, 0, () => flagmast(b, 0, 0, 0, 6.6, 3.0)); crew(b, T, [-1.08, .62, 2.2], [1.08, 1.05, -2.4]); b.meta.h = 4.8;
}
const rail2 = (b, pts, h) => wrail(b, pts, h, OCH);

/* ---------- oil refinery ---------- */
/* domed storage tank with stair and a band in the holder's colour */
function store(b, r, h, col = TNK) {
  b.cyl(r + .28, .1, 0, .05, 0, CONC2, { seg: 26 }); b.lathe([[r, 0], [r, h], [r * .93, h + .07], [r * .45, h + r * .15], [.001, h + r * .18]], 0, .08, 0, col, { axis: 'y', seg: 28, rough: .5, crease: .4 }); held(b, 'side', () => { b.cyl(r + .015, h * .17, 0, h * .78, 0, 't', { seg: 28 }); b.lathe([[r * .9, h + .075], [r * .66, h + r * .118]], 0, .1, 0, 't', { axis: 'y', seg: 28 }); }); for (const y of [.12, h * .42, h]) b.cyl(r + .025, .06, 0, y + .06, 0, STL, { seg: 28 }); b.lathe([[r * .5, 0], [r * .56, 0], [r * .56, .03], [r * .5, .03]], 0, h + r * .15 + .06, 0, STL, { axis: 'y', seg: 20 }); b.cyl(.16, .16, 0, h + r * .18 + .1, 0, IRON, { seg: 8 });
  const n = 9; for (let i = 0; i < n; i++) { const a = .6 + i * .16, y = .2 + (i + .5) * h / n; b.at(Math.sin(a) * (r + .18), y, Math.cos(a) * (r + .18), a, () => { b.box(.26, .05, .34, 0, 0, 0, OCH, FLAT); b.box(.03, .5, .03, 0, .26, .16, OCH, FLAT); }); }
}
/* column with ring platforms and hoops */
function column(b, r, h, n) {
  b.cyl(r + .3, .4, 0, .2, 0, CONC2, { seg: 14 }); b.lathe([[r * 1.12, .3], [r, .9], [r, h - r * .8], [r * .8, h - r * .3], [r * .4, h], [.001, h + r * .1]], 0, 0, 0, STL, { axis: 'y', seg: 20, metal: .35, rough: .4, crease: .5 });
  for (let k = 1; k <= n; k++) { const y = .6 + k * (h - 1.3) / n; b.lathe([[r, 0], [r + .5, 0], [r + .5, .08], [r, .08]], 0, y, 0, IRON, { axis: 'y', seg: 18 }); for (const q of [.28, .52]) b.torus(r + .48, .03, 0, y + q, 0, OCH, { rx: HP, seg: 20 }); for (let i = 0; i < 8; i++) { const a = i * TAU / 8; b.box(.045, .52, .045, Math.cos(a) * (r + .48), y + .28, Math.sin(a) * (r + .48), OCH, FLAT); } b.cyl(r + .02, .1, 0, y - .7, 0, 0xa3a9aa, { seg: 20 }); }
  b.at(0, .4, r, 0, () => ladder(b, h - 1.6, .34)); b.cyl(.1, .4, 0, h + .2, 0, IRON, { seg: 6 });
}
function refinery(b) {
  b.box(11.7, .12, 11.7, 0, G - .02, 0, GRV, { rough: 1 }); for (const s of [-1, 1]) { b.box(11.7, .16, .16, 0, G + .06, s * 5.8, BLK, FLAT); b.box(.16, .16, 11.7, s * 5.8, G + .06, 0, BLK, FLAT); }
  /* fractionating columns on a concrete table, fired heater beside them */
  P(b, -3.5, -3.6, 0, () => { b.box(4.0, .3, 3.6, .2, .15, 0, BLK, { bevel: .04 }); b.at(-.9, .3, -.5, 0, () => column(b, .72, 9.6, 4)); b.at(1.0, .3, -.8, 0, () => column(b, .54, 7.4, 3)); b.at(.35, .3, 1.0, 0, () => column(b, .44, 5.4, 2)); b.tube([[-.9, 9.9, -.5], [-.9, 10.4, -.5], [-.1, 10.4, -.6], [.3, 9.0, -.7], [.3, 1.0, -.6]], .13, STL, { seg: 8, metal: .35 }); b.tube([[1.0, 7.8, -.8], [1.0, 8.2, -.8], [1.75, 8.0, -.6], [1.85, 6.0, -.4], [1.85, 1.0, -.4]], .11, OCH, { seg: 8 }); });
  P(b, -4.35, -.35, 0, () => { b.box(2.0, 1.7, 1.9, 0, .95, 0, IRON, { bevel: .05 }); b.loft([{ at: 1.8, pts: rect(1.9, 1.8) }, { at: 2.6, pts: rect(.8, .8) }], 0, 0, 0, STL, { axis: 'y', crease: .3 }); b.cyl(.36, 3.4, 0, 4.2, 0, STL, { seg: 14, rt: .85, metal: .3 }); for (const y of [3.4, 5.4]) b.cyl(.38, .24, 0, y, 0, IRON, { seg: 14 }); for (let i = 0; i < 3; i++) b.box(.34, .3, .04, -.55 + i * .55, .6, .97, lamp(0xff8a30), FLAT); });
  /* tank farm inside a bund */
  P(b, 3.0, -3.0, 0, () => { for (const [x, z] of [[-1.35, -1.25], [1.45, -1.25], [.05, 1.15]]) b.at(x, 0, z, 0, () => store(b, 1.22, 2.5)); for (const s of [-1, 1]) { b.box(5.6, .5, .18, 0, .25, s * 2.7, BLK, { bevel: .03 }); b.box(.18, .5, 5.4, s * 2.75, .25, 0, BLK, { bevel: .03 }); } });
  /* pressure spheres */
  for (const x of [-4.2, -1.5]) P(b, x, 3.95, 0, () => { b.cyl(1.35, .12, 0, .06, 0, CONC2, { seg: 24 }); b.sph(1.2, 0, 1.9, 0, TNK, { seg: 24, rough: .45 }); held(b, 'side', () => { b.cyl(1.215, .26, 0, 1.9, 0, 't', { seg: 28 }); b.lathe([[.86, .86], [.6, 1.062]], 0, 1.9, 0, 't', { axis: 'y', seg: 24 }); }); for (let k = 0; k < 6; k++) { const a = k * TAU / 6 + .3; rod(b, [Math.cos(a) * 1.12, .1, Math.sin(a) * 1.12], [Math.cos(a) * 1.12, 1.8, Math.sin(a) * 1.12], .09, IRON, 6); rod(b, [Math.cos(a) * 1.12, .3, Math.sin(a) * 1.12], [Math.cos(a + TAU / 6) * 1.12, 1.4, Math.sin(a + TAU / 6) * 1.12], .03, IRON, 4); } b.cyl(.34, .1, 0, 3.1, 0, IRON, { seg: 12 }); wrail(b, [[.3, 3.12, .3], [-.3, 3.12, .3], [-.3, 3.12, -.3], [.3, 3.12, -.3], [.3, 3.12, .3]], .3, OCH); });
  /* pipe rack: heavy frames, two tiers of coloured pipe */
  const cz = 1.35; for (let i = 0; i < 6; i++) { const x = -5.1 + i * 2.04; for (const s of [-1, 1]) b.box(.18, 2.5, .18, x, G + 1.25, cz + s * .72, IRON, FLAT); for (const y of [1.55, 2.4]) b.box(.16, .16, 1.7, x, G + y, cz, IRON, FLAT); } [[1.74, -.5, STL, .12], [1.74, -.16, OCH, .1], [1.74, .16, STL, .12], [1.74, .5, REDP, .1], [2.6, -.42, OCH, .13], [2.6, -.02, STL, .15], [2.6, .42, 0x3f6587, .13]].forEach(([y, z, c, r]) => b.cyl(r, 10.8, 0, G + y, cz + z, c, { rz: HP, seg: 8 }));
  b.tube([[-3.15, G + 1.4, -2.2], [-3.15, G + 2.2, -.8], [-3.0, G + 2.6, .4], [-3.0, G + 2.6, 1.0]], .12, OCH, { seg: 7 }); b.tube([[3.05, G + .5, -.5], [3.05, G + 1.4, -.1], [3.05, G + 2.6, .6], [3.05, G + 2.6, 1.3]], .14, STL, { seg: 7 }); b.tube([[-1.5, G + .5, 2.9], [-1.5, G + 1.0, 2.5], [-1.5, G + 1.74, 2.2], [-1.5, G + 1.74, 1.5]], .1, REDP, { seg: 7 });
  /* fin-fan coolers */
  P(b, 1.35, 3.95, 0, () => { b.box(1.9, .5, 2.6, 0, 1.9, 0, STL, { bevel: .04 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.14, 1.7, .14, sx * .8, .85, sz * 1.1, IRON, FLAT); for (const z of [-.64, .64]) { b.cyl(.56, .26, 0, 2.25, z, IRON, { seg: 18 }); b.cyl(.5, .02, 0, 2.39, z, 'k', { seg: 18 }); for (let k = 0; k < 4; k++) b.box(.9, .02, .12, 0, 2.4, z, STL, { ry: k * PI / 4 + .2, bevel: 0 }); } });
  /* flare stack */
  P(b, 4.95, .2, 0, () => { b.box(.9, .3, .9, 0, .15, 0, BLK); mast(b, 8.6, .95, .34, 8, IRON, .05); b.cyl(.13, 9.6, 0, 4.8, 0, STL, { seg: 8 }); b.cyl(.24, .5, 0, 9.7, 0, IRON, { seg: 10, rt: 1.3 }); held(b, 'flame', () => { b.lathe([[.001, 0], [.2, .1], [.27, .4], [.18, .85], [.05, 1.3], [.001, 1.45]], .04, 9.9, 0, lamp(0xff8a2a), { axis: 'y', seg: 9 }); b.lathe([[.001, 0], [.12, .1], [.14, .35], [.001, .8]], .1, 9.95, .1, lamp(0xffd890), { axis: 'y', seg: 7 }); }); });
  /* control house */
  P(b, 4.2, 4.0, 0, () => { b.box(2.6, 1.9, 2.4, 0, .95, 0, BLK, { bevel: .04 }); b.box(2.7, .2, 2.5, 0, .1, 0, BLK2, FLAT); b.box(2.9, .18, 2.7, 0, 1.98, 0, TNK, { bevel: .03 }); held(b, 'side', () => { for (const s of [-1, 1]) { b.box(2.9, .05, .28, 0, 2.09, s * 1.21, 't', FLAT); b.box(.28, .05, 2.14, s * 1.31, 2.09, 0, 't', FLAT); } }); b.box(1.5, .6, .06, .35, 1.2, 1.2, LIT); for (const x of [-.4, .1, .6, 1.1]) b.box(.06, .64, .1, x, 1.2, 1.21, WF, FLAT); b.at(-.85, 0, 1.2, 0, () => mdoor(b, .66, 1.5, IRON)); b.at(.5, 2.12, -.5, 0, () => ac(b, .9)); });
  P(b, 5.35, 5.35, 0, () => flagmast(b, 0, 0, 0, 7.4, 3.4)); crew(b, G + .02, [2.75, 5.15, .4], [-.1, -.75, 2.4]); P(b, -5.4, 5.4, 0, () => light(b, 4)); P(b, 0, -5.4, 0, () => { drum(b, 0, 0, RED); drum(b, .64, 0, 0x3a5a7a); drum(b, -.64, 0, RED); }); P(b, -2.6, .1, 0, () => xfmr(b));
  b.meta.h = 10; 
}

/* ---------- strongpoint ---------- */
function fort(b) {
  /* battered concrete blockhouse: splayed firing slits, a jutting parapet, bagged roof post, wire in front */
  const W = 4.2, H = 4.0; b.loft([{ at: 0, pts: rect(W + .9, W + .9) }, { at: 1.0, pts: rect(W + .2, W + .2) }, { at: H, pts: rect(W, W) }], 0, G, 0, BLK, { axis: 'y', crease: .25, rough: .95 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.loft([{ at: 0, pts: rect(1.25, 1.25) }, { at: H + .02, pts: rect(.7, .7) }], sx * (W / 2 - .12), G, sz * (W / 2 - .12), BLK2, { axis: 'y', crease: .25, rough: .95 });
  for (let k = 0; k < 4; k++) b.at(0, G, 0, k * HP, () => { const f = W / 2;
    for (const [y, xs] of [[1.25, k === 0 ? [-1.18, 1.18] : [-.85, .85]], [2.95, [-.85, .85]]]) for (const x of xs) { b.box(1.16, .74, .16, x, y, f + .07, BLK2, { bevel: .03 }); b.box(.94, .36, .1, x, y, f + .13, 'k', FLAT); b.box(1.24, .12, .4, x, y + .42, f + .16, BLK, { bevel: .03 }); b.box(.44, .3, .05, x - .24, y - .02, f + .19, IRON, FLAT); }
    b.box(W + .2, .18, .16, 0, 2.1, f + .06, BLK2, FLAT); for (const x of [-1.6, -.55, .55, 1.6]) b.ext([[0, H - .55], [.42, H - .05], [0, H - .05]], .24, x, 0, f, BLK2, FLAT);
  });
  const R = G + H; b.box(W + .95, .26, W + .95, 0, R + .1, 0, BLK, { bevel: .04 }); for (const s of [-1, 1]) { b.box(W + .95, .55, .3, 0, R + .48, s * (W / 2 + .32), BLK, { bevel: .04 }); b.box(.3, .55, W + .4, s * (W / 2 + .32), R + .48, 0, BLK, { bevel: .04 }); } b.box(W + .3, .04, W + .3, 0, R + .25, 0, BLK2, FLAT);
  /* broad band in the holder's colour under the parapet */
  for (let k = 0; k < 4; k++) b.at(0, G, 0, k * HP, () => b.box(W + .6, .34, .05, 0, H + .5, W / 2 + .49, 't', FLAT));
  /* roof post: bags, tarpaulin, gun, aerials, flag */
  b.at(0, R + .24, .35, 0, () => { bagRing(b, 1.25, -1.9, 1.9, 4); b.cyl(.05, .9, 0, .45, 0, 'm', { seg: 6 }); b.box(.16, .18, .6, 0, 1.0, 0, 'k'); b.cyl(.035, 1.0, 0, 1.02, .75, 'k', { rx: HP, seg: 6 }); for (const s of [-1, 1]) b.box(.36, .5, .04, s * .27, 1.1, .28, IRON, { ry: s * .2, bevel: 0 }); }); b.at(-1.35, R + .24, -1.35, 0, () => { b.box(1.2, .9, 1.2, 0, .45, 0, BLK, { bevel: .04 }); b.box(1.34, .1, 1.34, 0, .94, 0, BLK2, { bevel: .02 }); b.at(0, 0, .6, 0, () => b.box(.6, .74, .05, 0, .4, .01, IRON, FLAT)); }); whip(b, -1.7, R + 1.2, -1.7, 2.0); b.at(1.55, R + .2, -1.5, 0, () => flag(b, 3.9, 1.5)); b.at(-1.2, R + 1.2, -1.2, .6, () => dish(b, .4, .8)); for (const s of [-1, 1]) b.at(0, R + .76, s * (W / 2 + .32), 0, () => bagWall(b, W + .4, 1));
  /* door and base */
  P(b, 0, W / 2 + .1, 0, () => { b.box(1.3, 2.0, .5, 0, 1.0, .02, BLK2, { bevel: .04 }); b.box(.9, 1.66, .08, 0, .84, .27, IRON, { bevel: .02 }); for (const y of [.4, 1.3]) b.box(.9, .07, .04, 0, y, .32, 'm', FLAT); b.box(.3, .1, .1, 0, 1.84, .3, lamp(0xffc070), FLAT); }); P(b, 0, 3.55, 0, () => bagWall(b, 2.2, 5)); for (const s of [-1, 1]) { P(b, s * 1.55, 3.05, HP, () => bagWall(b, 1.2, 4)); P(b, s * 3.0, 0, HP, () => bagWall(b, 3.6, 3)); P(b, s * 2.7, 2.6, s * PI / 4, () => bagWall(b, 1.4, 3)); } P(b, 0, -3.0, 0, () => bagWall(b, 3.6, 3)); P(b, -2.6, 3.4, .3, () => { b.box(.7, .42, .44, 0, .21, 0, OD); b.box(.6, .34, .4, .05, .6, 0, 0x4a5638, { ry: .2 }); });
  b.meta.h = 5.4;
}

export const FIELD = { mine, sandbag, wire, mgnest, derrick, refinery, fort };
