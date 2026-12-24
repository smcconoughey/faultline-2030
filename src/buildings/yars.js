import { HP } from '../util.js';
import { PD, PDD, S2, onq, pane, bx, blk, chunk, rod, raise } from '../units/east_kit.js';

/* RS-24 Yars on the sixteen-wheel MZKT-79221, 22 m long, solved from four photos. Metres, first axle at z = 0, nose to +z */
const RUB = [0x1a1a1b, 0, 0, 0, 0, .95], RED = [0x9c1f18, 0, 0, .1, 0, .4], AX = [0, -1.83, -4.28, -5.94, -8.1, -9.78, -11.47, -13.06];
export const YARS_MID = -5.2, KRONA_MID = -8;

/* launch canister, axis at y = 3.35 at the nose cap and 25 cm lower at the tail */
export function canister(b) {
  b.at(0, 3.35, 4.75, [-.012, 0, 0], () => {
    const L = (r, seg = 22, col = 'p') => b.lathe(r, 0, 0, 0, col, { seg, crease: .45 }), ring = (z, r, w = .09, h = .05, col = PD) => L([[r - .02, z - w], [r + h, z - w], [r + h, z + w], [r - .02, z + w]], 16, col);
    L([[1.061, 0], [.97, .13], [.76, .41], [.51, .69], [.29, .91], [.13, 1.03], [.001, 1.07]]); L([[.95, -2.16], [1.061, -1.9], [1.061, 0]]); L([[.8, -20.8], [.82, -20.3], [.95, -20.15], [.95, -2.16]], 20); L([[.78, -20.7], [.78, -21.08], [.92, -21.08], [.92, -20.75], [.8, -20.7]], 18, PDD); b.cyl(.79, .04, 0, 0, -20.95, 'k', { rx: HP, seg: 14 });
    ring(-.42, 1.061, .05, .03, PDD); ring(-1.28, 1.061, .03, .02, PDD); for (const z of [-5.75, -9.05, -12.45, -15.8, -17.4, -18.7]) ring(z, .95);
    /* clamp behind the cab, with its lugs on both flanks */
    ring(-7.65, .95, .3, .09, PD); S2(s => bx(b, .2, 1.0, .42, s * 1.06, .1, -7.65, 'p', .03));
    /* cable run with its covers along the top, pressure line beside it */
    b.box(.36, .1, 16.2, -.12, .96, -12.6, PDD, { bevel: 0 }); for (let i = 0; i < 12; i++) b.box(.3, .1, .7, -.12, 1.04, -5.2 - i * 1.32, 'd', { bevel: 0 }); b.cyl(.075, 14.4, -.72, .72, -12.1, PD, { rx: HP, seg: 6 }); b.cyl(.06, 12.5, .74, .7, -13, PD, { rx: HP, seg: 6 });
    /* channel over the left shoulder of the nose section */
    b.at(0, 0, 0, [0, 0, -.72], () => blk(b, [[.34, .98, -.3], [.3, 1.2, -.42], [.34, .98, -3.1], [.3, 1.22, -3.0], [.2, 1.02, -.12]], 'p', .03)); S2(s => b.box(.06, .3, .36, s * 1.075, .2, -.62, PDD, { bevel: 0 }));
    /* cooling unit on the right: slatted front, mesh side; plain boxes on the left */
    chunk(b, [[-.7, -.05, -2.3], [-.7, .98, -2.3], [-1.5, -.05, -2.82], [-1.5, .98, -2.82], [-1.5, -.05, -4.3], [-1.5, .98, -4.3], [-.7, -.05, -4.3], [-.7, .98, -4.3]], 'p', .025); b.box(.02, .86, 1.3, -1.505, .465, -3.56, PDD, { bevel: 0 }); for (let i = 0; i < 6; i++) { rod(b, [-1.52, .1 + i * .15, -4.2], [-1.52, .1 + i * .15, -2.92], .03, .02, PD); b.box(.86, .06, .05, -1.12, .09 + i * .15, -2.54, PD, { ry: -.576, bevel: 0 }); }
    bx(b, .5, .72, 2.5, 1.18, .12, -5.25, 'p', .03); b.box(.02, .5, .7, 1.44, .12, -4.6, PDD, { bevel: 0 }); b.box(.02, .5, .7, 1.44, .12, -5.7, PDD, { bevel: 0 });
  });
}

