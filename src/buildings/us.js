/* United States: one expeditionary base. Tan steel modules under white roofs, fabric shelters, HESCO and T-walls, white radomes. */
import {
  G, P, GL, LIT, WARM, lamp, CONC2, ASPH, YEL, RED, WHT, WOOD, BAG, ORG, OD, CRATE,
  rod, bar, rb, arc, ac, whip, dish, genset, gensetS, bagWall, hesco, crewGunner, container, pallet, drum, tires, flag, sheet, trolley, comms,
} from '../models_bld.js';
import { WF, FLAT, rect, oct, mast, golf, wheelOf, runway, wrail } from './parts.js';
import { S as K, surf } from '../kit.js';
import { HP, PI, TAU } from '../util.js';

const PNL = 0xd2bd90, PND = 0xa48e62, CNV = 0xc9b588, CNV2 = 0xb09b6e, SKN = 0xeeebe2, TSL = 0xc2b79c, PAD = 0xb8a989, DK = 0x37352f, GRV = 0xa3947a, SHL = 0xf2f1ec, ZN = 0x9ea6a8, PV = [0x142a4e, 0, 0, .75, 0, .16];
surf([PNL, PND], 'steel'); surf([CNV, CNV2, SKN], 'fabric'); surf([TSL, PAD], 'concrete'); surf(GRV, 'tarmac');

/* ---------- modules ---------- */
/* housing or office unit, long axis z, door end at +z */
function unit(b, w, h, L, o = {}) {
  const col = o.col ?? PNL; b.box(w, h, L, 0, h / 2, 0, col, { bevel: .03 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.1, h + .02, .1, sx * (w / 2 - .03), h / 2, sz * (L / 2 - .03), PND, FLAT); for (const y of [.05, h - .02]) { for (const s of [-1, 1]) { b.box(w + .04, .1, .08, 0, y, s * L / 2, PND, FLAT); b.box(.08, .1, L, s * w / 2, y, 0, PND, FLAT); } }
  if (o.roof !== 0) b.box(w - .06, .06, L - .06, 0, h + .03, 0, o.roof ?? SKN, { bevel: .02 });
  b.at(0, 0, L / 2, 0, () => { const dx = o.dx ?? -w * .22; b.box(.72, h * .84, .05, dx, h * .43, .02, SHL, FLAT); b.box(.58, h * .78, .05, dx, h * .4, .04, o.door ?? PND, FLAT); b.box(.05, .1, .05, dx + .2, h * .4, .07, 'k', FLAT); if (o.win !== 0) { const wx = -dx * 1.15; b.box(.56, .5, .05, wx, h * .58, .02, SHL, FLAT); b.box(.46, .4, .05, wx, h * .58, .04, o.lit ? WARM : GL); } b.box(.2, .08, .1, dx, h * .92, .06, lamp(0xfff0c8), FLAT); });
}
/* climate unit with two fabric ducts running to local -z */
function ecu(b, len = .8) { rb(b, .8, .8, .8, 0, .46, 0, PNL, .06); b.box(.86, .1, .86, 0, .05, 0, 'd', FLAT); b.box(.6, .5, .03, 0, .5, .41, 'k', FLAT); for (let i = 0; i < 4; i++) b.box(.6, .03, .04, 0, .32 + i * .12, .425, PND, FLAT); b.cyl(.27, .05, 0, .88, 0, 'd', { seg: 12 }); b.cyl(.22, .06, 0, .885, 0, 'k', { seg: 12 }); for (const s of [-1, 1]) b.tube([[s * .22, .5, -.36], [s * .24, .5, -.4 - len * .4], [s * .24, .62, -.4 - len]], .12, SKN, { seg: 8 }); }
/* ribbed fabric shelter along z */
function shelter(b, w, h, L, o = {}) {
  const e = .62, col = o.col ?? CNV, pr = (dw, dh) => arc(w + dw, h + dh, 16, e); b.loft([{ at: -L / 2, pts: pr(0, 0) }, { at: L / 2, pts: pr(0, 0) }], 0, 0, 0, col, { crease: .9, rough: 1 }); const n = Math.round(L / .85); for (let i = 0; i <= n; i++) { const z = -L / 2 + i * L / n; b.loft([{ at: z - .045, pts: pr(.12, .06) }, { at: z + .045, pts: pr(.12, .06) }], 0, 0, 0, o.rib ?? CNV2, { crease: .9 }); }
  if (o.team) { const [z, d] = o.team, q = arc(w + .2, h + .1, 12, e, .62, PI - .62), r = arc(w, h, 12, e, .62, PI - .62).reverse(); b.loft([{ at: z - d / 2, pts: q.concat(r) }, { at: z + d / 2, pts: q.concat(r) }], 0, 0, 0, 't', { crease: .9, rough: .8 }); }
  for (const s of [-1, 1]) { b.box(.16, .16, L, s * (w / 2 + .02), .08, 0, BAG, FLAT); b.at(0, 0, s * L / 2, s > 0 ? 0 : PI, () => { b.box(w * .42, h * .72, .08, 0, h * .36, .05, o.dark ?? 0x4d4838, FLAT); b.box(w * .46, .08, .12, 0, h * .74, .06, 'd', FLAT); if (s > 0 && o.vest !== 0) { b.box(w * .5, .07, .9, 0, h * .78, .5, CNV, { bevel: .02 }); for (const q of [-1, 1]) rod(b, [q * w * .23, 0, .9], [q * w * .23, h * .77, .9], .03, 'd', 5); } }); for (let i = 0; i < 3; i++) { const z = (i - 1) * L * .32; b.box(.05, h * .22, .42, s * w * .485, h * .5, z, GL, { rz: s * .1, bevel: 0 }); } }
}
/* row of tilted solar panels facing +z */
function solar(b, n, w = 1.0, d = 1.3) { for (let i = 0; i < n; i++) b.at((i - (n - 1) / 2) * (w + .06), .62, 0, [.52, 0, 0], () => { b.box(w, .05, d, 0, 0, 0, SHL, FLAT); b.box(w - .08, .03, d - .08, 0, .025, 0, PV, FLAT); for (const x of [-.17, .17]) b.box(.02, .012, d - .08, x * w * 1.0, .044, 0, 0x9fb0c0, FLAT); b.box(w - .08, .012, .02, 0, .044, 0, 0x9fb0c0, FLAT); }); const L = n * (w + .06); b.box(L, .06, .06, 0, .86, -.36, ZN, FLAT); b.box(L, .06, .06, 0, .36, .36, ZN, FLAT); for (const x of [-.42, 0, .42]) { rod(b, [x * L, 0, -.36], [x * L, .86, -.36], .035, ZN, 5); rod(b, [x * L, 0, .36], [x * L, .36, .36], .035, ZN, 5); } }
/* precast blast wall in tan concrete */
function tw(b, len, h = 2.0) { const n = Math.max(1, Math.round(len)), u = len / n; for (let i = 0; i < n; i++) { b.ext([[-.34, 0], [.34, 0], [.34, .16], [.13, .4], [.09, h], [-.09, h], [-.13, .4], [-.34, .16]], u - .05, (i - (n - 1) / 2) * u, 0, 0, TSL, { bevel: 0, rough: .95 }); b.torus(.07, .02, (i - (n - 1) / 2) * u, h + .02, 0, 'm', { seg: 6 }); } }
function ledMast(b, h = 4) { b.box(.4, .24, .4, 0, .12, 0, CONC2); b.cyl(.06, h, 0, h / 2, 0, PND, { seg: 6 }); b.box(1.2, .07, .09, 0, h, 0, 'd', FLAT); for (const s of [-1, 0, 1]) { b.box(.34, .2, .1, s * .4, h - .04, .1, 'd', { rx: .5, bevel: 0 }); b.box(.28, .14, .03, s * .4, h - .07, .16, lamp(0xf4f8ff), { rx: .5, bevel: 0 }); } }
const gravel = (b, w, d, x, z) => b.box(w, .04, d, x, G + .02, z, GRV, { rough: 1, bevel: 0 });

/* ---------- barracks ---------- */
function barracks(b) {
  /* two storeys of housing units under a white shade roof, stair and gallery in front */
  gravel(b, 7.8, 7.8, 0, 0); P(b, -.35, -2.35, 0, () => {
    const w = 1.62, h = 1.5, L = 2.5; for (let j = 0; j < 2; j++) for (let i = 0; i < 4; i++) b.at((i - 1.5) * (w + .06), .16 + j * (h + .12), 0, 0, () => { unit(b, w, h, L, { lit: (i + j * 2) % 3 === 0, roof: 0 }); b.box(.6, .34, .34, 0, h * .62, -L / 2 - .16, 0xd9dad6, { bevel: .03 }); });
    const W = 4 * (w + .06), gy = .16 + h + .06; b.box(W + .1, .12, L + .1, 0, .08, 0, CONC2, FLAT); b.box(W + .9, .1, .95, .4, gy, L / 2 + .5, PND, FLAT); for (let i = 0; i <= 4; i++) { const x = (i - 2) * (w + .06); b.box(.1, 3.7, .1, x, 1.85, L / 2 + .92, SHL, FLAT); b.box(.1, 3.7, .1, x, 1.85, -L / 2 - .4, SHL, FLAT); } wrail(b, [[-W / 2, gy + .05, L / 2 + .92], [W / 2 + .1, gy + .05, L / 2 + .92]], .62, SHL);
    /* roof: white sheet, two panels in the owner's colour */
    b.at(0, 3.72, .22, [.09, 0, 0], () => { b.box(W + .7, .1, L + 1.5, 0, 0, 0, SHL, { bevel: .03 }); for (let i = 0; i < 9; i++) b.box(.05, .05, L + 1.5, (i - 4) * (W + .5) / 8.4, .07, 0, 0xd6d3ca, FLAT); for (const s of [-1, 1]) b.box(1.5, .06, L + .6, s * 2.45, .1, -.1, 't', { bevel: .02 }); b.box(W + .74, .16, .1, 0, -.03, L / 2 + .76, PND, FLAT); });
    b.at(W / 2 + .75, 0, L / 2 + .5, 0, () => { b.at(0, 0, 2.5, HP, () => { for (let k = 0; k < 9; k++) b.box(.3, .05, .7, (k + .5) * .27, (k + 1) * gy / 9, 0, PND, FLAT); for (const s of [-1, 1]) { bar(b, [0, .05, s * .36], [2.45, gy, s * .36], .05, .16, 'd'); rod(b, [0, .75, s * .36], [2.45, gy + .7, s * .36], .03, SHL, 5); for (const t of [0, .5, 1]) rod(b, [t * 2.45, t * gy, s * .36], [t * 2.45, t * gy + .72, s * .36], .025, SHL, 4); } }); });
  });
  /* mess shelter, yard, flag */
  P(b, -1.75, 2.0, HP, () => { shelter(b, 2.5, 1.75, 3.7, { team: [.2, 1.1] }); b.at(-1.75, 0, .9, -HP, () => ecu(b, .2)); });
  P(b, 1.7, 3.1, 0, () => { b.box(1.2, .07, .5, 0, .62, 0, WOOD); for (const s of [-1, 1]) { b.box(1.2, .06, .24, 0, .34, s * .5, WOOD); b.box(.08, .62, .9, s * .42, .3, 0, 'd', FLAT); } }); P(b, 2.9, 3.4, 0, () => flag(b, 5.4, 1.25)); P(b, -2.75, 3.68, 0, () => tw(b, 2.0, 1.1)); P(b, .9, 1.2, 0, () => { b.box(.9, .4, .6, 0, .2, 0, 0xdfe2e2); b.box(.92, .05, .62, 0, .28, 0, 0x4a80b0); }); P(b, -3.7, .4, 0, () => ledMast(b, 3.7));
  b.meta.h = 4.2;
}

/* ---------- airfield ---------- */
/* grey twin-tail fighter nosing out of a shelter, nose +z */
function jet(b, k = 1) {
  const C = 0x868e94, C2 = 0x737b81; b.at(0, .62 * k, 0, 0, () => { const s = k;
    b.loft([{ at: -1.5 * s, pts: K.sup(.62 * s, .34 * s, 3, 0) }, { at: .2 * s, pts: K.sup(.74 * s, .4 * s, 3, 0) }, { at: .9 * s, pts: K.sup(.4 * s, .34 * s, 2.4, .03) }, { at: 1.7 * s, pts: K.sup(.2 * s, .16 * s, 2, .0) }, { at: 2.1 * s, pts: K.sup(.02, .02, 2, -.01) }], 0, 0, 0, C, { crease: .9 }); b.loft([{ at: .3 * s, pts: K.sup(.16 * s, .1 * s, 2, .18 * s) }, { at: .75 * s, pts: K.sup(.26 * s, .24 * s, 2, .2 * s) }, { at: 1.3 * s, pts: K.sup(.08 * s, .06 * s, 2, .12 * s) }], 0, 0, 0, GL, { crease: 1 });
    for (const q of [-1, 1]) { const t = [{ at: q * .3 * s, pts: [[-1.05 * s, -.03], [.55 * s, -.03], [.55 * s, .03], [-1.05 * s, .03]] }, { at: q * 1.6 * s, pts: [[-1.0 * s, -.015], [-.45 * s, -.015], [-.45 * s, .015], [-1.0 * s, .015]] }]; b.loft(q > 0 ? t : t.reverse(), 0, 0, 0, C2, { axis: 'x', crease: .3 }); }
    for (const q of [-1, 1]) { b.ext([[-1.55 * s, .1], [-.75 * s, .1], [-1.2 * s, .82 * s], [-1.6 * s, .82 * s]], .04, q * .36 * s, 0, 0, C2, FLAT); b.cyl(.16 * s, .2, q * .18 * s, 0, -1.55 * s, 'k', { rx: HP, seg: 10 }); b.cyl(.1 * s, .5 * s, q * .3 * s, -.38 * s, -.4 * s, 'k', { seg: 5 }); } b.cyl(.09 * s, .14, 0, -.52 * s, 1.0 * s, 'k', { rz: HP, seg: 8 }); b.cyl(.03, .4 * s, 0, -.3 * s, 1.0 * s, 'm', { seg: 4 });
  });
}
function airfield(b, S) {
  runway(b, S); b.box(6.9, .05, 15.6, 1.4, G + .025, 0, PAD, { rough: .9 }); for (let i = 0; i < 7; i++) b.box(6.9, .012, .04, 1.4, G + .055, -6.6 + i * 2.2, 0x8f8266, FLAT); for (let i = 0; i < 3; i++) b.box(.04, .012, 15.6, -.3 + i * 1.75, G + .055, 0, 0x8f8266, FLAT);
  /* tensioned white hangar with a pointed arch, open to the apron, a fighter under cover */
  P(b, 6.1, -3.9, -HP, () => {
    const w = 7.2, d = 3.4, he = 1.3, H = 4.3, prof = (o = 0, n = 9) => { const p = []; for (let i = 0; i <= n; i++) { const t = i / n; p.push([(w / 2 + o) * (1 - t ** 1.75), he + (H - he + o) * t ** .82]); } return [[w / 2 + o, 0], ...p, ...p.slice(0, -1).reverse().map(q => [-q[0], q[1]]), [-w / 2 - o, 0]]; }, ring = (z, dz, a, c, col, y) => b.loft([{ at: z - dz / 2, pts: prof(a).concat(prof(c).reverse()) }, { at: z + dz / 2, pts: prof(a).concat(prof(c).reverse()) }], 0, y ?? 0, 0, col, { crease: .5, rough: .7 });
    ring(0, d, 0, -.12, SKN); for (let i = 0; i <= 4; i++) ring(-d / 2 + .08 + i * (d - .16) / 4, .12, .07, -.2, i === 4 ? PND : 0xd9d5c9); ring(-.62, .74, .045, .0, 't'); ring(d / 2 + .02, .2, .14, -.3, PND);
    b.loft([{ at: -d / 2 + .1, pts: prof(-.1) }, { at: -d / 2 + .2, pts: prof(-.1) }], 0, 0, 0, CNV, { crease: .5, rough: 1 }); b.box(w - .3, .05, d - .2, 0, .03, 0, 0x55534d, FLAT); for (const s of [-1, 1]) { b.box(.5, .5, d + .1, s * (w / 2 + .05), .25, 0, TSL, { bevel: .03 }); b.box(.12, .1, 2.2, s * 1.8, 3.1, -.1, lamp(0xf4f8ff), FLAT); }
    b.at(0, .05, -.05, 0, () => jet(b, .98)); b.at(-2.7, .05, .1, 0, () => { b.box(.7, .7, 1.0, 0, .35, 0, 0xb03a2a, { bevel: .04 }); }); b.at(2.7, .05, -.4, 0, () => { b.box(.8, .9, .5, 0, .45, 0, ZN, { bevel: .03 }); });
  });
  /* control tower: glass cab on a braced steel stalk, operations unit alongside */
  const tx = 6.35, tz = 5.0; P(b, tx, tz, 0, () => {
    b.box(2.6, .2, 2.6, 0, .1, 0, CONC2); b.box(1.3, 4.4, 1.3, 0, 2.3, 0, PNL, { bevel: .03 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) { b.box(.2, 4.5, .2, sx * .98, 2.3, sz * .98, SHL, { bevel: .02 }); } for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (let i = 0; i < 3; i++) { const y = .3 + i * 1.42; bar(b, [-.98, y, .98], [.98, y + 1.36, .98], .07, .07, SHL); b.box(1.96, .1, .1, 0, y + 1.38, .98, SHL, FLAT); } b.box(.6, .9, .04, 0, 3.6, .66, GL); });
    b.box(3.2, .16, 3.2, 0, 4.6, 0, PND, { bevel: .03 }); wrail(b, [[1.5, 4.68, 1.5], [-1.5, 4.68, 1.5], [-1.5, 4.68, -1.5], [1.5, 4.68, -1.5], [1.5, 4.68, 1.5]], .55, SHL); b.loft([{ at: 4.68, pts: oct(1.08) }, { at: 5.0, pts: oct(1.12) }], 0, 0, 0, PNL, { axis: 'y', crease: .3 }); b.loft([{ at: 5.0, pts: oct(1.08) }, { at: 6.05, pts: oct(1.36) }], 0, 0, 0, GL, { axis: 'y', crease: .3 }); const lo = oct(1.1), hi = oct(1.38); for (let k = 0; k < 8; k++) rod(b, [lo[k][0], 5.0, lo[k][1]], [hi[k][0], 6.07, hi[k][1]], .055, SHL, 5);
    b.loft([{ at: 6.05, pts: oct(1.62) }, { at: 6.25, pts: oct(1.66) }], 0, 0, 0, SHL, { axis: 'y', crease: .3 }); b.loft([{ at: 6.25, pts: oct(1.42) }, { at: 6.33, pts: oct(1.38) }], 0, 0, 0, 't', { axis: 'y', crease: .3 });
  });
  const ry = G + 6.33; b.part('radar', [tx, ry, tz]); b.at(tx, ry, tz, 0, () => { b.cyl(.12, .5, 0, .25, 0, 'm', { seg: 8 }); b.box(.44, .22, .4, 0, .52, 0, 'd'); const st = []; for (let i = 0; i <= 6; i++) { const u = i / 6 * 2 - 1, z = -.34 * u * u; st.push({ at: u * 1.25, pts: [[z - .03, 0], [z + .03, 0], [z + .26, .82], [z + .2, .82]] }); } b.loft(st, 0, .62, .1, SHL, { axis: 'x', crease: 1.2 }); rod(b, [0, .66, .1], [0, 1.0, .95], .035, 'm', 4); b.box(.16, .16, .16, 0, 1.02, .98, 'm'); }); b.part('body'); whip(b, tx + 1.0, ry - .1, tz - .8, 1.7); whip(b, tx - 1.0, ry - .1, tz - .7, 1.2);
  P(b, 6.3, 2.35, -HP, () => { unit(b, 2.4, 1.6, 2.6, { lit: 1 }); b.at(.3, 1.66, -.5, 0, () => ac(b, .9)); });
  /* ground gear */
  P(b, 4.8, 1.25, 0, () => flag(b, 5.2, 1.6)); P(b, 5.0, -.35, .1, () => trolley(b)); P(b, 6.6, .05, HP, () => trolley(b)); P(b, 4.75, 2.6, 0, () => { rb(b, .8, .62, 1.3, 0, .52, 0, YEL, .08); b.box(.6, .3, .03, 0, .55, .66, 'k', FLAT); for (const s of [-1, 1]) for (const z of [-.42, .42]) b.cyl(.15, .1, s * .42, .15, z, 'k', { rz: HP, seg: 8 }); }); P(b, 4.75, 6.9, HP, () => tw(b, 1, .8)); P(b, 3.9, -7.6, .5, () => ledMast(b, 4.4)); P(b, 3.9, 7.6, 2.6, () => ledMast(b, 4.4));
  b.part('sock', [7.5, G + 3.4, 7.2]); b.lathe([[.26, 0], [.22, .4], [.17, .8], [.12, 1.2]], 7.5, G + 3.4, 7.25, ORG, { seg: 8 }); for (const k of [.3, .9]) b.cyl(.215 - k * .08, .22, 7.5, G + 3.4, 7.25 + k, 'w', { rx: HP, seg: 8 }); b.part('body'); b.cyl(.05, 3.4, 7.5, G + 1.7, 7.2, SHL, { seg: 5 });
  b.meta.h = 7.4; b.meta.flat = true;
}

