import { HP } from '../util.js';

/* Small arms, modelled after the real weapons. Every gun is built around the top of its pistol grip: +z down range, bore at y = B.
   Each builder returns { muzzle, support: where the other hand holds, butt: end of the stock, sight: eye line height }. */
const B = .05, BK = [0x1d1e20, 0, 0, .35, 0, .5], GY = [0x2c2e31, 0, 0, .5, 0, .42], ST = [0x4c4f53, 0, 0, .75, 0, .35], GL = [0x203848, 0, 0, .9, 0, .08], RD = [0xb03020, 0, 0, .2, .2, .3];
const FDE = [0x8a7752, 0, 0, .1, 0, .7], OD = [0x4e5538, 0, 0, .1, 0, .7], WD = [0x74431f, 0, 0, 0, 0, .55], WL = [0x9a6432, 0, 0, 0, 0, .5], PLUM = [0x33262a, 0, 0, .1, 0, .5];
const E = (b, pr, w, col, x = 0) => b.ext(pr, w, x, 0, 0, col, { bevel: 0 });
const tube = (b, z0, z1, r, col, y = B, x = 0, seg = 8) => b.cyl(r, z1 - z0, x, y, (z0 + z1) / 2, col, { rx: HP, seg });
const X = (b, w, h, d, x, y, z, col, o) => b.box(w, h, d, x, y, z, col, { bevel: 0, ...o });
const grip = (b, col, a = .35) => E(b, [[-.022, .012], [.02, .012], [.012 - a * .02, -.03], [-.02 - a * .05, -.1], [-.058 - a * .05, -.092], [-.028, -.02]], .028, col);
const guard = b => { X(b, .012, .004, .075, 0, -.024, .052, BK); X(b, .012, .03, .004, 0, -.01, .09, BK); X(b, .008, .024, .006, 0, -.006, .046, ST); };
const rail = (b, z0, z1, y) => { const n = Math.max(2, Math.round((z1 - z0) / .024)); X(b, .02, .006, z1 - z0, 0, y, (z0 + z1) / 2, BK); for (let i = 0; i < n; i++) X(b, .022, .005, .011, 0, y + .005, z0 + (i + .5) * (z1 - z0) / n, BK); };
const redDot = (b, z, y) => { X(b, .032, .016, .07, 0, y + .008, z, BK); X(b, .04, .042, .05, 0, y + .036, z, BK); X(b, .03, .03, .052, 0, y + .038, z, GL); };
const lpvo = (b, z, y, L = .22, r = .018, col = BK) => { for (const dz of [-.045, .045]) X(b, .026, .03, .02, 0, y + .012, z + dz, BK); tube(b, z - L / 2, z + L / 2, r * .75, col, y + .04); tube(b, z + L * .3, z + L * .62, r * 1.25, col, y + .04, 0, 10); tube(b, z - L * .56, z - L * .32, r * 1.1, col, y + .04, 0, 10); X(b, .05, .02, .02, 0, y + .046, z, col); tube(b, z + L * .62, z + L * .625, r * 1.05, GL, y + .04, 0, 10); };
const can = (b, z0, L, r = .019, col = BK) => { tube(b, z0, z0 + L, r, col, B, 0, 10); return z0 + L; };

