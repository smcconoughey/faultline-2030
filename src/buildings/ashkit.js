/* Real hardware found about an Ashfall base, in metres: twin 23 mm gun, one-way drones with their trolleys and tilting launch box, heavy six-rotor bomber, 500 kg bomb. Nose and muzzle +z. */
import { HP, PI, TAU } from '../util.js';
import { flat, S2, bx, plate } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';
import { rider } from '../units/people.js';

const GM = [0x26282a, 0, 0, .55, 0, .42], ZP = flat(0x6d6a45, .7, .1), ZD = flat(0x55533a, .72, .1), RUB = flat(0x1a1a1a, .9, 0), SKN = flat(0xc3bda8, .6, .05), SKD = flat(0x8f8a78, .65, .05), BLK = flat(0x1e2022, .6, .15), CARB = flat(0x25282b, .5, .1), OL = flat(0x4c5238, .65, .1), RST = flat(0x6e4a38, .8, .1), CNV = flat(0x6f7264, .95, 0), IRN = flat(0x3b3f42, .6, .3), RED = flat(0xb3261e, .4, .1);

/* plate lying flat, given as x, z points */
const plate2 = (b, p, y0, y1, col) => b.extUp(p, y1 - y0, 0, y0, 0, col, { bevel: 0 });

/* plain road wheel, axle along x, dished side outward */
const wheel = (b, x, y, z, r, w, hub, s = Math.sign(x) || 1) => { b.lathe([[r * .55, -w / 2], [r * .9, -w / 2], [r, -w * .36], [r, w * .36], [r * .9, w / 2], [r * .55, w / 2]], x, y, z, RUB, { axis: 'x', seg: 16, crease: .6 }); b.cyl(r * .57, w * .6, x + s * w * .08, y, z, hub, { rz: HP, seg: 14 }); b.cyl(r * .2, w * .3, x + s * w * .34, y, z, hub, { rz: HP, seg: 8 }); };
/* ZU-23-2 dug in: carriage on three jacks with its wheels folded out flat, 2.88 m across; twin 2.01 m barrels with cone flash hiders, both cans rising with the guns */
export function zu23(b, E = .8) {
  /* carriage */
  b.lathe([[.001, .2], [.66, .2], [.72, .24], [.72, .3], [.6, .34], [.001, .34]], 0, 0, 0, ZP, { axis: 'y', seg: 18, crease: .5 });
  for (const a of [PI, PI / 3, -PI / 3]) b.at(0, 0, 0, a, () => { plate2(b, [[-.2, .5], [.2, .5], [.1, 1.12], [-.1, 1.12]], .22, .31, ZP); b.cyl(.035, .26, 0, .2, 1.04, GM, { seg: 8 }); b.lathe([[.001, 0], [.17, 0], [.17, .03], [.06, .07], [.001, .07]], 0, 0, 1.04, ZD, { axis: 'y', seg: 14 }); b.cyl(.05, .07, 0, .36, 1.04, GM, { seg: 8 }); });
  S2(s => { bar(b, [s * .5, .26, -.1], [s * 1.0, .3, -.2], .045, ZP, 8); b.at(s * 1.06, .27, -.22, [0, 0, s * (HP - .28)], () => { wheel(b, 0, 0, 0, .37, .17, ZP, s); }); b.tube([[s * .62, .4, -.62], [s * .8, .52, -.74], [s * .98, .5, -.84]], .02, ZP, { seg: 5 }); b.cyl(.055, .04, s * .62, .38, -.72, RED, { rx: HP, seg: 10 }); });
  b.tube([[0, .27, -1.08], [-.14, .24, -1.3], [0, .24, -1.42], [.14, .24, -1.3], [0, .27, -1.08]], .024, ZP, { seg: 5 });
  /* rotating mount: ring, floor, two round cheek plates, seats, hand wheels, sight arm */
  b.part('turret', [0, .34, 0]); b.cyl(.56, .06, 0, .37, 0, ZD, { seg: 20 }); bx(b, .8, .05, .9, 0, .42, -.22, ZP, .01);
  S2(s => { b.lathe([[.001, -.02], [.36, -.02], [.36, .02], [.001, .02]], s * .245, .86, -.02, ZP, { axis: 'x', seg: 22 }); b.torus(.34, .016, s * .27, .86, -.02, ZD, { ry: HP, seg: 20 }); plate(b, [[-.36, .42], [.3, .42], [.2, .8], [-.24, .8]], s * .245 - .02, s * .245 + .02, ZP, .004);
    b.at(s * .5, 0, -.72, 0, () => { bar(b, [-s * .2, .46, .3], [0, .54, 0], .024, ZP, 6); bx(b, .36, .05, .34, 0, .57, 0, OL, .015); bx(b, .36, .15, .05, 0, .82, -.2, OL, .015); S2(q => bar(b, [q * .14, .57, -.1], [q * .14, .84, -.2], .012, ZP, 5)); }); });
  b.torus(.1, .014, .46, .92, -.3, GM, { seg: 12 }); bar(b, [.3, .84, -.3], [.46, .92, -.3], .016, GM, 6); b.torus(.09, .014, .32, .78, -.42, GM, { ry: HP, seg: 12 }); bar(b, [.36, .9, -.2], [.42, 1.28, -.3], .028, ZP, 6); bx(b, .13, .18, .22, .42, 1.36, -.28, ZD, .02); b.cyl(.04, .08, .42, 1.38, -.43, GM, { rx: HP, seg: 10 }); b.cyl(.035, .1, .42, 1.42, -.13, GM, { rx: HP, seg: 10 });
  rider(b, 'a_militia', .5, .0, -.72, [.13, .92, .36], [.14, .42, .46], { seat: .66, back: -.02, lean: .04 });
  /* guns */
  b.part('barrel', [0, .86, 0], 'turret'); const u = (y, z) => [.86 + Math.sin(E) * z + Math.cos(E) * y, Math.cos(E) * z - Math.sin(E) * y];
  b.at(0, .86, 0, [-E, 0, 0], () => {
    b.cyl(.05, .62, 0, 0, 0, ZD, { rz: HP, seg: 10 }); bx(b, .34, .05, .62, 0, -.1, -.02, ZP, .01); b.loft([[.24, .15, .12], [.9, .11, .09], [1.45, .07, .05]].map(([z, w, h]) => ({ at: z, pts: [[-w, -.13], [w, -.13], [w, -.13 + h], [-w, -.13 + h]] })), 0, 0, 0, ZP, { crease: .4 });
    S2(s => { bx(b, .1, .16, .74, s * .105, 0, -.1, GM, .012); bx(b, .07, .08, .3, s * .105, 0, -.6, GM, .01); b.lathe([[.001, .25], [.05, .25], [.05, .62], [.036, .64], [.03, 1.2], [.026, 2.0], [.038, 2.02], [.044, 2.08], [.066, 2.4], [.068, 2.46], [.05, 2.46], [.03, 2.2]], s * .105, .0, .0, GM, { seg: 10, crease: .5 }); b.box(.035, .03, .34, s * .105, .07, .78, flat(0x6b4427, .7, 0), { bevel: .008 }); for (const z of [.6, .96]) b.box(.02, .06, .03, s * .105, .05, z, GM, { bevel: 0 });
      /* ammunition can on its bracket, lid ribbed */
      b.at(s * .5, .02, .04, 0, () => { bx(b, .36, .34, .46, 0, 0, 0, s > 0 ? ZP : OL, .02); b.box(.38, .03, .48, 0, .175, 0, s > 0 ? OL : ZP, { bevel: .008 }); b.box(.2, .02, .05, 0, .2, 0, GM, { bevel: 0 }); b.box(.02, .18, .28, s * .185, 0, 0, ZD, { bevel: 0 }); }); });
    b.box(.3, .035, .05, 0, 0, 1.52, ZP, { bevel: .006 }); S2(s => b.torus(.045, .014, s * .105, 0, 1.52, GM, { seg: 8 })); b.tube([[-.13, .02, 1.52], [-.14, .11, 1.5], [.14, .11, 1.5], [.13, .02, 1.52]], .012, GM, { seg: 5 });
  });
  const m = s => { const [y, z] = u(0, 2.5); return [s * .105, y, z]; }; b.meta.muzzle = m(1); b.meta.muzzle2 = m(-1); b.part('body');
}