/* ---------- joint operations centre ---------- */
function tech(b) {
  /* linked steel modules under white roofs round a tall radome on a braced drum */
  gravel(b, 7.8, 7.8, 0, 0);
  P(b, -1.55, -1.7, 0, () => { for (let i = 0; i < 3; i++) b.at((i - 1) * 1.55, 0, 0, 0, () => { b.box(1.5, 2.5, 4.2, 0, 1.25, 0, PNL, { bevel: .04 }); b.box(1.42, .08, 4.1, 0, 2.54, 0, SKN, { bevel: .02 }); for (const s of [-1, 1]) for (const z of [-1.3, 0, 1.3]) b.box(.06, 2.4, .12, s * .74, 1.2, z, PND, FLAT); b.at(0, 0, 2.1, 0, () => { if (i !== 1) { b.box(.96, .52, .05, 0, 1.55, .02, SHL, FLAT); b.box(.86, .42, .05, 0, 1.55, .04, LIT); b.box(.04, .42, .06, 0, 1.55, .05, SHL, FLAT); } }); }); b.box(4.7, .34, 4.3, 0, .17, 0, PND, { bevel: .03 }); b.box(4.72, .22, .08, 0, 2.3, 2.12, 't', FLAT);
    b.box(1.7, 2.1, 1.1, 0, 1.05, 2.5, PNL, { bevel: .04 }); b.box(1.0, 1.7, .06, 0, .85, 3.06, DK, FLAT); b.box(.05, 1.7, .08, 0, .85, 3.07, ZN, FLAT); b.box(2.0, .1, 1.7, 0, 2.18, 2.75, 't', { bevel: .03 }); for (const s of [-1, 1]) b.box(.1, 2.15, .1, s * .9, 1.07, 3.5, SHL, FLAT); b.box(.5, .1, .08, 0, 1.9, 3.08, lamp(0xff5030), FLAT);
    for (const x of [-1.55, 1.55]) b.at(x, 2.58, -1.2, 0, () => ac(b, 1.0)); b.at(-1.55, 2.58, .5, 0, () => dish(b, .62, .8, SHL)); b.at(0, 2.58, -1.0, 0, () => { b.box(.9, .4, 1.2, 0, .2, 0, 0xc9ccc9, { bevel: .03 }); for (const z of [-.3, .3]) b.cyl(.24, .05, 0, .42, z, 'k', { seg: 12 }); }); });
  /* radome */
  P(b, 2.35, -1.55, 0, () => { b.cyl(1.32, .24, 0, .12, 0, CONC2, { seg: 20 }); b.cyl(1.0, 2.7, 0, 1.35, 0, PNL, { seg: 18 }); b.cyl(1.04, .5, 0, 2.0, 0, 't', { seg: 18 }); for (let k = 0; k < 6; k++) { const a = k * TAU / 6; bar(b, [Math.cos(a) * 1.32, .2, Math.sin(a) * 1.32], [Math.cos(a) * 1.18, 2.72, Math.sin(a) * 1.18], .1, .1, SHL); } b.cyl(1.5, .14, 0, 2.76, 0, PND, { seg: 24 }); golf(b, 1.75, 4.1, SHL); b.at(0, 0, 1.0, 0, () => ladder2(b, 2.7)); });
  /* surveillance array on its own mast */
  const rx = -3.2, rz = 2.75; P(b, rx, rz, 0, () => { b.box(.8, .3, .8, 0, .15, 0, CONC2); mast(b, 3.3, .55, .36, 4, SHL, .045); b.box(.6, .1, .6, 0, 3.32, 0, PND); }); b.part('radar', [rx, G + 3.37, rz]); b.at(rx, G + 3.37, rz, 0, () => { b.cyl(.14, .3, 0, .15, 0, 'd', { seg: 8 }); b.at(0, .85, 0, [-.18, 0, 0], () => { rb(b, 1.7, 1.05, .16, 0, 0, 0, PNL, .04); b.box(1.56, .92, .03, 0, 0, .09, SHL, FLAT); for (const x of [-.39, 0, .39]) b.box(.03, .92, .04, x, 0, .09, PND, FLAT); b.box(1.56, .03, .04, 0, 0, .09, PND, FLAT); b.box(.4, .6, .22, 0, -.1, -.16, 'd'); }); }); b.part('body');
  /* solar field, generator, blast wall */
  P(b, 1.75, 2.2, 0, () => solar(b, 3, .95, 1.25)); P(b, 1.75, 3.35, 0, () => solar(b, 3, .95, 1.25)); P(b, 3.45, .75, HP, () => gensetS(b, PNL)); P(b, 3.6, 3.6, -2.4, () => ledMast(b, 3.6)); b.tube([[2.9, G + .06, .9], [2.4, G + .06, .3], [2.35, G + .3, -.3]], .05, 'k', { seg: 4 });
  b.meta.h = 6;
}
function ladder2(b, h) { for (const s of [-1, 1]) b.box(.05, h, .05, s * .2, h / 2, .1, SHL, FLAT); for (let y = .25; y < h; y += .3) b.box(.4, .04, .04, 0, y, .1, SHL, FLAT); }

