/* Ships, boats and naval yards for the Rust desktop game (rust/data/naval.json).
   Exported by tools/rust-geo-entry.js; the browser game has no navy.
   Model frame: +z is the bow, y = 0 is the waterline (the desktop floats hulls there). */
import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';
import { F } from '../data.js';
import { SKIN, RUB, STEEL } from './common.js';

/* naval paints: [hex, team, camo, metal, emissive, rough] */
const HAZE = [0x8f979e, 0, 0, .25, 0, .58], HAZE2 = [0x7b838a, 0, 0, .25, 0, .6], DECK = [0x45494e, 0, 0, .1, 0, .92];
const BLUE = [0x8c969c, 0, 0, .25, 0, .56], RUSTY = [0x6e4a34, 0, 0, .2, 0, .85], FOUL = [0x7a2f2a, 0, 0, .05, 0, .8];
const WOOD = [0x8a6a44, 0, 0, 0, 0, .9], WOOD2 = [0x5e4630, 0, 0, 0, 0, .92], WHITE = [0xe8e6df, 0, 0, .05, 0, .55], TEAL = [0x2f8a8c, 0, 0, .05, 0, .6];
const BOOT = [0x1c1e20, 0, 0, .1, 0, .7], PANEL = [0x4f5a63, 0, 0, .35, 0, .38], FLIGHT = [0x34383c, 0, 0, 0, 0, .95], RHIB = [0x3a3d40, 0, 0, 0, 0, .8];
const ORANGE = [0xd8662a, 0, 0, 0, 0, .7], LINE = [0xe8e4d6, 0, 0, 0, 0, .6], YEL = [0xd8b43a, 0, 0, 0, 0, .6];
const GLASS = 'g', BLACK = 'k', METAL = 'm', TEAMC = 't';
const RN = [0x8a9096, 0, 0, .25, 0, .58], RN2 = [0x6f767c, 0, 0, .25, 0, .6], VMF = [0x7c858a, 0, 0, .25, 0, .58], VMF2 = [0x5d666c, 0, 0, .25, 0, .6];
const KPN = [0x55606c, 0, 0, .2, 0, .66], KPN2 = [0x434d58, 0, 0, .2, 0, .68];
const NAVY = { coalition: [HAZE, HAZE2], meridian: [BLUE, HAZE2], ashfall: [WHITE, TEAL], uk: [RN, RN2], russia: [VMF, VMF2], korea: [KPN, KPN2] };

/* ------------------------------------------------------------- helpers */
/* Hull lofted stern to bow. stations: [zFrac, deckHalfBeam, waterHalfBeam, deckY, keel] (fractions of L / B / fb / dr).
   o.tumble leans the topsides in (Zumwalt), o.knuckle adds a flare line. Returns a deck-edge sampler. */
const DESTROYER = [[-.5, .82, .74, .98, .55], [-.42, .9, .86, .97, .8], [-.2, 1, .98, .96, 1], [.1, 1, .96, 1, 1], [.26, .92, .76, 1.06, .95], [.36, .74, .5, 1.14, .8], [.43, .5, .26, 1.24, .6], [.48, .22, .08, 1.33, .35], [.5, .02, .01, 1.38, .15]];
const BOAT = [[-.5, .92, .9, 1, .5], [-.3, 1, .98, 1, .8], [0, 1, .96, 1, 1], [.2, .9, .74, 1.05, .95], [.34, .66, .42, 1.14, .75], [.44, .38, .14, 1.24, .45], [.5, .04, .02, 1.3, .12]];
function hull(b, L, B, fb, dr, col, o = {}) {
  const st = o.st || DESTROYER, h = B / 2;
  const sec = (s) => {
    const [, wd, ww, dy, kd] = s, top = fb * dy, k = dr * kd, a = wd * h, w = ww * h;
    const t = o.tumble ? Math.min(w, a) * .86 : a;
    return S.mirror([[w * .12, -k], [w * .62, -k * .82], [w * .92, -k * .4], [w, 0], [o.tumble ? w : (w + t) / 2 + (t - w) * .25, top * .55], [t, top]]);
  };
  const stations = st.map(s => ({ at: s[0] * L, pts: sec(s) }));
  /* raked stem: points near the bow slide aft the lower they sit, so the stem leans forward (o.rake, fraction of L) */
  const rk = (o.rake ?? .045) * L, top = fb * st[st.length - 1][3], z0 = L * .28;
  const warp = (x, y, z) => z > z0 ? [x, y, z - rk * Math.min(1, (z - z0) / (L / 2 - z0)) ** 2 * Math.max(0, (top - y) / (top + dr * .2))] : [x, y, z];
  const lw = (st2, c, opt) => b.loft(st2, 0, 0, 0, c, { warp, ...opt });
  lw(stations, col, { crease: .5 });
  /* boot topping at the waterline and red anti-fouling below it */
  lw(stations.map(s => ({ at: s.at * .998, pts: s.pts.map(q => [q[0] * 1.012 + Math.sign(q[0]) * .004, Math.max(-.02, Math.min(q[1], .07))]) })), BOOT, { crease: .5, open: true });
  lw(stations.map(s => ({ at: s.at * .996, pts: s.pts.map(q => [q[0] * 1.006, Math.min(q[1], -.02)]) })), FOUL, { crease: .5 });
  /* deck slab and a lighter deck-edge line */
  const edge = s => [s.pts[5][0], s.pts[5][1]];
  b.loft(stations.map(s => { const [x, y] = edge(s); return { at: s.at * .99, pts: [[x * .97, y + .02], [-x * .97, y + .02], [-x * .97, y - .05], [x * .97, y - .05]] }; }), 0, 0, 0, o.deck || DECK, { crease: .9 });
  if (!o.noedge) b.sym(sg => b.loft(stations.slice(0, -1).map(s => { const [x, y] = edge(s); return { at: s.at * .99, pts: [[sg * x * .985, y + .045], [sg * x * .94, y + .045], [sg * x * .94, y + .015], [sg * x * .985, y + .015]] }; }), 0, 0, 0, o.edge || HAZE2, { crease: .9 }));
  const deckAt = z => { const f = z / L; for (let i = 0; i < st.length - 1; i++) if (f >= st[i][0] && f <= st[i + 1][0]) { const t = (f - st[i][0]) / (st[i + 1][0] - st[i][0]); return [h * (st[i][1] + (st[i + 1][1] - st[i][1]) * t), fb * (st[i][3] + (st[i + 1][3] - st[i][3]) * t)]; } return [0, fb]; };
  return deckAt;
}
/* tapered block: plan outlines [[x,z]...] at the bottom and top (same point count) */
function house(b, bot, top, y0, y1, col, o = {}) { b.loft([{ at: y0, pts: bot }, { at: y1, pts: top }], o.x || 0, 0, o.z || 0, col, { axis: 'y', crease: .45 }); }
/* plan outline: rectangle w x d centred on z with chamfered front corners (cf) and back corners (cb) */
function plan(w, d, z = 0, cf = 0, cb = 0, x = 0) { const hw = w / 2, hd = d / 2; return [[x + hw, z - hd + cb], [x + hw, z + hd - cf], [x + hw - cf, z + hd], [x - hw + cf, z + hd], [x - hw, z + hd - cf], [x - hw, z - hd + cb], [x - hw + cb, z - hd], [x + hw - cb, z - hd]]; }
const shrink = (p, k, kz = k, zc = 0) => p.map(q => [q[0] * k, zc + (q[1] - zc) * kz]);
/* window band across the front of a block: n panes on a raked face */
function panes(b, w, y, z, n, rake = .35, h = .1, x = 0) { for (let i = 0; i < n; i++) b.box(w / n * .78, h, .02, x - w / 2 + w / n * (i + .5), y, z, GLASS, { rx: rake }); }
/* team stripe near the bow, white hull number, ensign on a staff */
function marks(b, deckAt, z, num) {
  const [x, y] = deckAt(z);
  b.sym(s => { b.box(.02, .07, .5, s * (x + .012), y * .62, z - .55, TEAMC, { ry: -s * .05 }); digits(b, num, s * (x + .014), y * .5, z, s); });
}
/* 7-segment digits painted on the hull side (s = side) */
const SEG = { 0: 'abcdef', 1: 'bc', 2: 'abdeg', 3: 'abcdg', 4: 'bcfg', 5: 'acdfg', 6: 'acdefg', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg' };
function digits(b, num, x, y, z, s, hgt = .2) {
  const w = hgt * .5, t = hgt * .14, dir = s > 0 ? -1 : 1, step = w + t * 2;
  String(num).split('').forEach((ch, i) => {
    const zz = z + dir * (i - (String(num).length - 1) / 2) * step;
    for (const g of SEG[ch] || '') {
      const hy = { a: hgt / 2, d: -hgt / 2, g: 0 }[g];
      if (hy != null) { b.box(.01, t, w + t, x, y + hy, zz, LINE); continue; }
      const [side, vy] = { b: [1, hgt / 4], c: [1, -hgt / 4], e: [-1, -hgt / 4], f: [-1, hgt / 4] }[g];
      b.box(.01, hgt / 2, t, x, y + vy, zz + dir * side * w / 2, LINE);
    }
  });
}
function ensign(b, x, y, z, h = .5) { b.cyl(.012, h, x, y + h / 2, z, METAL, { seg: 4 }); b.box(.015, h * .36, h * .58, x, y + h * .78, z - h * .3, TEAMC); }
/* stealth-shaped gun turret (5-inch / 130 mm / 100 mm / 76 mm) on the 'turret' part with the barrel on 'barrel' */
function gun(b, x, y, z, s, len, col, o = {}) {
  const tp = o.part || 'turret';
  b.part(tp, [x, y, z]);
  b.cyl(s * .8, s * .25, x, y + s * .12, z, col, { seg: 16 });
  house(b, [[s * .75, -s * .7], [s * .75, s * .35], [s * .3, s * .95], [-s * .3, s * .95], [-s * .75, s * .35], [-s * .75, -s * .7]], [[s * .55, -s * .6], [s * .55, s * .2], [s * .2, s * .55], [-s * .2, s * .55], [-s * .55, s * .2], [-s * .55, -s * .6]], y + s * .2, y + s * .85, col, { x, z });
  b.part(o.bpart || 'barrel', [x, y + s * .5, z + s * .6], tp);
  b.lathe([[s * .22, 0], [s * .14, s * .2], [s * .11, len * .8], [s * .13, len * .86], [s * .1, len]], x, y + s * .5, z + s * .5, METAL, { seg: 10 });
  b.meta.muzzle = [x, y + s * .5, z + s * .5 + len]; b.meta.recoil = .1;
  b.part('body');
}
/* Phalanx / HQ-10 style close-in weapon */
function ciws(b, x, y, z, col, ry = 0) {
  b.box(.34, .12, .34, x, y + .06, z, col);
  b.cyl(.13, .34, x, y + .32, z, WHITE, { seg: 14 }); b.sph(.13, x, y + .49, z, WHITE, { half: 1, seg: 14 });
  b.box(.1, .14, .16, x, y + .2, z + Math.cos(ry) * .14, PANEL);
  b.cyl(.035, .38, x + Math.sin(ry) * .26, y + .24, z + Math.cos(ry) * .26, METAL, { rx: HP, ry, seg: 8 });
}
/* vertical launch cells flush with the deck */
function vls(b, w, l, x, y, z, n = 4, m = 2) {
  b.box(w, .03, l, x, y + .015, z, PANEL);
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) b.box(w / m * .82, .012, l / n * .82, x - w / 2 + w / m * (j + .5), y + .034, z - l / 2 + l / n * (i + .5), i % 3 === 1 && j === 0 ? [0x3e474e, 0, 0, .3, 0, .5] : [0x59636b, 0, 0, .3, 0, .45]);
}
/* angled anti-ship missile canisters: n per side */
function canisters(b, x, y, z, n, len, r, col, ang = .3) { b.sym(s => { for (let i = 0; i < n; i++) b.cyl(r, len, x * s + s * i * r * 2.1, y + r + .08, z, col, { rx: HP - ang, seg: 8 }); }); b.sym(s => b.box(r * 2.4 * n, .1, .08, x * s + s * (n - 1) * r * 1.05, y + .05, z - len * .3, col)); }
/* tapered lattice / pole mast with yardarms */
function mast(b, x, y, z, h, col, o = {}) {
  if (o.tripod) { b.cyl(.05, h * .7, x, y + h * .35, z - .25, col, { seg: 6, rx: .3 }); b.sym(s => b.cyl(.04, h * .72, x + s * .22, y + h * .34, z + .1, col, { seg: 6, rz: s * .25 })); }
  b.cyl(.045, h, x, y + h / 2, z, col, { seg: 6, rt: .55 });
  b.box(.8, .035, .04, x, y + h * .7, z, col); b.box(.5, .03, .03, x, y + h * .86, z, col);
  for (const s of [-1, 1]) { b.cyl(.012, .22, x + s * .36, y + h * .7 + .11, z, METAL, { seg: 4 }); b.sph(.03, x + s * .22, y + h * .86 - .03, z, WHITE, { seg: 8 }); }
  b.sph(.07, x, y + h + .02, z, WHITE, { seg: 10 });
}
function radar(b, x, y, z, w, col) {
  b.part('radar', [x, y, z]);
  b.cyl(.03, .1, x, y + .05, z, METAL, { seg: 6 }); b.box(w, .1, .05, x, y + .14, z, col); b.box(w * .92, .03, .1, x, y + .1, z + .03, col);
  b.part('body');
}
/* phased-array face on a raked wall: octagon-ish panel */
function array(b, x, y, z, s, ry, rx = -.28) { b.box(s, s, .03, x, y, z, PANEL, { ry, rx, bevel: s * .18 }); b.box(s * .6, s * .6, .02, x + Math.sin(ry) * .012, y, z + Math.cos(ry) * .012, [0x3f4952, 0, 0, .4, 0, .35], { ry, rx }); }
/* rigid inflatable boat on davits, and life-raft canisters */
function boat(b, x, y, z, s = 1) { b.rbox(.32 * s, .12 * s, .8 * s, x, y + .1, z, RHIB, { r: .05 * s }); b.box(.22 * s, .06 * s, .55 * s, x, y + .17 * s, z - .05, [0x9a9488, 0, 0, 0, 0, .8]); b.cyl(.012, .3, x, y + .2, z + .32 * s, METAL, { seg: 4 }); }
function rafts(b, x, y, z, n) { b.box(.04, .02, n * .2, x, y + .01, z + (n - 1) * .1, METAL); for (let i = 0; i < n; i++) b.cyl(.055, .14, x, y + .07, z + i * .2, [0xd6d4cc, 0, 0, .05, 0, .6], { rx: HP, seg: 10 }); }
/* helicopter deck markings */
function helodeck(b, y, z, w, l) { b.box(w, .012, l, 0, y + .006, z, FLIGHT); b.box(.03, .006, l * .9, 0, y + .016, z, LINE); b.torus(Math.min(w, l) * .3, .012, 0, y + .018, z, YEL, { rx: HP, seg: 24 }); b.box(w * .6, .006, .03, 0, y + .016, z + l * .25, LINE); }
function crew(b, x, y, z, col = [0x55606a, 0, 0, 0, 0, .9], hat = [0x2a3440, 0, 0, 0, 0, .9]) { b.rbox(.13, .2, .09, x, y + .2, z, col, { r: .03 }); b.box(.1, .12, .08, x, y + .05, z, [0x2a2c30, 0, 0, 0, 0, .9]); b.sph(.045, x, y + .34, z, SKIN, { seg: 8 }); b.sph(.05, x, y + .36, z, hat, { half: 1, seg: 8 }); }

