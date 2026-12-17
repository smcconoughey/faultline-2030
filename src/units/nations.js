/* Vehicles and aircraft of the United Kingdom, Russia and North Korea. Each builder registers itself in the same
   tables as the older ones (TANK, IFV, SPG, CAR, TRUCK, HELI, JET, DRONE), keyed by the catalog's `mo.type`. */
import { S } from '../kit.js';
import { HP, PI } from '../util.js';
import { wheel, tracks, gun, antenna, TAN, CRATE, CANVAS, RUB, STEEL } from './common.js';
import { TANK, IFV, SPG, cb, shell, hatch, cupola, lamp, slats, drum, smoke, hmg, log, t72Hull, LAMP, TAIL, OD } from './armor.js';
import { CAR, TRUCK, bar, rail, m2, chassis, spare, ural, fmtv, maz, mazCab } from './wheeled.js';
import { HELI, JET, DRONE } from './air.js';
import { foil, fin, fus, slab, tyre, missile, rocketPod, rotor, tailRotor, prop, spl, mix, BLD, glow } from './air.js';

const TAU = PI * 2;

/* ---------------------------------------------------------------- shared pieces */
/* Chobham / Dorchester style slab turret: flat faces, sharp corners, bustle box */
function slabTurret(b, y, z, w, len, h, nose = .55) {
  b.ext([[-len / 2, 0], [len / 2 - nose, 0], [len / 2, h * .35], [len / 2 - nose * .3, h], [-len / 2 + .1, h], [-len / 2, h * .8]], w, 0, y, z, 'p', { bevel: .04 });
}
/* box-section hull on tracks: sides, glacis and a flat deck */
function boxHull(b, L, W, y0, y1, glacis = .9, nose = .25) {
  b.ext([[-L / 2, y0], [L / 2 - glacis, y0], [L / 2, y0 + (y1 - y0) * nose], [L / 2 - glacis * .2, y1 - .05], [L / 2 - glacis, y1], [-L / 2 + .05, y1], [-L / 2, y1 - .1]], W, 0, 0, 0, 'p', { bevel: .04 });
}
/* bolt-on add-on armour tiles down a flank */
const tiles = (b, s, x, y, z0, z1, n, h = .36, col = 'p') => { for (let i = 0; i < n; i++) b.box(.06, h, (z1 - z0) / n - .04, s * x, y, z0 + (i + .5) * (z1 - z0) / n, col); };
/* ERA bricks in a grid on a plane, tilted by rx */
const bricks = (b, x0, x1, nx, y, z, rx, col = 'p') => { for (let i = 0; i < nx; i++) b.box((x1 - x0) / nx - .03, .06, .24, x0 + (i + .5) * (x1 - x0) / nx, y, z, col, { rx }); };
/* missile tube box with round caps, pointing +z */
function tubeBox(b, x, y, z, w, h, l, n, m = 1, col = 'p') {
  b.rbox(w, h, l, x, y, z, col, { r: .03 });
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) b.cyl(Math.min(w / n, h / m) * .36, .03, x - w / 2 + (i + .5) * w / n, y - h / 2 + (j + .5) * h / m, z + l / 2 + .01, 'k', { rx: HP, seg: 10 });
}
/* simple crew cab for 6x6 / 8x8 trucks: rounded box with windscreen */
function cab(b, z, w = 2.3, h = 1.25, d = 1.6, y = 1.25, col = 'p') {
  b.rbox(w, h, d, 0, y + h / 2, z, col, { r: .12 });
  b.box(w * .86, h * .42, .03, 0, y + h * .68, z + d / 2 + .01, 'g', { rx: -.12 });
  b.sym(s => { b.box(.03, h * .38, d * .5, s * (w / 2 + .005), y + h * .68, z + d * .1, 'g'); lamp(b, s * w * .36, y + .2, z + d / 2 + .02, .07, 0); b.box(.04, .26, .16, s * (w / 2 + .12), y + h * .7, z + d / 2 - .05, 'k'); });
  b.box(w * .7, .2, .1, 0, y + .14, z + d / 2 + .03, 'k');
}