export function yars(b) {
  const X = 1.66, R = .8;
  for (const z of AX) S2(s => {
    const L = (r, seg, col) => b.lathe(s > 0 ? r : r.map(q => [q[0], -q[1]]).reverse(), s * 1.37, R, z, col, { axis: 'x', seg, crease: .5 });
    L([[.7, -.29], [R, -.19], [R, .19], [.7, .29], [.45, .26]], 13, RUB); L([[.46, .24], [.33, .13], [.001, .25]], 8, PD);
  });
  for (const z of AX) b.cyl(.13, 2.2, 0, R, z, 'k', { rz: HP, seg: 6 }); b.box(1.7, .9, 17.2, 0, 1.35, -5.9, 'k', { bevel: 0 });

  /* two cabs with the canister between them: a short one on the right, a long crew cab on the left */
  const cab = (s, zb) => {
    const p = (x, y, z) => [s * x, y, z];
    chunk(b, [p(1.715, 1.12, 3.95), p(1.715, 1.98, 3.95), p(1.64, 2.62, 3.86), p(1.52, 2.8, 3.68), p(.8, 1.12, 3.95), p(.8, 1.98, 3.95), p(.92, 2.62, 3.86), p(1.1, 2.8, 3.68), p(1.5, 2.9, 3.0), p(1.1, 2.9, 3.0), p(1.715, 1.12, zb), p(1.715, 2.0, zb), p(1.64, 2.62, zb), p(1.45, 2.86, zb), p(1.1, 2.86, zb), p(.8, 1.12, zb), p(.8, 2.0, zb)], 'p', .035);
    pane(b, onq([p(.86, 2.0, 3.955), p(1.7, 2.0, 3.955), p(1.64, 2.6, 3.87), p(.93, 2.6, 3.87)], .06, .94, .1, .94), .02, 'g', [0, 0, 1]);
    b.box(.1, .1, .03, s * 1.6, 1.32, 3.97, 0xb0561c, { bevel: 0 }); S2(q => b.box(.18, .12, .04, s * (1.36 + q * .12), 1.32, 3.965, q > 0 ? 0xd8d6c6 : 0xcfcab4, { bevel: 0 })); rod(b, p(1.68, 2.36, 3.8), p(1.98, 2.3, 3.9), .035, .035, 'd'); bx(b, .1, .42, .2, s * 1.98, 2.3, 3.9, 'k', .02);
    const Q = [p(1.72, 1.98, 3.9), p(1.72, 1.98, zb), p(1.645, 2.62, zb), p(1.645, 2.62, 3.9)], W = (z0, z1, v0, v1) => pane(b, onq(Q, (3.9 - z0) / (3.9 - zb), (3.9 - z1) / (3.9 - zb), v0, v1), .015, 'g', [s, 0, 0]), seam = z => b.box(.012, 1.1, .02, s * 1.72, 1.62, z, 'k', { bevel: 0 });
    return { p, W, seam };
  };
  { const { W, seam } = cab(-1, 2.6); W(3.44, 2.86, .06, .72); seam(3.52); seam(2.78); b.box(.03, .5, .42, -1.725, 1.55, 3.2, PDD, { bevel: 0 }); }
  { const { p, W, seam } = cab(1, .86); W(3.7, 3.16, .2, .7); W(1.77, 1.38, .05, .5); seam(3.78); seam(3.08); seam(1.86); seam(1.3); const lad = (x, y0, y1, z0, z1, n) => { for (const z of [z0, z1]) rod(b, p(x, y0, z), p(x, y1, z), .035, .035, 'd'); for (let i = 0; i < n; i++) rod(b, p(x, y0 + (i + .5) * (y1 - y0) / n, z0), p(x, y0 + (i + .5) * (y1 - y0) / n, z1), .035, .035, 'd'); }; lad(1.76, 1.1, 2.12, 2.16, 2.46, 5); chunk(b, [p(1.7, .74, 2.6), p(1.7, .74, .92), p(1.7, 1.2, 2.9), p(1.7, 1.2, .92), p(1.3, .74, 2.6), p(1.3, .74, .92), p(1.3, 1.2, 2.9), p(1.3, 1.2, .92)], 'p', .02); }
  /* front end: bumper, radiator set back between the cabs, extinguishers, raked keel plate */
  bx(b, 3.43, .3, .3, 0, 1.27, 3.84, 'd', .03); b.box(1.62, 1.5, .1, 0, 1.9, 2.9, 'k', { bevel: 0 }); bx(b, 1.24, .56, .3, -.1, 1.7, 3.3, PD, .02); for (let i = 0; i < 6; i++) b.box(.06, .46, .04, -.55 + i * .18, 1.7, 3.47, 'k', { bevel: 0 }); b.box(1.6, .08, .1, 0, 2.02, 3.5, PD, { bevel: 0 });
  for (let i = 0; i < 3; i++) { b.cyl(.075, .44, -1.46 + i * .19, 1.72, 4.05, RED, { seg: 8 }); b.cyl(.035, .1, -1.46 + i * .19, 1.98, 4.05, 'k', { seg: 6 }); } b.box(.62, .05, .16, -1.27, 1.47, 4.03, 'd', { bevel: 0 }); blk(b, [[.64, 1.14, 3.92], [.42, .62, 3.66], [.42, .62, 3.5], [.64, 1.14, 3.2]], PD, .02); b.box(.5, .26, .03, 1.27, 1.7, 3.955, PDD, { bevel: 0 }); for (let i = 0; i < 3; i++) b.box(.44, .04, .03, 1.27, 1.62 + i * .08, 3.965, 'k', { bevel: 0 });
  /* ladder frame behind the short cab */
  bx(b, .5, 1.36, .5, -1.44, 1.75, 2.1, PD, .02); for (const z of [1.88, 2.32]) rod(b, [-1.72, 1.06, z], [-1.72, 2.44, z], .04, .04, 'p'); for (let i = 0; i < 8; i++) rod(b, [-1.72, 1.16 + i * .17, 1.88], [-1.72, 1.16 + i * .17, 2.32], .03, .03, 'p');

  /* equipment boxes: lower and shorter in front, one long deck behind the main jacks */
  S2(s => {
    const box = (z0, z1, yb, yt, col = 'p') => { const c = [[1.715, yb], [1.715, yt], [1.32, yt + .2], [.8, yt + .2], [.8, yb]]; chunk(b, [z0, z1].flatMap(z => c.map(q => [s * q[0], q[1], z])), col, .025); };
    const zf = s < 0 ? 1.42 : .82; box(zf, -2.28, 1.88, 2.62); box(-2.92, -13.72, 2.02, 2.8);
    const q = onq([[s * 1.715, 2.62, zf], [s * 1.32, 2.82, zf], [s * 1.32, 2.82, -2.28], [s * 1.715, 2.62, -2.28]], .1, .92, .04, .97), n = [s * .452, .892]; chunk(b, [...q.map(p => [p[0] - n[0] * .02, p[1] - n[1] * .02, p[2]]), ...q.map(p => [p[0] + n[0] * .02, p[1] + n[1] * .02, p[2]])], 't', .006);
    const cut = (z, y0, y1) => b.box(.012, y1 - y0, .025, s * 1.718, (y0 + y1) / 2, z, 'k', { bevel: 0 }); for (const z of [.1, -.75]) cut(z, 1.92, 2.58); for (const z of [-4.6, -6.3, -8.4, -10.4, -12.1]) cut(z, 2.06, 2.76); b.box(.02, .3, .5, s * 1.72, 2.4, -5.4, PDD, { bevel: 0 }); b.box(.02, .3, .7, s * 1.72, 2.4, -9.4, PDD, { bevel: 0 }); b.box(.02, .06, 10.6, s * 1.72, 2.06, -8.3, PDD, { bevel: 0 });
    /* main and rear jacks, wheel arch bracket */
    bx(b, .4, 2.2, .56, s * 1.54, 1.8, -2.6, 'p', .03); b.cyl(.13, .5, s * 1.54, .55, -2.6, 's', { seg: 8 }); bx(b, .46, 1.75, .5, s * 1.46, 1.5, -14.3, 'p', .03); b.cyl(.13, .4, s * 1.46, .5, -14.3, 's', { seg: 8 }); if (s < 0) chunk(b, [[-1.7, .86, 1.8], [-1.7, .86, 1.5], [-1.7, 1.9, 1.84], [-1.7, 1.9, .9], [-1.3, .86, 1.8], [-1.3, .86, 1.5], [-1.3, 1.9, 1.84], [-1.3, 1.9, .9]], 'p', .02);
    /* cradle under the tail of the canister */
    chunk(b, [[s * 1.0, 1.7, -13.7], [s * 1.0, 1.7, -14.7], [s * 1.0, 3.2, -14.1], [s * 1.0, 3.2, -14.6], [s * .78, 1.7, -13.7], [s * .78, 1.7, -14.7], [s * .92, 3.2, -14.1], [s * .92, 3.2, -14.6]], PD, .02); bx(b, .3, .55, .5, s * .82, 2.55, -2.9, PDD, .02);
  });
  bx(b, 2.5, 1.3, .3, 0, 1.5, -14.2, PD, .03); b.box(1.6, .1, 16, 0, 2.1, -5.8, 'k', { bevel: 0 });
  /* two ducts from the left deck up over the canister */
  for (const z of [-9.5, -9.95]) b.tube([[1.42, 2.85, z], [1.42, 3.7, z], [1.18, 4.08, z + .15], [1.0, 4.1, z + .9]], .13, PD, { seg: 7, n: 8 });
  canister(b);
}

