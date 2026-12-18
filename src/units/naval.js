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
const KPN = [0x6d7468, 0, 0, .2, 0, .7], KPN2 = [0x575d52, 0, 0, .2, 0, .72];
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
  b.loft(stations, 0, 0, 0, col, { crease: .5 });
  /* boot topping at the waterline and red anti-fouling below it */
  b.loft(stations.map(s => ({ at: s.at * .998, pts: s.pts.map(q => [q[0] * 1.012 + Math.sign(q[0]) * .004, Math.max(-.02, Math.min(q[1], .07))]) })), 0, 0, 0, BOOT, { crease: .5, open: true });
  b.loft(stations.map(s => ({ at: s.at * .996, pts: s.pts.map(q => [q[0] * 1.006, Math.min(q[1], -.02)]) })), 0, 0, 0, FOUL, { crease: .5 });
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

/* ----------------------------------------------------------------- ships */
const SHIPS = {
  /* Mark VI patrol boat: deep-V planing hull, faceted pilothouse with wraparound glass, Mk 38 25 mm forward, .50 cals, radar mast */
  mkvi(b, f) {
    const [p, p2] = NAVY[f], L = 4.4, B = 1.0, fb = .3;
    const dk = hull(b, L, B, fb, .26, p, { st: BOAT, edge: p2 });
    house(b, plan(.84, 1.5, -.15, .22, .05), plan(.64, 1.25, -.2, .1, .02), fb, fb + .46, p);
    house(b, plan(.64, 1.25, -.2, .1, .02), plan(.56, 1.0, -.25, .06, .02), fb + .46, fb + .56, p2);
    panes(b, .56, fb + .33, .55, 4, .5, .14); b.sym(s => b.box(.02, .12, .7, s * .39, fb + .33, 0, GLASS, { rz: s * -.18 }));
    mast(b, 0, fb + .56, -.4, .75, p2); radar(b, 0, fb + 1.1, -.4, .5, p2); b.sph(.09, .16, fb + .7, -.62, WHITE, { seg: 10 });
    b.box(.7, .18, .5, 0, fb + .09, -1.5, p2); b.sym(s => b.box(.12, .2, .2, s * .26, fb + .1, -2.05, BLACK));
    gun(b, 0, fb, 1.3, .2, .75, p2);
    b.sym(s => { b.cyl(.04, .22, s * .38, fb + .11, -.9, METAL, { seg: 6 }); b.box(.05, .06, .32, s * .38, fb + .26, -.82, BLACK); });
    marks(b, dk, 1.1, 6); ensign(b, 0, fb + .18, -2.05, .45);
  },
  /* Arleigh Burke Flight IIA: flared forecastle, 5-inch, VLS fore and aft, bridge block with four SPY-1 faces, tripod mast,
     twin raked funnels, Harpoons and boats amidships, hangars and a flight deck aft */
  burke(b, f) {
    const [p, p2] = NAVY[f], L = 10.6, B = 1.55, fb = .46;
    const dk = hull(b, L, B, fb, .5, p, { edge: p2 });
    gun(b, 0, dk(4.0)[1], 3.9, .3, 1.15, p2);
    vls(b, .66, 1.05, 0, dk(2.9)[1] - .01, 2.9, 8, 4);
    /* bridge and SPY block */
    const y0 = fb + .02;
    house(b, plan(1.2, 2.3, 1.1, .45, .1), plan(.96, 2.0, 1.02, .34, .06), y0, y0 + .72, p);
    house(b, plan(.96, 2.0, 1.02, .34, .06), plan(.8, 1.5, .95, .24, .04), y0 + .72, y0 + 1.12, p2);
    panes(b, .48, y0 + 1.0, 1.7, 6, .5, .1);
    b.sym(s => { array(b, s * .34, y0 + .5, 2.05, .34, s * .62); array(b, s * .44, y0 + .45, .24, .34, s * 2.35); });
    b.sym(s => b.box(.22, .04, .5, s * .52, y0 + .86, 1.55, p2));
    mast(b, 0, y0 + 1.12, .7, 1.55, p2, { tripod: 1 }); radar(b, 0, y0 + 2.45, .7, .55, p2); ensign(b, 0, y0 + 2.2, .55);
    ciws(b, 0, y0 + .72, 2.0, p2);
    /* midships: funnels, Harpoons, boats */
    house(b, plan(1.0, 2.6, -.9, .1, .1), plan(.9, 2.5, -.9, .08, .08), y0, y0 + .5, p);
    for (const z of [-.35, -1.55]) { house(b, plan(.46, .62, z, .14, .14), plan(.38, .5, z - .08, .12, .12), y0 + .5, y0 + 1.05, p2); b.box(.32, .03, .38, 0, y0 + 1.06, z - .08, BLACK); b.sym(s => b.cyl(.05, .1, s * .08, y0 + 1.08, z - .08, [0x252525, 0, 0, .4, 0, .6], { seg: 8 })); }
    canisters(b, .2, y0 + .5, -.95, 2, .5, .06, p2, .25);
    b.sym(s => { boat(b, s * .62, y0 + .1, -1.0); rafts(b, s * .6, y0 + .5, -2.2, 4); });
    /* aft: VLS, hangars, CIWS, flight deck */
    vls(b, .66, 1.25, 0, dk(-2.4)[1] - .01, -2.4, 8, 4);
    house(b, plan(1.36, 1.1, -3.6, .05, 0), plan(1.3, 1.05, -3.6, .04, 0), fb - .02, fb + .55, p);
    b.sym(s => b.box(.5, .44, .02, s * .32, fb + .25, -4.16, p2));
    ciws(b, 0, fb + .55, -3.3, p2, PI);
    helodeck(b, fb, -4.65, 1.25, 1.0);
    marks(b, dk, 3.0, 87); ensign(b, 0, fb, -5.25, .5);
  },
  /* Type 45: tall Sampson radar spire over a slab-sided bridge, 4.5 in gun, Sylver cells for Aster, flight deck aft */
  type45(b, f) {
    const [p, p2] = NAVY[f], L = 10.8, B = 1.5, fb = .5;
    const dk = hull(b, L, B, fb, .5, p, { edge: p2 });
    gun(b, 0, dk(4.0)[1], 3.95, .28, 1.1, p2);
    vls(b, .62, 1.0, 0, dk(2.9)[1] - .01, 2.9, 8, 6);
    const y0 = fb + .02;
    house(b, plan(1.2, 2.6, .9, .4, .1), plan(1.0, 2.2, .85, .3, .06), y0, y0 + .8, p);
    house(b, plan(.9, 1.6, .9, .3, .06), plan(.7, 1.2, .85, .2, .04), y0 + .8, y0 + 1.3, p2);
    panes(b, .46, y0 + 1.1, 1.62, 6, .5, .1);
    /* the spire: a tapering tower carrying the spherical Sampson radome */
    house(b, plan(.6, .7, .7, .12, .12), plan(.34, .4, .7, .08, .08), y0 + 1.3, y0 + 2.6, p);
    b.part('radar', [0, y0 + 2.95, .7]); b.sph(.36, 0, y0 + 2.95, .7, p2, { seg: 14 }); b.box(.5, .5, .02, 0, y0 + 2.95, .99, PANEL); b.box(.5, .5, .02, 0, y0 + 2.95, .41, PANEL);
    b.part('body');
    mast(b, 0, y0 + 1.3, -.4, 1.2, p2, { tripod: 1 }); ensign(b, 0, y0 + 2.2, -.4);
    house(b, plan(1.0, 2.4, -1.6, .1, .1), plan(.9, 2.3, -1.6, .08, .08), y0, y0 + .55, p);
    house(b, plan(.5, .7, -1.2, .14, .14), plan(.42, .56, -1.28, .12, .12), y0 + .55, y0 + 1.05, p2); b.box(.36, .03, .4, 0, y0 + 1.06, -1.28, BLACK);
    b.sym(s => { boat(b, s * .6, y0 + .1, -1.6); rafts(b, s * .58, y0 + .55, -2.4, 3); });
    house(b, plan(1.3, 1.2, -3.5, .05, 0), plan(1.24, 1.15, -3.5, .04, 0), fb - .02, fb + .6, p);
    ciws(b, 0, fb + .6, -3.2, p2, PI);
    helodeck(b, fb, -4.65, 1.25, 1.0);
    marks(b, dk, 3.0, 33); ensign(b, 0, fb, -5.35, .5);
  },
  /* Zumwalt: tumblehome hull, wave-piercing bow, one great faceted deckhouse, two AGS turrets forward, flight deck aft */
  zumwalt(b, f) {
    const [, p2] = NAVY[f], dark = [0x5e656b, 0, 0, .3, 0, .55], dark2 = [0x50575d, 0, 0, .3, 0, .55], L = 11.5, B = 1.75, fb = .44;
    const dk = hull(b, L, B, fb, .55, dark, { tumble: 1, st: [[-.5, .9, .86, 1, .55], [-.3, 1, .98, 1, .85], [0, 1, 1, 1, 1], [.2, .9, .92, 1, .95], [.34, .66, .72, .98, .8], [.44, .36, .42, .95, .55], [.5, .02, .03, .92, .2]], edge: dark2 });
    house(b, plan(1.34, 3.4, -.6, .5, .05), plan(.86, 2.7, -.75, .28, .05), fb, fb + 1.05, dark);
    house(b, plan(.86, 2.7, -.75, .28, .05), plan(.6, 1.9, -.85, .2, .05), fb + 1.05, fb + 1.6, dark2);
    panes(b, .5, fb + 1.33, .3, 5, .55, .09);
    b.sym(s => { array(b, s * .45, fb + 1.2, .25, .3, s * .62, -.4); array(b, s * .5, fb + 1.1, -1.75, .3, s * 2.4, -.4); });
    vls(b, .5, .5, 0, dk(2.0)[1], 2.0, 4, 3); b.sym(s => vls(b, .22, 1.6, s * .64, fb, -1.0, 6, 1));
    for (const [z, n] of [[3.45, ''], [2.55, '2']]) {
      b.part('turret' + n, [0, fb, z]);
      house(b, plan(.62, .7, z, .25, .05), plan(.42, .55, z - .04, .18, .04), fb, fb + .3, dark2);
      b.part(n ? 'barrel2' : 'barrel', [0, fb + .18, z + .3], 'turret' + n);
      b.lathe([[.06, 0], [.05, .9], [.06, .95], [.045, 1.3]], 0, fb + .18, z + .25, METAL, { seg: 8 });
    }
    b.meta.muzzle = [0, fb + .18, 4.8]; b.meta.recoil = .1; b.part('body');
    helodeck(b, fb, -4.4, 1.5, 1.6); marks(b, dk, 3.0, 1000); ensign(b, 0, fb + 1.6, -1.6, .5);
  },
  /* Virginia attack submarine: only the back, the sail and the rudder show above water */
  virginia(b, f) {
    const L = 9, R = .55, dark = [0x22262a, 0, 0, .2, 0, .45];
    b.lathe([[.001, -L / 2], [R * .35, -L / 2 + .25], [R * .8, -L / 2 + 1.5], [R, -L / 2 + 2.8], [R, L / 2 - 1.8], [R * .86, L / 2 - .9], [R * .55, L / 2 - .3], [.001, L / 2]], 0, -.36, 0, dark, { seg: 22 });
    house(b, [[.16, -.65], [.16, .45], [.06, .7], [-.06, .7], [-.16, .45], [-.16, -.65]], [[.13, -.55], [.13, .35], [.05, .55], [-.05, .55], [-.13, .35], [-.13, -.55]], .0, .95, dark, { z: 1.9 });
    b.sym(s => b.box(.5, .025, .18, s * .32, .62, 2.1, dark, { rz: s * .04 }));
    b.box(.025, .5, .5, 0, -.05, -3.75, dark, { rx: .15 }); b.sym(s => b.box(.4, .025, .3, s * .24, -.25, -3.8, dark));
    b.cyl(.02, .5, -.04, 1.15, 2.0, METAL, { seg: 5 }); b.cyl(.03, .4, .05, 1.1, 1.8, METAL, { seg: 5 }); b.box(.06, .08, .14, .05, 1.32, 1.8, BLACK);
    b.box(.16, .04, .55, 0, .96, 1.95, TEAMC); for (let i = 0; i < 6; i++) b.box(.16, .006, .14, 0, .19, .3 - i * .2, [0x2c3034, 0, 0, .2, 0, .5]);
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
    marks(b, dk, 1.3, 31); ensign(b, 0, fb + .92, -.75, .4);
  },
  /* Type 022 Houbei: wave-piercing catamaran in sea-green camouflage, angular superstructure, AK-630 forward, YJ-83 canisters aft */
  houbei(b, f) {
    const c1 = [0x4f6c6a, 0, 0, .2, 0, .6], c2 = [0x6e8a7e, 0, 0, .2, 0, .6], c3 = [0x34484a, 0, 0, .2, 0, .6], L = 4.6, fb = .46;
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
  },
  /* Type 055 Renhai: flush deck with a sharp flare, 130 mm forward, 64 cells, the integrated mast with four flat arrays, big funnel, hangar and flight deck */
  renhai(b, f) {
    const [p, p2] = NAVY[f], L = 12, B = 1.75, fb = .5;
    const dk = hull(b, L, B, fb, .55, p, { edge: p2 });
    gun(b, 0, dk(4.4)[1], 4.35, .32, 1.2, p2);
    vls(b, .9, 1.4, 0, dk(3.1)[1] - .01, 3.1, 8, 6);
    const y0 = fb + .02;
    house(b, plan(1.3, 2.6, 1.0, .5, .1), plan(1.0, 2.2, .9, .38, .06), y0, y0 + .8, p);
    house(b, plan(1.0, 2.2, .9, .38, .06), plan(.66, 1.3, .85, .26, .04), y0 + .8, y0 + 1.5, p2);
    house(b, plan(.66, 1.3, .85, .26, .04), plan(.34, .62, .85, .12, .02), y0 + 1.5, y0 + 2.4, p2);
    panes(b, .66, y0 + .7, 2.05, 7, .5, .1);
    b.sym(s => { array(b, s * .3, y0 + 1.25, 1.55, .3, s * .5, -.3); array(b, s * .34, y0 + 1.2, .25, .3, s * 2.6, -.3); array(b, s * .18, y0 + 2.0, 1.12, .18, s * .5, -.3); });
    b.sph(.14, 0, y0 + 2.5, .85, WHITE, { seg: 12 }); b.cyl(.02, .5, 0, y0 + 2.75, .85, METAL, { seg: 4 }); ensign(b, .12, y0 + 2.2, .7, .5);
    ciws(b, 0, y0 + .8, 2.15, p2);
    house(b, plan(1.1, 1.9, -1.3, .15, .15), plan(1.0, 1.8, -1.3, .12, .12), y0, y0 + .5, p);
    house(b, plan(.62, 1.05, -1.25, .25, .1), plan(.48, .82, -1.35, .18, .08), y0 + .5, y0 + 1.25, p2); b.box(.4, .03, .65, 0, y0 + 1.26, -1.35, BLACK);
    b.sym(s => { boat(b, s * .66, y0 + .12, -1.2); rafts(b, s * .6, y0 + .5, -2.5, 4); });
    canisters(b, .22, y0 + .5, -1.95, 2, .45, .06, p2, .2);
    vls(b, .9, 1.0, 0, dk(-2.9)[1] - .01, -2.9, 4, 6);
    house(b, plan(1.4, 1.3, -4.0, .05, 0), plan(1.34, 1.25, -4.0, .04, 0), fb - .02, fb + .6, p);
    ciws(b, 0, fb + .6, -3.6, p2, PI);
    helodeck(b, fb, -5.15, 1.3, 1.2);
    marks(b, dk, 3.4, 101);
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
    marks(b, dk, 1.6, 52); ensign(b, 0, fb, -3.3, .45);
    b.meta.muzzle = [0, y0 + .7, -.5];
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
  const f = F[def.f], b = new MB(f.dark, 1.2), o = def.mo || {};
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
