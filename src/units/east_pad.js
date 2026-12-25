/* Machines flown in to a reinforcement pad: Russia, China, North Korea. Drawn in real metres from photographs and published
   sizes, scaled once by the last line. +z is forward, the crew's right is -X. meta.lift holds the four sling points. */
import { HP, PI } from '../util.js';
import { TANK, IFV } from './armor.js';
import { TAU, PD, PDD, IRON, LENS, LAMP, S2, side, flash, flat, chunk, blk, bx, trk, lid, eye, beam, tail, hook, whip, cable, cannon, pane, onq, grow, rod } from './east_kit.js';
import { S } from '../kit.js';
import { bands } from './bands.js';

const K = .79, RG = flat(0x5d6a4f, .5, .3), TARP = [0x8d8064, 0, 0, 0, 0, .98], BOOT = [0x2b2e29, 0, 0, 0, 0, .95], MESH = [0x1b1d1c, 0, 0, .3, 0, .85];
/* sling eyes at the hull corners, both sides; scaled with the model */
export const lifts = (b, k, pts) => { b.meta.lift = pts.flatMap(([x, y, z]) => [[x * k, y * k, z * k], [-x * k, y * k, z * k]]); };
/* move everything fn draws by dz */
const shift = (b, dz, fn) => { const l = b.parts.get(b.cur), n = l.length; fn(); for (let i = n; i < l.length; i++) l[i].translate(0, 0, dz); };
/* rolled tarpaulin along X, strapped down */
const tarp = (b, x, y, z, l, r, col = TARP) => { const n = 17, st = []; for (let i = 0; i <= n; i++) { const e = Math.min(1, Math.sin(PI * i / n) * 2.2 + .45), j = Math.sin(i * 1.7) * .06, q = Math.sin(i * 1.3 + 1) * .05; st.push({ at: -l / 2 + l * i / n, pts: S.sup(r * 2.5 * e * (1 + j), r * 1.7 * e * (1 + q), 2.8, r * q * .6, r * j, 10) }); } b.loft(st, x, y, z, col, { axis: 'x', crease: .45, rough: 1 }); for (const k of [-.34, 0, .34]) b.lathe([[r * 1.0, -.03], [r * 1.24, -.02], [r * 1.24, .02], [r * 1.0, .03]], x + k * l, y, z, 'd', { axis: 'x', seg: 12 }); };