/* ---------- comms relay ---------- */
function relay(b) {
  /* tethered white aerostat over its mooring pad: the tallest thing in the base */
  gravel(b, 5.8, 5.8, 0, 0); const mx = -.7, mz = -.6, Y = 10.4, C = SHL; P(b, mx, mz, 0, () => {
    b.cyl(1.75, .14, 0, .07, 0, PAD, { seg: 28 }); b.lathe([[1.45, 0], [1.6, 0], [1.6, .03], [1.45, .03]], 0, .14, 0, 't', { axis: 'y', seg: 28 }); b.box(1.0, .4, 2.6, 0, .5, 0, PNL, { bevel: .04 }); for (const s of [-1, 1]) for (const z of [-.8, .8]) wheelOf(b, .3, .2, s * .6, .42, z, PND); for (const s of [-1, 1]) for (const t of [-1, 1]) { bar(b, [s * .4, .55, t * .9], [s * 1.35, .24, t * 1.25], .1, .1, PND); b.box(.3, .06, .3, s * 1.35, .2, t * 1.25, 'd', FLAT); }
    b.cyl(.42, .7, 0, 1.0, -.7, 'd', { rz: HP, seg: 14 }); for (const s of [-1, 1]) b.cyl(.52, .06, s * .38, 1.0, -.7, YEL, { rz: HP, seg: 16 }); b.at(0, .7, .5, 0, () => { mast(b, 2.5, .6, .24, 4, SHL, .045); b.cyl(.2, .14, 0, 2.58, 0, 'd', { seg: 10 }); }); rod(b, [0, 1.35, -.7], [0, 3.3, .5], .03, 'k', 5);
  });
  b.at(mx, 0, mz + .5, 0, () => { rod(b, [0, G + 3.3, 0], [0, Y - 1.15, 0], .035, 'k', 5); for (const [x, z] of [[-.5, 1.1], [.5, 1.1], [-.5, -1.0], [.5, -1.0], [0, -1.7]]) rod(b, [0, Y - 1.85, 0], [x, Y - .72, z], .02, 'k', 4); });
  b.at(mx, Y, mz + .3, [-.07, .35, 0], () => {
    const R = 1.12, st = [[-3.0, .12], [-2.6, .42], [-1.8, .78], [-.8, 1.03], [.3, 1.12], [1.3, 1.02], [2.0, .78], [2.5, .45], [2.75, .06]]; b.lathe(st.map(q => [q[1], q[0]]), 0, 0, 0, C, { seg: 24, rough: .55, crease: 1 }); for (const [z, r] of [[-1.3, .93], [.3, 1.125], [1.6, .945]]) b.torus(r, .018, 0, 0, z, 0xc6c4ba, { seg: 24 }); b.lathe([[1.075, -.5], [1.13, .1], [1.14, .4], [1.1, .9]], 0, 0, 0, 't', { seg: 24, rough: .6, crease: 1 });
    for (const a of [HP, -PI / 6, PI + PI / 6]) b.at(0, 0, 0, [0, 0, a - HP], () => { b.loft([{ at: .55, pts: K.rr(.24, 1.5, .1, -2.25, 0, 2).map(q => [q[0], q[1]]) }, { at: 1.75, pts: K.rr(.12, .95, .05, -2.65, 0, 2) }], 0, 0, 0, C, { axis: 'y', crease: .8 }); b.box(.16, .5, .7, 0, 1.5, -2.62, 't', { bevel: .05 }); });
    b.lathe([[.001, -.75], [.34, -.55], [.42, 0], [.3, .5], [.001, .68]], 0, -1.18, .1, 0xdedcd2, { seg: 14, crease: 1 }); b.box(.3, .16, .4, 0, -1.6, .1, 'd'); b.sph(.2, 0, -1.76, .22, 'k', { seg: 10 });
  });
  /* ground terminal */
  P(b, 1.85, -1.75, 0, () => { unit(b, 1.7, 1.55, 2.0, { lit: 1 }); b.at(.2, 1.6, -.3, 0, () => ac(b, .8)); whip(b, -.7, 1.6, -.8, 1.6); }); b.box(1.7, .2, 1.7, 1.8, G + .1, 1.35, PAD, { bevel: .04 }); b.part('radar', [1.8, G + .2, 1.35]); b.at(1.8, G + .2, 1.35, 0, () => dish(b, 1.05, .74, SHL)); b.part('body'); P(b, -1.9, 1.95, 0, () => gensetS(b, PNL)); b.tube([[-1.4, G + .06, 1.7], [-1.0, G + .06, 1.2], [-.8, G + .4, .6]], .045, 'k', { seg: 4 }); P(b, .3, 2.7, 0, () => tw(b, 2.0, 1.0)); P(b, -2.7, -1.0, HP, () => tw(b, 3.0, 1.0));
  b.meta.h = 11.6;
}

/* ---------- microreactor plant ---------- */
function power2(b) {
  /* three white pressure modules laid in tan cradles, heat-pipe radiators fanned above them, blast walls round */
  gravel(b, 7.8, 7.8, 0, 0); for (const x of [-2.5, 0, 2.5]) P(b, x, -.75, 0, () => {
    b.box(1.9, .2, 4.6, 0, .1, 0, PAD, { bevel: .03 }); for (const z of [-1.5, 0, 1.5]) b.at(0, 0, z, HP, () => b.ext([[-.92, .2], [.92, .2], [.92, .8], [.6, 1.15], [-.6, 1.15], [-.92, .8]], .22, 0, 0, 0, PND, { bevel: .02 }));
    const r = .82; b.lathe([[.001, -2.3], [.34, -2.24], [.64, -2.05], [r, -1.7], [r, 1.7], [.64, 2.05], [.34, 2.24], [.001, 2.3]], 0, 1.25, 0, SHL, { seg: 26, rough: .35, crease: .5 }); for (const z of [-1.7, 1.7]) b.torus(r + .01, .06, 0, 1.25, z, ZN, { seg: 26 }); b.cyl(r + .025, .62, 0, 1.25, 1.12, 't', { rx: HP, seg: 26 }); b.cyl(.34, .16, 0, 1.25, 2.28, 'd', { rx: HP, seg: 14 }); b.cyl(.2, .1, 0, 1.25, 2.38, [0x66d8ff, 0, 0, 0, 1.2, .3], { rx: HP, seg: 12 }); for (let k = 0; k < 8; k++) { const a = k * TAU / 8; b.cyl(.04, .06, Math.cos(a) * .46, 1.25 + Math.sin(a) * .46, 2.18, 'm', { rx: HP, seg: 6 }); }
    /* radiator fan */
    b.box(.5, .3, 2.5, 0, 2.08, -.7, 'd', { bevel: .03 }); for (let i = 0; i < 9; i++) for (const s of [-1, 1]) b.at(0, 2.15, -1.85 + i * .29, [0, 0, -s * .62], () => b.box(.05, 1.15, .16, 0, .6, 0, [0xc2c8cb, 0, 0, .6, 0, .35], FLAT)); for (const s of [-1, 1]) rod(b, [s * .74, 3.14, -1.95], [s * .74, 3.14, .56], .05, ZN, 6);
  });
  /* control unit and switchgear in front */
  P(b, -2.3, 2.9, HP, () => { unit(b, 1.5, 1.55, 2.6, { lit: 1 }); b.at(0, 1.6, -.6, 0, () => ac(b, .8)); }); b.tube([[-2.5, G + .5, 1.6], [-2.5, G + .16, 1.95], [0, G + .16, 1.95], [2.5, G + .16, 1.95], [2.5, G + .5, 1.6]], .09, YEL, { seg: 7 }); for (const x of [.4, 1.5, 2.6]) P(b, x, 2.85, 0, () => { b.box(.85, .95, .75, 0, .55, 0, 0xb9bdb8, { bevel: .04 }); for (const s of [-1, 1]) for (let i = 0; i < 5; i++) b.box(.05, .7, .16, -.3 + i * .15, .55, s * .44, 0x9da29e, FLAT); for (const s of [-1, 0, 1]) { b.cyl(.05, .5, s * .24, 1.25, 0, 0x7a4630, { seg: 7 }); b.cyl(.09, .04, s * .24, 1.2, 0, 0x7a4630, { seg: 8 }); b.cyl(.09, .04, s * .24, 1.35, 0, 0x7a4630, { seg: 8 }); } }); b.box(3.2, .06, .06, 1.5, G + 1.55, 2.85, ZN, FLAT);
  P(b, 0, -3.62, 0, () => tw(b, 7.4, 2.0)); P(b, 3.72, 3.4, -2.4, () => ledMast(b, 3.6)); P(b, -.7, 3.7, 0, () => { b.box(.9, .6, .04, 0, .9, 0, YEL, FLAT); for (const s of [-1, 1]) b.box(.06, .9, .06, s * .35, .45, 0, 'd', FLAT); b.cyl(.2, .02, 0, .9, .03, 'k', { rx: HP, seg: 12 }); });
  b.meta.h = 3.6;
}

/* ---------- Patriot ---------- */
function aa(b) {
  /* launching station on its trailer: four long canisters at launch angle on a slewing frame */
  gravel(b, 3.9, 3.9, 0, 0); for (const s of [-1, 1]) P(b, s * 1.72, -.5, HP, () => hesco(b, 2.6, .62, .42));
  b.box(1.1, .2, 3.6, 0, G + .62, .05, 'p', { bevel: .03 }); for (const s of [-1, 1]) { for (const z of [-1.15, -.45]) wheelOf(b, .36, .26, s * .62, G + .36, z, PND); b.box(.36, .05, 1.6, s * .64, G + .8, -.8, 'd', FLAT); for (const z of [-1.7, 1.0]) { bar(b, [s * .4, G + .62, z], [s * 1.28, G + .46, z], .12, .12, 'p'); b.cyl(.06, .5, s * 1.28, G + .27, z, ZN, { seg: 6 }); b.box(.36, .07, .36, s * 1.28, G + .05, z, 'd', FLAT); } }
  rb(b, 1.15, .72, .72, 0, G + 1.08, 1.42, 'p', .06); for (let i = 0; i < 4; i++) b.box(.86, .05, .03, 0, G + .86 + i * .14, 1.79, 'k', FLAT); b.box(1.0, .06, .56, 0, G + 1.47, 1.42, 't', { bevel: .02 }); b.cyl(.04, 1.9, -.5, G + 2.3, 1.2, SHL, { seg: 6 }); b.box(.5, .24, .06, -.5, G + 3.2, 1.2, SHL, FLAT);
  b.part('turret', [0, G + .8, -.45]); b.lathe([[.001, 0], [.66, 0], [.66, .12], [.5, .2], [.001, .2]], 0, G + .76, -.45, 'd', { axis: 'y', seg: 18 }); b.box(1.2, .16, 1.2, 0, G + 1.0, -.5, 'p', { bevel: .03 }); for (const s of [-1, 1]) { b.ext([[-1.25, G + 1.0], [-.25, G + 1.0], [-.85, G + 1.7], [-1.15, G + 1.7]], .14, s * .56, 0, 0, 'p', { bevel: .02 }); rod(b, [s * .3, G + 1.05, .0], [s * .3, G + 1.9, .35], .07, ZN, 8); }
  b.part('barrel', [0, G + 1.45, -.95], 'turret'); b.at(0, G + 1.45, -.95, [-.66, 0, 0], () => {
    b.box(1.5, .12, 3.1, 0, .06, 1.35, 'd', { bevel: .02 }); const u = .8; for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { const x = (i - .5) * (u + .06), y = .56 + j * (u + .06); b.box(u, u, 3.3, x, y, 1.35, 'p', { bevel: .05 }); for (const z of [-.24, .6, 1.4, 2.2, 2.94]) b.box(u + .05, u + .05, .09, x, y, z, PND, { bevel: .015 }); b.box(u - .12, u - .12, .04, x, y, 3.01, SHL, { bevel: .015 }); b.box(u - .3, u - .3, .03, x, y, 3.03, 0xd8d4c6, FLAT); b.box(.05, u - .12, .02, x, y, 3.05, 'd', FLAT); b.box(u - .14, u - .14, .04, x, y, -.31, 'd', FLAT); }
    b.box(1.72, .05, .8, 0, 1.85, 1.8, 't', { bevel: .015 }); for (const s of [-1, 1]) b.box(.05, 1.6, .8, s * .875, .98, 1.8, 't', { bevel: .015 }); b.box(.12, 1.7, .1, 0, 1.0, -.1, 'd', FLAT);
  });
  const e = .66, mz = (x, y) => [x, G + 1.45 + Math.cos(e) * y + Math.sin(e) * 3.1, -.95 - Math.sin(e) * y + Math.cos(e) * 3.1]; b.meta.muzzle = mz(.43, .56); b.meta.muzzle2 = mz(-.43, 1.42); b.meta.recoil = 0; b.meta.h = 4.4;
}

