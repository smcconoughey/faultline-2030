import * as THREE from 'three';
import { toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js';
import { S } from '../kit.js';
import { HP } from '../util.js';
import { uvOf, LIKE } from '../skins.js';
/* the national kit whose texture this figure wears (its shape follows LIKE[kit]) */
let TK = null;

/* Infantry: a simple low-poly figure whose detail comes from the painted atlas in skins.js.
   Each piece is unwrapped by projecting the kit's front / back / side / top paintings onto it. */
const WH = [0xffffff, 0, 0, 0, 0, .88];
const last = b => b.parts.get(b.cur).at(-1);
const ring = (y, w, d, cz = 0, cx = 0) => ({ at: y, pts: S.sup(w, d, 2.7, cz, cx, 10) });
const HS = .84, oval = (y, w, d, cz = 0) => ({ at: 1.55 + (y - 1.55) * HS, pts: S.sup(w * HS, d * HS, 2, cz * HS, 0, 8) });
function skin(b, kit) {
  const g = last(b), p = g.attributes.position, uv = g.attributes.uv, pv = b.info[b.cur].pivot, P = [[], [], []];
  for (let i = 0; i < p.count; i += 3) {
    for (let k = 0; k < 3; k++) { P[k][0] = p.getX(i + k) + pv[0]; P[k][1] = p.getY(i + k) + pv[1]; P[k][2] = p.getZ(i + k) + pv[2]; }
    const ax = P[1][0] - P[0][0], ay = P[1][1] - P[0][1], az = P[1][2] - P[0][2], bx = P[2][0] - P[0][0], by = P[2][1] - P[0][1], bz = P[2][2] - P[0][2];
    let nx = ay * bz - az * by, ny = az * bx - ax * bz, nz = ax * by - ay * bx; const l = Math.hypot(nx, ny, nz) || 1; nx /= l; ny /= l; nz /= l;
    for (let k = 0; k < 3; k++) {
      const q = P[k], t = ny > .6 ? uvOf(TK || kit, 'top', (q[0] + .45) / .9, (q[2] + .55) / .9) : Math.abs(nz) >= Math.abs(nx) * .8 ? (nz >= 0 ? uvOf(TK || kit, 'front', (q[0] + .45) / .9, q[1] / 1.98) : uvOf(TK || kit, 'back', (.45 - q[0]) / .9, q[1] / 1.98)) : uvOf(TK || kit, 'side', (q[2] + .55) / .9, q[1] / 1.98);
      uv.setXY(i + k, t[0], t[1]);
    }
  }
}
const lofted = (b, kit, st) => { b.loft(st, 0, 0, 0, WH, { axis: 'y', crease: 1.1 }); skin(b, kit); };
const boxed = (b, kit, w, h, d, x, y, z) => { b.box(w, h, d, x, y, z, WH, { bevel: 0 }); skin(b, kit); };
function seg(b, kit, p, q, r0, r1, v0, v1) {
  const d = new THREE.Vector3(q[0] - p[0], q[1] - p[1], q[2] - p[2]), L = d.length(), g = new THREE.CylinderGeometry(r1, r0, L, 7, 1).toNonIndexed(), uv = g.attributes.uv;
  g.translate(0, L / 2, 0); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize())); g.translate(p[0], p[1], p[2]);
  for (let i = 0; i < uv.count; i++) { const t = uvOf(TK || kit, 'sleeve', uv.getX(i), v0 + (v1 - v0) * uv.getY(i)); uv.setXY(i, t[0], t[1]); }
  b._add(g, WH, 0, 0, 0, 1, 1, 1, { uv: true });
}
function arm(b, kit, a, c, d) { seg(b, kit, a, c, .07, .054, .98, .5); seg(b, kit, c, d, .054, .04, .5, .16); b.box(.06, .07, .095, d[0], d[1], d[2], WH, { bevel: 0 }); const u = last(b).attributes.uv, t = uvOf(TK || kit, 'sleeve', .5, .05); for (let i = 0; i < u.count; i++) u.setXY(i, t[0], t[1]); }
function rifle(b, kit, x, y, z0, carbine) {
  const L = .9, H = L * 100 / 320, yb = y - H * .6, pos = [], uv = [];
  for (const s of [-1, 1]) { const C = [[z0, yb, 0, 0], [z0 + L, yb, 1, 0], [z0 + L, yb + H, 1, 1], [z0, yb + H, 0, 1]]; for (const i of s > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]) { pos.push(x + s * .026, C[i][1], C[i][0]); const t = uvOf(TK || kit, 'gun', C[i][2], C[i][3]); uv.push(t[0], t[1]); } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2)); g.computeVertexNormals(); b._add(g, WH, 0, 0, 0, 1, 1, 1, { uv: true });
  if (carbine) { b.box(.05, .06, .44, x, y - .005, z0 + .37, [0x1e1f21, 0, 0, .4, 0, .5], { bevel: 0 }); b.box(.045, .045, .1, x, y + .005, z0 + .65, [0x2c2e31, 0, 0, .5, 0, .45], { bevel: 0 }); b.meta.muzzle = [x, y, z0 + .7]; return; }
  b.box(.05, .06, .5, x, y - .005, z0 + .4, [0x1e1f21, 0, 0, .4, 0, .5], { bevel: 0 }); b.box(.03, .03, .36, x, y + .005, z0 + .71, [0x1e1f21, 0, 0, .5, 0, .45], { bevel: 0 });
  b.meta.muzzle = [x, y, z0 + L];
}
const M4 = (x, y, z, rx = 0, ry = 0, rz = 0) => new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion().setFromEuler(new THREE.Euler(rx, ry, rz, 'YXZ')), new THREE.Vector3(1, 1, 1));
const about = (p, rx, ry = 0, rz = 0) => M4(p[0], p[1], p[2], rx, ry, rz).multiply(M4(-p[0], -p[1], -p[2]));
/* pieces made by fn() are built and painted where the atlas shows them, then carried to where they are worn */
const moved = (b, m, fn) => { const l = b.parts.get(b.cur), n = l.length; fn(); for (let i = n; i < l.length; i++) l[i].applyMatrix4(m); };
function rod(b, p, q, r, col, n = 4, r1 = r) {
  const d = new THREE.Vector3(q[0] - p[0], q[1] - p[1], q[2] - p[2]), L = d.length(), g = new THREE.CylinderGeometry(r1, r, L, n, 1, true).toNonIndexed(); g.deleteAttribute('uv');
  g.translate(0, L / 2, 0); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize())); g.translate(p[0], p[1], p[2]); b._add(g, col, 0, 0, 0, 1, 1, 1);
}
/* Deep stances (crouch, kneel). The straight, painted leg is folded at hip (y .9), knee (.5) and ankle (.17): `th` swings the thigh (negative lifts the
   knee forward), `kn` flexes the knee, `ft` is the pitch the foot ends up with; the leg then turns out by `yaw`, splays by `lat` and hangs from `hip`. */
