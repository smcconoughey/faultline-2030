import { MB, surf } from './kit.js';
import { HP, TAU } from './util.js';
import { crew, held, mast as flagmast } from './units/flags.js';
import { kit, ring, cut, ngon, shade, sides, row, beam, spin, disc, archPane, pole } from './models_city.js';

/* ---------- the Panama Canal's own hardware, after Gatun, Miraflores and the two bridges ----------
   y up. Colours are the real ones: concrete black with rain and weed, rusty rubbing steel, yellow handrails, aluminium paint. */
const COPE = 0xa79e8b, CONC = 0x8d8472, PAVE = 0x8f8878, PAVE2 = 0x7b7466, WET = 0x5b5747, WEED = 0x3f432f, GRIME = 0x5e5748, DAMP = 0x7a7161, SEEP = 0x8a6c55, TURF = 0x64783f;
const RUST = 0x6b4530, RUST2 = 0x84583a, OILY = 0x4f473e, RAILS = 0x8b7d70, RACK = 0x231f1c, YEL = 0xc79a2e, YEL2 = 0x9c7a34, TIMB = 0x4b4034, IRON = 0x34383a, GALV = 0x9aa09f;
const WALL = 0xd3cfc3, WALL2 = 0xbdb8aa, TRIM = 0xe6e2d6, TILE = 0x94402e, NAVY = 0x3d5164, GLASS = 0x33434d;
surf([COPE, CONC, PAVE, PAVE2, WET, WEED, GRIME, DAMP, SEEP], 'concrete'); surf(TILE, 'tile'); surf([TIMB], 'wood');
const PYLON = 0xb3aea2, PYLON2 = 0x999487;
surf([PYLON, PYLON2], 'concrete');
const LIT = [0xffdc98, 0, 0, 0, .42, .4], LAMP = [0xffd49a, 0, 0, 0, .85, .4], RED = [0xff3a20, 0, 0, 0, .9, .4], GREEN = [0x3cff8a, 0, 0, 0, .8, .4], AMBER = [0xffa020, 0, 0, 0, .8, .4], PAINT = ['t', { surf: false }];

/* quads: lying (n1 is the edge towards the viewer) and upright */
const lay = (F, u0, u1, y, n0, n1, col, o) => F.poly([[u0, y, n1], [u1, y, n1], [u1, y, n0], [u0, y, n0]], col, o);
const up = (F, u0, u1, y0, y1, n, col, o) => F.poly([[u0, y0, n], [u1, y0, n], [u1, y1, n], [u0, y1, n]], col, o);
/* a bar lying along u: top and both sides */
const bar = (F, u0, u1, y, h, n, w, col, o) => { const a = n - w / 2, c = n + w / 2, t = y + h; F.polys([[[u0, t, c], [u1, t, c], [u1, t, a], [u0, t, a]], [[u0, y, c], [u1, y, c], [u1, t, c], [u0, t, c]], [[u1, y, a], [u0, y, a], [u0, t, a], [u1, t, a]]], col, o); };

/* turned shape in several colours, one per step of the profile */
const turned = (F, prof, u, n, m, cols) => cols.forEach((c, i) => spin(F, prof.slice(i, i + 2), u, n, m, c));

/* The kit darkens whatever is near y = 0. Things that hang below the quay are drawn LIFT higher and let down at the end. */
const LIFT = 10;
function hung(salt, grime, draw) {
  const b = new MB(0x3a3a3a, grime), K = kit(b, 0, salt); draw(b, K.G.sub(0, LIFT, 0), K.R);
  for (const l of b.parts.values()) for (const g of l) g.translate(0, -LIFT, 0);
  return b.build();
}
function stood(salt, grime, draw) { const b = new MB(0x3a3a3a, grime), K = kit(b, 0, salt); draw(b, K.G, K); return b.build(); }

