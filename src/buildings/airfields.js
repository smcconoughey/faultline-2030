/* the five air bases. Each has its own rectangle, runway, four stands and a few buildings taken from a real base */
import {
  G, P, GL, WARM, lamp, CONC2, YEL, ORG, RED,
  rod, bar, rb, arc, mdoor, ladder, whip, tyre, flag, light, drum, twall, genset,
} from '../models_bld.js';
import { hi, raw, batter, hill, smooth, vn, boulder, pine, portal, horns, hipRoof } from './eastkit.js';
import { oct, rect, wrail } from './parts.js';
import { deckhand } from '../units/people.js';
import { S as K, surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';

const F0 = { bevel: 0 }, WF = 0xf1eee4, WHT = 0xe9e6dc, INK = 0x24262a;
/* tan mats and canvas, wet British concrete, pale Chinese paving, precast Russian slabs, old Korean concrete */
const MAT = 0xa39a84, MAT2 = 0x938b77, CNV = 0xc2ad82, CNV2 = 0xb39d72, ALU = [0xb9bdbd, 0, 0, .5, 0, .4], APT = 0xb8a989, TSL = 0xc2b79c, PNL = 0xd2bd90, PND = 0xa48e62, SHL = 0xf2f1ec;
const WET = 0x8b8982, HASC = 0x5d5a4a, HASF = 0x54493a, GALV = [0xa9adab, 0, 0, .35, 0, .5], TURF = 0x587a34, TURF2 = 0x6a8d40, BRK = 0xa8492f, REND = 0xe2dccb, DGN = 0x27432f, DECK = 0x5b5f61, RWY = 0x55585d, STEEL = [0x3f4a51, 0, 0, .35, 0, .5];
const PAV = 0xb4babb, PAV2 = 0x8f9799, WP = [0xcfccc2, 0, 0, .06, 0, .55], WP2 = [0xaeb0aa, 0, 0, .08, 0, .6], PVR = [0x1c2740, 0, 0, .55, 0, .22], BG = [0x2b6db0, 0, 0, .6, 0, .13], CR = [0xc3261c, 0, 0, .1, 0, .42], TAR = 0x585d62;
const RC = 0x8d918f, RC2 = 0x6d7274, RC3 = 0x4d5356, RP = 0xa6a89c, RP2 = 0x9a9c92, ZINC = [0x9fb0bd, 0, 0, .55, 0, .34], ZINC2 = [0x8496a5, 0, 0, .55, 0, .38], STL = 0x3f484c, GRS = 0x6f7148;
const KC = 0xcdbcb0, KC2 = 0xb3a498, OCON = 0x9c9584, OCON2 = 0x7b7567, KRED = 0xb8261e, CREAM = 0xe0d0aa, TRIM = 0xefeadb, TILE = 0x2c7551, RIDGE = 0x1f5038;
surf([MAT, MAT2, PNL, PND], 'steel'); surf([CNV, CNV2, TURF, TURF2, GRS], 'fabric'); surf([APT, TSL, WET, HASC, HASF, PAV, PAV2, RC, RC2, RC3, RP, RP2, KC, KC2, OCON, OCON2, RWY, TAR, DECK, 0x5f6064], 'concrete'); surf(BRK, 'brick'); surf([REND, CREAM], 'plaster'); surf(TILE, 'tile');

/* ---------- ground ---------- */
/* paving between two corners, its top h above the slab */
const pave = (b, x0, z0, x1, z1, col, h = .05) => b.box(x1 - x0, h, z1 - z0, (x0 + x1) / 2, G + h / 2, (z0 + z1) / 2, col, { bevel: 0, rough: .95 });
const paint = (b, w, d, x, z, col = WHT, ry = 0, y = .075) => b.box(w, .02, d, x, G + y, z, col, { bevel: 0, ry });
/* painted figures, read from +z */
const SEG = { a: [0, -1, 1, 0], b: [1, -.5, 0, 1], c: [1, .5, 0, 1], d: [0, 1, 1, 0], e: [-1, .5, 0, 1], f: [-1, -.5, 0, 1], g: [0, 0, 1, 0] }, NUM = ['abcdef', 'bc', 'abged', 'abgcd', 'fgbc', 'afgcd', 'afgcde', 'abc', 'abcdefg', 'abcdfg'];
function figure(b, s, x, z, k = 1, col = WHT, ry = 0) {
  const w = .3 * k, h = .5 * k, t = .15 * k; b.at(x, 0, z, ry, () => [...s].forEach((c, i) => { const cx = (i - (s.length - 1) / 2) * w * 3; for (const q of NUM[c]) { const [u, v, across, along] = SEG[q]; paint(b, across ? w * 2 + t : t, along ? h + t : t, cx + u * w, v * h, col, 0, .075 + (along ? 0 : .003)); } }));
}
/* runway along z, w × L round the origin: keys, figures, centre line, edges, rubber, lamps */
function runway(b, w, L, o = {}) {
  const c = o.col ?? RWY, pt = o.paint ?? WHT, e0 = o.keys ?? [-1, 1], n = o.dash ?? Math.round(L / 3.4); if (c) pave(b, -w / 2, -L / 2, w / 2, L / 2, c, .06);
  for (const s of [-1, 1]) paint(b, .13, L - .5, s * (w / 2 - .22), 0, pt); const nk = o.nk ?? 8, kw = (w - 1.1) / nk; for (const e of e0) { for (let i = 0; i < nk; i++) paint(b, kw * .56, 1.35, (i - (nk - 1) / 2) * kw + (i < nk / 2 ? -.1 : .1), e * (L / 2 - 1.05), pt); figure(b, o.num ? o.num[e < 0 ? 0 : 1] : '18', 0, e * (L / 2 - 2.65), .95, pt, e > 0 ? 0 : PI); for (const s of [-1, 1]) paint(b, w * .1, 1.7, s * w * .19, e * (L / 2 - 5.3), pt); }
  const a = -L / 2 + (e0.includes(-1) ? 6.7 : 1), z1 = L / 2 - (e0.includes(1) ? 6.7 : 1); for (let i = 0; i < n; i++) paint(b, .2, (z1 - a) / n * .56, 0, a + (i + .5) * (z1 - a) / n, pt);
  /* tyre marks where they touch down */
  for (const e of e0) for (const [x, l, q] of [[-.62, 3.4, 5.6], [.62, 3.0, 5.2], [-.5, 2.2, 7.0], [.52, 2.6, 7.6]]) b.box(.26, .012, l, x * w / 5, G + .062, e * (L / 2 - q), o.rub ?? 0x2b2c2e, { bevel: 0 });
  const m = Math.round(L / 3.2); for (let i = 0; i <= m; i++) for (const s of [-1, 1]) b.box(.13, .1, .13, s * (w / 2 - .02), G + .1, -L / 2 + .3 + i * (L - .6) / m, lamp(o.lamps?.[s > 0 ? 1 : 0] ?? 0xfff0c0), F0); for (const e of e0) for (let i = 0; i < 5; i++) b.box(.15, .09, .1, (i - 2) * w / 5.4, G + .1, e * (L / 2 - .14), lamp(0x50e070), F0);
}
/* the four stands: slots for the game, then what is painted on them. `nose` is where the lead-in line starts, `half` the wing */
function stands(b, def, o = {}) {
  b.meta.slots = def.stands.map(([x, z, f]) => [x, z, (f > 12 ? f - 24 : f) * PI / 12]); const ln = o.line ?? YEL, bx = o.box ?? WHT, H = o.half ?? 3.6, N = o.nose ?? 5;
  b.meta.slots.forEach(([x, z, a], i) => b.at(x, 0, z, a, () => {
    b.lathe([[1.28, 0], [1.62, 0], [1.62, .02], [1.28, .02]], 0, G + .065, 0, 't', { axis: 'y', seg: 28, surf: 'concrete' }); paint(b, .12, N + 2.2, 0, (N - 2.2) / 2, ln); paint(b, 1.5, .14, 0, 2.7, ln, 0, .078); paint(b, .9, .1, 0, -2.2, ln, 0, .078);
    for (const s of [-1, 1]) { for (const e of [-1, 1]) { paint(b, .1, .95, s * H, e * (o.len ?? 4.6), bx); paint(b, .7, .1, s * (H - .3), e * (o.len ?? 4.6) + (e < 0 ? -.42 : .42), bx, 0, .078); } }
    figure(b, String(i + 1), 1.05, o.at ?? N - .7, .66, ln, -a); b.cyl(.42, .012, .2, G + .058, -2.9, o.oil ?? 0x5d5a52, { seg: 9 }); b.cyl(.26, .012, -.5, G + .058, -3.6, o.oil ?? 0x5d5a52, { seg: 8 });
  }));
}
/* joints of a paved field */
function joints(b, x0, z0, x1, z1, nx, nz, col) { for (let i = 1; i < nx; i++) b.box(.04, .012, z1 - z0, x0 + (x1 - x0) * i / nx, G + .056, (z0 + z1) / 2, col, F0); for (let i = 1; i < nz; i++) b.box(x1 - x0, .012, .04, (x0 + x1) / 2, G + .054, z0 + (z1 - z0) * i / nz, col, F0); }

/* arched band between two outlines of equal length, right foot over the top to the left */
function hoop(b, out, inn, z0, z1, col, o = {}) {
  b.loft([z0, z1].map(at => ({ at, pts: out.concat(inn.slice().reverse()) })), 0, 0, 0, col, { crease: .9, open: true, ...o });
  const t = []; for (let i = 0; i < out.length - 1; i++) { const [a, c, d, e] = [out[i], out[i + 1], inn[i + 1], inn[i]]; t.push(...a, z1, ...c, z1, ...d, z1, ...a, z1, ...d, z1, ...e, z1, ...a, z0, ...d, z0, ...c, z0, ...a, z0, ...e, z0, ...d, z0); } raw(b, t, col, o);
}

/* ---------- ground gear ---------- */
/* windsock: striped cone that swings in the wind */
function sock(b, x, z, h = 3.4, col = ORG, pole = WF) {
  b.part('sock', [x, G + h, z]); b.lathe([[.25, 0], [.22, .4], [.17, .85], [.12, 1.3]], x, G + h, z + .05, col, { seg: 10 }); for (const k of [.34, .94]) b.cyl(.225 - k * .08, .22, x, G + h, z + .05 + k, 'w', { rx: HP, seg: 10 }); b.part('body'); b.cyl(.05, h, x, G + h / 2, z, pole, { seg: 6 }); b.cyl(.2, .1, x, G + .05, z, CONC2, { seg: 8 });
}
/* aircraft tractor from the RAF photo: cab forward over the front axle, long flat engine deck, black grille */
function tug(b, col = 0xe0a516) {
  b.box(1.02, .2, 2.3, 0, .36, 0, 'd', { bevel: .03 }); b.box(1.12, .44, 1.34, 0, .62, -.46, col, { bevel: .05 }); b.box(1.12, .3, .96, 0, .55, .68, col, { bevel: .05 }); b.box(.9, .3, .05, 0, .62, -1.14, 'k', F0); for (let i = 0; i < 4; i++) b.box(.9, .02, .06, 0, .52 + i * .07, -1.16, 'd', F0); b.box(.7, .03, .8, 0, .855, -.6, 'k', F0);
  b.loft([{ at: .2, pts: K.rr(1.0, .62, .06, .98, 0, 2) }, { at: 1.02, pts: K.rr(1.0, .62, .06, .98, 0, 2) }], 0, 0, 0, col, { crease: .5 }); b.box(1.02, .36, .6, 0, 1.06, .62, GL, F0); b.box(.86, .36, .84, 0, 1.06, .61, GL, F0); b.box(1.06, .06, .92, 0, 1.31, .61, col, { bevel: .02 }); b.cyl(.06, .12, .3, 1.4, .5, lamp(0xff9020), { seg: 7 });
  for (const s of [-1, 1]) { for (const z of [-.72, .72]) tyre(b, s * .5, .27, z, .27, .2); b.box(.16, .1, .04, s * .38, .48, 1.17, lamp(0xfff0c8), F0); for (let i = 0; i < 2; i++) b.box(.16, .12, .03, s * (.2 + i * .28), .34, -1.17, i ? INK : YEL, F0); }
}
/* tow bar with its two small wheels */
const towbar = (b, L = 2.2) => { b.cyl(.05, L, 0, .22, 0, YEL, { rx: HP, seg: 7 }); for (const s of [-1, 1]) b.cyl(.13, .08, s * .16, .13, -.3, 'k', { rz: HP, seg: 9 }); b.box(.34, .08, .12, 0, .22, L / 2, RED, F0); b.torus(.09, .025, 0, .22, -L / 2 - .08, 'm', { rx: HP, seg: 8 }); };
/* wedges ready on a stand, a rope between the pair */
const chocks = (b, col = YEL) => { for (const s of [-1, 1]) b.ext([[-.16, 0], [.16, 0], [.04, .2], [-.04, .2]], .5, s * .34, 0, 0, col, { bevel: .015 }); rod(b, [-.1, .1, .1], [.1, .1, .1], .015, 'd', 4); };
/* wheeled fire bottle */
const bottle = (b, col = RED) => { b.cyl(.15, .62, 0, .48, 0, col, { seg: 10 }); b.sph(.15, 0, .79, 0, col, { seg: 10, half: 1 }); for (const s of [-1, 1]) b.cyl(.16, .05, s * .2, .16, -.05, 'k', { rz: HP, seg: 10 }); rod(b, [0, .7, -.12], [0, .95, -.34], .025, 'd', 5); };
/* truck with a tank or a box body, nose at +z */
function truck(b, o = {}) {
  const L = o.L ?? 3.9, w = o.w ?? 1.12, c = o.col ?? 'p', ax = o.axles ?? [L / 2 - .62, -L / 2 + 1.35, -L / 2 + .6]; b.box(w * .6, .16, L - .2, 0, .52, 0, 'd', F0); for (const s of [-1, 1]) for (const z of ax) tyre(b, s * (w / 2 - .1), .33, z, .33, .24);
  const zc = L / 2 - .56; if (o.nosed) { rb(b, w * .78, .5, .62, 0, .86, L / 2 - .3, c, .08); b.box(w * .5, .3, .04, 0, .84, L / 2 + .01, 'k', F0); rb(b, w, .86, .74, 0, 1.12, L / 2 - .96, c, .09); b.box(w * .84, .32, .04, 0, 1.3, L / 2 - .58, GL, F0); for (const s of [-1, 1]) { b.box(.04, .3, .44, s * w / 2, 1.3, L / 2 - .96, GL, F0); b.box(.3, .1, .7, s * w * .42, .72, L / 2 - .5, c, { bevel: .02 }); } }
  else { rb(b, w, 1.06, 1.0, 0, 1.16, zc, c, .1); b.box(w * .86, .38, .04, 0, 1.38, L / 2 - .05, GL, F0); for (const s of [-1, 1]) b.box(.04, .34, .5, s * w / 2, 1.38, zc + .06, GL, F0); b.box(w * .6, .16, .04, 0, .96, L / 2 - .05, 'k', F0); } for (const s of [-1, 1]) b.box(.16, .11, .05, s * w * .36, .74, L / 2 + .01, lamp(0xfff0c8), F0); b.box(w, .15, .14, 0, .56, L / 2 - .02, 'd', F0);
  const z0 = -L / 2 + .06, z1 = L / 2 - (o.nosed ? 1.42 : 1.16), Lb = z1 - z0, zm = (z0 + z1) / 2;
  if (o.box) { rb(b, w + .04, 1.16, Lb, 0, 1.24, zm, c, .05); for (const s of [-1, 1]) { b.box(.03, .72, Lb * .36, s * (w / 2 + .03), 1.24, zm - Lb * .22, 'd', F0); b.box(.05, .05, Lb * .4, s * (w / 2 + .04), 1.64, zm - Lb * .22, c, F0); } for (const z of [-.3, .25]) b.box(w * .5, .12, .44, 0, 1.86, zm + z * Lb, 'd', { bevel: .02 }); return; }
  b.loft([{ at: z0, pts: K.sup(w * .84, .74, 3, 1.14) }, { at: z0 + .1, pts: K.sup(w + .02, .96, 3, 1.14) }, { at: z1 - .1, pts: K.sup(w + .02, .96, 3, 1.14) }, { at: z1, pts: K.sup(w * .84, .74, 3, 1.14) }], 0, 0, 0, o.tank ?? c, { crease: .8 }); b.box(.44, .05, Lb * .84, 0, 1.64, zm, 'd', F0); for (const k of [-.26, .2]) b.cyl(.15, .1, 0, 1.69, zm + k * Lb, 'm', { seg: 8 });
  if (o.band) b.loft([-.18, .18].map(q => ({ at: zm + q, pts: K.sup(w + .05, .99, 3, 1.14) })), 0, 0, 0, o.band, { crease: .8 }); for (const s of [-1, 1]) b.box(.1, .3, Lb * .34, s * (w / 2 - .02), .62, zm - .2, 'd', { bevel: .02 }); b.torus(.17, .05, w / 2 + .03, .66, zm + .6, 'k', { rz: HP, seg: 9 });
}
/* blast fence along x: a curved face on raking struts, open side at +z */
function blast(b, L, h = 1.0, col = GALV) { const p = [], n = 5; for (let i = 0; i <= n; i++) { const t = i / n; p.push([.42 * (1 - (1 - t) ** 2) - .42, h * t]); } p.reverse(); b.at(0, 0, 0, PI, () => b.ext([...p, ...p.slice().reverse().map(q => [q[0] + .06, q[1] + .01])], L, 0, 0, 0, col, { bevel: 0, crease: .8 })); const m = Math.max(1, Math.round(L / 1.1)); for (let i = 0; i <= m; i++) { const x = (i / m - .5) * (L - .1); bar(b, [x, 0, -.46], [x, h * .9, .02], .05, .07, 'd'); b.box(.07, .05, .6, x, .025, -.2, 'd', F0); } }

/* ---------- United States: strip with a fabric hangar and an expeditionary tower ---------- */
/* frame hangar from the Al Asad photo: upright legs, a hard knee, straight rafters to the ridge, canvas between the frames; along z, open at +z */
function canvasHangar(b, w, H, L) {
  const pr = (o = 0) => [[w / 2 + o, 0], [w * .47 + o, H * .37], [w * .435 + o * .8, H * .45 + o * .6], [0, H + o * 1.1], [-w * .435 - o * .8, H * .45 + o * .6], [-w * .47 - o, H * .37], [-w / 2 - o, 0]], skin = (z0, z1, a, c, col, rough = 1) => hoop(b, pr(a), pr(c), z0, z1, col, { crease: .3, rough, surf: 'fabric' });
  const n = 5, u = (L - .2) / n; for (let i = 0; i < n; i++) skin(-L / 2 + .1 + i * u, -L / 2 + .1 + (i + 1) * u, 0, -.07, i === 1 || i === 2 ? 't' : i % 2 ? CNV : CNV2); for (let i = 0; i <= n; i++) { const z = -L / 2 + .1 + i * u; skin(z - .06, z + .06, .06, -.16, ALU, .4); }
  /* purlins, back wall with a door, pegs, lamps under the ridge */
  for (const [x, y] of [[w * .22, H * .73], [-w * .22, H * .73], [0, H]]) b.box(.07, .07, L, x, y - .14, 0, ALU, F0); b.loft([{ at: -L / 2 + .12, pts: pr(-.08) }, { at: -L / 2 + .18, pts: pr(-.08) }], 0, 0, 0, CNV, { crease: .3, rough: 1 }); for (const x of [-.28, 0, .28]) b.box(.07, H * (1 - Math.abs(x) * 1.2) - .1, .05, x * w, H * (1 - Math.abs(x) * 1.2) / 2, -L / 2 + .08, ALU, F0); b.at(-w * .14, 0, -L / 2 + .1, PI, () => mdoor(b, .7, 1.4, PND));
  b.box(w - .2, .06, L - .3, 0, .04, .05, 0x8d8063, F0); for (const s of [-1, 1]) { b.box(.3, .16, L, s * (w / 2 + .1), .08, 0, TSL, { bevel: .02 }); b.box(.12, .08, L * .7, s * w * .17, H * .72, 0, lamp(0xfff4dc), F0); }
  /* canvas doors gathered at the jambs */
  for (const s of [-1, 1]) for (let i = 0; i < 3; i++) b.cyl(.13 - i * .02, H * .52, s * (w / 2 - .32 - i * .2), H * .26, L / 2 - .16 - i * .05, i % 2 ? CNV : CNV2, { seg: 7, rough: 1 });
}
/* control tower: glass cab on a braced steel stalk */
function stalkTower(b) {
  b.box(2.6, .2, 2.6, 0, .1, 0, CONC2); b.box(1.3, 4.4, 1.3, 0, 2.3, 0, PNL, { bevel: .03 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.2, 4.5, .2, sx * .98, 2.3, sz * .98, SHL, { bevel: .02 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (let i = 0; i < 3; i++) { const y = .3 + i * 1.42; bar(b, [-.98, y, .98], [.98, y + 1.36, .98], .07, .07, SHL); b.box(1.96, .1, .1, 0, y + 1.38, .98, SHL, F0); } b.box(.6, .9, .04, 0, 3.6, .66, GL); });
  b.box(3.2, .16, 3.2, 0, 4.6, 0, PND, { bevel: .03 }); wrail(b, [[1.5, 4.68, 1.5], [-1.5, 4.68, 1.5], [-1.5, 4.68, -1.5], [1.5, 4.68, -1.5], [1.5, 4.68, 1.5]], .55, SHL); b.loft([{ at: 4.68, pts: oct(1.08) }, { at: 5.0, pts: oct(1.12) }], 0, 0, 0, PNL, { axis: 'y', crease: .3 }); b.loft([{ at: 5.0, pts: oct(1.08) }, { at: 6.05, pts: oct(1.36) }], 0, 0, 0, GL, { axis: 'y', crease: .3 }); const lo = oct(1.1), up = oct(1.38); for (let k = 0; k < 8; k++) rod(b, [lo[k][0], 5.0, lo[k][1]], [up[k][0], 6.07, up[k][1]], .055, SHL, 5);
  b.loft([{ at: 6.05, pts: oct(1.62) }, { at: 6.25, pts: oct(1.66) }], 0, 0, 0, SHL, { axis: 'y', crease: .3 }); b.loft([{ at: 6.25, pts: oct(1.42) }, { at: 6.33, pts: oct(1.38) }], 0, 0, 0, 't', { axis: 'y', crease: .3 });
}
/* turning search aerial: one bent sheet with its feed horn */
function scanner(b, x, y, z, w, h, col, o = {}) {
  b.part('radar', [x, y, z]); hi(b, x, y, z, 0, () => { b.cyl(.12, .5, 0, .25, 0, 'm', { seg: 8 }); b.box(.44, .22, .4, 0, .52, 0, 'd'); for (const s of o.twin ? [1, -1] : [1]) b.at(0, .62, 0, s > 0 ? 0 : PI, () => { const st = []; for (let i = 0; i <= 6; i++) { const u = i / 6 * 2 - 1, q = -.34 * u * u; st.push({ at: u * w / 2, pts: [[q - .03, 0], [q + .03, 0], [q + h * .32, h], [q + h * .24, h]] }); } b.loft(st, 0, s > 0 ? 0 : .16, o.twin ? .3 : .1, s > 0 ? col : o.back ?? col, { axis: 'x', crease: 1.2 }); rod(b, [0, .04, .1], [0, .38, 1.0], .035, 'm', 4); b.box(.16, .16, .16, 0, .4, 1.02, 'm'); }); }); b.part('body');
}
export function usBase(b, S, f, def) {
  const X = def.size, Z = def.deep, xr = -X + 2.7; pave(b, -X + 5.4, -Z + .1, X - .1, Z - .1, APT); joints(b, -X + 5.4, -Z, X, Z, 4, 14, 0x95886a);
  b.at(xr, 0, 0, 0, () => runway(b, 5.2, Z * 2 - .3, { num: ['18', '36'] })); paint(b, .12, Z * 2 - 1.2, -X + 5.75, 0, YEL);
  /* aluminium matting under each stand, planks laid like brickwork */
  for (const [x, z] of def.stands) { pave(b, x - 4.9, z - 3.55, x + 5.0, z + 3.55, MAT, .052); for (let j = 0; j < 8; j++) { b.box(9.9, .01, .05, x + .05, G + .056, z - 3.55 + (j + .5) * .89, MAT2, F0); for (let i = 0; i < 3; i++) b.box(.05, .01, .84, x - 4.9 + (i + (j % 2 ? .5 : 1)) * 3.0, G + .056, z - 3.55 + (j + 1) * .89 - .0, MAT2, F0); } }
  stands(b, def, { nose: 5.3, half: 3.45, oil: 0x6d675a });
  const zb = -Z + 2.55; P(b, 5.0, zb, 0, () => { canvasHangar(b, 7.4, 3.2, 4.5); b.at(1.7, .03, .5, -.35, () => tug(b, 0xc9b27a)); b.at(-1.9, .03, -.3, 0, () => { b.box(.8, .1, 1.9, 0, .42, 0, YEL, F0); for (const s of [-1, 1]) for (const z of [-.7, .7]) b.cyl(.15, .1, s * .4, .15, z, 'k', { rz: HP, seg: 9 }); b.lathe([[.3, -1.1], [.36, -.7], [.36, .3], [.26, .7], [.2, 1.1]], 0, .82, 0, ALU, { seg: 14, crease: .6 }); b.cyl(.3, .04, 0, .82, -1.08, 'k', { rx: HP, seg: 14 }); }); b.at(-.2, .03, -1.5, 0, () => genset(b, PNL)); });
  const tx = -1.55, tz = zb - .3; P(b, tx, tz, 0, () => stalkTower(b)); scanner(b, tx, G + 6.33, tz, 2.5, .82, SHL); whip(b, tx + 1.0, G + 6.2, tz - .8, 1.7); whip(b, tx - 1.0, G + 6.2, tz - .7, 1.2);
  P(b, tx + .1, -Z + 4.75, 0, () => chocks(b)); P(b, tx - 1.1, -Z + 4.6, 0, () => bottle(b)); P(b, tx + 1.4, -Z + 4.6, 0, () => bottle(b));
  /* blast walls behind the tails, the bowser drawn up in the gap */
  for (const i of [0, 1, 3]) P(b, X - .42, def.stands[i][1], HP, () => twall(b, 4.6, 1.5)); P(b, X - .72, def.stands[2][1] + .2, 0, () => truck(b, { col: PNL, L: 4.0, band: 't' })); for (const [i, k] of [[0, 1], [1, 1], [2, -1]]) { const z = (def.stands[i][1] + def.stands[i + 1][1]) / 2; P(b, X - .42, z + (k < 0 ? .3 : 0), -HP, () => light(b, 4.4, 3)); P(b, X - .5, z - 1.0, HP, () => bottle(b)); }
  P(b, X - .45, -Z + 5.45, 0, () => flag(b, 5.0, 1.5)); sock(b, X - .5, Z - .75, 3.2); for (const [x, z, a] of [[X - 1.25, def.stands[1][1] + 2.6, 1.6], [X - 1.3, def.stands[3][1] + 2.9, -1.4]]) deckhand(b, x, G + .05, z, 0x8a7a5a, 0xc9a13a, { scale: .5, ry: a });
  b.meta.h = 7.4; b.meta.flat = true;
}

/* ---------- United Kingdom: a short strip with a training ramp, a hardened shelter, a brick and render tower ---------- */
/* ski-jump on steel trestles after the UK-built ramp at Patuxent River: L long, rising to h; +z is the way the jet goes */
function skiJump(b, w, L, h) {
  const R = (L * L + h * h) / 2 / h, y = s => R - Math.sqrt(R * R - s * s), n = 12, top = [], bot = []; for (let i = 0; i <= n; i++) { const s = L * i / n; top.push([s, y(s) + .1]); bot.push([s, Math.max(0, y(s) - .1)]); }
  b.ext([...top, ...bot.slice().reverse()], w, 0, 0, 0, DECK, { bevel: 0, crease: .5, rough: .95 });
  const strip = (x, d, col, s0, s1, up) => { for (let i = 0; i < 8; i++) { const a = s0 + (s1 - s0) * i / 8, c = s0 + (s1 - s0) * (i + 1) / 8, m = (a + c) / 2; b.box(d, .02, Math.hypot(c - a, y(c) - y(a)) + .02, x, (y(a) + y(c)) / 2 + .1 + up, m, col, { rx: -Math.atan2(y(c) - y(a), c - a), bevel: 0 }); } }; strip(0, .5, 0x303235, 0, L, .008); for (const s of [-1, 1]) strip(s * (w / 2 - .32), .11, WHT, .1, L - .05, .012);
  /* edge plates, stencilled every bay */
  for (const s of [-1, 1]) for (let i = 0; i < 9; i++) { const a = L * i / 9, c = L * (i + 1) / 9, q = -Math.atan2(y(c) - y(a), c - a); b.box(.08, .22, Math.hypot(c - a, y(c) - y(a)) - .06, s * (w / 2 + .05), (y(a) + y(c)) / 2 + .02, (a + c) / 2, STEEL, { rx: q, bevel: 0 }); b.box(.02, .07, .34, s * (w / 2 + .1), (y(a) + y(c)) / 2 + .03, (a + c) / 2, WF, { rx: q, bevel: 0 }); }
  /* trestles and their diagonals */
  const at = []; for (let s = L * .42; s < L; s += L * .114) at.push(s); at.forEach((s, i) => { const H = y(s) - .1; b.box(w - .2, .14, .14, 0, H - .07, s, STEEL, F0); for (const x of [-1, 0, 1]) { b.box(.13, H, .13, x * (w / 2 - .22), H / 2, s, STEEL, F0); b.box(.34, .06, .34, x * (w / 2 - .22), .03, s, 'd', F0); } for (const x of [-1, 1]) { if (i % 2 === 0 && at[i + 1]) { const q = at[i + 1], Q = y(q) - .2; rod(b, [x * (w / 2 - .22), .1, s], [x * (w / 2 - .22), Q, q], .03, STEEL, 4); rod(b, [x * (w / 2 - .22), H - .1, s], [x * (w / 2 - .22), .1, q], .03, STEEL, 4); } } if (i > 1) { rod(b, [-w / 2 + .22, .1, s], [0, H - .1, s], .025, STEEL, 4); rod(b, [w / 2 - .22, .1, s], [0, H - .1, s], .025, STEEL, 4); } });
  b.box(w + .1, .1, .1, 0, h + .06, L, STEEL, F0); for (const s of [-1, 0, 1]) b.box(.16, .08, .08, s * (w / 2 - .3), h + .15, L, lamp(0xff4030), F0);
}
/* hardened shelter seen from its doors at +z. The door frame keeps the proportions of the photo: seven fanned posts, two rails, crossed braces below */
function hardShelter(b, w, H, L, no) {
  const A = (dw, dh) => arc(w + dw, H + dh, 16, .92), q = w / 2, F = L / 2; b.loft([{ at: -F, pts: A(0, 0) }, { at: F - .1, pts: A(0, 0) }], 0, 0, 0, HASC, { crease: .9, rough: .95 }); for (let i = 0; i < 4; i++) { const z = -F + .2 + i * (L - .5) / 3; b.loft([{ at: z - .05, pts: A(.07, .035) }, { at: z + .05, pts: A(.07, .035) }], 0, 0, 0, 0x4f4d40, { crease: .9, rough: 1 }); }
  hoop(b, arc(w + .12, H + .06, 14, .92, .6, PI - .6), arc(w, H, 14, .92, .6, PI - .6), -.72, .12, 't', { rough: .9, surf: 'concrete' });
  b.loft([{ at: F - .22, pts: A(.22, .11) }, { at: F, pts: A(.22, .11) }], 0, 0, 0, 0x6d695a, { crease: .9, rough: .95 }); b.loft([{ at: F - .02, pts: A(-.34, -.17) }, { at: F + .03, pts: A(-.34, -.17) }], 0, 0, 0, HASF, { crease: .9, rough: 1 }); b.box(.05, H - .3, .03, 0, H / 2 - .1, F + .04, 'k', F0);
  const po = [[.93, .7, .6], [.646, .465, .805], [.35, .232, .925], [.02, .02, .95]], z = F + .09, x = ([a, c, t], y) => (a + (c - a) * Math.min(1, y / t)) * q; for (const s of [-1, 1]) {
    for (const p of po) bar(b, [s * p[0] * q, .04, z], [s * p[1] * q, p[2] * H, z], .09, .1, GALV); for (const y of [.05, .42, .74]) { const e = y > .6 ? po[1] : po[0]; b.box(x(e, y) + .02, .08, .09, s * x(e, y) / 2, y * H, z, GALV, F0); } for (let i = 0; i < 3; i++) { bar(b, [s * po[i][1] * q, po[i][2] * H, z], [s * po[i + 1][1] * q, po[i + 1][2] * H, z], .07, .08, GALV); const [a, c] = [po[i], po[i + 1]]; for (const [u, v] of [[a, c], [c, a]]) rod(b, [s * x(u, .05), .05 * H, z - .02], [s * x(v, .42), .42 * H, z - .02], .028, GALV, 4); b.box(.22, .1, .12, s * (a[0] + c[0]) / 2 * q, .14, z - .04, 0x8a8574, F0); }
    b.at(s * w * .16, H + .04, F - .12, 0, () => { b.box(.05, .26, .05, 0, .1, 0, 'd', F0); b.box(.24, .16, .12, 0, .26, .04, 'd', F0); b.box(.2, .12, .03, 0, .26, .11, lamp(0xfff4dc), F0); });
  }
  plate(b, no, w * .1, H * .83, F + .16, .4, WF);
  /* back: jet-blast duct and a steel door */
  b.at(0, 0, -F, PI, () => { b.box(1.7, 1.1, .1, 0, .95, .02, 0x4a483d, { bevel: .03 }); for (let i = 0; i < 4; i++) b.box(1.5, .06, .08, 0, .6 + i * .24, .08, 'd', F0); b.at(-w * .3, 0, 0, 0, () => mdoor(b, .6, 1.3, DGN)); });
}
/* watch office: rendered block on a brick base, balcony toward the field, square glass room; +z faces the field */
function watchOffice(b, w, d) {
  b.box(w + .1, .5, d + .1, 0, .25, 0, BRK, F0); b.box(w, 3.3, d, 0, 1.65 + .1, 0, REND, { bevel: .03 }); b.box(w + .14, .14, d + .14, 0, 3.44, 0, WF, { bevel: .03 }); b.box(w - .1, .05, d - .1, 0, 3.53, 0, 0x6d6a62, F0);
  const win = (n, L, y, hh, lit) => { for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * L / n; b.box(L / n * .72 + .12, hh + .12, .05, x, y, .01, DGN, F0); b.box(L / n * .72, hh, .05, x, y, .03, (i + lit) % 3 === 0 ? WARM : GL, F0); b.box(.04, hh, .06, x, y, .035, DGN, F0); } }; for (let k = 0; k < 4; k++) { const L = k % 2 ? d : w; b.at(k % 2 ? (k === 1 ? 1 : -1) * w / 2 : 0, 0, k % 2 ? 0 : (k ? -1 : 1) * d / 2, k * HP, () => { win(2, L - .3, 2.75, .8, k); win(2, L - .3, 1.15, .7, k + 1); }); }
  b.box(w + .5, .1, .6, 0, 2.02, d / 2 + .2, WF, { bevel: .02 }); wrail(b, [[-w / 2 - .2, 2.07, d / 2], [-w / 2 - .2, 2.07, d / 2 + .46], [w / 2 + .2, 2.07, d / 2 + .46], [w / 2 + .2, 2.07, d / 2]], .5);
  hi(b, 0, 3.55, 0, 0, () => { const r = 1.86; b.loft([{ at: 0, pts: rect(r, r) }, { at: .34, pts: rect(r + .04, r + .04) }], 0, 0, 0, WF, { axis: 'y', crease: .3 }); b.loft([{ at: .34, pts: rect(r, r) }, { at: 1.36, pts: rect(r + .4, r + .4) }], 0, 0, 0, GL, { axis: 'y', crease: .3 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (const x of [-1, -.33, .33]) rod(b, [x * r / 2, .32, r / 2 + .01], [x * (r / 2 + .2), 1.38, r / 2 + .21], x === -1 ? .06 : .035, WF, 4); }); b.box(r + .8, .16, r + .8, 0, 1.44, 0, WF, { bevel: .04 }); b.box(r + .5, .08, r + .5, 0, 1.56, 0, 't', { bevel: .02 }); });
}
export function ukBase(b, S, f, def) {
  const X = def.size, Z = def.deep, zs = -Z + 2.35; pave(b, -X + .1, -Z + 4.75, X - .1, Z - .1, WET); joints(b, -X, -Z + 4.75, X, Z, 10, 6, 0x56544e);
  /* repairs in newer asphalt, as on the shelter aprons */
  for (const [x0, z0, x1, z1] of [[-3.0, -4.6, 1.2, 1.6], [-11.4, 4.1, -8.2, 8.6], [5.2, 2.4, 9.2, 5.0], [-1.0, 6.0, 1.6, 9.6]]) pave(b, x0, z0, x1, z1, 0x5f6064, .052);
  pave(b, 9.75, -Z + .1, X - .1, -Z + 4.75, WET); pave(b, -X + .1, -Z + .1, -4.4, -Z + 4.75, TURF, .04); for (let i = 0; i < 4; i++) pave(b, -X + .1 + i * 1.9, -Z + .1, -X + 1.05 + i * 1.9, -Z + 4.75, TURF2, .052); b.at(2.55, 0, zs, HP, () => runway(b, 4.5, 14.3, { keys: [1], num: ['27', '27'], nk: 6, dash: 3 })); P(b, -1.9, zs, -HP, () => skiJump(b, 4.1, 9.7, 1.4)); paint(b, X * 2 - 1.2, .11, 0, -Z + 5.05, YEL);
  stands(b, def, { nose: 5.0, half: 3.5, len: 4.4, oil: 0x55524b });
  const xb = X - 1.18, zh = def.stands[3][1] - .15; P(b, xb, zh, -HP, () => hardShelter(b, 6.7, 2.55, 2.1, '44')); const tz = zh - 4.85; P(b, xb + .05, tz, -HP, () => watchOffice(b, 2.5, 2.05)); scanner(b, xb + .05, G + 5.16, tz, 2.2, .7, WF); whip(b, X - .35, G + 3.6, tz + 1.1, 2.0); whip(b, X - .4, G + 3.6, tz - 1.1, 1.5);
  /* squadron hut with its lawn */
  pave(b, X - 2.3, -Z + 4.85, X - .1, tz - 1.45, TURF, .07); P(b, xb + .1, -2.65, HP, () => { b.box(3.1, 1.35, 1.7, 0, .67, 0, BRK, F0); b.ext([[-1.05, 1.3], [1.05, 1.3], [0, 1.95]], 3.3, 0, 0, 0, 0x59636c, { bevel: 0, crease: .2 }); for (const s of [-1, 1]) b.at(0, 0, s * .85, s > 0 ? 0 : PI, () => { for (const x of [-1.05, .95]) { b.box(.72, .66, .05, x, .85, .01, WF, F0); b.box(.6, .54, .05, x, .85, .03, x < 0 ? WARM : GL, F0); b.box(.04, .54, .06, x, .85, .035, WF, F0); } mdoor(b, .56, 1.1, DGN); }); });
  P(b, X - .5, -Z + 5.15, 0, () => flag(b, 4.4, 1.4)); sock(b, X - .45, -Z + .6, 3.2);
  /* gear on the hardstanding past the runway end: bowser, tractor and bar */
  P(b, X - 1.72, -Z + 1.4, PI, () => tug(b)); P(b, X - 1.75, -Z + 3.9, 0, () => towbar(b)); P(b, X - .72, -Z + 2.75, 0, () => truck(b, { col: 'p', L: 3.7, band: YEL })); P(b, X - 2.2, tz - .75, 0, () => bottle(b)); P(b, X - 2.25, tz + .95, HP, () => chocks(b)); P(b, -X + .25, Z - .2, 2.3, () => light(b, 4.2, 3)); P(b, X - 2.6, -Z + 5.25, -.6, () => light(b, 4.2, 3)); deckhand(b, X - 2.75, G + .05, Z - .3, 0xd9e04a, 0x3a5a8a, { scale: .5, ry: 2.4 });
  b.meta.h = 6.6; b.meta.flat = true;
}

/* ---------- China: runway down the middle, hangarettes and the tower across the far end ---------- */
/* row of n open bays along x under one shed roof of dark panels, white frames; open at +z */
function hangarettes(b, w, d, n, o = {}) {
  const hf = 3.35, hb = 2.55, u = w / n, sl = Math.atan2(hf - hb, d), roofY = z => hf - (d / 2 - z) * (hf - hb) / d; b.box(w, hb, .16, 0, hb / 2, -d / 2 + .08, WP, F0); b.box(w - .2, .06, d - .1, 0, .04, 0, 0x6f777a, F0);
  for (let i = 0; i <= n; i++) { const x = (i / n - .5) * (w - .3); b.ext([[-d / 2, 0], [d / 2, 0], [d / 2, hf], [-d / 2, hb]], i % n ? .2 : .3, x, 0, 0, WP, { bevel: .02 }); b.box(.44, .5, .44, x, .25, d / 2 - .1, YEL, { bevel: .02 }); b.box(.46, .14, .46, x, .26, d / 2 - .1, INK, F0); }
  b.at(0, (hf + hb) / 2 + .1, 0, [-sl, 0, 0], () => { const D = Math.hypot(d, hf - hb) + .7; b.box(w + .5, .16, D, 0, 0, 0, WP, { bevel: .03 }); for (let i = 0; i < n * 2; i++) { const x = (i - n + .5) * u / 2, tm = o.team?.includes(i); b.box(u / 2 - .16, .05, D - .5, x, .1, 0, tm ? 't' : PVR, F0); if (!tm) for (const z of [-.25, 0, .25]) b.box(u / 2 - .16, .012, .035, x, .13, z * D, [0x46536b, 0, 0, .4, 0, .4], F0); } b.box(w + .54, .3, .12, 0, -.04, D / 2, CR, { bevel: .02 }); });
  for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * u; for (const s of [-1, 1]) b.box(.12, .08, d * .6, x + s * u * .22, roofY(0) - .18, 0, lamp(0xeaf6ff), F0); b.at(x, 0, -d / 2, PI, () => { for (const q of [-.28, .28]) { b.box(u * .3, .6, .05, q * u, 1.75, .01, 'd', F0); b.box(u * .3 - .12, .48, .05, q * u, 1.75, .03, BG, F0); } mdoor(b, .7, 1.4, WP2); }); }
  b.box(w - .3, .46, .1, 0, hf - .42, d / 2 - .06, WP2, F0);
}
/* figures standing on a wall */
const plate = (b, s, x, y, z, k, col) => b.at(x, y, z, [HP, 0, 0], () => b.at(0, -G - .075, 0, 0, () => figure(b, s, 0, 0, k, col)));
export function chinaBase(b, S, f, def) {
  b.grime = 1; const X = def.size, Z = def.deep, w = 5.6, zb = -Z + 2.85, zf = zb + 2.7; for (const s of [-1, 1]) pave(b, s < 0 ? -X + .1 : w / 2, -Z + .1, s < 0 ? -w / 2 : X - .1, Z - .1, PAV); for (const s of [-1, 1]) joints(b, s < 0 ? -X : w / 2, -Z, s < 0 ? -w / 2 : X, Z, 6, 9, PAV2);
  runway(b, w - .1, Z * 2 - .2, { col: TAR, num: ['17', '35'], lamps: [0x60b8ff, 0x60b8ff], paint: 'w' }); for (const s of [-1, 1]) { paint(b, .12, Z * 2 - 1.2, s * (w / 2 + .22), 0, YEL); paint(b, X - w / 2 - 1.2, .12, s * (X + w / 2) / 2, zf + .35, CR); }
  stands(b, def, { nose: 5.9, half: 3.85, len: 5.2, box: 'w', oil: 0x7d8486 });
  P(b, -8.95, zb - .1, 0, () => hangarettes(b, 11.5, 4.5, 2, { team: [0] })); P(b, 11.75, zb - .1, 0, () => hangarettes(b, 5.9, 4.5, 1, { team: [1] }));
  /* tower between the rows: white wings on a dark podium, the shaft rising from the middle */
  const tx = 5.75, tz = zb - .25; P(b, tx, tz, 0, () => {
    b.box(5.0, .5, 4.2, 0, .25, 0, PAV2, { bevel: .04 }); b.box(4.6, 1.3, 3.0, 0, 1.1, -.4, WP, { bevel: .05 }); b.at(0, .62, 1.12, 0, () => { b.box(4.2, .7, .06, 0, .5, 0, BG, F0); for (let i = 0; i <= 8; i++) b.box(.07, .78, .1, (i / 8 - .5) * 4.2, .5, .02, WP, F0); }); b.box(4.7, .16, 3.1, 0, 1.8, -.4, CR, { bevel: .02 }); b.box(4.4, .06, 2.8, 0, 1.9, -.4, 0x5b646a, F0); for (const s of [-1, 1]) { b.box(1.3, 1.0, 1.5, s * 1.45, 2.35, -.7, WP, { bevel: .05 }); b.box(1.1, .05, 1.3, s * 1.45, 2.87, -.7, 't', F0); b.box(.7, .4, .05, s * 1.45, 2.45, .07, BG, F0); }
    b.at(0, 0, -1.92, PI, () => { for (const x of [-1.5, 0, 1.5]) { b.box(.9, .6, .05, x, 1.15, .01, BG, F0); } }); b.lathe([[.78, 1.8], [.6, 2.6], [.55, 4.6], [.8, 5.2], [1.45, 5.55], [1.5, 5.7]], 0, 0, 0, WP, { axis: 'y', seg: 20, rough: .42, crease: 1 }); b.lathe([[1.4, 5.7], [1.72, 6.45]], 0, 0, 0, BG, { axis: 'y', seg: 20, crease: 1 }); for (let k = 0; k < 10; k++) { const a = k * TAU / 10; rod(b, [Math.sin(a) * 1.42, 5.7, Math.cos(a) * 1.42], [Math.sin(a) * 1.74, 6.45, Math.cos(a) * 1.74], .04, WP, 4); }
    b.lathe([[1.9, 6.45], [1.95, 6.55], [1.7, 6.72], [.5, 6.85], [.001, 6.86]], 0, 0, 0, WP, { axis: 'y', seg: 20, crease: .9 }); b.lathe([[1.0, 6.82], [1.55, 6.77], [1.55, 6.8], [1.0, 6.86]], 0, 0, 0, 't', { axis: 'y', seg: 20 }); b.lathe([[1.53, 5.52], [1.56, 5.6], [1.53, 5.68]], 0, 0, 0, CR, { axis: 'y', seg: 20 });
  });
  b.part('radar', [tx, G + 6.86, tz]); hi(b, tx, G + 6.86, tz, 0, () => { b.cyl(.14, .5, 0, .25, 0, WP2, { seg: 8 }); b.at(0, .5, 0, [-.12, 0, 0], () => { rb(b, 2.4, .62, .22, 0, .31, 0, WP, .1); b.box(2.2, .44, .04, 0, .31, .12, 'd', F0); b.box(2.42, .1, .24, 0, .02, 0, CR, F0); }); }); b.part('body');
  /* the green power truck of the photo waits in a bay, tractor and gear in the others */
  P(b, -11.8, zb - .3, 0, () => truck(b, { col: 0x46562f, L: 3.8, box: 1 })); P(b, -6.0, zb - .1, .2, () => { tug(b, 0xd8dcd6); }); P(b, 12.4, zb - .3, 0, () => truck(b, { col: 0x46562f, L: 3.7, band: CR })); P(b, -8.0, zf - .4, 0, () => chocks(b)); P(b, 9.7, zf - .6, 0, () => { bottle(b); b.at(.6, 0, 0, 0, () => bottle(b)); });
  P(b, 3.45, zf - .2, 0, () => flag(b, 4.8, 1.5)); sock(b, X - .5, Z - .9, 3.0, 0xff5a20, 'w'); for (const [x, z, a] of [[-X + .4, Z - .5, 2.4], [X - .4, -.6 + 3.45, -HP], [-X + .4, 2.85, HP]]) P(b, x, z, a, () => light(b, 4.6, 3)); deckhand(b, 7.5, G + .05, zf + .15, 0x2c3f5e, 0xe8e8e4, { scale: .5, ry: .4 }); b.meta.h = 7.5; b.meta.flat = true;
}

