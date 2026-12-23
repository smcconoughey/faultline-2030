/* United Kingdom: a heritage air station. Red brick with white stone and window frames, slate roofs, Nissen huts, a glazed watch office, clipped lawns. */
import {
  G, P, GL, LIT, WARM, lamp, CONC, CONC2, ASPH, YEL, RED, WHT, WOOD, BAG, BAG2, GALV, ORG, HT, OD, CRATE,
  rod, bar, rb, arc, shell, mdoor, ac, vent, ladder, stairs, lattice, whip, dish, tank, genset, tyre, bagWall, bagRing, hesco, crewGunner, jersey, container, pallet, drum, tires, flag, light, sheet, trolley, xfmr,
} from '../models_bld.js';
import { WF, FLAT, rect, oct, hex, slope, mast, golf, wheelOf, runway, camnet, wrail } from './parts.js';
import { S as K, surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';

const BRK = 0xa8492f, BRK2 = 0x7c3a2a, STN = 0xd9d0ba, SLT = 0x59636c, LEAD = 0x8b949a, NIS = 0x62734a, NIS2 = 0x4c5b3b, DGN = 0x27432f, LAWN = 0x587a34, LAWN2 = 0x6a8d40, GRVL = 0xa89c84, HEDGE = 0x35521f, REND = 0xe2dccb, POT = 0xb5643c;
surf([BRK, BRK2], 'brick'); surf(SLT, 'tile'); surf([NIS, NIS2], 'corrugated'); surf(GRVL, 'tarmac'); surf([LAWN, LAWN2], 'fabric'); surf(REND, 'plaster');

/* ---------- walls ---------- */
/* row of sash windows on a wall at local z = 0: white frame, glazing bars, stone sill and lintel */
function sash(b, len, n, y, o = {}) {
  const w = o.w ?? .5, h = o.h ?? .8, fr = o.frame ?? WF;
  for (let i = 0; i < n; i++) {
    const x = (i - (n - 1) / 2) * len / n, lit = o.lit && (i * 5 + n + (o.k || 0)) % 3 === 0;
    b.box(w, h, .04, x, y, .01, lit ? WARM : GL); for (const s of [-1, 1]) b.box(.07, h + .14, .12, x + s * (w / 2 + .02), y, .04, fr, FLAT); b.box(w + .1, .07, .12, x, y + h / 2 + .03, .04, fr, FLAT); b.box(w + .3, .1, .18, x, y - h / 2 - .05, .06, STN, FLAT);
    b.box(.035, h, .04, x, y, .035, fr, FLAT); b.box(w, .045, .05, x, y + (o.mid ?? 0), .035, fr, FLAT); if (o.lin !== 0) b.box(w + .32, .15, .1, x, y + h / 2 + .14, .02, STN, FLAT);
  }
}
/* brick block: stone plinth and bands, coped parapet, flat roof */
function bblock(b, w, h, d, x, y, z, o = {}) {
  const col = o.col ?? BRK, p = o.par ?? .4, t = .2, cap = o.cap ?? STN;
  b.box(w, h, d, x, y + h / 2, z, col, { rough: .92, bevel: 0 }); if (o.plinth !== 0) b.box(w + .14, .36, d + .14, x, y + .18, z, o.base ?? BRK2, { bevel: .04 });
  for (const q of o.bands || []) b.box(w + .12, .16, d + .12, x, y + q, z, cap, { bevel: .03 });
  if (p) for (const s of [-1, 1]) { b.box(w, p, t, x, y + h + p / 2, z + s * (d / 2 - t / 2), col, FLAT); b.box(t, p, d - t * 2, x + s * (w / 2 - t / 2), y + h + p / 2, z, col, FLAT); b.box(w + .14, .1, t + .14, x, y + h + p + .04, z + s * (d / 2 - t / 2), cap, { bevel: .025 }); b.box(t + .14, .1, d - .1, x + s * (w / 2 - t / 2), y + h + p + .04, z, cap, { bevel: .025 }); }
  b.box(w - t * 2, .05, d - t * 2, x, y + h + .025, z, o.roof ?? 0x6d6a62, { rough: .95 });
}
function quoins(b, w, h, d, x, y, z) { for (const sx of [-1, 1]) for (const sz of [-1, 1]) for (let i = 0, n = Math.round(h / .5); i < n; i++) { const k = i % 2 ? .42 : .26; b.box(k, .2, k === .42 ? .26 : .42, x + sx * (w / 2 - k / 2 + .03), y + .55 + i * .5, z + sz * (d / 2 - (k === .42 ? .13 : .21) + .03), STN, FLAT); } }
/* ---------- roofs ---------- */
function eaves(b, w, d, y) { for (const s of [-1, 1]) { b.box(w, .13, .12, 0, y, s * (d / 2 - .06), WF, FLAT); b.box(.12, .13, d, s * (w / 2 - .06), y, 0, WF, FLAT); } }
function hip(b, w, d, y, rise, col = SLT, ov = .28) {
  const W = w + ov * 2, D = d + ov * 2, rl = Math.max(.1, W - D); b.box(W - .06, .1, D - .06, 0, y - .02, 0, WF, FLAT); eaves(b, W, D, y + .03);
  b.loft([{ at: y + .06, pts: rect(W, D) }, { at: y + rise, pts: rect(rl, .08) }], 0, 0, 0, col, { axis: 'y', crease: .2, rough: .7 });
  b.box(rl + .16, .1, .2, 0, y + rise + .02, 0, LEAD); for (const sx of [-1, 1]) for (const sz of [-1, 1]) bar(b, [sx * W / 2, y + .1, sz * D / 2], [sx * rl / 2, y + rise + .03, 0], .16, .07, LEAD);
}
/* gabled hall, ridge along x: brick walls, coped gable ends standing proud of the roof */
function gable(b, w, d, he, rise, o = {}) {
  const ov = .2, k = rise / (d / 2), col = o.col ?? BRK, gt = .32; b.box(w - .1, he, d, 0, he / 2, 0, col, FLAT); b.box(w + .14, .36, d + .14, 0, .18, 0, o.base ?? BRK2, { bevel: .04 });
  b.ext([[-d / 2 - ov, he - ov * k], [d / 2 + ov, he - ov * k], [d / 2 + ov, he - ov * k + .1], [0, he + rise + .1], [-d / 2 - ov, he - ov * k + .1]], w - gt * 2, 0, 0, 0, o.roof ?? SLT, { bevel: 0, crease: .2, rough: .7 });
  b.box(w - gt * 2, .1, .22, 0, he + rise + .12, 0, LEAD); for (const s of [-1, 1]) {
    b.box(w - gt * 2, .13, .14, 0, he - ov * k + .02, s * (d / 2 + ov), WF, FLAT); const x = s * (w / 2 - gt / 2), up = .3;
    b.ext([[-d / 2 - .02, 0], [d / 2 + .02, 0], [d / 2 + .02, he + up * .6], [0, he + rise + up], [-d / 2 - .02, he + up * .6]], gt, x, 0, 0, col, FLAT);
    for (const q of [-1, 1]) { bar(b, [x, he + up * .6 + .02, q * (d / 2 + .1)], [x, he + rise + up + .05, 0], gt + .14, .1, STN); b.box(gt + .16, .2, .34, x, he + up * .55, q * (d / 2 + .02), STN, { bevel: .03 }); }
  }
  for (const q of o.bands || []) b.box(w + .12, .15, d + .12, 0, q, 0, STN, { bevel: .03 });
}
/* brick stack with clay pots */
function pots(b, x, y, z, h = 1.3, n = 3, ry = 0) { b.at(x, y, z, ry, () => { b.box(.34 + n * .22, h, .5, 0, h / 2, 0, BRK, FLAT); b.box(.46 + n * .22, .12, .62, 0, h, 0, STN, { bevel: .03 }); b.box(.4 + n * .22, .1, .56, 0, h * .72, 0, BRK2, FLAT); for (let i = 0; i < n; i++) b.cyl(.085, .32, (i - (n - 1) / 2) * .24, h + .2, 0, POT, { seg: 7, rt: .8 }); }); }
/* white-boarded dormer facing +z, its sill at the origin */
function dormer(b, w = .8, h = .75, dp = 1.0) { b.box(w, h, dp, 0, h / 2, -dp / 2, WF, FLAT); b.box(w - .24, h - .2, .03, 0, h / 2, .012, GL); b.box(.04, h - .2, .05, 0, h / 2, .02, WF, FLAT); b.ext([[-dp - .1, h], [.12, h], [.12, h + .06], [-dp - .1, h + .06]], w + .24, 0, 0, 0, LEAD, FLAT); }

/* ---------- huts ---------- */
/* corrugated half-round hut along z with brick ends; returns nothing, door end at +z */
function nissen(b, w, len, o = {}) {
  const h = o.h ?? w * .52, col = o.col ?? NIS, tr = o.trim ?? NIS2; b.box(w + .3, .22, len + .1, 0, .11, 0, CONC2, FLAT);
  b.at(0, .1, 0, HP, () => { shell(b, w, h, .12, len, col, { n: 16, rough: .6 }); for (const z of [-.5, 0, .5].map(q => q * (len - .12)).concat(o.ribs ? [-.25, .25].map(q => q * len) : [])) b.ext(arc(w + .08, h + .04, 16).concat(arc(w - .02, h - .01, 16).reverse()), .12, z, 0, 0, tr, { bevel: 0, crease: .9 }); });
  for (const s of [-1, 1]) b.loft([{ at: -.08, pts: arc(w - .16, h - .08, 14) }, { at: .08, pts: arc(w - .16, h - .08, 14) }], 0, .1, s * (len / 2 - .22), o.end ?? BRK, { crease: .6 });
  b.at(0, .1, len / 2 - .13, 0, () => {
    if (o.open) { const dw = o.dw ?? w * .42, dh = o.dh ?? h * .72; b.box(dw + .3, dh + .16, .08, 0, dh / 2, .02, o.frame ?? WF, FLAT); b.box(dw, dh, .06, 0, dh / 2 - .04, .05, 'k'); for (const s of [-1, 1]) b.box(dw / 2, dh, .07, s * (dw * .74 + .1), dh / 2, .1, o.door ?? DGN, FLAT); }
    else { b.box(.86, 1.66, .08, 0, .83, .02, WF, FLAT); b.box(.66, 1.52, .06, 0, .76, .05, o.door ?? DGN); for (const s of [-1, 1]) b.at(s * (w * .16 + .4), 0, 0, 0, () => sash(b, 0, 1, .82, { w: w * .11, h: w * .16, lin: 0 })); }
  });
  if (o.sky) for (const s of [-1, 1]) for (let i = 0; i < o.sky; i++) { const z = (i - (o.sky - 1) / 2) * len / (o.sky + .4), a = .95; b.box(.8, .06, .55, s * Math.cos(a) * w * .505, .1 + Math.sin(a) * h * 1.01, z, WF, { rz: -s * (HP - a) * .95 }); b.box(.64, .06, .42, s * Math.cos(a) * w * .512, .115 + Math.sin(a) * h * 1.02, z, GL, { rz: -s * (HP - a) * .95 }); }
}

/* ---------- grounds ---------- */
/* mown lawn inside a white-painted kerb */
function lawn(b, w, d, x, z) { const n = Math.max(2, Math.round(w / .6)); for (let i = 0; i < n; i++) b.box(w / n, .07, d, x + (i + .5) * w / n - w / 2, G + .035, z, i % 2 ? LAWN : LAWN2, { rough: 1, bevel: 0 }); for (const s of [-1, 1]) { b.box(w + .16, .13, .1, x, G + .06, z + s * d / 2, WF, FLAT); b.box(.1, .13, d + .1, x + s * w / 2, G + .06, z, WF, FLAT); } }
const gravel = (b, w, d, x, z) => b.box(w, .04, d, x, G + .02, z, GRVL, { rough: 1, bevel: 0 });
function hedge(b, len, x, z, ry = 0, h = .55) { P(b, x, z, ry, () => rb(b, len, h, .42, 0, h / 2, 0, HEDGE, .1, { rough: 1 })); }
/* low brick boundary wall with a white coping and piers */
function bwall(b, len, x, z, ry = 0, h = .8) { P(b, x, z, ry, () => { b.box(len, h, .2, 0, h / 2, 0, BRK, FLAT); b.box(len + .02, .1, .32, 0, h + .04, 0, STN, { bevel: .025 }); for (const s of [-1, 1]) { b.box(.36, h + .28, .36, s * len / 2, (h + .28) / 2, 0, BRK, FLAT); b.box(.5, .14, .5, s * len / 2, h + .34, 0, STN, { bevel: .03 }); } }); }
/* octagonal glass watch room, floor at the origin: r at the sill, leaning out to the roof */
function lantern(b, r, h, o = {}) {
  const R = r + h * .2; b.loft([{ at: 0, pts: oct(r + .08) }, { at: .42, pts: oct(r + .1) }], 0, 0, 0, o.sill ?? WF, { axis: 'y', crease: .3 }); b.loft([{ at: .42, pts: oct(r) }, { at: .42 + h, pts: oct(R) }], 0, 0, 0, GL, { axis: 'y', crease: .3 });
  const lo = oct(r + .03), hi = oct(R + .03); for (let k = 0; k < 8; k++) { const m = (p, t) => [p[k][0] * (1 - t) + p[(k + 1) % 8][0] * t, p[k][1] * (1 - t) + p[(k + 1) % 8][1] * t]; for (const t of [0, .5]) { const u = m(lo, t), v = m(hi, t); rod(b, [u[0], .4, u[1]], [v[0], .44 + h, v[1]], t ? .028 : .055, WF, 4); } }
  b.loft([{ at: .42 + h, pts: oct(R + .34) }, { at: .6 + h, pts: oct(R + .38) }], 0, 0, 0, WF, { axis: 'y', crease: .3 }); b.loft([{ at: .6 + h, pts: oct(R + .3) }, { at: .78 + h + r * .16, pts: oct(r * .42) }], 0, 0, 0, 't', { axis: 'y', crease: .2, rough: .55 }); b.loft([{ at: .76 + h + r * .16, pts: oct(r * .42) }, { at: .9 + h + r * .16, pts: oct(r * .42) }], 0, 0, 0, LEAD, { axis: 'y', crease: .3 });
  return .9 + h + r * .16;
}
function sentry(b) { b.box(.8, 1.75, .7, 0, .87, 0, WF, FLAT); for (let i = 0; i < 3; i++) for (const s of [-1, 1]) b.box(.03, .3, .72, s * .4, .3 + i * .58, 0, 'k', FLAT); b.box(.52, 1.45, .06, 0, .76, .34, 'k'); b.loft([{ at: 1.75, pts: rect(.96, .86) }, { at: 2.1, pts: rect(.06, .06) }], 0, 0, 0, 't', { axis: 'y', crease: .2 }); }
function barrier(b, len) { b.box(.26, .95, .3, 0, .47, 0, WF); b.box(.3, .3, .5, 0, .8, -.1, 'd'); for (let i = 0, n = Math.round(len / .4); i < n; i++) b.box(.4, .1, .08, .3 + i * .4, .86, .12, i % 2 ? WF : RED, FLAT); }
/* small 4x4 in the army's paint */
function rover(b, col = 'p') {
  for (const s of [-1, 1]) for (const z of [-.62, .66]) tyre(b, s * .42, .24, z, .24, .2); b.box(.9, .2, 2.0, 0, .42, 0, col); b.ext([[-1.0, .5], [1.0, .5], [1.0, .78], [.4, .84], [.18, 1.24], [-1.0, 1.24]], .88, 0, 0, 0, col, { bevel: .03 });
  b.box(.74, .3, .04, 0, 1.04, .33, GL, { rx: -.5 }); for (const s of [-1, 1]) b.box(.03, .26, .8, s * .45, 1.03, -.35, GL); b.box(.86, .05, 1.1, 0, 1.27, -.42, 0x3b4630); b.box(.7, .16, .04, 0, .62, 1.01, 'k'); for (const s of [-1, 1]) b.cyl(.07, .05, s * .36, .62, 1.01, lamp(0xfff0c8), { rx: HP, seg: 6 }); b.box(.94, .12, .1, 0, .4, 1.05, 'm');
}

/* ---------- headquarters ---------- */
function hq(b) {
  gravel(b, 11.6, 6.0, 0, 2.9);
  /* two-storey ranges either side of the watch office, slate hips and chimneys */
  P(b, 0, -3.5, 0, () => {
    for (const s of [-1, 1]) {
      const x = s * 3.95; b.box(3.5, 4.1, 3.7, x, 2.05, 0, BRK, FLAT); b.box(3.62, .4, 3.82, x, .2, 0, BRK2, { bevel: .04 }); b.box(3.6, .16, 3.8, x, 2.12, 0, STN, { bevel: .03 }); b.box(3.6, .14, 3.8, x, 3.98, 0, STN, { bevel: .03 }); quoins(b, 3.5, 3.9, 3.7, x, 0, 0);
      b.at(x + s * .1, 0, 1.85, 0, () => { sash(b, 2.7, 3, 1.2, { lit: 1, k: s }); sash(b, 2.7, 3, 3.1, { lit: 1, k: s + 1 }); }); b.at(s * 5.7, 0, 0, s * HP, () => { sash(b, 3.2, 3, 1.2, { lit: 1 }); sash(b, 3.2, 3, 3.1, { lit: 1, k: 2 }); }); b.at(x, 0, -1.85, PI, () => { sash(b, 2.7, 3, 1.2); sash(b, 2.7, 3, 3.1); });
      b.at(x, 0, 0, 0, () => hip(b, 3.5, 3.7, 4.1, 1.45)); pots(b, s * 5.0, 4.6, -.9, 1.35, 3, HP); b.box(.09, 3.9, .1, s * 2.4, 2.0, 1.92, WF, FLAT);
    }
  });
  /* the watch office: three storeys, balcony, glazed room under a cap in the owner's colour */
  const W = 4.4, D = 4.9, z0 = -2.7, H = 5.7; bblock(b, W, H, D, 0, G, z0, { bands: [2.12, 4.0], par: .34 }); quoins(b, W, 5.4, D, 0, G, z0);
  P(b, 0, z0 + D / 2, 0, () => {
    for (const s of [-1, 1]) b.at(s * 1.45, 0, 0, 0, () => sash(b, 0, 1, 1.25, { w: .62, h: 1.0, lit: 1, k: s })); sash(b, 3.9, 3, 3.05, { w: .8, h: 1.05, lit: 1 });
    /* porch */
    b.box(1.3, 1.95, .08, 0, .97, .02, WF, FLAT); for (const s of [-1, 1]) { b.box(.48, 1.75, .06, s * .26, .9, .06, DGN); b.cyl(.13, 1.95, s * .82, 1.1, .92, STN, { seg: 10 }); b.box(.34, .14, .34, s * .82, .14, .92, STN); b.box(.32, .12, .32, s * .82, 2.06, .92, STN); } b.box(.9, .3, .04, 0, 2.06, .06, WARM); b.box(2.1, .24, 1.25, 0, 2.24, .56, STN, { bevel: .04 }); b.box(1.9, .07, 1.08, 0, 2.38, .56, 't', { bevel: .02 }); for (let i = 0; i < 3; i++) b.box(2.0 + i * .3, .1, 1.3 + i * .3, 0, .22 - i * .08, .5, STN, FLAT);
  });
  for (const s of [-1, 1]) P(b, s * W / 2, z0 + 1.5, s * HP, () => sash(b, 0, 1, 5.0, { w: .6, h: .8, lin: 0 }));
  P(b, 0, z0 - D / 2, PI, () => { for (const y of [1.25, 3.05, 4.95]) sash(b, 3.6, 3, y, { w: .5 }); });
  /* balcony round the front and sides at the second floor, team fascia */
  const by = G + 4.0, fz = z0 + D / 2; b.box(W + 1.7, .16, 1.0, 0, by, fz + .42, WF, { bevel: .03 }); for (const s of [-1, 1]) b.box(.86, .16, 1.6, s * (W / 2 + .42), by, fz - .86, WF, { bevel: .03 }); b.box(W + 1.74, .3, .08, 0, by - .16, fz + .93, 't', { bevel: .02 });
  for (const x of [-1.9, -.65, .65, 1.9]) b.ext([[0, by - .5], [.7, by - .1], [0, by - .1]], .12, x, 0, fz, WF, FLAT); wrail(b, [[-W / 2 - .8, by + .08, fz - 1.62], [-W / 2 - .8, by + .08, fz + .86], [W / 2 + .8, by + .08, fz + .86], [W / 2 + .8, by + .08, fz - 1.62]], .72);
  P(b, 0, fz, 0, () => { sash(b, 3.9, 4, 4.98, { w: .72, h: 1.1, lit: 1, k: 1 }); });
  const R = G + H + .05; b.at(0, R, -1.95, 0, () => lantern(b, 1.62, 1.5)); wrail(b, [[2.05, R + .3, -.35], [-2.05, R + .3, -.35], [-2.05, R + .3, -5.0], [2.05, R + .3, -5.0], [2.05, R + .3, -.35]], .42);
  /* radar, mast and aerials on the roof */
  const top = R + .42 + 1.5 + .48 + 1.62 * .16; b.part('radar', [0, top, -1.95]); b.at(0, top, -1.95, 0, () => { b.cyl(.1, .5, 0, .25, 0, 'm', { seg: 8 }); b.box(1.9, .34, .16, 0, .62, 0, WF, { bevel: .04 }); b.box(1.8, .24, .03, 0, .62, .09, 'd'); b.box(.4, .3, .3, 0, .62, -.16, 'm'); }); b.part('body');
  b.at(1.35, R, -4.45, 0, () => { lattice(b, 4.2, .55, .26, 6, 'm'); for (const s of [-1, 1]) b.cyl(.022, 1.5, s * .28, 4.6, 0, WF, { seg: 4 }); b.box(.7, .05, .05, 0, 4.0, 0, 'm'); b.box(.1, .1, .1, 0, 4.3, 0, lamp(0xff3020)); b.cyl(.27, .16, .2, 3.0, .12, 'w', { rx: HP, seg: 10 }); b.cyl(.22, .14, -.18, 2.3, .1, 'w', { rx: HP, seg: 10 }); }); b.at(-1.3, R, -4.4, .5, () => dish(b, .62, .8)); b.at(.05, R, -4.5, 0, () => ac(b, .8)); whip(b, -1.9, R + .3, -3.5, 1.9);
  /* grounds: lawns, flag, gate and an operations hut under a net */
  lawn(b, 4.0, 3.1, -3.5, 2.55); P(b, -3.5, 2.55, 0, () => { b.at(-.9, 0, .5, 0, () => { flag(b, 5.4, 1.5); b.cyl(.5, .16, 0, .1, 0, WF, { seg: 12 }); }); b.cyl(.42, .3, 1.1, .1, -.5, STN, { seg: 10 }); b.sph(.36, 1.1, .32, -.5, HEDGE, { seg: 8, rough: 1 }); }); for (const x of [-5.2, -1.8]) hedge(b, 2.7, x, 2.55, HP, .5);
  P(b, 4.1, 2.35, 0, () => nissen(b, 2.7, 4.6, { sky: 2 })); b.at(4.1, G, .95, 0, () => camnet(b, 3.5, 2.3, 1.95, { edge: 1.0 }));
  bwall(b, 3.6, -3.75, 5.55); bwall(b, 3.6, 3.75, 5.55); P(b, 1.55, 5.0, PI, () => sentry(b)); P(b, -1.5, 5.15, 0, () => barrier(b, 2.5)); P(b, 1.1, 2.6, .25, () => rover(b)); for (const s of [-1, 1]) P(b, s * 5.6, 5.0, s * -.6, () => light(b, 4.2));
  b.meta.h = 9;
}

/* ---------- barracks ---------- */
function barracks(b) {
  /* long two-storey block, dormers in the slates, a white clock turret over the door */
  const w = 7.4, d = 3.0, he = 3.5, rise = 1.45;
  P(b, 0, -2.2, 0, () => {
    gable(b, w, d, he, rise, { bands: [1.86] }); b.at(0, 0, d / 2, 0, () => { for (const s of [-1, 1]) b.at(s * 2.25, 0, 0, 0, () => { sash(b, 2.7, 3, 1.1, { w: .46, h: .82, lit: 1, k: s }); }); sash(b, 6.8, 7, 2.7, { w: .46, h: .82, lit: 1, k: 1 }); }); b.at(0, 0, -d / 2, PI, () => { sash(b, 6.4, 6, 1.1, { w: .44 }); sash(b, 6.4, 6, 2.7, { w: .44 }); });
    for (const s of [-1, 1]) b.at(s * w / 2, 0, 0, s * HP, () => { sash(b, 1.8, 2, 1.1, { w: .44 }); sash(b, 1.8, 2, 2.7, { w: .44 }); });
    const [y, z] = slope(d, he, rise, .95); for (const x of [-2.6, -1.45, 1.45, 2.6]) b.at(x, y - .28, z + .3, 0, () => dormer(b, .72, .62, 1.0)); for (const s of [-1, 1]) pots(b, s * (w / 2 - .17), he + rise - .3, -.02, 1.15, 4, HP);
    /* porch in the owner's colour */
    b.box(1.2, 1.9, .08, 0, .95, d / 2 + .02, WF, FLAT); for (const s of [-1, 1]) { b.box(.44, 1.65, .06, s * .24, .85, d / 2 + .06, DGN); b.box(.16, 1.95, .16, s * .9, .97, d / 2 + .95, WF); } b.box(2.1, .16, 1.2, 0, 2.02, d / 2 + .52, WF, { bevel: .03 }); b.ext([[-.1, 2.1], [1.2, 2.1], [1.2, 2.16], [-.1, 2.52]], 2.0, 0, 0, d / 2, 't', { bevel: .02 }); for (let i = 0; i < 2; i++) b.box(1.7 + i * .3, .12, 1.2 + i * .3, 0, .18 - i * .1, d / 2 + .5, STN, FLAT);
    /* clock turret */
    b.at(0, he + rise - .35, 0, 0, () => {
      b.box(1.25, .75, 1.25, 0, .35, 0, WF, { bevel: .03 }); b.box(1.4, .1, 1.4, 0, .74, 0, LEAD, { bevel: .02 }); b.box(1.0, .95, 1.0, 0, 1.24, 0, WF, { bevel: .03 }); for (let k = 0; k < 4; k++) b.at(0, 1.26, 0, k * HP, () => { b.cyl(.36, .04, 0, 0, .52, 'k', { rx: HP, seg: 16 }); b.cyl(.31, .04, 0, 0, .54, 0xf7f4e8, { rx: HP, seg: 16 }); b.box(.035, .24, .02, 0, .09, .57, 'k', FLAT); b.box(.17, .035, .02, .07, 0, .57, 'k', FLAT); }); b.box(1.24, .12, 1.24, 0, 1.76, 0, WF, { bevel: .03 });
      b.loft([{ at: 1.8, pts: oct(.62) }, { at: 2.05, pts: oct(.52) }, { at: 2.4, pts: oct(.26) }, { at: 2.85, pts: oct(.05) }], 0, 0, 0, 't', { axis: 'y', crease: .35 }); b.cyl(.025, .7, 0, 3.15, 0, 'm', { seg: 4 }); b.box(.42, .035, .035, 0, 3.2, 0, 0xc9a646, FLAT); b.box(.16, .16, .02, .2, 3.2, 0, 0xc9a646, FLAT);
    });
  });
  /* parade square with a dais, clipped edges */
  b.box(5.6, .05, 3.2, -.95, G + .025, 1.95, ASPH, { rough: .9 }); for (const s of [-1, 1]) { b.box(5.3, .02, .1, -.95, G + .06, 1.95 + s * 1.42, WHT, FLAT); b.box(.1, .02, 2.8, -.95 + s * 2.6, G + .06, 1.95, WHT, FLAT); } for (let i = 0; i < 3; i++) b.box(4.2, .02, .06, -.95, G + .06, 1.3 + i * .65, WHT, FLAT);
  lawn(b, 1.5, 2.5, 2.95, 2.45); P(b, 2.95, 3.2, 0, () => flag(b, 5.2, 1.5)); P(b, 2.95, 1.75, 0, () => { b.box(1.1, .4, .8, 0, .2, 0, STN, { bevel: .03 }); b.box(1.2, .06, .9, 0, .42, 0, 't', { bevel: .02 }); wrail(b, [[-.5, .44, .35], [-.5, .44, -.35], [.5, .44, -.35], [.5, .44, .35]], .5); }); hedge(b, 3.0, -3.78, 1.95, HP, .5); bwall(b, 3.0, -2.2, 3.75, 0, .5); P(b, 1.2, 3.55, PI, () => sentry(b)); P(b, 3.75, .1, -2.2, () => light(b, 3.4)); P(b, -3.7, .1, 0, () => { b.box(.7, .1, .4, 0, .3, 0, WOOD); for (const s of [-1, 1]) b.box(.08, .3, .36, s * .3, .15, 0, 'm'); });
  b.meta.h = 5.6;
}

/* ---------- vehicle depot ---------- */
/* stripped tank hull waiting for its turret */
function hull(b) {
  for (const s of [-1, 1]) { b.loft([{ at: -1.7, pts: K.rr(.36, .44, .1, .36, s * .72, 2) }, { at: 1.7, pts: K.rr(.36, .44, .1, .4, s * .72, 2) }], 0, 0, 0, 'k', { rough: .95 }); for (let i = 0; i < 6; i++) b.cyl(.19, .06, s * .92, .27, -1.35 + i * .54, 'd', { rz: HP, seg: 10 }); b.box(.06, .3, 3.3, s * .95, .62, 0, 'p'); }
  b.ext([[-1.75, .36], [1.4, .34], [1.95, .62], [1.0, .92], [-1.75, .92]], 1.82, 0, 0, 0, 'p', { bevel: .03 }); b.cyl(.58, .08, 0, .96, -.1, 'm', { seg: 16 }); b.cyl(.5, .03, 0, 1.01, -.1, 'k', { seg: 16 }); b.box(.5, .06, .3, 0, .93, .95, 'd'); for (let i = 0; i < 4; i++) b.box(1.3, .04, .08, 0, .94, -1.05 - i * .16, 'd', FLAT);
}
function turretUp(b) { b.loft([{ at: -.95, pts: K.rr(1.1, .4, .08, 0, 0, 2) }, { at: .15, pts: K.rr(1.25, .46, .08, 0, 0, 2) }, { at: .7, pts: K.rr(.8, .3, .08, -.03, 0, 2) }], 0, 0, 0, 'p', { crease: .5 }); b.lathe([[.1, 0], [.1, .3], [.07, .34], [.07, 1.3], [.1, 1.32], [.1, 1.6], [.065, 1.62], [.065, 2.3]], 0, .0, .65, 'p', { seg: 8 }); b.cyl(.16, .1, .25, .27, -.2, 'd', { seg: 8 }); b.box(.3, .16, .3, -.3, .28, .1, 'd'); b.cyl(.5, .1, 0, -.26, -.1, 'm', { seg: 14 }); }
function factory(b) {
  /* twin workshop halls, gables to the yard, glazed ridge lights */
  const w = 4.5, L = 6.9, he = 3.5, rise = 1.5, z0 = -2.15;
  [-3.4, 1.15].forEach((x, i) => P(b, x, z0, -HP, () => {
    /* local +x is the yard side */
    gable(b, L, w, he, rise, { roof: NIS }); b.box(L - 1.6, .5, 1.05, 0, he + rise + .22, 0, WF, FLAT); for (const s of [-1, 1]) { b.box(L - 1.8, .36, .04, 0, he + rise + .22, s * .53, LIT); for (let k = 0; k <= 7; k++) b.box(.06, .4, .05, (k / 7 - .5) * (L - 1.8), he + rise + .22, s * .55, WF, FLAT); } b.ext([[-.66, he + rise + .46], [.66, he + rise + .46], [0, he + rise + .8]], L - 1.4, 0, 0, 0, NIS2, { bevel: 0, crease: .2 });
    for (const s of [-1, 1]) for (const q of [-2.5, -1.2, .1]) { const [y, z, rx] = slope(w, he, rise, 1.65, s); b.box(.82, .05, 1.0, q, y + .04, z, WF, { rx, bevel: 0 }); b.box(.7, .05, .88, q, y + .06, z, GL, { rx }); }
    for (const s of [-1, 1]) for (let k = 0; k < 5; k++) b.box(.32, he - .1, .16, (k / 4 - .5) * (L - .8), he / 2, s * (w / 2 + .06), BRK, FLAT); if (i === 0) b.at(0, 0, -w / 2, PI, () => sash(b, L - .8, 4, 1.9, { w: .8, h: 1.2 }));
    /* gable front: arched doorway, bullseye, stone bands */
    b.at(L / 2 + .01, 0, 0, HP, () => {
      const dw = 3.0, dh = 2.5, ah = .55, A = (W, H) => [[-W / 2, 0], [W / 2, 0], ...arc(W, H, 10).map(p => [p[0], p[1] + dh])]; b.loft([{ at: -.02, pts: A(dw + .56, ah + .28) }, { at: .1, pts: A(dw + .56, ah + .28) }], 0, 0, 0, STN, { crease: .4 }); b.loft([{ at: 0, pts: A(dw, ah) }, { at: .12, pts: A(dw, ah) }], 0, 0, 0, 'k', { crease: .4 });
      b.box(.3, .42, .16, 0, dh + ah + .16, .06, STN, { bevel: .03 }); for (const s of [-1, 1]) b.box(w / 2 - dw / 2 - .28, .16, .1, s * (w / 4 + dw / 4 + .14), 2.5, .03, STN, FLAT);
      b.cyl(.5, .1, 0, he + .55, .02, STN, { rx: HP, seg: 18 }); b.cyl(.38, .06, 0, he + .55, .06, LIT, { rx: HP, seg: 18 }); for (const r of [0, HP]) b.box(.74, .05, .04, 0, he + .55, .09, WF, { rz: r, bevel: 0 });
      const leaf = (x, ry, col) => b.at(x, 0, .16, ry, () => { b.box(.76, dh + .1, .07, 0, dh / 2 + .05, 0, col, { bevel: 0, metal: .1 }); b.box(.56, .5, .03, 0, dh * .74, .03, LIT); for (const y of [.35, 1.25]) b.box(.7, .08, .03, 0, y, .045, WF, FLAT); b.box(.05, .5, .04, 0, dh * .74, .04, WF, FLAT); });
      if (i) for (let k = 0; k < 4; k++) leaf((k - 1.5) * .76, k % 2 ? .12 : -.12, k === 0 || k === 3 ? DGN : DGN); else { for (const s of [-1, 1]) { leaf(s * (dw / 2 + .08), s * 1.35, DGN); leaf(s * (dw / 2 + .3), s * 1.75, DGN); } b.box(dw - .3, .1, .05, 0, dh - .1, .1, lamp(0xffe6b0)); b.at(0, 0, -1.0, 0, () => hull(b)); }
    });
  }));
  /* owner's colour across both roofs */
  for (const x of [-3.4, 1.15]) for (const s of [-1, 1]) { const [y, z, rx] = slope(w, he, rise, 1.65, s); b.at(x, G, z0, -HP, () => b.box(1.75, .06, 1.75, 1.95, y + .05, z, 't', { rx, bevel: .015 })); }
  P(b, -1.12, z0, 0, () => b.box(.34, .3, L - .5, 0, he - .1, 0, LEAD, FLAT));
  /* office range */
  bblock(b, 2.1, 2.7, 4.6, 4.55, G, -3.3, { bands: [2.5] }); P(b, 4.55, -1.0, 0, () => { b.at(-.5, 0, 0, 0, () => sash(b, 0, 1, 1.3, { w: .6, h: .8, lit: 1 })); b.at(.5, 0, 0, 0, () => { b.box(.84, 1.8, .08, 0, .9, .02, WF, FLAT); b.box(.66, 1.62, .06, 0, .82, .06, DGN); }); }); P(b, 5.6, -3.3, HP, () => sash(b, 4.0, 4, 1.35, { w: .5, h: .8, lit: 1 })); b.at(4.6, G + 2.75, -4.3, 0, () => ac(b)); pots(b, 5.2, G + 2.7, -2.3, 1.1, 2, HP); b.box(1.3, .06, 1.2, 4.4, G + 2.8, -2.6, 't', { bevel: .02 });
  /* goliath crane lowering a turret on to its hull */
  b.box(11.4, .05, 4.2, 0, G + .025, 3.65, 0x5b5c5a, { rough: .9 }); P(b, 3.2, 3.5, 0, () => {
    const Y = 0xd8a828, H = 4.5; for (const s of [-1, 1]) { b.box(.16, .1, 4.0, s * 2.2, .05, 0, 'm'); b.box(.34, .3, 2.6, s * 2.2, .32, 0, Y); for (const z of [-1, 1]) { bar(b, [s * 2.2, .4, z * 1.15], [s * 2.2, H, z * .34], .24, .2, Y); b.cyl(.16, .16, s * 2.2, .2, z * 1.0, 'k', { rz: HP, seg: 10 }); } b.box(.16, .14, 1.4, s * 2.2, 1.9, 0, Y); for (let i = 0; i < 4; i++) b.box(.36, .32, .2, s * 2.2, .32, -.9 + i * .6, i % 2 ? 'k' : Y, FLAT); }
    for (const z of [-.32, .32]) b.box(5.3, .42, .2, 0, H + .1, z, Y, { bevel: .03 }); b.box(.9, .4, .9, -.1, H + .5, 0, 0x5a6068); b.cyl(.2, .7, -.1, H + .55, 0, 'm', { rz: HP, seg: 8 }); for (const x of [-.25, .05]) rod(b, [x, H, 0], [x, 2.75, 0], .018, 'k', 3); b.box(.4, .3, .24, -.1, 2.65, 0, Y); for (const s of [-1, 1]) for (const t of [-1, 1]) rod(b, [-.1, 2.55, 0], [-.1 + s * .4, 2.12, t * .45], .014, 'k', 3);
    b.box(.7, .75, .7, 1.75, H - .5, .1, Y); b.box(.72, .4, .5, 1.75, H - .42, .22, GL); b.at(-.1, 1.92, .05, 0, () => turretUp(b)); b.at(-.1, 0, .1, 0, () => hull(b));
  });
  P(b, -1.9, 4.1, 0, () => { for (let i = 0; i < 4; i++) b.cyl(.17, .5, (i % 2) * .4, .25, (i >> 1) * .4, 'k', { seg: 8 }); }); P(b, -4.9, 4.2, 0, () => tires(b, 4, .4)); P(b, -4.0, 4.5, .3, () => pallet(b, 0x6b7a4a, .7)); P(b, -5.2, 5.4, 0, () => { drum(b, 0, 0, 0x4c5d33); drum(b, .64, 0, RED); });
  for (let i = 0; i < 3; i++) b.box(.1, .02, 3.6, -5.2 + i * 2.6, G + .06, 3.7, WHT, FLAT); P(b, -5.7, 1.9, 2.4, () => light(b, 4.6, 3)); P(b, 5.7, 5.7, -2.5, () => light(b, 4.4, 3));
  b.meta.h = 6.4;
}

/* ---------- RAF station ---------- */
function airfield(b, S) {
  runway(b, S); b.box(6.9, .05, 15.6, 1.4, G + .025, 0, 0x8f8c82, { rough: .9 }); for (let i = 0; i < 7; i++) b.box(6.9, .012, .04, 1.4, G + .055, -6.6 + i * 2.2, 0x6a675f, FLAT); lawn(b, 2.7, 3.3, 6.45, 1.15);
  /* arched hangar, brick flanks, a bank of sliding doors open on the middle bay; local +z faces the apron */
  P(b, 6.05, -4.1, -HP, () => {
    const w = 6.9, d = 3.4, he = 2.7, ar = 1.35, pt = arc(w - .3, ar, 16).map(p => [p[0], p[1] + he]); b.at(0, 0, 0, HP, () => { b.ext([...arc(w + .1, ar + .12, 18).map(p => [p[0], p[1] + he]), ...arc(w - .3, ar - .1, 18).map(p => [p[0], p[1] + he]).reverse()], d, 0, 0, 0, NIS, { bevel: 0, crease: .9 }); for (const x of [-d / 2 + .1, d / 2 - .1]) b.ext([...arc(w + .3, ar + .26, 18).map(p => [p[0], p[1] + he]), ...arc(w - .3, ar - .12, 18).map(p => [p[0], p[1] + he]).reverse()], .22, x, 0, 0, WF, { bevel: 0, crease: .9 }); b.ext([...arc(w + .14, ar + .16, 12, 1, .9, PI - .9).map(p => [p[0], p[1] + he]), ...arc(w + .04, ar + .1, 12, 1, .9, PI - .9).map(p => [p[0], p[1] + he]).reverse()], 1.9, 0, 0, 0, 't', { bevel: 0, crease: .9 }); });
    for (const s of [-1, 1]) { b.box(.5, he + .1, d, s * (w / 2 - .22), he / 2, 0, BRK, FLAT); b.box(.62, .36, d + .06, s * (w / 2 - .22), .18, 0, BRK2, FLAT); b.box(.6, .16, d + .06, s * (w / 2 - .22), he - .05, 0, STN, { bevel: .03 }); for (let k = 0; k < 3; k++) b.box(.2, he, .3, s * (w / 2 + .1), he / 2, -d / 2 + .3 + k * (d - .6) / 2, BRK, FLAT); }
    b.loft([{ at: -d / 2 + .1, pts: [[-w / 2 + .3, 0], [w / 2 - .3, 0], ...pt] }, { at: -d / 2 + .3, pts: [[-w / 2 + .3, 0], [w / 2 - .3, 0], ...pt] }], 0, 0, 0, BRK, { crease: .6 }); b.box(w - .9, .05, d - .3, 0, .03, 0, 0x3a3b3a, FLAT);
    /* gable over the doors with a strip of lights, then the leaves on their rail */
    b.loft([{ at: d / 2 - .34, pts: pt }, { at: d / 2 - .24, pts: pt }], 0, 0, 0, NIS2, { crease: .6 }); b.box(3.6, .4, .06, 0, he + .5, d / 2 - .2, LIT); for (let k = 0; k <= 6; k++) b.box(.07, .44, .08, -1.8 + k * .6, he + .5, d / 2 - .19, WF, FLAT); b.box(w + .5, .24, .5, 0, he, d / 2 - .05, WF, { bevel: .03 }); b.box(w + .5, .06, .44, 0, .04, d / 2, 'm', FLAT);
    for (const [x, r] of [[-2.75, 0], [-2.1, 1], [2.1, 1], [2.75, 0], [-3.1, 2], [3.1, 2]]) { b.box(1.2, he - .16, .09, x, he / 2, d / 2 - .14 + r * .13, DGN, FLAT); b.box(.96, .44, .03, x, he * .74, d / 2 - .09 + r * .13, LIT); for (const k of [-.24, 0, .24]) b.box(.04, .46, .04, x + k, he * .74, d / 2 - .08 + r * .13, WF, FLAT); b.box(1.2, .14, .03, x, .5, d / 2 - .09 + r * .13, WF, FLAT); }
    for (let k = -1; k <= 1; k++) b.box(.6, .06, .16, k * 1.2, he + .1, 0, lamp(0xffe8b8), FLAT); b.at(0, .0, -.35, 0, () => { b.loft([{ at: -1.0, pts: K.sup(.7, .5, 2.4, .8) }, { at: .6, pts: K.sup(.7, .56, 2.4, .8) }, { at: 1.5, pts: K.sup(.3, .24, 2.2, .72) }, { at: 1.8, pts: K.sup(.04, .04, 2, .7) }], 0, 0, 0, 0x8d949a, { crease: 1 }); b.ext([[-.8, .78], [.5, .78], [-.4, .82], [-.8, .82]], 3.2, 0, 0, 0, 0x838a90, FLAT); b.loft([{ at: .5, pts: K.sup(.36, .3, 2.2, 1.08) }, { at: 1.05, pts: K.sup(.1, .08, 2.2, 1.0) }], 0, 0, 0, GL, { crease: 1 }); for (const s of [-1, 1]) b.cyl(.09, .5, s * .3, .28, -.3, 'k', { rx: HP, seg: 8 }); });
  });
  /* white watch office with its balcony and square glass room */
  P(b, 6.35, 5.35, -HP, () => {
    const w = 3.0, d = 2.9; bblock(b, w, 3.7, d, 0, 0, 0, { col: REND, base: 0x8c8574, bands: [], par: .16, cap: WF }); b.at(0, 0, d / 2, 0, () => { sash(b, 2.7, 3, 1.15, { w: .52, h: .8, lin: 0, lit: 1, frame: DGN }); sash(b, 2.7, 2, 2.85, { w: .95, h: .86, lin: 0, lit: 1, k: 1, frame: DGN }); }); for (const s of [-1, 1]) b.at(s * w / 2, 0, 0, s * HP, () => { sash(b, 2.4, 2, 2.85, { w: .8, h: .86, lin: 0, frame: DGN }); if (s > 0) { b.box(.8, 1.7, .07, 0, .85, .02, DGN, FLAT); b.box(.6, .5, .04, 0, 1.3, .05, GL); } else sash(b, 2.4, 2, 1.15, { w: .5, h: .8, lin: 0, frame: DGN }); });
    b.box(w + 1.3, .13, d + 1.0, 0, 2.06, .2, WF, { bevel: .03 }); const q = [w / 2 + .58, 2.12, d / 2 + .64], r = -d / 2 - .24; wrail(b, [[-q[0], q[1], r], [-q[0], q[1], q[2]], [q[0], q[1], q[2]], [q[0], q[1], r]], .62); b.at(-w / 2 - .3, 0, -d / 2 - .1, 0, () => 0); b.at(w / 2 + .36, 0, r - .1, [0, 0, 0], () => ladder(b, 2.1, .5));
    b.at(0, 3.78, 0, 0, () => { b.loft([{ at: 0, pts: rect(2.0, 2.0) }, { at: .34, pts: rect(2.04, 2.04) }], 0, 0, 0, WF, { axis: 'y', crease: .3 }); b.loft([{ at: .34, pts: rect(2.0, 2.0) }, { at: 1.3, pts: rect(2.36, 2.36) }], 0, 0, 0, GL, { axis: 'y', crease: .3 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) rod(b, [sx * 1.0, .32, sz * 1.0], [sx * 1.18, 1.32, sz * 1.18], .06, WF, 4); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (const x of [-.34, .34]) rod(b, [x, .32, 1.01], [x * 1.18, 1.32, 1.19], .03, WF, 4); }); b.box(2.9, .16, 2.9, 0, 1.38, 0, WF, { bevel: .04 }); b.box(2.6, .08, 2.6, 0, 1.49, 0, 't', { bevel: .02 }); });
  });
  const rx = 6.35, ry = G + 5.32, rz = 5.35; b.part('radar', [rx, ry, rz]); b.at(rx, ry, rz, 0, () => { b.cyl(.1, .5, 0, .25, 0, 'm', { seg: 8 }); b.box(.4, .24, .34, 0, .55, 0, 'm'); const st = []; for (let i = 0; i <= 6; i++) { const u = i / 6 * 2 - 1, z = -.3 * u * u; st.push({ at: u * 1.1, pts: [[z - .03, 0], [z + .03, 0], [z + .22, .7], [z + .16, .7]] }); } b.loft(st, 0, .62, .1, WF, { axis: 'x', crease: 1.2 }); rod(b, [0, .66, .1], [0, .9, .8], .03, 'm', 3); b.box(.14, .14, .14, 0, .92, .82, 'm'); }); b.part('body'); whip(b, 5.3, G + 3.9, 6.5, 2.2); whip(b, 7.6, G + 3.9, 4.3, 1.6);
  /* signals square, bowser, ordnance, windsock */
  P(b, 6.45, 1.15, 0, () => { b.box(1.5, .05, 1.5, 0, .1, 0, 0x2b2c2b, FLAT); for (const s of [-1, 1]) { b.box(1.6, .07, .12, 0, .1, s * .78, WF, FLAT); b.box(.12, .07, 1.6, s * .78, .1, 0, WF, FLAT); } b.box(.9, .02, .2, 0, .14, .1, 't', FLAT); b.box(.2, .02, .9, 0, .14, 0, 't', FLAT); });
  P(b, 4.35, 1.0, 0, () => fuelTruck(b)); P(b, 4.5, -7.0, .2, () => trolley(b)); P(b, 7.5, 3.0, 0, () => { drum(b, 0, 0, RED); drum(b, -.62, 0, RED); }); P(b, 4.0, 7.2, HP, () => jersey(b, .01));
  b.part('sock', [7.4, G + 3.6, 7.4]); b.lathe([[.26, 0], [.22, .4], [.17, .8], [.12, 1.3]], 7.4, G + 3.6, 7.45, ORG, { seg: 8 }); for (const k of [.3, .9]) b.cyl(.215 - k * .08, .22, 7.4, G + 3.6, 7.45 + k, 'w', { rx: HP, seg: 8 }); b.part('body'); b.cyl(.05, 3.6, 7.4, G + 1.8, 7.4, WF, { seg: 5 });
  P(b, 3.6, -7.6, .5, () => light(b, 4.4, 3)); P(b, 3.9, 7.6, 2.6, () => light(b, 4.4, 3));
  b.meta.h = 7; b.meta.flat = true;
}
function fuelTruck(b) {
  b.box(1.0, .16, 3.4, 0, .5, 0, 'm'); for (const s of [-1, 1]) for (const z of [1.15, -.5, -1.2]) tyre(b, s * .52, .32, z, .32, .24); rb(b, 1.15, .95, .9, 0, 1.05, 1.25, 'p', .1); b.box(1.0, .34, .04, 0, 1.24, 1.7, GL); for (const s of [-1, 1]) b.box(.04, .3, .5, s * .58, 1.24, 1.3, GL); b.loft([{ at: -1.6, pts: K.sup(.9, .7, 3, 1.15) }, { at: -1.5, pts: K.sup(1.12, .92, 3, 1.15) }, { at: .6, pts: K.sup(1.12, .92, 3, 1.15) }, { at: .7, pts: K.sup(.9, .7, 3, 1.15) }], 0, 0, 0, 'p', { crease: .8 }); b.box(.5, .05, 1.9, 0, 1.63, -.45, 'm', FLAT); for (const z of [-1.0, 0]) b.cyl(.14, .1, 0, 1.68, z, 'd', { seg: 8 }); b.box(1.14, .2, .5, 0, 1.3, -.45, YEL, FLAT);
}

