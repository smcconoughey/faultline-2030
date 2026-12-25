/* Machines flown in to a reinforcement pad: United States, Britain, Ashfall. Drawn in real metres from drawings and photographs,
   scaled once by the last line. +z is forward, the crew's right is -X. meta.lift holds the four sling points. */
import { HP, PI } from '../util.js';
import { CANVAS } from './common.js';
import { IFV, SPG } from './armor.js';
import { CAR } from './wheeled.js';
import { gunner, rider } from './people.js';
import { lat, P2, P3, LAMP, AMB, GUNM, HOLE, SENS, cv, cvm, tyre, bar, rail, grille, hatch, tail, whip, roll, jerry, lump, mg, autogun, groove, groove2, grow, gear, lean, pane, crate, sitter, M_TANK, M_LORRY } from './west_kit.js';
import { bands, lifts } from './bands.js';

const { sin, abs, max, min } = Math, HUB = [0x4b5638, 0, 0, .15, 0, .7], X = (s, l) => l.map(([x, y, z]) => [s * x, y, z]), PACKS = [0x4d5138, 0, 0, 0, 0, .98], DUST = [0x77705a, 0, 0, 0, 0, .98], AM = [0xd98a2c, 0, 0, .05, 0, .45];

Object.assign(IFV, {
  /* LAV-25: 6.39 x 2.5 m, laid over the maker's three-view. Boat bow with its belt at 1.19 m, flanks leaning in above and below it, four
     wheels a side set in pairs, low faceted turret a hand's breadth left of the middle, spare wheel lying on the left rear flank */
  lav25(b) {
    for (const s of [-1, 1]) for (const z of [1.61, .51, -.83, -1.87]) { tyre(b, s * 1.08, .48, z, .48, .3, { rim: HUB, lugs: 16, q: .5 }); bar(b, [s * .5, .74, z], [s * .96, .48, z], .055, 'k', 6); b.cyl(z > 0 ? .085 : .045, .42, s * .84, .92, z + (z > 0 ? 0 : .2), 'k', { seg: 8, rx: z > 0 ? 0 : -.35 }); }
    /* hull above the belt, bow and stern below it, narrow tub behind the wheels */
    cvm(b, [[1.24, 1.19, 2.18], [1.24, 1.1, 2.1], [1.24, 1.19, -3.06], [1.24, 1.1, -3.03], [.87, 1.19, 2.95], [.25, 1.19, 3.18], [.8, 1.73, 1.73], [.8, 1.815, .77], [.8, 1.88, -3.18], [.8, 1.12, 2.9]], 'p', { bv: .02 });
    cvm(b, [[1.22, 1.13, 2.14], [.87, 1.185, 2.93], [.25, 1.185, 3.16], [.69, .51, 2.22], [.71, .55, 1.96], [1.19, 1.13, 2.06]], 'p', { bv: .02 });
    cvm(b, [[.7, 1.12, 2.1], [.7, 1.12, -2.5], [.7, .52, 2.1], [.7, .55, -2.5]], P3, { bv: .02 });
    cvm(b, [[1.2, 1.13, .16], [1.2, 1.13, -.42], [.8, .56, -.02], [.8, .56, -.3], [.6, 1.13, .16], [.6, 1.13, -.42]], 'p', { bv: .015 });
    cvm(b, [[1.2, 1.13, -2.38], [1.2, 1.13, -3.02], [.72, .55, -2.46], [.72, .55, -2.84], [.5, 1.13, -2.38], [.5, 1.13, -3.04]], 'p', { bv: .02 });
    groove(b, [[0, 1.175, 3.17], [0, .52, 2.24]], .012); groove2(b, [[1.245, 1.2, 2.18], [.81, 1.72, 1.74]], .012); b.box(1.7, .02, .02, 0, 1.2, 3.06, 'k', { bevel: 0 });
    /* deck of the bow: engine hatch and the two louvred grilles on the right, winch cover and driver on the left */
    const slope = z => 1.19 + (3.18 - z) * .3725; groove(b, [[.04, slope(1.76) + .003, 1.76], [.04, slope(2.56), 2.56], [-.1, slope(2.62), 2.62], [-.72, slope(2.62), 2.62], [-.72, slope(1.82), 1.82]], .01);
    grille(b, .82, .8, -.38, 1.775, 1.36, 8, { rx: .1 }); grille(b, .64, .5, -.34, 1.83, .57, 6, { rx: .03 }); b.box(.34, .03, .34, .36, slope(2.62) + .02, 2.62, P2, { rx: .357, bevel: .01 }); b.box(.12, .05, .12, .36, slope(2.96) + .03, 2.96, 'd', { rx: .357, bevel: .01 });
    lat(b, [[.001, 0], [.3, 0], [.3, .04], [.24, .06], [.22, .1], [.001, .115]], .4, 1.79, 1.32, 'p', { axis: 'y', seg: 18, crease: .5 }); for (const k of [-.55, 0, .55]) b.box(.17, .09, .06, .4 + sin(k) * .36, 1.83, 1.32 + Math.cos(k) * .36, SENS, { ry: k, bevel: .01 });
    b.sym(s => {
      /* double lamp on a post, bow shackle, mirror, lifting eyes, vision ports */
      const x = s * .86; b.box(.05, .2, .05, x, 1.32, 2.72, 'd', { bevel: 0 }); b.cyl(.085, .1, x, 1.5, 2.76, 'd', { rx: HP, seg: 12 }); b.cyl(.072, .015, x, 1.5, 2.815, LAMP, { rx: HP, seg: 12 }); b.cyl(.06, .08, x + s * .15, 1.4, 2.74, 'd', { rx: HP, seg: 10 }); b.cyl(.052, .015, x + s * .15, 1.4, 2.785, AM, { rx: HP, seg: 10 }); rail(b, [[x - s * .1, 1.2, 2.86], [x - s * .1, 1.62, 2.86], [x + s * .22, 1.56, 2.82], [x + s * .22, 1.2, 2.74]], .012, 'd', 4);
      rail(b, X(s, [[.98, 1.52, 2.2], [1.2, 1.72, 2.24]]), .014, 'd', 4); b.box(.13, .22, .04, s * 1.22, 1.78, 2.25, 'k', { bevel: .015 }); b.torus(.055, .018, s * .5, .8, 2.74, 'd', { seg: 8, rx: .3 }); b.box(.03, .045, 5.1, s * 1.245, 1.145, -.45, P2, { bevel: 0 });
      for (const z of [1.62, .5]) b.box(.03, .1, .16, s * 1.06, 1.43, z, 'd', { rz: s * .62, bevel: .01 }); for (const z of [-1.78, -2.2]) b.box(.035, .11, .2, s * .945, 1.62, z, SENS, { rz: s * .62, bevel: .01 });
      /* propeller and rudder behind the last wheel */
      lat(b, [[.17, -.05], [.19, -.05], [.19, .05], [.17, .05]], s * .98, .82, -2.78, 'd', { seg: 14, crease: .5 }); for (const a of [.4, 1.45]) b.box(.32, .06, .02, s * .98, .82, -2.78, 'm', { rz: a, bevel: 0 }); b.box(.03, .34, .16, s * .98, .84, -2.98, P2, { bevel: .01 });
      /* rear doors, lamps, step */
      b.box(.66, .98, .045, s * .36, 1.31, -3.1, P2, { rx: -.09, bevel: .015 }); b.box(.16, .07, .02, s * .36, 1.62, -3.15, SENS, { bevel: 0 }); b.box(.04, .2, .05, s * .1, 1.3, -3.14, 'd', { bevel: 0 }); for (const y of [1.0, 1.62]) b.box(.09, .06, .06, s * .71, y, -3.12, 'd', { bevel: 0 }); tail(b, s * .94, 1.4, -3.16, .12); b.box(.3, .1, .12, s * .5, .64, -2.92, 'd', { bevel: .01 });
      /* roof hatches of the scouts */
      b.box(.62, .035, .52, s * .36, 1.895, -2.74, P2, { bevel: .012 }); b.box(.06, .05, .1, s * .58, 1.915, -2.46, 'd', { bevel: 0 });
    });
    /* left flank: door, tools, spare wheel tipped onto the slope; right flank: exhaust in its perforated jacket and a rolled net */
    cv(b, [[1.235, 1.22, .24], [1.235, 1.22, -.36], [.93, 1.66, .24], [.93, 1.66, -.36], [1.27, 1.235, .24], [1.27, 1.235, -.36], [.965, 1.675, .24], [.965, 1.675, -.36]], P2, { bv: .012 });
    b.cyl(.02, 1.4, 1.245, 1.29, -1.5, 0x6d5636, { rx: HP, seg: 6 }); b.box(.02, .14, .2, 1.24, 1.3, -.72, 'k', { rz: .62, bevel: 0 });
    b.part('body'); { const n = b.parts.get('body').length; tyre(b, .001, 0, 0, .47, .28, { rim: HUB, lugs: 16, q: .5 }); const l = b.parts.get('body'); for (let i = n; i < l.length; i++) { l[i].rotateZ(.92); l[i].translate(1.18, 1.66, -2.3); } } bar(b, [.95, 1.5, -2.3], [1.24, 1.8, -2.3], .05, 'd', 6);
    lat(b, [[.001, -.56], [.13, -.56], [.15, -.5], [.15, .5], [.13, .56], [.001, .56]], -1.05, 1.63, -.02, [0x4a4238, 0, 0, .5, 0, .8], { seg: 12, crease: .6 }); for (const z of [-.4, 0, .4]) lat(b, [[.15, -.02], [.165, -.02], [.165, .02], [.15, .02]], -1.05, 1.63, z - .02, 'd', { seg: 12 }); b.tube([[-1.05, 1.63, .5], [-1.03, 1.66, .74], [-.9, 1.7, .98], [-.78, 1.72, 1.08]], .075, [0x5a4a3a, 0, 0, .4, 0, .8], { seg: 8, n: 8 }); b.cyl(.055, .3, -1.08, 1.65, -.7, 'k', { rx: HP - .25, seg: 8 });
    lump(b, .34, .3, .72, -1.12, 1.5, -1.5, PACKS); lump(b, .34, .3, .6, -1.12, 1.52, -2.2, DUST); for (const z of [-1.36, -1.66, -2.1, -2.34]) b.box(.4, .03, .04, -1.11, 1.66, z, 'k', { rz: .62, bevel: 0 }); jerry(b, -1.14, 1.32, -2.72, PACKS, { rz: -.4 });
    b.box(1.0, .018, .5, -.12, 1.886, -2.12, 't', { bevel: 0 }); 
    /* turret */
    const x = .16, Z = -.83, Y = 1.99; b.part('turret', [x, 1.88, Z]);
    lat(b, [[.001, 0], [.8, 0], [.8, .1], [.76, .125], [.001, .125]], x, 1.865, Z, 'd', { axis: 'y', seg: 28, crease: .4 });
    /* eight-sided: narrow raked front, widest at the ring, drawn in again towards the rack; undercut below the front edge */
    cv(b, [-1, 1].flatMap(s => [[.46, 2.1, .0], [.4, Y, -.14], [.79, Y + .02, -.72], [.79, Y + .02, -1.3], [.62, Y + .02, -2.1], [.34, 2.4, -.24], [.6, 2.41, -.66], [.64, 2.41, -1.28], [.52, 2.39, -1.9], [.6, 2.36, -2.13]].map(([u, y, z]) => [x + s * u, y, z])), 'p', { bv: .02 });
    for (const s of [-1, 1]) { groove(b, [[.8, 2.0, -.71], [.61, 2.41, -.65]].map(([u, y, z]) => [x + s * u, y, z]), .01); groove(b, [[.8, 2.0, -1.31], [.65, 2.41, -1.28]].map(([u, y, z]) => [x + s * u, y, z]), .01);
      /* sights under hoods, two hatches, crossed smoke tubes at the cheeks */
      b.box(.22, .16, .28, x + s * .34, 2.47, -.6, P2, { bevel: .02 }); b.box(.17, .1, .02, x + s * .34, 2.475, -.455, SENS, { bevel: 0 }); b.box(.24, .02, .1, x + s * .34, 2.555, -.45, 'd', { bevel: 0 });
      for (const k of [0, 1]) for (const j of [0, 1]) { const e = { rx: k ? 1.1 : .55, ry: s * (j ? 1.0 : .45), seg: 8 }, p = [x + s * (.56 + j * .09), 2.13 + k * .03 - .04, .02 - j * .16 + k * .05]; b.cyl(.052, .27, ...p, 'd', e); b.cyl(.04, .275, ...p, HOLE, e); }
      bar(b, [x + s * .74, 2.16, -1.0], [x + s * .74, 2.16, -1.2], .02, 'd', 5); }
    hatch(b, x - .27, 2.4, -1.1, .3); hatch(b, x + .38, 2.4, -1.1, .27); for (let i = 0; i < 7; i++) { const a = -1.7 + i * .57; b.box(.13, .08, .05, x - .27 + sin(a) * .37, 2.44, -1.1 + Math.cos(a) * .37, SENS, { ry: a, bevel: 0 }); }
    /* rack across the back, packed, with a mesh front */
    rail(b, [[x - .6, 2.08, -2.14], [x - .5, 2.08, -2.46], [x + .5, 2.08, -2.46], [x + .6, 2.08, -2.14]], .018, 'd'); rail(b, [[x - .6, 2.38, -2.14], [x - .5, 2.38, -2.48], [x + .5, 2.38, -2.48], [x + .6, 2.38, -2.14]], .018, 'd'); for (let i = 0; i < 7; i++) { const u = x - .5 + i / 6; bar(b, [u, 2.08, -2.46], [u, 2.38, -2.48], .012, 'd', 4); } b.box(1.05, .02, .32, x, 2.09, -2.3, 'd', { bevel: 0 });
    lump(b, .5, .36, .36, x - .26, 2.28, -2.3, PACKS); lump(b, .46, .3, .36, x + .26, 2.25, -2.3, DUST); roll(b, x, 2.5, -2.22, .95, .11, CANVAS);
    b.box(.92, .018, .42, x, 2.412, -1.66, 't', { bevel: 0 });
    /* loader's M240 on its arm */
    bar(b, [x - .5, 2.42, -.72], [x - .42, 2.66, -.72], .022, 'd', 6); mg(b, x - .42, 2.74, -.74, { len: .72, r: .018 });
    whip(b, x + .48, 2.38, -1.84, 2.0); whip(b, x - .48, 2.38, -1.84, 1.7);
    /* 25 mm gun in its rotor and tapered sleeve, coaxial gun beside it */
    const gy = 2.13; b.part('barrel', [x - .02, gy, -.12], 'turret');
    b.cyl(.17, .5, x - .02, gy, -.02, 'd', { rz: HP, seg: 14 }); lat(b, [[.001, 0], [.15, 0], [.15, .16], [.075, .4], [.055, .42], [.001, .42]], x - .02, gy, .0, 'p', { seg: 14, crease: .5 }); lat(b, [[.03, 0], [.03, .22], [.018, .22], [.018, .4], [.001, .4]], x - .2, gy - .02, .06, GUNM, { seg: 8 });
    autogun(b, .034, 1.36, x - .02, gy, .38); b.meta.elev = 0; 
    /* Marine Corps woodland: green, brown and black in shapes a metre wide */
    bands(b, 0x4b5638, [
      [0x6b4a33, (u, y, z) => max(.36 - abs(z * .8 + u * .45 - 2.0 + .18 * sin(u * 3 + y * 2)), .34 - abs(z * .85 - u * .5 + 1.0 + .16 * sin(u * 2.6 + 1)), .3 - abs(z * .8 + u * .6 + 2.45 + .1 * sin(u * 4)))],
      [0x202322, (u, y, z) => max(.24 - abs(z * .75 - u * .55 - 1.05 + .16 * sin(u * 3.1 + y * 3)), .2 - abs(z * .8 + u * .55 + 1.75 + .14 * sin(u * 3)), .2 - abs(z * .6 + u * .8 - 2.35 + .1 * sin(y * 5)))],
    ], ['body', 'turret', 'barrel']);
    b.meta.mh = 2.8; lifts(b, M_TANK, [[.72, 1.82, 1.5], [.72, 1.92, -3.0]]); grow(b, M_TANK);
  },
});

