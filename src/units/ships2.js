/* Submarines, missile boats and the drone boat: second-generation models, drawn in place of the
   ones of the same name in naval.js. Same frame: +z is the bow, y = 0 the waterline. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { hull, house, plan, panes, digits, ensign, array, vls, rail, rails, yard, radar, gun, ciws, crew, rafts, boat, NAVY, BOAT } from './naval.js';

const METAL = 'm', TEAMC = 't', BLACK = 'k', GLASS = 'g';
const WHITE = [0xe8e6df, 0, 0, .05, 0, .55], LINE = [0xe8e4d6, 0, 0, 0, 0, .6], YEL = [0xe0b22e, 0, 0, 0, 0, .55], RED = [0xb8321f, 0, 0, 0, 0, .55], ORANGE = [0xe0642a, 0, 0, 0, 0, .6];
const lerp = (a, b, t) => a + (b - a) * t;
const rnd = seed => () => (seed = (seed * 16807) % 2147483647) / 2147483647;

/* ------------------------------------------------------------- submarines */
/* teardrop plan outline: chord c along z (blunt end forward), half thickness t */
const foil = (c, t, z = 0, n = 9) => {
  const R = []; for (let i = 0; i <= n; i++) { const u = (1 - Math.cos(PI * i / n)) / 2; R.push([t * 2.6 * (.98 * Math.sqrt(u) - .44 * u - .62 * u * u + .08 * u ** 3) * 1.02, z + c * (.42 - u)]); }
  return R.concat(R.slice(1, -1).reverse().map(q => [-q[0], q[1]]));
};
/* sail with a fillet at its foot and a rounded brow; ys: [y, chord, half width, z shift] */
const foilX = (c, t, u) => u <= 0 || u >= 1 ? 0 : t * 2.652 * (.98 * Math.sqrt(u) - .44 * u - .62 * u * u + .08 * u ** 3);
/* returns set(z, y, w, h, col): a plate w long and h high laid on both flanks of the sail */
function sail(b, z, ys, col) {
  b.loft(ys.map(([y, c, t, dz = 0]) => ({ at: y, pts: foil(c, t, z + dz) })), 0, 0, 0, col, { axis: 'y', crease: .75 });
  const X = (zz, y) => { let i = 1; while (i < ys.length - 1 && ys[i][0] < y) i++; const [a, q] = [ys[i - 1], ys[i]], k = (y - a[0]) / (q[0] - a[0]), c = lerp(a[1], q[1], k); return foilX(c, lerp(a[2], q[2], k), .42 - (zz - z - lerp(a[3] || 0, q[3] || 0, k)) / c); };
  const set = (zz, y, w, h, cl) => b.sym(s => b.box(.012, h, w, s * (X(zz, y) + .001), y, zz, cl, { ry: s * Math.atan2(X(zz - w / 2, y) - X(zz + w / 2, y), w) * -1, rz: s * Math.atan2(X(zz, y - h / 2) - X(zz, y + h / 2), h) }));
  set.x = X; return set;
}
const fin = (b, z, y0, y1, c0, c1, t, sweep, col, top) => { const at = k => ({ at: lerp(y0, y1, k), pts: foil(lerp(c0, c1, k), t * lerp(1, .68, k), z - sweep * k, 5) }), end = { at: y1, pts: foil(c1 * .8, t * .3, z - sweep, 5) }; b.loft(top ? [at(0), at(.66)] : [at(0), at(.94), end], 0, 0, 0, col, { axis: 'y', crease: .8 }); if (top) b.loft([at(.66), at(.94), end], 0, 0, 0, top, { axis: 'y', crease: .8 }); };
const plane = (b, s, x0, x1, y, z, c0, c1, col) => b.wing({ x: s * x0, y, z: z + c0 / 2, c: c0, t: .14 }, { x: s * x1, y, z: z + c1 / 2 - (c0 - c1) * .3, c: c1, t: .1 }, col);
/* pressure hull; returns the hull's top at z */
function boatHull(b, pr, yc, col, seams, sy = 1) {
  b.lathe(pr.map(q => [q[1], q[0]]), 0, yc, 0, col, { seg: 30, sy, crease: .5 });
  const rad = z => { for (let i = 0; i < pr.length - 1; i++) if (z >= pr[i][0] && z <= pr[i + 1][0]) return lerp(pr[i][1], pr[i + 1][1], (z - pr[i][0]) / (pr[i + 1][0] - pr[i][0])); return 0; };
  /* joints of the anechoic tiles */
  for (const z of seams) b.torus(rad(z) * 1.001, .005, 0, yc, z, [0x0b0c0d, 0, 0, 0, 0, .9], { seg: 26 });
  return z => yc + rad(z);
}
const hatch = (b, x, y, z, r, col = [0x3b4044, 0, 0, .3, 0, .5], ringc = LINE) => { b.cyl(r, .02, x, y + .004, z, col, { seg: 18 }); b.torus(r * 1.18, .008, x, y + .01, z, ringc, { rx: HP, seg: 20 }); b.box(r * .3, .016, r * .9, x, y + .02, z, METAL); };
const cleat = (b, x, y, z) => { b.box(.03, .035, .03, x, y + .015, z, METAL); b.box(.03, .014, .1, x, y + .035, z, METAL); };
/* periscopes, snorkel and photonics masts standing out of the sail: [x, dz, height, radius, head] */
function masts(b, y, z, list) {
  for (const [x, dz, h, r, head] of list) {
    b.cyl(r * 1.35, .05, x, y + .02, z + dz, [0x15171a, 0, 0, .3, 0, .5], { seg: 10 }); b.cyl(r, h, x, y + h / 2, z + dz, [0x7c848a, 0, 0, .5, 0, .38], { seg: 10 });
    if (head === 'eye') { b.sph(r * 1.7, x, y + h, z + dz, [0x23282c, 0, 0, .3, 0, .4], { seg: 12 }); b.box(r * 1.6, r * 1.3, .02, x, y + h, z + dz + r * 1.6, GLASS); }
    if (head === 'dome') b.sph(r * 2, x, y + h, z + dz, WHITE, { seg: 12, sy: 1.25 });
    if (head === 'snort') { b.box(r * 3, r * 2.4, r * 4, x, y + h, z + dz, [0x2a2e31, 0, 0, .3, 0, .55], { bevel: r * .5 }); b.box(r * 2.2, r * 1.2, .012, x, y + h, z + dz - r * 2.02, BLACK); }
    if (head === 'radar') { b.box(r * 9, r * 2, r * 2, x, y + h + r, z + dz, [0x596066, 0, 0, .3, 0, .5], { bevel: r * .4 }); }
  }
}