/* ---------- power station ---------- */
function power(b) {
  /* brick power house between two cream chimneys on stepped brick pylons */
  const PAR = 0xe6ddc4, cw = 1.5, stackAt = [[-2.95, -2.0], [1.55, -2.0]], top = 8.4;
  P(b, -.7, -2.0, 0, () => {
    bblock(b, 3.4, 3.5, 3.0, 0, 0, 0, { bands: [.95, 3.3], par: .3 }); for (const s of [-1, 1]) b.at(0, 0, s * 1.5, s > 0 ? 0 : PI, () => { for (let i = 0; i < 5; i++) { const x = (i - 2) * .64; b.box(.4, 1.95, .05, x, 2.1, .01, i % 2 ? LIT : GL); for (const q of [-1, 1]) b.box(.07, 2.05, .1, x + q * .22, 2.1, .03, WF, FLAT); for (const y of [1.55, 2.1, 2.65]) b.box(.4, .045, .06, x, y, .02, WF, FLAT); b.box(.6, .12, .14, x, 1.06, .04, STN, FLAT); } });
    b.box(2.6, .55, 1.3, 0, 3.8, 0, WF, FLAT); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.36, .36, .04, -1.05 + i * .42, 3.8, s * .66, LIT); b.box(2.8, .1, 1.5, 0, 4.12, 0, 't', { bevel: .03 });
  });
  stackAt.forEach(([x, z], i) => P(b, x, z, 0, () => {
    b.box(cw + .16, .36, cw + .16, 0, .18, 0, BRK2, { bevel: .04 }); b.box(cw, 4.1, cw, 0, 2.05, 0, BRK, FLAT); for (const y of [.95, 3.3]) b.box(cw + .12, .16, cw + .12, 0, y, 0, STN, { bevel: .03 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (const q of [-.42, 0, .42]) b.box(.16, 1.9, .08, q, 2.15, cw / 2 + .02, BRK, FLAT); }); b.box(cw + .2, .2, cw + .2, 0, 4.15, 0, STN, { bevel: .04 }); b.box(cw - .25, .5, cw - .25, 0, 4.5, 0, BRK, FLAT); b.box(cw - .1, .14, cw - .1, 0, 4.8, 0, STN, { bevel: .03 });
    /* fluted stack */
    const r = .52, n = 16, F = (q, y) => ({ at: y, pts: Array.from({ length: n * 2 }, (_, k) => { const a = k * PI / n, p = q * (k % 2 ? 1 : .94); return [Math.cos(a) * p, Math.sin(a) * p]; }) }); b.loft([F(r, 4.85), F(r * .86, top - .5)], 0, 0, 0, PAR, { axis: 'y', crease: .9, rough: .85 }); b.lathe([[r * .9, top - .5], [r * 1.02, top - .42], [r * 1.02, top - .2], [r * .92, top - .16], [r * .92, top], [r * .66, top], [r * .66, top - .5]], 0, 0, 0, PAR, { axis: 'y', seg: 18 }); b.cyl(r * .67, .02, 0, top - .3, 0, 'k', { seg: 14 }); b.cyl(r * .97, .5, 0, 6.35, 0, 't', { seg: 20 }); for (const y of [6.06, 6.64]) b.cyl(r * .99, .07, 0, y, 0, WF, { seg: 20 });
    b.at(0, 4.85, r * .92, 0, () => ladder(b, 2.7, .26)); b.box(.08, .08, .08, r * .7, top + .06, 0, lamp(0xff3020), FLAT);
  }));
  /* gas turbine set with its filter house, exhaust ducted to the right-hand stack */
  gravel(b, 7.7, 3.9, 0, 1.75); P(b, 1.55, .55, 0, () => {
    b.box(1.7, .16, 3.0, 0, .08, .2, CONC2); rb(b, 1.3, 1.25, 1.7, 0, .82, .1, 'p', .08); for (const s of [-1, 1]) for (let i = 0; i < 5; i++) b.box(.04, .06, 1.1, s * .67, .5 + i * .16, .1, 'k', FLAT); b.box(1.7, 1.5, 1.0, 0, 1.6, 1.25, NIS2, { rough: .6 }); b.box(1.5, .5, .9, 0, .6, 1.25, 'd'); for (let i = 0; i < 6; i++) b.box(1.5, .06, .16, 0, 1.05 + i * .22, 1.78, LEAD, { rx: .5, bevel: 0 }); b.box(1.5, 1.3, .03, 0, 1.6, 1.75, 'k', FLAT); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.14, .06, .8, s * .87, 1.05 + i * .22, 1.25, LEAD, { rz: -s * .5, bevel: 0 }); b.box(1.9, .1, 1.2, 0, 2.4, 1.25, LEAD, { bevel: .03 }); b.tube([[0, 1.4, -.6], [0, 1.9, -1.0], [0, 2.4, -1.4], [0, 2.4, -1.9]], .34, GALV, { seg: 10 });
  });
  /* oil tank in a brick bund, transformers, pylon */
  P(b, -2.7, 1.3, 0, () => { b.lathe([[1.0, 0], [1.0, 1.9], [.95, 1.96], [.4, 2.16], [.001, 2.2]], 0, .05, 0, PAR, { axis: 'y', seg: 22, rough: .5 }); b.cyl(1.02, .34, 0, 1.45, 0, 't', { seg: 22 }); for (const y of [.5, 1.0, 1.92]) b.cyl(1.015, .035, 0, y, 0, LEAD, { seg: 22 }); b.at(0, 0, 1.0, 0, () => ladder(b, 2.0)); for (const s of [-1, 1]) { b.box(2.7, .42, .16, 0, .21, s * 1.3, BRK, FLAT); b.box(2.8, .08, .26, 0, .45, s * 1.3, STN, FLAT); b.box(.16, .42, 2.5, s * 1.3, .21, 0, BRK, FLAT); b.box(.26, .08, 2.6, s * 1.3, .45, 0, STN, FLAT); } });
  b.tube([[-1.7, G + .35, 1.0], [-1.0, G + .3, .9], [-.2, G + .3, .8], [.8, G + .5, .7]], .07, YEL, { seg: 6 });
  P(b, -.35, 2.55, 0, () => { b.at(0, 0, 0, 0, () => xfmr(b)); for (let i = -1; i <= 1; i++) b.tube([[i * .34, 1.8, .2], [i * .5 + 1, 2.6, .1], [i * .3 + 3.4, 3.65, 0]], .02, 'k', { seg: 4 }); });
  P(b, 3.05, 2.6, 0, () => { mast(b, 4.6, .9, .26, 5, 0x98a29e, .05); for (const y of [3.4, 4.1]) { b.box(1.9, .08, .1, 0, y, 0, 0x98a29e); for (const x of [-.85, 0, .85]) b.cyl(.05, .26, x, y - .16, 0, 0x7a4630, { seg: 6 }); } });
  bwall(b, 3.2, -2.1, 3.7, 0, .55); P(b, 3.6, -.6, HP, () => wrail(b, [[-1.6, 0, 0], [1.6, 0, 0]], .8)); P(b, .2, 3.6, 2.9, () => light(b, 3.6));
  b.meta.h = 8.6; b.meta.smoke = stackAt.map(([x, z]) => [x, G + top + .1, z]);
}

