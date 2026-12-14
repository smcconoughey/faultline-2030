import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';
import { wheel, tracks, gun, antenna, YEL, TAN, CRATE, SKIN, RUST, GREY, CANVAS, RUB, STEEL } from './common.js';


/* ---------------- light vehicles ---------------- */
function carGun(b, kind, y, z) {
  b.part('turret', [0, y, z]);
  if (kind === 'mg') {
    b.cyl(.34, .1, 0, y + .05, z, 'd', { seg: 10 }); b.box(.7, .44, .05, 0, y + .42, z + .28, 'p'); b.box(.14, .2, .4, 0, y + .36, z, 'k');
    b.part('barrel', [0, y + .4, z + .1], 'turret'); b.cyl(.04, 1.15, 0, y + .4, z + .7, 'm', { rx: HP, seg: 6 }); b.box(.16, .18, .22, .16, y + .34, z + .05, 0x4a5a3a);
    b.meta.muzzle = [0, y + .4, z + 1.3]; b.meta.recoil = .06;
  } else if (kind === 'zu') {
    b.cyl(.4, .12, 0, y + .06, z, 'd', { seg: 10 }); b.box(.5, .5, .5, 0, y + .42, z - .1, 'd'); b.box(.3, .5, .05, -.5, y + .6, z - .3, 'k'); b.box(.3, .08, .3, -.5, y + .3, z - .45, 'k');
    b.part('barrel', [0, y + .5, z], 'turret');
    b.sym(s => { b.cyl(.04, 1.9, s * .18, y + .5, z + 1.0, 'm', { rx: HP, seg: 6 }); b.cyl(.075, .16, s * .18, y + .5, z + 1.9, 'k', { rx: HP, seg: 6, rt: 1.5 }); b.box(.22, .26, .3, s * .44, y + .46, z, 0x4a5a3a); });
    b.meta.muzzle = [.18, y + .5, z + 2]; b.meta.muzzle2 = [-.18, y + .5, z + 2]; b.meta.recoil = .1;
  } else if (kind === 'sam') {
    b.cyl(.5, .14, 0, y + .07, z, 'd', { seg: 10 }); b.rbox(.6, .7, .9, 0, y + .5, z, 'p', { r: .08 }); b.box(.3, .2, .02, 0, y + .62, z + .46, 'g'); b.box(.6, .04, .5, 0, y + .87, z, 't');
    b.part('barrel', [0, y + .5, z], 'turret');
    b.sym(s => { b.rbox(.48, .5, 1.5, s * .58, y + .5, z + .1, 'p', { r: .05 }); for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) b.cyl(.09, .04, s * (.47 + j * .22), y + .39 + i * .22, z + .86, 'k', { rx: HP, seg: 8 }); });
    b.meta.muzzle = [.58, y + .5, z + .9]; b.meta.muzzle2 = [-.58, y + .5, z + .9]; b.meta.recoil = 0;
  }
}
export const CAR = {
  humvee(b, o) {
    for (const s of [-1, 1]) for (const z of [-1.3, 1.35]) wheel(b, s * .98, .46, z, .46, .34);
    b.ext([[-2.15, .5], [2.2, .5], [2.2, 1.0], [1.4, 1.12], [.75, 1.78], [-.9, 1.78], [-1.5, 1.2], [-2.15, 1.2]], 1.92, 0, 0, 0, 'p');
    b.box(1.6, .42, .03, 0, 1.47, 1.08, 'g', { rx: -.8 }); b.sym(s => { b.box(.03, .34, .62, s * .97, 1.5, .3, 'g'); b.box(.03, .34, .55, s * .97, 1.5, -.45, 'g'); b.box(.14, .12, .05, s * .7, .88, 2.21, [0xfff2c0, 0, 0, 0, 1, .3]); });
    b.box(1.5, .3, .08, 0, .72, 2.22, 'k'); b.box(1.2, .04, 1.1, 0, 1.13, 1.6, 'd'); b.box(1.9, .12, .06, 0, 1.08, -2.16, 't'); b.box(.5, .5, .2, -.5, 1.1, -2.24, 'k');
    antenna(b, .85, 1.2, -1.9, 2);
    carGun(b, o.gun, 1.78, o.gun === 'sam' ? -.75 : -.2); b.meta.mh = 2.6;
  },
  pickup(b, o) {
    for (const s of [-1, 1]) for (const z of [-1.25, 1.3]) wheel(b, s * .9, .42, z, .42, .3);
    b.ext([[-2.1, .5], [2.1, .5], [2.1, .95], [1.25, 1.02], [.75, 1.6], [-.3, 1.6], [-.42, 1.02], [-2.1, 1.02]], 1.76, 0, 0, 0, o.role === 'hauler' ? 0xb7b1a2 : 'p');
    b.box(1.5, .1, 1.5, 0, .66, -1.3, 'k'); b.box(1.44, .44, .03, 0, 1.3, 1.02, 'g', { rx: -.72 }); b.sym(s => { b.box(.03, .3, .8, s * .89, 1.32, .25, 'g'); b.box(.12, .1, .05, s * .6, .82, 2.11, [0xfff2c0, 0, 0, 0, 1, .3]); });
    b.box(1.3, .22, .08, 0, .66, 2.12, 'k'); b.box(1.7, .1, .05, 0, .92, -2.11, 't'); b.box(.5, .04, .7, 0, 1.04, 1.5, 't');
    b.box(.06, .5, .06, .8, 1.3, -.5, 'd'); b.box(.06, .5, .06, -.8, 1.3, -.5, 'd'); b.box(1.66, .06, .06, 0, 1.56, -.5, 'd');
    if (o.gun) { b.cyl(.05, .6, 0, 1.0, -1.25, 'd', { seg: 6 }); carGun(b, o.gun, 1.28, -1.25); if (o.gun === 'mg') { b.part('turret'); b.box(.4, .6, .26, 0, 1.7, -1.75, 0x5a5040); b.sph(.17, 0, 2.14, -1.75, SKIN, { seg: 8 }); b.box(.36, .12, .36, 0, 2.26, -1.75, 0x8a3a2a); } }
    else { b.part('cargo'); b.box(.7, .6, .7, -.36, 1.0, -1.0, CRATE); b.box(.7, .5, .7, .38, .95, -1.6, TAN); b.cyl(.28, .7, .4, 1.05, -.85, 0x3a5a7a, { seg: 10 }); b.box(.6, .3, .5, -.4, .85, -1.75, 0x6f7f52); }
    b.meta.mh = o.gun ? 2.6 : 2.0;
  },
};