function virginia(b) {
  const hc = [0x23272b, 0, 0, .22, 0, .46], sc = [0x2b3035, 0, 0, .2, 0, .48], walk = [0x3d4348, 0, 0, .05, 0, .88], L = 9.2, h = L / 2, R = .52, yc = -.27;
  const top = boatHull(b, [[-h, .001], [-h + .06, .1], [-h + .7, .2], [-h + 1.7, .36], [-h + 2.6, .47], [-h + 3.3, R], [h - 1.25, R], [h - .7, .475], [h - .32, .375], [h - .1, .215], [h, .001]], yc, hc, [-1.1, -.2, .7, 2.9, 3.4]);
  b.cyl(.2, .5, 0, yc, -h - .1, [0x16181a, 0, 0, .4, 0, .5], { rx: HP, seg: 20, rt: .86 }); /* pump-jet shroud */
  const zs = 1.55, T = top(zs);
  b.box(.34, .012, 6.0, 0, T - .012, -.3, walk);
  const on = sail(b, zs, [[T - .1, 1.75, .34], [T + .02, 1.414, .22], [T + .1, 1.246, .165], [T + .62, 1.162, .15, -.02], [T + .72, 1.106, .135, -.03], [T + .775, 0.952, .1, -.05]], sc);
  b.loft([{ at: T + .775, pts: foil(0.868, .094, zs - 0.035) }, { at: T + .795, pts: foil(0.826, .086, zs - 0.035) }], 0, 0, 0, TEAMC, { axis: 'y' });
  b.box(.13, .012, .2, 0, T + .8, zs + 0.14, BLACK); crew(b, 0, T + .72, zs + 0.14); /* bridge cockpit */
  masts(b, T + .79, zs, [[-.035, -0.056, .42, .02, 'eye'], [.035, -0.154, .5, .022, 'eye'], [0, -0.294, .3, .032, 'snort']]);
  for (let i = 0; i < 4; i++) on(zs + 0.364 - i * 0.07, T + .56, .07, .05, GLASS);
  b.sym(s => digits(b, 774, s * (on.x(zs + 0.07, T + .32) + .003), T + .32, zs + 0.07, s, .17));
  /* the two big payload tubes ahead of the sail, one of them open on its six Tomahawks */
  hatch(b, 0, T - .004, 3.05, .2);
  b.cyl(.2, .03, 0, T, 2.52 + .04, [0x0e1012, 0, 0, .2, 0, .6], { seg: 22 }); b.torus(.215, .022, 0, T + .015, 2.56, [0x8c9499, 0, 0, .5, 0, .4], { rx: HP, seg: 24 });
  for (let i = 0; i < 6; i++) { const a = i / 6 * PI * 2; b.cyl(.052, .05, Math.cos(a) * .118, T + .012, 2.56 + Math.sin(a) * .118, i % 2 ? RED : WHITE, { seg: 10 }); }
  b.cyl(.2, .035, 0, T + .19, 2.31, sc, { rx: 1.2, seg: 22 }); b.sym(s => b.box(.02, .14, .03, s * .08, T + .07, 2.33, METAL, { rx: -.3 }));
  for (const z of [.35, -.75, -1.9]) hatch(b, 0, T - .004, z, .075, undefined, YEL);
  for (let i = 0; i < 5; i++) b.sym(s => cleat(b, s * .2, T - .02, 2.0 - i * 1.0));
  b.sym(s => b.box(.012, .012, 5.6, s * .175, T, -.4, LINE));
  /* sonar chin, wide-aperture array panels, towed-array fairing, tail */
  b.sym(s => { for (const z of [-1.2, .2, 2.2]) b.box(.03, .22, .7, s * (R - .015), yc + .16, z, sc, { bevel: .012, rz: s * .32 }); });
  b.cyl(.03, 3.0, .27, yc + .455, -1.55, sc, { rx: HP, seg: 8 });
  fin(b, -h + .85, yc + .1, .62, .82, .5, .05, .16, sc, TEAMC); b.sym(s => plane(b, s, .15, .82, yc, -h + .75, .62, .36, sc));
  ensign(b, 0, T + .05, -h + 1.75, .42);
  b.meta.sub = 1;
}

