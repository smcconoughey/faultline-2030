/* Destroyers and frigates, drawn in metres from published dimensions and broadside photographs. z runs from the stern. */
import { HP, PI } from '../util.js';
import { c, METAL, TEAM, GLASS, LINE, YEL, RED, SOOT, DOME, DARK, TUBE, hull, upper, mass, blk, plate, number, rod, post, whip, ball, dome, bin, rail, edge, cells, strip, flight, rib, rafts, buoy, anchors, capstans, colours, streamer, mount, phalanx, rotary, launcher, decoys, face, spin, yard, launch, skin } from './fleet_kit.js';

/* one paint per navy */
const US = { hull: c(0x737e88, .1, .6), up: c(0x808b94, .08, .6), deck: c(0x44494f, .03, .92), trim: c(0x626d76, .15, .6), lid: c(0x8b8f90, .1, .6), pad: c(0x33373c, 0, .95), num: c(0xd9dcda, 0, .6), shade: c(0x23272b, 0, .7), boot: SOOT };
const RN = { hull: c(0x848c8b, .08, .6), up: c(0x8f9796, .06, .6), deck: c(0x5b605f, .03, .92), trim: c(0x7a817f, .12, .6), lid: c(0x9ea4a2, .06, .55), pad: c(0x474c4c, 0, .95), num: c(0x1d2022, 0, .6), boot: SOOT };
const CN = { hull: c(0x8ba2b5, .05, .58), up: c(0x98afc0, .04, .58), deck: c(0x505c69, .03, .92), trim: c(0x72838f, .1, .58), lid: c(0x8c9aa5, .1, .55), pad: c(0x3b444e, 0, .95), num: c(0xeceeea, 0, .55), shade: c(0x3c464f, 0, .7), boot: c(0x5b2622, .02, .75) };
const RU = { hull: c(0x53616e, .1, .62), up: c(0x5f6d7a, .08, .62), deck: c(0x6b3d33, .02, .92), trim: c(0x495560, .12, .62), lid: c(0x7f8c96, .1, .6), pad: c(0x51302a, 0, .95), num: c(0xe6e8e4, 0, .6), shade: c(0x262c32, 0, .7), boot: c(0x5a2a24, .02, .78) };

/* round exhaust with cooling rings */
const pipe = (b, x, y, z, r, h) => b.lathe([[r, 0], [r, h * .2], [r * 1.12, h * .22], [r * 1.12, h * .4], [r, h * .42], [r, h * .55], [r * 1.12, h * .57], [r * 1.12, h * .76], [r, h * .78], [r * 1.05, h], [r * .8, h], [r * .8, h * .7], [0, h * .7]], x, y, z, SOOT, { axis: 'y', seg: 14, crease: .5 });
/* square tapering mast leg: [x, y, z, half width] at foot and head */
const leg = (b, p, q, col) => b.loft([p, q].map(([x, y, z, w]) => ({ at: y, pts: [[x + w, z - w], [x + w, z + w], [x - w, z + w], [x - w, z - w]] })), 0, 0, 0, col, { axis: 'y', crease: .5 });
/* illuminator dish on its pedestal */
const dish = (b, x, y, z, r, dir, v, el = .35) => { b.cyl(.55, 1.6, x, y + .8, z, v.trim, { seg: 8 }); b.box(1.3, .9, .9, x, y + 1.8, z, v.up, { bevel: .1 }); b.lathe([[.15, 0], [r * .55, .12], [r, .5], [r * .97, .56], [r * .5, .2], [0, .1]], x, y + 2.2, z + dir * .4, DOME, { rx: dir > 0 ? -el : PI + el, seg: 16 }); };

