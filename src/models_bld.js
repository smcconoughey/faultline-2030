import { MB } from './kit.js';
import { F, CS } from './data.js';
import { HP, PI, TAU } from './util.js';

const CONC = 0x9a9890, CONC2 = 0x7f7d76, ASPH = 0x3c3d40, RUST = 0x7a4a30, TIN = 0x8f989c, MUD = 0xb89c6e, MUD2 = 0xa0855c, TARP = 0x4f7386, SAND = 0xb9a67c, CRATE = 0x8f7038, RED = 0xa83226;
const lamp = c => [c, 0, 0, 0, 1.5, .3];

const slab = (b, S, col = CONC) => { b.box(S * .98, 2.2, S * .98, 0, -1.0, 0, col, { rough: .95 }); };
function hesco(b, x, z, len, ry = 0, h = 1.1) { const n = Math.max(1, Math.round(len / 1.2)); for (let i = 0; i < n; i++) { const o = (i - (n - 1) / 2) * 1.2; b.rbox(1.12, h, 1.0, x + Math.cos(ry) * o, .1 + h / 2, z - Math.sin(ry) * o, SAND, { ry, r: .12, rough: .95 }); } }
function sandbags(b, x, z, R, a0 = 0, a1 = TAU, rows = 3) { for (let r = 0; r < rows; r++) { const n = Math.round(R * (a1 - a0) / .62); for (let i = 0; i < n; i++) { const a = a0 + (i + (r % 2) * .5) * (a1 - a0) / n; b.rbox(.62, .26, .36, x + Math.sin(a) * R, .22 + r * .24, z + Math.cos(a) * R, r % 2 ? 0xa8946c : 0x9c8860, { ry: a, r: .1, rough: 1 }); } } }
function container(b, x, y, z, col, ry = 0, L = 3.6) { b.rbox(1.5, 1.5, L, x, y + .75, z, col, { ry, r: .04, rough: .6, metal: .3 }); for (let i = -3; i <= 3; i++) b.box(1.54, 1.3, .05, x + Math.sin(ry) * i * L / 8, y + .75, z + Math.cos(ry) * i * L / 8, col, { ry, rough: .7 }); }
function mast(b, x, y, z, h, guy = true) { b.cyl(.06, h, x, y + h / 2, z, 'm', { seg: 5 }); for (let i = 1; i <= 3; i++) b.box(.5 - i * .1, .03, .03, x, y + h * (.5 + i * .14), z, 'm'); b.box(.1, .1, .1, x, y + h, z, lamp(0xff3020)); }
function dish(b, x, y, z, r, part, ry = 0) { if (part) b.part(part, [x, y, z]); b.cyl(.12 * r, .5 * r, x, y + .25 * r, z, 'd', { seg: 6 }); b.sph(r, x, y + r * .9, z, 'w', { half: 1, sy: .45, rx: PI - .9, ry, seg: 12 }); b.cyl(.03 * r, r * .8, x + Math.sin(ry) * r * .3, y + r * 1.25, z + Math.cos(ry) * r * .3, 'm', { rx: .9, ry, seg: 4 }); if (part) b.part('body'); }
function door(b, x, y, z, w, h, ry = 0, col = 'd') { b.box(w, h, .12, x, y + h / 2, z, col, { ry }); for (let i = 1; i < 5; i++) b.box(w, .04, .14, x, y + i * h / 5, z, 'k', { ry }); }
function windows(b, x, y, z, w, n, ry = 0, lit = false) { for (let i = 0; i < n; i++) { const o = (i - (n - 1) / 2) * w / n; b.box(w / n * .6, .5, .06, x + Math.cos(ry) * o, y, z - Math.sin(ry) * o, lit ? [0x9fd8ff, 0, 0, 0, .5, .2] : 'g', { ry }); } }
function flag(b, x, y, z, h = 4) { b.cyl(.05, h, x, y + h / 2, z, 's', { seg: 5 }); b.box(1.3, .8, .04, x + .68, y + h - .45, z, 't'); }
function stack(b, x, y, z, r, h, col = CONC2) { b.cyl(r, h, x, y + h / 2, z, col, { rt: .8, seg: 10, rough: .9 }); b.cyl(r * .86, .16, x, y + h, z, 'k', { seg: 10 }); b.cyl(r * .84, .3, x, y + h * .8, z, RED, { seg: 10 }); }
function tin(b, w, d, x, y, z, col = TIN, rx = 0) { b.box(w, .08, d, x, y, z, col, { rx, rough: .5, metal: .6 }); for (let i = 0; i < Math.floor(w / .5); i++) b.box(.06, .1, d, x - w / 2 + .25 + i * .5, y + .02, z, col, { rx, rough: .5, metal: .6 }); }
function tires(b, x, z, n = 3) { for (let i = 0; i < n; i++) b.torus(.34, .15, x + (i % 2) * .1, .16 + i * .3, z, 'k', { rx: HP, seg: 10 }); }
function crates(b, x, z, n = 4, ry = 0) { for (let i = 0; i < n; i++) b.rbox(.9, .7 + (i % 2) * .3, .9, x + Math.cos(ry) * (i - (n - 1) / 2) * 1.0, .45 + (i % 2) * .15, z - Math.sin(ry) * (i - (n - 1) / 2) * 1.0, i % 2 ? CRATE : 0xa58848, { r: .04, ry }); }