function astute(b) {
  const hc = [0x2a2d30, 0, 0, .15, 0, .58], cas = [0x33373b, 0, 0, .12, 0, .62], walk = [0x474c50, 0, 0, .05, 0, .9], L = 9, h = L / 2, R = .6, yc = -.3;
  boatHull(b, [[-h, .001], [-h + .1, .12], [-h + .9, .3], [-h + 1.8, .48], [-h + 2.5, R], [h - 1.7, R], [h - .95, .57], [h - .45, .47], [h - .15, .3], [h, .001]], yc, hc, []);
  b.cyl(.24, .55, 0, yc, -h - .1, [0x17191b, 0, 0, .4, 0, .5], { rx: HP, seg: 20, rt: .84 });
  /* slab-sided casing along the back, chined like the real boat's */
  const C = [[-3.5, .05, .1], [-3.0, .2, .3], [-2.2, .33, .37], [-1.2, .4, .4], [1.6, .4, .4], [2.5, .37, .37], [3.2, .26, .3], [3.75, .08, .16]];
  b.loft(C.map(([z, w, y]) => ({ at: z, pts: S.mirror([[w * 1.32, y - .34], [w * 1.12, y - .1], [w * .86, y], [w * .3, y + .012]]) })), 0, 0, 0, cas, { crease: .35 });
  const T = .4, zs = 1.35;
  b.box(.3, .012, 4.4, 0, T + .012, -.2, walk); b.sym(s => { b.box(.012, .012, 4.6, s * .3, T + .008, -.1, LINE); for (let i = 0; i < 9; i++) b.box(.03, .035, .16, s * .47, T - .13, 1.6 - i * .42, BLACK, { rz: s * .6 }); });
  const on = sail(b, zs, [[T - .1, 1.9, .36], [T + .03, 1.596, .245], [T + .14, 1.414, .19], [T + .66, 1.231, .17, -.06], [T + .84, 1.14, .15, -.09], [T + .9, 0.958, .11, -.12]], cas);
  b.loft([{ at: T + .9, pts: foil(0.882, .1, zs - 0.091) }, { at: T + .922, pts: foil(0.836, .092, zs - 0.091) }], 0, 0, 0, TEAMC, { axis: 'y' });
  b.box(.14, .012, .22, 0, T + .926, zs + 0.099, BLACK); crew(b, -.03, T + .83, zs + 0.091); crew(b, .04, T + .83, zs + 0.152);
  masts(b, T + .915, zs - 0.091, [[-.04, 0.015, .52, .022, 'eye'], [.04, -0.076, .44, .022, 'eye'], [0, -0.198, .34, .036, 'dome'], [0, -0.334, .24, .034, 'snort']]);
  for (let i = 0; i < 3; i++) on(zs + 0.304 - i * 0.091, T + .7, .09, .055, GLASS);
  /* dry deck shelter on the casing aft of the sail, its door open on the swimmer craft */
  const zd = -1.05, yd = T + .2;
  b.sym(s => { for (const z of [-.55, 0, .5]) b.box(.05, .16, .09, s * .14, T + .06, zd + z, METAL); });
  b.lathe([[.001, -.92], [.1, -.9], [.19, -.78], [.215, -.62], [.215, .72], [.23, .72], [.23, .78]], 0, yd + .04, zd, [0x5f676c, 0, 0, .25, 0, .5], { seg: 22, crease: .5 });
  b.cyl(.2, .012, 0, yd + .04, zd + .775, BLACK, { rx: HP, seg: 20 }); b.cyl(.21, .03, .36, yd + .04, zd + .86, [0x6d757a, 0, 0, .25, 0, .5], { rx: HP, rz: 1.2, seg: 20 });
  b.lathe([[.001, .3], [.07, .24], [.1, .1], [.1, -.4]], 0, yd + .03, zd + .72, [0xc7a23a, 0, 0, .1, 0, .5], { seg: 14 });
  for (const z of [-.5, -.05, .4]) b.torus(.218, .012, 0, yd + .04, zd + z, [0x4a5156, 0, 0, .3, 0, .5], { seg: 22 });
  for (const z of [2.75, -2.35]) hatch(b, 0, T - .02, z, .085, undefined, YEL);
  for (let i = 0; i < 4; i++) b.sym(s => cleat(b, s * .24, T, 2.4 - i * 1.5));
  b.sym(s => plane(b, s, .46, 1.12, .04, h - 1.55, .44, .3, cas));
  fin(b, -h + .85, yc + .1, .66, .86, .5, .055, .2, cas, TEAMC); b.sym(s => plane(b, s, .2, .92, yc, -h + .8, .66, .36, cas));
  ensign(b, 0, T, -2.85, .42);
  b.meta.sub = 1;
}

