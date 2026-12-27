/* Patrol boats, the militia trawler and the Zumwalt: second-generation models, drawn in place of the ones of the
   same name in naval.js. +z is the bow, y = 0 the waterline. */
import { HP } from '../util.js';
import { hull, ensign, crew, yard, rail, rails, radar, anchors } from './naval.js';
import { LIV, tier, plate, number, slash, cells, pad, rib, canisters, ball, whip, bollards } from './warships.js';

const METAL = 'm', TEAMC = 't', BLACK = 'k', GLASS = 'g';
const c = (hex, metal = .1, rough = .6) => [hex, 0, 0, metal, 0, rough];
const LINE = c(0xe9e6da, 0, .6), YEL = c(0xe0b22e, 0, .55), RED = c(0xb8321f, 0, .55), ORANGE = c(0xe0642a, 0, .6), DOME = c(0xe9e8e2, .02, .5), SOOT = c(0x17191b, .1, .75), DARK = c(0x33383c, .2, .6), WOODC = c(0x9a7a50, 0, .85), OLIVE = c(0x56603e, .05, .75);
const begin = (b, f, L, B, fb, dr, st, o = {}) => { const v = LIV[f], dk = hull(b, L, B, fb, dr, v.hull, { deck: v.deck, edge: v.trim, st, ...o }); return [v, dk, fb - .01]; };

const orb = (b, r, x, y, z, col) => (r < .09 ? b.sph(r, x, y, z, col, { seg: r < .05 ? 7 : 11 }) : ball(b, r, x, y, z, col));
/* gun on the 'turret' part: pedestal, receiver, ammunition box, sight ball; 'barrel' carries one tube or two */
function cannon(b, x, y, z, k, len, v, o = {}) {
  b.part('turret', [x, y, z]); b.cyl(.14 * k, .06 * k, x, y + .03 * k, z, v.trim, { seg: 14 }); b.cyl(.08 * k, .1 * k, x, y + .1 * k, z, DARK, { seg: 12 });
  b.box(.17 * k, .13 * k, .32 * k, x, y + .2 * k, z - .03 * k, v.up, { bevel: .025 * k }); b.box(.1 * k, .16 * k, .22 * k, x + .15 * k, y + .18 * k, z - .03 * k, v.trim, { bevel: .02 * k });
  b.box(.05 * k, .14 * k, .08 * k, x - .13 * k, y + .18 * k, z, v.trim); orb(b, .06 * k, x - .14 * k, y + .29 * k, z + .02 * k, DARK); b.cyl(.034 * k, .02 * k, x - .14 * k, y + .29 * k, z + .08 * k, GLASS, { rx: HP, seg: 10 });
  if (o.shield) b.box(.5 * k, .28 * k, .02, x, y + .2 * k, z + .13 * k, v.up, { rx: -.2, bevel: .008 });
  b.part('barrel', [x, y + .2 * k, z + .1 * k], 'turret');
  for (const q of o.twin ? [-.04, .04] : [0]) b.lathe([[.034 * k, 0], [.034 * k, .13 * k], [.02 * k, .15 * k], [.016 * k, len * .88], [.027 * k, len * .89], [.024 * k, len]], x + q * k, y + .2 * k, z + .1 * k, METAL, { seg: 8 });
  b.meta.muzzle = [x, y + .2 * k, z + .1 * k + len]; b.meta.recoil = .06; b.part('body');
}
/* machine gun on a post that does not train */
function pintle(b, x, y, z, ry, twin) {
  const X = Math.sin(ry), Z = Math.cos(ry); b.cyl(.018, .15, x, y + .075, z, METAL, { seg: 6 }); b.box(.05, .055, .2, x - X * .02, y + .175, z - Z * .02, SOOT, { ry }); b.box(.2, .13, .014, x + X * .06, y + .18, z + Z * .06, DARK, { ry });
  for (const q of twin ? [-.026, .026] : [0]) b.cyl(.0095, .24, x + X * .2 + Z * q, y + .185, z + Z * .2 - X * q, METAL, { rx: HP, ry, seg: 6 });
}
const ring = (b, s, x, y, z) => b.torus(.05, .016, s * x, y, z, ORANGE, { ry: HP, seg: 12 });
/* radar arch: two raked legs and a cross-beam */
function arch(b, w, y, z, h, rake, col, r = .026) { b.tube([[-w / 2, y, z], [-w / 2 * .86, y + h * .85, z - rake * .85], [-w / 2 * .6, y + h, z - rake], [w / 2 * .6, y + h, z - rake], [w / 2 * .86, y + h * .85, z - rake * .85], [w / 2, y, z]], r, col, { n: 14, seg: 6, tension: .2 }); }

