/* Aircraft and weapons the commander powers bring in. Modelled in real metres,
   nose along +Z, y = 0 on the centreline so they roll about themselves, then
   brought to game scale by the factor in front of each. */
import * as THREE from 'three';
import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';
import { foil, fin, fus, slab, spl, naca, mix, glow } from './air.js';
import { charge } from './ops_seal.js';

const TAU = PI * 2, NZ = [0x3e4246, 0, 0, .85, 0, .4], HOT = glow(0xff8a30), LIP = [0xb4babf, 0, 0, .8, 0, .3], RED = [0xff2a18, 0, 0, 0, .8, .4], GRN = [0x20e050, 0, 0, 0, .8, .4], WHT = [0xfff2c0, 0, 0, 0, 1, .3];
const paint = (hex, metal = .15, rough = .55) => [hex, 0, 0, metal, 0, rough];
/* lathe whose outline may be given nose first: turned so its skin faces out (raw: as given, for ducts) */
const lat = (b, q, x, y, z, col, o = {}) => b.lathe(!o.raw && q[0][1] > q[q.length - 1][1] ? q.slice().reverse() : q, x, y, z, col, o);
/* fuselage row [z, w, yb, yt, e] at any z, from rows listed nose to tail */
const rowAt = (rows, z) => { let i = 0; while (i < rows.length - 2 && rows[i + 1][0] > z) i++; const a = rows[i], c = rows[i + 1], t = Math.min(1, Math.max(0, (z - a[0]) / (c[0] - a[0]))); return a.map((v, k) => v + (c[k] - v) * t); };
const smooth = rows => { let r = SM.get(rows); if (!r) SM.set(rows, r = spl(rows)); return r; }, SM = new WeakMap();
/* panel lying on the skin of such a fuselage from z0 back to z1, between section angles a0..a1 (0 = right, HP = top) */
const skin = (b, line, z0, z1, a0, a1, col, d = .035) => {
  const rows = smooth(line);
  const m = Math.max(2, Math.ceil(Math.abs(a1 - a0) / .2)), zs = [z0, ...rows.map(q => q[0]).filter(z => z < z0 - .02 && z > z1 + .02), z1];
  b.loft(zs.map(z => { const [, w, yb, yt, e = 2.4] = rowAt(rows, z), pts = []; for (let i = 0; i <= m; i++) { const a = a0 + (a1 - a0) * i / m, c = Math.cos(a), s = Math.sin(a); pts.push([Math.sign(c) * Math.abs(c) ** (2 / e) * (w / 2 + d), (yt + yb) / 2 + Math.sign(s) * Math.abs(s) ** (2 / e) * ((yt - yb) / 2 + d)]); } return { at: z, pts }; }), 0, 0, 0, col, { crease: 1.1 });
};
const skin2 = (b, rows, z0, z1, a0, a1, col, d) => { skin(b, rows, z0, z1, a0, a1, col, d); skin(b, rows, z0, z1, PI - a1, PI - a0, col, d); };
const seam = (b, rows, z, a0, a1, col, w = .05) => skin(b, rows, z + w, z - w, a0, a1, col, .02);
/* painted panel on a wing or fin: span a..c of root to tip, chord range r */
const patch = (f, b, R, T, a, c, r, col) => f(b, [a, c].map(u => { const q = mix(R, T, u); q.t += .012; return q; }), col, { r });
const body = (b, rows, col, n = 20, cx = 0) => b.loft(spl(rows).map(q => fus(...q, cx, n)), 0, 0, 0, col, { crease: 1.1 });

/* turbofan nacelle nose at z, length L, radius r: polished lip, dark fan and spinner, hot core with a plug */
export function fan(b, x, y, z, r, L, col, core = .55) {
  lat(b, [[r * .84, 0], [r * .9, .06 * L], [r, -.05 * L], [r * 1.04, -.3 * L], [r * .96, -.62 * L], [r * .8, -.8 * L]], x, y, z, col, { seg: 16, crease: .9 });
  lat(b, [[r * .955, .03 * L], [r * .915, .068 * L], [r * .825, .02 * L], [r * .79, -.06 * L]], x, y, z, LIP, { seg: 16, crease: 1, raw: 1 });
  lat(b, [[r * .82, 0], [r * .8, -.22 * L]], x, y, z, 'k', { seg: 16, raw: 1 }); b.cyl(r * .8, .04, x, y, z - .2 * L, [0x25292d, 0, 0, .6, 0, .4], { rx: HP, seg: 16 }); lat(b, [[.001, 0], [r * .16, -.05 * L], [r * .24, -.18 * L]], x, y, z - .02 * L, 'm', { seg: 8, crease: 1.2 });
  if (core) { lat(b, [[r * Math.min(.8, core * 1.15), -.74 * L], [r * core, -.96 * L], [r * core * .86, -L]], x, y, z, NZ, { seg: 14 }); b.cyl(r * core * .84, .03, x, y, z - .97 * L, 'k', { rx: HP, seg: 12 }); b.cyl(r * .8, .02, x, y, z - .79 * L, 'k', { rx: HP, seg: 14 }); lat(b, [[r * core * .5, -.94 * L], [.001, -1.16 * L]], x, y, z, NZ, { seg: 10, crease: 1.2 }); }
}
/* bomb bay: black hold behind two doors hinged on its sides ('doorL', 'doorR' swing open in the game) */
function bay(b, z0, z1, w, y, col, n = '') {
  const L = z0 - z1, zc = (z0 + z1) / 2;
  b.part('body'); b.box(w, .06, L, 0, y - .01, zc, 'k'); b.sym(s => b.box(.05, .05, L, s * w * .24, y - .05, zc, 'm'));
  for (const [nm, s] of [['doorL', 1], ['doorR', -1]]) { b.part(nm + n, [s * w / 2, y, zc]); slab(b, w / 2 - .02, .08, L, s * w / 4, y - .09, zc, col, { r: .03 }); for (let i = -1; i < 2; i++) b.box(w * .3, .05, .12, s * w / 4, y - .03, zc + i * L * .32, 'm'); }
  b.part('body');
}
/* cargo ramp hinged at z0, reaching back to z1 ('ramp' drops open in the game), dark hold behind it */
function ramp(b, rows, z0, z1, col) {
  const [, , y0] = rowAt(smooth(rows), z0), n = (z0 - z1) / 3;
  skin(b, rows, z0, z1, -HP - .8, -HP + .8, 'k', .03); b.part('ramp', [0, y0, z0]); skin(b, rows, z0, z1, -HP - .78, -HP + .78, col, .07);
  for (let i = 0; i < 3; i++) skin(b, rows, z0 - i * n - .1, z0 - i * n - .25, -HP - .7, -HP + .7, 'd', .1); b.part('body');
}
/* propeller disc about Z: n scimitar blades; h = -1 for one that turns the other way ('revprop' in the game) */
function prop(b, name, x, y, z, R, n, c, col, sp, h = 1) {
  b.part(name, [x, y, z]);
  for (let i = 0; i < n; i++) b.loft([[.14, .5, .3, 1.0], [.4, 1, .14, .75], [.75, .95, .1, .45], [1, .4, .1, .3]].map(([r, k, t, tw]) => ({ at: r * R, pts: (q => (h < 0 ? q.map(([u, v]) => [-u, v]) : q))(naca(k * c * .4 - Math.max(0, r - .6) * c * .5, k * c, t, 0, -1, tw, 0, 1, 4)) })), x, y, z, col, { axis: 'y', rz: i * TAU / n, crease: 1.1 });
  lat(b, [[R * .17, -.2], [R * .17, .15], [R * .12, .45], [.001, .75]], x, y, z, sp, { seg: 12, crease: 1.1 });
  b.part('body');
}

/* belly flat, back ridged, nose along +Z at z0; cool while it still sits on its booster */
function wedge(b, z0 = 0, cool = 0) {
  const G = paint(0x8e9499, .12, .6), D = paint(0x4a4e52, .2, .6), L = paint(0x6f757a, .15, .6), P = [[2.9, .03, .05], [2.3, .16, .16], [1.2, .42, .36], [-.2, .74, .56], [-1.5, 1.0, .68], [-2.2, 1.1, .66]];
  const row = (w, h) => [[-w, 0], [w, 0], [w * .98, h * .12], [w * .42, h * .82], [w * .14, h], [-w * .14, h], [-w * .42, h * .82], [-w * .98, h * .12]];
  b.loft(P.map(([z, w, h]) => ({ at: z + z0, pts: row(w, h) })), 0, 0, 0, G, { crease: .35 });
  b.loft(P.map(([z, w]) => ({ at: z + z0, pts: [[-w * 1.03, -.05], [w * 1.03, -.05], [w * 1.03, .04], [-w * 1.03, .04]] })), 0, 0, 0, D, { crease: .4 });
  b.sym(s => fin(b, [{ y: .4, x: s * .62, z: z0 - 1.25, c: 1.0, t: .09 }, { y: 1.15, x: s * .92, z: z0 - 1.85, c: .45, t: .07 }], L)); b.box(1.5, .4, .05, 0, .3, z0 - 2.21, 'k'); b.box(.5, .02, .9, 0, .66, z0 - 1.2, D, { bevel: 0 });
  if (!cool) for (const [z, w, h, c, g] of [[2.86, .05, .07, 0xffe2b0, 1], [2.68, .1, .1, 0xffa050, .8], [2.46, .15, .14, 0xc8501e, .55]]) b.box(w * 2, h, .22, 0, h * .45, z0 + z, [c, 0, 0, 0, g, .4], { bevel: .02 });
}