function kilo(b) {
  const hc = [0x1f2224, 0, 0, .15, 0, .58], cas = [0x34383a, 0, 0, .1, 0, .68], walk = [0x4a4e4e, 0, 0, 0, 0, .92], L = 7.4, h = L / 2, yc = -.4;
  boatHull(b, [[-h, .001], [-h + .08, .1], [-h + .8, .3], [-h + 1.7, .54], [-h + 2.4, .66], [h - 1.9, .68], [h - 1.0, .62], [h - .42, .48], [h - .12, .28], [h, .001]], yc, hc, []);
  /* broad flat casing: a rounded nose, straight sides with a row of flood holes, tapering aft */
  const C = [[-3.4, .05, .12], [-2.7, .22, .24], [-1.7, .37, .29], [-.6, .43, .31], [1.9, .43, .31], [2.7, .38, .29], [3.2, .27, .24], [3.5, .1, .14]];
  b.loft(C.map(([z, w, y]) => ({ at: z, pts: S.mirror([[w * 1.1, y - .36], [w * 1.05, y - .07], [w * .93, y], [w * .3, y + .008]]) })), 0, 0, 0, cas, { crease: .4 });
  b.box(.42, .012, 4.6, 0, .318, .05, walk);
  const T = .31, zs = .15;
  b.sym(s => { for (let i = 0; i < 17; i++) b.box(.012, .045, .11, s * .463, T - .17, 2.0 - i * .24, BLACK); });
  const on = sail(b, zs, [[T - .06, 1.85, .3], [T + .04, 1.717, .25], [T + .5, 1.628, .215, -.02], [T + .58, 1.569, .2, -.03], [T + .62, 1.406, .16, -.05]], hc);
  b.loft([{ at: T + .62, pts: foil(1.332, .15, zs - 0.037) }, { at: T + .64, pts: foil(1.288, .142, zs - 0.037) }], 0, 0, 0, TEAMC, { axis: 'y' });
  for (let i = 0; i < 5; i++) on(zs + 0.607 - i * 0.089, T + .47, .085, .06, GLASS);
  b.box(.16, .012, .26, 0, T + .646, zs + 0.311, BLACK); crew(b, -.04, T + .56, zs + 0.311, 0x2c3440, 0x20242a); crew(b, .05, T + .56, zs + 0.266, 0x2c3440, 0x20242a);
  masts(b, T + .64, zs - 0.037, [[-.05, 0.089, .36, .022, 'eye'], [.05, 0, .5, .022, 'eye'], [0, -0.148, .3, .03, 'radar'], [0, -0.311, .42, .042, 'snort'], [.02, -0.488, .22, .03, 'dome']]);
  b.sym(s => { const x = on.x(zs - 0.074, T + .27); b.cyl(.075, .014, s * x, T + .27, zs - 0.074, WHITE, { rz: HP, seg: 18 }); b.cyl(.052, .018, s * x, T + .27, zs - 0.074, RED, { rz: HP, seg: 18 }); });
  /* red-and-white rescue buoys fore and aft, as on every boat of the class */
  for (const z of [2.45, -1.75]) { b.cyl(.15, .02, 0, T + .008, z, WHITE, { seg: 24 }); b.cyl(.105, .026, 0, T + .01, z, RED, { seg: 24 }); b.cyl(.055, .034, 0, T + .012, z, WHITE, { seg: 18 }); }
  for (const z of [1.55, -1.25]) hatch(b, 0, T + .012, z, .085, undefined, YEL);
  for (let i = 0; i < 4; i++) b.sym(s => cleat(b, s * .33, T, 2.1 - i * 1.15));
  /* torpedo-tube doors on the bow, bow planes, tail with its shaft and six-bladed screw */
  b.sym(s => { for (const [x, y] of [[.16, .05], [.36, .02]]) b.cyl(.06, .02, s * x, yc + .22 + y, h - .44, [0x111314, 0, 0, .2, 0, .5], { rx: HP - .7, ry: s * .5, seg: 14 }); });
  b.sym(s => plane(b, s, .42, .98, .1, h - 1.35, .36, .28, cas));
  fin(b, -h + .75, yc + .1, .56, .72, .46, .05, .16, hc, TEAMC); b.sym(s => plane(b, s, .2, .84, yc, -h + .75, .58, .34, hc));
  ensign(b, 0, T - .08, -2.55, .4);
  b.meta.sub = 1;
}

