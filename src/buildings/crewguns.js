/* Crew-served guns at life size, like the men who serve them; thin parts drawn a shade thick so they read. Muzzle at +z,
   pintle on the y axis. The tripod goes into the current part, the gun into 'barrel' under 'turret'. */
import { HP, PI, TAU } from '../util.js';
import { flat, S2, bx, chunk, plate, rod } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';

const GM = [0x26282a, 0, 0, .55, 0, .42], GM2 = [0x3a3d3f, 0, 0, .5, 0, .45], PARK = [0x34383a, 0, 0, .35, 0, .6], POLY = flat(0x1b1c1d, .75, 0), CAN = flat(0x4b5338, .65, .15), CANB = flat(0x4a3b30, .6, .15), BRASS = [0xb8924a, 0, 0, .6, 0, .35], TIP = [0x8a4a30, 0, 0, .4, 0, .4], RUB = flat(0x141414, .85, 0);
/* belt of linked rounds along points, each lying across the gun */
export const belt = (b, pts, n, len, r) => { for (let i = 0; i < n; i++) { const u = i / (n - 1) * (pts.length - 1), k = Math.min(pts.length - 2, Math.floor(u)), f = u - k, p = pts[k].map((v, j) => v + (pts[k + 1][j] - v) * f); b.cyl(r, len * .62, p[0], p[1], p[2] - len * .16, BRASS, { rx: HP, seg: 5 }); b.cyl(r * .6, len * .4, p[0], p[1], p[2] + len * .32, TIP, { rx: HP, seg: 5, rt: .2 }); } };
export const ammoCan = (b, w, h, d, col, open) => { b.box(w, h, d, 0, h / 2, 0, col, { bevel: .008 }); if (open) { b.box(w - .02, .01, d - .02, 0, h, 0, RUB, { bevel: 0 }); b.box(w, .012, d, w * .5 + .02, h - .02, 0, col, { rz: -1.1, bevel: 0 }); } else { b.box(w + .012, .02, d + .012, 0, h - .012, 0, col, { bevel: .004 }); rod(b, [0, h + .02, -d * .3], [0, h + .02, d * .3], .012, .02, RUB); } b.box(w * .7, h * .28, .004, 0, h * .55, d / 2 + .002, [0xc9b04a, 0, 0, 0, 0, .7], { bevel: 0 }); };

