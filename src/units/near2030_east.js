/* Eastern machines shown or announced for about 2030, each fielded by one general. Drawn in real metres, scaled by the last line of
   each. Right is -X. */
import { HP, PI } from '../util.js';
import { TANK } from './armor.js';
import { PD, PDD, IRON, LENS, S2, side, flash, flat, chunk, blk, bx, lid, eye, rod, tiles, tail, net, cannon, grow } from './east_kit.js';
import { h72 } from './east_ru.js';

const K = .79, LED = [0x4dff70, 0, 0, 0, 1.6, .3], OD = [0x55633f, 0, 0, .1, 0, .75];

Object.assign(TANK, {
  /* Uralvagonzavod's crewless assault tank, after the maker's own drawings and the exercise footage of October 2026: T-72B3 hull boxed in
     by deep reactive armour, a two-course dozer blade, a gun cut short to clear house corners, and the drum aerial of the control link
     standing on four legs among a wood of rods. The belly side of the blade arms is not shown anywhere and is assumed. */
  robotank(b) {
    h72(b, { sk: 1, big: 1 });
    S2(s => {
      /* side boxes in two courses, their outer top edge cut off; the last three stand further out */
      const up = (x, z) => [[s * x, 1.0, z], [s * (x + .34), 1.0, z], [s * (x + .34), 1.27, z], [s * (x + .16), 1.47, z], [s * x, 1.47, z]], lo = (x, z) => [[s * x, .6, z], [s * (x + .3), .6, z], [s * (x + .34), .7, z], [s * (x + .34), .98, z], [s * x, .98, z]];
      tiles(b, up(1.72, 2.72), up(1.72, -2.0), 12, 'p', .02, .02); tiles(b, lo(1.7, 2.62), lo(1.7, -2.0), 12, PD, .02, .02);
      tiles(b, up(1.8, -2.08), up(1.8, -3.3), 3, 'p', .02, .02); tiles(b, lo(1.76, -2.08), lo(1.76, -3.2), 3, PD, .02, .02);
      chunk(b, [[s * 1.72, 1.0, 2.74], [s * 2.04, 1.0, 2.74], [s * 1.72, 1.44, 2.74], [s * 1.88, 1.44, 2.74], [s * 1.72, .96, 3.2], [s * 1.9, .96, 3.2], [s * 1.72, 1.2, 3.1]], 'p', .02);
      /* blade arms, fuel drums standing fore and aft on the rear corners */
      chunk(b, [[.62, .84, 3.2], [.82, .84, 3.2], [.62, 1.02, 3.2], [.82, 1.02, 3.2], [.8, .8, 3.86], [1.02, .8, 3.86], [.8, 1.0, 3.8], [1.02, 1.0, 3.8]].map(q => [s * q[0], q[1], q[2]]), PDD, .02); rod(b, [s * .3, .9, 3.3], [s * .55, 1.2, 3.8], .05, .05, 'm');
      b.lathe([[.001, -.5], [.3, -.5], [.31, -.47], [.36, -.46], [.36, .46], [.31, .47], [.3, .5], [.001, .5]], s * 1.36, 1.95, -2.86, OD, { seg: 18, crease: .5 }); for (const z of [-.26, .26]) { b.lathe([[.36, -.03], [.38, -.025], [.38, .025], [.36, .03]], s * 1.36, 1.95, -2.86 + z, 'd', { seg: 18, crease: .5 }); chunk(b, [[s * 1.06, 1.42, z - 2.9], [s * 1.66, 1.42, z - 2.9], [s * 1.12, 1.76, z - 2.9], [s * 1.6, 1.76, z - 2.9], [s * 1.06, 1.42, z - 2.84], [s * 1.66, 1.42, z - 2.84], [s * 1.12, 1.76, z - 2.84], [s * 1.6, 1.76, z - 2.84]], 'd', .006); }
    });
    /* rear boxes over the left two thirds, hung clear of the engine plate */
    tiles(b, [[1.72, .84, -3.62], [1.72, .84, -3.96], [1.72, 1.12, -3.98], [1.72, 1.36, -3.8], [1.72, 1.36, -3.62]], [[-.5, .84, -3.62], [-.5, .84, -3.96], [-.5, 1.12, -3.98], [-.5, 1.36, -3.8], [-.5, 1.36, -3.62]], 8, 'p', .02, .02); for (const x of [1.3, .1]) rod(b, [x, 1.2, -3.3], [x, 1.2, -3.66], .04, .04, 'd');
    /* blade: eight dished plates over four flat ones, a hard top edge, wear shoes along the foot */
    const W = 1.9, st = (x, L) => L.map(([y, z]) => [x, y, z]), U1 = [[1.5, 4.02], [1.5, 3.92], [1.27, 3.76], [1.27, 3.86]], U2 = [[1.27, 3.86], [1.27, 3.76], [1.02, 3.74], [1.02, 3.84]], L1 = [[1.01, 3.85], [1.01, 3.74], [.58, 3.98], [.6, 4.1]];
    for (const U of [U1, U2]) tiles(b, st(-W, U), st(W, U), 8, 'p', .006, .014); tiles(b, st(-W, L1), st(W, L1), 4, PD, .012, .016); bx(b, W * 2 + .02, .06, .15, 0, 1.51, 3.96, PDD, .012); bx(b, W * 2, .06, .06, 0, .6, 4.06, IRON, .01); for (const x of [-1.62, -.55, .55, 1.62]) { bx(b, .3, .1, .1, x, .58, 4.06, IRON, .012); bx(b, .1, .8, .1, x, 1.06, 3.68, PDD, .015); }

    /* turret: a low flat welded box. Roof plate sloping down to the gun, long wedge cheeks either side of it */
    const Y = 1.4, T = .12; b.part('turret', [0, Y, T]); b.lathe([[1.12, 0], [1.12, .1]], 0, Y - .02, T, 'k', { axis: 'y', seg: 24 });
    blk(b, [[.6, Y + .06, 1.24], [1.1, Y + .06, .6], [1.12, Y + .06, -1.3], [.86, Y + .06, -1.62], [.56, Y + .34, 1.34], [.62, Y + .7, .52], [1.02, Y + .7, .1], [1.02, Y + .7, -1.2], [.8, Y + .7, -1.52]], 'p', .03);
    chunk(b, [[-.54, Y + .36, 1.36], [.54, Y + .36, 1.36], [-.6, Y + .71, .54], [.6, Y + .71, .54], [-.6, Y + .75, .52], [.6, Y + .75, .52], [-.54, Y + .42, 1.42], [.54, Y + .42, 1.42]], 'p', .015); for (const x of [-.36, .36]) for (const z of [.7, 1.2]) b.cyl(.025, .03, x, Y + .42 + (1.42 - z) * .37, z, 'd', { seg: 6, rx: .38 });
    S2(s => { chunk(b, [[.62, Y + .08, 1.42], [1.42, Y + .08, .72], [1.46, Y + .08, .1], [.62, Y + .3, 1.42], [1.42, Y + .3, .72], [1.46, Y + .32, .1], [.7, Y + .56, .62], [1.14, Y + .56, .3], [1.14, Y + .56, .08], [.7, Y + .08, .1]].map(q => [s * q[0], q[1], q[2]]), 'p', .02); for (const [x, z] of [[.86, .92], [1.12, .62]]) bx(b, .2, .03, .16, s * x, Y + .4, z, PD, .008, { rx: .45 }); });
    /* gunner's sight in its tall armoured house on the left, four smoke tubes in a row behind it, small sight on the right */
    chunk(b, [[.68, Y + .5, .62], [1.24, Y + .5, .46], [.68, Y + 1.02, .56], [1.2, Y + 1.02, .42], [.68, Y + .5, -.1], [1.3, Y + .5, -.1], [.68, Y + 1.02, -.1], [1.24, Y + 1.02, -.1]], 'p', .02); b.box(.4, .36, .04, .93, Y + .78, .55, 'k', { ry: .27, bevel: 0 }); b.box(.3, .26, .05, .94, Y + .78, .552, LENS, { ry: .27, bevel: 0 }); bx(b, .62, .04, .7, .97, Y + 1.04, .22, PD, .01);
    eye(b, -.86, Y + .74, .2, .3, .22, .34, { gl: LENS });
    for (let i = 0; i < 4; i++) { const z = .02 - i * .19, e = { rx: HP, rz: 0, seg: 10 }; b.lathe([[.001, 0], [.08, 0], [.08, .3], [.062, .3], [.06, .16], [.001, .16]], 1.28 + i * .012, Y + .22, z - .1, 'd', { ry: .95, seg: 10, crease: .5 }); }
    /* flank boxes on stowage bins, chain curtain under them, one more row round the tail */
    S2(s => {
      const x0 = 1.24, B = z => [[s * x0, Y + .14, z], [s * (x0 + .32), Y + .14, z], [s * (x0 + .34), Y + .46, z], [s * (x0 + .14), Y + .68, z], [s * x0, Y + .68, z]]; const zf = s > 0 ? -.62 : .04; tiles(b, B(zf), B(-1.42), s > 0 ? 4 : 6, 'p', .02, .02); bx(b, .24, .46, .8, s * 1.13, Y + .4, -1.0, PD, .02); net(b, [[s * 1.52, Y + .15, zf], [s * 1.52, Y + .15, -1.4]], .24, .1);
      chunk(b, [[1.26, .14, -1.46], [1.58, .14, -1.46], [1.26, .66, -1.46], [1.42, .66, -1.46], [1.58, .46, -1.46], [1.02, .14, -1.78], [1.2, .14, -2.0], [1.02, .66, -1.78], [1.1, .66, -1.88], [1.22, .46, -2.02]].map(q => [s * q[0], Y + q[1], q[2]]), 'p', .02); });
    tiles(b, [[-1.0, Y + .14, -1.74], [-1.0, Y + .14, -2.04], [-1.0, Y + .46, -2.06], [-1.0, Y + .66, -1.9], [-1.0, Y + .66, -1.74]], [[1.0, Y + .14, -1.74], [1.0, Y + .14, -2.04], [1.0, Y + .46, -2.06], [1.0, Y + .66, -1.9], [1.0, Y + .66, -1.74]], 6, 'p', .02, .02); net(b, [[-1.4, Y + .15, -1.9], [1.4, Y + .15, -1.9]], .22, .12);
    /* roof: two shut hatches with nobody under them, side colour behind, the link's drum aerial on its legs, rods all round */
    for (const s of [-1, 1]) { lid(b, s * .52, Y + .7, -.16, .27); bx(b, .3, .07, .09, s * .52, Y + .84, .02, 'd', .015); } flash(b, 1.5, .5, 0, Y + .7, -1.12);
    const dz = -.6; for (let i = 0; i < 4; i++) { const a = PI / 4 + i * HP; rod(b, [Math.sin(a) * .3, Y + .7, dz + Math.cos(a) * .3], [Math.sin(a) * .22, Y + .95, dz + Math.cos(a) * .22], .035, .035, 'p'); }
    b.lathe([[.001, 0], [.27, 0], [.3, .04], [.3, .1], [.36, .12], [.36, .24], [.33, .27], [.001, .27]], 0, Y + .93, dz, 'p', { axis: 'y', seg: 22, crease: .5 }); b.lathe([[.001, 0], [.3, 0], [.29, .012], [.001, .012]], 0, Y + 1.2, dz, 't', { axis: 'y', seg: 22 }); b.lathe([[.362, -.02], [.37, -.015], [.37, .015], [.362, .02]], 0, Y + 1.1, dz, 'd', { axis: 'y', seg: 22 });
    b.cyl(.035, .16, 0, Y + 1.28, dz, 'd', { seg: 8 }); b.cyl(.013, 1.1, 0, Y + 1.88, dz, 'm', { seg: 5 }); b.box(.05, .05, .05, .2, Y + 1.23, dz + .16, LED, { bevel: 0 });
    for (const [x, z, h] of [[-.8, .3, .55], [-.98, -.14, .8], [-.62, -1.34, 1.75], [.3, -1.42, .95], [.98, -.72, 1.0], [.86, -1.26, 1.6]]) { b.cyl(.05, .3, x, Y + .84, z, 'd', { seg: 8 }); b.cyl(.026, h, x, Y + .98 + h / 2, z, 'm', { seg: 6 }); b.cyl(.036, .06, x, Y + .98 + h, z, 'd', { seg: 6 }); }
    b.lathe([[.045, 0], [.045, .34], [.03, .36], [.03, .6], [.06, .64], [.06, .72], [.03, .76], [.03, .86], [.055, .88], [.055, .98], [.001, 1.0]], .62, Y + .7, -1.36, 'd', { axis: 'y', seg: 10, crease: .5 });
    cannon(b, .105, 2.35, Y + .32, .8, { sl: [[.3, .56], [.6, .97]], col: flat(0x5d6a4f, .5, .3), rc: .28 }); b.meta.mh = 3.4; grow(b, K);
  },
});