/* deckhouse block: plan w x d centred at z (chamfers cf front, cb back), y0 up h, the top inset by k (fraction) on each side */
function block(b, w, d, z, y0, h, col, o = {}) {
  const k = o.k ?? .06, cf = o.cf || 0, cb = o.cb || 0, x = o.x || 0;
  house(b, plan(w, d, z, cf, cb, x), plan(w * (1 - k), d - w * k * (o.kd ?? 1), z + (o.lean || 0), cf * (1 - k), cb * (1 - k), x), y0, y0 + h, col);
  return y0 + h;
}
/* guard rail along both deck edges from z0 to z1: a top rail on stanchions */
const RAIL = [0xaeb3b6, 0, 0, .35, 0, .5];
function rails(b, dk, z0, z1, o = {}) {
  const h = o.h || .1, n = Math.max(2, Math.round((z1 - z0) / (o.step || .34))), c = o.col || RAIL, r = .007, sides = o.side ? [o.side] : [1, -1];
  for (const s of sides) {
    const st = [];
    for (let i = 0; i <= n; i++) {
      const z = z0 + (z1 - z0) * i / n, [x0, y] = dk(z), x = s * (x0 - .018);
      st.push({ at: z, pts: [[x + r, y + h - r], [x + r, y + h + r], [x - r, y + h + r], [x - r, y + h - r]] });
      b.box(.009, h, .009, x, y + h / 2, z, c);
    }
    b.loft(st, 0, 0, 0, c, { crease: .9 });
  }
}
/* straight rail between two plan points at height y (for superstructure decks and bridge wings) */
function rail(b, x0, z0, x1, z1, y, h = .09, c = RAIL) {
  const L = Math.hypot(x1 - x0, z1 - z0), n = Math.max(1, Math.round(L / .3)), ry = Math.atan2(x1 - x0, z1 - z0);
  b.box(.014, .014, L, (x0 + x1) / 2, y + h, (z0 + z1) / 2, c, { ry });
  for (let i = 0; i <= n; i++) b.box(.009, h, .009, x0 + (x1 - x0) * i / n, y + h / 2, z0 + (z1 - z0) * i / n, c);
}
/* stockless anchor in its hawse pocket near the bow */
function anchors(b, dk, z, k = 1) {
  const [x, y] = dk(z);
  b.sym(s => { b.box(.03, .2 * k, .2 * k, s * (x * .96 + .004), y * .72, z, BOOT, { ry: s * .2 }); b.box(.03, .13 * k, .05 * k, s * (x * .97 + .012), y * .7, z, [0x2a2c2e, 0, 0, .6, 0, .5], { ry: s * .2 }); b.box(.034, .05 * k, .14 * k, s * (x * .97 + .014), y * .62, z, [0x2a2c2e, 0, 0, .6, 0, .5], { ry: s * .2 }); });
}
/* raked funnel: plan w x d, black cap and exhaust pipes */
function funnel(b, x, y, z, w, d, h, col, o = {}) {
  const rk = o.rake ?? .12, cap = o.cap ?? BOOT;
  house(b, plan(w, d, z, d * .2, d * .1, x), plan(w * .86, d * .82, z - rk * h, d * .16, d * .08, x), y, y + h, col);
  b.box(w * .82, .03, d * .76, x, y + h + .01, z - rk * h, cap);
  for (const q of o.pipes || [-.2, .2]) b.cyl(w * .14, .1, x + q * w, y + h + .04, z - rk * h - d * .1, [0x262626, 0, 0, .4, 0, .6], { seg: 8 });
}
/* lattice tower (4 legs and X bracing) from y0 to y1, base half-size a, top half-size t */
function lattice(b, x, y0, z, a, t, h, col, o = {}) {
  const n = o.n || 4, legs = [[1, 1], [1, -1], [-1, -1], [-1, 1]], at = q => a + (t - a) * q, r = o.r || .02;
  for (const [sx, sz] of legs) b.tube([[x + sx * a, y0, z + sz * a], [x + sx * t, y0 + h, z + sz * t]], r, col, { n: 2, seg: 5 });
  for (let i = 0; i < n; i++) {
    const q0 = i / n, q1 = (i + 1) / n, y = y0 + h * q0, yy = y0 + h * q1, w0 = at(q0), w1 = at(q1);
    for (let e = 0; e < 4; e++) { const [ax, az] = legs[e], [bx, bz] = legs[(e + 1) % 4]; b.tube([[x + ax * w0, y, z + az * w0], [x + bx * w1, yy, z + bz * w1]], r * .6, col, { n: 2, seg: 4 }); b.tube([[x + bx * w0, y, z + bz * w0], [x + ax * w1, yy, z + az * w1]], r * .6, col, { n: 2, seg: 4 }); }
    b.box(w1 * 2 + .04, .02, w1 * 2 + .04, x, yy, z, col);
  }
}
/* yardarm with whip antennas and lamps */
function yard(b, x, y, z, w, col) {
  b.box(w, .03, .05, x, y, z, col); b.box(w * .1, .05, .08, x, y - .02, z, col);
  b.sym(s => { b.cyl(.006, .2, x + s * w * .46, y + .1, z, METAL, { seg: 3 }); b.box(.04, .03, .04, x + s * w * .32, y - .03, z, col); });
}
/* torpedo-shaped submarine hull: length L, radius R, centre depth yc; returns nothing */
function subHull(b, L, R, yc, col, o = {}) {
  const nose = o.nose ?? .12, tail = o.tail ?? .32, h = L / 2;
  const pr = [[.001, -h], [R * .12, -h + L * .02], [R * .45, -h + L * tail * .35], [R * .82, -h + L * tail * .75], [R, -h + L * tail], [R, h - L * nose], [R * .9, h - L * nose * .55], [R * .65, h - L * nose * .22], [R * .3, h - L * .012], [.001, h]];
  b.lathe(pr, 0, yc, 0, col, { seg: 26, sy: o.sy });
}