/* Arleigh Burke, Flight IIA: 155.3 x 20.2 m */
function burke(b) {
  const v = US, L = 155.3, up = v.up;
  const H = hull(b, { L, rake: 11.5, stem: .85, tr: 1.8, d: 3.4, boot: [.9], sheer: [[0, 5.2], [.2, 5.3], [.45, 6.2], [.65, 7], [.8, 8], [.92, 9.5], [1, 10.9]], deck: [[0, 8.3], [.1, 9], [.25, 9.8], [.42, 10.1], [.62, 10], [.73, 9], [.83, 6.9], [.91, 4.4], [.97, 1.8], [1, .15]], wl: [[0, 7.3], [.15, 8.6], [.4, 9], [.55, 8.7], [.7, 6.9], [.82, 4.2], [.92, 1.6], [1, .04]], flare: [[0, .9], [.6, 1], [.8, 1.7], [1, 2.4]] }, v);
  flight(b, H, 1, 25.6, v, { mark: 'us', zc: 12.6, r: 5 });
  /* hangars with the after missile cells between them */
  const h0 = blk(b, { z0: 25.8, z1: 34.5, w: 7.7, y0: 5.2, y1: 11.2, la: .06, lb: .04, lf: 0 }, up); b.sym(s => { h0.put(0, -1, 7.7, s * 4.4, 4.6, 4.5, .12, v.trim); for (const k of [-.9, 0, .9]) h0.put(0, -1, 7.7 + k * 1.3, s * 4.4, 4.5, .1, .2, up); h0.put(s, 0, 8, -1, 1.8, 2.6, .8, v.trim); });
  const U1 = upper(b, H, { z0: 33, z1: 60.5, top: 11.2, lean: .13, lb: .55, lf: .1 }, v); h0.roof(v.deck);
  cells(b, 8.4, 9, 0, 11.2, 43.5, 8, 8, v); b.box(8.4, .06, 6.6, .9, 11.26, 30, TEAM, { bevel: 0 }); dome(b, -5.4, 11.2, 30.6, 1.2, DOME, .4, v.trim); b.box(1.3, 1.3, 1.6, 6.2, 11.85, 28.4, up); rail(b, [[6.9, 11.2, 26.4], [6.9, 11.2, 33], [8.3, 11.2, 36], [8.6, 11.2, 51.5]]);
  const cp = blk(b, { z0: 51.5, z1: 60, w: 4.4, y0: 11.2, y1: 13.3, cb: [1.4, 1.2] }, up); cp.roof(v.deck); phalanx(b, 0, 13.3, 54.4, -1, v);
  /* after deckhouse and stack, boats on the starboard side */
  const d1 = blk(b, { z0: 60, z1: 80, w: 6.6, y0: 6.2, y1: 13.2, la: .05, lf: .06, lb: 0 }, up); d1.roof(v.deck); const m1 = blk(b, { z0: 58.5, z1: 69, w: 4.2, y0: 13.2, y1: 17.2, la: .08, lb: .2, lf: 0 }, up); dish(b, 0, 17.2, 62.2, 1.25, -1, v);
  const s1 = blk(b, { z0: 65.5, z1: 79, w: 5.6, y0: 13.2, y1: 21.6, la: .12, lb: .24, lf: .14 }, up); s1.wrap(20.2, 21.65, TEAM); s1.roof(v.deck); dish(b, 0, 21.6, 69, 1.2, -1, v); b.sym(s => { pipe(b, s * 1.75, 21.6, 72, 1.35, 1.9); pipe(b, s * 1.55, 21.6, 75.6, 1.15, 1.9); });
  b.sym(s => { for (let i = 0; i < 5; i++) if (i !== 2) s1.vent(s, 0, 17, -3.6 + i * 2.1, 1.7, 2.1, DARK, 5); for (let i = 0; i < 4; i++) d1.vent(s, 0, 11.6, -7 + i * 2, 1.7, 2.1, DARK, 5); d1.door(s, 0, 5, v.trim); });
  for (const z of [65.6, 75.4]) { rib(b, -8.4, 7.4, z, 1.05); b.box(1.2, .9, 5.4, -8.4, 7, z, v.trim); post(b, -7, 6.8, z + 4.3, 4.4, .22, up); } rafts(b, 8.4, 6.5, 62.5, 5);
  /* boat crane and torpedo tubes between the stacks */
  b.cyl(.6, 4, 3.6, 8.6, 82.3, up, { seg: 10 }); rod(b, [3.6, 10.4, 82.3], [3.6, 11.6, 74.5], .3, up, 6); b.sym(s => { for (const [x, y] of [[-.4, .6], [.4, .6], [0, 1.25]]) b.cyl(.32, 3.6, s * 7.6 + x, 6.6 + y, 84, up, { rx: HP, seg: 8 }); });
  /* forward stack and deckhouse */
  const d2 = blk(b, { z0: 84.5, z1: 97.5, w: 6.4, y0: 6.4, y1: 13.4, la: .04, lb: .1, lf: 0 }, up); d2.roof(v.deck); const s2 = blk(b, { z0: 84.8, z1: 97, w: 5.2, y0: 13.4, y1: 21.8, la: .12, lb: .17, lf: .1 }, up); s2.wrap(20.4, 21.85, TEAM); s2.roof(v.deck); b.sym(s => { pipe(b, s * 1.6, 21.8, 88.6, 1.15, 1.9); pipe(b, s * 1.75, 21.8, 92.6, 1.35, 1.9); for (let i = 0; i < 3; i++) s2.vent(s, 0, 16.6, -2.6 + i * 2.2, 1.8, 2.3, DARK, 5); d2.door(s, 0, -3, v.trim); });
  const U2 = upper(b, H, { z0: 95.5, z1: 118, top: 13, lean: .13, lb: .1, lf: .2 }, v); b.sym(s => { for (let i = 0; i < 3; i++) plate(b, U2, s, 97 + i * 2, 98.7 + i * 2, 10.2, 12.4, DARK, { off: .08 }); }); rail(b, [[8.6, 13, 96], [8.4, 13, 108], [7.6, 13, 116], [0, 13, 116.4]]);
  const fr = blk(b, { z0: 110, z1: 117, w: 4.6, y0: 13, y1: 15.6, cf: [1.6, 1.4], lf: .2 }, up); fr.roof(v.deck);
  /* bridge and the four radar faces: the corners are cut back at 45 degrees to carry them */
  const br = blk(b, { z0: 96.5, z1: 114.6, w: 8.3, y0: 13, y1: 20.4, la: .19, lf: .24, lb: .16, cf: [4.4, 4.4], cb: [4.4, 4.4], cft: [3.5, 3.5], cbt: [3.5, 3.5] }, up); br.roof(v.deck);
  const AR = c(0x9c9581, .02, .65); for (const s of [1, -1]) { face(b, br, s * .7, .7, 16.1, 4.5, 4.9, v.trim, AR); face(b, br, s * .7, -.7, 16.4, 4.5, 4.9, v.trim, AR); } br.glaze(19.2, 1.05, { side: .34 });
  b.sym(s => { b.box(3.4, 1.3, 3.2, s * 7.9, 17.4, 106.2, up, { bevel: .1 }); b.box(3, .12, 2.8, s * 7.9, 18.1, 106.2, v.deck, { bevel: 0 }); launcher(b, s * 8.2, 13, 103.4, 1, 3, 2, v, { l: 1.8 }); });
  const pl = blk(b, { z0: 99, z1: 109, w: 3.4, y0: 20.4, y1: 22.6, lf: .15 }, up); pl.roof(v.deck); dish(b, 0, 22.6, 106.6, 1.2, 1, v); b.sym(s => { dome(b, s * 4.8, 20.4, 110.4, 1.35, DOME, .3, up); dome(b, s * 5.2, 20.4, 101.5, 1.25, DOME, .3, up); });
  /* raked mast on three legs: swept yards, a platform forward of each, the navigation radar on the lower one */
  const zm = y => 102.6 - (y - 21) * .2, T = v.trim; leg(b, [0, 20.4, zm(20.4), 1.2], [0, 41, zm(41), .78], T); b.sym(s => leg(b, [s * 3.3, 20.4, 96.6, .45], [s * .6, 32, zm(32) - .7, .36], T));
  for (const [y, w, back, fwd, wd] of [[32.4, 7, 4.8, 4.6, 3.2], [37.8, 5.2, 2.8, 3, 2.8]]) {
    const z = zm(y); b.box(wd, .22, fwd + 1, 0, y, z + fwd / 2, T, { bevel: 0 }); rail(b, [[wd / 2, y, z - .4], [wd / 2, y, z + fwd]], { mid: 0, h: .9 }); rod(b, [0, y, z + fwd - .3], [0, y - 3, zm(y - 3)], .13, T, 4);
    b.sym(s => { rod(b, [s * .5, y, z], [s * w, y, z - back], .2, T, 5); rod(b, [s * .5, y + .95, z], [s * w, y + .95, z - back], .06, T, 3); rod(b, [s * w * .62, y, z - back * .62], [s * .4, y - 3, zm(y - 3)], .12, T, 4); post(b, s * w, y, z - back, 2.6, .08, METAL); b.box(.7, .8, .7, s * w * .6, y + .45, z - back * .6, up, { bevel: 0 }); b.box(.5, .6, .5, s * w * .9, y + .4, z - back * .9, DOME, { bevel: 0 }); });
  }
  for (const [y, w, d] of [[26.2, 4.2, 3.4], [29.2, 2.8, 4.6]]) { const z = zm(y) + d * .2; b.box(w, .2, d, 0, y, z, T, { bevel: 0 }); rail(b, [[w / 2, y, z - d / 2], [w / 2, y, z + d / 2]], { mid: 0, h: .9 }); b.sym(s => { b.box(.9, 1.3, 1.1, s * (w / 2 - .5), y + .75, z - d * .3, up, { bevel: .08 }); rod(b, [s * w * .45, y, z + d * .3], [s * .5, y - 2, zm(y - 2)], .1, T, 4); }); }
  { const z = zm(40.6); b.cyl(1.9, .25, 0, 40.6, z, T, { seg: 14 }); b.sym(s => b.box(1, 1.3, 1, s * 1.35, 39.6, z, up, { bevel: .1 })); dome(b, 0, 40.7, z + 1.3, .85, DOME, .2, up); rod(b, [0, 40.6, z - .9], [0, 44, z - 1.6], .26, T, 6); b.lathe([[.4, 0], [.75, .3], [.8, 1.5], [.45, 1.8], [.3, 2.1], [.9, 2.2], [.9, 2.4], [0, 2.4]], 0, 43.6, z - 1.6, DOME, { axis: 'y', seg: 12 }); }
  spin(b, 0, 33.4, zm(32.4) + 3.4, () => { b.cyl(.3, .9, 0, 32.95, zm(32.4) + 3.4, METAL, { seg: 8 }); b.box(3.4, .5, .45, 0, 33.6, zm(32.4) + 3.4, DOME); });
  b.sym(s => rod(b, [s * 1.4, 21.4, 85.6], [s * 1.4, 26.6, 80.6], .11, METAL, 4));
  /* fo'c'sle */
  cells(b, 8.4, 4.7, 0, H.y(123), 122.6, 4, 8, v); const yg = H.y(130);
  mount(b, 0, yg, 130.2, { h: 2.2, f: 2, len: 6.4, r: .15 }, () => { b.cyl(1.9, .35, 0, yg + .15, 130.2, v.trim, { seg: 18 }); mass(b, { y0: yg + .3, y1: yg + 3.4, bot: [[1.1, 127.6], [1.65, 128.8], [1.5, 131.2], [.75, 132.4]], top: [[.75, 128.3], [.95, 128.9], [.85, 130.4], [.5, 131]] }, up); });
  { const y = H.y(140) + .1; strip(b, 0, y - .15, 136.4, 8, .25); strip(b, 0, y + .22, 143, 6, .25); b.sym(s => strip(b, s * 3.9, y + .02, 139.7, .25, 6.6, LINE, -s * .14)); }
  capstans(b, H, 144.5, v); anchors(b, H, 148.6, 7.6, v); number(b, H, 87, 143.4, 6.7, 3, v.num, { shade: v.shade }); number(b, H, 87, 5.6, 3.6, 1.1, v.num, {}); rail(b, edge(H, 118.6, 152.6, 9)); rail(b, edge(H, 61, 95, 4)); whip(b, 4.2, 21.6, 77.5, 9); whip(b, -3.2, 20.4, 98, 8);
  colours(b, H, { w: 5.2, h: 7 }); streamer(b, 0, 36.6, zm(36.6) - 1); launch(b, L, 10.6);
}