/* road wheel, bumper and body fittings of the Safir jeep */
/* the jeep stands a little larger than life, or it is lost among the others from high up */
const JEEP = M_TANK * 1.12, BLACK = [0x1b1c1c, 0, 0, .4, 0, .6], RIM = [0x232524, 0, 0, .5, 0, .5], CLOTH = [0x4a4438, 0, 0, 0, 0, .95];
Object.assign(SPG, {
  /* BvS 10 Viking with the 81 mm mortar: two tracked cars on one steering joint, 7.6 x 2.34 m. Measured off a side view: wedge bow,
     raked windscreen with the angular post between its panes, roof at 2.17 m; the second car is a closed locker in front and an open
     bed behind it, where the mortar stands on its turntable */
  viking(b) {
    const run = { lo: 1, x: .855, tw: .6, r: .2, top: .76, rf: .2, rr: .19, yf: .57, yr: .3, pitch: .17, rollers: [], drive: 1 };
    gear(b, { ...run, wheels: [3.02, 2.6, 2.17, 1.74, 1.28], zf: 3.5, zr: .76 }); gear(b, { ...run, wheels: [-1.14, -1.6, -2.03, -2.45, -2.88], zf: -.7, zr: -3.34 });
    /* tubs between the tracks */
    cvm(b, [[.52, .95, 3.66], [.52, .5, 3.5], [.46, .34, 3.1], [.46, .34, .8], [.52, .95, .42]], 'd', { bv: .02 }); cvm(b, [[.52, .95, -.42], [.52, .5, -.6], [.46, .34, -.9], [.46, .34, -3.2], [.52, .95, -3.5]], 'd', { bv: .02 });
    /* front car: low bow, cab with raked screen and chamfered rear corners */
    cvm(b, [[1.1, .93, 3.68], [1.09, 1.13, 3.79], [1.06, 1.36, 3.7], [.98, 1.585, 3.06], [1.0, 1.585, .5], [1.12, .93, .56], [1.12, 1.3, .5]], 'p', { bv: .025 });
    cvm(b, [[1.1, 1.36, 3.0], [.99, 1.58, 3.1], [.91, 2.09, 2.66], [.89, 2.17, 2.36], [.92, 2.17, .62], [1.11, 1.3, .54], [.62, 2.16, .32], [.68, 1.2, .26]], 'p', { bv: .025 }); cvm(b, [[1.12, .93, .62], [.7, .93, .28], [1.12, 1.4, .56], [.7, 1.4, .27]], 'p', { bv: .015 });
    /* second car: locker with its raked front, then the bed: floor, low sides, bins across the tail */
    cvm(b, [[1.1, .93, -.62], [.72, .93, -.36], [.66, 2.08, -.62], [.93, 2.12, -.86], [.93, 2.14, -1.86], [1.1, .93, -1.86], [1.11, 1.45, -.82], [1.11, 1.45, -1.86]], 'p', { bv: .025 });
    b.box(2.16, .1, 1.7, 0, .97, -2.68, P3, { bevel: .015 }); b.box(1.76, .02, 1.12, 0, 1.03, -2.44, HOLE, { bevel: 0 });
    b.sym(s => {
      b.box(.05, .34, 1.2, s * 1.07, 1.17, -2.46, 'p', { bevel: .012 }); b.box(.74, .62, .46, s * .7, 1.33, -3.27, 'p', { bevel: .025 }); b.box(.6, .02, .4, s * .7, 1.65, -3.27, P2, { bevel: 0 }); for (const x of [.5, .88]) b.box(.05, .1, .03, s * x, 1.5, -3.51, 'd', { bevel: 0 });
      /* doors, side windows, hinges, reflectors */
      const L = [[1.09, 1.42, 2.94], [1.09, 1.42, 1.0], [.925, 2.12, 1.0], [.915, 2.12, 2.62]].map(([x, y, z]) => [s * x, y, z]); pane(b, L, .1, .3, .16, .74, { fw: .035 });
      for (const z of [2.02, .98]) groove(b, X(s, [[1.125, .98, z], [1.115, 1.42, z], [.93, 2.12, z]]), .01); groove(b, X(s, [[1.12, .98, 2.98], [1.11, 1.4, 2.98], [.93, 2.12, 2.6]]), .01); for (const [z, y] of [[1.2, 1.16], [2.2, 1.16]]) b.box(.03, .04, .22, s * 1.13, y, z, 'd', { bevel: 0 });
      for (const [z, y] of [[3.3, 1.12], [.8, 1.04], [-.98, 1.04], [-1.7, 1.04], [-3.2, 1.1]]) b.box(.02, .06, .1, s * 1.125, y, z, AM, { bevel: 0 }); groove(b, X(s, [[1.12, .98, -1.2], [1.12, 1.45, -1.2], [.94, 2.12, -1.2]]), .01);
      /* bow: lamp blocks, hinged mudflaps, mirrors, smoke tubes fanned over the screen */
      b.box(.4, .17, .06, s * .8, 1.24, 3.75, 'k', { rx: .22, bevel: .01 }); b.box(.14, .1, .02, s * .72, 1.245, 3.79, LAMP, { rx: .22, bevel: 0 }); b.box(.1, .1, .02, s * .9, 1.245, 3.79, AMB, { rx: .22, bevel: 0 });
      b.box(.62, .22, .04, s * .86, .84, 3.8, DUST, { rx: .35, bevel: .01 }); b.box(.62, .46, .04, s * .86, .74, -3.7, DUST, { rx: -.28, bevel: .01 }); rail(b, X(s, [[1.02, 1.62, 2.96], [1.3, 1.74, 2.96]]), .016, 'd', 4); b.box(.14, .26, .05, s * 1.34, 1.78, 2.96, 'k', { bevel: .015 });
      for (let i = 0; i < 3; i++) for (const j of [0, 1]) { const e = { rx: .9 - j * .25, ry: s * (.25 + i * .4), seg: 8 }, p = [s * (.56 + i * .1), 2.24 + j * .1, 2.42 - i * .05]; if (j && i === 2) continue; b.cyl(.05, .28, ...p, 'd', e); b.cyl(.038, .285, ...p, HOLE, e); }
      /* screen in two panes, wipers */
      const W = [[.98, 1.6, 3.07], [.14, 1.6, 3.07], [.14, 2.1, 2.645], [.9, 2.1, 2.645]].map(([x, y, z]) => [s * x, y, z]); pane(b, W, .1, .92, .2, .86, { fw: .04 }); bar(b, [s * .3, 1.68, 3.03], [s * .66, 1.84, 2.9], .01, 'k', 4);
      tail(b, s * .98, 1.12, -3.54, .14); jerry(b, s * .42, 1.06, -3.6, PACKS); rail(b, X(s, [[.86, 2.17, .7], [.86, 2.26, .7], [.86, 2.26, 1.0], [.86, 2.17, 1.0]]), .014, 'd', 4);
    });
    /* bow gear: hatch over the engine, winch, plate, the red strop coiled over the nose */
    const hood = z => 1.36 + (3.7 - z) * .352; b.box(1.5, .025, .5, 0, hood(3.36) + .012, 3.36, P2, { rx: .338, bevel: 0 }); for (const x of [-.5, .5]) b.box(.09, .05, .1, x, hood(3.6) + .03, 3.6, 'd', { rx: .338, bevel: 0 }); b.box(.5, .13, .012, .1, 1.22, 3.768, [0xc9c9bd, 0, 0, 0, 0, .8], { rx: .22, bevel: 0 }); b.box(.7, .22, .2, 0, .82, 3.68, 'd', { bevel: .02 }); b.cyl(.07, .5, 0, .82, 3.79, 'm', { rz: HP, seg: 10 });
    b.torus(.13, .045, -.34, 1.36, 3.76, [0x9c3a2c, 0, 0, 0, 0, .95], { rx: -.3, seg: 14 }); b.tube([[-.36, 1.24, 3.82], [-.3, 1.0, 3.88], [-.12, .84, 3.86]], .035, [0x9c5a4c, 0, 0, 0, 0, .95], { seg: 6, n: 6 });
    cv(b, [[.17, 1.58, 3.12], [-.17, 1.58, 3.12], [0, 1.62, 3.3], [.17, 2.18, 2.58], [-.17, 2.18, 2.58], [0, 2.3, 2.72], [.17, 1.6, 2.6], [-.17, 1.6, 2.6]], 'p', { bv: .015 });
    /* steering joint: two rams, a ball and hoses in the gap */
    b.box(.5, .3, .5, 0, .72, .18, 'd', { bevel: .03 }); b.box(.44, .28, .4, 0, .72, -.28, 'd', { bevel: .03 }); b.sph(.17, 0, .74, -.03, 'm', { seg: 12 }); b.sym(s => { bar(b, [s * .3, .84, .32], [s * .24, .84, -.42], .055, 'm', 8); bar(b, [s * .3, .84, .32], [s * .27, .84, -.08], .075, 'd', 8); }); for (const [x, h] of [[-.2, 1.5], [.06, 1.4], [.26, 1.46]]) b.tube([[x, h, .28], [x + .03, h - .28, -.03], [x, h - .04, -.42]], .03, 'k', { seg: 6, n: 8 });
    /* roof of the front car: hatch rail, side colour, protected 12.7 mm station */
    b.box(1.36, .02, .62, 0, 2.185, .92, 't', { bevel: 0 }); lump(b, .5, .26, .36, -.52, 2.3, .52, PACKS); whip(b, .78, 2.17, .46, 1.7); whip(b, -.7, 2.12, -1.0, 1.5); b.box(1.3, .02, .5, 0, 2.15, -1.4, 't', { bevel: 0 });
    { const Z = 1.72, y = 2.17; lat(b, [[.46, 0], [.56, 0], [.56, .09], [.46, .09]], 0, y, Z, 'd', { axis: 'y', seg: 22, crease: .4 }); b.cyl(.45, .02, 0, y + .01, Z, HOLE, { seg: 18 });
      cv(b, [[-.34, y + .1, Z + .58], [.34, y + .1, Z + .58], [-.3, y + .58, Z + .44], [.3, y + .58, Z + .44], [-.34, y + .1, Z + .54], [.34, y + .1, Z + .54], [-.3, y + .58, Z + .4], [.3, y + .58, Z + .4]], P2, { bv: .01 });
      b.sym(s => { cv(b, [[.36, .1, .56], [.6, .1, .2], [.31, .56, .42], [.53, .5, .14]].flatMap(([x, h, z]) => [[s * x, y + h, Z + z], [s * (x - .03), y + h, Z + z - .04]]), P2, { bv: .008 }); cv(b, [[.6, .1, .18], [.6, .1, -.42], [.53, .5, .12], [.53, .42, -.42]].flatMap(([x, h, z]) => [[s * x, y + h, Z + z], [s * (x - .04), y + h, Z + z]]), P2, { bv: .008 }); b.box(.16, .2, .02, s * .2, y + .42, Z + .515, SENS, { rx: -.28, bevel: 0 }); });
      mg(b, 0, y + .62, Z + .1, { len: 1.25, r: .024 }); }
    /* bed: racks of 81 mm bombs along the locker's back wall, boxes, folded cover on hoops over the tail */
    b.box(1.7, .84, .03, 0, 1.52, -1.875, HOLE, { bevel: 0 }); for (let i = 0; i < 8; i++) for (let j = 0; j < 3; j++) if ((i * 5 + j * 3) % 7) { const x = -.7 + i * .2, y = 1.24 + j * .24; b.cyl(.052, .06, x, y, -1.9, [0x46503a, 0, 0, .1, 0, .6], { rx: HP, seg: 10 }); b.cyl(.03, .02, x, y, -1.935, 'm', { rx: HP, seg: 6 }); }
    crate(b, .5, .22, .3, .72, 1.12, -2.86, 0x4c5a3a); crate(b, .34, .2, .44, -.8, 1.11, -2.2, 0x4c5a3a); for (let i = 0; i < 3; i++) b.cyl(.045, .5, -.86 + i * .12, 1.16, -2.78, [0x3a4232, 0, 0, .1, 0, .6], { rx: HP, seg: 8 });
    b.sym(s => rail(b, X(s, [[1.02, 1.1, -3.52], [1.02, 1.78, -3.66], [.0, 1.86, -3.66]]), .022, 'd', 5)); roll(b, 0, 1.76, -3.56, 1.9, .16, CANVAS);
    /* loader on the right-hand bench, facing the tube from the side */
    { const l = b.parts.get('body'), n = l.length; sitter(b, 0, 1.42, 0, 0x5c5a40, 0x4a4a34, [.35, .4], { hat: 0x55573c }); for (let i = n; i < l.length; i++) l[i].rotateY(HP).translate(-.84, 0, -2.36); }
    /* 81 mm tube on its turntable, carried at sixty degrees */
    b.part('turret', [0, 1.02, -2.42]);
    lat(b, [[.001, 0], [.48, 0], [.48, .05], [.3, .08], [.24, .14], [.001, .14]], 0, 1.03, -2.42, 'd', { axis: 'y', seg: 22, crease: .4 }); b.sph(.09, 0, 1.2, -2.6, 'm', { seg: 10 });
    b.part('barrel', [0, 1.2, -2.6], 'turret');
    const up = lean(b, -1.0, 1.2, -2.6, () => {
      lat(b, [[.001, 0], [.07, 0], [.078, .05], [.078, .14], [.066, .18], [.066, .5], [.058, .54], [.055, 1.26], [.064, 1.27], [.064, 1.32], [.045, 1.32], [.045, 1.2]], 0, 1.2, -2.6, [0x2f3430, 0, 0, .6, 0, .45], { seg: 14, crease: .5 }); for (let i = 0; i < 7; i++) lat(b, [[.066, 0], [.076, .006], [.076, .018], [.066, .024]], 0, 1.2, -2.4 + i * .042, 'd', { seg: 12 }); b.cyl(.044, .02, 0, 1.2, -1.31, HOLE, { rx: HP, seg: 10 });
      b.box(.17, .09, .1, 0, 1.2, -1.74, 'd', { bevel: .015 }); b.box(.09, .14, .09, .16, 1.27, -1.74, 'd', { bevel: .01 }); b.sym(s => bar(b, [s * .06, 1.16, -1.74], [s * .34, .52, -1.95], .022, 'm', 6)); });
    b.meta.muzzle = up([0, 1.2, -1.26]); b.meta.recoil = .1; b.meta.elev = .16;
    /* broad upright bands of pale green and slate, as on the export machines and the Marines' own trials paint */
    const strip = [];   /* centre, half width, lean below and above the bend at 1.45 m */
    for (const [c, h, lo, hi] of [[3.6, .3, .1, -.35], [1.9, .25, -.3, .28], [.5, .27, .22, -.2], [-.8, .3, -.25, .3], [-1.98, .2, .3, -.2], [-3.25, .22, -.2, .2]]) for (const [s, k] of [[-1, lo], [1, hi]]) strip.push([0x3a3d40, [(x, y, z) => z - c + h - k * (y - 1.45) - .1 * x, (x, y, z) => c + h - z + k * 1.4 * (y - 1.45) + .1 * x, (x, y) => s * (y - 1.45), (x, y) => y - .5]]);
    bands(b, 0x929d84, strip, ['body']);
    b.meta.mh = 2.9; b.meta.roof_gun = [0, 2.8, 3.1].map(v => v * M_LORRY); lifts(b, M_LORRY, [[.88, 2.2, 2.2], [1.0, 1.66, -3.2]]); grow(b, M_LORRY);
  },
});

