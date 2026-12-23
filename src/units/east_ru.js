/* Russian ground vehicles, drawn in real metres from photographs and published sizes; each is scaled once, as a whole, by the
   last line of its function. Tank's right is -X: commander there, gunner on the left. */
import { HP, PI } from '../util.js';
import { CANVAS } from './common.js';
import { TANK } from './armor.js';
import { PD, PDD, IRON, LENS, flat, chunk, blk, bx, pipe, trk, lid, cup, eye, deck, vent, beam, tail, hook, whip, cable, bin, barrel2, kord, cannon, tiles, skirt, onq, tub, grow, slats, rod, net, bank } from './east_kit.js';

const RG = flat(0x5d6a4f, .5, .3), LOG = [0x5b4a34, 0, 0, 0, 0, .95];
/* game units per metre, shared with every other army: fighting vehicles, then lorries and truck launchers */
const K = .79, KL = .7;
const flash = (b, w, d, x, y, z, o = {}) => bx(b, w, .03, d, x, y + .012, z, 't', .01, o);

/* T-72 and T-90 hull: 6.86 m long, six 750 mm wheels, wide fenders, shallow glacis, driver in the middle */
function h72(b, o = {}) {
  trk(b, 2.79, 6.5, .97, 6, .58, { r: .375, zs: [2.13, 1.28, .43, -.42, -1.27, -2.12], sk: o.sk });
  const g = tub(b, { w: 1.7, wi: 1.02, y0: .47, y1: 1.4, fy: 1.17, zb: -3.3, zg: 1.72, zn: 3.3, yn: .84, zf: 2.72 });
  g.grid(b, -1.0, 1.0, o.big ? 4 : 8, .1, 1.28, o.big ? 2 : 1, .055, 'p'); if (!o.big) g.grid(b, -1.0, 1.0, 8, 1.3, 1.62, 1, .05, 'p');
  lid(b, 0, 1.4, 1.52, .26); b.box(.36, .07, .07, 0, 1.45, 1.86, 'g', { bevel: 0 });
  for (const s of [-1, 1]) {
    beam(b, s * 1.12, 1.22, 2.86, .1); for (const k of [-.14, .14]) b.cyl(.012, .3, s * 1.12 + k, 1.24, 2.96, 'd', { seg: 4 }); hook(b, s * .72, .76, 3.36); tail(b, s * 1.45, 1.2, -3.36);
    /* flat bins and fuel cells along the fenders, their lids barely proud of the deck */
    for (const [z, d] of [[1.35, 1.1], [.1, 1.25], [-1.2, 1.2], [-2.45, 1.1]]) { bx(b, .6, .07, d, s * 1.37, 1.42, z, 'p', .02); for (const q of [-.3, .3]) b.box(.05, .05, .09, s * 1.67, 1.44, z + q * d, 'd', { bevel: 0 }); }
  }
  /* front mudguards: down over the idler, closed at the side */
  for (const s of [-1, 1]) chunk(b, [1.06, 1.71].flatMap(x => [[s * x, 1.385, 2.6], [s * x, 1.1, 2.6], [s * x, 1.3, 3.0], [s * x, .98, 3.42], [s * x, .84, 3.42], [s * x, .9, 3.1]]), 'p', .02);
  deck(b, 2.0, .55, 0, 1.41, -2.78, 6); deck(b, 1.7, .3, 0, 1.41, -2.12, 3); b.box(1.9, .03, .5, 0, 1.415, -1.62, PD, { bevel: 0 }); vent(b, 1.72, 1.28, -1.75, .16, .7, 1, 4);
  b.cyl(.11, 2.7, 0, 1.0, -3.44, LOG, { rz: HP, seg: 10 }); for (const s of [-.85, .85]) b.box(.05, .3, .3, s, 1.0, -3.4, 'd', { bevel: 0 }); cable(b, [[-1.0, 1.44, -2.4], [-1.05, 1.44, -1.0], [-.95, 1.44, .3]], .022);
  return g;
}

