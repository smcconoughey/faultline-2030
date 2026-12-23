import { surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';
import { G, P, rod, bar, rb, arc, corr, hall, onRoof, wins, mdoor, roll, vent, ladder, rail, lattice, guys, whip, dish, tyre, bagWall, bagRing, drum, flag, light, crates, net, heap, lamp, GL, LIT, WARM, ASPH, YEL, WHT, WOOD, GALV, OLV } from '../models_bld.js';
import { hi, batter, fin, hipRoof, hill, boulder, pine, portal, horns, banner, missile, carrier, grid, pipe, tooth, smooth, vn, PADS } from './eastkit.js';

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
    hi(b, 0, Y + 3.42, z0 + .1, 0, () => hipRoof(b, 11.2, 7.7, 1.9, 6.2, TILE, { ridge: RIDGE, lift: .5 }));
    /* upper hall and its roof */
    const U = Y + 4.45; b.box(5.6, 2.0, 3.0, 0, U + .55, z0 + .1, CREAM, { rough: .9 }); b.box(5.9, .22, 3.3, 0, U + 1.5, z0 + .1, TRIM); for (const s of [-1, 1]) { b.at(0, U + .75, z0 + .1 + s * 1.5, s > 0 ? 0 : PI, () => { for (let i = 0; i < 7; i++) { b.box(.5, .8, .05, -2.25 + i * .75, .1, .01, TRIM, { bevel: 0 }); b.box(.38, .68, .05, -2.25 + i * .75, .1, .03, i % 3 === 1 ? GL : WARM, { bevel: 0 }); } for (let i = 0; i < 8; i++) b.box(.14, 1.2, .16, -2.62 + i * .75, .15, .05, DOOR); }); b.at(s * 2.8, U + .75, z0 + .1, s * HP, () => { for (const q of [-.7, .7]) b.box(.5, .8, .05, q, .1, .02, WARM, { bevel: 0 }); }); }
    hi(b, 0, U + 1.62, z0 + .1, 0, () => hipRoof(b, 7.2, 4.6, 1.6, 3.6, TILE, { ridge: RIDGE, lift: .5 }));
    /* side pavilions with flat roofs in the owner's colour */
    for (const s of [-1, 1]) { b.box(1.5, 1.7, 3.2, s * 5.0, G + 1.0, -4.0, MINT); }
    /* stair, carpet, plaza */
    for (let i = 0; i < 5; i++) b.box(4.2, .22, 1.7 - i * .3, 0, G + .1 + i * .21, 1.55 + (1.7 - i * .3) / 2, GRAN, { bevel: 0 }); b.at(0, G + .62, 2.42, [.58, 0, 0], () => b.box(1.7, .04, 2.0, 0, .03, 0, 't', { rough: .9 })); for (const s of [-1, 1]) { b.box(.4, 1.1, 1.9, s * 2.3, G + .55, 2.35, GRAN2); b.sph(.24, s * 2.3, G + 1.35, 3.0, GRAN, { seg: 8 }); }
    b.box(11.3, .04, 3.9, 0, G + .02, 3.75, GRAN2, { rough: .9 }); for (let i = 0; i < 7; i++) b.box(.05, .012, 3.9, -4.8 + i * 1.6, G + .05, 3.75, OCON2, { bevel: 0 }); b.box(3.0, .03, 2.3, 0, G + .055, 4.55, 't', { rough: .9 });
    for (const s of [-1, 1]) for (const x of [2.55, 3.75]) { b.box(.9, .22, .9, s * x, G + .1, 2.55, GRAN); b.cyl(.36, .5, s * x, G + .42, 2.55, 0x3d5a32, { seg: 8, rt: .7, rough: 1 }); }
    /* torch obelisk, loudspeakers, banners */
    P(b, 4.5, 4.4, 0, () => { batter(b, 1.8, 1.8, .4, .1, .1, 0, 0, 0, GRAN2); batter(b, 1.2, 1.2, .5, .1, .1, 0, .4, 0, GRAN); batter(b, .82, .82, 6.4, .17, .17, 0, .9, 0, TRIM, { r: .1 }); for (let k = 0; k < 4; k++) b.at(0, .9, 0, k * HP, () => bar(b, [0, .1, .42], [0, 6.3, .26], .16, .05, GRAN)); b.cyl(.44, .16, 0, 7.36, 0, GRAN, { seg: 10 }); b.lathe([[.22, 0], [.36, .28], [.4, .34], [.3, .36], [.001, .36]], 0, 7.42, 0, YEL, { axis: 'y', seg: 10, metal: .6, rough: .35 }); b.lathe([[.26, 0], [.38, .28], [.3, .62], [.14, .95], [.001, 1.2]], 0, 7.72, 0, [0xff4a1c, 0, 0, 0, .9, .3], { axis: 'y', seg: 9, crease: .4 }); });
    P(b, -4.9, 4.7, .3, () => horns(b, 4.6)); for (const s of [-1, 1]) for (const x of [3.05, 4.1]) banner(b, .62, 2.6, s * x, Y + 2.9, fz + 1.56, KRED); P(b, -3.2, 5.3, 0, () => flag(b, 5.2, 1.5));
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
    long(7.3, 2.3, 0, -2.6, MINT, { n: 9, door: 4, board: 1 }); P(b, 0, 0, 0, () => 0); long(4.4, 2.0, -1.55, 2.6, CREAM, { n: 5, door: 2 });
    /* earth yard with drill marks, climbing frame, parapet by the gate */
    b.box(7.4, .04, 2.5, 0, G + .02, .15, EAR, { rough: 1 }); for (let i = 0; i < 6; i++) b.box(.1, .02, 1.7, -2.6 + i * .95, G + .05, .1, WHT, { bevel: 0 });
    P(b, 2.6, .9, .1, () => { for (const x of [-.8, .8]) for (const z of [-.3, .3]) rod(b, [x, 0, z * 1.8], [x, 1.9, z * .2], .05, WOOD, 5); rod(b, [-.9, 1.9, 0], [.9, 1.9, 0], .05, WOOD, 5); for (let i = 0; i < 4; i++) rod(b, [-.6 + i * .4, 1.85, 0], [-.6 + i * .4, .3, 0], .02, 0xc9b98a, 4); });
    P(b, 3.0, 2.5, 0, () => { bagRing(b, .8, -2.4, 2.4, 4); }); P(b, 1.45, 3.6, 0, () => horns(b, 4.0)); P(b, 3.55, 3.6, 0, () => flag(b, 4.4)); P(b, 1.6, 2.2, .3, () => crates(b, 2)); for (const [x, z, h] of [[-3.55, -.95, 1.6], [3.6, -1.0, 1.4], [-3.55, 1.2, 1.3]]) pine(b, x, G, z, h);
    b.meta.h = 4.4;
  },
  factory(b) {
    /* tank works dug into a hill: concrete tunnel mouths, rails, brick stacks rising through the turf */
    const zp = .8, tun = [[-2.9, 3.0, 2.6], [1.5, 3.6, 3.1]];
    const hf = (x, z) => 5.0 * bump(x, z, -5.8, 5.8, -5.8, zp + .5, 1.6, 1.1) * (.82 + .36 * vn(x * .5 + 3, z * .5)) + 1.0 * bump(x, z, 1.5, 5.8, -5.8, -1, 1.8);
    hill(b, -5.8, -5.8, 5.8, zp + .5, hf, { cut: (x, z, y) => z > -1.2 && y < 3.4 && tun.some(q => Math.abs(x - q[0]) < q[1] / 2 + .35) });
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
    const y = G + .08, zr = -3.6, hf = (x, z) => Math.max(5.2 * bump(x, z, -7.85, -2.3, -7.85, zr + .5, 1.5, 1.0), 4.6 * bump(x, z, 4.3, 7.85, -7.85, 3.6, 1.3) * (x > 4.6 ? 1 : .9), 1.5 * bump(x, z, -4, 6, -7.85, -7.0, .5)) * (.8 + .4 * vn(x * .55 + 5, z * .55 + 2));
    const hx = 5.05, hz = -1.9; hill(b, -7.85, -7.85, 7.85, 3.6, hf, { st: .45, cut: (x, z, h) => (z > zr - 2.4 && h < 3.9 && Math.abs(x + 5.1) < 2.35) || (x < hx + 1.7 && Math.abs(z - hz) < 2.0 && h < 3.3) });
    P(b, -5.1, zr + .2, 0, () => { portal(b, 4.2, 3.2, 3.6, { col: OCON, cap: OCON2, open: 1.62, door: 0x5c6348, jamb: 1.2, head: 1.0, t: .9 }); b.box(4.4, .5, .08, 0, 3.75, .5, KRED); });
    P(b, hx, hz, -HP, () => { portal(b, 3.4, 2.6, 2.3, { col: OCON, cap: OCON2, open: 1.7, door: 0x5c6348, jamb: 1.0, head: .8 }); b.box(3.6, .3, .08, 0, 3.0, .4, 't'); });
    /* patched asphalt strip, grass verge */
    b.box(4.6, .06, 11.2, -5.1, G + .03, 2.1, ASPH, { rough: .9 }); b.box(4.2, .05, 3.4, -5.1, G + .03, -5.0, ASPH); for (let i = 0; i < 5; i++) b.box(.22, .02, 1.3, -5.1, y, -2.6 + i * 2.2, WHT, { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.32, .02, 1.0, -5.1 + (i - 2.5) * .68, y, 7.1, WHT, { bevel: 0 }); for (const [x, z, w, d] of [[-5.9, .6, 1.3, 1.8], [-4.2, 3.7, 1.1, 1.4], [-6.0, 5.2, .9, 1.2]]) b.box(w, .015, d, x, G + .068, z, 0x55534c, { bevel: 0 });
    for (let i = 0; i < 5; i++) for (const s of [-1, 1]) b.box(.16, .18, .16, -5.1 + s * 2.45, G + .1, -2.4 + i * 2.4, lamp(s > 0 ? 0xff9a50 : 0xfff0c0)); for (const s of [-1, 1]) b.box(.3, .06, 11.2, -5.1 + s * 2.65, G + .03, 2.1, OCON2, { bevel: 0 });
    /* apron of old concrete with the four stands */
    b.box(6.7, .05, 14.6, 1.1, G + .025, .55, OCON2, { rough: .95 }); for (let i = 0; i < 6; i++) b.box(6.7, .012, .06, 1.1, G + .055, -5.2 + i * 2.4, 0x5d584c, { bevel: 0 }); b.box(.12, .02, 14, -2.05, y - .02, .4, YEL, { bevel: 0 });
    b.meta.slots = []; for (const [px, pz] of PADS) { b.lathe([[1.35, 0], [1.6, 0], [1.6, .02], [1.35, .02]], px, G + .055, pz, 't', { axis: 'y', seg: 20 }); b.meta.slots.push([px, pz, -HP]); }
    /* control tower: stucco shaft, glazed cab, small tiled roof */
    const tx = 6.3, tz = 5.5; P(b, tx, tz, 0, () => { b.box(2.6, 1.9, 3.0, 0, .95, 0, MINT); b.box(2.7, .16, 3.1, 0, 1.95, 0, TRIM); b.box(2.5, .05, 2.9, 0, 2.05, 0, 't', { rough: .8 }); b.at(0, 0, 1.5, 0, () => { mdoor(b, .7, 1.4, DOOR); for (const q of [-.85, .85]) b.box(.5, .7, .05, q, 1.1, .03, WARM, { bevel: 0 }); }); b.at(-1.3, 0, 0, -HP, () => grid(b, 3, 1, .9, 1, 1.15, .5, .7, { frame: TRIM, mull: 1, lit: 6 })); b.box(1.5, 3.0, 1.5, 0, 3.4, -.3, CREAM); for (const s of [-1, 1]) for (const t of [-1, 1]) b.box(.2, 3.0, .2, s * .68, 3.4, -.3 + t * .68, TRIM); b.box(2.1, .16, 2.1, 0, 4.95, -.3, TRIM); b.box(1.7, .8, 1.7, 0, 5.4, -.3, GL); for (const s of [-1, 1]) for (const t of [-1, 0, 1]) { b.box(.1, .8, .1, s * .82, 5.4, -.3 + t * .82, TRIM); if (t === 0) b.box(.1, .8, .1, 0, 5.4, -.3 + s * .82, TRIM); } });
    hi(b, tx, G + 5.85, tz - .3, 0, () => hipRoof(b, 2.7, 2.7, .95, .2, TILE, { ridge: RIDGE, lift: .28, step: .3 }));
    b.part('radar', [6.2, G + 4.5, -5.6]); hi(b, 6.2, G + 4.5, -5.6, 0, () => { b.cyl(.1, 1.0, 0, .5, 0, 'd', { seg: 6 }); b.box(.4, .3, .4, 0, .9, 0, OLDI); for (let j = 0; j < 2; j++) { b.box(2.6, .05, .05, 0, 1.15 + j * .55, .1, 'd'); for (let i = 0; i < 6; i++) { const x = -1.2 + i * .48; b.box(.04, .04, .7, x, 1.15 + j * .55, .4, 'm', { bevel: 0 }); for (const z of [.25, .5, .72]) b.box(.03, .4, .03, x, 1.15 + j * .55, z, 'm', { bevel: 0 }); } } b.box(.05, .7, .05, 0, 1.4, .1, 'd'); }); b.part('body'); P(b, 6.2, -5.6, 0, () => b.cyl(.6, 4.5, 0, 2.2, 0, OCON2, { seg: 8 }));
    P(b, 7.3, 7.2, .4, () => horns(b, 3.8)); for (const [x, z, h] of [[-3.4, -6.4, 1.5], [-6.6, -5.0, 1.7], [6.9, -3.6, 1.6], [6.6, .6, 1.5], [7.0, 2.1, 1.2], [5.6, -7.0, 1.3], [-5.0, -6.8, 1.4]]) pine(b, x, G + hf(x, z) - .1, z, h); for (const [x, z, r] of [[-2.5, -3.0, .35], [4.5, 3.6, .36], [4.6, -4.6, .3]]) boulder(b, x, G, z, r);
    P(b, 5.2, 3.2, .3, () => { drum(b, 0, 0, OLDI); drum(b, .62, .1, OLV); });
    b.part('sock', [4.3, G + 3.0, 7.4]); b.lathe([[.24, 0], [.2, .4], [.16, .8], [.12, 1.2]], 4.3, G + 3.0, 6.2, 0xff7a20, { seg: 8 }); b.part('body'); b.cyl(.04, 3.0, 4.3, G + 1.5, 7.4, 'm', { seg: 4 });
    b.meta.h = 7; b.meta.flat = true;
  },
};