/* ---------- firebases ---------- */
/* HESCO box open at the back, gravel floor, one painted corner in the owner's colour */
function pit(b, o = {}) {
  gravel(b, 2.9, 3.6, 0, -.1); for (const s of [-1, 1]) P(b, s * 1.62, 0, HP, () => basket(b, 3.8, .86, .6)); P(b, 0, 1.62, 0, () => basket(b, 2.6, .86, .6)); for (const s of [-1, 1]) P(b, s * .98, -1.68, 0, () => { if (s < 0 ? o.left !== 0 : o.right !== 0) bagWall(b, 1.0, 4); });
  b.box(1.3, .05, .66, 0, G + .92, 1.62, 't', { bevel: .015, rough: .9 }); b.box(1.3, .6, .04, 0, G + .6, 1.945, 't', { bevel: .01, rough: .9 }); for (const s of [-1, 1]) b.at(s * 1.05, G + .88, 1.62, 0, () => bagWall(b, .8, 1)); for (const s of [-1, 1]) b.at(s * 1.62, G + .88, .2, HP, () => bagWall(b, 1.7, 1));
}
/* filled wire baskets with a visible liner fold and soil on top */
function basket(b, len, h, d) { const n = Math.max(1, Math.round(len / .95)), u = len / n; for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * u; b.box(u - .05, h, d, x, h / 2, 0, CNV, { rough: .95, bevel: .05 }); b.box(u - .2, .07, d - .16, x, h, 0, 0x8d7650, { rough: 1, bevel: 0 }); } for (let i = 0; i <= n; i++) for (const s of [-1, 1]) b.box(.045, h + .04, .045, (i - n / 2) * u, h / 2, s * d / 2, ZN, FLAT); for (const s of [-1, 1]) for (const k of [.05, .35, .67, 1]) b.box(len, .025, .025, 0, h * k, s * (d / 2 + .01), ZN, FLAT); }
function cram(b) {
  /* Phalanx mount: white drum radar over a six-barrel gun, on a trailer bed */
  pit(b, { left: 0 }); b.box(2.1, .16, 2.5, 0, G + .08, -.05, PAD); b.box(1.8, .3, 2.1, 0, G + .36, 0, 'd', { bevel: .03 }); b.box(1.9, .08, 2.2, 0, G + .54, 0, PND, { bevel: .02 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.2, .34, .2, sx * .92, G + .26, sz * 1.0, YEL, FLAT); P(b, -.95, -1.62, 0, () => gensetS(b, PNL));
  b.part('turret', [0, G + .6, 0]); b.lathe([[.001, 0], [.84, 0], [.84, .14], [.68, .24], [.68, .46], [.001, .46]], 0, G + .58, 0, 'p', { axis: 'y', seg: 20 }); for (const s of [-1, 1]) { b.ext([[-.6, 1.12], [.56, 1.12], [.4, 2.1], [.14, 2.3], [-.24, 2.2]], .16, s * .6, 0, 0, 'p', { bevel: .03 }); rb(b, .3, .92, .86, s * .84, 1.66, -.08, 'p', .06); b.box(.05, .5, .56, s * 1.0, 1.7, -.08, 'd', FLAT); for (let i = 0; i < 4; i++) b.box(.06, .04, .56, s * 1.01, 1.5 + i * .13, -.08, PND, FLAT); }
  b.box(1.1, .22, 1.0, 0, 1.2, -.05, 'p', { bevel: .03 }); b.box(.94, .7, .36, 0, 1.6, -.56, 'p', { bevel: .03 });
  b.part('barrel', [0, 2.0, 0], 'turret'); b.at(0, .1, 0, 0, () => {
    b.lathe([[.001, 0], [.42, 0], [.5, .1], [.5, 1.2], [.47, 1.42], [.37, 1.66], [.2, 1.8], [.001, 1.85]], 0, 2.2, -.22, SHL, { axis: 'y', seg: 24, rough: .35, crease: .8 }); b.cyl(.51, .34, 0, 3.05, -.22, 't', { seg: 24, rough: .5 }); for (const y of [2.42, 2.82, 3.28]) b.cyl(.508, .025, 0, y, -.22, 0xb8bcc0, { seg: 24 }); rb(b, .62, .5, 1.0, 0, 1.86, .1, 'p', .08);
    b.cyl(.38, .56, 0, 1.52, -.24, 'd', { rz: HP, seg: 16 }); for (const s of [-1, 1]) b.cyl(.4, .05, s * .27, 1.52, -.24, PND, { rz: HP, seg: 16 }); b.tube([[.24, 1.4, .02], [.36, 1.55, .34], [.22, 1.78, .5]], .085, 'd', { seg: 6 }); b.cyl(.2, .5, 0, 1.82, .78, 'd', { rx: HP, seg: 14 }); for (let k = 0; k < 6; k++) b.cyl(.042, 1.3, Math.sin(k * TAU / 6) * .105, 1.82 + Math.cos(k * TAU / 6) * .105, 1.55, 'm', { rx: HP, seg: 6 }); for (const z of [1.25, 1.72, 2.12]) b.cyl(.17, .08, 0, 1.82, z, 'd', { rx: HP, seg: 14 });
    for (const s of [-1, 1]) bar(b, [s * .3, 1.95, .3], [s * .38, 2.5, .05], .07, .12, 'p'); rb(b, .32, .38, .5, .66, 2.75, 0, SHL, .06); b.cyl(.11, .05, .66, 2.75, .26, GL, { rx: HP, seg: 10 }); b.box(.3, .1, .2, .5, 2.68, -.05, 'd', FLAT);
  });
  b.meta.muzzle = [0, 1.92, 2.2]; b.meta.recoil = .04; b.meta.h = 4.1;
}
function tow(b) {
  /* hammerhead: a wide missile head raised on two arms over an armoured drum */
  pit(b); b.box(2.0, .14, 2.0, 0, G + .07, -.1, PAD); b.loft([{ at: 0, pts: oct(.98) }, { at: .42, pts: oct(.86) }, { at: .72, pts: oct(.62) }], 0, G + .14, -.1, 'p', { axis: 'y', crease: .3 }); b.box(.56, .5, .06, 0, G + .42, -1.02, 'd', { rx: -.2 });
  b.at(-1.02, G + .04, -.5, 0, () => { for (let i = 0; i < 5; i++) { const x = i < 3 ? (i - 1) * .25 : (i - 3.5) * .25, y = i < 3 ? .14 : .36; b.cyl(.115, 1.35, x, y, 0, 0x5d6a42, { rx: HP, seg: 10 }); b.cyl(.122, .1, x, y, .4, YEL, { rx: HP, seg: 10 }); b.cyl(.09, .02, x, y, .685, 'k', { rx: HP, seg: 8 }); } }); b.at(1.02, G + .04, -.5, .06, () => { b.box(.44, .32, 1.4, 0, .16, 0, 0x5d6a42); b.box(.44, .32, 1.4, .02, .5, .05, 0x5d6a42, { ry: .08 }); });
  b.part('turret', [0, G + .86, -.1]); b.cyl(.66, .1, 0, G + .9, -.1, 'd', { seg: 18 }); rb(b, 1.05, .46, 1.3, 0, G + 1.17, -.15, 'p', .09); b.cyl(.24, .06, -.24, G + 1.43, -.35, 'd', { seg: 12 }); for (const s of [-1, 1]) { bar(b, [s * .36, G + 1.3, -.4], [s * .36, G + 2.18, .05], .12, .28, 'p'); b.box(.08, .24, .5, s * .56, G + 1.17, 0, 'd', FLAT); } whip(b, .42, G + 1.4, -.66, 1.3);
  b.part('barrel', [0, G + 2.2, .05], 'turret'); b.at(0, G + 2.2, .05, 0, () => { b.cyl(.09, 1.9, 0, 0, 0, 'd', { rz: HP, seg: 10 }); rb(b, .56, .58, 1.05, 0, .05, .1, 'p', .07); b.box(.4, .26, .04, 0, .16, .64, GL); for (const s of [-1, 1]) b.cyl(.08, .05, s * .12, -.12, .63, GL, { rx: HP, seg: 10 }); b.box(.6, .05, .4, 0, .37, .42, 'd', { rx: -.08, bevel: 0 });
    for (const s of [-1, 1]) { rb(b, .54, .56, 2.0, s * .62, .03, .08, 'p', .08); for (const z of [-.62, .1, .82]) b.box(.58, .6, .07, s * .62, .03, z, PND, { bevel: .015 }); for (const z of [1.09, -.93]) { b.cyl(.2, .03, s * .62, .03, z, 'k', { rx: HP, seg: 16 }); b.torus(.21, .03, s * .62, .03, z, 'd', { seg: 16 }); } b.box(.5, .04, .56, s * .62, .33, .46, 't', { bevel: .01 }); b.box(.5, .04, .56, s * .62, .33, -.26, 't', { bevel: .01 }); } });
  b.meta.muzzle = [.62, G + 2.23, 1.2]; b.meta.muzzle2 = [-.62, G + 2.23, 1.2]; b.meta.recoil = 0; b.meta.h = 3;
}
function radar(b) {
  /* counter-battery set: one big tilted array on a turning pedestal */
  pit(b, { right: 0 }); b.box(2.1, .14, 2.0, 0, G + .07, 0, PAD); rb(b, 1.6, .62, 1.5, 0, G + .5, 0, 'p', .07); b.box(.8, .36, .03, 0, G + .5, .765, 'k', FLAT); for (let i = 0; i < 4; i++) b.box(.8, .035, .04, 0, G + .38 + i * .09, .77, PND, FLAT); for (const sx of [-1, 1]) for (const sz of [-1, 1]) { b.box(.36, .1, .12, sx * .92, G + .4, sz * .6, 'd', FLAT); b.cyl(.05, .36, sx * 1.06, G + .26, sz * .6, ZN, { seg: 6 }); }
  P(b, .95, -1.62, 0, () => gensetS(b, PNL)); b.tube([[.6, G + .2, -1.4], [.35, G + .06, -1.15], [.1, G + .3, -.75]], .045, 'k', { seg: 5 }); whip(b, -1.62, G + .9, -1.6, 1.8);
  const py = G + .82; b.part('radar', [0, py, 0]); b.at(0, py, 0, 0, () => {
    b.cyl(.52, .14, 0, .07, 0, 'd', { seg: 20 }); b.box(.8, .3, .7, 0, .28, -.05, 'p', { bevel: .04 }); for (const s of [-1, 1]) { b.ext([[-.4, .3], [.3, .3], [-.1, 1.15], [-.42, 1.15]], .12, s * .62, 0, 0, 'p', { bevel: .02 }); rod(b, [s * .5, .3, -.45], [s * .7, 1.5, -.75], .05, ZN, 6); }
    b.at(0, .5, .06, [-.36, 0, 0], () => { rb(b, 2.7, 1.9, .24, 0, .98, 0, 'p', .07); b.box(2.46, 1.66, .04, 0, .98, .125, SHL, { bevel: .01 }); for (let i = 1; i < 4; i++) b.box(2.46, .03, .03, 0, .15 + i * .415, .145, PND, FLAT); for (let i = 1; i < 6; i++) b.box(.03, 1.66, .03, -1.23 + i * .41, .98, .145, PND, FLAT); b.box(2.72, .2, .28, 0, 1.96, 0, 't', { bevel: .03 }); b.box(1.7, 1.1, .3, 0, .9, -.24, 'd', { bevel: .04 }); for (const s of [-1, 1]) b.cyl(.26, .04, s * .42, .95, -.4, 'k', { rx: HP, seg: 14 }); b.box(1.5, .1, .12, 0, 2.16, 0, 'd', FLAT); });
  }); b.part('body'); b.meta.h = 3.6;
}

/* ---------- strategic uplink ---------- */
function uplink(b) {
  /* deep-space dish the size of a building on a white azimuth frame; low hardened bunker and three small dishes beside it */
  const px = 1.9, pz = .7; gravel(b, 11.8, 11.8, 0, 0); b.at(px, G, pz, 0, () => {
    b.cyl(3.1, .3, 0, .15, 0, PAD, { seg: 32 }); b.lathe([[2.55, 0], [2.8, 0], [2.8, .06], [2.55, .06]], 0, .3, 0, 't', { axis: 'y', seg: 36 }); b.lathe([[2.1, 0], [2.3, 0], [2.3, .12], [2.1, .12]], 0, .3, 0, 'd', { axis: 'y', seg: 32 });
    b.at(0, 0, 0, .55, () => { for (const s of [-1, 1]) { for (const z of [-1.5, 1.5]) { bar(b, [s * 1.6, .55, z], [s * 1.35, 4.3, 0], .3, .3, SHL); wheelOf(b, .24, .3, s * 1.6, .5, z, 'd'); } bar(b, [s * 1.6, .55, -1.5], [s * 1.6, .55, 1.5], .26, .22, SHL); bar(b, [s * 1.48, 2.4, -.78], [s * 1.48, 2.4, .78], .16, .16, SHL); b.cyl(.42, .36, s * 1.35, 4.35, 0, 'd', { rz: HP, seg: 16 }); } for (const z of [-1.5, 1.5]) b.box(3.2, .26, .26, 0, .55, z, SHL, { bevel: .03 }); b.box(1.4, 1.3, 1.6, 0, 1.0, 0, PNL, { bevel: .05 }); b.at(0, 1.65, 0, 0, () => ac(b, .9)); bar(b, [-1.5, .7, -1.5], [1.4, 3.9, -.2], .12, .12, SHL); bar(b, [1.5, .7, -1.5], [-1.4, 3.9, -.2], .12, .12, SHL);
      b.at(0, 4.35, 0, [-.78, 0, 0], () => { const R = 4.1, d = 1.15, z0 = .75, pr = [[.4, -.12]]; for (let i = 1; i <= 8; i++) pr.push([R * i / 8, d * (i / 8) ** 2 - .12]); for (let i = 8; i >= 0; i--) pr.push([Math.max(.001, R * i / 8), d * (i / 8) ** 2]); b.lathe(pr, 0, 0, z0, SHL, { seg: 40, rough: .4 }); b.torus(R, .07, 0, 0, z0 + d - .05, 't', { seg: 40 }); for (const r of [.33, .66]) b.torus(R * r, .02, 0, 0, z0 + d * r * r + .02, 0xc9c8c0, { seg: 36 }); for (let k = 0; k < 12; k++) { const a = k * TAU / 12; let q = null; for (let i = 0; i <= 4; i++) { const r = R * (.1 + .88 * i / 4), n = [Math.cos(a) * r, Math.sin(a) * r, z0 + d * (r / R) ** 2 + .012]; if (q) rod(b, q, n, .014, 0xc9c8c0, 3); q = n; } }
        b.lathe([[.001, .02], [.86, .07], [.86, .1], [.001, .1]], 0, 0, z0, 't', { seg: 28 }); b.lathe([[.001, -.8], [1.0, -.8], [1.2, 0], [1.1, .7], [.001, .7]], 0, 0, .1, PNL, { seg: 20 }); for (let k = 0; k < 14; k++) { const a = k * TAU / 14; bar(b, [Math.cos(a) * 1.0, Math.sin(a) * 1.0, -.1], [Math.cos(a) * R * .93, Math.sin(a) * R * .93, z0 + d * .82], .08, .14, 0xc9c8c0); } b.torus(R * .62, .06, 0, 0, z0 + .2, 0xc9c8c0, { seg: 28 }); for (let k = 0; k < 4; k++) { const a = k * HP + .78; rod(b, [Math.cos(a) * R * .66, Math.sin(a) * R * .66, z0 + d * .44], [0, 0, 3.7], .06, SHL, 6); } b.cyl(.5, .16, 0, 0, 3.7, SHL, { rx: HP, seg: 18 }); b.cyl(.36, .06, 0, 0, 3.8, 't', { rx: HP, seg: 18 }); b.lathe([[.34, 0], [.26, .5], [.16, .9], [.001, .92]], 0, 0, z0 + .08, 0xd8d6cc, { seg: 14 }); for (const s of [-1, 1]) b.box(.5, 1.1, 1.0, s * 1.1, 0, -.9, 'd', { bevel: .04 }); });
    });
  });
  /* sloped bunker behind */
  P(b, -3.3, -3.4, 0, () => { b.loft([{ at: 0, pts: rect(4.9, 4.4) }, { at: 2.0, pts: rect(4.2, 3.7) }], 0, 0, 0, TSL, { axis: 'y', crease: .3, rough: .95 }); b.box(4.3, .2, 3.8, 0, 2.08, 0, PND, { bevel: .03 }); b.box(3.9, .06, 3.4, 0, 2.2, 0, SKN); b.box(1.9, .08, 3.3, .6, 2.26, 0, 't', { bevel: .02 }); b.at(-1.2, 2.2, -.6, 0, () => { b.cyl(.6, .3, 0, .15, 0, PND, { seg: 16 }); golf(b, .95, .95, SHL); }); b.at(1.3, 2.3, -1.0, 0, () => ac(b, .9)); b.at(.2, 2.3, -1.0, 0, () => ac(b, .9)); b.at(0, 0, 2.2, 0, () => { b.box(1.8, 1.8, 1.2, 0, .9, -.3, TSL, { bevel: .04 }); b.box(1.2, 1.45, .06, 0, .74, .32, 'd', FLAT); b.box(.9, .1, .1, 0, 1.6, .34, lamp(0xff5030), FLAT); }); whip(b, 1.9, 2.2, 1.5, 2.2); whip(b, -1.9, 2.2, 1.5, 1.8); });
  for (const [x, z] of [[-4.6, 1.2], [-4.6, 3.1], [-4.6, 5.0]]) P(b, x, z, .55, () => { b.cyl(.62, .2, 0, .1, 0, PAD, { seg: 16 }); b.at(0, .2, 0, 0, () => dish(b, .86, .78, SHL)); }); P(b, -2.4, 3.4, 0, () => unit(b, 1.6, 1.55, 3.0, { lit: 1 })); P(b, 4.7, -4.9, HP, () => genset(b, PNL)); P(b, 2.3, -4.9, HP, () => genset(b, PNL)); b.tube([[2.3, G + .2, -4.3], [2.0, G + .06, -3.4], [1.9, G + .3, -2.3]], .07, 'k', { seg: 5 });
  for (const s of [-1, 1]) P(b, s * 3.6, 5.72, 0, () => tw(b, 4.2, 1.0)); P(b, 5.5, 5.0, -2.4, () => ledMast(b, 4.4)); P(b, -5.5, -.4, 1.6, () => ledMast(b, 4.4)); P(b, -5.3, -5.3, 0, () => flag(b, 6.0, 1.6));
  b.meta.h = 9;
}

/* ---------- small defences ---------- */
function bunker(b) {
  /* precast fighting bunker: battered tan walls, deep firing slits, sandbagged roof */
  b.loft([{ at: 0, pts: K.rr(3.8, 3.8, .7, 0, 0, 1) }, { at: .92, pts: K.rr(3.4, 3.4, .6, 0, 0, 1) }], 0, G, 0, TSL, { axis: 'y', crease: .3, rough: .95 }); b.box(3.0, .4, 3.0, 0, G + 1.1, 0, 'k', FLAT); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.56, .42, .56, sx * 1.3, G + 1.1, sz * 1.3, TSL, { bevel: .04 }); for (let k = 0; k < 4; k++) b.at(0, G, 0, k * HP, () => { b.box(.3, .42, .4, 0, 1.1, 1.45, TSL, FLAT); b.box(2.1, .08, .5, 0, .93, 1.55, PND, FLAT); });
  b.loft([{ at: 0, pts: K.rr(3.9, 3.9, .6, 0, 0, 1) }, { at: .24, pts: K.rr(3.9, 3.9, .6, 0, 0, 1) }, { at: .32, pts: K.rr(3.7, 3.7, .6, 0, 0, 1) }], 0, G + 1.31, 0, TSL, { axis: 'y', crease: .3, rough: .95 }); const R = G + 1.63; for (let k = 0; k < 4; k++) b.at(0, R, 0, k * HP, () => b.at(0, 0, 1.5, 0, () => bagWall(b, 2.7, k % 2 ? 1 : 2))); b.box(1.9, .06, 1.9, 0, R + .03, 0, 't', { bevel: .02 });
  b.cyl(.36, .16, 0, R + .12, 0, 'd', { seg: 14 }); b.box(.5, .34, .06, 0, R + .42, .3, 'p', { bevel: .015 }); b.box(.1, .12, .46, 0, R + .4, .16, 'k'); b.cyl(.03, .8, 0, R + .41, .72, 'k', { rx: HP, seg: 6 }); for (const s of [-1, 1]) b.at(s * .7, G + 1.1, 1.5, s * .12, () => b.cyl(.035, .8, 0, 0, .3, 'm', { rx: HP, seg: 6 }));
  P(b, 0, -1.8, PI, () => { b.box(1.0, .9, .3, 0, .45, -.06, PND, { bevel: .02 }); b.box(.74, .8, .05, 0, .4, .1, 'd', FLAT); }); whip(b, 1.3, R, -1.3, 1.6); b.meta.h = 2.5;
}
function tower(b) {
  /* armoured cab with leaning glass on a white steel frame, HESCO round the foot */
  const H = 3.9; for (const sx of [-1, 1]) for (const sz of [-1, 1]) { b.box(.5, .3, .5, sx * 1.2, G + .15, sz * 1.2, CONC2); bar(b, [sx * 1.2, G + .2, sz * 1.2], [sx * .86, G + H, sz * .86], .2, .2, PND); }
  for (let k = 0; k < 4; k++) b.at(0, G, 0, k * HP, () => { const W = y => 1.2 - .34 * y / H; for (const [y0, y1] of [[.35, 2.0], [2.0, H - .1]]) { bar(b, [-W(y0), y0, W(y0)], [W(y1), y1, W(y1)], .09, .09, PND); bar(b, [W(y0), y0, W(y0)], [-W(y1), y1, W(y1)], .09, .09, PND); bar(b, [-W(y1), y1, W(y1)], [W(y1), y1, W(y1)], .12, .12, PND); } });
  b.box(2.7, .16, 2.7, 0, G + H + .05, 0, 'd', { bevel: .03 }); wrail(b, [[1.28, G + H + .13, 1.28], [-1.28, G + H + .13, 1.28], [-1.28, G + H + .13, -1.28], [1.28, G + H + .13, -1.28], [1.28, G + H + .13, 1.28]], .5, SHL);
  b.at(0, G + H + .13, 0, 0, () => { b.loft([{ at: 0, pts: K.rr(1.7, 1.7, .3, 0, 0, 1) }, { at: .85, pts: K.rr(1.84, 1.84, .32, 0, 0, 1) }], 0, 0, 0, PNL, { axis: 'y', crease: .3 }); b.loft([{ at: .85, pts: K.rr(1.76, 1.76, .3, 0, 0, 1) }, { at: 1.5, pts: K.rr(2.04, 2.04, .36, 0, 0, 1) }], 0, 0, 0, GL, { axis: 'y', crease: .3 }); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { for (const x of [-.6, 0, .6]) bar(b, [x, .85, .9], [x * 1.12, 1.52, 1.035], .08, .07, SHL); b.box(1.2, .44, .04, 0, .42, .905, k % 2 ? PNL : 't', { rx: -.08, bevel: 0 }); }); b.loft([{ at: 1.5, pts: K.rr(2.7, 2.7, .4, 0, 0, 1) }, { at: 1.68, pts: K.rr(2.7, 2.7, .4, 0, 0, 1) }], 0, 0, 0, SHL, { axis: 'y', crease: .3 }); b.box(1.7, .06, 1.7, 0, 1.71, 0, 't', { bevel: .02 }); b.at(-.8, 1.7, -.8, 0, () => { b.cyl(.04, 1.0, 0, .5, 0, 'm', { seg: 5 }); b.box(.12, .12, .12, 0, 1.04, 0, lamp(0xff3020), FLAT); }); b.at(.85, 1.7, .85, .5, () => { b.box(.3, .3, .34, 0, .2, 0, SHL, { bevel: .04 }); b.cyl(.09, .03, 0, .2, .18, GL, { rx: HP, seg: 10 }); }); });
  P(b, 0, -1.2, PI, () => { for (const s of [-1, 1]) b.box(.06, H, .06, s * .24, H / 2, .06, SHL, FLAT); for (let y = .3; y < H; y += .32) b.box(.48, .04, .04, 0, y, .06, SHL, FLAT); }); P(b, 0, 1.7, 0, () => basket(b, 3.7, .7, .46)); for (const s of [-1, 1]) P(b, s * 1.7, .25, HP, () => basket(b, 2.4, .7, .46)); b.meta.h = H + 2.2;
}
/* steel I-beam from a to c */
function ibeam(b, a, c, w, col, tip) { const dx = c[0] - a[0], dy = c[1] - a[1], dz = c[2] - a[2], L = Math.hypot(dx, dy, dz), rx = -Math.asin(dy / L), ry = Math.atan2(dx, dz); b.at((a[0] + c[0]) / 2, (a[1] + c[1]) / 2, (a[2] + c[2]) / 2, [rx, ry, 0], () => { for (const s of [-1, 1]) b.box(w, w * .16, L, 0, s * w * .42, 0, col, FLAT); b.box(w * .18, w * .7, L, 0, 0, 0, col, FLAT); if (tip) b.box(w * 1.1, w * 1.14, .34, 0, 0, L / 2 - .16, tip, { bevel: .015 }); }); }
function traps(b) {
  [[-1.05, -.85, .2], [1.0, -.95, .9], [-.95, 1.0, 1.4], [1.1, .95, .5]].forEach(([x, z, r], i) => b.at(x, G, z, r, () => { const c = .62, h = .62, col = i % 2 ? 0x8d7650 : 0x9c8a62; for (let k = 0; k < 3; k++) { const a = k * TAU / 3; ibeam(b, [Math.cos(a) * c, 0, Math.sin(a) * c], [-Math.cos(a) * c, h * 2, -Math.sin(a) * c], .24, col, i === 0 || i === 3 ? 't' : SHL); } b.cyl(.2, .1, 0, h, 0, 'd', { seg: 6 }); }));
  for (const s of [-1, 1]) b.tube([[-1.6, G + .5, s * .92], [-.6, G + .25, s * .95], [.4, G + .25, s * .95], [1.6, G + .5, s * .92]], .016, 'm', { seg: 3 }); b.meta.h = 1.3;
}