/* ---------------- trucks ---------------- */
function truckBase(b, L, axles, cabZ, armored) {
  for (const s of [-1, 1]) for (const z of axles) wheel(b, s * 1.05, .55, z, .55, .42);
  b.box(1.5, .3, L, 0, .82, 0, 'k');
  if (armored) { b.ext([[cabZ - .9, .95], [cabZ + .9, .95], [cabZ + .95, 1.5], [cabZ + .55, 2.25], [cabZ - .9, 2.25]], 2.3, 0, 0, 0, 'p'); b.box(1.9, .44, .03, 0, 1.9, cabZ + .77, 'g', { rx: -.5 }); }
  else { b.ext([[cabZ - .8, .95], [cabZ + 1.5, .95], [cabZ + 1.5, 1.55], [cabZ + .6, 1.62], [cabZ + .4, 2.3], [cabZ - .8, 2.3]], 2.2, 0, 0, 0, 'p'); b.box(1.8, .5, .03, 0, 1.98, cabZ + .52, 'g', { rx: -.3 }); b.box(1.6, .5, .1, 0, 1.25, cabZ + 1.52, 'k'); }
  b.sym(s => { b.box(.03, .4, .8, s * (armored ? 1.16 : 1.11), 1.95, cabZ - .1, 'g'); b.box(.16, .12, .05, s * .8, 1.1, cabZ + (armored ? .96 : 1.56), [0xfff2c0, 0, 0, 0, 1, .3]); b.box(.44, .08, 1.0, s * 1.05, 1.16, cabZ + .2, 'k'); });
  b.box(1.0, .05, .8, 0, 2.32, cabZ - .2, 't');
}
export const TRUCK = {
  supply(b) {
    truckBase(b, 6.2, [-2.2, -1.05, 2.1], 1.75);
    b.box(2.2, .12, 3.9, 0, 1.03, -1.25, 'd'); b.sym(s => b.box(.08, .6, 3.9, s * 1.08, 1.4, -1.25, 'p')); b.box(2.2, .6, .08, 0, 1.4, -3.18, 't');
    b.ext([[-3.15, 1.7], [-3.15, 2.2], [-2.9, 2.55], [.4, 2.55], [.65, 2.2], [.65, 1.7]], 2.24, 0, 0, 0, CANVAS, { rough: .95, bevel: .12 });
    b.part('cargo'); b.box(.9, .7, .9, 0, 1.42, -3.6, CRATE); b.box(.8, .5, .8, .2, 2.92, -1.2, TAN); b.box(.8, .5, .8, -.4, 2.9, -2.2, CRATE);
    b.meta.mh = 2.9;
  },
  himars(b) {
    truckBase(b, 6.4, [-2.3, -1.1, 2.2], 2.1, true);
    b.box(2.2, .16, 4.0, 0, 1.05, -1.3, 'd'); b.sym(s => b.box(.3, .5, .9, s * .95, 1.35, .4, 'd'));
    b.part('turret', [0, 1.13, -1.6]); b.cyl(.9, .2, 0, 1.23, -1.6, 'd', { seg: 12 }); b.sym(s => b.box(.16, .8, 1.2, s * 1.0, 1.7, -1.7, 'p'));
    b.part('barrel', [0, 1.9, -2.2], 'turret'); b.rbox(1.8, 1.05, 3.9, 0, 2.0, -1.3, 'p', { r: .06 });
    for (let i = 0; i < 2; i++) for (let j = 0; j < 3; j++) b.cyl(.22, .06, -.6 + j * .6, 1.74 + i * .52, .66, 'k', { rx: HP, seg: 10 });
    b.box(1.84, .08, .6, 0, 2.54, -1.3, 't'); b.meta.muzzle = [0, 2.0, .8]; b.meta.elev = .55; b.meta.recoil = 0; b.meta.mh = 3.3;
  },
  grad(b) {
    truckBase(b, 6.2, [-2.2, -1.05, 2.1], 1.75);
    b.box(2.2, .16, 3.9, 0, 1.05, -1.25, 'd'); b.box(.7, .7, .5, .6, 1.45, .25, RUST, { rough: .9 }); b.cyl(.3, .9, -.6, 1.4, .25, 'd', { rz: HP, seg: 8 });
    b.part('turret', [0, 1.13, -1.6]); b.cyl(.8, .2, 0, 1.23, -1.6, 'd', { seg: 12 }); b.sym(s => b.box(.14, .7, 1.0, s * .95, 1.65, -1.6, 'd'));
    b.part('barrel', [0, 1.9, -2.2], 'turret'); b.box(1.9, .1, 3.2, 0, 1.55, -1.5, 'd');
    for (let i = 0; i < 4; i++) for (let j = 0; j < 8; j++) b.cyl(.105, 3.3, -.8 + j * .23, 1.72 + i * .23, -1.4, 0x4d5a3c, { rx: HP, seg: 6 });
    b.box(1.94, .06, .4, 0, 2.56, -1.4, 't'); b.meta.muzzle = [0, 2.05, .3]; b.meta.elev = .45; b.meta.recoil = 0; b.meta.mh = 3.2;
  },
  smerch(b) {
    truckBase(b, 8.2, [-3.3, -2.1, 1.2, 2.7], 3.0);
    b.box(2.4, .2, 5.6, 0, 1.08, -1.2, 'd'); b.box(2.2, .9, 1.0, 0, 1.6, 1.3, 'p'); b.sym(s => b.box(.3, .3, 1.4, s * 1.0, 1.3, -3.2, 'd'));
    b.part('turret', [0, 1.18, -1.6]); b.cyl(1.0, .22, 0, 1.3, -1.6, 'd', { seg: 12 }); b.sym(s => b.box(.18, .9, 1.4, s * 1.1, 1.85, -1.8, 'd'));
    b.part('barrel', [0, 2.1, -2.6], 'turret');
    for (let i = 0; i < 3; i++) for (let j = 0; j < 4; j++) b.cyl(.21, 5.2, -.69 + j * .46, 1.75 + i * .46 + (i === 2 ? 0 : 0), -1.1, 0x4a5638, { rx: HP, seg: 8 });
    b.sym(s => b.box(.08, 1.3, .3, s * 1.0, 2.2, -1.1, 'd')); b.box(2.1, .08, .3, 0, 2.94, -1.1, 't');
    b.meta.muzzle = [0, 2.2, 1.6]; b.meta.elev = .5; b.meta.recoil = 0; b.meta.mh = 3.6;
  },
  scud(b) {
    truckBase(b, 8.6, [-3.5, -2.3, 1.4, 2.9], 3.3);
    b.box(2.5, .5, 6.0, 0, 1.2, -1.2, 'p'); b.sym(s => { b.box(.5, .7, 2.2, s * 1.0, 1.7, .9, 'p'); b.box(.2, .3, 1.0, s * 1.2, 1.2, -3.0, 'd'); });
    b.part('turret', [0, 1.45, -3.7]);
    b.part('barrel', [0, 1.6, -3.7], 'turret'); b.box(.9, .16, 6.6, 0, 1.55, -.6, 'd');
    b.cyl(.44, 5.6, 0, 2.1, -.6, 0x8a8f6a, { rx: HP, seg: 12 }); b.cyl(.44, 1.3, 0, 2.1, 2.85, 0x8a8f6a, { rx: HP, rt: .12, seg: 12 }); b.cyl(.45, .3, 0, 2.1, 1.6, 't', { rx: HP, seg: 12 });
    for (let k = 0; k < 4; k++) b.box(.04, .7, .9, Math.cos(k * HP + .78) * .6, 2.1 + Math.sin(k * HP + .78) * .6, -3.0, 'd', { rz: k * HP + .78 + HP });
    b.sym(s => b.box(.1, .5, .1, s * .4, 1.8, -2.4, 'd'));
    b.meta.muzzle = [0, 2.1, 3.4]; b.meta.elev = 1.3; b.meta.elevSpeed = .7; b.meta.recoil = 0; b.meta.mh = 3.2;
  },
};
