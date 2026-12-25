/* Machines flown in to a reinforcement pad: Russia, China, North Korea. Drawn in real metres from photographs and published
   sizes, scaled once by the last line. +z is forward, the crew's right is -X. meta.lift holds the four sling points. */
import { HP, PI } from '../util.js';
import { TANK, IFV } from './armor.js';
import { TRUCK } from './wheeled.js';
import { TAU, PD, PDD, IRON, LENS, LAMP, S2, side, flash, flat, chunk, blk, bx, trk, lid, eye, beam, tail, hook, whip, cable, cannon, pane, grow, rod } from './east_kit.js';
import { S } from '../kit.js';
import { bands, block, lifts } from './bands.js';
import { sitter } from './west_kit.js';

const K = .79, RG = flat(0x5d6a4f, .5, .3), TARP = [0x8d8064, 0, 0, 0, 0, .98], BOOT = [0x2b2e29, 0, 0, 0, 0, .95], MESH = [0x1b1d1c, 0, 0, .3, 0, .85];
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
      [0xb9ad86, (x, y, z) => max((z - 1.75 + .3 * sin(x * 1.9 + .6)) * .9, min(-1.5 - z + .25 * sin(x * 2.3), x + .2 + .2 * sin(z * 3)) * .9)],
      [0x26292a, (x, y, z) => max(.3 - abs(x * .62 + (z - 2.75) * .72 - .1 + .12 * sin(z * 3 + y * 2)), .52 - abs(z * .85 + x * .35 - .25 + .15 * sin(x * 3)), .22 - abs(z * .6 - x * .7 + 2.3 + .1 * sin(y * 5)))],
    ], ['body']);
    bands(b, 0x4d5b41, [
      [0xb9ad86, (x, y, z) => max((z - .42 + .16 * sin(x * 4 + 1)) * .9, min(-.35 - z, -.12 - x + .15 * sin(z * 4)) * .9)],
      [0x26292a, (x, y, z) => .24 - abs(z * .75 - x * .5 - .05 + .1 * sin(y * 6 + x * 2))],
    ], ['turret']); b.part('barrel'); b.lathe([[.1, 0], [.135, .01], [.135, .34], [.1, .35]], 0, Y + .28, 3.94, flat(0xb9ad86, .1, .7), { seg: 14, crease: .9 });
    b.meta.mh = 2.75; lifts(b, K, [[1.45, 1.66, 2.0], [1.45, 1.66, -3.2]]); grow(b, K);
  },
});

const CLOTH = [0xb2b3a6, 0, 0, 0, 0, .98], NET = [0x55584d, 0, 0, 0, 0, .95], RING = [0xd6d6cc, 0, 0, 0, 0, .8];
/* cargo parachute packed into a round bale along Z, in its net */
const bale = (b, x, y, z, r, l) => {
  const n = 12, st = []; for (let i = 0; i <= n; i++) { const t = i / n, e = Math.min(1, .55 + 1.5 * Math.sin(PI * t)), j = i % 3 === 0 ? .96 : 1.02; st.push({ at: -l / 2 + l * t, pts: S.sup(r * 2 * e * j, r * 2 * e * j, 2.7, 0, 0, 12) }); }
  b.loft(st, x, y, z, CLOTH, { axis: 'z', crease: .5, rough: 1 }); for (const k of [-.3, 0, .3]) b.lathe([[r * .99, -.022], [r * 1.05, -.016], [r * 1.05, .016], [r * .99, .022]], x, y, z + k * l, NET, { axis: 'z', seg: 12 });
  for (let i = 0; i < 4; i++) { const a = PI * (.08 + i * .28); b.box(.04, .014, l * .8, x + Math.cos(a) * r * 1.03, y + Math.sin(a) * r * 1.03, z, NET, { rz: a - HP, bevel: 0 }); }
};

