/* Signature machines of the eastern generals, one each: drawn in real metres from photographs and published sizes, scaled once by
   the last line. Right is -X. */
import * as THREE from 'three';
import { HP, PI } from '../util.js';
import { CANVAS } from './common.js';
import { TANK, IFV, SPG } from './armor.js';
import { frame, tire, tiles, arch, jack, AMBER, TAU, PD, PDD, IRON, LENS, LAMP, S2, side, flash, flat, chunk, blk, bx, pipe, trk, lid, cup, eye, deck, vent, beam, tail, hook, whip, cable, barrel2, kord, cannon, auto, mouth, raise, pane, plate, skirt, onq, tub, grow, slats, rod } from './east_kit.js';
import { h72 } from './east_ru.js';
import { waves } from './east_cn.js';
import { HELI, PLANE, foil, fin, fus, lens, spl, rotor, tailRotor, prop, tyre } from './air.js';
import { hull, body, paint, panel, post, part, lift, seams, met, NZ2, GLASS } from './east_jets.js';
import { TRUCK, bar } from './wheeled.js';
import { ram } from './east_kr.js';

/* fuselage read off a side view: rows [station, half width, bottom, widest line, top, roundness] */
const side2 = (z0, R) => { const k = f => R.map(q => [q[0], f(q)]); return hull(z0, { round: 1, w: k(q => q[1]), l: k(q => q[3] - q[2]), c: k(q => q[3] - 1.55), u: k(q => q[4] - q[3]), e: k(q => q[5]) }); };
/* camouflage without the panel texture, for plates that are plain on the real thing */
const PLAIN = [0xffffff, 0, 1, .15, 0, .62, -1];
const WHITE = flat(0xc9cbc0, .5, .1);
const K = .79, KL = .7, KH = .6, RG = flat(0x5d6a4f, .5, .3), CG = flat(0x566138, .5, .35), BLK = flat(0x24282d, .5, .1), BONE = flat(0xd2cfc3, .55, .05);
/* armour modules round a low collar: outline lo at height y0, hi at y1, one piece for every stretch, a dark joint between */
const collar = (b, lo, hi, y0, y1, lip = .1, gap = .012) => {
  const m = (p, q, t) => [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t], f = .9;
  blk(b, [...lo.map(([x, z]) => [x * .955, y0, z * .955]), ...lo.map(([x, z]) => [x * .955, y0 + lip, z * .955]), ...hi.map(([x, z]) => [x * .97, y1 - .02, z * .97])], 'k', .01); { const n = lo.length - 1, h = hi.map(([x, z]) => [x * .98, z * .98]); blk(b, [...h.map(([x, z]) => [x, y1 - .06, z]), ...h.map(([x, z]) => [x, y1, z])], 'p', .012); blk(b, [[lo[n][0], y0, lo[n][1]], [lo[n][0], y0 + lip, lo[n][1]], [hi[n][0], y1, hi[n][1]], [hi[n][0], y1 - .1, hi[n][1] + .2], [lo[n][0], y0, lo[n][1] + .2]], 'p', .012); const [[x, z], [u, w]] = [lo[0], hi[0]]; blk(b, [[x + .02, y0, z - .05], [x + .02, y0 + lip, z - .05], [u + .02, y1 - .02, w - .01], [x + .02, y0, z - .5]], PD, .012); }
  S2(s => { for (let i = 0; i < lo.length - 1; i++) { const a = gap / Math.hypot(lo[i + 1][0] - lo[i][0], lo[i + 1][1] - lo[i][1]), P = [a, 1 - a].flatMap(t => { const p = m(lo[i], lo[i + 1], t), q = m(hi[i], hi[i + 1], t); return [[p[0], y0, p[1]], [p[0], y0 + lip, p[1]], [q[0], y1, q[1]], [p[0] * f, y0, p[1] * f], [q[0] * f, y1, q[1] * f]]; }); chunk(b, side(s, P), 'p', .015); } });
};