const ROLE = {
  hq(b, S, f) {
    if (f === 'coalition') {
      b.rbox(S * .62, 3.2, S * .5, -S * .08, 1.7, -S * .08, 'p', { r: .15 }); b.box(S * .66, .3, S * .54, -S * .08, 3.4, -S * .08, 'd'); b.rbox(S * .34, 2.4, S * .3, -S * .16, 4.7, -S * .12, 'p', { r: .12 });
      b.box(S * .36, .22, S * .32, -S * .16, 5.95, -S * .12, 'd'); windows(b, -S * .16, 5.0, S * .031, S * .3, 5, 0, true); windows(b, -S * .08, 2.4, S * .172, S * .56, 8, 0, true);
      door(b, -S * .08, .1, S * .175, 1.8, 1.9); b.box(2.6, .14, 1.4, -S * .08, 2.25, S * .23, 'd'); b.box(S * .62, .4, .1, -S * .08, 3.0, S * .175, 't');
      b.sph(1.5, S * .26, 2.2, -S * .2, 'w', { seg: 14, rough: .3 }); b.cyl(1.0, 1.4, S * .26, .8, -S * .2, CONC2, { seg: 10 });
      dish(b, -S * .3, 6.05, -S * .2, 1.3, 'radar'); mast(b, -S * .02, 6.0, -S * .22, 4.5); flag(b, S * .36, .1, S * .32, 6);
      b.rbox(S * .26, 1.5, S * .3, S * .28, .85, S * .12, 'p', { r: .1 }); tin(b, S * .28, S * .32, S * .28, 1.66, S * .12, 'd');
      hesco(b, -S * .42, 0, S * .7, HP); hesco(b, 0, -S * .43, S * .8, 0); hesco(b, S * .43, -S * .1, S * .5, HP); container(b, S * .3, .1, -S * .0, 0x4d5a44, HP);
      b.meta.h = 7;
    } else if (f === 'meridian') {
      b.ext([[-S * .3, 0], [S * .24, 0], [S * .24, 3.6], [S * .16, 4.2], [-S * .22, 4.2], [-S * .3, 3.6]], S * .74, 0, .1, 0, CONC, { bevel: .15, rough: .92 });
      b.rbox(S * .4, 3.4, S * .3, 0, 5.9, -S * .06, CONC, { r: .12, rough: .92 }); b.box(S * .44, .3, S * .34, 0, 7.7, -S * .06, 'd'); b.box(S * .76, .5, .14, 0, 3.7, S * .245, 't');
      for (let i = -3; i <= 3; i++) { b.box(.5, 3.0, .5, i * S * .1, 1.6, S * .25, CONC2); b.box(.7, .6, .08, i * S * .1 + S * .05, 2.6, S * .244, [0xffe2a0, 0, 0, 0, .4, .3]); }
      windows(b, 0, 6.2, S * .092, S * .36, 6, 0, true); windows(b, 0, 5.2, S * .092, S * .36, 6, 0, true); door(b, 0, .1, S * .247, 2.2, 2.4, 0, 'k');
      b.cyl(.2, 3.6, 0, 9.6, -S * .06, 'm', { seg: 6 }); b.sph(.34, 0, 11.5, -S * .06, lamp(0xff2a1a), { seg: 8 }); b.extUp([[0, .9], [.26, .3], [.9, .3], [.4, -.1], [.6, -.8], [0, -.4], [-.6, -.8], [-.4, -.1], [-.9, .3], [-.26, .3]], .12, 0, 4.9, S * .1, 't', { rx: HP, bevel: .02 });
      b.sym(s => { b.rbox(S * .16, 2.2, S * .5, s * S * .4, 1.2, -S * .04, CONC2, { r: .1 }); b.box(S * .17, .2, S * .52, s * S * .4, 2.4, -S * .04, 'd'); dish(b, s * S * .4, 2.5, -S * .2, .9); });
      flag(b, -S * .42, .1, S * .38, 6.5); b.meta.h = 9;
    } else {
      b.rbox(S * .56, 3.0, S * .46, -S * .06, 1.6, -S * .08, MUD, { r: .22, rough: 1 }); b.rbox(S * .3, 2.2, S * .28, -S * .16, 4.1, -S * .14, MUD2, { r: .2, rough: 1 }); b.sph(S * .1, S * .08, 3.1, -S * .1, MUD, { half: 1, seg: 10, rough: 1 });
      for (let i = -2; i <= 2; i++) b.box(.5, .9, .08, -S * .06 + i * S * .1, 2.1, S * .152, 'k'); door(b, -S * .06, .1, S * .153, 1.4, 1.8, 0, 0x5a4030);
      tin(b, S * .3, S * .3, S * .24, 2.3, S * .22, RUST, .12); b.sym(s => b.cyl(.07, 2.3, S * .24 + s * S * .13, 1.15, S * .34, 0x6a5038, { seg: 5 })); b.box(S * .28, .04, S * .24, -S * .16, 5.24, -S * .14, TARP, { rx: .08 });
      mast(b, -S * .28, 5.2, -S * .22, 4); dish(b, -S * .06, 5.2, -S * .08, .8); flag(b, S * .38, .1, S * .36, 5.5); b.box(S * .5, .5, .08, -S * .06, 2.95, S * .155, 't');
      sandbags(b, S * .24, S * .22, S * .18, -1.2, 1.2); tires(b, -S * .4, S * .3, 4); tires(b, -S * .34, S * .36, 3); crates(b, S * .3, -S * .26, 4); b.box(S * .2, 1.6, .2, -S * .4, .9, -S * .1, MUD2, { rough: 1 }); b.box(.2, 1.6, S * .4, -S * .46, .9, S * .0, MUD2, { rough: 1 });
      b.meta.h = 6.5;
    }
  },
  power(b, S, f) {
    if (f === 'coalition') {
      b.rbox(S * .5, 1.9, S * .4, -S * .16, 1.05, S * .12, 'p', { r: .1 }); b.box(S * .52, .2, S * .42, -S * .16, 2.1, S * .12, 'd'); door(b, -S * .16, .1, S * .322, 1.2, 1.6);
      b.cyl(S * .16, 2.4, S * .22, 1.3, -S * .16, 'w', { seg: 14, rough: .35 }); b.sph(S * .16, S * .22, 2.5, -S * .16, 'w', { half: 1, seg: 14, rough: .35 }); b.cyl(S * .165, .2, S * .22, 2.0, -S * .16, 't', { seg: 14 });
      b.cyl(S * .1, .3, S * .22, 4.0, -S * .16, lamp(0x38cfff), { seg: 10 }); b.torus(S * .12, .08, S * .22, 4.0, -S * .16, 'm', { rx: HP });
      for (let i = 0; i < 3; i++) { b.rbox(1.0, 1.2, 1.6, -S * .3 + i * 1.5, .7, -S * .24, 0x5d6a4a, { r: .06 }); b.box(.8, .1, 1.2, -S * .3 + i * 1.5, 1.36, -S * .24, 'k'); b.cyl(.1, .6, -S * .3 + i * 1.5, 1.6, -S * .3, 'm', { seg: 5 }); }
      for (let i = 0; i < 3; i++) b.box(S * .16, .06, 1.1, S * .26, 1.2, S * .12 + (i - 1) * 1.3, [0x1c2c50, 0, 0, .7, 0, .15], { rx: -.5 });
      b.cyl(.05, 2.4, -S * .38, 1.3, S * .36, 'm', { seg: 4 }); b.box(.3, .2, .2, -S * .38, 2.5, S * .36, lamp(0x7fe7ff)); b.meta.h = 4.5;
    } else {
      b.rbox(S * .56, 2.6, S * .42, -S * .14, 1.4, S * .16, CONC, { r: .1, rough: .92 }); b.box(S * .6, .24, S * .46, -S * .14, 2.8, S * .16, 'd'); windows(b, -S * .14, 1.9, S * .372, S * .5, 6, 0, true); door(b, -S * .3, .1, S * .374, 1.2, 1.6, 0, 'k');
      b.sym(s => { b.cyl(S * .15, 4.2, S * .22 * s - S * .02, 2.2, -S * .2, CONC, { rt: .62, seg: 14, rough: .95 }); b.cyl(S * .092, .1, S * .22 * s - S * .02, 4.3, -S * .2, 'k', { seg: 14 }); b.cyl(S * .11, .3, S * .22 * s - S * .02, 3.4, -S * .2, 't', { seg: 14 }); });
      stack(b, S * .34, .1, S * .24, .5, 6); b.box(S * .2, 1.4, S * .2, S * .3, .8, S * .0, 0x5d6a4a); for (let i = 0; i < 4; i++) b.cyl(.06, .8, S * .24 + (i % 2) * S * .1, 1.9, -S * .04 + Math.floor(i / 2) * S * .08, 0xc8c0b0, { seg: 5 });
      b.box(S * .56, .3, .1, -S * .14, 2.4, S * .374, 't'); b.meta.h = 6.5; b.meta.smoke = [[S * .2, 4.5, -S * .2], [-S * .24, 4.5, -S * .2]];
    }
  },
  depot(b, S, f) {
    if (f === 'coalition') {
      b.ext([[-S * .44, 0], [-S * .44, 2.2], [-S * .34, 2.9], [-S * .04, 2.9], [S * .06, 2.2], [S * .06, 0]], S * .5, -S * .2, .1, 0, 'p', { bevel: .1 }); for (let i = 0; i < 2; i++) door(b, -S * .2, .1, S * .062 - .0, S * .36, 1.9, 0);
      b.box(S * .52, .3, .1, -S * .2, 2.4, S * .064, 't'); b.cyl(S * .2, .08, S * .22, .14, S * .22, ASPH, { seg: 20 }); b.torus(S * .16, .05, S * .22, .19, S * .22, 0xe8e2c0, { rx: HP, seg: 20 }); b.box(.2, .02, S * .2, S * .22, .19, S * .22, 0xe8e2c0); b.box(S * .16, .02, .2, S * .22, .19, S * .22, 0xe8e2c0);
      container(b, S * .26, .1, -S * .3, 0x4d5a44, 0); container(b, S * .26, 1.6, -S * .28, 0x8a5a2a, .1); container(b, S * .08, .1, -S * .3, 0x3a5a7a, 0); crates(b, -S * .1, S * .28, 5); hesco(b, 0, -S * .45, S * .9); hesco(b, S * .45, -S * .1, S * .5, HP);
      b.cyl(.05, 2.6, S * .42, 1.4, S * .42, 'm', { seg: 4 }); b.box(.3, .5, .05, S * .42, 2.5, S * .42, 0xff8a20); b.meta.h = 4;
    } else if (f === 'meridian') {
      b.ext([[-S * .42, 0], [-S * .42, 2.6], [-S * .2, 3.5], [S * .02, 2.6], [S * .02, 0]], S * .56, -S * .16, .1, 0, CONC, { bevel: .1, rough: .92 }); tin(b, S * .58, S * .26, -S * .16, 3.25, -S * .31, 'd', -.4); tin(b, S * .58, S * .26, -S * .16, 3.25, -S * .09, 'd', .4);
      door(b, -S * .26, .1, S * .022, S * .2, 2.2, 0, 'k'); door(b, -S * .04, .1, S * .022, S * .2, 2.2, 0, 'k'); b.box(S * .56, .3, .1, -S * .16, 2.75, S * .024, 't');
      b.box(S * .26, .16, S * .7, S * .3, .18, 0, CONC2); for (let i = 0; i < 4; i++) for (let j = 0; j < 2; j++) b.rbox(1.2, 1.1, 1.2, S * .22 + j * 1.5, .8 + ((i + j) % 2) * .0, -S * .26 + i * 1.5, (i + j) % 2 ? CRATE : 0x5d6a4a, { r: .04 });
      b.box(.3, 4.2, .3, S * .08, 2.2, S * .34, 'd'); b.box(S * .34, .3, .3, S * .22, 4.2, S * .34, 'd'); b.cyl(.03, 1.5, S * .34, 3.4, S * .34, 'k', { seg: 4 }); b.box(.5, .3, .5, S * .34, 2.6, S * .34, 'm'); b.meta.h = 4.6;
    } else {
      for (let i = 0; i < 3; i++) { const x = (i - 1) * S * .3; b.sym(s => b.cyl(.07, 2.2 + (i % 2) * .3, x + s * S * .12, 1.2, -S * .22, 0x6a5038, { seg: 5 })); b.sym(s => b.cyl(.07, 1.9, x + s * S * .12, 1.05, S * .02, 0x6a5038, { seg: 5 })); tin(b, S * .28, S * .3, x, 2.25, -S * .1, i === 1 ? TARP : RUST, .14); crates(b, x, -S * .12, 3); }
      b.box(S * .9, .5, .08, 0, 2.5, S * .04, 't', { rx: .2 }); tires(b, S * .4, S * .3, 4); tires(b, S * .3, S * .36, 2); for (let i = 0; i < 5; i++) b.cyl(.3, .9, -S * .4 + i * .7, .55, S * .3, i % 2 ? 0x3a5a7a : RUST, { seg: 10, metal: .5 });
      b.rbox(2.2, .8, 4.0, S * .1, .5, S * .28, 0x9aa0a0, { r: .2, ry: HP, rough: .7 }); b.box(S * .3, 1.4, .2, -S * .32, .8, -S * .42, MUD2, { rough: 1 }); b.meta.h = 3.4;
    }
  },
  barracks(b, S, f) {
    if (f === 'coalition') {
      b.rbox(S * .74, 2.0, S * .44, 0, 1.1, -S * .08, 'p', { r: .1 }); b.ext([[-S * .31, 2.1], [-S * .08, 2.9], [S * .15, 2.1]], S * .78, 0, 0, 0, 'd', { bevel: .06 });
      windows(b, 0, 1.4, S * .142, S * .66, 6, 0, true); door(b, 0, .1, S * .143, 1.2, 1.7); b.box(1.8, .1, 1.0, 0, 2.0, S * .2, 'd'); b.box(S * .74, .3, .08, 0, 2.3, S * .144, 't');
      for (let i = 0; i < 3; i++) { const x = (i - 1) * S * .24; b.ext([[S * .2, 0], [S * .2, .9], [S * .3, 1.5], [S * .4, .9], [S * .4, 0]], S * .2, x, .1, 0, 0x6b6f58, { bevel: .08, rough: 1 }); }
      flag(b, S * .42, .1, -S * .4, 5); hesco(b, -S * .44, 0, S * .7, HP); hesco(b, 0, -S * .44, S * .8); b.meta.h = 3.6;
    } else if (f === 'meridian') {
      b.rbox(S * .8, 2.8, S * .46, 0, 1.5, -S * .1, CONC, { r: .1, rough: .92 }); b.box(S * .84, .26, S * .5, 0, 3.0, -S * .1, 'd'); for (const y of [1.2, 2.2]) windows(b, 0, y, S * .132, S * .72, 8, 0, y > 2);
      door(b, 0, .1, S * .134, 1.6, 1.9, 0, 'k'); b.box(S * .8, .34, .1, 0, 2.75, S * .134, 't'); b.sym(s => b.box(.5, 3.2, .5, s * S * .4, 1.7, S * .14, CONC2));
      b.box(S * .7, .1, S * .3, 0, .16, S * .3, CONC2); for (let i = 0; i < 4; i++) b.box(.1, 1.0, .1, -S * .3 + i * S * .2, .7, S * .44, 'd'); b.box(S * .64, .08, .08, 0, 1.2, S * .44, 'd'); flag(b, -S * .42, .1, S * .4, 5.5); b.meta.h = 4;
    } else {
      b.rbox(S * .5, 2.2, S * .4, -S * .14, 1.2, -S * .12, MUD, { r: .2, rough: 1 }); b.box(S * .52, .16, S * .42, -S * .14, 2.38, -S * .12, MUD2, { rough: 1 }); door(b, -S * .14, .1, S * .082, 1.1, 1.6, 0, 0x5a4030); b.box(.5, .5, .06, -S * .3, 1.5, S * .082, 'k');
      tin(b, S * .3, S * .36, S * .26, 1.9, -S * .1, RUST, 0); b.sym(s => b.cyl(.06, 1.9, S * .26 + s * S * .13, .95, S * .06, 0x6a5038, { seg: 5 })); b.box(S * .4, .4, .06, -S * .14, 2.0, S * .086, 't');
      sandbags(b, 0, S * .3, S * .2, -1.3, 1.3); tires(b, S * .4, S * .34, 3); crates(b, S * .26, -S * .14, 2); b.cyl(.3, .9, -S * .42, .55, S * .2, RUST, { seg: 10 }); flag(b, -S * .4, .1, -S * .36, 4.5); b.box(.5, 1.5, .5, S * .0, .2, -S * .42, 0x2a2420); b.meta.h = 3.2;
    }
  },
  factory(b, S, f) {
    const W = S * .78, D = S * .62;
    if (f === 'coalition') {
      b.ext([[-D / 2, 0], [-D / 2, 3.2], [-D * .3, 4.3], [D * .3, 4.3], [D / 2, 3.2], [D / 2, 0]], W, 0, .1, -S * .1, 'p', { bevel: .12 }); door(b, 0, .1, D / 2 - S * .1 + .02, W * .56, 3.0, 0, 0x30343a);
      for (let i = -3; i <= 3; i++) b.box(.12, .1, D * .98, i * W / 7, 4.42, -S * .1, 'd'); b.box(W, .4, .1, 0, 3.5, D / 2 - S * .1 + .03, 't'); b.sym(s => { b.box(.5, 3.4, .5, s * W * .32, 1.8, D / 2 - S * .1 + .1, 'd'); b.box(.3, .2, .3, s * W * .32, 3.6, D / 2 - S * .1 + .3, lamp(0xffd070)); });
      b.rbox(S * .16, 2.0, S * .3, -S * .44 + S * .02, 1.1, S * .2, 'p', { r: .08 }); windows(b, -S * .42, 1.5, S * .352, S * .12, 2, 0, true);
      b.box(.3, 5.4, .3, S * .42, 2.8, S * .3, 0xc9a646); b.box(S * .34, .3, .3, S * .27, 5.4, S * .3, 0xc9a646); b.cyl(.03, 2.4, S * .14, 4.1, S * .3, 'k', { seg: 4 }); b.box(.4, .3, .4, S * .14, 2.8, S * .3, 'm');
      container(b, -S * .36, .1, -S * .3, 0x4d5a44, 0); crates(b, S * .4, -S * .1, 3, HP); hesco(b, 0, -S * .46, S * .9); b.box(W * .6, .06, S * .2, 0, .14, S * .36, ASPH); b.meta.h = 5.2;
    } else if (f === 'meridian') {
      b.rbox(W, 3.6, D, 0, 1.9, -S * .1, CONC, { r: .12, rough: .92 }); for (let i = 0; i < 4; i++) b.ext([[-D / 2 + i * D / 4, 3.7], [-D / 2 + i * D / 4, 4.8], [-D / 2 + (i + 1) * D / 4, 3.7]], W, 0, 0, -S * .1, i % 2 ? 'd' : CONC2, { bevel: .04 });
      door(b, -W * .2, .1, D / 2 - S * .1 + .02, W * .32, 3.0, 0, 'k'); door(b, W * .2, .1, D / 2 - S * .1 + .02, W * .32, 3.0, 0, 'k'); b.box(W, .5, .12, 0, 3.4, D / 2 - S * .1 + .03, 't');
      stack(b, -S * .36, .1, -S * .34, .55, 8); stack(b, -S * .24, .1, -S * .36, .45, 6.5); b.sym(s => b.box(.6, 4.0, .6, s * W / 2, 2.1, D / 2 - S * .1, CONC2));
      b.box(S * .6, .16, S * .22, 0, .18, S * .36, CONC2); b.sym(s => b.box(.24, .1, S * .22, s * 1.1, .28, S * .36, 'm')); crates(b, S * .4, S * .36, 2, HP); b.meta.h = 7; b.meta.smoke = [[-S * .36, 8.3, -S * .34]];
    } else {
      b.sym(s => { b.box(.3, 3.0, D, s * W / 2, 1.6, -S * .08, MUD2, { rough: 1 }); for (let i = 0; i < 3; i++) b.cyl(.08, 3.3, s * W * .3, 1.7, -S * .3 + i * D * .4, 0x6a5038, { seg: 5 }); });
      b.box(W, 3.0, .3, 0, 1.6, -S * .08 - D / 2, MUD2, { rough: 1 }); tin(b, W * 1.04, D * .52, 0, 3.5, -S * .08 - D * .24, RUST, -.16); tin(b, W * 1.04, D * .52, 0, 3.5, -S * .08 + D * .24, TIN, .16); b.box(W * .4, .04, D * .3, W * .2, 3.64, -S * .0, TARP, { rx: .16 });
      b.box(W, .5, .1, 0, 3.0, D / 2 - S * .08, 't'); b.box(1.6, .3, 2.4, -W * .2, .8, -S * .2, 0x7c8a8a, { rough: .6, metal: .4 }); b.box(1.2, .6, 1.0, -W * .2, 1.25, -S * .26, 0x7c8a8a); b.sym(s => b.box(.3, .7, .3, -W * .2 + s * .7, .4, -S * .12, CONC2));
      tires(b, W * .3, -S * .26, 5); tires(b, W * .38, -S * .2, 4); tires(b, W * .22, -S * .32, 3); crates(b, S * .42, S * .34, 3, HP); b.cyl(.34, 1.0, -S * .44, .6, S * .36, RUST, { seg: 10 }); b.cyl(.34, 1.0, -S * .38, .6, S * .4, 0x3a5a7a, { seg: 10 });
      b.box(.2, 4.6, .2, W * .44, 2.4, -S * .36, 0x6a5038); b.box(2.4, .2, .2, W * .34, 4.6, -S * .36, 0x6a5038); b.cyl(.02, 1.4, W * .24, 3.9, -S * .36, 'k', { seg: 4 }); b.meta.h = 5;
    }
  },
  airfield(b, S, f) {
    const mer = f === 'meridian', pc = mer ? CONC : 'p';
    b.box(S * .34, .12, S * .98, -S * .3, .16, 0, ASPH, { rough: .85 }); for (let i = 0; i < 7; i++) b.box(.22, .02, S * .07, -S * .3, .23, -S * .42 + i * S * .14, 0xe8e2c0);
    b.sym(s => b.box(.14, .02, S * .96, -S * .3 + s * S * .15, .23, 0, 0xe8e2c0)); for (let i = 0; i < 5; i++) b.box(S * .04, .02, S * .05, -S * .4 + i * S * .05, .23, -S * .44, 0xe8e2c0);
    b.box(S * .46, .1, S * .98, S * .1, .15, 0, CONC2, { rough: .9 }); b.meta.slots = [];
    for (let i = 0; i < 4; i++) { const z = -S * .36 + i * S * .24, x = S * .06; b.box(S * .2, .02, .12, x, .21, z - S * .1, YEL); b.box(.5, .02, .5, x, .21, z, YEL); b.meta.slots.push([x, z, -HP]); }
    b.ext([[-S * .44, 0], [-S * .44, 2.6], [-S * .36, 3.5], [-S * .2, 3.5], [-S * .12, 2.6], [-S * .12, 0]], S * .2, S * .36, .1, 0, pc, { bevel: .1 }); door(b, S * .258, .1, -S * .28, S * .26, 2.3, HP, 'k');
    b.rbox(S * .1, 5.4, S * .1, S * .38, 2.8, S * .2, mer ? CONC : 'p', { r: .08 }); b.rbox(S * .16, 1.2, S * .16, S * .38, 6.0, S * .2, 'd', { r: .1 }); for (let k = 0; k < 4; k++) b.box(S * .13, .7, .04, S * .38 + Math.sin(k * HP) * S * .081, 6.05, S * .2 + Math.cos(k * HP) * S * .081, [0x9fd8ff, 0, 0, .6, .5, .1], { ry: k * HP });
    b.box(S * .18, .16, S * .18, S * .38, 6.7, S * .2, 't'); dish(b, S * .38, 6.8, S * .2, .9, 'radar'); mast(b, S * .44, 6.7, S * .26, 2.5);
    for (let i = 0; i < 5; i++) { b.cyl(.05, .5, -S * .47, .4, -S * .4 + i * S * .2, 'm', { seg: 4 }); b.box(.14, .1, .14, -S * .47, .7, -S * .4 + i * S * .2, lamp(0x60a0ff)); b.box(.14, .1, .14, -S * .13, .34, -S * .4 + i * S * .2, lamp(0xffb040)); }
    b.cyl(.5, 2.2, S * .4, 1.2, S * .42, 'w', { rz: HP, seg: 10, ry: HP }); b.box(S * .2, .3, .1, S * .36, 2.9, -S * .178, 't');
    b.part('sock', [S * .44, 3.2, -S * .44]); b.cyl(.18, 1.0, S * .44, 3.2, -S * .44 + .5, 0xff7a20, { rx: HP, rt: .5, seg: 8 }); b.part('body'); b.cyl(.04, 3.2, S * .44, 1.6, -S * .44, 'm', { seg: 4 });
    b.meta.h = 7; b.meta.flat = true;
  },
  tech(b, S, f) {
    if (f === 'coalition') {
      b.rbox(S * .7, 2.4, S * .56, 0, 1.3, 0, 'p', { r: .12 }); b.box(S * .74, .24, S * .6, 0, 2.6, 0, 'd'); windows(b, 0, 1.7, S * .282, S * .6, 6, 0, true); door(b, 0, .1, S * .284, 1.4, 1.7); b.box(S * .7, .3, .08, 0, 2.3, S * .284, 't');
      b.sph(S * .2, -S * .14, 3.4, -S * .06, 'w', { seg: 16, rough: .3 }); b.cyl(S * .14, .9, -S * .14, 3.0, -S * .06, CONC2, { seg: 10 }); b.sph(S * .1, S * .2, 3.1, S * .1, 'w', { seg: 12, rough: .3 }); b.cyl(S * .07, .5, S * .2, 2.9, S * .1, CONC2, { seg: 8 });
      dish(b, S * .22, 2.7, -S * .16, 1.2, 'radar'); mast(b, -S * .3, 2.7, S * .2, 4); for (let i = 0; i < 3; i++) b.box(.6, .5, .6, S * .28, 2.95, -S * .0 + i * .0 - .8 + i * .8, 'm'); b.meta.h = 5.5;
    } else if (f === 'meridian') {
      b.rbox(S * .66, 3.2, S * .56, 0, 1.7, 0, CONC, { r: .12, rough: .92 }); b.box(S * .7, .26, S * .6, 0, 3.4, 0, 'd'); for (const y of [1.2, 2.3]) windows(b, 0, y, S * .282, S * .58, 6, 0, true); door(b, 0, .1, S * .284, 1.6, 1.8, 0, 'k'); b.box(S * .66, .36, .1, 0, 3.1, S * .284, 't');
      b.part('radar', [0, 3.5, -S * .04]); b.cyl(.3, 1.6, 0, 4.3, -S * .04, 'd', { seg: 8 }); b.rbox(S * .56, 1.6, .16, 0, 5.6, -S * .04, 'd', { r: .05 }); for (let i = -3; i <= 3; i++) b.box(.06, 1.5, .22, i * S * .075, 5.6, -S * .04, 'm'); b.part('body');
      stack(b, S * .3, 3.4, -S * .22, .3, 2.2); mast(b, -S * .28, 3.4, S * .2, 4.5); b.meta.h = 7;
    } else {
      b.rbox(S * .56, 2.0, S * .44, -S * .08, 1.1, -S * .1, MUD, { r: .2, rough: 1 }); tin(b, S * .6, S * .5, -S * .08, 2.3, -S * .1, TIN, .08); door(b, -S * .08, .1, S * .122, 1.6, 1.7, 0, 0x30343a); b.box(S * .5, .34, .06, -S * .08, 1.95, S * .126, 't');
      b.box(S * .3, .1, S * .5, S * .32, .9, 0, 0x6a5038); b.sym(s => b.box(.1, .9, .1, S * .32 + s * S * .12, .45, S * .2, 0x6a5038)); b.sym(s => b.box(.1, .9, .1, S * .32 + s * S * .12, .45, -S * .2, 0x6a5038));
      for (let i = 0; i < 3; i++) { const z = -S * .16 + i * S * .16; b.box(.3, .1, .5, S * .32, 1.02, z, 'k'); b.box(.9, .03, .06, S * .32, 1.06, z, 'k', { ry: .78 }); b.box(.9, .03, .06, S * .32, 1.06, z, 'k', { ry: -.78 }); }
      mast(b, -S * .3, 2.3, -S * .26, 5); dish(b, -S * .02, 2.35, -S * .18, .9, 'radar'); b.box(S * .3, .04, S * .3, S * .32, 2.2, 0, TARP, { rx: .1 }); b.sym(s => b.cyl(.05, 2.2, S * .32 + s * S * .14, 1.1, S * .14, 0x6a5038, { seg: 4 })); b.sym(s => b.cyl(.05, 2.3, S * .32 + s * S * .14, 1.15, -S * .14, 0x6a5038, { seg: 4 }));
      crates(b, -S * .36, S * .34, 3); tires(b, S * .1, S * .4, 2); b.meta.h = 4.5;
    }
  },
  turret(b, S, f) {
    if (f === 'coalition') {
      /* C-RAM style: radome over a rotary cannon on a trailer base */
      b.rbox(S * .7, .6, S * .8, 0, .4, 0, 'd', { r: .08 }); hesco(b, -S * .42, 0, S * .8, HP, .8); hesco(b, S * .42, 0, S * .8, HP, .8);
      b.part('turret', [0, .7, 0]); b.cyl(.6, .5, 0, .95, 0, 'p', { seg: 12 }); b.sym(s => b.box(.2, 1.4, .8, s * .62, 1.7, 0, 'p'));
      b.part('barrel', [0, 1.9, 0], 'turret'); b.cyl(.42, 1.5, 0, 2.5, -.1, 'w', { seg: 12, rough: .35 }); b.sph(.42, 0, 3.25, -.1, 'w', { half: 1, seg: 12, rough: .35 }); b.rbox(.6, .6, 1.0, 0, 1.75, .1, 'p', { r: .1 });
      for (let k = 0; k < 6; k++) b.cyl(.035, 1.5, Math.sin(k * 1.047) * .1, 1.75 + Math.cos(k * 1.047) * .1, 1.3, 'm', { rx: HP, seg: 5 }); b.cyl(.15, .12, 0, 1.75, 2.0, 'm', { rx: HP, seg: 8 }); b.box(.44, .1, .06, 0, 2.9, .33, 't');
      b.meta.muzzle = [0, 1.75, 2.1]; b.meta.recoil = .04; b.meta.h = 3.6;
    } else if (f === 'meridian') {
      b.cyl(S * .44, 1.4, 0, .7, 0, CONC, { rt: .8, seg: 8, rough: .95 }); b.cyl(S * .3, .3, 0, 1.5, 0, CONC2, { seg: 8 });
      b.part('turret', [0, 1.6, 0]); b.sph(1.1, 0, 1.6, 0, 'p', { half: 1, sy: .62, sz: 1.1, seg: 12 }); b.cyl(1.05, .14, 0, 1.62, 0, 'p', { seg: 12 }); b.box(.9, .05, .6, 0, 2.3, -.5, 't'); b.cyl(.26, .16, .4, 2.26, -.1, 'd', { seg: 8 });
      for (let i = 0; i < 5; i++) { const a = -.7 + i * .35; b.box(.34, .24, .18, Math.sin(a) * 1.08, 1.95, Math.cos(a) * 1.2, 'd', { ry: a, rx: -.5 }); }
      b.part('barrel', [0, 1.98, .9], 'turret'); b.cyl(.1, 3.0, 0, 1.98, 2.4, 'm', { rx: HP, seg: 8 }); b.cyl(.15, .9, 0, 1.98, 1.7, 'p', { rx: HP, seg: 8 }); b.cyl(.13, .2, 0, 1.98, 3.85, 'm', { rx: HP, seg: 8 });
      b.meta.muzzle = [0, 1.98, 3.95]; b.meta.recoil = .3; b.meta.h = 3;
    } else {
      sandbags(b, 0, 0, S * .42, 0, TAU, 4); b.box(S * .5, .16, S * .5, 0, .12, 0, 0x6a5038);
      b.part('turret', [0, .2, 0]); b.cyl(.4, .14, 0, .3, 0, 'd', { seg: 8 }); b.box(.5, .6, .5, 0, .7, -.1, 'd'); b.box(.3, .5, .05, -.5, .9, -.3, 'k'); b.box(.4, .6, .26, 0, 1.3, -.7, 0x5a5040); b.sph(.17, 0, 1.75, -.7, 0xc9a27e, { seg: 8 }); b.box(.36, .12, .36, 0, 1.86, -.7, 't');
      b.part('barrel', [0, .9, 0], 'turret'); b.sym(s => { b.cyl(.04, 2.0, s * .18, .9, 1.1, 'm', { rx: HP, seg: 6 }); b.cyl(.075, .16, s * .18, .9, 2.05, 'k', { rx: HP, rt: 1.5, seg: 6 }); b.box(.22, .26, .3, s * .44, .86, 0, 0x4a5a3a); });
      b.meta.muzzle = [.18, .9, 2.15]; b.meta.muzzle2 = [-.18, .9, 2.15]; b.meta.recoil = .08; b.meta.h = 2.4;
    }
  },
  aa(b, S, f) {
    if (f === 'coalition') {
      /* Patriot: four-canister box launcher raised on a trailer */
      b.rbox(S * .5, .5, S * .9, 0, .5, 0, 'p', { r: .06 }); b.sym(s => { b.cyl(.4, .3, s * S * .28, .4, -S * .25, 'k', { rz: HP, seg: 10 }); b.cyl(.4, .3, s * S * .28, .4, S * .05, 'k', { rz: HP, seg: 10 }); b.box(.16, .7, .16, s * S * .36, .35, S * .36, 'd'); });
      b.rbox(.9, .8, .9, 0, 1.15, S * .28, 'd', { r: .06 }); b.box(.5, .3, .04, 0, 1.3, S * .28 + .46, lamp(0x7fe7ff));
      b.part('turret', [0, .8, -S * .1]); b.cyl(.6, .2, 0, .9, -S * .1, 'd', { seg: 10 }); b.sym(s => b.box(.14, 1.0, .5, s * .86, 1.3, -S * .1, 'd'));
      b.part('barrel', [0, 1.6, -S * .18], 'turret'); b.rbox(1.9, 1.5, 3.4, 0, 1.9, -S * .02, 'p', { r: .05 }); for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { b.box(.8, .62, .06, -.46 + j * .92, 1.56 + i * .7, -S * .02 + 1.72, 'd'); b.box(.6, .44, .04, -.46 + j * .92, 1.56 + i * .7, -S * .02 + 1.75, 'k'); } b.box(1.94, .1, .5, 0, 2.67, -S * .02, 't');
      b.meta.muzzle = [.46, 2.2, 2]; b.meta.muzzle2 = [-.46, 2.2, 2]; b.meta.elev = .62; b.meta.recoil = 0; b.meta.h = 4;
    } else if (f === 'meridian') {
      /* S-400 style: four vertical-launch tubes on an erected frame */
      b.rbox(S * .56, .7, S * .92, 0, .55, 0, 'p', { r: .08 }); b.sym(s => { for (let i = 0; i < 3; i++) b.cyl(.42, .3, s * S * .3, .42, -S * .3 + i * S * .3, 'k', { rz: HP, seg: 10 }); });
      b.rbox(S * .5, .9, 1.0, 0, 1.35, S * .34, 'p', { r: .08 }); b.box(S * .4, .3, .04, 0, 1.5, S * .34 + .52, 'g');
      b.part('turret', [0, .9, -S * .1]); b.cyl(.7, .2, 0, 1.0, -S * .1, 'd', { seg: 10 });
      b.part('barrel', [0, 1.1, -S * .3], 'turret'); b.box(1.5, .16, 3.2, 0, 1.1, -S * .0 - .2, 'd'); for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { b.cyl(.3, 3.3, -.34 + j * .68, 1.5 + i * .64, -.2, 0x4d5a3c, { rx: HP, seg: 10 }); b.cyl(.31, .12, -.34 + j * .68, 1.5 + i * .64, 1.42, 't', { rx: HP, seg: 10 }); }
      b.meta.muzzle = [.34, 1.8, 1.5]; b.meta.muzzle2 = [-.34, 1.8, 1.5]; b.meta.elev = 1.5; b.meta.recoil = 0; b.meta.h = 4.4;
    } else {
      sandbags(b, 0, 0, S * .44, 0, TAU, 3); b.box(S * .56, .16, S * .56, 0, .12, 0, 0x6a5038); tires(b, S * .34, -S * .34, 3);
      b.part('turret', [0, .2, 0]); b.cyl(.5, .16, 0, .3, 0, 'd', { seg: 8 }); b.box(.6, .7, .6, 0, .75, -.1, 'd'); b.sym(s => b.box(.3, .08, .3, s * .56, .4, -.5, 'k')); b.box(.5, .04, .4, 0, 1.12, -.1, 't');
      b.part('barrel', [0, 1.0, 0], 'turret'); for (const s of [-1, 1]) for (const dy of [-.12, .12]) { b.cyl(.04, 2.3, s * .22, 1.0 + dy, 1.2, 'm', { rx: HP, seg: 6 }); b.cyl(.07, .14, s * .22, 1.0 + dy, 2.32, 'k', { rx: HP, rt: 1.5, seg: 6 }); }
      b.sym(s => b.box(.22, .4, .34, s * .5, 1.0, 0, 0x4a5a3a)); b.meta.muzzle = [.22, 1.0, 2.4]; b.meta.muzzle2 = [-.22, 1.0, 2.4]; b.meta.elev = .5; b.meta.recoil = .08; b.meta.h = 2.6;
    }
  },
  derrick(b, S) {
    b.box(S * 1.2, .3, S * 1.2, 0, .1, 0, CONC2, { rough: .95 }); b.box(1.6, .5, 3.2, 0, .5, 0, 0x4a4d50, { metal: .5 });
    b.sym(s => { b.box(.14, 3.0, .14, s * .4, 1.9, -.2, 0x8a3a2a, { rx: .12 * 1, metal: .4 }); b.box(.14, 3.0, .14, s * .4, 1.9, .2, 0x8a3a2a, { rx: -.12, metal: .4 }); });
    b.rbox(.9, .9, 1.2, 0, 1.2, -1.2, 0x5d6a4a, { r: .1 }); b.cyl(.7, .2, .55, 1.2, -1.2, 'k', { rz: HP, seg: 12 });
    b.part('beam', [0, 3.4, 0]); b.box(.3, .36, 4.2, 0, 3.4, 0, 0xc9a646, { metal: .4 }); b.ext([[1.8, 2.5], [2.5, 3.0], [2.6, 3.6], [2.2, 4.1], [1.8, 3.6]], .5, 0, 0, 0, 0xc9a646, { metal: .4 }); b.box(.5, .7, .8, 0, 3.2, -1.9, 0x4a4d50);
    b.part('body'); b.cyl(.04, 2.6, 0, 1.7, 2.35, 'm', { seg: 4 }); b.cyl(.2, .5, 0, .6, 2.35, 'm', { seg: 8 });
    b.cyl(1.1, 1.8, S * .44, 1.1, -S * .34, 0xb8bcc0, { seg: 14, metal: .6, rough: .4 }); b.cyl(1.12, .2, S * .44, 1.7, -S * .34, 't', { seg: 14 }); b.box(.1, .1, 1.6, S * .2, .4, -S * .3, 'm', { ry: 1.2 });
    flag(b, -S * .5, .2, S * .5, 4); b.meta.h = 4.6;
  },
};
const YEL = 0xd9c040;

const cache = new Map();
export function bldModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = def.f ? F[def.f] : { dark: 0x2e3236 }, b = new MB(f.dark, 2.4), S = def.size * CS;
  if (def.role !== 'derrick') slab(b, S, def.f === 'ashfall' ? 0x8a7a5e : def.role === 'airfield' ? CONC2 : CONC);
  ROLE[def.role](b, S, def.f);
  m = b.build(); cache.set(def.id, m); return m;
}
