import * as THREE from 'three';
import { S } from '../kit.js';
import { HP } from '../util.js';
import { uvOf } from '../skins.js';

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
      const q = P[k], t = ny > .6 ? uvOf(kit, 'top', (q[0] + .45) / .9, (q[2] + .55) / .9) : Math.abs(nz) >= Math.abs(nx) * .8 ? (nz >= 0 ? uvOf(kit, 'front', (q[0] + .45) / .9, q[1] / 1.98) : uvOf(kit, 'back', (.45 - q[0]) / .9, q[1] / 1.98)) : uvOf(kit, 'side', (q[2] + .55) / .9, q[1] / 1.98);
      uv.setXY(i + k, t[0], t[1]);
    }
  }
}
const lofted = (b, kit, st) => { b.loft(st, 0, 0, 0, WH, { axis: 'y', crease: 1.1 }); skin(b, kit); };
const boxed = (b, kit, w, h, d, x, y, z) => { b.box(w, h, d, x, y, z, WH, { bevel: 0 }); skin(b, kit); };
function seg(b, kit, p, q, r0, r1, v0, v1) {
  const d = new THREE.Vector3(q[0] - p[0], q[1] - p[1], q[2] - p[2]), L = d.length(), g = new THREE.CylinderGeometry(r1, r0, L, 7, 1).toNonIndexed(), uv = g.attributes.uv;
  g.translate(0, L / 2, 0); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize())); g.translate(p[0], p[1], p[2]);
  for (let i = 0; i < uv.count; i++) { const t = uvOf(kit, 'sleeve', uv.getX(i), v0 + (v1 - v0) * uv.getY(i)); uv.setXY(i, t[0], t[1]); }
  b._add(g, WH, 0, 0, 0, 1, 1, 1, { uv: true });
}
function arm(b, kit, a, c, d) { seg(b, kit, a, c, .07, .054, .98, .5); seg(b, kit, c, d, .054, .04, .5, .16); b.box(.06, .07, .095, d[0], d[1], d[2], WH, { bevel: 0 }); const u = last(b).attributes.uv, t = uvOf(kit, 'sleeve', .5, .05); for (let i = 0; i < u.count; i++) u.setXY(i, t[0], t[1]); }
function rifle(b, kit, x, y, z0) {
  const L = .9, H = L * 100 / 320, yb = y - H * .6, pos = [], uv = [];
  for (const s of [-1, 1]) { const C = [[z0, yb, 0, 0], [z0 + L, yb, 1, 0], [z0 + L, yb + H, 1, 1], [z0, yb + H, 0, 1]]; for (const i of s > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]) { pos.push(x + s * .026, C[i][1], C[i][0]); const t = uvOf(kit, 'gun', C[i][2], C[i][3]); uv.push(t[0], t[1]); } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2)); g.computeVertexNormals(); b._add(g, WH, 0, 0, 0, 1, 1, 1, { uv: true });
  b.box(.05, .06, .5, x, y - .005, z0 + .4, [0x1e1f21, 0, 0, .4, 0, .5], { bevel: 0 }); b.box(.03, .03, .36, x, y + .005, z0 + .71, [0x1e1f21, 0, 0, .5, 0, .45], { bevel: 0 });
  b.meta.muzzle = [x, y, z0 + L];
}
export function infantry(b, o) {
  const kit = o.kit in { ranger: 1, conscript: 1, militia: 1, worker: 1 } ? o.kit : 'ranger', armed = !o.launcher && kit !== 'worker', tw = kit === 'worker' ? 0 : o.launcher ? .22 : .38;
  /* legs: feet apart, lead foot forward, knees slightly bent; thigh, calf and ankle taper */
  for (const s of [-1, 1]) {
    const x = s * .13, px = s * .115, fz = tw ? (s < 0 ? .1 : -.08) : 0, fx = s * (tw ? .2 : .15), kx = (px + fx) / 2, kz = fz * .5 + (tw ? .05 : .015), name = s < 0 ? 'legL' : 'legR'; b.part(name, [px, .88, 0]);
    lofted(b, kit, [ring(.92, .22, .25, 0, x), ring(.72, .2, .22, 0, x), ring(.5, .155, .17, 0, x), ring(.36, .16, .19, -.015, x), ring(.17, .115, .13, 0, x)]);
    lofted(b, kit, [ring(.19, .13, .15, 0, x), ring(.1, .145, .24, .035, x), ring(0, .155, .29, .05, x)]);
    boxed(b, kit, .14, .15, .045, x, .5, .095);
    /* painted in a straight pose, then bent into the stance */
    const KY = [[0, fx - x, fz], [.17, fx - x, fz], [.5, kx - x, kz], [.92, px - x, 0], [9, px - x, 0]];
    for (const g of b.parts.get(name)) { const p = g.attributes.position; for (let i = 0; i < p.count; i++) { const y = p.getY(i) + .88; let k = 1; while (y > KY[k][0]) k++; const a = KY[k - 1], c = KY[k], t = Math.min(1, Math.max(0, (y - a[0]) / (c[0] - a[0]))); p.setXYZ(i, p.getX(i) + a[1] + (c[1] - a[1]) * t, p.getY(i), p.getZ(i) + a[2] + (c[2] - a[2]) * t); } g.computeVertexNormals(); }
  }
  b.part('body'); const B = b.parts.get('body'), lean = tw ? .05 : .01, T = (y, w, d, z = 0) => ring(y, w, d, z + (y - .86) * lean / .6);
  lofted(b, kit, [T(.86, .4, .25), T(1.0, .35, .22), T(1.22, .46, .27), T(1.43, .5, .25), T(1.51, .3, .2), T(1.57, .14, .14)]);
  boxed(b, kit, .41, .08, .27, 0, .905, 0);
  if (kit === 'militia') { lofted(b, kit, [T(1.05, .44, .29), T(1.2, .5, .31)]); for (let i = 0; i < 4; i++) boxed(b, kit, .095, .24, .055, -.2 + i * .133, 1.1, .17 + lean * .4); }
  else { lofted(b, kit, [T(.98, .4, .27), T(1.24, .52, .33), T(1.45, .53, .3)]); if (kit !== 'worker') for (let i = -1; i <= 1; i++) boxed(b, kit, .115, .19, .055, i * .135, 1.09, .175 + lean * .4); }
  if (kit === 'ranger') lofted(b, kit, [T(.98, .34, .21, -.25), T(1.25, .38, .25, -.26), T(1.48, .34, .19, -.24)]);
  /* shoulders turn away from the weapon while the head and the gun stay on the target */
  const rot = new THREE.Matrix4().makeRotationY(tw); for (const g of B) g.applyMatrix4(rot);
  const hz = lean * 1.3, n0 = B.length;
  b.loft([oval(1.555, .13, .13), oval(1.62, .21, .22), oval(1.7, .236, .26), oval(1.78, .22, .25), oval(1.85, .13, .15)], 0, 0, 0, WH, { axis: 'y', crease: 1.3 }); skin(b, kit);
  b.loft([oval(1.735, .31, .34, -.012), oval(1.8, .316, .346, -.012), oval(1.88, .24, .27, -.012), oval(1.932, .08, .09, -.012)], 0, 0, 0, WH, { axis: 'y', crease: 1.3 }); skin(b, kit);
  if (kit === 'militia') lofted(b, kit, [ring(1.5, .3, .28), ring(1.56, .32, .3), ring(1.63, .27, .27)]);
  if (kit === 'worker') b.box(.22, .02, .11, 0, 1.718, .16, [0xe8b820, 0, 0, 0, 0, .45], { bevel: 0 });
  for (let i = n0; i < B.length; i++) B[i].translate(0, 0, hz);
  const SH = s => [s * .255 * Math.cos(tw), 1.43, -s * .255 * Math.sin(tw) + lean * .9];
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
  } else if (armed) { arm(b, kit, SH(1), [.3, 1.17, -.06], [.15, 1.2, .16]); arm(b, kit, SH(-1), [-.2, 1.2, .3], [.1, 1.2, .52]); rifle(b, kit, .13, 1.25, -.16); }
  else {
    arm(b, kit, SH(1), [.33, 1.2, 0], [.32, .98, .1]); arm(b, kit, SH(-1), [-.34, 1.24, .1], [-.3, 1.38, .22]);
    b.rbox(.16, .2, .36, .33, .78, .11, 0xb03a2a, { r: .03, rough: .5 }); b.tube([[.33, .88, -.02], [.33, .95, .11], [.33, .88, .24]], .012, 'm', { seg: 4 });
    b.cyl(.018, 1.3, -.3, 1.3, .0, 0x8a6a40, { rx: -.45, seg: 5 }); b.box(.19, .03, .24, -.3, 1.86, -.33, 's', { rx: -.45 });
  }
  b.meta.mh = 2; b.meta.inf = true;
}
