import { HP } from '../util.js';
import { PD, PDD, LENS, AMBER, S2, onq, pane, bx, blk, chunk, rod, raise } from '../units/east_kit.js';

/* Hwasong-14 on its sixteen-wheel WS51200, 20 m long, solved from a launch photo and a parade photo. Metres, first axle at z = 0.
   `up` lifts the missile to the angle of the launch photo */
const GRN = [0x93a88a, 0, 1, .12, 0, .72], RUB = [0x1a1a1b, 0, 0, 0, 0, .95], WHT = [0xd9dad2, 0, 0, 0, 0, .55], TAN = [0x7b624a, 0, 0, .1, 0, .55], AX = [0, -2.12, -4.44, -6.57, -8.67, -10.93, -13.06, -15.08];
export const HS14_MID = -6.6;

/* missile and the two beams it hangs between; tail at the origin, nose to +z. A raised one is a part of its own ('missile' lifts off in the game) */
function rocket(b, up) {
  b.at(0, 3.75, -15.18, 0, () => {
    const L = (r, col = TAN, seg = 20) => b.lathe(r, 0, 0, 0, col, { seg, crease: .5 }), band = (z, r, w = .07) => L([[r - .01, z - w], [r + .015, z - w], [r + .015, z + w], [r - .01, z + w]], WHT);
    if (up) b.part('missile');
    L([[.9, .02], [1.0, .1], [.99, .8], [.9, 2.4], [.9, 13.8]]); L([[.9, 13.8], [.76, 14.5]], 'd'); L([[.76, 14.5], [.7, 14.7], [.7, 16.9], [.62, 17.6], [.475, 18.4], [.18, 19.5]]); L([[.18, 19.5], [.09, 19.78], [.001, 19.82]], [0xcf9a22, 0, 0, 0, 0, .5], 12);
    b.cyl(.88, .04, 0, 0, .06, 'k', { rx: HP, seg: 16 }); b.lathe([[.3, .1], [.46, -.42], [.4, -.42], [.24, .05]], 0, 0, 0, 'm', { seg: 12, crease: .5 });
    band(2.46, .9); band(13.8, .9); band(14.5, .76); band(16.9, .7); if (up) b.part('body'); S2(s => bx(b, .1, .16, 11, s * .9, .12, 8.2, TAN, .02));
    /* side beams, deep at the foot and shallow at the top */
    S2(s => { const e = z => { const t = (z + .6) / 17.2; return [-.95 + .7 * t, 1.12 - .55 * t]; }, P = [-.6, 4.4, 10, 16.6].map(z => [z, ...e(z)]); b.ext([...P.map(p => [p[0], p[1]]), ...P.slice().reverse().map(p => [p[0], p[2]])], .16, s * 1.06, 0, 0, GRN, { bevel: .02 }); for (const z of [1.6, 3.2, 6.4, 8, 9.6, 11.2, 12.8, 14.4]) { const [y0, y1] = e(z); b.box(.05, (y1 - y0) * .86, .1, s * 1.15, (y0 + y1) / 2, z, PD, { bevel: 0 }); } });
    /* saddle over the ram, frames across the top, two pairs of holding arms */
    S2(s => bx(b, .3, 1.0, 1.15, s * 1.0, -.55, 4.45, PD, .03)); bx(b, 2.3, .34, 1.15, 0, -1.08, 4.45, PD, .03); for (const z of [.6, 8.6]) b.box(2.1, .12, .26, 0, 1.02, z, GRN, { bevel: 0 }); for (const z of [11.6, 13.1]) S2(s => { rod(b, [s * 1.05, -.4, z], [s * .62, -1.0, z], .13, .2, PD); rod(b, [s * .62, -1.0, z], [s * .1, -1.02, z], .13, .2, PD); b.box(.16, .5, .3, s * .8, 1.05, z - .3, PDD, { bevel: 0 }); });
    /* launch table behind the tail: ring, four arms, struts back to the beams */
    b.lathe([[.62, -.2], [1.02, -.2], [1.02, -.42], [.62, -.42]], 0, 0, 0, PDD, { seg: 16, crease: .4 }); for (const a of [.78, 2.36, 3.93, 5.5]) { const c = Math.cos(a), s = Math.sin(a); rod(b, [c * .9, s * .9, -.32], [c * 1.75, s * 1.75, -.42], .2, .26, GRN); b.cyl(.09, .9, c * 1.7, s * 1.7, -.75, 's', { rx: HP, seg: 6 }); b.cyl(.24, .08, c * 1.7, s * 1.7, -1.2, 'd', { rx: HP, seg: 8 }); } S2(s => { rod(b, [s * 1.06, .9, -.5], [s * .95, 1.0, -.45], .2, .2, GRN); rod(b, [s * 1.06, -.8, .2], [s * 1.0, -1.9, -.2], .22, .24, GRN); });
  });
}

