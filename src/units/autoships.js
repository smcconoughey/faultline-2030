/* The crewless navy of the Rust desktop game (ships in rust/data/autonomous.json), each modelled after
   photographs of the real vessel. Exported by tools/rust-geo-entry.js. Model frame: +z is the bow,
   y = 0 the waterline. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { foil, fus, skin2, spl } from './air.js';
import { add, sub, unit, cross, aim, frame, carry } from './figure.js';
import { matt, satin, gloss, soft, lamp, steel, grille, BLACK, GUN, CHROME, TEAM, plate, block, sheet, decal, stencil, rod, drum, pipe, bolts } from './finish.js';

const TAU = PI * 2, GLOSS = gloss(0x0a1018, .05), WHITE = [0xe4e6e4, 0, 0, .05, 0, .42, -1], PAINT = [0xdfe1de, 0, 0, 0, 0, .55, -1], DARK = [0x0b0c0d, 0, 0, 0, 0, .85, -1], RED = lamp(0xff2412, .9), LED = lamp(0xeaf6ff, 1), WIRE = [0x121314, 0, 0, 0, 0, .6, -1], ORANGE = matt(0xd8501c, .55), FOUL = matt(0x7a2f2a, .8), YEL = [0xd9b83c, 0, 0, 0, 0, .55, -1];
const face = (p, yaw = 0, pitch = 0, roll = 0) => frame(p, yaw, pitch, roll), up = (x, y, z, yaw = 0) => frame([x, y, z], yaw, -HP, 0);
const whip = (b, x, y, z, h, lean = -.04) => { drum(b, [x, y + .02, z], [0, 1, 0], .016, .04, GUN, { seg: 10 }); rod(b, [x, y + .03, z], [x, y + h, z + lean], .006, WIRE, { r2: .003, seg: 5 }); };
/* marine radar dome, tall satcom radome, camera ball */
const dome = (b, x, y, z, r, h) => b.lathe([[.001, 0], [r * .82, 0], [r, h * .22], [r, h * .55], [r * .9, h * .82], [r * .55, h * .98], [.001, h]], x, y, z, WHITE, { axis: 'y', seg: 28, crease: 1.1 });
const eye = (b, x, y, z, r, yaw = 0) => { b.sph(r, x, y, z, WHITE, { seg: 18 }); const d = [Math.sin(yaw), 0, Math.cos(yaw)]; drum(b, add([x, y, z], d, r * .86), d, r * .55, r * .32, BLACK, { seg: 18 }); drum(b, add([x, y, z], d, r * 1.03), d, r * .42, r * .03, GLOSS, { seg: 18 }); };
/* flag on a leaning staff */
const flag = (b, x, y, z, h) => { rod(b, [x, y, z], [x, y + h, z - h * .1], .008, GUN); sheet(b, 6, 2, (u, v) => [x + Math.sin(u * 5) * .018, y + h * (.62 + v * .34) - u * .02, z - h * .09 - u * h * .48], TEAM, { both: 1 }); };

/* Hull from rows [z, deck half-beam, deck y, chine half-beam, chine y, keel y]. Returns side(z, t): a point on the
   topsides, t from the chine (0) to the deck edge (1), with its outward normal. */
function hull(b, rows, col, o = {}) {
  const R = spl(rows, 5), sec = r => S.mirror([[r[3] * .06, r[5]], [r[3] * .55, r[5] + (r[4] - r[5]) * .62], [r[3], r[4]], [r[3] + (r[1] - r[3]) * .55, r[4] + (r[2] - r[4]) * .5], [r[1], r[2]]]);
  b.loft(R.map(r => ({ at: r[0], pts: sec(r) })), 0, 0, 0, col, { crease: .42 });
  const row = z => { let i = 0; while (i < R.length - 2 && (R[i + 1][0] - z) * (R[0][0] < R[R.length - 1][0] ? 1 : -1) < 0) i++; const p = R[i], q = R[i + 1], t = Math.max(0, Math.min(1, (z - p[0]) / (q[0] - p[0]))); return p.map((v, k) => v + (q[k] - v) * t); };
  const pt = (z, t) => { const r = row(z); const m = [r[3] + (r[1] - r[3]) * .55, r[4] + (r[2] - r[4]) * .5]; return t < .5 ? [r[3] + (m[0] - r[3]) * t * 2, r[4] + (m[1] - r[4]) * t * 2, z] : [m[0] + (r[1] - m[0]) * (t * 2 - 1), m[1] + (r[2] - m[1]) * (t * 2 - 1), z]; };
  const nrm = (z, t) => unit(cross(sub(pt(z, Math.min(1, t + .05)), pt(z, Math.max(0, t - .05))), sub(pt(z + .02, t), pt(z - .02, t))));
  /* red anti-fouling with its black boot line */
  if (o.foul) for (const s of [-1, 1]) for (const [lo, hi, c] of [[-.4, o.foul, FOUL], [o.foul, o.foul + .035, DARK]]) sheet(b, 40, 4, (u, v) => { const z = R[0][0] + (R[R.length - 1][0] - R[0][0]) * u, r = row(z), y = Math.max(r[5], lo) + (hi - Math.max(r[5], lo)) * v, a = r[3] * .06, m = r[4], x = y < m ? r[3] * Math.min(1, .1 + .9 * Math.sqrt(Math.max(0, (y - r[5]) / Math.max(.001, m - r[5])))) : r[3] + (r[1] - r[3]) * (y - m) / Math.max(.001, r[2] - m); return [s * (Math.max(a, x) + .006), y, z]; }, c, { both: 1 });
  return { row, pt, nrm };
}
/* bar following the hull side */
const strake = (b, H, z0, z1, t0, t1, r, col, n = 16) => { for (const s of [-1, 1]) b.tube(Array.from({ length: n + 1 }, (_, i) => { const u = i / n, p = H.pt(z0 + (z1 - z0) * u, t0 + (t1 - t0) * u); return [s * p[0], p[1], p[2]]; }), r, col, { seg: 6, n: n * 2 }); };
/* patch of paint on a surface fn(z, t) -> right-hand point: a parallelogram leaning by `lean` */
const slash = (b, fn, s, z, w, t0, t1, lean, col) => sheet(b, 5, 6, (u, v) => { const p = fn(z + u * w + v * lean, t0 + (t1 - t0) * v); return [s * (p[0] + .006), p[1] + .003, p[2]]; }, col, { both: 1 });

