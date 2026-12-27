import { gunner as crewGunner, rider as crewRider } from './units/people.js';
import { MB, S as K, surf } from './kit.js';
import { staff, nation, decal, cloth, pennant, aspect } from './units/flags.js';
import { F, CS } from './data.js';
import { HP, PI, TAU } from './util.js';
import { UK } from './buildings/uk.js';
import { US } from './buildings/us.js';
import { FIELD } from './buildings/field.js';
import { RUSSIA } from './buildings/russia.js';
import { KOREA } from './buildings/korea.js';
import { CHINA } from './buildings/china.js';
import { ASHFALL } from './buildings/ashfall.js';
import { siteOf } from './models_city.js';

const CONC = 0x9a9890, CONC2 = 0x7f7d76, ASPH = 0x3c3d40, RUST = 0x7a4a30, TIN = 0x8f989c, MUD = 0xb89c6e, MUD2 = 0xa0855c, TARP = 0x4f7386, SAND = 0xb9a67c, CRATE = 0x8f7038, RED = 0xa83226, YEL = 0xd9c040, WHT = 0xe8e2c0;
const TANW = 0xb9a682, TAND = 0x978660, FAB = 0xa69a78, HES = 0xa89c80, DIRT = 0x86704e, ROOF = 0x56564f, OLV = 0x4d5a44, MCON = 0x8d9186, MCON2 = 0x6f756a, BRICK = 0x84503c, MROOF = 0x4c5a4a, CIND = 0x9b968c, WOOD = 0x6a5038, BAG = 0xa8946c, BAG2 = 0x97835c, GALV = 0x8d9296;
surf([CONC, CONC2, MCON, MCON2], 'concrete'); surf(ASPH, 'tarmac'); surf([RUST, TIN, GALV, MROOF, ROOF], 'corrugated'); surf([MUD, MUD2], 'adobe'); surf([TARP, FAB, HES], 'fabric');
surf([CRATE, WOOD], 'wood'); surf([BRICK, CIND], 'brick'); surf([BAG, BAG2], 'sandbag'); surf([TANW, TAND, OLV, SAND], 'steel'); surf(DIRT, 'plaster');
const lamp = c => [c, 0, 0, 0, 1.5, .3], GL = [0x1c3a4c, 0, 0, .9, 0, .08], LIT = [0x8fc0dc, 0, 0, .3, .16, .15], WARM = [0xe6bc6a, 0, 0, 0, .2, .3], G = .1;

/* builder with nested placement: at(x, y, z, ry | [rx, ry, rz], fn) builds fn's geometry in a local frame */
class BB extends MB {
  _add(geo, col, x, y, z, sx, sy, sz, o) {
    const l = this.parts.get(this.cur), n = l.length; super._add(geo, col, x, y, z, sx, sy, sz, o);
    if (this.xf && this.xf.length) { const g = l[n], pv = this.info[this.cur].pivot; g.translate(pv[0], pv[1], pv[2]); for (let i = this.xf.length - 1; i >= 0; i--) { const t = this.xf[i]; if (t[5]) g.rotateZ(t[5]); if (t[4]) g.rotateX(t[4]); if (t[3]) g.rotateY(t[3]); g.translate(t[0], t[1], t[2]); } g.translate(-pv[0], -pv[1], -pv[2]); }
    return this;
  }
  at(x, y, z, r, fn) { (this.xf ||= []).push(typeof r === 'number' ? [x, y, z, r, 0, 0] : [x, y, z, r[1] || 0, r[0] || 0, r[2] || 0]); fn(); this.xf.pop(); return this; }
}
const P = (b, x, z, ry, fn) => b.at(x, G, z, ry, fn);
const tpl = {}, T = (k, fn) => tpl[k] || (tpl[k] = (m => (fn(m), m.parts.get('body')[0]))(new MB()));

/* ---------- primitives ---------- */
const dir = (a, c) => { const dx = c[0] - a[0], dy = c[1] - a[1], dz = c[2] - a[2], L = Math.hypot(dx, dy, dz); return [L, (a[0] + c[0]) / 2, (a[1] + c[1]) / 2, (a[2] + c[2]) / 2, Math.acos(dy / L), Math.atan2(dx, dz)]; };
const rod = (b, a, c, r = .03, col = 'm', seg = 4) => { const d = dir(a, c); b.cyl(r, d[0], d[1], d[2], d[3], col, { rx: d[4], ry: d[5], seg }); };
const bar = (b, a, c, w, t, col = 'm') => { const d = dir(a, c); b.box(w, d[0], t, d[1], d[2], d[3], col, { rx: d[4], ry: d[5] }); };
const rb = (b, w, h, d, x, y, z, col, r = .06, o = {}) => b.loft([{ at: -d / 2, pts: K.rr(w, h, r, 0, 0, 2) }, { at: d / 2, pts: K.rr(w, h, r, 0, 0, 2) }], x, y, z, col, { crease: .6, ...o });
const arc = (w, h, n = 12, e = 1, a0 = 0, a1 = PI) => { const p = []; for (let i = 0; i <= n; i++) { const a = a0 + (a1 - a0) * i / n; p.push([Math.cos(a) * w / 2, Math.sin(a) ** e * h]); } return p; };
/* corrugated sheet, ribs along local z */
function corr(b, w, d, x, y, z, col, o = {}) {
  const n = Math.max(2, Math.round(w / (o.p || .32))) * 2, a = o.a ?? .05, t = [], u = [];
  for (let i = 0; i <= n; i++) { const q = -w / 2 + i * w / n; t.push([q, (i % 2) * a]); u.push([q, (i % 2) * a - .05]); }
  const pts = t.concat(u.reverse()); b.loft([{ at: -d / 2, pts }, { at: d / 2, pts }], x, y, z, col, { rough: .6, metal: .4, crease: .2, ...o });
}
/* gabled hall: ridge along x, w = length, d = span */
function hall(b, w, d, he, rise, wall, roof, o = {}) {
  b.ext([[-d / 2, 0], [d / 2, 0], [d / 2, he], [0, he + rise], [-d / 2, he]], w, 0, 0, 0, wall, { bevel: 0, rough: o.rough ?? .85 });
  const ov = o.ov ?? .25, ang = Math.atan2(rise, d / 2), sl = Math.hypot(d / 2, rise) + ov;
  for (const s of [-1, 1]) corr(b, w + ov * 2, sl, 0, he + rise + .06 - Math.sin(ang) * sl / 2, s * Math.cos(ang) * sl / 2, roof, { rx: s * ang, p: o.p });
  b.box(w + ov * 2 + .04, .08, .34, 0, he + rise + .1, 0, o.cap ?? 'd');
}
/* point on the +z (s=1) or -z roof slope of a hall, q metres down from the ridge */
const onRoof = (d, he, rise, q, s = 1) => { const a = Math.atan2(rise, d / 2); return [he + rise + .1 - Math.sin(a) * q, s * Math.cos(a) * q, s * a]; };
/* barrel vault along z */
function vault(b, w, h, len, col, o = {}) {
  const n = o.n || 12, e = o.e || 1; b.loft([{ at: -len / 2, pts: arc(w, h, n, e) }, { at: len / 2, pts: arc(w, h, n, e) }], 0, 0, 0, col, { crease: .9, rough: .8, ...o });
  for (let i = 0; i < (o.ribs || 0); i++) { const z = -len / 2 + (i + .5) * len / o.ribs; b.loft([{ at: z - .05, pts: arc(w + .1, h + .05, n, e) }, { at: z + .05, pts: arc(w + .1, h + .05, n, e) }], 0, 0, 0, o.ribCol || 'd', { crease: .9 }); }
}
/* band lying on a vault between arc angles a0..a1 */
function vpanel(b, w, h, len, z, col = 't', a0 = 0, a1 = PI, e = 1, lift = .07) { const p = arc(w + lift * 2, h + lift, 10, e, a0, a1).concat(arc(w, h, 10, e, a0, a1).reverse()); b.loft([{ at: z - len / 2, pts: p }, { at: z + len / 2, pts: p }], 0, 0, 0, col, { crease: .9 }); }
/* thick open arch, tunnel along x */
function shell(b, w, h, t, len, col, o = {}) { b.ext(arc(w, h, o.n || 14).concat(arc(w - t * 2, h - t, o.n || 14).reverse()), len, 0, 0, 0, col, { bevel: 0, crease: .9, ...o }); }
function block(b, w, h, d, x, y, z, col, o = {}) {
  b.box(w, h, d, x, y + h / 2, z, col, { rough: o.rough ?? .85 }); const p = o.par ?? .3, t = o.pt ?? .18, pc = o.parCol ?? col;
  if (p) for (const s of [-1, 1]) { b.box(w + .06, p, t, x, y + h + p / 2, z + s * (d / 2 - t / 2 + .03), pc); b.box(t, p, d - t * 2 + .06, x + s * (w / 2 - t / 2 + .03), y + h + p / 2, z, pc); }
  b.box(w - t * 2, .05, d - t * 2, x, y + h + .025, z, o.roof ?? ROOF, { rough: .95 });
}
/* facade parts: wall plane at local z = 0 facing +z */
function wins(b, len, n, y = 1.4, o = {}) { const w = o.w ?? Math.min(.8, len / n * .6), h = o.h ?? .6; for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * len / n, lit = o.lit === 1 || (o.lit === 2 && (i * 5 + n) % 3 > 0); b.box(w + .12, h + .12, .06, x, y, .02, o.frame ?? 'd'); b.box(w, h, .05, x, y, .04, lit ? (o.warm ? WARM : LIT) : GL); if (o.sill) b.box(w + .2, .06, .14, x, y - h / 2 - .08, .05, o.sill); } }
function mdoor(b, w = .9, h = 1.8, col = 'd') { b.box(w + .16, h + .08, .08, 0, h / 2 + .04, .02, 'm'); b.box(w, h, .06, 0, h / 2, .05, col); b.box(.05, .12, .04, w * .32, h * .5, .09, 's'); }
function roll(b, w, h, o = {}) {
  const op = o.open || 0, fc = o.frame ?? 'd'; b.box(w + .5, .3, .22, 0, h + .15, .08, fc); for (const s of [-1, 1]) b.box(.25, h, .22, s * (w / 2 + .125), h / 2, .08, fc);
  if (op) b.box(w, h * op, .06, 0, h * op / 2, .01, 'k'); const ph = h * (1 - op), n = Math.round(ph / .22);
  if (n) { b.box(w, ph, .08, 0, h - ph / 2, .03, o.col ?? 0x8b8f8c, { metal: .5, rough: .5 }); for (let i = 0; i < n; i++) b.box(w, .04, .1, 0, h - (i + .5) * ph / n, .04, 'm'); }
  if (o.haz) for (const s of [-1, 1]) for (let i = 0; i < 4; i++) b.box(.26, .2, .23, s * (w / 2 + .125), .1 + i * .2, .085, i % 2 ? 'k' : YEL);
}
function ac(b, w = 1) { b.box(w, .6, .7, 0, .38, 0, 0xb4b7b5, { metal: .4, rough: .5 }); b.box(w * .9, .08, .6, 0, .04, 0, 'm'); b.cyl(.27, .03, 0, .685, 0, 'm', { seg: 8 }); b.cyl(.23, .04, 0, .69, 0, 'k', { seg: 8 }); b.box(w * .8, .36, .02, 0, .4, .36, 'm'); }
function vent(b, r = .18, h = .45) { b.cyl(r * .6, h, 0, h / 2, 0, 's', { seg: 6 }); b.cyl(r, .1, 0, h + .02, 0, 's', { seg: 8, rt: .4 }); }
function ladder(b, h, w = .36) { for (const s of [-1, 1]) rod(b, [s * w / 2, 0, .08], [s * w / 2, h, .08], .02, 'm', 3); for (let y = .25; y < h; y += .3) b.box(w, .03, .03, 0, y, .08, 'm'); }
/* stairs climbing along +x from the origin */
function stairs(b, run, h, w = .8, col = 'm', hr = 1) {
  const n = Math.ceil(h / .24); for (let i = 0; i < n; i++) b.box(run / n + .02, .05, w, (i + .5) * run / n, (i + 1) * h / n, 0, col);
  for (const s of [-1, 1]) { bar(b, [0, 0, s * w / 2], [run, h, s * w / 2], .04, .14, col); if (hr) { rod(b, [0, .85, s * w / 2], [run, h + .85, s * w / 2], .02, col, 3); rod(b, [0, 0, s * w / 2], [0, .85, s * w / 2], .02, col, 3); rod(b, [run, h, s * w / 2], [run, h + .85, s * w / 2], .02, col, 3); } }
}
function rail(b, pts, h = .85, col = 'm') { for (let i = 0; i < pts.length; i++) { const p = pts[i]; rod(b, p, [p[0], p[1] + h, p[2]], .02, col, 3); if (i) { const q = pts[i - 1]; for (const k of [1, .5]) rod(b, [q[0], q[1] + h * k, q[2]], [p[0], p[1] + h * k, p[2]], .016, col, 3); } } }
function lattice(b, h, w0 = .7, w1 = .3, n = 7, col = 'm') {
  const c = [[1, 1], [1, -1], [-1, -1], [-1, 1]], W = t => (w0 + (w1 - w0) * t) / 2; c.forEach(q => rod(b, [q[0] * W(0), 0, q[1] * W(0)], [q[0] * W(1), h, q[1] * W(1)], .035, col, 4));
  for (let i = 0; i < n; i++) { const y0 = h * i / n, y1 = h * (i + 1) / n, a = W(i / n), e = W((i + 1) / n); for (let k = 0; k < 4; k++) { const p = c[k], q = c[(k + 1) % 4], f = (i + k) % 2, u = f ? q : p, v = f ? p : q; rod(b, [p[0] * e, y1, p[1] * e], [q[0] * e, y1, q[1] * e], .018, col, 3); rod(b, [u[0] * a, y0, u[1] * a], [v[0] * e, y1, v[1] * e], .016, col, 3); } }
}
function guys(b, h, R, n = 3, a0 = .5, y0 = 0) { for (let k = 0; k < n; k++) { const a = a0 + k * TAU / n, x = Math.sin(a) * R, z = Math.cos(a) * R; rod(b, [0, h, 0], [x, y0, z], .012, 'k', 3); b.box(.2, .12, .2, x, y0 + .06, z, CONC2); } }
function whip(b, x, y, z, h = 1.6) { b.cyl(.035, .2, x, y + .1, z, 'k', { seg: 5 }); b.cyl(.012, h, x, y + .2 + h / 2, z, 'k', { seg: 3 }); }
function comms(b, h, w0 = .8, o = {}) {
  lattice(b, h, w0, .28, Math.round(h / .75)); b.box(.4, .06, .4, 0, h, 0, 'm'); b.cyl(.015, 1.4, 0, h + .7, 0, 'k', { seg: 3 }); b.box(.09, .09, .09, 0, h + 1.42, 0, lamp(0xff3020));
  for (const s of [-1, 1]) { b.box(1, .04, .04, 0, h - .3, s * .16, 'm'); b.cyl(.03, .9, s * .5, h + .05, s * .16, 'w', { seg: 4 }); }
  if (!o.bare) { b.cyl(.3, .16, .26, h * .78, .14, 'w', { rx: HP, seg: 10 }); b.cyl(.24, .14, -.24, h * .62, -.1, 'w', { rz: HP, seg: 10 }); b.box(.12, .7, .2, -.2, h * .86, .16, 'w'); }
  if (o.guy) guys(b, h * .9, o.guy, 3, o.ga ?? .5);
}
function radome(b, r, base = 0, col = 'w') {
  const p = []; for (let i = 0; i <= 9; i++) { const a = -.85 + (HP + .85) * i / 9; p.push([Math.max(.001, Math.cos(a) * r), Math.sin(a) * r]); } const y = base + r * .75;
  if (base) { b.cyl(r * .7, base, 0, base / 2, 0, CONC, { seg: 12 }); b.cyl(r * .74, .08, 0, base, 0, 'm', { seg: 12 }); } b.lathe(p, 0, y, 0, col, { axis: 'y', seg: 20, rough: .35, crease: 1 });
  for (const a of [-.3, .3, .9]) b.torus(Math.cos(a) * r + .003, .012, 0, y + Math.sin(a) * r, 0, 0xb4b8bc, { rx: HP, seg: 18 }); for (let k = 0; k < 3; k++) b.torus(r + .003, .012, 0, y, 0, 0xb4b8bc, { ry: k * PI / 3 + .3, seg: 18 });
}
/* dish antenna on a pedestal, boresight +z raised by el */
function dish(b, r, el = .7, col = 'w') {
  b.cyl(r * .16, r * .9, 0, r * .45, 0, 'd', { seg: 6, rt: .7 }); b.box(r * .46, r * .3, r * .34, 0, r * .98, 0, 'm');
  b.at(0, r * 1.05, 0, [-el, 0, 0], () => {
    const d = r * .26, pr = [[.001, -.04]]; for (let i = 1; i <= 5; i++) pr.push([r * i / 5, d * (i / 5) ** 2 - .04]); for (let i = 5; i >= 0; i--) pr.push([Math.max(.001, r * i / 5), d * (i / 5) ** 2]);
    b.lathe(pr, 0, 0, r * .16, col, { seg: 14, rough: .4 }); for (let k = 0; k < 3; k++) { const a = k * TAU / 3 + .5; rod(b, [Math.cos(a) * r * .9, Math.sin(a) * r * .9, r * .16 + d * .8], [0, 0, r * .82], .012 + r * .012, 'm', 3); }
    b.cyl(r * .08, r * .16, 0, 0, r * .84, 'm', { rx: HP, seg: 6 }); b.box(r * .3, r * .3, r * .2, 0, 0, r * .05, 'm');
  });
}
/* rotating flat-panel radar (pivot at local origin) */
function panel(b, w, h, tilt = .22, col = 'p') {
  b.cyl(.14, .5, 0, .25, 0, 'm', { seg: 8 }); b.box(w * .5, .12, .3, 0, .52, 0, 'm');
  b.at(0, .58 + h / 2, 0, [-tilt, 0, 0], () => { rb(b, w, h, .14, 0, 0, 0, col, .04); b.box(w * .92, h * .9, .03, 0, 0, .075, 'd'); for (let i = 1; i < 4; i++) b.box(w * .9, .025, .04, 0, -h / 2 + i * h / 4, .085, 'm'); b.box(w * .7, .08, .1, 0, h / 2 + .08, 0, 'm'); b.box(.2, h * .7, .2, 0, 0, -.14, 'm'); });
}
function tank(b, r, h, col = 'w', o = {}) {
  b.lathe([[r, 0], [r, h], [r * .97, h + .04], [r * .5, h + r * .16], [.001, h + r * .2]], 0, 0, 0, col, { axis: 'y', seg: 18, rough: .45, metal: .3 });
  for (const y of o.bands || [h * .72]) b.cyl(r + .015, o.bw || .18, 0, y, 0, o.band ?? 't', { seg: 18 }); b.cyl(.14, .1, 0, h + r * .2, 0, 'm', { seg: 6 }); b.cyl(r + .02, .06, 0, h, 0, 'm', { seg: 18 });
  b.at(0, 0, r, 0, () => ladder(b, h + .1)); b.cyl(.07, .5, r * .6, .25, r * .7, 's', { seg: 5 });
}
function htank(b, r, len, col = 'w', band = 't') {
  b.lathe([[.001, -len / 2 - r * .3], [r * .7, -len / 2 - r * .2], [r, -len / 2], [r, len / 2], [r * .7, len / 2 + r * .2], [.001, len / 2 + r * .3]], 0, r + .25, 0, col, { seg: 14, rough: .45, metal: .3 });
  for (const s of [-1, 1]) { b.box(r * 1.7, r + .2, .16, 0, (r + .2) / 2, s * len * .32, CONC2); } b.cyl(r + .012, .22, 0, r + .25, 0, band, { rx: HP, seg: 14 }); b.cyl(.16, .14, 0, r * 2 + .28, len * .2, 'm', { seg: 6 });
}
function genset(b, col = 'p') {
  b.box(1.0, .14, 2.0, 0, .09, 0, 'm'); rb(b, .95, .95, 1.8, 0, .66, 0, col, .07); for (let i = 0; i < 4; i++) for (const s of [-1, 1]) b.box(.02, .04, .6, s * .48, .5 + i * .13, .45, 'k');
  b.box(.6, .5, .02, 0, .7, -.905, 'k'); b.box(.3, .3, .03, .2, .8, .905, 'm'); b.cyl(.05, .5, .28, 1.38, -.55, 'm', { seg: 5 }); b.box(.14, .03, .14, .28, 1.66, -.55, 'm', { rz: .5 });
}
function tyre(b, x, y, z, r = .42, w = .3) { b.lathe([[r * .5, -w / 2], [r * .92, -w / 2], [r, -w * .3], [r, w * .3], [r * .92, w / 2], [r * .5, w / 2]], x, y, z, 'k', { axis: 'x', seg: 12, rough: .95 }); b.cyl(r * .52, w * .8, x, y, z, 'd', { rz: HP, seg: 8 }); }

/* ---------- field works and props ---------- */
function hesco(b, len, h = 1.2, d = 1) {
  const n = Math.max(1, Math.round(len / 1.1)), u = len / n;
  for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * u; b.box(u - .04, h, d, x, h / 2, 0, HES, { rough: .95 }); b.box(u - .18, .08, d - .16, x, h, 0, DIRT, { rough: 1 }); }
  for (let i = 0; i <= n; i++) for (const s of [-1, 1]) b.box(.035, h, .035, (i - n / 2) * u, h / 2, s * d / 2, GALV); for (const s of [-1, 1]) for (const k of [.34, .67, 1]) b.box(len, .02, .02, 0, h * k - .01, s * (d / 2 + .004), GALV);
}
const bagG = () => T('bag', m => { const s = k => K.sup(.36 * k, .2 * k, 2.6, 0, 0, 6); m.loft([{ at: -.32, pts: s(.5) }, { at: -.2, pts: s(1) }, { at: .2, pts: s(1) }, { at: .32, pts: s(.5) }], 0, 0, 0, 0, { axis: 'x', crease: 1.3 }); });
const bag = (b, x, y, z, ry, i = 0) => b._add(bagG(), i % 3 ? BAG : BAG2, x, y, z, 1, 1, 1, { ry, rough: 1 });
function bagWall(b, len, rows = 3) { const n = Math.max(1, Math.round(len / .6)); for (let r = 0; r < rows; r++) for (let i = 0; i < n - (r % 2); i++) bag(b, (i - (n - 1 - (r % 2)) / 2) * len / n, .1 + r * .19, 0, 0, i + r); }
function bagRing(b, R, a0 = 0, a1 = TAU, rows = 3, y0 = 0) { const n = Math.round(R * (a1 - a0) / .6); for (let r = 0; r < rows; r++) for (let i = 0; i < n; i++) { const a = a0 + (i + (r % 2) * .5) * (a1 - a0) / n; bag(b, Math.sin(a) * R, y0 + .1 + r * .19, Math.cos(a) * R, a, i + r); } }
function twall(b, len, h = 2.2) { const n = Math.max(1, Math.round(len)), u = len / n; for (let i = 0; i < n; i++) b.ext([[-.32, 0], [.32, 0], [.32, .14], [.1, .34], [.08, h], [-.08, h], [-.1, .34], [-.32, .14]], u - .04, (i - (n - 1) / 2) * u, 0, 0, CONC, { bevel: 0, rough: .95 }); }
function jersey(b, len) { const n = Math.max(1, Math.round(len / 1.6)), u = len / n; for (let i = 0; i < n; i++) b.ext([[-.28, 0], [.28, 0], [.28, .1], [.11, .34], [.07, .8], [-.07, .8], [-.11, .34], [-.28, .1]], u - .05, (i - (n - 1) / 2) * u, 0, 0, CONC, { bevel: 0, rough: .95 }); }
/* ISO container, long axis z, doors at +z */
function container(b, col, L = 3.6, o = {}) {
  const W = 1.5, H = 1.55, n = Math.round(L / .3), m = { rough: .6, metal: .3 }; b.box(W, H, L, 0, H / 2, 0, col, m);
  for (let i = 0; i < n; i++) b.box(W + .05, H + .03, L / n * .5, 0, H / 2 + .005, (i - (n - 1) / 2) * L / n * .96, col, m);
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.1, H + .04, .1, sx * (W / 2 - .02), H / 2, sz * (L / 2 - .02), 'd'); for (const s of [-1, 1]) for (const y of [.04, H]) b.box(W + .06, .08, .09, 0, y, s * L / 2, 'd');
  if (o.open) { b.box(W - .16, H - .16, .04, 0, H / 2, L / 2 + .01, 'k'); for (const s of [-1, 1]) b.box(.04, H - .14, W / 2 - .06, s * (W / 2 - .02), H / 2, L / 2 + W / 4, col, m); }
  else { b.box(W - .12, H - .14, .04, 0, H / 2, L / 2 + .03, col, m); b.box(.03, H - .14, .05, 0, H / 2, L / 2 + .035, 'k'); for (const x of [-.5, -.2, .2, .5]) b.cyl(.02, H - .1, x, H / 2, L / 2 + .07, 's', { seg: 3 }); }
}
function crates(b, n = 4, seed = 0) { for (let i = 0; i < n; i++) { const k = (i + seed) % 3; b.box(.9, .6 + k * .12, .9, (i - (n - 1) / 2) * 1.0, .3 + k * .06, 0, i % 2 ? CRATE : 0xa58848, { ry: (k - 1) * .12 }); b.box(.94, .06, .94, (i - (n - 1) / 2) * 1.0, .5, 0, 0x6f5628, { ry: (k - 1) * .12 }); } }
function pallet(b, col = TAND, h = .9) { b.box(1.1, .12, 1.1, 0, .06, 0, WOOD); rb(b, 1.0, h, 1.0, 0, .12 + h / 2, 0, col, .1, { rough: .95 }); for (const s of [-1, 1]) { b.box(.05, h + .02, 1.02, s * .28, .12 + h / 2, 0, 'k'); b.box(1.02, h + .02, .05, 0, .12 + h / 2, s * .28, 'k'); } }
function drum(b, x, z, col = 0x3a5a7a, y = 0) { b.cyl(.29, .88, x, y + .44, z, col, { seg: 10, metal: .5, rough: .55 }); for (const k of [.3, .6]) b.cyl(.3, .04, x, y + k, z, col, { seg: 10, metal: .5 }); b.cyl(.26, .02, x, y + .885, z, 'm', { seg: 10 }); }
function tires(b, n = 3, r = .34) { for (let i = 0; i < n; i++) b.torus(r, r * .44, (i % 2) * .06, r * .44 + i * r * .86, ((i * 7) % 3 - 1) * .04, 'k', { rx: HP, seg: 10, rough: .95 }); }
/* `hoist`: its cloth is a part of its own, which the client takes down and runs up */
function flag(b, h = 4.5, w = 1.4, hoist = 0) {
  const H = h * 1.15, n = b.fac && nation(b.fac), o = { r: .05, seg: 7, ball: 1, col: 's', dir: HP }; b.box(.38, .16, .38, 0, .08, 0, CONC2); if (!hoist || !n) return staff(b, n, 0, 0, 0, H, w * 1.7, o);
  staff(b, null, 0, 0, 0, H, 0, { ...o, team: false }); const was = b.cur, y = H - .03; b.part('hoist'); cloth(b, n, 0, y, 0, w * 1.7, HP); pennant(b, 0, y - w * 1.7 / aspect(n) * 1.06, 0, w * 1.22, HP); b.part(was);
}
function light(b, h = 3.8, n = 2, ry = 0) { b.cyl(.05, h, 0, h / 2, 0, 'm', { seg: 5 }); b.box(.3, .2, .3, 0, .1, 0, CONC2); b.at(0, h, 0, ry, () => { b.box(n * .34, .05, .05, 0, 0, 0, 'm'); for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * .34; b.box(.26, .14, .2, x, -.02, .12, 'd', { rx: .6 }); b.box(.2, .02, .14, x, -.085, .17, lamp(0xfff0c8), { rx: .6 }); } }); }
/* draped sheet: hf(u, v) gives the height over u, v in -1..1 */
function sheet(b, w, d, hf, col, o = {}) {
  const nx = o.nx || 8, nz = o.nz || 6, st = [];
  for (let k = 0; k <= nz; k++) { const v = k / nz * 2 - 1, t = [], u = []; for (let i = 0; i <= nx; i++) { const q = i / nx * 2 - 1, y = hf(q, v), x = q * w / 2 * (1 + (o.jag || 0) * Math.sin(k * 2.4)); t.push([x, y]); u.push([x, y - .04]); } st.push({ at: v * d / 2, pts: t.concat(u.reverse()) }); }
  b.loft(st, 0, 0, 0, col, { rough: 1, crease: 1.3, ...o });
}
function net(b, w, d, h, col = 'p', o = {}) {
  const e = o.edge ?? .3, f = o.front ?? e; sheet(b, w, d, (u, v) => { const m = Math.max(Math.abs(u), Math.abs(v)), lo = v > 0 ? e + (f - e) * v : e; return lo + (h - lo) * (1 - m ** 3) * (.8 + .2 * Math.cos(u * 4.4) * Math.cos(v * 3.8)); }, col, { jag: .05, ...o });
  for (const [x, z] of [[-.4, -.4], [.4, -.4], [-.4, .42], [.4, .42], [0, 0]]) b.cyl(.03, h * .85, x * w, h * .42, z * d, WOOD, { seg: 4 });
}
function scrap(b, R, n, seed = 1) {
  let s = seed * 7919 + 13; const r = () => (s = (s * 9301 + 49297) % 233280) / 233280; b.sph(R * .85, 0, 0, 0, 0x5c4c3c, { half: 1, sy: .42, seg: 8, rough: 1 });
  for (let i = 0; i < n; i++) { const a = r() * TAU, q = r() * R * .9, k = 1 - q / R, col = [RUST, 0x6e5a48, 0x7c8488, 0x5a4636, 0x8a8f8c, 0x92562e][i % 6], x = Math.sin(a) * q, z = Math.cos(a) * q, y = .1 + k * R * .38;
    if (i % 4 === 3) b.cyl(.04 + r() * .05, .8 + r() * 1.1, x, y + .1, z, col, { rx: 1.2 + r() * .5, ry: r() * TAU, seg: 5, metal: .5 }); else b.box(.4 + r() * .8, .04 + r() * .25, .4 + r() * .7, x, y, z, col, { rx: (r() - .5) * 1.1, ry: r() * TAU, rz: (r() - .5) * 1.1, metal: .5, rough: .7 }); }
}
function forklift(b) {
  rb(b, .95, .6, 1.5, 0, .55, -.1, 0xc9a646, .1); b.box(.9, .5, .5, 0, .6, -.75, 'd'); for (const s of [-1, 1]) { tyre(b, s * .5, .26, .45, .26, .2); tyre(b, s * .46, .22, -.6, .22, .18); for (const z of [-.5, .4]) rod(b, [s * .42, .85, z], [s * .42, 1.75, z * .8], .03, 'k', 4); bar(b, [s * .3, .1, .78], [s * .3, 2.0, .78], .08, .1, 'm'); b.box(.1, .05, 1.0, s * .26, .12, 1.3, 's'); }
  b.box(.95, .05, 1.1, 0, 1.76, -.05, 'k'); b.box(.7, .5, .06, 0, .5, .84, 'm'); b.box(.5, .4, .4, 0, 1.0, -.2, 'k');
}

const PH = (b, f, role, h) => { b.box(2, h, 2, 0, G + h / 2, 0, f === 'meridian' ? MCON : MUD); b.meta.h = h; };
const HQ = {
  coalition(b) {
    P(b, 0, -5.4, 0, () => hesco(b, 11.2, 1.25)); P(b, -5.4, -.9, HP, () => hesco(b, 7.6, 1.25)); P(b, 5.4, -3.1, HP, () => hesco(b, 3.4, 1.25));
    /* command block with watch floor */
    block(b, 6.4, 2.9, 4.2, -1.4, G, -2.3, TANW, { par: .35 }); b.box(6.46, .4, 4.26, -1.4, G + .2, -2.3, TAND); for (let i = 0; i < 5; i++) b.box(.04, 2.45, .03, -4.6 + i * 1.6, G + 1.65, -.19, TAND);
    P(b, -2.7, -.2, 0, () => wins(b, 3.4, 4, 1.8, { w: .5, h: .55, lit: 2 })); P(b, .7, -.2, 0, () => { mdoor(b, 1.0, 1.9); b.box(1.9, .08, 1.2, 0, 2.2, .6, 't'); for (const s of [-1, 1]) rod(b, [s * .85, 0, 1.1], [s * .85, 2.2, 1.1], .03); b.box(1.7, .1, 1.0, 0, .0, .55, CONC); b.box(.3, .12, .1, 0, 2.05, .1, lamp(0xfff0c8)); });
    const R = G + 2.9; block(b, 3.4, 2.1, 2.8, -2.7, R, -2.7, TANW, { par: .2 }); b.box(3.7, .12, 3.1, -2.7, R + 2.2, -2.7, 'd');
    b.box(3.0, .7, .06, -2.7, R + 1.3, -1.28, LIT); b.box(.06, .7, 2.2, -.98, R + 1.3, -2.7, LIT); b.box(.06, .7, 2.2, -4.42, R + 1.3, -2.7, GL); for (let i = 0; i < 4; i++) b.box(.07, .74, .08, -4.0 + i * .87, R + 1.3, -1.27, 'd'); b.box(3.44, .3, 2.84, -2.7, R + .75, -2.7, 't');
    b.part('radar', [-3.3, R + 2.26, -3.1]); b.at(-3.3, R + 2.26, -3.1, 0, () => panel(b, 1.5, 1.0)); b.part('body'); whip(b, -1.4, R + 2.3, -1.6, 2); whip(b, -1.4, R + 2.3, -3.8, 1.5); b.at(-2.2, R + 2.26, -2.0, .4, () => dish(b, .45, .8));
    b.box(2.2, .06, 1.2, .4, R + .08, -1.1, 't'); b.box(2.2, .07, .12, .4, R + .08, -1.1, WHT); b.at(.1, R + .05, -2.6, 0, () => ac(b)); b.at(1.2, R + .05, -2.6, 0, () => ac(b)); b.at(-.4, R + .05, -3.8, 0, () => vent(b)); b.at(-3.6, R + .05, -.75, 0, () => dish(b, .5, .9));
    b.at(1.1, R + .05, -3.7, 0, () => comms(b, 4.6, .7)); for (const [x, z] of [[1.6, -.4], [-.9, -4.2], [1.6, -4.2]]) rod(b, [1.1, R + 4.2, -3.7], [x, R + .35, z], .012, 'k', 3);
    b.tube([[-1.0, R + .12, -3.3], [-.2, R + .12, -3.2], [.6, R + .12, -3.5], [1.0, R + .12, -3.6]], .04, 'k', { seg: 4 });
    /* radome, containerised annex, yard */
    P(b, 3.5, -3.3, 0, () => radome(b, 1.25, 1.3)); P(b, 3.0, .9, 0, () => container(b, TAND)); P(b, 4.65, .9, 0, () => container(b, OLV)); b.at(3.0, G + 1.6, .2, 0, () => ac(b, .8)); whip(b, 4.9, G + 1.6, -.5, 2.2); b.box(1.3, .04, 2.0, 4.65, G + 1.6, 1.2, 't');
    P(b, 4.7, 3.9, HP, () => genset(b)); b.tube([[4.0, G + .06, 3.6], [3.4, G + .06, 3.2], [3.0, G + .06, 2.9]], .04, 'k', { seg: 4 });
    b.box(4.8, .04, 3.3, -2.5, G + .02, 2.3, ASPH, { rough: .9 }); for (let i = 0; i < 4; i++) b.box(.08, .02, 2.6, -4.6 + i * 1.4, G + .05, 2.4, WHT); b.box(4.3, .02, .08, -2.5, G + .05, 1.1, WHT);
    P(b, .7, 1.7, 0, () => bagWall(b, 2.4, 4)); P(b, -3.9, 5.5, 0, () => jersey(b, 3.4)); P(b, 3.6, 5.5, 0, () => jersey(b, 4.2)); P(b, -.6, 4.5, .5, () => jersey(b, 1.7)); P(b, 1.1, 5.0, 0, () => { bagRing(b, .7, 1.2, TAU - 1.2 + 2.4, 4); });
    P(b, -5.2, 4.7, 0, () => flag(b, 6)); P(b, 5.3, 5.0, -2.4, () => light(b, 4.2)); P(b, -5.4, 3.5, 0, () => light(b, 4.2, 2, 2));
    b.meta.h = 7;
  },
};