/* ---------- logistics depot ---------- */
/* cab-over army lorry; bed 0 = canvas tilt, 1 = open with crates */
function lorry(b, bed = 0, col = 'p') {
  b.box(.9, .2, 3.5, 0, .55, 0, 'm'); for (const s of [-1, 1]) for (const z of [1.25, -.55, -1.2]) tyre(b, s * .5, .33, z, .33, .26); rb(b, 1.2, 1.15, .95, 0, 1.2, 1.3, col, .08); b.box(1.04, .42, .05, 0, 1.45, 1.77, GL); for (const s of [-1, 1]) { b.box(.04, .36, .5, s * .605, 1.45, 1.35, GL); b.cyl(.08, .05, s * .42, .86, 1.78, lamp(0xfff0c8), { rx: HP, seg: 6 }); } b.box(1.22, .2, .16, 0, .7, 1.8, 'd'); b.box(.7, .14, .03, 0, .95, 1.785, 'k', FLAT);
  b.box(1.3, .14, 2.4, 0, .82, -.6, col); if (bed) { for (const s of [-1, 1]) b.box(.06, .34, 2.4, s * .62, 1.04, -.6, col, FLAT); for (const [z, h, c] of [[-1.35, .7, CRATE], [-.55, .9, 0x6b7a4a], [.2, .6, 0xcfd2d0]]) b.box(1.0, h, .7, 0, .9 + h / 2, z, c); } else { b.loft([{ at: -1.8, pts: K.rr(1.3, 1.25, .26, 1.5, 0, 3) }, { at: .58, pts: K.rr(1.3, 1.25, .26, 1.5, 0, 3) }], 0, 0, 0, 0x5b6a3e, { rough: 1, crease: .8, surf: 'fabric' }); for (let i = 0; i < 4; i++) b.loft([{ at: -1.74 + i * .74, pts: K.rr(1.34, 1.29, .28, 1.5, 0, 3) }, { at: -1.68 + i * .74, pts: K.rr(1.34, 1.29, .28, 1.5, 0, 3) }], 0, 0, 0, 0x47552f, { crease: .8 }); b.box(1.0, .9, .03, 0, 1.45, -1.81, 'k', FLAT); }
}
function depot(b) {
  /* three Nissen sheds in a row on a loading bank, each banded in the owner's colour */
  const w = 2.95, L = 5.2, h = 2.05, X = [-3.2, 0, 3.2];
  b.box(9.7, .3, 5.5, 0, G + .15, -2.0, CONC2, { rough: .95 }); b.box(9.72, .1, .12, 0, G + .28, .76, YEL, FLAT);
  X.forEach((x, i) => P(b, x, -2.0, 0, () => b.at(0, .3, 0, 0, () => {
    nissen(b, w, L, { h, sky: 0, open: i !== 2, dw: 1.4, dh: 1.55, ribs: 1, door: DGN }); b.at(0, .1, -.55, HP, () => b.ext(arc(w + .14, h + .07, 16).concat(arc(w - .02, h - .01, 16).reverse()), 1.15, 0, 0, 0, 't', { bevel: 0, crease: .9 }));
    for (const z of [-1.9, .95]) { b.cyl(.13, .34, 0, h + .2, z, GALV, { seg: 8 }); b.cyl(.24, .12, 0, h + .42, z, GALV, { seg: 10, rt: .3 }); } b.box(.7, .4, .1, 0, 1.86, L / 2 - .1, WF, FLAT); b.box(.5, .24, .04, 0, 1.86, L / 2 - .04, LIT); b.box(.3, .08, .3, 0, 2.1, L / 2 + .1, lamp(0xfff0c8), FLAT);
  })));
  for (const x of [-1.6, 1.6]) P(b, x, .55, 0, () => { b.at(0, .3, -.3, 0, () => pallet(b, x < 0 ? 0xcfd2d0 : 0x6b7a4a, .7)); }); for (let i = 0; i < 3; i++) for (const x of [-4.3, 4.3]) b.box(.7, .1, .3, x, G + .25 - i * .1, .95 + i * .26, CONC2, FLAT);
  /* yard: lorries, stores under a net, stacked containers */
  gravel(b, 9.7, 4.0, 0, 2.85); P(b, 0, 2.75, .02, () => lorry(b, 1)); P(b, 2.1, 3.0, -.05, () => lorry(b, 0));
  P(b, -3.1, 2.9, 0, () => { [[-1.0, -.7, 0x6b7a4a, .8], [.2, -.7, CRATE, 1.0], [1.3, -.65, 0xcfd2d0, .7], [-1.0, .55, CRATE, .9], [.2, .6, 0x6b7a4a, .6], [1.3, .55, 0x6b7a4a, 1.0]].forEach((q, i) => b.at(q[0], 0, q[1], (i % 3 - 1) * .06, () => pallet(b, q[2], q[3]))); b.at(-.4, 0, -.2, 0, () => camnet(b, 3.0, 2.8, 2.0, { edge: 1.3 })); });
  P(b, 4.2, 2.7, 0, () => { container(b, 0x3f5a3a, 3.2); b.at(0, 1.6, 0, 0, () => container(b, 0x8a4a34, 3.2)); });
  P(b, -4.6, 4.6, 0, () => { for (let i = 0; i < 3; i++) drum(b, i * .64, 0, i === 1 ? RED : 0x4c5d33); }); bwall(b, 2.6, 3.4, 4.75, 0, .5); P(b, -1.6, 4.7, 2.9, () => light(b, 4.2)); P(b, 4.75, 1.0, -1.8, () => light(b, 4.2));
  b.meta.h = 3.4;
}