/* ----------------------------------------------------------------- ships */
const SHIPS = {
  /* Mark VI patrol boat: long deep-V hull with a fine raked bow, a faceted deckhouse well forward with a band of windows,
     sensor mast on the pilothouse, Mk 38 25 mm on the foredeck, .50 cal mounts and a low equipment house on the aft deck */
  mkvi(b, f) {
    const [p, p2] = NAVY[f], L = 4.6, B = .98, fb = .34, y0 = fb;
    const dk = hull(b, L, B, fb, .26, p, { st: [[-.5, .94, .9, .92, .5], [-.3, 1, .97, .94, .85], [0, 1, .95, 1, 1], [.2, .92, .74, 1.06, .95], [.34, .7, .42, 1.15, .75], [.44, .42, .14, 1.24, .45], [.5, .05, .02, 1.3, .12]], edge: p2, rake: .05 });
    house(b, plan(.86, 1.9, .1, .38, .06), plan(.7, 1.55, .0, .2, .04), y0, y0 + .42, p);
    house(b, plan(.64, .86, .32, .2, .05), plan(.52, .64, .24, .12, .04), y0 + .42, y0 + .58, p);
    panes(b, .5, y0 + .27, .9, 4, .75, .12); panes(b, .38, y0 + .5, .67, 3, .7, .08);
    b.sym(s => { for (let i = 0; i < 4; i++) b.box(.02, .1, .2, s * .405, y0 + .27, .62 - i * .3, GLASS, { rz: s * -.18 }); });
    b.cyl(.03, .5, 0, y0 + .82, .18, p2, { seg: 6 }); b.box(.36, .025, .03, 0, y0 + .86, .18, p2); radar(b, 0, y0 + .95, .18, .36, p2);
    b.sph(.09, 0, y0 + 1.15, .18, WHITE, { seg: 10 }); b.sph(.07, .2, y0 + .64, -.05, WHITE, { seg: 8 }); b.cyl(.01, .35, -.14, y0 + .9, .05, METAL, { seg: 4 });
    b.box(.56, .2, .5, 0, y0 + .1, -1.35, p2, { bevel: .03 });
    b.sym(s => { b.cyl(.03, .22, s * .36, y0 + .11, -.95, METAL, { seg: 6 }); b.box(.05, .06, .32, s * .36, y0 + .26, -.87, BLACK); b.box(.14, .1, .012, s * .36, y0 + .3, -.98, p2); });
    b.box(.06, .3, .06, -.36, y0 + .15, -2.05, p2); b.box(.06, .03, .4, -.36, y0 + .3, -1.9, p2);
    gun(b, 0, dk(1.45)[1], 1.45, .2, .7, p2);
    rails(b, dk, -2.2, -.85, { h: .09 }); rails(b, dk, 1.15, 2.0, { h: .08 });
    marks(b, dk, 1.2, 6); ensign(b, 0, y0 + .58, -.05, .4);
  },
  /* Arleigh Burke Flight IIA (DDG-51): high flared bow, Mk 45 5-inch, 32 cells forward, the tall bridge block with four SPY-1D
     faces on its chamfered corners, a raked tripod mast with SPS-67 and yardarms, two boxy funnels, boats amidships,
     64 cells aft, twin hangars and the flight deck on the low quarterdeck */
  burke(b, f) {
    const [p, p2] = NAVY[f], L = 10.6, B = 1.42, fb = .6;
    const dk = hull(b, L, B, fb, .52, p, { edge: p2, st: [[-.5, .86, .82, .9, .45], [-.42, .94, .9, .9, .8], [-.2, 1, .98, .93, 1], [.05, 1, .97, .98, 1], [.2, .95, .82, 1.06, .96], [.32, .8, .55, 1.16, .82], [.41, .58, .27, 1.27, .6], [.46, .36, .1, 1.35, .38], [.5, .05, .01, 1.42, .14]] });
    const y0 = fb - .01, P = p, D = p2;
    /* foredeck: breakwater, gun, forward cells */
    b.box(1.1, .1, .05, 0, dk(3.35)[1] + .05, 3.62, P, { ry: 0 }); b.sym(s => b.box(.4, .1, .05, s * .62, dk(3.5)[1] + .05, 3.45, P, { ry: s * .6 }));
    gun(b, 0, dk(4.05)[1], 4.05, .3, 1.15, P);
    vls(b, .62, .9, 0, dk(3.05)[1] - .005, 3.05, 4, 4);
    anchors(b, dk, 4.35); rails(b, dk, 3.7, 5.0); b.cyl(.012, .45, 0, dk(5.1)[1] + .22, 5.1, METAL, { seg: 4 });
    /* 01 level: the long deckhouse from the bridge to the hangar */
    block(b, 1.24, 4.4, -.05, y0, .41, P, { cf: .3, cb: .1, k: .02 });
    /* forward block: SPY faces on the chamfers, bridge, wings, directors */
    const zf = 1.32, y1 = y0 + .41;
    const y2 = block(b, 1.14, 1.8, zf, y1, .55, P, { cf: .42, cb: .38, k: .05 });
    b.sym(s => { array(b, s * .42, y1 + .3, zf + .74, .4, s * .785, -.1); array(b, s * .42, y1 + .3, zf - .74, .4, s * 2.356, -.1); });
    const y3 = block(b, .98, 1.05, zf + .2, y2, .29, P, { cf: .18, cb: .05, k: .03 });
    panes(b, .66, y2 + .15, zf + .715, 8, .3, .08); b.sym(s => { b.box(.18, .02, .34, s * .6, y2 + .1, zf + .52, P); rail(b, s * .5, zf + .7, s * .69, zf + .52, y2 + .11, .06); });
    block(b, .56, .62, zf, y3, .19, P, { k: .05 }); b.box(.5, .02, .55, 0, y3 + .17, zf, D);
    b.cyl(.06, .08, 0, y3 + .2, zf + .2, D, { seg: 8 }); b.cyl(.12, .04, 0, y3 + .29, zf + .24, WHITE, { rx: -1.2, seg: 14 });
    /* tripod mast raked aft: SPS-67 platform, two yardarms, top pole */
    const mz = zf - .3, my = y3 + .16, mh = 2.0, rk = .14;
    b.tube([[0, my, mz], [0, my + mh, mz - rk * mh]], .055, D, { n: 2, seg: 6 });
    b.sym(s => b.tube([[s * .26, my, mz - .25], [0, my + mh * .62, mz - rk * mh * .62]], .035, D, { n: 2, seg: 5 }));
    b.box(.3, .03, .3, 0, my + .55, mz - .1, D); b.box(.38, .05, .05, 0, my + .66, mz - .03, D); b.part('radar', [0, my + .72, mz]); b.box(.42, .06, .025, 0, my + .74, mz + .02, D); b.part('body');
    yard(b, 0, my + 1.0, mz - .14, 1.2, D); yard(b, 0, my + 1.4, mz - .2, .8, D); b.box(.36, .03, .3, 0, my + 1.0, mz - .1, D);
    b.box(.18, .14, .16, 0, my + 1.62, mz - .23, D); b.sph(.08, 0, my + 1.78, mz - .25, WHITE, { seg: 10 });
    b.cyl(.012, .5, 0, my + mh + .2, mz - rk * mh, METAL, { seg: 4 }); ensign(b, 0, my + .9, mz - .2, .4);
    /* funnels with the boats and life rafts between them */
    funnel(b, 0, y1, .3, .56, .55, .52, P, { rake: .1 }); funnel(b, 0, y1, -.95, .56, .55, .52, P, { rake: .1 });
    b.box(.7, .26, .6, 0, y1 + .13, -.33, P);
    b.sym(s => { boat(b, s * .5, y1 - .05, -.35, 1.05); b.box(.03, .3, .03, s * .62, y1 + .2, -.05, D); b.box(.03, .3, .03, s * .62, y1 + .2, -.65, D); rafts(b, s * .52, y1, -1.55, 3); });
    /* aft block with the after director and CIWS, then the after cells */
    const y4 = block(b, .9, .8, -1.6, y1, .26, P, { cf: .1, cb: .1 });
    b.cyl(.06, .08, 0, y4 + .04, -1.6, D, { seg: 8 }); b.cyl(.12, .04, 0, y4 + .13, -1.64, WHITE, { rx: 1.2, seg: 14 });
    ciws(b, 0, y4, -1.85, P, PI);
    vls(b, .72, 1.05, 0, dk(-2.55)[1] - .005, -2.55, 8, 4);
    /* hangars, quarterdeck, flight deck with net and markings */
    block(b, 1.3, .9, -3.45, y0 - .02, .54, P, { k: .01, kd: 0 });
    b.sym(s => { b.box(.46, .38, .02, s * .3, y0 + .2, -3.905, D); for (let i = 0; i < 6; i++) b.box(.44, .008, .015, s * .3, y0 + .04 + i * .065, -3.91, P); });
    b.box(1.32, .03, .92, 0, y0 + .52, -3.45, D); rail(b, -.6, -3.0, .6, -3.0, y0 + .52, .06);
    helodeck(b, fb * .93, -4.6, 1.2, 1.1); rails(b, dk, -5.25, -3.95, { h: .06 });
    marks(b, dk, 3.3, 87); ensign(b, 0, fb * .92, -5.25, .45);
  },
  /* Zumwalt: tumblehome hull, wave-piercing bow, one great faceted deckhouse, two AGS turrets forward, flight deck aft */
  zumwalt(b, f) {
    const [, p2] = NAVY[f], dark = [0x7f878d, 0, 0, .3, 0, .55], dark2 = [0x6c747a, 0, 0, .3, 0, .55], L = 11.5, B = 1.75, fb = .44;
    const dk = hull(b, L, B, fb, .55, dark, { tumble: 1, st: [[-.5, .9, .86, 1, .55], [-.3, 1, .98, 1, .85], [0, 1, 1, 1, 1], [.2, .9, .92, 1, .95], [.34, .66, .72, .98, .8], [.44, .36, .42, .95, .55], [.5, .02, .03, .92, .2]], edge: dark2, rake: -.05 });
    house(b, plan(1.34, 3.6, -.6, .5, .05), plan(.86, 2.8, -.75, .3, .05), fb, fb + 1.25, dark);
    house(b, plan(.86, 2.8, -.75, .3, .05), plan(.58, 1.9, -.85, .2, .05), fb + 1.25, fb + 1.85, dark);
    panes(b, .5, fb + 1.5, .38, 5, .55, .09);
    b.sym(s => { array(b, s * .44, fb + 1.35, .3, .34, s * .62, -.4); array(b, s * .48, fb + 1.25, -1.8, .34, s * 2.4, -.4); });
    vls(b, .5, .5, 0, dk(2.0)[1], 2.0, 4, 3); b.sym(s => vls(b, .22, 1.6, s * .64, fb, -1.0, 6, 1));
    for (const [z, n] of [[3.45, ''], [2.55, '2']]) {
      b.part('turret' + n, [0, fb, z]);
      house(b, plan(.62, .7, z, .25, .05), plan(.42, .55, z - .04, .18, .04), fb, fb + .3, dark2);
      b.part(n ? 'barrel2' : 'barrel', [0, fb + .18, z + .3], 'turret' + n);
      b.lathe([[.06, 0], [.05, .9], [.06, .95], [.045, 1.3]], 0, fb + .18, z + .25, METAL, { seg: 8 });
    }
    b.meta.muzzle = [0, fb + .18, 4.8]; b.meta.recoil = .1; b.part('body');
    helodeck(b, fb, -4.4, 1.5, 1.6); marks(b, dk, 3.0, 1000); ensign(b, 0, fb + 1.85, -1.55, .5);
  },
  /* Virginia attack submarine: a long black back awash, the sail well forward with its leading-edge fillet, the upper rudder aft */
  virginia(b, f) {
    const L = 9.2, R = .5, dark = [0x1e2124, 0, 0, .25, 0, .42], dk2 = [0x2a2e32, 0, 0, .2, 0, .5];
    subHull(b, L, R, -.32, dark, { nose: .1, tail: .34 });
    const zs = L / 2 - 2.6;
    house(b, [[.15, -.7], [.15, .4], [.1, .62], [0, .7], [-.1, .62], [-.15, .4], [-.15, -.7]], [[.12, -.62], [.12, .36], [.08, .54], [0, .6], [-.08, .54], [-.12, .36], [-.12, -.62]], .05, .95, dark, { z: zs });
    b.loft([{ at: zs + .55, pts: S.mirror([[.15, .05], [.15, .3]]) }, { at: zs + 1.1, pts: S.mirror([[.08, .05], [.02, .12]]) }], 0, 0, 0, dark);
    b.box(.24, .03, 1.3, 0, .955, zs - .05, dk2);
    b.cyl(.022, .55, -.04, 1.2, zs - .1, METAL, { seg: 6 }); b.cyl(.035, .4, .05, 1.12, zs - .35, METAL, { seg: 6 }); b.box(.07, .09, .14, .05, 1.34, zs - .35, BLACK);
    b.box(.16, .04, .5, 0, .97, zs + .1, TEAMC);
    b.box(.025, .55, .55, 0, .02, -L / 2 + .45, dark, { rx: .22 });
    for (let i = 0; i < 8; i++) b.box(.12, .006, .12, 0, .19, zs - 1.2 - i * .2, dk2);
    b.meta.sub = 1;
  },
  /* Astute: fatter hull riding higher, a long sail with a rounded, raked leading edge on a big fillet, hydroplanes on the hull */
  astute(b, f) {
    const L = 9, R = .56, dark = [0x1b1d1f, 0, 0, .2, 0, .5], dk2 = [0x2b2f33, 0, 0, .2, 0, .55];
    subHull(b, L, R, -.33, dark, { nose: .13, tail: .3 });
    const zs = L / 2 - 2.9;
    b.loft([[-.7, .14, .02], [-.5, .15, .82], [.15, .15, .86], [.35, .14, .78], [.5, .1, .55], [.6, .06, .3], [.75, .02, .12]].map(([z, w, h]) => ({ at: zs + z, pts: S.rr(w * 2, h, .05, .1 + h / 2) })), 0, 0, 0, dark, { crease: .6 });
    b.loft([{ at: zs - .9, pts: S.mirror([[.04, .1], [.02, .16]]) }, { at: zs - .6, pts: S.mirror([[.17, .1], [.15, .3]]) }, { at: zs + .8, pts: S.mirror([[.17, .1], [.15, .3]]) }, { at: zs + 1.3, pts: S.mirror([[.04, .1], [.02, .14]]) }], 0, 0, 0, dark);
    b.box(.26, .025, 1.1, 0, .97, zs - .2, dk2); b.box(.16, .04, .5, 0, .99, zs - .1, TEAMC);
    b.cyl(.025, .5, 0, 1.2, zs - .3, METAL, { seg: 6 }); b.cyl(.04, .35, .06, 1.12, zs - .1, METAL, { seg: 6 });
    b.sym(s => b.box(.45, .025, .22, s * .45, .02, L / 2 - 1.6, dark, { rz: s * .05 }));
    b.box(.025, .55, .5, 0, .02, -L / 2 + .45, dark, { rx: .25 });
    b.meta.sub = 1;
  },
  /* Improved Kilo: tear-drop hull under a broad flat casing pierced by flood holes, a long low sail amidships, blunt rounded bow */
  kilo(b, f) {
    const L = 7.4, R = .62, dark = [0x232528, 0, 0, .2, 0, .55], cas = [0x2c2f32, 0, 0, .2, 0, .62], red = [0x6a2e28, 0, 0, .1, 0, .8];
    subHull(b, L, R, -.42, dark, { nose: .22, tail: .3 });
    b.loft([[-.48, .04, .08], [-.38, .2, .16], [-.2, .3, .2], [.25, .3, .2], [.38, .25, .18], [.46, .14, .12], [.5, .02, .04]].map(([t, w, h]) => ({ at: t * L, pts: S.rr(w * 2, h, .06, .1 + h / 2 - .1) })), 0, 0, 0, cas, { crease: .6 });
    b.sym(s => { for (let i = 0; i < 14; i++) b.box(.006, .04, .12, s * .305, .06, -2.4 + i * .36, BLACK); });
    const zs = .2;
    house(b, plan(.36, 1.7, zs, .5, .2), plan(.28, 1.5, zs - .05, .4, .15), .15, .78, dark);
    b.box(.28, .02, 1.45, 0, .79, zs - .1, cas); b.box(.16, .03, .4, 0, .81, zs + .1, TEAMC);
    b.cyl(.025, .45, -.05, 1.0, zs - .3, METAL, { seg: 6 }); b.cyl(.04, .3, .06, .93, zs - .1, METAL, { seg: 6 });
    b.box(.025, .5, .5, 0, .05, -L / 2 + .35, dark, { rx: .28 });
    b.sym(s => b.box(.4, .02, .2, s * .45, -.05, L / 2 - .8, dark));
    b.sym(s => { b.box(.012, .06, .06, s * .3, .12, L / 2 - 1.3, LINE); b.box(.012, .06, .06, s * .3, .12, -1.8, LINE); });
    b.meta.sub = 1;
  },
  /* Sang-O: small coastal boat with a deck casing like a trawler's, a squat box sail with windows, rust-streaked green */
  sango(b, f) {
    const L = 6.0, R = .44, grn = [0x48523e, 0, 0, .15, 0, .75], rs = [0x6e4a34, 0, 0, .1, 0, .85];
    subHull(b, L, R, -.3, grn, { nose: .2, tail: .3 });
    b.loft([[-.48, .03, .08], [-.38, .16, .14], [.3, .2, .16], [.44, .12, .12], [.5, .02, .04]].map(([t, w, h]) => ({ at: t * L, pts: S.rr(w * 2, h, .04, .08 + h / 2 - .08) })), 0, 0, 0, grn, { crease: .6 });
    b.sym(s => b.box(.01, .04, L * .7, s * .21, .05, 0, rs));
    house(b, plan(.32, .8, .4, .12, .05), plan(.28, .7, .38, .1, .04), .14, .62, grn);
    for (let i = 0; i < 3; i++) b.box(.006, .06, .08, .165, .5, .55 - i * .14, GLASS); b.box(.18, .06, .006, 0, .5, .79, GLASS);
    b.box(.3, .02, .72, 0, .63, .38, rs); b.cyl(.02, .4, 0, .84, .3, METAL, { seg: 5 }); b.box(.12, .03, .3, 0, .655, .4, TEAMC);
    b.box(.02, .42, .4, 0, .02, -L / 2 + .3, grn, { rx: .25 });
    b.meta.sub = 1;
  },
  /* Maritime militia trawler: blue hull with rust streaks, high bow, white wheelhouse, gantry and net drum aft, water cannon and a deck gun */
  trawler(b, f) {
    const hullC = [0x37607a, 0, 0, .15, 0, .75], L = 5.4, B = 1.35, fb = .5;
    const dk = hull(b, L, B, fb, .45, hullC, { st: [[-.5, .9, .86, 1.05, .5], [-.3, 1, .98, 1, .8], [0, 1, .96, 1, 1], [.2, .92, .78, 1.1, .95], [.34, .72, .48, 1.25, .75], [.44, .44, .18, 1.42, .45], [.5, .06, .02, 1.55, .12]], deck: [0x6a5a48, 0, 0, 0, 0, .92], edge: WHITE });
    b.sym(s => { for (const z of [-1.6, -.4, .9, 1.7]) b.box(.012, .16, .05, s * (dk(z)[0] + .004), fb * .55, z, [0x7a4426, 0, 0, 0, 0, .9]); });
    house(b, plan(1.0, 1.15, -.35, .12, 0), plan(.9, 1.05, -.38, .1, 0), fb, fb + .55, WHITE);
    house(b, plan(.9, 1.05, -.38, .1, 0), plan(.8, .8, -.32, .14, 0), fb + .55, fb + .9, WHITE);
    panes(b, .74, fb + .76, .08, 5, .25, .14); b.sym(s => { for (let i = 0; i < 3; i++) b.box(.02, .1, .14, s * .44, fb + .76, -.15 - i * .22, GLASS); });
    b.box(.86, .04, .9, 0, fb + .92, -.32, [0xc8c4b8, 0, 0, 0, 0, .7]);
    mast(b, 0, fb + .94, -.45, 1.0, WHITE); radar(b, 0, fb + 1.65, -.45, .4, [0x30302e, 0, 0, .2, 0, .6]);
    b.sym(s => b.cyl(.04, 1.25, s * .5, fb + .62, -1.85, RUSTY, { seg: 6, rz: s * -.08 })); b.box(1.1, .07, .07, 0, fb + 1.23, -1.85, RUSTY);
    b.cyl(.3, .75, 0, fb + .3, -1.5, [0x2e5a36, 0, 0, 0, 0, .95], { rz: HP, seg: 12 }); for (let i = 0; i < 4; i++) b.torus(.31, .02, -.3 + i * .2, fb + .3, -1.5, [0xb8a050, 0, 0, 0, 0, .9], { ry: HP, seg: 12 });
    b.box(.42, .5, .42, 0, fb + .25, -.95, RUSTY); b.cyl(.09, .5, 0, fb + 1.0, -.7, BLACK, { seg: 8 });
    b.cyl(.05, .3, .3, fb + .15, 1.5, METAL, { seg: 6 }); b.cyl(.03, .35, .3, fb + .32, 1.65, METAL, { rx: HP - .4, seg: 6 });
    gun(b, 0, dk(2.0)[1], 1.95, .14, .55, [0x4a5a3a, 0, 0, .2, 0, .7]);
    b.sym(s => { for (const z of [-1.0, -.2, .6]) b.torus(.09, .035, s * (dk(z)[0] + .03), fb * .7, z, [0x1a1a1b, 0, 0, 0, 0, .9], { ry: HP, seg: 10 }); }); anchors(b, dk, 2.2, .7);
    marks(b, dk, 1.3, 31); ensign(b, 0, fb + .92, -.75, .4);
  },
  /* Type 022 Houbei: wave-piercing catamaran in sea-green camouflage, angular superstructure, AK-630 forward, YJ-83 canisters aft */
  houbei(b, f) {
    const c1 = [0x8a9fb2, 0, 0, .15, 0, .6], c2 = [0xd4dbe0, 0, 0, .1, 0, .6], c3 = [0x2c4c84, 0, 0, .15, 0, .6], L = 4.6, fb = .46;
    b.sym(s => {
      b.loft([{ at: -L / 2, pts: S.mirror([[.04, -.28], [.22, -.2], [.26, 0], [.26, fb]]) }, { at: L * .15, pts: S.mirror([[.04, -.32], [.2, -.24], [.24, 0], [.24, fb]]) }, { at: L * .42, pts: S.mirror([[.02, -.18], [.1, -.1], [.12, .05], [.14, fb + .05]]) }, { at: L / 2 + .1, pts: S.mirror([[.005, -.02], [.01, 0], [.01, .1], [.02, fb + .08]]) }], s * .55, 0, 0, c1, { crease: .5 });
      b.loft([{ at: -L / 2, pts: S.mirror([[.04, -.1], [.27, -.06], [.27, .06]]) }, { at: L * .42, pts: S.mirror([[.02, -.06], [.13, -.04], [.13, .06]]) }], s * .55, 0, 0, BOOT, { crease: .5 });
    });
    house(b, [[.82, -2.3], [.82, 1.1], [.3, 2.2], [-.3, 2.2], [-.82, 1.1], [-.82, -2.3]], [[.78, -2.25], [.78, 1.05], [.28, 2.1], [-.28, 2.1], [-.78, 1.05], [-.78, -2.25]], fb - .05, fb + .12, c1);
    b.box(1.58, .02, .9, 0, fb + .13, 1.2, c3); b.box(.7, .021, 1.4, .3, fb + .13, -1.0, c2);
    house(b, plan(1.1, 2.0, -.2, .55, .1), plan(.7, 1.6, -.3, .35, .08), fb + .12, fb + .55, c2);
    house(b, plan(.7, 1.6, -.3, .35, .08), plan(.46, 1.0, -.4, .2, .05), fb + .55, fb + .8, c1);
    b.box(.5, .2, .9, .2, fb + .35, -.6, c3, { bevel: .03 }); panes(b, .5, fb + .68, .38, 4, .7, .08);
    b.part('radar', [0, fb + 1.0, -.45]); b.box(.42, .12, .05, 0, fb + 1.0, -.45, c3); b.part('body'); b.cyl(.04, .25, 0, fb + .85, -.45, METAL, { seg: 6 });
    b.sym(s => { for (const [i, z] of [[0, -1.35], [1, -1.85]]) { b.box(.28, .24, .85, s * (.3 + i * .02), fb + .3, z, c3, { rx: -.14, bevel: .04 }); b.box(.22, .18, .02, s * (.3 + i * .02), fb + .36, z + .43, BLACK, { rx: -.14 }); } b.box(.02, .09, .55, s * .82, fb - .05, .8, TEAMC); });
    b.part('turret', [0, fb + .13, 1.45]); b.cyl(.14, .14, 0, fb + .2, 1.45, c2, { seg: 12 }); b.sph(.12, 0, fb + .27, 1.45, c2, { half: 1, seg: 12 });
    b.part('barrel', [0, fb + .3, 1.55], 'turret'); b.cyl(.04, .4, 0, fb + .3, 1.75, METAL, { rx: HP, seg: 8 }); b.part('body');
    b.meta.muzzle = [0, fb + .4, -1.8]; ensign(b, 0, fb + .8, -.8, .4);
    /* the blue-and-white 'sea' camouflage: blotches on the outer hull sides and the deckhouse flanks */
    const SPL = [[-1.9, .14, .5, .16, c3], [-1.3, .3, .4, .14, c2], [-.7, .12, .7, .2, c3], [.0, .28, .45, .16, c2], [.5, .1, .55, .18, c3], [1.1, .26, .4, .14, c2], [1.6, .14, .35, .12, c3]];
    b.sym(s => { for (const [z, y, w, h, c] of SPL) { b.box(.012, h, w, s * .812, y, z, c); b.box(.012, h * .6, w * .5, s * .812, y + h * .55, z + w * .3, c); } });
    const SPH = [[-.9, .25, .4, .14, c3], [-.4, .32, .35, .12, c2], [.15, .22, .45, .16, c3], [.55, .34, .3, .1, c2]];
    b.sym(s => { for (const [z, y, w, h, c] of SPH) b.box(.012, h, w, s * (.53 - (y - .12) * .5), fb + y, z, c, { rz: s * .45 }); });
  },
  /* Type 45 Daring: high flared bow, 4.5-inch Mk 8, 48 Sylver cells, a slab-sided bridge under the tall Sampson spire, a black
     foremast, the S1850M on its own sloped tower, a broad low funnel, hangar and a long flight deck */
  type45(b, f) {
    const [p, p2] = NAVY[f], L = 10.8, B = 1.46, fb = .64, P = p, D = p2;
    const dk = hull(b, L, B, fb, .52, P, { edge: D, st: [[-.5, .9, .86, .9, .45], [-.42, .96, .92, .9, .8], [-.2, 1, .98, .92, 1], [.05, 1, .97, .97, 1], [.2, .94, .8, 1.05, .96], [.32, .78, .52, 1.16, .82], [.41, .56, .25, 1.27, .6], [.46, .34, .09, 1.35, .38], [.5, .05, .01, 1.42, .14]] });
    const y0 = fb - .01;
    gun(b, 0, dk(3.8)[1], 3.8, .28, 1.05, P); b.box(1.0, .1, .05, 0, dk(3.3)[1] + .05, 3.3, P);
    vls(b, .8, .85, 0, dk(2.85)[1] - .005, 2.85, 6, 8);
    anchors(b, dk, 4.4); rails(b, dk, 3.4, 5.1);
    block(b, 1.3, 4.9, -.15, y0, .43, P, { cf: .25, cb: .1, k: .02 });
    const y1 = y0 + .43, zb = 1.55;
    const y2 = block(b, 1.2, 1.3, zb, y1, .50, P, { cf: .3, cb: .1, k: .08 });
    const y3 = block(b, 1.06, .8, zb + .12, y2, .29, P, { cf: .22, cb: .05, k: .05 });
    panes(b, .6, y2 + .14, zb + .47, 7, .45, .09); b.sym(s => b.box(.04, .09, .5, s * .51, y2 + .14, zb + .1, GLASS));
    /* Sampson spire and its radome */
    house(b, plan(.62, .62, zb - .1, .14, .14), plan(.3, .32, zb - .14, .07, .07), y3, y3 + 1.25, P);
    b.sym(s => b.box(.3, .025, .06, s * .26, y3 + .75, zb - .1, D)); b.box(.4, .03, .4, 0, y3 + 1.25, zb - .14, D);
    b.sph(.32, 0, y3 + 1.56, zb - .14, WHITE, { seg: 18 });
    b.sph(.08, .22, y3 + .45, zb - .2, WHITE, { seg: 10 }); b.sph(.08, -.22, y3 + .45, zb - .2, WHITE, { seg: 10 });
    /* black foremast */
    const BL = [0x2a2c2e, 0, 0, .3, 0, .6];
    b.cyl(.05, 1.75, 0, y2 + .87, .72, BL, { seg: 8, rt: .5 }); yard(b, 0, y2 + 1.2, .72, .7, BL); yard(b, 0, y2 + 1.5, .72, .45, BL); ensign(b, 0, y2 + .9, .62, .4);
    /* S1850M tower */
    house(b, plan(.8, .9, .05, .1, .25), plan(.5, .52, -.02, .06, .12), y1, y1 + .95, P);
    b.part('radar', [0, y1 + 1.1, 0]); b.box(.7, .26, .1, 0, y1 + 1.13, 0, [0x3a3e42, 0, 0, .3, 0, .5], { rx: -.15 }); b.box(.66, .02, .16, 0, y1 + .99, 0, D); b.part('body');
    /* funnel, boats, aft structure */
    house(b, plan(.78, .9, -1.15, .3, .15), plan(.62, .64, -1.25, .2, .1), y1, y1 + .48, P); b.box(.56, .03, .55, 0, y1 + .49, -1.25, BOOT);
    b.sym(s => { boat(b, s * .54, y1 - .06, -.5, 1.05); rafts(b, s * .55, y1, -1.95, 3); });
    block(b, .9, .6, -2.25, y1, .24, P, { k: .05 }); ciws(b, 0, y1 + .2, -2.25, P, PI);
    block(b, 1.34, 1.1, -3.1, y0 - .02, .58, P, { k: .01, kd: 0 });
    b.box(.9, .4, .02, 0, y0 + .22, -3.655, D); b.box(1.36, .03, 1.12, 0, y0 + .56, -3.1, D);
    helodeck(b, fb * .93, -4.5, 1.25, 1.4); rails(b, dk, -5.3, -3.7, { h: .06 });
    marks(b, dk, 3.3, 35); ensign(b, 0, fb * .92, -5.35, .45);
  },
  /* Type 055 Renhai: very long flush deck with a sharp flare, H/PJ-45 130 mm, the great forward block with four flat arrays
     under a tall integrated mast and its radome, a broad funnel block, 48 cells aft, hangar with HQ-10, flight deck */
  renhai(b, f) {
    const [p, p2] = NAVY[f], L = 12, B = 1.4, fb = .62, P = p, D = p2;
    const dk = hull(b, L, B, fb, .52, P, { edge: D, st: [[-.5, .92, .88, .9, .45], [-.42, .97, .93, .9, .8], [-.2, 1, .98, .92, 1], [.05, 1, .97, .96, 1], [.2, .95, .8, 1.03, .96], [.32, .8, .52, 1.12, .82], [.41, .58, .24, 1.22, .6], [.46, .36, .08, 1.3, .38], [.5, .05, .01, 1.36, .14]] });
    const y0 = fb - .01;
    gun(b, 0, dk(4.6)[1], 4.6, .3, 1.15, P);
    vls(b, .9, 1.25, 0, dk(3.55)[1] - .005, 3.55, 8, 6); b.box(1.0, .1, .05, 0, dk(4.15)[1] + .05, 4.15, P);
    anchors(b, dk, 5.1); rails(b, dk, 4.2, 5.85);
    /* forward block: three tiers, bridge windows, four arrays on the mast faces */
    const zf = 1.95;
    const y1 = block(b, 1.3, 2.4, zf, y0, .50, P, { cf: .35, cb: .1, k: .04 });
    const y2 = block(b, 1.18, 1.7, zf + .15, y1, .43, P, { cf: .4, cb: .1, k: .1 });
    panes(b, .74, y1 + .29, zf + .95, 9, .55, .09);
    const y3 = block(b, .86, 1.0, zf + .05, y2, .60, P, { cf: .22, cb: .1, k: .12 });
    house(b, plan(.66, .74, zf, .14, .14), plan(.36, .4, zf - .05, .08, .08), y3, y3 + .9, P);
    b.sym(s => { array(b, s * .28, y2 + .3, zf + .38, .36, s * .6, -.22); array(b, s * .3, y2 + .3, zf - .4, .36, s * 2.55, -.22); array(b, s * .2, y3 + .45, zf + .19, .22, s * .6, -.3); array(b, s * .2, y3 + .45, zf - .26, .22, s * 2.55, -.3); });
    b.box(.4, .03, .44, 0, y3 + .91, zf - .05, D); b.part('radar', [0, y3 + 1.08, zf - .05]); b.sph(.17, 0, y3 + 1.1, zf - .05, WHITE, { seg: 14 }); b.part('body');
    b.cyl(.014, .55, 0, y3 + 1.4, zf - .05, METAL, { seg: 4 }); ensign(b, .14, y3 + .9, zf - .2, .45);
    ciws(b, 0, y1, zf + 1.05, P);
    /* waist, funnel block, boats */
    block(b, 1.24, 3.0, -.6, y0, .38, P, { k: .02 });
    const y4 = block(b, 1.0, 1.3, -.75, y0 + .38, .41, P, { cf: .12, cb: .12, k: .06 });
    house(b, plan(.66, 1.0, -.8, .2, .12), plan(.5, .74, -.9, .14, .08), y4, y4 + .45, P); b.box(.46, .03, .66, 0, y4 + .46, -.9, BOOT);
    b.sym(s => { boat(b, s * .58, y0 + .22, .6, 1.1); rafts(b, s * .58, y0 + .38, -1.8, 4); });
    canisters(b, .2, y0 + .38, .35, 2, .45, .06, D, .2);
    vls(b, .9, .95, 0, dk(-2.6)[1] - .005, -2.6, 4, 6);
    block(b, 1.32, 1.1, -3.65, y0 - .02, .60, P, { k: .01, kd: 0 }); b.box(.95, .42, .02, 0, y0 + .22, -4.205, D);
    b.box(1.34, .03, 1.12, 0, y0 + .58, -3.65, D); ciws(b, 0, y0 + .58, -3.4, P, PI);
    helodeck(b, fb * .93, -5.0, 1.3, 1.5); rails(b, dk, -5.9, -4.25, { h: .06 });
    marks(b, dk, 3.9, 101);
  },
  /* Type 052D Luyang III: 130 mm forward, 32 cells, the bridge block with four flat arrays and a pole mast with a radome,
     one big funnel, 32 more cells aft, hangar with HQ-10, flight deck */
  type052d(b, f) {
    const [p, p2] = NAVY[f], L = 9.4, B = 1.18, fb = .56, P = p, D = p2;
    const dk = hull(b, L, B, fb, .46, P, { edge: D, st: [[-.5, .9, .86, .9, .45], [-.42, .96, .92, .9, .8], [-.2, 1, .98, .93, 1], [.05, 1, .97, .97, 1], [.2, .94, .8, 1.05, .96], [.32, .78, .52, 1.15, .82], [.41, .56, .25, 1.25, .6], [.46, .34, .08, 1.33, .38], [.5, .05, .01, 1.4, .14]] });
    const y0 = fb - .01;
    gun(b, 0, dk(3.45)[1], 3.45, .26, .95, P);
    vls(b, .7, .8, 0, dk(2.6)[1] - .005, 2.6, 4, 8);
    anchors(b, dk, 3.9, .85); rails(b, dk, 3.0, 4.6);
    const zf = 1.35;
    const y1 = block(b, 1.06, 1.8, zf, y0, .43, P, { cf: .3, cb: .08, k: .04 });
    const y2 = block(b, .96, 1.3, zf + .1, y1, .50, P, { cf: .34, cb: .3, k: .1 });
    b.sym(s => { array(b, s * .36, y1 + .26, zf + .58, .32, s * .785, -.18); array(b, s * .36, y1 + .26, zf - .38, .32, s * 2.356, -.18); });
    panes(b, .5, y1 + .36, zf + .66, 7, .6, .08);
    const y3 = block(b, .6, .7, zf, y2, .24, P, { k: .08 });
    b.cyl(.05, 1.0, 0, y3 + .5, zf - .05, D, { seg: 8, rt: .6 }); yard(b, 0, y3 + .55, zf - .05, .7, D); yard(b, 0, y3 + .8, zf - .05, .45, D);
    b.part('radar', [0, y3 + 1.08, zf - .05]); b.sph(.13, 0, y3 + 1.1, zf - .05, WHITE, { seg: 12 }); b.part('body'); ensign(b, 0, y3 + .55, zf - .15, .4);
    block(b, 1.1, 2.4, -.65, y0, .36, P, { k: .02 });
    house(b, plan(.62, 1.0, -.55, .22, .12), plan(.46, .7, -.65, .14, .08), y0 + .36, y0 + .84, P); b.box(.42, .03, .6, 0, y0 + .85, -.65, BOOT);
    b.sym(s => { boat(b, s * .5, y0 + .2, .3); rafts(b, s * .5, y0 + .36, -1.5, 3); });
    vls(b, .7, .8, 0, dk(-2.15)[1] - .005, -2.15, 4, 8);
    block(b, 1.1, .95, -3.0, y0 - .02, .53, P, { k: .01, kd: 0 }); b.box(.8, .36, .02, 0, y0 + .2, -3.475, D);
    b.box(1.12, .03, .97, 0, y0 + .51, -3.0, D); ciws(b, 0, y0 + .51, -2.75, P, PI);
    helodeck(b, fb * .93, -4.1, 1.05, 1.1); rails(b, dk, -4.65, -3.5, { h: .06 });
    marks(b, dk, 3.0, 172);
  },
  /* Type 26 City: long forecastle with the Mk 45, 24 Mk 41 cells and Sea Ceptor silos, a tall bridge tower with the Artisan
     radar box, a flat mission-bay block amidships, the lattice mainmast and funnel, hangar and flight deck */
  type26(b, f) {
    const [p, p2] = NAVY[f], L = 11.2, B = 1.56, fb = .68, P = p, D = p2;
    const dk = hull(b, L, B, fb, .54, P, { edge: D, st: [[-.5, .92, .88, .9, .45], [-.42, .97, .93, .9, .8], [-.2, 1, .98, .92, 1], [.05, 1, .97, .96, 1], [.2, .94, .8, 1.04, .96], [.32, .78, .52, 1.14, .82], [.41, .56, .25, 1.24, .6], [.46, .34, .08, 1.32, .38], [.5, .05, .01, 1.38, .14]] });
    const y0 = fb - .01;
    gun(b, 0, dk(4.0)[1], 4.0, .3, 1.15, P); b.box(1.1, .1, .05, 0, dk(3.5)[1] + .05, 3.5, P);
    vls(b, .74, .7, 0, dk(3.0)[1] - .005, 3.0, 4, 6); vls(b, .6, .4, 0, dk(2.5)[1] - .005, 2.5, 3, 8);
    anchors(b, dk, 4.6); rails(b, dk, 3.55, 5.3);
    const zb = 1.6;
    const y1 = block(b, 1.36, 5.0, -.25, y0, .46, P, { cf: .3, cb: .1, k: .02 });
    const y2 = block(b, 1.24, 1.4, zb, y1, .48, P, { cf: .28, cb: .1, k: .06 });
    panes(b, .8, y2 - .12, zb + .66, 8, .45, .09);
    const y3 = block(b, .74, .7, zb - .1, y2, 1.08, P, { cf: .14, cb: .08, k: .2 });
    b.part('radar', [0, y3 + .18, zb - .14]); b.box(.62, .3, .16, 0, y3 + .2, zb - .14, [0x5a6168, 0, 0, .3, 0, .5], { bevel: .03 }); b.box(.1, .06, .1, 0, y3 + .03, zb - .14, D); b.part('body');
    b.sym(s => b.sph(.07, s * .22, y2 + .55, zb + .1, WHITE, { seg: 10 })); b.cyl(.02, .5, .2, y3 + .45, zb - .3, METAL, { seg: 4 });
    /* mission bay */
    block(b, 1.2, 1.8, -.4, y1, .53, P, { cf: .06, cb: .06, k: .03 });
    b.sym(s => b.box(.02, .3, .8, s * .605, y1 + .25, -.3, D)); b.box(1.0, .02, 1.5, 0, y1 + .535, -.4, D);
    /* lattice mainmast and funnel */
    lattice(b, 0, y1 + .53, -1.55, .2, .08, 1.0, D, { n: 4 }); b.sph(.09, 0, y1 + 1.64, -1.55, WHITE, { seg: 10 }); yard(b, 0, y1 + 1.3, -1.55, .6, D); ensign(b, 0, y1 + 1.0, -1.65, .4);
    funnel(b, 0, y1, -2.2, .56, .6, .44, P, { rake: .12 });
    b.sym(s => { boat(b, s * .55, y1 - .06, -1.5, 1.05); rafts(b, s * .6, y1, -2.6, 3); });
    block(b, 1.36, 1.1, -3.2, y0 - .02, .60, P, { k: .01, kd: 0 }); b.box(.95, .42, .02, 0, y0 + .22, -3.755, D); b.box(1.38, .03, 1.12, 0, y0 + .58, -3.2, D);
    helodeck(b, fb * .93, -4.7, 1.3, 1.6); rails(b, dk, -5.55, -3.8, { h: .06 });
    marks(b, dk, 3.6, 26); ensign(b, 0, fb * .92, -5.55, .45);
  },
  /* Admiral Gorshkov (22350): A-192 130 mm, Redut hatches and two UKSK cells before a pyramid superstructure whose
     tower carries the four Poliment faces and the Furke radome, a squat funnel, Palash CIWS, hangar and flight deck */
  gorshkov(b, f) {
    const [p, p2] = NAVY[f], L = 10.4, B = 1.32, fb = .6, P = p, D = p2;
    const dk = hull(b, L, B, fb, .48, P, { edge: D, st: [[-.5, .88, .84, .9, .45], [-.42, .95, .92, .9, .8], [-.2, 1, .98, .93, 1], [.05, 1, .97, .97, 1], [.2, .94, .8, 1.05, .96], [.32, .78, .52, 1.16, .82], [.41, .56, .25, 1.26, .6], [.46, .34, .08, 1.34, .38], [.5, .05, .01, 1.4, .14]] });
    const y0 = fb - .01;
    gun(b, 0, dk(3.75)[1], 3.75, .3, 1.05, P);
    vls(b, .7, .55, 0, dk(3.05)[1] - .005, 3.05, 4, 8);
    b.box(.78, .18, .95, 0, dk(2.4)[1] + .08, 2.4, P, { bevel: .03 }); vls(b, .7, .85, 0, dk(2.4)[1] + .17, 2.4, 2, 8);
    anchors(b, dk, 4.3); rails(b, dk, 3.3, 4.95);
    const zf = 1.15;
    const y1 = block(b, 1.22, 3.6, -.15, y0, .43, P, { cf: .35, cb: .1, k: .02 });
    const y2 = block(b, 1.1, 1.6, zf, y1, .53, P, { cf: .45, cb: .12, k: .14 });
    panes(b, .56, y1 + .38, zf + .7, 7, .65, .08);
    house(b, plan(.66, .72, zf - .1, .2, .1), plan(.36, .4, zf - .12, .1, .05), y2, y2 + 1.0, P);
    b.sym(s => { array(b, s * .23, y2 + .45, zf + .12, .26, s * .785, -.25); array(b, s * .23, y2 + .45, zf - .32, .26, s * 2.356, -.25); });
    b.part('radar', [0, y2 + 1.25, zf - .12]); b.sph(.24, 0, y2 + 1.24, zf - .12, WHITE, { seg: 16 }); b.cyl(.13, .14, 0, y2 + 1.04, zf - .12, D, { seg: 12 }); b.part('body');
    b.cyl(.014, .45, 0, y2 + 1.65, zf - .12, METAL, { seg: 4 }); ensign(b, 0, y2 + .8, zf - .45, .4);
    house(b, plan(.6, .85, -.85, .2, .1), plan(.46, .6, -.95, .14, .08), y1, y1 + .4, P); b.box(.42, .03, .5, 0, y1 + .41, -.95, BOOT);
    b.sym(s => { boat(b, s * .5, y1 - .06, -.25); rafts(b, s * .52, y1, -1.6, 3); b.box(.2, .2, .26, s * .35, y1 + .1, -1.95, D, { bevel: .03 }); b.cyl(.02, .3, s * .35, y1 + .2, -1.8, METAL, { rx: HP, seg: 6 }); });
    block(b, 1.24, 1.05, -2.75, y0 - .02, .55, P, { k: .01, kd: 0 }); b.box(.85, .38, .02, 0, y0 + .2, -3.275, D); b.box(1.26, .03, 1.07, 0, y0 + .53, -2.75, D);
    helodeck(b, fb * .93, -4.15, 1.15, 1.3); rails(b, dk, -5.15, -3.3, { h: .06 });
    marks(b, dk, 3.2, 417);
  },
  /* Choe Hyon: dark slate hull, a light 127 mm-class gun and rows of cells forward, a tall slab-sided tower carrying flat arrays,
     a second mast amidships, a long cell-studded waist, hangar and a broad flight deck */
  choe(b, f) {
    const [p, p2] = NAVY[f], L = 11, B = 1.42, fb = .6, P = p, D = p2;
    const dk = hull(b, L, B, fb, .5, P, { edge: D, st: [[-.5, .94, .9, .9, .45], [-.42, .97, .94, .9, .8], [-.2, 1, .98, .93, 1], [.05, 1, .97, .97, 1], [.2, .94, .8, 1.04, .96], [.32, .78, .52, 1.12, .82], [.41, .56, .25, 1.2, .6], [.46, .34, .08, 1.26, .38], [.5, .05, .01, 1.3, .14]] });
    const y0 = fb - .01;
    gun(b, 0, dk(4.0)[1], 4.0, .26, 1.0, P);
    vls(b, .8, 1.1, 0, dk(3.05)[1] - .005, 3.05, 6, 8);
    anchors(b, dk, 4.5); rails(b, dk, 3.6, 5.2);
    const zf = 1.85;
    const y1 = block(b, 1.3, 4.6, .05, y0, .41, P, { cf: .3, cb: .1, k: .02 });
    const y2 = block(b, 1.16, 1.3, zf, y1, .48, P, { cf: .3, cb: .1, k: .08 });
    panes(b, .66, y1 + .34, zf + .6, 8, .45, .08);
    house(b, plan(.7, .7, zf - .1, .12, .12), plan(.46, .46, zf - .12, .08, .08), y2, y2 + 1.15, P);
    b.sym(s => { array(b, s * .26, y2 + .55, zf + .14, .3, s * .785, -.12); array(b, s * .26, y2 + .55, zf - .34, .3, s * 2.356, -.12); });
    b.cyl(.045, .8, 0, y2 + 1.55, zf - .12, D, { seg: 8, rt: .5 }); yard(b, 0, y2 + 1.4, zf - .12, .6, D);
    b.part('radar', [0, y2 + 1.22, zf - .12]); b.box(.5, .07, .07, 0, y2 + 1.22, zf - .12, D); b.part('body'); ensign(b, 0, y2 + 1.15, zf - .22, .45);
    house(b, plan(.5, .5, .35, .1, .1), plan(.3, .3, .33, .06, .06), y1, y1 + 1.0, P); b.sph(.1, 0, y1 + 1.08, .33, WHITE, { seg: 10 }); yard(b, 0, y1 + .82, .33, .5, D);
    vls(b, .9, 1.2, 0, y1 - .005, -.9, 6, 6); house(b, plan(.5, .6, -.2, .12, .1), plan(.4, .46, -.28, .08, .06), y1, y1 + .32, P); b.box(.36, .03, .4, 0, y1 + .33, -.28, BOOT);
    b.sym(s => { rafts(b, s * .58, y1, -1.9, 4); });
    block(b, 1.3, 1.1, -2.85, y0 - .02, .55, P, { k: .01, kd: 0 }); b.box(.9, .38, .02, 0, y0 + .2, -3.405, D); b.box(1.32, .03, 1.12, 0, y0 + .53, -2.85, D); ciws(b, 0, y0 + .53, -2.6, P, PI);
    helodeck(b, fb * .93, -4.45, 1.3, 1.7); rails(b, dk, -5.45, -3.45, { h: .06 });
    marks(b, dk, 3.4, 51);
  },
  /* Buyan-M: small river-sea corvette, A-190 100 mm forward, 8-cell Kalibr VLS behind the bridge, AK-630 aft */
  buyan(b, f) {
    const [p, p2] = NAVY[f], L = 6.8, B = 1.3, fb = .44;
    const dk = hull(b, L, B, fb, .36, p, { st: BOAT, edge: p2 });
    gun(b, 0, dk(2.4)[1], 2.35, .24, .8, p2);
    const y0 = fb + .02;
    house(b, plan(1.0, 2.6, .1, .4, .1), plan(.84, 2.3, .05, .3, .08), y0, y0 + .62, p);
    house(b, plan(.7, .9, .9, .25, .06), plan(.56, .7, .86, .18, .05), y0 + .62, y0 + .98, p2);
    panes(b, .5, y0 + .86, 1.32, 5, .5, .1);
    vls(b, .62, .62, 0, y0 + .62, -.5, 2, 4);
    mast(b, 0, y0 + .98, .7, 1.1, p2); radar(b, 0, y0 + 1.95, .7, .42, p2); b.sph(.1, 0, y0 + 1.45, .55, WHITE, { seg: 10 });
    b.box(.4, .4, .5, 0, y0 + .82, -1.05, p2, { bevel: .05 }); b.box(.3, .03, .36, 0, y0 + 1.03, -1.05, BLACK);
    ciws(b, 0, y0 + .62, -1.45, p2, PI);
    b.sym(s => rafts(b, s * .46, y0, -2.1, 3)); b.box(.8, .3, .5, 0, y0 + .15, -2.6, p);
    anchors(b, dk, 2.9, .8); rails(b, dk, -3.3, -1.75, { h: .08 }); rails(b, dk, 2.75, 3.3, { h: .08 });
    marks(b, dk, 1.6, 52); ensign(b, 0, fb, -3.3, .45);
    b.meta.muzzle = [0, y0 + .7, -.5];
  },

  /* Archer P2000: short beamy GRP hull, a high wheelhouse with big windows and a flying bridge on top, open aft deck */
  p2000(b, f) {
    const [p, p2] = NAVY[f], L = 3.7, B = 1.05, fb = .36, W2 = [0xd6d8d6, 0, 0, .05, 0, .5];
    const dk = hull(b, L, B, fb, .26, p, { st: BOAT, edge: p2, rake: .02 });
    const y0 = fb;
    house(b, plan(.9, 1.4, .15, .2, .05), plan(.8, 1.24, .1, .12, .04), y0, y0 + .42, W2);
    panes(b, .62, y0 + .28, .78, 4, .5, .15); b.sym(s => { for (let i = 0; i < 3; i++) b.box(.02, .13, .26, s * .43, y0 + .28, .45 - i * .32, GLASS); });
    b.box(.86, .03, 1.1, 0, y0 + .435, 0, p2); rail(b, -.4, .45, .4, .45, y0 + .43, .1); b.sym(s => rail(b, s * .4, .45, s * .4, -.5, y0 + .43, .1));
    b.box(.5, .14, .3, 0, y0 + .52, .3, W2); b.box(.48, .04, .02, 0, y0 + .56, .455, GLASS);
    b.cyl(.025, .6, 0, y0 + .74, -.15, p2, { seg: 6 }); b.box(.4, .025, .03, 0, y0 + .86, -.15, p2); radar(b, 0, y0 + 1.0, -.15, .34, p2); b.sph(.05, .15, y0 + .9, -.1, WHITE, { seg: 8 });
    b.box(.6, .2, .4, 0, y0 + .1, -.9, p2, { bevel: .03 }); rails(b, dk, -1.8, -.6, { h: .1 }); rails(b, dk, .9, 1.7, { h: .1 });
    b.sym(s => b.torus(.06, .02, s * .5, y0 + .2, -1.2, ORANGE, { ry: HP, seg: 10 }));
    gun(b, 0, dk(1.2)[1], 1.2, .14, .45, p2);
    b.sym(s => digits(b, 279, s * (dk(.6)[0] + .012), fb * .52, .6, s, .16)); b.sym(s => b.box(.02, .07, .4, s * (dk(1.2)[0] + .01), fb * .62, 1.2, TEAMC, { ry: -s * .12 }));
    ensign(b, 0, y0, -1.75, .45);
  },
  /* Raptor (project 03160): long deep-V aluminium hull, low cabin forward with a radome mast, stabilised gun on the bow,
     a long open troop deck aft behind rails, stern steps */
  raptor(b, f) {
    const [p, p2] = NAVY[f], L = 4.2, B = .95, fb = .3;
    const dk = hull(b, L, B, fb, .22, p, { st: [[-.5, .92, .86, .95, .5], [-.3, 1, .96, .97, .85], [0, 1, .94, 1, 1], [.2, .9, .72, 1.08, .95], [.34, .66, .4, 1.18, .75], [.44, .38, .12, 1.28, .45], [.5, .04, .02, 1.34, .12]], edge: p2, rake: .06 });
    const y0 = fb;
    house(b, plan(.74, 1.25, .55, .35, .08), plan(.6, .95, .45, .22, .05), y0, y0 + .38, p);
    panes(b, .5, y0 + .26, 1.05, 4, .8, .12); b.sym(s => { for (let i = 0; i < 3; i++) b.box(.02, .1, .2, s * .345, y0 + .26, .65 - i * .25, GLASS, { rz: s * -.2 }); });
    b.cyl(.03, .5, 0, y0 + .62, .2, p2, { seg: 6 }); b.box(.34, .025, .03, 0, y0 + .7, .2, p2); b.sph(.13, 0, y0 + .95, .2, WHITE, { seg: 12 }); b.cyl(.012, .3, .14, y0 + .8, .1, METAL, { seg: 4 });
    b.sym(s => { for (let i = 0; i < 4; i++) b.box(.14, .14, .16, s * .2, y0 + .07, -.45 - i * .32, p2, { bevel: .02 }); });
    rails(b, dk, -2.0, -.1, { h: .12 }); rails(b, dk, 1.25, 1.9, { h: .1 });
    b.box(.5, .04, .25, 0, .1, -L / 2 - .05, p2);
    mg(b, 0, dk(1.4)[1], 1.4, .14);
    b.sym(s => digits(b, 706, s * (dk(.9)[0] + .012), fb * .52, .9, s, .14)); b.sym(s => b.box(.02, .06, .4, s * (dk(.3)[0] + .01), fb * .6, -.4, TEAMC));
    ensign(b, 0, y0, -2.0, .42);
  },
  /* Nongo: stealthy faceted corvette, a slab-sided bridge with a pole mast, an AK-630-type gun forward, four angled missile
     launchers aft and a second gun on the quarterdeck */
  nongo(b, f) {
    const [p, p2] = NAVY[f], L = 4.8, B = 1.0, fb = .36;
    const dk = hull(b, L, B, fb, .28, p, { st: BOAT, edge: p2, tumble: 1, rake: .05 });
    const y0 = fb;
    house(b, plan(.9, 1.7, .15, .4, .2), plan(.6, 1.3, .05, .25, .12), y0, y0 + .48, p);
    house(b, plan(.6, .8, .2, .2, .08), plan(.44, .56, .15, .12, .05), y0 + .48, y0 + .72, p2);
    panes(b, .4, y0 + .6, .55, 4, .6, .08);
    b.cyl(.035, .7, 0, y0 + 1.05, .05, p2, { seg: 6, rt: .5 }); yard(b, 0, y0 + 1.05, .05, .5, p2); radar(b, 0, y0 + 1.25, .05, .34, p2);
    b.part('turret', [0, dk(1.55)[1], 1.55]); b.cyl(.14, .14, 0, dk(1.55)[1] + .07, 1.55, p2, { seg: 12 }); b.sph(.12, 0, dk(1.55)[1] + .14, 1.55, p2, { half: 1, seg: 12 });
    b.part('barrel', [0, dk(1.55)[1] + .17, 1.65], 'turret'); b.cyl(.035, .36, 0, dk(1.55)[1] + .17, 1.83, METAL, { rx: HP, seg: 8 }); b.part('body');
    b.meta.muzzle = [0, y0 + .4, -1.2];
    b.sym(s => { for (let i = 0; i < 2; i++) { b.box(.2, .18, .7, s * (.2 + i * .02), y0 + .2 + i * .02, -1.2 - i * .1, p2, { rx: -.2, bevel: .02 }); b.box(.16, .14, .02, s * (.2 + i * .02), y0 + .28 + i * .02, -.86 - i * .1, BLACK, { rx: -.2 }); } });
    b.cyl(.1, .1, 0, y0 + .05, -1.95, p2, { seg: 10 }); b.cyl(.025, .26, 0, y0 + .12, -1.8, METAL, { rx: HP, seg: 6 });
    rails(b, dk, -2.3, -1.4, { h: .08 });
    b.sym(s => digits(b, 61, s * (dk(.9)[0] + .012), fb * .5, .9, s, .16)); b.sym(s => b.box(.02, .07, .5, s * (dk(1.2)[0] + .012), fb * .6, 1.4, TEAMC, { ry: -s * .14 }));
    ensign(b, 0, y0 + .72, -.2, .4);
  },
  /* Chaho: small steel gunboat, low bridge forward, a 40-tube rocket launcher amidships that trains on its 'turret',
     14.5 mm twin mounts fore and aft */
  chaho(b, f) {
    const [p, p2] = NAVY[f], L = 4.4, B = 1.0, fb = .3;
    const dk = hull(b, L, B, fb, .24, p, { st: BOAT, edge: p2, rake: .04 });
    const y0 = fb;
    house(b, plan(.72, .9, .75, .22, .05), plan(.6, .74, .7, .14, .04), y0, y0 + .36, p);
    panes(b, .48, y0 + .26, 1.18, 4, .55, .1); b.sym(s => b.box(.02, .08, .4, s * .33, y0 + .26, .7, GLASS));
    b.cyl(.03, .55, 0, y0 + .62, .55, p2, { seg: 6 }); b.box(.4, .025, .03, 0, y0 + .7, .55, p2); radar(b, 0, y0 + .9, .55, .3, p2);
    b.part('turret', [0, y0, -.45]);
    b.cyl(.3, .1, 0, y0 + .05, -.45, p2, { seg: 14 }); b.box(.5, .2, .42, 0, y0 + .18, -.45, p2);
    b.part('barrel', [0, y0 + .32, -.45], 'turret');
    b.box(.66, .4, 1.0, 0, y0 + .5, -.25, [0x56603e, 0, 0, .1, 0, .8], { rx: -.35, bevel: .03 });
    for (let i = 0; i < 4; i++) for (let j = 0; j < 5; j++) b.cyl(.045, .02, -.24 + j * .12, y0 + .38 + i * .095, .23 + i * .035, BLACK, { rx: HP - .35, seg: 6 });
    b.meta.muzzle = [0, y0 + .6, .3]; b.part('body');
    for (const z of [1.55, -1.6]) { b.cyl(.1, .1, 0, dk(z)[1] + .05, z, p2, { seg: 10 }); b.sym(s => b.cyl(.016, .3, s * .04, dk(z)[1] + .14, z + (z > 0 ? .15 : -.15), METAL, { rx: HP, seg: 5 })); b.box(.18, .1, .02, 0, dk(z)[1] + .15, z + (z > 0 ? .06 : -.06), p2); }
    rails(b, dk, -2.1, -1.1, { h: .08 });
    b.sym(s => digits(b, 314, s * (dk(.3)[0] + .012), fb * .5, .3, s, .14)); b.sym(s => b.box(.02, .06, .4, s * (dk(1.3)[0] + .012), fb * .6, 1.4, TEAMC, { ry: -s * .14 }));
    ensign(b, 0, y0 + .36, .45, .38);
  },

  /* Pirate skiff: low white fibreglass V-hull, twin outboards, armed crew, a PKM on the bow, hooked ladders and fuel drums */
  skiff(b, f) {
    const L = 2.8, B = .78, fb = .24;
    hull(b, L, B, fb, .14, [0xe4e7e0, 0, 0, .05, 0, .5], { st: BOAT, deck: [0x8a7a64, 0, 0, 0, 0, .9], edge: [0x2a7fb0, 0, 0, 0, 0, .6] });
    b.sym(s => b.box(.015, .05, L * .7, s * .38, fb * .55, -.05, [0x2a7fb0, 0, 0, 0, 0, .6]));
    b.sym(s => { b.box(.12, .3, .15, s * .17, fb + .05, -1.45, [0x1e1e1e, 0, 0, .2, 0, .5]); b.box(.11, .11, .13, s * .17, fb + .25, -1.42, [0xdedede, 0, 0, .1, 0, .5]); b.box(.03, .2, .06, s * .17, fb - .1, -1.5, BLACK); });
    b.cyl(.1, .24, -.18, fb + .1, -.6, [0x2f5f9f, 0, 0, 0, 0, .7], { seg: 10 }); b.cyl(.1, .24, .05, fb + .1, -.85, [0xb03a2a, 0, 0, 0, 0, .7], { seg: 10 }); b.cyl(.08, .2, .2, fb + .08, -.7, [0x3a6a3a, 0, 0, 0, 0, .7], { seg: 10 });
    /* boarding ladder with hooks, lashed along the gunwale */
    b.sym(s => b.box(.03, .03, 1.5, .22 + s * .07, fb + .1, .1, WOOD)); for (let i = 0; i < 7; i++) b.box(.16, .02, .025, .22, fb + .11, -.6 + i * .23, WOOD); b.sym(s => b.tube([[.22 + s * .07, fb + .1, .85], [.22 + s * .07, fb + .2, .95], [.22 + s * .07, fb + .15, 1.02]], .015, METAL));
    crew(b, -.14, fb, .35, [0x5a4a3a, 0, 0, 0, 0, .9], [0x8a2a2a, 0, 0, 0, 0, .9]); crew(b, .16, fb, -.35, [0x3a4a5a, 0, 0, 0, 0, .9], [0x2a2a2a, 0, 0, 0, 0, .9]); crew(b, -.05, fb, -1.15, [0x6a6050, 0, 0, 0, 0, .9], [0xc8c0a8, 0, 0, 0, 0, .9]);
    b.box(.02, .02, .4, -.06, fb + .32, .5, BLACK, { rx: -.3 });
    b.part('turret', [0, fb, .9]); b.box(.07, .1, .42, 0, fb + .22, 1.0, BLACK); b.cyl(.014, .32, 0, fb + .25, 1.35, METAL, { rx: HP, seg: 5 }); b.sym(s => b.cyl(.008, .2, s * .05, fb + .1, 1.15, METAL, { rz: s * .4, seg: 4 }));
    b.meta.muzzle = [0, fb + .25, 1.52]; b.part('body');
  },
  /* Dhow: dark wooden hull, raked stem and high transom, lateen mast with a furled sail, deckhouse aft;
     gun 'zu' (twin 23 mm) or 'grad' (rocket box) */
  dhow(b, f, o) {
    const L = 5.4, B = 1.45, fb = .5, wood = [0x7a5634, 0, 0, 0, 0, .88];
    const dk = hull(b, L, B, fb, .42, wood, { st: [[-.5, .82, .66, 1.45, .4], [-.4, .94, .86, 1.18, .7], [-.15, 1, .98, 1, 1], [.15, .96, .86, 1.02, 1], [.32, .74, .5, 1.18, .8], [.43, .44, .16, 1.4, .5], [.5, .04, .01, 1.62, .15]], deck: WOOD2, edge: TEAL });
    house(b, plan(1.0, 1.0, -1.7, .05, .05), plan(.96, .96, -1.7, .04, .04), dk(-1.7)[1] - .05, dk(-1.7)[1] + .45, WHITE);
    b.box(1.1, .05, 1.15, 0, dk(-1.7)[1] + .47, -1.7, WOOD2); b.sym(s => b.box(.02, .1, .7, s * .49, dk(-1.7)[1] + .3, -1.7, GLASS)); b.box(.7, .1, .02, 0, dk(-1.7)[1] + .3, -1.19, GLASS);
    b.sym(s => { for (let i = 0; i < 5; i++) b.cyl(.012, .14, s * .66, dk(-2 + i * .9)[1] + .07, -2 + i * .9, WOOD2, { seg: 4 }); });
    b.cyl(.045, 2.4, 0, fb + 1.2, .5, WOOD2, { seg: 6, rx: -.06 }); b.cyl(.025, 3.0, 0, fb + 2.05, .45, WOOD2, { rx: 1.05, seg: 5 });
    b.cyl(.07, 2.4, 0, fb + 2.0, .45, [0xd8d0b8, 0, 0, 0, 0, .9], { rx: 1.05, seg: 7 });
    b.cyl(.12, .2, .38, fb + .1, -.7, [0x3060a0, 0, 0, 0, 0, .8], { seg: 8 }); b.box(.4, .2, .3, -.32, fb + .1, -.6, [0x8a7a5a, 0, 0, 0, 0, .9]);
    b.box(.02, .14, .55, .72, fb * .6, 1.5, TEAMC, { ry: -.25 }); b.box(.02, .14, .55, -.72, fb * .6, 1.5, TEAMC, { ry: .25 });
    crew(b, .3, dk(-1.0)[1], -1.05, [0x6a6050, 0, 0, 0, 0, .9], [0xd8d0b8, 0, 0, 0, 0, .9]);
    if (o.gun === 'grad') {
      b.part('turret', [0, fb + .05, -.25]);
      b.cyl(.3, .12, 0, fb + .08, -.25, RUSTY, { seg: 12 }); b.box(.5, .2, .4, 0, fb + .2, -.25, RUSTY);
      b.part('barrel', [0, fb + .35, -.25], 'turret');
      b.box(.72, .46, 1.3, 0, fb + .55, 0, [0x56603e, 0, 0, .1, 0, .8], { rx: -.35, bevel: .03 });
      for (let i = 0; i < 4; i++) for (let j = 0; j < 5; j++) b.cyl(.045, .02, -.26 + j * .13, fb + .5 + i * .1, .66 + i * .04, BLACK, { rx: HP - .35, seg: 6 });
      b.meta.muzzle = [0, fb + .8, .7];
    } else {
      b.part('turret', [0, fb + .05, .95]);
      b.cyl(.3, .1, 0, fb + .1, .95, [0x56603e, 0, 0, .1, 0, .8], { seg: 12 }); b.box(.52, .26, .38, 0, fb + .28, .95, [0x56603e, 0, 0, .1, 0, .8]); b.sym(s => b.box(.03, .3, .25, s * .3, fb + .3, .85, [0x56603e, 0, 0, .1, 0, .8]));
      b.part('barrel', [0, fb + .42, .95], 'turret');
      b.sym(s => { b.cyl(.025, 1.0, s * .1, fb + .42, 1.45, METAL, { rx: HP, seg: 6 }); b.cyl(.035, .1, s * .1, fb + .42, 1.94, BLACK, { rx: HP, seg: 6 }); });
      b.box(.12, .15, .2, .22, fb + .32, .8, [0x3a4030, 0, 0, 0, 0, .8]);
      b.meta.muzzle = [0, fb + .42, 2.0];
    }
    b.part('body');
    ensign(b, 0, dk(-2.6)[1], -2.6, .5);
  },
  /* Explosive drone boat: low black angular hull like a sea drone, charge bulge, antenna mast and a satcom dish */
  dboat(b, f) {
    const L = 2.3, fb = .18, dark = [0x2a3034, 0, 0, .2, 0, .6];
    hull(b, L, .58, fb, .12, dark, { st: [[-.5, .9, .88, 1, .5], [-.2, 1, .96, 1, .9], [.15, .86, .7, 1.05, .9], [.35, .5, .3, 1.1, .6], [.5, .04, .02, 1.15, .1]], deck: [0x384046, 0, 0, .2, 0, .6], edge: dark });
    house(b, plan(.36, 1.1, .1, .25, .06), plan(.24, .9, .05, .15, .04), fb, fb + .16, [0x46524a, 0, 0, .1, 0, .8]);
    b.box(.2, .03, .3, 0, fb + .175, .4, [0xd04020, 0, 0, 0, .25, .6]);
    b.cyl(.01, .45, .06, fb + .35, -.65, METAL, { seg: 4 }); b.cyl(.01, .35, -.06, fb + .3, -.7, METAL, { seg: 4 }); b.cyl(.08, .02, 0, fb + .2, -.35, WHITE, { seg: 12 }); b.box(.04, .06, .04, 0, fb + .16, -.35, BLACK);
    b.box(.18, .1, .16, 0, fb + .02, -1.12, BLACK);
    b.sym(s => b.box(.015, .05, .5, s * .29, fb * .5, .35, TEAMC));
  },
};