const POWER = {
  coalition(b) {
    /* two trailer-mounted gas turbine sets: filter house forward, silenced exhaust stack aft */
    for (const x of [-2.7, -.7]) P(b, x, -.5, 0, () => {
      b.box(1.5, .22, 4.6, 0, .32, 0, 'm'); for (const s of [-1, 1]) for (const z of [-1.6, -.9]) tyre(b, s * .7, .3, z, .3, .24); b.box(.14, .4, .14, 0, .2, 1.9, 'm');
      rb(b, 1.6, 1.45, 4.4, 0, 1.16, 0, TANW, .08, { metal: .3, rough: .6 }); for (const s of [-1, 1]) { for (let i = 0; i < 3; i++) { b.box(.03, 1.0, .8, s * .81, 1.1, -1.1 + i * 1.1, TAND); b.box(.04, .1, .05, s * .83, 1.1, -.8 + i * 1.1, 'k'); } b.box(.03, .5, .7, s * .81, 1.2, 1.8, 'k'); for (let i = 0; i < 4; i++) b.box(.05, .03, .7, s * .82, 1.02 + i * .12, 1.8, 's'); }
      b.box(1.9, 1.0, 1.7, 0, 2.42, 1.2, TANW, { metal: .3, rough: .6 }); for (const s of [-1, 1]) { b.box(.04, .8, 1.5, s * .96, 2.42, 1.2, 'k'); for (let i = 0; i < 5; i++) b.box(.1, .04, 1.56, s * .98, 2.1 + i * .16, 1.2, GALV, { rz: -s * .5 }); } b.box(1.7, .8, .04, 0, 2.42, 2.06, 'k'); for (let i = 0; i < 5; i++) b.box(1.76, .04, .1, 0, 2.1 + i * .16, 2.08, GALV, { rx: .5 });
      b.box(1.5, .05, 1.2, 0, 2.95, 1.2, 't'); b.box(1.2, .5, 1.2, 0, 2.1, -1.5, 'm'); b.lathe([[.4, 0], [.4, .2], [.54, .42], [.54, 1.5], [.4, 1.72], [.4, 2.3], [.45, 2.34], [.45, 2.44], [.34, 2.44], [.34, 2.0]], 0, 2.3, -1.5, 0xa8aaa6, { axis: 'y', seg: 14, metal: .6, rough: .45 }); b.cyl(.34, .02, 0, 4.32, -1.5, 'k', { seg: 14 });
      for (const z of [-.4, .2]) { b.cyl(.22, .16, 0, 1.96, z, 'm', { seg: 8 }); b.cyl(.18, .02, 0, 2.05, z, 'k', { seg: 8 }); } b.at(.81, .5, .3, HP, () => ladder(b, 1.4));
    });
    /* fuel tank in a bund, transformer and take-off gantry */
    P(b, 2.4, -2.3, 0, () => { tank(b, 1.15, 2.4); for (const s of [-1, 1]) { b.box(3.0, .4, .14, 0, .2, s * 1.45, CONC); b.box(.14, .4, 2.9, s * 1.45, .2, 0, CONC); } });
    b.tube([[1.3, G + .3, -2.0], [.7, G + .3, -1.6], [.4, G + .3, -.6], [.2, G + .5, -.2]], .06, 's', { seg: 5 }); b.tube([[1.3, G + .45, -2.4], [.3, G + .45, -2.6], [-1.6, G + .45, -2.9], [-1.9, G + .5, -2.4]], .05, 's', { seg: 5 });
    P(b, 2.3, 1.5, 0, () => {
      b.box(1.7, .16, 1.4, 0, .08, 0, CONC2); b.box(1.1, 1.1, .8, 0, .72, 0, 0x6c7478, { metal: .5, rough: .5 }); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.04, .8, .22, -.45 + i * .18, .7, s * .52, 0x5c6468, { metal: .5 }); b.cyl(.16, .9, 0, 1.5, -.2, 0x6c7478, { rz: HP, seg: 8 });
      for (let i = -1; i <= 1; i++) { b.lathe([[.05, 0], [.1, .06], [.05, .12], [.1, .18], [.05, .24], [.1, .3], [.05, .36], [.09, .42], [.03, .5]], i * .34, 1.27, .2, 0x7a4630, { axis: 'y', seg: 8, rough: .4 }); b.tube([[i * .34, 1.78, .2], [i * .4, 2.4, .9], [i * .5, 3.05, 1.7]], .02, 'k', { seg: 4 }); }
      for (const s of [-1, 1]) { b.box(.14, 3.3, .14, s * .95, 1.65, 1.7, GALV, { metal: .6 }); bar(b, [s * .95, 2.5, 1.7], [s * .5, 3.2, 1.7], .06, .06, GALV); } b.box(2.2, .14, .16, 0, 3.3, 1.7, GALV, { metal: .6 }); for (let i = -1; i <= 1; i++) { b.cyl(.05, .3, i * .5, 3.1, 1.7, 0x7a4630, { seg: 6 }); b.tube([[i * .5, 3.0, 1.7], [i * .5, 2.7, 2.2], [i * .5, 2.8, 2.5]], .02, 'k', { seg: 4 }); }
      b.box(.12, .1, 2.6, -1.4, .05, .4, 'm'); b.box(1.6, .1, .12, -2.1, .05, -.3, 'm');
    });
    P(b, .9, 2.6, 0, () => { rb(b, 1.3, 1.5, 2.2, 0, .8, 0, TAND, .06); mdoor(b, .7, 1.3, 'd'); b.box(1.0, .04, 1.8, 0, 1.56, 0, 't'); });
    P(b, -3.75, -.4, HP, () => twall(b, 7, 2.0)); P(b, -1.2, 3.75, 0, () => jersey(b, 4.8)); P(b, 3.6, 3.7, -2.5, () => light(b, 3.6)); P(b, -1.7, 2.7, 0, () => { drum(b, 0, 0, RED); drum(b, .65, .1, 0x3a5a7a); drum(b, .3, .6, RED); });
    b.meta.h = 4.6;
  },
};
const DEPOT = {
  coalition(b) {
    /* K-span arch warehouse */
    P(b, -2.4, -1.4, 0, () => {
      vault(b, 4.6, 2.7, 5.8, TANW, { ribs: 9, ribCol: TAND, n: 14, metal: .3, rough: .6 }); vpanel(b, 4.6, 2.7, .8, -1.9, 't', .5, PI - .5); vpanel(b, 4.6, 2.7, .8, 1.3, 't', .5, PI - .5);
      b.at(-.5, 0, 2.9, 0, () => roll(b, 2.2, 1.9, { open: .55, haz: 1 })); b.at(1.5, 0, 2.9, 0, () => mdoor(b, .7, 1.6)); b.box(.3, .12, .1, -.5, 2.35, 2.96, lamp(0xfff0c8)); b.box(4.7, .3, 5.9, 0, .05, 0, CONC2);
      for (const z of [-1.5, .9]) b.at(0, 2.66, z, 0, () => vent(b, .22, .3));
    });
    P(b, 2.7, -4.5, 0, () => hesco(b, 4.4, 1.2, .8));
    P(b, 1.3, -2.2, 0, () => container(b, OLV)); P(b, 2.95, -2.2, 0, () => container(b, 0x8a5a34)); P(b, 4.45, -2.0, .04, () => container(b, TAND)); b.at(2.1, G + 1.6, -2.1, -.05, () => container(b, 0x3f5a72)); b.at(4.4, G + 1.6, -2.3, 0, () => container(b, 0x777c78, 3.6, { open: 0 }));
    /* landing zone for the supply lifters */
    b.box(4.5, .05, 4.1, 2.45, G + .02, 2.75, 0x4a4b48, { rough: .9, metal: .2 }); for (let i = 1; i < 6; i++) b.box(.02, .012, 4.1, .2 + i * .75, G + .05, 2.75, 'k'); b.lathe([[1.45, 0], [1.6, 0], [1.6, .02], [1.45, .02]], 2.45, G + .045, 2.75, WHT, { axis: 'y', seg: 24 });
    for (const s of [-1, 1]) b.box(.16, .02, 1.3, 2.45 + s * .45, G + .06, 2.75, WHT); b.box(.9, .02, .16, 2.45, G + .06, 2.75, WHT); for (const sx of [-1, 1]) for (const sz of [-1, 1]) { b.box(.5, .02, .12, 2.45 + sx * 1.9, G + .06, 2.75 + sz * 1.9, 't'); b.box(.12, .02, .5, 2.45 + sx * 2.09, G + .06, 2.75 + sz * 1.71, 't'); b.box(.12, .1, .12, 2.45 + sx * 2.15, G + .08, 2.75 + sz * 1.95, lamp(0x60ff90)); }
    [[-4.3, 2.5, TAND], [-3.1, 2.5, OLV], [-4.3, 3.7, 0xcfd2d0], [-3.1, 3.7, TAND], [-1.9, 2.5, CRATE]].forEach((q, i) => P(b, q[0], q[1], (i % 3 - 1) * .08, () => pallet(b, q[2], .7 + (i % 2) * .3)));
    P(b, -1.3, 3.8, -.7, () => forklift(b)); P(b, -4.4, 4.6, 0, () => { for (let i = 0; i < 4; i++) drum(b, i * .64, 0, i % 2 ? OLV : 0x3a5a7a); }); P(b, 4.75, .3, -2.2, () => light(b, 4)); P(b, -.2, 4.7, 2.4, () => light(b, 4));
    P(b, .25, -4.4, 0, () => jersey(b, .01)); b.meta.h = 4;
  },
};
const BARRACKS = {
  coalition(b) {
    /* arched shelter tents with environmental control units */
    for (let i = -1; i <= 1; i++) P(b, i * 2.5, -.9, 0, () => {
      vault(b, 2.2, 1.8, 4.6, FAB, { e: .7, ribs: 5, ribCol: 0x94886a, rough: 1 }); vpanel(b, 2.2, 1.8, 1.2, -.4, 't', 1.05, PI - 1.05, .7); b.box(.7, 1.3, .04, 0, .65, 2.31, 0x5e5846); b.box(.74, .06, .06, 0, 1.33, 2.32, 'd'); for (const s of [-1, 1]) { b.box(.3, .3, .03, s * .7, 1.0, 2.31, GL); for (const z of [-1.2, .4]) b.box(.03, .3, .4, s * .98, 1.05, z, GL, { rz: s * .25 }); for (let k = 0; k < 3; k++) rod(b, [s * 1.05, .5, -1.8 + k * 1.8], [s * 1.25, 0, -1.8 + k * 1.8], .01, 'k', 3); }
      b.box(.9, .06, 1.2, 0, .03, 2.95, WOOD);
    });
    for (const x of [-1.25, 1.25]) { P(b, x, 2.1, 0, () => { rb(b, .7, .8, .9, 0, .5, 0, TAND, .06); b.box(.5, .5, .02, 0, .5, .46, 'k'); b.cyl(.2, .03, 0, .91, 0, 'k', { seg: 8 }); }); for (const s of [-1, 1]) b.tube([[x + s * .3, G + .6, 1.9], [x + s * .7, G + .9, 1.75], [x + s * .95, G + 1.0, 1.42]], .13, 0x8a8468, { seg: 6 }); }
    P(b, 0, -3.58, 0, () => hesco(b, 7.6, 1.25, .6));
    /* duck-and-cover shelter, yard */
    P(b, 2.6, 3.3, 0, () => { shell(b, 1.5, 1.1, .14, 2.0, CONC); b.at(0, 1.02, 0, 0, () => bagWall(b, 1.8, 2)); b.at(-1.25, 0, 0, HP, () => bagWall(b, 1.5, 4)); });
    P(b, -3.3, 3.2, 0, () => flag(b, 4.6)); P(b, -1.7, 3.5, 0, () => { b.box(1.6, .5, .6, 0, .25, 0, 0xcfd2d0); b.box(1.64, .04, .64, 0, .3, 0, 0x4a80b0); b.box(1.7, .1, .7, 0, .05, 0, WOOD); }); P(b, .3, 3.5, .2, () => crates(b, 2)); P(b, 3.6, 1.9, -2.4, () => light(b, 3.4));
    b.meta.h = 3.2;
  },
};
const FACTORY = {
  coalition(b) {
    /* steel maintenance hall, three bays */
    P(b, -1.6, -2.0, 0, () => {
      hall(b, 8.0, 6.2, 3.2, 1.1, TANW, 0xa39b84); b.box(8.06, .5, 6.26, 0, .25, 0, CONC2); b.box(8.0, .36, .06, 0, 2.98, 3.12, 't');
      [[-2.8, .75], [0, 0], [2.8, .35]].forEach(q => b.at(q[0], 0, 3.1, 0, () => { roll(b, 2.2, 2.7, { open: q[1], haz: 1, col: 0x9a9d98 }); b.box(.3, .12, .12, 0, 3.0, .2, lamp(0xfff0c8)); }));
      for (let i = -1; i <= 1; i++) rb(b, 1.0, .34, .6, i * 2.6, 4.5, 0, GALV, .08, { metal: .6 });
      for (const s of [-1, 1]) { const [y, z, rx] = onRoof(6.2, 3.2, 1.1, 1.7, s); for (const x of [-3.0, 3.0]) corr(b, 1.6, 1.9, x, y + .03, z, 't', { rx }); for (const x of [-1.2, 0, 1.2]) b.box(.8, .04, 1.6, x, y + .05, z, GL, { rx }); }
      for (const z of [-2, 0, 2]) b.box(.06, 3.0, .3, -4.03, 1.7, z, TAND); b.tube([[4.06, 2.6, -2.2], [4.3, 2.7, -2.2], [4.3, 4.2, -2.2], [4.3, 4.9, -2.2]], .1, GALV, { seg: 6, metal: .6 });
    });
    /* office lean-to, fuel point */
    block(b, 2.2, 2.3, 3.6, 3.5, G, -1.7, TANW, { par: .25 }); P(b, 3.5, .1, 0, () => { wins(b, 1.8, 2, 1.5, { w: .55, h: .55, lit: 1 }); }); P(b, 4.6, -1.9, HP, () => mdoor(b, .8, 1.8)); b.at(3.5, G + 2.35, -2.4, 0, () => ac(b)); whip(b, 4.3, G + 2.5, -.2, 1.8); b.box(1.6, .05, 1.2, 3.5, G + 2.36, -.8, 't');
    P(b, 4.1, -4.8, HP, () => { htank(b, .6, 2.2); for (const s of [-1, 1]) b.box(3.2, .3, .12, 0, .15, s * 1.0, CONC); }); b.tube([[2.5, G + .2, -4.8], [2.44, G + .2, -4.0], [2.44, G + .6, -3.7]], .05, 's', { seg: 4 });
    /* apron */
    b.box(8.8, .04, 4.6, -1.6, G + .02, 3.5, ASPH, { rough: .9 }); for (let i = 0; i < 4; i++) b.box(.1, .02, 4.2, -5.8 + i * 2.8, G + .05, 3.5, YEL); for (let i = 0; i < 3; i++) for (let k = 0; k < 9; k++) b.box(.22, .02, .3, -5.3 + i * 2.8 + k * .26, G + .05, 1.36, k % 2 ? 'k' : YEL);
    /* gantry with a pulled power pack, stores */
    P(b, 3.6, 3.3, 0, () => { for (const s of [-1, 1]) { for (const z of [-.5, .5]) bar(b, [s * .8, 0, z], [s * .8, 2.3, 0], .08, .08, 0xc9a646); b.box(.1, .08, 1.2, s * .8, .04, 0, 0xc9a646); } b.box(1.9, .18, .12, 0, 2.36, 0, 0xc9a646); b.box(.2, .2, .2, 0, 2.2, 0, 'm'); rod(b, [0, 2.1, 0], [0, 1.45, 0], .015, 'k', 3);
      rb(b, .7, .6, 1.2, 0, 1.1, 0, 0x5a6068, .12, { metal: .6 }); b.cyl(.26, .4, 0, 1.1, .7, 'm', { rx: HP, seg: 8 }); b.box(.9, .1, 1.4, 0, .5, 0, 'm'); for (const s of [-1, 1]) b.box(.08, .5, 1.3, s * .4, .25, 0, 'm'); });
    P(b, 5.1, 2.5, 0, () => container(b, OLV, 3.6, { open: 1 })); P(b, 3.1, .7, 0, () => tires(b, 4, .42)); P(b, 4.0, .9, 0, () => tires(b, 3, .42)); P(b, 5.2, 5.0, 0, () => { drum(b, 0, 0, OLV); drum(b, -.65, .1, RED); });
    P(b, -5.6, 5.5, 2.4, () => light(b, 4.4, 3)); P(b, 2.5, 5.6, -2.6, () => light(b, 4.4, 3)); P(b, -5.75, 1.9, HP, () => jersey(b, 1.5));
    b.meta.h = 5.2;
  },
};

/* thick arch section band (for shell roofs running along x) */
function spanel(b, w, h, len, x, col = 't', a0 = .5, a1 = PI - .5, lift = .08) { b.ext(arc(w + lift * 2, h + lift, 10, 1, a0, a1).concat(arc(w, h, 10, 1, a0, a1).reverse()), len, x, 0, 0, col, { bevel: 0, crease: .9 }); }
function bowser(b, col = 'p') {
  b.box(1.1, .16, 3.8, 0, .55, 0, 'm'); for (const s of [-1, 1]) for (const z of [1.3, -.6, -1.4]) tyre(b, s * .58, .34, z, .34, .26);
  rb(b, 1.3, .95, 1.0, 0, 1.1, 1.4, col, .14); b.box(1.2, .36, .04, 0, 1.3, 1.9, GL); for (const s of [-1, 1]) b.box(.04, .3, .5, s * .65, 1.3, 1.45, GL); b.box(1.2, .2, .2, 0, .62, 1.9, 'm');
  b.lathe([[.001, -1.45], [.4, -1.38], [.58, -1.2], [.58, 1.0], [.4, 1.16], [.001, 1.2]], 0, 1.22, -.5, col, { seg: 12, rough: .5 }); b.cyl(.6, .2, 0, 1.22, -.5, 't', { rx: HP, seg: 12 }); for (const z of [-1.0, 0]) b.cyl(.14, .1, 0, 1.82, z, 'm', { seg: 6 }); b.box(.9, .3, .3, 0, .78, -1.75, 'm');
}
function trolley(b) {
  b.box(.9, .08, 1.9, 0, .34, 0, YEL); for (const s of [-1, 1]) for (const z of [-.7, .7]) b.cyl(.14, .1, s * .45, .14, z, 'k', { rz: HP, seg: 8 }); rod(b, [0, .3, .95], [0, .2, 1.7], .025, 'm', 3);
  for (const s of [-1, 1]) { b.lathe([[.001, -.85], [.07, -.8], [.09, -.5], [.09, .55], [.05, .78], [.001, .88]], s * .22, .5, 0, 0xc8ccd0, { seg: 8, rough: .4 }); for (let k = 0; k < 4; k++) b.box(.2, .012, .22, s * .22, .5, -.68, 'w', { rz: k * HP / 2 + .4 }); b.box(.3, .1, .08, s * .22, .42, .3, 'm'); b.box(.3, .1, .08, s * .22, .42, -.4, 'm'); }
}
function airfield(b, S, f) {
  const mer = f === 'meridian', wc = mer ? MCON : TANW, eq = mer ? OLV : TAND, y = G + .07;
  /* runway with markings and edge lights */
  b.box(5.4, .06, 15.6, -4.8, G + .03, 0, ASPH, { rough: .85 }); for (let i = 0; i < 6; i++) b.box(.2, .02, 1.3, -4.8, y, -5.6 + i * 2.24, WHT); for (const s of [-1, 1]) b.box(.12, .02, 15.3, -4.8 + s * 2.45, y, 0, WHT);
  for (const e of [-1, 1]) { for (let i = 0; i < 8; i++) b.box(.3, .02, 1.0, -4.8 + (i - 3.5) * .56, y, e * 6.95, WHT); for (const s of [-1, 1]) b.box(.5, .02, 1.3, -4.8 + s * 1.1, y, e * 4.5, WHT); }
  for (let i = 0; i < 7; i++) { b.box(.1, .12, .1, -7.6, G + .08, -7.2 + i * 2.4, lamp(0xfff0c0)); b.box(.1, .12, .1, -1.95, G + .08, -7.2 + i * 2.4, lamp(0x60a0ff)); }
  for (let i = 0; i < 4; i++) b.box(.22, .14, .22, -1.7, G + .1, 5.0 + i * .5, lamp(i < 2 ? 0xff4030 : 0xfff0e0));
  /* apron: slab joints, taxi line, four stands */
  b.box(6.9, .05, 15.6, 1.4, G + .025, 0, mer ? 0x858a80 : CONC, { rough: .9 }); for (let i = 0; i < 7; i++) b.box(6.9, .012, .04, 1.4, G + .055, -6.6 + i * 2.2, CONC2); for (let i = 0; i < 3; i++) b.box(.04, .012, 15.6, -.3 + i * 1.75, G + .055, 0, CONC2);
  b.box(.1, .02, 15.2, -1.45, y, 0, YEL); b.meta.slots = [];
  for (let i = 0; i < 4; i++) { const z = -S * .36 + i * S * .24, x = S * .06; b.box(2.4, .02, .1, -.25, y, z, YEL); b.lathe([[.5, 0], [.68, 0], [.68, .02], [.5, .02]], x, G + .055, z, 't', { axis: 'y', seg: 16 }); b.box(.12, .02, 1.1, 2.6, y, z, YEL); for (const s of [-1, 1]) b.box(1.4, .02, .08, 3.4, y, z + s * 1.75, 't'); b.meta.slots.push([x, z, -HP]); }
  /* aircraft shelter, open to the apron */
  P(b, 6.35, -4.5, 0, () => {
    const t = mer ? .42 : .14, w = 5.6, h = 3.0; shell(b, w, h, t, 2.9, mer ? 'p' : wc, { rough: mer ? .9 : .7 }); b.ext(arc(w - .2, h - .1, 14), .14, 1.38, 0, 0, mer ? MCON2 : TAND, { bevel: 0, crease: .9 }); b.box(2.9, .03, w - t * 2, 0, .02, 0, 0x2c2d2e);
    for (let k = 1; k < 6; k++) { const a = k * PI / 6; b.box(.1, .06, .16, -.6, Math.sin(a) * (h - t - .06), Math.cos(a) * (w / 2 - t - .06), lamp(0xffd890)); }
    if (mer) { for (const s of [-1, 1]) b.ext(s > 0 ? arc(w, h, 8, 1, 0, 1.2).concat([[Math.cos(1.2) * w / 2, 0]]) : arc(w, h, 8, 1, PI - .75, PI).concat([[Math.cos(PI - .75) * w / 2, 0]]).reverse(), .14, -1.52, 0, 0, MROOF, { bevel: 0, metal: .5 }); b.box(.1, .1, w + 1, -1.5, .05, 0, 'm'); spanel(b, w, h, .8, .2, 't', .7, PI - .7, .03); for (const x of [-.9, 1.0]) spanel(b, w, h, .12, x, MCON2, 0, PI, .04); }
    else { for (const x of [-1.38, -.5, .4, 1.3]) spanel(b, w, h, .12, x, TAND, 0, PI, .06); spanel(b, w, h, .7, -.05, 't', .6, PI - .6, .04); b.box(.5, .9, .7, .6, .45, -1.9, YEL); b.box(.4, .5, 1.2, .9, .25, 1.6, 'm'); }
  });
  /* control tower with surveillance radar */
  const tx = 6.3, tz = 5.0, oct = (r, a) => ({ at: a, pts: K.sup(r * 2, r * 2, 2, 0, 0, 8) });
  P(b, tx, tz, 0, () => {
    if (mer) { b.lathe([[1.0, 0], [.8, .5], [.72, 3.6], [1.25, 4.3], [1.25, 4.45]], 0, 0, 0, MCON, { axis: 'y', seg: 8, rough: .92 }); b.loft([oct(1.2, 4.45), oct(1.42, 5.4)], 0, 0, 0, GL, { axis: 'y' }); for (let k = 0; k < 8; k++) { const a = k * TAU / 8 + PI / 8; rod(b, [Math.cos(a) * 1.22, 4.45, Math.sin(a) * 1.22], [Math.cos(a) * 1.45, 5.42, Math.sin(a) * 1.45], .05, MCON2, 4); } b.cyl(1.75, .22, 0, 5.52, 0, MCON, { seg: 8 }); b.cyl(1.3, .06, 0, 5.66, 0, 't', { seg: 8 }); for (let i = 0; i < 4; i++) b.box(.3, .5, .05, 0, 1.2 + i * .75, .78, GL); block(b, 2.6, 2.0, 2.0, 0, 0, -1.9, MCON, { par: .2 }); b.at(0, 0, -.9 - 0, 0, () => 0); b.at(1.3, 0, -1.9, HP, () => mdoor(b, .8, 1.7, 'k')); b.at(0, 0, -.9, 0, () => wins(b, 2.2, 3, 1.3, { w: .4, h: .5, lit: 2, warm: 1 })); }
    else { b.box(1.5, 4.2, 1.5, 0, 2.1, 0, TANW); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.14, 4.2, .14, sx * .72, 2.1, sz * .72, TAND); for (let i = 1; i < 4; i++) b.box(1.56, .08, 1.56, 0, i * 1.05, 0, TAND); b.at(0, 0, .75, 0, () => { mdoor(b, .7, 1.7); }); b.at(-.75, 0, 0, -HP, () => ladder(b, 4.3)); b.box(2.9, .1, 2.9, 0, 4.25, 0, 'm'); rail(b, [[1.4, 4.3, 1.4], [-1.4, 4.3, 1.4], [-1.4, 4.3, -1.4], [1.4, 4.3, -1.4], [1.4, 4.3, 1.4]], .7); b.loft([oct(.95, 4.3), oct(1.25, 5.35)], 0, 0, 0, GL, { axis: 'y' }); for (let k = 0; k < 8; k++) { const a = k * TAU / 8 + PI / 8; rod(b, [Math.cos(a) * .97, 4.3, Math.sin(a) * .97], [Math.cos(a) * 1.28, 5.37, Math.sin(a) * 1.28], .035, 'd', 4); } b.cyl(1.5, .14, 0, 5.43, 0, 'd', { seg: 8 }); b.cyl(1.2, .06, 0, 5.52, 0, 't', { seg: 8 }); block(b, 2.4, 2.1, 2.2, 0, 0, -1.9, TANW, { par: .2 }); b.at(0, 0, -.8, 0, () => 0); b.at(1.2, 0, -1.9, HP, () => mdoor(b, .8, 1.7)); b.at(0, 2.15, -2.2, 0, () => ac(b)); }
  });
  const ry = G + (mer ? 5.69 : 5.55); b.part('radar', [tx, ry, tz]); b.at(tx, ry, tz, 0, () => { b.cyl(.12, .7, 0, .35, 0, 'm', { seg: 6 }); b.box(.5, .2, .4, 0, .72, 0, 'm'); const st = []; for (let i = 0; i <= 6; i++) { const u = i / 6 * 2 - 1, z = -.35 * u * u; st.push({ at: u * 1.25, pts: [[z - .03, 0], [z + .03, 0], [z + .26, .85], [z + .2, .85]] }); } b.loft(st, 0, .85, .1, mer ? 'p' : 0xc65a2a, { axis: 'x', crease: 1.2 }); rod(b, [0, .9, .1], [0, 1.2, .95], .03, 'm', 3); b.box(.16, .16, .16, 0, 1.22, .98, 'm'); b.box(1.6, .06, .08, 0, 1.78, .12, 'm'); }); b.part('body');
  whip(b, tx + .8, ry - .05, tz - .6, 1.6); b.box(.14, .14, .14, tx - .8, ry + .05, tz + .6, lamp(0x40ff70));
  /* refuelling and rearming */
  P(b, 6.6, 1.2, 0, () => bowser(b, eq)); P(b, 5.6, -.9, .3, () => trolley(b)); P(b, 7.2, -.9, 0, () => { drum(b, 0, 0, RED); drum(b, 0, .65, RED); }); P(b, 5.3, 3.0, .2, () => { rb(b, .8, .6, 1.2, 0, .5, 0, YEL, .08); for (const s of [-1, 1]) for (const z of [-.4, .4]) b.cyl(.14, .1, s * .42, .14, z, 'k', { rz: HP, seg: 8 }); });
  b.part('sock', [7.4, G + 3.3, 7.3]); b.lathe([[.24, 0], [.2, .4], [.16, .8], [.12, 1.2]], 7.4, G + 3.3, 7.35, 0xff7a20, { seg: 8 }); for (const k of [.3, .9]) b.cyl(.2 - k * .08, .22, 7.4, G + 3.3, 7.35 + k, 'w', { rx: HP, seg: 8 }); b.part('body'); b.cyl(.04, 3.3, 7.4, G + 1.65, 7.3, 'm', { seg: 4 }); b.torus(.24, .02, 7.4, G + 3.3, 7.34, 'm', { seg: 8 });
  b.meta.h = 7; b.meta.flat = true;
}
const TECH = {
  coalition(b) {
    /* hardened operations block under a large radome */
    block(b, 5.4, 2.6, 4.2, -.7, G, -1.0, TANW, { par: .35 }); b.box(5.46, .4, 4.26, -.7, G + .2, -1.0, TAND); for (let i = 0; i < 6; i++) b.box(.3, 2.5, .22, -3.2 + i * 1.0, G + 1.3, 1.16, TAND);
    block(b, 1.6, 2.0, 1.0, .8, G, 1.6, TAND, { par: .15 }); P(b, .8, 2.1, 0, () => { mdoor(b, .9, 1.7, 'm'); b.torus(.16, .03, 0, 1.0, .1, 's', { seg: 8 }); b.box(.3, .1, .1, 0, 1.9, .1, lamp(0xff5030)); }); b.box(1.3, .04, .7, .8, G + 2.02, 1.6, 't');
    const R = G + 2.6; for (const s of [-1, 1]) { b.box(5.5, .3, .06, -.7, R + .17, -1.0 + s * 2.12, 't'); b.box(.06, .3, 4.3, -.7 + s * 2.72, R + .17, -1.0, 't'); } b.at(-1.75, R, -1.25, 0, () => radome(b, 1.65, .5)); b.at(1.1, R, .3, 0, () => radome(b, .62, .3));
    b.part('radar', [1.2, R + .05, -2.2]); b.at(1.2, R + .05, -2.2, 0, () => { b.cyl(.2, .5, 0, .25, 0, 'm', { seg: 8 }); b.at(0, .4, 0, 0, () => panel(b, 1.7, 1.1, .3)); }); b.part('body');
    b.at(1.25, R + .05, -.9, 0, () => ac(b, .9)); b.box(1.5, .06, .9, .9, R + .08, -3.0 + 2.35, 't'); b.tube([[1.2, R + .1, -1.9], [.6, R + .1, -1.5], [.2, R + .1, -.6], [.7, R + .1, .2]], .04, 'k', { seg: 4 });
    /* dish farm, mast, power */
    P(b, 3.05, 1.9, .5, () => dish(b, .95, .85)); P(b, 3.1, -.2, 2.2, () => dish(b, .6, 1.0)); P(b, 3.1, -2.4, 0, () => genset(b)); b.tube([[2.6, G + .06, -2.2], [2.2, G + .06, -1.6], [2.04, G + .3, -1.5]], .04, 'k', { seg: 4 });
    P(b, -2.9, 2.9, 0, () => comms(b, 6.2, .8, { guy: .85, ga: 1.2 })); P(b, -.9, 3.6, 0, () => jersey(b, 3.0)); P(b, -3.72, -.9, HP, () => twall(b, 5, 2.0)); P(b, 3.5, 3.5, -2.4, () => light(b, 3.4));
    b.meta.h = 6;
  },
};
/* ---------- coalition firebases: one low bastion pit, four fits ---------- */
const ORG = 0xe8742a, GRAV = 0x938a74, PADC = 0xa59876, OD = 0x59663e, PRIM = 0x8a4630, EARTH = 0x7c6848, EARTH2 = 0x6c5a40, HT = 0x4c545a, COILC = 0x70757a, TRED = 0x9c3b2c, TYEL = 0xcaa648, TGRN = 0x6b806b;
const CAMO = [0xffffff, 0, 1, 0, 0, 1], CY = [0x30c4ff, 0, 0, 0, .4, .3];
surf([TRED, TYEL, TGRN], 'fabric'); surf([GRAV, PADC, EARTH, EARTH2], 'tarmac'); surf([PRIM, HT], 'steel');
/* build fn with chamfers dropped from boxes thinner than min: for big sites where small edges never read */
function lean(b, min, fn) { const f = b.box; b.box = function (w, h, d, x, y, z, col, o) { return f.call(this, w, h, d, x, y, z, col, Math.min(Math.abs(w), Math.abs(h), Math.abs(d)) < min ? { bevel: 0, ...o } : o); }; try { fn(); } finally { delete b.box; } }
function fbPit(b, o = {}) {
  /* HESCO on three sides, sandbag cheeks either side of the rear entry, gravel floor */
  for (const s of [-1, 1]) P(b, s * 1.62, 0, HP, () => hesco(b, 3.8, .9, .56)); P(b, 0, 1.62, 0, () => hesco(b, 2.66, .9, .56));
  b.box(2.72, .05, 3.5, 0, G + .025, -.2, GRAV, { rough: 1 });
  b.at(.35, G + .9, 1.62, 0, () => bagWall(b, 1.8, 1)); for (const s of [-1, 1]) b.at(s * 1.62, G + .9, .9, HP, () => bagWall(b, 1.2, 1));
  if (o.left !== 0) P(b, -.98, -1.72, 0, () => bagWall(b, 1.2, 4)); if (o.right !== 0) P(b, .98, -1.72, 0, () => bagWall(b, 1.2, 4));
  /* marker panel in the owner's colour hung on the front wall */
  b.box(.8, .55, .03, -.9, G + .6, 1.925, 't', { rough: .9 }); b.box(.8, .03, .3, -.9, G + .915, 1.78, 't', { rough: .9 });
}
const crewman = b => crewGunner(b, b.fac === 'uk' ? 'b_rifle' : 'c_ranger', 0, 0, 0, [1.1, .33]);
function gensetS(b, col = TAND) {
  b.box(1.1, .1, .66, 0, .05, 0, 'm'); rb(b, 1.05, .7, .6, 0, .45, 0, col, .06, { metal: .3 }); for (let i = 0; i < 4; i++) b.box(.44, .03, .02, -.22, .28 + i * .1, .305, 'k'); b.box(.3, .26, .02, .3, .48, .305, 'm'); b.box(.06, .06, .02, .3, .5, .32, lamp(0x60ff90));
  b.cyl(.04, .36, .36, .98, -.12, 'm', { seg: 5 }); b.box(.5, .04, .3, -.2, .82, 0, 'd');
}
const TURRET = {
  coalition(b) {
    /* firebase: .50 cal on a pedestal behind a gun shield, camo net over the rear half */
    fbPit(b);
    const hf = (u, v) => 2.04 - .1 * v - .17 * (1 - u * u) * (1 - v * v) + .03 * Math.sin(u * 7 + v * 5);
    b.at(0, G, -.93, 0, () => { sheet(b, 3.5, 1.8, hf, CAMO, { surf: 'fabric', jag: .03, nz: 5 }); for (let i = 0; i < 16; i++) { const u = -.88 + (i * 37 % 19) / 10, v = -.8 + (i * 53 % 17) / 10; b.box(.2 + (i % 3) * .07, .02, .14 + (i % 2) * .08, u * 1.75, hf(u, v) + .014, v * .9, [OLV, 0x7a7252, 0x6e6a4a, 0x8a7f5e][i % 4], { ry: i * 1.3, rough: 1, bevel: 0 }); } });
    for (const s of [-1, 1]) { b.cyl(.03, 1.24, s * 1.62, G + 1.52, -1.76, GALV, { seg: 4 }); b.cyl(.03, 1.04, s * 1.62, G + 1.42, -.1, GALV, { seg: 4 }); rod(b, [s * 1.62, G + 2.1, -1.76], [s * 1.62, G + 1.9, -.1], .02, GALV, 3); rod(b, [-1.62, G + 2.0 + s * .1, -.93 - s * .83], [1.62, G + 2.0 + s * .1, -.93 - s * .83], .02, GALV, 3); rod(b, [s * 1.62, G + 1.9, -.1], [s * 1.9, G + .95, .45], .008, 'k', 3); }
    const gz = .3, F0 = G + .05;
    b.box(1.25, .08, 1.25, 0, F0 + .04, gz, WOOD); b.cyl(.2, .05, 0, F0 + .1, gz, 'm', { seg: 8 }); b.cyl(.06, .85, 0, F0 + .5, gz, 'm', { seg: 6 }); for (let k = 0; k < 3; k++) rod(b, [0, F0 + .6, gz], [Math.sin(k * TAU / 3) * .5, F0 + .09, gz + Math.cos(k * TAU / 3) * .5], .03, 'm', 4);
    b.at(-1.0, F0, .95, .2, () => { for (let i = 0; i < 3; i++) b.box(.3, .2, .16, (i % 2) * .34, .1 + (i > 1 ? .2 : 0), 0, OD, { bevel: 0 }); }); b.at(1.02, F0, -.9, 0, () => { b.box(.3, .44, .16, 0, .22, 0, 0x4a5a3a); b.box(.3, .44, .16, .02, .22, .2, 0x3a5a7a); }); whip(b, 1.3, G + .86, -1.72, 1.5);
    b.part('turret', [0, F0 + .95, gz]); b.at(0, F0, gz, 0, () => {
      b.cyl(.08, .12, 0, .98, 0, 'd', { seg: 6 }); b.box(.2, .07, .32, 0, 1.03, .05, 'm'); for (const s of [-1, 1]) b.box(.03, .16, .2, s * .1, 1.1, .05, 'm');
      for (const s of [-1, 1]) { b.box(.4, .52, .04, s * .3, 1.3, .36, 'p'); b.box(.04, .52, .44, s * .6, 1.3, .2, 'p', { ry: -s * .5 }); b.box(.22, .12, .05, s * .3, 1.42, .362, GL); } b.box(.2, .2, .04, 0, 1.46, .36, 'p');
      b.at(0, 0, -.72, 0, () => crewman(b));
    });
    b.part('barrel', [0, F0 + 1.12, gz], 'turret'); b.at(0, F0, gz, 0, () => {
      b.box(.11, .14, .52, 0, 1.12, -.05, 'm'); b.lathe([[.036, 0], [.036, .3], [.022, .32], [.02, .95], [.03, .96], [.03, 1.03], [.012, 1.03]], 0, 1.12, .2, 'k', { seg: 6, metal: .7, rough: .45 });
      for (const s of [-1, 1]) rod(b, [s * .04, 1.12, -.31], [s * .04, 1.12, -.44], .012, 'k', 3); b.box(.12, .03, .03, 0, 1.12, -.44, 'k'); b.box(.14, .18, .28, -.15, 1.08, .02, OD); b.box(.06, .03, .1, -.07, 1.17, .02, 0xb89a4a);
    });
    b.meta.muzzle = [0, F0 + 1.12, gz + 1.23]; b.meta.recoil = .04; b.meta.h = 2.4;
  },
};
function fbCram(b) {
  /* land-based Phalanx on a skid platform, generator at the entry */
  fbPit(b, { left: 0 });
  b.box(2.2, .2, 2.4, 0, G + .1, 0, CONC, { rough: .95 }); b.box(1.9, .28, 2.0, 0, .44, 0, 'm'); b.box(1.8, .06, 1.9, 0, .61, 0, TAND, { metal: .3 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.14, .12, .14, sx * .98, .5, sz * .9, YEL);
  P(b, -.82, -1.62, 0, () => gensetS(b)); b.tube([[-.5, G + .2, -1.32], [-.35, G + .08, -1.2], [-.5, G + .08, -1.05], [-.7, G + .3, -.98]], .035, 'k', { seg: 4 }); b.at(1.0, G + .05, -1.05, .3, () => { b.box(.5, .2, .3, 0, .1, 0, OD); b.box(.5, .2, .3, .03, .3, 0, OD, { ry: .15 }); });
  b.part('turret', [0, .7, 0]); b.lathe([[.001, 0], [.78, 0], [.78, .12], [.62, .2], [.62, .4], [.001, .4]], 0, .66, 0, 'p', { axis: 'y', seg: 16 });
  for (const s of [-1, 1]) { b.ext([[-.55, 1.0], [.5, 1.0], [.34, 2.05], [.12, 2.2], [-.2, 2.05]], .12, s * .6, 0, 0, 'p', { bevel: .02 }); rb(b, .28, .8, .72, s * .82, 1.52, -.05, 'p', .05); for (let i = 0; i < 3; i++) b.box(.04, .06, .1, s * .97, 1.25 + i * .25, .2, 'm'); b.box(.3, .04, .5, s * .82, 1.94, -.05, 'd'); }
  b.box(1.1, .2, 1.0, 0, 1.1, -.05, 'p'); b.box(.9, .5, .3, 0, 1.4, -.5, 'p');
  b.part('barrel', [0, 1.9, 0], 'turret');
  b.lathe([[.001, 0], [.36, 0], [.43, .08], [.43, 1.2], [.4, 1.42], [.3, 1.62], [.15, 1.74], [.001, 1.78]], 0, 2.12, -.18, 'w', { axis: 'y', seg: 16, rough: .35 }); b.cyl(.44, .06, 0, 2.5, -.18, 0xb8bcc0, { seg: 16 }); b.cyl(.445, .2, 0, 3.2, -.18, 't', { seg: 16, rough: .5 });
  rb(b, .56, .46, .9, 0, 1.78, .12, 'p', .08); b.cyl(.34, .5, 0, 1.5, -.25, 'm', { rz: HP, seg: 12 }); b.tube([[.2, 1.4, .0], [.3, 1.5, .3], [.2, 1.7, .45]], .07, 'd', { seg: 5 });
  b.cyl(.16, .5, 0, 1.75, .75, 'm', { rx: HP, seg: 10 }); for (let k = 0; k < 6; k++) b.cyl(.032, 1.2, Math.sin(k * TAU / 6) * .085, 1.75 + Math.cos(k * TAU / 6) * .085, 1.5, 'm', { rx: HP, seg: 5 }); for (const z of [1.3, 1.9, 2.06]) b.cyl(.13, .07, 0, 1.75, z, 'm', { rx: HP, seg: 10 });
  for (const s of [-1, 1]) { rod(b, [s * .26, 1.95, .5], [s * .34, 2.6, -.05], .03, 'p', 4); rod(b, [s * .26, 1.95, -.3], [s * .34, 2.6, -.2], .03, 'p', 4); }
  rb(b, .3, .34, .44, .58, 2.95, -.05, 'w', .06); b.cyl(.09, .04, .58, 2.95, .18, GL, { rx: HP, seg: 8 }); b.box(.2, .1, .2, .46, 2.9, -.1, 'm'); b.box(.5, .08, .3, 0, 3.92, -.18, 't', { rough: .5 }); b.cyl(.3, .03, 0, 3.9, -.18, 't', { seg: 12 });
  b.meta.muzzle = [0, 1.75, 2.1]; b.meta.recoil = .04; b.meta.h = 3.6;
}
function fbTow(b) {
  /* armoured twin-tube missile turret: sight box between two launch tubes on a raised head */
  fbPit(b);
  b.box(1.8, .16, 1.8, 0, G + .08, 0, CONC, { rough: .95 }); b.lathe([[.001, 0], [.82, 0], [.74, .5], [.56, .68], [.001, .68]], 0, G + .16, 0, 'p', { axis: 'y', seg: 8, crease: .5 }); b.box(.5, .4, .06, 0, G + .42, -.76, 'd', { rx: -.16 });
  b.at(-1.0, G + .05, -.3, 0, () => { for (const z of [-.4, .4]) b.box(.8, .08, .1, 0, .04, z, WOOD); for (let i = 0; i < 5; i++) { const x = i < 3 ? (i - 1) * .23 : (i - 3.5) * .23, y = i < 3 ? .19 : .39; b.cyl(.105, 1.3, x, y, 0, OLV, { rx: HP, seg: 8 }); b.cyl(.11, .08, x, y, .3, YEL, { rx: HP, seg: 8 }); b.cyl(.085, .02, x, y, .655, 'k', { rx: HP, seg: 8 }); } });
  b.at(1.03, G + .05, -.45, .06, () => { b.box(.42, .3, 1.45, 0, .15, 0, OD); b.box(.42, .3, 1.45, .02, .45, .05, OD, { ry: .08 }); b.box(.2, .1, .02, 0, .2, .735, YEL); });
  b.part('turret', [0, .96, 0]); b.cyl(.5, .08, 0, .98, 0, 'd', { seg: 12 }); rb(b, .95, .42, 1.15, 0, 1.23, -.05, 'p', .08); b.cyl(.2, .04, -.2, 1.46, -.3, 'd', { seg: 8 });
  for (const s of [-1, 1]) bar(b, [s * .24, 1.4, -.25], [s * .24, 2.0, .1], .07, .22, 'p'); b.box(.5, .1, .3, 0, 1.47, .28, 'd'); whip(b, .35, 1.44, -.5, 1.4);
  b.part('barrel', [0, 2.0, .1], 'turret'); b.cyl(.06, 1.1, 0, 2.0, .1, 'm', { rz: HP, seg: 6 });
  b.box(.4, .42, .8, 0, 2.02, .2, 'p'); b.box(.24, .2, .03, 0, 2.08, .61, GL); b.cyl(.06, .03, 0, 1.9, .61, GL, { rx: HP, seg: 8 }); b.box(.44, .05, .3, 0, 2.25, .5, 'd');
  for (const s of [-1, 1]) { rb(b, .34, .36, 1.5, s * .43, 2.0, .15, 'p', .06); for (const z of [-.3, .5]) b.box(.37, .39, .06, s * .43, 2.0, z, 'd'); for (const z of [.905, -.605]) b.cyl(.115, .03, s * .43, 2.0, z, 'k', { rx: HP, seg: 10 }); b.box(.3, .03, .5, s * .43, 2.19, .1, 't'); }
  b.meta.muzzle = [.43, 2.0, .95]; b.meta.muzzle2 = [-.43, 2.0, .95]; b.meta.recoil = 0; b.meta.h = 2.8;
}
function fbRadar(b) {
  /* counter-battery radar: tilted phased-array face on a turning pedestal */
  fbPit(b, { right: 0 });
  b.box(1.9, .12, 1.7, 0, G + .06, .1, CONC, { rough: .95 }); rb(b, 1.5, .55, 1.3, 0, G + .5, .1, 'p', .06); b.box(.6, .3, .02, 0, G + .5, .76, 'k'); for (let i = 0; i < 3; i++) b.box(.64, .03, .03, 0, G + .4 + i * .1, .765, 'm');
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) { b.box(.4, .08, .1, sx * .9, G + .3, .1 + sz * .5, 'm'); b.cyl(.04, .3, sx * 1.08, G + .2, .1 + sz * .5, 's', { seg: 5 }); b.box(.2, .04, .2, sx * 1.08, G + .14, .1 + sz * .5, 'm'); }
  b.cyl(.24, .26, 0, G + .9, .1, 'm', { seg: 10 });
  P(b, -.82, -1.62, 0, () => gensetS(b));
  b.at(.98, G + .05, -1.42, .2, () => { for (const s of [-1, 1]) b.cyl(.42, .05, s * .2, .42, 0, WOOD, { rz: HP, seg: 12 }); b.cyl(.27, .36, 0, .42, 0, 'k', { rz: HP, seg: 10 }); });
  b.at(1.0, G + .05, -.55, 0, () => { b.cyl(.34, .05, 0, .03, 0, WOOD, { seg: 12 }); b.cyl(.22, .3, 0, .2, 0, 'k', { seg: 10 }); b.cyl(.34, .05, 0, .37, 0, WOOD, { seg: 12 }); });
  b.tube([[.75, G + .3, -1.3], [.4, G + .1, -1.0], [.1, G + .14, -.75], [0, G + .3, -.56]], .035, 'k', { seg: 4 }); b.tube([[-.5, G + .2, -1.32], [-.4, G + .1, -1.0], [-.3, G + .25, -.56]], .035, 'k', { seg: 4 }); whip(b, -1.62, G + .9, -1.6, 1.8);
  const py = G + 1.03;
  b.part('radar', [0, py, .1]); b.at(0, py, .1, 0, () => {
    b.cyl(.34, .1, 0, .05, 0, 'd', { seg: 12 }); b.box(.5, .34, .36, 0, .27, -.05, 'm'); for (const s of [-1, 1]) bar(b, [s * .3, .3, -.1], [s * .62, .85, -.32], .08, .12, 'm');
    b.at(0, .42, 0, [-.38, 0, 0], () => {
      rb(b, 2.0, 1.4, .18, 0, .72, .06, 'p', .05); b.box(1.84, 1.24, .03, 0, .72, .155, 0xcbc7b4, { rough: .5 });
      for (let i = 1; i < 4; i++) { b.box(1.84, .02, .035, 0, .1 + i * .31, .157, 'd'); b.box(.02, 1.24, .035, -.92 + i * .46, .72, .157, 'd'); }
      for (const x of [-.6, 0, .6]) b.box(.08, 1.3, .1, x, .72, -.07, 'd'); b.box(.9, .5, .22, 0, .6, -.2, 'm'); for (const s of [-1, 1]) b.cyl(.13, .03, s * .22, .6, -.32, 'k', { rx: HP, seg: 8 });
      b.box(1.3, .07, .07, 0, 1.5, .06, 'm'); for (const s of [-1, 1]) b.box(.03, .1, .03, s * .5, 1.45, .06, 'm'); b.box(2.02, .1, .2, 0, .1, .06, 't');
    });
  }); b.part('body');
  b.meta.h = 3.2;
}
const AA = {
  coalition(b, S) {
    /* trailer launching station: four canisters on an elevating frame */
    b.box(1.5, .22, 3.7, 0, .72, 0, 'p'); b.box(1.9, .06, 2.2, 0, .86, -.5, 'p'); for (const s of [-1, 1]) { for (const z of [-1.2, -.3]) tyre(b, s * .82, .42, z, .42, .3); b.box(.4, .05, 1.9, s * .82, .92, -.75, 'd'); for (const z of [-1.75, 1.1]) { bar(b, [s * .7, .7, z], [s * 1.6, .5, z + (z > 0 ? .5 : -.1)], .1, .1, 'p'); b.cyl(.05, .46, s * 1.6, .3, z + (z > 0 ? .5 : -.1), 's', { seg: 5 }); b.box(.3, .05, .3, s * 1.6, .12, z + (z > 0 ? .5 : -.1), 'm'); } }
    rb(b, 1.3, .8, .9, 0, 1.25, 1.3, 'p', .06); for (let i = 0; i < 4; i++) b.box(1.0, .04, .02, 0, 1.0 + i * .13, 1.76, 'k'); b.cyl(.05, .5, .45, 1.9, 1.1, 'm', { seg: 5 }); b.box(.3, .3, .04, -.3, 1.3, 1.76, 'm'); b.cyl(.3, .5, 0, 1.05, .55, 'd', { rz: HP, seg: 10 }); b.box(1.0, .03, .34, 0, 1.66, 1.3, 't');
    b.cyl(.025, 2.6, -.6, 2.9, 1.6, 'm', { seg: 4 }); b.box(.5, .03, .03, -.6, 4.1, 1.6, 'm'); b.box(.3, .03, .03, -.6, 3.8, 1.6, 'm');
    b.part('turret', [0, .8, -S * .1]); b.lathe([[.001, 0], [.7, 0], [.7, .14], [.5, .2], [.001, .2]], 0, .88, -.4, 'd', { axis: 'y', seg: 14 }); b.box(1.5, .2, 1.5, 0, 1.12, -.5, 'p'); for (const s of [-1, 1]) b.ext([[-1.2, 1.2], [.2, 1.2], [-.4, 1.72], [-.9, 1.72]], .12, s * .82, 0, 0, 'p', { bevel: .02 });
    b.part('barrel', [0, 1.6, -S * .18], 'turret'); b.box(1.5, .12, 3.3, 0, 1.36, -.08, 'd'); for (const s of [-1, 1]) b.box(.1, .2, 3.3, s * .7, 1.3, -.08, 'p');
    for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { const x = -.47 + j * .94, y = 1.8 + i * .74; rb(b, .86, .66, 3.3, x, y, -.08, 'p', .05); for (let k = 0; k < 7; k++) b.box(.9, .7, .05, x, y, -1.6 + k * .5, 'p'); b.box(.7, .5, .04, x, y, 1.585, 'd'); b.box(.52, .34, .03, x, y, 1.6, 't', { rough: .6 }); b.box(.7, .5, .03, x, y, -1.74, 'd'); }
    b.box(1.86, .03, .7, 0, 2.905, -.3, 't'); b.box(1.86, .03, .7, 0, 2.905, .9, 't'); rod(b, [0, 1.3, .5], [0, 1.05, -.1], .07, 's', 6);
    b.meta.muzzle = [.47, 2.2, 1.7]; b.meta.muzzle2 = [-.47, 2.2, 1.7]; b.meta.elev = .62; b.meta.recoil = 0; b.meta.h = 4;
  },
};