/* ---------- walls ---------- */
const HL = 3.01, TRACK = .75, GAUGE = .72, DEEP = -8;
/* the water side of 6 m of wall: n = 0 is the face, `lad` where the ladder recess is */
function waterFace(F, R, lad) {
  const a = lad - .27, c = lad + .27, dp = -.32, bands = [[-.3, 0, COPE], [-1.75, -.3, CONC], [-4.9, -1.75, WET], [DEEP, -4.9, WEED]];
  for (const [y0, y1, col] of bands) {
    up(F, -HL, a, y0, y1, 0, col); up(F, c, HL, y0, y1, 0, col); up(F, a, c, y0, y1, dp, shade(col, .62));
    F.polys([[[a, y0, 0], [a, y0, dp], [a, y1, dp], [a, y1, 0]], [[c, y0, dp], [c, y0, 0], [c, y1, 0], [c, y1, dp]]], shade(col, .74));
  }
  for (let i = 0; i < 12; i++) { const y = -.42 - i * .42; F.polys([[[a, y, -.1], [c, y, -.1], [c, y + .06, -.1], [a, y + .06, -.1]], [[a, y + .06, -.1], [c, y + .06, -.1], [c, y + .06, -.17], [a, y + .06, -.17]]], RUST2); }
  /* uneven tide lines, rain and rust running down */
  const tide = (p, q, y, h, col) => { const n = Math.max(2, Math.round((q - p) / .55)), w = (q - p) / n, t = Array.from({ length: n + 1 }, () => y + h * R() ** 1.5); for (let i = 0; i < n; i++) F.poly([[p + i * w, y - .02, .02], [p + (i + 1) * w, y - .02, .02], [p + (i + 1) * w, t[i + 1], .02], [p + i * w, t[i], .02]], col); };
  const run = (u, y, h, w, col) => { if (u > a - .15 && u < c + .15) return; F.poly([[u - w * .3, y - h, .03], [u + w * .2, y - h, .03], [u + w / 2, y, .03], [u - w / 2, y, .03]], col); };
  for (const [p, q] of [[-HL, a], [c, HL]]) { tide(p, q, -1.75, .3, WET); tide(p, q, -4.9, .7, WEED); }
  for (let i = 0; i < 8; i++) { const u = -2.85 + i * .74 + R() * .35; run(u, -.03, .35 + R() * .3, .06 + R() * .1, i % 3 ? DAMP : SEEP); run(u + .25, -1.5, .5 + R() * 1.6, .05 + R() * .08, i % 3 ? GRIME : 0x5f4735); }
  /* rubbing strips: a channel of rusty steel, and under it timbers whose paint is worn off along the foot */
  for (const [p, q] of [[-HL, a], [c, HL]]) {
    F.trim(q - p, .2, .1, (p + q) / 2, -.74, RUST); up(F, p, q, -.67, -.61, .115, RUST2);
    const n = q - p > 2 ? 2 : 1, w = (q - p) / n; for (let i = 0; i < n; i++) { const u = p + (i + .5) * w, k = n === 2 && i ? YEL2 : YEL; F.trim(w - .08, .24, .13, u, -1.38, k); F.poly([[u - w / 2 + .04, -1.38, .145], [u + w / 2 - .04, -1.38, .145], [u + w / 2 - .04, -1.33 + R() * .1, .145], [u - w / 2 + .04, -1.33 + R() * .1, .145]], TIMB); }
  }
  up(F, HL - .06, HL, DEEP, -.02, .012, shade(WET, .7));
}
/* coping, running rails and the rack between them, from the edge inwards */
function track(F, R, lad) {
  const E = -1.24, a = lad - .27, c = lad + .27;
  lay(F, -HL, a, 0, -.3, 0, COPE); lay(F, c, HL, 0, -.3, 0, COPE); F.poly([[a, -.02, 0], [c, -.02, 0], [c, -.02, -.3], [a, -.02, -.3]], shade(WET, .55));
  bar(F, -HL, a, 0, .035, -.03, .07, RUST); bar(F, c, HL, 0, .035, -.03, .07, RUST); lay(F, a - .14, a, .02, -.3, -.07, YEL2); lay(F, c, c + .14, .02, -.3, -.07, YEL2);
  for (let i = 0; i < 4; i++) { const u = -2.6 + i * 1.5 + R() * .5; if (u > a - .4 && u < c + .1) continue; F.poly([[u, .015, -.07], [u + .3 + R() * .3, .015, -.07], [u + .25, .015, -.2 - R() * .08], [u + .08, .015, -.16]], GRIME); }
  lay(F, -HL, HL, 0, E, -.3, OILY); for (const g of [-1, 1]) { bar(F, -HL, HL, 0, .05, -TRACK + g * GAUGE / 2, .075, RAILS, { metal: .5, rough: .5 }); lay(F, -HL, HL, .015, -TRACK + g * GAUGE / 2 - .09, -TRACK + g * GAUGE / 2 + .09, RACK); }
  lay(F, -HL, HL, .02, -TRACK - .14, -TRACK + .14, RACK); for (const g of [-1, 1]) bar(F, -HL, HL, 0, .055, -TRACK + g * .15, .04, RAILS, { metal: .4 });
  for (let i = 0; i < 20; i++) lay(F, -2.91 + i * .3, -2.78 + i * .3, .045, -TRACK - .13, -TRACK + .13, RUST2);
}
/* Origin: middle of the top edge of the water face, which looks along +z. x -3..3, y -8..0 (railing to .78), paved back to z -2.4. */
function lockWall() {
  return hung(201, 9, (b, G, R) => {
    const lad = -1.55; waterFace(G, R, lad); track(G, R, lad);
    up(G.sub(0, 0, -2.4, Math.PI), -HL, HL, DEEP, 0, 0, CONC); for (const g of [-1, 1]) up(G.sub(g * HL, 0, -1.2, g * HP), -1.2, 1.2, DEEP, 0, 0, CONC);
    lay(G, -HL, HL, 0, -2.4, -1.24, PAVE); lay(G, -HL, HL, .015, -1.42, -1.36, YEL2); for (const u of [-1.5, .5, 2.5]) lay(G, u - .02, u + .02, .015, -2.4, -1.24, GRIME); lay(G, -.2, .9, .015, -2.1, -1.6, PAVE2); lay(G, .1, .6, .025, -1.98, -1.72, IRON);
    G.poly([[-2.7, .015, -1.5], [-1.9, .015, -1.62], [-2.1, .015, -2.0], [-2.8, .015, -1.9]], PAVE2); G.poly([[1.2, .015, -1.9], [2.2, .015, -1.7], [2.3, .015, -2.2], [1.5, .015, -2.3]], PAVE2);
    bar(G, -HL, HL, 0, .1, -2.33, .14, COPE); for (const u of [-2.25, -.75, .75, 2.25]) G.prism(ring(.07, .07, u, -2.33), .1, .76, GALV, { top: null }); for (const y of [.42, .76]) G.rod([-HL, y, -2.33], [HL, y, -2.33], .032, GALV, { seg: 4 });
  });
}
/* the canal's old lamp: cast foot, fluted post, a crook that carries one opal globe under an enamel cap; the head hangs over +z */
function lampPost(b, G, h = 7) {
  const C = 0x6f7672, D = 0x565c59;
  G.prism(ngon(.36, 6), 0, .16, COPE); turned(G, [[.27, .16], [.24, .44], [.15, .56], [.15, .98], [.19, 1.02], [.1, 1.12]], 0, 0, 6, [C, C, D, C, D]); pole(G, .1, h - 1.75, 0, 1.1, 0, C, 8, .062); spin(G, [[.1, h - 2.3], [.12, h - 2.2], [.07, h - 2.1]], 0, 0, 6, D);
  b.tube([[0, h - .7, 0], [0, h - .28, .02], [0, h - .03, .3], [0, h - .06, .66], [0, h - .3, .82]].map(p => G.P(...p)), .045, C, { n: 6, seg: 4 }); beam(G, [0, h - .95, .05], [0, h - .14, .5], .04, D);
  const S = G.sub(0, h, .82); turned(S, [[.31, -.6], [.29, -.52], [.09, -.38], [.07, -.26]], 0, 0, 8, [TRIM, C, D]); spin(S, [[.06, -1.12], [.23, -1.02], [.27, -.84], [.2, -.58]], 0, 0, 8, LAMP);
}
/* Origin: middle of the pier's top. x -3..3, z -2.5..2.5, y -8..0; part `lamp` stands in the middle. */
function lockPier() {
  return hung(202, 9, (b, G, R) => {
    for (const [z, th, lad] of [[2.5, 0, 1.6], [-2.5, Math.PI, 1.6]]) { const F = G.sub(0, 0, z, th); waterFace(F, R, lad); track(F, R, lad); }
    for (const g of [-1, 1]) up(G.sub(g * HL, 0, 0, g * HP), -2.5, 2.5, DEEP, 0, 0, CONC);
    lay(G, -HL, HL, 0, -1.27, 1.27, PAVE); lay(G, -.03, .03, .012, -1.05, 1.05, GRIME); lay(G, 1.1, 1.9, .025, -.28, .28, PAVE2); lay(G, 1.25, 1.75, .035, -.18, .18, IRON);
    /* grass either side of a worn path, the edges meeting those of the next segment */
    for (const g of [-1, 1]) { lay(G, -HL, HL, .015, g * 1.17 - .03, g * 1.17 + .03, YEL2); const e = [.42, .5, .38, .55, .4, .47, .42].map(v => v + (R() - .5) * .08), f = [1.0, .92, 1.04, .86, .98, 1.02, 1.0]; e[0] = e[6]; for (let i = 0; i < 6; i++) { const x = -HL + i * HL / 3, q = x + HL / 3, p = [[x, .02, g * f[i]], [q, .02, g * f[i + 1]], [q, .02, g * e[i + 1]], [x, .02, g * e[i]]]; G.poly(g > 0 ? p : p.reverse(), TURF); } }
    b.part('lamp'); lampPost(b, G);
  });
}

