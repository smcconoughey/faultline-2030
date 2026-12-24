/* Humanoid robot after the gold Optimus: satin gold shells over black joints and knit, a dark glass face in a
   ring of light. Posed on the infantry skeleton, so it walks, kneels and digs in with the same animation. */
import { HP, PI } from '../util.js';
import { add, sub, unit, len, at, dirOf, aim, frame, skeleton, carry, rig, on, cone, ell, slab, blend, clipped, wrap } from './figure.js';
import { GUN as GUNS, LAUNCH } from './arms.js';
import { RB, satin, gloss, soft, matt, grille, lamp, steel, carbon, GUN, CHROME, TEAM, shell, grow, minus, ball, onto, rod, drum, sheet, coil, plate, block, bolts } from './finish.js';

const GOLD = satin(0xd8c295, .36), GOLD2 = satin(0xb59c6c, .4), KNIT = soft(0x17181a, .86), SHELL = gloss(0x0c0d0f, .2), FACE = gloss(0x030405, .05), RING = lamp(0xf2fbff), ALU = steel(0xa7abad, .28), SOLE = soft(0xd9d3c4, .7);
const mid = (a, c, t) => add(a, sub(c, a), t);
/* limb shell between fractions t0 and t1 of the bone a-c, cut square with a hair of a gap */
const sleeve = (b, a, c, r0, r1, t0, t1, col, o = {}) => {
  const d = unit(sub(c, a)), p = mid(a, c, t0), q = mid(a, c, t1), n0 = o.n0 || d.map(v => -v), n1 = o.n1 || d, f = o.field || cone(mid(a, c, t0 - .12), mid(a, c, t1 + .12), r0, r1);
  return shell(b, clipped(f, [[p, unit(n0)], [q, unit(n1)]]), o.h || .0105, col);
};