Object.assign(IFV, {
  /* ZBD-03: 5.6 x 2.6 x 2.2 m, measured off a side view with the 0.86 m missile as the yardstick. High straight flank flaring out over the
     tail, long plain bow, five wheels standing apart, small faceted turret behind the middle; four parachute bales on the rack at the back */
  zbd03(b) {
    shift(b, .1, () => trk(b, 2.18, 5.2, .92, 5, .38, { r: .255, fd: 1, zs: [1.66, .9, .1, -.74, -1.64] }));
    S2(s => { for (const z of [1.3, -.29, -1.17]) b.cyl(.09, .16, s * 1.06, .8, z, PDD, { rz: HP, seg: 10 }); for (const z of [1.76, 1.0, .2, -.64, -1.54]) { chunk(b, side(s, [[.86, .5, z], [.96, .5, z], [.86, .26, z - .3], [.96, .26, z - .3], [.86, .62, z + .02], [.96, .62, z + .02]]), PDD, .01); } });
    blk(b, [[.86, 1.0, 2.62], [.86, .5, 2.1], [.86, .4, 1.8], [.86, .4, -2.2], [.86, .7, -2.5], [.86, 1.0, -2.5]], 'p', .02);
    /* hull: flank to the shoulder, long glacis, pointed nose between the tracks; mudguards kicked up at the tail */
    const g = z => 1.74 - (z - 1.42) * .46; blk(b, [[1.3, .9, -2.5], [1.3, 1.66, -2.5], [1.2, 1.74, -2.48], [1.3, 1.66, 1.45], [1.2, 1.74, 1.42], [1.3, .9, 2.3], [1.3, g(2.32) - .06, 2.32], [1.12, .98, 2.7], [1.12, g(2.74), 2.74]], 'p', .025);
    S2(s => {
      chunk(b, side(s, [[.86, 1.14, -2.48], [1.3, 1.14, -2.48], [.86, .9, -2.48], [1.3, .9, -2.48], [.86, .8, -2.82], [1.3, .8, -2.82], [.86, .86, -2.82], [1.3, .86, -2.82]]), 'p', .015); chunk(b, side(s, [[.9, .9, 2.25], [1.3, .9, 2.25], [.9, 1.16, 2.25], [1.3, 1.16, 2.25], [.9, .82, 2.78], [1.28, .82, 2.78], [.9, .88, 2.8], [1.28, .88, 2.8]]), 'p', .015);
      for (const y of [.99, 1.06, 1.13]) b.box(.03, .022, 4.3, s * 1.3, y, -.2, PD, { bevel: 0 }); b.box(.02, .13, .2, s * 1.305, 1.6, -1.82, 'k', { bevel: 0 }); for (const z of [-.35, 1.05]) b.box(.05, .14, .13, s * 1.31, 1.6, z, [0x9a937c, 0, 0, .1, 0, .6], { bevel: 0 });
      for (const z of [.2, -1.35]) b.box(.012, .5, .02, s * 1.303, 1.42, z, 'k', { bevel: 0 }); beam(b, s * 1.02, g(2.36) + .1, 2.36, .085); b.box(.06, .12, .06, s * 1.02, g(2.36) + .02, 2.3, 'd', { bevel: 0 }); for (const y of [0, .16]) rod(b, [s * .84, g(2.42) + .02 + y, 2.42], [s * 1.2, g(2.42) + .02 + y, 2.42], .025, .025, 'd');
      hook(b, s * .5, .7, 2.52); hook(b, s * .5, .72, -2.54); tail(b, s * 1.12, 1.5, -2.52, .12); rod(b, [s * 1.22, 1.78, .3], [s * 1.22, 1.78, 1.2], .02, .02, 'd'); lid(b, s * .72, 1.74, .98, .27); for (const k of [-.2, 0, .2]) b.box(.13, .07, .06, s * .72 + k, 1.785, 1.36, 'g', { bevel: 0 });
    });
    /* bow: folded wave board, engine hatch, louvres on the right, driver's scopes */
    const rx = .43; b.box(1.9, .03, .42, 0, g(2.42) + .012, 2.42, PD, { rx, bevel: 0 }); b.box(.8, .02, .5, .1, g(1.86) + .008, 1.86, PD, { rx, bevel: 0 }); b.box(.5, .03, .5, -.7, g(1.86) + .008, 1.86, MESH, { rx, bevel: 0 }); for (let i = 0; i < 5; i++) b.box(.48, .014, .03, -.7, g(1.68 + i * .09) + .03, 1.68 + i * .09, PDD, { rx, bevel: 0 }); b.box(.32, .1, .5, -1.02, 1.79, .3, IRON, { bevel: .02 }); b.box(.3, .08, .02, -1.02, 1.8, .04, 'k', { bevel: 0 });
    /* back: door, rack of bent tube, the bales on it */
    b.box(.9, .84, .04, .1, 1.2, -2.52, 'p', { bevel: .015 }); b.box(.94, .02, .03, .1, 1.63, -2.53, 'k', { bevel: 0 }); b.box(.16, .04, .06, .4, 1.2, -2.55, 'm', { bevel: 0 });
    S2(s => { rod(b, [s * 1.16, 1.82, -1.2], [s * 1.16, 1.82, -2.72], .035, .035, 'd'); rod(b, [s * .1, 1.82, -1.2], [s * .1, 1.82, -2.72], .03, .03, 'd'); for (const z of [-1.3, -2.4]) b.box(.04, .1, .04, s * 1.16, 1.78, z, 'd', { bevel: 0 }); bale(b, s * .29, 2.05, -1.86, .245, 1.12); bale(b, s * .85, 2.05, -1.86, .245, 1.12); }); for (const z of [-1.25, -2.7]) rod(b, [-1.18, 1.82, z], [1.18, 1.82, z], .035, .035, 'd');
    flash(b, 1.5, .5, 0, 1.745, .46); whip(b, 1.08, 1.74, -.9, 1.8); whip(b, -1.08, 1.74, -.75, 1.5);
    /* turret */
    const T = -.12, Z = -.5; b.part('turret', [T, 1.74, Z]); const t = (P, col, c = .02) => chunk(b, P.flatMap(([x, y, z]) => [[T + x, y, Z + z], [T - x, y, Z + z]]), col, c);
    b.lathe([[.8, 0], [.82, .05], [.78, .08]], T, 1.73, Z, 'd', { axis: 'y', seg: 22 }); t([[.74, 1.78, -.4], [.42, 1.78, -.72], [.74, 1.78, .2], [.36, 1.78, .66], [.34, 1.98, .82], [.56, 2.2, -.3], [.34, 2.2, -.56], [.52, 2.2, .14], [.34, 2.2, .24]], 'p');
    lid(b, T + .2, 2.2, Z - .14, .24); eye(b, T - .24, 2.27, Z + .1, .2, .15, .2, { gl: LENS }); b.box(.34, .03, .3, T - .24, 2.205, Z - .2, 't', { bevel: 0 });
    S2(s => { for (let i = 0; i < 4; i++) { const e = { rx: .62, rz: -s * .34, seg: 9 }, p = [T + s * (.7 - i * .035), 2.02, Z + .02 + i * .13]; b.cyl(.052, .27, ...p, 'd', e); b.cyl(.038, .276, ...p, 'k', e); } chunk(b, [[.62, 1.86, -.04], [.7, 1.86, -.04], [.52, 1.86, .5], [.6, 1.86, .5], [.6, 2.0, -.04], [.5, 2.0, .5]].map(([x, y, z]) => [T + s * x, y, Z + z]), 'd', .01); });
    /* wire-guided missile on its rail, 0.86 m: white body, red nose, four swept fins */
    { const x = T + .06, y = 2.47, z = Z - .22; b.box(.05, .03, .8, x, y - .1, z + .1, 'd', { bevel: 0 }); for (const k of [-.12, .24]) b.box(.05, .2, .05, x, y - .2, z + k, 'd', { bevel: 0 }); b.lathe([[.001, 0], [.06, .01], [.06, .56], [.052, .6], [.048, .72], [.03, .82], [.001, .86]], x, y, z - .28, [0xdeded6, 0, 0, .1, 0, .5], { seg: 12, crease: .5 }); b.lathe([[.05, .7], [.046, .735], [.031, .825], [.001, .866]], x, y, z - .28, [0xa8281e, 0, 0, .1, 0, .5], { seg: 12, crease: .5 }); for (let i = 0; i < 4; i++) { const a = i * HP + .78; b.box(.012, .13, .2, x + Math.sin(a) * .11, y + Math.cos(a) * .11, z - .14, [0xdeded6, 0, 0, .1, 0, .5], { rz: -a, bevel: 0 }); } }
    b.part('barrel', [T, 2.0, Z + .5], 'turret'); blk(b, [[.13, -.1, .02], [.13, .1, .02], [.08, .07, .42], [.08, -.07, .42]], 'p', .015, { x: T, y: 2.0, z: Z + .5 }); b.lathe([[.045, .3], [.045, .62], [.03, .66], [.026, 1.72], [.042, 1.74], [.042, 1.86], [.024, 1.87]], T, 2.0, Z + .5, IRON, { seg: 10, crease: .5 }); b.lathe([[.018, .3], [.018, 1.05], [.026, 1.06], [.026, 1.16]], T, 1.93, Z + .5, IRON, { seg: 8 });
    b.meta.muzzle = [T, 2.0, Z + 2.38]; b.meta.recoil = .12; b.meta.elev = .24; b.meta.mh = 2.7;
    /* stepped paint of the airborne corps. Its blue would pass for a team colour here, so slate stands for it */
    const pale = [], tan = [], q = (l, z0, z1, y0, y1) => { for (const s of [-1, 1]) l.push(block(s > 0 ? 1.1 : -1.5, s > 0 ? 1.5 : -1.1, y0, y1, z0, z1)); }, r = (l, x0, x1, z0, z1) => l.push(block(x0, x1, 1.0, 3, z0, z1));
    q(pale, -2.2, -1.82, 1.34, 1.9); q(pale, -1.92, -1.46, 1.2, 1.44); q(pale, -2.6, -2.05, .8, 1.16); q(pale, -1.32, -.95, .8, 1.3); q(pale, -1.05, -.66, .8, 1.06); q(pale, .5, .82, .98, 1.56); q(pale, .7, 1.06, 1.2, 1.44); q(pale, 1.46, 1.76, 1.3, 1.6); q(pale, 2.2, 2.9, .7, 1.12); q(pale, 1.9, 2.3, .8, .98);
    q(tan, -1.32, -1.0, 1.42, 1.66); q(tan, -.4, -.08, .8, 1.02); q(tan, 1.3, 1.62, .8, 1.08); q(tan, 1.92, 2.2, 1.16, 1.36); q(tan, -2.6, -2.36, 1.36, 1.6);
    r(pale, -1.4, -.7, 1.02, 1.42); r(pale, -.86, -.3, 1.36, 1.72); r(pale, .5, 1.4, 1.62, 2.02); r(pale, .1, .66, 1.96, 2.3); r(pale, -1.2, -.5, 2.24, 2.6); r(pale, .9, 1.4, .3, .8); r(pale, -1.4, -.8, -.75, -.3); r(tan, -.2, .3, 1.5, 1.78); r(tan, .7, 1.1, 2.3, 2.6); r(tan, -1.1, -.75, 1.78, 2.06); r(tan, .5, .84, .78, 1.1);
    const f = [...pale.map(v => [0xb4beb4, v]), ...tan.map(v => [0x8c6a34, v])]; bands(b, 0x47534f, f, ['body']); bands(b, 0x47534f, [[0xb4beb4, block(T + .2, T + 1, 1.7, 2.4, Z - .45, Z + .08)], [0xb4beb4, block(T - .5, T + .02, 1.7, 2.4, Z + .3, Z + .62)], [0x8c6a34, block(T - 1, T - .4, 1.7, 2.12, Z - .3, Z - .02)]], ['turret', 'barrel']);
    lifts(b, K, [[1.0, 1.74, 1.5], [1.16, 1.82, -2.5]]); grow(b, K);
  },
});