/* Mark VI: lean aluminium boat, big raked windscreen well forward, sensor mast folded back over the cabin, guns at
   both ends and a boat on the stern ramp */
function mkvi(b, f) {
  const L = 4.9, fb = .36, [v, dk, y0] = begin(b, f, L, 1.08, fb, .26, [[-.5, .94, .9, .92, .5], [-.3, 1, .97, .94, .85], [0, 1, .95, 1, 1], [.2, .92, .74, 1.08, .95], [.34, .7, .42, 1.2, .75], [.44, .42, .14, 1.32, .45], [.5, .05, .02, 1.4, .12]]);
  const A = tier(b, { w: .86, d: 2.25, z: .02, y: y0, h: .25, k: .09, kz: .03, cf: .34, cb: .06 }, v.up); A.roof(v.deck).seam(y0 + .15, v.trim);
  const P = tier(b, { w: .77, d: 1.02, z: .42, y: A.y1, h: .32, k: .14, kz: .2, cf: .26, cb: .05, lean: -.07 }, v.up).glaze(A.y1 + .17, .16, { side: .86, pane: .17 }); P.roof(v.trim, .02);
  b.box(.42, .018, .4, 0, P.y1 + .02, P.z1 + .02, TEAMC); for (const s of [1, -1]) { A.vent(s, 0, y0 + .12, -.55, .4, .11, v.trim); ring(b, s, .405, A.y1 - .05, -.02); }
  arch(b, .56, A.y1, -.2, .62, .2, v.up); const ma = [0, A.y1 + .62, -.4]; b.tube([ma, [0, ma[1] + .34, -.5]], .024, v.up, { n: 2, seg: 6 }); radar(b, .13, ma[1] + .01, -.4, .32, DOME); orb(b, .075, -.16, ma[1] + .09, -.4, DOME); yard(b, 0, ma[1] + .28, -.48, .42, v.trim); orb(b, .05, 0, ma[1] + .4, -.5, DARK); b.sym(s => whip(b, s * .3, A.y1, -.72, .62));
  /* aft deck: raised hatch, second gun, boat on the ramp */
  const H = tier(b, { w: .5, d: .5, z: -1.35, y: y0 + .01, h: .11, k: .06 }, v.trim); b.box(.36, .012, .36, 0, H.y1 + .005, -1.35, TEAMC); rib(b, 0, dk(-1.95)[1] + .1, -1.98, .82, DARK); pintle(b, .33, dk(-1.0)[1], -1.02, PIx); pintle(b, -.33, dk(-1.0)[1], -1.02, PIx);
  cannon(b, 0, dk(1.5)[1] + .01, 1.48, 1.0, .62, v); b.box(.3, .02, .3, 0, dk(1.05)[1] + .02, 1.1, v.trim); bollards(b, dk, [2.0, -.9]); rails(b, dk, -2.3, -.95, { h: .09 }); rails(b, dk, 1.25, 2.15, { h: .08 });
  slash(b, dk.side, 1.42, fb, .26); number(b, dk.side, 9401, .5, fb * .56, .16, v); ensign(b, 0, A.y1, -.98, .42); hands(b, [[.2, y0 + .01, -1.0], [-.16, A.y1 + .01, -.8]], 0x39465c, 0x59656e);
}
const PIx = Math.PI, hands = (b, list, coat, hat) => list.forEach(([x, y, z]) => crew(b, x, y, z, coat, hat));

/* Archer P2000: short and tall. Full-width wheelhouse with upright windows, open flying bridge on top, tripod mast,
   a red boat under its davit on the quarterdeck */