function sango(b) {
  const grn = [0x56624a, 0, 0, .1, 0, .76], dk = [0x39422f, 0, 0, .1, 0, .82], rs = [0x7a4a2c, 0, 0, .05, 0, .9], walk = [0x6b6a52, 0, 0, 0, 0, .94], L = 6, h = L / 2, yc = -.28;
  boatHull(b, [[-h, .001], [-h + .08, .07], [-h + .7, .22], [-h + 1.5, .4], [-h + 2.1, .47], [h - 1.5, .47], [h - .75, .4], [h - .3, .27], [h, .001]], yc, dk, []);
  const C = [[-2.75, .04, .1], [-2.1, .2, .22], [-1.2, .29, .26], [1.5, .29, .26], [2.2, .2, .27], [2.75, .05, .24]];
  b.loft(C.map(([z, w, y]) => ({ at: z, pts: S.mirror([[w * 1.15, y - .34], [w * 1.08, y - .05], [w, y], [w * .3, y + .006]]) })), 0, 0, 0, grn, { crease: .4 });
  const T = .26, zs = .15;
  b.box(.34, .012, 3.4, 0, T + .008, .1, walk);
  /* blotches of the coastal camouflage, and rust weeping from the flood holes */
  const R = rnd(9), blot = (x, z, r, c) => { const p = []; for (let i = 0; i < 9; i++) { const a = i / 9 * PI * 2, q = r * (.7 + R() * .55); p.push([Math.cos(a) * q * .62, Math.sin(a) * q]); } b.extUp(p, .008, x, T + .008, z, c, { bevel: 0 }); };
  for (const [x, z, r, c] of [[-.15, 1.35, .24, dk], [.17, .95, .2, rs], [.14, -.7, .26, dk], [-.17, -1.05, .2, rs], [-.13, -1.6, .2, dk]]) blot(x, z, r, c);
  b.sym(s => { for (let i = 0; i < 12; i++) { b.box(.01, .05, .09, s * .322, T - .13, 1.35 - i * .24, BLACK); if (i % 3 === 0) b.box(.008, .13, .035, s * .333, T - .21, 1.33 - i * .24, rs); } });
  /* tall narrow conning tower with a wheelhouse window band and an open bridge */
  house(b, plan(.44, 1.12, zs, .16, .14), plan(.36, .96, zs - 0.017, .14, .12), T - .02, T + .5, grn);
  house(b, plan(.36, .62, zs + 0.102, .14, .06), plan(.32, .54, zs + 0.085, .12, .05), T + .5, T + .66, dk);
  panes(b, .2, T + .4, zs + 0.406, 3, -.14, .09); b.sym(s => { for (let i = 0; i < 3; i++) b.box(.012, .08, .11, s * .1875, T + .4, zs + 0.17 - i * .17, GLASS, { rz: s * .077 }); });
  b.box(.28, .02, .46, 0, T + .665, zs + 0.085, TEAMC); b.box(.24, .016, .2, 0, T + .51, zs - 0.306, TEAMC);
  crew(b, .02, T + .5, zs - 0.255, 0x4c5a3a, 0x3a4630);
  masts(b, T + .67, zs, [[-.06, 0.085, .44, .018, 'eye'], [.06, 0, .34, .024, 'snort']]); b.cyl(.008, .7, .12, T + .84, zs - 0.255, METAL, { seg: 4 });
  b.sym(s => digits(b, 28, s * .205, T + .2, zs - 0.017, s, .17));
  /* two torpedoes lashed to cradles on the casing */
  b.sym(s => { b.lathe([[.001, -.8], [.05, -.72], [.058, -.6], [.058, .55], [.045, .68], [.001, .74]], s * .235, T + .075, -1.0, [0x2d4a3a, 0, 0, .3, 0, .45], { seg: 12 }); b.cyl(.0595, .1, s * .235, T + .075, -.52, RED, { rx: HP, seg: 12 }); b.box(.012, .13, .1, s * .235, T + .075, -1.74, METAL); for (const z of [-1.45, -.62]) b.box(.16, .05, .06, s * .235, T + .02, z, rs); });
  rails(b, z => [.27, T], .85, 2.1, { h: .13 }); ensign(b, 0, T, -2.1, .42);
  hatch(b, 0, T + .012, 1.75, .08, undefined, YEL);
  fin(b, -h + .6, yc + .08, .42, .55, .36, .045, .1, dk, TEAMC); b.sym(s => { plane(b, s, .14, .6, yc, -h + .6, .42, .28, dk); plane(b, s, .34, .7, -.02, h - .85, .28, .2, dk); });
  b.meta.sub = 1;
}

