/* Ground vehicles of China, Russia and North Korea. Registers into the tables of armor.js and wheeled.js under its own type names. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { CRATE, CANVAS } from './common.js';
import { TANK, IFV, SPG } from './armor.js';
import { CAR, TRUCK, bar, rail } from './wheeled.js';
import { TAU, PD, PDD, IRON, LAMP, AMBER, LENS, flat, chunk, blk, plate, bx, pipe, trk, tire, lid, cup, eye, smk, deck, vent, beam, tail, hook, whip, cable, bin, barrel2, kord, cannon, auto, mouth, pane, raise, tiles, skirt, slope, onq, tub, basket, guard, frame, cabin, bumper, grow } from './east_kit.js';

const CG = flat(0x414b38, .5, .35), RG = flat(0x606b65, .5, .35), KG = flat(0x43422a, .5, .35), AESA = [0x26333a, 0, 0, .4, 0, .28], ROPE = [0x8a7a58, 0, 0, 0, 0, .95];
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
      bx(b, .56, .16, .2, s * 1.3, 1.1, 2.46, 'd', .03); for (const k of [-.13, .13]) b.box(.19, .08, .03, s * 1.3 + k, 1.11, 2.565, LAMP, { bevel: 0 }); hook(b, s * .7, .66, 2.92); tail(b, s * 1.42, 1.02, -2.98, .3); vent(b, s * 1.63, 1.09, -2.2, .12, .8, s, 3);
    }
    deck(b, 1.9, 1.0, 0, 1.21, -2.25, 8); blk(b, [[.9, .62, -3.02], [.9, 1.12, -3.02], [.9, 1.12, -2.86], [.9, .62, -2.86]], PD, .03); for (const s of [-1, 1]) b.box(.6, .22, .04, s * .5, .94, -3.03, 'k', { bevel: 0 });
    b.part('turret', [0, 1.2, -.35]); b.lathe([[1.08, 0], [1.08, .08]], 0, 1.18, -.35, 'd', { axis: 'y', seg: 20 });
    const A = [[.4, 1.26, 1.25], [1.1, 1.26, .3], [1.18, 1.26, -1.35], [.9, 1.26, -1.95]], T = [[.3, 1.78, .85], [.76, 1.94, .1], [.86, 1.96, -1.25], [.68, 1.92, -1.7]]; blk(b, [...A, ...T], PD, .05); blk(b, [[.34, 1.24, 1.2], [.98, 1.24, .2], [1.0, 1.24, -1.3], [.7, 1.24, -1.8], [.34, 1.3, 1.2], [.98, 1.3, .2], [1.0, 1.3, -1.3], [.7, 1.3, -1.8]], 'k', .02);
    for (const s of [-1, 1]) {
      const q = v => [v[0] * s, v[1], v[2]]; pane(b, onq([q(A[0]), q(A[1]), q(T[1]), q(T[0])], .3, .92, .24, .8), .03, AESA, [s, .4, .8]); pane(b, onq([q(A[2]), q(A[3]), q(T[3]), q(T[2])], .1, .82, .26, .82), .03, AESA, [s, .4, -.8]);
      /* side module with a team face, launcher of four interceptors on a turning base */
      tiles(b, [[s * 1.08, 1.32, .2], [s * 1.2, 1.36, .2], [s * 1.04, 1.76, .1], [s * .9, 1.76, .1]], [[s * 1.12, 1.32, -1.3], [s * 1.26, 1.36, -1.3], [s * 1.1, 1.76, -1.22], [s * .94, 1.76, -1.22]], 3, i => i === 2 ? 't' : 'p', .03);
      b.cyl(.27, .1, s * .58, 2.0, -.95, 'd', { seg: 14 }); for (const [k, j] of [[-1, 0], [1, 0], [-1, 1], [1, 1]]) { const e = { rx: HP - .45, seg: 10 }; b.cyl(.105, .56, s * .58 + k * .12, 2.14 + j * .22, -.93 + j * -.1, 'd', e); b.cyl(.08, .57, s * .58 + k * .12, 2.142 + j * .22, -.926 + j * -.1, 'k', e); } bx(b, .54, .14, .3, s * .58, 2.08, -1.02, PD, .02, { rx: -.45 });
      smk(b, s * .98, 1.86, .06, 3, s, { dz: -.12, tilt: 1.1 });
    }
    flash(b, 1.0, .42, 0, 1.955, -1.42); flash(b, .5, .5, 0, 1.94, -.2, { rx: .0 });
    b.cyl(.2, .12, 0, 2.0, -.62, 'd', { seg: 12 }); eye(b, -.2, 2.24, -.6, .26, .34, .3, { gl: LENS }); kord(b, .1, 2.24, -.55, 1.15); eye(b, -.38, 1.96, .42, .3, .26, .36, { gl: LENS }); eye(b, .38, 1.96, .42, .24, .22, .34, { gl: LENS }); whip(b, -.6, 1.9, -1.55, 1.3); b.cyl(.09, .2, .55, 2.0, -1.55, 'd', { seg: 8 });
    cannon(b, .1, 3.55, 1.58, 1.05, { m: [.68, .46, .62], sl: [[.2, .5], [.62, .93]], ev: [.5, .6], col: CG, mc: 'p' }); b.box(.13, .12, .16, 0, 1.74, 4.4, 'd');
    b.meta.mh = 2.7; grow(b, 1.14, { only: ['turret', 'barrel'], at: [0, 1.2, -.35] }); grow(b, 1.06);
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
    for (let i = 1; i < 9; i++) b.box(.02, .012, 4.06, -1.15 + i * .256, 1.328, -1.1, PDD, { bevel: 0 }); for (const z of [.5, -.55, -1.6, -2.65]) b.tube([[-1.19, 1.7, z], [-1.19, 2.42, z], [-1.05, 2.72, z], [-.4, 2.84, z], [.4, 2.84, z], [1.05, 2.72, z], [1.19, 2.42, z], [1.19, 1.7, z]], .034, 'd', { seg: 5, n: 18 }); for (const x of [-1.19, 0, 1.19]) bar(b, [x, x ? 2.42 : 2.85, .5], [x, x ? 2.42 : 2.85, -2.65], .02, 'd', 4); b.lathe([[.001, -1.1], [.13, -1.08], [.13, 1.08], [.001, 1.1]], 0, 2.9, .62, flat(0x66705a, .95, 0), { axis: 'x', seg: 10, crease: .8 });
    b.part('cargo'); for (const [z, c] of [[-.12, CG], [-2.12, flat(0x8d8a62, .75, .05)]]) { bx(b, 2.02, 1.12, 1.8, 0, 1.92, z, c, .03); for (let i = 0; i < 6; i++) for (const s of [-1, 1]) b.box(.04, .92, .1, s * 1.015, 1.92, z - .72 + i * .29, PDD, { bevel: 0 }); for (const s of [-1, 1]) for (const k of [-1, 1]) b.box(.12, 1.16, .12, s * .96, 1.92, z + k * .85, 'd', { bevel: 0 }); for (const k of [-.5, .5]) b.box(2.1, .025, .08, 0, 2.49, z + k, ROPE, { bevel: 0 }); }
    b.box(1.3, .02, .7, 0, 2.492, -.12, 't', { bevel: 0 });
    b.meta.mh = 2.9;
  },
});

