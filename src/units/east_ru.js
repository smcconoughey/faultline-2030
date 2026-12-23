/* Russian ground vehicles, drawn in real metres from photographs and published sizes; each is scaled once, as a whole, by the
   last line of its function. Tank's right is -X: commander there, gunner on the left. */
import { HP, PI } from '../util.js';
import { CANVAS } from './common.js';
import { TANK, IFV, SPG } from './armor.js';
import { DOZER, blade, PD, PDD, IRON, LENS, LAMP, AMBER, S2, side, flash, flat, chunk, blk, bx, pipe, trk, lid, cup, eye, deck, vent, beam, tail, hook, whip, cable, bin, barrel2, kord, cannon, tiles, skirt, onq, tub, grow, slats, rod, net, bank, smk, mouth, raise, pane, auto, basket } from './east_kit.js';

const RG = flat(0x5d6a4f, .5, .3), LOG = [0x5b4a34, 0, 0, 0, 0, .95];
/* game units per metre, shared with every other army: fighting vehicles, then lorries and truck launchers */
const K = .79, KL = .7;

/* T-72 and T-90 hull: 6.86 m long, six 750 mm wheels, wide fenders, shallow glacis, driver in the middle */
export function h72(b, o = {}) {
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
Object.assign(SPG, {
  /* TOS-1A: 24 tubes of 220 mm in one long armoured box, three rows of eight, hung from rocking arms at its back on a low turntable; T-72 hull */
  tos1b(b) {
    h72(b); S2(s => { skirt(b, s, 1.72, .8, 1.3, -3.1, 2.75, 5, 'p', .04, .015); bx(b, .5, .3, .5, s * 1.0, 1.14, -3.5, PD, .03); chunk(b, [[s * .55, .55, -3.45], [s * 1.35, .55, -3.45], [s * .6, 1.05, -3.7], [s * 1.3, 1.05, -3.7], [s * .55, .55, -3.55], [s * 1.35, .55, -3.55], [s * .6, 1.05, -3.8], [s * 1.3, 1.05, -3.8]], PD, .02); });
    const T = -.1; b.part('turret', [0, 1.4, T]); b.lathe([[1.28, 0], [1.28, .1], [1.16, .2], [.9, .34], [.001, .36]], 0, 1.39, T, 'p', { axis: 'y', seg: 28, crease: .5 }); blk(b, [[.7, 1.6, .7], [.7, 1.6, -2.1], [.55, 1.95, .3], [.62, 1.95, -2.1]], PD, .04);
    /* aiming station on the left with its sight, commander's periscope on the right */
    bx(b, .42, .36, .5, 1.0, 1.72, .72, 'p', .04); b.box(.24, .2, .03, 1.0, 1.76, .98, 'k', { bevel: 0 }); b.box(.18, .14, .04, 1.0, 1.76, .982, LENS, { bevel: 0 }); lid(b, -.7, 1.72, .3, .26); eye(b, -.7, 1.86, .72, .22, .18, .22, { gl: LENS }); whip(b, 1.0, 1.6, -.9, 1.6);
    S2(s => chunk(b, [[.74, 1.62, -1.2], [.74, 1.62, -2.5], [.74, 1.95, -2.62], [.74, 2.3, -2.5], [.74, 2.3, -1.75], [.92, 1.62, -1.2], [.92, 1.62, -2.5], [.92, 1.95, -2.62], [.92, 2.3, -2.5], [.92, 2.3, -1.75]].map(p => [s * p[0], p[1], p[2]]), 'p', .03));
    const Y = 2.1, muz = raise(b, .12, Y, -2.3, () => {
      b.part('barrel', [0, Y, -2.3], 'turret'); const W = 1.0, y0 = 1.95, y1 = 2.89, z0 = -2.42, z1 = 1.28;
      /* case: roof and side plates round the tubes, lower corners cut back, open at the muzzle end */
      bx(b, 2 * W, .06, z1 - z0, 0, y1, (z0 + z1) / 2, 'p', .02); S2(s => { bx(b, .06, y1 - y0 - .14, z1 - z0, s * (W - .02), (y0 + y1) / 2 + .08, (z0 + z1) / 2, 'p', .02); chunk(b, [[W - .05, y0 + .16, z0], [W, y0 + .16, z0], [W - .22, y0, z0], [W - .22, y0 + .05, z0], [W - .05, y0 + .16, z1], [W, y0 + .16, z1], [W - .22, y0, z1], [W - .22, y0 + .05, z1]].map(p => [s * p[0], p[1], p[2]]), 'p', .012);
        for (const z of [-2.0, -1.2, -.3, .6]) b.box(.03, y1 - y0 - .2, .07, s * (W + .02), (y0 + y1) / 2 + .08, z, PD, { bevel: 0 }); b.box(.03, .05, 3.4, s * (W + .02), y1 - .14, (z0 + z1) / 2, PD, { bevel: 0 }); }); bx(b, 1.6, .06, z1 - z0, 0, y0 + .02, (z0 + z1) / 2, PD, .015); bx(b, 1.86, .8, .06, 0, 2.43, z0 + .04, PD, .02);
      for (const z of [-1.9, -.6, .7]) b.box(2 * W + .02, .04, .09, 0, y1 + .04, z, PD, { bevel: 0 }); flash(b, 1.7, 1.0, 0, y1 + .03, .05);
      b.box(1.9, .84, .04, 0, 2.43, z1 - .24, 'k', { bevel: 0 }); for (let j = 0; j < 3; j++) for (let i = 0; i < 8; i++) { const x = -.836 + i * .239, y = 2.145 + j * .275; b.lathe([[.112, z1 - .2], [.119, z1 - .02], [.119, z1 + .02], [.1, z1 + .02], [.095, z1 - .2]], x, y, 0, PD, { seg: 12, crease: .5 }); b.cyl(.098, .02, x, y, z1 - .12, 'k', { rx: HP, seg: 10 }); b.cyl(.09, .03, x, y, z0 - .0, 'k', { rx: HP, seg: 8 }); }
    });
    S2(s => rod(b, [s * .45, 1.75, .2], [s * .45, 2.05, -.3], .12, .12, 's')); b.meta.muzzle = muz([0, 2.42, 1.4]); b.meta.elev = .25; b.meta.recoil = 0; b.meta.mh = 3.4; grow(b, K);
  },
  /* 2S19 Msta-S from its factory outline: hull 7.15 m, tall slab turret 4 m long with a steep face, loading ramp folded up over the back,
     long 152 mm gun with a mid-length evacuator */
  msta19s(b) {
    trk(b, 2.8, 6.7, 1.0, 6, .56, { r: .36, sk: 1, zs: [2.3, 1.34, .4, -.55, -1.28, -2.05] });
    const g = tub(b, { w: 1.69, wi: 1.02, y0: .46, y1: 1.4, fy: 1.14, zb: -3.4, zg: 1.95, zn: 3.45, yn: .84, zf: 2.8 }); g.put(b, 1.86, .06, .05, 0, 1.05, .04, 'd', .01); lid(b, 0, 1.4, 1.72, .26); b.box(.36, .08, .06, 0, 1.45, 2.05, 'g', { bevel: 0 });
    S2(s => { skirt(b, s, 1.7, .8, 1.3, -3.2, 2.8, 6, 'p', .04, .015); chunk(b, [1.06, 1.71].flatMap(x => [[s * x, 1.385, 2.7], [s * x, 1.1, 2.7], [s * x, 1.3, 3.1], [s * x, .98, 3.55], [s * x, .84, 3.55], [s * x, .9, 3.2]]), 'p', .02); beam(b, s * 1.1, 1.26, 2.95, .1); hook(b, s * .7, .76, 3.5); tail(b, s * 1.45, 1.2, -3.5); for (const [z, d] of [[2.2, .8], [-2.95, .8]]) bx(b, .58, .07, d, s * 1.37, 1.42, z, 'p', .02); });
    deck(b, 1.9, .7, 0, 1.41, -3.0, 6); rod(b, [-.5, 1.3, 2.3], [0, 1.95, 2.62], .09, .09, PD); rod(b, [.5, 1.3, 2.3], [0, 1.95, 2.62], .09, .09, PD);
    const T = -.5; b.part('turret', [0, 1.4, T]); b.lathe([[1.2, 0], [1.2, .1]], 0, 1.38, T, 'k', { axis: 'y', seg: 24 });
    /* turret shell: lower band upright, upper sides leaning in, face steep and narrowing to the gun */
    blk(b, [[.95, 1.48, 1.5], [1.38, 1.48, .95], [1.38, 1.48, -2.35], [1.2, 1.48, -2.55], [.92, 1.95, 1.42], [1.38, 1.85, .82], [1.38, 1.85, -2.4], [.8, 2.62, 1.12], [.8, 2.86, .8], [1.0, 2.86, .4], [1.0, 2.86, -2.3], [1.2, 1.9, -2.6]], 'p', .05);
    S2(s => {
      const Q = [[s * 1.38, 1.85, .82], [s * 1.38, 1.85, -2.4], [s * 1.0, 2.86, -2.3], [s * 1.0, 2.86, .4]]; for (const [a, c] of [[.18, .4], [.62, .86]]) { pane(b, onq(Q, a, c, -.28, .52), .02, PD, [s, .3, 0]); } for (let i = 0; i < 6; i++) pane(b, onq(Q, .1 + i * .045, .13 + i * .045, .72, .8), .02, 'k', [s, .4, 0]);
      for (let i = 0; i < 3; i++) { bx(b, .16, .13, .34, s * (1.22 - i * .05), 2.02 + i * .2, 1.0 - i * .05, 'k', .015, { ry: s * .55 }); } b.box(.06, .06, 1.2, s * 1.41, 1.58, -.7, 'd', { bevel: 0 }); bx(b, .1, .42, .5, s * 1.4, 1.95, -2.0, PD, .02); });
    /* loading ramp: long trough standing on the back plate and leaning over it */
    bx(b, .95, .9, .34, 0, 2.05, -2.7, PD, .04); S2(s => { rod(b, [s * .3, 2.36, -3.45], [s * .3, 3.36, -1.75], .13, .07, 'p'); rod(b, [s * .3, 1.75, -2.75], [s * .3, 2.36, -3.4], .1, .07, PD); rod(b, [s * .3, 2.86, -2.2], [s * .3, 2.98, -2.4], .1, .06, PD); }); b.box(.56, .05, 1.92, 0, 2.84, -2.62, 'd', { rx: -.53, bevel: 0 }); for (let i = 0; i < 5; i++) b.cyl(.04, .6, 0, 2.46 + i * .21, -3.26 + i * .36, 's', { rz: HP, seg: 6 });
    flash(b, 1.7, .9, 0, 2.86, -1.5); cup(b, -.5, 2.84, -.2, .38, .2); kord(b, -.5, 3.36, .05, 1.35, { box: PD }); lid(b, .5, 2.86, -.35, .28); bx(b, .42, .32, .62, .5, 3.0, .32, 'p', .04); b.box(.26, .2, .04, .5, 3.02, .64, LENS, { bevel: 0 }); b.box(.5, .05, .5, 0, 2.89, -.75, 'd', { bevel: 0 }); whip(b, .85, 2.86, -2.1, 1.9);
    const muz = raise(b, .09, 2.2, 1.0, () => { cannon(b, .105, 7.05, 2.2, 1.0, { m: [.62, .72, .62], br: 1, ev: [.42, .56], col: RG, mc: PD, rc: .6 }); for (const x of [-.2, .2]) b.lathe([[.09, .3], [.09, 1.5], [.06, 1.56], [.001, 1.57]], x, 2.42, 1.0, PD, { seg: 10, crease: .5 }); }); b.meta.muzzle = muz([0, 2.2, 8.05]); b.meta.elev = .26; b.meta.mh = 3.5; grow(b, K);
  },
});
Object.assign(IFV, {
  /* BMP-3 from its three-view: 7.14 x 3.2 m, engine under the right rear deck, long flat bow with three hatches, wide ribbed fender
     floats, low round turret with the 100 mm gun, the 30 mm beside it and a bridge joining them near the muzzle */
  bmp3a(b) {
    trk(b, 2.6, 6.5, 1.15, 6, .4, { r: .3, zs: [1.8, .99, .02, -.8, -1.52, -2.42] });
    blk(b, [[1.0, .47, 2.35], [1.0, .47, -3.1], [1.05, .75, -3.5], [1.05, 1.2, 3.1], [1.05, 1.2, -3.5]], PD, .04);
    blk(b, [[1.36, 1.18, 2.7], [1.36, 1.18, -3.5], [1.32, 1.8, -3.5], [1.32, 1.8, -.9], [1.32, 1.76, 1.7], [1.2, 1.5, 3.3]], 'p', .04); chunk(b, [1.28, -1.28].flatMap(x => [[x, 1.06, 3.0], [x, 1.52, 3.5], [x, 1.58, 3.46], [x, 1.18, 2.7], [x, 1.6, 2.7]]), 'p', .03);
    /* trim vane on the bow, bow lamps, three crew hatches with periscopes, two bow machine guns */
    chunk(b, [1.24, -1.24].flatMap(x => [[x, 1.56, 3.53], [x, 1.7, 2.3], [x, 1.62, 3.55], [x, 1.76, 2.32]]), PD, .015); for (const x of [-.8, 0, .8]) b.box(.03, .03, 1.1, x, 1.7, 2.95, 'd', { rx: .11, bevel: 0 });
    for (const [x, z] of [[0, 1.62], [-.82, 1.5], [.82, 1.5]]) { lid(b, x, 1.75, z, .25); for (const k of [-.18, 0, .18]) b.box(.13, .08, .06, x + k, 1.78, z + .36, 'g', { ry: k * 1.5, bevel: 0 }); }
    S2(s => {
      b.lathe([[.06, 0], [.05, .06], [.018, .1], [.018, .42]], s * 1.16, 1.58, 2.7, IRON, { seg: 7 }); beam(b, s * .98, 1.74, 2.95, .09); hook(b, s * .7, 1.0, 3.12);
      /* fender float: ribbed, bulging, swept down at the front */
      chunk(b, [[1.3, 1.04, -3.45], [1.3, 1.04, 2.5], [1.56, 1.08, -3.45], [1.56, 1.08, 2.45], [1.6, 1.2, -3.45], [1.6, 1.2, 2.45], [1.36, 1.34, -3.45], [1.36, 1.34, 2.5]].map(p => [s * p[0], p[1], p[2]]), 'p', .03); chunk(b, [[1.3, 1.04, 2.5], [1.56, 1.08, 2.45], [1.6, 1.2, 2.45], [1.36, 1.34, 2.5], [1.3, .7, 3.15], [1.55, .7, 3.1], [1.55, .82, 3.2], [1.34, .9, 3.25]].map(p => [s * p[0], p[1], p[2]]), 'p', .025); for (let i = 0; i < 22; i++) b.box(.03, .16, .05, s * 1.585, 1.14, 2.3 - i * .26, PDD, { bevel: 0 });
      for (const z of [.9, -.9]) { b.box(.03, .16, .24, s * 1.36, 1.58, z, PDD, { bevel: 0 }); b.box(.04, .08, .12, s * 1.365, 1.6, z, 'g', { bevel: 0 }); } tail(b, s * 1.18, 1.5, -3.54); b.cyl(.24, .16, s * .72, .92, -3.54, 'd', { rx: HP, seg: 12 }); b.cyl(.18, .17, s * .72, .92, -3.55, 'k', { rx: HP, seg: 10 }); b.box(.7, .74, .03, s * .4, 1.36, -3.52, PD, { bevel: 0 }); });
    bx(b, .1, .26, 1.4, -1.36, 1.52, -2.7, 'd', .02); vent(b, -1.4, 1.52, -2.7, .2, 1.3, -1, 3); deck(b, .92, 1.42, -.78, 1.81, -2.7, 9); lid(b, -.95, 1.8, -1.7, .2); for (const z of [-2.0, -2.0 - .55]) lid(b, .62, 1.8, z, .24); b.box(.9, .05, .95, .55, 1.82, -3.0, PD, { bevel: 0 }); flash(b, .84, .86, .55, 1.835, -3.0); bin(b, .3, .2, 1.3, 1.1, 1.88, -.9, 1, PD);
    const T = .28; b.part('turret', [0, 1.78, T]); b.lathe([[1.08, 0], [1.1, .05], [1.04, .1], [.82, .42], [.74, .47], [.001, .5]], 0, 1.77, T, 'p', { axis: 'y', seg: 30, crease: .5 });
    S2(s => { chunk(b, [[.28, 1.84, T + 1.06], [.28, 2.14, T + .8], [.28, 2.2, T + .66], [.95, 1.84, T + .62], [.8, 2.14, T + .42], [.75, 2.2, T + .32]].flatMap(p => [[s * p[0], p[1], p[2]], [s * p[0] * .9, p[1], p[2] - .1]]), 'p', .02); smk(b, s * .98, 2.04, T - .05, 3, s, { dz: -.13, r: .05 }); });
    cup(b, -.4, 2.24, T - .2, .33, .14); b.cyl(.14, .12, -.4, 2.62, T + .05, 'd', { rx: HP, seg: 12 }); b.cyl(.12, .02, -.4, 2.62, T + .115, LAMP, { rx: HP, seg: 12 }); lid(b, .42, 2.24, T - .15, .25); eye(b, .5, 2.4, T + .34, .32, .26, .42, { gl: LENS }); bx(b, .5, .16, .34, 0, 2.2, T - .74, PD, .03); pipe(b, 1.12, 2.02, T - 1.7, T + .1, .1, PD); whip(b, .1, 2.24, T - .68, 1.7);
    b.part('barrel', [0, 2.1, T + .62], 'turret'); blk(b, [[.34, 1.92, T + .55], [.34, 2.26, T + .55], [.22, 1.98, T + 1.12], [.22, 2.22, T + 1.12]], PD, .03);
    b.lathe([[.11, 0], [.11, .45], [.078, .5], [.078, 2.36], [.088, 2.37], [.088, 2.5], [.055, 2.51], [.05, 2.4]], .04, 2.1, T + .9, RG, { seg: 14, crease: .5 }); auto(b, -.16, 2.1, T + .95, 2.35, .03, IRON); b.box(.3, .12, .1, -.05, 2.1, T + 2.75, 'd', { bevel: 0 }); auto(b, .2, 2.08, T + .95, .5, .018);
    b.meta.muzzle = [.04, 2.1, T + 3.41]; b.meta.muzzle2 = [-.16, 2.1, T + 3.3]; b.meta.recoil = .12; b.meta.mh = 2.8; grow(b, K);
  },
});
Object.assign(DOZER, {
  /* IMR-3 on the T-72 hull: blade down in front, operator's turret in the middle with the telescopic boom folded back over the engine deck
     onto its trestle, ring grab hanging behind the tail */
  imr3b(b) {
    h72(b); S2(s => { skirt(b, s, 1.72, .74, 1.24, -2.95, 2.72, 6, PD, .035, .01); rod(b, [s * .8, .8, 3.1], [s * .8, .5, 4.45], .24, .28, 'p'); b.cyl(.18, .34, s * .8, .82, 3.15, 'd', { rz: HP, seg: 12 }); rod(b, [s * .5, 1.4, 2.6], [s * .5, 1.0, 4.4], .13, .13, 's'); chunk(b, side(s, [[.34, 1.38, 2.2], [.66, 1.38, 2.2], [.34, 1.62, 2.5], [.66, 1.62, 2.5], [.34, 1.1, 2.95], [.66, 1.1, 2.95], [.34, 1.35, 2.85], [.66, 1.35, 2.85]]), PD, .02); });
    blade(b, 4.72, 1.78, 1.15, { dz: .34 }); blk(b, [[.34, .5, 4.6], [.34, 1.24, 4.6], [.3, .5, 4.1], [.3, 1.0, 4.1]], 'p', .03); bx(b, 1.5, .34, .62, 0, 1.6, -2.95, PD, .03); flash(b, 1.36, .48, 0, 1.77, -2.95);
    b.part('turret', [0, 1.42, .1]); b.lathe([[1.0, 0], [1.0, .12], [.9, .18], [.001, .18]], 0, 1.41, .1, 'd', { axis: 'y', seg: 26, crease: .5 }); chunk(b, [[-.72, 1.58, .85], [.4, 1.58, .85], [-.72, 1.58, -.55], [.4, 1.58, -.55], [-.68, 2.2, .85], [.36, 2.2, .85], [-.6, 2.72, .62], [.3, 2.72, .62], [-.6, 2.72, -.5], [.3, 2.72, -.5]], 'p', .05);
    { const Q = [[-.68, 2.2, .85], [.36, 2.2, .85], [.3, 2.72, .62], [-.6, 2.72, .62]]; pane(b, onq(Q, .08, .92, .12, .86), .03, 'g', [0, .4, 1]); } pane(b, [[-.7, 2.2, .7], [-.7, 2.2, .1], [-.62, 2.62, .1], [-.62, 2.62, .56]], .02, 'g', [-1, .2, 0]); pane(b, [[.38, 2.2, .7], [.38, 2.2, .1], [.32, 2.62, .1], [.32, 2.62, .56]], .02, 'g', [1, .2, 0]); lid(b, -.32, 2.72, -.1, .26); flash(b, .82, .3, -.15, 2.72, .4); for (const y of [2.98]) b.tube([[-.56, y, .5], [.26, y, .5], [.26, y, -.4], [-.56, y, -.4], [-.56, y, .5]], .018, 'd', { seg: 5, tension: .05 }); for (const [x, z] of [[-.56, .5], [.26, .5], [.26, -.4], [-.56, -.4]]) b.box(.03, .28, .03, x, 2.85, z, 'd', { bevel: 0 });
    beam(b, -.5, 1.85, .92, .09); beam(b, .2, 1.85, .92, .09); chunk(b, [[.46, 1.58, .35], [.9, 1.58, .35], [.46, 1.58, -.75], [.9, 1.58, -.75], [.46, 2.9, -.05], [.9, 2.9, -.05], [.46, 2.9, -.65], [.9, 2.9, -.65]], PD, .04);
    /* boom: pivot block, box section with its cover plates, thinner inner section, head */
    raise(b, -.05, 3.0, -.35, () => { const x = .3; b.cyl(.22, .95, x, 3.0, -.35, 'd', { rz: HP, seg: 14 }); bx(b, .58, .62, 1.5, x, 3.06, -.85, 'p', .04); chunk(b, [-.32, .32].flatMap(k => [[x + k, 2.72, -1.5], [x + k, 3.44, -1.5], [x + k, 2.72, -3.3], [x + k, 3.3, -3.3], [x + k * .8, 3.5, -1.7], [x + k * .8, 3.4, -3.1]]), 'p', .025); for (const z of [-1.55, -2.4, -3.25]) b.box(.68, .72, .07, x, 3.06, z, PD, { bevel: 0 }); bx(b, .42, .46, .7, x, 3.02, -3.6, PDD, .02); bx(b, .52, .54, .34, x, 3.02, -3.98, 'p', .03); rod(b, [x, 2.66, -.2], [x, 2.66, -1.7], .14, .14, 's'); });
    /* grab: two curved jaws under the wrist */
    b.cyl(.16, .5, .3, 2.62, -4.0, 'd', { seg: 12 }); b.box(.3, .22, .34, .3, 2.36, -4.0, PD); S2(s => { const jaw = Array.from({ length: 7 }, (_, i) => { const a = .15 + i * .44; return [.3 + s * Math.sin(a) * .42, 1.9 + Math.cos(a) * .46, -4.0]; }); for (const z of [-.14, .14]) b.tube(jaw.map(p => [p[0], p[1], p[2] + z]), .06, IRON, { seg: 6, n: 16 }); for (let i = 1; i < 6; i += 2) b.box(.06, .06, .3, ...jaw[i], IRON, { bevel: 0 }); rod(b, [.3 + s * .12, 2.42, -4.0], [.3 + s * .4, 2.02, -4.0], .07, .07, 's'); });
    /* trestle on the engine deck stays with the hull */
    b.part('body'); S2(s => { for (const z of [-2.2, -2.62]) rod(b, [.3 + s * .5, 1.42, z], [.3 + s * .3, 2.62, -2.41], .07, .07, 'd'); }); b.box(.8, .08, .3, .3, 2.62, -2.41, 'd'); whip(b, -1.2, 1.42, -1.6, 1.9); b.meta.mh = 3.7; grow(b, K);
  },
});