/* ---------------------------------------------------------------- tanks */
Object.assign(TANK, {
  /* Challenger 3: slab-sided turret with Dorchester faces, long 120 mm smoothbore, side skirts with bar armour aft */
  challenger(b) {
    tracks(b, 2.6, 5.3, .86, 6, .6);
    boxHull(b, 5.6, 2.0, .42, 1.12, 1.0, .3);
    b.sym(s => {
      b.box(.08, .48, 4.4, s * 1.62, .82, .1, 'p'); for (let i = 0; i < 6; i++) b.box(.02, .44, .02, s * 1.665, .82, -1.9 + i * .78, 'd');
      slats(b, .7, 1.2, s * 1.62, .82, -2.35, 7, { rz: HP });
      lamp(b, s * .8, 1.0, 2.6, .07); b.box(.14, .08, .03, s * 1.2, 1.0, -2.8, TAIL);
      cb(b, .4, .3, 1.6, s * 1.25, 1.27, -.6, 'p', .04);
    });
    b.box(1.7, .06, 1.1, 0, 1.15, -2.1, 'd'); slats(b, 1.6, 1.0, 0, 1.19, -2.1, 8);
    hatch(b, 0, 1.12, 1.6, .24);
    b.part('turret', [0, 1.12, -.1]);
    slabTurret(b, 1.12, -.25, 2.5, 3.6, .62, .9);
    b.sym(s => { b.ext([[-.4, 0], [.9, 0], [1.25, .25], [.9, .55], [-.4, .55]], .4, s * 1.18, 1.16, .6, 'p', { bevel: .03 }); smoke(b, s * 1.36, 1.6, -.3, 5, s); });
    cb(b, 2.1, .44, .7, 0, 1.4, -2.3, 'p', .04); b.box(2.0, .02, .6, 0, 1.63, -2.3, 't');
    cupola(b, -.5, 1.74, -.4, .3, .17, 6); hmg(b, -.5, 2.08, -.36, .8);
    b.rbox(.42, .36, .42, .55, 1.94, -.2, 'd', { r: .05 }); b.box(.3, .2, .02, .55, 1.94, .02, 'g');
    antenna(b, .8, 1.74, -1.6, 1.9); antenna(b, -.9, 1.74, -1.7, 1.5);
    gun(b, .1, 3.8, 1.42, 1.4, { mantlet: .46, sleeve: 1 }); b.meta.mh = 2.4;
  },
  /* T-72B3: T-72 hull, cast dome turret under Kontakt-5 bricks, cage over the engine deck */
  t72(b) {
    const G = t72Hull(b);
    for (let r = 0; r < 2; r++) { const [y, z] = G(.2 + r * .32); bricks(b, -.85, .85, 6, y, z, .335); }
    b.part('turret', [0, 1.1, -.05]);
    shell(b, S.mirror([[.3, 1.15], [.7, 1.02], [1.05, .6], [1.15, 0], [1.05, -.6], [.7, -1.0], [.25, -1.1]]), [[0, .95], [.1, 1], [.3, .92], [.45, .72], [.52, .4]], 0, 1.1, -.05, 'p');
    b.sym(s => {
      for (let i = 0; i < 4; i++) b.box(.36, .1, .3, s * (.35 + i * .2), 1.5 - i * .03, .75 - i * .2, 'p', { ry: s * .5, rx: .25 });
      for (let i = 0; i < 3; i++) b.box(.3, .08, .3, s * (.25 + i * .28), 1.62, .1 - i * .3, 'p');
      smoke(b, s * 1.12, 1.42, .05, 4, s);
    });
    cupola(b, -.42, 1.6, -.2, .28, .16, 6); hmg(b, -.42, 1.92, -.16, .9); hatch(b, .45, 1.6, -.25, .24);
    b.rbox(.3, .26, .3, .3, 1.74, .35, 'd', { r: .04 }); b.box(.2, .14, .02, .3, 1.74, .51, 'g');
    rail(b, [[-1.2, 1.2, -1.2], [-1.2, 2.0, -1.4], [1.2, 2.0, -1.4], [1.2, 1.2, -1.2]], .03, 'm');
    for (let i = 0; i < 5; i++) bar(b, [-1.2, 2.0, -1.4 - i * .25], [1.2, 2.0, -1.4 - i * .25], .02, 'm', 4);
    antenna(b, .6, 1.55, -.9, 1.7);
    gun(b, .095, 3.4, 1.38, .95, { mantlet: .4, sleeve: 1 }); b.meta.mh = 2.3;
  },
  /* Pokpung-ho: T-62 derived, six road wheels, rounded turret with Bulsae launcher and a twin 14.5 mm on the roof */
  pokpung(b) {
    tracks(b, 2.4, 4.9, .78, 6, .56);
    boxHull(b, 5.0, 1.9, .42, 1.06, .8, .32);
    b.sym(s => { b.box(.05, .3, 4.2, s * 1.52, .82, 0, 'p'); lamp(b, s * .72, .98, 2.2, .07); b.ext([[-2.4, .9], [2.0, .9], [2.3, .8], [2.4, .9], [-2.4, 1.0]], .5, s * 1.25, 0, 0, 'p', { bevel: .02 }); drum(b, s * .55, 1.15, -2.55, .22, .8); });
    hatch(b, 0, 1.06, 1.5, .22);
    b.part('turret', [0, 1.06, -.2]);
    shell(b, S.mirror([[.2, 1.3], [.7, 1.15], [1.08, .6], [1.15, 0], [1.05, -.75], [.6, -1.25], [.2, -1.3]]), [[0, 1], [.14, 1], [.34, .9], [.48, .66], [.56, .3]], 0, 1.06, -.2, 'p');
    b.sym(s => { b.box(.3, .14, .5, s * 1.0, 1.3, .55, 'p', { ry: s * .3 }); smoke(b, s * 1.05, 1.45, -.4, 4, s); });
    tubeBox(b, .55, 1.82, -.3, .28, .26, 1.1, 1, 1, 'd'); b.box(.06, .2, .3, .55, 1.62, -.3, 'm');
    b.cyl(.2, .14, -.45, 1.66, -.4, 'd', { seg: 10 }); b.sym(s => b.cyl(.025, 1.0, -.45 + s * .07, 1.82, -.05, 'm', { rx: HP, seg: 6 }));
    b.box(.22, .2, .3, 0, 1.6, .45, 'd'); b.box(.16, .12, .02, 0, 1.62, .6, 'g'); antenna(b, -.2, 1.62, -1.2, 1.6);
    gun(b, .1, 3.3, 1.36, 1.05, { mantlet: .4, evac: .45 }); b.meta.mh = 2.3;
  },
  /* Chonma-20: new-generation tank, angular welded turret with ERA wedges, APS radar panels, raised bustle */
  chonma(b) {
    tracks(b, 2.5, 5.2, .84, 7, .58);
    boxHull(b, 5.4, 2.0, .42, 1.1, 1.0, .3);
    b.sym(s => { b.box(.08, .46, 4.6, s * 1.58, .82, .1, 'p'); tiles(b, s, 1.63, .82, -2.0, 2.0, 6, .4); lamp(b, s * .8, 1.0, 2.5, .07); });
    b.box(1.7, .06, 1.0, 0, 1.13, -2.0, 'd'); slats(b, 1.6, .9, 0, 1.17, -2.0, 7);
    b.part('turret', [0, 1.1, -.1]);
    slabTurret(b, 1.1, -.3, 2.4, 3.4, .58, 1.0);
    b.sym(s => {
      b.ext([[-.2, 0], [.7, 0], [1.25, .2], [.7, .5], [-.2, .5]], .45, s * 1.1, 1.14, .7, 'p', { bevel: .03, ry: s * .12 });
      b.box(.04, .3, .4, s * 1.36, 1.5, -.6, 'k'); b.box(.04, .2, .3, s * 1.38, 1.5, -.6, [0x3a3f3a, 0, 0, .6, 0, .4]);
      b.cyl(.07, .5, s * 1.3, 1.5, .0, 'd', { rx: HP, seg: 8 });
    });
    cupola(b, -.5, 1.68, -.4, .28, .16, 6); hmg(b, -.5, 2.0, -.36, .9);
    b.rbox(.4, .34, .4, .5, 1.86, -.3, 'd', { r: .05 }); b.box(.28, .18, .02, .5, 1.86, -.09, 'g');
    tubeBox(b, -.95, 1.86, -1.2, .3, .3, 1.1, 2, 1, 'd');
    antenna(b, .8, 1.68, -1.5, 1.9);
    gun(b, .1, 3.7, 1.38, 1.3, { mantlet: .44, sleeve: 1 }); b.meta.mh = 2.4;
  },
});