/* Type 45: 152.4 x 21.2 m */
function type45(b) {
  const v = RN, L = 152.4, up = v.up, BK = c(0x23272a, .1, .7), RD = c(0xb9c1c0, .02, .5);
  const H = hull(b, { L, rake: 8, stem: 1, tr: 2.4, d: 3.4, boot: [1], sheer: [[0, 6.2], [.3, 6.3], [.6, 6.8], [.8, 7.7], [.92, 8.8], [1, 9.8]], deck: [[0, 9.1], [.12, 9.9], [.32, 10.6], [.6, 10.6], [.72, 9.8], [.82, 7.8], [.9, 5.2], [.96, 2.5], [1, .18]], wl: [[0, 8], [.2, 9.3], [.45, 9.8], [.6, 9.2], [.74, 6.9], [.86, 3.7], [.95, 1.2], [1, .04]], flare: [[0, 1], [.65, 1], [.82, 1.5], [1, 2]] }, v);
  flight(b, H, 1, 25.6, v, { mark: 'uk', zc: 12, r: 5 });
  const U = upper(b, H, { z0: 26, z1: 104.5, top: [[26, 15.2], [28.5, 15], [29.5, 13.6], [48.5, 13.6], [51, 11.6], [104.5, 11.6]], drop: [[26, 1.6], [48.5, .5], [51, 1], [91, 1], [91.5, 0], [104.5, 0]], lean: .24, lb: .4, lf: .85 }, v), dk = 10.6;
  U.panel(0, -4.4, 4.4, 6.7, 12.2, v.trim); for (const y of [7.8, 8.9, 10, 11.1]) U.panel(0, -4.3, 4.3, y, y + .1, up, .1); b.sym(s => { U.panel(0, s > 0 ? 5.4 : -7, s > 0 ? 7 : -5.4, 6.6, 8.9, v.trim); plate(b, U, s, 33.5, 43.5, 7.6, 12, v.trim, { off: .05 }); plate(b, U, s, 33.7, 43.3, 7.8, 11.8, up, { off: .08 }); for (const z of [34.6, 41]) for (let i = 0; i < 4; i++) plate(b, U, s, z, z + 1.5, 8.2 + i * .9, 8.75 + i * .9, SOOT, { off: .11 }); });
  b.box(9.4, .06, 7, 0, 13.16, 35.4, TEAM, { bevel: 0 }); whip(b, 5, 13, 30.5, 9);
  /* after funnel, long-range radar tower */
  const f2 = blk(b, { z0: 36.8, z1: 43, w: 3.4, y0: 13, y1: 18, la: .08, lb: .1, cb: [.8, .8] }, up); f2.roof(BK, .1); f2.wrap(17.3, 18.05, BK); b.sym(s => pipe(b, s * 1.2, 17.6, 39.8, .9, 1.4));
  const tw = blk(b, { z0: 42.6, z1: 54, w: 4.9, y0: 10.6, y1: 21.4, la: .16, lb: .22, lf: .36, cf: [1, 1], cb: [.8, .8] }, up); tw.roof(v.deck); tw.put(0, -1, 17.4, 0, 3.7, 7.6, .12, BK);
  spin(b, 0, 21.6, 47.6, () => { b.cyl(1.3, 1, 0, 22, 47.6, BK, { seg: 14 }); b.box(8.2, 4.1, 1, 0, 24.7, 47.4, BK, { rx: .16, bevel: .1 }); for (let i = 0; i < 7; i++) b.box(8, .09, .12, 0, 23.1 + i * .55, 47.98 - i * .088, DARK, { rx: .16, bevel: 0 }); b.box(5, .9, 1.4, 0, 22.7, 46.6, BK, { rx: .16 }); });
  /* pole mast */
  const a1 = blk(b, { z0: 54, z1: 65, w: 4.7, y0: dk, y1: 15.6, la: .08, lb: .05, lf: .1, cf: [.8, .8] }, up); a1.roof(v.deck); b.sym(s => { a1.vent(s, 0, 13.2, 1.5, 1.8, 2, DARK, 5); a1.door(s, 0, -3, v.trim); });
  blk(b, { z0: 56.8, z1: 62, w: 2.3, y0: 15.6, y1: 23.4, la: .14, lb: .1, lf: .22 }, BK); b.box(1.6, .25, 3.6, 0, 22.2, 60.6, BK, { bevel: 0 }); post(b, 0, 23.4, 58.9, 14.6, .34, BK, { rt: .45 }); for (const y of [26, 28.2, 30.4]) { b.cyl(1, .12, 0, y, 58.9, BK, { seg: 10 }); b.sym(s => post(b, s * .9, y, 58.9, .9, .06, BK)); }
  /* forward funnel, Phalanx on the sponsons beside it */
  const f1 = blk(b, { z0: 67, z1: 77, w: 4.5, y0: dk, y1: 19.4, la: .09, lb: .09, lf: .1, cb: [.9, .9], cf: [.9, .9] }, up); f1.wrap(17.6, 18.9, TEAM); f1.roof(BK, .15); b.cyl(1.9, .5, 0, 19.5, 72.4, SOOT, { seg: 18 }); dome(b, 2, 19.4, 69, .85, DOME, .5, up); b.sym(s => f1.door(s, 0, 2, v.trim)); b.sym(s => { b.box(3.2, .5, 7, s * 7.9, 11.1, 71.8, up); phalanx(b, s * 8, 11.3, 72, -1, v); rafts(b, 7.6, dk, 79, 3); });
  rib(b, -6.8, dk + .4, 61, 1); rib(b, 6.8, dk + .4, 61, 1);
  /* bridge under the tall mast */
  const b0 = blk(b, { z0: 76, z1: 100.9, w: 7.4, wf: 8.5, y0: dk, y1: 14, la: .16, lf: .42, cf: [3.6, 2.2], cft: [3.4, 2.6] }, up); b0.roof(v.deck); b.sym(s => { b0.door(s, 0, -7, v.trim); b0.vent(s, 0, 12.6, -3, 1.6, 1.4, DARK, 4); });
  const wg = blk(b, { z0: 89.5, z1: 101.4, w: 8.2, y0: 13.6, y1: 15, la: -.35, lf: -.18, cf: [3.4, 3], cb: [.6, .6] }, up); wg.roof(v.deck); const br = blk(b, { z0: 90.5, z1: 100.9, w: 7.6, y0: 15, y1: 17.3, la: -.05, lf: -.08, cf: [3.3, 2.9], cb: [.8, .8] }, up); br.glaze(16.2, 1.15, { side: .75, pane: 1.7 }); br.roof(v.deck);
  const h2 = blk(b, { z0: 76.5, z1: 86.5, w: 4.8, y0: 14, y1: 18.6, la: .08, lb: .1 }, up); h2.roof(v.deck); b.sym(s => h2.vent(s, 0, 16.5, -1, 1.8, 1.6, DARK, 4)); b.box(2.2, 1.2, 2, 1.8, 19.2, 79.6, up);
  const ms = blk(b, { z0: 83.4, z1: 95.4, w: 4.3, y0: 14, y1: 30.6, la: .115, lb: .19, lf: .21, cf: [1.1, 1.1], cb: [.7, .7], cft: [.7, .7], cbt: [.5, .5] }, up); ms.put(0, -1, 25.4, 0, 2.9, 10, .12, BK); const m2 = blk(b, { z0: 86.5, z1: 91.95, w: 2.4, y0: 30.6, y1: 33.8, la: .04, lb: .04, lf: .06, cf: [.7, .7], cb: [.5, .5] }, up); ms.seam(30.4, v.trim); m2.put(0, -1, 32.2, 0, 2.6, 3, .12, BK);
  b.cyl(1.9, .5, 0, 34, 89.2, up, { seg: 20 }); ball(b, 2.45, 0, 36.4, 89.2, RD); for (let i = 0; i < 4; i++) { const a = PI / 4 + i * HP; rod(b, [Math.sin(a) * 2, 37.6, 89.2 + Math.cos(a) * 2], [Math.sin(a) * 3.7, 38.7, 89.2 + Math.cos(a) * 3.7], .05, METAL, 3); }
  for (const s of [1, -1]) { for (const n of [[s, 0], [0, 1]]) ms.put(...n, 29, n[1] ? s * 1.1 : 0, .7, 1.5, .5, up); b.box(3.4, .4, 1.6, s * 4.1, 21.3, 88.6, up); rod(b, [s * 5.3, 21, 88.6], [s * 3.2, 18.8, 88.6], .3, up); dome(b, s * 5.3, 21.4, 88.6, 1.2, c(0xaebfb7, .02, .5), .2, up); b.box(6.2, .22, .3, s * 5.8, 24, 91.4, v.trim, { bevel: 0 }); for (const x of [6.6, 8.6]) post(b, s * x, 24, 91.4, 1.5, .07, METAL); dome(b, s * 5.6, 17.3, 98, .7, DOME, .4, up); } dome(b, 0, 17.3, 97, .95, DOME, .5, up); b.box(2.4, .35, .4, 0, 23.4, 93.9, DOME);
  b.sym(s => { b.box(2.6, .3, 3, s * 8.4, 11.8, 84.6, up); b.cyl(.8, .9, s * 8.5, 12.4, 84.6, v.trim, { seg: 10 }); b.box(1.1, 1.1, 1.8, s * 8.5, 13.3, 84.4, up, { bevel: .12 }); b.cyl(.1, 2.9, s * 8.5, 13.4, 86.6, METAL, { rx: HP, seg: 6 }); });
  /* missile silo, gun, breakwater */
  const y1 = H.y(112), sl = blk(b, { z0: 105, z1: 120.4, w: 5.7, y0: y1 - .4, y1: y1 + 3.6, la: .22, lb: .12, lf: .14, cf: [.8, .8], cb: [.8, .8] }, up); sl.roof(SOOT, 1); cells(b, 6.6, 10.4, 0, y1 + 3.3, 112.6, 8, 6, v, { frame: v.lid }); b.sym(s => { b.box(.22, 1.1, 13, s * 4.75, y1 + 4, 112.6, up, { bevel: 0 }); b.box(.1, .9, 12.8, s * 4.6, y1 + 4.05, 112.6, SOOT, { bevel: 0 }); }); for (const [z, h] of [[106.2, 1.1], [119, 1.7]]) { b.box(9.6, h, .22, 0, y1 + 3.45 + h / 2, z, up, { bevel: 0 }); b.box(9.2, h - .1, .1, 0, y1 + 3.5 + h / 2, z + (z > 110 ? -.16 : .16), SOOT, { bevel: 0 }); }
  buoy(b, 5.55, y1 + 1.6, 109); buoy(b, -5.55, y1 + 1.6, 109); const yg = H.y(126.6);
  mount(b, 0, yg, 126.6, { h: 2, f: 2.2, len: 5.2, r: .14 }, () => { b.cyl(2, .4, 0, yg + .2, 126.6, v.trim, { seg: 18 }); mass(b, { y0: yg + .4, y1: yg + 1.7, bot: [[1.2, 124.2], [1.8, 125], [1.8, 127.6], [.9, 129.2]], top: [[1.3, 124], [1.95, 124.8], [1.95, 127.8], [.8, 129]] }, up); mass(b, { y0: yg + 1.7, y1: yg + 3.4, bot: [[1.3, 124], [1.95, 124.8], [1.95, 127.8], [.8, 129]], top: [[.7, 124.6], [1.05, 125], [1, 126.8], [.5, 127.6]] }, up); });
  b.sym(s => rod(b, [s * 5.2, H.y(129) + .5, 128.6], [s * .1, H.y(133) + .7, 133], .1, v.trim)); { const y = H.y(131); skin(b, [[0, 134], [3.4, 132.6], [6.6, 128.6]].map(([x, z]) => [[x, y, z], [x * .96, y + 1.25, z - .7]]), up, {}); skin(b, [[0, 134], [3.4, 132.6], [6.6, 128.6]].map(([x, z]) => [[x, y, z], [x * .96, y + 1.25, z - .7]]), up, { flip: true }); skin(b, [[0, 134], [-3.4, 132.6], [-6.6, 128.6]].map(([x, z]) => [[x, y, z], [x * .96, y + 1.25, z - .7]]), up, {}); skin(b, [[0, 134], [-3.4, 132.6], [-6.6, 128.6]].map(([x, z]) => [[x, y, z], [x * .96, y + 1.25, z - .7]]), up, { flip: true }); }
  capstans(b, H, 138, v); anchors(b, H, 141.5, 6.6, v); number(b, H, 'D35', 99, 4.9, 2.1, v.num); rail(b, edge(H, 105.5, 150, 9)); colours(b, H, { w: 4.6, h: 5.5, z: 1 }); streamer(b, 0, 37.6, 58.9); launch(b, L, 10.8);
}

