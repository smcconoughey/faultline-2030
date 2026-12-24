import { surf } from '../kit.js';
import { HP, PI } from '../util.js';
import { flag, whip, WARM } from '../models_bld.js';
import { S2, rod } from '../units/east_kit.js';
import { hi, raw } from './eastkit.js';

/* National Defence Management Centre on Frunzenskaya embankment, Moscow. Ratios from a square-on photo across the river:
   central block 1.21 wide to 1 high, wings .65, gateways .59, rear towers 1.42 high and .58 of the block's width.
   The wings keep their window spacing but lose bays to fit the plot. Front along +z, y = 0 is the pavement */
const STN = 0xded8cc, STN2 = 0xc9c1b3, SAND = 0xd9c79c, SAND2 = 0xbfae84, ROOF = 0x84878a, ROOF2 = 0x5f6468, PAVE = 0xa9a59c, FENCE = 0x6a4038;
const PANE = [0x222c34, 0, 0, .5, 0, .2], BRONZE = [0x35383a, 0, 0, .55, 0, .5], BLUE = [0x5d86a8, 0, 0, .55, 0, .16], MULL = [0x3f5f7b, 0, 0, .4, 0, .4], RIM = [0xb9b096, 0, 0, .2, 0, .6], RED = [0xff5a2a, 0, 0, 0, 1.2, .3], LAMP = [0xfff0c8, 0, 0, 0, 1.4, .3];
surf([STN, STN2], 'plaster'); surf([SAND, SAND2], 'tile'); surf([ROOF, ROOF2, PAVE], 'concrete');
const box = (b, w, h, d, x, y, z, c, o) => b.box(w, h, d, x, y, z, c, { bevel: 0, ...o });

/* visible faces of a bar standing on a wall: front plus its sides (v) or its top and bottom (h) */
const quad = (o, a, c, d, e) => o.push(...a, ...c, ...d, ...a, ...d, ...e);
const front = (o, x0, x1, y0, y1, z) => quad(o, [x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]);
const bar = (o, x0, x1, y0, y1, z, v) => { front(o, x0, x1, y0, y1, z); if (v) { quad(o, [x1, y0, z], [x1, y0, 0], [x1, y1, 0], [x1, y1, z]); quad(o, [x0, y0, 0], [x0, y0, z], [x0, y1, z], [x0, y1, 0]); } else { quad(o, [x0, y1, z], [x1, y1, z], [x1, y1, 0], [x0, y1, 0]); quad(o, [x0, y0, 0], [x1, y0, 0], [x1, y0, z], [x0, y0, z]); } };
/* window wall on the plane z = 0: glass behind sill bands behind piers. nx bays between x0 and x1, ny floors between y0 and y1 */
function bays(b, x0, x1, y0, y1, nx, ny, c, o = {}) {
  const w = (x1 - x0) / nx, h = (y1 - y0) / ny, p = o.pier ?? .44, s = o.sill ?? .4, g = [], l = [], m = []; front(g, x0, x1, y0, y1, .025);
  for (let j = 0; j <= ny; j++) bar(m, x0, x1, y0 + (j - s / 2) * h, y0 + (j + s / 2) * h, .05, 0); for (let i = 0; i <= nx; i++) bar(m, x0 + (i - p / 2) * w, x0 + (i + p / 2) * w, y0 - h * s / 2, y1 + h * s / 2, .08, 1);
  for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) if ((i * 7 + j * 5 + nx) % 17 === 3) front(l, x0 + (i + p / 2) * w, x0 + (i + 1 - p / 2) * w, y0 + (j + s / 2) * h, y0 + (j + 1 - s / 2) * h, .035);
  raw(b, g, PANE); raw(b, m, c); raw(b, l, WARM);
}
/* single windows [x, y, w, h] */
const holes = (b, q) => { const g = []; for (const [x, y, w, h] of q) front(g, x - w / 2, x + w / 2, y - h / 2, y + h / 2, .022); raw(b, g, PANE); };
const seq = (n, f) => Array.from({ length: n }, (_, i) => f(i));
/* the same on all four sides of a w × d block */
const sides = (b, w, d, f) => { for (const [a, l, t] of [[0, w, d], [PI, w, d], [HP, d, w], [-HP, d, w]]) b.at(Math.sin(a) * t / 2, 0, Math.cos(a) * t / 2, a, () => f(l, a)); };
const cornice = (b, w, d, y, h, out, c, x = 0, z = 0) => b.box(w + out * 2, h, d + out * 2, x, y, z, c, { bevel: .02 });
const roof = (b, w, d, y, x = 0, z = 0, c = ROOF) => { box(b, w - .16, .06, d - .16, x, y + .02, z, c); S2(s => { box(b, w, .14, .08, x, y + .05, z + s * (d / 2 - .04), STN2); box(b, .08, .14, d - .16, x + s * (w / 2 - .04), y + .05, z, STN2); }); };

