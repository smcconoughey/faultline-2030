import { HP } from '../util.js';
import { TANK } from '../units/armor.js';
import '../units/east_cn.js';
import { TAU, PD, PDD, IRON, LENS, S2, flat, blk, bx, chunk, rod, pane, tire, lid, cup, eye, whip, grow, smk, mouth } from '../units/east_kit.js';

/* real guns for the base defences: the turrets of the T-55 and the Type 96B, and the 130 mm M-46 field gun */

/* draws `make` on its own, k units a metre, and carries the listed parts over, moved by d */
export function carry(b, make, k, d, only = ['turret', 'barrel']) {
  const q = new b.constructor(b.dark, 1), mv = p => p.map((v, i) => v + d[i]); make(q); if (k !== 1) grow(q, k);
  for (const n of only) { const i = q.info[n]; b.part(n, mv(i.pivot), i.parent); for (const g of q.parts.get(n)) { if (n === 'body') g.translate(...d); b.parts.get(n).push(g); } }
  if (q.meta.muzzle) b.meta.muzzle = mv(q.meta.muzzle); b.meta.recoil = q.meta.recoil ?? .3; b.part('body');
}

/* T-54/55 turret, ring at y = 0: egg-shaped cast dome 2.5 m wide and 0.78 m high, 100 mm D-10T2S reaching 5.6 m forward */
export function t55(b) {
  b.part('turret', [0, 0, 0]); const n = 32, R = [[0, 1], [.1, .985], [.26, .94], [.42, .86], [.56, .74], [.66, .6], [.73, .44], [.77, .25], [.785, .02]], ring = (k, o = 1) => Array.from({ length: n }, (_, i) => { const a = i / n * TAU, c = Math.cos(a), q = Math.sin(a); return [q * 1.25 * k * o * (c > 0 ? 1 - .16 * c * c : 1), c * (c > 0 ? 1.44 : 1.28) * k * o]; });
  b.loft(R.map(([at, k]) => ({ at, pts: ring(k) })), 0, .06, 0, 'p', { axis: 'y', crease: 1.2, rough: .72 }); b.lathe([[.98, 0], [1.03, .08], [.8, .08], [.8, 0]], 0, -.01, 0, 'd', { axis: 'y', seg: 26 });
  /* roof plate in the owner's colour, commander's cupola on the left, loader's hatch on the right */
  b.loft([[.655, .605], [.735, .445], [.78, .25], [.795, .02]].map(([at, k]) => ({ at, pts: ring(k) })), 0, .068, 0, 't', { axis: 'y', crease: 1.2, rough: .6 });
  b.lathe([[.4, -.02], [.4, .05], [.34, .06], [.34, .1], [.3, .115], [.001, .13]], .42, .74, -.38, 'p', { axis: 'y', seg: 24, crease: .5 }); b.lathe([[.37, .052], [.41, .052], [.41, .075], [.37, .075]], .42, .74, -.38, 'd', { axis: 'y', seg: 24 }); for (let i = 0; i < 3; i++) { const a = (i - 1) * .5; b.box(.13, .05, .05, .42 + Math.sin(a) * .31, .855, -.38 + Math.cos(a) * .31, 'g', { ry: a, bevel: 0 }); } b.lathe([[.3, 0], [.3, .07], [.26, .1], [.001, .1]], -.42, .78, -.36, 'p', { axis: 'y', seg: 20, crease: .6 }); b.lathe([[.31, -.02], [.35, -.02], [.35, .05], [.31, .05]], -.42, .78, -.36, 'd', { axis: 'y', seg: 20 });
  b.box(.12, .1, .14, .3, .84, .16, 'd'); b.box(.16, .14, .16, .5, .74, .42, 'p', { bevel: .02 }); b.box(.12, .08, .02, .5, .76, .505, 'g', { bevel: 0 });
  /* searchlight right of the gun, short grab handles round the casting */
  b.lathe([[.001, -.12], [.1, -.12], [.17, -.02], [.17, .1], [.15, .11]], -.52, .72, 1.06, 'd', { seg: 18 }); b.cyl(.15, .02, -.52, .72, 1.16, LENS, { rx: HP, seg: 18 }); b.box(.06, .2, .1, -.52, .56, .96, 'd'); S2(s => { for (const [x, y, z, a] of [[1.13, .5, -.1, 0], [1.26, .2, .02, 0], [.7, .66, -.62, .75]]) b.at(s * x, y, z, s * a, () => { b.box(.03, .03, .42, s * .05, 0, 0, 'd', { bevel: 0 }); for (const q of [-.2, .2]) b.box(.09, .03, .03, s * .01, 0, q, 'd', { bevel: 0 }); }); });
  /* gun: canvas-free mantlet slot, slim tube, bore evacuator at the muzzle */
  b.part('barrel', [0, .38, 1.1], 'turret'); blk(b, [[.3, .2, .96], [.3, .62, .9], [.17, .24, 1.6], [.17, .54, 1.58]], 'p', .05); b.lathe([[.001, 0], [.15, 0], [.15, .22], [.125, .26], [.086, 3.2], [.088, 3.22], [.115, 3.24], [.115, 3.94], [.088, 3.97], [.09, 4.04], [.052, 4.04], [.052, 3.9]], 0, .38, 1.56, 'p', { seg: 18, crease: .5 }); b.cyl(.052, .02, 0, .38, 5.5, 'k', { rx: HP, seg: 12 }); b.cyl(.03, .04, -.3, .46, 1.2, 'k', { rx: HP, seg: 8 });
  b.meta.muzzle = [0, .38, 5.62]; b.meta.recoil = .35;
}