/* ---------- Dstl laboratory ---------- */
function tech(b) {
  /* brick laboratory round the foot of a tall pyramid radar mast */
  const NAVY = 0xa7b0b5, NAVY2 = 0x7f8a91; bblock(b, 6.6, 2.7, 3.6, -.3, G, -1.7, { bands: [.95, 2.45], par: .34, roof: 0x65625a }); quoins(b, 6.6, 2.4, 3.6, -.3, G, -1.7);
  P(b, -2.35, .1, 0, () => sash(b, 2.3, 3, 1.65, { w: .5, h: .9, lin: 0, lit: 1 })); P(b, 2.2, .1, 0, () => sash(b, 1.5, 2, 1.65, { w: .5, h: .9, lin: 0, lit: 1, k: 1 })); for (const s of [-1, 1]) P(b, -.3 + s * 3.3, -1.7, s * HP, () => sash(b, 3.0, 4, 1.65, { w: .46, h: .9, lin: 0, lit: 1 })); P(b, -.3, -3.5, PI, () => sash(b, 6, 7, 1.65, { w: .46, h: .9, lin: 0 }));
  /* glazed entrance bay */
  P(b, .15, .1, 0, () => { b.box(2.0, 3.0, 1.3, 0, 1.5, .1, GL); for (let i = 0; i <= 4; i++) b.box(.07, 3.02, .07, -1.0 + i * .5, 1.5, .77, WF, FLAT); for (const y of [.06, 1.0, 1.95, 2.95]) b.box(2.08, .08, 1.4, 0, y, .1, WF, FLAT); b.box(2.3, .14, 1.6, 0, 3.07, .12, 't', { bevel: .03 }); b.box(.9, 1.7, .04, 0, .85, .77, DGN, FLAT); b.box(1.6, .1, .8, 0, .02, 1.2, STN, FLAT); });
  /* the mast: panelled pyramid, platforms, spherical radar head on a turning neck */
  const R = G + 2.7, mz = -1.95, mx = -.3, H = 5.2, sq = (w, y) => ({ at: y, pts: K.rr(w, w, w * .16, 0, 0, 1) }); b.at(mx, R, mz, 0, () => {
    b.box(3.0, .4, 3.0, 0, .2, 0, NAVY2, { bevel: .05 }); b.loft([sq(2.7, .4), sq(1.75, 2.6), sq(1.0, H - .2), sq(.92, H)], 0, 0, 0, NAVY, { axis: 'y', crease: .3, rough: .5, metal: .2, surf: 'steel' }); const W = y => (y < 2.6 ? 2.7 - (y - .4) * .432 : 1.75 - (y - 2.6) * .3125);
    b.box(W(1.55) + .06, .5, W(1.55) + .06, 0, 1.55, 0, 't', { bevel: .04 });
    for (const [y, o] of [[2.6, .4], [4.1, .34]]) { const q = W(y) + o * 2; b.box(q, .08, q, 0, y, 0, NAVY2, { bevel: .02 }); wrail(b, [[q / 2, y, q / 2], [-q / 2, y, q / 2], [-q / 2, y, -q / 2], [q / 2, y, -q / 2], [q / 2, y, q / 2]], .42, 0xc4ccd0); }
    for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { b.at(0, 3.32, .74, [-.2, 0, 0], () => { b.box(.62, .8, .1, 0, 0, 0, 0xc9cfcf, { bevel: .03 }); b.box(.5, .66, .03, 0, 0, .06, 'd', FLAT); }); b.box(.34, .3, .05, .5, 1.05, W(1.05) / 2 - .01, 'k', { rx: -.21, bevel: 0 }); });
    for (const s of [-1, 1]) { b.box(1.1, .07, .07, s * 1.0, 4.55, 0, NAVY2, FLAT); for (const q of [.7, 1.45]) b.cyl(.03, .8, s * q, 4.9, 0, WF, { seg: 5 }); b.box(.1, .1, .1, s * 1.5, 4.6, 0, lamp(s > 0 ? 0x50ff80 : 0xff4030), FLAT); } b.cyl(.42, .26, 0, H + .1, 0, NAVY2, { seg: 14 });
  });
  const ry = R + H + .22; b.part('radar', [mx, ry, mz]); b.at(mx, ry, mz, 0, () => { b.cyl(.34, .22, 0, .1, 0, 'd', { seg: 14 }); b.sph(.86, 0, .98, 0, 0xdfe3e2, { seg: 20, rough: .4 }); for (const s of [-1, 1]) { b.cyl(.66, .12, 0, .98, s * .62, 0xb4bcc0, { rx: HP, seg: 18 }); b.cyl(.56, .05, 0, .98, s * .69, 0x4a545a, { rx: HP, seg: 18 }); } b.torus(.865, .02, 0, .98, 0, 0x9aa4a8, { rx: HP, seg: 20 }); b.cyl(.2, .12, 0, 1.84, 0, 0xb4bcc0, { seg: 10 }); }); b.part('body');
  /* roof plant, laboratory flues, small dome */
  for (let i = 0; i < 3; i++) b.at(2.3, R, -3.05 + i * .75, 0, () => { b.cyl(.13, 1.5, 0, .75, 0, 0xc4c9c8, { seg: 8, metal: .6, rough: .35 }); b.cyl(.2, .16, 0, 1.52, 0, 0xc4c9c8, { seg: 8, rt: .5, metal: .6 }); }); b.at(-3.0, R, -2.9, 0, () => ac(b, .9)); b.at(-2.9, R, -.9, 0, () => { b.cyl(.36, .24, 0, .12, 0, STN, { seg: 12 }); b.sph(.46, 0, .5, 0, WF, { seg: 14, rough: .35 }); });
  /* proving pad with a drone on it, lawn */
  P(b, -2.1, 2.45, 0, () => { b.box(2.6, .06, 2.2, 0, .03, 0, ASPH); b.lathe([[.78, 0], [.95, 0], [.95, .02], [.78, .02]], 0, .065, 0, 't', { axis: 'y', seg: 24 }); b.box(.5, .16, .8, 0, .45, 0, 'p', { bevel: .04 }); for (const s of [-1, 1]) { b.box(.05, .3, .5, s * .2, .2, 0, 'm', FLAT); for (const t of [-1, 1]) { rod(b, [s * .2, .47, t * .25], [s * .62, .52, t * .56], .035, 'd', 4); b.cyl(.05, .12, s * .62, .56, t * .56, 'm', { seg: 6 }); b.cyl(.36, .012, s * .62, .63, t * .56, 0x3a3e40, { seg: 12 }); } } });
  lawn(b, 3.0, 1.9, 2.25, 2.6); hedge(b, 2.9, 2.25, 3.75, 0, .5); P(b, 2.9, 2.5, 0, () => { b.cyl(.09, .9, 0, .45, 0, WOOD, { seg: 6 }); b.sph(.62, 0, 1.35, 0, 0x4a6b2a, { seg: 9, rough: 1, sy: 1.15 }); }); P(b, 3.7, -.2, 0, () => light(b, 3.2)); P(b, -3.7, .7, 0, () => { b.box(.5, .7, .4, 0, .35, 0, DGN); });
  b.meta.h = 9.5;
}

