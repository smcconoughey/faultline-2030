import { surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';
import { G, P, rod, bar, rb, arc, corr, hall, onRoof, wins, mdoor, roll, vent, ladder, rail, lattice, guys, whip, dish, tyre, bagWall, bagRing, drum, flag, light, crates, net, heap, lamp, GL, LIT, WARM, ASPH, YEL, WHT, WOOD, GALV, OLV } from '../models_bld.js';
import { hi, batter, fin, crest, hipRoof, hill, boulder, pine, portal, horns, banner, missile, carrier, grid, pipe, tooth, smooth, vn, stand, PADS } from './eastkit.js';
import { chunk } from '../units/east_kit.js';
import { carry, m46 } from './guns.js';
import { pongae5, PONGAE_TOP } from './pongae5.js';

/* pastel stucco, glazed green tile, granite, old brick, and the hills it is all dug into */
const PINK = 0xdca893, MINT = 0x9fcab2, CREAM = 0xe6d9b6, TRIM = 0xefeadb, TILE = 0x2c7551, RIDGE = 0x1f5038, GRAN = 0xb9b2a3, GRAN2 = 0x8f897b, OCON = 0x9c9584, OCON2 = 0x7b7567, KRED = 0xb8261e, BRK = 0x99533a, BRK2 = 0x6e3b2b, OLDI = 0x6f4a36, EAR = 0x8c7a56, DOOR = 0x6b2f25;
surf([PINK, MINT, CREAM, TRIM], 'plaster'); surf([TILE], 'tile'); surf([GRAN, GRAN2, OCON, OCON2], 'concrete'); surf([BRK, BRK2], 'brick'); surf([OLDI], 'steel');
/* bump with steep flanks over a rectangle: full height e metres in from each edge */
const bump = (x, z, x0, x1, z0, z1, e, f = e) => smooth(x0, x0 + e, x) * smooth(x1, x1 - e, x) * smooth(z0, z0 + e, z) * smooth(z1, z1 - f, z);
/* square column with a plinth and a cap */
const column = (b, x, z, y, h, w = .3, col = TRIM) => { b.box(w, h, w, x, y + h / 2, z, col); b.box(w + .16, .2, w + .16, x, y + .1, z, GRAN); b.box(w + .16, .14, w + .16, x, y + h - .07, z, col); };
/* Chonma-type hull for yards */
function tankK(b, col, turret = 1) {
  b.ext([[-1.4, .3], [1.1, .3], [1.45, .6], [.95, .8], [-1.4, .8]], .95, 0, 0, 0, col, { bevel: .03 });
  for (const s of [-1, 1]) { b.ext([[-1.5, .45], [-1.2, .06], [1.1, .06], [1.5, .5], [1.35, .7], [-1.4, .7]], .3, s * .64, 0, 0, 'k', { bevel: .03 }); b.box(.36, .05, 2.75, s * .64, .76, -.05, col); for (let i = 0; i < 5; i++) b.cyl(.2, .06, s * .8, .26, -.95 + i * .47, 'd', { rz: HP, seg: 8 }); }
  if (turret) { b.lathe([[.6, 0], [.62, .14], [.46, .34], [.22, .42], [.001, .43]], 0, .82, .05, col, { axis: 'y', seg: 12, crease: 1 }); rod(b, [0, 1.02, .5], [0, 1.2, 2.2], .065, col, 8); b.cyl(.16, .12, -.2, 1.26, -.1, col, { seg: 8 }); }
}

export const KOREA = {
  slab: 0x8d7f61,
  hq(b) {
    /* people's palace: granite terrace, colonnade, two tiers of glazed tile, torch obelisk, plain red banners */
    const z0 = -1.9; batter(b, 11.4, 7.7, .55, .1, .1, 0, G, z0, GRAN2); batter(b, 10.8, 7.1, .5, .08, .08, 0, G + .55, z0, GRAN); const Y = G + 1.05;
    b.box(8.4, 3.1, 4.7, 0, Y + 1.55, z0 - .3, PINK, { rough: .9 }); b.box(8.5, .4, 4.8, 0, Y + .2, z0 - .3, GRAN); b.box(8.7, .34, 5.0, 0, Y + 2.95, z0 - .3, TRIM);
    const fz = z0 + 2.05; b.at(0, Y, fz, 0, () => { for (const x of [-3.55, -2.55, -1.55, 1.55, 2.55, 3.55]) { b.box(.62, 2.1, .06, x, 1.55, .01, TRIM, { bevel: 0 }); b.box(.48, 1.94, .05, x, 1.55, .035, x * x > 9 ? GL : WARM, { bevel: 0 }); b.box(.04, 1.94, .06, x, 1.55, .04, TRIM, { bevel: 0 }); for (const y of [1.1, 1.75]) b.box(.48, .04, .06, x, y, .04, TRIM, { bevel: 0 }); } b.box(2.0, 2.5, .08, 0, 1.28, .02, TRIM); for (const s of [-1, 1]) { b.box(.8, 2.2, .08, s * .43, 1.12, .06, DOOR); b.box(.5, .7, .05, s * .43, 1.55, .1, WARM, { bevel: 0 }); b.box(.05, .4, .06, s * .1, 1.1, .12, YEL); } });
    /* colonnade carrying the eave */
    for (let i = 0; i < 10; i++) if (i < 4 || i > 5) column(b, -4.5 + i, fz + 1.35, Y, 2.95); for (const s of [-1, 1]) { column(b, s * 1.05, fz + 1.35, Y, 2.95, .4); for (let i = 0; i < 4; i++) column(b, s * 4.75, fz + .3 - i * 1.35, Y, 2.95); }
    b.box(10.0, .3, 6.6, 0, Y + 3.1, z0 + .1, TRIM); b.box(10.04, .12, 6.64, 0, Y + 3.0, z0 + .1, 0x4f9a86); for (let i = 0; i < 24; i++) for (const s of [-1, 1]) b.box(.14, .14, .22, -4.72 + i * .41, Y + 3.3, z0 + .1 + s * 3.36, i % 2 ? KRED : 0x4f9a86, { bevel: 0 });
    hi(b, 0, Y + 3.42, z0 + .1, 0, () => hipRoof(b, 11.2, 7.7, 1.9, 6.2, TILE, { ridge: 't', lift: .5 }));
    /* upper hall and its roof */
    const U = Y + 4.45; b.box(5.6, 2.0, 3.0, 0, U + .55, z0 + .1, CREAM, { rough: .9 }); b.box(5.9, .22, 3.3, 0, U + 1.5, z0 + .1, TRIM); for (const s of [-1, 1]) { b.at(0, U + .75, z0 + .1 + s * 1.5, s > 0 ? 0 : PI, () => { for (let i = 0; i < 7; i++) { b.box(.5, .8, .05, -2.25 + i * .75, .1, .01, TRIM, { bevel: 0 }); b.box(.38, .68, .05, -2.25 + i * .75, .1, .03, i % 3 === 1 ? GL : WARM, { bevel: 0 }); } for (let i = 0; i < 8; i++) b.box(.14, 1.2, .16, -2.62 + i * .75, .15, .05, DOOR); }); b.at(s * 2.8, U + .75, z0 + .1, s * HP, () => { for (const q of [-.7, .7]) b.box(.5, .8, .05, q, .1, .02, WARM, { bevel: 0 }); }); }
    hi(b, 0, U + 1.62, z0 + .1, 0, () => hipRoof(b, 7.2, 4.6, 1.6, 3.6, TILE, { ridge: 't', lift: .5 }));
    /* stair, carpet, plaza */
    for (let i = 0; i < 5; i++) b.box(4.2, .22, 1.7 - i * .3, 0, G + .1 + i * .21, 1.55 + (1.7 - i * .3) / 2, GRAN, { bevel: 0 }); b.at(0, G + .62, 2.42, [.58, 0, 0], () => b.box(1.7, .04, 2.0, 0, .03, 0, 't', { rough: .9 })); for (const s of [-1, 1]) { b.box(.4, 1.1, 1.9, s * 2.3, G + .55, 2.35, GRAN2); b.sph(.24, s * 2.3, G + 1.35, 3.0, GRAN, { seg: 8 }); }
    b.box(11.3, .04, 3.9, 0, G + .02, 3.75, GRAN2, { rough: .9 }); for (let i = 0; i < 7; i++) b.box(.05, .012, 3.9, -4.8 + i * 1.6, G + .05, 3.75, OCON2, { bevel: 0 }); b.box(3.0, .03, 2.3, 0, G + .055, 4.55, 't', { rough: .9 });
    for (const s of [-1, 1]) for (const x of [2.55, 3.75]) { b.box(.9, .22, .9, s * x, G + .1, 2.55, GRAN); b.cyl(.36, .5, s * x, G + .42, 2.55, 0x3d5a32, { seg: 8, rt: .7, rough: 1 }); }
    /* torch obelisk, loudspeakers, banners */
    P(b, 4.5, 4.4, 0, () => { batter(b, 1.8, 1.8, .4, .1, .1, 0, 0, 0, GRAN2); batter(b, 1.2, 1.2, .5, .1, .1, 0, .4, 0, GRAN); batter(b, .82, .82, 6.4, .17, .17, 0, .9, 0, TRIM, { r: .1 }); for (let k = 0; k < 4; k++) b.at(0, .9, 0, k * HP, () => bar(b, [0, .1, .42], [0, 6.3, .26], .16, .05, GRAN)); b.cyl(.44, .16, 0, 7.36, 0, GRAN, { seg: 10 }); b.lathe([[.22, 0], [.36, .28], [.4, .34], [.3, .36], [.001, .36]], 0, 7.42, 0, YEL, { axis: 'y', seg: 10, metal: .6, rough: .35 }); b.lathe([[.26, 0], [.38, .28], [.3, .62], [.14, .95], [.001, 1.2]], 0, 7.72, 0, [0xe83a04, 0, 0, 0, .75, .3], { axis: 'y', seg: 9, crease: .4 }); });
    P(b, -4.9, 4.7, .3, () => horns(b, 4.6)); for (const s of [-1, 1]) for (const x of [3.05, 4.1]) banner(b, .62, 2.6, s * x, Y + 2.9, fz + 1.56, KRED); P(b, -3.9, 5.45, 0, () => flag(b, 5.2, 1.5));
    b.meta.h = 9.5;
  },
  barracks(b) {
    /* two long tiled halls either side of a drill yard, red boards along the ridges */
    const long = (w, d, x, z, wall, o = {}) => P(b, x, z, 0, () => {
      const he = 1.9, ri = 1.15; hall(b, w, d, he, ri, wall, TILE, { ov: .32, rough: .9, cap: RIDGE, p: .36 }); b.box(w + .08, .4, d + .08, 0, .2, 0, GRAN2); b.box(w + .06, .1, d + .06, 0, he - .1, 0, TRIM);
      for (const s of [-1, 1]) b.at(0, 0, s * d / 2, s > 0 ? 0 : PI, () => grid(b, o.n, 1, w / o.n, 1, 1.12, .44, .7, { frame: TRIM, mull: 1, lit: 6, seed: s, skip: i => s > 0 && i === o.door })); b.at((o.door - (o.n - 1) / 2) * w / o.n, 0, d / 2, 0, () => { mdoor(b, .7, 1.4, DOOR); b.box(1.3, .1, .8, 0, 1.62, .4, TILE, { rx: .2 }); for (const s of [-1, 1]) b.cyl(.06, 1.55, s * .55, .78, .7, TRIM, { seg: 6 }); });
      if (o.board) { for (let i = 0; i < 4; i++) b.box(.07, .9, .07, (i / 3 - .5) * (w - 1.6), he + ri + .35, 0, 'd', { bevel: 0 }); b.box(w - 1.2, .62, .08, 0, he + ri + .62, 0, KRED); b.box(w - 1.1, .07, .12, 0, he + ri + .95, 0, YEL, { bevel: 0 }); }
      for (const s of [-1, 1]) { const [y, z1, rx] = onRoof(d, he, ri, .95, s); b.box(w * .52, .05, .95, s * w * .12, y + .06, z1, 't', { rx, rough: .8 }); }
      b.box(.45, 1.2, .45, -w / 2 + .9, he + ri + .1, -.35, BRK); b.box(.55, .1, .55, -w / 2 + .9, he + ri + .72, -.35, OCON2);
    });
    long(7.3, 2.3, 0, -2.6, MINT, { n: 9, door: 4, board: 1 }); P(b, 0, 0, 0, () => 0); long(4.4, 2.0, -1.55, 2.12, CREAM, { n: 5, door: 2 });
    /* earth yard with drill marks, climbing frame, parapet by the gate */
    b.box(7.4, .04, 2.5, 0, G + .02, .15, EAR, { rough: 1 }); for (let i = 0; i < 6; i++) b.box(.1, .02, 1.7, -2.6 + i * .95, G + .05, .1, WHT, { bevel: 0 });
    P(b, 2.6, .9, .1, () => { for (const x of [-.8, .8]) for (const z of [-.3, .3]) rod(b, [x, 0, z * 1.8], [x, 1.9, z * .2], .05, WOOD, 5); rod(b, [-.9, 1.9, 0], [.9, 1.9, 0], .05, WOOD, 5); for (let i = 0; i < 4; i++) rod(b, [-.6 + i * .4, 1.85, 0], [-.6 + i * .4, .3, 0], .02, 0xc9b98a, 4); });
    P(b, 3.0, 2.5, 0, () => { bagRing(b, .8, -2.4, 2.4, 4); }); P(b, 3.6, 3.6, 0, () => horns(b, 4.0)); P(b, 1.45, 3.7, 0, () => flag(b, 4.4)); P(b, 1.6, 2.2, .3, () => crates(b, 2)); for (const [x, z, h] of [[-3.55, -.95, 1.6], [3.6, -1.0, 1.4], [-3.55, .35, 1.3]]) pine(b, x, G, z, h);
    b.meta.h = 4.4;
  },
  factory(b) {
    /* tank works dug into a hill: concrete tunnel mouths, rails, brick stacks rising through the turf */
    const zp = .8, tun = [[-2.9, 3.0, 2.6], [1.5, 3.6, 3.1]];
    const hf = (x, z) => 5.0 * bump(x, z, -5.8, 5.8, -5.8, zp + .5, 1.6, 1.1) * (.82 + .36 * vn(x * .5 + 3, z * .5)) + 1.0 * bump(x, z, 1.5, 5.8, -5.8, -1, 1.8);
    hill(b, -5.8, -5.8, 5.8, zp + .5, hf, { cut: (x, z, y) => z > -2.9 && y < 4.4 && tun.some(q => Math.abs(x - q[0]) < q[1] / 2 + .35) });
    tun.forEach(([x, w, h], i) => P(b, x, zp + .2, 0, () => { portal(b, w, h, 3.6, { col: OCON, cap: OCON2, open: i ? 1.75 : 1.2, door: 0x5c6348, jamb: 1.5, head: .8 }); for (const s of [-1, 1]) fin(b, .4, h + .8, .9, .35, s * (w / 2 + .55), OCON2); }));
    b.box(8.2, .5, .1, -.4, G + 4.15, zp + .5, KRED); for (const s of [-1, 1]) b.box(.14, 1.0, .14, s * 4.1 - .4, G + 4.0, zp + .42, OCON2); P(b, 4.6, zp + .1, 0, () => { b.box(2.2, 2.2, .7, 0, 1.1, 0, OCON); b.box(2.3, .2, .9, 0, 2.3, 0, OCON2); });
    /* rails with a finished tank and a bare hull */
    b.box(11.4, .04, 4.4, 0, G + .02, 3.5, 0x6e6654, { rough: 1 }); for (const [x] of tun) P(b, x, 0, 0, () => { for (const s of [-1, 1]) b.box(.1, .07, 7.0, s * .62, .07, 2.2, 'm', { bevel: 0 }); for (let k = 0; k < 14; k++) b.box(1.7, .05, .2, 0, .045, -1.0 + k * .5, WOOD, { bevel: 0 }); });
    P(b, 1.5, 3.5, 0, () => tankK(b, 'p')); P(b, -2.9, 2.9, 0, () => tankK(b, OLDI, 0));
    /* brick machine shop let into the slope, stacks and vent shafts on the hill */
    P(b, 4.55, 3.3, HP, () => { hall(b, 3.6, 2.0, 1.9, .8, BRK, TILE, { ov: .2, cap: RIDGE }); const [y, z, rx] = onRoof(2.0, 1.9, .8, .75, -1); b.box(3.5, .05, 1.0, 0, y + .05, z, 't', { rx, rough: .8 }); const q = onRoof(2.0, 1.9, .8, .75, 1); b.box(3.5, .05, 1.0, 0, q[0] + .05, q[1], 't', { rx: q[2], rough: .8 }); b.at(0, 0, -1.0, PI, () => grid(b, 4, 1, .85, 1, 1.1, .5, .8, { frame: TRIM, mull: 1, lit: 6 })); b.at(1.8, 0, 0, HP, () => mdoor(b, .8, 1.4, DOOR)); });
    for (const [x, z, h, r] of [[-3.6, -3.3, 8.6, .55], [-1.9, -4.1, 7.6, .46]]) P(b, x, z, 0, () => { b.lathe([[r, 0], [r * .7, h - .5], [r * .84, h - .45], [r * .84, h - .1], [r * .7, h], [r * .5, h], [r * .5, h - .4]], 0, 0, 0, BRK, { axis: 'y', seg: 12, rough: .95, crease: 1 }); b.cyl(r * .5, .02, 0, h - .3, 0, 'k', { seg: 10 }); for (const t of [.55, .72, .88]) b.cyl(r * (1 - .3 * t) + .03, .1, 0, h * t, 0, 'd', { seg: 12 }); });
    for (const [x, z] of [[2.4, -2.4], [3.9, -3.4]]) P(b, x, z, 0, () => { b.cyl(.45, 6.2, 0, 3.1, 0, OCON, { seg: 10 }); b.cyl(.66, .3, 0, 6.3, 0, OCON2, { seg: 10, rt: .6 }); for (let k = 0; k < 6; k++) b.box(.14, .3, .05, Math.sin(k * TAU / 6) * .44, 5.8, Math.cos(k * TAU / 6) * .44, 'k', { ry: k * TAU / 6, bevel: 0 }); });
    for (const [x, z, h] of [[-4.7, -1.6, 1.5], [.3, -4.4, 1.8], [4.9, -1.2, 1.4], [-.4, -1.9, 1.3], [5.0, -4.6, 1.5]]) pine(b, x, G + hf(x, z) - .1, z, h); for (const [x, z, r] of [[-5.3, 1.6, .4], [-5.0, 2.2, .28], [5.4, 1.2, .34]]) boulder(b, x, G, z, r);
    P(b, -5.2, 4.9, 0, () => horns(b, 4.4)); P(b, -.8, 4.9, .1, () => { for (let r = 0; r < 2; r++) for (let i = 0; i < 4 - r; i++) b.cyl(.13, 2.0, (i - (3 - r) / 2) * .28, .14 + r * .24, 0, 'd', { rx: HP, seg: 7, metal: .6 }); });
    b.meta.h = 7; b.meta.smoke = [[-3.6, G + 8.8, -3.3], [-1.9, G + 7.8, -4.1]];
  },
  airfield(b) {
    /* runway driven into a hillside, second hangar tunnel off the apron, tiled control tower on the ridge */
    const y = G + .08, zr = -3.6, hf = (x, z) => Math.max(5.9 * bump(x, z, -7.9, -2.2, -7.9, zr + .7, .7, .5), 5.4 * bump(x, z, 4.5, 7.9, -7.9, 3.7, .9), 1.5 * bump(x, z, -4, 6, -7.85, -7.0, .5)) * (.8 + .4 * vn(x * .55 + 5, z * .55 + 2));
    const hx = 5.2, hz = -1.9; hill(b, -7.85, -7.85, 7.85, 3.6, hf, { st: .45, rug: .35, cut: (x, z, h) => (z > zr - 3.3 && h < 4.5 && Math.abs(x + 5.1) < 2.15) || (x < hx + 2.1 && Math.abs(z - hz) < 2.05 && h < 3.9) });
    P(b, -5.1, zr + .2, 0, () => { portal(b, 4.2, 3.2, 3.6, { col: OCON, cap: OCON2, open: 1.62, door: 0x5c6348, jamb: 1.2, head: 1.0, t: .9 }); b.box(4.4, .5, .08, 0, 3.75, .5, KRED); });
    P(b, hx, hz, -HP, () => { portal(b, 3.4, 2.6, 2.3, { col: OCON, cap: OCON2, open: 2.95, door: 0x5c6348, jamb: 1.0, head: .8 }); b.box(3.6, .3, .08, 0, 3.0, .4, 't'); });
    /* patched asphalt strip, grass verge */
    b.box(4.6, .06, 11.2, -5.1, G + .03, 2.1, ASPH, { rough: .9 }); for (let i = 0; i < 5; i++) b.box(.22, .02, 1.3, -5.1, y, -2.6 + i * 2.2, WHT, { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.32, .02, 1.0, -5.1 + (i - 2.5) * .68, y, 7.1, WHT, { bevel: 0 }); for (const [x, z, w, d] of [[-5.9, .6, 1.3, 1.8], [-4.2, 3.7, 1.1, 1.4], [-6.0, 5.2, .9, 1.2]]) b.box(w, .015, d, x, G + .068, z, 0x55534c, { bevel: 0 });
    for (let i = 0; i < 5; i++) for (const s of [-1, 1]) b.box(.16, .18, .16, -5.1 + s * 2.45, G + .1, -2.4 + i * 2.4, lamp(s > 0 ? 0xff9a50 : 0xfff0c0)); for (const s of [-1, 1]) b.box(.3, .06, 11.2, -5.1 + s * 2.65, G + .03, 2.1, OCON2, { bevel: 0 });
    /* apron of old concrete with the four stands */
    b.box(6.7, .05, 14.6, 1.1, G + .025, .55, OCON2, { rough: .95 }); for (let i = 0; i < 6; i++) b.box(6.7, .012, .06, 1.1, G + .055, -5.2 + i * 2.4, 0x5d584c, { bevel: 0 }); b.box(.12, .02, 14, -2.05, y - .02, .4, YEL, { bevel: 0 });
    b.meta.slots = []; for (const [px, pz] of PADS) { b.lathe([[1.35, 0], [1.6, 0], [1.6, .02], [1.35, .02]], px, G + .055, pz, 't', { axis: 'y', seg: 20 }); b.meta.slots.push([px, pz, -HP]); }
    /* control tower: stucco shaft, glazed cab, small tiled roof */
    const tx = 6.3, tz = 5.5; P(b, tx, tz, 0, () => { b.box(2.6, 1.9, 3.0, 0, .95, 0, MINT); b.box(2.7, .16, 3.1, 0, 1.95, 0, TRIM); b.box(2.5, .05, 2.9, 0, 2.05, 0, 't', { rough: .8 }); b.at(0, 0, 1.5, 0, () => { mdoor(b, .7, 1.4, DOOR); for (const q of [-.85, .85]) b.box(.5, .7, .05, q, 1.1, .03, WARM, { bevel: 0 }); }); b.at(-1.3, 0, 0, -HP, () => grid(b, 3, 1, .9, 1, 1.15, .5, .7, { frame: TRIM, mull: 1, lit: 6 })); b.box(1.5, 3.0, 1.5, 0, 3.4, -.3, CREAM); for (const s of [-1, 1]) for (const t of [-1, 1]) b.box(.2, 3.0, .2, s * .68, 3.4, -.3 + t * .68, TRIM); b.box(2.1, .16, 2.1, 0, 4.95, -.3, TRIM); b.box(1.7, .8, 1.7, 0, 5.4, -.3, GL); for (const s of [-1, 1]) for (const t of [-1, 0, 1]) { b.box(.1, .8, .1, s * .82, 5.4, -.3 + t * .82, TRIM); if (t === 0) b.box(.1, .8, .1, 0, 5.4, -.3 + s * .82, TRIM); } });
    b.at(tx - 1.05, G + 2.07, tz + 1.25, 0, () => flag(b, 2.8, 1.15)); hi(b, tx, G + 5.85, tz - .3, 0, () => hipRoof(b, 2.7, 2.7, .95, .2, TILE, { ridge: RIDGE, lift: .28, step: .3 }));
    b.part('radar', [6.2, G + 4.5, -5.6]); hi(b, 6.2, G + 4.5, -5.6, 0, () => { b.cyl(.1, 1.0, 0, .5, 0, 'd', { seg: 6 }); b.box(.4, .3, .4, 0, .9, 0, OLDI); for (let j = 0; j < 2; j++) { b.box(2.6, .05, .05, 0, 1.15 + j * .55, .1, 'd'); for (let i = 0; i < 6; i++) { const x = -1.2 + i * .48; b.box(.04, .04, .7, x, 1.15 + j * .55, .4, 'm', { bevel: 0 }); for (const z of [.25, .5, .72]) b.box(.03, .4, .03, x, 1.15 + j * .55, z, 'm', { bevel: 0 }); } } b.box(.05, .7, .05, 0, 1.4, .1, 'd'); }); b.part('body'); P(b, 6.2, -5.6, 0, () => b.cyl(.6, 4.5, 0, 2.2, 0, OCON2, { seg: 8 }));
    P(b, 7.3, 7.2, .4, () => horns(b, 3.8)); for (const [x, z, h] of [[-3.4, -6.4, 1.5], [-6.6, -5.0, 1.7], [6.9, -3.6, 1.6], [6.6, .6, 1.5], [7.0, 2.1, 1.2], [5.6, -7.0, 1.3], [-5.0, -6.8, 1.4]]) pine(b, x, G + hf(x, z) - .1, z, h); for (const [x, z, r] of [[-2.5, -3.0, .35], [4.5, 3.6, .36], [4.6, -4.6, .3]]) boulder(b, x, G, z, r);
    P(b, 5.2, 3.2, .3, () => { drum(b, 0, 0, OLDI); drum(b, .62, .1, OLV); });
    b.part('sock', [4.3, G + 3.0, 7.4]); b.lathe([[.24, 0], [.2, .4], [.16, .8], [.12, 1.2]], 4.3, G + 3.0, 6.2, 0xff7a20, { seg: 8 }); b.part('body'); b.cyl(.04, 3.0, 4.3, G + 1.5, 7.4, 'm', { seg: 4 });
    b.meta.h = 7; b.meta.flat = true;
  },
  power(b) {
    /* three bottle kilns of old brick over a tiled boiler hall, coal and spent boilers in the yard */
    const kiln = (x, z, h, r) => P(b, x, z, 0, () => { b.lathe([[r, 0], [r * 1.06, h * .14], [r * 1.02, h * .3], [r * .74, h * .5], [r * .5, h * .66], [r * .44, h * .92], [r * .56, h * .94], [r * .56, h * .99], [r * .46, h], [r * .34, h], [r * .34, h * .9]], 0, 0, 0, BRK, { axis: 'y', seg: 18, rough: .95, crease: .8 }); b.cyl(r * .35, .03, 0, h * .93, 0, 'k', { seg: 12 }); for (const t of [.16, .32, .5, .7]) { const q = t < .3 ? 1.06 : t < .4 ? 1.0 : t < .6 ? .74 : .5; b.cyl(r * q + .03, .1, 0, h * t, 0, 'd', { seg: 18 }); } b.cyl(r * .575, .32, 0, h * .85, 0, KRED, { seg: 16, rt: 1 }); });
    kiln(-2.55, -2.4, 6.6, 1.2); kiln(-.05, -2.55, 7.4, 1.25); kiln(2.5, -2.4, 6.6, 1.2);
    P(b, 0, -.05, 0, () => { hall(b, 7.3, 2.3, 1.95, .95, BRK, TILE, { ov: .22, cap: RIDGE, p: .36 }); b.box(7.4, .3, 2.4, 0, .15, 0, GRAN2); for (const s of [-1, 1]) { const [y, z, rx] = onRoof(2.3, 1.95, .95, .75, s); b.box(5.2, .06, .95, 0, y + .06, z, 't', { rx, rough: .8 }); } b.at(0, 0, 1.15, 0, () => { for (let i = 0; i < 6; i++) { const x = -3.0 + i * 1.2; if (i === 2) { b.box(1.0, 1.2, .1, x, .6, .02, OCON2); b.cyl(.38, .1, x, .66, .07, 'd', { rx: HP, seg: 14 }); b.cyl(.27, .1, x, .66, .1, [0xe83a04, 0, 0, 0, .75, .5], { rx: HP, seg: 12 }); } else { b.box(.72, 1.1, .06, x, 1.05, .02, TRIM, { bevel: 0 }); b.box(.58, .96, .05, x, 1.05, .045, i % 2 ? WARM : GL, { bevel: 0 }); b.box(.04, .96, .06, x, 1.05, .05, TRIM, { bevel: 0 }); b.box(.58, .04, .06, x, 1.15, .05, TRIM, { bevel: 0 }); } b.box(.24, 1.9, .14, x + .6, .95, .03, BRK2); } }); });
    /* coal, barrow way, two old locomotive boilers */
    P(b, -2.4, 2.6, 0, () => { heap(b, 1.35, 1.1, () => .95, [0x0c0c0e, 0, 0, 0, 0, .6]); for (let i = 0; i < 26; i++) { const a = i * 2.4, r = Math.sqrt((i + .5) / 26) * .98; b.sph(.12 + (i * 7 % 5) * .025, Math.sin(a) * r * 1.3, .95 * (1 - r * r) + .05, Math.cos(a) * r * 1.02, i % 3 ? [0x101013, 0, 0, 0, 0, .5] : [0x1c1c20, 0, 0, 0, 0, .45], { seg: 5, sy: .75, ry: a }); } }); bar(b, [-1.6, G + .3, 2.4], [-.5, G + 2.0, 1.1], .5, .12, 'd'); bar(b, [-1.6, G + .38, 2.4], [-.5, G + 2.08, 1.1], .3, .06, 0x1b1b1d); for (const x of [-1.15]) for (const s of [-1, 1]) rod(b, [x + s * .2, G, 1.9], [x + s * .2, G + 1.0, 1.75], .05, WOOD, 5);
    for (const [x, z, c] of [[1.1, 2.35, OLDI], [1.1, 3.35, 0x44423c]]) P(b, x + .5, z, 0, () => { b.lathe([[.001, -1.3], [.3, -1.26], [.42, -1.12], [.42, 1.1], [.44, 1.1], [.44, 1.3], [.001, 1.3]], 0, .62, 0, c, { axis: 'x', seg: 14, crease: .5 }); for (const q of [-.8, -.1, .6]) b.cyl(.445, .08, q, .62, 0, 'd', { rz: HP, seg: 14 }); b.cyl(.2, .5, -.45, 1.12, 0, c, { seg: 10 }); b.sph(.2, -.45, 1.36, 0, YEL, { seg: 10, half: 1 }); b.cyl(.15, .6, .85, 1.25, 0, 'd', { seg: 8, rt: 1.25 }); for (const q of [-.8, .7]) b.box(.3, .3, .8, q, .15, 0, BRK2); }); pipe(b, [[2.95, G + .7, 2.35], [3.4, G + .7, 2.35], [3.4, G + 1.5, 1.6], [3.4, G + 1.5, 1.05]], .1, OLDI, { ringCol: 'd' });
    P(b, 3.5, 3.5, .5, () => horns(b, 3.4)); b.meta.h = 7.2; b.meta.smoke = [[-2.55, G + 6.7, -2.4], [-.05, G + 7.5, -2.55], [2.5, G + 6.7, -2.4]];
  },
  depot(b) {
    /* four grain silos under tiled cones, thatch-coloured sacks, a long open loading shed */
    for (let i = 0; i < 4; i++) P(b, -3.55 + i * 2.37, -2.75 + (i % 2) * .25, 0, () => { b.lathe([[1.12, 0], [1.12, .4], [1.05, .42], [1.05, 3.6], [1.15, 3.66], [1.15, 3.8], [.9, 3.8]], 0, 0, 0, i % 2 ? CREAM : MINT, { axis: 'y', seg: 20, crease: .5, rough: .9 }); for (const y of [1.3, 2.3]) b.cyl(1.09, .1, 0, y, 0, GRAN2, { seg: 20 }); b.lathe([[1.36, 3.72], [1.0, 4.06], [.45, 4.62], [.16, 5.05], [.001, 5.1]], 0, 0, 0, TILE, { axis: 'y', seg: 16, crease: .7, rough: .5 }); for (let k = 0; k < 14; k++) { const a = k * TAU / 14; crest(b, [[1.37, 3.73], [1.0, 4.07], [.45, 4.63], [.17, 5.04]].map(q => [Math.sin(a) * q[0], q[1], Math.cos(a) * q[0]]), .12, .07, RIDGE, { rough: .5 }); } b.sph(.17, 0, 5.18, 0, YEL, { seg: 8, metal: .5 }); b.box(.5, .8, .1, 0, .75, 1.06, DOOR); });
    b.box(7.6, .16, .5, 0, G + 3.95, -2.6, 'd', { bevel: 0 }); for (let i = 0; i < 3; i++) b.box(1.1, .5, .4, -2.36 + i * 2.37, G + 4.2, -2.6, OLDI);
    b.at(-4.7, G, -1.4, 0, () => 0); for (const i of [0, 2]) banner(b, .7, 2.3, -3.55 + i * 2.37, G + 3.3, -1.62, KRED);
    /* shed: timber posts, tile roof, sacks and crates on a stone floor */
    P(b, -.75, 1.15, 0, () => { b.box(7.4, .4, 2.7, 0, .2, 0, GRAN2); for (let i = 0; i < 6; i++) for (const s of [-1, 1]) { b.box(.18, 2.0, .18, -3.4 + i * 1.36, 1.4, s * 1.15, DOOR); } for (const s of [-1, 1]) b.box(7.2, .18, .16, 0, 2.38, s * 1.15, DOOR); b.box(7.1, .06, 2.4, 0, .43, 0, 0x6e6654); const he = 2.45, ri = .85; for (const s of [-1, 1]) { const a = Math.atan2(ri, 1.35), L = Math.hypot(ri, 1.35) + .28; corr(b, 7.8, L, 0, he + ri / 2 - .02, s * .8, TILE, { rx: s * a, p: .36 }); } b.box(7.9, .16, .3, 0, he + ri + .1, 0, RIDGE); for (const s of [-1, 1]) { const a = Math.atan2(ri, 1.35); b.box(4.4, .06, 1.05, .3, he + ri / 2 + .1, s * .76, 't', { rx: s * a, rough: .8 }); }
      for (const [x, n, c] of [[-2.7, 3, 0xcdb98a], [-1.35, 2, 0xd8cba4], [1.4, 3, 0xcdb98a], [2.75, 2, 0xd8cba4]]) for (let r = 0; r < n; r++) for (let q = 0; q < 2; q++) for (let k = 0; k < 3 - (r === n - 1 ? 1 : 0); k++) b.box(.38, .2, .62, x - .4 + k * .4 + (r % 2) * .06, .56 + r * .21, .1 + q * .66 - .3, c, { bevel: .07, ry: ((k + r) % 3 - 1) * .08 }); });
    /* yard: old cab-forward truck, handcart, drums */
    b.box(9.5, .04, 2.2, 0, G + .02, 3.65, EAR, { rough: 1 }); P(b, -1.6, 3.7, HP, () => { b.box(1.0, .16, 3.4, 0, .62, 0, 'd'); for (const z of [1.1, -.55, -1.2]) for (const s of [-1, 1]) tyre(b, s * .52, .32, z, .32, .22); b.box(1.1, .5, .95, 0, .95, 1.2, OLV); b.box(1.1, .6, .75, 0, 1.4, .95, OLV); b.box(.95, .36, .05, 0, 1.48, 1.34, GL, { bevel: 0, rx: -.1 }); b.box(.8, .4, .2, 0, .9, 1.74, 'd'); b.box(1.2, .1, 2.2, 0, .78, -.6, WOOD); for (const s of [-1, 1]) b.box(.06, .4, 2.2, s * .6, 1.0, -.6, WOOD); b.at(0, .82, -.6, 0, () => { for (let k = 0; k < 6; k++) b.box(.5, .26, .66, (k % 2 - .5) * .54, .15, -.7 + (k >> 1) * .7, 0xcdb98a, { bevel: .08 }); }); b.box(1.12, .1, .5, 0, 1.72, .92, 't'); });
    P(b, 3.9, 1.2, 0, () => { drum(b, -.3, -.3, OLDI); drum(b, .4, -.2, OLV); drum(b, .05, .4, OLDI); }); P(b, 2.4, 3.8, .2, () => crates(b, 2, 1)); P(b, 4.4, 4.3, .4, () => horns(b, 4.0)); P(b, 4.3, -.6, 0, () => pine(b, 0, 0, 0, 1.4)); b.meta.h = 5.2;
  },
  tech(b) {
    /* academy: round hall in two colonnaded tiers under a green dome, a missile standing in the court */
    const cz = -.95; P(b, 0, cz, 0, () => {
      b.cyl(2.95, .3, 0, .15, 0, GRAN2, { seg: 28 }); b.cyl(2.8, .24, 0, .4, 0, GRAN, { seg: 28 }); b.cyl(2.2, 1.9, 0, 1.45, 0, PINK, { seg: 28, rough: .9 }); for (let k = 0; k < 14; k++) { const a = k * TAU / 14; b.at(Math.sin(a) * 2.58, .52, Math.cos(a) * 2.58, a, () => { b.cyl(.13, 1.8, 0, .9, 0, TRIM, { seg: 8 }); b.box(.36, .12, .36, 0, .06, 0, GRAN); b.box(.36, .12, .36, 0, 1.78, 0, TRIM); }); const c = a + TAU / 28; b.at(Math.sin(c) * 2.17, 1.5, Math.cos(c) * 2.17, c, () => { b.box(.54, 1.2, .1, 0, 0, .02, TRIM, { bevel: 0 }); b.box(.42, 1.08, .08, 0, 0, .05, k % 3 ? WARM : GL, { bevel: 0 }); }); }
      b.cyl(2.9, .24, 0, 2.5, 0, TRIM, { seg: 28 }); b.lathe([[2.86, 2.62], [2.86, 2.68], [1.9, 2.98], [1.7, 2.98]], 0, 0, 0, 't', { axis: 'y', seg: 28, crease: .4, rough: .75 }); b.cyl(1.72, 1.1, 0, 3.4, 0, CREAM, { seg: 24, rough: .9 }); for (let k = 0; k < 12; k++) { const a = k * TAU / 12; b.at(Math.sin(a) * 1.7, 3.45, Math.cos(a) * 1.7, a, () => { b.box(.4, .74, .1, 0, 0, .02, TRIM, { bevel: 0 }); b.box(.3, .62, .08, 0, 0, .05, k % 2 ? WARM : GL, { bevel: 0 }); }); } b.cyl(1.9, .18, 0, 3.98, 0, TRIM, { seg: 24 });
      const dome = []; for (let i = 0; i <= 8; i++) { const q = i / 8 * HP * .94; dome.push([1.78 * Math.cos(q), 4.06 + 1.6 * Math.sin(q)]); } b.lathe([...dome, [.001, 5.66]], 0, 0, 0, TILE, { axis: 'y', seg: 24, rough: .45, crease: 1.2 }); for (let k = 0; k < 12; k++) { const a = k * TAU / 12; crest(b, dome.map(q => [Math.sin(a) * q[0], q[1], Math.cos(a) * q[0]]), .14, .07, RIDGE, { rough: .5 }); } b.cyl(.34, .3, 0, 5.75, 0, TRIM, { seg: 12 });
    });
    b.part('radar', [0, G + 5.9, cz]); hi(b, 0, G + 5.9, cz, 0, () => { b.cyl(.08, .5, 0, .2, 0, 'd', { seg: 6 }); const st = []; for (let i = 0; i <= 6; i++) { const u = i / 6 * 2 - 1, z = -.35 * u * u; st.push({ at: u * 1.15, pts: [[z - .03, 0], [z + .04, 0], [z + .16, .7], [z + .09, .7]] }); } b.loft(st, 0, .35, .3, OLV, { axis: 'x', crease: 1.2 }); rod(b, [0, .4, .25], [0, .6, 1.1], .035, 'm', 4); b.box(.3, .1, .1, 0, .62, 1.1, 'm'); }); b.part('body');
    /* porch, stair, court with the display missile and two low wings */
    P(b, 0, cz + 2.75, 0, () => { for (const s of [-1, 1]) b.cyl(.16, 2.0, s * .8, 1.3, .35, TRIM, { seg: 10 }); b.box(2.3, .2, 1.1, 0, 2.38, .1, TRIM); b.box(2.2, .4, .06, 0, 2.05, .62, KRED); for (let i = 0; i < 3; i++) b.box(2.4, .18, 1.1 - i * .28, 0, .09 + i * .17, .45 + (1.1 - i * .28) / 2 - .2, GRAN, { bevel: 0 }); b.box(1.0, 1.7, .1, 0, 1.4, -.5, DOOR); });
    for (const s of [-1, 1]) P(b, s * 3.1, .6 - .6, 0, () => { b.box(1.35, 1.35, 3.0, 0, .68, 1.2, MINT); b.box(1.45, .14, 3.1, 0, 1.4, 1.2, TRIM); hi(b, 0, 1.47, 1.2, HP, () => hipRoof(b, 3.3, 1.6, .6, 2.0, TILE, { ridge: RIDGE, lift: .15, step: .3 })); b.at(0, 0, 2.7, 0, () => grid(b, 2, 1, .6, 1, .85, .36, .56, { frame: TRIM, lit: 3 })); b.at(-s * .68, 0, 1.2, -s * HP, () => grid(b, 4, 1, .7, 1, .85, .36, .56, { frame: TRIM, lit: 3 })); });
    b.box(4.6, .04, 1.6, 0, G + .02, 3.05, GRAN2); P(b, 1.35, 3.15, 0, () => { batter(b, 1.0, 1.0, .5, .1, .1, 0, 0, 0, GRAN); b.at(0, .5, 0, 0, () => missile(b, .24, 3.0, 0xe6e4da, { nose: 3.4, bands: [[.75, .16, KRED], [1.7, .1, KRED]], fc: KRED })); }); P(b, -2.4, 3.65, 0, () => flag(b, 4.4, 1.2)); b.meta.h = 6.8;
  },
  super(b) {
    /* a hollow mountain: roof doors thrown open, a ballistic missile rising out on its erector */
    const px = -.9, pz = -1.9, hf = (x, z) => 5.4 * bump(x, z, -5.85, 5.85, -5.85, 2.3, 2.0, 1.7) * (.75 + .5 * vn(x * .5 + 11, z * .5 + 4)) + 1.3 * bump(x, z, 1.8, 5.85, -5.85, .5, 1.6); const Y = 4.0;
    hill(b, -5.85, -5.85, 5.85, 2.3, (x, z) => { const h = hf(x, z), q = Math.max(Math.abs(x - px) - 2.2, Math.abs(z - pz) - 2.0); return q < .8 ? h + (Math.min(h, Y + .35) - h) * smooth(.8, .1, q) : h; }, { cut: (x, z, y) => (Math.abs(x - px) < 1.75 && Math.abs(z - pz) < 1.6) || (Math.abs(x - 3.2) < 1.75 && z > -1.2 && y < 3.7) });
    /* concrete well at the summit */
    P(b, px, pz, 0, () => {
      for (const s of [-1, 1]) { b.box(.5, 3.0, 4.2, s * 2.0, Y - 1.1, 0, OCON); b.box(4.5, 3.0, .5, 0, Y - 1.1, s * 1.85, OCON); } b.box(3.6, .1, 3.3, 0, 1.6, 0, 'k'); for (const s of [-1, 1]) b.box(.06, .06, 3.2, s * 1.7, Y + .1, 0, lamp(0xffa040), { bevel: 0 });
      for (const s of [-1, 1]) b.at(s * 2.1, Y + .42, 0, [0, 0, -s * 2.0], () => { b.box(1.95, .4, 3.7, -s * .98, .1, 0, 0x5c6348); b.box(1.7, .08, 3.4, -s * .98, -.13, 0, 't', { rough: .8 }); for (const z of [-1.2, 0, 1.2]) b.box(1.9, .16, .2, -s * .98, .36, z, 'd'); for (const z of [-1.3, 1.3]) b.cyl(.2, .6, 0, 0, z, 'd', { rx: HP, seg: 10 }); });
      /* erector and missile, leaning back a little */
      b.at(0, 1.7, -.2, [-.16, 0, 0], () => { for (const s of [-1, 1]) { b.box(.16, 5.8, .22, s * .5, 2.9, -.92, 0x5c6348); for (let i = 0; i < 6; i++) bar(b, [-s * .5, .5 + i * .9, -.92], [s * .5, 1.4 + i * .9, -.92], .08, .08, 'd'); } for (const y of [1.6, 3.4, 5.2]) { b.box(1.3, .2, .3, 0, y, -.85, 'd'); for (const s of [-1, 1]) b.box(.14, .24, 1.0, s * .82, y, -.45, YEL); } missile(b, .72, 7.1, 0x59613f, { nose: 2.6, seg: 20, bands: [[1.4, .12, 'k'], [3.4, .3, 't'], [4.5, .1, WHT]], fc: 'd' }); });
      for (const s of [-1, 1]) rod(b, [s * .9, 1.8, 1.0], [s * .56, 5.2, -1.3], .11, 0xc4c6c0, 8);
    });
    /* side adit with a launcher backing out, red board above it */
    P(b, 3.2, 1.9, 0, () => { portal(b, 2.7, 2.5, 2.8, { col: OCON, cap: OCON2, open: 1.7, door: 0x5c6348, jamb: 1.3, head: .8 }); b.box(3.4, .4, .08, 0, 2.95, .4, KRED); }); P(b, 3.2, 3.7, 0, () => { b.at(0, .02, 0, 0, () => carrier(b, 3.9, 'p', { axles: 4, w: 1.4 })); b.at(0, 1.4, -1.6, [HP, 0, 0], () => missile(b, .32, 3.0, 0x59613f, { nose: 3, fins: 4, bands: [[1.6, .16, 't']], seg: 12 })); });
    b.box(11.4, .04, 3.4, 0, G + .02, 4.0, EAR, { rough: 1 }); b.box(2.6, .05, 3.6, 3.2, G + .03, 3.9, OCON2, { rough: .95 });
    /* bermed command post, masts, trees */
    P(b, -3.2, 3.4, 0, () => { batter(b, 3.0, 2.0, 1.4, .3, .3, 0, 0, 0, OCON); b.box(2.6, .16, 1.6, 0, 1.45, 0, OCON2); b.box(2.2, .05, 1.2, 0, 1.55, 0, 't', { rough: .8 }); b.at(0, 0, 1.0, [-.2, 0, 0], () => { b.box(.8, 1.0, .1, .75, .5, 0, DOOR); for (const x of [-.9, -.2]) { b.box(.55, .28, .08, x, .85, 0, OCON2); b.box(.45, .13, .1, x, .85, .01, 'k', { bevel: 0 }); } }); whip(b, -1.0, 1.5, -.4, 2.2); });
    P(b, -.6, 5.1, 0, () => horns(b, 4.4)); P(b, -5.2, 5.2, 0, () => flag(b, 5.0)); for (const [x, z, h] of [[-4.7, -4.4, 1.7], [-4.9, -.6, 1.6], [2.8, -4.6, 1.8], [4.7, -2.9, 1.7], [-3.5, 1.1, 1.3], [4.6, -.3, 1.3], [.9, 1.0, 1.2]]) pine(b, x, G + hf(x, z) - .15, z, h); for (const [x, z, r] of [[-5.4, 2.4, .4], [1.2, 2.6, .36], [5.4, 2.6, .34], [.8, 3.0, .24]]) boulder(b, x, G, z, r);
    b.meta.h = 8.6;
  },
  intel(b) {
    /* launching station: red gantry over a white rocket, flame trench, bermed blockhouse with a tracking dish */
    const px = 1.3, pz = -1.2; b.box(9.6, .04, 9.6, 0, G + .02, 0, EAR, { rough: 1 }); P(b, px, pz, 0, () => { b.box(5.2, .3, 4.6, 0, .17, 0, OCON); b.box(1.9, .1, 6.2, 0, .32, 1.6, OCON2); b.box(1.5, .1, 4.4, 0, .36, 2.5, 0x2a2826, { bevel: 0 }); b.cyl(1.2, .34, 0, .5, 0, OCON2, { seg: 16 }); b.lathe([[2.2, .33], [2.2, .36], [1.75, .36], [1.75, .33]], 0, 0, 0, 't', { axis: 'y', seg: 30 }); for (let k = 0; k < 4; k++) b.box(.2, .5, .2, Math.sin(k * HP + .78) * .6, .75, Math.cos(k * HP + .78) * .6, 'd'); });
    /* gantry: heavy square tower, landings, hammerhead crane */
    P(b, px, pz - 1.95, 0, () => { const H = 8.6, w = .78; for (const x of [-w, w]) for (const z of [-.55, .55]) b.box(.17, H, .17, x, .3 + H / 2, z, KRED); for (let i = 0; i < 7; i++) { const y = .3 + (i + 1) * H / 7; for (const s of [-1, 1]) { b.box(w * 2, .12, .12, 0, y, s * .55, KRED); b.box(.12, .12, 1.1, s * w, y, 0, KRED); bar(b, [-s * w, y - H / 7, s * .55], [s * w, y, s * .55], .08, .08, KRED); bar(b, [s * w, y - H / 7, -.55], [s * w, y, .55], .08, .08, KRED); } b.box(w * 2 + .1, .05, 1.2, 0, y, 0, 'd', { bevel: 0 }); } b.box(1.2, .8, 1.0, 0, H + .75, 0, CREAM); b.box(1.5, .14, 1.5, 0, H + 1.22, 0, 't'); for (const s of [-1, 1]) b.box(.16, .24, 3.6, s * .34, H + .95, 1.0, KRED); b.box(.9, .3, .3, 0, H + .95, 2.7, 'd'); for (const y of [3.6, 5.6, 7.4]) for (const s of [-1, 1]) b.box(.14, .14, 1.35, s * .42, y, 1.15, YEL); });
    b.part('rocket'); P(b, px, pz, 0, () => { b.lathe([[.5, .68], [.62, .8], [.62, 3.9], [.46, 4.3], [.46, 6.1], [.38, 6.35], [.46, 6.7], [.46, 7.4], [.3, 8.0], [.1, 8.35], [.001, 8.4]], 0, 0, 0, 0xeceae2, { axis: 'y', seg: 18, rough: .45, metal: .15, crease: .5 }); for (const [y, r, h] of [[1.15, .635, .18], [3.6, .635, .18], [6.05, .475, .16]]) b.cyl(r, h, 0, y, 0, KRED, { seg: 18 }); for (let k = 0; k < 4; k++) b.at(0, .8, 0, k * HP + .78, () => b.ext([[.55, 0], [1.05, 0], [1.05, .4], [.55, 1.0]], .07, 0, 0, 0, KRED, { bevel: .015 })); }); b.part('body');
    /* berm and blockhouse */
    const hf = (x, z) => Math.min(Math.abs(z - .9) < 2 ? 1.8 : 9, 2.6 * bump(x, z, -4.85, -1.5, -4.85, 4.85, .9) * (.75 + .5 * vn(x * .7, z * .6 + 8))); hill(b, -4.85, -4.85, -1.5, 4.85, hf, { cut: (x, z, y) => (Math.abs(z - .9) < 1.4 && x > -3.9 && y < 2.6) || (Math.abs(x + 3.1) < 1.0 && Math.abs(z + 2.6) < 1.0) }); P(b, -2.6, .9, HP, () => { b.box(3.0, 2.0, 2.4, 0, 1.0, -.4, OCON); b.box(3.2, .24, 2.7, 0, 2.1, -.3, OCON2); b.box(2.6, .05, 2.1, 0, 2.25, -.3, 't', { rough: .8 }); b.at(0, 0, .8, 0, () => { b.box(.8, 1.3, .1, -.9, .65, .02, DOOR); for (const x of [.1, .9]) { b.box(.62, .34, .08, x, 1.25, .01, OCON2); b.box(.5, .16, .1, x, 1.25, .02, 'k', { bevel: 0 }); } }); }); P(b, -3.1, -2.6, 0, () => b.cyl(.95, 2.6, 0, 1.3, 0, OCON, { seg: 14 })); hi(b, -3.1, G + 2.6, -2.6, .5, () => { b.cyl(.3, .5, 0, .2, 0, 'd', { seg: 8 }); dish(b, 1.25, .8, 0xd9d6c8); });
    /* tanks in a pit, loudspeakers, pines */
    for (const x of [2.7, 4.0]) P(b, x, 3.7, 0, () => { b.sph(.62, 0, .85, 0, 0xe4e2d8, { seg: 14, rough: .5 }); for (let k = 0; k < 4; k++) rod(b, [Math.sin(k * HP + .78) * .46, 0, Math.cos(k * HP + .78) * .46], [Math.sin(k * HP + .78) * .42, .7, Math.cos(k * HP + .78) * .42], .05, 'd', 5); }); pipe(b, [[2.7, G + .3, 3.1], [2.7, G + .3, 2.0], [1.9, G + .3, 1.6]], .08, 0xe4e2d8, { ringCol: KRED, seg: 6 }); P(b, -.6, 4.3, 0, () => horns(b, 4.2)); P(b, 4.4, -4.3, 0, () => light(b, 4)); for (const [x, z, h] of [[-3.6, -4.0, 1.4], [-3.4, 3.4, 1.6], [-2.4, 3.9, 1.2], [-4.2, -.9, 1.3]]) pine(b, x, G + hf(x, z) - .1, z, h);
    b.meta.h = 9.2; b.meta.pad = [px, G + .68, pz];
  },
  /* Pongae-5 launcher drawn up across its site on worn concrete slabs */
  aa: Object.assign(b => {
    const at = stand(b, pongae5, .48, PI / 4, -1.45); b.at(0, 0, 0, PI / 4, () => { for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.62, .06, .94, s * .5, .03, -2.35 + i * .96, i % 3 ? OCON : OCON2, { bevel: .012, rough: .95 }); });
    b.meta.muzzle = at(...PONGAE_TOP); b.meta.recoil = 0; b.meta.h = PONGAE_TOP[1] * .48;
  }, { bare: true }),
  turret: Object.assign(b => {
    /* 130 mm M-46 dug in: a pit scraped into the slope, earth and stone banked round the trails, open to the front */
    b.at(0, .01 - G, 0, 0, () => hill(b, -2.06, -2.06, 2.06, 2.06, (x, z) => { const a = Math.abs(Math.atan2(x, z)), e = Math.max(Math.abs(x), Math.abs(z)); return (.4 + .3 * smooth(-.2, -1.9, z) + .08 * vn(x * 2, z * 2 + 5)) * smooth(1.42, 1.78, Math.max(e, Math.hypot(x, z) * .8)) * smooth(2.05, 1.84, e) * smooth(.72, 1.05, a) - .1 * smooth(1.95, 2.05, e); }, { st: .2, rug: .1 })); b.lathe([[1.9, -.05], [1.8, .025], [.001, .03]], 0, 0, .1, EAR, { axis: 'y', seg: 14, rough: 1, crease: .5 });
    for (const [x, z, r] of [[-1.7, .3, .2], [1.72, .1, .22], [-1.66, -1.5, .26], [1.6, -1.62, .24], [.4, -1.8, .2], [-.6, -1.78, .17], [1.74, .75, .16], [-1.74, .9, .17]]) boulder(b, x, .2 + (z < -1 ? .25 : .05), z, r, 0x7d7466);
    carry(b, m46, .56, [0, .03, .85], ['body', 'turret', 'barrel']); b.meta.h = 1.8;
  }, { bare: true }),
  pillbox: Object.assign(b => {
    /* frontier guard post as rebuilt in 2023: a boarded post 2.3 m wide and 2.8 m to the eaves with a window above and a loophole at the foot, standing on a dug-in concrete casemate. .5 units a metre */
b.at(0, .01 - G, 0, 0, () => hill(b, -2.04, -2.04, 2.04, 2.04, (x, z) => { const r = Math.hypot(x, z + .1) * (1 + .12 * (vn(x * 2 + 3, z * 2) - .5)), f = Math.abs(Math.atan2(x, z + .1)); return (.34 + .42 * smooth(.9, 1.5, f)) * smooth(2.05, 1.45, r); }, { st: .19, rug: .1, cols: [0x7d7466, 0x86714a, 0x66703c] }));     b.lathe([[1.66, -.2], [1.56, .74], [1.4, .92], [.001, .96]], 0, 0, -.1, OCON, { axis: 'y', seg: 14, crease: .5, rough: .95 });
    for (const a of [-.7, 0, .7]) b.at(Math.sin(a) * 1.5, .56, -.1 + Math.cos(a) * 1.5, a, () => { chunk(b, [[-.5, -.34, .28], [.5, -.34, .28], [-.42, .22, .22], [.42, .22, .22], [-.46, -.34, -.4], [.46, -.34, -.4], [-.4, .24, -.3], [.4, .24, -.3]], OCON2, .02, { rough: .95 }); b.box(.62, .17, .02, 0, .02, .262, 'k', { bevel: 0, rx: -.1 }); b.box(.86, .07, .24, 0, .2, .2, OCON); });
    for (const [a, t, r] of [[1.6, 1.75, .3], [2.3, 1.7, .26], [3.3, 1.72, .32], [4.2, 1.7, .28], [4.8, 1.74, .24]]) boulder(b, Math.sin(a) * t, .1, Math.cos(a) * t - .1, r);
    /* the post: boarded walls, dark openings framed in plank, pyramid roof */
    P(b, 0, -.35, 0, () => { const w = 1.16, h = 1.4, Y = .82, RC0 = 0x6a5238; b.box(w, h, w, 0, Y + h / 2, 0, 'p'); for (let i = 1; i < 9; i++) b.box(w + .012, .012, w + .012, 0, Y + i * h / 9, 0, 'k', { bevel: 0 }); for (const x of [-1, 1]) for (const z of [-1, 1]) b.box(.07, h, .07, x * w / 2, Y + h / 2, z * w / 2, RC0);
      for (let k = 0; k < 4; k++) b.at(0, Y, 0, k * HP, () => { const win = (y, W, H) => { b.box(W, H, .03, 0, y, w / 2 + .005, 'k', { bevel: 0 }); for (const s of [-1, 1]) { b.box(W + .1, .045, .05, 0, y + s * (H / 2 + .02), w / 2 + .02, RC0, { bevel: 0 }); b.box(.045, H, .05, s * (W / 2 + .02), y, w / 2 + .02, RC0, { bevel: 0 }); } }; if (k !== 2) { win(1.12, .4, .26); win(.24, .36, .28); } else { b.box(.44, .92, .04, 0, .47, w / 2 + .01, 0x5f6b4c); b.cyl(.02, .08, .15, .46, w / 2 + .05, 'm', { rz: HP, seg: 6 }); } });
      b.box(w + .16, .06, w + .16, 0, Y + h + .02, 0, RC0); b.loft([{ at: 0, pts: [[-.68, -.68], [.68, -.68], [.68, .68], [-.68, .68]] }, { at: .32, pts: [[-.02, -.02], [.02, -.02], [.02, .02], [-.02, .02]] }], 0, Y + h + .05, 0, 't', { axis: 'y', crease: .2, rough: .85 }); });
    /* concrete wire post beside it, ladder to the door */
    for (const [x, z] of [[-1.05, .35], [1.1, -.2]]) { b.cyl(.045, .85, x, 1.2, z, OCON2, { seg: 6 }); for (const y of [1.3, 1.55]) b.box(.03, .03, .1, x, y, z + .05, 'd', { bevel: 0 }); }
    b.meta.h = 2.8;
  }, { bare: true }),
  tunnel(b) {
    /* infiltration tunnel: rock knoll with a concrete mouth, mine rails and a tub */
    b.at(0, -G, 0, 0, () => { hill(b, -1.95, -1.95, 1.95, .55, (x, z) => 2.1 * bump(x, z, -1.95, 1.95, -1.95, .55, 1.0, .55) * (.8 + .4 * vn(x + 4, z + 2)), { st: .3, rug: .3, cut: (x, z, y) => z > -1.0 && Math.abs(x) < .72 && y < 1.75 }); });
    b.at(0, 0, .45, 0, () => { portal(b, 1.15, 1.3, 1.4, { col: OCON, cap: OCON2, t: .4, jamb: .7, head: .4, open: 1.9, door: 0x5c6348 }); b.box(1.5, .2, .06, 0, 1.58, .22, 't'); }); for (const s of [-1, 1]) b.box(.06, .07, 2.6, s * .3, .06, .7, 'm', { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.86, .05, .14, 0, .03, -.3 + i * .42, WOOD, { bevel: 0 });
    b.at(0, .06, 1.3, 0, () => { for (const s of [-1, 1]) for (const z of [-.2, .2]) b.cyl(.12, .06, s * .3, .12, z, 'd', { rz: HP, seg: 8 }); b.ext([[-.42, .18], [.42, .18], [.5, .62], [-.5, .62]], .66, 0, 0, 0, OLDI, { bevel: .03 }); b.sph(.36, 0, .58, 0, 0x6e6247, { half: 1, sy: .5, sz: 1.2, seg: 8, rough: 1 }); }); for (const s of [-1, 1]) b.at(s * 1.25, 0, 1.1, s * .5, () => bagWall(b, 1.0, 3)); boulder(b, -1.6, 0, .7, .26); boulder(b, 1.7, 0, .5, .22); pine(b, -1.15, 1.0, -1.0, 1.1); pine(b, .95, 1.1, -1.2, .9); rod(b, [1.2, 1.2, -.4], [1.2, 2.7, -.4], .02, 'k', 3);
    b.meta.h = 2.2;
  },
  bunker(b) {
    /* dugout: earth hump over stone walls, wide firing slit, brush on top */
    hill(b, -1.95, -1.95, 1.95, 1.1, (x, z) => Math.min(1.45, 1.55 * bump(x, z, -1.95, 1.95, -1.95, 1.1, 1.0, .5) * (.85 + .3 * vn(x * 1.2, z + 3))), { st: .3, rug: .22, cut: (x, z, y) => z > .3 && Math.abs(x) < 1.3 && y < 1.25 });
    P(b, 0, .95, 0, () => { b.box(3.1, .42, .5, 0, .2, 0, GRAN2); b.box(3.2, .3, .7, 0, 1.0, -.02, OCON); b.box(2.7, .36, .3, 0, .62, -.1, 'k', { bevel: 0 }); for (const s of [-1, 1]) b.box(.34, 1.1, .6, s * 1.45, .55, 0, OCON); b.box(.16, .4, .4, 0, .62, .02, OCON2); for (const x of [-.7, .7]) b.cyl(.035, 1.0, x, .64, .5, 'm', { rx: HP, seg: 6 }); b.box(3.0, .16, .06, 0, 1.03, .35, 't'); }); b.at(0, G, 1.6, 0, () => bagWall(b, 2.8, 2)); for (const [x, z, h] of [[-1.0, -.7, .8], [.9, -1.0, .9]]) pine(b, x, G + 1.2, z, h); boulder(b, 1.75, G, 1.3, .22); boulder(b, -1.8, G, 1.2, .25); b.box(1.5, .05, 1.1, 0, G + 1.62, -.4, 't', { rx: .06, rough: .9 }); whip(b, -.4, G + 1.4, -1.0, 1.5);
    b.meta.h = 1.9;
  },
  tower(b) {
    /* lookout: tapered stone base, stucco room, tiled cap, horns under the eaves */
    batter(b, 3.0, 3.0, 2.3, .5, .5, 0, G, 0, GRAN2, { r: .12 }); b.at(0, G, 1.5, [-.21, 0, 0], () => { b.box(.8, 1.3, .1, 0, .66, 0, DOOR); b.box(1.1, .16, .24, 0, 1.4, .02, GRAN); }); b.box(2.3, .18, 2.3, 0, G + 2.38, 0, TRIM); b.box(1.7, 1.3, 1.7, 0, G + 3.1, 0, PINK); b.box(1.9, .12, 1.9, 0, G + 3.8, 0, TRIM); const Y = G + 3.86;
    for (const x of [-1, 1]) for (const z of [-1, 1]) b.box(.16, 1.2, .16, x * .8, Y + .6, z * .8, DOOR); for (let k = 0; k < 4; k++) b.at(0, Y, 0, k * HP, () => { b.box(1.6, .42, .08, 0, .21, .84, k ? CREAM : 't'); b.at(0, -1.2, .85, 0, () => grid(b, 2, 1, .7, 1, .55, .36, .6, { frame: TRIM, lit: 2 })); }); b.box(2.0, .14, 2.0, 0, Y + 1.24, 0, TRIM); b.box(.9, .5, .9, 0, Y + .5, 0, 'd');
    hi(b, 0, Y + 1.36, 0, 0, () => hipRoof(b, 3.0, 3.0, 1.0, .2, TILE, { ridge: 't', lift: .3, step: .32 })); for (const s of [-1, 1]) b.at(s * 1.0, Y + .95, 0, s * HP, () => { b.lathe([[.05, 0], [.07, .16], [.13, .32], [.25, .46], [.23, .46], [.1, .28], [.001, .2]], 0, 0, 0, 0xb9b7a6, { seg: 10, crease: 1 }); }); b.at(.4, Y + .75, .95, 0, () => { b.cyl(.18, .22, 0, 0, 0, 'd', { rx: HP, seg: 10 }); b.cyl(.15, .02, 0, 0, .12, lamp(0xfff0c8), { rx: HP, seg: 10 }); });
    b.meta.h = 6.6;
  },
  traps(b) {
    /* rough concrete cubes meant to be toppled across a road, painted in warning bands */
    [[-1.05, -.95, .1, 1.35], [.95, -1.05, -.15, 1.2], [-.95, .95, -.2, 1.2], [1.0, .9, .12, 1.4]].forEach(([x, z, r, h], i) => b.at(x, 0, z, r, () => { batter(b, 1.35, 1.35, .22, .1, .1, 0, 0, 0, OCON2); batter(b, 1.1, 1.1, h - .2, .06, .06, 0, .2, 0, i % 2 ? OCON : GRAN2, { r: .09 }); b.box(1.12, .26, 1.12, 0, h * .62, 0, i % 3 ? KRED : 't', { rough: .9 }); for (const q of [-.25, .25]) b.torus(.1, .025, q, h + .03, 0, 'd', { seg: 6 }); }));
    b.meta.h = 1.5;
  },
};