export const POWERS = {
  /* B-52H: long slab-sided body, huge swept wing bowed up at the tips, eight engines in pairs, tall fin */
  b52: [.5, b => {
    const G = paint(0x596065), G2 = paint(0x474d52), G3 = paint(0x3a3f43), TK = paint(0x5a6166);
    const fs = [[24.3, .5, -1.05, -.35, 2], [23.7, 1.5, -1.45, .15, 2.2], [22.6, 2.3, -1.68, .8, 2.4], [21.3, 2.75, -1.8, 1.5, 2.7], [19.8, 2.95, -1.85, 1.95, 3], [17.6, 3.0, -1.85, 2.0, 3.6], [-6, 3.0, -1.85, 2.0, 3.6], [-12, 2.7, -1.4, 2.0, 3], [-18, 2.0, -.6, 1.95, 2.6], [-22.4, 1.3, .2, 1.8, 2.3], [-23.6, .95, .5, 1.6, 2.2]];
    body(b, fs, G);
    /* cockpit panes, chin sensor blisters, dark radome and belly, spine walkway */
    skin(b, fs, 22.75, 21.25, .62, PI - .62, 'g'); for (const a of [HP, HP - .42, HP + .42, HP - .8, HP + .8]) skin(b, fs, 22.85, 21.2, a - .035, a + .035, G, .07); skin2(b, fs, 21.0, 20.2, .55, .95, 'g');
    skin(b, fs, 24.2, 23.1, -PI, PI - .001, G3, .02); b.sym(s => { b.sph(.62, s * .62, -1.62, 21.9, G3, { seg: 12, sz: 1.5 }); b.cyl(.3, .05, s * .62, -1.62, 22.86, 'g', { rx: HP, seg: 12 }); lat(b, [[.001, .9], [.22, .5], [.3, -.6], [.18, -1.4], [.001, -1.8]], s * 1.45, .1, 20.4, G2, { seg: 8, crease: 1.2 }); });
    skin(b, fs, 19.4, -13, HP - .16, HP + .16, G2, .03); for (const z of [19.5, 13, 4, -4, -11, -17]) seam(b, fs, z, 0, PI, G2);
    skin2(b, fs, 16.5, 14.6, -.1, .5, G2, .03); b.box(.9, .4, 1.6, 0, 2.05, 16.2, G2); b.sph(.7, 0, 2.05, 1.5, G3, { sy: .5, seg: 10 }); b.box(.08, .7, 1.0, 0, 2.3, 18.2, G3);
    /* tail: rounded cone with the old gun mount faired over */
    lat(b, [[.001, -.9], [.36, -.75], [.52, -.2], [.52, .5]], 0, 1.05, -23.5, G3, { seg: 12, crease: 1.2 });
    const W = x => { const a = Math.abs(x), u = (a - 1.2) / 27; return { x, y: 1.35 + 1.5 * u * u, z: 12.9 - .765 * (a - 1.2), c: 9.7 - 6.4 * u, t: .135 - .05 * u }; };
    b.sym(s => {
      const A = W(s * 1.2), M = W(s * 11), T = W(s * 28.2), cut = (u, r, col) => foil(b, u.map(x => W(s * x)), col, { r });
      cut([1.2, 6, 11, 19.6, 27.0], [.1, .72], G); cut([1.2, 6, 11, 19.6, 27.0], [0, .1], G2);
      /* flaps, gaps, ailerons; team-colour tips */
      cut([1.2, 4.8], [.725, 1], G); cut([5.0, 10.0], [.735, 1], G2); cut([10.2, 12.4], [.72, 1], G); cut([12.6, 18.6], [.735, 1], G2); cut([18.8, 27.0], [.72, 1], G); foil(b, [W(s * 27.0), T], 't');
      patch(foil, b, A, M, .16, .5, [.42, .6], G2); patch(foil, b, M, T, .08, .42, [.4, .62], G2); patch(foil, b, A, T, .12, .9, [.3, .315], G3); patch(foil, b, M, T, .5, .8, [.12, .6], TK);
      lat(b, [[.001, .7], [.14, .3], [.14, -1.6], [.001, -2.0]], T.x, T.y, T.z - 1.0, G2, { seg: 8, crease: 1 }); b.box(.12, .12, .3, T.x, T.y, T.z + .05, s > 0 ? RED : GRN);
      /* engine pairs on raked pylons */
      for (const x of [10.6, 18.6]) {
        const w = W(s * x), y = w.y - 1.75, z = w.z + 4.7;
        for (const d of [-.82, .82]) fan(b, s * x + d, y, z, .78, 4.9, G2, .62);
        b.loft([{ at: z - .9, pts: S.rr(1.5, .9, .3, y + .1, s * x) }, { at: z - 3.4, pts: S.rr(1.3, .8, .3, y + .15, s * x) }], 0, 0, 0, G2, { crease: 1 });
        b.ext([[z - .9, y + .55], [z - 1.9, y + .95], [w.z - .3, w.y + .06], [w.z - 3.0, w.y - .2], [z - 4.4, y + .4]], .34, s * x, 0, 0, G, { bevel: .06 });
      }
      /* outboard fuel tank; weapon beam under the root with its bombs showing ahead of the wing */
      const q = W(s * 23.4); lat(b, [[.001, 2.9], [.34, 2.0], [.5, .8], [.5, -1.6], [.3, -2.7], [.001, -3.3]], q.x, q.y - 1.05, q.z - .2, G, { seg: 12, crease: 1.1 }); b.box(.12, .9, 1.7, q.x, q.y - .5, q.z - .9, G2);
      const p = W(s * 6.2); b.box(.42, .55, 7.6, p.x, p.y - .95, p.z - 1.2, G2); for (let i = 0; i < 3; i++) for (const d of [-.5, .5]) lat(b, [[.001, 1.5], [.2, 1.0], [.26, .4], [.26, -.6], [.12, -1.4], [.3, -1.42], [.3, -1.8], [.001, -1.8]], p.x + d, p.y - 1.35, p.z + 1.9 - i * 3.0, 0x4f5540, { seg: 8, crease: .8 });
      /* tailplane */
      const R = { x: s * .7, y: 1.05, z: -15.8, c: 6.8, t: .1 }, E = { x: s * 7.93, y: 1.25, z: -21.2, c: 2.5, t: .09 }; foil(b, [R, E], G, { r: [0, .7] }); foil(b, [R, E], G2, { r: [.705, 1] });
    });
    const R = { y: 1.7, x: 0, z: -14.2, c: 8.8, t: .1 }, T = { y: 8.9, x: 0, z: -20.2, c: 4.2, t: .09 }, K = mix(R, T, .93); fin(b, [R, K], G, { r: [0, .74] }); fin(b, [R, K], G2, { r: [.745, 1] }); fin(b, [K, T], G2); patch(fin, b, R, T, .66, .86, [.03, .73], 't');
    b.box(.34, .3, .9, 0, 8.9, -22.6, G3); b.box(.12, .12, .3, 0, 9.12, -22.2, RED);
    bay(b, 10.4, 1.6, 2.3, -1.86, G2);
  }],

  /* B-21: pale flying wing, outline solved from a photo taken below it: every edge runs parallel to one leading edge or the other,
     so the outer wing keeps its chord to a slanted tip; one deep notch each side of a pointed tail,
     narrow cockpit hump with four dark panes, thin buried intakes, black strips behind the engines */
  b21: [.54, b => {
    const G = paint(0xb0b5b7, .05, .6), G2 = paint(0x8f959a, .05, .6), G3 = paint(0x3a3d40, .1, .7);
    const LE = x => 9.3 - .7 * x, TE = x => (x < 8.5 ? -7.8 + .69 * x : x < 18.3 ? -1.94 - .69 * (x - 8.5) : -8.7 + .742 * (x - 18.3)), sec = x => { const a = Math.abs(x), th = Math.min(1, (22 - a) / 3.7) * (1.0 + .9 * Math.exp(-((a / 4.4) ** 2)) - .033 * a) * (1 - .5 * Math.exp(-((a / 1.1) ** 2))), z = LE(a), c = z - TE(a); return { x, y: .012 * a, z, c, t: Math.min(.3, th / c) }; };
    const xs = [0, .8, 1.7, 2.6, 3.6, 4.7, 6, 7.2, 8.5, 10, 12.5, 15.5, 18.3, 18.8], span = (u, v) => [...new Set([u, ...xs.filter(x => x > u && x < v), v])];
    b.sym(s => {
      const P = (u, v, r, col) => foil(b, span(u, v).map(x => sec(s * x)), col, { r }), Q = (u, v, r, col) => foil(b, span(u, v).map(x => { const q = sec(s * x); q.t += .012; return q; }), col, { r });
      P(0, 18.8, [.05, .97], G); P(0, 18.8, [0, .052], G2); P(0, 1.4, [.968, 1], G2); P(1.4, 4.5, [.968, 1], G3); P(4.5, 18.8, [.968, 1], G2); Q(1.4, 4.5, [.9, .972], G3);
      /* slanted tips in the team colour, control surfaces: one each side of the tail, two on each outer wing */
      foil(b, [18.8, 20, 21, 21.84].map(x => sec(s * x)), 't');
      for (const [u, v] of [[5.0, 8.2], [11.7, 14.8], [14.9, 17.8]]) Q(u, v, [.775, .79], G2);
      for (const u of [5.0, 8.1, 11.7, 14.8, 17.7]) Q(u, u + .1, [.78, .965], G2);
      /* engine hump running back to a flat exhaust, a dark slit of an intake at its front */
      b.loft(spl([[3.4, 2.2, .3, 1.0], [2.2, 3.0, .1, 1.3], [0, 3.5, 0, 1.36], [-2.2, 3.2, 0, .98], [-4.6, 2.3, 0, .46]]).map(([z, w, yb, yt]) => fus(z, w, yb, yt, 2.1, s * 2.7, 18)), 0, 0, 0, G, { crease: 1.1 });
      b.loft([fus(3.46, 2.0, .72, .97, 2, s * 2.95, 14), fus(3.0, 2.15, .7, 1.08, 2, s * 2.95, 14)], 0, 0, 0, 'k', { crease: .8 });
      b.box(.1, .1, .3, s * 20.3, .26, LE(20.3) - .1, s > 0 ? RED : GRN);
    });
    /* deep flat belly under the beak */
    body(b, [[8.3, .5, -.3, .1, 2], [6.8, 2.6, -.95, .1, 2.1], [4.8, 5.0, -1.32, .1, 2.2], [.5, 7.0, -1.36, .1, 2.2], [-3.0, 5.6, -.95, .1, 2.2], [-6.0, 2.2, -.35, .1, 2]], G, 24);
    /* centre body and its beak, four panes in a row round the hump */
    const fs = [[9.2, .3, -.03, .07, 2], [8.4, 1.3, -.35, .32, 2], [7.4, 2.05, -.75, .95, 2], [6.4, 2.6, -1.05, 1.6, 2.1], [5.0, 3.05, -1.3, 2.0, 2.2], [3.2, 3.3, -1.4, 2.1, 2.2], [.5, 3.3, -1.4, 1.85, 2.2], [-2.6, 2.6, -1.1, 1.25, 2.2], [-5.4, 1.5, -.55, .6, 2], [-7.6, .3, -.02, .12, 2]];
    body(b, fs, G, 24); skin2(b, fs, 7.15, 6.35, .82, HP - .05, 'g', .05); skin2(b, fs, 6.55, 5.6, .5, .74, 'g', .05);
    seam(b, fs, 4.2, .5, PI - .5, G2, .03); seam(b, fs, -1.4, .5, PI - .5, G2, .03); skin(b, fs, 3.0, 2.2, HP - .24, HP + .24, G2, .02);
    bay(b, 5.0, -1.4, 2.4, -1.36, G);
  }],

  /* EA-18G: two-seat Hornet with fat jamming pods under the wings and belly and receiver pods on the wingtips */
  growler: [.62, b => {
    const G = paint(0x9aa1a3, .2), G2 = paint(0x80888b, .2), G3 = paint(0x515a61, .3), POD = paint(0xb4b9b6, .1), MIS = paint(0xd6d8d2, .1), GOLD = [0x6a5a2a, 0, 0, .95, 0, .1];
    const fs = [[9.3, .06, -.3, -.22, 2], [8.6, .62, -.62, .1, 2.1], [7.6, 1.0, -.8, .4, 2.2], [6.4, 1.3, -.9, .68, 2.4], [5.0, 1.5, -.95, .85, 2.6], [2.6, 1.7, -.95, .95, 2.8], [0, 2.1, -.9, .92, 3], [-4, 2.4, -.8, .8, 3], [-6.4, 2.35, -.68, .68, 3], [-7.6, 2.25, -.58, .62, 3]];
    body(b, fs, G); skin(b, fs, 9.3, 8.0, -PI, PI - .001, G2, .015);
    const cp = [[6.7, .1, .5, .6, 2], [5.95, .8, .55, 1.2, 2], [4.9, .98, .6, 1.6, 2], [3.8, .98, .7, 1.66, 2], [2.6, .8, .8, 1.46, 2], [1.4, .4, .85, 1.12, 2]]; b.loft(spl(cp).map(q => fus(...q, 0, 20)), 0, 0, 0, GOLD, { crease: 1.2 }); for (const z of [5.5, 3.9]) skin(b, cp, z + .06, z - .06, .1, PI - .1, G3, .02);
    b.loft(spl([[2.4, .5, .8, 1.3, 2], [0, .9, .6, 1.28, 2], [-3.4, .7, .5, 1.0, 2], [-6.6, .3, .4, .7, 2]]).map(q => fus(...q)), 0, 0, 0, G, { crease: 1.1 }); skin(b, fs, 1.5, -4.5, HP - .5, HP + .5, G2, .02);
    b.box(.06, .4, .5, 0, 1.35, .8, G3); b.box(.06, .3, .4, 0, -1.05, 5.4, G3);
    b.sym(s => {
      /* leading-edge extension running back into a cranked wing */
      foil(b, [{ x: s * .5, y: .5, z: 6.6, c: 6.0, t: .02 }, { x: s * 1.3, y: .5, z: 4.6, c: 5.0, t: .03 }, { x: s * 1.75, y: .48, z: 2.6, c: 4.4, t: .04 }], G);
      const R = { x: s * 1.1, y: .5, z: 1.4, c: 4.9, t: .05 }, T = { x: s * 6.3, y: .4, z: -1.2, c: 1.9, t: .05 }, w = u => mix(R, T, u);
      foil(b, [R, T], G, { r: [.12, .74] }); foil(b, [R, T], G2, { r: [0, .12] }); foil(b, [w(.08), w(.52)], G2, { r: [.75, 1] }); foil(b, [w(.55), w(.98)], G2, { r: [.75, 1] }); patch(foil, b, R, T, .7, .95, [.14, .72], 't'); patch(foil, b, R, T, .14, .5, [.3, .5], G2);
      /* tip receiver pod: slim box with raked ends and little blades above and below, the mark of a Growler */
      b.ext([[.4, .22], [.1, .56], [-3.0, .56], [-3.3, .4], [-3.1, .22], [.15, .2]], .32, s * 6.56, 0, 0, POD, { bevel: .05 }); for (const z of [-.5, -2.5]) for (const y of [.68, .1]) b.ext([[z + .3, .39 + (y - .39) * .45], [z - .3, .39 + (y - .39) * .45], [z - .28, y]], .05, s * 6.56, 0, 0, G3, { bevel: 0 }); b.box(.08, .1, .3, s * 6.74, .4, -.6, s > 0 ? RED : GRN);
      /* a HARM on the outer station */
      const hx = s * 5.35; b.box(.1, .3, 1.3, hx, .22, -1.0, G2); lat(b, [[.001, 1.5], [.05, 1.3], [.127, .6], [.127, -2.6], [.001, -2.66]], hx, -.08, -.3, MIS, { seg: 8, crease: 1 }); for (const a of [PI / 4, -PI / 4]) { b.box(1.0, .03, .3, hx, -.08, -.95, MIS, { rz: a }); b.box(.7, .03, .3, hx, -.08, -2.7, MIS, { rz: a }); }
      /* jamming pod under each wing, a ram-air turbine on its nose; fuel tank inboard */
      const pod = (x, y, z, nm) => { b.box(.12, .5, 1.8, x, y + .62, z - .2, G2); b.loft(spl([[2.35, .2, .0, .24, 2], [1.9, .56, -.24, .36, 2.6], [1.0, .7, -.46, .4, 3], [-1.3, .7, -.46, .4, 3], [-2.0, .5, -.2, .38, 2.4], [-2.4, .1, .2, .3, 2]]).map(q => fus(q[0] + z, q[1], q[2] + y, q[3] + y, q[4], x, 14)), 0, 0, 0, POD, { crease: 1 }); b.box(.44, .05, 1.8, x, y - .47, z, G3); b.part(nm, [x, y + .12, z + 2.45]); for (let i = 0; i < 4; i++) b.box(.08, .66, .03, x, y + .12, z + 2.45, 'k', { rz: i * PI / 4 }); lat(b, [[.12, -.1], [.08, .16], [.001, .26]], x, y + .12, z + 2.45, 'm', { seg: 8, crease: 1.1 }); b.part('body'); };
      pod(s * 4.3, -.45, .2, s > 0 ? 'prop' : 'prop2'); if (s > 0) pod(0, -1.5, .9, 'prop3');
      b.box(.12, .5, 1.8, s * 3.0, .1, -.4, G2); lat(b, [[.001, 3.0], [.24, 2.1], [.4, .9], [.4, -1.2], [.22, -2.4], [.001, -2.8]], s * 3.0, -.5, .1, G, { seg: 12, crease: 1.1 });
      /* raked box intake under the strake */
      b.loft([{ at: 2.1, pts: S.rr(.8, 1.0, .1, -.32, s * 1.3) }, { at: 0, pts: S.rr(.9, 1.1, .16, -.3, s * 1.25) }, { at: -4, pts: S.rr(1.0, 1.1, .3, -.15, s * .85) }], 0, 0, 0, G, { crease: .8 }); b.box(.62, .8, .06, s * 1.3, -.32, 2.13, 'k');
      /* canted fins, tailplanes, nozzles */
      const FR = { y: .5, x: s * 1.3, z: -2.4, c: 3.2, t: .05 }, FT = { y: 3.5, x: s * 2.35, z: -4.5, c: 1.6, t: .045 }, K = mix(FR, FT, .72); fin(b, [FR, K], G, { r: [0, .72] }); fin(b, [FR, K], G2, { r: [.725, 1] }); fin(b, [K, FT], 't');
      foil(b, [{ x: s * 1.2, y: -.1, z: -5.7, c: 2.7, t: .04 }, { x: s * 3.6, y: -.15, z: -7.8, c: 1.3, t: .04 }], G);
      lat(b, [[.58, .2], [.6, 0], [.55, -.6], [.45, -1.1], [.39, -1.1], [.48, -.4]], s * .62, .03, -7.5, NZ, { seg: 16, crease: .7 }); b.cyl(.42, .05, s * .62, .03, -8.1, HOT, { rx: HP, seg: 14 });
    });
    b.meta.exhaust = [[.62, .03, -8.6], [-.62, .03, -8.6]];
  }],

  /* C-17: fat body under a high swept wing, winglets, four big fans, broad T-tail, ramp that opens */
  c17: [.5, b => {
    const G = paint(0x6b737a, .2), G2 = paint(0x545c63, .2), G3 = paint(0x3f454b, .2);
    const fs = [[26.4, .5, -1.7, -1.0, 2], [25.6, 2.2, -2.5, -.1, 2.1], [24.0, 4.0, -3.0, 1.3, 2.2], [21.8, 5.6, -3.25, 2.6, 2.3], [18.6, 6.7, -3.35, 3.3, 2.4], [15, 6.85, -3.35, 3.45, 2.5], [-1, 6.85, -3.35, 3.45, 2.5], [-6, 6.6, -2.35, 3.45, 2.5], [-12, 5.3, -.6, 3.4, 2.4], [-17, 3.2, .95, 3.3, 2.2], [-20.6, 1.1, 2.1, 3.1, 2]];
    body(b, fs, G, 24); skin(b, fs, 26.3, 24.9, -PI, PI - .001, G3, .02);
    skin(b, fs, 23.6, 21.6, .48, PI - .48, 'g', .05); for (const a of [HP, HP - .36, HP + .36, HP - .72, HP + .72]) skin(b, fs, 23.7, 21.55, a - .025, a + .025, G, .09); skin2(b, fs, 21.2, 20.2, .85, 1.15, 'g');
    for (const z of [18.8, -3, -8, -13]) seam(b, fs, z, -.2, PI + .2, G2); skin2(b, fs, 18.6, 17.0, -.5, .2, G2, .03); skin2(b, fs, -1.6, -3.2, -.4, .3, G2, .03);
    b.loft(spl([[15.6, 2, 3.0, 3.5], [13.2, 4.8, 3.0, 4.15], [8.0, 5.4, 3.0, 4.4], [2.6, 4.8, 3.0, 4.15], [-3.4, 1.6, 3.0, 3.6]]).map(q => fus(...q, 3, 0, 16)), 0, 0, 0, G, { crease: 1.1 }); b.box(.9, .05, 1.6, 0, 3.47, 17.6, G3);
    const W = x => { const a = Math.abs(x); return { x, y: 3.9 - .055 * a, z: 13.4 - .555 * a, c: 11.5 - .365 * a, t: .13 - .0018 * a }; };
    b.sym(s => {
      b.loft(spl([[12.6, .5, -3.3, -1.5, 2.4], [10.4, 2.4, -3.9, -.6, 2.8], [0, 2.4, -3.9, -.6, 2.8], [-3.4, .6, -2.9, -1.5, 2.4]]).map(q => fus(...q, s * 3.3, 14)), 0, 0, 0, G, { crease: 1.1 });
      const cut = (u, r, col) => foil(b, u.map(x => W(s * x)), col, { r }), wx = [0, 5, 9.5, 17, 25.2]; cut(wx, [.09, .72], G); cut(wx, [0, .09], G2); cut([0, 3], [.72, 1], G); cut([3.2, 9.5, 17], [.73, 1], G2); cut([17.3, 24.4], [.735, 1], G3); cut([24.4, 25.2], [.72, 1], G); patch(foil, b, W(s * 10.5), W(s * 15.5), 0, 1, [.42, .62], G2);
      const T = W(s * 25.2); fin(b, [{ y: T.y - .1, x: T.x, z: T.z - .1, c: 2.2, t: .1 }, { y: T.y + 1.0, x: T.x + s * .25, z: T.z - 1.1, c: 1.8, t: .09 }, { y: T.y + 2.8, x: T.x + s * .7, z: T.z - 2.9, c: .9, t: .09 }], 't'); b.box(.12, .12, .3, T.x, T.y, T.z + .1, s > 0 ? RED : GRN);
      for (const x of [7.7, 14.3]) { const w = W(s * x), y = w.y - 2.0, z = w.z + 6.2; fan(b, s * x, y, z, 1.32, 6.4, G, .62); b.ext([[z - 1.4, y + 1.15], [w.z - .4, w.y + .04], [w.z - 3.6, w.y - .2], [z - 5.8, y + .8]], .36, s * x, 0, 0, G, { bevel: .07 }); }
      for (const x of [5.8, 11.4, 16.6]) { const w = W(s * x); lat(b, [[.001, 1.4], [.36, .2], [.36, -2.2], [.001, -4.2]], w.x, w.y - .45, w.z - w.c + 1.6, G2, { seg: 8, crease: 1.1 }); }
    });
    const R = { y: 3.0, x: 0, z: -10.6, c: 7.8, t: .11 }, T = { y: 11.6, x: 0, z: -18.4, c: 6.2, t: .1 }; b.loft([{ at: 3.0, pts: naca(-7.6, 6, .05, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }, { at: 4.4, pts: naca(-11.2, 2, .06, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }], 0, 0, 0, G, { axis: 'y', crease: 1.1 }); fin(b, [R, T], G, { r: [0, .68] }); fin(b, [R, T], G2, { r: [.685, 1] }); patch(fin, b, R, T, .62, .82, [.04, .66], 't');
    const E = x => ({ x, y: 11.65, z: -19.0 - Math.abs(x) * .5, c: 5.2 - Math.abs(x) * .31, t: .1 }); foil(b, [E(-9.9), E(0), E(9.9)], G, { r: [0, .7] }); b.sym(s => foil(b, [E(s * .5), E(s * 9.5)], G2, { r: [.71, 1] })); lat(b, [[.001, .5], [.34, -.4], [.42, -3.4], [.2, -6.2], [.001, -8.2]], 0, 11.65, -18.2, G, { seg: 12, crease: 1 }); b.box(.12, .12, .3, 0, 12.15, -20, RED);
    ramp(b, fs, -3.6, -12.4, G2);
  }],

  /* A400M: portly body, swept wing, four eight-blade scimitar propellers, T-tail */
  a400m: [.56, b => {
    const G = paint(0x7f888d, .2), G2 = paint(0x626a70, .2), G3 = paint(0x4a5157, .2), BL = [0x23262a, 0, 0, .3, 0, .5];
    const fs = [[21.8, .5, -1.1, -.5, 2], [21.2, 1.7, -1.7, .1, 2], [20.2, 3.0, -2.15, 1.1, 2.1], [18.6, 4.3, -2.5, 1.9, 2.2], [16.0, 5.3, -2.75, 2.25, 2.4], [12.5, 5.6, -2.8, 2.5, 2.6], [-1.8, 5.6, -2.8, 2.55, 2.6], [-6, 5.3, -1.75, 2.6, 2.5], [-11, 4.4, -.05, 2.6, 2.4], [-15, 2.9, 1.3, 2.6, 2.2], [-17.4, 1.0, 2.0, 2.5, 2]];
    body(b, fs, G, 24); skin(b, fs, 21.75, 20.3, -PI, PI - .001, [0x26292c, 0, 0, .1, 0, .5], .02);
    /* flight-deck panes, refuelling probe over the nose */
    skin(b, fs, 20.1, 18.9, .72, PI - .72, 'g', .05); for (const a of [HP, HP - .42, HP + .42]) skin(b, fs, 20.2, 18.85, a - .03, a + .03, G, .09); skin2(b, fs, 19.6, 18.4, .42, .64, 'g');
    b.cyl(.11, 6.4, -1.0, 1.95, 18.8, G2, { rx: HP + .09, seg: 6 }); for (const z of [14.6, 11.4, -2.4, -7, -12]) seam(b, fs, z, -.2, PI + .2, G2); skin2(b, fs, 16.2, 15.0, -.6, .3, G2, .03); skin2(b, fs, -.6, -2.0, -.4, .35, G2, .03);
    /* wing box and big gear sponsons */
    b.loft(spl([[12.4, 2.4, 2.2, 2.6], [10.2, 4.2, 2.2, 3.0], [5.4, 4.7, 2.2, 3.15], [1.4, 4.2, 2.2, 3.0], [-3.4, 1.4, 2.2, 2.65]]).map(q => fus(...q, 3, 0, 16)), 0, 0, 0, G, { crease: 1.1 });
    const W = x => { const a = Math.abs(x); return { x, y: 2.75 - .045 * a, z: 9.25 - .331 * a, c: 7.9 - .253 * a, t: .15 - .002 * a }; };
    b.sym(s => {
      b.loft(spl([[10.2, .4, -2.3, -1.5, 2.2], [8.4, 2.2, -2.95, -1.1, 2.6], [0, 2.3, -2.95, -1.0, 2.6], [-2.4, .5, -2.4, -1.4, 2.4]]).map(q => fus(...q, s * 2.75, 14)), 0, 0, 0, G, { crease: 1.1 });
      const wx = [0, 6, 14, 20.3]; foil(b, wx.map(x => W(s * x)), G, { r: [.09, .72] }); foil(b, wx.map(x => W(s * x)), G2, { r: [0, .09] }); foil(b, [W(0), W(s * 2.8)], G, { r: [.72, 1] }); foil(b, [W(s * 3), W(s * 14.2)], G2, { r: [.73, 1] }); foil(b, [W(s * 14.4), W(s * 20.3)], G3, { r: [.73, 1] }); foil(b, [W(s * 20.3), { ...W(s * 21.2), z: W(21.2).z - .5, c: 2.0 }], 't');
      b.box(.12, .12, .3, s * 21.15, W(21).y, W(21).z - .6, s > 0 ? RED : GRN); patch(foil, b, W(s * 8.4), W(s * 12), 0, 1, [.3, .5], G2);
      for (const x of [4.6, 9.2, 10.4, 14.6]) { const w = W(s * x); lat(b, [[.001, .5], [.2, -.2], [.2, -1.6], [.001, -2.6]], w.x, w.y - .35, w.z - w.c + 1.2, G2, { seg: 8, crease: 1.1 }); }
      /* the two propellers of a wing turn towards each other: blades come down between the engines */
      for (const [x, h] of [[6.8, 1], [12.8, -1]]) {
        const w = W(s * x), y = w.y - .55, z = w.z + 3.1, px = s * x;
        b.loft(spl([[0, 1.15, -.55, .55, 2], [-.7, 1.4, -.9, .62, 2.4], [-2.6, 1.55, -1.0, .75, 2.6], [-5.2, 1.2, -.55, .66, 2.4], [-7.0, .4, -.05, .45, 2]]).map(q => fus(q[0] + z, q[1], q[2] + y, q[3] + y, q[4], px, 14)), 0, 0, 0, G, { crease: 1 });
        b.cyl(.34, .05, px, y - .58, z - .2, 'k', { rx: HP, seg: 12 }); b.cyl(.24, .9, px + s * .68, y, z - 3.9, NZ, { rx: HP - .3, seg: 8 });
        prop(b, (h * s > 0 ? 'prop' : 'revprop') + (x < 9 ? '' : '2'), px, y, z + .15, 2.67, 8, .72, BL, G3, h * s);
      }
    });
    /* swept fin of almost even chord under a raked tailplane with curved tips */
    const R = { y: 2.3, x: 0, z: -10.4, c: 6.3, t: .12 }, T = { y: 9.5, x: 0, z: -14.8, c: 6.4, t: .1 }; fin(b, [R, T], G, { r: [0, .7] }); fin(b, [R, T], G2, { r: [.705, 1] }); patch(fin, b, R, T, .62, .84, [.04, .68], 't');
    b.loft([{ at: 2.3, pts: naca(-8.6, 4, .06, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }, { at: 3.1, pts: naca(-10.8, 2, .08, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }], 0, 0, 0, G, { axis: 'y', crease: 1.1 });
    const E = x => { const a = Math.abs(x), k = Math.max(0, a - 8.1); return { x, y: 9.55, z: -14.9 - a * .7 - k * k * .8, c: 5.0 - a * .34 - k * k * .75, t: .1 }; }; foil(b, [-9.5, -9, -8.1, 0, 8.1, 9, 9.5].map(E), G, { r: [0, .7] }); b.sym(s => foil(b, [E(s * .4), E(s * 8.1), E(s * 9)], G2, { r: [.71, 1] })); lat(b, [[.001, .3], [.36, -.6], [.44, -3.2], [.001, -6.6]], 0, 9.7, -14.4, G, { seg: 12, crease: 1 }); b.box(.12, .12, .3, 0, 10.2, -16.4, RED);
    ramp(b, fs, -3.0, -10.6, G2);
  }],

  /* Il-76: glazed navigator's nose over a chin radome, drooping high wing with four pylon engines, T-tail */
  il76: [.52, b => {
    const G = paint(0xa3abaf, .2), G2 = paint(0x838c91, .2), G3 = paint(0x5f676c, .2), WT = paint(0xc3c8c9, .15);
    const fs = [[23.4, .4, -.9, -.4, 2], [22.6, 1.7, -1.6, .35, 2], [21.2, 3.0, -2.1, 1.2, 2.1], [19.4, 4.1, -2.35, 1.95, 2.2], [17.2, 4.75, -2.4, 2.35, 2.2], [14, 4.8, -2.4, 2.4, 2.3], [-3.5, 4.8, -2.4, 2.4, 2.3], [-7.5, 4.45, -1.75, 2.4, 2.3], [-12.5, 3.3, -.4, 2.35, 2.2], [-17, 1.9, .5, 2.2, 2.1], [-18.6, 1.4, .75, 2.1, 2]];
    body(b, fs, G, 24); skin(b, fs, 17, -17.5, .42, PI - .42, WT, .03);
    /* navigator's greenhouse, flight-deck panes, chin radar */
    skin(b, fs, 23.0, 21.3, -PI + .5, -.5, 'g', .04); skin2(b, fs, 22.9, 21.3, -.6, .1, 'g', .04); for (const a of [-HP, -.9, -PI + .9, -.3, -PI + .3]) skin(b, fs, 23.05, 21.25, a - .04, a + .04, G, .08); for (const z of [22.2]) skin(b, fs, z + .06, z - .06, -PI + .3, -.3, G, .08);
    skin(b, fs, 20.9, 19.5, .6, PI - .6, 'g', .05); for (const a of [HP, HP - .36, HP + .36, HP - .7, HP + .7]) skin(b, fs, 21, 19.45, a - .03, a + .03, G, .09);
    b.loft(spl([[21.0, .6, -2.5, -1.7, 2], [20, 2.0, -2.95, -1.6, 2.2], [17.6, 2.3, -3.1, -1.8, 2.4], [15.2, 1.0, -2.7, -1.9, 2]]).map(q => fus(...q, 0, 16)), 0, 0, 0, G3, { crease: 1.1 });
    for (const z of [14, -2, -7, -12]) seam(b, fs, z, -.2, PI + .2, G2); skin2(b, fs, 12.4, 11.2, -.5, .3, G2, .03);
    /* tail gunner's station */
    b.loft([[-18.4, 1.45, .5, 2.15, 2.4], [-19.5, 1.25, .55, 1.95, 2.6]].map(q => fus(...q, 0, 14)), 0, 0, 0, G2, { crease: .8 }); b.box(.9, .55, .06, 0, 1.55, -19.52, 'g'); b.sym(s => b.cyl(.05, .8, s * .16, .85, -19.9, 'm', { rx: HP, seg: 6 }));
    b.loft(spl([[12.2, 1.6, 2.0, 2.55], [10.2, 3.6, 2.0, 3.05], [6.2, 3.9, 2.0, 3.2], [1.6, 3.4, 2.0, 2.95], [-2.2, 1.0, 2.0, 2.45]]).map(q => fus(...q, 3, 0, 16)), 0, 0, 0, G, { crease: 1.1 });
    const W = x => { const a = Math.abs(x); return { x, y: 2.7 - .065 * a, z: 11.0 - .5 * a, c: a < 9 ? 9.0 - .36 * a : 5.76 - .185 * (a - 9), t: .13 - .0016 * a }; };
    b.sym(s => {
      b.loft(spl([[9.6, .4, -2.3, -1.4, 2.2], [7.6, 1.9, -2.95, -.9, 2.6], [-1.6, 1.9, -2.95, -.9, 2.6], [-5.0, .4, -2.1, -1.3, 2.2]]).map(q => fus(...q, s * 2.35, 14)), 0, 0, 0, G, { crease: 1.1 });
      const wx = [0, 4.5, 9, 17, 24.4]; foil(b, wx.map(x => W(s * x)), G, { r: [.09, .72] }); foil(b, wx.map(x => W(s * x)), G2, { r: [0, .09] }); foil(b, [W(0), W(s * 2)], G, { r: [.72, 1] }); foil(b, [W(s * 2.1), W(s * 9), W(s * 16.4)], G2, { r: [.73, 1] }); foil(b, [W(s * 16.8), W(s * 24.4)], G3, { r: [.73, 1] }); foil(b, [W(s * 24.4), { ...W(s * 25.2), z: W(25).z - .7, c: 1.2 }], 't'); b.box(.12, .12, .3, s * 25.1, W(25).y, W(25).z - .4, s > 0 ? RED : GRN);
      for (const x of [6.3, 10.6]) { const w = W(s * x), y = w.y - 1.45, z = w.z + 4.6; fan(b, s * x, y, z, .88, 6.6, WT, .78); b.ext([[z - 1.6, y + .8], [w.z - .3, w.y + .04], [w.z - 2.8, w.y - .15], [z - 5.6, y + .6]], .3, s * x, 0, 0, G, { bevel: .06 }); }
      for (const x of [4.6, 8.6, 13]) { const w = W(s * x); lat(b, [[.001, .8], [.22, 0], [.22, -1.6], [.001, -2.6]], w.x, w.y - .3, w.z - w.c + 1.0, G2, { seg: 8, crease: 1.1 }); }
    });
    const R = { y: 2.0, x: 0, z: -10.4, c: 8.0, t: .11 }, T = { y: 9.4, x: 0, z: -15.4, c: 6.4, t: .1 }; b.loft([{ at: 2.0, pts: naca(-7.2, 5, .05, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }, { at: 3.4, pts: naca(-11.2, 2, .07, 0, -1, 0, 0, 1, 4).map(q => [q[1], q[0]]) }], 0, 0, 0, G, { axis: 'y', crease: 1.1 }); fin(b, [R, T], G, { r: [0, .7] }); fin(b, [R, T], G2, { r: [.705, 1] }); patch(fin, b, R, T, .6, .82, [.04, .68], 't');
    const E = x => ({ x, y: 9.45, z: -15.6 - Math.abs(x) * .62, c: 5.6 - Math.abs(x) * .4, t: .1 }); foil(b, [E(-8.7), E(0), E(8.7)], G, { r: [0, .7] }); b.sym(s => foil(b, [E(s * .4), E(s * 8.3)], G2, { r: [.71, 1] })); lat(b, [[.001, 0], [.36, -1.1], [.5, -4.0], [.4, -7.4], [.001, -9.6]], 0, 9.5, -13.6, WT, { seg: 12, crease: 1 }); b.box(.12, .12, .3, 0, 10.05, -17, RED);
    ramp(b, fs, -4.6, -12.0, G2);
  }],

  /* Jamming drone of the British electronic warfare teams: long straight wing, slab body, tail boom, antenna blades */
  ewdrone: [1.5, b => {
    const G = paint(0x7f8a8c, .1), G2 = paint(0x3c464a, .1);
    b.loft(spl([[1.05, .08, -.1, 0, 2], [.9, .26, -.18, .12, 2.4], [.4, .34, -.22, .17, 3], [-.4, .32, -.18, .17, 3], [-.8, .12, -.06, .1, 2.4]]).map(q => fus(...q, 0, 14)), 0, 0, 0, G, { crease: 1 });
    foil(b, [{ x: -1.9, y: .2, z: .2, c: .26, t: .12 }, { x: 0, y: .17, z: .3, c: .42, t: .13 }, { x: 1.9, y: .2, z: .2, c: .26, t: .12 }], G); b.sym(s => { foil(b, [{ x: s * 1.55, y: .196, z: .222, c: .3, t: .15 }, { x: s * 1.92, y: .202, z: .2, c: .27, t: .15 }], 't'); b.cyl(.03, 1.5, s * .32, .15, -.85, G2, { rx: HP, seg: 6 }); fin(b, [{ y: .1, x: s * .32, z: -1.35, c: .3, t: .1 }, { y: .5, x: s * .32, z: -1.45, c: .2, t: .1 }], G); for (let i = 0; i < 3; i++) b.box(.025, .34, .1, s * (.5 + i * .42), -.02, .08, G2); });
    foil(b, [{ x: -.34, y: .46, z: -1.42, c: .22, t: .1 }, { x: .34, y: .46, z: -1.42, c: .22, t: .1 }], G); b.sph(.15, 0, -.24, .55, G2, { seg: 10 }); b.box(.06, .02, .06, 0, .19, .2, GRN);
    b.part('prop', [0, .05, -.84]); for (const a of [0, HP]) b.box(.06, .74, .03, 0, .05, -.84, 'k', { rz: a }); b.part('body');
  }],

  /* Loudspeaker drone: six arms, four horns and a beacon */
  speaker: [1.15, b => {
    const G = paint(0x4a4a44, .1), Y = paint(0xc98a2c, .1), HN = paint(0x9b9688, .2);
    b.cyl(.55, .3, 0, 0, 0, G, { seg: 6 }); b.cyl(.36, .12, 0, .2, 0, Y, { seg: 6 }); b.sph(.12, 0, .32, 0, RED, { seg: 8 });
    for (let i = 0; i < 6; i++) { const a = i * TAU / 6, x = Math.cos(a) * 1.5, z = Math.sin(a) * 1.5; b.box(1.15, .09, .09, x * .62, .08, z * .62, 'd', { ry: -a, bevel: .02 }); b.cyl(.1, .2, x, .2, z, 'm', { seg: 8 }); b.part(i & 1 ? 'rot1' + i : 'rot0' + i, [x, .33, z]); for (const q of [0, HP]) b.box(1.05, .02, .09, x, .33, z, 'k', { ry: q }); b.part('body'); }
    for (let i = 0; i < 4; i++) { const a = i * HP + PI / 4, c = Math.cos(a), s = Math.sin(a); lat(b, [[.06, .1], [.1, .35], [.2, .62], [.36, .82], [.33, .82], [.16, .6], [.001, .5]], c * .1, -.38, s * .1, HN, { seg: 12, ry: HP - a, rx: .35 }); }
    b.box(.5, .3, .5, 0, -.3, 0, 'd');
  }],

  /* bomb bay for the fighters: black recess with its two doors, hung under the belly */
  bay: [1, b => bay(b, 1.1, -1.1, .8, 0, paint(0x8a9299, .3))],

  /* ---------- weapons ---------- */
  /* GBU-32: Mk 83 with strapped-on strakes and the tapered JDAM tail */
  jdam: [1, b => {
    const G = paint(0x868d88), D = paint(0x555b57); shell(b, [[.001, 1.55], [.07, 1.42], [.15, 1.0], [.18, .5], [.18, -.45], [.15, -.8]], G); ring(b, 1.05, .16, 0xd9b23a); lat(b, [[.15, -.7], [.18, -.72], [.17, -.95], [.12, -1.5], [.001, -1.5]], 0, 0, 0, D, { seg: 12 }); cross(b, -1.42, .52, .11, .42, .5, D); cross(b, -.3, .9, .17, .25, 0, D);
  }],
  /* Paveway IV: glass seeker nose, steerable canards, folding tail */
  paveway: [1, b => {
    const G = paint(0x6d756f), D = paint(0x3f4642); shell(b, [[.001, 1.6], [.08, 1.56], [.1, 1.2], [.125, .95], [.142, .4], [.142, -.6], [.115, -1.0], [.1, -1.5], [.001, -1.5]], G); cap(b, [[.001, 1.63], [.07, 1.57], [.09, 1.44]], 'g'); ring(b, .72, .135, 0xd9b23a); cross(b, 1.0, .24, .1, .3, .5, D); cross(b, -1.5, .4, .1, .46, .5, D);
  }],
  /* 500 lb slick for the carpet */
  slick: [1.05, b => {
    const G = paint(0x565c43), D = paint(0x3e4331); shell(b, [[.001, 1.1], [.06, 1.0], [.12, .7], [.14, .3], [.14, -.3], [.09, -.85], [.06, -1.1], [.001, -1.1]], G); ring(b, .7, .12, 0xd9b23a); b.cyl(.035, .12, 0, 0, 1.17, 'm', { rx: HP, seg: 6 }); cross(b, -1.12, .42, .05, .2, .5, D); b.torus(.19, .02, 0, 0, -.98, D, { seg: 12 });
  }],
  /* GBU-57: six metres of steel, stub wings amidships, lattice tail */
  mop: [.85, b => {
    const G = paint(0x666a4c, .1), D = paint(0x4b4f39, .1); shell(b, [[.001, 3.15], [.06, 3.15], [.075, 3.0], [.2, 2.66], [.32, 2.2], [.385, 1.7], [.4, 1.3], [.4, -2.2], [.34, -2.9], [.001, -2.95]], G, 18); for (const z of [1.2, -.4, -2.1]) ring(b, z, .4, 0x3c3f2c); ring(b, 1.85, .358, 0xd9b23a, .05); for (let i = 0; i < 4; i++) { const a = i * HP; b.box(.05, .08, 2.6, Math.cos(a) * .42, Math.sin(a) * .42, .1, D, { rz: a + HP }); } cross(b, -.2, 1.5, .39, .98, .5, D);
    for (let i = 0; i < 4; i++) { const a = i * HP + PI / 4, c = Math.cos(a), s = Math.sin(a); b.box(.7, .5, .07, c * .72, s * .72, -2.7, D, { rz: a }); for (const k of [-.2, 0, .2]) b.box(.72, .03, .1, c * .72 - s * k, s * .72 + c * k, -2.7, G, { rz: a }); }
  }],
  /* AGM-88: pointed seeker, big cranked wings half way back */
  harm: [.95, b => {
    const G = paint(0xc9cdca), D = paint(0x8f958f); shell(b, [[.001, 2.1], [.05, 1.9], [.13, 1.2], [.13, -2.0], [.1, -2.06], [.001, -2.06]], G); cap(b, [[.001, 2.11], [.052, 1.9], [.115, 1.35]], paint(0x6b706b)); ring(b, .9, .13, 0xd9b23a); ring(b, -.9, .13, 0x7a4a30);
    for (let i = 0; i < 4; i++) plate(b, i * HP + PI / 4, [[.12, .4], [.26, .24], [.55, -.16], [.55, -.36], [.12, -.36]], D); cross(b, -2.04, .42, .12, .36, .5, D);
  }],
  /* AGM-114: stubby black tube, glass dome, square fins */
  hellfire: [1.15, b => { const G = paint(0x2f3432); shell(b, [[.001, .84], [.06, .8], [.09, .68], [.09, -.8], [.001, -.8]], G); b.sph(.075, 0, 0, .76, 'g', { seg: 10 }); ring(b, .4, .092, 0xd9b23a); ring(b, -.2, .092, 0x7a4a30); cross(b, -.78, .4, .09, .17, .5, 0x4a504d); cross(b, .5, .1, .09, .15, .5, 0x4a504d); }],
  /* Brimstone: longer, grey, ceramic nose */
  brimstone: [1.2, b => { const G = paint(0x8f979a); shell(b, [[.001, .95], [.05, .9], [.09, .72], [.09, -.88], [.001, -.88]], G); cap(b, [[.001, .96], [.055, .9], [.088, .74]], paint(0x26292b)); ring(b, .42, .092, 0xd9b23a); ring(b, -.3, .092, 0x7a4a30); cross(b, -.86, .34, .09, .25, .5, 0x5d6568); cross(b, -.1, .3, .09, .19, .5, 0x5d6568); }],
  /* Storm Shadow: slab-sided stealthy body, wings that swing out, twin outward fins */
  stormshadow: [.95, b => {
    const G = paint(0x7f868a), D = paint(0x596064); const fs = [[2.6, .06, -.06, .02, 2], [2.3, .3, -.17, .12, 2.2], [1.7, .52, -.24, .22, 3], [.6, .62, -.26, .25, 4], [-1.6, .62, -.25, .24, 4], [-2.3, .46, -.16, .2, 3], [-2.55, .3, -.08, .14, 2.4]];
    body(b, fs, G, 18); lat(b, [[.001, 2.62], [.06, 2.5], [.12, 2.36]], 0, -.03, 0, 'g', { seg: 10, crease: 1.2 }); skin(b, fs, .2, .05, -PI, PI - .001, 0xd9b23a, .012); skin(b, fs, 1.4, -1.5, HP - .4, HP + .4, D, .012);
    b.loft([[-.2, .3, -.36, -.24, 3], [-1.8, .34, -.42, -.2, 3], [-2.2, .2, -.24, -.14, 2]].map(q => fus(...q, 0, 12)), 0, 0, 0, D, { crease: .9 }); b.box(.26, .1, .04, 0, -.31, -.19, 'k'); b.cyl(.1, .06, 0, .03, -2.56, 'k', { rx: HP, seg: 10 });
    swing(b, .24, .1, 1.5, .5, .24, .28, D); b.sym(s => { fin(b, [{ y: .1, x: s * .2, z: -1.75, c: .6, t: .09 }, { y: .74, x: s * .52, z: -2.2, c: .3, t: .09 }], D); foil(b, [{ x: s * .24, y: -.02, z: -1.85, c: .5, t: .09 }, { x: s * .74, y: -.08, z: -2.2, c: .26, t: .09 }], D); });
  }],
  /* Tomahawk: clean cigar, straight pop-out wings, belly scoop */
  tomahawk: [.95, b => {
    const G = paint(0xb9bec0), D = paint(0x7d8589); shell(b, [[.001, 2.78], [.12, 2.66], [.22, 2.3], [.26, 1.9], [.26, -1.9], [.18, -2.6], [.14, -2.78], [.001, -2.78]], G, 16); cap(b, [[.001, 2.79], [.125, 2.66], [.2, 2.42]], paint(0x565d61)); ring(b, 1.4, .262, 0xd9b23a, .06); for (const z of [.7, -1.5]) ring(b, z, .262, 0x6b7276, .03);
    b.loft([[-.4, .3, -.42, -.2, 3], [-1.5, .3, -.36, -.16, 3]].map(q => fus(...q, 0, 12)), 0, 0, 0, D, { crease: .9 }); b.box(.24, .16, .04, 0, -.33, -.39, 'k'); b.cyl(.13, .05, 0, 0, -2.79, HOT, { rx: HP, seg: 12 });
    swing(b, .2, .02, 1.36, .34, .06, .26, D); for (const a of [0, HP, PI, -HP]) plate(b, a, [[.16, -2.0], [.62, -2.3], [.62, -2.56], [.16, -2.56]], D);
  }],
  /* Kalibr: slimmer and longer, wings well forward, dark band round the tail */
  kalibr: [.92, b => {
    const G = paint(0x9aa79a), D = paint(0x66706a); shell(b, [[.001, 3.1], [.08, 3.0], [.2, 2.5], [.26, 1.9], [.26, -2.2], [.19, -2.9], [.001, -2.95]], G, 16); cap(b, [[.001, 3.11], [.085, 3.0], [.17, 2.66]], paint(0xd6d6cc)); ring(b, 1.5, .262, 0xa03a2c, .06); ring(b, -1.9, .262, 0x33383a, .16);
    b.loft([[-.8, .26, -.38, -.2, 3], [-1.8, .28, -.34, -.16, 3]].map(q => fus(...q, 0, 12)), 0, 0, 0, D, { crease: .9 }); b.box(.2, .13, .04, 0, -.3, -.79, 'k'); b.cyl(.14, .05, 0, 0, -2.96, HOT, { rx: HP, seg: 12 });
    swing(b, .2, .02, 1.5, .42, .35, .4, D); for (const a of [PI / 4, -PI / 4, PI * .75, -PI * .75]) plate(b, a, [[.18, -2.2], [.6, -2.55], [.6, -2.85], [.16, -2.85]], D);
  }],
  /* Iskander-M: one unbroken ogive, tiny tail fins */
  iskander: [.95, b => { const G = paint(0x5d6a50), D = paint(0x3d4636); shell(b, [[.001, 3.7], [.1, 3.3], [.24, 2.5], [.37, 1.4], [.45, .2], [.46, -.6], [.46, -3.2], [.4, -3.55], [.001, -3.55]], G, 18); cap(b, [[.001, 3.71], [.1, 3.3], [.17, 2.92]], paint(0x2f342c)); for (const z of [.6, -1.4]) ring(b, z, z > 0 ? .435 : .462, 0x33392c, .04); cross(b, -3.5, .62, .44, .86, .5, D); b.cyl(.3, .05, 0, 0, -3.57, HOT, { rx: HP, seg: 14 }); }],
  /* Scud-B: long tube, straight cone, big swept fins, streaked with rust */
  scud: [.8, b => { const G = paint(0x74785a), D = paint(0x54583f); shell(b, [[.001, 5.6], [.06, 5.4], [.44, 2.9], [.44, -4.6], [.4, -5.3], [.001, -5.3]], G, 18); cap(b, [[.001, 5.61], [.06, 5.4], [.2, 4.5]], paint(0x7a4a30)); for (const [z, c] of [[2.9, 0x2f3224], [.6, 0x7a4a30], [-1.6, 0x2f3224], [-3.4, 0x7a4a30]]) ring(b, z, .442, c, .07); for (let i = 0; i < 4; i++) plate(b, i * HP + PI / 4, [[.42, -3.6], [.92, -4.6], [.92, -5.35], [.42, -5.35]], D); b.cyl(.3, .05, 0, 0, -5.33, HOT, { rx: HP, seg: 14 }); }],
  /* Hwasong-11: Iskander's lines on a wider skirt, black and white checks */
  hwasong: [.95, b => { const G = paint(0xc4c6bc), D = paint(0x2c2f2c); shell(b, [[.001, 3.7], [.1, 3.35], [.26, 2.5], [.4, 1.3], [.48, .2], [.48, -2.8], [.54, -3.1], [.54, -3.55], [.001, -3.55]], G, 18); cap(b, [[.001, 3.71], [.1, 3.35], [.26, 2.5], [.32, 2.0]], D); for (let i = 0; i < 8; i++) skin(b, [[.4, .96, -.48, .48, 2], [-1.4, .96, -.48, .48, 2]], i & 1 ? -.4 : .2, i & 1 ? -1.0 : -.4, i * PI / 4, (i + 1) * PI / 4, D, .014); ring(b, -1.5, .482, 0xa03a2c, .1); ring(b, -2.2, .482, 0x2c2f2c, .16); cross(b, -3.5, .72, .5, .98, .5, D); b.cyl(.34, .05, 0, 0, -3.57, HOT, { rx: HP, seg: 14 }); }],
  /* KN-25: 600 mm rocket, four nose canards, six folding fins */
  kn25: [.8, b => { const G = paint(0x5f6644), D = paint(0x41472f); shell(b, [[.001, 4.1], [.05, 3.95], [.22, 3.0], [.3, 2.3], [.3, -4.0], [.001, -4.0]], G, 16); cap(b, [[.001, 4.11], [.05, 3.95], [.15, 3.4]], paint(0xa03a2c)); ring(b, 2.0, .302, 0xd6d6cc, .08); ring(b, -.6, .302, 0x33392c, .05); cross(b, 2.4, .36, .26, .62, .5, D); for (let i = 0; i < 6; i++) plate(b, i * TAU / 6, [[.28, -3.2], [.78, -3.5], [.78, -3.95], [.28, -3.95]], D); b.cyl(.22, .05, 0, 0, -4.02, HOT, { rx: HP, seg: 12 }); }],
  /* Dongfeng: heavy manoeuvring warhead with its own fins, still on the last stage */
  dongfeng: [.95, b => { const G = paint(0x4f6148), W = paint(0xd2d4cc), D = paint(0x33402f); shell(b, [[.42, .9], [.6, .3], [.62, -.1], [.62, -3.0], [.5, -3.4], [.001, -3.4]], G, 20); shell(b, [[.001, 3.9], [.07, 3.6], [.3, 2.3], [.46, 1.2], [.46, .85]], W, 18); cap(b, [[.001, 3.92], [.07, 3.6], [.16, 3.1]], paint(0x2a2d2a)); cross(b, .9, .7, .42, .82, .5, D); ring(b, -.4, .622, 0xd2d4cc, .12); ring(b, -2.4, .622, 0xa03a2c, .1); cross(b, -3.35, .7, .55, 1.05, .5, D); b.cyl(.38, .05, 0, 0, -3.42, HOT, { rx: HP, seg: 14 }); }],
  /* DF-17 glide vehicle: a grey wedge with a ridged back, dark edges, the nose glowing hot */
  glider: [1.05, b => wedge(b)],
  /* the whole missile, as it leaves the launcher: the glider on its booster */
  df17: [.5, b => { const G = paint(0x33564c), D = paint(0x23302c); wedge(b, 6.6, 1); shell(b, [[.5, 4.6], [.62, 4.2], [.62, -5.6], [.56, -5.9], [.001, -5.9]], G, 18); ring(b, 4.0, .622, 0xd2d4cc, .1); ring(b, -.6, .622, 0x23302c, .08); cross(b, -5.75, .7, .55, 1.0, .5, D); b.cyl(.44, .05, 0, 0, -5.92, HOT, { rx: HP, seg: 14 }); }],
  /* the Oreshnik missile: two fat stages under a blunt cone */
  oreshnik: [.5, b => { const G = paint(0x4d5744), D = paint(0x2f352b); shell(b, [[.001, 7.2], [.3, 6.9], [.62, 5.8], [.78, 4.6], [.8, 4.3], [.8, -1.2], [.9, -1.6], [.9, -7.2], [.001, -7.2]], G, 20); cap(b, [[.001, 7.22], [.3, 6.9], [.5, 6.25]], D); ring(b, 4.2, .802, 0xd2d4cc, .1); ring(b, -1.4, .88, 0x2f352b, .22); ring(b, -6.6, .902, 0x2f352b, .12); b.cyl(.6, .05, 0, 0, -7.22, HOT, { rx: HP, seg: 14 }); }],
  /* Oreshnik warhead: slim cone, white hot at the tip, dark at the skirt */
  warhead: [1, b => { shell(b, [[.001, 1.5], [.05, 1.3], [.34, -.9], [.36, -1.1], [.001, -1.1]], paint(0x26221f, .3), 14); const at = z => z > 1.3 ? .05 + (1.52 - z) * .1 : .05 + (1.3 - z) * .1318; cap(b, [[.001, 1.52], [.055, 1.3], [at(.95), .95]], glow(0xffd9a8)); [[.95, 0xffa860, .95], [.6, 0xf47a35, .8], [.25, 0xc84a1c, .6], [-.1, 0x84301a, .4], [-.45, 0x4a241a, .2]].forEach(([z, c, g]) => lat(b, [[at(z - .35) + .012, z - .35], [at(z) + .012, z]], 0, 0, 0, [c, 0, 0, 0, g, .4], { seg: 14 })); }],
  /* TOS rocket: fat fuel-air nose on a thinner motor */
  thermobaric: [1, b => { const G = paint(0x5c6248), D = paint(0x3b4030); shell(b, [[.001, 1.7], [.05, 1.6], [.125, 1.25], [.125, -.1], [.1, -.2], [.1, -1.65], [.001, -1.65]], G); b.cyl(.03, .2, 0, 0, 1.75, 'm', { rx: HP, seg: 6 }); ring(b, 1.05, .127, 0xa03a2c, .06); ring(b, .1, .127, 0xd6d6cc, .04); cross(b, -1.63, .4, .09, .3, .5, D); b.cyl(.075, .05, 0, 0, -1.67, HOT, { rx: HP, seg: 10 }); }],
  /* mortar bomb */
  mortar: [1.5, b => { const G = paint(0x4a5038); shell(b, [[.001, .42], [.025, .38], [.062, .22], [.07, .08], [.045, -.14], [.022, -.24], [.022, -.4], [.001, -.4]], G, 10); b.cyl(.02, .06, 0, 0, .43, 'm', { rx: HP, seg: 6 }); ring(b, .12, .07, 0xd9b23a, .015); cross(b, -.4, .13, .02, .08, 0, 0x33392c); cross(b, -.4, .13, .02, .08, .5, 0x33392c); }],
  /* 155 mm shell */
  shell155: [1.7, b => { shell(b, [[.001, .5], [.03, .42], [.065, .12], [.078, -.05], [.078, -.36], [.06, -.4], [.001, -.4]], paint(0x5a5f48), 10); cap(b, [[.001, .51], [.03, .42]], 'm'); ring(b, -.28, .081, 0xb8783a, .025); }],
  /* M58 line charge: a metre of the rope of charges, and the rocket that pulls it out */
  charge: [1, b => { const G = paint(0xb8b099, .05); lat(b, [[.02, .5], [.07, .44], [.075, 0], [.07, -.44], [.02, -.5]], 0, 0, 0, G, { seg: 6 }); b.cyl(.03, .1, 0, 0, .5, 'd', { rx: HP, seg: 5 }); }],
  /* swimmers' satchel charge: back at z = 0, the lamp a part of its own */
  c4: [1, charge],
  mk22: [1, b => { const G = paint(0x5c6248, .1); shell(b, [[.001, .8], [.05, .76], [.085, .62], [.085, -.7], [.06, -.75], [.001, -.75]], G, 10); b.cyl(.05, .04, 0, 0, -.76, HOT, { rx: HP, seg: 8 }); }],
  /* one of the eleven pale domes a BMD-4M comes down under */
  dome: [1, b => {
    const G = paint(0x8d9294, .05), P = [[.001, .98], [.2, 1.12], [.6, 1.3], [1.15, 1.22], [1.7, .9], [2.08, .42], [2.2, .02], [2.12, -.14]], In = P.slice(1).reverse().map(([r, y]) => [r * .95, y - .09]);
    b.lathe([...P, ...In, [.001, .88]].reverse(), 0, 8.4, 0, G, { axis: 'y', seg: 16, crease: 1.2 });
    for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; b.tube([[Math.cos(a) * 2.14, 8.3, Math.sin(a) * 2.14], [0, 1.2, 0]], .013, 0xd8d8d0, { seg: 3, n: 1 }); }
  }],
  /* the same canopy let go of: cloth in a low heap, folds running downwind */
  heap: [1, b => {
    const G = paint(0x8d9294, .05), L = 2.9, st = [];
    for (let i = 0; i <= 14; i++) {
      const z = (i / 7 - 1) * L * .985, e = Math.pow(1 - (z / L) ** 2, .55), w = (1.65 + .38 * Math.sin(2.1 * z + 1) + .2 * Math.sin(4.7 * z)) * e, cx = .28 * Math.sin(1.3 * z), pts = [];
      for (let k = 0; k <= 16; k++) { const u = k / 8 - 1, f = Math.abs(Math.sin(3.4 * u + .8 * Math.sin(1.4 * z) + .5)); pts.push([cx + u * w, e * Math.sqrt(1 - u * u * .98) * (.2 + .34 * f ** .8 + .1 * Math.sin(2.6 * z + 4 * u))]); }
      st.push({ at: z, pts: [...pts, [cx + w * .9, -.5], [cx - w * .9, -.5]] });
    }
    b.loft(st, 0, 0, 0, G, { crease: 1.2 });
  }],
  /* dummy rocket: scrap pipe, plywood fins, painted bands */
  dummy: [1, b => { shell(b, [[.001, 1.5], [.1, 1.2], [.11, 1.1], [.11, -1.4], [.001, -1.4]], paint(0x8a6a48), 10); cap(b, [[.001, 1.52], [.11, 1.18]], paint(0xc9552c)); for (const z of [.6, -.2, -1.0]) ring(b, z, .112, z ? 0xd8d2c0 : 0xc9552c, .09); cross(b, -1.38, .4, .1, .4, .5, 0xa8814f); }],
  /* one leg of a sling, a metre long and across; stretched to fit where it is drawn */
  strop: [1, b => b.cyl(.5, 1, 0, 0, 0, paint(0x1d1e1c, 0, .9), { rx: HP, seg: 6 })],
};

/* a body of revolution, a painted nose over it, a painted band, four fins, one fin from its [out, z] outline, a pair of swinging wings */
function shell(b, prof, col, seg = 12) { lat(b, prof, 0, 0, 0, col, { seg, crease: .9 }); }
function cap(b, prof, col) { lat(b, prof.map(([r, z]) => [r < .01 ? r : r + .012, z]), 0, 0, 0, col, { seg: 14, crease: 1.2 }); }
function ring(b, z, r, col, w = .035) { const h = r + Math.min(.012, r * .06); lat(b, [[r - .03, -w - .004], [h, -w], [h, w], [r - .03, w + .004]], 0, 0, z, col, { seg: 16, crease: .5 }); }
function plate(b, a, pts, col) { b.loft([-.018, .018].map(at => ({ at, pts: pts.map(q => [q[1], q[0]]) })), 0, 0, 0, col, { axis: 'x', rz: a, crease: .4 }); }
function cross(b, z, ch, r, sp, turn, col) { for (let i = 0; i < 4; i++) plate(b, (i + turn) * HP, [[r * .9, z], [r * .9, z + ch], [sp, z + ch * .55], [sp, z]], col); }
function swing(b, x, y, span, c, z, sw, col) { for (const [nm, s] of [['wingL', 1], ['wingR', -1]]) { b.part(nm, [s * x, y, z]); foil(b, [{ x: s * x * .6, y, z: z + c / 2, c, t: .1 }, { x: s * span, y, z: z + c / 2 - sw, c: c * .62, t: .1 }], col); b.part('body'); } }

const cache = new Map();
export function powersModel(id) {
  let m = cache.get(id); if (m) return m;
  const [k, fn] = POWERS[id], b = new MB(0x2e3236, k < .8 && k > .5 ? 1 : .15); fn(b); m = b.build();
  for (const p of m.parts) { p.geo.scale(k, k, k); p.geo.computeBoundingSphere(); p.pivot = p.pivot.map(v => v * k); }
  if (m.meta.exhaust) m.meta.exhaust = m.meta.exhaust.map(q => q.map(v => v * k));
  cache.set(id, m); return m;
}