/* ---------- signals hub ---------- */
function relay(b) {
  /* self-supporting steel tower with cantilevered aerial platforms, a signals hut at its foot */
  const H = 13, ST = 0xa3adab, mx = -.95, mz = -.95; P(b, mx, mz, 0, () => {
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.7, .4, .7, sx * 1.2, .2, sz * 1.2, STN, { bevel: .05 }); mast(b, H, 2.4, .62, 8, ST, .075);
    [[5.2, 2.6], [8.3, 2.2], [11.2, 1.8]].forEach(([y, w], i) => { b.box(w, .1, .5, 0, y, 0, WOOD, FLAT); b.box(.5, .1, w, 0, y, 0, WOOD, FLAT); b.box(1.3, .11, 1.3, 0, y, 0, WOOD, FLAT); wrail(b, [[.65, y, .65], [-.65, y, .65], [-.65, y, -.65], [.65, y, -.65], [.65, y, .65]], .4, ST);
      for (let k = 0; k < 4; k++) b.at(0, y, 0, k * HP, () => { rod(b, [0, -.05, w / 2 - .1], [0, -.75, .5], .035, ST, 4); if ((k + i) % 2) { b.cyl(.44 - i * .06, .3, 0, .42, w / 2 + .05, 0xe9ebe8, { rx: HP, seg: 14 }); b.cyl(.38 - i * .06, .04, 0, .42, w / 2 + .21, 0xc3c8c8, { rx: HP, seg: 14 }); b.cyl(.05, .5, 0, .2, w / 2 - .1, 'm', { seg: 5 }); } else { b.box(.24, 1.35, .14, 0, .5, w / 2, 0xe9ebe8, { bevel: .03 }); } }); });
    b.box(.86, .1, .86, 0, H, 0, 't', { bevel: .02 }); b.box(.9, .7, .9, 0, H - .55, 0, 't', { bevel: .03 }); for (const [x, z, h] of [[-.3, -.3, 1.7], [.3, -.3, 1.4], [0, .3, 2.3]]) b.cyl(.03, h, x, H + h / 2, z, WF, { seg: 5 }); b.box(.13, .16, .13, .3, H + .1, .3, lamp(0xff3020), FLAT); b.at(1.2 * .72, 0, 0, HP, () => 0);
  });
  P(b, 1.75, -1.1, 0, () => { nissen(b, 2.1, 3.2, { sky: 1 }); b.at(0, .1, -.3, HP, () => b.ext(arc(2.24, 1.16, 14).concat(arc(2.08, 1.08, 14).reverse()), .8, 0, 0, 0, 't', { bevel: 0, crease: .9 })); });
  b.box(1.7, .2, 1.7, 1.75, G + .1, 1.85, STN, { bevel: .04 }); b.part('radar', [1.75, G + .2, 1.85]); b.at(1.75, G + .2, 1.85, 0, () => dish(b, 1.05, .72, WF)); b.part('body');
  P(b, -1.55, 1.95, HP, () => genset(b)); b.tube([[-.8, G + .06, 1.6], [-.2, G + .06, .8], [.7, G + .3, -.3]], .045, 'k', { seg: 4 }); P(b, 2.8, -2.8, 0, () => 0); bwall(b, 2.2, -1.6, 2.78, 0, .55); hedge(b, 2.4, -2.72, .4, HP, .55);
  b.meta.h = 13;
}

