/* Airships for the Rust desktop game (rust/data/airships.json): the Russian Atlant-B armored bombardment
   airship and the Chinese high-altitude spy balloon. Exported by tools/rust-geo-entry.js; the browser
   game has no airships. Model frame: +z is the nose, y = 0 the centre of the envelope. */
import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';
import { F } from '../data.js';
import { prop, glow, fin, fus, spl, BLD } from './air.js';

const TAU = PI * 2;
const cache = new Map();

/* paints: [hex, team, camo, metal, emissive, rough] */
const RED = glow(0xff2a18);
const WHITE = [0xeeeeea, 0, 0, 0, 0, .7], WHITE2 = [0xd9d9d3, 0, 0, 0, 0, .74], CELL = [0x1d2c4a, 0, 0, .7, .05, .18], FRAME = [0xb8bcc0, 0, 0, .6, 0, .4];


/* superellipse arc w x (yt - yb) between section angles a0..a1 (0 = +X, HP = top), pushed out by d */
const arc = (w, yb, yt, e, a0, a1, d = 0, m = 8) => { const out = []; for (let i = 0; i <= m; i++) { const a = a0 + (a1 - a0) * i / m, c = Math.cos(a), s = Math.sin(a); out.push([Math.sign(c) * Math.abs(c) ** (2 / e) * (w / 2 + d), (yt + yb) / 2 + Math.sign(s) * Math.abs(s) ** (2 / e) * ((yt - yb) / 2 + d)]); } return out; };
/* closed strip over an arc: outer arc out, inner arc back */
const strip2 = (w, yb, yt, e, a0, a1, d, t) => arc(w, yb, yt, e, a0, a1, d + t).concat(arc(w, yb, yt, e, a0, a1, d).reverse());
/* five-point star in the [z, y] plane */
const star = (r, cz, cy) => { const p = []; for (let i = 0; i < 10; i++) { const a = HP + i * PI / 5, q = i % 2 ? r * .4 : r; p.push([cz + Math.cos(a) * q, cy + Math.sin(a) * q]); } return p; };
/* 7-segment numerals on a flank (plane x = const, reading toward +z on the right side) */
const SEG7 = { 0: 'abcdef', 1: 'bc', 2: 'abdeg', 3: 'abcdg', 4: 'bcfg', 5: 'acdfg', 6: 'acdefg', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg' };
function numerals(b, str, x, y, z, s, h, col) {
  const w = h * .52, t = h * .13, step = w + t * 2.2;
  [...str].forEach((ch, i) => {
    const cz = z + s * (i - (str.length - 1) / 2) * step * -1;
    const P = { a: [0, h / 2, w, t], g: [0, 0, w, t], d: [0, -h / 2, w, t], f: [-w / 2, h / 4, t, h / 2], b: [w / 2, h / 4, t, h / 2], e: [-w / 2, -h / 4, t, h / 2], c: [w / 2, -h / 4, t, h / 2] };
    for (const g of SEG7[ch] || '') { const [dz, dy, lz, ly] = P[g]; b.box(.03, ly, lz, x, y + dy, cz - s * dz, col); }
  });
}

/* Atlant-B: a 2030 military build of a large non-rigid airship. Streamlined envelope with nose battens and gore seams,
   countershaded belly, cruciform X tail with hinged control surfaces, an armoured streamlined gondola with a glazed
   flight deck, side vectoring ducted fans and a stern pusher (Zeppelin NT layout), a dorsal gun position and a bomb bay. */
function atlant(b) {
  const L = 19, R = 2.35, nz = L * .5;
  const ENV = [0x6a7075, 0, 0, .12, 0, .78], ENV2 = [0x4d5358, 0, 0, .12, 0, .8], SEAM = [0x585e63, 0, 0, .1, 0, .82], CAP = [0x8d9296, 0, 0, .7, 0, .35];
  const CAR = [0x50564f, 0, 0, .45, 0, .55], CAR2 = [0x3d423c, 0, 0, .5, 0, .5], FIN = [0x5d6368, 0, 0, .15, 0, .7], CTRL = [0x464c51, 0, 0, .15, 0, .72];
  const WHITEP = [0xe6e6e0, 0, 0, .05, 0, .6], STAR = [0xc4221a, 0, 0, .05, 0, .55], STARB = [0xf2f2ec, 0, 0, .05, 0, .55];
  /* envelope radius at u (0 nose .. 1 tail): elliptic bow to the maximum at 38%, then a long parabolic run aft */
  const rAt = u => u < .38 ? R * Math.sqrt(Math.max(0, 1 - ((.38 - u) / .38) ** 2)) : R * Math.max(.06, 1 - ((u - .38) / .62) ** 2) ** .78;
  const zAt = u => nz - u * L;
  const prof = [[.001, nz + .02]]; for (let i = 1; i <= 44; i++) { const u = (i / 44) ** 1.15 * .985; prof.push([rAt(u), zAt(u)]); } prof.push([.001, zAt(.985) - .02]);
  b.lathe(prof.slice().reverse(), 0, 0, 0, ENV, { seg: 36, crease: 1.2 });
  /* countershaded belly: a darker skin over the lower third */
  const st = []; for (let i = 1; i < 30; i++) { const u = .03 + i / 30 * .9, r = rAt(u); st.push({ at: zAt(u), pts: strip2(2 * r, -r, r, 2, PI * 1.22, PI * 1.78, .004, .006) }); }
  b.loft(st, 0, 0, 0, ENV2, { crease: 1.2 });
  /* gore seams running nose to tail, and the nose cone battens of the mooring cap */
  for (let k = 0; k < 16; k++) {
    const a = k * TAU / 16, pts = []; for (let i = 1; i < 24; i++) { const u = .02 + i / 24 * .95, r = rAt(u) + .012; pts.push([Math.cos(a) * r, Math.sin(a) * r, zAt(u)]); }
    b.tube(pts, .014, SEAM, { seg: 4, n: 46 });
  }
  for (let k = 0; k < 12; k++) {
    const a = k * TAU / 12, pts = []; for (const u of [.004, .02, .04, .065]) { const r = rAt(u) + .02; pts.push([Math.cos(a) * r, Math.sin(a) * r, zAt(u)]); }
    b.tube(pts, .035, CAP, { seg: 4, n: 8 });
  }
  b.lathe([[.28, nz - .08], [.2, nz], [.001, nz + .06]], 0, 0, 0, CAP, { seg: 16 });
  /* markings: red stars with white borders and a bort number on both flanks, a team band aft */
  b.sym(s => {
    const zs = zAt(.62), rs = rAt(.62);
    b.ext(star(.72, zs, .35), .05, s * (Math.sqrt(rs * rs - .35 * .35) - .01), 0, 0, STARB, { bevel: .005 });
    b.ext(star(.6, zs, .35), .05, s * (Math.sqrt(rs * rs - .35 * .35) + .015), 0, 0, STAR, { bevel: .005 });
    const zn = zAt(.33), rn = rAt(.33);
    numerals(b, '07', s * (Math.sqrt(rn * rn - .45 * .45) + .03), .1, zn, s, .9, WHITEP);
    const tb = []; for (const u of [.705, .73]) { const r = rAt(u); tb.push({ at: zAt(u), pts: strip2(2 * r, -r, r, 2, s > 0 ? -.55 : PI - .55, s > 0 ? .55 : PI + .55, .006, .01) }); }
    b.loft(tb, 0, 0, 0, 't', { crease: 1.2 });
  });
  /* cruciform X tail: thick airfoil fins with hinged rudders and elevators, team-colour tips and nav lights */
  const fz = zAt(.83);
  for (const [a, k] of [[PI / 4, 0], [PI * 3 / 4, 1], [-PI / 4, 2], [-PI * 3 / 4, 3]]) {
    const Rt = { y: .55, x: 0, z: fz + 1.5, c: 3.5, t: .14 }, Tp = { y: 3.15, x: 0, z: fz + .2, c: 2.0, t: .1 }, Tc = { y: 3.35, x: 0, z: fz + .05, c: 1.75, t: .09 };
    const o = { rz: a - HP };
    b.part('body');
    fin(b, [Rt, Tp], FIN, { ...o, r: [0, .72] }); fin(b, [Rt, Tp], CTRL, { ...o, r: [.74, 1] });
    fin(b, [Tp, Tc], 't', o);
    /* the Russian tricolour on the two upper fins */
    if (a > 0) [[.62, .74, WHITEP], [.5, .62, [0x1c48a8, 0, 0, .05, 0, .6]], [.38, .5, STAR]].forEach(([u0, u1, c]) => {
      const m = (A, B, t) => { const q = {}; for (const k in A) q[k] = A[k] + (B[k] - A[k]) * t; q.t += .012; return q; };
      fin(b, [m(Rt, Tp, u0), m(Rt, Tp, u1)], c, { ...o, r: [.18, .52] });
    });
    const tx = Math.cos(a) * 3.36, ty = Math.sin(a) * 3.36;
    b.sph(.07, tx, ty, fz + .05, k % 2 ? glow(0x20e050) : glow(0xff2a18), { seg: 6 });
  }
  /* stern pusher in a ring duct */
  const tz = zAt(.985);
  b.lathe([[.08, tz - .45], [.2, tz - .2], [.22, tz + .2], [.001, tz + .4]], 0, 0, 0, CAP, { seg: 14 });
  b.lathe([[.88, tz - .2], [.88, tz - .7], [.93, tz - .95], [1.0, tz - .8], [1.0, tz - .3], [.95, tz - .05], [.88, tz - .2]].reverse(), 0, 0, 0, CAR2, { seg: 28, crease: .9 });
  for (const a of [PI / 4, -PI / 4, PI * 3 / 4, -PI * 3 / 4]) b.box(.06, 1.0, .5, Math.cos(a) * .55, Math.sin(a) * .55, tz - .5, CAR2, { rz: a - HP });
  prop(b, 0, 0, tz - .55, .82, 5, .26, BLD, 'prop3');
  b.part('body');
  /* the gondola: an armoured streamlined car slung under the bow, glazed flight deck forward */
  const gy = -R - .38, rows = spl([[4.9, .16, -.15, .12, 2], [4.6, .95, -.5, .42, 2.2], [4.0, 1.5, -.72, .6, 2.6], [3.0, 1.7, -.8, .64, 2.9], [-.4, 1.7, -.8, .66, 2.9], [-1.8, 1.55, -.72, .66, 2.7], [-2.6, 1.1, -.48, .62, 2.4], [-3.0, .35, -.1, .5, 2]], 3);
  b.loft(rows.map(q => fus(q[0], q[1], q[2], q[3], q[4], 0, 24)), 0, gy, 0, CAR, { crease: 1.2 });
  const glass = rows.filter(q => q[0] > 3.25 && q[0] < 4.75);
  b.loft(glass.map(q => ({ at: q[0], pts: strip2(q[1], q[2], q[3], q[4], .05, PI - .05, .006, .008) })), 0, gy, 0, 'g', { crease: 1.2 });
  b.loft(glass.map(q => ({ at: q[0], pts: strip2(q[1], q[2], q[3], q[4], -.7, -.15, .006, .008) })), 0, gy, 0, 'g', { crease: 1.2 });
  b.loft(glass.map(q => ({ at: q[0], pts: strip2(q[1], q[2], q[3], q[4], PI + .15, PI + .7, .006, .008) })), 0, gy, 0, 'g', { crease: 1.2 });
  b.sym(s => {
    /* window strip, armour panel lines, boarding door, team stripe */
    for (let i = 0; i < 7; i++) b.box(.03, .2, .42, s * .85, gy + .24, 2.75 - i * .62, 'g', { rz: s * .12 });
    for (let i = 0; i < 6; i++) b.box(.02, .7, .02, s * .855, gy - .2, 2.9 - i * .9, CAR2);
    b.box(.03, .95, .7, s * .85, gy - .1, -1.4, CAR2);
    b.box(.03, .08, 5.6, s * .857, gy - .45, .3, 't');
    /* side vectoring ducted fans on outriggers aft of the car */
    const ex = s * 2.15, ey = gy + .05, ez = -1.1;
    b.part('body');
    b.box(1.3, .16, .55, s * 1.4, ey, ez, CAR2, { bevel: .04 });
    b.lathe([[.54, ez + .3], [.54, ez - .25], [.6, ez - .42], [.66, ez - .3], [.66, ez + .25], [.62, ez + .45], [.54, ez + .3]].reverse(), ex, ey, 0, CAR, { seg: 24, crease: .9 });
    b.lathe([[.001, ez - .34], [.1, ez - .3], [.15, ez - .1], [.13, ez + .28], [.001, ez + .36]], ex, ey, 0, CAR2, { seg: 12 });
    b.box(1.1, .05, .05, ex, ey, ez - .32, CAR2); b.box(.05, 1.1, .05, ex, ey, ez - .32, CAR2);
    prop(b, ex, ey, ez + .12, .52, 5, .2, BLD, s > 0 ? 'prop' : 'prop2');
    b.part('body');
    /* nav lights on the car */
    b.sph(.06, s * .8, gy + .5, 3.6, s > 0 ? glow(0x20e050) : glow(0xff2a18), { seg: 6 });
  });
  /* bomb bay: open doors and a stick of bombs on racks; sensor turret and searchlight under the nose */
  b.box(1.0, .06, 3.0, 0, gy - .78, .3, [0x111214, 0, 0, .2, 0, .9]);
  b.sym(s => b.box(.04, .55, 2.9, s * .55, gy - 1.0, .3, CAR2, { rz: s * .4 }));
  for (let i = 0; i < 4; i++) for (const x of [-.24, .24]) b.lathe([[.001, -.42], [.1, -.36], [.14, -.1], [.14, .22], [.08, .38], [.001, .44]], x, gy - .95, -.9 + i * .8, [0x3f4636, 0, 0, .3, 0, .6], { seg: 10 });
  b.cyl(.16, .12, 0, gy - .78, 3.9, CAR2, { seg: 10 }); b.sph(.21, 0, gy - .93, 3.9, CAR2, { seg: 12 }); b.cyl(.1, .03, 0, gy - .97, 4.09, 'g', { rx: HP, seg: 10 });
  b.cyl(.13, .08, .55, gy - .7, 3.3, glow(0xfff2c8), { rx: HP, seg: 10 });
  /* ventral 30 mm mount under the car tail */
  b.cyl(.34, .22, 0, gy - .86, -2.0, CAR2, { seg: 12 }); b.sym(s => b.cyl(.04, 1.0, s * .1, gy - .95, -1.4, 'm', { rx: HP, seg: 6 }));
  /* dorsal gun position: a faired cupola on the envelope crown with twin 30 mm cannon (turns to its target) */
  const dz = zAt(.24), dy = rAt(.24);
  b.loft([{ at: dz + 1.0, pts: arc(.2, dy - .1, dy + .02, 2, 0, TAU, 0, 16) }, { at: dz + .4, pts: arc(.9, dy - .2, dy + .28, 2.2, 0, TAU, 0, 16) }, { at: dz - .5, pts: arc(.9, dy - .25, dy + .28, 2.2, 0, TAU, 0, 16) }, { at: dz - 1.2, pts: arc(.2, dy - .2, dy + .02, 2, 0, TAU, 0, 16) }], 0, 0, 0, ENV2, { crease: 1.1 });
  b.part('turret', [0, dy + .3, dz]);
  b.cyl(.36, .16, 0, dy + .36, dz, CAR2, { seg: 14 });
  b.loft([{ at: dz - .35, pts: S.rr(.6, .3, .08, dy + .58) }, { at: dz + .3, pts: S.rr(.5, .26, .08, dy + .56) }], 0, 0, 0, CAR, { crease: .8 });
  b.sym(s => b.cyl(.035, 1.3, s * .1, dy + .58, dz + .9, 'm', { rx: HP, seg: 6 }));
  b.cyl(.06, .08, 0, dy + .75, dz + .15, 'g', { seg: 8 });
  b.part('body');
  /* anti-collision beacons and whip antennas */
  b.sph(.09, 0, rAt(.5) + .03, zAt(.5), glow(0xff2a18), { seg: 6 }); b.sph(.09, 0, -rAt(.6) - .03, zAt(.6), glow(0xff2a18), { seg: 6 });
  b.cyl(.012, .9, .3, gy - .95, 1.5, 'm', { seg: 4 }); b.cyl(.012, .6, -.3, gy - .9, 2.2, 'm', { seg: 4 });
  b.meta.muzzle = [0, gy - 1.0, .3]; b.meta.mh = R + .6;
}

function balloon(b) {
  const R = 3.3;
  /* the envelope: a slightly squat sphere with gore seams and a crown valve */
  b.sph(R, 0, 0, 0, WHITE, { seg: 28 });
  for (let i = 0; i < 12; i++) b.torus(R * 1.002, .035, 0, 0, 0, WHITE2, { seg: 32, ry: i * PI / 12 });
  b.cyl(.38, .14, 0, R * .99, 0, FRAME, { seg: 12 });
  b.cyl(.6, .18, 0, -R * .97, 0, WHITE2, { seg: 14 });
  /* load lines down to the payload */
  const py = -R - 3.6, ring = [], K = 1.5;
  for (let i = 0; i < 8; i++) { const a = i * TAU / 8; ring.push([Math.cos(a) * R * .66, -R * .7, Math.sin(a) * R * .66]); }
  for (const [x, y, z] of ring) b.tube([[x, y, z], [x * .45, (y + py) / 2, z * .45], [x * .15, py + .75, z * .15]], .025, 'k', { seg: 4, n: 4 });
  b.cyl(.04, 1.6, 0, -R - 1.0, 0, 'k', { seg: 4 });
  /* payload truss: box frame, antennas, radar dome, and solar wings */
  b.box(1.0 * K, .9 * K, 1.0 * K, 0, py, 0, FRAME, { bevel: .03 });
  b.box(.8 * K, .6 * K, .8 * K, 0, py - .05, 0, [0x3c4046, 0, 0, .5, 0, .5]);
  b.box(.84 * K, .14, .84 * K, 0, py + .36 * K, 0, 't');
  b.sph(.32 * K, 0, py - .7, 0, WHITE2, { seg: 12 });
  for (const [x, z, h] of [[.4, .4, 1.6], [-.4, .4, 1.1], [.4, -.4, 1.3], [-.4, -.4, 2.0]]) b.cyl(.025, h * K, x * K, py - .5 - h * K / 2, z * K, 'm', { seg: 4 });
  b.sym(s => {
    b.box(1.6, .06, .08, s * 1.4, py + .3, 0, FRAME);
    for (let i = 0; i < 2; i++) {
      const x = s * (2.1 + i * 2.05);
      b.box(2.0, .05, 2.6, x, py + .3, 0, CELL, { rz: s * .12 });
      b.box(2.02, .06, .06, x, py + .31, 1.31, FRAME, { rz: s * .12 }); b.box(2.02, .06, .06, x, py + .31, -1.31, FRAME, { rz: s * .12 });
    }
  });
  /* steering propeller and rudder at the back of the payload */
  b.cyl(.08, .9, 0, py, -1.1, FRAME, { rx: HP, seg: 6 });
  b.box(.05, 1.0, .7, 0, py, -1.9, WHITE2);
  prop(b, 0, py, -1.6, .65, 2, .16, FRAME);
  b.part('body');
  b.sph(.09, 0, py - 1.25, 0, RED, { seg: 6 });
  b.meta.mh = R;
}

const KINDS = { atlant, balloon };

export function airshipModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = F[def.f], b = new MB(f ? f.dark : 0x2e3236, 0);
  (KINDS[(def.mo || {}).type] || atlant)(b, def.f);
  m = b.build(); cache.set(def.id, m); return m;
}
