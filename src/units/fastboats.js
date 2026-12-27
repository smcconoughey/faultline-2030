/* Missile boats and the Korean ships, in metres on the fleet kit. Houbei is drawn from photographs. No free photograph of the
   Korean ships exists: Choe Hyon follows satellite pictures and written descriptions, Nongo descriptions, Chaho the P-6 hull it was built on. */
import { HP } from '../util.js';
import { c, METAL, TEAM, GLASS, RED, SOOT, DOME, DARK, CANIS, line, hull, upper, mass, blk, plate, number, rod, post, whip, ball, dome, bin, rail, edge, cells, strip, flight, rib, rafts, anchors, capstans, colours, streamer, mount, rotary, launcher, decoys, face, spin, yard, launch, skin, camo, lerp } from './fleet_kit.js';

export const KP = { hull: c(0x5c6a71, .08, .62), up: c(0x7f8d93, .06, .6), deck: c(0x3b5145, .02, .92), roof: c(0x5d7065, .03, .85), trim: c(0x4a575e, .1, .62), lid: c(0x8c9894, .06, .58), pad: c(0x2c3833, 0, .95), num: c(0xe4e5e0, 0, .6), shade: c(0x23292c, 0, .7), boot: c(0x5a2622, .02, .78) };
const OLIVE = c(0x55603f, .08, .7);

/* windlass, bitts and a short chain for a small foredeck */
export const bitts = (b, H, z, zf, v, k = 1) => { const y = H.y(z); b.cyl(.28 * k, .55 * k, 0, y + .28 * k, z, v.trim, { seg: 10 }); rod(b, [0, y + .08, z], [0, H.y(zf) + .08, zf], .05 * k, SOOT, 4); b.sym(s => b.box(.14 * k, .4 * k, .5 * k, s * (H.b(z) - .45 * k), y + .2 * k, z, METAL, { bevel: 0 })); };