const STAR = [[0, .9], [.26, .3], [.9, .3], [.4, -.1], [.6, -.8], [0, -.4], [-.6, -.8], [-.4, -.1], [-.9, .3], [-.26, .3]];
const star = (b, r, x, y, z, up) => b.extUp(STAR.map(q => [q[0] * r, q[1] * (up ? r : -r)]), .08, x, y, z, 't', up ? { rx: -HP, bevel: .02 } : { bevel: .02 });
function cfence(b, len, h = 1.5) {
  const n = Math.max(1, Math.round(len / 1.3)), u = len / n; for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * u; b.box(u - .06, h, .1, x, h / 2 + .1, 0, MCON, { rough: .95 }); for (const k of [-1, 1]) b.box(u * .34, h * .34, .14, x + k * u * .22, h * .62, 0, MCON2); }
  for (let i = 0; i <= n; i++) b.box(.16, h + .2, .18, (i - n / 2) * u, h / 2 + .1, 0, MCON2);
}
function ctower(b, r, h) {
  const p = [], R = t => r * .58 * Math.sqrt(1 + ((t - .72) / .513) ** 2); for (let i = 0; i <= 10; i++) p.push([R(i / 10), .4 + (h - .4) * i / 10]); const rt = p[10][0] - .1; p.push([rt, h], [rt, h * .8]);
  b.lathe(p, 0, 0, 0, MCON, { axis: 'y', seg: 20, rough: .95, crease: 1 }); b.cyl(rt, .02, 0, h * .82, 0, 'k', { seg: 20 }); b.cyl(r * 1.05, .1, 0, .05, 0, CONC2, { seg: 20 }); b.cyl(r * .9, .04, 0, .12, 0, 0x2a3438, { seg: 20 });
  for (let k = 0; k < 14; k++) for (const s of [-1, 1]) { const a = k * TAU / 14, c = a + s * TAU / 28; rod(b, [Math.cos(a) * r, .05, Math.sin(a) * r], [Math.cos(c) * r * .99, .42, Math.sin(c) * r * .99], .04, MCON2, 3); }
  b.lathe([[R(.42) + .015, .4 + (h - .4) * .42], [R(.5) + .015, .4 + (h - .4) * .5], [R(.58) + .015, .4 + (h - .4) * .58]], 0, 0, 0, 't', { axis: 'y', seg: 20, crease: 1 });
}
function chimney(b, r, h, col = MCON) {
  b.lathe([[r, 0], [r * .96, h * .1], [r * .66, h], [r * .66 - .07, h], [r * .66 - .07, h - .4]], 0, 0, 0, col, { axis: 'y', seg: 12, rough: .92, crease: 1 }); b.cyl(r * .66 - .07, .02, 0, h - .3, 0, 'k', { seg: 12 });
  for (let i = 0; i < 4; i++) { const t = .96 - i * .07; b.cyl(r * (1 - .34 * t) + .012, h * .07, 0, h * t - h * .035, 0, i % 2 ? WHT : RED, { seg: 12, rt: .985 }); }
  b.at(0, 0, 0, 0, () => { for (let y = .3; y < h - .2; y += .32) b.box(.3, .03, .03, 0, y, r * (1 - .34 * y / h) + .06, 'm'); }); b.torus(r * .75 + .12, .02, 0, h * .7, 0, 'm', { rx: HP, seg: 12 }); b.cyl(.012, .8, r * .6, h + .3, 0, 'm', { seg: 3 });
}
function xfmr(b) {
  b.box(1.7, .16, 1.4, 0, .08, 0, CONC2); b.box(1.1, 1.1, .8, 0, .72, 0, 0x6c7478, { metal: .5, rough: .5 }); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) b.box(.04, .8, .22, -.45 + i * .18, .7, s * .52, 0x5c6468, { metal: .5 }); b.cyl(.16, .9, 0, 1.5, -.2, 0x6c7478, { rz: HP, seg: 8 });
  for (let i = -1; i <= 1; i++) b.lathe([[.05, 0], [.1, .06], [.05, .12], [.1, .18], [.05, .24], [.1, .3], [.05, .36], [.09, .42], [.03, .5]], i * .34, 1.27, .2, 0x7a4630, { axis: 'y', seg: 8, rough: .4 });
}
HQ.meridian = b => {
  /* battered plinth, colonnaded main block, wings, stepped tower */
  const fr = (w, d, a) => ({ at: a, pts: K.rr(w, d, .05, 0, 0, 1) }); b.loft([fr(11.4, 7.2, 0), fr(11.1, 6.9, 1.0)], 0, G, -1.2, MCON, { axis: 'y', rough: .95 });
  block(b, 7.2, 3.4, 4.4, 0, G + 1.0, -1.6, MCON, { par: .3, roof: 0x5c6058, rough: .92 }); b.box(7.5, .24, 4.7, 0, G + 4.22, -1.6, MCON2);
  for (let i = 0; i < 9; i++) { const x = -3.4 + i * .85; b.box(.32, 3.1, .34, x, G + 2.6, .68, MCON2); if (i < 8 && i !== 3 && i !== 4) { b.box(.4, 2.3, .05, x + .425, G + 2.75, .615, 'd'); b.box(.3, 2.2, .05, x + .425, G + 2.75, .63, (i * 3) % 4 ? WARM : GL); b.box(.34, .05, .07, x + .425, G + 2.75, .64, 'd'); } }
  b.box(1.4, 2.5, .1, 0, G + 2.25, .62, 'k'); b.box(1.7, .3, .4, 0, G + 3.6, .7, MCON2); for (const s of [-1, 1]) { b.box(.6, 2.2, .05, s * .32, G + 2.1, .66, 0x3a3026); b.box(.05, .3, .06, s * .1, G + 2.1, .7, 's'); } b.box(7.24, .5, .06, 0, G + 4.0, .63, 't');
  for (const s of [-1, 1]) { block(b, 2.0, 2.9, 5.0, s * 4.6, G, -1.5, MCON, { par: .25, roof: 0x5c6058, rough: .92 }); b.box(2.2, .2, 5.2, s * 4.6, G + 2.72, -1.5, MCON2); P(b, s * 4.6, 1.0, 0, () => { wins(b, 1.5, 2, 1.1, { w: .4, h: .7, lit: 2, warm: 1 }); wins(b, 1.5, 2, 2.1, { w: .4, h: .5 }); }); P(b, s * 5.6, -1.5, s * HP, () => wins(b, 4.4, 5, 1.6, { w: .4, h: .8, lit: 2, warm: 1 })); b.box(1.5, .06, 1.8, s * 4.6, G + 2.97, -.2, 't'); b.at(s * 4.6, G + 2.95, -2.6, s * .6, () => dish(b, .7, .9, 0xb9bdb6)); b.at(s * 4.6, G + 2.95, .55, 0, () => { b.cyl(.06, .5, 0, .25, 0, 'm', { seg: 5 }); b.cyl(.22, .3, 0, .6, .05, 'd', { rx: HP - .3, seg: 10 }); b.cyl(.19, .02, 0, .65, .2, lamp(0xfff0c8), { rx: HP - .3, seg: 10 }); }); }
  const R = G + 4.4; block(b, 3.2, 3.0, 2.8, 0, R, -2.2, MCON, { par: .25, roof: 0x5c6058, rough: .92 }); b.box(3.5, .22, 3.1, 0, R + 2.85, -2.2, MCON2); for (let i = -2; i <= 2; i++) { if (i) { b.box(.26, 1.9, .05, i * .6, R + 1.4, -.78, i % 2 ? WARM : GL); b.box(.14, 2.3, .12, i * .6 + .3 * Math.sign(i), R + 1.4, -.76, MCON2); } } for (const s of [-1, 1]) for (let i = -1; i <= 1; i++) b.box(.05, 1.9, .26, s * 1.61, R + 1.4, -2.2 + i * .8, GL);
  star(b, .62, 0, R + 1.6, -.74, 1); star(b, .7, 0, R + .06, -.1, 0); block(b, 2.0, .9, 1.8, 0, R + 3.0, -2.2, MCON2, { par: .15, roof: 0x5c6058 }); b.box(2.04, .22, 1.84, 0, R + 3.5, -2.2, 't');
  b.lathe([[.24, 0], [.16, 1.0], [.07, 2.2], [.03, 3.3]], 0, R + 3.9, -2.2, 'm', { axis: 'y', seg: 8 }); b.sph(.12, 0, R + 7.25, -2.2, lamp(0xff2a1a), { seg: 8 }); for (const s of [-1, 1]) { whip(b, s * 1.3, R + 3.25, -3.3, 2.2); b.box(.3, .3, .4, s * 1.3, R + 3.4, -1.1, 'd'); b.box(.26, .26, .05, s * 1.3, R + 3.4, -.9, 'k'); }
  /* stair, forecourt, tank obstacles */
  for (let i = 0; i < 5; i++) b.box(3.2, .2, 1.5 - i * .28, 0, G + .1 + i * .2, 2.15 + .75 - (1.5 - i * .28) / 2 - .0, MCON2); for (const s of [-1, 1]) { b.box(.5, 1.15, 1.7, s * 1.85, G + .58, 2.05, MCON); b.cyl(.05, 1.3, s * 1.85, G + 1.8, 2.6, 'm', { seg: 5 }); b.sph(.14, s * 1.85, G + 2.5, 2.6, lamp(0xffe2a0), { seg: 8 }); }
  b.box(10.6, .04, 2.6, 0, G + .02, 4.3, 0x6a6c68, { rough: .9 }); for (let i = 0; i < 7; i++) b.box(.04, .012, 2.6, -4.5 + i * 1.5, G + .05, 4.3, CONC2); b.box(3.2, .02, 2.2, 0, G + .05, 4.2, 't', { rough: .9 });
  for (const s of [-1, 1]) { P(b, s * 4.3, 4.2, 0, () => flag(b, 5.6)); for (let i = 0; i < 4; i++) b.cyl(.42, .75, s * (2.3 + i * 1.0), G + .37, 5.45, CONC, { seg: 4, rt: .3, ry: PI / 4, rough: .95 }); }
  b.meta.h = 9;
};
POWER.meridian = b => {
  /* natural-draught cooling towers, turbine hall, banded stack */
  const tw = [[1.55, -2.05], [-1.95, -2.05]]; tw.forEach(q => P(b, q[0], q[1], 0, () => ctower(b, 1.65, 4.7)));
  P(b, -1.2, 1.75, 0, () => {
    block(b, 4.8, 2.6, 2.4, 0, 0, 0, MCON, { par: .25, roof: 0x5c6058, rough: .92 }); b.box(4.86, .4, 2.46, 0, .2, 0, MCON2); for (let i = 0; i < 6; i++) { const x = -2.0 + i * .8; b.box(.5, 1.5, .05, x, 1.5, 1.21, 'd'); b.box(.42, 1.42, .05, x, 1.5, 1.225, i % 3 ? LIT : GL); b.box(.03, 1.42, .06, x, 1.5, 1.235, 'd'); for (const y of [1.1, 1.5, 1.9]) b.box(.42, .03, .06, x, y, 1.235, 'd'); b.box(.16, 2.6, .12, x + .4, 1.3, 1.24, MCON2); }
    b.box(4.84, .4, .06, 0, 2.5, 1.22, 't'); b.box(3.4, .5, 1.0, -.3, 3.1, -.2, MCON2); b.box(3.3, .3, 1.04, -.3, 3.05, -.2, GL); b.box(3.5, .08, 1.1, -.3, 3.38, -.2, 0x5c6058); b.at(1.9, 2.65, -.5, 0, () => vent(b, .25, .5)); b.at(1.9, 2.65, .4, 0, () => vent(b, .25, .5)); b.at(-2.41, 0, .3, -HP, () => mdoor(b, .8, 1.7, 'k'));
  });
  for (const q of tw) { const x0 = q[0] > 0 ? .4 : -2.2; b.tube([[x0, G + 2.3, .6], [x0, G + 2.5, .1], [x0 * .5 + q[0] * .5, G + 1.6, -.4], [q[0], G + .9, -.75]], .17, 0xa9adaf, { seg: 8, metal: .5, rough: .4 }); b.box(.12, 1.5, .12, x0 * .5 + q[0] * .5, G + .75, -.4, 'm'); }
  P(b, 2.75, .75, 0, () => chimney(b, .52, 6.4)); b.tube([[1.2, G + 1.6, 1.2], [1.9, G + 1.6, 1.0], [2.4, G + 1.4, .8]], .2, MCON2, { seg: 6 });
  P(b, 2.6, 2.9, HP, () => { xfmr(b); }); for (let i = -1; i <= 1; i++) b.tube([[2.8, G + 1.78, 2.9 + i * .34], [3.3, G + 2.6, 2.9 + i * .4], [3.55, G + 3.5, 2.9 + i * .5]], .02, 'k', { seg: 4 });
  P(b, 3.55, 2.9, 0, () => { lattice(b, 4.4, .6, .3, 5, GALV); for (const y of [3.5, 4.2]) b.box(.1, .08, 1.6, 0, y, 0, GALV); for (let i = -1; i <= 1; i++) b.cyl(.05, .3, 0, 3.32, i * .5, 0x7a4630, { seg: 6 }); });
  P(b, -3.78, 1.6, HP, () => cfence(b, 4.4));
  b.meta.h = 6.5; b.meta.smoke = [[1.55, G + 4.8, -2.05], [-1.95, G + 4.8, -2.05], [2.75, G + 6.5, .75]];
};
DEPOT.meridian = b => {
  /* rail-served warehouse with a loading dock */
  P(b, 0, -2.9, 0, () => {
    hall(b, 9.0, 3.6, 2.9, .9, MCON, MROOF, { rough: .92 }); b.box(9.06, .7, 3.66, 0, .35, 0, MCON2); for (let i = 0; i < 7; i++) b.box(.3, 2.9, .12, -4.35 + i * 1.45, 1.45, 1.82, MCON2);
    b.box(9.0, .7, 1.1, 0, .35, 2.35, CONC2, { rough: .95 }); for (let i = 0; i < 12; i++) b.box(.3, .3, .06, -4.1 + i * .75, .5, 2.91, 'k'); [-2.9, 0, 2.9].forEach((x, i) => b.at(x, .7, 1.8, 0, () => roll(b, 1.7, 1.9, { open: i === 1 ? .6 : 0, col: MROOF, frame: MCON2 })));
    corr(b, 9.0, 1.5, 0, 3.05, 2.5, MROOF, { rx: .16 }); for (let i = 0; i < 5; i++) { rod(b, [-4.3 + i * 2.15, 2.95, 3.15], [-4.3 + i * 2.15, .7, 3.15], .04, 'm', 4); } b.box(9.0, .08, .08, 0, 2.94, 3.15, 'm'); b.at(4.5, 0, 2.35, 0, () => stairs(b, 1.0, 0, 1, 'm', 0)); b.at(-5.3, 0, 2.5, 0, () => stairs(b, .8, .7, .9, CONC2, 0));
    for (const s of [-1, 1]) { const [y, z, rx] = onRoof(3.6, 2.9, .9, 1.0, s); for (const x of [-2.6, 2.6]) corr(b, 2.2, 1.3, x, y + .03, z, 't', { rx }); } for (const x of [-4, 0, 4]) b.at(x, 3.85, 0, 0, () => vent(b, .2, .35));
  });
  /* gantry crane over the stacking yard */
  P(b, .2, 2.5, 0, () => {
    const C = 0xb8962e; for (const s of [-1, 1]) { const x = s * 3.2; b.box(.1, .1, 4.4, x, .05, 0, 'm'); b.box(.3, .3, 2.2, x, .3, 0, C); for (const z of [-.9, .9]) { bar(b, [x, .4, z], [x, 3.4, z * .25], .14, .14, C); b.cyl(.12, .12, x, .16, z, 'k', { rz: HP, seg: 8 }); } b.box(.1, .1, 1.3, x, 1.9, 0, C); for (let i = 0; i < 4; i++) b.box(.32, .3, .2, x, .3, -.9 + i * .6, i % 2 ? 'k' : YEL); }
    for (const z of [-.24, .24]) b.box(7.4, .34, .14, 0, 3.55, z, C); b.box(.8, .3, .8, 1.0, 3.8, 0, 'm'); rod(b, [1.0, 3.6, 0], [1.0, 2.3, 0], .02, 'k', 3); b.box(.24, .2, .14, 1.0, 2.2, 0, YEL); b.box(.8, .8, .7, -2.4, 3.0, 0, C); b.box(.82, .4, .5, -2.4, 3.05, .12, GL); b.box(1.1, .6, .8, 1.0, 1.85, 0, 0x56624a); for (const s of [-1, 1]) rod(b, [1.0, 2.15, 0], [1.0 + s * .5, 2.15 - .0, 0], .015, 'k', 3);
    for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) for (let k = 0; k < 1 + (i * 2 + j) % 3; k++) { b.box(1.05, .5, .8, -2.0 + i * 1.2, .25 + k * .52, -.7 + j * 1.0, (i + j + k) % 3 ? 0x56624a : CRATE); b.box(1.07, .05, .82, -2.0 + i * 1.2, .38 + k * .52, -.7 + j * 1.0, 'd'); }
    for (let i = 0; i < 5; i++) b.cyl(.14, 2.6, -1.4 + (i % 3) * .3 + (i > 2 ? .15 : 0), .16 + (i > 2 ? .26 : 0), 1.5, 0x6a6e72, { rx: HP, rz: 0, seg: 8, metal: .6 }); for (let i = 0; i < 3; i++) b.box(2.2, .14, .5, 1.2, .1 + i * .15, 1.55, i % 2 ? 0x8a6e44 : WOOD, { ry: i * .04 });
  });
  P(b, 2.5, 1.9, 0, () => container(b, 0x7c4a34, 3.0)); P(b, 4.4, 2.3, 0, () => htank(b, .46, 2.6, OLV)); P(b, -4.3, 1.4, 0, () => { for (let i = 0; i < 6; i++) drum(b, (i % 2) * .62, Math.floor(i / 2) * .62, i % 3 ? OLV : RUST); });
  P(b, -4.78, 2.6, HP, () => cfence(b, 3.9)); P(b, 4.0, 4.75, 0, () => cfence(b, 1.4, 1.2)); P(b, 4.7, 4.6, -2.3, () => light(b, 4.2)); P(b, -4.7, 4.75, 0, () => light(b, 4.2, 2, 2.3));
  b.meta.h = 4.6;
};
BARRACKS.meridian = b => {
  /* two-storey brick garrison block */
  P(b, 0, -1.9, 0, () => {
    hall(b, 7.2, 3.0, 3.1, 1.0, BRICK, MROOF, { ov: .3, rough: .95 }); b.box(7.26, .5, 3.06, 0, .25, 0, MCON2); b.box(7.24, .12, 3.04, 0, 1.62, 0, MCON); b.box(7.24, .14, 3.04, 0, 3.03, 0, MCON); for (const s of [-1, 1]) b.box(.3, 3.1, 3.08, s * 3.5, 1.55, 0, 0x774634);
    b.at(0, 0, 1.5, 0, () => { wins(b, 6.6, 8, 1.05, { w: .42, h: .62, frame: WHT, sill: MCON, lit: 2, warm: 1 }); wins(b, 6.6, 8, 2.35, { w: .42, h: .62, frame: WHT, sill: MCON, lit: 2, warm: 1 }); }); for (const s of [-1, 1]) b.at(s * 3.6 + s * .05, 0, 0, s * HP, () => wins(b, 2.0, 2, 2.35, { w: .42, h: .62, frame: WHT, sill: MCON }));
    b.box(1.9, .14, 1.1, 0, 2.0, 2.0, MCON); b.box(1.5, 1.9, .1, 0, .95, 1.5, MCON2); for (const s of [-1, 1]) { b.cyl(.1, 1.95, s * .78, .98, 2.42, MCON, { seg: 8 }); b.box(.5, 1.6, .05, s * .26, .9, 1.57, 0x3a3026); } for (let i = 0; i < 3; i++) b.box(2.0 + i * .3, .12, .34, 0, .3 - i * .12, 2.3 + i * .3, MCON2); star(b, .3, 0, 2.5, 1.56, 1); b.box(1.9, .3, .05, 0, 2.2, 2.53, 't');
    for (const x of [-2.3, 2.3]) { b.box(.42, 1.0, .42, x, 3.9, -.5, BRICK); b.box(.5, .08, .5, x, 4.42, -.5, MCON2); } for (const s of [-1, 1]) { const [y, z, rx] = onRoof(3.0, 3.1, 1.0, .95, s); corr(b, 5.0, .7, 0, y + .03, z, 't', { rx }); rod(b, [s * 3.55, 3.0, 1.6], [s * 3.55, .1, 1.6], .04, 'm', 4); }
  });
  /* parade square, guard post, drill bars */
  b.box(6.0, .04, 3.3, -.5, G + .02, 2.05, ASPH, { rough: .9 }); for (const z of [.55, 3.55]) b.box(5.8, .02, .08, -.5, G + .05, z, WHT); for (const x of [-3.4, 2.4]) b.box(.08, .02, 3.0, x, G + .05, 2.05, WHT); for (let i = 0; i < 5; i++) for (let j = 0; j < 2; j++) b.box(.5, .02, .08, -2.5 + i * 1.0, G + .05, 1.5 + j * 1.1, WHT);
  P(b, -.5, 3.3, 0, () => flag(b, 5)); P(b, 3.3, 3.0, 0, () => { b.box(.95, 1.9, .95, 0, .95, 0, MROOF); for (let i = 0; i < 4; i++) b.box(.97, .24, .97, 0, .12 + i * .5, 0, i % 2 ? MROOF : WHT); b.box(.6, .5, .05, 0, 1.4, .48, GL); b.box(.05, .5, .6, -.48, 1.4, 0, GL); b.box(1.2, .08, 1.2, 0, 1.94, 0, 'd'); b.box(.14, 1.0, .14, -.75, .5, .7, WHT); for (let i = 0; i < 7; i++) b.box(.4, .09, .09, -.95 - i * .4, .95, .7, i % 2 ? WHT : RED); b.box(.3, .3, .2, -.45, .95, .7, 'm'); });
  P(b, -3.6, 2.0, 0, () => { for (const z of [-1, 0, 1]) rod(b, [0, 0, z], [0, 1.9 - Math.abs(z) * .0, z], .04, 'm', 4); rod(b, [0, 1.85, -1], [0, 1.85, 1], .025, 's', 4); rod(b, [0, 1.3, 0], [0, 1.3, 1], .025, 's', 4); });
  P(b, 3.85, -.1, HP, () => cfence(b, 3.0)); P(b, -3.85, -2.3, HP, () => cfence(b, 3.0)); P(b, 3.6, 1.0, -2.4, () => light(b, 3.6));
  b.meta.h = 4;
};
FACTORY.meridian = b => {
  const W = 9.0, D = 6.6, T = D / 4, ang = Math.atan2(1.2, T), sl = Math.hypot(1.2, T);
  P(b, .6, -1.7, 0, () => {
    /* brick hall on a concrete frame with a north-light roof */
    b.box(W, 3.6, D, 0, 1.8, 0, BRICK, { rough: .95 }); b.box(W + .1, .5, D + .1, 0, .25, 0, MCON2); b.box(W + .12, .4, D + .12, 0, 3.5, 0, MCON); for (let i = 0; i < 7; i++) for (const s of [-1, 1]) { b.box(.34, 3.7, .2, -W / 2 + i * W / 6, 1.85, s * (D / 2 + .04), MCON); if (i < 5) b.box(.2, 3.7, .34, s * (W / 2 + .04), 1.85, -D / 2 + i * D / 4, MCON); }
    for (let k = 0; k < 4; k++) { const z0 = -D / 2 + k * T, z1 = z0 + T; b.ext([[z0, 3.7], [z1, 3.7], [z1, 4.9]], W, 0, 0, 0, MCON2, { bevel: 0 }); corr(b, W + .2, sl + .1, 0, 4.36, z0 + T / 2 - .02, k === 3 ? 't' : MROOF, { rx: -ang }); b.box(W - .3, .95, .06, 0, 4.3, z1 + .01, k % 2 ? LIT : GL); for (let i = 0; i <= 10; i++) b.box(.06, 1.0, .08, -W / 2 + .2 + i * (W - .4) / 10, 4.3, z1 + .02, 'd'); b.box(W, .1, .12, 0, 4.86, z1, 'd'); }
    for (const s of [-1, 1]) for (let i = 0; i < 3; i++) { b.box(.05, 1.3, 1.0, s * (W / 2 + .01), 2.2, -2.1 + i * 1.65, 'd'); b.box(.06, 1.2, .9, s * (W / 2 + .02), 2.2, -2.1 + i * 1.65, i % 2 ? LIT : GL); }
    /* sliding doors, crane rail */
    [-2.2, 2.2].forEach((x, i) => b.at(x, 0, D / 2, 0, () => { b.box(3.0, .4, .3, 0, 3.2, .1, MCON); for (const s of [-1, 1]) b.box(.3, 3.0, .3, s * 1.45, 1.5, .1, MCON); b.box(2.6, 3.0, .06, 0, 1.5, .02, 'k'); const o = i ? 0 : 1.3; for (const s of [-1, 1]) { b.box(1.3, 3.0, .1, s * (.65 + (s < 0 ? o : 0)), 1.5, .3, MROOF, { metal: .5 }); for (let k = 0; k < 3; k++) b.box(1.3, .06, .12, s * (.65 + (s < 0 ? o : 0)), .5 + k, .31, 'd'); } b.box(5.4, .1, .14, -1.2, 3.06, .32, 'm'); for (const s of [-1, 1]) b.box(.12, .08, 4.6, s * .55, .06, 2.4, 'm'); for (let k = 0; k < 8; k++) b.box(1.6, .05, .16, 0, .03, .5 + k * .56, WOOD); }));
    b.box(W, .46, .06, 0, 3.52, D / 2 + .08, 't'); b.box(.2, .3, 2.4, 2.2, 3.5, D / 2 + 1.0, YEL); b.box(.3, .3, .3, 2.2, 3.25, D / 2 + 1.9, 'm'); rod(b, [2.2, 3.1, D / 2 + 1.9], [2.2, 2.4, D / 2 + 1.9], .02, 'k', 3);
    for (let i = 0; i < 2; i++) b.tube([[W / 2 + .3, .5 + i * .4, -D / 2 + .2], [W / 2 + .3, .5 + i * .4, 0], [W / 2 + .3, .5 + i * .4, D / 2 - .4], [W / 2 + .1, 1.2 + i * .4, D / 2 - .2]], .09, i ? 0xa9adaf : RUST, { seg: 6 });
  });
  /* boiler house and stacks */
  block(b, 1.8, 2.8, 3.2, -4.9, G, -1.0, BRICK, { par: .2, roof: 0x5c6058 }); P(b, -4.9, .6, 0, () => { wins(b, 1.4, 2, 1.7, { w: .4, h: .8 }); }); P(b, -4.95, -4.75, 0, () => chimney(b, .56, 8.2, BRICK)); P(b, -4.95, -3.35, 0, () => chimney(b, .44, 6.6));
  b.tube([[-4.9, G + 2.6, -2.4], [-4.9, G + 3.2, -2.75], [-4.95, G + 3.0, -3.1]], .2, 0x6a6e72, { seg: 6 }); b.tube([[-4.4, G + 2.4, -2.5], [-4.3, G + 3.4, -3.6], [-4.6, G + 3.2, -4.4]], .18, 0x6a6e72, { seg: 6 });
  /* yard: plate stock, castings, barrels, spools */
  b.box(10.6, .04, 3.8, .2, G + .02, 3.8, 0x6a6c68, { rough: .95 }); P(b, 5.0, 2.6, 0, () => { for (let i = 0; i < 5; i++) b.box(1.2, .07, 1.8, (i % 2) * .08, .1 + i * .09, (i % 3) * .06, i % 2 ? RUST : 0x6a6e72, { metal: .6 }); });
  P(b, 5.0, 4.6, .3, () => { b.box(1.4, .3, 1.4, 0, .15, 0, WOOD); b.loft([{ at: .3, pts: K.sup(1.5, 1.7, 2.4, 0, 0, 12) }, { at: .6, pts: K.sup(1.4, 1.6, 2.4, 0, 0, 12) }, { at: .86, pts: K.sup(.8, 1.0, 2.2, 0, 0, 12) }], 0, 0, 0, 0x6a6e72, { axis: 'y', metal: .6, rough: .6, crease: 1 }); b.cyl(.2, .1, 0, .6, .8, 'k', { rx: HP, seg: 8 }); });
  P(b, -4.6, 3.0, 0, () => { for (let i = 0; i < 3; i++) { b.lathe([[.11, 0], [.11, .5], [.075, .6], [.07, 2.9], [.09, 2.92], [.09, 3.1]], -.3 + i * .3, .4, -1.5, 0x5a5e62, { metal: .7, rough: .45, seg: 8 }); } for (const z of [-1.2, 1.2]) { b.box(1.1, .3, .12, 0, .15, z, WOOD); } });
  P(b, -4.8, 5.0, 0, () => { for (let i = 0; i < 2; i++) { b.cyl(.55, .06, i * 1.0, .58, -.2, WOOD, { rx: HP, seg: 12 }); b.cyl(.55, .06, i * 1.0, .58, .3, WOOD, { rx: HP, seg: 12 }); b.cyl(.3, .5, i * 1.0, .58, .05, 'k', { rx: HP, seg: 10 }); } });
  P(b, 5.6, 5.5, -2.3, () => light(b, 4.4)); P(b, -5.7, 1.2, 2.0, () => light(b, 4.4));
  b.meta.h = 7; b.meta.smoke = [[-4.95, G + 8.3, -4.75], [-4.95, G + 6.7, -3.35]];
};
TECH.meridian = (b, S) => {
  /* institute block with ribbon glazing and a stair drum */
  block(b, 5.4, 3.3, 4.0, -.6, G, -.8, MCON, { par: .3, roof: 0x5c6058, rough: .92 }); b.box(5.46, .5, 4.06, -.6, G + .25, -.8, MCON2);
  for (const y of [1.25, 2.45]) { b.box(4.9, .62, .06, -.6, G + y, 1.22, y > 2 ? LIT : GL); for (let i = 0; i <= 8; i++) b.box(.07, .66, .09, -3.0 + i * .6, G + y, 1.23, 'd'); b.box(5.44, .12, .2, -.6, G + y - .4, 1.24, MCON2); for (const s of [-1, 1]) b.box(.06, .62, 3.4, -.6 + s * 2.71, G + y, -.8, GL); }
  for (let i = 0; i < 4; i++) b.box(.22, 3.3, .3, -3.2 + i * 1.75, G + 1.65, 1.3, MCON2); b.box(5.44, .4, .08, -.6, G + 3.1, 1.24, 't');
  P(b, -3.0, 1.2, 0, () => { b.cyl(.85, 4.1, 0, 2.05, 0, MCON, { seg: 14, rough: .92 }); b.cyl(.92, .14, 0, 4.15, 0, MCON2, { seg: 14 }); b.box(.3, 3.2, .06, 0, 2.1, .84, LIT); for (let i = 0; i < 6; i++) b.box(.34, .05, .08, 0, .8 + i * .55, .85, 'd'); b.cyl(.6, .05, 0, 4.24, 0, 't', { seg: 14 }); });
  P(b, .5, 1.2, 0, () => { b.box(1.3, 1.9, .08, 0, .95, .03, 'k'); for (const s of [-1, 1]) { b.box(.55, 1.8, .05, s * .3, .9, .08, GL); rod(b, [s * .9, 0, 1.1], [s * .6, 2.1, .9], .05, MCON2, 4); } b.box(2.2, .12, 1.3, 0, 2.15, .65, MCON); b.box(2.24, .14, .06, 0, 2.15, 1.3, 't'); b.box(2.0, .1, 1.0, 0, .0, .5, CONC2); });
  /* rotating surveillance radar: truss-backed parabolic reflector */
  const R = G + 3.35, px = -.4, pz = -S * .04 - .6; b.cyl(.7, .5, px, R + .25, pz, MCON2, { seg: 10 });
  b.part('radar', [px, R + .5, pz]); b.at(px, R + .5, pz, 0, () => {
    b.cyl(.34, .3, 0, .15, 0, 'm', { seg: 10 }); rb(b, 1.3, .7, 1.0, 0, .65, -.1, 'p', .08); b.box(.5, .3, .04, 0, .7, .41, GL);
    const st = []; for (let i = 0; i <= 8; i++) { const u = i / 8 * 2 - 1, zc = -.5 * u * u, pts = []; for (let k = 0; k <= 5; k++) { const v = k / 5, z = zc + .45 * (v - .35) ** 2; pts.push([z, v * 1.9]); } for (let k = 5; k >= 0; k--) { const v = k / 5, z = zc + .45 * (v - .35) ** 2; pts.push([z - .05, v * 1.9]); } st.push({ at: u * 2.3, pts }); }
    b.loft(st, 0, 1.1, .5, 'p', { axis: 'x', crease: 1.2, metal: .4 }); for (let i = -3; i <= 3; i++) { const u = i / 3.2, z = .5 - .5 * u * u; b.box(.05, 1.9, .2, u * 2.3, 2.05, z - .12, 'd'); } for (const y of [1.25, 2.05, 2.85]) b.tube([[-2.2, y, -.1], [-1.1, y, .28], [0, y, .4], [1.1, y, .28], [2.2, y, -.1]], .03, 'm', { seg: 4 });
    for (const s of [-1, 1]) { rod(b, [s * .5, .9, .2], [s * 1.5, 1.6, .2], .04, 'm', 4); rod(b, [s * .4, 1.0, .4], [0, 1.5, 1.9], .03, 'm', 3); } b.box(.3, .24, .3, 0, 1.52, 1.95, 'm'); b.box(3.0, .1, .12, 0, 3.12, .45, 'm'); b.box(.6, .5, .5, 0, .8, -.8, 'd');
  }); b.part('body');
  b.at(1.6, R, -2.2, 0, () => { b.cyl(.26, 1.6, 0, .8, 0, MCON2, { seg: 8, rt: .8 }); b.cyl(.2, .04, 0, 1.6, 0, 'k', { seg: 8 }); }); b.at(-2.7, R, -2.3, 0, () => comms(b, 3.2, .5, { bare: 1 })); b.at(1.5, R + .05, .4, 0, () => ac(b)); b.at(-2.4, R + .05, .3, 0, () => vent(b, .22, .4));
  /* test duct beside the block */
  P(b, 3.05, -.3, 0, () => { b.lathe([[.5, -2.6], [.72, -2.5], [.72, -1.7], [.56, -1.2], [.56, 1.3], [.66, 1.6], [.95, 2.3], [1.0, 2.36], [.9, 2.36], [.6, 1.7], [.5, 1.3]], 0, 1.25, 0, 0xa9adaf, { seg: 14, metal: .5, rough: .45 }); b.cyl(.5, .02, 0, 1.25, 1.4, 'k', { rx: HP, seg: 14 }); b.cyl(.58, .5, 0, 1.25, 0, 't', { rx: HP, seg: 14 }); for (const z of [-1.9, -.6, .9]) { b.box(1.1, .7, .14, 0, .35, z, MCON2); } b.box(.8, .7, .9, 0, 1.3, -1.95, 'p'); b.box(.5, .5, .04, 0, 1.3, -2.42, 'k'); for (let k = 0; k < 4; k++) b.box(.06, 1.7, .04, 0, 1.25, 2.2, 'm', { rz: k * PI / 4 }); });
  P(b, -3.78, -1.4, HP, () => cfence(b, 3.6, 1.2)); P(b, 3.6, 3.5, -2.4, () => light(b, 3.6)); b.box(4.6, .03, 2.0, .3, G + .02, 2.6, ASPH, { rough: .9 }); for (let i = 0; i < 5; i++) b.box(.07, .02, 1.6, -1.7 + i * 1.0, G + .04, 2.7, WHT); b.meta.h = 7;
};
TURRET.meridian = b => {
  /* concrete emplacement carrying a tank turret */
  b.lathe([[.001, 0], [1.88, 0], [1.72, .95], [1.3, 1.42], [.001, 1.42]], 0, G, 0, MCON, { axis: 'y', seg: 8, rough: .95, crease: .3 }); b.lathe([[1.08, 0], [1.26, 0], [1.26, .03], [1.08, .03]], 0, G + 1.42, 0, 't', { axis: 'y', seg: 16 });
  b.box(.9, 1.1, .5, 0, G + .55, -1.62, 'k'); b.box(.7, 1.0, .06, 0, G + .5, -1.88, 0x4a5248, { metal: .5 }); b.box(1.2, .16, .5, 0, G + 1.18, -1.7, MCON2); for (let k = 0; k < 8; k++) { const a = k * TAU / 8 + TAU / 16; b.box(.5, .12, .06, Math.sin(a) * 1.66, G + .7, Math.cos(a) * 1.66, 'k', { ry: a, rx: -.16 }); }
  for (const a of [.9, 2.3, 3.9, 5.4]) b.torus(.1, .025, Math.sin(a) * 1.5, G + 1.3, Math.cos(a) * 1.5, RUST, { ry: a, seg: 6 });
  b.part('turret', [0, 1.6, 0]); b.cyl(1.02, .12, 0, 1.58, 0, 'd', { seg: 16 });
  const ts = (a, w, d, z) => ({ at: a, pts: K.sup(w, d, 2.4, z, 0, 16) }); b.loft([ts(1.62, 2.3, 2.6, -.1), ts(1.95, 2.24, 2.5, -.1), ts(2.22, 1.7, 1.95, -.16), ts(2.36, .9, 1.1, -.2)], 0, 0, 0, 'p', { axis: 'y', crease: 1 });
  for (let i = 0; i < 7; i++) { const a = -1.05 + i * .35; if (i !== 3) b.box(.36, .24, .2, Math.sin(a) * 1.12, 1.94, -.1 + Math.cos(a) * 1.24, 'p', { ry: a, rx: -.45 }); }
  b.lathe([[.001, 0], [.3, 0], [.33, .08], [.27, .2], [.001, .22]], .45, 2.28, -.3, 'p', { axis: 'y', seg: 12 }); b.cyl(.2, .03, .45, 2.5, -.3, 'd', { seg: 10 }); rod(b, [.45, 2.6, -.1], [.45, 2.62, .85], .03, 'm', 5); b.box(.12, .14, .3, .45, 2.58, -.2, 'k'); b.cyl(.04, .14, .45, 2.5, -.12, 'm', { seg: 5 });
  b.lathe([[.001, 0], [.22, 0], [.24, .05], [.001, .1]], -.5, 2.3, -.25, 'p', { axis: 'y', seg: 10 }); b.box(.24, .22, .26, -.55, 2.34, .35, 'd'); b.box(.3, .24, .26, .78, 2.0, .92, 'k'); b.box(.22, .16, .02, .78, 2.0, 1.06, [0xff3020, 0, 0, 0, .6, .3]);
  for (const s of [-1, 1]) for (let i = 0; i < 4; i++) b.cyl(.05, .26, s * (1.02 + i * .02), 2.0 + (i % 2) * .12, -.5 - Math.floor(i / 2) * .16, 'd', { rx: .9, ry: s * .9, seg: 6 }); rb(b, 1.2, .34, .5, 0, 1.92, -1.52, 'd', .06); b.cyl(.09, 1.3, -.95, 2.1, -.9, 'd', { rx: HP, seg: 6 }); b.box(.9, .04, .6, 0, 2.39, -.75, 't'); b.cyl(.012, 1.8, .8, 3.1, -1.0, 'k', { seg: 3 });
  b.part('barrel', [0, 1.98, .9], 'turret'); b.lathe([[.3, -.2], [.3, .1], [.2, .3], [.13, .34], [.13, .6], [.105, .7], [.1, 1.45], [.16, 1.5], [.16, 1.95], [.1, 2.0], [.092, 2.86], [.115, 2.88], [.115, 3.05], [.075, 3.05]], 0, 1.98, .9, 'p', { seg: 12, rough: .5, metal: .35 }); b.cyl(.07, .02, 0, 1.98, 3.94, 'k', { rx: HP, seg: 8 }); b.cyl(.03, .5, .26, 1.98, 1.2, 'm', { rx: HP, seg: 5 });
  b.meta.muzzle = [0, 1.98, 3.95]; b.meta.recoil = .3; b.meta.h = 3;
};
AA.meridian = (b, S) => {
  /* trailer-mounted launcher: four canisters erected about a rear hinge */
  b.lathe([[1.5, 0], [1.62, 0], [1.62, .02], [1.5, .02]], 0, G + .01, 0, 't', { axis: 'y', seg: 20 }); b.box(1.6, .24, 3.8, 0, .72, -.05, 'p'); for (const s of [-1, 1]) { for (const z of [-1.35, -.5, 1.15]) tyre(b, s * .82, .42, z, .42, .3); b.box(.4, .05, 1.9, s * .82, .9, -.92, 'd'); for (const z of [-1.8, .4]) { b.box(.5, .12, .14, s * 1.15, .66, z, 'p'); b.cyl(.05, .5, s * 1.4, .36, z, 's', { seg: 5 }); b.box(.3, .05, .3, s * 1.4, .12, z, 'm'); } }
  rb(b, 1.9, 1.0, 1.0, 0, 1.36, 1.38, 'p', .1); b.box(1.6, .4, .04, 0, 1.5, 1.89, GL); for (const s of [-1, 1]) { b.box(.04, .36, .5, s * .96, 1.5, 1.45, GL); b.box(.2, .14, .06, s * .7, 1.0, 1.9, lamp(0xfff0c8)); } b.box(.6, .06, .5, .3, 1.88, 1.35, 'd'); b.cyl(.012, 1.6, -.8, 2.7, 1.0, 'k', { seg: 3 }); b.box(1.2, .5, .6, 0, 1.1, .55, 'd'); b.cyl(.06, .7, .7, 1.5, .6, 'm', { seg: 5 });
  b.part('turret', [0, .9, -S * .1]); b.lathe([[.001, 0], [.75, 0], [.75, .14], [.55, .2], [.001, .2]], 0, .86, -.4, 'd', { axis: 'y', seg: 14 }); for (const s of [-1, 1]) b.box(.14, .5, .6, s * .8, 1.1, -1.1, 'p');
  b.part('barrel', [0, 1.1, -S * .3], 'turret'); for (const s of [-1, 1]) b.box(.16, .18, 3.3, s * .62, 1.12, -.2, 'd'); for (const z of [-1.5, -.2, 1.1]) { b.box(1.46, 1.3, .1, 0, 1.82, z, 'd'); }
  for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { const x = -.34 + j * .68, y = 1.5 + i * .64; b.lathe([[.001, -1.85], [.27, -1.8], [.3, -1.7], [.3, 1.36], [.31, 1.4], [.31, 1.5], [.2, 1.58], [.001, 1.6]], x, y, -.2, 'p', { seg: 12, rough: .55 }); for (const z of [-1.0, .5]) b.cyl(.315, .08, x, y, z - .2, 'd', { rx: HP, seg: 12 }); b.cyl(.312, .14, x, y, 1.25, 't', { rx: HP, seg: 12 }); }
  for (const s of [-1, 1]) rod(b, [s * .6, 1.05, -.2], [s * .6, 1.05, .9], .06, 's', 5);
  b.meta.muzzle = [.34, 1.8, 1.5]; b.meta.muzzle2 = [-.34, 1.8, 1.5]; b.meta.elev = 1.5; b.meta.recoil = 0; b.meta.h = 4.4;
};