/* Shahed-136, 3.5 m long, 2.5 m across the fins */
export function shahed(b, spin = 0) {
  b.lathe([[.001, -1.42], [.13, -1.42], [.19, -1.1], [.22, -.4], [.225, .8], [.21, 1.2], [.15, 1.55], [.07, 1.72], [.001, 1.75]], 0, 0, 0, SKN, { seg: 12, crease: .7 }); b.cyl(.232, .07, 0, 0, .84, BLK, { rx: HP, seg: 12 });
  b.extUp([[.12, 1.0], [.46, .57], [1.25, -.62], [1.25, -1.18], [-1.25, -1.18], [-1.25, -.62], [-.46, .57], [-.12, 1.0]], .07, 0, -.06, 0, SKN, { bevel: .02 }); b.box(1.9, .012, .16, 0, .012, -1.08, SKD, { bevel: 0 });
  S2(s => { b.ext([[-1.25, -.2], [-.86, -.2], [-.68, -.03], [-.95, .4], [-1.25, .4]], .035, s * 1.25, 0, 0, 't', { bevel: 0 }); b.box(.3, .015, .42, s * .72, .018, -.4, 't', { bevel: 0 }); b.box(.16, .12, .16, s * .17, .0, -1.42, GM, { bevel: 0 }); });
  b.cyl(.07, .2, 0, 0, -1.5, GM, { rx: HP, seg: 8 }); b.at(0, 0, -1.62, [0, 0, spin], () => { b.box(.95, .09, .018, 0, 0, 0, RST, { bevel: 0 }); b.cyl(.05, .06, 0, 0, 0, GM, { rx: HP, seg: 8 }); }); b.box(.02, .1, .16, 0, .24, -.6, BLK, { bevel: 0 });
}
/* black tube trolley the finished drones are wheeled out on, wing about waist high */
export function trolley(b, spin) {
  for (const z of [-.75, .7]) { S2(s => { bar(b, [s * .55, .16, z], [s * .55, .86, z], .024, BLK, 6); b.cyl(.075, .04, s * .55, .075, z, RUB, { rz: HP, seg: 10 }); }); bar(b, [-.6, .86, z], [.6, .86, z], .028, BLK, 6); bar(b, [-.55, .2, z], [.55, .2, z], .024, BLK, 6); } S2(s => bar(b, [s * .55, .2, -.75], [s * .55, .2, .7], .024, BLK, 6)); bar(b, [-.55, .2, -.75], [.55, .2, .7], .02, BLK, 6); b.at(0, 1.02, 0, 0, () => shahed(b, spin));
}
/* launch box on a flatbed: 6 m canvas-sided box tipped 40 degrees on its tail hinge, five drones nested nose-out through the open roof */
export function launchBox(b) {
  const T = .7, H = 2.6, L = 6, zr = 3.6; bx(b, 2.4, .16, 9, 0, 1.16, zr - 4.4, IRN, .02); S2(s => { bx(b, .14, .3, 8.8, s * .5, .95, zr - 4.4, IRN, .02); b.box(.06, .22, 9, s * 1.22, 1.14, zr - 4.4, 't', { bevel: 0 }); for (const z of [zr - .9, zr - 2.2]) { wheel(b, s * .98, .52, z, .52, .3, IRN); wheel(b, s * .64, .52, z, .52, .28, IRN); } bar(b, [s * .75, 1.0, zr - 7.4], [s * .75, .06, zr - 7.4], .06, IRN, 6); b.box(.26, .05, .26, s * .75, .03, zr - 7.4, IRN, { bevel: 0 }); bar(b, [s * 1.0, 1.0, zr + .02], [s * 1.0, .06, zr + .02], .05, IRN, 6); b.box(.24, .05, .24, s * 1.0, .03, zr + .02, IRN, { bevel: 0 }); }); for (const z of [zr - .9, zr - 2.2]) b.cyl(.07, 1.9, 0, .52, z, GM, { rz: HP, seg: 8 });
  const q = d => [1.32 + Math.sin(T) * d, zr - Math.cos(T) * d]; S2(s => { const [y, z] = q(3.7); bar(b, [s * .5, 1.24, zr - 3.6], [s * .5, (1.24 + y) / 2, (zr - 3.6 + z) / 2], .09, IRN, 10); bar(b, [s * .5, (1.24 + y) / 2, (zr - 3.6 + z) / 2], [s * .5, y, z], .055, [0xb9bfc4, 0, 0, .8, 0, .3], 8); });
  b.at(0, 1.32, zr, [T, 0, 0], () => {
    for (const s of [-1, 1]) { b.box(.04, H - .1, L - .1, s * 1.3, H / 2, -L / 2, CNV, { bevel: 0, surf: 'fabric' }); for (const y of [.05, H]) b.box(.09, .1, L, s * 1.3, y, -L / 2, RST, { bevel: 0 }); for (const z of [-.05, -2, -4, -L + .05]) b.box(.07, H, .08, s * 1.33, H / 2, z, RST, { bevel: 0 }); b.box(.12, .16, L, s * .45, -.06, -L / 2, IRN, { bevel: 0 }); }
    b.box(2.6, H * .55, .05, 0, H * .27, -.03, CNV, { bevel: 0, surf: 'fabric' }); b.box(2.6, H, .05, 0, H / 2, -L + .03, CNV, { bevel: 0, surf: 'fabric' }); for (const y of [0, .16, .3]) b.cyl(.11, 2.56, 0, H + .02 + (y === .16 ? .1 : 0), -L + .16 + y, CNV, { rz: HP, seg: 8 });
    /* steel cross frames, one drone lying on each */
    const F = .91; for (let i = 0; i < 5; i++) { const z = -.75 - i * .96, m = [1.42, z - .55]; b.box(2.56, .1, .1, 0, m[0] - .22, m[1] - .06, RST, { bevel: 0 }); for (const s of [-1, 1]) bar(b, [s * 1.26, .1, z - 1.1], [s * .3, m[0] - .22, m[1] - .06], .035, RST, 4); b.at(0, m[0], m[1], [-F, 0, 0], () => { S2(s => b.box(.05, .06, 2.4, s * .2, -.24, -.1, RST, { bevel: 0 })); shahed(b, i * .7); }); }
  });
}

