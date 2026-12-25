/* The capturable reinforcement pad: a forward landing site of interlocking aluminium matting with worn paint, its gear dug in at the four
   corners and all four sides open to drive off. What only shows while somebody holds it sits in parts of its own: 'flag', 'crew', the
   side-colour bars 'side', the edge lights 'run0' to 'run3' (every fourth lamp, so they can be run round the edge), 'flood' and 'beacon'. */
import { GALV, rod, drum, pallet, gensetS, ladder, whip, ac, tires } from '../models_bld.js';
import { cloth, pennant } from '../units/flags.js';
import { deckhand } from '../units/people.js';
import { cell } from './fieldworks.js';
import { raw } from './eastkit.js';
import { S as K, surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';

const F0 = { bevel: 0 }, TOP = .06, PW = .37, PL = 2.1, R = 6.3, CUT = 2.1, UP = .12;
/* matting worn by wheels, panels swapped for newer ones, the dark of the joints */
const MATS = [0x8e98a3, 0x86909b, 0x949eaa, 0x818b96, 0x8a949f], NEWER = 0xa9b3bd, JOINT = 0x2b2a24, RUB = [0x55585a, 0x4d5052, 0x5d6062], OILY = 0x524e43;
const WHITE = [0xf4f2ea, 0xe6e3d9, 0xcfccc1], AMBER = [0xe0a52c, 0xcf982e, 0xb58a35], DUST = 0x9a8862, LANE = 0x8f7f5a;
const SHELT = 0x7d7a62, SHELT2 = 0x6c6a55, BLAD = 0x8d835f, BLAD2 = 0x7a7152, LINER = 0x3b3d38, SOCK = 0xe8742a, SOCK2 = 0xe6e2d6, PLY = 0xa08a5e, STEEL = [0x7f8587, 0, 0, .5, 0, .45];
const GREEN = [0x2ee07a, 0, 0, 0, 1, .3], WARM = [0xfff0c8, 0, 0, 0, 1.5, .3], FLASH = [0xff9a24, 0, 0, 0, 1.2, .3];
surf([...MATS, NEWER], 'steel'); surf([SHELT, SHELT2], 'corrugated'); surf([BLAD, BLAD2], 'fabric'); surf(PLY, 'wood');
const rnd = (i, j = 0) => { const s = Math.sin(i * 127.1 + j * 311.7 + 9.3) * 43758.5; return s - Math.floor(s); };
/* how far the matting reaches along a row: cut corners */
const reach = z => R - Math.max(0, Math.abs(z) - (R - CUT));

/* what is left of a convex outline [[x, z]...] inside a rectangle */
function clip(p, x0, z0, x1, z1) {
  for (const [k, s, v] of [[0, 1, x0], [0, -1, -x1], [1, 1, z0], [1, -1, -z1]]) {
    const o = []; for (let i = 0; i < p.length; i++) { const a = p[i], c = p[(i + 1) % p.length], da = a[k] * s - v, dc = c[k] * s - v; if (da >= 0) o.push(a); if (da * dc < 0) { const t = da / (da - dc); o.push([a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t]); } }
    p = o; if (p.length < 3) return null;
  }
  return p;
}
/* level faces gathered by colour */
class Lay {
  constructor() { this.m = new Map(); }
  put(col, p, y) { let q = this.m.get(col); if (!q) this.m.set(col, q = []); let A = 0; for (let i = 0; i < p.length; i++) { const a = p[i], c = p[(i + 1) % p.length]; A += a[1] * c[0] - a[0] * c[1]; } if (A < 0) p = p.slice().reverse(); for (let i = 1; i < p.length - 1; i++) for (const v of [p[0], p[i], p[i + 1]]) q.push(v[0], y, v[1]); }
  rect(col, x0, z0, x1, z1, y) { this.put(col, [[x0, z0], [x1, z0], [x1, z1], [x0, z1]], y); }
  into(b, o) { for (const [c, q] of this.m) raw(b, q, c, o); }
}
/* a strip of width w along points [[x, z]...], as four-sided pieces */
const strip = (pts, w) => pts.slice(1).map((q, i) => { const p = pts[i], dx = q[0] - p[0], dz = q[1] - p[1], L = Math.hypot(dx, dz) || 1, nx = -dz / L * w / 2, nz = dx / L * w / 2; return [[p[0] + nx, p[1] + nz], [q[0] + nx, q[1] + nz], [q[0] - nx, q[1] - nz], [p[0] - nx, p[1] - nz]]; });
const ringOf = (r, w, n, skip) => Array.from({ length: n }, (_, i) => i).filter(i => !skip(i)).map(i => { const a = i / n * TAU, e = (i + 1) / n * TAU; return [[Math.sin(a) * r, Math.cos(a) * r], [Math.sin(e) * r, Math.cos(e) * r], [Math.sin(e) * (r - w), Math.cos(e) * (r - w)], [Math.sin(a) * (r - w), Math.cos(a) * (r - w)]]; });
/* wheels that swung off the pad: both tracks of a curve */
const tracks = (x0, z0, a, bend, L, gauge) => { const c = Array.from({ length: 13 }, (_, i) => { const s = i / 12 * L, h = a + bend * s; return [x0 + Math.sin((a + h) / 2) * s, z0 + Math.cos((a + h) / 2) * s, h]; }); return [-1, 1].map(e => c.map(([x, z, h]) => [x + Math.cos(h) * e * gauge / 2, z - Math.sin(h) * e * gauge / 2])); };

function matting(b) {
  const floor = new Lay(), dark = new Lay(), paint = new Lay(), marks = new Lay(), side = new Lay(), n = Math.round(R * 2 / PW), H = PL / 2, cells = [];
  /* white H in a broken amber ring, and a guide bar on each side */
  const signs = [[WHITE, .1, [[[-1.45, -1.9], [-.95, -1.9], [-.95, 1.9], [-1.45, 1.9]], [[.95, -1.9], [1.45, -1.9], [1.45, 1.9], [.95, 1.9]], [[-.95, -.25], [.95, -.25], [.95, .25], [-.95, .25]]]], [AMBER, .16, ringOf(3.75, .3, 48, i => i % 12 === 0)],
    [WHITE, .24, [0, 1, 2, 3].flatMap(k => { const c = [1, 0, -1, 0][k], s = [0, 1, 0, -1][k], T = ([x, z]) => [x * c + z * s, z * c - x * s]; return [[[-.09, 4.15], [.09, 4.15], [.09, 5.1], [-.09, 5.1]], [[0, 3.95], [.36, 4.4], [-.36, 4.4]]].map(p => p.map(T)); })]];
  const team = [0, 1, 2, 3].map(k => { const c = [1, 0, -1, 0][k], s = [0, 1, 0, -1][k]; return [[-1.9, 5.5], [1.9, 5.5], [1.9, 5.86], [-1.9, 5.86]].map(([x, z]) => [x * c + z * s, z * c - x * s]); });
  const rubber = [...tracks(.1, .6, .08, -.012, 5.6, 1.7), ...tracks(-.2, .9, -.2, -.17, 6.2, 1.7), ...tracks(.4, -.3, 1.5, .05, 5.6, 1.6)].flatMap(t => strip(t, .24));
  for (let j = 0; j < n; j++) {
    const z0 = -R + j * PW, z1 = z0 + PW, zc = (z0 + z1) / 2, half = []; for (let i = 0; i < 12; i++) if (Math.abs(-R + (i + .5) * H) <= reach(zc) - .3) half.push(i); cells.push(new Set(half));
    for (let k = 0; k < half.length;) {
      const i = half[k], two = (i + j) % 2 === 0 && half[k + 1] === i + 1, x0 = -R + i * H, x1 = x0 + H * (two ? 2 : 1); k += two ? 2 : 1;
      const id = i + j * 13, y = TOP + (rnd(id, 5) - .5) * .008, fresh = rnd(id, 1) > .965; floor.rect(fresh ? NEWER : MATS[Math.floor(rnd(id, 2) * 5)], x0 + .012, z0 + .012, x1 - .012, z1 - .012, y);
      /* paint goes on panel by panel and wears off in patches */
      if (!fresh) for (const [cols, bare, list] of signs) for (const p of list) for (let q = 0; q < (two ? 6 : 3); q++) { const u = x0 + q * H / 3, c = clip(p, Math.max(u, x0 + .014), z0 + .014, Math.min(u + H / 3, x1 - .014), z1 - .014); if (c && rnd(id * 7 + q, 3) > bare) marks.put(cols[Math.floor(rnd(id * 7 + q, 4) ** 1.6 * 3)], c, y + .006); }
      for (const p of team) { const c = clip(p, x0 + .014, z0 + .014, x1 - .014, z1 - .014); if (c) side.put('t', c, y + .006); }
      for (const [m, p] of rubber.entries()) if (rnd(m, 8) > .2) { const c = clip(p, x0 + .012, z0 + .012, x1 - .012, z1 - .012); if (c && rnd(id + m, 6) > .25) paint.put(RUB[(id + m) % 3], c, y + .009); }
    }
    dark.rect(JOINT, -R + half[0] * H, z0, -R + (half.at(-1) + 1) * H, z1, TOP - .03);
  }
  /* oil dripped where they stand */
  for (const [x, z, r] of [[.3, .55, .42], [-.45, -.7, .3], [.75, -.35, .2]]) paint.put(OILY, Array.from({ length: 9 }, (_, i) => { const a = i / 9 * TAU, q = r * (.75 + .4 * rnd(i, x)); return [x + Math.sin(a) * q, z + Math.cos(a) * q]; }), TOP + .012);
  floor.into(b, { rough: .6, metal: .6 }); dark.into(b, { rough: 1 }); paint.into(b, { rough: .85, metal: .2 });
  /* a trace of light keeps the client from burying the markings in soil */
  marks.into(b, { rough: .8, emis: .02 }); b.part('side', [0, UP, 0]); side.into(b, { rough: .8, emis: .02 }); b.part('mat');
  /* ramped edge strips down to the ground */
  const lip = []; cells.forEach((row, j) => { for (const i of row) { const x0 = -R + i * H, x1 = x0 + H, z0 = -R + j * PW, z1 = z0 + PW, y = TOP - .004, w = .2, f = 0; const q = (a, c, d, e) => lip.push(...a, ...c, ...d, ...a, ...d, ...e);
    if (!row.has(i + 1)) q([x1, y, z1], [x1 + w, f, z1], [x1 + w, f, z0], [x1, y, z0]); if (!row.has(i - 1)) q([x0, y, z0], [x0 - w, f, z0], [x0 - w, f, z1], [x0, y, z1]);
    if (!cells[j + 1]?.has(i)) q([x0, y, z1], [x0, f, z1 + w], [x1, f, z1 + w], [x1, y, z1]); if (!cells[j - 1]?.has(i)) q([x1, y, z0], [x1, f, z0 - w], [x0, f, z0 - w], [x0, y, z0]); } });
  raw(b, lip, 0x67665b, { rough: .7, metal: .3 });
  /* tie-down rings let into the matting */
  for (const [x, z] of [[-2.3, -3.2], [2.3, -3.2], [-2.3, 3.2], [2.3, 3.2], [-4.9, -1.5], [4.9, -1.5], [-4.9, 1.5], [4.9, 1.5]]) { b.box(.26, .01, .26, x, TOP + .008, z, JOINT, F0); b.torus(.085, .018, x, TOP + .02, z, STEEL, { rx: HP, seg: 8 }); }
}
/* where the edge lights stand, going round */
function edge() {
  const c = [[R - CUT, -R], [R, -R + CUT], [R, R - CUT], [R - CUT, R], [-R + CUT, R], [-R, R - CUT], [-R, -R + CUT], [-R + CUT, -R]].map(([x, z]) => [x * 1.045, z * 1.045]), out = [], n = 24, L = c.map((p, i) => Math.hypot(c[(i + 1) % 8][0] - p[0], c[(i + 1) % 8][1] - p[1])), all = L.reduce((a, v) => a + v, 0);
  for (let k = 0; k < n; k++) { let s = (k + .5) / n * all, i = 0; while (s > L[i]) s -= L[i++]; const p = c[i], q = c[(i + 1) % 8], t = s / L[i]; out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]); }
  return out;
}
/* earth the wind and the rotors laid over the edges */
function drifts(b) {
  for (let k = 0; k < 15; k++) {
    const a = k / 15 * TAU + rnd(k, 1) * .3, m = Math.max(Math.abs(Math.sin(a)), Math.abs(Math.cos(a)), (Math.abs(Math.sin(a)) + Math.abs(Math.cos(a))) * R / (2 * R - CUT)), d = R / m + .22 + rnd(k, 2) * .25, w = .8 + rnd(k, 3) * 1.1, t = .32 + rnd(k, 4) * .3, x = Math.sin(a) * d, z = Math.cos(a) * d, q = [], n = 10;
    const P = (i, f) => { const e = i / n * TAU, j = f * (.8 + .4 * rnd(i % n, k)); return [Math.sin(e) * w * j, f > .7 ? -.02 : f > 0 ? .075 : .1, Math.cos(e) * t * j]; }; for (let i = 0; i < n; i++) { q.push(...P(0, 0), ...P(i, .55), ...P(i + 1, .55), ...P(i, .55), ...P(i, 1), ...P(i + 1, 1), ...P(i, .55), ...P(i + 1, 1), ...P(i + 1, .55)); }
    b.at(x, 0, z, a, () => raw(b, q, DUST, { rough: 1 }));
  }
}
/* gabions round the back of a corner; the corner looks along +z toward the middle of the pad */
const berm = (b, n = 3, h = .82) => { const w = .78; for (let i = 0; i < n; i++) b.at((i - (n - 1) / 2) * w, 0, -1.55, 0, () => cell(b, w, h, .7, i, i === 0 ? 'fbl' : i === n - 1 ? 'fbr' : 'fb', 1, .26, 4)); };
const wing = (b, s, h = .82) => b.at(s * 1.62, 0, -1.12, s * HP, () => cell(b, .78, h, .7, 4 + s, 'fblr', 1, .26, 4));
/* shelter with the landing officer's windows, aerials and cooling on its roof */
function hut(b) {
  const w = 2.1, d = 1.35, h = 1.42, y = .16; for (const s of [-1, 1]) b.box(.16, .16, d + .3, s * .75, .08, 0, 'm', F0); b.box(w, h, d, 0, y + h / 2, 0, SHELT, { bevel: .03 }); b.box(w + .1, .07, d + .1, 0, y + h + .03, 0, SHELT2, F0);
  for (const s of [-1, 1]) for (const t of [-1, 1]) b.box(.08, h, .08, s * w / 2, y + h / 2, t * d / 2, SHELT2, F0);
  b.box(w + .03, .13, d + .03, 0, y + h - .1, 0, 't', F0);
  b.box(1.16, .46, .03, .33, y + .9, d / 2 + .005, 'g', F0); for (const u of [-.25, .33, .91]) b.box(.04, .5, .05, u, y + .9, d / 2 + .01, SHELT2, F0); for (const v of [.66, 1.14]) b.box(1.24, .04, .06, .33, y + v, d / 2 + .01, SHELT2, F0); b.box(1.3, .03, .34, .33, y + 1.2, d / 2 + .16, SHELT2, { bevel: 0, rx: .25 });
  b.box(.52, 1.12, .03, -.68, y + .58, d / 2 + .008, SHELT2, F0); b.box(.05, .12, .05, -.5, y + .56, d / 2 + .03, 'm', F0); b.box(.6, .08, .34, -.68, .08, d / 2 + .3, PLY, F0);
  b.at(-.55, y + h + .06, -.2, 0, () => ac(b, .55)); whip(b, .85, y + h + .05, -.45, 1.9); whip(b, -.9, y + h + .05, -.5, 1.3); b.cyl(.05, .1, .75, y + h + .1, .4, 'm', { seg: 6 }); b.at(1.07, .3, -.3, HP, () => ladder(b, 1.35, .3));
  for (const u of [-.4, .1, .6]) for (const v of [0, 1]) b.box(.46, .13, .28, u + v * .12, .07 + v * .13, d / 2 + .72 + v * .02, v ? 0xa8946c : 0x97835c, { bevel: .04, rough: 1 });
}
/* floodlights on a braced pole, dark until somebody holds the place */
function flood(b, h, at) {
  b.box(.5, .14, .5, 0, .07, 0, 0x8b887d, F0); b.cyl(.075, h, 0, h / 2, 0, GALV, { seg: 7, rt: .6 }); for (const s of [-1, 1]) rod(b, [s * .75, 0, -.35], [0, h * .42, 0], .025, GALV, 4); rod(b, [0, 0, .7], [0, h * .42, 0], .025, GALV, 4);
  b.box(1.25, .07, .07, 0, h, 0, GALV, F0); for (const u of [-.45, 0, .45]) b.box(.36, .27, .16, u, h - .1, .11, 'd', { rx: .72, bevel: .02 }); b.at(.13, .7, 0, 0, () => b.box(.22, .3, .16, 0, 0, 0, SHELT2, F0));
  b.part('flood'); for (const u of [-.45, 0, .45]) b.box(.3, .2, .02, u, h - .165, .175, WARM, { rx: .72, bevel: 0 }); b.part('body');
}
/* fuel bladder in its lined berm, pump, hose and fire bottle */
function fuel(b) {
  const S2 = (w, d, y) => ({ at: y, pts: K.sup(w, d, 4.2, 0, 0, 20) }); b.loft([S2(3.1, 2.1, 0), S2(2.95, 1.95, .26), S2(2.72, 1.72, .26), S2(2.6, 1.6, .05)], 0, 0, -.55, LINER, { axis: 'y', crease: .8 });
  b.loft([[1.9, 1.05, .06], [2.4, 1.44, .14], [2.46, 1.5, .28], [2.3, 1.36, .43], [1.8, .96, .53], [.8, .4, .56]].map(q => S2(...q)), 0, 0, -.55, BLAD, { axis: 'y', crease: 1.2, rough: .8 }); b.box(.09, .012, 1.0, .3, .565, -.55, BLAD2, F0); b.cyl(.11, .06, -.5, .57, -.55, 'm', { seg: 8 });
  b.at(-1.0, 0, .95, .3, () => { b.box(.78, .06, .5, 0, .1, 0, 'm', F0); b.box(.42, .34, .36, -.12, .3, 0, 0x9c3b2c, { bevel: .03 }); b.cyl(.13, .2, .23, .3, 0, 'm', { rx: HP, seg: 8 }); for (const s of [-1, 1]) b.cyl(.13, .07, -.1, .13, s * .29, 'k', { rx: HP, seg: 10 }); });
  b.tube([[-.5, .58, -.55], [-.95, .5, .1], [-1.05, .2, .62]], .045, 'k', { seg: 5 }); b.tube([[-.75, .3, .95], [-.3, .05, 1.15], [.35, .05, .95], [.75, .05, 1.25], [.4, .05, 1.45], [.1, .05, 1.25]], .045, 'k', { seg: 5, n: 22 });
  b.at(1.35, 0, 1.0, 0, () => { b.cyl(.13, .55, 0, .4, 0, 0xb8322a, { seg: 9 }); b.sph(.13, 0, .67, 0, 0xb8322a, { seg: 8, half: 1 }); for (const s of [-1, 1]) b.cyl(.13, .05, s * .17, .13, -.05, 'k', { rz: HP, seg: 8 }); });
}
/* cargo waiting for the next lift, tied down under a net, with drums and old tyres */
function stores(b) {
  b.at(-.62, 0, -.55, .06, () => pallet(b, 0x6b6a4d, .72)); b.at(.6, 0, -.6, -.05, () => pallet(b, 0x7c7658, .55)); b.at(.55, .68, -.6, .1, () => b.box(.8, .36, .5, 0, .18, 0, 0x4f5a3c, { bevel: .03 })); b.at(0, 0, .55, .3, () => pallet(b, 0x5d6048, .5));
  drum(b, 1.35, .15, 0x4a5a3c); drum(b, 1.5, .82, 0x6a5a3a); b.at(-1.35, 0, .55, 0, () => tires(b, 3, .3));
  for (const s of [-1, 1]) b.ext([[-.16, 0], [.16, 0], [.05, .19], [-.05, .19]], .42, s * .3 - .2, 0, 1.45, 0xc79a3c, { bevel: .012 });
}
function windsock(b, h) {
  b.box(.42, .12, .42, 0, .06, 0, 0x8b887d, F0); b.cyl(.05, h, 0, h / 2, 0, SOCK2, { seg: 7, rt: .7 }); for (let k = 1; k < 4; k += 2) b.cyl(.052, h * .16, 0, h * (.3 + k * .16), 0, SOCK, { seg: 7 }); b.cyl(.09, .08, 0, h + .04, 0, FLASH[0], { seg: 7 });
}
/* corner k, pushed out d from the middle and looking back at it */
const corner = (b, k, d, fn) => { const a = PI / 4 + k * HP; b.at(Math.sin(a) * d, 0, Math.cos(a) * d, a + PI, fn); };

