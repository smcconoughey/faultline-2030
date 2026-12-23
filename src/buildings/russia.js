import { surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';
import { G, P, rod, bar, rb, arc, corr, shell, spanel, wins, mdoor, roll, vent, ladder, rail, lattice, guys, whip, dish, tyre, bagWall, bagRing, drum, flag, light, chimney, xfmr, lamp, GL, LIT, WARM, ASPH, RED, YEL, WHT, WOOD, GALV, OLV } from '../models_bld.js';
import { hi, batter, fin, crest, hill, boulder, missile, carrier, grid, pipe, tooth, smooth, vn, PADS } from './eastkit.js';

/* raw concrete, bitumen, dull riveted steel, rust */
const RC = 0x8d918f, RC2 = 0x6d7274, RC3 = 0x4d5356, RP = 0xa6a89c, BIT = 0x363a3c, STL = 0x59656a, STL2 = 0x3f484c, RUS = 0x84492a, RUS2 = 0x5c3522, RSH = 0x6b4631, YARD = 0x55585a;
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
    b.box(11.2, .04, 2.9, 0, G + .02, 4.3, YARD, { rough: .9 }); for (const s of [-1, 1]) { for (let i = 0; i < 3; i++) tooth(b, s * (3.3 + i * .95), 5.3, .5, .85, RC); P(b, s * 5.4, 3.6, 0, () => flag(b, 5.0, 1.5)); }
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
    P(b, 2.6, 3.65, 0, () => flag(b, 4.6)); P(b, -.6, 3.7, PI, () => light(b, 3.4)); b.meta.h = 5;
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
    for (const [z, k] of [[-5.55, 0], [-.95, 1]]) P(b, 6.15, z, 0, () => {
      const w = 4.3, h = 2.9, L = 3.3; shell(b, w, h, .42, L, RC, { rough: .93 }); for (const x of [-1.0, 0, 1.0]) spanel(b, w, h, .24, x, RC2, 0, PI, .14); spanel(b, w, h, .72, -.5, 't', .5, PI - .5, .05); spanel(b, w + .1, h, .5, -1.5, RC2, 0, PI, .2);
      b.ext(arc(w - .5, h - .3, 12), .2, L / 2 - .1, 0, 0, RC3, { bevel: 0, crease: .9 }); b.box(L, .03, w - .9, 0, .02, 0, 0x26282a); for (let q = 1; q < 6; q++) { const a = q * PI / 6; b.box(.12, .06, .2, -.9, Math.sin(a) * (h - .5), Math.cos(a) * (w / 2 - .5), lamp(0xffd890)); }
      for (const s of [-1, 1]) { b.at(-1.86, 0, s * (k ? 1.52 : 2.05), -HP, () => { b.box(1.05, 2.0, .2, 0, 1.0, 0, 'p'); for (const q of [.4, 1.0, 1.6]) b.box(1.05, .1, .08, 0, q, .13, STL2, { bevel: 0 }); }); } b.box(.16, .1, w + 1.6, -1.86, .05, 0, 'm'); b.box(.2, .16, w + .6, -1.8, 2.12, 0, STL2);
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
    /* fuel bowser, drums, sock */
    P(b, 5.2, 6.95, HP, () => { carrier(b, 3.4, 'p', { axles: 3, w: 1.2 }); b.cyl(.44, 1.9, 0, 1.42, -.6, RP, { rx: HP, seg: 12 }); b.cyl(.45, .3, 0, 1.42, -.6, 't', { rx: HP, seg: 12 }); }); P(b, 7.4, 2.7, 0, () => { drum(b, 0, 0, RUS); drum(b, -.62, .05, RUS); });
    b.part('sock', [7.6, G + 3.2, 7.4]); b.lathe([[.24, 0], [.2, .4], [.16, .8], [.12, 1.2]], 7.6, G + 3.2, 6.1, 0xff7a20, { seg: 8 }); b.part('body'); b.cyl(.04, 3.2, 7.6, G + 1.6, 7.3, 'm', { seg: 4 });
    b.meta.h = 7; b.meta.flat = true;
  },
};
