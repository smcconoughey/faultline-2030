import { MB, S as K } from './kit.js';
import { F, CS } from './data.js';
import { HP, PI, TAU } from './util.js';

const CONC = 0x9a9890, CONC2 = 0x7f7d76, ASPH = 0x3c3d40, RUST = 0x7a4a30, TIN = 0x8f989c, MUD = 0xb89c6e, MUD2 = 0xa0855c, TARP = 0x4f7386, SAND = 0xb9a67c, CRATE = 0x8f7038, RED = 0xa83226, YEL = 0xd9c040, WHT = 0xe8e2c0;
const TANW = 0xb9a682, TAND = 0x978660, FAB = 0xa69a78, HES = 0xa89c80, DIRT = 0x86704e, ROOF = 0x56564f, OLV = 0x4d5a44, MCON = 0x8d9186, MCON2 = 0x6f756a, BRICK = 0x84503c, MROOF = 0x4c5a4a, CIND = 0x9b968c, WOOD = 0x6a5038, BAG = 0xa8946c, BAG2 = 0x97835c, GALV = 0x8d9296;
const lamp = c => [c, 0, 0, 0, 1.5, .3], GL = [0x1c3a4c, 0, 0, .9, 0, .08], LIT = [0x8fc0dc, 0, 0, .3, .16, .15], WARM = [0xffd890, 0, 0, 0, .3, .3], G = .1;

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
function flag(b, h = 4.5, w = 1.4) {
  b.box(.34, .16, .34, 0, .08, 0, CONC2); b.cyl(.04, h, 0, h / 2, 0, 's', { seg: 5 }); b.sph(.07, 0, h + .04, 0, 's', { seg: 6 });
  const st = []; for (let i = 0; i <= 4; i++) { const z = Math.sin(i * 1.6) * .07; st.push({ at: .05 + i * w / 4, pts: [[z - .015, -.44], [z + .015, -.44], [z + .015, .42 - i * .012], [z - .015, .42 - i * .012]] }); } b.loft(st, 0, h - .5, 0, 't', { axis: 'x', crease: 1.3, rough: .8 });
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

const ROLE = {
  hq(b, S, f) { (HQ[f] || (() => PH(b, f, 'hq', 5)))(b, S); },
  power(b, S, f) { (POWER[f] || (() => PH(b, f, 'power', 5)))(b, S); },
  depot(b, S, f) { (DEPOT[f] || (() => PH(b, f, 'depot', 4)))(b, S); },
  barracks(b, S, f) { (BARRACKS[f] || (() => PH(b, f, 'barracks', 4)))(b, S); },
  factory(b, S, f) { (FACTORY[f] || (() => PH(b, f, 'factory', 5)))(b, S); },
  derrick(b, S) { PH(b, 0, 'derrick', 3); },
};

const cache = new Map();
export function bldModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = def.f ? F[def.f] : { dark: 0x2e3236 }, b = new BB(f.dark, 2.4), S = def.size * CS;
  if (def.role !== 'derrick') b.box(S * .98, 2.2, S * .98, 0, -1.0, 0, def.f === 'ashfall' ? 0x8a7a5e : def.role === 'airfield' ? CONC2 : CONC, { rough: .95 });
  (ROLE[def.role] || ((b, S, f) => PH(b, f, def.role, 3)))(b, S, def.f);
  m = b.build(); cache.set(def.id, m); return m;
}