/* ---------- ashfall kit ---------- */
function mudwall(b, len, h = 1.8, t = .4, col = MUD2) { b.ext([[-t / 2, 0], [t / 2, 0], [t * .42, h - .12], [t * .22, h], [-t * .22, h], [-t * .42, h - .12]], len, 0, 0, 0, col, { bevel: 0, rough: 1 }); }
function adobe(b, w, h, d, col = MUD, o = {}) {
  const r = o.r ?? .18, bt = o.bt ?? .16, f = (W, D, a) => ({ at: a, pts: K.rr(W, D, r, 0, 0, 2) }); b.loft([f(w, d, 0), f(w - bt, d - bt, h)], 0, 0, 0, col, { axis: 'y', rough: 1, crease: .9 });
  if (o.par !== 0) for (const s of [-1, 1]) { b.box(w - bt - .06, .3, .22, 0, h + .13, s * (d - bt - .24) / 2, col, { rough: 1 }); b.box(.22, .3, d - bt - .06, s * (w - bt - .24) / 2, h + .13, 0, col, { rough: 1 }); }
  for (let i = 0, n = o.vigas || 0; i < n; i++) b.cyl(.06, .34, (i - (n - 1) / 2) * (w - .8) / Math.max(1, n - 1), h - .32, d / 2 - .05, WOOD, { rx: HP, seg: 5 });
}
function tarp(b, w, d, h0, h1, col = TARP, sag = .22) { sheet(b, w, d, (u, v) => h0 + (h1 - h0) * (v + 1) / 2 - sag * (1 - u * u) * (1 - v * v), col, { nx: 6, nz: 4 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) { const h = sz < 0 ? h0 : h1; b.cyl(.035, h, sx * (w / 2 - .06), h / 2, sz * (d / 2 - .06), WOOD, { seg: 4 }); } }
function husk(b, col = RUST) {
  const s = (z, w, h, y) => ({ at: z, pts: K.rr(w, h, .12, y, 0, 2) }); b.loft([s(-1.9, 1.4, .5, .62), s(-1.0, 1.5, .6, .68), s(-.85, 1.36, 1.1, .93), s(.4, 1.36, 1.1, .93), s(.85, 1.5, .6, .68), s(1.9, 1.4, .5, .6)], 0, 0, 0, col, { rough: .9, crease: .7 });
  b.box(1.38, .36, 1.1, 0, 1.2, -.22, 'k'); b.box(1.2, .34, 1.3, 0, 1.22, -.22, 'k'); for (const sx of [-1, 1]) for (const z of [-1.2, 1.2]) { b.box(.3, .36, .4, sx * .55, .18, z, CIND); b.cyl(.3, .1, sx * .72, .5, z, 'k', { rz: HP, seg: 8 }); }
}
const gunner = b => crewRider(b, 'a_militia', 0, 0, 0, [.16, .84, .42], [.16, .04, .48], { seat: .62, back: -.02, lean: .06 });
function quad(b, x, y, z, ry = .4) { b.at(x, y, z, ry, () => { b.box(.14, .06, .2, 0, .06, 0, 'k'); for (const s of [-1, 1]) { b.box(.5, .02, .04, 0, .06, 0, 'k', { ry: s * .78 }); for (const t of [-1, 1]) b.cyl(.1, .012, s * .17, .09, t * .17, 0x8a8f8c, { seg: 8 }); } b.box(.08, .08, .12, 0, .0, .0, OLV); }); }
const pennants = (b, a, c, n = 8) => { rod(b, a, c, .008, 'k', 3); for (let i = 1; i < n; i++) { const t = i / n, sag = Math.sin(t * PI) * .25; b.box(.02, .22, .18, a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t - .1 - sag * .0, a[2] + (c[2] - a[2]) * t, i % 3 === 1 ? WHT : 't', { ry: Math.atan2(c[0] - a[0], c[2] - a[2]) }); } };
HQ.ashfall = b => {
  /* walled compound: perimeter, corner tower, gate */
  P(b, 0, -5.5, 0, () => mudwall(b, 11.3, 2.0)); for (const s of [-1, 1]) P(b, s * 5.5, 0, HP, () => mudwall(b, 11.0, 1.9)); P(b, -3.3, 5.5, 0, () => mudwall(b, 4.5, 1.5)); P(b, 4.5, 5.5, 0, () => mudwall(b, 2.2, 1.5)); b.at(2.2, G + .9, 5.52, .3, () => mudwall(b, .9, .7, .34));
  for (const x of [-.85, 3.25]) { P(b, x, 5.5, 0, () => adobe(b, .7, 2.1, .7, MUD, { par: 0, r: .1, bt: .1 })); b.box(.5, .1, .5, x, G + 2.15, 5.5, MUD2); } b.box(1.9, 1.7, .08, .2, G + .95, 5.5, 't', { metal: .4 }); for (const y of [.5, 1.4]) b.box(1.9, .1, .12, .2, G + y, 5.5, 'm'); b.at(3.1, G, 5.4, -1.15, () => { b.box(1.9, 1.7, .08, -.95, .95, 0, 't', { metal: .4 }); for (const y of [.5, 1.4]) b.box(1.9, .1, .12, -.95, y, 0, 'm'); });
  P(b, -4.85, 4.85, 0, () => { b.lathe([[1.0, 0], [.85, 3.0], [.95, 3.1], [.95, 3.55], [.78, 3.55], [.78, 3.1], [.001, 3.1]], 0, 0, 0, MUD, { axis: 'y', seg: 12, rough: 1, crease: .8 }); for (let k = 0; k < 6; k++) b.box(.3, .22, .26, Math.sin(k * TAU / 6) * .86, 3.6, Math.cos(k * TAU / 6) * .86, MUD2, { ry: k * TAU / 6 }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.cyl(.03, 1.3, sx * .5, 3.75, sz * .5, WOOD, { seg: 4 }); corr(b, 1.5, 1.5, 0, 4.45, 0, RUST, { rx: .12 }); b.box(.3, 1.2, .06, .3, .7, .93, 'k'); b.box(.2, .3, .06, 0, 2.2, .9, 'k'); });
  /* main house, upper room, dome room */
  P(b, -2.4, -3.4, 0, () => { adobe(b, 5.6, 2.7, 3.6, MUD, { vigas: 9 }); b.at(1.2, 0, 1.8, 0, () => { b.box(.9, 1.7, .1, 0, .85, 0, 'k'); b.box(.8, 1.6, .06, 0, .8, .04, 0x4a6a7a); b.box(1.1, .12, .2, 0, 1.76, .02, WOOD); }); for (const x of [-1.9, -.6]) { b.box(.6, .6, .08, x, 1.5, 1.8, 'k'); b.box(.7, .08, .12, x, 1.16, 1.82, 0x4a6a7a); for (let k = -1; k <= 1; k++) b.box(.03, .6, .03, x + k * .16, 1.5, 1.85, 'm'); } b.box(1.7, 1.1, .04, -1.3, 2.05, 1.83 - .0, 't', { rough: .9 }); });
  b.at(-3.6, G + 2.7, -3.75, 0, () => { adobe(b, 3.0, 2.1, 2.6, MUD2, { vigas: 5 }); b.box(.5, .5, .08, -.5, 1.2, 1.3, 'k'); b.box(.7, 1.5, .08, .7, .75, 1.3, 0x4a6a7a); }); const R = G + 2.7, R2 = R + 2.1;
  b.at(-4.6, R2 + .1, -4.6, 0, () => flag(b, 2.6, 1.2)); b.at(-2.7, R2 + .1, -4.4, 0, () => { b.cyl(.035, 3.6, 0, 1.8, 0, WOOD, { seg: 5 }); for (const y of [2.6, 3.1]) { b.box(.03, .03, .9, 0, y, .2, 'm'); for (let k = 0; k < 4; k++) b.box(.5 - k * .08, .02, .02, 0, y, -.2 + k * .26, 'm'); } b.cyl(.02, .8, 0, 4.0, 0, 'k', { seg: 3 }); for (const q of [[1.0, .9], [-.9, .9], [.2, -.5]]) rod(b, [0, 3.2, 0], [q[0], 0, q[1]], .01, 'k', 3); }); b.at(-3.9, R2 + .1, -3.0, .7, () => dish(b, .42, .8, 0xb8bcc0));
  b.at(-.6, R + .12, -4.3, 0, () => { b.box(.9, .5, .9, 0, .25, 0, WOOD); b.cyl(.48, 1.0, 0, 1.0, 0, 0x1e2226, { seg: 12, rough: .5 }); for (const y of [.75, 1.0, 1.25]) b.cyl(.5, .05, 0, y, 0, 0x1e2226, { seg: 12 }); b.cyl(.2, .08, 0, 1.52, 0, 'k', { seg: 8 }); }); b.at(-.7, R + .12, -2.55, 0, () => tarp(b, 1.9, 1.5, 1.5, 1.2)); b.at(-.2, R + .28, -1.95, 0, () => bagRing(b, .9, -.2, HP + .2, 3)); b.box(1.2, .06, .7, -.8, R + .15, -2.6, 0x7a3a34, { rough: 1 });
  for (let i = 0; i < 9; i++) b.box(.8, .3, .32, 1.0, G + .15 + i * .29, -1.75 - i * .3, MUD2, { rough: 1 }); b.box(.9, 2.6, .5, 1.0, G + 1.3, -4.75, MUD2, { rough: 1 });
  P(b, 3.75, -3.9, 0, () => { adobe(b, 2.7, 2.2, 2.7, MUD, { par: 0, vigas: 4 }); b.lathe([[1.1, 0], [1.05, .3], [.85, .7], [.5, .98], [.001, 1.08]], 0, 2.2, 0, MUD2, { axis: 'y', seg: 14, rough: 1, crease: 1 }); b.box(.8, 1.6, .08, -.3, .8, 1.35, 0x5a4030); b.box(.4, .4, .08, .7, 1.4, 1.35, 'k'); });
  /* stores lean-to, tunnel mouth, netted yard */
  P(b, 4.45, .3, 0, () => { corr(b, 3.4, 1.9, 0, 2.05, 0, RUST, { rx: 0, ry: HP, a: .05 }); }); for (const z of [-1.2, .3, 1.8]) { b.cyl(.04, 2.0, 3.6, G + 1.0, z, WOOD, { seg: 4 }); b.cyl(.04, 2.1, 5.2, G + 1.05, z, WOOD, { seg: 4 }); } P(b, 4.6, -.5, HP, () => crates(b, 3)); P(b, 4.4, 1.3, 0, () => { drum(b, 0, 0, RUST); drum(b, .6, .1, 0x3a5a7a); drum(b, .3, .62, OLV); });
  P(b, 1.9, .9, .1, () => { b.box(1.3, .04, 1.6, 0, .03, 0, 'k'); for (const s of [-1, 1]) { b.box(.14, .2, 1.8, s * .7, .1, 0, WOOD); b.box(1.5, .2, .14, 0, .1, s * .85, WOOD); } b.at(0, -.6, -.7, [-.2, 0, 0], () => ladder(b, 1.3, .4)); b.at(-1.0, 0, 0, HP, () => bagWall(b, 1.6, 2)); });
  P(b, -2.9, 2.5, 0, () => { net(b, 4.6, 4.2, 2.2, 'p', { edge: .5, front: 1.3 }); b.at(-.9, 0, -.6, .2, () => crates(b, 3, 1)); b.at(.9, 0, .5, HP, () => crates(b, 2)); b.at(-.2, 0, 1.0, 0, () => genset(b, OLV)); });
  P(b, 4.7, 3.9, 0, () => tires(b, 4)); P(b, 4.1, 4.4, 0, () => tires(b, 3)); P(b, -.4, 3.0, 0, () => tires(b, 2)); pennants(b, [-4.85, G + 4.3, 4.85], [-3.6, G + 6.9, -3.6], 12);
  b.meta.h = 6.5;
};
DEPOT.ashfall = b => {
  /* market stalls under tin and tarp */
  P(b, 0, -4.6, 0, () => mudwall(b, 9.4, 1.5, .34, CIND));
  [[-3.1, RUST, 0], [0, TARP, 1], [3.1, TIN, 0]].forEach((q, i) => P(b, q[0], -3.0, 0, () => {
    const h0 = 2.5 + (i % 2) * .2, h1 = 1.95; if (q[2]) tarp(b, 2.9, 2.9, h0, h1, q[1]); else { corr(b, 2.9, 3.0, 0, (h0 + h1) / 2 + .05, 0, q[1], { rx: Math.atan2(h0 - h1, 2.9) }); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.cyl(.045, sz < 0 ? h0 : h1, sx * 1.3, (sz < 0 ? h0 : h1) / 2, sz * 1.3, WOOD, { seg: 4 }); for (let k = 0; k < 2; k++) b.box(.4, .14, .3, -.8 + k * 1.5 + i * .2, (h0 + h1) / 2 + .2, -.5 + k * .8, CIND, { rx: Math.atan2(h0 - h1, 2.9) }); }
    b.box(2.5, .08, .8, 0, .8, 1.0, WOOD); for (const s of [-1, 1]) b.box(.08, .8, .7, s * 1.15, .4, 1.0, WOOD); for (let k = 0; k < 4; k++) b.box(.5, .26, .5, -.9 + k * .6, .97, 1.0, [CRATE, 0x9a3a2a, OLV, 0xc9a646][(k + i) % 4], { ry: k * .2 }); for (let k = 0; k < 3; k++) rb(b, .6, .3, .44, -.7 + k * .7, .16 + (k % 2) * .28, -.4, [0xb8a888, 0x9a8a6a][k % 2], .12, { rough: 1 }); b.box(2.6, .3, .04, 0, h1 - .2, 1.38, i === 1 ? 't' : 0x6a7f6a, { rough: .9 });
  }));
  /* container shop, scrap heap, wreck */
  P(b, -3.9, 2.0, 0, () => { container(b, 0x3f5a72, 3.6, { open: 1 }); b.at(1.6, 0, .6, 0, () => tarp(b, 1.8, 2.4, 1.6, 1.5, 0x7a5a3a, .15)); b.box(1.0, .5, .5, 1.5, .25, .4, WOOD); b.box(.5, .5, .06, 1.5, .8, .4, 'm'); b.box(.7, .06, .5, 1.5, .52, .4, 'm'); });
  P(b, 2.0, .6, 0, () => scrap(b, 1.7, 34, 3)); P(b, 3.1, 3.3, .5, () => husk(b, 0x7a5236)); P(b, .4, 3.4, 0, () => { rb(b, .7, .6, .9, 0, .4, 0, 0x4a4d50, .1, { metal: .6 }); b.cyl(.2, .3, 0, .8, .2, 'm', { seg: 6 }); b.box(.9, .1, .5, 0, .08, 0, WOOD); });
  P(b, 4.5, -.6, 0, () => tires(b, 5)); P(b, 3.9, -1.0, 0, () => tires(b, 3)); P(b, 4.6, 1.2, 0, () => tires(b, 2, .42)); P(b, -1.9, .2, 0, () => { for (let i = 0; i < 5; i++) drum(b, i * .64, (i % 2) * .08, i % 2 ? 0x3a5a7a : RUST); drum(b, .32, .6, OLV); });
  P(b, -1.4, 3.9, -.3, () => { b.box(.9, .1, 1.5, 0, .5, 0, WOOD); for (const s of [-1, 1]) { b.cyl(.3, .06, s * .5, .3, -.2, 'k', { rz: HP, seg: 10 }); rod(b, [s * .4, .5, .7], [s * .4, .7, 1.5], .025, WOOD, 4); } b.box(.7, .4, .9, 0, .75, -.1, CRATE); });
  for (const x of [-4.6, 4.6]) b.cyl(.04, 3.0, x, G + 1.5, 4.6, WOOD, { seg: 4 }); pennants(b, [-4.6, G + 3.0, 4.6], [4.6, G + 3.0, 4.6], 16); pennants(b, [-4.6, G + 3.0, 4.6], [-3.1, G + 2.7, -1.6], 8); pennants(b, [4.6, G + 3.0, 4.6], [3.1, G + 2.0, -1.6], 9);
  b.meta.h = 3.4;
};
BARRACKS.ashfall = b => {
  /* cinderblock house under a weighted tin roof */
  P(b, -1.5, -2.0, 0, () => {
    b.box(4.4, 2.3, 3.0, 0, 1.15, 0, CIND, { rough: .95 }); for (let i = 1; i < 6; i++) b.box(4.42, .02, 3.02, 0, i * .38, 0, 0x7d786e); b.box(4.3, .5, .06, 0, 2.5, 1.48, CIND); corr(b, 5.0, 3.7, 0, 2.62, 0, TIN, { rx: .13 }); corr(b, 1.3, 1.6, -1.2, 2.72, .5, RUST, { rx: .13 }); corr(b, 1.3, 1.5, 1.4, 2.66, -.8, 't', { rx: .13 });
    for (const q of [[-2, 1.2], [.3, -1.2], [2.0, .9]]) b.box(.4, .16, .3, q[0], 2.74 - q[1] * .13, q[1], CIND, { ry: q[0] }); b.torus(.3, .13, .9, 2.72, .6, 'k', { rx: HP - .13, seg: 10 });
    b.box(.9, 1.7, .08, .5, .85, 1.5, 'k'); b.box(.8, 1.3, .05, .5, 1.05, 1.55, 't', { rough: 1 }); b.box(1.1, .14, .2, .5, 1.76, 1.52, WOOD); for (const x of [-1.4, 1.6]) { b.box(.5, .4, .08, x, 1.5, 1.5, 'k'); for (let k = -1; k <= 1; k++) b.box(.03, .4, .03, x + k * .14, 1.5, 1.55, 'm'); } b.tube([[1.9, 2.0, -1.2], [2.35, 2.1, -1.2], [2.4, 2.6, -1.2], [2.4, 3.4, -1.2]], .07, GALV, { seg: 5 });
  });
  /* earth-covered dugout */
  P(b, 2.3, -2.3, 0, () => { b.sph(1.5, 0, 0, 0, DIRT, { half: 1, sy: .62, sz: 1.15, seg: 12, rough: 1 }); for (const s of [-1, 1]) b.box(.16, 1.1, .16, s * .5, .55, 1.5, WOOD); b.box(1.3, .16, .2, 0, 1.15, 1.5, WOOD); b.box(.84, 1.05, .5, 0, .52, 1.3, 'k'); for (let k = 0; k < 4; k++) b.cyl(.09, 1.4, 0, 1.3, 1.1 - k * .2, WOOD, { rz: HP, seg: 5 }); b.at(0, 1.3, .9, 0, () => bagWall(b, 1.4, 2)); for (const s of [-1, 1]) b.at(s * .95, 0, 1.75, s * .5, () => bagWall(b, 1.1, 3)); });
  /* netted yard */
  P(b, -.3, 2.1, 0, () => { net(b, 6.6, 3.3, 2.1, 'p', { edge: .7, front: 1.4 }); b.at(-1.8, 0, -.3, .1, () => crates(b, 3, 2)); b.cyl(.3, .8, .6, .4, .2, 0x3a3432, { seg: 10 }); b.cyl(.24, .04, .6, .8, .2, lamp(0xff7a20), { seg: 8 }); b.box(1.4, .08, .3, 1.9, .4, -.5, WOOD); for (const s of [-1, 1]) b.box(.08, .4, .3, 1.9 + s * .6, .2, -.5, WOOD); });
  P(b, 3.2, 3.2, 0, () => bagRing(b, .8, -.3, HP + .5, 4)); P(b, -3.5, 3.5, 0, () => tires(b, 3)); P(b, 3.6, .2, 0, () => tires(b, 2)); P(b, -3.6, -.2, 0, () => flag(b, 4.4, 1.2)); P(b, .9, -3.6, 0, () => { b.box(.9, 1.9, .9, 0, .95, 0, 0x6a5a48); corr(b, 1.2, 1.2, 0, 1.98, 0, RUST, { rx: .15 }); });
  b.meta.h = 3.2;
};
FACTORY.ashfall = b => {
  const W = 9.0, D = 6.2, cx = -.6, cz = -2.3, cols = [RUST, TIN, 0x7d8a6e, 0x8a5a3a, 0x6f7f8c, 't', RUST, TIN];
  P(b, cx, cz, 0, () => {
    /* mud-brick walls, pole frame, patchwork roof */
    for (const s of [-1, 1]) b.at(s * (W / 2 - .2), 0, 0, HP, () => mudwall(b, D, 2.9, .4)); b.at(0, 0, -D / 2 + .2, 0, () => mudwall(b, W, 2.9, .4)); b.box(W - .4, .04, D - .4, 0, .03, 0, 0x3a3632, { rough: 1 });
    for (let i = 0; i < 4; i++) { const x = -W / 2 + .5 + i * (W - 1) / 3; b.cyl(.09, 3.0, x, 1.5, D / 2 - .1, WOOD, { seg: 6 }); b.cyl(.09, 3.9, x, 1.95, 0, WOOD, { seg: 6 }); rod(b, [x, 3.0, D / 2 - .1], [x, 3.9, 0], .07, WOOD, 5); rod(b, [x, 3.9, 0], [x, 2.95, -D / 2 + .3], .07, WOOD, 5); } b.cyl(.08, W, 0, 3.0, D / 2 - .1, WOOD, { rz: HP, seg: 6 }); b.cyl(.08, W, 0, 3.92, 0, WOOD, { rz: HP, seg: 6 });
    const ang = Math.atan2(.95, D / 2), sl = Math.hypot(.95, D / 2) + .3; for (const s of [-1, 1]) for (let i = 0; i < 4; i++) { if (s > 0 && i === 2) { for (let k = 0; k < 3; k++) b.cyl(.04, W / 4, -W * .375 + i * W / 4, 3.8 - k * .28, .5 + k * .95, WOOD, { rz: HP, seg: 4 }); continue; } const k = (i * 3 + (s > 0 ? 0 : 5)) % 8, j = ((i * 7 + (s > 0 ? 1 : 3)) % 5 - 2) * .05; corr(b, W / 4 + .12, sl + j * 2, -W * .375 + i * W / 4, 4.02 + j - Math.sin(ang) * sl / 2, s * Math.cos(ang) * sl / 2, cols[k], { rx: s * ang, ry: j * .3 }); }
    b.at(-2.2, 0, 0, 0, () => { const [y, z, rx] = onRoof(D, 3.05, .95, 1.6, -1); sheet(b, 1.8, 1.6, (u, v) => .03 * Math.sin(u * 5 + v * 3), TARP, { rx, nx: 4, nz: 3 }); }); b.torus(.3, .13, 1.4, 3.75, -1.2, 'k', { rx: HP + ang, seg: 10 }); b.torus(.3, .13, -3.2, 3.65, 1.5, 'k', { rx: HP - ang, seg: 10 });
    b.box(W - .2, .5, .05, 0, 2.7, D / 2 - .02, 't', { rough: .9 });
    /* work inside the open front */
    b.at(-2.4, 0, .6, 0, () => { b.box(1.5, .2, 3.4, 0, .75, 0, 'm'); for (const s of [-1, 1]) for (const z of [-1.2, 1.2]) { b.box(.3, .65, .3, s * .5, .33, z, CIND); tyre(b, s * .85, .75, z, .36, .26); } rb(b, 1.5, .8, 1.3, 0, 1.25, .7, 0x8a8f8c, .12); b.box(1.3, .3, .04, 0, 1.4, 1.36, 'k'); });
    b.at(2.6, 0, -2.2, 0, () => { b.box(2.6, .1, .8, 0, .9, 0, WOOD); for (const s of [-1, 1]) b.box(.1, .9, .7, s * 1.2, .45, 0, WOOD); b.box(.4, .3, .3, -.8, 1.1, 0, 'm'); b.box(.5, .24, .3, .5, 1.05, 0, RED); b.box(.12, .12, .12, 0, 2.6, .2, lamp(0xffd890)); });
    for (const x of [.6, .95]) { b.lathe([[.11, 0], [.11, 1.1], [.05, 1.25], [.05, 1.35]], x, 0, 2.6, x > .7 ? 0x3f5a72 : 0x8a8f3a, { axis: 'y', seg: 8, metal: .5 }); }
  });
  /* yard: hoist with engine, stripped wreck, tyres, scrap */
  P(b, -3.3, 3.2, .2, () => { for (const s of [-1, 1]) { for (const z of [-.7, .7]) bar(b, [s * 1.0, 0, z], [s * .9, 2.7, 0], .1, .1, WOOD); } b.cyl(.07, 2.2, 0, 2.72, 0, 'm', { rz: HP, seg: 6 }); b.box(.2, .26, .2, 0, 2.5, 0, 'm'); rod(b, [0, 2.4, 0], [0, 1.6, 0], .015, 'k', 3); rb(b, .6, .55, .8, 0, 1.25, 0, 0x4a4d50, .1, { metal: .6 }); b.box(.5, .12, .7, 0, 1.56, 0, 0x6a6e72); b.cyl(.2, .16, 0, 1.2, .46, 'm', { rx: HP, seg: 8 }); });
  P(b, 1.0, 3.3, -.35, () => { husk(b, 0x8a6a4a); b.box(1.3, .05, .9, 0, 1.3, 1.5, 0x8a6a4a, { rx: -.9 }); }); P(b, 4.6, 1.6, 0, () => tires(b, 6, .4)); P(b, 5.2, 2.5, 0, () => tires(b, 4, .4)); P(b, 4.3, 2.6, 0, () => tires(b, 3, .4)); b.torus(.4, .17, 3.6, G + .5, 1.3, 'k', { rz: .3, ry: .4, seg: 10 });
  P(b, -4.6, 4.6, 0, () => scrap(b, 1.1, 18, 5)); P(b, 4.8, 4.6, 0, () => { drum(b, 0, 0, RUST); drum(b, .64, .1, 0x3a5a7a); drum(b, .3, .64, RUST); drum(b, -.5, .5, OLV); }); P(b, 5.0, -3.2, 0, () => container(b, 0x6a4a3a, 3.6)); b.box(1.3, .04, 1.8, 5.0, G + 1.6, -3.4, TARP); P(b, 3.0, 5.0, HP, () => crates(b, 3, 1));
  P(b, -5.3, 1.6, 0, () => { b.cyl(.05, 4.4, 0, 2.2, 0, WOOD, { seg: 5 }); b.box(.3, .16, .2, .1, 4.3, .1, 'd'); b.box(.2, .02, .14, .1, 4.2, .12, lamp(0xfff0c8)); }); pennants(b, [-5.3, G + 4.2, 1.6], [-4.9, G + 3.2, .7], 4);
  b.meta.h = 5;
};
TECH.ashfall = b => {
  /* mud-brick workshop: tin roof, solar panels, tracking antenna */
  P(b, -1.3, -1.8, 0, () => {
    adobe(b, 4.6, 2.2, 3.4, MUD, { par: 0, vigas: 6 }); corr(b, 5.0, 3.9, 0, 2.38, 0, TIN, { rx: .09 }); b.at(-.9, 0, 1.7, 0, () => roll(b, 1.7, 1.6, { open: .5, col: 0x6f7f8c, frame: WOOD })); b.box(.6, .5, .08, 1.3, 1.4, 1.68, 'k'); b.box(2.2, .5, .05, 1.0, 1.95 + .0, 1.75, 't', { rough: .9 });
    for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { b.box(.9, .05, 1.2, 1.0 + i * .98, 2.62 - (.5 + j * 1.3 - 1.1) * .09, -1.1 + .5 + j * 1.3 - .5, [0x16264a, 0, 0, .8, 0, .15], { rx: .09 }); b.box(.94, .03, 1.24, 1.0 + i * .98, 2.6 - (.5 + j * 1.3 - 1.1) * .09, -1.1 + j * 1.3, GALV, { rx: .09 }); }
    b.box(.5, .04, .5, -1.9, 2.52, 1.0, 0xd0d4d8, { rx: .5 }); b.cyl(.03, .2, -1.9, 2.42, .9, 'm', { seg: 4 }); b.torus(.3, .13, -1.6, 2.6, -1.4, 'k', { rx: HP - .09, seg: 10 });
  });
  b.part('radar', [-1.5, G + 2.5, -2.6]); b.at(-1.5, G + 2.5, -2.6, 0, () => { b.cyl(.05, 1.3, 0, .65, 0, GALV, { seg: 5 }); b.box(.24, .24, .24, 0, 1.3, 0, 'm'); b.box(1.5, .05, .05, 0, 1.5, 0, 'm'); b.at(.6, 1.5, .1, [-.5, 0, 0], () => { b.lathe([[.001, -.02], [.25, .02], [.48, .14], [.5, .18], [.46, .18], [.25, .06], [.001, .02]], 0, 0, 0, GALV, { seg: 12 }); rod(b, [0, 0, 0], [0, 0, .42], .015, 'm', 3); }); b.at(-.6, 1.5, 0, [-.3, 0, 0], () => { b.box(.03, .03, 1.3, 0, 0, .3, 'm'); for (let k = 0; k < 6; k++) b.box(.6 - k * .06, .02, .02, 0, 0, -.25 + k * .22, 'm'); }); }); b.part('body');
  P(b, -3.6, -.5, 0, () => { b.cyl(.05, 5.6, 0, 2.8, 0, WOOD, { seg: 5 }); b.cyl(.02, 1.2, 0, 6.2, 0, 'w', { seg: 4 }); for (const y of [4.6, 5.2]) { b.box(.03, .03, 1.0, 0, y, .3, 'm'); for (let k = 0; k < 4; k++) b.box(.5 - k * .07, .02, .02, 0, y, -.1 + k * .26, 'm'); } for (const q of [[0, 1.6], [1.2, -.9]]) rod(b, [0, 4.4, 0], [q[0], 0, q[1]], .01, 'k', 3); b.box(.04, .3, .5, 0, 5.75, -.28, 't'); });
  /* drone bench under an awning, launch rail */
  P(b, 2.55, -1.2, 0, () => { tarp(b, 2.6, 3.4, 2.3, 2.0); b.box(1.9, .08, 2.6, 0, .9, 0, WOOD); for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.1, .9, .1, sx * .85, .45, sz * 1.2, WOOD); quad(b, -.3, .94, -.8); quad(b, .3, .94, 0, 1.1); quad(b, -.3, .94, .8, .2); b.box(.4, .26, .3, .5, 1.07, -.9, OLV); b.box(.34, .02, .24, .5, .95, .9, 'm'); b.box(.34, .22, .02, .5, 1.06, .78, [0x8fd0ff, 0, 0, 0, .5, .2], { rx: -.2 }); });
  P(b, 2.3, 2.5, .25, () => { const a = .42, L = 3.0; b.at(0, .35, -1.3, [-a, 0, 0], () => { for (const s of [-1, 1]) b.box(.07, .1, L, s * .28, 0, L / 2, GALV, { metal: .6 }); for (let k = 0; k < 6; k++) b.box(.6, .05, .06, 0, -.02, .25 + k * .5, GALV); b.at(0, .14, .9, 0, () => { b.extUp([[0, .95], [.12, .5], [1.05, -.6], [1.05, -.8], [-1.05, -.8], [-1.05, -.6], [-.12, .5]], .07, 0, .1, 0, 0xc8c4b4, { bevel: .02 }); b.lathe([[.001, -.95], [.12, -.85], [.17, -.3], [.17, .5], [.1, 1.0], [.001, 1.15]], 0, .16, 0, 0xc8c4b4, { seg: 10 }); for (const s of [-1, 1]) b.box(.03, .4, .3, s * 1.04, .22, -.68, 't'); b.box(.6, .02, .04, 0, .16, -.98, 'k'); b.cyl(.09, .14, 0, .16, 1.12, 0x3a3432, { rx: HP, seg: 8 }); }); }); for (const s of [-1, 1]) { rod(b, [s * .28, 0, .9], [s * .28, 1.2, .9], .04, GALV, 4); rod(b, [s * .5, 0, -1.4], [s * .28, .35, -1.3], .04, GALV, 4); rod(b, [s * .6, 0, .4], [s * .28, 1.2, .9], .03, GALV, 4); } });
  P(b, -3.0, 2.6, .3, () => genset(b, OLV)); P(b, -1.2, 3.0, 0, () => { b.at(0, 0, 0, .2, () => crates(b, 2)); quad(b, -.5, .8, 0, .9); }); P(b, .5, 1.9, 0, () => tires(b, 2)); P(b, -2.0, 1.4, 0, () => { for (let i = 0; i < 3; i++) b.box(.2, .5, .36, i * .26, .25, 0, i % 2 ? RED : OLV); });
  b.meta.h = 4.5;
};
const nest = (b, S) => { for (let i = 0; i < 6; i++) b.box(.44, .06, 2.5 - Math.abs(i - 2.5) * .3, -1.15 + i * .46, G + .03, 0, i % 2 ? WOOD : 0x7a6044, { ry: (i % 3 - 1) * .02 }); };
TURRET.ashfall = (b, S) => {
  /* sandbagged pit with a twin heavy machine gun */
  P(b, 0, 0, 0, () => bagRing(b, 1.62, -PI + .5, PI - .5, 5)); nest(b, S); P(b, 0, -1.6, 0, () => { for (const s of [-1, 1]) b.cyl(.05, 1.5, s * .75, .75, -.1, WOOD, { seg: 4 }); corr(b, 1.9, 1.3, 0, 1.5, -.3, RUST, { rx: -.2 }); b.at(0, 1.5, -.3, 0, () => bagWall(b, 1.6, 1)); });
  P(b, -1.0, -.9, .4, () => { b.box(.7, .3, .4, 0, .15, 0, OLV); b.box(.7, .3, .4, .1, .45, .05, 0x56624a, { ry: .2 }); }); P(b, 1.0, -1.0, 0, () => { b.box(.3, .3, .5, 0, .15, 0, 0x4a5a3a); b.box(.3, .3, .5, .34, .15, .1, 0x4a5a3a); }); P(b, 1.85, 1.75, 0, () => flag(b, 2.6, .8)); b.torus(.27, .12, -1.55, G + .13, 1.55, 'k', { rx: HP, seg: 10 });
  b.part('turret', [0, .2, 0]); b.cyl(.42, .08, 0, .2, 0, 'd', { seg: 10 }); for (let k = 0; k < 3; k++) rod(b, [0, .6, 0], [Math.sin(k * TAU / 3) * .75, .14, Math.cos(k * TAU / 3 + PI) * .75], .04, 'd', 5); b.cyl(.08, .7, 0, .55, 0, 'd', { seg: 8 }); b.box(.5, .1, .3, 0, .78, 0, 'm'); for (const s of [-1, 1]) b.box(.06, .3, .3, s * .28, .86, 0, 'm');
  b.box(.34, .06, .34, 0, .52, -.72, 'k'); rod(b, [0, .5, -.7], [0, .5, -.1], .04, 'd', 5); b.at(0, 0, -.72, 0, () => gunner(b));
  b.part('barrel', [0, .9, 0], 'turret'); b.box(.6, .08, .5, 0, .86, -.05, 'm'); for (const s of [-1, 1]) { b.box(.11, .15, .8, s * .18, .92, -.05, 'm'); b.lathe([[.036, 0], [.036, .3], [.056, .32], [.056, .8], [.034, .82], [.03, 1.5], [.062, 1.54], [.07, 1.72], [.03, 1.72]], s * .18, .92, .33, 'k', { seg: 8, metal: .7, rough: .45 }); for (let k = 0; k < 5; k++) b.cyl(.062, .02, s * .18, .92, .72 + k * .09, 'm', { rx: HP, seg: 8 }); b.box(.22, .28, .34, s * .46, .86, .02, 0x4a5a3a); b.box(.1, .03, .1, s * .3, .96, .05, 0xb89a4a); rod(b, [s * .18, .92, -.45], [s * .2, 1.0, -.62], .02, 'k', 4); }
  b.torus(.11, .012, 0, 1.2, .25, 'm', { seg: 10 }); b.cyl(.012, .26, 0, 1.06, .25, 'm', { seg: 3 }); b.meta.muzzle = [.18, .92, 2.08]; b.meta.muzzle2 = [-.18, .92, 2.08]; b.meta.recoil = .08; b.meta.h = 2.4;
};
AA.ashfall = (b, S) => {
  /* earth-bermed pit with a quad anti-aircraft gun */
  b.lathe([[1.12, 0], [1.22, .45], [1.42, .68], [1.62, .6], [1.92, 0]], 0, G, 0, 0x8c7654, { axis: 'y', seg: 16, rough: 1, crease: 1 }); b.cyl(1.2, .04, 0, G + .02, 0, 0x6a5a44, { seg: 16 }); P(b, 0, 0, 0, () => bagRing(b, 1.42, .5, PI - .3, 1, .62)); P(b, 0, 0, 0, () => bagRing(b, 1.42, PI + .4, TAU - .2, 1, .62));
  for (const a of [.78, 3.93]) b.torus(.3, .13, Math.sin(a) * 1.8, G + .22, Math.cos(a) * 1.8, 'k', { rx: 1.1, ry: a, seg: 10 }); P(b, -1.75, 1.8, 0, () => flag(b, 2.8, .8)); P(b, 1.36, -1.36, .78, () => { b.box(.7, .3, .4, 0, .75, 0, OLV); b.box(.6, .26, .36, 0, 1.03, 0, 0x56624a, { ry: .3 }); });
  b.part('turret', [0, .2, 0]); for (const r of [0, HP]) b.box(2.0, .1, .16, 0, .22, 0, 'd', { ry: r + .78 }); for (let k = 0; k < 4; k++) b.cyl(.12, .06, Math.sin(k * HP + .78) * .98, .16, Math.cos(k * HP + .78) * .98, 'm', { seg: 8 }); b.lathe([[.001, 0], [.5, 0], [.5, .1], [.3, .18], [.001, .18]], 0, .26, 0, 'd', { axis: 'y', seg: 12 });
  for (const s of [-1, 1]) { b.ext([[-.4, .42], [.35, .42], [.12, 1.14], [-.12, 1.14]], .06, s * .34, 0, 0, 'd', { bevel: 0 }); b.box(.3, .05, .3, s * .62, .55, -.5, 'k'); b.box(.3, .34, .05, s * .62, .74, -.66, 'k'); rod(b, [s * .62, .52, -.5], [s * .3, .4, -.2], .03, 'd', 4); }
  b.at(-.62, .05, -.5, 0, () => gunner(b)); b.box(.5, .04, .4, 0, 1.3, -.1, 't'); b.box(.12, .2, .16, 0, 1.2, -.1, 'm');
  b.part('barrel', [0, 1.0, 0], 'turret'); b.box(.7, .12, .7, 0, 1.0, -.1, 'm'); b.cyl(.06, .8, 0, 1.0, 0, 'm', { rz: HP, seg: 6 });
  for (const s of [-1, 1]) { for (const dy of [-.12, .12]) { b.box(.1, .14, .7, s * .22, 1.0 + dy, -.1, 'm'); b.lathe([[.04, 0], [.04, 1.6], [.03, 1.62], [.03, 1.95], [.05, 1.98], [.085, 2.2], [.04, 2.2]], s * .22, 1.0 + dy, .2, 'k', { seg: 8, metal: .7, rough: .45 }); } b.box(.24, .42, .36, s * .5, 1.0, -.02, 0x4a5a3a); b.box(.2, .04, .3, s * .5, 1.23, -.02, 't'); b.box(.14, .05, .1, s * .34, 1.1, .05, 0xb89a4a); b.cyl(.05, .5, s * .12, .78, .2, 'm', { rx: HP * .6, seg: 6 }); }
  b.torus(.14, .012, 0, 1.36, .3, 'm', { seg: 10 }); b.cyl(.012, .22, 0, 1.24, .3, 'm', { seg: 3 });
  b.meta.muzzle = [.22, 1.0, 2.4]; b.meta.muzzle2 = [-.22, 1.0, 2.4]; b.meta.elev = .5; b.meta.recoil = .08; b.meta.h = 2.6;
};
function derrick(b, S) {
  /* beam pumping unit: skid, samson post, walking beam with horsehead, cranks and gear reducer, wellhead, stock tank */
  const Y = 0xc9a646, OX = 0x8a3a2a, GR = 0x4a4d50, T = .25; b.box(S * 1.2, .3, S * 1.2, 0, .1, 0, CONC2, { rough: .95 });
  for (const s of [-1, 1]) { b.box(.16, .2, 4.3, s * .55, T + .1, -.1, GR, { metal: .5 }); for (const z of [.5, -.45]) bar(b, [s * .52, T + .2, z], [s * .14, 3.22, z * .1], .1, .1, OX); bar(b, [s * .5, T + .9, .42], [s * .2, T + 2.2, -.22], .05, .05, OX); }
  for (const z of [-1.9, -.5, .6, 1.8]) b.box(1.26, .12, .16, 0, T + .06, z, GR, { metal: .5 }); for (const y of [1.2, 2.2]) { b.box(.9 - y * .2, .07, .07, 0, T + y, .44 - y * .14, OX); b.box(.9 - y * .2, .07, .07, 0, T + y, -.4 + y * .12, OX); } b.box(.5, .16, .4, 0, 3.26, 0, GR); b.cyl(.1, .6, 0, 3.4, 0, 'm', { rz: HP, seg: 8 }); b.at(0, T, -.5, PI, () => ladder(b, 2.9, .3));
  b.part('beam', [0, 3.4, 0]); b.box(.14, .34, 4.1, 0, 3.52, -.2, Y, { metal: .4 }); for (const y of [3.35, 3.69]) b.box(.3, .05, 4.1, 0, y, -.2, Y, { metal: .4 }); b.box(.34, .2, .4, 0, 3.4, 0, GR);
  b.ext([[1.5, 2.5], [2.0, 2.45], [2.2, 2.75], [2.3, 3.2], [2.3, 3.7], [2.18, 4.1], [1.85, 4.35], [1.5, 3.9]], .32, 0, 0, 0, Y, { bevel: .03, metal: .4 }); for (const s of [-1, 1]) rod(b, [s * .1, 4.1, 2.26], [s * .1, 1.75, 2.32], .012, 'k', 3); b.box(.36, .08, .1, 0, 1.72, 2.32, 'm');
  b.box(.96, .18, .22, 0, 3.24, -2.0, GR); for (const s of [-1, 1]) rod(b, [s * .44, 3.2, -2.0], [s * .44, 1.7, -1.85], .045, GR, 5);
  b.part('body'); b.box(1.0, .3, 1.3, 0, T + .35, -1.6, GR); rb(b, .76, .8, 1.0, 0, T + .95, -1.6, 0x56705e, .1, { metal: .4 }); b.cyl(.09, 1.4, 0, T + 1.0, -1.6, 'm', { rz: HP, seg: 8 });
  for (const s of [-1, 1]) { b.box(.1, .22, 1.3, s * .58, T + 1.0, -1.5, OX, { rx: .5 }); b.lathe([[.001, -.09], [.5, -.09], [.5, .09], [.001, .09]], s * .6, T + .82, -1.12, OX, { axis: 'x', seg: 10 }); b.cyl(.07, .14, s * .68, T + 1.3, -2.0, 'm', { rz: HP, seg: 6 }); }
  rail(b, [[.95, T, -.7], [.95, T, -2.3], [-.95, T, -2.3], [-.95, T, -.7]], 1.1, Y); rb(b, .46, .46, .6, -.5, T + .5, -2.05, 0x3a5a7a, .08); b.box(.08, .7, .9, -.82, T + .7, -1.85, Y);
  /* wellhead and flowline */
  b.cyl(.17, .5, 0, T + .25, 2.32, GR, { seg: 8 }); b.cyl(.22, .06, 0, T + .5, 2.32, 'm', { seg: 8 }); b.cyl(.09, .4, 0, T + .7, 2.32, OX, { seg: 6 }); b.cyl(.1, .5, 0, T + .62, 2.32, OX, { rz: HP, seg: 6 }); b.torus(.1, .02, .3, T + .62, 2.32, RED, { ry: HP, seg: 8 }); b.cyl(.022, 1.2, 0, T + 1.3, 2.32, 's', { seg: 5 }); b.cyl(.06, .14, 0, T + .95, 2.32, 'm', { seg: 6 });
  b.tube([[-.25, T + .62, 2.32], [-.9, T + .3, 2.2], [-1.5, T + .12, 1.2], [-1.75, T + .12, -.4], [-1.75, T + .3, -.9]], .05, OX, { seg: 5 });
  b.at(-1.72, T, -1.45, 0, () => { b.lathe([[.001, -.75], [.3, -.6], [.34, -.4], [.34, .4], [.3, .6], [.001, .75]], 0, .56, 0, 0xb8bcc0, { seg: 10, metal: .5, rough: .4 }); for (const z of [-.4, .4]) b.box(.5, .24, .1, 0, .12, z, GR); b.cyl(.36, .12, 0, .56, 0, 't', { rx: HP, seg: 10 }); });
  b.at(1.68, T, -1.35, 0, () => tank(b, .66, 1.75, 0xb8bcc0)); b.tube([[1.68, T + .2, -.7], [1.6, T + .12, .2], [1.0, T + .12, 1.6], [.25, T + .62, 2.32]], .045, 0xb8bcc0, { seg: 5 });
  b.at(1.8, T, 1.6, -.6, () => { b.cyl(.04, 1.3, 0, .65, 0, GALV, { seg: 5 }); b.box(.5, .6, .2, 0, 1.3, 0, 0x9a9d98); b.box(.1, .1, .04, .1, 1.4, .11, lamp(0x60ff90)); });
  b.at(-S * .5, .2, S * .5, 0, () => flag(b, 4)); b.meta.h = 4.6;
}

/* ---------- coalition: drop zone, comms relay ---------- */
/* cloth collapsed on the ground: round outline, hf(u, v) gives the folds */
function heap(b, rx, rz, hf, col, o = {}) {
  const n = o.n || 8, st = [];
  for (let k = 0; k <= n; k++) { const u = (k / n * 2 - 1) * .96, hw = rz * Math.sqrt(1 - u * u) * (1 + .12 * Math.sin(k * 2.1)), t = [], q = []; for (let i = 0; i <= 6; i++) { const v = i / 6 * 2 - 1; t.push([v * hw, .03 + hf(u, v) * (1 - u * u) * (1 - v * v)]); q.push([v * hw, 0]); } st.push({ at: u * rx, pts: t.concat(q.reverse()) }); }
  b.loft(st, 0, 0, 0, col, { axis: 'x', rough: 1, crease: 1.3, ...o });
}
const sstp = (a, lo, hi) => { const t = Math.min(1, Math.max(0, (hi - a) / (hi - lo))); return t * t * (3 - 2 * t); };
function dropzone(b) {
  /* marked pad: circled X, orange corner panels, beacons */
  const px = .55, pz = .85, y = G + .06;
  b.box(5.3, .05, 5.3, px, G + .025, pz, PADC, { rough: 1 }); b.lathe([[1.72, 0], [1.98, 0], [1.98, .02], [1.72, .02]], px, G + .045, pz, WHT, { axis: 'y', seg: 28 });
  for (const r of [-1, 1]) b.box(3.2, .02, .32, px, y, pz, 't', { ry: r * PI / 4, rough: .8, bevel: 0 });
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) { const cx = px + sx * 2.42, cz = pz + sz * 2.42; b.box(1.0, .025, .28, cx - sx * .36, y, cz, ORG, { bevel: 0 }); b.box(.28, .025, 1.0, cx, y, cz - sz * .36, ORG, { bevel: 0 }); b.box(.1, .14, .1, cx + sx * .1, G + .1, cz + sz * .1, lamp(0xffb040)); }
  for (let i = 0; i < 3; i++) b.box(.28, .025, .8, px - .9 + i * .9, y, pz - 2.42, ORG, { bevel: 0 });
  /* control hut */
  block(b, 2.3, 1.95, 1.5, -2.55, G, -2.95, TANW, { par: .12 }); b.box(2.36, .3, 1.56, -2.55, G + .15, -2.95, TAND); b.box(2.32, .22, .05, -2.55, G + 1.76, -2.19, 't');
  P(b, -2.05, -2.2, 0, () => { mdoor(b, .7, 1.55); b.box(1.0, .06, .5, 0, 1.72, .26, 'd'); }); P(b, -3.05, -2.2, 0, () => wins(b, .8, 1, 1.2, { w: .55, h: .5, lit: 1 }));
  b.at(-3.05, G + 2.0, -3.1, 0, () => ac(b, .8)); whip(b, -1.65, G + 2.0, -3.45, 2.0); whip(b, -1.65, G + 2.0, -2.5, 1.4); b.at(-2.25, G + 2.0, -3.15, .6, () => dish(b, .36, .8));
  /* delivered loads: two pallets and a top tier under a cargo net, two in the open */
  [[-.55, 0, TAND, .9], [.6, 0, OLV, .9], [1.8, .06, 0xcfd2d0, .7], [2.95, -.05, TAND, 1.0]].forEach(q => P(b, q[0], -2.95, q[1], () => pallet(b, q[2], q[3]))); b.at(.05, G + 1.02, -2.95, .1, () => pallet(b, TAND, .66));
  b.at(.03, G, -2.95, 0, () => sheet(b, 3.1, 2.0, (u, v) => { const x = Math.abs(u * 1.55), z = Math.abs(v); return .05 + 1.07 * sstp(x, 1.25, 1.52) * sstp(z, .68, .97) + .84 * sstp(x, .7, .98) * sstp(z, .62, .86) + .02 * Math.sin(u * 9 + v * 7); }, OLV, { surf: 'fabric', nx: 12, nz: 8, jag: .02 }));
  P(b, -3.05, -.75, .25, () => forklift(b));
  /* a recovered bundle with its canopy heaped beside it */
  P(b, -3.05, 1.35, .12, () => { b.box(1.15, .2, 1.15, 0, .1, 0, 0xb09a6a, { rough: 1 }); b.at(0, .14, 0, 0, () => pallet(b, OLV, .7)); });
  P(b, -3.0, 2.95, 0, () => { heap(b, .78, 1.0, (u, v) => .34 + .22 * Math.sin(u * 5 + 1) * Math.cos(v * 4), 0x8a9070, { ry: .3 }); b.at(.25, 0, -.2, 0, () => heap(b, .5, .75, (u, v) => .5 + .2 * Math.cos(u * 6) * Math.sin(v * 5 + 1), 0x7c8466, { ry: 1.2 })); b.at(-.3, 0, .25, 0, () => heap(b, .4, .55, (u, v) => .42 + .12 * Math.sin(u * 7 + v * 3), 't', { ry: 2.2, n: 6 })); for (const s of [-.4, 0, .4]) rod(b, [s, .9, -1.3], [s * 1.4, .22, -.55], .008, 0xd8d8d0, 3); });
  /* windsock, floodlight, fuel */
  P(b, 3.55, 3.55, 0, () => { b.box(.3, .16, .3, 0, .08, 0, CONC2); b.cyl(.04, 3.3, 0, 1.65, 0, 'm', { seg: 4 }); b.at(0, 3.3, 0, [.32, -2.2, 0], () => { b.torus(.24, .02, 0, 0, .04, 'm', { seg: 8 }); b.lathe([[.24, 0], [.2, .4], [.16, .8], [.12, 1.2]], 0, 0, .05, ORG, { seg: 8 }); for (const k of [.3, .9]) b.cyl(.2 - k * .08, .22, 0, 0, .05 + k, 'w', { rx: HP, seg: 8 }); }); });
  P(b, 3.6, -3.55, -2.2, () => light(b, 3.4)); P(b, -3.6, -1.9, 0, () => { drum(b, 0, 0, RED); drum(b, .1, .64, 0x3a5a7a); }); P(b, 3.55, -1.4, HP, () => jersey(b, 1.5));
  b.meta.pad = [px, G + .05, pz]; b.meta.flat = true; b.meta.h = 2.6;
}
function relay(b) {
  const mx = -.6, mz = -.5, H = 15, RW = 0xb8402e;
  /* guyed triangular lattice mast in obstruction bands */
  P(b, mx, mz, 0, () => {
    b.box(.9, .3, .9, 0, .15, 0, CONC2); const w = .27, c = [0, 1, 2].map(k => [Math.sin(k * TAU / 3) * w, Math.cos(k * TAU / 3) * w]), n = 20, u = (H - .3) / n;
    for (let j = 0; j < 5; j++) for (const p of c) rod(b, [p[0], .3 + j * 4 * u, p[1]], [p[0], .3 + (j + 1) * 4 * u, p[1]], .04, j % 2 ? WHT : RW, 4);
    for (let i = 0; i < n; i++) { const y0 = .3 + i * u, y1 = y0 + u, col = Math.floor(i / 4) % 2 ? WHT : RW; for (let k = 0; k < 3; k++) { const p = c[k], q = c[(k + 1) % 3], f = (i + k) % 2; rod(b, [p[0], y1, p[1]], [q[0], y1, q[1]], .02, col, 3); rod(b, f ? [p[0], y0, p[1]] : [q[0], y0, q[1]], f ? [q[0], y1, q[1]] : [p[0], y1, p[1]], .02, col, 3); } }
    /* microwave drums, sector panels, top light */
    [[9.4, .5, .5], [10.9, 2.5, .42], [7.9, -1.3, .42], [12.2, -.6, .3]].forEach(([y, a, r]) => b.at(0, y, 0, a, () => { b.box(.1, .1, .5, 0, 0, .36, 'm'); b.cyl(r, .28, 0, 0, .68, 'w', { rx: HP, seg: 12 }); b.cyl(r * .92, .04, 0, 0, .83, 0xd0d3d6, { rx: HP, seg: 12 }); }));
    for (const [y, a0] of [[13.5, .5], [11.6, 1.55]]) for (let k = 0; k < 3; k++) b.at(0, y, 0, a0 + k * TAU / 3, () => { b.box(.2, 1.3, .1, 0, 0, .52, 'w'); for (const d of [-.4, .4]) b.box(.05, .05, .36, 0, d, .32, 'm'); });
    b.box(.5, .06, .5, 0, H, 0, 'm'); b.cyl(.02, 1.5, 0, H + .75, 0, 'k', { seg: 3 }); b.box(.12, .14, .12, 0, H + .12, .14, lamp(0xff3020)); for (const p of c) b.box(.1, .1, .1, p[0] * 1.3, 7.6, p[1] * 1.3, lamp(0xff3020)); for (const s of [-1, 1]) b.cyl(.03, 1.1, s * .3, H + .5, -.1, 'w', { seg: 4 });
    for (let k = 0; k < 3; k++) { const a = .6 + k * TAU / 3, x = Math.sin(a) * 1.85, z = Math.cos(a) * 1.85; for (const t of [.58, .94]) rod(b, [0, H * t, 0], [x, .1, z], .009, 0x4a4e52, 3); b.box(.26, .2, .26, x, .1, z, CONC2); }
  });
  /* equipment shelter, cable bridge to the mast */
  P(b, 1.55, -1.5, 0, () => {
    b.box(2.5, .2, 1.7, 0, .1, 0, CONC2); rb(b, 2.4, 1.7, 1.6, 0, 1.05, 0, TANW, .07, { metal: .3, rough: .6 }); b.box(2.44, .2, .04, 0, 1.6, .8, 't'); for (const x of [-.6, .6]) b.box(.04, 1.6, 1.62, x, 1.05, 0, TAND);
    b.at(.55, .2, .8, 0, () => mdoor(b, .7, 1.4, TAND)); b.box(.3, .1, .1, .55, 1.78, .85, lamp(0xfff0c8)); for (const x of [-.55, .5]) b.at(x, 1.92, -.25, 0, () => ac(b, .8)); b.box(.5, .5, .2, -.75, 1.0, .9, 0x9a9d98); whip(b, 1.05, 1.9, .55, 1.6);
    b.box(.34, .05, 1.0, -1.1, 2.05, .9, GALV, { ry: -.95 });
  });
  for (const t of [.25, .75]) b.box(.06, 2.1, .06, .3 + (mx + .2 - .3) * t, G + 1.05, -1.0 + (mz + .2 + 1.0) * t, GALV); bar(b, [.35, G + 2.12, -1.0], [mx + .15, G + 2.12, mz + .15], .3, .05, 's'); for (const d of [-.07, .07]) rod(b, [.35 + d, G + 2.17, -1.0 + d], [mx + .15, G + 2.17, mz + .15 + d], .025, 'k', 3);
  /* tracking dish */
  b.box(1.5, .2, 1.5, 1.75, G + .1, 1.55, CONC2); b.part('radar', [1.75, G + .2, 1.55]); b.at(1.75, G + .2, 1.55, 0, () => dish(b, 1.0, .72)); b.part('body');
  /* blast walls, power */
  P(b, .1, -2.72, 0, () => twall(b, 5.4, 2.2)); P(b, -2.72, -.4, HP, () => twall(b, 4.0, 2.2)); P(b, -1.6, 2.0, HP, () => genset(b)); b.tube([[-.7, G + .06, 1.8], [-.4, G + .06, 1.0], [-.5, G + .06, .2], [mx, G + .3, mz + .4]], .04, 'k', { seg: 4 }); P(b, -1.5, 2.78, 0, () => jersey(b, 2.6)); P(b, 2.75, -.1, 0, () => { drum(b, 0, 0, OLV); });
  b.meta.h = 15;
}