/* ---------- mitre gate ---------- */
/* One leaf. Origin: the hinge, at the top edge. Runs to x = 7.7, .9 thick (z -.45..45), y -8..0, handrail to .8. Both faces alike, so one model serves
   both sides of a lane: two leaves turned 24.6 degrees out of the straight close 14 m. */
function lockGate() {
  return hung(203, 8.6, (b, G, R) => {
    const PL = [0x6d6459, 0x5f5549, 0x50483d, 0x453f34, 0x3b3a2c, 0x34372a], ROWS = [0, -.95, -2.1, -3.4, -4.8, -6.3, DEEP], X0 = .3, X1 = 7.36, T = .35, V = [.42, 1.56, 2.7, 3.84, 4.98, 6.12, 7.26], rv = [0x8c8070, 0, 0, .3, 0, .6];
    for (const s of [0, Math.PI]) {
      const F = s ? G.sub(0, 0, 0, Math.PI) : G, X = u => (s ? -u : u), S = (u0, u1) => (s ? [-u1, -u0] : [u0, u1]);
      ROWS.slice(1).forEach((y0, r) => {
        const y1 = ROWS[r]; for (let i = 0; i < 6; i++) { const [p, q] = S(V[i], V[i + 1]), f = .88 + R() * .24; up(F, p, q, y0, y1, T, shade(PL[r], f)); for (let k = 0; k < 2; k++) { const u = p + .15 + R() * .75, w = .04 + R() * .1, l = (y1 - y0) * (.35 + R() * .55); F.poly([[u + w * .35, y1 - l, T + .015], [u + w * .65, y1 - l, T + .015], [u + w, y1 - .08, T + .015], [u, y1 - .08, T + .015]], r < 3 ? 0x67432f : 0x353a29); } }
        /* girders between the rows of plate */
        if (r) F.trim(X1 - X0, .15, .1, X((X0 + X1) / 2), y1 - .075, shade(PL[r], 1.12), { n: T });
        if (r) for (let i = 0; i < 23; i++) for (const e of r < 4 ? [-.16, .16] : [.16]) { const u = X(.62 + i * .295); up(F, u - .024, u + .024, y1 + e - .024, y1 + e + .024, T + .02, rv); }
      });
      for (const v of V) F.trim(.12, -DEEP - .3, .07, X(v), DEEP, 0x5a5145, { n: T });
      F.trim(X1 - X0, .3, .1, X((X0 + X1) / 2), -.3, 0x77706a, { n: T }); for (let i = 0; i < 24; i++) { const u = X(.5 + i * .29); up(F, u - .024, u + .024, -.17, -.12, T + .12, rv); }
      /* greenheart fender at the water line */
      for (let i = 0; i < 3; i++) F.trim(2.2, .24, .12, X(1.5 + i * 2.32), -1.5, i === 1 ? TIMB : YEL2, { n: T - .02 });
    }
    /* heel post and the mitre at the toe */
    G.cyl(.4, -DEEP, 0, DEEP, 0, 0x5b5044, { seg: 12 }); G.prism([[-.1, .35], [.45, .35], [.45, -.35], [-.1, -.35]], DEEP, -.02, 0x554b40);
    G.prism([[X1 - .1, .4], [7.52, .38], [7.7, .09], [7.7, -.09], [7.52, -.38], [X1 - .1, -.4]], DEEP, 0, 0x6d5f4e, { top: 0x7d776e }); G.prism([[7.6, .1], [7.71, .1], [7.71, -.1], [7.6, -.1]], DEEP, .02, TIMB);
    G.cyl(.43, .14, 0, 0, 0, 0x5d6062, { seg: 12, metal: .5 }); G.cyl(.16, .3, 0, 0, 0, 0x8a8f90, { seg: 10, metal: .6 }); for (let i = 0; i < 6; i++) { const a = i * TAU / 6; G.block(.08, .07, .08, Math.sin(a) * .32, .14, Math.cos(a) * .32, 0x8a8f90); }
    /* footbridge along the top */
    G.block(7.0, .05, .86, 3.98, 0, 0, 0x7f7a71); for (let i = 0; i < 28; i++) lay(G, .56 + i * .25, .6 + i * .25, .065, -.36, .36, IRON); for (const g of [-1, 1]) { bar(G, .5, 7.46, .05, .1, g * .41, .04, YEL2); for (let i = 0; i < 7; i++) G.prism(ring(.055, .055, .56 + i * 1.14, g * .41), .1, .74, YEL, { top: null }); for (const y of [.4, .74]) G.rod([.56, y, g * .41], [7.4, y, g * .41], .03, YEL, { seg: 4 }); }
    /* where the arm of the gate engine takes hold, and a light at the toe */
    for (const g of [-1, 1]) G.block(.5, .3, .1, 2.27, .05, g * .14, 0x6a5a48); G.cyl(.09, .44, 2.27, .02, 0, 0x9a9f9f, { seg: 8, metal: .6 }); G.block(.1, .9, .1, 7.48, .02, 0, IRON); G.block(.16, .16, .16, 7.48, .92, 0, GREEN);
  });
}

