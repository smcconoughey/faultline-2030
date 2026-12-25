/* Kit of Gen. Halden's assault team: four-tube goggles and entry bar. The swimmers have ops_seal.js.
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