const ik = (z, y) => { const L1 = .4, L2 = .33, d = Math.min(Math.hypot(z, y), L1 + L2 - .002), kn = Math.PI - Math.acos((L1 * L1 + L2 * L2 - d * d) / (2 * L1 * L2)); return [Math.atan2(-z, -y) - Math.acos((L1 * L1 + d * d - L2 * L2) / (2 * L1 * d)), kn]; };
function flex(b, name, x, hip, [th, kn, ft, yaw, lat], G) {
  const pv = b.info[name].pivot, cy = Math.cos(yaw), sy = Math.sin(yaw), v = new THREE.Vector3(), mit = Math.min(1.15, 1 / Math.cos(kn / 2));
  const rot = (p, jy, a) => { const dy = p[1] - jy, c = Math.cos(a), sn = Math.sin(a), z = p[2]; p[1] = jy + dy * c - z * sn; p[2] = dy * sn + z * c; };
  for (const g of b.parts.get(name)) {
    const P = g.attributes.position;
    for (let i = 0; i < P.count; i++) {
      const p = [P.getX(i) + pv[0] - x, P.getY(i) + pv[1], P.getZ(i) + pv[2]], y = p[1];
      if (y < .2) rot(p, .17, ft - th - kn);
      if (y < .47) rot(p, .5, kn); else if (y < .53) { p[2] *= mit; rot(p, .5, kn / 2); }
      if (y > .9) { p[0] *= .7; p[2] *= .7; } else rot(p, .9, th);   /* the top ring stays tucked in the pelvis */
      v.set(hip[0] + p[0] * cy + p[2] * sy + lat * (.9 - p[1]), hip[1] + p[1] - .9, hip[2] + p[2] * cy - p[0] * sy).applyMatrix4(G); P.setXYZ(i, v.x - pv[0], v.y - pv[1], v.z - pv[2]);
    }
    toCreasedNormals(g, 1.1);
  }
}
export function infantry(b, o) {
  TK = LIKE[o.kit] ? o.kit : null;
  const kit = TK ? LIKE[TK] : o.kit in { ranger: 1, conscript: 1, militia: 1, worker: 1, engineer: 1, hacker: 1, saboteur: 1 } ? o.kit : 'ranger', eng = kit === 'engineer', hk = kit === 'hacker', sab = kit === 'saboteur', mortar = (kit === 'militia' || TK === 'kpa') && !!o.mortar, med = !!o.medic, snp = !!o.sniper;
  const armed = !o.launcher && kit !== 'worker' && !med, tw = kit === 'worker' || hk || mortar || med ? 0 : sab ? -.25 : o.launcher ? .22 : .38, sw = sab ? .225 : .255;
  /* the saboteur stalks in a crouch, the mortar man kneels beside his tube: hip height, forward lean, where the figure stands, and each leg's fold */
  const deep = mortar ? { hy: .5, lean: .2, G: M4(-.2, 0, -.06, 0, .35), leg: { [-1]: [...ik(.36, -.33), 0, -.3, -.03], 1: [.12, 1.62, 1.74, .1, .04] } }
    : sab ? { hy: .76, lean: .36, G: M4(0, 0, -.08), leg: { [-1]: [...ik(.25, -.59), 0, -.22, -.09], 1: [...ik(-.2, -.56), .2, .15, .09] } } : null;
  /* legs: feet apart, lead foot forward, knees slightly bent; thigh, calf and ankle taper */
  for (const s of [-1, 1]) {
    const x = s * .13, px = s * .115, fz = tw ? (s < 0 ? .1 : -.08) : hk ? (s < 0 ? .07 : -.05) : 0, fx = s * (tw ? .2 : hk ? .19 : .15), kx = (px + fx) / 2, kz = fz * .5 + (tw ? .05 : hk ? .04 : .015), name = s < 0 ? 'legL' : 'legR';
    b.part(name, deep ? new THREE.Vector3(px, deep.hy, 0).applyMatrix4(deep.G).toArray() : [px, .88, 0]);
    lofted(b, kit, [ring(.92, .22, .25, 0, x), ring(.72, .2, .22, 0, x), ring(.5, .155, .17, 0, x), ring(.36, .16, .19, -.015, x), ring(.17, .115, .13, 0, x)]);
    lofted(b, kit, [ring(.19, .13, .15, 0, x), ring(.1, .145, .24, .035, x), ring(0, .155, .29, .05, x)]);
    /* kneepads: the engineer's are rounded shells, a folded knee keeps only the painted pad */
    if (eng) lofted(b, kit, [ring(.41, .13, .1, .06, x), ring(.46, .17, .15, .05, x), ring(.54, .17, .15, .05, x), ring(.59, .13, .1, .06, x)]); else if (!hk && !sab && !deep) boxed(b, kit, .14, .15, .045, x, .5, .095);
    if (deep) { flex(b, name, x, [px, deep.hy, 0], deep.leg[s], deep.G); continue; }
    /* painted in a straight pose, then bent into the stance */
    const KY = [[0, fx - x, fz], [.17, fx - x, fz], [.5, kx - x, kz], [.92, px - x, 0], [9, px - x, 0]];
    for (const g of b.parts.get(name)) { const p = g.attributes.position; for (let i = 0; i < p.count; i++) { const y = p.getY(i) + .88; let k = 1; while (y > KY[k][0]) k++; const a = KY[k - 1], c = KY[k], t = Math.min(1, Math.max(0, (y - a[0]) / (c[0] - a[0]))); p.setXYZ(i, p.getX(i) + a[1] + (c[1] - a[1]) * t, p.getY(i), p.getZ(i) + a[2] + (c[2] - a[2]) * t); } g.computeVertexNormals(); }
  }
  b.part('body'); const B = b.parts.get('body'), lean = hk ? .03 : tw ? .05 : .01, T = (y, w, d, z = 0) => ring(y, w, d, z + (y - .86) * lean / .6);
  if (sab) {
    /* narrow shoulders, and the jacket's hem hanging loose over the hips instead of a belt */
    lofted(b, kit, [T(.86, .36, .23), T(1.0, .33, .21), T(1.22, .41, .24), T(1.43, .45, .22), T(1.51, .28, .19), T(1.57, .14, .14)]);
    lofted(b, kit, [T(.8, .42, .28), T(.9, .41, .27), T(1.03, .37, .235)]);
  } else {
    lofted(b, kit, [T(.86, .4, .25), T(1.0, .35, .22), T(1.22, .46, .27), T(1.43, .5, .25), T(1.51, .3, .2), T(1.57, .14, .14)]);
    boxed(b, kit, .41, .08, .27, 0, .905, 0);
  }
  if (hk) {
    /* loose blouse; manpack radio with its whip and a stub antenna */
    lofted(b, kit, [T(.98, .39, .25), T(1.24, .49, .29), T(1.45, .51, .27)]); boxed(b, kit, .32, .44, .17, 0, 1.2, -.215);
    b.cyl(.022, .08, .1, 1.46, -.215, 'k', { seg: 5 }); b.cyl(.011, 1.2, .1, 2.09, -.26, 'k', { seg: 4, rt: .45, rx: -.075 }); b.cyl(.014, .2, -.1, 1.52, -.215, 'k', { seg: 4 });
  }
  else if (kit === 'militia') { lofted(b, kit, [T(1.05, .44, .29), T(1.2, .5, .31)]); for (let i = 0; i < 4; i++) boxed(b, kit, .095, .24, .055, -.2 + i * .133, 1.1, .17 + lean * .4); }
  else if (!sab) { lofted(b, kit, [T(.98, .4, .27), T(1.24, .52, .33), T(1.45, .53, .3)]); if (kit !== 'worker') for (let i = -1; i <= 1; i++) boxed(b, kit, .115, .19, .055, i * .135, 1.09, .175 + lean * .4); }
  if (kit === 'ranger') lofted(b, kit, [T(.98, .34, .21, -.25), T(1.25, .38, .25, -.26), T(1.48, .34, .19, -.24)]);
  if (eng) {
    /* tool pack, bigger than the rifleman's; a folded entrenching tool and a coil of det-cord strapped to its back */
    lofted(b, kit, [T(.96, .31, .2, -.25), T(1.07, .4, .3, -.28), T(1.33, .41, .31, -.285), T(1.51, .32, .21, -.255)]);
    const st = [0x3d4042, 0, 0, .6, 0, .4]; b.box(.14, .14, .02, -.06, 1.27, -.418, st, { bevel: 0 }); b.box(.099, .099, .02, -.06, 1.2, -.418, st, { bevel: 0, rz: Math.PI / 4 }); b.box(.036, .26, .028, -.06, 1.3, -.436, [0x151617, 0, 0, .3, 0, .6], { bevel: 0 });
    b.lathe([[.04, -.02], [.078, -.02], [.078, .02], [.04, .02], [.04, -.02]], .1, 1.19, -.425, [0xe87a1a, 0, 0, 0, 0, .7], { seg: 8, crease: .5 });
  }
  /* shoulders turn away from the weapon while the head and the gun stay on the target */
  const rot = new THREE.Matrix4().makeRotationY(tw); for (const g of B) g.applyMatrix4(rot);
  const hz = lean * 1.3, n0 = B.length;
  b.loft([oval(1.555, .13, .13), oval(1.62, .21, .22), oval(1.7, .236, .26), oval(1.78, .22, .25), oval(1.85, .13, .15)], 0, 0, 0, WH, { axis: 'y', crease: 1.3 }); skin(b, kit);
  if (hk) {
    /* soft patrol cap with a short peak, headset over it, boom mic */
    b.loft([oval(1.74, .285, .31, -.01), oval(1.8, .29, .315, -.01), oval(1.875, .275, .3, -.012)], 0, 0, 0, WH, { axis: 'y', crease: 1.3 }); skin(b, kit);
    const hs = [0x17181a, 0, 0, .2, 0, .5]; b.box(.21, .018, .11, 0, 1.712, .155, [0x4f6040, 0, 0, 0, 0, .8], { bevel: 0, rx: .12 });
    for (const s of [-1, 1]) { b.box(.04, .09, .08, s * .116, 1.685, -.005, hs, { bevel: 0 }); rod(b, [s * .128, 1.72, -.008], [s * .112, 1.805, -.008], .012, hs, 3); rod(b, [s * .112, 1.805, -.008], [s * .055, 1.836, -.008], .012, hs, 3); }
    rod(b, [-.055, 1.836, -.008], [.055, 1.836, -.008], .012, hs, 3); rod(b, [.125, 1.665, .03], [.055, 1.625, .118], .008, hs, 3);
  } else if (sab) {
    /* hood: wider than the head and set back, so the face shows in its opening */
    b.loft([[1.46, .43, .36, -.04], [1.57, .345, .33, -.04], [1.7, .325, .33, -.06], [1.8, .315, .37, -.04], [1.88, .25, .31, -.07], [1.925, .1, .15, -.1]].map(q => oval(...q)), 0, 0, 0, WH, { axis: 'y', crease: 1.3 }); skin(b, kit);
  } else { b.loft([oval(1.735, .31, .34, -.012), oval(1.8, .316, .346, -.012), oval(1.88, .24, .27, -.012), oval(1.932, .08, .09, -.012)], 0, 0, 0, WH, { axis: 'y', crease: 1.3 }); skin(b, kit); }
  if (eng) boxed(b, kit, .2, .055, .05, 0, 1.791, .125);
  if (kit === 'militia') lofted(b, kit, [ring(1.5, .3, .28), ring(1.56, .32, .3), ring(1.63, .27, .27)]);
  if (kit === 'worker') b.box(.22, .02, .11, 0, 1.718, .16, [0xe8b820, 0, 0, 0, 0, .45], { bevel: 0 });
  for (let i = n0; i < B.length; i++) B[i].translate(0, 0, hz);
  if (hk) { const m = about([0, 1.56, hz], .2); for (let i = n0; i < B.length; i++) B[i].applyMatrix4(m); }
  /* a deep stance drops and tips the whole upper body; the head stays up */
  let PW = p => p;
  if (deep) { const M = deep.G.clone().multiply(M4(0, deep.hy, 0, deep.lean)).multiply(M4(0, -.9, 0)), Mh = M.clone().multiply(about([0, 1.55, hz], -deep.lean * .75)); B.forEach((g, i) => g.applyMatrix4(i < n0 ? M : Mh)); PW = p => new THREE.Vector3(p[0], p[1], p[2]).applyMatrix4(M).toArray(); }
  const SH = s => PW([s * sw * Math.cos(tw), 1.43, -s * sw * Math.sin(tw) + lean * .9]);
  if (o.launcher) {
    arm(b, kit, SH(1), [.38, 1.3, .14], [.3, 1.5, .3]); arm(b, kit, SH(-1), [-.18, 1.26, .22], [.2, 1.44, .44]);
    if (o.launcher === 1) {
      const lc = kit === 'ranger' ? 0x4a5340 : 0x3c4634;
      b.lathe([[.001, -.62], [.12, -.6], [.12, -.44], [.075, -.42], [.075, .42], [.13, .44], [.13, .66], [.001, .68]], .3, 1.64, .08, lc, { seg: 10, crease: .5 });
      b.box(.16, .2, .26, .3, 1.5, .34, 'k'); b.cyl(.04, .05, .3, 1.5, .49, 'g', { rx: HP, seg: 6 }); b.box(.03, .12, .05, .3, 1.48, .12, 'k'); b.meta.muzzle = [.3, 1.64, .8];
    } else {
      b.lathe([[.085, -.78], [.05, -.6], [.04, -.56], [.04, .46], [.05, .48]], .3, 1.62, 0, 0x4a3524, { seg: 8, crease: .5 }); b.box(.08, .09, .3, .3, 1.63, -.12, 0x7a5430);
      b.lathe([[.04, .46], [.1, .62], [.11, .74], [.07, .9], [.02, 1.0], [.001, 1.04]], .3, 1.62, 0, 0x5a6646, { seg: 8, crease: 1 }); b.box(.03, .13, .04, .3, 1.5, .2, 'k'); b.box(.03, .1, .04, .3, 1.52, .0, 'k');
      for (const dx of [-.1, .1]) b.lathe([[.03, 0], [.03, .3], [.07, .42], [.02, .56]], dx, 1.3, -.2, 0x5a6646, { axis: 'y', seg: 6 }); b.meta.muzzle = [.3, 1.62, 1.05];
    }
  } else if (mortar) {
    /* 82 mm mortar on the weapon side: baseplate by the knee, tube on its bipod, two bombs laid out and a third going into the muzzle */
    const W = (x, y, z) => new THREE.Vector3(x, y, z).applyMatrix4(deep.G).toArray(), bx = .25, bz = .08, el = 1.2, ax = [0, Math.sin(el), Math.cos(el)], at = t => [bx, .05 + ax[1] * t, bz + ax[2] * t];
    const tc = [0x3c4634, 0, 0, .35, 0, .5], bomb = (x, y, z, rx, ry) => { const q = { seg: 5, rx, ry, crease: .9 }; b.lathe([[.012, -.15], [.012, -.05], [.042, 0], [.042, .07], [.02, .14]], x, y, z, [0x55603c, 0, 0, .2, 0, .5], q); b.lathe([[.02, .14], [.001, .185]], x, y, z, [0xb89a48, 0, 0, .7, 0, .35], q); moved(b, M4(x, y, z, rx, ry), () => b.box(.056, .056, .04, 0, 0, -.13, [0x2e302b, 0, 0, .5, 0, .5], { bevel: 0 })); };
    b.lathe([[.03, 0], [.052, .05], [.052, 1.0], [.064, 1.01], [.064, 1.06], [.04, 1.06], [.001, .98]], bx, .05, bz, tc, { seg: 8, rx: -el, crease: .6 });
    b.cyl(.21, .04, bx, .025, bz - .03, [0x454a3e, 0, 0, .4, 0, .55], { seg: 8, rx: .1 }); b.box(.1, .07, .1, bx, .07, bz, 'm', { bevel: 0, rx: -el });
    const c = at(.66); b.box(.1, .075, .1, c[0], c[1], c[2], 'm', { bevel: 0, rx: -el }); b.box(.05, .09, .05, c[0] - .075, c[1] + .05, c[2], 'k', { bevel: 0, rx: -el });
    for (const s of [-1, 1]) rod(b, [c[0] + s * .03, c[1], c[2]], [bx + s * .23, 0, bz + .56], .016, 'm', 4); rod(b, [bx - .13, .3, bz + .425], [bx + .13, .3, bz + .425], .01, 'm', 3);
    bomb(.5, .045, -.3, 0, .5); bomb(.6, .045, -.2, 0, .32);
    const m = at(1.23), hd = [m[0] - .05, m[1] - .01, m[2] - .03]; bomb(m[0], m[1], m[2], -el, 0);
    arm(b, kit, SH(1), [(SH(1)[0] + hd[0]) / 2 + .1, (SH(1)[1] + hd[1]) / 2 - .13, (SH(1)[2] + hd[2]) / 2 - .02], hd); arm(b, kit, SH(-1), W(-.36, .82, .2), W(-.2, .66, .4));
    b.meta.muzzle = at(1.06);
  } else if (hk) {
    /* ruggedised tablet in both hands, screen tipped up to his face; the pulse leaves from its top edge */
    const tm = M4(0, 1.11, .36, -.75), sc = [[.15, -.1, 0, 0], [-.15, -.1, 1, 0], [-.15, .1, 1, 1], [.15, .1, 0, 1]], pos = [], uv = [];
    b.box(.34, .026, .25, 0, 1.11, .36, [0x2b2e2c, 0, 0, .3, 0, .55], { bevel: 0, rx: -.75 }); for (const s of [-1, 1]) b.box(.034, .04, .27, s * .176, 1.11, .36, [0x4a5540, 0, 0, 0, 0, .8], { bevel: 0, rx: -.75 });
    for (const i of [0, 1, 2, 0, 2, 3]) { const v = new THREE.Vector3(sc[i][0], .0145, sc[i][1]).applyMatrix4(tm), t = uvOf(TK || kit, 'gun', sc[i][2] * .465, sc[i][3]); pos.push(v.x, v.y, v.z); uv.push(t[0], t[1]); }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2)); g.computeVertexNormals(); b._add(g, [0xffffff, 0, 0, 0, .45, .3], 0, 0, 0, 1, 1, 1, { uv: true });
    arm(b, kit, SH(1), [.32, 1.13, .1], [.2, 1.1, .34]); arm(b, kit, SH(-1), [-.32, 1.13, .1], [-.2, 1.1, .34]);
    b.meta.muzzle = [0, 1.2, .46];
  } else if (sab) {
    /* suppressed pistol pushed out low in the lead hand, the other steadying the satchel charge at the hip */
    const a = SH(1), c = SH(-1), dk = [0x1b1c1e, 0, 0, .5, 0, .45];
    arm(b, kit, a, [a[0] + .07, a[1] - .2, a[2] + .13], [.2, a[1] - .15, a[2] + .37]); arm(b, kit, c, [c[0] - .1, c[1] - .2, c[2] - .14], [-.33, .82, -.02]);
    const hx = .2, hy = a[1] - .15, hz2 = a[2] + .37; b.box(.032, .05, .18, hx, hy + .05, hz2 + .06, dk, { bevel: 0 }); b.box(.03, .1, .045, hx, hy, hz2 + .005, dk, { bevel: 0, rx: .2 }); b.cyl(.021, .15, hx, hy + .053, hz2 + .22, 'k', { seg: 5, rx: HP });
    moved(b, M4(-.3, .66, -.07, 0, .15, .1).multiply(M4(-.38, -.81, .39)), () => boxed(b, kit, .1, .24, .26, .38, .81, -.39));
    b.meta.muzzle = [hx, hy + .053, hz2 + .3];
  } else if (armed && eng) { arm(b, kit, SH(1), [.3, 1.17, -.06], [.15, 1.2, .16]); arm(b, kit, SH(-1), [-.2, 1.19, .2], [.1, 1.2, .38]); rifle(b, kit, .13, 1.25, -.16, 1); }
  else if (armed && snp) {
    /* bolt rifle: the painted stock and receiver, a long free-floated barrel, a big scope on rings and a folded bipod */
    arm(b, kit, SH(1), [.3, 1.17, -.06], [.15, 1.22, .16]); arm(b, kit, SH(-1), [-.2, 1.2, .3], [.1, 1.21, .56]); rifle(b, kit, .13, 1.25, -.16);
    const z0 = -.16, x = .13, dk = [0x1c1d1f, 0, 0, .55, 0, .4];
    b.cyl(.016, .42, x, 1.255, z0 + 1.1, dk, { seg: 6, rx: HP }); b.cyl(.024, .08, x, 1.255, z0 + 1.32, dk, { seg: 6, rx: HP });
    b.cyl(.034, .34, x, 1.41, z0 + .42, dk, { seg: 8, rx: HP }); b.cyl(.046, .08, x, 1.41, z0 + .62, dk, { seg: 8, rx: HP }); b.cyl(.042, .06, x, 1.41, z0 + .24, dk, { seg: 8, rx: HP });
    for (const dz of [.34, .5]) b.box(.03, .06, .03, x, 1.37, z0 + dz, dk, { bevel: 0 });
    for (const s of [-1, 1]) rod(b, [x + s * .02, 1.22, z0 + .9], [x + s * .04, 1.2, z0 + 1.18], .008, 'm', 3);
    b.meta.muzzle = [x, 1.255, z0 + 1.36];
  }
  else if (armed) { arm(b, kit, SH(1), [.3, 1.17, -.06], [.15, 1.2, .16]); arm(b, kit, SH(-1), [-.2, 1.2, .3], [.1, 1.2, .52]); rifle(b, kit, .13, 1.25, -.16); }
  else if (med) {
    /* aid bag carried in the lead hand, the other hand waving the wounded in; a medical pack with a red cross on the back */
    const W = [0xdcd8cc, 0, 0, 0, 0, .8], RD = [0xc4241c, 0, 0, 0, 0, .7];
    arm(b, kit, SH(1), [.32, 1.12, .02], [.33, .9, .08]); arm(b, kit, SH(-1), [-.34, 1.2, .14], [-.26, 1.34, .34]);
    b.rbox(.15, .22, .34, .34, .76, .08, [0x5a6248, 0, .6, 0, 0, .85], { r: .03, rough: .85 }); b.tube([[.34, .87, -.03], [.34, .93, .08], [.34, .87, .19]], .012, 'k', { seg: 4 });
    for (const fx of [.262, .418]) { b.box(.006, .15, .15, fx, .77, .08, W, { bevel: 0 }); b.box(.01, .11, .036, fx, .77, .08, RD, { bevel: 0 }); b.box(.01, .036, .11, fx, .77, .08, RD, { bevel: 0 }); }
    b.rbox(.32, .36, .15, 0, 1.2, -.25 + lean * .5, [0x5f6650, 0, .6, 0, 0, .85], { r: .04, rough: .85 });
    b.box(.13, .13, .01, 0, 1.24, -.33 + lean * .5, W, { bevel: 0 }); b.box(.1, .034, .012, 0, 1.24, -.333 + lean * .5, RD, { bevel: 0 }); b.box(.034, .1, .012, 0, 1.24, -.333 + lean * .5, RD, { bevel: 0 });
    b.meta.muzzle = [-.26, 1.34, .4];
  }
  else {
    arm(b, kit, SH(1), [.33, 1.2, 0], [.32, .98, .1]); arm(b, kit, SH(-1), [-.34, 1.24, .1], [-.3, 1.38, .22]);
    b.rbox(.16, .2, .36, .33, .78, .11, 0xb03a2a, { r: .03, rough: .5 }); b.tube([[.33, .88, -.02], [.33, .95, .11], [.33, .88, .24]], .012, 'm', { seg: 4 });
    b.cyl(.018, 1.3, -.3, 1.3, .0, 0x8a6a40, { rx: -.45, seg: 5 }); b.box(.19, .03, .24, -.3, 1.86, -.33, 's', { rx: -.45 });
  }
  b.meta.mh = mortar ? 1.6 : sab ? 1.8 : 2; b.meta.inf = true;
}