/* ---------- electric mule ---------- */
/* Origin: on the rack, midway between the axles, wheels at y = 0. 4.5 m along x, 1.2 wide, .72 gauge; same at both ends. */
function lockMule() {
  return stood(204, .8, (b, G, { R }) => {
    const AL = [0xb9bdba, 0, 0, .5, 0, .36], AL2 = [0x979c9a, 0, 0, .5, 0, .42], DK = 0x26282a, W = .58, rv = [0xc9ccc8, 0, 0, .4, 0, .4];
    /* deep side girders, turned up at the ends */
    b.ext([[-2.25, .56], [-2.05, .44], [-1.45, .2], [1.45, .2], [2.05, .44], [2.25, .56], [2.25, .72], [-2.25, .72]], W * 2, 0, 0, 0, AL, { ry: HP, bevel: .025, crease: .3 });
    b.ext([[-1.34, .7], [-1.34, .8], [-1.2, .93], [1.2, .93], [1.34, .8], [1.34, .7]], 1.0, 0, 0, 0, AL2, { ry: HP, bevel: .03, crease: .3 });
    for (const g of [-1, 1]) {
      const F = G.sub(0, 0, g * W, g > 0 ? 0 : Math.PI);
      F.trim(2.86, .05, .03, 0, .22, AL2); F.trim(4.4, .05, .035, 0, .68, AL2); for (const u of row(7, .46)) F.trim(.05, .42, .02, u, .26, AL2); for (const y of [.31, .63]) for (const u of row(24, .118)) up(F, u - .01, u + .01, y - .01, y + .01, .026, rv);
      /* axle boxes and wheels in their guards */
      for (const s of [-1, 1]) { F.polys([[[s * 1.0 - .2, .07, .08], [s * 1.0 + .2, .07, .08], [s * 1.0 + .13, .56, .08], [s * 1.0 - .13, .56, .08]], [[s * 1.0 - .2, .07, -.02], [s * 1.0 - .2, .07, .08], [s * 1.0 - .13, .56, .08], [s * 1.0 - .13, .56, -.02]], [[s * 1.0 + .2, .07, .08], [s * 1.0 + .2, .07, -.02], [s * 1.0 + .13, .56, -.02], [s * 1.0 + .13, .56, .08]], [[s * 1.0 - .13, .56, .08], [s * 1.0 + .13, .56, .08], [s * 1.0 + .13, .56, -.02], [s * 1.0 - .13, .56, -.02]]], 0x7d8381, { metal: .4 }); F.trim(.2, .16, .12, s * 1.0, .14, DK); b.cyl(.23, .1, s * 1.0, .23, g * GAUGE / 2, 0x4a4643, { rx: HP, seg: 14, metal: .5 }); b.cyl(.27, .03, s * 1.0, .27, g * (GAUGE / 2 - .06), 0x6d665f, { rx: HP, seg: 14, metal: .6 }); }
      F.trim(.62, .3, .05, 0, .3, AL2); for (const y of [.36, .42, .48, .54]) up(F, -.25, .25, y, y + .025, .065, DK); for (const s of [-1, 1]) for (const y of [.34, .46]) F.trim(.24, .03, .08, s * 1.82, y, YEL);
    }
    for (const s of [-1, 1]) { b.cyl(.22, .16, s * .55, .24, 0, 0x54493e, { rx: HP, seg: 10, metal: .4 }); beam(G, [s * 1.0, .22, -.4], [s * 1.0, .22, .4], .08, DK); }
    /* the windlass that keeps the ship's wire tight, with its swinging fairlead */
    b.cyl(.44, .1, 0, .97, 0, 0x5f6462, { seg: 16 }); b.cyl(.34, .16, 0, 1.08, 0, 0x7a6a55, { seg: 16, metal: .4 }); b.cyl(.43, .04, 0, 1.18, 0, AL, { seg: 16 }); b.cyl(.13, .1, 0, 1.24, 0, DK, { seg: 10 }); for (const e of [-1, 1]) G.block(.05, .26, .22, e * .09, 1.0, .5, 0x6f7472); b.cyl(.11, .09, 0, 1.16, .52, 0x9a9f9c, { rz: HP, seg: 10, metal: .6 }); G.rod([.2, 1.09, -.2], [.02, 1.12, .55], .018, 0x1f2021, { seg: 3 });
    for (const s of [-1, 1]) { b.cyl(.25, .86, s * .86, .9, 0, AL2, { rx: HP, seg: 16 }); for (const z of [-.3, 0, .3]) b.cyl(.262, .05, s * .86, .9, z, AL, { rx: HP, seg: 16 }); }
    /* cabs */
    for (const s of [-1, 1]) {
      const x = s * 1.8, w = .82, d = 1.06, C = G.sub(x, .7, 0); C.block(w, .3, d, 0, 0, 0, AL); C.block(w - .02, .36, d - .02, 0, .3, 0, 0x1a2126); 
      for (const e of [-1, 1]) for (const g of [-1, 1]) C.block(.07, .37, .07, e * (w / 2 - .035), .3, g * (d / 2 - .035), AL);
      sides(C, ring(w, d)).forEach(({ F, L }, i) => { F.trim(L + .02, .04, .02, 0, .28, AL2); for (const u of i & 1 ? [-.17, .17] : [0]) F.trim(.05, .37, .01, u, .3, AL); const n = i & 1 ? 3 : 2, p = (L - .1) / n; for (const u of row(n, p)) up(F, u - p / 2 + .05, u + p / 2 - .05, .34, .62, .012, 'g'); for (const u of row(Math.round(L / .12), .115)) up(F, u - .009, u + .009, .05, .068, .012, rv); });
      b.ext([[-.5, 0], [.5, 0], [.5, .04], [.28, .1], [-.28, .1], [-.5, .04]], d + .16, x, 1.365, 0, AL, { ry: HP, bevel: .012, crease: .5 });
      const E = G.sub(s * 2.25, 0, 0, s * HP); E.trim(1.1, .1, .05, 0, .57, 0x6a6f6d); for (const u of [-.32, .32]) { b.cyl(.06, .14, s * 2.32, .6, u, YEL, { rz: HP, seg: 8 }); b.cyl(.1, .03, s * 2.38, .6, u, YEL, { rz: HP, seg: 10 }); }
      b.cyl(.075, .1, s * 2.16, 1.53, 0, DK, { rz: HP, seg: 10 }); disc(E, 0, 1.53, .06, -.035, LAMP, 8); b.cyl(.04, .1, s * 1.62, 1.51, .26, AMBER, { seg: 7 }); b.cyl(.04, .1, s * 1.62, 1.51, -.26, RED, { seg: 7 });
    }
  });
}

/* ---------- signals, lamps and dressing ---------- */
const lockLamp = () => stood(205, 1.2, (b, G) => lampPost(b, G));
/* The lane arrow. Origin: foot of its trestle. Part `arrow` turns about z through its pivot (0, 4.7, .5); as drawn it points straight up, which means
   "not ready". Flat to one side it means "enter that lane". It reads the same from both ends of the lock. */
