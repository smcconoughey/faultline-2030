import { surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';
import { G, P, rod, bar, rb, arc, corr, hall, onRoof, shell, spanel, wins, mdoor, roll, vent, ladder, rail, lattice, guys, whip, dish, tyre, bagWall, bagRing, drum, flag, light, chimney, xfmr, lamp, GL, LIT, WARM, ASPH, RED, YEL, WHT, WOOD, GALV, OLV } from '../models_bld.js';
import { hi, batter, fin, crest, hill, boulder, missile, carrier, grid, pipe, tooth, smooth, vn, PADS } from './eastkit.js';

/* raw concrete, bitumen, dull riveted steel, rust */
const RC = 0x8d918f, RC2 = 0x6d7274, RC3 = 0x4d5356, RP = 0xa6a89c, BIT = 0x363a3c, STL = 0x59656a, STL2 = 0x3f484c, RUS = 0x84492a, RUS2 = 0x5c3522, RSH = 0x6b4631, YARD = 0x55585a, OLV4 = 0x6a7257, HOT = [0xe83a04, 0, 0, 0, .75, .6];
surf([RC, RC2, RC3, RP], 'concrete'); surf([STL, STL2, RUS], 'steel'); surf([RSH], 'corrugated'); surf([YARD], 'tarmac');
const STAR = [[0, .9], [.21, .29], [.86, .28], [.34, -.11], [.53, -.73], [0, -.36], [-.53, -.73], [-.34, -.11], [-.86, .28], [-.21, .29]];
/* pipework in lagging that lifts over a gateway, the way district heating runs in Russian towns */
const heating = (b, pts, r = .13) => { for (const d of [-1, 1]) pipe(b, pts.map(p => [p[0] + d * r * 1.35, p[1], p[2] + d * r * .3]), r, d > 0 ? 0x9da3a4 : RUS, { ring: .8, ringCol: d > 0 ? RUS2 : 'd', seg: 7 }); };
/* riveted steel plate edge: a row of studs */
const studs = (b, x0, x1, y, z, n, col = STL2) => { for (let i = 0; i < n; i++) b.box(.07, .07, .05, x0 + (x1 - x0) * i / (n - 1), y, z, col, { bevel: 0 }); };
/* T-72 hull with an optional turret, for yards and plinths */
function t72(b, col, o = {}) {
  b.ext([[-1.35, .3], [1.05, .3], [1.45, .62], [.95, .8], [-1.4, .8]], .95, 0, 0, 0, col, { bevel: .03 });
  for (const s of [-1, 1]) { b.ext([[-1.5, .45], [-1.2, .06], [1.1, .06], [1.5, .5], [1.35, .7], [-1.4, .7]], .3, s * .64, 0, 0, 'k', { bevel: .03 }); b.box(.36, .05, 2.75, s * .64, .76, -.05, col); for (let i = 0; i < 6; i++) b.cyl(.17, .06, s * .8, .24, -1.0 + i * .41, STL2, { rz: HP, seg: 8 }); }
  if (o.turret !== 0) b.at(0, .82, .05, o.aim || 0, () => { b.lathe([[.62, 0], [.66, .1], [.52, .28], [.28, .4], [.001, .43]], 0, 0, -.05, col, { axis: 'y', seg: 14, crease: 1 }); rod(b, [0, .2, .5], [0, .2 + (o.el || .12) * 2, 2.35], .065, col, 8); b.cyl(.1, .3, 0, .2 + (o.el || .12) * 1.05, 1.45, col, { rx: HP - (o.el || .12), seg: 8 }); b.cyl(.17, .14, .24, .42, -.15, col, { seg: 8 }); });
}

export const RUSSIA = {
  slab: 0x7c7f7d,
  hq(b) {
    /* bunker-palace: battered plinth, buttressed hall, keep under an armoured cap, spire */
    batter(b, 11.5, 8.3, 1.5, .4, .4, 0, G, -1.55, RC2); b.box(10.9, .12, 7.7, 0, G + 1.5, -1.55, RC, { rough: .95 });
    const Y = G + 1.5, zc = -2.1, W = 8.4, D = 5.4, H = 3.5, le = .45; batter(b, W, D, H, le, le, 0, Y, zc, RC);
    b.at(0, Y, zc + D / 2, 0, () => {
      for (const x of [-3.7, -2.85, -2.0, 2.0, 2.85, 3.7]) fin(b, .4, H + .15, .8, .28, x, RC2, le);
      b.at(0, 0, 0, [-le / H, 0, 0], () => { for (const x of [-3.28, -2.43, 2.43, 3.28]) { b.box(.36, 2.7, .05, x, 1.7, .01, 'k', { bevel: 0 }); for (let k = 0; k < 3; k++) b.box(.28, .72, .05, x, .85 + k * .86, .035, (k + Math.round(x * 3)) % 3 ? WARM : GL, { bevel: 0 }); } });
      /* portal with armoured doors, banners on either side */
      b.box(3.1, 3.3, 1.3, 0, 1.65, .35, RC); b.box(3.5, .5, 1.6, 0, 3.45, .4, RC2); b.box(2.1, 2.5, .1, 0, 1.25, 1.0, 'k'); for (const s of [-1, 1]) { b.box(.98, 2.4, .14, s * .5, 1.22, 1.06, RUS); for (const y of [.35, 1.2, 2.05]) b.box(.98, .12, .08, s * .5, y, 1.15, RUS2); studs(b, s * .14, s * .88, 1.62, 1.14, 5, RUS2); b.box(.14, 2.6, .2, s * 1.1, 1.3, 1.05, STL2); }
      b.box(2.4, .16, .2, 0, 2.62, 1.05, STL2); b.box(1.6, .1, .06, 0, 2.9, 1.02, lamp(0xffe2a8)); b.box(3.3, .34, .08, 0, 3.45, 1.22, 't');
    });
    for (const s of [-1, 1]) b.at(s * W / 2, Y, zc, s * HP, () => { for (const x of [-1.95, -.65, .65, 1.95]) fin(b, .4, H + .1, .62, .24, x, RC2, le); b.at(0, 0, 0, [-le / H, 0, 0], () => { for (const x of [-1.3, 0, 1.3]) { b.box(.6, .5, .06, x, 2.4, .01, 'k', { bevel: 0 }); b.box(.5, .4, .05, x, 2.4, .04, x ? GL : WARM, { bevel: 0 }); } }); });
    b.at(0, Y, zc - D / 2, PI, () => { for (const x of [-3.1, -1.05, 1.05, 3.1]) fin(b, .5, H + .1, .6, .24, x, RC2, le); });
    /* cornice of riveted plate, bitumen roof with two coloured panels */
    const R = Y + H; b.box(W - .5, .5, D - .5, 0, R + .2, zc, STL); studs(b, -3.7, 3.7, R + .2, zc + D / 2 - .23, 22); b.box(W - .95, .06, D - .95, 0, R + .46, zc, BIT, { rough: .95 });
    for (const s of [-1, 1]) { b.box(1.3, .06, 3.9, s * 2.95, R + .52, zc, 't', { rough: .8 }); hi(b, s * 1.95, R + .48, zc + 1.6, 0, () => vent(b, .2, .4)); }
    /* keep: battered block, vision slit all round, armoured lid */
    batter(b, 4.6, 3.3, 2.1, .3, .3, 0, R + .45, zc - .1, RC, { rough: .9 }); const K = R + 2.55; b.box(3.7, .34, 2.4, 0, K + .1, zc - .1, 'k'); for (let i = -4; i <= 4; i++) b.box(.1, .34, 2.5, i * .42, K + .1, zc - .1, RC2, { bevel: 0 }); for (let i = -2; i <= 2; i++) b.box(3.8, .34, .1, 0, K + .1, zc - .1 + i * .52, RC2, { bevel: 0 });
    batter(b, 4.9, 3.6, .7, .75, .75, 0, K + .27, zc - .1, STL, { rough: .5, metal: .5 }); b.box(4.96, .16, 3.66, 0, K + .3, zc - .1, STL2); studs(b, -2.3, 2.3, K + .3, zc + 1.74, 15, STL);
    for (const s of [-1, 1]) { b.at(s * 1.45, R + .45, zc + 1.55, 0, () => fin(b, .5, 2.1, .55, .22, 0, RC2, .28)); b.at(s * 2.3, R + .45, zc - .1, s * HP, () => { fin(b, .5, 2.1, .5, .2, 0, RC2, .28); b.at(0, 0, 0, [-.14, 0, 0], () => { for (const q of [-.8, .8]) { b.box(.42, 1.0, .06, q, 1.15, .01, 'k', { bevel: 0 }); b.box(.3, .86, .05, q, 1.15, .04, WARM, { bevel: 0 }); } }); });
      /* searchlights on the lid, hatches on its slopes */
      b.at(s * 1.95, K + .4, zc + 1.4, s * .4, () => { b.cyl(.05, .3, 0, .1, 0, 'm', { seg: 5 }); b.cyl(.2, .26, 0, .34, .05, STL2, { rx: HP - .3, seg: 10 }); b.cyl(.17, .02, 0, .39, .2, lamp(0xfff0c8), { rx: HP - .3, seg: 10 }); }); b.at(s * 2.02, K + .72, zc - .1, [0, 0, -s * .75], () => { b.box(.7, .08, .9, 0, 0, 0, STL2); b.box(.1, .08, .3, 0, .07, 0, 'm'); }); }
    /* embrasures and drain stains along the plinth, air plant behind the hall */
    b.at(0, G, 2.6, [-.26, 0, 0], () => { for (const x of [-3.9, -3.0, 3.0, 3.9]) { b.box(.62, .34, .08, x, .95, 0, RC3); b.box(.5, .14, .1, x, .95, .01, 'k', { bevel: 0 }); } });
    for (const s of [-1, 1]) for (let i = 0; i < 4; i++) b.at(s * 5.72, G, -4.6 + i * 2.0, s * HP, () => fin(b, .5, 1.5, .1, .06, 0, RC, .4));
    for (const x of [-2.6, 0, 2.6]) hi(b, x, Y, -5.1, 0, () => { b.cyl(.2, .5, 0, .25, 0, STL, { seg: 8 }); b.cyl(.36, .2, 0, .58, 0, STL2, { seg: 10, rt: .55 }); }); hi(b, 3.0, R + .5, zc - 1.3, -.5, () => dish(b, .8, .8, 0xb7bdbc)); hi(b, -3.0, R + .5, zc - 1.2, 0, () => { b.box(.9, .6, .8, 0, .3, 0, STL); for (let i = 0; i < 3; i++) b.box(.8, .05, .84, 0, .16 + i * .16, 0, 'k', { bevel: 0 }); });
    b.at(0, R + .45, zc + 1.54, [-.14, 0, 0], () => { b.extUp(STAR.map(q => [q[0] * .72, -q[1] * .72]), .1, 0, 1.12, .02, 't', { rx: HP, bevel: .02 }); });
    batter(b, 1.9, 1.5, .8, .25, .2, 0, K + .95, zc - .1, RC2); b.lathe([[.42, 0], [.3, .5], [.2, .7], [.12, 1.7], [.05, 2.5]], 0, K + 1.72, zc - .1, STL, { axis: 'y', seg: 8, metal: .5, rough: .5 }); b.sph(.09, 0, K + 4.3, zc - .1, lamp(0xff2a1a), { seg: 6 });
    for (const [x, z, h] of [[-3.2, -3.9, 2.4], [3.3, -3.9, 1.9], [3.3, -.6, 1.4]]) whip(b, x, R + .5, z, h);
    /* gun cupolas on the front corners of the plinth */
    for (const s of [-1, 1]) { b.cyl(1.0, .4, s * 4.5, Y + .2, 1.35, RC2, { seg: 12 }); b.lathe([[.86, 0], [.86, .3], [.7, .62], [.4, .84], [.001, .92]], s * 4.5, Y + .4, 1.35, STL, { axis: 'y', seg: 14, metal: .5, rough: .5, crease: .9 }); b.box(.9, .13, .3, s * 4.5, Y + .66, 2.08, 'k', { bevel: 0 }); rod(b, [s * 4.5, Y + .66, 2.0], [s * 4.5, Y + .72, 2.95], .05, 'm', 6); }
    /* ramped steps, flank walls, forecourt */
    for (let i = 0; i < 6; i++) b.box(3.4, .26, 2.0 - i * .3, 0, G + .13 + i * .25, 2.5 + (2.0 - i * .3) / 2, RC, { bevel: 0 }); for (const s of [-1, 1]) { b.ext([[0, 0], [2.3, 0], [2.3, .5], [0, 1.85]], .5, s * 2.0, G, 2.45, RC2, { bevel: .03 }); b.cyl(.07, 1.1, s * 2.0, G + 1.05, 4.55, STL2, { seg: 6 }); b.box(.34, .3, .34, s * 2.0, G + 1.7, 4.55, lamp(0xffe2a8)); }
    b.box(11.2, .04, 2.9, 0, G + .02, 4.3, YARD, { rough: .9 }); for (const s of [-1, 1]) { for (let i = 0; i < 3; i++) tooth(b, s * (3.3 + i * .95), 5.3, .5, .85, RC); P(b, s > 0 ? 3.3 : -5.4, 3.6, 0, () => flag(b, 5.0, 1.5)); }
    /* rusted flues up the west wall */
    pipe(b, [[-4.9, Y, -4.6], [-4.9, Y + 2.2, -4.6], [-4.0, Y + 3.1, -4.6], [-4.0, R + 1.4, -4.6]], .17, RUS, { ring: .9, ringCol: RUS2 }); pipe(b, [[4.9, Y + .3, -4.9], [4.9, Y + .3, -.4], [4.9, Y + 1.0, -.1], [4.2, Y + 1.0, -.1]], .14, 0x9da3a4, { ring: .8 });
    b.meta.h = 10.5;
  },
  barracks(b) {
    /* three-storey block of prefabricated panels, its short wing, a square with a tank on a plinth */
    const slab = (w, d, n, fl, x, z, o = {}) => P(b, x, z, 0, () => {
      const h = fl * 1.25 + .3; b.box(w, h, d, 0, h / 2, 0, RP, { rough: .92 }); b.box(w + .06, .3, d + .06, 0, .15, 0, RC3); for (let j = 0; j <= fl; j++) b.box(w + .03, .05, d + .03, 0, .3 + j * 1.25, 0, RC3, { bevel: 0 }); for (let i = 0; i <= n; i++) b.box(.06, h - .3, d + .03, (i / n - .5) * w, .3 + (h - .3) / 2, 0, RC3, { bevel: 0 });
      b.box(w + .2, .3, d + .2, 0, h + .1, 0, RC2); b.box(w - .16, .06, d - .16, 0, h + .27, 0, BIT, { rough: .95 }); b.at(0, 0, d / 2, 0, () => grid(b, n, fl, w / n, 1.25, .98, .56, .66, { frame: WHT, mull: 1, seed: o.seed, skip: o.skip, lit: 5 })); b.at(0, 0, -d / 2, PI, () => grid(b, n, fl, w / n, 1.25, .98, .56, .66, { frame: WHT, seed: 3 }));
    });
    slab(7.5, 2.5, 7, 3, 0, -2.5, { skip: (i, j) => i === 4 && j < 1 }); slab(2.0, 2.4, 2, 2, -2.75, -.05, { seed: 2 }); const R = G + 4.05 + .3;
    b.at(-1.75, 0, -.05, HP, () => 0); for (const s of [-1, 1]) b.at(s * 3.75, G, -2.5, s * HP, () => grid(b, 1, 3, 1, 1.25, .98, .56, .66, { frame: WHT, seed: s }));
    /* balconies boarded up in odd sheets, entrance canopy */
    for (const [x, j, c] of [[-1.07, 1, RSH], [-1.07, 2, STL], [2.14, 1, STL], [2.14, 2, RSH], [0, 2, RSH]]) { b.box(.95, .08, .5, x, G + .48 + j * 1.25, -1.02, RC2); b.box(.95, .5, .05, x, G + .75 + j * 1.25, -.79, c); for (const s of [-1, 1]) b.box(.05, .5, .48, x + s * .46, G + .75 + j * 1.25, -1.03, c); }
    P(b, 1.07, -1.25, 0, () => { mdoor(b, .7, 1.2, 0x4d5a50); b.box(1.3, .12, .9, 0, 1.42, .4, RC2); for (const s of [-1, 1]) b.box(.1, 1.4, .1, s * .55, .7, .75, RC2); b.box(1.3, .2, .05, 0, 1.45, .87, 't'); b.box(1.4, .12, .9, 0, .06, .45, RC2); });
    b.box(5.2, .05, 1.5, 1.0, R - .02, -2.5, 't', { rough: .8 }); for (const x of [-2.6, .8]) { b.box(1.1, .7, 1.1, x, R + .3, -2.7, RP); b.box(1.3, .1, 1.3, x, R + .7, -2.7, RC2); b.at(x, R, -2.14, 0, () => mdoor(b, .4, .55, 'd')); }
    for (const x of [-1.2, 2.9]) { rod(b, [x, R, -3.2], [x, R + 1.6, -3.2], .025, 'm', 4); for (let k = 0; k < 3; k++) b.box(.7 - k * .16, .03, .03, x, R + 1.0 + k * .24, -3.2, 'm'); } hi(b, 2.2, R, -3.2, 0, () => vent(b, .16, .4)); hi(b, -3.4, R, -1.9, 0, () => vent(b, .16, .4));
    /* square, drill lines, tank monument, heating main over the gate */
    b.box(5.3, .04, 4.6, 1.15, G + .02, 1.45, YARD, { rough: .9 }); for (const z of [-.2, 3.4]) b.box(4.7, .02, .09, 1.1, G + .05, z, WHT, { bevel: 0 }); for (let i = 0; i < 5; i++) b.box(.09, .02, 3.6, -.9 + i * 1.0, G + .05, 1.6, WHT, { bevel: 0 });
    P(b, -2.5, 2.5, .35, () => { b.ext([[-1.15, 0], [1.1, 0], [1.1, 1.35], [-1.15, .5]], 1.5, 0, 0, 0, RC, { bevel: .05 }); b.box(2.1, .14, 2.8, 0, .07, 0, RC2); b.box(1.52, .3, .04, 0, .75, 1.12, 't'); b.at(0, .86, -.05, [-.36, 0, 0], () => t72(b, OLV, { el: .1 })); });
    heating(b, [[3.55, G + .4, -1.0], [3.55, G + .4, .9], [3.55, G + 2.1, .9], [3.55, G + 2.1, 2.7], [3.55, G + .4, 2.7], [3.55, G + .4, 3.8]]); for (const z of [-.2, 3.3]) b.box(.7, .3, .16, 3.55, G + .14, z, RC2);
    P(b, 1.5, 3.7, 0, () => flag(b, 4.6)); P(b, -.6, 3.7, PI, () => light(b, 3.4)); b.meta.h = 5;
  },
  factory(b) {
    /* armour works: saw-tooth hall end-on to the yard, two banded stacks, hulls coming down the line */
    const W = 9.2, D = 6.4, n = 4, T = W / n, E = 3.5, rise = 1.55, x0 = 1.15, z0 = -2.2, prof = [[-W / 2, 0], [W / 2, 0]]; for (let i = n - 1; i >= 0; i--) prof.push([-W / 2 + (i + 1) * T, E], [-W / 2 + i * T, E + rise]);
    const ang = Math.atan2(rise, T), sl = Math.hypot(rise, T);
    P(b, x0, z0, 0, () => {
      b.at(0, 0, 0, HP, () => b.ext(prof, D, 0, 0, 0, RC, { bevel: 0, rough: .92 })); b.box(W + .12, .6, D + .12, 0, .3, 0, RC2);
      for (let i = 0; i < n; i++) { const xa = -W / 2 + i * T, xm = xa + T / 2; corr(b, D + .3, sl + .1, xm + .03, E + rise / 2 + .07, 0, i === 1 ? 't' : RSH, { ry: HP, rx: ang, p: .4 }); b.box(.06, rise - .22, D - .3, xa - .01, E + rise / 2, 0, i % 2 ? LIT : GL, { bevel: 0 }); for (let k = 0; k <= 8; k++) b.box(.09, rise - .1, .07, xa - .02, E + rise / 2, -D / 2 + .15 + k * (D - .3) / 8, STL2, { bevel: 0 }); b.box(.09, .06, D - .3, xa - .02, E + rise * .5, 0, STL2, { bevel: 0 }); b.box(.2, .14, D + .3, xa, E + rise + .06, 0, STL2); }
      for (const s of [-1, 1]) { b.box(W, .34, .22, 0, E - .05, s * (D / 2 + .05), RC2); for (let i = 0; i <= n; i += s > 0 ? 2 : 1) b.at(-W / 2 + .2 + i * (W - .4) / n, 0, s * D / 2, s > 0 ? 0 : PI, () => fin(b, .42, E + .1, .55, .2, 0, RC2)); }
      b.box(W - 1.2, .4, .06, 0, E - .06, D / 2 + .19, 't');
      /* two assembly doors with a tank on each track */
      [[-T, 1], [T, 0]].forEach(([x, o]) => b.at(x, 0, D / 2 + .02, 0, () => { b.box(3.0, 3.0, .08, 0, 1.5, 0, 'k'); for (const s of [-1, 1]) { b.box(1.5, 2.9, .12, s * (o ? 1.62 : .76), 1.45, .3, RUS); for (const y of [.4, 1.45, 2.5]) b.box(1.5, .1, .06, s * (o ? 1.62 : .76), y, .38, RUS2, { bevel: 0 }); } b.box(5.0, .12, .16, 0, 2.95, .36, STL2); b.box(1.0, .12, .5, 0, 3.12, .3, lamp(0xffd9a0)); for (const s of [-1, 1]) b.box(.12, .06, 3.9, s * .62, .05, 2.1, 'm', { bevel: 0 }); for (let k = 0; k < 8; k++) b.box(1.7, .05, .18, 0, .03, .5 + k * .5, WOOD, { bevel: 0 }); }));
      for (let i = 0; i < 3; i++) b.at(W / 2, 0, -2.1 + i * 2.1, HP, () => { b.box(1.4, 1.3, .06, 0, 2.2, .01, 'd'); for (let k = 0; k < 4; k++) b.box(.3, 1.2, .05, -.5 + k * .34, 2.2, .035, (k + i) % 3 ? GL : LIT, { bevel: 0 }); });
    });
    b.box(9.6, .04, 4.6, x0, G + .02, 3.35, YARD, { rough: .95 }); P(b, x0 - T, 3.6, 0, () => t72(b, RUS, { turret: 0 })); P(b, x0 + T, 3.6, 0, () => t72(b, 'p', { el: .06 }));
    /* gib crane setting a turret on the open hull */
    P(b, -3.1, 4.3, 0, () => { b.box(.9, .3, .9, 0, .15, 0, RC2); lattice(b, 4.2, .5, .5, 6, YEL); b.at(0, 4.2, 0, .3, () => { for (const d of [-.16, .16]) bar(b, [-.9, .1, d], [2.6, .1, d], .12, .14, YEL); b.box(.6, .5, .6, -.8, .1, 0, STL2); rod(b, [0, .9, 0], [2.4, .16, 0], .03, 'm', 4); rod(b, [0, 0, 0], [0, .9, 0], .06, YEL, 4); rod(b, [2.1, .05, 0], [2.1, -1.5, 0], .02, 'k', 3); b.lathe([[.62, 0], [.66, .1], [.52, .28], [.28, .4], [.001, .43]], 2.1, -2.0, 0, RUS, { axis: 'y', seg: 12, crease: 1 }); rod(b, [2.1, -1.8, .5], [2.1, -1.8, 1.9], .06, RUS, 6); }); });
    /* boiler house, stacks, lagged mains */
    P(b, -4.75, -1.4, 0, () => { batter(b, 1.8, 3.0, 2.9, .1, .1, 0, 0, 0, RC2); b.box(1.9, .24, 3.0, 0, 2.95, 0, STL2); b.at(0, 0, 1.48, 0, () => wins(b, 1.4, 2, 1.7, { w: .4, h: .9 })); }); P(b, -4.85, -4.75, 0, () => chimney(b, .62, 8.8, RC)); P(b, -4.85, -3.35, 0, () => chimney(b, .5, 7.2, RC));
    pipe(b, [[-4.4, G + 3.0, -1.0], [-4.4, G + 4.3, -1.0], [-3.4, G + 4.3, -1.0]], .2, RUS, { ring: .7, ringCol: RUS2 }); pipe(b, [[-4.9, G + 2.9, -2.4], [-4.9, G + 3.6, -2.9]], .2, STL);
    heating(b, [[-5.55, G + .5, .6], [-5.55, G + .5, 5.4]], .12); P(b, -4.6, 4.6, 0, () => { for (let i = 0; i < 4; i++) b.box(1.5, .09, 1.6, (i % 2) * .08, .1 + i * .12, (i % 3) * .06, i % 2 ? RUS : STL); });
    P(b, 5.6, 5.5, -2.3, () => light(b, 4.4)); b.meta.h = 7; b.meta.smoke = [[-4.85, G + 9, -4.75], [-4.85, G + 7.4, -3.35]];
  },
  airfield(b) {
    const y = G + .09;
    /* runway of hexagonal concrete slabs */
    b.box(5.0, .05, 15.6, -5.3, G + .02, 0, RC3, { rough: .95 }); const r = .84, dx = r * 1.5, dz = r * Math.sqrt(3); for (let i = 0; i < 4; i++) for (let j = 0; j < 10; j++) b.cyl(r - .03, .05, -7.2 + i * dx, G + .055, -6.92 + (j + (i % 2) / 2) * dz, (i * 5 + j * 3) % 4 ? RP : RC, { seg: 6, ry: HP, rough: .95 });
    for (const s of [-1, 1]) b.box(.26, .1, 15.6, -5.3 + s * 2.55, G + .05, 0, RC2); for (let i = 0; i < 5; i++) b.box(.24, .02, 1.5, -5.3, y, -5.2 + i * 2.6, WHT, { bevel: 0 }); for (const e of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.34, .02, 1.1, -5.3 + (i - 2.5) * .7, y, e * 7.0, WHT, { bevel: 0 });
    for (let i = 0; i < 6; i++) for (const s of [-1, 1]) b.box(.14, .16, .14, -5.3 + s * 2.55, G + .16, -7 + i * 2.8, lamp(s > 0 ? 0x60a0ff : 0xfff0c0));
    /* apron and the stands the jets use */
    b.box(6.9, .05, 15.6, 1.1, G + .025, 0, YARD, { rough: .9 }); for (let i = 0; i < 6; i++) b.box(6.9, .012, .05, 1.1, G + .055, -6.4 + i * 2.55, RC3, { bevel: 0 }); b.box(.12, .02, 15.4, -2.15, y - .02, 0, YEL, { bevel: 0 });
    b.meta.slots = []; for (const [px, pz] of PADS) { b.lathe([[1.35, 0], [1.58, 0], [1.58, .02], [1.35, .02]], px, G + .055, pz, 't', { axis: 'y', seg: 20 }); b.box(px + 2.1, .02, .1, (px - 2.1) / 2, y - .02, pz, YEL, { bevel: 0 }); b.meta.slots.push([px, pz, -HP]); }
    /* hardened shelters: ribbed concrete arches with sliding steel doors, open to the apron */
    for (const [z, k] of [[-5.45, 0], [-.95, 1]]) P(b, 6.15, z, 0, () => {
      const w = 4.3, h = 2.9, L = 3.3; shell(b, w, h, .42, L, RC, { rough: .93 }); for (const x of [-1.0, 0, 1.0]) spanel(b, w, h, .24, x, RC2, 0, PI, .14); spanel(b, w, h, .72, -.5, 't', .5, PI - .5, .05); spanel(b, w + .1, h, .5, -1.5, RC2, 0, PI, .2);
      b.ext(arc(w - .5, h - .3, 12), .2, L / 2 - .1, 0, 0, RC3, { bevel: 0, crease: .9 }); b.box(L, .03, w - .9, 0, .02, 0, 0x26282a); for (let q = 1; q < 6; q++) { const a = q * PI / 6; b.box(.12, .06, .2, -.9, Math.sin(a) * (h - .5), Math.cos(a) * (w / 2 - .5), lamp(0xffd890)); }
      for (const s of [-1, 1]) { b.at(-1.86, 0, s * (k ? 1.45 : 1.85), -HP, () => { b.box(1.05, 2.0, .2, 0, 1.0, 0, 'p'); for (const q of [.4, 1.0, 1.6]) b.box(1.05, .1, .08, 0, q, .13, STL2, { bevel: 0 }); }); } b.box(.16, .1, w + .5, -1.86, .05, 0, 'm'); b.box(.2, .16, w + .6, -1.8, 2.12, 0, STL2);
      b.at(.4, h - .02, 0, 0, () => { b.cyl(.2, .5, 0, .2, 0, STL, { seg: 8 }); b.cyl(.3, .12, 0, .48, 0, STL2, { seg: 8 }); });
    });
    for (const z of [1.75, -3.25]) P(b, 6.2, z, 0, () => b.ext([[-.35, 0], [.35, 0], [.16, 1.5], [-.16, 1.5]], 3.0, 0, 0, 0, RC2, { bevel: .03 }));
    /* control tower: battered shaft flaring into a canted cab, twin-reflector radar on top */
    const tx = 6.2, tz = 4.6; P(b, tx, tz, 0, () => {
      batter(b, 2.6, 2.4, 1.4, .3, .25, 0, 0, 0, RC2); batter(b, 1.9, 1.8, 2.7, .22, .2, 0, 1.4, 0, RC); batter(b, 1.5, 1.4, .8, -.55, -.55, 0, 4.1, 0, RC); b.box(2.8, .16, 2.7, 0, 4.95, 0, RC2); batter(b, 2.4, 2.3, .85, -.24, -.24, 0, 5.02, 0, GL, { rough: .08, metal: .9 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) rod(b, [sx * 1.2, 5.02, sz * 1.15], [sx * 1.44, 5.88, sz * 1.39], .07, RC2, 4); for (const q of [-.45, .45]) for (const s of [-1, 1]) { rod(b, [q, 5.02, s * 1.17], [q * 1.15, 5.88, s * 1.41], .04, RC2, 4); rod(b, [s * 1.22, 5.02, q], [s * 1.46, 5.88, q * 1.15], .04, RC2, 4); }
      b.box(3.3, .24, 3.2, 0, 6.0, 0, RC2); b.box(2.9, .06, 2.8, 0, 6.14, 0, 't'); for (let i = 0; i < 3; i++) b.box(.34, .6, .05, 0, 1.9 + i * .85, .82 - i * .06, GL); b.at(0, 0, 1.2, 0, () => mdoor(b, .7, 1.2, STL2)); b.at(-.92, 1.4, 0, -HP, () => ladder(b, 3.4));
    });
    const ry = G + 6.17; b.part('radar', [tx, ry, tz]); hi(b, tx, ry, tz, 0, () => {
      b.cyl(.2, .5, 0, .25, 0, STL, { seg: 8 }); b.box(.7, .4, .5, 0, .6, 0, STL2);
      for (const s of [1, -1]) b.at(0, .75, 0, s > 0 ? 0 : PI, () => { const st = []; for (let i = 0; i <= 6; i++) { const u = i / 6 * 2 - 1, z = -.4 * u * u; st.push({ at: u * 1.5, pts: [[z - .03, 0], [z + .04, 0], [z + .3, .8], [z + .22, .8]] }); } b.loft(st, 0, s > 0 ? .1 : .3, .35, s > 0 ? RUS : 0xa9adaa, { axis: 'x', crease: 1.2 }); rod(b, [0, .1, .3], [0, .3, 1.35], .035, 'm', 4); b.box(.4, .1, .12, 0, .34, 1.35, 'm'); });
    }); b.part('body');
    /* flag, fuel bowser, drums, sock */
    P(b, 4.5, 7.6, 0, () => flag(b, 4.8, 1.3));
    P(b, 5.2, 6.72, HP, () => { carrier(b, 3.4, 'p', { axles: 3, w: 1.2 }); b.cyl(.44, 1.9, 0, 1.42, -.6, RP, { rx: HP, seg: 12 }); b.cyl(.45, .3, 0, 1.42, -.6, 't', { rx: HP, seg: 12 }); }); P(b, 7.4, 2.7, 0, () => { drum(b, 0, 0, RUS); drum(b, -.62, .05, RUS); });
    b.part('sock', [7.6, G + 3.2, 7.4]); b.lathe([[.24, 0], [.2, .4], [.16, .8], [.12, 1.2]], 7.6, G + 3.2, 6.1, 0xff7a20, { seg: 8 }); b.part('body'); b.cyl(.04, 3.2, 7.6, G + 1.6, 7.3, 'm', { seg: 4 });
    b.meta.h = 7; b.meta.flat = true;
  },
  power(b) {
    /* one great stained cooling tower on splayed legs, turbine hall and switchyard at its feet */
    const cx = -1.55, cz = -1.5, H = 6.6, rad = t => 1.28 + .98 * Math.pow(Math.abs(t - .74) / .74, 1.9) * (t < .74 ? 1 : 1.6);
    P(b, cx, cz, 0, () => {
      b.cyl(2.36, .2, 0, .1, 0, RC2, { seg: 28 }); b.cyl(2.1, .06, 0, .22, 0, 0x2c3a3c, { seg: 24, rough: .2 }); for (let i = 0; i < 16; i++) for (const s of [-1, 1]) { const a = i * TAU / 16, c = a + s * TAU / 32; rod(b, [Math.sin(a) * 2.3, .15, Math.cos(a) * 2.3], [Math.sin(c) * 2.12, .95, Math.cos(c) * 2.12], .06, RC2, 5); }
      const pr = []; for (let i = 0; i <= 12; i++) { const t = i / 12; pr.push([rad(t), .9 + t * (H - .9)]); } for (let i = 12; i >= 6; i--) { const t = i / 12; pr.push([rad(t) - .1, .9 + t * (H - .9)]); } pr.push([.001, .9 + .5 * (H - .9)]); b.lathe(pr, 0, 0, 0, RC, { axis: 'y', seg: 32, rough: .95, crease: .8 }); b.cyl(1.24, .04, 0, .9 + .62 * (H - .9), 0, 0x23282a, { seg: 20, rough: 1 });
      /* meridian ribs, stains running down between them, painted rim */
      for (let k = 0; k < 24; k++) b.at(0, 0, 0, k * TAU / 24, () => { for (let i = 0; i < 6; i++) { const a = i / 6, c = (i + 1) / 6, y = t => .9 + t * (H - .9); bar(b, [0, y(a), rad(a)], [0, y(c), rad(c)], .055, .06, RC2); } });
      for (const [a0, a1, c] of [[.86, .985, 't'], [.8, .86, WHT]]) { const q = []; for (let i = 0; i <= 3; i++) { const t = a0 + (a1 - a0) * i / 3; q.push([rad(t) + .05, .9 + t * (H - .9)]); } b.lathe(q, 0, 0, 0, c, { axis: 'y', seg: 32, rough: .8 }); } b.lathe([[rad(1) - .12, H - .04], [rad(1) + .09, H - .04], [rad(1) + .09, H + .07], [rad(1) - .12, H + .07]], 0, 0, 0, RC2, { axis: 'y', seg: 32 });
      b.at(Math.sin(2.4) * 1.9, .9, Math.cos(2.4) * 1.9, 2.4, () => 0);
    });
    /* turbine hall: panel walls, tall steel windows, ridge vent, coloured roof strip */
    P(b, 2.55, -.75, HP, () => {
      hall(b, 6.0, 2.5, 2.7, .55, RC, RSH, { ov: .14, p: .34 }); b.box(6.08, .5, 2.58, 0, .25, 0, RC2); for (const s of [-1, 1]) for (let i = 0; i < 7; i++) b.at(-2.85 + i * .95, 0, s * 1.25, s > 0 ? 0 : PI, () => fin(b, .2, 2.7, .22, .1, 0, RC2));
      for (const s of [-1, 1]) b.at(0, 0, s * 1.25, s > 0 ? 0 : PI, () => { for (let i = 0; i < 6; i++) { b.box(.62, 1.5, .06, -2.37 + i * .95, 1.6, .02, 'd', { bevel: 0 }); for (let k = 0; k < 3; k++) b.box(.54, .42, .05, -2.37 + i * .95, 1.12 + k * .48, .045, (i + k * 2) % 3 ? GL : LIT, { bevel: 0 }); } });
      for (const s of [-1, 1]) { const [y, z, rx] = onRoof(2.5, 2.7, .55, .82, s); b.box(5.0, .06, .72, 0, y + .06, z, 't', { rx, rough: .8 }); } b.box(5.2, .3, .5, 0, 3.36, 0, STL2); b.box(5.3, .08, .68, 0, 3.55, 0, STL); b.at(-3.0, 0, 0, -HP, () => { roll(b, 1.3, 1.8); });
    });
    /* circulating mains, transformers, busbar gantry */
    for (const [x, r] of [[.05, .24], [.62, .24]]) pipe(b, [[x - 1.0, G + .5, 0], [x - .4, G + .5, .75], [1.35, G + .5, .75 + (x > .3 ? .55 : 0)]], r, x > .3 ? RUS : 0x9da3a4, { ring: .6, ringCol: 'd', seg: 10 });
    b.box(4.6, .04, 2.1, -1.35, G + .02, 2.75, 0x6a6660, { rough: 1 }); for (const x of [-2.9, -1.3]) P(b, x, 2.45, 0, () => { b.box(1.05, .9, .8, 0, .55, 0, STL); for (let i = 0; i < 6; i++) for (const s of [-1, 1]) b.box(.05, .7, .18, -.42 + i * .17, .55, s * .48, STL2, { bevel: 0 }); b.cyl(.16, .9, 0, 1.2, -.18, STL2, { rz: HP, seg: 8 }); for (let i = 0; i < 3; i++) { const q = -.32 + i * .32; b.lathe([[.05, 0], [.11, .06], [.05, .12], [.11, .18], [.05, .24], [.1, .3], [.03, .42]], q, 1.0, .16, 0x8c4a35, { axis: 'y', seg: 7 }); } });
    for (const x of [-3.7, .75]) P(b, x, 3.45, 0, () => { b.at(0, 0, 0, 0, () => lattice(b, 3.4, .42, .26, 6, STL)); }); bar(b, [-3.7, G + 3.3, 3.45], [.75, G + 3.3, 3.45], .2, .2, STL); for (let i = 0; i < 3; i++) { const x = -2.9 + i * 1.2; b.lathe([[.03, 0], [.1, .08], [.04, .16], [.1, .24], [.04, .32], [.1, .4], [.03, .5]], x, G + 2.7, 3.45, 0x8c4a35, { axis: 'y', seg: 7 }); rod(b, [x, G + 2.7, 3.45], [x < -2 ? -2.9 : -1.3, G + 1.4, 2.6], .02, 'k', 3); }
    P(b, 3.4, 3.4, 0, () => light(b, 3.4)); b.meta.h = 7; b.meta.smoke = [[cx, G + H + .2, cz]];
  },
  depot(b) {
    /* three concrete barrel vaults side by side, goods line in front with a diesel and its wagons */
    const w = 3.02, h = 2.5, L = 5.0, z0 = -2.15, wall = 1.15;
    for (let i = 0; i < 3; i++) P(b, (i - 1) * (w + .1), z0, 0, () => {
      const c = i === 1 ? 't' : i ? RSH : STL; b.ext([[-w / 2, 0], ...arc(w, h - wall, 12).reverse().map(q => [q[0], q[1] + wall]), [w / 2, 0]], L - .3, 0, 0, 0, RC, { bevel: 0, crease: .9, rough: .93, ry: -HP }); b.at(0, wall, 0, HP, () => { shell(b, w + .1, h - wall + .08, .07, L + .1, c, { rough: .8 }); for (let k = 0; k <= 6; k++) spanel(b, w + .1, h - wall + .08, .12, (k / 6 - .5) * L, k % 6 ? (i === 1 ? 't' : STL2) : RC2, 0, PI, k % 6 ? .07 : .12); });
      b.at(0, 0, L / 2 - .15, 0, () => { b.box(2.0, 1.75, .08, 0, .88, 0, 'k'); const o = i === 1; for (const s of [-1, 1]) { b.box(o ? .8 : 1.0, 1.7, .12, s * (o ? 1.0 : .5), .86, .07, o ? STL : RUS); for (const y of [.3, .85, 1.4]) b.box(o ? .8 : 1.0, .08, .06, s * (o ? 1.0 : .5), y, .15, STL2, { bevel: 0 }); } b.box(2.5, .1, .14, 0, 1.78, .1, STL2); b.box(.9, .4, .05, 0, 2.08, .02, i % 2 ? GL : LIT, { bevel: 0 }); });
      hi(b, 0, h + .02, -1.4, 0, () => vent(b, .22, .4)); hi(b, 0, h + .02, 1.2, 0, () => vent(b, .22, .4));
    });
    /* loading platform with goods on it */
    b.box(9.5, .55, 1.5, 0, G + .27, 1.1, RC2); b.box(9.5, .06, 1.55, 0, G + .56, 1.1, RC, { rough: .95 }); b.box(9.5, .03, .12, 0, G + .6, 1.78, YEL, { bevel: 0 }); const F = G + .59; for (const [x, z, k] of [[-4.1, 1.0, 0], [-3.2, 1.2, 1], [2.7, 1.1, 1], [3.7, 1.0, 0], [4.35, 1.3, 1]]) b.at(x, F, z, x, () => { b.box(.7, .5, .8, 0, .25, 0, k ? OLV : 0x9a7a4a); for (const q of [-.22, .22]) b.box(.72, .52, .06, 0, .25, q, k ? 'd' : 0x6f5628, { bevel: 0 }); }); hi(b, .9, F, .95, .3, () => { for (let k = 0; k < 3; k++) b.cyl(.17, 1.4, (k % 2) * .19 - .1 + (k === 2 ? -.1 : 0), .17 + (k === 1 ? .3 : 0), k === 0 ? -.2 : k === 2 ? .2 : 0, RUS, { rz: HP, seg: 8 }); });
    /* track, loco, covered wagon, flat with a shrouded load */
    b.box(9.7, .06, 1.9, 0, G + .02, 3.0, 0x5d5850, { rough: 1 }); for (let i = 0; i < 19; i++) b.box(.2, .07, 1.7, -4.6 + i * .51, G + .07, 3.0, i % 3 ? WOOD : RC2, { bevel: 0 }); for (const s of [-1, 1]) b.box(9.7, .1, .08, 0, G + .15, 3.0 + s * .55, 'm', { bevel: 0 });
    const bogie = x => { for (const q of [-.35, .35]) for (const s of [-1, 1]) b.cyl(.2, .1, x + q, .2, s * .55, 'm', { rx: HP, seg: 10 }); for (const s of [-1, 1]) b.box(1.1, .16, .1, x, .24, s * .66, 'd'); };
    b.at(-2.75, G + .2, 3.0, 0, () => { bogie(-1.15); bogie(1.15); b.box(3.9, .22, 1.2, 0, .5, 0, 'd'); b.box(2.6, 1.05, 1.12, .55, 1.1, 0, 0x2f5a44); b.box(2.7, .1, 1.2, .55, 1.66, 0, STL2); b.box(1.0, 1.45, 1.24, -1.25, 1.3, 0, 0x2f5a44); b.box(1.1, .1, 1.34, -1.25, 2.06, 0, 't'); b.box(.3, .8, 1.1, -1.86, .98, 0, 0x2f5a44); b.box(4.0, .16, 1.26, 0, .82, 0, 0xd9b24a, { bevel: 0 }); for (const s of [-1, 1]) { b.box(.62, .5, .05, -1.25, 1.66, s * .625, GL, { bevel: 0 }); for (let k = 0; k < 5; k++) b.box(.3, .5, .05, -.35 + k * .45, 1.22, s * .57, 'd', { bevel: 0 }); } b.box(.05, .46, 1.0, -1.76, 1.68, 0, GL, { bevel: 0 }); b.box(.06, .14, .3, -2.03, 1.1, 0, lamp(0xfff0c8), { bevel: 0 }); b.cyl(.2, .2, .6, 1.8, 0, 'd', { seg: 8 }); b.cyl(.34, .08, 1.35, 1.74, 0, 'k', { seg: 12 }); });
    b.at(1.05, G + .2, 3.0, 0, () => { bogie(-.9); bogie(.9); b.box(3.0, .18, 1.2, 0, .5, 0, 'd'); b.box(2.9, 1.35, 1.2, 0, 1.25, 0, RUS2); for (let i = 0; i < 9; i++) b.box(.06, 1.35, 1.26, -1.4 + i * .35, 1.25, 0, RUS, { bevel: 0 }); b.at(0, 1.9, 0, HP, () => b.ext(arc(1.3, .26, 8), 3.0, 0, 0, 0, STL2, { bevel: 0, crease: .9, ry: HP })); for (const s of [-1, 1]) b.box(.8, 1.1, .06, 0, 1.2, s * .64, RUS); });
    b.at(3.95, G + .2, 3.0, 0, () => { bogie(-.5); bogie(.5); b.box(1.8, .2, 1.2, 0, .5, 0, 'd'); b.at(0, .6, 0, HP, () => b.ext([[-.8, 0], [.8, 0], [.7, .5], [.3, .75], [.2, 1.0], [-.45, 1.0], [-.7, .55]], 1.0, 0, 0, 0, 'p', { bevel: .08 })); });
    P(b, -4.65, .1, 0, () => light(b, 3.8)); P(b, 4.4, 4.45, 0, () => light(b, 3.8)); b.box(.12, 1.7, .12, 2.9, G + .85, 4.5, 'd'); b.box(.3, .6, .1, 2.9, G + 1.8, 4.5, 'k'); b.cyl(.09, .04, 2.9, G + 1.95, 4.57, lamp(0xff3020), { rx: HP, seg: 8 }); b.meta.h = 3.4;
  },
  tech(b) {
    /* early-warning radar: truncated pyramid with a round array on every face */
    const zc = -.7, W = 6.3, H = 5.1, ix = 1.65, L = Math.atan2(ix, H), FL = Math.hypot(ix, H); batter(b, 7.3, 6.7, .5, .06, .06, 0, G, zc + .05, RC2); batter(b, W, W - .3, H, ix, ix, 0, G + .5, zc, RP); const T = G + .5 + H, d2 = (W - .3) / 2;
    /* corner posts and seams */
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) rod(b, [sx * (W / 2 - .02), G + .5, zc + sz * (d2 - .02)], [sx * (W / 2 - ix), T, zc + sz * (d2 - ix)], .11, RC2, 6);
    for (let k = 0; k < 4; k++) b.at(0, G + .5, zc, k * HP, () => b.at(0, 0, k % 2 ? W / 2 : d2, [-L, 0, 0], () => {
      for (const y of [.12, FL - .18]) b.box((W - .1) - 2 * ix * y / H, .14, .1, 0, y, .02, RC2); if (k === 2) { for (const x of [-1.4, 0, 1.4]) b.box(1.0, 1.4, .1, x, 1.0, .02, STL2); for (let i = 0; i < 6; i++) b.box(3.9, .06, .06, 0, .5 + i * .22, .08, STL, { bevel: 0 }); return; }
      const cy = 2.42, r = 1.62; b.cyl(r + .2, .16, 0, cy, .05, STL2, { rx: HP, seg: 32 }); b.lathe([[r, .1], [r + .24, .1], [r + .24, .17], [r, .2]], 0, cy, 0, k ? STL : 't', { seg: 32 }); b.cyl(r, .06, 0, cy, .13, 0xd8d6c8, { rx: HP, seg: 32, rough: .6 }); for (let i = -5; i <= 5; i++) { const q = i * .29, m = Math.sqrt(r * r - q * q) * 2 - .06; b.box(m, .025, .03, 0, cy + q, .165, 0x9a9a8e, { bevel: 0 }); b.box(.025, m, .03, q, cy, .165, 0x9a9a8e, { bevel: 0 }); }
      for (const s of [-1, 1]) { b.box(.62, .62, .1, s * 2.08, .72, .04, STL2); b.box(.5, .5, .06, s * 2.08, .72, .1, 0xd8d6c8); } if (!k) { b.box(.8, 1.1, .3, 0, .4, .05, RC2); b.box(.6, .9, .1, 0, .36, .2, RUS); }
    }));
    /* roof in the owner's colour, plant, spinning search radar, whips */
    const w2 = W - ix * 2; b.box(w2 + .3, .24, w2 + .05, 0, T + .06, zc, RC2); b.box(w2 - .1, .06, w2 - .35, 0, T + .2, zc, 't', { rough: .8 }); hi(b, 0, T + .22, zc, 0, () => { b.box(1.2, .4, 1.2, 0, .2, 0, STL); b.cyl(.34, .3, 0, .5, 0, STL2, { seg: 10 }); }); for (const [x, z] of [[-1.2, -1.1], [1.2, -1.1]]) whip(b, x, T + .2, zc + z, 1.9);
    b.part('radar', [0, T + .85, zc]); hi(b, 0, T + .85, zc, 0, () => { b.cyl(.1, .3, 0, .1, 0, 'm', { seg: 8 }); b.box(2.0, .5, .16, 0, .48, 0, STL); b.box(1.9, .4, .04, 0, .48, .1, 0xd8d6c8, { bevel: 0 }); b.box(2.02, .1, .18, 0, .78, 0, RUS); }); b.part('body');
    /* laboratory wing and cooling plant along the front */
    P(b, -2.4, 3.15, 0, () => { b.box(2.7, 1.35, 1.2, 0, .68, 0, RC); b.box(2.8, .16, 1.3, 0, 1.4, 0, RC2); b.box(2.5, .05, 1.0, 0, 1.49, 0, BIT); b.at(0, 0, .6, 0, () => grid(b, 5, 1, .5, 1, .8, .36, .5, { frame: WHT, lit: 3 })); }); for (const x of [1.2, 2.3, 3.4]) P(b, x, 3.3, 0, () => { b.cyl(.44, .9, 0, .45, 0, STL, { seg: 14 }); b.cyl(.36, .06, 0, .9, 0, 'k', { seg: 12 }); b.box(.7, .05, .08, 0, .94, 0, STL2, { bevel: 0 }); b.box(.08, .05, .7, 0, .94, 0, STL2, { bevel: 0 }); }); pipe(b, [[.75, G + .3, 3.3], [.2, G + .3, 2.8], [.2, G + .3, 2.3]], .12, RUS, { ringCol: RUS2 });
    b.meta.h = 6.8;
  },
  heavy(b) {
    /* defence plant: riveted hall with a raised monitor, blast furnace with its skip hoist, hot stoves, gas holder */
    const x0 = 1.25, z0 = -2.3, W = 8.9, D = 6.6, E = 3.4; P(b, x0, z0, 0, () => {
      b.box(W, E, D, 0, E / 2, 0, STL); b.box(W + .14, .7, D + .14, 0, .35, 0, RC2); for (const s of [-1, 1]) for (let i = 0; i < 8; i++) { b.box(.22, E, .2, -W / 2 + .11 + i * (W - .22) / 7, E / 2, s * (D / 2 + .05), STL2); } for (const s of [-1, 1]) for (let i = 0; i < 5; i++) b.box(.2, E, .22, s * (W / 2 + .05), E / 2, -D / 2 + .3 + i * 1.5, STL2);
      for (const s of [-1, 1]) corr(b, W + .3, 2.35, 0, E + .42, s * 2.28, s > 0 ? RSH : STL2, { rx: s * .33, p: .4 }); b.at(0, 0, 0, 0, () => b.ext([[-D / 2, E], [D / 2, E], [1.1, E + .72], [-1.1, E + .72]], W - .1, 0, 0, 0, STL2, { bevel: 0 }));
      b.box(W - .5, 1.3, 2.1, 0, E + 1.2, 0, STL2); for (const s of [-1, 1]) for (let i = 0; i < 9; i++) b.box(.72, .7, .06, -3.68 + i * .92, E + 1.3, s * 1.07, i % 3 === 1 ? GL : LIT, { bevel: 0 }); b.box(W - .2, .16, 2.6, 0, E + 1.92, 0, STL); b.box(W - 1.6, .06, 2.1, 0, E + 2.03, 0, 't', { rough: .8 }); for (const x of [-3.7, 3.7]) hi(b, x, E + 2.0, 0, 0, () => vent(b, .3, .5));
      /* casting bays, glowing */
      for (const [x, g] of [[-2.7, 1], [.15, 0], [3.0, 1]]) b.at(x, 0, D / 2 + .08, 0, () => { b.box(2.2, 2.5, .08, 0, 1.25, 0, 'k'); b.box(2.5, .24, .3, 0, 2.6, .1, RUS2); for (const s of [-1, 1]) b.box(.2, 2.6, .3, s * 1.2, 1.3, .1, RUS2); if (g) { b.box(1.9, .9, .05, 0, .5, .06, HOT, { bevel: 0 }); b.box(2.0, 1.0, .1, 0, 1.9, .1, RUS); for (let k = 0; k < 4; k++) b.box(2.0, .06, .06, 0, 1.5 + k * .25, .17, RUS2, { bevel: 0 }); } else { for (const s of [-1, 1]) b.box(1.02, 2.4, .12, s * .53, 1.22, .08, RUS); studs(b, -.9, .9, 1.7, .17, 8, RUS2); } });
    });
    /* blast furnace: throat, bosh, tuyere ring, inclined hoist, downcomer to the dust catcher */
    const fx = -4.2, fz = 1.2; P(b, fx, fz, 0, () => { b.cyl(1.3, .5, 0, .25, 0, RC2, { seg: 14 }); for (let k = 0; k < 6; k++) b.cyl(.09, 1.6, Math.sin(k * TAU / 6) * 1.05, 1.2, Math.cos(k * TAU / 6) * 1.05, STL2, { seg: 6 }); b.lathe([[.72, .5], [.72, 1.5], [1.02, 2.1], [1.02, 2.7], [.66, 5.3], [.66, 5.9], [.36, 6.5], [.36, 6.8]], 0, 0, 0, RUS, { axis: 'y', seg: 18, crease: .5 }); for (const [y, r] of [[2.7, 1.08], [3.6, .95], [4.5, .83], [5.3, .74]]) b.cyl(r, .14, 0, y, 0, RUS2, { seg: 18 }); b.torus(1.2, .14, 0, 1.75, 0, STL, { rx: HP, seg: 18 }); b.cyl(1.05, .08, 0, 5.85, 0, STL2, { seg: 14 }); rail(b, [0, 1, 2, 3, 4, 5, 6].map(k => [Math.sin(k * TAU / 6) * 1.0, 5.9, Math.cos(k * TAU / 6) * 1.0]), .45); b.box(.9, .7, .06, 0, .8, .74, HOT, { bevel: 0 }); });
    for (const s of [-1, 1]) { bar(b, [fx + s * .3, G + .2, 5.6], [fx + s * .3, G + 6.9, fz + .2], .1, .3, STL); } for (let i = 1; i < 10; i++) { const t = i / 10; b.box(.7, .08, .12, fx, G + .2 + 6.7 * t, 5.6 + (fz + .2 - 5.6) * t, STL2, { bevel: 0 }); } b.at(fx, G + 3.9, 3.35, [.99, 0, 0], () => b.box(.52, .5, .8, 0, .15, 0, RUS2)); for (const z of [3.9]) for (const s of [-1, 1]) rod(b, [fx + s * .5, G, z], [fx + s * .3, G + 2.7, z], .07, STL2, 5);
    pipe(b, [[fx, G + 6.7, fz], [fx, G + 7.5, fz], [fx - .1, G + 7.5, fz - .8], [fx - .2, G + 4.6, -1.0]], .24, STL, { ring: .8, ringCol: STL2, seg: 10 }); P(b, fx - .2, -1.05, 0, () => { b.lathe([[.2, .5], [.62, 1.3], [.62, 3.2], [.2, 4.0]], 0, 0, 0, STL, { axis: 'y', seg: 14, crease: .6 }); for (let k = 0; k < 4; k++) rod(b, [Math.sin(k * HP + .78) * .55, 0, Math.cos(k * HP + .78) * .55], [Math.sin(k * HP + .78) * .55, 1.5, Math.cos(k * HP + .78) * .55], .06, STL2, 5); });
    for (let i = 0; i < 3; i++) P(b, -4.65 + (i % 2) * .05, -2.75 - i * 1.15, 0, () => { b.lathe([[.5, 0], [.5, 4.2], [.4, 4.6], [.2, 4.8], [.001, 4.86]], 0, 0, 0, i % 2 ? STL : RUS, { axis: 'y', seg: 14, crease: .6 }); for (const y of [1, 2.2, 3.4, 4.2]) b.cyl(.53, .09, 0, y, 0, STL2, { seg: 14 }); }); P(b, -3.7, -5.1, 0, () => chimney(b, .42, 8.4, RC));
    /* gas holder in its guide frame */
    P(b, 4.0, 3.75, 0, () => { b.cyl(1.55, .3, 0, .15, 0, RC2, { seg: 22 }); b.lathe([[1.36, .3], [1.36, 1.9], [1.3, 2.0], [.7, 2.22], [.001, 2.3]], 0, 0, 0, STL, { axis: 'y', seg: 22, crease: .7 }); b.lathe([[1.0, 2.13], [1.32, 2.02], [1.32, 2.05], [1.0, 2.18]], 0, 0, 0, 't', { axis: 'y', seg: 22 }); for (let k = 0; k < 8; k++) { const a = k * TAU / 8, q = [Math.sin(a) * 1.52, Math.cos(a) * 1.52], c = a + TAU / 8, q2 = [Math.sin(c) * 1.52, Math.cos(c) * 1.52]; bar(b, [q[0], .2, q[1]], [q[0], 3.1, q[1]], .12, .12, STL2); for (const y of [1.6, 3.05]) bar(b, [q[0], y, q[1]], [q2[0], y, q2[1]], .08, .08, STL2); } });
    /* yard: glowing ingots on a bogie, steel stock */
    b.box(7.4, .04, 4.4, -.2, G + .02, 3.4, YARD, { rough: .95 }); for (const s of [-1, 1]) b.box(.09, .06, 4.6, -1.45 + s * .55, G + .07, 3.3, 'm', { bevel: 0 }); P(b, -1.45, 3.1, 0, () => { b.box(1.3, .2, 2.2, 0, .32, 0, STL2); for (const z of [-.7, .7]) b.cyl(.18, 1.3, 0, .2, z, 'm', { rz: HP, seg: 8 }); for (let i = 0; i < 3; i++) b.box(.9, .4, .42, 0, .62, -.65 + i * .65, HOT); }); P(b, .9, 3.9, 0, () => { for (let i = 0; i < 4; i++) b.box(1.7, .1, 1.5, (i % 2) * .08, .08 + i * .13, (i % 3) * .05, i % 2 ? RUS : STL2); });
    b.meta.h = 7.5; b.meta.smoke = [[-3.7, G + 8.6, -5.1], [fx, G + 7.7, fz]];
  },
  aa(b) {
    /* S-400: four fat tubes standing upright, acquisition radar turning beside them */
    b.box(3.7, .12, 3.7, 0, G + .05, 0, RC2); for (const [x, z, r, L] of [[1.72, .2, HP, 3.0], [.35, -1.74, 0, 2.4], [-1.72, 1.0, HP, 1.5]]) b.at(x, G, z, r, () => { b.ext([[-.22, 0], [.22, 0], [.12, .85], [-.12, .85]], L, 0, 0, 0, RC, { bevel: .03, rough: .95 }); for (let i = 0; i < Math.round(L / .75); i++) b.box(.05, .86, .4, -L / 2 + .37 + i * .75, .42, 0, RC3, { bevel: 0 }); });
    P(b, 1.0, 1.35, HP, () => { b.box(.7, .5, 1.1, 0, .37, 0, OLV4); for (let i = 0; i < 5; i++) b.box(.72, .05, .06, 0, .3 + i * .07, .3, 'k', { bevel: 0 }); b.cyl(.05, .4, .2, .75, -.35, RUS2, { seg: 6 }); b.box(.8, .12, 1.2, 0, .1, 0, 'd'); }); for (const d of [0, .09]) b.tube([[-1.3, G + .16, -1.0], [-1.25 + d, G + .14, .1], [-.6, G + .14, 1.25 + d], [.5, G + .16, 1.35 + d]], .04, 'k', { n: 14, seg: 5 });
    b.part('turret', [0, .3, 0]); b.at(0, 0, -.1, 0, () => { b.lathe([[.001, 0], [.95, 0], [.95, .16], [.7, .3], [.001, .3]], 0, .2, 0, STL2, { axis: 'y', seg: 16 }); b.box(1.7, .22, 1.2, 0, .56, -.1, OLV4); for (const x of [-.38, .38]) for (const z of [-.38, .38]) b.at(x, .6, z - .1, 0, () => { b.lathe([[.3, 0], [.34, .06], [.34, .3], [.3, .36], [.3, 2.5], [.35, 2.54], [.35, 2.78], [.28, 2.84], [.001, 2.86]], 0, 0, 0, OLV4, { axis: 'y', seg: 14, crease: .5, rough: .6 }); for (const y of [.95, 1.7]) b.cyl(.33, .1, 0, y, 0, 'd', { seg: 14 }); b.cyl(.31, .28, 0, 2.2, 0, 't', { seg: 14 }); b.cyl(.2, .04, 0, 2.87, 0, 'd', { seg: 10 }); });
      bar(b, [0, .6, -.1], [0, 3.1, -.1], .16, .16, 'd'); for (const y of [1.2, 2.3]) { b.box(1.3, .1, .1, 0, y, -.1, 'd'); b.box(.1, .1, 1.3, 0, y, -.1, 'd'); } for (const s of [-1, 1]) rod(b, [s * .75, .62, -.7], [s * .3, 1.9, -.75], .06, 's', 6); b.at(0, .72, .72, [-.2, 0, 0], () => { b.box(1.1, .72, .14, 0, .35, 0, OLV4); b.box(.96, .58, .05, 0, .35, .09, 0x9fa694, { bevel: 0 }); }); }); b.part('body');
    P(b, -1.35, -1.35, 0, () => { b.box(.7, .5, .7, 0, .3, 0, OLV4); lattice(b, 2.2, .4, .3, 4, STL); }); b.part('radar', [-1.35, G + 2.25, -1.35]); hi(b, -1.35, G + 2.25, -1.35, 0, () => { b.cyl(.1, .24, 0, .1, 0, 'm', { seg: 8 }); b.at(0, .2, 0, [-.2, 0, 0], () => { b.box(1.25, .8, .16, 0, .42, 0, OLV4); b.box(1.12, .68, .04, 0, .42, .1, 0x9fa694, { bevel: 0 }); b.box(1.12, .68, .04, 0, .42, -.1, 'd', { bevel: 0 }); }); }); b.part('body');
    b.meta.muzzle = [.38, 3.5, .2]; b.meta.muzzle2 = [-.38, 3.5, .2]; b.meta.recoil = 0; b.meta.h = 3.7;
  },
  turret(b) {
    /* cast tank turret with a long 100 mm gun set on a battered concrete ring */
    b.lathe([[1.92, 0], [1.88, .3], [1.5, 1.2], [1.25, 1.25], [1.25, .8], [.001, .8]], 0, G, 0, RC, { axis: 'y', seg: 8, crease: .3, rough: .95 }); for (let k = 0; k < 8; k++) { const a = (k + .5) * TAU / 8; b.box(.36, .2, .3, Math.sin(a) * 1.38, G + 1.3, Math.cos(a) * 1.38, RC2, { ry: a }); } for (const k of [3, 4.0, 5]) b.at(0, G, 0, k * TAU / 8 + .39, () => { b.at(0, 0, 1.72, 0, () => { for (let i = 0; i < 3; i++) b.cyl(.1, 1.1, 0, .12 + i * .19, .08 - i * .02, WOOD, { rz: HP, seg: 6 }); }); }); for (const k of [7, 0, 1]) b.at(0, G, 0, k * TAU / 8 + .39, () => b.at(0, .62, 1.6, [-.4, 0, 0], () => { b.box(.7, .5, .12, 0, 0, 0, STL2); studs(b, -.27, .27, .17, .07, 3); studs(b, -.27, .27, -.17, .07, 3); }));
    const Y = .42; b.part('turret', [0, .95 + Y, 0]); b.at(0, Y, 0, 0, () => { b.lathe([[.001, 0], [1.08, 0], [1.14, .16], [1.05, .42], [.8, .68], [.45, .82], [.001, .86]], 0, .9, 0, 'p', { axis: 'y', seg: 20, crease: 1, sy: 1 }); b.lathe([[.98, .5], [.985, .56], [.81, .72], [.46, .86], [.001, .9]], 0, .9, 0, 't', { axis: 'y', seg: 20, crease: 1, rough: .6 }); whip(b, .35, 1.7, -.55, 1.7); b.cyl(1.12, .07, 0, .92, 0, 'd', { seg: 20 }); b.box(.75, .5, .4, 0, 1.28, .95, 'p'); b.cyl(.3, .26, -.42, 1.72, -.2, 'p', { seg: 12 }); b.cyl(.22, .06, -.42, 1.87, -.2, 'd', { seg: 10 }); b.cyl(.27, .12, .42, 1.7, -.25, 'p', { seg: 12 }); for (const s of [-1, 1]) for (let i = 0; i < 3; i++) b.at(0, 1.22, 0, s * (.5 + i * .34), () => b.at(0, 0, 1.12, [-.35, 0, 0], () => b.box(.34, .36, .1, 0, 0, 0, OLV4))); b.at(0, 0, 0, 0, () => { for (let k = 0; k < 5; k++) { const a = PI + (k - 2) * .42; b.box(.42, .3, .2, Math.sin(a) * 1.13, 1.2, Math.cos(a) * 1.13, k % 2 ? OLV : 'd', { ry: a }); } }); b.cyl(.13, .2, .55, 1.62, .5, 'd', { rx: HP, seg: 10 }); b.cyl(.11, .02, .55, 1.62, .61, lamp(0xfff0c8), { rx: HP, seg: 10 }); for (const s of [-1, 1]) for (let i = 0; i < 2; i++) rod(b, [s * (.98 - i * .14), 1.3 + i * .14, .45], [s * (1.08 - i * .14), 1.4 + i * .14, .72], .06, 'd', 6); });
    b.part('barrel', [0, 1.3 + Y, 1.0], 'turret'); b.at(0, Y, 0, 0, () => { b.lathe([[.17, 0], [.17, .3], [.1, .36], [.09, 1.5], [.14, 1.54], [.14, 1.85], [.085, 1.9], [.08, 2.75], [.13, 2.78], [.13, 3.05], [.07, 3.05]], 0, 1.3, 1.05, 'p', { seg: 12, crease: .5 }); b.box(.3, .3, .1, 0, 1.3, 1.17, 'd'); }); b.part('body');
    b.meta.muzzle = [0, 1.3 + Y, 4.1]; b.meta.recoil = .3; b.meta.h = 2.4;
  },
  super(b) {
    /* missile silo with its armoured lid thrown back, command bunker and a loader truck */
    const px = -1.5, pz = -1.5, R = 1.75, C = [0x4a5a45, 0, 0, .1, 0, .6]; b.box(11.4, .05, 11.4, 0, G + .02, 0, YARD, { rough: .95 }); for (let i = -2; i <= 2; i++) for (const r of [0, HP]) b.box(11.4, .012, .06, r ? i * 2.3 : 0, G + .05, r ? 0 : i * 2.3, RC3, { ry: r, bevel: 0 });
    P(b, px, pz, 0, () => {
      b.lathe([[3.9, 0], [3.9, .06], [3.3, .06], [3.3, 0]], 0, .05, 0, 't', { axis: 'y', seg: 40, rough: .8 }); b.lathe([[3.1, 0], [2.6, .62], [R + .28, .7], [R + .28, .66], [R, .66], [R, -.4]], 0, 0, 0, RC, { axis: 'y', seg: 32, crease: .3, rough: .95 }); b.lathe([[R + .3, .69], [R + .3, .8], [R + .02, .8], [R + .02, .2]], 0, 0, 0, STL, { axis: 'y', seg: 32, crease: .4 }); for (let k = 0; k < 16; k++) { const a = k * TAU / 16; b.cyl(.07, .06, Math.sin(a) * (R + .16), .83, Math.cos(a) * (R + .16), STL2, { seg: 6 }); if (k % 2) b.box(.18, .1, .06, Math.sin(a) * (R - .02), .55, Math.cos(a) * (R - .02), lamp(0xffa040), { ry: a, bevel: 0 }); }
      for (let k = 0; k < 8; k++) b.at(0, 0, 0, k * TAU / 8 + .39, () => b.ext([[2.3, 0], [3.35, 0], [2.6, .72], [2.3, .72]], .34, 0, 0, 0, RC2, { bevel: .03 })); b.cyl(R - .02, .04, 0, .12, 0, 'k', { seg: 28 });
      /* the missile in its shaft */
      b.at(0, .05, 0, 0, () => { missile(b, .92, 4.3, C, { nose: 2.4, fins: 0, seg: 24, bands: [[1.0, .16, WHT], [1.7, .1, 'k'], [1.86, .1, 'k']] }); for (let k = 0; k < 4; k++) b.at(0, .5, 0, k * HP, () => b.box(.3, .24, .85, 0, .1, 1.32, STL2)); });
      /* lid: steel-faced plug on two arms, held open by rams */
      const hz = -2.35, hy = .75, A = -1.92; b.at(0, hy, hz, [A, 0, 0], () => { b.cyl(R + .42, .5, 0, .42, 2.35, RC, { seg: 8, ry: .39, rough: .95 }); b.cyl(R + .5, .2, 0, .12, 2.35, STL, { seg: 8, ry: .39 }); b.cyl(R - .08, .34, 0, -.1, 2.35, STL2, { seg: 28 }); b.cyl(R - .5, .1, 0, -.3, 2.35, 't', { seg: 28 }); b.cyl(.4, .1, 0, -.36, 2.35, STL2, { seg: 14 }); for (let k = 0; k < 12; k++) b.cyl(.06, .06, Math.sin(k * TAU / 12) * 1.46, -.29, 2.35 + Math.cos(k * TAU / 12) * 1.46, STL, { seg: 6 }); for (const s of [-1, 1]) { b.box(.4, .42, 3.6, s * 1.05, .75, 1.7, STL); b.cyl(.34, .5, s * 1.05, .4, 0, STL2, { rz: HP, seg: 12 }); } b.box(2.6, .3, .3, 0, .82, 3.3, STL); });
      for (const s of [-1, 1]) { b.box(.7, 1.1, .9, s * 1.05, .5, hz - .1, RC2); rod(b, [s * 2.15, .4, -.9], [s * 1.95, 2.3, -2.3], .15, STL2, 10); rod(b, [s * 1.95, 2.3, -2.3], [s * 1.75, 3.35, -3.05], .09, 0xc9cdcc, 8); }
    });
    /* command post: battered block with a slit, earth against its back */
    P(b, 3.8, -3.0, 0, () => { batter(b, 3.5, 4.6, 1.9, .5, .5, 0, 0, 0, RC); batter(b, 1.9, 2.2, .9, .2, .2, .1, 1.9, -.3, RC2); b.box(2.3, .16, 2.6, .1, 2.86, -.3, STL2); b.box(2.05, .06, 2.35, .1, 2.96, -.3, 't', { rough: .8 }); b.box(1.6, .26, 1.96, .1, 2.45, -.28, 'k', { bevel: 0 }); b.at(0, 0, 2.3, [-.26, 0, 0], () => { b.box(1.1, 1.3, .3, 0, .6, 0, RC2); b.box(.8, 1.1, .1, 0, .55, .16, RUS); for (const s of [-1, 1]) { b.box(.5, .3, .1, s * 1.1, 1.1, .02, RC3); b.box(.4, .13, .1, s * 1.1, 1.1, .04, 'k', { bevel: 0 }); } }); for (const s of [-1, 1]) b.at(s * 1.72, 0, 0, s * HP, () => { for (const q of [-1.4, 0, 1.4]) fin(b, .4, 1.8, .4, .16, q, RC2, .46); }); whip(b, -.6, 2.95, -1.2, 2.4); whip(b, .8, 2.95, -1.2, 1.7); });
    P(b, 3.9, .7, 0, () => { b.cyl(.75, .5, 0, .25, 0, RC2, { seg: 12 }); b.cyl(.3, 1.0, 0, .9, 0, STL, { seg: 10 }); }); b.part('radar', [3.9, G + 1.4, .7]); hi(b, 3.9, G + 1.4, .7, 0, () => dish(b, 1.0, .8, 0xc9cbc2)); b.part('body');
    /* transporter with the empty canister, fence of teeth, floodlights */
    P(b, 1.4, 4.35, HP, () => { carrier(b, 6.4, 'p', { axles: 4, w: 1.9 }); b.cyl(.66, 4.9, 0, 1.72, -.75, C, { rx: HP, seg: 18 }); for (const z of [-3.1, -1.9, -.5, .8, 1.6]) b.cyl(.71, .14, 0, 1.72, z, STL2, { rx: HP, seg: 18 }); b.cyl(.69, .4, 0, 1.72, 1.2, 't', { rx: HP, seg: 18 }); for (const z of [-2.6, .4]) b.box(1.5, .5, .3, 0, 1.2, z, 'd'); }); for (let i = 0; i < 4; i++) tooth(b, -5.2 + i * .95, 5.3, .5, .8, RC); for (const [x, z] of [[-5.3, -5.3], [5.4, 2.4], [-5.3, 3.2]]) P(b, x, z, 0, () => light(b, 4.4)); pipe(b, [[5.45, G + .3, -.4], [5.45, G + .3, 1.6], [4.4, G + .3, 1.6]], .13, RUS, { ringCol: RUS2 });
    b.meta.h = 5.6;
  },
  intel(b) {
    /* over-the-horizon wall: five lattice masts carrying rows of cage dipoles, a launcher on its cradle in front */
    const zw = -2.7, W = 9.2, H = 7.4, n = 5, at = i => (i / (n - 1) - .5) * (W - .5); b.box(9.6, .3, 1.0, 0, G + .12, zw, RC2);
    for (let i = 0; i < n; i++) { P(b, at(i), zw, 0, () => lattice(b, H - (i % 4 ? 0 : .3), .5, .42, 11, i % 2 ? STL : 0x7d8588)); bar(b, [at(i), G + H * .78, zw - .1], [at(i), G + .1, -4.7], .13, .13, STL); bar(b, [at(i), G + H * .4, zw - .1], [at(i), G + 1.9, -4.1], .09, .09, STL); b.box(.5, .4, .5, at(i), G + .2, -4.6, RC2); b.sph(.09, at(i), G + H + .12, zw, lamp(0xff2a1a), { seg: 6 }); }
    for (let j = 0; j < 7; j++) { const y = G + 1.0 + j * 1.0; bar(b, [-W / 2, y, zw + .24], [W / 2, y, zw + .24], .11, .11, j % 6 ? STL : 0x7d8588); for (let i = 0; i < 9; i++) { const x = -W / 2 + .5 + i * (W - 1) / 8; b.lathe([[.04, -.5], [.21, -.32], [.21, -.09], [.05, -.04], [.05, .04], [.21, .09], [.21, .32], [.04, .5]], x, y, zw + .78, j % 2 ? RUS : 0xb4b9b6, { axis: 'x', seg: 6, crease: .3 }); b.box(.06, .06, .5, x, y, zw + .48, STL2, { bevel: 0 }); } }
    for (let i = 0; i < 26; i++) rod(b, [-W / 2 + i * W / 25, G + .5, zw - .06], [-W / 2 + i * W / 25, G + H - .5, zw - .06], .022, STL2, 3);
    for (let i = 0; i < n - 1; i++) for (const s of [0, 1]) bar(b, [at(i + s), G + .4, zw - .2], [at(i + 1 - s), G + H - .5, zw - .2], .07, .07, STL);
    /* receiver hall */
    P(b, -2.75, 1.8, 0, () => { batter(b, 4.0, 3.4, 1.7, .15, .15, 0, 0, 0, RC); b.box(3.9, .2, 3.3, 0, 1.75, 0, RC2); b.box(3.4, .06, 2.8, 0, 1.87, 0, 't', { rough: .8 }); b.at(0, 0, 1.7, [-.09, 0, 0], () => { grid(b, 4, 1, .85, 1, 1.05, .5, .6, { frame: WHT, lit: 3 }); }); hi(b, -1.0, 1.9, -.7, 0, () => { b.box(.9, .5, .7, 0, .25, 0, STL); }); hi(b, .9, 1.9, .4, -.6, () => dish(b, .75, .8, 0xc9cbc2)); }); for (const x of [-3.9, -2.8, -1.7]) pipe(b, [[x, G + 1.0, .1], [x, G + 1.0, -.9], [x, G + .3, -1.4], [x, G + .3, -2.1]], .09, x < -3 ? RUS : 0x9da3a4, { ringCol: RUS2, seg: 7 });
    /* booster held upright by four folding arms over a flame pit */
    const px = 2.55, pz = 1.95; P(b, px, pz, 0, () => { b.lathe([[2.1, 0], [2.0, .5], [1.1, .5], [1.1, .1], [.001, .1]], 0, 0, 0, RC, { axis: 'y', seg: 20, crease: .3 }); b.lathe([[1.9, .5], [1.9, .53], [1.5, .53], [1.5, .5]], 0, .01, 0, 't', { axis: 'y', seg: 24 }); b.box(1.3, .3, 1.5, 0, .3, 1.9, 'k'); for (let k = 0; k < 4; k++) b.at(0, .5, 0, k * HP + .78, () => { bar(b, [-.22, 0, 1.45], [0, 2.7, .62], .1, .1, STL); bar(b, [.22, 0, 1.45], [0, 2.7, .62], .1, .1, STL); for (const y of [.3, .55, .78]) b.box(.44 * (1 - y), .07, .07, 0, 2.7 * y, 1.45 - .83 * y, STL2, { bevel: 0 }); b.box(.3, .5, .4, 0, .2, 1.5, YEL); }); });
    b.part('rocket'); P(b, px, pz, 0, () => { b.lathe([[.3, .5], [.36, .6], [.36, 3.6], [.3, 3.75], [.3, 4.6], [.42, 4.85], [.42, 5.6], [.3, 6.0], [.12, 6.4], [.05, 6.5], [.04, 7.0], [.001, 7.0]], 0, 0, 0, 0xc4c8c2, { axis: 'y', seg: 16, rough: .5, metal: .2 }); b.cyl(.37, .5, 0, 3.4, 0, 'd', { seg: 16 }); b.cyl(.43, .3, 0, 5.3, 0, 0xd8762c, { seg: 16 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { b.lathe([[.22, 0], [.29, .1], [.28, .9], [.14, 2.3], [.02, 2.9]], 0, .5, .56, 0xc4c8c2, { axis: 'y', seg: 10, rough: .5, metal: .2 }); b.cyl(.295, .3, 0, .75, .56, 0xd8762c, { seg: 10 }); }); }); b.part('body');
    P(b, 4.5, 4.5, 0, () => light(b, 4)); P(b, -4.5, 4.5, 0, () => light(b, 4)); b.meta.h = 7.4; b.meta.pad = [px, G + .5, pz];
  },
  bunker(b) {
    /* log dugout under a turf-and-earth roof with an armoured cupola */
    const E1 = 0x6e6247, E2 = 0x59603a; b.lathe([[1.94, 0], [1.75, .5], [1.35, .98], [.8, 1.18], [.001, 1.22]], 0, G, -.1, E1, { axis: 'y', seg: 12, crease: .6, rough: 1 }); b.lathe([[1.4, .98], [.85, 1.22], [.001, 1.27]], 0, G, -.1, E2, { axis: 'y', seg: 11, crease: .8, rough: 1 });
    P(b, 0, 1.42, 0, () => { b.box(2.7, .34, .5, 0, .62, 0, 'k'); for (let i = 0; i < 3; i++) b.cyl(.13, 3.1, 0, .14 + i * .22 * (i < 2 ? 1 : 0) + (i === 2 ? .74 : 0), .22 - (i === 2 ? .02 : 0), i % 2 ? WOOD : 0x7a6044, { rz: HP, seg: 7 }); for (let i = 0; i < 9; i++) b.cyl(.13, 1.2, -1.2 + i * .3, 1.06, .02, i % 2 ? WOOD : 0x7a6044, { rx: HP, seg: 7 }); for (const s of [-1, 1]) b.cyl(.14, 1.0, s * 1.45, .5, .3, WOOD, { seg: 7 }); });
    b.at(0, G, 1.82, 0, () => bagWall(b, 2.6, 2)); for (const s of [-1, 1]) P(b, s * 1.72, 1.05, s * 1.1, () => bagWall(b, 1.2, 3));
    b.at(0, G + 1.1, -.35, 0, () => { b.cyl(.85, .24, 0, .1, 0, RC2, { seg: 12 }); b.lathe([[.68, 0], [.68, .26], [.52, .5], [.25, .62], [.001, .64]], 0, .2, 0, STL, { axis: 'y', seg: 14, metal: .5, rough: .5, crease: .8 }); b.box(.7, .11, .2, 0, .4, .6, 'k', { bevel: 0 }); rod(b, [0, .4, .5], [0, .42, 1.35], .045, 'm', 6); b.cyl(.36, .05, 0, .82, 0, 't', { seg: 12 }); }); b.cyl(.07, .8, 1.0, G + 1.3, -.9, RUS2, { seg: 6 }); b.cyl(.12, .06, 1.0, G + 1.74, -.9, RUS2, { seg: 6 }); whip(b, -1.0, G + 1.0, -.9, 1.6); 
    b.meta.h = 2.1;
  },
  tower(b) {
    /* hyperboloid lattice after Shukhov with an armoured cabin on top */
    const H = 4.6, r0 = 1.62, r1 = .86, n = 10, tw = 1.75, at = (a, t, s) => { const p = [Math.sin(a) * r0, Math.cos(a) * r0], q = [Math.sin(a + s * tw) * r1, Math.cos(a + s * tw) * r1]; return [p[0] + (q[0] - p[0]) * t, G + .15 + H * t, p[1] + (q[1] - p[1]) * t]; };
    b.lathe([[1.4, 0], [1.88, 0], [1.88, .22], [1.4, .22]], 0, G, 0, RC2, { axis: 'y', seg: 16, crease: .3 }); for (let k = 0; k < n; k++) for (const s of [-1, 1]) rod(b, at(k * TAU / n, 0, s), at(k * TAU / n, 1, s), .055, s > 0 ? STL : RUS, 5); for (const t of [.18, .38, .58, .78, .97]) { const q = at(0, t, 1), r = Math.hypot(q[0], q[2]); b.torus(r, .055, 0, q[1], 0, STL2, { rx: HP, seg: 16 }); }
    b.at(0, G + .1, 0, 0, () => ladder(b, H, .4)); const Y = G + H + .1; b.cyl(1.36, .16, 0, Y + .08, 0, STL2, { seg: 8 }); b.at(0, Y + .16, 0, 0, () => { b.lathe([[1.0, 0], [1.12, .62], [.98, .62], [.98, .98], [1.12, .98], [1.08, 1.3], [.001, 1.3]], 0, 0, 0, 'p', { axis: 'y', seg: 8, crease: .3 }); b.cyl(1.0, .34, 0, .8, 0, 'k', { seg: 8 }); b.lathe([[1.42, 1.26], [1.42, 1.36], [.35, 1.82], [.001, 1.84]], 0, 0, 0, 't', { axis: 'y', seg: 8, crease: .3 }); b.at(0, 1.8, 0, .5, () => { b.cyl(.06, .3, 0, .1, 0, 'm', { seg: 6 }); b.cyl(.24, .3, 0, .34, .06, STL2, { rx: HP - .1, seg: 12 }); b.cyl(.2, .02, 0, .325, .22, lamp(0xfff0c8), { rx: HP - .1, seg: 12 }); }); rod(b, [.2, .8, .9], [.25, .84, 1.7], .04, 'm', 6); }); rail(b, [0, 1, 2, 3, 4, 5, 6, 7, 8].map(k => [Math.sin(k * TAU / 8) * 1.32, Y + .16, Math.cos(k * TAU / 8) * 1.32]), .5, STL);
    b.meta.h = H + 2.4;
  },
  traps(b) {
    /* rows of concrete teeth on a sleeper beam, chipped, with a few steel hedgehogs between */
    for (const [z, o] of [[-1.05, 0], [.95, .5]]) { b.box(3.7, .16, .8, 0, .08, z, RC2, { rough: .95 }); for (let i = 0; i < 3; i++) { const x = -1.25 + i * 1.2 + o * .3; b.lathe([[.62, 0], [.56, .2], [.2, .95], [.13, 1.02], [.001, 1.03]], x, .14, z, i % 2 ? RC : RP, { axis: 'y', seg: 4, crease: .3, ry: .78, rough: .95 }); for (const q of [-.05, .06]) rod(b, [x + q, 1.1, z], [x + q * 2, 1.34, z + q], .018, RUS2, 3); if (i === 1) b.lathe([[.545, .3], [.375, .6], [.36, .6], [.36, .3]], x, .14, z, 't', { axis: 'y', seg: 4, crease: .3, ry: .78 }); } }
    for (const x of [-.65, .85]) b.at(x, 0, -.05, x, () => { bar(b, [-.45, .02, 0], [.45, .8, 0], .13, .13, RUS); bar(b, [.45, .02, 0], [-.45, .8, 0], .13, .13, RUS); bar(b, [0, .02, -.45], [0, .8, .45], .13, .13, RUS2); });
    b.meta.h = 1.2;
  },
};
