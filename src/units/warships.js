/* Destroyers, frigates and corvettes: second-generation models, drawn in place of the ones of the
   same name in naval.js. +z is the bow, y = 0 the waterline. */
import { HP, PI } from '../util.js';
import { hull, plan, ensign, teamflag, crew, gun, yard, rail, rails, radar, anchors, lattice } from './naval.js';

const METAL = 'm', TEAMC = 't', BLACK = 'k', GLASS = 'g';
const c = (hex, metal = .1, rough = .6) => [hex, 0, 0, metal, 0, rough];
const LINE = c(0xe9e6da, 0, .6), YEL = c(0xe0b22e, 0, .55), RED = c(0xb8321f, 0, .55), ORANGE = c(0xe0642a, 0, .6), DOME = c(0xe9e8e2, .02, .5), SOOT = c(0x17191b, .1, .75), NET = c(0x2c3135, .1, .85);
const lerp = (a, b, t) => a + (b - a) * t;

/* one paint scheme per navy: pale haze over blue-grey decks, sea-green decks under light weatherwork grey, near-white
   with steel-blue decks, green-grey with red-lead decks, dark slate with green decks */
const LIV = {
  coalition: { hull: c(0x818c96, .2, .55), up: c(0x929da6, .15, .55), deck: c(0x39424c, .05, .92), trim: c(0x5d6872, .2, .6), lid: c(0x8a959e, .2, .5), pad: c(0x2b3036, 0, .95), num: LINE, shade: c(0x1c1f22, 0, .7) },
  uk: { hull: c(0xb3bbbb, .12, .55), up: c(0xc0c6c4, .1, .55), deck: c(0x33493f, .03, .92), trim: c(0x66746f, .15, .6), lid: c(0x92a099, .15, .55), pad: c(0x283a32, 0, .95), num: c(0x17191b, 0, .6) },
  meridian: { hull: c(0xbcc5c9, .1, .5), up: c(0xccd2d3, .06, .5), deck: c(0x4d6c80, .04, .9), trim: c(0x76858e, .15, .55), lid: c(0xb2c0c7, .1, .5), pad: c(0x3e5a6c, 0, .92), num: LINE, shade: c(0x3b4246, 0, .7) },
  russia: { hull: c(0x74807c, .12, .6), up: c(0x87938e, .1, .6), deck: c(0x813f31, .02, .92), trim: c(0x46504e, .15, .65), lid: c(0x5b6764, .15, .6), pad: c(0x5e3029, 0, .95), num: LINE, shade: c(0x20211f, 0, .7) },
  korea: { hull: c(0x465463, .12, .62), up: c(0x5b6b7a, .1, .62), deck: c(0x4a7350, .02, .92), trim: c(0x2b3540, .15, .66), lid: c(0x7d8c96, .1, .6), pad: c(0x365a3f, 0, .95), num: LINE },
};

/* ------------------------------------------------------------- superstructure */
/* one storey: a chamfered block leaning in. Remembers its walls so windows, doors and radar faces can sit on them */
function tier(b, o, col) {
  const { w, d, z = 0, y, h, k = .06, kz = k, cf = 0, cb = 0, x = 0, lean = 0 } = o;
  const w1 = w * (1 - k), d1 = d * (1 - kz), z1 = z + lean, bot = plan(w, d, z, cf, cb, x), top = plan(w1, d1, z1, cf * (1 - k), cb * (1 - k), x);
  b.loft([{ at: y, pts: bot }, { at: y + h, pts: top }], 0, 0, 0, col, { axis: 'y', crease: .45 });
  const F = [];
  for (let i = 0; i < 8; i++) {
    const [a, e, p, q] = [bot[i], bot[(i + 1) % 8], top[i], top[(i + 1) % 8]], dx = e[0] - a[0], dz = e[1] - a[1], len = Math.hypot(dx, dz); if (len < .03) continue;
    const n = [dz / len, -dx / len], m0 = [(a[0] + e[0]) / 2, (a[1] + e[1]) / 2], m1 = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
    const inset = (m0[0] - m1[0]) * n[0] + (m0[1] - m1[1]) * n[1];
    F.push({ n, m0, m1, l0: len, l1: Math.hypot(q[0] - p[0], q[1] - p[1]), ry: Math.atan2(n[0], n[1]), rx: -Math.atan2(inset, h) });
  }
  const T = { y0: y, y1: y + h, z1, w1, d1, x, F, col };
  const pick = (nx, nz) => F.reduce((r, f) => (f.n[0] * nx + f.n[1] * nz > r.n[0] * nx + r.n[1] * nz + 1e-6 ? f : r));
  /* point on the wall facing (nx, nz): u runs along it, forward on the flanks and to +x elsewhere */
  T.at = (nx, nz, yy, u = 0, f = pick(nx, nz)) => { const q = (yy - y) / h, tz = -f.n[0], s = Math.abs(f.n[0]) > .8 ? Math.sign(tz) : 1; return { x: lerp(f.m0[0], f.m1[0], q) + f.n[1] * u * s, y: yy, z: lerp(f.m0[1], f.m1[1], q) + tz * u * s, ry: f.ry, rx: f.rx, n: f.n, len: lerp(f.l0, f.l1, q) }; };
  T.put = (nx, nz, yy, u, pw, ph, t, cl, e = {}) => { const p = T.at(nx, nz, yy, u); b.box(pw, ph, t, p.x + p.n[0] * t * .4, yy, p.z + p.n[1] * t * .4, cl, { ry: p.ry, rx: p.rx, ...e }); return T; };
  /* bridge glass wrapped round the front and part of the flanks, with mullions and a brow */
  T.glaze = (yy, gh, e = {}) => {
    for (const f of F) {
      if (f.n[1] < (e.back ?? -.1)) continue;
      const side = Math.abs(f.n[1]) < .3, p0 = T.at(0, 0, yy, 0, f), len = p0.len * (side ? e.side ?? .7 : 1), p = side ? T.at(0, 0, yy, (p0.len - len) / 2, f) : p0, r = { ry: p.ry, rx: p.rx }, X = Math.cos(p.ry), Z = -Math.sin(p.ry);
      b.box(len + .012, gh, .018, p.x + p.n[0] * .006, yy, p.z + p.n[1] * .006, GLASS, r);
      const n = Math.max(1, Math.round(len / (e.pane || .115)));
      for (let i = 0; i <= n; i++) { const u = -len / 2 + len * i / n; b.box(.016, gh, .012, p.x + X * u + p.n[0] * .016, yy, p.z + Z * u + p.n[1] * .016, col, r); }
      const up = gh / 2 + .012, k2 = Math.sin(p.rx) * up; b.box(len + .05, .022, .07, p.x + p.n[0] * (.012 + k2), yy + up, p.z + p.n[1] * (.012 + k2), col, { ry: p.ry });
    }
    return T;
  };
  T.roof = (cl, inset = .03, th = .016) => { const a = Math.max(.1, 1 - 2 * inset / w1), e = Math.max(.1, 1 - 2 * inset / d1), pts = top.map(q => [x + (q[0] - x) * a, z1 + (q[1] - z1) * e]); b.loft([{ at: y + h - .01, pts }, { at: y + h + th, pts }], 0, 0, 0, cl, { axis: 'y', crease: .5 }); return T; };
  T.seam = (yy, cl) => { const q = (yy - y) / h, pts = bot.map((p, i) => { const X = lerp(p[0], top[i][0], q), Z = lerp(p[1], top[i][1], q); return [x + (X - x) * (1 + .012 / w1), lerp(z, z1, q) + (Z - lerp(z, z1, q)) * (1 + .012 / d1)]; }); b.loft([{ at: yy, pts }, { at: yy + .014, pts }], 0, 0, 0, cl, { axis: 'y', crease: .5, open: true }); return T; };
  T.rail = (faces = [[1, 0], [-1, 0]]) => { for (const [nx, nz] of faces) { const f = pick(nx, nz), p = T.at(0, 0, y + h, 0, f), X = Math.cos(p.ry) * f.l1 / 2, Z = -Math.sin(p.ry) * f.l1 / 2, i = .02; rail(b, p.x - X - p.n[0] * i, p.z - Z - p.n[1] * i, p.x + X - p.n[0] * i, p.z + Z - p.n[1] * i, y + h, .085); } return T; };
  T.door = (nx, nz, u, cl) => { T.put(nx, nz, y + .15, u, .115, .235, .022, cl); T.put(nx, nz, y + .15, u, .085, .2, .034, col); T.put(nx, nz, y + .19, u, .03, .03, .04, GLASS); return T; };
  T.vent = (nx, nz, yy, u, pw, ph, cl) => { T.put(nx, nz, yy, u, pw, ph, .02, SOOT); const n = Math.round(ph / .035); for (let i = 0; i < n; i++) T.put(nx, nz, yy - ph / 2 + (i + .5) * ph / n, u, pw, .012, .035, cl); return T; };
  T.ladder = (nx, nz, u, y0 = y, y1 = y + h) => { for (const e of [-.028, .028]) T.put(nx, nz, (y0 + y1) / 2, u + e, .008, y1 - y0, .05, METAL); for (let q = y0 + .04; q < y1; q += .055) T.put(nx, nz, q, u, .056, .008, .05, METAL); return T; };
  T.ring = (nx, nz, yy, u) => { const p = T.at(nx, nz, yy, u); b.torus(.034, .011, p.x + p.n[0] * .016, yy, p.z + p.n[1] * .016, ORANGE, { ry: p.ry, seg: 10 }); return T; };
  return T;
}
/* eight-sided radar face on a wall: frame and lighter panel */
function face(b, T, nx, nz, yy, s, frame, panel, u = 0) {
  const p = T.at(nx, nz, yy, u), oct = r => [[r, r * .44], [r * .44, r], [-r * .44, r], [-r, r * .44], [-r, -r * .44], [-r * .44, -r], [r * .44, -r], [r, -r * .44]], o = { ry: p.ry, rx: p.rx, crease: .5 };
  b.loft([{ at: -.01, pts: oct(s / 2) }, { at: .035, pts: oct(s / 2 * .95) }], p.x, yy, p.z, frame, o); b.loft([{ at: .03, pts: oct(s * .4) }, { at: .048, pts: oct(s * .39) }], p.x, yy, p.z, panel, o);
}