function lockArrow() {
  return stood(206, 1.2, (b, G) => {
    const Y = 4.7, C = 0x8f9694, D = 0x6f7674; G.prism(cut(2.9, 2.0, .2), -.3, .28, COPE); G.block(1.1, 1.0, .8, -.6, .28, -.4, WALL, { top: WALL2 }); G.pane(-.6, .42, .7, .7, .03, IRON); G.block(1.2, .07, .9, -.6, 1.28, -.4, NAVY);
    for (const z of [-.75, .22]) { const p = z < 0 ? -.3 : .1; for (const e of [-1, 1]) beam(G, [e * 1.15, .28, z + (z < 0 ? 0 : .2)], [e * .14, Y + .1, p], .13, C); for (const [y, w] of [[1.5, .86], [2.9, .53]]) beam(G, [-w, y, z + (z < 0 ? .13 : .16)], [w, y, z + (z < 0 ? .13 : .16)], .08, D); beam(G, [-1.05, .7, z + .1], [.55, 2.85, z + .14], .05, D); beam(G, [1.05, .7, z + .1], [-.55, 2.85, z + .14], .05, D); }
    for (const e of [-1, 1]) for (const [y, w] of [[1.5, .88], [2.9, .55]]) beam(G, [e * w, y, -.62], [e * w, y, .36], .07, D);
    b.cyl(.3, .62, 0, Y, -.12, D, { rx: HP, seg: 12 }); b.cyl(.37, .1, 0, Y, -.38, 0x50575a, { rx: HP, seg: 12 }); b.cyl(.1, .5, 0, Y, .34, IRON, { rx: HP, seg: 8 }); G.rod([.75, .28, -.95], [.12, Y - .1, -.45], .03, YEL2, { seg: 4 }); G.rod([1.05, .28, -.95], [.38, Y - .1, -.45], .03, YEL2, { seg: 4 }); for (let i = 1; i < 11; i++) { const t = i / 11, x = .75 - .63 * t, y = .28 + (Y - .38) * t, z = -.95 + .5 * t; G.rod([x, y, z], [x + .28, y, z], .02, YEL2, { seg: 3 }); }
    b.part('arrow', [0, Y, .5]);
    const A = G.sub(0, Y, .5), t = .09, o = [[0, 2.45], [-.72, 1.3], [-.27, 1.5], [-.27, 0], [-.27, -.95], [-.6, -1.35], [-.6, -2.4], [0, -1.95], [.6, -2.4], [.6, -1.35], [.27, -.95], [.27, 0], [.27, 1.5], [.72, 1.3]], HEAD = 0x23a08f, TAIL = 0xe2dbd0, NEON = [0xf2fff8, 0, 0, 0, .55, .35];
    const flat = [[[[-.72, 1.3], [0, 1.62], [0, 2.45]], [[0, 1.62], [.72, 1.3], [0, 2.45]], [[-.27, 0], [.27, 0], [.27, 1.5], [0, 1.62], [-.27, 1.5]], HEAD], [[[-.27, -.95], [.27, -.95], [.27, 0], [-.27, 0]], [[-.6, -2.4], [0, -1.95], [0, -.95], [-.27, -.95], [-.6, -1.35]], [[0, -1.95], [.6, -2.4], [.6, -1.35], [.27, -.95], [0, -.95]], TAIL]];
    for (const l of flat) { const c = l.at(-1); for (const p of l.slice(0, -1)) { A.poly(p.map(q => [q[0], q[1], t]), c); A.poly(p.map(q => [q[0], q[1], -t]).reverse(), c); } }
    o.forEach((p, i) => { const q = o[(i + 1) % o.length], c = p[1] + q[1] > 0 ? shade(HEAD, .7) : shade(TAIL, .7); A.poly([[p[0], p[1], -t], [q[0], q[1], -t], [q[0], q[1], t], [p[0], p[1], t]].reverse(), c); const m = .9, k = v => [v[0] * m, v[1] * .965]; if (Math.hypot(q[0] - p[0], q[1] - p[1]) > .2) for (const z of [t + .025, -t - .025]) beam(A, [...k(p), z], [...k(q), z], .045, NEON); });
    for (const g of [-1, 1]) b.cyl(.16, .05, 0, Y, .5 + g * (t + .02), IRON, { rx: HP, seg: 10 });
  });
}
/* Origin: foot of the plate. .62 high, .8 across. */
const lockBollard = () => stood(207, .4, (b, G) => {
  G.prism(cut(.8, .8, .12), -.1, .06, 0x6a655a); b.lathe([[.26, .06], [.24, .1], [.17, .16], [.16, .36], [.2, .42], [.3, .46], [.31, .53], [.22, .6], [.02, .62]], 0, 0, 0, YEL, { axis: 'y', seg: 14 }); b.cyl(.172, .1, 0, .29, 0, 0x5f4d2c, { seg: 14 });
  for (const e of [-1, 1]) for (const g of [-1, 1]) b.cyl(.045, .05, e * .27, .08, g * .27, IRON, { seg: 6 });
});
/* a hipped roof: eaves w x d at y, up to a ridge `r` long and h higher, or to a flat top r x rd */
function hipped(F, w, d, y, h, r, rd, col, o = {}) {
  const E = ring(w, d), T = ring(r, rd || .01), t = o.t ?? .16; F.prism(E, y, y + h, col, { to: T, top: null }); F.prism(E, y - t, y, o.edge ?? TRIM, { top: null }); F.poly(ring(w, d).map(p => [p[0], y - t, p[1]]).reverse(), WALL2);
  E.forEach((p, i) => beam(F, [p[0], y + .02, p[1]], [T[i][0], y + h + .03, T[i][1]], [.16, .12], shade(col, .82))); if (!rd) beam(F, [-r / 2, y + h + .03, 0], [r / 2, y + h + .03, 0], [.18, .14], shade(col, .82));
}
/* Switch house. Origin: middle of the floor, door on +z. 3 x 3 m over the eaves, 3.4 high. */
const lockBooth = () => stood(208, 1.6, (b, G, K) => {
  const w = 2.3, H = 2.35; G.prism(cut(2.9, 2.9, .1), -.4, .1, PAVE2, { top: PAVE }); G.prism(ring(w, w), .1, H, WALL, { top: null }); G.prism(ring(w + .06, w + .06), .1, .62, NAVY, { top: null }); hipped(G, 3.0, 3.0, H, .95, .5, 0, TILE, { t: .13 });
  sides(G, ring(w, w)).forEach(({ F }, i) => { if (!i) { F.pane(-.5, .1, .86, 1.9, .05, TRIM); F.pane(-.5, .1, .7, 1.8, .08, 0x5d6b70); F.pane(-.5, 1.2, .46, .5, .1, LIT); K.win(F, .55, 1.0, .75, .85, TRIM, { sill: 1, g: LIT, n: .02 }); F.block(.2, .12, .2, -.5, 2.08, .12, LAMP); } else if (i === 2) { K.win(F, 0, 1.15, 1.2, .6, TRIM, { sill: 1, g: GLASS, mid: 1, rail: 0 }); } else { K.win(F, .1, 1.0, 1.1, .85, TRIM, { sill: 1, g: i === 1 ? LIT : GLASS, mid: 1 }); if (i === 1) { F.block(.7, .5, .36, -.6, 1.55, .2, 0x9ca09c); F.cyl(.18, .03, -.6, 1.62, .4, IRON, { seg: 8, rx: HP }); } } });
  G.block(.9, .09, .4, -.5, .1, 1.36, PAVE2); K.vent(G, .5, H + .5, -.4, .5); G.rod([-.8, H + .4, -.7], [-.8, 3.9, -.7], .02, IRON, { seg: 3 });
});

