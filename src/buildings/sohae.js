import { HP, PI } from '../util.js';
import { S2, bx, rod, TAU } from '../units/east_kit.js';
import { pine } from './eastkit.js';
import { glyph } from './jiuquan.js';

/* Malligyong-1 on Chollima-1 at the coastal pad of Sohae, from the state agency's launch photos and two satellite pictures. Metres, rocket
   axis at the origin, deck running back along -z: strongback laid down behind the rocket, then the shelter on its rails. The deck and the
   shelter are shortened to fit the plot, heights and widths are not */
const WHT = [0xefeee9, 0, 0, .05, 0, .5], GRY = [0x8d949b, 0, 0, .35, 0, .42], GRY2 = [0xa7adb3, 0, 0, .1, 0, .55], RED = [0xc22a22, 0, 0, .05, 0, .5], NAVY = [0x26418f, 0, 0, .1, 0, .5], CYAN = [0x4aa3d6, 0, 0, .1, 0, .5], INK = [0x1d1f24, 0, 0, 0, 0, .6];
const ORG = [0xd48420, 0, 0, .15, 0, .5], DECK = [0x4d5054, 0, 0, .1, 0, .7], LINE = [0xc9c8c0, 0, 0, 0, 0, .8], CONC = [0xb5ab96, 0, 0, 0, 0, .92], EARTH = [0x7b6a4c, 0, 0, 0, 0, 1], GRASS = [0x59683a, 0, 0, 0, 0, 1], LAT = [0xe3e1da, 0, 0, .15, 0, .55], LATB = [0x2c4a96, 0, 0, .15, 0, .55], LAV = [0xa9adbb, 0, 0, .1, 0, .6], ROOF = [0xf3f3f0, 0, 0, .1, 0, .5];
const box = (b, w, h, d, x, y, z, c, o) => b.box(w, h, d, x, y, z, c, { bevel: 0, ...o });
const JO = [[.2, .1, .8, .1], [.5, .1, .15, .5], [.5, .22, .85, .5], [.5, .58, .5, .87], [.05, .87, .95, .87]], SEON = [[.35, .06, .08, .55], [.34, .2, .6, .55], [.6, .3, .85, .3], [.85, .04, .85, .66], [.25, .66, .25, .95], [.25, .95, .92, .95]];
/* the leaping horse, as a few strokes */
const HORSE = [[.1, .62, .38, .5], [.38, .5, .72, .42], [.72, .42, .86, .14], [.86, .14, 1, .24], [.7, .5, .98, .56], [.68, .55, .86, .78], [.38, .55, .2, .86], [.34, .58, .06, .95], [.1, .62, .0, .42]];

export function chollima(b) {
  const L = (r, c, seg = 20) => b.lathe(r, 0, 0, 0, c, { axis: 'y', seg, crease: .5 }), R = 1.3, U = 1.085;
  S2(s => b.lathe([[.55, -.5], [.42, .1], [.25, .5]], s * .62, 0, 0, 'd', { axis: 'y', seg: 10, crease: .6 })); L([[R - .12, 0], [R, .04], [R, 1.3]], WHT, 24); L([[R, 1.3], [R, 8.1]], GRY, 24); L([[R, 8.1], [R, 8.9], [U, 10], [U, 23.2], [1.4, 24.4], [1.4, 27], [1.24, 27.8], [.84, 28.5], [.42, 28.9], [.001, 29]], WHT, 24);
  const band = (y, r, h, n = 8) => { for (let j = 0; j < 2; j++) for (let i = 0; i < n; i++) b.at(0, y + (j - .5) * h, 0, (i + j * .5) * TAU / n, () => box(b, r * PI / n * 1.02, h, .06, 0, 0, r - .01, GRY2)); };
  band(.65, R, .5); band(10.8, U, .36); band(17.8, U, .36); band(22.7, U, .4); for (let i = 0; i < 12; i++) b.at(0, 8.2, 0, i * TAU / 12, () => box(b, .3, 1.1, .06, 0, 0, R - .01, GRY)); for (const y of [16.6, 12]) L([[U + .015, y], [U + .015, y + .1]], GRY2, 24);
  S2(s => b.at(0, 0, 0, s * .12 + (s < 0 ? PI : 0), () => {
    b.cyl(.62, .06, 0, 26.1, 1.39, NAVY, { rx: HP, seg: 14 }); box(b, 1.5, .16, .05, .05, 26, 1.42, RED, { rz: .35 }); box(b, .7, .22, .06, 0, 26.2, 1.42, WHT); b.cyl(.36, .06, 0, 24.75, 1.38, CYAN, { rx: HP, seg: 10 });
    box(b, 1.05, .7, .05, 0, 21.9, U - .02, NAVY); box(b, 1.05, .44, .06, 0, 21.9, U - .015, RED); b.cyl(.15, .07, -.22, 21.9, U - .01, WHT, { rx: HP, seg: 8 }); glyph(b, JO, 1.15, 0, 20.3, U, RED, .16); glyph(b, SEON, 1.15, 0, 18.75, U, RED, .16); glyph(b, HORSE, 1.35, 0, 14.4, U, INK, .17); box(b, .9, .22, .05, 0, 13.3, U, GRY2);
  }));
}

