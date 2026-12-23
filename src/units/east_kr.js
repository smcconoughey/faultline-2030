/* North Korean ground vehicles in real metres, measured from parade and exercise photographs; each is scaled once, as a whole, by
   the last line of its function. Right is -X. */
import { HP, PI } from '../util.js';
import { TANK, IFV, SPG } from './armor.js';
import { TRUCK } from './wheeled.js';
import { frame, PD, PDD, IRON, LENS, LAMP, AMBER, TAU, S2, side, flash, arch, jack, flat, chunk, blk, plate, bx, pipe, trk, tire, lid, cup, eye, smk, deck, vent, beam, tail, hook, whip, cable, kord, cannon, auto, pane, raise, tiles, skirt, onq, tub, grow, rod, bank, slats } from './east_kit.js';

const K = .79, KL = .7, KG = flat(0x5f5c3e, .5, .35), MIS = flat(0x6d7442, .45, .15), SEAL = flat(0xa8582a, .6, .05), WOOD = [0x7d6544, 0, 0, 0, 0, .9];
/* hydraulic ram from p to q; the share rod2 of it is cylinder, the rest bright rod */
export const ram = (b, p, q, r, col = 'p', rod2 = 0) => { const m = p.map((v, i) => v + (q[i] - v) * (rod2 || 1)); b.tube([p, m], r, col, { seg: 9 }); if (rod2) b.tube([m, q], r * .6, 's', { seg: 8 }); };

