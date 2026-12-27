/* Ashfall gun dhows. gun 'zu': a Gulf fishing dhow, long raked white stem and a pole awning aft; gun 'grad': an Iranian cargo lenj,
   deep varnished hull with a two-storey pilot house. +z is the bow, y = 0 the waterline. */
import { HP, PI } from '../util.js';
import { hull, crew, ensign } from './naval.js';
import { tier, whip } from './warships.js';

const METAL = 'm', TEAMC = 't', GLASS = 'g', c = (hex, metal = 0, rough = .8) => [hex, 0, 0, metal, 0, rough];
const WHITE = c(0xe6e1d2, 0, .7), DECK = c(0x7d6040, 0, .92), POLE = c(0x8b6a42, 0, .9), DARKW = c(0x4e3522, 0, .9), SOOT = c(0x1a1b1c, .1, .7), OLIVE = c(0x545c3c, .1, .7), OLIVE2 = c(0x3f462e, .1, .7), BAG = c(0xb09a72, 0, .95), TURQ = c(0x3c9a92, 0, .7), RUST = c(0x6e4630, .2, .85), ORANGE = c(0xd96a2c, 0, .7);
const lerp = (a, b, t) => a + (b - a) * t;

/* painted plank strip following the side between two heights given as shares of the freeboard */
const strake = (b, st, L, B, fb, u0, u1, out, col) => b.sym(s => b.loft(st.map(q => { const y1 = fb * q[3], x = t => lerp(q[2], q[1], t) * B / 2 + out, a = y1 * u0, e = y1 * u1; return { at: q[0] * L, pts: [[s * x(u0), a], [s * x(u1), e], [s * (x(u1) - .04), e], [s * (x(u0) - .04), a]] }; }), 0, 0, 0, col, { crease: .9 }));
const pole = (b, p, q, r, col, bands = 0) => { const at = t => p.map((v, i) => lerp(v, q[i], t)); if (!bands) return b.tube([p, q], r, col, { n: 2, seg: 6 }); for (let i = 0; i < bands; i++) b.tube([at(i / bands), at((i + 1) / bands)], r, i % 2 ? SOOT : WHITE, { n: 1, seg: 6 }); };
const bags = (b, dk, z, n, r) => { for (let j = 0; j < 2; j++) for (let i = 0; i < n; i++) { const a = (i + (j ? .5 : 0)) / (n - 1) * PI * .9 + PI * .05; b.box(.2, .085, .12, Math.cos(a) * r, dk + .045 + j * .08, z + Math.sin(a) * r * .8, BAG, { ry: -a + HP, bevel: .03 }); } };