/* ---------------------------------------------------------------- IFVs and air defence */
Object.assign(IFV, {
  /* Warrior: box hull, two-man turret with the 30 mm RARDEN cannon, bar armour round the rear */
  warrior(b) {
    tracks(b, 2.6, 5.4, .86, 6, .54);
    boxHull(b, 5.9, 2.3, .4, 1.72, 1.2, .45);
    b.sym(s => { tiles(b, s, 1.38, 1.2, -2.0, 2.0, 5, .62); slats(b, .9, 1.4, s * 1.42, 1.2, -2.6, 8, { rz: HP }); lamp(b, s * .9, 1.4, 2.85, .07); b.box(.12, .08, .03, s * 1.05, 1.5, -2.97, TAIL); });
    b.box(1.4, 1.1, .06, 0, 1.15, -2.97, 'd'); b.box(.3, .2, .03, 0, 1.4, -3.0, 'k');
    hatch(b, .6, 1.72, 1.6, .24); b.box(2.0, .04, 1.2, 0, 1.74, -1.8, 'd');
    b.part('turret', [.2, 1.72, .3]);
    b.ext([[-.9, 0], [.6, 0], [.95, .2], [.8, .55], [-.9, .55]], 1.7, .2, 1.72, .3, 'p', { bevel: .04 });
    b.sym(s => smoke(b, .2 + s * .9, 2.05, .55, 4, s));
    hatch(b, -.2, 2.27, -.1, .22); cupola(b, .55, 2.27, -.2, .24, .14, 5); b.rbox(.3, .28, .3, -.3, 2.42, .45, 'd', { r: .04 }); b.box(.2, .14, .02, -.3, 2.42, .61, 'g');
    antenna(b, .9, 2.27, -.6, 1.5);
    b.part('barrel', [.2, 2.0, 1.1], 'turret');
    b.rbox(.42, .38, .5, .2, 2.0, 1.1, 'p', { r: .05 }); b.lathe([[.06, 0], [.06, 1.9], [.08, 1.92], [.08, 2.1], [.05, 2.1]], .2, 2.0, 1.3, 'm', { seg: 10 });
    b.meta.muzzle = [.2, 2.0, 3.4]; b.meta.recoil = .08; b.meta.mh = 2.6;
  },
  /* Ajax: big angular reconnaissance hull, high turret, 40 mm CTA, sensor mast */
  ajax(b) {
    tracks(b, 2.7, 6.0, .9, 7, .58);
    boxHull(b, 6.6, 2.5, .42, 1.9, 1.3, .4);
    b.sym(s => { b.box(.08, .7, 5.0, s * 1.48, 1.25, 0, 'p'); for (let i = 0; i < 7; i++) b.box(.02, .66, .02, s * 1.525, 1.25, -2.4 + i * .8, 'd'); lamp(b, s * .95, 1.55, 3.15, .07); });
    b.box(1.5, 1.2, .06, 0, 1.2, -3.3, 'd'); hatch(b, .7, 1.9, 1.8, .24); b.box(2.2, .04, 1.6, 0, 1.92, -1.9, 'd');
    b.part('turret', [0, 1.9, .2]);
    b.ext([[-1.1, 0], [.7, 0], [1.1, .25], [.95, .66], [-1.1, .66]], 2.0, 0, 1.9, .2, 'p', { bevel: .04 });
    b.sym(s => { smoke(b, s * 1.05, 2.3, .4, 4, s); b.box(.06, .5, 1.4, s * 1.02, 2.2, -.3, 'p'); });
    b.rbox(.4, .36, .4, -.5, 2.74, -.1, 'd', { r: .05 }); b.box(.28, .2, .02, -.5, 2.74, .11, 'g');
    b.cyl(.04, .7, .6, 2.9, -.6, 'm', { seg: 6 }); b.rbox(.44, .3, .3, .6, 3.3, -.6, 'd', { r: .05 }); b.box(.3, .16, .02, .6, 3.3, -.44, 'g');
    antenna(b, -.8, 2.56, -.9, 1.6);
    b.part('barrel', [0, 2.2, 1.2], 'turret');
    b.rbox(.46, .4, .5, 0, 2.2, 1.2, 'p', { r: .05 }); b.lathe([[.065, 0], [.065, 2.0], [.085, 2.02], [.085, 2.2], [.05, 2.2]], 0, 2.2, 1.4, 'm', { seg: 10 });
    b.meta.muzzle = [0, 2.2, 3.6]; b.meta.recoil = .08; b.meta.mh = 3.3;
  },
  /* Stormer HVM: low tracked carrier with the eight-round Starstreak launcher and its sight */
  stormer(b) {
    tracks(b, 2.3, 4.6, .76, 6, .5);
    boxHull(b, 5.0, 2.2, .4, 1.4, .9, .45);
    b.sym(s => { lamp(b, s * .8, 1.15, 2.4, .07); b.box(.12, .08, .03, s * .9, 1.2, -2.52, TAIL); cb(b, .3, .28, 1.4, s * 1.0, 1.54, -1.2, 'p', .04); });
    hatch(b, .55, 1.4, 1.4, .22); b.rbox(.4, .3, .5, -.6, 1.55, 1.3, 'd', { r: .05 });
    b.part('turret', [0, 1.4, -.4]);
    b.cyl(.55, .3, 0, 1.55, -.4, 'd', { seg: 14 });
    b.part('barrel', [0, 2.0, -.4], 'turret');
    b.sym(s => { tubeBox(b, s * .62, 2.0, -.3, .48, .5, 1.5, 2, 2, 'p'); b.box(.06, .4, .4, s * .32, 1.85, -.4, 'm'); });
    b.rbox(.3, .3, .4, 0, 2.15, -.2, 'd', { r: .05 }); b.box(.2, .16, .02, 0, 2.15, .01, 'g');
    b.meta.muzzle = [.62, 2.0, .45]; b.meta.muzzle2 = [-.62, 2.0, .45]; b.meta.recoil = 0; b.meta.elev = .5; b.meta.mh = 2.5;
  },
  /* BMP-3: low hull, 100 mm gun with the coaxial 30 mm, bow machine guns */
  bmp3(b) {
    tracks(b, 2.6, 5.4, .74, 6, .5);
    b.ext([[-2.8, .38], [2.0, .38], [3.0, .72], [2.2, 1.18], [-2.7, 1.25], [-2.85, 1.0]], 2.9, 0, 0, 0, 'p', { bevel: .05 });
    b.sym(s => { b.box(.06, .3, 4.4, s * 1.5, .9, 0, RUB); lamp(b, s * 1.0, 1.0, 2.6, .07); b.cyl(.04, .5, s * 1.15, .95, 2.75, 'm', { rx: HP, seg: 6 }); b.box(.12, .08, .03, s * 1.1, 1.1, -2.86, TAIL); });
    for (let i = 0; i < 2; i++) b.box(1.0, .6, .04, (i ? -.55 : .55), .95, -2.86, 'd');
    hatch(b, .8, 1.2, 1.6, .2); hatch(b, -.8, 1.2, 1.6, .2); b.box(2.0, .04, 1.6, 0, 1.25, -1.6, 'd');
    b.part('turret', [0, 1.22, .2]);
    shell(b, S.mirror([[.25, 1.0], [.7, .85], [.95, .35], [.95, -.4], [.6, -.85], [.2, -.9]]), [[0, 1], [.12, .98], [.32, .86], [.44, .6]], 0, 1.22, .2, 'p');
    b.sym(s => smoke(b, s * .92, 1.5, .1, 3, s));
    cupola(b, -.4, 1.66, -.1, .24, .14, 5); b.rbox(.26, .24, .3, .45, 1.78, .1, 'd', { r: .04 }); b.box(.18, .12, .02, .45, 1.78, .26, 'g');
    antenna(b, -.7, 1.6, -.5, 1.5);
    b.part('barrel', [0, 1.55, 1.0], 'turret');
    b.rbox(.5, .36, .4, 0, 1.55, 1.0, 'p', { r: .05 });
    b.lathe([[.1, 0], [.1, 1.4], [.12, 1.42], [.12, 1.6], [.09, 1.6]], 0, 1.58, 1.2, 'p', { seg: 12 });
    b.lathe([[.045, 0], [.045, 1.7], [.06, 1.72], [.06, 1.84], [.035, 1.84]], .25, 1.5, 1.2, 'm', { seg: 8 });
    b.meta.muzzle = [0, 1.58, 2.8]; b.meta.muzzle2 = [.25, 1.5, 3.04]; b.meta.recoil = .12; b.meta.mh = 2.2;
  },
  /* M-2010: eight-wheeled armoured carrier on a tracked-looking low hull; open turret with a 14.5 mm and Bulsae tube */
  m2010(b) {
    const ax = [1.9, .7, -.6, -1.8]; for (const s of [-1, 1]) for (const z of ax) wheel(b, s * 1.18, .5, z, .5, .38);
    b.ext([[-2.7, .55], [1.9, .55], [2.7, .95], [2.1, 1.55], [-2.6, 1.6], [-2.75, 1.3]], 2.5, 0, 0, 0, 'p', { bevel: .05 });
    b.sym(s => { b.box(.06, .3, 4.6, s * 1.27, 1.25, 0, 'p'); lamp(b, s * .85, 1.35, 2.55, .07); b.box(.12, .08, .03, s * .9, 1.4, -2.72, TAIL); });
    hatch(b, .6, 1.58, 1.3, .2); hatch(b, -.3, 1.6, -1.6, .26); hatch(b, .5, 1.6, -1.6, .26);
    b.part('turret', [0, 1.6, .1]);
    b.cyl(.6, .32, 0, 1.76, .1, 'p', { seg: 10 });
    b.sym(s => b.box(.05, .4, .7, s * .58, 2.05, .2, 'p', { ry: s * .2 }));
    tubeBox(b, -.55, 2.1, .2, .22, .22, 1.0, 1, 1, 'd');
    b.part('barrel', [0, 2.1, .5], 'turret');
    b.box(.18, .2, .5, 0, 2.1, .5, 'm'); b.lathe([[.04, 0], [.04, 1.3], [.055, 1.32], [.055, 1.42], [.03, 1.42]], 0, 2.1, .75, 'm', { seg: 8 });
    b.meta.muzzle = [0, 2.1, 2.17]; b.meta.recoil = .05; b.meta.mh = 2.5;
  },
  /* M-1992 SPAAG: open-topped twin 30 mm mount on a tracked carrier */
  spaag(b) {
    tracks(b, 2.4, 4.8, .78, 6, .52);
    boxHull(b, 5.0, 2.2, .4, 1.38, .9, .4);
    b.sym(s => { lamp(b, s * .8, 1.15, 2.42, .07); b.box(.12, .08, .03, s * .9, 1.2, -2.52, TAIL); });
    hatch(b, .55, 1.38, 1.4, .22); b.box(1.8, .04, 1.2, 0, 1.4, -1.5, 'd'); drum(b, 0, 1.6, -2.2, .22, 1.6);
    b.part('turret', [0, 1.38, -.2]);
    b.cyl(.85, .14, 0, 1.45, -.2, 'd', { seg: 14 });
    b.sym(s => b.ext([[-.7, 0], [.6, 0], [.4, .55], [-.7, .55]], .06, s * .82, 1.5, -.2, 'p', { bevel: .01 }));
    b.box(.4, .5, .3, -.4, 1.75, -.65, OD);
    b.part('barrel', [0, 1.95, -.1], 'turret');
    b.box(.6, .34, .7, 0, 1.95, -.1, 'p');
    b.sym(s => b.lathe([[.045, 0], [.045, 1.7], [.06, 1.72], [.06, 1.85], [.03, 1.85]], s * .2, 1.97, .25, 'm', { seg: 8 }));
    b.meta.muzzle = [.2, 1.97, 2.1]; b.meta.muzzle2 = [-.2, 1.97, 2.1]; b.meta.recoil = .06; b.meta.elev = .6; b.meta.mh = 2.3;
  },
});