/* ---------- light gun pit ---------- */
function turret(b) {
  /* 105 mm light gun on its turntable in a brick-faced horseshoe, net thrown back over the rear wall */
  b.cyl(1.5, .08, 0, G + .04, 0, CONC2, { seg: 24 }); b.lathe([[1.28, 0], [1.4, 0], [1.4, .05], [1.28, .05]], 0, G + .08, 0, 'm', { axis: 'y', seg: 28 }); b.lathe([[1.46, 0], [1.56, 0], [1.56, .03], [1.46, .03]], 0, G + .06, 0, 't', { axis: 'y', seg: 28 });
  const ring = (r0, r1, y0, y1, a0, a1, col, bevel = 0) => { const n = 16, q = r => Array.from({ length: n + 1 }, (_, i) => { const a = a0 + (a1 - a0) * i / n; return [Math.sin(a) * r, Math.cos(a) * r]; }); b.extUp(q(r1).concat(q(r0).reverse()), y1 - y0, 0, G + y0, 0, col, { bevel, crease: .5 }); };
  ring(1.62, 1.9, 0, .62, .75, TAU - .75, BRK); ring(1.57, 1.94, .62, .72, .72, TAU - .72, STN, .02); P(b, 0, 0, PI, () => bagRing(b, 1.75, -1.7, 1.7, 1, .7));
  for (const s of [-1, 1]) { b.box(.42, .98, .42, s * 1.24, G + .49, 1.27, BRK, FLAT); b.box(.54, .12, .54, s * 1.24, G + 1.02, 1.27, STN, { bevel: .03 }); b.box(.3, .3, .3, s * 1.24, G + 1.2, 1.27, 't', { bevel: .05 }); }
  /* ready-round locker, shells, net on poles */
  P(b, -1.35, -1.35, .78, () => { b.box(.9, .56, .5, 0, .9, 0, DGN); b.box(.96, .05, .56, 0, 1.2, 0, STN); }); b.at(0, G + .3, -1.3, 0, () => { const hf = (u, v) => 1.5 - .5 * (v + 1) * .1 - .22 * (1 - u * u) + .03 * Math.sin(u * 9 + v * 5) - (v < -.6 ? (-.6 - v) * 1.4 : 0); sheet(b, 3.3, 1.35, hf, [0xffffff, 0, 1, 0, 0, 1, 8], { nx: 12, nz: 7, jag: .04, surf: 'fabric' }); for (let i = 0; i < 16; i++) { const u = -.88 + (i * 37 % 19) / 10.2, v = -.55 + (i * 53 % 17) / 12; b.box(.24, .02, .16, u * 1.6, hf(u, v) + .02, v * .67, [0x55673a, 0x2c3320, 0x6d7a45][i % 3], { ry: i * 1.3, rough: 1, bevel: 0 }); } }); for (const s of [-1, 1]) { b.cyl(.035, 1.75, s * 1.5, G + .9, -.72, WOOD, { seg: 5 }); rod(b, [s * 1.55, G + 1.78, -.7], [s * 1.9, G + .1, .1], .01, 0xcfc8a8, 3); }
  for (let i = 0; i < 5; i++) b.at(1.12 - (i % 3) * .17, G + .08 + (i > 2 ? .15 : 0) + .08, -.98 - (i > 2 ? .02 : 0), 0, () => { b.cyl(.07, .5, 0, 0, 0, 0xb89448, { rx: HP, seg: 8 }); b.cyl(.07, .2, 0, 0, .34, OD, { rx: HP, seg: 8, rt: .4 }); });
  b.part('turret', [0, G + .1, 0]); b.at(0, G + .1, 0, 0, () => {
    /* bowed trail, wheels, saddle */
    for (const s of [-1, 1]) { wheelOf(b, .4, .22, s * .68, .4, .12); b.tube([[s * .34, .5, .16], [s * .42, .42, -.35], [s * .3, .24, -.95], [0, .16, -1.22]], .055, 'p', { seg: 7 }); } b.box(1.3, .12, .16, 0, .42, .12, 'p'); b.box(.26, .07, .3, 0, .12, -1.2, 'm'); for (const s of [-1, 1]) b.ext([[-.24, .4], [.3, .4], [.2, 1.0], [-.02, 1.08], [-.2, .9]], .07, s * .22, 0, 0, 'p', { bevel: .015 });
    /* shield */
    for (const s of [-1, 1]) { b.box(.42, .82, .035, s * .47, .92, .38, 'p', { rx: -.1, bevel: 0 }); b.box(.14, .1, .05, s * .42, 1.12, .375, GL); } b.box(.52, .22, .035, 0, 1.36, .34, 'p', { rx: -.1, bevel: 0 }); b.box(.3, .24, .02, .5, .8, .41, 't', FLAT); b.box(.1, .24, .1, -.38, 1.1, .02, 'm'); b.cyl(.09, .05, .36, .86, -.1, 'm', { rz: HP, seg: 10 });
    b.at(-.62, -.02, -.62, .3, () => crewer(b));
  });
  b.part('barrel', [0, G + 1.02, .02], 'turret'); b.at(0, G + 1.02, .02, 0, () => {
    b.box(.2, .14, 1.5, 0, -.1, .28, 'p', { bevel: .03 }); b.cyl(.06, .9, 0, .15, .3, 'p', { rx: HP, seg: 8 }); b.box(.26, .27, .34, 0, .02, -.46, 'm', { bevel: .03 }); b.lathe([[.1, -.3], [.1, .5], [.075, .56], [.068, 1.75], [.075, 1.78], [.12, 1.82], [.12, 2.06], [.075, 2.1], [.045, 2.1], [.045, 1.9]], 0, .02, 0, 'p', { seg: 12 }); b.cyl(.124, .05, 0, .02, 1.94, 'k', { rx: HP, seg: 12 }); b.cyl(.105, .12, 0, .02, 1.2, 't', { rx: HP, seg: 12 });
  });
  b.meta.muzzle = [0, G + 1.04, 2.14]; b.meta.recoil = .22; b.meta.elev = .12; b.meta.h = 2.3;
}
const crewer = b => crewGunner(b, 'b_rifle', 0, 0, 0, [1.05, .3]);

/* ---------- Sky Sabre battery ---------- */
function aa(b) {
  /* lorry-bed launcher: a square block of eight vertical canisters on a slewing base, lattice brace and rear jacks */
  bwall(b, 2.9, 0, 1.86, 0, .42); for (const s of [-1, 1]) P(b, s * 1.86, 0, HP, () => bagWall(b, 2.9, 3)); b.box(3.3, .05, 3.3, 0, G + .025, -.1, GRVL, { rough: 1, bevel: 0 });
  b.box(1.35, .2, 3.3, 0, G + .62, -.1, 'p', { bevel: .03 }); b.box(1.5, .07, 2.4, 0, G + .75, -.4, 'd'); for (const s of [-1, 1]) for (const z of [-1.3, -.62, .9]) wheelOf(b, .33, .24, s * .66, G + .33, z); for (const s of [-1, 1]) for (const z of [-1.55, .35]) { b.box(.75, .1, .12, s * .95, G + .56, z, 'p'); b.cyl(.05, .5, s * 1.3, G + .3, z, 's', { seg: 6 }); b.box(.32, .06, .32, s * 1.3, G + .05, z, 'm'); }
  rb(b, 1.3, .72, .62, 0, G + 1.06, 1.2, 'p', .06); b.box(1.12, .36, .04, 0, G + 1.18, 1.52, GL); for (const s of [-1, 1]) b.cyl(.07, .04, s * .46, G + .84, 1.52, lamp(0xfff0c8), { rx: HP, seg: 6 }); b.box(1.34, .06, .5, 0, G + 1.45, 1.16, 't', { bevel: .02 }); b.box(.9, .3, .4, 0, G + .95, .68, 'd'); whip(b, -.52, G + 1.42, .98, 1.3);
  b.part('turret', [0, G + .8, -.62]); b.lathe([[.001, 0], [.62, 0], [.62, .1], [.5, .16], [.001, .16]], 0, G + .8, -.62, 'm', { axis: 'y', seg: 18 });
  for (const s of [-1, 1]) b.ext([[-1.24, .92], [-.05, .92], [-.38, 1.42], [-.9, 1.42]].map(q => [q[0], q[1] + G]), .1, s * .62, 0, 0, 'p', { bevel: .02 });
  b.part('barrel', [0, G + 1.25, -.62], 'turret'); b.at(0, G + 1.0, -.62, 0, () => {
    b.box(1.12, .14, 1.12, 0, .1, 0, 'd', { bevel: .03 }); for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) { if (i === 1 && j === 1) continue; const x = (i - 1) * .355, z = (j - 1) * .355; b.box(.32, 2.35, .32, x, 1.35, z, 'p', { bevel: .03 }); b.box(.26, .06, .26, x, 2.55, z, 0xd9d4c4, { bevel: .02 }); b.cyl(.09, .03, x, 2.59, z, 'k', { seg: 8 }); }
    b.box(.3, 2.1, .3, 0, 1.2, 0, 'k', FLAT); for (const y of [.5, 1.3, 2.2]) for (const k of [0, 1, 2, 3]) b.at(0, y, 0, k * HP, () => b.box(1.14, .1, .05, 0, 0, .55, 'd', FLAT)); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => b.box(1.06, .34, .03, 0, 1.76, .55, 't', FLAT));
  });
  /* radar mast on the bed behind the pack */
  b.part('body'); P(b, -1.32, -1.32, 0, () => { b.box(.56, .5, .56, 0, .25, 0, DGN); b.cyl(.05, 2.7, 0, 1.6, 0, 'm', { seg: 6 }); }); b.part('radar', [-1.32, G + 2.95, -1.32]); b.at(-1.32, G + 2.95, -1.32, 0, () => { b.cyl(.12, .14, 0, .02, 0, 'd', { seg: 10 }); b.box(.86, .46, .13, 0, .34, 0, WF, { bevel: .04, rx: -.12 }); b.box(.76, .36, .02, 0, .34, .08, 'd', { rx: -.12, bevel: 0 }); }); b.part('body');
  P(b, 1.35, -1.4, .2, () => { b.box(.36, .36, 1.0, 0, .18, 0, 0x5b6a3e); b.box(.36, .36, 1.0, 0, .55, 0, 0x5b6a3e, { ry: .08 }); });
  b.meta.muzzle = [.35, G + 3.65, -.27]; b.meta.muzzle2 = [-.35, G + 3.65, -.97]; b.meta.elev = 0; b.meta.recoil = 0; b.meta.h = 3.9;
}