/* ------------------------------------------------------------- small craft */
/* one-way attack boat: a low arrow of a hull, warhead hump, contact spikes, camera ball, a satellite panel and a water jet */
function dboat(b) {
  const L = 2.5, fb = .19, B = .66, sea = [0x3d5560, 0, 0, .12, 0, .55], dk = [0x232b30, 0, 0, .15, 0, .62], rust = [0x8a5230, 0, 0, .1, 0, .8];
  const d = hull(b, L, B, fb, .13, sea, { st: [[-.5, .92, .9, .95, .5], [-.3, 1, .97, .97, .85], [0, 1, .92, 1, .95], [.2, .84, .64, 1.06, .85], [.36, .52, .28, 1.14, .55], [.46, .22, .08, 1.2, .25], [.5, .05, .02, 1.23, .1]], deck: dk, edge: [0xc8c2ae, 0, 0, 0, 0, .7], rake: .07 });
  b.sym(s => b.loft([-.48, -.25, 0, .2, .36, .46].map(f => { const [x, y] = d(f * L); return { at: f * L, pts: [[s * x * .98, y * .5], [s * (x + .035), y * .42], [s * x * .98, y * .34]] }; }), 0, 0, 0, dk)); /* spray rail */
  /* warhead under a riveted hump with hazard bands */
  const H = [[-.12, .1, .02], [.02, .2, .13], [.25, .22, .17], [.52, .18, .15], [.75, .1, .08], [.9, .03, .02]];
  b.loft(H.map(([z, w, y]) => ({ at: z, pts: S.mirror([[w, 0], [w * .92, y * .6], [w * .55, y]]) })), 0, fb, 0, ORANGE, { crease: .5 });
  for (const z of [.14, .4, .64]) { const k = H.findIndex(q => q[0] > z), t = (z - H[k - 1][0]) / (H[k][0] - H[k - 1][0]), w = lerp(H[k - 1][1], H[k][1], t) * 1.03, y = lerp(H[k - 1][2], H[k][2], t) * 1.04; b.loft([-.035, .035].map(q => ({ at: z + q, pts: S.mirror([[w, 0], [w * .92, y * .6], [w * .55, y]]) })), 0, fb, 0, BLACK, { crease: .5 }); }
  const yb = d(1.2)[1];
  for (const [x, z] of [[0, 1.2], [.09, 1.02], [-.09, 1.02]]) { b.cyl(.016, .2, x, yb + .02, z + .1, METAL, { rx: HP, seg: 6 }); b.cyl(.03, .07, x, yb + .02, z + .22, RED, { rx: HP, seg: 10, rt: .3 }); }
  /* engine cover, mast with camera ball and aerials, flat satellite panel */
  house(b, plan(.44, .74, -.58, .14, .06), plan(.34, .58, -.6, .1, .05), fb - .01, fb + .15, sea); b.box(.3, .012, .3, 0, fb + .152, -.66, TEAMC);
  b.box(.24, .022, .2, 0, fb + .165, -.44, WHITE, { rx: .12, bevel: .008 }); b.sym(s => { for (let i = 0; i < 4; i++) b.box(.01, .05, .05, s * .2, fb + .08, -.78 + i * .09, BLACK, { rz: s * .3 }); });
  b.tube([[.13, fb, -.22], [.1, fb + .24, -.26], [-.1, fb + .24, -.26], [-.13, fb, -.22]], .014, rust, { n: 12, seg: 6 });
  b.cyl(.012, .1, 0, fb + .28, -.26, METAL, { seg: 6 }); b.sph(.055, 0, fb + .35, -.26, dk, { seg: 14 }); b.cyl(.03, .02, 0, fb + .35, -.205, GLASS, { rx: HP, seg: 12 });
  b.cyl(.005, .5, .09, fb + .48, -.27, METAL, { seg: 4 }); b.cyl(.005, .42, -.09, fb + .44, -.27, METAL, { seg: 4 }); b.box(.1, .06, .004, .09, fb + .62, -.32, TEAMC, { ry: HP });
  b.sym(s => { b.box(.012, .06, .62, s * (B / 2 + .004), fb * .62, -.4, TEAMC); for (const z of [-1.0, -.1]) cleat(b, s * .24, fb, z); });
  b.cyl(.07, .14, 0, .03, -L / 2 - .04, dk, { rx: HP, seg: 14 }); b.cyl(.045, .16, 0, .03, -L / 2 - .05, BLACK, { rx: HP, seg: 12 });
}