/* ---------------------------------------------------------------- self-propelled artillery */
Object.assign(SPG, {
  /* M270 MLRS: tracked carrier, armoured three-man cab, two six-round pods on the traversing launcher */
  mlrs(b) {
    tracks(b, 2.6, 6.2, .8, 6, .52);
    boxHull(b, 6.8, 2.4, .4, 1.1, .8, .5);
    b.rbox(2.6, 1.2, 1.6, 0, 1.7, 2.3, 'p', { r: .08 }); b.box(2.2, .4, .03, 0, 2.0, 3.11, 'g'); b.sym(s => { lamp(b, s * 1.0, 1.25, 3.1, .07); b.box(.03, .3, .8, s * 1.3, 2.0, 2.3, 'g'); });
    hatch(b, .6, 2.3, 2.2, .2); antenna(b, -1.1, 2.3, 1.7, 1.6);
    b.part('turret', [0, 1.1, -1.2]);
    b.box(2.5, .3, 3.6, 0, 1.25, -1.2, 'd');
    b.part('barrel', [0, 1.4, -2.8], 'turret');
    b.sym(s => { tubeBox(b, s * .66, 2.1, -1.2, 1.2, 1.0, 4.0, 3, 2, 'p'); b.box(1.3, .03, 3.9, s * .66, 2.61, -1.2, 'd'); });
    b.box(.4, .8, .4, 0, 1.8, -2.8, 'm');
    b.meta.muzzle = [.66, 2.1, .8]; b.meta.muzzle2 = [-.66, 2.1, .8]; b.meta.recoil = 0; b.meta.elev = .5; b.meta.mh = 3.1;
  },
  /* Koksan: 170 mm gun, the longest barrel on the field, on an open tracked chassis with spades */
  koksan(b) {
    tracks(b, 2.6, 6.0, .8, 6, .52);
    boxHull(b, 6.4, 2.4, .4, 1.2, .9, .45);
    b.rbox(2.2, .9, 1.2, 0, 1.6, 2.3, 'p', { r: .08 }); b.box(1.8, .3, .03, 0, 1.85, 2.91, 'g'); b.sym(s => lamp(b, s * .9, 1.2, 3.0, .07));
    b.box(2.2, .12, 1.8, 0, .7, -3.4, 'd', { rx: -.6 }); b.sym(s => bar(b, [s * .8, 1.0, -2.8], [s * .8, .6, -3.6], .06, 'm', 6));
    b.box(2.0, .5, 1.4, 0, 1.45, -1.4, 'p');
    b.part('turret', [0, 1.7, -.6]);
    b.sym(s => b.ext([[-1.2, 0], [.5, 0], [.3, 1.0], [-1.0, 1.0]], .12, s * .6, 1.7, -.6, 'p', { bevel: .02 }));
    b.box(1.2, .4, 1.8, 0, 1.9, -1.0, 'd');
    b.part('barrel', [0, 2.35, -.4], 'turret');
    b.rbox(.6, .6, 1.4, 0, 2.35, -.6, 'p', { r: .06 });
    b.lathe([[.16, 0], [.16, 1.5], [.12, 1.6], [.11, 7.0], [.15, 7.1], [.15, 7.6], [.1, 7.6]], 0, 2.35, -.2, 'p', { seg: 12 });
    b.sym(s => b.cyl(.06, 1.4, s * .22, 2.6, -.2, 'm', { rx: HP, seg: 8 }));
    b.meta.muzzle = [0, 2.35, 7.4]; b.meta.recoil = .5; b.meta.elev = .35; b.meta.mh = 2.8;
  },
});

