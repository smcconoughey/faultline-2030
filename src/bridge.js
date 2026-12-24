import { MB, surf } from './kit.js';

const HP = Math.PI / 2, CON = 0x9d998e, CON2 = 0x8b877c, WET = 0x5f6553, WEED = 0x474f3a, TAR = 0x55565a, RUT = 0x48494d, STEEL = [0x8b9296, 0, 0, .6, 0, .45], IRON = [0x2b2d30, 0, 0, .4, 0, .6];
surf([CON, CON2, WET, WEED], 'concrete'); surf([TAR, RUT], 'tarmac');

/* One 6 m bay of a two-lane concrete girder bridge, 9 m wide, running along x with the road at y = 0: precast beams, tarmac
   worn in the wheel tracks, New Jersey barriers with a steel rail, drains and an expansion joint. 'pier' is a pile bent
   stained below the tide line, 'lamp' a mast on the barrier; the game places those on some bays only. */
export function bridgeModel() {
  const b = new MB(0x2e3236, .02), L = 6.04, flat = { bevel: 0 };
  b.box(L, .3, 9, 0, -.16, 0, CON, flat); b.box(L, .06, 7.94, 0, .01, 0, TAR, flat);
  for (const z of [-2.65, -1.05, 1.05, 2.65]) b.box(L, .012, .62, 0, .042, z, RUT, flat);
  for (const z of [-3.45, -1.2, 1.2, 3.45]) { b.box(L, .52, .3, 0, -.56, z, CON2, flat); b.box(L, .13, .66, 0, -.84, z, CON2, flat); }
  /* paint */
  for (const g of [-1, 1]) { b.box(L, .014, .13, 0, .044, g * 3.62, 0xcfcabb, flat); b.box(L, .014, .1, 0, .044, g * .13, 0xc39a30, flat); }
  /* steel fingers of the expansion joint in rubber */
  b.box(.34, .016, 7.9, 0, .044, 0, 0x26272a, flat); for (const g of [-1, 1]) b.box(.07, .03, 7.9, g * .1, .046, 0, STEEL, flat);
  for (const g of [-1, 1]) {
    const p = [[3.94, 0], [3.94, .08], [4.1, .34], [4.17, .86], [4.36, .86], [4.42, .3], [4.5, .3], [4.5, -.3], [4.2, -.3]].map(q => [g * q[0], q[1]]);
    for (const x of [-1.51, 1.51]) b.ext(g > 0 ? p : p.reverse(), 2.99, x, 0, 0, CON, { bevel: 0, crease: .4 });
    for (const x of [-2.25, -.75, .75, 2.25]) { b.box(.09, .34, .1, x, 1.0, g * 4.27, STEEL); b.box(.2, .03, .2, x, .875, g * 4.27, STEEL, flat); }
    b.cyl(.055, L, 0, 1.17, g * 4.27, STEEL, { rz: HP, seg: 8 });
    for (const x of [-2.2, 1.6]) { b.box(.56, .012, .26, x, .045, g * 3.8, IRON, flat); b.box(.05, .08, .03, x + .7, .62, g * 4.12, [0xe89a30, 0, 0, 0, .15, .4], flat); }
    b.cyl(.07, .5, 1.6, -.6, g * 4.52, IRON, { seg: 6 });
  }
  b.part('pier'); b.rbox(1.05, .56, 8.9, 0, -1.18, 0, CON2, { r: .1 });
  for (const [z, t] of [[-3.55, .09], [-1.2, 0], [1.2, 0], [3.55, -.09]]) {
    const at = y => z - Math.tan(t) * y * -1;
    b.cyl(.31, .5, 0, -1.6, at(-.4), CON2, { seg: 12, rx: t }); b.cyl(.315, .8, 0, -2.2, at(-1), WET, { seg: 12, rx: t }); b.cyl(.35, 4.2, 0, -4.6, at(-3.4), WEED, { seg: 12, rx: t });
  }
  b.part('lamp'); b.box(.34, .3, .34, 0, .98, 4.27, IRON); b.cyl(.085, 5.9, 0, 3.95, 4.27, STEEL, { rt: .6, seg: 8 });
  b.tube([[0, 6.85, 4.27], [0, 7.15, 4.1], [0, 7.28, 3.6], [0, 7.3, 2.85]], .045, STEEL, { n: 4, seg: 6 });
  b.box(.24, .1, .78, 0, 7.3, 2.6, 0x5a6064); b.box(.17, .02, .55, 0, 7.245, 2.58, [0xffe6b8, 0, 0, 0, .55, .3], flat);
  return b.build();
}
