/* Naval yards (rust/data/naval.json `building`), one per faction, each modelled on its portrait photo
   (art/b_navalyard*.jpg). Built on the shore with +z toward the water: land is x, z in [-5, 5], the quay
   edge is z = 5, and ships launch down the centre line, so x in [-2, 2] stays clear beyond it. */
import { MB } from '../kit.js';
import { F } from '../data.js';
import { SURF } from '../surfaces.js';
import { boat, crew } from './naval.js';

const HP = Math.PI / 2, G = .1;
const p = (hex, rough = .85, metal = 0, s) => [hex, 0, 0, metal, 0, rough, s == null ? undefined : SURF[s]];
const CONC = p(0xa3a198, .95, 0, 'concrete'), CONC2 = p(0x86847c, .95, 0, 'concrete'), PILE = p(0x6a6862, .9, 0, 'concrete');
const TARMAC = p(0x4d4f52, .95, 0, 'tarmac'), RUBBER = p(0x1b1c1e, .9), IRON = p(0x2a2c2f, .6, .5), STEEL = p(0x8b9196, .5, .6, 'steel');
const WHITE = p(0xe6e4dc, .6, .05), LINE = p(0xe8e4d4, .7), YEL = p(0xd9b12e, .65, .1), RED = p(0xb8342a, .65, .1);
const TIMBER = p(0x8a6a44, .92, 0, 'wood'), TIMBER2 = p(0x5a4330, .94, 0, 'wood'), RUST = p(0x7a4a32, .9, .2, 'corrugated');
const BLK = p(0x1e2022, .6, .4);
const LAMP = [0xfff0c4, 0, 0, 0, 1, .4], DARK = p(0x16181a, .9), ROPE = p(0xb8a77c, .95);
const SKIN_HAT = { yel: p(0xe0b820, .7), blu: p(0x2a3a55, .9), wht: p(0xe8e8e2, .7), olv: p(0x4b5236, .9), red: p(0x8e2a22, .9) };

/* box between two points (long axis from a to c) */
function beam(b, a, c, w, t, col, o) {
  const dx = c[0] - a[0], dy = c[1] - a[1], dz = c[2] - a[2], L = Math.hypot(dx, dy, dz) || 1e-3;
  b.box(w, t, L, (a[0] + c[0]) / 2, (a[1] + c[1]) / 2, (a[2] + c[2]) / 2, col, { ry: Math.atan2(dx, dz), rx: -Math.asin(dy / L), bevel: 0, ...o });
}
/* four-chord lattice girder from a to c, w wide and hh deep, n bays */
function truss(b, a, c, w, hh, col, n = 6, t = .05) {
  const d = [c[0] - a[0], c[1] - a[1], c[2] - a[2]], L = Math.hypot(...d), u = d.map(v => v / L);
  let l = [u[2], 0, -u[0]]; const ll = Math.hypot(l[0], l[2]); l = ll < 1e-4 ? [1, 0, 0] : [l[0] / ll, 0, l[2] / ll];
  const up = [u[1] * l[2] - u[2] * l[1], u[2] * l[0] - u[0] * l[2], u[0] * l[1] - u[1] * l[0]];
  const P = (q, sx, sy) => [0, 1, 2].map(i => a[i] + d[i] * q + l[i] * sx * w / 2 + up[i] * sy * hh / 2);
  for (const sx of [-1, 1]) for (const sy of [-1, 1]) beam(b, P(0, sx, sy), P(1, sx, sy), t, t, col);
  for (let i = 0; i < n; i++) {
    const q0 = i / n, q1 = (i + 1) / n, f = i % 2 ? 1 : -1;
    for (const sx of [-1, 1]) beam(b, P(q0, sx, f), P(q1, sx, -f), t * .7, t * .7, col);
    beam(b, P(q0, f, 1), P(q1, -f, 1), t * .7, t * .7, col);
  }
}
/* square lattice tower: w wide at the foot, w1 at the top */
function tower(b, x, y0, z, w, w1, h, col, n = 5, t = .07) {
  const C = [[1, 1], [1, -1], [-1, -1], [-1, 1]], at = q => (w + (w1 - w) * q) / 2;
  for (const [sx, sz] of C) beam(b, [x + sx * at(0), y0, z + sz * at(0)], [x + sx * at(1), y0 + h, z + sz * at(1)], t, t, col);
  for (let i = 0; i < n; i++) {
    const q0 = i / n, q1 = (i + 1) / n, a0 = at(q0), a1 = at(q1);
    for (let e = 0; e < 4; e++) {
      const A = C[e], B = C[(e + 1) % 4], f = (i + e) % 2;
      beam(b, [x + (f ? A : B)[0] * a0, y0 + h * q0, z + (f ? A : B)[1] * a0], [x + (f ? B : A)[0] * a1, y0 + h * q1, z + (f ? B : A)[1] * a1], t * .6, t * .6, col);
      beam(b, [x + A[0] * a1, y0 + h * q1, z + A[1] * a1], [x + B[0] * a1, y0 + h * q1, z + B[1] * a1], t * .6, t * .6, col);
    }
  }
}
/* gabled hall: w (x) by d (z), walls wh high, roof rising rh; o.ridge 'z' (default) or 'x' */
function gable(b, x, z, w, d, y0, wh, rh, wall, roof, o = {}) {
  const ax = o.ridge || 'z', hs = (ax === 'z' ? w : d) / 2, len = ax === 'z' ? d : w, e = o.eave ?? .14, t = .07, dr = e * rh / hs;
  b.box(w, wh, d, x, y0 + wh / 2, z, wall, { bevel: .03 });
  const tri = [[-hs, 0], [hs, 0], [0, rh]];
  b.loft([{ at: -len / 2 + .03, pts: tri }, { at: len / 2 - .03, pts: tri }], x, y0 + wh, z, wall, { axis: ax });
  const rp = [[-hs - e, -dr], [0, rh], [hs + e, -dr], [hs + e, -dr + t], [0, rh + t], [-hs - e, -dr + t]];
  b.loft([{ at: -len / 2 - e, pts: rp }, { at: len / 2 + e, pts: rp }], x, y0 + wh + .01, z, roof, { axis: ax, crease: .3, open: true });
  if (o.ridgeCap) ax === 'z' ? b.box(.16, .08, len + e * 2, x, y0 + wh + rh + .08, z, o.ridgeCap, { bevel: 0 }) : b.box(len + e * 2, .08, .16, x, y0 + wh + rh + .08, z, o.ridgeCap, { bevel: 0 });
}
const rect = (w, d) => [[w / 2, -d / 2], [w / 2, d / 2], [-w / 2, d / 2], [-w / 2, -d / 2]];
/* hipped roof over a w x d plan */
function hip(b, x, y, z, w, d, h, col, e = .12) {
  const k = Math.min(w, d) / 2 * .98;
  b.loft([{ at: 0, pts: rect(w + e * 2, d + e * 2) }, { at: .06, pts: rect(w + e * 2, d + e * 2) }, { at: h, pts: rect(Math.max(.02, w - k * 2), Math.max(.02, d - k * 2)) }], x, y, z, col, { axis: 'y', crease: .4 });
}
/* row of n panes between a0 and a1 on a wall at c: facing z, or facing x with o.x */
function wins(b, a0, a1, y, c, n, w, hh, o = {}) {
  for (let i = 0; i < n; i++) { const a = n === 1 ? (a0 + a1) / 2 : a0 + (a1 - a0) * i / (n - 1); o.x ? b.box(.04, hh, w, c, y, a, o.col || 'g', { bevel: 0 }) : b.box(w, hh, .04, a, y, c, o.col || 'g', { bevel: 0 }); }
}
function bollard(b, x, z, y = G, col = IRON) { b.cyl(.075, .2, x, y + .1, z, col, { seg: 7 }); b.cyl(.11, .06, x, y + .22, z, col, { seg: 7 }); }
function lamp(b, x, z, h = 1.9, y = G, dx = 0, dz = .28, col = STEEL) {
  b.cyl(.03, h, x, y + h / 2, z, col, { seg: 5 }); beam(b, [x, y + h, z], [x + dx, y + h + .06, z + dz], .035, .035, col);
  b.box(.12, .04, .2, x + dx, y + h + .03, z + dz, LAMP, { bevel: 0, ry: Math.atan2(dx, dz) });
}
function flood(b, x, z, h = 4, y = G, ry = 0, col = STEEL) {
  b.cyl(.05, h, x, y + h / 2, z, col, { seg: 6, rt: .6 }); b.box(.7, .05, .08, x, y + h, z, col, { ry, bevel: 0 });
  for (let i = -1; i <= 1; i++) b.box(.17, .15, .07, x + Math.cos(ry) * i * .24, y + h + .1, z - Math.sin(ry) * i * .24, LAMP, { ry, rx: .35, bevel: 0 });
}
function flag(b, x, z, h = 3, y = G, col = 't') { b.cyl(.03, h, x, y + h / 2, z, STEEL, { seg: 5 }); b.sph(.05, x, y + h + .03, z, YEL, { seg: 6 }); b.box(.7, .42, .02, x + .37, y + h - .26, z, col, { bevel: 0 }); }
/* shipping container, long axis z (or x with ry = HP) */
function cont(b, x, y, z, col, ry = 0, len = 1.35) {
  b.box(.54, .57, len, x, y + .285, z, col, { ry, bevel: .012 });
  const s = Math.sin(ry), c = Math.cos(ry);
  b.box(.5, .5, .02, x + s * (len / 2 + .005), y + .285, z + c * (len / 2 + .005), p(0x2a2c2e, .7, .3), { ry, bevel: 0 });
  for (const k of [-.12, .12]) b.box(.02, .5, .03, x + s * (len / 2 + .02) + c * k, y + .285, z + c * (len / 2 + .02) - s * k, STEEL, { ry, bevel: 0 });
}
function drum(b, x, z, col, y = G, lie = 0) { b.cyl(.13, .36, x, y + (lie ? .13 : .18), z, col, { seg: 8, rz: lie ? HP : 0 }); }
function tank(b, x, z, r, h, col, y = G) {
  b.cyl(r, h, x, y + h / 2, z, col, { seg: 16 }); b.sph(r * .98, x, y + h, z, col, { half: 1, sy: .28, seg: 16 });
  b.torus(r * 1.005, .02, x, y + h * .98, z, STEEL, { rx: HP, seg: 16 }); b.box(.1, h, .04, x, y + h / 2, z + r + .02, STEEL, { bevel: 0 });
}
function truck(b, x, z, col, o = {}) {
  const s = o.flip ? -1 : 1, L = o.len || 1.5, y = o.y ?? G, bed = o.bed || col;
  b.box(.5, .42, .46, x, y + .42, z + s * (L / 2 - .23), col, { bevel: .04 }); b.box(.44, .16, .03, x, y + .5, z + s * (L / 2 + .005), 'g', { bevel: 0 });
  b.box(.52, .1, L, x, y + .22, z, p(0x24262a, .8), { bevel: 0 }); b.box(.52, o.tall ?? .22, L - .56, x, y + .27 + (o.tall ?? .22) / 2, z - s * .26, bed, { bevel: .02 });
  for (const sx of [-1, 1]) for (const k of [-.3, .34]) b.cyl(.12, .1, x + sx * .25, y + .12, z + s * L * k, RUBBER, { seg: 8, rz: HP });
}
function person(b, x, z, y = G, c = p(0x4a5560, .9), hat = SKIN_HAT.blu) { crew(b, x, y, z, c, hat); }
/* small hull on its keel at (x, y, z), bow toward +z */
function craft(b, x, y, z, L, B, D, col, o = {}) {
  const hb = B / 2, s = (k, w, sh = 1) => ({ at: k * L, pts: [[w * hb, D * sh], [w * hb * .94, D * .4], [w * hb * .45, 0], [-w * hb * .45, 0], [-w * hb * .94, D * .4], [-w * hb, D * sh]] });
  const st = o.st || [[-.5, .78, o.stern ?? 1], [-.32, 1, 1], [.08, 1, 1], [.34, .68, 1.08], [.5, .05, o.bow ?? 1.25]];
  b.loft(st.map(q => s(...q)), x, y, z, col, { crease: .5, ...o.rot });
  b.loft(st.slice(0, -1).map(q => ({ at: q[0] * L * .98, pts: [[q[1] * hb * .93, D * q[2] - .03], [-q[1] * hb * .93, D * q[2] - .03], [-q[1] * hb * .93, D * q[2] - .08], [q[1] * hb * .93, D * q[2] - .08]] })), x, y, z, o.deck || p(0x55585c, .9), { crease: .9, ...o.rot });
  if (o.stripe) b.loft(st.map(q => ({ at: q[0] * L * 1.001, pts: [[q[1] * hb * 1.01, D * q[2] * .98], [q[1] * hb * 1.0, D * q[2] * .8], [-q[1] * hb * 1.0, D * q[2] * .8], [-q[1] * hb * 1.01, D * q[2] * .98]] })), x, y, z, o.stripe, { crease: .5, open: true, ...o.rot });
}
/* apron slab, quay wall and coping */
function ground(b, top, o = {}) {
  b.box(9.8, 2.2, 9.8, 0, -1.0, 0, top, { bevel: .05 });
  b.box(9.84, 1.8, .32, 0, -.76, 4.9, o.wall || CONC2, { bevel: .03 });
  b.box(9.84, .1, .5, 0, G + .03, 4.74, o.cope || o.wall || CONC2, { bevel: .02 });
  if (o.fend !== false) for (let i = 0; i < 8; i++) b.box(.13, .7, .1, -4.2 + i * 1.2, -.28, 5.1, RUBBER, { bevel: 0 });
}
/* finger pier from the quay: deck on piles, or a solid mole with o.solid */
function pier(b, x, z0, len, w, o = {}) {
  const deck = o.deck || CONC, y = o.y ?? G, zc = z0 + len / 2;
  if (o.solid) { b.box(w, 2.0, len, x, y - 1.0, zc, o.solid, { bevel: .04 }); b.box(w + .06, .09, len + .06, x, y + .02, zc, deck, { bevel: .02 }); }
  else {
    b.box(w, .2, len, x, y - .08, zc, deck, { bevel: .03 });
    const n = Math.round(len / 1.8);
    for (let i = 0; i <= n; i++) {
      const z = z0 + .3 + i * (len - .6) / n;
      b.box(w * .97, .15, .24, x, y - .25, z, o.cap || CONC2, { bevel: 0 });
      for (const s of [-1, 1]) b.cyl(.085, 2.0, x + s * w * .38, y - 1.3, z, o.pile || PILE, { seg: 6 });
    }
  }
  if (o.kerb) for (const s of [-1, 1]) b.box(.07, .07, len - .1, x + s * (w / 2 - .05), y + .05, zc, o.kerb, { bevel: 0 });
  const m = Math.max(2, Math.round(len / 2.4));
  for (let i = 0; i < m; i++) for (const s of [-1, 1]) {
    const z = z0 + .7 + i * (len - 1.3) / (m - 1);
    if (o.bollards !== false) bollard(b, x + s * (w / 2 - .2), z, y + (o.solid ? .05 : 0), o.iron);
    if (o.fend !== false) for (const k of [-.45, .45]) b.box(.09, .5, .18, x + s * (w / 2 + .045), y - .32, z + k, RUBBER, { bevel: 0 });
  }
}
/* pair of crane rails with sleepers */
function rails(b, x0, z0, x1, z1, y = G, g = .5) {
  const dx = x1 - x0, dz = z1 - z0, L = Math.hypot(dx, dz), nx = -dz / L, nz = dx / L;
  for (const s of [-1, 1]) beam(b, [x0 + nx * s * g / 2, y + .02, z0 + nz * s * g / 2], [x1 + nx * s * g / 2, y + .02, z1 + nz * s * g / 2], .04, .04, IRON);
}
/* slewing harbour crane on a four-legged portal; the jib points along +z turned by o.yaw */
function jibCrane(b, x, z, o = {}) {
  const y0 = o.y ?? G, H = o.h ?? 2.6, g = o.gauge ?? 1.2, c1 = o.col || YEL, c2 = o.house || c1, jl = o.jib ?? 4.4, ja = o.ang ?? .85, yaw = o.yaw || 0, k = o.s || 1;
  for (const sx of [-1, 1]) {
    for (const sz of [-1, 1]) { beam(b, [x + sx * g / 2, y0 + .16, z + sz * g * .55], [x + sx * .3 * k, y0 + H, z + sz * .3 * k], .13 * k, .13 * k, c1); b.box(.2, .16, .44, x + sx * g / 2, y0 + .08, z + sz * g * .55, IRON, { bevel: 0 }); }
    beam(b, [x + sx * g / 2, y0 + .34, z - g * .55], [x + sx * g / 2, y0 + .34, z + g * .55], .1, .12, c1);
    beam(b, [x + sx * (g / 2 - .1), y0 + H * .62, z - g * .3], [x + sx * (g / 2 - .1), y0 + H * .62, z + g * .3], .07, .07, c1);
  }
  for (const sz of [-1, 1]) beam(b, [x - g * .38, y0 + H * .62, z + sz * g * .3], [x + g * .38, y0 + H * .62, z + sz * g * .3], .07, .07, c1);
  b.box(.86 * k, .12, .86 * k, x, y0 + H, z, c1, { bevel: .02 }); b.cyl(.36 * k, .14, x, y0 + H + .13, z, IRON, { seg: 12 });
  const cs = Math.cos(yaw), sn = Math.sin(yaw), R = (px, py, pz) => [x + (px * cs + pz * sn) * k, y0 + H + .2 + py * k, z + (-px * sn + pz * cs) * k];
  const at = (q, w, h, d, col, oo) => b.box(w * k, h * k, d * k, q[0], q[1], q[2], col, { ry: yaw, ...oo });
  at(R(0, .42, -.4), .86, .74, 1.6, c2, { bevel: .04 }); at(R(0, .82, -.4), .9, .06, 1.66, o.roof || WHITE, { bevel: 0 });
  at(R(0, .3, -1.35), .8, .44, .36, p(0x3a3d40, .8, .2), { bevel: .03 });
  at(R(.5, .5, .3), .3, .42, .46, c2, { bevel: .03 }); at(R(.5, .56, .54), .26, .24, .03, 'g', { bevel: 0 }); at(R(.66, .56, .3), .03, .24, .4, 'g', { bevel: 0 });
  const apex = R(0, 2.1, -.55), foot = R(0, .5, .46), tip = [foot[0] + sn * jl * Math.cos(ja) * k, foot[1] + jl * Math.sin(ja) * k, foot[2] + cs * jl * Math.cos(ja) * k];
  for (const sx of [-1, 1]) { beam(b, R(sx * .3, .8, -.1), apex, .07 * k, .07 * k, c1); beam(b, R(sx * .3, .8, -1.1), apex, .06 * k, .06 * k, c1); }
  truss(b, foot, tip, .34 * k, .3 * k, o.jibCol || c1, o.bays || 7, .05 * k);
  beam(b, apex, tip, .025, .025, IRON); beam(b, apex, [(foot[0] + tip[0]) / 2, (foot[1] + tip[1]) / 2 + .1, (foot[2] + tip[2]) / 2], .02, .02, IRON);
  const drop = o.drop ?? (tip[1] - y0 - 1.3);
  b.cyl(.012, drop, tip[0], tip[1] - drop / 2, tip[2], IRON, { seg: 4 }); b.box(.14, .2, .1, tip[0], tip[1] - drop - .1, tip[2], YEL, { bevel: .02 });
  return tip;
}
const tyre = (b, x, y, z, o = {}) => b.torus(.13, .055, x, y, z, RUBBER, { seg: 8, ...o });
/* rotating scanner on a pedestal: the `radar` part spins on buildings */
function scanner(b, x, y, z, w, col = WHITE) {
  b.part('radar', [x, y, z]);
  b.cyl(.04, .14, x, y + .07, z, STEEL, { seg: 6 }); b.box(w, .12, .06, x, y + .2, z, col, { bevel: .02 }); b.box(w * .9, .04, .12, x, y + .15, z + .04, col, { bevel: 0 });
  b.part('body');
}