Object.assign(TANK, {
  /* 2S25 Sprut-SD: 7.07 m boat hull on seven small wheels, its bow running out between the tracks; low wedge of a turret in the
     middle with boxes on its rear corners, smoke tubes aimed backwards, 125 mm gun reaching 2.6 m past the nose */
  sprutsd(b) {
    shift(b, -.165, () => trk(b, 2.75, 6.41, 1.0, 7, .38, { r: .31, zs: [2.02, 1.29, .55, -.19, -.93, -1.66, -2.37].map(z => z + .165) }));
    S2(s => { for (const z of [2.35, 1.65, .92, .18, -.56, -1.3, -2.0]) b.cyl(.06, .2, s * 1.375, .87, z, PDD, { rz: HP, seg: 8 }); });
    const f = z => 1.6 - (z - 2.05) * .215, rx = .212;
    /* body between the tracks with the long bow, then the sponsons over them, cut back to the bow in front */
    blk(b, [[1.15, f(3.62), 3.62], [1.15, f(3.62) - .06, 3.7], [1.1, .78, 3.5], [1.02, .42, 2.8], [1.08, .42, -2.7], [1.12, .74, -3.3], [1.16, 1.6, -3.36], [1.16, 1.6, 2.05]], 'p', .025);
    blk(b, [[1.56, 1.04, 2.3], [1.56, f(2.3) - .03, 2.3], [1.56, 1.6, 2.02], [1.56, 1.04, -3.32], [1.56, 1.6, -3.36], [1.14, 1.06, 3.22], [1.14, f(3.22), 3.22]], 'p', .025);
    /* bow: folded wave board along the lip, tow eyes, seams */
    b.box(2.2, .035, .3, 0, f(3.42) + .012, 3.42, PD, { rx, bevel: 0 }); b.box(2.26, .02, .02, 0, f(3.24) + .008, 3.24, 'k', { rx, bevel: 0 }); S2(s => { hook(b, s * .62, .74, 3.52); b.box(.14, .05, .1, s * .7, f(3.36) + .05, 3.36, 'd', { rx, bevel: 0 }); });
    /* crew: driver in the middle, commander and gunner beside him, all ahead of the turret */
    lid(b, 0, f(2.02) + .005, 1.88, .3, 'p', { rx: .1 }); for (const k of [-.2, 0, .2]) b.box(.15, .09, .07, k, f(2.32) + .045, 2.32, 'g', { rx, bevel: 0 });
    S2(s => {
      lid(b, s * .8, 1.6, 1.62, .27); b.box(.17, .08, .07, s * .8, 1.65, 1.98, 'g', { bevel: 0 });
      /* lamps in the shoulders, side seams, grab rails, tail */
      beam(b, s * 1.31, f(2.62) + .07, 2.62, .08); b.box(.05, .1, .06, s * 1.31, f(2.62), 2.56, 'd', { bevel: 0 });
      for (const z of [1.2, -.35, -1.85]) b.box(.012, .5, .022, s * 1.563, 1.32, z, 'k', { bevel: 0 }); for (const z of [.4, -2.5]) for (const y of [1.18, 1.46]) b.box(.03, .05, .1, s * 1.575, y, z, 'd', { bevel: 0 }); b.box(.02, .05, 5.3, s * 1.565, 1.06, -.55, PD, { bevel: 0 });
      /* stern: outlet of the exhaust over each track, mudguard box, water jet with its flap, lamps */
      chunk(b, side(s, [[.74, .98, -3.34], [1.52, .98, -3.34], [.74, 1.24, -3.34], [1.52, 1.24, -3.34], [.74, .98, -3.5], [1.52, .98, -3.5], [.74, 1.24, -3.44], [1.52, 1.24, -3.44]]), 'p', .015); b.box(.66, .15, .03, s * 1.13, 1.13, -3.475, 'k', { rx: -.23, bevel: 0 }); for (const k of [-.17, .17]) b.box(.03, .16, .035, s * 1.13 + k, 1.13, -3.478, 'p', { rx: -.23, bevel: 0 });
      chunk(b, side(s, [[1.02, .98, -3.3], [1.53, .98, -3.3], [1.02, .62, -3.38], [1.53, .62, -3.38], [1.02, .98, -3.48], [1.53, .98, -3.48], [1.02, .62, -3.56], [1.53, .62, -3.56]]), PD, .02);
      b.lathe([[.2, -.02], [.23, -.02], [.23, .12], [.2, .12]], s * .72, .8, -3.4, 'd', { rx: PI, seg: 16, crease: .5 }); b.cyl(.2, .02, s * .72, .8, -3.4, 'k', { rx: HP, seg: 14 }); chunk(b, side(s, [[.5, .8, -3.5], [.94, .8, -3.5], [.56, .62, -3.5], [.88, .62, -3.5], [.5, .8, -3.54], [.94, .8, -3.54], [.56, .62, -3.54], [.88, .62, -3.54]]), PD, .01);
      tail(b, s * 1.4, 1.46, -3.38, .1); for (const k of [0, .12]) b.box(.05, .34, .04, s * (1.02 + k), 1.4, -3.37, PD, { bevel: 0 }); hook(b, s * .42, .7, -3.4);
      /* cooling air: a big dark mesh in each rear corner of the deck, visible from any height */
      b.box(.86, .03, .98, s * 1.02, 1.602, -2.72, MESH, { bevel: 0 }); for (const k of [-.5, .5]) b.box(.92, .05, .05, s * 1.02, 1.615, -2.72 + k, 'p', { bevel: 0 }); for (const k of [-.44, .44]) b.box(.05, .05, 1.05, s * 1.02 + k, 1.615, -2.72, 'p', { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.82, .012, .02, s * 1.02, 1.622, -3.1 + i * .152, PDD, { bevel: 0 });
      b.box(.5, .035, .34, s * 1.2, 1.61, -1.55, PD, { bevel: .01 }); });
    /* access panels of the engine deck and tail door */
    for (const [x, z, w, d] of [[0, -2.75, 1.02, 1.0], [0, -1.8, 1.7, .7]]) { b.box(w, .02, d, x, 1.606, z, PD, { bevel: 0 }); } flash(b, .86, .8, 0, 1.612, -2.75);
    for (const y of [.86, 1.42]) b.box(1.1, .025, .03, .06, y, -3.375, 'k', { bevel: 0 }); for (const x of [-.5, .62]) b.box(.025, .56, .03, x, 1.14, -3.375, 'k', { bevel: 0 }); for (const y of [1.0, 1.3]) b.box(.12, .05, .05, .68, y, -3.38, 'd', { bevel: 0 });
    cable(b, [[1.6, 1.38, 2.1], [1.6, 1.5, 1.5], [1.6, 1.44, .7], [1.6, 1.34, .62], [1.6, 1.3, .8], [1.6, 1.26, 1.5], [1.6, 1.22, 2.1]], .02);
    /* turret */
    const Y = 1.6, T = 0; b.part('turret', [0, Y, T]); b.lathe([[1.14, 0], [1.14, .05]], 0, Y - .005, T, 'k', { axis: 'y', seg: 28 });
    /* welded wedge: one flat cheek a side from the gun back to the widest point, upright flanks behind it, roof sloping to the gun */
    const cheek = (y, z) => { const u = (1.34 - z) / 1.5; return .38 + u * .84 - (y - .04) * .52; };
    blk(b, [[cheek(.04, 1.34), Y + .04, 1.34], [cheek(.04, -.16), Y + .04, -.16], [1.14, Y + .04, -1.24], [cheek(.42, 1.22) + .06, Y + .4, 1.22], [cheek(.7, .56), Y + .7, .56], [cheek(.7, -.32), Y + .7, -.32], [.82, Y + .7, -1.2]], 'p', .022);
    /* rounded shroud over the cradle, seam where nose and body are welded */
    blk(b, [[.3, Y + .1, 1.36], [.3, Y + .44, 1.34], [.24, Y + .56, 1.0], [.24, Y + .74, .5], [.3, Y + .1, .6]], 'p', .05); S2(s => rod(b, [s * .5, Y + .1, 1.3], [s * .42, Y + .7, .6], .014, .014, 'k'));
    S2(s => {
      /* boxes round the rear corners, grab rail below, smoke tubes in threes aimed back */
      chunk(b, side(s, [[.62, Y + .33, -1.12], [1.24, Y + .33, -.74], [.62, Y + .33, -1.4], [1.1, Y + .33, -1.4], [1.24, Y + .33, -1.16], [.62, Y + .62, -1.12], [1.2, Y + .62, -.74], [.62, Y + .62, -1.4], [1.06, Y + .62, -1.4], [1.2, Y + .62, -1.16]]), 'p', .025); b.box(.4, .02, .012, s * .84, Y + .55, -1.403, 'k', { bevel: 0 }); for (const x of [.74, .96]) b.box(.05, .06, .03, s * x, Y + .52, -1.405, 'd', { bevel: 0 });
      rod(b, [s * 1.19, Y + .26, .35], [s * 1.23, Y + .26, -.05], .022); b.box(.44, .1, .1, s * .36, Y + .42, -1.36, 'd', { bevel: 0 }); for (const k of [-.14, 0, .14]) { const e = { rx: -.72, seg: 10 }; b.cyl(.062, .32, s * .36 + k, Y + .52, -1.44, PD, e); b.cyl(.05, .33, s * .36 + k, Y + .521, -1.442, 'k', e); }
      flash(b, .4, .3, s * .98, Y + .615, -1.08, { ry: s * .02 }); });
    tarp(b, 0, Y + .82, -1.12, 1.75, .165); b.lathe([[.001, -.05], [.1, -.05], [.1, .05], [.001, .05]], .12, Y + .9, -1.36, 'd', { seg: 12, crease: .5 }); b.cyl(.085, .02, .12, Y + .9, -1.415, LAMP, { rx: HP, seg: 12 });
    /* roof: commander's cupola on the right carrying the tall sight, gunner's hatch and sight on the left, wind mast */
    b.lathe([[.4, 0], [.4, .07], [.35, .1], [.33, .17], [.001, .17]], -.4, Y + .69, -.42, 'p', { axis: 'y', seg: 20, crease: .5 }); lid(b, -.4, Y + .85, -.5, .24); for (let i = 0; i < 7; i++) { const a = 1.0 + i * .72; b.box(.14, .08, .05, -.4 + Math.sin(a) * .36, Y + .81, -.42 + Math.cos(a) * .36, 'g', { ry: a, bevel: 0 }); }
    bx(b, .34, .16, .34, -.4, Y + .87, -.1, PD, .025); eye(b, -.4, Y + 1.03, -.12, .32, .26, .38, { gl: LENS }); lid(b, .42, Y + .7, -.42, .27); eye(b, .46, Y + .8, .1, .38, .26, .42, { gl: LENS }); bx(b, .2, .2, .22, .74, Y + .7, -.12, PD, .02); b.box(.13, .1, .02, .74, Y + .74, -.005, 'g', { bevel: 0 });
    b.cyl(.05, .3, .02, Y + .83, -.72, 'd', { seg: 8 }); b.cyl(.03, .3, .02, Y + 1.1, -.72, 'd', { seg: 6 }); S2(s => whip(b, s * .66, Y + .69, -1.12, 2.1));
    /* gun: canvas boot, fume extractor two thirds out, muzzle 6.3 m ahead of the ring */
    cannon(b, .078, 5.4, Y + .28, .92, { m: [.46, .42, .5], mc: BOOT, col: RG, ev: [.52, .665], sl: [[.13, .518], [.667, .84], [.86, .985]], rc: .4 }); b.lathe([[.17, .42], [.2, .52], [.17, .6], [.19, .68], [.15, .76], [.12, .78]], 0, Y + .28, .92, BOOT, { seg: 16, crease: .9, rough: .95 });
    /* airborne paint as on the parade machines: sand over bow, turret front and a rear corner, crossed by near-black slashes */
    const { sin, abs, min, max } = Math;
    bands(b, 0x4d5b41, [
      [0xa39565, (x, y, z) => max((z - 1.75 + .3 * sin(x * 1.9 + .6)) * .9, min(-1.5 - z + .25 * sin(x * 2.3), x + .2 + .2 * sin(z * 3)) * .9)],
      [0x26292a, (x, y, z) => max(.3 - abs(x * .62 + (z - 2.75) * .72 - .1 + .12 * sin(z * 3 + y * 2)), .52 - abs(z * .85 + x * .35 - .25 + .15 * sin(x * 3)), .22 - abs(z * .6 - x * .7 + 2.3 + .1 * sin(y * 5)))],
    ], ['body']);
    bands(b, 0x4d5b41, [
      [0xa39565, (x, y, z) => max((z - .42 + .16 * sin(x * 4 + 1)) * .9, min(-.35 - z, -.12 - x + .15 * sin(z * 4)) * .9)],
      [0x26292a, (x, y, z) => .24 - abs(z * .75 - x * .5 - .05 + .1 * sin(y * 6 + x * 2))],
    ], ['turret']); b.part('barrel'); b.lathe([[.1, 0], [.135, .01], [.135, .34], [.1, .35]], 0, Y + .28, 3.94, flat(0xa39565, .1, .7), { seg: 14, crease: .9 });
    b.meta.mh = 2.75; lifts(b, K, [[1.45, 1.66, 2.0], [1.45, 1.66, -3.2]]); grow(b, K);
  },
});
