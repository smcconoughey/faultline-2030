/* What one nation makes of star metal and chips: machines reworked from ones it has, and the plates its tanks wear once
   the upgrade is there (part `kit` on the hull, `kitT` on the turret; the game hides both until then). Real metres. */
import { HP } from '../util.js';
import { TANK, IFV } from './armor.js';
import { CAR, TRUCK } from './wheeled.js';
import { whip, LAMP, SENS, OPT } from './west_kit.js';
import { blk, bx, rod, grow, raise, trk, S2, PD, PDD, IRON } from './east_kit.js';
import { quad } from './near2030_east.js';
import { taian } from './east_cn.js';

const K = .79, KL = .7, STAR = [0x6b645b, 0, 0, .25, 0, .62], STAR2 = [0x55483d, 0, 0, .2, 0, .75], COPPER = [0xa9784e, 0, 0, .75, 0, .36], OLIVE = [0x4c5236, 0, 0, .1, 0, .7];
/* on top of a finished model, still in real metres */
const rework = (base, k, fn) => b => { base(b); const m = b.meta; grow(b, 1 / k); if (m.recoil) m.recoil /= k; fn(b, m); grow(b, k); if (m.recoil) m.recoil *= k; };
/* a rough slab, its corners cut unevenly, with four bolts */
const slab = (b, x, y, z, w, h, l, o = {}) => {
  b.box(w, h, l, x, y, z, o.c || STAR, { bevel: .035, ...o });
};
const studs = (b, pts, r = .035) => { for (const [x, y, z] of pts) b.sph(r, x, y, z, IRON, { seg: 6 }); };

/* slabs along the hull sides, on the bow and round the turret */
const plates = o => (b, m) => {
  const t = b.info.turret.pivot; b.part('kit');
  S2(s => { for (let i = 0; i < o.n; i++) { const z = o.z0 - (i + .5) * (o.z0 - o.z1) / o.n, q = ((i * 37) % 5 - 2) * .012; slab(b, s * (o.x + .07), o.y + q, z, .13, o.h + q * 2, (o.z0 - o.z1) / o.n - .06, { c: i & 1 ? STAR2 : STAR, rz: s * .04 }); studs(b, [[s * (o.x + .15), o.y + .16, z - .22], [s * (o.x + .15), o.y + .16, z + .22]]); } });
  for (const x of [-.62, 0, .62]) slab(b, x, o.bow[0], o.bow[1], .56, .12, 1.05, { c: x ? STAR : STAR2, rx: o.bow[2] });
  b.part('kitT', t, 'turret'); S2(s => o.cheek.forEach(([x, y, z, w, h, ry], i) => slab(b, s * x, y, z, .15, h, w, { c: i & 1 ? STAR2 : STAR, ry: s * ry, rz: -s * .1 })));
  b.part('body');
};

const worn = (T, k, o) => { const base = TANK[T]; TANK[T] = rework(base, k, plates(o)); };
worn('songun', K, { x: 1.72, y: 1.02, h: .5, n: 6, z0: 2.5, z1: -2.3, bow: [1.24, 2.62, .32], cheek: [[.86, 1.72, 1.12, .8, .46, .9], [1.36, 1.72, .5, .8, .46, .28], [1.42, 1.72, -.4, .85, .44, -.06]] });
worn('chonma20', K, { x: 1.78, y: 1.06, h: .52, n: 6, z0: 2.7, z1: -2.4, bow: [1.32, 2.75, .28], cheek: [[.98, 1.92, 1.0, .85, .48, .85], [1.5, 1.92, .3, .85, .48, .2], [1.52, 1.92, -.65, .9, .46, -.05]] });
worn('challenger3', K, { x: 1.86, y: 1.12, h: .66, n: 5, z0: 2.7, z1: -2.2, bow: [1.42, 2.95, .3], cheek: [[1.05, 2.02, 1.3, 1.0, .56, .75], [1.6, 2.02, .35, 1.0, .56, .1], [1.6, 2.02, -.75, 1.0, .54, -.04]] });