/* Krona garage, 26 × 6.6 m: the roof runs aside over the last quarter so that a launcher inside can stand its canister up */
export function krona(b) {
  const W = 3.3, z0 = -21.5, z1 = 4.5, zr = -14, WL = [0x46594e, 0, 0, .3, 0, .6], RF = [0x7d8a86, 0, 0, .35, 0, .5], WH = [0xc9ccc6, 0, 0, .1, 0, .6], ry = x => 5.45 + (x + W) / (2 * W) * 1.75;
  /* corrugated walls, the far one taller */
  S2(s => { const h = ry(s * W); bx(b, .16, h, z1 - z0, s * W, h / 2, (z0 + z1) / 2, WL, .02); for (let z = z0 + .5; z < z1; z += 1.3) b.box(.08, h - .1, .12, s * (W + .1), h / 2, z, PDD, { bevel: 0 }); b.box(.3, .3, z1 - z0, s * (W + .04), .15, (z0 + z1) / 2, 0x8d8f88, { bevel: 0 }); });
  b.box(2 * W, .05, z1 - z0, 0, .03, (z0 + z1) / 2, 0x55574f, { bevel: 0 });
  const slab = (za, zb, col, up = 0, t = .22) => chunk(b, [za, zb].flatMap(z => [[-W - .35, ry(-W - .35) + up, z], [W + .1, ry(W + .1) + up, z], [-W - .35, ry(-W - .35) + up - t, z], [W + .1, ry(W + .1) + up - t, z]]), col, .03);
  slab(zr, z1 + .3, RF); slab(-9.5, -4.6, 't', .05, .1); for (let z = zr + .9; z < z1; z += 1.7) rod(b, [-W - .3, ry(-W - .3) + .02, z], [W, ry(W) + .02, z], .07, .09, PD);
  /* lattice girder the roof runs on */
  for (const y of [7.25, 8.6]) b.box(.2, .2, z1 - zr + 1.4, W + .5, y, (zr + z1) / 2 + .5, WH, { bevel: 0 }); const n = 11, d = (z1 - zr) / n; for (let i = 0; i < n; i++) { const z = zr + i * d; rod(b, [W + .5, i % 2 ? 7.25 : 8.6, z], [W + .5, i % 2 ? 8.6 : 7.25, z + d], .1, .1, WH); if (i % 3 === 0) b.box(.16, 1.3, .16, W + .5, 7.9, z, WH, { bevel: 0 }); }
  for (const z of [zr + .4, (zr + z1) / 2, z1 + .3]) b.box(.22, 7.2, .22, W + .5, 3.6, z, WH, { bevel: 0 }); b.box(.2, 5.4, .2, -W - .1, 2.7, z1 + .3, WH, { bevel: 0 }); rod(b, [-W - .1, 5.3, z1 + .3], [W + .5, 7.2, z1 + .3], .16, .16, WH);
  /* end doors swung open: white leaves */
  S2(s => { b.at(s * (W + .05), 2.55, z1 + .1, s * .75, () => bx(b, .14, 5.0, 1.5, 0, 0, .75, WH, .02)); b.at(s * (W + .05), 2.55, z0 - .1, -s * .75, () => bx(b, .14, 5.0, 1.5, 0, 0, -.75, WH, .02)); });
  /* the launcher inside, only what shows: rear deck, rams, canister upright on the ground */
  bx(b, 3.4, .8, 9, 0, 2.4, -9.6, 'p', .03); bx(b, 2.6, 1.6, 1.0, 0, 1.4, -14.6, PD, .03);
  const at = raise(b, HP - .012, 1.85, -14.6, () => canister(b)), t = at([0, 2.4, -10.6]); S2(s => { const p = [s * .55, 2.7, -7.4], q = [s * .55, t[1], t[2]], m = p.map((v, i) => v + (q[i] - v) * .5); rod(b, p, m, .3, .3, 'p'); rod(b, m, q, .2, .2, 's'); });
}