/* Type 022: 42.6 x 12.2 m. Two piercing hulls, a raised centre bow between them, two sloping missile houses aft */
function houbei(b) {
  const L = 42.6, GR = c(0xa9afb1, .03, .6), BL = c(0x2f6db8, .03, .6), NV = c(0x2a2d3a, .03, .65), WH = c(0xdde2e4, .03, .6), v = { up: GR, trim: c(0x7c878e, .1, .6), deck: GR, roof: GR }, lay = [[BL, .12, 1.1], [NV, .55, 4.2], [WH, .62, 8.6]];
  const wall = y => (y < 3.2 ? lerp(5.76, 6.1, Math.max(0, y) / 3.2) : 6.1 - (y - 3.2) * .22), paint = (G, flip, l = lay) => camo(b, G, GR, l, { flip });
  const ceil = z => (z < 24 ? 3 : lerp(3, 1.7, (z - 24) / 9)), top = z => (z < 9 ? 3 : z < 17.1 ? lerp(6.5, 8.9, (z - 9) / 8.1) : lerp(8.9, 5.5, (z - 17.1) / 2.2));
  b.sym(s => {
    const f = s < 0, run = (Z, dk) => {
      const at = (z, y) => (z < 1 ? z + .95 * Math.max(0, y) : z), R = P => Z.map(z => P(z).map(([x, y]) => [s * x, y, at(z, y)]));
      skin(b, R(z => [[0, ceil(z)], [1.8, Math.min(ceil(z) + .1, 2.95)], [2.95, 2.45], [3.45, 1.2], [3.6, -1.3], [5.3, -1.3]]), NV, { flip: f, crease: .9 });
      skin(b, R(() => [[5.3, -1.3], [wall(0), 0], [wall(.32), .32]]), SOOT, { flip: f });
      paint(R(() => [[wall(.32), .32], [wall(1.8), 1.8], [6.1, 3.2 > dk ? dk : 3.2], ...(dk > 3.2 ? [[wall(dk), dk]] : [])]), f); paint(R(() => [[wall(dk), dk], [0, dk + .08]]), f, dk > 4 ? lay : []);
    };
    run([.8, 4, 9], 3); run([9, 13, 17, 21, 25, 29, 33], 5.5);
    /* transom and the step up to the main deck */
    skin(b, [[-1.3, .8], [3, 3.65]].map(([y, z]) => [3.5, 5.8].map(x => [s * x, y, z])), v.trim, { flip: s > 0 }); b.cyl(.5, .4, s * 4.6, .35, .95, SOOT, { rx: HP, seg: 12 });
    /* piercing nose of each hull */
    const n = [[33, 1.3, 3.2], [34.3, 1.3, 2.2], [36, 1.2, 1.5], [38.5, .95, 1.1], [41, .5, .88], [42.6, .04, .72]].map(([z, h, t]) => [[4.65 + h * .6, -1.3], [4.65 + h, .3], [4.65 + h * .6, t * .8 + .1], [4.65, t], [4.65 - h * .6, t * .8 + .1], [4.65 - h, .3], [4.65 - h * .6, -1.3]].map(([x, y]) => [s * x, y, z])); paint(n, f, [[BL, .1, 2.2]]);
    /* centre bow: keel, knuckle, deck edge */
    const C = [[33, 1.7, 6.1, 3.2, 5.6, 5.5], [35, 1.35, 5.2, 3.2, 5, 4.95], [37, 1.2, 3.95, 3.25, 4.05, 4.9], [39, 1.5, 2.4, 3.35, 2.75, 4.85], [41, 3, .8, 3.7, 1.15, 4.85], [42.2, 4.65, .02, 4.7, .04, 4.86]];
    paint(C.map(([z, k, xk, yk, w, d]) => [[0, k], [xk * .5, lerp(k, yk, .3)], [xk, yk], [w, d]].map(([x, y]) => [s * x, y, z])), f); paint(C.map(([z, , , , w, d]) => [[s * w, d, z], [0, d + .06, z]]), f, [[BL, .4, 3.1]]);
    /* missile house: roof falls away aft, front slope is the blast door */
    const Z = [9, 13, 17.1, 19.3], X = z => wall(top(z)); paint(Z.map(z => [[s * wall(5.5), 5.5, z], [s * X(z), top(z) + .001, z]]), f); paint(Z.map(z => [[s * 1.5, top(z), z], [s * X(z), top(z), z]]), !f); skin(b, Z.map(z => [[s * 1.5, 5.5, z], [s * 1.5, top(z) + .001, z]]), GR, { flip: !f });
    skin(b, [10.4, 15.6].map(z => [2, 4.7].map(x => [s * x, top(z) + .13, z])), TEAM, { flip: !f }); skin(b, [[17.5, .1], [18.95, .1]].map(([z, k]) => [1.9, 5].map(x => [s * x, top(z) + k, z + k])), BL, { flip: !f });
    b.box(4, 3.9, .16, s * 3.5, 4.75, 9, v.trim, { bevel: 0 }); for (const x of [2.55, 4.4]) b.box(1.65, 2.7, .1, s * x, 4.6, 8.9, SOOT, { bevel: 0 });
    for (const z of [14.5, 15.6]) { const x = wall(4.75); b.box(.08, 1.25, .92, s * (x + .02), 4.75, z, v.trim, { rz: s * .21, bevel: 0 }); b.box(.08, 1.05, .74, s * (x + .06), 4.75, z, DARK, { rz: s * .21, bevel: 0 }); }
    b.box(1.2, .3, 1.2, s * 3.2, top(12) + .3, 12, GR, { bevel: 0 }); whip(b, s * 4.8, top(11), 11, 5); post(b, s * 2, top(15), 16.4, 1.5, .12, BL); rail(b, [[5.7, 3, 4], [5.7, 3, 8.6]]);
  });
  /* bridge right across the ship with cut-back corners */
  const br = blk(b, { z0: 25.8, z1: 35, w: 4.6, y0: 5, y1: 7.5, la: .4, lf: 1.2, lb: .08, cf: [2.6, 2.4], cft: [1.9, 1.7] }, BL); br.glaze(6.75, .75, { side: .55, pane: 1.05 });
  paint([26.2, 28.5, 31.6].map((z, i) => [[-3.3 + (i > 1 ? .8 : 0), 7.56, z], [0, 7.6, z], [3.3 - (i > 1 ? .8 : 0), 7.56, z]]), true, [[BL, .25, 1.1], [NV, .7, 4.2]]); br.door(1, 0, -3, v.trim); br.door(-1, 0, -3, v.trim);
  /* raked mast, lights on its wings, search dish turning on top */
  mass(b, { y0: 5.5, y1: 7.8, bot: [[.5, 19.8], [1.3, 21.4], [1.3, 26]], top: [[.45, 20.8], [.95, 21.6], [.95, 25.4]] }, WH); mass(b, { y0: 7.8, y1: 10.8, bot: [[.45, 20.8], [.95, 21.6], [.95, 25.2]], top: [[.4, 21.4], [.65, 21.8], [.6, 23.8]] }, GR); mass(b, { y0: 10.8, y1: 12.2, bot: [[.45, 21.4], [.6, 23.6]], top: [[.7, 21.2], [.8, 24.2]] }, BL);
  b.box(6, .22, .9, 0, 10.75, 22.8, WH, { bevel: .05 }); b.sym(s => { b.box(.6, .5, .5, s * 2.75, 11.1, 22.8, DARK); post(b, s * 1.9, 10.8, 22.8, 1.3, .06, METAL); }); b.box(1.2, .9, 1.7, 0, 9.7, 24.9, BL, { rx: -.12, bevel: .08 }); b.box(.8, .5, .1, 0, 9.8, 25.78, SOOT, { rx: -.12, bevel: 0 });
  spin(b, 0, 12.2, 23.2, () => { b.cyl(.25, .8, 0, 12.6, 23.2, METAL, { seg: 8 }); b.cyl(1.05, .16, 0, 13.5, 23.45, c(0xb8bfc0, .2, .5), { rx: HP - .1, seg: 18 }); b.box(.12, .12, .9, 0, 13.1, 23.9, METAL, { bevel: 0 }); }); post(b, 0, 12.1, 21.4, 4.6, .14, BL); b.box(1.4, .08, .08, 0, 16, 21.4, METAL, { bevel: 0 });
  /* covered directors on the bridge roof, decoys, long whips */
  bin(b, .9, 7.5, 29.8, .4, 1.6, c(0xb9b6aa, 0, .8)); bin(b, -.9, 7.5, 29.4, .4, 1.6, c(0xb9b6aa, 0, .8)); ball(b, .55, 1.4, 8.3, 27.4, DARK); b.cyl(.2, .5, 1.4, 7.7, 27.4, DARK, { seg: 6 }); whip(b, 2.6, 7.4, 26.6, 9); whip(b, -2.6, 7.4, 26.6, 9);
  b.sym(s => { b.box(1, 1, 1.5, s * 3.6, 5.5, 34.6, WH, { rx: -.5, bevel: .06 }); for (const x of [-.28, .28]) b.cyl(.16, 1.4, s * 3.6 + x, 6, 35.1, GR, { rx: .75, seg: 7 }); });
  mount(b, 0, 4.95, 37, { h: 1, f: .9, len: 1.7, r: .12, muzzle: false }, () => { b.cyl(1.05, .25, 0, 5.05, 37, v.trim, { seg: 16 }); mass(b, { y0: 5.15, y1: 6.5, bot: [[.75, 35.9], [.95, 36.3], [.95, 37.5], [.55, 38.1]], top: [[.5, 36.2], [.6, 36.4], [.55, 37.1], [.35, 37.4]] }, WH); });
  b.meta.muzzle = [3.4, 8, 19.2]; const H = { L, y: z => (z < 9 ? 3 : z < 34 ? 5.5 : 4.9), top: z => (z < 9 ? 3 : 4.9), b: z => lerp(4, 0, (z - 37) / 5.2), side: (z, y) => wall(y) };
  b.sym(s => b.box(.16, .5, .8, s * .95, 3.1, 40.3, SOOT, { bevel: 0 })); rail(b, [[3.9, 4.9, 37.1], [2.6, 4.9, 39], [1, 4.9, 41]]); colours(b, H, { w: 3, h: 4, z: 3.9, jh: 2.6 }); streamer(b, 0, 15.8, 21.3, 3); launch(b, L, 4.8);
}