/* ---------- meridian: heavy industry, cyber hub, pillbox, robotics bay ---------- */
function stack(b, r, h, col = MCON) {
  b.lathe([[r, 0], [r * .95, h * .12], [r * .62, h], [r * .62 - .08, h], [r * .62 - .08, h - .5]], 0, 0, 0, col, { axis: 'y', seg: 12, rough: .92, crease: 1 }); b.cyl(r * .62 - .08, .02, 0, h - .35, 0, 'k', { seg: 12 });
  for (let i = 0; i < 4; i++) { const t = .97 - i * .06; b.cyl(r * (1 - .38 * t) + .014, h * .06, 0, h * t - h * .03, 0, i % 2 ? WHT : RED, { seg: 12, rt: .985 }); }
  bar(b, [0, .3, r + .05], [0, h - .5, r * .64 + .05], .14, .03, 'm'); b.cyl(r * .74 + .14, .05, 0, h * .7, 0, 'm', { seg: 12 }); b.cyl(.015, 1.0, r * .5, h + .4, 0, 'm', { seg: 3 });
}
/* bare tank hull in primer, nose toward +z */
function hullSec(b, col = PRIM) {
  b.ext([[-1.35, .12], [1.0, .12], [1.45, .5], [.85, .78], [-1.35, .78]], 1.5, 0, 0, 0, col, { bevel: .03, metal: .5, rough: .6 }); b.cyl(.48, .03, 0, .79, -.15, 'k', { seg: 12 }); b.box(.7, .03, .6, 0, .79, -.95, 'k');
  for (const s of [-1, 1]) { b.box(.14, .16, 2.5, s * .8, .66, -.1, col, { metal: .5 }); b.box(.04, .22, 2.2, s * .76, .3, -.1, 'k'); }
}
function coil(b, x, y, z, r = .46, w = .7) { b.lathe([[r * .42, -w / 2], [r, -w / 2], [r, w / 2], [r * .42, w / 2]], x, y + r, z, COILC, { axis: 'x', seg: 10, metal: .75, rough: .38 }); b.cyl(r * .42, w * .96, x, y + r, z, 'k', { rz: HP, seg: 6 }); }
function heavy(b) { lean(b, .3, () => heavyB(b)); b.meta.h = 8; b.meta.smoke = [[-4.95, G + 11.1, -4.85], [-4.95, G + 9.5, -3.15]]; }
function heavyB(b) {
  const W = 9.6, D = 5.0, He = 4.4, hx = 1.0, hz = -3.2, n = 4, T = W / n, rise = 1.4, ang = Math.atan2(rise, T), sl = Math.hypot(rise, T), fz = hz + D / 2;
  P(b, hx, hz, 0, () => {
    /* assembly hall: concrete frame, tall glazing, north-light teeth across the span */
    b.box(W, He, D, 0, He / 2, 0, MCON, { rough: .95 }); b.box(W + .12, .6, D + .12, 0, .3, 0, MCON2); b.box(W + .14, .36, D + .14, 0, He - .18, 0, MCON2); b.box(W, .4, .06, 0, He - .62, D / 2 + .03, 't');
    for (let i = 0; i <= n; i++) b.box(.44, He, .26, -W / 2 + i * T, He / 2, D / 2 + .05, MCON2);
    for (let i = 0; i < n; i++) { if (i === 1) continue; const x = -W / 2 + (i + .5) * T; b.box(1.6, 2.2, .06, x, 2.55, D / 2 + .02, i % 2 ? GL : LIT); b.box(.05, 2.2, .08, x, 2.55, D / 2 + .03, 'd'); for (const y of [1.98, 2.55, 3.12]) b.box(1.6, .04, .08, x, y, D / 2 + .03, 'd'); b.box(1.76, .1, .16, x, 1.4, D / 2 + .05, MCON2); }
    for (let i = 0; i < 3; i++) { b.box(.06, 1.7, 1.0, W / 2 + .02, 2.6, -1.5 + i * 1.5, i % 2 ? LIT : GL); b.box(.07, .05, 1.0, W / 2 + .03, 2.6, -1.5 + i * 1.5, 'd'); }
    b.at(-W / 2 + 1.5 * T, 0, D / 2, 0, () => { b.box(1.96, 3.5, .08, 0, 1.75, 0, 'k'); b.box(1.96, .3, .3, 0, 3.66, .1, MCON2); [[-.47, 0], [1.45, 1]].forEach(([x, k]) => { b.box(1.02, 3.4, .1, x, 1.7, .26 + k * .11, MROOF, { metal: .5 }); for (let j = 0; j < 3; j++) b.box(1.02, .07, .12, x, .6 + j * 1.1, .27 + k * .11, 'd'); }); b.box(4.2, .1, .14, .5, 3.46, .3, 'm'); for (const s of [-1, 1]) b.box(.1, .05, 2.4, s * .45, .03, 1.4, 'm'); });
    b.at(0, 0, 0, HP, () => { for (let k = 0; k < n; k++) { const z0 = -W / 2 + k * T, z1 = z0 + T; b.ext([[z0, He], [z1, He], [z1, He + rise]], D, 0, 0, 0, MCON2, { bevel: 0 }); corr(b, D + .2, sl + .1, 0, He + rise / 2 + .06, z0 + T / 2 - .02, k === n - 1 ? 't' : MROOF, { rx: -ang, p: .5 }); b.box(D - .3, rise - .3, .06, 0, He + rise / 2, z1 + .01, k % 2 ? LIT : GL); for (let i = 0; i <= 4; i++) b.box(.06, rise - .25, .08, -D / 2 + .2 + i * (D - .4) / 4, He + rise / 2, z1 + .02, 'd'); b.box(D, .1, .12, 0, He + rise - .04, z1, 'd'); } });
  });
  /* boiler house, two stacks, flues */
  P(b, -4.95, -4.85, 0, () => stack(b, .72, 11)); P(b, -4.95, -3.15, 0, () => stack(b, .6, 9.4));
  block(b, 1.7, 2.8, 2.0, -4.9, G, -1.4, MCON, { par: .2, roof: 0x5c6058, rough: .92 }); P(b, -4.9, -.4, 0, () => wins(b, 1.3, 2, 1.7, { w: .4, h: .8, lit: 2, warm: 1 }));
  b.tube([[-4.9, G + 2.7, -2.1], [-4.92, G + 3.3, -2.6], [-4.95, G + 2.7, -2.95]], .24, COILC, { seg: 6, n: 6 }); b.tube([[-3.75, G + 3.3, -4.55], [-4.1, G + 3.3, -4.65], [-4.5, G + 2.9, -4.8]], .26, COILC, { seg: 6, n: 5 });
  /* pipe bridge along the front of the hall */
  const pz = fz + .5, py = G + 3.85; for (const x of [-3.4, -1.5, 1.1, 3.3, 5.2]) { b.box(.12, 3.85, .12, x, G + 1.93, pz, 'm'); b.box(.1, .1, .9, x, py, pz, 'm'); }
  [[-.28, .1, 0xa9adaf], [0, .07, YEL], [.26, .12, RUST]].forEach(([dz, r, col]) => b.cyl(r, 9.2, .8, py + .05 + r, pz + dz, col, { rz: HP, seg: 6, metal: .5 }));
  b.tube([[-3.8, py + .15, pz - .28], [-4.3, py + .1, pz - .3], [-4.7, G + 3.4, pz - .5], [-4.8, G + 2.9, pz - .7]], .1, 0xa9adaf, { seg: 5, n: 6 }); b.tube([[5.4, py + .17, pz + .26], [5.45, py + .1, pz + .5], [5.3, G + 3.3, pz + .8]], .12, RUST, { seg: 5, n: 5 });
  P(b, 5.15, .7, 0, () => tank(b, .55, 2.8, 0xb8bcc0)); P(b, -4.7, 2.3, 0, () => htank(b, .5, 2.3, OLV)); P(b, -4.6, .55, 0, () => { for (let i = 0; i < 5; i++) b.box(1.3, .07, .9, (i % 2) * .08, .1 + i * .09, (i % 3) * .05, i % 2 ? RUST : COILC, { metal: .6 }); });
  /* yard under a gantry crane: coil stock and hulls */
  b.box(8.6, .04, 4.2, .45, G + .02, 2.2, 0x6a6c68, { rough: .95 });
  const C = 0xb8962e, cx = .45, cz = 1.9, sp = 3.45, ch = 4.7, tx = 1.65;
  for (const s of [-1, 1]) { const x = cx + s * sp; b.box(.1, .1, 3.6, x, G + .05, cz + .1, 'm'); b.box(.3, .3, 2.0, x, G + .3, cz, C); for (const z of [-.8, .8]) { bar(b, [x, G + .4, cz + z], [x, G + ch, cz + z * .25], .16, .16, C); b.cyl(.13, .12, x, G + .17, cz + z, 'k', { rz: HP, seg: 8 }); } b.box(.1, .1, 1.0, x, G + 2.4, cz, C); for (let i = 0; i < 4; i++) b.box(.32, .3, .2, x, G + .3, cz - .75 + i * .5, i % 2 ? 'k' : YEL); }
  for (const z of [-.26, .26]) b.box(sp * 2 + .6, .42, .16, cx, G + ch + .15, cz + z, C); for (const s of [-1, 1]) b.box(.2, .3, .7, cx + s * (sp + .2), G + ch + .15, cz, C);
  b.box(.9, .34, .9, tx, G + ch + .5, cz, 'm'); b.box(.5, .3, .5, tx, G + ch + .05, cz, 'd'); b.box(.8, .8, .7, cx - sp + .75, G + ch - .5, cz, C); b.box(.82, .4, .5, cx - sp + .75, G + ch - .42, cz + .12, GL);
  b.at(tx, G + 1.9, cz, HP, () => hullSec(b)); for (const sx of [-1, 1]) for (const sz of [-1, 1]) rod(b, [tx, G + ch - .1, cz], [tx + sx * .95, G + 2.68, cz + sz * .6], .018, 'k', 3);
  b.at(1.9, G, 3.45, HP + .06, () => { for (const z of [-.9, .8]) b.box(1.7, .14, .2, 0, .07, z, WOOD); b.at(0, .04, 0, 0, () => hullSec(b)); });
  for (const z of [.75, 1.7, 2.65]) { coil(b, -1.75, G + .08, z); for (const d of [-.3, .3]) b.box(.9, .1, .12, -1.75, G + .05, z + d, WOOD, { bevel: 0 }); } for (const z of [1.225, 2.175]) coil(b, -1.75, G + .08 + .78, z); coil(b, -.7, G + .04, .75);
  /* rail spur and flatcar */
  b.box(11.7, .04, 1.5, 0, G + .02, 4.95, 0x6a655a, { rough: 1 }); for (const s of [-1, 1]) b.box(11.7, .09, .07, 0, G + .12, 4.95 + s * .38, 'm', { bevel: 0 }); for (let i = 0; i < 20; i++) b.box(.2, .07, 1.1, -5.5 + i * .58, G + .05, 4.95, WOOD, { bevel: 0 });
  P(b, 2.3, 4.95, HP, () => { b.box(1.25, .14, 4.2, 0, .72, 0, 0x3a4038, { metal: .4 }); for (const s of [-1, 1]) { b.box(.08, .2, 4.2, s * .6, .62, 0, 'm'); for (let i = 0; i < 4; i++) b.box(.06, .46, .06, s * .6, 1.0, -1.65 + i * 1.1, 'm'); } for (const z of [-1.4, 1.4]) { b.box(.9, .2, 1.0, 0, .5, z, 'm'); for (const s of [-1, 1]) for (const d of [-.3, .3]) b.cyl(.2, .08, s * .38, .365, z + d, 'm', { rz: HP, seg: 6 }); } for (const z of [-2.2, 2.2]) b.box(.2, .16, .3, 0, .62, z, 'm'); b.at(0, .68, .1, 0, () => hullSec(b)); });
  b.box(.3, .5, 1.3, -5.6, G + .25, 4.95, CONC2); for (let i = 0; i < 3; i++) b.box(.32, .16, .44, -5.6, G + .4, 4.51 + i * .44, i % 2 ? 'k' : YEL, { bevel: 0 });
  P(b, 5.55, 3.9, -2.3, () => light(b, 4.6)); P(b, -5.55, 4.0, 2.2, () => light(b, 4.6));
}
function cyber(b) {
  const bx = -1.0, bz = -1.7, W = 5.2, D = 3.6, H = 3.4, R = G + H, fz = bz + D / 2;
  /* windowless hall in precast panels, status band under the parapet */
  block(b, W, H, D, bx, G, bz, MCON, { par: .3, roof: 0x5c6058, rough: .92 }); b.box(W + .08, .4, D + .08, bx, G + .2, bz, MCON2);
  for (let i = 1; i < 5; i++) b.box(.05, H - .9, .03, bx - W / 2 + i * W / 5, G + H / 2 - .05, fz + .005, MCON2); for (const s of [-1, 1]) for (let i = 1; i < 3; i++) b.box(.03, H - .9, .05, bx + s * (W / 2 + .005), G + H / 2 - .05, bz - D / 2 + i * D / 3, MCON2);
  b.box(W + .04, .09, D + .04, bx, G + H - .34, bz, CY); b.box(W + .05, .26, D + .05, bx, G + H - .62, bz, 't');
  /* cooling plant and cable trays on the roof */
  for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) b.at(bx + .1 + i * .98, R + .05, bz - .85 + j * 1.55, 0, () => { b.box(.82, .55, .95, 0, .36, 0, 0xb4b7b5, { metal: .4, rough: .5 }); b.box(.7, .08, .8, 0, .04, 0, 'm'); for (const z of [-.23, .23]) b.cyl(.17, .03, 0, .645, z, 'k', { seg: 8 }); b.box(.84, .3, .5, 0, .36, 0, 'm'); });
  b.box(3.3, .05, .32, bx + 1.05, R + .32, bz - .08, GALV); for (let i = 0; i < 4; i++) b.box(.05, .3, .05, bx - .4 + i * .98, R + .17, bz - .08, 'm'); for (const d of [-.08, .02, .1]) b.box(3.3, .04, .04, bx + 1.05, R + .36, bz - .08 + d, 'k');
  b.box(.32, .05, 1.9, bx + 2.3, R + .32, bz + .75, GALV); b.box(.34, H - .5, .06, bx + 2.3, G + H / 2 + .2, fz + .04, GALV); for (const d of [-.08, .06]) b.box(.04, H - .5, .04, bx + 2.3 + d, G + H / 2 + .2, fz + .08, 'k');
  /* dishes: a tracking antenna on the roof, a fixed earth station beside the hall */
  b.cyl(.5, .3, bx - 1.6, R + .15, bz - .3, MCON2, { seg: 10 }); b.part('radar', [bx - 1.6, R + .3, bz - .3]); b.at(bx - 1.6, R + .3, bz - .3, 0, () => dish(b, .9, .8, 0xd8dcd8)); b.part('body');
  b.box(1.7, .2, 1.7, 2.8, G + .1, -2.6, MCON2); b.at(2.8, G + .2, -2.6, .55, () => dish(b, 1.15, .95, 0xd8dcd8)); b.tube([[2.5, G + .3, -1.8], [2.1, G + .1, -1.5], [1.7, G + .4, -1.6]], .05, 'k', { seg: 4 });
  /* slim mast */
  P(b, 3.2, -.5, 0, () => { b.box(.6, .9, .5, .5, .45, .2, 0x9a9d98); b.cyl(.3, .14, 0, .07, 0, MCON2, { seg: 8 }); b.lathe([[.13, 0], [.1, 3.2], [.05, 6.6]], 0, .14, 0, 0xb9bdb6, { axis: 'y', seg: 6, metal: .5 }); for (let k = 0; k < 3; k++) b.at(0, 6.0, 0, k * TAU / 3 + .4, () => b.box(.14, .9, .07, 0, 0, .2, 'w')); b.at(0, 4.6, 0, 2.6, () => { b.cyl(.26, .2, 0, 0, .3, 'w', { rx: HP, seg: 10 }); }); b.cyl(.012, 1.3, 0, 7.4, 0, 'k', { seg: 3 }); b.box(.1, .12, .1, 0, 6.82, 0, lamp(0xff3020)); });
  /* entrance: portal, bollards, guard post and barrier */
  P(b, -.2, fz, 0, () => { b.box(1.9, 2.4, .5, 0, 1.2, .25, MCON2); b.box(1.3, 2.0, .3, 0, 1.0, .36, 'k'); b.at(0, 0, .5, 0, () => mdoor(b, 1.0, 1.9, 0x4a5248)); b.box(2.3, .12, 1.1, 0, 2.46, .6, MCON); b.box(2.34, .14, .06, 0, 2.46, 1.15, 't'); b.box(.1, .14, .06, .75, 1.2, .52, lamp(0xff3020)); b.box(.14, .1, .22, -.8, 2.3, .7, 'k', { ry: .5 }); });
  b.box(2.3, .03, 3.3, .35, G + .02, 2.05, ASPH, { rough: .9 }); for (const s of [-1, 1]) b.box(.07, .02, 3.3, .35 + s * 1.05, G + .04, 2.05, WHT, { bevel: 0 }); for (let i = 0; i < 4; i++) b.cyl(.1, .6, -.95 + i * .5, G + .3, 1.55, i % 2 ? 'k' : YEL, { seg: 8 });
  P(b, -2.5, 3.7, 0, () => cfence(b, 2.6)); P(b, 3.15, 3.7, 0, () => cfence(b, 1.4));
  P(b, 2.1, 2.9, 0, () => { b.box(.9, 1.9, .9, 0, .95, 0, MROOF); for (let i = 0; i < 4; i++) b.box(.92, .24, .92, 0, .12 + i * .5, 0, i % 2 ? MROOF : WHT); b.box(.6, .5, .05, 0, 1.4, .46, GL); b.box(.05, .5, .6, -.46, 1.4, 0, GL); b.box(1.15, .08, 1.15, 0, 1.94, 0, 'd'); });
  P(b, 1.45, 3.7, 0, () => { b.box(.16, 1.0, .16, 0, .5, 0, WHT); b.box(.3, .3, .22, 0, .95, 0, 'm'); for (let i = 0; i < 6; i++) b.box(.4, .09, .09, -.35 - i * .4, .95, 0, i % 2 ? WHT : RED, { bevel: 0 }); });
  /* standby power */
  P(b, -2.9, 1.5, 0, () => genset(b, OLV)); b.tube([[-2.9, G + .1, .5], [-2.8, G + .06, .3], [-2.7, G + .3, .12]], .05, 'k', { seg: 4 }); P(b, -3.55, 3.2, 2.3, () => light(b, 3.6));
  b.meta.h = 5;
}
function pillbox(b) {
  const CP = [0xffffff, 0, 1, 0, 0, .95], rr = (w, d, r, a, cz = 0) => ({ at: a, pts: K.rr(w, d, r, cz, 0, 3) });
  /* earth banked against the front and flanks */
  b.loft([rr(3.84, 3.1, 1.2, 0, .3), rr(3.3, 2.75, 1.0, .55, .2), rr(2.8, 2.4, .8, .76, .05)], 0, G, 0, EARTH, { axis: 'y', rough: 1, crease: 1 });
  /* monolithic shell with a thick overhanging roof slab */
  b.loft([rr(3.0, 2.6, .85, 0), rr(2.9, 2.5, .8, 1.3), rr(3.14, 2.74, .9, 1.3), rr(3.14, 2.74, .9, 1.58), rr(2.7, 2.3, .8, 1.74)], 0, G, 0, CP, { axis: 'y', crease: .7, surf: 'concrete' });
  b.loft([rr(3.17, 2.77, .915, 1.4), rr(3.17, 2.77, .915, 1.5)], 0, G, 0, 't', { axis: 'y', crease: .7 });
  const slit = w => { b.box(w + .3, .38, .16, 0, .98, -.03, MCON2, { rough: .95 }); b.box(w, .18, .1, 0, .98, .03, 'k'); b.box(w + .4, .1, .3, 0, 1.22, 0, MCON2); };
  b.at(0, G, 1.26, 0, () => slit(1.1)); for (const s of [-1, 1]) { b.at(s * 1.46, G, 0, s * HP, () => slit(.9)); b.at(s * 1.22, G, 1.02, s * PI / 4, () => slit(.6)); b.at(s * 1.22, G, -1.02, s * PI * .75, () => slit(.5)); }
  /* steel door between wing walls */
  b.at(0, G, -1.27, PI, () => { b.box(1.0, 1.26, .12, 0, .63, 0, MCON2); b.box(.7, 1.1, .08, 0, .57, .05, 0x4a5248, { metal: .5 }); for (const y of [.3, .85]) b.box(.7, .06, .1, 0, y, .06, 'm'); b.cyl(.08, .04, .18, .6, .11, 's', { rx: HP, seg: 6 }); for (const s of [-1, 1]) b.box(.2, 1.0, .6, s * .66, .5, .3, MCON, { rough: .95 }); b.box(1.1, .04, .6, 0, .02, .3, 0x3a3a38); });
  b.at(-.6, G + 1.74, -.3, 0, () => vent(b, .13, .28)); b.cyl(.06, .3, .5, G + 1.88, .3, 'm', { seg: 6 }); b.box(.14, .1, .16, .5, G + 2.05, .32, 'm'); for (const a of [.8, 2.4, 3.9, 5.5]) b.torus(.09, .022, Math.sin(a) * .9, G + 1.75, Math.cos(a) * .75, RUST, { ry: a, seg: 6 });
  b.meta.h = 2;
}
/* small quadruped robot parked on its dock */
function wolfProp(b) {
  rb(b, .2, .14, .5, 0, .36, 0, 0x3c4246, .05, { metal: .5 }); b.box(.14, .1, .16, 0, .4, .32, 0x2a2e32); b.box(.1, .03, .02, 0, .41, .405, CY); b.box(.16, .02, .2, 0, .44, -.05, 't');
  for (const s of [-1, 1]) for (const z of [-.18, .18]) { rod(b, [s * .12, .34, z], [s * .14, .18, z - .07], .025, 0x2a2e32, 4); rod(b, [s * .14, .18, z - .07], [s * .14, .02, z + .02], .02, 0x2a2e32, 4); }
}
function wolfbay(b) { lean(b, .22, () => wolfbayB(b)); b.meta.h = 4.6; }
function wolfbayB(b) {
  const W = 7.2, D = 3.4, H = 3.0, bz = -2.05, fz = bz + D / 2, R = G + H;
  /* hardened hangar: concrete shell, steel fascia with a light line, canopy over three bays */
  block(b, W, H, D, 0, G, bz, MCON, { par: .25, roof: 0x4a4f4c, rough: .92 }); b.box(W + .08, .4, D + .08, 0, G + .2, bz, MCON2); b.box(W + .1, .62, D + .1, 0, G + H - .4, bz, HT, { metal: .5, rough: .45 }); b.box(W + .13, .06, D + .13, 0, G + H - .75, bz, CY);
  for (const x of [-3.45, -1.15, 1.15, 3.45]) b.ext([[0, 0], [.5, 0], [.16, H - .8], [0, H - .8]], .36, x, G, fz, MCON2, { bevel: 0, rough: .95 });
  b.ext([[0, 0], [1.0, .1], [1.0, .2], [0, .34]], W + .1, 0, G + 2.2, fz, HT, { bevel: 0, metal: .5, rough: .45 }); b.box(W, .05, .05, 0, G + 2.36, fz + 1.0, CY); b.box(W, .05, .05, 0, G + 2.31, fz + 1.0, 't');
  [-2.3, 0, 2.3].forEach((x, i) => b.at(x, G, fz, 0, () => {
    roll(b, 1.8, 1.9, { open: i === 2 ? 1 : 0, col: 0x7d858a, frame: HT }); for (const s of [-1, 1]) for (let k = 0; k < 3; k++) b.box(.26, .2, .01, s * 1.025, .1 + k * .4, .195, YEL, { bevel: 0 }); b.box(.4, .07, .04, 0, 2.02, .2, lamp(i === 2 ? 0x50ff90 : 0xff5030));
    if (i === 2) { for (let k = 0; k < 4; k++) { b.box(.07, 1.5, .04, -.66 + k * .44, .8, .04, HT, { bevel: 0 }); b.box(.035, .34, .03, -.66 + k * .44, 1.15, .065, CY, { bevel: 0 }); } for (const y of [.5, 1.0]) b.box(1.5, .04, .04, 0, y, .04, HT, { bevel: 0 }); }
    for (const z of [.55, .95]) for (const s of [-1, 1]) b.box(.62, .02, .13, s * .24, .05, z, YEL, { ry: s * .55, bevel: 0 }); if (i === 2) for (const s of [-1, 1]) b.box(.05, .02, 3.3, s * 1.0, .045, 1.95, WHT, { bevel: 0 });
  }));
  /* roof: radome, antenna farm, cooling */
  b.at(2.35, R, bz - .1, 0, () => radome(b, .78, .35)); b.at(-2.7, R, bz - .7, 0, () => comms(b, 2.8, .5, { bare: 1 }));
  [[-1.5, -.9, 1.8], [-.9, -.2, 1.3], [-3.1, .9, 1.5], [.6, -1.1, 2.1], [1.0, .9, 1.2]].forEach(q => whip(b, q[0], R, bz + q[1], q[2])); for (const [x, z, a] of [[-1.9, .6, -.4], [-.4, .8, .3]]) b.at(x, R, bz + z, a, () => { b.cyl(.04, 1.2, 0, .6, 0, GALV, { seg: 4 }); b.box(.16, .8, .08, 0, .95, .09, 'w'); });
  b.at(-.3, R, bz - .9, .7, () => dish(b, .42, .8)); b.at(.9, R + .05, bz + .1, 0, () => ac(b, .9)); b.box(2.6, .05, .26, -1.3, R + .2, bz + .2, GALV); for (const d of [-.06, .06]) b.box(2.6, .04, .04, -1.3, R + .24, bz + .2 + d, 'k');
  /* apron: charging pylons in two ranks, docked robots */
  b.box(7.5, .04, 4.05, 0, G + .02, 1.75, 0x4a4b48, { rough: .85, metal: .2 });
  for (let j = 0; j < 2; j++) for (let i = 0; i < 4; i++) b.at(-3.1 + i * 1.02, G + .04, 1.55 + j * 1.25, 0, () => { b.box(.86, .015, .6, 0, .008, .1, 0x34373a, { bevel: 0 }); b.box(.86, .02, .04, 0, .012, .42, 't', { bevel: 0 }); b.box(.26, .06, .26, 0, .03, -.3, 'm'); b.box(.13, .8, .13, 0, .46, -.3, HT, { metal: .5 }); b.box(.2, .14, .22, 0, .92, -.28, 'd'); b.box(.03, .5, .1, 0, .5, -.225, CY, { bevel: 0 }); rod(b, [0, .86, -.2], [0, .5, .0], .012, 'k', 3); });
  b.at(-3.1, G + .04, 1.67, 0, () => wolfProp(b)); b.at(-1.06, G + .04, 2.92, 0, () => wolfProp(b)); b.at(-.04, G + .04, 1.67, 0, () => wolfProp(b)); b.at(2.5, G + .04, 1.5, -.5, () => wolfProp(b));
  P(b, 3.5, 3.55, -2.3, () => light(b, 3.2)); P(b, -3.6, 3.6, 2.3, () => light(b, 3.2)); P(b, 3.45, 1.9, 0, () => { b.box(.5, 1.0, .4, 0, .5, 0, 0x9a9d98); b.box(.1, .1, .03, .1, .8, .21, lamp(0x40d8ff)); });
}