Object.assign(TANK, {
  /* BMPT: T-72 hull under full side skirts and bulged bow fenders, a fixed armoured collar where the turret was, and a low
     weapon station on it: twin 30 mm in the middle, a pair of Ataka tubes on each arm, tall round sight at the right rear */
  bmpt(b) {
    h72(b, { sk: 1, big: 1 });
    S2(s => {
      chunk(b, [1.05, 1.88].flatMap(x => side(s, [[x, 1.47, 2.34], [x, .94, 2.34], [x, 1.43, 2.8], [x, 1.26, 3.34], [x, 1.1, 3.54], [x, .92, 3.5]])), 'p', .075);
      for (const [y0, y1] of [[.83, 1.12], [1.135, 1.43]]) skirt(b, s, 1.73, y0, y1, -2.36, 2.3, 5, 'p', .065, .012); slats(b, [[s * 1.87, -2.4], [s * 1.87, -3.3], [s * 1.7, -3.74]], .62, 1.42, 9); for (const z of [-2.5, -3.2]) rod(b, [s * 1.6, 1.36, z], [s * 1.87, 1.36, z]); });
    waves(b, 1.735, [2.13, 1.28, .43, -.42, -1.27, -2.12], .815, .7, .55, -2.36, 2.3, .055);
    /* tail: power unit on the left corner, slats over the rest, two round fan covers, long box on the right fender */
    bx(b, 1.0, .72, .5, 1.12, 1.06, -3.62, 'p', .06); b.box(.42, .3, .03, 1.16, 1.12, -3.88, PDD, { bevel: 0 }); slats(b, [[.56, -3.84], [-.55, -3.84], [-1.7, -3.74]], .62, 1.42, 9); for (const x of [.4, -.55, -1.6]) rod(b, [x, 1.38, -3.3], [x, 1.38, -3.82]); for (const x of [.28, -.42]) b.lathe([[.001, 0], [.3, 0], [.31, .02], [.29, .045], [.001, .05]], x, 1.5, -3.58, 'p', { axis: 'y', seg: 16, crease: .5, rx: -.14 });
    bx(b, .6, .26, 1.5, -1.42, 1.56, -2.62, 'p', .03); slats(b, [[1.3, -1.15], [1.15, -1.75], [-1.0, -1.75]], 1.46, 1.84, 4); flash(b, .56, 1.3, -1.42, 1.69, -2.62);
    collar(b, [[.2, 1.72], [.98, 1.36], [1.42, .62], [1.47, -.38], [1.02, -1.12]], [[.2, 1.24], [.68, 1.04], [1.04, .48], [1.08, -.34], [.8, -.94]], 1.4, 1.9);
    S2(s => { lid(b, s * .76, 1.885, .5, .2); for (const k of [-.12, .12]) b.box(.13, .07, .05, s * .72 + k, 1.9, .8, 'g', { bevel: 0 }); });
    /* the station turns on its ring, the collar does not: a pod each side of the guns, held only by an arm at its back, ammunition
       boxes and sights in the open space below */
    const Y = 1.9, T = -.1; b.part('turret', [0, Y, T]); b.lathe([[.78, 0], [.78, .05], [.7, .07], [.66, .16], [.001, .16]], 0, Y, T, 'p', { axis: 'y', seg: 26, crease: .5 }); for (let i = 0; i < 12; i++) { const a = i * PI / 6 + .26; b.box(.16, .06, .03, Math.sin(a) * .685, Y + .11, T + Math.cos(a) * .685, 'g', { ry: a, bevel: 0 }); }
    S2(s => {
      chunk(b, side(s, [[.26, 2.04, -.5], [.56, 2.04, -.5], [.26, 2.04, -.82], [.56, 2.04, -.8], [.34, 2.5, -.62], [.74, 2.5, -.62], [.34, 2.5, -1.3], [.74, 2.5, -1.3], [.34, 2.7, -.7], [.66, 2.7, -.7], [.34, 2.7, -1.3], [.66, 2.7, -1.3]]), 'p', .03);
      /* pod: a square-ended box, hollow at the mouth */
      chunk(b, side(s, [[.6, 2.42, .42], [1.02, 2.42, .42], [.6, 2.77, .42], [1.02, 2.77, .42], [.6, 2.42, -1.12], [1.02, 2.42, -1.12], [.6, 2.52, -1.42], [1.02, 2.52, -1.42], [.6, 2.77, -1.42], [1.02, 2.77, -1.42]]), 'p', .012); b.box(.44, .04, .16, s * .81, 2.775, .46, 'p', { bevel: 0 }); b.box(.44, .03, .1, s * .81, 2.415, .43, 'p', { bevel: 0 }); for (const x of [.6, 1.02]) b.box(.03, .37, .12, s * x, 2.595, .45, 'p', { bevel: 0 }); for (const z of [-.3, -.9]) b.box(.02, .34, .025, s * 1.022, 2.6, z, 'k', { bevel: 0 });
      for (const [z, k] of [[.425, 1], [-1.425, -1]]) { b.box(.38, .3, .02, s * .81, 2.6, z, 'k', { bevel: 0 }); for (const x of [.717, .903]) { b.lathe([[.08, -.02], [.088, .0], [.088, .05], [.076, .05]], s * x, 2.6, z, k > 0 ? 'k' : PDD, { rx: k > 0 ? 0 : PI, seg: 14, crease: .5 }); b.lathe([[.001, 0], [.076, 0], [.076, .035], [.03, .045], [.001, .045]], s * x, 2.6, z, PD, { rx: k > 0 ? 0 : PI, seg: 14, crease: .5 }); } }
      bx(b, .34, .26, .66, s * .5, 2.2, -.16, PD, .025); b.box(.35, .02, .67, s * .5, 2.25, -.16, 'k', { bevel: 0 }); eye(b, s * .36, 2.2, .42, .3, .28, .34, { gl: LENS }); });
    blk(b, [[.36, 2.44, -1.05], [.36, 2.44, -1.28], [.36, 2.74, -1.05], [.36, 2.74, -1.3]], 'p', .02);
    /* panoramic sight: a fat drum straight on the right arm; mast and whip on the left one */
    b.lathe([[.215, 0], [.215, .2], [.205, .21], [.205, .5], [.18, .54], [.001, .55]], -.42, 2.69, -1.08, 'p', { axis: 'y', seg: 20, crease: .5 }); b.box(.24, .22, .06, -.42, 3.06, -.905, 'k', { bevel: 0 }); b.box(.19, .16, .07, -.42, 3.06, -.9, LENS, { bevel: 0 });
    bx(b, .28, .14, .36, .46, 2.76, -1.08, PD, .02); b.lathe([[.06, 0], [.06, .12], [.03, .16], [.03, .3], [.055, .34], [.055, .46], [.001, .5]], .46, 2.82, -1.08, 'd', { axis: 'y', seg: 10, crease: .5 }); whip(b, .62, 2.76, -1.28, 1.8);
    /* guns: flat wedge of a cradle, two long barrels well apart */
    const G = 2.5; b.part('barrel', [0, G, -.3], 'turret'); blk(b, [[.3, G - .14, -.95], [.3, G + .18, -.95], [.3, G - .16, .05], [.3, G + .16, .0], [.24, G - .07, .62], [.24, G + .06, .62]], 'p', .025); b.box(.3, .03, .7, 0, G + .175, -.5, PD, { bevel: 0 });
    for (const x of [-.16, .16]) { b.lathe([[.07, .5], [.07, .7], [.045, .74], [.045, 1.2], [.036, 1.24], [.036, 1.78], [.06, 1.79], [.06, 1.86], [.04, 1.87], [.04, 1.9], [.06, 1.91], [.06, 1.98], [.03, 1.99]], x, G, 0, IRON, { seg: 10, crease: .5 }); }
    b.meta.muzzle = [-.16, G, 2.0]; b.meta.muzzle2 = [.16, G, 2.0]; b.meta.recoil = .06; b.meta.mh = 3.3; grow(b, K);
  },
  /* ZTZ-99A: long hull that steps up to the engine deck, scalloped skirts, tall square turret with arrow-shaped add-on armour ahead of
     flat upright walls, five smoke tubes in the notch between them, laser dazzler on a post at the left rear of the roof */
  ztz99a(b) {
    const zs = [2.14, 1.28, .43, -.43, -1.28, -2.16];
    trk(b, 2.82, 6.6, 1.0, 6, .6, { r: .36, sk: 1, zs });
    tub(b, { w: 1.69, wi: 1.0, y0: .47, y1: 1.42, fy: 1.16, zb: -3.35, zg: 2.9, zn: 3.12, yn: .8, zf: 2.7 });
    /* bow: deck lip, tile wedge hung below it, tow gear and the folded digging strip between the tracks */
    blk(b, [[1.0, 1.43, 2.6], [1.0, 1.43, 2.96], [1.0, 1.34, 2.99], [1.0, 1.34, 2.6]], 'p', .015); b.box(1.9, .16, .03, 0, 1.26, 2.97, 'k', { bevel: 0 }); blk(b, [[.76, 1.28, 2.94], [.62, 1.08, 3.42], [.76, 1.2, 2.92], [.6, .97, 3.1], [.62, 1.02, 3.42]], PLAIN, .012);
    { const Q = [[-.62, 1.08, 3.42], [.62, 1.08, 3.42], [.76, 1.28, 2.94], [-.76, 1.28, 2.94]]; for (let i = 1; i < 6; i++) pane(b, onq(Q, i / 6 - .003, i / 6 + .003, .03, .97), .007, 'k', [0, 1, 1]); pane(b, onq(Q, .01, .99, .495, .505), .007, 'k', [0, 1, 1]); }
    for (const x of [-.63, -.21, .21, .63]) { bx(b, .34, .13, .1, x, .9, 3.14, PD, .015); b.box(.12, .07, .08, x, .52, 3.06, 'd', { bevel: 0 }); } blk(b, [[1.02, .75, 3.2], [1.02, .56, 3.14], [1.02, .73, 3.05], [1.02, .56, 3.04]], 'p', .015);
    /* raised engine deck behind the turret ring, its sides running forward as a falling shoulder line */
    blk(b, [[1.7, 1.38, 1.9], [1.7, 1.4, 1.9], [1.7, 1.38, -3.5], [1.7, 1.2, -3.4], [1.68, 1.54, -.4], [1.66, 1.66, -1.9], [1.66, 1.66, -3.42]].map(p => p[2] > -1.2 && p[1] > 1.45 ? [p[0], 1.46, p[2]] : p), 'p', .03);
    S2(s => {
      { const g = [[2.3, 1.43], [2.8, 1.43], [3.15, 1.37], [3.38, 1.25], [3.5, 1.12]]; for (let i = 0; i < 4; i++) { const [p, q] = [g[i], g[i + 1]]; chunk(b, [1.05, 1.73].flatMap(x => side(s, [[x, p[1], p[0]], [x, q[1], q[0]], [x, p[1] - .07, p[0] - .03], [x, q[1] - .05, q[0] - .06]])), 'p', .006); if (i) for (const x of [1.22, 1.39, 1.56]) rod(b, [s * x, p[1] + .006, p[0]], [s * x, q[1] + .006, q[0]], .02, .025, PDD); } }
      chunk(b, [1.05, 1.74].flatMap(x => side(s, [[x, 1.13, 3.49], [x, 1.12, 3.53], [x, .9, 3.6], [x, .9, 3.57]])), PLAIN, .008); bx(b, .24, .2, .16, s * .86, 1.24, 3.02, 'd', .02); b.box(.18, .14, .03, s * .86, 1.25, 3.11, LAMP, { bevel: 0 }); hook(b, s * .86, .9, 3.14); tail(b, s * 1.45, 1.34, -3.52); vent(b, s * 1.68, 1.5, -2.75, .22, .7, s, 4);
      for (let i = 0; i < 6; i++) { const z = 2.14 - i * .86; if (i < 5) b.box(.02, .1, .1, s * 1.755, .8, z - .43, 'k', { bevel: 0 }); b.box(.02, .76, .018, s * 1.752, .95, z, 'k', { bevel: 0 }); }
      barrel2(b, s * .62, 1.66, -3.88, .31, 1.12, PD); for (const x of [.3, .94]) b.box(.05, .5, .4, s * x, 1.38, -3.6, 'd', { bevel: 0 });
      chunk(b, [1.7, 1.755].flatMap(x => side(s, [[x, 1.36, 2.28], [x, 1.36, 3.05], [x, 1.24, 3.0], [x, .48, 2.42], [x, .53, 2.28]])), 'p', .012); });
    waves(b, 1.7, zs, 1.36, .56, .46, -3.1, 2.28);
    b.box(2.0, .5, .03, 0, 1.38, -3.44, 'k', { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(1.96, .035, .05, 0, 1.18 + i * .08, -3.46, PD, { rx: .5, bevel: 0 }); deck(b, 2.2, .7, 0, 1.665, -3.0, 6); lid(b, 0, 1.42, 2.1, .25); for (const k of [-.18, 0, .18]) b.box(.14, .08, .06, k, 1.46, 2.4, 'g', { bevel: 0 });
    const Y = 1.44, T = .05; b.part('turret', [0, Y, T]); b.lathe([[1.12, 0], [1.12, .1]], 0, Y - .02, T, 'k', { axis: 'y', seg: 24 });
    blk(b, [[.34, Y + .06, 1.2], [1.1, Y + .06, .8], [1.12, Y + .06, -1.1], [.9, Y + .26, -2.1], [.34, Y + .94, 1.0], [1.1, Y + .94, .5], [1.12, Y + .94, -2.2], [1.12, Y + .34, -1.2]], 'p', .03);
    S2(s => {
      /* add-on armour: upright front plate swept back from the gun, tiles sloping up to the roof, upright flank with the notch for the smoke tubes behind it */
      const A = [.34, Y + .57, 1.78], B = [1.3, Y + .57, 1.33], C = [.34, Y + .96, 1.1], D = [1.285, Y + .96, .65], E = [1.4, Y + .17, .38], G = [1.295, Y + .96, .38], A0 = [.34, Y + .15, 1.74], B0 = [1.36, Y + .15, 1.28];
      chunk(b, side(s, [A, B, C, D, E, G, A0, B0, [.34, Y + .15, .4], [.34, Y + .96, .38]]), PLAIN, .014);
      const Q = side(s, [A, B, D, C]), P = side(s, [A0, B0, B, A]); for (const k of [.2, .4, .6, .8]) pane(b, onq(Q, k - .003, k + .003, .04, .96), .007, 'k', [0, 1, 1]); for (const k of [.34, .67]) pane(b, onq(Q, .02, .98, k - .005, k + .005), .007, 'k', [0, 1, 1]); for (const k of [.3, .62]) pane(b, onq(P, k - .003, k + .003, .04, .96), .007, 'k', [0, 0, 1]); pane(b, onq(P, .02, .98, .3, .312), .007, 'k', [0, 0, 1]);
      for (let i = 0; i < 5; i++) { const e = { rx: 1.2, ry: s * .8, seg: 10 }, x = s * (1.24 + (i % 2) * .13), y = Y + .34 + (i >> 1) * .2, z = .26 - (i % 2) * .17; b.cyl(.062, .32, x, y, z, 'd', e); b.cyl(.05, .33, x, y, z, 'k', e); }
      /* flat upright wall boxes running back past the bustle */
      chunk(b, side(s, [[1.12, Y + .28, -.1], [1.5, Y + .28, -.1], [1.12, Y + .96, -.1], [1.49, Y + .96, -.1], [1.12, Y + .28, -2.62], [1.5, Y + .28, -2.62], [1.12, Y + .96, -2.62], [1.49, Y + .96, -2.62]]), PLAIN, .014);
      const W = side(s, [[1.5, Y + .28, -.1], [1.5, Y + .28, -2.62], [1.49, Y + .96, -2.62], [1.49, Y + .96, -.1]]); for (const k of [.35, .7]) pane(b, onq(W, k - .002, k + .002, .02, .98), .008, 'k', [s, 0, 0]); pane(b, onq(W, .01, .99, .49, .5), .008, 'k', [s, 0, 0]); for (const k of [.12, .24, .47, .58, .82, .94]) b.box(.02, .05, .03, s * 1.505, Y + .91, -.1 - 2.52 * k, 'k', { bevel: 0 });
      b.box(.3, .6, .02, s * 1.31, Y + .62, -2.63, PD, { bevel: 0 }); whip(b, s * .62, Y + .94, -2.0, 2.3); });
    /* rack across the back between the walls, with rolled covers in it */
    b.box(2.24, .03, .5, 0, Y + .32, -2.38, 'd', { bevel: 0 }); slats(b, [[-1.12, -2.63], [1.12, -2.63]], Y + .34, Y + .94, 5); for (const x of [-.75, 0, .75]) b.box(.04, .6, .04, x, Y + .64, -2.64, 'd', { bevel: 0 }); for (const [x, y, r, L] of [[-.45, .5, .16, 1.15], [.6, .49, .15, .9], [-.1, .77, .13, 1.3]]) b.cyl(r, L, x, Y + y, -2.4, 0x4c4a38, { rz: HP, seg: 9 }); flash(b, 1.7, .8, 0, Y + .94, -1.7);
    /* commander's hatch and gun, his sight standing on a drum ahead of it, gunner's sight box, camera over the mantlet */
    cup(b, -.48, Y + .92, -.42, .36, .15); kord(b, -.48, Y + 1.38, -.2, 1.4, { box: PD }); lid(b, .52, Y + .94, -.35, .28); b.lathe([[.19, 0], [.19, .05], [.15, .08], [.15, .24], [.001, .24]], -.52, Y + .94, .36, 'd', { axis: 'y', seg: 14, crease: .5 }); eye(b, -.52, Y + 1.27, .36, .34, .3, .36, { gl: LENS });
    eye(b, .52, Y + 1.04, .72, .5, .26, .52, { gl: LENS }); eye(b, -.02, Y + .84, 1.5, .24, .26, .3, { gl: LENS });
    b.lathe([[.2, 0], [.2, .08], [.13, .1], [.13, .24], [.001, .24]], .62, Y + .94, -1.32, 'd', { axis: 'y', seg: 14, crease: .5 }); bx(b, .4, .34, .36, .62, Y + 1.34, -1.32, 'p', .035); for (const [x, r] of [[.53, .075], [.72, .05]]) { b.cyl(r * 1.2, .04, x, Y + 1.35, -1.13, 'd', { rx: HP, seg: 12 }); b.cyl(r, .05, x, Y + 1.35, -1.125, LENS, { rx: HP, seg: 12 }); }
    b.cyl(.05, .5, .1, Y + 1.17, -1.35, 'd', { seg: 8 }); b.cyl(.07, .16, .1, Y + 1.5, -1.35, 'd', { seg: 8 }); S2(s => { bx(b, .15, .14, .16, s * 1.0, Y + 1.01, s > 0 ? -2.2 : -1.6, 'd', .02); b.box(.09, .07, .03, s * 1.0, Y + 1.02, (s > 0 ? -2.2 : -1.6) + .085, LENS, { bevel: 0 }); });
    cannon(b, .09, 5.45, Y + .47, 1.5, { m: [.5, .5, .55], sl: [[.15, .29], [.31, .45], [.6, .77], [.79, .96]], ev: [.47, .59], col: CG, mc: PD }); b.meta.mh = 3.1; grow(b, K);
  },
});
Object.assign(SPG, {
  /* 2S4 Tyulpan on the march: the 240 mm mortar lies forward along the hull roof with its muzzle over the commander's cupola, the
     base plate stands folded up behind the tail like a ribbed dish, dozer blade across the bow */
  tyulpan(b) {
    const zs = [2.77, 1.6, .47, -.66, -1.77, -2.72];
    trk(b, 2.74, 7.86, 1.21, 6, .48, { r: .36, fd: 1, zs }); S2(s => { for (const z of [2.2, .95, -.4, -1.75]) b.cyl(.11, .4, s * 1.37, 1.02, z, PD, { rz: HP, seg: 10 }); });
    blk(b, [[1.06, .46, 3.0], [1.06, .46, -3.2], [1.08, 1.24, 3.55], [1.08, 1.24, -3.7], [1.06, .8, 3.6], [1.06, .8, -3.7]], PD, .04);
    blk(b, [[1.62, 1.22, 3.1], [1.62, 1.22, -3.72], [1.62, 1.3, 3.05], [1.62, 1.3, -3.72]], 'p', .015);
    blk(b, [[1.42, 1.28, 1.95], [1.42, 1.28, -3.6], [1.37, 1.95, 1.3], [1.37, 1.95, -3.3], [1.42, 1.6, 1.62]], 'p', .035); blk(b, [[1.4, 1.27, 3.0], [1.16, 1.27, 3.5], [1.16, 1.34, 3.5], [1.38, 1.62, 1.9], [1.38, 1.76, 1.35], [1.4, 1.27, 1.4]], 'p', .035);
    /* bow: folded blade with ribs, curved fenders over the sprockets */
    { const p = [[3.52, 1.36], [3.74, 1.2], [3.84, .98], [3.8, .76], [3.62, .56]]; for (let i = 0; i < 4; i++) { const [a, c] = [p[i], p[i + 1]]; blk(b, [[1.06, a[1], a[0]], [1.06, c[1], c[0]], [1.06, a[1] - .03, a[0] - .16], [1.06, c[1] + (i > 2 ? .06 : 0), c[0] - .16]], 'p', .006); for (const x of [-1.03, -.7, -.35, 0, .35, .7, 1.03]) rod(b, [x, a[1], a[0]], [x, c[1], c[0]], .05, .045, PD); } }
    S2(s => {
      const p = [[3.0, 1.31], [3.6, 1.35], [3.88, 1.23], [4.03, .95]]; for (let i = 0; i < 3; i++) { const [a, c] = [p[i], p[i + 1]]; chunk(b, [1.08, 1.63].flatMap(x => side(s, [[x, a[1], a[0]], [x, c[1], c[0]], [x, a[1] - .05, a[0] - .02], [x, c[1] - .02, c[0] - .05]])), 'p', .008); }
      const q = [[-3.6, 1.35], [-3.88, 1.23], [-4.02, .98]]; for (let i = 0; i < 2; i++) { const [a, c] = [q[i], q[i + 1]]; chunk(b, [1.08, 1.63].flatMap(x => side(s, [[x, a[1], a[0]], [x, c[1], c[0]], [x, a[1] - .05, a[0] + .02], [x, c[1] - .02, c[0] + .05]])), 'p', .008); }
      beam(b, s * 1.24, 1.44, 3.3, .1); hook(b, s * .8, .72, 3.62); tail(b, s * 1.3, 1.42, -3.68);
      /* side lockers and their catches */
      const Q = side(s, [[1.425, 1.3, 1.7], [1.425, 1.3, -3.5], [1.375, 1.93, -3.4], [1.375, 1.93, 1.3]]); for (const [u, v] of [[.02, .19], [.22, .42], [.45, .66], [.69, .96]]) pane(b, onq(Q, u, v, .12, .86), .014, 'p', [s, .1, 0]); for (let i = 0; i < 9; i++) b.box(.05, .06, .06, s * 1.42, 1.78, 1.0 - i * .52, 'd', { bevel: 0 }); });
    vent(b, -1.43, 1.55, 1.42, .3, .5, -1, 5); deck(b, 1.0, .9, -.62, 1.53, 2.45, 7, { rx: .173 }); lid(b, .72, 1.585, 2.1, .28, 'p', { rx: .173 }); for (const k of [-.19, 0, .19]) b.box(.15, .09, .06, .72 + k, 1.555, 2.5, 'g', { bevel: 0 });
    bx(b, .62, .24, 1.7, -1.0, 2.05, .3, 'p', .03); bx(b, .6, .2, 1.5, -1.0, 2.03, -1.6, PD, .03); lid(b, .95, 1.95, -.75, .27); lid(b, .95, 1.95, -1.6, .27); flash(b, .72, 1.1, .95, 1.945, -2.65); cable(b, [[1.3, 2.0, .1], [1.34, 2.0, -1.2], [1.28, 2.0, -2.6]], .025);
    /* commander's cupola, front left */
    chunk(b, [[.36, 1.94, 1.4], [1.2, 1.94, 1.4], [.36, 1.94, .2], [1.2, 1.94, .2], [.44, 2.26, 1.12], [1.1, 2.26, 1.12], [.44, 2.26, .3], [1.1, 2.26, .3]], 'p', .035); cup(b, .77, 2.25, .68, .31, .12); kord(b, .77, 2.62, .85, 1.05, { box: PD });
    /* cradle, balancing cylinders, tail frame */
    const H = 2.5; b.box(.1, .5, .1, 0, 2.16, 0, 'd', { bevel: 0 }); S2(s => { rod(b, [s * .42, 1.95, .35], [s * .14, 2.36, .75], .05, .05, 'd'); pipe(b, s * .3, 2.22, -3.0, -.7, .085, PD); chunk(b, side(s, [[.22, 1.5, -3.4], [.42, 1.5, -3.4], [.22, 1.5, -3.75], [.42, 1.5, -3.75], [.22, 2.85, -3.3], [.42, 2.85, -3.3], [.22, 2.6, -4.0], [.42, 2.6, -4.0], [.22, 2.4, -2.95], [.42, 2.4, -2.95]]), PD, .03); rod(b, [s * .52, 1.5, -3.55], [s * .7, 2.7, -3.75], .12, .12, 'd'); rod(b, [s * .52, 2.95, -3.52], [s * .34, 2.86, -2.05], .09, .09, PD); }); bx(b, .84, .16, .22, 0, 2.86, -2.1, PD, .02); bx(b, .3, .26, .5, .52, 2.35, -2.5, PD, .03); b.lathe([[.001, -.5], [.1, -.5], [.1, .5], [.001, .5]], 0, 2.92, -2.9, 'd', { axis: 'x', seg: 10, crease: .5 });
    { const c = [0, 2.52, -3.98], U = [.87, .5], N = [.5, -.87], P = (x, v, w) => [x, c[1] + v * U[0] + w * N[0], c[2] + v * U[1] + w * N[1]], R = [[.58, .95], [1.02, .55], [1.14, .1], [1.12, -.35], [.8, -.93]], O = [...R, ...R.slice().reverse().map(([x, v]) => [-x, v])]; chunk(b, O.flatMap(([x, v]) => [P(x, v, 0), P(x, v, .06), P(x * .42, v * .42, .15), P(x * .5, v * .5, -.12)]), 'p', .015); for (const [x, v] of [...O, [0, .95], [0, -.93]]) { rod(b, P(x * .12, v * .12, .18), P(x * .42, v * .42, .165), .05, .05, PD); rod(b, P(x * .42, v * .42, .165), P(x * .98, v * .98, .07), .05, .05, PD); } b.lathe([[.15, -.04], [.15, .05], [.1, .08], [.001, .08]], ...P(0, 0, .15), PD, { rx: PI + .52, seg: 12, crease: .5 }); }
    b.part('barrel', [0, H, -2.6], 'body'); b.lathe([[.001, -3.5], [.21, -3.5], [.23, -3.45], [.23, -2.75], [.2, -2.7], [.2, -1.75], [.168, -1.68], [.168, 2.06], [.19, 2.08], [.19, 2.2], [.125, 2.2], [.12, 1.7], [.001, 1.7]], 0, H, 0, RG, { seg: 20, crease: .5 }); b.cyl(.12, .02, 0, H, 1.72, 'k', { rx: HP, seg: 14 }); for (const z of [-2.2, -1.2, .72]) b.lathe([[.2, z - .05], [.215, z - .05], [.215, z + .05], [.2, z + .05]], 0, H, 0, 'd', { seg: 16, crease: .5 });
    b.meta.muzzle = [0, H, 2.2]; b.meta.recoil = .2; b.meta.mh = 3.4; grow(b, K);
  },
});
Object.assign(IFV, {
  /* BMD-4M: low airborne hull with a boat bow between the tracks, five small wheels, sponsons starting behind the driver, and the
     BMP-3's 100 mm and 30 mm pair in a flat-sided turret almost as wide as the hull */
  bmd4m(b) {
    trk(b, 2.73, 5.5, .91, 5, .38, { r: .27, zs: [1.73, .98, .13, -.72, -1.48] }); S2(s => { for (const z of [1.4, .5, -.35, -1.2]) b.cyl(.08, .3, s * 1.36, .74, z, PD, { rz: HP, seg: 8 }); });
    blk(b, [[1.1, 1.12, 3.28], [1.1, 1.05, 3.28], [.98, .42, 2.45], [1.08, .42, -2.45], [1.1, .8, -2.76], [1.12, 1.4, -2.8], [1.12, 1.5, 1.3]], 'p', .03);
    blk(b, [[1.5, 1.0, 1.2], [1.5, 1.0, -2.8], [1.5, 1.3, 1.32], [1.5, 1.3, -2.8], [1.42, 1.52, .98], [1.42, 1.52, -2.72], [1.13, 1.0, 1.78], [1.13, 1.44, 1.9], [1.13, 1.52, 1.3]], 'p', .035);
    const f = z => 1.52 - (z - 1.3) * .202, rx = .2;
    b.box(2.1, .03, .05, 0, f(3.18), 3.18, PD, { bevel: 0 }); b.box(1.9, .025, .02, 0, f(2.55) + .012, 2.55, 'k', { rx, bevel: 0 }); lid(b, 0, f(1.75), 1.75, .29, 'p', { rx }); for (const k of [-.2, 0, .2]) b.box(.15, .09, .06, k, f(2.14) + .04, 2.14, 'g', { rx, bevel: 0 });
    S2(s => {
      lid(b, s * .78, f(1.55), 1.55, .22, 'p', { rx }); beam(b, s * .92, f(2.2) + .1, 2.3, .09); beam(b, s * 1.3, 1.36, 1.42, .11); hook(b, s * .62, .72, 2.74);
      const Q = side(s, [[1.505, 1.04, 1.1], [1.505, 1.04, -2.7], [1.505, 1.29, -2.7], [1.505, 1.29, 1.1]]); for (const [u, v] of [[.03, .25], [.29, .52], [.56, .78]]) pane(b, onq(Q, u, v, .14, .86), .012, 'p', [s, 0, 0]); pane(b, onq(Q, .81, .98, .08, .92), .02, 'k', [s, 0, 0]); for (let i = 0; i < 3; i++) b.box(.04, .03, .62, s * 1.52, 1.1 + i * .065, -2.3, PD, { bevel: 0 }); rod(b, [s * 1.53, 1.12, .9], [s * 1.53, 1.12, -.6], .03, .03, 'd');
      chunk(b, [1.14, 1.55].flatMap(x => side(s, [[x, 1.0, -2.72], [x, 1.0, -2.9], [x, .84, -3.04], [x, .6, -3.02], [x, .62, -2.95], [x, .82, -2.94]])), 'p', .012); b.cyl(.21, .14, s * .5, .72, -2.8, 'd', { rx: HP, seg: 14 }); b.cyl(.16, .15, s * .5, .72, -2.81, 'k', { rx: HP, seg: 12 }); tail(b, s * 1.3, 1.2, -2.82, .14); b.box(.02, .5, .03, s * .62, 1.24, -2.82, 'k', { bevel: 0 }); });
    b.box(1.2, .44, .03, 0, 1.26, -2.81, PD, { bevel: 0 }); deck(b, 2.0, .7, 0, 1.53, -2.2, 7); deck(b, .8, .5, -.7, 1.53, -1.5, 5); flash(b, 1.0, .5, .72, 1.52, -1.5);
    const Y = 1.52, T = 0; b.part('turret', [0, Y, T]); b.lathe([[1.0, 0], [1.0, .06]], 0, Y - .01, T, 'k', { axis: 'y', seg: 24 });
    collar(b, [[.3, 1.12], [.92, .66], [1.1, .02], [1.04, -.62], [.62, -1.08]], [[.3, .74], [.72, .44], [.86, .0], [.82, -.55], [.5, -.92]], Y + .04, Y + .52, .1, .006);
    S2(s => { for (const [x, z] of [[.55, .99], [.68, .89], [.81, .79]]) { const e = { axis: 'y', rx: .32, rz: -s * .12, seg: 10, crease: .5 }; b.lathe([[.001, 0], [.06, 0], [.06, .34], [.066, .35], [.066, .4], [.048, .4], [.046, .34], [.001, .34]], s * x, Y + .1, z, PD, e); b.lathe([[.001, .345], [.046, .345], [.046, .36], [.001, .36]], s * x, Y + .1, z, 'k', e); } whip(b, s * .55, Y + .5, -.8, 2.0); });
    eye(b, -.5, Y + .72, -.2, .4, .4, .42, { gl: LENS }); lid(b, .46, Y + .51, -.36, .27); eye(b, .5, Y + .68, .22, .42, .32, .42, { gl: LENS }); b.cyl(.1, .1, .8, Y + .68, .3, 'd', { rx: HP, seg: 12 }); b.cyl(.088, .02, .8, Y + .68, .355, LAMP, { rx: HP, seg: 12 }); b.cyl(.05, .3, -.05, Y + .66, -.55, 'd', { seg: 8 });
    const G = Y + .28; b.part('barrel', [0, G, .6], 'turret'); blk(b, [[.32, G - .18, .6], [.32, G + .16, .6], [.2, G - .11, 1.18], [.2, G + .12, 1.18]], CANVAS, .04);
    b.lathe([[.11, .95], [.11, 1.35], [.076, 1.4], [.076, 3.2], [.086, 3.21], [.086, 3.34], [.055, 3.35], [.05, 3.2]], .04, G, 0, RG, { seg: 14, crease: .5 }); auto(b, -.15, G, 1.0, 2.25, .03, IRON); b.box(.28, .11, .1, -.05, G, 2.85, 'd', { bevel: 0 }); auto(b, .19, G - .02, 1.0, .42, .018);
    b.meta.muzzle = [.04, G, 3.35]; b.meta.muzzle2 = [-.15, G, 3.25]; b.meta.recoil = .12; b.meta.mh = 2.6; grow(b, K);
  },
});
Object.assign(TRUCK, {
  /* Hwasong-17 on its eleven-axle transporter, 29 m overall: the missile lies on a cradle between raised side walls, its white
     warhead shroud reaching out between two half-cabs, the launch table folded upright behind the last axle */
  hwasong17(b) {
    const zs = [10.3, 8.4, 6.4, 4.1, 1.9, -.1, -1.9, -3.8, -6.4, -8.4, -10.3], R = .76, A = 3.98; frame(b, -11.5, 11.5, zs, 1.34, R, .5);
    blk(b, [[1.64, 1.68, 11.5], [1.64, 1.68, -11.4], [1.64, 1.96, 11.5], [1.64, 1.96, -11.4]], 'p', .02); b.box(2.7, .06, 22.6, 0, 1.99, 0, 'k', { bevel: 0 });
    const P = [[-11.3, 2.62], [-6.9, 3.66], [-1.5, 3.66], [.4, 3.2], [11.45, 3.2]];
    S2(s => {
      for (let i = 0; i < 4; i++) { const [a, ya] = P[i], [c, yc] = P[i + 1]; chunk(b, [1.36, 1.64].flatMap(x => side(s, [[x, 1.94, a], [x, 1.94, c], [x, ya, a], [x, yc, c]])), 'p', .012); }
      for (const z of [-10.0, -8.5, -7.1, -5.15, -2.9]) { b.cyl(.27, .03, s * 1.645, 2.7, z, PD, { rz: HP, seg: 14 }); b.cyl(.21, .05, s * 1.645, 2.7, z, 'k', { rz: HP, seg: 14 }); }
      for (const z of [2.8, 4.4, 6.2, 7.7, 10.2]) b.box(.02, 1.16, .03, s * 1.645, 2.58, z, 'k', { bevel: 0 }); for (const [z, d] of [[1.6, 1.8], [3.6, 1.2], [6.9, 1.1], [9.0, 2.0]]) { b.box(.025, .86, d, s * 1.645, 2.6, z, PD, { bevel: 0 }); b.box(.04, .06, .2, s * 1.66, 2.62, z, 'd', { bevel: 0 }); } vent(b, s * 1.65, 2.6, 5.3, .7, 1.0, s, 6); vent(b, s * 1.65, 2.5, 10.85, .8, .8, s, 6);
      ram(b, [s * 1.76, 2.05, -4.7], [s * 1.76, 3.45, -1.7], .19, PD, .7); bx(b, .3, 1.6, 1.3, s * 1.66, 2.84, -1.25, 'p', .03); for (const z of zs) b.box(.3, .05, 1.1, s * 1.42, 1.65, z, 'k', { bevel: 0 });
      for (const [z0, z1] of [[-9.6, -7.2], [-3.1, -2.6], [2.6, 3.4]]) bx(b, .5, .5, z1 - z0 > 1 ? .5 : z1 - z0, s * 1.3, 1.36, (z0 + z1) / 2, PD, .02); jack(b, s * 1.4, .5, 1.7, -2.85, 'd'); jack(b, s * 1.4, .5, 1.7, 5.25, 'd'); tail(b, s * 1.3, 1.5, -11.5, .2);
      /* half-cab: flat screen, two door windows, the inner corner cut away for the missile */
      const I = .66; chunk(b, side(s, [[I, 1.14, 13.95], [1.64, 1.14, 13.95], [I, 1.6, 14.36], [1.64, 1.6, 14.36], [I, 2.1, 14.4], [1.64, 2.1, 14.4], [I, 2.98, 14.18], [.86, 3.28, 14.08], [1.6, 3.28, 14.08], [I, 1.14, 11.7], [1.64, 1.14, 11.7], [I, 2.98, 11.7], [.86, 3.28, 11.7], [1.6, 3.28, 11.7]]), 'p', .04);
      const F = side(s, [[I, 2.1, 14.4], [1.64, 2.1, 14.4], [1.6, 3.28, 14.08], [I, 3.28, 14.08]]); pane(b, onq(F, .1, .92, .14, .8), .025, 'g', [0, .2, 1]); rod(b, onq(F, .3, .3, .2, .2)[0].map((v, i) => v + (i > 1 ? .04 : 0)), onq(F, .66, .66, .34, .34)[0].map((v, i) => v + (i > 1 ? .04 : 0)), .02, .02, 'k');
      const Q = side(s, [[1.64, 2.1, 14.36], [1.64, 2.1, 11.72], [1.6, 3.26, 11.72], [1.6, 3.26, 14.06]]); for (const [u, w] of [[.1, .32], [.44, .62]]) pane(b, onq(Q, u, w, .34, .8), .022, 'g', [s, .1, 0]); for (const u of [.04, .37, .7]) pane(b, onq([[s * 1.64, 1.2, 14.0], [s * 1.64, 1.2, 11.7], [s * 1.62, 3.2, 11.7], [s * 1.62, 3.2, 14.0]], u, u + .006, .02, .98), .01, 'k', [s, 0, 0]); b.box(.03, .05, .18, s * 1.655, 2.3, 13.0, 'd', { bevel: 0 }); b.box(.12, .05, .6, s * 1.6, 1.08, 12.9, 'd', { bevel: 0 });
      chunk(b, side(s, [[.7, 1.0, 14.1], [1.64, 1.0, 14.1], [.7, 1.38, 14.1], [1.64, 1.38, 14.1], [.7, 1.0, 14.44], [1.64, 1.0, 14.44], [.7, 1.38, 14.5], [1.64, 1.38, 14.5]]), PD, .03); for (const [x, c] of [[1.0, LAMP], [1.24, LAMP], [1.48, AMBER]]) { b.box(.19, .16, .03, s * x, 1.2, 14.475, 'k', { bevel: 0 }); b.cyl(.065, .03, s * x, 1.2, 14.49, c, { rx: HP, seg: 10 }); }
      b.box(.05, .05, .3, s * 1.68, 3.0, 14.24, 'd', { bevel: 0 }); bx(b, .2, .56, .08, s * 1.78, 2.72, 14.36, 'k', .02); bx(b, .62, .025, 1.7, s * 1.22, 3.285, 12.95, 't', .008);
      /* folded launch table: posts, beams, stays */
      rod(b, [s * 1.3, 2.25, -14.2], [s * 1.3, 5.45, -14.2], .16, .16, 'p'); rod(b, [s * 1.3, 5.38, -14.42], [s * 1.3, 5.38, -11.05], .15, .15, 'p'); rod(b, [s * 1.3, 2.32, -14.42], [s * 1.3, 2.32, -11.4], .15, .15, 'p'); rod(b, [s * 1.42, 5.2, -13.0], [s * 1.5, 3.3, -8.9], .13, .13, PD); rod(b, [s * 1.3, 4.6, -14.15], [s * 1.3, 2.4, -12.0], .1, .1, 'p'); b.cyl(.2, .1, s * 1.3, 5.38, -14.46, 'd', { rx: HP, seg: 12 }); b.cyl(.2, .1, s * 1.3, 2.32, -14.46, 'd', { rx: HP, seg: 12 });
      chunk(b, side(s, [[.9, 2.3, -13.0], [1.4, 2.3, -13.0], [.9, 2.4, -11.4], [1.4, 2.4, -11.4], [.9, 1.3, -11.6], [1.4, 1.3, -11.6], [.9, 1.3, -11.3], [1.4, 1.3, -11.3]]), 'p', .03); });
    blk(b, [[.6, 1.14, 13.9], [.6, 1.14, 11.7], [.6, 2.3, 13.95], [.6, 2.7, 11.7]], PD, .03); b.box(1.0, .7, .04, 0, 1.75, 13.95, 'k', { bevel: 0 }); for (let i = 0; i < 5; i++) b.box(1.0, .04, .06, 0, 1.48 + i * .135, 13.965, PD, { bevel: 0 }); blk(b, [[.7, 1.0, 14.1], [.7, 1.3, 14.1], [.7, 1.0, 14.38], [.7, 1.3, 14.42]], PD, .02);
    /* blast deflector and its two pale bands, upright behind the tail ring */
    blk(b, [[1.18, 2.6, -14.0], [1.18, 5.2, -14.0], [1.18, 2.6, -13.72], [1.18, 5.2, -13.72], [.9, 2.8, -12.15], [.9, 5.0, -12.15]], BLK, .03); for (const y of [3.35, 4.45]) blk(b, [[1.0, y - .13, -14.03], [1.0, y + .13, -14.03], [1.0, y - .13, -13.99], [1.0, y + .13, -13.99]], BONE, .005); for (const y of [5.38, 2.32]) b.box(2.5, .15, .15, 0, y, -14.2, 'p', { bevel: 0 });
    b.lathe([[1.0, -11.55], [1.34, -11.5], [1.36, -11.45], [1.36, -11.05], [1.0, -11.0]], 0, A, 0, 'p', { seg: 28, crease: .5 }); blk(b, [[1.3, 2.4, -11.5], [1.3, 2.4, -11.05], [1.2, 3.3, -11.5], [1.2, 3.3, -11.05]], 'p', .02);
    b.part('barrel', [0, 2.3, -11.6], 'body'); const rn = 1.24;
    b.lathe([[.001, -10.95], [1.04, -10.95], [1.1, -10.9], [1.2, -9.92]], 0, A, 0, flat(0x8f2a24, .55, .1), { seg: 28, crease: .6 }); b.lathe([[1.2, -9.93], [rn, -9.9], [rn, 10.18], [1.18, 10.26]], 0, A, 0, BLK, { seg: 32, crease: .6 }); b.lathe([[1.18, 10.24], [1.17, 10.4], [1.12, 11.3], [1.0, 12.2], [.82, 13.0], [.6, 13.6], [.36, 13.95]], 0, A, 0, BONE, { seg: 28, crease: .9 }); b.lathe([[.365, 13.94], [.3, 14.04], [.14, 14.1], [.001, 14.11]], 0, A, 0, 'k', { seg: 16, crease: .9 });
    for (const [z, w] of [[-8.25, .07], [-2.6, .02], [3.2, .02]]) b.lathe([[rn, z - w], [rn + .012, z - w], [rn + .012, z + w], [rn, z + w]], 0, A, 0, w > .05 ? BONE : 'k', { seg: 32, crease: .4 });
    for (let i = 0; i < 5; i++) for (let k = 0; k < 8; k++) if ((i + k) % 2) { const z = 6.1 + i * .82, pt = []; for (let j = 0; j <= 3; j++) { const a = (k + j / 3) * TAU / 8 + .39; for (const r of [rn - .05, rn + .012]) for (const q of [z, z + .82]) pt.push([Math.cos(a) * r, A + Math.sin(a) * r, q]); } chunk(b, pt, BONE, .001); }
    S2(s => bx(b, .3, .3, 20.6, s * .72, 2.62, -.9, 'd', .03)); for (const z of [-9, -5.6, -2.2, 1.2, 4.6]) blk(b, [[1.2, 2.5, z - .14], [1.2, 2.5, z + .14], [1.24, 3.2, z - .14], [1.24, 3.2, z + .14], [.4, 2.5, z]], PD, .02); b.lathe([[rn + .015, 8.45], [rn + .09, 8.45], [rn + .09, 8.8], [rn + .015, 8.8]], 0, A, 0, 'p', { seg: 28, crease: .4 }); S2(s => rod(b, [s * .3, A + 1.36, 8.62], [s * 1.1, A + .82, 8.62], .12, .2, PD)); b.box(.3, .16, .5, 0, A + 1.34, 8.62, PD, { bevel: .01 });
    b.meta.muzzle = [0, A, 14.2]; b.meta.elev = 1.45; b.meta.elevSpeed = .35; b.meta.recoil = 0; b.meta.mh = 5.6; grow(b, KH);
  },
  /* M-1991: twenty-two 240 mm tubes in two blocks, 3 + 4 + 4 a side, over the deck of a six-wheel forward-control lorry with a flat
     square cab and a ladder behind the door */
  m1991(b) {
    const zs = [3.62, -1.95, -3.3], R = .56; frame(b, -4.25, 4.5, zs, 1.07, R, .28); for (const z of [-1.95, -3.3]) S2(s => tire(b, s * .76, R, z, R, .26, s));
    blk(b, [[1.22, 1.0, 5.0], [1.22, 1.0, 2.95], [1.22, 1.78, 5.04], [1.22, 1.78, 2.95], [1.12, 2.78, 4.8], [1.1, 2.88, 4.6], [1.1, 2.88, 2.98]], 'p', .035);
    const F = [[-1.22, 1.78, 5.04], [1.22, 1.78, 5.04], [1.12, 2.78, 4.8], [-1.12, 2.78, 4.8]]; pane(b, onq(F, .05, .495, .1, .86), .022, 'g', [0, .2, 1]); pane(b, onq(F, .505, .95, .1, .86), .022, 'g', [0, .2, 1]); blk(b, [[1.1, 2.76, 4.82], [1.1, 2.82, 4.8], [1.06, 2.72, 5.0], [1.06, 2.76, 5.0]], PD, .01); for (const x of [-.55, .5]) rod(b, [x, 1.86, 5.08], [x + .42, 2.12, 5.02], .02, .02, 'k');
    b.box(1.9, .5, .03, 0, 1.4, 5.02, 'k', { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(1.86, .05, .05, 0, 1.22 + i * .12, 5.035, PDD, { bevel: 0 }); S2(s => b.box(.05, .56, .07, s * .52, 1.4, 5.04, 'p', { bevel: 0 })); b.box(1.1, .05, .07, 0, 1.68, 5.05, 'p', { bevel: 0 });
    blk(b, [[1.24, .62, 5.06], [1.24, .98, 5.08], [1.24, .62, 4.5], [1.24, .98, 4.4], [1.1, .56, 5.0]], PD, .04); for (let i = 0; i < 3; i++) b.box(2.1, .016, .025, 0, 2.885, 3.15 + i * .68, PDD, { bevel: 0 }); flash(b, 1.5, 1.1, 0, 2.88, 3.85); lid(b, -.55, 2.88, 3.3, .24);
    S2(s => {
      b.box(.34, .16, .03, s * .95, .8, 5.08, 'k', { bevel: 0 }); for (const k of [.86, 1.04]) b.cyl(.068, .03, s * k, .8, 5.09, k > 1 ? AMBER : LAMP, { rx: HP, seg: 10 }); hook(b, s * .5, .72, 5.06); b.box(.05, .05, .3, s * 1.24, 2.5, 4.9, 'd', { bevel: 0 }); bx(b, .2, .5, .08, s * 1.38, 2.2, 5.02, 'k', .02);
      const Q = side(s, [[1.22, 1.78, 5.0], [1.22, 1.78, 2.95], [1.11, 2.8, 2.95], [1.11, 2.8, 4.78]]); pane(b, onq(Q, .1, .48, .06, .72), .02, 'g', [s, .1, 0]); for (const u of [.06, .54]) pane(b, onq(side(s, [[1.22, 1.04, 5.0], [1.22, 1.04, 2.95], [1.12, 2.8, 2.95], [1.12, 2.8, 4.8]]), u, u + .008, .02, .96), .01, 'k', [s, .1, 0]); b.box(.03, .04, .16, s * 1.235, 1.66, 4.0, 'd', { bevel: 0 });
      for (const z of [3.12, 3.42]) rod(b, [s * 1.26, 1.1, z], [s * 1.17, 2.82, z], .03, .03, 'd'); for (let i = 0; i < 6; i++) b.box(.03, .03, .3, s * (1.255 - i * .0145), 1.24 + i * .28, 3.27, 'd', { bevel: 0 }); arch(b, s * 1.07, R, 3.62, .72, .32, 'k', -1.35, 1.35, 7); arch(b, s * .94, R, -1.95, .7, .62, PD, -1.1, .75, 5); arch(b, s * .94, R, -3.3, .7, .62, PD, -.75, 1.1, 5);
      bx(b, .44, .62, 1.3, s * .98, 1.02, 1.85, 'p', .02); vent(b, s * 1.205, 1.02, 2.2, .4, .4, s, 5); b.lathe([[.001, -.55], [.26, -.55], [.29, -.5], [.29, .5], [.26, .55], [.001, .55]], s * .95, .98, .42, PD, { seg: 14, crease: .5 }); jack(b, s * 1.06, .5, 1.36, -.55, 'd'); jack(b, s * 1.02, .5, 1.36, -4.12, 'd'); tail(b, s * .95, 1.18, -4.34); });
    blk(b, [[1.22, 1.3, 2.75], [1.22, 1.3, -4.3], [1.22, 1.44, 2.75], [1.22, 1.44, -4.3]], 'p', .02); bx(b, 1.7, .5, .55, 0, 1.68, 2.35, PD, .03); b.cyl(.08, 1.0, .95, 2.0, 2.6, 'd', { seg: 8 });
    const Y = 2.12, T = -1.15; b.part('turret', [0, 1.44, T]); b.lathe([[.82, 0], [.82, .1], [.7, .13], [.7, .3], [.001, .3]], 0, 1.44, T, PD, { axis: 'y', seg: 22, crease: .5 }); S2(s => plate(b, [[T + .4, 1.72], [T - 1.0, 1.72], [T - 1.15, Y + .12], [T - .8, Y + .12]], s * .5, s * .62, 'd', .02)); bx(b, .5, .4, .5, .95, 1.75, T + .1, PD, .03);
    const muz = raise(b, .15, Y, T - .95, () => {
      b.part('barrel', [0, Y, T - .95], 'turret'); bx(b, 1.3, .16, 3.5, 0, Y, .1, 'd', .03); S2(s => { for (const x of [.3, .95]) bx(b, .1, .12, 4.2, s * x, Y + .1, .1, 'd', .02);
        for (let r = 0; r < 3; r++) for (let i = 0; i < (r > 1 ? 3 : 4); i++) { const x = s * (.22 + i * .3), y = Y + .3 + r * .3; b.lathe([[.001, -2.65], [.115, -2.65], [.126, -2.6], [.126, 2.72], [.14, 2.73], [.14, 2.8], [.108, 2.8], [.104, 2.5], [.001, 2.5]], x, y, 0, 'p', { seg: 12, crease: .5 }); b.lathe([[.1, 2.505], [.07, 2.52], [.035, 2.62], [.001, 2.66]], x, y, 0, 'k', { seg: 8, crease: .8 }); }
        for (const z of [-2.1, -.3, 1.5]) { b.box(1.24, .05, .1, s * .67, Y + .15, z, 'd', { bevel: 0 }); b.box(.95, .05, .1, s * .52, Y + 1.05, z, 'd', { bevel: 0 }); b.box(.05, .62, .1, s * 1.27, Y + .45, z, 'd', { bevel: 0 }); rod(b, [s * 1.27, Y + .76, z], [s * .98, Y + 1.05, z], .1, .05, 'd'); b.box(.05, .92, .1, s * .07, Y + .6, z, 'd', { bevel: 0 }); } }); });
    b.part('turret'); S2(s => ram(b, [s * .4, 1.72, T + .5], muz([s * .4, Y - .06, 1.3]), .07, PD, .6)); b.meta.muzzle = muz([.52, Y + .6, 2.85]); b.meta.muzzle2 = muz([-.52, Y + .6, 2.85]); b.meta.elev = .3; b.meta.recoil = 0; b.meta.mh = 3.6; grow(b, KL);
  },
});
Object.assign(SPG, {
  /* AFT-10, 7.2 x 3.2 m: slab-sided ZBD-04A family hull with a tall flat front plate and ribbed scalloped skirts; behind the middle a
     turntable with eight square canisters in two level blocks, the guidance sight stowed between them */
  aft10(b) {
    const zs = [2.0, 1.14, .3, -.56, -1.42, -2.28]; trk(b, 2.72, 6.5, .92, 6, .42, { r: .33, sk: 1, zs });
    /* slab-sided hull: front plate leaning back 25 degrees, short sloped deck, flat roof */
    const fz = y => 3.6 - (1.3 - y) * .47, X = y => 1.6 - (y - .96) * .07, sl = .52 / 1.9, rx = Math.atan(sl), f = z => z < 1.55 ? 1.9 : 1.9 - (z - 1.55) * sl;
    blk(b, [[1.6, .96, -3.6], [1.6, .96, fz(.96)], [X(1.3), 1.3, 3.6], [X(1.38), 1.38, 3.45], [X(1.9), 1.9, 1.55], [X(1.9), 1.9, -3.6]], 'p', .02); blk(b, [[1.12, .42, -3.2], [1.12, .42, fz(.42)], [1.12, 1.24, fz(1.24)], [1.12, 1.0, -3.55]].map(([x, y, z]) => [x, y, z > 0 ? z + .02 : z]), PLAIN, .015);
    waves(b, 1.605, zs, .98, .79, .54, -3.3, 2.42, .05, PLAIN, 3);
    S2(s => {
      chunk(b, side(s, [[1.605, .79, 2.42], [1.655, .79, 2.42], [1.605, .55, 2.9], [1.655, .55, 2.9], [1.605, .7, 3.32], [1.655, .7, 3.32], [1.605, .98, 3.4], [1.655, .98, 3.4], [1.605, .98, 2.42], [1.655, .98, 2.42]]), PLAIN, .006); b.box(.03, .035, 6.9, s * 1.62, .995, -.1, PDD, { bevel: 0 });
      for (let i = 0; i < 6; i++) for (const d of [0, .2, .4]) { const z = 2.72 - i * .86 - d; rod(b, [s * 1.665, .94, z], [s * 1.665, .8, z - .13], .03, .025, PD); }
      /* lamp recess and fender block at each front corner */
      const at = (x0, x1, y0, y1, o) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(([x, y]) => [s * x, y, fz(y) + o]); pane(b, at(1.17, 1.55, 1.05, 1.24, .004), .012, PDD, [0, 0, 1]); b.lathe([[.001, 0], [.075, 0], [.085, .05], [.07, .06]], s * 1.42, 1.145, fz(1.145), 'd', { seg: 12 }); b.cyl(.068, .02, s * 1.42, 1.145, fz(1.145) + .06, LAMP, { rx: HP, seg: 12 }); b.cyl(.03, .03, s * 1.27, 1.19, fz(1.19) + .02, AMBER, { rx: HP, seg: 8 });
      chunk(b, [1.17, 1.6].flatMap(x => [[s * x, 1.0, 3.2], [s * x, 1.0, fz(1.0) + .07], [s * x, .74, fz(.74) + .1], [s * x, .62, fz(.62) + .04], [s * x, .62, 3.0]]), 'p', .012); b.box(.42, .1, .02, s * 1.385, .69, fz(.69) + .085, PD, { bevel: 0, rx: .5 }); hook(b, s * .78, .8, fz(.8) + .05); tail(b, s * 1.38, 1.25, -3.64);
      /* flanks: plate joints, window, port, exhaust grille at the back of the right side */
      const q = (z0, z1, y0, y1) => [[s * X(y0), y0, z0], [s * X(y0), y0, z1], [s * X(y1), y1, z1], [s * X(y1), y1, z0]]; for (const z of [1.55, -.95, -2.6]) pane(b, q(z, z + .025, 1.02, 1.88), .005, PDD, [s, 0, 0]); pane(b, q(-1.3, -1.02, 1.42, 1.64), .014, 'g', [s, 0, 0]); b.cyl(.11, .04, s * (X(1.66) + .005), 1.66, 1.02, 'k', { rz: HP, seg: 12 }); if (s < 0) pane(b, q(-3.42, -2.8, 1.46, 1.82), .02, 'k', [s, 0, 0]);
      for (const x of [.34, 1.03]) pane(b, [[s * (x - .24), 1.318, 3.575], [s * (x + .24), 1.318, 3.575], [s * (x + .24), 1.372, 3.475], [s * (x - .24), 1.372, 3.475]], .012, WHITE, [0, 1, 1]);
    });
    /* deck: engine cover, driver's hatch on the left, camera box and mirrors at the corners */
    b.box(1.5, .02, 1.45, -.4, f(2.55) + .008, 2.55, PD, { rx, bevel: 0 }); b.box(1.46, .02, 1.41, -.4, f(2.55) + .012, 2.55, 'p', { rx, bevel: 0 }); lid(b, .72, f(2.28), 2.28, .32, 'p', { rx }); for (const k of [-.22, 0, .22]) b.box(.17, .09, .08, .72 + k, f(2.62) + .06, 2.62, 'g', { bevel: 0 }); b.box(.36, .24, .3, -1.22, f(2.75) + .14, 2.75, 'd', { bevel: .02 }); b.box(.3, .15, .02, -1.22, f(2.75) + .15, 2.91, 'k', { bevel: 0 }); rod(b, [1.42, 1.45, 3.1], [1.52, 1.8, 3.2], .03, .03, 'd'); b.box(.22, .28, .04, 1.54, 1.9, 3.2, 'd', { rz: .3, bevel: .01 }); b.cyl(.1, .05, .98, 1.44, 3.32, PD, { rx, seg: 10 });
    b.box(.72, .05, 1.0, -1.1, 1.925, .8, 'p', { bevel: .012 }); for (let i = 0; i < 6; i++) b.box(.6, .02, .05, -1.1, 1.955, .42 + i * .15, PDD, { bevel: 0 }); lid(b, .9, 1.9, .55, .27, 'p'); b.lathe([[.26, 0], [.26, .05], [.2, .11], [.08, .15], [.001, .155]], -1.15, 1.9, -.45, PDD, { axis: 'y', seg: 16, crease: .8 }); lid(b, .98, 1.9, -.4, .24, 'p'); b.box(1.3, .9, .04, 0, 1.3, -3.62, PD, { bevel: 0 }); flash(b, 2.2, .9, 0, 1.9, -3.05);
    /* turret: ring, low body, stowage box and seven dischargers in front */
    const Y = 1.9, T = -1.3, B = 2.51; b.part('turret', [0, Y, T]); b.lathe([[.95, 0], [.95, .06], [.001, .06]], 0, Y, T, PD, { axis: 'y', seg: 24, crease: .5 }); blk(b, [[.92, 1.95, T + .75], [.92, 1.95, T - .85], [.88, 2.2, T + .7], [.88, 2.2, T - .85]], 'p', .025); bx(b, .52, .36, .7, -.72, 2.12, T + .62, PLAIN, .02); b.box(.2, .06, .02, -.72, 2.16, T + .98, PDD, { bevel: 0 }); b.box(.03, .3, .02, -.95, 2.12, T + .975, WHITE, { bevel: 0 });
    for (let i = 0; i < 7; i++) { b.cyl(.062, .2, -.3 + i * .16, 2.07, T + .84, 'd', { rx: HP - .15, seg: 10 }); b.cyl(.05, .02, -.3 + i * .16, 2.083, T + .945, PDD, { rx: HP - .15, seg: 10 }); } bx(b, .2, .36, .05, 1.06, 2.14, T + .6, 'p', .01); b.box(.3, .1, .3, 1.02, 1.97, T + .45, PD, { bevel: 0 });
    b.lathe([[.5, 0], [.5, .06], [.4, .1], [.4, .22], [.001, .22]], 0, 2.18, T - .1, 'd', { axis: 'y', seg: 18, crease: .5 });
    /* stowed sight head between the blocks, its cable wound under it */
    for (const y of [2.42, 2.47, 2.52]) b.torus(.17, .02, 0, y, T - .3, 'k', { rx: HP }); b.lathe([[.001, 0], [.23, 0], [.25, .04], [.25, .36], [.22, .46], [.13, .53], [.001, .55]], 0, 2.52, T - .3, PDD, { axis: 'y', seg: 18, crease: .7 }); b.box(.3, .2, .04, 0, 2.76, T - .06, LENS, { bevel: 0 });
    b.part('barrel', [0, 2.4, T - .1], 'turret'); bx(b, 2.3, .07, .22, 0, 2.45, T + .55, 'p', .01); bx(b, 2.3, .07, .22, 0, 2.45, T - .8, 'p', .01); const C = T - .1;
    S2(s => {
      /* tray, raked legs, four launch boxes in ribbed collars with pyramid covers */
      plate(b, [[C + .98, 2.5], [C - .98, 2.5], [C - .85, 2.4], [C + .8, 2.4]], s * .28, s * 1.18, 'd', .01); for (const z of [.5, -.55]) chunk(b, [-.08, .08].flatMap(d => [[s * .32, 2.24, C + z + d], [s * .5, 2.24, C + z + d], [s * .75, 2.41, C + z + d], [s * 1.0, 2.41, C + z + d]]), 'd', .01);
      b.box(.86, .79, 1.9, s * .73, B + .405, C, 'k', { bevel: 0 });
      for (const x of [.485, .975]) for (const y of [B + .193, B + .617]) { bx(b, .41, .385, 1.98, s * x, y, C, PLAIN, .012); for (const e of [1, -1]) { b.box(.42, .395, .035, s * x, y, C + e * .985, PDD, { bevel: 0 }); chunk(b, [[.198, .185, 0], [.1, .085, .05]].flatMap(([w, h, d]) => [[-w, -h], [w, -h], [w, h], [-w, h]].map(([p, q]) => [s * x + p, y + q, C + e * (1.0 + d)])), PLAIN, .003); b.cyl(.022, .03, s * x, y + .15, C + e * 1.02, 'k', { rx: HP, seg: 6 }); } }
      for (const o of [s * 1.18, s * .28]) { const d = Math.sign(o - s * .73) * .02; for (const z of [.78, .3, -.2, -.72]) b.box(.05, .82, .055, o + d * .4, B + .405, C + z, PD, { bevel: 0 }); for (const z of [.55, .05, -.46]) for (const y of [.2, .62]) b.box(.035, .1, .07, o + d, B + y, C + z, 'k', { bevel: 0 }); }
      b.box(.26, .05, .2, s * 1.24, 2.42, C - .95, 'd', { bevel: 0 }); b.cyl(.07, .22, s * 1.29, 2.55, C - .97, 'k', { seg: 8 }); whip(b, s * 1.29, 2.6, C - .97, 2.3);
    });
    rod(b, [.2, 2.46, T + .5], [.2, 2.95, T + .5], .03, .03, 'd'); b.sph(.04, .2, 2.97, T + .5, 'k');
    b.meta.muzzle = [.73, B + .6, C + 1.1]; b.meta.muzzle2 = [-.73, B + .6, C + 1.1]; b.meta.recoil = 0; b.meta.mh = 4.2; grow(b, K);
  },
});
Object.assign(PLANE, {
  /* KJ-500 on the Y-9 airframe, sizes solved from a left and a right photograph together: ball nose, four six-blade turboprops, the inner pair
     further forward, fixed dish on two struts leaning together, wavy cream belly, side arrays on the tail, end plates on the tailplane */
  kj500(b) {
    const z0 = 18.2, Y = 1.55, smooth = c => [...c.slice(0, 6), -1], G = smooth(met(0x9db5ac, .1, .55)), C = smooth(met(0xd2c9b0, .1, .6)), D = met(0x3d4447, .25, .5), W = met(0xe4e6e0, .05, .5), YL = met(0xc9a227, .05, .6);
    const F = hull(z0, { round: 1, w: [[1.1, .84], [1.6, .92], [2.3, 1.32], [3.3, 1.72], [4.6, 1.95], [6, 2.05], [22, 2.05], [26, 1.82], [30, 1.3], [33, .88], [35.6, .5], [37.4, .14]], u: [[1.1, .84], [1.6, .92], [2.3, 1.22], [3.3, 1.95], [4.6, 2.13], [6, 2.16], [22, 2.12], [26, 1.88], [28.8, 1.53], [31, 1.23], [33.4, .84], [35.6, .48], [37.4, .14]], l: [[1.1, .84], [1.6, .9], [2.3, 1.18], [3.3, 1.6], [4.6, 1.83], [8.3, 2.12], [11.5, 2.32], [20, 2.36], [23, 2.18], [26, 1.92], [28.8, 1.62], [31, 1.25], [33.4, .85], [35.6, .5], [37.4, .14]], c: [[1.1, -.39], [1.6, -.38], [2.3, -.3], [3.3, -.06], [4.6, 0], [22, 0], [26, .14], [28.8, .35], [31, .52], [33.4, .8], [35.6, 1.08], [37.4, 1.2]], e: 2 });
    body(b, F, 1.1, 1.72, D, .8); body(b, F, 1.72, 35.9, G, 1.6); body(b, F, 35.9, 37.4, D, .5); b.lathe(Array.from({ length: 10 }, (_, i) => { const a = i / 9 * 2.25; return [.001 + Math.sin(a) * .86, Math.cos(a) * .9]; }).reverse(), 0, Y - .39, z0 - .96, D, { seg: 24, crease: 1 });
    /* belly paint up to its wavy edge, heights read off the photographs */
    const E = [[1.5, -.85], [1.9, -.64], [2.6, -.86], [3.7, -1.1], [4.95, -.81], [6.25, -1.13], [7.6, -1.0], [9.1, -1.38], [10.4, -1.2], [11.8, -1.46], [13.2, -1.3], [14.8, -1.6], [16.4, -1.4], [18, -1.7], [19.6, -1.45], [21.1, -1.65], [22.3, -1.34], [23.5, -1.32], [24.6, -1.15], [25.9, -1.2], [27.2, -.62], [28.7, -.68], [30, -.18], [31.2, .16], [32.5, .2], [33.8, .42], [35.8, .72]];
    paint(b, F, 1.5, 35.8, q => { let i = 0; while (i < E.length - 2 && E[i + 1][0] < q) i++; const t = Math.min(1, (q - E[i][0]) / (E[i + 1][0] - E[i][0])), y = E[i][1] + (E[i + 1][1] - E[i][1]) * (1 - Math.cos(t * PI)) / 2, p = F.at(q), a = Math.asin(Math.min(.95, Math.max(.05, (p.c - y) / p.l))); return [PI + a, TAU - a]; }, C, .015, .5, 7);
    /* flight deck: dark hood under a band of panes */
    const at = (q, y) => { const p = F.at(q); return Math.asin(Math.max(-.98, Math.min(.98, (y - p.c) / p.u))); }, lo = q => q < 2.65 ? .55 + (q - 2.05) * .62 : .92;
    paint(b, F, 1.7, 2.95, () => [.2, PI - .2], D, .012, .3); paint(b, F, 2.05, 2.95, q => [at(q, lo(q)), PI - at(q, lo(q))], GLASS, .03, .2); for (const x of [-.62, 0, .62]) b.tube([2.05, 2.5, 2.95].map(q => { const p = F.at(q); return [x, Y + p.c + Math.sqrt(1 - (x / p.w) ** 2) * (p.u + .03), z0 - q]; }), .03, G, { seg: 4, n: 4 });
    S2(s => { const e = (q, y0, y1) => { const a = at(q, y0), c = at(q, y1); return s > 0 ? [a, c] : [PI - c, PI - a]; }; paint(b, F, 2.9, 3.85, q => e(q, .92, 1.5), GLASS, .03, .3, 3); paint(b, F, 2.75, 4.05, q => e(q, .62, .9), D, .02, .4, 2); for (const q of [2.6, 2.95, 3.25, 3.55]) { const p = F.at(q); b.tube([lo(q), 1.2, 1.5].map(y => { const a = at(q, Math.min(y, p.c + p.u * .94)); return [s * Math.cos(a) * (p.w + .035), Y + p.c + Math.sin(a) * (p.u + .035), z0 - q]; }), .03, G, { seg: 4, n: 4 }); } });
    for (const s of [6.6, 12.3, 23.6, 29.4]) paint(b, F, s, s + .035, () => [-1.5, PI + 1.5], NZ2, .012, 1); for (let i = 0; i < 7; i++) b.box(.05, .5, .2, 0, Y + 2.34, z0 - 5.68 - i * 1.04, W, { bevel: 0, rx: -.1 }); for (const [a, y] of [[3.25, -1.72], [7.9, -2.16], [9.0, -2.22], [9.65, -2.32], [10.45, -2.36]]) b.box(.05, .42, .2, 0, Y + y, z0 - a, W, { bevel: 0, rx: .1 });
    /* yellow outlines of the crew door on the left and the escape hatch on the right */
    for (const [a0, a1, t0, t1, s] of [[5.05, 5.92, -.36, .44, 1], [9.28, 9.95, -.22, .22, -1]]) { const r = (p, q) => s > 0 ? [p, q] : [PI - q, PI - p]; for (const t of [t0, t1]) paint(b, F, a0, a1, () => r(t - .012, t + .012), YL, .016, 1, 1); for (const a of [a0, a1]) paint(b, F, a, a + .05, () => r(t0, t1), YL, .016, 1, 4); }
    /* dish: pale shallow lens with three dark radar faces that nearly meet at the rim, cooling dome on top */
    const zd = z0 - 18.71, yd = Y + 6.1, R = 4.08, H = .84, lens3 = (r, up) => up * H * Math.sqrt(Math.max(0, 1 - (r / R) ** 2)); b.lathe(Array.from({ length: 15 }, (_, i) => { const a = PI - i / 14 * PI; return [Math.max(.001, Math.sin(a) * R), Math.cos(a) * H]; }), 0, yd, zd, G, { axis: 'y', seg: 40, crease: 1 }); b.lathe([[.85, 0], [.8, .06], [.55, .13], [.001, .16]], 0, yd + H - .02, zd, D, { axis: 'y', seg: 20, crease: 1 });
    { const V = [], I = [], n = 14, m = 5; for (let k = 0; k < 3; k++) for (const up of [1, -1]) { const v0 = V.length / 3; for (let i = 0; i <= n; i++) { const f = (i / n * 2 - 1) * 1.0, r0 = Math.min(R * .985, R * .5 / Math.cos(f) - .34 * Math.cos(f * 1.5)), a = PI / 2 + k * TAU / 3 + f; for (let j = 0; j <= m; j++) { const u = j / m, r = r0 + (R - r0) * (1 - (1 - u) ** 2), y = lens3(r, up), d = .05; V.push(Math.cos(a) * (r + d * r / R), yd + y + up * d * (1 - .9 * (r / R) ** 8), zd + Math.sin(a) * (r + d * r / R)); } } for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) { const p = v0 + i * (m + 1) + j, q = p + m + 1; up > 0 ? I.push(p, q, p + 1, p + 1, q, q + 1) : I.push(p, p + 1, q, p + 1, q + 1, q); } }
      const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(V, 3)); g.setIndex(I); g.computeVertexNormals(); const f = g.toNonIndexed(); b._add(f, D, 0, 0, 0, 1, 1, 1); }
    S2(s => {
      fin(b, post(z0, s, [[1.9, .9, 17.62, 19.72, .16], [5.5, .5, 17.88, 19.6, .17]]), G);
      for (const q of s > 0 ? [7.38, 20.45] : [7.38, 8.48, 20.45]) b.cyl(.15, .03, s * (F.at(q).w * .99), Y + .26 - (q > 20 ? .5 : 0), z0 - q, 'k', { rz: HP, seg: 12 }); paint(b, F, 24.8, 28.2, q => { const p = F.at(q), k = Math.min(1, (q - 24.8) / .45, (28.2 - q) / .45), y = .47 * Math.sqrt(Math.max(.04, 1 - (1 - k) ** 2)), a0 = Math.asin((-y - p.c) / p.l), a1 = Math.asin((y - p.c) / p.u); return s > 0 ? [a0, a1] : [PI - a1, PI - a0]; }, D, .07, .16, 3);
      b.loft(spl([[12.75, .1, -1.7, -1.35, 2], [13.8, .66, -2.3, -.95, 2.6], [16, .8, -2.44, -.82, 3], [18.4, .74, -2.4, -.9, 2.8], [20.4, .1, -1.85, -1.35, 2]], 3).map(([q, w, p, u, e]) => fus(z0 - q, w * 2, Y + p, Y + u, e, s * 1.72, 16)), 0, 0, 0, C, { crease: 1 }); b.box(.04, .05, 2.6, s * 2.5, Y - 1.62, z0 - 16.6, NZ2, { bevel: 0 });
      /* wing: long square middle, thin tapered ends, grey pods at the tips */
      const Q = panel(z0, s, [[0, 1.78, 14.95, 19.9, .15], [4.95, 1.92, 15.2, 19.85, .15], [10, 2.16, 15.85, 19.6, .14], [18.9, 1.98, 17.2, 19.4, .11]]); foil(b, part(Q, 0, .84), G); foil(b, part(Q, .84, 1), 't'); seams(b, foil, Q, [[.73, .12, .5], [.73, .54, .95], [.12, .1, .97]]); foil(b, lift(part(Q, .1, .97), .004), D, { r: [0, .035] }); b.lathe([[.001, -1.2], [.12, -1.1], [.22, -.6], [.24, .2], [.17, .85], [.001, 1.15]], s * 19, Y + 1.98, z0 - 18.4, D, { seg: 14, crease: 1 });
      for (const [i, x, y, d] of [[0, 4.8, 1.44, -.9], [1, 9.66, 1.74, .1]]) { const z = z0 - d;
        b.loft(spl([[13.05, .46, -.58, .42, 2], [13.3, .56, -.72, .5, 2.1], [14.4, .6, -.82, .52, 2.3], [16.6, .55, -.66, .48, 2.3], [18.6 - d, .36, -.34, .32, 2], [19.7 - d, .12, -.1, .16, 2]], 3).map(([q, w, p, u, e]) => fus(z - q, w * 2, Y + y + p, Y + y + u, e, s * x, 20)), 0, 0, 0, G, { crease: 1 }); b.loft(spl([[13.6, .1, -.8, -.7, 2], [14.1, .3, -1.02, -.6, 2.2], [15.4, .32, -1.06, -.6, 2.2], [16.5, .12, -.82, -.62, 2]], 3).map(([q, w, p, u, e]) => fus(z - q, w * 2, Y + y + p, Y + y + u, e, s * x, 12)), 0, 0, 0, G, { crease: 1 }); b.lathe([[.5, 0], [.44, .04], [.3, -.12]], s * x, Y + y - .05, z - 13.05, 'k', { seg: 18, crease: .6 }); b.cyl(.2, .5, s * (x + .42), Y + y - .45, z - 17.0, NZ2, { rx: HP, seg: 10 });
        const n = i * 2 + (s < 0 ? 1 : 0), N = n ? 'prop' + (n + 1) : 'prop', zp = z - 12.75; prop(b, s * x, Y + y, zp, 2.05, 6, .4, NZ2, N); b.lathe([[.36, -.32], [.36, .1], [.3, .38], [.16, .68], [.001, .82]], s * x, Y + y, zp, G, { seg: 14, crease: 1 }); for (let k = 0; k < 6; k++) { const a = k * TAU / 6; b.box(.17, .22, .04, s * x - Math.sin(a) * 1.92, Y + y + Math.cos(a) * 1.92, zp, AMBER, { rz: a, bevel: 0 }); } b.part('body'); }
      const T = panel(z0, s, [[.2, 1.44, 32.9, 36.2, .1], [6.05, 1.5, 33.95, 35.2, .09]]); foil(b, T, G); seams(b, foil, T, [[.68, .1, .97]]); foil(b, lift(T, .004), D, { r: [0, .1] }); fin(b, post(z0, s, [[.14, 6.05, 34.62, 35.02, .08], [1.05, 6.08, 33.93, 35.2, .08], [1.95, 6.08, 33.93, 35.2, .08], [2.82, 6.05, 34.55, 35.06, .07]]), G);
      chunk(b, side(s, [[.6, Y - .85, z0 - 29.7], [.7, Y - .9, z0 - 29.7], [.42, Y + .3, z0 - 34.4], [.5, Y + .24, z0 - 34.4], [.95, Y - 1.42, z0 - 30.4], [1.0, Y - 1.38, z0 - 30.4], [.95, Y - .72, z0 - 34.5], [1.0, Y - .68, z0 - 34.5]]), C, .008); });
    const V = post(z0, 1, [[1.55, 0, 27.4, 36.0, .05], [2.9, 0, 30.65, 35.85, .09], [7.85, 0, 33.2, 35.2, .1]]); fin(b, V, G); seams(b, fin, V, [[.7, .2, .97]]); fin(b, lift(part(V, .26, .97), .004), D, { r: [0, .1] }); fin(b, lift(part(V, .08, .46), .004), D, { r: [.965, 1] }); b.lathe([[.001, 1.3], [.13, 1.2], [.2, .8], [.2, -.8], [.17, -1.0], [.001, -1.15]], 0, Y + 8.03, z0 - 34.7, G, { seg: 12, crease: 1 }); b.lathe([[.206, -.35], [.206, -.82], [.18, -1.02], [.001, -1.17]], 0, Y + 8.03, z0 - 34.7, W, { seg: 12, crease: 1 });
    b.meta.mh = 9.5; grow(b, .31);
  },
});
Object.assign(HELI, {
  /* Hughes 500 as flown past Pyongyang in 2013: teardrop cabin with a pointed glass nose, mast fairing, thin boom, T-tail with a ventral fin,
     skids on raked struts, and two wire-guided missiles one above the other on each side */
  md500(b) {
    const z0 = 3.3, G = met(0x3c5a3e, .1, .5), D = met(0x23322a, .15, .5);
    const F = side2(z0, [[0, .06, 1.42, 1.48, 1.54, 2], [.12, .27, 1.29, 1.49, 1.72, 2], [.4, .46, 1.12, 1.5, 2.03, 2], [.74, .59, .99, 1.52, 2.28, 2.1], [1.42, .68, .87, 1.55, 2.52, 2.2], [2.1, .7, .85, 1.6, 2.56, 2.2], [2.8, .65, .97, 1.68, 2.54, 2.2], [3.4, .48, 1.29, 1.84, 2.47, 2.1], [3.8, .3, 1.7, 2.0, 2.4, 2], [4.05, .17, 1.98, 2.18, 2.36, 2]]);
    body(b, F, 0, 4.05, G, .2);
    paint(b, F, .1, .98, s => { const k = s < .3 ? .55 : .3; return [k, PI - k]; }, GLASS, .012, .12); paint(b, F, .12, .62, () => [PI + .25, TAU - .25], GLASS, .012, .12); S2(s => { const a = s > 0 ? k => [k[0], k[1]] : k => [PI - k[1], PI - k[0]]; paint(b, F, 1.08, 1.68, q => { const h = Math.sqrt(Math.max(.05, 1 - ((q - 1.38) / .32) ** 2)); return a([.52 - .46 * h, .52 + .46 * h]); }, GLASS, .022, .1); paint(b, F, 1.95, 2.45, () => a([.18, .92]), GLASS, .014, .12); for (const q of [1.02, 1.8, 2.6]) paint(b, F, q, q + .02, () => a([-.75, 1.1]), NZ2, .008, 1); });
    b.tube([.06, .2, .45, .75, 1.0].map(s => { const p = F.at(s); return [0, 1.55 + p.c + p.u + .02, z0 - s]; }), .025, G, { seg: 5, n: 10 });
    b.loft(spl([[4.0, .175, 2.165, 0, 2], [5.2, .14, 2.3, 0, 2], [6.9, .1, 2.48, 0, 2]], 3).map(([s, r, y]) => fus(z0 - s, r * 2, y - r, y + r, 2, 0, 14)), 0, 0, 0, G, { crease: 1 }); b.loft([[4.62, .172, 2.236], [5.2, .154, 2.302], [5.7, .142, 2.358]].map(([s, r, y]) => fus(z0 - s, r * 2, y - r, y + r, 2, 0, 16)), 0, 0, 0, 't', { crease: 1 });
    b.cyl(.13, .3, 0, 1.86, z0 - 3.92, NZ2, { rx: HP + .5, seg: 12 }); b.cyl(.1, .02, 0, 1.79, z0 - 4.055, 'k', { rx: HP + .5, seg: 12 });
    /* mast fairing */
    b.loft(spl([[1.95, .12, 2.5, 2.62, 2], [2.1, .25, 2.4, 2.84, 2.4], [2.7, .27, 2.4, 2.9, 2.6], [3.3, .22, 2.35, 2.86, 2.4], [3.62, .1, 2.35, 2.66, 2]], 3).map(([s, w, p, q, e]) => fus(z0 - s, w * 2, p, q, e, 0, 18)), 0, 0, 0, 't', { crease: 1 }); b.cyl(.13, .03, 0, 2.7, z0 - 2.03, 'k', { rx: HP, seg: 12 });
    const V = post(z0, 1, [[.83, 0, 6.58, 7.12, .13], [2.28, 0, 7.02, 7.42, .12]]); fin(b, V, G); fin(b, post(z0, 1, [[.0, 0, 6.98, 7.3, .12], [.86, 0, 6.6, 7.05, .13]]), G); S2(s => { foil(b, panel(z0, s, [[0, 2.29, 6.98, 7.44, .12], [.82, 2.29, 6.98, 7.44, .12]]), G); fin(b, post(z0, s, [[2.18, .83, 7.0, 7.46, .08], [2.42, .83, 7.02, 7.46, .08]]), G); });
    S2(s => {
      b.tube([[s * .98, .34, z0 - .02], [s * .98, .15, z0 - .3], [s * .98, .1, z0 - .7], [s * .98, .1, z0 - 1.6], [s * .98, .1, z0 - 3.05]], .04, D, { seg: 7, n: 14 }); for (const [q, r] of [[1.35, 1.62], [2.55, 2.86]]) chunk(b, [-.09, .09].flatMap(d => [[s * .42, .98, z0 - q + d], [s * .5, .96, z0 - q + d], [s * .95, .12, z0 - r + d * .7], [s * 1.01, .12, z0 - r + d * .7]]), D, .015);
      /* missile rack */
      bar(b, [s * .5, 1.42, z0 - 2.2], [s * 1.14, 1.42, z0 - 2.2], .035, D, 7); b.box(.05, .78, .22, s * 1.12, 1.42, z0 - 2.2, D, { bevel: 0 });
      for (const y of [1.72, 1.14]) { const z = z0 - 2.12, x = s * 1.25; b.box(.12, .05, .5, s * 1.2, y, z, D, { bevel: 0 }); b.lathe([[.001, .5], [.03, .46], [.07, .24], [.075, .2], [.075, -.36], [.05, -.42], [.001, -.42]], x, y, z, met(0xb9bb9a, .1, .5), { seg: 12, crease: .7 }); for (let i = 0; i < 4; i++) { const a = PI / 4 + i * HP; b.box(.13, .012, .14, x + Math.cos(a) * .12, y + Math.sin(a) * .12, z - .3, met(0x7f8266, .1, .6), { rz: a, bevel: 0 }); } } });
    b.cyl(.03, .2, 0, .82, z0 - 1.0, NZ2, { seg: 6 }); b.box(.02, .24, .1, 0, 2.46, z0 - 4.4, D, { bevel: 0, rx: -.3 });
    tailRotor(b, .26, 2.42, z0 - 7.0, .7, [.6, .6 + PI], .13, 1); rotor(b, 'rotor', 0, 3.16, z0 - 2.55, 4.03, 5, null, { hub: .17, mast: .34, c: .17, droop: .02 });
    b.part('body'); b.meta.muzzle = [1.25, 1.72, z0 - 1.6]; b.meta.muzzle2 = [-1.25, 1.72, z0 - 1.6]; b.meta.muzzleB = [0, 1.2, z0]; b.meta.mh = 3.6; grow(b, .8);
  },
  /* An-2, 12.6 x 18.2 m, off a three-view: nine-cylinder radial, glasshouse bulging over square fuselage sides, square-cut wings with
     full-span slats, one splayed strut a side, fixed gear on V struts, tall rounded tail */
  colt(b) {
    const z0 = 5.8, H = 2.45, BL = met(0x9fb6bb, .1, .6), RIB = PD;
    const F = side2(z0, [[1.5, .7, 1.76, 2.45, 3.16, 2], [1.95, .8, 1.67, 2.4, 3.26, 2.5], [2.6, .895, 1.62, 2.4, 3.36, 3.6], [3.3, .9, 1.59, 2.4, 3.76, 4.4], [5.4, .9, 1.57, 2.4, 3.82, 4.4], [7.7, .74, 1.69, 2.55, 3.77, 4], [9.3, .5, 1.98, 2.8, 3.7, 3.2], [10.6, .3, 2.26, 3.0, 3.64, 2.6], [12.0, .09, 2.7, 3.1, 3.5, 2]]);
    body(b, F, 1.5, 12.0, 'p', .7); paint(b, F, 2.0, 11.2, () => [PI + .78, TAU - .78], BL, .012, 1.2);
    /* cowling, cylinders, flaps, intakes, exhaust on the right */
    b.lathe([[.74, 0], [.745, .3], [.715, .34], [.71, .92], [.67, 1.04], [.6, 1.06], [.56, 1.0]], 0, H, z0 - 1.7, 'p', { seg: 24, crease: .8 }); b.lathe([[.57, 0], [.56, 1.0]].reverse().map(([r, t]) => [r, t]).sort((p, q) => p[1] - q[1]), 0, H, z0 - 1.7, 'k', { seg: 20 }); b.cyl(.6, .02, 0, H, z0 - 1.2, 'k', { rx: HP, seg: 20 });
    for (let i = 0; i < 9; i++) { const a = i * TAU / 9; b.box(.17, .3, .24, Math.sin(a) * .4, H + Math.cos(a) * .4, z0 - 1.0, IRON, { rz: -a, bevel: 0 }); b.box(.035, .34, .035, Math.sin(a + .17) * .38, H + Math.cos(a + .17) * .38, z0 - .84, 0x8d8f90, { rz: -a - .17, bevel: 0 }); } b.lathe([[.27, 0], [.25, .22], [.14, .36], [.001, .36]], 0, H, z0 - 1.0, IRON, { seg: 14, crease: .6 });
    for (let i = 0; i < 11; i++) { const a = -2.35 + i * .47; b.box(.33, .025, .3, Math.sin(a) * .79, H + Math.cos(a) * .79, z0 - 1.78, PD, { rz: -a, bevel: 0 }); }
    chunk(b, [-.17, .17].flatMap(x => [[x, H + .66, z0 - .78], [x, H + .83, z0 - .84], [x, H + .83, z0 - 1.35], [x, H + .7, z0 - 1.65]]), 'p', .02); b.box(.26, .09, .02, 0, H + .765, z0 - .805, 'k', { bevel: 0 });
    b.lathe([[.12, -.5], [.2, -.25], [.21, .1], [.18, .14], [.15, .1]], 0, 1.56, z0 - 1.72, 'p', { seg: 14, crease: .7 }); b.cyl(.16, .02, 0, 1.56, z0 - 1.63, 'k', { rx: HP, seg: 12 }); b.tube([[-.7, H - .1, z0 - 1.6], [-.92, H - .1, z0 - 1.85], [-.98, H - .1, z0 - 2.3]], .12, IRON, { seg: 9 }); b.loft([[1.5, .02, .1], [1.75, .16, .19], [2.15, .2, .2], [2.45, .12, .17], [2.8, .02, .1]].map(([q, w, y]) => ({ at: z0 - q, pts: lens(w * 2, y, y, H - .1, 2.4, 2.4, -.84, 6) })), 0, 0, 0, 'p', { crease: .9 }); b.cyl(.1, .02, -.985, H - .1, z0 - 2.31, 'k', { rx: HP, seg: 9 });
    /* glasshouse */
    const V = (x, y, s) => [x, y, z0 - s]; blk(b, [[.46, 3.24, 1.95], [.93, 2.98, 2.36], [.93, 2.98, 3.6], [.42, 3.7, 2.24], [.68, 3.74, 2.52], [.72, 3.87, 3.25], [.72, 3.87, 3.5], [.46, 3.92, 3.3]].map(([x, y, s]) => V(x, y, s)), 'p', .02);
    const band = (q, n) => { for (let i = 0; i < n; i++) pane(b, onq(q, (i + .06) / n, (i + .94) / n, .1, .92), .008, GLASS, [Math.sign(q[1][0] + q[0][0]) || 0, .6, .5]); };
    band([V(-.46, 3.27, 1.965), V(.46, 3.27, 1.965), V(.42, 3.68, 2.25), V(-.42, 3.68, 2.25)], 3); S2(s => { band([V(s * .47, 3.26, 1.97), V(s * .91, 3.05, 2.33), V(s * .69, 3.71, 2.52), V(s * .43, 3.68, 2.26)], 1); band([V(s * .93, 3.05, 2.4), V(s * .93, 3.08, 3.55), V(s * .74, 3.8, 3.45), V(s * .7, 3.72, 2.56)], 3); });
    pane(b, [V(-.4, 3.74, 2.42), V(.4, 3.74, 2.42), V(.42, 3.89, 3.18), V(-.42, 3.89, 3.18)], .012, GLASS, [0, 1, 0]);
    b.loft(spl([[3.05, .5, 3.6, 3.9, 3], [3.6, .74, 3.6, 4.24, 3], [4.5, .72, 3.6, 4.14, 3], [5.6, .55, 3.6, 3.93, 2.6], [6.3, .25, 3.6, 3.8, 2]], 3).map(([s, w, p, q, e]) => fus(z0 - s, w * 2, p, q, e, 0, 18)), 0, 0, 0, 'p', { crease: 1 });
    S2(s => {
      const U = [[0, 3.18, 5.57], [8.36, 3.18, 5.57], [8.66, 3.24, 5.36], [8.9, 3.4, 5.02], [9.05, 3.63, 4.58], [9.09, 3.9, 4.24]].map(([x, a, c]) => ({ x: s * x, y: 3.92 + x * .0385, z: z0 - a, c: c - a, t: .135 }));
      const L = [[.6, 3.3, 5.3], [6.5, 3.3, 5.3], [6.76, 3.36, 5.12], [6.97, 3.5, 4.82], [7.08, 3.7, 4.48], [7.12, 3.92, 4.2]].map(([x, a, c]) => ({ x: s * x, y: 1.6 + x * .066, z: z0 - a, c: c - a, t: .135 }));
      foil(b, part(U, 0, .62), PLAIN); foil(b, part(U, .62, .8), 't'); foil(b, part(U, .8, 1), PLAIN); foil(b, L, PLAIN); seams(b, foil, U, [[.125, .08, .92], [.775, .1, .92]]); seams(b, foil, L, [[.76, .1, .9]]);
      for (let x = 1.5; x < 8.4; x += .76) { const u = x / 9.09; foil(b, lift(part(U, u, u + .003), .006), RIB, { r: [.14, .77] }); } for (let x = 1.6; x < 6.4; x += .95) { const u = (x - .6) / 6.52; foil(b, lift(part(L, u, u + .004), .006), RIB, { r: [.05, .75] }); } b.box(.03, 1.45, .02, s * 4.55, 4.0, z0 - 5.05, 'k', { bevel: 0, rx: HP });
      /* splayed strut and bracing wires */
      const P = (k, d) => [s * (4.94 + .33 * k), 2.05 + 1.86 * k, z0 - 4.15 + d], col = (k0, k1, d0, d1) => chunk(b, [[k0, d0], [k1, d1]].flatMap(([k, d]) => [-1, 1].flatMap(e => { const p = P(k, e * d); return [[p[0] - .055, p[1], p[2]], [p[0] + .055, p[1], p[2]]]; })), 'p', .01); col(0, .16, .55, .17); col(.16, .8, .17, .17); col(.8, 1, .17, .6);
      for (const d of [.45, -.45]) { bar(b, [s * .95, 1.75, z0 - 4.15 + d], P(.97, d), .016, IRON, 5); bar(b, [s * .8, 3.8, z0 - 4.15 + d], P(.03, d), .016, IRON, 5); }
      /* gear */
      bar(b, [s * 1.12, 1.66, z0 - 3.2], [s * 1.52, .5, z0 - 3.0], .075, 'p', 9); bar(b, [s * 1.12, 1.66, z0 - 3.2], [s * 1.36, .97, z0 - 3.08], .1, 'p', 9); for (const q of [2.35, 3.75]) bar(b, [s * .1, 1.6, z0 - q], [s * 1.5, .46, z0 - 3.0], .045, 'p', 7); tyre(b, s * 1.72, .44, z0 - 3.0, .4, .26);
      for (const q of [3.92, 4.36, 4.8, 5.24]) { b.cyl(.2, .03, s * (F.at(q).w - .002), H + .38, z0 - q, PD, { rz: HP, seg: 16 }); b.cyl(.165, .035, s * (F.at(q).w + .002), H + .38, z0 - q, GLASS, { rz: HP, seg: 16 }); }
      /* tailplane with its strut */
      const T = [[.05, 10.24, 12.05], [3.0, 10.24, 12.05], [3.3, 10.34, 11.96], [3.5, 10.54, 11.74], [3.6, 10.85, 11.4]].map(([x, a, c]) => ({ x: s * x, y: 4.12, z: z0 - a, c: c - a, t: .1 })); foil(b, T, PLAIN); seams(b, foil, T, [[.585, .05, .93]]); for (const x of [.8, 1.5, 2.2, 2.9]) foil(b, lift(part(T, x / 3.6, x / 3.6 + .006), .006), RIB, { r: [.05, .57] }); bar(b, [s * 1.55, 4.07, z0 - 10.95], [s * .22, 2.5, z0 - 11.0], .04, 'p', 6);
    });
    { const q = (s, y) => [F.at(s).w + .004, y, z0 - s]; pane(b, [q(5.6, 1.98), q(7.0, 1.98), q(7.0, 3.4), q(5.6, 3.4)], .012, PD, [1, 0, 0]); }
    const R = (rows, c) => fin(b, rows.map(([y, a, e]) => ({ x: 0, y, z: z0 - a, c: e - a, t: .085 })), c); R([[3.5, 9.3, 11.75], [4.05, 9.86, 11.72], [5.1, 10.36, 11.62], [5.68, 10.66, 11.6], [5.95, 10.88, 11.58], [6.05, 11.1, 11.5]], PLAIN); chunk(b, [-.03, .03].flatMap(x => [[x, 3.6, z0 - 8.6], [x, 3.6, z0 - 9.9], [x, 4.05, z0 - 9.92], [x, 3.74, z0 - 9.1]]), 'p', .01); R([[2.72, 11.98, 12.2], [2.95, 11.88, 12.48], [3.4, 11.72, 12.66], [4.2, 11.67, 12.7], [5.1, 11.58, 12.46], [5.7, 11.56, 12.05], [5.98, 11.53, 11.75]], 't');
    bar(b, [0, 2.45, z0 - 11.0], [0, 2.0, z0 - 11.14], .05, IRON, 7); tyre(b, 0, 1.97, z0 - 11.16, .22, .13); whip(b, 0, 3.78, z0 - 8.0, .55); bar(b, [0, 4.1, z0 - 3.35], [0, 4.9, z0 - 3.28], .02, IRON, 5); bar(b, [0, 4.88, z0 - 3.28], [0, 5.98, z0 - 11.0], .009, 'k', 4);
    prop(b, 0, H, z0 - .33, 1.8, 4, .33, met(0x83888a, .5, .42)); b.lathe([[.15, -.12], [.16, .04], [.13, .1], [.09, .12], [.085, .2], [.05, .24], [.001, .245]], 0, H, z0 - .33, IRON, { seg: 14, crease: .6 });
    b.part('body'); b.meta.muzzle = [0, H, z0]; b.meta.mh = 4.6; grow(b, .759);
  },
});
