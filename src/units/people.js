import * as THREE from 'three';
import { MB } from '../kit.js';
import { HP, lerp } from '../util.js';
import { add, sub, unit, at, dirOf, aim, frame, skeleton, body, hand, head, shell, rimAt, cord, pillow, carry, collar, ring, rig, on, lin, put, cone, blend, wrap, mesh, noise } from './figure.js';
import { spot, belt, strap, bandolier, vest, pack, cap, scarf, glasses, turban, headset, pouch } from './gear.js';
import { beret } from './soldier_kit.js';
import { infantry } from './infantry.js';

/* Townspeople, and the crews that ride on vehicles, boats and quays. */
const C = r => ['civ', r], HC = [0, .012, -.008], BK = 0x1b1c1e;
const side = (x = .27, y = .87, z = .05) => ({ L: { w: [x, y, z], f: [.02, -1, .1], n: [-1, 0, .12], curl: .42, elbow: [.3, 0, -1] }, R: { w: [-x, y, z - .02], f: [-.02, -1, .1], n: [1, 0, .12], curl: .42, elbow: [-.3, 0, -1] } });
const WALK = { hip: [0, .925, 0], yaw: 0, lean: .02, bend: .04, feet: { L: { p: [.1, .088, .05], yaw: .12 }, R: { p: [-.1, .088, -.04], yaw: -.16 } }, look: { pitch: .03 } };

function hair(b, J, hex, style, fem, under) {
  /* hairline: brow, temple, over the ear, nape, thickness */
  const E = { short: [.062, .0, .012, -.052, .011], crop: [.064, .006, .016, -.045, .006], fringe: [.036, -.05, -.06, -.07, .016], long: [.05, -.07, -.09, -.11, .015] }[style], y = th => { const a = Math.abs(((th + Math.PI) % (2 * Math.PI) + 2 * Math.PI) % (2 * Math.PI) - Math.PI), v = a < .62 ? E[0] : a < .95 ? lerp(E[0], E[1], (a - .62) / .33) : a < 1.25 ? E[1] : a < 1.95 ? E[2] : lerp(E[2], E[3], Math.min(1, (a - 1.95) / .5)); return v + .005 * Math.sin(th * 11 + 1) + .003 * Math.sin(th * 23); };
  shell(b, J, { hex, fem, tile: C('hair'), edge: th => rimAt(HC, y(th), .1), off: (d, th, t) => (under && d[1] > .3 ? .15 : 1) * E[4] * (1 + .7 * Math.max(0, d[1]) + .35 * Math.sin(th * 7 + t * 9) * t) * Math.min(1, (1 - t) * 4 + .2), nl: 28, nr: 9, vary: 1, rough: .6 });
}
/* ponytail or loose hair down the back, in head space */
const lock = (b, J, hex, pts, r) => { const f = blend(pts.slice(1).map((p, i) => cone(pts[i], p, r[i], r[i + 1])), .03), g = mesh(wrap(f, (x, y, z) => f(x, y, z) + .004 * Math.sin(x * 160 + y * 20)), .024), c = lin(hex); put(b, { P: g.P.map(p => at(J.F.head, ...p)), N: g.N.map(n => dirOf(J.F.head, ...n)), I: g.I }, () => c, { tile: () => C('hair'), rough: .6 }); };
/* headscarf: over the head, under the chin and down on to the shoulders */
function hijab(b, J, hex, o = {}) {
  shell(b, J, { hex, fem: o.fem, tile: C('weave'), edge: th => { const c = Math.cos(th); return c > .55 ? rimAt(HC, .05 - .13 * (1 - (c - .55) / .45) ** 2, .1) : 2.7; }, off: (d, th, t) => .013 + .012 * Math.max(0, -d[2]) + .003 * Math.sin(t * 16 + th * 2), lip: .93, nl: 26, nr: 11, rough: .92 });
  const c = J.neck, cf = J.F.chest, f = blend([cone(add(c, [-.045, .055, -.01]), add(c, [.045, .055, -.01]), .054, .054), cone(add(c, [-.05, .045, .045]), add(c, [.05, .045, .045]), .034, .034), cone(at(cf, -.1, .37, .0), at(cf, .1, .36, .0), .062, .062), cone(at(cf, -.06, .33, .07), at(cf, .06, .33, .07), .05, .05), cone(at(cf, 0, .33, .08), at(cf, .02, .2, .1), .05, .02)], .05), g = mesh(wrap(f, (x, y, z) => f(x, y, z) + .01 * (Math.abs(noise(x * 14, y * 40 + x * 10, z * 14) * 2 - 1) - .5)), .028), k = lin(hex); put(b, g, p => k.map(v => v * (.72 + .28 * noise(p[0] * 20, p[1] * 50, p[2] * 20))), { tile: () => C('weave'), rough: .92 });
}
/* keffiyeh held by a black cord */
function ghutra(b, J, hex) {
  shell(b, J, { hex, tile: C('weave'), edge: th => { const c = Math.cos(th); return c > .5 ? rimAt(HC, .05, .1) : 2.25 + .35 * Math.min(1, (.5 - c)); }, off: (d, th, t) => .012 + .03 * t * t * (1 - Math.max(0, d[2])) + .006 * Math.sin(th * 9) * t, lip: .92, nl: 28, nr: 11, rough: .92 });
  const F = J.F.head; for (const y of [.074, .088]) { const p = []; for (let i = 0; i <= 20; i++) { const a = i / 20 * Math.PI * 2; p.push(at(F, Math.sin(a) * .096, y - .006 * Math.cos(a), Math.cos(a) * .116 - .01)); } cord(b, p, .0085, BK, 5); }
}
/* open front: a strip of the shirt showing between the jacket edges */
const front = (b, J, w, hex, tile, y0 = -.02, y1 = .39) => { const F = J.F.chest, pts = []; for (let i = 0; i <= 8; i++) pts.push(spot(J, J.skin, F, y0 + (y1 - y0) * i / 8, 0, .0)); const P = [], N = [], I = [], c = lin(hex); pts.forEach((m, i) => { const k = w * (.2 + .8 * i / 8); for (const x of [-k, -k * .5, k * .5, k]) { P.push(at(m, x, 0, Math.abs(x) > k * .7 ? .002 : .014)); N.push(dirOf(m, x * 3, 0, 1)); } }); for (let i = 0; i < 8; i++) for (let k = 0; k < 3; k++) { const A = i * 4 + k; I.push(A, A + 1, A + 5, A, A + 5, A + 4); } put(b, { P, N, I }, p => c.map(v => v * .9), { tile: tile ? () => tile : null }); };
const zip = (b, J, hex, y0 = -.12, y1 = .37) => { const F = J.F.chest, p = []; for (let i = 0; i <= 8; i++) p.push(at(spot(J, J.skin, F, y0 + (y1 - y0) * i / 8, 0, .003), 0, 0, 0)); cord(b, p, .0045, hex, 4, { flat: .5 }); };
const buttons = (b, J, hex, n = 6, y0 = -.08, y1 = .33) => { for (let i = 0; i < n; i++) carry(b, spot(J, J.skin, J.F.chest, y0 + (y1 - y0) * i / (n - 1), 0, .003), () => b.cyl(.0065, .004, 0, 0, 0, hex, { rx: HP, seg: 6 })); };
const bag = (b, p, hex) => carry(b, frame(p, .1), () => { b.box(.1, .3, .26, 0, 0, 0, hex, { bevel: .008, rough: .7 }); b.box(.104, .09, .16, 0, .02, 0, 0xe8e2d2, { bevel: 0 }); for (const x of [-.03, .03]) b.tube([[x, .14, -.07], [x * .4, .25, -.02], [x * .4, .25, .02], [x, .14, .07]], .005, 0x4a3a28, { seg: 4, n: 8, tension: .3 }); });

