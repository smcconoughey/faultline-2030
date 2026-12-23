/* Aircraft redrawn from photographs and measurements; loaded after west_air.js and east_air.js and replaces the ones of the same name. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { JET, naca, foil, fin, mix, lens, spl, missile } from './air.js';
import { lat, cv, HOLE } from './west_kit.js';

const TAU = PI * 2, A = (hex, m = .3, r = .55) => [hex, 0, 0, m, 0, r], N = 32;
const sec = q => ({ at: q[0], pts: lens(q[1], q[2], q[3], q[4], q[5], q[6], 0, N) });
const at = (R, z) => { let i = 0; while (i < R.length - 2 && R[i + 1][0] > z) i++; const a = R[i], c = R[i + 1], t = Math.min(1, Math.max(0, (z - a[0]) / (c[0] - a[0]))); return a.map((v, k) => v + (c[k] - v) * t); };
const onSkin = (R, z, a, d) => { const p = sec(at(R, z)).pts, u = ((a / TAU * N) % N + N) % N, i = Math.floor(u), f = u - i, q = p[i], r = p[(i + 1) % N], tx = r[0] - q[0], ty = r[1] - q[1], l = Math.hypot(tx, ty) || 1; return [q[0] + tx * f + ty / l * d, q[1] + ty * f - tx / l * d]; };
/* panel lying on the skin; edge(z) gives its two section angles, so outlines can step and slant */
const skin = (b, R, zs, edge, col, d = .008) => b.loft(zs.map(z => { const [a0, a1] = edge(z), m = 10, pts = []; for (let i = 0; i <= m; i++) pts.push(onSkin(R, z, a0 + (a1 - a0) * i / m, d)); for (let i = m; i >= 0; i--) pts.push(onSkin(R, z, a0 + (a1 - a0) * i / m, -.02)); return { at: z, pts }; }), 0, 0, 0, col, { crease: 1 });