/* Type 022 Houbei: wave-piercing catamaran in blue-and-white splinter paint; twin four-round missile houses aft, AK-630 on the bow */
function houbei(b, f) {
  const c1 = [0x7f9db8, 0, 0, .12, 0, .58], c2 = [0xdfe6ea, 0, 0, .08, 0, .56], c3 = [0x27508f, 0, 0, .12, 0, .56], boot = [0x1c1e20, 0, 0, .1, 0, .7], L = 4.8, h = L / 2, fb = .5, X = .62;
  /* demihulls with knife bows, then the bridging deck with its centre keel */
  b.sym(s => {
    const D = [[-h, .27, .24], [-1.2, .29, .27], [.6, .27, .27], [1.5, .2, .24], [2.1, .11, .16], [h + .12, .015, .03]];
    b.loft(D.map(([z, w, k]) => ({ at: z, pts: S.mirror([[w * .15, -k], [w * .8, -k * .6], [w, 0], [w * .94, .16], [w * .9, z > 1.2 ? lerp(fb - .06, .2, (z - 1.2) / 1.35) : fb - .06]]) })), s * X, 0, 0, c1, { crease: .5 });
    b.loft(D.map(([z, w, k]) => ({ at: z, pts: S.mirror([[w * .82, -.07], [w * 1.015, 0], [w * 1.0, .055]]) })), s * X, 0, 0, boot, { crease: .5 });
  });
  const O = [[-h, .9, .9], [-1.2, .93, .93], [.7, .92, .92], [1.35, .74, .84], [1.9, .42, .55], [2.35, .1, .16]];
  b.loft(O.map(([z, w, ww], i) => ({ at: z, pts: S.mirror([[ww * .45, .16 + i * .016], [ww * 1.0, .28 + i * .02], [w, fb + i * .012], [w * .5, fb + .03 + i * .012]]) })), 0, 0, 0, c1, { crease: .35 });
  /* irregular patches of the paint scheme, cut to lie on deck and flanks */
  const R = rnd(31), poly = (r, k) => { const p = [], n = 6 + Math.floor(R() * 3); for (let i = 0; i < n; i++) { const a = i / n * PI * 2 + R() * .3, q = r * (.65 + R() * .6); p.push([Math.cos(a) * q, Math.sin(a) * q * k]); } return p; };
  const deck = (x, z, r, k, c) => b.extUp(poly(r, k), .008, x, fb + .034 + Math.max(0, z + 1.2) * .011, z, c, { bevel: 0 });
  for (const [x, z, r, k, c] of [[-.5, 1.1, .26, 1.5, c3], [.42, 1.3, .24, 1.4, c2], [.02, 1.85, .2, 1.3, c3], [.72, .5, .15, 2.2, c3], [-.74, .3, .14, 2.4, c2], [.74, -.6, .14, 2.6, c2], [-.74, -.9, .14, 2.4, c3], [0, -2.15, .26, .7, c3]]) deck(x, z, r, k, c);
  const side = (s, z, y, r, k, c) => b.extUp(poly(r, k), .008, s * (z > .7 ? lerp(.93, .62, (z - .7) / 1.1) : .945), y, z, c, { bevel: 0, rz: s * -(HP - .06), ry: z > .7 ? s * -.28 : 0 });
  b.sym(s => { for (const [z, y, r, k, c] of [[-1.95, .36, .12, 2.6, c3], [-1.2, .38, .11, 2.8, c2], [-.45, .37, .12, 2.6, c3]]) side(s, z, y, r, k, c); });
  /* low faceted deckhouse: a wide lower tier, the raked bridge, an enclosed mast */
  const y0 = fb + .02;
  house(b, plan(1.2, 1.9, -.1, .5, .1), plan(.92, 1.45, -.16, .36, .08), y0, y0 + .34, c2);
  house(b, plan(.92, 1.2, .0, .34, .1), plan(.64, .84, -.08, .22, .08), y0 + .34, y0 + .62, c1);
  panes(b, .42, y0 + .485, .505, 4, .62, .13); b.sym(s => { for (let i = 0; i < 3; i++) b.box(.012, .12, .19, s * .39, y0 + .485, .2 - i * .24, GLASS, { rz: s * .46 }); });
  b.sym(s => { b.extUp(poly(.2, 1.5), .01, s * .53, y0 + .17, -.3, c3, { bevel: 0, rz: s * -(HP - .39) }); b.extUp(poly(.14, 1.4), .01, s * .39, y0 + .48, -.5, c3, { bevel: 0, rz: s * -(HP - .46) }); });
  b.box(.5, .02, .56, 0, y0 + .625, -.1, TEAMC);
  house(b, plan(.3, .34, -.22, .06, .06), plan(.16, .2, -.26, .04, .04), y0 + .62, y0 + 1.02, c2); radar(b, 0, y0 + 1.02, -.26, .5, c3); yard(b, 0, y0 + .9, -.26, .56, c3);
  b.sph(.075, .2, y0 + .71, .12, WHITE, { seg: 12 }); b.sph(.055, -.2, y0 + .69, .12, WHITE, { seg: 10 });
  /* the two missile houses: four muzzles each behind blow-out doors, one pair open */
  b.sym(s => {
    const x = s * .5, z = -1.62;
    house(b, plan(.62, 1.05, z, .1, .1, x), plan(.54, .95, z, .08, .08, x), y0, y0 + .5, c3);
    b.box(.5, .4, .03, x, y0 + .25, z + .525, [0x18202a, 0, 0, .1, 0, .7], { rx: .06 });
    for (const [i, j] of [[-1, 0], [1, 0], [-1, 1], [1, 1]]) { b.cyl(.085, .05, x + i * .12, y0 + .15 + j * .2, z + .535, [0x9aa6ae, 0, 0, .3, 0, .45], { rx: HP, seg: 16 }); b.cyl(.064, .06, x + i * .12, y0 + .15 + j * .2, z + .537, j ? RED : WHITE, { rx: HP, seg: 14 }); }
    b.box(.54, .03, .2, x, y0 + .54, z + .58, c2, { rx: -.5, bevel: .01 }); b.box(.46, .012, .3, x, y0 + .508, z - .1, c2); b.box(.4, .016, .22, x, y0 + .512, z - .32, TEAMC);
    for (const q of [-.12, .12]) b.cyl(.045, .1, s * X + q, .1, -h - .03, boot, { rx: HP, seg: 12 }); /* water jets */
  });
  b.part('turret', [0, y0 + .02, 1.5]); b.cyl(.17, .1, 0, y0 + .07, 1.5, c1, { seg: 16 }); b.lathe([[.15, 0], [.155, .1], [.12, .2], [.05, .25], [.001, .255]], 0, y0 + .1, 1.5, c2, { axis: 'y', seg: 16 });
  b.part('barrel', [0, y0 + .22, 1.6], 'turret'); b.cyl(.05, .3, 0, y0 + .22, 1.76, METAL, { rx: HP, seg: 12 }); b.cyl(.04, .2, 0, y0 + .22, 1.98, BLACK, { rx: HP, seg: 12 }); b.part('body');
  b.meta.muzzle = [.5, y0 + .35, -1.0];
  b.sym(s => digits(b, 2208, s * .934, .39, .55, s, .16)); rails(b, z => [.9, fb + .02], -h + .05, -1.9 + .7, { h: .1 }); ensign(b, 0, y0, -h + .1, .5); crew(b, 0, y0, -1.35); crew(b, .12, y0, 1.1);
}

/* Nongo: surface-effect missile craft - a broad flat-bowed hull with a skirt between its sidewalls, facets all round,
   four big canisters splayed aft, a gun house forward and a gatling at the stern */
