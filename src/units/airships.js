/* Airships for the Rust desktop game (rust/data/airships.json): the Russian Atlant-B armored bombardment
   airship and the Chinese high-altitude spy balloon. Exported by tools/rust-geo-entry.js; the browser
   game has no airships. Model frame: +z is the nose, y = 0 the centre of the envelope. */
import { MB } from '../kit.js';
import { HP, PI } from '../util.js';
import { F } from '../data.js';
import { prop, glow } from './air.js';

const TAU = PI * 2;
const cache = new Map();

/* paints: [hex, team, camo, metal, emissive, rough] */
const ARMOR = [0x3b3f3c, 0, 0, .55, 0, .5], ARMOR2 = [0x2c302e, 0, 0, .6, 0, .48], PLATE = [0x4a4f4a, 0, 0, .6, 0, .44];
const SKIN = [0x45494a, 0, 0, .35, 0, .55], RIB = [0x24272a, 0, 0, .7, 0, .45], BAY = [0x101112, 0, 0, .2, 0, .9];
const BOMB = [0x3f4636, 0, 0, .3, 0, .6], RED = glow(0xff2a18), GRN = glow(0x20e050), LAMP = glow(0xfff2c8), SOOT = [0x1b1c1d, 0, 0, .3, 0, .85];
const WHITE = [0xeeeeea, 0, 0, 0, 0, .7], WHITE2 = [0xd9d9d3, 0, 0, 0, 0, .74], CELL = [0x1d2c4a, 0, 0, .7, .05, .18], FRAME = [0xb8bcc0, 0, 0, .6, 0, .4];

/* envelope radius at fraction u (0 tail .. 1 nose) of a streamlined hull */
const hullR = (u, R) => R * Math.pow(Math.sin(PI * Math.min(1, Math.max(0, u)) * .98 + .02), .62) * (u > .5 ? 1 : .92 + .16 * u);

