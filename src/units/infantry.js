import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';
import { wheel, tracks, gun, antenna, YEL, TAN, CRATE, SKIN, RUST, GREY, CANVAS, RUB, STEEL } from './common.js';

const INF = {
  ranger: { top: 0x8c8668, legs: 0x827c60, vest: 0x9a8c68, head: 'helmet', hc: 0x8a8264, gun: 0x1b1c1e, pack: 1 },
  conscript: { top: 0x4c5a3c, legs: 0x445034, vest: 0x39422e, head: 'helmet', hc: 0x3e4a30, gun: 0x4a3524 },
  militia: { top: 0xa8946c, legs: 0x5a5044, vest: 0x4a3c2c, head: 'wrap', hc: 0x8a3a2a, gun: 0x4a3524 },
  worker: { top: 0x7c7466, legs: 0x4a4a52, vest: 0xd98a20, head: 'cap', hc: 0xd9a520, gun: 0 },
};
export function infantry(b, o) {
  const k = INF[o.kit] || INF.ranger;
  b.part('legL', [-.14, .82, 0]); b.box(.2, .8, .24, -.14, .42, 0, k.legs); b.box(.2, .12, .34, -.14, .06, .05, 'k');
  b.part('legR', [.14, .82, 0]); b.box(.2, .8, .24, .14, .42, 0, k.legs); b.box(.2, .12, .34, .14, .06, .05, 'k');
  b.part('body');
  b.rbox(.56, .66, .32, 0, 1.15, 0, k.top, { r: .08 }); b.rbox(.6, .44, .38, 0, 1.2, 0, k.vest, { r: .06 }); b.box(.62, .1, .4, 0, .88, 0, 'k');
  b.sph(.17, 0, 1.66, 0, SKIN, { seg: 8 });
  if (k.head === 'helmet') { b.sph(.21, 0, 1.7, -.01, k.hc, { half: 1, seg: 8 }); b.box(.44, .05, .46, 0, 1.69, 0, 't'); }
  else if (k.head === 'wrap') { b.sph(.2, 0, 1.7, 0, k.hc, { half: 1, seg: 8 }); b.box(.4, .14, .2, 0, 1.58, -.12, k.hc); b.box(.36, .12, .06, 0, 1.56, .15, k.hc); }
  else { b.sph(.2, 0, 1.7, 0, k.hc, { half: 1, seg: 8 }); b.box(.3, .04, .2, 0, 1.7, .24, k.hc); }
  b.sym(s => { b.box(.16, .2, .2, s * .37, 1.4, 0, 't'); b.box(.15, .5, .18, s * .37, 1.12, .12, k.top, { rx: -.7 }); });
  if (k.pack) b.rbox(.42, .5, .22, 0, 1.2, -.27, k.vest, { r: .05 });
  if (o.launcher === 1) { b.cyl(.1, 1.2, .3, 1.62, .1, 0x4a5340, { rx: HP, seg: 8 }); b.cyl(.14, .2, .3, 1.62, .7, 'k', { rx: HP, seg: 8 }); b.cyl(.14, .2, .3, 1.62, -.5, 'k', { rx: HP, seg: 8 }); b.box(.12, .16, .2, .3, 1.46, .3, 'k'); b.meta.muzzle = [.3, 1.62, .9]; }
  else if (o.launcher === 2) { b.cyl(.055, 1.3, .3, 1.6, 0, 0x4a3524, { rx: HP, seg: 6 }); b.cyl(.13, .44, .3, 1.6, .86, 0x5d6a4a, { rx: HP, rt: .25, seg: 8 }); b.cyl(.1, .2, .3, 1.6, -.7, 0x4a3524, { rx: HP, rt: 1.6, seg: 8 }); b.meta.muzzle = [.3, 1.6, 1.1]; }
  else if (k.gun) { b.box(.07, .12, .8, .2, 1.18, .42, k.gun, { metal: .4 }); b.box(.06, .2, .1, .2, 1.06, .3, 'k'); b.cyl(.025, .4, .2, 1.2, .95, 'm', { rx: HP, seg: 5 }); b.meta.muzzle = [.2, 1.2, 1.15]; }
  else { b.box(.36, .26, .2, .2, .9, .25, 0xb03a2a); b.cyl(.03, 1.3, -.36, 1.1, .1, 0x8a6a40, { rx: .3, seg: 5 }); b.box(.2, .26, .03, -.36, .5, -.1, 's'); }
  b.meta.mh = 2; b.meta.inf = true;
}

const cache = new Map();