/* ------------------------------------------------------------ coalition */
/* Naval Station: concrete finger piers with shore services, a harbour control tower and a pier crane. */
function coalition(b) {
  const TAN = p(0xc9bea4, .85, 0, 'plaster'), TRIM = p(0x8f8672, .85, 0, 'plaster'), GREY = p(0xb4b9bc, .6, .3, 'corrugated'), ROOF = p(0x5d6a76, .6, .3, 'corrugated');
  const NAVY = p(0x2c4a6e, .6, .2), HAZE = p(0x8f979e, .58, .25), CRANE = p(0xe4e2d8, .55, .3);
  ground(b, CONC);
  b.box(9.6, .02, 2.0, 0, G + .01, .7, TARMAC, { bevel: 0 });
  for (let i = 0; i < 7; i++) b.box(.5, .01, .06, -4 + i * 1.35, G + .025, .7, LINE, { bevel: 0 });
  b.box(9.6, .01, .07, 0, G + .025, 4.3, YEL, { bevel: 0 });
  for (let i = 0; i < 6; i++) bollard(b, -4.5 + i * 1.8, 4.72, G + .08);
  /* piers */
  for (const s of [-1, 1]) {
    const x = s * 3.35;
    pier(b, x, 5, 13, 1.7, { kerb: YEL });
    b.box(.05, .01, 12.6, x, G + .025, 11.5, LINE, { bevel: 0 });
    for (let i = 0; i < 4; i++) lamp(b, x + s * .7, 6.2 + i * 3.6, 2.0, G, -s * .32, 0);
    for (let i = 0; i < 3; i++) { const z = 7.4 + i * 3.8; b.box(.3, .34, .5, x + s * .52, G + .19, z, WHITE, { bevel: .02 }); b.box(.31, .08, .51, x + s * .52, G + .3, z, NAVY, { bevel: 0 }); b.cyl(.11, .07, x + s * .52, G + .2, z + .42, RED, { seg: 8, rz: HP }); b.box(.2, .16, .22, x + s * .55, G + .1, z - .5, YEL, { bevel: .02 }); }
    b.box(.9, .62, 1.1, x, G + .33, 17.1, WHITE, { bevel: .03 }); b.box(.98, .06, 1.18, x, G + .67, 17.1, ROOF, { bevel: 0 }); wins(b, 16.8, 17.4, G + .42, x - s * .46, 2, .22, .2, { x: 1 });
    b.cyl(.015, .9, x + .3, G + 1.1, 17.4, STEEL, { seg: 4 }); b.box(.12, .12, .12, x - .2, G + .76, 16.8, RED, { bevel: 0, emis: .8 });
    /* camels: floating fender rafts along the inner face */
    for (const z of [8.2, 13.4]) { b.box(.36, .7, 1.5, x - s * 1.06, -.35, z, p(0x3a3d3f, .9), { bevel: .03 }); for (const k of [-.5, 0, .5]) tyre(b, x - s * 1.26, -.12, z + k, { ry: HP }); }
  }
  rails(b, -3.35, 5.4, -3.35, 15.6, G, .9);
  jibCrane(b, -3.35, 9.6, { gauge: .95, h: 2.3, col: CRANE, house: CRANE, jibCol: YEL, roof: NAVY, jib: 4.6, ang: .78, yaw: .12, s: .92 });
  cont(b, 3.1, G, 9.2, NAVY); cont(b, 3.1, G, 10.7, p(0x7b8288, .7, .2)); cont(b, 3.1, G + .58, 9.9, HAZE);
  b.box(.34, .3, .5, 3.7, G + .25, 13.0, YEL, { bevel: .04 }); b.box(.04, .5, .04, 3.7, G + .35, 13.3, IRON, { bevel: 0 }); b.box(.3, .03, .3, 3.7, G + .14, 13.45, IRON, { bevel: 0 });
  beam(b, [2.55, G + .05, 11.6], [1.9, -.25, 11.6], .34, .04, STEEL); person(b, 3.5, 11.8); person(b, -3.0, 12.4, G, p(0x48536a, .9), SKIN_HAT.wht);
  /* harbour operations building and control tower */
  const ox = -2.5, oz = -2.9;
  b.box(4.0, 1.5, 2.7, ox, G + .75, oz, TAN, { bevel: .03 }); b.box(4.1, .1, 2.8, ox, G + 1.55, oz, TRIM, { bevel: .02 }); b.box(4.04, .12, 2.74, ox, G + .06, oz, TRIM, { bevel: 0 });
  for (const y of [.5, 1.15]) { wins(b, ox - 1.6, ox + 1.6, G + y, oz + 1.36, 8, .3, .3); wins(b, oz - .9, oz + .9, G + y, ox + 2.01, 4, .3, .3, { x: 1 }); wins(b, oz - .9, oz + .9, G + y, ox - 2.01, 4, .3, .3, { x: 1 }); }
  b.box(.9, .06, .5, ox - .4, G + .82, oz + 1.6, 't', { bevel: 0 }); b.box(.6, .6, .04, ox - .4, G + .4, oz + 1.37, p(0x30353a, .5, .3), { bevel: 0 });
  for (const sx of [-1, 1]) b.cyl(.025, .76, ox - .4 + sx * .4, G + .42, oz + 1.8, STEEL, { seg: 4 });
  for (const [x, z] of [[-.9, -.6], [.2, -.7], [1.2, .4]]) { b.box(.5, .26, .4, ox + x, G + 1.73, oz + z, STEEL, { bevel: .02 }); b.cyl(.14, .04, ox + x, G + 1.87, oz + z, IRON, { seg: 8 }); }
  const tx = ox + 1.15, tz = oz - .35;
  b.box(1.05, 2.5, 1.05, tx, G + 2.8, tz, TAN, { bevel: .04 }); wins(b, G + 2.2, G + 3.6, tx, tz + .53, 1, .2, 1.2);
  b.cyl(.98, .14, tx, G + 4.1, tz, TRIM, { seg: 8 }); b.cyl(.86, .5, tx, G + 4.42, tz, 'g', { seg: 8, rt: 1.14 }); b.cyl(1.04, .1, tx, G + 4.72, tz, WHITE, { seg: 8 }); b.cyl(.5, .16, tx, G + 4.84, tz, TRIM, { seg: 8 });
  b.torus(1.0, .015, tx, G + 4.3, tz, STEEL, { rx: HP, seg: 8 });
  b.cyl(.04, 1.3, tx, G + 5.5, tz, STEEL, { seg: 5 }); b.box(.9, .03, .03, tx, G + 5.8, tz, STEEL, { bevel: 0 }); b.box(.1, .1, .1, tx, G + 6.2, tz, RED, { bevel: 0, emis: .9 });
  for (const sx of [-1, 1]) b.cyl(.008, .5, tx + sx * .42, G + 6.05, tz, STEEL, { seg: 3 });
  b.sph(.2, tx - .45, G + 5.0, tz + .3, WHITE, { seg: 10 });
  scanner(b, tx + .25, G + 4.92, tz - .2, .8);
  /* boat maintenance shed with a patrol boat on its trailer */
  const sx = 2.7, sz = -2.9;
  gable(b, sx, sz, 3.8, 3.6, G, 1.9, .55, GREY, ROOF, { ridgeCap: STEEL });
  b.box(2.3, 1.5, .05, sx, G + .75, sz + 1.81, p(0x41474d, .5, .4, 'corrugated'), { bevel: 0 }); b.box(3.8, .2, .05, sx, G + 1.72, sz + 1.82, 't', { bevel: 0 });
  for (let i = 1; i < 5; i++) b.box(2.3, .015, .06, sx, G + i * .3, sz + 1.82, STEEL, { bevel: 0 });
  b.box(.9, 1.2, 2.4, sx + 2.3, G + .6, sz - .3, GREY, { bevel: .02 }); b.box(1.0, .06, 2.5, sx + 2.32, G + 1.22, sz - .3, ROOF, { rz: -.12, bevel: 0 });
  craft(b, sx - .2, G + .3, 0.2, 2.5, .72, .32, HAZE, { deck: p(0x4a4e52, .9) }); b.box(.44, .3, .7, sx - .2, G + .76, .1, HAZE, { bevel: .04 }); b.box(.4, .12, .03, sx - .2, G + .82, .46, 'g', { bevel: 0, rx: -.3 });
  b.box(.5, .06, 2.3, sx - .2, G + .24, .1, IRON, { bevel: 0 }); for (const s of [-1, 1]) for (const k of [-.5, .1]) b.cyl(.11, .09, sx - .2 + s * .32, G + .11, .1 + k, RUBBER, { seg: 8, rz: HP });
  boat(b, sx + 1.1, G + .16, -.3, 1.25); for (const k of [-.3, .3]) b.box(.5, .16, .1, sx + 1.1, G + .08, -.3 + k, TIMBER2, { bevel: 0 });
  /* fuel farm inside a bund, with the line run out to the pier */
  for (const z of [1.9, 3.3]) tank(b, 4.15, z, .52, 1.25, WHITE);
  for (const [w, d, x, z] of [[1.5, .08, 4.15, 1.2], [1.5, .08, 4.15, 4.02], [.08, 2.9, 3.42, 2.6]]) b.box(w, .28, d, x, G + .14, z, CONC2, { bevel: 0 });
  b.tube([[4.15, G + .2, 3.8], [4.15, G + .5, 4.1], [3.9, G + .22, 4.5], [3.9, G + .18, 7.5]], .035, STEEL, { n: 10, seg: 5 });
  b.box(.5, .25, .3, 4.15, G + .12, .9, YEL, { bevel: .02 });
  /* helipad, stores, gate */
  b.torus(.85, .035, -.3, G + .035, 2.7, YEL, { rx: HP, seg: 24 }); for (const s of [-1, 1]) b.box(.07, .01, .7, -.3 + s * .25, G + .03, 2.7, LINE, { bevel: 0 }); b.box(.5, .01, .07, -.3, G + .03, 2.7, LINE, { bevel: 0 });
  cont(b, 1.5, G, 3.5, NAVY, HP); cont(b, 1.5, G, 2.92, p(0x9c4a32, .75, .2), HP); cont(b, 1.5, G + .58, 3.2, HAZE, HP);
  for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) b.box(.34, .3, .34, -2.6 + i * .42, G + .15 + j * .31, 3.6, j ? TIMBER : p(0x6f7a56, .9), { bevel: .015 });
  truck(b, -4.2, .9, WHITE, { bed: p(0xd9d7ce, .7) }); truck(b, -1.6, .5, p(0x5f6a52, .8), { len: 1.8, tall: .5, bed: p(0x6f7a5a, .9, 0, 'fabric'), flip: 1 });
  b.box(.6, .8, .6, .3, G + .4, -4.5, WHITE, { bevel: .03 }); b.box(.7, .06, .7, .3, G + .83, -4.5, NAVY, { bevel: 0 }); wins(b, .1, .5, G + .52, -4.19, 2, .16, .26);
  beam(b, [.7, G + .5, -4.25], [2.3, G + .62, -4.25], .05, .05, WHITE); for (let i = 0; i < 3; i++) b.box(.2, .055, .055, 1.0 + i * .5, G + .53 + i * .037, -4.25, RED, { bevel: 0, rz: .075 });
  for (const [x, z] of [[-.3, -3.3], [.8, -2.5]]) b.box(.8, .28, .2, x, G + .14, z, CONC2, { bevel: .03 });
  flood(b, -4.6, -.6, 4.2, G, HP); flood(b, 4.6, 4.4, 4.2, G, -.6); flag(b, -4.5, 3.9, 3.2);
  person(b, -.9, 1.9, G, p(0x4f5a4a, .9), SKIN_HAT.olv); person(b, 2.0, 1.2); person(b, -1.9, -1.2, G, p(0xe4e2da, .8), SKIN_HAT.wht);
}