/* AR family. o: rail length, barrel beyond it, stock length, furniture colour, can length, optic */
function ar(b, o = {}) {
  const c = o.col || BK, hg = o.hg || .28, s = o.stock || .2, z1 = .17, h1 = z1 + hg;
  E(b, [[-.075, B - .014], [-.075, B + .014], [-.05, B + .03], [z1, B + .03], [z1, B - .016]], .03, o.rcv || BK); E(b, [[-.07, B - .014], [z1 - .015, B - .014], [z1 - .02, -.028], [.095, -.028], [.09, .004], [-.05, .006]], .026, o.rcv || BK);
  grip(b, c); guard(b); X(b, .003, .02, .06, -.0165, B + .008, .06, ST);
  E(b, [[.1, 0], [.16, 0], [.174, -.09], [.185, -.145], [.122, -.158], [.112, -.09]], .021, o.mag || GY);
  X(b, .036, .044, hg, 0, B + .004, z1 + hg / 2, c); X(b, .046, .022, hg * .96, 0, B + .004, z1 + hg / 2, c); rail(b, -.05, h1, B + .033); for (let i = 0; i < 5; i++) X(b, .0475, .008, .022, 0, B + .004, z1 + .035 + i * (hg - .06) / 4.6, BK);
  tube(b, -.075 - s * .62, -.07, .014, BK); E(b, [[-.075 - s, B + .022], [-.075 - s * .3, B + .022], [-.075 - s * .3, B - .012], [-.075 - s * .6, B - .022], [-.075 - s + .014, -.052], [-.075 - s - .006, -.052]], .03, c);
  let m = h1 + (o.brl || .1); tube(b, h1, m, .0085, BK, B, 0, 6); if (o.can) m = can(b, h1 + .02, o.can, .02, o.canc || BK); else { tube(b, m - .04, m, .0125, BK, B, 0, 6); }
  if (o.gas !== 0 && !o.can) X(b, .012, .03, .012, 0, B + .046, h1 - .01, BK);
  if (o.optic === 'scope') lpvo(b, .05, B + .036); else redDot(b, .06, B + .036);
  X(b, .034, .024, .07, .004, B + .052, h1 - .06, o.peq || FDE); if (o.vfg !== 0) E(b, [[z1 + hg * .5, B - .018], [z1 + hg * .5 + .03, B - .018], [z1 + hg * .5 + .024, -.05], [z1 + hg * .5 + .002, -.05]], .022, c); if (o.light) tube(b, h1 - .09, h1 - .01, .013, BK, B, .034, 8);
  if (o.ugl) { tube(b, z1 + .02, h1 + .04, .023, GY, B - .046, 0, 10); X(b, .03, .03, .06, 0, B - .05, z1, BK); }
  return { muzzle: m, support: [0, B - .022, z1 + hg * (o.reach || .5)], butt: -.075 - s, sight: B + .075 };
}
/* Kalashnikov family. o: wood, plum or black; modern rails; helical magazine; folding stock; can */
function ak(b, o = {}) {
  const c = o.wood ? WD : o.plum ? PLUM : o.col || BK, L = o.short ? .1 : .19;
  E(b, [[-.09, B - .03], [-.09, B + .012], [-.075, B + .03], [.13, B + .036], [.15, B + .012], [.15, B - .034], [.1, -.02], [-.02, -.012]], .032, GY); X(b, .034, .003, .2, 0, B + .012, .02, BK); X(b, .004, .012, .09, -.018, B + .01, .05, ST); X(b, .03, .008, .02, -.028, B + .01, .08, ST);
  grip(b, o.wood ? WD : BK, .55); guard(b);
  if (o.helix) { tube(b, .13, .4, .032, GY, B - .064, 0, 12); X(b, .024, .05, .05, 0, B - .05, .12, BK); }
  else E(b, [[.092, 0], [.152, .004], [.166, -.052], [.196, -.108], [.236, -.156], [.196, -.186], [.146, -.128], [.112, -.062]], .023, o.mag || (o.wood ? GY : BK));
  E(b, [[.15, B - .03], [.15, B + .006], [.34, B + .006], [.345, B - .02], [.25, B - .034]], .042, c); if (o.wood) E(b, [[.155, B - .02], [.34, B - .012], [.34, B - .004], [.155, B - .01]], .0435, WL);
  tube(b, .15, .36, .011, BK, B + .03); E(b, [[.16, B + .012], [.33, B + .012], [.33, B + .042], [.16, B + .042]], .028, c);
  const e = .36 + L; tube(b, .34, e, .0085, BK, B, 0, 6); X(b, .018, .04, .024, 0, B + .02, .372, BK); X(b, .01, .052, .014, 0, B + .026, e - .055, BK);
  let m = e; if (o.can) m = can(b, e - .03, o.can, .021); else { tube(b, e - .05, e + .01, .0135, BK, B, 0, 6); m = e + .01; }
  if (o.modern) { rail(b, -.07, .33, B + .044); if (o.optic === 'scope') lpvo(b, .05, B + .05); else redDot(b, .04, B + .048); X(b, .026, .02, .05, .03, B, .3, BK); tube(b, .27, .36, .011, BK, B, -.032); }
  else { X(b, .022, .014, .05, 0, B + .046, .15, BK); }
  if (o.fold) { for (const dy of [-.004, -.036]) X(b, .006, .006, .2, 0, B + dy, -.19, ST); X(b, .024, .075, .012, 0, B - .028, -.292, BK); }
  else if (o.modern) { tube(b, -.21, -.09, .013, BK, B - .002); E(b, [[-.29, B + .018], [-.15, B + .02], [-.15, B - .02], [-.27, -.058], [-.295, -.058]], .03, c); }
  else E(b, [[-.09, B + .008], [-.09, B - .03], [-.2, B - .05], [-.31, B - .082], [-.315, B + .008]], .034, c);
  if (o.gp) { tube(b, .2, .36, .026, GY, B - .05, 0, 10); }
  return { muzzle: m, support: [0, B - .034, o.helix ? .28 : .27], butt: -.3, sight: B + .07 };
}
/* bullpups: magazine behind the grip */
function l85(b) {
  E(b, [[-.36, B - .075], [-.365, B + .035], [-.33, B + .045], [.08, B + .04], [.08, -.004], [-.03, -.004], [-.1, -.01], [-.2, B - .06]], .044, OD); E(b, [[-.18, B - .02], [.05, B - .016], [.05, B + .036], [-.18, B + .036]], .047, GY); X(b, .006, .02, .12, -.026, B + .012, -.08, ST);
  grip(b, OD, .1); guard(b); E(b, [[-.17, -.004], [-.11, 0], [-.1, -.06], [-.082, -.13], [-.145, -.144], [-.162, -.07]], .022, GY);
  X(b, .05, .05, .24, 0, B, .2, BK); X(b, .056, .02, .235, 0, B, .2, OD); rail(b, -.12, .32, B + .046); tube(b, .32, .44, .009, BK, B, 0, 6); tube(b, .4, .45, .0135, BK, B, 0, 6);
  X(b, .036, .05, .12, 0, B + .085, -.02, OD); tube(b, .04, .05, .02, GL, B + .088, 0, 10); X(b, .03, .02, .04, 0, B + .122, -.03, BK);
  tube(b, .12, .36, .024, GY, B - .052, 0, 10); E(b, [[.1, B - .03], [.13, B - .03], [.12, -.075], [.095, -.075]], .022, BK); X(b, .034, .024, .07, .004, B + .062, .27, BK);
  return { muzzle: .45, support: [0, B - .07, .26], butt: -.36, sight: B + .09 };
}
function qbz(b) {
  E(b, [[-.37, B - .08], [-.375, B + .03], [-.3, B + .045], [.02, B + .04], [.1, B + .03], [.1, -.006], [-.04, -.006], [-.12, -.012], [-.23, B - .06]], .045, BK); X(b, .047, .03, .14, 0, B + .008, -.2, GY);
  grip(b, BK, .2); guard(b); E(b, [[-.2, -.01], [-.135, -.004], [-.12, -.06], [-.088, -.125], [-.148, -.15], [-.186, -.075]], .023, GY);
  E(b, [[.1, B - .036], [.1, B + .03], [.27, B + .024], [.27, B - .03]], .044, BK); for (let i = 0; i < 4; i++) X(b, .046, .012, .022, 0, B, .125 + i * .036, GY);
  E(b, [[-.12, B + .04], [-.1, B + .092], [.12, B + .092], [.15, B + .03], [.12, B + .03], [.1, B + .078], [-.085, B + .078], [-.1, B + .04]], .02, BK); redDot(b, .0, B + .09);
  tube(b, .27, .43, .0088, BK, B, 0, 6); tube(b, .37, .43, .0125, BK, B, 0, 6); X(b, .012, .04, .014, 0, B + .02, .32, BK);
  return { muzzle: .43, support: [0, B - .036, .2], butt: -.37, sight: B + .11 };
}
/* bolt-action and marksman rifles. o: stock colour, wood, chassis, L barrel, can, mag, scope */
function bolt(b, o = {}) {
  const c = o.col || BK, z1 = .36, m0 = z1 + (o.L || .38);
  if (o.wood) { E(b, [[-.34, B - .1], [-.345, B + .0], [-.1, B - .008], [-.02, B - .02], [.05, B - .005], [z1 + .2, B - .004], [z1 + .2, B - .03], [.12, B - .046], [.02, B - .05], [-.03, -.05], [-.06, -.06], [-.09, -.02]], .036, WL); X(b, .038, .012, .02, 0, B - .02, .36, ST); X(b, .038, .012, .02, 0, B - .02, z1 + .16, ST); }
  else { E(b, [[-.05, B - .03], [-.05, B + .01], [z1, B + .012], [z1 + .03, B - .006], [z1, B - .034], [.18, B - .042], [.1, -.03], [-.03, -.014]], .042, c); grip(b, o.gc || c, .15); E(b, [[-.05, B], [-.05, B - .026], [-.13, B - .03], [-.16, -.045], [-.29, -.058], [-.29, B + .022], [-.13, B + .024]], .034, c); X(b, .036, .02, .12, 0, B + .036, -.2, o.cheek || BK); X(b, .034, .1, .012, 0, B - .02, -.296, BK); }
  tube(b, -.06, .16, .016, GY, B + .012); X(b, .03, .008, .012, -.028, B + .004, -.03, ST); b.sph(.011, -.046, B - .008, -.036, BK, { seg: 6 });
  if (!o.wood) { guard(b); X(b, .026, .05, .075, 0, -.012, .135, BK); }
  tube(b, .16, m0, .0115, o.brl || BK, B + .012, 0, 8); let m = m0; if (o.can) { tube(b, m0 - .02, m0 - .02 + o.can, .022, o.canc || BK, B + .012, 0, 10); m = m0 - .02 + o.can; } else if (!o.wood) { X(b, .04, .024, .05, 0, B + .012, m0, BK); m = m0 + .025; }
  if (!o.wood) { rail(b, -.05, .18, B + .032); for (const s of [-1, 1]) { X(b, .01, .01, .19, s * .026, B - .045, z1 - .09, BK); } }
  lpvo(b, .05, B + (o.wood ? .024 : .036), o.scope || .3, .021, o.sc || BK);
  if (o.wrap) for (let i = 0; i < 5; i++) X(b, .047, .05 - (i % 2) * .008, .035, 0, B - .008, .2 + i * .055, [[0x5c5a3c, 0, 0, 0, 0, .95], [0x77704c, 0, 0, 0, 0, .95]][i % 2], { rz: (i % 3 - 1) * .1 });
  return { muzzle: m, support: [0, B - .04, o.wood ? .3 : .27], butt: -.3, sight: B + .085 };
}
function svd(b, o = {}) {
  const c = o.col || WD;
  E(b, [[-.05, B - .03], [-.05, B + .02], [.0, B + .032], [.17, B + .034], [.19, B - .02], [.14, -.014]], .032, GY); E(b, [[-.05, B + .01], [-.05, B - .03], [-.03, -.09], [-.06, -.1], [-.1, -.045], [-.29, -.07], [-.3, B + .012], [-.12, B + .0]], .03, c); X(b, .034, .05, .12, 0, B - .035, -.17, BK);
  X(b, .036, .022, .1, 0, B + .024, -.2, c); guard(b); E(b, [[.1, 0], [.165, .004], [.175, -.07], [.112, -.082]], .022, BK); E(b, [[.19, B - .028], [.19, B + .03], [.43, B + .022], [.43, B - .02]], .04, c); for (let i = 0; i < 4; i++) X(b, .042, .01, .03, 0, B + .008, .225 + i * .05, BK);
  tube(b, .43, .78, .0085, BK, B, 0, 6); tube(b, .7, .8, .0125, BK, B, 0, 6); X(b, .01, .045, .014, 0, B + .024, .66, BK); X(b, .02, .03, .06, .02, B + .04, .03, BK); lpvo(b, .03, B + .046, .24, .018);
  return { muzzle: .8, support: [0, B - .026, .28], butt: -.29, sight: B + .09 };
}
export const GUN = {
  m4: b => ar(b, { col: FDE, hg: .24, brl: .12, stock: .2, ugl: 0 }), raider: b => ar(b, { col: BK, hg: .3, brl: .06, stock: .19, can: .16, canc: FDE, optic: 'scope', light: 1 }), hk10: b => ar(b, { col: OD, hg: .23, stock: .17, can: .13, canc: BK, light: 1, peq: BK }), mk18s: b => ar(b, { col: BK, hg: .21, stock: .17, can: .18, canc: 0x2a2c2e, light: 1, peq: BK }), mk18: b => ar(b, { col: BK, hg: .21, brl: .07, stock: .17, light: 1, vfg: 1 }),
  c8: b => ar(b, { col: FDE, rcv: FDE, hg: .27, can: .15, canc: BK, stock: .18, optic: 'scope', light: 1, peq: BK }), l85, qbz, qts: b => ar(b, { col: BK, hg: .26, brl: .1, stock: .19, optic: 'scope' }),
  ak12: b => ak(b, { modern: 1 }), ak12gp: b => ak(b, { modern: 1, gp: 1 }), as: b => ak(b, { modern: 1, short: 1, can: .22, optic: 'scope' }), aks: b => ak(b, { modern: 1, short: 1 }), akm: b => ak(b, { wood: 1 }), akold: b => ak(b, { wood: 1, short: 1 }), t88: b => ak(b, { fold: 1 }), t88h: b => ak(b, { fold: 1, helix: 1, can: 0 }),
  mk22: b => bolt(b, { col: FDE, gc: BK, L: .36, can: .2, canc: FDE, wrap: 1 }), l115: b => bolt(b, { col: OD, L: .46, can: .2, wrap: 1, scope: .33 }), t5000: b => bolt(b, { col: BK, L: .44, scope: .32, cheek: OD }), cs5: b => bolt(b, { col: OD, L: .4, scope: .28 }), mosin: b => bolt(b, { wood: 1, L: .4, scope: .24 }), svd: b => svd(b), t78: b => svd(b, { col: PLUM }),
};
/* suppressed pistol; origin at the grip */
export function pistol(b) { X(b, .026, .034, .17, 0, .032, .04, BK); X(b, .024, .02, .15, 0, .008, .045, GY); E(b, [[-.03, .02], [.012, .02], [0, -.085], [-.048, -.08]], .026, BK); X(b, .008, .004, .04, 0, -.018, .035, BK); tube(b, .125, .27, .0165, BK, .034, 0, 10); return { muzzle: .27 }; }