export function hs14(b, up = false) {
  const X = 1.32, R = .78;
  for (const z of AX) S2(s => {
    const L = (r, seg, col) => b.lathe(s > 0 ? r : r.map(q => [q[0], -q[1]]).reverse(), s * X, R, z, col, { axis: 'x', seg, crease: .5 });
    L([[.001, -.2], [.66, -.28], [R, -.18], [R, .19], [.68, .29], [.43, .27]], 13, RUB); L([[.465, .275], [.425, .285], [.4, .2]], 10, WHT); L([[.4, .2], [.001, .1]], 8, 'k'); L([[.17, .1], [.13, .27], [.001, .28]], 6, 'd');
  });
  for (const z of AX) b.cyl(.13, 2.2, 0, R, z, 'k', { rz: HP, seg: 6 }); b.box(1.7, 1.0, 19.2, 0, 1.45, -6.6, 'k', { bevel: 0 });

  /* cab: one flat front, roof notched in the middle for the missile */
  const F = 3.6, B = 1.54; blk(b, [[1.57, 1.32, B], [1.57, 1.45, F], [1.57, 2.36, F + .02], [1.57, 3.1, F - .06], [1.57, 3.1, B]], GRN, .04);
  S2(s => chunk(b, [[s * 1.57, 3.06, F - .06], [s * 1.57, 3.06, B], [s * 1.4, 3.27, F - .1], [s * 1.4, 3.27, B], [s * .62, 3.27, F - .1], [s * .62, 3.27, B], [s * .3, 2.99, F - .08], [s * .3, 2.99, B]], GRN, .025));
  S2(s => {
    chunk(b, [[s * 1.36, 3.27, F - .24], [s * 1.36, 3.27, B + .1], [s * .68, 3.27, F - .24], [s * .68, 3.27, B + .1], [s * 1.36, 3.3, F - .24], [s * 1.36, 3.3, B + .1], [s * .68, 3.3, F - .24], [s * .68, 3.3, B + .1]], 't', .006);
    pane(b, [[s * .08, 2.42, F + .025], [s * 1.46, 2.42, F + .025], [s * 1.46, 3.03, F - .03], [s * .08, 2.88, F - .02]], .02, 'g', [0, 0, 1]); for (const [z0, z1] of [[1.68, 2.18], [2.5, 3.08]]) pane(b, [[s * 1.575, 2.44, z1], [s * 1.575, 2.44, z0], [s * 1.575, 2.93, z0], [s * 1.575, 2.93, z1]], .015, 'g', [s, 0, 0]);
    for (const z of [1.62, 2.34, 3.2]) b.box(.012, 1.45, .02, s * 1.573, 2.28, z, 'k', { bevel: 0 }); rod(b, [s * 1.5, 3.0, F - .1], [s * 1.82, 2.95, F + .05], .03, .03, 'd'); bx(b, .12, .62, .24, s * 1.82, 2.66, F + .05, 'k', .03);
    /* bumper in two halves with raked cheeks, lamps */
    chunk(b, [[s * 1.7, 1.67, 3.84], [s * 1.7, 1.22, 3.84], [s * .06, 1.67, 3.84], [s * .06, 1.22, 3.84], [s * .06, 1.22, 3.5], [s * .06, 1.67, 3.5], [s * 1.7, 1.02, 3.2], [s * 1.7, 1.6, 3.2], [s * 1.35, 1.02, 3.2], [s * 1.35, 1.6, 3.2]], GRN, .03); b.box(.36, .13, .04, s * 1.36, 1.5, 3.845, LENS, { bevel: 0 }); S2(q => b.box(.13, .1, .03, s * 1.36 + q * .085, 1.5, 3.86, 0xd8d6c6, { bevel: 0 })); b.box(.22, .1, .04, s * .5, 1.5, 3.845, [0xc7a41e, 0, 0, 0, 0, .4], { bevel: 0 }); b.box(.2, .22, .05, s * 1.5, 1.9, F + .06, AMBER, { bevel: 0 });
    /* steps under the doors */
    rod(b, [s * 1.62, 1.26, 3.2], [s * 1.62, 1.26, 1.5], .06, .1, PD); for (const z of [2.0, 2.7]) { S2(q => rod(b, [s * 1.62, 1.26, z + q * .2], [s * 1.6, .72, z + q * .2], .03, .03, 'd')); for (const y of [.98, .72]) b.box(.12, .03, .46, s * 1.61, y, z, 'd', { bevel: 0 }); }
  });
  for (const y of [1.8, 2.0, 2.2]) b.box(3.2, .05, .06, 0, y, F + .13, PDD, { bevel: 0 }); b.cyl(.24, .05, 0, 2.0, F + .18, [0xb07a1e, 0, 0, .2, 0, .5], { rx: HP, seg: 14 }); b.cyl(.13, .03, 0, 2.0, F + .22, WHT, { rx: HP, seg: 10 }); b.box(2.9, .3, .3, 0, 1.6, F - .1, 'k', { bevel: 0 });
  chunk(b, [[1.2, 1.2, 3.3], [-1.2, 1.2, 3.3], [1.0, .72, 1.6], [-1.0, .72, 1.6], [1.2, 1.3, 1.5], [-1.2, 1.3, 1.5]], 'k', .02);

  /* behind the cab: tank and stowage on platforms, air filter on the right */
  bx(b, 3.3, .1, 1.72, 0, 1.92, .55, PD, .015); bx(b, 1.4, 1.2, 1.5, .92, 2.56, .6, GRN, .04); bx(b, 1.0, .2, .84, .95, 3.26, .68, PD, .03); bx(b, .8, .68, 1.72, -1.22, 2.34, .52, GRN, .08); for (const z of [1.1, .7, .3, -.1]) b.box(.02, .7, .06, -1.63, 2.34, z, PDD, { bevel: 0 }); for (const [z0, z1] of [[1.36, -.26]]) { rod(b, [1.66, 2.5, z0], [1.66, 2.5, z1], .04, .04, PD); for (const z of [z0, z1]) rod(b, [1.66, 2.5, z], [1.66, 1.93, z], .04, .04, PD); }
  b.cyl(.36, .26, -1.2, 3.02, 1.2, PD, { rx: HP, seg: 12 }); b.lathe([[.34, 0], [.34, .08], [.2, .14], [.001, .14]], -1.12, 3.42, .92, PDD, { axis: 'y', seg: 12 }); b.cyl(.1, .5, -1.12, 3.2, .92, PDD, { seg: 6 });

  S2(s => {
    /* equipment bay with a sloping lid, open on the left as in the launch photo */
    chunk(b, [-.3, -3.0].flatMap(z => [[1.65, 1.83], [1.65, 2.72], [1.28, 3.12], [.95, 3.12], [.95, 1.83]].map(q => [s * q[0], q[1], z])), GRN, .025);
    const q = onq([[s * 1.65, 2.72, -.3], [s * 1.28, 3.12, -.3], [s * 1.28, 3.12, -3.0], [s * 1.65, 2.72, -3.0]], .08, .92, .04, .96), n = [s * .734, .679]; chunk(b, [...q.map(p => [p[0] - n[0] * .02, p[1] - n[1] * .02, p[2]]), ...q.map(p => [p[0] + n[0] * .02, p[1] + n[1] * .02, p[2]])], 't', .006);
    if (s > 0) for (const z of [-1.0, -2.28]) b.box(.02, .56, 1.12, 1.655, 2.4, z, 'k', { bevel: 0 }); else for (const z of [-.95, -2.0]) b.box(.014, .8, .025, -1.655, 2.28, z, 'k', { bevel: 0 }); b.box(.03, .06, 2.7, s * 1.655, 1.98, -1.65, PDD, { bevel: 0 });
    /* long side walls, a well between them */
    for (const [z0, z1, y] of [[-3.13, -10.08, 2.89], [-10.77, -15.85, 2.93]]) { bx(b, .3, y - 1.86, z0 - z1, s * 1.5, (y + 1.86) / 2, (z0 + z1) / 2, GRN, .025); b.box(.34, .05, z0 - z1, s * 1.5, y + .02, (z0 + z1) / 2, 'd', { bevel: 0 }); for (let z = z0 - 1.15; z > z1 + .4; z -= 1.15) b.box(.014, y - 2.1, .025, s * 1.655, (y + 1.95) / 2, z, 'k', { bevel: 0 }); }
    bx(b, .3, .7, .5, s * 1.42, 2.4, -10.43, PDD, .02);
    /* jacks down beside the wheels, rear corner posts */
    for (const z of [-3.27, -11.98]) { bx(b, .3, .7, .3, s * 1.5, 1.55, z, 'd', .02); b.cyl(.09, 1.2, s * 1.5, .62, z, 's', { seg: 8 }); b.cyl(.27, .07, s * 1.5, .035, z, 'd', { seg: 10 }); } bx(b, .34, 2.2, .42, s * 1.52, 1.5, -16.2, GRN, .03); b.cyl(.1, .45, s * 1.52, .24, -16.2, 's', { seg: 8 }); b.cyl(.28, .07, s * 1.52, .035, -16.2, 'd', { seg: 10 });
  });
  b.box(2.6, .12, 13, 0, 1.92, -9.6, 'k', { bevel: 0 }); bx(b, 2.8, .9, .3, 0, 1.5, -16.1, GRN, .03); b.box(1.9, 1.1, .1, 0, 2.5, -3.05, 'd', { bevel: 0 });

  if (up) { const at = raise(b, .84, 1.5, -15.26, () => rocket(b, true)), t = at([0, 2.6, -10.75]); b.cyl(.2, 1.5, 0, 2.6, -13.8, 'd', { seg: 10 }); rod(b, [0, 2.6, -13.8], [0, 4.0, -13.75], .26, .26, 's'); rod(b, [0, 3.9, -13.75], [0, t[1], t[2]], .19, .19, 's'); }
  else rocket(b);
}
