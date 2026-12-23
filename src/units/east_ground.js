/* Ground vehicles of China, Russia and North Korea. Registers into the tables of armor.js and wheeled.js under its own type names. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { CRATE, CANVAS } from './common.js';
import { TANK, IFV, SPG } from './armor.js';
import { CAR, TRUCK, bar, rail } from './wheeled.js';
import { TAU, PD, PDD, IRON, LAMP, LENS, flat, chunk, blk, plate, bx, pipe, trk, tire, lid, cup, eye, smk, deck, vent, beam, tail, hook, whip, cable, bin, barrel2, kord, cannon, auto, mouth, pane, raise, tiles, skirt, slope, onq, tub, basket, guard, frame, cabin, bumper } from './east_kit.js';

const CG = flat(0x414b38, .5, .35), RG = flat(0x353c39, .5, .35), KG = flat(0x43422a, .5, .35), AESA = [0x26333a, 0, 0, .4, 0, .28], ROPE = [0x8a7a58, 0, 0, 0, 0, .95];
/* panel of team paint let into a flat top */
const flash = (b, w, d, x, y, z, o = {}) => bx(b, w, .03, d, x, y + .012, z, 't', .01, o);

/* ================= China ================= */
/* ZBL-08 hull: long wedge nose, sides leaning in above the wheels, wheels in two pairs */
function zbl(b, roof = -2.75) {
  const W = 1.38, zs = [2.0, .98, -.78, -1.8];
  blk(b, [[.8, .5, 2.2], [.8, .5, -2.55], [.8, 1.12, -2.86], [.8, 1.12, 2.4], [.8, .86, 2.86]], 'p', .05);
  blk(b, [[.92, 1.0, 3.12], [W, 1.12, 2.1], [W, 1.12, -2.9], [1.04, 1.78, 1.15], [1.04, 1.78, roof]], 'p', .05); blk(b, [[.92, .98, 3.1], [.92, .82, 2.95], [1.3, .94, 2.2], [1.3, 1.1, 2.1], [.9, 1.08, 2.4]], PD, .03);
  for (const z of zs) for (const s of [-1, 1]) { tire(b, s * 1.14, .47, z, .47, .4, s); b.box(.3, .12, .3, s * .85, .56, z, IRON, { bevel: 0 }); }
  /* folded wave board, driver and commander hatches, engine louvres on the right of the nose */
  const g = slope(1.15, 1.78, 3.12, 1.0); g.put(b, 1.72, .05, .62, 0, 1.62, .04, PD, .02); for (const s of [-1, 1]) g.put(b, .06, .05, .7, s * .5, 1.6, .075, 'd', .01);
  { const [y, z] = g.P(.62, .03); deck(b, .72, .74, .42, y, z, 6, { rx: g.a }); } lid(b, -.48, 1.79, .72, .25); lid(b, -.48, 1.79, .06, .24); for (const [x, z] of [[-.7, .98], [-.48, 1.04], [-.26, .98]]) b.box(.17, .09, .06, x, 1.83, z, 'g', { bevel: 0 });
  for (const s of [-1, 1]) {
    beam(b, s * .98, 1.3, 2.36, .1); b.box(.24, .05, .22, s * .98, 1.4, 2.32, 'p', { bevel: 0 }); hook(b, s * .6, .8, 3.0);
    /* side: firing ports, bins between the wheel pairs, exhaust on the right */
    for (const z of [-.35, -1.2, -2.05]) { b.cyl(.07, .05, s * 1.2, 1.5, z, 'k', { rz: HP + s * .5, seg: 8 }); b.box(.05, .1, .2, s * 1.14, 1.62, z, 'g', { rz: s * .48, bevel: 0 }); }
    bin(b, .3, .4, .72, s * 1.2, .86, .1, s, PD); for (const z of [2.0, .98, -.78, -1.8]) b.box(.03, .05, .5, s * 1.4, 1.1, z, 'd', { bevel: 0 }); tail(b, s * 1.12, 1.3, -2.9); b.cyl(.2, .22, s * .62, .66, -2.88, 'd', { rx: HP, seg: 12 }); b.cyl(.15, .23, s * .62, .66, -2.89, 'k', { rx: HP, seg: 10 });
  }
  b.box(1.1, .82, .04, 0, 1.28, -2.915, PD); b.box(.05, .16, .05, .4, 1.3, -2.94, 'm', { bevel: 0 }); pipe(b, 1.28, 1.42, 0, .8, .09, IRON, { z: .5 }); b.box(.16, .16, .7, 1.26, 1.42, .92, 'd'); hook(b, .85, .9, -2.92); hook(b, -.85, .9, -2.92);
  return g;
}
/* six-barrel gun: turning barrels in clamps ahead of a fat breech housing */
const gatling = (b, x, y, z, L, r = .036, R = .1) => {
  b.lathe([[.001, -.3], [R * 1.7, -.28], [R * 1.9, -.1], [R * 1.9, .34], [R * 1.5, .42], [.001, .44]], x, y, z, 'd', { seg: 14, crease: .5 });
  for (let i = 0; i < 6; i++) { const a = i * TAU / 6; b.lathe([[r, .4], [r, L - .02], [r * .55, L], [r * .5, L - .1]], x + Math.cos(a) * R, y + Math.sin(a) * R, z, IRON, { seg: 7, crease: .5 }); }
  for (const q of [.55, L * .62, L - .16]) b.lathe([[R * .5, q], [R + r * 1.6, q], [R + r * 1.6, q + .07], [R * .5, q + .07]], x, y, z, 'k', { seg: 14, crease: .4 }); b.cyl(.03, L - .3, x, y, z + L / 2, 'k', { rx: HP, seg: 6 });
};
Object.assign(TANK, {
  /* Type 96B: low hull, arrow-shaped turret front of FY-4 bricks, racks round the bustle */
  ztz96(b) {
    trk(b, 2.48, 5.0, .88, 6, .58, { sk: 1 });
    const g = tub(b, { w: 1.54, wi: .93, y1: 1.12, zb: -2.55, zg: 1.3, zn: 2.55, yn: .72, zf: 1.98 }); g.grid(b, -.88, .88, 4, .16, 1.2, 3, .1, 'p'); g.put(b, 1.8, .06, .05, 0, 1.27, .05, 'd', .01); lid(b, 0, 1.12, 1.02, .23); b.box(.3, .08, .06, 0, 1.17, 1.3, 'g', { bevel: 0 });
    for (const s of [-1, 1]) {
      skirt(b, s, 1.5, .48, 1.08, .5, 2.05, 3, 'p', .13, .035); skirt(b, s, 1.5, .52, 1.05, -2.42, .46, 5, PD, .05); beam(b, s * 1.12, 1.07, 2.2, .095); b.box(.3, .03, .26, s * 1.12, 1.19, 2.16, 'd', { bevel: 0 }); hook(b, s * .62, .62, 2.55); tail(b, s * 1.3, .96, -2.66); barrel2(b, s * .72, 1.06, -2.82, .25, 1.1, PD);
      bin(b, .42, .16, 1.2, s * 1.28, 1.2, -1.5, s);
    }
    deck(b, 1.6, .78, 0, 1.13, -2.02, 7); b.box(1.5, .03, .5, 0, 1.135, -1.28, PD, { bevel: 0 }); b.cyl(.09, 2.3, 0, .82, -2.62, 0x5b4a34, { rz: HP, seg: 8, rough: .95 }); vent(b, -1.55, .98, -1.4, .14, .5, -1, 3);
    b.part('turret', [0, 1.12, -.25]); b.lathe([[1.1, 0], [1.1, .08]], 0, 1.1, -.25, 'd', { axis: 'y', seg: 20 });
    blk(b, [[.34, 1.17, 1.05], [1.06, 1.17, .25], [1.08, 1.17, -.95], [.86, 1.24, -1.3], [.3, 1.72, .72], [.9, 1.76, .1], [.92, 1.76, -.95], [.78, 1.74, -1.26]], 'p', .05);
    for (const s of [-1, 1]) {
      /* arrow head: two rows of bricks meeting at a sharp nose line */
      tiles(b, [[s * .26, 1.42, 1.86], [s * .26, 1.72, 1.0], [s * .26, 1.45, .98]], [[s * 1.42, 1.42, .62], [s * 1.42, 1.74, -.04], [s * 1.42, 1.45, -.1]], 4, 'p', .03); tiles(b, [[s * .26, 1.4, 1.84], [s * .26, 1.2, 1.3], [s * .26, 1.4, .98]], [[s * 1.4, 1.4, .6], [s * 1.4, 1.2, .1], [s * 1.4, 1.4, -.12]], 4, PD, .03);
      /* side boxes with team lids, smoke tubes, bricks on the roof edge */
      bin(b, .36, .42, .78, s * 1.24, 1.47, -.55, s, PD); flash(b, .32, .7, s * 1.24, 1.68, -.55); bin(b, .32, .4, .5, s * 1.2, 1.47, -1.24, s, PD); smk(b, s * 1.5, 1.58, .04, 5, s, { dz: -.13, tilt: 1.0, fan: .25 });
      tiles(b, [[s * .3, 1.75, .62], [s * .3, 1.82, .62], [s * .3, 1.83, .28], [s * .3, 1.76, .28]], [[s * .86, 1.77, .12], [s * .86, 1.84, .12], [s * .86, 1.84, -.2], [s * .86, 1.77, -.2]], 2, 'p', .015);
    }
    basket(b, .98, -1.3, -1.8, 1.28, 1.66); bx(b, .7, .28, .36, -.45, 1.45, -1.56, CANVAS, .08); bx(b, .8, .22, .34, .45, 1.42, -1.56, PD, .06);
    cup(b, .44, 1.75, -.35, .33, .16); kord(b, .44, 2.16, -.02, 1.1); lid(b, -.45, 1.76, -.5, .25); eye(b, -.42, 1.95, .22, .36, .32, .42, { gl: LENS }); b.cyl(.13, .14, .02, 1.82, -.02, 'd', { seg: 12 }); eye(b, .02, 2.0, -.02, .26, .26, .28, { gl: LENS }); b.cyl(.05, .5, -.1, 1.98, -1.0, 'm', { seg: 6 }); b.sph(.07, -.1, 2.25, -1.0, 'd', { seg: 8 }); whip(b, -.8, 1.75, -1.1); flash(b, .7, .5, 0, 1.75, -.98);
    cannon(b, .088, 3.7, 1.42, .95, { m: [.62, .44, .72], sl: [[.2, .44], [.62, .95]], ev: [.46, .6], col: CG, mc: PD }); b.box(.12, .1, .14, 0, 1.55, 4.5, 'd');
    b.meta.mh = 2.4;
  },
  /* Type 100: three hatches across the bow, small faceted turret with nobody in it, flat radar faces at its corners, GL-6 launchers on top */
  ztz100(b) {
    trk(b, 2.72, 5.7, .92, 6, .62, { sk: 1 });
    const g = tub(b, { w: 1.68, wi: 1.02, y0: .44, y1: 1.2, fy: 1.0, zb: -2.9, zg: 1.35, zn: 2.9, yn: .8, zf: 2.3 }); g.put(b, 1.94, .1, 1.05, 0, .92, .04, 'p', .04); g.put(b, .04, .02, 1.05, 0, .92, .1, 'k', .005); for (const s of [-1, 1]) g.put(b, .04, .02, 1.05, s * .6, .92, .1, 'k', .005);
    for (const x of [-.66, 0, .66]) { lid(b, x, 1.2, 1.12, .25); for (const k of [-1, 0, 1]) b.box(.13, .08, .06, x + k * .15, 1.25, 1.46 - Math.abs(k) * .05, 'g', { ry: k * .4, bevel: 0 }); }
    for (const s of [-1, 1]) {
      /* one deep skirt from bow to stern, its upper edge leaning in */
      tiles(b, [[s * 1.64, .46, 2.36], [s * 1.8, .5, 2.36], [s * 1.8, .96, 2.36], [s * 1.62, 1.18, 2.36]], [[s * 1.64, .46, -2.75], [s * 1.8, .5, -2.75], [s * 1.8, .96, -2.75], [s * 1.62, 1.18, -2.75]], 7, i => i % 7 === 0 ? 't' : i < 5 ? 'p' : PD, .03);
      pane(b, [[s * .98, .93, 2.7], [s * 1.56, .93, 2.62], [s * 1.56, 1.06, 2.5], [s * .98, 1.06, 2.56]], .02, LAMP, [0, .3, 1]); hook(b, s * .7, .66, 2.92); tail(b, s * 1.42, 1.02, -2.98, .3); vent(b, s * 1.63, 1.09, -2.2, .12, .8, s, 3);
    }
    deck(b, 1.9, 1.0, 0, 1.21, -2.25, 8); blk(b, [[.9, .62, -3.02], [.9, 1.12, -3.02], [.9, 1.12, -2.86], [.9, .62, -2.86]], PD, .03); for (const s of [-1, 1]) b.box(.6, .22, .04, s * .5, .94, -3.03, 'k', { bevel: 0 });
    b.part('turret', [0, 1.2, -.35]); b.lathe([[1.08, 0], [1.08, .08]], 0, 1.18, -.35, 'd', { axis: 'y', seg: 20 });
    const A = [[.4, 1.26, 1.25], [1.1, 1.26, .3], [1.18, 1.26, -1.35], [.9, 1.26, -1.95]], T = [[.3, 1.78, .85], [.76, 1.94, .1], [.86, 1.96, -1.25], [.68, 1.92, -1.7]]; blk(b, [...A, ...T], 'p', .05); blk(b, [[.34, 1.24, 1.2], [.98, 1.24, .2], [1.0, 1.24, -1.3], [.7, 1.24, -1.8], [.34, 1.3, 1.2], [.98, 1.3, .2], [1.0, 1.3, -1.3], [.7, 1.3, -1.8]], 'k', .02);
    for (const s of [-1, 1]) {
      const q = v => [v[0] * s, v[1], v[2]]; pane(b, onq([q(A[0]), q(A[1]), q(T[1]), q(T[0])], .3, .92, .24, .8), .03, AESA, [s, .4, .8]); pane(b, onq([q(A[2]), q(A[3]), q(T[3]), q(T[2])], .1, .82, .26, .82), .03, AESA, [s, .4, -.8]);
      /* side module with a team face, launcher of four interceptors on a turning base */
      tiles(b, [[s * 1.08, 1.32, .2], [s * 1.2, 1.36, .2], [s * 1.04, 1.76, .1], [s * .9, 1.76, .1]], [[s * 1.12, 1.32, -1.3], [s * 1.26, 1.36, -1.3], [s * 1.1, 1.76, -1.22], [s * .94, 1.76, -1.22]], 3, i => i === 2 ? 't' : 'p', .03);
      b.cyl(.27, .1, s * .58, 2.0, -.95, 'd', { seg: 14 }); for (const [k, j] of [[-1, 0], [1, 0], [-1, 1], [1, 1]]) { const e = { rx: HP - .45, seg: 10 }; b.cyl(.105, .56, s * .58 + k * .12, 2.14 + j * .22, -.93 + j * -.1, 'd', e); b.cyl(.08, .57, s * .58 + k * .12, 2.142 + j * .22, -.926 + j * -.1, 'k', e); } bx(b, .54, .14, .3, s * .58, 2.08, -1.02, PD, .02, { rx: -.45 });
      smk(b, s * .98, 1.86, .06, 3, s, { dz: -.12, tilt: 1.1 });
    }
    flash(b, 1.0, .42, 0, 1.955, -1.42); flash(b, .5, .5, 0, 1.94, -.2, { rx: .0 });
    b.cyl(.2, .12, 0, 2.0, -.62, 'd', { seg: 12 }); eye(b, -.2, 2.24, -.6, .26, .34, .3, { gl: LENS }); kord(b, .1, 2.24, -.55, 1.15); eye(b, -.38, 1.96, .42, .3, .26, .36, { gl: LENS }); eye(b, .38, 1.96, .42, .24, .22, .34, { gl: LENS }); whip(b, -.6, 1.9, -1.55, 1.3); b.cyl(.09, .2, .55, 2.0, -1.55, 'd', { seg: 8 });
    cannon(b, .1, 4.1, 1.58, 1.05, { m: [.68, .46, .62], sl: [[.2, .5], [.62, .93]], ev: [.5, .6], col: CG, mc: 'p' }); b.box(.13, .12, .16, 0, 1.74, 4.95, 'd');
    b.meta.mh = 2.9;
  },
});
Object.assign(IFV, {
  zbl08(b) {
    zbl(b); flash(b, 1.6, .46, 0, 1.78, -2.3); for (const s of [-1, 1]) { lid(b, s * .5, 1.78, -1.72, .24); whip(b, s * .92, 1.76, -2.62, 1.5); }
    b.part('turret', [0, 1.78, -.7]); b.lathe([[.84, 0], [.84, .07]], 0, 1.77, -.7, 'd', { axis: 'y', seg: 18 });
    blk(b, [[.3, 1.84, .42], [.82, 1.84, -.1], [.86, 1.84, -1.1], [.6, 1.84, -1.42], [.26, 2.2, .14], [.6, 2.26, -.2], [.62, 2.26, -1.05], [.46, 2.24, -1.28]], 'p', .045);
    for (const s of [-1, 1]) { smk(b, s * .84, 2.12, -.18, 3, s, { dz: -.14 }); bin(b, .2, .28, .62, s * .88, 2.0, -.86, s, 't'); }
    lid(b, -.28, 2.26, -.75, .24); lid(b, .32, 2.26, -.82, .22); eye(b, .34, 2.4, -.28, .3, .28, .34, { gl: LENS }); b.cyl(.11, .1, -.3, 2.3, -.24, 'd', { seg: 10 }); eye(b, -.3, 2.44, -.24, .24, .22, .26, { gl: LENS }); flash(b, .6, .24, 0, 2.25, -1.12);
    b.part('barrel', [0, 2.03, .2], 'turret'); blk(b, [[.24, 1.9, .1], [.24, 2.18, .1], [.15, 1.94, .6], [.15, 2.12, .6]], PD, .03); auto(b, 0, 2.03, .5, 2.05, .046, CG); auto(b, .15, 2.03, .45, .5, .02);
    b.meta.muzzle = [0, 2.03, 2.55]; b.meta.recoil = .12; b.meta.mh = 2.7;
  },
  /* PGL-625: the same chassis under a tall turret, six-barrel gun in the middle, four missile canisters a side, search radar behind */
  pgl625(b) {
    zbl(b);
    b.part('turret', [0, 1.78, -.95]); b.lathe([[1.02, 0], [1.02, .1]], 0, 1.77, -.95, 'd', { axis: 'y', seg: 20 });
    blk(b, [[.46, 1.87, .22], [.84, 1.87, -.1], [.9, 1.87, -1.7], [.7, 1.87, -2.05], [.4, 2.3, .1], [.62, 2.58, -.45], [.66, 2.62, -1.7], [.56, 2.5, -1.98]], 'p', .05);
    flash(b, 1.1, .5, 0, 2.6, -1.4, { rx: .02 }); vent(b, .9, 2.12, -1.35, .34, .6, 1, 5); vent(b, -.9, 2.12, -1.35, .34, .6, -1, 5);
    /* tracking radar and camera head over the gun */
    b.cyl(.16, .14, 0, 2.62, -.62, 'd', { seg: 12 }); bx(b, .74, .44, .32, 0, 2.88, -.62, 'p', .05); b.cyl(.17, .05, -.15, 2.9, -.45, 'd', { rx: HP, seg: 16 }); b.cyl(.15, .06, -.15, 2.9, -.445, AESA, { rx: HP, seg: 16 }); b.box(.2, .14, .03, .2, 2.96, -.45, 'k', { bevel: 0 }); b.box(.16, .1, .04, .2, 2.96, -.45, LENS, { bevel: 0 }); b.cyl(.05, .05, .2, 2.79, -.45, 'g', { rx: HP, seg: 8 });
    const muz = raise(b, .16, 2.18, -.05, () => {
      b.part('barrel', [0, 2.18, -.05], 'turret'); blk(b, [[.34, 1.98, -.2], [.34, 2.4, -.2], [.22, 2.04, .5], [.22, 2.34, .5]], 'p', .04); gatling(b, 0, 2.18, .5, 1.95, .04, .11);
      for (const s of [-1, 1]) { bx(b, .16, .3, .5, s * .92, 2.22, -.35, 'd', .03); bx(b, .62, .62, .1, s * 1.2, 2.24, -.9, 'd', .02); bx(b, .62, .62, .1, s * 1.2, 2.24, .02, 'd', .02); for (const [i, j] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) { const x = s * 1.2 + i * .145, y = 2.24 + j * .145; b.lathe([[.001, -1.25], [.115, -1.25], [.13, -1.2], [.13, .36], [.115, .4], [.1, .34], [.001, .34]], x, y, 0, CG, { seg: 10, crease: .5 }); b.cyl(.098, .03, x, y, .35, 'k', { rx: HP, seg: 10 }); } }
    });
    b.part('radar', [0, 2.62, -1.78], 'turret'); b.cyl(.09, .3, 0, 2.74, -1.78, 'd', { seg: 10 }); bx(b, 1.3, .56, .12, 0, 3.14, -1.78, 'p', .03, { rx: -.12 }); b.box(1.18, .46, .03, 0, 3.143, -1.712, AESA, { rx: -.12, bevel: 0 }); for (let i = 1; i < 6; i++) b.box(.015, .46, .012, -.59 + i * .197, 3.145, -1.693, 'k', { rx: -.12, bevel: 0 }); b.box(1.0, .3, .05, 0, 3.14, -1.86, 'd', { rx: -.12, bevel: 0 });
    b.meta.muzzle = muz([0, 2.18, 2.5]); b.meta.muzzle2 = muz([1.2, 2.24, .5]); b.meta.recoil = .05; b.meta.elev = .3; b.meta.mh = 3.4;
  },
});
Object.assign(SPG, {
  /* PLZ-05: engine in the bow, slab-sided turret over the back half, 52-calibre barrel well past the nose */
  plz05(b) {
    trk(b, 2.44, 5.5, .9, 6, .56);
    const g = tub(b, { w: 1.52, wi: .94, y0: .46, y1: 1.28, fy: 1.02, zb: -2.78, zg: 1.35, zn: 2.8, yn: .74, zf: 2.1 }); { const [y, z] = g.P(.62, .03); deck(b, .9, .92, .44, y, z, 7, { rx: g.a }); } lid(b, -.6, 1.28, .95, .26); for (const k of [-1, 0, 1]) b.box(.15, .08, .06, -.6 + k * .18, 1.33, 1.28 - Math.abs(k) * .05, 'g', { ry: k * .4, bevel: 0 });
    for (const s of [-1, 1]) { beam(b, s * 1.14, 1.16, 2.24, .1); b.box(.3, .22, .03, s * 1.14, 1.17, 2.14, 'd', { bevel: 0 }); hook(b, s * .64, .64, 2.82); skirt(b, s, 1.5, .84, 1.08, -2.6, 2.0, 6, PD, .04); tail(b, s * 1.32, 1.12, -2.86); b.cyl(.2, .14, s * .5, .66, -2.86, 'd', { rx: HP, seg: 10 }); }
    b.box(1.0, .62, .05, 0, 1.0, -2.8, PD); vent(b, 1.53, 1.17, 1.3, .16, .7, 1, 3); g.put(b, 1.7, .06, .05, 0, 1.32, .03, 'd', .01);
    b.part('turret', [0, 1.28, -1.1]); b.lathe([[1.2, 0], [1.2, .08]], 0, 1.27, -1.1, 'd', { axis: 'y', seg: 20 });
    blk(b, [[1.02, 1.36, .62], [1.46, 1.36, .1], [1.5, 1.36, -2.35], [1.3, 1.36, -2.85], [.86, 2.2, .2], [1.2, 2.44, -.35], [1.24, 2.46, -2.3], [1.1, 2.42, -2.72]], 'p', .06);
    for (const s of [-1, 1]) {
      /* side door, stowage rack along the flank, smoke tubes on the cheek */
      const Q = [[s * 1.46, 1.36, .1], [s * 1.5, 1.36, -2.35], [s * 1.24, 2.46, -2.3], [s * 1.2, 2.44, -.35]]; pane(b, onq(Q, .1, .36, .1, .8), .025, PD, [s, .3, 0]); bin(b, .2, .5, .62, s * 1.52, 1.7, -1.3, s, 't'); bin(b, .2, .5, .7, s * 1.52, 1.7, -2.0, s, PD); smk(b, s * 1.36, 2.1, .1, 4, s, { dz: -.13, r: .065 }); lid(b, s * .66, 2.44, -2.05, .28);
    }
    flash(b, 1.7, .62, 0, 2.455, -1.35, { rx: .01 }); for (const k of [-1, 1]) b.box(.03, .03, 1.7, k * .92, 2.47, -1.4, 'd', { bevel: 0 });
    basket(b, 1.0, -2.8, -3.25, 1.5, 2.1); bx(b, .8, .4, .34, -.42, 1.78, -3.02, CANVAS, .09); bx(b, .78, .3, .32, .5, 1.72, -3.02, PD, .05);
    cup(b, .66, 2.42, -.72, .34, .18); kord(b, .66, 2.86, -.42, 1.1, { sh: 1 }); lid(b, -.66, 2.43, -.85, .28); eye(b, -.6, 2.58, -.32, .34, .32, .38, { gl: LENS }); b.cyl(.12, .14, .06, 2.5, -.5, 'd', { seg: 10 }); eye(b, .06, 2.68, -.5, .28, .26, .28, { gl: LENS }); whip(b, -1.0, 2.42, -2.5, 1.6); whip(b, 1.0, 2.42, -2.5, 1.6);
    const muz = raise(b, .14, 1.86, .2, () => cannon(b, .112, 5.5, 1.86, .3, { m: [.92, .7, .66], br: 1, ev: [.52, .62], sl: [[.2, .3]], col: CG, mc: PD, rc: .6 }));
    b.meta.muzzle = muz([0, 1.86, 5.8]); b.meta.elev = .22; b.meta.mh = 3.2;
  },
});
/* 8x8 launcher carrier: flat-fronted cab ahead of the first axle, engine bay behind it, jacks down */
function wanshan(b, crew) {
  const zs = [2.5, 1.12, -1.62, -3.0]; frame(b, -4.1, 3.7, zs, 1.14, .56, .46);
  cabin(b, { w: 1.36, wt: 1.22, y0: .86, yb: 1.66, y1: 2.42, z0: 3.02, zb: 4.26, zf: 4.34, zt: 3.94, win: [[.14, .8]], split: 1 }); bumper(b, 1.34, .82, 4.34, PD, .34); b.box(1.5, .34, .03, 0, 1.3, 4.325, 'k', { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(1.46, .03, .04, 0, 1.18 + i * .08, 4.34, PD, { bevel: 0 });
  for (const s of [-1, 1]) { b.box(.05, .5, .03, s * .3, 2.0, 4.2, 'k', { rx: -.48, bevel: 0 }); b.box(.4, .1, .3, s * 1.2, .6, 3.5, 'd', { bevel: 0 }); }
  if (crew) { cabin(b, { w: 1.36, wt: 1.26, y0: 1.2, yb: 1.72, y1: 2.42, z0: 1.72, zb: 2.96, zf: 2.96, zt: 2.96, win: [[.12, .5], [.6, .9]] }); lid(b, .5, 2.42, 2.3, .26); }
  else { blk(b, [[1.3, 1.2, 2.98], [1.3, 1.2, 1.5], [1.2, 1.98, 2.92], [1.2, 1.98, 1.56]], 'p', .05); deck(b, 1.7, 1.0, 0, 1.99, 2.24, 7); for (const s of [-1, 1]) vent(b, s * 1.265, 1.6, 2.2, .46, .9, s, 6); pipe(b, 1.05, 2.1, 0, .7, .08, IRON, { z: 1.7 }); }
  blk(b, [[1.3, 1.12, 1.46], [1.3, 1.12, -4.1], [1.3, 1.3, 1.46], [1.3, 1.3, -4.1]], PD, .03);
  for (const s of [-1, 1]) {
    for (const z of zs) guard(b, s * 1.14, .56, z, .56, .48); bin(b, .4, .5, 1.5, s * 1.14, .86, -.22, s); b.cyl(.24, 0.01, s * 1.14, .8, .4, 'd', { seg: 6 }); tail(b, s * 1.16, 1.0, -4.14);
    /* jacks */
    for (const z of [-3.86, .42]) { bx(b, .24, .7, .26, s * 1.36, .92, z, PD, .03); b.cyl(.07, .5, s * 1.36, .4, z, 's', { seg: 8 }); b.cyl(.22, .06, s * 1.36, .06, z, 'd', { seg: 10 }); }
    rail(b, [[s * 1.26, 1.3, 1.3], [s * 1.26, 1.62, 1.3], [s * 1.26, 1.62, .2], [s * 1.26, 1.3, .2]], .018, 'd', 4);
  }
}
/* launch pod: ribbed box with n tubes in its face; T lists their centres from the pod's middle */
const pod = (b, x, y, z0, z1, w, h, col, T, r, cap) => {
  const L = z1 - z0, zc = (z0 + z1) / 2; bx(b, w, h, L, x, y, zc, col, .035); for (let i = 0; i <= 5; i++) bx(b, w + .07, h + .07, .09, x, y, z0 + .08 + i * (L - .16) / 5, 'd', .015); for (const k of [-1, 1]) b.box(.06, .06, L, x + k * w * .27, y + h / 2 + .02, zc, 'd', { bevel: 0 });
  for (const [u, v] of T) { if (cap) { bx(b, r * 1.86, r * 1.86, .08, x + u, y + v, z1 + .03, cap, .02); b.cyl(r * .5, .1, x + u, y + v, z1 + .04, 'd', { rx: HP, seg: 10 }); } else mouth(b, x + u, y + v, z1 + .03, r); b.cyl(r, .03, x + u, y + v, z0 - .01, 'k', { rx: HP, seg: 10 }); }
};
const cradle = (b, z, w = 1.0) => { b.lathe([[.001, 0], [w, 0], [w, .12], [w * .84, .2], [.001, .2]], 0, 1.3, z, 'd', { axis: 'y', seg: 20 }); blk(b, [[.62, 1.46, z + .9], [.62, 1.46, z - 1.3], [.62, 1.62, z + .8], [.62, 1.72, z - 1.3]], 'p', .04); for (const s of [-1, 1]) { plate(b, [[z - 1.4, 1.5], [z - .5, 1.5], [z - .8, 2.02], [z - 1.2, 2.02]], s * .64, s * .78, PD, .02); bar(b, [s * .4, 1.6, z + .75], [s * .4, 1.98, z + 1.35], .07, 's', 8); } };
Object.assign(TRUCK, {
  /* PCH-191: two pods of 300 mm rockets, open tubes, long crew cab */
  pch191(b) {
    wanshan(b, 1); flash(b, 1.7, .5, 0, 2.42, 2.1); bx(b, 1.5, .5, .5, 0, 1.56, 1.24, PD, .04);
    b.part('turret', [0, 1.3, -1.9]); cradle(b, -1.9);
    const muz = raise(b, .3, 1.98, -2.9, () => { b.part('barrel', [0, 1.98, -2.9], 'turret'); bx(b, 1.5, .16, 4.4, 0, 1.82, -1.55, 'd', .03); const P = [[-.27, -.24], [.27, -.24], [-.27, .24], [.27, .24], [0, 0]]; for (const s of [-1, 1]) { pod(b, s * .64, 2.46, -4.0, 1.0, 1.14, 1.04, CG, P, .185); b.box(1.0, .02, .9, s * .64, 3.05, -1.0, 't', { bevel: 0 }); } });
    b.meta.muzzle = muz([.6, 2.5, 1.1]); b.meta.muzzle2 = muz([-.6, 2.5, 1.1]); b.meta.elev = .35; b.meta.recoil = 0; b.meta.mh = 3.9;
  },
  /* PHL-16: eight 370 mm rockets in two sealed pods of four, pale square lids, raised steeply over an engine bay */
  phl16(b) {
    wanshan(b, 0);
    b.part('turret', [0, 1.3, -1.9]); cradle(b, -1.9);
    const muz = raise(b, .52, 1.98, -2.9, () => { b.part('barrel', [0, 1.98, -2.9], 'turret'); bx(b, 1.5, .16, 4.2, 0, 1.82, -1.65, 'd', .03); const P = [[-.27, -.27], [.27, -.27], [-.27, .27], [.27, .27]]; for (const s of [-1, 1]) { pod(b, s * .63, 2.48, -3.7, .8, 1.1, 1.1, flat(0x9b9878, .7, .05), P, .24, 't'); } });
    b.meta.muzzle = muz([.6, 2.5, .95]); b.meta.muzzle2 = muz([-.6, 2.5, .95]); b.meta.elev = .2; b.meta.recoil = 0; b.meta.mh = 4.4;
  },
  /* Shaanxi SX2190: square cab over the front axle with a wide black grille, dropside body, two lashed containers as the load */
  sx2190(b) {
    const zs = [2.36, -1.12, -2.36]; frame(b, -3.2, 3.0, zs, 1.04, .53, .4);
    cabin(b, { w: 1.24, wt: 1.14, y0: .98, yb: 1.86, y1: 2.72, z0: 1.62, zb: 3.12, zf: 3.14, zt: 2.92, win: [[.1, .62]], split: 0 }); bumper(b, 1.24, .82, 3.2, PD, .34); b.box(1.56, .52, .04, 0, 1.4, 3.135, 'k', { bevel: 0 }); for (let i = 0; i < 5; i++) b.box(1.5, .035, .05, 0, 1.2 + i * .1, 3.15, PD, { bevel: 0 }); b.box(.3, .12, .03, 0, 1.75, 3.15, 'm', { bevel: 0 });
    flash(b, 1.7, .8, 0, 2.715, 2.2); lid(b, .5, 2.72, 1.98, .2); b.box(1.4, .1, .12, 0, 2.79, 2.8, 'd'); for (const s of [-1, 1]) { b.box(.1, .08, .04, s * .9, 2.76, 2.9, LAMP, { bevel: 0 }); guard(b, s * 1.04, .53, 2.36, .53, .44); b.box(.34, .06, .4, s * 1.1, .7, 1.66, 'd', { bevel: 0 }); b.box(.04, .36, .03, s * .2, 2.24, 3.09, 'k', { rx: -.24, bevel: 0 }); }
    /* spare wheel and snorkel behind the cab, tanks under the body */
    tire(b, -.36, 1.62, 1.3, .5, .34, -1); b.box(.1, .9, .1, -.36, 1.7, 1.08, 'd'); pipe(b, .95, 2.1, 0, .01, .1, IRON, { z: 1.4 }); b.cyl(.1, 1.5, .95, 1.9, 1.42, IRON, { seg: 10 }); b.cyl(.15, .2, .95, 2.7, 1.42, 'd', { seg: 10 });
    for (const s of [-1, 1]) { b.lathe([[.001, -.5], [.26, -.48], [.28, -.4], [.28, .4], [.26, .48], [.001, .5]], s * 1.02, .8, .55, PD, { seg: 14, crease: .5 }); for (const z of zs.slice(1)) guard(b, s * 1.04, .53, z, .53, .44, 'd'); tail(b, s * .96, .98, -3.26); }
    b.box(2.44, .12, 4.24, 0, 1.24, -1.1, 'd'); b.box(2.3, .03, 4.1, 0, 1.31, -1.1, CRATE, { bevel: 0 }); for (const s of [-1, 1]) { bx(b, .07, .5, 4.24, s * 1.2, 1.55, -1.1, 'p', .015); for (let i = 0; i < 6; i++) b.box(.04, .5, .09, s * 1.245, 1.55, .86 - i * .78, PD, { bevel: 0 }); b.box(.02, .08, 4.2, s * 1.245, 1.74, -1.1, 'd', { bevel: 0 }); } bx(b, 2.4, .8, .08, 0, 1.68, .98, 'p', .02); bx(b, 2.4, .5, .07, 0, 1.55, -3.2, 'p', .015); b.box(1.7, .28, .02, 0, 1.56, -3.24, 't', { bevel: 0 });
    b.part('cargo'); for (const [z, c] of [[-.12, CG], [-2.12, flat(0x8d8a62, .75, .05)]]) { bx(b, 2.02, 1.12, 1.8, 0, 1.92, z, c, .03); for (let i = 0; i < 6; i++) for (const s of [-1, 1]) b.box(.04, .92, .1, s * 1.015, 1.92, z - .72 + i * .29, PDD, { bevel: 0 }); for (const s of [-1, 1]) for (const k of [-1, 1]) b.box(.12, 1.16, .12, s * .96, 1.92, z + k * .85, 'd', { bevel: 0 }); for (const k of [-.5, .5]) b.box(2.1, .025, .08, 0, 2.49, z + k, ROPE, { bevel: 0 }); }
    b.box(1.3, .02, .7, 0, 2.492, -.12, 't', { bevel: 0 });
    b.meta.mh = 2.9;
  },
});
