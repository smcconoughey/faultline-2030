/* Ships, boats and naval yards for the Rust desktop game (rust/data/naval.json).
   Exported by tools/rust-geo-entry.js; the browser game has no navy.
   Model frame: +z is the bow, y = 0 is the waterline (the desktop floats hulls there). */
import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';
import { F } from '../data.js';
import { SKIN, RUB, STEEL } from './common.js';

/* naval paints: [hex, team, camo, metal, emissive, rough] */
const HAZE = [0x8d959c, 0, 0, .25, 0, .58], HAZE2 = [0x7b838a, 0, 0, .25, 0, .6], DECK = [0x4a4e53, 0, 0, .1, 0, .9];
const BLUE = [0x7f8c94, 0, 0, .25, 0, .58], RUSTY = [0x6e4a34, 0, 0, .2, 0, .85], FOUL = [0x7a2f2a, 0, 0, .05, 0, .8];
const WOOD = [0x8a6a44, 0, 0, 0, 0, .9], WOOD2 = [0x5e4630, 0, 0, 0, 0, .92], WHITE = [0xe8e6df, 0, 0, .05, 0, .55], TEAL = [0x2f8a8c, 0, 0, .05, 0, .6];
const GLASS = 'g', BLACK = 'k', METAL = 'm', TEAMC = 't';
const NAVY = { coalition: [HAZE, HAZE2], meridian: [BLUE, HAZE2], ashfall: [WHITE, TEAL] };