function p2000(b, f) {
  const L = 4.2, fb = .4, [v, dk, y0] = begin(b, f, L, 1.16, fb, .28, [[-.5, .92, .9, 1, .5], [-.3, 1, .98, 1, .8], [0, 1, .96, 1, 1], [.2, .92, .76, 1.07, .95], [.34, .7, .44, 1.2, .75], [.44, .42, .16, 1.33, .45], [.5, .05, .02, 1.42, .12]]), W = c(0xe2e4de, .02, .5);
  const A = tier(b, { w: .98, d: 2.0, z: .05, y: y0, h: .3, k: .05, kz: .02, cf: .3, cb: .04 }, W); A.roof(v.deck).seam(y0 + .2, v.trim);
  for (const s of [1, -1]) { for (const u of [.55, .3, .05]) { const p = A.at(s, 0, y0 + .13, u); b.cyl(.042, .02, p.x, p.y, p.z, v.trim, { rz: HP, seg: 12 }); b.cyl(.03, .03, p.x, p.y, p.z, GLASS, { rz: HP, seg: 12 }); } A.door(s, 0, -.6, v.trim).ring(s, 0, y0 + .15, -.32); }
  const P = tier(b, { w: .92, d: 1.05, z: .28, y: A.y1, h: .36, k: .05, kz: .08, cf: .24, cb: .04 }, W).glaze(A.y1 + .2, .19, { side: .88, pane: .18 }); P.roof(v.deck).rail([[1, 0], [-1, 0], [0, -1]]);
  /* flying bridge: screen, console, wheel and a helmsman */
  b.box(.66, .15, .02, 0, P.y1 + .1, .62, GLASS, { rx: -.35 }); b.box(.7, .02, .03, 0, P.y1 + .175, .592, W); b.box(.46, .15, .16, 0, P.y1 + .075, .5, W, { bevel: .02 }); crew(b, .1, P.y1, .26, 0x26303c, 0xe9e6da);
  b.box(.6, .02, .3, 0, P.y1 + .02, -.02, TEAMC);
  const mz = -.42, my = A.y1; b.tube([[0, my, mz], [0, my + 1.12, mz - .08]], .032, W, { n: 2, seg: 7 }); b.sym(s => b.tube([[s * .26, my, mz + .24], [0, my + .74, mz - .05]], .022, W, { n: 2, seg: 6 })); b.box(.3, .024, .26, 0, my + .78, mz - .02, W); radar(b, 0, my + .8, mz + .04, .42, DOME); yard(b, 0, my + 1.0, mz - .07, .56, v.trim); orb(b, .055, 0, my + 1.17, mz - .08, DOME); b.sym(s => whip(b, s * .34, P.y1, -.16, .55));
  orb(b, .1, -.3, my + .13, mz - .02, DOME); canisters(b, .4, A.y1, -.72, 1);
  rib(b, .1, dk(-1.55)[1] + .12, -1.55, .92, ORANGE); b.tube([[-.32, y0, -1.3], [-.32, y0 + .5, -1.3], [.02, y0 + .62, -1.42]], .026, YEL, { n: 8, seg: 6 }); b.cyl(.005, .36, .06, y0 + .44, -1.44, METAL, { seg: 3 });
  cannon(b, 0, dk(1.32)[1] + .01, 1.32, .92, .5, v); bollards(b, dk, [1.72, -1.1]); rails(b, dk, -2.0, -.98, { h: .11 }); rails(b, dk, 1.0, 1.85, { h: .11 });
  slash(b, dk.side, 1.24, fb, .28); number(b, dk.side, 264, .3, fb * .56, .24, v); ensign(b, 0, dk(-2.0)[1], -2.04, .5); hands(b, [[-.36, y0 + .01, -1.0]], 0x26303c, 0xb8321f);
}

/* Raptor: long knife of a boat. One low glazed cabin for the assault team, cockpit step on top, gun station on the roof,
   radar arch, open well aft with waterjets */