const SHOE = { hex: 0x2a221c, sole: 0x14110e, shaft: .02, top: .045, size: .96, rough: .45 }, SNEAK = { hex: 0xd8d6d0, sole: 0xf0eee8, shaft: .015, top: .047, lace: 0x8a8a88 }, SANDAL = { hex: 0x5a3e28, sole: 0x2c2018, shaft: 0, size: .96 };
/* s: skin, face, fem, top [cloth, dye], legs [cloth, dye], j / l field options, boot, then what makes them who they are */
const LOOKS = [
  { skin: 0xc8946c, face: 'm1', top: ['check', 0x8fa9c4], legs: ['denim', 0x30425e], j: { hem: .06 }, boot: SHOE, do(b, J) { hair(b, J, 0x1c140e, 'short'); buttons(b, J, 0xe8e4dc); belt(b, J, J.skin, J.F.pelvis, .05, .001, .001, BK); } },
  { skin: 0x7e4e33, face: 'm2', top: ['knit', 0x3a5f8a], legs: ['denim', 0x6a7484], j: { hem: .05, loose: .02, cuff: .04 }, boot: SNEAK, pocket: 1, do(b, J) { cap(b, J, { hex: 0x33363d, peak: 0, h: .134, up: .018, tile: C('knit') }); hoodUp(b, J, 0x35577e); zip(b, J, 0xb8bcc0, .06); carry(b, spot(J, J.skin, J.F.chest, -.03, 0, .012), () => pillow(b, .33, .18, .07, 0, 0, 0, 0x35577e, { e: 5, n: 12 }), C('knit')); } },
  { skin: 0xa06e48, face: 'beard', top: ['weave', 0xe9e5da], legs: ['weave', 0xe9e5da], j: { hem: .3, flare: 1.12, loose: .016, cuff: .045 }, robe: .115, boot: SANDAL, do(b, J) { ghutra(b, J, 0xf0ece4); buttons(b, J, 0xcfc8b8, 4, .12, .34); } },
  { skin: 0xe0b08a, face: 'f1', fem: 1, top: ['weave', 0xa8342c], legs: ['denim', 0x3c4a66], j: { hem: .07, loose: .012 }, l: { loose: .003 }, boot: { ...SHOE, hex: 0x4a3226, shaft: .12 }, do(b, J) { hair(b, J, 0x5a3820, 'fringe', 1); lock(b, J, 0x5a3820, [[0, .05, -.105], [0, .02, -.15], [.01, -.09, -.15], [.012, -.17, -.125]], [.022, .032, .028, .008]); front(b, J, .062, 0xe8e4da, C('knit'), -.08); lapels(b, J, 0xa8342c, .062, -.08); bandolier(b, J, J.trunk, .022, .018, 0x4a3020); pillowBag(b, [-.25, .92, -.02], 0x5a3a26); } },
  { skin: 0xb98a64, face: 'grey', top: ['stripe', 0xd8d2c4], legs: ['weave', 0x57504a], j: { hem: .05, girth: 1.12 }, l: { girth: 1.04 }, boot: SHOE, do(b, J) { hair(b, J, 0xa09a92, 'crop', 0, 1); cap(b, J, { hex: 0x6a6256, tile: C('check'), flat: .131, peak: .045, up: .044 }); vest(b, J, { tile: C('weave'), hex: 0x54483c, thick: .017, girth: 1.12, y0: -.05 }); buttons2(b, J); } },
  { skin: 0xb07850, face: 'f2', fem: 1, top: ['weave', 0x23232c], legs: ['weave', 0x23232c], j: { hem: .34, flare: 1.16, loose: .02, cuff: .048 }, robe: .125, boot: SHOE, do(b, J) { hijab(b, J, 0x2d2836, { fem: 1 }); } },
  { skin: 0x9a663f, face: 'm3', top: ['weave', 0x39424f], legs: ['weave', 0x39424f], j: { hem: .13, loose: .014, flare: 1.08 }, boot: SHOE, do(b, J) { hair(b, J, 0x15100c, 'crop'); front(b, J, .066, 0xf0eee8, C('weave'), .04); lapels(b, J, 0x39424f, .066, .04); tie(b, J, 0x7a2430); glasses(b, J, { h: .015, hex: 0x1c2024 }); on(b, J, 'armL'); briefcase(b, [.285, .62, .06]); on(b, J, 'body'); } },
  { skin: 0x6a4229, face: 'f1', fem: 1, top: ['stripe', 0xd8a040], legs: ['weave', 0x2a5a5c], j: { hem: .03, short: 1 }, robe: .125, skirt: 1, boot: SANDAL, do(b, J) { hair(b, J, 0x120d0a, 'short', 1); lock(b, J, 0x120d0a, [[0, .1, -.09], [0, .12, -.115]], [.05, .052]); ring(b, J.skin, add(J.F.pelvis ? at(J.F.pelvis, 0, .1, 0) : [0, 0, 0], [0, .025, 0]), at(J.F.pelvis, 0, .055, 0), 0x7a3a24, { cap: .25, n: 20, off: .018 }); beads(b, J); } },
  { skin: 0xa8744c, face: 'm2', top: ['weave', 0x3c4c66], legs: ['denim', 0x44506a], j: { hem: .04, loose: .014 }, l: { pocket: 1 }, boot: { hex: 0x9a7038, sole: 0x2a2018, shaft: .13, lace: 0x3a2c1c }, do(b, J) { const v = vest(b, J, { hex: 0xd8e030, thick: .023, y0: -.04 }); for (const y of [.05, .19]) belt(b, J, v, J.F.chest, y, .04, .011, 0xe8e8dc, { rough: .3 }); cap(b, J, { hex: 0xeae8e0, hard: 1, peak: .045 }); hair(b, J, 0x1a120c, 'crop', 0, 1); } },
  { skin: 0x8a5a38, face: 'old', top: ['check', 0xb88a5a], legs: ['weave', 0x7a6a4c], j: { hem: .07 }, l: { loose: .014 }, boot: { hex: 0x4a3a28, sole: 0x241c14, shaft: .2 }, do(b, J) { hair(b, J, 0x8a847c, 'crop', 0, 1); straw(b, J); scarf(b, J, 0xa03a2c, { k: .7 }); } },
  { skin: 0xd8aa84, face: 'young', top: ['knit', 0x4f7a58], legs: ['weave', 0x8c7c5c], j: { hem: .05, short: 1, loose: .014 }, l: { pocket: 1 }, boot: SNEAK, tall: .97, do(b, J) { cap(b, J, { hex: 0xa83028, peak: .078, wide: .8, up: .034, h: .13 }); hair(b, J, 0x3a2818, 'crop', 0, 1); pack(b, J, J.skin, null, { w: .3, h: .4, d: .15, y: .17, hex: 0x3a4a78, panel: 0, strap: 0x2a3454 }); } },
  { skin: 0xcf9a74, face: 'f2', fem: 1, top: ['weave', 0x8c7a62], legs: ['weave', 0x2e2c30], j: { hem: .36, flare: 1.18, loose: .014 }, l: { loose: .004 }, boot: SHOE, do(b, J) { hijab(b, J, 0xb06a78, { fem: 1 }); buttons(b, J, 0x4a3a2a, 5, -.1, .2); ring(b, J.skin, at(J.F.pelvis, 0, .125, 0), at(J.F.pelvis, 0, .085, 0), 0x6a5a46, { cap: .25, n: 20, off: .018 }); on(b, J, 'armL'); bag(b, [.285, .6, .05], 0xb88a4a); on(b, J, 'body'); }, bag: 1 },
];
export const NPEOPLE = LOOKS.length;
/* those with both hands free bend their elbows: they work the fields, ride and drive (HANDY in the client's folk.rs) */
const HANDY = [0, 2, 3, 4, 8, 9];
const hoodUp = (b, J, hex) => { const c = J.F.chest, f = blend([cone(at(c, -.09, .375, -.03), at(c, -.04, .32, -.125), .036, .042), cone(at(c, .09, .375, -.03), at(c, .04, .32, -.125), .036, .042), cone(at(c, -.04, .3, -.125), at(c, .04, .3, -.125), .045, .045), cone(at(c, -.07, .385, .03), at(c, 0, .35, .08), .026, .02), cone(at(c, .07, .385, .03), at(c, 0, .35, .08), .026, .02)], .035), k = lin(hex); put(b, mesh(f, .03), p => k.map(v => v * (.75 + .25 * noise(p[0] * 20, p[1] * 40, p[2] * 20))), { tile: () => C('knit') }); };
/* turned-back edges of an open jacket */
const lapels = (b, J, hex, w, y0) => { for (const q of [-1, 1]) { const P = [], N = [], I = [], c = lin(hex); for (let i = 0; i <= 6; i++) { const t = i / 6, m = spot(J, J.skin, J.F.chest, y0 + (.385 - y0) * t, 0, .0), k = w * (.2 + .8 * t), o = .008 + .036 * Math.sin(Math.min(1, t * 1.1) * 2.6); for (const [x, z] of [[k - .006, .015], [k + o * .5, .017], [k + o, .003]]) { P.push(at(m, q * x, 0, z - x * x * 2.2)); N.push(dirOf(m, q * x * 4, 0, 1)); } } for (let i = 0; i < 6; i++) for (let j = 0; j < 2; j++) { const A = i * 3 + j; I.push(A, A + 1, A + 4, A, A + 4, A + 3); } put(b, { P, N, I }, () => c.map(v => v * .8), { tile: () => C('weave') }); } };
const tie = (b, J, hex) => { const P = [], N = [], I = [], c = lin(hex), F = J.F.chest; for (let i = 0; i <= 7; i++) { const t = i / 7, m = spot(J, J.skin, F, .385 - t * .27, 0, .021), k = i === 0 ? .016 : i === 1 ? .011 : .011 + .011 * t; for (const x of [-k, k]) { P.push(at(m, x, 0, 0)); N.push(dirOf(m, x * 12, 0, 1)); } } for (let i = 0; i < 7; i++) { const A = i * 2; I.push(A, A + 1, A + 3, A, A + 3, A + 2); } put(b, { P, N, I }, () => c, { rough: .5 }); };
const buttons2 = (b, J) => { for (let i = 0; i < 4; i++) carry(b, spot(J, J.vest, J.F.chest, .02 + i * .07, 0, .003), () => b.cyl(.007, .005, 0, 0, 0, 0x2a2018, { rx: HP, seg: 6 })); };
const briefcase = (b, p) => carry(b, frame(p, .05), () => { b.box(.09, .27, .38, 0, 0, 0, 0x3a2418, { bevel: .012, rough: .45 }); b.box(.094, .03, .384, 0, .03, 0, 0x2a1a10, { bevel: 0 }); for (const z of [-.1, .1]) b.box(.012, .03, .03, .048, .04, z, 0xc8a850, { bevel: 0, metal: .8 }); b.tube([[0, .13, -.06], [0, .175, -.04], [0, .175, .04], [0, .13, .06]], .009, 0x2a1a10, { seg: 5, n: 8, tension: .2 }); });
const pillowBag = (b, p, hex) => carry(b, frame(p, .1), () => { pillow(b, .09, .2, .24, 0, 0, 0, hex, { e: 5, n: 12 }); pillow(b, .096, .09, .246, 0, .05, 0, hex, { e: 5, n: 12 }); b.box(.012, .02, .03, -.05, .01, 0, 0xc8a850, { bevel: 0, metal: .8 }); });
const beads = (b, J) => { const c = at(J.F.chest, 0, .39, 0); const p = []; for (let i = 0; i <= 14; i++) { const a = i / 14 * Math.PI * 2; p.push(add(c, [Math.sin(a) * .072, -.03 - .035 * Math.cos(a), Math.cos(a) * .078 + .012])); } cord(b, p, .009, 0xc84a28, 5); };
/* wide straw hat */
function straw(b, J) {
  const F = J.F.head, y = .046, P = [], prof = [[.001, .15], [.06, .147], [.09, .122], [.108, y + .014], [.114, y], [.15, y - .006], [.2, y + .004], [.2, y - .002], [.15, y - .013], [.096, y - .008]];
  carry(b, F, () => { b.lathe(prof.slice().reverse(), 0, 0, -.008, 0xd0b070, { axis: 'y', seg: 20, crease: .6, rough: .95 }); b.cyl(.1135, .026, 0, y + .016, -.008, 0x5a3826, { seg: 20, rt: .97 }); });
}