function atlant(b, f) {
  const L = 17, R = 2.5;
  /* the envelope: a long steel-skinned hull with armour belts */
  const prof = [[.001, -L / 2 - .05]]; for (let i = 1; i < 24; i++) { const u = i / 24; prof.push([hullR(u, R), -L / 2 + u * L]); } prof.push([.35, L / 2 - .08], [.001, L / 2]);
  b.lathe(prof, 0, 0, 0, SKIN, { seg: 24, crease: .9 });
  for (const u of [.24, .38, .52, .66, .8]) { const r = hullR(u, R) + .05; b.torus(r, .09, 0, 0, -L / 2 + u * L, RIB, { seg: 24, rx: 0 }); }
  /* overlapping armour plates over the upper half, riveted strips along the spine */
  for (let i = 0; i < 9; i++) {
    const u = .16 + i * .085, r = hullR(u, R), z = -L / 2 + u * L;
    for (const a of [-.95, -.48, 0, .48, .95]) b.box(.9, .07, 1.35, Math.sin(a) * (r + .02), Math.cos(a) * (r + .02), z, i % 2 ? PLATE : ARMOR, { rz: -a, bevel: .02 });
  }
  b.box(.22, .1, L * .66, 0, R + .07, -.3, ARMOR2);
  /* red-star roundel and team bands on the flanks */
  b.sym(s => {
    b.cyl(.62, .04, s * (R + .02), .15, 2.6, 't', { rz: HP, seg: 18 });
    b.cyl(.42, .05, s * (R + .03), .15, 2.6, [0xb52218, 0, 0, .1, 0, .6], { rz: HP, seg: 5 });
    b.box(.05, .34, 3.2, s * (hullR(.36, R) + .02), -.2, -L / 2 + .36 * L, 't', { rz: s * .08 });
  });
  /* cruciform X tail with team-colour tips */
  for (const a of [PI / 4, -PI / 4, PI * 3 / 4, -PI * 3 / 4]) {
    b.ext([[-L / 2 + .2, R * .3], [-L / 2 + 3.6, R * .62], [-L / 2 + 2.6, R + 1.7], [-L / 2 + .6, R + 1.9]], .14, 0, 0, 0, ARMOR, { rz: a, bevel: .03 });
    b.ext([[-L / 2 + .6, R + 1.55], [-L / 2 + 2.75, R + 1.38], [-L / 2 + 2.6, R + 1.7], [-L / 2 + .6, R + 1.9]], .16, 0, 0, 0, 't', { rz: a, bevel: .02 });
  }
  /* armoured gondola slung along the belly: slab sides, slit windows, glazed nose */
  const gy = -R - .55, gz = 1.0, GL = 7.6;
  b.box(1.9, 1.15, GL, 0, gy, gz, ARMOR, { bevel: .1 });
  b.box(1.5, .5, GL * .9, 0, gy + .7, gz, ARMOR2, { bevel: .06 });
  b.loft([{ at: gz + GL / 2 - .02, pts: [[.95, -.57], [.95, .57], [-.95, .57], [-.95, -.57]] }, { at: gz + GL / 2 + 1.0, pts: [[.55, -.45], [.62, .35], [-.62, .35], [-.55, -.45]] }, { at: gz + GL / 2 + 1.35, pts: [[.2, -.3], [.24, .1], [-.24, .1], [-.2, -.3]] }], 0, gy, 0, ARMOR, { crease: .6 });
  b.loft([{ at: gz + GL / 2 + .3, pts: [[.86, .05], [.9, .45], [-.9, .45], [-.86, .05]] }, { at: gz + GL / 2 + 1.05, pts: [[.5, -.05], [.56, .3], [-.56, .3], [-.5, -.05]] }], 0, gy, 0, 'g', { crease: .6 });
  b.sym(s => {
    for (let i = 0; i < 6; i++) b.box(.03, .14, .55, s * .96, gy + .22, gz + GL / 2 - .9 - i * 1.05, 'g');
    b.box(.04, .12, GL * .96, s * .97, gy - .2, gz, 't');
    /* add-on armour skirts with bolt heads */
    for (let i = 0; i < 4; i++) b.box(.08, .62, 1.7, s * 1.0, gy - .05, gz - GL / 2 + 1.0 + i * 1.85, PLATE, { bevel: .03 });
    /* nav lights */
    b.sph(.09, s * .98, gy + .3, gz + GL / 2 + .1, s > 0 ? GRN : RED, { seg: 6 });
  });
  /* bomb bay doors hanging open with a stick of bombs */
  b.box(1.2, .06, 3.6, 0, gy - .6, gz - 1.2, BAY);
  b.sym(s => b.box(.05, .5, 3.5, s * .62, gy - .82, gz - 1.2, ARMOR2, { rz: s * .35 }));
  for (let i = 0; i < 4; i++) for (const x of [-.28, .28]) {
    const z = gz - 2.6 + i * .95;
    b.lathe([[.001, -.45], [.12, -.38], [.16, -.1], [.16, .25], [.1, .42], [.001, .48]], x, gy - .78, z, BOMB, { seg: 10 });
  }
  /* searchlight and sensor ball under the nose */
  b.cyl(.2, .12, 0, gy - .62, gz + GL / 2 + .3, ARMOR2, { seg: 10 }); b.sph(.24, 0, gy - .78, gz + GL / 2 + .3, ARMOR2, { seg: 10 }); b.cyl(.12, .04, 0, gy - .8, gz + GL / 2 + .52, 'g', { rx: HP, seg: 10 });
  b.cyl(.16, .1, .6, gy - .64, gz + GL / 2 - .3, LAMP, { rx: HP, seg: 10 });
  /* four engine pods on outriggers, the props spinning */
  const pods = [[1, -1.2], [-1, -1.2], [1, 3.6], [-1, 3.6]];
  pods.forEach(([s, z], i) => {
    const px = s * (R + 1.5), py = -R * .45;
    b.part('body');
    b.box(1.6, .18, .5, s * (R + .55), py, z, ARMOR2, { rz: -s * .22 });
    b.lathe([[.001, -1.2], [.22, -1.05], [.36, -.6], [.38, .3], [.3, .8], [.16, 1.0], [.001, 1.04]], px, py, z, ARMOR, { seg: 12 });
    b.torus(.62, .06, px, py, z + 1.18, RIB, { seg: 16 });
    b.cyl(.07, .1, px, py + .4, z - .9, SOOT, { seg: 6 });
    prop(b, px, py, z + 1.2, .58, 4, .22, RIB, i ? 'prop' + (i + 1) : 'prop');
  });
  /* dorsal 30 mm turret (tracks aircraft) and the ventral one fixed in the body */
  b.part('turret', [0, R + .1, 3.4]);
  b.cyl(.55, .3, 0, R + .25, 3.4, ARMOR2, { seg: 12 }); b.box(.7, .32, .8, 0, R + .52, 3.4, ARMOR, { bevel: .05 });
  b.sym(s => b.cyl(.05, 1.4, s * .14, R + .55, 4.3, 'm', { rx: HP, seg: 6 }));
  b.part('body');
  b.cyl(.42, .28, 0, gy - .7, gz + 2.4, ARMOR2, { seg: 12 }); b.sym(s => b.cyl(.05, 1.1, s * .12, gy - .8, gz + 3.0, 'm', { rx: HP, seg: 6 }));
  /* warning beacons on the spine and fin tips */
  b.sph(.12, 0, R + .2, -L / 2 + 3.2, RED, { seg: 6 }); b.sph(.1, 0, R + .2, L / 2 - 4, RED, { seg: 6 });
  b.meta.muzzle = [0, gy - .9, gz - 1.2]; b.meta.mh = R + 1;
}