Object.assign(TANK, {
  /* T-72B3: low cast dome, a ring of Kontakt-5 wedges tight against its front, smoke tubes on the left only, snorkel across the back */
  t72b3(b) {
    h72(b); for (const s of [-1, 1]) skirt(b, s, 1.72, .74, 1.24, -2.95, 2.72, 6, PD, .035, .01);
    for (const s of [-1, 1]) { barrel2(b, s * .52, 1.42, -3.62, .3, .95, s > 0 ? PD : 'p'); b.box(.05, .5, .36, s * .52, 1.2, -3.42, 'd', { bevel: 0 }); }
    const T = .15, Y = 1.4; b.part('turret', [0, Y, T]);
    b.lathe([[1.14, .03], [1.24, .16], [1.24, .34], [1.12, .55], [.86, .7], [.5, .77], [.001, .79]], 0, Y, T, 'p', { axis: 'y', seg: 32, crease: .9 }); b.lathe([[1.08, 0], [1.08, .06]], 0, Y - .02, T, 'k', { axis: 'y', seg: 24 });
    for (const s of [-1, 1]) for (let i = 0; i < 4; i++) {
      const a = s * (.43 + i * .345); chunk(b, [[-.255, .33, 1.62], [.255, .33, 1.62], [-.255, .385, 1.61], [.255, .385, 1.61], [-.2, .7, .93], [.2, .7, .93], [-.2, .13, 1.13], [.2, .13, 1.13]], 'p', .015, { ry: a, x: 0, y: Y, z: T });
    }
    for (const s of [-1, 1]) { for (let i = 0; i < 2; i++) bx(b, .36, .06, .4, s * (.3 + i * .36), Y + .755 - i * .05, T + .58 - i * .22, 'p', .015, { rx: .16, ry: s * i * .35, rz: -s * i * .14 }); /* flank boxes of light reactive armour */
      bx(b, .3, .42, 1.1, s * 1.22, Y + .42, T - .82, 'p', .04, { ry: s * .2 }); for (let i = 0; i < 5; i++) b.box(.02, .3, .03, s * 1.4, Y + .42, T - 1.2 + i * .19, PD, { ry: s * .2, bevel: 0 }); }
    bank(b, 1.2, Y + .36, T - .02, 2, 4, 1, { out: .55, up: .6 });
    /* bins and snorkel at the back */
    bx(b, 1.9, .4, .5, 0, Y + .42, T - 1.34, PD, .04); flash(b, 1.8, .44, 0, Y + .62, T - 1.34); b.lathe([[.001, -.85], [.13, -.84], [.14, -.8], [.14, .8], [.13, .84], [.001, .85]], 0, Y + .36, T - 1.74, 'p', { axis: 'x', seg: 14, crease: .5 }); for (const s of [-.55, .55]) b.lathe([[.14, -.03], [.155, -.025], [.155, .025], [.14, .03]], s, Y + .36, T - 1.74, 'd', { axis: 'x', seg: 14 });
    cup(b, -.5, Y + .7, T - .12, .36, .15); kord(b, -.5, Y + 1.14, T + .1, 1.35, { box: PD }); lid(b, .52, Y + .7, T - .25, .27); eye(b, .56, Y + .88, T + .42, .36, .34, .46, { gl: LENS }); b.cyl(.06, .34, .12, Y + .92, T - .72, 'd', { seg: 8 }); b.cyl(.035, .26, .12, Y + 1.2, T - .72, 'd', { seg: 6 }); whip(b, .85, Y + .5, T - 1.1, 1.9);
    cannon(b, .086, 5.2, Y + .32, .9, { m: [.44, .42, .56], sl: [[.15, .43], [.6, .78], [.8, .97]], ev: [.45, .58], col: RG, mc: CANVAS }); b.meta.mh = 2.9; grow(b, K);
  },
  /* T-90M: wide flat welded turret with a sharp overhanging Relikt edge and netting under it, bustle box in a slat cage,
     tall remote gun on the commander's side, slats over the last third of the hull */
  t90m(b) {
    h72(b, { sk: 1, big: 1 });
    for (const s of [-1, 1]) {
      for (const [y0, y1] of [[.72, 1.05], [1.07, 1.4]]) skirt(b, s, 1.73, y0, y1, -1.15, 2.68, 5, 'p', .075, .015); for (let i = 0; i < 9; i++) { const z = 2.4 - i * .43; chunk(b, [[s * 1.74, .72, z + .215], [s * 1.74, .72, z - .215], [s * 1.74, .55, z + .12], [s * 1.74, .55, z - .12], [s * 1.77, .72, z + .215], [s * 1.77, .72, z - .215], [s * 1.77, .55, z + .12], [s * 1.77, .55, z - .12]], 'k', .004); }
      skirt(b, s, 1.72, .72, 1.38, -3.15, -1.18, 3, PDD, .03, .01); slats(b, [[s * 1.87, -1.2], [s * 1.87, -2.2], [s * 1.87, -3.3]], .68, 1.38, 7);
    }
    /* snorkel pipe on the right fender, auxiliary power unit on the left rear corner, slat frame over the exhaust side */
    pipe(b, -1.72, 1.52, -1.35, 2.05, .125, 'p'); for (const z of [-.9, .3, 1.6]) b.box(.3, .3, .05, -1.72, 1.5, z, 'd', { bevel: 0 });
    bx(b, 1.15, .66, .5, 1.08, 1.06, -3.6, 'p', .035); for (const s of [-.3, .3]) b.box(.2, .2, .03, 1.08 + s, 1.12, -3.86, PD, { bevel: 0 }); slats(b, [[-1.7, -3.8], [-.65, -3.8], [.42, -3.8]], .72, 1.4, 7); for (const x of [-1.7, .42]) rod(b, [x, 1.36, -3.3], [x, 1.36, -3.8]);
    const Y = 1.4, T = .15; b.part('turret', [0, Y, T]); b.lathe([[1.1, 0], [1.1, .1]], 0, Y - .02, T, 'k', { axis: 'y', seg: 24 });
    /* the plate shell: roof, long sloping front, thin upright edge; below it the walls run back in under the overhang */
    const e = [[.34, 1.42], [1.4, .62], [1.5, .2], [1.46, -1.55]], u = [[.34, .62], [1.02, .1], [1.14, -.2], [1.14, -1.55]];
    blk(b, [...e.map(([x, z]) => [x, Y + .4, z]), ...e.map(([x, z], i) => [x, Y + (i ? .54 : .46), z - (i ? 0 : .06)]), ...u.map(([x, z]) => [x, Y + .8, z])], 'p', .03);
    blk(b, [[.34, Y + .06, .95], [.98, Y + .06, .3], [1.05, Y + .06, -1.5], ...e.map(([x, z]) => [x * .97, Y + .4, z * .97])], PDD, .02);
    for (const s of [-1, 1]) {
      const F = [[s * .36, Y + .47, 1.34], [s * 1.38, Y + .55, .6], [s * 1.02, Y + .81, .1], [s * .36, Y + .81, .6]]; for (const [a, c] of [[.02, .32], [.35, .65], [.68, .98]]) { const q = onq(F, a, c, .04, .95); chunk(b, [...q.map(p => [p[0], p[1] - .02, p[2]]), ...q.map(p => [p[0], p[1] + .035, p[2] + .02])], 'p', .012); }
      tiles(b, [[s * 1.47, Y + .4, .18], [s * 1.54, Y + .41, .18], [s * 1.52, Y + .56, .18], [s * 1.18, Y + .82, .16], [s * 1.14, Y + .78, .16]], [[s * 1.43, Y + .4, -1.5], [s * 1.5, Y + .41, -1.5], [s * 1.48, Y + .56, -1.5], [s * 1.18, Y + .82, -1.5], [s * 1.14, Y + .78, -1.5]], 4, 'p', .015);
      net(b, [[s * .36, Y + .4, 1.4], [s * 1.38, Y + .4, .62], [s * 1.48, Y + .4, .18], [s * 1.46, Y + .4, -1.5]], .3); bank(b, s * 1.0, Y + .82, T - .28, 2, 3, s, { out: .7, up: .5, l: .28 });
    }
    /* bustle: a flat box as wide as the turret back, caged and netted */
    blk(b, [[1.22, Y + .18, -1.5], [1.22, Y + .18, -2.5], [1.22, Y + .72, -1.5], [1.22, Y + .72, -2.5]], PD, .04); flash(b, 2.1, .84, 0, Y + .72, -2.0); const c = [[-1.62, -1.15], [-1.62, -2.72], [0, -2.72], [1.62, -2.72], [1.62, -1.15]]; slats(b, c, Y + .4, Y + .8, 5); net(b, [[-1.62, Y + .4, -1.6], [-1.62, Y + .4, -2.72], [1.62, Y + .4, -2.72], [1.62, Y + .4, -1.6]], .28); for (const s of [-1, 1]) for (const z of [-1.7, -2.5]) rod(b, [s * 1.2, Y + .6, z], [s * 1.62, Y + .6, z]);
    /* roof: commander's drum with the remote gun on the right, gunner's sight and hatch on the left, wind mast */
    b.lathe([[.4, 0], [.4, .1], [.33, .14], [.33, .24], [.29, .26], [.29, .72], [.25, .78], [.001, .78]], -.52, Y + .8, T - .42, 'p', { axis: 'y', seg: 18, crease: .5 }); for (let i = 0; i < 6; i++) { const a = -1.3 + i * .52; b.box(.15, .09, .04, -.52 + Math.sin(a) * .39, Y + .87, T - .42 + Math.cos(a) * .39, 'g', { ry: a, bevel: 0 }); }
    b.box(.22, .26, .05, -.52, Y + 1.42, T - .13, 'k', { bevel: 0 }); b.box(.17, .2, .06, -.52, Y + 1.42, T - .125, LENS, { bevel: 0 }); bx(b, .2, .3, .62, -.1, Y + 1.46, T - .4, 'p', .03); bx(b, .3, .1, .2, -.3, Y + 1.5, T - .42, 'p', .02); b.lathe([[.045, 0], [.045, .3], [.028, .34], [.028, .98], [.05, 1.0], [.05, 1.12], [.02, 1.12]], -.1, Y + 1.5, T - .1, IRON, { seg: 8, crease: .5 });
    lid(b, .52, Y + .8, T - .5, .27); eye(b, .56, Y + .96, T + .02, .56, .3, .56, { gl: LENS }); b.cyl(.07, .3, .05, Y + .95, T - .85, 'd', { seg: 8 }); b.cyl(.045, .34, .05, Y + 1.25, T - .85, 'd', { seg: 6 }); whip(b, -.95, Y + .74, -2.36, 1.7); whip(b, .95, Y + .74, -2.36, 1.7);
    cannon(b, .088, 5.1, Y + .36, 1.0, { m: [.5, .44, .5], sl: [[.16, .44], [.6, .78], [.8, .96]], ev: [.46, .59], col: RG, mc: PD }); bx(b, .14, .1, .16, 0, Y + .5, 6.0, 'd', .02); b.meta.mh = 3.1; grow(b, K);
  },
});