/* ---------------------------------------------------------------- light vehicles */
Object.assign(CAR, {
  /* Jackal: open-topped long-range patrol vehicle with a roll cage, .50 cal ring and stowage everywhere */
  jackal(b) {
    for (const s of [-1, 1]) for (const z of [-1.5, 1.55]) wheel(b, s * 1.02, .52, z, .52, .38);
    b.ext([[-2.3, .6], [2.25, .6], [2.45, .9], [1.0, 1.15], [-2.3, 1.15]], 2.0, 0, 0, 0, 'p', { bevel: .04 });
    b.ext([[.9, 1.15], [2.3, .95], [2.3, 1.05], [.95, 1.3]], 1.9, 0, 0, 0, 'p', { bevel: .03 });
    b.sym(s => { lamp(b, s * .75, .92, 2.4, .07); b.box(.1, .07, .03, s * .9, 1.0, -2.31, TAIL); rail(b, [[s * .9, 1.15, .7], [s * .85, 2.05, .4], [s * .85, 2.05, -1.4], [s * .9, 1.15, -1.8]], .035, 'd'); spare(b, s * 1.05, 1.0, -.8, .5, .34); });
    bar(b, [-.85, 2.05, .4], [.85, 2.05, .4], .035, 'd'); bar(b, [-.85, 2.05, -1.4], [.85, 2.05, -1.4], .035, 'd');
    b.box(1.6, .04, .5, 0, 1.55, .95, 'g', { rx: -.3 });
    for (const [x, z] of [[-.4, -1.9], [.4, -1.9], [0, -1.4]]) b.rbox(.6, .4, .5, x, 1.38, z, CRATE, { r: .04 });
    b.rbox(.4, .35, .4, .55, 1.32, .3, CANVAS, { r: .1 });
    b.part('turret', [0, 1.6, -.4]);
    b.torus(.42, .03, 0, 1.6, -.4, 'm', { rx: HP, seg: 14 });
    b.part('barrel', [0, 2.05, -.2], 'turret');
    m2(b, 2.05, -.3);
    b.meta.muzzle = [0, 2.06, 1.0]; b.meta.recoil = .06; b.meta.mh = 2.4;
  },
  /* GAZ Tigr: tall boxy 4x4, flat armoured glass, roof hatch with a PKP */
  tigr(b) {
    for (const s of [-1, 1]) for (const z of [-1.55, 1.6]) wheel(b, s * 1.05, .52, z, .52, .4);
    b.ext([[-2.5, .6], [2.25, .6], [2.55, .85], [2.5, 1.3], [1.2, 1.45], [.9, 2.25], [-2.45, 2.25], [-2.55, 2.0]], 2.3, 0, 0, 0, 'p', { bevel: .06 });
    b.box(1.9, .55, .04, 0, 1.85, 1.08, 'g', { rx: -.4 });
    b.sym(s => { b.box(.03, .44, 2.6, s * 1.16, 1.8, -.5, 'g'); lamp(b, s * .85, 1.1, 2.55, .08); b.box(.12, .08, .03, s * 1.0, 1.4, -2.56, TAIL); b.box(.06, .24, .14, s * 1.25, 1.7, 1.05, 'k'); });
    b.box(1.6, .5, .4, 0, .95, 2.55, 'd'); for (let i = 0; i < 6; i++) b.box(1.5, .03, .03, 0, .78 + i * .07, 2.76, 'k');
    spare(b, .55, 1.4, -2.65, .5, .34);
    b.part('turret', [0, 2.25, -.6]);
    hatch(b, 0, 2.25, -.6, .32); b.sym(s => b.box(.04, .28, .4, s * .3, 2.42, -.45, 'p'));
    b.part('barrel', [0, 2.5, -.5], 'turret');
    b.box(.1, .12, .5, 0, 2.5, -.5, 'k'); b.cyl(.022, .8, 0, 2.5, .15, 'm', { rx: HP, seg: 6 });
    b.meta.muzzle = [0, 2.5, .55]; b.meta.recoil = .04; b.meta.mh = 2.7;
  },
});

/* ---------------------------------------------------------------- trucks and truck-mounted systems */
/* 8x8 truck chassis with a forward cab: returns nothing, leaves the bed from z = 1.0 back to -3.6 */
function eight(b, col = 'p', cz = 2.65) {
  chassis(b, -4.2, 3.4, [-3.0, -1.7, 1.0, 2.3], 1.12, .58, .44);
  cab(b, cz, 2.4, 1.3, 1.5, 1.15, col);
  b.box(2.4, .12, 5.2, 0, 1.12, -1.4, 'd');
  b.sym(s => { b.box(.08, .1, 1.2, s * 1.15, .95, -2.4, 'k'); b.box(.06, .2, .05, s * 1.0, 1.0, -4.0, TAIL); });
}
Object.assign(TRUCK, {
  /* Archer: 155 mm L52 on a Volvo A30 dump-truck chassis, armoured cab, roof machine gun station */
  archer(b) {
    chassis(b, -4.0, 3.2, [-3.0, -1.6, 2.2], 1.15, .62, .5);
    b.rbox(2.5, 1.5, 1.8, 0, 1.95, 2.4, 'p', { r: .1 }); b.box(2.1, .55, .03, 0, 2.3, 3.31, 'g', { rx: -.1 }); b.sym(s => { lamp(b, s * .9, 1.4, 3.32, .07); b.box(.03, .4, .8, s * 1.26, 2.3, 2.4, 'g'); });
    b.rbox(.4, .3, .4, -.6, 2.85, 2.2, 'd', { r: .05 }); b.cyl(.02, .6, -.6, 2.85, 2.7, 'm', { rx: HP, seg: 6 });
    b.box(2.3, .9, 4.0, 0, 1.6, -1.4, 'p'); b.box(2.2, .14, 1.0, 0, .6, -3.6, 'd', { rx: -.5 });
    b.part('turret', [0, 2.05, -2.2]);
    b.rbox(1.6, .9, 2.0, 0, 2.5, -2.2, 'p', { r: .08 });
    b.part('barrel', [0, 2.7, -1.4], 'turret');
    b.lathe([[.12, 0], [.12, 1.0], [.1, 1.1], [.09, 5.6], [.14, 5.7], [.14, 6.1], [.08, 6.1]], 0, 2.7, -1.6, 'p', { seg: 12 });
    b.meta.muzzle = [0, 2.7, 4.4]; b.meta.recoil = .4; b.meta.elev = .35; b.meta.mh = 3.2;
  },
  /* DragonFire: 50 kW laser director on a MAN truck, with its power pack and cooling */
  dragonfire(b) {
    eight(b);
    b.rbox(2.2, 1.3, 2.4, 0, 1.85, -.3, 'p', { r: .06 }); for (let i = 0; i < 8; i++) b.box(.03, 1.0, .04, 1.11, 1.85, -1.3 + i * .28, 'k');
    b.rbox(1.8, .8, 1.2, 0, 1.6, -3.3, 'd', { r: .06 }); b.cyl(.1, .6, .6, 2.2, -3.4, 'm', { seg: 8 });
    b.part('turret', [0, 2.5, -1.8]);
    b.cyl(.55, .35, 0, 2.65, -1.8, 'd', { seg: 14 });
    b.part('barrel', [0, 3.3, -1.8], 'turret');
    b.sym(s => b.box(.12, .7, .5, s * .55, 3.1, -1.8, 'p'));
    b.lathe([[.001, -.5], [.3, -.5], [.4, -.2], [.4, .45], [.35, .5], [.001, .5]], 0, 3.3, -1.8, 'p', { seg: 16 });
    b.cyl(.28, .03, 0, 3.3, -1.28, [0x3a7aff, 0, 0, .5, .6, .1], { rx: HP, seg: 14 });
    b.meta.muzzle = [0, 3.3, -1.25]; b.meta.recoil = 0; b.meta.elev = .8; b.meta.mh = 3.8;
  },
  /* Pantsir-S1: KamAZ 8x8, radar and two six-tube missile banks around twin 30 mm cannons */
  pantsir(b) {
    eight(b);
    b.rbox(2.3, 1.1, 1.6, 0, 1.75, .1, 'p', { r: .06 }); b.rbox(2.2, .9, 1.0, 0, 1.6, -3.4, 'd', { r: .06 });
    b.part('turret', [0, 2.3, -1.6]);
    b.rbox(1.4, .8, 1.6, 0, 2.7, -1.6, 'p', { r: .08 });
    b.part('radar', [0, 3.5, -2.0], 'turret');
    b.box(1.5, .8, .12, 0, 3.6, -2.2, 'd'); b.box(1.3, .6, .02, 0, 3.6, -2.13, [0x5a6050, 0, 0, .4, 0, .5]); b.cyl(.06, .4, 0, 3.15, -2.2, 'm', { seg: 6 });
    b.part('barrel', [0, 2.8, -1.4], 'turret');
    b.sym(s => {
      for (let j = 0; j < 2; j++) for (let i = 0; i < 3; i++) b.cyl(.09, 2.2, s * (1.0 + i * .2), 2.75 + j * .22, -1.4, 'p', { rx: HP, seg: 8 });
      b.box(.3, .3, 1.0, s * .55, 2.6, -1.2, 'd'); b.lathe([[.04, 0], [.04, 1.6], [.06, 1.62], [.06, 1.75], [.03, 1.75]], s * .55, 2.6, -.7, 'm', { seg: 8 });
    });
    b.meta.muzzle = [1.2, 2.86, -.3]; b.meta.muzzle2 = [-1.2, 2.86, -.3]; b.meta.recoil = 0; b.meta.elev = .6; b.meta.mh = 4.0;
  },
  /* Krasukha-4: broadband jammer, a huge folding dish antenna on a BAZ 8x8 */
  krasukha(b) {
    eight(b, 'p', 2.7);
    b.rbox(2.3, 1.5, 3.8, 0, 1.95, -1.6, 'p', { r: .06 }); b.box(2.2, .03, 3.6, 0, 2.71, -1.6, 'd');
    b.part('radar', [0, 2.7, -1.6]);
    b.cyl(.3, .4, 0, 2.9, -1.6, 'm', { seg: 10 });
    b.lathe([[.001, -.05], [1.0, .1], [1.6, .4], [1.7, .45], [.001, .05]], 0, 3.4, -1.0, 'd', { seg: 20, rx: -.5 });
    b.lathe([[.001, -.02], [.96, .12], [1.55, .41], [.001, .02]], 0, 3.42, -.96, [0xb8bcb0, 0, 0, .3, 0, .5], { seg: 20, rx: -.5 });
    bar(b, [0, 3.4, -1.0], [0, 3.6, .3], .04, 'm', 6); b.cyl(.1, .3, 0, 3.6, .35, 'd', { rx: HP - .5, seg: 8 });
    b.meta.mh = 4.6;
  },
  /* Bulsae-4: long-range anti-tank missile turret, eight tubes, on a 4x4 armoured carrier */
  bulsae(b) {
    for (const s of [-1, 1]) for (const z of [-1.6, 1.55]) wheel(b, s * 1.12, .55, z, .55, .4);
    b.ext([[-2.7, .6], [2.2, .6], [2.8, .95], [2.4, 1.6], [-2.6, 1.65], [-2.75, 1.35]], 2.4, 0, 0, 0, 'p', { bevel: .05 });
    b.box(1.8, .4, .04, 0, 1.6, 2.45, 'g', { rx: -.6 }); b.sym(s => { lamp(b, s * .85, 1.25, 2.72, .07); b.box(.12, .08, .03, s * .9, 1.4, -2.72, TAIL); });
    b.part('turret', [0, 1.65, -.8]);
    b.cyl(.5, .3, 0, 1.8, -.8, 'd', { seg: 12 });
    b.part('barrel', [0, 2.3, -.8], 'turret');
    tubeBox(b, 0, 2.35, -.7, 1.5, .6, 1.8, 4, 2, 'p'); b.rbox(.3, .28, .3, .95, 2.35, -.2, 'd', { r: .04 });
    b.meta.muzzle = [0, 2.35, .2]; b.meta.recoil = 0; b.meta.elev = .25; b.meta.mh = 2.8;
  },
  /* KN-25: 600 mm super-large rocket launcher, four huge tubes on a wheeled TEL */
  kn25(b) {
    eight(b, 'p', 2.7);
    b.part('turret', [0, 1.2, -1.0]);
    b.box(2.2, .3, 1.0, 0, 1.35, -2.8, 'd');
    b.part('barrel', [0, 1.6, -2.8], 'turret');
    for (let j = 0; j < 2; j++) for (let i = 0; i < 2; i++) {
      const x = (i - .5) * .78, y = 2.05 + j * .74;
      b.lathe([[.001, -2.6], [.36, -2.6], [.37, 2.2], [.34, 2.3], [.001, 2.3]], x, y, -1.0, 'p', { seg: 14 }); b.cyl(.31, .03, x, y, 1.31, 'k', { rx: HP, seg: 12 });
    }
    b.box(1.8, .08, 4.6, 0, 1.68, -1.1, 'd');
    b.meta.muzzle = [.39, 2.05, 1.3]; b.meta.muzzle2 = [-.39, 2.79, 1.3]; b.meta.recoil = 0; b.meta.elev = .4; b.meta.mh = 3.6;
  },
});