/* ---------------- shoulder launchers: origin on the shoulder, tube along z ---------------- */
export const LAUNCH = {
  /* FGM-148: fat end caps, slim tube, the command launch unit hangs off the left-hand side of the front half */
  javelin(b) {
    const c = [0x59613f, 0, 0, .1, 0, .7]; b.lathe([[.001, -.55], [.098, -.54], [.102, -.42], [.074, -.4], [.07, .36], [.074, .38], [.102, .4], [.104, .53], [.09, .545], [.001, .53]], 0, 0, 0, c, { seg: 14, crease: .5 });
    b.cyl(.084, .012, 0, 0, .535, 'k', { rx: HP, seg: 12 }); for (const z of [-.2, .02]) b.cyl(.076, .02, 0, 0, z, BK, { rx: HP, seg: 12 }); X(b, .05, .04, .16, 0, .09, -.08, BK);
    X(b, .15, .17, .2, .11, -.035, .24, BK); X(b, .12, .13, .06, .12, -.03, .365, GY); tube(b, .39, .41, .045, GL, -.02, .135, 12); tube(b, .39, .405, .02, GL, .015, .075, 8); tube(b, .09, .15, .026, BK, -.01, .1, 8);
    for (const x of [.045, .185]) { X(b, .024, .1, .03, x, -.145, .24, BK); } return { muzzle: .56, hands: [[.045, -.14, .24], [.19, -.14, .24]] };
  },
  /* HJ-12: smooth launch tube with rounded end covers, sight unit on the left */
  hj12(b) {
    const c = [0x4d5a3c, 0, 0, .1, 0, .65]; b.lathe([[.001, -.6], [.08, -.58], [.088, -.5], [.074, -.47], [.074, .42], [.088, .45], [.09, .56], [.07, .59], [.001, .6]], 0, 0, 0, c, { seg: 14, crease: .6 }); for (const z of [-.3, .1]) b.cyl(.079, .03, 0, 0, z, BK, { rx: HP, seg: 12 });
    X(b, .11, .15, .24, .125, .015, .17, OD); X(b, .1, .1, .04, .125, .02, .31, BK); tube(b, .32, .335, .038, GL, .025, .125, 12); tube(b, -.02, .06, .024, BK, .03, .12, 8); X(b, .03, .12, .04, .02, -.13, .12, BK); X(b, .03, .1, .036, .03, -.12, .33, BK); X(b, .014, .02, .4, 0, .085, -.05, BK); return { muzzle: .62, hands: [[.02, -.13, .12], [.03, -.12, .33]] };
  },
  /* NLAW: square-shouldered tube with big shock absorbers, folding sight and grip-stock */
  nlaw(b) {
    const c = [0x4c5538, 0, 0, .05, 0, .75]; b.lathe([[.001, -.5], [.092, -.49], [.1, -.47], [.1, -.37], [.076, -.35], [.076, .36], [.1, .38], [.1, .49], [.085, .505], [.001, .49]], 0, 0, 0, c, { seg: 12, crease: .5 }); b.cyl(.086, .01, 0, 0, .498, 'k', { rx: HP, seg: 12 });
    X(b, .07, .06, .36, 0, .09, .02, c); X(b, .045, .07, .12, .06, .1, .1, BK); tube(b, .16, .175, .02, GL, .105, .06, 8); X(b, .05, .05, .3, 0, -.09, .1, BK); E(b, [[.13, -.1], [.17, -.1], [.15, -.21], [.11, -.21]], .032, BK); X(b, .034, .09, .034, 0, -.15, .27, BK); X(b, .012, .014, .6, .08, -.02, -.02, BK);
    X(b, .002, .05, .16, -.079, .0, -.1, [0xd8c840, 0, 0, 0, 0, .7]); return { muzzle: .52, hands: [[0, -.15, .15], [0, -.15, .27]] };
  },
  /* RPG-7: wood heat shield, flared breech, PGO sight, PG-7 round in the muzzle */
  rpg(b, o = {}) {
    const g = [0x4a5236, 0, 0, .15, 0, .6]; b.lathe([[.052, -.58], [.034, -.46], [.021, -.42], [.021, .34], [.026, .35], [.026, .38], [.001, .38]], 0, 0, 0, BK, { seg: 10, crease: .5 }); b.lathe([[.021, -.24], [.036, -.22], [.036, .04], [.021, .06]], 0, 0, 0, o.dark ? PLUM : WD, { seg: 10, crease: .6 });
    E(b, [[.1, -.02], [.14, -.02], [.125, -.13], [.09, -.13]], .026, o.dark ? BK : WD); E(b, [[-.04, -.03], [-.005, -.03], [-.015, -.12], [-.05, -.12]], .026, o.dark ? BK : WD); X(b, .02, .04, .1, 0, -.03, .12, BK); X(b, .014, .06, .012, 0, .045, .26, BK); X(b, .012, .05, .012, 0, .04, .02, BK);
    X(b, .04, .05, .1, .045, .045, .1, BK); tube(b, .02, .06, .017, BK, .055, .05); tube(b, .15, .155, .017, GL, .055, .045);
    warhead(b, .38, g); return { muzzle: .86, hands: [[0, -.075, .11], [0, -.075, -.03]] };
  },
};
/* PG-7V: booster collar, swollen warhead, long nose and piezo tip */
export function warhead(b, z, g = [0x4a5236, 0, 0, .15, 0, .6], ax) { b.lathe([[.018, z], [.018, z + .05], [.042, z + .1], [.043, z + .16], [.036, z + .22], [.02, z + .36], [.012, z + .4]], 0, 0, 0, g, { seg: 12, crease: 1, axis: ax }); b.lathe([[.012, z + .4], [.013, z + .44], [.007, z + .48], [.001, z + .48]], 0, 0, 0, ST, { seg: 8, axis: ax }); }