/* ---------- the two bridges ---------- */
/* Steel arch after the Bridge of the Americas. Origin: middle of the road surface; x -33..33, z -5.5..5.5, clear between the trusses for 9.4 m and, inside
   |x| < 21, 5.6 m high. Nothing below the road but the footings, down to y = -12. */
function bridgeArch() {
  return stood(209, .02, (b, G) => {
    const C = 0xa3a9a8, C2 = 0x8b9291, C3 = 0x747b7b, N = 16, X = i => -32.4 + i * 64.8 / N, Z = 5.12;
    const lo = x => 9.5 * (1 - (x / 32.4) ** 2) + .3, hi = x => lo(x) + 1.15 + 2.3 * Math.abs(x / 32.4) ** 2.2;
    for (const g of [-1, 1]) {
      const z = g * Z, P = (i, f) => [X(i), f(X(i)), z];
      for (let i = 0; i < N; i++) { beam(G, P(i, lo), P(i + 1, lo), [.4, .42], C); beam(G, P(i, hi), P(i + 1, hi), [.44, .38], C); const m = i < N / 2; beam(G, P(i, m ? hi : lo), P(i + 1, m ? lo : hi), [.2, .17], C2); }
      for (let i = 0; i <= N; i++) {
        beam(G, P(i, lo), P(i, hi), i % N ? [.22, .18] : [.42, .5], i % N ? C2 : C);
        for (const th of [0, Math.PI]) for (const [f, s] of [[lo, 1], [hi, -1]]) { const p = [[-.36, -.12 * s, .235], [.36, -.12 * s, .235], [.17, .36 * s, .235], [-.17, .36 * s, .235]]; G.sub(X(i), f(X(i)), z, th).poly(s > 0 ? p : p.reverse(), C2); }
        /* hangers down to the edge girder, on their own floor brackets */
        const y = lo(X(i)); if (y > 1.4) for (const e of [-.1, .1]) G.rod([X(i) + e, .4, z], [X(i) + e, y, z], .035, C2, { seg: 4 }); if (i && i < N) { G.block(.3, .34, .86, X(i), -.3, g * 4.86, C3); G.block(.4, .22, .3, X(i), .42, z, C3); }
      }
      G.block(64, .8, .16, 0, -.36, z, C); for (const [y, w] of [[-.4, .4], [.42, .36]]) G.block(64, .06, w, 0, y, z, C2);
      /* skewbacks on concrete footings */
      for (const e of [-1, 1]) { const F = G.sub(e * 32.2, 0, z); F.prism(ring(3.0, 1.9, 0, g * .42), -12, -.5, 0x8f897c, { to: ring(2.4, 1.5, 0, g * .3), top: 0x9a9486 }); F.prism(ring(2.4, 1.0, 0, g * .06), -.5, .14, 0x9a9486); F.block(1.1, .22, .8, 0, .14, 0, C3); }
      for (const i of [3, 5, 8, 11, 13]) G.block(.2, .16, .2, X(i), hi(X(i)) + .2, z, i === 8 ? RED : LAMP);
    }
    /* wind bracing overhead, a portal where it begins */
    const F0 = 4, W = Z - .2; for (let i = F0; i <= N - F0; i++) { const x = X(i); beam(G, [x, hi(x), -W], [x, hi(x), W], [.24, .22], C2); beam(G, [x, lo(x), -W], [x, lo(x), W], [.2, .18], C2); if (i < N - F0) { const q = X(i + 1); beam(G, [x, hi(x) + .04, -W], [q, hi(q) + .04, W], .13, C2); beam(G, [x, hi(x) + .04, W], [q, hi(q) + .04, -W], .13, C2); } }
    for (const e of [-1, 1]) { const x = e * -X(F0), a = lo(x) + .1, h = hi(x) - .1; for (let k = 0; k < 6; k++) { const p = -W + k * W / 3, q = p + W / 3; beam(G, [x, k & 1 ? a : h, p], [x, k & 1 ? h : a, q], .13, C2); } for (const g of [-1, 1]) beam(G, [x, a - 1.7, g * W], [x, a, g * (W - 1.7)], .16, C2); }
  });
}
/* Concrete pylon after the Centennial Bridge. Origin: middle of the road surface; the cables hold the road from x -35.6 to 35.6. The mast parts round the
   road (9.4 m clear) and its legs close in again below it, down to y = -20. Top at 21. */
function bridgePylon() {
  return stood(210, .02, (b, G) => {
    const C = PYLON, C2 = PYLON2, C3 = 0x7f7a6f, CAB = [0xd9dad4, 0, 0, .1, 0, .5], Z = 5.55;
    const S = (z, d, w, c = .22) => cut(d, w, c).map(p => [p[0], p[1] + z]);
    /* one leg, bottom to top: [y, z, depth, thickness] */
    const LEG = [[-20, 3.5, 2.7, 1.5], [-3.2, Z, 2.1, 1.2], [1.4, Z, 1.9, 1.1], [13.2, .62, 1.7, 1.05]];
    for (const g of [-1, 1]) {
      for (let i = 1; i < LEG.length; i++) { const [y0, z0, d0, w0] = LEG[i - 1], [y1, z1, d1, w1] = LEG[i]; G.prism(S(g * z0, d0, w0), y0, y1, C, { to: S(g * z1, d1, w1), top: null }); }
      /* shadow joint down the broad faces */
      for (const e of [-1, 1]) for (let i = 1; i < LEG.length; i++) { const [y0, z0, d0] = LEG[i - 1], [y1, z1, d1] = LEG[i], q = [[e * (d0 / 2 + .02), y0, g * z0 + .13], [e * (d0 / 2 + .02), y0, g * z0 - .13], [e * (d1 / 2 + .02), y1, g * z1 - .13], [e * (d1 / 2 + .02), y1, g * z1 + .13]]; G.poly(e > 0 ? q : q.reverse(), C3); }
      /* edge girder the cables pull on */
      G.block(72.4, .74, .3, 0, -.36, g * 4.86, C2, { top: C }); bar(G, -36.2, 36.2, .38, .05, g * 4.86, .42, C);
    }
    G.prism(ring(1.9, 11.0), -2.9, -1.5, C2, { to: ring(1.9, 11.0) }); for (const y of [13.2]) G.prism(cut(1.7, 2.3, .22), y - 1.3, y, C, { to: cut(1.7, 2.3, .22), top: null });
    G.prism(cut(1.7, 2.3, .22), 13.2, 14.4, C, { to: cut(1.6, 1.4, .22), top: null }); G.prism(cut(1.6, 1.4, .22), 14.4, 20.4, C, { to: cut(1.35, 1.15, .2), top: null }); G.prism(cut(1.35, 1.15, .2), 20.4, 20.9, C2, { to: cut(.9, .8, .15) }); G.block(.24, .3, .24, 0, 20.9, 0, RED); for (const g of [-1, 1]) G.block(.2, .22, .2, 0, 1.3, g * 6.2, RED);
    const n = 11; for (const e of [-1, 1]) {
      const F = G.sub(0, 0, 0, e * HP); F.poly([[-.34, 13.6, .86], [.34, 13.6, .86], [.3, 20.2, .72], [-.3, 20.2, .72]], C3);
      for (let i = 0; i < n; i++) for (const g of [-1, 1]) { const x = e * (5.4 + i * 3.02), y = 13.9 + i * .59, p = [e * .72, y, g * .16], q = [x, .42, g * 4.86], k = Math.min(.09, 1.3 / Math.hypot(x, y)), r = q.map((v, j) => v + (p[j] - v) * k); G.rod(p, q, .055, CAB, { seg: 4 }); beam(G, q, r, .17, C3); }
      for (let i = 0; i < n; i++) F.block(.52, .16, .12, 0, 13.8 + i * .59, .8, 0x5e6466);
    }
    for (const g of [-1, 1]) for (const e of [-1, 1]) G.block(.3, .14, .3, e * 1.5, .43, g * 4.86, LAMP);
  });
}

