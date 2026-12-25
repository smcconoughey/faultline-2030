/* Machines flying or announced for about 2030, each fielded by one general. Forward is +z. */
import { HP, PI } from '../util.js';
import { JET, foil, spl, glow } from './air.js';
import { HOLE, cv, cvm, grow } from './west_kit.js';
import { A, NOZ, RED, GRN, hull, onSkin, skin, skin2, seam } from './west_air.js';

/* F-47, in metres. What the Air Force's two pictures show was solved from both at once with one symmetrical shape: a blunt shovel
   nose 2.1 m wide, its edges, the canards and the wings all swept 40 degrees and parallel, canards 11 degrees up right behind the
   nose, the wing root 4.5 m back, a bubble canopy with a front sill of three points and two arcs.
   Assumed, because no picture shows it: length and span, everything behind the wing's leading edge (drawn with the same two edge
   directions), intakes under the shoulders as on Boeing's own naval sister design, flat exhausts on top, no tails. */
function f47(b) {
  const G = A(0x7c8996, .2, .5), G2 = A(0x65727f, .2, .5), G3 = A(0x47525c, .2, .5), E = A(0xc2cad0, .15, .45), D = A(0x33383c, .4, .55), CU = [0x9a5a22, 0, 0, .95, 0, .07];
  const H = 1.2, S = .84, z = m => 9.0 - m, LE = x => 4.5 + S * (x - 2), Y = x => H + .02 + Math.max(0, x - 1.6) * .14;
  /* body: a flat wedge of a nose, straight flanks up to the canopy sill, then shoulders that fall away hollow into the wings */
  const nose = [[0, .03, .02, .02, 0, 1.2, 1.2], [.28, .7, .14, .07, 0, 1.15, 1.2], [.55, 1.39, .27, .13, 0, 1.12, 1.2], [.83, 2.1, .4, .19, 0, 1.12, 1.25]];
  const back = spl([[.83, 2.1, .4, .19, 0, 1.12, 1.25], [1.13, 2.17, .61, .25, 0, 1.2, 1.4], [1.35, 2.23, .74, .3, 0, 1.25, 1.5], [1.6, 2.3, .86, .34, 0, 1.3, 1.6], [2.1, 2.44, .95, .42, 0, 1.36, 1.8], [3, 2.8, .88, .52, 0, 1.25, 2], [4, 3.5, .76, .6, .01, 1.05, 2.3], [5.4, 4.6, .66, .68, .02, .94, 2.5], [7.2, 5.4, .6, .74, .03, .9, 2.6], [9.2, 5.4, .56, .74, .04, .92, 2.6], [11.2, 4.7, .5, .68, .04, 1, 2.4], [13, 3.7, .44, .55, .04, 1.3, 2.2], [14.4, 3.05, .33, .4, .02, 1.7, 2]], 3);
  const fr = nose.concat(back.slice(1)).map(q => [z(q[0]), q[1], q[2], q[3], H + q[4], q[5], q[6]]); hull(b, fr, G, { crease: .6 });
  /* canopy: a smooth bubble, the glass cut out of it to a sill of three points joined by arcs */
  const cn = spl([[.95, .5, .1, .3, .34, 2], [1.3, .98, .3, .3, .4, 2], [1.7, 1.24, .5, .3, .46, 2.05], [2.2, 1.42, .6, .3, .54, 2.1], [2.8, 1.46, .64, .3, .6, 2.1], [3.5, 1.36, .58, .3, .64, 2.1], [4.4, 1.08, .42, .3, .68, 2.1], [5.4, .74, .27, .3, .7, 2.1], [6.6, .5, .16, .3, .7, 2.1]], 4).map(q => [z(q[0]), q[1], q[2], q[3], H + q[4], q[5]]); hull(b, cn, G);
  const sp = spl([[3.4, 1.2, .5, .3, .5, 2], [4.6, 1.35, .5, .3, .5, 2], [6, 1.45, .46, .3, .46, 2], [8, 1.4, .42, .3, .42, 2], [10, 1.25, .36, .3, .38, 2], [12, 1, .26, .3, .32, 2], [13.4, .5, .08, .2, .3, 2]], 3).map(q => [z(q[0]), q[1], q[2], q[3], H + q[4], q[5]]); hull(b, sp, G);
  const lerp = (L, a) => { let i = 0; while (i < L.length - 2 && L[i + 1][0] < a) i++; const t = Math.min(1, Math.max(0, (a - L[i][0]) / (L[i + 1][0] - L[i][0]))); return L[i][1] + (L[i + 1][1] - L[i][1]) * t; };
  const front = a => { a = a > HP ? PI - a : a; const t = (a - .2) / (HP - .2); return t < 0 ? 1.66 + (.2 - a) * 3.4 : 1.66 - .46 * t + .17 * Math.sin(PI * t); }, rear = a => { a = a > HP ? PI - a : a; return lerp([[.05, 3.1], [.3, 3.75], [.7, 4.25], [1.1, 4.6], [HP, 4.75]], a); };
  const cut = (d, col, g = 0) => { const n = 34, m = 16, a = i => .05 + (PI - .1) * i / n, st = []; for (let j = 0; j <= m; j++) { const p = []; for (let i = 0; i <= n; i++) p.push([i, 1]); for (let i = n; i >= 0; i--) p.push([i, 0]); st.push({ at: j / m, pts: p }); }
    b.loft(st, 0, 0, 0, col, { crease: 1.2, warp: (i, k, v) => { const f = front(a(i)) - g, r = rear(a(i)) + g; const q = z(r + (f - r) * v); return [...onSkin(cn, q, a(i), k > .5 ? d : -.03), q]; } }); };
  cut(.012, G3, .06); cut(.026, CU);
  /* the paler edge that runs along nose, canards and wings */
  for (const [u, v] of [[-.3, .34], [PI - .34, PI + .3]]) skin(b, fr, z(.12), z(4.3), u, v, E, { d: .008 });
  /* spine doors and panels, their teeth parallel to the wing edges */
  skin(b, sp, z(6.7), z(7.7), HP - .6, HP + .6, G2, { d: .012, slant: S }); skin(b, sp, z(8.5), z(10.9), HP - .5, HP + .5, G2, { d: .01, slant: S }); seam(b, fr, z(2.02), .36, PI - .36, G3, .018);
  for (const m of [5.5, 9.4]) for (const r of [fr, sp]) skin(b, r, z(m), z(m + .035), .3, PI - .3, G3, { d: .006, slant: S });
  skin2(b, fr, z(6.1), z(8.1), .5, .84, G2, { d: .01 }); skin2(b, fr, z(9.2), z(11.6), .5, .95, G2, { d: .01 }); skin2(b, fr, z(3.1), z(4.0), .5, .86, G2, { d: .008 });
  skin(b, fr, z(1.3), z(2.1), -HP - .4, -HP + .4, [0x1a2026, 0, 0, .6, 0, .12], { d: .02 });
  b.sym(s => {
    /* canard: stands clear of the wing, its tip cut parallel to the other side's edges */
    const cx = 1.05, c0 = { x: s * cx, y: H + .02, z: z(1.58), c: 1.75, t: .045 }, cy = x => H + .02 + (x - cx) * .19, ca = (x, c, t = .045) => ({ x: s * x, y: cy(x), z: z(1.58 + S * (x - cx)), c, t });
for (const [r, col, k] of [[[.1, 1], G, 0], [[0, .12], E, .002], [[.62, 1], G2, .002]]) foil(b, [{ ...c0, t: .045 + k }, ca(1.95, 1.3, .045 + k), ca(2.3, 1.13, .045 + k), ca(2.84, .12, .045 + k)], col, { r });
    /* wing: leading edge, two trailing edges parallel to one leading edge or the other, slanted tip */
    const xc = 4.75, zc = LE(xc) + 3.7, xl = 7.8, xt = xl - 3.7 / (2 * S), TE = x => x < xc ? zc + S * (xc - x) : x < xt ? zc + S * (x - xc) : LE(xl) + S * (xl - x), w = (x, k = 0) => { const c = Math.max(.1, TE(x) - LE(x)); return { x: s * x, y: Y(x), z: z(LE(x)), c, t: Math.min(.05, .34 / c) * Math.min(1, .35 + (xl - x) * .5) + k }; };
    const X = [1.3, 2, 3, 4, xc, xt], span = (u, v) => [...new Set([u, ...X.filter(x => x > u && x < v), v])], P = (u, v, r, col, k) => foil(b, span(u, v).map(x => w(x, k)), col, { r });
    P(1.3, xt, [.035, .85], G); P(1.3, xt, [0, .05], E); P(1.3, 2.1, [.845, 1], G); P(2.1, xt, [.845, 1], G2); P(2.1, xt, [.842, .856], G3, .003);
    foil(b, [xt, 6.3, 7.0, 7.5, xl].map(x => w(x)), 't');
    for (const x of [2.1, xc, xt - .05]) P(x, x + .045, [.05, .99], G3, .004); P(2.1, 4.7, [.14, .15], G3, .003); P(2.3, 3.1, [.22, .5], G2, .004); P(3.2, 4.6, [.56, .78], G2, .004); P(5, 5.45, [.25, .7], G2, .004); P(2.3, 2.9, [.58, .76], A(0x94a0ab, .2, .5), .004);
    b.box(.07, .07, .2, s * 7.5, Y(7.5), z(LE(7.5) + .1), s > 0 ? RED : GRN);
    /* intake under the shoulder */
    cv(b, [[.62, -.1, 4.7], [1.75, -.04, 5.1], [.62, -.78, 5.1], [1.5, -.74, 5.45], [.5, -.1, 9.5], [1.9, -.1, 9.5], [.5, -.84, 8.5], [1.5, -.8, 8.5], [.5, -.5, 11.5], [1.5, -.45, 11.5]].map(q => [s * q[0], H + q[1], z(q[2])]), G, { bv: .03 });
    cv(b, [[.74, -.24, 4.77], [1.6, -.18, 5.06], [.74, -.68, 5.02], [1.42, -.65, 5.36]].flatMap(q => [[s * q[0], H + q[1], z(q[2] - .012)], [s * q[0], H + q[1], z(q[2] + .2)]]), HOLE, { bv: .004 });
    /* exhaust: a slit in the top of the tail over a dark deck that ends in a tooth */
    cv(b, [[.1, .3, 12.9], [1.42, .2, 12.9], [.1, .4, 13.9], [1.3, .31, 13.9], [.1, .08, 14.0], [1.36, .04, 14.0]].map(q => [s * q[0], H + q[1], z(q[2])]), G2, { bv: .03 });
    b.box(1.14, .17, .05, s * .72, H + .24, z(13.93), glow(0xff8a30)); b.box(1.2, .03, .1, s * .72, H + .345, z(13.92), G3);
    cv(b, [[.05, .15, 13.8], [1.46, .13, 13.8], [.05, .03, 15.0], [1.4, .03, 15.0], [.72, .0, 15.62], [.05, -.36, 13.8], [1.4, -.34, 13.8], [.72, -.1, 15.55], [.05, -.12, 14.95], [1.38, -.12, 14.95]].map(q => [s * q[0], H + q[1], z(q[2])]), D, { bv: .02 });
    for (let i = 0; i < 3; i++) b.box(.03, .05, .95, s * (.4 + i * .32), H + .13, z(14.42), NOZ, { rx: .09 });
  });
  /* weapon bay doors along the belly */
  cvm(b, [[.02, -.8, 5.6], [.46, -.8, 5.6], [.02, -.86, 5.3], [.02, -.86, 10.2], [.46, -.83, 10.2], [.02, -.88, 10.5]].map(q => [q[0], H + q[1], z(q[2])]), G2, { bv: .01 });
  b.meta.muzzle = [.8, H - .7, 1.5]; b.meta.muzzle2 = [-.8, H - .7, 1.5]; b.meta.mh = 2.6; b.meta.exhaust = [[.72, H + .24, z(14.1)], [-.72, H + .24, z(14.1)]];
  grow(b, .54);
}
Object.assign(JET, { f47 });