function raptor(b, f) {
  const L = 4.9, fb = .31, [v, dk, y0] = begin(b, f, L, 1.02, fb, .22, [[-.5, .92, .86, .95, .5], [-.3, 1, .96, .97, .85], [0, 1, .94, 1, 1], [.2, .88, .7, 1.1, .95], [.34, .62, .38, 1.24, .75], [.44, .34, .11, 1.38, .45], [.5, .04, .02, 1.46, .12]]);
  const A = tier(b, { w: .84, d: 2.7, z: .22, y: y0, h: .32, k: .2, kz: .14, cf: .32, cb: .05, lean: -.06 }, v.up).glaze(y0 + .2, .12, { side: .86, pane: .24, back: -.05 }); A.roof(v.trim, .02);
  const C = tier(b, { w: .6, d: .78, z: .66, y: A.y1, h: .19, k: .2, kz: .3, cf: .2, cb: .04, lean: -.08 }, v.up).glaze(A.y1 + .1, .1, { side: .8, pane: .15 }); C.roof(v.up, .02); b.box(.3, .016, .26, 0, C.y1 + .018, C.z1, TEAMC);
  cannon(b, 0, A.y1 + .01, -.06, .86, .5, v, { twin: 1 });
  arch(b, .62, A.y1 - .02, -.62, .46, .16, v.up, .03); radar(b, 0, A.y1 + .46, -.78, .34, DARK); b.tube([[0, A.y1 + .44, -.78], [0, A.y1 + .86, -.86]], .018, v.trim, { n: 2, seg: 5 }); orb(b, .06, .2, A.y1 + .52, -.78, DOME); yard(b, 0, A.y1 + .74, -.84, .36, v.trim); b.sym(s => whip(b, s * .28, A.y1 - .02, -.95, .7));
  /* well deck: engine box, benches, jets and boarding steps */
  const E = tier(b, { w: .5, d: .62, z: -1.6, y: y0 + .01, h: .17, k: .08 }, v.up); b.box(.36, .014, .44, 0, E.y1 + .006, -1.6, TEAMC); b.sym(s => { for (let i = 0; i < 3; i++) b.box(.02, .1, .13, s * .245, y0 + .1, -1.8 + i * .2, SOOT); b.cyl(.075, .16, s * .2, .06, -L / 2 - .05, DARK, { rx: HP, seg: 12 }); b.cyl(.055, .02, s * .2, .06, -L / 2 - .13, SOOT, { rx: HP, seg: 12 }); });
  b.box(.66, .03, .2, 0, .17, -L / 2 - .08, v.trim); rails(b, dk, -2.35, -1.15, { h: .14 }); rails(b, dk, 1.7, 2.2, { h: .07 }); for (const s of [1, -1]) { ring(b, s, .37, A.y1 - .12, -1.0); pintle(b, s * .38, y0, -1.28, s * HP); }
  b.box(.3, .018, .34, 0, dk(1.78)[1] + .025, 1.76, v.trim); bollards(b, dk, [1.62, -2.1]);
  slash(b, dk.side, 1.5, fb, .24); number(b, dk.side, 706, .45, fb * .6, .18, v); ensign(b, 0, dk(-2.3)[1], -2.36, .44); hands(b, [[.32, y0 + .01, -1.95], [-.3, y0 + .01, -1.9]], 0x2c3440, 0x2a2c2e);
}

/* Chaho: gunboat built round a truck rocket launcher: forty open tubes amidships on a training ring, bridge forward,
   twin 14.5 mm mounts at bow and stern */
