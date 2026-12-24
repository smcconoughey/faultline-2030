import { S as K, surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';
import { G, P, rod, bar, rb, arc, corr, vault, shell, spanel, wins, mdoor, roll, ac, vent, ladder, rail, lattice, guys, whip, dish, radome, tyre, flag, container, lamp, GL, LIT, WARM, YEL, WHT } from '../models_bld.js';
import { hi, batter, fin, crest, hipRoof, missile, carrier, grid, pipe, tooth, smooth, stand } from './eastkit.js';
import { chunk } from '../units/east_kit.js';
import { carry, t96 } from './guns.js';
import { hq9, HQ9_TOP } from './hq9.js';
import { chinaBase } from './airfields.js';
import { pad94, changzheng } from './jiuquan.js';
import { df17, DF17_MID } from './df17.js';

/* white panels, blue glass, red bands, grey tile, light strips */
const WP = [0xcfccc2, 0, 0, .06, 0, .55], WP2 = [0xaeb0aa, 0, 0, .08, 0, .6], WP3 = [0x848b8d, 0, 0, .15, 0, .55], BG = [0x2b6db0, 0, 0, .6, 0, .13], BG2 = [0x1d4c80, 0, 0, .6, 0, .13], CR = [0xc3261c, 0, 0, .1, 0, .42], TG = 0x59636b, TR = 0x3c454b, PAV = 0xb4babb, PAV2 = 0x8f9799, TAR = 0x45494d, LED = [0x2f6f9c, 0, 0, .2, .04, .35], ORNG = 0xe07a20;
surf([TG], 'tile'); surf([PAV, PAV2], 'concrete'); surf([TAR], 'tarmac');
/* panel with softly rounded edges, long axis z */
const pod = (b, w, h, d, x, y, z, col, r = .3, o = {}) => b.loft([{ at: -d / 2, pts: K.rr(w, h, r, 0, 0, 4) }, { at: d / 2, pts: K.rr(w, h, r, 0, 0, 4) }], x, y + h / 2, z, col, { crease: .6, ...o });
/* glass wall on z = 0 between white mullions: w × h, n bays, m floors */
function curtain(b, w, h, n, m, o = {}) {
  b.box(w, h, .08, 0, h / 2, 0, o.glass ?? BG, { bevel: 0 }); const c = o.mull ?? WP; for (let i = 0; i <= n; i++) b.box(o.mw ?? .07, h, .14, (i / n - .5) * w, h / 2, .03, c, { bevel: 0 }); for (let j = 1; j < m; j++) b.box(w, .06, .12, 0, j * h / m, .03, c, { bevel: 0 });
  /* a few lit panes */
  if (o.lit !== 0) for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) if ((i * 7 + j * 11 + (o.seed || 0)) % 6 === 1) b.box(w / n - .1, h / m - .1, .1, (i + .5) * w / n - w / 2, (j + .5) * h / m, 0, [0xa9dcf6, 0, 0, .2, .22, .2], { bevel: 0 });
}
/* quadcopter carrier drone */
function drone(b, s = 1, col = WP) { pod(b, .5 * s, .2 * s, .7 * s, 0, .14 * s, 0, col, .08 * s); b.box(.3 * s, .1 * s, .34 * s, 0, .08 * s, 0, 'd'); for (const x of [-1, 1]) for (const z of [-1, 1]) { rod(b, [x * .2 * s, .26 * s, z * .24 * s], [x * .62 * s, .3 * s, z * .6 * s], .035 * s, 'd', 5); b.cyl(.05 * s, .12 * s, x * .62 * s, .34 * s, z * .6 * s, 'm', { seg: 6 }); b.cyl(.36 * s, .015, x * .62 * s, .41 * s, z * .6 * s, 0x4a5258, { seg: 14 }); } b.box(.1 * s, .04, .5 * s, 0, .35 * s, 0, 't', { bevel: 0 }); }
/* landing deck with a ring in the owner's colour */
const dock = (b, r = .85) => { b.cyl(r, .1, 0, .05, 0, WP3, { seg: 20 }); b.lathe([[r * .72, 0], [r * .9, 0], [r * .9, .02], [r * .72, .02]], 0, .1, 0, 't', { axis: 'y', seg: 20 }); for (let k = 0; k < 4; k++) b.box(.08, .06, .08, Math.sin(k * HP + .78) * r * .97, .12, Math.cos(k * HP + .78) * r * .97, LED, { bevel: 0 }); };
/* six-axis robot arm reaching toward +z */
function robot(b, a = 0, col = ORNG) { b.cyl(.34, .3, 0, .15, 0, WP3, { seg: 12 }); b.at(0, .3, 0, a, () => { b.cyl(.28, .3, 0, .15, 0, col, { seg: 12 }); bar(b, [0, .3, 0], [0, 1.5, -.35], .24, .24, col); b.cyl(.2, .42, 0, 1.5, -.35, 'd', { rz: HP, seg: 10 }); bar(b, [0, 1.5, -.35], [0, 1.75, .85], .18, .2, col); b.cyl(.14, .3, 0, 1.75, .85, 'd', { rz: HP, seg: 10 }); bar(b, [0, 1.75, .85], [0, 1.35, 1.1], .12, .12, 'm'); b.box(.3, .1, .3, 0, 1.3, 1.12, 'd'); }); }
/* clipped round tree in a white planter */
const rtree = (b, x, z, h = 1.5, y = G) => b.at(x, y, z, x * 3 + z, () => { b.box(.62, .26, .62, 0, .13, 0, WP); b.box(.5, .04, .5, 0, .26, 0, 0x4a3c2c, { bevel: 0 }); b.cyl(.05, h * .5, 0, .2 + h * .25, 0, 0x5b4632, { seg: 5 }); b.sph(h * .3, 0, h * .7, 0, 0x587f3a, { seg: 8, rough: 1 }); b.sph(h * .2, h * .16, h * .92, .05, 0x6b9446, { seg: 7, rough: 1 }); });
/* solar table */
const solar = (b, w, d) => { b.box(w, .05, d, 0, .28, 0, [0x14305c, 0, 0, .7, 0, .2], { rx: .22 }); b.box(w + .06, .03, d + .06, 0, .25, 0, 's', { rx: .22, bevel: 0 }); for (const s of [-1, 1]) b.box(.05, .26, .05, s * w * .35, .13, 0, 'm', { bevel: 0 }); };
/* tank of the ZTZ-99 kind under assembly or finished */
function ztz(b, col, full = 1) {
  b.ext([[-1.45, .3], [1.15, .3], [1.5, .58], [.95, .8], [-1.45, .84]], 1.0, 0, 0, 0, col, { bevel: .03 });
  for (const s of [-1, 1]) { b.ext([[-1.55, .45], [-1.25, .06], [1.15, .06], [1.55, .5], [1.4, .7], [-1.45, .7]], .3, s * .66, 0, 0, 'k', { bevel: .03 }); b.box(.08, .34, 2.5, s * .84, .58, -.1, col); b.box(.4, .05, 2.8, s * .66, .8, -.05, col); }
  if (full) { b.loft([{ at: .84, pts: [[-.62, -.95], [.62, -.95], [.7, .1], [.25, .85], [-.25, .85], [-.7, .1]] }, { at: 1.24, pts: [[-.52, -.9], [.52, -.9], [.5, .1], [.18, .5], [-.18, .5], [-.5, .1]] }], 0, 0, 0, col, { axis: 'y', crease: .3 }); rod(b, [0, 1.05, .6], [0, 1.15, 2.6], .06, col, 8); b.cyl(.17, .1, .22, 1.3, -.25, col, { seg: 8 }); }
}