export function personModel(k) {
  const s = LOOKS[k % LOOKS.length], b = new MB(); b.grime = -1e9; const h = side(s.fem ? .245 : .27, .87); if (s.pocket) for (const [n, q] of [['L', 1], ['R', -1]]) h[n] = { w: [q * .17, .99, .1], f: [-q * .7, -.55, .3], n: [-q * .2, .1, -1], curl: .5, elbow: [q, -.3, -.5] }; if (s.bag || k % LOOKS.length === 6) h.L = { ...h.L, w: [.285, .855, .05], curl: .95 }; if (k % LOOKS.length === 10) h.R = { w: [-.12, 1.27, .2], f: [.35, .85, -.2], n: [.1, .1, -1], curl: .9, elbow: [-.8, -1, 0] };
  for (const n of ['L', 'R']) { h[n].f = unit(h[n].f); h[n].n = unit(h[n].n); }
  const J = skeleton({ ...WALK, fem: s.fem, tall: s.tall, hands: h }), i = k % LOOKS.length, l = { pocket: 0, cut: .025, leg: .05, loose: .012, ...s.l }; if (s.robe) { l.robe = s.robe; l.cut = s.skirt ? .13 : .035; }
  /* how far each arm swings with the stride: hands in pockets, on a strap or round a handle hardly move */
  rig(b, J, 'pair', { swing: s.pocket ? [.12, .12] : [s.bag || i === 6 ? .35 : 1, i === 10 ? .08 : 1], ...(s.robe ? { robe: 1 } : {}), ...(HANDY.includes(i) ? { fore: 1 } : {}) });
  body(b, J, { tile: C(s.top[0]), top: s.top[1], legTile: C(s.legs[0]), legs: s.legs[1], jacket: { loose: .011, cuff: .038, cut: 1, neck: k === 5 || k === 11 ? 0 : 1, ...s.j }, leg: l, boot: s.boot, crease: .0065, seed: k * 5.3 });
  for (const n of ['L', 'R']) { on(b, J, 'fore' + n); hand(b, n, J[n].wrist, h[n].f, h[n].n, h[n].curl, s.skin, { scale: s.fem ? .95 : 1.04 }); if (s.j.short) { const S = J[n], a = add(S.sh, sub(S.elbow, S.sh), .6), c = lin(s.skin); put(b, mesh(blend([cone(a, S.elbow, .05, .042), cone(S.elbow, S.wrist, .042, .029)], .02), .034), () => c.map(v => v * .86), { rough: .6 }); } on(b, J, 'body'); }
  if (s.skirt) for (const n of ['L', 'R']) { const S = J[n], c = lin(s.skin); on(b, J, 'shin' + n); put(b, mesh(blend([cone(S.ankle, add(S.ankle, unit(sub(S.knee, S.ankle)), .2), .036, .046)], .01), .034), () => c.map(v => v * .8), { rough: .6 }); b.part('body'); }
  if (s.robe && k !== 5 && !s.fem) collar(b, J, s.top[1], { tile: C(s.top[0]), r: .06 }); else if (!s.robe && !s.pocket && k !== 11) collar(b, J, s.top[1], { tile: C(s.top[0]), open: .3, r: .064 });
  head(b, J, { skin: s.skin, face: s.face, fem: s.fem, noears: !!(s.robe && !s.skirt) || k === 11 }); s.do(b, J); b.meta.person = 1; return b.build();
}