/* Nongo: 38.5 x 12.6 m surface-effect catamaran. Slab sidewalls end in two bows, the rubber skirt hangs between them */
function nongo(b) {
  const v = KP, L = 38.5, up = v.up, W = line([[0, 5.7], [12, 5.8], [28, 5.8], [33, 5.55], [36, 5], [38.5, 4.3]]), Y = line([[0, 3.1], [22, 3.15], [31, 3.4], [38.5, 3.95]]), I = z => lerp(2.7, 4.2, ((z - 34) / 4.5) ** .8);
  const side = (z, y) => (y > 1.5 ? lerp(W(z) + .5 * (z < 36 ? 1 : (38.5 - z) / 2.5), W(z), (y - 1.5) / (Y(z) - 1.5)) : W(z) + .5 * (z < 36 ? 1 : (38.5 - z) / 2.5) - (1.5 - y) * .08), rk = (z, y) => (z > 30 ? z - (z - 30) / 8.5 * (Y(z) - y) * .8 : z);
  const H = { L, y: Y, top: Y, b: W, side }, Z = [0, 6, 12, 19, 26, 31, 34, 36, 37.4, 38.5], F = [34, 35.2, 36.4, 37.6, 38.5];
  b.sym(s => { const f = s < 0, R = l => Z.map(z => l.map(y => { const h = y < 9 ? y : Y(z); return [s * side(z, h), h, rk(z, h)]; }));
    skin(b, R([-1.2, .45]), v.boot, { flip: f }); skin(b, R([.45, .8]), c(0xdfe2e0, 0, .55), { flip: f }); skin(b, R([.8, 1.5, 9]), v.hull, { flip: f }); skin(b, Z.slice(0, 7).map(z => [[s * W(z), Y(z), z], [0, Y(z) + .08, z]]), v.deck, { flip: f, crease: .9 });
    skin(b, F.map(z => [[s * W(z), Y(z), z], [s * I(z), Y(z), z]]), v.deck, { flip: f }); skin(b, F.map(z => [-1.2, 1.2, 9].map(y => { const h = y < 9 ? y : Y(z); return [s * I(z), h, rk(z, h)]; })), v.trim, { flip: !f }); });
  skin(b, [1.3, 9].map(y => [-1, 0, 1].map(k => { const h = y < 9 ? y : Y(34); return [k * 2.75, h, rk(34, h)]; })), v.hull); skin(b, [-1.2, 3.1].map(y => [-1, 1].map(k => [k * 5.9, y, 0])), v.hull, { flip: true });
  for (let i = 0; i < 7; i++) b.cyl(.42, 2.8, (i - 3) * .8, .3, 33.2 - Math.abs(i - 3) * .1, SOOT, { rx: -.32, seg: 9 }); b.sym(s => b.cyl(.6, .5, s * 4.6, .3, -.1, SOOT, { rx: HP, seg: 12 }));
  /* deckhouse in two leaning tiers */
  const y0 = 3.15, a = blk(b, { z0: 11.5, z1: 28.6, w: 4.7, y0, y1: 6, la: .36, lf: .95, lb: .4, cf: [1.6, 1.8], cb: [.8, .8] }, up); a.roof(v.roof); const br = blk(b, { z0: 16.5, z1: 25.4, w: 3.3, y0: 6, y1: 8.3, la: .3, lf: .5, lb: .3, cf: [1.3, 1.3], cb: [.5, .5] }, up); br.glaze(7.4, .75, { side: .6, pane: .95 }); br.roof(TEAM, .35);
  b.sym(s => { a.door(s, 0, -4, v.trim); a.vent(s, 0, 4.7, 4, 2, 1.1, DARK, 4); a.vent(s, 0, 4.7, 1.4, 2, 1.1, DARK, 4); a.seam(5.4, v.trim); rafts(b, 5.1, Y(9), 10, 1); }); strip(b, 0, 6.06, 13.9, 5, 2.6, TEAM);
  /* solid tapered mast with search radar, fire-control dome forward of it */
  const m = blk(b, { z0: 17, z1: 20.4, w: 1.1, y0: 8.3, y1: 12, la: .16, lb: .22, lf: .24 }, up); b.box(2.4, .2, 2, 0, 12, 18.8, v.trim, { bevel: 0 }); yard(b, 0, 10.8, 18.6, 5.4, v.trim); spin(b, 0, 12.1, 18.9, () => { b.cyl(.28, .7, 0, 12.4, 18.9, METAL, { seg: 8 }); b.box(3, .75, .28, 0, 13, 18.9, c(0x99a29f, .2, .5), { rx: -.15 }); }); post(b, 0, 12.1, 18, 4, .1, METAL); dome(b, 0, 8.3, 23, .75, DOME, .35, up); b.box(.8, .8, .6, 0, 10, 20.6, DARK); whip(b, 2.4, 6, 13, 6); whip(b, -2.4, 6, 13, 6);
  /* two missile canisters each side, splayed and raised; rotary 30 mm between them at the stern */
  b.sym(s => { for (const [x, y] of [[2.7, 4.5], [3.9, 4.5]]) { const e = .26, ry = s * .22, z = 7, o = { rx: HP - e, ry, seg: 14 }, q = t => [s * (x + Math.sin(.22) * t * .97), y + Math.sin(e) * t, z + Math.cos(e) * t]; b.cyl(.44, 5, ...q(0), CANIS, o); for (const t of [-2.1, -.7, .7, 2.1]) b.cyl(.5, .14, ...q(t), v.trim, o); b.cyl(.4, .08, ...q(2.54), RED, o); b.box(.25, 1.9, .3, s * (x + .35), 4, z + 1.7, v.trim, { bevel: 0 }); b.box(.25, .7, .3, s * (x - .3), 3.5, z - 1.7, v.trim, { bevel: 0 }); } });
  { const y = Y(3), z = 3.4; b.cyl(1.1, .3, 0, y + .15, z, v.trim, { seg: 14 }); b.lathe([[.95, 0], [1, .5], [.85, 1.05], [.5, 1.4], [.001, 1.5]], 0, y + .3, z, up, { axis: 'y', seg: 16 }); b.sym(s => b.cyl(.06, 2, s * .28, y + 1, z - 1.5, METAL, { rx: HP, seg: 6 })); } b.meta.muzzle = [3.6, 5.4, 9.8];
  /* 76 mm gun under a rounded house */
  const yg = Y(30.6); mount(b, 0, yg, 30.6, { h: 1.25, f: 1.1, len: 3.7, r: .085, muzzle: false }, () => { b.cyl(1.35, .2, 0, yg + .1, 30.6, v.trim, { seg: 18 }); b.lathe([[1.25, 0], [1.3, .5], [1.2, 1.3], [.85, 1.85], [.3, 2.1], [.001, 2.12]], 0, yg + .2, 30.6, up, { axis: 'y', seg: 20 }); });
  b.meta.recoil = .05; bitts(b, { ...H, b: () => 2.7 }, 32.6, 33.9, v); number(b, H, 451, 28.6, 2.35, 1.15, v.num, { shade: v.shade }); rail(b, edge(H, .4, 11, 3)); rail(b, edge(H, 29.6, 37.6, 3)); colours(b, H, { w: 2.8, h: 3.6, z: .5, jack: 0 }); post(b, 0, Y(33.6), 33.7, 2.4, .06, METAL); streamer(b, 0, 15.6, 17.9, 2.8); launch(b, L, 4.8);
}