/* ================= Russia ================= */
/* T-72 family hull: bricks on the glacis, driver in the middle, drums and log astern, engine deck with cross louvres */
function t72h(b, o = {}) {
  trk(b, 2.48, 4.95, .88, 6, .58, { sk: 1 });
  const g = tub(b, { w: 1.54, wi: .93, y1: 1.12, zb: -2.5, zg: 1.35, zn: 2.5, yn: .72, zf: 1.98 }), G = o.brick || 'p';
  if (o.big) { for (const s of [-1, 1]) for (let i = 0; i < 2; i++) g.put(b, .82, .1, .52, s * .44, .36 + i * .56, .05, G, .03); } else g.grid(b, -.9, .9, 5, .1, 1.18, 3, .1, G); g.put(b, 1.84, .07, .05, 0, 1.24, .05, 'd', .01);
  lid(b, 0, 1.12, 1.08, .23); b.box(.34, .08, .06, 0, 1.17, 1.36, 'g', { bevel: 0 });
  for (const s of [-1, 1]) {
    beam(b, s * .98, 1.02, 2.3, .1); for (const k of [-.13, .13]) b.cyl(.012, .26, s * .98 + k, 1.05, 2.36, 'm', { seg: 4 }); hook(b, s * .62, .62, 2.52); tail(b, s * 1.3, .96, -2.6);
    bin(b, .4, .15, .9, s * 1.3, 1.19, -.1, s, PD); bin(b, .4, .15, 1.1, s * 1.3, 1.19, -1.5, s); if (o.drums !== 0) barrel2(b, s * .72, 1.04, -2.84, .27, 1.1, o.drum || PD);
  }
  deck(b, 1.6, .5, 0, 1.13, -2.18, 5); deck(b, 1.5, .34, 0, 1.13, -1.62, 3); vent(b, -1.55, .97, -1.35, .15, .5, -1, 3); b.box(.06, .04, .9, .9, 1.15, -1.5, 'd', { bevel: 0 }); b.cyl(.095, 2.4, 0, .8, -2.62, 0x5b4a34, { rz: HP, seg: 8, rough: .95 }); for (const s of [-.7, .7]) b.box(.05, .24, .24, s, .8, -2.6, 'd', { bevel: 0 });
  return g;
}
Object.assign(TANK, {
  /* T-72B3: round cast turret with a clamshell of Kontakt-5 plates either side of the gun */
  t72b3(b) {
    t72h(b); for (const s of [-1, 1]) { skirt(b, s, 1.5, .46, 1.08, .55, 1.95, 3, 'p', .12, .03); skirt(b, s, 1.5, .52, 1.05, -2.4, .5, 5, PDD, .035); }
    b.part('turret', [0, 1.12, -.2]);
    b.lathe([[1.06, .04], [1.16, .16], [1.14, .3], [1.0, .5], [.74, .62], [.4, .67], [.001, .68]], 0, 1.1, -.2, 'p', { axis: 'y', seg: 28, crease: .8 }); b.lathe([[1.0, 0], [1.0, .08]], 0, 1.08, -.2, 'k', { axis: 'y', seg: 20 });
    /* wedge plates, fanned round the front quarter */
    for (const s of [-1, 1]) for (let i = 0; i < 4; i++) { const a = s * (.3 + i * .36), o = { ry: a, x: 0, y: 1.12, z: -.2 }; chunk(b, [[-.21, .16, 1.62 - i * .05], [.21, .16, 1.62 - i * .05], [-.2, .2, 1.68 - i * .05], [.2, .2, 1.68 - i * .05], [-.17, .58, .88], [.17, .58, .88], [-.17, .5, .8], [.17, .5, .8], [-.17, .12, 1.08], [.17, .12, 1.08]], i === 3 ? 't' : 'p', .025, o); }
    for (let i = 0; i < 5; i++) { const a = -.62 + i * .31, x = Math.sin(a) * .62, z = -.2 + Math.cos(a) * .62; if (Math.abs(a) > .2) bx(b, .27, .07, .3, x, 1.8, z, 'p', .015, { ry: a, rx: .28 }); }
    /* stowage round the back, snorkel, smoke tubes */
    for (const [a, w, c] of [[2.5, .7, PD], [3.14, .74, 't'], [3.78, .7, PD]]) bx(b, w, .36, .34, Math.sin(a) * 1.24, 1.42, -.2 + Math.cos(a) * 1.24, c, .04, { ry: a }); b.cyl(.13, 1.5, .0, 1.72, -1.52, 'd', { rz: HP, seg: 10 }); for (const s of [-1, 1]) smk(b, s * 1.24, 1.42, .12, 4, s, { dz: -.14, tilt: .95 });
    cup(b, .46, 1.72, -.32, .33, .16); kord(b, .46, 2.14, -.62, 1.05); lid(b, -.44, 1.74, -.42, .25); eye(b, -.46, 1.92, .2, .38, .34, .44, { gl: LENS }); eye(b, .02, 1.88, -.02, .2, .2, .24); whip(b, -.7, 1.6, -.86, 1.4); b.cyl(.03, .5, .02, 2.0, -.95, 'm', { seg: 5 }); b.sph(.07, .02, 2.28, -.95, 'd', { seg: 8 });
    cannon(b, .09, 3.75, 1.4, .8, { m: [.46, .4, .5], sl: [[.24, .5], [.68, .95]], ev: [.52, .66], col: RG, mc: PD }); b.meta.mh = 2.3;
  },
  /* T-90M: wide welded turret of flat plates with a long armoured bustle inside a slat cage, remote gun on the roof */
  t90m(b) {
    t72h(b, { big: 1, drums: 0 });
    for (const s of [-1, 1]) {
      skirt(b, s, 1.5, .44, 1.08, -.6, 2.0, 5, i => i % 5 === 4 ? 't' : 'p', .16, .035); skirt(b, s, 1.5, .5, 1.05, -1.5, -.62, 2, PD, .1);
      for (let i = 0; i < 5; i++) b.box(.03, .035, 1.05, s * 1.66, .6 + i * .11, -2.0, 'd', { bevel: 0 }); for (const z of [-1.52, -2.0, -2.5]) b.box(.05, .56, .035, s * 1.63, .82, z, 'd', { bevel: 0 });
    }
    for (let i = 0; i < 5; i++) b.box(2.9, .035, .03, 0, .62 + i * .12, -2.94, 'd', { bevel: 0 }); for (const x of [-1.4, -.7, 0, .7, 1.4]) { b.box(.035, .58, .04, x, .86, -2.92, 'd', { bevel: 0 }); b.box(.03, .03, .4, x, .86, -2.72, 'd', { bevel: 0 }); }
    b.part('turret', [0, 1.12, -.15]); b.lathe([[1.12, 0], [1.12, .08]], 0, 1.1, -.15, 'd', { axis: 'y', seg: 20 });
    /* body, then one great faceted plate a side running from the gun out past the hull edge */
    blk(b, [[.36, 1.18, .95], [1.2, 1.18, .2], [1.24, 1.18, -1.0], [.36, 1.82, .5], [.98, 1.84, .02], [1.02, 1.84, -1.0]], 'p', .05);
    for (const s of [-1, 1]) {
      tiles(b, [[s * .3, 1.2, 1.36], [s * .3, 1.36, 1.7], [s * .3, 1.84, .74], [s * .3, 1.5, .7]], [[s * 1.5, 1.2, .5], [s * 1.56, 1.36, .72], [s * 1.34, 1.86, .0], [s * 1.2, 1.5, -.1]], 3, 'p', .035);
      tiles(b, [[s * 1.24, 1.24, .42], [s * 1.52, 1.28, .46], [s * 1.34, 1.84, -.04], [s * 1.02, 1.84, -.02]], [[s * 1.26, 1.24, -1.0], [s * 1.5, 1.28, -1.0], [s * 1.32, 1.84, -1.0], [s * 1.04, 1.84, -1.0]], 2, 'p', .035);
      smk(b, s * 1.42, 1.74, -1.02, 5, s, { dz: -.13, tilt: .9 }); bx(b, .4, .07, .55, s * .72, 1.87, .32, 'p', .02, { rx: .24, ry: s * .5 });
    }
    /* bustle, its team lid and the cage round it */
    blk(b, [[1.08, 1.24, -1.0], [1.02, 1.24, -1.9], [1.0, 1.78, -1.02], [.94, 1.78, -1.86]], PD, .04); flash(b, 1.5, .62, 0, 1.78, -1.46); for (let i = 0; i < 5; i++) { const y = 1.24 + i * .12; b.tube([[-1.3, y, -1.06], [-1.28, y, -2.02], [-1.18, y, -2.12], [1.18, y, -2.12], [1.28, y, -2.02], [1.3, y, -1.06]], .02, 'd', { seg: 4, tension: .05, n: 12 }); } for (const x of [-1.05, -.35, .35, 1.05]) b.box(.04, .54, .04, x, 1.48, -2.12, 'd', { bevel: 0 });
    cup(b, .5, 1.84, -.42, .34, .14); lid(b, -.5, 1.84, -.5, .26); eye(b, -.5, 2.02, .2, .4, .36, .46, { gl: LENS }); b.cyl(.15, .14, .04, 1.9, -.06, 'd', { seg: 12 }); eye(b, .04, 2.12, -.06, .3, .32, .32, { gl: LENS }); b.cyl(.13, .16, .04, 1.9, -.8, 'd', { seg: 10 }); kord(b, .04, 2.24, -.78, 1.15, { box: PD }); eye(b, -.2, 2.18, -.72, .18, .2, .24, { gl: LENS }); whip(b, -.9, 1.8, -.92, 1.5); whip(b, .9, 1.8, -.92, 1.5);
    cannon(b, .092, 3.9, 1.44, .75, { m: [.5, .46, .62], sl: [[.22, .48], [.66, .95]], ev: [.5, .64], col: RG, mc: PD }); b.box(.13, .1, .16, 0, 1.59, 4.52, 'd'); b.meta.mh = 2.5;
  },
  /* T-14: seven wheels, crew capsule in the bow, tall slab turret with launch tubes round its foot */
  t14(b) {
    trk(b, 2.74, 6.1, .94, 7, .64, { sk: 1, r: .345 });
    const g = tub(b, { w: 1.72, wi: 1.02, y0: .46, y1: 1.26, fy: 1.04, zb: -3.1, zg: 1.5, zn: 3.1, yn: .84, zf: 2.45 }); for (const s of [-1, 1]) for (let i = 0; i < 2; i++) g.put(b, .92, .1, .66, s * .49, .44 + i * .7, .05, 'p', .035);
    for (const s of [-1, 1]) {
      skirt(b, s, 1.68, .42, 1.2, -.7, 2.45, 5, i => i === 4 ? 't' : 'p', .17, .04); skirt(b, s, 1.68, .5, 1.14, -2.2, -.72, 2, PD, .1); for (let i = 0; i < 5; i++) b.box(.03, .04, .85, s * 1.8, .62 + i * .12, -2.66, 'd', { bevel: 0 }); for (const z of [-2.26, -3.06]) b.box(.09, .6, .04, s * 1.77, .86, z, 'd', { bevel: 0 });
      lid(b, s * .46, 1.26, 1.2, .27); for (const k of [-1, 0, 1]) b.box(.15, .08, .06, s * .46 + k * .17, 1.31, 1.52 - Math.abs(k) * .05, 'g', { ry: k * .4, bevel: 0 }); for (const k of [0, 1]) b.box(.2, .1, .04, s * (1.2 + k * .26), 1.08, 2.68 - k * .05, LAMP, { ry: s * .2, bevel: 0 }); b.box(.62, .16, .16, s * 1.34, 1.07, 2.58, 'd'); hook(b, s * .7, .7, 3.12); tail(b, s * 1.45, 1.06, -3.18, .24);
    }
    deck(b, 1.0, 1.0, 0, 1.27, -2.45, 7); for (const s of [-1, 1]) { bx(b, .62, .2, 1.3, s * 1.2, 1.34, -2.3, 'p', .04); deck(b, .4, .8, s * 1.2, 1.45, -2.3, 5); } bx(b, 1.9, .5, .3, 0, .96, -3.2, PD, .04); for (const s of [-1, 1]) b.box(.5, .2, .04, s * .55, 1.0, -3.37, 'k', { bevel: 0 });
    b.part('turret', [0, 1.26, -.75]); b.lathe([[1.14, 0], [1.14, .08]], 0, 1.24, -.75, 'd', { axis: 'y', seg: 20 });
    /* thin outer casing: narrow sloping face, sides leaning in, square stern */
    blk(b, [[.62, 1.42, .72], [1.06, 1.42, .28], [1.14, 1.42, -2.15], [.44, 2.18, .02], [.86, 2.26, -.4], [.92, 2.24, -2.02], [1.02, 1.42, -2.35], [.84, 2.2, -2.2]], 'p', .055); blk(b, [[.6, 1.32, .5], [.98, 1.32, .1], [1.0, 1.32, -1.9], [.6, 1.44, .5], [.98, 1.44, .1], [1.0, 1.44, -1.9]], 'k', .02);
    for (const s of [-1, 1]) {
      for (let i = 0; i < 5; i++) { const a = s * (.34 + i * .1), x = s * (.74 + i * .115), z = .66 - i * .16, e = { rx: HP - .1, ry: a, seg: 9 }; b.cyl(.085, .62, x, 1.4, z, 'd', e); b.cyl(.066, .63, x, 1.4, z, 'k', e); }
      const q = v => [v[0] * s, v[1], v[2]], F = [q([.62, 1.42, .72]), q([1.06, 1.42, .28]), q([.86, 2.26, -.4]), q([.44, 2.18, .02])]; pane(b, onq(F, .3, .82, .3, .74), .03, AESA, [s, .5, 1]); const D = [q([1.06, 1.42, .28]), q([1.14, 1.42, -2.15]), q([.92, 2.24, -2.02]), q([.86, 2.26, -.4])]; pane(b, onq(D, .46, .62, .34, .72), .03, AESA, [s, .4, 0]); chunk(b, [...onq(D, .68, .97, .12, .84), ...onq(D, .68, .97, .12, .84).map(p => [p[0] + s * .07, p[1] + .02, p[2]])], 't', .02);
      for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) { const e = { rx: s * 0, rz: -s * .5, seg: 8 }; b.cyl(.06, .22, s * (.6 + j * .15), 2.3 - j * .02, -1.55 - i * .15, 'd', e); b.cyl(.045, .225, s * (.6 + j * .15), 2.303 - j * .02, -1.55 - i * .15, 'k', e); }
    }
    flash(b, .8, .5, 0, 2.225, -1.72, { rx: -.0 }); b.box(1.5, .5, .04, 0, 1.82, -2.32, PD, { rx: .18, bevel: 0 });
    b.cyl(.2, .16, .36, 2.3, -.85, 'd', { seg: 12 }); eye(b, .36, 2.54, -.85, .36, .36, .4, { gl: LENS }); kord(b, .64, 2.56, -.8, 1.2, { box: PD }); eye(b, -.4, 2.34, -.42, .36, .3, .42, { gl: LENS }); b.cyl(.05, .55, -.2, 2.5, -2.0, 'm', { seg: 6 }); b.cyl(.1, .12, -.2, 2.8, -2.0, 'd', { seg: 10 }); whip(b, -.7, 2.2, -1.95, 1.3); whip(b, .7, 2.2, -1.95, 1.3);
    cannon(b, .118, 4.7, 1.78, .3, { m: [.72, .56, .62], sl: [[.2, .46], [.5, .76], [.8, .95]], col: RG, mc: 'p', rc: .5 }); b.box(.16, .14, .2, 0, 1.96, 4.78, 'd'); b.meta.mh = 3.0;
  },
});
Object.assign(SPG, {
  /* TOS-1A: T-72 hull under one short fat box, three rows of eight tubes, armour plate round it */
  tos1a(b) {
    t72h(b, { drums: 0 }); for (const s of [-1, 1]) { skirt(b, s, 1.5, .48, 1.06, -2.4, 1.95, 8, PD, .06); bx(b, .26, .6, .3, s * 1.0, .9, -2.72, PD, .03); b.cyl(.08, .5, s * 1.0, .4, -2.74, 's', { seg: 8 }); b.cyl(.24, .07, s * 1.0, .12, -2.74, 'd', { seg: 10 }); }
    b.part('turret', [0, 1.12, -.3]); b.lathe([[1.16, 0], [1.16, .12], [1.0, .22], [.001, .22]], 0, 1.1, -.3, 'd', { axis: 'y', seg: 22 }); blk(b, [[1.0, 1.3, .9], [1.0, 1.3, -1.5], [.9, 1.5, .5], [.9, 1.62, -1.5]], PD, .05);
    for (const s of [-1, 1]) plate(b, [[-1.75, 1.34], [-.3, 1.34], [-.65, 2.2], [-1.45, 2.2]], s * 1.02, s * 1.18, 'p', .03); bar(b, [-.45, 1.5, .5], [-.45, 1.75, .95], .09, 's', 8); bar(b, [.45, 1.5, .5], [.45, 1.75, .95], .09, 's', 8);
    bx(b, .5, .5, .5, -1.22, 1.62, .55, 'p', .04); b.box(.3, .22, .03, -1.22, 1.68, .81, 'k', { bevel: 0 }); b.box(.24, .16, .04, -1.22, 1.68, .81, LENS, { bevel: 0 }); cup(b, .62, 1.52, .42, .28, .12); whip(b, 1.0, 1.6, -1.5, 1.3);
    const muz = raise(b, .17, 1.95, -1.0, () => {
      b.part('barrel', [0, 1.95, -1.0], 'turret'); const W = 1.36, H = .6, y = 2.24, z0 = -1.9, z1 = .95;
      bx(b, 2 * W, 2 * H, z1 - z0 - .3, 0, y, (z0 + z1) / 2, 'd', .03); for (const s of [-1, 1]) { bx(b, .08, 2 * H + .1, z1 - z0 - .1, s * (W + .02), y, (z0 + z1) / 2 - .02, 'p', .025); for (const z of [-1.4, -.45, .5]) b.box(.05, 2 * H, .08, s * (W + .07), y, z, PD, { bevel: 0 }); } bx(b, 2 * W + .1, .08, z1 - z0 - .1, 0, y + H + .02, (z0 + z1) / 2 - .02, 'p', .025); for (const z of [-1.55, -.5, .55]) bx(b, 2 * W + .16, .07, .1, 0, y + H + .07, z, PD, .015); flash(b, 1.5, .62, 0, y + H + .06, .02);
      for (let j = 0; j < 3; j++) for (let i = 0; i < 8; i++) { const x = -1.162 + i * .332, v = y + (j - 1) * .385; pipe(b, x, v, z1 - .4, z1 + .06, .152, RG, { open: 1, seg: 12 }); b.cyl(.12, .02, x, v, z0 + .13, 'k', { rx: HP, seg: 8 }); }
    });
    b.meta.muzzle = muz([0, 2.24, 1.05]); b.meta.elev = .25; b.meta.recoil = 0; b.meta.mh = 2.9;
  },
  /* 2S19 Msta-S: tall flat-topped turret in the middle of a T-80 hull, straight up-and-down flanks, double-baffle brake */
  msta19(b) {
    trk(b, 2.46, 5.4, .9, 6, .58, { sk: 1 });
    const g = tub(b, { w: 1.54, wi: .94, y0: .44, y1: 1.16, fy: .98, zb: -2.75, zg: 1.6, zn: 2.75, yn: .74, zf: 2.1 }); g.put(b, 1.8, .07, .05, 0, .9, .04, 'd', .01); g.put(b, 1.72, .05, .5, 0, .55, .04, PD, .02); lid(b, 0, 1.16, 1.36, .25); b.box(.36, .08, .06, 0, 1.21, 1.66, 'g', { bevel: 0 });
    for (const s of [-1, 1]) { skirt(b, s, 1.5, .64, 1.08, -2.6, 2.05, 7, PD, .045); beam(b, s * 1.12, 1.1, 2.3, .1); hook(b, s * .62, .64, 2.77); tail(b, s * 1.32, 1.0, -2.86); } deck(b, 1.5, .5, 0, 1.17, -2.42, 5); b.cyl(.1, 2.3, 0, .84, -2.86, 0x5b4a34, { rz: HP, seg: 8, rough: .95 });
    b.part('turret', [0, 1.16, -.35]); b.lathe([[1.24, 0], [1.24, .1]], 0, 1.14, -.35, 'd', { axis: 'y', seg: 20 });
    blk(b, [[1.2, 1.24, 1.0], [1.54, 1.24, .62], [1.54, 1.24, -1.85], [1.3, 1.24, -2.1], [1.02, 2.36, .42], [1.32, 2.42, .14], [1.34, 2.42, -1.75], [1.16, 2.38, -1.98]], 'p', .07);
    for (const s of [-1, 1]) { const Q = [[s * 1.54, 1.24, .62], [s * 1.54, 1.24, -1.85], [s * 1.34, 2.42, -1.75], [s * 1.32, 2.42, .14]]; pane(b, onq(Q, .3, .58, .08, .8), .03, PD, [s, .2, 0]); chunk(b, [...onq(Q, .68, .96, .2, .8), ...onq(Q, .68, .96, .2, .8).map(p => [p[0] + s * .12, p[1], p[2]])], 't', .03); smk(b, s * 1.28, 2.0, .62, 3, s, { dz: .14, tilt: 1.1, r: .07 }); bin(b, .16, .3, .7, s * 1.55, 1.6, .06, s, PD); }
    blk(b, [[.62, 1.32, -2.0], [.62, 1.32, -2.62], [.62, 2.02, -2.0], [.62, 1.86, -2.62]], PD, .05); b.box(.8, .3, .04, 0, 1.62, -2.6, 'k', { bevel: 0 }); vent(b, -1.0, 1.7, -2.06, .4, .1, -1, 3);
    for (const z of [-1.62, -.9]) b.box(2.4, .035, .07, 0, 2.44, z, 'd', { bevel: 0 }); flash(b, 1.7, .5, 0, 2.415, -1.26); cup(b, .7, 2.4, -.4, .36, .2); kord(b, .7, 2.86, -.1, 1.1); lid(b, -.66, 2.41, -.5, .28); eye(b, -.62, 2.56, .02, .36, .32, .4, { gl: LENS }); b.cyl(.2, .1, .05, 2.45, -.2, 'd', { seg: 12 }); b.cyl(.09, 1.7, -.95, 2.5, -1.0, 'd', { rx: HP, seg: 8 }); whip(b, 1.1, 2.4, -1.7, 1.5);
    const muz = raise(b, .1, 1.82, .3, () => cannon(b, .12, 5.0, 1.82, .5, { m: [.8, .78, .72], br: 1, ev: [.56, .68], col: RG, mc: PD, rc: .6 })); b.meta.muzzle = muz([0, 1.82, 5.5]); b.meta.elev = .26; b.meta.mh = 3.2;
  },
});
Object.assign(IFV, {
  /* BMP-3: long flat bow, round turret with a 100 mm launcher and a 30 mm cannon side by side, raised engine box astern */
  bmp3m(b) {
    trk(b, 2.42, 5.1, .84, 6, .5, { r: .33 });
    const g = tub(b, { w: 1.5, wi: .95, y0: .42, y1: 1.2, fy: .9, zb: -2.7, zg: 1.0, zn: 2.8, yn: .8, zf: 2.1 }); g.put(b, 1.84, .06, .8, 0, 1.24, .04, PD, .02); for (const s of [-1, 1]) g.put(b, .07, .06, .9, s * .55, 1.2, .08, 'd', .01);
    for (const [x, z] of [[0, 1.02], [-.78, .86], [.78, .86]]) { lid(b, x, 1.2, z - .14, .24); b.box(.26, .08, .06, x, 1.24, z + .18, 'g', { bevel: 0 }); } for (const s of [-1, 1]) { b.lathe([[.045, 0], [.03, .05], [.03, .5]], s * 1.2, 1.12, 1.72, 'm', { seg: 6 }); }
    for (const s of [-1, 1]) { beam(b, s * 1.18, 1.1, 2.2, .09); skirt(b, s, 1.47, .66, 1.02, -2.5, 1.9, 6, PD, .035); hook(b, s * .62, .66, 2.8); bin(b, .34, .2, 1.3, s * 1.3, 1.3, -.4, s, PD); tail(b, s * 1.34, 1.06, -2.78); b.cyl(.21, .2, s * .74, .74, -2.76, 'd', { rx: HP, seg: 12 }); b.cyl(.16, .21, s * .74, .74, -2.77, 'k', { rx: HP, seg: 10 }); }
    blk(b, [[1.42, 1.18, -1.28], [1.42, 1.18, -2.72], [1.3, 1.52, -1.5], [1.3, 1.52, -2.62]], 'p', .05); deck(b, 1.0, .8, .62, 1.52, -2.06, 6); lid(b, -.72, 1.52, -2.0, .3); vent(b, 1.4, 1.36, -2.05, .18, .7, 1, 3); flash(b, .5, .8, -.2, 1.51, -2.06);
    b.part('turret', [0, 1.2, -.3]); b.lathe([[1.0, 0], [1.04, .1], [1.02, .3], [.84, .52], [.6, .6], [.001, .62]], 0, 1.2, -.3, 'p', { axis: 'y', seg: 24, crease: .7 });
    for (const s of [-1, 1]) { tiles(b, [[s * .3, 1.3, .8], [s * .3, 1.36, .96], [s * .3, 1.7, .42], [s * .3, 1.6, .3]], [[s * 1.12, 1.3, .12], [s * 1.18, 1.36, .22], [s * .8, 1.72, -.06], [s * .74, 1.6, -.14]], 3, 'p', .03); smk(b, s * 1.02, 1.62, -.4, 3, s, { dz: -.14 }); }
    bx(b, .84, .3, .36, 0, 1.5, -1.3, 't', .04); cup(b, .42, 1.76, -.42, .3, .14); lid(b, -.42, 1.77, -.46, .24); eye(b, -.38, 1.92, .1, .34, .3, .4, { gl: LENS }); b.box(.2, .18, .26, .1, 1.88, -.02, 'd'); whip(b, -.6, 1.7, -.95, 1.4);
    b.part('barrel', [0, 1.52, .4], 'turret'); blk(b, [[.34, 1.32, .3], [.34, 1.72, .3], [.24, 1.4, .82], [.24, 1.66, .82]], PD, .04);
    b.lathe([[.13, .0], [.13, .5], [.085, .56], [.085, 2.12], [.11, 2.14], [.11, 2.26], [.066, 2.27], [.06, 2.1]], -.07, 1.52, .75, RG, { seg: 14, crease: .5 }); auto(b, .16, 1.54, .75, 2.5, .034, IRON); b.lathe([[.1, .62], [.12, .64], [.12, .7], [.1, .72]], -.07, 1.52, .75, 'd', { seg: 12 }); b.box(.32, .06, .06, .05, 1.53, 1.95, 'd', { bevel: 0 }); auto(b, -.24, 1.5, .7, .6, .02);
    b.meta.muzzle = [-.07, 1.52, 3.05]; b.meta.muzzle2 = [.16, 1.54, 3.25]; b.meta.recoil = .12; b.meta.mh = 2.3;
  },
  /* BTR-82A: boat hull on four evenly spaced wheels, door between the middle pair, little cone turret with a high-set 30 mm */
  btr82(b) {
    const W = 1.36, zs = [1.98, .72, -.62, -1.9];
    blk(b, [[.82, .52, 2.3], [.82, .52, -2.5], [.82, 1.1, -2.84], [.82, 1.1, 2.6], [.82, .9, 2.9]], 'p', .05);
    blk(b, [[.96, .98, 3.0], [W, 1.12, 2.2], [W, 1.12, -2.8], [.92, 1.12, -2.96], [.98, 1.74, 1.6], [.98, 1.78, .9], [.98, 1.78, -1.5], [.98, 1.6, -2.7]], 'p', .05); blk(b, [[.96, .96, 2.98], [.94, .76, 2.78], [1.32, .92, 2.24], [1.32, 1.1, 2.2]], PD, .03);
    for (const z of zs) for (const s of [-1, 1]) { tire(b, s * 1.12, .48, z, .48, .4, s); b.box(.3, .12, .3, s * .84, .58, z, IRON, { bevel: 0 }); b.box(.3, .04, 1.04, s * 1.22, 1.06, z, PD, { bevel: 0 }); }
    const g = slope(1.6, 1.74, 3.0, .98); g.put(b, 1.7, .05, .62, 0, 1.18, .04, PD, .02);
    for (const s of [-1, 1]) {
      pane(b, [[s * .1, 1.5, 2.06], [s * .7, 1.5, 2.06], [s * .7, 1.68, 1.72], [s * .1, 1.68, 1.72]], .03, 'g', [0, 1, 1]); beam(b, s * 1.0, 1.24, 2.56, .1); beam(b, s * .76, 1.24, 2.62, .075); hook(b, s * .62, .78, 2.94); lid(b, s * .5, 1.78, 1.2, .23); b.box(.16, .08, .05, s * .5, 1.84, 1.48, 'g', { bevel: 0 });
      /* side door, vision blocks, exhausts over the back wheels */
      const Q = [[s * W, 1.12, 2.2], [s * W, 1.12, -2.8], [s * .98, 1.76, -2.7], [s * .98, 1.76, 1.6]]; pane(b, onq(Q, .42, .54, .08, .86), .022, PD, [s, .4, 0]); bx(b, .05, .4, .56, s * 1.38, .86, .06, PD, .015); for (const u of [.3, .37, .6]) pane(b, onq(Q, u, u + .035, .5, .76), .02, 'g', [s, .4, 0]); b.box(.03, .04, 1.1, s * 1.3, 1.36, .06, 'm', { bevel: 0 });
      bx(b, .22, .24, 1.1, s * 1.26, 1.4, -1.9, 'd', .04); for (let i = 0; i < 4; i++) b.box(.24, .03, .1, s * 1.26, 1.52, -1.55 - i * .22, IRON, { bevel: 0 }); b.cyl(.09, .14, s * 1.26, 1.42, -2.5, 'k', { rx: HP, seg: 8 }); tail(b, s * 1.16, 1.18, -2.93); b.cyl(.2, .2, s * .5, .7, -2.84, 'd', { rx: HP, seg: 12 });
    }
    deck(b, 1.5, .9, 0, 1.72, -2.05, 7, { rx: .13 - .26 }); flash(b, 1.5, .4, 0, 1.78, -1.22); whip(b, -.8, 1.78, -.95, 1.6); lid(b, -.45, 1.78, -.62, .22);
    b.part('turret', [0, 1.78, .1]); b.lathe([[.8, 0], [.8, .07], [.74, .12], [.52, .5], [.46, .54], [.001, .55]], 0, 1.77, .1, 'p', { axis: 'y', seg: 20, crease: .5 }); for (const s of [-1, 1]) { smk(b, s * .62, 2.16, -.18, 3, s, { dz: -.14 }); chunk(b, [[s * .24, 2.1, .2], [s * .4, 2.1, .2], [s * .24, 2.58, .14], [s * .4, 2.56, .14], [s * .24, 2.1, -.36], [s * .4, 2.1, -.36], [s * .24, 2.58, -.3], [s * .4, 2.56, -.3]], 'p', .03); }
    eye(b, -.56, 2.42, .12, .28, .3, .34, { gl: LENS }); bx(b, .6, .28, .3, 0, 2.02, -.62, 't', .03); lid(b, 0, 2.31, -.24, .2);
    b.part('barrel', [0, 2.44, .1], 'turret'); bx(b, .42, .28, .8, 0, 2.46, .06, PD, .04); auto(b, 0, 2.46, .44, 2.25, .044, RG); auto(b, .17, 2.42, .4, .5, .02);
    b.meta.muzzle = [0, 2.46, 2.7]; b.meta.recoil = .12; b.meta.mh = 2.8;
  },
});