/* T-14 with the 152 mm gun: a longer, thicker tube with a star-metal sleeve and a slotted brake */
TANK.t152 = rework(TANK.t14, K, (b, m) => {
  const [x, y, z] = m.muzzle, L = 1.35; b.part('barrel');
  b.lathe([[.16, -4.4], [.21, -4.3], [.21, -2.9], [.165, -2.75], [.16, -1.4], [.2, -1.35], [.2, -.95], [.155, -.9], [.15, L - .95], [.23, L - .85], [.24, L - .1], [.2, L], [.11, L], [.1, L - .3]], x, y, z, 'p', { seg: 18, crease: .5 });
  for (const q of [-3.95, -3.5, -3.05]) b.lathe([[.21, q], [.235, q + .02], [.235, q + .16], [.21, q + .18]], x, y, z, STAR, { seg: 18, crease: .5 });
  S2(s => { for (let i = 0; i < 3; i++) b.box(.06, .16, .12, x + s * .215, y, z + L - .7 + i * .2, 'k', { bevel: 0 }); });
  b.cyl(.1, .02, x, y, z + L - .06, 'k', { rx: HP, seg: 14 }); m.muzzle = [x, y, z + L]; m.recoil = .6;
});

/* the launcher truck with one long rail of copper coils in place of the pods, a rocket on it and four more beside it */
TRUCK.coil = b => {
  taian(b); const T = -3.4, Y = 2.62; b.part('turret', [0, 1.57, T]); b.lathe([[1.15, 0], [1.15, .1], [1.0, .24], [.001, .24]], 0, 1.56, T, PD, { axis: 'y', seg: 26, crease: .5 }); blk(b, [[1.0, 1.75, -2.6], [1.0, 1.75, -4.5], [1.05, 2.12, -2.9], [1.05, 2.12, -4.7]], 'p', .04);
  S2(s => { rod(b, [s * .55, 1.8, -2.9], [s * .5, 2.4, -.8], .13, .13, 's'); bx(b, .5, .62, 2.6, s * .95, 2.0, -3.9, 'p', .04); for (let i = 0; i < 4; i++) bx(b, .02, .44, .06, s * 1.21, 2.08, -4.8 + i * .6, PDD, .005); });
  const muz = raise(b, .2, 2.2, -4.4, () => {
    b.part('barrel', [0, 2.2, -4.4], 'turret'); bx(b, .7, .24, 8.6, 0, 2.14, -2.5, 'p', .03);
    S2(s => { bx(b, .14, .8, 8.6, s * .56, 2.3, -2.5, PD, .02); bx(b, .05, .06, 8.4, s * .3, 2.34, -2.5, IRON, .005); rod(b, [s * .66, 2.42, -6.7], [s * .66, 2.42, 1.5], .05, .05, 'k'); });
    /* the coils, closer together towards the muzzle */
    for (let i = 0; i < 13; i++) { const z = -6.4 + 8.0 * Math.pow(i / 12, .82); b.torus(.5, .085, 0, Y + .1, z, COPPER, { seg: 22 }); S2(s => bx(b, .12, .5, .16, s * .52, 2.36, z, i & 1 ? PDD : 'd', .01)); }
    /* the rocket: nose, body, folded fins */
    b.part('missile', [0, 2.2, -4.4], 'barrel'); b.lathe([[.001, -5.9], [.2, -5.9], [.24, -5.8], [.24, .2], [.17, .75], [.001, 1.25]], 0, Y + .1, 0, OLIVE, { seg: 18, crease: .5 }); b.lathe([[.245, -.4], [.25, -.38], [.25, -.24], [.245, -.22]], 0, Y + .1, 0, 0xd8b23a, { seg: 18, crease: .5 }); for (const k of [-1, 1]) for (const q of [-1, 1]) b.box(.02, .2, .5, k * .2, Y + .1 + q * .2, -5.6, PDD, { rz: -k * q * HP / 2, bevel: 0 });
    b.part('barrel');
  });
  b.meta.muzzle = muz([0, Y + .1, 2.0]); b.meta.elev = .45; b.meta.recoil = .2; b.meta.mh = 4.6; grow(b, KL);
};