/* ---------- ashfall: tunnel, black market, roadside charge, decoy ---------- */
function tunnel(b) {
  const mh = (x, z) => .95 * Math.sqrt(Math.max(0, 1 - (x / 1.75) ** 2 - ((z + .55) / 1.4) ** 2));
  b.at(0, -G, 0, 0, () => {
    /* spoil mound with the adit driven in from the front */
    b.sph(1, 0, G, -.55, EARTH, { half: 1, sx: 1.75, sy: .95, sz: 1.4, seg: 12, rough: 1 }); for (const s of [-1, 1]) b.sph(1, s * 1.18, G, .75, EARTH2, { half: 1, sx: .62, sy: .5, sz: .8, seg: 8, rough: 1 });
    [[1.05, 1.3], [.6, 1.06], [.15, .84]].forEach(([z, h]) => b.at(0, G, z, [-.12, 0, 0], () => { for (const s of [-1, 1]) b.cyl(.075, h, s * .58, h / 2, 0, WOOD, { seg: 6 }); b.cyl(.085, 1.5, 0, h + .05, 0, WOOD, { rz: HP, seg: 6 }); }));
    for (let k = -2; k <= 2; k++) bar(b, [k * .26, G + 1.44, 1.1], [k * .26, G + .9, -.1], .23, .05, k % 2 ? WOOD : 0x7a6044); for (const s of [-1, 1]) bar(b, [s * .68, G + .62, 1.05], [s * .68, G + .4, -.05], .05, .95, 0x5e4630);
    b.ext([[1.0, .02], [1.0, 1.24], [0, .78], [0, .02]], 1.2, 0, G, 0, 'k', { bevel: 0 }); b.box(1.0, .03, .9, 0, G + .015, 1.5, 0x3a3028, { rough: 1 }); for (let i = 0; i < 3; i++) b.box(.26, .04, 1.0, -.3 + i * .3, G + .04, 1.45, i % 2 ? WOOD : 0x7a6044, { ry: (i - 1) * .04 });
    for (const s of [-1, 1]) b.at(s * .92, G, .78, HP, () => bagWall(b, 1.1, 3)); b.box(.09, .14, .09, .4, G + 1.2, 1.1, [0xffb050, 0, 0, 0, .5, .3]);
    /* net, tarp and cut brush over the mound */
    const st = []; for (let k = 0; k <= 10; k++) { const x = (k / 10 * 2 - 1) * 1.84, hd = 1.4 * Math.sqrt(Math.max(.02, 1 - (x / 1.9) ** 2)) + .14 + .1 * Math.sin(k * 2.3), z0 = -.55 - hd, z1 = Math.min(.12 + .06 * Math.sin(k * 1.7), -.55 + hd), t = [], u = []; for (let i = 0; i <= 6; i++) { const z = z0 + (z1 - z0) * i / 6, y = mh(x * .97, z) + .09 + .04 * Math.sin(k * 1.9 + i * 2.3); t.push([z, y]); u.push([z, y - .05]); } st.push({ at: x, pts: t.concat(u.reverse()) }); }
    b.loft(st, 0, G, 0, CAMO, { axis: 'x', surf: 'fabric', rough: 1, crease: 1.3 });
    b.at(1.05, G, -.3, 0, () => sheet(b, 1.2, 1.1, (u, v) => mh(1.05 + u * .6, -.3 + v * .55) + .15 + .03 * Math.sin(u * 5 + v * 4), 0x7a5a3a, { nx: 4, nz: 3 }));
    [[-1.15, -1.1, .4], [.3, -1.45, 1.9], [1.25, -1.0, 3.0], [-.55, -.35, 4.2], [-1.35, -.25, .9], [.1, -.85, 2.5]].forEach(([x, z, a], i) => { const y = G + mh(x, z) + .17; for (let k = 0; k < 3; k++) { const d = a + k * 2.1 + i, c = [Math.sin(d), Math.cos(d)], L = .5 + (k + i) % 3 * .12; rod(b, [x, y, z], [x + c[0] * L, y + .1 + k * .06, z + c[1] * L], .016, 0x5e5240, 3); for (const t of [.5, .95]) b.box(.3, .015, .13, x + c[0] * L * t, y + .06 + k * .05 + t * .05, z + c[1] * L * t, [0x56603a, 0x6e6a40, 0x4c5634][(i + k) % 3], { ry: d + HP + (t > .7 ? .5 : -.4), rx: .25, bevel: 0, rough: 1 }); } });
    /* stores, hand cart, tools */
    b.at(1.4, G, 1.45, .3, () => { crates(b, 1); b.box(.5, .3, .4, .1, .84, .05, OD, { ry: .4 }); });
    b.at(-1.45, G, 1.2, .15, () => { b.box(.8, .08, 1.2, 0, .46, 0, WOOD); for (const s of [-1, 1]) { b.cyl(.28, .06, s * .46, .28, -.1, 'k', { rz: HP, seg: 10 }); rod(b, [s * .36, .46, .6], [s * .36, .62, 1.25], .025, WOOD, 4); b.box(.04, .22, 1.2, s * .4, .6, 0, 0x7a6044); } b.sph(.3, 0, .5, -.1, EARTH2, { half: 1, sy: .6, seg: 6, rough: 1 }); });
    rod(b, [.95, G, 1.35], [.8, G + 1.1, 1.12], .02, WOOD, 4); b.box(.2, .03, .16, .96, G + .04, 1.37, 'm', { rx: .5 });
  });
  b.meta.h = 1.8;
}
function ammoStack(b, nx, ny, nz) {
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) for (let k = 0; k < nz; k++) { if (j === ny - 1 && (i * 2 + k) % 3 === 1) continue; const x = (i - (nx - 1) / 2) * .62, z = (k - (nz - 1) / 2) * .36, y = j * .24 + .12; b.box(.58, .22, .32, x, y, z, OD, { bevel: 0 }); b.box(.59, .03, .33, x, y + .05, z, 0x3e4a2c, { bevel: 0 }); if ((i + j + k) % 2) b.box(.2, .07, .02, x, y - .03, z + .165, YEL, { bevel: 0 }); }
}
const fdrum = (b, x, z, col, y = 0) => { b.cyl(.29, .88, x, y + .44, z, col, { seg: 8, metal: .5, rough: .55 }); for (const k of [.3, .6]) b.cyl(.305, .04, x, y + k, z, col, { seg: 8, metal: .5 }); };
/* string of bulbs sagging between two points */
function bulbs(b, a, c, n = 9, sag = .4) {
  const at = t => [a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t - Math.sin(t * PI) * sag, a[2] + (c[2] - a[2]) * t]; for (let i = 0; i < 4; i++) rod(b, at(i / 4), at((i + 1) / 4), .01, 'k', 3);
  for (let i = 1; i < n; i++) { const p = at(i / n); b.box(.08, .1, .08, p[0], p[1] - .06, p[2], lamp([0xffd890, 0xffd890, 0xff6a40, 0xffd890, 0x80e060][i % 5]), { bevel: 0 }); }
}
function market(b) {
  /* two containers: one shut along the back, one open onto the yard */
  P(b, -1.9, -3.05, HP, () => container(b, 0x7c4a34, 3.6)); b.box(1.7, .5, .04, -1.9, G + 1.0, -2.27, 't', { rough: .9 }); b.at(-2.6, G + 1.58, -3.1, .2, () => { tires(b, 2); });
  P(b, -3.05, .35, 0, () => { container(b, 0x3f5a72, 3.6, { open: 1 }); b.box(.6, .5, .5, -.32, .25, 2.12, CRATE); b.box(.6, .4, .5, .34, .2, 2.1, 0xa58848); b.box(.58, .22, .32, -.3, .61, 2.12, OD, { ry: .2 }); b.box(.5, .3, .4, .3, .55, 2.12, CRATE, { ry: -.15 }); });
  /* stalls under mismatched covers */
  const stall = (x, z, ry, col, h0, k0) => P(b, x, z, ry, () => { tarp(b, 2.0, 1.8, h0, h0 - .4, col); b.box(1.7, .08, .7, 0, .8, .5, WOOD); for (const s of [-1, 1]) b.box(.08, .8, .6, s * .78, .4, .5, WOOD); for (let k = 0; k < 3; k++) b.box(.42, .24, .4, -.55 + k * .55, .96, .5, [CRATE, OD, 0x9a3a2a, 0xc9a646][(k + k0) % 4], { ry: k * .2 }); b.box(1.9, .34, .03, 0, h0 - .62, .9, col, { rough: 1 }); for (let k = 0; k < 2; k++) rb(b, .6, .3, .44, -.5 + k * .8, .16, -.45, [0xb8a888, 0x9a8a6a][k], .12, { rough: 1 }); });
  stall(.85, -2.9, 0, TRED, 2.35, 0); stall(2.9, -2.85, 0, TYEL, 2.2, 1); stall(3.0, -.25, -HP, TARP, 2.3, 2);
  /* stock: ammunition, rockets, fuel */
  P(b, -1.3, .9, .1, () => ammoStack(b, 2, 3, 2)); P(b, -1.15, 2.55, -.25, () => { ammoStack(b, 1, 2, 3); for (let i = 0; i < 2; i++) b.box(.34, .26, 1.5, .75 + i * .4, .13 + i * .0, 0, i ? WOOD : 0x7a6044, { ry: i * .1 }); b.box(.34, .26, 1.5, .95, .39, .05, 0x7a6044, { ry: -.12 }); });
  P(b, 2.4, 2.35, 0, () => { fdrum(b, 0, 0, RED); fdrum(b, .64, .08, 0x3a5a7a); fdrum(b, .3, .64, RUST); fdrum(b, .95, .7, RED); b.cyl(.29, .88, -.45, .29, .75, OLV, { rx: HP, ry: .5, seg: 8, metal: .5 }); for (let i = 0; i < 3; i++) b.box(.34, .44, .16, -.6 + i * .2, .22, -.5, i % 2 ? 0x4a5a3a : RED, { ry: .2 }); });
  /* dealing carpet, hand truck */
  b.box(2.0, .03, 1.3, .9, G + .015, .5, 0x8a2c2c, { rough: 1, ry: .1 }); b.box(1.7, .035, 1.0, .9, G + .018, .5, 0xa8483a, { rough: 1, ry: .1 }); P(b, .9, .5, .1, () => { b.box(.7, .3, .5, 0, .15, 0, WOOD); b.box(.3, .12, .2, -.1, .36, 0, 'm'); b.box(.2, .16, .2, .2, .38, .05, OD); for (const s of [-1, 1]) rb(b, .5, .16, .4, s * .72, .09, .1, s > 0 ? 0x6a5a7a : 0x9a8a6a, .07, { rough: 1 }); });
  P(b, .55, 2.75, .5, () => { for (const s of [-1, 1]) { rod(b, [s * .2, .12, 0], [s * .2, 1.15, -.38], .02, 'm', 4); b.cyl(.13, .06, s * .27, .13, -.04, 'k', { rz: HP, seg: 8 }); } for (const t of [.35, .7, 1]) rod(b, [-.2, .12 + 1.03 * t, -.38 * t], [.2, .12 + 1.03 * t, -.38 * t], .015, 'm', 3); b.box(.46, .03, .3, 0, .04, .16, 'm'); b.box(.42, .5, .3, 0, .31, .15, CRATE); });
  /* satellite phone on a pole, strings of lights */
  const dp = [-.3, -2.1], A = [dp[0], G + 3.0, dp[1]], FL = [-2.0, G + 2.9, 3.7], FR = [3.7, G + 2.9, 3.7];
  P(b, dp[0], dp[1], 0, () => { b.cyl(.05, 3.9, 0, 1.95, 0, WOOD, { seg: 5 }); b.box(.24, .3, .14, .1, 1.3, .08, 0x9a9d98); b.at(.12, 3.75, .12, [-.75, .8, 0], () => { b.lathe([[.001, -.02], [.24, .02], [.44, .13], [.46, .17], [.42, .17], [.24, .06], [.001, .02]], 0, 0, 0, 0xd0d4d8, { seg: 12 }); rod(b, [0, 0, 0], [0, 0, .4], .015, 'm', 3); b.box(.06, .06, .08, 0, 0, .42, 'm'); }); b.tube([[.05, 3.6, .05], [.12, 2.4, .1], [.1, 1.45, .1]], .012, 'k', { seg: 3 }); });
  for (const p of [FL, FR]) b.cyl(.045, 2.9, p[0], G + 1.45, p[2], WOOD, { seg: 4 }); bulbs(b, FL, FR, 11, .45); bulbs(b, A, FL, 10, .5); bulbs(b, A, FR, 11, .55);
  b.meta.h = 3.2;
}
function ied(b) {
  b.at(0, -G, 0, 0, () => {
    /* rubble heap, a drum on its side, two old tyres, the wire */
    b.sph(1, .12, G, -.15, EARTH2, { half: 1, sx: .62, sy: .24, sz: .5, seg: 7, rough: 1 });
    [[.3, .17, -.32, .34, .16, .22, CIND, .5], [-.08, .22, -.22, .26, .14, .3, MUD2, 1.2], [.45, .1, .02, .22, .12, .18, CONC2, 2.1], [.08, .14, .12, .2, .1, .16, CIND, .2], [-.3, .08, -.05, .18, .1, .14, BRICK, 2.7], [.6, .06, -.4, .16, .08, .2, MUD2, 3.3], [.15, .26, -.4, .2, .1, .14, CONC2, 4.1]].forEach(q => b.box(q[3], q[4], q[5], q[0], G + q[1], q[2], q[6], { ry: q[7], rx: .3 * Math.sin(q[7] * 3), rz: .25 * Math.cos(q[7] * 5), bevel: 0, rough: 1 }));
    b.at(-.45, G + .2, .32, .5, () => { b.cyl(.27, .8, 0, 0, 0, RUST, { rx: HP, seg: 8, metal: .4, rough: .8 }); for (const z of [-.2, .2]) b.cyl(.285, .04, 0, 0, z, 0x6a3e28, { rx: HP, seg: 8 }); b.cyl(.2, .02, 0, 0, .405, 'k', { rx: HP, seg: 8 }); });
    b.torus(.28, .12, .45, G + .12, .5, 'k', { rx: HP, seg: 10, rough: .95 }); b.torus(.28, .12, .2, G + .3, -.55, 'k', { rx: .55, ry: .4, seg: 10, rough: .95 });
    b.box(.14, .07, .1, .45, G + .06, .5, 0x2a2c2e); b.box(.03, .03, .03, .49, G + .1, .52, lamp(0xff3020));
    const W = 0xa8402e; rod(b, [-.25, G + .32, .68], [.05, G + .03, .8], .012, W, 3); rod(b, [.05, G + .03, .8], [.4, G + .05, .58], .012, W, 3); rod(b, [.5, G + .04, .45], [.75, G + .02, .1], .012, W, 3); rod(b, [.75, G + .02, .1], [.9, G + .02, -.5], .012, W, 3);
  });
  b.meta.h = .8;
}
function decoy(b) {
  const SK = [0xd8ccb0, 0, .85, 0, 0, .95], SK2 = [0x8a826c, 0, .7, 0, 0, .95], FB = { surf: 'fabric', crease: 1.3 }, SEAM = 0x6e6654, se = (z, w, h, y, x = 0) => ({ at: z, pts: K.sup(w, h, 3, y, x, 12) });
  b.at(0, -G, 0, 0, () => {
    b.at(-.1, G, -.25, -.4, () => {
      /* air-beam hull bulging between its seams, sausage tracks with painted wheels */
      b.loft([se(-1.62, 1.1, .3, .62), se(-1.5, 1.56, .56, .62), se(-1.1, 1.74, .7, .62), se(-.72, 1.64, .62, .62), se(-.3, 1.74, .7, .62), se(.12, 1.64, .62, .62), se(.55, 1.74, .68, .62), se(.98, 1.62, .56, .6), se(1.35, 1.56, .44, .56), se(1.62, 1.2, .24, .5)], 0, 0, 0, SK, FB);
      for (const z of [-.72, .12, .98]) b.loft([se(z - .025, 1.67, .65, .62), se(z + .025, 1.67, .65, .62)], 0, 0, 0, SEAM, { crease: 1.3 });
      for (const s of [-1, 1]) { b.loft([se(-1.6, .2, .3, .34, s * .74), se(-1.4, .42, .58, .32, s * .74), se(1.3, .42, .58, .32, s * .74), se(1.56, .2, .34, .38, s * .74)], 0, 0, 0, SK2, FB); for (let i = 0; i < 5; i++) b.cyl(.2, .02, s * .955, .3, -1.1 + i * .56, 0x2e2c28, { rz: HP, seg: 8 }); }
      /* turret and a gun that sags without its prop */
      b.at(0, 0, -.15, [0, 0, .03], () => { b.loft([{ at: .9, pts: K.sup(1.1, 1.3, 2.6, 0, 0, 12) }, { at: 1.04, pts: K.sup(1.34, 1.56, 2.6, 0, 0, 12) }, { at: 1.22, pts: K.sup(1.28, 1.5, 2.6, 0, 0, 12) }, { at: 1.38, pts: K.sup(.9, 1.1, 2.6, 0, 0, 12) }], 0, 0, 0, SK, { axis: 'y', ...FB }); b.loft([{ at: 1.1, pts: K.sup(1.36, 1.58, 2.6, 0, 0, 12) }, { at: 1.15, pts: K.sup(1.36, 1.58, 2.6, 0, 0, 12) }], 0, 0, 0, SEAM, { axis: 'y', crease: 1.3 }); b.cyl(.22, .12, .25, 1.42, -.15, SK, { seg: 8, rt: .8, surf: 'fabric' }); });
      b.tube([[0, 1.14, .5], [0, 1.15, 1.1], [0, 1.1, 1.8], [0, 1.0, 2.45]], .11, SK, { seg: 8, n: 8, surf: 'fabric' }); b.cyl(.125, .3, 0, 1.12, 1.55, SK2, { rx: HP + .05, seg: 8, surf: 'fabric' }); b.cyl(.1, .02, 0, 1.0, 2.455, 'k', { rx: HP + .15, seg: 8 }); rod(b, [0, 0, 1.95], [0, .98, 1.95], .02, WOOD, 4);
      b.box(.3, .02, .24, .4, .975, -1.0, 0x9a9484, { ry: .3 }); b.box(.2, .02, .3, -.5, .975, .4, 0xb0a890, { ry: -.2 });
      /* guy ropes to pegs, inflation hose */
      [[.8, .8, 1.3, 1.5, 1.9], [-.8, .8, 1.3, -1.5, 1.9], [.85, .8, -1.3, 1.6, -1.9], [-.85, .8, -1.3, -1.6, -1.9], [.6, 1.2, -.15, 1.75, -.1], [-.6, 1.2, -.15, -1.75, -.1]].forEach(q => { rod(b, [q[0], q[1], q[2]], [q[3], .04, q[4]], .009, 0xd8d0b8, 3); b.box(.05, .18, .05, q[3], .07, q[4], WOOD, { rz: Math.sign(q[3]) * .3, bevel: 0 }); });
      b.tube([[0, .5, -1.6], [.1, .2, -1.85], [.5, .08, -1.95], [.9, .2, -1.9]], .045, 0x8a8468, { seg: 5 });
    });
    /* pump, fuel, corner reflector on a pole */
    b.at(1.25, G, -1.55, .5, () => { rb(b, .5, .36, .36, 0, .24, 0, RED, .06); b.box(.56, .06, .42, 0, .03, 0, 'm'); b.cyl(.09, .14, .12, .46, 0, 'm', { seg: 6 }); for (const s of [-1, 1]) rod(b, [s * .22, .4, -.14], [s * .22, .52, .14], .015, 'm', 3); b.box(.3, .4, .15, .55, .2, .1, 0x4a5a3a); });
    b.at(1.5, G, 1.35, 0, () => { b.cyl(.025, 1.9, 0, .95, 0, GALV, { seg: 4 }); for (const q of [[.5, 0], [-.3, .45], [-.3, -.45]]) rod(b, [0, 1.2, 0], [q[0], 0, q[1]], .008, 'k', 3); b.at(0, 2.1, 0, [.62, .78, 0], () => { const M = { metal: .8, rough: .3, bevel: 0 }; b.box(.5, .5, .012, 0, 0, 0, 0xc8ccd0, M); b.box(.5, .012, .5, 0, 0, 0, 0xc8ccd0, M); b.box(.012, .5, .5, 0, 0, 0, 0xc8ccd0, M); }); });
  });
  b.meta.h = 1.7;
}

