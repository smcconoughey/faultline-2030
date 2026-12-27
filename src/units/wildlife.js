/* Birds that cross the battlefield: a body with two-jointed wings that rust/desktop/src/life.rs flaps.
   +z is forward; spans are twice life, and life.rs brings them down to a little over life size. */
import { MB } from '../kit.js';

const m = (hex, rough = .85) => [hex, 0, 0, 0, 0, rough];
const BIRDS = {
  gull: { len: 1.05, fat: .15, span: 1.3, chord: .36, back: 0xe9ebec, wing: 0x9aa5ad, tip: 0x1d2023, beak: 0xd9a02a, tail: .3 },
  crow: { len: .95, fat: .14, span: 1.0, chord: .42, back: 0x17181b, wing: 0x1c1e22, tip: 0x0f1012, beak: 0x26272a, tail: .36, fan: 1 },
  kite: { len: 1.15, fat: .17, span: 1.6, chord: .56, back: 0x5a3b22, wing: 0x7a5432, tip: 0x20160e, beak: 0xc9962c, tail: .5, fan: 1.3 },
  goose: { len: 1.3, fat: .19, span: 1.45, chord: .42, back: 0x8d8171, wing: 0x75695b, tip: 0x2c2722, beak: 0x20201f, tail: .24, neck: .5, neckc: 0x1b1a1a },
  egret: { len: 1.1, fat: .13, span: 1.35, chord: .46, back: 0xf4f2ea, wing: 0xf4f2ea, tip: 0xe6e2d4, beak: 0xe0a52a, tail: .22, neck: .24, legs: 1 },
};
export function birdModel(kind) {
  const d = BIRDS[kind], b = new MB(0x222222, -1), L = d.len, h = L / 2, n = d.neck || 0;
  b.lathe([[.001, -h * .9], [d.fat * .5, -h * .62], [d.fat, -h * .1], [d.fat * .92, h * .28], [d.fat * .5, h * .56], [n ? d.fat * .3 : d.fat * .56, h * .68], [.001, h * .94]], 0, 0, 0, m(d.back), { seg: 8, sy: .8 });
  if (n) b.lathe([[d.fat * .4, 0], [.052, n * .3], [.05, n * .75], [.075, n * .9], [.001, n * 1.12]], 0, .02, h * .5, m(d.neckc || d.back), { seg: 7 });
  const z1 = n ? h * .5 + n * 1.02 : h * .86; b.lathe([[.035, 0], [.001, .17]], 0, n ? .02 : 0, z1, m(d.beak, .5), { seg: 5 });
  const w = (d.fan || .7) * .2; b.ext([[-h * .6, 0], [-h * .6 - d.tail, .01], [-h * .6 - d.tail, -.02], [-h * .6, -.04]], w * 1.4, 0, 0, 0, m(d.tip === 0xe6e2d4 ? d.back : d.tail > .3 ? d.wing : d.back), { bevel: 0 });
  if (d.legs) b.sym(s => b.box(.02, .02, .42, s * .035, -.03, -h * .6 - .3, m(0x24231f)));
  const c = d.chord, a = d.span * .46, e = d.span * .54;
  for (const [s, i] of [[1, 'l'], [-1, 'r']]) {
    b.part('w' + i, [s * d.fat * .55, .03, .06]); b.wing({ x: s * d.fat * .55, y: .03, z: .06 + c * .5, c, t: .08 }, { x: s * (d.fat * .55 + a), y: .05, z: .12 + c * .5, c: c * .92, t: .06 }, m(d.wing), { m: 3 });
    const x = d.fat * .55 + a, z0 = .12; b.part('t' + i, [s * x, .05, z0], 'w' + i);
    b.wing({ x: s * x, y: .05, z: z0 + c * .5, c: c * .92, t: .06 }, { x: s * (x + e * .6), y: .05, z: z0 + c * .3, c: c * .66, t: .05 }, m(d.wing), { m: 3 });
    b.wing({ x: s * (x + e * .6), y: .05, z: z0 + c * .3, c: c * .66, t: .05 }, { x: s * (x + e), y: .05, z: z0 - c * .12, c: c * .26, t: .05 }, m(d.tip), { m: 3 });
  }
  return b.build();
}
export const BIRDKINDS = Object.keys(BIRDS);