/* ---------------- a base's own people: mechanics, loaders, ground crew ----------------
   two of each nation, dressed for work rather than war; their arms bend, so they can hold and reach */
const BOOT = (hex, shaft = .13) => ({ hex, sole: 0x17140f, shaft, lace: 0x2a241c }), HARD = hex => ({ hex, hard: 1, peak: .045, up: .05 });
const shine = (b, J, f, F, ys, hex = 0xe6e6da) => { for (const y of ys) belt(b, J, f, F, y, .036, .012, hex, { rough: .3 }); };
export const CREWS = {
  coalition: [
    { skin: 0xc08c68, face: 'm2', top: [C('knit'), 0x8e3a30], legs: [['ranger', 'cloth'], 0xffffff], j: { hem: .03, short: 1, loose: .012 }, boot: BOOT(0x96805c), glove: 0x6a5a40, do(b, J) { cap(b, J, { hex: 0x7a2f28, peak: .066, wide: .85, up: .034, h: .13 }); hair(b, J, 0x3a2818, 'crop', 0, 1); headset(b, J, 0xd8a83a, { band: 1 }); belt(b, J, J.skin, J.F.pelvis, .085, .045, .012, 0x5c4f38); pouch(b, J, J.skin, .04, 1.3, .1, .13, .06, null, { hex: 0x6c5c40, F: J.F.pelvis }); } },
    { skin: 0x7a4e34, face: 'm1', top: [C('weave'), 0x7b8060], legs: [C('weave'), 0x7b8060], j: { hem: .06, loose: .016 }, l: { loose: .016 }, boot: BOOT(0x3a3026), glove: 0x2c2d2a, do(b, J) { cap(b, J, HARD(0xd8d4c6)); glasses(b, J, { h: .018, hex: 0x2a3438 }); headset(b, J, 0x2c2d2b); const v = vest(b, J, { hex: 0xd4dc38, thick: .02, y0: -.02 }); shine(b, J, v, J.F.chest, [.05, .19]); } },
  ],
  meridian: [
    { skin: 0xc9966c, face: 'm3', top: [C('weave'), 0x51647c], legs: [C('weave'), 0x51647c], j: { hem: .06, loose: .015 }, l: { loose: .015 }, boot: BOOT(0x22211f, .06), glove: 0xd2cec0, do(b, J) { cap(b, J, HARD(0xe8e6de)); belt(b, J, J.skin, J.F.pelvis, .08, .04, .012, 0x2c3036); shine(b, J, J.skin, J.F.chest, [.14]); } },
    { skin: 0xb98058, face: 'young', top: [['conscript', 'cloth'], 0xffffff], legs: [['conscript', 'cloth'], 0xffffff], j: { hem: .1, loose: .012 }, boot: BOOT(0x1e1d1b), glove: 0x3a3d34, do(b, J) { cap(b, J, { hex: 0x55633f, flat: .132, peak: .05, up: .036 }); hair(b, J, 0x14100c, 'crop', 0, 1); belt(b, J, J.skin, J.F.pelvis, .085, .05, .012, 0x4d5638); scarf(b, J, 0xa8a48c, { k: .75 }); } },
  ],
  ashfall: [
    { skin: 0x9a663f, face: 'beard', top: [C('weave'), 0x8c7c5e], legs: [C('weave'), 0x6e6450], j: { hem: .3, flare: 1.14, loose: .016, cuff: .045 }, l: { loose: .02 }, boot: { ...SANDAL, hex: 0x4a3424 }, do(b, J) { turban(b, J, 0x3a3a38); vest(b, J, { tile: C('weave'), hex: 0x4c4636, thick: .018, y0: -.04 }); belt(b, J, J.skin, J.F.pelvis, .1, .05, .014, 0x3c2c1c); } },
    { skin: 0xa8744c, face: 'm1', top: [C('knit'), 0x35383a], legs: [C('weave'), 0x7a6f52], j: { hem: .05, short: 1, loose: .014 }, l: { pocket: 1, loose: .016 }, boot: BOOT(0x4c3a28, .06), do(b, J) { hair(b, J, 0x15100c, 'short'); scarf(b, J, 0xb8b0a0, { k: 1.15, alt: 0x8c2f28, bib: 1 }); belt(b, J, J.skin, J.F.pelvis, .08, .04, .01, 0x3c2c1c); } },
  ],
  uk: [
    { skin: 0xd8aa84, face: 'm1', top: [C('weave'), 0x51593f], legs: [C('weave'), 0x51593f], j: { hem: .06, loose: .015 }, l: { loose: .014 }, boot: BOOT(0x3a2c20), glove: 0x33342c, do(b, J) { beret(b, J, 0x2c3a5c); hair(b, J, 0x5a3820, 'crop', 0, 1); headset(b, J, 0x5e6a34); belt(b, J, J.skin, J.F.pelvis, .08, .05, .012, 0x3c4230); } },
    { skin: 0xc8946c, face: 'grey', top: [['tommy', 'cloth'], 0xffffff], legs: [['tommy', 'cloth'], 0xffffff], j: { hem: .06, loose: .012 }, boot: BOOT(0x4c3826), glove: 0x33342c, do(b, J) { cap(b, J, HARD(0x3c6a4c)); headset(b, J, 0xb08a2c); const v = vest(b, J, { hex: 0xe07c28, thick: .02, y0: -.03 }); shine(b, J, v, J.F.chest, [.04, .18]); } },
  ],
  russia: [
    { skin: 0xd8aa84, face: 'm3', top: [C('weave'), 0x2f3a4a], legs: [C('weave'), 0x2f3a4a], j: { hem: .07, loose: .016, girth: 1.04 }, l: { loose: .016 }, boot: BOOT(0x1b1a18, .2), glove: 0x2a2724, do(b, J) { cap(b, J, { hex: 0x22252a, peak: 0, h: .136, up: .022, tile: C('knit') }); front(b, J, .06, 0xd8dce0, C('stripe'), .12); belt(b, J, J.skin, J.F.pelvis, .085, .05, .012, 0x3a2a1c); } },
    { skin: 0xcf9a74, face: 'm2', top: [C('weave'), 0x6a6a46], legs: [['ratnik', 'cloth'], 0xffffff], j: { hem: .12, loose: .02, girth: 1.06 }, l: { loose: .014 }, boot: BOOT(0x1b1a18, .2), glove: 0x3a3428, do(b, J) { cap(b, J, { hex: 0x6d6a4c, peak: .055, up: .034, h: .13 }); headset(b, J, 0x2a2c2a, { band: 1 }); zip(b, J, 0x2a2a24); belt(b, J, J.skin, J.F.pelvis, .1, .045, .012, 0x4a3420); } },
  ],
  korea: [
    { skin: 0xc8996f, face: 'm3', top: [C('weave'), 0x6e6638], legs: [C('weave'), 0x6e6638], j: { hem: .13, flare: 1.1, loose: .014 }, l: { loose: .018 }, boot: BOOT(0x26221c, .2), do(b, J) { cap(b, J, { hex: 0x666034, flat: .133, peak: .046, up: .036 }); carry(b, J.F.head, () => b.box(.024, .024, .006, 0, .075, .128, 0xb8322a, { bevel: 0 })); belt(b, J, J.skin, J.F.pelvis, .1, .05, .012, 0x4e3a22); buttons(b, J, 0xb89a4c, 5, 0, .3); } },
    { skin: 0xb98a64, face: 'grey', top: [C('knit'), 0x34404e], legs: [C('weave'), 0x3a4048], j: { hem: .08, loose: .022, girth: 1.05 }, l: { loose: .02 }, boot: BOOT(0x23201c, .06), glove: 0xcac6b8, do(b, J) { cap(b, J, HARD(0xb0402c)); scarf(b, J, 0xd6d2c4, { k: .8 }); belt(b, J, J.skin, J.F.pelvis, .08, .04, .012, 0x2a2420); } },
  ],
};
export function crewModel(f, k) {
  const s = CREWS[f][k], b = new MB(); b.grime = -1e9; const h = side(.26, .87); for (const n of ['L', 'R']) { h[n].f = unit(h[n].f); h[n].n = unit(h[n].n); h[n].curl = .75; }
  const J = skeleton({ ...WALK, hands: h }); rig(b, J, 'pair', { swing: [1, 1], fore: 1 });
  body(b, J, { tile: s.top[0], top: s.top[1], legTile: s.legs[0], legs: s.legs[1], jacket: { loose: .012, cuff: .038, cut: 1, neck: 1, ...s.j }, leg: { pocket: 0, cut: .025, leg: .05, loose: .012, ...s.l }, boot: s.boot, crease: .0065, seed: k * 5.3 + f.length });
  for (const n of ['L', 'R']) {
    const S = J[n], c = lin(s.skin), bare = q => put(b, mesh(q, .034), (p, m) => c.map(v => v * (.7 + .14 * m[1])), { rough: .6 });
    if (s.j.short) { on(b, J, 'arm' + n); bare(blend([cone(add(S.sh, sub(S.elbow, S.sh), .6), S.elbow, .05, .042)], .02)); on(b, J, 'fore' + n); bare(blend([cone(S.elbow, S.wrist, .042, .029)], .02)); }
    on(b, J, 'fore' + n); hand(b, n, S.wrist, h[n].f, h[n].n, h[n].curl, s.glove ?? s.skin, { scale: 1.04, glove: s.glove != null });
  }
  on(b, J, 'body');
  collar(b, J, s.top[1] === 0xffffff ? 0x6a6448 : s.top[1], { tile: C('weave'), open: .3, r: .064 }); head(b, J, { skin: s.skin, face: s.face }); s.do(b, J); b.meta.person = 1; return b.build();
}