/* ZU-23-2 on its flat ring mount: two guns side by side, an ammunition box outside each, gunner's seat and sight */
function zu23(b, x, y, z) {
  b.part('turret', [x, y, z]); b.cyl(.27, .04, x, y + .03, z, OLIVE2, { seg: 18 }); b.box(.34, .06, .5, x, y + .08, z - .02, OLIVE); b.sym(s => { b.box(.05, .26, .22, x + s * .17, y + .2, z + .04, OLIVE, { bevel: .012 }); b.cyl(.13, .05, x + s * .3, y + .15, z - .2, SOOT, { rz: HP, seg: 14 }); b.cyl(.06, .06, x + s * .3, y + .15, z - .2, OLIVE, { rz: HP, seg: 10 }); });
  b.box(.17, .03, .16, x - .13, y + .16, z - .32, SOOT); b.box(.17, .16, .03, x - .13, y + .24, z - .41, SOOT); crew(b, x - .13, y - .02, z - .4, 0x6a6050, 0x8a2a2a);
  b.part('barrel', [x, y + .3, z + .06], 'turret'); b.sym(s => { b.box(.07, .1, .44, x + s * .085, y + .3, z + .02, SOOT, { bevel: .012 }); b.lathe([[.026, 0], [.026, .3], [.017, .32], [.015, .82], [.034, .84], [.03, .93], [.012, .93]], x + s * .085, y + .3, z + .22, METAL, { seg: 8 }); b.box(.13, .17, .24, x + s * .27, y + .32, z + .06, OLIVE, { bevel: .015 }); }); b.box(.05, .09, .12, x - .04, y + .42, z - .02, SOOT);
  b.meta.muzzle = [x, y + .3, z + 1.15]; b.meta.recoil = .05; b.part('body');
}
/* 107 mm launchers, three rows of four tubes each side of a common post */
function rockets(b, x, y, z) {
  b.part('turret', [x, y, z]); b.cyl(.3, .06, x, y + .03, z, RUST, { seg: 16 }); b.cyl(.09, .3, x, y + .2, z, RUST, { seg: 10 }); b.box(.86, .07, .12, x, y + .36, z, RUST, { bevel: .015 }); b.sym(s => b.tube([[x + s * .28, y + .06, z - .2], [x + s * .38, y + .34, z]], .02, RUST, { n: 2, seg: 5 }));
  b.part('barrel', [x, y + .4, z], 'turret'); const a = .42, C = Math.cos(a), S = Math.sin(a), at = (u, v) => [y + .4 + S * u + C * v, z + C * u - S * v];
  for (const s of [1, -1]) { for (const u of [-.32, .05, .36]) { const [fy, fz] = at(u, .19); b.box(.47, .37, .04, x + s * .29, fy, fz, OLIVE2, { rx: -a, bevel: .01 }); } for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) { const X = x + s * .29 + (i - 1.5) * .108, v = .08 + j * .112, [cy, cz] = at(0, v), [my, mz] = at(.475, v); b.cyl(.047, .92, X, cy, cz, OLIVE, { rx: HP - a, seg: 10 }); b.cyl(.04, .03, X, my, mz, (i + j) % 4 ? RUST : SOOT, { rx: HP - a, seg: 8 }); } }
  const m = at(.6, .19); b.meta.muzzle = [x, m[0], m[1]]; b.part('body');
}