/* KamAZ cab: upright front, one deep windscreen over a full-width black band, lamps in the bumper; z is its front face */
function kama(b, z, o = {}) {
  cabin(b, { w: 1.24, wt: 1.14, y0: .96, yb: 1.76, y1: 2.6, z0: z - 1.5, zb: z, zf: z + .01, zt: z - .2, win: [[.1, .56]] });
  b.box(2.3, .26, .04, 0, 1.6, z + .02, 'k', { bevel: 0 }); b.box(.62, .08, .03, 0, 1.62, z + .045, 'm', { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(1.5, .05, .04, 0, 1.12 + i * .095, z + .02, i % 2 ? 'k' : PD, { bevel: 0 }); bumper(b, 1.26, .78, z + .1, flat(0x4a514b, .7, .1), .36);
  for (const s of [-1, 1]) { b.box(.05, .5, .03, s * .4, 2.18, z - .07, 'k', { rx: -.23, bevel: 0 }); guard(b, s * 1.04, .55, z - .72, .55, .46); bx(b, .3, .4, .4, s * 1.1, .98, z - 1.5, PD, .04); }
  bx(b, 1.5, .1, .5, 0, 2.62, z - .5, PD, .03); lid(b, .5, 2.6, z - 1.15, .2); if (o.team !== 0) flash(b, 1.5, .5, 0, 2.6, z - 1.1, {}); b.cyl(.1, 1.5, -1.0, 2.0, z - 1.62, IRON, { seg: 10 }); b.cyl(.14, .16, -1.0, 2.78, z - 1.62, 'd', { seg: 10 });
}
/* dish aerial facing +Z with its feed on three legs */
const dish = (b, x, y, z, R, col = flat(0x8f988e, .6, .3)) => {
  b.lathe([[R, .34 * R], [R * .98, .27 * R], [R * .7, .1 * R], [R * .35, 0], [.001, -.03 * R], [.001, .03 * R], [R * .35, .05 * R], [R * .7, .15 * R], [R * .95, .31 * R], [R, .34 * R]].reverse(), x, y, z, col, { seg: 26, crease: .7 }); b.lathe([[R * .55, .0], [R * .5, -.12 * R], [.001, -.16 * R]].reverse(), x, y, z, 'd', { seg: 14, crease: .5 });
  for (let i = 0; i < 3; i++) { const a = i * TAU / 3 + HP; bar(b, [x + Math.cos(a) * R * .72, y + Math.sin(a) * R * .72, z + R * .16], [x, y, z + R * .82], .016, 'd', 4); } b.cyl(R * .11, R * .2, x, y, z + R * .82, 'd', { rx: HP, seg: 8 });
};
Object.assign(CAR, {
  /* GAZ Tigr: long flat bonnet, upright split screen, slab doors with small thick windows, roof ring with a Kord */
  tigr2(b) {
    const zs = [1.62, -1.5], w = 1.12; for (const z of zs) { for (const s of [-1, 1]) { tire(b, s * .98, .5, z, .5, .38, s); guard(b, s * 1.02, .5, z, .52, .42, PD); } b.cyl(.09, 1.8, 0, .5, z, IRON, { rz: HP, seg: 8 }); } b.box(1.3, .24, 4.5, 0, .72, 0, 'd');
    /* body tub, bonnet, cabin with the sides leaning in */
    blk(b, [[w, .78, 1.0], [w, .78, -2.3], [w + .02, 1.42, 1.0], [w + .02, 1.42, -2.36]], 'p', .05); blk(b, [[.84, .8, 2.36], [.84, 1.24, 2.42], [.96, 1.42, .95], [.96, .8, .95]], 'p', .07); blk(b, [[w + .02, 1.02, 2.1], [.86, 1.02, 2.2], [w + .02, 1.3, 1.02], [w + .02, 1.02, 1.02], [.86, 1.3, 1.02], [w, 1.2, 1.9], [.86, 1.2, 1.96]], 'p', .04);
    blk(b, [[w, 1.4, 1.0], [w, 1.4, -2.34], [.94, 2.2, .52], [.94, 2.2, -2.22]], 'p', .06);
    for (const s of [-1, 1]) {
      pane(b, onq([[0, 1.4, 1.0], [s * w, 1.4, 1.0], [s * .94, 2.2, .52], [0, 2.2, .52]], .06, .88, .14, .82), .025, 'g', [0, .4, 1]); const Q = [[s * w, 1.4, 1.0], [s * w, 1.4, -2.34], [s * .94, 2.2, -2.22], [s * .94, 2.2, .52]];
      for (const [a, c] of [[.08, .26], [.36, .54], [.68, .84]]) { pane(b, onq(Q, a, c, .2, .78), .025, 'g', [s, .2, 0]); b.cyl(.04, .05, s * 1.06, 1.52, 1 - (a + c) * 1.67, 'k', { rz: HP, seg: 6 }); } for (const u of [.045, .3, .33, .58]) b.box(.02, .56, .025, s * (w + .012), 1.1, 1 - u * 3.34, 'k', { bevel: 0 }); for (const z of [-.05, -1.0]) b.box(.05, .05, .16, s * (w + .02), 1.32, z, 'k', { bevel: 0 });
      b.box(.2, .07, 2.2, s * 1.12, .62, .0, 'd'); beam(b, s * .68, 1.06, 2.44, .13); b.box(.18, .08, .04, s * .7, .88, 2.4, AMBER, { bevel: 0 }); tail(b, s * .98, 1.2, -2.38); b.tube([[s * 1.1, 1.5, .9], [s * 1.32, 1.6, 1.04], [s * 1.32, 1.8, 1.04]], .015, 'm', { seg: 4 }); bx(b, .1, .3, .07, s * 1.32, 1.7, 1.02, 'd', .015); bin(b, .34, .4, .3, s * .62, 1.26, -2.5, s, PD);
    }
    b.box(.98, .34, .04, 0, 1.06, 2.42, 'k', { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.05, .32, .05, -.42 + i * .168, 1.06, 2.44, PD, { bevel: 0 }); blk(b, [[1.06, .56, 2.4], [1.06, .8, 2.4], [.9, .56, 2.62], [.9, .8, 2.62]], 'd', .04); pipe(b, 0, .68, 2.6, 2.74, .1, IRON); for (const s of [-1, 1]) hook(b, s * .5, .66, 2.66); { const g = slope(.95, 1.42, 2.42, 1.24); g.put(b, 1.1, .05, .8, 0, .85, .02, PD, .02); for (const s of [-1, 1]) g.put(b, .3, .03, .5, s * .26, .85, .05, 'k', .01); }
    pane(b, [[-.5, 1.5, -2.33], [.5, 1.5, -2.33], [.46, 2.0, -2.25], [-.46, 2.0, -2.25]], .025, 'g', [0, 0, -1]); tire(b, .5, 1.1, -2.6, .42, .3, 1); b.cyl(.06, 1.1, 1.06, 1.9, .82, 'd', { seg: 8 }); flash(b, 1.5, .8, 0, 2.2, -1.72); whip(b, -.8, 2.2, -2.08, 1.6); b.box(1.2, .09, .1, 0, 2.27, .4, 'd'); for (const s of [-1, 1]) { b.box(.14, .1, .04, s * .4, 2.3, .46, LAMP, { bevel: 0 }); smk(b, s * .9, 2.32, .28, 3, s, { dz: -.13 }); }
    b.part('turret', [0, 2.2, -.5]); b.lathe([[.58, 0], [.58, .1], [.48, .1], [.46, .04], [.001, .04]], 0, 2.2, -.5, 'd', { axis: 'y', seg: 18, crease: .5 }); for (const s of [-1, 1]) chunk(b, [[s * .06, 2.3, .18], [s * .56, 2.3, -.02], [s * .06, 2.76, .1], [s * .5, 2.72, -.08], [s * .06, 2.3, .22], [s * .56, 2.3, .03], [s * .06, 2.76, .14], [s * .5, 2.72, -.03]], 'p', .015); plate(b, [[-1.02, 2.26], [-.98, 2.26], [-1.12, 2.72], [-1.08, 2.72]], -.34, .34, 'p', .012);
    b.part('barrel', [0, 2.58, -.2], 'turret'); kord(b, 0, 2.58, -.1, 1.2, { box: PD }); b.meta.muzzle = [0, 2.6, 1.3]; b.meta.recoil = .04; b.meta.mh = 2.8;
  },
});
Object.assign(TRUCK, {
  /* KamAZ-5350: cab over, bare hoops with the tilt rolled forward, ammunition crates and drums as the load */
  kamaz3(b) {
    const zs = [2.42, -1.18, -2.42]; frame(b, -3.25, 3.0, zs, 1.04, .55, .42); kama(b, 3.16);
    tire(b, .4, 1.66, 1.42, .5, .34, 1); b.box(1.9, .12, .3, 0, 1.2, 1.42, 'd'); for (const s of [-1, 1]) { bin(b, .4, .42, .9, s * 1.02, .84, .56, s, PD); for (const z of zs.slice(1)) guard(b, s * 1.04, .55, z, .55, .46, 'd'); tail(b, s * .98, 1.02, -3.28); }
    b.box(2.46, .12, 4.2, 0, 1.28, -1.12, 'd'); b.box(2.3, .03, 4.06, 0, 1.35, -1.12, CRATE, { bevel: 0 }); for (const s of [-1, 1]) for (let i = 0; i < 3; i++) { bx(b, .06, .46, 1.34, s * 1.21, 1.58, .28 - i * 1.4, 'p', .015); for (const k of [-.14, .06]) b.box(.03, .05, 1.3, s * 1.245, 1.6 + k, .28 - i * 1.4, PDD, { bevel: 0 }); } bx(b, 2.44, .9, .07, 0, 1.78, .98, 'p', .02); bx(b, 2.44, .46, .06, 0, 1.58, -3.22, 'p', .015); b.box(1.7, .26, .02, 0, 1.6, -3.255, 't', { bevel: 0 });
    const hoop = (z, g = 0) => [[-1.18 - g, 1.8, z], [-1.18 - g, 2.4, z], [-1.0 - g, 2.72 + g, z], [-.4, 2.84 + g, z], [.4, 2.84 + g, z], [1.0 + g, 2.72 + g, z], [1.18 + g, 2.4, z], [1.18 + g, 1.8, z]]; for (const z of [-1.5, -2.35, -3.14]) b.tube(hoop(z), .03, 'm', { seg: 5, n: 18 }); for (const x of [-1.18, 1.18]) bar(b, [x, 2.4, -.6], [x, 2.4, -3.14], .02, 'm', 4);
    const TC = flat(0x59614f, .95, 0), tilt = (z, k = 0) => ({ at: z, pts: S.mirror([[1.22 - k, 1.7], [1.22 - k, 2.4 - k], [1.03 - k, 2.75 - k], [.42, 2.88 - k * 1.6]]) }); b.loft([tilt(-.72, .03), tilt(-.66), tilt(-.3, .04), tilt(.06), tilt(.42, .04), tilt(.8), tilt(1.0, .02)], 0, 0, 0, TC, { crease: 1.0 }); b.tube(hoop(-.78, .04).slice(1, 7), .085, TC, { seg: 6, n: 14 });
    b.part('cargo'); for (const [x, y, z, w, h, d, c] of [[-.54, 1.62, -1.36, 1.0, .5, 1.1, CRATE], [-.54, 2.1, -1.4, .94, .42, 1.0, RG], [.56, 1.68, -1.36, 1.0, .62, 1.1, RG], [.56, 2.12, -1.36, .86, .24, .8, CRATE]]) { bx(b, w, h, d, x, y, z, c, .02); for (const k of [-.32, .32]) b.box(w + .03, h + .02, .07, x, y, z + k * d, 'd', { bevel: 0 }); }
    for (const [x, c] of [[-.78, RG], [-.16, flat(0x6b3a28, .7, .3)], [.46, RG]]) b.lathe([[.001, 0], [.27, 0], [.285, .03], [.27, .26], [.285, .28], [.27, .52], [.285, .54], [.27, .78], [.001, .8]], x, 1.37, -2.55, c, { axis: 'y', seg: 14, crease: .5 }); b.meta.mh = 2.9;
  },
  /* Pantsir-S1 on the KamAZ 8x8: engagement radar face in the middle of the turret, six missile tubes and a gun pair either side, search radar on top */
  pantsir2(b) {
    const zs = [2.62, 1.3, -1.7, -3.02]; frame(b, -3.9, 3.2, zs, 1.06, .54, .44); kama(b, 3.42); for (const s of [-1, 1]) for (const z of zs.slice(1)) guard(b, s * 1.06, .54, z, .54, .48, 'd');
    blk(b, [[1.26, 1.18, 1.62], [1.26, 1.18, -.6], [1.2, 2.24, 1.56], [1.2, 2.24, -.54]], 'p', .05); vent(b, 1.235, 1.75, .9, .5, .8, 1, 6); vent(b, -1.235, 1.75, .9, .5, .8, -1, 6); for (const s of [-1, 1]) { b.box(.02, .8, .5, s * 1.245, 1.68, -.16, PD, { bevel: 0 }); bin(b, .42, .44, 1.2, s * 1.04, .84, -.2, s, PD); for (const z of [-3.7, .5]) { bx(b, .22, .5, .22, s * 1.24, .86, z, PD, .03); b.cyl(.07, .44, s * 1.24, .4, z, 's', { seg: 8 }); b.cyl(.2, .06, s * 1.24, .1, z, 'd', { seg: 10 }); } tail(b, s * 1.02, 1.0, -3.94); } deck(b, 1.4, .8, 0, 2.25, .9, 5); flash(b, 1.5, .5, 0, 2.24, -.1);
    b.box(2.5, .14, 3.2, 0, 1.25, -2.28, 'd'); b.lathe([[1.1, 0], [1.1, .16], [.98, .24], [.001, .24]], 0, 1.32, -2.2, 'd', { axis: 'y', seg: 22 });
    b.part('turret', [0, 1.5, -2.2]); blk(b, [[.62, 1.56, -1.2], [.74, 1.56, -3.0], [.52, 2.5, -1.5], [.6, 2.62, -2.9]], 'p', .06); blk(b, [[.95, 1.6, -1.7], [.95, 1.6, -2.7], [.95, 1.95, -1.8], [.95, 1.95, -2.6]], PD, .04);
    /* engagement radar: tall eight-sided slab leaning back; camera ball beside it */
    chunk(b, [[-.34, 1.72, -1.02], [.34, 1.72, -1.02], [.52, 1.98, -1.06], [.52, 2.66, -1.18], [.34, 2.92, -1.22], [-.34, 2.92, -1.22], [-.52, 2.66, -1.18], [-.52, 1.98, -1.06], [-.3, 1.8, -1.42], [.3, 1.8, -1.42], [.3, 2.8, -1.56], [-.3, 2.8, -1.56]], 'p', .035); chunk(b, [[-.3, 1.79, -.99], [.3, 1.79, -.99], [.46, 2.01, -1.03], [.46, 2.63, -1.14], [.3, 2.85, -1.18], [-.3, 2.85, -1.18], [-.46, 2.63, -1.14], [-.46, 2.01, -1.03], [-.3, 1.79, -1.1], [.3, 1.79, -1.1], [.3, 2.85, -1.3], [-.3, 2.85, -1.3]], AESA, .02);
    b.cyl(.13, .2, .34, 3.02, -1.5, 'd', { seg: 10 }); b.sph(.2, .34, 3.2, -1.48, 'p', { seg: 14 }); b.cyl(.1, .04, .34, 3.2, -1.285, LENS, { rx: HP, seg: 10 });
    const muz = raise(b, .24, 2.1, -2.3, () => { b.part('barrel', [0, 2.1, -2.3], 'turret'); for (const s of [-1, 1]) {
      bx(b, .3, .4, .9, s * .96, 1.86, -2.0, 'd', .04); for (const k of [-.07, .07]) { auto(b, s * .96 + k, 1.86, -1.6, 2.2, .036, IRON); } b.box(.24, .08, .06, s * .96, 1.86, -.3, 'd', { bevel: 0 });
      for (let i = 0; i < 2; i++) for (let j = 0; j < 3; j++) { const x = s * (1.02 + i * .27), y = 2.28 + j * .27; b.lathe([[.001, -3.5], [.105, -3.5], [.12, -3.45], [.12, -2.9], [.105, -2.86], [.105, -.86], [.12, -.82], [.12, -.68], [.1, -.66], [.001, -.64]], x, y, 0, j === 2 ? 't' : RG, { seg: 10, crease: .5 }); } for (const z of [-3.0, -1.9, -1.0]) bx(b, .62, .88, .08, s * 1.155, 2.55, z, PD, .02);
    } });
    b.part('radar', [0, 2.66, -2.55], 'turret'); b.cyl(.1, .5, 0, 2.86, -2.55, 'd', { seg: 10 }); bx(b, 1.5, .5, .14, 0, 3.32, -2.55, 'p', .04, { rx: -.2 }); b.box(1.38, .4, .03, 0, 3.335, -2.475, AESA, { rx: -.2, bevel: 0 }); b.box(1.1, .26, .1, 0, 3.32, -2.66, 'd', { rx: -.2, bevel: 0 });
    b.meta.muzzle = muz([.96, 1.86, .6]); b.meta.muzzle2 = muz([-.96, 1.86, .6]); b.meta.elev = .35; b.meta.recoil = 0; b.meta.mh = 3.9;
  },
  /* Krasukha-4: long equipment van, one big dish over two small ones on a lifting pedestal behind it */
  krasukha4(b) {
    const zs = [2.62, 1.3, -1.7, -3.02]; frame(b, -3.95, 3.2, zs, 1.06, .54, .44); kama(b, 3.42, { team: 0 }); for (const s of [-1, 1]) for (const z of zs.slice(1)) guard(b, s * 1.06, .54, z, .54, .48, 'd');
    blk(b, [[1.27, 1.18, 1.66], [1.27, 1.18, -1.2], [1.27, 2.5, 1.66], [1.27, 2.5, -1.2], [1.12, 2.7, 1.6], [1.12, 2.7, -1.14]], 'p', .05); flash(b, 1.7, .9, 0, 2.7, .95); for (const z of [.3, -.75]) { bx(b, .9, .2, .7, z > 0 ? -.4 : .4, 2.8, z, PD, .04); b.cyl(.24, .04, z > 0 ? -.4 : .4, 2.91, z, 'k', { seg: 14 }); } lid(b, .6, 2.7, .1, .22);
    for (const s of [-1, 1]) { for (let i = 0; i < 7; i++) b.box(.03, 1.2, .05, s * 1.28, 1.84, 1.4 - i * .4, PD, { bevel: 0 }); b.box(.02, .9, .62, s * 1.29, 1.78, .2, PDD, { bevel: 0 }); vent(b, s * 1.29, 2.18, -.8, .36, .6, s, 5); bin(b, .42, .44, 1.4, s * 1.04, .84, -.2, s, PD); for (const z of [-3.75, .6]) { bx(b, .22, .5, .22, s * 1.24, .86, z, PD, .03); b.cyl(.07, .44, s * 1.24, .4, z, 's', { seg: 8 }); b.cyl(.2, .06, s * 1.24, .1, z, 'd', { seg: 10 }); } tail(b, s * 1.02, 1.0, -3.98); rail(b, [[s * 1.18, 1.3, -1.5], [s * 1.18, 1.75, -1.5], [s * 1.18, 1.75, -3.8], [s * 1.18, 1.3, -3.8]], .02, 'd', 4); }
    b.box(2.5, .14, 2.7, 0, 1.25, -2.58, 'd'); b.lathe([[.8, 0], [.8, .16], [.66, .26], [.001, .26]], 0, 1.32, -2.6, 'd', { axis: 'y', seg: 18 });
    b.part('radar', [0, 1.6, -2.6]); blk(b, [[.34, 1.56, -2.3], [.34, 1.56, -2.95], [.26, 2.9, -2.45], [.26, 2.9, -2.85]], 'p', .05); for (const s of [-1, 1]) bar(b, [s * .3, 1.7, -2.95], [s * .22, 2.8, -3.05], .05, 's', 6);
    bx(b, 1.3, .3, .4, 0, 2.3, -2.5, PD, .05); bx(b, .7, .7, .5, 0, 3.3, -2.66, PD, .06); dish(b, 0, 3.42, -2.3, 1.02); for (const s of [-1, 1]) { b.box(.2, .2, .3, s * .62, 2.26, -2.3, 'd'); dish(b, s * .68, 2.2, -2.14, .5); } b.box(.3, .3, .2, 0, 4.42, -2.42, 'd'); whip(b, .24, 3.66, -2.8, 1.0);
    b.meta.mh = 4.6;
  },
  /* Tornado-S on the MAZ 8x8: low cab on the left, engine housing beside it, twelve tubes stacked four, four and two pairs */
  tornado2(b) {
    const zs = [2.95, 1.6, -1.5, -2.85]; frame(b, -4.1, 4.1, zs, 1.12, .58, .5); for (const s of [-1, 1]) for (const z of zs) guard(b, s * 1.12, .58, z, .58, .52);
    blk(b, [[1.38, .98, 4.36], [1.38, .98, .6], [1.38, 1.36, 4.42], [1.38, 1.36, .6]], 'p', .05); bumper(b, 1.36, .8, 4.42, PD, .3);
    /* driver's cab left, crew cab behind it, radiator housing right */
    const cab = (x, z0, z1, rake) => { const w = .64; blk(b, [[w, 1.34, z0], [w, 1.34, z1], [w - .05, 2.26, z1 - rake], [w - .05, 2.26, z0]], 'p', .05, { x }); };
    cab(-.72, 2.86, 4.34, .4); cab(-.72, 1.5, 2.74, 0); pane(b, onq([[-1.36, 1.34, 4.34], [-.08, 1.34, 4.34], [-.13, 2.26, 3.94], [-1.31, 2.26, 3.94]], .06, .94, .38, .9), .025, 'g', [0, .3, 1]); for (const [z0, z1] of [[3.1, 3.8], [1.75, 2.45]]) for (const x of [-1.345, -.095]) b.box(.03, .4, z1 - z0, x, 1.98, (z0 + z1) / 2, 'g', { bevel: 0 }); for (const z of [2.98, 3.9, 1.64, 2.6]) b.box(.02, .8, .025, -1.365, 1.78, z, 'k', { bevel: 0 }); lid(b, -.72, 2.26, 2.1, .24); flash(b, .95, .55, -.72, 2.26, 3.3);
    blk(b, [[.62, 1.34, 4.34], [.62, 1.34, 1.2], [.6, 1.88, 4.1], [.6, 2.0, 3.4], [.6, 2.0, 1.24]], 'p', .05, { x: .74 }); b.box(1.04, .4, .04, .74, 1.6, 4.25, 'k', { rx: -.4, bevel: 0 }); for (let i = 0; i < 4; i++) b.box(1.0, .035, .05, .74, 1.46 + i * .1, 4.3 - i * .042, PD, { bevel: 0 }); deck(b, .9, 1.0, .74, 2.01, 2.8, 7); vent(b, 1.36, 1.7, 2.3, .4, 1.2, 1, 6); pipe(b, .9, 2.12, 1.3, 2.1, .1, IRON);
    blk(b, [[1.36, 1.2, .56], [1.36, 1.2, -4.12], [1.36, 1.38, .56], [1.36, 1.38, -4.12]], PD, .03); for (const s of [-1, 1]) { bin(b, .42, .46, 1.3, s * 1.14, .9, .05, s); tail(b, s * 1.16, 1.0, -4.16); bx(b, .24, .7, .26, s * 1.3, .92, -3.86, PD, .03); b.cyl(.08, .5, s * 1.3, .4, -3.86, 's', { seg: 8 }); b.cyl(.24, .07, s * 1.3, .08, -3.86, 'd', { seg: 10 }); }
    b.part('turret', [0, 1.38, -2.3]); cradle(b, -2.3, 1.04);
    const TB = flat(0x59635b, .55, .3), muz = raise(b, .34, 2.0, -3.2, () => { b.part('barrel', [0, 2.0, -3.2], 'turret'); const T = []; for (let i = 0; i < 4; i++) for (let j = 1; j < 3; j++) T.push([-.63 + i * .42, 2.08 + j * .4]); for (const s of [-1, 1]) T.push([s * .63, 2.08], [s * .98, 2.18]);
      for (const [x, y] of T) { pipe(b, x, y, -4.3, 1.1, .172, TB, { open: 1, seg: 12 }); b.cyl(.13, .02, x, y, -4.31, 'k', { rx: HP, seg: 8 }); for (const q of [-3.3, -1.9, -.5, .7]) b.lathe([[.172, q], [.186, q], [.186, q + .05], [.172, q + .05]], x, y, 0, 'd', { seg: 10, crease: .4 }); } for (const z of [-3.7, -2.0, -.3]) { bx(b, 1.8, .1, .14, 0, 1.94, z, 'd', .02); bx(b, 1.78, 1.3, .1, 0, 2.5, z, 'p', .03); flash(b, 1.5, .24, 0, 3.14, z); } bx(b, .3, .24, 4.4, 0, 2.06, -1.9, 'd', .03); });
    b.meta.muzzle = muz([.4, 2.7, 1.2]); b.meta.muzzle2 = muz([-.4, 2.7, 1.2]); b.meta.elev = .3; b.meta.recoil = 0; b.meta.mh = 3.9;
  },
});
/* engineer vehicles; models_units.js looks these up for units with mk 'dozer' */
export const DOZER = {
  /* IMR-3M: T-90 hull, two-winged blade, armoured operator's tower and a telescoping boom with a grab */
  imr3(b) {
    t72h(b, { drums: 0 }); for (const s of [-1, 1]) { skirt(b, s, 1.5, .5, 1.06, -2.4, 1.95, 7, PD, .05); const o = { ry: s * .3 };
      /* blade wing, its cutting edge and arms */
      chunk(b, [[s * .0, .1, 3.5], [s * 1.78, .1, 2.98], [s * .0, 1.0, 3.36], [s * 1.78, .92, 2.86], [s * .0, .1, 3.4], [s * 1.78, .1, 2.88], [s * .0, 1.0, 3.26], [s * 1.78, .92, 2.76]], 'p', .025); chunk(b, [[s * .0, .02, 3.56], [s * 1.8, .02, 3.04], [s * .0, .24, 3.52], [s * 1.8, .24, 3.0], [s * .0, .02, 3.46], [s * 1.8, .02, 2.94], [s * .0, .24, 3.42], [s * 1.8, .24, 2.9]], 't', .015);
      for (const x of [.5, 1.2]) b.box(.1, .7, .22, s * x, .55, 3.2 - x * .26, 'd', o); bar(b, [s * .72, .62, 2.3], [s * .72, .5, 3.2], .09, 'd', 8); bar(b, [s * .5, 1.05, 2.0], [s * .5, .86, 3.18], .06, 's', 8); bin(b, .5, .3, 1.5, s * 1.2, 1.28, -1.4, s); }
    lid(b, 0, 1.12, 1.08, .23); bx(b, 1.7, .3, .5, 0, 1.28, -2.3, PD, .04);
    /* operator's tower on a turntable, boom laid forward over the left side */
    b.lathe([[.98, 0], [.98, .14], [.86, .2], [.001, .2]], 0, 1.12, -.15, 'd', { axis: 'y', seg: 20 }); blk(b, [[.3, 1.3, .5], [.46, 1.3, -.7], [.24, 2.16, .3], [.36, 2.2, -.6]], 'p', .05, { x: .42 }); b.box(.42, .4, .04, .42, 1.86, .41, 'g', { rx: -.2, bevel: 0 }); for (const s of [-1, 1]) b.box(.03, .34, .5, .42 + s * .345, 1.88, -.12, 'g', { rz: s * .11, bevel: 0 }); lid(b, .42, 2.19, -.25, .22); flash(b, .5, .22, .42, 2.19, .1);
    blk(b, [[.26, 1.3, .2], [.26, 1.3, -1.0], [.22, 1.86, -.2], [.22, 1.86, -1.0]], PD, .05, { x: -.44 });
    raise(b, .13, 1.86, -.9, () => { bx(b, .36, .4, 2.7, -.44, 2.02, .2, 'p', .04); bx(b, .28, .32, 1.7, -.44, 2.02, 1.9, PD, .03); b.box(.4, .44, .12, -.44, 2.02, 1.52, 'd'); bar(b, [-.44, 1.72, -.4], [-.44, 1.84, .9], .08, 's', 8); b.cyl(.16, .34, -.44, 1.9, 2.86, 'd', { seg: 10 }); for (const s of [-1, 1]) { chunk(b, [[-.44 + s * .1, 1.7, 2.7], [-.44 + s * .1, 1.7, 3.0], [-.44 + s * .5, 1.34, 2.7], [-.44 + s * .5, 1.34, 3.0], [-.44 + s * .42, 1.5, 2.7], [-.44 + s * .42, 1.5, 3.0], [-.44 + s * .1, 1.84, 2.7], [-.44 + s * .1, 1.84, 3.0]], IRON, .02); chunk(b, [[-.44 + s * .5, 1.36, 2.74], [-.44 + s * .5, 1.36, 2.96], [-.44 + s * .22, .98, 2.74], [-.44 + s * .22, .98, 2.96], [-.44 + s * .42, 1.36, 2.74], [-.44 + s * .42, 1.36, 2.96]], IRON, .02); } });
    beam(b, .1, 1.42, .72, .09); b.cyl(.1, .16, .42, 2.34, -.52, AMBER, { seg: 10 }); whip(b, -.9, 1.3, -1.9, 1.5); b.meta.mh = 2.9;
  },
  /* armoured bulldozer: tall engine at the back, cab with thick glass, one wide straight blade, folding arm on the right, ripper astern */
  gjt112(b) {
    trk(b, 2.36, 4.5, .94, 6, .6, { r: .3 });
    blk(b, [[.9, .46, -2.2], [.9, .46, 1.5], [.9, .8, 1.95], [.9, 1.2, -2.3], [.9, 1.2, 1.9]], PD, .05); blk(b, [[1.5, 1.0, -2.3], [1.5, 1.0, 1.7], [1.5, 1.2, -2.3], [1.5, 1.2, 1.6]], 'p', .05); blk(b, [[1.14, 1.18, -.55], [1.14, 1.18, -2.3], [.98, 1.86, -.6], [.98, 1.76, -2.2]], 'p', .06); deck(b, 1.4, .9, 0, 1.82, -1.5, 6, { rx: -.062 }); for (const s of [-1, 1]) vent(b, s * 1.08, 1.5, -1.4, .36, 1.0, s, 5); pipe(b, .8, 1.96, 0, .01, .1, IRON, { z: -.7 }); b.cyl(.09, .8, .8, 2.1, -.76, IRON, { seg: 10 }); b.cyl(.12, .1, .8, 2.5, -.76, 'k', { seg: 10 });
    cabin(b, { w: .94, wt: .82, y0: 1.18, yb: 1.6, y1: 2.42, z0: -.5, zb: 1.06, zf: 1.06, zt: .8, win: [[.1, .46], [.58, .9]], split: 1 }); flash(b, 1.2, .8, 0, 2.42, .12); lid(b, .36, 2.43, -.26, .2); b.cyl(.09, .15, -.5, 2.52, -.3, AMBER, { seg: 10 }); for (const s of [-1, 1]) { beam(b, s * .6, 2.5, .72, .08); beam(b, s * 1.2, 1.34, 1.6, .1); bin(b, .4, .34, 1.1, s * 1.26, 1.38, .6, s); tail(b, s * 1.3, 1.1, -2.34); b.box(.4, .04, .5, s * 1.26, 1.22, 1.35, 'd', { bevel: 0 }); }
    /* blade: curved face in three plates, end cheeks, push arms, lift rams */
    for (const [y0, z0, y1, z1] of [[.04, 2.92, .4, 2.72], [.4, 2.72, .82, 2.68], [.82, 2.68, 1.24, 2.86]]) blk(b, [[1.78, y0, z0], [1.78, y1, z1], [1.78, y0, z0 - .09], [1.78, y1, z1 - .09]], y0 > .8 ? 't' : 'p', .015); blk(b, [[1.82, .0, 3.0], [1.82, .2, 2.88], [1.82, .0, 2.88], [1.82, .2, 2.78]], IRON, .015);
    for (const s of [-1, 1]) { chunk(b, [[s * 1.76, .04, 2.96], [s * 1.76, 1.24, 2.92], [s * 1.76, 1.2, 2.6], [s * 1.76, .1, 2.6], [s * 1.84, .04, 2.96], [s * 1.84, 1.24, 2.92], [s * 1.84, 1.2, 2.6], [s * 1.84, .1, 2.6]], PD, .015); bar(b, [s * 1.62, .5, -.3], [s * 1.62, .42, 2.66], .11, 'd', 8); b.cyl(.2, .2, s * 1.62, .5, -.3, 'd', { rz: HP, seg: 10 }); bar(b, [s * .62, 1.12, 1.8], [s * .62, .92, 2.62], .08, 's', 8); for (const x of [.4, 1.1]) b.box(.08, .9, .16, s * x, .6, 2.6, 'd'); }
    /* ripper and folded arm */
    b.box(1.1, .2, .5, 0, .84, -2.55, 'd'); for (const x of [-.4, 0, .4]) chunk(b, [[x - .05, .9, -2.7], [x + .05, .9, -2.7], [x - .05, .9, -2.9], [x + .05, .9, -2.9], [x - .04, .12, -2.62], [x + .04, .12, -2.62], [x - .04, .4, -2.9], [x + .04, .4, -2.9]], IRON, .015);
    b.cyl(.22, .5, -1.18, 1.44, -.5, 'd', { seg: 12 }); raise(b, .06, 1.8, -.6, () => { bx(b, .26, .32, 2.1, -1.2, 1.86, -1.35, 'p', .03); b.box(.32, .4, .2, -1.2, 1.88, -2.4, 'd'); bx(b, .22, .26, 1.9, -1.2, 2.2, -1.6, PD, .03); bar(b, [-1.2, 2.04, -.4], [-1.2, 2.06, -1.4], .055, 's', 8); chunk(b, [[-1.42, 2.02, -.62], [-.98, 2.02, -.62], [-1.42, 2.4, -.66], [-.98, 2.4, -.66], [-1.42, 2.06, -.2], [-.98, 2.06, -.2], [-1.42, 2.22, -.24], [-.98, 2.22, -.24]], IRON, .02); });
    whip(b, .86, 1.8, -2.0, 1.4); b.meta.mh = 2.9;
  },
};
Object.assign(IFV, {
  /* command track on the ZBD-04A: boxy hull with armour modules, small twin-gun turret forward, radar head on a tall mast behind */
  zbd04c(b) {
    trk(b, 2.42, 5.2, .88, 6, .54, { sk: 1 });
    const g = tub(b, { w: 1.5, wi: .93, y0: .44, y1: 1.3, fy: 1.0, zb: -2.7, zg: 1.35, zn: 2.8, yn: .8, zf: 2.1 }); { const [y, z] = g.P(.7, .03); deck(b, .8, .8, .42, y, z, 6, { rx: g.a }); } g.put(b, .8, .05, .8, -.46, .75, .04, PD, .02); lid(b, -.6, 1.3, .98, .25); b.box(.34, .08, .06, -.6, 1.35, 1.28, 'g', { bevel: 0 });
    for (const s of [-1, 1]) { tiles(b, [[s * 1.48, .52, 2.05], [s * 1.62, .58, 2.05], [s * 1.62, 1.16, 2.05], [s * 1.48, 1.28, 2.05]], [[s * 1.48, .52, -2.55], [s * 1.62, .58, -2.55], [s * 1.62, 1.16, -2.55], [s * 1.48, 1.28, -2.55]], 7, i => i === 5 ? 't' : i % 2 ? PD : 'p', .03); beam(b, s * 1.16, 1.12, 2.24, .1); hook(b, s * .62, .66, 2.8); tail(b, s * 1.34, 1.1, -2.78); }
    blk(b, [[1.4, 1.28, -1.1], [1.4, 1.28, -2.68], [1.26, 1.74, -1.2], [1.26, 1.74, -2.6]], 'p', .05); b.box(1.0, .8, .05, 0, 1.1, -2.74, PD); lid(b, .8, 1.74, -1.6, .24); lid(b, .8, 1.74, -2.2, .24); flash(b, .7, 1.1, -.72, 1.74, -1.9); whip(b, 1.1, 1.72, -2.45, 2.2); whip(b, -1.1, 1.72, -2.45, 2.2); b.cyl(.2, .1, .3, 1.79, -2.4, 'd', { seg: 14 }); b.sph(.18, .3, 1.84, -2.4, flat(0x9aa28e, .5, 0), { seg: 12 });
    b.part('turret', [0, 1.3, .0]); b.lathe([[.96, 0], [.96, .08]], 0, 1.28, .0, 'd', { axis: 'y', seg: 20 }); blk(b, [[.34, 1.36, .98], [.92, 1.36, .4], [.94, 1.36, -.6], [.7, 1.36, -.88], [.3, 1.78, .62], [.68, 1.84, .2], [.7, 1.84, -.54], [.54, 1.82, -.78]], 'p', .045); for (const s of [-1, 1]) { smk(b, s * .92, 1.72, .22, 4, s, { dz: -.13 }); bin(b, .18, .3, .6, s * .96, 1.58, -.3, s, 't'); } lid(b, -.32, 1.84, -.3, .24); eye(b, .32, 2.0, .12, .3, .3, .36, { gl: LENS }); lid(b, .34, 1.84, -.42, .22); eye(b, -.34, 1.98, .2, .22, .22, .28, { gl: LENS });
    b.part('radar', [0, 1.74, -1.5]); b.cyl(.17, .3, 0, 1.88, -1.5, 'd', { seg: 12 }); b.lathe([[.12, 0], [.12, .75], [.09, .78], [.09, 1.35], [.001, 1.35]], 0, 2.0, -1.5, 's', { axis: 'y', seg: 10, crease: .5 }); bx(b, .5, .2, .4, 0, 3.36, -1.5, 'd', .04); bx(b, 1.24, .74, .16, 0, 3.78, -1.44, 'p', .05, { rx: -.1 }); b.box(1.1, .6, .03, 0, 3.785, -1.35, AESA, { rx: -.1, bevel: 0 }); for (let i = 1; i < 5; i++) b.box(.02, .6, .012, -.55 + i * .22, 3.787, -1.33, 'k', { rx: -.1, bevel: 0 }); b.box(.8, .4, .1, 0, 3.78, -1.56, 'd', { bevel: 0 }); eye(b, 0, 4.3, -1.46, .3, .24, .3, { gl: LENS });
    b.part('barrel', [0, 1.6, .7], 'turret'); blk(b, [[.26, 1.44, .5], [.26, 1.78, .5], [.18, 1.5, 1.08], [.18, 1.72, 1.08]], PD, .03); b.lathe([[.12, 0], [.12, .3], [.075, .36], [.075, 1.75], [.095, 1.77], [.095, 1.87], [.058, 1.88], [.05, 1.7]], -.06, 1.6, 1.0, CG, { seg: 14, crease: .5 }); auto(b, .14, 1.62, 1.0, 2.2, .034);
    b.meta.muzzle = [.14, 1.62, 3.2]; b.meta.recoil = .06; b.meta.mh = 3.4;
  },
});

/* ================= North Korea ================= */
Object.assign(TANK, {
  /* Pokpung-ho: flat round turret with bolt-on cheek wedges, big searchlight beside the gun, 14.5 mm on the roof, fuel boxes down one side */
  pokpung2(b) {
    trk(b, 2.44, 5.15, .88, 6, .56);
    const g = tub(b, { w: 1.52, wi: .92, y1: 1.1, zb: -2.6, zg: 1.35, zn: 2.6, yn: .7, zf: 2.0 }); g.grid(b, -.8, .8, 4, .16, .92, 2, .09, 'p'); g.put(b, 1.8, .16, .04, 0, 1.12, .08, PD, .01); lid(b, -.42, 1.1, 1.05, .24); for (const k of [-1, 1]) b.box(.16, .08, .06, -.42 + k * .12, 1.15, 1.36, 'g', { bevel: 0 });
    for (const s of [-1, 1]) { beam(b, s * 1.1, 1.08, 2.3, .1); hook(b, s * .62, .6, 2.6); tail(b, s * 1.32, .94, -2.7); barrel2(b, s * .62, 1.12, -2.84, .28, 1.05, s > 0 ? PD : 'p'); skirt(b, s, 1.5, .74, 1.0, -.5, 2.1, 4, PD, .03); }
    for (let i = 0; i < 3; i++) bin(b, .44, .26, .78, 1.28, 1.24, 1.0 - i * .86, 1, i === 1 ? 't' : PD); for (let i = 0; i < 2; i++) bin(b, .42, .2, .95, -1.28, 1.2, .5 - i * 1.1, -1); vent(b, -1.53, .96, -1.6, .15, .6, -1, 3); deck(b, 1.5, .66, 0, 1.11, -2.12, 6); deck(b, .8, .36, 0, 1.11, -1.5, 3); b.cyl(.09, 2.2, 0, .78, -2.7, 0x5b4a34, { rz: HP, seg: 8, rough: .95 });
    b.part('turret', [0, 1.1, -.1]); b.lathe([[1.08, .04], [1.18, .14], [1.16, .26], [.98, .5], [.7, .62], [.001, .66]], 0, 1.08, -.1, 'p', { axis: 'y', seg: 28, crease: .8 }); b.lathe([[1.02, 0], [1.02, .08]], 0, 1.07, -.1, 'k', { axis: 'y', seg: 20 });
    for (const s of [-1, 1]) { chunk(b, [[s * .28, 1.16, 1.34], [s * .28, 1.34, 1.5], [s * .28, 1.64, .72], [s * 1.16, 1.16, .66], [s * 1.24, 1.34, .74], [s * .96, 1.66, .18], [s * .28, 1.2, .8], [s * 1.0, 1.2, .2]], 'p', .04); smk(b, s * 1.2, 1.46, .12, 4, s, { dz: -.14, tilt: .95 }); }
    /* searchlight on the right of the mantlet */
    b.lathe([[.001, -.24], [.16, -.22], [.27, -.04], [.28, .1], [.25, .1], [.22, .06]], .5, 1.78, .72, 'd', { seg: 18, crease: .5 }); b.cyl(.235, .02, .5, 1.78, .79, [0x5a3038, 0, 0, .5, .15, .15], { rx: HP, seg: 18 }); b.box(.08, .3, .1, .5, 1.6, .56, 'd');
    cup(b, .46, 1.7, -.34, .34, .16); lid(b, -.46, 1.72, -.3, .25); eye(b, -.42, 1.88, .22, .34, .3, .4, { gl: LENS }); kord(b, -.46, 2.18, -.42, 1.5, { box: PD, sh: 1 }); for (const x of [-.5, .5]) b.lathe([[.001, -.34], [.13, -.32], [.13, .32], [.001, .34]], x, 1.4, -1.3, PD, { axis: 'x', seg: 10 }); bx(b, .9, .34, .34, 0, 1.38, -1.3, CANVAS, .08); flash(b, .8, .46, 0, 1.735, -.82, { rx: -.16 }); whip(b, .8, 1.56, -.8, 1.5);
    cannon(b, .09, 3.7, 1.38, .85, { m: [.5, .4, .46], sl: [[.24, .5], [.7, .96]], ev: [.52, .66], col: KG, mc: PD }); b.meta.mh = 2.4;
  },
  /* Chonma-20: seven wheels, long shallow arrow of a turret, box of two anti-tank missiles on its right flank, interceptor tubes low in front */
  chonma2(b) {
    trk(b, 2.62, 5.8, .9, 7, .58, { sk: 1, r: .32 });
    const g = tub(b, { w: 1.62, wi: 1.0, y0: .44, y1: 1.16, zb: -2.95, zg: 1.5, zn: 2.9, yn: .76, zf: 2.3 }); for (const s of [-1, 1]) for (let i = 0; i < 2; i++) g.put(b, .9, .09, .6, s * .48, .4 + i * .64, .045, 'p', .03); lid(b, 0, 1.16, 1.2, .25); b.box(.36, .08, .06, 0, 1.21, 1.5, 'g', { bevel: 0 });
    for (const s of [-1, 1]) { skirt(b, s, 1.58, .46, 1.12, -.95, 2.35, 5, 'p', .13, .035); skirt(b, s, 1.58, .5, 1.1, -2.1, -.97, 2, PD, .07); for (let i = 0; i < 5; i++) b.box(.03, .035, .8, s * 1.7, .6 + i * .11, -2.52, 'd', { bevel: 0 }); for (const z of [-2.14, -2.9]) b.box(.08, .56, .04, s * 1.67, .82, z, 'd', { bevel: 0 }); for (const k of [0, 1]) beam(b, s * (1.14 + k * .24), 1.08, 2.56, .085); hook(b, s * .66, .64, 2.92); tail(b, s * 1.4, 1.0, -3.04); }
    deck(b, 1.7, 1.0, 0, 1.17, -2.35, 8); for (const s of [-1, 1]) b.box(.6, .22, .04, s * .5, .9, -3.0, 'k', { bevel: 0 });
    b.part('turret', [0, 1.16, -.35]); b.lathe([[1.14, 0], [1.14, .08]], 0, 1.14, -.35, 'd', { axis: 'y', seg: 20 });
    blk(b, [[.3, 1.24, 1.5], [1.36, 1.24, .1], [1.4, 1.24, -1.1], [1.14, 1.28, -1.95], [.26, 1.62, 1.1], [.98, 1.82, -.05], [1.04, 1.84, -1.1], [.94, 1.8, -1.85]], 'p', .055);
    for (const s of [-1, 1]) {
      const F = [[s * .3, 1.24, 1.5], [s * 1.36, 1.24, .1], [s * .98, 1.82, -.05], [s * .26, 1.62, 1.1]]; for (const [u0, u1] of [[.05, .32], [.35, .62], [.65, .95]]) { const q = onq(F, u0, u1, .1, .9); chunk(b, [...q, ...q.map(p => [p[0] + s * .05, p[1] + .05, p[2] + .06])], 'p', .02); }
      for (let i = 0; i < 3; i++) { const a = s * (.45 + i * .16), e = { rx: HP - .12, ry: a, seg: 9 }, x = s * (.86 + i * .2), z = .92 - i * .3; b.cyl(.075, .4, x, 1.23, z, 'd', e); b.cyl(.058, .41, x, 1.23, z, 'k', e); } smk(b, s * 1.26, 1.72, -.24, 4, s, { dz: -.13 });
    }
    /* missile box on the right, stowage of the same size on the left */
    bx(b, .12, .3, .5, 1.36, 1.72, -.72, 'd', .02); bx(b, .5, .42, 1.3, 1.52, 1.9, -.62, 'p', .04, { rx: -.12 }); for (const x of [1.41, 1.64]) { b.box(.2, .3, .03, x, 1.985, .035, 'k', { rx: -.12, bevel: 0 }); b.cyl(.085, .05, x, 1.985, .04, 'd', { rx: HP - .12, seg: 10 }); } b.box(.52, .02, .8, 1.52, 2.118, -.66, 't', { rx: -.12, bevel: 0 }); bin(b, .3, .4, 1.2, -1.36, 1.52, -.66, -1, 't');
    basket(b, 1.0, -1.88, -2.3, 1.36, 1.74); bx(b, .9, .26, .3, .3, 1.5, -2.1, CANVAS, .07);
    cup(b, .5, 1.82, -.6, .33, .14); lid(b, -.46, 1.82, -.62, .26); eye(b, -.46, 1.96, .0, .38, .32, .42, { gl: LENS }); b.cyl(.14, .16, .1, 1.9, -.3, 'd', { seg: 12 }); eye(b, .1, 2.12, -.3, .3, .3, .32, { gl: LENS }); b.cyl(.12, .14, -.1, 1.9, -1.1, 'd', { seg: 10 }); kord(b, -.1, 2.24, -1.06, 1.05, { box: PD }); whip(b, -.8, 1.82, -1.6, 1.4); whip(b, .8, 1.82, -1.6, 1.4); b.cyl(.04, .4, .4, 2.0, -1.5, 'm', { seg: 5 }); b.sph(.07, .4, 2.24, -1.5, 'd', { seg: 8 });
    cannon(b, .094, 4.05, 1.42, 1.0, { m: [.5, .38, .56], sl: [[.2, .48], [.66, .95]], ev: [.5, .64], col: KG, mc: PD }); b.meta.mh = 2.6;
  },
});
Object.assign(SPG, {
  /* Koksan: 170 mm barrel longer than the vehicle, on an open tracked bed with the crew's seats and loading gear in plain sight */
  koksan2(b) {
    trk(b, 2.34, 5.3, .84, 6, .54);
    const g = tub(b, { w: 1.46, wi: .88, y0: .42, y1: 1.1, zb: -2.68, zg: 1.6, zn: 2.72, yn: .72, zf: 2.1 }); lid(b, -.48, 1.1, 1.3, .24); b.box(.3, .08, .06, -.48, 1.15, 1.6, 'g', { bevel: 0 }); g.put(b, 1.7, .14, .04, 0, .94, .06, PD, .01);
    /* cab shield and engine box forward, travel lock standing on the bow */
    blk(b, [[1.0, 1.08, 1.0], [1.0, 1.08, -.1], [.94, 1.46, .9], [.94, 1.46, -.1]], 'p', .05); deck(b, 1.2, .7, .2, 1.47, .4, 5); for (const s of [-1, 1]) { beam(b, s * 1.14, 1.06, 2.36, .1); hook(b, s * .6, .62, 2.72); tail(b, s * 1.28, .92, -2.78); bin(b, .42, .28, 1.4, s * 1.22, 1.26, .6, s, s > 0 ? PD : 't'); bar(b, [s * .5, 1.08, 1.9], [s * .16, 2.36, 2.2], .06, 'd', 6); }
    b.lathe([[.36, -.08], [.36, .08], [.26, .08], [.26, -.08]], 0, 2.6, 2.2, 'd', { seg: 16, crease: .5 });
    /* open working platform: treads, rails, seats, ready rounds, recoil spade let down astern */
    b.box(2.7, .06, 2.5, 0, 1.13, -1.4, 'd', { bevel: 0 }); for (let i = 0; i < 8; i++) b.box(2.6, .02, .05, 0, 1.17, -.3 - i * .3, PDD, { bevel: 0 }); for (const s of [-1, 1]) { rail(b, [[s * 1.38, 1.14, -.3], [s * 1.38, 1.62, -.3], [s * 1.38, 1.62, -2.6], [s * 1.38, 1.14, -2.6]], .024, 'd', 5); bar(b, [s * 1.38, 1.14, -1.45], [s * 1.38, 1.62, -1.45], .02, 'd', 4); bar(b, [s * .7, .8, -2.6], [s * .8, .5, -3.3], .07, 'd', 6); bar(b, [s * .5, 1.05, -2.6], [s * .7, .8, -3.2], .05, 's', 6); }
    blk(b, [[1.2, .06, -3.5], [1.2, .7, -3.24], [1.2, .06, -3.38], [1.2, .7, -3.12]], 'p', .02); for (const x of [-.8, 0, .8]) b.box(.1, .5, .3, x, .34, -3.44, 'd', { rx: .3 });
    for (let i = 0; i < 4; i++) { b.lathe([[.001, 0], [.1, 0], [.1, .5], [.06, .72], [.001, .82]], 1.08 - (i % 2) * .23, 1.16, -2.0 - (i >> 1) * .24, i % 2 ? 0x6a7048 : KG, { axis: 'y', seg: 10 }); }
    b.part('turret', [0, 1.14, -1.1]); b.lathe([[.78, 0], [.78, .14], [.66, .2], [.001, .2]], 0, 1.14, -1.1, 'd', { axis: 'y', seg: 20 }); for (const s of [-1, 1]) { plate(b, [[-1.9, 1.3], [-.5, 1.3], [-.8, 2.34], [-1.3, 2.42]], s * .36, s * .52, 'p', .035); b.cyl(.17, .12, s * .56, 2.16, -1.05, 'm', { rz: HP, seg: 12 }); }
    bx(b, .36, .08, .36, -.92, 1.72, -1.3, PD, .03); b.box(.32, .36, .06, -.92, 1.94, -1.5, PD, { rx: .1 }); bar(b, [-.92, 1.34, -1.3], [-.92, 1.7, -1.3], .04, 'm', 6); b.torus(.15, .02, -.72, 1.94, -.86, 'm', { seg: 12 }); eye(b, -.64, 2.3, -.72, .16, .28, .22, { gl: LENS }); plate(b, [[-.34, 1.34], [-.3, 1.34], [-.5, 2.46], [-.46, 2.46]], .44, 1.16, 'p', .015); plate(b, [[-.34, 1.34], [-.3, 1.34], [-.5, 2.46], [-.46, 2.46]], -.44, -1.16, 'p', .015);
    const muz = raise(b, .22, 2.16, -1.05, () => {
      b.part('barrel', [0, 2.16, -1.05], 'turret'); const y = 2.16, z = -1.05, r = .135; bx(b, .5, .52, .8, 0, y, z - .62, 'd', .05); b.box(.3, .3, .1, 0, y, z - 1.05, 's'); blk(b, [[.25, y - .26, z - .3], [.25, y + .26, z - .3], [.24, y - .22, z + 1.5], [.24, y + .22, z + 1.5]], 'p', .05); for (const s of [-1, 1]) { pipe(b, s * .16, y + .33, z - .3, z + 2.0, .085, PD); pipe(b, s * .16, y - .3, z - .1, z + 1.5, .07, 's'); } b.box(.5, .1, .1, 0, y + .33, z + 1.9, 'd');
      b.lathe([[r * 1.5, 1.4], [r * 1.42, 2.3], [r * 1.18, 2.4], [r * 1.02, 7.0], [r * 1.02, 7.35], [r * 1.9, 7.42], [r * 1.9, 7.72], [r * 1.1, 7.76], [r * 1.1, 7.88], [r * 1.9, 7.92], [r * 1.9, 8.2], [r * .8, 8.24], [r * .72, 7.95]], 0, y, z, KG, { seg: 18, crease: .5 }); b.cyl(r * .74, .02, 0, y, z + 8.05, 'k', { rx: HP, seg: 12 }); b.lathe([[r * 1.1, 4.5], [r * 1.3, 4.52], [r * 1.3, 5.0], [r * 1.1, 5.02]], 0, y, z, 't', { seg: 18, crease: .4 }); for (const q of [3.2, 6.2]) b.lathe([[r * 1.08, q], [r * 1.24, q], [r * 1.24, q + .1], [r * 1.08, q + .1]], 0, y, z, 'd', { seg: 18, crease: .4 });
    });
    b.meta.muzzle = muz([0, 2.16, 7.2]); b.meta.recoil = .55; b.meta.elev = .2; b.meta.mh = 3.0;
  },
});
/* M-2010 hull: short boat body on six wheels */
function m10(b) {
  const W = 1.32, zs = [1.62, .16, -1.42];
  blk(b, [[.8, .52, 2.0], [.8, .52, -2.2], [.8, 1.1, -2.5], [.8, 1.1, 2.3], [.8, .9, 2.6]], 'p', .05); blk(b, [[.94, .98, 2.72], [W, 1.12, 1.95], [W, 1.12, -2.45], [.9, 1.12, -2.6], [.96, 1.7, 1.42], [.96, 1.74, .8], [.96, 1.74, -1.5], [.96, 1.58, -2.4]], 'p', .05); blk(b, [[.94, .96, 2.7], [.92, .76, 2.5], [1.28, .92, 2.0], [1.28, 1.1, 1.95]], PD, .03);
  for (const z of zs) for (const s of [-1, 1]) { tire(b, s * 1.1, .49, z, .49, .4, s); b.box(.3, .12, .3, s * .82, .58, z, IRON, { bevel: 0 }); b.box(.28, .04, 1.1, s * 1.2, 1.06, z, PD, { bevel: 0 }); }
  const g = slope(1.42, 1.7, 2.72, .98); g.put(b, 1.66, .05, .56, 0, 1.12, .04, PD, .02);
  for (const s of [-1, 1]) {
    pane(b, [[s * .1, 1.46, 1.86], [s * .68, 1.46, 1.86], [s * .68, 1.64, 1.54], [s * .1, 1.64, 1.54]], .03, 'g', [0, 1, 1]); beam(b, s * .96, 1.22, 2.3, .1); hook(b, s * .6, .78, 2.66); lid(b, s * .48, 1.74, 1.1, .22); const Q = [[s * W, 1.12, 1.95], [s * W, 1.12, -2.45], [s * .96, 1.72, -2.4], [s * .96, 1.72, 1.42]];
    pane(b, onq(Q, .44, .6, .1, .86), .022, PD, [s, .4, 0]); for (const u of [.28, .36, .66, .74]) pane(b, onq(Q, u, u + .04, .48, .76), .02, 'g', [s, .4, 0]); bx(b, .22, .2, .9, s * 1.2, 1.36, -1.9, 'd', .04); b.cyl(.08, .12, s * 1.2, 1.38, -2.4, 'k', { rx: HP, seg: 8 }); tail(b, s * 1.1, 1.18, -2.58); b.cyl(.2, .2, s * .48, .7, -2.5, 'd', { rx: HP, seg: 12 });
  }
  deck(b, 1.4, .7, 0, 1.68, -1.94, 6, { rx: -.17 }); whip(b, .78, 1.74, .55, 1.6); return g;
}
Object.assign(IFV, {
  /* M-2010: six wheels, low cone turret with a pair of long 14.5 mm guns, tow roll on the flank */
  m2010b(b) {
    m10(b); flash(b, 1.4, .46, 0, 1.74, -1.14); for (const s of [-1, 1]) b.lathe([[.001, -.5], [.11, -.48], [.11, .48], [.001, .5]], s * 1.14, 1.66, -.7, CANVAS, { seg: 8, rough: 1 });
    b.part('turret', [0, 1.74, -.1]); b.lathe([[.84, 0], [.84, .07], [.78, .12], [.56, .5], [.5, .55], [.001, .56]], 0, 1.73, -.1, 'p', { axis: 'y', seg: 20, crease: .5 }); lid(b, -.18, 2.28, -.26, .22); eye(b, .34, 2.34, .06, .24, .22, .28, { gl: LENS }); bx(b, .66, .26, .28, 0, 1.98, -.8, 't', .03); for (const s of [-1, 1]) smk(b, s * .66, 2.08, -.3, 3, s, { dz: -.14 });
    b.part('barrel', [0, 2.06, .3], 'turret'); bx(b, .5, .3, .5, 0, 2.06, .38, PD, .04); for (const s of [-1, 1]) auto(b, s * .11, 2.06, .58, 1.75, .036, KG); b.meta.muzzle = [.11, 2.06, 2.35]; b.meta.muzzle2 = [-.11, 2.06, 2.35]; b.meta.recoil = .06; b.meta.mh = 2.6;
  },
  /* M-1992: low tracked hull, open-topped round turret, long twin 30 mm guns raised, dish radar on the back of the turret */
  m1992(b) {
    trk(b, 2.3, 4.85, .84, 6, .52); const g = tub(b, { w: 1.42, wi: .88, y0: .42, y1: 1.12, zb: -2.45, zg: 1.2, zn: 2.5, yn: .74, zf: 1.95 }); g.put(b, 1.6, .05, .6, 0, 1.0, .04, PD, .02); lid(b, -.46, 1.12, .96, .24); lid(b, .46, 1.12, .96, .24); for (const s of [-1, 1]) { b.box(.3, .08, .06, s * .46, 1.17, 1.26, 'g', { bevel: 0 }); beam(b, s * 1.08, 1.06, 2.16, .1); hook(b, s * .58, .64, 2.5); tail(b, s * 1.24, .94, -2.55); bin(b, .36, .24, 1.1, s * 1.22, 1.24, -1.6, s, PD); } deck(b, 1.4, .6, 0, 1.13, -2.02, 6);
    b.part('turret', [0, 1.12, -.35]); b.lathe([[1.04, 0], [1.2, .1], [1.24, .36], [1.06, .7], [.98, .7], [.98, .3], [.001, .3]], 0, 1.12, -.35, 'p', { axis: 'y', seg: 28, crease: .5 }); b.box(1.5, .04, 1.3, 0, 1.44, -.35, 'k', { bevel: 0 });
    for (const s of [-1, 1]) { chunk(b, [[s * .5, 1.2, .72], [s * 1.12, 1.2, .3], [s * .5, 1.86, .5], [s * 1.0, 1.86, .14], [s * .5, 1.2, .5], [s * 1.0, 1.2, .16], [s * .46, 1.8, .4], [s * .94, 1.8, .06]], 'p', .03); bx(b, .3, .08, .32, s * .64, 1.62, -.62, PD, .03); b.box(.28, .34, .06, s * .64, 1.84, -.8, PD, { rx: .12 }); bx(b, .3, .34, .7, s * 1.3, 1.52, -.5, 't', .04); smk(b, s * 1.18, 1.74, .1, 3, s, { dz: -.13 }); }
    b.part('radar', [0, 1.8, -1.35], 'turret'); b.box(.5, .4, .4, 0, 1.66, -1.24, 'd'); b.cyl(.09, .4, 0, 1.98, -1.35, 'd', { seg: 10 }); dish(b, 0, 2.5, -1.4, .56, flat(0x8a8a6a, .6, .25)); b.box(.3, .3, .3, 0, 2.44, -1.6, 'd');
    b.part('turret'); const muz = raise(b, .32, 1.86, -.3, () => { b.part('barrel', [0, 1.86, -.3], 'turret'); bx(b, .5, .4, 1.0, 0, 1.86, -.1, 'd', .05); for (const s of [-1, 1]) { b.lathe([[.1, .3], [.1, .9], [.06, .94]], s * .2, 1.86, -.1, PD, { seg: 12, crease: .5 }); auto(b, s * .2, 1.86, .3, 2.5, .046, KG); bx(b, .2, .3, .4, s * .38, 1.8, -.2, PD, .03); } b.box(.5, .08, .07, 0, 1.86, 1.6, 'd', { bevel: 0 }); eye(b, 0, 2.16, .1, .24, .22, .3, { gl: LENS }); });
    b.meta.muzzle = muz([.2, 1.86, 2.8]); b.meta.muzzle2 = muz([-.2, 1.86, 2.8]); b.meta.recoil = .06; b.meta.elev = .35; b.meta.mh = 2.7;
  },
});
Object.assign(TRUCK, {
  /* Bulsae-4: the M-2010 hull with five long missile boxes on a raised arm, camera ball on a stalk beside them */
  bulsae4(b) {
    m10(b); flash(b, 1.4, .4, 0, 1.74, .62);
    b.part('turret', [0, 1.74, -.7]); b.lathe([[.76, 0], [.76, .12], [.62, .2], [.001, .2]], 0, 1.72, -.7, 'd', { axis: 'y', seg: 18 }); for (const s of [-1, 1]) chunk(b, [[s * .2, 1.86, -.3], [s * .34, 1.86, -.3], [s * .2, 1.86, -1.0], [s * .34, 1.86, -1.0], [s * .2, 2.62, -.75], [s * .34, 2.62, -.75], [s * .2, 2.62, -1.05], [s * .34, 2.62, -1.05]], 'p', .03); bar(b, [0, 1.9, -.3], [0, 2.44, -.2], .07, 's', 8); b.cyl(.07, .6, -.86, 2.2, -.3, 'd', { seg: 8 }); b.sph(.2, -.86, 2.6, -.3, PD, { seg: 14 }); b.cyl(.11, .04, -.86, 2.6, -.11, LENS, { rx: HP, seg: 12 }); b.box(.3, .3, .4, -.72, 2.02, -.6, 'd');
    const muz = raise(b, .24, 2.62, -.9, () => { b.part('barrel', [0, 2.62, -.9], 'turret'); bx(b, 1.9, .14, 1.5, 0, 2.6, -.6, 'd', .03); for (let i = 0; i < 5; i++) { const x = -.76 + i * .38; bx(b, .33, .36, 2.7, x, 2.86, -.6, i === 2 ? 't' : KG, .03); b.box(.27, .3, .03, x, 2.86, .76, 'k', { bevel: 0 }); b.cyl(.11, .04, x, 2.86, .77, 'd', { rx: HP, seg: 10 }); b.box(.2, .2, .04, x, 2.86, -1.96, 'k', { bevel: 0 }); } for (const z of [-1.6, -.5, .5]) bx(b, 1.96, .06, .1, 0, 3.06, z, 'd', .01); });
    b.meta.muzzle = muz([0, 2.86, .8]); b.meta.elev = .2; b.meta.recoil = 0; b.meta.mh = 3.3;
  },
  /* KN-25: four tubes as thick as a man is tall, two over two, on a long 8x8 with a square split cab */
  kn25b(b) {
    const zs = [2.72, 1.4, -1.75, -3.07]; frame(b, -4.0, 3.5, zs, 1.1, .56, .46); for (const s of [-1, 1]) for (const z of zs) guard(b, s * 1.1, .56, z, .56, .5);
    cabin(b, { w: 1.3, wt: 1.2, y0: .94, yb: 1.6, y1: 2.32, z0: 2.1, zb: 3.62, zf: 3.68, zt: 3.44, win: [[.08, .42], [.54, .86]], split: 1 }); bumper(b, 1.3, .84, 3.74, PD, .34); b.box(1.7, .3, .04, 0, 1.28, 3.68, 'k', { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.05, .3, .05, -.7 + i * .28, 1.28, 3.7, PD, { bevel: 0 }); flash(b, 1.6, .5, 0, 2.32, 2.6); blk(b, [[1.2, 1.2, 2.04], [1.2, 1.2, .9], [1.1, 1.86, 2.0], [1.1, 1.86, .94]], 'p', .05); deck(b, 1.5, .7, 0, 1.87, 1.48, 5);
    blk(b, [[1.3, 1.16, .86], [1.3, 1.16, -4.0], [1.3, 1.34, .86], [1.3, 1.34, -4.0]], PD, .03); for (const s of [-1, 1]) { bin(b, .42, .46, 1.3, s * 1.12, .88, -.15, s); tail(b, s * 1.12, 1.0, -4.04); for (const z of [-3.8, .72]) { bx(b, .24, .66, .26, s * 1.32, .9, z, PD, .03); b.cyl(.08, .48, s * 1.32, .4, z, 's', { seg: 8 }); b.cyl(.24, .07, s * 1.32, .08, z, 'd', { seg: 10 }); } }
    b.part('turret', [0, 1.34, -2.0]); cradle(b, -2.0, 1.04);
    const WH = flat(0xc9c5b2, .6, .05), muz = raise(b, .36, 2.0, -3.0, () => { b.part('barrel', [0, 2.0, -3.0], 'turret'); const R = .39; for (const [x, y] of [[-.44, 2.28], [.44, 2.28], [-.44, 3.14], [.44, 3.14]]) { pipe(b, x, y, -4.2, .95, R, KG, { open: 1, seg: 20 }); b.lathe([[R * .8, -.2], [R * .7, .1], [R * .36, .5], [.001, .66]], x, y, .3, WH, { seg: 16, crease: .9 }); b.lathe([[R * .81, -.04], [R * .76, .08]], x, y, .3, 't', { seg: 16 }); for (const q of [-3.9, -2.3, -.7, .7]) b.lathe([[R, q], [R * 1.08, q], [R * 1.08, q + .12], [R, q + .12]], x, y, 0, q > 0 ? 't' : 'd', { seg: 18, crease: .4 }); b.cyl(R * .8, .03, x, y, -4.21, 'k', { rx: HP, seg: 14 }); } for (const z of [-3.2, -1.5, .1]) bx(b, 1.84, .16, .16, 0, 1.86, z, 'd', .02); b.box(.12, 1.7, 4.4, 0, 2.7, -1.8, 'd'); });
    b.meta.muzzle = muz([.44, 2.28, 1.05]); b.meta.muzzle2 = muz([-.44, 3.14, 1.05]); b.meta.elev = .25; b.meta.recoil = 0; b.meta.mh = 4.0;
  },
  /* Hwasong-11: two pointed missiles lying half raised between the folded roof doors of an 8x8 */
  kn23(b) {
    const zs = [2.9, 1.62, -1.5, -2.8]; frame(b, -4.1, 3.8, zs, 1.14, .58, .48); for (const s of [-1, 1]) for (const z of zs) guard(b, s * 1.14, .58, z, .58, .5);
    /* low nose cab with a deep raked screen */
    blk(b, [[1.38, .92, 2.1], [1.38, .92, 4.1], [1.38, 1.36, 4.42], [1.38, 1.36, 2.1]], 'p', .06); blk(b, [[1.38, 1.34, 2.1], [1.38, 1.34, 4.4], [1.22, 2.12, 3.62], [1.22, 2.2, 2.1]], 'p', .06); bumper(b, 1.2, .82, 4.2, 'd', .26);
    for (const s of [-1, 1]) { pane(b, onq([[0, 1.34, 4.4], [s * 1.38, 1.34, 4.4], [s * 1.22, 2.12, 3.62], [0, 2.12, 3.62]], .03, .9, .14, .84), .025, 'g', [0, 1, 1]); const Q = [[s * 1.38, 1.34, 3.6], [s * 1.38, 1.34, 2.1], [s * 1.22, 2.18, 2.1], [s * 1.22, 2.18, 3.6]]; for (const [a, c] of [[.06, .42], [.54, .9]]) { pane(b, onq(Q, a, c, .16, .8), .02, 'g', [s, .2, 0]); b.box(.02, .8, .025, s * 1.385, 1.3, 3.6 - c * 1.5 - .04, 'k', { bevel: 0 }); } beam(b, s * 1.08, 1.14, 4.28, .1); }
    flash(b, 1.6, .6, 0, 2.18, 2.7); deck(b, 1.6, .5, 0, 1.8, 1.78, 4); blk(b, [[1.3, 1.1, 2.06], [1.3, 1.1, 1.44], [1.26, 1.8, 2.06], [1.26, 1.8, 1.44]], 'p', .04);
    /* missile bay: side walls, doors folded out flat, rear jacks and blast plate */
    b.box(2.3, .1, 5.4, 0, 1.2, -1.3, 'k', { bevel: 0 }); for (const s of [-1, 1]) { bx(b, .16, .82, 5.4, s * 1.28, 1.52, -1.3, 'p', .04); chunk(b, [[s * 1.34, 1.94, 1.3], [s * 1.34, 1.94, -3.9], [s * 1.86, 2.3, 1.3], [s * 1.86, 2.3, -3.9], [s * 1.38, 1.88, 1.3], [s * 1.38, 1.88, -3.9], [s * 1.9, 2.24, 1.3], [s * 1.9, 2.24, -3.9]], PD, .015); for (const z of [.8, -1.3, -3.4]) b.cyl(.06, .4, s * 1.34, 1.93, z, 'd', { rx: HP, seg: 8 }); for (let i = 0; i < 4; i++) b.box(.03, .6, .06, s * 1.37, 1.5, .8 - i * 1.4, PDD, { bevel: 0 }); bx(b, .28, .8, .3, s * 1.2, .95, -4.06, PD, .03); b.cyl(.09, .5, s * 1.2, .4, -4.06, 's', { seg: 8 }); b.cyl(.27, .08, s * 1.2, .08, -4.06, 'd', { seg: 12 }); tail(b, s * 1.24, 1.36, -4.24); bin(b, .4, .42, 1.3, s * 1.14, .82, .05, s, PD); }
    const MW = flat(0x8b8c6c, .55, .1), MN = flat(0xd6d2c0, .5, .05), muz = raise(b, .3, 1.5, -3.6, () => { b.part('barrel', [0, 1.5, -3.6]); for (const s of [-1, 1]) {
      const x = s * .6, y = 1.88; b.lathe([[.001, -4.0], [.24, -4.0], [.42, -3.7], [.43, -3.4], [.43, -.4], [.4, .3], [.31, 1.1], [.17, 1.95], [.05, 2.5], [.001, 2.6]], x, y, 0, MW, { seg: 22, crease: 1 }); b.lathe([[.316, 1.11], [.29, 1.3], [.18, 1.96], [.06, 2.52], [.001, 2.63]], x, y, 0, MN, { seg: 22, crease: 1 }); for (const [q, c] of [[-.7, 't'], [-3.0, 'd'], [-2.0, 'd']]) b.lathe([[.43, q], [.444, q], [.444, q + (c === 't' ? .42 : .1)], [.43, q + (c === 't' ? .42 : .1)]], x, y, 0, c, { seg: 22, crease: .4 });
      for (let i = 0; i < 4; i++) { const a = PI / 4 + i * HP, u = Math.cos(a), v = Math.sin(a); chunk(b, [[.4, -3.95], [.4, -3.35], [.74, -3.95], [.7, -3.62]].flatMap(([r, z]) => [-.02, .02].map(t => [x + u * r - v * t, y + v * r + u * t, z])), 'd', .006); } bx(b, .5, .12, 4.6, x, y - .46, -1.5, 'd', .03); } for (const z of [-3.2, -1.6, 0]) bx(b, 2.0, .12, .2, 0, 1.46, z, 'd', .02); });
    b.meta.muzzle = muz([.6, 1.88, 2.7]); b.meta.elev = 1.15; b.meta.elevSpeed = .7; b.meta.recoil = 0; b.meta.mh = 3.4;
  },
  /* Sungri: old long-nosed lorry with round wings, slatted wooden body, sacks and drums as the load */
  sungri58(b) {
    const zs = [2.2, -1.0, -2.16]; frame(b, -3.0, 2.7, zs, 1.0, .5, .34); const DK = flat(0x4d5236, .7, .1);
    /* bonnet, slatted grille, rounded wings over the front wheels */
    b.loft([[2.92, 1.02, .8, 1.5], [2.8, 1.1, .78, 1.58], [1.4, 1.34, .78, 1.74]].map(([z, w, y0, y1]) => ({ at: z, pts: S.rr(w, y1 - y0, .16, (y0 + y1) / 2) })), 0, 0, 0, 'p', { crease: .7 }); b.box(.76, .6, .05, 0, 1.14, 2.92, 'k', { bevel: 0 }); for (let i = 0; i < 7; i++) b.box(.04, .6, .06, -.33 + i * .11, 1.14, 2.935, PD, { bevel: 0 }); for (const s of [-1, 1]) for (let i = 0; i < 4; i++) b.box(.02, .22, .05, s * .64, 1.36, 1.7 + i * .16, 'k', { bevel: 0 }); b.box(.1, .06, .5, 0, 1.66, 2.3, 'm', { bevel: 0 });
    for (const s of [-1, 1]) { b.loft([{ at: s * .66, k: .92 }, { at: s * .84, k: 1 }, { at: s * 1.16, k: 1 }, { at: s * 1.24, k: .94 }].sort((p, q) => p.at - q.at).map(({ at, k }) => ({ at, pts: [[-.72, .56], [-.7, .8], [-.42, 1.1 * k], [0, 1.2 * k], [.42, 1.1 * k], [.7, .8], [.74, .6], [.64, .6], [.36, .98 * k], [0, 1.08 * k], [-.36, .98 * k], [-.62, .56]] })), 0, 0, 2.2, DK, { axis: 'x', crease: .8 }); beam(b, s * .78, 1.32, 2.86, .13); b.box(.44, .06, 1.1, s * 1.04, .58, 1.06, 'd', { bevel: 0 }); }
    blk(b, [[1.2, .62, 3.02], [1.2, .82, 3.02], [1.1, .62, 3.14], [1.1, .82, 3.14]], 'd', .03); for (const s of [-1, 1]) hook(b, s * .5, .7, 3.16);
    /* narrow upright cab with a two-piece screen */
    cabin(b, { w: 1.02, wt: .94, y0: .84, yb: 1.62, y1: 2.32, z0: .5, zb: 1.52, zf: 1.52, zt: 1.38, win: [[.14, .72]], split: 1 }); flash(b, 1.4, .7, 0, 2.32, .92); b.box(1.7, .06, .24, 0, 2.3, 1.5, PD, { rx: .3, bevel: 0 });
    for (const s of [-1, 1]) { b.lathe([[.001, -.42], [.24, -.4], [.26, -.34], [.26, .34], [.24, .4], [.001, .42]], s * .96, .78, .02, DK, { seg: 14, crease: .5 }); for (const z of zs.slice(1)) guard(b, s * 1.0, .5, z, .5, .38, 'd'); tail(b, s * .92, .94, -3.04); }
    /* wooden body: planks with gaps between them on steel stakes */
    const WD = [0x8a6a42, 0, 0, 0, 0, .92], WD2 = [0x6f5434, 0, 0, 0, 0, .92]; b.box(2.3, .1, 3.5, 0, 1.12, -1.26, 'd'); for (let i = 0; i < 9; i++) b.box(.23, .03, 3.44, -1.02 + i * .255, 1.185, -1.26, i % 2 ? WD : WD2, { bevel: 0 }); for (const s of [-1, 1]) { for (let j = 0; j < 4; j++) b.box(.05, .15, 3.5, s * 1.13, 1.3 + j * .2, -1.26, j === 3 ? 't' : j % 2 ? WD2 : WD, { bevel: 0 }); for (let i = 0; i < 5; i++) b.box(.06, .86, .08, s * 1.17, 1.58, .4 - i * .83, 'd', { bevel: 0 }); } for (const z of [.48, -3.0]) for (let j = 0; j < 4; j++) b.box(2.26, .15, .05, 0, 1.3 + j * .2, z, j % 2 ? WD : WD2, { bevel: 0 });
    b.part('cargo'); const SK = [0xb7a57c, 0, 0, 0, 0, 1], SK2 = [0x9b8a63, 0, 0, 0, 0, 1]; for (let j = 0; j < 3; j++) for (let i = 0; i < 6 - j; i++) for (const s of [-1, 1]) bx(b, .86, .25, .5, s * .5, 1.33 + j * .24, .16 - j * .12 - i * .4, (i + j) % 3 ? SK : SK2, .09, { ry: ((i * 7 + j * 3) % 5 - 2) * .05 }); for (const [x, c] of [[-.68, 0x5a6a3a], [0, 0x7a3a28], [.68, 0x5a6a3a]]) b.lathe([[.001, 0], [.27, 0], [.285, .03], [.27, .26], [.285, .28], [.27, .52], [.285, .54], [.27, .78], [.001, .8]], x, 1.2, -2.62, [c, 0, 0, .4, 0, .6], { axis: 'y', seg: 14, crease: .5 });
    b.meta.mh = 2.7;
  },
});

Object.assign(CAR, {
  /* Robot Wolf: angular armoured trunk with a team saddle, bent jointed legs, lens-faced head, rifle on a turret ring over the shoulders */
  wolf2(b) {
    const hy = .66, hz = .36, G = flat(0x4b5248, .5, .4);
    const leg = (s, f) => {
      const x = s * .27, z = f * hz, k = [x + s * .05, .37, z - f * .02 - .17], ft = [x + s * .04, .06, z + .04];
      b.lathe([[.001, -.07], [.1, -.07], [.115, -.04], [.115, .04], [.1, .07], [.001, .07]], x, hy, z, 'd', { axis: 'x', seg: 14, crease: .6 }); b.cyl(.05, .16, x + s * .01, hy, z, IRON, { rz: HP, seg: 8 });
      chunk(b, [[-.045, hy + .07, z + .09], [.045, hy + .07, z + .09], [-.045, hy + .05, z - .1], [.045, hy + .05, z - .1], [-.03, k[1] - .03, k[2] + .06], [.03, k[1] - .03, k[2] + .06], [-.03, k[1] - .02, k[2] - .06], [.03, k[1] - .02, k[2] - .06]].map(p => [p[0] + x + s * .06, p[1], p[2]]), 'p', .015);
      b.cyl(.055, .11, k[0], k[1], k[2], 'd', { rz: HP, seg: 10 }); bar(b, [k[0], k[1], k[2]], [ft[0], ft[1] + .03, ft[2]], .032, G, 8); bar(b, [k[0], k[1] - .06, k[2] + .05], [ft[0], ft[1] + .08, ft[2] + .01], .014, 's', 5); b.lathe([[.001, -.05], [.06, -.05], [.07, 0], [.06, .05], [.001, .05]], ft[0], ft[1], ft[2], [0x1c1d1e, 0, 0, 0, 0, .95], { axis: 'x', seg: 10, crease: .8 });
    };
    b.part('legL', [0, hy, 0]); leg(1, 1); leg(-1, -1); b.part('legR', [0, hy, 0]); leg(-1, 1); leg(1, -1); b.part('body');
    blk(b, [[.1, .52, .56], [.16, .58, -.56], [.12, .54, -.3], [.21, .68, .5], [.21, .68, -.54], [.12, .84, .4], [.13, .84, -.5]], 'p', .025); blk(b, [[.14, .845, -.02], [.14, .845, -.46], [.11, .885, -.06], [.11, .885, -.42]], 't', .012); for (const s of [-1, 1]) { b.box(.02, .05, .7, s * .213, .7, 0, 'd', { bevel: 0 }); for (let i = 0; i < 3; i++) b.box(.02, .05, .03, s * .2, .77, -.2 - i * .07, 'k', { bevel: 0 }); }
    /* head on a short neck: slab face with two lenses and a light bar */
    blk(b, [[.07, .66, .5], [.07, .8, .5], [.06, .72, .7], [.06, .84, .7]], 'd', .015); blk(b, [[.13, .7, .66], [.13, .92, .64], [.1, .68, .9], [.1, .84, .94]], 'p', .02); b.box(.19, .12, .02, 0, .77, .928, 'k', { rx: -.12, bevel: 0 }); for (const s of [-1, 1]) { b.cyl(.036, .03, s * .05, .785, .935, 'g', { rx: HP, seg: 10 }); b.box(.02, .09, .05, s * .125, .95, .7, 'd', { bevel: 0 }); } b.box(.14, .018, .02, 0, .715, .935, [0x6fd0ff, 0, 0, 0, 1, .3], { bevel: 0 }); b.lathe([[.06, 0], [.06, .05], [.045, .07], [.001, .07]], 0, .92, .72, 'k', { axis: 'y', seg: 12, crease: .5 });
    /* gun mount */
    b.lathe([[.1, 0], [.1, .05], [.07, .07], [.001, .07]], 0, .84, .2, 'd', { axis: 'y', seg: 14 }); b.box(.07, .14, .12, 0, .96, .18, 'd'); bx(b, .09, .11, .46, 0, 1.07, .16, 'k', .015); bx(b, .13, .15, .2, .12, 1.05, .1, PD, .02); bx(b, .08, .1, .16, -.09, 1.11, .2, 'p', .015); b.box(.055, .06, .02, -.09, 1.11, .285, LENS, { bevel: 0 }); b.lathe([[.035, 0], [.035, .16], [.018, .18], [.018, .42], [.03, .43], [.03, .52], [.012, .53]], 0, 1.07, .38, G, { seg: 8, crease: .5 }); b.cyl(.008, .55, -.11, 1.12, -.46, 'm', { seg: 4 });
    b.meta.muzzle = [0, 1.07, .92]; b.meta.recoil = 0; b.meta.inf = true; b.meta.mh = 1.15; grow(b, 1.3);
  },
});
