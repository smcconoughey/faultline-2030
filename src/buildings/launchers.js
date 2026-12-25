/* Trailer- and lorry-borne defences of the US and the UK, drawn in metres: nose at +z, ground at y = 0, +x on the vehicle's left. */
import * as THREE from 'three';
import { HP, PI, TAU } from '../util.js';
import { PD, PDD, LAMP, TAIL, AMBER, flat, S2, bx, blk, chunk, plate, rod, tire, pane, onq, vent, whip, beam, hook } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';

const RAM = [0xb9bfc4, 0, 0, .9, 0, .28], HOSE = 0x17181a, PALE = flat(0xcfc7ae, .7, 0), RADOME = [0xe9e8e2, 0, 0, 0, 0, .38], CHEV = flat(0xd8501c, .6, 0), CHEVY = flat(0xd9b421, .6, 0), GUN = [0x26282b, 0, 0, .7, 0, .42], DRM = [0x55595d, 0, 0, .45, 0, .45], DRMD = [0x3a3d41, 0, 0, .45, 0, .5], BLK = flat(0x1d1f20, .7, .1), STRAP = 'd';
/* draws fn at k units a metre, turned by a, its origin on the pad at height y; parts that aim keep facing +z */
export function stand(b, y, k, a, fn, o = {}) {
  const n = new Map([...b.parts].map(([q, l]) => [q, l.length])), g0 = b.grime; b.grime = o.grime ?? .5; fn(b); b.grime = g0; b.part('body');
  const S = new THREE.Matrix4().makeScale(k, k, k), R = new THREE.Matrix4().makeRotationY(a), at = p => new THREE.Vector3(p[0], p[1], p[2] + (o.dz || 0)).multiplyScalar(k).applyMatrix4(R).add(new THREE.Vector3(o.x || 0, y, o.z || 0)).toArray();
  for (const [q, l] of b.parts) {
    const i = b.info[q], fresh = !n.has(q), aim = fresh && !o.fixed; let M;
    if (fresh) { const root = i.parent && b.info[i.parent] && !o.fixed ? i.parent : null; i.raw = i.pivot; i.pivot = root ? i.raw.map((v, j) => b.info[root].pivot[j] + (v - b.info[root].raw[j]) * k) : at(i.raw); M = aim ? S : R.clone().multiply(S); }
    else M = new THREE.Matrix4().makeTranslation(...at([0, 0, 0])).multiply(R).multiply(S);
    for (let j = n.get(q) || 0; j < l.length; j++) l[j].applyMatrix4(M);
  }
  /* muzzles are given in metres, on the aiming part when there is one */
  const T = b.info.turret, mz = p => T && T.raw && !o.fixed ? p.map((v, j) => T.pivot[j] + (v - T.raw[j]) * k) : at(p);
  for (const q of ['muzzle', 'muzzle2']) if (b.meta[q]) b.meta[q] = mz(b.meta[q]); if (b.meta.pad) b.meta.pad = at(b.meta.pad); if (b.meta.h) b.meta.h = y + b.meta.h * k; for (const q in b.info) delete b.info[q].raw;
}
const duals = (b, z, r, w, x, rim = 'p') => S2(s => { tire(b, s * x, r, z, r, w, s, rim); b.cyl(r, w * .96, s * (x - w * 1.12), r, z, BLK, { rz: HP, seg: 18 }); });
/* screw jack: outer tube, inner leg, round foot */
const foot = (b, x, z, y, r = .06, pr = .36, col = 'p') => { b.cyl(r, y - .08, x, y / 2 + .04, z, col, { seg: 10 }); b.lathe([[.001, 0], [pr, 0], [pr, .035], [pr * .3, .09], [.001, .1]], x, 0, z, col, { axis: 'y', seg: 18, crease: .5 }); };
const latch = (b, x, y, z, s) => b.box(.03, .1, .06, x + s * .015, y, z, 'd', { bevel: 0 });