/* hinged ramp raised by `a` from the deck: dir 1 at the bow, -1 at the stern; the inner face is non-skid */
function ramp(b, w, len, x, y, z, a, dir, col, face = DECK) {
  const cy = y + Math.sin(a) * len / 2, cz = z + dir * Math.cos(a) * len / 2, rx = -dir * a;
  b.box(w, .05, len, x, cy, cz, col, { rx, bevel: .012 }); b.box(w * .88, .012, len * .9, x, cy + Math.cos(a) * .028, cz - dir * Math.sin(a) * .028, face, { rx });
  for (let i = 1; i < 5; i++) { const t = (i / 5 - .5) * len * .9; b.box(w * .8, .012, .02, x, cy + Math.cos(a) * .036 + Math.sin(a) * t, cz - dir * Math.sin(a) * .036 + dir * Math.cos(a) * t, col, { rx }); }
}
/* pintle machine gun with a shield on the 'turret' part */
function mg(b, x, y, z, h = .16) {
  b.part('turret', [x, y, z]);
  b.cyl(.02, h, x, y + h / 2, z, METAL, { seg: 5 }); b.box(.05, .06, .3, x, y + h + .03, z + .04, BLACK); b.cyl(.012, .24, x, y + h + .04, z + .3, METAL, { rx: HP, seg: 5 });
  b.box(.2, .15, .015, x, y + h + .05, z + .12, [0x4a4f54, 0, 0, .3, 0, .6]); b.box(.07, .07, .1, x + .06, y + h + .01, z + .02, [0x4a5a3a, 0, 0, .1, 0, .8]);
  b.meta.muzzle = [x, y + h + .04, z + .42]; b.part('body');
}
/* Air-cushion landing craft (LCAC, Type 726, Kongbang): black skirt bag over its fingers, an open cargo deck between two side
   structures, a wide bow ramp and a narrow stern ramp, pilot cabin forward to starboard (to port on the Type 726), bow thruster
   nozzles, and two shrouded propellers aft with twin rudders. o.kind 'kongbang' is a smaller craft with an enclosed troop cabin. */