Object.assign(TRUCK, {
  /* Kumsong tractor of the Red Guards with its rocket trailer, 9.1 m over all: glazed cab between tall lugged rear wheels, falling bonnet,
     four-wheeled trailer with railings; thirty 122 mm tubes in two banks of three by five, lying forward at the height of the cab */
  tractor122(b) {
    const G = 'p', wheel = (x, y, z, r, w, n) => {
      const s = Math.sign(x), a = s * w * .5; b.lathe([[r * .56, -w / 2], [r * .86, -w / 2], [r * .93, -w * .4], [r * .93, w * .4], [r * .86, w / 2], [r * .56, w / 2]], x, y, z, [0x1d1d1b, 0, 0, 0, 0, .95], { axis: 'x', seg: 22, crease: .6 });
      for (let i = 0; i < n; i++) for (const k of [-1, 1]) { const q = (i + (k > 0 ? .5 : 0)) * TAU / n; b.box(w * .54, r * .085, r * .075, x + k * w * .23, y + Math.sin(q) * r * .955, z + Math.cos(q) * r * .955, [0x1d1d1b, 0, 0, 0, 0, .95], { rx: -q, ry: k * .5, bevel: 0 }); }
      b.lathe([[.001, .3], [r * .14, .3], [r * .17, .1], [r * .34, -.05], [r * .5, .12], [r * .57, .4], [r * .57, -.2]].map(([q, d]) => [q, d * a]), x + a * .6, y, z, G, { axis: 'x', seg: 18, crease: .5 }); b.lathe([[r * .56, .012 * s], [r * .64, .014 * s], [r * .64, -.02 * s], [r * .56, -.02 * s]], x + a, y, z, RING, { axis: 'x', seg: 22, crease: .3 });
      for (let i = 0; i < 6; i++) { const q = i * TAU / 6; b.cyl(.022, .04, x + a * .72, y + Math.sin(q) * r * .24, z + Math.cos(q) * r * .24, 'm', { rz: HP, seg: 6 }); }
    };
    S2(s => { wheel(s * .84, .84, 1.42, .84, .46, 12); wheel(s * .8, .61, 3.86, .61, .34, 11); wheel(s * .86, .47, -.55, .47, .25, 12); wheel(s * .86, .47, -3.5, .47, .25, 12); });
    /* tractor: castings, bonnet, lamps in its cheeks */
    b.cyl(.13, 1.3, 0, .84, 1.42, 'd', { rz: HP, seg: 10 }); b.cyl(.08, 1.4, 0, .61, 3.86, 'd', { rz: HP, seg: 8 }); blk(b, [[.24, .52, .95], [.24, .98, .95], [.2, .52, 4.1], [.2, .9, 4.1]], 'd', .04); blk(b, [[.3, .46, 4.1], [.3, .84, 4.1], [.26, .5, 4.52], [.26, .8, 4.52]], 'd', .03);
    blk(b, [[.4, .92, 2.3], [.42, 1.5, 2.3], [.3, 1.72, 2.3], [.38, .9, 4.2], [.37, 1.3, 4.4], [.24, 1.45, 4.3], [.3, .86, 4.52], [.28, 1.22, 4.62], [.36, 1.56, 3.3], [.26, 1.69, 3.3]], G, .035); S2(s => { b.box(.02, .36, .9, s * .405, 1.14, 3.45, MESH, { ry: -s * .012, bevel: 0 }); for (let i = 0; i < 5; i++) b.box(.02, .02, .86, s * .412, 1.0 + i * .07, 3.45, G, { ry: -s * .012, bevel: 0 }); b.box(.13, .09, .05, s * .2, 1.27, 4.58, LAMP, { rx: -.35, ry: s * .2, bevel: 0 }); }); b.box(.4, .28, .03, 0, 1.03, 4.595, MESH, { rx: -.05, bevel: 0 });
    /* cab */
    blk(b, [[.74, .98, 1.86], [.74, .98, 2.34], [.76, 1.5, 2.36], [.76, 1.5, .98], [.52, .98, .98], [.52, .98, 1.8]], G, .025); blk(b, [[.86, 2.62, .8], [.88, 2.68, .78], [.8, 2.82, .9], [.86, 2.62, 2.56], [.88, 2.68, 2.58], [.8, 2.8, 2.42]], G, .03); b.box(1.24, .03, 1.1, 0, 2.825, 1.64, 't', { bevel: 0 });
    S2(s => {
      const c = (x, y, z) => [s * x, y, z]; for (const [p, q] of [[c(.74, 1.48, 2.34), c(.76, 2.64, 2.3)], [c(.74, 1.48, 1.0), c(.76, 2.64, .96)], [c(.75, 1.48, 1.74), c(.77, 2.64, 1.72)]]) rod(b, p, q, .06, .06, G);
      pane(b, [c(.755, 1.54, 2.26), c(.755, 1.54, 1.8), c(.775, 2.58, 1.78), c(.775, 2.58, 2.24)], .012, 'g', [s, 0, 0]); pane(b, [c(.755, 1.54, 1.68), c(.755, 1.54, 1.06), c(.775, 2.58, 1.02), c(.775, 2.58, 1.66)], .012, 'g', [s, 0, 0]);
      pane(b, [c(.03, 1.54, 2.35), c(.68, 1.54, 2.35), c(.68, 2.58, 2.31), c(.03, 2.58, 2.31)], .012, 'g', [0, 0, 1]); pane(b, [c(.03, 1.54, .98), c(.68, 1.54, .98), c(.68, 2.58, .95), c(.03, 2.58, .95)], .012, 'g', [0, 0, -1]);
      /* mudguards standing over the tall wheels, steps, mirrors on long arms, roof lamps */
      const R = .93; for (let i = 0; i < 7; i++) { const a = -1.25 + i * .37; b.box(.56, .035, R * .385, s * .84, .84 + Math.cos(a) * R, 1.42 + Math.sin(a) * R, G, { rx: a, bevel: 0 }); } chunk(b, side(s, [[.56, .9, .62], [.6, .9, .62], [.56, 1.7, 1.0], [.6, 1.7, 1.0], [.56, 1.77, 1.5], [.6, 1.77, 1.5], [.56, 1.5, 2.1], [.6, 1.5, 2.1], [.56, .98, 2.3], [.6, .98, 2.3]]), G, .01);
      for (const y of [.42, .68]) b.box(.3, .03, .2, s * .66, y, 2.36, 'd', { bevel: 0 }); rod(b, [s * .8, .4, 2.46], [s * .76, 1.0, 2.4], .03, .03, 'd'); b.tube([[s * .8, 2.5, 2.36], [s * 1.02, 2.45, 2.66], [s * 1.02, 1.9, 2.7]], .014, 'd', { seg: 5, n: 6 }); b.box(.16, .3, .04, s * 1.02, 2.12, 2.7, 'k', { bevel: .01 }); for (const x of [.44, .62]) b.box(.13, .09, .05, s * x, 2.73, 2.585, LAMP, { bevel: 0 }); b.box(.08, .12, .04, s * .9, 1.5, .62, [0x9c2018, 0, 0, 0, .1, .4], { bevel: 0 });
    });
    b.cyl(.065, .7, -.56, 1.3, 2.52, 'k', { seg: 10 }); b.cyl(.04, 1.2, -.56, 2.2, 2.52, 'k', { seg: 8 }); b.box(.05, .1, .05, -.56, 2.84, 2.54, 'k', { rx: .5, bevel: 0 }); sitter(b, 0, 1.52, 1.5, 0x5a5630, 0x4a4628, [.3, .4], { hat: 0x5a5630 });
    /* drawbar and trailer: frame, turntable axle, slab with cut corners, lockers, railings */
    rod(b, [0, .62, .92], [0, .6, -.3], .1, .12, 'd'); S2(s => { rod(b, [s * .03, .6, .3], [s * .5, .6, -.4], .07, .07, 'd'); b.box(.12, .16, 4.3, s * .46, .92, -2.0, 'd', { bevel: .01 }); for (const z of [-.55, -3.5]) { b.cyl(.06, 1.5, 0, .47, z, 'd', { rz: HP, seg: 8 }); b.box(.09, .1, .7, s * .56, .7, z, IRON, { bevel: 0 }); } }); b.lathe([[.34, 0], [.38, .02], [.38, .08], [.34, .1]], 0, .74, -.55, 'd', { axis: 'y', seg: 18 });
    blk(b, [[.62, 1.0, .12], [1.08, 1.0, -.42], [1.08, 1.0, -4.18], [.62, 1.2, .14], [1.1, 1.2, -.4], [1.1, 1.2, -4.2]], G, .02); b.box(2.0, .02, 3.6, 0, 1.21, -2.2, PDD, { bevel: 0 });
    S2(s => {
      for (const [z, l] of [[-1.5, .7], [-2.5, .8]]) { b.box(.3, .3, l, s * .9, .86, z, G, { bevel: .015 }); b.box(.012, .02, l - .06, s * 1.056, .94, z, 'k', { bevel: 0 }); } b.box(.46, .4, .62, s * .8, 1.42, -.66, G, { bevel: .02 }); b.box(.48, .02, .64, s * .8, 1.56, -.66, 'k', { bevel: 0 });
      const P = [[1.06, -.98], [1.06, -4.16], [.2, -4.16]]; for (const y of [1.46, 1.7]) for (let i = 0; i < 2; i++) rod(b, [s * P[i][0], y, P[i][1]], [s * P[i + 1][0], y, P[i + 1][1]], .028, .028, G); for (let z = -.98; z > -4.2; z -= .53) b.box(.03, .5, .03, s * 1.06, 1.45, z, G, { bevel: 0 }); tail(b, s * .92, 1.06, -4.2, .16); rod(b, [s * .8, .52, -4.05], [s * .8, 1.0, -4.05], .07, .07, 'd'); b.cyl(.14, .04, s * .8, .5, -4.05, 'd', { seg: 10 });
    });
    /* launcher on its ring */
    b.part('turret', [0, 1.2, -2.85]); b.lathe([[.62, 0], [.66, .02], [.66, .1], [.5, .14], [.001, .14]], 0, 1.2, -2.85, 'd', { axis: 'y', seg: 22, crease: .4 }); S2(s => chunk(b, side(s, [[.1, 1.3, -2.45], [.17, 1.3, -2.45], [.1, 1.3, -3.3], [.17, 1.3, -3.3], [.1, 2.02, -2.95], [.17, 2.02, -2.95], [.1, 2.02, -3.2], [.17, 2.02, -3.2]]), G, .012)); b.cyl(.05, .5, 0, 1.55, -2.5, 'm', { rx: .5, seg: 8 });
    b.part('barrel', [0, 1.9, -3.08], 'turret'); const y0 = 1.62, d = .168, z0 = -4.25, L = 3.0, TUBE = [0x46542c, 0, 0, .25, 0, .55];
    S2(s => {
      for (let i = 0; i < 3; i++) for (let j = 0; j < 5; j++) { const x = s * (.25 + i * d), y = y0 + j * d, out = i === 0 || i === 2 || j === 0 || j === 4; if (out) b.lathe([[.074, 0], [.074, L - .02], [.062, L], [.06, L - .12]], x, y, z0, TUBE, { seg: 9, crease: .5 }); else b.lathe([[.074, L - .06], [.062, L], [.06, L - .1]], x, y, z0, TUBE, { seg: 9, crease: .5 }); b.cyl(.061, .01, x, y, z0 + L - .1, 'k', { rx: HP, seg: 9 }); b.cyl(.05, .01, x, y, z0 + L - .06, [0x6a6f60, 0, 0, .3, 0, .5], { rx: HP, seg: 8 }); }
      const x = s * (.25 + d), h = 4 * d, y = y0 + h / 2; for (const z of [-3.95, -2.9, -1.75]) { for (const k of [-1, 1]) { b.box(3 * d + .08, .05, .07, x, y + k * (h / 2 + .1), z, G, { bevel: 0 }); b.box(.05, h + .25, .07, x + k * 1.6 * d, y, z, G, { bevel: 0 }); } }
      b.box(3 * d + .12, h + .3, .04, x, y, z0 - .03, G, { bevel: .01 }); for (let i = 0; i < 3; i++) for (const k of [-1, 1]) b.box(.075, .24, .02, s * (.25 + i * d), y + k * .2, z0 - .05, 'k', { bevel: 0 });
    });
    for (const z of [-3.95, -2.9, -1.75]) b.box(.34, .06, .08, 0, y0 + 4 * d + .1, z, G, { bevel: 0 }); b.box(.3, .4, .5, 0, 1.92, -3.08, 'd', { bevel: .02 }); b.box(1.2, .02, .34, 0, y0 + 4 * d + .14, -3.42, 't', { bevel: 0 });
    b.meta.muzzle = [.42, y0 + 2 * d, z0 + L]; b.meta.muzzle2 = [-.42, y0 + 2 * d, z0 + L]; b.meta.recoil = 0; b.meta.elev = .5; b.meta.mh = 3.1;
    bands(b, 0x5c6e3c, []); lifts(b, .7, [[.8, 2.8, 2.2], [1.06, 1.7, -3.9]]); grow(b, .7);
  },
});