/* ---------- Patriot M903 launching station on its M860 semi-trailer: 10.15 x 2.9 m, 38 degrees of elevation ---------- */
export function patriot(b) {
  const Q = [-4.08, -2.72], A = .655, Y = 2.14, Z = -3.62;
  for (const z of Q) { duals(b, z, .54, .29, 1.27); b.cyl(.09, 2.3, 0, .54, z, 'd', { rz: HP, seg: 8 }); }
  /* frame, low bed, rear deck with its mudguards */
  S2(s => { bx(b, .16, .36, 7.0, s * .5, 1.06, -1.45, PD, .02); });
  bx(b, 2.5, .1, 4.1, 0, 1.2, .1, PD, .02); bx(b, 2.9, .11, 2.95, 0, 1.39, -3.38, 'p', .02);
  S2(s => {
    plate(b, [[-4.84, 1.44], [-4.84, 1.33], [-5.0, .82], [-5.06, .86], [-4.9, 1.44]], s * .92, s * 1.45, 'p', .012); plate(b, [[-1.92, 1.44], [-1.92, 1.33], [-1.62, .96], [-1.56, 1.0], [-1.86, 1.44]], s * .92, s * 1.45, 'p', .012);
    bx(b, .05, .2, 2.95, s * 1.45, 1.35, -3.38, 'p', .012); for (const z of [-4.5, -3.4, -2.3]) b.box(.02, .05, .16, s * 1.482, 1.38, z, PD, { bevel: 0 });
  });
  /* tail: beam, lamps, cable roller */
  bx(b, 2.6, .34, .16, 0, .98, -5.0, 'p', .03); S2(s => { for (const [x, c] of [[1.12, TAIL], [.94, TAIL], [.77, AMBER]]) b.cyl(.075, .04, s * x, 1.02, -5.09, c, { rx: HP, seg: 10 }); b.box(.44, .1, .03, s * .95, .86, -5.09, s > 0 ? CHEV : CHEVY, { bevel: 0 }); hook(b, s * .42, .84, -5.1); }); b.cyl(.13, 1.5, 0, 1.28, -4.98, 'p', { rz: HP, seg: 14 }); S2(s => bx(b, .08, .34, .3, s * .8, 1.26, -4.98, PD, .02));
  /* electronics lockers in two tiers down the right side, one tier over a cable tray on the left */
  S2(s => {
    bx(b, .82, .78, 1.88, s * 1.03, 1.46, .1, 'p', .025); for (const z of [-.18, .42]) b.box(.012, .72, .018, s * 1.444, 1.46, z, 'k', { bevel: 0 }); b.box(.03, .3, .36, s * 1.45, 1.52, .12, PD, { bevel: 0 }); for (const z of [-.62, .78]) for (const y of [1.24, 1.68]) latch(b, s * 1.44, y, z, s);
    b.box(.72, .56, .03, s * 1.03, 1.46, -.855, 'k', { bevel: 0 }); for (let i = 0; i < 5; i++) b.box(.72, .05, .05, s * 1.03, 1.24 + i * .11, -.87, 'p', { rx: .5, bevel: 0 });
    if (s < 0) { bx(b, .82, .52, 1.95, s * 1.03, .79, .12, 'p', .025); b.box(.012, .44, .018, s * 1.444, .79, .15, 'k', { bevel: 0 }); for (const z of [-.6, .9]) latch(b, s * 1.44, .92, z, s); }
    else { bx(b, .72, .26, 1.8, s * 1.05, .92, .15, 'p', .02); for (const y of [.5, .68]) rod(b, [s * 1.4, y, -1.5], [s * 1.4, y, 1.1], .04, .04, 'p'); for (const z of [-1.45, -.6, .25, 1.05]) rod(b, [s * 1.4, .48, z], [s * 1.36, 1.1, z], .04, .04, 'p'); }
    for (const z of [-1.3]) bx(b, .3, .5, .34, s * 1.2, 1.15, z, PD, .02);
  });
  bx(b, 1.0, .5, 1.5, 0, 1.45, .2, PDD, .03); b.tube([[.2, 1.6, -.7], [.3, 1.62, -1.2], [.15, 1.6, -1.7]], .05, HOSE, { seg: 6 }); b.tube([[-.25, 1.6, -.7], [-.4, 1.66, -1.2], [-.3, 1.6, -1.7]], .05, HOSE, { seg: 6 });
  /* gooseneck: sloped riser, flat platform with its lamp panel, king pin */
  blk(b, [[1.12, .45, 1.85], [1.12, 1.62, 1.85], [1.12, .45, 2.1], [1.12, 1.62, 2.72]], 'p', .03); b.box(1.7, .7, .03, 0, 1.0, 2.36, PDD, { rx: .49, bevel: 0 }); S2(s => { b.box(.025, .34, .28, s * 1.13, 1.2, 2.1, PD, { bevel: 0 }); b.box(.03, .3, .06, s * 1.13, .72, 1.98, CHEV, { bevel: 0 }); foot(b, s * .72, 2.0, .46, .07, .2, 'd'); });
  blk(b, [[1.25, 1.94, 1.95], [1.25, 1.6, 1.95], [1.25, 1.94, 5.07], [1.25, 1.7, 5.07], [1.2, 1.6, 4.9]], 'p', .025); b.box(2.0, .1, .03, 0, 1.79, 5.07, 'k', { bevel: 0 }); S2(s => { b.box(.12, .08, .03, s * .8, 1.79, 5.085, AMBER, { bevel: 0 }); b.box(.02, .1, .3, s * 1.255, 1.79, 4.6, PD, { bevel: 0 }); b.box(.02, .08, .1, s * 1.26, 1.78, 3.2, AMBER, { bevel: 0 }); }); b.cyl(.06, .2, 0, 1.52, 4.3, 'm', { seg: 10 }); bx(b, 1.0, .08, 1.0, 0, 1.58, 4.3, 'd', .01);
  /* generator set: doors, hooded louvres, roof panel, exhaust */
  S2(s => bx(b, .12, .12, 1.7, s * .55, 2.0, 3.6, 'd', .015)); bx(b, 1.5, 1.34, 1.82, 0, 2.73, 3.6, 'p', .035); bx(b, 1.32, .05, 1.6, 0, 3.415, 3.6, 't', .012);
  S2(s => { for (const z of [3.1, 3.72]) b.box(.012, 1.2, .018, s * .752, 2.72, z, 'k', { bevel: 0 }); b.box(.02, .42, .5, s * .756, 2.42, 3.4, PD, { bevel: 0 }); b.box(.02, .3, .2, s * .758, 3.05, 3.42, BLK, { bevel: 0 }); vent(b, s * .75, 3.12, 4.12, .4, .58, s, 5); blk2(b, s, .75); for (const z of [2.8, 4.4]) b.torus(.05, .014, s * .6, 3.44, z, 'd', { ry: HP, seg: 8 }); });
  b.box(.62, .46, .02, -.2, 2.95, 4.515, PD, { bevel: 0 }); b.cyl(.05, .16, .4, 3.18, 4.54, 'd', { rx: HP, seg: 8 }); vent2(b, 0, 2.7, 2.685, 1.0, .7);
  /* guard posts with their wires */
  const pt = [[1.2, 2.05], [1.2, 2.75], [1.2, 3.9], [1.2, 4.95]]; S2(s => { for (const [x, z] of pt) b.cyl(.022, 1.0, s * x, 2.44, z, 'p', { seg: 6 }); for (const y of [2.5, 2.92]) for (let i = 0; i < 3; i++) b.tube([[s * 1.2, y, pt[i][1]], [s * 1.2, y - .06, (pt[i][1] + pt[i + 1][1]) / 2], [s * 1.2, y, pt[i + 1][1]]], .012, 'd', { seg: 4, n: 5 }); });
  /* four outriggers, spread 6.4 m over their feet */
  S2(s => { for (const [z0, z1] of [[1.55, 2.5], [-4.72, -5.35]]) {
    const e = [s * 2.85, 1.02, z1]; rod(b, [s * 1.1, 1.36, z0], e, .2, .17, 'p'); rod(b, [s * 1.12, .8, z0], [s * 2.8, .6, z1], .11, .1, 'p'); rod(b, [s * 1.5, 1.2, z0 + (z1 - z0) * .24], [s * 1.5, .76, z0 + (z1 - z0) * .24], .08, .08, PD);
    bx(b, .26, .62, .3, s * 1.14, 1.1, z0, 'p', .03); b.cyl(.085, .62, s * 2.85, .82, z1, 'p', { seg: 12 }); foot(b, s * 2.85, z1, .6, .06, .35); b.cyl(.1, .06, s * 2.85, 1.14, z1, PD, { seg: 12 });
  } });
  /* slewing base */
  const T = [0, 1.5, -2.8]; b.part('turret', T); b.lathe([[.001, 0], [1.12, 0], [1.12, .1], [.98, .14], [.001, .14]], 0, 1.45, T[2], 'd', { axis: 'y', seg: 26, crease: .5 }); bx(b, 1.9, .16, 2.3, 0, 1.66, -2.95, 'p', .03); bx(b, 2.3, .2, .4, 0, 1.72, -1.92, 'p', .03);
  S2(s => { chunk(b, [[s * .72, 1.7, -4.0], [s * .9, 1.7, -4.0], [s * .72, 1.7, -3.0], [s * .9, 1.7, -3.0], [s * .72, 2.26, -3.78], [s * .9, 2.26, -3.78], [s * .72, 2.26, -3.48], [s * .9, 2.26, -3.48]], 'p', .02); b.cyl(.1, .3, s * .8, 2.14, -3.62, PD, { rz: HP, seg: 12 }); b.cyl(.11, .34, s * .98, 1.86, -1.92, PD, { rz: HP, seg: 12 }); });
  /* rams, antenna mast on the left, hoses into the canisters */
  S2(s => { const p = [s * .98, 1.86, -1.92], q = [s * .98, 4.02, -1.1], m = p.map((v, i) => v + (q[i] - v) * .56); bar(b, p, m, .1, 'p', 12); bar(b, m, q, .06, RAM, 10); b.cyl(.125, .1, ...m, PD, { seg: 12, rx: .36 }); });
  bx(b, .2, .9, .26, 1.3, 2.1, -2.35, 'p', .03); b.cyl(.085, 3.5, 1.32, 3.6, -2.35, 'p', { seg: 10 }); b.cyl(.1, .1, 1.32, 5.35, -2.35, PD, { seg: 10 }); b.cyl(.055, 1.75, 1.32, 6.2, -2.35, 'p', { seg: 8 }); b.box(.26, .05, .05, 1.32, 6.6, -2.35, 'd', { bevel: 0 }); b.cyl(.04, .22, 1.32, 7.16, -2.35, 'd', { seg: 8 }); b.cyl(.018, 2.3, 1.32, 8.4, -2.35, 'd', { seg: 5 });
  for (let i = 0; i < 6; i++) { const x = -.8 + i * .32; b.tube([[x, 2.3 + (i % 2) * .1, -4.35], [x * .8, 1.82, -4.3], [x * .5, 1.8, -3.5]], .035, HOSE, { seg: 5, n: 6 }); }
  /* elevating frame and the four ribbed canisters, two wide and two high */
  b.part('barrel', [0, Y, Z], 'turret'); b.at(0, Y, Z, [-A, 0, 0], () => {
    S2(s => { bx(b, .16, .24, 4.2, s * .6, .08, 1.7, 'p', .02); rod(b, [s * .6, .0, .3], [-s * .6, 0, 1.9], .1, .07, PD); }); for (const z of [.25, 1.8, 3.15]) bx(b, 2.24, .16, .24, 0, .12, z, 'p', .02);
    /* saddle under the front third, with its lugs for the rams */
    S2(s => { bx(b, .14, .34, .42, s * 1.12, .16, 3.15, 'p', .025); b.box(.1, .2, .2, s * .98, -.06, 3.12, PD, { bevel: 0 }); });
    for (const x of [-.56, .56]) for (const j of [0, 1]) {
      const y = .69 + j * 1.0, w = .94, h = .9; bx(b, w, h, 5.2, x, y, 2.05, 'p', .03);
      for (let i = 0; i < 8; i++) b.box(w + .07, h + .06, .07, x, y, -.42 + i * .705, PD, { bevel: .012 }); b.box(w - .12, h - .12, .03, x, y, 4.665, 'd', { bevel: 0 }); b.box(w - .18, h - .18, .04, x, y, 4.675, PALE, { bevel: .01 }); b.box(.05, h - .2, .02, x, y, 4.7, 'd', { bevel: 0 });
      b.box(w - .14, h - .14, .04, x, y, -.565, PD, { bevel: 0 }); for (const u of [-.26, 0, .26]) b.cyl(.06, .06, x + u, y - .2, -.6, 'd', { rx: HP, seg: 8 }); b.box(.5, .14, .03, x, y + .16, -.59, 'd', { bevel: 0 });
      b.box(w + .03, h + .03, .5, x, y, 3.455, 't', { bevel: .012 });
      /* guard frames: rails past both ends of the outer flank */
      const s = Math.sign(x), X = x + s * (w / 2 + .1); for (const [a, c, e] of [[-.62, .38, -.62], [3.95, 4.95, 4.95]]) { for (const v of [-.36, .36]) b.box(.09, .09, Math.abs(c - a), X, y + v, (a + c) / 2, 'p', { bevel: .015 }); rod(b, [X, y - .32, a + .1], [X, y + .32, (a + c) / 2], .06, .05, 'p'); rod(b, [X, y + .32, (a + c) / 2], [X, y - .32, c - .1], .06, .05, 'p'); for (const z of [a + .06, c - .06]) b.box(.08, .72, .08, X, y, z, 'p', { bevel: .012 }); }
    }
  });
  const mz = (x, y) => [x, Y + Math.cos(A) * y + Math.sin(A) * 4.75, Z - Math.sin(A) * y + Math.cos(A) * 4.75]; b.meta.muzzle = mz(.54, 1.69); b.meta.muzzle2 = mz(-.54, .69); b.meta.recoil = 0; b.meta.h = 6.6;
}
/* sheet hood over a louvre; slatted panel on an end wall */
const blk2 = (b, s, x) => chunk(b, [[s * x, 3.38, 3.82], [s * x, 3.38, 4.42], [s * x, 3.34, 3.82], [s * x, 3.34, 4.42], [s * (x + .24), 3.3, 3.82], [s * (x + .24), 3.3, 4.42], [s * (x + .24), 3.27, 3.82], [s * (x + .24), 3.27, 4.42]], 'p', .008);
const vent2 = (b, x, y, z, w, h) => { const s = Math.sign(z - 3); b.box(w, h, .02, x, y, z, 'k', { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(w * .97, h / 12, .04, x, y - h / 2 + (i + .5) * h / 6, z + s * .01, PD, { rx: s * .5, bevel: 0 }); };

/* ---------- Sky Sabre: Land Ceptor on a MAN HX77 8x8, 10.34 x 2.55 x 3.3 m, eight missiles stood up at the tail ---------- */
/* the photographed vehicle is plain olive, not disruptive camouflage */
const SB = flat(0x545833, .68, .05), SBD = flat(0x43472c, .7, .05), SBK = flat(0x33372a, .75, .05), CNB = flat(0x23262a, .55, .1), BRZ = [0x8d8475, 0, 0, .6, 0, .42];
export function sabre(b) {
  const Q = [3.67, 1.87, -2.2, -3.7], R = .62;
  for (const z of Q) { S2(s => tire(b, s * 1.07, R, z, R, .4, s, SBD)); b.cyl(.1, 1.8, 0, R, z, 'd', { rz: HP, seg: 8 }); b.sph(.24, .0, R, z, 'd', { seg: 10 }); }
  S2(s => bx(b, .12, .34, 9.6, s * .42, 1.2, -.2, SBK, .02)); bx(b, 1.0, .12, 9.2, 0, 1.4, -.35, SBK, .02);
  /* cab: flat face, raked split screen, corners cut back, raised roof housing */
  const F = 4.98, w = 1.24, c = .2; blk(b, [[w, 1.3, 3.36], [w, 1.3, F - c], [w - c, 1.3, F], [w, 2.1, 3.36], [w, 2.1, F - c], [w - c, 2.1, F]], SB, .04); blk(b, [[w, 2.08, 3.36], [w, 2.08, F - c], [w - c, 2.08, F], [w - .12, 2.86, 3.4], [w - .12, 2.86, F - c - .2], [w - c - .1, 2.86, F - .2]], SB, .04);
  const W = [[-(w - c), 2.08, F], [w - c, 2.08, F], [w - c - .1, 2.86, F - .2], [-(w - c - .1), 2.86, F - .2]]; pane(b, onq(W, .04, .485, .12, .86), .02, 'g', [0, .2, 1]); pane(b, onq(W, .515, .96, .12, .86), .02, 'g', [0, .2, 1]);
  blk(b, [[1.02, 2.84, 3.42], [1.02, 2.84, F - .34], [.92, 3.26, 3.5], [.86, 3.14, F - .75], [.98, 2.96, F - .4]], SB, .035); bx(b, 1.5, .04, .72, 0, 3.27, 3.86, 't', .012);
  S2(s => {
    const D = [[s * w, 2.08, F - c], [s * w, 2.08, 3.36], [s * (w - .12), 2.86, 3.4], [s * (w - .12), 2.86, F - c - .2]]; pane(b, onq(D, .1, .56, .1, .84), .02, 'g', [s, .1, 0]); pane(b, onq(D, .68, .95, .1, .84), .02, 'g', [s, .1, 0]); for (const z of [F - c - .08, F - c - .98]) b.box(.014, .74, .02, s * (w + .002), 1.72, z, 'k', { bevel: 0 }); b.box(.03, .04, .16, s * (w + .01), 1.96, F - c - .84, 'k', { bevel: 0 });
    /* corner indicator, mirror arm and its two glasses, step */
    b.box(.2, .2, .2, s * 1.2, 1.62, F - .12, AMBER, { bevel: .03, ry: s * .5 }); b.tube([[s * 1.1, 2.8, F - .3], [s * 1.36, 2.86, F - .02], [s * 1.46, 2.7, F]], .02, 'k', { seg: 5, n: 6 }); bx(b, .1, .5, .24, s * 1.48, 2.42, F - .02, 'k', .02); bx(b, .1, .22, .22, s * 1.46, 2.8, F - .04, 'k', .02); b.box(.3, .04, .34, s * 1.08, .82, 4.62, 'k', { bevel: 0 }); rod(b, [s * 1.2, .82, 4.5], [s * 1.2, 1.3, 4.5], .03, .03, 'k');
    /* flat-topped mudguard over the first pair, one long one over the rear pair */
    const g = (pts) => { for (let i = 0; i < pts.length - 1; i++) rod(b, [s * 1.07, pts[i][1], pts[i][0]], [s * 1.07, pts[i + 1][1], pts[i + 1][0]], .06, .44, SB); }; g([[4.55, 1.12], [4.2, 1.42], [3.2, 1.42], [2.78, 1.2], [2.4, 1.42], [1.4, 1.42], [1.08, 1.05]]); g([[-1.25, 1.05], [-1.5, 1.62], [-2.7, 1.68], [-2.95, 1.52], [-3.2, 1.68], [-4.3, 1.66], [-4.5, 1.05]]); b.box(.05, .26, .24, s * 1.31, 1.36, -2.95, BLK, { bevel: 0 }); b.box(.42, .5, .03, s * 1.07, .8, -4.55, 'k', { bevel: 0 });
  });
  blk(b, [[1.24, 1.3, F - .5], [1.24, 1.0, F - .5], [1.2, 1.26, F + .05], [1.08, 1.3, F + .19], [1.02, .94, F + .19], [1.12, .94, F + .02], [.8, .72, F - .2]], SB, .035); b.box(.5, .12, .02, 0, 1.36, F + .02, flat(0xe8e6da), { bevel: 0 }); b.box(1.7, .05, .05, 0, 2.04, F + .02, SBD, { bevel: 0 }); for (const s of [-1, 1]) { for (const d of [0, .17]) beam(b, s * (.98 - d), 1.12, F + .2, .07); hook(b, s * .42, .98, F + .2); rod(b, [s * .1, 2.12, F + .03], [s * .55, 2.42, F - .06], .02, .02, 'k'); } b.box(.24, .3, .03, -.72, 1.68, F + .012, BLK, { bevel: 0 });
  /* behind the cab: quilted intake and exhaust on the right, upright spare wheel, battery box */
  bx(b, .5, 1.05, .5, -.95, 2.36, 3.0, BLK, .06); for (const y of [2.05, 2.3, 2.55]) b.box(.52, .03, .52, -.95, y, 3.0, 'k', { bevel: 0 }); b.cyl(.09, 1.0, -.95, 3.0, 2.68, 'd', { seg: 10 }); b.lathe([[.3, -.2], [.62, -.2], [.62, .2], [.3, .2], [.3, -.2]], 0, 2.4, 2.45, BLK, { axis: 'z', seg: 22, crease: .5 }); b.cyl(.32, .3, 0, 2.4, 2.45, SBD, { rx: HP, seg: 14 }); S2(s => bx(b, .5, .46, .62, s * 1.02, 1.92, 3.02, SB, .025)); bx(b, 1.0, .9, .5, .72, 2.35, 3.0, SBD, .04);
  /* side lockers and tanks between the axles */
  S2(s => { bx(b, .5, .62, .66, s * 1.02, 1.05, -.66, SB, .025); b.box(.02, .36, .12, s * 1.275, 1.05, -.66, 'd', { bevel: 0 }); bx(b, .56, .62, 1.26, s * 1.0, 1.05, .46, s < 0 ? SBD : SB, .12); for (const z of [.12, .46, .8]) b.box(.58, .64, .035, s * 1.0, 1.05, z, 'd', { bevel: .1 }); });
  /* launcher bed: two rails to the tail, tail lights, chevrons */
  S2(s => { bx(b, .2, .3, 7.0, s * .62, 1.66, -1.6, SB, .025); bx(b, .1, .12, 4.4, s * .95, 1.74, -1.9, SBD, .015); }); for (let i = 0; i < 6; i++) bx(b, 1.9, .09, .16, 0, 1.76, -4.0 + i * 1.0, SBD, .012); bx(b, 1.8, .05, 3.6, 0, 1.72, -1.7, SBK, .01);
  bx(b, 2.5, .16, .3, 0, 1.72, -4.85, SB, .025); bx(b, 2.3, .28, .1, 0, 1.18, -4.95, 'd', .02); S2(s => { b.box(.5, .13, .05, s * .9, 1.24, -5.01, TAIL, { bevel: 0 }); b.box(.12, .13, .055, s * .74, 1.24, -5.012, AMBER, { bevel: 0 }); for (let i = 0; i < 4; i++) b.box(.125, .15, .04, s * .9 - .19 + i * .127, .98, -5.0, i % 2 ? CHEVY : CHEV, { bevel: 0 }); bar(b, [s * .62, 1.62, -5.3], [s * 1.02, 1.62, -5.3], .12, SBD, 14); rod(b, [s * .8, 1.66, -4.9], [s * .8, 1.62, -5.25], .1, .1, SB); }); b.box(.5, .13, .02, .1, 1.36, -4.95, flat(0xe8c820), { bevel: 0 });
  /* four stabiliser jacks: tall housings on brackets, dark legs down to their feet */
  S2(s => { for (const [z, x] of [[-4.55, 1.42], [1.42, 1.38]]) { bx(b, .24, 2.2, .24, s * x, 2.86, z, SB, .03); bx(b, .3, .16, .34, s * x, 4.0, z, SBD, .025); chunk(b, [[s * .8, 1.62, z - .14], [s * .8, 1.62, z + .14], [s * 1.5, 1.62, z - .14], [s * 1.5, 1.62, z + .14], [s * .8, 1.86, z - .14], [s * .8, 1.86, z + .14], [s * 1.5, 2.3, z - .14], [s * 1.5, 2.3, z + .14]], SB, .025); b.cyl(.085, 1.75, s * x, .9, z, BLK, { seg: 12 }); b.cyl(.2, .06, s * x, .04, z, 'd', { seg: 14 }); b.tube([[s * x, 3.95, z + .16], [s * (x - .06), 3.85, z + .3], [s * (x - .1), 3.5, z + .15]], .025, HOSE, { seg: 5, n: 6 }); } });
  /* equipment block: radio rack in the middle, cabinets either side, cooling drum along the top */
  bx(b, 2.3, .12, 3.0, 0, 1.92, .75, SB, .02); for (const s of [-1, 1]) { bx(b, .7, 1.2, .66, s * .78, 2.62, -.36, SB, .03); bx(b, .7, 1.5, .5, s * .78, 2.76, 1.98, SB, .03); bx(b, .6, 1.12, 1.5, s * .7, 2.56, .82, SBK, .02); for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) { bx(b, .1, .28, .4, s * 1.02, 2.2 + i * .35, .36 + j * .46, i === 1 && j < 2 ? PALE : SBD, .015); b.cyl(.035, .03, s * 1.08, 2.24 + i * .35, .28 + j * .46, 'd', { rz: HP, seg: 6 }); } b.cyl(.13, 1.6, s * .72, 3.28, .8, SB, { rx: HP, seg: 12 }); for (const y of [2.3, 2.9]) latch(b, s * 1.13, y, -.36, s); rail3(b, s); }
  bx(b, .74, 1.0, 2.2, 0, 2.5, .8, SBD, .03); bx(b, 2.2, .1, 1.2, 0, 3.18, 1.7, SB, .02); bx(b, .5, .42, .5, .55, 3.5, 1.85, SB, .03); b.cyl(.2, .3, -.55, 2.3, -.95, BLK, { rx: HP, seg: 12 });
  /* telescopic data-link mast on the right with its domed head */
  b.cyl(.13, .9, -.72, 3.7, 1.44, SB, { seg: 12 }); b.cyl(.105, 1.35, -.72, 4.8, 1.44, BRZ, { seg: 12 }); b.cyl(.085, 1.25, -.72, 6.1, 1.44, BRZ, { seg: 12 }); b.cyl(.065, 1.15, -.72, 7.25, 1.44, BRZ, { seg: 12 }); for (const y of [4.15, 5.47, 6.72]) b.cyl(.115, .06, -.72, y, 1.44, SBD, { seg: 12 }); b.lathe([[.001, 0], [.36, 0], [.37, .06], [.34, .1], [.33, .34], [.27, .52], [.15, .63], [.001, .66]], -.72, 7.8, 1.44, SB, { axis: 'y', seg: 20, crease: .7 }); for (const a of [.6, 2.7, 4.8]) bar(b, [-.72 + Math.cos(a) * .42, 3.24, 1.44 + Math.sin(a) * .42], [-.72, 4.1, 1.44], .02, SBD, 5);
  /* erecting rams */
  S2(s => { const p = [s * .3, 2.05, -.75], q = [s * .3, 4.02, -4.6], m = p.map((v, i) => v + (q[i] - v) * .46); bar(b, p, m, .11, SB, 12); bar(b, m, q, .055, 'd', 10); b.cyl(.135, .12, ...m, SBD, { seg: 12, rx: -1.1 }); });
  /* the pack: hook-arm spine, tray and side trusses, two cells of four missile canisters, tilted 10 degrees toward the cab */
  b.at(0, 1.86, -4.95, [.17, 0, 0], () => {
    S2(s => { bx(b, .15, 4.0, .24, s * .27, 2.05, .02, SB, .025); bx(b, .13, 3.5, .16, s * 1.13, 2.0, -.08, SB, .02); bx(b, .11, 3.0, .12, s * 1.13, 1.8, -1.12, SB, .018); for (const [p, q] of [[[.42, -.12], [2.0, -1.08]], [[2.0, -1.08], [3.2, -.1]]]) rod(b, [s * 1.17, p[0], p[1]], [s * 1.17, q[0], q[1]], .12, .08, SB); for (const y of [.36, 3.2]) bx(b, .1, .14, 1.06, s * 1.17, y, -.6, SB, .018);
      rod(b, [s * .26, .4, -.12], [s * .26, 2.6, -1.08], .1, .06, SB); });
    bx(b, .3, 3.8, .3, 0, 1.9, .1, SBD, .03); for (const y of [.34, 1.3, 2.35, 3.2]) bx(b, 2.44, .13, .13, 0, y, -.02, SB, .018); bx(b, 2.46, .1, 1.16, 0, .22, -.6, SBD, .02); for (const y of [3.2]) bx(b, 2.44, .12, .1, 0, y, -1.14, SB, .015); bx(b, 2.44, .12, .1, 0, .34, -1.14, SB, .015);
    /* hook arm folded back over the top */
    bx(b, .3, .5, .3, 0, 4.0, .05, SB, .03); rod(b, [0, 4.08, .1], [0, 4.24, -.92], .22, .26, SB); b.tube([[0, 4.2, -.86], [0, 4.44, -.98], [0, 4.46, -1.18], [0, 4.3, -1.26]], .05, SB, { seg: 7, n: 8 }); S2(s => rod(b, [s * .1, 3.92, 0], [s * .1, 3.98, -.8], .1, .05, SB)); bx(b, .34, .2, .26, 0, 3.96, -.84, SB, .03); S2(s => rod(b, [s * .08, 3.9, -.84], [s * .08, 3.25, -1.0], .035, .035, 'd'));
    for (const s of [-1, 1]) for (const i of [0, 1]) for (const j of [0, 1]) {
      const x = s * (.45 + i * .4), z = -.3 - j * .5; bx(b, .34, 3.35, .34, x, 2.02, z, CNB, .02); bx(b, .37, .1, .37, x, 3.7, z, CNB, .02); b.box(.29, .03, .29, x, 3.76, z, 't', { bevel: .008 }); for (const y of [.7, 1.65, 2.75]) b.box(.345, .025, .345, x, y, z, 'd', { bevel: 0 });
      if (j) { b.box(.05, .34, .012, x + .05, 2.35, z - .176, flat(0xd9d8cc), { bevel: 0 }); b.box(.09, .12, .012, x - .05, 2.02, z - .176, flat(0x7fb6bd), { bevel: 0 }); b.cyl(.03, 2.9, x + s * .2, 1.8, z - .2, 'd', { seg: 6 }); for (const y of [.34, 3.2]) { bx(b, .1, .2, .1, x + s * .2, y, z - .3, RAM, .012); bx(b, .08, .16, .1, x - s * .14, y, z - .3, RAM, .012); } }
    }
  });
  b.meta.muzzle = [.9, 5.5, -5.1]; b.meta.muzzle2 = [-.9, 5.5, -5.1]; b.meta.recoil = 0; b.meta.h = 6.5;
}
const rail3 = (b, s) => { for (const y of [2.4, 2.95]) rod(b, [s * 1.18, y, .1], [s * 1.18, y, 1.6], .03, .03, 'p'); for (const z of [.1, .85, 1.6]) rod(b, [s * 1.18, 1.98, z], [s * 1.18, 2.95, z], .03, .03, 'p'); };

/* ---------- AN/TPQ-53 on its FMTV lorry (6.93 x 2.43 m) with the generator trailer hitched behind ---------- */
export function q53(b) {
  const Q = [2.4, -.95, -2.35], R = .59; for (const z of Q) { S2(s => tire(b, s * 1.03, R, z, R, .4, s, 'p')); b.cyl(.09, 1.7, 0, R, z, 'd', { rz: HP, seg: 8 }); b.sph(.2, 0, R, z, 'd', { seg: 10 }); }
  S2(s => bx(b, .1, .28, 6.3, s * .42, 1.0, -.2, PDD, .02));
  /* armoured cab: widest at the belt, screens raked back, chin cut in below */
  blk(b, [[1.2, 1.62, 1.55], [1.2, 1.62, 3.0], [.95, 1.62, 3.38], [1.02, 2.72, 1.6], [1.0, 2.72, 2.6], [.82, 2.7, 2.86], [1.14, 1.08, 1.55], [1.12, 1.1, 2.94], [.88, 1.06, 3.2]], 'p', .035);
  { const F = [[-.95, 1.62, 3.38], [.95, 1.62, 3.38], [.82, 2.7, 2.86], [-.82, 2.7, 2.86]]; pane(b, onq(F, .05, .48, .1, .86), .02, 'g', [0, .4, 1]); pane(b, onq(F, .52, .95, .1, .86), .02, 'g', [0, .4, 1]); }
  b.box(1.0, .34, .03, .02, 1.36, 3.31, BLK, { rx: .3, bevel: 0 }); for (let i = 0; i < 5; i++) b.box(1.0, .022, .03, .02, 1.23 + i * .065, 3.29 + i * .02, 'p', { rx: .3, bevel: 0 }); S2(s => rod(b, [s * .02, 1.52, 3.36], [s * .3, 1.2, 3.28], .05, .03, 'p')); b.box(1.6, .05, .1, 0, 2.74, 2.78, PD, { bevel: 0 }); for (const x of [-.72, -.16, 0, .16, .72]) b.box(.13, .05, .06, x, 2.75, 2.85, AMBER, { bevel: 0 }); bx(b, 1.15, .05, .82, 0, 2.75, 2.06, 't', .012);
  S2(s => {
    const D = [[s * 1.2, 1.62, 3.0], [s * 1.2, 1.62, 1.55], [s * 1.02, 2.72, 1.6], [s * 1.0, 2.72, 2.6]]; pane(b, onq(D, .1, .52, .14, .82), .02, 'g', [s, .2, 0]); for (const z of [2.88, 1.86]) b.box(.014, .46, .02, s * 1.185, 1.36, z, 'k', { bevel: 0 }); b.box(.05, .05, .16, s * 1.2, 1.5, 2.02, 'k', { bevel: 0 }); vent(b, s * 1.115, 2.2, 1.74, .4, .2, s, 5);
    b.tube([[s * 1.05, 2.5, 2.78], [s * 1.34, 2.56, 3.0], [s * 1.36, 2.3, 3.04]], .018, 'p', { seg: 5, n: 6 }); bx(b, .06, .46, .22, s * 1.36, 2.1, 3.04, 'k', .015); whip(b, s * .94, 2.72, 1.72, 3.0);
    /* bumper with a pair of round lamps each side, step, sloped mudguard */
    for (const [d, r, c] of [[0, .095, AMBER], [.21, .11, LAMP]]) { b.cyl(r * 1.2, .06, s * (1.0 - d), 1.0, 3.45, 'p', { rx: HP, seg: 12 }); b.cyl(r, .05, s * (1.0 - d), 1.0, 3.475, c, { rx: HP, seg: 12 }); } hook(b, s * .42, 1.0, 3.5); rod(b, [s * 1.05, 1.32, 1.55], [s * 1.05, 1.08, 1.28], .05, .4, 'p'); bx(b, .44, .05, .5, s * 1.03, 1.24, 1.72, 'p', .012);
  });
  blk(b, [[1.18, .92, 3.2], [1.18, 1.14, 3.2], [1.1, 1.12, 3.44], [1.1, .92, 3.44], [.7, .66, 3.34], [.7, .66, 3.1]], 'p', .025); S2(s => { for (let i = 0; i < 3; i++) b.box(.4, .035, .02, s * .4, .74 + i * .07, 3.39 + i * .015, PDD, { rx: .3, bevel: 0 }); });
  /* spare, air intake stack, power and cooling boxes behind the cab */
  b.cyl(.09, .7, -.98, 2.1, 1.36, HOSE, { seg: 10 }); blk(b, [[.14, 2.42, 1.2], [.14, 2.7, 1.2], [.14, 2.42, 1.44], [.18, 2.74, 1.6], [.18, 2.58, 1.6]], BLK, .02, { x: -.98 }); for (let i = 0; i < 5; i++) b.cyl(.105, .05, -.98, 1.72 + i * .1, 1.36, BLK, { seg: 10 });
  bx(b, 2.2, .1, 4.4, 0, 1.24, -1.0, 'd', .02); bx(b, .8, 1.02, .6, -.78, 1.8, .92, 'p', .025); bx(b, .8, .8, .7, .74, 1.7, .95, 'p', .025); bx(b, .6, .9, .5, 0, 1.74, .95, PD, .025); b.box(.02, .7, .3, -1.185, 1.84, .92, PD, { bevel: 0 }); vent(b, 1.145, 1.72, .95, .46, .46, 1, 5); for (const y of [1.55, 2.1]) latch(b, -1.18, y, .68, -1); b.cyl(.2, .3, -.92, 1.5, 1.5, PD, { rz: HP, seg: 14 });
  S2(s => { bx(b, .4, .5, .8, s * 1.0, .92, .3, s > 0 ? 'p' : PDD, .03); bx(b, .06, .22, 2.6, s * 1.2, 1.16, -1.7, 'p', .015); b.box(.42, .42, .03, s * 1.03, .78, -3.05, 'k', { bevel: 0 }); b.box(.16, .1, .04, s * 1.0, 1.05, -3.44, TAIL, { bevel: 0 }); rod(b, [s * 1.03, 1.26, -.2], [s * 1.03, 1.1, -.3], .05, .42, 'p'); });
  /* four levelling jacks */
  S2(s => { for (const z of [1.28, -3.1]) { bx(b, .5, .2, .24, s * 1.14, 1.2, z, 'p', .025); bx(b, .26, .8, .28, s * 1.42, 1.22, z, 'p', .03); b.cyl(.09, 1.1, s * 1.42, 1.8, z, 'p', { seg: 12 }); b.cyl(.095, .8, s * 1.42, .48, z, BLK, { seg: 12 }); b.lathe([[.001, 0], [.36, 0], [.36, .04], [.12, .12], [.001, .14]], s * 1.42, 0, z, 'p', { axis: 'y', seg: 18, crease: .5 }); rod(b, [s * 1.36, .12, z - .08], [s * .95, .86, z + (z > 0 ? -.6 : .7)], .05, .05, 'p'); } bx(b, .06, .36, .34, s * 1.59, 1.3, 1.28, PD, .012); });
  /* tail: cooling units and cable drum */
  bx(b, 1.0, .52, .7, -.55, 1.56, -3.06, 'p', .025); bx(b, .9, .36, .7, .6, 1.48, -3.06, 'p', .025); vent2(b, -.55, 1.56, -3.42, .7, .34); bx(b, 2.3, .16, .1, 0, 1.12, -3.45, 'd', .02);
  /* generator trailer: two wheels, tray of cans in front, tall enclosed set */
  const g = -6.25; S2(s => { tire(b, s * .95, .5, g, .5, .3, s, 'p'); chunk(b, [[s * .74, 1.08, g - .3], [s * 1.12, 1.08, g - .3], [s * .74, 1.08, g + .3], [s * 1.12, 1.08, g + .3], [s * .74, .82, g - .66], [s * 1.12, .82, g - .66], [s * .74, .82, g + .66], [s * 1.12, .82, g + .66], [s * .74, 1.04, g], [s * 1.12, 1.04, g]], 'p', .015); rod(b, [s * .5, .74, -4.9], [0, .76, -3.75], .09, .08, 'p'); bx(b, .1, .16, 2.9, s * .5, .74, g - .05, PD, .02); b.box(.16, .1, .04, s * .8, .8, g - 1.52, TAIL, { bevel: 0 }); }); b.cyl(.07, 1.7, 0, .5, g, 'd', { rz: HP, seg: 8 }); bx(b, 1.5, .1, 2.8, 0, .86, g - .05, 'p', .02); b.cyl(.05, .7, .0, .4, -4.2, 'd', { seg: 8 }); b.torus(.07, .025, 0, .78, -3.68, 'm', { rx: HP, seg: 10 });
  bx(b, 1.32, 1.36, 1.86, 0, 1.6, g - .42, 'p', .03); bx(b, 1.16, .05, 1.66, 0, 2.3, g - .42, 't', .012); S2(s => { for (const z of [g - .9, g - .1]) b.box(.012, 1.2, .018, s * .662, 1.58, z, 'k', { bevel: 0 }); b.box(.02, .4, .2, s * .665, 1.75, g - .3, BLK, { bevel: 0 }); vent(b, s * .66, 1.72, g + .22, .5, .36, s, 5); }); vent2(b, 0, 1.62, g - 1.36, .8, .5); for (let i = 0; i < 4; i++) bx(b, .2, .44, .34, -.45 + i * .3, 1.12, g + .85, i % 2 ? PD : 'p', .03); b.tube([[.2, 1.0, -4.95], [.3, .6, -4.2], [.25, 1.1, -3.5]], .04, HOSE, { seg: 5 });
  /* antenna: turntable, trunnion frame, flat panel leaning back ten degrees, IFF bar along its top */
  const o = -.95; b.part('radar', [0, 1.3, o]); b.cyl(.86, .14, 0, 1.38, o, 'd', { seg: 24 }); bx(b, 1.7, .22, 1.9, 0, 1.56, o + .1, 'p', .03); bx(b, 1.5, .3, .7, 0, 1.8, o - .5, PD, .03); S2(s => { chunk(b, [[s * .86, 1.66, o - .3], [s * 1.0, 1.66, o - .3], [s * .86, 1.66, o + .95], [s * 1.0, 1.66, o + .95], [s * .86, 2.6, o + .5], [s * 1.0, 2.6, o + .5], [s * .86, 2.6, o + .72], [s * 1.0, 2.6, o + .72]], 'p', .02); bar(b, [s * .98, 1.8, o - .5], [s * .98, 3.1, o + .02], .08, 'p', 10); bar(b, [s * .98, 3.1, o + .02], [s * .98, 4.1, o + .36], .05, RAM, 8); });
  b.at(0, 2.5, o + .68, [-.17, 0, 0], () => {
    blk(b, [[1.06, 0, -.14], [1.06, 0, .16], [1.02, .05, .2], [1.0, 2.5, -.14], [1.0, 2.5, .16], [.96, 2.45, .2]], 'p', .025); bx(b, 1.86, 2.28, .02, 0, 1.26, .205, 'p', .006); for (let i = 0; i < 5; i++) S2(s => b.box(.04, .12, .08, s * 1.04, .3 + i * .46, .1, BLK, { bevel: 0 }));
    for (let i = 0; i < 5; i++) bx(b, 1.9, .06, .1, 0, .2 + i * .52, -.18, PD, .012); S2(s => { bx(b, .16, 2.3, .2, s * .82, 1.25, -.24, 'p', .025); b.tube([[s * 1.08, 2.2, -.05], [s * 1.12, 1.2, .0], [s * 1.02, .2, -.1], [s * .9, -.4, -.3]], .03, HOSE, { seg: 5 }); }); bx(b, 1.2, 1.5, .24, 0, 1.2, -.3, PD, .03); for (const s of [-1, 1]) b.cyl(.24, .04, s * .3, 1.5, -.43, 'k', { rx: HP, seg: 14 });
    bx(b, 2.1, .12, .3, 0, 2.58, -.02, PD, .02); bx(b, 2.24, .46, .26, 0, 2.9, .02, 't', .03);
  });
  b.part('body'); b.meta.h = 5.9;
}

/* ---------- Centurion C-RAM: Phalanx mount on its low-bed semi-trailer, 14.8 m, two axles under the generators ---------- */
/* twin road wheels: ribbed tread, big dished disc with its hub and nuts */
const road = (b, z, r, w, x, rim) => S2(s => { for (const X of [x, x - w * 1.12]) { b.lathe([[r * .6, -w / 2], [r * .9, -w / 2], [r, -w * .38], [r, w * .38], [r * .9, w / 2], [r * .6, w / 2]], s * X, r, z, BLK, { axis: 'x', seg: 24, crease: .6 }); b.cyl(r * 1.003, .02, s * X, r, z, 'k', { rz: HP, seg: 24 }); }
  const e = s * (x + w / 2); b.cyl(r * .63, w * .9, s * x, r, z, rim, { rz: HP, seg: 24 }); b.cyl(r * .55, .012, e - s * w * .04, r, z, flat(0xc9c7bf, .5, .1), { rz: HP, seg: 24 }); b.torus(r * .6, .022, e - s * .012, r, z, rim, { ry: HP, seg: 24 }); b.cyl(r * .24, .07, e + s * .0, r, z, 'm', { rz: HP, seg: 12 }); for (let i = 0; i < 10; i++) { const a = i * TAU / 10; b.cyl(.016, .04, e, r + Math.sin(a) * r * .36, z + Math.cos(a) * r * .36, 'd', { rz: HP, seg: 5 }); } });
/* rounded camouflage patch in the z-y plane, kept inside its panel */
const blot = (z, y, w, h, q, z0, z1, y0, y1) => Array.from({ length: 14 }, (_, i) => { const a = i / 14 * TAU, r = 1 + .28 * Math.sin(a * 2 + q) + .2 * Math.sin(a * 3 + q * 2.3); return [Math.max(z0, Math.min(z1, z + Math.cos(a) * w * r)), Math.max(y0, Math.min(y1, y + Math.sin(a) * h * r))]; });
export function centurion(b) {
  const X = 1.12, Q = [-5.45, -6.8]; for (const z of Q) { road(b, z, .53, .28, X, flat(0xe4e2da, .5, .1)); b.cyl(.09, 2, 0, .53, z, 'd', { rz: HP, seg: 8 }); }
  /* bed, rear platform with its rounded skirt, gooseneck */
  blk(b, [[1.28, .74, -4.4], [1.28, .5, -4.4], [1.28, .74, 5.0], [1.28, .5, 5.0]], 'p', .025); S2(s => { bx(b, .1, .3, 9.4, s * 1.3, .62, .3, 'p', .02); for (const z of [-3.6, -.6, 1.6, 3.6]) b.torus(.06, .018, s * 1.37, .62, z, 'd', { ry: HP, seg: 8 }); for (const z of [-2.2, .6]) b.box(.02, .07, .12, s * 1.36, .62, z, AMBER, { bevel: 0 });
    plate(b, [[-4.35, .6], [-4.35, 1.28], [-7.4, 1.28], [-7.4, .95], [-7.32, .95], [-7.32, 1.12], [-4.75, 1.12], [-4.62, .95], [-4.55, .6]].slice(0, 4).map(q => q), s * 1.26, s * 1.36, 'p', .02); });
  bx(b, 2.72, .14, 3.1, 0, 1.24, -5.87, 'p', .025); bx(b, 2.6, .3, .1, 0, 1.1, -7.4, 'p', .02); S2(s => { for (const x of [1.18, 1.0]) b.cyl(.08, .03, s * x, 1.1, -7.46, TAIL, { rx: HP, seg: 10 }); });
  blk(b, [[1.28, .5, 4.6], [1.28, 2.05, 4.6], [1.28, .5, 5.15], [1.28, 2.05, 5.5]], 'p', .03); blk(b, [[1.28, 2.05, 4.6], [1.28, 1.82, 5.2], [1.28, 2.05, 7.4], [1.28, 1.82, 7.4]], 'p', .025); S2(s => { chunk(b, [[s * 1.12, 1.82, 5.4], [s * 1.28, 1.82, 5.4], [s * 1.12, 1.82, 6.2], [s * 1.28, 1.82, 6.2], [s * 1.12, 1.3, 5.2], [s * 1.28, 1.3, 5.2]], 'p', .02); foot(b, s * .8, 5.7, 1.8, .08, .26, 'p'); b.torus(.06, .018, s * 1.3, 1.94, 6.4, 'd', { ry: HP, seg: 8 }); }); b.cyl(.06, .2, 0, 1.72, 6.6, 'm', { seg: 10 });
  /* chillers on the gooseneck, equipment shelter behind them */
  S2(s => { bx(b, 1.12, 1.46, 1.35, s * .62, 2.79, 6.2, 'p', .03); b.box(.9, 1.1, .03, s * .62, 2.8, 6.89, BLK, { bevel: 0 }); for (let i = 0; i < 7; i++) b.box(.9, .03, .04, s * .62, 2.34 + i * .155, 6.9, 'p', { bevel: 0 }); for (const u of [-.35, 0, .35]) b.box(.03, 1.1, .035, s * .62 + u, 2.8, 6.905, 'p', { bevel: 0 }); b.tube([[s * 1.18, 3.2, 5.9], [s * 1.32, 2.9, 5.8], [s * 1.24, 2.3, 5.4], [s * 1.2, 2.1, 5.0]], .04, HOSE, { seg: 5 }); });
  bx(b, 2.45, 2.75, 2.3, 0, 2.14, 3.2, 'p', .025); bx(b, 2.55, .07, 2.4, 0, 3.55, 3.2, 'p', .015); bx(b, 2.1, .05, 2.0, 0, 3.6, 3.2, 't', .012); S2(s => { for (const z of [2.12, 4.28]) b.box(.08, 2.7, .05, s * 1.22, 2.14, z, PD, { bevel: 0 }); b.box(.014, 2.3, .02, s * 1.23, 2.1, 2.9, 'k', { bevel: 0 }); b.box(.014, 2.3, .02, s * 1.23, 2.1, 3.9, 'k', { bevel: 0 }); bx(b, .16, .56, .34, s * 1.3, 2.3, 2.5, 'p', .02); bx(b, .12, .34, .24, s * 1.28, 2.95, 2.5, 'p', .015); for (const u of [-.08, 0, .08]) b.cyl(.02, .9, s * 1.27, 1.6, 2.5 + u, PD, { seg: 5 }); b.box(.02, .2, .28, s * 1.235, 1.72, 3.4, flat(0xeae7dc), { bevel: 0 }); bx(b, .3, .8, .7, s * 1.2, 1.16, 2.0, 'p', .02); for (const z of [2.2, 4.2]) b.torus(.06, .018, s * 1.1, 3.62, z, 'd', { ry: HP, seg: 8 }); });
  /* square barbette with its bolted covers, power cabinets in front, wide base plate */
  const c = -2.05; bx(b, 2.5, 1.06, 2.5, 0, 1.28, c, 'p', .03); for (let k = 0; k < 4; k++) b.at(0, 0, c, k * HP, () => { b.box(2.1, .82, .03, 0, 1.28, 1.26, PD, { bevel: 0 }); b.box(2.02, .74, .03, 0, 1.28, 1.268, 'p', { bevel: 0 }); for (const u of [-.98, -.5, 0, .5, .98]) for (const y of [.9, 1.66]) b.box(.05, .08, .03, u, y, 1.285, 'd', { bevel: 0 }); }); S2(s => { bx(b, 1.0, 1.05, .8, s * .62, 1.28, -.28, 'p', .025); b.box(.02, .8, .5, s * 1.125, 1.28, -.28, PD, { bevel: 0 }); bx(b, .2, .6, .3, s * 1.2, 1.5, .24, 'p', .02); });
  b.cyl(1.2, .1, 0, 1.86, c, BLK, { seg: 24 }); { const h = 1.42, k = .42; chunk(b, [[-h, h - k], [-h + k, h], [h - k, h], [h, h - k], [h, -h + k], [h - k, -h], [-h + k, -h], [-h, -h + k]].flatMap(([x, z]) => [[x, 1.93, z + c], [x, 2.1, z + c]]), 'p', .025); }
  /* two camouflaged generators over the wheels, jacks on pads */
  const CM = [flat(0x3c4430, .7, .05), flat(0x2a2c26, .7, .05), flat(0x4d4030, .7, .05)]; S2(s => { bx(b, 1.12, 1.4, 2.5, s * .64, 2.02, -6.0, CM[0], .035); const S = s * 1.2; for (const [z, y, w, h, k, q] of [[-5.25, 2.35, .42, .3, 1, 0], [-6.3, 1.72, .7, .3, 1, 2], [-6.85, 2.42, .32, .26, 2, 4], [-5.45, 1.66, .5, .24, 2, 1], [-6.2, 2.42, .34, .2, 1, 5]]) plate(b, blot(z, y, w, h, q, -7.22, -4.78, 1.36, 2.68), Math.min(S, S + s * .005), Math.max(S, S + s * .005), CM[k], 0); b.at(s * .64, 2.72, 0, [0, 0, HP], () => { for (const [z, y, w, h, k, q] of [[-5.4, .1, .5, .3, 1, 3], [-6.5, -.2, .55, .28, 2, 0], [-6.95, .25, .24, .2, 1, 1]]) plate(b, blot(z, y, w, h, q, -7.22, -4.78, -.53, .53), 0, .005, CM[k], 0); }); for (const z of [-5.3, -6.0, -6.7]) b.box(.012, 1.2, .018, S, 2.0, z, 'k', { bevel: 0 }); b.box(.02, .3, .46, S, 2.35, -5.65, BLK, { bevel: 0 }); vent2(b, s * .64, 2.1, -7.26, .8, .7); b.cyl(.05, .2, s * .6, 2.8, -5.2, 'd', { seg: 8 }); });
  S2(s => { for (const z of [-4.15, .4, 3.0]) { bx(b, .3, .18, .2, s * 1.45, .8, z, BLK, .02); bx(b, .15, 1.0, .15, s * 1.58, .72, z, BLK, .02); bx(b, .19, .24, .19, s * 1.58, 1.2, z, BLK, .02); b.box(.34, .05, .34, s * 1.58, .14, z, BLK, { bevel: 0 }); bx(b, .62, .1, .7, s * 1.58, .055, z, flat(0x2b2723, .9, 0), .012); } });
  /* Phalanx Block 1B: train platform, slab cheeks full of access covers, white radome tipping with the gun */
  const T = [0, 2.1, c], y = 3.42; b.part('turret', T); b.lathe([[.001, 0], [1.02, 0], [1.02, .1], [.9, .18], [.001, .18]], 0, 2.08, c, 'd', { axis: 'y', seg: 26, crease: .5 }); bx(b, 1.9, .2, 1.7, 0, 2.34, c, 'p', .03);
  S2(s => { chunk(b, [[s * .56, 2.4, c - .82], [s * 1.06, 2.4, c - .82], [s * .56, 2.4, c + .7], [s * 1.06, 2.4, c + .7], [s * .56, 3.0, c + .66], [s * 1.02, 3.0, c + .66], [s * .56, 3.72, c + .16], [s * .92, 3.72, c + .16], [s * .56, 3.72, c - .5], [s * .92, 3.72, c - .5], [s * .56, 3.3, c - .82], [s * 1.0, 3.3, c - .82]], 'p', .03);
    for (const [Y, z, h, d] of [[2.72, -.35, .44, .5], [2.72, .28, .44, .5], [3.2, -.42, .34, .44], [3.2, .16, .34, .5], [3.54, -.2, .24, .5]]) b.at(s * (1.055 - Math.max(0, Y - 2.95) * .16), Y, c + z, [0, 0, s * .1], () => { b.box(.05, h, d, 0, 0, 0, PD, { bevel: .012 }); b.box(.04, h - .1, d - .1, s * .02, 0, 0, 'p', { bevel: .012 }); }); b.cyl(.2, .12, s * .55, y, c - .05, 'd', { rz: HP, seg: 14 }); for (const [Y, z] of [[2.75, .78], [3.02, .7], [3.28, .52], [3.52, .36]]) { rod(b, [s * .66, Y, c + z + .06], [s * .92, Y, c + z + .06], .025, .025, 'd'); for (const x of [.68, .9]) rod(b, [s * x, Y, c + z - .08], [s * x, Y, c + z + .06], .022, .022, 'd'); } b.box(.2, .3, .06, s * .8, 2.62, c + .75, PD, { bevel: 0 }); });
  b.part('barrel', [0, y, c - .05], 'turret'); b.at(0, y, c - .05, [-.32, 0, 0], () => {
    b.lathe([[.001, 0], [.5, 0], [.53, .08], [.53, 1.5], [.5, 1.7], [.41, 1.87], [.26, 1.98], [.001, 2.03]], 0, .1, -.34, RADOME, { axis: 'y', seg: 26, crease: .7 }); for (const Y of [.32, .95, 1.44]) b.cyl(.534, .018, 0, Y, -.34, flat(0xb9bab4), { seg: 26 }); for (let k = 0; k < 6; k++) b.box(.05, .06, .04, Math.sin(k * 1.05) * .53, .98, -.34 + Math.cos(k * 1.05) * .53, flat(0xb9bab4), { ry: k * 1.05, bevel: 0 });
    bx(b, 1.02, .4, .9, 0, -.12, -.2, 'p', .04);
    /* open-fronted gun housing between the cheeks */
    S2(s => bx(b, .07, .5, .95, s * .46, .14, .34, 'p', .015)); bx(b, .98, .06, .62, 0, .4, .5, 'p', .015); b.box(.86, .42, .04, 0, .14, .3, BLK, { bevel: 0 });
    /* infrared sight on the left of the dome */
    bx(b, .3, .4, .5, .66, .85, -.2, RADOME, .03); b.cyl(.1, .04, .66, .88, .07, 'g', { rx: HP, seg: 12 }); bx(b, .2, .16, .3, .56, .62, -.24, RADOME, .02);
    /* gun: fat ammunition drum slung underneath with its round end clear of the cheeks, feed chute, six barrels and the braces to the muzzle clamp */
    b.cyl(.37, 1.2, 0, -.5, .62, DRM, { rx: HP, seg: 24 }); for (const z of [.0, .62, 1.2]) b.cyl(.39, .05, 0, -.5, z, DRMD, { rx: HP, seg: 24 }); b.cyl(.3, .03, 0, -.5, 1.235, GUN, { rx: HP, seg: 20 }); b.cyl(.1, .1, 0, -.5, 1.27, DRM, { rx: HP, seg: 12 }); for (let k = 0; k < 4; k++) b.at(0, -.5, 1.26, [0, 0, k * HP + .5], () => b.box(.05, .26, .03, 0, .17, 0, DRM, { bevel: 0 })); b.tube([[.3, -.42, 1.12], [.42, -.2, 1.02], [.34, .04, .86], [.14, .06, .74]], .085, DRMD, { seg: 7 }); b.cyl(.18, .8, 0, .02, .62, GUN, { rx: HP, seg: 14 });
    for (let k = 0; k < 6; k++) b.cyl(.03, 1.6, Math.sin(k * PI / 3) * .095, .02 + Math.cos(k * PI / 3) * .095, 1.6, GUN, { rx: HP, seg: 6 }); for (const z of [1.1, 1.6, 2.05]) b.cyl(.142, .05, 0, .02, z, BLK, { rx: HP, seg: 12 }); b.cyl(.15, .16, 0, .02, 2.3, BLK, { rx: HP, seg: 12 }); S2(s => { rod(b, [s * .42, -.08, .8], [s * .12, -.03, 2.24], .045, .045, GUN); rod(b, [s * .42, .36, .8], [s * .1, .1, 2.24], .045, .045, GUN); rod(b, [s * .27, -.11, .8], [s * .27, -.24, 1.0], .04, .04, GUN); });
  });
  const A = .32, d = 2.32; b.meta.muzzle = [0, y + Math.sin(A) * d, c - .05 + Math.cos(A) * d]; b.meta.recoil = .04; b.meta.h = 5.4;
}

/* ---------- M41 TOW ITAS on its ground tripod: tube and round 2.21 m overall, bore line 1.1 m up, sight on the gunner's left ---------- */
const BRN = flat(0x6b3f28, .7, 0), RND = flat(0x5d5c40, .7, .05), QLT = flat(0x7f8878, .7, 0), GRN = flat(0x475a4c, .62, .15), GRND = flat(0x323f36, .65, .15);
export const towRound = (b, x, y, z, a = 0) => b.at(x, y, z, a, () => { b.lathe([[.001, -.7], [.1, -.7], [.125, -.695], [.125, -.63], [.112, -.6], [.092, -.54], [.092, .54], [.1, .58], [.112, .6], [.112, .7], [.001, .7]], 0, 0, 0, RND, { seg: 12, crease: .5 }); b.cyl(.127, .05, 0, 0, -.655, GRND, { rx: HP, seg: 12 }); b.cyl(.094, .07, 0, 0, -.3, BRN, { rx: HP, seg: 12 }); b.cyl(.09, .012, 0, 0, -.7, BLK, { rx: HP, seg: 14 }); });
export function itas(b) {
  /* tripod: three fat legs drawn out to points, braces, open cage core, head with its toothed clamp */
  for (let k = 0; k < 3; k++) b.at(0, 0, 0, k * PI * 2 / 3, () => {
    b.at(0, .565, .16, [.597, 0, 0], () => { b.lathe([[.001, -.05], [.045, -.05], [.056, -.01], [.056, .68], [.05, .73], [.022, .91], [.018, .95]], 0, 0, 0, GRN, { seg: 10, crease: .5 }); b.box(.03, .05, .14, 0, -.06, .36, GRND, { bevel: 0 }); });
    b.lathe([[.001, 0], [.075, 0], [.075, .012], [.03, .03], [.001, .034]], 0, 0, .955, GRND, { axis: 'y', seg: 12 }); for (const s of [-1, 1]) bar(b, [s * .03, .335, .09], [s * .02, .29, .52], .014, GRN, 6);
    b.at(0, 0, 0, PI / 3, () => { for (const s of [-1, 1]) { rod(b, [s * .1, .56, .085], [-s * .07, .35, .06], .02, .014, GRN); rod(b, [s * .115, .57, .08], [s * .08, .335, .055], .024, .024, GRN); } rod(b, [-.085, .345, .058], [.085, .345, .058], .03, .02, GRN); });
  });
  b.cyl(.105, .02, 0, .33, 0, GRN, { seg: 12 }); b.cyl(.15, .04, 0, .575, 0, GRN, { seg: 18 }); b.cyl(.13, .1, 0, .64, 0, GRN, { seg: 18 }); b.cyl(.152, .03, 0, .705, 0, GRND, { seg: 18 }); for (let i = 0; i < 14; i++) b.at(0, .705, 0, i * PI / 7, () => b.box(.034, .045, .02, 0, 0, .15, GRN, { bevel: 0 })); S2(s => b.box(.05, .02, .03, s * .13, .64, .06, GRND, { bevel: 0 }));
  /* fire-control case, finned battery case and their cables */
  b.at(.68, 0, -.02, .15, () => { bx(b, .42, .3, .4, 0, .16, 0, GRN, .025); bx(b, .43, .17, .41, 0, .41, 0, GRN, .03); b.box(.435, .012, .415, 0, .318, 0, GRND, { bevel: 0 }); b.cyl(.13, .02, 0, .5, 0, GRND, { seg: 16 }); b.cyl(.055, .03, .06, .14, .205, GRND, { rx: HP, seg: 10 }); S2(s => { for (const z of [-.12, .12]) b.box(.02, .42, .05, s * .212, .25, z, GRN, { bevel: 0 }); }); });
  b.at(.33, 0, .06, .1, () => { bx(b, .24, .22, .3, 0, .13, 0, GRND, .015); for (let i = 0; i < 9; i++) b.box(.255, .18, .012, 0, .13, -.13 + i * .0325, GRN, { bevel: 0 }); b.cyl(.025, .05, .05, .26, .06, BLK, { seg: 8 }); b.cyl(.025, .05, -.05, .26, .06, BLK, { seg: 8 }); });
  b.tube([[.6, .5, -.06], [.5, .66, -.14], [.3, .7, -.2], [.14, .8, -.14]], .014, BLK, { seg: 5, n: 10 }); b.tube([[.36, .28, .1], [.3, .42, .16], [.18, .6, .15], [.12, .78, .1]], .012, BLK, { seg: 5, n: 8 });

  /* traversing unit: drum, body, drive housings, yoke with the big trunnion cover on the right */
  b.part('turret', [0, .74, 0]); b.cyl(.15, .05, 0, .755, 0, GRN, { seg: 20 }); bx(b, .33, .14, .26, 0, .845, 0, GRN, .03); b.cyl(.07, .15, -.215, .85, .02, GRN, { rz: HP, seg: 14 }); b.cyl(.05, .02, -.3, .85, .02, GRND, { rz: HP, seg: 12 }); b.cyl(.06, .1, .19, .85, 0, GRN, { rz: HP, seg: 12 }); b.box(.09, .07, .03, 0, .85, .14, GRND, { bevel: .006 });
  S2(s => plate(b, [[-.11, .88], [.11, .88], [.085, 1.02], [.095, 1.1], [.06, 1.19], [-.06, 1.19], [-.095, 1.1], [-.085, 1.02]], s * .125, s * .18, GRN, .01));
  b.lathe([[.001, .3], [.05, .3], [.06, .285], [.085, .28], [.098, .265], [.098, .19], [.108, .19], [.108, .17]].map(q => [q[0], -q[1]]), 0, 1.1, 0, GRN, { axis: 'x', seg: 20, crease: .5 }); for (let i = 0; i < 6; i++) { const a = i * PI / 3; b.cyl(.009, .012, -.196, 1.1 + Math.sin(a) * .102, Math.cos(a) * .102, GRND, { rz: HP, seg: 5 }); }
  /* control knobs on their bracket at the back, guard frame on the right */
  b.box(.3, .05, .09, .02, .88, -.17, GRND, { bevel: .01 }); S2(s => { b.cyl(.014, .07, s * .12 + .02, .92, -.2, GRND, { seg: 6 }); b.lathe([[.001, 0], [.034, .004], [.038, .03], [.03, .075], [.001, .08]], s * .12 + .02, .94, -.2, BLK, { axis: 'y', seg: 10 }); }); const F = [[-.2, .82, -.08], [-.24, .82, -.27], [-.24, 1.02, -.27], [-.2, 1.04, -.06]]; for (let i = 0; i < 3; i++) bar(b, F[i], F[i + 1], .009, GRND, 6);

  /* elevating mass: launch tube, round in its container, bridge clamp and sight */
  b.part('barrel', [0, 1.1, 0], 'turret'); b.at(0, 1.1, 0, 0, () => {
    b.lathe([[.098, -.12], [.108, -.12], [.112, .02], [.112, .42], [.106, .54], [.089, .7], [.087, .82], [.096, 1.12], [.107, 1.4], [.11, 1.41], [.11, 1.43], [.1, 1.43], [.09, 1.15], [.001, 1.05]], 0, 0, 0, GRN, { seg: 20, crease: .4 }); b.cyl(.088, .004, 0, 0, 1.12, BLK, { rx: HP, seg: 18 }); 
    b.box(.05, .035, .5, 0, -.115, .24, GRND, { bevel: .006 }); S2(s => { b.box(.012, .045, .15, s * .107, -.035, .32, BLK, { bevel: .004 }); b.box(.02, .03, .1, s * .108, .045, .26, GRND, { bevel: .004 }); });
    b.lathe([[.001, -.78], [.1, -.78], [.125, -.775], [.125, -.7], [.112, -.67], [.092, -.6], [.092, -.1]], 0, 0, 0, RND, { seg: 16, crease: .5 }); b.cyl(.127, .05, 0, 0, -.735, GRND, { rx: HP, seg: 16 }); b.cyl(.094, .08, 0, 0, -.42, BRN, { rx: HP, seg: 16 }); b.cyl(.088, .01, 0, 0, -.782, BLK, { rx: HP, seg: 16 });
    /* bridge clamp and its ball-ended lever */
    chunk(b, [[-.12, .07, -.11], [.12, .07, -.11], [-.12, .07, .1], [.12, .07, .1], [-.085, .15, -.1], [.085, .15, -.1], [-.085, .15, .09], [.085, .15, .09]], GRN, .012); chunk(b, [[-.07, .15, -.08], [.07, .15, -.08], [-.07, .15, .06], [.07, .15, .06], [-.055, .205, -.075], [.055, .205, -.075], [-.055, .205, .05], [.055, .205, .05]], GRN, .008); bar(b, [-.07, .15, -.09], [-.14, .18, -.33], .008, GRND, 6); b.sph(.024, -.14, .18, -.34, BLK, { seg: 8 });
    /* sight: cast body, quilted front hood with two windows, eyepiece, fins, mast-head antennas on a plate */
    b.cyl(.075, .07, .2, 0, 0, GRN, { rz: HP, seg: 14 }); b.at(.39, .2, .06, 0, () => {
      bx(b, .3, .36, .26, 0, 0, -.15, GRN, .02); chunk(b, [[-.17, -.21, -.03], [.17, -.21, -.03], [-.18, .21, -.03], [.18, .21, -.03], [-.18, -.22, .18], [.18, -.22, .18], [-.18, .21, .18], [.18, .21, .18], [-.12, -.2, .29], [.12, -.2, .29], [-.12, .18, .29], [.12, .18, .29], [-.17, -.1, .29], [.17, -.1, .29], [-.17, .1, .29], [.17, .1, .29]], GRN, .008);
      for (const y of [-.13, -.03, .07, .16]) { S2(s => b.box(.004, .006, .21, s * .181, y, .075, QLT, { bevel: 0 })); b.box(Math.abs(y) > .1 ? .25 : .33, .006, .004, 0, y, .292, QLT, { bevel: 0 }); } for (const z of [0, .09, .17]) { S2(s => b.box(.004, .4, .006, s * .181, 0, z, QLT, { bevel: 0 })); b.box(.35, .004, .006, 0, .213, z, QLT, { bevel: 0 }); }
      b.cyl(.108, .014, -.03, .07, .297, BLK, { rx: HP, seg: 20 }); b.cyl(.092, .008, -.03, .07, .304, 'g', { rx: HP, seg: 20 }); b.cyl(.062, .014, .06, -.12, .297, BLK, { rx: HP, seg: 14 }); b.cyl(.05, .008, .06, -.12, .304, 'g', { rx: HP, seg: 14 }); b.cyl(.018, .012, -.09, -.09, .297, [0x2f9a70, 0, 0, .2, 0, .2], { rx: HP, seg: 8 });
      for (let i = 0; i < 7; i++) b.box(.2, .008, .05, .05, .02 + i * .022, -.3, GRND, { bevel: 0 }); b.cyl(.03, .1, -.07, -.05, -.32, GRND, { rx: HP, seg: 10 }); b.lathe([[.028, 0], [.045, -.03], [.045, -.06], [.03, -.06]].map(q => [q[0], q[1] - .36]).reverse(), -.07, -.05, 0, BLK, { seg: 12 }); b.box(.1, .08, .004, .155, .05, -.16, BLK, { bevel: 0, ry: 0 });
      b.box(.2, .03, .56, 0, .24, .0, GRND, { bevel: .006 }); b.cyl(.1, .03, 0, .24, .24, GRND, { seg: 16 }); b.cyl(.118, .1, 0, .3, .2, GRN, { seg: 16 }); b.cyl(.126, .014, 0, .262, .2, GRN, { seg: 16 }); b.cyl(.075, .015, 0, .356, .2, GRN, { seg: 18 }); b.cyl(.075, .07, 0, .285, -.22, GRN, { seg: 18 }); b.cyl(.05, .012, 0, .325, -.22, GRN, { seg: 14 }); S2(s => { b.box(.03, .045, .3, s * .085, .275, -.03, GRND, { bevel: .004 }); for (let i = 0; i < 4; i++) b.cyl(.011, .02, s * .11, .275, -.13 + i * .06, BLK, { rz: HP, seg: 6 }); });
    });
  });
  b.meta.muzzle = [0, 1.1, 1.45]; b.meta.recoil = 0; b.meta.h = 1.7;
}

/* ---------- L118 light gun: 7.01 m in action, 1.78 m wide, 0.90 m tyres, tube at 20 degrees; axle at z = 0, no shield ---------- */
const STL = [0xa9adac, 0, 0, .8, 0, .3], GN = flat(0x4a5538, .6, .12), GND = flat(0x333c29, .65, .15);
/* `tube`: laid level, the barrel running back in its cradle as a part of its own; `s`: ending of the part names, for a second gun */
export function lightgun(b, o = {}) {
  const E = o.tube ? 0 : .35, S = o.s || '', lay = fn => b.at(0, 1.15, -.05, [-E, 0, 0], fn);
  /* firing platform: dished ring the wheels stand on, six ribs, hub */
  b.lathe([[.66, .03], [1.0, .03], [1.02, 0], [1.02, .07], [.98, .055], [.7, .055], [.66, .07]].reverse(), 0, 0, 0, GND, { axis: 'y', seg: 26, crease: .4 }); for (let k = 0; k < 6; k++) b.at(0, 0, 0, k * PI / 3 + PI / 6, () => bx(b, .1, .05, .6, 0, .03, .4, GND, .008)); b.cyl(.16, .1, 0, .05, 0, GND, { seg: 14 });
  b.part('turret' + S, [0, .1, 0]);
  /* saddle, axle, trailing arms, big single tyres */
  bx(b, .5, .34, .62, 0, .62, .02, GN, .03); bx(b, .34, .2, .3, 0, .42, .3, GN, .02); b.cyl(.055, 1.2, 0, .45, 0, GND, { rz: HP, seg: 10 }); S2(s => {
    tire(b, s * .772, .45, 0, .45, .235, s, 'd'); b.lathe([[.001, 0], [.1, 0], [.12, .02], [.2, .03], [.235, .06], [.235, .09]].map(q => [q[0], s * (.09 - q[1]) + s * .772]).sort((u, v) => 0), 0, .45, 0, GN, { axis: 'x', seg: 14, crease: .5 }); for (let i = 0; i < 5; i++) { const a = i * PI * .4; b.cyl(.014, .02, s * .87, .45 + Math.sin(a) * .07, Math.cos(a) * .07, STL, { rz: HP, seg: 5 }); }
    plate(b, [[-.1, .4], [.1, .4], [.3, .58], [.26, .7], [.04, .6], [-.1, .52]], s * .52, s * .6, GN, .012); bar(b, [s * .28, .66, .22], [s * .56, .62, .22], .05, GND, 8); bar(b, [s * .14, .78, .32], [s * .4, .1, .9], .017, GND, 6); bar(b, [s * .14, .78, .32], [s * .74, .12, .68], .017, GND, 6);
    plate(b, [[-.34, .66], [.26, .66], [.2, .96], [.06, 1.24], [-.14, 1.27], [-.26, 1.1]], s * .22, s * .27, GN, .012); b.cyl(.085, .06, s * .29, 1.15, -.05, GND, { rz: HP, seg: 14 });
    /* bowed box trail, one tube each side of the breech, drawn together at the spade */
    b.tube([[s * .22, .6, .06], [s * .42, .57, -.3], [s * .52, .5, -.8], [s * .47, .42, -1.4], [s * .3, .33, -2.0], [s * .1, .26, -2.42]], .08, GN, { seg: 8, n: 12 });
  });
  for (const [z, w, y] of [[-1.5, .84, .4], [-2.05, .5, .32]]) b.cyl(.045, w, 0, y, z, GN, { rz: HP, seg: 8 }); bx(b, .26, .18, .5, 0, .25, -2.52, GN, .02); chunk(b, [[-.36, .3, -2.52], [.36, .3, -2.52], [-.36, .3, -2.48], [.36, .3, -2.48], [-.3, 0, -2.7], [.3, 0, -2.7], [-.3, 0, -2.66], [.3, 0, -2.66]], GND, .008); b.torus(.06, .02, 0, .25, -2.82, GND, { rx: HP, seg: 12 }); bar(b, [.1, .32, -2.6], [.16, .95, -2.72], .022, GND, 6); bar(b, [-.02, .92, -2.72], [.3, .97, -2.72], .018, GND, 6);
  /* layer's side: sight on its bracket, handwheels; range drum on the other */
  bx(b, .1, .28, .1, .34, 1.32, -.1, GN, .012); bx(b, .13, .15, .16, .42, 1.46, -.1, BLK, .015); b.cyl(.035, .17, .42, 1.6, -.1, BLK, { seg: 10 }); b.cyl(.028, .1, .42, 1.67, -.06, BLK, { rx: HP, seg: 8 }); for (const [x, y, z, r] of [[.38, .98, -.3, .12], [-.36, 1.0, -.22, .1]]) { b.torus(r, .012, x, y, z, BLK, { ry: HP, seg: 16 }); b.box(.014, r * 2, .02, x, y, z, BLK, { bevel: 0 }); bar(b, [x * .7, y, z], [x, y, z], .016, STL, 6); b.cyl(.014, .08, x + Math.sign(x) * .05, y + r, z, BLK, { rz: HP, seg: 6 }); }

  b.part('barrel' + S, [0, 1.15, -.05], 'turret' + S); if (o.tube) b.part('tube' + S, [0, 1.15, -.05], 'barrel' + S);
  lay(() => {
    /* breech ring and sliding block, tube, double-baffle brake with open sides */
    bx(b, .29, .3, .3, 0, -.01, -.22, GN, .02); bx(b, .18, .33, .12, 0, -.01, -.27, STL, .012); b.box(.03, .16, .03, -.17, .1, -.3, BLK, { bevel: 0 });
    b.lathe([[.115, -.08], [.115, .3], [.1, .34], [.1, 1.45], [.09, 1.5], [.074, 3.36], [.088, 3.38], [.088, 3.44], [.1, 3.46], [.135, 3.6], [.14, 3.62], [.14, 3.68], [.06, 3.68]], 0, 0, 0, GN, { seg: 20, crease: .4 });
    for (const [z, l] of [[3.875, .06], [4.13, .09]]) b.lathe([[.058, 0], [.14, 0], [.145, l * .3], [.145, l * .7], [.14, l], [.058, l]], 0, 0, z, GN, { seg: 20, crease: .4 }); for (const e of [-1, 1]) for (const a of [-.62, 0, .62]) b.at(0, 0, 3.92, [0, 0, a], () => b.box(.096, .026, .5, 0, e * .127, 0, GN, { bevel: 0 })); b.cyl(.056, .01, 0, 0, 3.7, BLK, { rx: HP, seg: 12 });
  }); b.part('barrel' + S); lay(() => {
    /* cradle trough, side rails, front yoke */
    bx(b, .3, .15, 1.62, 0, -.185, .58, GN, .02); S2(s => { bx(b, .05, .16, 1.0, s * .165, -.05, .42, GN, .012); b.box(.03, .05, .3, s * .14, -.11, 1.24, GND, { bevel: 0 }); }); bx(b, .32, .2, .07, 0, -.14, 1.38, GN, .015); b.cyl(.05, .1, 0, -.19, 1.45, GND, { rx: HP, seg: 10 }); b.torus(.112, .022, 0, 0, 1.3, GND, { seg: 18 });
    /* recuperator lying across the top of the cradle, balancing springs in ribbed sleeves with bright rods */
    b.lathe([[.001, -.5], [.03, -.5], [.034, -.44], [.075, -.4], [.1, -.35], [.1, .35], [.075, .4], [.034, .44], [.03, .5], [.001, .5]], 0, .235, .74, GN, { axis: 'x', seg: 18, crease: .4 }); S2(s => { b.torus(.103, .012, s * .27, .235, .74, GND, { ry: HP, seg: 16 }); bx(b, .06, .2, .16, s * .27, .06, .74, GN, .01);
      for (let i = 0; i < 9; i++) b.lathe([[.066, -.03], [.092, -.012], [.092, .012], [.066, .03]], s * .31, .05, -.04 + i * .06, BLK, { seg: 12, crease: .9 }); b.cyl(.07, .05, s * .31, .05, -.1, GN, { rx: HP, seg: 12 }); b.cyl(.075, .05, s * .31, .05, .5, GN, { rx: HP, seg: 12 }); b.cyl(.026, .56, s * .31, .05, .8, STL, { rx: HP, seg: 8 }); bx(b, .2, .06, .06, s * .24, .05, 1.08, GN, .01); });
  });
  b.meta.muzzle = [0, 1.15 + 4.25 * Math.sin(E), -.05 + 4.25 * Math.cos(E)]; b.meta.recoil = .5; b.meta.h = 2.6; if (o.tube) b.meta.elev = .72;
}

/* ---------- Storm Shadow on its container base: 5.1 m long, body 0.63 x 0.48 m, wings folded back along the top ---------- */
const SSG = flat(0x687078, .5, .15), SSD = flat(0x545b62, .55, .15), ALU = [0xc3c6c6, 0, 0, .55, 0, .4], OLV = flat(0x4d5140, .7, .1), STC = flat(0xd8b53a, .6, 0);
export function stormshadow(b) {
  /* olive base with its stencils, aluminium cradle, two saddles */
  bx(b, 1.0, .2, 4.7, 0, .14, 0, OLV, .02); bx(b, 1.1, .04, 4.8, 0, .03, 0, OLV, .008); S2(s => { for (const z of [-1.7, -.6, .6, 1.5]) b.box(.012, .09, .22, s * .503, .15, z, STC, { bevel: 0 }); for (const z of [-2.0, -1.2, 0, 1.0, 2.0]) b.box(.03, .16, .05, s * .505, .14, z, 'd', { bevel: 0 }); bx(b, .07, .14, 4.0, s * .27, .32, 0, ALU, .01); }); for (const x of [-.33, -.11, .11, .33]) b.cyl(.05, .02, x, .15, 2.36, BLK, { rx: HP, seg: 8 }); for (const z of [-1.9, -.9, 0, .9, 1.9]) bx(b, .5, .08, .1, 0, .32, z, ALU, .008);
  for (const z of [-.95, .75]) { bx(b, .66, .07, .16, 0, .42, z, ALU, .01); S2(s => chunk(b, [[s * .2, .44, z - .07], [s * .34, .44, z - .07], [s * .2, .44, z + .07], [s * .34, .44, z + .07], [s * .29, .74, z - .05], [s * .35, .74, z - .05], [s * .29, .74, z + .05], [s * .35, .74, z + .05]], flat(0x9a8a62, .6, .2), .006)); }
  b.at(0, .74, .02, 0, () => {
    const sec = (z, w, h, y) => ({ at: z, pts: [[-.39, .5], [.39, .5], [.5, .16], [.42, -.22], [.28, -.5], [-.28, -.5], [-.42, -.22], [-.5, .16]].map(q => [q[0] * w, y + q[1] * h]) });
    b.loft([sec(-2.55, .26, .24, .05), sec(-2.15, .46, .38, .04), sec(-1.6, .62, .48, 0), sec(1.25, .63, .48, 0), sec(1.7, .54, .42, -.01), sec(2.2, .28, .24, -.03), sec(2.5, .06, .05, -.05)], 0, 0, 0, SSG, { crease: .3 }); b.loft([sec(1.24, .645, .495, 0), sec(1.21, .645, .495, 0)], 0, 0, 0, STC, { crease: .3 }); b.sph(.03, 0, -.05, 2.5, BLK, { seg: 8 }); b.cyl(.1, .03, 0, .05, -2.55, BLK, { rx: HP, seg: 12 });
    S2(s => { plate(b, [[-1.95, .245], [-.35, .245], [-.35, .28], [-1.95, .28]], s * .02, s * .25, SSD, .006); b.box(.012, .03, 1.2, s * .315, .09, -.1, SSD, { bevel: 0 });
      b.at(s * .24, .2, -1.95, [0, 0, -s * .2], () => plate(b, [[-.24, 0], [.24, 0], [.02, .33], [-.2, .33]], -.012, .012, SSD, .004)); b.at(s * .24, 0, -1.95, [0, 0, -s * 1.75], () => plate(b, [[-.24, 0], [.24, 0], [0, .38], [-.2, .38]], -.012, .012, SSD, .004)); });
    b.cyl(.09, .012, 0, .285, -.45, 'd', { seg: 10 }); b.box(.2, .02, .34, 0, .25, .35, SSD, { bevel: 0 }); b.box(.012, .06, .05, .325, .06, .1, [0xc0392b, 0, 0, 0, 0, .6], { bevel: 0 });
  });
}

/* ---------- PTDS aerostat (2,100 cubic metres, 35 m) riding at the mast of its mobile mooring platform; nose at +z ---------- */
const ENV = [0xf1f1ee, 0, 0, 0, 0, .5], ENV2 = flat(0xd9d9d4, .6, 0), TAN = flat(0xa89266, .75, .05), TAND = flat(0x7d6c4b, .8, .05), LINE = flat(0x5a5a56, .8, 0), RIB = flat(0xa9aba9, .8, 0);
export function aerostat(b) {
  const M = 15.5, H = 10.4, A = .065;
  /* envelope: fat forward, long fine tail, three ribbed fins as an upside-down Y */
  b.at(0, H, M - .9, [-A, 0, 0], () => {
    b.lathe([[.001, 0], [1.5, -.5], [2.7, -1.5], [3.9, -3.0], [4.9, -5.0], [5.6, -7.7], [5.8, -10.2], [5.6, -13.5], [5.0, -17.2], [4.05, -21.2], [2.9, -25.2], [2.0, -28.2], [1.2, -30.6], [.6, -31.4], [.001, -31.6]].reverse(), 0, 0, 0, ENV, { seg: 32, crease: 1.2 });
    for (const [z, r] of [[-5.0, 4.93], [-10.2, 5.83], [-17.2, 5.05], [-21.2, 4.08]]) b.torus(r, .03, 0, 0, z, ENV2, { seg: 32 });
    for (let k = 0; k < 3; k++) b.at(0, 0, 0, [0, 0, k * PI * 2 / 3], () => { const n = 20, st = (r, z0, z1, t) => { const L = [], R = []; for (let i = 0; i <= n; i++) { const u = i / n, z = z0 + (z1 - z0) * u, w = t * (i === 0 || i === n ? .25 : i % 2 ? 1 : .5); L.push([w / 2, z]); R.push([-w / 2, z]); } return { at: r, pts: L.concat(R.reverse()) }; };
      b.loft([st(1.2, -31.3, -22.4, 1.3), st(4.0, -31.2, -25.6, 1.05), st(6.5, -31.0, -28.0, .75), st(6.75, -30.7, -28.5, .35)], 0, 0, 0, ENV, { axis: 'y', crease: .25 });
      /* shadow line down each valley between the ribs */
      for (let i = 2; i < n; i += 2) for (const s of [-1, 1]) { const u = i / n, q = (z0, z1) => z0 + (z1 - z0) * u; rod(b, [s * .27, 3.9, q(-31.2, -25.5)], [s * .195, 6.5, q(-31.0, -28.0)], .1, .06, RIB); rod(b, [s * .335, 1.6, q(-31.3, -22.9)], [s * .27, 3.95, q(-31.2, -25.5)], .1, .06, RIB); } });
    b.lathe([[5.06, -17.2], [4.09, -21.2]].reverse(), 0, 0, 0, 't', { seg: 32 });
    /* load patches, lines gathering under the belly, valve boxes */
    for (const s of [-1, 1]) for (const z of [-7, -11, -15]) { const r = z === -15 ? 5.35 : 5.6, a = .25, p = [s * Math.cos(a) * r, -Math.sin(a) * r, z]; bar(b, p, [s * 1.2, -6.4, -10.5], .035, LINE, 4); b.cyl(.28, .06, p[0], p[1], p[2], ENV2, { rz: HP, seg: 8 }); } S2(s => bx(b, .3, .6, .4, s * 5.72, .4, -8.2, ENV2, .04));
  });
  /* nose cone frame on its swivel, counterweight ahead of the mast */
  for (let i = 0; i < 14; i++) { const a = i * PI / 7, c = Math.cos(a) * 2.95, s = Math.sin(a) * 2.95; bar(b, [Math.cos(a) * .3, H + Math.sin(a) * .3, M - .1], [c, H + s, M - 2.55], .07, TAN, 5); } b.torus(2.97, .1, 0, H, M - 2.6, TAN, { seg: 26 }); b.torus(1.6, .06, 0, H, M - 1.35, TAN, { seg: 20 }); b.cyl(.42, .6, 0, H, M, TAN, { rx: HP, seg: 12 }); bx(b, .7, .7, .9, 0, H, M + .5, TAND, .05); chunk(b, [[-.2, H - .1, M + .9], [.2, H - .1, M + .9], [-.2, H + .15, M + .9], [.2, H + .15, M + .9], [-.7, H - .5, M + 2.2], [.7, H - .5, M + 2.2], [-.7, H - .1, M + 2.2], [.7, H - .1, M + 2.2]], TAN, .03);
  /* lattice mast */
  for (const x of [-.42, .42]) for (const z of [-.42, .42]) rod(b, [x, 3.1, M + z], [x, H - .3, M + z], .14, .14, TAN); for (let i = 0; i < 7; i++) { const y = 3.4 + i * .95; for (let k = 0; k < 4; k++) b.at(0, y, M, k * HP, () => { rod(b, [-.42, 0, .42], [.42, .95, .42], .07, .07, TAN); rod(b, [-.42, 0, .42], [.42, 0, .42], .07, .07, TAN); }); }
  /* platform: closed girder with the winch, open front and tail decks, rails, ladder */
  bx(b, 3.0, 2.0, 7.4, 0, 2.05, 7.7, TAN, .06); for (const s of [-1, 1]) for (const z of [4.4, 6.6, 8.8, 11.0]) b.box(.05, 1.9, .16, s * 1.52, 2.05, z, TAND, { bevel: 0 }); bx(b, 3.4, .16, 13.2, 0, 3.12, 10.2, TAND, .02); bx(b, 3.0, .5, 5.0, 0, 2.75, 13.9, TAN, .04); S2(s => { for (const z of [12.2, 14.2, 16.2]) rod(b, [s * 1.3, 2.6, z], [s * 1.3, 1.2, z - .9], .18, .18, TAN); }); bx(b, 3.2, .16, 7.2, 0, 2.2, .3, TAND, .02); bx(b, 2.6, .5, 6.8, 0, 1.9, .3, TAN, .04);
  const rail = (x0, z0, x1, z1, y, n) => { for (const h of [.55, 1.05]) rod(b, [x0, y + h, z0], [x1, y + h, z1], .07, .07, TAN); for (let i = 0; i <= n; i++) b.box(.07, 1.05, .07, x0 + (x1 - x0) * i / n, y + .52, z0 + (z1 - z0) * i / n, TAN, { bevel: 0 }); }; S2(s => { rail(s * 1.65, 3.7, s * 1.65, 16.7, 3.2, 7); rail(s * 1.55, -3.2, s * 1.55, 3.6, 2.28, 4); }); rail(-1.65, 16.7, 1.65, 16.7, 3.2, 2); rail(-1.55, -3.2, 1.55, -3.2, 2.28, 2);
  S2(s => rod(b, [2.0 + s * .22, 0, 15.2], [1.74 + s * .22, 4.1, 15.2], .07, .07, TAND)); for (let i = 0; i < 8; i++) b.box(.44, .05, .06, 1.98 - i * .03, .35 + i * .46, 15.2, TAND, { bevel: 0 });
  b.cyl(.85, 1.7, 0, 3.95, 7.4, LINE, { rz: HP, seg: 16 }); S2(s => b.cyl(1.05, .12, s * .92, 3.95, 7.4, TAN, { rz: HP, seg: 18 })); bx(b, 1.8, 1.3, 1.3, 0, 3.85, 9.6, TAND, .05);
  /* two-axle dolly under the front, jacks, sensor under its white cover at the tail, sensor frame below the belly */
  bx(b, 2.0, .4, 4.0, 0, 1.0, 13.6, TAND, .04); S2(s => { for (const z of [12.7, 14.4]) for (const q of [0, 1]) { b.cyl(.5, .34, s * (1.2 - q * .4), .5, z, BLK, { rz: HP, seg: 14 }); if (!q) b.cyl(.24, .04, s * 1.38, .5, z, TAND, { rz: HP, seg: 10 }); } }); S2(s => { for (const z of [10.6, 4.6, -1.6]) { bar(b, [s * 1.35, .15, z], [s * 1.35, 1.8, z], .14, TAND, 8); bx(b, .8, .14, .8, s * 1.35, .07, z, TAND, .02); } });
  b.lathe([[.001, 0], [.7, .1], [1.05, .7], [1.1, 1.5], [.85, 2.2], [.001, 2.45]], 0, 2.3, -3.9, ENV2, { axis: 'y', seg: 12, crease: .5 }); bx(b, 1.8, .35, 2.4, 0, 5.05, 3.4, TAND, .04); b.sph(.5, 0, 4.7, 4.1, BLK, { seg: 12 }); bx(b, .9, .7, .9, 0, 4.7, 2.7, ENV2, .05);
  b.meta.h = 18;
}