/* ribbed shipping container with corner posts and doors aft */
function container(b, x, y, z, w, h, L, col, o = {}) {
  const x0 = x - w / 2, x1 = x + w / 2, z0 = z - L / 2, z1 = z + L / 2, P = matt(0x565d62, .6);
  if (o.open) block(b, x0 + .015, x1 - .015, y, y + h * .34, z0 + .015, z1 - .015, .004, col); else block(b, x0 + .014, x1 - .014, y + .01, y + h - .01, z0 + .014, z1 - .014, .004, col);
  const top = o.open ? y + h * .34 : y + h - .03, n = Math.round(L / .062);
  for (const s of [-1, 1]) { for (let i = 1; i < n; i++) b.box(.012, top - y - .05, .028, x + s * (w / 2 - .01), (y + top) / 2 + .008, z0 + L * i / n, col, { bevel: 0 }); }
  for (const s of [-1, 1]) for (const e of [z0, z1]) { b.box(.032, h, .032, x + s * (w / 2 - .016), y + h / 2, e + (e === z0 ? .016 : -.016), P, { bevel: 0 }); for (const q of [0, h]) b.box(.044, .034, .05, x + s * (w / 2 - .02), y + q + (q ? -.015 : .015), e + (e === z0 ? .022 : -.022), GUN, { bevel: 0 }); }
  for (const s of [-1, 1]) for (const q of o.open ? [.012] : [.012, h - .012]) b.box(.028, .026, L, x + s * (w / 2 - .014), y + q, z, P, { bevel: 0 }); for (const e of [z0 + .014, z1 - .014]) for (const q of [.012, h - .012]) b.box(w, .026, .028, x, y + q, e, P, { bevel: 0 });
  if (!o.open) { for (const s of [-1, 1]) { b.box(w * .42, h * .82, .008, x + s * w * .23, y + h / 2, z0 + .004, col, { bevel: 0 }); for (const q of [.1, .3]) rod(b, [x + s * w * q, y + .04, z0 - .006], [x + s * w * q, y + h - .04, z0 - .006], .005, CHROME, { seg: 6 }); } for (let i = 0; i < 5; i++) b.box(w * .86, .006, .02, x, y + h - .006, z0 + L * (i + .5) / 5, P, { bevel: 0 }); }
}
/* four-cell missile launcher standing up out of its open container */
function launcher(b, x, y, z, w, h, L, col) {
  container(b, x, y, z, w, h, L, col, { open: 1 });
  const k = w * .84, len = L * .86, hinge = [x, y + h * .36, z - L * .3]; rod(b, [x - k * .56, hinge[1], hinge[2]], [x + k * .56, hinge[1], hinge[2]], .022, GUN, { seg: 12 });
  for (const s of [-1, 1]) { const p = [x + s * k * .36, y + h * .34, z + L * .22], q = [x + s * k * .36, y + h * .34 + len * .52, z - L * .3 + len * .3]; rod(b, p, add(p, sub(q, p), .55), .022, GUN, { seg: 10 }); rod(b, add(p, sub(q, p), .5), q, .013, steel(0x9aa0a4, .4), { seg: 10 }); }
  carry(b, frame(hinge, 0, -1.12, 0), () => {
    block(b, -k / 2, k / 2, -k * .5, k * .5, 0, len, .01, matt(0x7d868b, .5)); for (let i = 0; i < 5; i++) { const zz = len * (.08 + i * .21); for (const s of [-1, 1]) { b.box(.012, k * 1.02, .03, s * k * .505, 0, zz, GUN, { bevel: 0 }); b.box(k * 1.02, .012, .03, 0, s * k * .505, zz, GUN, { bevel: 0 }); } }
    for (const i of [-1, 1]) for (const j of [-1, 1]) { pipe(b, i * k * .245, j * k * .245, len - .02, len + .045, k * .215, .012, GUN, DARK, { seg: 20, deep: .6 }); drum(b, [i * k * .245, j * k * .245, len + .012], [0, 0, 1], k * .19, .012, WHITE, { seg: 20 }); drum(b, [i * k * .245, j * k * .245, len + .02], [0, 0, 1], k * .07, .012, ORANGE, { seg: 14 }); }
  });
}

