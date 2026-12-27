/* Western ground machines shown or announced for about 2030, each fielded by one general. Real metres, right is -X. */
import { HP } from '../util.js';
import { RUB } from './common.js';
import { TANK } from './armor.js';
import { P2, P3, LAMP, GUNM, HOLE, SENS, OPT, lat, cv, cvm, cv2, gear, tail, eye, bar, grille, groove, groove2, bolts, whip, jerry, road, cannon, plain, grow, M_TANK } from './west_kit.js';

Object.assign(TANK, {
  /* M1E3 after the pre-prototype shown on 12 December 2026 (right side and front quarter) and the one of January 2026 (left side): the
     Abrams' seven wheels and rear drive kept, the crew in a raised armoured box in the bow, a tail stepped up over the hybrid drive, and a
     narrow uncrewed turret with a separate square magazine hung behind it. The tail plate and the roof hatches are assumed. */
  m1e3(b) {
    gear(b, { x: 1.46, tw: .635, wheels: [-2.285, -1.54, -.795, -.05, .695, 1.44, 2.21], r: .33, zf: 3.1, zr: -3.42, yf: .8, yr: .76, rf: .3, rr: .33, drive: -1 });
    /* tub, long sponsons, tail step */
    cvm(b, [[1.1, .48, -3.3], [1.1, .48, 3.0], [1.1, .74, -3.8], [1.1, 1.4, -3.9], [1.1, 1.4, 3.1], [1.1, .7, 3.3]], 'p', { bv: .03 });
    cvm(b, [[1.75, 1.08, -3.92], [1.75, 1.42, -3.94], [1.56, 1.5, -3.94], [1.75, 1.08, 2.5], [1.75, 1.4, 1.75], [1.56, 1.5, 1.6], [1.1, 1.5, 2.2], [1.1, 1.1, 3.2]], 'p', { bv: .03 });
    cvm(b, [[1.74, 1.4, -3.94], [1.74, 1.4, -1.9], [1.7, 1.74, -3.96], [1.7, 1.74, -2.72], [1.58, 1.8, -3.96], [1.58, 1.8, -2.75], [1.58, 1.54, -1.98]], 'p', { bv: .03 });
    /* crew box: broad flat glacis falling to an upright bow, its shoulders folded down to the fenders */
    cvm(b, [[1.18, 1.44, 1.5], [1.06, 1.66, 1.62], [.98, 1.4, 3.86], [1.1, 1.3, 3.84], [1.3, 1.44, 2.3], [1.12, 1.12, 3.98], [1.12, .9, 3.9], [1.3, 1.2, 2.6]], 'p', { bv: .025 });
    cvm(b, [[1.13, 1.39, 3.9], [1.15, 1.16, 4.04], [1.13, 1.37, 3.6], [1.13, 1.1, 3.6], [1.15, 1.12, 4.0]], 'p', { bv: .02 }); cvm(b, [[1.15, 1.13, 4.03], [1.08, .54, 3.62], [1.15, 1.1, 3.6], [1.08, .54, 3.3]], P2, { bv: .02 }); groove(b, [[-1.13, 1.145, 4.05], [1.13, 1.145, 4.05]]); bolts(b, [-.95, 1.19, 4.035], [.95, 1.19, 4.035], 9, .012);
    /* lamps either side and the cameras between them, sunk in the bow band */
    const bow = (x, w, h, c, k = 0, dy = 0) => b.box(w, h, .03, x, 1.285 + dy, 3.985 + k, c, { rx: -.52, bevel: 0 });
    for (const x of [-.78, .78]) { bow(x, .5, .17, HOLE); for (const q of [-.13, .13]) for (const [i, j] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) bow(x + q + i * .045, .06, .05, LAMP, .012 - j * .016, j * .034); } bow(0, .74, .17, HOLE); for (const x of [-.2, .2]) { bow(x, .2, .13, P3, .008); for (const j of [-.03, .03]) b.cyl(.028, .03, x + .03, 1.29 + j, 4.0 - j * .5, SENS, { rx: HP - .52, seg: 10 }); }
    /* three flush crew hatches, seams and lifting points on the glacis */
    for (const x of [-.66, 0, .66]) { cv(b, [[-.27, -.02, -.36], [.27, -.02, -.36], [-.27, -.02, .3], [.27, -.02, .3], [-.25, .035, -.34], [.25, .035, -.34], [-.25, .035, .28], [.25, .035, .28]].map(([u, v, w]) => [x + u, 1.612 - (w + .42) * .118 + v, 2.42 + w]), x ? 'p' : P2, { bv: .01 }); for (const q of [-.12, .12]) b.box(.16, .055, .07, x + q, 1.585, 2.84, SENS, { rx: .12, bevel: .008 }); }
    b.sym(s => {
      /* sagging mudguards round the idler, tow eyes on thick lugs */
      cv(b, [[1.38, 2.6], [1.3, 3.2], [1.18, 3.5], [.98, 3.66], [.98, 3.56], [1.1, 2.6]].flatMap(([y, z]) => [[s * 1.1, y + .02, z + .1], [s * 1.84, y - .03, z]]), 'p', { bv: .03 }); b.box(.7, .1, .03, s * 1.47, .95, 3.62, 'k', { rx: .2, bevel: 0 });
      cv(b, [[1.2, 3.98], [1.24, 4.16], [1.14, 4.24], [.8, 4.0], [.68, 3.74]].flatMap(([y, z]) => [[s * 1.02, y, z], [s * 1.09, y, z]]), 'p', { bv: .012 }); b.torus(.075, .03, s * 1.055, 1.13, 4.17, 'p', { ry: HP, seg: 12 }); eye(b, s * .86, 1.0, 4.02, { r: .1, t: .034, ry: .4 }); b.box(.09, .2, .1, s * .92, .5, 3.4, 'p', { bevel: .02 });
      /* skirt: flat plates hinged along the top, the front one a long wedge */
      const P = [[1.05, .27], [.25, -.38], [-.4, -1.26], [-1.28, -1.86], [-1.88, -3.02]]; cv(b, [[1.38, 1.07], [1.38, 1.85], [1.25, 3.42], [1.1, 3.5], [.6, 3.1], [.62, 1.07]].flatMap(([y, z]) => [[s * 1.76, y, z], [s * 1.84, y, z]]), 'p', { bv: .015 });
      P.forEach(([z0, z1], i) => { cv(b, [[1.38, z0], [1.38, z1], [.62, z0], [.62, z1]].flatMap(([y, z]) => [[s * 1.76, y, z], [s * 1.82, y, z]]), i % 2 ? 'p' : P2, { bv: .012 }); b.box(.05, .07, .16, s * 1.83, 1.39, (z0 + z1) / 2, 'd', { bevel: .01 }); }); cv(b, [[1.38, -3.04], [1.38, -3.94], [1.12, -3.94], [1.12, -3.36], [.62, -3.04]].flatMap(([y, z]) => [[s * 1.76, y, z], [s * 1.81, y, z]]), P2, { bv: .01 });
      /* drive deck: long grilles inside the raised tail */
      grille(b, 1.2, .86, s * .74, 1.8, -3.36, 7); tail(b, s * 1.5, 1.6, -3.99); b.cyl(.12, .1, s * 1.36, 1.3, -3.98, 'd', { rx: HP, seg: 14 }); b.box(.62, .5, .025, s * 1.46, .84, -3.86, 'k'); b.box(.2, .16, .2, s * 1.6, 1.52, .62, 'p', { bevel: .03 });
    });
    grille(b, 1.5, .5, 0, 1.55, -2.3, 4); b.box(2.1, .34, .05, 0, 1.5, -3.96, HOLE); for (let i = 0; i < 5; i++) b.box(2.06, .03, .07, 0, 1.37 + i * .065, -3.985, i % 2 ? P2 : 'p', { rx: -.5 });

    /* turret: flat raked cheeks either side of a deep gun slot, sides falling back, the rear edge cut on a slant */
    b.part('turret', [0, 1.6, 0]); lat(b, [[1.06, 0], [1.1, .1], [.9, .1], [.9, 0]], 0, 1.56, 0, 'd', { axis: 'y', seg: 28 });
    cv2(b, [[.42, 1.78, 2.28], [.5, 1.68, 2.0], [1.34, 1.66, 1.0], [1.52, 1.78, 1.02], [1.52, 1.76, -.96], [1.36, 1.66, -.94], [.42, 2.24, 2.18], [.5, 2.34, 1.86], [1.12, 2.4, .72], [1.22, 2.34, .78], [1.22, 2.46, -.42], [1.12, 2.5, -.44], [.42, 2.46, .6], [.42, 2.5, -.44], [.42, 1.66, -.94]], 'p', { bv: .03 });
    cvm(b, [[.44, 1.66, 1.5], [.44, 2.26, 1.46], [.44, 2.47, .6], [.44, 2.5, -.44], [.44, 1.66, -.9]], P2, { bv: .015 }); groove2(b, [[1.12, 2.405, .7], [1.12, 2.505, -.42]]);
    /* magazine: square box standing clear behind, blow-off panels in the side colour between two drilled rails */
    cvm(b, [[1.2, 1.84, -.6], [1.2, 1.9, -2.5], [1.24, 2.44, -.5], [1.24, 2.44, -2.6], [1.1, 2.54, -.46], [1.1, 2.54, -2.36], [1.08, 1.8, -.8], [1.08, 1.86, -2.44]], 'p', { bv: .035 }); b.box(2.0, .5, .06, 0, 2.16, -2.57, P2, { bevel: .02 }); b.box(.03, .5, .05, 0, 2.16, -2.6, HOLE); for (const y of [2.0, 2.32]) for (const x of [-.94, .94]) b.box(.14, .06, .05, x, y, -2.61, 'd', { bevel: .01 });
    for (const x of [-.47, .47]) b.box(.86, .03, 1.42, x, 2.55, -1.4, 't', { bevel: .01 }); b.sym(s => { b.box(.05, .12, 1.8, s * .99, 2.6, -1.36, 'p', { bevel: .008 }); for (let i = 0; i < 9; i++) b.cyl(.026, .06, s * .99, 2.615, -2.16 + i * .2, HOLE, { rz: HP, seg: 8 }); });
    /* flank rails, spare wheel, track links and a water can on the right; bins on the left */
    b.sym(s => { const x = (y, z) => s * (1.56 - (y - 1.78) * .46 + .035); for (const z of [.48, -.1, -.7]) { cv(b, [[1.8, z + .02], [1.8, z - .03], [2.36, z + .02], [2.36, z - .03]].flatMap(([y, w]) => [[x(y) - s * .05, y, w], [x(y) + s * .05, y, w]]), P3, { bv: .006 }); } for (const y of [1.92, 2.1, 2.27]) bar(b, [x(y) + s * .03, y, .62], [x(y) + s * .03, y + .02, -.78], .016, 'd', 5); });
    road(b, -1.36, 2.12, -1.42, .33, .16, -1, P2); for (const y of [2.0, 2.16, 2.32]) for (let i = 0; i < 2; i++) { b.box(.1, .12, .3, -1.29, y, -1.96 - i * .33, 'd', { bevel: .02 }); b.box(.05, .05, .2, -1.36, y, -1.96 - i * .33, RUB, { bevel: .01 }); } jerry(b, -1.38, 1.98, -.98, 0xb58a6a, { rx: -.2 });
    for (const [z, l] of [[-.95, .7], [-1.7, .7], [-2.28, .36]]) { b.box(.26, .42, l, 1.34, 2.16, z, z < -1 && z > -2 ? P2 : 'p', { bevel: .025 }); b.box(.27, .015, l + .01, 1.34, 2.28, z, 'k'); }
    /* roof right: armoured equipment box; left of centre the remote mount with its grenade launcher, missile tube and feed arch */
    cv(b, [[-1.02, 2.4, .02], [-.4, 2.42, .02], [-1.02, 2.4, .86], [-.4, 2.42, .86], [-1.0, 2.76, .02], [-.42, 2.76, .02], [-1.0, 2.74, .78], [-.42, 2.74, .78]], 'p', { bv: .02 }); b.box(.44, .2, .02, -.71, 2.58, .84, HOLE, { rx: -.14 }); b.box(.62, .02, .82, -.71, 2.775, .4, P2, { bevel: .006 });
    const Y = 2.46, X = .42, Z = .72; lat(b, [[.001, 0], [.3, 0], [.3, .06], [.2, .1], [.18, .22], [.001, .22]], X, Y, Z, 'p', { axis: 'y', seg: 20 }); b.box(.44, .1, .36, X, Y + .26, Z, 'd', { bevel: .02 }); for (const s of [-1, 1]) b.box(.07, .34, .32, X + s * .23, Y + .42, Z, P2, { bevel: .02 });
    b.box(.2, .2, .5, X, Y + .5, Z - .02, GUNM, { bevel: .03 }); lat(b, [[.001, 0], [.055, 0], [.055, .14], [.036, .16], [.036, .5], [.05, .52], [.05, .6], [.024, .6]], X, Y + .5, Z + .22, GUNM, { seg: 10, crease: .5 }); b.box(.3, .28, .42, X + .44, Y + .42, Z - .02, 'd', { bevel: .03 }); b.torus(.2, .045, X + .24, Y + .58, Z - .02, 'k', { seg: 14, ry: .12 });
    lat(b, [[.001, -.42], [.085, -.42], [.1, -.36], [.075, -.32], [.075, .4], [.1, .44], [.1, .5], [.001, .5]], X - .34, Y + .66, Z - .06, 0x3f4a38, { seg: 12, crease: .5 }); b.box(.2, .26, .3, X - .36, Y + .42, Z + .06, 'd', { bevel: .025 }); b.box(.13, .1, .02, X - .36, Y + .44, Z + .22, SENS);
    /* panoramic sight over the gun, mast camera, stub aerials */
    lat(b, [[.001, 0], [.17, 0], [.15, .08], [.13, .12], [.001, .12]], .12, 2.36, 1.44, 'd', { axis: 'y', seg: 16 }); cv(b, [[-.19, 0, -.16], [.19, 0, -.16], [-.19, 0, .17], [.19, 0, .17], [-.19, .3, -.15], [.19, .3, -.15], [-.19, .32, .15], [.19, .32, .15], [-.14, .4, -.08], [.14, .4, -.08], [-.14, .4, .1], [.14, .4, .1]].map(([x, y, z]) => [x + .12, y + 2.47, z + 1.44]), P2, { bv: .02 }); b.box(.26, .19, .02, .12, 2.68, 1.612, SENS, { bevel: .006 }); b.box(.2, .05, .02, .12, 2.53, 1.617, OPT, { bevel: .004 });
    b.cyl(.05, .42, -.98, 2.74, -.52, 'p', { seg: 10 }); lat(b, [[.001, -.2], [.06, -.2], [.07, -.1], [.055, 0], [.06, .16], [.09, .18], [.09, .24], [.001, .24]], -.98, 2.98, -.46, 'd', { seg: 12, crease: .5 }); for (const [x, z, h] of [[-.72, -.6, .3], [.98, -.6, .3]]) { b.box(.15, .24, .15, x, 2.62, z, 'd', { bevel: .02 }); b.cyl(.032, h, x, 2.74 + h / 2, z, 'k', { seg: 8 }); } whip(b, 1.04, 2.54, -2.3, 1.7); whip(b, -1.04, 2.54, -2.3, 1.3);
    b.sym(s => { b.box(.2, .18, .06, s * .8, 2.18, 1.72, P2, { rx: -.3, ry: s * .72, bevel: .015 }); b.cyl(.03, .02, s * .82, 2.18, 1.76, SENS, { rx: HP, ry: s * .72, seg: 10 }); });
    /* 120 mm gun in its narrow shroud, a fat bore evacuator, muzzle reference sight on top */
    b.part('barrel', [0, 2.0, 1.2], 'turret'); cvm(b, [[.36, 1.76, 1.3], [.36, 2.3, 1.3], [.2, 1.84, 2.26], [.2, 2.18, 2.2], [.36, 1.76, 1.8], [.36, 2.28, 1.7]], P2, { bv: .04 }); cannon(b, .086, 3.72, 2.0, 2.1, { evac: .42, sleeves: 2 }); b.box(.12, .08, .16, 0, 2.13, 5.66, GUNM, { bevel: .015 }); b.cyl(.035, .56, -.26, 2.2, 2.3, 'd', { rx: HP, seg: 8 });
    b.meta.muzzle2 = [X, Y + .5, Z + .82]; b.meta.mh = 3.6; plain(b, 0x858a63); grow(b, M_TANK);
  },
});
