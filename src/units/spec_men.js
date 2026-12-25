/* Kit of Gen. Halden's men: the assault team's four-tube goggles and entry bar, the swimmers' breathing set, mask and fins.
   Shapes and sizes from photos of the real things. J is the posed skeleton, f the surface a load rests on. */
import { HP, TAU } from '../util.js';
import { at, dirOf, aim, carry, cord, pillow, on } from './figure.js';
import { strap } from './gear.js';
import { signal, backZ } from './soldier_kit.js';

const BK = 0x17181a, RUB = [0x191b1d, 0, 0, .05, 0, .5], TEAM = [0xffffff, 1, 0, .1, 0, .7], STEEL = [0x4a4c4e, 0, 0, .7, 0, .4];
/* round-cornered rows [y, width, depth, z of the back], stacked upwards */
const stack = (b, rows, x, col, e = 4) => b.loft(rows.map(([y, w, d, z]) => ({ at: y, pts: Array.from({ length: 16 }, (_, i) => { const a = -i / 16 * TAU, q = v => Math.sign(v) * Math.abs(v) ** (2 / e); return [x + q(Math.cos(a)) * w / 2, z + d / 2 + q(Math.sin(a)) * d / 2]; }) })), 0, 0, 0, col, { axis: 'y', crease: .9 });

/* two pairs of tubes over the eyes, the outer ones turned outwards, hung from the front of the helmet */
export function quad(b, J) {
  const F = J.F.head, G = 0x222326, lens = [0x35563f, 0, 0, .7, 0, .1];
  for (const [x, yaw] of [[-.07, -.42], [-.025, -.04], [.025, .04], [.07, .42]]) carry(b, aim(at(F, x, .01, .147 - Math.abs(x) * .3), dirOf(F, Math.sin(yaw), -.05, Math.cos(yaw))), () => { b.cyl(.02, .085, 0, 0, 0, G, { rx: HP, seg: 9 }); b.cyl(.0235, .022, 0, 0, .034, G, { rx: HP, seg: 9 }); b.cyl(.0185, .006, 0, 0, .046, lens, { rx: HP, seg: 9 }); });
  carry(b, F, () => { b.box(.12, .018, .03, 0, .038, .132, G, { bevel: 0 }); b.box(.024, .06, .018, 0, .066, .138, G, { bevel: 0, rx: -.2 }); b.box(.04, .035, .016, 0, .082, .122, G, { bevel: 0, rx: -.45 }); });
}
/* forked entry bar slung across the pack */
export function bar(b, J, f) {
  const F = J.F.chest, z = backZ(J, f) - .14, up = dirOf(F, -.42, 1, 0);
  carry(b, aim(at(F, .04, .2, z), up, dirOf(F, 0, 0, -1)), () => { b.cyl(.0125, .8, 0, 0, 0, STEEL, { rx: HP, seg: 7 }); b.box(.055, .012, .12, 0, 0, -.42, STEEL, { bevel: 0 }); b.box(.05, .09, .014, 0, .03, .4, STEEL, { bevel: 0 }); b.cyl(.01, .1, .05, 0, .38, STEEL, { rz: HP, seg: 6 }); });
}
/* oxygen breathing set on the front: black shell, narrow at the top, the bottle across below it, hoses up to the mouthpiece */
export function rebreather(b, J, f) {
  const F = J.F.chest; let z = .1; carry(b, F, () => {
    stack(b, [[-.17, .2, .06, z], [-.155, .29, .115, z], [-.07, .32, .135, z], [.03, .29, .135, z], [.11, .23, .115, z], [.14, .16, .06, z]], 0, RUB); b.cyl(.026, .012, 0, .05, z + .138, BK, { rx: HP, seg: 12 });
    b.cyl(.045, .25, 0, -.215, z + .055, BK, { rz: HP, seg: 12 }); b.sph(.045, .125, -.215, z + .055, BK, { seg: 10 }); b.cyl(.0465, .025, .05, -.215, z + .055, 0xb89a2a, { rz: HP, seg: 12 }); b.box(.04, .04, .05, -.15, -.215, z + .055, STEEL, { bevel: 0 });
    b.tube([[-.09, .1, z + .06], [-.17, .2, z + .07], [-.15, .33, z + .07], [-.06, .385, z + .085], [.06, .385, z + .085], [.15, .33, z + .07], [.17, .2, z + .07], [.09, .1, z + .06]], .021, RUB, { seg: 8, n: 26 }); b.box(.07, .045, .05, 0, .385, z + .085, BK, { bevel: .008 });
  });
  for (const s of [-1, 1]) strap(b, J, f, s * .1, s * .1, .045, .01, 0x24262a, { a0: -.2, a1: 3.4 });
}
/* pair of long fins strapped to the back, blades up, a band of the side's colour round each */
export function fins(b, J, f) {
  signal(b, J, f); const F = J.F.chest, z = backZ(J, f) - .07;
  /* a part of their own: gone from the back once he swims */
  b.part('slung', [0, 0, 0], 'body');
  for (const s of [-1, 1]) carry(b, aim(at(F, s * .075, .02, z), dirOf(F, 0, 0, 1), dirOf(F, s * .16, 1, 0)), () => {
    stack(b, [[-.17, .06, .05, -.025], [-.14, .105, .07, -.035], [0, .11, .075, -.038], [.05, .115, .035, -.018], [.12, .14, .02, -.01], [.5, .2, .014, -.007], [.56, .17, .01, -.005]], 0, RUB, 5);
    for (const q of [-1, 1]) b.box(.014, .46, .034, q * .078, .27, 0, BK, { bevel: 0, rz: -q * .065 }); b.box(.19, .06, .03, 0, .4, 0, TEAM, { bevel: 0 });
  });
  b.part('body');
}
/* dive mask over the eyes */
export function mask(b, J) {
  on(b, J, 'head'); const F = J.F.head; carry(b, F, () => { pillow(b, .152, .09, .05, 0, .004, .098, BK, { e: 4, n: 12 }); b.box(.122, .056, .008, 0, .008, .124, [0x3b5560, 0, 0, .8, 0, .05], { bevel: .003 }); pillow(b, .04, .04, .04, 0, -.03, .122, BK, { e: 3 }); });
  for (const s of [-1, 1]) cord(b, [[s * .072, .006, .085], [s * .1, .012, .02], [s * .085, .02, -.07], [0, .022, -.128]].map(p => at(F, ...p)), .009, BK, 5);
}
