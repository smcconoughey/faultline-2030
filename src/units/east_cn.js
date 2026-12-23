/* Chinese ground vehicles in real metres, measured from parade photographs and published drawings; each is scaled once, as a
   whole, by the last line of its function. Right is -X. */
import { HP, PI } from '../util.js';
import { TANK, IFV, SPG } from './armor.js';
import { PD, PDD, IRON, LENS, LAMP, AMBER, TAU, S2, side, flash, arch, jack, spare, flat, chunk, blk, bx, pipe, trk, tire, lid, cup, eye, smk, deck, vent, beam, tail, hook, whip, cable, barrel2, kord, cannon, auto, pane, raise, tiles, skirt, onq, tub, grow, rod, net, bank, slats } from './east_kit.js';

const CG = flat(0x525d47, .5, .35), K = .79, CAP = flat(0xb9bbb2, .5, .1), FACE = flat(0x3b423b, .45, .25);
/* cluster of capped launch tubes: rows by cols at x, y, z, length l, aimed forward and slightly up */
const tubes = (b, x, y, z, rows, cols, r, l, o = {}) => { for (let i = 0; i < rows; i++) for (let j = 0; j < cols; j++) { const X = x + (j - (cols - 1) / 2) * r * 2.35, Y = y + (i - (rows - 1) / 2) * r * 2.35; b.lathe([[.001, -l / 2], [r * .9, -l / 2], [r, -l * .44], [r, l * .44], [r * .92, l / 2], [.001, l / 2]], X, Y, z, o.col || 'p', { seg: o.seg || 10, crease: .5 }); b.cyl(r * .86, .02, X, Y, z + l / 2 + .006, o.cap || CAP, { rx: HP, seg: o.seg || 10 }); for (const q of [-.25, .25]) b.lathe([[r, -.02], [r * 1.08, -.015], [r * 1.08, .015], [r, .02]], X, Y, z + q * l, PDD, { seg: 10, crease: .5 }); } };
/* six barrels in a ring with their clamps, pointing +Z */
const gatling = (b, x, y, z, L, r = .024, R = .07) => { for (let i = 0; i < 6; i++) { const a = i * TAU / 6; b.cyl(r, L, x + Math.cos(a) * R, y + Math.sin(a) * R, z + L / 2, IRON, { rx: HP, seg: 6 }); } for (const q of [.35, .72, .97]) b.lathe([[R + r * 1.5, L * q - .03], [R + r * 1.5, L * q + .03]], x, y, z, 'k', { seg: 12 }); b.cyl(R * .5, L, x, y, z + L / 2, 'k', { rx: HP, seg: 6 }); };