/* hull lofted from stern to bow: L length, B beam, fb freeboard, dr draft; o.tumble leans the sides in (Zumwalt), o.sheer lifts the bow */
function hull(b, L, B, fb, dr, col, o = {}) {
  const sec = (w, top, keel, k = 0) => {
    const t = o.tumble ? -.22 : .1;
    return [[w * (1 - t * .3), top], [w, top * .45], [w * .96, 0], [w * .72, -keel * .55], [w * .18, -keel], [-w * .18, -keel], [-w * .72, -keel * .55], [-w * .96, 0], [-w, top * .45], [-w * (1 - t * .3), top]].map(q => [q[0], q[1] + k]);
  };
  const h = B / 2, sh = o.sheer ?? .25;
  const st = [
    { at: -L / 2, pts: sec(h * (o.transom ?? .86), fb, dr * .6) },
    { at: -L * .3, pts: sec(h, fb, dr * .9) },
    { at: L * .1, pts: sec(h, fb + sh * .2, dr) },
    { at: L * .32, pts: sec(h * .78, fb + sh * .55, dr * .85) },
    { at: L * .45, pts: sec(h * .36, fb + sh * .85, dr * .5) },
    { at: L / 2, pts: sec(h * .04, fb + sh, dr * .12) },
  ];
  b.loft(st, 0, 0, 0, col, { crease: .55 });
  /* boot topping and anti-fouling below the waterline */
  b.loft(st.map(s => ({ at: s.at * .995, pts: s.pts.map(q => [q[0] * 1.004, Math.min(q[1], -.02)]) })), 0, 0, 0, FOUL, { crease: .55 });
  /* deck */
  const dk = st.map(s => ({ at: s.at * .985, pts: [[s.pts[0][0] * .96, s.pts[0][1] + .025], [s.pts[9][0] * .96, s.pts[9][1] + .025], [s.pts[9][0] * .96, s.pts[9][1] - .06], [s.pts[0][0] * .96, s.pts[0][1] - .06]] }));
  b.loft(dk, 0, 0, 0, o.deck || DECK, { crease: .9 });
  return st;
}
/* team stripe along both sides near the bow, the hull number and an ensign on the mast */
function marks(b, L, B, fb, x0 = 0) {
  b.sym(s => b.box(.03, .12, L * .16, s * (B / 2 * .93 + x0), fb * .62, L * .3, TEAMC, { ry: -s * .12 }));
}
function ensign(b, x, y, z) { b.cyl(.015, .5, x, y + .25, z, METAL, { seg: 4 }); b.box(.02, .2, .32, x, y + .4, z - .17, TEAMC); }
/* gun mount on the turret part: house, barrel along +z */
function mount(b, x, y, z, r, len, col, o = {}) {
  b.part(o.part || 'turret', [x, y, z]);
  b.lathe([[r * .2, 0], [r, 0], [r * .96, r * .7], [r * .55, r * 1.05], [.001, r * 1.1]], x, y, z - r * .1, col, { axis: 'y', seg: 14, crease: .7 });
  b.box(r * 1.6, r * .7, r * 1.5, x, y + r * .4, z, col, { bevel: r * .15 });
  b.part(o.bpart || 'barrel', [x, y + r * .45, z + r * .5], o.part || 'turret');
  b.lathe([[r * .16, 0], [r * .13, len * .7], [r * .11, len]], x, y + r * .45, z + r * .5, METAL, { seg: 10 });
  b.meta.muzzle = [x, y + r * .45, z + r * .5 + len]; b.meta.recoil = .12;
  b.part('body');
}
/* Phalanx-style close-in weapon: pedestal, white radome, gatling */
function ciws(b, x, y, z, col) {
  b.cyl(.16, .22, x, y + .11, z, col, { seg: 10 }); b.cyl(.15, .32, x, y + .38, z, WHITE, { seg: 12 }); b.sph(.15, x, y + .54, z, WHITE, { half: 1, seg: 12 });
  b.cyl(.05, .42, x, y + .3, z + .26, METAL, { rx: HP, seg: 8 });
}
function vls(b, w, l, x, y, z, col, n = 4, m = 2) {
  b.box(w, .06, l, x, y + .03, z, col);
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) b.box(w / m * .8, .02, l / n * .8, x - w / 2 + w / m * (j + .5), y + .065, z - l / 2 + l / n * (i + .5), BLACK);
}
function mast(b, x, y, z, h, col) {
  b.cyl(.06, h, x, y + h / 2, z, col, { seg: 6, rt: .6 }); b.box(.7, .04, .04, x, y + h * .72, z, col); b.box(.45, .04, .04, x, y + h * .88, z, col);
  for (const s of [-1, 1]) b.cyl(.015, .25, x + s * .3, y + h * .72 + .12, z, METAL, { seg: 4 });
}
function radar(b, x, y, z, w, col) {
  b.part('radar', [x, y, z]);
  b.cyl(.04, .12, x, y + .06, z, METAL, { seg: 6 }); b.box(w, .14, .06, x, y + .18, z, col); b.box(w * .9, .04, .12, x, y + .14, z, col);
  b.part('body');
}
function boatWake(b, L) { b.meta.wake = L; }