function balloon(b) {
  const R = 3.3;
  /* the envelope: a slightly squat sphere with gore seams and a crown valve */
  b.sph(R, 0, 0, 0, WHITE, { seg: 28 });
  for (let i = 0; i < 12; i++) b.torus(R * 1.002, .035, 0, 0, 0, WHITE2, { seg: 32, ry: i * PI / 12 });
  b.cyl(.38, .14, 0, R * .99, 0, FRAME, { seg: 12 });
  b.cyl(.6, .18, 0, -R * .97, 0, WHITE2, { seg: 14 });
  /* load lines down to the payload */
  const py = -R - 3.6, ring = [], K = 1.5;
  for (let i = 0; i < 8; i++) { const a = i * TAU / 8; ring.push([Math.cos(a) * R * .66, -R * .7, Math.sin(a) * R * .66]); }
  for (const [x, y, z] of ring) b.tube([[x, y, z], [x * .45, (y + py) / 2, z * .45], [x * .15, py + .75, z * .15]], .025, 'k', { seg: 4, n: 4 });
  b.cyl(.04, 1.6, 0, -R - 1.0, 0, 'k', { seg: 4 });
  /* payload truss: box frame, antennas, radar dome, and solar wings */
  b.box(1.0 * K, .9 * K, 1.0 * K, 0, py, 0, FRAME, { bevel: .03 });
  b.box(.8 * K, .6 * K, .8 * K, 0, py - .05, 0, [0x3c4046, 0, 0, .5, 0, .5]);
  b.box(.84 * K, .14, .84 * K, 0, py + .36 * K, 0, 't');
  b.sph(.32 * K, 0, py - .7, 0, WHITE2, { seg: 12 });
  for (const [x, z, h] of [[.4, .4, 1.6], [-.4, .4, 1.1], [.4, -.4, 1.3], [-.4, -.4, 2.0]]) b.cyl(.025, h * K, x * K, py - .5 - h * K / 2, z * K, 'm', { seg: 4 });
  b.sym(s => {
    b.box(1.6, .06, .08, s * 1.4, py + .3, 0, FRAME);
    for (let i = 0; i < 2; i++) {
      const x = s * (2.1 + i * 2.05);
      b.box(2.0, .05, 2.6, x, py + .3, 0, CELL, { rz: s * .12 });
      b.box(2.02, .06, .06, x, py + .31, 1.31, FRAME, { rz: s * .12 }); b.box(2.02, .06, .06, x, py + .31, -1.31, FRAME, { rz: s * .12 });
    }
  });
  /* steering propeller and rudder at the back of the payload */
  b.cyl(.08, .9, 0, py, -1.1, FRAME, { rx: HP, seg: 6 });
  b.box(.05, 1.0, .7, 0, py, -1.9, WHITE2);
  prop(b, 0, py, -1.6, .65, 2, .16, FRAME);
  b.part('body');
  b.sph(.09, 0, py - 1.25, 0, RED, { seg: 6 });
  b.meta.mh = R;
}

const KINDS = { atlant, balloon };

export function airshipModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = F[def.f], b = new MB(f ? f.dark : 0x2e3236, 0);
  (KINDS[(def.mo || {}).type] || atlant)(b, def.f);
  m = b.build(); cache.set(def.id, m); return m;
}
