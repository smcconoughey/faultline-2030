import * as THREE from 'three';
import { HP } from '../util.js';
import { TAU, PD, PDD, IRON, TAIL, AMBER, flat, S2, bx, blk, rod, tire, cabin, beam, hook, spare, vent, whip } from '../units/east_kit.js';

/* 5P85TE2 launcher of the S-400 behind its BAZ-64022 6x6 tractor: 15.8 m, drawn in metres with the nose at z = 8.
   The four 7.8 m tubes stand on the ground behind the tail, front pair wide apart, rear pair close together. */
const TUBE = flat(0x66757c, .5, .2), RIM = flat(0x505d63, .55, .2), REEL = flat(0x7b6338, .9, 0);
const TUBES = [[1.05, -6.2], [-1.05, -6.2], [.69, -7.27], [-.69, -7.27]];
function rig(b) {
  const R = .64, W = .52, X = 1.11, F = 5.6, T = [2.05, .65], Q = [-3.65, -5.0];
  for (const z of [F, ...T, ...Q]) { S2(s => tire(b, s * X, R, z, R, W, s, PD)); b.cyl(.1, 1.7, 0, R, z, IRON, { rz: HP, seg: 8 }); }

  /* tractor: frame, wedge-nosed cab ahead of the front axle */
  b.box(.9, .28, 7.7, 0, 1.02, 3.75, 'd');
  cabin(b, { w: 1.38, wt: 1.22, y0: 1.14, yb: 1.88, y1: 2.88, z0: 5.95, zb: 7.84, zf: 7.96, zt: 7.42, win: [[.16, .6]], split: 1 });
  blk(b, [[1.38, .74, 6.35], [1.38, 1.18, 6.35], [1.26, .74, 7.72], [1.38, 1.18, 7.94]], 'p', .05);
  bx(b, 2.2, .14, 1.15, 0, 2.93, 6.6, 'p', .05); b.box(2.0, .26, .04, 0, 1.56, 7.93, PD, { bevel: 0 }); b.box(2.5, .05, .04, 0, 1.17, 7.95, 'k', { bevel: 0 }); whip(b, 1.0, 2.9, 6.05, 2.4);
  S2(s => {
    beam(b, s * 1.08, .97, 7.88, .13); b.box(.12, .1, .04, s * .84, .97, 7.86, AMBER, { bevel: 0 }); hook(b, s * .5, .82, 7.82); b.box(.05, .3, .5, s * 1.37, .92, 6.95, 'd', { bevel: 0 });
    /* flat-topped mudguards over the front wheel and the pair behind */
    const g = (z0, z1, k = .5) => { bx(b, .62, .07, z1 - z0, s * X, 1.42, (z0 + z1) / 2, 'p', .02); for (const e of [-1, 1]) { const z = e < 0 ? z0 : z1; rod(b, [s * X, 1.41, z], [s * X, 1.0, z + e * k], .06, .62, 'p'); } };
    g(5.1, 6.05); g(.35, 2.35); g(-5.3, -3.35, .4); bx(b, .5, .5, 1.5, s * 1.05, .95, 3.75, PD, .04); bx(b, .14, .08, 1.3, s * 1.2, 1.28, 3.75, 'd', .02);
  });
  /* behind the cab: spare wheel in its rack and paired air cleaners on the right, cabinets on the left, second spare low down */
  const st = (x, y, z) => { b.lathe([[.32, -.22], [.58, -.22], [.64, -.15], [.64, .15], [.58, .22], [.32, .22]], x, y, z, 'k', { axis: 'x', seg: 18, crease: .6, rough: .95 }); b.lathe([[.001, -.1], [.32, -.1], [.34, .1], [.001, .1]], x, y, z, PD, { axis: 'x', seg: 12, crease: .5 }); };
  st(-1.08, 2.12, 5.2); for (const z of [4.62, 5.78]) rod(b, [-1.36, 1.45, z], [-1.36, 2.6, z], .06, .06, 'p'); rod(b, [-1.36, 2.6, 4.62], [-1.36, 2.6, 5.78], .06, .06, 'p'); rod(b, [-1.36, 1.8, 4.62], [-1.36, 1.8, 5.78], .06, .06, 'p');
  for (const z of [3.95, 4.42]) { b.cyl(.21, .7, -.85, 2.45, z, 'p', { rz: HP, seg: 14 }); b.cyl(.23, .06, -1.18, 2.45, z, 'd', { rz: HP, seg: 14 }); } bx(b, 1.0, .5, 1.1, -.7, 1.95, 4.2, PD, .04);
  bx(b, .85, 1.55, .75, .92, 2.1, 5.5, 'p', .05); bx(b, .95, .85, 1.35, .88, 1.8, 4.35, 'p', .05); vent(b, 1.36, 1.85, 4.35, .5, .9, 1, 5); for (const z of [3.95, 4.7]) b.cyl(.13, .3, .85, 2.35, z, 'd', { seg: 10 }); st(1.1, 1.05, 2.98);

  /* trailer: gooseneck over the tractor's rear axles, stepping down to a flat bed between lockers */
  blk(b, [[.62, 1.55, 2.95], [.62, 1.86, 2.95], [.85, 1.5, -.55], [.85, 1.92, -.35]], 'p', .04); blk(b, [[1.1, 1.92, -.3], [1.1, 1.5, -.5], [1.32, 1.52, -1.5], [1.32, .78, -1.1], [1.2, 1.2, -.75]], 'p', .04);
  bx(b, 2.7, .2, 4.75, 0, 1.44, -3.35, 'p', .03); b.box(1.2, .5, 4.6, 0, 1.12, -3.35, 'd'); S2(s => {
    bx(b, .5, .72, 1.75, s * 1.1, 1.08, -1.95, 'p', .04); for (const z of [-2.5, -1.95, -1.4]) b.box(.02, .5, .03, s * 1.352, 1.08, z, PDD, { bevel: 0 }); b.box(.02, .03, 1.7, s * 1.352, 1.3, -1.95, PDD, { bevel: 0 });
    b.cyl(.27, .06, s * 1.4, 1.02, -2.72, PD, { rz: HP, seg: 14 });
    for (let i = 0; i < 6; i++) b.box(.04, .16, .5, s * 1.36, 1.46, -3.05 - i * .55, PD, { bevel: 0 });
    /* splayed landing legs, jacks at the tail set down on their pads */
    for (const d of [-.32, .32]) rod(b, [s * .8, .8, -1.55 + d * .4], [s * .8, .06, -1.55 + d], .08, .1, 'd'); b.box(.34, .05, .85, s * .8, .04, -1.55, 'd');
    rod(b, [s * 1.0, 1.3, -5.65], [s * 1.62, 1.15, -5.72], .16, .16, 'p'); b.cyl(.08, 1.05, s * 1.62, .62, -5.72, 's', { seg: 8 }); b.cyl(.13, .5, s * 1.62, 1.05, -5.72, 'p', { seg: 10 }); b.cyl(.27, .06, s * 1.62, .06, -5.72, 'd', { seg: 14 }); b.box(.2, .1, .04, s * 1.15, 1.36, -5.74, TAIL, { bevel: 0 });
  });
  /* bed: raised walkways, hatches and pipe runs */
  S2(s => { bx(b, .42, .06, 3.9, s * .95, 1.57, -3.1, PD, .015); for (const z of [-1.6, -2.7]) bx(b, .34, .05, .6, s * .95, 1.61, z, 'd', .01); rod(b, [s * .55, 1.6, -1.2], [s * .55, 1.6, -3.6], .05, .05, IRON); }); bx(b, .7, .07, .8, 0, 1.57, -2.2, PDD, .02); for (let i = 0; i < 5; i++) b.box(1.3, .03, .05, 0, 1.94, .2 + i * .28, PDD, { bevel: 0 });
  /* launch control and generator housing on the neck, cable reels beside it */
  blk(b, [[.8, 1.92, 1.75], [.8, 1.92, 3.05], [.86, 2.2, 1.7], [.86, 2.2, 3.15], [.78, 3.02, 1.85], [.78, 2.92, 2.95]], 'p', .05); vent(b, -.87, 2.55, 2.4, .5, .8, -1, 5); vent(b, .87, 2.55, 2.4, .5, .8, 1, 5); bx(b, .5, .16, .5, .3, 3.05, 2.4, PD, .03); b.cyl(.12, .28, -.4, 3.1, 2.1, 'd', { seg: 10 });
  S2(s => { b.lathe([[.001, -.3], [.38, -.3], [.38, -.25], [.25, -.24], [.25, .24], [.38, .25], [.38, .3], [.001, .3]], s * .48, 2.3, 1.2, s > 0 ? REEL : 'd', { axis: 'x', seg: 16, crease: .5 }); rod(b, [s * .84, 1.9, .95], [s * .84, 2.34, 1.2], .06, .06, 'p'); rod(b, [s * .84, 1.9, 1.45], [s * .84, 2.34, 1.2], .06, .06, 'p'); });

  /* erector mast between the front tubes, its two rams, and the clamps that carry the tubes */
  bx(b, .84, 5.5, .5, 0, 3.95, -6.18, 'p', .05); bx(b, .5, 5.0, .3, 0, 3.7, -5.85, PD, .04); bx(b, 1.0, .9, .9, 0, 1.45, -5.9, PD, .06); for (let i = 0; i < 6; i++) b.box(.88, .07, .56, 0, 1.9 + i * .82, -6.18, PDD, { bevel: 0 });
  S2(s => { rod(b, [s * .32, 1.6, -3.9], [s * .32, 2.95, -5.1], .2, .2, 'p'); rod(b, [s * .32, 2.95, -5.1], [s * .32, 3.75, -5.75], .11, .11, 's'); bx(b, .2, .3, .4, s * .32, 1.62, -3.8, 'd', .03); });
  for (const y of [1.55, 4.35]) { bx(b, 2.9, .16, .3, 0, y, -5.78, PD, .03); S2(s => { rod(b, [s * .4, y, -6.3], [s * .69, y, -6.8], .14, .2, PD); rod(b, [s * 1.42, y, -5.78], [s * 1.6, y, -6.05], .1, .16, PD); }); }
  /* sealed tubes: hoops every 0.75 m, a clamping collar half way, domed lids */
  for (const [x, z] of TUBES) {
    b.lathe([[.001, .02], [.3, .05], [.47, .16], [.5, .24], [.5, 7.62], [.47, 7.72], [.3, 7.8], [.001, 7.83]], x, 0, z, TUBE, { axis: 'y', seg: 20, crease: .7 }); for (let i = 0; i < 10; i++) b.lathe([[.5, -.035], [.535, -.03], [.535, .03], [.5, .035]], x, .45 + i * .75, z, RIM, { axis: 'y', seg: 20, crease: .5 });
    for (const y of [1.55, 4.35]) b.cyl(.545, .15, x, y, z, 'd', { seg: 20 }); b.lathe([[.545, 7.3], [.55, 7.56], [.5, 7.7], [.32, 7.82], [.001, 7.86]], x, 0, z, 't', { axis: 'y', seg: 20, crease: .7 });
  }
}
/* stands the rig on a building's pad: k units a metre, turned by `a`, its middle at the pad's */
export function s400(b, y, k, a) {
  const n = new Map([...b.parts].map(([q, l]) => [q, l.length])), g = b.grime; b.grime = .5; rig(b); b.grime = g;
  const M = new THREE.Matrix4().makeTranslation(0, y, 0).multiply(new THREE.Matrix4().makeRotationY(a)).multiply(new THREE.Matrix4().makeScale(k, k, k)); for (const [q, l] of b.parts) for (let i = n.get(q) || 0; i < l.length; i++) l[i].applyMatrix4(M);
  const [x, z] = [0, -6.7 * k]; b.meta.muzzle = [x * Math.cos(a) + z * Math.sin(a), y + 7.9 * k, z * Math.cos(a)]; b.meta.recoil = 0; b.meta.h = 7.9 * k;
}
