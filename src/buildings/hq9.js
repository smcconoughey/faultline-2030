import { HP } from '../util.js';
import { TAU, PD, PDD, IRON, AMBER, LENS, S2, onq, pane, bx, blk, rod, tire, beam, tail, hook, whip, vent, deck } from '../units/east_kit.js';

/* HQ-9 launcher on the Taian TAS5380 8x8, ready to fire: 11.3 m long, in metres with the first axle at z = 3.7.
   The four 7.1 m tubes stand behind the tail, front pair wide apart, rear pair touching. */
const TUBES = [[1.1, -6.5], [-1.1, -6.5], [.48, -7.28], [-.48, -7.28]], BROWN = [0x8a6a4c, 0, 0, .1, 0, .7], BEACON = [0xb01a12, 0, 0, 0, .15, .3];
export const HQ9_TOP = [0, 7.2, -6.8];
export function hq9(b) {
  const R = .63;
  for (const z of [3.7, 2.18, -2.45, -4.03]) { S2(s => tire(b, s * 1.2, R, z, R, .5, s, PD)); b.cyl(.11, 1.9, 0, R, z, IRON, { rz: HP, seg: 8 }); b.sph(.24, 0, R, z, IRON, { seg: 8 }); }
  S2(s => b.box(.16, .3, 10.4, s * .46, 1.12, .1, 'd')); b.box(1.2, .2, 9.6, 0, 1.36, -.4, 'd');

  /* flat-fronted cab with a two-pane windscreen, ahead of the first axle */
  blk(b, [[1.43, 1.66, 4.15], [1.43, 1.08, 4.49], [1.43, 1.08, 5.28], [1.43, 1.5, 5.52], [1.33, 1.34, 5.62], [1.35, 1.52, 5.72], [1.35, 2.25, 5.66], [1.43, 2.25, 5.5], [1.43, 2.25, 4.15]], 'p', .04);
  const W = [[1.43, 2.24], [1.24, 3.1]]; blk(b, [[1.43, 2.22, 4.17], [1.43, 2.22, 5.48], [1.34, 2.22, 5.64], [1.24, 3.1, 5.3], [1.14, 3.1, 5.44], [1.24, 3.1, 4.22]], 'p', .05);
  S2(s => {
    pane(b, onq([[0, 2.24, 5.64], [s * 1.34, 2.24, 5.64], [s * 1.14, 3.1, 5.44], [0, 3.1, 5.44]], .035, .95, .1, .88), .03, 'g', [0, .3, 1]);
    pane(b, onq([[s * W[0][0], W[0][1], 5.46], [s * W[0][0], W[0][1], 4.2], [s * W[1][0], W[1][1], 4.24], [s * W[1][0], W[1][1], 5.28]], .06, .64, .16, .8), .025, 'g', [s, 0, 0]);
    for (const z of [5.42, 4.52]) b.box(.012, 1.0, .02, s * 1.436, 1.72, z, 'k', { bevel: 0 }); b.box(.03, .035, .16, s * 1.445, 2.02, 4.68, 'k', { bevel: 0 });
    b.box(.34, .17, .03, s * 1.0, 1.72, 5.71, LENS, { bevel: 0 }); b.box(.28, .12, .03, s * 1.0, 1.72, 5.725, 0xc9c6b4, { bevel: 0 }); b.box(.12, .17, .05, s * 1.36, 1.86, 5.6, AMBER, { bevel: 0 }); b.box(.22, .06, .03, s * .95, 1.45, 5.7, 'k', { bevel: 0 }); hook(b, s * .5, 1.4, 5.7);
    b.tube([[s * 1.34, 2.95, 5.4], [s * 1.62, 3.0, 5.6], [s * 1.62, 2.7, 5.6]], .016, 'd', { seg: 4 }); bx(b, .2, .42, .07, s * 1.62, 2.66, 5.58, 'd', .02);
    b.cyl(.075, .16, s * .98, 3.2, 5.2, BEACON, { seg: 10 }); b.cyl(.09, .04, s * .98, 3.12, 5.2, 'd', { seg: 10 });
    b.tube([[s * 1.42, 1.08, 5.2], [s * 1.42, .72, 5.2], [s * 1.42, .72, 4.8], [s * 1.42, 1.08, 4.8]], .022, 'd', { seg: 4, tension: .1 }); b.box(.2, .03, .42, s * 1.38, .72, 5.0, 'd', { bevel: 0 });
  });
  for (let i = 0; i < 8; i++) b.box(.075, .42, .03, -.49 + i * .14, 1.92, 5.7, 'k', { bevel: 0 }); b.box(2.5, .03, .03, 0, 2.2, 5.675, PDD, { bevel: 0 }); b.box(.42, .13, .02, .1, 1.62, 5.73, 0xd8d8d2, { bevel: 0 });
  blk(b, [[.55, 3.08, 4.55], [.55, 3.08, 5.25], [.46, 3.42, 4.6], [.42, 3.42, 5.14]], PD, .04); b.box(.7, .13, .02, 0, 3.24, 5.24, 'k', { bevel: 0, rx: -.2 });
  /* spare wheel upright between cab and shelter, exhaust and air cleaner opposite */
  b.lathe([[.32, -.24], [.57, -.24], [.63, -.17], [.63, .17], [.57, .24], [.32, .24]], .62, 2.58, 3.72, 'k', { axis: 'z', seg: 20, crease: .6, rough: .95 }); b.lathe([[.001, -.1], [.32, -.1], [.35, .12]], .62, 2.58, 3.72, PD, { axis: 'z', seg: 12, crease: .5 }); for (const x of [.05, 1.22]) { rod(b, [x, 1.6, 3.95], [x, 3.0, 3.5], .05, .05, 'd'); rod(b, [x, 1.6, 3.42], [x, 3.0, 3.5], .05, .05, 'd'); }
  b.cyl(.09, 1.5, -1.05, 2.5, 3.85, IRON, { seg: 8 }); rod(b, [-1.05, 3.22, 3.85], [-1.05, 3.38, 3.65], .15, .15, IRON); b.cyl(.2, .7, -.55, 2.0, 3.75, 'd', { rz: HP, seg: 12 }); b.cyl(.17, .06, -1.42, 1.72, 3.78, PD, { rz: HP, seg: 12 }); b.box(.8, .5, .5, -.8, 1.75, 3.78, 'd');

  /* control shelter: straight sides, then sloping in to a narrow roof; lower generator bay behind it */
  blk(b, [[1.5, 1.68, 1.52], [1.5, 1.68, 3.35], [1.5, 2.86, 1.52], [1.5, 2.86, 3.35], [.58, 3.72, 1.52], [.58, 3.72, 3.35]], 'p', .04); blk(b, [[1.5, 1.72, .55], [1.5, 1.72, 1.52], [1.5, 2.9, .55], [1.5, 2.9, 1.52]], 'p', .04);
  S2(s => { for (const [z0, z1, y0, y1] of [[1.98, 2.9, 1.86, 2.8]]) { for (const z of [z0, z1]) b.box(.012, y1 - y0, .02, s * 1.504, (y0 + y1) / 2, z, 'k', { bevel: 0 }); for (const y of [y0, y1]) b.box(.012, .02, z1 - z0, s * 1.504, y, (z0 + z1) / 2, 'k', { bevel: 0 }); } b.box(.02, .2, .035, s * 1.51, 2.3, 2.05, 'k', { bevel: 0 }); vent(b, s * 1.505, 2.35, 1.03, .7, .6, s, 6); rod(b, [s * 1.44, 2.92, 3.3], [s * .62, 3.7, 3.3], .03, .03, PD); });
  bx(b, 1.0, .78, .66, -.72, 3.28, 1.1, BROWN, .03); for (let i = 0; i < 9; i++) b.box(.03, .66, .02, -1.12 + i * .1, 3.28, .765, PDD, { bevel: 0 }); vent(b, -1.225, 3.28, 1.1, .6, .54, -1, 6); b.cyl(.09, .5, .6, 3.1, 1.05, IRON, { seg: 8 }); whip(b, 1.35, 2.88, .65, 2.8); whip(b, -.5, 3.7, 3.2, 2.2);

  /* mudguards, sloping down at each end */
  S2(s => {
    const g = (z0, z1, a, c) => { bx(b, .62, .06, z1 - z0, s * 1.17, 1.66, (z0 + z1) / 2, 'p', .02); for (const [z, e] of [[z0, -a], [z1, c]]) if (e) rod(b, [s * 1.17, 1.65, z], [s * 1.17, 1.02, z + e], .05, .62, 'p'); b.box(.03, .1, z1 - z0, s * 1.46, 1.61, (z0 + z1) / 2, PD, { bevel: 0 }); };
    g(1.83, 4.1, .34, 0); g(-4.26, -1.84, .34, .34);
    /* jacks set down, each with its ladder */
    for (const z of [1.28, -4.82]) { b.cyl(.15, 1.5, s * 1.36, 1.4, z, 'p', { seg: 12 }); b.cyl(.17, .06, s * 1.36, 2.12, z, 'd', { seg: 12 }); b.cyl(.085, .66, s * 1.36, .36, z, 's', { seg: 10 }); b.cyl(.27, .06, s * 1.36, .03, z, 'd', { seg: 14 }); for (const d of [-.19, .19]) b.cyl(.018, 1.2, s * 1.53, 1.3, z + d, 'd', { seg: 5 }); for (let i = 0; i < 4; i++) b.cyl(.016, .38, s * 1.53, .82 + i * .32, z, 'd', { rx: HP, seg: 5 }); }
  });
  /* left side: one long locker. Right side: distribution box, cable drum, fuel tank */
  bx(b, .72, 1.18, 1.62, 1.14, 1.25, .3, 'p', .03); bx(b, .72, 1.18, 1.0, 1.14, 1.25, -1.02, 'p', .03); b.box(.012, .02, 2.6, 1.503, 1.6, -.2, 'k', { bevel: 0 }); for (const z of [-1.3, -.7, -.2, .8]) b.box(.03, .05, .12, 1.51, 1.66, z, 'k', { bevel: 0 }); b.box(.5, .4, .5, 1.0, 1.98, .85, PDD);
  bx(b, .7, .56, .95, -1.13, 1.96, -.76, 'p', .03); b.box(.012, .3, .66, -1.485, 1.98, -.74, 'k', { bevel: 0 }); bx(b, .62, .56, 1.1, -1.15, 1.24, -.72, BROWN, .03); bx(b, .62, .46, 1.0, -1.15, 1.3, .4, 'd', .06); b.cyl(.29, .72, -1.12, 1.94, .15, PDD, { rx: HP, seg: 16 }); for (const z of [-.24, .54]) b.cyl(.34, .05, -1.12, 1.94, z, 'd', { rx: HP, seg: 16 }); bx(b, 2.9, .07, 2.05, 0, 1.63, -.3, PD, .02);

  /* tail platform with the hinge brackets */
  bx(b, 2.2, .1, 3.9, 0, 1.68, -3.6, PD, .02); bx(b, 2.86, .5, .62, 0, 1.44, -5.3, 'p', .04); S2(s => { tail(b, s * 1.18, 1.36, -5.63); b.box(.4, .5, .04, s * 1.12, .98, -5.5, 'd', { bevel: 0 }); });
  S2(s => { bx(b, .42, .56, .72, s * 1.2, 1.97, -4.0, 'p', .03); b.ext([[-5.6, 1.6], [-4.7, 1.6], [-5.2, 2.4], [-5.6, 2.4]], .12, s * .6, 0, 0, 'p', { bevel: .02 }); });

  /* erector: twin posts, rams from the bed, clamp frames, the star-braced one half way up */
  S2(s => { bx(b, .2, 4.5, .26, s * .34, 3.05, -5.72, PDD, .02); rod(b, [s * .3, 1.78, -2.9], [s * .3, 2.08, -4.2], .2, .2, 'p'); rod(b, [s * .3, 2.08, -4.2], [s * .3, 2.42, -5.62], .1, .1, 's'); }); for (const y of [1.0, 2.4, 3.2, 5.2]) b.box(.86, .1, .2, 0, y, -5.72, 'd', { bevel: 0 }); bx(b, .8, 3.9, .5, 0, 2.95, -6.12, 'd', .03); for (const x of [-.18, .2]) b.cyl(.06, 2.6, x, 3.0, -5.82, IRON, { seg: 8 });
  const F = -5.62, bar = (p, q, w = .07, c = PDD) => rod(b, [...p, F], [...q, F], w, w, c);
  for (const y of [3.63, 4.16, 4.7]) bar([-1.57, y], [1.57, y], .09); for (const x of [-1.57, -1.2, -.72, .72, 1.2, 1.57]) bar([x, 3.63], [x, 4.7]); for (let i = 0; i < 8; i++) { const a = i * TAU / 8 + TAU / 16; rod(b, [0, 4.16, F + .05], [Math.sin(a) * .56, 4.16 + Math.cos(a) * .46, F + .05], .08, .05, BROWN); }
  for (const y of [1.02, 1.42, 1.82]) bar([-1.45, y], [1.45, y], .1); for (const x of [-1.45, -1.05, 1.05, 1.45]) bar([x, 1.02], [x, 1.82]);
  for (const x of [-.32, .32]) for (const z of [-5.5, -5.95]) rod(b, [x, 5.2, z], [x, 6.05, z], .045, .045, 'd'); for (const y of [5.62, 6.05]) { for (const z of [-5.5, -5.95]) rod(b, [-.32, y, z], [.32, y, z], .045, .045, 'd'); S2(s => rod(b, [s * .32, y, -5.5], [s * .32, y, -5.95], .045, .045, 'd')); }
  for (const x of [-.12, .1]) b.tube([[x, 5.95, -5.6], [x * 2.4, 5.0, -5.45], [x, 4.75, -5.5]], .03, 'k', { seg: 5 });
  for (const y of [1.42, 4.16]) { S2(s => { rod(b, [s * .72, y, -5.66], [s * .72, y, -6.9], .12, .18, PDD); rod(b, [s * .72, y, -6.05], [s * 1.6, y, -6.0], .08, .14, PDD); }); b.box(1.4, .18, .1, 0, y, -6.74, PDD, { bevel: 0 }); }

  /* tubes: hoops every 0.68 m, two carrying lugs, domed caps in the owner's colour */
  for (const [x, z] of TUBES) {
    b.lathe([[.001, .02], [.26, .05], [.4, .16], [.45, .3], [.45, 6.86], [.001, 6.86]], x, .05, z, 'p', { axis: 'y', seg: 22, crease: .7 }); for (let i = 0; i < 10; i++) b.lathe([[.45, -.028], [.48, -.024], [.48, .024], [.45, .028]], x, .42 + i * .68, z, PDD, { axis: 'y', seg: 22, crease: .5 });
    for (const y of [1.42, 4.16]) b.cyl(.49, .13, x, y, z, 'd', { seg: 22 }); for (const y of [2.3, 5.1]) b.box(.16, .16, .1, x, y, z + (z < -7 ? -.48 : .48), 'd'); b.lathe([[.48, 6.72], [.5, 6.76], [.5, 6.88], [.45, 6.93], [.3, 7.06], [.001, 7.12]], x, .05, z, 't', { axis: 'y', seg: 22, crease: .6 });
  }
}