/* Type 055: 180 x 20 m */
function renhai(b) {
  const v = CN, L = 180, up = v.up, BK = c(0x24292e, .1, .75);
  const H = hull(b, { L, rake: 11, stem: .9, tr: 1.6, d: 3.6, boot: [.8], sheer: [[0, 6], [.15, 6.3], [.4, 7.2], [.68, 8.2], [.87, 9.3], [1, 10.9]], deck: [[0, 8.6], [.12, 9.4], [.3, 10], [.6, 10], [.72, 9.4], [.82, 7.8], [.9, 5.4], [.96, 2.7], [1, .18]], wl: [[0, 7.7], [.2, 8.9], [.45, 9.4], [.6, 9], [.74, 6.9], [.86, 3.8], [.94, 1.4], [1, .04]], flare: [[0, 1], [.62, 1], [.8, 1.6], [1, 2.3]] }, v);
  flight(b, H, 1, 26, v, { mark: 'cn', zc: 11.6, r: 4.8 });
  const U1 = upper(b, H, { z0: 26.4, z1: 51.5, top: 12.5, lean: .13, lb: .05, lf: .34 }, v); U1.panel(0, -7.6, -1, 6.8, 11.6, v.trim); U1.panel(0, 1, 7.6, 6.8, 11.6, v.trim); b.sym(s => { for (const y of [8.2, 9.8]) U1.panel(0, s > 0 ? 1.1 : -7.5, s > 0 ? 7.5 : -1.1, y, y + .1, up, .1); plate(b, U1, s, 34, 38.5, 8, 11, v.trim, { off: .04 }); plate(b, U1, s, 34.15, 38.35, 8.15, 10.85, up, { off: .07 }); });
  b.box(11, .06, 5.6, 0, 12.56, 34.6, TEAM, { bevel: 0 }); launcher(b, 0, 12.5, 30.2, -1, 6, 4, v, { l: 2.8, s: .44 });
  const h2 = blk(b, { z0: 38.5, z1: 49.5, w: 6.6, y0: 12.5, y1: 15.1, la: .1, lf: .2 }, up); h2.roof(v.deck); b.sym(s => { launcher(b, s * 7.6, 12.5, 41, s, 4, 3, v, { l: 1.6, s: .3 }); launcher(b, s * 7.6, 12.5, 45.4, s, 4, 3, v, { l: 1.6, s: .3 }); h2.door(s, 0, 3.4, v.trim); post(b, s * 3.6, 15.1, 40.5, 2.2, .3, up); }); dome(b, 0, 15.1, 47.2, 1.15, DOME, 1, up); b.box(2.4, 1.4, 2, -2.4, 15.8, 43, up); whip(b, 3, 15.1, 44.5, 11);
  cells(b, 8.6, 8.4, 0, H.y(56) + .05, 56.6, 6, 8, v); rail(b, edge(H, 52, 81.5, 6));
  /* after funnel house with its louvres */
  const l1 = blk(b, { z0: 62, z1: 71, w: 7.8, y0: 7.2, y1: 11, la: .06 }, up); l1.roof(v.deck); const f1 = blk(b, { z0: 69.5, z1: 81.6, w: 6.9, y0: 7.2, y1: 16.2, la: .1, lb: .08, lf: .05 }, up); f1.roof(v.deck); const n1 = blk(b, { z0: 70.6, z1: 76.4, w: 4.8, y0: 16.2, y1: 17, la: .1, lf: .1, lb: .1 }, up); n1.roof(BK, .3); b.sym(s => { for (let i = 0; i < 4; i++) l1.vent(s, 0, 9.6, -3 + i * 1.9, 1.5, 1.8, DARK, 4); for (let i = 0; i < 2; i++) for (const y of [11.6, 14.2]) f1.vent(s, 0, y, -3 + i * 2, 1.7, 2.1, DARK, 5); f1.door(s, 0, 3.6, v.trim); strip(b, s * 2.1, 17.1, 73.5, 3, 3.8, SOOT); });
  /* flush side amidships with the raft shelf, forward funnel set into it */
  const U2 = upper(b, H, { z0: 81.2, z1: 118.6, top: 13.8, lean: .15, lb: .28, lf: .34 }, v); b.sym(s => { plate(b, U2, s, 86, 95, 8.9, 13, v.trim, { off: .04 }); plate(b, U2, s, 86.15, 94.85, 9.05, 12.85, v.hull, { off: .07 }); plate(b, U2, s, 101.5, 106.5, 11, 13.4, v.trim, { off: .04 }); plate(b, U2, s, 101.65, 106.35, 11.15, 13.25, up, { off: .07 }); });
  const mb = blk(b, { z0: 78.5, z1: 98.5, w: 6.4, y0: 13.8, y1: 16.2, la: .06 }, up); mb.roof(v.deck); const f2 = blk(b, { z0: 82.8, z1: 88, w: 4.6, y0: 16.2, y1: 18, la: .12, lb: .5, lf: .1 }, up); f2.wrap(16.3, 17, TEAM); f2.roof(BK, .3); b.sym(s => { strip(b, s * 1.9, 18.08, 85.7, 2.9, 2.9, SOOT); mb.vent(s, 0, 15.1, -2, 3.6, 1.5, DARK, 4); rafts(b, 7.7, 13.8, 90, 5); bin(b, s * 3, 16.2, 79.8, .55, 1.6); }); whip(b, 4, 16.2, 81.4, 10);
  /* bridge block: big fixed arrays on the four diagonal walls */
  const br = blk(b, { z0: 97, z1: 117.4, w: 8.6, y0: 13.6, y1: 19, la: .17, lf: .28, lb: .06, cf: [4.8, 4], cft: [4, 3.4], cb: [3.6, 3.6], cbt: [3.4, 3.4] }, up); br.roof(v.deck); br.glaze(17.7, 1, { side: .3, back: .2 }); const pr = blk(b, { z0: 104, z1: 114.4, w: 6.2, y0: 19, y1: 20.6, la: .02, cf: [2.6, 2.2], cb: [1, 1] }, up); pr.roof(v.deck);
  const AR = c(0x74858f, .05, .5); for (const s of [1, -1]) { face(b, br, s * .65, .75, 15.3, 3.9, 3.1, v.trim, AR, 0, .25); face(b, br, s * .7, -.7, 16.3, 3.9, 4.2, v.trim, AR, 0, .25); }
  for (const [x, z, r] of [[-3.4, 110, .8], [3.2, 111, .6], [0, 112.2, .75], [4.3, 107.6, .55], [-4.4, 106.6, .55]]) bin(b, x, 20.6, z, r, r * 2.4); b.box(1.6, 1.3, 1.4, 1.6, 21.2, 108, up); b.sym(s => whip(b, s * 5, 20.6, 105.4, 7));
  /* one-piece mast */
  const mt = blk(b, { z0: 95.8, z1: 107.4, w: 4.4, y0: 19, y1: 29.8, la: .19, lb: .26, lf: .33, cf: [1.3, 1.3], cb: [1.3, 1.3], cft: [.8, .8], cbt: [.8, .8] }, up); b.sym(s => { mt.put(s, 0, 25.4, 0, 2.7, 3.4, .12, v.trim); mt.put(s, 0, 25.4, 0, 2.5, 3.2, .18, AR); mt.put(s, 0, 21.4, 0, 3.4, 1.5, .12, v.trim); }); for (const e of [1, -1]) { mt.put(0, e, 25.4, 0, 2.7, 3.4, .12, v.trim); mt.put(0, e, 25.4, 0, 2.5, 3.2, .18, AR); }
  mt.seam(29.6, v.trim); b.box(7, .25, .6, 0, 29.9, 100.4, v.trim, { bevel: 0 }); b.sym(s => { post(b, s * 3.2, 29.9, 100.4, 1.5, .09, METAL); b.box(.5, .5, .5, s * 2.5, 30.3, 100.4, DOME, { bevel: 0 }); }); b.lathe([[1, 0], [1, 1.8], [.65, 2], [.6, 3.4], [.8, 3.5], [.8, 4.2], [.4, 4.4], [.35, 5.6], [0, 5.6]], 0, 29.8, 101.2, up, { axis: 'y', seg: 14 });
  spin(b, 0, 35.8, 101.2, () => { b.cyl(.2, .5, 0, 35.6, 101.2, METAL, { seg: 6 }); b.box(2.4, .3, .35, 0, 35.95, 101.2, DOME); });
  /* close-in gun on its own platform, silo, main gun */
  const cp = mass(b, { y0: 8, y1: 11.4, bot: [[6.4, 115], [6.4, 119.4], [3.6, 122], [3.2, 128.4]], top: [[6.1, 115], [6.1, 119.2], [3.4, 121.8], [3, 128.1]] }, up); cp.roof(v.deck); rotary(b, 0, 11.4, 124.6, 1, v, 1.05, { dish: 1 }); cells(b, 8.6, 11.2, 0, H.y(135), 135.2, 8, 8, v); const yg = H.y(150);
  mount(b, 0, yg, 149.8, { h: 2.3, f: 2.6, len: 6.4, r: .16 }, () => { b.cyl(2.2, .4, 0, yg + .2, 149.8, v.trim, { seg: 18 }); mass(b, { y0: yg + .4, y1: yg + 2.1, bot: [[1.5, 146.9], [1.9, 147.6], [1.9, 151], [.9, 153]], top: [[1.6, 146.7], [2.15, 147.4], [2.05, 151.2], [.8, 152.8]] }, up); mass(b, { y0: yg + 2.1, y1: yg + 4, bot: [[1.6, 146.7], [2.15, 147.4], [2.05, 151.2], [.8, 152.8]], top: [[.9, 147.6], [1.3, 148], [1.1, 150], [.5, 150.8]] }, up); });
  capstans(b, H, 163, v); anchors(b, H, 169, 7.4, v); number(b, H, 101, 160.5, 6.6, 3, v.num, { shade: v.shade }); rail(b, edge(H, 119.2, 177, 11)); colours(b, H, { w: 5, h: 6 }); streamer(b, 0, 34, 100.4); launch(b, L, 12);
}

