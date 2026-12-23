/* Landing craft: second-generation models, drawn in place of the ones of the same name in naval.js.
   +z is the bow, y = 0 the waterline. */
import { HP, PI, TAU } from '../util.js';
import { hull, ensign, crew, yard, rail, rails, radar } from './naval.js';
import { dhow } from './dhows.js';
import { LIV, tier, number, canisters, ball, whip } from './warships.js';

const METAL = 'm', TEAMC = 't', BLACK = 'k', GLASS = 'g';
const c = (hex, metal = .1, rough = .6) => [hex, 0, 0, metal, 0, rough];
const LINE = c(0xe9e6da, 0, .6), YEL = c(0xe0b22e, 0, .55), RED = c(0xb8321f, 0, .55), ORANGE = c(0xe0642a, 0, .6), DOME = c(0xe9e8e2, .02, .5), SOOT = c(0x17191b, .1, .75), DARK = c(0x33383c, .2, .6), RUB = c(0x26282a, 0, .88), RUB2 = c(0x313437, 0, .85);
const WOODC = c(0x8a5f38, 0, .88), WOOD2 = c(0x5e4229, 0, .9), BAG = c(0xb09a72, 0, .95), OLIVE = c(0x56603e, .05, .75);

/* ramp hinged at (y, z), raised by `a`; ribs on the inside, a team band across its lip */
function ramp(b, w, len, y, z, a, dir, col, face) {
  const at = (u, t) => [y + Math.sin(a) * u + Math.cos(a) * t, z + dir * (Math.cos(a) * u - Math.sin(a) * t)], rx = -dir * a, [cy, cz] = at(len / 2, 0); b.box(w, .06, len, 0, cy, cz, col, { rx, bevel: .014 });
  const [fy, fz] = at(len / 2, .032); b.box(w * .9, .012, len * .92, 0, fy, fz, face, { rx }); for (let i = 1; i < 7; i++) { const [ry, rz] = at(len * i / 7, .042); b.box(w * .84, .014, .02, 0, ry, rz, col, { rx }); }
  const [ty, tz] = at(len * .93, .046); b.box(w * .8, .012, .06, 0, ty, tz, TEAMC, { rx });
}
function mg(b, x, y, z, h, v) {
  b.part('turret', [x, y, z]); b.cyl(.09, .03, x, y + .015, z, v.trim, { seg: 12 }); b.cyl(.022, h, x, y + h / 2, z, METAL, { seg: 6 }); b.box(.055, .065, .26, x, y + h + .03, z + .02, SOOT); b.sym(s => b.box(.1, .17, .014, x + s * .07, y + h + .05, z + .12, v.up, { ry: s * .35 })); b.box(.08, .08, .11, x + .07, y + h + .01, z, OLIVE);
  b.part('barrel', [x, y + h + .04, z + .14], 'turret'); b.cyl(.014, .3, x, y + h + .04, z + .28, METAL, { rx: HP, seg: 6 }); b.meta.muzzle = [x, y + h + .04, z + .44]; b.part('body');
}
const hands = (b, list, coat, hat) => list.forEach(([x, y, z]) => crew(b, x, y, z, coat, hat));

/* Hovercraft: round rubber skirt over a row of fingers, open deck between two side houses (or one troop cabin across the
   beam for the Kongbang), shrouded propellers and rudders aft */