export function optimus(dark, o) {
  const b = new RB(dark), kit = o.kit, foot = (x, z, yaw) => ({ p: [x, .088, z], yaw });
  const q = { tall: 1, hip: [0, .925, 0], yaw: -.32, lean: .04, twist: -.16, bend: .06, feet: { L: foot(.125, .17, .1), R: foot(-.13, -.16, -.55) }, look: { pitch: .05, roll: kit ? 0 : -.1 } };
  const wrist = (p, f, n, back = .078, off = .028) => add(add(p, unit(f), -back), unit(n), -off), H = {}, scratch = new RB(dark);
  let W, draw; const hold = (side, p, f, n) => { const Fw = dirOf(W, ...unit(f)), Nw = dirOf(W, ...unit(n)); H[side] = { w: wrist(at(W, ...p), Fw, Nw), f: Fw, n: Nw }; };
  if (kit === 'at') {
    q.look = { pitch: .02, roll: .08 }; q.twist = -.05; q.yaw = -.25; W = frame([-.178, 1.578, .02], .02, -.03);
    const r = LAUNCH.javelin(scratch, {}); hold('R', r.hands[0], [.25, .5, .85], [1, 0, -.1]); hold('L', r.hands[1], [-.35, .55, .75], [-1, .1, .1]); H.R.elbow = [-.6, -1, .1]; H.L.elbow = [.5, -1, .2];
    draw = () => LAUNCH.javelin(b, {}); b.meta.muzzle = at(W, 0, 0, r.muzzle);
  } else {
    const g = kit ? 'mk18' : 'mk22', r = GUNS[g](scratch); W = kit ? frame([-.11, 1.27, .2], .03, .1) : frame([-.095, 1.42, .222], 0, 0);
    hold('R', [-.004, -.04, -.006], [.2, -.22, 1], [1, 0, -.12]); hold('L', [.004, r.support[1], r.support[2] - (kit ? 0 : .02)], [-.72, -.1, .72], [-.35, .93, .05]);
    H.R.elbow = kit ? [-.28, -1, -.35] : [-.6, -.9, -.1]; H.L.elbow = [.16, -1, .02]; draw = () => GUNS[g](b); b.meta.muzzle = at(W, 0, .05, r.muzzle);
  }
  q.hands = { L: H.L, R: H.R };
  const J = skeleton(q), C = J.F.chest, V = J.F.pelvis, HD = J.F.head, c = (x, y, z) => at(C, x, y, z), cd = (x, y, z) => dirOf(C, ...unit([x, y, z])), p = (x, y, z) => at(V, x, y, z);
  rig(b, J, 'both', { hold: kit === 'at' ? 'tube' : kit ? 'gun' : 'scope', pack: kit ? .3 : .16 });

  /* ---- trunk ---- */
  on(b, J, 'body');
  const trunk = blend([ell(C, [0, .245, 0], [.17, .14, .112]), ell(C, [0, .13, .008], [.148, .17, .104]), ell(C, [0, -.02, .01], [.124, .12, .09])], .07);
  const yoke = blend([grow(trunk, -.0055), cone(c(.05, .335, -.016), J.L.sh, .06, .056), cone(c(-.05, .335, -.016), J.R.sh, .06, .056), cone(c(0, .35, -.02), at(HD, 0, -.07, -.014), .062, .05)], .05);
  shell(b, clipped(yoke, [[c(0, -.1, 0), cd(0, -1, 0)]]), .015, KNIT);
  /* gold breastplate, wrapping round the ribs and cut away under the arms */
  const armpit = s => ball(at(C, s * .182, .325, -.006), .092), front = clipped(minus(minus(grow(trunk, .001), armpit(1)), armpit(-1)), [[c(0, .305, 0), cd(0, 1, .12)], [c(0, .012, 0), cd(0, -1, .1)]]);
  shell(b, front, .0105, GOLD);
  /* ribbed waistband with its vent */
  shell(b, clipped(grow(trunk, -.002), [[c(0, .006, 0), cd(0, 1, -.1)], [c(0, -.082, 0), cd(0, -1, .25)]]), .0105, grille(0x1d1f21));
  carry(b, C, () => {
    /* where the maker's name would go: a bar in the owner's colour */
    const f = (x, y) => { const g = 1 - (x / .17) ** 2 - ((y - .245) / .14) ** 2; return .112 * Math.sqrt(Math.max(.05, g)); }; sheet(b, 8, 2, (u, v) => { const x = -.038 + u * .076, y = .262 + v * .011; return [x, y, f(x, y) + .0065]; }, TEAM);
    /* power pack in the small of the back */
    b.loft([[.33, .085, .035], [.315, .11, .05], [.21, .19, .06], [.02, .2, .062], [-.03, .15, .052], [-.045, .13, .036]].map(([y, w, d]) => ({ at: y, pts: [[-w / 2, 0], [-w / 2 + .012, -d], [w / 2 - .012, -d], [w / 2, 0]].map(k => [k[0], k[1] - .068]) })), 0, 0, 0, SHELL, { axis: 'y', crease: .35 });
    b.box(.12, .1, .004, 0, .15, -.131, grille(0x202224), { bevel: 0 }); b.box(.05, .012, .004, 0, .262, -.127, TEAM, { bevel: 0 }); for (const s of [-1, 1]) { drum(b, [s * .07, .245, -.127], [0, 0, 1], .006, .006, ALU, { seg: 8 }); drum(b, [s * .075, .035, -.13], [0, 0, 1], .006, .006, ALU, { seg: 8 }); }
  });
  /* seams of the yoke running down to the neck */
  for (const s of [-1, 1]) { const pts = []; for (let i = 0; i <= 8; i++) { const t = i / 8, k = onto(yoke, c(s * (.03 + t * .07), .3, 0), cd(s * .12, .8 - t * .75, .55 + t * .4), .0012); pts.push(k.p); } b.tube(pts, .0016, [0x050506, 0, 0, 0, 0, .9, -1], { seg: 4 }); }

  /* ---- hips: bare actuators ---- */
  shell(b, blend([ell(V, [0, .035, -.004], [.078, .055, .066]), slab(V, [0, -.02, -.012], [.06, .05, .05], .03)], .03), .0115, SHELL);
  carry(b, V, () => {
    for (const s of [-1, 1]) { b.lathe([[.001, -.072], [.036, -.07], [.05, -.056], [.052, .05], [.042, .066], [.03, .07], [.001, .066]], s * .088, .012, .018, SHELL, { seg: 22, crease: 1 }); drum(b, [s * .088, .012, .087], [0, 0, 1], .026, .006, ALU); drum(b, [s * .088, .012, .091], [0, 0, 1], .012, .006, GUN); b.torus(.052, .0025, s * .088, .012, .03, [0x050506, 0, 0, 0, 0, .8, -1], { seg: 22 }); rod(b, [s * .035, .055, .045], [s * .07, .05, .06], .008, GUN); b.tube([[s * .03, -.02, .045], [s * .055, -.05, .065], [s * .1, -.045, .06]], .0045, RUBBERY, { seg: 5 }); }
    drum(b, [0, .085, 0], [0, 1, 0], .058, .03, GUN, { seg: 22 });
  });

  /* ---- legs ---- */
  for (const n of ['L', 'R']) {
    const L = J[n], s = n === 'L' ? 1 : -1, T = aim(L.hip, sub(L.hip, L.knee), dirOf(L.foot, 0, 0, 1)), fwd = dirOf(T, 0, 1, 0), out = dirOf(T, s * 1, 0, 0).map(v => v), dn = unit(sub(L.knee, L.hip));
    on(b, J, 'leg' + n);
    b.sph(.054, ...L.hip, SHELL, { seg: 18 }); sleeve(b, L.hip, L.knee, .05, .04, .04, .97, KNIT, { h: .019 });
    /* gold thigh, cut on the slant so the actuator shows above it */
    const th = blend([cone(mid(L.hip, L.knee, .1), mid(L.hip, L.knee, .98), .079, .054), cone(add(mid(L.hip, L.knee, .25), fwd, .012), add(mid(L.hip, L.knee, .7), fwd, .008), .07, .056)], .03);
    shell(b, clipped(th, [[mid(L.hip, L.knee, .27), unit(add(add(dn.map(v => -v), fwd, .42), out, -.25))], [mid(L.hip, L.knee, .9), unit(add(dn, fwd, -.34))]]), .0095, GOLD);
    shell(b, clipped(grow(th, -.004), [[mid(L.hip, L.knee, .13), unit(add(dn.map(v => -v), fwd, .2))], [mid(L.hip, L.knee, .36), dn]]), .0115, SHELL);
    for (const k of [-1, 1]) { const a = add(add(mid(L.hip, L.knee, .06), fwd, .052), out, k * .022), c2 = add(add(mid(L.hip, L.knee, .3), fwd, .06), out, k * .02); rod(b, a, c2, .0085, GUN); rod(b, mid(a, c2, .45), c2, .0055, CHROME); }
    on(b, J, 'shin' + n);
    const up = unit(sub(L.knee, L.ankle)), K = aim(L.knee, dirOf(L.foot, 0, 0, 1), up), kf = dirOf(K, 0, 0, 1), side = dirOf(K, 1, 0, 0);
    drum(b, L.knee, side, .046, .092, SHELL, { seg: 24 }); drum(b, L.knee, side, .03, .102, GUN, { seg: 18 }); drum(b, L.knee, side, .014, .108, ALU, { seg: 12 });
    const cap = blend([ell(K, [0, -.006, .014], [.056, .07, .052]), cone(add(L.knee, up, -.05), add(L.knee, up, -.1), .054, .052)], .03), sh = blend([cone(add(L.knee, up, -.02), add(L.ankle, up, .1), .055, .038), cone(add(add(L.knee, up, -.1), kf, -.014), add(L.ankle, up, .16), .05, .036)], .02);
    shell(b, clipped(cap, [[add(L.knee, kf, -.002), kf.map(v => -v)], [add(L.knee, up, -.055), up.map(v => -v)]]), .0092, GOLD);
    sleeve(b, L.knee, L.ankle, 0, 0, .15, .76, GOLD, { field: sh, n1: unit(add(up.map(v => -v), kf, .5)) }); sleeve(b, L.knee, L.ankle, .038, .029, .1, .97, KNIT, { h: .018 });
    /* dark glass inlay down the front of the shin */
    sheet(b, 12, 8, (u, v) => { const a = (v - .5) * 2, y = .1 + u * .19, w = Math.sin(Math.PI * Math.min(1, .06 + u * .94)) ** .55, o1 = add(L.knee, up, -y); return onto(sh, o1, add(kf, side, a * w * .78), .0022).p; }, FACE, { flip: 1 });
    /* calf actuator rods down to the heel */
    for (const k of [-1, 1]) { const a = add(add(add(L.knee, up, -.13), kf, -.046), side, k * .02), e = add(add(add(L.ankle, up, .015), kf, -.05), side, k * .022); rod(b, a, mid(a, e, .55), .0125, SHELL, { seg: 12 }); rod(b, mid(a, e, .5), e, .0065, CHROME, { seg: 10 }); b.sph(.01, ...e, GUN, { seg: 10 }); }
    b.sph(.036, ...L.ankle, SHELL, { seg: 14 }); drum(b, L.ankle, side, .02, .082, GUN, { seg: 14 });
    /* shoe on a pale sole */
    const F = L.foot, f = (x, y, z) => at(F, x, y, z), shoe = blend([cone(f(0, -.04, -.036), f(0, -.046, .09), .043, .042), cone(f(0, -.03, .02), f(.002, -.052, .15), .04, .034), cone(f(0, -.03, -.03), f(0, .012, -.012), .042, .04)], .03), floor = [f(0, -.086, 0), dirOf(F, 0, -1, 0)], line = f(0, -.066, 0);
    shell(b, clipped(shoe, [[line, dirOf(F, 0, -1, 0)], [f(0, .02, 0), dirOf(F, 0, 1, 0)]]), .0098, KNIT); shell(b, clipped(grow(shoe, .003), [floor, [line, dirOf(F, 0, 1, 0)]]), .0098, SOLE);
  }

  /* ---- arms ---- */
  for (const n of ['L', 'R']) {
    const A = J[n], s = n === 'L' ? 1 : -1, ua = unit(sub(A.elbow, A.sh)), fa = unit(sub(A.wrist, A.elbow)), hinge = (() => { const h = [ua[1] * fa[2] - ua[2] * fa[1], ua[2] * fa[0] - ua[0] * fa[2], ua[0] * fa[1] - ua[1] * fa[0]]; return len(h) < .05 ? [1, 0, 0] : unit(h); })();
    on(b, J, 'arm' + n);
    b.sph(.05, ...A.sh, SHELL, { seg: 18 }); sleeve(b, A.sh, A.elbow, .043, .037, .02, .98, KNIT, { h: .018 }); sleeve(b, A.elbow, A.wrist, .036, .026, .02, 1.02, KNIT, { h: .016 });
    const shd = add(A.sh, dirOf(C, s, 0, 0), .014), up = blend([ell(aim(shd, ua), [0, 0, .012], [.062, .062, .078]), cone(mid(shd, A.elbow, .1), mid(A.sh, A.elbow, .7), .059, .049)], .03);
    shell(b, clipped(up, [[mid(A.sh, A.elbow, .6), ua]]), .0094, GOLD); sleeve(b, A.sh, A.elbow, .0505, .046, .625, .87, GOLD);
    /* dark slot over the shoulder */
    { const a = dirOf(C, s * .35, 1, .1), k = [0, 1, 2, 3, 4].map(i => onto(up, shd, add(add([0, 0, 0], a, 1), dirOf(C, 0, 0, 1), (i - 2) * .32), .001)); for (let i = 0; i < 4; i++) rod(b, k[i].p, k[i + 1].p, .0085, SHELL, { seg: 8 }); }
    drum(b, A.elbow, hinge, .042, .066, SHELL, { seg: 20 }); drum(b, A.elbow, hinge, .026, .078, GOLD2, { seg: 18 });
    sleeve(b, A.elbow, A.wrist, .05, .042, .13, .5, GOLD, { h: .009 }); sleeve(b, A.elbow, A.wrist, .0425, .0315, .52, .93, GOLD, { h: .0085 }); drum(b, mid(A.elbow, A.wrist, .955), fa, .029, .012, GUN, { seg: 18 });
    if (n === 'L') { const m = mid(A.sh, A.elbow, .745); drum(b, m, ua, .0515, .034, TEAM, { seg: 28 }); }
    /* hand: palm, four jointed fingers curled round the grip, thumb */
    const h = H[n], M = aim(A.wrist, h.f, h.n), w = (x, y, z) => at(M, x, y, z), hand = [slab(M, [0, .002, .05], [.036, .0135, .042], .013), cone(w(0, 0, .0), w(0, 0, .03), .024, .026)], thumb = [cone(w(s * .03, .006, .03), w(s * .046, .026, .05), .0125, .0105), cone(w(s * .046, .026, .05), w(s * .034, .05, .064), .0105, .0085)];
    shell(b, blend([...hand, ...thumb], .012), .0075, GOLD);
    for (let i = 0; i < 4; i++) { const x = -.027 + i * .018, L0 = [.034, .038, .037, .031][s > 0 ? i : 3 - i], k0 = w(x, .002, .09), k1 = w(x, .012, .09 + L0 * .8), k2 = w(x, .037, .092 + L0 * .82), k3 = w(x * .96, .054, .08 + L0 * .5); for (const [a, e, r] of [[k0, k1, .0092], [k1, k2, .0086], [k2, k3, .0078]]) { rod(b, a, e, r, GOLD, { seg: 9, r2: r * .94 }); b.sph(r * 1.06, ...e, GOLD, { seg: 9 }); } b.sph(.0098, ...k0, GUN, { seg: 9 }); }
  }

  /* ---- head ---- */
  on(b, J, 'head');
  const skull = blend([ell(HD, [0, .012, -.016], [.0765, .112, .098]), ell(HD, [0, -.055, .012], [.06, .066, .07]), cone(at(HD, 0, -.07, -.016), J.neck, .052, .055)], .04), eye = at(HD, 0, -.002, -.008);
  shell(b, skull, .0098, soft(0x101113, .6));
  /* the face plate, and the line of light round it: over the brow, down the temples, forward under the chin */
  const rim = a => { const x = Math.cos(a), y = Math.sin(a); return unit([x * .9, y, y > 0 ? .42 - y * .1 : .42 + .7 * y * y]); }, face = (u, v) => { const r = rim(u * 2 * PI), t = v; return onto(skull, eye, dirOf(HD, ...unit([r[0] * t, r[1] * t - .04 * (1 - t), r[2] * t + (1 - t)])), .0026).p; };
  sheet(b, 40, 10, face, FACE);
  { const pts = []; for (let i = 0; i <= 48; i++) pts.push(onto(skull, eye, dirOf(HD, ...rim(i / 48 * 2 * PI)), .0022).p); b.tube(pts, .0036, RING, { seg: 6, n: 96 }); }

  /* ---- weapon and kit ---- */
  on(b, J, 'armR'); { const n0 = b.parts.get(b.cur).length; carry(b, W, draw); void n0; }
  on(b, J, 'body');
  carry(b, C, () => {
    const OLIVE = matt(0x474e38, .8), TAN = matt(0x8a7a58, .8);
    if (kit) { block(b, -.1, .1, .04, .3, -.165, -.125, .012, SHELL); for (const s of [-1, 1]) rod(b, [s * .08, .3, -.145], [s * .1, .36, -.06], .009, GUN); }
    if (kit === 'at') { for (const s of [-1, 1]) { const y0 = -.06, y1 = .5; rod(b, [s * .078, y0, -.235], [s * .078, y1, -.235], .056, OLIVE, { seg: 20 }); for (const y of [y0, y1]) drum(b, [s * .078, y, -.235], [0, 1, 0], .064, .05, matt(0x2b2d2a, .8), { seg: 20 }); drum(b, [s * .078, .36, -.235], [0, 1, 0], .0575, .02, [0xd8b93a, 0, 0, 0, 0, .6, -1], { seg: 20 }); } block(b, -.14, .14, .1, .15, -.2, -.14, .008, GUN); }
    if (kit === 'sap') {
      block(b, -.155, .155, .0, .37, -.33, -.165, .03, OLIVE, [.012, .01, .02]); for (const s of [-1, 1]) block(b, s * .085 - .055, s * .085 + .055, .03, .2, -.37, -.325, .012, matt(0x3c4330, .8));
      for (const y of [.1, .28]) b.box(.314, .018, .172, 0, y, -.248, matt(0x2c2f27, .85)); for (const k of [0, 1, 2]) { drum(b, [0, .392 + k * .032, -.25], [0, 1, 0], .088, .028, k === 1 ? TAN : OLIVE, { seg: 24 }); drum(b, [0, .408 + k * .032, -.25], [0, 1, 0], .03, .008, GUN); }
      rod(b, [.185, -.16, -.25], [.185, .43, -.25], .0135, [0x7c5a32, 0, 0, 0, 0, .6, 5], { seg: 10 }); block(b, .105, .265, -.37, -.16, -.258, -.246, .003, steel(0x6d7174, .4), [.012, 0, 0]); rod(b, [.15, .43, -.25], [.22, .43, -.25], .012, GUN);
    }
    if (kit === 'ew') {
      block(b, -.15, .15, .0, .37, -.31, -.165, .02, matt(0x33372f, .6)); b.box(.22, .1, .004, 0, .1, -.313, grille(0x1c1e20), { bevel: 0 }); b.box(.09, .03, .004, .06, .28, -.313, lamp(0x58c8ff), { bevel: 0 });
      for (const [x, h, r] of [[-.12, .5, .011], [-.045, .72, .008], [.04, .72, .008], [.12, .5, .011]]) { drum(b, [x, .385, -.24], [0, 1, 0], .016, .03, GUN); rod(b, [x, .39, -.24], [x, .39 + h, -.24], r, soft(0x151617, .6), { seg: 8, r2: r * .6 }); }
      block(b, -.1, .1, .42, .56, -.19, -.17, .006, SHELL); for (const s of [-1, 1]) rod(b, [s * .08, .36, -.19], [s * .08, .44, -.18], .006, GUN);
    }
  });
  b.meta.mh = 1.75; return b;
}
const RUBBERY = [0x101112, 0, 0, 0, 0, .7, -1];