/* ---------------- crews ---------------- */
/* figures are built once at life size, then set down as solid geometry wherever they work */
const made = new Map();
function stamp(b, key, build, M, legs = true) {
  let L = made.get(key); if (!L) { const m = new MB(); m.grime = -1e9; build(m); L = []; for (const [n, gs] of m.parts) for (const g of gs) { const c = g.clone(); c.translate(...m.info[n].pivot); c.userData.leg = n.startsWith('leg'); L.push(c); } made.set(key, L); }
  const pv = b.info[b.cur].pivot, T = new THREE.Matrix4().makeTranslation(-pv[0], -pv[1], -pv[2]).multiply(M); for (const g of L) if (legs === 'only' ? g.userData.leg : legs || !g.userData.leg) { const c = g.clone(); c.applyMatrix4(T); c.userData = { whole: 1 }; b.parts.get(b.cur).push(c); }
}
/* gunner standing with both hands on the grips, which are at `grip` with the feet at the origin */
export function gunner(b, id, x, y, z, grip, o = {}) {
  const [gy, gz] = grip, hd = (n, s) => ({ p: [s * .06, gy, gz], f: [-s * .25, .1, 1], n: [-s, 0, -.15], elbow: [s * .9, -.7, -.2] });
  stamp(b, 'g' + [id, gy, gz], m => infantry(m, { id, crew: { q: { yaw: 0, twist: 0, lean: .05, bend: .08, hip: [0, .915, 0], feet: { L: { p: [.14, .088, .1], yaw: .2 }, R: { p: [-.14, .088, -.1], yaw: -.35 } }, look: { pitch: .05 } }, hands: { L: hd('L', 1), R: hd('R', -1) } }, wear: o.wear }), new THREE.Matrix4().makeTranslation(x, y, z), o.legs !== false);
}
/* rider astride a seat, hands on the bars, or wherever o.hands puts them; o.legs = 'only' or false splits him at the waist */
export function rider(b, id, x, y, z, bars, pegs, o = {}) {
  const hd = s => ({ p: [s * bars[0], bars[1], bars[2]], f: [-s * .1, -.25, 1], n: [0, -1, -.25], elbow: [s, -.35, -.3] }), ft = s => ({ p: [s * pegs[0], pegs[1] + .088, pegs[2]], yaw: s * .12, knee: [s * .5, .4, 1] });
  stamp(b, 'r' + [id, bars, pegs, o.seat, o.back, o.hands ? 1 : 0], m => infantry(m, { id, crew: { q: { yaw: 0, twist: 0, lean: o.lean ?? .22, bend: .16, hip: [0, o.seat || 0, o.back || 0], feet: { L: ft(1), R: ft(-1) }, look: { pitch: .06 } }, hands: o.hands || { L: hd(1), R: hd(-1) } }, wear: o.wear }), new THREE.Matrix4().makeTranslation(x, y, z), o.legs ?? true);
}
/* one of an army's own soldiers at work round a gun: `pose` as for the deckhands below */
export function gunhand(b, id, x, y, z, ry, k, pose = 1, cell = .058) {
  const hands = Object.fromEntries(Object.entries(DO[pose].hands).map(([n, q]) => [n, { ...q, w: q.w || [n === 'L' ? .26 : -.26, .88, .04] }]));
  stamp(b, 'h' + [id, pose, cell], m => infantry(m, { id, crew: { cell, q: { yaw: 0, twist: 0, lean: pose === 1 ? .14 : .05, bend: .1, hip: [0, .91, 0], feet: { L: { p: [.13, .088, .1], yaw: .2 }, R: { p: [-.13, .088, -.1], yaw: -.3 } }, look: { pitch: pose === 1 ? .2 : .04 } }, hands } }), new THREE.Matrix4().makeRotationY(ry).scale(new THREE.Vector3(k, k, k)).setPosition(x, y, z));
}
/* small figure on a deck or quay: coat and hat colours, a handful of working poses */
const DO = [
  { hands: side(.26, .88) },
  { hands: { L: { w: [.12, 1.06, .3], f: [-.5, .2, .8], n: [-.7, 0, -.4], curl: .8, elbow: [.8, -.8, 0] }, R: { w: [-.12, 1.1, .3], f: [.5, .2, .8], n: [.7, 0, -.4], curl: .8, elbow: [-.8, -.8, 0] } } },
  { hands: { L: { ...side().L }, R: { w: [-.36, 1.42, .3], f: [-.3, .6, .7], n: [.5, -.4, .6], curl: .2, elbow: [-.8, -.7, 0] } } },
  { hands: { L: { w: [.15, 1.0, -.02], f: [-.8, -.4, .1], n: [-.4, 0, -.8], curl: .5, elbow: [1, 0, -.4] }, R: { w: [-.15, 1.0, -.02], f: [.8, -.4, .1], n: [.4, 0, -.8], curl: .5, elbow: [-1, 0, -.4] } } },
];
const SKINS = [0xc8946c, 0x8d5a3a, 0xd8aa84, 0xa8744c]; let turn = 0;
const tone = c => (Array.isArray(c) ? c[0] : c);
export function deckhand(b, x, y, z, coat, hat, o = {}) {
  const c = tone(coat), h = tone(hat), k = o.pose ?? Math.abs(Math.round(x * 7.3 + z * 11.7 + (c & 15))) % 4, S = o.scale || .225, bright = (h >> 16) > 190, ry = o.ry ?? (x * 3.1 + z * 1.7) % 6.28;
  stamp(b, 'd' + [c, h, k, o.legs, o.vest, o.cell], m => {
    const J = skeleton({ ...WALK, hands: Object.fromEntries(Object.entries(DO[k].hands).map(([n, q]) => [n, { ...q, f: unit(q.f), n: unit(q.n) }])) }); body(m, J, { top: c, legs: o.legs ?? 0x2f3338, jacket: { hem: .08, loose: .02, cuff: .045, girth: 1.06 }, leg: { pocket: 0, loose: .02, cut: .02, leg: .05 }, boot: { hex: 0x1c1b1a, shaft: .04, h: .066 }, h: o.cell ?? .068, crease: 0, lite: 1 });
    for (const n of ['L', 'R']) { const q = J[n], d = unit(sub(q.wrist, q.elbow)); carry(m, frame(add(q.wrist, d, .04)), () => m.sph(.045, 0, 0, 0, SKINS[k], { seg: 5, sy: 1.2 })); }
    head(m, J, { skin: SKINS[k], lite: 1, noears: 1 }); shell(m, J, { hex: h, edge: th => rimAt(HC, .03 + (bright ? .008 : 0) * Math.cos(th), .1), off: () => (o.vest ? .03 : bright ? .024 : .013), nl: 12, nr: 4, rough: bright ? .4 : .9 }); if (bright) carry(m, J.F.head, () => m.cyl(.125, .01, 0, .042, .018, h, { seg: 10, rough: .4 }));
    /* body armour with its pouches, headset under the helmet */
    if (o.vest) carry(m, J.F.chest, () => { m.box(.35, .33, .29, 0, .17, .01, o.vest, { bevel: .05 }); for (const x of [-.1, 0, .1]) m.box(.085, .13, .05, x, .08, .17, o.vest, { bevel: 0 }); m.box(.24, .26, .1, 0, .2, -.17, o.vest, { bevel: .03 }); for (const q of [-1, 1]) m.box(.07, .03, .3, q * .12, .36, 0, o.vest, { bevel: 0 }); }); if (o.vest) for (const q of [-1, 1]) carry(m, J.F.head, () => m.box(.035, .08, .06, q * .1, -.01, 0, 0x26282a, { bevel: 0 }));
    if ((c >> 16) > 190) { ring(m, J.skin, at(J.F.chest, 0, .2, 0), at(J.F.chest, 0, .15, 0), 0xe8e8dc, { cap: .24, n: 10, off: .014, rough: .3 }); }
  }, new THREE.Matrix4().makeRotationY(ry).scale(new THREE.Vector3(S, S, S)).setPosition(x, y, z));
}