/* lightning tower on its concrete frame, 50 m. Widths against height read off the near one */
function mast(b) {
  const T = [[0, 6.2], [.1, 5.1], [.2, 4.1], [.36, 2.5], [.48, 1.95], [.59, 1.5], [.68, 1.2], [.76, .95], [.84, .78], [.92, .62], [1, .5]].map(([t, w]) => [2.6 + t * 50, w]), r = (p, q, w, c) => rod(b, p, q, w, w, c);
  for (const x of [-1, 0, 1]) for (const z of [-1, 0, 1]) if (x || z) box(b, .9, 2.4, .9, x * 6.3, 1.2, z * 6.3, CONC); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => box(b, 13.4, .8, .8, 0, 2.3, 6.3, CONC));
  for (let i = 0; i < T.length - 1; i++) { const [y0, w0] = T[i], [y1, w1] = T[i + 1], c = LAT, w = i < 3 ? .3 : .24; for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => {
    r([w0, y0, w0], [w1, y1, w1], w + .06, c); r([-w1, y1, w1], [w1, y1, w1], w * .8, c); if (i < 4) { const m = (y0 + y1) / 2, wm = (w0 + w1) / 2; r([0, y1, w1], [-wm, m, wm], w * .7, c); r([0, y1, w1], [wm, m, wm], w * .7, c); r([-wm, m, wm], [-w0 * .1, y0 + (i ? 0 : .6), w0], w * .7, c); r([wm, m, wm], [w0 * .1, y0 + (i ? 0 : .6), w0], w * .7, c); } else { const m = (y0 + y1) / 2, wm = (w0 + w1) / 2; r([-w0, y0, w0], [wm, m, wm], w * .6, c); r([wm, m, wm], [-w1, y1, w1], w * .6, c); }
  }); }
  for (const [y, w] of [[23.5, 2.3], [38.5, 1.25]]) { box(b, w * 2, .2, w * 2, 0, y, 0, GRY2); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => r([-w, y + 1, w], [w, y + 1, w], .14, LAT)); } b.cyl(.1, 3, 0, 54, 0, 'm', { seg: 5 }); box(b, 1.6, .16, 1.6, 0, 52.6, 0, LAT);
}
/* floodlight and camera tower, white and blue by turns */
function lights(b, ry) {
  const r = (p, q, w, c) => rod(b, p, q, w, w, c); for (const x of [-1, 1]) for (const z of [-1, 1]) box(b, .6, 2.4, .6, x * 2.5, 1.2, z * 2.5, CONC); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => box(b, 5.6, .5, .5, 0, 2.2, 2.5, CONC));
  const T = [[2.4, 2.4], [7, .95], [10.6, .85], [14.2, .85], [17.6, .85]]; for (let i = 0; i < 4; i++) { const [y0, w0] = T[i], [y1, w1] = T[i + 1], c = i % 2 ? LAT : LATB, m = (y0 + y1) / 2, wm = (w0 + w1) / 2; for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { r([w0, y0, w0], [w1, y1, w1], .26, c); r([-w1, y1, w1], [w1, y1, w1], .2, c); r([-w0, y0, w0], [wm, m, wm], .16, c); r([wm, m, wm], [-w1, y1, w1], .16, c); }); }
  b.at(0, 17.6, 0, ry, () => { box(b, 4.6, .24, 2, 0, 0, 0, LAT); for (let j = 0; j < 3; j++) { r([-2.2, .7 + j * .95, .5], [2.2, .7 + j * .95, .5], .12, LAT); for (let i = 0; i < 5; i++) box(b, .66, .62, .36, -1.76 + i * .88, .75 + j * .95, .72, [0xfff0c8, 0, 0, 0, .75, .4]); } S2(s => r([s * 2.2, 0, .5], [s * 2.2, 3.1, .5], .16, LAT)); box(b, 4.5, 2.9, .1, 0, 1.6, .42, 'd'); });
}
/* strongback laid on its white carriage, the orange claws open */
function strongback(b) {
  box(b, 5.4, 3.4, 13.4, 0, 1.95, -13.4, WHT); box(b, 5.6, .5, 13.6, 0, .4, -13.4, GRY); box(b, 4.6, 2.2, 5.4, 0, 1.4, -4.7, [0x9c5a2a, 0, 0, .1, 0, .7]); for (let i = 0; i < 6; i++) S2(s => box(b, .12, 2.1, .3, s * 2.32, 1.4, -6.9 + i * .88, ORG));
  S2(s => { box(b, .06, 1.5, 2.6, s * 2.72, 2.1, -10.6, LAV); for (const z of [-8.4, -12.6, -15]) box(b, .06, 1.7, 1.5, s * 2.72, 2, z, z < -12 ? [0x8b2f24, 0, 0, .1, 0, .6] : GRY2); for (const y of [4.1, 4.6]) rod(b, [s * 2.6, y, -20], [s * 2.6, y, -7], .1, .1, LAT); for (let i = 0; i < 8; i++) rod(b, [s * 2.6, 3.6, -19.9 + i * 1.8], [s * 2.6, 4.6, -19.9 + i * 1.8], .1, .1, LAT); });
  bx(b, 2.4, 1.1, 21, 0, 4.2, -13.2, WHT, .2); bx(b, 1.9, 1.4, 3.6, 0, 4.4, -22.6, WHT, .3); bx(b, 2.1, .35, 21.4, 0, 4.9, -13.2, ORG, .08);
  const claw = (z, r, a1, w) => S2(s => { const n = 5, p = t => [s * Math.sin(t) * r, 5 + r - Math.cos(t) * r, z]; for (let i = 0; i < n; i++) rod(b, p(a1 * i / n), p(a1 * (i + 1) / n + .05), w * (1.25 - i * .12), .55, ORG); }); for (let i = 0; i < 6; i++) claw(-4.4 - i * 2, 1.7, 1.25, .5); for (const z of [-17.4, -19.6]) { claw(z, 1.6, 2.1, .62); S2(s => rod(b, [s * 1.35, 7.3, z], [s * 2.2, 9.1, z], .4, .5, ORG)); } claw(-23, 1.8, 1.1, .5);
}
/* rail-mounted shelter: white and pale grey with blue chevron lines, gable toward the rocket */
function shelter(b, z1, L) {
  const W = 13, E = 11, H = 14.6, z0 = z1 - L, zm = (z0 + z1) / 2, gable = (y0, d, z, c) => b.ext([[-W, y0], [W, y0], [W, E], [0, H], [-W, E]], d, z, 0, 0, c, { ry: 0, bevel: 0 });
  b.at(0, 0, zm, HP, () => b.ext([[-W, .5], [W, .5], [W, E], [0, H], [-W, E]], L, 0, 0, 0, WHT, { bevel: 0, crease: .2 }));
  /* roof sheets, team colour along the ridge, five ventilators on each eave */
  const sl = Math.atan2(H - E, W), l = Math.hypot(W + .7, H - E); S2(s => b.at(s * W / 2, (H + E) / 2 + .2, zm, [0, 0, -s * sl], () => { box(b, l, .3, L + 1.2, s * .2, 0, 0, ROOF); box(b, l * .5, .1, L + .3, -s * l * .2, .2, 0, 't'); for (let i = -2; i <= 2; i++) b.ext([[-1.1, 0], [1.1, 0], [.6, 2.2], [-.6, 2.2]], .3, s * (l / 2 - .1), .2, i * L * .19, LAV, { bevel: 0, rx: 0, rz: s * HP }); })); box(b, .8, .3, L + 1.2, 0, H + .35, zm, ROOF);
  /* upper walls grey, twin blue lines dipping to a point in the middle of each face, blue plinth */
  const face = (w, top) => { box(b, w, top - 8.2, .08, 0, (top + 8.2) / 2, .02, LAV); S2(s => { for (const [y, h] of [[7.9, .34], [7.3, .2]]) { box(b, w / 2 - 3, h, .12, s * (w / 4 + 1.5), y, .04, NAVY); rod(b, [s * 3, y, .04], [0, y - 1.1, .04], h, .12, NAVY); } }); box(b, w, .5, .12, 0, 2.4, .04, NAVY); box(b, w, 1.7, .1, 0, 1.3, .03, LAV); };
  S2(s => b.at(s * W, 0, zm, s * HP, () => { face(L, E); b.cyl(1, .1, 0, 5.3, .06, NAVY, { rx: HP, seg: 12 }); }));
  S2(s => b.at(0, 0, s > 0 ? z1 : z0, s > 0 ? 0 : PI, () => { b.ext([[-W + .1, 8.2], [W - .1, 8.2], [W - .1, E], [0, H - .1], [-W + .1, E]], .08, .03, 0, 0, LAV, { ry: -HP, bevel: 0 }); face(W * 2, 8.3); box(b, 4.2, 2.6, .1, 0, 9.6, .1, NAVY); box(b, 4.2, 1.6, .12, 0, 9.6, .11, RED); b.cyl(.6, .14, -.9, 9.6, .12, WHT, { rx: HP, seg: 12 }); b.cyl(.42, .16, -.9, 9.6, .12, RED, { rx: HP, seg: 5 }); b.cyl(.8, .12, 0, 12.6, .08, NAVY, { rx: HP, seg: 12 }); if (s < 0) { box(b, 8, 6.4, .14, 0, 3.4, .06, GRY2); for (let i = 1; i < 5; i++) box(b, 8, .1, .18, 0, .4 + i * 1.3, .07, GRY); } }));
  S2(s => { for (let i = 0; i < 5; i++) box(b, .8, .7, 1.4, s * (W - .3), .4, z0 + 1.5 + i * (L - 3) / 4, 'd'); });
}
export function sohae(b) {
  /* wooded headland, deck with its rails and fence, concrete deflector at the seaward end */
  box(b, 54, .3, 54, 0, 0, -13, EARTH); for (const [x, z, w, d] of [[-21, -30, 10, 18], [21.5, -31, 9, 16], [-22.5, -2, 7, 8], [22, 10, 8, 7]]) box(b, w, .08, d, x, .16, z, GRASS);
  box(b, 30, .5, 47, 0, .1, -15.4, DECK); S2(s => { box(b, .5, .1, 46, s * 13, .4, -15.4, GRY); box(b, .3, .06, 46, s * 7.4, .38, -15.4, LINE); for (let i = 0; i < 9; i++) { rod(b, [s * 14.8, .3, 7.6 - i * 3.1], [s * 14.8, 2.9, 7.6 - i * 3.1], .14, .14, GRY2); if (i < 8) for (const y of [1.6, 2.8]) rod(b, [s * 14.8, y, 7.6 - i * 3.1], [s * 14.8, y, 4.5 - i * 3.1], .1, .1, GRY2); } });
  b.lathe([[3.6, .36], [3.6, .42], [2.9, .42], [2.9, .36]], 0, 0, 0, 't', { axis: 'y', seg: 24, crease: .3 }); b.cyl(1.9, .1, 0, .38, 0, 'k', { seg: 20 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, PI / 4 + k * HP, () => { box(b, .7, 1.5, 1, 0, 1, 1.75, ORG); }); b.lathe([[1.95, 1.6], [1.95, 2], [1.2, 2], [1.2, 1.6]], 0, 0, 0, ORG, { axis: 'y', seg: 16, crease: .3 });
  b.ext([[5, .3], [12.4, .3], [12.4, 3.4], [11.4, 3.4], [8, 1.2]], 9, 0, 0, 0, CONC, { bevel: .05 }); S2(s => box(b, .7, 3.2, 7, s * 4.9, 1.7, 9, CONC));
  strongback(b); shelter(b, -24.6 + 0, 14.6);
  S2(s => b.at(s * 20.2, 0, 1.4, 0, () => mast(b))); for (const [x, z, a] of [[-19.5, 11, 2.2], [19.5, 11, -2.2], [-19.5, -12.5, 1.1], [19.5, -12.5, -1.1]]) b.at(x, 0, z, 0, () => lights(b, a));
  for (const [x, z, h] of [[-24.5, -36, 8], [-20, -37.5, 7], [-17, -33, 6], [-24, -30, 6.5], [-18.5, -26, 7], [-24.6, -23.5, 6], [24, -37, 7.5], [19.5, -36, 6.5], [24.6, -31, 6], [18.5, -29, 7.2], [23.4, -25, 6.4], [-25, 8, 5.5], [25, 5.4, 5]]) pine(b, x, .1, z, h, h > 6.4 ? 0x37492c : 0x465a30);
}