Object.assign(CAR, {
  /* Fath Safir with the 106 mm M40: 3.51 x 1.69 x 1.88 m. Flat-planed bonnet and mudguards, four round lamps in a tapered face, windscreen
     split in two so that the barrel lies between the halves, spare wheel on the left flank, rifle on a post in the bed */
  safir106(b) {
    const R = .39, WF = 1.12, WR = -1.1;
    for (const z of [WF, WR]) { for (const s of [-1, 1]) { tyre(b, s * .69, R, z, R, .26, { rim: RIM, lugs: 10, q: .54 }); b.box(.06, .05, .8, s * .42, R + .13, z, 'k', { bevel: 0 }); bar(b, [s * .5, R + .02, z + .1], [s * .44, .84, z + .06], .025, 'k', 5); } b.cyl(.05, 1.2, 0, R, z, 'k', { rz: HP, seg: 8 }); b.sph(.13, z > 0 ? .16 : 0, R, z, 'k', { seg: 8 }); }
    b.sym(s => b.box(.07, .11, 3.2, s * .36, .57, -.05, 'k', { bevel: 0 })); b.cyl(.03, 1.9, .1, .47, 0, 'm', { rx: HP, seg: 6 }); b.box(.36, .2, .5, 0, .5, .3, 'k', { bevel: .03 }); b.cyl(.05, .9, -.42, .46, -.9, 'd', { rx: HP, seg: 8 });
    /* nose with its tapered face, bonnet in flat planes, scuttle */
    cvm(b, [[.42, .62, 1.52], [.5, .8, 1.56], [.53, .98, 1.55], [.5, 1.02, 1.5], [.55, 1.16, .5], [.6, 1.1, .5], [.6, .62, .5], [.2, 1.08, 1.5], [.2, 1.22, .5]], 'p', { bv: .015 });
    cvm(b, [[.6, 1.1, .56], [.36, 1.21, .56], [.36, 1.23, .34], [.66, 1.14, .34], [.66, .56, .34], [.62, .56, .56]], 'p', { bv: .012 });
    for (const y of [.94, .83]) b.box(.36, .055, .02, 0, y, 1.565, HOLE, { bevel: 0 }); b.sym(s => { for (const x of [.27, .41]) { b.cyl(.068, .03, s * x, .9, 1.555, 'd', { rx: HP, seg: 12 }); b.cyl(.056, .02, s * x, .9, 1.572, LAMP, { rx: HP, seg: 12 }); } b.box(.04, .06, .06, s * .25, 1.19, .84, 'k', { bevel: 0 }); b.box(.03, .05, .1, s * .545, 1.04, 1.1, 'k', { bevel: 0 }); });
    groove2(b, [[.5, 1.025, 1.5], [.55, 1.165, .52]], .008); groove2(b, [[.2, 1.085, 1.49], [.21, 1.225, .5]], .006);
    /* winch bumper, mudguards folded out of flat plate */
    b.box(1.36, .13, .14, 0, .57, 1.68, BLACK, { bevel: .012 }); b.box(.42, .16, .16, 0, .6, 1.72, BLACK, { bevel: .02 }); b.sym(s => b.torus(.045, .014, s * .5, .53, 1.77, 'm', { seg: 8 }));
    b.sym(s => {
      for (const [a, c] of [[[1.62, .78], [1.42, .93]], [[1.42, .93], [.86, .95]], [[.86, .95], [.52, .58]]]) cv(b, [.5, .83].flatMap(x => [[s * x, a[1], a[0]], [s * x, a[1] - .035, a[0]], [s * x, c[1], c[0]], [s * x, c[1] - .035, c[0]]]), 'p', { bv: .006 });
      /* sill, step cut for the door, tub over the rear wheel, box along the top of it */
      b.box(.06, .2, .96, s * .66, .62, -.12, 'p', { bevel: .01 }); cv(b, [.62, .7].flatMap(x => [[s * x, .54, .36], [s * x, 1.14, .34], [s * x, .54, .12], [s * x, .78, .06], [s * x, 1.12, .22]]), 'p', { bv: .008 });
      cv(b, [.6, .72].flatMap(x => [[s * x, .72, -.42], [s * x, 1.02, -.62], [s * x, 1.02, -1.72], [s * x, .84, -.42], [s * x, .84, -1.72]]), 'p', { bv: .01 }); for (const [a, c] of [[[-.44, .54], [-.72, .86]], [[-.72, .86], [-1.46, .86]], [[-1.46, .86], [-1.62, .72]]]) cv(b, [.6, .84].flatMap(x => [[s * x, a[1], a[0]], [s * x, a[1] + .035, a[0]], [s * x, c[1], c[0]], [s * x, c[1] + .035, c[0]]]), 'p', { bv: .006 });
      b.box(.24, .16, .9, s * .7, 1.02, -1.2, 'p', { bevel: .012 }); rail(b, X(s, [[.7, 1.1, -.9], [.7, 1.17, -.9], [.7, 1.17, -1.5], [.7, 1.1, -1.5]]), .012, 'd', 5);
      jerry(b, s * .77, .66, .22, s > 0 ? 'p' : PACKS); b.box(.1, .1, .03, s * .6, .8, -1.77, [0x9c2018, 0, 0, 0, .15, .5], { bevel: 0 });
      /* half of the windscreen */
      const x0 = .12, x1 = .64, y0 = 1.2, y1 = 1.72, z0 = .42, z1 = .24, q = (x, y) => [s * x, y, z0 + (z1 - z0) * (y - y0) / (y1 - y0)]; for (const [a, c] of [[q(x0, y0), q(x1, y0)], [q(x1, y0), q(x1 - .03, y1)], [q(x1 - .03, y1), q(x0, y1)], [q(x0, y1), q(x0, y0)]]) bar(b, a, c, .024, 'd', 6); cv(b, [q(x0 + .02, y0 + .02), q(x1 - .02, y0 + .02), q(x1 - .05, y1 - .02), q(x0 + .02, y1 - .02)].flatMap(p => [p, [p[0], p[1], p[2] - .008]]), SENS, { bv: 0 });
    });
    /* floor, bed, tailboard, seats, wheel */
    b.box(1.24, .04, 2.1, 0, .6, -.66, 'd', { bevel: 0 }); b.box(1.24, .3, 1.16, 0, .72, -1.14, P3, { bevel: .015 }); b.box(1.36, .36, .04, 0, .84, -1.74, 'p', { bevel: .012 }); b.box(1.1, .12, .1, 0, .58, -1.79, BLACK, { bevel: .01 });
    for (const x of [-.36, .36]) { b.box(.42, .13, .44, x, .8, -.12, CLOTH, { bevel: .035 }); b.box(.42, .46, .1, x, 1.06, -.38, CLOTH, { rx: -.16, bevel: .035 }); } b.torus(.17, .014, .36, 1.12, .12, 'k', { rx: -.6, seg: 16 }); bar(b, [.36, 1.12, .12], [.36, .95, .34], .016, 'k', 5);
    rider(b, 'a_militia', .36, .98, -.16, [.14, .16, .3], [.1, -.4, .4], { legs: false, lean: .02 });
    { const l = b.parts.get('body'), n = l.length; tyre(b, .001, 0, 0, .39, .24, { rim: RIM, lugs: 10, q: .54 }); for (let i = n; i < l.length; i++) l[i].translate(.84, 1.02, -.42); } bar(b, [.62, 1.0, -.42], [.76, 1.0, -.42], .04, 'd', 6);
    crate(b, .24, .22, .62, -.44, .98, -1.32, 0x6a6240); for (let i = 0; i < 2; i++) b.cyl(.075, .72, .4 + i * .02, .95 + i * .15, -1.34, [0x5a5a3c, 0, 0, 0, 0, .85], { rx: HP, seg: 10 }); roll(b, 0, .98, -1.62, .8, .09, CANVAS); b.sym(s => b.box(.27, .02, .74, s * .36, 1.14, .93, 't', { rx: .14, rz: -s * .19, bevel: 0 }));
    /* post, traverse ring, cradle */
    const Z = -.78, Y = 1.62; b.part('turret', [0, .88, Z]);
    lat(b, [[.001, 0], [.2, 0], [.2, .04], [.11, .08], [.08, .16], [.08, .42], [.15, .46], [.15, .52], [.001, .52]], 0, .87, Z, 'd', { axis: 'y', seg: 16, crease: .4 }); b.sym(s => cv(b, [[.09, 1.36, .1], [.09, 1.36, -.1], [.09, 1.64, .05], [.09, 1.64, -.05]].flatMap(([x, y, z]) => [[s * x, y, Z + z], [s * (x + .035), y, Z + z]]), 'd', { bv: .006 })); b.torus(.13, .014, -.2, 1.46, Z - .06, 'm', { ry: HP, seg: 14 }); b.cyl(.015, .1, -.15, 1.46, Z - .06, 'm', { rz: HP, seg: 6 });
    gunner(b, 'a_militia', -.42, .88, Z - .5, [.72, .42]);
    /* rifle, 3.4 m: breech ring with its vents, fat chamber, plain tube; spotting rifle and sight above */
    b.part('barrel', [0, Y, Z], 'turret'); const O = [0x2c2f2b, 0, 0, .55, 0, .48], g = z => Z - .91 + z;
    lat(b, [[.001, .0], [.05, .0], [.05, .06], [.13, .07], [.145, .1], [.145, .25], [.125, .29], [.085, .34], [.085, .82], [.07, .94], [.058, 1.1], [.055, 3.3], [.062, 3.31], [.062, 3.4], [.052, 3.4], [.052, 3.2]], 0, Y, g(0), O, { seg: 18, crease: .5 }); b.cyl(.051, .02, 0, Y, g(3.32), HOLE, { rx: HP, seg: 12 });
    for (let i = 0; i < 6; i++) { const a = i / 6 * PI * 2 + .3; b.cyl(.026, .03, sin(a) * .095, Y + Math.cos(a) * .095, g(.066), HOLE, { rx: HP, seg: 7 }); } bar(b, [.1, Y + .08, g(.12)], [.16, Y + .24, g(.34)], .012, 'm', 5); b.sph(.025, .16, Y + .24, g(.34), 'k', { seg: 6 });
    for (const z of [.56, .9, 1.76, 2.7]) lat(b, [[.056, -.02], [.1 - z * .008, -.018], [.1 - z * .008, .018], [.056, .02]], 0, Y, g(z), 'd', { seg: 14 }); b.box(.16, .1, .3, 0, Y - .1, Z, 'd', { bevel: .02 });
    b.cyl(.026, .5, 0, Y + .15, g(.88), GUNM, { rx: HP, seg: 8 }); b.cyl(.013, .74, 0, Y + .15, g(1.5), GUNM, { rx: HP, seg: 6 }); for (const z of [.72, 1.76]) b.box(.03, .12, .04, 0, Y + .1, g(z), 'd', { bevel: 0 }); b.box(.1, .2, .13, .1, Y + .3, g(1.0), 'd', { bevel: .015 }); b.cyl(.03, .06, .1, Y + .32, g(1.08), SENS, { rx: HP, seg: 8 }); bar(b, [.08, Y + .06, g(1.0)], [.1, Y + .22, g(1.0)], .018, 'd', 5);
    b.meta.muzzle = [0, Y, g(3.42)]; b.meta.recoil = .04; b.meta.elev = 0;
    /* pale sand with big round black blotches and black front mudguards, as one of the parade Safirs wears it */
    const spots = [[.66, .93, 1.14, .3], [-.66, .93, 1.14, .3], [.04, 1.16, .88, .27], [.66, .88, .3, .27], [-.68, .72, .1, .25], [.7, .98, -1.3, .32], [-.7, .92, -1.12, .33], [-.2, .84, -1.74, .27], [.5, 1.0, 1.5, .1]];
    bands(b, 0xb9af90, [[0x232220, (x, y, z) => max(...spots.map(([a, c, d, r], i) => r + .02 * sin(z * 9 + i) + .02 * sin(y * 8 + i * 3) - Math.hypot(x - a, y - c, z - d)))]], ['body'], .2);
    b.meta.mh = 2.3; lifts(b, JEEP, [[.5, 1.04, 1.45], [.78, 1.1, -.98]]); grow(b, JEEP);
  },
});