/* Pantsir turret on the roof, as the ministry has had since January 2023; .2 units a metre so that it can be made out */
const pantsir = b => b.at(0, .05, 0, -.7, () => {
  const c = 0x4c5940, d = 0x353f30; b.cyl(.3, .08, 0, .04, 0, d, { seg: 14 }); b.loft([[0, .15, .24], [.2, .12, .15]].map(([at, w, l]) => ({ at, pts: [[-w, -l], [w, -l], [w, l], [-w, l]] })), 0, .08, 0, c, { axis: 'y' }); b.cyl(.09, .1, 0, .2, .26, d, { rx: HP, seg: 10 });
  S2(s => { box(b, .13, .06, .3, s * .18, .17, 0, d); b.at(s * .27, .25, .02, [-.16, 0, 0], () => { for (const x of [-.035, .035]) for (const y of [-.06, 0, .06]) b.cyl(.024, .62, x, y, .04, c, { rx: HP, seg: 6 }); box(b, .16, .19, .05, 0, 0, -.12, d); }); b.at(s * .13, .24, .2, [-.16, 0, 0], () => box(b, .035, .035, .5, 0, 0, .1, 'k')); });
  b.box(.34, .24, .05, 0, .43, -.18, c, { rx: -.22, bevel: .02 }); box(b, .06, .14, .06, 0, .28, -.2, d);
});

