import { HP } from '../util.js';
import { S2, bx, chunk, rod } from '../units/east_kit.js';

/* Don-2N at Sofrino: pyramid 130 m across the foot, 92 m across the roof, 32 m high, the four faces alike. Solved from two photos, in metres */
const A = 65, T = 46, H = 32.1, FL = Math.hypot(A - T, H), TILT = Math.atan2(A - T, H);
const WALL = [0xcfcab9, 0, 0, 0, 0, .85], RIB = [0xb4ae9b, 0, 0, 0, 0, .9], PIER = [0xe2dfd3, 0, 0, 0, 0, .8], DISC = [0xefefea, 0, 0, 0, 0, .55], LINE = [0x7f7b6d, 0, 0, 0, 0, .85], ROOF = [0x5b5f60, 0, 0, 0, 0, .95], PIPE = [0x6a4a36, 0, 0, .2, 0, .7], WIN = [0x86816f, 0, 0, 0, 0, .8];
export function don2n(b) {
  chunk(b, [[A, 0, A], [A, 0, -A], [-A, 0, A], [-A, 0, -A], [T, H, T], [T, H, -T], [-T, H, T], [-T, H, -T]], WALL, .25);
  for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => {
    b.at(0, 0, A, [-TILT, 0, 0], () => {
      const y = v => v * FL, w = v => A - (A - T) * v, bar = (u0, u1, v, h, d, col) => b.box(u1 - u0, h, d, (u0 + u1) / 2, y(v), d / 2 - .05, col, { bevel: 0 });
      /* sheet joints: three level ones, uprights between them */
      for (const v of [.2, .485, .715]) bar(-w(v) + .4, w(v) - .4, v, .55, .3, RIB); for (let u = -60; u <= 60; u += 5) { const top = Math.min(.985, (A - Math.abs(u) - .6) / (A - T)); if (top > .06 && Math.abs(u - 7.5) > 3) b.box(.45, FL * top, .22, u, FL * top / 2, .06, RIB, { bevel: 0 }); }
      /* round array, 19 m */
      b.cyl(10.3, .5, -16.4, y(.563), .2, LINE, { rx: HP, seg: 36 }); b.cyl(9.6, .7, -16.4, y(.563), .4, DISC, { rx: HP, seg: 36 });
      /* gallery above it, service panel below */
      bar(-38.5, .2, .845, .6, .9, LINE); bar(-38.5, -33, .925, .5, .8, LINE); bar(-5.2, .2, .925, .5, .8, LINE); bar(-27.2, -16.2, .96, .5, .8, LINE); bar(-27.2, -16.2, .905, .5, .8, LINE); for (const u of [-38.3, -33, -5.2, 0]) b.box(.5, FL * .085, .8, u, y(.885), .35, LINE, { bevel: 0 }); bar(-38.9, -.2, .236, FL * .07, .35, PIER);
      /* square array: a frame round ten upright pipes, with its gantry */
      b.box(11.4, 11.6, .5, 22, y(.274), .2, LINE, { bevel: 0 }); for (let i = 0; i < 10; i++) b.cyl(.46, 11, 17.25 + i * 1.05, y(.274), .75, i % 2 ? DISC : PIPE, { seg: 6 }); bar(15.6, 35.2, .425, .7, 1.4, PIER); bar(15.6, 35.2, .497, .4, .8, LINE); for (const u of [15.8, 27.5, 35]) b.box(.5, FL * .075, .8, u, y(.46), .35, LINE, { bevel: 0 });
      /* louvred window bands */
      const win = (u0, u1, v0, v1, n) => { bar(u0, u1, (v0 + v1) / 2, FL * (v1 - v0), .7, WIN); bar(u0 - .3, u1 + .3, v1, .5, 1.5, PIER); for (let i = 1; i < n; i++) b.box(.4, FL * (v1 - v0), .3, u0 + (u1 - u0) * i / n, y((v0 + v1) / 2), .75, RIB, { bevel: 0 }); }; win(33.3, 55, .27, .306, 7); win(38.8, 60.9, .107, .21, 7); win(43.8, 46.2, .742, .814, 1); win(49.3, 52, .497, .632, 1);
    });
    /* pier between the halves, its top level with the parapet */
    const P = [[A - 1, 0], [A + 5, 0], [T + 5, H + 2.6], [T - 1.5, H + 2.6], [T - 1.5, H]]; b.ext(P, 4.9, 7.5, 0, 0, PIER, { bevel: .15 });
    /* gatehouse at the foot of the round array */
    bx(b, 3.8, 6, 6, -24.7, 3, 65, PIER, .1); bx(b, 4.2, .5, 6.4, -24.7, 6.2, 65, RIB, .05); b.box(1.3, 2.6, .1, -25.4, 1.3, 68.05, 'k', { bevel: 0 });
    /* parapet, and the plant house on every corner with its round vents */
    b.box(2 * T, .9, .6, 0, H + .3, T - .3, RIB, { bevel: 0 }); bx(b, 12.6, 4.4, 17.5, -T + 7.2, H + 2.2, T - 9.6, PIER, .12); b.box(11.6, .1, 16.5, -T + 7.2, H + 4.45, T - 9.6, ROOF, { bevel: 0 });
    for (let i = 0; i < 5; i++) b.cyl(.75, .5, -T + 2.8 + i * 2.2, H + (i % 2 ? 1.6 : 3.1), T - .8, 'k', { rx: HP, seg: 8 }); for (let i = 0; i < 6; i++) for (const j of [0, 1]) b.cyl(.72, .5, -T + .85, H + 1.45 + j * 1.65, T - 2.6 - i * 2.55 - j * 1.2, 'k', { rz: HP, seg: 8 });
    /* lattice masts: one on each plant house, one on the middle of each edge */
    for (const [x, z, y0, h] of [[-T + 2.4, T - 2.4, H + 4.4, 5], [-.5, T - 2, H, 9]]) { S2(s => S2(q => rod(b, [x + s * .6, y0, z + q * .6], [x + s * .5, y0 + h, z + q * .5], .28, .28, LINE))); for (let i = 0; i < h / 1.6; i++) { rod(b, [x - .6, y0 + i * 1.6, z + .6], [x + .6, y0 + i * 1.6 + 1.5, z + .6], .16, .16, LINE); rod(b, [x + .6, y0 + i * 1.6, z - .6], [x + .6, y0 + i * 1.6 + 1.5, z + .6], .16, .16, LINE); } b.box(2.6, .3, 2.6, x, y0 + h, z, LINE, { bevel: 0 }); }
  });
  b.box(2 * T - 1, .2, 2 * T - 1, 0, H + .02, 0, ROOF, { bevel: 0 }); b.box(48, .22, 48, 0, H + .14, 0, 't', { bevel: 0 });
}