/* M3 tripod: short front leg, two long trailing legs joined by the traversing bar; bore line .46 m up */
export function m3tripod(b, y = 0) {
  const shoe = (x, z, a) => b.at(x, y, z, a, () => { bx(b, .09, .018, .13, 0, .012, .02, PARK, .004); plate(b, [[-.02, 0], [.05, 0], [.02, .07], [-.02, .07]], -.018, .018, PARK, .003); });
  b.cyl(.04, .1, 0, y + .29, 0, PARK, { seg: 12 }); chunk(b, [[-.05, y + .2, -.11], [.05, y + .2, -.11], [-.05, y + .27, -.11], [.05, y + .27, -.11], [-.035, y + .22, .1], [.035, y + .22, .1], [-.035, y + .28, .1], [.035, y + .28, .1]], PARK, .008);
  bar(b, [0, y + .25, .06], [0, y + .05, .5], .026, PARK, 8); shoe(0, .52, 0); b.cyl(.045, .1, 0, y + .235, .1, GM2, { rz: HP, seg: 10 }); S2(s => { bar(b, [s * .035, y + .24, -.06], [s * .43, y + .045, -.78], .026, PARK, 8); b.cyl(.033, .05, s * .24, y + .138, -.43, GM2, { rx: HP, seg: 8 }); shoe(s * .435, -.79, PI + s * .5); }); rod(b, [-.29, y + .13, -.51], [.29, y + .13, -.51], .03, .022, GM2);
}
/* M2HB: 1.65 m overall, perforated barrel support, spade grips, can and belt on the left */
export function m2hb(b, y = 0) {
  const Y = y + .46; b.part('barrel', [0, Y, 0], 'turret'); b.at(0, Y, 0, 0, () => {
    plate(b, [[-.13, -.16], [.05, -.16], [.1, -.06], [.06, -.03], [-.16, -.03]], -.07, -.052, GM2, .004); plate(b, [[-.13, -.16], [.05, -.16], [.1, -.06], [.06, -.03], [-.16, -.03]], .052, .07, GM2, .004); b.box(.13, .03, .12, 0, -.155, -.03, GM2, { bevel: .004 }); b.cyl(.016, .17, 0, -.07, .06, GM, { rz: HP, seg: 6 });
    bx(b, .086, .135, .56, 0, 0, -.18, GM, .006); bx(b, .1, .03, .34, 0, .075, -.12, GM, .008); bx(b, .07, .016, .18, 0, .072, -.37, GM, .004); b.box(.03, .05, .03, 0, .1, -.34, GM, { bevel: .004 }); b.box(.05, .07, .012, 0, .105, -.36, GM, { bevel: 0 }); S2(s => { for (let i = 0; i < 6; i++) b.cyl(.007, .006, s * .046, -.05, -.42 + i * .09, GM2, { rz: HP, seg: 5 }); }); b.box(.03, .03, .14, -.055, .01, -.24, GM2, { bevel: .004 }); b.cyl(.012, .06, -.085, .01, -.2, GM2, { rz: HP, seg: 6 }); b.box(.02, .06, .02, 0, .115, .085, GM, { bevel: 0 });
    b.lathe([[.001, .1], [.042, .1], [.042, .29], [.036, .3], [.036, .32], [.027, .33], [.024, .6], [.021, 1.0], [.028, 1.01], [.028, 1.04], [.01, 1.04]], 0, .012, 0, GM, { seg: 12, crease: .4 }); for (let i = 0; i < 4; i++) for (let k = 0; k < 6; k++) { const a = k * PI / 3 + (i % 2) * PI / 6; b.at(0, .012, .135 + i * .042, [0, 0, a], () => b.cyl(.012, .003, .0415, 0, 0, RUB, { rz: HP, seg: 6 })); }
    /* back plate, spade grips and butterfly */
    b.box(.1, .15, .03, 0, 0, -.47, GM2, { bevel: .006 }); S2(s => { b.box(.018, .03, .1, s * .07, .055, -.52, GM2, { bevel: 0 }); b.box(.018, .03, .1, s * .07, -.055, -.52, GM2, { bevel: 0 }); b.cyl(.017, .115, s * .07, 0, -.575, POLY, { seg: 8 }); }); b.box(.09, .035, .014, 0, 0, -.52, GM2, { bevel: .003 });
    /* elevating screw down to the traversing bar */
    b.cyl(.012, .26, 0, -.19, -.42, GM2, { seg: 6 }); b.cyl(.034, .02, 0, -.2, -.42, GM2, { seg: 10 }); b.box(.06, .05, .05, 0, -.32, -.45, GM2, { bevel: .006 });
    b.at(.15, -.17, .0, 0, () => { b.box(.03, .02, .28, -.06, .02, 0, GM2, { bevel: 0 }); ammoCan(b, .15, .19, .3, CAN, 1); }); belt(b, [[.045, .035, -.02], [.1, .07, -.02], [.155, .05, -.02], [.16, -.02, -.02]], 9, .13, .0125);
  });
  b.meta.muzzle = [0, Y + .012, 1.06];
}