/* ---------- vehicles and yard pieces ---------- */
/* armoured 4x4 with a roof mount */
function truck4(b, top = 1) {
  for (const s of [-1, 1]) for (const z of [-.86, .92]) wheelOf(b, .32, .24, s * .55, .32, z, PND); b.box(1.0, .2, 2.5, 0, .5, 0, 'd'); const c = k => [[-.5 * k, .5], [.5 * k, .5], [.6 * k, .82], [.46 * k, 1.46], [-.46 * k, 1.46], [-.6 * k, .82]];
  b.loft([{ at: -1.32, pts: c(.95) }, { at: .28, pts: c(1) }, { at: .62, pts: c(1).map(q => [q[0], Math.min(q[1], 1.06)]) }, { at: 1.42, pts: c(.9).map(q => [q[0], Math.min(q[1], .92)]) }], 0, 0, 0, 'p', { crease: .3 }); b.box(.8, .36, .05, 0, 1.24, .46, GL, { rx: -.75 }); for (const s of [-1, 1]) { for (const z of [-.1, -.75]) b.box(.04, .26, .44, s * .54, 1.2, z, GL, { rz: s * .21 }); b.box(.3, .1, .56, s * .55, .76, .92, 'p'); b.cyl(.07, .04, s * .36, .76, 1.42, lamp(0xf4f8ff), { rx: HP, seg: 6 }); } b.box(.7, .2, .04, 0, .72, 1.42, 'k', FLAT); b.box(1.06, .12, .12, 0, .5, 1.46, 'd');
  if (top) { b.cyl(.3, .08, 0, 1.5, -.3, 'd', { seg: 14 }); for (const s of [-1, 1]) b.box(.04, .26, .4, s * .26, 1.66, -.3, 'p', FLAT); b.box(.46, .26, .04, 0, 1.66, -.1, 'p', FLAT); b.box(.09, .1, .4, 0, 1.72, -.05, 'k'); b.cyl(.025, .5, 0, 1.73, .36, 'k', { rx: HP, seg: 5 }); } b.box(.8, .04, .56, 0, 1.485, -.95, 't', FLAT); whip(b, -.4, 1.44, -1.2, 1.1);
}
/* panelled steel block: dark skirt, corner posts, vertical seams, thick white roof */
function pblock(b, w, h, d, x, y, z, o = {}) {
  b.at(x, y, z, 0, () => { b.box(w, h, d, 0, h / 2, 0, PNL, FLAT); if (!y || o.skirt) b.box(w + .1, .34, d + .1, 0, .17, 0, PND, { bevel: .03 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.16, h, .16, sx * (w / 2 - .02), h / 2, sz * (d / 2 - .02), PND, FLAT); const n = Math.round(w / 1.15), m = Math.round(d / 1.15); for (const s of [-1, 1]) { for (let i = 1; i < n; i++) b.box(.07, h - .34, .06, -w / 2 + i * w / n, h / 2 + .1, s * d / 2, PND, FLAT); for (let i = 1; i < m; i++) b.box(.06, h - .34, .07, s * w / 2, h / 2 + .1, -d / 2 + i * d / m, PND, FLAT); }
    if (o.roof !== 0) { b.box(w + .3, .18, d + .3, 0, h + .09, 0, SHL, { bevel: .04 }); b.box(w - .1, .04, d - .1, 0, h + .2, 0, 0xdedbd0, FLAT); } });
}
/* framed window, wall plane at z = 0 */
const pane = (b, x, y, w = .62, h = .5, lit = 0) => { b.box(w + .14, h + .14, .06, x, y, .03, SHL, FLAT); b.box(w, h, .05, x, y, .05, lit ? WARM : GL); b.box(.04, h, .05, x, y, .065, SHL, FLAT); };
/* steel roller door with a hazard frame */
function shutter(b, w, h, open = 0) { b.box(w + .4, h + .24, .1, 0, h / 2 + .12, .02, PND, FLAT); b.box(w, h, .06, 0, h / 2, .06, 'k', FLAT); const ph = h * (1 - open), n = Math.max(1, Math.round(ph / .26)); for (let i = 0; i < n; i++) b.box(w, ph / n - .025, .06, 0, h - (i + .5) * ph / n, .1, 0xc9c5b8, FLAT); b.box(w, .1, .08, 0, h - ph + .02, .11, 'd', FLAT); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.18, h / 6, .1, s * (w / 2 + .09), (i + .5) * h / 6, .06, i % 2 ? 'k' : YEL, FLAT); b.box(.44, .12, .14, 0, h + .3, .1, lamp(0xf4f8ff), FLAT); }