function chaho(b, f) {
  const L = 5.0, fb = .34, [v, dk, y0] = begin(b, f, L, 1.16, fb, .26, [[-.5, .92, .9, 1, .5], [-.3, 1, .98, 1, .8], [0, 1, .96, 1, 1], [.2, .9, .74, 1.05, .95], [.34, .66, .42, 1.16, .75], [.44, .38, .14, 1.28, .45], [.5, .04, .02, 1.36, .12]]);
  const A = tier(b, { w: .84, d: 1.2, z: 1.0, y: y0, h: .24, k: .06, kz: .02, cf: .28, cb: .1 }, v.up); A.roof(v.deck).seam(y0 + .14, v.trim); for (const s of [1, -1]) A.door(s, 0, -.3, v.trim);
  const P = tier(b, { w: .68, d: .68, z: 1.08, y: A.y1, h: .3, k: .1, cf: .22, cb: .06 }, v.up).glaze(A.y1 + .17, .11, { side: .74, pane: .13 }); P.rail(); b.box(.46, .014, .36, 0, P.y1 + .008, 1.06, TEAMC);
  const mz = .66, my = A.y1; b.tube([[0, my, mz], [0, my + 1.02, mz - .1]], .03, v.up, { n: 2, seg: 6 }); b.sym(s => b.tube([[s * .22, my, mz + .1], [0, my + .66, mz - .06]], .02, v.up, { n: 2, seg: 5 })); radar(b, 0, my + .76, mz + .02, .44, DARK); yard(b, 0, my + .92, mz - .09, .5, v.trim); ensign(b, 0, my + .7, mz - .12, .4); crew(b, .12, P.y1, .98, 0x4c5a3a, 0x3a4630);
  const z = -.55; b.part('turret', [0, y0, z]); b.cyl(.4, .07, 0, y0 + .045, z, v.trim, { seg: 22 }); b.cyl(.31, .08, 0, y0 + .11, z, DARK, { seg: 18 }); b.sym(s => b.ext([[-.3, .12], [.22, .12], [.12, .42], [-.12, .42]], .05, s * .3, y0, z, v.up, { bevel: .012 })); b.box(.62, .1, .16, 0, y0 + .2, z - .3, v.trim); b.box(.14, .2, .2, .48, y0 + .22, z - .1, OLIVE, { bevel: .02 });
  const e = .38, by = y0 + .5, W = .083, len = 1.08; b.part('barrel', [0, by, z], 'turret'); const at = (u, w) => [by + u * Math.cos(e) + w * Math.sin(e), z - u * Math.sin(e) + w * Math.cos(e)];
  for (let i = 0; i < 4; i++) for (let j = 0; j < 10; j++) { const x = (j - 4.5) * W, u = (i - 1.5) * W, [y1, z1] = at(u, .12), [y2, z2] = at(u, .12 + len / 2 - .012); b.cyl(.038, len, x, y1, z1, OLIVE, { rx: HP - e, seg: 8 }); b.cyl(.031, .05, x, y2, z2, (i * 10 + j) % 13 ? RED : SOOT, { rx: HP - e, seg: 8 }); }
  for (const w of [-.28, .1, .5]) { const [y, zz] = at(0, w); b.box(W * 10 + .04, W * 4 + .035, .05, 0, y, zz, w === .1 ? TEAMC : v.trim, { rx: -e, bevel: .008 }); }
  b.meta.muzzle = [0, ...at(0, .75)]; b.part('body');
  b.box(.84, .22, .03, 0, y0 + .11, .28, v.trim, { rx: .18 }); b.sym(s => { for (const q of [-1.25, -1.48]) b.box(.2, .15, .18, s * .34, y0 + .085, q, OLIVE, { bevel: .015 }); ring(b, s, .435, y0 + .15, .72); });
  pintle(b, 0, dk(1.98)[1], 1.95, 0, 1); pintle(b, 0, dk(-1.95)[1], -1.98, PIx, 1); hands(b, [[0, dk(1.75)[1], 1.76], [0, dk(-1.75)[1], -1.78], [-.4, y0, .1]], 0x4c5a3a, 0x3a4630); bollards(b, dk, [2.12, -1.6]); rails(b, dk, -2.4, -1.05, { h: .09 }); rails(b, dk, 1.72, 2.2, { h: .08 });
  slash(b, dk.side, 1.62, fb, .24); number(b, dk.side, 314, .55, fb * .56, .2, v);
}

/* Militia trawler: high flared blue bow, white wheelhouse aft of midships, squid lamps strung the length of the deck,
   net drum under a gallows, and a gun on the whaleback */