/* ---------------------------------------------------------------- helicopters and the An-2 */
Object.assign(HELI, {
  /* Wildcat: compact naval/army helicopter, four-blade rotor, skids replaced by wheels, sensor ball on the nose */
  wildcat(b) {
    const P1 = [0x56605a, 0, 0, .3, 0, .55], P2 = [0x434b46, 0, 0, .3, 0, .55];
    b.loft(spl([[2.5, .1, .4, .55], [2.2, .9, .2, 1.1], [1.4, 1.5, .1, 1.55], [0, 1.6, .1, 1.7], [-1.2, 1.4, .3, 1.6], [-2.0, .5, .9, 1.4]]).map(q => fus(...q, 2.6)), 0, 0, 0, P1, { crease: 1.0 });
    b.loft([fus(-1.9, .5, .9, 1.4), fus(-4.8, .2, 1.15, 1.35)], 0, 0, 0, P1, { crease: 1.0 });
    fin(b, [{ y: 1.2, x: 0, z: -4.2, c: 1.1, t: .1 }, { y: 2.4, x: 0, z: -4.7, c: .7, t: .1 }], P2);
    foil(b, [{ x: -1.0, y: 1.3, z: -4.0, c: .6, t: .08 }, { x: 1.0, y: 1.3, z: -4.0, c: .6, t: .08 }], P2);
    b.box(1.2, .5, .03, 0, 1.2, 2.2, 'g', { rx: -.7 }); b.sym(s => { b.box(.03, .5, .8, s * .76, 1.15, 1.5, 'g'); tyre(b, s * .9, .25, -.2, .25, .16); });
    tyre(b, 0, .2, 1.8, .2, .14); b.sph(.22, 0, .45, 2.5, 'd', { seg: 10 });
    b.rbox(1.0, .5, 1.6, 0, 1.95, -.2, P2, { r: .15 });
    rotor(b, 'rotor', 0, 2.5, 0, 5.4, 4);
    tailRotor(b, .25, 2.0, -4.6, .9, [0, HP]);
    b.meta.muzzle = [.8, .9, 1.0]; b.meta.mh = 2.8;
  },
  /* Ka-52: coaxial rotors, side-by-side cockpit, stub wings with rockets and Vikhr tubes */
  ka52(b) {
    const P1 = [0x4a5240, 0, 0, .3, 0, .55], P2 = [0x3a4030, 0, 0, .3, 0, .55];
    b.loft(spl([[3.6, .1, .8, .95], [3.2, .9, .55, 1.4], [2.2, 1.5, .4, 1.9], [.8, 1.6, .35, 2.0], [-.8, 1.5, .5, 1.9], [-2.0, .8, .9, 1.6]]).map(q => fus(...q, 2.6)), 0, 0, 0, P1, { crease: 1.0 });
    b.loft([fus(-1.9, .8, .9, 1.6), fus(-5.6, .3, 1.2, 1.5)], 0, 0, 0, P1, { crease: 1.0 });
    b.box(1.3, .6, .03, 0, 1.75, 2.6, 'g', { rx: -.8 }); b.sym(s => b.box(.03, .5, 1.2, s * .78, 1.6, 2.0, 'g'));
    fin(b, [{ y: 1.1, x: 0, z: -5.0, c: 1.2, t: .1 }, { y: 2.3, x: 0, z: -5.6, c: .8, t: .1 }], P2);
    b.sym(s => {
      fin(b, [{ y: .9, x: s * 1.5, z: -5.0, c: .8, t: .08 }, { y: 1.9, x: s * 1.5, z: -5.3, c: .6, t: .08 }], P2);
      foil(b, [{ x: s * 1.5, y: 1.35, z: -4.8, c: .5, t: .08 }, { x: 0, y: 1.35, z: -4.8, c: .5, t: .08 }], P2);
      foil(b, [{ x: s * .75, y: 1.2, z: .6, c: 1.1, t: .1 }, { x: s * 2.5, y: 1.15, z: .4, c: .8, t: .1 }], P2);
      rocketPod(b, s * 1.5, .95, .1, .22, 1.4); tubeBox(b, s * 2.3, .95, .0, .3, .3, 1.8, 2, 2, 'd');
      tyre(b, s * 1.0, .3, -.2, .3, .18);
    });
    tyre(b, 0, .28, 2.6, .25, .15); b.sph(.25, 0, .75, 3.5, 'd', { seg: 10 });
    b.rbox(1.1, .6, 1.8, 0, 2.2, 0, P2, { r: .15 });
    rotor(b, 'rotor', 0, 2.7, 0, 7.0, 3);
    rotor(b, 'rotor2', 0, 3.6, 0, 7.0, 3, null, { dir: -1, mast: .9, a0: PI / 3 });
    b.cyl(.06, .8, .7, .9, 1.6, 'm', { rx: HP, seg: 6 });
    b.meta.muzzle = [.7, .9, 2.0]; b.meta.mh = 3.9;
  },
  /* An-2: big single-engine biplane, fabric wings with struts, fixed tailwheel gear (flies low and slow over the line) */
  an2(b) {
    const P1 = [0x6a6e4c, 0, 0, .1, 0, .7], P2 = [0x565a3c, 0, 0, .1, 0, .7];
    b.loft(spl([[4.6, .5, 1.4, 1.9], [4.0, 1.4, .9, 2.4], [2.6, 1.6, .7, 2.6], [0, 1.6, .7, 2.6], [-3.0, 1.0, 1.1, 2.3], [-6.0, .3, 1.7, 2.1]]).map(q => fus(...q, 2.6)), 0, 0, 0, P1, { crease: 1.0 });
    b.lathe([[.001, 0], [.55, 0], [.75, .4], [.72, .8], [.001, .8]], 0, 1.65, 4.2, 'd', { seg: 14 });
    prop(b, 0, 1.65, 5.15, 1.6, 4, .3);
    b.part('body');
    b.box(1.2, .5, .03, 0, 2.6, 2.9, 'g', { rx: -.5 });
    b.sym(s => {
      foil(b, [{ x: 0, y: 2.75, z: 2.6, c: 2.4, t: .1 }, { x: s * 9.0, y: 2.8, z: 2.5, c: 2.2, t: .1 }], P1);
      foil(b, [{ x: s * .6, y: .7, z: 2.4, c: 2.0, t: .1 }, { x: s * 7.0, y: .9, z: 2.3, c: 1.8, t: .1 }], P2);
      for (const x of [3.5, 6.5]) { bar(b, [s * x, .85, 1.8], [s * x, 2.75, 1.8], .04, 'm'); bar(b, [s * x, .85, .9], [s * x, 2.75, .9], .04, 'm'); }
      tyre(b, s * 1.4, .45, 2.5, .45, .2); bar(b, [s * .5, .9, 2.5], [s * 1.4, .45, 2.5], .05, 'k');
      foil(b, [{ x: 0, y: 1.95, z: -5.0, c: 1.2, t: .08 }, { x: s * 2.6, y: 1.95, z: -5.2, c: .9, t: .08 }], P1);
    });
    fin(b, [{ y: 1.9, x: 0, z: -4.8, c: 1.6, t: .08 }, { y: 3.6, x: 0, z: -5.6, c: .9, t: .08 }], P2);
    tyre(b, 0, .28, -5.6, .2, .1);
    b.meta.muzzle = [0, 1.6, 4.0]; b.meta.mh = 3.6;
  },
});

