import { S as K, surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';
import { G, P, rod, bar, rb, arc, corr, vault, shell, spanel, wins, mdoor, roll, ac, vent, ladder, rail, lattice, guys, whip, dish, radome, tyre, flag, container, lamp, GL, LIT, WARM, YEL, WHT } from '../models_bld.js';
import { hi, batter, fin, crest, hipRoof, missile, carrier, grid, pipe, tooth, smooth, PADS } from './eastkit.js';

/* white panels, blue glass, red bands, grey tile, light strips */
const WP = [0xe8ecee, 0, 0, .12, 0, .42], WP2 = [0xc3cbd0, 0, 0, .15, 0, .5], WP3 = [0x8d979d, 0, 0, .2, 0, .5], BG = [0x2b6db0, 0, 0, .6, 0, .13], BG2 = [0x1d4c80, 0, 0, .6, 0, .13], CR = [0xc3261c, 0, 0, .1, 0, .42], TG = 0x59636b, TR = 0x3c454b, PAV = 0xb4babb, PAV2 = 0x8f9799, TAR = 0x45494d, LED = lamp(0x66d0ff), ORNG = 0xe07a20;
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
    hi(b, 0, Y + 4.12, z0 + .1, 0, () => hipRoof(b, 11.7, 8.0, 2.7, 5.0, TG, { ridge: TR, lift: 1.05, thick: .2, step: .4 })); b.box(3.4, .05, 1.5, 0, 0, 0, 't', { bevel: 0 });
    /* flat-roofed wings in the owner's colour, pylons with array panels */
    for (const s of [-1, 1]) { P(b, s * 5.05, 3.4, 0, () => { pod(b, 1.5, 1.5, 3.6, 0, 0, 0, WP, .12); b.box(1.2, .06, 3.2, 0, 1.52, 0, 't', { rough: .6 }); b.at(0, 0, 1.82, 0, () => curtain(b, 1.1, 1.1, 2, 1)); b.at(s * .76, .3, 0, s * HP, () => curtain(b, 3.0, .7, 6, 1, { lit: 0 })); }); P(b, s * 5.2, -5.2, 0, () => { batter(b, .7, .7, 7.4, .12, .12, 0, 0, 0, WP, { rough: .45 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => bar(b, [0, .4, .36], [0, 7.2, .25], .08, .03, LED)); for (let k = 0; k < 3; k++) b.at(0, 7.0, 0, k * TAU / 3, () => b.box(.26, .9, .1, 0, 0, .4, WP2)); b.sph(.09, 0, 7.5, 0, lamp(0xff3020), { seg: 6 }); }); }
    /* stair, carpet, pools, flags */
    for (let i = 0; i < 4; i++) b.box(4.4, .24, 1.6 - i * .36, 0, G + .11 + i * .23, 2.28 + (1.6 - i * .36) / 2, WP, { bevel: 0 }); b.box(8.2, .04, 2.1, 0, G + .02, 4.85, PAV2); b.box(2.6, .03, 2.0, 0, G + .055, 4.85, 't', { rough: .7 }); for (const s of [-1, 1]) { b.box(1.7, .2, 1.7, s * 2.95, G + .08, 4.7, WP); b.box(1.45, .05, 1.45, s * 2.95, G + .18, 4.7, BG, { bevel: 0 }); P(b, s * 2.95, 4.7, 0, () => { b.cyl(.04, .5, 0, .35, 0, [0xcfeeff, 0, 0, 0, .3, .2], { seg: 5, rt: .4 }); }); P(b, s * 2.35, 5.5, 0, () => flag(b, 5.0, 1.4)); }
    b.meta.h = 9;
  },
  barracks(b) {
    /* U-shaped white block with ribbon glazing round a running track */
    b.grime = 1; const H = 3.6, rib = (w, z) => { for (let j = 0; j < 3; j++) { b.box(w, .62, .08, 0, .75 + j * 1.12, z, BG, { bevel: 0 }); const n = Math.round(w / .62); for (let i = 0; i <= n; i++) b.box(.06, .66, .12, (i / n - .5) * w, .75 + j * 1.12, z + .01, WP, { bevel: 0 }); for (let i = 0; i < n; i++) if ((i * 5 + j * 3) % 4 === 0) b.box(w / n - .1, .52, .1, (i + .5) * w / n - w / 2, .75 + j * 1.12, z, WARM, { bevel: 0 }); } };
    P(b, 0, -2.85, 0, () => { b.at(0, 0, 0, HP, () => pod(b, 1.9, H, 7.5, 0, 0, 0, WP, .22)); b.at(0, 0, .95, 0, () => rib(3.4, .02)); b.at(0, 0, -.95, PI, () => rib(6.8, .02)); b.box(7.0, .05, 1.35, 0, H + .02, 0, PAV2); b.box(3.6, .06, 1.15, 0, H + .05, 0, 't', { rough: .7 }); });
    for (const s of [-1, 1]) P(b, s * 2.95, -.75, 0, () => { pod(b, 1.6, H, 2.6, 0, 0, .1, WP, .22); b.at(0, 0, 1.42, 0, () => rib(1.05, .0)); b.at(s * .8, 0, .1, s * HP, () => rib(2.1, .02)); b.at(-s * .8, 0, .3, -s * HP, () => rib(1.7, .02)); b.box(1.66, .2, 2.66, 0, H - .32, .1, CR); b.box(1.2, .05, 2.2, 0, H + .02, .1, PAV2); for (let i = 0; i < 2; i++) hi(b, 0, H + .02, -.4 + i * 1.0, 0, () => solar(b, 1.1, .8)); }); P(b, 0, -2.85, 0, () => b.at(0, 0, 0, HP, () => b.box(1.96, .2, 7.56, 0, H - .32, 0, CR)));
    /* glass stair drum over the door */
    P(b, 0, -1.75, 0, () => { b.cyl(.85, 4.3, 0, 2.15, 0, BG, { seg: 16 }); for (let k = 0; k < 9; k++) { const a = -HP + k * PI / 8; b.box(.07, 4.3, .07, Math.sin(a) * .86, 2.15, Math.cos(a) * .86, WP, { ry: a, bevel: 0 }); } for (const y of [1.3, 2.4, 3.5]) b.cyl(.88, .1, 0, y, 0, WP, { seg: 16 }); b.cyl(1.0, .18, 0, 4.36, 0, WP, { seg: 16 }); b.cyl(.8, .05, 0, 4.47, 0, 't', { seg: 16 }); b.box(1.0, 1.1, .3, 0, .55, .82, 'k'); b.box(1.5, .12, .9, 0, 1.2, 1.0, CR); });
    /* track with a pitch inside it, floodlights, flag, exercise bars */
    P(b, 0, 2.1, 0, () => { b.box(7.4, .03, 3.4, 0, .015, 0, PAV2); const o = []; for (let i = 0; i <= 10; i++) { const a = -HP + PI * i / 10; o.push([1.95 + Math.cos(a) * 1.5, Math.sin(a) * 1.5]); } for (let i = 0; i <= 10; i++) { const a = HP + PI * i / 10; o.push([-1.95 + Math.cos(a) * 1.5, Math.sin(a) * 1.5]); } const sc = k => o.map(q => [q[0] + (Math.abs(q[0]) > 1.95 ? (q[0] - Math.sign(q[0]) * 1.95) * (k - 1) : 0), q[1] * k]); b.extUp(o, .05, 0, .02, 0, 0xb5432c, { bevel: 0 }); for (const k of [.82, .98]) { b.extUp(sc(k), .012, 0, .062 + (1 - k) * .03, 0, WHT, { bevel: 0 }); b.extUp(sc(k - .025), .014, 0, .063 + (1 - k) * .03, 0, 0xb5432c, { bevel: 0 }); } b.extUp(sc(.66), .02, 0, .075, 0, 0x4d8a3c, { bevel: 0 }); b.box(.05, .012, 1.9, 0, .1, 0, WHT, { bevel: 0 }); b.lathe([[.36, 0], [.41, 0], [.41, .012], [.36, .012]], 0, .096, 0, WHT, { axis: 'y', seg: 14 }); for (const s of [-1, 1]) { b.box(.05, .5, .05, s * 2.55, .3, -.35, 'w', { bevel: 0 }); b.box(.05, .5, .05, s * 2.55, .3, .35, 'w', { bevel: 0 }); b.box(.05, .05, .75, s * 2.55, .55, 0, 'w', { bevel: 0 }); } });
    for (const s of [-1, 1]) P(b, s * 3.65, .55, 0, () => { b.cyl(.05, 4.4, 0, 2.2, 0, WP2, { seg: 6 }); b.box(.7, .3, .1, 0, 4.4, .06, WP); b.box(.6, .2, .04, 0, 4.38, .13, lamp(0xf2f8ff), { bevel: 0 }); }); P(b, 3.6, 3.65, 0, () => flag(b, 4.4, 1.2)); b.meta.h = 4.6;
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
  airfield(b) {
    b.grime = 1; const y = G + .09;
    /* clean runway with an edge of lights */
    b.box(5.0, .06, 15.6, -5.2, G + .03, 0, TAR, { rough: .8 }); for (let i = 0; i < 6; i++) b.box(.24, .02, 1.3, -5.2, y, -5.2 + i * 2.1, 'w', { bevel: 0 }); for (const e of [-1, 1]) for (let i = 0; i < 8; i++) b.box(.32, .02, 1.1, -5.2 + (i - 3.5) * .56, y, e * 7.0, 'w', { bevel: 0 }); for (const s of [-1, 1]) { b.box(.14, .02, 15.4, -5.2 + s * 2.3, y, 0, 'w', { bevel: 0 }); b.box(.12, .08, 15.4, -5.2 + s * 2.56, G + .06, 0, s > 0 ? LED : lamp(0xeaf6ff), { bevel: 0 }); }
    b.box(6.8, .05, 15.6, .95, G + .025, 0, PAV, { rough: .85 }); for (let i = 0; i < 8; i++) b.box(6.8, .012, .04, .95, G + .055, -6.8 + i * 1.95, PAV2, { bevel: 0 }); b.box(.12, .02, 15.4, -2.3, y - .02, 0, YEL, { bevel: 0 });
    b.meta.slots = []; for (const [px, pz] of PADS) { b.lathe([[1.3, 0], [1.62, 0], [1.62, .02], [1.3, .02]], px, G + .055, pz, 't', { axis: 'y', seg: 24 }); b.box(px + 2.3, .02, .1, (px - 2.3) / 2, y - .02, pz, CR, { bevel: 0 }); b.meta.slots.push([px, pz, -HP]); }
    /* twin-bay hangar: white wing of a roof over blue glass, open to the apron */
    P(b, 6.2, -3.4, 0, () => {
      const L = 8.4; for (const s of [-1, 0, 1]) b.box(3.1, 2.4, .24, .05, 1.2, s * (L / 2 - .12), WP); b.at(1.52, 0, 0, HP, () => curtain(b, L - .3, 2.5, 13, 2)); b.box(2.8, .03, L - .4, 0, .02, 0, 0x3a4044);
      const n = 12, top = [], bot = []; for (let i = 0; i <= n; i++) { const t = i / n, x = -2.2 + t * 4.0, yy = 2.55 + 1.0 * Math.sin(PI * (.12 + t * .8)); top.push([x, yy + .16]); bot.push([x, yy]); } b.loft([{ at: -L / 2 - .3, pts: top.concat(bot.reverse()) }, { at: L / 2 + .3, pts: top.concat(bot) }], 0, 0, 0, WP, { crease: .9, rough: .4 });
      const band = (z, w, c, up = .05) => { const p = []; for (let i = 0; i <= n; i++) p.push([top[i][0] * 1.0, top[i][1] + up]); b.loft([{ at: z - w / 2, pts: p.concat(top.slice().reverse()) }, { at: z + w / 2, pts: p.concat(top.slice().reverse()) }], 0, 0, 0, c, { crease: .9, rough: .5 }); }; band(-2.1, 1.7, 't'); band(2.1, 1.7, 't'); for (const z of [-4.35, 0, 4.35]) band(z, .16, CR, .07); b.box(.08, .08, L + .4, -2.2, 2.92, 0, LED, { bevel: 0 });
      for (const s of [-1, 1]) for (const q of [-.8, .8]) b.box(.3, .06, .3, -.4, 2.7, s * 2.1 + q, lamp(0xeaf6ff), { bevel: 0 });
    });
    /* control tower: slim white shaft, glass disc, red collar */
    const tx = 6.1, tz = 4.1; P(b, tx, tz, 0, () => { b.lathe([[1.25, 0], [.86, .8], [.6, 2.4], [.55, 4.6], [.8, 5.2], [1.45, 5.55], [1.5, 5.7]], 0, 0, 0, WP, { axis: 'y', seg: 20, rough: .42, crease: 1 }); b.lathe([[1.4, 5.7], [1.72, 6.45]], 0, 0, 0, BG, { axis: 'y', seg: 20, crease: 1 }); for (let k = 0; k < 10; k++) { const a = k * TAU / 10; rod(b, [Math.sin(a) * 1.42, 5.7, Math.cos(a) * 1.42], [Math.sin(a) * 1.74, 6.45, Math.cos(a) * 1.74], .04, WP, 4); } b.lathe([[1.9, 6.45], [1.95, 6.55], [1.7, 6.72], [.5, 6.85], [.001, 6.86]], 0, 0, 0, WP, { axis: 'y', seg: 20, crease: .9 }); b.lathe([[1.0, 6.82], [1.55, 6.77], [1.55, 6.8], [1.0, 6.86]], 0, 0, 0, 't', { axis: 'y', seg: 20 }); b.lathe([[1.53, 5.52], [1.56, 5.6], [1.53, 5.68]], 0, 0, 0, CR, { axis: 'y', seg: 20 }); b.lathe([[1.93, 6.47], [1.97, 6.5], [1.93, 6.53]], 0, 0, 0, LED, { axis: 'y', seg: 20 }); for (let k = 0; k < 3; k++) bar(b, [Math.sin(k * 2.1) * .72, 1.8, Math.cos(k * 2.1) * .72], [Math.sin(k * 2.1) * .58, 4.6, Math.cos(k * 2.1) * .58], .16, .05, BG); });
    b.part('radar', [tx, G + 6.86, tz]); hi(b, tx, G + 6.86, tz, 0, () => { b.cyl(.14, .5, 0, .25, 0, WP2, { seg: 8 }); b.at(0, .5, 0, [-.12, 0, 0], () => { pod(b, 2.4, .62, .22, 0, 0, 0, WP, .1); b.box(2.2, .44, .04, 0, .31, .12, 'd', { bevel: 0 }); b.box(2.42, .1, .24, 0, .02, 0, CR, { bevel: 0 }); }); }); b.part('body');
    P(b, tx, tz + 1.9, 0, () => { pod(b, 3.0, 1.5, 1.5, 0, 0, .1, WP, .14); b.at(0, .3, .86, 0, () => curtain(b, 2.5, .8, 6, 1)); b.box(2.6, .05, 1.1, 0, 1.52, .1, PAV2, { bevel: 0 }); b.box(3.04, .14, 1.54, 0, 1.25, .1, CR); });
    /* drone docks */
    for (const x of [5.4, 7.1]) P(b, x, 7.05, 0, () => { dock(b, .7); b.at(0, .1, 0, .5, () => drone(b, .8)); });
    b.part('sock', [4.3, G + 3.0, 7.5]); b.lathe([[.24, 0], [.2, .4], [.16, .8], [.12, 1.2]], 4.3, G + 3.0, 6.3, 0xff5a20, { seg: 8 }); b.part('body'); b.cyl(.04, 3.0, 4.3, G + 1.5, 7.5, 'w', { seg: 5 });
    b.meta.h = 7.5; b.meta.flat = true;
  },
};