function lcac(b, f, o) {
  const v = LIV[f], kb = o.kind === 'kongbang', yy = o.kind === 'yuyi', L = kb ? 4.3 : 4.9, B = kb ? 2.2 : 2.62, dk = .46, hb = B / 2 - .13;
  const ov = (dx, e = 5.5, n = 40) => Array.from({ length: n }, (_, i) => { const t = (i + .5) / n * TAU, C = Math.cos(t), D = Math.sin(t), k = (Math.abs(C) ** e + Math.abs(D) ** e) ** (-1 / e), zz = D * k * (L / 2 - dx), nose = zz > 0 ? 1 - .1 * (zz / (L / 2)) ** 4 : 1; return [C * k * (B / 2 - dx) * nose, zz]; });
  b.loft([[-.03, .1], [.04, .05], [.16, .015], [.27, 0], [.37, .03], [.44, .1], [.46, .14]].map(([at, dx]) => ({ at, pts: ov(dx) })), 0, 0, 0, RUB, { axis: 'y', crease: 1.1 });
  const fg = ov(.035, 5.5, 72); fg.forEach(([x, z], i) => b.cyl(.045, .2, x, .07, z, i % 2 ? RUB : RUB2, { seg: 6 }));
  b.loft([[.44, .12], [.475, .13]].map(([at, dx]) => ({ at, pts: ov(dx) })), 0, 0, 0, v.trim, { axis: 'y', crease: .6 }); b.loft([[.47, .16], [.483, .16]].map(([at, dx]) => ({ at, pts: ov(dx) })), 0, 0, 0, v.deck, { axis: 'y', crease: .6 });
  /* propellers */
  const R = kb ? .36 : .42, fx = hb - R - .02, fy = dk + .16 + R, fz = -L / 2 + .4;
  b.sym(s => {
    const x = s * fx; b.lathe([[R * .84, 0], [R * .95, -.01], [R, .05], [R * 1.01, .2], [R * .96, .32], [R * .84, .34], [R * .81, .16], [R * .84, 0]], x, fy, fz, v.up, { seg: 26 }); b.torus(R * .93, .022, x, fy, fz + .33, TEAMC, { seg: 26 });
    b.lathe([[.001, 0], [R * .16, .03], [R * .18, .22], [R * .1, .38], [.001, .42]], x, fy, fz + .02, v.trim, { seg: 10 }); for (let k = 0; k < 6; k++) { const a = k * TAU / 6 + .3; b.box(R * .68, R * .2, .016, x + Math.cos(a) * R * .47, fy + Math.sin(a) * R * .47, fz + .24, k % 2 ? SOOT : DARK, { rz: a, rx: .0 }); } for (let k = 0; k < 3; k++) { const a = -HP + k * TAU / 3; b.box(R * .84, .035, .05, x + Math.cos(a) * R * .42, fy + Math.sin(a) * R * .42, fz + .08, v.trim, { rz: a }); }
    b.ext([[-.2, 0], [.36, 0], [.24, .28], [-.08, .28]], .16, x, dk, fz + .08, v.up, { bevel: .02 }); for (const r of [-1, 1]) b.box(.026, R * 1.78, .2, x + r * R * .4, fy, fz - .14, r * s > 0 ? v.trim : v.up, { ry: .1 });
    b.box(.36, .16, .7, s * (hb - .22), dk + .08, fz + .55, v.up, { bevel: .03 });
  });
  b.box(fx * 2, .03, .06, 0, fy + R * 1.0, fz + .12, v.trim);
  if (kb) {
    /* troop cabin: rounded shoulders, a line of ports, doors in the bow, fan intakes on the roof */
    const z0 = -L / 2 + 1.12, z1 = L / 2 - .5, hz = (z0 + z1) / 2, w = hb * 2 - .16; const T = tier(b, { w, d: z1 - z0, z: hz, y: dk, h: .4, k: .15, kz: .08, cf: .44, cb: .16 }, v.up); T.roof(v.deck).seam(dk + .16, v.trim);
    for (const s of [1, -1]) { for (let i = 0; i < 6; i++) T.put(s, 0, dk + .27, -.75 + i * .27, .14, .08, .022, GLASS); T.door(s, 0, -.98, v.trim); } T.put(0, 1, dk + .19, 0, .6, .3, .03, v.trim); b.sym(s => T.put(0, 1, dk + .19, s * .145, .27, .26, .045, v.lid)); T.put(0, 1, dk + .19, 0, .012, .28, .055, SOOT);
    const P = tier(b, { w: .82, d: .74, z: z1 - .72, y: T.y1, h: .28, k: .12, cf: .2, cb: .06 }, v.up).glaze(T.y1 + .16, .12, { side: .8, pane: .14 }); P.roof(v.trim); radar(b, 0, P.y1 + .02, P.z1 - .14, .4, DARK); b.sym(s => whip(b, s * .3, P.y1, P.z1 - .28, .5));
    for (const zz of [hz - .1, hz - .72]) { b.cyl(.27, .07, 0, T.y1 + .035, zz, v.trim, { seg: 20 }); b.cyl(.22, .02, 0, T.y1 + .07, zz, SOOT, { seg: 20 }); for (let k = 0; k < 4; k++) b.box(.44, .012, .02, 0, T.y1 + .085, zz, v.trim, { ry: k * PI / 4 }); } b.sym(s => b.box(.3, .014, .9, s * .55, T.y1 + .022, hz - .42, TEAMC));
    mg(b, 0, P.y1 + .02, P.z1 + .12, .13, v); hands(b, [[-.5, T.y1 + .02, z1 - .7], [.52, T.y1 + .02, z1 - .95]], 0x4c5a3a, 0x3a4630); number(b, () => w / 2 - .02, 5, z0 + .5, dk + .13, .18, v); ensign(b, 0, T.y1, z0 + .2, .45); return;
  }
  const sw = .5, sx = hb - sw / 2 - .03, cw = (sx - sw / 2) * 2, z0 = -L / 2 + 1.12, z1 = L / 2 - .46, hz = (z0 + z1) / 2, cs = yy ? -1 : 1;
  /* cargo deck: treadway lines, tie-downs and a team arrow pointing at the ramp */
  b.box(cw, .012, L - 1.5, 0, dk + .03, .12, v.pad); b.sym(s => { b.box(.03, .008, L - 1.6, s * (cw / 2 - .06), dk + .04, .12, YEL); for (let i = 0; i < 9; i++) for (const q of [.16, .36]) b.box(.04, .008, .04, s * q, dk + .038, -1.2 + i * .36, METAL); b.box(.14, .01, .62, s * .19, dk + .04, 1.0, TEAMC, { ry: -s * .7 }); b.box(.14, .01, .62, s * .19, dk + .04, .66, TEAMC, { ry: -s * .7 }); });
  ramp(b, cw + .02, .74, dk, L / 2 - .3, 1.02, 1, v.up, v.pad); ramp(b, fx * 2 - R * 2 - .06, .5, dk, -L / 2 + .36, 1.2, -1, v.up, v.pad);
  for (const s of [1, -1]) {
    const T = tier(b, { w: sw, d: z1 - z0, z: hz, y: dk + .01, h: .38, k: .05, kz: .02, cf: .1, cb: .06, x: s * sx }, v.up); T.roof(v.deck).seam(dk + .24, v.trim).rail([[s, 0]]);
    T.vent(s, 0, dk + .16, -.55, .5, .16, v.trim).vent(s, 0, dk + .16, .1, .4, .16, v.trim).door(s, 0, .62, v.trim).door(-s, 0, -.4, v.trim).ladder(-s, 0, .3); b.cyl(.17, .05, s * sx, T.y1 + .035, hz - .3, v.trim, { seg: 18 }); b.cyl(.135, .02, s * sx, T.y1 + .06, hz - .3, SOOT, { seg: 18 }); for (let k = 0; k < 3; k++) b.box(.27, .012, .016, s * sx, T.y1 + .072, hz - .3, v.trim, { ry: k * PI / 3 });
    for (const q of [-.1, .1]) { b.cyl(.07, .12, s * sx + q, T.y1 + .06, z0 + .28, METAL, { seg: 10 }); b.cyl(.05, .014, s * sx + q, T.y1 + .122, z0 + .28, SOOT, { seg: 10 }); } b.box(.3, .014, .34, s * sx, T.y1 + .024, hz - .72, TEAMC);
    const tall = yy || s === cs, P = tier(b, { w: sw - .03, d: tall ? .74 : .5, z: z1 - .5, y: T.y1, h: tall ? .31 : .2, k: .1, kz: .14, cf: .1, cb: .04, x: s * sx }, v.up).glaze(T.y1 + (tall ? .19 : .11), tall ? .13 : .08, { side: .82, pane: .12 }); P.roof(v.trim, .02);
    if (s === cs) { radar(b, P.x, P.y1 + .02, P.z1 - .06, .4, DARK); b.cyl(.02, .42, P.x, P.y1 + .2, P.z1 - .26, v.up, { seg: 6 }); yard(b, P.x, P.y1 + .36, P.z1 - .26, .34, v.trim); ball(b, .1, P.x + .12, T.y1 + .1, z1 - 1.05, DOME); ensign(b, P.x, P.y1 + .14, P.z1 - .3, .42); } else mg(b, P.x, P.y1 + .02, P.z1, .13, v);
    whip(b, P.x - .16, P.y1, P.z1 - .2, .55);
    /* bow thruster nozzle */
    b.cyl(.1, .14, s * sx, T.y1 + .08, z1 - 1.15, v.trim, { seg: 12 }); b.lathe([[.1, -.12], [.12, 0], [.09, .16]], s * sx, T.y1 + .2, z1 - 1.15, v.up, { seg: 12 }); b.cyl(.085, .012, s * sx, T.y1 + .2, z1 - .99, SOOT, { rx: HP, seg: 12 }); canisters(b, s * sx, T.y1, hz + .12, 1);
    number(b, () => sx + sw / 2 - .005, o.num || 91, z0 + .62, dk + .3, .17, v);
  }
  hands(b, [[-.36, dk + .04, 1.35], [.4, dk + .04, -.8]], f === 'coalition' ? 0x6e6a4a : 0x5a6e80, 0xe0b22e);
}