function nongo(b, f) {
  const [p, p2] = NAVY[f], L = 4.8, h = L / 2, fb = .46, lt = [0x76838f, 0, 0, .15, 0, .6], deckc = [0x4a7350, 0, 0, .02, 0, .92], skirt = [0x191b1d, 0, 0, 0, 0, .9];
  const O = [[-h, .62, .7, fb], [-1.4, .64, .72, fb], [.8, .64, .72, fb + .02], [1.6, .58, .66, fb + .08], [2.1, .44, .52, fb + .13], [h, .26, .34, fb + .17]];
  b.loft(O.map(([z, w, k, y]) => ({ at: z, pts: S.mirror([[k * .86, -.16], [k, .06], [k * 1.02, y * .45], [w, y]]) })), 0, 0, 0, p, { crease: .35 });
  b.loft(O.map(([z, w, k]) => ({ at: z * 1.004, pts: S.mirror([[k * .9, -.17], [k * 1.02, .0], [k * 1.02, .08]]) })), 0, 0, 0, skirt, { crease: .5 });
  b.loft(O.map(([z, w, k, y]) => ({ at: z * .985, pts: S.mirror([[w * .97, y - .04], [w * .97, y + .012], [w * .4, y + .014]]) })), 0, 0, 0, deckc, { crease: .6 });
  for (let i = 0; i < 7; i++) b.cyl(.055, .22, -.24 + i * .08, .06, h - .01, skirt, { seg: 8, rx: -.25 }); /* bow skirt fingers */
  const y0 = fb;
  /* two-tier deckhouse, every wall leaning in */
  house(b, plan(1.1, 1.75, .1, .4, .18), plan(.8, 1.35, .04, .28, .13), y0, y0 + .4, lt);
  house(b, plan(.8, .95, .2, .28, .1), plan(.56, .66, .14, .18, .07), y0 + .4, y0 + .7, p);
  panes(b, .38, y0 + .57, .565, 4, .52, .13); b.sym(s => { for (let i = 0; i < 3; i++) b.box(.012, .12, .16, s * .335, y0 + .57, .3 - i * .2, GLASS, { rz: s * .38 }); });
  b.box(.44, .02, .46, 0, y0 + .705, .14, TEAMC); b.sym(s => { b.box(.012, .2, .1, s * .49, y0 + .17, .3, [0x39434d, 0, 0, .1, 0, .7], { rz: s * .35 }); b.box(.012, .06, .8, s * (.645), fb * .74, .1, TEAMC, { rz: s * .3 }); });
  /* lattice-legged mast: search radar, fire-control ball, yard */
  b.sym(s => { b.tube([[s * .16, y0 + .7, .02], [s * .03, y0 + 1.25, -.04]], .018, p2, { n: 2, seg: 6 }); }); b.tube([[0, y0 + .7, -.18], [0, y0 + 1.25, -.05]], .018, p2, { n: 2, seg: 6 });
  for (const y of [.9, 1.08]) b.box(.22 - (y - .7) * .28, .016, .12, 0, y0 + y, -.05, p2); b.box(.18, .03, .18, 0, y0 + 1.26, -.05, p2);
  yard(b, 0, y0 + 1.1, -.05, .62, p2); radar(b, 0, y0 + 1.28, -.05, .54, lt); b.sph(.09, 0, y0 + .8, .36, WHITE, { seg: 14 });
  /* gun house forward */
  gun(b, 0, fb + .08, 1.62, .26, .62, lt);
  /* splayed missile canisters with ribbed bodies and red muzzle covers */
  b.sym(s => { for (let i = 0; i < 2; i++) {
    const x = s * (.2 + i * .24), z = -1.28 - i * .06, y = y0 + .3 + i * .015, o = { rx: HP - .3, ry: s * .16, seg: 18 };
    b.cyl(.115, 1.05, x, y, z, [0x8d9a86, 0, 0, .15, 0, .55], o); for (const t of [-.4, -.12, .16, .4]) b.cyl(.127, .05, x + Math.sin(s * .16) * t * Math.cos(.3), y + Math.sin(.3) * t, z + Math.cos(.3) * t, p2, o);
    const e = .53; b.cyl(.1, .04, x + Math.sin(s * .16) * e * Math.cos(.3), y + Math.sin(.3) * e, z + Math.cos(.3) * e, RED, o);
    b.box(.05, .22, .05, x, y0 + .12, z + .3, p2); b.box(.05, .1, .05, x, y0 + .05, z - .34, p2);
  } });
  b.box(1.05, .04, .09, 0, y0 + .24, -1.02, p2);
  b.cyl(.13, .1, 0, y0 + .06, -2.02, p2, { seg: 14 }); b.lathe([[.115, 0], [.12, .08], [.09, .16], [.001, .2]], 0, y0 + .1, -2.02, lt, { axis: 'y', seg: 14 }); b.cyl(.035, .36, 0, y0 + .19, -2.26, METAL, { rx: HP, seg: 10 });
  b.meta.muzzle = [.3, y0 + .5, -.8];
  b.sym(s => { digits(b, 451, s * .709, .28, 1.0, s, .2, .35); rafts(b, s * .46, y0, -.62, 2); });
  rails(b, z => [.62, fb], -h + .05, -1.75, { h: .1 }); rails(b, z => [lerp(.6, .3, Math.max(0, (z - 1.5) / .9)), fb + .02 + Math.max(0, z - .8) * .1], 1.2, 2.25, { h: .1 });
  crew(b, -.45, y0, -.85); ensign(b, 0, y0, -h + .06, .46);
}

export const SHIPS2 = { virginia, astute, kilo, sango, dboat, houbei, nongo };