Object.assign(JET, {
  /* YFQ-44A, from the October 2025 flight photographs. Body length : span : depth = 1 : .66 : .127. Chined shark nose, raked trapezoid
     intake under the belly, cropped wing from half length, one fin and small tailplanes right at the end. No cockpit. */
  fury2(b) {
    const G1 = A(0x6c7174), G2 = A(0x5b6063), DK = A(0x2c3238), DK2 = A(0x22272b), BLK = A(0x14171a, .2, .6), YEL = A(0xd8b93a, 0), MIS = A(0xd9dad6, .1), PYL = A(0x5c6266), L = 7.6, C = .72, Z = f => L / 2 - L * f, u = L / 10;
    /* stations: fraction of length, width, height above and below the chine, chine height, roundness above and below */
    const R = spl([[0, .03, .03, .02, 0, 1.6, 1.6], [.04, .34, .17, .07, .01, 1.35, 1.5], [.1, .74, .34, .13, .03, 1.3, 1.5], [.18, 1.12, .54, .18, .05, 1.35, 1.6], [.26, 1.4, .62, .24, .05, 1.45, 1.8], [.34, 1.55, .64, .42, .05, 1.6, 2.2], [.46, 1.62, .63, .56, .05, 1.75, 2.6], [.6, 1.56, .6, .62, .05, 1.85, 2.6], [.74, 1.4, .52, .62, .05, 1.9, 2.4], [.86, 1.12, .4, .5, .04, 2, 2.3], [.95, .88, .29, .36, .02, 2.2, 2.5], [1, .68, .23, .25, 0, 2.4, 2.6]].map(q => [Z(q[0]), q[1] * u, q[2] * u, q[3] * u, C + q[4] * u, q[5], q[6]]), 3);
    b.loft(R.map(sec), 0, 0, 0, G1, { crease: .85 });
    /* darker belly below the chine, dark spine with stepped edges, team flash behind the nose hump */
    const zs = (a, c, n = 9) => Array.from({ length: n }, (_, i) => Z(a + (c - a) * i / (n - 1)));
    skin(b, R, zs(.05, .3), () => [PI + .02, TAU - .02], G2, .004); const step = z => { const f = (L / 2 - z) / L, w = f < .37 ? .3 + (f - .31) * 5 : f < .5 ? .6 : f < .53 ? .6 + (f - .5) * 8 : f < .68 ? .84 : f < .72 ? .84 - (f - .68) * 7 : .56; return [HP - w, HP + w]; };
    skin(b, R, [.31, .34, .37, .42, .5, .53, .6, .68, .72, .78, .84].map(Z), step, DK); skin(b, R, zs(.545, .665, 4), () => [HP - .5, HP + .5], 't', .015);
    for (const f of [.2, .4, .78, .9]) skin(b, R, [Z(f), Z(f + .0025)], () => [-.15, PI + .15], DK2, .006);
    /* camera on the nose, auxiliary inlet and aerials along the spine, long flight-test probe */
    b.loft([[.165, .02, .01], [.18, .16, .07], [.2, .16, .07], [.225, .04, .01]].map(([f, w, h]) => { const y = C + at(R, Z(f))[2] + .035 * u; return { at: Z(f), pts: S.mirror([[w * u / 2, y - .06], [w * u / 2.4, y + h * u], [0, y + h * u * 1.15]]) }; }), 0, 0, 0, DK, { crease: .6 });
    b.box(.07, .035, .02, 0, C + at(R, Z(.178))[2] + .06, Z(.1755), BLK, { bevel: 0 }); { const y = at(R, Z(.5)); b.box(.2, .05, .26, 0, y[4] + y[2] + .02, Z(.5), DK2, { bevel: .02 }); b.box(.14, .035, .02, 0, y[4] + y[2] + .025, Z(.4825), BLK, { bevel: 0 }); }
    for (const f of [.4, .44, .72]) { const q = at(R, Z(f)); b.box(.014, .07, .1, 0, q[4] + q[2] + .03, Z(f), DK2, { bevel: 0, rx: -.3 }); }
    lat(b, [[.001, -.12], [.034, -.12], [.026, .32], [.014, .34], [.011, .92], [.001, .95]], 0, C, Z(0), A(0x4a4f53, .5, .4), { seg: 8 }); b.box(.12, .008, .03, 0, C, Z(0) + .74, 'm', { bevel: 0 }); b.box(.008, .12, .03, 0, C, Z(0) + .68, 'm', { bevel: 0 });
    /* intake: trapezoid duct below the chine, its lip raked back toward the keel */
    const lip = (f, k, dy = 0) => { const w = at(R, Z(f))[1] / 2 * k; return S.mirror([[w * .5, C - (.54 + dy) * u], [w * .66, C - (.52 + dy) * u], [w * .99, C - .1 * u], [w * .97, C - .02 * u]]); }, rake = (x, y, z) => [x, y, z - Math.max(0, C - .04 - y) * 1.15];
    b.loft([[.235, 1.0, 0], [.27, 1.0, .02], [.34, .99, .05], [.44, .93, .04], [.52, .84, 0]].map(([f, k, d]) => ({ at: Z(f), pts: lip(f, k, d) })), 0, 0, 0, G1, { crease: .4, warp: (x, y, z) => z > Z(.4) ? rake(x, y, z) : [x, y, z - Math.max(0, C - .04 - y) * 1.15 * Math.max(0, (z - Z(.52)) / (Z(.4) - Z(.52)))] });
    b.loft([.2335, .2365].map(f => ({ at: Z(f), pts: S.mirror([[.3 * u, C - .49 * u], [.42 * u, C - .47 * u], [.615 * u, C - .12 * u], [.6 * u, C - .07 * u]]) })), 0, 0, 0, HOLE, { crease: .4, warp: rake });
    b.sym(s => {
      /* cropped wing: 37 degrees of sweep, trailing edge a little forward-swept, flap and aileron lines, nav lamp */
      const y = C + .02, WR = { x: s * .7 * u, y, z: Z(.483), c: .242 * L, t: .048 }, WT = { x: s * 3.3 * u, y: y + .01, z: Z(.655), c: .05 * L, t: .04 }, K = mix(WR, WT, .74), K1 = mix(WR, WT, .745), M = mix(WR, WT, .52);
      foil(b, [{ ...WR, x: 0, z: Z(.46), c: .28 * L }, WR, K], G1); foil(b, [K1, WT], 't'); foil(b, [WR, WT].map(w => ({ ...w, t: w.t + .012 })), DK, { r: [0, .035] });
      const line = (a, c, r0, r1, col = DK2) => foil(b, [a, c].map(q => { const w = mix(WR, WT, q); w.t += .006; return w; }), col, { r: [r0, r1] }); line(.12, .74, .765, .785); line(.515, .525, .77, .98); line(.115, .125, .77, .98); line(.3, .305, .05, .76); b.sph(.022, WT.x - s * .1, y + .03, WT.z - .1, s > 0 ? [0xff2a18, 0, 0, 0, .8, .4] : [0x20e050, 0, 0, 0, .8, .4], { seg: 6 });
      /* tailplanes reach past the end of the body */
      const TR = { x: s * .34 * u, y: C + .015, z: Z(.862), c: .128 * L, t: .045 }, TT = { x: s * 1.58 * u, y: C - .01, z: Z(.955), c: .034 * L, t: .04 }; foil(b, [TR, TT], G2); foil(b, [TR, TT].map(w => ({ ...w, t: w.t + .012 })), DK, { r: [0, .06] });
      /* one missile on a pylon under each wing */
      const px = M.x * .92, pz = Z(.63); cv(b, [[-.03, y, .34], [.03, y, .34], [-.03, y, -.3], [.03, y, -.3], [-.025, y - .15, .2], [.025, y - .15, .2], [-.025, y - .15, -.34], [.025, y - .15, -.34]], PYL, { x: px, z: pz, bv: .008 }); missile(b, px, y - .21, pz - .95, 1.95, .056, MIS, [[.02, 3.2, .1], [.45, 3.2, .11]], A(0xc9cac6, .1));
      /* cheek inlet behind its screen, warning triangle, chevron vents */
      { const p = onSkin(R, Z(.313), s > 0 ? .5 : PI - .5, .004); b.box(.012, .1, .15, p[0], p[1], Z(.313), BLK, { bevel: 0, rz: s * .55 }); } b.box(.01, .055, .055, s * .555, C - .2, Z(.325), YEL, { bevel: 0, rx: PI / 4, rz: -s * .4 });
    });
    /* fin: broad root, both edges swept, dark with a team cap */
    const FR = { x: 0, y: C + .27 * u, z: Z(.822), c: .132 * L, t: .05 }, FT = { x: 0, y: C + 1.72 * u, z: Z(.944), c: .06 * L, t: .045 }, FK = mix(FR, FT, .7); fin(b, [{ ...FR, y: C + .1 * u }, FR, FK], DK); fin(b, [FK, FT], 't'); { const e = q => { const w = mix(FR, FT, q); w.t += .006; return w; }; fin(b, [e(.06), e(.68)], BLK, { r: [.69, .705] }); }
    /* exhaust sunk in the squared-off tail */
    lat(b, [[.21 * u, .02], [.21 * u, -.05], [.18 * u, -.06], [.16 * u, .02], [.15 * u, .14], [.001, .16]], 0, C - .01, Z(1), A(0x34302c, .8, .45), { seg: 22, crease: .5 }); b.cyl(.16 * u, .01, 0, C - .01, Z(1) - .012, HOLE, { rx: HP, seg: 18 });
    b.meta.muzzle = [1.3, C - .2, .9]; b.meta.muzzle2 = [-1.3, C - .2, .9]; b.meta.mh = 2.1; b.meta.exhaust = [[0, C, Z(1) - .14]];
  },
});