/* six-rotor night bomber of the Vampire kind: about 2 m between opposite motors, round body with an aerial dome, two splayed skids, four rounds on the rail */
export function hexa(b) {
  const y = .72; b.lathe([[.001, -.05], [.2, -.05], [.27, -.01], [.27, .04], [.2, .1], [.001, .11]], 0, y, 0, OL, { axis: 'y', seg: 18, crease: .6 }); b.lathe([[.14, .1], [.155, .13], [.155, .21], [.12, .24], [.001, .245]], 0, y, 0, OL, { axis: 'y', seg: 16, crease: .5 }); bx(b, .13, .1, .03, 0, y + .01, .27, BLK, .008); b.lathe([[.001, 0], [.13, 0], [.13, .012], [.001, .014]], 0, y + .245, 0, 't', { axis: 'y', seg: 16 });
  for (let k = 0; k < 6; k++) b.at(0, y, 0, (k + .5) * TAU / 6, () => { bar(b, [0, .01, .22], [0, .05, 1.0], .026, CARB, 8); b.cyl(.036, .06, 0, .02, .42, GM, { rx: HP - .05, seg: 8 }); b.cyl(.062, .09, 0, .07, 1.02, BLK, { seg: 12 }); b.cyl(.07, .02, 0, .125, 1.02, GM, { seg: 12 }); b.at(0, .15, 1.02, k * 1.3 + .4, () => { S2(s => plate2(b, [[s * .03, -.02], [s * .12, -.04], [s * .39, -.022], [s * .39, .018], [s * .12, .035], [s * .03, .02]].sort((p, q) => Math.atan2(p[1], p[0] - s * .2) - Math.atan2(q[1], q[0] - s * .2)), 0, .012, BLK)); b.cyl(.025, .03, 0, .01, 0, GM, { seg: 8 }); }); });
  /* battery tray, release rail with finned mortar rounds, legs */
  bx(b, .3, .1, .44, 0, y - .12, 0, BLK, .015); for (const x of [-.2, .2]) b.box(.03, .03, .5, x, y - .2, 0, CARB, { bevel: 0 }); for (let i = 0; i < 4; i++) b.at(-.21 + i * .14, y - .27, 0, 0, () => { b.lathe([[.001, -.17], [.012, -.17], [.014, -.1], [.038, -.02], [.04, .06], [.02, .15], [.001, .17]], 0, 0, 0, OL, { seg: 8 }); for (const r of [0, HP]) b.box(.07, .004, .05, 0, 0, -.15, OL, { rz: r, bevel: 0 }); });
  S2(s => { for (const z of [-.16, .16]) bar(b, [s * .17, y - .06, z], [s * .46, .03, z * 1.2], .018, CARB, 6); bar(b, [s * .46, .03, -.42], [s * .46, .03, .42], .021, CARB, 6); S2(e => b.cyl(.032, .1, s * .46, .032, e * .4, RUB, { rx: HP, seg: 8 })); });
}

/* FAB-500 M62: 2.47 m long, 0.40 m through, box tail inside a ring; lies on the axis */
export function fab500(b) {
  const C = flat(0x5d6870, .55, .25); b.lathe([[.001, -1.2], [.1, -1.2], [.105, -.72], [.17, -.2], [.2, .1], [.2, .66], [.185, .84], [.14, 1.03], [.075, 1.17], [.05, 1.23], [.001, 1.24]], 0, 0, 0, C, { seg: 16, crease: .6 }); b.lathe([[.19, -1.21], [.2, -1.21], [.2, -1.1], [.19, -1.1]], 0, 0, 0, C, { seg: 16 });
  for (let k = 0; k < 4; k++) b.at(0, 0, 0, [0, 0, PI / 4 + k * HP], () => b.ext([[-1.2, .08], [-.66, .08], [-.94, .235], [-1.2, .235]], .014, 0, 0, 0, C, { bevel: 0 })); for (const z of [.2, .56]) b.torus(.035, .012, 0, .215, z, GM, { ry: HP, seg: 8 }); b.cyl(.202, .03, 0, 0, .3, flat(0x3c4348, .6, .2), { rx: HP, seg: 16 });
}