/* ---------------------------------------------------------------- jets */
/* delta / swept fighter from a few numbers: fuselage rows, wing root and tip, fins */
function fighter(b, c) {
  const { B1, B2, rows, wing, fins, canard, tail, nozzles, intake, canopy } = c;
  b.loft(spl(rows).map(q => fus(...q, 2.3)), 0, 0, 0, B1, { crease: 1.0 });
  b.loft(spl(canopy).map(q => fus(...q, 2, 0, 20)), 0, 0, 0, [0x6f8fa0, 0, 0, .95, 0, .1], { crease: 1.2 });
  b.sym(s => {
    foil(b, [{ ...wing[0], x: s * wing[0].x }, { ...wing[1], x: s * wing[1].x }], B1);
    foil(b, [{ ...wing[1], x: s * wing[1].x, t: wing[1].t + .006 }, { ...wing[1], x: s * (wing[1].x + .05), c: wing[1].c * .9 }], 't');
    if (canard) foil(b, [{ ...canard[0], x: s * canard[0].x }, { ...canard[1], x: s * canard[1].x }], B2);
    if (tail) foil(b, [{ ...tail[0], x: s * tail[0].x }, { ...tail[1], x: s * tail[1].x }], B2);
    if (fins.length === 2) fin(b, [{ ...fins[0], x: s * fins[0].x }, { ...fins[1], x: s * fins[1].x }], B2);
    if (intake) b.loft([{ at: intake.z0, pts: S.rr(intake.w, intake.h, .08, intake.y, s * intake.x) }, { at: intake.z1, pts: S.rr(intake.w * .9, intake.h * .9, .1, intake.y, s * intake.x * .8) }], 0, 0, 0, B1, { crease: .8 });
    missile(b, s * (wing[1].x - .1), wing[1].y - .12, wing[1].z - wing[1].c * .9, 1.6, .05, [0xd8dde2, 0, 0, .2, 0, .5]);
    missile(b, s * wing[1].x * .55, wing[0].y - .3, wing[0].z - wing[0].c * .6, 2.2, .07, [0xd8dde2, 0, 0, .2, 0, .5], [[.02, 3, .12], [.5, 3.6, .14]]);
  });
  if (fins.length === 1) fin(b, fins[0], B2);
  for (const [x, y, z] of nozzles) { b.lathe([[.34, 0], [.36, -.1], [.32, -.6], [.28, -.6], [.3, -.1]], x, y, z, [0x3e4246, 0, 0, .85, 0, .4], { seg: 14 }); b.cyl(.27, .03, x, y, z - .5, glow(0xff7a30), { rx: HP, seg: 12 }); }
  b.meta.exhaust = nozzles.map(([x, y, z]) => [x, y, z - .7]); b.meta.muzzle = [wing[0].x, wing[0].y, wing[0].z]; b.meta.muzzle2 = [-wing[0].x, wing[0].y, wing[0].z]; b.meta.mh = 2.6;
}
Object.assign(JET, {
  /* Typhoon: canard delta, chin intake, single fin, RAF grey */
  typhoon(b) {
    const B1 = [0x8a929a, 0, 0, .4, 0, .5], B2 = [0x6e767e, 0, 0, .4, 0, .5];
    fighter(b, {
      B1, B2,
      rows: [[5.6, .05, .85, .9], [5.0, .5, .65, 1.1], [4.0, .9, .55, 1.3], [2.5, 1.1, .45, 1.4], [0, 1.2, .45, 1.35], [-2.5, 1.2, .5, 1.3], [-4.0, 1.0, .55, 1.25]],
      canopy: [[4.2, .1, 1.15, 1.2], [3.7, .5, 1.15, 1.55], [3.0, .55, 1.2, 1.6], [2.3, .2, 1.25, 1.35]],
      wing: [{ x: .6, y: .7, z: 1.4, c: 4.6, t: .045 }, { x: 4.6, y: .65, z: -2.6, c: 1.2, t: .04 }],
      canard: [{ x: .6, y: 1.05, z: 4.1, c: .9, t: .04 }, { x: 1.6, y: 1.05, z: 3.7, c: .5, t: .04 }],
      fins: [[{ y: 1.3, x: 0, z: -1.5, c: 2.6, t: .05 }, { y: 3.3, x: 0, z: -3.6, c: .9, t: .05 }]],
      intake: { x: .45, y: .4, w: .7, h: .5, z0: 2.4, z1: 0 },
      nozzles: [[.4, .75, -4.0], [-.4, .75, -4.0]],
    });
  },
  /* Su-57: wide blended body, twin canted fins, all-moving tails, rectangular intakes far apart */
  su57(b) {
    const B1 = [0x7a8a8e, 0, 0, .45, 0, .45], B2 = [0x52606a, 0, 0, .45, 0, .45];
    fighter(b, {
      B1, B2,
      rows: [[6.2, .05, .8, .85], [5.4, .6, .62, 1.05], [4.0, 1.2, .5, 1.25], [2.0, 2.0, .45, 1.3], [0, 2.4, .45, 1.3], [-2.5, 2.2, .5, 1.2], [-4.6, 1.6, .6, 1.1]],
      canopy: [[4.8, .1, 1.05, 1.1], [4.2, .55, 1.05, 1.45], [3.4, .6, 1.1, 1.5], [2.6, .2, 1.2, 1.3]],
      wing: [{ x: 1.0, y: .8, z: 1.0, c: 4.6, t: .04 }, { x: 4.9, y: .78, z: -2.4, c: 1.3, t: .035 }],
      canard: [{ x: 1.0, y: .9, z: 3.4, c: 1.4, t: .035 }, { x: 1.9, y: .9, z: 2.6, c: .5, t: .035 }],
      tail: [{ x: 1.4, y: .8, z: -3.4, c: 1.8, t: .035 }, { x: 3.2, y: .8, z: -4.6, c: .8, t: .035 }],
      fins: [{ y: 1.2, x: .8, z: -2.6, c: 2.0, t: .04 }, { y: 2.8, x: 1.25, z: -3.9, c: .8, t: .04 }],
      intake: { x: 1.0, y: .45, w: .8, h: .55, z0: 2.8, z1: .2 },
      nozzles: [[.75, .65, -4.6], [-.75, .65, -4.6]],
    });
  },
  /* MiG-29: twin fins, ogival LERX, under-wing intakes, Korean grey-green */
  mig29(b) {
    const B1 = [0x8a948a, 0, 0, .35, 0, .5], B2 = [0x667066, 0, 0, .35, 0, .5];
    fighter(b, {
      B1, B2,
      rows: [[5.4, .05, .8, .85], [4.6, .6, .6, 1.05], [3.4, .9, .5, 1.25], [1.6, 1.6, .45, 1.3], [0, 2.0, .45, 1.25], [-2.5, 1.9, .5, 1.15], [-4.2, 1.5, .55, 1.05]],
      canopy: [[4.0, .1, 1.1, 1.15], [3.5, .5, 1.12, 1.5], [2.7, .52, 1.15, 1.52], [2.0, .2, 1.2, 1.3]],
      wing: [{ x: 1.0, y: .8, z: .8, c: 3.6, t: .045 }, { x: 4.6, y: .75, z: -1.6, c: 1.1, t: .04 }],
      tail: [{ x: 1.2, y: .8, z: -3.0, c: 1.6, t: .035 }, { x: 2.9, y: .8, z: -4.0, c: .7, t: .035 }],
      fins: [{ y: 1.2, x: .95, z: -2.0, c: 2.0, t: .045 }, { y: 2.9, x: 1.2, z: -3.3, c: .8, t: .045 }],
      intake: { x: .8, y: .35, w: .7, h: .5, z0: 2.4, z1: 0 },
      nozzles: [[.7, .55, -4.2], [-.7, .55, -4.2]],
    });
  },
});