SHIPS.lcac = function (b, f, o) {
  const [p, p2] = NAVY[f], kb = o.kind === 'kongbang', L = kb ? 4.2 : 4.7, B = kb ? 2.1 : 2.5, dk = .44, hb = B / 2 - .08, cs = o.kind === 'yuyi' ? 1 : -1;
  const SKIRT = [0x232527, 0, 0, 0, 0, .85], GRILL = [0x33383c, 0, 0, .3, 0, .6];
  const slab = (w, y0, y1, r, col) => b.loft([[-.5, .94], [-.46, 1], [.36, 1], [.45, .95], [.5, .82]].map(([t, k]) => ({ at: t * L, pts: S.rr(w * k, y1 - y0, r, (y0 + y1) / 2) })), 0, 0, 0, col, { crease: .6 });
  slab(B, .12, .42, .14, SKIRT); slab(B - .12, -.03, .2, .04, BOOT); slab(hb * 2, .36, dk, .02, p2);
  b.sym(s => { for (let i = 0; i < 12; i++) b.box(.02, .15, .03, s * (B / 2 - .052), .06, (-.44 + i * .07) * L, SKIRT); });
  /* shrouded four-blade propeller on its pylon with twin rudders behind */
  const R = kb ? .34 : .38, fx = hb - R, fy = dk + .2 + R, fz = -L / 2 + .3;
  b.sym(s => {
    const x = s * fx;
    b.lathe([[R * .86, 0], [R, .05], [R, .2], [R * .95, .3], [R * .84, .3], [R * .82, .12], [R * .86, 0]], x, fy, fz, p, { seg: 20 });
    b.cyl(R * .17, .36, x, fy, fz + .2, p2, { rx: HP, seg: 8 }); b.sph(R * .17, x, fy, fz + .38, p2, { seg: 8 });
    for (let k = 0; k < 4; k++) { const a = k * HP + .5; b.box(R * .7, R * .26, .014, x + Math.cos(a) * R * .47, fy + Math.sin(a) * R * .47, fz + .16, BLACK, { rz: a }); }
    b.box(.1, fy - dk, .3, x, (fy + dk) / 2, fz + .17, p2); b.box(kb ? .5 : .46, .2, 1.0, s * (hb - .25), dk + .1, -L / 2 + .58, p2);
    for (const r of kb ? [0] : [-1, 1]) b.box(.024, R * (kb ? 2.3 : 1.84), .22, x + r * R * .4, fy + (kb ? R * .2 : 0), fz - .1, p2);
  });
  if (kb) {
    /* enclosed troop cabin across the beam, wheelhouse on top, lift-fan intake, bow door, tailplane across the fins */
    const z0 = -L / 2 + 1.05, z1 = L / 2 - .55, hl = z1 - z0, hz = (z0 + z1) / 2, top = dk + .36, w = hb * 2 - .12;
    house(b, plan(w, hl, hz, .3, .08), plan(w - .2, hl - .2, hz - .04, .22, .06), dk, top, p);
    b.sym(s => { for (let i = 0; i < 5; i++) b.box(.02, .08, .16, s * (w / 2 - .064), dk + .23, hz - .7 + i * .3, GLASS, { rz: s * .27 }); b.box(.02, .06, hl * .6, s * (w / 2 - .022), dk + .08, hz - .1, TEAMC, { rz: s * .27 }); });
    house(b, plan(.8, .72, z1 - .62, .14, .05), plan(.68, .54, z1 - .67, .09, .04), top, top + .26, p2);
    panes(b, .46, top + .16, z1 - .322, 4, -.4, .1); b.sym(s => b.box(.03, .1, .36, s * .363, top + .16, z1 - .66, GLASS));
    b.cyl(.34, .08, 0, top + .04, hz - .45, p2, { seg: 16 }); b.cyl(.28, .02, 0, top + .085, hz - .45, GRILL, { seg: 16 });
    b.cyl(.012, .4, .2, top + .46, z1 - .85, METAL, { seg: 4 }); radar(b, -.1, top + .26, z1 - .8, .3, p);
    ramp(b, .8, .42, 0, dk, L / 2 - .2, 1.15, 1, p2);
    b.box(fx * 2 + .4, .03, .24, 0, fy + R * 1.35, fz - .1, p2);
    mg(b, 0, top + .26, z1 - .55, .12); ensign(b, 0, top, z0 + .1, .4);
    return;
  }
  const sw = .46, sx = hb - sw / 2 - .02, cw = (sx - sw / 2) * 2, z0 = -L / 2 + 1.0, z1 = L / 2 - .5, hl = z1 - z0, hz = (z0 + z1) / 2, top = dk + .36;
  b.box(cw, .012, L - .4, 0, dk + .006, -.05, DECK); b.sym(s => b.box(.025, .006, L - .9, s * (cw / 2 - .05), dk + .016, -.05, YEL));
  ramp(b, cw + .06, .62, 0, dk, L / 2 - .16, 1.0, 1, p2); ramp(b, fx * 2 - R * 2 - .04, .46, 0, dk, -L / 2 + .14, 1.2, -1, p2);
  b.sym(s => {
    const x = s * sx, xo = s * (sx + sw / 2 + .004), cab = s === cs, zc = z1 - .42, ch = cab ? .3 : .13;
    house(b, plan(sw, hl, hz, .08, .04, x), plan(sw, hl - .14, hz - .03, .05, .03, x), dk, top, p);
    b.box(.012, .05, hl * .55, xo, dk + .27, hz + .1, TEAMC); digits(b, o.num || 91, xo + s * .002, dk + .15, z0 + .5, s, .16);
    /* lift-fan intake grilles, engine exhausts */
    b.box(sw * .7, .03, .6, x, top + .015, hz - .35, GRILL); for (let i = 0; i < 5; i++) b.box(sw * .7, .012, .02, x, top + .034, hz - .59 + i * .12, p2);
    b.box(.012, .14, .5, xo, dk + .13, z0 + 1.3, GRILL);
    for (const q of [-.1, .1]) { b.cyl(.065, .09, x + q, top + .045, z0 + .22, p2, { seg: 8 }); b.cyl(.05, .012, x + q, top + .092, z0 + .22, BLACK, { seg: 8 }); }
    /* cabin (the control cabin is the tall one) and the bow thruster nozzle behind it */
    house(b, plan(sw, .8, zc, .06, .04, x), plan(sw - .06, .62, zc - .05, .04, .03, x), top, top + ch, p);
    panes(b, .32, top + ch * .58, zc + .4 - .14 * .58 + .012, 3, -Math.atan2(.14, ch), ch * .42, x);
    for (const q of [-1, 1]) b.box(.03, ch * .4, .42, x + q * (sw / 2 - .02), top + ch * .58, zc - .06, GLASS);
    b.cyl(.1, .2, x, top + .1, zc - .68, p2, { seg: 10 }); b.sph(.105, x, top + .22, zc - .68, p2, { seg: 10 }); b.cyl(.095, .22, x, top + .23, zc - .8, p2, { rx: HP, seg: 10 }); b.cyl(.08, .012, x, top + .23, zc - .912, BLACK, { rx: HP, seg: 10 });
  });
  const cx = cs * sx, zc = z1 - .42;
  radar(b, cx, top + .3, zc - .12, .3, p2); b.cyl(.01, .45, cx + .14, top + .52, zc - .3, METAL, { seg: 4 }); b.sph(.05, cx - .12, top + .34, zc - .28, WHITE, { seg: 8 });
  ensign(b, cx, top + .3, zc - .32, .4);
  mg(b, -cx, top + .13, zc + .05, .12);
};
/* Displacement landing craft. LCU Mk10: scow bow with a tall ramp, drive-through tank deck between high bulwarks, wheelhouse offset
   to starboard aft and a stern ramp on the port lane. o.kind 'dyugon': a finer bow, red deck and a full-width two-deck superstructure
   aft. o.wood: a cargo dhow with its stem cut away for a steel ramp. */
