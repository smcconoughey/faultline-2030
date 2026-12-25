/* Helicopters of Gen. Halden's special operations force, in metres, z 0 at the rotor mast. Forward is +z. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { HELI, foil, missile, spl, mix } from './air.js';
import { TAU, lat, GUNM, HOLE, CHROME, SENS, OPT, cv, cvm, bar, rail, grow } from './west_kit.js';
import { A, RED, GRN, hull, skin, skin2, seam, patch, rib, blades, tailBlades, chinook } from './west_air.js';

const M = A(0x2f3230, .15, .62), D = A(0x232624, .2, .6), L = A(0x3d413d, .15, .62), GL = [0x141f29, 0, 0, .25, 0, .08], OLD = A(0x4d5440, .1, .6);

Object.assign(HELI, {
  /* MH-6M / AH-6M: egg of a cabin with the whole front in glass, short mast fairing cut off square, thin boom, T-tail, six main and
     four tail blades. Side outline solved from a photo of the export AH-6 (same airframe, longer nose), nose, benches and rope
     arms from photos of the Army's own. Two kits, as on the real one, never both: guns and rockets, or benches for four. */
  littlebird(b) {
    const fr = spl([[2.05, .12, .07, .07, 1.33], [2.0, .42, .23, .21, 1.33], [1.8, .8, .46, .42, 1.34], [1.5, 1.08, .69, .58, 1.35], [1.1, 1.27, .84, .7, 1.36], [.6, 1.37, .93, .79, 1.37], [.1, 1.38, .93, .81, 1.37], [-.4, 1.35, .9, .8, 1.37], [-.9, 1.22, .82, .74, 1.38], [-1.3, 1.03, .73, .68, 1.43], [-1.6, .84, .62, .62, 1.52], [-1.85, .65, .5, .52, 1.6], [-2.1, .48, .35, .32, 1.72], [-2.4, .33, .2, .16, 1.83], [-2.7, .28, .15, .135, 1.845], [-4.5, .18, .09, .09, 1.785], [-4.68, .1, .05, .05, 1.78]], 3);
    hull(b, fr, M);
    /* glass: two tall windscreens, a pane over each pilot, the lower nose windows; what is left between them reads as the frame */
    skin2(b, fr, 2.03, .82, .28, HP - .045, GL, { d: .014 }); skin2(b, fr, .74, .3, .74, HP - .1, GL, { d: .014 }); skin2(b, fr, 2.0, 1.16, -1.05, .2, GL, { d: .014 }); skin(b, fr, 2.02, 1.0, -HP - .3, -HP + .3, D, { d: .02 });
    b.sym(s => {
      /* cockpit and cabin open, doors left at home: dark inside, a frame round each, the post between them */
      const side = (z0, z1, a0, a1, c, d) => skin(b, fr, z0, z1, s > 0 ? a0 : PI - a1, s > 0 ? a1 : PI - a0, c, { d });
      side(1.04, .16, -.44, .62, HOLE, .012); side(.02, -.72, -.62, .74, HOLE, .012);
      for (const [z, a, c] of [[1.06, -.46, .64], [.13, -.62, .76], [.05, -.62, .76], [-.72, -.62, .76]]) side(z, z - .035, a, c, D, .03); for (const [z0, z1, a] of [[1.06, .1, .62], [1.06, .1, -.47], [.05, -.75, .74], [.05, -.75, -.64]]) side(z0, z1, a, a + .035, D, .03);
      side(.9, .42, -.4, -.1, OLD, .02); side(-.08, -.5, -.5, -.3, L, .02);
      /* skids: flattened legs raked out, tubes turned up in front, a step on the forward leg */
      for (const [z, zk] of [[.78, .62], [-.78, -.9]]) cv(b, [-1, 1].flatMap(k => [[s * .4, .74, z + k * .11], [s * .46, .66, z + k * .11], [s * .98, .1, zk + k * .07], [s * 1.04, .1, zk + k * .07]]), M, { bv: .015 });
      b.tube([[s * 1.02, .3, 2.0], [s * 1.02, .14, 1.72], [s * 1.02, .06, 1.35], [s * 1.02, .055, .6], [s * 1.02, .055, -1.15]], .045, D, { seg: 7, n: 14 }); b.sph(.047, s * 1.02, .3, 2.0, D, { seg: 7 }); b.box(.2, .03, .08, s * .84, .36, .82, D, { bevel: .008 });
      bar(b, [s * .1, .6, .2], [s * .1, .52, .2], .05, L); b.sph(.035, s * .62, 1.24, -1.18, s > 0 ? RED : GRN, { seg: 8 });
      /* T-tail with a small plate at each end */
      const R = { x: 0, y: 2.86, z: -4.62, c: .4, t: .13 }, T = { x: s * .98, y: 2.86, z: -4.66, c: .36, t: .12 }; foil(b, [R, T], M); rib(foil, b, R, T, .45);
      cv(b, [[2.7, -4.6], [3.08, -4.74], [2.66, -4.92], [3.06, -5.0]].flatMap(([y, z]) => [[s * .96, y, z], [s * 1.0, y, z]]), M, { bv: .008 });
    });
    /* mast fairing: narrow box with the engine intake in front, cut off slanting at the back */
    const dg = [[.24, .22, .1, .3, 2.24, 3], [.1, .4, .24, .3, 2.26, 3.4], [-.1, .46, .3, .3, 2.26, 4], [-.9, .46, .27, .3, 2.26, 4], [-1.42, .42, .2, .3, 2.24, 4]]; hull(b, dg, M); b.box(.3, .16, .04, 0, 2.4, .16, HOLE, { rx: -.62, bevel: .01 }); b.sym(s => b.box(.02, .2, .26, s * .232, 2.36, -.42, HOLE, { bevel: .004 }));
    skin(b, dg, -.2, -1.34, HP - .72, HP + .72, 't', { d: .014 });
    /* engine: one short pipe under the root of the boom */
    lat(b, [[.17, .3], [.19, 0], [.185, -.22], [.155, -.24], [.14, -.06], [.001, -.06]], 0, 1.17, -1.72, GUNM, { seg: 18, crease: .6, rx: .12 });
    /* boom: the holder's colour round it, aerial on two posts, tail light */
    skin(b, fr, -2.95, -3.95, -.5, PI + .5, 't', { d: .012 }); for (const z of [-2.88, -4.02]) seam(b, fr, z, 0, TAU - .01); bar(b, [0, 1.98, -2.5], [0, 2.2, -2.54], .015, D, 5); bar(b, [-.16, 2.21, -2.55], [.16, 2.21, -2.55], .015, D, 5);
    /* swept fin above and below the boom, tail skid */
    cvm(b, [[.05, 1.78, -4.28], [.05, 1.78, -4.8], [.035, 2.86, -4.74], [.035, 2.86, -5.06]], M, { bv: .02 }); cvm(b, [[.045, 1.8, -4.3], [.045, 1.8, -4.76], [.03, 1.02, -4.58], [.03, 1.02, -4.74]], M, { bv: .015 }); b.tube([[0, 1.06, -4.64], [0, .82, -4.72], [0, .74, -4.84], [0, .8, -4.94]], .016, D, { seg: 5, n: 8 });
    /* sensor ball under the nose */
    b.box(.16, .12, .2, 0, .8, 1.5, D, { bevel: .02 }); b.sph(.15, 0, .66, 1.52, [0x151718, 0, 0, .4, 0, .25], { seg: 16 }); b.box(.12, .11, .02, 0, .66, 1.67, SENS, { bevel: .01 }); b.sph(.05, .3, .74, 1.36, [0xc8c4b0, 0, 0, .3, 0, .2], { seg: 8 });
    for (const s of [-1, 1]) bar(b, [s * .3, 2.22, .5], [s * .34, 2.44, .42], .008, D, 4);

    b.part('guns');
    /* attack kit: beam through the cabin floor, a six-barrelled gun inboard and a seven-tube pod outboard on each side */
    b.box(2.96, .07, .16, 0, 1.0, -.28, D, { bevel: .015 }); b.box(2.9, .05, .08, 0, .99, .02, D, { bevel: .01 });
    b.sym(s => {
      const X = s * .99, Y = .78, P = s * 1.42; bar(b, [s * .6, .74, -.12], [s * .98, .97, -.12], .025, D, 6);
      b.box(.05, .2, .3, X, .92, -.14, D, { bevel: .01 }); b.box(.16, .18, .42, X, Y, -.2, D, { bevel: .03 }); b.cyl(.09, .18, X, Y, .08, GUNM, { rx: HP, seg: 12 }); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; b.cyl(.015, .66, X + Math.cos(a) * .048, Y + Math.sin(a) * .048, .48, GUNM, { rx: HP, seg: 5 }); } for (const z of [.5, .72]) b.cyl(.068, .03, X, Y, z, D, { rx: HP, seg: 12 }); b.tube([[X, Y + .06, -.3], [s * .84, .98, -.42], [s * .66, 1.0, -.44]], .045, 'k', { seg: 6, n: 8 });
      b.box(.06, .16, .6, P, .93, -.2, D, { bevel: .01 }); lat(b, [[.001, -.78], [.09, -.76], [.125, -.62], [.125, .68], [.11, .72], [.001, .72]], P, .76, -.18, OLD, { seg: 16, crease: .7 }); for (let i = 0; i < 7; i++) { const a = i / 6 * TAU, q = i < 6 ? .074 : 0; b.cyl(.029, .03, P + Math.cos(a) * q, .76 + Math.sin(a) * q, .545, HOLE, { rx: HP, seg: 6 }); }
    });

    b.part('bench');
    /* assault kit: folding bench with a net under its edge, the rope arm over it */
    b.sym(s => {
      b.box(.62, .035, 1.86, s * 1.0, .98, -.12, D, { bevel: .01 }); b.box(.035, .06, 1.9, s * 1.32, .975, -.12, L, { bevel: .008 }); for (const z of [.52, -.12, -.76]) { b.box(.6, .02, .05, s * 1.0, 1.002, z, L, { bevel: 0 }); bar(b, [s * .56, .66, z], [s * 1.24, .95, z], .022, D, 6); }
      for (const z of [.14, -.42]) { bar(b, [s * .2, 2.42, z * .7 - .1], [s * 1.38, 2.42, -.14], .03, D, 6); } bar(b, [s * .6, 2.0, -.14], [s * 1.38, 2.4, -.14], .026, D, 6); b.box(.1, .12, .1, s * 1.4, 2.4, -.14, D, { bevel: .015 });
    });

    blades(b, 'rotor', 0, 2.8, 0, 4.17, 6, .19, [[.55, 1, 0], [.9, 1, 0], [.94, 1, 0], [1, .72, -.3, .08]], { hub: .2, mast: .42, tip: L, cap: 2, droop: .022, a0: .3, parent: 'body' });
    tailBlades(b, -.24, 1.68, -5.02, .74, 4, .13, -1, { angs: [0, 1.05, PI, PI + 1.05] });
    b.meta.muzzle = [.99, .78, .85]; b.meta.muzzle2 = [-.99, .78, .85]; b.meta.muzzleB = [1.42, .76, .56]; b.meta.mh = 3;
    b.meta.seats = [[-.93, 1.14, .42], [.93, 1.14, .42], [-.93, 1.14, -.62], [.93, 1.14, -.62]]; b.meta.doors = [[1.4, 2.34, -.14], [-1.4, 2.34, -.14]]; b.meta.man = .95; grow(b, .9);
  },
  /* MH-47G: the Chinook with tanks half as high as its body, front wheels a metre further forward, a probe reaching six metres
     past the front rotor on the right and a radar pod on the left. Lengths off a side view, widths off one from the front. */
  mh47g(b) {
    const tank = s => {
      b.loft([[4.95, .24, 1.0, 1.5, 1.5], [4.8, .62, .84, 1.72, 1.62], [4.5, .94, .7, 1.88, 1.74], [4.0, 1.12, .62, 1.94, 1.79], [-3.5, 1.12, .62, 1.94, 1.79], [-4.2, .94, .7, 1.88, 1.7], [-4.9, .56, .86, 1.72, 1.5], [-5.3, .24, 1.0, 1.55, 1.34]].map(([z, w, y0, y1, x]) => ({ at: z, pts: S.rr(w, y1 - y0, Math.min(.42, w * .46), (y0 + y1) / 2, s * x) })), 0, 0, 0, M, { crease: 1 });
      for (const z of [3.7, 1.3, -1.1, -3.3]) b.box(.02, .8, .025, s * 2.352, 1.28, z, D, { bevel: 0 }); b.cyl(.09, .02, s * 2.35, 1.5, 2.6, D, { rz: HP, seg: 10 });
    };
    chinook(b, { col: M, col2: D, tip: L, long: 1, fat: tank });
    lat(b, [[.001, 0], [.15, 0], [.16, .12], [.16, 3.3], [.12, 3.4], [.09, 3.44], [.09, 6.5], [.125, 6.54], [.125, 6.78], [.07, 6.88], [.05, 7.06], [.001, 7.08]], -1.7, 1.2, 5.0, M, { seg: 16, crease: .6 }); for (const z of [5.3, 6.3]) bar(b, [-1.1, 1.3, z], [-1.62, 1.22, z], .06, D, 7);
    lat(b, [[.001, 1.95], [.16, 1.9], [.27, 1.72], [.31, 1.45], [.31, .2], [.24, 0], [.001, 0]], 1.52, 1.22, 5.0, M, { seg: 18, crease: .7 }); bar(b, [1.1, 1.34, 5.9], [1.4, 1.26, 5.9], .09, D, 7);
    b.box(.3, .16, .3, 0, 1.0, 7.0, D, { bevel: .03 }); b.sph(.21, 0, .8, 7.02, [0x151718, 0, 0, .4, 0, .25], { seg: 18 }); b.box(.16, .15, .02, 0, .8, 7.225, SENS, { bevel: .01 });
    /* hoist over the right-hand door, warning sensors on the front mast */
    for (const y of [2.5, 2.95]) bar(b, [-1.05, y, 5.3], [-1.9, 2.98, 5.3], .035, D, 5); lat(b, [[.001, -.2], [.15, -.18], [.15, .18], [.001, .2]], -1.92, 2.92, 5.3, D, { seg: 12 }); b.sym(s => { b.sph(.1, s * .3, 3.02, 6.62, SENS, { seg: 9 }); b.sph(.08, s * .42, 3.36, 6.45, SENS, { seg: 9 }); });
    b.meta.exhaust = [[1.28, 3.47, -6.2], [-1.28, 3.47, -6.2]]; b.meta.doors = [[.45, 1.1, -7.0], [-.45, 1.1, -7.0]]; grow(b, .55, -.65);
  },
});