/* ---------- strategic strike cell ---------- */
/* long-range cruise missile: boxy body, folding wings, twin tails */
function shadow(b, k = 1, col = 0xc6cbbd) {
  const W = 0xa3ab98, r = (w, h, y = 0) => K.rr(w * k, h * k, .09 * k, y * k, 0, 2); b.loft([{ at: -1.75 * k, pts: r(.36, .32) }, { at: -1.4 * k, pts: r(.5, .44) }, { at: .9 * k, pts: r(.5, .44) }, { at: 1.5 * k, pts: r(.38, .3, -.03) }, { at: 1.88 * k, pts: r(.2, .1, -.09) }], 0, 0, 0, col, { crease: .5 });
  b.ext([[-.6 * k, .22 * k], [.3 * k, .22 * k], [-.25 * k, .26 * k], [-.6 * k, .26 * k]], 2.1 * k, 0, 0, 0, W, FLAT); for (const s of [-1, 1]) b.box(.04, .5 * k, .44 * k, s * .28 * k, .3 * k, -1.45 * k, W, { rz: -s * .5, bevel: 0 }); b.box(.53 * k, .47 * k, .3 * k, 0, 0, .55 * k, 't', { bevel: .02 }); b.cyl(.14 * k, .1, 0, 0, -1.78 * k, 'k', { rx: HP, seg: 10 });
}
function strike(b) {
  /* turfed command bunker with a radome, two raised ramps with cruise missiles, a loading gantry */
  const turf = (w, d, h, x, z) => b.at(x, G, z, 0, () => { b.loft([{ at: 0, pts: K.rr(w, d, .8, 0, 0, 3) }, { at: h * .7, pts: K.rr(w - 1.3, d - 1.3, .7, 0, 0, 3) }, { at: h, pts: K.rr(w - 2.4, d - 2.4, .5, 0, 0, 3) }], 0, 0, 0, LAWN, { axis: 'y', crease: .9, rough: 1 }); });
  turf(11.2, 5.4, 2.6, 0, -3.1);
  /* portals */
  P(b, 0, -.62, 0, () => { for (const x of [-3.7, 0, 3.7]) { b.box(2.2, 2.0, 1.2, x, 1.0, -.2, BRK, FLAT); b.box(2.4, .24, 1.5, x, 2.1, -.1, STN, { bevel: .04 }); b.box(2.0, .06, 1.1, x, 2.24, -.1, 't', { bevel: .02 }); b.box(1.3, 1.55, .06, x, .78, .42, x ? DGN : 'k'); if (!x) { b.box(1.3, .3, .05, 0, 1.4, .45, lamp(0xff9a40), FLAT); } for (const s of [-1, 1]) { b.box(.1, 1.7, .1, x + s * .7, .85, .43, WF, FLAT); b.ext([[-.9, 0], [.9, 0], [.9, .5], [-.9, 1.7]], .22, x + s * 1.2, 0, .8, BRK, FLAT); bar(b, [x + s * 1.2, 1.74, -.1], [x + s * 1.2, .54, 1.7], .32, .08, STN); } b.box(1.5, .1, .1, x, 1.64, .43, WF, FLAT); } for (const x of [-1.85, 1.85]) b.box(1.1, .5, .06, x, 1.72, -.62, 't', FLAT); });
  /* giant golf ball */
  b.at(-3.0, G + 2.35, -3.2, 0, () => { b.cyl(1.5, .7, 0, .1, 0, BRK, { seg: 24 }); b.cyl(1.6, .12, 0, .5, 0, STN, { seg: 24 }); golf(b, 1.85, 1.75); }); b.at(3.3, G + 2.5, -3.3, 0, () => { b.box(2.0, .5, 1.6, 0, 0, 0, BRK, FLAT); b.box(2.14, .1, 1.74, 0, .28, 0, STN); b.at(-.3, .3, 0, .4, () => dish(b, 1.0, .8, WF)); }); for (const x of [.6, 1.5]) b.at(x, G + 2.5, -3.6, 0, () => vent(b, .28, .9)); b.at(.5, G + 2.4, -2.3, 0, () => { mast(b, 3.6, .5, .24, 5, 0xa3adab, .035); b.box(.1, .1, .1, 0, 3.7, 0, lamp(0xff3020)); });
  /* ramps */
  b.box(11.4, .05, 5.0, 0, G + .025, 3.3, ASPH, { rough: .9 }); for (const x of [-3.7, 3.7]) P(b, x, 2.9, 0, () => {
    b.box(2.4, .06, 4.8, 0, .06, .1, CONC2, FLAT); for (const s of [-1, 1]) for (let i = 0; i < 9; i++) b.box(.16, .02, .28, s * 1.1, .1, -2.0 + i * .52, i % 2 ? 'k' : YEL, FLAT);
    for (const s of [-1, 1]) { b.box(.2, .3, 4.0, s * .55, .24, 0, 'p'); bar(b, [s * .55, .35, -1.8], [s * .5, 2.25, 1.75], .18, .24, 'p'); bar(b, [s * .55, .3, 1.5], [s * .5, 1.75, .95], .14, .14, 'd'); bar(b, [s * .55, .3, .4], [s * .5, 1.15, -.2], .12, .12, 'd'); rod(b, [s * .55, .35, .3], [s * .5, 1.7, .9], .05, 's', 6); } for (const t of [0, .33, .66, 1]) b.box(1.1, .1, .14, 0, .4 + t * 1.85, -1.75 + t * 3.45, 'd', FLAT);
    b.at(0, 1.82, .1, [-.49, 0, 0], () => { b.box(.4, .14, 4.0, 0, -.4, 0, 'm'); shadow(b, 1.32); }); for (const s of [-1, 1]) b.box(.26, .9, .26, s * 1.35, .45, -1.9, 'd');
  });
  /* the third missile on its loader between them */
  P(b, 0, 2.9, 0, () => { b.box(1.0, .14, 3.6, 0, .5, 0, YEL); for (const s of [-1, 1]) for (const z of [-1.3, -.8, 1.2]) wheelOf(b, .24, .16, s * .5, .24, z, YEL); for (const z of [-.9, .8]) b.box(.6, .34, .14, 0, .7, z, 'm'); b.at(0, 1.12, 0, 0, () => shadow(b, 1.32)); rod(b, [0, .4, 1.8], [0, .3, 2.7], .035, 'm', 4); });
  for (const s of [-1, 1]) { bwall(b, 4.6, s * 3.3, 5.75, 0, .5); P(b, s * 5.55, -.1, s * -.6, () => light(b, 4.6)); hedge(b, 3.6, s * 5.7, 3.4, HP, .5); }
  b.meta.h = 7;
}

/* ---------- satellite ground station ---------- */
function intel(b) {
  /* one very large dish on a brick drum, three radomes on a berm, a control range */
  const px = 1.75, pz = -1.35; b.at(px, G, pz, 0, () => { b.cyl(2.15, 1.7, 0, .85, 0, BRK, { seg: 24 }); b.cyl(2.22, .3, 0, .15, 0, BRK2, { seg: 24 }); b.cyl(2.3, .16, 0, 1.75, 0, STN, { seg: 24 }); for (let k = 0; k < 8; k++) b.at(0, 0, 0, k * TAU / 8 + .2, () => { b.box(.5, .8, .06, 0, .95, 2.14, WF, FLAT); b.box(.38, .68, .05, 0, .95, 2.17, k % 3 ? GL : WARM); }); b.cyl(1.6, .4, 0, 1.95, 0, 'm', { seg: 20 });
    const Rr = 3.15; for (const s of [-1, 1]) { bar(b, [s * 1.15, 2.1, -.75], [s * .85, 3.7, -.1], .22, .22, WF); bar(b, [s * 1.15, 2.1, .75], [s * .85, 3.7, -.1], .22, .22, WF); b.cyl(.3, .24, s * .85, 3.7, -.1, 'm', { rz: HP, seg: 12 }); } b.box(1.6, .3, 1.7, 0, 2.2, 0, 'd');
    b.at(0, 3.7, -.1, [-.82, .5, 0], () => { const d = .95, pr = [[.3, -.1]]; for (let i = 1; i <= 7; i++) pr.push([Rr * i / 7, d * (i / 7) ** 2 - .1]); for (let i = 7; i >= 0; i--) pr.push([Math.max(.001, Rr * i / 7), d * (i / 7) ** 2]); b.lathe(pr, 0, 0, .5, 0xeceae2, { seg: 32, rough: .45 }); b.torus(Rr, .05, 0, 0, .5 + d - .04, 't', { seg: 32 }); b.lathe([[.001, .02], [.62, .045], [.62, .055], [.001, .055]], 0, 0, .5, 't', { seg: 24 }); b.lathe([[.001, -.5], [.8, -.5], [1.0, .1], [.95, .42], [.001, .42]], 0, 0, 0, 0xb4bab8, { seg: 16 });
      for (let k = 0; k < 12; k++) { const a = k * TAU / 12; bar(b, [Math.cos(a) * .85, Math.sin(a) * .85, .2], [Math.cos(a) * Rr * .92, Math.sin(a) * Rr * .92, .5 + d * .76], .06, .12, 0xb4bab8); } for (let k = 0; k < 4; k++) { const a = k * HP + .78; rod(b, [Math.cos(a) * Rr * .62, Math.sin(a) * Rr * .62, .5 + d * .38], [0, 0, 2.75], .045, 0xb4bab8, 5); } b.cyl(.36, .12, 0, 0, 2.75, 0xeceae2, { rx: HP, seg: 14 }); b.cyl(.2, .5, 0, 0, .78, 'm', { rx: HP, seg: 10, rt: .6 }); b.box(.9, .8, .6, 0, 0, -.55, 'm'); });
  });
  /* golf balls */
  b.at(-3.0, G, -2.9, 0, () => { b.loft([{ at: 0, pts: K.rr(3.8, 3.9, .8, 0, 0, 3) }, { at: .8, pts: K.rr(2.9, 3.0, .6, 0, 0, 3) }], 0, 0, 0, LAWN, { axis: 'y', crease: .9, rough: 1 }); }); b.at(-3.1, G + .75, -3.2, 0, () => { b.cyl(1.05, .4, 0, .15, 0, BRK, { seg: 20 }); b.cyl(1.12, .08, 0, .38, 0, STN, { seg: 20 }); golf(b, 1.32, 1.35); }); b.at(-3.55, G, .05, 0, () => { b.cyl(.85, .5, 0, .25, 0, BRK, { seg: 18 }); b.cyl(.92, .08, 0, .52, 0, STN, { seg: 18 }); golf(b, 1.05, 1.3); }); 
  /* control range */
  P(b, -2.3, 3.0, 0, () => { gable(b, 4.4, 2.3, 2.0, 1.0); b.at(-.4, 0, 1.15, 0, () => sash(b, 3.0, 4, 1.15, { w: .44, h: .74, lit: 1, lin: 0 })); b.at(1.6, 0, 1.15, 0, () => { b.box(.86, 1.7, .08, 0, .85, .02, WF, FLAT); b.box(.66, 1.54, .06, 0, .78, .06, DGN); }); for (const s of [-1, 1]) b.at(s * 2.2, 0, 0, s * HP, () => sash(b, 1.6, 2, 1.15, { w: .4, h: .7, lin: 0 })); pots(b, -1.9, 2.8, 0, .9, 2, HP); const [y, z, rx] = slope(2.3, 2.0, 1.0, .72); b.box(1.7, .05, .8, .3, y + .05, z, 't', { rx, bevel: .015 }); });
  P(b, 2.6, 3.4, 0, () => genset(b)); P(b, 4.0, 3.2, .5, () => dish(b, .75, .8, WF)); lawn(b, 2.0, .9, 1.4, 4.4); b.tube([[2.2, G + .06, 2.4], [2.0, G + .06, 1.6], [1.8, G + .3, .7]], .05, 'k', { seg: 4 }); P(b, 4.6, 4.6, -2.4, () => light(b, 3.8)); P(b, -4.6, 1.5, 1.6, () => light(b, 3.8)); hedge(b, 2.6, 4.7, .6, HP, .5);
  b.meta.h = 7; b.meta.pad = [px, G + .66, pz];
}

/* ---------- sangar, watchtower ---------- */
function bunker(b) {
  /* hexagonal brick pillbox under a thick slab, turf and a net on top */
  b.loft([{ at: 0, pts: hex(1.82) }, { at: .86, pts: hex(1.76) }], 0, G, 0, BRK, { axis: 'y', crease: .3 }); b.loft([{ at: 0, pts: hex(1.9) }, { at: .22, pts: hex(1.88) }], 0, G, 0, BRK2, { axis: 'y', crease: .3 }); b.loft([{ at: .86, pts: hex(1.52) }, { at: 1.22, pts: hex(1.52) }], 0, G, 0, 'k', { axis: 'y', crease: .3 });
  for (let k = 0; k < 6; k++) { const a = k * TAU / 6; b.at(0, G, 0, a, () => b.box(.34, .4, .34, 1.62, 1.04, 0, BRK, FLAT)); b.at(0, G, 0, a + TAU / 12 + HP, () => { b.box(1.5, .1, .42, 0, .88, 1.42, STN, FLAT); }); }
  b.loft([{ at: 1.22, pts: hex(1.98) }, { at: 1.5, pts: hex(1.98) }, { at: 1.6, pts: hex(1.86) }], 0, G, 0, CONC2, { axis: 'y', crease: .3, rough: .95 }); b.loft([{ at: 1.6, pts: hex(1.62) }, { at: 1.78, pts: hex(1.3) }], 0, G, 0, LAWN, { axis: 'y', crease: .9, rough: 1 }); for (let k = 0; k < 3; k++) b.at(0, G, 0, (k - 1) * TAU / 6, () => b.box(1.5, .2, .05, 0, 1.38, 1.735, 't', FLAT));
  P(b, 0, 0, 0, () => bagRing(b, 1.2, -1.1, 1.1, 2, 1.62)); b.box(.7, .5, .7, 0, G + 1.95, -.5, BRK, FLAT); b.box(.84, .1, .84, 0, G + 2.23, -.5, STN, { bevel: .02 }); b.cyl(.05, .5, 0, G + 2.5, -.5, 'm', { seg: 6 }); whip(b, -.9, G + 1.75, -.7, 1.6);
  for (const s of [-1, 1]) b.at(s * .3, G + 1.04, 1.5, s * .15, () => { b.cyl(.03, .7, 0, 0, .25, 'm', { rx: HP, seg: 6 }); });
  P(b, 0, 1.75, 0, () => { bagWall(b, 1.7, 2); }); for (const s of [-1, 1]) P(b, s * 1.52, .88, s * 1.05, () => bagWall(b, 1.5, 2)); P(b, 0, -1.7, PI, () => { b.box(.9, 1.15, .3, 0, .57, .02, BRK, FLAT); b.box(.66, 1.0, .06, 0, .5, .19, DGN); });
  b.meta.h = 2.3;
}
function tower(b) {
  /* brick base, green corrugated watch cabin with all-round glass and a searchlight */
  const H = 3.5; b.box(2.0, H, 2.0, 0, G + H / 2, 0, BRK, FLAT); b.box(2.16, .4, 2.16, 0, G + .2, 0, BRK2, { bevel: .04 }); b.box(2.1, .14, 2.1, 0, G + 1.9, 0, STN, { bevel: .03 }); quoins(b, 2.0, H - .3, 2.0, 0, G, 0); for (let k = 0; k < 4; k++) b.at(0, G, 0, k * HP, () => { b.at(0, 0, 1.0, 0, () => { sash(b, 0, 1, 2.65, { w: .5, h: .74 }); if (k !== 2) sash(b, 0, 1, k ? 1.0 : 1.35, { w: .4, h: k ? .6 : .01, lin: 0 }); }); for (const x of [-.8, .8]) b.ext([[0, 2.95], [.42, 3.4], [0, 3.4]], .14, x, 0, 1.0, WF, FLAT); });
  P(b, 0, 1.02, 0, () => { b.box(.86, 1.66, .08, 0, .83, .02, WF, FLAT); b.box(.66, 1.5, .06, 0, .76, .06, DGN); }); b.box(2.95, .14, 2.95, 0, G + H, 0, WF, { bevel: .03 }); wrail(b, [[1.42, G + H + .07, 1.42], [-1.42, G + H + .07, 1.42], [-1.42, G + H + .07, -1.42], [1.42, G + H + .07, -1.42], [1.42, G + H + .07, 1.42]], .6);
  b.at(0, G + H + .07, 0, 0, () => { b.box(1.9, .8, 1.9, 0, .4, 0, NIS, { rough: .6, bevel: 0 }); b.box(1.8, .75, 1.8, 0, 1.15, 0, GL); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (const x of [-.9, -.3, .3, .9]) b.box(.08, .78, .08, x, 1.15, .9, WF, FLAT); b.box(1.9, .08, .1, 0, .82, .91, WF, FLAT); }); b.loft([{ at: 1.52, pts: rect(2.6, 2.6) }, { at: 1.62, pts: rect(2.6, 2.6) }], 0, 0, 0, WF, { axis: 'y', crease: .3 }); b.loft([{ at: 1.62, pts: rect(2.5, 2.5) }, { at: 2.3, pts: rect(.3, .3) }], 0, 0, 0, 't', { axis: 'y', crease: .2 }); b.cyl(.05, .8, 0, 2.6, 0, 'm', { seg: 5 }); b.box(.1, .1, .1, 0, 3.02, 0, lamp(0xff3020), FLAT); });
  b.at(1.15, G + H + .07, 1.15, .7, () => { b.cyl(.04, .7, 0, .35, 0, 'm', { seg: 5 }); b.cyl(.24, .3, 0, .82, .02, DGN, { rx: HP, seg: 12 }); b.cyl(.2, .04, 0, .82, .18, lamp(0xfff4d0), { rx: HP, seg: 12 }); }); b.at(-1.02, G, -.2, -HP, () => ladder(b, H + .5)); for (const s of [-1, 1]) P(b, s * 1.45, 1.3, 0, () => bagWall(b, .9, 3)); P(b, 1.5, -.3, HP, () => bagWall(b, 1.7, 2));
  b.meta.h = H + 2.4;
}