export const CANAL_PROPS = { lock_wall: lockWall, lock_pier: lockPier, lock_gate: lockGate, lock_mule: lockMule, lock_lamp: lockLamp, lock_arrow: lockArrow, lock_bollard: lockBollard, lock_booth: lockBooth, bridge_arch: bridgeArch, bridge_pylon: bridgePylon };

/* ---------- lock house ---------- */
/* Control house of Gatun and Miraflores: white walls over arches, a balcony on the water side, red tiles in two tiers with the lookout between them. */
export function lockhouse(b) {
  const K = kit(b, 0, 98), { G } = K, T = .22, W = 7.0, D = 4.5, F1 = 3.0, EV = 5.55, P = cut(9.9, 8.9, .7);
  G.prism(P, -1.4, T, PAVE2, { top: PAVE }); held(b, 'side', () => { const o = cut(9.74, 8.74, .7), i = cut(9.3, 8.3, .7); G.polys(o.map((p, k) => { const m = (k + 1) % o.length; return [[p[0], T + .015, p[1]], [o[m][0], T + .015, o[m][1]], [i[m][0], T + .015, i[m][1]], [i[k][0], T + .015, i[k][1]]]; }), ...PAINT); });
  const B = G.sub(0, 0, -1.05), R0 = ring(W, D);
  B.prism(R0, T, EV, WALL, { top: null }); B.prism(ring(W + .2, D + .2), T, T + .3, WALL2); held(b, 'side', () => sides(B, R0).forEach(({ F, L }, i) => { for (const [u, w] of i ? [[0, L + .17]] : [[-2.13, 2.9], [2.13, 2.9]]) F.pane(u, T + .3, w, .44, .085, ...PAINT); })); B.prism(ring(W + .14, D + .14), F1 - .1, F1 + .12, TRIM, { top: TRIM });
  for (const e of [-1, 1]) for (const g of [-1, 1]) B.block(.36, EV - T, .36, e * (W / 2 - .13), T, g * (D / 2 - .13), TRIM, { top: null });
  const arch = (F, u, y, w, h, g) => { archPane(F, u, y, w + .3, h + .15, .04, TRIM, 8); archPane(F, u, y, w, h, .07, g, 8); F.trim(.16, .24, .12, u, y + h - .06, TRIM); };
  sides(B, R0).forEach(({ F, L }, i) => {
    const U = i & 1 ? row(3, 1.35) : row(5, 1.32);
    U.forEach((u, j) => {
      const door = !i && j === 2; arch(F, u, T + (door ? 0 : .74), door ? 1.05 : .82, door ? 2.35 : 1.5, i === 0 ? (door ? 0x2b2f31 : LIT) : (i + j) & 1 ? LIT : GLASS);
      if (door) { F.pane(u, T, .06, 2.3, .09, TRIM); F.pane(u, T + 1.82, .98, .07, .09, TRIM); for (const e of [-1, 1]) F.pane(u + e * .25, T + .9, .32, .8, .085, LIT); } else { F.pane(u, T + .74, .05, 1.45, .09, TRIM); F.pane(u, T + 1.5, .8, .05, .09, TRIM); F.trim(1.16, .09, .14, u, T + .66, TRIM); }
      if (i || j !== 2) { arch(F, u, F1 + .55, .78, 1.45, (i * 3 + j) % 3 ? LIT : GLASS); F.pane(u, F1 + .55, .05, 1.4, .09, TRIM); F.pane(u, F1 + 1.35, .76, .05, .09, TRIM); } else { arch(F, u, F1 + .14, 1.0, 1.95, LIT); F.pane(u, F1 + .14, .06, 1.9, .09, TRIM); }
    });
    for (const u of [-L / 2 + .5, L / 2 - .5]) if (i !== 0) F.pane(u, T + .3, .07, EV - T - .6, .05, WALL2);
  });
  /* balcony towards the water and round both corners */
  const bd = 1.05, Bf = D / 2 + bd, Bs = W / 2 + .8, Bb = -.4, slab = [[-Bs, Bf], [Bs, Bf], [Bs, Bb], [-Bs, Bb]]; B.prism(slab, F1 - .1, F1 + .08, TRIM, { top: PAVE }); B.poly(slab.map(p => [p[0], F1 - .1, p[1]]).reverse(), WALL2);
  for (const u of row(6, 1.32)) for (const F of [B.sub(u, 0, D / 2)]) F.polys([[[.09, F1 - .1, bd - .12], [.09, F1 - .1, 0], [.09, F1 - .85, 0]].reverse(), [[-.09, F1 - .1, 0], [-.09, F1 - .1, bd - .12], [-.09, F1 - .85, 0]].reverse(), [[-.09, F1 - .85, 0], [.09, F1 - .85, 0], [.09, F1 - .1, bd - .12], [-.09, F1 - .1, bd - .12]]], WALL2);
  const rl = [[-Bs, Bb, -Bs, Bf], [-Bs, Bf, Bs, Bf], [Bs, Bf, Bs, Bb]]; for (const [x0, z0, x1, z1] of rl) {
    const L = Math.hypot(x1 - x0, z1 - z0), F = B.sub((x0 + x1) / 2, F1 + .08, (z0 + z1) / 2, Math.atan2(-(z1 - z0), x1 - x0)), n = Math.round(L / 1.3); for (let i = 0; i <= n; i++) F.block(.09, .84, .15, -L / 2 + i * L / n, 0, -.05, TRIM);
    F.block(L + .1, .07, .14, 0, .84, -.05, TRIM); for (const q of row(Math.round(L / .22), .22)) F.pane(q, .5, .045, .34, -.03, TRIM); F.block(L, .44, .05, 0, .04, -.05, WALL2); held(b, 'side', () => F.pane(0, .06, L - .1, .4, -.005, ...PAINT));
  }
  /* roofs: broad eaves, then the lookout with glass all round under a hat of its own */
  const EW = W + 1.7, ED = D + 1.7; hipped(B, EW, ED, EV, 1.75, 3.0, 2.0, TILE); B.lid(ring(3.0, 2.0), EV + 1.75, IRON); for (const [w, z] of [[ED, 0]]) for (const e of [-1, 1]) { for (const u of row(9, .92)) B.block(.1, .12, .72, u, EV - .3, e * (D / 2 + .42), TRIM); for (const q of row(6, .98)) B.block(.72, .12, .1, e * (W / 2 + .42), EV - .3, z + q, TRIM); }
  const ly = EV + 1.5, LW = 2.7, LD = 1.75, lt = ly + 1.75; B.prism(ring(LW, LD), ly, lt, WALL, { top: null }); B.prism(ring(LW + .3, LD + .3), ly + .2, ly + .34, TRIM); B.prism(ring(LW - .02, LD - .02), ly, lt, WALL, { top: null });
  sides(B, ring(LW, LD)).forEach(({ F, L }, i) => { const n = i & 1 ? 2 : 4, p = (L - .16) / n; F.pane(0, ly + .72, L - .1, .86, .02, TRIM); for (const u of row(n, p)) F.pane(u, ly + .78, p - .09, .74, .04, LIT); });
  hipped(B, LW + 1.0, LD + 1.0, lt, .78, 1.35, 0, TILE, { t: .12 }); held(b, 'side', () => { const o = ring(LW + 1.04, LD + 1.04); B.prism(o, lt - .16, lt + .01, 't', { surf: false, top: null }); for (const e of [-1, 1]) { const s = (EW - 3) / 2, h = 1.75, q = t => [e * (EW / 2 - s * t), EV + h * t + .025], [x0, y0] = q(.1), [x1, y1] = q(.34), d = t => (ED - (ED - 2) * t) / 2 - .3, r = [[x0, y0, d(.1)], [x0, y0, -d(.1)], [x1, y1, -d(.34)], [x1, y1, d(.34)]]; B.poly(e > 0 ? r : r.reverse(), ...PAINT); } });
  B.cyl(.05, .7, 0, lt + .78, 0, IRON, { seg: 5 }); b.sph(.09, 0, lt + 1.52, -1.05, [0xc79a3a, 0, 0, .8, 0, .35], { seg: 8 });
  /* open stair up to the balcony at the west end */
  const X = G.sub(-W / 2 - .42, T, -3.5); for (let i = 0; i < 11; i++) X.block(.72, .06, .28, 0, .2 + i * .245, .1 + i * .22, PAVE2); for (const e of [-1, 1]) { beam(X, [e * .36, .05, -.05], [e * .36, 2.75, 2.4], [.07, .2], TRIM); beam(X, [e * .36, .95, -.05], [e * .36, 3.6, 2.4], .05, TRIM); for (const t of [0, .33, .66]) beam(X, [e * .36, .05 + 2.7 * t, -.05 + 2.45 * t], [e * .36, .95 + 2.65 * t, -.05 + 2.45 * t], .05, TRIM); }
  /* signal mast: yard, hoists of plain flags, lamps and a small radar */
  const M = G.sub(4.1, T, 3.3); M.block(.6, .24, .6, 0, 0, 0, COPE); pole(M, .085, 8.2, 0, .24, 0, TRIM, 8, .05); beam(M, [-1.35, 6.5, 0], [1.35, 6.5, 0], .07, TRIM); beam(M, [-.6, 7.6, 0], [.6, 7.6, 0], .05, TRIM); for (const e of [-1, 1]) { M.rod([e * 1.3, 6.5, 0], [e * .1, .5, 0], .012, 0xd8d4c8, { seg: 3 }); M.rod([e * 1.3, 6.5, 0], [0, 8.2, 0], .012, 0xd8d4c8, { seg: 3 }); }
  const FL = [[0xd8c23a, 0x2d3f78], [0xb8322c, 0xe6e2d6], [0x2d3f78, 0xe6e2d6]]; for (let i = 0; i < 3; i++) { const y = 5.65 - i * .62, u = 1.12 - i * .125, q = (a, c, col, z) => { const p = [[u + a, y, z], [u + c, y - .04, z], [u + c, y + .4, z], [u + a, y + .44, z]]; M.poly(z > 0 ? p : p.reverse(), col, { surf: false }); }; for (const z of [.012, -.012]) { q(.02, .3, FL[i][0], z); q(.3, .58, FL[i][1], z); } }
  M.block(.18, .2, .18, 0, 8.42, 0, RED); M.block(.16, .18, .16, -.6, 7.63, 0, GREEN); M.block(.16, .18, .16, .6, 7.63, 0, AMBER); M.block(.24, .18, .24, 0, 5.2, .16, 0x8b9190); M.block(1.0, .1, .12, 0, 5.4, .2, TRIM);
  /* forecourt: lawns, bollards at the quay, a lamp, chillers behind */
  for (const e of [-1, 1]) { const q = [[e * 1.0, 3.7], [e * 3.2, 3.7], [e * 3.2, 2.75], [e * 1.0, 2.75]]; G.prism(e > 0 ? q : q.reverse(), T, T + .1, COPE, { top: TURF }); for (const u of [1.5, 2.1, 2.7]) b.sph(.25, e * u, T + .08, 3.2, 0x4c6a34, { seg: 7, half: 1, sy: 1.5 }); }
  for (const u of [-1.9, 1.9]) { G.cyl(.15, .34, u, T, 4.1, YEL, { seg: 9 }); G.cyl(.22, .1, u, T + .3, 4.1, YEL, { seg: 9 }); } K.hvac(G, 2.4, T - .1, -3.75, .75); K.hvac(G, .9, T - .1, -3.75, .75); G.block(1.0, 1.2, .5, -1.0, T, -3.7, 0x8b9190); K.beacon(B, 2.6, EV + .55, -2.2, 2.4);
  flagmast(b, -4.1, T, 3.3, 8.0, 3.1); crew(b, T, [.7, 4.05, .3], [-.8, 2.5, 2.6]); b.meta.h = 7;
}