/* 9P163 tripod post with a Kornet container-launcher; origin on the ground under the post */
export function kornet(b) {
  const g = [0x4f5a3a, 0, 0, .15, 0, .65], leg = (a, L) => { const x = Math.sin(a), z = Math.cos(a), d = Math.hypot(L, .3); b.cyl(.017, d, x * L / 2, .2, z * L / 2, GY, { seg: 7, ry: a, rx: Math.acos(-.3 / d) }); b.cyl(.045, .02, x * L, .02, z * L, BK, { seg: 8 }); };
  leg(0, .62); leg(2.3, .55); leg(-2.3, .55); b.cyl(.04, .16, 0, .4, 0, GY, { seg: 10 }); X(b, .16, .1, .2, 0, .52, -.02, g); X(b, .03, .1, .26, .075, .6, 0, g); X(b, .03, .1, .26, -.075, .6, 0, g);
  b.lathe([[.001, -.56], [.082, -.55], [.086, -.5], [.086, -.47], [.076, -.45], [.076, .5], [.088, .52], [.088, .6], [.07, .61], [.001, .6]], 0, .72, .04, g, { seg: 14, crease: .5 }); for (const z of [-.2, .25]) b.cyl(.081, .03, 0, .72, z, BK, { rx: HP, seg: 12 }); X(b, .02, .03, .3, 0, .81, 0, BK);
  X(b, .11, .17, .24, .17, .53, .06, g); X(b, .1, .15, .02, .17, .53, .19, BK); b.cyl(.036, .02, .17, .56, .2, GL, { rx: HP, seg: 12 }); b.cyl(.022, .02, .15, .49, .2, GL, { rx: HP, seg: 10 }); b.cyl(.022, .09, .17, .55, -.1, BK, { rx: HP, seg: 8 }); b.cyl(.032, .03, .17, .55, -.15, BK, { rx: HP, seg: 10 });
  for (const s of [-1, 1]) X(b, .024, .07, .024, s * .055 + .04, .47, -.17, BK); b.torus(.045, .008, -.12, .5, -.02, BK, { ry: HP, seg: 10 }); return { muzzle: [0, .72, .7] };
}
/* 82 mm mortar at the origin, tube tilted `el` from the ground */
export function mortar(b, el = 1.2) {
  const c = [0x3f4a34, 0, 0, .35, 0, .5], ax = [0, Math.sin(el), Math.cos(el)], P = t => [0, .05 + ax[1] * t, ax[2] * t]; b.lathe([[.03, 0], [.034, .02], [.052, .06], [.047, .1], [.047, 1.0], [.054, 1.01], [.054, 1.06], [.041, 1.06], [.041, .9], [.001, .9]], 0, .05, 0, c, { seg: 12, rx: -el, crease: .5 });
  b.lathe([[.001, .035], [.05, .04], [.06, .028], [.19, .022], [.215, .03], [.22, .012], [.2, 0], [.001, 0]], 0, 0, -.02, [0x4a5040, 0, 0, .4, 0, .55], { axis: 'y', seg: 14, crease: .4 }); for (let i = 0; i < 6; i++) X(b, .016, .018, .14, Math.sin(i * 1.047) * .13, .032, -.02 + Math.cos(i * 1.047) * .13, c, { ry: i * 1.047 });
  const q = P(.68); X(b, .12, .05, .12, q[0], q[1], q[2], GY, { rx: -el }); b.cyl(.012, .24, q[0], q[1] - .06, q[2] + .05, ST, { rz: HP, seg: 6 }); X(b, .045, .08, .05, .08, q[1] + .05, q[2], BK, { rx: -el }); b.cyl(.014, .05, .08, q[1] + .1, q[2] - .02, GL, { rx: HP, seg: 6 });
  for (const s of [-1, 1]) { const a = [s * .03, q[1] - .03, q[2] + .04], e = [s * .24, 0, q[2] + .36], d = [e[0] - a[0], e[1] - a[1], e[2] - a[2]], L = Math.hypot(...d); b.cyl(.014, L, (a[0] + e[0]) / 2, (a[1] + e[1]) / 2, (a[2] + e[2]) / 2, GY, { seg: 6, rx: Math.acos(d[1] / L), ry: Math.atan2(d[0], d[2]) }); b.cyl(.035, .015, e[0], .01, e[2], BK, { seg: 8 }); }
  b.cyl(.009, .3, 0, q[1] * .5, q[2] + .22, GY, { rz: HP, seg: 5 }); return { muzzle: P(1.06), at: P };
}
export function bomb(b) { b.lathe([[.018, -.16], [.014, -.1], [.02, -.08], [.041, -.01], [.041, .05], [.026, .11], [.016, .13]], 0, 0, 0, [0x55603c, 0, 0, .2, 0, .5], { seg: 9, crease: .9 }); b.lathe([[.017, .13], [.012, .165], [.001, .17]], 0, 0, 0, [0xb89a48, 0, 0, .7, 0, .35], { seg: 8 }); for (let i = 0; i < 4; i++) X(b, .078, .003, .045, 0, 0, -.14, GY, { rz: i * Math.PI / 4 }); }
