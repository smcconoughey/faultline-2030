import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';

export const YEL = 0xd9a520, TAN = 0xb08a4a, CRATE = 0x8f7038, SKIN = 0xc9a27e, RUST = 0x7a4a30, GREY = 0x8c9399, CANVAS = 0x5d6a4a;

export const RUB = [0x17181a, 0, 0, 0, 0, .96], STEEL = [0x2a2c2e, 0, 0, .7, 0, .55];
/* road wheel for wheeled vehicles: shaped tyre with shoulder lugs, dished rim, hub and nuts */
export function wheel(b, x, y, z, r = .46, w = .36) {
  b.lathe([[r * .56, -w / 2], [r * .9, -w / 2], [r, -w * .34], [r, w * .34], [r * .9, w / 2], [r * .56, w / 2]], x, y, z, RUB, { axis: 'x', seg: 18, crease: .5 });
  for (let i = 0; i < 14; i++) { const a = i / 14 * Math.PI * 2; b.box(w * 1.02, r * .1, r * .16, x, y + Math.sin(a) * r * .97, z + Math.cos(a) * r * .97, RUB, { rx: -a }); }
  b.lathe([[r * .12, -w * .34], [r * .5, -w * .26], [r * .58, -w * .46], [r * .58, w * .46], [r * .5, w * .26], [r * .12, w * .34]], x, y, z, 'd', { axis: 'x', seg: 14, crease: .5, metal: .5, rough: .55 });
  b.cyl(r * .17, w * .78, x, y, z, 'm', { rz: HP, seg: 8 });
  for (let i = 0; i < 6; i++) { const a = i / 6 * Math.PI * 2; b.cyl(r * .045, w * .64, x, y + Math.sin(a) * r * .33, z + Math.cos(a) * r * .33, 'm', { rz: HP, seg: 5 }); }
}
/* running gear for tracked vehicles: W = track centre spacing, L = length, h = height of the top run, n = road wheels per side, tw = track width */
export function tracks(b, W, L, h = .82, n = 6, tw = .56) {
  const rs = Math.min(.3, h * .34), ri = rs * .92, zs = L / 2 - rs - .02, ys = h - rs, zi = -L / 2 + ri + .02, yi = h - ri - .04;
  const rw = Math.min(.36, (L - 1.25) / (n - 1) * .47, (h - .1) * .46), z0 = -L / 2 + .62, z1 = L / 2 - .66, yw = rw + .075;
  const loop = [];
  for (let i = 0; i <= 10; i++) loop.push([z0 + (z1 - z0) * i / 10, 0]);
  for (let i = 0; i <= 8; i++) { const a = -1.15 + (HP + 1.15) * i / 8; loop.push([zs + Math.cos(a) * rs, ys + Math.sin(a) * rs]); }
  for (let i = 1; i < 10; i++) { const t = i / 10; loop.push([zs + (zi - zs) * t, h - Math.sin(t * Math.PI) * .05 - (1 - t) * 0 - t * .04]); }
  for (let i = 0; i <= 8; i++) { const a = HP + (HP + 1.05) * i / 8; loop.push([zi + Math.cos(a) * ri, yi + Math.sin(a) * ri]); }
  for (const s of [-1, 1]) {
    const x = s * W / 2;
    b.band(loop, .075, tw, x, RUB, { rough: .9 });
    for (let i = 0, acc = 0; i < loop.length; i++) {
      const p = loop[i], q = loop[(i + 1) % loop.length], dz = q[0] - p[0], dy = q[1] - p[1], len = Math.hypot(dz, dy), ang = Math.atan2(dy, dz);
      for (acc += len; acc >= .17; acc -= .17) { const t = 1 - (acc - .17) / len, cz = p[0] + dz * Math.min(1, Math.max(0, t)), cy = p[1] + dy * Math.min(1, Math.max(0, t)); b.box(tw + .03, .035, .085, x, cy, cz, STEEL, { rx: -ang }); }
    }
    for (let i = 0; i < n; i++) {
      const z = z0 + (z1 - z0) * i / (n - 1);
      for (const o of [-.27, .27]) {
        b.lathe([[rw * .7, -tw * .15], [rw, -tw * .15], [rw, tw * .15], [rw * .7, tw * .15]], x + o * tw, yw, z, RUB, { axis: 'x', seg: 14, crease: .5 });
        b.lathe([[rw * .16, -tw * .1], [rw * .5, -tw * .06], [rw * .72, -tw * .14], [rw * .72, tw * .14], [rw * .5, tw * .06], [rw * .16, tw * .1]], x + o * tw, yw, z, 'p', { axis: 'x', seg: 12, crease: .5 });
      }
      b.cyl(rw * .2, tw * .92, x, yw, z, 'm', { rz: HP, seg: 8 });
    }
    b.lathe([[rs * .3, -tw * .36], [rs * .86, -tw * .3], [rs * .86, tw * .3], [rs * .3, tw * .36]], x, ys, zs, 'd', { axis: 'x', seg: 12, crease: .5, metal: .6, rough: .5 });
    for (let i = 0; i < 11; i++) { const a = i / 11 * Math.PI * 2; b.box(tw * .5, rs * .2, rs * .22, x, ys + Math.sin(a) * rs * .9, zs + Math.cos(a) * rs * .9, STEEL, { rx: -a }); }
    b.cyl(rs * .34, tw * .8, x, ys, zs, 'm', { rz: HP, seg: 8 });
    b.lathe([[ri * .3, -tw * .32], [ri * .9, -tw * .3], [ri * .9, tw * .3], [ri * .3, tw * .32]], x, yi, zi, 'p', { axis: 'x', seg: 12, crease: .5 });
    for (let i = 0; i < 3; i++) b.cyl(.09, tw * .7, x, h - .16, z0 + (z1 - z0) * (i + .5) / 3, 'm', { rz: HP, seg: 8 });
  }
}
/* tank gun: tapered tube with optional thermal sleeve, bore evacuator, muzzle brake and mantlet */
export function gun(b, r, len, y, z0, o = {}) {
  b.part('barrel', [0, y, z0], 'turret');
  if (o.mantlet) { const m = o.mantlet; b.loft([{ at: -.12, pts: S.rr(m, m * .78, m * .18, 0, 0) }, { at: .34, pts: S.rr(m * .8, m * .6, m * .16, 0, 0) }, { at: .62, pts: S.rr(r * 4.2, r * 4.2, r * 1.6, 0, 0) }], 0, y, z0, 'p'); }
  const pr = [[r * 1.3, 0], [r * 1.3, len * .06]];
  if (o.sleeve) pr.push([r * 1.5, len * .08], [r * 1.5, len * .3], [r * 1.25, len * .31], [r * 1.42, len * .33], [r * 1.42, len * .52]);
  else pr.push([r * 1.12, len * .1], [r * 1.08, len * (o.evac ? o.evac - .1 : .5)]);
  if (o.evac) pr.push([r * 1.72, len * (o.evac - .08)], [r * 1.78, len * o.evac], [r * 1.72, len * (o.evac + .08)], [r * 1.05, len * (o.evac + .1)]);
  pr.push([r * 1.02, len * .78], [r * .96, len - (o.brake ? r * 5 : .26)]);
  if (o.brake) pr.push([r * 1.7, len - r * 4.6], [r * 1.7, len - r * 3], [r * 1.1, len - r * 2.8], [r * 1.1, len - r * 1.9], [r * 1.7, len - r * 1.7], [r * 1.7, len - r * .2], [r * .8, len]);
  else pr.push([r * 1.22, len - .24], [r * 1.22, len - .04], [r * .8, len]);
  pr.sort((a, c) => a[1] - c[1]);
  b.lathe(pr, 0, y, z0, 'p', { seg: 14, crease: .5, rough: .5, metal: .35 });
  b.cyl(r * .78, .02, 0, y, z0 + len + .001, 'k', { rx: HP, seg: 10 });
  b.meta.muzzle = [0, y, z0 + len]; b.meta.recoil = o.recoil ?? .35;
}
export const antenna = (b, x, y, z, h = 1.6) => b.cyl(.016, h, x, y + h / 2, z, 'm', { seg: 4 });
