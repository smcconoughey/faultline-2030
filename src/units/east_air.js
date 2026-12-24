/* Aircraft of China, Russia and North Korea. Each file registers into the tables of air.js under its own type names. */
import { HP } from '../util.js';
import { DRONE } from './air.js';
import { bar } from './wheeled.js';
import './east_jets.js';
import './east_uav.js';
import './east_helo.js';
import { TAU, blk, flat } from './east_kit.js';

Object.assign(DRONE, {
  /* swarm munition of the Jiu Tian: flat hexagonal pod with a dark dome, four rotors each in its own ring */
  swarm4(b) {
    const G = flat(0x9aa19a, .55, .15), D = flat(0x33383a, .5, .3); blk(b, [[.1, -.03, .46], [.24, -.03, .2], [.24, -.03, -.22], [.12, -.03, -.42], [.08, .12, .34], [.17, .14, .14], [.17, .14, -.18], [.09, .12, -.34]], G, .02); blk(b, [[.13, .142, .1], [.13, .142, -.2], [.1, .175, .06], [.1, .175, -.16]], 't', .01); b.sph(.1, 0, .0, .42, 'k', { seg: 14 }); b.cyl(.045, .02, 0, .0, .52, 'g', { rx: HP, seg: 10 });
    b.lathe([[.001, -.32], [.06, -.3], [.09, -.1], [.09, .2], [.05, .34], [.001, .38]], 0, -.12, 0, flat(0x55604a, .6, .2), { seg: 12, crease: .9 }); b.box(.03, .05, .1, 0, .2, -.26, 'd', { bevel: 0 });
    [[1, 1], [-1, 1], [1, -1], [-1, -1]].forEach(([s, f], i) => {
      const x = s * .52, z = f * .48; b.part('body'); bar(b, [s * .16, .05, f * .14], [x, .05, z], .035, D, 8); b.lathe([[.33, -.04], [.345, .06], [.37, .06], [.375, -.04]], x, .06, z, i < 2 ? 't' : G, { axis: 'y', seg: 26, crease: .6 }); b.cyl(.05, .1, x, .07, z, D, { seg: 10 }); for (const a of [.3, 1.87]) b.box(.68, .014, .02, x, .03, z, D, { ry: a, bevel: 0 });
      b.part('rot' + i, [x, .13, z]); b.cyl(.03, .03, x, .13, z, 'm', { seg: 8 }); for (const k of [0, 1, 2]) { const a = k * TAU / 3; b.box(.27, .008, .05, x + Math.cos(a) * .155, .135, z - Math.sin(a) * .155, 'k', { ry: a, rx: .16, bevel: 0 }); }
    }); b.part('body'); b.meta.mh = .5;
  },
});