/* Displacement craft. LCU Mk10: scow bow, drive-through deck, tall narrow bridge to starboard. Dyugon: finer bow, red deck,
   two-deck house across the stern. o.wood: a cargo dhow with a ramp cut into her stem */
function lcu(b, f, o) {
  const wood = o.wood, dy = o.kind === 'dyugon', L = dy ? 5.3 : 5.0, B = wood ? 1.6 : 1.5, fb = wood ? .32 : .29, bh = wood ? .22 : .36;
  const v = wood ? { hull: WOODC, up: c(0xd9cfb4, 0, .8), deck: WOOD2, trim: c(0x2f8a8c, 0, .65), lid: BAG, pad: WOOD2, num: LINE } : LIV[f];
  const st = wood ? [[-.5, .72, .5, 1.75, .4], [-.4, .92, .8, 1.38, .75], [-.2, 1, .98, 1.05, 1], [.2, 1, .92, 1, 1], [.38, .88, .62, 1.12, .8], [.5, .66, .34, 1.36, .3]] : dy ? [[-.5, .96, .92, 1, .7], [-.3, 1, .98, 1, 1], [.15, 1, .96, 1, 1], [.34, .9, .7, 1.04, .85], [.45, .7, .4, 1.1, .5], [.5, .56, .2, 1.14, .15]] : [[-.5, .94, .86, 1, .6], [-.42, 1, .98, 1, 1], [.34, 1, .98, 1, 1], [.44, .96, .82, 1, .6], [.5, .88, .56, 1.02, .1]];
  const dk = hull(b, L, B, fb, wood ? .32 : .22, v.hull, { st, noedge: 1, deck: v.deck });
  const strip = (y0, y1, t, out, col) => b.sym(s => b.loft(st.map(q => { const x = q[1] * B / 2 + out, y = fb * q[3]; return { at: q[0] * L, pts: [[s * x, y + y0], [s * x, y + y1], [s * (x - t), y + y1], [s * (x - t), y + y0]] }; }), 0, 0, 0, col, { crease: .9 }));
  strip(-.03, bh, .05, 0, v.hull); strip(bh, bh + .028, .09, .02, v.trim); strip(-.07, -.02, .05, .025, wood ? v.trim : SOOT);
  for (const s of [1, -1]) for (let i = 0; i < 9; i++) { const z = (-.36 + i * .085) * L, x = dk(z)[0]; b.box(.03, bh * .92, .035, s * (x + .008), dk(z)[1] + bh * .46, z, wood ? WOOD2 : v.hull); b.box(.05, bh * .8, .03, s * (x - .07), dk(z)[1] + bh * .4, z, v.trim); }
  const e = st[st.length - 1], xb = e[1] * B / 2, yb = fb * e[3], e0 = st[st.length - 2], ang = Math.atan2((e0[1] - e[1]) * B / 2, (e[0] - e0[0]) * L), ra = wood ? 1.0 : 1.1, rl = wood ? .66 : .84;
  ramp(b, xb * 1.8, rl, yb, L / 2 - .03, ra, 1, wood ? c(0x7a4a30, .1, .8) : v.up, wood ? WOODC : v.pad);
  b.sym(s => { b.box(.07, bh + .24, .32, s * (xb + Math.tan(ang) * .15 - .03), yb + (bh + .24) / 2 - .02, L / 2 - .15, v.hull, { ry: -s * ang, bevel: .012 }); b.box(.09, .03, .34, s * (xb + Math.tan(ang) * .15 - .03), yb + bh + .22, L / 2 - .15, v.trim, { ry: -s * ang }); b.tube([[s * (xb - .03), yb + bh + .2, L / 2 - .08], [s * xb * .86, yb + Math.sin(ra) * rl * .92, L / 2 - .03 + Math.cos(ra) * rl * .92]], .01, METAL, { n: 2, seg: 4 }); });
  /* fenders and team stripe */
  for (const s of [1, -1]) { for (const z of wood ? [-1.0, 0, 1.0] : [-1.7, -.75, .2, 1.15]) b.torus(.095, .036, s * (dk(z)[0] + .05), fb * .72, z, SOOT, { ry: HP, seg: 12 }); b.box(.016, .09, L * .24, s * (B / 2 + .012), fb + bh * .55, L * .02, TEAMC); }
  if (!wood) { b.box(B - .34, .01, L * .56, 0, fb + .024, L * .1, v.pad); b.sym(s => { b.box(.028, .008, L * .54, s * (B / 2 - .2), fb + .032, L * .1, YEL); b.box(.12, .01, .5, s * .165, fb + .034, L * .27, TEAMC, { ry: -s * .7 }); }); }
  if (wood) {
    const zh = -L / 2 + .86, yh = dk(zh)[1], T = tier(b, { w: 1.02, d: .98, z: zh, y: yh - .08, h: .5, k: .05, kz: .03 }, v.up); for (const s of [1, -1]) { T.put(s, 0, yh + .26, .2, .2, .13, .024, GLASS).put(s, 0, yh + .26, -.12, .2, .13, .024, GLASS); } T.put(0, 1, yh + .26, 0, .62, .13, .024, GLASS); b.box(1.16, .05, 1.14, 0, T.y1 + .025, zh, v.trim, { bevel: .014 }); b.box(.66, .014, .6, 0, T.y1 + .056, zh - .1, TEAMC);
    b.sym(s => { b.cyl(.09, .26, s * .34, T.y1 + .18, zh + .2, c(0x2f6fb0, 0, .7), { rx: HP, seg: 12 }); }); rail(b, -.5, zh - .5, .5, zh - .5, T.y1 + .05, .12); radar(b, .3, T.y1 + .05, zh - .34, .3, DARK);
    const mz = zh + .72, my = dk(mz)[1]; b.cyl(.045, 1.9, 0, my + .9, mz, WOOD2, { seg: 7, rx: -.06 }); b.tube([[0, my + .86, mz - .5], [0, my + 1.5, mz + .3], [0, my + 1.86, mz + 1.25]], .024, WOOD2, { n: 6, seg: 5 }); b.tube([[0, my + .8, mz - .42], [0, my + 1.42, mz + .32], [0, my + 1.78, mz + 1.15]], .06, v.up, { n: 8, seg: 7 }); for (const s of [1, -1]) b.tube([[0, my + 1.75, mz], [s * B * .47, my + .2, mz - .1]], .006, SOOT, { n: 2, seg: 3 });
    /* awning, drums and sandbags */
    b.sym(s => { for (const z of [-.55, .25]) b.cyl(.016, .6, s * .56, fb + .32, z, WOOD2, { seg: 5 }); }); b.loft([-.62, -.35, -.1, .12, .34].map((at, i) => ({ at, pts: [[-.64, fb + .57], [-.3, fb + .64 - (i % 2) * .03], [.3, fb + .64 - (i % 2) * .03], [.64, fb + .57], [.64, fb + .555], [-.64, fb + .555]] })), 0, 0, 0, TEAMC, { crease: .9 }); [[-.5, 1.0, 0x3060a0], [-.3, 1.08, 0xb03a2a], [-.52, .76, 0xb03a2a]].forEach(([x, z, h]) => b.cyl(.1, .25, x, fb + .14, z, c(h, .1, .7), { seg: 10 }));
    for (let i = 0; i < 5; i++) for (let j = 0; j < 2; j++) b.box(.2, .09, .13, .1 + i * .15 - (j % 2) * .07, dk(1.55)[1] + .06 + j * .085, 1.62 + (i - 2) ** 2 * -.02, BAG, { ry: (i - 2) * -.16, bevel: .03 });
    mg(b, .42, dk(1.3)[1] + .01, 1.32, .24, { up: BAG, trim: WOOD2 }); hands(b, [[-.3, dk(zh + .8)[1], zh + 1.0], [.42, dk(1.1)[1], 1.06], [-.4, fb + .02, 1.4]], 0x9a7a50, 0xd8d0b8); ensign(b, 0, dk(-L / 2 + .2)[1], -L / 2 + .2, .6); return;
  }
  if (dy) {
    const zc = -L / 2 + 1.12, w = B * .97, T = tier(b, { w, d: 1.6, z: zc, y: fb - .01, h: .56, k: .05, kz: .03, cf: .12, cb: .08 }, v.up); T.roof(v.deck).seam(fb + .34, v.trim).rail([[1, 0], [-1, 0], [0, -1]]); for (const s of [1, -1]) { for (let i = 0; i < 3; i++) T.put(s, 0, fb + .42, -.4 + i * .3, .1, .08, .022, GLASS); T.door(s, 0, .52, v.trim).ring(s, 0, fb + .2, -.1); } T.put(0, 1, fb + .24, 0, .5, .42, .02, SOOT);
    const P = tier(b, { w: w * .74, d: .78, z: zc + .22, y: T.y1, h: .36, k: .1, cf: .22, cb: .06 }, v.up).glaze(T.y1 + .22, .13, { side: .8, pane: .14 }); P.roof(v.deck).rail(); b.box(.6, .016, .3, 0, P.y1 + .022, P.z1 + .04, TEAMC);
    b.tube([[0, P.y1, P.z1 - .2], [0, P.y1 + .85, P.z1 - .3]], .034, v.up, { n: 2, seg: 6 }); b.sym(s => b.tube([[s * .24, P.y1, P.z1 - .06], [0, P.y1 + .55, P.z1 - .26]], .02, v.up, { n: 2, seg: 5 })); radar(b, 0, P.y1 + .58, P.z1 - .16, .46, DARK); yard(b, 0, P.y1 + .76, P.z1 - .28, .6, v.trim); ball(b, .1, .3, P.y1 + .12, P.z1 - .2, DOME); ball(b, .1, -.3, P.y1 + .12, P.z1 - .2, DOME);
    const F = tier(b, { w: .5, d: .4, z: zc - .52, y: T.y1, h: .32, k: .14, cf: .1, cb: .08 }, v.up); b.box(.34, .05, .26, 0, F.y1, zc - .52, SOOT); canisters(b, w / 2 - .13, T.y1, zc - .5, 2); number(b, () => B / 2 - .005, 748, L * .2, fb + bh * .5, .17, v); mg(b, w / 2 - .16, T.y1 + .02, zc + .66, .16, v); ensign(b, 0, fb, -L / 2 + .1, .5); hands(b, [[-.5, T.y1 + .02, zc + .62], [.3, fb + .03, 1.6]], 0x2c3440, 0xc8742a);
  } else {
    const zc = -L / 2 + 1.0, w = B * .5, xc = B / 2 - w / 2 - .03, T = tier(b, { w, d: 1.5, z: zc, y: fb - .01, h: .6, k: .03, kz: .02, cf: .08, cb: .06, x: xc }, v.up); T.roof(v.deck).seam(fb + .4, v.trim); for (let i = 0; i < 3; i++) T.put(-1, 0, fb + .46, -.4 + i * .34, .1, .08, .022, GLASS).put(1, 0, fb + .46, -.4 + i * .34, .1, .08, .022, GLASS); T.door(-1, 0, .5, v.trim).ladder(-1, 0, .18);
    const P = tier(b, { w: w - .06, d: .76, z: zc + .24, y: T.y1, h: .4, k: .05, cf: .14, cb: .05, x: xc }, v.up).glaze(T.y1 + .25, .15, { side: .85, pane: .14 }); P.roof(v.deck).rail(); b.box(.4, .016, .34, xc, P.y1 + .022, P.z1, TEAMC);
    b.tube([[xc, P.y1, P.z1 - .22], [xc, P.y1 + .85, P.z1 - .28]], .03, v.up, { n: 2, seg: 6 }); radar(b, xc, P.y1 + .5, P.z1 - .16, .42, DARK); yard(b, xc, P.y1 + .72, P.z1 - .27, .5, v.trim); whip(b, xc + .2, P.y1, P.z1 - .3, .6); ball(b, .07, xc, P.y1 + .9, P.z1 - .28, DOME);
    const F = tier(b, { w: .28, d: .3, z: zc - .42, y: T.y1, h: .36, k: .1, x: xc }, v.up); b.box(.2, .05, .22, xc, F.y1, zc - .42, SOOT); ramp2(b, B - w - .18, v, (xc - w / 2 - B / 2 + .04) / 2, fb, -L / 2 + .04);
    number(b, () => B / 2 - .005, 1004, L * .28, fb + bh * .5, .17, v); mg(b, -B / 2 + .16, fb + bh + .03, L / 2 - 1.2, .15, v); b.box(.28, .03, .32, -B / 2 + .14, fb + bh + .015, L / 2 - 1.2, v.trim); ensign(b, xc, fb, -L / 2 + .1, .5); hands(b, [[-.45, fb + .03, -.6], [.1, fb + .03, 1.5], [xc - .1, P.y1 + .02, P.z1 + .1]], 0x56663e, 0x3a4a30);
  }
}
/* narrow stern ramp beside the bridge */
function ramp2(b, w, v, x, y, z) { b.box(w, .5, .05, x, y + .24, z - .06, v.up, { rx: -.16, bevel: .012 }); for (let i = 0; i < 4; i++) b.box(w * .86, .014, .03, x, y + .08 + i * .11, z - .02 - i * .018, v.trim, { rx: -.16 }); }

export const LANDING = { lcac, lcu, dhow };