function trawler(b, f) {
  const L = 5.8, B = 1.5, fb = .52, HUL = c(0x24598a, .05, .62), W = c(0xe6e6e0, .02, .6), DK = c(0x7b6a54, 0, .92), RUST = c(0x8a4a2a, .05, .85), v = { ...LIV.meridian, trim: c(0x3a4a58, .1, .6), up: c(0x8d999c, .1, .6) };
  const dk = hull(b, L, B, fb, .45, HUL, { st: [[-.5, .88, .84, 1.12, .5], [-.3, 1, .98, 1, .8], [0, 1, .96, 1, 1], [.2, .94, .78, 1.16, .95], [.34, .76, .48, 1.42, .75], [.44, .48, .18, 1.68, .45], [.5, .07, .02, 1.86, .12]], deck: DK, edge: W, rake: .07 }), y0 = fb - .01;
  b.sym(s => { plate(b, dk.side, s, -2.7, 1.9, fb * .74, fb * .84, W); for (const [z, h] of [[-2.2, .3], [-1.3, .2], [-.2, .34], [.7, .22], [1.5, .3]]) plate(b, dk.side, s, z - .025, z + .025, fb * .72 - h, fb * .72, RUST, { off: .009 }); });
  /* bulwark round the bow */
  b.sym(s => { const pts = [1.0, 1.5, 2.0, 2.4, 2.72]; for (let i = 0; i < 4; i++) { const [x0, a] = dk(pts[i]), [x1, e] = dk(pts[i + 1]), len = Math.hypot(x1 - x0, pts[i + 1] - pts[i]); b.box(.035, .2, len + .02, s * (x0 + x1) / 2 * .97, (a + e) / 2 + .1, (pts[i] + pts[i + 1]) / 2, HUL, { ry: s * Math.atan2(x1 - x0, pts[i + 1] - pts[i]), rx: -Math.atan2(e - a, len) }); } });
  const zc = -.95, A = tier(b, { w: 1.14, d: 1.55, z: zc, y: y0, h: .46, k: .03, kz: .01, cf: .08 }, W); A.roof(c(0x6c8aa0, 0, .85)).seam(y0 + .34, HUL).seam(y0 + .31, HUL); for (const s of [1, -1]) { A.door(s, 0, .3, v.trim); for (const u of [-.1, -.36]) A.put(s, 0, y0 + .3, u, .13, .1, .02, GLASS); A.ring(s, 0, y0 + .22, .55); }
  const P = tier(b, { w: .98, d: .92, z: zc + .24, y: A.y1, h: .4, k: .02, kz: .06, cf: .12, lean: .05 }, W).glaze(A.y1 + .25, .15, { side: .8, pane: .15 }); P.seam(A.y1 + .1, HUL); b.box(1.08, .04, 1.04, 0, P.y1 + .02, P.z1, W, { bevel: .01 }); b.box(.62, .014, .56, 0, P.y1 + .046, P.z1, TEAMC); rail(b, -.52, zc - .74, .52, zc - .74, A.y1, .11);
  const F = tier(b, { w: .3, d: .34, z: zc - .5, y: A.y1, h: .52, k: .08, cf: .05, cb: .05 }, HUL); b.box(.27, .09, .3, 0, F.y1 - .03, zc - .5, SOOT); b.box(.31, .07, .35, 0, F.y1 - .14, zc - .5, RED); b.cyl(.04, .14, 0, F.y1 + .06, zc - .5, SOOT, { seg: 8 });
  const my = P.y1 + .04, mz = P.z1 - .2; b.cyl(.026, .82, 0, my + .41, mz, W, { seg: 6 }); radar(b, 0, my + .46, mz + .05, .42, DARK); yard(b, 0, my + .68, mz, .6, W); orb(b, .1, .3, my + .12, mz, DOME); orb(b, .065, -.3, my + .09, mz, DOME); whip(b, -.42, my, mz + .3, .8); whip(b, .42, my, mz - .1, .7);
  /* foremast, derricks and lamps */
  const fz = 1.18, fy = dk(fz)[1]; b.tube([[0, fy, fz], [0, fy + 1.3, fz]], .036, YEL, { n: 2, seg: 7 }); b.sym(s => { b.tube([[s * .05, fy + .28, fz - .03], [s * .3, fy + 1.04, fz - .78]], .02, YEL, { n: 2, seg: 5 }); b.tube([[0, fy + 1.26, fz], [s * .3, fy + 1.04, fz - .78]], .005, SOOT, { n: 2, seg: 3 }); b.tube([[0, fy + 1.24, fz], [s * .5, fy + .34, fz - .12]], .005, SOOT, { n: 2, seg: 3 }); });
  b.box(1.24, .04, .04, 0, fy + .92, fz, YEL); b.sym(s => { const xe = s * .6, y1 = fy + .9, z2 = zc + .72, y2 = P.y1 - .06; b.tube([[xe, y1, fz], [xe * .93, y2, z2]], .008, SOOT, { n: 2, seg: 4 }); for (let i = 0; i < 9; i++) { const q = (i + .5) / 9, y = y1 + (y2 - y1) * q; b.cyl(.024, .05, xe * (1 - .07 * q), y - .03, fz + (z2 - fz) * q, DARK, { seg: 6 }); orb(b, .042, xe * (1 - .07 * q), y - .085, fz + (z2 - fz) * q, DOME); } });
  /* hold, crates, buoys and nets */
  b.box(.7, .1, .62, 0, y0 + .06, .32, W, { bevel: .015 }); b.box(.62, .02, .54, 0, y0 + .115, .32, c(0x4a6a7c, 0, .8)); [[-.48, .62, 0xe0642a], [-.48, .4, 0x2f6fb0], [.5, .7, 0xe6e6e0], [.5, .5, 0xe0642a], [.5, .3, 0x2f6fb0]].forEach(([x, z, q], i) => { b.box(.19, .1, .17, x, y0 + .06, z, c(q, 0, .8), { ry: i * .2 }); if (i % 2) b.box(.18, .1, .16, x, y0 + .16, z, c(0xe0642a, 0, .8), { ry: -.2 }); });
  for (const [x, z] of [[-.5, -.02], [-.38, .06], [.5, .02]]) orb(b, .07, x, y0 + .08, z, ORANGE);
  b.sym(s => b.tube([[s * .56, dk(-2.45)[1], -2.42], [s * .52, dk(-2.45)[1] + .92, -2.5], [s * .4, dk(-2.45)[1] + 1.0, -2.52]], .042, RUST, { n: 8, seg: 6 })); b.box(.86, .07, .07, 0, dk(-2.45)[1] + 1.0, -2.52, RUST); b.sym(s => b.cyl(.05, .04, s * .28, dk(-2.45)[1] + .92, -2.52, SOOT, { rz: HP, seg: 10 }));
  const ny = dk(-2.1)[1] + .28; b.cyl(.27, .72, 0, ny, -2.12, c(0x2f7a4a, 0, .95), { rz: HP, seg: 16 }); for (let i = 0; i < 5; i++) b.torus(.272, .016, -.28 + i * .14, ny, -2.12, c(0x5fae74, 0, .95), { ry: HP, seg: 16 }); b.sym(s => { b.cyl(.33, .03, s * .38, ny, -2.12, RUST, { rz: HP, seg: 16 }); b.box(.05, .3, .3, s * .43, ny - .14, -2.12, RUST); });
  /* gun platform over the bow */
  const gz = 2.02, gy = dk(gz)[1]; b.cyl(.27, .1, 0, gy + .05, gz, v.up, { seg: 16 }); cannon(b, 0, gy + .1, gz, 1.05, .56, v, { shield: 1 }); hands(b, [[.18, dk(1.55)[1], 1.55], [-.34, y0, .86], [.2, y0, -.02]], 0x3a5a86, 0xe0642a);
  b.sym(s => { for (const z of [-1.9, -1.1, -.3, .5]) { b.torus(.095, .036, s * (dk.side(z, fb * .55) + .035), fb * .55, z, SOOT, { ry: HP, seg: 12 }); b.cyl(.005, .26, s * (dk.side(z, fb * .8) + .02), fb * .82, z, YEL, { seg: 3 }); } }); anchors(b, dk, 2.3, .7);
  number(b, dk.side, 60138, 1.35, fb * 1.02, .17, { num: LINE }); ensign(b, 0, dk(-2.8)[1], -2.84, .55); bollards(b, dk, [-1.9, .9]);
}