export const t96 = b => TANK.ztz96b(b);

/* M-46 in action, solved from three museum photos: axle at z = 0, trunnions 1.55 m up and 0.7 m behind it, 7.6 m barrel with its brake, 10.8 m from muzzle to spades. The carriage stays put, shield and barrel turn */
export function m46(b) {
  const TIN = flat(0x4a4d42, .6, .4), E = .22, W = .58, TY = 1.55, TZ = -.7;
  S2(s => {
    tire(b, s * 1.0, W, 0, W, .33, s, PD); b.cyl(.09, .5, s * .68, W, 0, IRON, { rz: HP, seg: 8 }); bx(b, .3, .22, .5, s * .52, .62, -.1, PD, .03);
    /* split trails: box girders tapering to the spade, tools and a small trail wheel on top */
    const A = .5, sn = Math.sin(A), cs = Math.cos(A), at = (d, y, o = 0) => [s * (.42 + d * sn + o * cs), y, -.55 - d * cs + o * sn]; chunk(b, [-.13, .13].flatMap(o => [at(0, .52, o), at(0, .92, o), at(2.4, .5, o), at(2.4, .8, o), at(4.6, .3, o * .9), at(4.6, .52, o * .9)]), 'p', .03); b.cyl(.1, .52, s * .42, .72, -.55, 'd', { seg: 12 });
    for (const [d, y] of [[.9, .88], [2.2, .83], [3.3, .69], [4.0, .6]]) { const p = at(d, y); b.box(.3, .04, .1, ...p, 'd', { ry: -s * A, bevel: 0 }); } rod(b, at(1.0, .92), at(3.2, .74), .05, .05, 'd'); chunk(b, [-.36, .36].flatMap(o => [at(4.3, .5, o), at(4.7, .48, o), at(4.6, .02, o), at(4.9, .02, o)]), 'd', .02); rod(b, at(4.6, .42), at(5.0, .4), .09, .09, 'd');
    const w = at(3.8, .78), o = { rz: HP, ry: -s * A }; b.cyl(.24, .12, ...w, 'k', { ...o, seg: 14 }); b.cyl(.11, .13, ...w, PD, { ...o, seg: 10 });
  });
  bx(b, .9, .4, 1.0, 0, .72, -.3, 'p', .05); bx(b, .6, .3, .5, 0, .62, .32, PD, .04); S2(s => { rod(b, [s * .3, .66, .4], [s * .62, .6, .1], .07, .07, 'd'); b.cyl(.05, .34, s * .2, .5, .5, 's', { rx: .5, seg: 6 }); });

  /* upper carriage: pivot, side frames, balance columns, raked shield */
  b.part('turret', [0, .92, -.3]); b.lathe([[.001, 0], [.42, 0], [.42, .1], [.34, .14], [.001, .14]], 0, .9, -.3, 'd', { axis: 'y', seg: 18 }); b.box(.5, .12, .8, 0, 1.04, .05, PD); S2(s => b.cyl(.06, .42, s * .22, 1.2, .4, 'd', { seg: 10 })); b.cyl(.1, .42, 0, 1.2, .46, 'p', { seg: 10 });
  S2(s => {
    b.ext([[.25, .98], [-.9, .98], [-1.1, 1.2], [-.95, 1.66], [-.5, 1.7], [.1, 1.25]], .08, s * .33, 0, 0, 'p', { bevel: .02 }); b.cyl(.13, .1, s * .4, TY, TZ, 'd', { rz: HP, seg: 12 });
    /* inner edge beside the barrel, outer wing cut away over the wheel */
    const w = [[.3, .98], [.52, 1.0], [.74, 1.3], [1.04, 1.4], [1.03, 1.9], [.95, 1.98], [.42, 2.0], [.3, 1.86]], z = (x, y, o = 0) => .04 - (y - .98) * .47 - (x - .3) * .62 + o; chunk(b, w.slice(0, 4).concat([[.3, 1.4]]).flatMap(([x, y]) => [[s * x, y, z(x, y)], [s * x, y + .02, z(x, y) - .045]]), 'p', .01); chunk(b, w.slice(3).concat([[.3, 1.38]]).flatMap(([x, y]) => [[s * x, y, z(x, y)], [s * x, y + .02, z(x, y) - .045]]), 'p', .01);
    const f = [[.4, 1.46], [.96, 1.48], [.96, 1.88], [.44, 1.92]]; chunk(b, f.flatMap(([x, y]) => [[s * x, y, z(x, y, .026)], [s * x, y, z(x, y, -.01)]]), 't', .005); for (const [x, y] of [[.35, 1.1], [.35, 1.35], [.35, 1.6], [.36, 1.84], [.7, 1.95], [1.0, 1.84], [1.0, 1.62], [.66, 1.3]]) b.sph(.018, s * x, y, z(x, y, .012), 'd', { seg: 5 }); rod(b, [s * .36, 1.2, -.5], [s * .8, 1.6, -.62], .05, .05, 'd');
  });
  b.cyl(.2, .03, .5, 1.3, -1.05, 'm', { rz: HP, seg: 14 }); b.cyl(.03, .16, .46, 1.3, -1.05, 'd', { rz: HP, seg: 6 }); eye(b, .5, 1.72, -.95, .16, .22, .18); b.box(.34, .06, .32, .6, .98, -1.35, 'd');

  /* barrel, laid up by E about the trunnions; the round plate rides under the cradle */
  b.part('barrel', [0, TY, TZ], 'turret'); b.at(0, TY, TZ, [-E, 0, 0], () => {
    b.lathe([[.001, -.5], [.16, -.5], [.16, 1.0], [.175, 1.02], [.175, 1.2], [.14, 1.26], [.132, 2.3], [.1, 6.0], [.13, 6.12], [.13, 6.16]], 0, 0, 0, 'p', { seg: 20, crease: .5 });
    /* double-baffle brake: solid top and bottom, two open windows through the sides */
    b.cyl(.075, .6, 0, 0, 6.46, 'k', { rx: HP, seg: 12 }); for (const [z0, z1] of [[6.12, 6.24], [6.44, 6.51], [6.71, 6.8]]) b.lathe([[.066, z0], [.145, z0], [.155, z0 + .02], [.155, z1 - .02], [.145, z1], [.066, z1]], 0, 0, 0, 'p', { seg: 18, crease: .5 }); for (const y of [-1, 1]) b.ext([[-.115, .085], [.115, .085], [.085, .15], [-.085, .15]], .6, 0, 0, 6.46, 'p', { rx: 0, rz: y < 0 ? Math.PI : 0, ry: HP, bevel: 0 }); b.cyl(.066, .01, 0, 0, 6.805, 'k', { rx: HP, seg: 12 });
    b.lathe([[.001, 0], [.2, 0], [.46, .05], [.5, .08], [.48, .1], [.001, .1]], 0, -.42, 1.17, 'p', { axis: 'y', seg: 26, crease: .5 }); b.cyl(.16, .14, 0, -.28, 1.1, 'p', { seg: 12 });
    b.box(.38, .22, 1.9, 0, -.19, .05, 'p', { bevel: .04 }); b.lathe([[.26, .7], [.29, .74], [.29, .98], [.26, 1.02], [.16, 1.02], [.16, .7]], 0, 0, 0, 'p', { seg: 20, crease: .5 }); S2(s => { b.lathe([[.001, -.75], [.09, -.75], [.105, -.7], [.105, .86], [.09, .94], [.001, .94]], s * .13, .27, 0, 'p', { seg: 14, crease: .5 }); b.box(.03, .56, .62, s * .29, -.1, -.68, 'p', { bevel: .01 }); }); for (const z of [-.4, .4]) b.box(.52, .1, .08, 0, .24, z, 'd', { bevel: 0 });
    b.box(.44, .42, .42, 0, 0, -.58, TIN, { bevel: .04 }); b.box(.28, .28, .04, 0, 0, -.8, 'k', { bevel: 0 }); b.box(.5, .3, .5, 0, -.36, -.62, 'p', { bevel: .06 });
  });
  const c = Math.cos(E), s = Math.sin(E); b.meta.muzzle = [0, TY + s * 6.8, TZ + c * 6.8]; b.meta.recoil = .5;
}