/* ---------- headquarters ---------- */
function hq(b) {
  gravel(b, 11.8, 11.8, 0, 0); P(b, 0, -5.45, 0, () => basket(b, 11.2, 1.2, .8)); P(b, -5.45, -1.6, HP, () => basket(b, 6.6, 1.2, .8));
  /* two-tier command block: long lower deck, glass bridge under a wide white roof */
  P(b, -1.3, -2.45, 0, () => {
    pblock(b, 7.0, 2.7, 4.6, 0, 0, 0, { skirt: 1 }); b.at(0, 0, 2.3, 0, () => { for (const [x, l] of [[-2.9, 1], [-1.75, 0], [-.6, 1], [2.9, 0]]) pane(b, x, 1.62, .66, .56, l); b.box(7.1, .26, .06, 0, 2.48, .03, 't', FLAT);
      b.at(1.35, 0, 0, 0, () => { b.box(1.5, 2.1, .1, 0, 1.05, .02, SHL, FLAT); for (const s of [-1, 1]) b.box(.6, 1.8, .06, s * .32, .92, .07, GL); b.box(2.3, .16, 1.5, 0, 2.3, .72, SHL, { bevel: .03 }); b.box(2.0, .06, 1.2, 0, 2.41, .72, 't', { bevel: .02 }); for (const s of [-1, 1]) b.box(.14, 2.25, .14, s * 1.0, 1.12, 1.3, PND, FLAT); b.box(2.1, .12, 1.4, 0, .06, .7, PAD); b.box(.8, .1, .1, 0, 2.12, .1, lamp(0xf4f8ff), FLAT); }); });
    b.at(-3.5, 0, 0, -HP, () => { for (const x of [-1.2, 0, 1.2]) pane(b, x, 1.62, .62, .52, x === 0); }); b.at(3.5, 0, 0, HP, () => { for (const x of [-1.2, .4]) pane(b, x, 1.62, .62, .52, 0); }); b.at(0, 0, -2.3, PI, () => { for (const x of [-2.4, -.8, .8, 2.4]) pane(b, x, 1.62, .62, .52, x > 2); });
    const R = 2.9; b.at(-.9, R, -.25, 0, () => { const q = (w, d) => K.rr(w, d, .3, 0, 0, 1); b.loft([{ at: 0, pts: q(4.7, 3.5) }, { at: .7, pts: q(4.7, 3.5) }], 0, 0, 0, PNL, { axis: 'y', crease: .3 }); b.loft([{ at: .7, pts: q(4.62, 3.42) }, { at: 1.62, pts: q(5.0, 3.8) }], 0, 0, 0, GL, { axis: 'y', crease: .3 });
      for (const s of [-1, 1]) { for (let i = 0; i <= 5; i++) { const x = (i - 2.5) * .84; bar(b, [x, .7, s * 1.73], [x * 1.08, 1.64, s * 1.92], .09, .08, SHL); } for (let i = 0; i <= 3; i++) { const z = (i - 1.5) * .92; bar(b, [s * 2.33, .7, z], [s * 2.52, 1.64, z * 1.1], .08, .09, SHL); } } b.box(4.76, .12, 3.56, 0, .7, 0, SHL, { bevel: .03 }); b.loft([{ at: 1.62, pts: q(5.8, 4.6) }, { at: 1.86, pts: q(5.8, 4.6) }], 0, 0, 0, SHL, { axis: 'y', crease: .3 }); b.box(5.0, .08, 3.0, 0, 1.9, -.2, 't', { bevel: .03 }); b.box(2.2, .06, 1.1, 0, 1.95, 1.62, 0xdedbd0, FLAT); });
    wrail(b, [[1.75, R, 2.25], [3.5, R, 2.25], [3.5, R, -2.25], [1.75, R, -2.25]], .55, SHL); b.at(2.55, R, 1.35, 0, () => ac(b, 1.1)); b.at(2.55, R, .4, 0, () => ac(b, 1.1)); b.at(2.6, R, -1.5, 0, () => { mast(b, 5.0, .9, .34, 6, SHL, .055); b.box(.6, .08, .6, 0, 5.03, 0, PND); for (const [y, a] of [[4.2, .4], [3.3, 2.2], [2.6, -1.0]]) b.at(0, y, 0, a, () => { b.cyl(.34, .22, 0, 0, .44, SHL, { rx: HP, seg: 14 }); b.cyl(.29, .03, 0, 0, .56, 0xc9ccc9, { rx: HP, seg: 14 }); }); for (const s of [-1, 1]) b.cyl(.03, 1.3, s * .22, 5.7, 0, SHL, { seg: 5 }); b.box(.14, .14, .14, 0, 5.14, 0, lamp(0xff3020), FLAT); });
  });
  const ry = G + 2.9 + 1.94, rx = -3.3, rz = -3.3; b.part('radar', [rx, ry, rz]); b.at(rx, ry, rz, 0, () => { b.cyl(.2, .5, 0, .25, 0, 'd', { seg: 10 }); b.at(0, 1.05, 0, [-.16, 0, 0], () => { rb(b, 2.0, 1.2, .2, 0, 0, 0, PNL, .05); b.box(1.84, 1.04, .03, 0, 0, .11, SHL, FLAT); for (const x of [-.46, 0, .46]) b.box(.03, 1.04, .04, x, 0, .11, PND, FLAT); b.box(1.84, .03, .04, 0, 0, .11, PND, FLAT); b.box(.5, .8, .26, 0, -.1, -.2, 'd'); b.box(1.5, .1, .12, 0, .7, 0, 'd', FLAT); }); }); b.part('body'); b.at(-1.0, ry, -3.0, .5, () => dish(b, .7, .8, SHL)); for (const [x, z] of [[-4.6, -1.0], [.2, -4.2], [-4.6, -4.2]]) whip(b, x, ry - .1, z, 1.9);
  /* radome on a stub tower, containers, generator */
  P(b, 4.2, -3.9, 0, () => { b.cyl(1.2, .2, 0, .1, 0, PAD, { seg: 20 }); b.cyl(.85, 1.9, 0, .95, 0, PNL, { seg: 16 }); b.cyl(1.2, .14, 0, 1.95, 0, PND, { seg: 20 }); golf(b, 1.42, 3.05, SHL); }); P(b, 3.35, -.55, 0, () => unit(b, 1.5, 1.55, 3.0, { lit: 1 })); P(b, 4.95, -.55, 0, () => { unit(b, 1.5, 1.55, 3.0); b.box(1.1, .05, 1.8, 0, 1.63, 0, 't', { bevel: .015 }); }); b.at(3.35, G + 1.6, -1.1, 0, () => ac(b, .9)); P(b, 5.0, 2.1, HP, () => genset(b, PNL));
  /* yard: two armoured trucks, gate in the blast wall, flag */
  b.box(6.4, .03, 3.4, -2.1, G + .055, 2.6, ASPH, { rough: .9, bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.1, .02, 2.8, -4.9 + i * 1.7, G + .08, 2.6, WHT, FLAT); P(b, -4.05, 2.7, 0, () => truck4(b)); P(b, -2.35, 2.55, 0, () => truck4(b)); P(b, -2.9, 5.5, 0, () => tw(b, 5.2, 1.25)); P(b, 3.7, 5.5, 0, () => tw(b, 4.0, 1.25)); P(b, 1.7, 5.3, PI, () => { b.box(.9, 1.9, .9, .6, .95, 0, PNL, { bevel: .03 }); b.box(1.06, .1, 1.06, .6, 1.95, 0, SHL, { bevel: .02 }); b.box(.6, .5, .04, .6, 1.4, .46, GL); }); P(b, .75, 5.4, 0, () => { b.box(.24, .9, .26, -.85, .45, 0, YEL); for (let i = 0; i < 6; i++) b.box(.3, .1, .08, -.6 + i * .3, .82, .1, i % 2 ? WF : RED, FLAT); });
  P(b, 3.5, 3.6, 0, () => { b.cyl(.6, .2, 0, .1, 0, PAD, { seg: 16 }); b.at(0, .15, 0, 0, () => flag(b, 7, 2)); }); P(b, .3, 1.75, 0, () => bagWall(b, 1.0, 3)); P(b, 2.35, 1.75, 0, () => bagWall(b, 1.0, 3)); P(b, 5.5, 4.4, -2.4, () => ledMast(b, 4.8)); P(b, -5.5, 4.6, .6, () => ledMast(b, 4.8));
  b.meta.h = 7;
}

/* ---------- turbine plant ---------- */
function power(b) {
  /* two trailer turbines side by side: white filter house forward, tall silenced exhaust aft */
  gravel(b, 7.8, 7.8, 0, 0); for (const x of [-2.65, -.45]) P(b, x, -.55, 0, () => {
    b.box(1.6, .24, 4.9, 0, .42, 0, 'd', { bevel: .03 }); for (const s of [-1, 1]) for (const z of [-1.7, -.95]) wheelOf(b, .33, .26, s * .72, .33, z, PND); for (const s of [-1, 1]) b.box(.2, .4, .2, s * .6, .2, 2.0, 'd', FLAT);
    b.box(1.66, 1.4, 4.6, 0, 1.24, 0, PNL, { bevel: .06 }); for (const s of [-1, 1]) { for (const z of [-1.5, -.45, .6]) { b.box(.05, 1.0, .84, s * .83, 1.22, z, PND, FLAT); b.box(.05, .84, .7, s * .845, 1.22, z, PNL, FLAT); } b.box(.05, .7, .8, s * .84, 1.24, 1.7, 'k', FLAT); for (let i = 0; i < 5; i++) b.box(.07, .06, .8, s * .85, .96 + i * .15, 1.7, 0xc2c6c5, FLAT); }
    b.box(1.96, 1.25, 1.9, 0, 2.6, 1.2, SHL, { bevel: .05 }); b.box(1.7, 1.0, .04, 0, 2.6, 2.16, 'k', FLAT); for (const s of [-1, 1]) b.box(.04, 1.0, 1.6, s * .99, 2.6, 1.2, 'k', FLAT); for (let i = 0; i < 5; i++) { b.box(1.74, .1, .18, 0, 2.2 + i * .21, 2.22, 0xd9dad6, { rx: .55, bevel: 0 }); for (const s of [-1, 1]) b.box(.18, .1, 1.64, s * 1.04, 2.2 + i * .21, 1.2, 0xd9dad6, { rz: -s * .55, bevel: 0 }); } b.box(2.14, .14, 2.1, 0, 3.3, 1.2, PND, { bevel: .03 }); b.box(1.8, .06, 1.7, 0, 3.4, 1.2, 't', { bevel: .02 });
    b.box(1.3, .6, 1.4, 0, 2.2, -1.45, 'd', { bevel: .04 }); b.lathe([[.48, 0], [.48, .3], [.66, .55], [.66, 1.9], [.48, 2.15], [.48, 2.9], [.56, 2.94], [.56, 3.1], [.42, 3.1], [.42, 2.6]], 0, 2.45, -1.45, 0xb9beBd, { axis: 'y', seg: 20, metal: .5, rough: .4, crease: .4 }); b.cyl(.43, .02, 0, 5.1, -1.45, 'k', { seg: 16 }); for (const y of [3.15, 4.2]) b.cyl(.675, .07, 0, y, -1.45, 'd', { seg: 20 }); b.cyl(.68, .4, 0, 3.7, -1.45, 't', { seg: 20 }); for (const z of [-.4, .05]) { b.cyl(.27, .16, 0, 2.0, z - .05, 'd', { seg: 12 }); b.cyl(.22, .02, 0, 2.09, z - .05, 'k', { seg: 12 }); }
  });
  /* fuel tank in a bund, solar strip, step-up gear */
  P(b, 2.45, -2.3, 0, () => { b.lathe([[1.12, 0], [1.12, 2.2], [1.04, 2.27], [.5, 2.44], [.001, 2.48]], 0, .05, 0, SHL, { axis: 'y', seg: 26, rough: .4, crease: .4 }); b.cyl(1.135, .5, 0, 1.6, 0, 't', { seg: 26 }); for (const y of [.1, .9, 2.24]) b.cyl(1.14, .05, 0, y, 0, 0xc9ccc9, { seg: 26 }); b.at(0, 0, 1.12, 0, () => ladder2(b, 2.3)); for (const s of [-1, 1]) { b.box(2.9, .44, .16, 0, .22, s * 1.42, TSL, { bevel: .03 }); b.box(.16, .44, 2.7, s * 1.42, .22, 0, TSL, { bevel: .03 }); } });
  b.tube([[1.4, G + .3, -1.6], [.85, G + .3, -1.4], [.6, G + .7, -1.2]], .08, YEL, { seg: 6 }); P(b, 2.4, .75, 0, () => { b.box(1.9, .16, 1.5, 0, .08, 0, PAD); b.box(1.1, 1.1, .8, 0, .72, 0, 0xaeb4b0, { bevel: .04 }); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.06, .8, .22, -.42 + i * .17, .7, s * .5, 0x969d9a, FLAT); for (let i = -1; i <= 1; i++) { b.cyl(.06, .6, i * .34, 1.55, 0, 0x7a4630, { seg: 8 }); for (const y of [1.4, 1.55, 1.7]) b.cyl(.11, .05, i * .34, y, 0, 0x7a4630, { seg: 10 }); b.tube([[i * .34, 1.85, 0], [i * .4, 2.2, .7], [i * .5, 2.85, 1.35]], .022, 'k', { seg: 4 }); } });
  P(b, 2.4, 2.15, 0, () => { for (const s of [-1, 1]) mast2(b, s * .95); b.box(2.5, .16, .2, 0, 3.1, 0, ZN, FLAT); for (let i = -1; i <= 1; i++) b.cyl(.06, .3, i * .5, 2.9, 0, 0x7a4630, { seg: 6 }); }); P(b, 2.4, 3.2, 0, () => solar(b, 2, 1.1, 1.0)); P(b, -1.55, 3.0, 0, () => { unit(b, 1.5, 1.5, 1.6, { lit: 1 }); }); P(b, -3.2, 3.1, 0, () => { for (let i = 0; i < 4; i++) drum(b, (i % 2) * .62, (i >> 1) * .62, i === 1 ? RED : 0x8c7a52); }); P(b, 0, -3.65, 0, () => tw(b, 7.4, 1.5)); P(b, .3, 3.7, 2.8, () => ledMast(b, 3.8));
  b.meta.h = 5.4;
}
const mast2 = (b, x) => { b.box(.18, 3.2, .18, x, 1.6, 0, ZN, FLAT); b.box(.4, .16, .4, x, .08, 0, PAD); };