/* ------------------------------------------------------------- meridian */
/* Naval Base: a shipyard. A goliath gantry spans the fitting-out basin in front of a blue-roofed assembly hall. */
function meridian(b) {
  const WALL = p(0x2463c4, .6, .3, 'corrugated'), BLUE = p(0xc9ccc8, .6, .3, 'corrugated'), LEAF = p(0xd6d9d4, .7, .2, 'corrugated'), SKY = p(0xa9c4d8, .5, .2), GRED = p(0xc23a2c, .55, .3, 'steel'), ORG = p(0xd8742a, .6, .3);
  const PRIMER = p(0xb23a2e, .75, .2), GREYH = p(0x8c969c, .56, .25), TILE = p(0xe2e0d8, .6, 0, 'plaster'), DKB = p(0x2c4a6a, .4, .4);
  ground(b, CONC2);
  b.box(9.6, .02, 9.5, 0, G + .005, 0, p(0x767670, .95, 0, 'concrete'), { bevel: 0 });
  for (let i = 0; i < 6; i++) bollard(b, -4.5 + i * 1.8, 4.72, G + .08);
  for (const s of [-1, 1]) {
    pier(b, s * 3.5, 5, 10.5, 1.6, { solid: CONC2, deck: CONC, kerb: YEL });
    rails(b, s * 3.5, 5.3, s * 3.5, 15.2, G + .06, 1.0);
    for (let i = 0; i < 3; i++) lamp(b, s * 4.15, 6.4 + i * 3.8, 1.8, G + .05, -s * .3, 0);
  }
  /* goliath gantry: rigid A-leg on the east quay, slender hinged leg on the west */
  const gz = 8.6, H = 9.3, gy = G + .1;
  for (const k of [-1, 1]) {
    beam(b, [3.5, gy + .3, gz + k * 1.25], [3.5, gy + H - .5, gz + k * .32], .34, .3, GRED);
    beam(b, [-3.5, gy + .3, gz + k * .5], [-3.5, gy + H - .5, gz + k * .3], .2, .2, GRED);
    for (const s of [-1, 1]) b.box(.3, .22, .7, s * 3.5, gy + .13, gz + k * (s > 0 ? 1.25 : .5), IRON, { bevel: .02 });
    b.box(7.9, .62, .3, 0, gy + H, gz + k * .32, GRED, { bevel: .03 });
    b.box(2.6, .34, .02, .2, gy + H, gz + k * .32 + k * .16, WHITE, { bevel: 0 });
    b.box(7.9, .04, .04, 0, gy + H + .33, gz + k * .32, IRON, { bevel: 0 });
  }
  beam(b, [3.5, gy + 2.2, gz - 1.02], [3.5, gy + 2.2, gz + 1.02], .2, .22, GRED); beam(b, [3.5, gy + 5.6, gz - .66], [3.5, gy + 5.6, gz + .66], .16, .18, GRED);
  beam(b, [-3.5, gy + 4.6, gz - .4], [-3.5, gy + 4.6, gz + .4], .12, .12, GRED);
  for (const s of [-1, 1]) b.box(.4, .5, 1.0, s * 3.75, gy + H, gz, GRED, { bevel: .03 });
  b.box(.5, .44, .5, 3.9, gy + H - .7, gz, WHITE, { bevel: .04 }); b.box(.52, .2, .4, 3.9, gy + H - .68, gz, 'g', { bevel: 0 });
  for (const [x, w] of [[1.3, 1.0], [-1.7, .8]]) {
    b.box(w, .3, .9, x, gy + H + .48, gz, YEL, { bevel: .03 }); b.box(w * .6, .22, .4, x, gy + H + .72, gz, p(0x4a4d50, .6, .3), { bevel: .02 });
    for (const k of [-.12, .12]) b.cyl(.012, 3.4, x + k, gy + H - 1.6, gz, IRON, { seg: 4 }); b.box(.5, .24, .16, x, gy + H - 3.4, gz, YEL, { bevel: .03 });
  }
  for (let i = 0; i < 9; i++) b.box(.04, .2, .04, -3.6 + i * .9, gy + H + .43, gz - .47, STEEL, { bevel: 0 });
  b.box(7.4, .03, .03, -.1, gy + H + .53, gz - .47, STEEL, { bevel: 0 }); b.box(.1, .1, .1, 0, gy + H + .7, gz + .32, RED, { bevel: 0, emis: .9 });
  /* assembly hall, door open on a hull block riding out on its transporter */
  const hx = -2.1, hz = -2.3;
  gable(b, hx, hz, 5.2, 4.8, G, 2.7, .7, WALL, BLUE, { eave: .1, ridgeCap: SKY });
  for (const s of [-1, 1]) b.box(.9, .04, 4.6, hx + s * 1.3, G + 2.7 + .7 * .52, hz, SKY, { rz: -s * Math.atan2(.7, 2.6), bevel: 0 });
  b.box(5.22, .5, 4.82, hx, G + .25, hz, DKB, { bevel: 0 }); b.box(5.24, .16, 4.84, hx, G + 2.3, hz, WHITE, { bevel: 0 });
  b.box(2.9, 2.2, .06, hx + .2, G + 1.1, hz + 2.4, DARK, { bevel: 0 });
  b.box(1.1, 2.2, .08, hx - 1.75, G + 1.1, hz + 2.46, LEAF, { bevel: 0 }); b.box(.75, 2.2, .08, hx + 2.0, G + 1.1, hz + 2.46, LEAF, { bevel: 0 });
  b.box(4.6, .34, .05, hx, G + 2.52, hz + 2.43, 't', { bevel: 0 });
  wins(b, hz - 1.9, hz + 1.9, G + 1.7, hx - 2.61, 7, .4, .5, { x: 1 }); wins(b, hz - 1.9, hz + 1.9, G + 1.7, hx + 2.61, 7, .4, .5, { x: 1 });
  for (let i = 0; i < 3; i++) { b.cyl(.2, .3, hx - 1.6 + i * 1.6, G + 3.5, hz - 1.2, STEEL, { seg: 8 }); b.cyl(.26, .06, hx - 1.6 + i * 1.6, G + 3.68, hz - 1.2, STEEL, { seg: 8 }); }
  const bx = hx + .2, bz = hz + 3.1;
  const sec = (y0, y1) => [-.8, .8].map(at => ({ at, pts: [[.97, y1], [y0 ? .97 : 1.0, y0 || .5], [y0 ? .97 : .6, y0], [y0 ? -.97 : -.6, y0], [y0 ? -.97 : -1.0, y0 || .5], [-.97, y1]] }));
  b.loft(sec(0, .8), bx, G + .36, bz, PRIMER, { crease: .5 }); b.loft(sec(.8, 1.7), bx, G + .36, bz, p(0x2f9a5c, .6, .2), { crease: .5 });
  b.box(1.86, .05, 1.56, bx, G + 2.06, bz, GREYH, { bevel: 0 }); b.box(1.7, 1.3, .03, bx, G + 1.2, bz + .81, p(0x5a2c24, .85), { bevel: 0 });
  for (const y of [.75, 1.3]) b.box(1.8, .03, .03, bx, G + .36 + y, bz + .83, STEEL, { bevel: 0 });
  b.box(1.5, .14, 2.1, bx, G + .28, bz, YEL, { bevel: .02 }); for (const s of [-1, 1]) for (let i = 0; i < 5; i++) b.cyl(.1, .16, bx + s * .6, G + .1, bz - .84 + i * .42, RUBBER, { seg: 7, rz: HP });
  b.box(.34, .3, .3, bx + .5, G + .2, bz - 1.2, YEL, { bevel: .03 });
  /* scaffold against the block */
  for (const z of [bz - .7, bz + .7]) for (const y of [.9, 1.6]) { b.box(.3, .03, 1.5, bx + 1.18, G + y, bz, TIMBER, { bevel: 0 }); b.cyl(.015, 2.0, bx + 1.32, G + 1.0, z, STEEL, { seg: 4 }); b.cyl(.015, 2.0, bx + 1.04, G + 1.0, z, STEEL, { seg: 4 }); }
  /* offices */
  const ax = 3.2, az = -3.5;
  b.box(3.0, 2.3, 1.9, ax, G + 1.15, az, TILE, { bevel: .03 }); b.box(3.1, .12, 2.0, ax, G + 2.35, az, p(0xb9b7ae, .8), { bevel: .02 });
  for (const y of [.55, 1.2, 1.85]) { b.box(2.7, .32, .04, ax, G + y, az + .96, DKB, { bevel: 0 }); b.box(.04, .32, 1.5, ax - 1.51, G + y, az, DKB, { bevel: 0 }); }
  b.box(.8, .5, .05, ax, G + .3, az + .97, p(0x2a2e32, .4, .4), { bevel: 0 }); b.box(1.2, .07, .5, ax, G + .62, az + 1.2, 't', { bevel: 0 });
  for (let i = 0; i < 4; i++) b.box(.34, .34, .04, ax - .9 + i * .6, G + 2.62, az + .9, 't', { bevel: 0 });
  b.box(.7, .4, .5, ax + .9, G + 2.6, az - .4, STEEL, { bevel: .02 }); b.cyl(.3, .1, ax - .9, G + 2.5, az - .3, WHITE, { seg: 10, rx: .5 });
  /* plate and pipe stockyard under a small gantry */
  const px = 3.3, pz = -.4;
  for (let i = 0; i < 5; i++) b.box(1.3, .04, .8, px - .5 + (i % 2) * .08, G + .05 + i * .05, pz - .5, i % 2 ? RUST : p(0x5a5d60, .6, .5), { bevel: 0 });
  for (let i = 0; i < 4; i++) b.box(1.2, .04, .7, px - .4 + (i % 2) * .1, G + .05 + i * .05, pz + .6, i % 2 ? p(0x5a5d60, .6, .5) : RUST, { bevel: 0 });
  for (let i = 0; i < 5; i++) for (let j = 0; j < 2 - (i > 3); j++) b.cyl(.09, 1.7, px + .75 + i * .19 + j * .09, G + .1 + j * .17, pz, p(0x6a6e72, .5, .6), { seg: 7, rx: HP });
  for (const s of [-1, 1]) { for (const k of [-1, 1]) b.box(.07, 1.3, .07, px + k * 1.5, G + .65, pz + s * 1.3, YEL, { bevel: 0 }); b.box(3.1, .1, .1, px, G + 1.3, pz + s * 1.3, YEL, { bevel: 0 }); }
  b.box(.14, .16, 2.7, px - .2, G + 1.42, pz, YEL, { bevel: 0 }); b.cyl(.01, .7, px - .2, G + 1.0, pz + .3, IRON, { seg: 4 });
  /* fitting-out crane on the east quay, propeller and stores on the apron */
  jibCrane(b, 3.5, 12.6, { y: G + .08, gauge: .8, h: 3.3, col: GRED, house: WHITE, roof: GRED, jib: 4.6, ang: .95, yaw: -.1, s: .8 });
  const qx = .9, qz = 3.4;
  b.box(.5, .1, .5, qx, G + .05, qz, TIMBER2, { bevel: 0 }); b.cyl(.09, .3, qx, G + .25, qz, p(0xb08a3a, .35, .8), { seg: 8 });
  for (let i = 0; i < 5; i++) { const a = i * Math.PI * 2 / 5; b.sph(.26, qx + Math.cos(a) * .3, G + .34, qz + Math.sin(a) * .3, p(0xb08a3a, .35, .8), { sy: .1, sz: .62, seg: 8, ry: -a, rx: .35 }); }
  for (let i = 0; i < 6; i++) b.cyl(.06, .42, -.6 + (i % 3) * .14, G + .21, 3.9 + (i > 2) * .14, i % 2 ? p(0x3c6ea8, .5, .4) : p(0x9a9da0, .5, .4), { seg: 6 });
  cont(b, -4.3, G, 3.6, p(0x2f6a8a, .7, .2)); cont(b, -3.7, G, 3.6, GRED); cont(b, -4.0, G + .58, 3.6, p(0x3f7a52, .7, .2));
  truck(b, 1.4, 1.2, p(0x2f5f9f, .7), { len: 1.7, bed: p(0x8a8d90, .7) });
  flood(b, 4.6, 4.3, 4.6, G, -.7); flood(b, -4.6, 4.3, 4.6, G, .7); flood(b, .9, -4.6, 4.6, G, 0); flag(b, 1.3, -2.6, 3.4);
  person(b, .2, 2.6, G, p(0x3c5f9a, .9), SKIN_HAT.yel); person(b, 1.6, 3.6, G, p(0x3c5f9a, .9), SKIN_HAT.yel); person(b, -3.9, 2.4, G, p(0xd8742a, .9), SKIN_HAT.wht); person(b, 3.3, 7.2, G + .06, p(0x3c5f9a, .9), SKIN_HAT.red);
}