/* ------------------------------------------------------------- hull paint */
/* a patch laid on the plating between heights y0 and y1; shear leans it forward as it rises */
function plate(b, sd, s, z0, z1, y0, y1, col, o = {}) {
  const off = o.off ?? .007, sh = o.shear || 0, m = (y0 + y1) / 2, n = Math.max(1, Math.ceil((z1 - z0) / .3)), ys = [y0, lerp(y0, y1, .35), lerp(y0, y1, .7), y1], st = [];
  for (let i = 0; i <= n; i++) st.push({ at: lerp(z0, z1, i / n), pts: ys.map(y => [1, y]).concat([[0, y1], [0, y0]]) });
  b.loft(st, 0, 0, 0, col, { crease: .4, warp: (u, y, z) => { const zz = z + sh * (y - m); return [s * (sd(zz, y) + (u ? off : -.03)), y, zz]; } });
}
const SEG = { 0: 'abcdef', 1: 'bc', 2: 'abdeg', 3: 'abcdg', 4: 'bcfg', 5: 'acdfg', 6: 'acdefg', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg' };
function number(b, sd, n, z, y, h, v) {
  const S = String(n), w = h * .52, t = h * .17, step = w + t * 1.15;
  const put = (s, cl, dz, dy, off) => S.split('').forEach((ch, i) => {
    const dir = s > 0 ? -1 : 1, zc = z + dir * (i - (S.length - 1) / 2) * step + dz, seg = (za, zb, ya, yb) => plate(b, sd, s, zc + Math.min(dir * za, dir * zb), zc + Math.max(dir * za, dir * zb), y + ya + dy, y + yb + dy, cl, { off });
    for (const g of SEG[ch]) {
      const hy = { a: h / 2 - t / 2, d: -h / 2 + t / 2, g: 0 }[g];
      if (hy != null) seg(-w / 2, w / 2, hy - t / 2, hy + t / 2); else { const r = g === 'b' || g === 'c', hi = g === 'b' || g === 'f'; seg(r ? w / 2 - t : -w / 2, r ? w / 2 : -w / 2 + t, hi ? 0 : -h / 2, hi ? h / 2 : 0); }
    }
  });
  for (const s of [1, -1]) { if (v.shade) put(s, v.shade, -.022, -.018, .006); put(s, v.num, 0, 0, .011); }
}
/* team slash with a white partner, the way coast guards mark a bow */
function slash(b, sd, z, fb, w = .34) { b.sym(s => { plate(b, sd, s, z - w / 2, z + w / 2, .085, fb * .97, TEAMC, { shear: .75 }); plate(b, sd, s, z - w / 2 - .13, z - w / 2 - .05, .085, fb * .97, LINE, { shear: .75 }); }); }

/* ------------------------------------------------------------- deck gear */
function bollards(b, dk, zs) { b.sym(s => { for (const z of zs) { const [x, y] = dk(z); for (const q of [-.05, .05]) { b.cyl(.02, .07, s * (x - .09), y + .045, z + q, METAL, { seg: 6 }); b.cyl(.028, .014, s * (x - .09), y + .08, z + q, METAL, { seg: 6 }); } } }); }
/* breakwater, capstans, chains, hatch and jackstaff */
function foredeck(b, dk, v, zb, w, L) {
  const y = dk(zb)[1]; w = dk(zb - .15)[0] * 1.62; b.sym(s => b.box(w * .53, .11, .035, s * w * .25, y + .065, zb - .06, v.up, { ry: s * .24 }));
  const z1 = L * .428, y1 = dk(z1)[1];
  b.sym(s => { b.cyl(.05, .11, s * .13, y1 + .07, z1, METAL, { seg: 10 }); b.cyl(.065, .02, s * .13, y1 + .125, z1, METAL, { seg: 10 }); b.box(.03, .018, .32, s * .11, dk(z1 + .2)[1] + .035, z1 + .22, SOOT, { rx: -.09 }); });
  b.cyl(.06, .03, 0, dk(z1 - .28)[1] + .03, z1 - .28, v.trim, { seg: 12 }); b.torus(.07, .008, 0, dk(z1 - .28)[1] + .04, z1 - .28, YEL, { rx: HP, seg: 14 });
  const zt = L * .478; b.cyl(.01, .36, 0, dk(zt)[1] + .18, zt, METAL, { seg: 4 }); bollards(b, dk, [z1 - .7, z1 + .3]); anchors(b, dk, L * .415);
}
/* launch cells in a raised coaming: n rows along the ship, m across, with the uptake slot between halves */
function cells(b, w, l, x, y, z, n, m, v) {
  b.box(w + .09, .05, l + .09, x, y + .02, z, v.trim, { bevel: .014 }); b.box(w, .012, l, x, y + .048, z, SOOT);
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) b.box(w / m * .8, .02, l / n * .8, x + w * ((j + .5) / m - .5) + (j < m / 2 ? -.008 : .008), y + .058, z + l * ((i + .5) / n - .5), v.lid);
  b.sym(s => b.box(.018, .006, l + .2, x + s * (w / 2 + .1), y + .026, z, LINE)); for (const e of [-1, 1]) b.box(w + .22, .006, .018, x, y + .026, z + e * (l / 2 + .1), LINE);
}
/* flight deck: dark non-skid, white border and line-up lines, a team-coloured landing spot, safety nets out over the side */
function pad(b, y, z, w, l, v, r = .4) {
  b.box(w, .016, l, 0, y + .008, z, v.pad); const t = y + .02;
  b.sym(s => b.box(.024, .008, l - .06, s * (w / 2 - .045), t, z, LINE)); for (const e of [-1, 1]) b.box(w - .09, .008, .024, 0, t, z + e * (l / 2 - .04), LINE);
  b.cyl(r, .008, 0, t + .001, z, TEAMC, { seg: 32 }); b.torus(r, .02, 0, t + .004, z, LINE, { rx: HP, seg: 32 });
  b.sym(s => b.box(r * .16, .008, r * .95, s * r * .3, t + .009, z, LINE)); b.box(r * .6, .008, r * .16, 0, t + .009, z, LINE);
  b.box(.024, .008, l * .5 - r - .06, 0, t, z + l / 4 + r / 2, LINE);
  const n = Math.round(l / .3); b.sym(s => { for (let i = 0; i < n; i++) { const zz = z + l * ((i + .5) / n - .5); b.box(.17, .01, l / n * .9, s * (w / 2 + .085), y + .02, zz, NET, { rz: s * .16 }); b.box(.012, .02, l / n * .94, s * (w / 2 + .17), y + .036, zz, v.trim); } });
}
/* hangar with ribbed roller doors, roof in deck colour and a team panel on top */
function hangar(b, z, w, d, y, h, v, doors = 1, o = {}) {
  const T = tier(b, { w, d, z, y, h, k: .05, kz: .02 }, v.up); T.roof(v.deck).rail([[1, 0], [-1, 0], [0, 1]]).seam(y + h * .5, v.trim);
  const dw = doors > 1 ? w * .4 : w * .66, dh = h * .74;
  for (let i = 0; i < doors; i++) { const u = (i - (doors - 1) / 2) * w * .47; T.put(0, -1, y + dh / 2 + .02, u, dw + .05, dh + .05, .02, v.trim); T.put(0, -1, y + dh / 2 + .01, u, dw, dh, .034, SOOT); for (let j = 0; j < 7; j++) T.put(0, -1, y + .035 + j * dh / 7, u, dw * .97, dh / 7 * .72, .046, v.lid); }
  b.sym(s => b.sph(.028, s * w * .44, y + h * .88, z - d / 2 - .02, YEL, { seg: 8 })); b.box(w * .8, .03, .06, 0, y + h * .93, z - d / 2 - .01, LINE);
  for (const s of [1, -1]) { T.door(s, 0, d * .22, v.trim).ring(s, 0, y + h * .55, d * .02); T.vent(s, 0, y + h * .7, -d * .26, .22, .14, v.trim); }
  if (o.team !== 0) b.box(w * .56, .018, d * .4, 0, y + h + .02, z + (o.tz ?? -d * .2), TEAMC);
  return T;
}
function rib(b, x, y, z, k = 1, tube = ORANGE) {
  const L = .42 * k, W = .13 * k, r = .05 * k; b.tube([[x - W, y, z - L], [x - W, y, z + L * .4], [x - W * .55, y + .02, z + L * .85], [x, y + .035, z + L], [x + W * .55, y + .02, z + L * .85], [x + W, y, z + L * .4], [x + W, y, z - L]], r, tube, { n: 14, seg: 6 });
  b.box(W * 1.9, .04 * k, L * 1.7, x, y - .01, z - .06 * k, c(0x33383c, 0, .8)); b.box(.12 * k, .11 * k, .1 * k, x, y + .06 * k, z - .02, LINE); b.box(.1 * k, .05 * k, .012, x, y + .12 * k, z + .035 * k, GLASS); b.box(.12 * k, .12 * k, .08 * k, x, y + .03, z - L, SOOT);
}
/* boat bay: a dark recess in a flank with a boat on its cradle and the davit over it */
function bay(b, T, s, y, h, u, len, v, tube) { T.put(s, 0, y + h / 2, u, len, h, .016, SOOT); const p = T.at(s, 0, y + .08, u); rib(b, p.x + s * .015, p.y, p.z, len / .98, tube); for (const e of [-.38, .38]) { b.box(.17, .03, .03, p.x + s * .05, y + h - .02, p.z + e * len, v.trim); b.box(.006, h * .55, .006, p.x + s * .1, y + h * .7, p.z + e * len, METAL); } }
function canisters(b, x, y, z, n) { b.sym(s => { b.box(.1, .02, n * .17, s * x, y + .015, z, METAL); for (let i = 0; i < n; i++) { const zz = z + (i - (n - 1) / 2) * .17; b.cyl(.058, .13, s * x, y + .085, zz, LINE, { rx: HP, seg: 12 }); b.cyl(.062, .02, s * x, y + .085, zz, v2, { rx: HP, seg: 12 }); } }); }
/* round radome, smooth at any size */
const ball = (b, r, x, y, z, col, sy = 1) => b.lathe(Array.from({ length: 15 }, (_, i) => [r * Math.sin(PI * i / 14), -r * sy * Math.cos(PI * i / 14)]), x, y, z, col, { axis: 'y', seg: 28, crease: 1.2 });
const v2 = c(0x33383c, .2, .6);
/* funnel: raked block, black top, uptakes and side louvres */
function stack(b, z, w, d, y, h, v, o = {}) {
  const T = tier(b, { w, d, z, y, h: h * .78, k: .14, kz: .2, cf: d * .2, cb: d * .1, lean: -(o.rake ?? .1) * h }, v.up);
  const U = tier(b, { w: T.w1 * 1.002, d: T.d1 * 1.002, z: T.z1, y: T.y1 - .004, h: h * .22, k: .05, kz: .05, cf: d * .15, cb: d * .08, lean: -.02 }, o.cap || SOOT);
  for (const [px, pz] of o.pipes || [[-.22, .18], [.22, .18], [-.22, -.2], [.22, -.2]]) { b.cyl(w * .13, .12, px * w, U.y1 + .03, U.z1 + pz * d, METAL, { seg: 10 }); b.cyl(w * .1, .014, px * w, U.y1 + .09, U.z1 + pz * d, SOOT, { seg: 10 }); }
  for (const s of [1, -1]) T.vent(s, 0, y + h * .42, 0, d * .42, h * .3, v.trim); T.vent(0, 1, y + h * .42, 0, w * .4, h * .3, v.trim);
  return U;
}
/* Phalanx: grey drum, white dome, six barrels */
function phalanx(b, x, y, z, dir, v) {
  b.cyl(.17, .06, x, y + .03, z, v.trim, { seg: 14 }); b.sym(s => b.box(.05, .24, .16, x + s * .13, y + .17, z, v.up)); b.cyl(.105, .3, x, y + .34, z, DOME, { seg: 16 }); b.sph(.105, x, y + .49, z, DOME, { half: 1, seg: 16 });
  b.box(.16, .13, .2, x, y + .17, z + dir * .06, v2); b.cyl(.034, .34, x, y + .19, z + dir * .28, METAL, { rx: HP, seg: 8 }); b.cyl(.044, .03, x, y + .19, z + dir * .4, METAL, { rx: HP, seg: 8 });
}
/* H/PJ-11: squat faceted mount, one fat eleven-barrel gun, tracking dish on top */
function goalkeeper(b, x, y, z, dir, v) {
  b.cyl(.17, .06, x, y + .03, z, v.trim, { seg: 16 }); b.box(.3, .2, .32, x, y + .17, z - dir * .03, v.up, { bevel: .05 }); b.box(.2, .1, .2, x, y + .31, z - dir * .06, v.up, { bevel: .03 }); b.cyl(.06, .05, x, y + .36, z + dir * .06, v.trim, { rx: HP, seg: 12 });
  b.cyl(.05, .16, x, y + .18, z + dir * .2, v.trim, { rx: HP, seg: 12 }); b.cyl(.036, .34, x, y + .18, z + dir * .4, METAL, { rx: HP, seg: 11 }); b.cyl(.044, .04, x, y + .18, z + dir * .54, METAL, { rx: HP, seg: 11 });
}
/* boxy missile launcher or gun mount on a pedestal: r x k tubes */
function rack(b, x, y, z, dir, r, k, v, tip = RED) {
  b.cyl(.1, .1, x, y + .05, z, v.trim, { seg: 12 }); const o = { rx: -dir * .3 }; b.box(k * .085 + .05, r * .085 + .05, .4, x, y + .2 + r * .03, z, v.up, o);
  for (let i = 0; i < r; i++) for (let j = 0; j < k; j++) b.cyl(.032, .03, x + (j - (k - 1) / 2) * .085, y + .2 + r * .03 + (i - (r - 1) / 2) * .085 + .06, z + dir * .2, tip, { rx: HP - dir * .3, seg: 8 });
}
const dome = (b, x, y, z, r) => { b.cyl(r * .6, r * .6, x, y + r * .3, z, v2, { seg: 12 }); b.sph(r, x, y + r * 1.25, z, DOME, { seg: r > .15 ? 22 : 12 }); };
const whip = (b, x, y, z, h) => { b.cyl(.016, .06, x, y + .03, z, DOME, { seg: 6 }); b.cyl(.006, h, x, y + h / 2, z, METAL, { seg: 3 }); };
const hands = (b, list, coat, hat) => list.forEach(([x, y, z]) => crew(b, x, y, z, coat, hat));