/* ---------- field works ---------- */
function traps(b) {
  /* wartime anti-tank cubes in a staggered pair of rows, lifting eyes and painted tops */
  [[-1.25, -.8, 0], [.05, -.95, .06], [1.3, -.75, -.05], [-.65, .75, -.08], [.65, .85, .05]].forEach(([x, z, ry], i) => b.at(x, G, z, ry, () => { b.loft([{ at: 0, pts: K.rr(.98, .98, .05, 0, 0, 1) }, { at: .92, pts: K.rr(.9, .9, .05, 0, 0, 1) }, { at: 1.0, pts: K.rr(.8, .8, .05, 0, 0, 1) }], 0, 0, 0, i % 2 ? CONC2 : 0xb0aca0, { axis: 'y', crease: .3, rough: .95 }); b.box(.94, .2, .94, 0, .68, 0, i === 1 || i === 4 ? 't' : WF, { bevel: .015 }); b.torus(.13, .028, 0, 1.0, 0, 'm', { seg: 10 }); for (const s of [-1, 1]) b.box(1.0, .05, .05, 0, .3, s * .47, 0x8d897d, FLAT); }));
  for (const [x, z] of [[-1.75, .6], [1.75, .4]]) b.at(x, G, z, .4, () => { b.cyl(.2, .7, 0, .35, 0, CONC2, { seg: 8, rt: .7 }); }); for (const z of [-.05, .02]) b.tube([[-1.9, G + .5, z], [-.9, G + .2, z + .1], [.2, G + .24, z], [1.9, G + .5, z]], .014, 'm', { seg: 3 }); b.meta.h = 1.1;
}
function mine(b) {
  /* bar mine half dug in */
  b.sph(.72, 0, G - .06, 0, 0x6c5a40, { half: 1, sy: .15, sx: 1.2, seg: 10, rough: 1 }); b.box(1.15, .13, .18, 0, G + .07, 0, 0x5b6a3e, { bevel: .03, ry: .5 }); b.at(0, G, 0, .5, () => { b.box(.4, .05, .15, 0, .15, 0, 'd', { bevel: .015 }); for (const s of [-1, 1]) b.box(.06, .135, .19, s * .42, .072, 0, YEL, FLAT); b.box(.07, .04, .07, .3, .15, 0, 't', FLAT); });
  b.meta.h = .3;
}
function sandbag(b) {
  /* curved HESCO wall with a sandbag parapet */
  const R = 3.4; for (let i = -2; i <= 2; i++) { const a = i * .24; b.at(Math.sin(a) * R, G, Math.cos(a) * R - 2.9, a, () => { hesco(b, .82, .78, .56); b.at(0, .8, .04, 0, () => bagWall(b, .84, 1)); }); }
  for (const s of [-1, 1]) b.at(Math.sin(s * .62) * R, G, Math.cos(s * .62) * R - 2.9, s * .62, () => bagWall(b, .7, 2)); b.at(0, G, R - 2.9, 0, () => b.box(.5, .34, .03, 0, .45, .3, 't', FLAT)); b.meta.h = 1;
}
function wire(b) {
  /* triple coil on screw pickets with warning plates */
  const coil = (y, z, r, n, t) => { for (let i = 0; i < n; i++) b.torus(r, .015, -1.85 + i * 3.7 / (n - 1), G + y, z, GALV, { ry: HP + (i % 2 ? t : -t), seg: 9, metal: .7 }); }; coil(.4, -.34, .4, 13, .22); coil(.4, .34, .4, 13, .22); coil(1.0, 0, .36, 13, .22);
  for (const x of [-1.85, -.62, .62, 1.85]) for (const s of [-1, 1]) { rod(b, [x, G, s * .34], [x, G + 1.35, s * .1], .028, 0x4b5148, 4); } for (const s of [-1, 1]) for (const y of [.45, 1.0]) rod(b, [-1.9, G + y, s * .2], [1.9, G + y, s * .2], .009, GALV, 3); for (const x of [-1.2, 1.2]) b.box(.4, .3, .02, x, G + .85, .42, x < 0 ? 't' : RED, FLAT);
  b.meta.h = 1.4;
}
function mgnest(b) {
  /* GPMG on a tripod in a round pit, turfed bank and half a net */
  b.lathe([[1.15, 0], [1.95, 0], [1.72, .42], [1.4, .56], [1.2, .5]], 0, G, 0, LAWN, { axis: 'y', seg: 24, rough: 1, crease: 1 }); b.cyl(1.2, .04, 0, G + .02, 0, 0x7a6a4e, { seg: 20 }); P(b, 0, 0, 0, () => { bagRing(b, 1.24, -2.3, 2.3, 4); bagRing(b, 1.5, -1.1, 1.1, 1, .5); });
  b.at(-.62, G, -.72, .5, () => { for (let i = 0; i < 3; i++) b.box(.3, .2, .16, (i % 2) * .34, .1 + (i > 1 ? .2 : 0), 0, OD, { bevel: 0 }); }); for (const s of [-1, 1]) b.at(s * 1.0, G + .78, .78, s * .9, () => b.box(.62, .06, .32, 0, .02, 0, 't', { bevel: .015 }));
  const gz = .12, Y = G + 1.0; b.part('turret', [0, Y, gz]); b.at(0, G, gz, 0, () => { for (let k = 0; k < 3; k++) rod(b, [0, .92, 0], [Math.sin(k * TAU / 3 + PI) * .48, .05, Math.cos(k * TAU / 3 + PI) * .48], .03, 'm', 5); b.box(.17, .08, .28, 0, .94, .03, 'd'); b.at(0, -.13, -.7, 0, () => crewGunner(b, 'b_rifle', 0, 0, 0, [1.1, .33])); });
  b.part('barrel', [0, Y, gz], 'turret'); b.at(0, G, gz, 0, () => { b.box(.1, .13, .46, 0, 1.02, .02, 'k'); b.box(.07, .12, .3, 0, 1.0, -.32, 'd'); b.lathe([[.03, 0], [.03, .5], [.02, .52], [.02, .78], [.034, .8], [.034, .92], [.014, .92]], 0, 1.03, .24, 'k', { seg: 8, metal: .7 }); b.cyl(.014, .5, 0, .98, .5, 'm', { rx: HP, seg: 5 }); b.box(.13, .15, .18, -.13, .98, .04, OD); b.box(.03, .07, .03, 0, 1.13, .12, 'k'); });
  b.meta.muzzle = [0, Y + .03, gz + 1.17]; b.meta.recoil = .03; b.meta.h = 1.5;
}

/* ---------- equipment support park ---------- */
/* six-wheel protected patrol vehicle */
function mastiff(b, y = 0) {
  b.at(0, y, 0, 0, () => {
    for (const s of [-1, 1]) for (const z of [-1.15, -.45, .95]) tyre(b, s * .5, .34, z, .34, .26); const hb = k => [[-.42 * k, .36], [.42 * k, .36], [.58 * k, .72], [.56 * k, 1.5], [-.56 * k, 1.5], [-.58 * k, .72]]; b.loft([{ at: -1.6, pts: hb(.96) }, { at: .72, pts: hb(1) }, { at: 1.0, pts: hb(.96).map(q => [q[0], Math.min(q[1], 1.16)]) }, { at: 1.6, pts: hb(.86).map(q => [q[0], Math.min(q[1], 1.04)]) }], 0, 0, 0, 'p', { crease: .3 });
    b.box(.98, .34, .05, 0, 1.3, .86, GL, { rx: -.7 }); for (const s of [-1, 1]) { b.box(.04, .26, .4, s * .575, 1.26, .45, GL); for (const z of [-.2, -.75, -1.25]) b.box(.04, .16, .26, s * .575, 1.28, z, GL); b.box(.05, .5, 2.0, s * .62, .98, -.6, 'd', FLAT); b.box(.1, .2, .1, s * .62, 1.28, .82, 'd'); b.cyl(.07, .04, s * .36, .84, 1.6, lamp(0xfff0c8), { rx: HP, seg: 6 }); } b.box(.9, .26, .1, 0, .52, 1.62, 'd'); b.box(.6, .2, .03, 0, .86, 1.615, 'k', FLAT);
    b.box(1.0, .05, 1.9, 0, 1.52, -.55, 'd', FLAT); b.cyl(.28, .14, 0, 1.6, .1, 'm', { seg: 12 }); b.box(.44, .3, .06, 0, 1.76, .32, 'p'); b.box(.1, .12, .5, 0, 1.78, .5, 'k'); b.box(.5, .2, .6, 0, 1.62, -1.0, 0x5b6a3e); whip(b, -.42, 1.5, -1.4, 1.1);
  });
}
function uor(b) {
  /* wide Romney workshop open at the front, a wagon on the lift inside, ranks of new vehicles outside */
  P(b, -2.0, -2.3, 0, () => {
    const w = 5.4, h = 3.0, L = 4.9; nissen(b, w, L, { h, open: 0, end: BRK, sky: 3, ribs: 1, door: DGN }); b.at(0, .1, -.6, HP, () => b.ext(arc(w + .16, h + .08, 18).concat(arc(w - .02, h - .01, 18).reverse()), 1.1, 0, 0, 0, 't', { bevel: 0, crease: .9 }));
    b.at(0, .1, L / 2 - .1, 0, () => { b.box(3.3, 2.44, .1, 0, 1.22, 0, STN, FLAT); b.box(2.9, 2.2, .1, 0, 1.1, .03, 'k', FLAT); b.box(2.7, .1, .05, 0, 2.0, .09, lamp(0xffe6b0), FLAT); for (const s of [-1, 1]) { b.box(1.4, 2.16, .08, s * 2.0, 1.1, .14, DGN, FLAT); b.box(1.0, .44, .03, s * 2.0, 1.68, .19, LIT, FLAT); b.box(.05, .46, .05, s * 2.0, 1.68, .2, WF, FLAT); b.box(1.3, .1, .03, s * 2.0, .5, .19, WF, FLAT); } b.box(4.7, .14, .2, 0, 2.26, .14, WF, FLAT); });
    for (const s of [-1, 1]) for (const z of [L / 2 + .2, L / 2 + 1.9]) b.box(.16, 1.2, .16, s * .84, .6, z, YEL); b.at(0, .52, L / 2 + .9, 0, () => mastiff(b)); for (const s of [-1, 1]) b.box(.26, .1, 2.6, s * .5, .54, L / 2 + .9, 'm');
  });
  /* ranks */
  b.box(4.0, .04, 8.4, 2.95, G + .02, -.55, ASPH, { rough: .9 }); for (const [x, z] of [[2.0, -3.0], [3.75, -3.0], [2.0, .6]]) P(b, x, z, 0, () => mastiff(b)); P(b, 3.75, .75, 0, () => rover(b)); for (const x of [1.1, 2.88, 4.66]) for (const z of [-3.0, .6]) b.box(.08, .02, 3.2, x, G + .06, z, WHT, FLAT);
  /* recovery lorry, spares, netted stores */
  P(b, .3, 3.0, -1.0, () => { lorry(b, 1); b.box(.4, .5, .4, 0, 1.2, .4, YEL); bar(b, [0, 1.4, .4], [0, 2.6, -1.9], .16, .2, YEL); rod(b, [0, 2.55, -1.85], [0, 1.4, -2.0], .015, 'k', 3); b.box(.16, .2, .12, 0, 1.3, -2.0, YEL); });
  P(b, -3.3, 3.5, 0, () => { b.at(-.6, 0, -.3, 0, () => pallet(b, CRATE, .8)); b.at(.6, 0, -.3, .1, () => pallet(b, 0x6b7a4a, .9)); b.at(-.5, 0, .85, 0, () => tires(b, 4, .36)); b.at(.6, 0, .85, 0, () => tires(b, 3, .36)); camnet(b, 3.0, 2.6, 2.2, { edge: 1.5 }); });
  P(b, 3.4, 3.85, HP, () => { container(b, 0x3f5a3a, 3.0); b.at(0, 1.6, 0, 0, () => container(b, 0x8a4a34, 3.0)); }); P(b, 4.6, 2.75, 0, () => flag(b, 4.2, 1.3)); P(b, -4.75, .8, HP, () => light(b, 4.0)); P(b, 1.0, 4.7, PI, () => light(b, 4.0)); bwall(b, 2.2, -1.0, 4.8, 0, .5); P(b, 1.5, -4.6, 0, () => { drum(b, 0, 0, RED); drum(b, .64, 0, 0x4c5d33); });
  b.meta.h = 3.6;
}

export const UK = { hq, barracks, factory, airfield, power, depot, tech, relay, turret, aa, super: strike, intel, bunker, tower, traps, mine, sandbag, wire, mgnest, uor };