/* -------------------------------------------------------------- ashfall */
/* Smugglers' Dock: a dhow wharf. Timber jetties, a dhow propped on the foreshore, tin shacks and piled cargo. */
function ashfall(b) {
  const SAND = p(0x94815f, .96, 0, 'adobe'), MUD = p(0xa58f6c, .95, 0, 'adobe'), ROCK = p(0x7c7466, .95, 0, 'concrete'), TIN = p(0x8d8f8a, .6, .5, 'corrugated'), TINB = p(0x4f7f96, .7, .3, 'corrugated');
  const TARPB = p(0x2f62a8, .85, 0, 'fabric'), TARPG = p(0x55603a, .9, 0, 'fabric'), CLOTH = p(0xc9b48a, .9, 0, 'fabric'), TEAL = p(0x2f8a8c, .7), SACK = p(0xb8a680, .95, 0, 'sandbag');
  const DR = [p(0x2f5fa0, .7, .3), p(0xa8402c, .7, .3), p(0x3a6a3e, .7, .3), p(0x8a8d8c, .6, .5)];
  let sd = 7; const rnd = () => (sd = (sd * 16807) % 2147483647) / 2147483647;
  b.box(9.8, 2.2, 9.8, 0, -1.0, 0, SAND, { bevel: .05 });
  /* rubble shore instead of a quay wall */
  for (let i = 0; i < 26; i++) { const x = -4.8 + i * .38 + rnd() * .2, r = .22 + rnd() * .22; b.sph(r, x, -.05 - rnd() * .25, 4.85 + rnd() * .5, ROCK, { sy: .6 + rnd() * .3, sx: 1 + rnd() * .5, seg: 5, half: 1, ry: rnd() * 3 }); }
  for (let i = 0; i < 12; i++) b.sph(.25 + rnd() * .2, -4.6 + rnd() * 9.2, -.5, 5.5 + rnd() * .5, ROCK, { sy: .6, seg: 5, ry: rnd() * 3 });
  /* plank jetty on crooked piles */
  const jetty = (x, z0, len, w) => {
    const n = Math.round(len / .34);
    for (let i = 0; i < n; i++) { if (rnd() < .07) continue; b.box(w + rnd() * .16, .05, .3, x + (rnd() - .5) * .08, G + .02 + rnd() * .03, z0 + .17 + i * (len - .34) / (n - 1), rnd() < .3 ? TIMBER2 : TIMBER, { bevel: 0, ry: (rnd() - .5) * .08 }); }
    for (const s of [-1, 1]) { beam(b, [x + s * w * .4, G - .06, z0], [x + s * w * .4, G - .06, z0 + len], .1, .1, TIMBER2); }
    for (let i = 0; i <= Math.round(len / 1.5); i++) for (const s of [-1, 1]) {
      const z = z0 + .2 + i * (len - .4) / Math.round(len / 1.5), tall = rnd() < .5 ? .5 + rnd() * .5 : 0;
      b.cyl(.08, 2.2 + tall, x + s * (w / 2 + .02), -.95 + tall / 2, z, TIMBER2, { seg: 6, rz: (rnd() - .5) * .14, rx: (rnd() - .5) * .1 });
      if (rnd() < .5) tyre(b, x + s * (w / 2 + .14), -.12, z, { ry: HP });
    }
  };
  jetty(-3.15, 4.6, 10.5, 1.3); jetty(3.35, 4.6, 5.2, 1.1);
  b.torus(.16, .04, -3.4, G + .1, 9.2, ROPE, { rx: HP, seg: 10 }); b.torus(.13, .04, -3.4, G + .16, 9.2, ROPE, { rx: HP, seg: 10 });
  for (const [x, z, c] of [[-2.9, 7.2, TIMBER], [-3.3, 7.7, TIMBER2], [-2.95, 12.8, TIMBER], [-3.35, 13.6, p(0x6a7a4a, .9)]]) b.box(.4, .34, .5, x, G + .23, z, c, { bevel: .015, ry: rnd() });
  for (let i = 0; i < 3; i++) drum(b, -2.85 + (i % 2) * .05, 10.6 + i * .3, DR[i], G + .05);
  b.cyl(.03, 1.9, -3.72, G + .9, 14.7, TIMBER2, { seg: 5 }); b.box(.14, .18, .14, -3.72, G + 1.9, 14.7, LAMP, { bevel: .02 });
  for (let i = 0; i < 4; i++) b.cyl(.14, .2, -2.9 + rnd() * .1, G + .16, 5.4 + i * .36, p(0xa08a5c, .95, 0, 'wood'), { seg: 8, rt: 1.25 });
  /* skiff tied up outside the short jetty */
  craft(b, 4.25, -.5, 7.4, 2.3, .62, .56, WHITE, { deck: p(0x8a9aa0, .8), stripe: TEAL }); b.box(.2, .3, .16, 4.25, .12, 6.3, p(0x2a2c2e, .6, .4), { bevel: .03 });
  beam(b, [3.9, G + .3, 8.2], [4.2, -.1, 8.3], .02, .02, ROPE);
  /* dhow hauled out on the foreshore for repair */
  const DH = p(0x4a3828, .92, 0, 'wood'), DH2 = p(0x8a6c46, .9, 0, 'wood'), BAND = p(0x9fc0d2, .8);
  const dhow = (x, y, z, L, B, D, tarp) => {
    craft(b, x, y, z, L, B, D, DH, { st: [[-.5, .72, 1.45], [-.34, .98, 1.2], [.05, 1, 1], [.32, .72, 1.1], [.5, .04, 1.5]], deck: DH2, stripe: BAND });
    const dk = y + D, ds = y + D * 1.24, wz = z - L * .375;
    b.box(B * .72, .5, L * .18, x, ds + .24, wz, DH2, { bevel: .03 }); b.box(B * .8, .05, L * .2, x, ds + .51, wz, TIMBER2, { bevel: 0 }); wins(b, x - B * .2, x + B * .2, ds + .27, wz + L * .09 + .01, 3, .16, .18);
    for (const s of [-1, 1]) { for (let i = 0; i < 4; i++) b.cyl(.015, .22, x + s * B * .38, ds + .64, wz - L * .09 + i * L * .06, WHITE, { seg: 4 }); b.box(.02, .02, L * .2, x + s * B * .38, ds + .75, wz, WHITE, { bevel: 0 }); }
    for (const s of [-1, 1]) for (const k of [-.2, .14]) b.cyl(.02, .86, x + s * B * .36, dk + .43, z + L * k, TIMBER2, { seg: 4 });
    b.box(B * .86, .03, L * .38, x, dk + .88, z - L * .03, tarp, { bevel: 0, rz: .05 });
    for (let i = 0; i < 6; i++) b.box(.36, .26 + (i % 2) * .1, .42, x - B * .16 + (i % 2) * B * .32, dk + .13 + (i % 2) * .05, z - L * .14 + Math.floor(i / 2) * .46, [p(0xb89a6a, .9), TIMBER, p(0x6a7a8a, .8)][i % 3], { bevel: .015 });
    b.cyl(.04, 2.4, x, dk + 1.2, z + L * .22, TIMBER2, { seg: 5, rx: .08 }); b.box(.02, .16, .28, x, dk + 2.3, z + L * .22 + .3, 't', { bevel: 0 });
    beam(b, [x, y + D * 1.44, z + L * .47], [x, y + D * 1.44 + .7, z + L * .47 + .7], .09, .12, DH);
    for (const s of [-1, 1]) for (const k of [-.22, -.02, .16]) tyre(b, x + s * (B * .5 + .03), y + D * .78, z + L * k, { ry: HP });
  };
  const dx = .95, dz = 2.2;
  dhow(dx, G + .5, dz, 5.6, 1.5, .95, TARPB);
  dhow(-4.72, -.62, 9.6, 5.4, 1.45, 1.2, TARPG);
  beam(b, [-3.82, G + .3, 7.6], [-4.3, .7, 7.9], .02, .02, ROPE); beam(b, [-3.82, G + .3, 11.6], [-4.3, .7, 11.4], .02, .02, ROPE);
  for (const z of [-1.9, -.7, .5, 1.6]) for (const s of [-1, 1]) beam(b, [dx + s * 1.35, G, dz + z], [dx + s * .7, G + .95, dz + z], .08, .08, TIMBER2);
  for (const z of [-2.0, -.8, .4, 1.6, 2.4]) b.cyl(.1, 1.5, dx, G + .1, dz + z, TIMBER, { seg: 7, rz: HP });
  for (const [z, y] of [[-1.2, .55], [.3, .4], [1.2, .7]]) b.box(.02, .22, .6, dx + .74, G + .5 + y, dz + z, DH2, { bevel: 0, ry: -.03 });
  beam(b, [dx - 1.5, G, dz - .2], [dx - .8, G + 1.5, dz - .2], .03, .03, TIMBER); beam(b, [dx - 1.5, G, dz + .1], [dx - .8, G + 1.5, dz + .1], .03, .03, TIMBER);
  for (let i = 1; i < 5; i++) b.box(.03, .03, .3, dx - 1.5 + i * .14, G + i * .3, dz - .05, TIMBER, { bevel: 0 });
  /* shear-legs derrick at the water's edge */
  const lx = -.9, lz = 4.5, top = [lx, G + 3.3, lz + .9];
  for (const s of [-1, 1]) beam(b, [lx + s * .6, G, lz], top, .09, .09, TIMBER2);
  beam(b, top, [lx, G, lz - 2.6], .02, .02, ROPE); b.box(.3, .12, .3, lx, G + .06, lz - 2.6, ROCK, { bevel: 0 });
  b.cyl(.01, 1.9, top[0], top[1] - .95, top[2], IRON, { seg: 4 }); b.box(.12, .16, .08, top[0], top[1] - .25, top[2], IRON, { bevel: 0 }); b.box(.36, .3, .36, top[0], top[1] - 2.0, top[2], TIMBER, { bevel: .02 });
  b.cyl(.14, .4, lx + .2, G + .3, lz - .5, IRON, { seg: 8, rz: HP }); for (const s of [-1, 1]) b.box(.04, .5, .3, lx + .2 + s * .24, G + .25, lz - .5, TIMBER2, { bevel: 0 });
  /* trading shed: mud-brick back wall, patched tin roof, cloth awning on poles */
  const sx = -2.7, sz = -3.1;
  b.box(4.0, 1.5, .25, sx, G + .75, sz - 1.2, MUD, { bevel: .03 }); b.box(.25, 1.3, 2.3, sx - 1.9, G + .65, sz - .1, MUD, { bevel: .03 }); b.box(.2, 1.2, 1.4, sx + 1.9, G + .6, sz - .6, TIN, { bevel: 0 });
  b.box(4.3, .05, 2.8, sx, G + 1.52, sz, RUST, { rx: .12, bevel: 0 });
  for (const [x, z, w, d, c] of [[-1.2, .4, 1.1, 1.2, TINB], [.9, -.5, 1.3, 1.0, TIN], [1.5, .8, .9, .8, TARPB], [-.3, -.8, .8, .9, p(0xa8a08a, .7, .3, 'corrugated')]]) b.box(w, .03, d, sx + x, G + 1.57 - z * .12, sz + z, c, { rx: .12, ry: (rnd() - .5) * .2, bevel: 0 });
  for (const [x, z] of [[-1.3, .3], [.4, -.6], [1.4, .7]]) b.sph(.12, sx + x, G + 1.6 - z * .12, sz + z, ROCK, { seg: 5, sy: .6 });
  for (const x of [-1.8, -.6, .6, 1.8]) b.cyl(.04, 1.35, sx + x, G + .67, sz + 1.3, TIMBER2, { seg: 5 });
  for (let i = 0; i < 5; i++) b.box(.78, .03, 1.0, sx - 1.6 + i * .8, G + 1.22, sz + 1.85, i % 2 ? CLOTH : RED, { rx: .3, bevel: 0 });
  for (const x of [-1.9, 0, 1.9]) b.cyl(.03, 1.1, sx + x, G + .55, sz + 2.3, TIMBER2, { seg: 4 });
  for (let i = 0; i < 4; i++) for (let j = 0; j < 3 - (i % 2); j++) b.box(.5, .17, .32, sx - 1.2 + i * .1 + (j % 2) * .06, G + .09 + j * .16, sz - .5 + i * .34, SACK, { bevel: .05 });
  for (const [x, z, s, c] of [[.3, -.4, .5, TIMBER], [.9, -.3, .42, TIMBER2], [.5, -.35, .4, TIMBER]]) b.box(s, s, s, sx + x, G + s / 2 + (c === TIMBER && s === .4 ? .5 : 0), sz + z, c, { bevel: .015 });
  b.box(1.3, .05, .6, sx - .3, G + .5, sz + .9, TIMBER, { bevel: 0 }); for (const x of [-.85, .25]) b.box(.06, .5, .5, sx + x, G + .25, sz + .9, TIMBER2, { bevel: 0 });
  for (let i = 0; i < 4; i++) b.sph(.1, sx - .7 + i * .26, G + .6, sz + .9, [p(0xc8a030, .8), p(0xa8402c, .8), p(0x5a8a3a, .8), p(0xd8c8a0, .8)][i], { seg: 6, sy: .8 });
  /* container office with a dish, and the fuel dump under a net */
  cont(b, 1.3, G, -3.9, p(0x8a3f2c, .9, .2, 'corrugated'), HP, 2.0); b.box(.4, .26, .03, 1.0, G + .36, -3.62, 'g', { bevel: 0 }); b.box(.3, .46, .03, 1.75, G + .25, -3.62, TIMBER2, { bevel: 0 });
  b.cyl(.28, .06, 1.8, G + .78, -4.0, WHITE, { seg: 10, rx: -.7, rt: .4 }); b.cyl(.02, .2, 1.8, G + .66, -4.0, STEEL, { seg: 4 });
  for (let i = 0; i < 4; i++) tyre(b, .2, G + .06 + i * .11, -3.3, { rx: HP });
  const fx = 3.7, fz = -2.6;
  for (let i = 0; i < 11; i++) drum(b, fx - .5 + (i % 4) * .3, fz - .4 + Math.floor(i / 4) * .3, DR[(i * 3 + 1) % 4]); drum(b, fx + .2, fz + .7, DR[1], G, 1); drum(b, fx - .3, fz + .75, DR[0], G, 1);
  for (const sx2 of [-1, 1]) for (const k of [-1, 1]) b.cyl(.035, 1.5 + (k > 0 ? .25 : 0), fx + sx2 * .95, G + .75 + (k > 0 ? .12 : 0), fz + k * .9, TIMBER2, { seg: 4 });
  b.box(2.1, .03, 2.0, fx, G + 1.58, fz, TARPG, { rx: -.13, bevel: 0 }); b.box(1.0, .03, .9, fx - .2, G + 1.61, fz + .2, p(0x7a6a44, .9, 0, 'fabric'), { rx: -.13, ry: .4, bevel: 0 });
  for (let i = 0; i < 5; i++) b.box(.16, .24, .1, fx - .9 + i * .2, G + .12, fz + 1.2, i % 2 ? p(0x5a6a3a, .7) : RED, { bevel: .02 });
  /* watchtower on stilts */
  const wx = -4.2, wz = 3.2;
  for (const s of [-1, 1]) for (const k of [-1, 1]) beam(b, [wx + s * .6, G, wz + k * .6], [wx + s * .45, G + 2.5, wz + k * .45], .08, .08, TIMBER2);
  for (const s of [-1, 1]) { beam(b, [wx + s * .58, G + .3, wz - .58], [wx + s * .48, G + 2.1, wz + .48], .04, .04, TIMBER); beam(b, [wx - .58, G + .3, wz + s * .58], [wx + .48, G + 2.1, wz + s * .48], .04, .04, TIMBER); }
  b.box(1.15, .08, 1.15, wx, G + 2.5, wz, TIMBER, { bevel: 0 });
  for (const [x, z, w, d] of [[0, .5, 1.1, .2], [0, -.5, 1.1, .2], [.5, 0, .2, .9], [-.5, 0, .2, .9]]) for (let j = 0; j < 2; j++) b.box(w, .17, d, wx + x, G + 2.63 + j * .16, wz + z, SACK, { bevel: .05 });
  for (const s of [-1, 1]) for (const k of [-1, 1]) b.cyl(.025, .95, wx + s * .5, G + 3.0, wz + k * .5, TIMBER2, { seg: 4 });
  b.box(1.4, .04, 1.4, wx, G + 3.5, wz, TINB, { rx: .1, bevel: 0 }); b.cyl(.02, 1.0, wx - .5, G + 4.0, wz - .5, TIMBER2, { seg: 4 }); b.box(.55, .32, .02, wx - .22, G + 4.3, wz - .5, 't', { bevel: 0 });
  beam(b, [wx + .75, G, wz - .2], [wx + .58, G + 2.5, wz - .2], .03, .03, TIMBER); beam(b, [wx + .75, G, wz + .1], [wx + .58, G + 2.5, wz + .1], .03, .03, TIMBER);
  for (let i = 1; i < 8; i++) b.box(.03, .03, .3, wx + .75 - i * .021, G + i * .31, wz - .05, TIMBER, { bevel: 0 });
  /* nets drying, pickup with cargo, loose stores */
  for (const x of [-1.2, .6]) b.cyl(.03, 1.2, x, G + .6, -.6, TIMBER2, { seg: 4 }); beam(b, [-1.2, G + 1.18, -.6], [.6, G + 1.18, -.6], .03, .03, TIMBER2);
  b.box(1.7, .6, .03, -.3, G + .86, -.6, p(0x3f7f86, .95, 0, 'fabric'), { rx: .12, bevel: 0 }); b.box(1.2, .03, .5, -.2, G + .03, -.2, p(0x3f7f86, .95, 0, 'fabric'), { ry: .3, bevel: 0 });
  truck(b, 3.5, .1, WHITE, { len: 1.45, bed: p(0xd6d2c6, .8) }); b.box(.44, .3, .5, 3.5, G + .62, -.25, TARPB, { bevel: .04 });
  for (let i = 0; i < 5; i++) b.sph(.07, -1.9 + i * .16, G + .06, 1.6 + (i % 2) * .12, [p(0xd86a2a, .7), p(0xe8e4d6, .7)][i % 2], { seg: 6 });
  for (const [x, z] of [[-2.2, 2.6], [-1.8, 2.9], [-2.4, 3.1]]) b.box(.46, .3, .34, x, G + .15, z, TIMBER, { bevel: .015, ry: rnd() });
  b.box(.9, .26, .6, -2.1, G + .44, 2.85, TARPG, { bevel: .05, ry: .2 });
  person(b, -1.4, 3.6, G, p(0x8a7a5a, .9), p(0xd8d2c0, .9)); person(b, 2.4, -.9, G, p(0x5a6a7a, .9), p(0x8a2a22, .9)); person(b, -3.1, 8.6, G + .05, p(0xc8c0a8, .9), p(0x3a3a3a, .9)); person(b, -2.2, -1.4, G, p(0x6a5a4a, .9), p(0xd8d2c0, .9));
}