/* ---------------------------------------------------------------- drones */
Object.assign(DRONE, {
  /* Orlan-10: small pusher-prop recon drone, high wing, twin-boom-less tail */
  orlan(b) {
    const W = [0x8a8e84, 0, 0, .2, 0, .5], W2 = [0x6a6e64, 0, 0, .2, 0, .5];
    b.loft(spl([[1.4, .05, .25, .3], [1.1, .3, .15, .5], [0, .34, .12, .52], [-1.2, .14, .25, .42]]).map(q => fus(...q, 2.2)), 0, 0, 0, W, { crease: 1.0 });
    b.sym(s => foil(b, [{ x: 0, y: .52, z: .4, c: .5, t: .12 }, { x: s * 1.6, y: .58, z: .35, c: .4, t: .1 }], W));
    fin(b, [{ y: .35, x: 0, z: -.9, c: .5, t: .08 }, { y: .8, x: 0, z: -1.15, c: .3, t: .08 }], W2);
    b.sym(s => foil(b, [{ x: 0, y: .35, z: -.95, c: .35, t: .08 }, { x: s * .5, y: .35, z: -1.0, c: .28, t: .08 }], W2));
    b.sph(.09, 0, .12, .9, 'g', { seg: 8 });
    prop(b, 0, .3, -1.25, .3, 2, .08);
    b.meta.mh = .9;
  },
  /* Lancet: loitering munition, two sets of X wings on a slim body (k: North Korean copy in darker paint) */
  lancet(b, o = {}) {
    const W = o.kpa ? [0x5c6448, 0, 0, .2, 0, .55] : [0x7c8478, 0, 0, .2, 0, .5], W2 = o.kpa ? [0x484e38, 0, 0, .2, 0, .55] : [0x5e665a, 0, 0, .2, 0, .5];
    b.lathe([[.001, -.8], [.09, -.75], [.1, -.4], [.1, .6], [.07, .8], [.001, .86]], 0, .3, 0, W, { seg: 10 });
    b.sph(.06, 0, .3, .85, 'g', { seg: 8 });
    for (const [z, sp, c] of [[.45, .65, .2], [-.45, .75, .22]]) for (const a of [PI / 4, -PI / 4]) b.box(sp * 2, .015, c, 0, .3, z, W2, { rz: a });
    prop(b, 0, .3, -.82, .16, 2, .05);
    b.meta.mh = .8;
  },
});