/* Choe Hyon: 143 x 15.6 m. Order along the ship from satellite pictures: gun, forward cells, bridge and radar tower, slant
   launchers, funnel, gun-missile mount, two after cell blocks, flight deck without a hangar */
function choe(b) {
  const v = KP, L = 143, up = v.up, AR = c(0xb0b7b2, .05, .5), BK = c(0x25292b, .08, .8);
  const H = hull(b, { L, rake: 9.4, stem: .95, tr: 1.2, d: 3.2, boot: [.8], sheer: [[0, 5], [.4, 5.1], [.6, 5.6], [.76, 6.8], [.9, 8], [1, 8.9]], deck: [[0, 6.9], [.14, 7.5], [.35, 7.8], [.6, 7.7], [.72, 7.1], [.82, 5.8], [.9, 4], [.96, 2], [1, .16]], wl: [[0, 6], [.2, 6.9], [.45, 7.3], [.6, 6.9], [.74, 5.2], [.86, 2.8], [.94, 1.1], [1, .04]], flare: [[0, 1], [.62, 1], [.8, 1.6], [1, 2.2]] }, v);
  flight(b, H, .8, 29, v, { mark: 'ru', zc: 16.5, r: 4.8 });
  /* raised after deck with ten very large cells, then eight large and twelve medium ones */
  const U1 = upper(b, H, { z0: 29.6, z1: 62.4, top: 7.9, lean: .1, lb: .5, lf: .1 }, v); cells(b, 9.4, 5.2, 0, 7.9, 36, 2, 5, v, { pairs: 0 }); cells(b, 5.6, 5.4, 2.6, 7.9, 46.4, 4, 2, v, { pairs: 0 }); cells(b, 3.6, 4.6, -3.4, 7.9, 46.4, 4, 3, v, { pairs: 0 }); U1.panel(0, -3, 3, 5.6, 7.4, v.trim); rail(b, [[7.2, 7.9, 31], [7.3, 7.9, 45], [7.2, 7.9, 61]]);
  /* gun-missile mount on its own house: twin rotary guns, eight tubes, two radars */
  const h = blk(b, { z0: 52.4, z1: 64, w: 5, y0: 7.9, y1: 10.8, la: .12, lb: .25 }, up); h.roof(v.roof); b.sym(s => { h.door(s, 0, -3, v.trim); h.vent(s, 0, 9.4, 1.4, 2.2, 1.3, DARK, 4); }); { const y = 10.8, z = 57.4; b.cyl(1.5, .5, 0, y + .25, z, v.trim, { seg: 16 }); b.box(2.5, 2, 2.8, 0, y + 1.5, z, up, { bevel: .2 }); ball(b, .75, 0, y + 3, z - .7, DOME, 1.1); b.cyl(.6, .3, 0, y + 1.7, z - 1.5, DOME, { rx: HP, seg: 12 }); b.sym(s => { b.box(.7, .8, 1.8, s * 1.65, y + 1.3, z, DARK); b.cyl(.18, 2.4, s * 1.65, y + 1.3, z - 2, METAL, { rx: HP, seg: 8 }); for (let i = 0; i < 4; i++) b.cyl(.16, 3.2, s * (1.5 + (i % 2) * .4), y + 2.2 + (i >> 1) * .42, z, CANIS, { rx: HP + .12, seg: 7 }); }); }
  /* funnel */
  const U2 = upper(b, H, { z0: 62.2, z1: 86, top: 8, lean: .1, lb: 0, lf: 0 }, v), f = blk(b, { z0: 65, z1: 75.4, w: 4.6, y0: 8, y1: 14.8, la: .1, lb: .16, lf: .14, cb: [.8, .8], cf: [.8, .8] }, up); f.wrap(12.4, 14.7, TEAM); f.roof(TEAM); strip(b, 0, 14.9, 70, 4, 5, BK); b.sym(s => { b.box(1.4, .8, 3.4, s * .95, 15, 70, BK, { bevel: .1 }); for (let i = 0; i < 3; i++) f.vent(s, 0, 10.8, -2.4 + i * 2.3, 1.9, 2, DARK, 5); rotary(b, s * 6.1, 8, 70, 1, v, .9); launcher(b, s * 6, 8, 63.8, s, 2, 2, v, { l: 2.4, s: .55 }); });
  /* four slant missile tubes a side behind screens, ahead of the funnel */
  b.sym(s => { for (let i = 0; i < 4; i++) { b.cyl(.42, 6, s * 2.6, 9.4 + (i % 2) * 1.05, 78 + (i >> 1) * 2.6 + (i % 2) * .4, CANIS, { rz: s * (HP - .3) * -1, seg: 12 }); } }); for (const z of [76.6, 82.6]) b.box(13, 2.6, .25, 0, 9.3, z, up, { bevel: 0 });
  /* bridge block, flush with the side, and the tower that carries the four radar faces */
  const U3 = upper(b, H, { z0: 83, z1: 109.4, top: 10.4, lean: .12, lb: .2, lf: .4 }, v); b.sym(s => { plate(b, U3, s, 90, 95, 6.8, 9.6, v.trim, { off: .04 }); plate(b, U3, s, 90.15, 94.85, 6.95, 9.45, up, { off: .07 }); }); const br = blk(b, { z0: 86, z1: 104.4, w: 6.6, y0: 10.4, y1: 15.8, la: .13, lf: .3, lb: .12, cf: [2.4, 2.2], cb: [1, 1] }, up); br.glaze(14.6, 1.05, { side: .45, pane: 1.35 }); br.roof(v.roof); br.seam(12.6, v.trim); b.sym(s => { br.door(s, 0, -5, v.trim); rafts(b, 6.7, 10.4, 87.6, 4); });
  const t = blk(b, { z0: 87, z1: 99.4, w: 4.9, y0: 15.8, y1: 22.6, la: .24, lf: .3, lb: .22, cf: [3, 3], cb: [3, 3], cft: [2.2, 2.2], cbt: [2.2, 2.2] }, up); for (const s of [1, -1]) for (const e of [1, -1]) face(b, t, s * .7, e * .7, 18.9, 3.5, 3.9, v.trim, AR, 0, .2);
  const u = blk(b, { z0: 89.6, z1: 95.6, w: 2.2, y0: 22.6, y1: 27.2, la: .16, lf: .24, lb: .2, cf: [.5, .5], cb: [.5, .5] }, up); b.box(4.4, .25, 4.2, 0, 27.3, 92.4, v.trim, { bevel: 0 }); b.sym(s => { b.box(1.6, .2, 1.4, s * 2.5, 24.2, 92.6, v.trim, { bevel: 0 }); b.box(.9, 1.1, .9, s * 2.7, 24.9, 92.6, DARK, { bevel: .08 }); dome(b, s * 3.3, 15.8, 101, .7, DOME, .4, up); });
  spin(b, 0, 27.4, 93.2, () => { b.cyl(.45, 1, 0, 27.9, 93.2, METAL, { seg: 9 }); b.box(4, 1.3, .5, 0, 29, 93.2, c(0xa5adab, .15, .5), { rx: -.16, bevel: .1 }); }); post(b, 0, 27.4, 90.8, 8.4, .22, v.trim); yard(b, 0, 31.2, 90.8, 6, v.trim); dome(b, 0, 15.8, 101.6, 1.1, DOME, .6, up); ball(b, .8, 0, 24.6, 96, DOME); whip(b, 5, 15.8, 88, 7); whip(b, -5, 15.8, 88, 7); decoys(b, 5.6, 10.4, 105.4, v, 6);
  /* forward cells: twelve large ones and thirty-two small ones, then the 127 mm gun */
  const y = H.y(113.6); cells(b, 8, 3.8, 0, 10.4, 106.6, 2, 6, v, { pairs: 0 }); cells(b, 7, 4.4, 0, y, 113.6, 4, 8, v); const yg = H.y(122.6);
  mount(b, 0, yg, 122, { h: 2.1, f: 2.4, len: 6.6, r: .15 }, () => { b.cyl(2, .4, 0, yg + .2, 122, v.trim, { seg: 18 }); mass(b, { y0: yg + .4, y1: yg + 1.7, bot: [[1.5, 119.4], [1.9, 120], [1.8, 123.2], [.8, 124.8]], top: [[1.5, 119.2], [2, 119.8], [1.85, 123], [.7, 124.6]] }, up); mass(b, { y0: yg + 1.7, y1: yg + 3.5, bot: [[1.5, 119.2], [2, 119.8], [1.85, 123], [.7, 124.6]], top: [[.9, 120], [1.2, 120.4], [1.1, 121.8], [.5, 122.6]] }, up); });
  capstans(b, H, 129, v); anchors(b, H, 134, 5.4, v); number(b, H, 51, 126.4, 4.6, 2.9, v.num, { shade: v.shade }); rail(b, edge(H, 110.4, 140.6, 9)); colours(b, H, { w: 5.2, h: 5.6 }); streamer(b, 0, 34.8, 90.7); launch(b, L, 11);
}