/* ---------- neutral objectives ---------- */
function refinery(b) {
  /* columns, tank farm, sphere tanks, pipe rack, flare stack and a control block on a gravel pad */
  const ST = 0xb9bdc0, WH = 0xdedbd0, MR = { metal: .5, rough: .45 };
  b.box(11.6, .12, 11.6, 0, G - .02, 0, 0x8d8a80, { rough: 1 });
  [[-3.6, -3.4, .62, 8.6], [-1.9, -3.9, .48, 6.8], [-3.2, -1.5, .4, 5.4]].forEach(([x, z, r, h]) => {
    b.cyl(r, h, x, G + h / 2, z, ST, { seg: 12, ...MR }); b.sph(r, x, G + h, z, ST, { half: 1, seg: 12, ...MR }); b.cyl(r + .2, .3, x, G + .15, z, CONC2, { seg: 10 });
    for (let k = 1; k <= Math.floor(h / 2.2); k++) { b.cyl(r + .42, .05, x, G + k * 2.1, z, HT, { seg: 12, metal: .5 }); b.torus(r + .42, .03, x, G + k * 2.1 + .5, z, YEL, { rx: HP, seg: 14 }); }
    rod(b, [x + r + .12, G + .2, z], [x + r + .12, G + h - .3, z], .05, 'm', 4);
  });
  [[2.6, -3.3], [4.3, -.6], [1.2, -.4]].forEach(([x, z], i) => { b.cyl(1.45, 2.5, x, G + 1.25, z, WH, { seg: 18, metal: .2, rough: .55 }); b.cyl(1.47, .3, x, G + 2.05, z, i ? 0x9c3b2c : 0x2f5f8a, { seg: 18 }); b.cyl(1.38, .12, x, G + 2.56, z, ST, { seg: 18, rt: .6, ...MR }); b.cyl(1.7, .08, x, G + .04, z, CONC2, { seg: 18 }); });
  [[-3.6, 3.4], [-1.2, 3.9]].forEach(([x, z]) => { b.sph(1.05, x, G + 1.75, z, WH, { seg: 14, metal: .25, rough: .5 }); for (let k = 0; k < 4; k++) { const a = k * HP + .78; rod(b, [x + Math.cos(a) * .8, G, z + Math.sin(a) * .8], [x + Math.cos(a) * .7, G + 1.5, z + Math.sin(a) * .7], .06, 'm', 4); } });
  for (const y of [1.5, 1.9]) for (const z of [.95, 1.25, 1.55]) b.cyl(.09, 9.6, 0, G + y, z, y > 1.6 ? 0xc9a646 : ST, { rz: HP, seg: 6, ...MR });
  for (let x = -4.4; x <= 4.4; x += 2.2) { for (const z of [.8, 1.7]) b.box(.1, 2.1, .1, x, G + 1.05, z, HT); b.box(.1, .1, 1.0, x, G + 2.1, 1.25, HT); }
  rod(b, [-3.6, G + 4, -3.4], [-3.6, G + 1.9, 1.2], .08, ST, 5); rod(b, [2.6, G + 2.4, -3.3], [2.6, G + 1.9, 1.0], .08, ST, 5);
  b.cyl(.14, 10.5, 4.6, G + 5.25, 4.4, HT, { seg: 6, metal: .5 }); for (let k = 0; k < 3; k++) rod(b, [4.6, G + 3 + k * 2.6, 4.4], [4.6 + (k % 2 ? .9 : -.9), G + .1, 4.4 + (k === 1 ? -.9 : .9)], .025, 'm', 3); b.cyl(.2, .5, 4.6, G + 10.7, 4.4, lamp(0xff8a30), { seg: 6 });
  block(b, 3.0, 1.9, 2.2, 2.6, G, 3.9, CONC, { par: .2, roof: 0x55585a }); b.at(2.6, G, 5.02, 0, () => mdoor(b, .8, 1.6));
  b.meta.h = 9.5;
}
function fort(b) {
  /* two-storey concrete blockhouse, sandbagged at the base and on the roof, with a team banner */
  block(b, 4.2, 3.9, 4.2, 0, G, 0, 0x8f8c82, { par: .5, pt: .3, roof: 0x55564f, rough: .95 }); b.box(4.3, .5, 4.3, 0, G + .25, 0, 0x77756c);
  for (let k = 0; k < 4; k++) b.at(0, G, 0, k * HP, () => {
    for (const y of [1.3, 2.9]) for (const x of [-1.1, 1.1]) { b.box(1.0, .34, .1, x, y, 2.1, 'k', { bevel: 0 }); b.box(1.2, .1, .16, x, y - .24, 2.14, 0x6d6b62, { bevel: 0 }); }
    for (let i = -2; i <= 2; i++) { b.box(.9, .32, .5, i * .95, .2, 2.55, i % 2 ? BAG : BAG2, { rough: 1 }); if (i > -2) b.box(.9, .3, .46, i * .95 - .47, .5, 2.55, i % 2 ? BAG2 : BAG, { rough: 1 }); }
    for (let i = -1; i <= 1; i++) b.box(1.0, .3, .4, i * 1.2, 4.62, 1.75, i ? BAG : BAG2, { rough: 1 });
  });
  b.at(0, G, 2.11, 0, () => mdoor(b, .8, 1.7, 0x4a4d46));
  b.cyl(.04, 2.6, 1.6, G + 5.4, -1.6, 'm', { seg: 4 }); b.box(1.1, .7, .04, 2.16, G + 6.3, -1.6, 't', { bevel: 0 }); whip(b, -1.5, G + 4.4, 1.4, 1.8);
  b.meta.h = 5.4;
}

/* ---------- strategic intelligence ---------- */
function launchPad(b, f) {
  /* launch mount with a rocket on it, umbilical tower, lightning masts, control block, tracking dish and propellant spheres */
  const mer = f === 'meridian', WALL = mer ? MCON : TANW, TRIM = mer ? MCON2 : TAND, SK = 0xe9e9e4, DK = 0x2c2f33, px = 1.9, pz = -1.3;
  b.cyl(2.1, .5, px, G + .25, pz, CONC2, { seg: 16 }); b.cyl(1.0, .16, px, G + .58, pz, HT, { seg: 12, metal: .5 }); b.box(1.4, .3, 3.0, px, G + .15, pz + 3.1, 0x4a4a48);
  b.at(px + 2.0, G, pz, 0, () => comms(b, 10.4, 1.25, { bare: 1 })); for (const y of [3.4, 6.2, 8.6]) b.box(1.5, .14, .3, px + 1.0, G + y, pz, HT, { metal: .5 });
  for (const [x, z] of [[px - 2.3, pz - 2.3], [px + 2.5, pz + 2.6]]) b.cyl(.04, 12.5, x, G + 6.25, z, 'm', { seg: 4 });
  b.part('rocket');
  b.cyl(.56, 6.6, px, G + 3.96, pz, SK, { seg: 14, metal: .3, rough: .45 }); b.cyl(.575, .5, px, G + .95, pz, DK, { seg: 14 }); b.cyl(.575, .35, px, G + 5.3, pz, mer ? RED : DK, { seg: 14 });
  b.cyl(.56, 1.7, px, G + 8.11, pz, SK, { seg: 14, rt: .08, metal: .3, rough: .45 });
  for (let k = 0; k < 4; k++) { const a = k * HP + .78, x = px + Math.cos(a) * .84, z = pz + Math.sin(a) * .84; if (mer) { b.cyl(.27, 3.4, x, G + 2.36, z, SK, { seg: 8, metal: .3 }); b.cyl(.27, .7, x, G + 4.41, z, SK, { seg: 8, rt: .1 }); b.cyl(.28, .3, x, G + .85, z, DK, { seg: 8 }); } else b.at(px, G + 1.25, pz, a, () => b.box(.5, 1.1, .05, .78, 0, 0, DK, { bevel: 0 })); }
  b.part('body');
  block(b, 3.8, 2.3, 3.0, -2.7, G, 2.9, WALL, { par: .25, roof: 0x55585a }); b.box(3.9, .45, 3.1, -2.7, G + .22, 2.9, TRIM); b.at(-2.7, G, 4.42, 0, () => mdoor(b));
  b.at(-3.6, G + 2.55, 2.6, 0, () => radome(b, .8, .25)); b.at(-1.7, G + 2.55, 3.2, .4, () => dish(b, .8, .8)); whip(b, -4.3, G + 2.55, 4.0, 1.8);
  b.at(-3.0, G, -2.6, .6, () => { b.cyl(1.5, .5, 0, .25, 0, CONC2, { seg: 14 }); b.at(0, .5, 0, 0, () => dish(b, 2.3, .9)); });
  for (const x of [-4.2, -2.5]) { b.sph(.75, x, G + 1.3, .3, WHT, { seg: 12, metal: .25, rough: .5 }); for (let k = 0; k < 3; k++) { const a = k * 2.094; rod(b, [x + Math.cos(a) * .55, G, .3 + Math.sin(a) * .55], [x + Math.cos(a) * .5, G + 1, .3 + Math.sin(a) * .5], .05, 'm', 4); } }
  rod(b, [-2.5, G + .5, .3], [px - 1.9, G + .5, pz + .4], .06, 's', 5);
  P(b, 4.4, 4.2, 0, () => light(b, 3.6)); P(b, -4.4, -4.4, 0, () => light(b, 3.6));
  b.meta.h = 9; b.meta.pad = [px, G + .66, pz];
}
function propTower(b) {
  /* cinder-block studio, a loudspeaker mast, banners and a generator */
  block(b, 4.2, 2.4, 3.4, -1.6, G, 1.6, CIND, { par: .2, roof: RUST }); b.at(-1.6, G, 3.32, 0, () => mdoor(b, .9, 1.8, 0x5a4a3a));
  b.at(2.3, G, -1.9, 0, () => comms(b, 11.5, 1.5, { bare: 1 }));
  for (let k = 0; k < 4; k++) { b.at(2.3, G + 9.7, -1.9, k * HP, () => { b.cyl(.13, .85, .78, 0, 0, GALV, { rz: -HP, rt: 3.2, seg: 8 }); b.cyl(.15, .25, .3, 0, 0, 'k', { rz: HP, seg: 6 }); }); b.at(2.3, G + 7.5, -1.9, k * HP + .78, () => b.cyl(.11, .7, .8, 0, 0, GALV, { rz: -HP, rt: 3.2, seg: 8 })); }
  for (let k = 0; k < 3; k++) { const a = k * 2.094 + .4; rod(b, [2.3, G + 8, -1.9], [2.3 + Math.cos(a) * 2.5, G, -1.9 + Math.sin(a) * 2.5], .015, 'k', 3); }
  b.box(.06, 2.0, 1.3, -3.74, G + 1.5, 1.6, 't', { bevel: 0 }); b.box(1.3, 2.0, .06, -.6, G + 1.5, -.13, 't', { bevel: 0 });
  b.at(-2.6, G + 2.6, 1.0, .5, () => dish(b, .9, .8)); whip(b, -.2, G + 2.6, 2.6, 2.2); whip(b, -3.2, G + 2.6, 2.8, 1.5);
  b.box(1.5, .9, .9, 3.4, G + .45, 2.6, RUST, { metal: .4 }); b.cyl(.07, 1.2, 3.9, G + 1.3, 2.6, 'k', { seg: 5 });
  for (let i = 0; i < 5; i++) b.box(.9, .32, .5, -3.6 + i * .95, G + .16, 4.0, i % 2 ? BAG : BAG2, { rough: 1 });
  b.box(1.4, .8, 1.0, .9, G + .4, 3.0, CRATE); b.box(.9, .6, .8, 1.0, G + 1.1, 3.0, CRATE);
  b.meta.h = 11;
}

/* ---------- reactor plants ---------- */
function reactorC(b) {
  /* three containerised microreactors under a weather roof, each with a heat-pipe radiator bank, plus a switchyard */
  const SK = 0xd9d9d2;
  for (const x of [-2.4, 0, 2.4]) P(b, x, -1.1, 0, () => {
    b.box(1.9, 1.9, 4.2, 0, .95, 0, SK, { metal: .35, rough: .55 }); b.box(1.94, .16, 4.24, 0, 1.55, 0, 0x2f5f8a); for (const z of [-1.4, 0, 1.4]) b.box(1.96, 1.7, .06, 0, .95, z, 0xb9bcb8);
    b.cyl(.5, .5, 0, 2.15, -1.2, 0xa8aaa6, { seg: 12, metal: .6 }); b.cyl(.42, .04, 0, 2.42, -1.2, 'k', { seg: 12 });
    for (let i = 0; i < 6; i++) b.box(1.7, .9, .05, 0, 2.4, .1 + i * .3, GALV, { metal: .6 }); b.box(1.8, .08, 1.8, 0, 1.94, .85, 'm');
  });
  b.box(7.4, .12, .12, 0, G + 3.1, -3.3, 'm'); for (const x of [-3.6, 3.6]) b.box(.12, 3.1, .12, x, G + 1.55, -3.3, 'm');
  block(b, 3.0, 2.0, 1.8, -2.2, G, 2.9, TANW, { par: .2, roof: 0x55585a }); b.at(-2.2, G, 3.82, 0, () => mdoor(b));
  for (const x of [1.2, 2.4, 3.6]) { b.box(.8, 1.1, .7, x, G + .55, 2.8, 0x8d9296, { metal: .5 }); for (const s of [-.2, .2]) b.cyl(.05, .6, x + s, G + 1.4, 2.8, 0xcfd2d0, { seg: 6 }); }
  b.box(3.4, .06, .06, 2.4, G + 1.75, 2.8, 'k'); b.box(.9, .5, .04, -3.9, G + 1.2, 3.82, YEL, { bevel: 0 });
  b.meta.h = 3.4;
}
function reactorM(b) {
  /* pebble-bed plant: twin reactor halls, a turbine hall between them and one tall ventilation stack */
  for (const x of [-2.5, 2.5]) { block(b, 2.6, 5.2, 3.4, x, G, -1.6, MCON, { par: .2, roof: MCON2 }); b.cyl(1.05, .7, x, G + 5.55, -1.6, MCON2, { seg: 16 }); b.box(2.7, .22, 3.5, x, G + 3.4, -1.6, RED); b.box(.9, 1.4, .06, x, G + 1.5, .12, 'k', { bevel: 0 }); }
  block(b, 2.6, 3.0, 4.6, 0, G, -1.0, MCON2, { par: .15, roof: MROOF }); for (let i = 0; i < 4; i++) b.box(.5, .9, .06, -.9 + i * .6, G + 2.0, 1.32, 'k', { bevel: 0 });
  b.cyl(.34, 9.4, 3.9, G + 4.7, 2.6, 0xc9c6bc, { seg: 12, rt: .7 }); for (const y of [7.2, 8.6]) b.cyl(.3, .3, 3.9, G + y, 2.6, RED, { seg: 12 }); b.cyl(.5, .4, 3.9, G + .2, 2.6, CONC2, { seg: 12 });
  for (const x of [-3.6, -2.2, -.8]) { b.box(1.1, 1.3, 1.0, x, G + .65, 2.9, 0x8d9296, { metal: .5 }); for (let i = 0; i < 5; i++) b.box(1.16, .05, .1, x, G + .3 + i * .2, 3.42, GALV); for (const s of [-.25, 0, .25]) b.cyl(.05, .7, x + s, G + 1.65, 2.9, 0xcfd2d0, { seg: 6 }); }
  b.box(4.2, .06, .06, -2.2, G + 2.05, 2.9, 'k'); rod(b, [1.2, G + 2.6, 1.2], [3.7, G + 2.6, 2.4], .12, 's', 6);
  P(b, 3.9, -3.9, 0, () => light(b, 3.6)); b.meta.h = 7.5; b.meta.smoke = [[3.9, 9.6, 2.6]];
}

/* ---------- superweapons ---------- */
function superC(b) {
  /* Strategic Uplink: hardened operations bunker, one large tracking dish, radomes and a relay mast */
  block(b, 6.4, 2.6, 4.2, -2.3, G, -2.9, TANW, { par: .3, roof: 0x5a5a52 }); b.box(6.5, .5, 4.3, -2.3, G + .25, -2.9, TAND);
  P(b, -2.3, -.78, 0, () => { wins(b, 4.2, 4, 1.6, { lit: 2 }); b.at(2.5, 0, 0, 0, () => mdoor(b)); b.box(6.2, .08, .5, 0, 2.3, .25, HT, { metal: .4 }); });
  b.at(-4.1, G + 2.9, -3.3, 0, () => radome(b, 1.05, .3)); b.at(-1.4, G + 2.9, -3.2, 0, () => radome(b, .7, .25)); b.at(-.2, G + 2.9, -1.6, 0, () => ac(b, .9));
  for (const [x, z, h] of [[-5.1, -1.3, 1.9], [-3.0, -1.4, 1.4], [-2.2, -4.2, 2.2]]) whip(b, x, G + 2.9, z, h);
  b.at(2.7, G, 1.4, .55, () => { b.cyl(1.7, .5, 0, .25, 0, CONC2, { seg: 14 }); b.cyl(1.2, .12, 0, .56, 0, HT, { seg: 14, metal: .5 }); b.at(0, .6, 0, 0, () => dish(b, 2.8, .95)); });
  b.at(4.1, G, -3.7, 0, () => comms(b, 6.8, 1.1, {}));
  b.at(-4.3, G, 2.4, .3, () => dish(b, 1.1, .6)); b.at(-2.0, G, 3.9, -.5, () => dish(b, .85, .8));
  for (const x of [-.6, .7]) b.at(x, G, 4.6, 0, () => ac(b, 1.1));
  b.box(5.2, .05, .26, 0, G + .2, 2.9, GALV, { ry: .5 }); for (const d of [-.06, .06]) b.box(5.2, .04, .04, d, G + .24, 2.9 + d, 'k', { ry: .5 });
  P(b, 5.3, 5.0, 0, () => light(b, 3.6)); P(b, -5.3, 5.0, 0, () => light(b, 3.6)); P(b, 5.3, -1.2, 0, () => light(b, 3.6));
  b.meta.h = 7.4;
}
function superM(b) {
  /* Rocket Force Complex: a missile erected on its pad beside a service tower, two hardened shelters, blast walls */
  const px = 1.6, pz = 1.2;
  b.cyl(3.3, .3, px, G + .15, pz, MCON2, { seg: 18, rough: .95 }); b.cyl(2.3, .06, px, G + .33, pz, 0x34383a, { seg: 18 }); b.torus(2.75, .05, px, G + .32, pz, YEL, { rx: HP, seg: 24 });
  b.box(1.7, .45, 1.7, px, G + .55, pz, HT, { metal: .5, rough: .5 }); for (const s of [-1, 1]) for (const t of [-1, 1]) rod(b, [px + s * .8, G + .4, pz + t * .8], [px + s * 1.5, G + .3, pz + t * 1.5], .07, 'm', 4);
  b.lathe([[.34, .78], [.56, .82], [.56, 1.1], [.5, 1.4], [.5, 5.4], [.44, 6.3], [.26, 7.3], [.08, 7.9], [.001, 8.05]], px, G, pz, 0xd6d2c2, { axis: 'y', seg: 14, rough: .5 });
  b.cyl(.515, .34, px, G + 5.2, pz, RED, { seg: 14 }); b.cyl(.515, .1, px, G + 3.0, pz, 'k', { seg: 14 }); b.cyl(.515, .1, px, G + 1.5, pz, 'k', { seg: 14 });
  for (let k = 0; k < 4; k++) { const a = k * HP + .78; b.box(.05, .8, .62, px + Math.sin(a) * .74, G + 1.25, pz + Math.cos(a) * .74, OLV, { ry: a, bevel: 0 }); }
  b.at(px - 2.0, G, pz, 0, () => { comms(b, 7.2, 1.15, { bare: 1 }); for (const y of [2.4, 4.4, 6.2]) { b.box(1.5, .08, .5, .9, y, 0, HT, { metal: .5 }); b.box(.06, .5, .5, 1.6, y + .25, 0, YEL, { bevel: 0 }); } });
  block(b, 4.4, 2.3, 3.4, -3.5, G, -3.9, MCON, { par: .25, roof: 0x4a4f4c, rough: .92 }); b.at(-3.5, G, -2.2, 0, () => roll(b, 2.4, 1.9, { open: 0, col: 0x7d858a, frame: HT }));
  block(b, 4.0, 2.3, 3.4, 2.9, G, -3.9, MCON, { par: .25, roof: 0x4a4f4c, rough: .92 }); b.at(2.9, G, -2.2, 0, () => roll(b, 2.4, 1.9, { open: 1, col: 0x7d858a, frame: HT }));
  b.at(-4.7, G + 2.55, -4.3, 0, () => radome(b, .75, .3)); whip(b, -2.4, G + 2.55, -4.6, 2.0); whip(b, 4.1, G + 2.55, -4.5, 1.6);
  b.box(.45, 1.8, 5.2, 5.4, G + .9, 1.2, MCON, { rough: .95 }); b.box(5.0, 1.8, .45, 1.6, G + .9, 5.2, MCON, { rough: .95 }); b.box(.45, 1.4, 3.0, -4.6, G + .7, 2.4, MCON, { rough: .95 });
  for (const [x, z] of [[-3.4, 1.4], [-3.4, 3.2]]) { b.cyl(.55, 1.5, x, G + .75, z, 0xb8bcb8, { seg: 10, metal: .5, rough: .4 }); b.cyl(.2, .2, x, G + 1.6, z, 'm', { seg: 6 }); }
  P(b, -5.4, 5.2, 0, () => light(b, 3.6)); P(b, 5.4, -1.6, 0, () => light(b, 3.6));
  b.meta.h = 8.3;
}
function shahedProp(b) {
  const c = 0xcfc8b0; b.box(.2, .2, 1.5, 0, 0, 0, c); b.box(.14, .14, .34, 0, 0, .9, 'k'); b.box(1.7, .05, .95, 0, 0, -.3, c, { bevel: 0 }); b.box(.9, .05, .5, 0, 0, .35, c, { bevel: 0 });
  for (const s of [-1, 1]) b.box(.05, .34, .4, s * .84, .08, -.55, c, { bevel: 0 }); b.cyl(.13, .12, 0, 0, -.82, 'm', { rx: HP, seg: 6 }); b.box(.7, .03, .06, 0, 0, -.9, WOOD, { bevel: 0 });
}
function superA(b) {
  /* Swarm Foundry: tin assembly shed, rows of launch rails with drones on them, fuel and scrap */
  block(b, 5.8, 2.7, 4.0, -2.7, G, -3.4, TIN, { par: 0, roof: RUST, rough: .7 }); for (let i = 0; i < 7; i++) b.box(.06, 2.7, 4.04, -5.4 + i * .9, G + 1.35, -3.4, 0x7a8286, { bevel: 0 });
  b.box(6.2, .1, 4.5, -2.7, G + 2.8, -3.4, RUST, { rz: .04, rough: .9 }); b.at(-3.6, G, -1.38, 0, () => roll(b, 2.4, 2.1, { open: 1, col: RUST, frame: 'd' })); b.at(-.9, G, -1.38, 0, () => mdoor(b, .9, 1.8, WOOD));
  for (const [x, z] of [[-5.0, .9], [-1.6, .9], [-5.0, 3.6], [-1.6, 3.6]]) b.cyl(.05, 2.3, x, G + 1.15, z, WOOD, { seg: 4 }); b.box(3.8, .05, 3.1, -3.3, G + 2.3, 2.25, TARP, { rx: .07, rough: 1 });
  b.at(-3.3, G, 2.2, .2, () => { b.box(1.7, .1, .9, 0, .8, 0, WOOD); for (const s of [-1, 1]) for (const t of [-1, 1]) b.box(.08, .8, .08, s * .75, .4, t * .35, WOOD); b.at(0, 1.05, 0, [0, .4, 0], () => shahedProp(b)); });
  for (let j = 0; j < 2; j++) for (let i = 0; i < 4; i++) b.at(.6 + i * 1.3, G, -3.2 + j * 3.3, 0, () => {
    rod(b, [0, .15, -1.0], [0, 1.45, 1.0], .05, 'm', 4); rod(b, [0, .05, .9], [0, 1.4, .9], .04, 'm', 4); for (const s of [-1, 1]) rod(b, [s * .5, .05, -.9], [0, .3, -.8], .035, 'm', 4);
    b.at(0, .95, .12, [-.58, 0, 0], () => shahedProp(b));
  });
  b.box(5.6, .04, 6.6, 2.55, G + .02, -1.5, 0x6c5e48, { rough: 1 });
  for (const [x, z] of [[.3, 3.5], [.95, 3.7], [.6, 4.25]]) { b.cyl(.3, .9, x, G + .45, z, [RUST, 0x3c5a6a, 0x6a5a30][Math.round(x * 3) % 3], { seg: 8, metal: .4 }); }
  b.at(3.9, G, 4.0, .4, () => scrap(b, 1.4, 16, 7)); b.at(-5.0, G, 4.9, 0, () => scrap(b, .8, 8, 3));
  whip(b, -4.8, G + 2.8, -4.6, 2.4); whip(b, -1.0, G + 2.8, -2.4, 1.6); b.at(-.6, G + 2.8, -4.4, .6, () => dish(b, .5, .7));
  b.meta.h = 4.2;
}