/* Zumwalt: tumblehome slab sides, knife bow, one great faceted pyramid with every aerial flush in its walls, two faceted
   long guns and launch cells down both deck edges */
function zumwalt(b, f) {
  const G = c(0x6f7a84, .2, .5), G2 = c(0x7e8993, .15, .5), v = { ...LIV.coalition, hull: G, up: G2, trim: c(0x515b65, .2, .55), deck: c(0x343c45, .05, .92) }, L = 12, B = 1.95, fb = .56;
  const dk = hull(b, L, B, fb, .55, G, { tumble: 1, deck: v.deck, edge: v.trim, rake: -.06, st: [[-.5, .84, .86, 1, .55], [-.3, .92, .99, 1, .85], [0, .92, 1, 1, 1], [.2, .84, .92, 1, .95], [.34, .6, .7, .98, .8], [.44, .3, .38, .95, .55], [.5, .02, .03, .92, .2]] }), y0 = fb - .01;
  const A = tier(b, { w: 1.5, d: 4.1, z: -.75, y: y0, h: .72, k: .2, kz: .06, cf: .62, cb: .08 }, G2); A.seam(y0 + .4, v.trim);
  const C = tier(b, { w: A.w1, d: A.d1 * .86, z: A.z1 + .2, y: A.y1 - .004, h: .86, k: .24, kz: .12, cf: .5, cb: .1 }, G2); C.seam(A.y1 + .3, v.trim); C.glaze(A.y1 + .62, .11, { side: .26, pane: .13 }); C.roof(v.deck);
  const T = tier(b, { w: .62, d: 1.7, z: C.z1 - .1, y: C.y1, h: .34, k: .24, kz: .16, cf: .24, cb: .1 }, G2); T.roof(v.trim); b.box(.32, .016, .9, 0, T.y1 + .018, T.z1, TEAMC); b.cyl(.012, .5, 0, T.y1 + .25, T.z1 - .5, METAL, { seg: 4 }); b.sym(s => b.box(.05, .06, .3, s * .2, T.y1 + .03, T.z1 - .52, SOOT));
  const PN = c(0x5d6771, .3, .4), PN2 = c(0x99a4ac, .1, .5); for (const s of [1, -1]) { for (const [y, u, w, h] of [[A.y1 + .24, .9, .52, .4], [A.y1 + .24, -.95, .52, .4], [A.y1 + .26, -.02, .3, .22], [A.y1 + .55, -.6, .26, .16]]) { C.put(s, 0, y, u, w, h, .022, PN); C.put(s, 0, y, u, w * .86, h * .84, .032, PN2); } A.door(s, 0, .7, v.trim); A.put(s, 0, y0 + .3, -.6, .9, .34, .02, v.trim); A.put(s, 0, y0 + .3, -.6, .84, .28, .03, G2); }
  C.put(0, 1, A.y1 + .26, 0, .3, .34, .022, PN); C.put(0, 1, A.y1 + .26, 0, .25, .28, .032, PN2);
  /* hangar doors and flight deck */
  A.put(0, -1, y0 + .28, 0, .92, .5, .03, SOOT); for (let j = 0; j < 7; j++) A.put(0, -1, y0 + .06 + j * .068, 0, .88, .05, .045, v.lid); pad(b, dk(-4.4)[1] + .02, -4.35, 1.5, 2.2, v, .55);
  /* the two gun houses, barrels faired into the shield */
  for (const [z, n] of [[3.7, ''], [2.55, '2']]) {
    const y = dk(z)[1] + (n ? .08 : 0); if (n) tier(b, { w: .96, d: 1.0, z, y: y0, h: .1, k: .06, cf: .2, cb: .1 }, G2); b.part('turret' + n, [0, y, z]); b.cyl(.36, .04, 0, y + .03, z, v.trim, { seg: 20 });
    const g = tier(b, { w: .66, d: .94, z, y: y + .04, h: .3, k: .34, kz: .22, cf: .28, cb: .12, lean: -.04 }, G2); b.box(.26, .012, .3, 0, g.y1 + .006, g.z1, TEAMC);
    b.part(n ? 'barrel2' : 'barrel', [0, y + .18, z + .3], 'turret' + n); b.box(.15, .13, .24, 0, y + .19, z + .38, v.trim, { bevel: .03 }); b.lathe([[.062, 0], [.052, .1], [.046, 1.2], [.058, 1.22], [.055, 1.34], [.04, 1.36]], 0, y + .19, z + .42, METAL, { seg: 10 });
  }
  b.meta.muzzle = [0, fb + .19, 5.45]; b.meta.recoil = .1; b.part('body');
  b.sym(s => { cells(b, .2, 1.3, s * .72, y0 + .01, 1.42, 7, 1, v); cells(b, .2, 1.2, s * .78, y0 + .01, -3.55 + .55, 6, 1, v); });
  b.box(.5, .02, .4, 0, dk(4.6)[1] + .02, 4.6, v.trim); slash(b, dk.side, 3.2, fb, .4); number(b, dk.side, 1000, 4.15, fb * .52, .26, v); ensign(b, 0, T.y1, T.z1 - .72, .5); hands(b, [[.5, dk(-3.4)[1] + .02, -3.35]], 0x2f4d86, 0x24304a);
}

export const SMALLCRAFT = { mkvi, p2000, raptor, chaho, trawler, zumwalt };