export const CHINA = {
  slab: 0xa3aaac,
  hq(b) {
    /* white podium, glass hall behind red columns, one great hip roof of grey tile, side wings and light pylons */
    b.grime = 1; const z0 = -1.7; pod(b, 11.4, .9, 8.0, 0, G, z0, WP2, .12); b.box(11.0, .06, 7.6, 0, G + .92, z0, PAV); b.box(11.44, .1, 8.04, 0, G + .62, z0, LED, { bevel: 0 }); const Y = G + .92;
    b.box(7.6, 3.6, 4.6, 0, Y + 1.8, z0 - .2, WP); b.at(0, Y, z0 + 2.12, 0, () => curtain(b, 7.5, 3.5, 12, 3)); for (const s of [-1, 1]) b.at(s * 3.82, Y, z0 - .2, s * HP, () => curtain(b, 4.4, 3.5, 7, 3, { seed: 2 })); b.at(0, Y, z0 - 2.52, PI, () => curtain(b, 7.4, 3.5, 12, 3, { seed: 3, lit: 0 }));
    for (let i = 0; i < 8; i++) if (i < 3 || i > 4) for (const z of [z0 + 2.95]) { b.cyl(.19, 3.55, -4.2 + i * 1.2, Y + 1.78, z, CR, { seg: 12 }); b.cyl(.3, .18, -4.2 + i * 1.2, Y + .09, z, WP, { seg: 12 }); } for (const s of [-1, 1]) for (let i = 0; i < 4; i++) { b.cyl(.19, 3.55, s * 4.65, Y + 1.78, z0 + 1.6 - i * 1.5, CR, { seg: 12 }); b.cyl(.3, .18, s * 4.65, Y + .09, z0 + 1.6 - i * 1.5, WP, { seg: 12 }); }
    /* atrium: a glass prism in a red gate frame */
    b.box(2.5, 3.9, 1.7, 0, Y + 1.95, z0 + 3.0, BG2, { bevel: 0 }); b.at(0, Y, z0 + 3.86, 0, () => curtain(b, 2.4, 3.9, 4, 4, { seed: 5 })); for (const s of [-1, 1]) { b.at(s * 1.26, Y, z0 + 3.0, s * HP, () => curtain(b, 1.6, 3.9, 3, 4, { lit: 0 })); b.box(.42, 4.5, .5, s * 1.55, Y + 2.25, z0 + 3.95, CR); } b.box(4.0, .5, .56, 0, Y + 4.45, z0 + 3.95, CR); b.box(3.4, .18, .5, 0, Y + 3.98, z0 + 3.95, CR); b.box(3.5, .07, .06, 0, Y + 4.24, z0 + 4.2, LED, { bevel: 0 }); b.box(1.2, 1.9, .1, 0, Y + .95, z0 + 3.95, 'k'); for (const s of [-1, 1]) b.box(.5, 1.8, .05, s * .28, Y + .9, z0 + 4.0, [0x9fd4ee, 0, 0, .3, .2, .15], { bevel: 0 });
    /* eave beam with a light strip, bracket band, roof */
    b.box(9.9, .34, 6.4, 0, Y + 3.72, z0 + .1, CR); b.box(9.96, .08, 6.46, 0, Y + 3.62, z0 + .1, LED, { bevel: 0 }); for (let i = 0; i < 22; i++) for (const s of [-1, 1]) b.box(.18, .2, .3, -4.75 + i * .452, Y + 3.98, z0 + .1 + s * 3.24, i % 2 ? WP : BG2, { bevel: 0 }); b.box(9.4, .24, 6.0, 0, Y + 3.98, z0 + .1, WP);
    hi(b, 0, Y + 4.12, z0 + .1, 0, () => hipRoof(b, 11.7, 8.0, 2.7, 5.0, TG, { ridge: TR, glow: 0xb08a3a, lift: 1.05, thick: .2, step: .4 })); 
    /* flat-roofed wings in the owner's colour, pylons with array panels */
    for (const s of [-1, 1]) { P(b, s * 5.05, 3.4, 0, () => { pod(b, 1.5, 1.5, 3.6, 0, 0, 0, WP, .12); b.box(1.2, .06, 3.2, 0, 1.52, 0, 't', { rough: .6 }); b.at(0, 0, 1.82, 0, () => curtain(b, 1.1, 1.1, 2, 1)); b.at(s * .76, .3, 0, s * HP, () => curtain(b, 3.0, .7, 6, 1, { lit: 0 })); }); P(b, s * 5.2, -5.2, 0, () => { batter(b, .7, .7, 7.4, .12, .12, 0, 0, 0, WP, { rough: .45 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => bar(b, [0, .4, .36], [0, 7.2, .25], .08, .03, LED)); for (let k = 0; k < 3; k++) b.at(0, 7.0, 0, k * TAU / 3, () => b.box(.26, .9, .1, 0, 0, .4, WP2)); b.sph(.09, 0, 7.5, 0, lamp(0xff3020), { seg: 6 }); }); }
    /* stair, carpet, pools, flags */
    for (let i = 0; i < 4; i++) b.box(4.4, .24, 1.6 - i * .36, 0, G + .11 + i * .23, 2.28 + (1.6 - i * .36) / 2, WP, { bevel: 0 }); b.box(8.2, .04, 2.1, 0, G + .02, 4.85, PAV2); b.box(2.6, .03, 2.0, 0, G + .055, 4.85, 't', { rough: .7 }); for (const s of [-1, 1]) { b.box(1.7, .2, 1.7, s * 2.95, G + .08, 4.7, WP); b.box(1.45, .05, 1.45, s * 2.95, G + .18, 4.7, BG, { bevel: 0 }); P(b, s * 2.95, 4.7, 0, () => { b.cyl(.04, .5, 0, .35, 0, [0xcfeeff, 0, 0, 0, .3, .2], { seg: 5, rt: .4 }); }); P(b, s * 2.35, 5.5, 0, () => flag(b, 5.0, 1.4)); }
    for (const s of [-1, 1]) for (const z of [2.75, 5.55]) rtree(b, s * 3.95, z, 1.5); b.meta.h = 9;
  },
  barracks(b) {
    /* U-shaped white block with ribbon glazing round a running track */
    b.grime = 1; const H = 3.6, rib = (w, z) => { for (let j = 0; j < 3; j++) { b.box(w, .62, .08, 0, .75 + j * 1.12, z, BG, { bevel: 0 }); const n = Math.round(w / .62); for (let i = 0; i <= n; i++) b.box(.06, .66, .12, (i / n - .5) * w, .75 + j * 1.12, z + .01, WP, { bevel: 0 }); for (let i = 0; i < n; i++) if ((i * 5 + j * 3) % 4 === 0) b.box(w / n - .1, .52, .1, (i + .5) * w / n - w / 2, .75 + j * 1.12, z, WARM, { bevel: 0 }); } };
    P(b, 0, -2.85, 0, () => { b.at(0, 0, 0, HP, () => pod(b, 1.9, H, 7.5, 0, 0, 0, WP, .22)); b.at(0, 0, .95, 0, () => rib(3.4, .02)); b.at(0, 0, -.95, PI, () => rib(6.8, .02)); b.box(7.0, .05, 1.35, 0, H + .02, 0, PAV2); b.box(3.6, .06, 1.15, 0, H + .05, 0, 't', { rough: .7 }); });
    for (const s of [-1, 1]) P(b, s * 2.95, -.75, 0, () => { pod(b, 1.6, H, 2.6, 0, 0, .1, WP, .22); b.at(0, 0, 1.42, 0, () => rib(1.05, .0)); b.at(s * .8, 0, .1, s * HP, () => rib(2.1, .02)); b.at(-s * .8, 0, .3, -s * HP, () => rib(1.7, .02)); b.box(1.66, .2, 2.66, 0, H - .32, .1, CR); b.box(1.2, .05, 2.2, 0, H + .02, .1, PAV2); for (let i = 0; i < 2; i++) hi(b, 0, H + .02, -.4 + i * 1.0, 0, () => solar(b, 1.1, .8)); }); P(b, 0, -2.85, 0, () => b.at(0, 0, 0, HP, () => b.box(1.96, .2, 7.56, 0, H - .32, 0, CR)));
    for (const x of [-2.9, 2.9]) for (const z of [-3.2, -2.5]) hi(b, x, G + H + .04, z, 0, () => ac(b, .9)); for (const s of [-1, 1]) { rtree(b, s * 1.75, -.95, 1.5); rtree(b, s * 1.75, .1, 1.3); }
    /* glass stair drum over the door */
    P(b, 0, -1.75, 0, () => { b.cyl(.85, 4.3, 0, 2.15, 0, BG, { seg: 16 }); for (let k = 0; k < 9; k++) { const a = -HP + k * PI / 8; b.box(.07, 4.3, .07, Math.sin(a) * .86, 2.15, Math.cos(a) * .86, WP, { ry: a, bevel: 0 }); } for (const y of [1.3, 2.4, 3.5]) b.cyl(.88, .1, 0, y, 0, WP, { seg: 16 }); b.cyl(1.0, .18, 0, 4.36, 0, WP, { seg: 16 }); b.cyl(.8, .05, 0, 4.47, 0, 't', { seg: 16 }); b.box(1.0, 1.1, .3, 0, .55, .82, 'k'); b.box(1.5, .12, .9, 0, 1.2, 1.0, CR); });
    /* track with a pitch inside it, floodlights, flag, exercise bars */
    P(b, 0, 2.1, 0, () => { b.box(7.4, .03, 3.4, 0, .015, 0, PAV2); const o = []; for (let i = 0; i <= 10; i++) { const a = -HP + PI * i / 10; o.push([1.95 + Math.cos(a) * 1.5, Math.sin(a) * 1.5]); } for (let i = 0; i <= 10; i++) { const a = HP + PI * i / 10; o.push([-1.95 + Math.cos(a) * 1.5, Math.sin(a) * 1.5]); } const sc = k => o.map(q => [q[0] + (Math.abs(q[0]) > 1.95 ? (q[0] - Math.sign(q[0]) * 1.95) * (k - 1) : 0), q[1] * k]); b.extUp(o, .05, 0, .02, 0, 0xb5432c, { bevel: 0 }); for (const k of [.82, .98]) { b.extUp(sc(k), .012, 0, .062 + (1 - k) * .03, 0, WHT, { bevel: 0 }); b.extUp(sc(k - .025), .014, 0, .063 + (1 - k) * .03, 0, 0xb5432c, { bevel: 0 }); } b.extUp(sc(.66), .02, 0, .075, 0, 0x4d8a3c, { bevel: 0 }); b.box(.05, .012, 1.9, 0, .1, 0, WHT, { bevel: 0 }); b.lathe([[.36, 0], [.41, 0], [.41, .012], [.36, .012]], 0, .096, 0, WHT, { axis: 'y', seg: 14 }); for (const s of [-1, 1]) { b.box(.05, .5, .05, s * 2.55, .3, -.35, 'w', { bevel: 0 }); b.box(.05, .5, .05, s * 2.55, .3, .35, 'w', { bevel: 0 }); b.box(.05, .05, .75, s * 2.55, .55, 0, 'w', { bevel: 0 }); } });
    for (const s of [-1, 1]) P(b, s * 3.65, .55, 0, () => { b.cyl(.05, 4.4, 0, 2.2, 0, WP2, { seg: 6 }); b.box(.7, .3, .1, 0, 4.4, .06, WP); b.box(.6, .2, .04, 0, 4.38, .13, lamp(0xf2f8ff), { bevel: 0 }); }); b.at(0, G + 4.48, -1.75, 0, () => flag(b, 2.7, 1.2)); b.meta.h = 4.6;
  },
  factory(b) {
    /* automated works: long white hall with rounded shoulders, glazed robot line in front, drone decks on the roof */
    b.grime = 1; const W = 11.0, D = 6.6, H = 4.0, z0 = -2.3; P(b, 0, z0, 0, () => {
      b.at(0, 0, 0, HP, () => pod(b, D, H, W, 0, 0, 0, WP, .75, { rough: .4 })); b.box(W + .08, .5, D - 1.4, 0, 1.1, 0, WP2); for (let i = 0; i < 12; i++) b.at(-W / 2 + .45 + i * (W - .9) / 11, 0, 0, HP, () => { b.loft([{ at: -.03, pts: K.rr(D + .04, H + .02, .76, 0, 0, 4) }, { at: .03, pts: K.rr(D + .04, H + .02, .76, 0, 0, 4) }], 0, H / 2, 0, WP2, { crease: .6 }); });
      /* clerestory and strips */
      b.at(0, 2.95, D / 2 + .01, 0, () => { b.box(W - .4, .22, .08, 0, .42, 0, CR, { bevel: 0 }); b.box(W - .4, .06, .1, 0, .22, 0, LED, { bevel: 0 }); }); for (const s of [-1, 1]) b.at(s * (W / 2 + .02), 0, 0, s * HP, () => { b.at(0, 1.5, 0, 0, () => curtain(b, D - 2.2, 1.3, 7, 1)); b.box(D - 1.6, .06, .08, 0, 3.05, .02, LED, { bevel: 0 }); });
      /* glazed line bay with two robots over a hull, two shutter doors */
      b.at(-2.5, 0, D / 2, 0, () => { b.box(5.2, 2.85, .1, 0, 1.45, -.02, 0x1c2226); b.box(5.0, .06, 1.6, 0, .03, .6, TAR); for (const s of [-1, 0, 1]) b.box(.14, 2.85, .5, s * 2.55, 1.45, .2, WP); b.box(5.4, .22, 1.7, 0, 2.95, .7, WP); b.box(5.3, .07, .06, 0, 2.83, 1.5, LED, { bevel: 0 }); });
      b.at(2.95, 0, D / 2, 0, () => { for (const x of [-1.25, 1.25]) { b.box(2.2, 2.7, .1, x, 1.35, .03, WP3); for (let k = 0; k < 9; k++) b.box(2.2, .05, .06, x, .3 + k * .28, .09, WP2, { bevel: 0 }); b.box(2.4, .14, .3, x, 2.8, .1, CR); for (const s of [-1, 1]) b.box(.12, 2.8, .26, x + s * 1.16, 1.4, .1, WP); } });
      /* roof: skylight ribbons, coloured field, drone decks, plant */
      b.box(3.6, .07, D - 2.0, -.1, H + .02, 0, 't', { rough: .6 }); for (const x of [-4.0, -2.9]) { b.box(.62, .14, D - 2.0, x, H + .05, 0, BG, { bevel: 0 }); for (let k = 0; k < 6; k++) b.box(.68, .16, .05, x, H + .05, -(D - 2.0) / 2 + k * (D - 2.0) / 5, WP, { bevel: 0 }); }
      for (const [x, z] of [[2.75, -1.35], [2.75, 1.15], [4.3, -.1]]) hi(b, x, H + .02, z, 0, () => dock(b, .85)); hi(b, 2.75, H + .12, -1.35, .4, () => drone(b, 1.05)); hi(b, 2.75, H + .12, 1.15, -.5, () => drone(b, 1.05)); hi(b, 4.3, H + 1.3, -.1, .9, () => drone(b, 1.05)); for (const z of [-1.4, 0, 1.4]) hi(b, -.1, H + .06, z, HP, () => ac(b, 1.1));
    });
    b.box(11.4, .04, 3.6, 0, G + .02, 3.95, TAR, { rough: .85 }); b.box(11.0, .02, .1, 0, G + .05, 5.55, YEL, { bevel: 0 });
    P(b, -2.5, 2.4, HP, () => { b.box(1.3, .3, 5.0, 0, .15, 0, WP3); b.box(1.0, .06, 5.0, 0, .32, 0, 'k', { bevel: 0 }); for (let i = 0; i < 9; i++) b.cyl(.06, 1.1, 0, .36, -2.2 + i * .55, 's', { rz: HP, seg: 6 }); b.at(0, .36, .9, 0, () => ztz(b, WP2, 0)); b.at(0, .36, -1.4, 0, () => b.box(.9, .5, 1.2, 0, .3, 0, WP3)); }); P(b, -4.2, 3.75, 2.5, () => robot(b, 0)); P(b, -1.2, 3.75, PI + .5, () => robot(b, 0)); P(b, -2.7, 3.95, PI, () => robot(b, 0));
    P(b, 1.75, 3.6, 0, () => ztz(b, 'p')); P(b, 4.25, 3.6, 0, () => ztz(b, 'p')); for (const s of [-1, 1]) for (const x of [1.75, 4.25]) b.box(.08, .02, 3.0, x + s * 1.1, G + .05, 3.9, YEL, { bevel: 0 });
    for (const x of [-5.5, 5.5]) P(b, x, 5.3, 0, () => { b.cyl(.06, 3.8, 0, 1.9, 0, WP2, { seg: 6 }); b.box(.8, .08, .24, 0, 3.8, .1, WP); b.box(.7, .03, .18, 0, 3.75, .1, lamp(0xeaf6ff), { bevel: 0 }); }); b.meta.h = 5.6;
  },
  airfield: chinaBase,
  power(b) {
    /* white containment dome, turbine hall with a glass flank, striped vent stack */
    b.grime = 1; const cx = -1.65, cz = -1.3; P(b, cx, cz, 0, () => {
      b.cyl(2.2, .5, 0, .25, 0, WP2, { seg: 32 }); const pr = [[1.95, .5], [1.95, 3.6], [2.05, 3.62], [2.05, 3.86], [1.93, 3.9]]; for (let i = 0; i <= 8; i++) { const a = i / 8 * HP; pr.push([1.9 * Math.cos(a), 3.92 + 1.55 * Math.sin(a)]); } b.lathe(pr, 0, 0, 0, WP, { axis: 'y', seg: 32, rough: .42, crease: .6 });
      b.cyl(1.98, .5, 0, 2.55, 0, CR, { seg: 32 }); b.cyl(1.975, .1, 0, 2.1, 0, LED, { seg: 32 }); const rib = []; for (let i = 0; i <= 6; i++) { const a = i / 6 * HP * .94; rib.push([1.92 * Math.cos(a), 3.93 + 1.57 * Math.sin(a)]); } for (let k = 0; k < 12; k++) { const a = k * TAU / 12; b.at(0, 0, 0, a, () => b.box(.2, 3.0, .14, 0, 2.05, 1.98, WP2)); } b.lathe([[1.62, 4.77], [1.36, 5.03], [1.39, 5.07], [1.66, 4.8]], 0, 0, 0, 't', { axis: 'y', seg: 32 }); b.cyl(.42, .3, 0, 5.5, 0, WP2, { seg: 14 }); b.cyl(.3, .1, 0, 5.68, 0, 'd', { seg: 12 });
      b.at(Math.sin(.5) * 2.1, 0, Math.cos(.5) * 2.1, .5, () => { b.box(1.0, 1.5, .7, 0, .75, 0, WP2); b.cyl(.36, .1, 0, .85, .36, 'd', { rx: HP, seg: 14 }); b.box(1.04, .1, .74, 0, 1.52, 0, CR); });
    });
    /* turbine hall */
    P(b, 2.35, -.55, 0, () => { b.box(2.7, 2.0, 6.2, 0, 1.0, 0, WP); const n = 8, top = []; for (let i = 0; i <= n; i++) { const t = i / n; top.push([-1.55 + t * 3.1, 2.1 + .75 * Math.sin(PI * (.2 + t * .62))]); } const w = top.map(q => [q[0], q[1] - .16]).reverse(); b.loft([{ at: -3.25, pts: top.concat(w) }, { at: 3.25, pts: top.concat(w) }], 0, 0, 0, WP, { crease: .9, rough: .42 }); const up = top.map(q => [q[0], q[1] + .05]).slice(1, 8), dn = top.slice(1, 8).reverse(); b.loft([{ at: -1.9, pts: up.concat(dn) }, { at: 1.9, pts: up.concat(dn) }], 0, 0, 0, 't', { crease: .9, rough: .6 }); b.ext([[-1.3, 1.9], [1.3, 1.9], [1.3, 2.55], [0, 2.75], [-1.3, 2.45]], 6.1, 0, 0, 0, BG2, { ry: -HP, bevel: 0 }); b.at(1.38, .35, 0, HP, () => curtain(b, 5.7, 1.5, 9, 2)); b.at(0, .3, 3.13, 0, () => curtain(b, 2.3, 1.6, 4, 2, { seed: 1 })); b.at(-1.38, .35, .9, -HP, () => curtain(b, 3.4, 1.4, 6, 2, { lit: 0 })); b.box(2.78, .12, 6.28, 0, .3, 0, CR); });
    for (const z of [-1.7, -.9]) { pipe(b, [[cx + 1.6, G + 2.0, z], [.7, G + 2.0, z], [1.1, G + 1.7, z]], .17, WP2, { ring: .5, ringCol: CR, seg: 10 }); }
    /* stack, switchgear, cooling fans */
    P(b, -3.3, 1.9, 0, () => { b.cyl(.34, 7.0, 0, 3.5, 0, WP, { seg: 14, rt: .76 }); for (const y of [5.0, 5.9, 6.7]) b.cyl(.31 - (y - 5) * .012, .42, 0, y, 0, CR, { seg: 14 }); b.cyl(.55, .3, 0, .15, 0, WP3, { seg: 12 }); b.sph(.08, .3, 7.0, 0, lamp(0xff3020), { seg: 6 }); });
    b.box(4.2, .04, 1.9, -1.1, G + .02, 2.9, PAV2); for (let i = 0; i < 3; i++) P(b, -1.95 + i * 1.15, 2.75, 0, () => { pod(b, .95, .95, 1.1, 0, .08, 0, WP2, .08); b.cyl(.34, .06, 0, 1.06, 0, 'd', { seg: 14 }); b.box(.62, .04, .06, 0, 1.1, 0, WP3, { bevel: 0 }); b.box(.06, .04, .62, 0, 1.1, 0, WP3, { bevel: 0 }); b.box(.7, .06, .04, 0, .75, .56, LED, { bevel: 0 }); }); b.meta.h = 6; b.meta.smoke = [[-3.3, G + 7.1, 1.9]];
  },
  power2(b) {
    /* pebble-bed plant: two slim white reactor drums in a red frame with a glass bridge between */
    b.grime = 1; for (const s of [-1, 1]) P(b, s * 1.85, -1.0, 0, () => { b.cyl(1.6, .5, 0, .25, 0, WP2, { seg: 28 }); b.lathe([[1.38, .5], [1.38, 6.0], [1.28, 6.4], [.95, 6.75], [.5, 6.9], [.001, 6.92]], 0, 0, 0, WP, { axis: 'y', seg: 28, rough: .42, crease: .6 }); for (let k = 0; k < 14; k++) b.at(0, 0, 0, k * TAU / 14, () => b.box(.12, 5.2, .1, 0, 3.2, 1.4, WP2, { bevel: 0 })); for (const y of [1.4, 5.7]) b.cyl(1.45, .3, 0, y, 0, CR, { seg: 28 }); for (const y of [2.6, 3.8]) b.cyl(1.4, .1, 0, y, 0, LED, { seg: 28 }); b.lathe([[1.2, 6.55], [.7, 6.88], [.72, 6.93], [1.24, 6.6]], 0, 0, 0, 't', { axis: 'y', seg: 28 }); b.cyl(.24, .7, 0, 7.2, 0, WP2, { seg: 12 }); });
    P(b, 0, -1.0, 0, () => { b.box(1.3, 5.4, 1.7, 0, 2.7, 0, WP2); b.at(0, .4, .88, 0, () => curtain(b, 1.15, 4.8, 2, 7)); for (const s of [-1, 1]) b.box(.2, 6.3, .3, s * .62, 3.15, .92, CR); b.box(1.5, .3, 1.9, 0, 6.2, 0, CR); b.box(1.2, .06, 1.6, 0, 6.38, 0, 't'); });
    P(b, 0, 2.4, 0, () => { b.at(0, 0, 0, HP, () => pod(b, 2.4, 1.7, 7.2, 0, 0, 0, WP, .28)); b.at(0, .35, 1.22, 0, () => curtain(b, 6.6, 1.0, 12, 1)); b.box(7.24, .14, 2.44, 0, .22, 0, CR); b.box(3.0, .05, 1.7, -1.4, 1.72, 0, 't', { rough: .6 }); for (let i = 0; i < 3; i++) b.at(.9 + i * .95, 1.7, 0, 0, () => { b.cyl(.38, .24, 0, .12, 0, WP2, { seg: 14 }); b.cyl(.3, .04, 0, .26, 0, 'd', { seg: 12 }); }); }); for (const s of [-1, 1]) pipe(b, [[s * 1.85, G + 1.0, .3], [s * 1.85, G + 1.0, 1.4]], .24, WP3, { ringCol: CR, seg: 10 });
    b.meta.h = 7.5; b.meta.smoke = [[-1.85, G + 7.6, -1.0], [1.85, G + 7.6, -1.0]];
  },
  depot(b) {
    /* container yard under a white rail-mounted gantry */
    b.grime = 1; const CC = [0xb4322a, 0x2f6fae, 0xd9dcda, 0xd98a2b, 0x2f7f86, 0xb4322a, 0x2f6fae]; b.box(9.6, .04, 9.6, 0, G + .02, 0, TAR, { rough: .85 }); for (const x of [-4.35, 3.05]) b.box(.16, .07, 9.4, x, G + .06, 0, 'm', { bevel: 0 });
    const box = (x, y, z, c) => b.at(x, y, z, 0, () => { b.box(2.9, .98, 1.1, 0, .5, 0, c, { rough: .7 }); for (let i = 0; i < 9; i++) for (const s of [-1, 1]) b.box(.08, .8, .05, -1.28 + i * .32, .5, s * .555, c, { bevel: 0 }); for (const s of [-1, 1]) for (const q of [-1, 1]) b.box(.1, 1.0, .1, s * 1.43, .5, q * .53, 'd', { bevel: 0 }); for (const s of [-1, 1]) b.box(.05, .84, .08, 1.47, .5, s * .2, WP2, { bevel: 0 }); });
    const F = G + .05; [[-2.55, -3.9, 3], [.55, -3.9, 2], [-2.55, -2.65, 3], [.55, -2.65, 3], [-2.55, -1.4, 1], [.55, -1.4, 2], [-2.55, 2.9, 2], [.55, 2.9, 1], [-2.55, 4.15, 1]].forEach(([x, z, n], i) => { for (let k = 0; k < n; k++) box(x, F + k * 1.0, z, CC[(i * 3 + k * 2) % 7]); });
    /* gantry: four braced legs, twin box beams, trolley with a box on its spreader */
    b.at(-.65, G, .75, 0, () => { const H = 5.3; for (const x of [-3.7, 3.7]) { for (const z of [-1.5, 1.5]) { bar(b, [x, .5, z], [x, H, z * .55], .36, .36, WP); b.box(.5, .4, .9, x, .28, z, CR); for (const q of [-.25, .25]) b.cyl(.17, .3, x, .2, z + q, 'k', { rz: HP, seg: 10 }); } bar(b, [x, 1.4, -1.3], [x, 1.4, 1.3], .24, .24, WP); bar(b, [x, 1.4, -1.25], [x, H - .5, .8], .13, .13, WP2); } for (const z of [-.72, .72]) { b.box(9.5, .55, .42, .5, H + .1, z, WP); b.box(9.52, .12, .44, .5, H - .1, z, CR, { bevel: 0 }); b.box(8.6, .05, .34, .5, H + .4, z, 't', { rough: .6 }); } for (const x of [-4.1, 5.1]) b.box(.35, .5, 1.6, x, H + .1, 0, WP);
      b.at(.9, H, 0, 0, () => { b.box(1.5, .6, 2.0, 0, .72, 0, WP2); b.box(1.0, .5, .8, 0, 1.2, 0, CR); b.box(1.4, .05, .06, 0, .7, 1.02, LED, { bevel: 0 }); b.box(.7, .8, .7, -1.2, -.6, .5, WP); b.box(.72, .45, .72, -1.2, -.6, .52, BG, { bevel: 0 }); for (const x of [-.5, .5]) for (const z of [-.3, .3]) rod(b, [x, .4, z], [x, -1.35, z], .03, 'k', 4); b.box(2.6, .16, .8, 0, -1.4, 0, YEL); b.at(0, 0, 0, 0, () => box(0, -2.5, 0, 0x2f6fae)); }); });
    /* automated carriers, dispatch cabin */
    P(b, .5, .95, HP, () => { b.box(1.2, .34, 2.6, 0, .32, 0, WP); b.box(1.22, .08, 2.62, 0, .3, 0, LED, { bevel: 0 }); for (const s of [-1, 1]) for (const z of [-.95, -.35, .35, .95]) b.cyl(.18, .16, s * .56, .18, z, 'k', { rz: HP, seg: 10 }); }); P(b, 1.9, 4.25, HP, () => { b.box(1.2, .34, 2.6, 0, .32, 0, WP); b.box(1.22, .08, 2.62, 0, .3, 0, LED, { bevel: 0 }); for (const s of [-1, 1]) for (const z of [-.95, -.35, .35, .95]) b.cyl(.18, .16, s * .56, .18, z, 'k', { rz: HP, seg: 10 }); });
    P(b, 4.05, -2.9, 0, () => { pod(b, 1.4, 2.4, 3.4, 0, 0, 0, WP, .2); b.at(0, 1.25, 1.72, 0, () => curtain(b, 1.0, .8, 2, 1)); b.at(.72, 1.25, 0, HP, () => curtain(b, 2.8, .8, 5, 1, { seed: 3 })); b.box(1.44, .12, 3.44, 0, .9, 0, CR); b.box(1.1, .05, 2.9, 0, 2.42, 0, 't', { rough: .6 }); hi(b, 0, 2.45, 1.0, .5, () => drone(b, .8)); b.at(0, 0, 1.7, 0, () => mdoor(b, .5, .85, 'd')); }); for (const [x, z] of [[4.5, 4.5], [4.5, .4]]) P(b, x, z, 0, () => { b.cyl(.06, 4.4, 0, 2.2, 0, WP2, { seg: 6 }); b.box(.7, .1, .3, 0, 4.4, 0, WP); b.box(.6, .03, .22, 0, 4.34, 0, lamp(0xeaf6ff), { bevel: 0 }); });
    b.meta.h = 6.4;
  },
  tech(b) {
    /* signals tower: glass podium, tapered white mast wearing three big arrays, rings of panel antennas */
    b.grime = 1; const cz = -.4; P(b, 0, cz, 0, () => {
      b.cyl(3.35, .3, 0, .15, 0, WP2, { seg: 6 }); b.cyl(3.0, 1.5, 0, 1.0, 0, BG, { seg: 6 }); for (let k = 0; k < 6; k++) b.at(0, 0, 0, k * TAU / 6 + TAU / 12, () => { for (let i = 0; i <= 6; i++) b.box(.07, 1.5, .1, -1.5 + i * .5, 1.0, 2.6, WP, { bevel: 0 }); b.box(3.0, .06, .1, 0, 1.0, 2.6, WP, { bevel: 0 }); for (const i of [1, 4]) if ((i + k) % 2) b.box(.4, .66, .06, -1.75 + i * .5 + .5, 1.38, 2.6, [0xa9dcf6, 0, 0, .2, .22, .2], { bevel: 0 }); }); b.cyl(3.3, .24, 0, 1.86, 0, WP, { seg: 6 }); b.cyl(3.33, .07, 0, 1.78, 0, LED, { seg: 6 }); b.cyl(2.9, .06, 0, 2.0, 0, 't', { seg: 6, rough: .6 });
      b.lathe([[1.35, 2.0], [1.1, 3.0], [.9, 5.6], [.62, 7.2], [.5, 7.9], [.001, 7.95]], 0, 0, 0, WP, { axis: 'y', seg: 6, crease: .3, rough: .42 });
      /* arrays: dark tiles in a white bezel */
      for (let k = 0; k < 3; k++) b.at(0, 0, 0, k * TAU / 3 + TAU / 12, () => b.at(0, 4.15, 1.0, [-.18, 0, 0], () => { pod(b, 2.0, 2.5, .34, 0, -1.25, .05, WP, .18); b.box(1.62, 2.1, .05, 0, 0, .23, 0x28333c, { bevel: 0 }); for (let i = 0; i < 5; i++) for (let j = 0; j < 7; j++) b.box(.24, .22, .04, -.62 + i * .31, -.87 + j * .29, .26, 0x9a7a3a, { bevel: 0 }); b.box(1.9, .1, .36, 0, -1.02, .06, CR, { bevel: 0 }); }));
      for (const [y, r] of [[5.95, 1.15], [6.75, 1.0]]) { b.cyl(r, .1, 0, y, 0, WP2, { seg: 18 }); b.cyl(r + .02, .04, 0, y - .06, 0, LED, { seg: 18 }); for (let k = 0; k < 9; k++) { const a = k * TAU / 9; b.at(Math.sin(a) * r, y + .4, Math.cos(a) * r, a, () => b.box(.24, .68, .1, 0, 0, .02, WP)); } } b.cyl(.07, 1.1, 0, 8.4, 0, CR, { seg: 8 }); b.sph(.1, 0, 9.0, 0, lamp(0xff3020), { seg: 6 });
      b.at(0, 0, 0, TAU / 12, () => { b.box(1.4, 1.5, .5, 0, .85, 2.75, WP); b.box(.9, 1.1, .1, 0, .7, 3.0, 'k'); b.box(1.6, .14, .9, 0, 1.6, 2.95, CR); });
    });
    b.part('radar', [2.2, G + 2.1, cz + .4]); hi(b, 2.2, G + 2.1, cz + .4, 0, () => { b.cyl(.1, .36, 0, .15, 0, WP2, { seg: 8 }); b.at(0, .3, 0, [-.2, 0, 0], () => { pod(b, 1.2, .74, .16, 0, 0, 0, WP, .08); b.box(1.04, .58, .04, 0, .37, .09, 'd', { bevel: 0 }); }); }); b.part('body'); hi(b, -2.0, G + 2.05, cz - .9, .6, () => dish(b, .62, .8));
    b.box(7.5, .04, 1.2, 0, G + .02, 3.25, PAV2); for (const x of [-3.0, -2.2, 2.2, 3.0]) P(b, x, 3.2, 0, () => { pod(b, .56, 1.0, .7, 0, 0, 0, WP, .06); b.box(.4, .7, .04, 0, .52, .36, 'd', { bevel: 0 }); b.box(.06, .6, .05, .1, .52, .37, LED, { bevel: 0 }); }); for (const [x, z] of [[-3.5, -3.3], [3.5, -3.3], [-1.15, 3.4], [1.15, 3.4], [-3.5, 1.9], [3.5, 1.9]]) rtree(b, x, z, 1.35); b.meta.h = 8.6;
  },
  heavy(b) {
    /* integrated steelworks: press hall with a red inclined gallery climbing to a head tower, white silos, ringed stack */
    b.grime = 1; b.box(11.5, .04, 11.5, 0, G + .02, 0, PAV2); P(b, 1.3, -2.6, 0, () => { const W = 8.6, D = 5.6, H = 3.6; b.at(0, 0, 0, HP, () => pod(b, D, H, W, 0, 0, 0, WP, .3)); for (let i = 0; i < 10; i++) b.box(.14, H + .03, D + .05, -W / 2 + .4 + i * (W - .8) / 9, H / 2, 0, WP2, { bevel: 0 }); b.at(0, 1.9, D / 2 + .02, 0, () => curtain(b, W - .6, 1.0, 16, 1)); b.box(W + .05, .2, D + .05, 0, 1.72, 0, CR); b.box(W + .05, .06, D + .06, 0, 3.05, 0, LED, { bevel: 0 });
      /* raised lantern in the owner's colour */
      b.at(0, 0, 0, HP, () => pod(b, 2.6, .9, W - 1.4, 0, H, 0, WP2, .2)); b.box(W - 2.0, .06, 2.0, 0, H + .92, 0, 't', { rough: .6 }); for (const s of [-1, 1]) b.box(W - 1.7, .4, .06, 0, H + .45, s * 1.31, BG, { bevel: 0 });
      for (const x of [-2.6, 2.6]) b.at(x, 0, D / 2 + .02, 0, () => { b.box(2.0, 1.55, .1, 0, .78, .03, 'k'); b.box(2.3, .16, .4, 0, 1.6, .12, CR); b.box(1.7, .5, .06, 0, .4, .07, [0xe83a04, 0, 0, 0, .75, .5], { bevel: 0 }); }); });
    /* four silos in a row */
    for (let i = 0; i < 4; i++) P(b, -4.55, -4.7 + i * 1.95, 0, () => { b.lathe([[.9, 0], [.9, 4.9], [.78, 5.2], [.4, 5.42], [.001, 5.45]], 0, 0, 0, WP, { axis: 'y', seg: 20, rough: .42, crease: .6 }); for (const y of [1.2, 2.6]) b.cyl(.92, .08, 0, y, 0, WP3, { seg: 20 }); b.cyl(.925, .34, 0, 4.3, 0, i % 2 ? CR : 't', { seg: 20 }); b.cyl(.92, .06, 0, 3.85, 0, LED, { seg: 20 }); }); b.box(.7, .16, 6.4, -4.55, G + 5.6, -1.8, WP2); b.box(.5, .35, 6.0, -4.55, G + 5.85, -1.8, CR);
    /* gallery from the yard to the head house */
    P(b, -4.55, 2.9, 0, () => { b.box(1.5, 7.0, 1.5, 0, 3.5, -.6, WP); b.at(0, .5, .17, 0, () => curtain(b, 1.1, 5.9, 2, 7)); b.box(1.56, .3, 1.56, 0, 6.5, -.6, CR); b.box(1.2, .06, 1.2, 0, 7.02, -.6, 't'); }); bar(b, [4.6, G + .9, 4.2], [-3.9, G + 6.1, 2.5], .95, .95, CR); bar(b, [4.55, G + 1.47, 4.18], [-3.9, G + 6.65, 2.49], .7, .1, WP); for (const [x, y, z] of [[2.3, 2.1, 3.74], [-.4, 3.8, 3.2]]) for (const s of [-1, 1]) bar(b, [x + s * .5, G, z], [x, G + y, z], .16, .16, WP); P(b, 4.75, 4.3, 0, () => { pod(b, 1.7, 1.7, 1.7, 0, 0, 0, WP, .16); b.cyl(.6, .7, 0, 1.9, 0, WP3, { seg: 4, rt: 1.35, ry: .78 }); b.box(1.74, .16, 1.74, 0, 1.2, 0, CR); });
    for (const x of [-1.6, .3, 2.2]) P(b, x + 1.2, -5.35, 0, () => { b.box(1.3, 1.2, .5, 0, 2.6, 0, WP3); b.cyl(.2, 1.9, 0, 4.0, 0, WP2, { seg: 10 }); }); pipe(b, [[3.9, G + 3.2, .15], [5.0, G + 3.2, .15], [5.0, G + 3.2, .6]], .28, WP2, { ring: .5, ringCol: CR, seg: 10 }); P(b, 2.6, 2.0, 0, () => { b.box(1.9, .9, 1.0, 0, .45, 0, WP2); for (let i = 0; i < 3; i++) { b.cyl(.24, .05, -.6 + i * .6, .92, 0, 'd', { seg: 12 }); } b.box(1.94, .12, 1.04, 0, .3, 0, CR); });
    /* stack, coils, ladle on rails */
    P(b, 5.0, .9, 0, () => { b.cyl(.5, 9.0, 0, 4.5, 0, WP, { seg: 16, rt: .72 }); for (const y of [6.4, 7.5, 8.5]) b.cyl(.45 - (y - 5) * .02, .5, 0, y, 0, CR, { seg: 16 }); b.cyl(.75, .4, 0, .2, 0, WP3, { seg: 12 }); }); for (let i = 0; i < 5; i++) b.lathe([[.18, -.34], [.44, -.34], [.44, .34], [.18, .34]], -2.6 + i * .98, G + .46, 5.2, i % 2 ? 's' : 0xa7b0b6, { axis: 'x', seg: 14, metal: .75, rough: .35 }); for (let i = 0; i < 3; i++) b.lathe([[.18, -.34], [.44, -.34], [.44, .34], [.18, .34]], -2.1 + i * .98, G + 1.22, 5.2, 's', { axis: 'x', seg: 14, metal: .75, rough: .35 });
    b.meta.h = 7.4; b.meta.smoke = [[5.0, G + 9.2, .9]];
  },
  cyber(b) {
    /* data hall: dark glass monoliths traced with light, one great white radome */
    b.grime = 1; const DG = [0x182430, 0, 0, .6, 0, .13]; P(b, 0, -.9, 0, () => {
      b.box(7.4, .4, 5.4, 0, .2, 0, WP); b.box(7.0, 2.3, 5.0, 0, 1.5, 0, DG, { bevel: 0 }); b.box(7.3, .3, 5.3, 0, 2.7, 0, WP); b.box(7.34, .07, 5.34, 0, 2.55, 0, LED, { bevel: 0 });
      /* traces of light running up the glass */
      for (const [ry, L, dd] of [[0, 7.0, 2.52], [HP, 5.0, 3.52], [-HP, 5.0, 3.52]]) b.at(0, .45, 0, ry, () => { for (let i = 0; i < 9; i++) { const x = (i / 8 - .5) * (L - .7), h = .6 + ((i * 7) % 5) * .32; b.box(.05, h, .04, x, h / 2, dd, LED, { bevel: 0 }); b.box((L - .7) / 8 * .6, .05, .04, x + (i % 2 ? -1 : 1) * (L - .7) / 8 * .3, h, dd, LED, { bevel: 0 }); } });
      for (const x of [-2.75, 2.75]) b.box(.3, 2.6, .5, x, 1.45, 2.55, WP);
      b.box(3.0, .05, 4.4, -2.0, 2.87, 0, 't', { rough: .6 }); b.at(1.85, 2.8, .1, 0, () => { b.cyl(1.35, .5, 0, .25, 0, WP2, { seg: 20 }); b.cyl(1.37, .07, 0, .42, 0, LED, { seg: 20 }); const g = []; for (let i = 0; i <= 10; i++) { const a = -.75 + i / 10 * (HP + .75); g.push([1.72 * Math.cos(a), 1.72 + 1.72 * Math.sin(a)]); } b.lathe(g, 0, .1, 0, WP, { axis: 'y', seg: 18, crease: .1, rough: .5 }); });
      for (let i = 0; i < 2; i++) for (let j = 0; j < 3; j++) b.at(-2.75 + i * 1.5, 2.9, -1.4 + j * 1.4, 0, () => { b.box(1.1, .34, 1.0, 0, .17, 0, WP); b.cyl(.38, .05, 0, .36, 0, 'd', { seg: 14 }); b.box(.7, .04, .06, 0, .4, 0, WP3, { bevel: 0 }); });
    });
    for (const s of [-1, 1]) rtree(b, s * 1.3, 3.2, 1.3); hi(b, .1, G + 2.88, -2.9, 0, () => { for (let k = 0; k < 4; k++) b.box(.34, .5, .5, k * .5 - .2, .25, 0, WP2); b.box(2.2, .06, .1, .5, .5, .3, LED, { bevel: 0 }); }); b.box(.16, .1, 3.6, .15, G + 2.92, -.6, WP3); for (const x of [2.9, 3.35]) hi(b, x, G + 2.86, 1.2, 0, () => { b.cyl(.04, 1.3, 0, .65, 0, WP3, { seg: 6 }); b.box(.2, .6, .1, 0, 1.2, 0, CR); });
    b.at(0, G, 1.65, 0, () => { b.box(1.8, 2.0, .7, 0, 1.0, .1, WP); b.box(1.1, 1.5, .1, 0, .75, .46, BG, { bevel: 0 }); b.box(2.1, .16, 1.1, 0, 2.0, .3, CR); }); b.box(7.4, .04, 1.6, 0, G + .02, 3.0, PAV2); for (const x of [-3, -2.1, 2.1, 3]) P(b, x, 3.05, 0, () => { pod(b, .7, 1.2, .8, 0, 0, 0, WP2, .07); b.box(.5, .9, .04, 0, .6, .41, 'd', { bevel: 0 }); for (let k = 0; k < 3; k++) b.box(.36, .04, .05, 0, .36 + k * .24, .42, LED, { bevel: 0 }); });
    b.part('radar', [-3.3, G + 2.85, 1.2]); hi(b, -3.3, G + 2.85, 1.2, 0, () => { b.cyl(.09, .5, 0, .2, 0, WP2, { seg: 8 }); b.at(0, .4, 0, 0, () => dish(b, .5, .7)); }); b.part('body'); b.meta.h = 6.4;
  },
  wolfbay(b) {
    /* robot kennels: three camouflaged fabric shelters with ringed mouths, robots out on their charging pads */
    b.grime = 1; for (let i = 0; i < 3; i++) P(b, (i - 1) * 2.45, -1.5, 0, () => { const o = K.sup(2.3, 2.7, 3.2, 1.3, 0, 24); b.loft([{ at: -2.2, pts: o.map(q => [q[0] * .8, 1.3 + (q[1] - 1.3) * .8]) }, { at: -1.7, pts: o }, { at: 1.9, pts: o }], 0, .05, 0, 'p', { crease: .5, rough: .85 }); const k = K.sup(1.95, 2.3, 3.2, 1.3, 0, 24), r = K.sup(2.05, 2.42, 3.2, 1.3, 0, 24); b.loft([{ at: 1.86, pts: r }, { at: 1.96, pts: r }], 0, .05, 0, i === 1 ? 't' : CR, { crease: .5 }); b.loft([{ at: 1.9, pts: k }, { at: 1.985, pts: k }], 0, .05, 0, 0x14181c, { crease: .5 }); const e = K.sup(1.7, 2.0, 3.2, 1.3, 0, 24), e2 = K.sup(1.6, 1.9, 3.2, 1.3, 0, 24); b.loft([{ at: 1.95, pts: e }, { at: 2.0, pts: e }], 0, .05, 0, LED, { crease: .5 }); b.loft([{ at: 1.95, pts: e2 }, { at: 2.01, pts: e2 }], 0, .05, 0, 0x0c0e10, { crease: .5 });
      b.box(1.1, .06, 2.6, 0, 2.72, 0, 't', { rough: .6 }); for (const z of [-1.2, 1.35]) b.loft([{ at: z, pts: o.map(q => [q[0] * 1.02, 1.3 + (q[1] - 1.3) * 1.02]) }, { at: z + .14, pts: o.map(q => [q[0] * 1.02, 1.3 + (q[1] - 1.3) * 1.02]) }], 0, .05, 0, TG, { crease: .5 }); });
    b.box(7.5, .04, 4.0, 0, G + .02, 1.95, TAR, { rough: .85 }); const dog = (x, z, r) => P(b, x, z, r, () => { b.box(.42, .24, .95, 0, .62, 0, TG); b.box(.2, .18, .3, 0, .68, .6, 'd'); b.box(.14, .05, .03, 0, .7, .76, LED, { bevel: 0 }); b.box(.3, .16, .4, 0, .82, -.1, 't'); rod(b, [0, .95, 0], [0, .97, .6], .04, 'k', 6); for (const s of [-1, 1]) for (const q of [-.36, .34]) { rod(b, [s * .26, .6, q], [s * .3, .34, q - .16], .06, WP3, 5); rod(b, [s * .3, .34, q - .16], [s * .3, .02, q + .02], .045, 'k', 5); } });
    for (let j = 0; j < 2; j++) for (let i = 0; i < 4; i++) { const x = -2.85 + i * 1.9, z = 1.7 + j * 1.5; b.box(1.2, .05, 1.25, x, G + .05, z, WP3); b.box(1.24, .03, .08, x, G + .07, z + .66, LED, { bevel: 0 }); if ((i * 3 + j) % 4 !== 2) dog(x, z, 0); else { P(b, x, z, 0, () => { b.box(.16, .8, .16, 0, .4, -.45, WP); b.box(.3, .2, .1, 0, .8, -.4, 'd'); }); } }
    for (const s of [-1, 1]) P(b, s * 3.7, 3.6, 0, () => { b.cyl(.05, 3.0, 0, 1.5, 0, WP2, { seg: 6 }); b.box(.5, .08, .2, -s * .2, 3.0, 0, WP); b.box(.42, .03, .14, -s * .2, 2.95, 0, lamp(0xeaf6ff), { bevel: 0 }); }); b.at(-2.45, G + 2.8, -2.4, 0, () => whip(b, 0, 0, 0, 1.4)); b.meta.h = 3.4;
  },
  super(b) {
    /* rocket force firing position: three DF-17 launchers on concrete hardstandings, the middle one with its missile up */
    b.grime = 1; b.box(11.5, .04, 11.5, 0, G + .02, 0, PAV2); for (const x of [-3.7, 0, 3.7]) { for (let i = 0; i < 5; i++) b.box(2.3, .06, 2.1, x, G + .05, -4.4 + i * 2.14, i % 2 ? PAV : WP3, { bevel: 0, rough: .95 }); for (const s of [-1, 1]) b.box(.07, .012, 10.4, x + s * 1.24, G + .046, -.1, YEL, { bevel: 0 }); }
    for (const [x, up] of [[-3.7, 0], [0, 1], [3.7, 0]]) stand(b, q => df17(q, !!up), .42, 0, DF17_MID, G + .08, x, up ? .55 : .1);
    for (const x of [-1.85, 1.85]) P(b, x, -5.2, 0, () => { b.cyl(.06, 4.4, 0, 2.2, 0, WP2, { seg: 6 }); b.box(.7, .3, .1, 0, 4.4, .05, WP); b.box(.62, .22, .03, 0, 4.4, .11, lamp(0xeaf6ff), { bevel: 0 }); });
    b.meta.h = 6.7;
  },
  intel(b) {
    /* Yaogan on Long March 4C beside the service tower at Jiuquan, .15 units a metre */
    b.grime = 0; stand(b, pad94, .15, 0, 0, G + .03, -1.41); b.part('rocket'); stand(b, changzheng, .15, 0, 0, G + .66, -1.41); b.part('body');
    b.meta.h = 9.8; b.meta.pad = [-1.41, G + .66, 0];
  },
  /* HQ-9 launcher drawn up across its site on concrete road plates */
  aa: Object.assign(b => {
    const at = stand(b, hq9, .48, PI / 4, -1.0); b.at(0, 0, 0, PI / 4, () => { for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.68, .06, .98, s * .56, .03, -2.5 + i * 1.0, i % 2 ? PAV2 : PAV, { bevel: .012, rough: .95 }); });
    b.meta.muzzle = at(...HQ9_TOP); b.meta.recoil = 0; b.meta.h = HQ9_TOP[1] * .48;
  }, { bare: true }),
  turret(b) {
    /* Type 96B turret on a plain low concrete block with sloped faces */
    batter(b, 3.84, 3.84, .46, .5, .5, 0, G, 0, PAV); b.box(2.86, .02, 2.86, 0, G + .46, 0, PAV2, { bevel: 0, rough: .95 }); b.lathe([[1.02, 0], [1.02, .04], [.86, .06], [.86, 0]], 0, G + .47, 0, WP3, { axis: 'y', seg: 28, crease: .4 }); for (let k = 0; k < 14; k++) { const a = k * TAU / 14; b.cyl(.025, .02, Math.sin(a) * .97, G + .52, Math.cos(a) * .97, 'm', { seg: 6 }); }
    carry(b, t96, 1, [0, G + .54 - 1.4 * .79, -.08]); b.meta.h = 1.8;
  },
  pillbox: Object.assign(b => {
    /* eight-sided concrete pillbox: metre-thick walls, half-metre roof slab, a splayed loophole in seven sides and a steel door in the back. .6 units a metre */
    const R = 1.62, H = 1.02, A = TAU / 8, W = 2 * R * Math.tan(A / 2); b.lathe([[1.96, -.35], [1.92, .07], [1.84, .13], [1.4, .13]], 0, 0, 0, WP3, { axis: 'y', seg: 8, ry: A / 2, crease: .2, rough: .95 }); b.lathe([[1.42, 0], [1.42, H]], 0, .1, 0, 'k', { axis: 'y', seg: 8, ry: A / 2 });
    for (let k = 0; k < 8; k++) b.at(0, .1, 0, k * A, () => {
      const bk = k === 4, o = bk ? .3 : .28, y0 = bk ? 0 : .5, y1 = bk ? .86 : .68, prism = (x0, x1, Y0, Y1) => { const c = Math.tan(A / 2), p = []; for (const y of [Y0, Y1]) for (const [x, e] of [[x0, 0], [x1, 0], [x0, 1], [x1, 1]]) { const r = e ? R - .34 : R - y * .05; p.push([Math.sign(x) * Math.min(Math.abs(x), r * c), y, r]); } chunk(b, p, WP2, .008, { rough: .95 }); };
      for (const s of [-1, 1]) prism(Math.min(s * o, s * W), Math.max(s * o, s * W), 0, H); prism(-W, W, y1, H); if (!bk) prism(-W, W, 0, y0);
      if (bk) { b.box(.6, .84, .06, 0, .42, R - .16, 'd'); b.cyl(.03, .1, .2, .44, R - .11, 'm', { rx: HP, seg: 8 }); for (const y of [.2, .66]) b.box(.09, .1, .04, -.26, y, R - .12, 'm', { bevel: 0 }); b.box(.8, .06, .5, 0, .02, R + .1, WP3); }
      else { for (const s of [-1, 1]) b.at(s * .28, .59, R - .02, [0, s * .5, 0], () => b.box(.03, .18, .12, 0, 0, -.03, WP3, { bevel: 0 })); b.box(.36, .13, .03, 0, .585, R - .2, 'd', { bevel: 0 }); b.box(.2, .05, .04, 0, .59, R - .19, 'k', { bevel: 0 }); }
    });
    b.lathe([[1.62, H], [1.84, H + .02], [1.84, H + .22], [1.74, H + .3], [.001, H + .34]], 0, .1, 0, WP2, { axis: 'y', seg: 8, ry: A / 2, crease: .2, rough: .95 }); b.lathe([[1.36, .325], [1.0, .335], [1.0, .355], [1.36, .345]], 0, .1 + H, 0, 't', { axis: 'y', seg: 8, ry: A / 2, crease: .3 });
    b.meta.h = 1.7;
  }, { bare: true }),
  tower(b) {
    /* slim white watch mast with a glass cab and a ring of light */
    b.grime = 1; b.cyl(1.7, .24, 0, G + .12, 0, WP2, { seg: 20 }); b.lathe([[1.0, .24], [.62, 1.0], [.46, 2.6], [.46, 4.0], [.75, 4.5], [1.35, 4.75], [1.38, 4.9]], 0, G, 0, WP, { axis: 'y', seg: 20, rough: .42, crease: 1 }); b.lathe([[1.28, 4.9], [1.5, 5.6]], 0, G, 0, BG, { axis: 'y', seg: 20, crease: 1 }); for (let k = 0; k < 10; k++) { const a = k * TAU / 10; rod(b, [Math.sin(a) * 1.3, G + 4.9, Math.cos(a) * 1.3], [Math.sin(a) * 1.52, G + 5.6, Math.cos(a) * 1.52], .045, WP, 4); } b.lathe([[1.7, 5.6], [1.74, 5.7], [1.4, 5.84], [.5, 5.95], [.001, 5.96]], 0, G, 0, WP, { axis: 'y', seg: 20, crease: .9 }); b.lathe([[1.3, 5.88], [.7, 5.96], [.7, 5.99], [1.33, 5.91]], 0, G, 0, 't', { axis: 'y', seg: 20 }); b.lathe([[1.36, 4.72], [1.41, 4.8], [1.36, 4.9]], 0, G, 0, CR, { axis: 'y', seg: 20 }); b.lathe([[1.72, 5.6], [1.77, 5.64], [1.72, 5.68]], 0, G, 0, LED, { axis: 'y', seg: 20 });
    b.at(0, G + 6.0, 0, 0, () => { b.cyl(.2, .4, 0, .2, 0, WP2, { seg: 10 }); b.sph(.26, 0, .5, 0, 'd', { seg: 12 }); }); for (const y of [1.6, 3.2]) b.cyl(.52, .1, 0, G + y, 0, CR, { seg: 20 }); for (let k = 0; k < 3; k++) b.at(0, G + 3.85, 0, k * TAU / 3 + .5, () => { b.box(.1, .1, .5, 0, 0, .6, WP2); b.box(.3, .9, .12, 0, 0, .86, WP); b.box(.22, .78, .04, 0, 0, .93, WP3, { bevel: 0 }); }); for (const a of [2.2, 4.1]) b.at(0, G + 2.35, 0, a, () => { b.box(.08, .08, .5, 0, 0, .65, 'm'); b.at(0, .1, 1.05, [.5, 0, 0], () => b.box(1.0, .05, .6, 0, 0, 0, [0x14305c, 0, 0, .7, 0, .2])); }); P(b, 0, .85, 0, () => { b.box(.7, 1.1, .3, 0, .7, -.15, WP); b.box(.44, .8, .06, 0, .65, .02, 'k'); }); for (const s of [-1, 1]) b.at(s * 1.2, G + .24, .9, 0, () => { b.cyl(.05, .7, 0, .35, 0, WP2, { seg: 6 }); b.box(.14, .12, .14, 0, .74, 0, LED, { bevel: 0 }); }); b.meta.h = 6.7;
  },
  traps(b) {
    /* cast tetrapods, white with red collars */
    for (const [x, z, r] of [[-1.05, -1.0, .2], [.95, -1.1, 1.1], [-.9, .95, .7], [1.05, .9, 2.0], [0, -.05, 1.6]]) b.at(x, .62, z, r, () => { const L = .78; for (const d of [[0, 1, 0], [.94, -.33, 0], [-.47, -.33, .81], [-.47, -.33, -.81]]) { rod(b, [0, 0, 0], d.map(q => q * L), .2, PAV, 8); rod(b, d.map(q => q * L * .62), d.map(q => q * L * .86), .215, d[1] > 0 ? 't' : CR, 8); } b.sph(.27, 0, 0, 0, PAV, { seg: 8 }); }); b.meta.h = 1.4;
  },
};