export function dhow(b, f, o) {
  if (o.gun === 'grad') {
    const L = 5.7, B = 1.62, fb = .66, st = [[-.5, .74, .42, 1.42, .35], [-.42, .9, .7, 1.26, .7], [-.22, 1, .92, 1.04, 1], [.1, 1, .92, 1, 1], [.28, .88, .66, 1.1, .85], [.4, .62, .32, 1.26, .55], [.48, .28, .08, 1.42, .22], [.5, .12, .02, 1.46, .12]];
    const dk = hull(b, L, B, fb, .44, c(0xb0692c, 0, .55), { st, deck: DECK, noedge: 1 }); strake(b, st, L, B, fb, .9, 1.17, .02, TURQ); strake(b, st, L, B, fb, 1.17, 1.21, .035, WHITE); for (const u of [.8, .62]) strake(b, st, L, B, fb, u, u + .035, .018, WHITE); strake(b, st, L, B, fb, .02, .14, .012, c(0x7c2f22));
    b.box(.07, .5, .1, 0, fb * 1.46 + .12, L / 2 + .02, WHITE, { rx: .3, bevel: .015 });
    /* two-storey pilot house with arched ports, a balcony round the top deck, water drums on the roof */
    const zh = -1.9, y0 = dk(zh)[1] - .08, A = tier(b, { w: 1.32, d: 1.5, z: zh, y: y0, h: .5, k: .02, kz: .01, cf: .05, cb: .05 }, WHITE); b.box(1.56, .045, 1.84, 0, A.y1 + .02, zh, WHITE, { bevel: .012 });
    for (const s of [1, -1]) for (let i = 0; i < 4; i++) { A.put(s, 0, y0 + .29, -.5 + i * .33, .22, .17, .014, DARKW); A.put(s, 0, y0 + .29, -.5 + i * .33, .17, .12, .024, GLASS); } A.put(0, 1, y0 + .26, 0, .3, .44, .02, DARKW); b.sym(s => A.put(0, 1, y0 + .29, s * .42, .24, .15, .02, GLASS));
    const U = tier(b, { w: 1.08, d: 1.0, z: zh + .12, y: A.y1 + .04, h: .44, k: .02, kz: .01, cf: .05, cb: .05 }, WHITE); for (const s of [1, -1]) for (let i = 0; i < 3; i++) { U.put(s, 0, A.y1 + .3, -.32 + i * .3, .2, .19, .014, TURQ); U.put(s, 0, A.y1 + .3, -.32 + i * .3, .15, .14, .024, GLASS); } U.put(0, 1, A.y1 + .3, 0, .82, .17, .02, GLASS); for (const q of [-.2, .2]) U.put(0, 1, A.y1 + .3, q, .03, .17, .03, WHITE);
    b.box(1.28, .045, 1.26, 0, U.y1 + .02, zh + .12, TURQ, { bevel: .012 }); b.box(.7, .014, .72, 0, U.y1 + .05, zh + .2, TEAMC); b.sym(s => { for (let i = 0; i < 9; i++) b.box(.022, .17, .022, s * .75, A.y1 + .12, zh - .86 + i * .215, WHITE); b.box(.03, .024, 1.8, s * .75, A.y1 + .21, zh, TURQ); }); for (let i = 0; i < 7; i++) b.box(.022, .17, .022, -.66 + i * .22, A.y1 + .12, zh - .89, WHITE); b.box(1.52, .024, .03, 0, A.y1 + .21, zh - .89, TURQ);
    [-.42, -.2, .02].forEach((x, i) => b.cyl(.09, .22, x, U.y1 + .15, zh - .34, i % 2 ? c(0x2f6fb0, 0, .7) : RUST, { seg: 10 })); whip(b, .45, U.y1 + .03, zh - .25, .9); whip(b, -.5, U.y1 + .03, zh - .2, .7);
    /* cargo masts and derrick poles, hatch, launcher amidships behind sandbags */
    for (const [z, h] of [[1.95, 1.15], [-.92, 1.5]]) { const y = dk(z)[1]; pole(b, [0, y - .1, z], [0, y + h, z - .06], .042, WHITE); b.cyl(.05, .1, 0, y + h * .7, z - .04, TURQ, { seg: 8 }); b.sym(s => pole(b, [0, y + h * .9, z - .05], [s * B * .45, y + .14, z - .3], .006, SOOT)); } pole(b, [.1, dk(1.9)[1] + .55, 1.88], [.34, dk(0)[1] + .72, -.86], .024, POLE);
    rockets(b, 0, dk(.45)[1] + .01, .45); bags(b, dk(1.05)[1], .92, 7, .56); [[-.55, -.55, 0xb03a2a], [-.32, -.62, 0x3060a0], [.52, -.5, 0x3060a0]].forEach(([x, z, h]) => b.cyl(.1, .26, x, dk(z)[1] + .13, z, c(h, .1, .7), { seg: 10 })); b.box(.36, .2, .5, .5, dk(-.1)[1] + .1, -.14, OLIVE, { bevel: .02 });
    b.sym(s => b.box(.016, .17, .9, s * (B / 2 + .028), fb * .72, .3, TEAMC)); [[.5, 1.5], [-.45, 1.3], [-.4, -.95]].forEach(([x, z], i) => crew(b, x, dk(z)[1], z, [0x6a6050, 0x3a4a5a, 0x5a4a3a][i], [0xd8d0b8, 0x8a2a2a, 0x2a2a2a][i])); ensign(b, 0, dk(-2.75)[1] + .1, -2.78, .6); return;
  }
  const L = 5.3, B = 1.36, fb = .46, st = [[-.5, .66, .34, 1.75, .3], [-.42, .84, .62, 1.45, .7], [-.24, 1, .9, 1.08, 1], [.05, 1, .9, 1, 1], [.22, .88, .66, 1.12, .85], [.33, .64, .34, 1.4, .6], [.4, .38, .12, 1.72, .35], [.43, .22, .03, 1.9, .2]];
  const dk = hull(b, L, B, fb, .38, c(0x9a3a22, 0, .6), { st, deck: DECK, noedge: 1 }); strake(b, st, L, B, fb, .94, 1.13, .02, c(0x7c2c1a, 0, .65)); strake(b, st, L, B, fb, 1.13, 1.18, .035, WHITE); strake(b, st, L, B, fb, .72, .77, .018, WHITE); strake(b, st, L, B, fb, .02, .16, .012, WHITE);
  /* long raked stem, painted white, standing high over the bow */
  const z0 = L * .425, yb = fb * 1.9; b.loft([.02, .3, .6, .86, 1.08, 1.28].map(y => { const t = y / 1.28, w = lerp(.1, .028, t), out = z0 + .05 + t * 1.12, z = Math.max(z0 - .05, z0 - .05 + (y - yb) / (1.28 - yb) * 1.1); return { at: y, pts: [[-w, z], [w, z], [w * .5, out], [-w * .5, out]] }; }), 0, 0, 0, WHITE, { axis: 'y', crease: .6 });
  /* wheelhouse under a pole awning that runs out over the stern */
  const zh = -1.35, y0 = dk(zh)[1] - .05, H = tier(b, { w: .84, d: .86, z: zh, y: y0, h: .5, k: .03, kz: .02, cf: .05, cb: .05 }, c(0xa5452a, 0, .7)); for (const s of [1, -1]) for (let i = 0; i < 2; i++) { H.put(s, 0, y0 + .32, -.18 + i * .36, .28, .2, .014, WHITE); H.put(s, 0, y0 + .32, -.18 + i * .36, .23, .15, .024, GLASS); } H.put(0, 1, y0 + .32, 0, .66, .2, .014, WHITE); H.put(0, 1, y0 + .32, 0, .6, .15, .024, GLASS);
  const ya = y0 + .74, roof = z => ya + (zh - z) * .13; b.sym(s => { for (const z of [-.5, -1.2, -2.0]) pole(b, [s * .54, dk(z)[1] - .02, z], [s * .56, roof(z), z], .022, POLE); pole(b, [s * .58, roof(-.25), -.25], [s * .58, roof(-2.95), -2.95], .022, POLE); }); for (let i = 0; i < 6; i++) { const z = -.4 - i * .48; pole(b, [-.66, roof(z) + .03, z], [.66, roof(z) + .03, z], .018, POLE); } for (let i = 0; i < 11; i++) { const x = -.6 + i * .12, k = (i * 7 % 5) * .04; pole(b, [x, roof(-.12 - k) + .06, -.12 - k], [x + (i % 3 - 1) * .015, roof(-2.9 - k) + .06, -2.9 - k], .015, i % 4 === 2 ? DARKW : POLE); }
  b.box(.78, .014, .9, 0, roof(-1.5) + .085, -1.5, TEAMC, { rx: .13 });
  /* short masts, the striped spar laid along the ship over the stem, sweep standing at the stern */
  const m1 = [0, dk(1.45)[1], 1.45], m2 = [.0, dk(-.12)[1], -.12]; pole(b, m1, [0, m1[1] + .92, 1.5], .045, c(0x7c2c1a, 0, .7)); pole(b, m2, [0, m2[1] + .86, -.1], .05, WHITE); pole(b, [.07, m1[1] + .98, 2.95], [.07, m2[1] + .74, -.35], .024, WHITE, 11); pole(b, [.3, dk(-2.4)[1] + .1, -2.45], [.46, dk(-2.4)[1] + 1.2, -2.85], .02, WHITE, 6);
  zu23(b, 0, dk(.72)[1] + .01, .72); bags(b, dk(1.2)[1], .86, 6, .5);
  b.torus(.12, .045, B / 2 + .02, fb * .8, -.75, SOOT, { ry: HP, seg: 12 }); b.torus(.12, .045, -B / 2 - .02, fb * .8, -.75, SOOT, { ry: HP, seg: 12 }); b.torus(.09, .03, .5, y0 + .5, -2.3, ORANGE, { ry: .4, seg: 10 }); b.cyl(.1, .24, -.42, dk(0)[1] + .12, .1, c(0x3060a0, .1, .7), { seg: 10 }); b.box(.3, .18, .34, .42, dk(0)[1] + .09, .08, OLIVE, { bevel: .02 }); b.box(.34, .12, .5, -.36, dk(-.6)[1] + .06, -.55, c(0x5f8f6a, 0, .95), { bevel: .05 });
  b.sym(s => b.box(.016, .15, .8, s * (B / 2 + .026), fb * .5, .1, TEAMC)); crew(b, .34, dk(.3)[1], .34, 0x3a4a5a, 0xc8c0a8); crew(b, -.3, dk(1.75)[1], 1.8, 0x7a6a4a, 0x2a2a2a); ensign(b, 0, dk(-2.5)[1] + .12, -2.58, .55);
}