/* the Type-X as a scout: marker head on a mast, a drone on its pad behind the turret */
IFV.rcv = rework(IFV.typex, K, b => {
  b.part('turret'); b.cyl(.05, .9, -.42, 2.7, -.6, 'd', { seg: 10 }); bx(b, .34, .3, .3, -.42, 3.12, -.6, 'p', .04); b.cyl(.09, .03, -.42, 3.28, -.44, SENS, { rx: HP, seg: 12 }); b.cyl(.05, .03, -.31, 3.2, -.44, OPT, { rx: HP, seg: 10 }); b.sph(.09, -.42, 3.52, -.6, 'k', { seg: 10 });
  b.part('body'); bx(b, 1.5, .06, 1.1, 0, 1.46, -2.05, PDD, .01); S2(s => { bx(b, .05, .03, 1.0, s * .55, 1.53, -2.05, LAMP, 0); }); rod(b, [.62, 1.5, -1.5], [.62, 1.5, -1.3], .16, .16, 'k');
  b.part('quad', [0, 1.52, -2.05]); quad(b, 0, 1.52, -2.05); b.part('body');
});

/* a low tracked robot, 2.4 m long, with a pile of round anti-tank mines strapped on */
CAR.courier = b => {
  trk(b, 1.36, 2.5, .62, 5, .3, { r: .17 }); blk(b, [[.52, .24, 1.0], [.52, .24, -1.05], [.56, .62, 1.2], [.56, .62, -1.22]], 'p', .03); bx(b, 1.66, .06, 2.3, 0, .66, 0, 'p', .015); S2(s => { bx(b, .04, .1, 2.2, s * .8, .73, 0, PDD, .01); b.cyl(.07, .06, s * .36, .5, 1.2, LAMP, { rx: HP, seg: 10 }); });
  /* the load: two stacks of mines, a crate, straps */
  for (const [x, z, n] of [[-.36, -.1, 4], [.36, -.1, 3], [-.36, -.76, 3], [.36, -.76, 4]]) for (let i = 0; i < n; i++) { const y = .7 + i * .15; b.lathe([[.001, 0], [.3, 0], [.32, .03], [.32, .09], [.26, .13], [.001, .13]], x, y, z, i & 1 ? OLIVE : 'd', { axis: 'y', seg: 18, crease: .5 }); b.cyl(.09, .03, x, y + .14, z, 'k', { seg: 10 }); }
  bx(b, 1.1, .3, .4, 0, .84, .5, 0x6b5a3a, .02); for (const z of [-.76, -.1]) { rod(b, [-.8, .72, z], [-.36, 1.34, z], .03, .02, 'k'); rod(b, [.8, .72, z], [.36, 1.34, z], .03, .02, 'k'); rod(b, [-.36, 1.34, z], [.36, 1.34, z], .03, .02, 'k'); }
  /* camera mast and aerials */
  b.cyl(.03, .6, 0, 1.0, .95, 'd', { seg: 8 }); bx(b, .24, .16, .16, 0, 1.36, .95, PD, .02); b.cyl(.05, .03, -.05, 1.36, 1.04, OPT, { rx: HP, seg: 10 }); b.cyl(.035, .03, .06, 1.36, 1.04, SENS, { rx: HP, seg: 10 }); whip(b, .6, .7, -1.05, 1.5); whip(b, -.6, .7, -1.05, 1.1);
  b.meta.mh = 1.7; grow(b, 1.05);
};