/* ------------------------------------------------------------------- uk */
/* HM Naval Base: a Georgian dockyard. Brick storehouse with a clock cupola, signal tower, boathouse and a hammerhead crane on the stone jetty. */
function uk(b) {
  const BRICK = p(0x8a4a38, .9, 0, 'brick'), STONE = p(0xc9c2ac, .85, 0, 'concrete'), SETT = p(0x7f8280, .95, 0, 'concrete'), SLATE = p(0x4a5158, .7, .1, 'tile'), COPPER = p(0x5f9a86, .6, .3);
  const GRN = p(0x33503f, .7, .2, 'corrugated'), CGREY = p(0x7c848a, .55, .4, 'steel'), GOLD = p(0xc9a23a, .35, .8);
  ground(b, SETT, { wall: p(0x4a4238, .95, 0, 'wood'), cope: STONE, fend: false });
  for (let i = 0; i < 20; i++) b.box(.2, 1.6, .1, -4.75 + i * .5, -.7, 5.08, i % 5 === 2 ? BLK : TIMBER2, { bevel: 0 });
  for (const x of [-3.2, 2.2]) b.box(1.3, 1.1, .12, x, -.45, 5.14, BLK, { bevel: 0 });
  for (let i = 0; i < 7; i++) bollard(b, -4.5 + i * 1.5, 4.72, G + .08, BLK);
  for (let i = 0; i < 12; i++) { const x = -1.9 + i * .34; if (Math.abs(x) < 1.9) { b.cyl(.025, .3, x, G + .2, 4.4, WHITE, { seg: 4 }); } }
  b.box(3.8, .02, .02, 0, G + .3, 4.4, BLK, { bevel: 0 });
  for (let i = 0; i < 4; i++) b.box(1.6, .1, .22, 0, G - .12 - i * .16, 5.12 + i * .2, STONE, { bevel: 0 });
  /* storehouse */
  const sx = -1.7, sz = -3.2, W = 6.2, D = 2.5, Hh = 2.7;
  b.box(W, Hh, D, sx, G + Hh / 2, sz, BRICK, { bevel: .03 }); b.box(W + .08, .3, D + .08, sx, G + .15, sz, STONE, { bevel: .02 });
  b.box(W + .06, .07, D + .06, sx, G + 1.02, sz, STONE, { bevel: 0 }); b.box(W + .06, .07, D + .06, sx, G + 1.86, sz, STONE, { bevel: 0 }); b.box(W + .16, .14, D + .16, sx, G + Hh, sz, STONE, { bevel: .02 });
  for (const [y, hh] of [[.66, .44], [1.46, .5], [2.28, .4]]) {
    wins(b, sx - W / 2 + .42, sx + W / 2 - .42, G + y, sz + D / 2 + .01, 11, .22, hh, { col: WHITE }); wins(b, sx - W / 2 + .42, sx + W / 2 - .42, G + y, sz + D / 2 + .025, 11, .16, hh - .08);
    wins(b, sx - W / 2 + .42, sx + W / 2 - .42, G + y, sz - D / 2 - .025, 11, .16, hh - .08);
    for (const s of [-1, 1]) wins(b, sz - .8, sz + .8, G + y, sx + s * (W / 2 + .025), 4, .16, hh - .08, { x: 1 });
  }
  for (const s of [-1, 1]) for (let j = 0; j < 9; j++) b.box(.14 + (j % 2) * .08, .24, .05, sx + s * (W / 2 - .09 - (j % 2) * .03), G + .44 + j * .26, sz + D / 2 + .01, STONE, { bevel: 0 });
  b.box(1.5, Hh + .1, .16, sx, G + Hh / 2 + .05, sz + D / 2 + .05, BRICK, { bevel: .02 });
  b.loft([{ at: -.1, pts: [[-.9, 0], [.9, 0], [0, .55]] }, { at: .1, pts: [[-.9, 0], [.9, 0], [0, .55]] }], sx, G + Hh + .07, sz + D / 2 + .05, STONE, {});
  b.cyl(.16, .04, sx, G + Hh + .25, sz + D / 2 + .16, WHITE, { seg: 12, rx: HP });
  b.box(.6, 1.0, .06, sx, G + .5, sz + D / 2 + .14, p(0x24362c, .6, .2), { bevel: 0 }); b.cyl(.3, .06, sx, G + 1.0, sz + D / 2 + .14, STONE, { seg: 12, rx: HP });
  for (const k of [-.5, .5]) wins(b, sx + k - .001, sx + k, G + 1.46, sz + D / 2 + .14, 1, .16, .42);
  hip(b, sx, G + Hh + .07, sz, W, D, 1.0, SLATE, .16);
  for (const k of [-2.2, 2.2]) { b.box(.32, .7, .32, sx + k, G + Hh + .75, sz, BRICK, { bevel: .02 }); for (const s of [-1, 1]) b.cyl(.05, .16, sx + k + s * .08, G + Hh + 1.18, sz, p(0xb0563c, .8), { seg: 6 }); }
  /* clock cupola */
  const cy = G + Hh + .95;
  b.box(.9, .5, .9, sx, cy + .1, sz, WHITE, { bevel: .03 }); b.box(1.04, .08, 1.04, sx, cy + .38, sz, WHITE, { bevel: .02 });
  b.cyl(.44, .7, sx, cy + .76, sz, WHITE, { seg: 8 }); for (let i = 0; i < 4; i++) { const a = i * HP; b.cyl(.19, .03, sx + Math.sin(a) * .42, cy + .78, sz + Math.cos(a) * .42, p(0x20242a, .5), { seg: 12, rx: HP, ry: a }); b.box(.02, .16, .012, sx + Math.sin(a) * .44, cy + .84, sz + Math.cos(a) * .44, GOLD, { ry: a, bevel: 0 }); }
  b.cyl(.5, .08, sx, cy + 1.14, sz, WHITE, { seg: 8 }); b.sph(.44, sx, cy + 1.18, sz, COPPER, { half: 1, seg: 12, sy: 1.1 }); b.cyl(.02, .6, sx, cy + 1.9, sz, GOLD, { seg: 4 }); b.sph(.07, sx, cy + 1.7, sz, GOLD, { seg: 8 });
  b.box(.3, .03, .012, sx + .1, cy + 2.1, sz, GOLD, { bevel: 0 });
  /* signal tower over the dockyard gate */
  const tx = 3.5, tz = -3.2;
  b.box(1.7, 4.2, 1.7, tx, G + 2.1, tz, BRICK, { bevel: .04 }); b.box(.8, 1.15, 1.9, tx, G + .57, tz, DARK, { bevel: 0 }); b.cyl(.4, 1.9, tx, G + 1.14, tz, DARK, { seg: 12, rx: HP });
  for (const s of [-1, 1]) b.box(.26, 1.7, .14, tx + s * .62, G + .85, tz + .88, STONE, { bevel: .02 }); b.box(1.6, .16, .16, tx, G + 1.72, tz + .88, STONE, { bevel: .02 });
  b.loft([{ at: -.07, pts: [[-.85, 0], [.85, 0], [0, .42]] }, { at: .07, pts: [[-.85, 0], [.85, 0], [0, .42]] }], tx, G + 1.8, tz + .88, STONE, {});
  for (const s of [-1, 1]) for (const k of [-1, 1]) for (let j = 0; j < 7; j++) b.box(.2 + (j % 2) * .08, .24, .2 + (j % 2) * .08, tx + s * .78, G + 2.2 + j * .28, tz + k * .78, STONE, { bevel: 0 });
  for (const y of [1.9, 4.2]) b.box(1.82, .1, 1.82, tx, G + y, tz, STONE, { bevel: .02 });
  for (const y of [2.5, 3.4]) { wins(b, tx - .4, tx + .4, G + y, tz + .86, 2, .22, .46); wins(b, tz - .4, tz + .4, G + y, tx - .86, 2, .22, .46, { x: 1 }); }
  for (const s of [-1, 1]) for (const k of [-1, 1]) b.box(.16, .3, .16, tx + s * .82, G + 4.4, tz + k * .82, STONE, { bevel: .02 });
  b.cyl(.72, .62, tx, G + 4.56, tz, STONE, { seg: 8 }); b.cyl(.735, .34, tx, G + 4.56, tz, 'g', { seg: 8 }); b.cyl(.76, .1, tx, G + 4.28, tz, WHITE, { seg: 8 }); b.cyl(.86, .1, tx, G + 4.9, tz, SLATE, { seg: 8 }); b.cyl(.5, .3, tx, G + 5.08, tz, SLATE, { seg: 8, rt: .3 });
  b.cyl(.05, 2.2, tx, G + 6.2, tz, WHITE, { seg: 6, rt: .6 }); b.box(1.3, .04, .04, tx, G + 6.5, tz, WHITE, { bevel: 0 }); beam(b, [tx, G + 6.1, tz], [tx + .9, G + 6.9, tz], .035, .035, WHITE);
  for (const s of [-1, 1]) beam(b, [tx + s * .62, G + 6.5, tz], [tx + s * .8, G + 5.0, tz], .012, .012, BLK);
  b.box(.44, .28, .02, tx + .68, G + 6.6, tz, 't', { bevel: 0 });
  scanner(b, tx, G + 7.3, tz, .9);
  /* boathouse with a pinnace on its slip */
  const bx = 3.3, bz = 1.3;
  gable(b, bx, bz, 3.0, 3.4, G, 1.6, .9, GRN, SLATE, { ridgeCap: WHITE });
  b.box(2.0, 1.35, .05, bx, G + .68, bz + 1.71, DARK, { bevel: 0 }); for (const s of [-1, 1]) b.box(.12, 1.6, .08, bx + s * 1.06, G + .8, bz + 1.72, WHITE, { bevel: 0 }); b.box(2.24, .12, .08, bx, G + 1.42, bz + 1.72, WHITE, { bevel: 0 });
  b.loft([{ at: -.02, pts: [[-1.5, 0], [1.5, 0], [0, .9]] }, { at: .02, pts: [[-1.5, 0], [1.5, 0], [0, .9]] }], bx, G + 1.6, bz + 1.72, WHITE, { open: false });
  b.loft([{ at: -.03, pts: [[-1.3, .06], [1.3, .06], [0, .78]] }, { at: .03, pts: [[-1.3, .06], [1.3, .06], [0, .78]] }], bx, G + 1.6, bz + 1.73, GRN, {});
  b.cyl(.2, .03, bx, G + 1.95, bz + 1.77, 'g', { seg: 10, rx: HP });
  wins(b, bz - 1.2, bz + 1.2, G + .9, bx - 1.51, 4, .3, .5, { x: 1, col: WHITE }); wins(b, bz - 1.2, bz + 1.2, G + .9, bx - 1.525, 4, .22, .42, { x: 1 });
  b.box(1.5, .1, 2.6, bx, G - .02, bz + 3.0, STONE, { rx: .13, bevel: 0 }); for (const s of [-1, 1]) beam(b, [bx + s * .35, G + .12, bz + 1.8], [bx + s * .35, -.2, bz + 4.2], .05, .05, BLK);
  craft(b, bx, G + .12, bz + 2.6, 2.2, .66, .34, p(0x1f2f4a, .6), { deck: TIMBER, stripe: WHITE, rot: { rx: .13 } }); b.box(.36, .2, .5, bx, G + .5, bz + 2.5, TIMBER, { bevel: .03, rx: .13 });
  /* stone jetty and its hammerhead crane */
  pier(b, -3.5, 5, 10.5, 1.8, { solid: STONE, deck: SETT, iron: BLK });
  const hx = -3.5, hz = 10.8, TH = 5.2;
  for (const s of [-1, 1]) for (const k of [-1, 1]) b.box(.4, .3, .4, hx + s * .6, G + .2, hz + k * .6, CONC2, { bevel: .03 });
  tower(b, hx, G + .3, hz, 1.2, .8, TH, CGREY, 6, .09);
  b.cyl(.6, .16, hx, G + .3 + TH + .08, hz, BLK, { seg: 12 });
  const jy = G + .3 + TH + .4;
  truss(b, [hx, jy, hz + .2], [hx, jy, hz - 5.4], .6, .5, CGREY, 9, .06); truss(b, [hx, jy, hz - .2], [hx, jy, hz + 2.6], .6, .5, CGREY, 4, .06);
  b.box(.9, .8, 1.3, hx, jy + .3, hz + 2.0, CGREY, { bevel: .04 }); b.box(.96, .06, 1.36, hx, jy + .72, hz + 2.0, SLATE, { bevel: 0 }); wins(b, hz + 1.6, hz + 2.4, jy + .36, hx + .46, 3, .2, .22, { x: 1 });
  b.box(.8, .5, .5, hx, jy - .1, hz + 2.9, BLK, { bevel: .03 });
  tower(b, hx, jy + .25, hz, .5, .1, 1.3, CGREY, 2, .05); beam(b, [hx, jy + 1.55, hz], [hx, jy + .25, hz - 5.3], .03, .03, BLK); beam(b, [hx, jy + 1.55, hz], [hx, jy + .25, hz + 2.5], .03, .03, BLK);
  b.box(.5, .2, .5, hx, jy - .32, hz - 3.6, YEL, { bevel: .02 }); for (const k of [-.1, .1]) b.cyl(.012, 2.8, hx + k, jy - 1.8, hz - 3.6, BLK, { seg: 4 }); b.box(.3, .26, .16, hx, jy - 3.3, hz - 3.6, YEL, { bevel: .03 });
  for (let i = 0; i < 4; i++) b.box(.64, .54, .16, hx, jy, hz - 5.36 + i * .16, i % 2 ? BLK : YEL, { bevel: 0 });
  b.box(.1, .1, .1, hx, jy + 1.65, hz, RED, { bevel: 0, emis: .9 });
  for (let i = 0; i < 3; i++) lamp(b, -4.25, 6.2 + i * 1.6, 1.7, G + .05, .3, 0, BLK);
  /* pontoon berth for small craft */
  for (let i = 0; i < 3; i++) { b.box(1.1, .8, 2.3, 3.4, -.36, 6.6 + i * 2.4, p(0x5d6468, .8, .2), { bevel: .04 }); b.box(1.0, .03, 2.2, 3.4, .05, 6.6 + i * 2.4, TIMBER, { bevel: 0 }); }
  for (const z of [6.0, 9.0, 12.0]) { b.cyl(.09, 3.0, 4.05, .2, z, BLK, { seg: 7 }); b.cyl(.1, .12, 4.05, 1.7, z, YEL, { seg: 7 }); }
  beam(b, [3.4, G + .06, 4.9], [3.4, .08, 5.6], .5, .04, STEEL); for (const s of [-1, 1]) beam(b, [3.4 + s * .25, G + .36, 4.9], [3.4 + s * .25, .38, 5.6], .02, .02, STEEL);
  boat(b, 2.6, -.2, 8.6, 1.5); boat(b, 2.6, -.2, 11.0, 1.5);
  /* travelling dockside crane, quay furniture, stores */
  rails(b, -2.3, 3.9, 2.0, 3.9, G, .8);
  jibCrane(b, -1.6, 3.9, { gauge: .8, h: 1.7, col: CGREY, house: CGREY, jibCol: YEL, roof: SLATE, jib: 3.0, ang: .8, yaw: .5, s: .68 });
  for (const [x, z] of [[-4.5, -1.0], [-.2, -1.5], [1.6, .2], [-2.8, 2.0], [1.2, 4.4], [-4.4, 4.2]]) { b.cyl(.03, 1.5, x, G + .75, z, BLK, { seg: 5 }); b.box(.14, .2, .14, x, G + 1.6, z, LAMP, { bevel: .03 }); b.cyl(.1, .05, x, G + 1.73, z, BLK, { seg: 6, rt: .3 }); }
  b.box(1.0, .16, .6, -.1, G + .08, .6, STONE, { bevel: .02 }); b.box(.07, .9, .07, -.1, G + .62, .6, BLK, { bevel: 0, rz: .5 }); b.box(.4, .06, .06, .1, G + .95, .6, BLK, { bevel: 0 });
  b.torus(.2, .035, -.38, G + .32, .6, BLK, { seg: 8, rz: .5 }); b.torus(.07, .02, .14, G + 1.02, .6, BLK, { seg: 6 });
  b.cyl(.11, .5, -4.4, G + .25, 1.2, RED, { seg: 8 }); b.cyl(.13, .08, -4.4, G + .52, 1.2, RED, { seg: 8, rt: .5 });
  truck(b, 1.5, -1.3, p(0x2f4a3a, .7), { len: 1.3, tall: .3, bed: p(0x2f4a3a, .7) });
  for (let i = 0; i < 4; i++) b.box(.4, .34, .5, -3.6 + (i % 2) * .44, G + .17 + Math.floor(i / 2) * .35, 2.9, i % 3 ? CGREY : TIMBER, { bevel: .015 });
  for (let i = 0; i < 3; i++) b.cyl(.16, .5, -.6 + i * .36, G + .16, 2.4, TIMBER2, { seg: 8, rz: HP });
  flag(b, -4.5, 3.4, 3.4, G, 't');
  person(b, .5, 2.0, G, p(0x1f2a44, .9), SKIN_HAT.wht); person(b, -2.2, .5, G, p(0x1f2a44, .9), SKIN_HAT.wht); person(b, 3.4, 7.2, .06, p(0x1f2a44, .9), SKIN_HAT.blu); person(b, -3.2, 7.6, G + .05, p(0xd8a020, .9), SKIN_HAT.wht);
}