/* ---------- static defenses and field works ---------- */
function bunker(b, S, f) {
  if (f === 'ashfall') {
    /* dugout: an earth mound over a log roof, sandbags along a firing slit */
    b.sph(1, 0, G, -.2, EARTH, { half: 1, sx: 1.95, sy: 1.0, sz: 1.75, seg: 12, rough: 1 });
    for (let i = -2; i <= 2; i++) b.cyl(.12, 3.1, i * .5, G + .98, .1, i % 2 ? WOOD : 0x7a6044, { rx: HP, seg: 6 });
    b.box(2.2, .3, .08, 0, G + .62, 1.42, 'k'); P(b, 0, 1.6, 0, () => bagWall(b, 2.8, 3)); for (const s of [-1, 1]) b.at(s * 1.55, G, .9, s * .9, () => bagWall(b, 1.2, 2));
    b.box(.5, .35, .03, -1.1, G + .5, 1.88, 't');
    b.meta.h = 1.6; return;
  }
  /* HESCO walls on four sides, a concrete roof slab with sandbags on top and a dark firing slit all round */
  for (const s of [-1, 1]) P(b, s * 1.55, 0, HP, () => hesco(b, 3.8, 1.05, .7)); for (const s of [-1, 1]) P(b, 0, s * 1.55, 0, () => hesco(b, 2.4, 1.05, .7));
  b.box(3.4, .4, 3.4, 0, G + 1.25, 0, 'k'); b.box(4.0, .24, 4.0, 0, G + 1.57, 0, CONC2, { rough: .95 });
  for (const z of [-1.2, 0, 1.2]) b.at(0, G + 1.69, z, 0, () => bagWall(b, 3.4, 1)); b.at(0, G + 1.88, 0, 0, () => bagWall(b, 2.4, 1));
  b.box(.7, .45, .03, -1.0, G + .55, 1.92, 't'); whip(b, 1.5, G + 1.7, -1.5, 1.6);
  b.meta.h = 2.1;
}
function tower(b, S, f) {
  const H = 4.4, col = f === 'ashfall' ? WOOD : f === 'meridian' ? MCON2 : GALV, top = f === 'ashfall' ? TARP : f === 'meridian' ? MROOF : TAND;
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) { rod(b, [sx * 1.35, G, sz * 1.35], [sx * 1.0, G + H, sz * 1.0], .1, col, 5); rod(b, [sx * 1.0, G + H, sz * 1.0], [sx * 1.0, G + H + 1.9, sz * 1.0], .05, col, 4); }
  for (let k = 0; k < 4; k++) b.at(0, G, 0, k * HP, () => { rod(b, [-1.3, .3, 1.3], [1.15, H * .5, 1.18], .04, col, 3); rod(b, [1.3, .3, 1.3], [-1.15, H * .5, 1.18], .04, col, 3); rod(b, [-1.15, H * .5, 1.18], [1.05, H - .1, 1.03], .04, col, 3); });
  b.box(2.5, .14, 2.5, 0, G + H, 0, WOOD); for (let k = 0; k < 4; k++) b.at(0, G + H + .07, 0, k * HP, () => b.at(0, 0, 1.05, 0, () => bagWall(b, 2.2, 3)));
  b.box(2.8, .1, 2.8, 0, G + H + 1.95, 0, top, { rough: .9 }); b.box(.6, .4, .03, 0, G + H + .45, 1.27, 't');
  b.at(0, G, 1.3, 0, () => ladder(b, H)); b.at(.9, G + H + 1.95, -.9, 0, () => whip(b, 0, 0, 0, 1.4));
  b.meta.h = H + 2.1;
}
function traps(b, S, f) {
  const pts = [[-1.1, -1.0], [.9, -1.2], [-.9, .9], [1.15, 1.05]];
  if (f === 'meridian') { for (const [x, z] of pts) b.cyl(.55, 1.05, x, G + .5, z, CONC, { seg: 4, rt: .18, ry: .4, rough: .95 }); for (const [x, z] of [[0, -.1], [-.2, 1.8], [1.8, 0]]) b.cyl(.4, .8, x, G + .38, z, CONC2, { seg: 4, rt: .2, rough: .95 }); b.meta.h = 1.1; return; }
  /* Czech hedgehogs: three steel beams welded across each other */
  const col = f === 'ashfall' ? RUST : 0x5a5e58;
  pts.forEach(([x, z], i) => b.at(x, G, z, i * .7, () => { bar(b, [-.7, 0, 0], [.7, 1.15, 0], .16, .16, col); bar(b, [.7, 0, 0], [-.7, 1.15, 0], .16, .16, col); bar(b, [0, 0, -.7], [0, 1.15, .7], .16, .16, col); bar(b, [0, 1.15, -.7], [0, 0, .7], .16, .16, col); }));
  b.meta.h = 1.2;
}
function mine(b) {
  b.sph(.55, 0, G - .05, 0, EARTH2, { half: 1, sy: .16, seg: 8, rough: 1 }); b.cyl(.34, .12, 0, G + .03, 0, OD, { seg: 10, metal: .3 }); b.cyl(.09, .06, 0, G + .12, 0, 'k', { seg: 6 }); b.box(.04, .04, .04, .2, G + .1, .1, 't');
  b.meta.h = .3;
}
function sandbag(b) {
  P(b, 0, -2.3, 0, () => bagRing(b, 3.0, -.7, .7, 3)); P(b, 0, -1.9, 0, () => bagRing(b, 2.2, -.5, .5, 1));
  b.meta.h = .7;
}
function wire(b) {
  for (let i = 0; i < 16; i++) b.torus(.42, .014, -1.8 + i * .24, G + .42, (i % 2 ? .05 : -.05), GALV, { ry: HP + (i % 2 ? .15 : -.15), seg: 10, metal: .7 });
  for (let i = 0; i < 4; i++) { const x = -1.6 + i * 1.07; for (const s of [-1, 1]) rod(b, [x, G, s * .45], [x + .05, G + .95, s * .5], .025, 0x5a5e58, 3); }
  b.meta.h = .9;
}
function mgnest(b) {
  b.box(3.2, .05, 3.2, 0, G + .025, 0, GRAV, { rough: 1 }); P(b, 0, 0, 0, () => bagRing(b, 1.45, -2.3, 2.3, 4));
  b.at(-1.0, G, -1.0, .5, () => { for (let i = 0; i < 3; i++) b.box(.3, .2, .16, (i % 2) * .34, .1 + (i > 1 ? .2 : 0), 0, OD, { bevel: 0 }); }); b.box(.5, .35, .03, 1.0, G + .5, -1.45, 't');
  const gz = .1, Y = G + 1.0;
  b.part('turret', [0, Y, gz]); b.at(0, G, gz, 0, () => { for (let k = 0; k < 3; k++) rod(b, [0, .95, 0], [Math.sin(k * TAU / 3 + PI) * .45, .05, Math.cos(k * TAU / 3 + PI) * .45], .025, 'm', 4); b.box(.16, .06, .24, 0, .97, .05, 'm'); b.at(0, -.15, -.7, 0, () => crewman(b)); });
  b.part('barrel', [0, Y, gz], 'turret'); b.at(0, G, gz, 0, () => { b.box(.1, .13, .5, 0, 1.0, 0, 'm'); b.cyl(.024, .8, 0, 1.0, .62, 'k', { rx: HP, seg: 6, metal: .7 }); b.box(.12, .14, .16, -.12, .98, .02, OD); });
  b.meta.muzzle = [0, Y, gz + 1.02]; b.meta.recoil = .03; b.meta.h = 1.4;
}

/* ---------- economy: Russian gas compressor station, Korean coal mine, UK equipment support park ---------- */
const GZW = 0xc9ccc8, GZB = 0x2c6cb8, GZY = 0xd8b02a, GZY2 = 0xb8902a;
surf([GZW], 'corrugated');
function valve(b, r = .16, col = GZY) { b.cyl(r, r * 2.2, 0, 0, 0, col, { rz: HP, seg: 8, metal: .4, rough: .5 }); b.cyl(.03, r * 2.4, 0, r * 1.2, 0, 'm', { seg: 4 }); b.torus(r * .9, .025, 0, r * 2.4, 0, RED, { rx: HP, seg: 10 }); }
function cooler(b) {
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) b.box(.1, 1.5, .1, sx * .78, .75, sz * .72, GALV);
  b.box(1.7, .5, 1.6, 0, 1.75, 0, GZW, { metal: .4, rough: .5 }); b.box(1.74, .08, 1.64, 0, 1.52, 0, GZB);
  for (const z of [-.38, .38]) { b.cyl(.34, .08, 0, 2.02, z, 0x30363a, { seg: 12 }); b.torus(.35, .03, 0, 2.04, z, GALV, { rx: HP, seg: 12 }); b.box(.66, .02, .03, 0, 2.06, z, 'm'); b.box(.03, .02, .66, 0, 2.06, z, 'm'); }
  b.box(1.6, .3, .06, 0, 1.2, .76, GALV);
}
function gas(b) {
  /* compressor hall: long, low, pale panels under a blue band and ribbed roof */
  const hz = -2.2, HW = 8.6, HD = 3.0, HE = 2.5;
  b.at(0, G, hz, 0, () => {
    hall(b, HW, HD, HE, .45, GZW, 0x9aa3a8, { ov: .2, cap: GZB });
    for (const s of [-1, 1]) { b.box(HW + .02, .32, .04, 0, HE - .3, s * (HD / 2 + .01), GZB); b.box(HW + .02, .12, .04, 0, .06, s * (HD / 2 + .01), GZB); }
    for (let i = 0; i < 9; i++) b.box(.06, HE - .5, .03, -HW / 2 + .3 + i * (HW - .6) / 8, (HE - .5) / 2 + .12, HD / 2 + .02, 0xb4b8b6);
    b.at(0, 0, HD / 2, 0, () => wins(b, HW - .8, 8, 1.6, { h: .5, w: .55 }));
    for (const x of [-3.2, 3.2]) b.at(x, 0, HD / 2 + .02, 0, () => roll(b, 1.3, 1.7, { col: 0x8a9298 }));
    b.box(2.8, .5, .05, 0, HE - .28, HD / 2 + .06, 't');
  });
  /* paired exhaust stacks with silencers, one pair per compressor */
  for (const x of [-3.0, -1.0, 1.0, 3.0]) for (const s of [-1, 1]) b.at(x + s * .32, G, hz - 1.95, 0, () => {
    b.cyl(.18, 6.4, 0, 3.2, 0, GALV, { seg: 10, metal: .5, rough: .45 }); b.cyl(.3, 1.3, 0, 4.4, 0, 0xb8bcbc, { seg: 10, metal: .4, rough: .5 });
    for (const y of [3.75, 5.05]) b.cyl(.32, .06, 0, y, 0, GZB, { seg: 10 }); b.cyl(.2, .08, 0, 6.42, 0, 'k', { seg: 10 });
    rod(b, [0, 2.9, .2], [0, 2.9, .95], .1, GALV, 6);
  });
  for (const x of [-3.0, -1.0, 1.0, 3.0]) b.box(1.0, .14, .14, x, G + 5.0, hz - 1.95, 'm');
  /* yellow manifolds: lines rise out of the ground, run a header and drop into the hall */
  const mz = .1;
  b.box(8.2, .12, .5, 0, G + .06, mz, CONC2);
  for (let i = 0; i < 4; i++) { const x = -3.0 + i * 2.0; b.tube([[x, G - .1, mz + .1], [x, G + .9, mz + .1], [x, G + 1.0, mz - .3], [x, G + 1.0, hz + HD / 2 - .1]], .13, GZY, { n: 16, seg: 8, metal: .4, rough: .5 }); b.at(x, G + .55, mz + .1, 0, () => valve(b, .16)); for (const s of [-1, 1]) b.box(.08, .9, .08, x + s * .26, G + .5, mz - .5, 'm'); b.box(.6, .06, .1, x, G + .92, mz - .5, 'm'); }
  rod(b, [-4.3, G + .45, mz + .7], [4.0, G + .45, mz + .7], .17, GZY, 10);
  for (let i = 0; i < 5; i++) { const x = -3.9 + i * 1.95; b.box(.14, .4, .3, x, G + .2, mz + .7, CONC2); }
  for (const x of [-2.0, .0, 2.0]) b.at(x, G + .45, mz + .7, 0, () => { b.cyl(.06, .5, 0, .3, 0, GZY2, { seg: 6 }); b.torus(.14, .022, 0, .58, 0, RED, { rx: HP, seg: 10 }); });
  /* air coolers on stilts */
  for (let i = 0; i < 4; i++) P(b, -3.9 + i * 1.85, 2.85, 0, () => cooler(b));
  rod(b, [-4.8, G + 1.3, 2.85], [1.6, G + 1.3, 2.85], .1, GZY, 8);
  /* control building, flag */
  P(b, 3.6, 2.6, 0, () => { block(b, 2.2, 2.0, 2.2, 0, 0, 0, 0xe4e2da, { par: .2, parCol: GZB, roof: 0x55585a }); b.box(2.24, .26, 2.24, 0, 1.6, 0, GZB); b.at(0, 0, 1.1, 0, () => { wins(b, 1.8, 3, 1.05, { h: .55, w: .4, lit: 2 }); b.at(.7, 0, .01, 0, () => mdoor(b, .5, 1.0, 0x4a5a6a)); }); b.at(1.1, 0, 0, HP, () => wins(b, 1.6, 2, 1.05, { h: .55, w: .45 })); b.at(-.4, 2.2, -.4, 0, () => ac(b, .7)); b.cyl(.02, 1.4, .7, 2.9, .5, 'k', { seg: 3 }); });
  P(b, 3.1, 4.6, 0, () => flag(b, 4.0, 1.1));
  /* pig receiver: a fat barrel with a quick-opening closure on a skid */
  P(b, .4, 4.35, 0, () => { b.box(2.6, .12, .7, 0, .06, 0, CONC2); rod(b, [-1.4, .55, 0], [.6, .55, 0], .2, GZY, 10); b.cyl(.3, .7, .9, .55, 0, GZY, { rz: HP, seg: 12, metal: .4 }); b.cyl(.36, .12, 1.28, .55, 0, GZY2, { rz: HP, seg: 12 }); b.torus(.2, .03, 1.37, .55, 0, RED, { ry: HP, seg: 10 }); for (const x of [-.8, .2, .9]) b.box(.12, .45, .3, x, .26, 0, 'm'); b.at(-.4, .75, 0, 0, () => valve(b, .12)); });
  /* flare: white-red striped vent stack, guyed */
  P(b, -4.2, 4.1, 0, () => { b.box(.8, .3, .8, 0, .15, 0, CONC2); b.cyl(.13, 6.6, 0, 3.4, 0, WHT, { seg: 8 }); for (let i = 0; i < 4; i++) b.cyl(.14, .5, 0, 4.3 + i * .6, 0, RED, { seg: 8 }); b.cyl(.2, .3, 0, 6.8, 0, 'm', { seg: 8 }); guys(b, 5.2, 1.0, 3, .3, .02); });
  /* fence on the open sides, lights */
  P(b, 4.85, .2, HP, () => cfence(b, 3.0, 1.2));
  P(b, -4.6, -.6, HP, () => light(b, 3.6)); P(b, 2.4, 4.6, PI, () => light(b, 3.6));
  b.meta.h = 6;
}

/* ---------- Korean coal mine: adit in a bank, headframe over the shaft, tipple and heap ---------- */
const COAL = 0x1d1d1f, COAL2 = 0x2c2b2a, RUSTK = 0x7a4630, KCON = 0x8c8a80;
surf([KCON], 'concrete');
function minecar(b, load) {
  b.box(.62, .08, .9, 0, .16, 0, 'k'); for (const s of [-1, 1]) for (const z of [-.3, .3]) b.cyl(.12, .06, s * .26, .12, z, 'k', { rz: HP, seg: 8 });
  b.loft([{ at: .2, pts: [[-.3, -.42], [.3, -.42], [.3, .42], [-.3, .42]] }, { at: .6, pts: [[-.36, -.48], [.36, -.48], [.36, .48], [-.36, .48]] }], 0, 0, 0, RUSTK, { axis: 'y', crease: .3, open: 1 });
  b.box(.66, .03, .9, 0, .21, 0, RUSTK);
  if (load) b.at(0, .56, 0, HP, () => heap(b, .44, .32, (u, v) => .2 + .05 * Math.sin(u * 4) * Math.cos(v * 3), COAL));
}
function pit(b) {
  /* the hillside: an earth and rock bank across the back left, turf on top */
  const bank = [[-5, -5], [1.0, -5], [1.0, -3.4], [.2, -1.6], [-5, -1.6]], sl = (k, f) => bank.map(q => [q[0] < 0 ? q[0] : q[0] - k * .6, q[1] > -4 ? q[1] - k : q[1]]);
  b.loft([{ at: 0, pts: sl(0) }, { at: 1.4, pts: sl(.55) }, { at: 2.6, pts: sl(1.4) }], 0, G, 0, EARTH, { axis: 'y', rough: 1, crease: .5 });
  b.loft([{ at: 2.6, pts: sl(1.4) }, { at: 2.9, pts: sl(1.9) }], 0, G, 0, 0x5a6236, { axis: 'y', rough: 1, crease: .9 });
  for (const [x, z, r] of [[-4.4, -2.1, .5], [-.4, -2.2, .4], [.7, -2.8, .45], [-3.3, -2.15, .35]]) b.sph(r, x, G + r * .6, z, 0x6a6052, { sy: .7, seg: 6 });
  /* adit: concrete portal, timber sets inside, rails out to the yard */
  P(b, -2.2, -2.0, 0, () => {
    b.box(2.4, 2.3, .5, 0, 1.15, .1, KCON); b.box(2.7, .3, .7, 0, 2.35, .12, KCON);
    b.loft([{ at: .3, pts: arc(1.5, 1.75, 10) }, { at: .4, pts: arc(1.5, 1.75, 10) }], 0, 0, 0, 0x0c0c0d);
    for (const s of [-1, 1]) b.box(.3, 2.2, .2, s * 1.05, 1.1, .4, KCON);
    for (const d of [.0, -.25]) { for (const s of [-1, 1]) b.box(.12, 1.3, .12, s * .6, .65, d, WOOD); b.box(1.32, .12, .14, 0, 1.32, d, WOOD); }
    b.box(1.6, .38, .05, 0, 2.18, .48, RED); for (let i = 0; i < 5; i++) b.box(.2, .2, .02, -.6 + i * .3, 2.18, .51, WHT);
  });
  b.at(-2.2, G, 0, 0, () => { for (const s of [-1, 1]) rod(b, [s * .26, .05, -2.0], [s * .26, .05, 3.6], .03, 'm', 4); for (let i = 0; i < 14; i++) b.box(.8, .05, .14, 0, .02, -1.8 + i * .4, WOOD); });
  P(b, -2.2, 1.0, 0, () => minecar(b, 1)); P(b, -2.2, 2.05, 0, () => minecar(b, 1)); P(b, -2.2, 3.1, 0, () => minecar(b, 0));
  /* tipping end and the coal heap */
  P(b, -2.2, 4.1, 0, () => { b.box(1.2, .5, .3, 0, .25, 0, KCON); });
  P(b, -.3, 3.6, .3, () => heap(b, 1.6, 1.2, (u, v) => 1.1 + .15 * Math.sin(u * 5) * Math.cos(v * 4), COAL, { }));
  P(b, -4.0, 3.5, 0, () => heap(b, .9, .8, (u, v) => .6 + .1 * Math.cos(u * 6), COAL2, {}));
  /* headframe over the shaft: steel A-frame, sheave wheels, backstay to the winding house */
  const hx = 2.4, hz = -1.0, H = 6.2;
  P(b, hx, hz, 0, () => {
    b.box(2.2, .3, 2.2, 0, .15, 0, KCON); b.box(1.3, .02, 1.3, 0, .31, 0, 'k');
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) rod(b, [sx * .9, .3, sz * .9], [sx * .45, H, sz * .3], .09, RUSTK, 6);
    for (let i = 1; i < 5; i++) { const y = .3 + i * (H - .3) / 5, w = .9 - .45 * i / 5, d = .9 - .6 * i / 5; for (const s of [-1, 1]) { rod(b, [-w, y, s * d], [w, y, s * d], .045, RUSTK, 4); rod(b, [s * w, y, -d], [s * w, y, d], .045, RUSTK, 4); } }
    for (const s of [-1, 1]) { rod(b, [-.85, .4, s * .85], [.5, H * .55, s * .5], .035, RUSTK, 4); }
    b.box(1.2, .22, .9, 0, H, 0, RUSTK); b.box(1.3, .06, 1.0, 0, H + .3, 0, 'm');
    for (const x of [-.32, .32]) { b.torus(.55, .05, x, H + .58, 0, 0x3c3e40, { ry: HP, seg: 16 }); for (let k = 0; k < 4; k++) b.box(.04, 1.05, .04, x, H + .58, 0, 'm', { rx: k * PI / 4 }); b.cyl(.08, .14, x, H + .58, 0, 'm', { rz: HP, seg: 6 }); }
    for (const sz of [-1, 1]) rod(b, [0, H + .1, sz * .2], [0, .4, -2.6 + sz * .3], .1, RUSTK, 6);
    b.box(.8, 1.0, .8, 0, .8, 0, 0x5a5550); b.box(.5, .7, .04, 0, .6, .41, 'k');
    b.box(.5, .2, .03, 0, H - .5, .32, 't');
  });
  /* winding-engine house with ropes up to the sheaves */
  P(b, 2.6, -3.9, 0, () => { block(b, 3.0, 2.4, 1.9, 0, 0, 0, 0x9a8f80, { par: .2, roof: 0x4a4a46 }); b.at(0, 0, .95, 0, () => { wins(b, 2.4, 3, 1.5, { h: .7, w: .5 }); mdoor(b, .7, 1.4, 0x4a5a4e); }); b.at(1.2, 2.6, -.4, 0, () => vent(b, .2, .9)); b.box(.6, .6, .1, -.9, 2.15, .96, 0xc4c0b4); });
  for (const x of [hx - .32, hx + .32]) rod(b, [x - .2, G + 2.0, -3.0], [x, G + H + .8, hz - .1], .015, 'k', 3);
  /* conveyor gallery up to a tipple bin over the loading road */
  const c0 = [hx - .2, G + .5, .2], c1 = [3.6, G + 3.0, 3.0];
  bar(b, c0, c1, .5, .1, RUSTK); bar(b, [c0[0], c0[1] + .55, c0[2]], [c1[0], c1[1] + .55, c1[2]], .7, .06, 0x6a6e70);
  for (const s of [-1, 1]) bar(b, [c0[0] + s * .3, c0[1] + .25, c0[2]], [c1[0] + s * .3, c1[1] + .25, c1[2]], .03, .5, 0x8a7a68);
  for (const t of [.35, .7]) { const x = c0[0] + (c1[0] - c0[0]) * t, y = c0[1] + (c1[1] - c0[1]) * t, z = c0[2] + (c1[2] - c0[2]) * t; for (const s of [-1, 1]) rod(b, [x + s * .3, G, z], [x + s * .3, y, z], .05, RUSTK, 4); }
  P(b, 3.6, 3.3, 0, () => {
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) rod(b, [sx * .7, 0, sz * .6], [sx * .6, 2.6, sz * .55], .08, RUSTK, 6);
    b.box(1.6, 1.2, 1.4, 0, 3.2, 0, 0x8a7a68); b.loft([{ at: 2.6, pts: [[-.8, -.7], [.8, -.7], [.8, .7], [-.8, .7]] }, { at: 1.9, pts: [[-.2, -.2], [.2, -.2], [.2, .2], [-.2, .2]] }], 0, 0, 0, RUSTK, { axis: 'y', crease: .3 });
    b.box(1.7, .1, 1.5, 0, 3.85, 0, 0x4a4a46); b.box(.06, 1.2, .06, .5, 3.2, .71, 'm');
    heap(b, .5, .4, (u, v) => .25 + .05 * Math.cos(u * 5), COAL);
  });
  /* pit props and a hand cart */
  P(b, -4.2, -.6, .2, () => { for (let r = 0; r < 3; r++) for (let i = 0; i < 4 - r; i++) b.cyl(.13, 1.8, (i - (3 - r) / 2) * .27, .13 + r * .23, 0, i % 2 ? WOOD : 0x7a5e3e, { rx: HP, seg: 6 }); });
  P(b, -.4, 1.2, .6, () => { b.box(.6, .3, .9, 0, .4, 0, WOOD); for (const s of [-1, 1]) b.cyl(.25, .05, s * .32, .25, 0, 'k', { rz: HP, seg: 8 }); rod(b, [0, .4, .45], [0, .7, 1.2], .025, WOOD, 4); });
  /* red slogan board on the bank */
  P(b, -1.6, -3.8, 0, () => { for (const x of [-1.2, 0, 1.2]) b.box(.08, 1.1, .08, x, 2.6 + .55, 0, 'm'); b.box(3.0, .7, .06, 0, 3.55, .04, RED); for (let i = 0; i < 7; i++) b.box(.26, .3, .02, -1.08 + i * .36, 3.55, .08, WHT); });
  P(b, 4.5, .9, -HP, () => light(b, 3.6)); P(b, -4.6, 1.2, HP, () => light(b, 3.4));
  P(b, 3.15, 4.6, 0, () => flag(b, 3.8, 1.05));
  b.meta.h = 7;
}

/* ---------- UK equipment support park: REME clamshell, replacement vehicles, containers, HESCO ---------- */
const DTAN = 0xb3a179, DTAN2 = 0x9a8a66, FABR = 0xb9ad8c;
surf([FABR], 'fabric');
function wheels(b, xs, zs, r = .24, y = 0) { for (const x of xs) for (const z of zs) b.cyl(r, .2, x, y + r, z, 'k', { rz: HP, seg: 8 }); }
function mastiff(b, col = DTAN) {
  b.loft([{ at: -1.3, pts: [[-.4, .28], [.4, .28], [.5, .6], [.5, 1.35], [-.5, 1.35], [-.5, .6]] }, { at: 1.05, pts: [[-.4, .28], [.4, .28], [.5, .6], [.5, 1.35], [-.5, 1.35], [-.5, .6]] }, { at: 1.42, pts: [[-.36, .5], [.36, .5], [.46, .7], [.42, 1.1], [-.42, 1.1], [-.46, .7]] }], 0, 0, 0, col, { crease: .4 });
  b.box(.84, .22, .05, 0, 1.18, 1.19, GL, { rx: -.2 }); for (const s of [-1, 1]) b.box(.03, .2, .44, s * .51, 1.12, .8, GL);
  b.box(.9, .06, 2.2, 0, 1.38, -.15, DTAN2); b.box(.26, .18, .3, 0, 1.5, .4, 'd'); b.box(.24, .05, .14, 0, 1.49, .58, 'm');
  wheels(b, [-.48, .48], [-1.0, -.25, .85]); b.box(.74, .5, .05, 0, .9, -1.33, DTAN2);
}
function foxhound(b, col = DTAN) {
  b.loft([{ at: -.95, pts: [[-.38, .3], [.38, .3], [.44, .55], [.4, 1.15], [-.4, 1.15], [-.44, .55]] }, { at: .55, pts: [[-.38, .3], [.38, .3], [.44, .55], [.4, 1.15], [-.4, 1.15], [-.44, .55]] }, { at: 1.1, pts: [[-.32, .35], [.32, .35], [.42, .55], [.34, .75], [-.34, .75], [-.42, .55]] }], 0, 0, 0, col, { crease: .4 });
  b.box(.7, .26, .05, 0, .95, .67, GL, { rx: -.5 }); for (const s of [-1, 1]) b.box(.03, .2, .5, s * .41, .95, .2, GL);
  wheels(b, [-.44, .44], [-.62, .7], .23);
}
function mansv(b, col = DTAN) {
  b.box(.92, .82, .78, 0, .86, 1.15, col); b.box(.8, .28, .04, 0, 1.0, 1.55, GL); b.box(.94, .08, .8, 0, 1.3, 1.15, DTAN2);
  b.box(.9, .14, 2.6, 0, .45, -.35, 'd'); b.box(.96, .12, 2.1, 0, .62, -.6, DTAN2); for (const s of [-1, 1]) b.box(.03, .3, 2.1, s * .48, .8, -.6, DTAN2);
  b.at(.0, .68, .45, 0, () => { b.cyl(.12, .4, 0, .2, 0, YEL, { seg: 6 }); rod(b, [0, .4, 0], [0, .9, -1.4], .07, YEL, 4); });
  b.box(.8, .5, .9, 0, .95, -1.2, 0x7a6e52);
  wheels(b, [-.44, .44], [1.1, -.6, -1.3], .26);
}
function wrecker(b) {
  b.box(.95, .9, .9, 0, .9, 1.25, DTAN); b.box(.84, .3, .04, 0, 1.05, 1.71, GL); b.box(.96, .18, 3.0, 0, .45, -.2, 'd');
  b.box(.9, .5, 1.6, 0, .85, -.6, DTAN2); b.box(.3, .4, .3, 0, 1.3, -.4, YEL);
  rod(b, [0, 1.4, -.4], [0, 2.6, -1.9], .1, YEL, 4); rod(b, [0, 2.6, -1.9], [0, 1.0, -2.0], .012, 'k', 3); b.box(.18, .22, .1, 0, .9, -2.0, 'k');
  b.box(.5, .1, .3, 0, .3, -1.75, 'm'); wheels(b, [-.46, .46], [1.25, -.5, -1.2], .26);
}
function uor(b) {
  /* HESCO along the back and the east side */
  P(b, 0, -4.55, 0, () => hesco(b, 9.6, 1.3, .9)); P(b, 4.55, -.6, HP, () => hesco(b, 7.0, 1.3, .9));
  /* REME clamshell: tensioned fabric over steel ribs, open at the front with a Mastiff on the lift */
  b.at(-2.2, G, -1.6, 0, () => {
    vault(b, 4.8, 3.3, 5.2, FABR, { ribs: 6, ribCol: 0x7f7a6a, n: 14 });
    b.loft([{ at: 2.55, pts: arc(4.3, 2.95, 14) }, { at: 2.62, pts: arc(4.3, 2.95, 14) }], 0, 0, 0, 0x26282a, { crease: .9 });
    b.box(2.2, .35, .05, 0, 3.1, 2.62, 't');
    for (const s of [-1, 1]) for (const z of [2.3, 4.0]) b.box(.14, 1.1, .14, s * .75, .55, z, YEL); for (const s of [-1, 1]) b.box(.3, .08, 2.4, s * .5, .62, 3.15, 0x3a3d40);
    b.at(0, .66, 3.15, 0, () => mastiff(b, DTAN2));
    b.box(1.6, .05, .9, 0, .03, -1.2, 'k');
  });
  /* replacement vehicles in ranks */
  P(b, 1.1, -2.4, 0, () => mastiff(b)); P(b, 2.45, -2.4, 0, () => mastiff(b)); P(b, 3.8, -2.4, 0, () => mastiff(b));
  P(b, 1.1, .6, 0, () => foxhound(b)); P(b, 2.45, .6, 0, () => foxhound(b)); P(b, 3.8, .7, 0, () => mansv(b));
  b.box(4.0, .02, .06, 2.45, G + .01, -.9, WHT); for (const x of [.4, 1.78, 3.12, 4.45]) b.box(.06, .02, 5.2, x, G + .01, -1.0, WHT);
  /* wrecker */
  P(b, -.4, 2.6, -.7, () => wrecker(b));
  /* spares containers and container offices */
  P(b, -4.25, 3.2, 0, () => { container(b, 0xd8d4c8, 3.0); b.at(.76, 0, 0, HP, () => { wins(b, 2.0, 2, 1.0, { h: .4, w: .5, lit: 1 }); b.at(.7, 0, .01, 0, () => mdoor(b, .5, 1.1)); }); b.at(0, 1.6, -.6, 0, () => ac(b, .5)); });
  P(b, 3.4, 3.8, HP, () => { container(b, 0x6b7a4a, 2.4); b.at(0, 1.6, 0, 0, () => container(b, 0x8a7a5a, 2.4)); });
  P(b, 1.4, 4.1, 0, () => { pallet(b, DTAN2, .7); b.at(-1.2, 0, .2, 0, () => tires(b, 3)); });
  P(b, 4.6, 2.3, 0, () => flag(b, 3.8, 1.2)); P(b, -4.6, -1.6, HP, () => light(b, 3.8)); P(b, 1.0, 4.7, PI, () => light(b, 3.6));
  P(b, -.4, -3.9, 0, () => genset(b, 0x5a6448));
  b.meta.h = 3.6;
}

const ROLE = {
  hq(b, S, f) { (HQ[f] || (() => PH(b, f, 'hq', 5)))(b, S); },
  power(b, S, f) { (POWER[f] || (() => PH(b, f, 'power', 5)))(b, S); },
  depot(b, S, f) { (DEPOT[f] || (() => PH(b, f, 'depot', 4)))(b, S); },
  barracks(b, S, f) { (BARRACKS[f] || (() => PH(b, f, 'barracks', 4)))(b, S); },
  factory(b, S, f) { (FACTORY[f] || (() => PH(b, f, 'factory', 5)))(b, S); },
  airfield,
  tech(b, S, f) { (TECH[f] || (() => PH(b, f, 'tech', 4)))(b, S); },
  turret(b, S, f) { (TURRET[f] || (() => PH(b, f, 'turret', 2)))(b, S); },
  aa(b, S, f) { (AA[f] || (() => PH(b, f, 'aa', 2)))(b, S); },
  derrick,
  fb_cram: fbCram, fb_tow: fbTow, fb_radar: fbRadar, dropzone, relay,
  heavy, cyber, pillbox, wolfbay,
  tunnel, market, ied, decoy,
  refinery, fort, gas, pit, uor,
  bunker, tower, traps, mine, sandbag, wire, mgnest,
  super(b, S, f) { ({ coalition: superC, meridian: superM, ashfall: superA })[f](b); },
  intel(b, S, f) { if (f === 'ashfall') propTower(b); else launchPad(b, f); },
  power2(b, S, f) { (f === 'meridian' ? reactorM : reactorC)(b); },
};

/* each side's own buildings, keyed by role (or mdl): (b, S, faction) => {}. Whatever is missing falls back to ROLE. */
const OWN = {
  uk: UK,
  coalition: US,
  russia: RUSSIA,
  korea: KOREA,
  meridian: CHINA,
  ashfall: ASHFALL,
};
/* the toolbox, for the files in buildings/ (use these inside functions only: the import is circular) */
export {
  BB, G, P, T, GL, LIT, WARM, CAMO, lamp, CONC, CONC2, ASPH, RUST, TIN, MUD, MUD2, TARP, SAND, CRATE, RED, YEL, WHT, TANW, TAND, FAB, HES, DIRT, ROOF, OLV, MCON, MCON2, BRICK, MROOF, CIND, WOOD, BAG, BAG2, GALV, ORG, GRAV, PADC, OD, EARTH, EARTH2, HT,
  rod, bar, rb, arc, corr, hall, onRoof, vault, vpanel, shell, spanel, block, wins, mdoor, roll, ac, vent, ladder, stairs, rail, lattice, guys, whip, comms, radome, dish, panel, tank, htank, genset, gensetS, tyre, wheels, hesco, bag, bagWall, bagRing, twall, jersey,
  container, crates, pallet, drum, tires, flag, light, sheet, net, scrap, heap, forklift, bowser, trolley, star, cfence, ctower, chimney, stack, xfmr, coil, lean, fbPit, crewman, crewGunner, crewRider,
};

/* roles that stand on bare ground: no base slab */
const NOSLAB = ['derrick', 'tunnel', 'ied', 'decoy', 'civ', 'traps', 'mine', 'sandbag', 'wire', 'mgnest'];
const cache = new Map();
export function bldModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = def.f ? F[def.f] : { dark: 0x2e3236 }, b = new BB(f.dark, 2.4), S = def.size * CS, D = (def.deep ?? def.size) * CS; b.fac = def.f;
  const role = def.mdl || def.role, own = (OWN[def.f] || {})[role] || FIELD[role] || (!def.f && siteOf(role)), slab = (OWN[def.f] || {}).slab;
  if (!NOSLAB.includes(def.role) && slab !== false && !(own && own.bare)) b.box(S * .98, 2.2, D * .98, 0, -1.0, 0, slab ?? (def.f === 'ashfall' ? 0x8a7a5e : def.role === 'airfield' ? CONC2 : CONC), { rough: .95 });
  /* the UK builds in the US style, Russia and North Korea in the Chinese one; paint and colours stay their own */
  const st = def.f && F[def.f] && F[def.f].style || def.f;
  if (own) own(b, S, def.f, def); else (ROLE[role] || ((b, S, f) => PH(b, f, def.role, 3)))(b, S, st);
  m = b.build(); cache.set(def.id, m); return m;
}