Object.assign(TANK, {
  /* Pokpung-ho (Songun type): six evenly spaced wheels under rubber skirts, big rounded cast turret, covered searchlight beside the
     gun, twin 14.5 mm behind two shields, a pair of anti-tank tubes next to it and a twin anti-air launcher on a mast behind */
  songun(b) {
    trk(b, 2.76, 6.3, .95, 6, .56, { r: .385, zs: [2.1, 1.26, .42, -.42, -1.26, -2.1] });
    tub(b, { w: 1.66, wi: 1.02, y0: .46, y1: 1.36, fy: 1.12, zb: -3.2, zg: 1.8, zn: 3.2, yn: .84, zf: 2.6 }); lid(b, .32, 1.36, 1.5, .26); for (const k of [-.17, .17]) b.box(.17, .07, .06, .32 + k, 1.41, 1.84, 'g', { bevel: 0 });
    b.box(1.9, .1, .03, 0, 1.33, 2.0, PD, { rx: -.5, bevel: 0 }); bx(b, 1.76, .44, .05, 0, .62, 3.2, PD, .01); cable(b, [[-.96, 1.4, 1.7], [-.86, 1.14, 2.5], [-.3, .95, 3.02], [.4, .96, 3.0], [.86, 1.14, 2.5], [.96, 1.4, 1.7]], .024);
    S2(s => {
      chunk(b, [1.05, 1.7].flatMap(x => [[s * x, 1.35, 2.5], [s * x, 1.08, 2.5], [s * x, 1.31, 2.98], [s * x, 1.02, 3.36], [s * x, .8, 3.38], [s * x, .84, 3.2]]), 'p', .03); for (const k of [-.2, 0, .2]) b.box(.02, .02, .5, s * (1.38 + k), 1.285, 2.98, PD, { rx: .56, bevel: 0 });
      beam(b, s * .86, 1.26, 2.44, .1); hook(b, s * .62, .78, 3.24); tail(b, s * 1.42, 1.16, -3.27); skirt(b, s, 1.67, .8, 1.3, -3.05, 2.52, 5, PD, .035, .01); b.box(.03, .05, 5.6, s * 1.71, 1.3, -.25, 'p', { bevel: 0 });
      for (const [z, d] of [[1.5, 1.2], [.15, 1.3], [-1.3, 1.4], [-2.55, .9]]) { bx(b, .54, .1, d, s * 1.35, 1.4, z, 'p', .025); for (const q of [-.3, .3]) b.box(.05, .05, .08, s * 1.63, 1.42, z + q * d, 'd', { bevel: 0 }); }
      for (const z of [-3.45]) { b.lathe([[.001, -.46], [.24, -.46], [.29, -.42], [.29, .42], [.24, .46], [.001, .46]], s * .56, 1.36, z, PD, { axis: 'x', seg: 14, crease: .5 }); b.box(.05, .4, .3, s * .56, 1.16, -3.28, 'd', { bevel: 0 }); } });
    deck(b, 1.9, .6, 0, 1.37, -2.72, 6); deck(b, 1.5, .34, 0, 1.37, -2.05, 3); b.cyl(.1, 2.5, 0, .96, -3.32, WOOD, { rz: HP, seg: 9 });
    const Y = 1.36, T = .1; b.part('turret', [0, Y, T]); b.lathe([[1.12, 0], [1.12, .06]], 0, Y - .02, T, 'k', { axis: 'y', seg: 24 });
    b.lathe([[1.18, .03], [1.32, .13], [1.34, .28], [1.24, .47], [1.0, .63], [.6, .73], [.001, .76]], 0, Y, T, 'p', { axis: 'y', seg: 34, crease: .9 });
    /* sight ports each side of the gun, gunner's sight box, covered searchlight on its bracket */
    for (const [x, r] of [[-.34, .09], [.42, .12]]) b.lathe([[r * 1.5, 0], [r * 1.5, .16], [r, .18], [.001, .1]], x, Y + .36, T + 1.1, 'p', { seg: 12, crease: .5 });
    eye(b, .56, Y + .78, T + .62, .4, .3, .46, { gl: LENS }); b.box(.1, .34, .1, -.44, Y + .66, T + .66, 'd'); b.lathe([[.001, -.2], [.13, -.18], [.23, -.02], [.25, .1], [.24, .13], [.001, .14]], -.44, Y + .92, T + .74, 'p', { seg: 18, crease: .5 }); rod(b, [-.6, Y + .92, T + .89], [-.28, Y + .92, T + .89], .025, .02, 'd');
    /* commander's station on the left */
    const X = .4, Z = T - .12; cup(b, X, Y + .66, Z - .1, .36, .16); S2(s => bx(b, .34, .52, .04, X + s * .2, Y + 1.22, Z + .42, 'p', .01, { ry: s * .22, rx: -.12 })); bx(b, .34, .2, .5, X, Y + 1.28, Z + .2, 'd', .03); S2(s => b.lathe([[.045, 0], [.045, .5], [.028, .54], [.028, .98], [.042, 1.0], [.042, 1.1], [.02, 1.1]], X + s * .1, Y + 1.32, Z + .4, IRON, { seg: 8, crease: .5 })); bx(b, .2, .22, .36, X - .3, Y + 1.24, Z + .1, PD, .02);
    bx(b, .46, .06, .3, X + .56, Y + .98, Z + .1, 'd', .02); b.cyl(.06, .3, X + .56, Y + .82, Z + .1, 'd', { seg: 8 }); for (const k of [-.11, .11]) { b.lathe([[.001, -.5], [.09, -.5], [.1, -.46], [.1, .5], [.085, .5], [.08, .4], [.001, .4]], X + .56 + k, Y + 1.12, Z + .1, PD, { seg: 12, crease: .5 }); b.cyl(.075, .02, X + .56 + k, Y + 1.12, Z + .52, 'k', { rx: HP, seg: 12 }); } bx(b, .48, .04, .7, X + .56, Y + 1.24, Z + .22, 'p', .01);
    lid(b, -.5, Y + .68, T - .28, .27); b.cyl(.08, .5, -.84, Y + .72, T - .66, PD, { seg: 10 }); whip(b, -.66, Y + .62, T - .8, 1.8);
    /* anti-air mast at the right rear, tubes angled up */
    bx(b, .34, .16, .34, -.98, Y + .5, T - 1.02, 'd', .02); blk(b, [[.09, 0, -.1], [.09, 0, .1], [.07, .8, -.07], [.07, .8, .07]], 'p', .015, { x: -.98, y: Y + .56, z: T - 1.02 });
    raise(b, .32, Y + 1.42, T - 1.02, () => { b.part('turret'); bx(b, .3, .12, .8, -.98, Y + 1.42, T - .98, 'd', .02); for (const k of [-.11, .11]) { b.lathe([[.001, -.75], [.06, -.75], [.045, -.6], [.045, .6], [.07, .64], [.07, .86], [.001, .86]], -.98 + k, Y + 1.53, T - 1.0, PD, { seg: 10, crease: .5 }); b.cyl(.055, .3, -.98 + k, Y + 1.36, T - .6, 'd', { rx: HP, seg: 8 }); } bx(b, .22, .16, .26, -.98, Y + 1.7, T - 1.2, 'd', .02); });
    for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { const e = { rx: HP - .35, ry: -.75, seg: 9 }, x = -1.1 - j * .1, z = T + .62 - j * .2; b.cyl(.06, .36, x, Y + .36 + i * .17, z, 'd', e); b.cyl(.072, .06, x - .11, Y + .42 + i * .17, z + .12, PD, e); }
    /* bin and rolled tarpaulin across the back */
    bx(b, 1.9, .36, .44, 0, Y + .4, T - 1.4, PD, .04); flash(b, 1.8, .4, 0, Y + .58, T - 1.4); b.lathe([[.001, -.8], [.13, -.78], [.13, .78], [.001, .8]], 0, Y + .32, T - 1.74, 'd', { axis: 'x', seg: 12, crease: .5 });
    cannon(b, .086, 5.3, Y + .32, T + .95, { m: [.5, .46, .44], sl: [[.16, .3], [.32, .47], [.62, .78], [.8, .96]], ev: [.49, .61], col: KG, mc: 'p' }); b.meta.mh = 2.7; grow(b, K);
  },
  /* Chonma-20: seven wheels, boxed fender noses either side of a flat glacis, wedge blocks on the turret cheeks with interceptor tubes
     under their corners, twin missile box on the right, slat cage round the back of hull and turret */
  chonma20(b) {
    trk(b, 2.78, 6.95, .95, 7, .58, { r: .33, sk: 1, zs: [2.46, 1.64, .82, 0, -.82, -1.64, -2.46] });
    blk(b, [[1.04, .46, 2.75], [1.04, .46, -3.2], [1.04, 1.02, 3.3], [1.04, .86, -3.55], [1.04, 1.1, 3.3], [1.04, 1.1, -3.55]], PD, .03);
    blk(b, [[1.66, 1.06, 3.36], [1.66, 1.1, 3.4], [1.66, 1.06, -3.45], [1.66, 1.5, 1.6], [1.66, 1.5, -3.4]], 'p', .03);
    S2(s => {
      /* boxed noses of the fenders, lamps on top behind their guards */
      chunk(b, [1.0, 1.74].flatMap(x => [[s * x, 1.12, 3.42], [s * x, .8, 3.5], [s * x, .8, 2.95], [s * x, 1.0, 2.6], [s * x, 1.31, 2.6]]), 'p', .02); b.box(.36, .16, .1, s * 1.18, 1.36, 2.5, 'd', { rx: .24, bevel: 0 }); for (const k of [-.09, .09]) b.box(.13, .11, .03, s * 1.18 + k, 1.36, 2.56, LAMP, { rx: .24, bevel: 0 }); b.tube([[s * .95, 1.26, 2.58], [s * .95, 1.48, 2.52], [s * 1.41, 1.48, 2.52], [s * 1.41, 1.26, 2.58]], .016, 'd', { seg: 4, tension: .05 });
      hook(b, s * .5, .74, 3.12); tail(b, s * 1.4, 1.2, -3.5);
      /* armoured side modules, ribbed at the front, cage behind, rubber below */
      const x0 = 1.66, x1 = 1.77; tiles(b, side(s, [[x0, .98, -1.85], [x1, 1.0, -1.85], [x1, 1.46, -1.85], [x0, 1.5, -1.85]]), side(s, [[x0, .98, 2.6], [x1, 1.0, 2.6], [x1, 1.32, 2.6], [x0, 1.36, 2.6]]), 6, 'p', .015); for (let i = 0; i < 9; i++) b.box(.03, .34, .06, s * 1.775, 1.18, 2.5 - i * .16, 'p', { bevel: 0 });
      skirt(b, s, 1.68, .48, 1.0, -3.0, 2.95, 5, PDD, .03, .01); slats(b, [[s * 1.78, -1.9], [s * 1.78, -3.5], [s * 1.1, -3.72]], .8, 1.52, 6); });
    lid(b, 0, 1.5, 1.42, .27); b.box(.5, .06, .06, 0, 1.52, 1.74, 'g', { bevel: 0 }); for (const x of [-.52, .52]) b.box(.02, .012, 1.7, x, 1.28, 2.5, 'k', { rx: .235, bevel: 0 }); b.box(3.2, .012, .02, 0, 1.4, 2.0, 'k', { rx: .235, bevel: 0 });
    deck(b, 2.0, 1.1, 0, 1.51, -2.75, 9); vent(b, -.6, .98, -3.56, .24, .02, 1, 1); b.box(1.5, .26, .04, 0, 1.24, -3.47, 'k', { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(1.46, .03, .05, 0, 1.15 + i * .06, -3.48, PD, { bevel: 0 });
    const Y = 1.5, T = -.35; b.part('turret', [0, Y, T]); b.lathe([[1.16, 0], [1.16, .1]], 0, Y - .02, T, 'k', { axis: 'y', seg: 24 });
    blk(b, [[.36, Y + .08, 1.3], [1.32, Y + .08, .28], [1.38, Y + .08, -1.2], [1.1, Y + .12, -1.95], [.36, Y + .28, 1.42], [1.4, Y + .3, .32], [1.44, Y + .3, -1.15], [1.18, Y + .34, -1.95], [.36, Y + .66, .72], [.98, Y + .8, -.1], [1.02, Y + .82, -1.15], [.9, Y + .8, -1.95]], 'p', .035);
    S2(s => {
      const F = side(s, [[.34, Y + .3, 1.47], [1.36, Y + .32, .38], [.98, Y + .78, -.05], [.36, Y + .66, .76]]); for (const [u0, u1] of [[.02, .3], [.34, .6], [.64, .92]]) { const q = onq(F, u0, u1, -.12, .92); chunk(b, [...q, ...q.map((p, i) => [p[0] + s * (i < 2 ? .1 : .03), p[1] + (i < 2 ? .0 : .07), p[2] + (i < 2 ? .16 : .05)])], 'p', .015); }
      /* interceptor tubes low on the corner, three a side, and two behind on the flank */
      for (let i = 0; i < 3; i++) { const a = s * (.42 + i * .2), e = { rx: HP - .06, ry: a, seg: 10 }, x = s * (.98 + i * .19), z = .82 - i * .24; b.cyl(.085, .5, x, Y + .17, z, 'd', e); b.cyl(.066, .51, x, Y + .17, z, 'k', e); }
      for (let i = 0; i < 2; i++) { const e = { rx: HP - .06, ry: s * 1.35, seg: 10 }; b.cyl(.08, .3, s * 1.44, Y + .2, -.55 - i * .22, 'd', e); b.cyl(.062, .31, s * 1.44, Y + .2, -.55 - i * .22, 'k', e); }
      chunk(b, side(s, [[1.2, Y + .36, .22], [1.44, Y + .36, .1], [1.2, Y + .72, .02], [1.36, Y + .72, -.06], [1.2, Y + .36, -.95], [1.46, Y + .36, -.95], [1.2, Y + .72, -.95], [1.38, Y + .72, -.95]]), 'p', .02); bx(b, .04, .2, .24, s * 1.46, Y + .52, -.4, PDD, .01); whip(b, s * .78, Y + .8, -1.7, 2.0); });
    /* two-tube missile box standing over the right flank */
    bx(b, .16, .24, .5, -1.18, Y + .84, -.7, 'd', .02); bx(b, .62, .34, 1.3, -1.22, Y + 1.08, -.62, 'p', .04); for (const k of [-.15, .15]) { b.lathe([[.15, -.04], [.15, .03], [.12, .03], [.11, -.03]], -1.22 + k, Y + 1.08, .04, 'd', { seg: 14, crease: .5 }); b.cyl(.115, .02, -1.22 + k, Y + 1.08, .02, 'k', { rx: HP, seg: 14 }); }
    /* sights: gunner's window low, panoramic head above and behind it */
    eye(b, -.5, Y + .92, .12, .36, .4, .42, { gl: LENS }); b.cyl(.2, .16, -.5, Y + .9, -.52, 'd', { seg: 14 }); eye(b, -.5, Y + 1.2, -.5, .54, .46, .44, { gl: LENS }); b.cyl(.13, .1, -.5, Y + 1.47, -.55, 'd', { seg: 10 });
    /* shielded grenade launcher and its magazine in front of the commander's cupola */
    cup(b, .58, Y + .8, -.62, .36, .14); b.cyl(.14, .16, .22, Y + .9, -.2, 'd', { seg: 10 }); bx(b, .56, .5, .3, .24, Y + 1.2, -.14, 'p', .03); bx(b, .2, .2, .6, .3, Y + 1.5, -.1, 'k', .02); b.lathe([[.05, 0], [.05, .3], [.035, .3]], .3, Y + 1.5, .2, IRON, { seg: 9 }); b.cyl(.07, .3, -.05, Y + .92, -1.5, 'd', { seg: 8 }); b.cyl(.025, .5, -.05, Y + 1.3, -1.5, 'd', { seg: 6 });
    flash(b, 1.5, .66, 0, Y + .81, -1.52); slats(b, [[-1.3, -1.25], [-1.36, -2.45], [1.36, -2.45], [1.3, -1.25]], Y + .14, Y + .78, 6); for (const [x, w] of [[-.5, .8], [.5, .8]]) bx(b, w, .4, .4, x, Y + .4, -2.18, PDD, .03);
    cannon(b, .09, 5.65, Y + .38, .92, { m: [.56, .44, .5], sl: [[.18, .46], [.64, .8], [.82, .96]], ev: [.49, .62], col: KG, mc: 'p' }); b.meta.mh = 3.0; grow(b, K);
  },
});

Object.assign(SPG, {
  /* Koksan M1989: five-wheeled front-drive hull with a glazed wedge nose, crew well amidships, 170 mm gun hung over the tail in an open
     carriage, balance rams leaning up to it, slotted brake far out ahead of the bow */
  koksan89(b) {
    trk(b, 2.5, 5.76, .92, 5, .52, { r: .4, fd: 1, zs: [1.72, .74, -.16, -1.0, -1.8] });
    blk(b, [[.98, .5, 2.35], [.98, .5, -2.6], [.98, 1.1, -2.85], [1.0, 1.02, 3.0], [.98, 1.2, 3.0], [.98, 1.2, -2.85]], PD, .04);
    /* nose: lower plate, faceted corners, windscreen face */
    blk(b, [[1.0, .56, 2.4], [1.12, 1.2, 3.86], [1.12, 1.28, 3.84], [1.52, 1.02, 2.55], [1.52, 1.64, 2.1], [1.52, 1.02, 1.0], [1.52, 1.64, 1.0], [1.12, 1.66, 2.62], [1.0, .56, 1.0]], 'p', .035);
    blk(b, [[1.12, 1.62, 2.66], [1.14, 1.62, .95], [.98, 1.98, 2.0], [1.0, 1.98, .95]], 'p', .04);
    S2(s => {
      const W = side(s, [[.08, 1.66, 2.63], [1.06, 1.66, 2.63], [.95, 1.96, 2.04], [.08, 1.96, 2.04]]); pane(b, onq(W, .1, .84, .1, .82), .025, 'g', [0, 1, 1]); bx(b, .74, .04, .34, s * .52, 2.04, 2.1, 'p', .01, { rx: -.12 }); pane(b, side(s, [[1.125, 1.68, 2.1], [1.13, 1.68, 1.4], [1.02, 1.92, 1.4], [1.03, 1.92, 1.95]]), .02, 'g', [s, .3, 0]);
      bx(b, .3, .26, .24, s * 1.3, 1.6, 2.36, 'p', .03); beam(b, s * 1.3, 1.6, 2.5, .09); lid(b, s * .52, 1.98, 1.42, .28); hook(b, s * .6, .86, 3.2); b.box(.02, .5, .56, s * 1.53, 1.3, 1.82, PD, { bevel: 0 });
      /* side boxes from the cab back to the tail, team colour along their lids */
      blk(b, [[.24, 1.02, 1.0], [.24, 1.02, -.5], [.24, 1.64, 1.0], [.24, 1.64, -.42]], 'p', .03, { x: s * 1.29 }); blk(b, [[.27, 1.02, -.52], [.27, 1.02, -2.7], [.27, 1.3, -.52], [.27, 1.3, -2.7]], 'p', .03, { x: s * 1.26 }); flash(b, .4, 1.36, s * 1.29, 1.64, .3); for (const z of [-1.2, -1.95]) b.box(.02, .24, .03, s * 1.535, 1.16, z, 'k', { bevel: 0 });
      plate(b, [[-2.72, 1.0], [-2.72, 1.06], [-3.02, .86], [-3.0, .8]], s * .98, s * 1.52, 'p', .015); tail(b, s * 1.3, 1.16, -2.76);
      /* spade legs folded up behind, balance rams */
      ram(b, [s * .62, 1.0, -2.8], [s * .72, 1.62, -3.5], .09, 'd'); bx(b, .52, .5, .1, s * .72, 1.62, -3.52, 'p', .02, { rx: -.7 }); ram(b, [s * .62, 1.36, -.75], [s * .5, 2.46, -1.5], .12, PD, .72); });
    /* open well with benches, floor plates, ready rounds standing in racks */
    b.box(2.1, .04, 1.3, 0, 1.22, .28, 'k', { bevel: 0 }); for (const z of [.72, .05]) { bx(b, 1.7, .1, .34, 0, 1.46, z, PDD, .02); b.box(1.7, .3, .05, 0, 1.62, z - .18, PD, { bevel: 0 }); }
    bx(b, 2.02, .08, 2.2, 0, 1.22, -1.66, PDD, .01); for (let i = 0; i < 6; i++) S2(s => { b.lathe([[.001, 0], [.088, 0], [.088, .5], [.06, .72], [.001, .84]], s * (.85 - (i % 2) * .19), 1.26, -.62 - (i >> 1) * .2, i % 2 ? KG : PD, { axis: 'y', seg: 9 }); });
    /* working platform over the tail with its rails */
    bx(b, 2.9, .07, .9, 0, 1.26, -3.12, PDD, .01); S2(s => { for (const z of [-2.75, -3.5]) rod(b, [s * 1.4, 1.28, z], [s * 1.4, 1.84, z], .035, .035, 'd'); for (const y of [1.58, 1.84]) rod(b, [s * 1.4, y, -2.75], [s * 1.4, y, -3.5], .035, .035, 'd'); });
    b.part('turret', [0, 1.26, -1.9]); b.lathe([[.8, 0], [.8, .12], [.66, .18], [.001, .18]], 0, 1.26, -1.9, 'd', { axis: 'y', seg: 22 }); const Y = 2.44, Z = -1.95;
    S2(s => { plate(b, [[-2.55, 1.4], [-1.05, 1.4], [-1.3, 1.9], [-1.7, 2.62], [-2.2, 2.62], [-2.4, 1.9]], s * .36, s * .47, 'p', .025); b.cyl(.2, .12, s * .52, Y, Z, 'd', { rz: HP, seg: 14 }); b.cyl(.08, .16, s * .54, Y, Z, 'm', { rz: HP, seg: 8 }); });
    /* layer's seat, handwheels and sight on the left, air bottles on the right */
    bx(b, .34, .07, .34, .84, 1.76, -2.3, PDD, .02); b.box(.05, .5, .05, .84, 1.5, -2.3, 'd', { bevel: 0 }); for (const [y, z] of [[2.0, -1.72], [2.24, -1.5]]) { b.torus(.15, .018, .64, y, z, 'm', { seg: 14, ry: HP }); rod(b, [.64, y - .14, z], [.64, y + .14, z], .02, .02, 'm'); } eye(b, .68, 2.72, -1.6, .16, .26, .22, { gl: LENS }); for (const k of [0, .24]) b.lathe([[.001, -.22], [.07, -.2], [.09, -.12], [.09, .16], [.001, .22]], -.74, 1.62 + k, -1.3, 'd', { seg: 10, crease: .7 });
    const muz = raise(b, .2, Y, Z, () => {
      b.part('barrel', [0, Y, Z], 'turret'); const r = .135; bx(b, .56, .56, .66, 0, Y, Z - .85, 'd', .05); b.box(.34, .34, .06, 0, Y, Z - 1.2, 's', { bevel: 0 }); bx(b, .2, .16, .5, .3, Y + .2, Z - 1.1, PD, .02);
      blk(b, [[.29, Y - .3, Z - .55], [.29, Y + .22, Z - .55], [.27, Y - .28, Z + 1.55], [.27, Y + .18, Z + 1.55]], 'p', .04); for (let i = 0; i < 7; i++) S2(s => b.box(.02, .03, .03, s * .3, Y - .24, Z - .3 + i * .28, 'm', { bevel: 0 }));
      for (const k of [-.15, .15]) { pipe(b, k, Y + .36, Z - .9, Z + 1.75, .095, PD); for (const q of [-.6, .3, 1.2]) b.lathe([[.095, -.04], [.115, -.03], [.115, .03], [.095, .04]], k, Y + .36, Z + q, 'd', { seg: 12 }); } bx(b, .5, .14, .12, 0, Y + .32, Z + 1.55, 'd', .02); rod(b, [-.2, Y + .5, Z - .5], [.2, Y + .5, Z - .5], .04, .04, 'd');
      b.lathe([[r * 1.55, 1.2], [r * 1.5, 2.7], [r * 1.24, 2.82], [r * 1.18, 4.4], [r * 1.02, 8.4], [r * 1.02, 8.66], [r * 1.62, 8.86], [r * 1.66, 9.8], [r * 1.2, 9.86], [r * .8, 9.86], [r * .75, 9.4]], 0, Y, Z, KG, { seg: 20, crease: .5 }); for (const [q, w] of [[2.75, 1.62], [4.4, 1.34], [6.4, 1.22]]) b.lathe([[r * w * .86, q - .06], [r * w, q - .04], [r * w, q + .04], [r * w * .86, q + .06]], 0, Y, Z, 'd', { seg: 18, crease: .4 });
      for (let i = 0; i < 5; i++) for (const a of [-.62, 0, .62, PI - .62, PI, PI + .62]) b.box(.03, .075, .08, Math.cos(a) * r * 1.64, Y + Math.sin(a) * r * 1.64, Z + 9.0 + i * .165, 'k', { rz: a, bevel: 0 }); b.cyl(r * .78, .02, 0, Y, Z + 9.7, 'k', { rx: HP, seg: 14 });
    });
    /* travel frame on the cab roof, let down flat while the gun is laid */
    b.part('body'); S2(s => b.tube([[s * .4, 2.0, 1.0], [s * .28, 2.08, .5], [s * .16, 2.1, .16]], .05, 'd', { seg: 6 })); b.box(.46, .08, .1, 0, 2.1, .16, 'd', { bevel: 0 });
    b.meta.muzzle = muz([0, Y, Z + 9.86]); b.meta.recoil = .55; b.meta.elev = .2; b.meta.mh = 3.0; grow(b, K);
  },
});

/* M-2010 hull, six-wheeled: long flat-topped wedge nose with a tall chin, two windscreens, front axle apart from the rear pair */
function six(b) {
  const zs = [1.62, -.86, -2.02], B = 1.36;
  blk(b, [[1.22, 1.5, 3.28], [1.43, B, 2.24], [1.43, B, -2.62], [1.18, 1.42, -3.2], [.96, 2.0, 1.72], [1.02, 1.74, 2.34], [.96, 2.0, -1.4], [1.0, 1.78, -3.05]], 'p', .035);
  blk(b, [[1.22, 1.36, 3.32], [1.22, 1.5, 3.28], [1.42, B, 2.26], [1.0, .66, 2.62], [.98, .66, 2.1], [1.36, B, 2.05]], 'p', .008); blk(b, [[1.18, 1.42, -3.2], [1.42, B, -2.64], [1.0, .74, -2.72], [.98, .74, -2.5], [1.36, B, -2.5]], 'p', .008);
  blk(b, [[.92, .5, 1.95], [.92, .5, -2.3], [.96, .7, 2.6], [.96, .74, -2.7], [.98, B, 2.4], [.98, B, -2.65]], PD, .04);
  bx(b, 2.3, .045, .98, 0, 1.615, 2.8, 'p', .015, { rx: .235 }); b.box(2.2, .02, .03, 0, 1.73, 2.36, 'k', { bevel: 0 });
  S2(s => {
    for (const z of zs) { tire(b, s * 1.2, .6, z, .6, .34, s); b.box(.24, .12, .3, s * .98, .62, z, IRON, { bevel: 0 }); b.box(.42, .035, 1.04, s * 1.2, B - .03, z, PD, { bevel: 0 }); }
    for (const z of [.98, .04, -.3, -1.44]) rod(b, [s * 1.05, .78, z], [s * 1.38, 1.3, z], .035, .035, PD);
    /* windscreen in its sloped face, visor above it, lamps in pairs at the shoulders */
    pane(b, side(s, [[.12, 1.77, 2.33], [.72, 1.77, 2.33], [.68, 1.98, 1.86], [.12, 1.98, 1.86]]), .02, 'g', [0, 1, 1]); bx(b, .66, .035, .24, s * .41, 2.05, 1.86, 'p', .01, { rx: -.3 }); beam(b, s * 1.1, 1.78, 2.42, .09); beam(b, s * .92, 1.86, 2.3, .075); rod(b, [s * 1.2, 1.6, 2.6], [s * 1.2, 1.98, 2.3], .025, .025, 'd'); rod(b, [s * 1.2, 1.98, 2.3], [s * .84, 2.0, 2.3], .025, .025, 'd'); hook(b, s * .62, 1.0, 3.06);
    lid(b, s * .48, 2.0, 1.36, .25); for (const k of [-.2, .06]) b.box(.18, .08, .06, s * .48 + k, 2.02, 1.72, 'g', { bevel: 0 });
    /* two-piece side door between the axles, firing ports, step */
    const Q = side(s, [[1.43, B, 2.24], [1.43, B, -2.62], [.96, 2.0, -1.4], [.96, 2.0, 1.72]]); pane(b, onq(Q, .33, .46, .06, .84), .02, PD, [s, .7, 0]); for (const u of [.18, .54, .68]) { pane(b, onq(Q, u, u + .05, .3, .6), .03, PD, [s, .7, 0]); pane(b, onq(Q, u + .06, u + .09, .62, .78), .02, 'g', [s, .7, 0]); } bx(b, .05, .54, .56, s * 1.13, 1.02, .4, PD, .01); b.box(.3, .04, .4, s * 1.12, .66, .4, 'd', { bevel: 0 });
    cable(b, [[s * 1.24, 1.44, 3.0], [s * 1.4, 1.2, 2.5], [s * 1.44, 1.3, 2.1], [s * 1.2, 1.72, 1.4]], .018);
    b.lathe([[.001, -3.05], [.13, -3.03], [.16, -2.94], [.16, -1.8], [.12, -1.7], [.001, -1.68]], s * 1.1, 1.8, 0, PD, { seg: 12, crease: .5 }); tail(b, s * 1.14, 1.56, -3.2); b.cyl(.2, .05, s * .5, 1.14, -3.08, PD, { rx: HP + .3, seg: 12 }); });
  deck(b, 1.3, 1.1, 0, 1.92, -2.24, 7, { rx: -.134 });
}

Object.assign(IFV, {
  /* M-2010 6x6: eight-sided turret with twin 14.5 mm, searchlight, three smoke tubes a cheek, anti-air tube on its back */
  m2010six(b) {
    six(b); const T = .3, Y = 2.0; whip(b, -.85, 2.0, 1.0, 1.9); flash(b, 1.4, .62, 0, 2.0, -.98);
    b.part('turret', [0, Y, T]); const P = (r, y) => Array.from({ length: 8 }, (_, i) => { const a = (i + .5) * PI / 4; return [Math.sin(a) * r * (Math.cos(a) > 0 ? 1 : .96), y, T + Math.cos(a) * r]; }); chunk(b, [...P(.86, Y + .02), ...P(.56, Y + .46)], 'p', .025);
    b.box(.46, .3, .3, .02, Y + .32, T + .56, 'k', { bevel: 0 }); lid(b, -.2, Y + .46, T - .16, .22); b.box(.05, .3, .05, .4, Y + .56, T + .2, 'd', { bevel: 0 }); b.lathe([[.001, -.12], [.12, -.1], [.18, 0], [.19, .07], [.001, .08]], .4, Y + .82, T + .26, PD, { seg: 16, crease: .5 }); b.cyl(.14, .26, .18, Y + .6, T - .28, PD, { seg: 12 });
    S2(s => smk(b, s * .66, Y + .42, T + .24, 3, s, { dz: -.17, r: .062, tilt: 1.0 })); raise(b, .55, Y + .9, T - .5, () => { b.part('turret'); b.lathe([[.001, -.75], [.06, -.75], [.045, -.6], [.045, .6], [.07, .64], [.07, .86], [.001, .86]], .34, Y + .9, T - .5, 'd', { seg: 10, crease: .5 }); b.cyl(.05, .24, .34, Y + .78, T - .2, 'd', { rx: HP, seg: 8 }); }); b.box(.06, .5, .06, .34, Y + .62, T - .5, 'd', { bevel: 0 });
    b.part('barrel', [0, Y + .4, T + .4], 'turret'); bx(b, .4, .2, .5, 0, Y + .4, T + .48, 'd', .03); S2(s => b.lathe([[.05, 0], [.05, .5], [.03, .54], [.03, 1.32], [.045, 1.35], [.045, 1.48], [.02, 1.48]], s * .11, Y + .42, T + .66, IRON, { seg: 9, crease: .5 })); b.lathe([[.024, 0], [.024, .7]], -.26, Y + .4, T + .66, IRON, { seg: 6 });
    b.meta.muzzle = [.11, Y + .42, T + 2.14]; b.meta.muzzle2 = [-.11, Y + .42, T + 2.14]; b.meta.recoil = .06; b.meta.mh = 2.9; grow(b, K);
  },
  /* M-1992: Shilka-like hull, two armoured gun boxes with the twin 30 mm in the slot between them, dish on a mast over the rear */
  aa30(b) {
    trk(b, 2.62, 6.0, .82, 6, .4, { r: .33, zs: [1.9, 1.1, .36, -.42, -1.14, -1.86] });
    blk(b, [[1.0, .4, 2.35], [1.0, .4, -2.7], [1.0, .84, 3.05], [1.0, .9, -3.05], [1.0, .96, 3.03], [1.0, 1.36, 2.1], [1.0, 1.36, -2.95]], 'p', .035); blk(b, [[1.56, .92, 2.2], [1.56, .92, -2.95], [1.56, 1.36, 1.95], [1.56, 1.36, -2.8]], 'p', .035);
    S2(s => {
      /* glacis hatch, lamp box with its hood, dropped fender */
      { const Q = side(s, [[.04, .98, 3.0], [.82, .98, 3.0], [.82, 1.35, 2.13], [.04, 1.35, 2.13]]); chunk(b, [...onq(Q, .04, .96, .1, .94), ...onq(Q, .06, .94, .12, .92).map(p => [p[0], p[1] + .06, p[2] + .025])], PD, .01); hook(b, s * .5, .62, 2.86); }
      b.box(.52, .3, .06, s * 1.28, 1.14, 2.2, 'k', { bevel: 0 }); beam(b, s * 1.34, 1.16, 2.24, .085); b.cyl(.06, .03, s * 1.12, 1.16, 2.24, 'd', { rx: HP, seg: 10 }); bx(b, .58, .04, .36, s * 1.28, 1.36, 2.12, 'p', .01); chunk(b, [1.02, 1.58].flatMap(x => [[s * x, .96, 2.1], [s * x, .92, 2.1], [s * x, .94, 2.8], [s * x, .66, 3.12], [s * x, .62, 3.1], [s * x, .9, 2.76]]), 'p', .01);
      for (const [z, d] of [[1.35, 1.0], [.2, 1.1], [-.95, 1.0], [-2.1, 1.1]]) { bx(b, .05, .34, d, s * 1.58, 1.14, z, PD, .015); for (const q of [-.3, .3]) b.box(.03, .06, .06, s * 1.61, 1.26, z + q * d, 'm', { bevel: 0 }); } tail(b, s * 1.3, 1.1, -2.98); });
    deck(b, 2.1, .9, 0, 1.37, -2.4, 7); vent(b, 1.57, 1.16, -2.72, .26, .3, 1, 4);
    const Y = 1.36, T = .15; b.part('turret', [0, Y, T]); b.lathe([[1.2, 0], [1.2, .08]], 0, Y - .01, T, 'k', { axis: 'y', seg: 24 });
    /* body behind the guns, then the two boxes; the sides bulge out over the tracks and slope back in to the roof */
    blk(b, [[1.06, Y + .06, .9], [1.06, Y + .06, -1.3], [1.24, Y + .3, .8], [1.24, Y + .3, -1.4], [1.18, Y + .62, .7], [1.16, Y + .62, -1.3], [.95, Y + .86, .6], [.95, Y + .86, -1.1]], 'p', .04);
    for (const [x0, x1] of [[-1.06, -.16], [.42, 1.06]]) chunk(b, [[x0, Y + .06, 1.72], [x1, Y + .06, 1.72], [x0, Y + .06, .8], [x1, Y + .06, .8], [x0 + .02, Y + .82, 1.55], [x1 - .02, Y + .82, 1.55], [x0 + .02, Y + .86, .7], [x1 - .02, Y + .86, .7]], 'p', .025); S2(s => { chunk(b, side(s, [[1.04, Y + .12, 1.4], [1.04, Y + .7, 1.3], [1.32, Y + .22, 1.05], [1.32, Y + .56, 1.0], [1.04, Y + .12, -1.2], [1.04, Y + .7, -1.15], [1.32, Y + .22, -1.05], [1.32, Y + .56, -1.05]]), 'p', .02); for (const z of [.6, -.2]) b.box(.02, .3, .03, s * 1.33, Y + .39, z, 'k', { bevel: 0 }); b.box(.04, .16, .04, s * .78, Y + .44, 1.68, 'd', { bevel: 0 }); });
    lid(b, .66, Y + .86, .1, .27); lid(b, -.66, Y + .86, .1, .27); cup(b, .55, Y + .86, -.55, .28, .12, 6); flash(b, .72, .62, -.55, Y + .86, -.68); whip(b, -.86, Y + .86, -1.0, 2.0);
    const muz = raise(b, .34, Y + .72, 1.05, () => { b.part('barrel', [.13, Y + .72, 1.05], 'turret'); bx(b, .44, .3, .8, .13, Y + .72, 1.05, 'd', .04); S2(s => { b.lathe([[.075, 0], [.075, .55], [.05, .62], [.045, 1.5], [.06, 1.54], [.06, 1.66], [.03, 1.66]], .13 + s * .13, Y + .74, 1.35, IRON, { seg: 10, crease: .5 }); for (const q of [.2, .4]) b.lathe([[.075, -.02], [.09, 0], [.075, .02]], .13 + s * .13, Y + .74, 1.35 + q, 'd', { seg: 10 }); }); });
    b.part('radar', [0, Y + .96, -.62], 'turret'); b.lathe([[.3, 0], [.28, .16], [.12, .22], [.12, .46], [.001, .46]], 0, Y + .84, -.62, 'd', { axis: 'y', seg: 14, crease: .5 }); S2(s => bx(b, .08, .5, .26, s * .3, Y + 1.5, -.66, PD, .02)); bx(b, .7, .1, .26, 0, Y + 1.27, -.66, PD, .02); b.lathe([[.001, -.22], [.3, -.2], [.46, -.08], [.5, .04], [.5, .1], [.46, .14], [.001, .17]], 0, Y + 1.78, -.5, flat(0xa9a78e, .6, .1), { seg: 24, crease: .5, rx: -.32 }); bx(b, .34, .34, .3, 0, Y + 1.72, -.78, 'd', .04);
    b.meta.muzzle = muz([.26, Y + .74, 3.01]); b.meta.muzzle2 = muz([0, Y + .74, 3.01]); b.meta.recoil = .06; b.meta.elev = .35; b.meta.mh = 3.3; grow(b, K);
  },
});

Object.assign(TRUCK, {
  /* Bulsae-4 on the six-wheeled hull: long faceted turret, roof lid hinged up at the front over eight sealed missile boxes, canvas
     behind, smoke tubes and a sensor post on each shoulder */
  bulsae8(b) {
    six(b); const Y = 2.02, T = .1; whip(b, .95, 1.9, 1.5, 2.0);
    b.part('turret', [0, Y, T]); b.lathe([[.86, 0], [.86, .08]], 0, Y - .02, T, 'k', { axis: 'y', seg: 22 });
    blk(b, [[.56, Y + .06, 1.9], [.8, Y + .06, .9], [.84, Y + .06, -1.5], [.6, Y + .3, 1.72], [.97, Y + .34, .7], [1.0, Y + .36, -1.45], [.58, Y + .86, 1.14], [.76, Y + .88, .62], [.8, Y + .88, -1.2], [.7, Y + .4, -1.95], [.66, Y + .06, -1.9]], 'p', .03);
    chunk(b, [1, -1].flatMap(s => [[s * .78, Y + .84, -1.2], [s * .96, Y + .34, -1.5], [s * .8, Y + .06, -1.5], [s * .72, Y + .14, -2.2], [s * .62, Y + .4, -2.16]]), flat(0x5b5234, .95, 0), .05); S2(s => { for (let i = 0; i < 5; i++) b.box(.03, .035, .34, s * (.95 - i * .03), Y + .5 + i * .07, -1.2, 'k', { bevel: 0 }); });
    b.box(1.24, .03, 1.9, 0, Y + .885, -.1, 'k', { bevel: 0 });
    S2(s => { b.cyl(.075, .42, s * .72, Y + 1.0, .82, 'p', { seg: 10 }); for (const q of [.86, 1.02, 1.18]) b.lathe([[.075, -.025], [.095, 0], [.075, .025]], s * .72, Y + q, .82, PD, { axis: 'y', seg: 10 }); bx(b, .16, .12, .5, s * .9, Y + .5, .92, 'd', .015, { ry: s * .3 }); for (let i = 0; i < 4; i++) { const e = { rx: HP - .3, ry: s * (.35 + i * .06), seg: 9 }; b.cyl(.058, .3, s * (.84 + i * .075), Y + .62, 1.12 - i * .15, 'd', e); b.cyl(.044, .306, s * (.84 + i * .075), Y + .62, 1.12 - i * .15, 'k', e); } });
    /* roof lid standing open on two struts */
    raise(b, .36, Y + .92, -1.15, () => { b.part('turret'); blk(b, [[.62, Y + 1.02, 1.35], [.82, Y + .92, 1.3], [.62, Y + 1.0, -1.15], [.82, Y + .9, -1.15], [.62, Y + .97, 1.35], [.82, Y + .87, 1.3], [.62, Y + .95, -1.15], [.82, Y + .85, -1.15]], 'p', .008); bx(b, 1.1, .04, 1.5, 0, Y + 1.02, .2, 't', .01); }); S2(s => rod(b, [s * .66, Y + .86, -.25], [s * .66, Y + 1.26, -.12], .035, .035, 'd'));
    const muz = raise(b, .2, Y + .9, -.6, () => { b.part('barrel', [0, Y + .9, -.6], 'turret'); for (let i = 0; i < 2; i++) for (let j = 0; j < 4; j++) { const x = (j - 1.5) * .275, y = Y + .72 + i * .29; bx(b, .245, .255, 1.55, x, y, -.12, 'd', .012); bx(b, .235, .245, .05, x, y, .68, SEAL, .012); b.box(.12, .02, .03, x, y - .05, .715, 'k', { bevel: 0 }); } bx(b, 1.2, .05, 1.2, 0, Y + .56, -.3, 'd', .01); });
    b.meta.muzzle = muz([0, Y + 1.0, .8]); b.meta.elev = .2; b.meta.recoil = 0; b.meta.mh = 3.6; grow(b, K);
  },
  /* KN-25: armoured slab-nosed cab with shuttered windscreens, axles spread 1-1-2, equipment walls behind the cab, four banded tubes with
     domed caps laid over the roof, four jacks */
  kn25c(b) {
    const zs = [3.75, 1.55, -2.25, -3.7], R = .66; frame(b, -4.85, 4.8, zs, 1.22, R, .42);
    const D = 1.66; blk(b, [[1.5, 1.5, 2.72], [1.5, 1.5, -4.95], [1.5, D, 2.72], [1.5, D, -4.95]], 'p', .015); for (let i = 0; i < 9; i++) S2(s => b.box(.03, .1, .06, s * 1.51, 1.58, 1.0 - i * .68, 'd', { bevel: 0 }));
    /* cab: chin, belt with lamps, windscreen face leaning back; door and side window */
    blk(b, [[1.5, 1.35, 4.9], [1.5, 1.35, 4.42], [1.5, 1.92, 5.05], [1.5, 1.92, 2.95], [1.5, 1.4, 2.95]], 'p', .03); blk(b, [[1.5, 1.9, 5.04], [1.5, 1.9, 2.95], [1.3, 3.16, 4.52], [1.3, 3.16, 2.95]], 'p', .035); blk(b, [[1.46, 1.02, 4.86], [1.46, 1.4, 4.98], [1.3, .98, 4.6], [1.46, 1.4, 4.5], [1.3, .98, 4.9]], PD, .05);
    S2(s => {
      const F = side(s, [[.04, 1.92, 5.05], [1.48, 1.92, 5.05], [1.3, 3.14, 4.54], [.04, 3.14, 4.54]]); chunk(b, [...onq(F, .08, .92, .46, .95), ...onq(F, .1, .9, .48, .93).map(p => [p[0], p[1] + .02, p[2] + .05])], 'p', .01); for (const u of [.24, .54]) pane(b, onq(F, u, u + .2, .74, .82).map(p => [p[0], p[1] + .02, p[2] + .05]), .012, 'g', [0, .3, 1]);
      for (const k of [1.05, 1.27]) { b.cyl(.1, .03, s * k, 1.72, 5.035, 'd', { rx: HP, seg: 12 }); b.cyl(.085, .035, s * k, 1.72, 5.04, LAMP, { rx: HP, seg: 12 }); } b.box(.12, .1, .03, s * 1.3, 1.5, 4.96, AMBER, { bevel: 0 }); hook(b, s * .7, 1.12, 4.96);
      const Q = side(s, [[1.5, 1.92, 5.04], [1.5, 1.92, 2.95], [1.3, 3.14, 2.95], [1.3, 3.14, 4.53]]); pane(b, onq(Q, .36, .58, .42, .86), .02, 'g', [s, .2, 0]); for (const u of [.3, .64]) pane(b, onq(Q, u, u + .008, .02, .92), .006, 'k', [s, .2, 0]); b.box(.03, .5, .7, s * 1.505, 1.66, 3.9, PD, { bevel: 0 }); arch(b, s * 1.24, R, 3.75, .84, .5, PD, -1.5, 1.3, 7); for (const z of [1.55]) arch(b, s * 1.24, R, z, .8, .46, 'k', -1.0, 1.0, 5); arch(b, s * 1.24, R, -2.95, .84, .46, 'k', -.2, .2, 3);
      b.box(.05, .05, .3, s * 1.56, 2.6, 4.74, 'd', { bevel: 0 }); bx(b, .2, .44, .08, s * 1.66, 2.42, 4.86, 'd', .02); b.box(.14, .07, .06, s * .95, 3.14, 4.56, AMBER, { bevel: 0 });
      /* equipment walls either side of the well, lockers below, jacks */
      bx(b, .3, 1.0, 2.7, s * 1.35, D + .5, 1.28, 'p', .02); for (const z of [2.2, 1.28, .36]) { b.box(.02, .8, .78, s * 1.505, D + .5, z, PD, { bevel: 0 }); b.box(.03, .05, .2, s * 1.52, D + .52, z, 'd', { bevel: 0 }); } bx(b, .56, .66, 1.5, s * 1.2, 1.15, -.35, 'p', .02); vent(b, s * 1.49, 1.15, -.02, .42, .5, s, 6); vent(b, s * 1.49, 1.15, -.7, .42, .5, s, 6);
      jack(b, s * 1.38, .55, 1.5, 2.72, 'd'); jack(b, s * 1.38, .55, 1.5, -1.36, 'd'); jack(b, s * 1.62, .55, 1.75, -5.02, 'd'); tail(b, s * 1.2, 1.3, -5.06); });
    b.box(.9, .32, .04, 0, 2.12, 4.985, 'k', { rx: -.39, bevel: 0 }); for (let i = 0; i < 4; i++) S2(s => b.box(.4, .035, .05, s * .22, 2.02 + i * .075, 5.03 - i * .031, PD, { rx: -.2, bevel: 0 })); flash(b, 1.9, 1.0, 0, 3.16, 3.62); lid(b, -.6, 3.18, 3.5, .3); b.lathe([[.001, -.1], [.1, -.08], [.13, .03], [.001, .04]], .1, 3.36, 4.3, 'd', { seg: 12 }); b.cyl(.11, .02, .1, 3.36, 4.345, LAMP, { rx: HP, seg: 12 }); b.cyl(.06, .14, .85, 3.24, 4.3, AMBER, { seg: 10 });
    b.cyl(.13, .9, .82, 2.5, 2.8, 'd', { seg: 10 }); b.cyl(.05, .4, -1.4, 1.95, 2.86, [0x8e2018, 0, 0, 0, 0, .5], { seg: 8 }); bx(b, 3.5, .3, .22, 0, 1.6, -5.02, 'd', .02); bx(b, 2.4, .66, .06, 0, 1.12, -5.1, PD, .01);
    const Y = 2.2, Z = -4.55; b.part('turret', [0, D, Z]); S2(s => plate(b, [[Z - .35, D], [Z + .5, D], [Z + .14, Y + .1], [Z - .16, Y + .1]], s * 1.02, s * 1.12, 'd', .02));
    const A = .205, muz = raise(b, A, Y, Z, () => {
      b.part('barrel', [0, Y, Z], 'turret'); bx(b, .24, .24, 6.4, .62, Y - .5 + .14, Z + 3.0, 'd', .02); bx(b, .24, .24, 6.4, -.62, Y - .36, Z + 3.0, 'd', .02); for (const z of [.2, 2.2, 4.2, 6.1]) { b.box(1.9, .1, .14, 0, Y - .28, Z + z, 'd', { bevel: 0 }); b.box(.1, 1.5, .14, 0, Y + .45, Z + z, 'd', { bevel: 0 }); }
      for (const x of [-.47, .47]) for (const y of [Y + .16, Y + 1.06]) { b.lathe([[.001, -.5], [.36, -.5], [.4, -.42], [.4, 8.0], [.44, 8.02], [.44, 8.12], [.4, 8.14], [.37, 8.3], [.26, 8.44], [.12, 8.52], [.001, 8.54]], x, y, Z, 'p', { seg: 20, crease: .6 }); for (const q of [.1, 1.3, 2.5, 3.7, 4.9, 6.1, 7.2]) b.lathe([[.4, q - .05], [.435, q - .04], [.435, q + .04], [.4, q + .05]], x, y, Z, PD, { seg: 18, crease: .4 }); b.cyl(.34, .02, x, y, Z - .51, 'k', { rx: HP, seg: 16 }); }
    });
    b.part('turret'); S2(s => { const q = muz([s * .82, Y - .3, Z + 3.4]); ram(b, [s * .82, D + .08, .1], q, .11, PD, .66); });
    b.meta.muzzle = muz([.47, Y + .16, Z + 8.6]); b.meta.muzzle2 = muz([-.47, Y + 1.06, Z + 8.6]); b.meta.elev = .25; b.meta.recoil = 0; b.meta.mh = 5.0; grow(b, KL);
  },
  /* Hwasong-11A: 8x8 with a three-pane cab, tall slab body whose roof doors fold out sideways as shelves, two missiles inside with
     their noses lifted over the cab */
  hwasong11(b) {
    const zs = [4.05, 1.95, -1.65, -3.7], R = .66; frame(b, -5.6, 5.4, zs, 1.24, R, .44);
    /* cab: bumper, grille panel, windscreen row under a roof with cut corners */
    blk(b, [[1.52, .86, 5.9], [1.52, 1.26, 6.02], [1.52, .86, 5.2], [1.52, 1.26, 5.2]], PD, .05); blk(b, [[1.48, 1.24, 5.94], [1.48, 1.86, 5.92], [1.48, 1.24, 3.3], [1.48, 1.86, 3.3]], 'p', .035); blk(b, [[1.48, 1.84, 5.91], [1.48, 1.84, 3.3], [1.4, 2.62, 5.68], [1.4, 2.62, 3.3], [1.1, 2.86, 5.5], [1.1, 2.86, 3.3]], 'p', .035);
    { const F = [[-1.46, 1.86, 5.92], [1.46, 1.86, 5.92], [1.39, 2.6, 5.7], [-1.39, 2.6, 5.7]]; for (const u of [.03, .355, .68]) pane(b, onq(F, u, u + .29, .08, .92), .025, 'g', [0, .2, 1]); for (const u of [.1, .43, .75]) pane(b, onq(F, u, u + .01, .1, .7), .04, 'k', [0, .2, 1]); }
    b.box(1.5, .42, .04, 0, 1.54, 5.945, 'k', { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(1.46, .04, .05, 0, 1.4 + i * .095, 5.955, 'p', { bevel: 0 }); for (const x of [-.4, 0, .4]) b.box(.04, .42, .06, x, 1.54, 5.955, 'p', { bevel: 0 });
    S2(s => {
      for (const k of [1.0, 1.26]) { b.cyl(.115, .03, s * k, 1.06, 5.985, 'd', { rx: HP, seg: 12 }); b.cyl(.095, .035, s * k, 1.06, 5.995, k > 1.1 ? AMBER : LAMP, { rx: HP, seg: 12 }); } b.box(.2, .12, .03, s * 1.1, 1.6, 5.95, PD, { bevel: 0 }); hook(b, s * .4, 1.0, 5.98); b.box(.05, .05, .24, s * 1.55, 2.5, 5.66, 'd', { bevel: 0 }); bx(b, .2, .5, .08, s * 1.66, 2.2, 5.78, 'k', .02); b.box(.14, .08, .08, s * .5, 2.88, 5.4, AMBER, { bevel: 0 });
      const Q = side(s, [[1.48, 1.86, 5.9], [1.48, 1.86, 3.3], [1.4, 2.6, 3.3], [1.4, 2.6, 5.7]]); pane(b, onq(Q, .1, .36, .1, .86), .02, 'g', [s, .1, 0]); pane(b, onq(Q, .56, .8, .1, .86), .02, 'g', [s, .1, 0]); for (const z of [5.72, 4.86, 4.5, 3.6]) b.box(.02, 1.2, .025, s * 1.485, 1.6, z, 'k', { bevel: 0 }); for (const z of [5.0, 3.76]) b.box(.03, .04, .16, s * 1.5, 1.72, z, 'd', { bevel: 0 }); arch(b, s * 1.26, R, 4.05, .82, .5, 'k', -1.3, 1.3, 7);
      /* body side in panels, lockers and guards below, roof door laid out as a shelf */
      const x = 1.55, z0 = -6.0, z1 = 3.1; chunk(b, side(s, [[x, 1.3, z1], [x, 1.3, z0], [x, 2.78, z1], [x, 2.78, z0], [x - .12, 1.3, z1], [x - .12, 1.3, z0], [x - .12, 2.78, z1], [x - .12, 2.78, z0]]), 'p', .015); for (let i = 1; i < 6; i++) b.box(.02, 1.42, .03, s * (x + .004), 2.04, z1 + (z0 - z1) * i / 6, 'k', { bevel: 0 }); for (const [z, d] of [[2.3, .8], [-.6, 1.1], [-4.6, 1.0]]) { b.box(.03, .7, d, s * (x + .008), 2.1, z, PD, { bevel: 0 }); b.box(.04, .06, .18, s * (x + .02), 2.1, z, 'd', { bevel: 0 }); }
      bx(b, .5, .62, 1.7, s * 1.26, 1.02, .16, 'p', .02); vent(b, s * 1.52, 1.04, .5, .4, .6, s, 5); arch(b, s * 1.26, R, 1.95, .78, .48, 'k', -.95, .95, 5); for (const z of [-1.65, -3.7]) arch(b, s * 1.26, R, z, .78, .48, 'k', -.95, .95, 5); jack(b, s * 1.42, .5, 1.3, 3.05, 'd'); jack(b, s * 1.42, .5, 1.3, -5.3, 'd'); tail(b, s * 1.3, 1.16, -6.08);
      chunk(b, side(s, [[1.5, 2.8, z1 - .1], [1.5, 2.8, z0 + .1], [1.52, 2.88, z1 - .1], [1.52, 2.88, z0 + .1], [2.32, 3.0, z1 - .1], [2.32, 3.0, z0 + .1], [2.3, 3.08, z1 - .1], [2.3, 3.08, z0 + .1]]), 'p', .01); chunk(b, side(s, [[2.24, 3.02, z1 - .1], [2.24, 3.02, z0 + .1], [2.32, 3.02, z1 - .1], [2.32, 3.02, z0 + .1], [2.24, 2.7, z1 - .1], [2.24, 2.7, z0 + .1], [2.32, 2.7, z1 - .1], [2.32, 2.7, z0 + .1]]), PD, .008); for (let i = 0; i < 7; i++) b.box(.74, .02, .05, s * 1.9, 3.0, z1 - .5 - i * 1.32, PDD, { rz: s * .15, bevel: 0 }); bx(b, .56, .02, 3.0, s * 1.92, 3.0, -1.4, 't', .005, { rz: s * .15 }); });
    /* front wall leaning back above the cab, floor and rear wall of the bay */
    blk(b, [[1.5, 1.3, 3.2], [1.5, 1.3, 2.9], [1.5, 2.8, 3.0], [1.5, 2.8, 2.7], [1.2, 3.05, 2.66], [1.2, 3.05, 2.5]], 'p', .02); bx(b, 3.0, 1.5, .12, 0, 2.05, -5.96, 'p', .02); b.box(2.86, .06, 8.8, 0, 1.5, -1.5, 'k', { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(2.8, .1, .1, 0, 1.56, 2.0 - i * 1.4, 'd', { bevel: 0 }); bx(b, 1.0, .9, .1, .7, 2.05, -6.05, PD, .02); b.box(.3, .4, .3, -1.1, 1.75, 2.4, 'd');
    const Y = 2.26, Z = -4.45, muz = raise(b, .19, Y, Z, () => {
      b.part('barrel', [0, Y, Z]); for (const x of [-.62, .62]) { b.lathe([[.001, -.35], [.34, -.35], [.42, -.2], [.46, .1], [.475, .5], [.475, 4.6], [.44, 5.4], [.35, 6.2], [.22, 6.8], [.12, 7.08], [.06, 7.16], [.001, 7.18]], x, Y, Z, MIS, { seg: 22, crease: .8 }); b.lathe([[.125, 7.05], [.128, 7.07], [.065, 7.17], [.001, 7.2]], x, Y, Z, 'k', { seg: 14, crease: .8 }); for (const q of [.5, 2.6, 4.6]) b.lathe([[.475, q - .025], [.484, q], [.475, q + .025]], x, Y, Z, 'd', { seg: 20 });
        for (let i = 0; i < 4; i++) { const a = PI / 4 + i * HP; b.box(.36, .03, .62, x + Math.cos(a) * .6, Y + Math.sin(a) * .6, Z - .02, PD, { rz: a, bevel: 0 }); } bx(b, .5, .16, 5.4, x, Y - .54, Z + 2.8, 'd', .03); for (const q of [.9, 4.4]) S2(s => bx(b, .08, .5, .16, x + s * .5, Y - .28, Z + q, 'd', .015)); }
    });
    b.meta.muzzle = muz([.62, Y, Z + 7.2]); b.meta.elev = 1.15; b.meta.elevSpeed = .7; b.meta.recoil = 0; b.meta.mh = 3.7; grow(b, KL);
  },
  /* Sungri-58, the GAZ-51 built at Tokchon: 5.7 x 2.2 m on two axles, round-shouldered cab, tapered bonnet with an upright slatted grille
     between free-standing wings, twin rear wheels, boarded body with stakes */
  sungri(b) {
    const zf = 1.72, zr = -1.58, R = .46; S2(s => b.box(.09, .18, 5.0, s * .4, .7, -.1, 'd', { bevel: 0 })); for (const z of [zf, zr]) { b.cyl(.07, 1.5, 0, R, z, IRON, { rz: HP, seg: 8 }); if (z < 0) b.sph(.2, 0, R, z, IRON, { seg: 10 }); }
    S2(s => { tire(b, s * .8, R, zf, R, .21, s, 'p'); for (const x of [.68, .93]) tire(b, s * x, R, zr, R, .2, s, 'p'); b.box(.07, .05, 1.2, s * .5, R + .14, zr, IRON, { bevel: 0 }); });
    /* bonnet and nose */
    blk(b, [[.36, .84, 2.5], [.4, 1.36, 2.42], [.24, 1.46, 2.4], [.72, .84, 1.06], [.68, 1.42, 1.06], [.4, 1.56, 1.06]], 'p', .07); b.box(.62, .5, .04, 0, 1.12, 2.475, 'k', { rx: -.13, bevel: 0 }); for (let i = 0; i < 9; i++) b.box(.035, .5, .05, -.28 + i * .07, 1.12, 2.49, 'p', { rx: -.13, bevel: 0 }); b.box(.012, .012, 1.3, 0, 1.52, 1.72, 'k', { rx: .07, bevel: 0 }); S2(s => vent(b, s * .6, 1.14, 1.55, .22, .5, s, 5));
    S2(s => {
      /* wing: rolled over the wheel, running down into the step */
      const P = []; for (let i = 0; i <= 8; i++) { const a = -1.25 + i * .33; P.push([zf + Math.sin(a) * .62, R + .06 + Math.cos(a) * .58]); } for (let i = 0; i < 8; i++) { const [z0, y0] = P[i], [z1, y1] = P[i + 1]; chunk(b, side(s, [[.5, y0 + .03, z0], [1.0, y0 - .05, z0], [.5, y1 + .03, z1], [1.0, y1 - .05, z1], [.5, y0 - .04, z0], [1.0, y0 - .14, z0], [.5, y1 - .04, z1], [1.0, y1 - .14, z1]]), 'p', .02); }
      chunk(b, side(s, [[.42, .84, 2.36], [.8, .84, 2.3], [.42, .84, 1.2], [.66, .84, 1.2], [.42, 1.06, 2.2], [.72, 1.0, 2.1], [.42, 1.06, 1.2], [.66, 1.06, 1.2]]), 'p', .03); b.lathe([[.001, -.18], [.09, -.14], [.14, -.02], [.145, .04], [.12, .05]], s * .72, 1.06, 2.32, 'p', { seg: 14, crease: .6 }); b.cyl(.122, .02, s * .72, 1.06, 2.365, LAMP, { rx: HP, seg: 14 }); b.box(.34, .04, .95, s * .94, .52, .62, 'd', { bevel: 0 }); });
    blk(b, [[1.04, .52, 2.6], [1.04, .72, 2.6], [1.04, .52, 2.54], [1.04, .72, 2.54], [.7, .52, 2.66], [.7, .72, 2.66]], 'k', .015); S2(s => rod(b, [s * .38, .62, 2.58], [s * .38, .66, 2.4], .06, .06, 'd')); b.box(.42, .11, .015, .74, .62, 2.655, flat(0xb8b6a8), { bevel: 0 });
    /* cab: tumblehome sides, split screen, door */
    blk(b, [[.84, .74, 1.1], [.84, .74, -.02], [.92, 1.36, 1.02], [.92, 1.36, -.02], [.84, .74, 1.08]], 'p', .06); blk(b, [[.92, 1.34, 1.03], [.92, 1.34, -.02], [.8, 1.98, .74], [.8, 1.98, 0], [.56, 2.12, .56], [.56, 2.12, .1]], 'p', .07);
    S2(s => { pane(b, side(s, [[.03, 1.44, 1.0], [.8, 1.44, .99], [.72, 1.9, .79], [.03, 1.9, .8]]), .02, 'g', [0, .4, 1]); pane(b, side(s, [[.905, 1.44, .84], [.905, 1.44, .16], [.825, 1.88, .16], [.825, 1.88, .66]]), .02, 'g', [s, .2, 0]); for (const z of [.94, .08]) b.box(.015, .7, .02, s * .905, 1.04, z, 'k', { bevel: 0 }); b.box(.03, .03, .13, s * .925, 1.28, .2, 'k', { bevel: 0 }); b.tube([[s * .92, 1.4, .98], [s * 1.12, 1.5, 1.06], [s * 1.12, 1.66, 1.06]], .012, 'k', { seg: 4 }); bx(b, .12, .2, .03, s * 1.12, 1.68, 1.05, 'k', .01); }); bx(b, 1.1, .04, .5, 0, 2.11, .33, 't', .015); b.box(.3, .22, .05, 0, 1.72, -.05, 'g', { bevel: 0 });
    /* body: floor on bearers, boarded sides with iron straps, stakes and a rail above */
    const z0 = -2.95, z1 = -.18, L = z1 - z0, zm = (z0 + z1) / 2, W = 1.08; for (let i = 0; i < 5; i++) b.box(2.0, .1, .1, 0, .9, z0 + .3 + i * .54, WOOD, { bevel: 0 }); b.box(2 * W, .06, L, 0, .98, zm, WOOD, { bevel: 0 });
    S2(s => { for (let i = 0; i < 3; i++) bx(b, .045, .165, L, s * W, 1.1 + i * .175, zm, 'p', .008); for (let i = 0; i < 5; i++) b.box(.03, .54, .06, s * (W + .03), 1.26, z0 + .16 + i * (L - .32) / 4, PDD, { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.05, .5, .06, s * (W - .02), 1.72, z0 + .1 + i * (L - .2) / 3, WOOD, { bevel: 0 }); for (const y of [1.7, 1.9]) b.box(.03, .1, L, s * W, y, zm, WOOD, { bevel: 0 }); b.box(.24, .36, .02, s * .8, .62, zr - .62, 'k', { bevel: 0 }); tail(b, s * .78, .82, z0 - .02, .12); });
    for (const z of [z0, z1]) { for (let i = 0; i < 3; i++) bx(b, 2 * W, .165, .045, 0, 1.1 + i * .175, z, 'p', .008); for (const x of [-.7, 0, .7]) b.box(.06, .54, .03, x, 1.26, z + .03 * (z === z0 ? -1 : 1), PDD, { bevel: 0 }); } for (const y of [1.7, 1.9]) b.box(2 * W, .1, .03, 0, y, z1, WOOD, { bevel: 0 }); b.lathe([[.001, -.05], [.2, -.05], [.4, -.1], [.45, -.06], [.45, .06], [.4, .1], [.2, .06], [.001, .06]], 0, .74, -2.5, 'k', { axis: 'y', seg: 18, crease: .6 }); bx(b, .36, .34, .62, .72, .66, -.5, 'd', .03);
    b.part('cargo'); for (const [x, z, w, d, h, c] of [[-.5, -.75, .9, .8, .56, KG], [.5, -.8, .9, .9, .5, WOOD], [-.02, -1.75, 1.8, .7, .62, WOOD], [-.5, -.78, .7, .6, .3, WOOD]]) { const y = 1.01 + h / 2 + (h < .4 ? .56 : 0); bx(b, w, h, d, x, y, z, c, .015); for (const k of [-.3, .3]) b.box(w + .02, h + .015, .05, x, y, z + k * d, 'd', { bevel: 0 }); } for (const x of [-.7, -.02, .68]) b.lathe([[.001, 0], [.25, 0], [.262, .02], [.25, .25], [.262, .27], [.25, .5], [.262, .52], [.25, .76], [.001, .78]], x, 1.01, -2.5, KG, { axis: 'y', seg: 12, crease: .5 });
    b.meta.mh = 2.6; grow(b, K);
  },
});