const FINE = [[-.5, .86, .82, .9, .45], [-.42, .94, .9, .9, .8], [-.2, 1, .98, .93, 1], [.05, 1, .97, .98, 1], [.2, .95, .8, 1.06, .96], [.32, .8, .53, 1.16, .82], [.41, .58, .26, 1.27, .6], [.46, .36, .09, 1.35, .38], [.5, .05, .01, 1.42, .14]];
const start = (b, f, L, B, fb, dr, st = FINE) => { const v = LIV[f], dk = hull(b, L, B, fb, dr, v.hull, { deck: v.deck, edge: v.trim, st }); return [v, dk, fb - .01]; };

/* ------------------------------------------------------------- the ships */
/* Arleigh Burke Flight IIA: tall bridge block with four pale SPY-1 octagons, raked tripod mast, twin black-capped funnels,
   Mk 45 on the long foredeck, twin hangars */
function burke(b, f) {
  const L = 10.6, fb = .6, [v, dk, y0] = start(b, f, L, 1.42, fb, .52);
  foredeck(b, dk, v, 3.62, 1.3, L); gun(b, 0, dk(3.95)[1], 4.0, .33, 1.2, v.up); cells(b, .66, .8, 0, dk(2.98)[1], 2.98, 4, 4, v); rails(b, dk, 3.7, 5.0);
  const A = tier(b, { w: 1.26, d: 4.5, z: -.1, y: y0, h: .42, k: .03, kz: .01, cf: .43, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .25, v.trim);
  const zf = 1.3, C = tier(b, { w: 1.2, d: 1.85, z: zf, y: A.y1, h: .62, k: .08, kz: .07, cf: .44, cb: .4 }, v.up);
  b.sym(s => { face(b, C, s, 1, A.y1 + .33, .5, v.trim, c(0xd8d3c2, .05, .5)); face(b, C, s, -1, A.y1 + .33, .5, v.trim, c(0xd8d3c2, .05, .5)); });
  const D = tier(b, { w: 1.08, d: 1.12, z: zf + .16, y: C.y1, h: .32, k: .04, cf: .24, cb: .1 }, v.up).glaze(C.y1 + .18, .12); D.roof(v.deck).rail([[1, 0], [-1, 0], [0, 1]]);
  b.sym(s => { b.box(.24, .03, .4, s * .62, C.y1 + .03, zf + .34, v.up); b.box(.02, .1, .4, s * .735, C.y1 + .08, zf + .34, v.up); b.cyl(.03, .1, s * .66, C.y1 + .12, zf + .42, v2, { seg: 8 }); });
  b.box(.56, .02, .5, 0, D.y1 + .02, zf + .1, TEAMC); hands(b, [[.62, C.y1 + .04, zf + .28]], 0x2f4d86, 0x24304a);
  for (const s of [1, -1]) A.door(s, 0, 1.2, v.trim).door(s, 0, -1.7, v.trim).ring(s, 0, y0 + .25, 1.0).ladder(s, 0, 1.45);
  C.door(0, -1, 0, v.trim);
  /* illuminators and the tripod mast */
  b.cyl(.13, .05, 0, D.y1 + .16, zf + .42, DOME, { rx: HP - .4, seg: 16 }); b.box(.08, .14, .08, 0, D.y1 + .08, zf + .36, v.trim);
  const mz = zf - .42, my = D.y1 - .1, mh = 2.0, rk = .16, at = q => [0, my + mh * q, mz - rk * mh * q];
  b.tube([at(0), at(1)], .06, v.up, { n: 2, seg: 8 }); b.sym(s => b.tube([[s * .3, my, mz - .42], at(.62)], .042, v.up, { n: 2, seg: 7 }));
  for (const [q, w, d] of [[.3, .42, .34], [.52, .5, .34], [.74, .3, .26]]) { const p = at(q); b.box(w, .03, d, 0, p[1], p[2], v.trim); rail(b, -w / 2, p[2] + d / 2, w / 2, p[2] + d / 2, p[1] + .01, .07); }
  radar(b, 0, at(.3)[1] + .02, mz + .02, .62, v2); yard(b, 0, at(.52)[1] + .06, at(.52)[2], 1.35, v.trim); yard(b, 0, at(.74)[1] + .05, at(.74)[2], .95, v.trim);
  b.cyl(.075, .16, 0, at(.88)[1], at(.88)[2], DOME, { seg: 10 }); b.cyl(.035, .3, 0, at(1)[1] + .12, at(1)[2], v2, { seg: 8 }); whip(b, 0, at(1)[1] + .26, at(1)[2], .3); teamflag(b, .18, at(.52)[1], at(.52)[2] - .1, .5);
  /* stacks, boats, after house */
  stack(b, .1, .66, .66, A.y1, .62, v); stack(b, -1.08, .66, .66, A.y1, .62, v);
  const W = tier(b, { w: .82, d: .5, z: -.5, y: A.y1, h: .26, k: .04 }, v.up); W.roof(v.deck); b.sym(s => rib(b, s * .52, A.y1 + .1, -.5, 1)); dome(b, 0, W.y1, -.5, .1);
  const E = tier(b, { w: .92, d: .72, z: -1.88, y: A.y1, h: .3, k: .06, cf: .1, cb: .1 }, v.up); E.roof(v.deck).rail(); phalanx(b, 0, E.y1, -2.0, -1, v); b.cyl(.12, .05, 0, E.y1 + .18, -1.62, DOME, { rx: HP + .5, seg: 14 }); b.box(.08, .16, .08, 0, E.y1 + .07, -1.62, v.trim);
  canisters(b, .53, A.y1, -1.5, 3); cells(b, .74, .62, 0, dk(-2.65)[1], -2.67, 4, 8, v);
  hangar(b, -3.52, 1.32, .92, y0 - .02, .58, v, 2); pad(b, dk(-4.6)[1] + .02, -4.62, 1.18, 1.18, v, .38);
  slash(b, dk.side, 2.75, fb); number(b, dk.side, 87, 3.5, fb * .62, .3, v); ensign(b, 0, dk(-5.2)[1], -5.24, .5); hands(b, [[-.4, dk(-4.1)[1] + .02, -4.15], [.35, dk(3.4)[1], 3.45]], 0x3a5fa8, 0xd8b43a);
}
/* Type 45: the great white ball on its spire, a black foremast, the slab radar aft, slab sides, a long pad */
function type45(b, f) {
  const L = 10.8, fb = .64, [v, dk, y0] = start(b, f, L, 1.46, fb, .52), BL = c(0x24272a, .3, .55);
  foredeck(b, dk, v, 3.35, 1.3, L); gun(b, 0, dk(3.8)[1], 3.8, .3, 1.1, v.up); cells(b, .8, .8, 0, dk(2.76)[1], 2.76, 6, 8, v); rails(b, dk, 3.4, 5.1);
  const A = tier(b, { w: 1.36, d: 5.0, z: -.2, y: y0, h: .44, k: .03, kz: .01, cf: .25, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .24, v.trim);
  const zb = 1.5, C = tier(b, { w: 1.26, d: 1.4, z: zb, y: A.y1, h: .52, k: .09, cf: .32, cb: .1 }, v.up); C.seam(A.y1 + .26, v.trim);
  const D = tier(b, { w: 1.14, d: .98, z: zb + .1, y: C.y1, h: .33, k: .06, cf: .26, cb: .06 }, v.up).glaze(C.y1 + .18, .13, { side: .85 }); D.roof(v.deck).rail();
  for (const s of [1, -1]) A.door(s, 0, 1.3, v.trim).door(s, 0, -1.2, v.trim).ring(s, 0, y0 + .24, 1.1).ring(s, 0, y0 + .24, -1.42), C.door(s, 0, -.3, v.trim);
  const S1 = tier(b, { w: .68, d: .68, z: zb - .12, y: D.y1, h: 1.35, k: .5, cf: .15, cb: .15 }, v.up); S1.seam(D.y1 + .5, v.trim).seam(D.y1 + .95, v.trim).ladder(0, -1, 0, D.y1, D.y1 + 1.25).vent(0, 1, D.y1 + .3, 0, .16, .2, v.trim);
  b.box(.46, .04, .46, 0, S1.y1 + .01, zb - .12, v.trim); b.cyl(.2, .1, 0, S1.y1 + .07, zb - .12, v.up, { seg: 18 }); ball(b, .37, 0, S1.y1 + .4, zb - .12, DOME); b.torus(.367, .007, 0, S1.y1 + .37, zb - .12, v.trim, { rx: HP, seg: 26 });
  b.sym(s => { b.box(.24, .03, .16, s * .34, D.y1 + .56, zb - .12, v.trim); dome(b, s * .4, D.y1 + .57, zb - .12, .09); });
  b.box(.62, .02, .22, 0, D.y1 + .02, zb + .42, TEAMC); hands(b, [[-.5, A.y1, zb - .85]], 0x2a3f66, 0xeeeeea);
  /* black foremast */
  b.cyl(.06, 1.95, 0, C.y1 + .95, .66, BL, { seg: 8, rt: .5 }); b.sym(s => b.tube([[s * .22, C.y1 - .05, .55], [0, C.y1 + 1.0, .66]], .028, BL, { n: 2, seg: 5 })); yard(b, 0, C.y1 + 1.3, .66, .95, BL); yard(b, 0, C.y1 + 1.62, .66, .6, BL); radar(b, 0, C.y1 + 1.0, .74, .4, BL); teamflag(b, 0, C.y1 + 1.0, .56, .5);
  /* long-range radar on its tower */
  const R = tier(b, { w: .84, d: .92, z: -.02, y: A.y1, h: 1.0, k: .34, kz: .4, cf: .12, cb: .26 }, v.up); R.seam(A.y1 + .5, v.trim).vent(0, -1, A.y1 + .45, 0, .3, .26, v.trim); b.cyl(.12, .08, 0, R.y1 + .04, -.02, v.trim, { seg: 14 });
  b.part('radar', [0, R.y1 + .08, -.02]); b.box(.92, .34, .12, 0, R.y1 + .28, -.02, BL, { rx: -.14, bevel: .03 }); for (let i = 0; i < 5; i++) b.box(.88, .012, .02, 0, R.y1 + .15 + i * .062, .05 - i * .009, v.trim); b.box(.5, .05, .22, 0, R.y1 + .1, -.02, v.trim); b.part('body');
  stack(b, -1.18, .8, .92, A.y1, .56, v, { rake: .16 }); b.sym(s => rib(b, s * .55, A.y1 + .1, -.7, 1.05)); canisters(b, .56, A.y1, -1.85, 4);
  const E = tier(b, { w: .94, d: .56, z: -2.3, y: A.y1, h: .28, k: .06 }, v.up); E.roof(v.deck).rail(); phalanx(b, 0, E.y1, -2.3, -1, v);
  hangar(b, -3.2, 1.38, 1.16, y0 - .02, .62, v); pad(b, dk(-4.6)[1] + .02, -4.6, 1.26, 1.5, v, .46);
  slash(b, dk.side, 2.55, fb); number(b, dk.side, 35, 3.35, fb * .6, .32, v); ensign(b, 0, dk(-5.3)[1], -5.36, .5); hands(b, [[.45, dk(-4)[1] + .02, -3.98], [-.4, dk(3.1)[1], 3.15]], 0x2a3f66, 0xeeeeea);
}
/* Type 26: long bow, tall bridge tower with a square turning radar, an open mission bay full of orange boats, a black lattice mast */
function type26(b, f) {
  const L = 11.2, fb = .68, [v, dk, y0] = start(b, f, L, 1.56, fb, .54), BL = c(0x24272a, .3, .55);
  foredeck(b, dk, v, 3.52, 1.36, L); gun(b, 0, dk(4.0)[1], 4.0, .32, 1.2, v.up); cells(b, .78, .62, 0, dk(3.02)[1], 3.02, 4, 6, v); cells(b, .5, .3, 0, dk(2.42)[1], 2.42, 2, 6, v); rails(b, dk, 3.55, 5.3);
  const A = tier(b, { w: 1.42, d: 5.1, z: -.3, y: y0, h: .47, k: .03, kz: .01, cf: .3, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .25, v.trim);
  const zb = 1.55, C = tier(b, { w: 1.32, d: 1.5, z: zb, y: A.y1, h: .56, k: .07, cf: .3, cb: .12 }, v.up).glaze(A.y1 + .4, .13, { side: .8 }); C.roof(v.deck).rail([[1, 0], [-1, 0], [0, 1]]);
  b.box(.9, .02, .3, 0, C.y1 + .02, zb + .48, TEAMC);
  const M = tier(b, { w: .82, d: .8, z: zb - .16, y: C.y1, h: 1.2, k: .3, cf: .16, cb: .1 }, v.up); M.seam(C.y1 + .4, v.trim).seam(C.y1 + .8, v.trim).vent(0, 1, C.y1 + .22, 0, .3, .2, v.trim).ladder(0, -1, .1);
  b.sym(s => { M.put(s, 0, C.y1 + .62, 0, .3, .26, .03, v2); b.box(.26, .03, .2, s * .44, C.y1 + .5, zb + .02, v.trim); dome(b, s * .47, C.y1 + .51, zb + .02, .1); }); M.put(0, 1, C.y1 + .72, 0, .26, .2, .03, v2);
  b.cyl(.14, .1, 0, M.y1 + .05, zb - .16, v.trim, { seg: 14 }); b.part('radar', [0, M.y1 + .1, zb - .16]); b.box(.72, .4, .2, 0, M.y1 + .32, zb - .16, BL, { bevel: .04 }); b.box(.64, .32, .02, 0, M.y1 + .32, zb - .05, v.lid); b.box(.3, .07, .12, 0, M.y1 + .56, zb - .16, v.trim); b.part('body');
  for (const s of [1, -1]) A.door(s, 0, 1.55, v.trim).door(s, 0, -1.9, v.trim).ring(s, 0, y0 + .24, 1.32), C.door(s, 0, -.35, v.trim);
  /* mission bay: doors rolled up on both sides, boats and stores inside */
  const Y = tier(b, { w: 1.3, d: 1.9, z: -.35, y: A.y1, h: .6, k: .04, cf: .08, cb: .08 }, v.up); Y.roof(v.deck).rail();
  b.sym(s => { Y.put(s, 0, A.y1 + .26, .05, 1.42, .44, .02, SOOT); Y.put(s, 0, A.y1 + .5, .05, 1.5, .05, .05, v.trim); rib(b, s * .6, A.y1 + .13, -.02, .72); rib(b, s * .6, A.y1 + .13, -.62, .72, c(0x3a4046, 0, .8)); });
  for (const z of [.05, -.75]) b.box(.9, .012, .02, 0, Y.y1 + .022, z, LINE); b.box(.34, .09, .3, .2, Y.y1 + .055, -.62, v.trim, { bevel: .02 }); b.cyl(.1, .06, -.26, Y.y1 + .04, -.2, v.trim, { seg: 12 });
  lattice(b, 0, A.y1 + .05, -1.62, .27, .1, 1.55, BL, { n: 5, r: .026 }); yard(b, 0, A.y1 + 1.3, -1.62, .95, BL); yard(b, 0, A.y1 + 1.52, -1.62, .6, BL); dome(b, 0, A.y1 + 1.6, -1.62, .1); teamflag(b, .1, A.y1 + 1.0, -1.8, .5);
  stack(b, -2.3, .62, .6, A.y1, .56, v, { rake: .14 }); canisters(b, .58, A.y1, -2.35, 4);
  hangar(b, -3.32, 1.42, 1.14, y0 - .02, .64, v); pad(b, dk(-4.7)[1] + .02, -4.74, 1.32, 1.56, v, .48); phalanx(b, -.45, y0 + .62, -3.0, -1, v); phalanx(b, .45, y0 + .62, -3.0, -1, v);
  slash(b, dk.side, 2.7, fb); number(b, dk.side, 88, 3.55, fb * .6, .33, v); ensign(b, 0, dk(-5.5)[1], -5.54, .5); hands(b, [[.5, dk(-4.1)[1] + .02, -4.1], [-.42, dk(3.3)[1], 3.32]], 0x2a3f66, 0xeeeeea);
}
/* Type 055: very long and near white, a tower of dark square radar faces, 112 cells, red trim */
function renhai(b, f) {
  const L = 12, fb = .62, [v, dk, y0] = start(b, f, L, 1.46, fb, .52, FINE.map((s, i) => (i > 3 ? [s[0], s[1], s[2], 1 + (s[3] - 1) * .85, s[4]] : s))), P = c(0x2f3b42, .25, .4);
  foredeck(b, dk, v, 4.28, 1.26, L); gun(b, 0, dk(4.7)[1], 4.72, .33, 1.25, v.up); cells(b, .92, 1.2, 0, dk(3.45)[1], 3.45, 8, 8, v); rails(b, dk, 4.2, 5.85);
  const zf = 1.85, A = tier(b, { w: 1.4, d: 2.5, z: zf, y: y0, h: .54, k: .05, cf: .38, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .27, v.trim);
  const C = tier(b, { w: 1.26, d: 1.8, z: zf + .12, y: A.y1, h: .5, k: .1, cf: .42, cb: .12 }, v.up).glaze(A.y1 + .33, .13, { side: .6 }); C.roof(v.deck).rail();
  const D = tier(b, { w: .98, d: 1.12, z: zf, y: C.y1, h: .7, k: .14, cf: .3, cb: .26 }, v.up), E = tier(b, { w: .74, d: .84, z: zf, y: D.y1, h: 1.0, k: .4, cf: .18, cb: .16 }, v.up);
  b.sym(s => { face(b, D, s, 1, C.y1 + .36, .5, v.trim, P); face(b, D, s, -1, C.y1 + .36, .5, v.trim, P); face(b, E, s, 1, D.y1 + .42, .3, v.trim, P); face(b, E, s, -1, D.y1 + .42, .3, v.trim, P); }); E.seam(D.y1 + .78, RED);
  b.sym(s => { b.box(.2, .03, .16, s * .34, D.y1 + .5, zf, v.trim); dome(b, s * .39, D.y1 + .51, zf, .09); });
  b.box(.5, .04, .54, 0, E.y1 + .01, zf, v.trim); b.part('radar', [0, E.y1 + .04, zf]); b.cyl(.14, .1, 0, E.y1 + .08, zf, v.trim, { seg: 14 }); b.box(.62, .16, .08, 0, E.y1 + .22, zf, P, { bevel: .02 }); b.part('body'); whip(b, .2, E.y1 + .02, zf - .2, .6); whip(b, -.2, E.y1 + .02, zf - .2, .6); teamflag(b, 0, E.y1, zf - .26, .55);
  b.box(.8, .02, .2, 0, C.y1 + .02, zf + .78, TEAMC); goalkeeper(b, 0, A.y1, zf + 1.08, 1, v);
  for (const s of [1, -1]) A.door(s, 0, .2, v.trim).door(s, 0, -.7, v.trim).ring(s, 0, y0 + .28, -.1), C.door(s, 0, -.5, v.trim);
  const W = tier(b, { w: 1.34, d: 3.1, z: -.75, y: y0, h: .42, k: .03, kz: .01 }, v.up); W.roof(v.deck); b.sym(s => bay(b, W, s, y0 + .07, .32, .95, .92, v, ORANGE)); for (const s of [1, -1]) W.door(s, 0, -.2, v.trim).ring(s, 0, y0 + .26, -.4);
  const Q = tier(b, { w: 1.04, d: 1.4, z: -.95, y: W.y1, h: .36, k: .07, cf: .14, cb: .14 }, v.up); Q.roof(v.deck).rail(); stack(b, -1.0, .72, .98, Q.y1, .56, v, { rake: .14 }); b.sym(s => { for (let i = 0; i < 2; i++) b.cyl(.06, .56, s * (.24 + i * .14), W.y1 + .16, .3, v.lid, { rx: HP - .28, ry: s * .5, seg: 10 }); }); canisters(b, .57, W.y1, -1.95, 4);
  cells(b, .92, .8, 0, dk(-2.72)[1], -2.75, 6, 8, v);
  const H = hangar(b, -3.82, 1.38, 1.14, y0 - .02, .64, v, 2, { tz: -.32 }); rack(b, 0, H.y1 + .02, -3.52, -1, 3, 6, v, RED);
  pad(b, dk(-5.1)[1] + .02, -5.16, 1.3, 1.5, v, .47); slash(b, dk.side, 3.15, fb, .4); number(b, dk.side, 101, 4.1, fb * .6, .32, v); ensign(b, 0, dk(-5.9)[1], -5.94, .5); hands(b, [[.5, dk(-4.6)[1] + .02, -4.55], [-.45, dk(4)[1], 4.05]], 0x35527e, 0xeeeeea);
}
/* Type 052D: smaller, a bare pole mast with a ball, one fat funnel and the big comb antenna standing over the hangar */
function type052d(b, f) {
  const L = 9.4, fb = .56, [v, dk, y0] = start(b, f, L, 1.24, fb, .46), P = c(0x2f3b42, .25, .4);
  foredeck(b, dk, v, 3.12, 1.08, L); gun(b, 0, dk(3.5)[1], 3.5, .29, 1.05, v.up); cells(b, .72, .72, 0, dk(2.55)[1], 2.52, 4, 8, v); rails(b, dk, 3.0, 4.6);
  const zf = 1.25, A = tier(b, { w: 1.14, d: 1.9, z: zf, y: y0, h: .46, k: .05, cf: .32, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .24, v.trim);
  const C = tier(b, { w: 1.04, d: 1.42, z: zf + .06, y: A.y1, h: .66, k: .1, cf: .38, cb: .34 }, v.up); C.glaze(A.y1 + .52, .1, { back: .5 }); C.roof(v.deck).rail();
  b.sym(s => { face(b, C, s, 1, A.y1 + .24, .42, v.trim, P); face(b, C, s, -1, A.y1 + .3, .42, v.trim, P); });
  b.box(.6, .02, .32, 0, C.y1 + .02, zf + .32, TEAMC); const D = tier(b, { w: .5, d: .5, z: zf - .2, y: C.y1, h: .3, k: .1 }, v.up); D.roof(v.deck);
  b.cyl(.065, 1.35, 0, D.y1 + .66, zf - .24, v.up, { seg: 10, rt: .55 }); b.sym(s => b.tube([[s * .22, C.y1, zf - .5], [0, D.y1 + .75, zf - .26]], .03, v.up, { n: 2, seg: 6 })); for (const q of [.42, .8]) { b.box(.36, .03, .3, 0, D.y1 + q, zf - .22, v.trim); yard(b, 0, D.y1 + q + .08, zf - .24, 1.25 - q * .6, v.trim); }
  radar(b, 0, D.y1 + .44, zf - .02, .4, P); dome(b, 0, D.y1 + 1.3, zf - .24, .15); teamflag(b, .12, D.y1 + .8, zf - .36, .5); b.cyl(.11, .05, 0, C.y1 + .2, zf + .1, DOME, { rx: HP - .4, seg: 14 }); b.box(.07, .16, .07, 0, C.y1 + .1, zf + .05, v.trim);
  for (const s of [1, -1]) A.door(s, 0, -.4, v.trim).ring(s, 0, y0 + .25, -.15);
  const W = tier(b, { w: 1.18, d: 2.5, z: -.9, y: y0, h: .38, k: .03, kz: .01 }, v.up); W.roof(v.deck); b.sym(s => bay(b, W, s, y0 + .05, .3, .72, .8, v, ORANGE)); for (const s of [1, -1]) W.door(s, 0, -.5, v.trim);
  stack(b, -.72, .72, 1.05, W.y1, .66, v, { rake: .16 }); b.sym(s => { for (let i = 0; i < 2; i++) b.cyl(.055, .5, s * (.2 + i * .13), W.y1 + .14, .16, v.lid, { rx: HP - .28, ry: s * .5, seg: 10 }); }); canisters(b, .48, W.y1, -1.75, 3);
  cells(b, .72, .56, 0, dk(-2.42)[1], -2.45, 4, 8, v);
  const H = hangar(b, -3.24, 1.16, .92, y0 - .02, .58, v, 1, { tz: -.27 }); rack(b, .3, H.y1 + .02, -2.98, -1, 3, 4, v, RED);
  /* metre-wave comb */
  b.cyl(.05, .5, -.2, H.y1 + .25, -2.98, v.trim, { seg: 8 }); b.box(1.0, .03, .03, -.2, H.y1 + .56, -2.98, v.trim); b.box(1.0, .03, .03, -.2, H.y1 + .86, -2.98, v.trim); for (let i = 0; i < 7; i++) { const x = -.65 + i * .15; b.box(.016, .36, .016, x, H.y1 + .71, -2.98, v.trim); for (const q of [.56, .71, .86]) b.box(.014, .014, .34, x, H.y1 + q, -2.86, v2); } b.part('body');
  pad(b, dk(-4.1)[1] + .02, -4.18, 1.08, .94, v, .34); slash(b, dk.side, 2.3, fb, .32); number(b, dk.side, 172, 3.05, fb * .6, .28, v); ensign(b, 0, dk(-4.6)[1], -4.66, .46); hands(b, [[.42, dk(-3.8)[1] + .02, -3.8]], 0x35527e, 0xeeeeea);
}
/* Admiral Gorshkov: red-lead decks, a pyramid carrying four big flat faces under a squat grey dome, cruise-missile block forward */
function gorshkov(b, f) {
  const L = 10.4, fb = .62, [v, dk, y0] = start(b, f, L, 1.42, fb, .5), P = c(0x39433f, .2, .45), GD = c(0xb9bfb6, .02, .55);
  foredeck(b, dk, v, 3.62, 1.2, L); gun(b, 0, dk(3.95)[1], 3.98, .33, 1.15, v.up); rails(b, dk, 3.3, 4.95);
  cells(b, .78, .55, 0, dk(3.12)[1], 3.12, 4, 8, v); const K = tier(b, { w: .98, d: 1.0, z: 2.25, y: dk(2.25)[1] - .02, h: .24, k: .06, cf: .1, cb: .04 }, v.up); cells(b, .74, .74, 0, K.y1, 2.25, 2, 8, v);
  const zf = .95, A = tier(b, { w: 1.34, d: 3.9, z: -.2, y: y0, h: .44, k: .04, kz: .01, cf: .5, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .25, v.trim);
  const C = tier(b, { w: 1.24, d: 1.7, z: zf, y: A.y1, h: .56, k: .16, cf: .46, cb: .16 }, v.up).glaze(A.y1 + .38, .12, { side: .7 }); C.roof(v.deck).rail();
  const M = tier(b, { w: .98, d: 1.0, z: zf - .1, y: C.y1, h: .95, k: .42, cf: .3, cb: .3 }, v.up); b.sym(s => { face(b, M, s, 1, C.y1 + .42, .48, v.trim, P); face(b, M, s, -1, C.y1 + .42, .48, v.trim, P); }); M.seam(C.y1 + .8, v.trim);
  b.cyl(.3, .08, 0, M.y1 + .03, zf - .1, v.trim, { seg: 18 }); ball(b, .31, 0, M.y1 + .22, zf - .1, GD, .82); b.cyl(.31, .05, 0, M.y1 + .16, zf - .1, v.up, { seg: 24 }); whip(b, 0, M.y1 + .46, zf - .1, .5);
  b.sym(s => { b.box(.2, .03, .2, s * .42, C.y1 + .4, zf - .1, v.trim); b.sph(.1, s * .46, C.y1 + .5, zf - .1, GD, { seg: 12 }); }); b.box(.7, .02, .2, 0, C.y1 + .02, zf + .52, TEAMC);
  for (const s of [1, -1]) A.door(s, 0, .9, v.trim).door(s, 0, -1.5, v.trim).ring(s, 0, y0 + .25, .68), C.door(s, 0, -.3, v.trim); b.sym(s => bay(b, A, s, y0 + .06, .34, -.25, .95, v, ORANGE));
  /* after mast, funnel, gun-missile mounts */
  b.cyl(.05, 1.3, 0, A.y1 + .65, -.3, v.trim, { seg: 8, rt: .5 }); b.sym(s => b.tube([[s * .22, A.y1, -.45], [0, A.y1 + .8, -.3]], .028, v.trim, { n: 2, seg: 5 })); yard(b, 0, A.y1 + .85, -.3, 1.0, v.trim); yard(b, 0, A.y1 + 1.1, -.3, .6, v.trim); teamflag(b, .1, A.y1 + .8, -.42, .5);
  stack(b, -1.0, .7, .9, A.y1, .5, v, { rake: .12, cap: c(0x1d1f1f, .1, .75) });
  b.sym(s => { const x = s * .44, z = -1.86, y = A.y1; b.cyl(.13, .1, x, y + .05, z, v.trim, { seg: 14 }); b.box(.26, .22, .28, x, y + .22, z, v.up, { bevel: .05 }); b.sph(.08, x, y + .38, z, GD, { seg: 12 }); b.sym(q => { b.cyl(.03, .4, x + q * .1, y + .2, z - .3, METAL, { rx: HP, seg: 8 }); b.box(.07, .09, .3, x + q * .18, y + .3, z - .04, v2); }); });
  hangar(b, -2.88, 1.34, 1.14, y0 - .02, .6, v); pad(b, dk(-4.2)[1] + .02, -4.26, 1.22, 1.44, v, .44);
  slash(b, dk.side, 2.25, fb, .38); number(b, dk.side, 454, 3.15, fb * .6, .31, v); ensign(b, 0, dk(-5.1)[1], -5.14, .5); hands(b, [[.45, dk(-3.7)[1] + .02, -3.7], [-.4, dk(3.5)[1], 3.45]], 0x26303c, 0xc8742a);
}
/* Choe Hyon: dark slate with green decks, a slab tower with square radar faces, a second lattice mast, ballistic-missile
   boxes aft of the funnel and a very broad pad */
function choe(b, f) {
  const L = 11, fb = .62, [v, dk, y0] = start(b, f, L, 1.52, fb, .5, FINE.map(s => (s[0] < -.3 ? [s[0], s[1] + .06, s[2] + .06, s[3], s[4]] : s))), P = c(0xa9b4ba, .1, .5), CAN = c(0x8d9a86, .1, .55);
  foredeck(b, dk, v, 3.78, 1.3, L); gun(b, 0, dk(4.15)[1], 4.18, .3, 1.1, v.up); cells(b, .84, .95, 0, dk(3.1)[1], 3.1, 4, 8, v); rails(b, dk, 3.6, 5.2);
  const zf = 1.7, A = tier(b, { w: 1.42, d: 4.7, z: .0, y: y0, h: .43, k: .03, kz: .01, cf: .3, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .24, v.trim);
  const C = tier(b, { w: 1.3, d: 1.36, z: zf, y: A.y1, h: .54, k: .06, cf: .28, cb: .1 }, v.up).glaze(A.y1 + .37, .13, { side: .75 }); C.roof(v.deck).rail([[1, 0], [-1, 0], [0, 1]]);
  const M = tier(b, { w: .84, d: .84, z: zf - .1, y: C.y1, h: 1.25, k: .2, cf: .22, cb: .22 }, v.up); M.seam(C.y1 + .3, v.trim).seam(C.y1 + .98, v.trim).ladder(0, -1, 0);
  b.sym(s => { for (const q of [1, -1]) { M.put(s, q, C.y1 + .64, 0, .34, .52, .05, v.trim); M.put(s, q, C.y1 + .64, 0, .28, .46, .065, P); } });
  b.box(.76, .04, .76, 0, M.y1 + .02, zf - .1, v.trim); radar(b, 0, M.y1 + .06, zf + .12, .72, P); b.cyl(.05, .85, 0, M.y1 + .42, zf - .3, v.trim, { seg: 8, rt: .5 }); yard(b, 0, M.y1 + .5, zf - .3, .85, v.trim); teamflag(b, 0, M.y1 + .5, zf - .4, .55); b.box(.86, .02, .26, 0, C.y1 + .02, zf + .46, TEAMC);
  for (const s of [1, -1]) A.door(s, 0, 1.3, v.trim).door(s, 0, -.6, v.trim).door(s, 0, -1.9, v.trim).ring(s, 0, y0 + .25, 1.08);
  lattice(b, 0, A.y1, .35, .27, .13, 1.1, v.trim, { n: 4, r: .026 }); dome(b, 0, A.y1 + 1.12, .35, .16); yard(b, 0, A.y1 + .85, .35, .9, v.trim);
  stack(b, -.4, .66, .72, A.y1, .46, v, { rake: .1 }); b.sym(s => rib(b, s * .56, A.y1 + .1, -.25, .95));
  /* big inclined launch boxes, then flush cells */
  for (let i = 0; i < 2; i++) b.sym(s => { const z = -1.05 - i * .36, y = A.y1 + .2; b.box(.46, .24, .28, s * .33, y, z, CAN, { rz: s * .22, bevel: .02 }); b.sym(q => b.cyl(.085, .03, s * .33 + s * .23, y + s * .05 * s, z + q * .066, RED, { rz: HP + s * .22, seg: 12 })); b.box(.3, .16, .05, s * .3, A.y1 + .07, z, v.trim); });
  cells(b, .92, .62, 0, A.y1 + .01, -1.88, 4, 8, v);
  const H = hangar(b, -2.98, 1.42, 1.14, y0 - .02, .58, v, 1, { tz: -.3 }); phalanx(b, 0, H.y1 + .02, -2.7, -1, { ...v, up: v.trim });
  pad(b, dk(-4.4)[1] + .02, -4.46, 1.4, 1.74, v, .52); slash(b, dk.side, 2.75, fb, .38); number(b, dk.side, 51, 3.6, fb * .6, .34, v); ensign(b, 0, dk(-5.4)[1], -5.44, .5); hands(b, [[.5, dk(-3.8)[1] + .02, -3.8], [-.42, dk(3.6)[1], 3.6]], 0x8f8b6a, 0xeeeeea);
}
/* Buyan-M: short and broad, red decks, a stubby 100 mm gun, eight big cells behind the bridge and twin after guns */
function buyan(b, f) {
  const L = 6.8, fb = .48, [v, dk, y0] = start(b, f, L, 1.42, fb, .36, [[-.5, .9, .86, .96, .5], [-.3, 1, .97, .96, .85], [0, 1, .96, 1, 1], [.2, .93, .76, 1.08, .95], [.34, .7, .44, 1.2, .75], [.44, .42, .15, 1.32, .45], [.5, .05, .02, 1.4, .12]]), GD = c(0xb9bfb6, .02, .55);
  foredeck(b, dk, v, 2.02, 1.12, L); gun(b, 0, dk(2.25)[1], 2.2, .32, .9, v.up); rails(b, dk, 1.7, 3.2); rails(b, dk, -3.35, -1.7);
  const A = tier(b, { w: 1.24, d: 3.3, z: -.1, y: y0, h: .46, k: .06, kz: .02, cf: .42, cb: .14 }, v.up); A.roof(v.deck).seam(y0 + .26, v.trim);
  const C = tier(b, { w: 1.06, d: 1.1, z: .72, y: A.y1, h: .42, k: .12, cf: .34, cb: .1 }, v.up).glaze(A.y1 + .26, .13, { side: .8 }); C.roof(v.deck).rail(); b.box(.6, .02, .3, 0, C.y1 + .02, .88, TEAMC);
  const M = tier(b, { w: .5, d: .5, z: .42, y: C.y1, h: .72, k: .4, cf: .1, cb: .1 }, v.up); M.seam(C.y1 + .36, v.trim); b.box(.36, .03, .36, 0, M.y1 + .01, .42, v.trim); radar(b, 0, M.y1 + .03, .42, .56, v2); b.sph(.12, 0, C.y1 + .16, .98, GD, { seg: 14 }); yard(b, 0, C.y1 + .55, .34, .8, v.trim); b.cyl(.03, .6, 0, M.y1 + .32, .28, v.trim, { seg: 6, rt: .5 }); teamflag(b, 0, M.y1 + .2, .2, .46);
  for (const s of [1, -1]) A.door(s, 0, .55, v.trim).door(s, 0, -.9, v.trim).ring(s, 0, y0 + .26, .3);
  const K = tier(b, { w: .96, d: .84, z: -.42, y: A.y1, h: .16, k: .05 }, v.up); cells(b, .74, .62, 0, K.y1, -.42, 2, 4, v); b.sym(s => b.box(.02, .05, .7, s * .475, K.y1 - .08, -.42, RED));
  stack(b, -1.12, .5, .4, A.y1, .34, v, { rake: .06 }); canisters(b, .5, A.y1, -1.2, 3); b.sym(s => rib(b, s * .3, dk(-2.9)[1] + .12, -2.95, .85));
  b.sym(s => { const z = -1.95, y = y0 + .02, x = s * .36; b.cyl(.17, .1, x, y + .05, z, v.trim, { seg: 14 }); b.sph(.17, x, y + .12, z, v.up, { half: 1, seg: 14 }); b.cyl(.045, .4, x, y + .17, z - .26, METAL, { rx: HP, seg: 8 }); });
  slash(b, dk.side, 1.05, fb, .32); number(b, dk.side, 562, 1.85, fb * .62, .27, v); ensign(b, 0, dk(-3.3)[1], -3.34, .46); hands(b, [[-.3, dk(-2.4)[1], -2.4]], 0x26303c, 0xc8742a);
  b.meta.muzzle = [0, K.y1 + .1, -.42];
}

export { LIV, tier, face, plate, number, slash, foredeck, bollards, cells, pad, rib, canisters, dome, ball, whip, stack };
export const WARSHIPS = { burke, type45, type26, renhai, type052d, gorshkov, choe, buyan };