/* L4A1 / M192: three splayed legs, pintle cradle, traverse drum on the side; bore line y + .4 */
export function lowtripod(b, y, col = GM, r = .5) { for (const [k, a] of [[0, .62], [1, -.62], [2, PI]]) b.at(0, 0, 0, a, () => { bar(b, [0, y + .25, .05], [0, y + .03, r], .02, col, 8); bar(b, [0, y + .235, .09], [0, y + .1, .34], .028, col, 8); b.lathe([[.001, 0], [.055, 0], [.055, .012], [.02, .03], [.001, .034]], 0, y, r + .01, col, { axis: 'y', seg: 10 }); bx(b, .05, .06, .06, 0, y + .255, .05, col, .006); }); b.cyl(.036, .13, 0, y + .27, 0, col, { seg: 12 }); }
/* FN MAG family, 1.23 m: L7A2 for the UK (butt off, C2 sight up on its post), M240B for the US (butt, heat shield, optic) */
export function mag(b, y, us) {
  const Y = y + .4; b.part('barrel', [0, Y, 0], 'turret'); b.at(0, Y, 0, 0, () => {
    b.cyl(.05, .035, 0, -.115, 0, GM2, { seg: 12 }); bx(b, .1, .03, .34, 0, -.09, -.03, GM2, .006); S2(s => b.box(.012, .06, .3, s * .046, -.06, -.03, GM2, { bevel: 0 })); b.cyl(.05, .035, .085, -.11, -.12, GM2, { rz: HP, seg: 14 }); b.cyl(.012, .16, 0, -.2, -.2, GM2, { seg: 6 });
    bx(b, .066, .095, .42, 0, .0, -.12, GM, .006); bx(b, .076, .028, .22, 0, .06, -.05, GM, .006); bx(b, .1, .02, .1, .02, .035, .02, GM, .004); bx(b, .05, .02, .1, 0, .058, -.24, GM, .004); plate(b, [[-.235, -.045], [-.18, -.045], [-.205, -.165], [-.25, -.155]], -.017, .017, POLY, .004); b.box(.01, .012, .08, 0, -.075, -.15, GM, { bevel: 0 }); b.cyl(.01, .07, -.06, .0, -.2, GM2, { rz: HP, seg: 6 });
    b.lathe([[.001, .08], [.021, .08], [.021, .3], [.017, .32], [.016, .6], [.024, .61], [.024, .69], [.019, .7], [.009, .7]], 0, .022, 0, GM, { seg: 10, crease: .5 }); b.cyl(.016, .36, 0, -.03, .27, GM, { rx: HP, seg: 8 }); b.box(.035, .08, .03, 0, 0, .44, GM, { bevel: .004 }); b.box(.012, .06, .02, 0, .07, .57, GM, { bevel: 0 }); b.box(.026, .02, .03, 0, .095, .57, GM, { bevel: 0 });
    bar(b, [0, .05, .12], [-.03, .12, .13], .008, GM2, 6); bar(b, [-.03, .12, .08], [-.03, .12, .22], .017, POLY, 8); S2(s => bar(b, [s * .03, -.055, .43], [s * .026, -.06, .12], .011, GM2, 6));
    if (us) { bx(b, .06, .045, .24, 0, .048, .26, PARK, .008); S2(s => bx(b, .014, .06, .2, s * .035, -.01, .2, PARK, .004)); plate(b, [[-.33, .035], [-.33, -.03], [-.56, -.09], [-.575, -.08], [-.575, .035]], -.022, .022, POLY, .006); b.cyl(.026, .16, 0, .115, -.08, POLY, { rx: HP, seg: 10 }); b.cyl(.033, .04, 0, .115, .01, POLY, { rx: HP, seg: 10 }); b.box(.03, .03, .1, 0, .085, -.08, GM, { bevel: 0 }); }
    else { bx(b, .055, .075, .06, 0, 0, -.35, POLY, .012); bx(b, .045, .09, .06, .062, .04, -.1, PARK, .006); b.cyl(.02, .16, .062, .15, -.1, PARK, { seg: 8 }); b.cyl(.03, .05, .062, .25, -.1, PARK, { rx: HP, seg: 10 }); b.cyl(.024, .06, .062, .255, -.14, RUB, { rx: HP, seg: 8 }); }
  });
  b.meta.muzzle = [0, Y + .022, .72];
}
/* DShKM on its tall tripod: 1.63 m gun, 1.07 m finned barrel, bore 1.36 m up; the head stands on three tube legs */
export function dshkTripod(b, y = 0) {
  b.cyl(.075, .05, 0, y + 1.05, 0, PARK, { seg: 12 }); b.cyl(.05, .12, 0, y + .97, 0, PARK, { seg: 10 }); for (const a of [.0, TAU / 3, -TAU / 3]) b.at(0, 0, 0, a + PI, () => { bar(b, [0, y + 1.0, .04], [0, y + .5, .36], .031, PARK, 8); bar(b, [0, y + .52, .345], [0, y + .03, .66], .024, GM2, 8); b.cyl(.038, .05, 0, y + .51, .352, GM2, { rx: .57, seg: 8 }); bx(b, .09, .035, .11, 0, y + .02, .67, PARK, .006); bx(b, .06, .09, .08, 0, y + .99, .05, PARK, .01); });
}
/* its finned barrel, gas tube below, sight post, round muzzle brake; reaches 1.07 m from the feed */
export function dshkBarrel(b) {
  const F = [[.001, -.02], [.034, -.02]]; for (let i = 0; i < 13; i++) { const z = .0 + i * .046; F.push([.04, z], [.04, z + .024], [.031, z + .026], [.031, z + .044]); } F.push([.03, .6], [.022, .64], [.019, .93], [.026, .935], [.05, .95], [.054, .985], [.052, 1.04], [.034, 1.07], [.008, 1.07]);
  b.lathe(F, 0, .02, 0, GM, { seg: 10, crease: .4 }); b.cyl(.017, .62, 0, -.04, .32, GM, { rx: HP, seg: 8 }); b.cyl(.024, .07, 0, -.04, .62, GM2, { rx: HP, seg: 8 }); for (const z of [.36, .6]) b.box(.04, .08, .03, 0, -.01, z, GM2, { bevel: .004 });
  b.cyl(.03, .05, 0, .02, .69, GM2, { rx: HP, seg: 8 }); b.box(.018, .1, .03, 0, .09, .69, GM, { bevel: 0 }); b.box(.034, .05, .03, 0, .15, .69, GM, { bevel: .003 });
}
export function dshkm(b, y = 0) {
  const Y = y + 1.36; b.part('barrel', [0, Y, 0], 'turret'); b.at(0, Y, 0, 0, () => {
    /* cradle: fork on the pintle and the curved elevating plates */
    b.cyl(.062, .08, 0, -.24, 0, PARK, { seg: 12 }); S2(s => plate(b, [[-.2, -.07], [.1, -.07], [.09, -.13], [.03, -.21], [-.06, -.21], [-.17, -.14]], s * .06 - .007, s * .06 + .007, PARK, .003)); b.box(.13, .03, .1, 0, -.205, -.01, PARK, { bevel: .004 }); b.cyl(.02, .16, 0, -.09, .0, GM2, { rz: HP, seg: 8 }); b.tube([[-.075, -.12, -.12], [-.1, -.22, -.14], [-.1, -.32, -.09]], .009, GM2, { seg: 5 });
    /* receiver, domed feed cover, rear sight ladder, twin spade grips */
    bx(b, .1, .1, .44, 0, -.02, -.24, GM, .008); bx(b, .13, .07, .2, 0, .05, -.13, GM2, .018); b.cyl(.05, .13, 0, .05, -.05, GM2, { rz: HP, seg: 10 }); bx(b, .07, .04, .16, 0, -.085, -.3, GM, .006); b.box(.05, .014, .1, 0, .062, -.3, GM, { bevel: 0 }); S2(s => b.box(.007, .13, .012, s * .02, .12, -.27, GM, { bevel: 0 })); b.box(.05, .012, .012, 0, .185, -.27, GM, { bevel: 0 });
    b.box(.13, .05, .03, 0, 0, -.47, GM2, { bevel: .005 }); S2(s => { bar(b, [s * .06, .03, -.47], [s * .065, .035, -.545], .011, GM2, 6); bar(b, [s * .06, -.055, -.47], [s * .065, -.06, -.545], .011, GM2, 6); b.cyl(.018, .11, s * .065, -.012, -.545, POLY, { seg: 8 }); });
    dshkBarrel(b);
    /* fifty-round can on the left, belt over the lip */
    b.at(.2, -.17, -.13, 0, () => { b.box(.1, .02, .1, -.1, .05, 0, GM2, { bevel: 0 }); ammoCan(b, .15, .2, .33, CAN, 1); }); belt(b, [[.06, .04, -.13], [.12, .075, -.13], [.18, .06, -.13], [.2, .0, -.13]], 8, .15, .013);
  });
  b.meta.muzzle = [0, Y + .02, 1.09];
}