Object.assign(TANK, {
  /* Type 96B: hull 6.4 m on six wheels, low turret whose front is two arrow-shaped wedges, side armour split by smoke tubes,
     long rack behind, commander's gun on the right */
  ztz96b(b) {
    trk(b, 2.78, 6.25, .98, 6, .56, { r: .35, zs: [2.08, 1.25, .57, -.13, -.94, -1.7] });
    const g = tub(b, { w: 1.68, wi: 1.0, y0: .46, y1: 1.4, fy: 1.16, zb: -3.15, zg: 1.75, zn: 3.12, yn: .84, zf: 2.6 }); g.grid(b, -1.0, 1.0, 6, .1, 1.3, 2, .07, 'p');
    lid(b, .3, 1.4, 1.62, .26); b.box(.4, .07, .07, .3, 1.45, 1.96, 'g', { bevel: 0 });
    S2(s => { skirt(b, s, 1.7, .62, 1.24, -2.8, 2.55, 6, 'p', .035, .012); chunk(b, [1.05, 1.69].flatMap(x => [[s * x, 1.385, 2.45], [s * x, 1.1, 2.45], [s * x, 1.3, 2.85], [s * x, .98, 3.28], [s * x, .84, 3.28], [s * x, .9, 2.95]]), 'p', .02); beam(b, s * 1.15, 1.26, 2.86, .1); hook(b, s * .62, .78, 3.18); tail(b, s * 1.42, 1.18, -3.2); for (const [z, d] of [[1.5, 1.3], [.1, 1.3], [-1.35, 1.4], [-2.6, .9]]) bx(b, .58, .07, d, s * 1.36, 1.42, z, 'p', .02); barrel2(b, s * .55, 1.46, -3.5, .29, 1.0, PD); b.box(.05, .42, .34, s * .55, 1.24, -3.3, 'd', { bevel: 0 }); });
    deck(b, 1.95, .6, 0, 1.41, -2.7, 6); deck(b, 1.6, .4, 0, 1.41, -2.05, 4); b.cyl(.1, 2.5, 0, .98, -3.26, [0x5b4a34, 0, 0, 0, 0, .95], { rz: HP, seg: 10 }); cable(b, [[-1.0, 1.44, -2.3], [-1.05, 1.44, -1.0], [-.95, 1.44, .4]], .022);
    const T = .1, Y = 1.4; b.part('turret', [0, Y, T]); b.lathe([[1.1, 0], [1.1, .08]], 0, Y - .01, T, 'k', { axis: 'y', seg: 24 });
    /* core, then the arrow wedges: leading edge at mid height, faces falling away above and below */
    blk(b, [[.36, Y + .08, 1.1], [1.05, Y + .08, .35], [1.12, Y + .08, -1.05], [.36, Y + .58, .95], [.92, Y + .58, .2], [1.02, Y + .6, -1.0], [1.12, Y + .4, -1.05], [1.12, Y + .4, .1]], 'p', .04);
    S2(s => {
      const E0 = [.26, Y + .3, 1.86], E1 = [1.42, Y + .32, .62]; chunk(b, side(s, [E0, E1, [.28, Y + .6, 1.02], [1.06, Y + .6, .18], [.28, Y + .1, 1.3], [1.12, Y + .1, .34], [1.42, Y + .34, .2], [1.2, Y + .56, .1]]), 'p', .02); { const Q = side(s, [E0, E1, [1.06, Y + .6, .18], [.28, Y + .6, 1.02]]); for (const u of [.33, .66]) pane(b, onq(Q, u - .005, u + .005, .05, .95), .008, 'k', [0, 1, 1]); }
      /* side pack with a gap for the tube cluster, then the stowage boxes and the rack round the back */
      bx(b, .24, .4, .85, s * 1.24, Y + .33, -.55, 'p', .03); for (let i = 0; i < 2; i++) for (let j = 0; j < 3; j++) { const e = { rx: 1.1, ry: s * .5, seg: 8 }; b.cyl(.05, .28, s * (1.24 + j * .075), Y + .3 + i * .15, .1 - j * .1, 'd', e); b.cyl(.04, .29, s * (1.24 + j * .075), Y + .3 + i * .15, .1 - j * .1, 'k', e); }
      bx(b, .2, .34, .8, s * 1.12, Y + .36, -1.42, PD, .03); rod(b, [s * 1.3, Y + .52, -.98], [s * 1.12, Y + .52, -2.05], .03, .03, 'd'); rod(b, [s * 1.3, Y + .26, -.98], [s * 1.12, Y + .26, -2.05], .03, .03, 'd'); });
    blk(b, [[.98, Y + .2, -1.0], [.98, Y + .24, -1.85], [.98, Y + .6, -1.0], [.98, Y + .58, -1.85]], PD, .03); flash(b, 1.7, .72, 0, Y + .59, -1.42); slats(b, [[-1.12, -1.9], [-1.12, -2.08], [1.12, -2.08], [1.12, -1.9]], Y + .22, Y + .56, 4); b.lathe([[.001, -.9], [.12, -.89], [.13, -.84], [.13, .84], [.12, .89], [.001, .9]], 0, Y + .42, -2.24, 'p', { axis: 'x', seg: 12, crease: .5 });
    cup(b, -.48, Y + .58, -.3, .35, .16); kord(b, -.48, Y + 1.04, -.1, 1.35, { box: PD }); lid(b, .5, Y + .58, -.38, .27); eye(b, .52, Y + .76, .28, .42, .34, .46, { gl: LENS }); eye(b, -.5, Y + .72, .3, .26, .28, .3, { gl: LENS }); b.cyl(.05, .3, 0, Y + .74, -.8, 'd', { seg: 8 }); b.cyl(.09, .1, 0, Y + .92, -.8, 'd', { seg: 8 }); S2(s => whip(b, s * .8, Y + .58, -1.72, 1.9));
    cannon(b, .086, 5.3, Y + .3, 1.05, { m: [.46, .42, .5], sl: [[.16, .3], [.32, .46], [.6, .76], [.78, .96]], ev: [.47, .59], col: CG, mc: PD }); b.meta.mh = 2.8; grow(b, K);
  },
  /* Type 100: slab-sided hull with a knife-edge bow and saw-toothed skirts, crewless faceted turret, thick faired gun root,
     weapon station amidships, four-tube interceptor clusters */
  ztz100a(b) {
    trk(b, 2.72, 6.5, .98, 6, .56, { r: .33, sk: 1, zs: [2.16, 1.3, .44, -.42, -1.28, -2.14] });
    blk(b, [[1.02, .44, 2.2], [1.02, .44, -3.1], [1.05, 1.0, 2.9], [1.05, 1.0, -3.4]], PD, .04);
    /* upper hull: roof nearly flat to a sharp lip, plate under it running back down to the belly */
    blk(b, [[1.66, 1.08, 2.7], [1.66, 1.08, -3.35], [1.62, 1.72, 1.35], [1.62, 1.72, -3.3], [1.62, 1.5, 3.42], [1.62, 1.42, 3.46]], 'p', .035); blk(b, [[1.0, 1.44, 3.44], [1.0, 1.1, 2.4], [1.0, .5, 2.5], [1.0, .5, 2.2], [1.0, 1.44, 3.3]], 'p', .025);
    S2(s => {
      /* flat side armour in panels, its lower edge cut to teeth between the wheels */
      const x0 = 1.67, x1 = 1.74; chunk(b, side(s, [[x0, 1.62, 1.2], [x1, 1.6, 1.2], [x0, 1.46, 3.2], [x1, 1.44, 3.18], [x0, .6, 2.45], [x1, .62, 2.45], [x0, .6, 2.3], [x1, .62, 2.3]]), 'p', .012); tiles(b, side(s, [[x0, .6, 2.28], [x1, .62, 2.28], [x1, 1.6, 2.28], [x0, 1.62, 2.28]]).map(p => [p[0], Math.min(p[1], 1.54), p[2]]), side(s, [[x0, .6, -3.3], [x1, .62, -3.3], [x1, 1.6, -3.3], [x0, 1.62, -3.3]]), 6, 'p', .012);
      for (const z of [1.73, .87, .01, -.85, -1.71]) chunk(b, side(s, [[x0, .62, z + .36], [x0, .62, z - .36], [x0, .44, z + .1], [x0, .44, z - .1], [x1, .62, z + .36], [x1, .62, z - .36], [x1, .44, z + .1], [x1, .44, z - .1]]), 'p', .008); b.box(.02, .02, 5.4, s * 1.745, 1.14, -.55, PDD, { bevel: 0 });
      /* lamp slits at the corners of the lip, towing eyes, crew hatches with periscopes */
      b.box(.42, .1, .06, s * 1.32, 1.42, 3.44, 'k', { bevel: 0 }); for (const k of [-.1, .1]) b.box(.09, .06, .03, s * 1.32 + k, 1.42, 3.48, LAMP, { bevel: 0 }); hook(b, s * .7, .96, 3.06); tail(b, s * 1.45, 1.3, -3.4); lid(b, s * .56, 1.68, 1.72, .26, 'p', { rx: .07 }); for (const k of [-.18, 0, .18]) b.box(.13, .07, .06, s * .56 + k, 1.67, 2.1, 'g', { bevel: 0 }); });
    lid(b, 0, 1.68, 1.95, .24, 'p', { rx: .08 }); b.box(.9, .03, .7, 0, 1.6, 2.75, PD, { rx: .11, bevel: 0 }); deck(b, 2.2, .85, 0, 1.73, -2.7, 7); vent(b, 1.68, 1.42, -2.8, .3, .8, 1, 4);
    const Y = 1.72, T = -.2; b.part('turret', [0, Y, T]); b.lathe([[1.12, 0], [1.12, .1]], 0, Y - .02, T, 'k', { axis: 'y', seg: 24 });
    /* shell: waist line widest, roof and belly narrower, front drawn in to the gun, bustle stepped down */
    blk(b, [[.42, Y + .1, 1.62], [1.0, Y + .1, .95], [1.02, Y + .1, -1.55], [.4, Y + .36, 1.72], [1.3, Y + .34, .7], [1.34, Y + .36, -1.5], [.4, Y + .88, 1.02], [.98, Y + .88, .5], [1.0, Y + .88, -1.35]], 'p', .035); blk(b, [[1.05, Y + .22, -1.35], [1.05, Y + .3, -2.35], [1.2, Y + .5, -1.35], [1.14, Y + .52, -2.35], [.98, Y + .8, -1.35], [.94, Y + .8, -2.35]], 'p', .03); flash(b, 1.6, .7, 0, Y + .8, -1.84);
    S2(s => {
      chunk(b, side(s, [[1.34, Y + .36, .5], [1.34, Y + .36, -.5], [1.02, Y + .84, -.35], [1.02, Y + .84, .4], [1.42, Y + .4, .1], [1.1, Y + .84, .1]]), 'p', .015); for (const z of [.86, -1.2]) { bx(b, .16, .3, .34, s * 1.26, Y + .4, z, PD, .02, { ry: s * .12 }); b.box(.03, .1, .1, s * 1.35, Y + .34, z, 'k', { bevel: 0 }); }
      for (const z of [.15, -1.5]) { b.cyl(.07, .16, s * .92, Y + .92, z, 'd', { seg: 8 }); tubes(b, s * .92, Y + 1.08, z, 2, 2, .065, .42); } bank(b, s * 1.12, Y + .2, 1.05, 1, 4, s, { out: .6, up: .35, r: .035, l: .2 }); whip(b, s * .85, Y + .76, -2.2, 2.1); });
    eye(b, -.5, Y + 1.0, .78, .3, .26, .32, { gl: LENS }); eye(b, .52, Y + .98, .7, .24, .2, .26, { gl: LENS });
    /* weapon station: drum, two armoured cheeks, sight window, gun laid over the top */
    b.lathe([[.42, 0], [.42, .14], [.34, .2], [.001, .2]], 0, Y + .87, -.62, PD, { axis: 'y', seg: 18, crease: .5 }); S2(s => bx(b, .16, .56, .66, s * .36, Y + 1.36, -.6, 'p', .035)); bx(b, .54, .42, .5, 0, Y + 1.28, -.62, PD, .03); b.box(.26, .22, .04, .08, Y + 1.32, -.36, 'k', { bevel: 0 }); b.cyl(.09, .05, .08, Y + 1.32, -.345, LENS, { rx: HP, seg: 12 }); bx(b, .2, .24, .34, .52, Y + 1.38, -.66, PD, .02);
    raise(b, .32, Y + 1.66, -.6, () => { b.part('turret'); bx(b, .16, .18, .9, 0, Y + 1.66, -.75, 'd', .02); bx(b, .12, .1, .7, 0, Y + 1.66, .02, PD, .015); b.lathe([[.028, .36], [.028, .92], [.045, .94], [.045, 1.08], [.02, 1.08]], 0, Y + 1.66, 0, IRON, { seg: 7 }); });
    b.part('barrel', [0, Y + .5, 1.2], 'turret'); b.lathe([[.34, .0], [.34, .35], [.27, .7], [.16, 1.35], [.125, 1.5]], 0, Y + .5, 1.05, 'p', { seg: 14, crease: .5 }); cannon(b, .078, 5.1, Y + .5, 1.2, { sl: [[.27, .46], [.62, .78], [.8, .96]], ev: [.48, .6], col: 'p' }); b.meta.mh = 3.7; grow(b, K);
  },
});
Object.assign(SPG, {
  /* PLZ-05: 7.1 m hull with the driver and engine in the flat bow, six wheels with wide end gaps, 3.7 m turret box right at the back,
     big recoil housing, bellows and a gun rest on the bow */
  plz05a(b) {
    trk(b, 2.78, 6.7, .98, 6, .56, { r: .36, fd: 1, zs: [2.2, 1.1, .26, -.58, -1.37, -2.47] });
    blk(b, [[1.05, .46, 2.6], [1.05, .46, -3.2], [1.05, 1.15, 3.2], [1.05, 1.15, -3.5]], PD, .04); blk(b, [[1.66, 1.0, 3.15], [1.66, 1.0, -3.5], [1.66, 1.58, -3.45], [1.66, 1.58, 1.5], [1.6, 1.36, 3.2], [1.6, 1.24, 3.32]], 'p', .05);
    blk(b, [[1.0, .8, 3.32], [1.0, 1.3, 3.36], [1.0, .55, 2.85], [1.0, .8, 2.8], [1.0, 1.3, 2.9]], 'p', .035);
    S2(s => { chunk(b, side(s, [[1.06, 1.3, 2.6], [1.68, 1.3, 2.6], [1.06, 1.3, 3.36], [1.68, 1.28, 3.3], [1.06, .82, 3.4], [1.68, .82, 3.36], [1.06, .78, 3.0], [1.68, .78, 3.0]]), 'p', .035); for (const [x, c] of [[1.18, LAMP], [1.4, [0xc7a43a, 0, 0, 0, .15, .3]]]) { b.lathe([[.1, -.06], [.12, .02], [.1, .04]], s * x, 1.22, 3.42, 'd', { seg: 12 }); b.cyl(.095, .02, s * x, 1.22, 3.455, c, { rx: HP, seg: 12 }); } hook(b, s * .62, .82, 3.38); tail(b, s * 1.45, 1.35, -3.54); for (const z of [-2.6, -1.2, .2]) b.box(.03, .5, .03, s * 1.67, 1.3, z, PDD, { bevel: 0 }); skirt(b, s, 1.66, .98, 1.22, .9, 3.0, 2, PD, .03, .01); });
    /* bow deck: engine louvres right, driver left, exhaust, gun rest */
    b.box(1.3, .03, 1.1, -.82, 1.5, 2.3, PD, { rx: .125, bevel: 0 }); deck(b, 1.1, .85, -.82, 1.5, 2.35, 9, { rx: .125 }); lid(b, .95, 1.55, 1.75, .28, 'p', { rx: .1 }); for (const k of [-.2, 0, .2]) b.box(.15, .09, .06, .95 + k, 1.55, 2.12, 'g', { bevel: 0 }); vent(b, -1.67, 1.4, 1.5, .28, .8, -1, 4);
    S2(s => { rod(b, [s * .22, 1.35, 3.0], [s * .14, 2.4, 3.05], .09, .09, 'p'); rod(b, [s * .5, 1.32, 2.7], [s * .16, 2.1, 3.02], .05, .05, PD); }); b.box(.42, .1, .16, 0, 2.38, 3.05, PD, { bevel: 0 });
    const Y = 1.58, T = -1.4; b.part('turret', [0, Y, T]); b.lathe([[1.3, 0], [1.3, .08]], 0, Y - .01, T, 'k', { axis: 'y', seg: 24 });
    blk(b, [[.75, Y + .06, .42], [1.45, Y + .06, -.1], [1.52, Y + .06, -3.4 + 1.5], [1.46, Y + .06, -3.45], [.7, Y + .7, .5], [1.42, Y + .55, -.12], [1.52, Y + .5, -1.9], [1.46, Y + .5, -3.5], [.62, Y + 1.36, .12], [1.05, Y + 1.4, -.5], [1.12, Y + 1.42, -3.45]], 'p', .06);
    S2(s => { const Q = side(s, [[1.47, Y + .55, -.3], [1.47, Y + .52, -3.4], [1.12, Y + 1.42, -3.4], [1.05, Y + 1.4, -.5]]); pane(b, onq(Q, .42, .62, -.3, .72), .02, PD, [s, .3, 0]); pane(b, onq(Q, .74, .96, .12, .84), .06, PD, [s, .3, 0]); pane(b, onq(Q, .12, .3, .25, .8), .015, PD, [s, .3, 0]); for (const u of [.68, .72]) pane(b, onq(Q, u - .008, u + .008, .0, .9), .015, 'k', [s, .3, 0]);
      for (let i = 0; i < 4; i++) { const e = { rx: 1.0, ry: s * .5, seg: 8 }, x = s * (.98 + (i % 2) * .16), y = Y + .92 + (i >> 1) * .17; b.cyl(.06, .3, x, y, .06 - (i >> 1) * .1, 'd', e); b.cyl(.048, .31, x, y, .06 - (i >> 1) * .1, 'k', e); } bx(b, .7, .8, .16, s * .72, Y + .78, -3.56, PD, .03); whip(b, s * .9, Y + 1.42, -2.9 + s * .3, 2.2); });
    for (const x of [-.14, .14]) rod(b, [x, Y + .2, -3.54], [x, Y + 1.35, -3.54], .03, .03, 'd'); for (let i = 0; i < 5; i++) b.box(.3, .03, .03, 0, Y + .3 + i * .22, -3.55, 'd', { bevel: 0 }); flash(b, 1.8, 1.0, 0, Y + 1.42, -2.6);
    cup(b, -.58, Y + 1.4, -1.25, .38, .2); kord(b, -.58, Y + 1.9, -1.0, 1.35, { box: PD }); lid(b, .58, Y + 1.42, -1.35, .3); eye(b, .6, Y + 1.58, -.55, .4, .3, .5, { gl: LENS }); b.cyl(.16, .12, 0, Y + 1.48, -1.9, 'd', { seg: 12 });
    const G = Y + 1.0, muz = raise(b, .09, G, .2, () => { cannon(b, .108, 7.4, G, .1, { m: [1.0, .82, .42], br: 2, ev: [.5, .6], col: CG, mc: 'p', rc: .7 }); bx(b, .52, .4, 1.25, .0, G + .28, .7, 'p', .06); for (const x of [-.24, .24]) b.lathe([[.1, .3], [.1, 1.75], [.07, 1.8], [.001, 1.81]], x, G - .02, .1, PD, { seg: 10, crease: .5 }); for (let i = 0; i < 9; i++) b.lathe([[.15, 0], [.19, .05], [.15, .1]], 0, G, 1.95 + i * .1, 'k', { seg: 14, crease: 1 }); }); b.meta.muzzle = muz([0, G, 7.5]); b.meta.elev = .26; b.meta.mh = 3.9; grow(b, K);
  },
});
/* faceted wheel cut-outs: a side wall of half width w from y0 up to y1 hung over the wheels at zs, its lower edge cut to a flat-topped arch */
function wall(b, zs, w, o) {
  const { y1, yt, y0, z0, z1, a = .72, c = .42, t = .1, lean = 0 } = o; S2(s => {
    const at = (z, lo, hi, z2, lo2 = lo) => chunk(b, side(s, [[w, lo, z], [w, lo2, z2], [w - lean, hi, z], [w - lean, hi, z2], [w - t, lo, z], [w - t, lo2, z2], [w - t - lean, hi, z], [w - t - lean, hi, z2]]), 'p', .006); let e = z1;
    for (const z of zs) { if (e - (z + a) > .02) at(z + a, y0, y1, e); at(z + a, y0, y1, z + c, yt); at(z + c, yt, y1, z - c); at(z - c, yt, y1, z - a, y0); e = z - a; } if (e - z0 > .02) at(z0, y0, y1, e); });
}
Object.assign(IFV, {
  /* ZBL-08: 8.0 x 3.0 m, long wedge bow with a lamp band across its lip, angular cut-outs over the wheels, water-jet drums
     at the tail, open eight-sided gun shield */
  zbl08a(b) {
    const zs = [1.75, .4, -1.4, -2.75], W = 1.48; for (const z of zs) S2(s => { tire(b, s * 1.22, .59, z, .59, .38, s, 'p'); b.box(.3, .12, .3, s * .92, .6, z, IRON, { bevel: 0 }); });
    blk(b, [[.95, .48, 2.35], [.95, .48, -3.3], [.98, .8, 3.1], [.98, 1.3, 3.0], [.98, 1.3, -3.6], [.98, .8, -3.6]], PD, .04);
    /* bow: near-vertical band, long glacis, lower plate cut back */
    blk(b, [[1.34, 1.2, 4.0], [1.34, 1.44, 3.94], [W, 1.2, 2.6], [W, 1.62, 2.5], [1.26, 1.92, 1.5], [1.26, 2.04, .95], [W, 1.2, 2.45], [W, 1.62, 1.0], [1.05, .62, 2.95]], 'p', .008);
    blk(b, [[W, 1.36, 2.5], [W, 1.6, 2.5], [W, 1.36, -3.85], [W, 1.6, -3.95], [1.24, 2.1, .85], [1.24, 2.1, -3.7]], 'p', .035); wall(b, zs, W + .01, { y1: 1.4, yt: 1.26, y0: .98, z0: -3.86, z1: 2.5 }); blk(b, [[1.0, .7, -3.3], [1.0, .7, -3.7], [W, 1.0, -3.4], [W, 1.0, -3.88], [W, 1.4, -3.5], [W, 1.4, -3.94]], 'p', .02);
    S2(s => {
      b.box(.4, .2, .05, s * 1.08, 1.32, 3.965, 'k', { rx: -.25, bevel: 0 }); for (const k of [-.1, .08]) b.cyl(.07, .03, s * 1.08 + k, 1.32, 3.985, LAMP, { rx: HP, seg: 10 }); for (let i = 0; i < 4; i++) b.box(.02, .2, .03, s * 1.08 - .15 + i * .1, 1.32, 4.0, PD, { bevel: 0 }); hook(b, s * .6, .82, 3.42);
      /* water jets, lamps, crew door edge, louvres, vision blocks */
      b.lathe([[.26, -.24], [.3, -.2], [.3, .3], [.2, .4], [.001, .42]], s * 1.2, .92, -3.8, PD, { seg: 18, crease: .5 }); b.cyl(.25, .02, s * 1.2, .92, -4.0, 'k', { rx: HP, seg: 16 }); for (let i = 0; i < 6; i++) { const a = i * TAU / 6; b.box(.03, .22, .02, s * 1.2 + Math.sin(a) * .13, .92 + Math.cos(a) * .13, -4.02, PD, { rz: -a, bevel: 0 }); } tail(b, s * 1.28, 1.42, -3.98, .24);
      const Q = side(s, [[W, 1.6, 2.4], [W, 1.6, -3.9], [1.24, 2.1, -3.7], [1.24, 2.1, .85]]); for (const u of [.5, .62, .74]) { pane(b, onq(Q, u, u + .03, .3, .66), .02, 'g', [s, .5, 0]); } for (const z of [1.1, -.4, -2.1]) b.box(.02, .24, .02, s * (W + .006), 1.48, z, 'k', { bevel: 0 }); for (let i = 0; i < 4; i++) { const e = { rx: .95, ry: s * (.2 + i * .2), seg: 8 }; b.cyl(.055, .28, s * (.72 + i * .15), 2.24, -2.2 - i * .1, PD, e); b.cyl(.045, .29, s * (.72 + i * .15), 2.24, -2.2 - i * .1, 'k', e); } });
    vent(b, -(W + .012), 1.5, .55, .2, .8, -1, 5); { const Q = [[-W, 1.6, 2.4], [-W, 1.6, -3.9], [-1.24, 2.1, -3.7], [-1.24, 2.1, .85]]; for (const [a, c] of [[.32, .46], [.86, .97]]) { pane(b, onq(Q, a, c, .1, .85), .012, 'k', [-1, .5, 0]); for (let i = 0; i < 6; i++) pane(b, onq(Q, a + .01, c - .01, .14 + i * .12, .19 + i * .12), .025, PD, [-1, .5, 0]); } }
    bx(b, 1.9, .05, .75, 0, 1.56, 3.35, PD, .02, { rx: .29 }); lid(b, .72, 1.96, 1.55, .27, 'p', { rx: .1 }); for (const k of [-.18, .02, .22]) b.box(.15, .1, .06, .72 + k, 1.84, 1.93, 'g', { rx: .25, bevel: 0 }); lid(b, .72, 2.1, .55, .27); deck(b, .95, .9, -.6, 2.02, 1.0, 7, { rx: .12 }); for (const x of [-.55, .55]) bx(b, .8, .06, 1.1, x, 2.12, -3.05, PD, .02); flash(b, 1.7, .55, 0, 2.1, -.15); whip(b, -1.0, 2.1, -3.5, 2.0); b.box(1.0, 1.0, .03, 0, 1.4, -3.9, PD, { rx: .1, bevel: 0 });
    const T = -1.3; b.part('turret', [0, 2.1, T]); b.lathe([[.62, 0], [.62, .1], [.5, .12], [.48, .04], [.001, .04]], 0, 2.09, T, 'd', { axis: 'y', seg: 20, crease: .5 }); for (let i = 0; i < 8; i++) { const a = (i + .5) * TAU / 8, c = Math.cos(a), s = Math.sin(a), P = (r, y, k) => [s * r + c * k, 2.1 + y, T + c * r - s * k]; if (i === 0 || i === 7) { const m = i ? -1 : 1; chunk(b, [P(.62, .06, -.25), P(.62, .06, .25), P(.72, .62, -.29 + (m > 0 ? .1 : 0)), P(.72, .62, .29 - (m < 0 ? .1 : 0)), P(.59, .06, -.25), P(.59, .06, .25), P(.69, .62, -.29 + (m > 0 ? .1 : 0)), P(.69, .62, .29 - (m < 0 ? .1 : 0))], 'p', .01); } else chunk(b, [P(.62, .06, -.25), P(.62, .06, .25), P(.72, .62, -.29), P(.72, .62, .29), P(.59, .06, -.25), P(.59, .06, .25), P(.69, .62, -.29), P(.69, .62, .29)], 'p', .01); if (i === 2 || i === 5) pane(b, [P(.695, .34, -.1), P(.695, .34, .1), P(.73, .54, .1), P(.73, .54, -.1)], .015, 'g', [s, 0, c]); }
    b.part('barrel', [0, 2.62, T + .45], 'turret'); kord(b, 0, 2.62, T + .4, 1.4, { box: PD }); b.meta.muzzle = [0, 2.64, T + 2.0]; b.meta.recoil = .05; b.meta.mh = 2.9; grow(b, K);
  },
  /* PGL-625, in the published 625E form: 8x8 with a grilled bonnet and armoured windscreen on the left, slab body with angular
     wheel cut-outs, 25 mm six-barrel gun between two banks of four missile tubes, flat radar and sight head on top */
  pgl625a(b) {
    const zs = [1.95, .6, -1.4, -2.75], W = 1.46; for (const z of zs) S2(s => { tire(b, s * 1.24, .62, z, .62, .42, s, 'p'); b.box(.3, .12, .3, s * .92, .62, z, IRON, { bevel: 0 }); }); blk(b, [[.95, .5, 2.7], [.95, .5, -3.4], [1.0, 1.45, 2.9], [1.0, 1.45, -3.6]], PD, .04);
    blk(b, [[W, 1.42, .55], [W, 1.42, -3.7], [W, 1.95, .7], [W, 2.05, -3.72], [1.36, 2.3, .1], [1.36, 2.3, -3.68]], 'p', .04); wall(b, zs, W + .01, { y1: 1.5, yt: 1.34, y0: 1.0, z0: -3.7, z1: 2.75, a: .74, c: .44 }); S2(s => { chunk(b, side(s, [[W + .012, 1.05, -.05], [W + .012, 1.05, -.75], [W + .012, .74, -.12], [W + .012, .74, -.68], [W - .1, 1.05, -.05], [W - .1, 1.05, -.75], [W - .1, .74, -.12], [W - .1, .74, -.68]]), 'p', .008); });
    /* bonnet and nose, sloping from the body; cab hump on the left */
    blk(b, [[W, 1.42, .5], [W, 1.95, .7], [W, 1.42, 2.75], [W, 1.62, 2.75], [1.34, 2.08, .4], [1.3, 1.86, 2.5], [1.3, 1.02, 3.28], [1.3, 1.66, 3.22], [W - .05, 1.02, 2.8]], 'p', .035);
    chunk(b, [[.02, 1.85, 2.2], [1.24, 1.85, 2.2], [.12, 2.34, 1.72], [1.12, 2.34, 1.72], [.02, 1.95, .2], [1.28, 1.95, .2], [.12, 2.36, .1], [1.14, 2.36, .1]], 'p', .035); pane(b, onq([[.05, 1.88, 2.18], [1.2, 1.88, 2.18], [1.1, 2.31, 1.76], [.14, 2.31, 1.76]], .04, .96, .1, .92), .025, 'g', [0, .4, 1]); b.box(.04, .5, .03, .62, 2.1, 1.99, 'p', { rx: -.76, bevel: 0 }); pane(b, onq([[1.26, 1.96, 2.0], [1.27, 1.96, .4], [1.14, 2.33, .4], [1.12, 2.33, 1.68]], .1, .55, .12, .86), .02, 'g', [1, .3, 0]); pane(b, onq([[.02, 1.96, 2.0], [.02, 1.96, .4], [.12, 2.33, .4], [.12, 2.33, 1.68]], .1, .55, .12, .86), .02, 'g', [-1, .3, 0]);
    b.box(1.5, .46, .04, 0, 1.4, 3.27, 'k', { bevel: 0 }); for (let i = 0; i < 8; i++) b.box(1.46, .03, .05, 0, 1.2 + i * .058, 3.285, PD, { bevel: 0 }); deck(b, .95, 1.2, -.66, 2.0, 1.55, 8, { rx: .1 }); blk(b, [[1.46, .8, 3.0], [1.46, 1.02, 3.0], [1.34, .8, 3.46], [1.34, 1.02, 3.46]], PD, .04); blk(b, [[1.0, .5, 2.8], [1.2, .78, 3.3], [1.0, .78, 2.8]], 'k', .02);
    S2(s => { for (let i = 0; i < 3; i++) { b.cyl(.075, .05, s * 1.34, 1.26 + i * .15, 3.06, 'd', { rx: HP, ry: s * .5, seg: 10 }); b.cyl(.06, .06, s * 1.345, 1.26 + i * .15, 3.066, LAMP, { rx: HP, ry: s * .5, seg: 10 }); } b.box(.14, .08, .03, s * 1.2, .92, 3.47, AMBER, { bevel: 0 }); hook(b, s * .5, .82, 3.5); bx(b, .06, .4, .26, s * 1.68, 2.05, 1.9, 'p', .02, { ry: s * HP }); rod(b, [s * 1.4, 1.8, 1.7], [s * 1.66, 1.92, 1.88], .03, .03, 'd');
      b.box(.02, 1.05, .8, s * (W + .008), 1.6, -.4, PD, { bevel: 0 }); b.box(.03, .05, .14, s * (W + .02), 1.65, -.08, 'k', { bevel: 0 }); for (const z of [-2.2, -2.95]) { pane(b, side(s, [[W, 2.05, z + .24], [W, 2.05, z - .24], [1.42, 2.2, z - .24], [1.42, 2.2, z + .24]]), .03, 'g', [s, .3, 0]); } vent(b, s * (W + .012), 1.85, -3.45, .6, .22, s, 7); tail(b, s * 1.25, 1.1, -3.74, .24); });
    for (const x of [-.6, .6]) lid(b, x, 2.3, -3.05, .27); flash(b, 1.6, .5, 0, 2.3, -.2);
    const Y = 2.3, T = -1.35; b.part('turret', [0, Y, T]); b.lathe([[.98, 0], [.98, .1], [.8, .22], [.001, .22]], 0, Y - .01, T, PD, { axis: 'y', seg: 24, crease: .5 }); blk(b, [[.62, Y + .2, T + .9], [.7, Y + .2, T - 1.15], [.66, Y + .55, T + 1.0], [.72, Y + .6, T - 1.2], [.4, Y + .86, T + .55], [.5, Y + .9, T - 1.1]], 'p', .035);
    b.lathe([[.32, .7], [.32, 1.0], [.2, 1.55], [.16, 1.6]], 0, Y + .55, T, 'p', { seg: 8, crease: .3 }); for (let i = 0; i < 8; i++) { const a = (i + .5) * TAU / 8; b.box(.05, .05, .1, Math.cos(a) * .25, Y + .55 + Math.sin(a) * .25, T + 1.28, 'k', { rz: a, bevel: 0 }); }
    /* flat radar slab on the left of the roof, sight head on the right */
    bx(b, .95, .09, 1.15, .12, Y + 1.12, T - .1, 'p', .02, { rx: .2 }); b.box(.86, .03, 1.05, .12, Y + 1.175, T - .09, FACE, { rx: .2, bevel: 0 }); rod(b, [.12, Y + .85, T - .5], [.12, Y + 1.1, T - .3], .16, .2, PD); b.cyl(.13, .3, -.42, Y + 1.0, T - .75, PD, { seg: 12 }); eye(b, -.42, Y + 1.28, T - .75, .5, .32, .4, { gl: LENS }); bx(b, .18, .22, .24, -.05, Y + 1.24, T - .8, PD, .03);
    const G = Y + .55, muz = raise(b, .1, G, T, () => { b.part('barrel', [0, G, T], 'turret'); gatling(b, 0, G, T + 1.35, .78); S2(s => { rod(b, [s * .6, G, T - .1], [s * .8, G, T - .1], .2, .3, 'd'); bx(b, .06, .8, .34, s * .74, G, T - .1, PD, .02); for (const z of [-.75, .5]) b.box(.4, .06, .1, s * .96, G, T - .15 + z, PDD, { bevel: 0 }); tubes(b, s * .98, G, T - .05, 2, 2, .105, 2.0, { seg: 12, cap: flat(0x9c9a86, .4, .2) }); for (let j = 0; j < 2; j++) for (let i = 0; i < 2; i++) b.lathe([[.105, .78], [.125, .8], [.125, .98], [.105, 1.0]], s * .98 + (j - .5) * .247, G + (i - .5) * .247, T - .05, 'p', { seg: 12, crease: .5 }); }); }); S2(s => smk(b, s * .74, Y + .36, T + .95, 3, s, { dz: -.12, r: .045 }));
    b.meta.muzzle = muz([0, G, T + 2.2]); b.meta.elev = .4; b.meta.recoil = .06; b.meta.mh = 3.9; grow(b, K);
  },
});