const SHIP = {
  /* Saronic Corsair: deep-V hull with a stepped sheer, faceted trunk cabin with a long flush hatch, sloping radar
     arch, engine box on the low after deck; the gun on the hatch is ours */
  corsair(b) {
    const H1 = matt(0x7f8b92, .5), TOP = matt(0x99a2a6, .5), DECK = matt(0x838d92, .7), LITE = matt(0xb4bbbc, .46);
    const H = hull(b, [[-1.72, .5, .3, .46, .02, -.12], [-1.2, .545, .3, .5, .02, -.2], [-.72, .56, .3, .515, .02, -.24], [-.5, .565, .34, .52, .03, -.25], [-.24, .57, .5, .52, .04, -.25], [.05, .565, .545, .5, .06, -.25], [.6, .515, .575, .41, .11, -.24], [1.05, .4, .605, .26, .19, -.2], [1.4, .235, .63, .12, .3, -.1], [1.6, .105, .645, .045, .4, .06], [1.7, .02, .655, .01, .5, .3]], H1);
    /* rub rail, spray rails, toe rail */
    strake(b, H, -1.71, 1.69, .93, .93, .02, WIRE, 30); strake(b, H, -.2, 1.62, .02, .3, .017, H1); strake(b, H, .15, 1.64, .22, .52, .013, H1); strake(b, H, -1.7, 1.66, .02, .02, .014, H1, 24); strake(b, H, -.2, 1.66, 1, 1, .02, TOP, 20);
    for (const s of [-1, 1]) for (const [z, big] of [[.32, 1], [-1.1, .7]]) { const p = H.pt(z, .72), k = big; plate(b, [[-.045, -.13], [.045, -.13], [-.045, .13], [.045, .13]].flatMap(q => [[s * (p[0] + .012), p[1] + q[1] * k, z + q[0] * k], [s * (p[0] + .035), p[1] + q[1] * k, z + q[0] * k]]), .008, GUN); drum(b, [s * (p[0] + .03), p[1] + .085 * k, z], [1, 0, 0], .028 * k, .05, CHROME, { seg: 14 }); }
    { const n = 24; b.tube(Array.from({ length: n }, (_, i) => { const u = i / (n - 1), z = -.42 + u * 2.02, p = H.pt(z, .94); return [p[0] + .035, p[1] + .03 - Math.sin(u * PI * 3) ** 2 * .07, z]; }), .008, WIRE, { seg: 5, n: 60 }); }
    /* trunk cabin */
    const c0 = [[.4, .5, -.42], [.4, .54, .2], [.31, .59, .92], [.13, .63, 1.36]], c1 = [[.3, .86, -.4], [.3, .86, .24], [.2, .8, .74], [.06, .665, 1.3]];
    plate(b, [...c0, ...c1].flatMap(p => [p, [-p[0], p[1], p[2]]]).concat([[.4, .3, -.42], [-.4, .3, -.42]]), .014, TOP);
    plate(b, [[-.19, .865, -.2], [.19, .865, -.2], [-.19, .865, .26], [.19, .865, .26], [-.14, .815, .72], [.14, .815, .72], [-.18, .885, -.18], [.18, .885, -.18], [-.18, .885, .25], [.18, .885, .25], [-.13, .834, .69], [.13, .834, .69]], .006, LITE);
    for (const z of [-.08, .14]) for (const s of [-1, 1]) block(b, s * .2 - .025, s * .2 + .025, .862, .888, z - .03, z + .03, .006, GUN); for (const [x, z] of [[-.16, -.3], [.02, -.31]]) { b.lathe([[.034, 0], [.034, .05], [.05, .06], [.045, .095], [.001, .1]], x, .86, z, matt(0x25382c, .6), { axis: 'y', seg: 18 }); }
    for (const s of [-1, 1]) { sheet(b, 1, 1, (u, v) => [s * (.402 - v * .082 + .001), .55 + v * .26, -.3 + u * .24], LITE, { both: 1 }); drum(b, [s * .372, .67, -.1], [1, .25, 0], .012, .05, GUN); drum(b, [s * .36, .68, .28], [1, .25, 0], .036, .02, GUN, { seg: 16 }); drum(b, [s * .366, .682, .28], [1, .25, 0], .026, .02, GLOSS, { seg: 16 }); stencil(b, '24', aim([s * .372, .68, .52], [s, .28, .1]), .1, WIRE); }
    block(b, -.17, .17, .36, .76, -.44, -.415, .01, LITE); drum(b, [.11, .56, -.448], [0, 0, 1], .016, .03, GUN);
    /* after deck: engine box with oval grilles, hoops, cleats, stern drives */
    b.box(.98, .012, 1.16, 0, .305, -1.12, DECK, { bevel: 0 }); plate(b, [[-.33, .3, -1.66], [.33, .3, -1.66], [-.33, .3, -.92], [.33, .3, -.92], [-.28, .55, -1.6], [.28, .55, -1.6], [-.28, .55, -1.02], [.28, .55, -1.02]], .025, TOP); block(b, -.25, .25, .55, .575, -1.56, -1.06, .008, LITE); for (let i = 0; i < 4; i++) b.box(.4, .008, .02, 0, .58, -1.46 + i * .1, GUN, { bevel: 0 });
    for (const s of [-1, 1]) {
      carry(b, face([s * .312, .425, -1.31], s * HP, -.2), () => { b.rbox(.46, .11, .016, 0, 0, 0, GUN, { r: .05 }); b.box(.4, .075, .01, 0, 0, .008, grille(0x15181a), { bevel: 0 }); });
      b.tube([[s * .5, .3, -1.6], [s * .5, .46, -1.56], [s * .5, .47, -1.2], [s * .5, .47, -.95], [s * .5, .3, -.88]], .014, BLACK, { seg: 8, n: 22 }); drum(b, [s * .43, .33, -.8], [0, 0, 1], .016, .12, CHROME);
      block(b, s * .24 - .07, s * .24 + .07, -.12, .2, -1.86, -1.7, .02, BLACK); rod(b, [s * .24, .05, -1.84], [s * .24, -.2, -1.92], .045, BLACK, { seg: 10 }); drum(b, [s * .24, -.2, -1.99], [0, 0, 1], .075, .05, CHROME, { seg: 14 });
    }
    /* arch: ladder legs leaning aft, platform, domes, cameras, masts */
    const T = matt(0x808a90, .45);
    for (const s of [-1, 1]) {
      const a = [s * .47, .32, -.6], c = [s * .27, 1.12, -.78], d = [s * .44, .52, -.3]; rod(b, a, c, .021, T, { seg: 10 }); rod(b, d, add(a, sub(c, a), .72), .018, T, { seg: 10 }); rod(b, add(a, [0, 0, -.12]), add(c, [0, -.06, -.06]), .016, T, { seg: 10 });
      for (let i = 1; i < 5; i++) { const p = add(a, sub(c, a), i / 5.4); rod(b, p, add(p, [0, .01, -.11]), .009, T, { seg: 6 }); }
      eye(b, s * .33, 1.12, -.68, .042, s * .7); block(b, s * .37 - .03, s * .37 + .03, 1.03, 1.07, -.72, -.62, .008, GUN); whip(b, s * .25, 1.17, -.9, .42);
    }
    rod(b, [-.28, 1.12, -.78], [.28, 1.12, -.78], .021, T, { seg: 10 }); block(b, -.25, .25, 1.13, 1.155, -.9, -.55, .008, T); for (const s of [-1, 1]) rod(b, [s * .2, 1.12, -.62], [s * .3, .93, -.7], .012, T);
    dome(b, .02, 1.155, -.62, .17, .13); dome(b, .02, 1.3, -.62, .115, .12); drum(b, [.02, 1.292, -.62], [0, 1, 0], .05, .02, GUN); rod(b, [-.12, 1.15, -.86], [-.12, 1.3, -.88], .05, T, { seg: 14, r2: .04 });
    b.lathe([[.001, 0], [.05, 0], [.066, .02], [.066, .095], [.07, .1], [.07, .155], [.066, .16], [.066, .24], [.045, .285], [.001, .3]], -.12, 1.3, -.88, WHITE, { axis: 'y', seg: 22, crease: .9 }); b.lathe([[.071, .1], [.071, .155]], -.12, 1.3, -.88, GLOSS, { axis: 'y', seg: 22, open: 1 }); rod(b, [-.24, 1.15, -.92], [-.24, 1.62, -.95], .01, GUN); drum(b, [-.24, 1.63, -.95], [0, 1, 0], .018, .035, RED, { seg: 12 }); flag(b, .24, 1.14, -.94, .42);
    /* bow: tow eye, cleats, team flash */
    for (const s of [-1, 1]) { drum(b, [s * .1, .655, 1.42], [0, 0, 1], .012, .1, CHROME); slash(b, H.pt, s, .74, .13, .32, .86, .14, TEAM); slash(b, H.pt, s, .56, .06, .32, .86, .14, TEAM); }
    /* remote gun */
    b.part('turret', [0, .87, .2]); drum(b, [0, .905, .2], [0, 1, 0], .1, .05, GUN, { seg: 24 }); block(b, -.07, .07, .93, 1.0, .1, .3, .012, matt(0x7d868b, .5)); for (const s of [-1, 1]) block(b, s * .09 - .014, s * .09 + .014, .94, 1.08, .13, .28, .01, matt(0x7d868b, .5)); block(b, -.17, -.105, .96, 1.07, .08, .27, .01, BLACK); block(b, .106, .165, 1.0, 1.09, .16, .3, .01, BLACK); drum(b, [.136, 1.045, .305], [0, 0, 1], .024, .01, GLOSS, { seg: 14 });
    b.part('barrel', [0, 1.03, .22], 'turret'); block(b, -.045, .045, .99, 1.07, .06, .34, .012, GUN); b.lathe([[.024, .3], [.02, .36], [.015, .72], [.024, .73], [.024, .8], [.001, .8]], 0, 1.03, 0, GUN, { seg: 14 }); b.meta.muzzle = [0, 1.03, .82]; b.meta.recoil = .06; b.part('body');
  },
  /* Saronic Marauder: straight-stemmed bow under a faceted turtleback, small wheelhouse, raked tower mast, and a long
     flat working deck between bulwarks for containers, here missile launchers */
  marauder(b) {
    const H1 = matt(0x848c91, .56), H2 = matt(0x9da5a8, .52), DECK = matt(0x555c61, .82), LITE = matt(0xb3b9ba, .5), TRIM = matt(0x949c9f, .5);
    const ky = z => .5 + Math.max(0, z + .2) ** 1.1 * .058;
    const H = hull(b, [[-3.6, .7, .5, .66, .06, -.26], [-3, .73, .5, .69, .05, -.32], [-1.5, .74, .5, .7, .04, -.36], [0, .74, ky(0), .69, .05, -.36], [1.1, .69, ky(1.1), .56, .08, -.36], [2.0, .57, ky(2), .38, .12, -.34], [2.7, .41, ky(2.7), .21, .16, -.3], [3.2, .24, ky(3.2), .09, .2, -.24], [3.5, .1, ky(3.5), .03, .24, -.16], [3.62, .014, ky(3.62), .008, .28, -.08]], H1, { foul: .07 });
    /* lower strake, framed belt along the forward topsides */
    strake(b, H, -3.55, 3.5, .1, .16, .018, TRIM, 40); strake(b, H, -.6, 2.05, .46, .5, .014, TRIM); strake(b, H, -.6, 2.05, .9, .9, .014, TRIM); for (const s of [-1, 1]) for (let i = 0; i < 5; i++) { const z = -.45 + i * .56, p = H.pt(z, .47), q = H.pt(z + .2, .9); rod(b, [s * p[0], p[1], p[2]], [s * q[0], q[1], q[2]], .013, TRIM); }
    /* turtleback: knuckle to ridge */
    const T = spl([[-.12, .735, .505, .7, .52], [.3, .73, ky(.3), .6, .78], [.85, .71, ky(.85), .43, 1.05], [1.3, .67, ky(1.3), .39, 1.08], [2.1, .55, ky(2.1), .28, 1.07], [2.8, .385, ky(2.8), .155, .94], [3.3, .19, ky(3.3), .06, .82], [3.6, .02, ky(3.6), .008, .745]], 4);
    const tb = (z, t) => { let i = 0; while (i < T.length - 2 && T[i + 1][0] < z) i++; const p = T[i], q = T[i + 1], u = (z - p[0]) / (q[0] - p[0]), r = p.map((v, k) => v + (q[k] - v) * u); return [r[1] + (r[3] - r[1]) * t, r[2] + (r[4] - r[2]) * t, z]; };
    for (const s of [-1, 1]) { b.tube(Array.from({ length: 24 }, (_, i) => { const p = tb(-.1 + i / 23 * 3.66, 0); return [s * (p[0] + .004), p[1], p[2]]; }), .012, TRIM, { seg: 6, n: 60 }); b.tube(Array.from({ length: 16 }, (_, i) => { const p = tb(.3 + i / 15 * 3.2, 1); return [s * p[0], p[1], p[2]]; }), .008, LITE, { seg: 6, n: 40 }); }
    for (const q of [-1, 1]) sheet(b, 48, 5, (u, v) => { const p = tb(-.12 + u * 3.72, v); return [q * p[0], p[1], p[2]]; }, H2, { flip: q > 0 }); sheet(b, 48, 4, (u, v) => { const p = tb(-.12 + u * 3.72, 1); return [p[0] * (v * 2 - 1), p[1], p[2]]; }, H2);
    /* paint: two slashes across the knuckle, number, draught marks, mooring ports and anchor */
    for (const s of [-1, 1]) {
      slash(b, tb, s, 1.62, .15, 0, .62, .34, DARK); slash(b, H.pt, s, 1.4, .15, .42, 1, .22, DARK); slash(b, tb, s, 1.9, .15, 0, .62, .34, TEAM); slash(b, H.pt, s, 1.68, .15, .42, 1, .22, TEAM);
      { const z = 2.62, p = H.pt(z, .62), n = H.nrm(z, .62), N = n[0] < 0 ? n.map(v => -v) : n; stencil(b, '02', aim([s * (p[0] + .006), p[1], p[2]], [s * N[0], N[1], N[2]]), .16, PAINT); }
      for (const z of [-3.0, -2.35, -1.55]) { const p = H.pt(z, .86); carry(b, face([s * (p[0] + .008), p[1] + .02, z], s * HP), () => { b.rbox(.17, .09, .02, 0, 0, 0, TRIM, { r: .035 }); b.rbox(.13, .055, .024, 0, 0, .002, DARK, { r: .025 }); drum(b, [0, -.02, .01], [1, 0, 0], .014, .11, ORANGE); }); }
      { const p = H.pt(-.72, .84); carry(b, face([s * (p[0] + .006), p[1], -.72], s * HP), () => { b.rbox(.5, .05, .014, 0, 0, 0, DARK, { r: .02 }); for (let i = 0; i < 9; i++) b.box(.012, .05, .02, -.22 + i * .055, 0, .002, TRIM, { bevel: 0 }); }); }
      { const p = tb(2.72, .45); carry(b, aim([s * p[0], p[1], p[2]], [s * .8, .55, .3]), () => { b.rbox(.1, .16, .02, 0, 0, 0, DARK, { r: .04 }); rod(b, [0, .05, .012], [0, -.12, .03], .012, GUN); rod(b, [-.05, -.09, .03], [0, -.13, .035], .012, GUN); rod(b, [.05, -.09, .03], [0, -.13, .035], .012, GUN); }); }
      { const p = tb(3.05, .5); drum(b, [s * p[0], p[1], p[2]], [s * .8, .6, .2], .02, .02, DARK, { seg: 14 }); }
    }
    b.rbox(.12, .02, .16, 0, .952, 2.76, LITE, { r: .01, rx: .2 }); b.box(.07, .012, .09, 0, .965, 2.77, DARK, { bevel: 0, rx: .2 });
    /* working deck, bulwarks with stiffeners, stern gate, flush hatches */
    b.box(1.36, .014, 3.44, 0, .507, -1.86, DECK, { bevel: 0 });
    for (const s of [-1, 1]) { plate(b, [[s * .735, .49, -3.58], [s * .735, .49, -.5], [s * .72, .66, -3.56], [s * .72, .66, -.74], [s * .69, .49, -3.58], [s * .69, .49, -.5], [s * .69, .66, -3.56], [s * .69, .66, -.74]], .008, H1); rod(b, [s * .705, .664, -3.55], [s * .705, .664, -.75], .015, TRIM); for (let i = 0; i < 12; i++) b.box(.03, .13, .014, s * .678, .575, -3.42 + i * .235, H1, { bevel: 0 }); block(b, s * .62 - .05, s * .62 + .05, .51, .6, -1.98, -1.72, .01, LITE); }
    for (const x of [-.48, -.24, 0, .24, .48]) rod(b, [x, .5, -3.57], [x, .72, -3.57], .009, TRIM); for (const y of [.61, .72]) rod(b, [-.48, y, -3.57], [.48, y, -3.57], .009, TRIM);
    for (const [x, z] of [[-.5, -.42], [.5, -.42], [0, -.36], [.18, -1.94], [-.18, -1.94]]) { b.rbox(.15, .025, .11, x, .524, z, LITE, { r: .01 }); b.box(.05, .012, .02, x, .54, z, GUN, { bevel: 0 }); } for (const s of [-1, 1]) decal(b, up(s * .045, .516, -1.86), [[-.008, -1.6], [.008, -1.6], [.008, 1.6], [-.008, 1.6]], YEL);
    for (const s of [-1, 1]) { launcher(b, s * .33, .515, -2.78, .46, .42, 1.42, s > 0 ? matt(0xa9b0b2, .55) : matt(0x8f979b, .55)); container(b, s * .33, .515, -1.12, .46, .42, 1.3, s > 0 ? matt(0x8f979b, .55) : matt(0xa9b0b2, .55)); }
    decal(b, up(.33, .94, -1.12, HP), [[-.36, -.07], [.36, -.07], [.36, .07], [-.36, .07]], TEAM);
    /* wheelhouse */
    const W = [[.27, 1.0, 1.02], [.27, 1.0, 1.52], [.17, 1.0, 1.68]], V = [[.235, 1.31, 1.04], [.235, 1.31, 1.46], [.145, 1.31, 1.585]]; plate(b, [...W, ...V].flatMap(p => [p, [-p[0], p[1], p[2]]]), .01, LITE); block(b, -.25, .25, 1.305, 1.33, 1.02, 1.6, .008, H2);
    const pane = (p, q, r, t) => sheet(b, 1, 1, (u, v) => { const f = (a, c) => a.map((x, i) => x + (c[i] - x) * u), lo = f(p, q), hi = f(r, t); return lo.map((x, i) => x + (hi[i] - x) * v); }, GLOSS, { both: 1 }), mixp = (a, c, u) => a.map((x, i) => x + (c[i] - x) * u);
    for (const s of [-1, 1]) { const g = (a, c, lift) => (u, v) => { const p = mixp(mixp(W[a], W[c], u), mixp(V[a], V[c], u), v), d = lift; return [s * (p[0] + d), p[1] + d * .2, p[2] + (c === 2 ? d : 0)]; }; for (const [a, c, us] of [[0, 1, [[.06, .32], [.37, .64], [.69, .95]]], [1, 2, [[.08, .92]]]]) for (const [u0, u1] of us) { const k = g(a, c, .004); pane(k(u0, .45), k(u1, .45), k(u0, .86), k(u1, .86)); } }
    for (const s of [-1, 1]) pane([s * .012, 1.142, 1.644], [s * .15, 1.142, 1.644], [s * .012, 1.268, 1.606], [s * .135, 1.268, 1.606]); for (const s of [-1, 1]) { rod(b, [s * .2, 1.33, 1.1], [s * .2, 1.42, 1.1], .012, TRIM); drum(b, [s * .2, 1.44, 1.1], [0, 1, 0], .022, .05, s > 0 ? lamp(0x20e050, .8) : RED, { seg: 12 }); } drum(b, [0, 1.36, 1.45], [0, 0, 1], .035, .06, GUN, { seg: 16 }); drum(b, [0, 1.36, 1.482], [0, 0, 1], .028, .006, LED, { seg: 16 });
    /* tower mast leaning aft, exhausts, wings of sensors */
    plate(b, [[-.17, .9, .42], [.17, .9, .42], [-.17, .9, .92], [.17, .9, .92], [-.085, 1.98, .28], [.085, 1.98, .28], [-.085, 1.98, .5], [.085, 1.98, .5]], .012, H1); plate(b, [[-.18, 1.0, .9], [.18, 1.0, .9], [-.04, 1.55, .66], [.04, 1.55, .66], [-.04, 1.0, 1.06], [.04, 1.0, 1.06]], .01, H2); for (const s of [-1, 1]) for (const [y, z] of [[1.25, .52], [1.55, .47]]) b.box(.012, .16, .1, s * (.17 - (y - .9) * .079 + .003), y, z, grille(0x2a2e31), { bevel: 0, rz: s * .078 });
    for (const [y, w, z] of [[1.62, .5, .44], [2.0, .34, .38]]) { plate(b, [[-w, y, z - .04], [w, y, z - .04], [-w * .8, y, z + .12], [w * .8, y, z + .12], [-.1, y, z - .14], [.1, y, z - .14], [-w, y + .03, z - .04], [w, y + .03, z - .04], [-w * .8, y + .03, z + .12], [w * .8, y + .03, z + .12], [-.1, y + .04, z - .14], [.1, y + .04, z - .14]], .006, H2); for (const s of [-1, 1]) rod(b, [s * .06, y - .2, z], [s * w * .8, y, z + .04], .012, H1); }
    for (const s of [-1, 1]) { eye(b, s * .4, 1.72, .5, .055, s * .5); drum(b, [s * .4, 1.665, .5], [0, 1, 0], .035, .04, GUN); dome(b, s * .23, 1.65, .5, .075, .12); whip(b, s * .47, 1.65, .4, .5); drum(b, [s * .27, 2.05, .4], [0, 1, 0], .022, .06, WHITE, { seg: 14 }); rod(b, [s * .3, .94, .56], [s * .3, 1.3, .5], .045, GUN, { seg: 14 }); drum(b, [s * .3, 1.302, .5], [0, 1, -.1], .036, .008, DARK, { seg: 14 }); }
    b.part('radar', [0, 2.13, .42]); drum(b, [0, 2.09, .42], [0, 1, 0], .05, .09, WHITE, { seg: 18 }); block(b, -.36, .36, 2.135, 2.2, .385, .455, .014, WHITE); b.box(.68, .03, .006, 0, 2.168, .458, matt(0x3b5a86, .4), { bevel: 0 }); b.part('body');
    rod(b, [0, 2.0, .32], [0, 2.62, .22], .022, H1, { seg: 10, r2: .014 }); for (const [y, w] of [[2.38, .22], [2.54, .14]]) { rod(b, [-w, y, .26], [w, y, .26], .01, H1); for (const s of [-1, 1]) { rod(b, [s * w, y, .26], [s * w, y + .1, .26], .007, GUN); dome(b, s * w * .55, y + .005, .26, .026, .045); } } drum(b, [0, 2.65, .215], [0, 1, 0], .02, .05, LED, { seg: 12 }); flag(b, .1, 1.98, .24, .4);
    b.meta.muzzle = [.33, 1.95, -2.62];
  },
  /* Anduril Dive-XL: soft-edged slab of a hull, big flush payload panels, shark-fin mast, X tail and ducted propeller */
  divexl(b) {
    const SKIN = [0x191b1d, 0, 0, .3, 0, .34, 13], PANEL = [0x3c4144, 0, 0, .15, 0, .6, 18], SEAM = [0x0a0b0c, 0, 0, 0, 0, .8, -1];
    const rows = spl([[2.5, .5, -.42, .0, 2.8], [2.47, .68, -.52, .1, 3], [2.34, .9, -.64, .24, 3.3], [2.05, 1.06, -.71, .34, 3.8], [1.6, 1.14, -.74, .38, 4.4], [1.2, 1.15, -.74, .385, 4.6], [-.95, 1.15, -.74, .385, 4.6], [-1.35, 1.04, -.67, .32, 3.8], [-1.75, .76, -.52, .16, 2.9], [-2.1, .44, -.37, .01, 2.3], [-2.32, .28, -.3, -.06, 2]], 4);
    b.loft(rows.map(q => fus(...q, 0, 40)), 0, 0, 0, SKIN, { crease: 1.2 });
    const ring = (z, r = .007) => { const i = rows.findIndex((q, k) => k < rows.length - 1 && q[0] >= z && rows[k + 1][0] <= z), p = rows[i], q = rows[i + 1], t = (z - p[0]) / (q[0] - p[0]), m = p.map((v, k) => v + (q[k] - v) * t), P = fus(z, m[1] + .002, m[2] - .001, m[3] + .001, m[4], 0, 40).pts; b.tube([...P, P[0]].map(v => [v[0], v[1], z]), r, SEAM, { seg: 4, n: 90 }); };
    for (const z of [2.2, 1.42, -.6, -1.5]) ring(z);
    skin2(b, rows, 1.38, -.56, -.56, .2, PANEL, { d: .006 });
    for (const s of [-1, 1]) {
      const X = s * .583, N = [s, 0, 0]; bolts(b, [X, .15, 1.34], [X, .15, -.5], N, 15, .011, CHROME); bolts(b, [X, -.5, 1.34], [X, -.5, -.5], N, 15, .011, CHROME); bolts(b, [X, .08, 1.34], [X, -.42, 1.34], N, 5, .011, CHROME); bolts(b, [X, .08, -.5], [X, -.42, -.5], N, 5, .011, CHROME); rod(b, [s * .583, -.17, -.64], [s * .583, -.17, -.95], .004, SEAM); rod(b, [s * .585, -.17, 1.44], [s * .565, -.17, 1.95], .004, SEAM);
      stencil(b, 'XL-04', face([s * .59, -.02, .78], s * HP), .15, PAINT); carry(b, face([s * .59, -.18, -.36], s * HP, 0, HP), () => stencil(b, '463-497', frame([0, 0, 0]), .07, PAINT)); decal(b, face([s * .588, .02, .1], s * HP), [[-.2, -.055], [.2, -.055], [.24, .055], [-.16, .055]], TEAM);
      decal(b, face([s * .589, .15, 1.31], s * HP), s > 0 ? [[-.05, .04], [.02, .04], [.02, -.04]] : [[.05, .04], [-.02, .04], [-.02, -.04]], PAINT);
      /* bow plane on its root disc */
      drum(b, [s * .585, -.02, 1.06], [1, 0, 0], .09, .02, SKIN, { seg: 24 }); foil(b, [{ x: s * .56, y: -.02, z: 1.22, c: .32, t: .13 }, { x: s * 1.02, y: -.02, z: 1.13, c: .2, t: .13 }], SKIN); foil(b, [{ x: s * 1.0, y: -.02, z: 1.137, c: .212, t: .135 }, { x: s * 1.035, y: -.02, z: 1.127, c: .195, t: .13 }], TEAM);
      /* thruster ports, chin sonar, lifting eyes */
      drum(b, [s * .5, -.34, 2.06], [s, 0, .25], .085, .03, GUN, { seg: 24 }); drum(b, [s * .507, -.34, 2.062], [s, 0, .25], .066, .03, DARK, { seg: 24 }); drum(b, [s * .25, .388, -.3], [0, 1, 0], .035, .015, CHROME, { seg: 16 }); drum(b, [s * .25, .388, 1.15], [0, 1, 0], .035, .015, CHROME, { seg: 16 });
    }
    b.rbox(.42, .07, .3, 0, -.755, 1.5, BLACK, { r: .03 }); drum(b, [0, -.2, 2.5], [0, 0, 1], .13, .02, BLACK, { seg: 28 }); drum(b, [.2, .02, 2.42], [.3, .2, 1], .035, .03, GLOSS, { seg: 16 }); drum(b, [-.2, .02, 2.42], [-.3, .2, 1], .035, .03, GLOSS, { seg: 16 });
    /* fin mast: concave leading edge, flat tip with antennas */
    carry(b, frame([0, 0, 0], 0, 0, HP), () => { foil(b, [{ x: .35, y: 0, z: 1.62, c: .98, t: .1 }, { x: .43, y: 0, z: 1.44, c: .78, t: .12 }, { x: .56, y: 0, z: 1.28, c: .64, t: .13 }, { x: .76, y: 0, z: 1.13, c: .56, t: .13 }, { x: .98, y: 0, z: 1.05, c: .56, t: .12 }], SKIN); foil(b, [{ x: .8, y: 0, z: 1.122, c: .567, t: .136 }, { x: .86, y: 0, z: 1.1, c: .567, t: .134 }], TEAM); });
    drum(b, [0, 1.0, .9], [0, 1, 0], .03, .06, WHITE, { seg: 16 }); drum(b, [0, 1.0, .74], [0, 1, 0], .018, .09, GLOSS, { seg: 14 }); rod(b, [0, .37, 1.75], [0, .72, 1.73], .012, GUN); drum(b, [0, .73, 1.73], [0, 1, 0], .018, .04, RED, { seg: 12 });
    for (const z of [-1.0, .3]) b.rbox(.24, .02, .2, 0, .386, z, [0x24272a, 0, 0, .2, 0, .5, -1], { r: .008 });
    /* X tail, each blade with a warning band */
    for (let i = 0; i < 4; i++) carry(b, frame([0, -.18, 0], 0, 0, PI / 4 + i * HP), () => { foil(b, [{ x: .1, y: 0, z: -1.36, c: .95, t: .08 }, { x: .5, y: 0, z: -1.6, c: .74, t: .09 }, { x: .92, y: 0, z: -1.98, c: .5, t: .09 }], SKIN); for (let k = 0; k < 4; k++) foil(b, [{ x: .56 + k * .035, y: 0, z: -1.652 - k * .032, c: .706 - k * .02, t: .1 }, { x: .595 + k * .035, y: 0, z: -1.684 - k * .032, c: .686 - k * .02, t: .1 }], k % 2 ? WHITE : [0xb0261c, 0, 0, 0, 0, .5, -1]); });
    b.lathe([[.27, -.12], [.3, -.1], [.315, .02], [.3, .12], [.285, .12], [.275, .02], [.27, -.12]], 0, -.18, -2.42, BLACK, { seg: 36, crease: .6 }); for (let i = 0; i < 3; i++) { const a = i / 3 * TAU + .3; rod(b, [0, -.18, -2.36], [Math.cos(a) * .28, -.18 + Math.sin(a) * .28, -2.36], .016, SKIN); }
    b.part('prop', [0, -.18, -2.42]); b.lathe([[.001, -.14], [.05, -.1], [.07, 0], [.07, .1]], 0, -.18, -2.42, GUN, { seg: 18 }); for (let i = 0; i < 7; i++) { const a = i / 7 * TAU, c = Math.cos(a), s = Math.sin(a); plate(b, [[.05, .02, .02], [.05, -.02, -.02], [.255, .05, .03], [.255, -.035, -.03], [.05, .026, .02], [.255, .056, .03]].map(p => [p[0] * c - p[1] * s, -.18 + p[0] * s + p[1] * c, -2.42 + p[2]]), .003, steel(0x8a7a52, .3)); } b.part('body');
    b.meta.sub = 1; b.meta.lift = .3; b.meta.muzzle = [0, -.3, 2.6];
  },
  /* Marine Corps ALPV: a low plank of a hull under a tube arch with radar and camera */
  alpv(b) {
    const H1 = matt(0x98a6b0, .5), DECK = matt(0x656f76, .86), LITE = matt(0x9aa5ac, .55), T = matt(0x4a5156, .5);
    const H = hull(b, [[-2.72, .42, .2, .4, .02, -.2], [-2.2, .44, .2, .42, .02, -.24], [.2, .445, .205, .42, .02, -.26], [1.2, .42, .225, .37, .03, -.25], [1.9, .33, .255, .24, .06, -.2], [2.35, .215, .285, .11, .1, -.1], [2.62, .12, .305, .04, .16, .04], [2.74, .06, .315, .015, .22, .12]], H1, { foul: .015 });
    strake(b, H, -2.71, 2.73, .96, .96, .018, WIRE, 34); strake(b, H, -2.7, 2.72, .5, .55, .008, LITE, 24); b.box(.86, .03, .02, 0, .185, -2.725, WIRE, { bevel: 0 }); b.box(.72, .09, .012, 0, .09, -2.726, LITE, { bevel: 0 });
    b.loft(spl([[-2.68, .405, .208], [.2, .43, .213], [1.2, .405, .233], [1.9, .315, .263], [2.35, .2, .293], [2.7, .05, .322]], 3).map(r => ({ at: r[0], pts: [[r[1], r[2] - .03], [r[1], r[2] + .006], [-r[1], r[2] + .006], [-r[1], r[2] - .03]] })), 0, 0, 0, DECK, { crease: .4 });
    /* cargo hatches, dogs, cleats, bow loop */
    for (const [z, L] of [[-.18, .9], [.86, .9]]) { b.rbox(.62, .03, L, 0, .232, z, LITE, { r: .012 }); b.box(.56, .008, L - .06, 0, .249, z, DECK, { bevel: 0 }); for (const s of [-1, 1]) for (let i = 0; i < 4; i++) block(b, s * .31 - .012, s * .31 + .026, .232, .262, z - L * .38 + i * L * .25 - .02, z - L * .38 + i * L * .25 + .02, .004, GUN); }
    b.rbox(.4, .025, .5, 0, .268, 1.72, LITE, { r: .01, rx: -.045 }); b.rbox(.5, .025, .4, 0, .225, -2.45, LITE, { r: .01 }); decal(b, up(0, .256, -.18), [[-.12, -.36], [.12, -.36], [.12, .36], [-.12, .36]], TEAM); stencil(b, 'A-3', up(0, .256, .86, PI), .2, PAINT);
    for (const s of [-1, 1]) for (const z of [-2.2, -.75, .3, 1.42]) { const p = H.pt(z, 1); drum(b, [s * (p[0] - .05), p[1] + .03, z], [0, 0, 1], .01, .1, CHROME); } b.tube([[-.12, .3, 2.5], [-.1, .4, 2.62], [0, .42, 2.68], [.1, .4, 2.62], [.12, .3, 2.5]], .014, WIRE, { seg: 8, n: 20 });
    /* arch */
    const z = -1.42; b.tube([[-.38, .2, z], [-.38, .7, z], [-.375, 1.05, z], [-.27, 1.2, z], [0, 1.215, z], [.27, 1.2, z], [.375, 1.05, z], [.38, .7, z], [.38, .2, z]], .026, T, { seg: 10, n: 60 }); for (const s of [-1, 1]) { rod(b, [s * .38, .72, z], [s * .38, .21, z + .52], .018, T, { seg: 8 }); rod(b, [s * .38, .72, z], [s * .38, .21, z - .42], .018, T, { seg: 8 }); for (const [q, w] of [[z, .06], [z + .52, .045], [z - .42, .045]]) drum(b, [s * .38, .22, q], [0, 1, 0], w, .02, GUN, { seg: 16 }); eye(b, s * .3, 1.13, z + .05, .036, s * .9); }
    block(b, -.12, .12, 1.225, 1.25, z - .1, z + .12, .006, T); dome(b, 0, 1.25, z + .01, .2, .1); rod(b, [.02, 1.35, z], [.02, 1.58, z], .014, T); drum(b, [.02, 1.6, z], [0, 1, 0], .03, .05, WHITE, { seg: 14 }); rod(b, [0, 1.2, z], [0, 1.12, z], .02, T); b.sph(.055, 0, 1.075, z, BLACK, { seg: 18 }); drum(b, [0, 1.07, z + .045], [0, 0, 1], .03, .03, GLOSS, { seg: 16 }); whip(b, -.36, 1.08, z - .03, .72); whip(b, -.2, 1.2, z, .4); flag(b, .37, 1.0, z - .03, .6); block(b, -.41, -.35, .66, .74, z - .035, z + .035, .006, YEL);
    /* fender ball, vent housings with cowls, satellite plate on its post */
    b.sph(.16, 0, .385, z + .2, ORANGE, { seg: 28 }); drum(b, [0, .55, z + .2], [0, 1, 0], .025, .05, WIRE);
    for (const s of [-1, 1]) { plate(b, [[s * .13, .21, z + .3], [s * .34, .21, z + .3], [s * .13, .21, z - .02], [s * .34, .21, z - .02], [s * .14, .4, z + .26], [s * .33, .4, z + .26], [s * .14, .4, z + .02], [s * .33, .4, z + .02]], .012, LITE); drum(b, [s * .235, .43, z + .1], [0, 1, 0], .05, .09, LITE, { seg: 18 }); carry(b, frame([s * .235, .49, z + .1]), () => { b.sph(.055, 0, 0, 0, LITE, { seg: 16 }); drum(b, [0, .005, -.045], [0, 0, -1], .046, .03, LITE, { seg: 18 }); drum(b, [0, .005, -.058], [0, 0, -1], .038, .008, DARK, { seg: 18 }); }); }
    rod(b, [0, .2, -2.12], [0, .5, -2.12], .035, LITE, { seg: 14, r2: .028 }); carry(b, frame([0, .53, -2.12], .5, .22, 0), () => { b.rbox(.4, .024, .26, 0, 0, 0, WHITE, { r: .01 }); b.box(.37, .004, .23, 0, .0135, 0, [0x2c3034, 0, 0, .1, 0, .4, -1], { bevel: 0 }); }); block(b, -.3, -.12, .235, .3, -2.4, -2.24, .01, GUN); block(b, .14, .3, .21, .27, -1.95, -1.78, .01, GUN);
  }
};
export const autoShip = (b, type) => SHIP[type](b);
export const isAutoShip = type => type in SHIP;