export function ndmc(b) {
  const W = 5, H = 4.3, D = 1.9, F = 2.75;
  /* central block: seven floors of paired windows between piers, attic with reliefs, bronze banners and the flag */
  b.at(0, 0, F - D / 2, 0, () => {
    box(b, W, H - .1, D, 0, (H - .1) / 2, 0, STN); b.box(W + .16, .5, D + .16, 0, .25, 0, STN2, { bevel: .02 }); cornice(b, W, D, .56, .06, .1, STN); cornice(b, W, D, 3.42, .1, .1, STN); cornice(b, W, D, 3.62, .05, .06, STN2); cornice(b, W, D, H - .11, .12, .12, STN); cornice(b, W, D, H + .02, .12, .04, STN2);
    sides(b, W, D, (l, a) => { const n = l > 3 ? 15 : 5; holes(b, seq(n, i => [(i - (n - 1) / 2) * (l - .44) / n, 3.53, .09, .09])); if (a === PI) return; bays(b, -l / 2 + .22, l / 2 - .22, .68, 3.3, n, 7, STN, { pier: .46, sill: .32 });
      if (a) return; S2(s => { box(b, 1.5, .36, .05, s * 1.36, 3.88, 0, STN2); for (let i = 0; i < 11; i++) b.box(.09, .27 + (i * 5 % 3) * .02, .1, s * 1.36 + (i - 5) * .128, 3.87, .02, STN, { bevel: .02, rz: (i * 7 % 5 - 2) * .06 }); });
      b.cyl(.2, .1, 0, 3.88, .02, STN2, { rx: HP, seg: 14 }); b.cyl(.13, .14, 0, 3.88, .02, STN, { rx: HP, seg: 10 }); S2(s => box(b, .06, .36, .1, s * .3, 3.88, .02, STN2));
      for (const x of [-.55, 0, .55]) { box(b, .3, .4, .06, x, .3, .08, 'k'); box(b, .36, .05, .1, x, .52, .09, BRONZE); } });
    roof(b, W - .1, D - .1, H + .06); hi(b, 0, H + .06, 0, 0, () => { for (const [x, z, w] of [[-1.7, -.3, .8], [1.6, -.35, 1], [0, -.55, .6]]) b.box(w, .22, .5, x, .13, z, ROOF2, { bevel: .02 });
      b.box(2.1, .1, .16, 0, .06, D / 2 - .14, STN2, { bevel: .02 }); S2(s => { for (let i = 0; i < 6; i++) { const x = s * (.12 + i * .165); rod(b, [x, .06, D / 2 - .14], [x + s * .1, .44, D / 2 - .14], .028, .028, BRONZE); b.ext([[-.07, .08], [.07, .08], [.1, .34], [-.02, .4]], .05, x + s * .07, 0, D / 2 - .14, BRONZE, { ry: HP, bevel: 0 }); } }); b.cyl(.09, .34, 0, .26, D / 2 - .14, BRONZE, { seg: 8, rt: .6 }); });
    b.at(0, H + .1, D / 2 - .4, 0, () => flag(b, 1.15, .52));
  });
  /* steps and the two bronze groups at the entrance */
  for (let i = 0; i < 3; i++) box(b, 2.2 - i * .16, .06, .5 - i * .14, 0, .03 + i * .05, F + .28 - i * .06, STN2);
  S2(s => b.at(s * 1.85, 0, F + .45, 0, () => { b.box(.62, .2, .46, 0, .1, 0, STN2, { bevel: .02 }); for (const [x, h, a] of [[-.18, .34, .25], [0, .5, 0], [.17, .38, -.3]]) { b.lathe([[.1, 0], [.07, h * .5], [.09, h * .76], [.03, h * .86], [.05, h]], x, .2, 0, BRONZE, { axis: 'y', seg: 6 }); rod(b, [x, .2 + h * .7, 0], [x + a * .6, .2 + h * 1.15, .06], .035, .035, BRONZE); } }));

  S2(s => {
    /* gateway with a bronze-grilled arch */
    b.at(s * 3.06, 0, 1.95, 0, () => { box(b, 1.2, 2.5, .8, 0, 1.25, 0, STN); cornice(b, 1.2, .8, 2.5, .1, .04, STN); box(b, 1.2, .06, .9, 0, 2.62, 0, ROOF); box(b, .72, .2, .05, 0, 2.2, .41, STN2);
      b.at(0, 0, .41, 0, () => { box(b, .84, 1.96, .06, 0, .98, 0, STN2); const o = [[-.32, 0], [.32, 0], [.32, 1.42], [.23, 1.66], [0, 1.78], [-.23, 1.66], [-.32, 1.42]]; b.ext(o.map(q => [q[0], q[1]]), .1, 0, 0, 0, 'k', { ry: HP, bevel: 0 }); for (const y of [.62, 1.42]) box(b, .64, .06, .05, 0, y, .06, BRONZE); S2(q => box(b, .05, 1.42, .05, q * .16, .71, .06, BRONZE)); b.cyl(.2, .05, 0, 1.06, .06, BRONZE, { rx: HP, seg: 12 }); }); });
    /* wing along the embankment, turning back down the side street, raised storey next to the gate */
    b.at(s * 4.76, 0, 1.75, 0, () => { const w = 2.2, d = 1.7, h = 2.8; box(b, w, h - .1, d, 0, (h - .1) / 2, 0, STN); box(b, w + .08, .3, d + .08, 0, .15, 0, STN2); cornice(b, w, d, h - .26, .05, .05, STN); cornice(b, w, d, h - .06, .12, .1, STN); roof(b, w, d, h);
      sides(b, w, d, (l, a) => { if (a === PI || a === -s * HP) return; const f = a ? 0 : .42, n = a ? 5 : 5; bays(b, a ? -l / 2 + .2 : s > 0 ? -l / 2 + .12 : -l / 2 + f + .1, a ? l / 2 - .2 : s > 0 ? l / 2 - f - .1 : l / 2 - .12, .52, 2.42, n, 5, STN, { pier: .54, sill: .42 }); if (!a) { b.cyl(.13, .06, s * (l / 2 - .24), 2.1, 0, STN2, { rx: HP, seg: 12 }); for (const y of [1.88, 1.8]) box(b, .2, .03, .06, s * (l / 2 - .24), y, 0, STN2); } });
      b.at(-s * .45, h, .05, 0, () => { box(b, 1.24, .42, 1.3, 0, .2, 0, STN); sides(b, 1.24, 1.3, () => holes(b, seq(4, i => [(i - 1.5) * .29, .22, .12, .18]))); cornice(b, 1.24, 1.3, .42, .08, .06, STN); box(b, 1.2, .05, 1.26, 0, .47, 0, ROOF); }); });
    b.at(s * 5.13, 0, -2.3, 0, () => { const w = 1.46, d = 6.4, h = 2.62; box(b, w, h - .1, d, 0, (h - .1) / 2, 0, STN); box(b, w + .08, .3, d + .08, 0, .15, 0, STN2); cornice(b, w, d, h - .06, .12, .08, STN); roof(b, w, d, h);
      sides(b, w, d, (l, a) => { if (!a) return; const n = l > 3 ? 16 : 4; if (a === -s * HP) return bays(b, -l / 2 + .3, l / 2 - .3, .5, 2.3, 8, 5, STN, { pier: .6, sill: .46 }); bays(b, -l / 2 + .25, l / 2 - .25, .5, 2.3, n, 5, STN, { pier: .54, sill: .42 }); });
      hi(b, 0, h, 0, 0, () => { for (const [z, l] of [[-2.2, .8], [-.4, .5], [1.4, .9]]) b.box(.5, .2, l, 0, .12, z, ROOF2, { bevel: .02 }); b.cyl(.1, .3, .35, .15, .5, RIM, { seg: 8 }); }); });

    /* sandstone tower: punched windows, three string courses, helipad on the roof in the owner's colour */
    b.at(s * 2.86, 0, -1.85, 0, () => { const w = 2.9, d = 2.3, h = 6.1; box(b, w, h - .1, d, 0, (h - .1) / 2, 0, SAND); for (const y of [.57, .69, .845]) { cornice(b, w, d, y * h, .08, .1, SAND2); cornice(b, w, d, y * h - .08, .06, .05, SAND); }
      sides(b, w, d, (l, a) => { const n = l > 2.5 ? 8 : 6, f = (y0, y1, k, o) => bays(b, -l / 2 + .14, l / 2 - .14, y0, y1, n, k, SAND, o); if (a === PI) f(.35, 3.36, 8, { pier: .56, sill: .46 }); else if (a) f(2.6, 3.36, 2, { pier: .56, sill: .46 }); f(3.6, 4.1, 1, { pier: .56, sill: .3 }); f(4.32, 4.98, 2, { pier: .6, sill: .5 });
        holes(b, seq(n * 2, i => [((i >> 1) - (n - 1) / 2) * (l - .28) / n + (i % 2 - .5) * .11, 5.36, .07, .27]).filter(q => a || Math.abs(q[0]) > .5));
        /* two-headed eagle */
        if (!a) b.at(0, 5.5, .04, 0, () => { b.ext([[0, -.26], [.07, -.13], [.2, -.16], [.27, .1], [.2, .22], [.1, .06], [.07, .2], [.09, .27], [0, .3], [-.09, .27], [-.07, .2], [-.1, .06], [-.2, .22], [-.27, .1], [-.2, -.16], [-.07, -.13]], .06, 0, 0, 0, BRONZE, { ry: HP, bevel: 0 }); box(b, .11, .15, .05, 0, -.01, .04, SAND2); }); });
      hi(b, 0, h, 0, 0, () => { box(b, w - .1, .08, d - .1, 0, -.06, 0, ROOF); box(b, w - .3, .06, d - .3, 0, .01, 0, 't');
        S2(q => { for (const o of [.02, .2]) { box(b, w + .4, .035, .035, 0, .03, q * (d / 2 + o), RIM); box(b, .035, .035, d + .4, q * (w / 2 + o), .03, 0, RIM); } for (let i = 0; i < 9; i++) box(b, .03, .03, .22, (i - 4) * w / 8, .03, q * (d / 2 + .11), RIM); for (let i = 0; i < 7; i++) box(b, .22, .03, .03, q * (w / 2 + .11), .03, (i - 3) * d / 6, RIM); for (const x of [-1, 0, 1]) box(b, .05, .05, .05, x * (w / 2 + .18), .07, q * (d / 2 + .18), RED); });
        if (s < 0) { b.torus(.72, .045, 0, .045, 0, 0xf2efe6, { rx: HP, seg: 24 }); S2(q => box(b, .1, .03, .7, q * .22, .055, 0, 0xf2efe6)); box(b, .36, .03, .1, 0, .055, 0, 0xf2efe6); }
        else pantsir(b); }); });
    /* lower part and stair tower behind, towards the middle */
    b.at(s * 1.32, 0, -3.9, 0, () => { box(b, 1.5, 5.6, 1.9, 0, 2.8, 0, SAND); cornice(b, 1.5, 1.9, 5.62, .1, .06, SAND2); cornice(b, 1.5, 1.9, .69 * 6.1, .08, .08, SAND2); box(b, 1.4, .05, 1.8, 0, 5.69, 0, ROOF); b.at(0, 0, -.95, PI, () => bays(b, -.62, .62, .35, 5.3, 4, 13, SAND, { pier: .56, sill: .5 }));
      box(b, .8, .75, .8, -s * .3, 5.95, -.5, SAND); cornice(b, .8, .8, 6.34, .07, .04, SAND2, -s * .3, -.5); hi(b, -s * .3, 6.38, -.5, 0, () => { b.cyl(.1, .16, -.15, .08, .1, 'm', { seg: 8 }); b.cyl(.1, .16, .12, .08, -.12, 'm', { seg: 8 }); whip(b, .25, 0, .2, .7); }); });
  });
  /* glass hall between the towers and the old block, its roof sagging to the middle; flight control cabin behind */
  b.ext([[-3.85, 0], [3.85, 0], [3.85, 4.12], [2.4, 3.86], [0, 3.72], [-2.4, 3.86], [-3.85, 4.12]], 1.5, 0, 0, .06, BLUE, { ry: HP, bevel: 0 });
  S2(s => { for (let i = 0; i < 6; i++) box(b, .03, 1.5, .03, s * (2.6 + i * .24), 3.3 + i * .045, .83, MULL); for (const y of [2.95, 3.3, 3.65]) box(b, 1.35, .03, .03, s * 3.2, y, .83, MULL); for (let i = 0; i < 8; i++) { const x = .25 + i * .5, y = x < 2.4 ? 3.72 + x / 2.4 * .14 : 3.86 + (x - 2.4) / 1.45 * .26; box(b, .03, .03, 1.5, s * x, y + .015, .06, MULL); } });
  b.at(0, 0, -4.2, 0, () => { box(b, 1.2, 4.6, 1.1, 0, 2.3, 0, SAND); cornice(b, 1.2, 1.1, 4.62, .08, .05, SAND2); b.box(.86, .42, .8, 0, 4.88, 0, [0x3c5668, 0, 0, .5, 0, .15], { bevel: .02 }); S2(q => { for (const z of [-.4, 0, .4]) box(b, .05, .42, .05, q * .43, 4.88, z, SAND); }); b.box(.98, .08, .92, 0, 5.12, 0, SAND2, { bevel: .02 }); for (const x of [-.3, 0, .3]) whip(b, x, 5.16, -.1, .6); b.at(0, 0, -.55, PI, () => bays(b, -.5, .5, .35, 4.3, 3, 11, SAND, { pier: .56, sill: .5 })); });

  /* embankment side: paving, spruces in a row, low fence open at the gate */
  box(b, 11.7, .04, 2.95, 0, .02, 4.35, PAVE);
  S2(s => { for (let i = 0; i < 5; i++) b.at(s * (2.35 + i * .8), 0, 4.55, 0, () => { b.cyl(.04, .2, 0, .1, 0, 0x4a3a2c, { seg: 5 }); for (const [y, r, h] of [[.14, .27, .42], [.38, .2, .38], [.62, .13, .34]]) b.lathe([[.001, 0], [r, 0], [.001, h]], 0, y, 0, i % 2 ? 0x2f4a36 : 0x28402f, { axis: 'y', seg: 7 }); });
    for (let i = 0; i < 6; i++) b.box(.12, .34, .12, s * (1.75 + i * .8), .17, 5.6, FENCE, { bevel: .015 }); box(b, 4, .05, .05, s * 3.75, .28, 5.6, BRONZE); box(b, 4, .12, .1, s * 3.75, .08, 5.6, FENCE);
    for (const x of [1.75, 3.55, 5.35]) { b.cyl(.022, 1.1, s * x, .55, 5.2, BRONZE, { seg: 5 }); b.box(.3, .05, .09, s * x, 1.11, 5.2, BRONZE, { bevel: 0 }); S2(q => box(b, .08, .03, .07, s * x + q * .11, 1.075, 5.2, LAMP)); } });
  b.meta.h = 7.2;
}
