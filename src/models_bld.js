import { MB, S as K } from './kit.js';
import { F, CS } from './data.js';
import { HP, PI, TAU } from './util.js';

const CONC = 0x9a9890, CONC2 = 0x7f7d76, ASPH = 0x3c3d40, RUST = 0x7a4a30, TIN = 0x8f989c, MUD = 0xb89c6e, MUD2 = 0xa0855c, TARP = 0x4f7386, SAND = 0xb9a67c, CRATE = 0x8f7038, RED = 0xa83226, YEL = 0xd9c040, WHT = 0xe8e2c0;
const TANW = 0xb9a682, TAND = 0x978660, FAB = 0xa69a78, HES = 0xa89c80, DIRT = 0x86704e, ROOF = 0x56564f, OLV = 0x4d5a44, MCON = 0x8d9186, MCON2 = 0x6f756a, BRICK = 0x84503c, MROOF = 0x4c5a4a, CIND = 0x9b968c, WOOD = 0x6a5038, BAG = 0xa8946c, BAG2 = 0x97835c, GALV = 0x8d9296;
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
    const R = G + 2.6; b.at(-1.75, R, -1.25, 0, () => radome(b, 1.65, .5)); b.at(1.1, R, .3, 0, () => radome(b, .62, .3));
    b.part('radar', [1.2, R + .05, -2.2]); b.at(1.2, R + .05, -2.2, 0, () => { b.cyl(.2, .5, 0, .25, 0, 'm', { seg: 8 }); b.at(0, .4, 0, 0, () => panel(b, 1.7, 1.1, .3)); }); b.part('body');
    b.at(1.25, R + .05, -.9, 0, () => ac(b, .9)); b.box(1.5, .06, .9, .9, R + .08, -3.0 + 2.35, 't'); b.tube([[1.2, R + .1, -1.9], [.6, R + .1, -1.5], [.2, R + .1, -.6], [.7, R + .1, .2]], .04, 'k', { seg: 4 });
    /* dish farm, mast, power */
    P(b, 3.05, 1.9, .5, () => dish(b, .95, .85)); P(b, 3.1, -.2, 2.2, () => dish(b, .6, 1.0)); P(b, 3.1, -2.4, 0, () => genset(b)); b.tube([[2.6, G + .06, -2.2], [2.2, G + .06, -1.6], [2.04, G + .3, -1.5]], .04, 'k', { seg: 4 });
    P(b, -2.9, 2.9, 0, () => comms(b, 6.2, .8, { guy: .85, ga: 1.2 })); P(b, -.9, 3.6, 0, () => jersey(b, 3.0)); P(b, -3.72, -.9, HP, () => twall(b, 5, 2.0)); P(b, 3.5, 3.5, -2.4, () => light(b, 3.4));
    b.meta.h = 6;
  },
};
const TURRET = {
  coalition(b) {
    /* land-based close-in weapon on a trailer between bastion walls */
    for (const s of [-1, 1]) P(b, s * 1.66, 0, HP, () => hesco(b, 3.4, .9, .56)); b.box(2.2, .16, 3.4, 0, .5, 0, 'm'); b.box(2.1, .06, 3.3, 0, .61, 0, TAND, { metal: .3 }); for (const s of [-1, 1]) { for (const z of [-1.25, -.7]) tyre(b, s * .95, .36, z, .26, .22); for (const z of [-1.55, 1.5]) { b.box(.5, .1, .12, s * 1.1, .5, z, 'm'); b.cyl(.05, .4, s * 1.3, .3, z, 's', { seg: 5 }); b.box(.26, .05, .26, s * 1.3, .12, z, 'm'); } }
    rb(b, 1.0, .7, .6, -.4, 1.0, -1.3, 'p', .05); b.box(.5, .5, .5, .6, .9, -1.35, 'd'); for (const s of [-1, 1]) bar(b, [s * .8, .5, 1.7], [0, .45, 2.5], .1, .1, 'm'); b.cyl(.05, .4, 0, .3, 2.4, 's', { seg: 5 });
    b.part('turret', [0, .7, 0]); b.lathe([[.001, 0], [.78, 0], [.78, .12], [.62, .2], [.62, .4], [.001, .4]], 0, .66, 0, 'p', { axis: 'y', seg: 16 });
    for (const s of [-1, 1]) { b.ext([[-.55, 1.0], [.5, 1.0], [.34, 2.05], [.12, 2.2], [-.2, 2.05]], .12, s * .6, 0, 0, 'p', { bevel: .02 }); rb(b, .28, .8, .72, s * .82, 1.52, -.05, 'p', .05); for (let i = 0; i < 3; i++) b.box(.04, .06, .1, s * .97, 1.25 + i * .25, .2, 'm'); b.box(.3, .04, .5, s * .82, 1.94, -.05, 'd'); }
    b.box(1.1, .2, 1.0, 0, 1.1, -.05, 'p'); b.box(.9, .5, .3, 0, 1.4, -.5, 'p');
    b.part('barrel', [0, 1.9, 0], 'turret');
    b.lathe([[.001, 0], [.36, 0], [.43, .08], [.43, 1.2], [.4, 1.42], [.3, 1.62], [.15, 1.74], [.001, 1.78]], 0, 2.12, -.18, 'w', { axis: 'y', seg: 16, rough: .35 }); b.cyl(.44, .06, 0, 2.5, -.18, 0xb8bcc0, { seg: 16 }); b.cyl(.44, .06, 0, 3.2, -.18, 0xb8bcc0, { seg: 16 });
    rb(b, .56, .46, .9, 0, 1.78, .12, 'p', .08); b.cyl(.34, .5, 0, 1.5, -.25, 'm', { rz: HP, seg: 12 }); b.tube([[.2, 1.4, .0], [.3, 1.5, .3], [.2, 1.7, .45]], .07, 'd', { seg: 5 });
    b.cyl(.16, .5, 0, 1.75, .75, 'm', { rx: HP, seg: 10 }); for (let k = 0; k < 6; k++) b.cyl(.032, 1.2, Math.sin(k * TAU / 6) * .085, 1.75 + Math.cos(k * TAU / 6) * .085, 1.5, 'm', { rx: HP, seg: 5 }); for (const z of [1.3, 1.9, 2.06]) b.cyl(.13, .07, 0, 1.75, z, 'm', { rx: HP, seg: 10 });
    for (const s of [-1, 1]) { rod(b, [s * .26, 1.95, .5], [s * .34, 2.6, -.05], .03, 'p', 4); rod(b, [s * .26, 1.95, -.3], [s * .34, 2.6, -.2], .03, 'p', 4); }
    rb(b, .3, .34, .44, .58, 2.95, -.05, 'w', .06); b.cyl(.09, .04, .58, 2.95, .18, GL, { rx: HP, seg: 8 }); b.box(.2, .1, .2, .46, 2.9, -.1, 'm'); b.box(.5, .08, .3, 0, 3.92, -.18, 't', { rough: .5 }); b.cyl(.3, .03, 0, 3.9, -.18, 't', { seg: 12 });
    b.meta.muzzle = [0, 1.75, 2.1]; b.meta.recoil = .04; b.meta.h = 3.6;
  },
};
const AA = {
  coalition(b, S) {
    /* trailer launching station: four canisters on an elevating frame */
    b.box(1.5, .22, 3.7, 0, .72, 0, 'p'); b.box(1.9, .06, 2.2, 0, .86, -.5, 'p'); for (const s of [-1, 1]) { for (const z of [-1.2, -.3]) tyre(b, s * .82, .42, z, .42, .3); b.box(.4, .05, 1.9, s * .82, .92, -.75, 'd'); for (const z of [-1.75, 1.1]) { bar(b, [s * .7, .7, z], [s * 1.6, .5, z + (z > 0 ? .5 : -.1)], .1, .1, 'p'); b.cyl(.05, .46, s * 1.6, .3, z + (z > 0 ? .5 : -.1), 's', { seg: 5 }); b.box(.3, .05, .3, s * 1.6, .12, z + (z > 0 ? .5 : -.1), 'm'); } }
    rb(b, 1.3, .8, .9, 0, 1.25, 1.3, 'p', .06); for (let i = 0; i < 4; i++) b.box(1.0, .04, .02, 0, 1.0 + i * .13, 1.76, 'k'); b.cyl(.05, .5, .45, 1.9, 1.1, 'm', { seg: 5 }); b.box(.3, .3, .04, -.3, 1.3, 1.76, 'm'); b.cyl(.3, .5, 0, 1.05, .55, 'd', { rz: HP, seg: 10 });
    b.cyl(.025, 2.6, -.6, 2.9, 1.6, 'm', { seg: 4 }); b.box(.5, .03, .03, -.6, 4.1, 1.6, 'm'); b.box(.3, .03, .03, -.6, 3.8, 1.6, 'm');
    b.part('turret', [0, .8, -S * .1]); b.lathe([[.001, 0], [.7, 0], [.7, .14], [.5, .2], [.001, .2]], 0, .88, -.4, 'd', { axis: 'y', seg: 14 }); b.box(1.5, .2, 1.5, 0, 1.12, -.5, 'p'); for (const s of [-1, 1]) b.ext([[-1.2, 1.2], [.2, 1.2], [-.4, 1.72], [-.9, 1.72]], .12, s * .82, 0, 0, 'p', { bevel: .02 });
    b.part('barrel', [0, 1.6, -S * .18], 'turret'); b.box(1.5, .12, 3.3, 0, 1.36, -.08, 'd'); for (const s of [-1, 1]) b.box(.1, .2, 3.3, s * .7, 1.3, -.08, 'p');
    for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { const x = -.47 + j * .94, y = 1.8 + i * .74; rb(b, .86, .66, 3.3, x, y, -.08, 'p', .05); for (let k = 0; k < 7; k++) b.box(.9, .7, .05, x, y, -1.6 + k * .5, 'p'); b.box(.7, .5, .04, x, y, 1.585, 'd'); b.box(.5, .32, .03, x, y, 1.6, 'k'); b.box(.7, .5, .03, x, y, -1.74, 'd'); }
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
  P(b, -3.75, 1.4, HP, () => cfence(b, 4.6)); P(b, -1.0, 3.8, 0, () => cfence(b, 5.4, 1.2));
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
  P(b, -3.3, 4.75, 0, () => cfence(b, 3.0)); P(b, 3.4, 4.75, 0, () => cfence(b, 2.8)); P(b, -4.75, 3.2, HP, () => cfence(b, 2.6)); P(b, 4.7, 4.6, -2.3, () => light(b, 4.2)); P(b, -4.7, 4.75, 0, () => light(b, 4.2, 2, 2.3));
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
  P(b, -1.2, 3.6, 0, () => cfence(b, 3.9, 1.1)); P(b, 3.6, 3.5, -2.4, () => light(b, 3.6)); b.meta.h = 7;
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
  b.part('barrel', [0, 1.1, -S * .3], 'turret'); b.box(1.5, .16, 3.2, 0, 1.12, -.2, 'd'); for (const z of [-1.5, -.2, 1.1]) { b.box(1.46, 1.3, .1, 0, 1.82, z, 'd'); }
  for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) { const x = -.34 + j * .68, y = 1.5 + i * .64; b.lathe([[.001, -1.85], [.27, -1.8], [.3, -1.7], [.3, 1.36], [.31, 1.4], [.31, 1.5], [.2, 1.58], [.001, 1.6]], x, y, -.2, 'p', { seg: 12, rough: .55 }); for (const z of [-1.0, .5]) b.cyl(.315, .08, x, y, z - .2, 'd', { rx: HP, seg: 12 }); b.cyl(.312, .14, x, y, 1.25, 't', { rx: HP, seg: 12 }); }
  for (const s of [-1, 1]) rod(b, [s * .6, 1.05, -.2], [s * .6, 1.05, .9], .06, 's', 5);
  b.meta.muzzle = [.34, 1.8, 1.5]; b.meta.muzzle2 = [-.34, 1.8, 1.5]; b.meta.elev = 1.5; b.meta.recoil = 0; b.meta.h = 4.4;
};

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