/* Project 22350: 135 x 16 m */
function gorshkov(b) {
  const v = RU, L = 135, up = v.up, BK = c(0x2a2f34, .1, .75), PN = c(0x343c44, .1, .5);
  const H = hull(b, { L, rake: 9.6, stem: 1, tr: 1.7, d: 3, boot: [.7], sheer: [[0, 4.9], [.35, 5.1], [.6, 6.1], [.74, 7.6], [1, 8.1]], bul: [[.678, 0], [.684, 1.2], [.97, 1.2], [1, 1]], deck: [[0, 7], [.15, 7.6], [.35, 8], [.62, 8], [.74, 7.4], [.84, 5.9], [.92, 3.8], [.97, 1.9], [1, .15]], wl: [[0, 6.2], [.2, 7.1], [.45, 7.5], [.6, 7.1], [.74, 5.2], [.86, 2.8], [.95, .9], [1, .04]], flare: [[0, 1], [.6, 1], [.8, 1.7], [1, 2.3]] }, v);
  flight(b, H, .8, 23, v, { mark: 'ru', zc: 10.5, r: 4.6 });
  /* side plating carried up flush from the flight deck to the bridge */
  const U1 = upper(b, H, { z0: 23.4, z1: 40.2, top: 11.6, lean: .1, lb: .06, lf: .12 }, v), U2 = upper(b, H, { z0: 40, z1: 63, top: 9.2, lean: .1, lb: 0, lf: 0 }, v), U3 = upper(b, H, { z0: 62.8, z1: 82.6, top: 10.2, lean: .11, lb: 0, lf: 1.05 }, v), U4 = upper(b, H, { z0: 80, z1: 91.8, top: 8.4, lean: .12, lb: 0, lf: .04, roof: v.trim }, v);
  U1.panel(0, -3.6, 3.6, 5.4, 10.4, v.trim); for (const y of [6.6, 7.8, 9]) U1.panel(0, -3.5, 3.5, y, y + .1, up, .1); b.box(9.4, .06, 6.6, 0, 11.66, 30.2, TEAM, { bevel: 0 });
  b.sym(s => { b.box(2.2, 1, 3.4, s * 6.9, 8.9, 25.6, up); rotary(b, s * 7, 9.4, 25.8, -1, v, .85, {}); ball(b, .55, s * 7, 12, 25.8, DARK); for (const z of [42.5, 64]) { plate(b, z < 60 ? U2 : U3, s, z, z + 2.6, 5.9, 7.7, SOOT, { off: .06 }); } plate(b, U1, s, 34, 37, 8.2, 9.6, v.trim, { off: .06 }); decoys(b, 5.2, 11.6, 34.5, v, 4); });
  dome(b, 0, 11.6, 36.2, 1.35, DOME, .4, up); dome(b, 3.2, 9.2, 42, .85, DOME, .5, up); dome(b, -3.2, 9.2, 42, .85, DOME, .5, up); post(b, 0, 11.6, 39, 7.6, .28, v.trim); for (const y of [14.5, 16.4]) b.box(2.4, .14, .14, 0, y, 39, METAL, { bevel: 0 }); whip(b, 4.4, 11.6, 29.5, 10); whip(b, -4.4, 11.6, 35, 7); rail(b, edge({ b: U1.b, top: U1.top }, 24, 39.6, 4, .3));
  /* funnel, a dark box wider at the lip */
  const f0 = blk(b, { z0: 47.4, z1: 57, w: 4.8, y0: 9.2, y1: 10.8, la: .05 }, up); f0.roof(v.trim); const f1 = blk(b, { z0: 48.8, z1: 55.4, w: 3.7, y0: 10.8, y1: 14, la: -.03, lb: .04, lf: .1 }, BK); f1.wrap(12.6, 13.5, TEAM); f1.roof(SOOT, .3); b.sym(s => { rib(b, s * 5.8, 9.6, 53, .85); rafts(b, 6.6, 9.2, 57.4, 3); });
  /* bridge and mast */
  const br = blk(b, { z0: 63, z1: 81.6, w: 7.5, y0: 10.2, y1: 12.9, la: .06, lf: .1, cf: [2.2, 1.6] }, up); br.glaze(11.9, .9, { side: .3 }); br.roof(v.trim); b.sym(s => { br.door(s, 0, -6, v.trim); b.box(1.8, 1.1, 2.6, s * 7.6, 10.7, 77.4, up); });
  dome(b, 0, 12.9, 77.6, 2.15, DOME, .2, up); const ft = blk(b, { z0: 70.6, z1: 74.6, w: 1.5, y0: 12.9, y1: 17.4, lf: .12, lb: 0, la: .06 }, up); b.cyl(.6, .6, 0, 17.7, 72.6, v.trim, { seg: 10 }); b.box(1.5, 1.6, 1.3, 0, 18.7, 72.6, up); b.cyl(.55, .3, 0, 18.9, 73.4, DARK, { rx: HP, seg: 12 });
  const mt = blk(b, { z0: 61.6, z1: 71.2, w: 4.5, y0: 12.9, y1: 22.4, la: .18, lb: .13, lf: .16, cf: [2.4, 2.4], cb: [2.4, 2.4], cft: [1.7, 1.7], cbt: [1.7, 1.7] }, up); for (const s of [1, -1]) for (const e of [1, -1]) { mt.put(s * .7, e * .7, 19, 0, 2.7, 3.9, .14, v.trim); mt.put(s * .7, e * .7, 19, 0, 2.4, 3.6, .22, PN); mt.put(s * .7, e * .7, 15, 0, 1.4, 1.5, .5, PN); }
  b.sym(s => { for (const [y, z, k] of [[15.4, 66.4, 1.5], [18.4, 66.4, 1.3], [20.8, 66.4, 1.2]]) { b.box(k * 1.6, .2, 2, s * (3.6 + k * .5 - (y - 15) * .16), y, z, v.trim, { bevel: 0 }); ball(b, .55, s * (4.2 + k * .5 - (y - 15) * .16), y + .8, z, y > 18 ? DARK : DOME); } bin(b, s * 5.6, 12.9, 69.6, .6, 1.9); bin(b, s * 5.4, 12.9, 64, .5, 1.6); });
  b.cyl(1.3, .8, 0, 22.8, 66.4, v.trim, { seg: 14 }); spin(b, 0, 23.2, 66.4, () => { b.cyl(.8, .7, 0, 23.5, 66.4, v.trim, { seg: 12 }); b.box(3.5, 3.8, 1.5, 0, 25.6, 66.4, up, { rx: -.2, bevel: .2 }); b.box(3.1, 3.4, .1, 0, 25.75, 67.2, v.lid, { rx: -.2, bevel: 0 }); });
  b.box(.5, .4, 4, 0, 22, 61.4, v.trim, { bevel: 0 }); post(b, 0, 21.6, 60.2, 8, .2, v.trim); for (const y of [24, 26, 28]) b.box(y > 27 ? 1.8 : 3.2, .12, .14, 0, y, 60.2, METAL, { bevel: 0 });
  /* sixteen big cells under the raised deck, thirty-two small ones behind the gun */
  b.sym(s => { b.box(3.2, .16, 7, s * 2, 8.46, 87, v.up, { bevel: 0 }); for (let i = 0; i < 4; i++) for (const k of [-.8, .8]) b.box(1.35, .1, 1.45, s * 2 + k, 8.6, 84.4 + i * 1.75, v.lid, { bevel: 0 }); launcher(b, s * 6, 6.2, 93.2, 1, 3, 2, v, { l: 1.4, s: .3, el: .5 }); });
  const yv = H.y(96.5); for (const x of [-3.3, -1.1, 1.1, 3.3]) { b.box(2, 1.3, 5.4, x, yv + .55, 96.6, v.lid, { bevel: .1 }); for (let i = 0; i < 4; i++) for (const k of [-.45, .45]) b.box(.72, .08, 1.05, x + k, yv + 1.24, 94.7 + i * 1.28, up, { bevel: 0 }); } const yg = H.y(110);
  b.torus(3.3, .12, 0, yg + .75, 110, up, { rx: HP, seg: 24 }); b.cyl(3.3, .75, 0, yg + .38, 110, up, { seg: 24 }); b.cyl(3.1, .1, 0, yg + .75, 110, v.deck, { seg: 24 });
  mount(b, 0, yg + .5, 110, { h: 2, f: 2, len: 6.4, r: .14 }, () => { b.loft([[107.6, 1.3, .3, 2.2], [108.2, 1.75, .3, 3], [109.8, 1.85, .3, 3.3], [111, 1.6, .3, 2.9], [112.4, .9, .5, 1.9]].map(([at, w, y0, y1]) => ({ at, pts: [[w, y0], [w, y0 + (y1 - y0) * .55], [w * .62, y1], [-w * .62, y1], [-w, y0 + (y1 - y0) * .55], [-w, y0]].map(p => [p[0], p[1] + yg + .5]) })), 0, 0, 0, up, { crease: .4 }); });
  capstans(b, H, 118, v, 1); anchors(b, H, 127, 5.2, v); number(b, H, 454, 107, 4.1, 2.5, v.num, { shade: v.shade }); colours(b, H, { w: 4.4, h: 5 }); streamer(b, 0, 27.6, 60); launch(b, L, 10.4);
}

export const FLEET = { burke, type45, renhai, gorshkov };