/* ---------- Russia: a long strip of precast slabs, paired steel arches with concrete fronts ---------- */
/* one steel arch along z, its thick pale front at +z; sizes from the Morozovsk pictures, length 1.3 × width */
function archShelter(b, w, H, L, o = {}) {
  const A = (dw, dh = dw / 2, n = 16) => arc(w + dw, H + dh, n), ring = (z0, z1, a, c, col) => hoop(b, A(a), A(c), z0, z1, col);
  ring(-L / 2, L / 2 - .5, 0, -.24, ZINC); const n = 9; for (let i = 0; i < n; i++) ring(-L / 2 + .08 + i * (L - .8) / (n - 1) - .06, -L / 2 + .08 + i * (L - .8) / (n - 1) + .06, .09, -.02, i % 2 ? ZINC : ZINC2);
  hoop(b, arc(w + .2, H + .1, 10, 1, .95, PI - .95), arc(w + .02, H, 10, 1, .95, PI - .95), -L * .3, L * .1, 't', { rough: .7 });
  /* front: square-shouldered concrete ring, sliding doors parked on both sides */
  { const p = arc(w - .5, H - .3, 16), q = [[w / 2 + .16, 0], [w / 2 + .16, H * .62], [w * .3, H + .22], [-w * .3, H + .22], [-w / 2 - .16, H * .62], [-w / 2 - .16, 0]]; b.at(0, 0, L / 2 - .28, HP, () => b.ext([...q.map(v => [-v[0], v[1]]), ...p.slice().reverse().map(v => [-v[0], v[1]])], .5, 0, 0, 0, 0xc4c5bc, { bevel: 0, crease: .5, rough: .95 })); }
  b.loft([{ at: -L / 2 + .1, pts: A(-.2) }, { at: -L / 2 + .2, pts: A(-.2) }], 0, 0, 0, RC2, { crease: .9, rough: .95 }); b.at(0, 0, -L / 2 + .08, PI, () => { mdoor(b, .7, 1.3, STL); b.box(1.2, .5, .08, 0, H * .7, .02, 'd', F0); for (let i = 0; i < 3; i++) b.box(1.1, .04, .1, 0, H * .7 - .14 + i * .14, .05, STL, F0); });
  b.box(w - .6, .06, L - .3, 0, .045, 0, 0x55595a, F0); for (let k = 1; k < 5; k++) { const a = k * PI / 5; b.box(.16, .06, L * .5, Math.cos(a) * (w / 2 - .4), Math.sin(a) * (H - .3), -.2, lamp(0xffe0a8), F0); } b.box(w - .7, .1, .1, 0, .06, L / 2, 'm', F0); plate(b, o.no ?? '1', 0, H - .02, L / 2 - .01, .36, INK);
}
/* control tower: battered shaft flaring into a canted cab */
function flaredTower(b) {
  batter(b, 2.6, 2.4, 1.4, .3, .25, 0, 0, 0, RC2); batter(b, 1.9, 1.8, 2.7, .22, .2, 0, 1.4, 0, RC); batter(b, 1.5, 1.4, .8, -.55, -.55, 0, 4.1, 0, RC); b.box(2.8, .16, 2.7, 0, 4.95, 0, RC2); batter(b, 2.4, 2.3, .85, -.24, -.24, 0, 5.02, 0, GL, { rough: .08, metal: .9 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) rod(b, [sx * 1.2, 5.02, sz * 1.15], [sx * 1.44, 5.88, sz * 1.39], .07, RC2, 4); for (const q of [-.45, .45]) for (const s of [-1, 1]) { rod(b, [q, 5.02, s * 1.17], [q * 1.15, 5.88, s * 1.41], .04, RC2, 4); rod(b, [s * 1.22, 5.02, q], [s * 1.46, 5.88, q * 1.15], .04, RC2, 4); }
  b.box(3.3, .24, 3.2, 0, 6.0, 0, RC2); b.box(2.9, .06, 2.8, 0, 6.14, 0, 't'); for (const s of [1, -1]) for (let i = 0; i < 3; i++) b.box(.34, .6, .05, 0, 1.9 + i * .85, s * (.82 - i * .06), GL); b.at(0, 0, 1.2, 0, () => mdoor(b, .7, 1.2, STL)); b.at(-.92, 1.4, 0, -HP, () => ladder(b, 3.4));
}
export function russiaBase(b, S, f, def) {
  const X = def.size, Z = def.deep, x1 = -X + 6; pave(b, x1, -Z + .1, X - .1, Z - .1, GRS, .03);
  /* precast slabs: the runway in long lanes, the apron with a stepped edge */
  const slab = (x, z, w, d, k) => b.box(w - .05, .055, d - .05, x, G + .028, z, k % 4 ? (k % 3 ? RP : RP2) : RC, { bevel: 0, rough: .95 }); pave(b, -X + .1, -Z + .1, x1, Z - .1, RC3, .02); for (let i = 0; i < 4; i++) for (let j = 0; j < 14; j++) { const z0 = -Z + .1 + (j - (i % 2) / 2) * 2.94, a = Math.max(-Z + .1, z0), c = Math.min(Z - .1, z0 + 2.94); if (c - a > .2) slab(-X + .82 + i * 1.46, (a + c) / 2, 1.46, c - a, i * 5 + j * 3 + (i * j) % 3); }
  for (let j = 0; j < 14; j++) for (let i = 0; i < 5; i++) { const w = 2.72, x = x1 + .1 + (i + .5) * w, z = -Z + .1 + (j + .5) * 2.843, step = i === 4 ? [0, .5, .5, 0, .9, .4, 0, 0, .6, 0, .5, 0, .9, .3][j] : 0; slab(x - step / 2, z, w - step, 2.843, i * 7 + j * 5 + (i * j) % 4); }
  b.at(-X + 3, 0, 0, 0, () => runway(b, 5.8, Z * 2 - .3, { col: 0, num: ['05', '23'], rub: 0x6c6e69 })); paint(b, .13, Z * 2 - 6.6, x1 + .35, 3.1, WHT);
  /* curved lead-ins, one from each side, as they are painted at Morozovsk */
  for (const [x, z] of def.stands) for (const s of [-1, 1]) for (let i = 0; i < 7; i++) { const r = 2.9, a = (i + .5) / 7 * HP; if (Math.abs(z + s * r) < Z - .6) paint(b, .1, r * HP / 7 + .03, x1 + .35 + r * (1 - Math.cos(a)), z + s * (r - r * Math.sin(a)), WHT, -s * a, .072); }
  stands(b, def, { nose: 6.2, half: 3.95, len: 5.6, line: WHT, at: 3.75, oil: 0x74756e });
  const zb = -Z + 3.0; for (const [x, n] of [[-1.35, '1'], [3.55, '2']]) P(b, x, zb, 0, () => archShelter(b, 4.5, 2.75, 5.5, { no: n })); P(b, 1.1, zb - .2, 0, () => b.box(.36, .5, 4.6, 0, .25, 0, RC, { bevel: .03 }));
  const tx = 8.05, tz = -Z + 2.1; P(b, tx, tz, 0, () => flaredTower(b)); scanner(b, tx, G + 6.17, tz, 3.0, .8, 0x84492a, { twin: 1, back: 0xa9adaa }); whip(b, tx - 1.3, G + 6.1, tz - 1.2, 1.6);
  P(b, 7.7, -Z + 5.0, HP, () => truck(b, { col: 'p', L: 4.0, tank: RP, band: 't' })); P(b, -1.6, zb + .4, 0, () => { b.at(.5, 0, .4, .3, () => tug(b, 0xc06a1e)); b.at(-.9, 0, -.8, 0, () => { drum(b, 0, 0, 0x84492a); drum(b, .62, .1, 0x84492a); }); }); P(b, 3.7, zb + 1.2, .1, () => towbar(b, 2.6)); P(b, 4.7, zb - .6, 0, () => genset(b, 'p'));
  /* blast fences behind the tails, open in the middle for the sting of the Su-34 */
  for (const [, z] of def.stands) { for (const s of [-1, 1]) P(b, X - .5, z + s * 1.45, -HP, () => blast(b, 2.0, 1.1, RC)); P(b, X - .4, z + 2.75, 0, () => bottle(b)); } for (const [i, a] of [[0, -1.8], [2, -1.3]]) P(b, X - .4, (def.stands[i][1] + def.stands[i + 1][1]) / 2, a, () => light(b, 4.8, 3)); P(b, X - .4, -Z + 7.0, 0, () => flag(b, 4.8, 1.4)); sock(b, X - .5, Z - .8, 3.2, 0xff7a20, 'm');
  deckhand(b, 6.6, G + .05, zb + 3.2, 0x3a4a6a, 0x2a2c30, { scale: .5, ry: .3 }); deckhand(b, -3.55, G + .05, zb + 3.3, 0x5c6650, 0x5c6650, { scale: .5, ry: 2 }); b.meta.h = 7; b.meta.flat = true;
}

/* ---------- North Korea: a pale narrow strip that runs into the mountain ---------- */
export function koreaBase(b, S, f, def) {
  const X = def.size, Z = def.deep, xr = -X + 2.4, zf = -Z + 6.4, hx = 1.75, bmp = (x, z, x0, x1, z0, z1, e, g) => smooth(x0, x0 + e, x) * smooth(x1, x1 - e, x) * smooth(z0, z0 + e, z) * smooth(z1, z1 - g, z);
  pave(b, xr + 2.4, zf - .3, X - .1, Z - .1, KC2); joints(b, xr + 2.4, zf, X, Z, 4, 11, 0x8d8075); b.at(xr, 0, 3.35, 0, () => runway(b, 4.6, Z * 2 - 7.0, { col: KC, keys: [1], num: ['15', '15'], nk: 8, rub: 0x857a70, lamps: [0xffc070, 0xffc070] })); pave(b, -X + .1, zf - 3.4, xr + 2.4, zf + .2, KC, .05); paint(b, .12, Z * 2 - 8.2, xr + 2.75, 3.4, YEL);
  stands(b, def, { nose: 4.7, half: 3.1, len: 4.3, box: 'w', oil: 0x746a5f });
  /* the hill over both tunnels, wooded, cut away at the mouths */
  /* sheer beside the mouths, sloping off to the back and round its corners */
  const side = (x, z) => { const e = 1 + 2.2 * smooth(zf - 2.8, -Z + 1, z); return smooth(-X - .3, -X - .3 + e, x) * smooth(X - .05, X - .05 - e, x); };
  const mouth = x => Math.abs(x - xr - .2) < 2.4 || Math.abs(x - hx) < 3.75, hf = (x, z) => Math.min(x > 4.95 && z > zf - 2.9 ? 3.3 : mouth(x) ? 5.0 + Math.max(0, zf - 1 - z) * 1.6 : 9, (5.9 * smooth(zf + .1, zf - .8, z) * (.1 + .9 * smooth(-Z - .1, zf - 3.0, z)) * side(x, z) + .9 * bmp(x, z, -5, 6, -Z + .3, zf - .6, 2.2, 2.2)) * (.78 + .44 * vn(x * .5 + 5, z * .55 + 2)));
  hill(b, -X + .1, -Z + .1, X - .1, zf + .3, hf, { st: .44, rug: .4, cols: [0x7b7363, 0x77704a, 0x566636], cut: (x, z, h) => (mouth(x) && (z > zf - 1.32 || z > zf - 3.4 && h < 3.9)) || (x > 5.1 && z > zf - 2.2) });
  /* stone wall over each mouth holds the slope back */
  const headwall = w => { b.box(w, 1.7, .5, 0, 4.55, -.4, 0x8b8474, F0); b.box(w + .1, .16, .7, 0, 5.42, -.4, OCON, F0); };
  P(b, xr + .2, zf - .55, 0, () => { portal(b, 4.0, 2.9, 3.4, { col: OCON, cap: OCON2, jamb: .5, head: .9, t: .9, doors: 0 }); headwall(5.0); b.box(3.9, .6, .08, 0, 4.55, -.1, KRED, F0); b.box(3.6, .1, .1, 0, 4.55, -.08, TRIM, F0); });
  P(b, hx, zf - .5, 0, () => { portal(b, 6.4, 3.0, 2.8, { col: OCON, cap: OCON2, jamb: .8, head: .8, doors: 0 }); headwall(7.5); b.box(5.6, .6, .08, 0, 4.55, -.1, 't', { bevel: 0, surf: 'fabric' }); for (const s of [-1, 1]) b.box(1.1, 2.7, .22, s * 2.75, 1.35, -.62, 0x5c6348, { bevel: .02 }); b.at(1.5, .03, -1.3, .15, () => truck(b, { col: 0x56633c, L: 3.4, w: 1.05, nosed: 1, axles: [1.1, -1.05] })); });
  /* control post: plastered block with deep flat eaves and a long balcony, glass room under a tiled roof */
  const tx = 6.6, tz = zf - 1.25; P(b, tx, tz, 0, () => {
    b.box(2.5, 3.5, 2.4, 0, 1.75, 0, CREAM, F0); b.box(2.6, .4, 2.5, 0, .2, 0, OCON2, F0); for (const y of [1.05, 2.65]) for (const [r, L] of [[0, 2.5], [HP, 2.4], [-HP, 2.4]]) b.at(r ? Math.sign(r) * 1.25 : 0, y, r ? 0 : 1.2, r, () => { for (let i = 0; i < 3; i++) { b.box(.56, .8, .05, (i - 1) * .76, 0, .01, TRIM, F0); b.box(.44, .68, .05, (i - 1) * .76, 0, .03, (i + y * 3 | 0) % 3 ? GL : WARM, F0); } });
    b.box(2.9, .12, .7, 0, 1.92, 1.45, TRIM, F0); b.box(2.9, .34, .07, 0, 2.12, 1.78, CREAM, F0); b.box(3.0, .16, 3.0, 0, 3.55, .1, TRIM, { bevel: .02 }); b.box(2.7, .05, 2.6, 0, 3.66, .1, 't', F0); b.box(1.7, .3, 1.7, 0, 3.8, 0, TRIM, F0); b.box(1.6, .8, 1.6, 0, 4.3, 0, GL, F0); for (const s of [-1, 1]) for (const t of [-1, 0, 1]) { b.box(.1, .8, .1, s * .78, 4.3, t * .78, TRIM, F0); if (!t) b.box(.1, .8, .1, 0, 4.3, s * .78, TRIM, F0); }
  }); hi(b, tx, G + 4.7, tz, 0, () => hipRoof(b, 2.5, 2.5, .85, .2, TILE, { ridge: RIDGE, lift: .24, step: .3 }));
  /* old yagi search radar on the summit */
  const rx = -1.7, rz = -Z + 2.6, ry = G + Math.max(4.6, hf(rx, rz)) + .7; P(b, rx, rz, 0, () => b.cyl(.55, 3.2, 0, ry - G - 1.6, 0, OCON2, { seg: 8 })); b.part('radar', [rx, ry, rz]); hi(b, rx, ry, rz, 0, () => { b.cyl(.1, 1.0, 0, .5, 0, 'd', { seg: 6 }); b.box(.4, .3, .4, 0, .9, 0, 0x6f4a36); for (let j = 0; j < 2; j++) { b.box(2.6, .05, .05, 0, 1.15 + j * .55, .1, 'd'); for (let i = 0; i < 6; i++) { const x = -1.2 + i * .48; b.box(.04, .04, .7, x, 1.15 + j * .55, .4, 'm', F0); for (const z of [.25, .5, .72]) b.box(.03, .4, .03, x, 1.15 + j * .55, z, 'm', F0); } } b.box(.05, .7, .05, 0, 1.4, .1, 'd'); }); b.part('body');
  for (let i = 0; i < 30; i++) { const x = -7.2 + (i * 5 % 13) * 1.16 + (i % 3) * .2, z = -Z + .7 + (i * 7 % 11) * .4, y = hf(x, z); if (y > .9 && Math.hypot(x + 1.7, z - rz) > 1.1 && !(x > 5 && z > zf - 2.9)) pine(b, x, G + y - .2, z, 1.25 + (i * 11 % 7) * .11, i % 3 ? 0x37492c : 0x465a30); } boulder(b, 5.35, G, zf + .5, .26); boulder(b, -3.25, G, zf + .45, .22);
  /* blast deflectors behind the stands, one to each, then the small things */
  for (const [, z] of def.stands) P(b, X - .5, z, -HP, () => blast(b, 4.4, 1.0, OCON)); P(b, X - .4, (def.stands[1][1] + def.stands[2][1]) / 2, 0, () => horns(b, 3.8)); P(b, X - .4, (def.stands[0][1] + def.stands[1][1]) / 2, -HP, () => light(b, 4.0, 2)); P(b, X - .4, (def.stands[2][1] + def.stands[3][1]) / 2, 0, () => { drum(b, 0, 0, 0x6f4a36); }); P(b, -2.55, zf + .25, 0, () => flag(b, 4.6, 1.3)); sock(b, X - .5, Z - .75, 3.0, 0xff7a20, 'm'); deckhand(b, 6.4, G + .05, zf + .35, 0x6b5a34, 0x5a4a2a, { scale: .5, ry: .2 });
  b.meta.h = 7; b.meta.flat = true;
}