export function landpad(b) {
  /* rolled earth under it all; the client lets its edge run out into the ground */
  b.box(15.6, 2.13, 15.6, 0, -1.035, 0, DUST, { bevel: 0, rough: 1 });
  const worn = new Lay(); for (const p of [...tracks(-.2, 5.9, -.28, -.06, 2.2, 1.7), ...tracks(5.8, .2, 1.6, .04, 1.9, 1.6)].flatMap(t => strip(t, .34))) worn.put(LANE, p, .05); worn.into(b, { rough: 1 }); drifts(b);
  b.part('mat', [0, UP, 0]); matting(b); for (const [x, z] of edge()) { b.cyl(.13, .05, x, .035, z, 'm', { seg: 8 }); b.cyl(.075, .1, x, .1, z, 'd', { seg: 7 }); }
  edge().forEach(([x, z], i) => { b.part('run' + i % 4, [0, UP, 0]); b.sph(.085, x, .15, z, GREEN, { seg: 7, half: 1 }); });
  b.part('body');
  corner(b, 2, 9.1, () => { hut(b); berm(b); wing(b, 1); }); corner(b, 1, 9.15, () => { flood(b, 4.9); berm(b, 3, .72); b.at(1.15, 0, -.35, HP, () => gensetS(b, SHELT)); b.tube([[.8, .1, -.3], [.4, .03, .1], [.12, .1, .1], [.1, .5, .06]], .03, 'k', { seg: 4 }); });
  corner(b, 3, 8.7, () => fuel(b)); corner(b, 0, 8.9, () => { stores(b); berm(b, 3, .72); });
  { const a = PI / 4 + 2 * HP, u = [Math.cos(a), -Math.sin(a)], [x, z] = [Math.sin(a) * 9.2 + u[0] * 2.1, Math.cos(a) * 9.2 + u[1] * 2.1], h = 5.6; b.box(.4, .16, .4, x, .08, z, 0x8b887d, F0); b.cyl(.055, h, x, h / 2, z, 's', { seg: 7, rt: .7 }); b.sph(.1, x, h + .05, z, 's', { seg: 6 });
    b.part('flag', [x, h, z]); cloth(b, 'usa', x, h - .04, z, 2.3, HP); pennant(b, x, h - 1.38, z, 1.5, HP); b.part('body'); }
  { const [x, z] = [7.7, 4.3], h = 3.5; b.at(x, 0, z, 0, () => windsock(b, h)); b.part('sock', [x, h - .12, z]); b.lathe([[.27, .06], [.25, .4], [.215, .75], [.18, 1.1], [.15, 1.42]].map(q => q), x, h - .12, z, SOCK, { seg: 10 }); for (const t of [.4, 1.1]) b.cyl(.262 - t * .055, .34, x, h - .12, z + t + .16, SOCK2, { rx: HP, seg: 10, rt: 1.13 }); b.torus(.27, .015, x, h - .12, z + .06, 'm', { seg: 10 }); b.part('body'); }
  b.part('crew', [0, UP, 0]); deckhand(b, -5.55, .03, -4.45, 0x5c6650, 0xe0a030, { scale: .62, ry: .8 }); deckhand(b, 5.2, .03, -5.5, 0x6b6a4d, 0x4a5038, { scale: .62, ry: -.6 }); b.part('body');
  corner(b, 2, 9.1, () => { b.part('beacon', [0, UP, 0]); b.cyl(.08, .16, .75, 1.86, .4, FLASH, { seg: 8 }); b.part('body'); });
  b.meta.h = 3;
}