SHIPS.lcu = function (b, f, o) {
  const [p, p2] = NAVY[f], wood = o.wood, dy = o.kind === 'dyugon', L = o.len || 4.8, B = wood ? 1.5 : dy ? 1.4 : 1.36, fb = wood ? .3 : .26, bh = wood ? .2 : .34;
  const hc = wood ? [0x7a5634, 0, 0, 0, 0, .88] : p, trim = wood ? TEAL : p2;
  const st = wood ? [[-.5, .72, .5, 1.7, .4], [-.4, .92, .8, 1.35, .75], [-.2, 1, .98, 1.05, 1], [.2, 1, .92, 1, 1], [.38, .88, .62, 1.1, .8], [.5, .66, .34, 1.3, .3]]
    : dy ? [[-.5, .96, .92, 1, .7], [-.3, 1, .98, 1, 1], [.15, 1, .96, 1, 1], [.34, .9, .7, 1.04, .85], [.45, .7, .4, 1.1, .5], [.5, .56, .2, 1.14, .15]]
      : [[-.5, .94, .86, 1, .6], [-.42, 1, .98, 1, 1], [.34, 1, .98, 1, 1], [.44, .96, .82, 1, .6], [.5, .88, .56, 1.02, .1]];
  const dk = hull(b, L, B, fb, wood ? .32 : .2, hc, { st, noedge: 1, deck: wood ? WOOD2 : dy ? [0x7c4438, 0, 0, .05, 0, .9] : DECK });
  /* bulwarks and a cap rail following the deck edge */
  const rail = (y0, y1, t, out, col) => b.sym(s => b.loft(st.map(q => { const x = q[1] * B / 2 + out, y = fb * q[3]; return { at: q[0] * L, pts: [[s * x, y + y0], [s * x, y + y1], [s * (x - t), y + y1], [s * (x - t), y + y0]] }; }), 0, 0, 0, col, { crease: .9 }));
  rail(-.03, bh, .05, 0, hc); rail(bh, bh + .025, .08, .015, trim);
  b.sym(s => b.box(.014, .06, L * (dy ? .26 : .38), s * (B / 2 + .003), fb + bh * .6, dy ? -.14 * L : 0, TEAMC));
  if (!wood) b.sym(s => b.box(.02, .006, L * .5, s * (B / 2 - .16), fb + .024, .05 * L, YEL));
  /* bow ramp between two horns, held by wires */
  const e = st[st.length - 1], e0 = st[st.length - 2], xb = e[1] * B / 2, yb = fb * e[3], ang = Math.atan2((e0[1] - e[1]) * B / 2, (e[0] - e0[0]) * L), ra = wood ? 1.0 : 1.15, rl = wood ? .62 : .78;
  ramp(b, xb * 1.8, rl, 0, yb, L / 2 - .03, ra, 1, wood ? RUSTY : p2, wood ? WOOD : DECK);
  b.sym(s => { b.box(.06, bh + .2, .3, s * (xb + Math.tan(ang) * .15 - .03), yb + (bh + .2) / 2 - .02, L / 2 - .15, hc, { ry: -s * ang }); b.tube([[s * (xb - .03), yb + bh + .16, L / 2 - .08], [s * xb * .86, yb + Math.sin(ra) * rl * .92, L / 2 - .03 + Math.cos(ra) * rl * .92]], .008, METAL); });
  if (wood) {
    /* poop deckhouse, stub mast with a furled lateen yard, tyre fenders, drums and a hand at the tiller */
    const zh = -L / 2 + .8, yh = dk(zh)[1];
    house(b, plan(.96, .9, zh, .05, .05), plan(.92, .86, zh, .04, .04), yh - .08, yh + .42, WHITE);
    b.box(1.06, .05, 1.04, 0, yh + .44, zh, TEAL); b.sym(s => b.box(.02, .1, .6, s * .47, yh + .27, zh, GLASS)); b.box(.6, .1, .02, 0, yh + .27, zh + .445, GLASS);
    b.cyl(.04, 1.7, 0, yh + .85, zh + .62, WOOD2, { seg: 6, rx: -.05 }); b.cyl(.022, 2.6, 0, yh + 1.5, zh + .9, WOOD2, { rx: 1.2, seg: 5 }); b.cyl(.06, 2.1, 0, yh + 1.46, zh + .9, [0xd8d0b8, 0, 0, 0, 0, .9], { rx: 1.2, seg: 7 });
    b.sym(s => { for (const z of [-.9, .1, 1.0]) b.torus(.1, .04, s * (dk(z)[0] + .03), fb * .62, z, [0x1a1a1b, 0, 0, 0, 0, .9], { ry: HP, seg: 10 }); });
    b.cyl(.1, .22, -.5, fb + .13, -.55, [0x3060a0, 0, 0, 0, 0, .8], { seg: 8 }); b.cyl(.1, .22, -.5, fb + .13, -.3, [0xb03a2a, 0, 0, 0, 0, .8], { seg: 8 }); b.box(.3, .2, .4, .5, fb + .12, -.5, WOOD);
    crew(b, .25, dk(zh + .75)[1], zh + .75, [0x6a6050, 0, 0, 0, 0, .9], [0xd8d0b8, 0, 0, 0, 0, .9]);
    mg(b, -.4, dk(1.5)[1] + .02, 1.5, .2); ensign(b, 0, dk(-L / 2 + .2)[1], -L / 2 + .2, .5);
  } else if (dy) {
    const zc = -L / 2 + 1.05, w = B * .96, y1 = fb + .54;
    house(b, plan(w, 1.5, zc, .1, .05), plan(w - .06, 1.36, zc - .05, .08, .04), fb, y1, p);
    house(b, plan(w * .7, .8, zc + .1, .14, .04), plan(w * .62, .62, zc + .04, .1, .03), y1, y1 + .32, p2);
    panes(b, w * .62 - .22, y1 + .19, zc + .5 - .15 * .6 + .012, 6, -.44, .11); b.sym(s => b.box(.03, .11, .4, s * (w * .35 - .034), y1 + .19, zc + .04, GLASS));
    b.sym(s => { for (let i = 0; i < 4; i++) b.box(.02, .07, .12, s * (w / 2 - .02), fb + .38, zc - .45 + i * .3, GLASS); });
    b.box(w * .74, .03, .7, 0, y1 + .335, zc + .04, p);
    mast(b, 0, y1 + .35, zc - .1, .7, p2); radar(b, 0, y1 + .35 + .5, zc - .1, .42, p2);
    house(b, plan(.44, .4, zc - .48, .1, .1), plan(.36, .3, zc - .52, .08, .08), y1, y1 + .3, p2); b.box(.28, .02, .22, 0, y1 + .305, zc - .52, BLACK);
    b.sym(s => rafts(b, s * (w / 2 - .12), y1, zc - .5, 2));
    b.sym(s => digits(b, o.num || 748, s * (B / 2 + .004), fb + bh * .5, L * .08, s, .15));
    mg(b, w / 2 - .14, y1, zc + .55, .14); ensign(b, 0, fb, -L / 2 + .1, .45);
  } else {
    const zc = -L / 2 + .9, w = B * .56, xc = -B / 2 + .02 + w / 2, y1 = fb + .52;
    house(b, plan(w, 1.25, zc, .06, .04, xc), plan(w - .04, 1.2, zc - .01, .05, .03, xc), fb, y1, p);
    house(b, plan(w - .1, .66, zc + .2, .08, .03, xc), plan(w - .18, .54, zc + .17, .05, .02, xc), y1, y1 + .3, p2);
    panes(b, w - .3, y1 + .18, zc + .53 - .09 * .6 + .012, 4, -.29, .11, xc); for (const q of [-1, 1]) b.box(.03, .11, .36, xc + q * ((w - .1) / 2 - .022), y1 + .18, zc + .2, GLASS);
    b.box(w - .1, .03, .64, xc, y1 + .315, zc + .18, p);
    b.cyl(.025, .5, xc, y1 + .58, zc + .05, p2, { seg: 6 }); b.box(.44, .03, .03, xc, y1 + .7, zc + .05, p2); radar(b, xc, y1 + .83, zc + .05, .34, p2); b.sph(.05, xc + .16, y1 + .76, zc + .05, WHITE, { seg: 8 });
    b.box(.2, .32, .26, xc - .1, y1 + .16, zc - .42, p2); b.box(.15, .02, .2, xc - .1, y1 + .325, zc - .42, BLACK); rafts(b, xc + .2, y1, zc - .52, 2);
    for (let i = 0; i < 3; i++) b.box(.02, .08, .14, xc + w / 2 - .008, fb + .36, zc - .35 + i * .35, GLASS);
    ramp(b, B - w - .14, .42, (xc + w / 2 + B / 2 - .05) / 2, fb, -L / 2 + .04, 1.25, -1, p2);
    b.sym(s => digits(b, o.num || 1004, s * (B / 2 + .004), fb + bh * .5, L * .28, s, .15));
    b.box(.24, .025, .3, B / 2 - .1, fb + bh + .03, L / 2 - 1.1, p2); mg(b, B / 2 - .1, fb + bh + .04, L / 2 - 1.1, .14); ensign(b, xc, fb, -L / 2 + .1, .45);
  }
};
const cache = new Map();
/* the model for a naval unit definition from rust/data/naval.json */
export function shipModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = F[def.f], b = new MB(f.dark, .35), o = def.mo || {};
  (SHIPS[o.type] || SHIPS.mkvi)(b, def.f, o);
  m = b.build(); cache.set(def.id, m); return m;
}

