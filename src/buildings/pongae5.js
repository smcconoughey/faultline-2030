import { HP } from '../util.js';
import { PD, PDD, IRON, AMBER, LAMP, TAIL, flat, S2, bx, blk, rod, tire, cabin, pane, arch, hook } from '../units/east_kit.js';

/* Pongae-5 (KN-06) launcher on a stretched 6x6 KamAZ, ready to fire: 9.6 m long, in metres with the front axle at z = 3.
   Three 7.5 m tubes stand behind the tail: the middle one next to the truck, the other two side by side behind it. */
const TUBE = flat(0x9aa09e, .5, .25), HOOP = flat(0x747b79, .55, .25), WHT = flat(0xd6d6cf, .6, 0), RED = flat(0xa8201a, .5, 0), GOLD = flat(0xd9a02a, .45, .3);
const TUBES = [[0, -6.05], [.56, -6.92], [-.56, -6.92]];
const STAR = Array.from({ length: 10 }, (_, i) => [Math.sin(i * Math.PI / 5) * (i % 2 ? .1 : .21), Math.cos(i * Math.PI / 5) * (i % 2 ? .1 : .21)]);
export const PONGAE_TOP = [0, 7.6, -6.6];
export function pongae5(b) {
  const R = .53, Z = [3.0, -2.57, -3.9];
  S2(s => { tire(b, s * 1.04, R, Z[0], R, .34, s, PD); for (const z of Z.slice(1)) for (const x of [.8, 1.12]) tire(b, s * x, R, z, R, .28, s, PD); for (const z of Z) b.lathe([[.3, -.01], [.335, -.01], [.335, .02], [.3, .02]], s * (z > 0 ? 1.212 : 1.262), R, z, WHT, { axis: 'x', seg: 18, crease: .5 }); });
  for (const z of Z) { b.cyl(.09, 1.9, 0, R, z, IRON, { rz: HP, seg: 8 }); b.sph(.2, 0, R, z, IRON, { seg: 8 }); } S2(s => b.box(.12, .26, 9.0, s * .42, .92, -.6, 'd'));

  /* cab with the long restyled face: brow line, slotted grille, dark lamp band, white bumper */
  cabin(b, { w: 1.22, wt: 1.04, y0: 1.26, yb: 2.2, y1: 2.8, z0: 2.66, zb: 4.0, zf: 3.98, zt: 3.7, win: [[.16, .66]] }); pane(b, [[-1.1, 2.27, 3.955], [1.1, 2.27, 3.955], [.95, 2.71, 3.755], [-.95, 2.71, 3.755]], .035, 'g', [0, .4, 1]);
  blk(b, [[1.03, 2.78, 2.7], [1.02, 2.78, 3.68], [.86, 2.94, 2.8], [.84, 2.92, 3.45]], 'p', .05); b.box(.7, .05, .5, 0, 2.95, 3.12, PD);
  blk(b, [[1.22, .98, 3.62], [1.22, .98, 3.97], [1.22, 1.3, 3.55], [1.22, 1.3, 3.99]], 'p', .04); b.box(2.3, .03, .03, 0, 2.1, 3.995, PDD, { bevel: 0 }); b.box(2.1, .025, .03, 0, 1.72, 4.0, PDD, { bevel: 0 }); b.box(.62, .05, .03, .1, 1.63, 4.0, 'k', { bevel: 0 });
  for (let j = 0; j < 3; j++) for (const x of [-.46, 0, .46]) b.box(.42, .065, .03, x, 1.32 + j * .1, 4.0, 'k', { bevel: 0 });
  bx(b, 2.5, .3, .22, 0, 1.1, 3.98, 'k', .04); blk(b, [[1.25, .68, 3.72], [1.25, .95, 3.72], [1.18, .7, 4.1], [1.2, .95, 4.12]], WHT, .04); b.box(1.2, .06, .02, 0, .86, 4.115, PDD, { bevel: 0 });
  S2(s => {
    b.box(.27, .19, .03, s * .92, 1.1, 4.1, LAMP, { bevel: 0 }); b.box(.13, .19, .03, s * 1.13, 1.1, 4.095, AMBER, { bevel: 0 }); b.box(.4, .1, .02, s * .72, .8, 4.115, 'k', { bevel: 0 }); b.box(.16, .08, .03, s * .8, .8, 4.115, LAMP, { bevel: 0 }); hook(b, s * .95, .66, 4.06);
    arch(b, s * 1.12, R, Z[0], .74, .4, PD, -.85, 1.5, 8); bx(b, .3, .06, .3, s * 1.12, .62, 3.72, 'd', .02); b.box(.03, .5, .3, s * 1.24, 1.02, 3.72, 'd', { bevel: 0 });
  });

  /* tall equipment cabinet behind the cab: wider than it, chamfered roof, door with a porthole, ladder, extinguisher */
  blk(b, [[1.44, .88, .92], [1.44, .88, 2.2], [1.44, 1.5, 2.62], [1.44, 3.17, 2.62], [1.44, 3.17, .92], [1.22, 3.37, 2.62], [1.22, 3.37, .92]], 'p', .03); b.box(2.0, 1.5, .03, 0, 2.1, 2.63, 'k', { bevel: 0 }); bx(b, 2.1, .03, 1.4, 0, 3.38, 1.77, PD, .01);
  S2(s => {
    for (const z of [1.2, 1.74]) b.box(.014, 1.72, .022, s * 1.444, 2.1, z, 'k', { bevel: 0 }); for (const y of [1.24, 2.96]) b.box(.014, .022, .56, s * 1.444, y, 1.47, 'k', { bevel: 0 }); b.lathe([[.1, -.01], [.15, -.01], [.15, .025], [.1, .025]], s * 1.45, 2.56, 1.44, PD, { axis: 'x', seg: 16, crease: .5 }); b.cyl(.1, .02, s * 1.445, 2.56, 1.44, 'g', { rz: HP, seg: 14 }); for (const y of [1.5, 2.7]) b.box(.05, .12, .05, s * 1.46, y, 1.76, 'd', { bevel: 0 });
    for (const z of [.94, 1.12]) b.cyl(.016, 2.1, s * 1.5, 2.14, z, 'd', { seg: 5 }); for (let i = 0; i < 7; i++) b.cyl(.014, .18, s * 1.5, 1.2 + i * .31, 1.03, 'd', { rx: HP, seg: 5 });
    b.cyl(.075, .42, s * 1.32, 2.72, 2.72, RED, { seg: 10 }); b.cyl(.03, .1, s * 1.32, 2.98, 2.72, 'k', { seg: 6 }); for (const [x, y] of [[1.4, 2.98], [1.16, 3.28]]) b.box(.09, .09, .03, s * x, y, 2.64, AMBER, { bevel: 0 });
    for (let i = 0; i < 3; i++) for (const z of [1.35, 2.0]) b.box(.03, .025, .3, s * 1.448, 1.0 + i * .09, z, PD, { bevel: 0 }); b.ext(STAR, .03, s * 1.445, 2.5, 2.16, GOLD, { bevel: 0 });
  });

  /* body: ribbed sides sweeping over the bogie, sloped tail, open trough between them */
  S2(s => {
    const T = .1, X = s * (1.44 - T / 2), side = pts => b.ext(pts, T, X, 0, 0, 'p', { bevel: .015 }); side([[-5.48, 2.12], [-5.2, 1.3], [-3.98, 1.36], [-2.42, 1.36], [-1.9, 1.3], [.92, 1.3], [.92, 2.12]]); side([[-5.2, 1.32], [-5.06, .92], [-4.42, .92], [-3.98, 1.38]]); side([[-2.42, 1.38], [-1.9, .9], [.92, .88], [.92, 1.32], [-1.9, 1.34]]);
    for (const [p, q] of [[[-4.44, .92], [-4.0, 1.37]], [[-4.0, 1.37], [-2.42, 1.37]], [[-2.42, 1.37], [-1.9, .9]]]) rod(b, [s * 1.44, p[1], p[0]], [s * 1.44, q[1], q[0]], .07, .1, PD);
    for (const [z0, z1] of [[-5.1, -4.6], [-4.45, -3.95], [-3.7, -3.2], [-2.6, -1.85], [-1.65, -1.05], [-.85, .15]]) { for (let i = 0; i < 4; i++) b.box(.03, .028, z1 - z0, s * 1.445, 1.52 + i * .13, (z0 + z1) / 2, PD, { bevel: 0 }); } for (const z of [-3.05, -.95, .5]) b.box(.012, .7, .02, s * 1.442, 1.72, z, 'k', { bevel: 0 }); for (let i = 0; i < 3; i++) b.box(.03, .028, .5, s * 1.445, 1.0 + i * .1, -1.45, PD, { bevel: 0 });
    b.box(.05, .1, .1, s * 1.44, 1.0, -4.95, TAIL, { bevel: 0 }); bx(b, .24, .05, 6.3, s * 1.32, 2.12, -2.25, PD, .015);
    /* jacks down behind the cab and at the tail */
    for (const z of [2.05, -4.95]) { bx(b, .2, .5, .22, s * 1.08, .82, z, 'd', .02); b.cyl(.07, .5, s * 1.08, .4, z, 's', { seg: 8 }); b.cyl(.24, .07, s * 1.08, .04, z, 'd', { seg: 14 }); }
  });
  b.box(2.7, .08, 6.0, 0, 1.36, -2.1, PDD); b.box(2.7, .8, .08, 0, 1.72, .86, 'p'); for (let i = 0; i < 5; i++) b.box(2.66, .1, .12, 0, 1.45, .2 - i * 1.1, 'd', { bevel: 0 });

  /* erector: posts between the tubes, rams from the trough, two clamp frames */
  S2(s => { bx(b, .16, 4.7, .24, s * .56, 3.3, -5.72, PDD, .02); rod(b, [s * .56, 1.5, -2.6], [s * .56, 1.95, -4.1], .2, .2, 'p'); rod(b, [s * .56, 1.95, -4.1], [s * .56, 2.5, -5.62], .11, .11, 's'); b.ext([[-5.75, 1.25], [-4.7, 1.25], [-5.2, 2.0], [-5.75, 2.0]], .1, s * .72, 0, 0, 'p', { bevel: .02 }); });
  for (const y of [1.3, 2.9, 4.5, 5.6]) b.box(1.2, .12, .18, 0, y, -5.6, PDD, { bevel: 0 }); for (const y of [1.7, 4.7]) { S2(s => { rod(b, [s * .64, y, -5.72], [s * 1.08, y, -6.75], .14, .1, 'd'); }); b.box(1.9, .14, .1, 0, y, -6.52, 'd', { bevel: 0 }); }

  /* bare metal tubes: hoops every 0.88 m, a double one at each clamp, caps in the owner's colour */
  for (const [x, z] of TUBES) {
    b.lathe([[.001, .02], [.28, .05], [.43, .14], [.47, .26], [.47, 7.2], [.001, 7.2]], x, .05, z, TUBE, { axis: 'y', seg: 22, crease: .7 }); for (const y of [.4, 1.28, 2.16, 3.04, 3.92, 4.8, 5.05, 5.9, 6.75]) b.lathe([[.47, -.03], [.5, -.025], [.5, .025], [.47, .03]], x, y, z, HOOP, { axis: 'y', seg: 22, crease: .5 });
    for (const y of [1.7, 4.7]) b.cyl(.51, .13, x, y, z, 'd', { seg: 22 }); b.box(.3, .1, .06, x, 3.5, z - .48, HOOP); b.lathe([[.5, 7.02], [.515, 7.06], [.515, 7.24], [.46, 7.32], [.26, 7.44], [.001, 7.48]], x, .05, z, 't', { axis: 'y', seg: 22, crease: .6 });
  }
}
