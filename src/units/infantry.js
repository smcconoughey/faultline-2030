import { MB, S } from '../kit.js';
import { HP, PI } from '../util.js';
import { wheel, tracks, gun, antenna, YEL, TAN, CRATE, SKIN, RUST, GREY, CANVAS, RUB, STEEL } from './common.js';

const INF = {
  ranger: { top: 0x8c8668, legs: 0x827c60, vest: 0x9a8c68, head: 'helmet', hc: 0x8a8264, gun: 0x1b1c1e, pack: 1, m4: 1 },
  conscript: { top: 0x4c5a3c, legs: 0x445034, vest: 0x39422e, head: 'pot', hc: 0x3e4a30, gun: 0x6a4428 },
  militia: { top: 0xa8946c, legs: 0x5a5044, vest: 0x4a3c2c, head: 'wrap', hc: 0x8a3a2a, gun: 0x6a4428 },
  worker: { top: 0x7c7466, legs: 0x4a4a52, vest: 0xe08a18, head: 'cap', hc: 0xe0b020, gun: 0 },
};
const BOOT = [0x2a2622, 0, 0, 0, 0, .9], WEB = [0x2c2e2a, 0, 0, 0, 0, .95];
const ring = (y, w, d, cz = 0, cx = 0, n = 8) => ({ at: y, pts: S.sup(w, d, 2.3, cz, cx, n) });
function leg(b, s, k) {
  const x = s * .14;
  b.part(s < 0 ? 'legL' : 'legR', [x, .84, 0]);
  b.loft([ring(.88, .23, .27, 0, x), ring(.62, .2, .24, .01, x), ring(.47, .17, .2, .02, x), ring(.3, .16, .19, -.01, x), ring(.16, .13, .15, -.01, x)], 0, 0, 0, k.legs, { axis: 'y', crease: 1 });
  b.box(.15, .13, .05, x, .47, .11, WEB);
  b.loft([ring(.2, .15, .17, -.01, x), ring(.1, .16, .2, .0, x), ring(0, .17, .22, .0, x)], 0, 0, 0, BOOT, { axis: 'y', crease: 1 });
  b.loft([{ at: .02, pts: S.rr(.17, .1, .04, .05, x, 2) }, { at: .2, pts: S.rr(.16, .08, .04, .04, x, 2) }], 0, 0, 0, BOOT, { crease: 1 });
}
function rifle(b, k, x, y, z) {
  const wood = k.m4 ? k.gun : k.gun, mt = [0x1c1d1f, 0, 0, .5, 0, .5];
  b.box(.055, .1, .3, x, y, z, mt);
  b.box(.05, .085, .26, x, y + .005, z + .27, k.m4 ? mt : wood); b.cyl(.016, .26, x, y + .012, z + .52, mt, { rx: HP, seg: 5 });
  b.cyl(.022, .06, x, y + .012, z + .66, mt, { rx: HP, seg: 5 });
  if (k.m4) { b.box(.045, .09, .22, x, y - .01, z - .25, mt); b.box(.04, .05, .1, x, y + .085, z + .02, mt); b.box(.04, .17, .07, x, y - .12, z + .06, mt, { rx: .12 }); b.cyl(.012, .1, x, y + .06, z + .5, mt, { seg: 4 }); }
  else { b.box(.05, .11, .26, x, y - .03, z - .26, wood, { rx: -.12 }); b.box(.04, .2, .07, x, y - .13, z + .09, mt, { rx: .35 }); b.cyl(.012, .22, x, y + .04, z + .42, mt, { rx: HP, seg: 4 }); b.box(.012, .06, .012, x, y + .05, z + .6, mt); }
  b.box(.04, .11, .055, x, y - .09, z - .08, mt, { rx: -.25 });
  b.meta.muzzle = [x, y + .012, z + .7];
}
export function infantry(b, o) {
  const k = INF[o.kit] || INF.ranger, armed = !o.launcher && k.gun;
  leg(b, -1, k); leg(b, 1, k);
  b.part('body');
  b.loft([ring(.82, .42, .27), ring(.98, .38, .24), ring(1.22, .46, .28), ring(1.42, .5, .27), ring(1.5, .4, .22), ring(1.56, .15, .15)], 0, 0, 0, k.top, { axis: 'y', crease: 1 });
  b.box(.44, .07, .29, 0, .9, 0, WEB);
  if (o.kit === 'worker') { b.loft([ring(.98, .41, .27), ring(1.22, .49, .31), ring(1.44, .5, .28)], 0, 0, 0, k.vest, { axis: 'y', crease: 1, emis: .12 }); b.box(.5, .04, .32, 0, 1.12, 0, 's'); b.box(.5, .04, .32, 0, 1.3, 0, 's'); }
  else {
    b.loft([ring(1.0, .43, .3), ring(1.22, .5, .33), ring(1.44, .5, .3)], 0, 0, 0, k.vest, { axis: 'y', crease: 1 });
    for (let i = -1; i <= 1; i++) b.box(.1, .15, .07, i * .12, 1.1, .17, k.vest);
    b.sym(s => b.box(.08, .12, .1, s * .25, .98, .06, WEB));
    if (o.kit !== 'militia') b.box(.2, .14, .03, 0, 1.33, .16, 't'); else { b.tube([[-.22, 1.46, .1], [0, 1.2, .17], [.2, 1.0, .12]], .025, 0x8a7a44, { seg: 4 }); b.tube([[-.22, 1.46, -.1], [0, 1.2, -.16], [.2, 1.0, -.1]], .025, 0x8a7a44, { seg: 4 }); }
  }
  /* head */
  b.sph(.135, 0, 1.69, .005, SKIN, { seg: 8, sy: 1.12 });
  if (k.head === 'helmet') {
    b.lathe([[.172, 0], [.176, .05], [.165, .12], [.11, .185], [.001, .205]], 0, 1.67, -.01, k.hc, { axis: 'y', seg: 10, crease: 1 });
    b.sym(s => b.box(.04, .09, .08, s * .165, 1.66, 0, 'k')); b.box(.07, .05, .05, 0, 1.8, .15, 'k'); b.box(.12, .012, .12, 0, 1.878, -.02, 't');
    b.box(.2, .035, .03, 0, 1.69, .135, [0x20262a, 0, 0, .6, 0, .2]);
  } else if (k.head === 'pot') {
    b.lathe([[.19, 0], [.186, .02], [.172, .1], [.12, .18], [.001, .2]], 0, 1.68, 0, k.hc, { axis: 'y', seg: 10, crease: 1 }); b.torus(.175, .012, 0, 1.7, 0, 't', { rx: HP, seg: 10 });
  } else if (k.head === 'wrap') {
    b.lathe([[.15, 0], [.165, .05], [.15, .13], [.09, .18], [.001, .19]], 0, 1.69, -.01, k.hc, { axis: 'y', seg: 10, crease: 1 });
    b.torus(.13, .045, 0, 1.56, 0, k.hc, { rx: HP, seg: 8 }); b.box(.1, .2, .04, .08, 1.45, -.12, k.hc, { rz: .1 }); b.box(.2, .07, .05, 0, 1.63, .12, k.hc); b.torus(.152, .012, 0, 1.75, -.01, 't', { rx: HP, seg: 10 });
  } else {
    b.lathe([[.185, 0], [.165, .015], [.16, .09], [.1, .15], [.001, .165]], 0, 1.73, 0, k.hc, { axis: 'y', seg: 10, crease: .8, rough: .4 }); b.box(.22, .02, .12, 0, 1.735, .2, k.hc, { rough: .4 }); b.box(.03, .13, .2, 0, 1.84, 0, k.hc, { rough: .4 }); b.torus(.162, .01, 0, 1.76, 0, 't', { rx: HP, seg: 10 });
  }
  /* arms */
  b.sym(s => { b.sph(.08, s * .27, 1.45, 0, k.top, { seg: 6 }); b.box(.03, .1, .1, s * .335, 1.38, 0, 't'); });
  if (o.launcher) {
    b.tube([[.28, 1.44, 0], [.36, 1.3, .14], [.31, 1.47, .3]], .05, k.top, { seg: 5, n: 6 }); b.tube([[-.28, 1.44, 0], [-.2, 1.25, .2], [.18, 1.42, .44]], .05, k.top, { seg: 5, n: 6 }); b.sph(.055, .3, 1.5, .32, SKIN, { seg: 5 }); b.sph(.055, .2, 1.44, .46, SKIN, { seg: 5 });
    if (o.launcher === 1) {
      const lc = o.kit === 'ranger' ? 0x4a5340 : 0x3c4634;
      b.lathe([[.001, -.62], [.12, -.6], [.12, -.44], [.075, -.42], [.075, .42], [.13, .44], [.13, .66], [.001, .68]], .3, 1.64, .08, lc, { seg: 10, crease: .5 });
      b.box(.16, .2, .26, .3, 1.5, .34, 'k'); b.cyl(.04, .05, .3, 1.5, .49, 'g', { rx: HP, seg: 6 }); b.box(.03, .12, .05, .3, 1.48, .12, 'k'); b.meta.muzzle = [.3, 1.64, .8];
    } else {
      b.lathe([[.085, -.78], [.05, -.6], [.04, -.56], [.04, .46], [.05, .48]], .3, 1.62, 0, 0x4a3524, { seg: 8, crease: .5 }); b.box(.08, .09, .3, .3, 1.63, -.12, 0x7a5430);
      b.lathe([[.04, .46], [.1, .62], [.11, .74], [.07, .9], [.02, 1.0], [.001, 1.04]], .3, 1.62, 0, 0x5a6646, { seg: 8, crease: 1 }); b.box(.03, .13, .04, .3, 1.5, .2, 'k'); b.box(.03, .1, .04, .3, 1.52, .0, 'k'); b.box(.02, .09, .05, .3, 1.72, .14, 'k');
      b.meta.muzzle = [.3, 1.62, 1.05];
    }
    if (k.pack || o.launcher === 2) { b.loft([ring(.98, .36, .2, -.24), ring(1.2, .4, .24, -.25), ring(1.46, .34, .18, -.23)], 0, 0, 0, k.vest, { axis: 'y', crease: 1 }); if (o.launcher === 2) for (const dx of [-.1, .1]) b.lathe([[.03, 0], [.03, .3], [.07, .42], [.02, .56]], dx, 1.3, -.34, 0x5a6646, { axis: 'y', seg: 6 }); }
  } else if (armed) {
    b.tube([[.28, 1.44, 0], [.34, 1.2, .04], [.2, 1.12, .2]], .05, k.top, { seg: 5, n: 6 }); b.tube([[-.28, 1.44, 0], [-.3, 1.24, .22], [.08, 1.16, .46]], .05, k.top, { seg: 5, n: 6 }); b.sph(.055, .19, 1.1, .22, SKIN, { seg: 5 }); b.sph(.055, .1, 1.15, .48, SKIN, { seg: 5 });
    rifle(b, k, .17, 1.2, .22);
    if (k.pack) { b.loft([ring(.96, .38, .2, -.24), ring(1.2, .42, .26, -.26), ring(1.48, .36, .2, -.24)], 0, 0, 0, k.vest, { axis: 'y', crease: 1 }); b.box(.26, .16, .08, 0, 1.12, -.4, k.vest); b.box(.3, .03, .16, 0, 1.5, -.24, 't'); b.cyl(.012, .5, -.16, 1.72, -.3, 'k', { seg: 4 }); }
  } else {
    b.tube([[.28, 1.44, 0], [.34, 1.18, .0], [.32, .98, .1]], .05, k.top, { seg: 5, n: 6 }); b.tube([[-.28, 1.44, 0], [-.36, 1.24, .1], [-.3, 1.38, .22]], .05, k.top, { seg: 5, n: 6 }); b.sph(.055, .32, .94, .11, SKIN, { seg: 5 }); b.sph(.055, -.3, 1.4, .24, SKIN, { seg: 5 });
    b.box(.16, .2, .36, .33, .76, .11, 0xb03a2a, { rough: .5 }); b.tube([[.33, .86, -.02], [.33, .93, .11], [.33, .86, .24]], .012, 'm', { seg: 4 });
    b.cyl(.018, 1.3, -.3, 1.3, .0, 0x8a6a40, { rx: -.45, seg: 5 }); b.box(.19, .03, .24, -.3, 1.86, -.33, 's', { rx: -.45 });
  }
  b.meta.mh = 2; b.meta.inf = true;
}