/* ----------------------------------------------------------- naval yards */
/* Built on the shore with +z toward the water (the desktop turns it to face its dock). Footprint S x S on land,
   with a pier, a crane and a slipway running out over the water. */
export function navalYardModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const fk = def.f, f = F[fk], b = new MB(f.dark, 2.4), S = def.size * 2, h = S / 2;
  const st = f.style || fk, ash = st === 'ashfall', mer = st === 'meridian';
  const CONC = [0x9a968c, 0, 0, 0, 0, .95], ROOF = ash ? RUSTY : mer ? [0x6b3f34, 0, 0, .1, 0, .8] : [0x5f6a74, 0, 0, .3, 0, .6];
  const WALL = ash ? [0xa08c6c, 0, 0, 0, 0, .9] : mer ? [0xb8ae98, 0, 0, 0, 0, .85] : [0xc2c6c8, 0, 0, .1, 0, .7];
  b.box(S * .98, 2.2, S * .98, 0, -1.0, 0, ash ? [0x8a7a5e, 0, 0, 0, 0, .95] : CONC, { rough: .95 });
  /* quay wall along the water edge and the pier on piles */
  b.box(S * .98, .5, .5, 0, -.05, h - .2, [0x7d7a72, 0, 0, 0, 0, .95]);
  const pierL = 15, pw = 1.6, deck = ash ? WOOD : CONC;
  b.box(pw, .2, pierL, -h * .45, .15, h + pierL / 2, deck);
  for (let i = 0; i < 9; i++) b.sym(s => b.cyl(.09, 2.2, -h * .45 + s * pw * .42, -.9, h + .6 + i * (pierL - 1) / 8, ash ? WOOD2 : [0x6a6862, 0, 0, 0, 0, .9], { seg: 6 }));
  for (let i = 0; i < 6; i++) b.cyl(.08, .2, -h * .45 + pw * .45, .33, h + 1.2 + i * 2.4, BLACK, { seg: 6 });
  /* slipway with a hull on the cradle */
  b.box(2.2, .12, S * .7, h * .38, .06, h * .1, [0x6e6a62, 0, 0, 0, 0, .95]);
  b.box(2.4, .3, 5.5, h * .38, -.4, h + 2.6, [0x6e6a62, 0, 0, 0, 0, .95], { rx: .12 });
  b.loft([{ at: -1.8, pts: S_hull(.55, .5) }, { at: .8, pts: S_hull(.6, .55) }, { at: 2.0, pts: S_hull(.08, .7) }], h * .38, .75, h * .05, ash ? WOOD : [0x8d959c, 0, 0, .2, 0, .6]);
  b.sym(s => { for (let i = 0; i < 3; i++) b.box(.12, .5, .12, h * .38 + s * .55, .35, -1.2 + i * 1.3 + h * .05, WOOD2); });
  /* boat shed */
  b.box(S * .42, 2.0, S * .55, -h * .45, 1.0, -h * .3, WALL, { bevel: .06 });
  b.ext([[-S * .3, 0], [S * .3, 0], [S * .3, .15], [0, .9], [-S * .3, .15]], S * .46, -h * .45 - S * .23, 2.0, -h * .3, ROOF, { bevel: .04 });
  b.box(S * .3, 1.4, .06, -h * .45, .7, -h * .3 + S * .275 + .01, ash ? WOOD2 : [0x4a5057, 0, 0, .3, 0, .6]);
  b.box(S * .44, .25, .05, -h * .45, 1.75, -h * .3 + S * .275 + .02, TEAMC);
  /* crane on rails at the quay: legs, boom and hook */
  const cx = h * .05, cz = h - .9, cc = ash ? RUSTY : mer ? [0xc0402a, 0, 0, .3, 0, .6] : [0xd9a520, 0, 0, .3, 0, .6];
  b.sym(s => { b.box(.18, 3.2, .18, cx + s * .8, 1.6, cz - .5, cc); b.box(.18, 3.2, .18, cx + s * .8, 1.6, cz + .5, cc); });
  b.box(1.9, .3, 1.3, cx, 3.25, cz, cc); b.box(.8, .6, .8, cx, 3.7, cz, cc, { bevel: .05 }); b.box(.6, .2, .02, cx, 3.75, cz + .41, GLASS);
  b.part('radar', [cx, 3.6, cz]);
  b.box(.25, .25, 5.5, cx, 3.95, cz + 2.0, cc, { rx: -.12 }); b.cyl(.015, 1.6, cx, 3.6, cz + 4.4, METAL, { seg: 4 }); b.box(.2, .2, .2, cx, 2.75, cz + 4.4, BLACK);
  b.part('body');
  /* bollards, fuel tanks, containers or crates */
  for (let i = 0; i < 5; i++) b.cyl(.1, .25, -h + 1 + i * (S - 2) / 4, .12, h - .25, BLACK, { seg: 8 });
  if (ash) { for (let i = 0; i < 4; i++) b.cyl(.25, .7, h * .7 - i * .55, .35, -h * .75, [[0x3060a0, 0xb03a2a, 0x3a6a3a, 0x8a8a8a][i], 0, 0, .1, 0, .8], { seg: 10 }); b.box(1.2, .6, .8, h * .75, .3, -h * .3, WOOD2); }
  else { b.cyl(.8, 1.4, h * .62, .7, -h * .62, [0xd8d8d0, 0, 0, .2, 0, .6], { seg: 16 }); b.box(1.2, 1.0, 2.6, h * .8, .5, -h * .05, mer ? [0x8a3a2a, 0, 0, .2, 0, .7] : [0x2f5f8f, 0, 0, .2, 0, .7]); }
  b.cyl(.04, 3.0, -h + .4, 1.5, h - .6, METAL, { seg: 5 }); b.box(.02, .45, .7, -h + .4, 2.7, h - .95, TEAMC);
  b.meta.dock = 1;
  m = b.build(); cache.set(def.id, m); return m;
}
function S_hull(w, hgt) { return [[w, hgt], [w * .95, 0], [w * .4, -hgt * .5], [-w * .4, -hgt * .5], [-w * .95, 0], [-w, hgt]]; }
export const NAVAL_SHIPS = Object.keys(SHIPS);