/* Chaho: 27.7 x 6.1 m, a steel P-6 torpedo boat hull with a forty-tube rocket launcher amidships */
function chaho(b) {
  const v = { ...KP, trim: c(0x46524f, .1, .65) }, L = 27.7, up = v.up;
  const H = hull(b, { L, rake: 1.8, stem: 1, tr: -.3, d: 1.1, boot: [.25], line: .14, sheer: [[0, 1.25], [.4, 1.7], [.7, 2.1], [1, 2.6]], deck: [[0, 2.7], [.2, 2.95], [.5, 3.05], [.7, 2.75], [.85, 1.8], [.95, .75], [1, .06]], wl: [[0, 2.4], [.25, 2.6], [.5, 2.45], [.7, 1.7], [.85, .85], [.95, .28], [1, .02]], flare: [[0, 1], [.6, 1], [.85, 1.35], [1, 1.6]] }, v);
  b.sym(s => { for (let i = 0; i < 12; i++) { const P = [i, i + 1].map(k => { const z = .5 + k * 2.2, y = H.y(z) * .86; return [s * (H.side(z, y) + .02), y, z]; }); rod(b, ...P, .07, v.trim, 4); } for (const z of [7.6, 8.3, 9]) b.cyl(.13, .3, s * (H.side(z, .7) + .05), .7, z, SOOT, { rz: HP, seg: 8 }); });
  /* long low cabin with an open bridge on it, as on the P-6 */
  const yc = H.y(15), a = blk(b, { z0: 11, z1: 19.6, w: 1.6, y0: yc - .3, y1: yc + .85, la: .12, lf: 1, lb: .1, cf: [.5, .4] }, up); a.roof(v.roof); b.sym(s => { for (const u of [-2.6, -.9, .9]) a.put(s, 0, yc + .45, u, .36, .26, .05, GLASS); });
  const br = blk(b, { z0: 12.6, z1: 16.6, w: 1.4, y0: yc + .85, y1: yc + 1.75, la: .1, lf: .5, cf: [.6, .5] }, up); br.roof(TEAM, .12); b.box(2, .5, .08, 0, yc + 2, 16, GLASS, { rx: -.45, bevel: 0 }); b.box(2.2, .08, .12, 0, yc + 2.22, 15.9, up, { bevel: 0 }); b.sym(s => { b.box(.09, .42, 3, s * 1.28, yc + 1.95, 14.2, up, { bevel: 0 }); b.box(.08, .4, 1, s * 1.18, yc + 2, 15.6, GLASS, { ry: s * .25, bevel: 0 }); }); b.box(2.5, .42, .09, 0, yc + 1.95, 12.75, up, { bevel: 0 }); b.box(.5, .7, .4, 0, yc + 2.05, 15.3, DARK, { bevel: .05 }); b.cyl(.22, .5, -.7, yc + 2, 13.4, DARK, { seg: 8 });
  /* raked tripod mast with a boat radar */
  const m = [0, yc + 6, 11.5]; rod(b, [0, yc + .8, 12.2], m, .1, v.trim, 7); b.sym(s => rod(b, [s * .8, yc + .8, 11.5], [0, yc + 4, 11.7], .06, v.trim, 5)); b.box(.9, .1, 1, 0, yc + 4, 12.1, v.trim, { bevel: 0 }); yard(b, 0, yc + 5, 11.6, 2.4, v.trim, { brace: 0 }); spin(b, 0, yc + 4.05, 12.3, () => { b.cyl(.16, .3, 0, yc + 4.25, 12.3, METAL, { seg: 7 }); b.box(1.7, .17, .24, 0, yc + 4.45, 12.3, DOME); }); whip(b, 1.2, yc + .8, 11.6, 5.4);
  /* rocket launcher: four rows of ten 122 mm tubes, three metres long */
  const z = 8, y0 = H.y(z), e = .42, py = y0 + 1.75; b.part('turret', [0, y0, z]); b.cyl(1.3, .3, 0, y0 + .15, z, v.trim, { seg: 20 }); b.cyl(1, .35, 0, y0 + .45, z, DARK, { seg: 18 }); b.sym(s => { b.box(.14, 1.3, 1.1, s * 1.06, y0 + 1.15, z - .1, OLIVE, { bevel: .03 }); }); b.box(1.9, .2, 1.1, 0, y0 + .7, z, OLIVE, { bevel: 0 });
  b.part('barrel', [0, py, z], 'turret'); const at = (u, w) => [py + u * Math.cos(e) + w * Math.sin(e), z - u * Math.sin(e) + w * Math.cos(e)]; for (let i = 0; i < 4; i++) for (let j = 0; j < 10; j++) { const x = (j - 4.5) * .195, [q, p] = at(.15 + i * .195, .3), [q2, p2] = at(.15 + i * .195, 1.81); b.cyl(.078, 3, x, q, p, OLIVE, { rx: HP - e, seg: 7 }); b.cyl(.056, .03, x, q2, p2, SOOT, { rx: HP - e, seg: 6 }); }
  for (const w of [-.9, .3, 1.5]) { const [q, p] = at(.44, w); b.box(2.08, .88, .1, 0, q, p, w === .3 ? TEAM : OLIVE, { rx: -e, bevel: 0 }); } b.meta.muzzle = [0, ...at(.44, 1.9)]; b.part('body'); b.box(3.2, 1.1, .1, 0, yc + .5, 11.2, v.trim, { rx: .12, bevel: 0 });
  /* twin 14.5 mm guns fore and aft, the forward pair on a drum as on the P-6 */
  for (const [q, d, k] of [[21.2, 1, .75], [3.4, -1, .75]]) { const y = H.y(q); b.cyl(.7, k, 0, y + k / 2, q, up, { seg: 14 }); b.cyl(.85, .14, 0, y + k, q, v.trim, { seg: 14 }); mass(b, { y0: y + k + .05, y1: y + k + .95, bot: [[.55, q - .6], [.62, q + .55]], top: [[.5, q - .5], [.52, q + (d > 0 ? .25 : .5)]] }, up); b.sym(s => b.cyl(.045, 1.7, s * .2, y + k + .6, q + d * 1.3, METAL, { rx: HP, seg: 6 })); b.box(.9, .5, .05, 0, y + k + .75, q + d * .6, up, { rx: -d * .3, bevel: 0 }); }
  b.sym(s => { for (const q of [1.5, 5.4]) b.box(.6, .45, 1.1, s * 2, H.y(q) + .22, q, OLIVE, { bevel: .05 }); for (let i = 0; i < 3; i++) b.cyl(.2, .6, s * 2.35, H.y(9.6) + .3, 9 + i * .5, v.trim, { seg: 8 }); }); bitts(b, H, 23.4, 26.4, v, .8); number(b, H, 314, 17.6, 1.2, .95, v.num, { shade: v.shade }); rail(b, edge(H, .5, 10.6, 4, .1), { h: .85, step: 2 }); rail(b, edge(H, 19.6, 27, 4, .1), { h: .85, step: 2 }); colours(b, H, { w: 2, h: 2.8, z: .3, jh: 1.8 }); streamer(b, 0, yc + 5.8, 11.5, 2); launch(b, L, 5);
}

export const FASTBOATS = { houbei, nongo, choe, chaho };