/* --------------------------------------------------------------- russia */
/* Naval Base: a northern fleet pier. Portal jib cranes on the quay, a floating dock with a boat on the blocks, stuccoed headquarters and a boiler-house chimney. */
function russia(b) {
  const SLAB = p(0x8b8a83, .95, 0, 'concrete'), STUC = p(0xdddbd2, .85, 0, 'plaster'), BLUF = p(0x2c6cb8, .6, .2), WHT = p(0xe6e2d4, .8, 0, 'plaster'), GRNR = p(0x4f6a58, .6, .3, 'corrugated'), BRK = p(0x8c4a3a, .9, 0, 'brick');
  const CRG = p(0x6f8478, .6, .3, 'steel'), OCH = p(0xc9a13a, .6, .2), DOCK = p(0x6c757b, .6, .3, 'steel'), DOCK2 = p(0x7a3028, .8, .1), GAR = p(0x6e4a38, .85, .3, 'corrugated'), SILV = p(0xb9bdc0, .4, .7), SUB = p(0x1d1f22, .55, .3);
  ground(b, SLAB, { wall: p(0x76746e, .95, 0, 'concrete') });
  for (let i = 0; i < 5; i++) for (let j = 0; j < 4; j++) if ((i + j) % 3 === 0) b.box(1.9, .012, 2.3, -3.9 + i * 1.95, G + .008, -3.6 + j * 2.4, p(0x7d7c76, .95, 0, 'concrete'), { bevel: 0 });
  for (let i = 0; i < 6; i++) bollard(b, -4.4 + i * 1.76, 4.74, G + .08);
  for (let i = 0; i < 7; i++) tyre(b, -4.0 + i * 1.35, -.15, 5.12, {});
  rails(b, -4.7, 3.9, 4.7, 3.9, G, 1.2);
  jibCrane(b, -2.9, 3.9, { gauge: 1.2, h: 2.7, col: CRG, house: OCH, roof: CRG, jib: 4.8, ang: .98, yaw: .35 });
  jibCrane(b, 1.5, 3.9, { gauge: 1.2, h: 2.7, col: CRG, house: OCH, roof: CRG, jib: 4.8, ang: .7, yaw: -.5 });
  /* floating dock: pontoon, wing walls, keel blocks, a boat docked */
  const fx = -3.6, fz = 10.4, FL = 9.0, FW = 2.9;
  b.box(FW, .7, FL, fx, -.3, fz, DOCK, { bevel: .04 }); b.box(FW + .02, .2, FL + .02, fx, -.5, fz, DOCK2, { bevel: 0 });
  for (const s of [-1, 1]) {
    const wx = fx + s * (FW / 2 - .24);
    b.box(.48, 1.7, FL, wx, .9, fz, DOCK, { bevel: .03 }); b.box(.62, .06, FL, wx, 1.77, fz, p(0x54595d, .8), { bevel: 0 });
    for (let i = 0; i < 8; i++) b.cyl(.012, .22, wx + s * .28, 1.9, fz - FL / 2 + .3 + i * (FL - .6) / 7, STEEL, { seg: 3 }); b.box(.02, .02, FL - .4, wx + s * .28, 2.0, fz, STEEL, { bevel: 0 });
    for (let i = 0; i < 5; i++) b.box(.02, .1, .2, wx - s * .245, .4 + i * .22, fz - FL / 2 + .4, WHITE, { bevel: 0 });
    b.box(.3, .3, .5, wx, 1.95, fz - 2.6 * s, WHITE, { bevel: .03 });
    beam(b, [wx, 1.8, fz + 1.5 * s], [wx, 2.7, fz + 1.5 * s], .1, .1, OCH); beam(b, [wx, 2.6, fz + 1.5 * s], [wx - s * 1.0, 3.3, fz + 1.5 * s], .07, .07, OCH); b.box(.3, .26, .3, wx, 2.35, fz + 1.5 * s, OCH, { bevel: .03 });
    for (const z of [-3.2, 0, 3.2]) bollard(b, wx, fz + z, 1.8);
  }
  for (let i = 0; i < 7; i++) b.box(.5, .26, .28, fx, .18, fz - 3.3 + i * 1.1, TIMBER2, { bevel: 0 });
  b.lathe([[.02, -3.6], [.3, -3.3], [.5, -2.2], [.52, 1.6], [.46, 2.8], [.25, 3.5], [.03, 3.75]], fx, .82, fz, SUB, { seg: 12 });
  b.box(.3, .62, 1.3, fx, 1.5, fz + .7, SUB, { bevel: .1 }); b.box(.05, .5, .05, fx, 2.0, fz + .9, STEEL, { bevel: 0 }); b.box(.04, .6, .5, fx, 1.3, fz - 3.3, SUB, { bevel: 0 }); b.box(1.0, .04, .34, fx, .82, fz - 3.2, SUB, { bevel: 0 });
  for (const z of [-1.8, 1.9]) for (const s of [-1, 1]) beam(b, [fx + s * .5, .9, fz + z], [fx + s * .96, 1.1, fz + z], .06, .06, TIMBER);
  beam(b, [fx + 1.3, 1.8, fz - FL / 2 + .5], [-2.4, G + .1, 5.0], .5, .05, STEEL); beam(b, [fx - .9, .2, fz - FL / 2], [-4.6, .1, 5.0], .02, .02, IRON); beam(b, [fx + .9, .2, fz - FL / 2], [-2.9, .1, 5.0], .02, .02, IRON);
  /* east pier */
  pier(b, 3.5, 5, 11.5, 1.6, { deck: SLAB, cap: p(0x6e4636, .9, .3), fend: false });
  for (let i = 0; i < 9; i++) for (const s of [-1, 1]) tyre(b, 3.5 + s * .86, -.12, 5.7 + i * 1.3, { ry: HP });
  for (let i = 0; i < 3; i++) { lamp(b, 4.15, 6.6 + i * 3.6, 2.0, G, -.3, 0); b.box(.3, .42, .3, 4.0, G + .21, 8.4 + i * 3.4, p(0x5a6a72, .7, .3), { bevel: .02 }); }
  b.box(.44, .9, .44, 3.05, G + .45, 5.5, WHITE, { bevel: .02 }); for (let i = 0; i < 4; i++) b.box(.45, .1, .45, 3.05, G + .14 + i * .22, 5.5, BLK, { bevel: 0, ry: 0 });
  b.loft([{ at: 0, pts: rect(.56, .56) }, { at: .22, pts: rect(.04, .04) }], 3.05, G + .9, 5.5, GRNR, { axis: 'y' });
  beam(b, [3.5, G + .45, 5.3], [4.3, G + .5, 5.3], .05, .05, RED);
  /* headquarters */
  const hx = -2.3, hz = -3.3, W = 4.6, D = 2.2, Hh = 2.9;
  b.box(W, Hh, D, hx, G + Hh / 2, hz, STUC, { bevel: .03 }); b.box(W + .06, .4, D + .06, hx, G + .2, hz, p(0x9a9486, .9, 0, 'concrete'), { bevel: .02 }); b.box(W + .2, .3, D + .2, hx, G + Hh + .05, hz, BLUF, { bevel: .03 }); b.box(W - .2, .08, D - .2, hx, G + Hh + .22, hz, p(0x55585a, .9, 0, 'tarmac'), { bevel: 0 }); b.box(W + .06, .06, D + .06, hx, G + 1.1, hz, WHT, { bevel: 0 });
  for (const y of [.62, 1.12, 1.6, 2.08, 2.56]) { wins(b, hx - 2.0, hx + 2.0, G + y, hz + D / 2 + .01, 10, .24, .34, { col: p(0xc4c8c8, .8) }); wins(b, hx - 2.0, hx + 2.0, G + y, hz + D / 2 + .025, 10, .16, .26); wins(b, hz - .7, hz + .7, G + y, hx + W / 2 + .02, 3, .16, .26, { x: 1 }); wins(b, hz - .7, hz + .7, G + y, hx - W / 2 - .02, 3, .16, .26, { x: 1 }); }
  b.box(2.0, .14, .9, hx, G + .07, hz + D / 2 + .45, p(0x9a9486, .9, 0, 'concrete'), { bevel: 0 }); b.box(2.3, .07, .34, hx, G + .035, hz + D / 2 + 1.0, p(0x9a9486, .9, 0, 'concrete'), { bevel: 0 });
  for (let i = 0; i < 4; i++) { b.cyl(.09, 1.9, hx - .78 + i * .52, G + 1.1, hz + D / 2 + .7, WHT, { seg: 8 }); b.box(.24, .06, .24, hx - .78 + i * .52, G + 2.06, hz + D / 2 + .7, WHT, { bevel: 0 }); }
  b.box(2.0, .2, .9, hx, G + 2.2, hz + D / 2 + .45, WHT, { bevel: .02 }); b.loft([{ at: -.4, pts: [[-1.0, 0], [1.0, 0], [0, .5]] }, { at: .44, pts: [[-1.0, 0], [1.0, 0], [0, .5]] }], hx, G + 2.3, hz + D / 2 + .45, WHT, {});
  b.cyl(.15, .03, hx, G + 2.47, hz + D / 2 + .9, 't', { seg: 5, rx: HP }); b.box(.5, .9, .05, hx, G + .6, hz + D / 2 + .03, p(0x4a3424, .7), { bevel: 0 });
  b.box(.8, .5, .7, hx + 1.2, G + Hh + .5, hz, STUC, { bevel: .02 }); b.box(.84, .22, .74, hx + 1.2, G + Hh + .68, hz, 'g', { bevel: 0 }); b.box(.94, .06, .84, hx + 1.2, G + Hh + .88, hz, GRNR, { bevel: 0 });
  b.cyl(.03, 1.0, hx + 1.2, G + Hh + 1.4, hz, STEEL, { seg: 5 }); scanner(b, hx + 1.2, G + Hh + 1.9, hz, .8);
  tower(b, hx - 1.5, G + Hh + .5, hz - .3, .3, .08, 1.9, STEEL, 4, .03); b.box(.08, .08, .08, hx - 1.5, G + Hh + 2.45, hz - .3, RED, { bevel: 0, emis: .9 });
  /* boiler house, banded chimney and lagged heating mains on trestles */
  const kx = 3.0, kz = -3.5;
  b.box(2.4, 1.6, 2.0, kx, G + .8, kz, BRK, { bevel: .03 }); b.box(2.6, .12, 2.2, kx, G + 1.64, kz, p(0x9a3a2c, .7, .2, 'corrugated'), { bevel: 0 });
  wins(b, kx - .8, kx + .8, G + 1.1, kz + 1.01, 4, .28, .5, { col: p(0x8fa0a4, .4, .3) }); b.box(.7, .9, .05, kx - .5, G + .45, kz + 1.02, GAR, { bevel: 0 });
  b.cyl(.27, 5.6, kx + .6, G + 2.8, kz - .4, BRK, { seg: 12, rt: .66 }); for (let i = 0; i < 3; i++) b.cyl(.2 - i * .008, .34, kx + .6, G + 4.15 + i * .56, kz - .4, i % 2 ? RED : WHITE, { seg: 12 });
  b.cyl(.2, .08, kx + .6, G + 5.62, kz - .4, IRON, { seg: 12 });
  b.sph(.5, kx - 1.0, G + .0, kz + 1.5, p(0x1c1c1e, .95), { half: 1, sy: .7, sx: 1.4, seg: 7 }); b.sph(.3, kx - .3, G, kz + 1.7, p(0x1c1c1e, .95), { half: 1, sy: .7, seg: 6 });
  const pipe = [[kx - 1.2, G + 1.0, kz + .4], [kx - 1.9, G + 1.0, kz + .4], [.4, G + 1.0, kz + .4], [.4, G + 1.0, kz + 1.6], [.4, G + 1.7, kz + 1.6], [1.0, G + 1.7, kz + 1.6], [1.0, G + 1.0, kz + 1.6], [1.0, G + 1.0, .0], [.2, G + 1.0, .0]];
  for (let i = 0; i < pipe.length - 1; i++) { const a = pipe[i], c = pipe[i + 1], L = Math.hypot(c[0] - a[0], c[1] - a[1], c[2] - a[2]); b.cyl(.075, L + .12, (a[0] + c[0]) / 2, (a[1] + c[1]) / 2, (a[2] + c[2]) / 2, SILV, { seg: 7, rz: Math.abs(c[0] - a[0]) > .01 ? HP : 0, rx: Math.abs(c[2] - a[2]) > .01 ? HP : 0 }); }
  for (const [x, z] of [[1.4, kz + .4], [.4, kz + 1.0], [1.0, -1.2], [1.0, -.1]]) { for (const s of [-1, 1]) b.box(.04, .94, .04, x + s * .1, G + .47, z, IRON, { bevel: 0 }); b.box(.3, .04, .1, x, G + .92, z, IRON, { bevel: 0 }); }
  /* garages, fuel tanks, lorry, the mine and anchor by the steps */
  b.box(1.5, .9, 3.1, 4.1, G + .45, -.3, p(0xcfcdc4, .85, 0, 'plaster'), { bevel: .02 }); b.box(1.56, .24, 3.16, 4.1, G + .84, -.3, BLUF, { bevel: 0 }); b.box(1.6, .05, 3.2, 4.1, G + .98, -.3, p(0x4a4d4e, .8, .2), { bevel: 0 });
  wins(b, -1.5, .9, G + .42, 3.34, 6, .26, .3, { x: 1 }); b.box(.04, .62, .6, 3.34, G + .33, -1.05, GAR, { bevel: 0 });
  for (const z of [1.3, 2.0]) { b.cyl(.3, 1.5, 4.0, G + .5, z, SILV, { seg: 10, rz: HP }); for (const k of [-.45, .45]) b.box(.1, .3, .5, 4.0 + k, G + .15, z, CONC2, { bevel: 0 }); }
  truck(b, -.4, 1.2, p(0x3f4a34, .8), { len: 1.9, tall: .5, bed: p(0x4b563a, .9, 0, 'fabric') });
  b.box(.5, .2, .5, -.4, G + .1, -1.5, p(0x9a9486, .9, 0, 'concrete'), { bevel: .02 }); b.sph(.24, -.4, G + .46, -1.5, BLK, { seg: 10 }); for (let i = 0; i < 5; i++) { const a = i * 1.257; b.cyl(.02, .12, -.4 + Math.cos(a) * .2, G + .58, -1.5 + Math.sin(a) * .2, BLK, { seg: 4, rz: -Math.cos(a) * .8, rx: Math.sin(a) * .8 }); }
  b.box(.06, .7, .06, .2, G + .4, -1.5, BLK, { bevel: 0, rz: -.4 }); b.torus(.16, .03, .05, G + .2, -1.5, BLK, { seg: 8, rz: -.4 });
  for (let i = 0; i < 6; i++) drum(b, -4.4 + (i % 3) * .3, 1.9 + Math.floor(i / 3) * .3, i % 2 ? p(0x4a5a3a, .7, .3) : RUST);
  for (let i = 0; i < 3; i++) b.box(.5, .4, .7, -1.0 + i * .56, G + .2, 2.9, i === 1 ? p(0x4b563a, .9) : TIMBER, { bevel: .015 });
  tower(b, 4.5, G, 4.2, .34, .12, 4.4, STEEL, 6, .035); for (let i = -1; i <= 1; i++) b.box(.17, .15, .07, 4.5 + i * .22, G + 4.5, 4.2, LAMP, { rx: .35, ry: -.6, bevel: 0 });
  /* harbour tug on the outer side of the pier */
  craft(b, 4.95, -.5, 11.2, 3.4, 1.0, .85, BLK, { deck: p(0x6a3a2c, .9), stripe: p(0xd8742a, .7) });
  b.box(.62, .5, 1.0, 4.95, .6, 11.5, p(0xd8742a, .7), { bevel: .04 }); b.box(.5, .32, .6, 4.95, 1.0, 11.6, WHITE, { bevel: .04 }); b.box(.52, .14, .5, 4.95, 1.04, 11.66, 'g', { bevel: 0 });
  b.cyl(.13, .5, 4.95, 1.05, 10.9, BLK, { seg: 8 }); b.cyl(.135, .1, 4.95, 1.14, 10.9, p(0xd8742a, .7), { seg: 8 }); b.cyl(.015, .8, 4.95, 1.55, 11.6, STEEL, { seg: 4 });
  for (const k of [-.9, -.3, .3, .9]) for (const s of [-1, 1]) tyre(b, 4.95 + s * .52, .22, 11.2 + k, { ry: HP });
  flag(b, -4.6, -1.6, 3.6);
  person(b, -2.3, -1.6, G, p(0x1d2230, .9), SKIN_HAT.wht); person(b, 3.4, 6.4, G, p(0x1d2230, .9), SKIN_HAT.blu); person(b, .9, 2.6, G, p(0x4b563a, .9), SKIN_HAT.olv); person(b, -3.0, 6.8, 1.8, p(0xc8742a, .9), SKIN_HAT.wht);
}