/* ---------- logistics hub ---------- */
function depot(b) {
  /* white-roofed arch warehouse, a reach stacker lifting a container off the stack, landing pad for the supply lifters */
  gravel(b, 9.8, 9.8, 0, 0); P(b, -2.55, -1.7, 0, () => {
    const w = 4.5, h = 2.9, L = 5.8, pr = (a, c = 0) => arc(w + a, h + a / 2, 18, .8).map(q => [q[0], q[1] + c]); b.box(w + .3, .24, L + .1, 0, .12, 0, PAD); b.at(0, .1, 0, 0, () => { b.loft([{ at: -L / 2, pts: pr(0) }, { at: L / 2, pts: pr(0) }], 0, 0, 0, SHL, { crease: .9, rough: .6 }); for (let i = 0; i <= 8; i++) { const z = -L / 2 + .06 + i * (L - .12) / 8; b.loft([{ at: z - .06, pts: pr(.14) }, { at: z + .06, pts: pr(.14) }], 0, 0, 0, i % 8 ? 0xd5d2c7 : PND, { crease: .9 }); } for (const z of [-1.8, 1.1]) { const q = arc(w + .18, h + .09, 14, .8, .55, PI - .55), r = arc(w, h, 14, .8, .55, PI - .55).reverse(); b.loft([{ at: z - .5, pts: q.concat(r) }, { at: z + .5, pts: q.concat(r) }], 0, 0, 0, 't', { crease: .9 }); }
      b.loft([{ at: L / 2 + .02, pts: pr(-.2) }, { at: L / 2 + .1, pts: pr(-.2) }], 0, 0, 0, PNL, { crease: .5 }); b.at(-.55, 0, L / 2 + .08, 0, () => shutter(b, 2.3, 1.95, .62)); b.at(1.4, 0, L / 2 + .1, 0, () => { b.box(.86, 1.66, .06, 0, .83, 0, SHL, FLAT); b.box(.66, 1.5, .06, 0, .75, .03, PND, FLAT); }); for (const z of [-1, .1]) { b.cyl(.2, .3, 0, h + .16, z, 0xc2c6c5, { seg: 12 }); b.cyl(.32, .08, 0, h + .34, z, 0xc2c6c5, { seg: 12 }); } }); });
  /* containers */
  const box = (x, z, col, y = 0) => P(b, x, z, 0, () => b.at(0, y, 0, 0, () => container(b, col, 3.6))); box(1.35, -2.75, PNL); box(2.95, -2.75, 0x4d5a44); box(4.5, -2.75, PNL, 0); box(1.4, -2.75, 0xd8d4c8, 1.6); box(2.95, -2.7, 0x3f6587, 1.6);
  P(b, 3.0, .15, HP, () => { /* reach stacker */ for (const s of [-1, 1]) for (const z of [-.75, .85]) wheelOf(b, .4, .34, s * .58, .4, z, 'd'); b.box(1.1, .56, 2.6, 0, .72, 0, YEL, { bevel: .06 }); b.box(1.12, .5, .5, 0, 1.0, -1.15, 'd', { bevel: .04 }); b.box(.62, .72, .7, -.2, 1.4, -.05, GL); b.box(.7, .08, .8, -.2, 1.8, -.05, YEL); bar(b, [.25, 1.2, -1.0], [.25, 2.7, 1.35], .3, .34, YEL); bar(b, [.25, 2.0, .25], [.25, 2.8, 1.5], .22, .24, 'd'); });
  /* landing pad */
  const px = 2.35, pz = 2.95; b.box(4.6, .06, 3.9, px, G + .05, pz, PAD, { rough: .9 }); b.lathe([[1.35, 0], [1.6, 0], [1.6, .03], [1.35, .03]], px, G + .08, pz, WF, { axis: 'y', seg: 32 }); for (const s of [-1, 1]) b.box(.24, .03, 1.4, px + s * .46, G + .095, pz, 't', FLAT); b.box(.9, .03, .24, px, G + .095, pz, 't', FLAT); for (const sx of [-1, 1]) for (const sz of [-1, 1]) { b.box(.6, .03, .14, px + sx * 1.95, G + .09, pz + sz * 1.8, YEL, FLAT); b.box(.14, .03, .6, px + sx * 2.18, G + .09, pz + sz * 1.58, YEL, FLAT); b.box(.14, .12, .14, px + sx * 2.2, G + .12, pz + sz * 1.84, lamp(0x60ff90), FLAT); }
  [[-4.2, 2.6, 0xcbb888], [-3.0, 2.6, 0x5d6a42], [-1.8, 2.7, SHL], [-4.2, 3.85, SHL], [-3.0, 3.85, 0xcbb888], [-1.8, 3.9, CRATE]].forEach((q, i) => P(b, q[0], q[1], (i % 3 - 1) * .06, () => pallet(b, q[2], .7 + (i % 2) * .35))); P(b, -.6, 4.5, 0, () => ledMast(b, 4.4)); P(b, 4.75, .9, -2.2, () => ledMast(b, 4.4)); P(b, 2.9, -4.75, 0, () => basket(b, 4, .6, .3));
  b.meta.h = 4;
}

/* ---------- motor pool ---------- */
function factory(b) {
  /* wide steel hall, three bays, white roof on a shallow pitch, yellow gantry over the yard */
  gravel(b, 11.8, 11.8, 0, 0); const w = 8.4, d = 6.2, he = 3.4, rise = .95; P(b, -1.55, -2.4, 0, () => {
    b.ext([[-d / 2, 0], [d / 2, 0], [d / 2, he], [0, he + rise], [-d / 2, he]], w, 0, 0, 0, PNL, { bevel: 0 }); b.box(w + .12, .5, d + .12, 0, .25, 0, PND, { bevel: .04 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.26, he, .26, sx * (w / 2), he / 2, sz * d / 2, PND, FLAT); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) { b.box(.1, he - .3, .14, -w / 2 + (i + .5) * w / 6, he / 2 + .1, -d / 2 - .02, PND, FLAT); b.box(.14, he - .1, .12, s * (w / 2 + .02), he / 2, -d / 2 + (i + .5) * d / 6, PND, FLAT); }
    const a = Math.atan2(rise, d / 2), sl = Math.hypot(d / 2, rise) + .3; for (const s of [-1, 1]) { const at = (q, up) => [he + rise + up - Math.sin(a) * q, s * Math.cos(a) * q]; const m = at(sl / 2, .08); b.box(w + .5, .14, sl, 0, m[0], m[1], SHL, { rx: s * a, bevel: .02 }); for (let i = 0; i <= 8; i++) { const r = at(sl / 2, .16); b.box(.06, .06, sl, (i / 8 - .5) * (w + .3), r[0], r[1], 0xd5d2c7, { rx: s * a, bevel: 0 }); } for (const x of [-3.15, 3.15]) { const r = at(1.65, .175); b.box(1.7, .05, 2.5, x, r[0], r[1], 't', { rx: s * a, bevel: .015 }); } for (const x of [-1.2, 0, 1.2]) { const r = at(1.7, .17); b.box(.92, .05, 2.0, x, r[0], r[1], 0xb9b5a8, { rx: s * a, bevel: 0 }); const g = at(1.7, .2); b.box(.8, .04, 1.86, x, g[0], g[1], GL, { rx: s * a }); } }
    b.box(w + .54, .14, .5, 0, he + rise + .13, 0, PND, { bevel: .03 }); for (const x of [-2.4, 0, 2.4]) { b.box(.9, .42, .9, x, he + rise + .36, 0, 0xc2c6c5, { bevel: .04 }); b.cyl(.34, .04, x, he + rise + .59, 0, 'k', { seg: 14 }); }
    b.at(0, 0, d / 2 + .02, 0, () => { [[-2.75, 1], [0, 0], [2.75, .4]].forEach(([x, o]) => b.at(x, 0, 0, 0, () => shutter(b, 2.2, 2.6, o))); b.box(w + .1, .3, .08, 0, he - .16, .05, 't', FLAT); }); b.at(-2.75, 0, 1.4, 0, () => truck4(b, 0));
  });
  P(b, 4.45, -2.6, 0, () => { pblock(b, 2.4, 2.3, 4.6, 0, 0, 0, { skirt: 1 }); b.at(0, 0, 2.3, 0, () => { pane(b, -.55, 1.45, .6, .5, 1); b.box(.8, 1.75, .06, .5, .88, .03, SHL, FLAT); b.box(.62, 1.6, .06, .5, .8, .05, PND, FLAT); }); b.at(1.2, 0, 0, HP, () => { for (const x of [-1.3, 0, 1.3]) pane(b, x, 1.45, .6, .5, x === 0); }); b.at(0, 2.5, -1.2, 0, () => ac(b, 1.1)); b.box(1.6, .06, 1.8, 0, 2.53, .9, 't', { bevel: .02 }); });
  /* yard with a gantry setting a turret on a tank */
  b.box(11.5, .03, 4.5, 0, G + .055, 3.45, ASPH, { rough: .9, bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.12, .02, 4.0, -5.65 + i * 2.75, G + .08, 3.4, YEL, FLAT); P(b, 3.35, 3.4, 0, () => {
    const Y = 0xe0ab2e, H = 4.1; for (const s of [-1, 1]) { b.box(.3, .3, 3.0, s * 2.0, .32, 0, Y, { bevel: .03 }); for (const z of [-1, 1]) { bar(b, [s * 2.0, .4, z * 1.25], [s * 2.0, H, z * .2], .24, .2, Y); b.cyl(.17, .2, s * 2.0, .17, z * 1.2, 'k', { rz: HP, seg: 10 }); } b.box(.16, .16, 1.5, s * 2.0, 1.9, 0, Y, FLAT); } b.box(4.7, .44, .34, 0, H + .1, 0, Y, { bevel: .03 }); for (let i = 0; i < 6; i++) b.box(.36, .1, .36, -1.75 + i * .7, H - .08, 0, 'k', FLAT); b.box(.7, .5, .7, 0, H + .02, 0, 'd', { bevel: .04 }); for (const x of [-.12, .12]) rod(b, [x, H, 0], [x, 2.75, 0], .02, 'k', 4); b.box(.36, .26, .24, 0, 2.68, 0, Y); for (const s of [-1, 1]) for (const t of [-1, 1]) rod(b, [0, 2.58, 0], [s * .45, 2.1, t * .5], .016, 'k', 3);
    abrams(b); b.at(0, 1.85, 0, 0, () => abTurret(b));
  });
  P(b, -4.3, 3.3, 0, () => truck4(b)); P(b, -1.5, 3.4, 0, () => { for (const s of [-1, 1]) b.box(.3, .12, 1.3, s * .3, .06, 0, WOOD, FLAT); rb(b, .8, .7, 1.4, 0, .5, 0, 0x8d9490, .1, { metal: .4 }); b.cyl(.3, .3, 0, .5, .8, 'd', { rx: HP, seg: 14 }); for (const s of [-1, 1]) b.tube([[s * .4, .7, -.4], [s * .56, .8, 0], [s * .4, .7, .4]], .07, IRONS, { seg: 6 }); }); P(b, 5.3, .9, 0, () => { tires(b, 4, .42); b.at(-.95, 0, .1, 0, () => tires(b, 3, .42)); }); P(b, -5.3, 5.3, 0, () => { drum(b, 0, 0, 0x8c7a52); drum(b, .64, 0, RED); }); P(b, -5.7, 1.4, 2.2, () => ledMast(b, 4.8)); P(b, 5.7, 5.7, -2.5, () => ledMast(b, 4.4));
  b.meta.h = 5;
}
const IRONS = 0x5c6367;
/* main battle tank hull, front +z */
function abrams(b) { for (const s of [-1, 1]) { b.loft([{ at: -1.85, pts: K.rr(.4, .5, .12, .42, s * .78, 2) }, { at: 1.85, pts: K.rr(.4, .5, .12, .46, s * .78, 2) }], 0, 0, 0, 'k', { rough: .95 }); for (let i = 0; i < 7; i++) b.cyl(.2, .06, s * 1.0, .3, -1.5 + i * .5, PND, { rz: HP, seg: 10 }); b.box(.07, .34, 3.5, s * 1.02, .68, -.05, 'p', { bevel: .02 }); } b.ext([[-1.9, .42], [1.6, .38], [2.15, .74], [1.0, .98], [-1.9, .98]], 2.0, 0, 0, 0, 'p', { bevel: .03 }); b.cyl(.66, .08, 0, 1.02, 0, 'd', { seg: 20 }); b.cyl(.56, .03, 0, 1.07, 0, 'k', { seg: 20 }); for (let i = 0; i < 5; i++) b.box(1.5, .04, .1, 0, 1.0, -1.05 - i * .17, 'd', FLAT); }
function abTurret(b) { b.loft([{ at: -1.25, pts: K.rr(1.4, .42, .08, .22, 0, 2) }, { at: .1, pts: K.rr(1.6, .5, .08, .24, 0, 2) }, { at: .85, pts: K.rr(1.1, .34, .08, .18, 0, 2) }], 0, 0, 0, 'p', { crease: .4 }); b.box(.4, .3, .4, 0, .2, .85, 'd', { bevel: .03 }); b.lathe([[.09, 0], [.09, .9], [.12, .92], [.12, 1.25], [.08, 1.27], [.07, 2.4]], 0, .22, .9, 'p', { seg: 10 }); b.cyl(.2, .1, .34, .54, -.2, 'd', { seg: 12 }); b.box(.34, .24, .34, -.4, .6, .1, 'd', { bevel: .03 }); b.box(.9, .04, .5, 0, .5, -.8, 't', FLAT); b.cyl(.56, .12, 0, -.06, 0, 'd', { seg: 18 }); }

/* ---------- firebase gun pit ---------- */
function gun(b) {
  /* heavy machine gun behind a shield, white shade sail over the back */
  pit(b); b.at(0, 0, -.95, 0, () => { const hf = (u, v) => 2.12 - .16 * v - .14 * (1 - u * u) * (1 - v * v); sheet(b, 3.5, 1.7, hf, CNV, { surf: 'fabric', jag: .02, nz: 5 }); b.at(0, .03, 0, 0, () => sheet(b, 1.3, 1.5, (u, v) => hf(u * .37, v * .88), 't', { nz: 5 })); for (const s of [-1, 1]) for (const z of [-.82, .8]) b.cyl(.045, 1.35, s * 1.66, G + 1.42, z, SHL, { seg: 6 }); });
  const gz = .3, F0 = G + .04; b.box(1.5, .1, 1.5, 0, F0 + .05, gz, WOOD, { bevel: .02 }); b.cyl(.09, .85, 0, F0 + .52, gz, 'm', { seg: 8 }); for (let k = 0; k < 4; k++) rod(b, [0, F0 + .66, gz], [Math.sin(k * HP + .78) * .6, F0 + .1, gz + Math.cos(k * HP + .78) * .6], .04, 'm', 5); P(b, -1.0, -.75, .1, () => { for (let i = 0; i < 3; i++) b.box(.42, .28, .26, 0, .14 + i * .28, (i % 2) * .03, i % 2 ? 0x5d6a42 : OD); }); P(b, 1.02, -.8, 0, () => { b.box(.4, .5, .7, 0, .25, 0, SHL, { bevel: .03 }); b.box(.42, .06, .72, 0, .4, 0, 0x4a80b0, FLAT); });
  b.part('turret', [0, F0 + .95, gz]); b.at(0, F0, gz, 0, () => { b.cyl(.12, .14, 0, .98, 0, 'd', { seg: 8 }); b.box(.24, .09, .4, 0, 1.06, .05, 'm'); for (const s of [-1, 1]) { b.box(.5, .66, .05, s * .34, 1.34, .4, 'p', { bevel: .01 }); b.box(.05, .66, .5, s * .72, 1.34, .21, 'p', { ry: -s * .5, bevel: 0 }); b.box(.28, .14, .06, s * .34, 1.5, .402, GL); } b.at(0, .02, -.74, 0, () => crewGunner(b, 'c_ranger', 0, 0, 0, [1.12, .33])); });
  b.part('barrel', [0, F0 + 1.14, gz], 'turret'); b.at(0, F0, gz, 0, () => { b.box(.14, .18, .6, 0, 1.16, -.04, 'k'); b.lathe([[.05, 0], [.05, .36], [.03, .38], [.03, 1.05], [.045, 1.07], [.045, 1.18], [.018, 1.18]], 0, 1.17, .24, 'k', { seg: 8, metal: .7, rough: .45 }); b.box(.18, .22, .32, -.19, 1.1, .02, OD); for (const s of [-1, 1]) rod(b, [s * .05, 1.16, -.33], [s * .05, 1.16, -.46], .015, 'k', 4); });
  b.meta.muzzle = [0, F0 + 1.17, gz + 1.44]; b.meta.recoil = .04; b.meta.h = 2.5;
}

/* ---------- drop zone ---------- */
function dropzone(b) {
  /* marked pad, a cargo canopy spilled beside its load, netted pallets, control unit */
  gravel(b, 7.8, 7.8, 0, 0); const px = .55, pz = .85, y = G + .09; b.box(5.4, .05, 5.4, px, G + .055, pz, PAD, { rough: 1 }); b.lathe([[1.75, 0], [2.05, 0], [2.05, .025], [1.75, .025]], px, y - .01, pz, WF, { axis: 'y', seg: 36 }); for (const r of [-1, 1]) b.box(3.3, .025, .4, px, y + r * .004, pz, 't', { ry: r * PI / 4, rough: .8, bevel: 0 });
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) { const cx = px + sx * 2.45, cz = pz + sz * 2.45; b.box(1.1, .03, .3, cx - sx * .4, y, cz, ORG, FLAT); b.box(.3, .03, 1.1, cx, y + .003, cz - sz * .4, ORG, FLAT); b.box(.16, .14, .16, cx + sx * .1, G + .14, cz + sz * .1, lamp(0xffb040), FLAT); }
  P(b, -2.6, -2.75, 0, () => { unit(b, 2.3, 1.7, 1.9, { lit: 1 }); b.box(1.3, .06, 1.1, .3, 1.77, .1, 't', { bevel: .015 }); b.at(-.7, 1.73, -.3, 0, () => ac(b, .8)); whip(b, .9, 1.7, -.7, 1.8); });
  [[-.45, CNV, .95], [.75, 0x5d6a42, .8], [1.95, SHL, 1.05], [3.1, CNV, .7]].forEach(q => P(b, q[0], -2.95, 0, () => pallet(b, q[1], q[2]))); b.at(.15, G + 1.06, -2.95, .08, () => pallet(b, CNV, .7));
  /* the canopy: gored dome lying on its side, lines running to the load */
  P(b, -3.0, 2.3, 0, () => { b.at(.1, .02, .85, [.5, 0, 0], () => { const n = 10, R = 1.05; for (let k = 0; k < n; k++) { const a0 = k * TAU / n, a1 = (k + 1) * TAU / n, g = (a, t, r) => [Math.cos(a) * Math.cos(t) * r, Math.sin(t) * r * .82, Math.sin(a) * Math.cos(t) * r]; const st = []; for (let i = 0; i <= 5; i++) { const t = i / 5 * 1.45, p = g(a0, t, R), m = g((a0 + a1) / 2, t, R * 1.05), q = g(a1, t, R); st.push([p, m, q]); } for (let i = 0; i < 5; i++) { const u = st[i], v = st[i + 1]; b.loft([{ at: 0, pts: [[0, 0], [1, 0], [2, 0]] }, { at: 1, pts: [[0, 0], [1, 0], [2, 0]] }], 0, 0, 0, k % 2 ? SKN : 't', { open: 1, crease: 1.2, rough: .9, warp: (x, y0, z) => (z ? v : u)[x] }); } } }); b.at(0, 0, -1.35, .2, () => pallet(b, 0x5d6a42, .8)); for (const s of [-.7, -.25, .25, .7]) rod(b, [s * .5, .95, -1.35], [s * 1.2 + .1, .12 + (.7 - Math.abs(s)) * .3, .1], .012, 0xe6e4da, 3); });
  P(b, 3.45, 3.5, 0, () => { b.box(.36, .18, .36, 0, .09, 0, CONC2); b.cyl(.05, 3.4, 0, 1.7, 0, SHL, { seg: 5 }); b.at(0, 3.4, 0, [.3, -2.2, 0], () => { b.lathe([[.28, 0], [.23, .4], [.18, .8], [.13, 1.3]], 0, 0, .05, ORG, { seg: 8 }); for (const k of [.3, .9]) b.cyl(.235 - k * .08, .24, 0, 0, .05 + k, 'w', { rx: HP, seg: 8 }); }); }); P(b, 3.65, -1.5, -2.2, () => ledMast(b, 3.6)); P(b, -3.5, -.9, 0, () => { drum(b, 0, 0, RED); drum(b, .64, 0, 0x8c7a52); });
  b.meta.pad = [px, G + .05, pz]; b.meta.flat = true; b.meta.h = 2.6;
}

