/* Eastern machines shown or announced for about 2030, each fielded by one general. Drawn in real metres, scaled by the last line of
   each. Right is -X. */
import { HP, PI } from '../util.js';
import { TANK, IFV, SPG } from './armor.js';
import { PD, PDD, IRON, LAMP, LENS, S2, side, flash, flat, chunk, blk, bx, trk, lid, eye, rod, tiles, vent, tail, hook, slats, slope, net, deck, whip, raise, cannon, grow } from './east_kit.js';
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

/* the scout quadcopter carried folded out on the tail deck, a part of its own that the game lifts off while the vehicle stands: white pod, four arms, blades hanging, a camera ball under it */
export const quad = (b, x, y, z) => {
  const W = flat(0x34373a, .6, .1); for (const s of [-1, 1]) { rod(b, [x + s * .3, y, z - .22], [x + s * .3, y, z + .22], .03, .03, W); for (const q of [-.16, .16]) rod(b, [x + s * .3, y, z + q], [x + s * .12, y + .3, z + q * .6], .025, .025, W); }
  bx(b, .34, .2, .44, x, y + .38, z, W, .05); b.box(.26, .03, .36, x, y + .49, z, 't', { bevel: 0 }); b.sph(.09, x, y + .24, z + .08, 'k', { seg: 10 });
  for (const s of [-1, 1]) for (const q of [-1, 1]) { const p = [x + s * .58, y + .47, z + q * .5]; rod(b, [x + s * .14, y + .42, z + q * .16], p, .035, .035, W); b.cyl(.05, .12, p[0], p[1] + .03, p[2], 'd', { seg: 8 }); b.box(.05, .015, .74, p[0], p[1] + .1, p[2], 'k', { ry: s * q * .6, bevel: 0 }); }
};
Object.assign(IFV, {
  /* Type 100 support vehicle after the September 2025 parade pictures (front right quarter, from above, and from behind): engine and drive
     in the nose, a full-width wedge deck over it, tall flat flanks, six wheels behind a toothed skirt, a crewless pyramid turret far back
     with a long shrouded 30 mm gun, and two boxes hung either side of a tall tail door. The left flank is assumed a mirror of the right. */
  zcz100(b) {
    trk(b, 2.72, 6.2, 1.0, 6, .56, { r: .33, sk: 1, zs: [2.05, 1.23, .41, -.41, -1.23, -2.05] });
    blk(b, [[1.02, .46, 2.4], [1.02, .46, -3.1], [1.04, 1.1, 3.1], [1.04, 1.1, -3.3]], PD, .04);
    /* upper hull: level over the tail, falling from the middle to a sharp full-width lip; upright lamp band under the lip */
    blk(b, [[1.68, 1.02, 2.5], [1.68, 1.02, -3.2], [1.68, 1.86, .9], [1.6, 1.94, .8], [1.68, 1.86, -3.3], [1.6, 1.94, -3.3], [1.62, 1.56, 3.5], [1.62, 1.36, 3.5], [1.6, 1.34, 3.0]], 'p', .03);
    blk(b, [[1.0, 1.36, 3.48], [1.0, 1.3, 3.5], [1.0, .82, 3.24], [1.0, .5, 2.6], [1.0, 1.3, 2.6]], 'p', .05);
    const nose = slope(.85, 1.93, 3.5, 1.56);
    S2(s => {
      /* square boxes ahead of the tracks, sprocket left open behind them */
      chunk(b, side(s, [[1.02, 1.36, 3.46], [1.66, 1.36, 3.46], [1.02, 1.0, 3.42], [1.66, 1.0, 3.42], [1.02, 1.36, 2.98], [1.66, 1.36, 2.98], [1.02, 1.0, 3.12], [1.66, 1.0, 3.12]]), PD, .02);
      /* flank: five flat panels to a crease, one leaning forward to the nose, toothed skirt hung below */
      const x0 = 1.68, x1 = 1.76, F = (A, c = 'p') => chunk(b, side(s, A.flatMap(([y, z, u = 0]) => [[x0, y, z], [x1 - u, y, z]])), c, .012);
      for (const [a, c, col] of [[-3.3, -2.2, 'p'], [-2.18, -1.1, PD], [-1.08, 0, 'p'], [.02, .86, PD]]) F([[1.86, a, .02], [1.86, c, .02], [.92, a], [.92, c]], col);
      F([[1.85, .88, .02], [1.42, 3.4, .02], [1.3, 3.0], [1.3, 2.16], [.92, 1.98], [.92, .88]]); F([[1.29, 2.18], [1.29, 2.96], [.62, 2.3], [.62, 1.86], [.92, 2.0]], PD);
      F([[.91, -3.2], [.91, 1.98], [.64, 1.86], [.64, -3.1]], PD); for (const z of [1.64, .82, 0, -.82, -1.64, -2.46]) F([[.65, z + .35], [.65, z - .35], [.46, z + .13], [.46, z - .13]], PD);
      /* lamps in the corners of the band, engine grille round the corner, mirrors of glass over the drivers */
      b.box(.44, .1, .04, s * 1.28, 1.46, 3.5, 'k', { bevel: 0 }); for (const k of [-.11, .11]) b.box(.1, .06, .03, s * 1.28 + k, 1.46, 3.52, LAMP, { bevel: 0 }); vent(b, s * 1.755, 1.5, 2.72, .16, .44, s, 4); hook(b, s * .66, .86, 3.26); for (let i = 0; i < 6; i++) nose.put(b, .08, .02, .2, s * 1.42, .35 + i * .36, .015, 'k', 0);
    });
    /* exhaust and its drain on the right, crew hatches and hand rails on the wedge, side colour across it */
    b.cyl(.13, .04, -1.765, 1.52, .62, 'k', { rz: HP, seg: 14 }); b.torus(.135, .02, -1.775, 1.52, .62, 'd', { ry: HP, seg: 14 }); b.box(.03, .1, .16, -1.765, 1.22, .62, 'k', { bevel: 0 });
    for (const [x, d] of [[.72, .58], [-.72, .5]]) { const [y, z] = nose.P(d, .02); lid(b, x, y, z, .28, 'p', { rx: .14 }); const [v, w] = nose.P(d + .42, .05); for (const k of [-.18, 0, .18]) b.box(.13, .08, .06, x + k, v, w, 'g', { bevel: 0 }); } nose.put(b, .7, .05, .8, 0, 1.3, .03, PD, .012); nose.put(b, 1.9, .03, .56, 0, 2.05, .02, 't', .01); for (const s of [-1, 1]) { const [y, z] = nose.P(1.5, .1); b.tube([[s * 1.1, y - .1, z + .16], [s * 1.1, y, z + .13], [s * 1.1, y + .03, z - .13], [s * 1.1, y - .06, z - .16]], .018, 'd', { seg: 4, tension: .1 }); }

    /* tail: door in a frame, a deep box either side with its underside cut up, lamps, rail cage on the right corner */
    blk(b, [[1.0, .5, -3.1], [1.0, .5, -3.36], [1.02, 1.9, -3.42], [1.02, 1.9, -3.1]], 'p', .03); bx(b, .98, 1.26, .08, 0, 1.12, -3.46, PD, .05); bx(b, .84, 1.1, .04, 0, 1.12, -3.51, 'p', .03); for (const s of [-1, 1]) b.cyl(.05, .16, s * .42, .52, -3.46, 'd', { rz: HP, seg: 8 }); b.box(.24, .04, .04, .24, 1.2, -3.54, 'd', { bevel: 0 });
    S2(s => { chunk(b, side(s, [[.72, 1.9, -3.3], [1.74, 1.9, -3.3], [.72, 1.9, -3.98], [1.74, 1.9, -3.98], [.72, 1.42, -4.0], [1.74, 1.42, -4.0], [.72, 1.2, -3.34], [1.74, 1.2, -3.34]]), 'p', .03); b.box(.5, .02, .03, s * 1.24, 1.64, -4.01, 'k', { bevel: 0 }); tail(b, s * 1.62, 1.76, -4.0, .12); b.box(.5, .44, .03, s * 1.36, .84, -3.34, 'k', { bevel: 0 }); }); slats(b, [[-1.84, -3.2], [-1.84, -4.06], [-1.3, -4.08]], 1.42, 1.86, 5, .014);
    lid(b, -.62, 1.93, -2.72, .36, 'p'); chunk(b, [[-1.2, 1.95, -2.4], [-.98, 1.95, -2.4], [-1.2, 1.95, -3.1], [-.98, 1.95, -3.1], [-1.34, 2.3, -2.46], [-1.3, 2.32, -2.46], [-1.34, 2.3, -3.04], [-1.3, 2.32, -3.04]], PD, .012); b.part('quad', [.7, 1.94, -3.0]); quad(b, .7, 1.94, -3.0);

    /* turret: a broad pyramid, waist line low, the long flank falling to the nose; notch for the gun, twin tubes on the shoulders */
    const Y = 1.94, T = -.55; b.part('turret', [0, Y, T]); b.lathe([[1.2, 0], [1.2, .08]], 0, Y - .02, T, 'k', { axis: 'y', seg: 26 });
    blk(b, [[1.26, Y + .06, .5], [.92, Y + .06, 1.1], [1.26, Y + .06, -1.5], [1.3, Y + .34, .45], [.9, Y + .34, 1.18], [1.3, Y + .34, -1.62], [.72, Y + .98, .28], [.86, Y + 1.02, -.3], [.86, Y + 1.02, -1.2], [1.0, Y + .8, -1.56]], 'p', .035);
    S2(s => {
      b.box(.05, .16, .74, s * 1.29, Y + .2, -.45, 'k', { bevel: 0 }); for (let i = 0; i < 6; i++) { b.cyl(.055, .14, s * 1.31, Y + .2, -.13 - i * .13, 'd', { rz: HP, seg: 8 }); b.cyl(.042, .15, s * 1.312, Y + .2, -.13 - i * .13, 'k', { rz: HP, seg: 8 }); }
      chunk(b, side(s, [[1.24, Y + .5, -.2], [1.24, Y + .5, -.62], [1.1, Y + .76, -.22], [1.1, Y + .76, -.6], [1.27, Y + .52, -.2], [1.27, Y + .52, -.62], [1.13, Y + .78, -.22], [1.13, Y + .78, -.6]]), PD, .01); chunk(b, side(s, [[.3, Y + .3, -1.66], [.92, Y + .3, -1.66], [.3, Y + .84, -1.5], [.84, Y + .84, -1.5], [.32, Y + .32, -1.72], [.9, Y + .32, -1.72], [.32, Y + .82, -1.56], [.82, Y + .82, -1.56]]), PD, .015);
      b.cyl(.09, .1, s * .78, Y + 1.04, -1.12, 'd', { seg: 10 }); b.box(.1, .14, .16, s * .78, Y + 1.14, -1.12, 'd', { bevel: 0 }); for (const k of [-.1, .1]) { b.lathe([[.001, -.26], [.078, -.26], [.085, -.22], [.085, .24], [.078, .27], [.001, .27]], s * .78 + k, Y + 1.25, -1.1, 'p', { ry: s * .5, seg: 12, crease: .5 }); const c = Math.cos(.5), n = Math.sin(.5) * s; b.cyl(.07, .02, s * .78 + k + n * .275, Y + 1.25, -1.1 + c * .275, flat(0xb9bbb2, .5, .1), { rx: HP, rz: -s * .5, seg: 12 }); }
      b.cyl(.05, .16, s * .98, Y + .9, -1.42, 'd', { seg: 8 }); b.cyl(.016, 2.3, s * .98, Y + 2.1, -1.42, 'm', { seg: 5 }); });
    b.box(.72, .56, .5, 0, Y + .36, 1.02, 'k', { bevel: 0 }); bx(b, .3, .34, .4, .56, Y + .52, .98, PD, .03); b.box(.2, .18, .03, .56, Y + .56, 1.19, 'k', { bevel: 0 }); b.box(.15, .13, .04, .56, Y + .56, 1.19, LENS, { bevel: 0 });
    eye(b, -.42, Y + 1.14, .06, .34, .3, .36, { gl: LENS }); b.cyl(.045, .3, -.72, Y + 1.12, -.7, 'd', { seg: 8 }); b.cyl(.06, .4, -.72, Y + 1.42, -.7, 'd', { seg: 10 });
    /* grenade launcher station on the roof, one tall plate shielding its left side */
    b.lathe([[.36, 0], [.36, .12], [.26, .18], [.24, .3], [.001, .3]], .1, Y + 1.0, -.62, PD, { axis: 'y', seg: 18, crease: .5 }); bx(b, .4, .34, .44, .1, Y + 1.44, -.62, 'p', .03); bx(b, .1, .72, .62, .38, Y + 1.56, -.66, 'p', .035); b.box(.2, .15, .03, .02, Y + 1.46, -.39, 'k', { bevel: 0 }); b.cyl(.06, .04, .02, Y + 1.46, -.38, LENS, { rx: HP, seg: 12 }); bx(b, .26, .3, .34, -.22, Y + 1.5, -.66, PD, .03); bx(b, .16, .18, .56, .1, Y + 1.74, -.62, 'd', .02); b.lathe([[.05, 0], [.05, .34], [.066, .36], [.066, .46], [.034, .46]], .1, Y + 1.75, -.34, IRON, { seg: 10, crease: .5 });
    /* 30 mm gun: long square shroud pierced along both sides, bare muzzle */
    b.part('barrel', [0, Y + .52, .8], 'turret'); chunk(b, [[-.2, Y + .34, .82], [.2, Y + .34, .82], [-.2, Y + .72, .82], [.2, Y + .72, .82], [-.14, Y + .4, 1.5], [.14, Y + .4, 1.5], [-.14, Y + .66, 1.5], [.14, Y + .66, 1.5]], 'p', .025); chunk(b, [[-.1, Y + .43, 1.5], [.1, Y + .43, 1.5], [-.1, Y + .62, 1.5], [.1, Y + .62, 1.5], [-.07, Y + .45, 3.6], [.07, Y + .45, 3.6], [-.07, Y + .59, 3.6], [.07, Y + .59, 3.6]], 'p', .02);
    S2(s => { for (let i = 0; i < 9; i++) b.box(.02, .05, .13, s * (.1 - i * .0032), Y + .53, 1.68 + i * .21, 'k', { rx: .3, bevel: 0 }); }); b.lathe([[.036, 3.5], [.036, 3.86], [.05, 3.88], [.05, 4.02], [.026, 4.02]], 0, Y + .52, 0, IRON, { seg: 10, crease: .5 });
    b.meta.muzzle = [0, Y + .52, 4.02]; b.meta.muzzle2 = [.1, Y + 1.75, .12]; b.meta.recoil = .12; b.meta.mh = 4.4; grow(b, K);
  },
});
Object.assign(SPG, {
  /* The North's new 155 mm gun after its state agency's pictures of 8 May 2026 (front, in the works) and 26 June 2026 (right side, on the
     range): engine in a wide overhanging nose, six wheels under a dark rubber skirt, a tall chamfered box turret over the tail, gun lock
     standing on the bow, three recoil cylinders round the breech. The tail plate is not shown anywhere and is assumed. */
  juche155(b) {
    trk(b, 2.74, 6.0, .98, 6, .56, { r: .35, fd: 1, zs: [2.0, 1.2, .4, -.4, -1.2, -2.0] });
    blk(b, [[1.04, .48, 2.7], [1.04, .48, -2.9], [1.06, 1.3, 3.1], [1.06, 1.3, -3.3], [1.04, .8, 3.2], [1.04, .8, -3.2]], 'p', .04);
    /* hull: tall straight sides, deck stepping down to the engine, bow box standing out over the tracks with a raked face */
    blk(b, [[1.7, 1.02, 2.3], [1.7, 1.02, -3.4], [1.7, 1.86, .7], [1.64, 1.9, .62], [1.7, 1.54, 1.95], [1.64, 1.58, 1.95], [1.7, 1.86, -3.4], [1.64, 1.9, -3.4]], 'p', .025);
    blk(b, [[1.7, 1.54, 1.94], [1.64, 1.58, 1.94], [1.7, 1.36, 3.42], [1.66, 1.4, 3.38], [1.62, .98, 3.24], [1.62, .98, 2.86], [1.7, 1.1, 2.2]], 'p', .025);
    const dk = slope(1.95, 1.58, 3.4, 1.4), ST = [0x23272a, 0, 0, 0, 0, .9];
    S2(s => {
      const x1 = 1.76; tiles(b, side(s, [[1.69, .72, 2.1], [x1, .72, 2.1], [x1, 1.24, 2.4], [1.69, 1.24, 2.4]]), side(s, [[1.69, .72, -3.3], [x1, .72, -3.3], [x1, 1.24, -3.45], [1.69, 1.24, -3.45]]), 5, ST, .006, .012);
      /* side gear: intake louvres round the corner of the bow, three rails, a hatch and a long bin */
      chunk(b, side(s, [[1.7, 1.48, 2.2], [1.72, 1.48, 2.2], [1.7, 1.34, 3.2], [1.72, 1.34, 3.2], [1.7, 1.08, 2.7], [1.72, 1.08, 2.7]]), 'k', .004); for (let i = 0; i < 7; i++) rod(b, [s * 1.73, 1.47 - i * .012, 2.3 + i * .13], [s * 1.73, 1.2 - i * .01, 2.5 + i * .1], .02, .03, PD);
      for (const y of [1.42, 1.53, 1.64]) rod(b, [s * 1.75, y, .75], [s * 1.75, y, -.85], .035, .03, PD); for (const z of [.7, -.05, -.8]) b.box(.05, .32, .04, s * 1.73, 1.53, z, 'd', { bevel: 0 }); bx(b, .05, .42, .72, s * 1.72, 1.55, -1.35, 'p', .015); b.box(.02, .3, .03, s * 1.75, 1.55, -1.8, 'k', { bevel: 0 }); bx(b, .1, .3, 1.1, s * 1.74, 1.6, -2.6, PD, .02); b.box(.02, .02, 1.0, s * 1.795, 1.69, -2.6, 'k', { bevel: 0 });
      /* lamp and smoke tube side by side in a hoop on each corner of the bow, tow blocks */
      const [y, z] = dk.P(1.12, .11); for (const k of [0, .22]) { b.lathe([[.001, -.14], [.085, -.14], [.1, -.05], [.1, .1], [.08, .1], [.07, .02]], s * (1.24 + k), y, z, 'p', { seg: 12, crease: .5 }); b.cyl(.07, .02, s * (1.24 + k), y, z + .07, k ? LAMP : 'k', { rx: HP, seg: 12 }); } b.tube([[s * 1.1, y - .12, z + .18], [s * 1.12, y + .1, z + .18], [s * 1.35, y + .15, z + .18], [s * 1.58, y + .1, z + .18], [s * 1.6, y - .12, z + .18]], .018, 'd', { seg: 4, tension: .2 });
      bx(b, .16, .2, .16, s * .62, 1.02, 3.26, 'p', .02); b.cyl(.035, .22, s * .62, 1.02, 3.35, 'm', { rz: HP, seg: 8 }); tail(b, s * 1.46, 1.62, -3.42); b.box(.56, .5, .03, s * 1.38, .78, -3.36, 'k', { bevel: 0 });
      chunk(b, side(s, [[1.3, 1.9, .5], [1.6, 1.88, .5], [1.3, 1.62, 1.75], [1.6, 1.6, 1.75], [1.3, 1.95, .5], [1.6, 1.93, .5], [1.3, 1.67, 1.75], [1.6, 1.65, 1.75]]), PD, .008); });
    /* round cover low in the bow plate, lifting eyes, access plates and driver's hatch on the engine deck */
    b.lathe([[.24, -.02], [.24, .03], [.16, .07], [.001, .09]], 0, .98, 3.18, 'p', { seg: 18, crease: .5 }); for (let i = 0; i < 6; i++) b.box(.028, .028, .03, Math.cos(i * PI / 3) * .21, .98 + Math.sin(i * PI / 3) * .21, 3.22, 'd', { bevel: 0 }); dk.put(b, 1.1, .035, .8, -.72, .75, .015, PD, .01); dk.put(b, 1.5, .03, .5, .0, .32, .018, 't', .01); { const [y, z] = dk.P(.72, .02); lid(b, .78, y, z, .27, 'p', { rx: .12 }); for (const k of [-.17, 0, .17]) b.box(.12, .08, .06, .78 + k, y + .02, z + .36, 'g', { bevel: 0 }); } deck(b, 1.2, .7, 0, 1.76, 1.28, 5, { rx: .24 });
    /* gun lock: base box over the bow, a tapering frame of two legs, open fork */
    blk(b, [[.26, 1.34, 3.08], [.26, 1.7, 3.0], [.26, 1.7, 3.4], [.26, 1.12, 3.46], [.26, 1.2, 3.3]], 'p', .025); for (let i = 0; i < 3; i++) b.box(.36, .02, .03, 0, 1.2 + i * .05, 3.47, 'k', { bevel: 0 }); S2(s => { rod(b, [s * .24, 1.66, 3.2], [s * .16, 2.52, 3.16], .1, .07, 'p'); b.cyl(.05, .1, s * .24, 1.74, 3.2, 'd', { rz: HP, seg: 8 }); bx(b, .06, .44, .16, s * .25, 2.72, 3.16, 'p', .015); }); bx(b, .5, .09, .16, 0, 2.52, 3.16, 'p', .015); bx(b, .36, .07, .1, 0, 1.98, 3.18, 'p', .012); b.cyl(.04, .5, 0, 2.02, 3.12, 'm', { seg: 8 });

    /* turret: long upright box over the tail, both front corners cut twice, deep slot for the gun */
    const Y = 1.95, T = -1.35; b.part('turret', [0, Y, T]); b.lathe([[1.3, 0], [1.3, .08]], 0, Y - .04, T, 'k', { axis: 'y', seg: 26 });
    S2(s => {
      chunk(b, side(s, [[.34, Y + .06, .9], [1.02, Y + .06, .78], [1.66, Y + .06, -.35], [1.66, Y + .06, -3.5 + T + 1.2], [.34, Y + .06, -3.65], [.34, Y + 1.12, .5], [.9, Y + 1.16, .36], [1.42, Y + 1.2, -.5], [1.42, Y + 1.12, -3.45], [.34, Y + 1.2, -3.45], [.34, Y + 1.24, -.5]]), 'p', .03);
      /* four smoke tubes in a slanting row on the front corner, spare links beside them, side door, louvres near the tail */
      for (let i = 0; i < 4; i++) { const x = s * (1.02 + i * .075), y = Y + .92 - i * .17, z = .42 - i * .01; b.cyl(.065, .2, x, y, z, 'd', { rx: HP - .25, ry: s * .75, seg: 9 }); b.cyl(.05, .21, x, y, z, 'k', { rx: HP - .25, ry: s * .75, seg: 9 }); }
      for (let i = 0; i < 4; i++) { bx(b, .1, .11, .3, s * (1.555 - i * .038), Y + .34 + i * .15, -.27, 'k', .02, { ry: s * .52 }); }
      const wx = y => 1.66 - (y - .06) * .225; chunk(b, side(s, [[wx(.16), Y + .16, -1.35], [wx(.16), Y + .16, -1.95], [wx(.98), Y + .98, -1.35], [wx(.98), Y + .98, -1.95], [wx(.16) + .03, Y + .17, -1.37], [wx(.16) + .03, Y + .17, -1.93], [wx(.98) + .03, Y + .97, -1.37], [wx(.98) + .03, Y + .97, -1.93]]), 'p', .012); for (const y of [.34, .8]) bx(b, .06, .07, .16, s * (wx(y) + .04), Y + y, -1.88, 'd', .01); for (let i = 0; i < 5; i++) b.box(.03, .035, .28, s * (wx(.6 + i * .07) + .01), Y + .6 + i * .07, -3.2, 'k', { bevel: 0 });
      whip(b, s * .95, Y + 1.14, s > 0 ? -.75 : -2.9, 2.5); });
    blk(b, [[.36, Y + .06, .1], [.36, Y + .06, -3.6], [.36, Y + 1.2, -.3], [.36, Y + 1.2, -3.44]], PD, .02); b.box(.68, 1.0, .05, 0, Y + .56, .12, 'k', { bevel: 0 });
    /* tail: loading door between two bins; roof: shut hatch and vent on the right, twin grenade launcher over the left hatch, side colour behind */
    bx(b, .9, .8, .07, 0, Y + .56, -3.6, PD, .03); S2(s => bx(b, .5, .5, .24, s * .92, Y + .5, -3.66, 'p', .03)); const rf = (x, z) => 1.24 - (x - .34) * .037 - (-.5 - z) * (.0136 + (x - .34) * .0125);
    S2(s => chunk(b, side(s, [.42, 1.34].flatMap(x => [-3.28, -2.4].flatMap(z => [[x, Y + rf(x, z) - .01, z], [x, Y + rf(x, z) + .025, z]]))), 't', .005));
    b.lathe([[.36, 0], [.36, .12], [.3, .17], [.001, .18]], -.78, Y + 1.16, -1.55, 'p', { axis: 'y', seg: 18, crease: .5 }); b.cyl(.1, .14, -.86, Y + 1.24, -.72, 'p', { seg: 12 }); b.cyl(.13, .05, -.86, Y + 1.33, -.72, 'p', { seg: 12 }); b.cyl(.025, .9, -.45, Y + 1.6, -2.1, 'm', { seg: 6 }); eye(b, -.7, Y + 1.24, .0, .26, .26, .28, { gl: LENS }); bx(b, .32, .42, .34, .58, Y + 1.36, .12, 'p', .03); b.box(.22, .24, .03, .58, Y + 1.42, .3, LENS, { bevel: 0 });
    b.lathe([[.4, 0], [.4, .1], [.33, .14], [.001, .14]], .8, Y + 1.18, -.62, PD, { axis: 'y', seg: 18, crease: .5 }); bx(b, .62, .2, .3, .8, Y + 1.42, -.6, 'p', .03); for (const k of [-.14, .14]) { bx(b, .1, .13, .5, .8 + k, Y + 1.58, -.5, 'k', .015); b.lathe([[.034, 0], [.034, .34], [.05, .36], [.05, .44], [.022, .44]], .8 + k, Y + 1.59, -.26, IRON, { seg: 8, crease: .5 }); } S2(s => b.lathe([[.001, -.07], [.15, -.07], [.16, 0], [.15, .07], [.001, .07]], .8 + s * .32, Y + 1.56, -.62, 'k', { axis: 'x', seg: 12, crease: .5 }));
    /* 155 mm gun resting in its lock: three recoil cylinders, cloth boot, long sleeve, stout ribbed brake */
    const gy = Y + .52, gz = -.1, mz = raise(b, .1, gy, gz, () => {
      b.part('barrel', [0, gy, gz], 'turret'); const r = .125, CL = [0x3d2a20, 0, 0, 0, 0, .95]; b.lathe([[.3, .1], [.3, .9], [.24, 1.0], [.24, 1.34]], 0, gy, gz, 'p', { seg: 18, crease: .5 }); for (const [x, y] of [[-.24, .26], [.24, .26], [0, -.3]]) b.lathe([[.001, .1], [.095, .1], [.095, 1.28], [.08, 1.34], [.001, 1.34]], x, gy + y, gz, 'p', { seg: 12, crease: .5 }); b.lathe([[.3, 1.22], [.38, 1.24], [.38, 1.34], [.3, 1.36]], 0, gy, gz, 'p', { seg: 16, crease: .5 });
      b.lathe(Array.from({ length: 15 }, (_, i) => [.2 - i * .002 + (i % 2) * .02, 1.34 + i * .06]), 0, gy, gz, CL, { seg: 14 }); b.lathe([[r * 1.3, 2.1], [r * 1.26, 2.7], [r * 1.62, 2.76], [r * 1.62, 3.7], [r * 1.2, 3.8], [r * 1.04, 6.2], [r, 6.3], [r * 1.5, 6.36], [r * 1.66, 6.44], [r * 1.66, 6.58], [r * 1.4, 6.62], [r * 1.4, 6.68], [r * 1.72, 6.72], [r * 1.72, 6.98], [r * 1.5, 7.04], [r * .82, 7.04], [r * .76, 6.7]], 0, gy, gz, 'p', { seg: 20, crease: .5 });
      for (const q of [2.76, 3.7]) b.lathe([[r * 1.62, q - .04], [r * 1.78, q - .03], [r * 1.78, q + .03], [r * 1.62, q + .04]], 0, gy, gz, 'd', { seg: 18, crease: .4 }); S2(s => { for (const q of [6.51, 6.85]) b.box(.03, .14, .1, s * r * 1.64, gy, gz + q, 'k', { bevel: 0 }); }); b.cyl(r * .8, .02, 0, gy, gz + 6.96, 'k', { rx: HP, seg: 14 });
    });
    b.meta.muzzle = mz([0, gy, gz + 7.04]); b.meta.recoil = .5; b.meta.elev = .12; b.meta.mh = 3.4; grow(b, K);
  },
});