/* ----------------------------------------------------------------- ships */
const SHIPS = {
  /* Mark VI patrol boat: planing hull, pilothouse, 25 mm on the bow */
  mkvi(b, f) {
    const [p, p2] = NAVY[f], L = 4.2, B = 1.0, fb = .42;
    hull(b, L, B, fb, .3, p, { sheer: .2, transom: .92 });
    b.extUp([[-.38, -.7], [.38, -.7], [.36, .45], [.2, .72], [-.2, .72], [-.36, .45]], .52, 0, fb, -.2, p2, { bevel: .04 });
    b.box(.7, .1, 1.0, 0, fb + .56, -.1, p, { bevel: .03 });
    b.sym(s => b.box(.02, .18, .38, s * .37, fb + .36, .3, GLASS, { ry: -s * .32 })); b.box(.5, .17, .02, 0, fb + .37, .5, GLASS, { rx: .3 });
    mast(b, 0, fb + .6, -.3, .7, p2); radar(b, 0, fb + 1.12, -.3, .5, p2);
    b.box(.6, .3, .5, 0, fb + .15, -1.3, p2, { bevel: .04 }); marks(b, L, B, fb); ensign(b, 0, fb + .15, -2.0);
    mount(b, 0, fb, 1.25, .2, .9, p);
    b.part('body'); b.sym(s => b.box(.05, .1, .3, s * .3, fb + .1, -1.8, METAL));
    boatWake(b, L);
  },
  /* Arleigh Burke: flared bow, VLS fore and aft, faceted SPY superstructure, 5-inch gun, two Phalanx, funnels, helo deck */
  burke(b, f) {
    const [p, p2] = NAVY[f], L = 10.5, B = 1.6, fb = .6;
    hull(b, L, B, fb, .55, p, { sheer: .3 });
    vls(b, .8, 1.0, 0, fb, 2.9, p2, 6, 4); vls(b, .8, 1.3, 0, fb, -2.6, p2, 8, 4);
    /* bridge block with the four SPY-1 faces */
    b.extUp([[-.62, -1.3], [.62, -1.3], [.62, .7], [.42, 1.1], [-.42, 1.1], [-.62, .7]], .9, 0, fb, 1.0, p, { bevel: .05 });
    b.extUp([[-.48, -.6], [.48, -.6], [.48, .4], [.3, .7], [-.3, .7], [-.48, .4]], .55, 0, fb + .9, 1.25, p2, { bevel: .04 });
    b.sym(s => b.box(.03, .3, .3, s * .5, fb + 1.2, 1.55, [0x55606a, 0, 0, .3, 0, .4], { ry: -s * .45 }));
    b.box(.62, .12, .02, 0, fb + 1.3, 1.92, GLASS);
    mast(b, 0, fb + 1.45, .9, 1.5, p2); radar(b, 0, fb + 2.7, .9, .55, p2); ensign(b, 0, fb + 2.4, .8);
    /* funnels and midships */
    b.box(1.0, .6, 1.9, 0, fb + .3, -.9, p, { bevel: .05 });
    for (const z of [-.3, -1.5]) { b.box(.5, .55, .55, 0, fb + .85, z, p2, { bevel: .06 }); b.box(.42, .06, .45, 0, fb + 1.13, z, BLACK); }
    b.box(1.2, .5, 1.0, 0, fb + .25, -3.6, p, { bevel: .05 }); b.box(1.3, .03, 1.4, 0, fb + .03, -4.6, [0x3a3e42, 0, 0, 0, 0, .9]);
    b.box(.06, .01, 1.0, 0, fb + .05, -4.6, WHITE); b.box(.8, .01, .06, 0, fb + .05, -4.6, WHITE);
    ciws(b, 0, fb + .9, 1.8, p2); ciws(b, 0, fb + .5, -3.45, p2);
    marks(b, L, B, fb);
    mount(b, 0, fb, 3.9, .32, 1.3, p);
    boatWake(b, L);
  },
  /* Zumwalt: wave-piercing tumblehome, one big faceted deckhouse, two 155 mm AGS forward */
  zumwalt(b, f) {
    const [p, p2] = NAVY[f], L = 11.5, B = 1.8, fb = .55;
    hull(b, L, B, fb, .6, p2, { tumble: 1, sheer: -.1 });
    b.extUp([[-.7, -2.4], [.7, -2.4], [.66, .6], [.38, 1.3], [-.38, 1.3], [-.66, .6]], 1.0, 0, fb, -.2, p2, { bevel: .03 });
    b.extUp([[-.5, -1.2], [.5, -1.2], [.42, .3], [.2, .8], [-.2, .8], [-.42, .3]], .75, 0, fb + 1.0, .1, p2, { bevel: .03 });
    b.box(.5, .08, .02, 0, fb + 1.45, .88, GLASS);
    vls(b, .6, .6, 0, fb, 2.0, p2, 4, 3);
    b.box(1.3, .03, 1.6, 0, fb + .03, -4.3, [0x3a3e42, 0, 0, 0, 0, .9]); b.box(.06, .01, 1.2, 0, fb + .05, -4.3, WHITE);
    marks(b, L, B, fb, -.06); ensign(b, 0, fb + 1.75, -.4);
    for (const [z, n] of [[3.5, ''], [2.6, '2']]) {
      b.part('turret' + n, [0, fb, z]);
      b.extUp([[-.34, -.3], [.34, -.3], [.3, .25], [.12, .42], [-.12, .42], [-.3, .25]], .3, 0, fb, z, p2, { bevel: .03 });
      b.cyl(.06, 1.3, 0, fb + .2, z + .95, METAL, { rx: HP, seg: 8 });
    }
    b.meta.muzzle = [0, fb + .2, 4.95]; b.part('body');
    boatWake(b, L);
  },
  /* Virginia attack submarine: only the back, the sail and the rudder show above water */
  virginia(b, f) {
    const L = 9, R = .55, dark = [0x24282c, 0, 0, .2, 0, .5];
    b.lathe([[.001, -L / 2], [R * .4, -L / 2 + .2], [R * .85, -L / 2 + 1.4], [R, -L / 2 + 2.6], [R, L / 2 - 1.6], [R * .8, L / 2 - .7], [R * .4, L / 2 - .15], [.001, L / 2]].map(q => [q[0], q[1]]), 0, -.38, 0, dark, { seg: 18 });
    b.extUp([[-.16, -.55], [.16, -.55], [.16, .45], [.08, .62], [-.08, .62], [-.16, .45]], .85, 0, .05, 1.8, dark, { bevel: .05 });
    b.sym(s => b.box(.45, .03, .16, s * .3, .55, 2.05, dark));
    b.box(.03, .6, .5, 0, .0, -4.1, dark); b.box(.8, .03, .4, 0, -.2, -4.1, dark);
    b.cyl(.025, .45, 0, 1.05, 1.95, METAL, { seg: 5 }); b.cyl(.03, .35, .06, 1.0, 1.75, METAL, { seg: 5 });
    b.box(.18, .05, .6, 0, .9, 1.9, TEAMC);
    b.meta.sub = 1; boatWake(b, 3);
  },

  /* Maritime militia trawler: high bow, wheelhouse aft of midships, gantry and nets, a deck gun on the bow */
  trawler(b, f) {
    const hullC = [0x4f6a7a, 0, 0, .15, 0, .75], L = 5.2, B = 1.3, fb = .55;
    hull(b, L, B, fb, .5, hullC, { sheer: .45, transom: .9, deck: [0x6a5a48, 0, 0, 0, 0, .92] });
    b.extUp([[-.48, -.5], [.48, -.5], [.48, .45], [-.48, .45]], .75, 0, fb, -.3, WHITE, { bevel: .04 });
    b.box(1.0, .1, 1.05, 0, fb + .8, -.3, [0xc8c4b8, 0, 0, 0, 0, .7]); b.box(.9, .16, .02, 0, fb + .6, .16, GLASS);
    mast(b, 0, fb + .85, -.2, .9, WHITE); radar(b, 0, fb + 1.6, -.2, .4, [0x30302e, 0, 0, .2, 0, .6]);
    b.sym(s => { b.cyl(.04, 1.2, s * .5, fb + .6, -1.8, RUSTY, { seg: 6 }); }); b.box(1.04, .06, .06, 0, fb + 1.2, -1.8, RUSTY);
    b.cyl(.35, .7, 0, fb + .32, -1.6, [0x3c5a40, 0, 0, 0, 0, .95], { rz: HP, seg: 10 });
    b.box(.4, .45, .4, 0, fb + .25, -.95, RUSTY); b.box(.16, .4, .16, 0, fb + .9, -.6, BLACK);
    b.sym(s => b.box(.03, .14, .8, s * .63, fb * .7, 1.0, TEAMC));
    ensign(b, 0, fb + .85, -.7);
    mount(b, 0, fb + .1, 1.6, .16, .7, [0x4a5a3a, 0, 0, .2, 0, .7]);
    boatWake(b, L);
  },
  /* Type 022 Houbei: wave-piercing catamaran, angular superstructure, missile canisters aft */
  houbei(b, f) {
    const cam = [0x51686e, 0, 0, .2, 0, .6], L = 4.6, fb = .5;
    b.sym(s => { b.loft([{ at: -L / 2, pts: S.rr(.32, .7, .06, .1, 0) }, { at: L * .2, pts: S.rr(.3, .7, .06, .1, 0) }, { at: L / 2, pts: S.rr(.04, .3, .02, .28, 0) }], s * .55, -.1, 0, cam, { crease: .6 }); b.loft([{ at: -L / 2, pts: S.rr(.3, .2, .04, -.15, 0) }, { at: L / 2 - .3, pts: S.rr(.2, .15, .03, -.12, 0) }], s * .55, 0, 0, FOUL); });
    b.extUp([[-.75, -L / 2 + .1], [.75, -L / 2 + .1], [.75, 1.2], [.2, 2.0], [-.2, 2.0], [-.75, 1.2]], .2, 0, fb - .05, 0, cam, { bevel: .03 });
    b.extUp([[-.5, -1.3], [.5, -1.3], [.5, .5], [.15, 1.0], [-.15, 1.0], [-.5, .5]], .5, 0, fb + .15, 0, cam, { bevel: .03 });
    b.box(.6, .1, .02, 0, fb + .5, .9, GLASS, { rx: .5 }); mast(b, 0, fb + .65, -.1, .5, cam);
    b.sym(s => { for (const z of [-1.0, -1.6]) b.box(.3, .26, .9, s * .32, fb + .3, z, [0x3d4a4e, 0, 0, .3, 0, .6], { rx: -.12, bevel: .04 }); b.box(.03, .14, .7, s * .77, fb, .4, TEAMC); });
    b.cyl(.09, .25, 0, fb + .3, 1.35, METAL, { seg: 8 }); ensign(b, 0, fb + .6, -.3);
    b.part('turret', [0, fb + .65, -.1]); b.part('body'); b.meta.muzzle = [0, fb + .5, -1.2];
    boatWake(b, L);
  },
  /* Type 055 Renhai: big flush deck, integrated mast with flat radar faces, 130 mm forward, 112 cells */
  renhai(b, f) {
    const [p, p2] = NAVY[f], L = 12, B = 1.8, fb = .65;
    hull(b, L, B, fb, .6, p, { sheer: .3 });
    vls(b, 1.0, 1.4, 0, fb, 3.0, p2, 8, 6); vls(b, 1.0, 1.6, 0, fb, -2.8, p2, 8, 6);
    b.extUp([[-.72, -1.6], [.72, -1.6], [.72, .8], [.45, 1.25], [-.45, 1.25], [-.72, .8]], 1.0, 0, fb, 1.0, p, { bevel: .05 });
    b.extUp([[-.44, -.5], [.44, -.5], [.44, .3], [.25, .55], [-.25, .55], [-.44, .3]], 1.3, 0, fb + 1.0, 1.15, p2, { bevel: .04 });
    b.sym(s => b.box(.03, .36, .4, s * .45, fb + 1.7, 1.15, [0x55606a, 0, 0, .3, 0, .4], { ry: s * .0 }));
    b.box(.4, .36, .03, 0, fb + 1.7, 1.72, [0x55606a, 0, 0, .3, 0, .4]); b.box(.7, .12, .02, 0, fb + 1.0, 2.28, GLASS);
    b.cyl(.08, .6, 0, fb + 2.6, 1.15, p2, { seg: 8 }); ensign(b, 0, fb + 2.4, 1.0);
    b.box(.9, .7, .9, 0, fb + .35, -.9, p, { bevel: .06 }); b.box(.6, .7, .7, 0, fb + .9, -.9, p2, { bevel: .08 }); b.box(.5, .06, .6, 0, fb + 1.26, -.9, BLACK);
    b.box(1.4, .55, 1.2, 0, fb + .28, -4.0, p, { bevel: .05 }); b.box(1.4, .03, 1.2, 0, fb + .03, -5.2, [0x3a3e42, 0, 0, 0, 0, .9]);
    ciws(b, 0, fb + 1.0, 2.0, p2); ciws(b, 0, fb + .55, -3.6, p2);
    marks(b, L, B, fb);
    mount(b, 0, fb, 4.4, .36, 1.4, p);
    boatWake(b, L);
  },
  /* Buyan-M: short river-sea corvette, 100 mm forward, the Kalibr VLS behind the bridge */
  buyan(b, f) {
    const [p, p2] = NAVY[f], L = 6.8, B = 1.3, fb = .5;
    hull(b, L, B, fb, .4, p, { sheer: .25 });
    b.extUp([[-.55, -1.6], [.55, -1.6], [.55, .5], [.35, .9], [-.35, .9], [-.55, .5]], .8, 0, fb, .4, p, { bevel: .05 });
    b.extUp([[-.36, -.4], [.36, -.4], [.36, .3], [.2, .5], [-.2, .5], [-.36, .3]], .4, 0, fb + .8, .8, p2, { bevel: .04 });
    b.box(.5, .1, .02, 0, fb + 1.05, 1.29, GLASS); mast(b, 0, fb + 1.2, .6, 1.1, p2); radar(b, 0, fb + 2.1, .6, .45, p2); ensign(b, 0, fb + 1.9, .5);
    vls(b, .7, .7, 0, fb + .8, -.6, p2, 2, 4);
    b.box(.7, .45, .8, 0, fb + .22, -2.3, p, { bevel: .05 }); ciws(b, 0, fb + .45, -2.4, p2);
    marks(b, L, B, fb);
    mount(b, 0, fb, 2.3, .26, .85, p);
    b.meta.muzzle = [0, fb + 1.0, -.6];
    boatWake(b, L);
  },

  /* Pirate skiff: open fibreglass boat, two outboards, a PKM on the bow, ladders and fuel drums */
  skiff(b, f) {
    const L = 2.6, B = .72, fb = .3;
    hull(b, L, B, fb, .16, [0xe0e4dc, 0, 0, .05, 0, .6], { sheer: .12, transom: .9, deck: [0x7a6a58, 0, 0, 0, 0, .9] });
    b.sym(s => b.box(.02, .07, L * .75, s * .35, fb - .05, 0, [0x2a7fb0, 0, 0, 0, 0, .6]));
    b.sym(s => { b.box(.12, .32, .14, s * .16, fb + .05, -1.35, BLACK); b.box(.1, .1, .1, s * .16, fb + .26, -1.32, [0xd8d8d8, 0, 0, 0, 0, .5]); });
    b.cyl(.1, .22, -.15, fb + .1, -.5, [0x2f5f9f, 0, 0, 0, 0, .7], { seg: 8 }); b.cyl(.1, .22, .12, fb + .1, -.75, [0xb03a2a, 0, 0, 0, 0, .7], { seg: 8 });
    b.box(.06, .04, 1.3, .25, fb + .14, 0, WOOD, { rz: .2 }); for (let i = 0; i < 6; i++) b.box(.2, .02, .03, .2, fb + .16, -.6 + i * .24, WOOD);
    /* crew */
    for (const [x, z] of [[-.12, .3], [.15, -.9]]) { b.rbox(.2, .3, .14, x, fb + .25, z, [0x5a4a3a, 0, 0, 0, 0, .9], { r: .05 }); b.sph(.07, x, fb + .47, z, SKIN, { seg: 8 }); b.sph(.08, x, fb + .5, z, [0x8a2a2a, 0, 0, 0, 0, .9], { half: 1, seg: 8 }); }
    b.part('turret', [0, fb, .85]); b.box(.08, .1, .45, 0, fb + .25, .95, BLACK); b.cyl(.015, .3, 0, fb + .28, 1.25, METAL, { rx: HP, seg: 5 }); b.box(.02, .12, .02, 0, fb + .14, .85, METAL);
    b.meta.muzzle = [0, fb + .28, 1.42]; b.part('body');
    boatWake(b, L);
  },
  /* Dhow: wooden hull, raked stem, deckhouse aft; gun 'zu' (twin 23 mm) or 'grad' (rocket box) */
  dhow(b, f, o) {
    const L = 5.2, B = 1.4, fb = .55;
    hull(b, L, B, fb, .45, WOOD, { sheer: .4, transom: .8, deck: WOOD2 });
    b.sym(s => b.box(.03, .08, L * .8, s * .66, fb - .08, 0, TEAL));
    b.box(.9, .5, 1.0, 0, fb + .25, -1.6, WHITE, { bevel: .03 }); b.box(1.0, .05, 1.1, 0, fb + .52, -1.6, WOOD2); b.box(.8, .12, .02, 0, fb + .38, -1.09, GLASS);
    b.cyl(.04, 2.2, 0, fb + 1.1, .6, WOOD2, { seg: 6 }); b.cyl(.025, 2.0, .3, fb + 1.6, .2, WOOD2, { rz: 1.1, seg: 5 });
    b.box(.03, .2, .7, .66, fb * .6, 1.4, TEAMC); b.box(.03, .2, .7, -.66, fb * .6, 1.4, TEAMC);
    b.cyl(.12, .2, .35, fb + .1, -.6, [0x3060a0, 0, 0, 0, 0, .8], { seg: 8 }); b.box(.4, .2, .3, -.3, fb + .1, -.5, [0x8a7a5a, 0, 0, 0, 0, .9]);
    if (o.gun === 'grad') {
      b.part('turret', [0, fb + .05, -.2]);
      b.box(.6, .12, .6, 0, fb + .1, -.2, RUSTY);
      b.part('barrel', [0, fb + .3, -.2], 'turret');
      b.box(.7, .45, 1.3, 0, fb + .45, .05, [0x56603e, 0, 0, .1, 0, .8], { rx: -.35, bevel: .03 });
      for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) b.cyl(.05, .02, -.24 + j * .16, fb + .44 + i * .1 + .2, .72 + i * .04, BLACK, { rx: HP - .35, seg: 6 });
      b.meta.muzzle = [0, fb + .7, .7];
    } else {
      b.part('turret', [0, fb + .05, .8]);
      b.cyl(.28, .1, 0, fb + .1, .8, [0x56603e, 0, 0, .1, 0, .8], { seg: 10 }); b.box(.5, .25, .35, 0, fb + .28, .8, [0x56603e, 0, 0, .1, 0, .8]);
      b.part('barrel', [0, fb + .4, .8], 'turret');
      b.sym(s => b.cyl(.025, .9, s * .1, fb + .4, 1.25, METAL, { rx: HP, seg: 6 }));
      b.meta.muzzle = [0, fb + .4, 1.7];
    }
    b.part('body');
    ensign(b, 0, fb + .55, -1.9);
    boatWake(b, L);
  },
  /* Explosive drone boat: low black jet-ski hull, a bulge of charge, a mast with antennas */
  dboat(b, f) {
    const L = 2.2, fb = .2;
    hull(b, L, .55, fb, .14, [0x2c3236, 0, 0, .2, 0, .7], { sheer: .08, transom: .9, deck: [0x3a4246, 0, 0, .2, 0, .7] });
    b.rbox(.38, .18, .9, 0, fb + .08, .2, [0x4a5a48, 0, 0, .1, 0, .8], { r: .06 }); b.box(.3, .04, .3, 0, fb + .2, .55, [0xd04020, 0, 0, 0, .2, .6]);
    b.cyl(.012, .45, 0, fb + .3, -.6, METAL, { seg: 4 }); b.box(.12, .03, .03, 0, fb + .52, -.6, METAL); b.sph(.05, .1, fb + .2, -.3, [0xddddcc, 0, 0, 0, 0, .5], { seg: 8 });
    b.box(.02, .06, .5, .27, fb * .6, .3, TEAMC); b.box(.02, .06, .5, -.27, fb * .6, .3, TEAMC);
    boatWake(b, L);
  },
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
  const ash = fk === 'ashfall', mer = fk === 'meridian';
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