/* ---------- space launch complex ---------- */
function launch(b) {
  /* white two-stage rocket against a tan service tower, propellant spheres, control block and a tracking dish */
  const px = 1.9, pz = -1.3; gravel(b, 9.8, 9.8, 0, 0); b.cyl(2.35, .5, px, G + .25, pz, PAD, { seg: 32 }); b.lathe([[1.9, 0], [2.15, 0], [2.15, .03], [1.9, .03]], px, G + .5, pz, 't', { axis: 'y', seg: 36 }); b.cyl(1.1, .16, px, G + .58, pz, 'd', { seg: 20 }); b.box(1.5, .36, 2.6, px, G + .18, pz + 3.1, 0x4c4a45, FLAT); for (const s of [-1, 1]) b.box(.24, .56, 2.7, px + s * .86, G + .28, pz + 3.1, PAD, { bevel: .03 });
  P(b, px + 1.95, pz, 0, () => { const H = 9.4; for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.18, H, .18, sx * .52, H / 2, sz * .52, SHL, FLAT); for (let i = 0; i < 7; i++) { const y = .3 + i * 1.3; b.box(1.24, .12, 1.24, 0, y + 1.2, 0, i % 2 ? PND : SHL, FLAT); for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => bar(b, [i % 2 ? -.52 : .52, y, .52], [i % 2 ? .52 : -.52, y + 1.2, .52], .08, .08, SHL)); } b.box(.7, H - .4, .7, .06, H / 2, 0, PNL, FLAT); for (const y of [3.0, 5.6, 7.9]) { b.box(1.45, .24, .36, -1.0, y, 0, y > 7 ? 't' : SHL, { bevel: .02 }); b.box(.2, .5, .7, -1.45, y, 0, 'd', { bevel: .02 }); } b.box(1.4, .12, 1.4, 0, H + .02, 0, PND); mast2w(b, H); });
  b.part('rocket'); const SK = 0xf0efe9, DR = 0x33373b; b.lathe([[.5, .55], [.58, .8], [.58, 4.9], [.5, 5.15], [.5, 5.45], [.58, 5.6], [.66, 5.95], [.66, 7.1], [.56, 7.8], [.34, 8.4], [.12, 8.75], [.001, 8.82]], px, G + .1, pz, SK, { axis: 'y', seg: 24, rough: .4, crease: .5 }); b.cyl(.595, .7, px, G + 3.4, pz, 't', { seg: 24 }); b.cyl(.59, .3, px, G + 4.85, pz, DR, { seg: 24 }); b.cyl(.6, .24, px, G + 1.0, pz, DR, { seg: 24 }); b.cyl(.51, .28, px, G + 5.4, pz, DR, { seg: 24 }); b.box(.12, 1.7, .04, px, G + 2.0, pz + .58, DR, FLAT); for (let k = 0; k < 4; k++) b.at(px, G + 1.0, pz, k * HP + .78, () => b.ext([[.55, -.35], [1.05, -.45], [1.05, .0], [.55, .75]], .06, 0, 0, 0, DR, FLAT)); for (let k = 0; k < 5; k++) { const a = k * TAU / 5; b.cyl(.13, .3, px + Math.cos(a) * .3, G + .66, pz + Math.sin(a) * .3, 'm', { seg: 8, rt: .7 }); }
  b.part('body');
  P(b, -2.6, 2.75, 0, () => { pblock(b, 4.0, 2.2, 2.8, 0, 0, 0, { skirt: 1 }); b.at(0, 0, 1.4, 0, () => { b.box(2.1, .74, .06, -.6, 1.32, .02, SHL, FLAT); b.box(1.96, .6, .06, -.6, 1.32, .035, LIT); for (const x of [-1.1, -.6, -.1]) b.box(.05, .6, .08, x, 1.32, .04, SHL, FLAT); b.box(.9, 1.75, .06, 1.2, .88, .02, SHL, FLAT); b.box(.7, 1.6, .06, 1.2, .8, .04, PND, FLAT); }); b.box(1.5, .06, 1.9, 1.0, 2.44, 0, 't', { bevel: .02 }); b.at(-.9, 2.4, -.2, 0, () => { b.cyl(.5, .24, 0, .12, 0, PND, { seg: 14 }); golf(b, .78, .8, SHL); }); whip(b, 1.7, 2.4, -1.1, 1.8); });
  P(b, -3.0, -2.7, 0, () => { b.cyl(1.6, .3, 0, .15, 0, PAD, { seg: 24 }); b.at(0, .3, 0, .6, () => dish(b, 1.9, .85, SHL)); }); for (const x of [-4.1, -2.4]) P(b, x, .15, 0, () => { b.sph(.78, 0, 1.25, 0, SHL, { seg: 20, rough: .4 }); b.cyl(.795, .2, 0, 1.25, 0, 't', { seg: 22 }); for (let k = 0; k < 5; k++) { const a = k * TAU / 5; rod(b, [Math.cos(a) * .72, 0, Math.sin(a) * .72], [Math.cos(a) * .72, 1.2, Math.sin(a) * .72], .06, PND, 6); } }); b.tube([[-2.4, G + .4, .15], [-1.4, G + .2, .1], [-.3, G + .3, -.4], [.2, G + .5, -.8]], .09, SHL, { seg: 7 });
  for (const [x, z] of [[-.75, -4.3], [4.6, 1.7]]) { b.cyl(.07, 11.6, x, G + 5.8, z, SHL, { seg: 6, rt: .4 }); b.box(.5, .2, .5, x, G + .1, z, PAD); } P(b, 4.4, 4.2, -2.4, () => ledMast(b, 4)); P(b, 3.2, 4.4, 0, () => solar(b, 2, 1.0, 1.0));
  b.meta.h = 9; b.meta.pad = [px, G + .66, pz];
}
const mast2w = (b, H) => { b.cyl(.05, 1.6, 0, H + .8, 0, SHL, { seg: 5 }); b.box(.16, .16, .16, .3, H + .16, .3, lamp(0xff3020), FLAT); };

export const US = { slab: PAD, hq, power, depot, factory, turret: gun, barracks, airfield, tech, relay, power2, aa, fb_cram: cram, fb_tow: tow, fb_radar: radar, super: uplink, dropzone, intel: launch, bunker, tower, traps };