/* ---------------------------------------------------------------- korea */
/* Naval Port: hardened boat pens tunnelled into a bluff, a marine railway to the water, guns and a searchlight on top. */
function korea(b) {
  const ROCKC = p(0x77705f, .96, 0, 'concrete'), TURF = p(0x566038, .96, 0, 'adobe'), PORT = p(0x9a978c, .95, 0, 'concrete'), DOOR = p(0x4a5a56, .7, .4, 'steel'), KGREY = p(0x55606c, .66, .2), KGREY2 = p(0x434d58, .68, .2);
  const NET = p(0x4d5a34, .97, 0, 'fabric'), NET2 = p(0x7a7048, .97, 0, 'fabric'), OLV = p(0x48503a, .85, .1), BAG = p(0x9a8c68, .96, 0, 'sandbag'), TILEK = p(0x3d4a54, .7, .1, 'tile'), WALLK = p(0xb9b6a8, .9, 0, 'plaster'), SIGN = p(0xb22a22, .7);
  ground(b, p(0x86847b, .95, 0, 'concrete'), { wall: p(0x716f68, .95, 0, 'concrete') });
  b.box(9.6, .02, 3.0, 0, G + .005, 3.3, p(0x7a7466, .96, 0, 'adobe'), { bevel: 0 });
  for (let i = 0; i < 6; i++) bollard(b, -4.5 + i * 1.8, 4.74, G + .08);
  for (let i = 0; i < 8; i++) tyre(b, -4.2 + i * 1.2, -.15, 5.12, {});
  /* the bluff: a rock mass with a turf cap, portals cut into the seaward face */
  const zf = -.6, zb = -4.9, BH = 2.9, cz = (zf + zb) / 2, cd = zf - zb;
  const out = (k, dz) => [[4.9 * k, zb * 1 + (1 - k) * 1.0], [4.9 * k, zf - dz], [3.2 * k, zf - dz + .12], [-3.4 * k, zf - dz + .1], [-4.9 * k, zf - dz], [-4.9 * k, zb + (1 - k) * 1.0]];
  b.loft([{ at: 0, pts: out(1, 0) }, { at: BH * .6, pts: out(.97, .12) }, { at: BH, pts: out(.9, .5) }], 0, G, 0, ROCKC, { axis: 'y', crease: .5 });
  b.loft([{ at: 0, pts: out(.9, .5) }, { at: .22, pts: out(.84, .8) }, { at: .34, pts: out(.6, 1.4) }], 0, G + BH, 0, TURF, { axis: 'y', crease: .9 });
  let sd = 11; const rnd = () => (sd = (sd * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < 14; i++) b.sph(.3 + rnd() * .35, -4.6 + rnd() * 9.2, G + .2 + rnd() * 2.2, zf + .02 - rnd() * .12, ROCKC, { seg: 5, sy: .7, sz: .5, ry: rnd() * 3 });
  for (let i = 0; i < 8; i++) b.sph(.16 + rnd() * .2, -4.4 + rnd() * 8.8, G + BH + .3, -1.8 - rnd() * 2.4, p(0x3f4a2a, .95), { seg: 5, sy: .7 });
  const portal = (x, open) => {
    b.box(2.3, 2.1, .5, x, G + 1.05, zf + .1, PORT, { bevel: .04 }); b.box(2.5, .22, .6, x, G + 2.15, zf + .12, PORT, { bevel: .03 });
    b.box(1.7, 1.2, .52, x, G + .6, zf + .12, DARK, { bevel: 0 }); b.cyl(.85, .52, x, G + 1.2, zf + .12, DARK, { seg: 14, rx: HP });
    for (const s of [-1, 1]) b.box(.12, 1.9, .12, x + s * 1.2, G + .95, zf + .4, PORT, { bevel: .02, rz: -s * .06 });
    b.box(2.6, .08, .1, x + .4, G + 2.0, zf + .44, IRON, { bevel: 0 });
    b.box(.9, 1.9, .08, x + (open ? 1.35 : .43), G + 1.0, zf + .44, DOOR, { bevel: .01 }); b.box(.9, 1.9, .08, x - (open ? 1.35 : .43), G + 1.0, zf + .5, DOOR, { bevel: .01 });
    for (const s of [-1, 1]) for (const y of [.5, 1.5]) b.box(.8, .06, .02, x + s * (open ? 1.35 : .43), G + y, zf + .5 + (s < 0 ? .06 : 0), IRON, { bevel: 0 });
    b.box(.5, .1, .03, x, G + 2.15, zf + .43, SIGN, { bevel: 0 });
  };
  portal(2.4, 1); portal(-2.3, 0);
  /* marine railway from the open pen down the ramp, a torpedo boat on the cradle */
  const rx = 2.4;
  b.box(1.5, .04, 6.0, rx, G + .01, 2.2, p(0x6f6d66, .95, 0, 'concrete'), { bevel: 0 }); rails(b, rx, zf + .2, rx, 5.0, G + .02, .8);
  b.box(1.6, .3, 4.6, rx, -.42, 7.1, p(0x6f6d66, .95, 0, 'concrete'), { rx: .2, bevel: 0 });
  for (const s of [-1, 1]) beam(b, [rx + s * .4, G + .04, 4.9], [rx + s * .4, -.75, 9.2], .04, .04, IRON);
  const bz = 2.3;
  b.box(1.1, .12, 2.6, rx, G + .2, bz, IRON, { bevel: 0 }); for (const s of [-1, 1]) for (const k of [-1, 0, 1]) { b.cyl(.09, .06, rx + s * .4, G + .1, bz + k * 1.0, IRON, { seg: 8, rz: HP }); b.box(.1, .5, .1, rx + s * .52, G + .5, bz + k * .9, OLV, { bevel: 0, rz: s * .25 }); }
  craft(b, rx, G + .3, bz + .2, 4.0, .95, .5, KGREY, { deck: KGREY2, st: [[-.5, .8, 1], [-.3, 1, 1], [.1, 1, 1], [.34, .7, 1.1], [.5, .05, 1.3]] });
  b.box(.5, .34, .8, rx, G + .98, bz - .1, KGREY, { bevel: .04 }); for (const s of [-1, 1]) for (let i = 0; i < 3; i++) b.box(.02, .16, .09, rx + s * .43, G + .66, bz + 1.1 + i * .14, WHITE, { bevel: 0, ry: s * .22 }); b.box(.46, .1, .03, rx, G + 1.05, bz + .31, 'g', { bevel: 0 }); b.cyl(.012, .7, rx, G + 1.5, bz - .3, STEEL, { seg: 4 });
  for (const s of [-1, 1]) b.cyl(.09, 1.3, rx + s * .34, G + .9, bz + 1.0, KGREY2, { seg: 8, rx: HP - .06, ry: s * .1 });
  b.box(.16, .16, .2, rx, G + .92, bz - 1.2, KGREY2, { bevel: .02 }); for (const s of [-1, 1]) b.cyl(.012, .5, rx + s * .04, G + 1.05, bz - 1.5, IRON, { seg: 4, rx: HP + .5 });
  b.box(.3, .3, .3, 3.6, G + .15, 4.4, IRON, { bevel: .03 }); b.cyl(.16, .3, 3.6, G + .42, 4.4, OLV, { seg: 8, rz: HP }); beam(b, [3.6, G + .42, 4.2], [rx + .3, G + .3, 3.6], .015, .015, IRON);
  /* camouflage net stretched from the bluff over the closed pen */
  const nx = -2.3;
  for (const s of [-1, 1]) { b.cyl(.035, 1.7, nx + s * 1.6, G + .85, 1.9, TIMBER2, { seg: 4 }); beam(b, [nx + s * 1.6, G + 1.7, 1.9], [nx + s * 1.9, G, 2.7], .012, .012, ROPE); }
  for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) b.box(.86, .03, .92, nx - 1.26 + i * .84, G + 2.45 - j * .34 - ((i + j) % 2) * .05, zf + .75 + j * .86, (i + j) % 2 ? NET : NET2, { rx: .36, bevel: 0, ry: ((i * 7 + j * 3) % 5 - 2) * .04 });
  for (let i = 0; i < 9; i++) b.sph(.16, nx - 1.4 + rnd() * 2.9, G + 2.4 - rnd() * .8, zf + .7 + rnd() * 1.6, p(0x39442a, .97, 0, 'fabric'), { seg: 5, sy: .4 });
  for (let i = 0; i < 6; i++) b.box(.4, .3, .55, nx - 1.0 + (i % 3) * .5, G + .15 + Math.floor(i / 3) * .31, 1.2, i % 2 ? OLV : TIMBER2, { bevel: .015 });
  /* on the bluff: slogan board, gun pit, searchlight tower, radio mast */
  const ty = G + BH + .3;
  for (const x of [-1.3, -.2, .9]) b.box(.07, .9, .07, x, ty + .4, zf - 1.1, IRON, { bevel: 0 });
  b.box(3.2, .62, .06, -.2, ty + .78, zf - 1.06, SIGN, { bevel: 0 }); for (let i = 0; i < 7; i++) b.box(.3, .3, .02, -1.46 + i * .42, ty + .78, zf - 1.02, WHITE, { bevel: 0 });
  const gx = -3.2, gz = -2.9;
  for (let i = 0; i < 10; i++) { const a = i * .628 + .3; if (i === 7) continue; for (let j = 0; j < 2; j++) b.box(.46, .16, .26, gx + Math.cos(a) * .9, ty - .1 + .08 + j * .15, gz + Math.sin(a) * .9, BAG, { bevel: .05, ry: -a + HP }); }
  b.cyl(.3, .14, gx, ty - .02, gz, IRON, { seg: 10 }); b.box(.4, .3, .5, gx, ty + .24, gz, OLV, { bevel: .03, ry: .5 });
  for (const s of [-1, 1]) beam(b, [gx + s * .08 * Math.cos(.5), ty + .3, gz - s * .08 * Math.sin(.5)], [gx + s * .08 * Math.cos(.5) + .7, ty + 1.3, gz - s * .08 * Math.sin(.5) + 1.1], .045, .045, IRON);
  b.box(.3, .2, .3, gx - .5, ty + .0, gz + .4, OLV, { bevel: .02 });
  const lx = 3.7, lz = -3.3;
  b.box(.9, 1.7, .9, lx, ty + .75, lz, PORT, { bevel: .04 }); b.box(1.2, .1, 1.2, lx, ty + 1.62, lz, PORT, { bevel: .02 }); wins(b, lx - .2, lx + .2, ty + 1.1, lz + .46, 1, .5, .14, { col: DARK });
  for (const s of [-1, 1]) for (const k of [-1, 1]) b.cyl(.015, .3, lx + s * .55, ty + 1.8, lz + k * .55, STEEL, { seg: 3 }); b.torus(.76, .012, lx, ty + 1.95, lz, STEEL, { rx: HP, seg: 4, ry: Math.PI / 4 });
  b.part('radar', [lx, ty + 1.7, lz]);
  b.cyl(.05, .3, lx, ty + 1.85, lz, IRON, { seg: 6 }); for (const s of [-1, 1]) b.box(.03, .4, .06, lx + s * .24, ty + 2.15, lz, IRON, { bevel: 0 });
  b.cyl(.22, .34, lx, ty + 2.22, lz, OLV, { seg: 12, rx: HP }); b.cyl(.2, .02, lx, ty + 2.22, lz + .18, LAMP, { seg: 12, rx: HP });
  b.part('body');
  tower(b, .9, ty - .1, -3.9, .5, .1, 3.4, STEEL, 6, .035); for (const s of [-1, 1]) beam(b, [.9, ty + 3.0, -3.9], [.9 + s * 1.5, ty - .1, -3.4], .012, .012, IRON); b.box(.08, .08, .08, .9, ty + 3.35, -3.9, RED, { bevel: 0, emis: .9 });
  for (const s of [-1, 1]) b.cyl(.12, .26, 1.4 + s * .13, ty + 1.6, -3.9, p(0x9a9c98, .5, .4), { seg: 8, rx: HP, rt: .5, ry: s * .5 }); b.cyl(.02, 1.8, 1.4, ty + .8, -3.9, STEEL, { seg: 4 });
  /* west mole with stores and a hand derrick */
  pier(b, -3.5, 5, 9.5, 1.9, { solid: p(0x7a7870, .95, 0, 'concrete'), deck: p(0x8c8a80, .95, 0, 'concrete'), fend: false });
  for (let i = 0; i < 7; i++) for (const s of [-1, 1]) tyre(b, -3.5 + s * 1.0, -.1, 5.8 + i * 1.3, { ry: HP });
  for (let i = 0; i < 10; i++) drum(b, -4.1 + (i % 2) * .3, 6.2 + Math.floor(i / 2) * .32, i % 3 ? OLV : p(0x5a5038, .8, .2), G + .06);
  for (let i = 0; i < 4; i++) b.box(.44, .3, .6, -3.0, G + .21 + (i > 1) * .31, 9.2 + (i % 2) * .66, i % 2 ? OLV : TIMBER2, { bevel: .015 });
  b.box(.9, .04, 1.5, -3.0, G + .84, 9.5, NET, { bevel: 0, rz: .08 });
  const hx = -3.4, hz = 12.6; b.cyl(.06, 2.2, hx, G + 1.15, hz, OLV, { seg: 6 }); beam(b, [hx, G + .5, hz], [hx + 1.3, G + 2.3, hz + .4], .06, .06, OLV); beam(b, [hx, G + 2.2, hz], [hx + 1.3, G + 2.3, hz + .4], .015, .015, IRON);
  b.cyl(.01, 1.2, hx + 1.3, G + 1.7, hz + .4, IRON, { seg: 4 }); b.box(.1, .12, .08, hx + 1.3, G + 1.05, hz + .4, IRON, { bevel: 0 }); b.box(.5, .3, .5, hx, G + .2, hz, p(0x6f6d66, .95, 0, 'concrete'), { bevel: .03 });
  lamp(b, -4.3, 13.9, 1.8, G + .05, .3, 0, OLV);
  b.box(2.6, 2.0, 1.3, -5.6, G - 1.0, 13.85, p(0x7a7870, .95, 0, 'concrete'), { bevel: .04 }); b.box(2.66, .09, 1.36, -5.6, G + .02, 13.85, p(0x8c8a80, .95, 0, 'concrete'), { bevel: .02 }); bollard(b, -6.5, 13.5, G + .05);
  craft(b, -5.3, -.55, 9.6, 3.6, 1.1, .95, p(0x7a4a34, .9, .1), { deck: p(0x5a5a52, .9), stripe: p(0x3a3f44, .8) });
  b.box(.6, .55, .8, -5.3, .68, 8.6, p(0xd8d6cc, .8), { bevel: .04 }); wins(b, -5.48, -5.12, .78, 9.01, 2, .16, .16); b.cyl(.04, 1.9, -5.3, 1.35, 9.6, TIMBER2, { seg: 5 }); beam(b, [-5.3, .7, 9.6], [-5.3, 1.7, 10.9], .04, .04, TIMBER2); beam(b, [-5.3, 2.25, 9.6], [-5.3, 1.7, 10.9], .012, .012, IRON);
  for (const k of [-.8, 0, .8]) tyre(b, -4.72, .2, 9.6 + k, { ry: HP });
  /* guardhouse with a tiled roof, gun casemate, loudspeakers, lorry */
  const qx = -3.9, qz = 3.1, GRNK = p(0x4f8a62, .85, 0, 'plaster'), MINT = p(0xa9d2b0, .8), SKYR = p(0x9cc6dc, .7, .1);
  b.box(1.6, 3.0, 1.5, qx, G + 1.5, qz, GRNK, { bevel: .03 }); b.box(2.0, .1, 1.9, qx, G + 3.05, qz, SKYR, { bevel: .02 }); b.box(.7, .3, .6, qx - .2, G + 3.25, qz, GRNK, { bevel: .02 }); b.box(.86, .06, .76, qx - .2, G + 3.42, qz, SKYR, { bevel: 0 });
  for (const y of [.55, 1.15, 1.75, 2.35]) { wins(b, qz - .45, qz + .45, G + y, qx + .81, 3, .3, .36, { x: 1, col: MINT }); wins(b, qz - .45, qz + .45, G + y, qx + .825, 3, .2, .26, { x: 1 }); wins(b, qx - .5, qx + .5, G + y, qz + .76, 3, .3, .36, { col: MINT }); wins(b, qx - .5, qx + .5, G + y, qz + .775, 3, .2, .26); }
  b.box(.04, .5, .34, qx + .82, G + .25, qz, p(0x2f4a3a, .7), { bevel: 0 });
  const cx = 4.1, cz2 = 3.7;
  b.loft([{ at: 0, pts: [[.8, -.8], [.8, .5], [.4, .9], [-.4, .9], [-.8, .5], [-.8, -.8]] }, { at: .8, pts: [[.7, -.7], [.7, .4], [.34, .74], [-.34, .74], [-.7, .4], [-.7, -.7]] }], cx, G, cz2, PORT, { axis: 'y', crease: .5 });
  b.box(.7, .2, .06, cx, G + .5, cz2 + .86, DARK, { bevel: 0 }); b.cyl(.05, 1.1, cx, G + .5, cz2 + 1.3, OLV, { seg: 6, rx: HP }); b.sph(.5, cx, G + .8, cz2 - .1, TURF, { half: 1, sy: .3, sx: 1.3, seg: 7 });
  b.cyl(.035, 2.6, -.4, G + 1.3, 4.2, OLV, { seg: 5 }); for (const s of [-1, 1]) b.cyl(.14, .3, -.4 + s * .16, G + 2.5, 4.2, p(0x9a9c98, .5, .4), { seg: 8, rx: HP, rt: .45, ry: s * .9 });
  truck(b, .4, 2.0, OLV, { len: 1.8, tall: .5, bed: p(0x4f5636, .9, 0, 'fabric') });
  for (let i = 0; i < 5; i++) b.box(.46, .16, .26, .0 + (i % 3) * .48, G + .09 + Math.floor(i / 3) * .15, 4.1, BAG, { bevel: .05 });
  flag(b, -1.0, .2, 3.6);
  person(b, 1.2, 3.4, G, p(0x4b5236, .9), SKIN_HAT.olv); person(b, -3.2, 4.2, G, p(0x4b5236, .9), SKIN_HAT.olv); person(b, -3.3, 7.4, G + .06, p(0x3a4458, .9), SKIN_HAT.wht); person(b, gx + .5, gz - .3, ty - .1, p(0x4b5236, .9), SKIN_HAT.olv);
}

const YARDS = { coalition, meridian, ashfall, uk, russia, korea };
const cache = new Map();
export function navalYardModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = F[def.f], b = new MB(f.dark, 2.4);
  (YARDS[def.f] || YARDS[f.style] || coalition)(b);
  b.meta.dock = 1;
  m = b.build(); cache.set(def.id, m); return m;
}
