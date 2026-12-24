import { MB, S as SEC, surf, surfLike } from './kit.js';
import { HP, TAU, mkRng } from './util.js';
import { isCity, cityModel } from './models_city.js';

const cache = new Map(), PI = Math.PI;
/* ---------- civilian buildings ---------- */
const STY = {
  town: { wall: [0xd8d0c0, 0xc9b99a, 0xb9c2c9, 0xcfc6a8], roof: [0x8a3b2e, 0x5a5f66, 0x70543a], trim: 0xf0ece4, flat: 0x77787a, base: 0x7d786e, door: [0x5a4030, 0x2f4a3a, 0x6a2a24, 0x2f3f5a], sh: [0x3f5a44, 0x4a4038, 0x35506a, 0x6a3028], pave: 0x8a8478 },
  adobe: { wall: [0xcbb08a, 0xd9c29c, 0xb99a70, 0xc4a57c], roof: [0xb89a72, 0xa88a62, 0xc4a880], trim: 0xe8d8b8, flat: 0xb89a72, base: 0xa89070, door: [0x2f7f8f, 0x6a4a30, 0x3f6f4f, 0x35508a], sh: [0x6a4a30, 0x2f7f8f, 0x6a4a30, 0x3f6f4f], pave: 0xb8a27c },
  resort: { wall: [0xf2efe6, 0xf6e6c8, 0xdff0ee, 0xffe2cc], roof: [0xc8603a, 0x2f8f8a, 0xb88a4a], trim: 0xffffff, flat: 0xd8d4c8, base: 0xcfc8b8, door: [0x2f8f8a, 0x3a6fa8, 0x7a5a3a, 0xd0704a], sh: [0x2f8f8a, 0x3a6fa8, 0x8a6a40, 0xd0704a], pave: 0xd6c8a4 },
};
const GY = .17, SNOW = 0xe6ecf0, THA = 0x9b8354, GL = 'g', LIT = [0xffdc98, 0, 0, 0, .42, .4], SHOPL = [0xb8a888, 0, 0, 0, .22, .3], AQUA = [0x8ab8c8, 0, 0, .5, 0, .12], WOOD = 0x6a4a30, LAMP = [0xffd890, 0, 0, 0, .6, .3], IRON = 0x3a3d40, GRN = 0x4f7a3a;
/* a shade of a colour keeps that colour's surface texture */
const sh = (c, f) => { const r = (Math.min(255, (c >> 16 & 255) * f) | 0) << 16 | (Math.min(255, (c >> 8 & 255) * f) | 0) << 8 | (Math.min(255, (c & 255) * f) | 0); surfLike(r, c); return r; };
for (const k in STY) { const P = STY[k]; surf([...P.door, ...P.sh], 'wood'); surf([P.flat, P.base, P.pave], 'concrete'); surf(P.wall, k === 'adobe' ? 'adobe' : 'plaster'); surf(P.roof, k === 'adobe' ? 'adobe' : 'tile'); }
surf([WOOD, 0x8a6a40, 0x7a5a34, 0x4a3a2c, 0x5a4028, 0x7a5a3a, 0x7a5a38, 0x9a7a48, 0x7a5236, 0x983a2c], 'wood'); surf([0x8f5a44, 0x8a3a2a, 0x9a5a48, 0x8f5444, 0x9a3a2a, 0x8a4a3a, 0x8a5a48], 'brick'); surf([0x8a8478, 0xd8d4c8], 'concrete'); surf([THA], 'thatch');
const rect = (a, c) => [[a, -c], [a, c], [-a, c], [-a, -c]];
/* local frame: kit calls in (u along, y up, n outward) coordinates of a point rotated th about Y */
const FX = { box: 3, rbox: 3, cyl: 2, sph: 1, ext: 2, extUp: 2, loft: 1, lathe: 1, torus: 2 };
function frame(b, ox, oy, oz, th) {
  const c = Math.cos(th), s = Math.sin(th), f = { th, P: (u, y, n) => [ox + u * c + n * s, oy + y, oz - u * s + n * c] };
  f.sub = (u, y, n, a = 0) => frame(b, ...f.P(u, y, n), th + a);
  f.tube = (pts, r, col, o) => (b.tube(pts.map(q => f.P(q[0], q[1], q[2])), r, col, o), f);
  for (const k in FX) f[k] = (...a) => { const i = FX[k], q = f.P(a[i], a[i + 1], a[i + 2]), o = a[i + 4] || {}; a[i] = q[0]; a[i + 1] = q[1]; a[i + 2] = q[2]; a[i + 4] = { ...o, ry: th + (o.ry || 0) }; b[k](...a); return f; };
  return f;
}
/* stepped courses up a slope from the eave (z0,y0) to the ridge (z1,y1), lifted th off that line */
const saw = (z0, y0, z1, y1, n, t, th) => {
  const dz = z1 - z0, dy = y1 - y0, L = Math.hypot(dz, dy), g = Math.sign(dz) || 1, nz = -dy / L * g, ny = dz / L * g, o = [];
  for (let i = 0; i < n; i++) { const a = i / n, c = (i + 1) / n; o.push([z0 + dz * a + nz * (th + t), y0 + dy * a + ny * (th + t)], [z0 + dz * c + nz * th, y0 + dy * c + ny * th]); }
  return o;
};
const faces = (F, w, d, i = 0) => [F.sub(0, 0, d / 2 - i, 0), F.sub(w / 2 - i, 0, 0, HP), F.sub(0, 0, -d / 2 + i, PI), F.sub(-w / 2 + i, 0, 0, -HP)].map((f, j) => (f.L = j & 1 ? d : w, f));

function ctx(b, style, v, snow, ox = 0, oz = 0, fw = 0, fd = 0) {
  const P = STY[style] || STY.town, R = mkRng(v * 131 + style.length * 17 + 5), G = frame(b, ox, 0, oz, 0), RC = c => snow ? SNOW : c;
  const K = { b, P, v, snow, style, G, Y: G.sub(0, GY, 0), R, RC, W: P.wall[v % P.wall.length], Rf: RC(P.roof[v % P.roof.length]) };
  const bar = K.bar = (F, p, q, r, col, o) => F.tube([p, q], r, col, { n: 1, seg: 4, ...o });
  /* ---- roofs ---- */
  /* straw hanging ragged off an eave from p to q (x, z), out over the edge */
  const fringe = (F, p, q, y) => { const L = Math.hypot(q[0] - p[0], q[1] - p[1]), n = Math.round(L / .24), a = Math.atan2(q[0] - p[0], q[1] - p[1]) + HP; for (let i = 0; i < n; i++) { const u = (i + .5) / n, l = .22 + ((i * 7919) % 13) / 13 * .22; F.box(.27, l, .05, p[0] + (q[0] - p[0]) * u, y - l * .36, p[1] + (q[1] - p[1]) * u, i % 3 ? THA : sh(THA, .84), { ry: a, rz: ((i * 31) % 7 - 3) * .05, bevel: 0 }); } };
  const gable = K.gable = (F, L, span, h, col, o = {}) => {
    const ov = o.over ?? .3, vg = o.verge ?? .22, th = o.th ?? .08, t = o.t ?? .05, hs = span / 2, k = h / hs, s = hs + ov, ye = -ov * k, Ls = Math.hypot(s, h - ye), al = Math.atan(k), n = o.n ?? Math.max(2, Math.round(Ls / .4)), W = L + vg * 2, yr = h + th * Math.hypot(hs, h) / hs, mat = o.mat || {};
    F.ext([[s, ye - .04], ...saw(s, ye, 0, h, n, t, th), [0, yr], ...saw(-s, ye, 0, h, n, t, th).reverse(), [-s, ye - .04], [0, h - .04]], W, 0, 0, 0, col, { bevel: 0, crease: .3, ...mat });
    if (o.wall != null) F.ext([[-hs, -.01], [hs, -.01], [0, h - .01]], L, 0, 0, 0, o.wall, { bevel: 0 });
    if (col === THA) for (const g of [-1, 1]) fringe(F, [-W / 2, g * (s + .02)], [W / 2, g * (s + .02)], ye + .06);
    if (o.ridge !== 0) F.cyl(o.rib ? .11 : .085, W + .04, 0, yr - (o.rib ? .03 : 0), 0, o.ridge ?? sh(col, .82), { rz: HP, seg: o.rib ? 4 : 6, ...mat });
    if (o.rib) for (let i = 0, m = Math.round(W / o.rib); i <= m; i++) for (const g of [-1, 1]) F.box(.05, .05, Ls, -W / 2 + .03 + (W - .06) * i / m, (ye + h) / 2 + Math.cos(al) * (th + .02), g * (s / 2 + Math.sin(al) * (th + .02)), sh(col, .9), { rx: g * al, ...mat });
    if (o.barge !== 0) for (const e of [-1, 1]) for (const g of [-1, 1]) F.box(.05, .18, Ls + .04, e * (W / 2 + .02), (ye + h) / 2 + .03, g * s / 2, o.barge ?? P.trim, { rx: g * al });
    for (const g of o.gut || []) bar(F, [-W / 2, ye, g * (s + .05)], [W / 2, ye, g * (s + .05)], .055, 0x565b60, { seg: 5, metal: .5 });
    for (const [g, e] of o.dp || []) { const x = e * (L / 2 - .15); bar(F, [x, ye, g * (s + .05)], [x, ye - .4, g * (hs + .08)], .04, 0x565b60, { metal: .5 }); bar(F, [x, ye - .38, g * (hs + .08)], [x, .1 - (o.H ?? 3), g * (hs + .08)], .04, 0x565b60, { metal: .5 }); }
    return yr;
  };
  const hip = K.hip = (F, w, d, h, col, o = {}) => {
    const ov = o.over ?? .3, m = Math.min(w, d) / 2, k = h / m, y0 = -ov * k, t = o.t ?? .05, n = o.n ?? Math.max(2, Math.round(Math.hypot(m + ov, h - y0) / .42)), st = [], Rr = y => rect(Math.max(w / 2 - y / k, .012), Math.max(d / 2 - y / k, .012));
    for (let i = 0; i <= n; i++) { const y = y0 + (h - y0) * i / n; st.push({ at: i ? y : y - (o.fa ?? .1), pts: Rr(y) }); if (i < n) st.push({ at: y + t, pts: Rr(y) }); }
    F.loft(st, 0, 0, 0, col, { axis: 'y', crease: o.crease ?? .3, ...o.mat });
    if (col === THA) { const x = w / 2 + ov + .02, z = d / 2 + ov + .02; fringe(F, [-x, z], [x, z], y0 + .04); fringe(F, [x, -z], [-x, -z], y0 + .04); fringe(F, [x, z], [x, -z], y0 + .04); fringe(F, [-x, -z], [-x, z], y0 + .04); }
    const a = w / 2 - m, c = d / 2 - m, rc = o.ridge ?? sh(col, .82);
    if (o.ridge !== 0) { for (const e of [-1, 1]) for (const g of [-1, 1]) bar(F, [e * (w / 2 + ov), y0 + t, g * (d / 2 + ov)], [e * a, h + .03, g * c], .06, rc, { seg: 5 }); if (a + c > .1) bar(F, [-a, h + .03, -c], [a, h + .03, c], .07, rc, { seg: 5 }); }
    if (o.gut) for (const [e, g] of [[1, 1], [-1, 1], [-1, -1], [1, -1]]) bar(F, [e * (w / 2 + ov + .05), y0 - .04, g * (d / 2 + ov + .05)], [(e * g > 0 ? -e : e) * (w / 2 + ov + .05), y0 - .04, (e * g > 0 ? g : -g) * (d / 2 + ov + .05)], .055, 0x565b60, { seg: 5, metal: .5 });
    return h;
  };
  /* mono-pitch against a face: high edge on the wall, low edge `run` out */
  const lean = K.lean = (F, u, y, w, run, rise, col, o = {}) => {
    const th = o.th ?? .06, t = o.t ?? .04, n = o.n ?? Math.max(1, Math.round(Math.hypot(run, rise) / .4)), n0 = o.n0 ?? 0, al = Math.atan2(rise, run), Ls = Math.hypot(run, rise);
    F.ext([[n0 + run, -.04], ...saw(n0 + run, 0, n0, rise, n, t, th), [n0 - .02, rise + th + .02], [n0 - .02, rise - .04]], w, u, y, 0, col, { bevel: 0, crease: .3, ...o.mat });
    if (o.rib) for (let i = 0, m = Math.round(w / o.rib); i <= m; i++) F.box(.05, .05, Ls, u - w / 2 + .03 + (w - .06) * i / m, y + rise / 2 + Math.cos(al) * (th + .02), n0 + run / 2 + Math.sin(al) * (th + .02), sh(col, .9), { rx: al, ...o.mat });
  };
  const flat = K.flat = (F, w, d, o = {}) => {
    const ph = o.ph ?? .45, pt = o.pt ?? .2, c = o.col ?? K.W, cp = o.cope === undefined ? P.trim : o.cope, e = .03;
    F.box(w - pt, .1, d - pt, 0, .1, 0, RC(o.deck ?? P.flat));
    for (const g of [-1, 1]) {
      F.box(w + 2 * e, ph, pt, 0, ph / 2, g * (d / 2 - pt / 2 + e), c); F.box(pt, ph, d - 2 * pt + 2 * e, g * (w / 2 - pt / 2 + e), ph / 2, 0, c);
      if (cp != null) { F.box(w + 2 * e + .1, .06, pt + .1, 0, ph + .03, g * (d / 2 - pt / 2 + e), cp); F.box(pt + .1, .06, d - 2 * pt + 2 * e - .1, g * (w / 2 - pt / 2 + e), ph + .03, 0, cp); }
    }
    return ph;
  };
  /* ---- wall masses: return the four face frames [front, right, back, left] ---- */
  K.block = (F, w, d, h, col, o = {}) => {
    F.box(w, h, d, 0, h / 2, 0, col, o.mat);
    if (o.pl) F.box(w + .1, o.pl, d + .1, 0, o.pl / 2, 0, o.plC ?? P.base);
    if (o.q) for (const e of [-1, 1]) for (const g of [-1, 1]) F.box(.28, h - (o.pl || 0), .28, e * (w / 2 - .11), (h + (o.pl || 0)) / 2, g * (d / 2 - .11), o.qC ?? P.trim);
    for (const yb of o.band || []) F.box(w + .1, .1, d + .1, 0, yb, 0, o.bandC ?? P.trim);
    return faces(F, w, d);
  };
  K.mud = (F, w, d, h, col, o = {}) => {
    const bt = o.bt ?? .03 * h, r = o.r ?? .25, ph = o.ph ?? .4, pt = .24, A = i => SEC.rr(w - 2 * i, d - 2 * i, r, 0, 0, 2);
    F.loft([{ at: 0, pts: A(0) }, { at: h, pts: A(bt) }, { at: h + ph, pts: A(bt + .01) }, { at: h + ph, pts: A(bt + pt) }, { at: h + .06, pts: A(bt + pt) }], 0, 0, 0, col, { axis: 'y', crease: 1 });
    if (snow) F.box(w - 2 * (bt + pt) - .1, .08, d - 2 * (bt + pt) - .1, 0, h + .09, 0, SNOW);
    if (o.horn) for (const e of [-1, 1]) for (const g of [-1, 1]) { F.box(.5, .24, .5, e * (w / 2 - bt - .26), h + ph + .1, g * (d / 2 - bt - .26), col); F.box(.26, .22, .26, e * (w / 2 - bt - .2), h + ph + .3, g * (d / 2 - bt - .2), col); }
    return faces(F, w, d, bt * .3);
  };
  /* ---- openings ---- */
  const arch = K.arch = (F, u, y, w, dp, n, col, o) => F.ext(Array.from({ length: 7 }, (_, i) => [Math.cos(PI * i / 6) * w / 2, Math.sin(PI * i / 6) * w / 2]), dp, u, y, n, col, { bevel: 0, ry: -HP, ...o });
  K.win = (F, u, y, w, h, o = {}) => {
    const tr = o.tr ?? P.trim, fw = o.fw ?? .07, gl = (o.lit ?? R() < .22) ? LIT : GL, yc = y + h / 2;
    F.box(w, h, .1, u, yc, 0, gl);
    if (o.arch) { arch(F, u, y + h, w, .1, 0, gl); arch(F, u, y + h, w + 2 * fw, .06, 0, tr); }
    if (o.lod === 0) { F.box(w + .12, h + .12, .07, u, yc, 0, tr); F.box(w + .2, .06, .16, u, y - .09, .05, o.sill ?? tr); return; }
    for (const g of [-1, 1]) F.box(fw, h + (o.arch ? 0 : 2 * fw), .15, u + g * (w / 2 + fw / 2), yc + (o.arch ? -fw / 2 : 0), .02, tr);
    if (!o.arch) F.box(w, fw, .15, u, y + h + fw / 2, .02, tr); F.box(w, fw, .15, u, y - fw / 2, .02, tr);
    if (o.mul ?? w > .65) F.box(.04, h, .12, u, yc, .01, tr); if (o.tran) F.box(w, .04, .12, u, y + h * (o.tran === true ? .5 : o.tran), .01, tr);
    if (o.sill !== 0) F.box(w + 2 * fw + .14, .07, .2, u, y - fw - .035, .08, o.sill ?? tr);
    if (o.lin != null) F.box(w + 2 * fw + .24, .15, .1, u, y + h + fw + .075, .02, o.lin);
    if (o.sh != null) for (const g of [-1, 1]) F.box(w / 2, h + fw, .05, u + g * (w * .75 + fw + .01), yc, .03, o.sh);
    if (o.fb) { F.box(w + .1, .16, .2, u, y - fw - .15, .14, 0x7a5236); F.box(w, .12, .16, u, y - fw - .03, .14, GRN); for (const g of [-1, 1]) F.box(.14, .08, .13, u + g * w * .27, y - fw + .05, .15, o.fb); }
    if (snow && o.sill !== 0) F.box(w + 2 * fw + .1, .05, .18, u, y - fw + .02, .09, SNOW);
  };
  K.door = (F, u, w, h, col, o = {}) => {
    const tr = o.tr ?? P.trim, y = o.y ?? 0, dk = sh(col, .78);
    F.box(w, h, .1, u, y + h / 2, 0, col);
    if (o.arch) { arch(F, u, y + h, w, .1, 0, o.fan ? GL : col); arch(F, u, y + h, w + .2, .06, 0, tr); } else F.box(w + .2, .1, .16, u, y + h + .05, .02, tr);
    for (const g of [-1, 1]) F.box(.1, h, .16, u + g * (w / 2 + .05), y + h / 2, .02, tr);
    if (o.pan !== 0) for (const yy of [.27, .72]) F.box(w - .26, h * .34, .03, u, y + h * yy, .045, dk);
    F.box(.05, .14, .05, u + w * .34, y + h * .47, .07, 0xc8b070, { metal: .8, rough: .3 });
    if (o.light) { F.box(w, .28, .08, u, y + h + .24, 0, GL); F.box(w + .2, .08, .16, u, y + h + .42, .02, tr); }
    for (let i = 0, ns = o.step ?? Math.round(y / .16); i < ns; i++) { const t = y * (ns - i) / ns; F.box(w + .5, t, .3, u, t / 2, .15 + i * .3, o.stepC ?? P.base); }
    if (o.can === 'flat') { F.box(w + .7, .07, .75, u, y + h + .32, .375, o.canC ?? tr); for (const g of [-1, 1]) bar(F, [u + g * (w / 2 + .2), y + h - .25, .02], [u + g * (w / 2 + .2), y + h + .28, .6], .03, IRON); if (snow) F.box(w + .6, .06, .65, u, y + h + .38, .375, SNOW); }
    if (o.can === 'gable') { gable(F.sub(u, y + h + .2, .42, HP), .84, w + .7, .42, o.canC ?? K.Rf, { over: .08, verge: 0, wall: tr, n: 2, barge: 0 }); for (const g of [-1, 1]) bar(F, [u + g * (w / 2 + .25), y + h - .35, .03], [u + g * (w / 2 + .25), y + h + .2, .72], .035, tr); }
  };
  K.chim = (F, u, n, y, h, o = {}) => {
    const c = o.col ?? 0x8f5a44, s = o.s ?? .46, s2 = o.s2 ?? s; F.box(s, h, s2, u, y + h / 2, n, c); F.box(s + .1, .09, s2 + .1, u, y + h - .22, n, sh(c, .85)); F.box(s + .1, .08, s2 + .1, u, y + h + .04, n, snow ? SNOW : 0x8a8680);
    for (let i = 0, m = o.pots ?? 1; i < m; i++) F.cyl(.09, .28, u + (i - (m - 1) / 2) * .22, y + h + .2, n, 0xb0603a, { seg: 6, rt: .8 });
  };
  /* railing / fence / low wall from (u0,n0) to (u1,n1) */
  K.rail = (F, u0, n0, u1, n1, y, h, col, o = {}) => {
    const du = u1 - u0, dn = n1 - n0, L = Math.hypot(du, dn), Q = F.sub(u0, y, n0, Math.atan2(-dn, du)), k = o.k || 'pick', t = o.t ?? .05;
    if (k === 'wall') { Q.box(L, h, o.t ?? .22, L / 2, h / 2, 0, col); if (o.cope != null) Q.box(L + .06, .07, (o.t ?? .22) + .08, L / 2, h + .035, 0, snow ? SNOW : o.cope); return; }
    Q.box(L, t, t, L / 2, h - t / 2, 0, col); if (k !== 'glass') Q.box(L, t * .8, t * .8, L / 2, k === 'solid' ? h * .5 : .14, 0, col);
    const np = Math.max(1, Math.round(L / (o.post ?? 1.6))), ph = h + (o.cap ?? .05); for (let i = 0; i <= np; i++) Q.box(t * 1.5, ph, t * 1.5, L * i / np, ph / 2, 0, o.postC ?? col);
    if (k === 'pick') { const m = Math.round(L / (o.sp ?? .22)), hh = h - .1 + (o.up ?? 0); for (let i = 1; i < m; i++) Q.box(o.pw ?? .03, hh, .03, L * i / m, hh / 2 + .08, o.pn ?? 0, o.pickC ?? col); }
    if (k === 'x') for (let i = 0; i < np; i++) { bar(Q, [L * i / np, .14, 0], [L * (i + 1) / np, h - .05, 0], t * .4, col); bar(Q, [L * i / np, h - .05, 0], [L * (i + 1) / np, .14, 0], t * .4, col); }
    if (k === 'glass') Q.box(L, h - .12, .02, L / 2, h / 2 - .03, 0, AQUA); if (k === 'solid') Q.box(L, h - .12, .04, L / 2, h / 2 - .03, 0, o.panC ?? col);
  };
  /* ---- props ---- */
  K.bike = (F, u, n, a = 0, col = 0x2f6f9f) => { const Q = F.sub(u, 0, n, a); for (const s of [-1, 1]) Q.torus(.3, .022, s * .5, .32, 0, 'k', { seg: 7 }); Q.tube([[-.5, .32, 0], [-.14, .74, 0], [.36, .74, 0], [.5, .32, 0]], .02, col, { n: 6, seg: 4, tension: .1 }); Q.tube([[-.5, .32, 0], [-.04, .3, 0], [.36, .72, 0]], .02, col, { n: 4, seg: 4, tension: .1 }); Q.box(.22, .04, .09, -.16, .8, 0, 'k'); Q.box(.04, .04, .42, .4, .88, 0, 'm'); };
  K.bench = (F, u, n, a = 0, col = WOOD) => { const Q = F.sub(u, 0, n, a); Q.box(1.2, .05, .36, 0, .42, 0, col); Q.box(1.2, .3, .04, 0, .74, -.18, col, { rx: -.15 }); for (const s of [-1, 1]) Q.box(.05, .42, .34, s * .5, .21, 0, IRON); if (snow) Q.box(1.1, .05, .3, 0, .47, 0, SNOW); };
  K.bin = (F, u, n, a = 0, col = 0x3f5a44) => { const Q = F.sub(u, 0, n, a); Q.box(.46, .78, .52, 0, .45, 0, col); Q.box(.5, .06, .58, 0, .87, -.01, snow ? SNOW : sh(col, .75), { rx: -.06 }); Q.cyl(.09, .05, .26, .09, -.2, 'k', { rz: HP, seg: 6 }); Q.cyl(.09, .05, -.26, .09, -.2, 'k', { rz: HP, seg: 6 }); };
  K.crate = (F, u, n, s, y = 0, a = 0, col = 0x9a7a48) => { const Q = F.sub(u, y, n, a); Q.box(s, s * .8, s, 0, s * .4, 0, col); for (const g of [-1, 1]) Q.box(s + .03, s * .8 + .02, .07, 0, s * .4, g * s * .3, sh(col, .75)); if (snow) Q.box(s * .9, .05, s * .9, 0, s * .8 + .02, 0, SNOW); };
  K.drum = (F, u, n, y = 0, col = 0x2f5f8a, r = .28, h = .85) => { F.cyl(r, h, u, y + h / 2, n, col, { seg: 8, metal: .5, rough: .5 }); for (const k of [.33, .66]) F.cyl(r + .015, .03, u, y + h * k, n, col, { seg: 8, metal: .5, rough: .5 }); F.cyl(r - .03, .02, u, y + h, n, snow ? SNOW : sh(col, .8), { seg: 8, metal: .5 }); };
  K.pot = (F, u, n, y = 0, s = 1, fl = GRN) => { F.cyl(.2 * s, .3 * s, u, y + .15 * s, n, 0xa8603c, { seg: 6, rt: 1.3 }); F.sph(.3 * s, u, y + .3 * s, n, fl, { half: 1, seg: 6, sy: 1.3 }); };
  K.line = (F, u0, n0, u1, n1, y = 0, h = 1.8) => { const du = u1 - u0, dn = n1 - n0, L = Math.hypot(du, dn), Q = F.sub(u0, y, n0, Math.atan2(-dn, du)), C = [0xd8d8d0, 0x4a6a9a, 0xb04a3a, 0xe0c060, 0x6a8a5a, 0xe8e8e8];
    for (const x of [0, L]) { Q.cyl(.035, h, x, h / 2, 0, 0x8a8f94, { seg: 5 }); Q.box(.05, .05, .7, x, h - .03, 0, 0x8a8f94); }
    for (const g of [-1, 1]) bar(Q, [0, h, g * .3], [L, h, g * .3], .012, 0xd0d0d0);
    for (let x = .25, i = 0; x < L - .5; i++) { const cw = R.range(.3, .6), ch = R.range(.4, .8); Q.box(cw, ch, .02, x + cw / 2, h - ch / 2, (i & 1 ? 1 : -1) * .3, C[i % 6], { rx: R.range(-.06, .06) }); x += cw + R.range(.05, .3); } };
  K.ac = (F, u, y, n = .17) => { F.box(.8, .52, .3, u, y, n, 0xd4d6d4); F.cyl(.2, .02, u - .12, y, n + .15, 0x4a4e52, { rx: HP, seg: 8 }); F.box(.05, .3, .02, u + .28, y, n + .155, 0x8a8e92); bar(F, [u - .3, y - .26, n], [u - .3, y - .5, n - .16], .02, IRON); bar(F, [u + .3, y - .26, n], [u + .3, y - .5, n - .16], .02, IRON); };
  K.hvac = (F, u, n, y = 0, s = 1) => { F.box(1.2 * s, .7 * s, .9 * s, u, y + .43 * s, n, 0xb4b8b8, { metal: .4, rough: .5 }); F.cyl(.3 * s, .05, u, y + .79 * s, n, snow ? SNOW : 0x4a4e52, { seg: 8 }); F.box(1.0 * s, .4 * s, .02, u, y + .45 * s, n + .46 * s, 0x5a5e62); F.box(1.24 * s, .08, .94 * s, u, y + .04, n, IRON); };
  K.tank = (F, u, n, y = 0, r = .5, h = 1, col = 0xe8e8e4, leg = .5) => { for (const e of [-1, 1]) for (const g of [-1, 1]) F.box(.06, leg, .06, u + e * r * .7, y + leg / 2, n + g * r * .7, IRON); F.box(r * 1.7, .05, r * 1.7, u, y + leg, n, IRON); F.cyl(r, h, u, y + leg + h / 2 + .02, n, col, { seg: 10, rough: .6 }); F.cyl(r, .16, u, y + leg + h + .1, n, snow ? SNOW : sh(col, .92), { seg: 10, rt: .45 }); F.cyl(.12, .08, u, y + leg + h + .2, n, sh(col, .7), { seg: 6 }); bar(F, [u + r, y + leg + .1, n], [u + r + .05, y + .05, n], .025, 0x7a7e82); };
  K.dish = (F, u, n, y = 0, a = 0, r = .42) => { const Q = F.sub(u, y, n, a); Q.cyl(.03, .5, 0, .25, 0, 0x8a8e92, { seg: 5 }); Q.lathe([[0, -.05], [r * .55, -.01], [r, .1], [r - .01, .12], [r * .55, .03], [0, 0]], 0, .55, .06, 0xdcdcd8, { axis: 'y', seg: 10, rx: 1.0 }); bar(Q, [0, .42, .2], [0, .75, .42], .012, 0x8a8e92); Q.box(.05, .05, .08, 0, .75, .42, 0x8a8e92); };
  K.solar = (F, u, n, y = 0, a = 0) => { const Q = F.sub(u, y, n, a); Q.box(1.0, .06, 1.5, 0, .5, .1, 0x1c2c4a, { rx: .6, metal: .7, rough: .2 }); Q.box(1.06, .04, 1.56, 0, .48, .09, 0xa8acb0, { rx: .6 }); Q.cyl(.2, 1.1, 0, 1.0, -.62, 0xdadcd8, { rz: HP, seg: 8 }); for (const s of [-1, 1]) { Q.box(.04, .9, .04, s * .45, .45, -.6, 0x8a8e92); bar(Q, [s * .45, .08, .7], [s * .45, .1, -.6], .02, 0x8a8e92); } };
  K.aerial = (F, u, n, y = 0, h = 1.6) => { bar(F, [u, y, n], [u, y + h, n], .02, 0x8a8e92); F.box(.9, .025, .025, u, y + h - .1, n, 0x8a8e92); for (let i = 0; i < 4; i++) F.box(.02, .02, .5 - i * .06, u - .36 + i * .24, y + h - .1, n, 0x8a8e92); };
  K.vent = (F, u, n, y = 0, h = .5, r = .12) => { F.cyl(r, h, u, y + h / 2, n, 0x8a8e92, { seg: 6, metal: .6 }); F.cyl(r * 1.7, .06, u, y + h + .03, n, snow ? SNOW : 0x6a6e72, { seg: 6, rt: .5, metal: .6 }); };
  K.sign = (F, u, y, w, h, col, o = {}) => { F.box(w, h, .08, u, y, o.n ?? .06, col); F.box(w + .08, h + .08, .05, u, y, (o.n ?? .06) - .02, o.fr ?? sh(col, .6)); for (let i = 0, m = o.m ?? 3, tw = (w - .3) / m; i < m; i++) F.box(tw * R.range(.5, .85), h * .34, .02, u - w / 2 + .15 + tw * (i + .5), y + (o.two ? h * .15 : 0), (o.n ?? .06) + .045, o.txt ?? 0xf4f0e0); if (o.two) F.box(w * .5, h * .12, .02, u, y - h * .27, (o.n ?? .06) + .045, o.txt ?? 0xf4f0e0); };
  K.awning = (F, u, y, w, run, drop, c1, c2 = 0xf0ece0) => { const m = Math.max(2, Math.round(w / .42)), al = Math.atan2(drop, run), L = Math.hypot(run, drop); for (let i = 0; i < m; i++) { const x = u - w / 2 + w * (i + .5) / m, c = snow ? SNOW : i & 1 ? c2 : c1; F.box(w / m, .04, L, x, y - drop / 2, run / 2, c, { rx: al }); F.box(w / m, .16, .03, x, y - drop - .07, run, i & 1 ? c2 : c1); } for (const g of [-1, 1]) bar(F, [u + g * (w / 2 - .03), y - drop - .02, run - .02], [u + g * (w / 2 - .03), y - drop - .3, .02], .02, IRON); };
  K.stair = (F, u, hgt, n = .42, wd = .8) => { const m = Math.round(hgt / .26), t = Math.min(.3, (F.L - .5) / m), pr = [[0, 0]]; for (let i = 0; i < m; i++) pr.push([i * t, (i + 1) * hgt / m], [(i + 1) * t, (i + 1) * hgt / m]); pr.push([m * t + .7, hgt], [m * t + .7, 0]); F.ext(pr, wd, u, 0, n, sh(K.W, 1.06), { ry: HP, bevel: 0 }); };
  K.oven = (F, u, n) => { F.cyl(.5, .3, u, .15, n, sh(K.W, 1.06), { seg: 8 }); F.sph(.48, u, .3, n, sh(K.W, .95), { half: 1, seg: 8, sy: 1.1 }); F.box(.3, .26, .1, u, .44, n + .42, 0x2a2420); };
  K.jar = (F, u, n, s = 1) => F.lathe([[0, 0], [.1 * s, 0], [.2 * s, .2 * s], [.21 * s, .36 * s], [.1 * s, .52 * s], [.12 * s, .6 * s], [.09 * s, .6 * s], [0, .56 * s]], u, 0, n, 0xa8623c, { axis: 'y', seg: 7 });
  K.bed = (F, u, n, y, a = 0) => { const Q = F.sub(u, y, n, a); Q.box(.9, .06, 1.8, 0, .4, 0, 0xc8b890); for (const e of [-1, 1]) for (const g of [-1, 1]) Q.box(.06, .42, .06, e * .42, .21, g * .86, 0x5a4028); Q.box(.8, .05, .5, 0, .45, -.55, 0xa84a3a); };
  K.pergola = (F, u, n, y, pw, pd, hgt = 2.1) => { for (const e of [-1, 1]) for (const g of [-1, 1]) F.box(.09, hgt, .09, u + e * pw / 2, y + hgt / 2, n + g * pd / 2, 0x5a4028); for (const g of [-1, 1]) F.box(pw + .3, .08, .08, u, y + hgt, n + g * pd / 2, 0x5a4028); for (let i = 0, m = Math.round(pw / .28); i <= m; i++) F.box(.05, .04, pd + .3, u - pw / 2 + pw * i / m, y + hgt + .06, n, snow ? SNOW : 0xb89a5a); };
  K.lounger = (F, u, n, a = 0, col = 0xf4f0e8) => { const Q = F.sub(u, 0, n, a); Q.box(.6, .06, 1.15, 0, .28, .1, col); Q.box(.6, .06, .6, 0, .44, -.66, col, { rx: .6 }); for (const g of [-1, 1]) Q.box(.5, .26, .05, 0, .13, g * .45 + .1, WOOD); };
  K.parasol = (F, u, n, y = 0, col = 0xd0704a, r = 1.0) => { F.cyl(.03, 2.1, u, y + 1.05, n, 0xe8e4d8, { seg: 5 }); F.cyl(r, .4, u, y + 2.05, n, snow ? SNOW : col, { seg: 8, rt: .06 }); F.cyl(.36, .04, u, y + .72, n, 0xe8e4d8, { seg: 8 }); };
  K.board = (F, u, n, col, a = 0) => F.sph(1, u, 1.0, n, col, { seg: 6, sx: .2, sy: .95, sz: .035, ry: a, rx: -.14 });
  K.palmpot = (F, u, n, y = 0) => { F.cyl(.24, .4, u, y + .2, n, 0xa8603c, { seg: 6, rt: 1.25 }); for (let i = 0; i < 5; i++) { const a = i * TAU / 5; F.tube([[u, y + .4, n], [u + Math.cos(a) * .3, y + 1.0, n + Math.sin(a) * .3], [u + Math.cos(a) * .7, y + .85, n + Math.sin(a) * .7]], .035, GRN, { n: 3, seg: 3 }); } };
  K.archway = (F, u, y, pw, ow, ht, dp, n, col) => F.ext([[-pw / 2, 0], [-pw / 2, ht], [pw / 2, ht], [pw / 2, 0], ...Array.from({ length: 9 }, (_, i) => [Math.cos(PI * i / 8) * ow / 2, Math.sin(PI * i / 8) * ow / 2])], dp, u, y, n, col, { bevel: 0, ry: -HP });
  K.rollup = (F, u, y, w, h, col, open = 0) => { const hh = h * (1 - open); if (open) { F.box(w, h, .06, u, y + h / 2, -.02, 0x1a1816); for (let i = 0; i < 3; i++) { F.box(w - .2, .05, .1, u, y + .5 + i * .5, .0, 0x6a5a48); for (let j = 0, m = 5; j < m; j++) F.box(.14, .2, .08, u - w / 2 + .3 + (w - .6) * j / (m - 1), y + .63 + i * .5, .0, [0xc8a020, 0xa83a20, 0x3a7a9a, 0xe0e0d8, 0x6a8a3a][(i * 2 + j) % 5]); } }
    if (hh > .05) { F.box(w, hh, .08, u, y + h - hh / 2, .02, col, { metal: .5, rough: .5 }); for (let yy = y + h - hh + .12; yy < y + h; yy += .22) F.box(w, .03, .03, u, yy, .07, sh(col, .75), { metal: .5 }); } for (const g of [-1, 1]) F.box(.08, h, .14, u + g * (w / 2 + .04), y + h / 2, .03, sh(col, .6)); F.box(w + .16, .22, .2, u, y + h + .11, .05, sh(col, .7), { metal: .4 }); };
  K.table = (F, u, n, y = 0, chairs = 2, col = 0xe8e4d8, a = 0) => { const Q = F.sub(u, y, n, a); Q.cyl(.38, .04, 0, .72, 0, col, { seg: 8 }); Q.cyl(.04, .7, 0, .35, 0, IRON, { seg: 5 }); if (snow) Q.cyl(.36, .05, 0, .77, 0, SNOW, { seg: 8 }); for (let i = 0; i < chairs; i++) { const c = Q.sub(Math.cos(i * TAU / chairs) * .68, 0, Math.sin(i * TAU / chairs) * .68, -i * TAU / chairs + HP); c.box(.38, .04, .38, 0, .44, 0, col); c.box(.38, .42, .04, 0, .68, .19, col); c.box(.34, .42, .3, 0, .21, 0, sh(col, .7)); } };
  K.sack = (F, u, n, y = 0, top = null, s = 1) => { F.cyl(.26 * s, .5 * s, u, y + .25 * s, n, 0xc8b48a, { seg: 6, rt: .88 }); if (top != null) F.cyl(.2 * s, .06, u, y + .5 * s, n, top, { seg: 6 }); };
  K.gas = (F, u, n, y = 0, col = 0x3a6a9a) => { F.cyl(.16, .55, u, y + .3, n, col, { seg: 7, metal: .4 }); F.sph(.16, u, y + .57, n, col, { half: 1, seg: 7, metal: .4 }); F.cyl(.06, .12, u, y + .76, n, 0x8a8e92, { seg: 5 }); };
  K.aboard = (F, u, n, a = 0, col = 0x2a2c2e) => { const Q = F.sub(u, 0, n, a); for (const g of [-1, 1]) { Q.box(.55, .85, .03, 0, .42, g * .12, col, { rx: g * .26 }); Q.box(.4, .1, .02, 0, .6, g * .14, 0xe8e4d8, { rx: g * .26 }); } };
  K.clap = (f, h, col, y0 = .3, st = .3) => { for (const q of f) for (let y = y0; y < h - .05; y += st) q.box(q.L + .05, .03, .03, 0, y, 0, col); };
  K.shopfront = (F, u, y, w, h, col, o = {}) => { const dw = o.dw ?? 1.0, du = o.du ?? 0, m = Math.max(1, Math.round((w - dw) / 2 / 1.3)); F.box(w, h, .1, u, y + h / 2, 0, o.lit ? SHOPL : GL); F.box(w + .2, .16, .2, u, y + h + .08, .04, col); F.box(w, .06, .14, u, y + h - .42, .03, col);
    for (const g of [-1, 1]) { F.box(.12, h, .2, u + g * (w / 2 + .04), y + h / 2, .04, col); const x0 = u + du + g * dw / 2, x1 = u + g * w / 2; F.box(Math.abs(x1 - x0), .45, .18, (x0 + x1) / 2, y + .225, .03, col); F.box(.08, h, .16, x0, y + h / 2, .03, col); for (let i = 1; i < m; i++) F.box(.05, h - .45, .14, x0 + (x1 - x0) * i / m, y + h / 2 + .22, .03, col); }
    F.box(dw - .08, h - .48, .06, u + du, y + (h - .48) / 2, .0, 'g', { rough: .2 }); F.box(dw - .08, .1, .12, u + du, y + .05, .02, col); F.box(.04, .3, .06, u + du + dw * .32, y + 1.0, .06, 0xc8c8c8, { metal: .8 }); F.box(dw + .5, y, .35, u + du, y / 2, .17, P.base); };
  K.lights = (F, p, q, sag = .3, m = 6) => { const mid = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2 - sag, (p[2] + q[2]) / 2]; F.tube([p, mid, q], .012, 0x2a2a2a, { n: 6, seg: 3 }); for (let i = 1; i < m; i++) { const t = i / m, k = 4 * sag * t * (1 - t); F.box(.07, .09, .07, p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t - k - .05, p[2] + (q[2] - p[2]) * t, [[0xffe2a0, 0xff9a70, 0xa0e0ff][i % 3], 0, 0, 0, .7, .4]); } };
  K.dome = (F, u, n, y, r, col, o = {}) => { F.cyl(r + .1, o.drum ?? .4, u, y + (o.drum ?? .4) / 2, n, o.drumC ?? sh(K.W, 1.06), { seg: 8 }); F.lathe(Array.from({ length: 8 }, (_, i) => [Math.cos(i / 7 * HP) * r * (1 + .06 * Math.sin(i / 7 * PI)), Math.sin(i / 7 * HP) * r * (o.k ?? 1.12)]).concat([[.03, r * (o.k ?? 1.12) + .08], [.03, r * (o.k ?? 1.12) + .45], [0, r * (o.k ?? 1.12) + .45]]), u, y + (o.drum ?? .4), n, snow ? SNOW : col, { axis: 'y', seg: o.seg ?? 14, crease: 1.2, ...o.mat }); };
  K.balc = (F, u, y, bw, dp, col, o = {}) => { const k = o.k || 'solid', hh = .85; F.box(bw, .14, dp, u, y - .07, dp / 2, o.slab ?? P.trim);
    if (k === 'solid') { F.box(bw, hh, .07, u, y + hh / 2, dp - .035, col); for (const g of [-1, 1]) F.box(.07, hh, dp, u + g * (bw / 2 - .035), y + hh / 2, dp / 2, col); F.box(bw + .04, .05, .12, u, y + hh + .025, dp - .04, o.top ?? P.trim); }
    else { K.rail(F, u - bw / 2 + .03, dp - .04, u + bw / 2 - .03, dp - .04, y, hh, col, { k, sp: o.sp ?? .25, post: 9, t: .04 }); for (const g of [-1, 1]) K.rail(F, u + g * (bw / 2 - .03), .02, u + g * (bw / 2 - .03), dp - .04, y, hh, col, { k, sp: .25, post: 9, t: .04 }); }
    if (o.door !== 0) { F.box(.8, 2.0, .08, u - bw * .18, y + 1.0, 0, (o.lit ?? R() < .25) ? LIT : GL); F.box(.9, 2.08, .05, u - bw * .18, y + 1.02, 0, o.tr ?? P.trim); if (bw > 2) { F.box(.8, 1.1, .08, u + bw * .22, y + 1.45, 0, GL); F.box(.9, 1.2, .05, u + bw * .22, y + 1.45, 0, o.tr ?? P.trim); } }
    if (o.wash) for (let i = 0; i < 3; i++) F.box(.3, .5, .02, u - bw * .3 + i * bw * .3, y + hh - .22, dp + .03, [0xd8d8d0, 0x4a6a9a, 0xb04a3a, 0xe0c060][(i + o.wash) % 4]);
    if (snow) F.box(bw - .2, .05, dp - .15, u, y + .03, dp / 2, SNOW); };
  K.dormer = (F, u, y, dw = .9, dh = 1.0, col = K.Rf, wc = K.W) => { F.box(dw, dh, .9, u, y + dh / 2, -.4, wc); F.box(dw - .3, dh - .3, .06, u, y + dh / 2, .06, R() < .25 ? LIT : GL); F.box(dw - .18, dh - .18, .04, u, y + dh / 2, .05, P.trim); K.gable(F.sub(u, y + dh, -.38, HP), .95, dw, dw * .4, col, { over: .08, verge: .06, wall: wc, n: 1, barge: 0, ridge: 0 }); };
  K.mansard = (F, w, d, h1, in1, h2, col, o = {}) => { const st = [{ at: -.14, pts: rect(w / 2 + .2, d / 2 + .2) }, { at: .02, pts: rect(w / 2 + .2, d / 2 + .2) }], n = 4; for (let i = 0; i <= n; i++) { const k = i / n, a = w / 2 + .08 - (in1 + .08) * k, c = d / 2 + .08 - (in1 + .08) * k; st.push({ at: .02 + h1 * k, pts: rect(a, c) }); if (i < n) st.push({ at: .07 + h1 * k, pts: rect(a, c) }); }
    st.push({ at: h1 + .1, pts: rect(w / 2 - in1 + .1, d / 2 - in1 + .1) }, { at: h1 + .1 + h2, pts: rect(Math.max(.05, w / 2 - in1 - h2 * 2.2), Math.max(.05, d / 2 - in1 - h2 * 2.2)) }); F.loft(st, 0, 0, 0, col, { axis: 'y', crease: .3 }); };
  K.stub = (F, u, n, y, h = 1.1) => { F.box(.3, h, .3, u, y + h / 2, n, 0xa8a49a); for (const e of [-1, 1]) for (const g of [-1, 1]) K.bar(F, [u + e * .09, y + h - .05, n + g * .09], [u + e * (.1 + R() * .08), y + h + .5 + R() * .3, n + g * (.1 + R() * .08)], .014, 0x6a3a2a); };
  K.pv = (F, u, n, y, pw = 1.6, a = 0) => { const Q = F.sub(u, y, n, a); Q.box(pw, .05, 1.0, 0, .38, 0, 0x1c2c4a, { rx: .45, metal: .7, rough: .2 }); Q.box(pw + .06, .03, 1.06, 0, .36, -.01, 0xa8acb0, { rx: .45 }); for (const g of [-1, 1]) Q.box(.04, .6, .04, g * (pw / 2 - .1), .3, -.4, 0x8a8e92); };
  K.hedge = (F, u0, n0, u1, n1, h = .7) => { K.rail(F, u0, n0, u1, n1, 0, h, snow ? sh(GRN, 1.5) : GRN, { k: 'wall', t: .45 }); if (snow) K.rail(F, u0, n0, u1, n1, h, .06, SNOW, { k: 'wall', t: .4 }); };
  K.vault = (F, L, r, col, o = {}) => { const k = o.k ?? 1, A = (rr, e = 0) => [...Array.from({ length: 13 }, (_, i) => [Math.cos(PI * i / 12) * rr, Math.sin(PI * i / 12) * rr * k]), [-rr, -(o.skirt ?? 0) - e], [rr, -(o.skirt ?? 0) - e]]; F.loft([{ at: -L / 2, pts: A(r) }, { at: L / 2, pts: A(r) }], 0, 0, 0, col, { axis: 'z', crease: 1, ...o.mat });
    if (o.rib) for (let i = 0, m = Math.round(L / o.rib); i <= m; i++) { const z = -L / 2 + .06 + (L - .12) * i / m; F.loft([{ at: z - .05, pts: A(r + .05, -.01) }, { at: z + .05, pts: A(r + .05, -.01) }], 0, 0, 0, sh(col, .85), { axis: 'z', crease: 1, ...o.mat }); } };
  K.ribs = (f, h, y0 = 0, sp = .6, col = 0x8a9096, js = [0, 1, 2, 3]) => { for (const j of js) for (let i = 0, m = Math.round(f[j].L / sp); i <= m; i++) f[j].box(.05, h - y0, .05, -f[j].L / 2 + .03 + (f[j].L - .06) * i / m, (h + y0) / 2, .0, col, { metal: .5, rough: .5 }); };
  K.pallet = (F, u, n, y = 0, a = 0, k = 1) => { const Q = F.sub(u, y, n, a); for (let j = 0; j < k; j++) { for (const g of [-1, 0, 1]) Q.box(.09, .1, 1.1, g * .5, j * .16 + .05, 0, 0x9a7a48); for (let i = 0; i < 5; i++) Q.box(1.15, .03, .16, 0, j * .16 + .115, (i - 2) * .235, 0xb08a58); } return k * .16; };
  K.boat = (F, u, n, y, L, col, a = 0) => { const Q = F.sub(u, y, n, a), W = L * .17, A = (k, e = 0) => SEC.mirror([[.02, -.02 + e], [W * k * .7, .12 + e * .5], [W * k, .42], [W * k - .05, .42], [W * k * .6, .2 + e], [.02, .1 + e]]); Q.loft([{ at: -L / 2, pts: A(.75) }, { at: -L * .1, pts: A(1) }, { at: L * .3, pts: A(.8, .04) }, { at: L / 2, pts: A(.06, .2) }], 0, 0, 0, col, { axis: 'z', crease: .8 }); Q.box(W * 1.7, .04, .22, 0, .34, -L * .15, WOOD); Q.box(W * 1.4, .04, .22, 0, .34, L * .15, WOOD); Q.box(W * 1.5, .35, .06, 0, .24, -L / 2 + .02, sh(col, .8)); };
  K.tyres = (F, u, n, y = 0, k = 3) => { for (let i = 0; i < k; i++) F.torus(.26, .12, u + (i & 1) * .04, y + .12 + i * .23, n, 'k', { seg: 8, rx: HP }); };
  K.bollard = (F, u, n, y = 0, col = 0xe0b020) => { F.cyl(.09, .8, u, y + .4, n, col, { seg: 6 }); F.cyl(.095, .12, u, y + .62, n, 'k', { seg: 6 }); };
  K.ladder = (F, u, n, y0, y1, o = {}) => { const c = o.col ?? 0x7a8086; for (const g of [-1, 1]) K.bar(F, [u + g * .2, y0, n], [u + g * .2, y1 + (o.top ?? .5), n], .022, c); for (let y = y0 + .25; y < y1; y += .32) K.bar(F, [u - .2, y, n], [u + .2, y, n], .016, c); if (o.cage) for (let y = y0 + 2.2; y < y1 + .3; y += .9) F.torus(.34, .016, u, y, n + .3, c, { seg: 8, rx: HP }); };
  K.ring = (F, y, r, h = .9, col = 0x7a8086, m = 10) => { F.torus(r, .025, 0, y + h, 0, col, { seg: m * 2, rx: HP }); F.torus(r, .02, 0, y + h * .5, 0, col, { seg: m * 2, rx: HP }); for (let i = 0; i < m; i++) K.bar(F, [Math.cos(i * TAU / m) * r, y, Math.sin(i * TAU / m) * r], [Math.cos(i * TAU / m) * r, y + h, Math.sin(i * TAU / m) * r], .022, col); };
  K.bands = (F, pr, cols, o = {}) => { for (let i = 0; i < pr.length - 1; i++) F.lathe([[0, pr[i][1]], pr[i], pr[i + 1], [0, pr[i + 1][1]]], 0, 0, 0, cols[i % cols.length], { axis: 'y', seg: o.seg ?? 14, crease: o.crease ?? .9, ...o.mat }); };
  K.pave = (F, w, d, u = 0, n = 0, col = P.pave, y = .04) => F.box(w, y, d, u, y / 2, n, snow ? SNOW : col, { rough: .95 });
  K.plot = (w, d, col = P.pave) => b.box((fw || w) - .16, GY, (fd || d) - .16, 0, GY / 2, 0, snow ? sh(SNOW, .95) : col, { rough: .95 });
  K.snowcap = (F, w, d, u, y, n) => { if (snow) F.box(w, .06, d, u, y + .03, n, SNOW); };
  return K;
}

/* temperate town houses: cottage, L-plan, hipped bungalow with veranda, gable-front with lean-to garage */
function townHouse(K, w, d, S) {
  const { G, Y, P, v, snow, W, Rf, win, door, gable, hip, lean, block, chim, rail, bar } = K, hw = w / 2, hd = d / 2, fy = .45, sH = 2.65, H = fy + S * sH + .15, dc = P.door[v], shc = P.sh[v];
  const wins = (F, us, o = {}, s0 = 0) => { for (let s = s0; s < S; s++) for (const u of us) win(F, u, fy + s * sH + .9, o.w ?? .8, o.h ?? 1.15, o); };
  if (v === 0) {
    const bw = w - 1.3, bd = Math.min(d - 2.3, 4.6), B = G.sub(0, 0, -hd + .65 + bd / 2), f = block(B, bw, bd, H, W, { pl: fy, q: S > 1 }), rh = bd * .44, zf = -hd + .65 + bd;
    gable(B.sub(0, H, 0), bw, bd, rh, Rf, { wall: W, gut: [1, -1], dp: [[1, -1], [-1, 1]], H });
    door(f[0], 0, .9, 2.05, dc, { y: fy, can: S > 1 ? 0 : 'gable', light: S > 1 }); wins(f[0], [-bw * .31, bw * .31], { sh: shc, fb: 0xd04a5a }); if (S > 1) win(f[0], 0, fy + sH + .9, .8, 1.15, { sh: shc });
    if (S > 1) { f[0].box(2.1, .14, 1.0, 0, fy + 2.5, .5, P.trim); for (const g of [-1, 1]) f[0].cyl(.09, 2.45, g * .9, fy + 1.2, .88, P.trim, { seg: 8 }); rail(f[0], -1.0, .95, 1.0, .95, fy + 2.57, .5, IRON, { sp: .2 }); K.snowcap(f[0], 2, .9, 0, fy + 2.57, .5); }
    wins(f[3], [bd * .22], { w: .7 }); wins(f[1], [-bd * .3], { w: .6 }); wins(f[2], [-bw * .28, bw * .28], {}); win(f[2], 0, fy + 1.35, .45, .6, { mul: 0 });
    for (const j of [1, 3]) f[j].box(.42, .5, .08, 0, H + rh * .42, 0, 0x4a4038);
    f[1].box(.95, H * .62, .42, bd * .12, H * .31, .2, 0x8f5a44); f[1].box(.95, .3, .42, bd * .12, H * .62 + .05, .2, 0x8f5a44, { rz: 0 }); chim(f[1], bd * .12, .2, H * .6, rh + H * .4 + .55, { s: .52, s2: .42 });
    rail(Y, -hw + .15, hd - .14, -.55, hd - .14, 0, .85, 0xeeeae0, { up: .12, pw: .06, sp: .17 }); rail(Y, .55, hd - .14, hw - .15, hd - .14, 0, .85, 0xeeeae0, { up: .12, pw: .06, sp: .17 });
    K.pave(Y, 1.0, hd - zf - .1, 0, (hd + zf) / 2 - .05, 0x9a958a); K.bin(Y, -hw + .4, -hd + 1.2, HP); K.aerial(B, -bw * .3, 0, H + rh, 1.3);
    if (S > 1 && d > 7) { const e = G.sub(bw * .12, 0, zf + .0); }
  } else if (v === 1) {
    const bw = w - 1.2, bd = Math.min(d * .5, 3.4), zb = -hd + .55, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy }), rh = bd * .46, ww = bw * .46, wd = d - 1.3 - bd, Wg = G.sub(-bw / 2 + ww / 2, 0, zb + bd + wd / 2), fw = block(Wg, ww, wd, H, W, { pl: fy }), wh = ww * .47;
    gable(B.sub(0, H, 0), bw, bd, rh, Rf, { wall: W, gut: [-1], dp: [[-1, 1]], H });
    gable(G.sub(-bw / 2 + ww / 2, H, zb + bd + wd / 2 - bd / 4, HP), wd + bd / 2, ww, wh, Rf, { wall: W, verge: .2 });
    wins(fw[0], [0], { w: 1.0, sh: shc, tran: true }); fw[0].box(.36, .44, .08, 0, H + wh * .45, 0, 0x4a4038); wins(fw[3], [0], { w: .6 }); wins(f[3], [0], { w: .6 }); wins(f[1], [0], {});
    wins(f[2], [-bw * .3, bw * .3], {}); if (S > 1) wins(f[2], [0], {}, 1);
    const pu = ww / 2 + (bw - ww) / 2 - bw / 2 + ww / 2, pw = bw - ww - .1, px = -bw / 2 + ww + pw / 2 + .05, pd = Math.min(wd - .1, 1.4);
    door(f[0], px - pw * .22, .9, 2.05, dc, { y: fy, step: 0 }); wins(f[0], [px + pw * .26], { w: .7 }, 0);
    f[0].box(pw, fy, pd, px, fy / 2, pd / 2, 0x8a7a66); for (const x of [px + pw / 2 - .08]) f[0].box(.12, 2.2, .12, x, fy + 1.1, pd - .1, P.trim); f[0].box(pw, .12, .1, px, fy + 2.2, pd - .1, P.trim);
    lean(f[0], px, fy + 2.26, pw + .1, pd + .15, .45, Rf); rail(f[0], px + pw / 2 - .08, 0.1, px + pw / 2 - .08, pd - .1, fy, .8, P.trim, { sp: .16 }); f[0].box(1.1, fy / 2, .3, px - pw * .22, fy / 4, pd + .15, P.base);
    chim(B, bw * .2, 0, H + rh - .5, 1.15, { pots: 2, s: .6 }); K.bike(Y, hw - .45, zb + bd + .9, HP - .15, 0xb0402e); K.bin(Y, hw - .4, -hd + .9, -HP);
  } else if (v === 2) {
    const bw = w - 1.4, vd = 1.35, bd = Math.min(d - 1.2 - vd, 4.4), zb = -hd + .6, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy }), rh = Math.min(bw, bd) * .38;
    hip(B.sub(0, H, 0), bw, bd, rh, Rf, { gut: 1 });
    door(f[0], 0, .9, 2.05, dc, { y: fy, step: 0, light: S > 1 }); wins(f[0], [-bw * .31, bw * .31], { sh: shc }); if (S > 1) win(f[0], 0, fy + sH + .9, .8, 1.15, { sh: shc });
    wins(f[1], [-bd * .22, bd * .22], { w: .7 }); wins(f[3], [0], { w: .7 }); wins(f[2], [-bw * .28, bw * .28], {}); door(f[2], 0, .8, 2, sh(dc, .8), { y: fy });
    const vw = bw + .1; f[0].box(vw, fy, vd, 0, fy / 2, vd / 2, 0x8a7a66);
    for (let s = 0; s < S; s++) { const y = fy + s * sH; for (let i = 0; i < 4; i++) f[0].box(.12, 2.2, .12, (i - 1.5) * (vw - .14) / 3, y + 1.1, vd - .08, P.trim); f[0].box(vw, .12, .12, 0, y + 2.24, vd - .08, P.trim);
      for (const g of [-1, 1]) { rail(f[0], g * (vw / 2 - .07), .08, g * (vw / 2 - .07), vd - .08, y, .8, P.trim, { sp: .16 }); rail(f[0], g * (vw / 2 - .07), vd - .08, g * (s ? 0 : .6), vd - .08, y, .8, P.trim, { sp: .16, post: 9 }); }
      if (s < S - 1) f[0].box(vw, .14, vd, 0, y + sH - .07, vd / 2, 0x8a7a66); }
    lean(f[0], 0, fy + (S - 1) * sH + 2.3, vw + .3, vd + .2, .3, Rf); f[0].box(1.2, fy / 2, .3, 0, fy / 4, vd + .15, P.base);
    chim(B, -bw * .22, -bd * .1, H + rh * .35, rh * .65 + .7, {}); K.drum(f[2], bw / 2 - .35, .35, GY, 0x4a6a8a); K.bench(f[0].sub(0, fy, 0), bw * .3, vd * .35, 0); if (S === 1) K.pot(f[0], -bw * .3, vd * .6, fy);
  } else {
    const gw = Math.min(1.9, w * .3), bw = w - 1.1 - gw, bd = d - 1.5, zb = -hd + .55, x0 = -hw + .55, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), tim = S > 1, f = block(B, bw, bd, tim ? fy + sH : H, W, { pl: fy }), rh = bw * .56;
    let fu = f;
    if (tim) { const U = G.sub(x0 + bw / 2, fy + sH, zb + bd / 2 + .12); fu = K.block(U, bw + .24, bd + .24, sH + .15, 0xe8e2d2, {}).map(q => q.sub(0, -fy - sH, 0)); U.box(bw + .34, .16, bd + .34, 0, 0, 0, 0x4a3a2c);
      for (const [j, L] of [[0, bw + .24], [1, bd + .24], [2, bw + .24], [3, bd + .24]]) { const q = fu[j], y0 = fy + sH; for (let i = 0, m = Math.round(L / .8); i <= m; i++) q.box(.1, sH + .15, .05, -L / 2 + .05 + (L - .1) * i / m, y0 + (sH + .15) / 2, .01, 0x4a3a2c); q.box(L, .1, .05, 0, y0 + sH + .1, .01, 0x4a3a2c); q.box(L, .08, .05, 0, y0 + .78, .01, 0x4a3a2c); for (const g of [-1, 1]) bar(q, [g * (L / 2 - .08), y0 + .1, .02], [g * (L / 2 - .8), y0 + .78, .02], .045, 0x4a3a2c); } }
    const Bt = tim ? G.sub(x0 + bw / 2, H, zb + bd / 2 + .12, HP) : G.sub(x0 + bw / 2, H, zb + bd / 2, HP), tb = tim ? .24 : 0;
    gable(Bt, bd + tb, bw + tb, rh, Rf, { wall: tim ? 0xe8e2d2 : W, n: 6, gut: [1, -1], dp: [[-1, 1]], H, barge: tim ? 0x4a3a2c : undefined });
    door(f[0], -bw * .2, .9, 2.05, dc, { y: fy, can: tim ? 0 : 'flat' }); win(f[0], bw * .24, fy + .9, .8, 1.15, { sh: tim ? null : shc, fb: tim ? 0xe0b040 : 0 });
    if (tim) { win(fu[0], -bw * .2, fy + sH + .95, .7, 1.05, { tr: 0x4a3a2c, tran: true }); win(fu[0], bw * .22, fy + sH + .95, .7, 1.05, { tr: 0x4a3a2c, tran: true }); win(fu[3], 0, fy + sH + .95, .7, 1.05, { tr: 0x4a3a2c }); win(fu[2], 0, fy + sH + .95, .7, 1.05, { tr: 0x4a3a2c }); }
    fu[0].box(.5, .6, .08, 0, H + rh * .4, 0, GL); fu[0].box(.62, .72, .05, 0, H + rh * .4, 0, tim ? 0x4a3a2c : P.trim); fu[2].box(.4, .5, .08, 0, H + rh * .45, 0, 0x4a4038);
    wins(f[3], [-bd * .25, bd * .25], { w: .7 }, 0); wins(f[2], [0], {}, 0); if (!tim) wins(f[3], [], {});
    const gd = Math.min(bd - .6, 4), gh = 2.4, Gf = G.sub(x0 + bw + gw / 2, 0, zb + bd - gd / 2 - .5), gf = block(Gf, gw, gd, gh, sh(W, .96), { pl: .15 });
    lean(f[1], bd / 2 - gd / 2 - .5 - 0, gh - .05, gd + .3, gw + .2, .55, snow ? SNOW : 0x5a5f66, { rib: .45, mat: { metal: .4, rough: .5 } });
    gf[0].box(gw - .5, 1.95, .08, 0, 1.1, .0, 0xe4e0d4); for (let i = 0; i < 4; i++) gf[0].box(gw - .5, .03, .03, 0, .5 + i * .45, .05, 0xb8b4a8); gf[0].box(gw - .3, .1, .14, 0, 2.12, .02, P.trim); win(gf[1], 0, 1.2, .6, .7, {});
    K.pave(Y, gw - .2, hd - (zb + bd - .5) - .1, x0 + bw + gw / 2, (hd + zb + bd - .5) / 2 - .05, 0x6f6c68); chim(B, bw * .0, -bd * .28, H + rh - .45, 1.2, { pots: 2, s: .55 });
    K.bin(Y, x0 + bw + gw - .3, zb + .5, -HP, 0x4a4a4e); K.crate(Y, -hw + .5, hd - .5, .5); if (!tim) K.bench(f[0].sub(0, GY, 0), bw * .24, .3, 0);
  }
  K.plot(w, d);
}

/* desert houses: walled cube, L-plan courtyard, domed house with wind-catcher, stacked roof room */
function adobeHouse(K, w, d, S) {
  const { G, Y, P, v, snow, W, win, door, mud, rail, bar, R, stair, oven, jar, bed, pergola } = K, hw = w / 2, hd = d / 2, fy = .28, sH = 2.75, H = fy + S * sH, dc = P.door[v], WD = 0x5a4028, W2 = sh(W, 1.06);
  const aw = (F, u, y, o = {}) => win(F, u, y, o.w ?? .55, o.h ?? .85, { tr: WD, fw: .06, sill: 0, lin: WD, mul: 0, ...o });
  const wins = (F, us, o, s0 = 0, s1 = S) => { for (let s = s0; s < s1; s++) for (const u of us) aw(F, u, fy + s * sH + 1.1, o); };
  const vigas = (F, y, L, n = .1) => { for (let i = 0, m = Math.round(L / .75); i < m; i++) F.cyl(.07, .5, (i - (m - 1) / 2) * .75, y, n, WD, { rx: HP, seg: 5 }); };
  const gate = (F, u, n, hgt, gw = 1.1) => { for (const g of [-1, 1]) F.box(.34, hgt + .35, .34, u + g * (gw / 2 + .17), (hgt + .35) / 2, n, W2); F.box(gw + .68, .2, .3, u, hgt + .3, n, W2); F.box(gw, hgt - .05, .07, u, (hgt - .05) / 2 + .02, n, dc); for (let i = 0; i < 3; i++) F.box(gw, .05, .1, u, .4 + i * .5, n, sh(dc, .7)); };
  const wall = (pts, hgt = 1.5) => { for (let i = 0; i < pts.length - 1; i++) rail(Y, pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1], 0, hgt, W2, { k: 'wall', t: .26, cope: sh(W, 1.12) }); };
  if (v === 0) {
    const bw = w - 1.7, bd = d - 1.9, x0 = -hw + .3, zb = -hd + .3, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, { horn: 1 }), T = B.sub(0, H + .06, 0), zf = zb + bd, xr = x0 + bw;
    door(f[0], -bw * .18, .9, 1.9, dc, { y: fy, arch: 1, tr: P.trim }); wins(f[0], [bw * .26], { sh: P.sh[v] }); if (S > 1) wins(f[0], [-bw * .2], {}, 1); vigas(f[0], H - .25, bw - .8);
    wins(f[3], [-bd * .2, bd * .2], {}); wins(f[2], [-bw * .25, bw * .25], {}); wins(f[1], [bd * .3], {}, S - 1); stair(f[1], -bd / 2 + .25, H + .06);
    if (S > 1) { f[0].box(1.8, .1, .7, bw * .2, fy + sH, .35, WD); for (const g of [-1, 1]) bar(f[0], [bw * .2 + g * .8, fy + sH - .6, .02], [bw * .2 + g * .8, fy + sH - .05, .6], .04, WD); rail(f[0], bw * .2 - .88, .66, bw * .2 + .88, .66, fy + sH + .05, .8, WD, { sp: .14 }); for (const g of [-1, 1]) rail(f[0], bw * .2 + g * .88, .05, bw * .2 + g * .88, .66, fy + sH + .05, .8, WD, { sp: .14, post: 9 }); door(f[0], bw * .2, .7, 1.8, sh(dc, .9), { y: fy + sH + .05, step: 0, tr: WD }); }
    K.tank(T, -bw * .25, -bd * .25, 0, .45, .9, 0x2a2c2e); K.dish(T, bw * .22, -bd * .28, 0, .5); bed(T, -bw * .1, bd * .12, 0, .2); for (const g of [-1, 1]) f[g > 0 ? 0 : 2].box(.16, .1, .5, bw * .38, H + .02, .2, W2);
    wall([[x0 + .1, zf], [x0 + .1, hd - .22], [hw * .1, hd - .22]]); wall([[hw * .1 + 1.5, hd - .22], [hw - .22, hd - .22], [hw - .22, zb + .1], [xr, zb + .1]]); gate(Y, hw * .1 + .75, hd - .22, 1.5);
    oven(Y, hw - .85, zf + .5); jar(Y, x0 + .6, zf + .4); jar(Y, x0 + .95, zf + .55, .8); K.line(Y, hw - .5, zb + .6, hw - .5, zf - .6, 0, 1.7);
  } else if (v === 1) {
    const bw = w - .7, bd = d * .42, zb = -hd + .35, B = G.sub(0, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, {}), ww = w * .42, wd = d - .7 - bd - .0, h2 = fy + 2.5, Wg = G.sub(-bw / 2 + ww / 2, 0, zb + bd + wd / 2 - .1), g2 = mud(Wg, ww, wd + .2, h2, sh(W, .95), { ph: .32 }), T = B.sub(0, H + .06, 0), zf = zb + bd;
    wins(f[2], [-bw * .3, 0, bw * .3], {}); wins(f[1], [0], {}); wins(f[3], [-bd * .1], {}); vigas(f[0], H - .25, bw * .5, .1); wins(f[0], [bw * .3], {}, S - 1, S); if (S > 1) wins(f[0], [-bw * .25, bw * .05], { sh: P.sh[v] }, 1);
    door(f[0], bw * .12, .85, 1.9, dc, { y: fy, tr: P.trim }); aw(f[0], bw * .36, fy + 1.1, { sh: P.sh[v] }); aw(g2[0], 0, fy + 1.0, { w: .7, grille: 1 }); for (let i = -1; i < 2; i++) g2[0].box(.03, .85, .03, i * .2, fy + 1.42, .08, IRON); door(g2[1], -wd * .1, .8, 1.85, sh(dc, .85), { y: fy, tr: P.trim }); aw(g2[3], 0, fy + 1.1);
    K.solar(T, bw * .28, 0, 0, PI); K.tank(T, -bw * .32, -bd * .12, 0, .42, .8); K.dish(Wg.sub(0, h2 + .06, 0), 0, -wd * .2, 0, -.6); bed(Wg.sub(0, h2 + .06, 0), 0, wd * .15, 0, HP);
    const xw = -bw / 2 + ww; wall([[xw, hd - .22], [xw + .5, hd - .22]]); wall([[xw + 1.7, hd - .22], [hw - .22, hd - .22], [hw - .22, zf]]); gate(Y, xw + 1.1, hd - .22, 1.5);
    const cx = (xw + hw) / 2 - .1, cz = (zf + hd) / 2; for (const e of [-1, 1]) for (const g of [-1, 1]) Y.cyl(.04, 2.0 + g * .15, cx + e * .8, 1.0, cz + g * .55 - .1, WD, { seg: 5 }); Y.box(1.8, .03, 1.3, cx, 2.02, cz - .1, snow ? SNOW : 0xb8503a, { rx: -.22 }); jar(Y, hw - .6, hd - .6); K.crate(Y, hw - .62, zf + .4, .45);
  } else if (v === 2) {
    const bw = Math.min(w, d) - 1.5, B = G.sub(-.2, 0, -(d - w) / 2 - .1), f = mud(B, bw, bw, H, W, { horn: S < 2 }), T = B.sub(0, H + .06, 0), r = bw * .34;
    T.cyl(r + .12, .5, 0, .25, 0, W2, { seg: 8 }); T.lathe(Array.from({ length: 8 }, (_, i) => [Math.cos(i / 7 * HP) * r * (1 + .06 * Math.sin(i / 7 * PI)), Math.sin(i / 7 * HP) * r * 1.12]).concat([[.03, r * 1.2], [.03, r * 1.5], [0, r * 1.5]]), 0, .5, 0, snow ? SNOW : sh(P.trim, 1.02), { axis: 'y', seg: 14, crease: 1.2 });
    for (let i = 0; i < 4; i++) T.box(.3, .26, .06, Math.sin(i * HP) * (r + .1), .28, Math.cos(i * HP) * (r + .1), 0x2a2420, { ry: i * HP });
    door(f[0], 0, .95, 1.95, dc, { y: fy, arch: 1, tr: P.trim }); wins(f[0], [-bw * .3, bw * .3], { arch: 1, h: .6 }); if (S > 1) wins(f[0], [0], { arch: 1, h: .6 }, 1); for (const j of [1, 2, 3]) wins(f[j], [-bw * .22, bw * .22], { arch: 1, h: .6 });
    f[0].box(bw * .3, .42, .5, -bw * .3, .2 + .21, .25, W2); f[0].box(bw * .3, .42, .5, bw * .3, .2 + .21, .25, W2);
    const bx = bw / 2 - .1, tz = -bw / 2 + .1, th = H + 2.3, Bg = B.sub(bx, 0, tz); Bg.loft([{ at: 0, pts: SEC.rr(1.2, 1.2, .1, 0, 0, 1) }, { at: th, pts: SEC.rr(1.0, 1.0, .1, 0, 0, 1) }], 0, 0, 0, W2, { axis: 'y', crease: 1 }); Bg.box(1.2, .14, 1.2, 0, th + .07, 0, snow ? SNOW : W); Bg.box(1.16, .1, 1.16, 0, th - 1.3, 0, W);
    for (let i = 0; i < 4; i++) for (const g of [-1, 1]) Bg.box(.22, 1.0, .06, Math.sin(i * HP) * .5 + Math.cos(i * HP) * g * .22, th - .65, Math.cos(i * HP) * .5 - Math.sin(i * HP) * g * .22, 0x2a2420, { ry: i * HP });
    wall([[-hw + .22, hd - .22], [-.9, hd - .22]], .9); wall([[.5, hd - .22], [hw - .22, hd - .22], [hw - .22, hd - 1.6]], .9); jar(Y, hw - .6, hd - .65); jar(Y, hw - .62, hd - 1.1, .75); K.bike(Y, -hw + .9, hd - .6, .1, 0x5a5a5a);
  } else {
    const bw = w - 1.2, bd = d - 1.7, zb = -hd + .35, B = G.sub(-.15, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, {}), T = B.sub(0, H + .06, 0), uw = bw * .56, ud = bd * .52, U = T.sub(-bw / 2 + uw / 2 + .3, -.06, -bd / 2 + ud / 2 + .3), fu = mud(U, uw, ud, 2.35, sh(W, 1.04), { ph: .3, horn: 1 });
    door(f[0], bw * .22, .9, 1.9, dc, { y: fy, arch: 1, tr: P.trim }); wins(f[0], [-bw * .22], { sh: P.sh[v] }); if (S > 1) wins(f[0], [bw * .22], {}, 1); vigas(f[0], H - .22, bw - .8); wins(f[3], [-bd * .22, bd * .22], {}); wins(f[2], [-bw * .25, bw * .25], {}); wins(f[1], [-bd * .3], {}, S - 1); stair(f[1], bd / 2 - .25 - (H + .06) / .26 * .3 - .7, H + .06);
    const mx = 0; fu[0].box(1.1, 1.15, .4, mx, 1.35, .2, WD); fu[0].box(1.2, .1, .5, mx, .74, .22, sh(WD, .8)); fu[0].box(1.2, .1, .5, mx, 1.96, .22, sh(WD, .8)); for (let i = -2; i < 3; i++) fu[0].box(.04, 1.0, .03, mx + i * .2, 1.35, .41, 0x2a1c10); for (let i = 0; i < 3; i++) fu[0].box(1.0, .04, .03, mx, 1.05 + i * .3, .41, 0x2a1c10);
    door(fu[1], -ud * .15, .75, 1.8, sh(dc, .9), { y: .06, step: 0, tr: WD }); aw(fu[3], 0, 1.0); aw(fu[2], 0, 1.0);
    pergola(T, bw / 2 - (bw - uw) / 2 + .0, bd * .08, 0, bw - uw - .9, bd * .6); K.pot(T, bw * .1, bd / 2 - .6, 0, .9, 0xc04a8a); K.tank(U.sub(0, 2.41, 0), 0, -ud * .1, 0, .42, .8, 0x2a2c2e, .3); K.dish(T, -bw * .3, bd * .3, 0, .4);
    wall([[-hw + .22, zb + bd], [-hw + .22, hd - .22], [-.4, hd - .22]], 1.2); wall([[.9, hd - .22], [hw - .22, hd - .22]], 1.2); oven(Y, -hw + .85, hd - .85); jar(Y, hw - .55, hd - .7); K.crate(Y, hw - .5, zb + .6, .45);
  }
  K.plot(w, d);
}

/* tropical-coast houses: veranda cottage, stilted beach house, thatched bure, whitewashed cube villa */
function resortHouse(K, w, d, S) {
  const { G, Y, P, v, snow, W, Rf, win, door, gable, hip, lean, block, rail, bar, R, lounger, parasol, board, palmpot } = K, hw = w / 2, hd = d / 2, sH = 2.6, dc = P.door[v], shc = P.sh[v], TH = snow ? SNOW : THA, BAM = 0x9a7a44;
  const wins = (F, us, o = {}, fy, s0 = 0, s1 = S) => { for (let s = s0; s < s1; s++) for (const u of us) win(F, u, fy + s * sH + .85, o.w ?? .75, o.h ?? 1.2, { sh: shc, tran: .5, ...o }); };
  if (v === 0 || v === 3 && 0) {
    const fy = .42, H = fy + S * sH + .1, vd = 1.3, bw = w - 1.3, bd = d - 1.3 - vd, zb = -hd + .55, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy, plC: P.base }), rh = Math.min(bw, bd) * .34, vw = bw + .5;
    hip(B.sub(0, H, 0), bw, bd, rh, Rf, { over: .4, t: .06 });
    door(f[0], 0, .9, 2.05, dc, { y: fy, step: 0, light: 1 }); wins(f[0], [-bw * .3, bw * .3], {}, fy); if (S > 1) { door(f[0], 0, .8, 2.0, dc, { y: fy + sH, step: 0 }); }
    wins(f[1], [-bd * .22, bd * .22], { w: .65 }, fy); wins(f[3], [0], { w: .65 }, fy); wins(f[2], [-bw * .27, bw * .27], {}, fy);
    f[0].box(vw, fy, vd, 0, fy / 2, vd / 2, 0xd8d0bc);
    for (let s = 0; s < S; s++) { const y = fy + s * sH; for (let i = 0; i < 4; i++) f[0].cyl(.08, 2.2, (i - 1.5) * (vw - .2) / 3, y + 1.1, vd - .12, P.trim, { seg: 7 }); f[0].box(vw, .14, .16, 0, y + 2.27, vd - .12, P.trim);
      if (s) { f[0].box(vw, .14, vd, 0, y - .07, vd / 2, P.trim); for (const g of [-1, 1]) rail(f[0], g * (vw / 2 - .1), .08, g * (vw / 2 - .1), vd - .12, y, .85, shc, { sp: .15, post: 9 }); rail(f[0], -vw / 2 + .1, vd - .12, vw / 2 - .1, vd - .12, y, .85, shc, { sp: .15 }); }
      else for (const g of [-1, 1]) { rail(f[0], g * (vw / 2 - .1), .1, g * (vw / 2 - .1), vd - .12, y, .7, W, { k: 'wall', t: .16, cope: P.trim }); rail(f[0], g * (vw / 2 - .1), vd - .12, g * .65, vd - .12, y, .7, W, { k: 'wall', t: .16, cope: P.trim }); } }
    lean(f[0], 0, fy + (S - 1) * sH + 2.34, vw + .3, vd + .25, .3, Rf, { t: .06 }); f[0].box(1.3, fy / 2, .32, 0, fy / 4, vd + .16, 0xd8d0bc);
    K.pot(f[0], -vw / 2 + .45, vd * .5, fy, 1, 0xd0508a); K.pot(f[0], vw / 2 - .45, vd * .5, fy, 1, 0xe0a030); lounger(Y, hw - .5, hd - 1.2 - vd * 0, 0); K.solar(B.sub(0, H + rh * .1, 0), 0, -bd * .28, .25, PI);
  } else if (v === 1) {
    const st = .95, H = S * sH + .1, dd = 1.5, bw = w - 1.5, bd = d - 1.2 - dd, zb = -hd + .5, B = G.sub(-.15, st, zb + bd / 2), C = 0xe8d8b8, rh = bw * .36;
    for (const e of [-1, 0, 1]) for (let i = 0, m = Math.round((bd + dd) / 1.6); i <= m; i++) G.cyl(.09, st + .1, -.15 + e * (bw / 2 - .15), (st + .1) / 2, zb + .15 + (bd + dd - .3) * i / m, 0x8a7a66, { seg: 6 });
    G.box(bw + .2, .16, bd + dd, -.15, st - .08, zb + (bd + dd) / 2, 0xa08a6a); for (const e of [-1, 1]) for (const yy of [.3, .6]) bar(G, [-.15 + e * (bw / 2 - .15), yy, zb + .15], [-.15 + e * (bw / 2 - .15), yy, zb + bd + dd - .15], .03, 0xd8d4c8);
    const f = block(B, bw, bd, H, W, {}); for (let y = .3; y < H - .1; y += .32) for (const j of [0, 1, 2, 3]) f[j].box(f[j].L + .04, .03, .03, 0, y, .0, sh(W, .86));
    gable(B.sub(0, H, 0, HP), bd, bw, rh, Rf, { wall: W, rib: .42, over: .35, verge: .35, mat: { metal: .35, rough: .5 } });
    door(f[0], -bw * .2, .85, 2.0, dc, { step: 0 }); wins(f[0], [bw * .24], {}, 0); if (S > 1) wins(f[0], [-bw * .22, bw * .22], {}, 0, 1); f[0].cyl(.3, .08, 0, H + rh * .45, 0, GL, { rx: HP, seg: 8 }); f[0].cyl(.37, .06, 0, H + rh * .45, 0, P.trim, { rx: HP, seg: 8 });
    wins(f[1], [-bd * .22, bd * .22], { w: .65 }, 0); wins(f[3], [-bd * .22, bd * .22], { w: .65 }, 0); wins(f[2], [0], {}, 0);
    const D = f[0]; rail(D, -bw / 2 + .05, dd - .08, bw * .1, dd - .08, 0, .85, P.trim, { k: 'x' }); rail(D, bw / 2 - .05, dd - .08, bw / 2 - .05, .05, 0, .85, P.trim, { k: 'x' }); rail(D, -bw / 2 + .05, .05, -bw / 2 + .05, dd - .08, 0, .85, P.trim, { k: 'x' });
    const sx = bw * .3, m = 5, pr = [[0, 0]]; for (let i = 0; i < m; i++) pr.push([i * .27, -(i) * st / m], [(i + 1) * .27, -(i) * st / m]); pr.push([m * .27, -st], [0, -st]); D.ext(pr.map(q => [q[0], q[1]]), bw * .36, sx, -.0, dd, 0xa08a6a, { bevel: 0 });
    lean(D, 0, 2.3, bw + .3, dd + .1, .4, Rf, { rib: .42, mat: { metal: .35, rough: .5 } }); for (const e of [-1, 1]) D.box(.1, 2.3, .1, e * (bw / 2 - .05), 1.15, dd - .08, P.trim);
    board(Y, -hw + .35, zb + bd * .5, 0xe8d040, HP); board(Y, -hw + .35, zb + bd * .5 + .5, 0x3a9ad0, HP); lounger(D, -bw * .22, dd * .5, HP); K.tank(Y, hw - .6, zb + .6, 0, .4, .9, 0x3a3c3e, 1.3);
  } else if (v === 2) {
    const fy = .5, H = fy + 2.3, bw = Math.min(w, d) - 2.3, bz = -(d - w) / 2 * .6, B = G.sub(0, 0, bz), pw = bw + 1.9, up = S > 1;
    B.box(pw, fy, pw, 0, fy / 2, 0, 0x8a6a40); for (let i = -3; i < 4; i++) B.box(pw + .02, .02, .03, 0, fy + .005, i * pw / 7, 0x6a4e2c);
    const f = up ? null : K.block(B.sub(0, fy, 0), bw, bw, 2.3, 0xc8a868, {}); if (f) { for (const j of [0, 1, 2, 3]) { for (let i = 0, m = 5; i <= m; i++) f[j].box(.07, 2.3, .05, (i / m - .5) * (bw - .07), 1.15, .01, BAM); f[j].box(bw, .07, .05, 0, 1.1, .01, BAM); } door(f[0], 0, .9, 1.95, 0x6a4a30, { step: 0, tr: BAM }); win(f[1], 0, .8, .9, 1.0, { tr: BAM, sill: 0 }); win(f[3], 0, .8, .9, 1.0, { tr: BAM, sill: 0 }); win(f[2], 0, .8, .9, 1.0, { tr: BAM, sill: 0 }); }
    for (const e of [-1, 0, 1]) for (const g of [-1, 0, 1]) if (e || g) B.cyl(.085, 2.3 + (up ? sH : 0), e * (pw / 2 - .15), fy + (2.3 + (up ? sH : 0)) / 2, g * (pw / 2 - .15), BAM, { seg: 6 });
    let ry = H;
    if (up) { B.box(pw, .16, pw, 0, H + .08, 0, 0x8a6a40); const f2 = K.block(B.sub(0, H + .16, 0), bw + .6, bw + .6, sH - .16, 0xc8a868, {}); for (const j of [0, 1, 2, 3]) { for (let i = 0, m = 6; i <= m; i++) f2[j].box(.07, sH - .16, .05, (i / m - .5) * (bw + .53), (sH - .16) / 2, .01, BAM); win(f2[j], 0, .75, 1.3, 1.0, { tr: BAM, sill: 0 }); rail(f2[j], -pw / 2 + .1, (pw - bw - .6) / 2 - .1, pw / 2 - .1, (pw - bw - .6) / 2 - .1, 0, .8, BAM, { k: 'x', post: 1.2 }); } ry = H + sH;
      B.box(1.6, .5, 1.0, 0, fy + .25, -pw * .2, 0x7a5a34); B.box(1.8, .06, 1.2, 0, fy + .53, -pw * .2, 0x5a4024); for (let i = -1; i < 2; i++) B.cyl(.14, .5, i * .5, fy + .25, -pw * .2 + .85, 0x6a4a2a, { seg: 6 });
      const m = Math.round(H / .25), pr = [[0, 0]]; for (let i = 0; i < m; i++) pr.push([i * .28, (i + 1) * H / m], [(i + 1) * .28, (i + 1) * H / m]); pr.push([m * .28, H - .2], [.3, 0]); B.ext(pr, .8, pw / 2 - .5, .0, pw / 2 - m * .28 - .2, 0x8a6a40, { bevel: 0 }); }
    hip(B.sub(0, ry, 0), pw - .3, pw - .3, pw * .5, TH, { over: .45, t: .1, n: 5, fa: .22, ridge: 0, crease: .5 }); B.cyl(.22, .3, 0, ry + pw * .5 + .08, 0, sh(TH, .8), { seg: 6, rt: .5 });
    B.box(1.4, fy * .5, .35, 0, fy * .25, pw / 2 + .17, 0x8a6a40);
    if (!up) { const hx = pw / 2 - .15; B.tube([[-hx, fy + 1.5, hx], [-hx * .55, fy + .75, hx], [-hx * .0, fy + .7, hx]], .05, 0xe8e0c8, { n: 6, seg: 4 }); B.tube([[-hx, fy + 1.5, hx], [-hx * .5, fy + .8, hx + .0], [0, fy + 1.5, hx]], .012, 0xe8e0c8, { n: 6, seg: 3 }); lounger(B.sub(0, fy, 0), hx - .5, hx * .5, 0); }
    palmpot(Y, hw - .5, hd - .5); palmpot(Y, -hw + .5, hd - .5); board(Y, -hw + .3, -hd + 1.0, 0xe06a3a, HP);
  } else {
    const fy = .3, H = fy + S * sH + .15, bw = w - 1.4, bd = d - 2.2, zb = -hd + .45, B = G.sub(-.25, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy, plC: sh(W, .9) }), T = B.sub(0, H, 0), BL = 0x2f6fb0;
    K.flat(T, bw, bd, { ph: .55, cope: W, deck: 0xc8beaa });
    door(f[0], -bw * .2, .9, 2.0, BL, { y: fy, arch: 1 }); for (let s = 0; s < S; s++) { win(f[0], bw * .22, fy + s * sH + .9, .7, 1.1, { sh: BL, arch: 1 }); if (s) win(f[0], -bw * .2, fy + s * sH + .9, .7, 1.1, { sh: BL, arch: 1 }); for (const u of [-bd * .22, bd * .22]) win(f[3], u, fy + s * sH + 1.0, .6, .9, { sh: BL }); for (const u of [-bw * .25, bw * .25]) win(f[2], u, fy + s * sH + 1.0, .6, .9, { sh: BL }); }
    const m = Math.round(H / .26), t = Math.min(.3, (bd - .9) / m), pr = [[0, 0]]; for (let i = 0; i < m; i++) pr.push([i * t, (i + 1) * H / m], [(i + 1) * t, (i + 1) * H / m]); pr.push([m * t + .85, H], [m * t + .85, 0]); f[1].ext(pr, .85, -bd / 2 + .0, 0, .43, W, { ry: HP, bevel: 0 }); f[1].box(m * t + .85, .7, .12, -bd / 2 + (m * t + .85) / 2, H + .0, .8, W, { rz: 0 });
    for (let i = 0; i < m; i += 1) f[1].box(.12, .75, .12, -bd / 2 + (i + .5) * t, (i + 1) * H / m + .37, .8, W);
    if (S > 1) { const r = .75; T.cyl(r, .5, bw / 2 - .9, .25 + .1, bd / 2 - 1.0, W, { seg: 12 }); T.sph(r, bw / 2 - .9, .6, bd / 2 - 1.0, snow ? SNOW : BL, { half: 1, seg: 12 }); T.cyl(.03, .4, bw / 2 - .9, .6 + r + .15, bd / 2 - 1.0, 0xe8e4d8, { seg: 4 }); }
    const px = -bw * .12, pz = -bd * .08, pw2 = bw * .55, pd2 = bd * .6; for (const e of [-1, 1]) for (const g of [-1, 1]) T.box(.1, 2.0, .1, px + e * pw2 / 2, 1.15, pz + g * pd2 / 2, P.trim); for (const g of [-1, 1]) T.box(pw2 + .4, .1, .08, px, 2.15, pz + g * pd2 / 2, P.trim); for (let i = 0, k = Math.round(pw2 / .3); i <= k; i++) T.box(.06, .08, pd2 + .4, px - pw2 / 2 + pw2 * i / k, 2.24, pz, snow ? SNOW : P.trim);
    lounger(T.sub(0, .15, 0), px - .4, pz, 0, BL); lounger(T.sub(0, .15, 0), px + .4, pz, 0, BL); K.pot(T, -bw / 2 + .5, bd / 2 - .5, .15, 1, 0xd0408a); K.pot(T, -bw / 2 + .5, -bd / 2 + .5, .15, 1, 0xd0408a);
    rail(Y, -hw + .2, hd - .2, -bw * .2 - .95, hd - .2, 0, .8, W, { k: 'wall', t: .2, cope: P.trim }); rail(Y, -bw * .2 + .45, hd - .2, hw - .2, hd - .2, 0, .8, W, { k: 'wall', t: .2, cope: P.trim }); K.pot(Y, hw - .5, hd - .6, 0, 1.2, 0xd0408a); parasol(Y, hw * .35, hd - 1.0, 0, BL, .85); K.pot(Y, -hw + .45, hd - .6, 0, 1, 0xd0408a);
  }
  K.plot(w, d);
}

/* shops: per style a flat-roofed store, a two-storey / arcade / surf shop, a porch store, a cafe with terrace */
function shop(K, w, d) {
  const { G, Y, P, v, snow, style, W, Rf, win, door, gable, hip, lean, block, mud, flat, rail, bar, R, chim } = K, hw = w / 2, hd = d / 2, dc = P.door[v], AW = [0xb8402e, 0x2f6f9f, 0x3f8f4f, 0xd0a030][v];
  if (style === 'town') {
    if (v === 0) {
      const bw = w - .9, bd = d - 2.1, zb = -hd + .35, H = 3.6, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: .35, q: 1 }), T = B.sub(0, H, 0);
      flat(T, bw, bd, { ph: .5 }); f[0].box(bw * .62, .75, .3, 0, H + .6, -.12, W); f[0].box(bw * .62 + .14, .08, .4, 0, H + 1.0, -.12, P.trim); K.sign(f[0], 0, H + .55, bw * .5, .5, dc, { n: .05, m: 4 });
      K.shopfront(f[0], 0, .35, bw - 1.2, 2.35, 0x2f3a36, { lit: 1 }); K.awning(f[0], 0, 3.15, bw - .7, 1.25, .45, AW);
      door(f[2], bw * .28, .85, 2.0, 0x6a6e72, { y: .35, pan: 0 }); win(f[2], -bw * .2, 1.6, .9, .7, {}); win(f[1], 0, 1.3, 1.1, 1.1, {}); K.ac(f[3], bd * .1, 2.5);
      K.hvac(T, bw * .22, -bd * .15, .15); K.vent(T, -bw * .3, -bd * .2, .15); K.vent(T, -bw * .15, bd * .15, .15, .4); T.box(1.4, .2, 1.0, -bw * .22, .25, bd * .05, 0x8a8e92); T.box(1.2, .04, .8, -bw * .22, .37, bd * .05, snow ? SNOW : GL);
      K.bench(Y, -bw * .3, hd - .5, 0); K.aboard(Y, bw * .12, hd - .4, .3); K.bike(Y, bw * .36, hd - .45, .08, 0x3a8a5a); K.bin(Y, hw - .32, zb + .8, -HP); K.crate(Y, -hw + .3, zb + 1.2, .44); K.crate(Y, -hw + .3, zb + 1.75, .4, 0, .3);
    } else if (v === 1) {
      const bw = w - 1.7, bd = d - 1.9, zb = -hd + .4, H1 = 3.3, H = H1 + 2.8, BR = 0x9a5a48, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, BR, { pl: .3, band: [H1 + .05], q: 1 }), T = B.sub(0, H, 0);
      B.box(bw + .36, .2, bd + .36, 0, H - .1, 0, P.trim); for (let i = 0, m = 9; i < m; i++) f[0].box(.12, .22, .2, (i / (m - 1) - .5) * (bw - .2), H - .3, .1, P.trim); hip(T, bw, bd, 1.0, Rf, { over: .2 }); chim(T, bw / 2 - .4, 0, 0, 1.5, { pots: 2, s: .6, col: BR }); chim(T, -bw / 2 + .4, -bd * .2, 0, 1.4, { col: BR });
      K.shopfront(f[0], 0, .3, bw - .8, 2.4, dc, { lit: 1, du: -bw * .22, dw: .95 }); K.awning(f[0], bw * .12, 3.1, bw * .62, 1.1, .4, AW, AW); K.sign(f[0], 0, 3.02 + .0, bw - .7, .36, dc, { n: .1, m: 5, fr: 0xd8b860, txt: 0xd8b860 });
      for (const u of [-bw * .3, 0, bw * .3]) win(f[0], u, H1 + .85, .8, 1.35, { tran: true, lin: P.trim }); bar(f[0], [bw / 2 - .25, H1 + 1.9, .05], [bw / 2 - .25, H1 + 1.9, .95], .03, IRON); f[0].box(.06, .6, .75, bw / 2 - .25, H1 + 1.55, .55, dc); f[0].box(.08, .3, .45, bw / 2 - .25, H1 + 1.55, .55, 0xd8b860);
      for (let s2 = 0; s2 < 2; s2++) { for (const u of [-bw * .25, bw * .25]) win(f[2], u, .3 + s2 * 3.0 + 1.0, .8, 1.2, { lin: P.trim }); win(f[1], 0, .3 + s2 * 3.0 + 1.0, .8, 1.2, { lin: P.trim }); win(f[3], bd * .15, .3 + s2 * 3.0 + 1.0, .8, 1.2, { lin: P.trim }); } door(f[2], 0, .85, 2.0, 0x3a3a3a, { y: .3 }); K.ac(f[3], -bd * .25, H1 + 1.2);
      bar(f[1], [bd / 2 - .2, H - .2, .08], [bd / 2 - .2, .2, .08], .045, 0x565b60); K.bin(Y, hw - .45, 0, -HP); K.bin(Y, hw - .45, .65, -HP, 0x4a4a4e); K.aboard(Y, -bw * .35, hd - .45, -.2); K.bench(Y, bw * .2, hd - .5, 0);
    } else if (v === 2) {
      const bw = w - 2.2, bd = d - 2.6, zb = -hd + .4, H = 3.1, pd = 1.35, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: .45 }), rh = bw * .3, FF = H + rh + .55;
      K.clap(f, H, sh(W, .86), .6); gable(B.sub(0, H, 0, HP), bd, bw, rh, snow ? SNOW : 0x6a6e72, { wall: W, rib: .45, mat: { metal: .4, rough: .5 } });
      f[0].box(bw + .5, FF, .2, 0, FF / 2, .02, W); f[0].box(bw + .7, .14, .36, 0, FF + .07, .04, P.trim); f[0].box(bw + .6, .1, .3, 0, H - .1, .04, P.trim); K.sign(f[0], 0, H + rh * .5 + .2, bw * .8, rh * .7 + .2, 0x3a4a3a, { n: .14, m: 5, two: 1, txt: 0xe8d8a0 });
      const F0 = f[0].sub(0, 0, .12); door(F0, 0, 1.0, 2.05, dc, { y: .45, step: 0, light: 1 }); for (const g of [-1, 1]) win(F0, g * bw * .3, 1.2, 1.3, 1.3, { tran: .7 });
      F0.box(bw + .8, .45, pd, 0, .225, pd / 2, 0x8a7458); for (let i = 0; i < 4; i++) F0.box(.12, 2.1, .12, (i - 1.5) * (bw + .6) / 3, .45 + 1.05, pd - .1, P.trim); F0.box(bw + .8, .12, .12, 0, 2.6, pd - .1, P.trim); lean(F0, 0, 2.66, bw + 1.0, pd + .15, .35, snow ? SNOW : 0x6a6e72, { rib: .45, mat: { metal: .4, rough: .5 } }); F0.box(1.6, .22, .35, 0, .11, pd + .17, 0x8a7458);
      const D = F0.sub(0, .45, 0); K.drum(D, -bw * .42, pd * .5, 0, 0x7a5a38, .26, .8); K.drum(D, -bw * .42 + .55, pd * .6, 0, 0x7a5a38, .26, .8); K.crate(D, bw * .42, pd * .5, .5); K.crate(D, bw * .42, pd * .5, .4, .4, .3); K.bench(D, bw * .2, .3, 0);
      for (const j of [1, 3]) win(f[j], 0, 1.3, .8, 1.2, { tran: true }); door(f[2], bw * .2, .85, 2.0, sh(dc, .8), { y: .45 }); B.cyl(.09, 1.6, -bw * .25, H + rh * .5 + .6, -bd * .2, 0x4a4e52, { seg: 6, metal: .6 }); K.vent(B, -bw * .25, -bd * .2, H + rh * .5 + 1.3, .12, .11);
      K.crate(Y, hw - .5, zb + .8, .5); K.drum(Y, hw - .5, zb + 1.5, 0, 0x8c3626); K.bin(Y, -hw + .4, zb + .9, HP);
    } else {
      const bw = w * .52, bd = d - 1.7, x0 = -hw + .4, zb = -hd + .45, H = 3.25, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: .35, q: 1 }), rh = Math.min(bw, bd) * .36;
      hip(B.sub(0, H, 0), bw, bd, rh, Rf, { gut: 1 }); chim(B, -bw * .2, -bd * .2, H + rh * .3, rh * .7 + .9, { s: .6, pots: 2 });
      K.shopfront(f[0], 0, .35, bw - 1.0, 2.2, dc, { lit: 1, du: bw * .18, dw: .9 }); K.awning(f[0], 0, 3.0, bw - .5, 1.0, .4, AW); K.sign(f[0], 0, H + .12, bw * .6, .4, dc, { n: .32, m: 4 });
      f[1].box(1.6, 1.1, .1, bd * .1, 1.75, 0, 0x2a2420); f[1].box(1.8, .08, .35, bd * .1, 1.2, .15, WOOD); K.awning(f[1], bd * .1, 2.85, 2.0, .9, .35, AW); win(f[1], -bd * .32, 1.3, .6, 1.0, {}); win(f[3], 0, 1.3, .9, 1.1, {}); door(f[2], 0, .85, 2.0, 0x4a4e52, { y: .35 }); win(f[2], -bw * .28, 1.4, .7, .9, {});
      const tx0 = x0 + bw + .3, tx1 = hw - .25, tz0 = zb + .3, tz1 = hd - .3, tc = (tx0 + tx1) / 2; K.pave(Y, tx1 - tx0 + .3, tz1 - tz0 + .2, tc, (tz0 + tz1) / 2, 0x9a8a78);
      for (const [z, c] of [[tz0 + .9, AW], [tz1 - 1.0, 0xe8e4d8]]) { K.table(Y, tc + .1, z, 0, 3, 0xe8e4d8, z); K.parasol(Y, tc + .1, z, 0, c, 1.05); }
      for (const [a, c] of [[[tx0 + .2, tz1], [tx1, tz1]], [[tx1, tz1], [tx1, tz0]]].entries()) { const [p, q] = c; rail(Y, p[0], p[1], q[0], q[1], 0, .4, 0x7a5a3a, { k: 'wall', t: .3 }); rail(Y, p[0], p[1], q[0], q[1], .4, .3, snow ? SNOW : GRN, { k: 'wall', t: .26 }); }
      K.aboard(Y, x0 + bw * .2, hd - .4, .2); K.bin(Y, x0 + .2, zb + bd + .5, HP); K.lights(Y, [x0 + bw, 2.9, zb + bd - .3], [tx1 - .1, 2.2, tz1 - .1], .35);
      bar(Y, [tx1 - .1, 0, tz1 - .1], [tx1 - .1, 2.2, tz1 - .1], .03, IRON);
    }
  } else if (style === 'adobe') {
    const WD = 0x5a4028, W2 = sh(W, 1.06), CL = [0xb8503a, 0x4a7a9a, 0xc8a040, 0x6a8a5a], aw = (F, u, y, o = {}) => win(F, u, y, o.w ?? .55, o.h ?? .85, { tr: WD, fw: .06, sill: 0, lin: WD, mul: 0, ...o });
    const canvas = (F, u, y, cw, run, col) => { F.box(cw, .03, run + .1, u, y - .18, run / 2, snow ? SNOW : col, { rx: .28 }); for (const g of [-1, 1]) F.cyl(.03, y - .34, u + g * (cw / 2 - .06), (y - .34) / 2, run - .04, WD, { seg: 5 }); F.box(cw, .12, .02, u, y - .4, run + .02, sh(col, .85)); };
    const pole = (x, z, tx, ty, tz) => { Y.cyl(.07, 4.6, x, 2.3, z, 0x5a4a38, { seg: 6 }); Y.box(.9, .07, .07, x, 4.3, z, 0x5a4a38); for (const g of [-1, 1]) Y.tube([[x + g * .35, 4.33, z], [(x + tx) / 2 + g * .2, (4.3 + ty) / 2 - .5, (z + tz) / 2], [tx, ty, tz]], .012, 0x1a1a1a, { n: 6, seg: 3 }); };
    if (v === 0) {
      const bw = w - .8, bd = d - 2.4, zb = -hd + .35, H = 3.3, B = G.sub(0, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, {}), T = B.sub(0, H + .06, 0), bay = (bw - .6) / 3;
      for (let i = 0; i < 3; i++) { const u = (i - 1) * bay, c = [0x5a7a8a, 0x6a8a6a, 0x8a8f94][i]; K.rollup(f[0], u, .28, bay - .5, 2.15, c, i === 1 ? 1 : i === 0 ? .45 : 0); K.sign(f[0], u, 2.95, bay - .4, .36, CL[(i + v) % 4], { n: .08, m: 3 }); canvas(f[0], u, 2.55, bay - .25, 1.25, CL[(i + 1) % 4]); }
      const D = f[0].sub(0, GY, 0); for (let i = 0; i < 3; i++) K.sack(D, -bay + (i - 1) * .5, .55 + (i & 1) * .3, 0, [0xc8a020, 0xa83a20, 0x7a8a3a][i]); K.crate(D, -.45, .6, .5, 0, 0, 0x8a6a40); D.box(.4, .1, .4, -.45, .44, .6, 0xe08a20); K.crate(D, .2, .65, .5, 0, .1, 0x8a6a40); D.box(.4, .1, .4, .2, .44, .65, 0x7aa83a); for (let i = 0; i < 3; i++) K.gas(D, bay + (i - 1) * .4, .4 + (i & 1) * .1, 0, i & 1 ? 0xd06a2a : 0x3a6a9a); K.jar(D, bay + .8, .9);
      aw(f[1], 0, 1.4); aw(f[3], 0, 1.4); door(f[2], bw * .3, .8, 1.9, WD, { y: .28, tr: W2 }); aw(f[2], -bw * .2, 1.5); aw(f[2], 0, 1.5);
      K.tank(T, -bw * .35, -bd * .15, 0, .45, .9, 0x2a2c2e); K.dish(T, bw * .1, -bd * .2, 0, .3); K.dish(T, bw * .3, bd * .1, 0, -.4, .35); K.ac(f[1], -bd * .25, 2.5); T.box(1.2, .5, .8, -bw * .02, .25, bd * .12, 0x8a6a40); T.box(.9, .4, .7, -bw * .02, .7, bd * .12, 0x9a7a48);
      pole(hw - .3, hd - .3, bw / 2 - .3, H + .4, zb + bd - .2);
    } else if (v === 1) {
      const bw = w - 1.0, ad = 1.35, bd = d - 1.1 - ad, zb = -hd + .35, H = 3.5, B = G.sub(0, 0, zb + bd / 2 + ad / 2), f = mud(B, bw, bd + ad, H, W, { bt: 0, r: .12 }), T = B.sub(0, H + .06, 0), bay = (bw - .5) / 3, F0 = f[0];
      for (let i = 0; i < 3; i++) { const u = (i - 1) * bay; F0.box(bay - .5, 2.2, .06, u, 1.35, .0, 0x16130f); K.archway(F0, u, 2.3, bay, bay - .5, (bay - .5) / 2 + .18, .12, .02, W2); F0.box(bay - .5, .18, .5, u, .17, .2, W2); }
      for (let i = 0; i < 4; i++) { F0.box(.5, 2.3, .14, (i - 1.5) * bay, 1.25, .05, W2); F0.box(.58, .1, .2, (i - 1.5) * bay, 2.3, .06, P.trim); }
      F0.box(1.0, 1.5, .04, -bay, 1.25, .04, 0x8a2f2a); F0.box(.8, 1.2, .03, -bay, 1.25, .06, 0xc8a040); F0.box(.9, 1.4, .04, bay, 1.3, .04, 0x2f5a7a); F0.box(.5, .8, .03, bay, 1.3, .06, 0xd8c8a0); door(F0, 0, .9, 1.9, dc, { y: .28, tr: P.trim, step: 0 });
      K.dome(T, 0, -ad * .3, 0, Math.min(1.15, bd * .32), P.trim, { drum: .35 }); for (const g of [-1, 1]) K.dome(T, g * bay, -ad * .3, 0, .5, P.trim, { drum: .2, seg: 10 });
      for (const j of [1, 3]) for (const u of [-bd * .2, bd * .25]) aw(f[j], u, 1.5, { arch: 1, h: .6 }); for (const u of [-bay, 0, bay]) aw(f[2], u, 1.5, { arch: 1, h: .6 });
      const D = Y; K.jar(D, -bay * .55, hd - .45); K.jar(D, -bay * .55 + .4, hd - .4, .8); K.jar(D, bay * .5, hd - .42, 1.1); K.sack(D, bay * 1.3, hd - .42, 0, 0xc8a020); K.sack(D, bay * 1.3 - .5, hd - .4, 0, 0xa83a20); K.bench(D, -bay * 1.25, hd - .45, 0, 0x5a4028);
    } else if (v === 2) {
      const bw = w * .5, bd = d - 1.5, x0 = -hw + .35, zb = -hd + .35, H = 3.2, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, { horn: 1 }), T = B.sub(0, H + .06, 0);
      door(f[0], -bw * .2, .9, 1.9, dc, { y: .28, arch: 1, tr: P.trim }); aw(f[0], bw * .22, 1.3, { w: .8, sh: P.sh[v] }); K.sign(f[0], 0, 2.75, bw * .6, .36, CL[0], { n: .08 }); f[1].box(1.4, 1.0, .1, 0, 1.75, 0, 0x16130f); f[1].box(1.6, .08, .35, 0, 1.22, .12, WD); aw(f[3], 0, 1.4); aw(f[2], -bw * .2, 1.5); aw(f[2], bw * .2, 1.5);
      K.tank(T, -bw * .2, -bd * .2, 0, .55, 1.0, 0xe8e8e4); K.dish(T, bw * .2, bd * .2, 0, .8); K.solar(T, bw * .15, -bd * .22, 0, PI);
      const tx0 = x0 + bw + .5, tx1 = hw - .45, tz0 = zb + .5, tz1 = hd - .5, tc = (tx0 + tx1) / 2, tm = (tz0 + tz1) / 2; K.pergola(Y, tc, tm, 0, tx1 - tx0, tz1 - tz0, 2.3); K.table(Y, tc, tm - .85, 0, 3, 0xe8e8e8, .5); K.table(Y, tc + .1, tm + .85, 0, 3, 0xe8e8e8, 1.4);
      Y.box(.5, .8, .5, x0 + bw + .5, .4, zb + .5, 0x4a4a4a, { metal: .5 }); Y.cyl(.07, 1.8, x0 + bw + .5, 1.6, zb + .5, 0x4a4a4a, { seg: 5, metal: .5 }); K.gas(Y, x0 + bw + 1.0, zb + .4); K.lights(Y, [tx0, 2.3, tz1], [tx1, 2.3, tz1], .3); K.jar(Y, tx1 + .1, tz1 + .15);
    } else {
      const bw = w - 2.6, bd = d - 1.9, x0 = -hw + .35, zb = -hd + .35, H1 = 3.0, H = H1 + 2.7, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, { bt: .08 }), T = B.sub(0, H + .06, 0);
      for (const g of [-1, 1]) { K.rollup(f[0], g * bw * .24, .28, bw * .4, 2.1, g > 0 ? 0x5a7a8a : 0x7a8a6a, g > 0 ? 1 : 0); } canvas(f[0], 0, 2.75, bw - .3, 1.2, CL[v % 4]); K.sign(f[0], 0, 2.98, bw - .5, .3, CL[1], { n: .1, m: 5 });
      f[0].box(1.3, 1.3, .45, -bw * .2, H1 + 1.45, .22, WD); f[0].box(1.4, .1, .55, -bw * .2, H1 + .78, .24, sh(WD, .8)); f[0].box(1.4, .1, .55, -bw * .2, H1 + 2.12, .24, sh(WD, .8)); for (let i = -2; i < 3; i++) f[0].box(.04, 1.2, .03, -bw * .2 + i * .24, H1 + 1.45, .46, 0x2a1c10); for (let i = 0; i < 3; i++) f[0].box(1.2, .04, .03, -bw * .2, H1 + 1.1 + i * .35, .46, 0x2a1c10);
      aw(f[0], bw * .26, H1 + 1.0, { sh: P.sh[v] }); f[0].box(.12, 2.2, .5, bw / 2 - .1, H1 + 1.3, .3, CL[2]); f[0].box(.14, .4, .36, bw / 2 - .1, H1 + 1.9, .3, 0xf0e8d0); f[0].box(.14, .4, .36, bw / 2 - .1, H1 + 1.3, .3, 0xf0e8d0); f[0].box(.14, .4, .36, bw / 2 - .1, H1 + .7, .3, 0xf0e8d0);
      for (let s2 = 0; s2 < 2; s2++) { for (const u of [-bd * .22, bd * .22]) aw(f[3], u, .28 + s2 * 2.9 + 1.2); for (const u of [-bw * .25, bw * .25]) aw(f[2], u, .28 + s2 * 2.9 + 1.2); } aw(f[1], -bd * .25, H1 + 1.1); K.ac(f[1], bd * .2, H1 + 1.4); K.ac(f[1], bd * .2, H1 - .2);
      K.tank(T, bw * .2, -bd * .22, 0, .45, .9, 0x2a2c2e); K.dish(T, -bw * .25, -bd * .25, 0, 2.5); K.line(T, -bw * .3, bd * .25, bw * .3, bd * .25, 0, 1.5);
      const sx = x0 + bw + .15, sw = hw - .3 - sx, sd = bd * .6, sz = zb + bd - sd / 2; for (const g of [-1, 1]) Y.cyl(.04, 2.2, hw - .4, 1.1, sz + g * (sd / 2 - .1), WD, { seg: 5 }); lean(f[1], bd / 2 - sd / 2, 2.25, sd + .2, sw, .4, snow ? SNOW : 0x9a6a4a, { rib: .4, mat: { metal: .4, rough: .6 } });
      Y.box(sw - .5, .7, sd - .6, sx + sw / 2, .35, sz, 0x7a5a38); for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) Y.box(.4, .14, .4, sx + sw / 2 - .25 + j * .5, .77, sz - sd * .25 + i * sd * .25, [0xe08a20, 0x7aa83a, 0xc8302a, 0xd8c040][(i + j * 2) % 4]); K.sack(Y, sx + .3, zb + .6, 0, 0xc8a020); K.gas(Y, hw - .5, zb + .5); pole(hw - .3, hd - .3, x0 + bw - .3, H + .3, zb + bd - .2);
    }
  } else {
    const TH = snow ? SNOW : THA, BAM = 0x9a7a44, bottle = (F, u, y, n) => F.box(.07, .22, .07, u, y + .11, n, [0x3a7a4a, 0x8a5a2a, 0xd8d8d0, 0x2a5a8a][Math.floor(R() * 4)], { rough: .2 });
    if (v === 0) {
      const pw = Math.min(w - 3.0, 4.6), pd = d - 1.9, x0 = -hw + .7, zb = -hd + .7, cx = x0 + pw / 2, cz = zb + pd / 2, B = G.sub(cx, 0, cz), fy = .3;
      B.box(pw + .5, fy, pd + .5, 0, fy / 2, 0, 0x9a7a52); for (const e of [-1, 0, 1]) for (const g of [-1, 1]) B.cyl(.09, 2.5, e * (pw / 2 - .05), fy + 1.25, g * (pd / 2 - .05), BAM, { seg: 6 });
      hip(B.sub(0, fy + 2.5, 0), pw + .2, pd + .2, 1.9, TH, { over: .5, t: .1, n: 5, fa: .22, ridge: 0, crease: .5 }); B.cyl(.2, .3, 0, fy + 4.45, 0, sh(TH, .8), { seg: 6, rt: .5 }); if (pw > pd) B.cyl(.16, pw - pd + .3, 0, fy + 4.42, 0, sh(TH, .8), { seg: 6, rz: HP });
      const C = B.sub(0, fy, 0), cw = pw - .5, cd = pd - .7; C.box(cw, 1.05, .5, 0, .525, cd / 2, 0x7a5a34); C.box(cw + .2, .06, .7, 0, 1.08, cd / 2, 0xb08a58); for (const g of [-1, 1]) { C.box(.5, 1.05, cd - .2, g * (cw / 2 - .25), .525, .1, 0x7a5a34); C.box(.7, .06, cd, g * (cw / 2 - .25), 1.08, .1, 0xb08a58); }
      for (let i = 0; i < 6; i++) bar(C, [-cw / 2 + cw * i / 5, .1, cd / 2 + .27], [-cw / 2 + cw * i / 5, 1.0, cd / 2 + .27], .03, BAM);
      C.box(cw - 1.2, 1.9, .4, 0, .95, -cd / 2 + .1, 0x6a4a2a); for (let j = 0; j < 2; j++) { C.box(cw - 1.2, .05, .45, 0, 1.2 + j * .4, -cd / 2 + .12, 0xb08a58); for (let i = 0, m = Math.round((cw - 1.4) / .22); i < m; i++) bottle(C, -(cw - 1.5) / 2 + i * .22, 1.22 + j * .4, -cd / 2 + .25); } C.box(.7, 1.0, .6, cw / 2 - .9, .5, -cd / 2 + .7, 0xe8e8e4);
      for (let i = 0, m = Math.max(3, Math.round(cw / .8)); i < m; i++) { const x = (i - (m - 1) / 2) * cw / m; B.cyl(.17, .06, x, fy + .72, pd / 2 + .02 + .12, 0xb08a58, { seg: 7 }); B.cyl(.03, .7, x, fy + .35, pd / 2 + .14, IRON, { seg: 4 }); }
      B.sph(1, 0, fy + 2.15, pd / 2 + .32, [0xe8d040, 0x3a9ad0, 0xe06a3a, 0x3fa878][v], { seg: 6, sx: 1.1, sy: .22, sz: .04 }); for (const g of [-1, 1]) bar(B, [g * .7, fy + 2.5, pd / 2 + .3], [g * .7, fy + 2.3, pd / 2 + .32], .012, 0x2a2a2a);
      for (const g of [-1, 1]) { Y.cyl(.035, 1.7, cx + g * (pw / 2 + .5), .85, hd - .4, BAM, { seg: 5 }); Y.cyl(.07, .14, cx + g * (pw / 2 + .5), 1.75, hd - .4, 0x3a2a1a, { seg: 5, rt: 1.4 }); Y.box(.07, .12, .07, cx + g * (pw / 2 + .5), 1.88, hd - .4, [0xffb050, 0, 0, 0, 1, .4]); }
      const tx = (x0 + pw + .5 + hw) / 2 + .1; K.table(Y, tx, zb + .9, 0, 3, 0xe8e4d8, .4); K.parasol(Y, tx, zb + .9, 0, 0xe06a3a, .95); K.lounger(Y, tx - .35, hd - 1.2, .15); K.lounger(Y, tx + .4, hd - 1.2, -.1); K.palmpot(Y, hw - .45, cz + .2);
    } else if (v === 1) {
      const bw = w - 2.6, bd = d - 2.5, x0 = -hw + .45, zb = -hd + .45, H = 3.1, vd = 1.3, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: .4 }), rh = bd * .42;
      K.clap(f, H, sh(W, .86), .55); gable(B.sub(0, H, 0), bw, bd, rh, Rf, { wall: W, rib: .42, over: .35, mat: { metal: .35, rough: .5 } });
      K.shopfront(f[0], 0, .4, bw - 1.0, 2.1, P.trim, { lit: 1 }); f[0].box(bw + .2, .4, vd, 0, .2, vd / 2, 0xa08a6a); for (let i = 0; i < 3; i++) f[0].box(.11, 2.2, .11, (i - 1) * (bw / 2 - .0), .4 + 1.1, vd - .08, P.trim); f[0].box(bw + .2, .12, .12, 0, 2.66, vd - .08, P.trim); lean(f[0], 0, 2.72, bw + .5, vd + .2, .3, Rf, { rib: .42, mat: { metal: .35, rough: .5 } }); f[0].box(1.5, .2, .32, 0, .1, vd + .16, 0xa08a6a);
      const sg = B.sub(0, H + rh * .55, bd * .25); sg.box(bw * .62, .9, .1, 0, .75, 0, 0xf4f0e0); sg.box(bw * .62 + .12, 1.02, .06, 0, .75, -.01, P.door[v]); for (let i = 0; i < 4; i++) sg.box(.36, .5, .03, (i - 1.5) * bw * .13, .75, .06, [0xe06a3a, 0x2f8f8a, 0xe8b030, 0x3a6fa8][i]); for (const g of [-1, 1]) sg.box(.08, .8, .08, g * bw * .25, .1, -.05, IRON);
      const rx = x0 + bw + .35, rz = zb + bd * .5; bar(Y, [rx, 1.35, rz - 1.0], [rx, 1.35, rz + 1.0], .035, WOOD); for (const g of [-1, 1]) Y.box(.08, 1.4, .08, rx, .7, rz + g * 1.0, WOOD); for (let i = 0; i < 4; i++) Y.sph(1, rx + .18, 1.0, rz - .75 + i * .5, [0xe8d040, 0x3a9ad0, 0xe06a3a, 0xf0f0e8][i], { seg: 6, sx: .035, sy: .95, sz: .2, rz: .14 });
      win(f[1], 0, 1.3, .8, 1.1, { sh: P.sh[v] }); win(f[3], 0, 1.3, .8, 1.1, { sh: P.sh[v] }); door(f[2], bw * .2, .85, 2.0, dc, { y: .4 }); win(f[2], -bw * .2, 1.4, .8, .9, {});
      Y.sph(1, hw - .55, .25, hd - 1.5, 0xe0502a, { seg: 6, sx: .28, sy: .2, sz: 1.3 }); Y.sph(1, hw - 1.05, .25, hd - 1.35, 0x3fa878, { seg: 6, sx: .28, sy: .2, sz: 1.3, ry: .15 }); K.bench(f[0].sub(0, .4, 0), -bw * .3, vd * .45, 0); K.palmpot(Y, x0 + .1, hd - .5); K.aboard(Y, x0 + bw * .7, hd - .45, .2);
    } else if (v === 2) {
      const kw = (w - 2.2) / 2, kd = d - 3.0, zb = -hd + .4, H = 2.7;
      for (const g of [-1, 1]) { const B = G.sub(g * (kw / 2 + .55), 0, zb + kd / 2), col = g > 0 ? P.wall[1] : P.wall[2], f = block(B, kw, kd, H, col, { pl: .3 }), ac = g > 0 ? 0xd0508a : 0x2f8f8a;
        B.box(kw + .5, .14, kd + .7, 0, H + .07, .1, snow ? SNOW : P.trim); f[0].box(kw - .6, 1.05, .1, 0, 1.6, 0, 0x16130f); f[0].box(kw - .3, .08, .45, 0, 1.05, .18, WOOD); for (let i = 0; i < 4; i++) bottle(f[0], -kw * .25 + i * .3, 1.09, .2); K.awning(f[0], 0, 2.6, kw - .1, 1.0, .4, ac); K.sign(B.sub(0, 0, kd / 2 - .1), 0, H + .5, kw - .5, .55, ac, { n: 0, m: 3 });
        door(f[g > 0 ? 3 : 1], 0, .75, 1.9, sh(col, .7), { y: .3, step: 1 }); win(f[2], 0, 1.3, .7, .8, {});
        if (g > 0) { B.cyl(.3, .7, kw * .2, H + .5, -kd * .15, 0xd8a868, { seg: 8, rt: 3.2 }); for (const [a, c] of [[0, 0xf0e0c8], [2.1, 0xe890a8], [4.2, 0x8a5a3a]]) B.sph(.3, kw * .2 + Math.cos(a) * .16, H + 1.05, -kd * .15 + Math.sin(a) * .16, c, { seg: 7 }); } else { B.box(1.1, .8, .6, 0, .57, kd / 2 + .45 - .0, 0xe8ece8); B.box(1.1, .06, .62, 0, 1.0, kd / 2 + .45, 0x9ad0e0, { rough: .2 }); } }
      const zc = zb + kd + 1.3; for (const g of [-1, 1]) { K.table(Y, g * 1.7, zc, 0, 3, 0xe8e4d8, g); K.parasol(Y, g * 1.7, zc, 0, g > 0 ? 0xe8c040 : 0xe06a3a, .95); } Y.cyl(.03, 1.6, 0, .8, zb + kd + .5, IRON, { seg: 5 }); for (let i = 0; i < 3; i++) Y.cyl(.2, .3, 0, .8 + i * .38, zb + kd + .5, [0xe8e4d8, 0xd0e0e8, 0xf0e0c0][i], { seg: 6 });
      K.lights(Y, [-kw - .3, H + .15, zb + kd + .4], [kw + .3, H + .15, zb + kd + .4], .4, 8); K.palmpot(Y, -hw + .45, hd - .5); K.palmpot(Y, hw - .45, hd - .5); K.bin(Y, 0, zb + .5, 0, 0x2f8f8a);
    } else {
      const bw = w - 2.0, bd = d - 2.1, x0 = -hw + .4, zb = -hd + .4, H = 3.3, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: .3, plC: sh(W, .9) }), T = B.sub(0, H, 0), BL = P.sh[1];
      flat(T, bw, bd, { ph: .3, cope: P.trim, deck: 0xc8beaa }); const fr = faces(T.sub(0, .36, 0), bw - .1, bd - .1); for (const q of fr) rail(q, -q.L / 2, 0, q.L / 2, 0, 0, .75, 0xe8e8e8, { k: 'glass', post: 1.5, t: .04 });
      for (const g of [-1, 1]) { win(f[0], g * bw * .3, .9, 1.4, 1.2, { arch: 1, lit: g > 0 }); } door(f[0], 0, 1.0, 2.0, BL, { y: .3, arch: 1, fan: 1 }); K.awning(f[0], 0, 3.2, bw - .4, 1.1, .35, BL); K.sign(f[0], 0, H + .0, bw * .5, .34, BL, { n: .12 });
      const m = Math.round(H / .26), t = Math.min(.3, (bd - .9) / m), pr = [[0, 0]]; for (let i = 0; i < m; i++) pr.push([i * t, (i + 1) * H / m], [(i + 1) * t, (i + 1) * H / m]); pr.push([m * t + .85, H], [m * t + .85, 0]); f[1].ext(pr, .85, -bd / 2, 0, .43, W, { ry: HP, bevel: 0 }); for (let i = 0; i < m; i += 2) f[1].box(.08, .8, .08, -bd / 2 + (i + .5) * t, (i + 1) * H / m + .4, .8, P.trim); bar(f[1], [-bd / 2, H / m + .8, .8], [-bd / 2 + m * t, H + .8, .8], .03, P.trim);
      const D = T.sub(0, .15, 0); K.table(D, -bw * .22, 0, 0, 3, 0xe8e4d8, .3); K.parasol(D, -bw * .22, 0, 0, BL, 1.0); K.table(D, bw * .2, bd * .1, 0, 3, 0xe8e4d8, 1.2); K.parasol(D, bw * .2, bd * .1, 0, 0xe8e4d8, 1.0); K.pot(D, -bw / 2 + .5, -bd / 2 + .5, 0, 1, 0xd0408a); K.pot(D, bw / 2 - .5, -bd / 2 + .5, 0, 1, 0xd0408a);
      win(f[3], 0, 1.2, .9, 1.2, { sh: BL }); win(f[2], -bw * .25, 1.3, .8, 1.0, { sh: BL }); door(f[2], bw * .2, .8, 2.0, BL, { y: .3 }); K.aboard(Y, x0 + bw * .2, hd - .4, .2); K.palmpot(Y, x0 + .2, hd - .5); K.table(Y, x0 + bw * .72, hd - .75, 0, 2, 0xe8e4d8, HP); K.pot(Y, x0 + bw - .3, hd - .4, 0, 1, 0xd0408a);
    }
  }
  K.plot(w, d);
}

/* apartment blocks / hotels */
function apt(K, w, d) {
  const { G, Y, P, v, snow, style, W, Rf, win, door, gable, hip, lean, block, mud, flat, rail, bar, R, chim, balc } = K, hw = w / 2, hd = d / 2, dc = P.door[v], nF = 3 + (v & 1), fH = 2.5, fy = .4, H = fy + nF * fH;
  const cols = (L, n, pad = 1) => Array.from({ length: n }, (_, i) => n > 1 ? (i / (n - 1) - .5) * (L - 2 * pad) : 0);
  const grid = (us, fn, j0 = 0, j1 = nF, y0 = fy) => { for (let j = j0; j < j1; j++) for (const u of us) fn(u, y0 + j * fH, j); };
  const cw = (F, o) => (u, y) => win(F, u, y + .9, o?.w ?? .9, o?.h ?? 1.2, { lod: 0, ...o });
  const stairs = (F, hgt, wd, col) => { const m = Math.round(hgt / .26), t = Math.min(.3, (F.L - 1) / m), pr = [[0, 0]]; for (let i = 0; i < m; i++) pr.push([i * t, (i + 1) * hgt / m], [(i + 1) * t, (i + 1) * hgt / m]); pr.push([m * t + wd, hgt], [m * t + wd, 0]); F.ext(pr, wd, -F.L / 2, 0, wd / 2 + .01, col, { ry: HP, bevel: 0 }); return m * t; };
  if (style === 'town') {
    const AC = [0x9a5a48, 0x4a6a7a, 0x7a8a6a, 0xc89a4a][v];
    if (v === 0) {
      const bw = w - 1.0, bd = d - 2.0, zb = -hd + .4, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy }), T = B.sub(0, H, 0), SC = sh(W, .88);
      flat(T, bw, bd, { ph: .5 }); f[0].box(1.8, H + 1.9, 2.6, 0, (H + 1.9) / 2, -1.1, SC); f[0].box(2.0, .12, 2.8, 0, H + 1.96, -1.1, snow ? SNOW : P.trim); f[0].box(.8, H - 2.6, .06, 0, 2.9 + (H - 2.6) / 2, .21, GL); for (let j = 1; j <= nF; j++) f[0].box(.9, .1, .08, 0, fy + j * fH - .1, .22, P.trim); for (const g of [-1, 1]) f[0].box(.08, H - 2.6, .08, g * .44, 2.9 + (H - 2.6) / 2, .22, P.trim);
      door(f[0].sub(0, 0, .2), 0, 1.0, 2.1, dc, { y: fy, can: 'flat', pan: 0, light: 0 }); grid([-bw * .3, bw * .3], (u, y, j) => balc(f[0], u, y + .02, 2.5, 1.0, AC, {}));
      for (const j of [1, 3]) grid(cols(bd, 4, 1.2), cw(f[j])); grid(cols(bw, 4, 1), cw(f[2])); for (const g of [-1, 1]) bar(f[2], [g * (bw / 2 - .2), H, .07], [g * (bw / 2 - .2), .2, .07], .05, 0x565b60);
      door(T.sub(0, .1, bd / 2 - 2.4, PI), 0, .8, 1.7, 0x5a5e62, { step: 0, pan: 0 }); K.hvac(T, -bw * .28, -bd * .2, .15); K.hvac(T, bw * .28, -bd * .25, .15, .8); K.vent(T, -bw * .25, bd * .15, .15); K.vent(T, bw * .2, bd * .1, .15, .4); K.vent(T, bw * .3, bd * .22, .15); K.aerial(T, .5, -1.6, 1.9, 1.5);
      K.hedge(Y, -hw + .3, hd - .3, -1.0, hd - .3); K.hedge(Y, 1.0, hd - .3, hw - .3, hd - .3); K.bench(Y, -1.9, hd - .85, 0); K.bin(Y, hw - .32, hd - .9, -HP); K.bin(Y, hw - .32, hd - 1.5, -HP, 0x4a4a4e); K.bike(Y, -hw + .5, hd - 1.0, HP, 0xb0402e);
    } else if (v === 1) {
      const bw = w - 1.1, bd = d - 1.6, zb = -hd + .55, B = G.sub(0, 0, zb + bd / 2), Hw = fy + 3 * fH, f = block(B, bw, bd, Hw, W, { pl: fy, band: [fy + fH + .02], q: 1 }), T = B.sub(0, Hw, 0), ft = faces(T, bw, bd);
      B.box(bw + .06, fH - .1, bd + .06, 0, fy + (fH - .1) / 2, 0, sh(W, .84)); for (let i = 1; i < 5; i++) B.box(bw + .09, .03, bd + .09, 0, fy + i * fH / 5, 0, sh(W, .7)); B.box(bw + .4, .2, bd + .4, 0, Hw - .1, 0, P.trim);
      K.mansard(T, bw, bd, 1.9, .55, .5, Rf); for (const [j, n] of [[0, 4], [1, 4], [2, 4], [3, 4]]) for (const u of cols(ft[j].L, n, 1.1)) K.dormer(ft[j], u, .25, .9, 1.05, Rf, sh(W, .95));
      for (const [x, z] of [[-bw * .3, 0], [bw * .3, bd * .2], [0, -bd * .3], [bw * .28, -bd * .28]]) chim(T, x, z, 1.8, 1.3, { pots: 2, s: .6 });
      door(f[0], 0, 1.1, 2.1, dc, { y: fy, arch: 1, fan: 1 }); for (const g of [-1, 1]) K.shopfront(f[0], g * bw * .3, fy, 2.0, 1.9, dc, { dw: 0, lit: g > 0 });
      grid(cols(bw, 4, 1.1), (u, y) => { win(f[0], u, y + .75, .85, 1.45, { tran: true, lin: P.trim, sill: 0 }); f[0].box(1.2, .08, .3, u, y + .68, .15, P.trim); rail(f[0], u - .55, .28, u + .55, .28, y + .72, .5, IRON, { sp: .14, post: 9, t: .03 }); }, 1, 3);
      for (const j of [1, 3]) { grid(cols(bd, 4, 1.2), cw(f[j], { h: 1.4 }), 1, 3); grid(cols(bd, 4, 1.2), cw(f[j], { h: 1.0, w: 1.1 }), 0, 1); } grid(cols(bw, 4, 1.1), cw(f[2], { h: 1.4 }), 0, 3); for (const g of [-1, 1]) bar(f[0], [g * (bw / 2 - .25), Hw - .2, .08], [g * (bw / 2 - .25), .2, .08], .05, 0x565b60);
      K.bench(Y, -bw * .3, hd - .35, 0); K.aboard(Y, bw * .12, hd - .35, .2); K.bin(Y, hw - .3, hd - .5, -HP); K.bike(Y, bw * .32, hd - .3, 0, 0x3a6a9a);
    } else if (v === 2) {
      const mw = w * .56, bd = d - 1.8, zb = -hd + .4, x0 = -hw + .45, B = G.sub(x0 + mw / 2, 0, zb + bd / 2), Hm = fy + 4 * fH, f = block(B, mw, bd, Hm, W, { pl: fy }), T = B.sub(0, Hm, 0), ww = w - .9 - mw, wd = bd * .72, H2 = fy + 2 * fH, Wg = G.sub(x0 + mw + ww / 2, 0, zb + wd / 2), g2 = block(Wg, ww, wd, H2, sh(W, .93), { pl: fy }), T2 = Wg.sub(0, H2, 0);
      flat(T, mw, bd, { ph: .5 }); flat(T2, ww, wd, { ph: .25, deck: 0x9a8a78 }); const fr = faces(T2.sub(0, .3, 0), ww - .1, wd - .1); for (const j of [0, 1, 2]) rail(fr[j], -fr[j].L / 2, 0, fr[j].L / 2, 0, 0, .8, IRON, { sp: .2, post: 2 });
      grid(cols(mw, 2, 1.25), (u, y, j) => balc(f[0], u, y + .02, 1.7, .95, AC, { k: j ? 'solid' : 'solid' }), 0, 4); for (let j = 1; j <= 4; j++) f[0].box(mw + .06, .12, .1, 0, fy + j * fH - .06, .03, P.trim);
      grid(cols(bd, 4, 1.2), cw(f[3]), 0, 4); grid(cols(bd, 2, 1.0).map(u => u + bd * .0 - (bd - wd) * 0), cw(f[1]), 2, 4); win(f[1], bd / 2 - (bd - wd) / 2, fy + .9, .9, 1.2, { lod: 0 }); win(f[1], bd / 2 - (bd - wd) / 2, fy + fH + .9, .9, 1.2, { lod: 0 }); grid(cols(mw, 2, 1.1), cw(f[2]), 0, 4);
      door(f[1], bd / 2 - (bd - wd) / 2 - 0, 0, 0, dc, { step: 0, pan: 0 }); grid(cols(ww, 2, .75), cw(g2[0], { w: .8 }), 0, 2); grid(cols(wd, 3, 1.1), cw(g2[1]), 0, 2); grid(cols(ww, 2, .75), cw(g2[2], { w: .8 }), 0, 2); door(g2[0], 0, .9, 2.05, dc, { y: fy, can: 'flat' });
      const D = T2.sub(0, .15, 0); K.table(D, 0, wd * .15, 0, 3, 0xe8e4d8, .4); K.pot(D, -ww / 2 + .5, wd / 2 - .5, 0, 1.1); K.pot(D, ww / 2 - .5, -wd / 2 + .5, 0, 1.1); K.line(D, -ww * .3, -wd * .3, ww * .3, -wd * .3, 0, 1.6); door(f[1].sub(-bd * .15, H2 + .15, 0), 0, .8, 1.9, dc, { step: 0 });
      T.box(1.8, 1.7, 2.2, 0, .95, -bd * .2, sh(W, .9)); T.box(2.0, .1, 2.4, 0, 1.85, -bd * .2, snow ? SNOW : P.trim); K.hvac(T, -mw * .2, bd * .2, .15); K.vent(T, mw * .25, bd * .3, .15); K.aerial(T, mw * .3, -bd * .35, .15, 2); K.pv(T, 0, bd * .05, .15, 1.8, PI);
      K.hedge(Y, x0 + mw + .3, zb + wd + .9, hw - .35, zb + wd + .9); K.bench(Y, x0 + mw + ww / 2, hd - .8, 0); K.bin(Y, hw - .4, zb + wd + .4, -HP); K.bike(Y, x0 + mw + .5, hd - 1.5, HP, 0x3a8a5a);
    } else {
      const bw = w - 2.2, bd = d - 1.9, zb = -hd + .4, x0 = -hw + .45, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy }), T = B.sub(0, H, 0), tw = 1.6, td = 3.0, Tw = G.sub(x0 + bw + tw / 2 - .1, 0, zb + bd * .5), ft = block(Tw, tw, td, H + 2.0, sh(W, .82), { pl: fy });
      flat(T, bw, bd, { ph: .45 }); Tw.box(tw + .2, .12, td + .2, 0, H + 2.06, 0, snow ? SNOW : P.trim); ft[1].box(.8, H - 1.0, .06, 0, fy + 2.6 + (H - 2.6) / 2, 0, GL); for (let j = 1; j <= nF; j++) ft[1].box(.9, .1, .08, 0, fy + j * fH, .02, P.trim); door(ft[0], 0, .9, 2.05, dc, { y: fy, can: 'flat', pan: 0 });
      for (let j = 0; j < nF; j++) { const y = fy + j * fH + .02; f[0].box(bw + .1, .14, 1.15, 0, y - .07, .575, P.trim); if (j) { f[0].box(bw + .1, .8, .06, 0, y + .42, 1.12, j & 1 ? AC : AQUA); f[0].box(bw + .14, .05, .1, 0, y + .86, 1.12, 0xd8d8d8); for (const g of [-1, 1]) f[0].box(.06, .8, 1.1, g * (bw / 2 + .02), y + .42, .575, AC); } for (const g of [-1, 0, 1]) f[0].box(.08, fH - .14, 1.0, g * (bw / 2 - .0) * (g ? 1 : 0), y + (fH - .14) / 2, .55, sh(W, .9));
        for (const g of [-1, 1]) { f[0].box(1.6, 2.0, .08, g * bw * .25 - .3, y + 1.0, 0, R() < .3 ? LIT : GL); f[0].box(.8, 1.1, .08, g * bw * .25 + .95, y + 1.45, 0, GL); f[0].box(2.7, 2.1, .04, g * bw * .25 + .15, y + 1.04, 0, P.trim); } }
      f[0].box(bw + .1, .14, 1.15, 0, H - .05, .575, P.trim);
      grid(cols(bd, 4, 1.2), cw(f[3])); grid(cols(bw, 4, 1), cw(f[2], { w: 1.1, h: 1.0 })); for (let j = 1; j < nF; j++) B.box(bw + .06, .1, bd + .04, 0, fy + j * fH, -.03, sh(W, .85));
      for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) K.pv(T, -bw * .25 + j * bw * .4, -bd * .32 + i * 1.5, .15, 1.9, PI); K.hvac(T, bw * .2, bd * .3, .15); K.hvac(T, -bw * .2, bd * .3, .15, .8); K.tank(Tw.sub(0, H + 2.12, 0), 0, 0, 0, .55, .9, 0x8a8e92, .25); K.aerial(Tw, .3, -1.0, H + 2.1, 1.8);
      K.hedge(Y, x0 + .2, hd - .3, x0 + bw - .2, hd - .3, .6); K.bin(Y, hw - .4, hd - .7, -HP); K.bin(Y, hw - .4, hd - 1.3, -HP, 0x4a4a4e); K.bike(Y, hw - .55, zb + .6, HP, 0x3a6a9a); K.bench(Y, hw - .9, zb + bd * .5 + td / 2 + .6, -HP);
    }
  } else if (style === 'adobe') {
    const WD = 0x5a4028, W2 = sh(W, 1.07), PL = [0xd8cdb4, 0xc8b89a, 0xddd0b0, 0xcdb99a][v], CL = [0xb8503a, 0x4a7a9a, 0xc8a040, 0x6a8a5a];
    const roofjunk = (T, bw, bd, n = 3) => { for (let i = 0; i < n; i++) K.tank(T, (i - (n - 1) / 2) * bw * .28, -bd * .32 + (i & 1) * .5, 0, .45, .9, i & 1 ? 0xe8e8e4 : 0x2a2c2e); for (let i = 0; i < 5; i++) K.dish(T, -bw * .38 + i * bw * .19, bd * .28 + (i & 1) * .5, 0, -.4 + i * .3, .36); K.solar(T, bw * .2, 0, 0, PI); K.line(T, -bw * .35, -.2, -bw * .05, -.2, 0, 1.6); };
    const pole = (x, z, tx, ty, tz) => { Y.cyl(.07, 5.5, x, 2.75, z, 0x5a4a38, { seg: 6 }); Y.box(.9, .07, .07, x, 5.2, z, 0x5a4a38); for (const g of [-1, 1]) Y.tube([[x + g * .35, 5.22, z], [(x + tx) / 2 + g * .2, (5.2 + ty) / 2 - .5, (z + tz) / 2], [tx, ty, tz]], .012, 0x1a1a1a, { n: 6, seg: 3 }); };
    if (v === 0) {
      const bw = w - 1.0, bd = d - 2.0, zb = -hd + .4, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, PL, { pl: fy, plC: sh(PL, .85) }), T = B.sub(0, H, 0);
      flat(T, bw, bd, { ph: .45, col: PL, cope: null, deck: 0xb8a888 }); for (let j = 1; j <= nF; j++) B.box(bw + .08, .14, bd + .08, 0, fy + j * fH - .07, 0, sh(PL, .9)); for (const u of cols(bw, 4, .15)) f[0].box(.3, H, .1, u, H / 2, .03, sh(PL, .9));
      const bay = (bw - .3) / 3; for (let i = 0; i < 3; i++) { K.rollup(f[0], (i - 1) * bay, fy, bay - .6, 1.9, [0x5a7a8a, 0x8a8f94, 0x6a8a6a][i], i === 2 ? 1 : 0); K.sign(f[0], (i - 1) * bay, fy + 2.22, bay - .5, .3, CL[i], { n: .08, m: 3 }); }
      grid([-bay, 0, bay], (u, y, j) => balc(f[0], u, y + .02, bay - .5, .9, sh(PL, .93), { k: j & 1 ? 'pick' : 'solid', wash: (j + (u > 0 ? 1 : 0)) % 3 ? j + 1 : 0, tr: WD }), 1); K.ac(f[0], bay * .5, fy + fH + 1.9); K.ac(f[0], -bay * .5, fy + 2 * fH + 1.9);
      for (const j of [1, 3]) { grid(cols(bd, 4, 1.2), cw(f[j], { tr: WD })); K.ac(f[j], bd * .12, fy + fH + .6); K.ac(f[j], -bd * .2, fy + 2 * fH + .6); } grid(cols(bw, 4, 1), cw(f[2], { tr: WD }));
      roofjunk(T.sub(0, .15, 0), bw, bd); for (const u of cols(bw, 3, .3)) for (const z of cols(bd, 3, .3)) if (u || z) K.stub(T, u, z, .1, 1.0); T.box(1.7, 1.9, 2.0, bw * .28, 1.05, bd * .05, PL); door(T.sub(bw * .28, .15, bd * .05 + 1.0), 0, .8, 1.7, WD, { step: 0 }); pole(hw - .3, hd - .3, bw / 2 - .2, H + .3, zb + bd - .3); K.sack(Y, -bay * .6, hd - .5, 0, 0xc8a020); K.crate(Y, bay * 1.0, hd - .55, .5, 0, .2); K.gas(Y, bay * 1.35, hd - .45);
    } else if (v === 1) {
      const bw = w - 1.0, bd = d - 1.8, zb = -hd + .4, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, PL, { pl: fy, plC: sh(PL, .85) }), T = B.sub(0, H, 0), bx = 2.2;
      flat(T, bw, bd, { ph: .5, col: PL, cope: sh(PL, .9), deck: 0xb8a888 });
      for (let j = 1; j < nF; j++) for (const g of [-1, 1]) { const y = fy + j * fH + .02; B.box(bx, .14, bx, g * (bw / 2 - bx / 2 + .85), y - .07, bd / 2 - bx / 2 + .85, P.trim); const q = B.sub(g * (bw / 2 - bx / 2 + .85), y, bd / 2 - bx / 2 + .85); rail(q, -bx / 2 + .04, bx / 2 - .04, bx / 2 - .04, bx / 2 - .04, 0, .85, IRON, { sp: .2, post: 9, t: .04 }); rail(q, g * (bx / 2 - .04), bx / 2 - .04, g * (bx / 2 - .04), -bx / 2 + .2, 0, .85, IRON, { sp: .2, post: 9, t: .04 }); f[0].box(.8, 2.0, .08, g * (bw / 2 - .9), y + 1.0, 0, R() < .3 ? LIT : GL); if ((j + (g > 0)) & 1) q.box(.5, .6, .02, 0, .55, bx / 2, CL[j % 4]); }
      f[0].box(1.9, H + .7, .4, 0, (H + .7) / 2, .12, W2); for (let j = 0; j < nF; j++) for (let a = 0; a < 5; a++) for (let c = 0; c < 4; c++) if (j || a > 2) f[0].box(.2, .2, .06, -.45 + c * .3, fy + j * fH + .5 + a * .38, .32, 0x2a2420); door(f[0].sub(0, 0, .32), 0, .9, 1.4, WD, { y: fy, pan: 0 }); f[0].box(2.1, .12, .6, 0, H + .76, .12, snow ? SNOW : sh(PL, .9));
      grid([-bw * .2, bw * .2], cw(f[0], { tr: WD, w: .8 })); for (const j of [1, 3]) grid(cols(bd, 4, 1.6).map(u => u + (j === 1 ? .5 : -.5)), cw(f[j], { tr: WD })); grid(cols(bw, 4, 1), cw(f[2], { tr: WD })); for (const j of [1, 2, 3]) for (let k = 1; k < nF; k++) if ((j + k) % 2) K.ac(f[j], (j - 2) * .9 + .4, fy + k * fH + .55);
      roofjunk(T.sub(0, .15, 0), bw, bd, 4); T.box(1.9, 1.8, 2.2, 0, 1.0, bd / 2 - 1.3, W2); pole(-hw + .3, hd - .3, -bw / 2 + .3, H + .3, zb + bd - .3); K.bench(Y, bw * .25, hd - .4, 0, WD); K.jar(Y, -bw * .2, hd - .4); K.bike(Y, -bw * .35, hd - .35, 0, 0x5a5a5a);
    } else if (v === 2) {
      const bw = w - 1.0, bd = d - 1.6, zb = -hd + .4, B = G.sub(0, 0, zb + bd / 2), Hs = fy + 3 * fH, f = block(B, bw, bd, Hs, PL, { pl: fy, plC: sh(PL, .85) }), T = B.sub(0, Hs, 0), BRK = 0xa8583a, CON = 0xa8a49a;
      for (let j = 1; j <= 3; j++) B.box(bw + .1, .16, bd + .1, 0, fy + j * fH - .08, 0, CON); for (const u of cols(bw, 4, .16)) for (const z of cols(bd, 4, .16)) { if (Math.abs(u) > bw / 2 - .3 || Math.abs(z) > bd / 2 - .3) { T.box(.32, fH - .16, .32, u, (fH - .16) / 2, z, CON); K.stub(T, u, z, fH, .0); } }
      T.box(bw + .1, .16, bd + .1, 0, fH - .08, 0, CON); T.box(bw + .1, .06, bd + .1, 0, .03, 0, CON); if (snow) T.box(bw - .2, .06, bd - .2, 0, fH + .03, 0, SNOW);
      T.box(bw * .34, 1.5, .2, -bw * .33 + .16, .8, bd / 2 - .12, BRK); T.box(bw * .3, fH - .2, .2, bw * .35 - .16, fH / 2 - .05, bd / 2 - .12, BRK); T.box(.2, fH - .2, bd * .3, -bw / 2 + .12, fH / 2 - .05, -bd * .17, BRK); T.box(.2, 1.0, bd * .3, bw / 2 - .12, .55, bd * .17, BRK); T.box(bw * .3, fH - .2, .2, 0, fH / 2 - .05, -bd / 2 + .12, BRK);
      for (let i = 0; i < 3; i++) T.box(.5, .4, 1.0, -bw * .1 + i * .1, .26 + i * .4, bd * .1, BRK, { ry: i * .2 }); K.sack(T, bw * .2, 0, .06); K.sack(T, bw * .2 + .5, .2, .06); K.drum(T, bw * .1, -bd * .2, .06, 0x3a6a9a); T.box(.08, 3.2, .08, bw * .3, 1.6, -bd * .25, WD, { rz: .15 });
      grid([-bw * .28, bw * .28], (u, y, j) => balc(f[0], u, y + .02, 2.3, .95, sh(PL, .93), { wash: j * 2 + (u > 0), tr: WD }), 1, 3); door(f[0], 0, 1.0, 2.0, WD, { y: fy, tr: W2 }); grid([0], cw(f[0], { tr: WD, w: .7 }), 1, 3); for (const g of [-1, 1]) K.rollup(f[0], g * bw * .28, fy, 2.0, 1.9, g > 0 ? 0x5a7a8a : 0x8a8f94, g > 0 ? .6 : 0);
      for (const j of [1, 3]) { grid(cols(bd, 4, 1.2), cw(f[j], { tr: WD }), 0, 3); K.ac(f[j], bd * .12, fy + fH + .6); } grid(cols(bw, 4, 1), cw(f[2], { tr: WD }), 0, 3);
      const T4 = T.sub(0, fH + .02, 0); K.tank(T4, -bw * .25, -bd * .25, 0, .45, .9, 0x2a2c2e); K.tank(T4, bw * .1, -bd * .3, 0, .45, .9); K.dish(T4, bw * .3, bd * .2, 0, .5); K.dish(T4, -bw * .3, bd * .25, 0, -.3); pole(hw - .3, hd - .3, bw / 2 - .2, Hs + .3, zb + bd - .3); for (let i = 0; i < 4; i++) Y.box(.4, .2, .2, -hw + .5 + (i % 2) * .22, .1 + (i >> 1) * .2, hd - .5, BRK); K.sack(Y, -hw + 1.2, hd - .45);
    } else {
      const bw = w - 1.2, bd = d - 1.8, zb = -hd + .45, B = G.sub(0, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, { bt: .16, r: .15, ph: .5, horn: 1 }), T = B.sub(0, H + .06, 0);
      for (let j = 0; j < nF; j++) { const y = fy + j * fH; for (const u of cols(bw, 4, 1.1)) if (j && Math.abs(u) < 1) { f[0].box(1.2, 1.5, .5, u, y + 1.35, .2, WD); f[0].box(1.3, .1, .6, u, y + .58, .22, sh(WD, .8)); f[0].box(1.3, .1, .6, u, y + 2.12, .22, sh(WD, .8)); for (let i = -2; i < 3; i++) f[0].box(.04, 1.4, .03, u + i * .22, y + 1.35, .46, 0x2a1c10); for (let i = 0; i < 3; i++) f[0].box(1.1, .04, .03, u, y + .95 + i * .4, .46, 0x2a1c10); } else if (j || Math.abs(u) > 1) win(f[0], u, y + 1.0, .7, .9, { arch: 1, tr: P.trim, sill: 0, mul: 0 });
        for (const k of [1, 3]) for (const u of cols(bd, 4, 1.3)) win(f[k], u, y + 1.0, .65, .9, { arch: 1, tr: P.trim, sill: 0, mul: 0, lod: 1 }); for (const u of cols(bw, 3, 1.2)) win(f[2], u, y + 1.0, .65, .9, { arch: 1, tr: P.trim, sill: 0, mul: 0 }); if (j) for (const q of f) q.box(q.L - .3, .1, .08, 0, y - .05, .02, W2); }
      door(f[0], 0, 1.2, 2.1, dc, { y: fy, arch: 1, tr: P.trim }); K.dome(T, bw * .22, -bd * .22, 0, 1.0, P.trim, { drum: 1.3, drumC: W2 }); K.pergola(T, -bw * .15, bd * .18, 0, bw * .4, bd * .32, 2.2); K.bed(T, -bw * .15, bd * .18, 0, HP); K.tank(T, -bw * .3, -bd * .3, 0, .45, .9, 0x2a2c2e); K.dish(T, bw * .3, bd * .3, 0, .4); K.line(T, bw * .05, bd * .05, bw * .35, bd * .05, 0, 1.6);
      rail(Y, -hw + .25, hd - .25, -1.0, hd - .25, 0, 1.3, W2, { k: 'wall', t: .26, cope: sh(W, 1.12) }); rail(Y, 1.0, hd - .25, hw - .25, hd - .25, 0, 1.3, W2, { k: 'wall', t: .26, cope: sh(W, 1.12) }); K.jar(Y, -1.5, hd - .8); K.jar(Y, 1.6, hd - .8, 1.2); K.bench(Y, 2.4, hd - .9, 0, WD);
    }
  } else {
    const TL = P.sh[1], TE = 0x2f8f8a, hotel = (F, u, y, sw, col = TE) => { for (const g of [-1, 1]) F.box(.07, .9, .07, u + g * sw * .4, y + .45, 0, IRON); F.box(sw, .08, .06, u, y + .55, 0, IRON); for (let i = 0; i < 5; i++) F.box(sw * .13, .75, .1, u + (i - 2) * sw * .19, y + 1.05, 0, snow ? SNOW : [col, 0, 0, 0, .25, .4]); };
    const entrance = (F, u, cw2 = 3.0, cd = 1.5) => { F.box(cw2, .16, cd, u, fy + 2.5, cd / 2, P.trim); for (const g of [-1, 1]) F.cyl(.11, 2.45, u + g * (cw2 / 2 - .2), fy + 1.2, cd - .2, P.trim, { seg: 8 }); F.box(2.0, 2.2, .1, u, fy + 1.1, 0, SHOPL); F.box(2.2, 2.32, .06, u, fy + 1.14, 0, IRON); F.box(.06, 2.2, .12, u, fy + 1.1, .02, IRON); F.box(cw2 - .4, fy, cd + .3, u, fy / 2, cd / 2, P.base); if (snow) F.box(cw2 - .2, .06, cd - .2, u, fy + 2.61, cd / 2, SNOW); };
    if (v === 0) {
      const bw = w - 1.0, bd = d - 2.6, zb = -hd + .4, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy }), T = B.sub(0, H, 0), bay = bw / 3;
      flat(T, bw, bd, { ph: .35, cope: P.trim, deck: 0xc8b89a });
      for (let j = 1; j <= nF; j++) { const y = fy + j * fH + .02; f[0].box(bw + .1, .14, 1.1, 0, y - .07, .55, P.trim); if (j < nF) { f[0].box(bw + .1, .78, .03, 0, y + .43, 1.07, AQUA); f[0].box(bw + .14, .05, .08, 0, y + .86, 1.07, 0xe8e8e8); for (const u of [-bay * 1.5, -bay / 2, bay / 2, bay * 1.5]) f[0].box(.08, fH - .14, 1.05, u * .997, y + (fH - .14) / 2, .53, P.trim); for (let i = 0; i < 3; i++) { const u = (i - 1) * bay; f[0].box(1.5, 2.0, .08, u - .25, y + 1.0, 0, R() < .3 ? LIT : GL); f[0].box(1.6, 2.08, .04, u - .25, y + 1.02, 0, P.trim); K.lounger(f[0].sub(0, y, 0), u + .75, .55, 0, i & 1 ? TE : 0xf4f0e8); } } }
      entrance(f[0], 0); for (const g of [-1, 1]) win(f[0], g * bw * .33, fy + .6, 1.6, 1.5, { lod: 0 }); for (const j of [1, 3]) grid(cols(bd, 3, 1.3), cw(f[j], { sh: null })); grid(cols(bw, 4, 1), cw(f[2])); for (const j of [1, 2, 3]) for (let k = 1; k < nF; k++) K.ac(f[j], f[j].L * .22, fy + k * fH + .45);
      const D = T.sub(0, .15, 0); D.box(bw * .5, .35, bd * .42, -bw * .15, .17, bd * .1, 0xe8e4d8); D.box(bw * .5 - .4, .04, bd * .42 - .4, -bw * .15, .35, bd * .1, 0x3aa8c8, { rough: .08, metal: .3 }); for (let i = 0; i < 3; i++) K.lounger(D, bw * .25, -bd * .15 + i * .9, HP, i & 1 ? TE : 0xf4f0e8); K.parasol(D, bw * .36, bd * .32, 0, TE, .9); K.parasol(D, -bw * .36, -bd * .32, 0, 0xe06a3a, .9); K.table(D, -bw * .36, -bd * .32, 0, 2); hotel(T.sub(0, .35, bd / 2 - .12), 0, 0, bw * .55);
      T.box(1.7, 1.9, 1.9, bw / 2 - 1.1, 1.0, -bd / 2 + 1.2, W); T.box(1.9, .1, 2.1, bw / 2 - 1.1, 2.0, -bd / 2 + 1.2, snow ? SNOW : P.trim); K.hvac(T, -bw * .1, -bd * .34, .15, .8);
      K.palmpot(Y, -2.0, hd - .55); K.palmpot(Y, 2.0, hd - .55); K.hedge(Y, -hw + .3, hd - .3, -2.5, hd - .3, .5); K.hedge(Y, 2.5, hd - .3, hw - .3, hd - .3, .5); K.bench(Y, -bw * .33, hd - .95, 0);
    } else if (v === 1) {
      const bw = w - 1.2, bd = d - 2.2, zb = -hd + .5, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy, band: [fy + fH] }), T = B.sub(0, H, 0), bay = (bw - .4) / 4, ad = 1.25;
      hip(T, bw, bd, 1.5, Rf, { over: .45, t: .06 }); B.box(bw + .3, .16, bd + .3, 0, H - .08, 0, P.trim);
      for (let i = 0; i < 4; i++) { const u = (i - 1.5) * bay; K.archway(f[0], u, fy + 1.55, bay, bay - .45, (bay - .45) / 2 + .2, .3, ad - .15, W); if (i === 1 || i === 2) door(f[0], u, .95, 2.0, dc, { y: fy, step: 0, pan: 0, tr: P.trim }); else win(f[0], u, fy + .7, 1.0, 1.3, { lod: 0 }); } for (let i = 0; i < 5; i++) { f[0].box(.42, 1.55, .32, (i - 2) * bay, fy + .78, ad - .15, W); f[0].box(.5, .1, .4, (i - 2) * bay, fy + 1.55, ad - .15, P.trim); }
      f[0].box(bw, fy, ad, 0, fy / 2, ad / 2, P.base); f[0].box(bw, .16, ad, 0, fy + fH - .02, ad / 2, P.trim); rail(f[0], -bw / 2 + .05, ad - .06, bw / 2 - .05, ad - .06, fy + fH + .06, .85, IRON, { sp: .18, post: bay, t: .04 }); for (const g of [-1, 1]) rail(f[0], g * (bw / 2 - .05), .03, g * (bw / 2 - .05), ad - .06, fy + fH + .06, .85, IRON, { sp: .18, post: 9, t: .04 });
      grid(cols(bw, 4, bay / 2 + .2), (u, y, j) => { if (j === 1) { f[0].box(.85, 2.05, .08, u, y + 1.05, 0, R() < .3 ? LIT : GL); f[0].box(.95, 2.13, .05, u, y + 1.07, 0, P.trim); for (const g of [-1, 1]) f[0].box(.42, 2.05, .05, u + g * .7, y + 1.05, .03, P.sh[v]); } else { win(f[0], u, y + .85, .8, 1.3, { sh: P.sh[v], tran: true }); if (j > 1) { f[0].box(1.3, .08, .35, u, y + .72, .17, P.trim); rail(f[0], u - .6, .32, u + .6, .32, y + .76, .55, IRON, { sp: .16, post: 9, t: .03 }); } } }, 1);
      for (const j of [1, 3]) grid(cols(bd, 3, 1.3), cw(f[j], { sh: P.sh[v], w: .8 })); grid(cols(bw, 4, 1), cw(f[2], { sh: P.sh[v], w: .8 })); K.dormer(faces(T, bw, bd)[0], 0, .2, 1.2, 1.0, Rf, W); chim(T, bw * .25, -bd * .15, .5, 1.3, { col: W, pots: 2, s: .6 });
      for (const g of [-1, 1]) K.pot(f[0], g * (bw / 2 - .4), ad + .3, GY, 1.2, 0xd0508a); K.palmpot(Y, -hw + .4, hd - .45); K.table(Y, bw * .2, hd - .6, 0, 2, 0xe8e4d8, HP); K.table(Y, -bw * .2, hd - .6, 0, 2, 0xe8e4d8, HP);
    } else if (v === 2) {
      const bw = w - 1.0, bd0 = d - 1.4, zb = -hd + .4, st = 1.5;
      for (let j = 0; j < 3; j++) { const bd = bd0 - j * st, y = fy + j * fH, B = G.sub(0, j ? y : 0, zb + bd / 2), hh = j ? fH : fy + fH, f = block(B, bw - j * .0, bd, hh, j & 1 ? sh(W, .95) : W, j ? {} : { pl: fy }), T = B.sub(0, hh, 0), y0 = j ? 0 : fy;
        if (j < 2) { T.box(bw, .1, st + .2, 0, .05, bd / 2 - st / 2, 0xc8b89a); rail(T, -bw / 2 + .04, bd / 2 - .05, bw / 2 - .04, bd / 2 - .05, .1, .8, 0xe8e8e8, { k: 'glass', post: 2.4, t: .04 }); for (const g of [-1, 1]) { T.box(.1, .9, st, g * (bw / 2 - .05), .5, bd / 2 - st / 2, W); T.box(bw * .2, .4, .4, g * bw * .28, .3, bd / 2 - .3, P.trim); T.box(bw * .2 - .1, .25, .3, g * bw * .28, .6, bd / 2 - .3, snow ? SNOW : GRN); } K.lounger(T.sub(0, .1, 0), -bw * .05, bd / 2 - st * .6, HP, j ? TE : 0xf4f0e8); K.parasol(T, bw * .1, bd / 2 - st * .5, .1, j ? 0xe06a3a : TE, .8); }
        else { flat(T, bw, bd, { ph: .35, cope: P.trim, deck: 0xc8b89a }); K.pv(T, -bw * .2, 0, .15, 1.9, PI); K.pv(T, bw * .2, 0, .15, 1.9, PI); K.tank(T, bw * .3, -bd * .25, .15, .45, .8); K.hvac(T, -bw * .25, -bd * .25, .15, .8); hotel(T.sub(0, .35, bd / 2 - .12), 0, 0, bw * .5, 0xe06a3a); }
        for (const u of cols(bw, 3, 1.4)) { f[0].box(1.5, 2.0, .08, u, y0 + 1.0, 0, R() < .3 ? LIT : GL); f[0].box(1.6, 2.08, .04, u, y0 + 1.02, 0, P.trim); } for (const k of [1, 3]) for (const u of cols(bd, Math.max(2, 4 - j), 1.2)) win(f[k], u, y0 + .9, .9, 1.2, { lod: 0 }); for (const u of cols(bw, 4, 1)) win(f[2], u, y0 + .9, .9, 1.2, { lod: 0 }); }
      K.palmpot(Y, -hw + .45, hd - .45); K.palmpot(Y, hw - .45, hd - .45); K.hedge(Y, -hw + .9, hd - .3, -1.1, hd - .3, .5); K.hedge(Y, 1.1, hd - .3, hw - .9, hd - .3, .5);
    } else {
      const ww = (w - 1.0 - 2.0) / 2, bd = d - 2.2, zb = -hd + .4, tw = 2.3, Tw = G.sub(0, 0, zb + bd / 2 + .3), Ht = H + 1.6, ft = block(Tw, tw, bd * .7, Ht, sh(W, .93), { pl: fy });
      hip(Tw.sub(0, Ht, 0), tw, bd * .7, 1.3, snow ? SNOW : TE, { over: .3 }); ft[0].box(.9, Ht - 3.4, .06, 0, 3.2 + (Ht - 3.4) / 2, 0, GL); for (let j = 1; j <= nF; j++) ft[0].box(1.0, .1, .08, 0, fy + j * fH, .02, P.trim); entrance(ft[0], 0, 2.3, 1.2);
      for (const g of [-1, 1]) { const B = G.sub(g * (tw / 2 + ww / 2 - .05), 0, zb + bd / 2), f = block(B, ww, bd, H, W, { pl: fy }), T = B.sub(0, H, 0); flat(T, ww, bd, { ph: .4, cope: P.trim, deck: 0xc8b89a });
        grid([0], (u, y, j) => balc(f[0], u, y + .02, ww - .5, 1.0, TE, { k: 'pick', sp: .16 }), 1); win(f[0], 0, fy + .7, 1.4, 1.4, { lod: 0 }); grid(cols(bd, 3, 1.3), cw(f[g > 0 ? 1 : 3], { w: .8, sh: P.sh[v] })); grid(cols(ww, 2, .8), cw(f[2], { w: .8 }));
        const D = T.sub(0, .15, 0); if (g > 0) { hip(D.sub(0, 2.2, bd * .15), ww - .8, 2.4, 1.1, snow ? SNOW : THA, { over: .35, t: .1, n: 3, fa: .2, ridge: 0 }); for (const e of [-1, 1]) for (const k of [-1, 1]) D.cyl(.07, 2.2, e * (ww / 2 - .6), 1.1, bd * .15 + k * 1.0, 0x9a7a44, { seg: 6 }); D.box(ww - 1.4, 1.0, .5, 0, .5, bd * .15, 0x7a5a34); D.box(ww - 1.2, .06, .7, 0, 1.03, bd * .15, 0xb08a58); K.table(D, 0, -bd * .25, 0, 3); }
        else { K.pv(D, 0, bd * .25, 0, ww - .8, PI); K.pv(D, 0, bd * .25 - 1.5, 0, ww - .8, PI); K.tank(D, 0, -bd * .28, 0, .5, .9); K.hvac(D, 0, -bd * .05, 0, .8); } }
      K.palmpot(Y, -1.7, hd - .5); K.palmpot(Y, 1.7, hd - .5); K.lounger(Y, -hw + .7, hd - 1.2, 0); K.parasol(Y, -hw + 1.4, hd - 1.0, 0, 0xe06a3a, .9); K.bike(Y, hw - .9, hd - .5, 0, TE); K.bench(Y, hw - 1.2, hd - 1.2, 0);
    }
  }
  K.plot(w, d);
}

/* warehouses, sheds, markets: ridge / vaults run front to back */
function warehouse(K, w, d) {
  const { G, Y, P, v, snow, style, W, Rf, win, door, gable, hip, lean, block, mud, flat, rail, bar, R, chim } = K, hw = w / 2, hd = d / 2, dc = P.door[v], MR = { metal: .4, rough: .5 };
  const cols = (L, n, pad = 1) => Array.from({ length: n }, (_, i) => n > 1 ? (i / (n - 1) - .5) * (L - 2 * pad) : 0);
  const stack = (F, u, n, k = 2, a = 0) => { const y = K.pallet(F, u, n, 0, a); for (let i = 0; i < k; i++) K.crate(F, u + R.range(-.05, .05), n, .9 - i * .15, y + i * .72, a + R.range(-.2, .2), [0x9a7a48, 0x8a6a40, 0xa88a58][i % 3]); };
  if (style === 'town') {
    if (v === 0) {
      const bw = w - 1.2, bd = d - 2.8, zb = -hd + .5, H = 4.6, C = 0xa8b0b4, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, C, { pl: 1.0, plC: 0x8a5a48, mat: MR }), rh = bw * .17;
      K.ribs(f, H, 1.0, .55, sh(C, .86)); gable(B.sub(0, H, 0, HP), bd, bw, rh, snow ? SNOW : 0x6a7f8c, { wall: C, rib: .6, over: .25, verge: .2, mat: MR, gut: [1, -1], dp: [[1, 1], [-1, 1], [1, -1], [-1, -1]], H });
      for (const g of [-1, 1]) { K.rollup(f[0], g * bw * .25, .18, 2.7, 3.3, 0x5a6268, g > 0 ? .0 : .55); f[0].box(3.3, .1, 1.1, g * bw * .25, 3.9, .55, 0x5a6268, { rx: .12, metal: .4 }); K.bollard(f[0], g * bw * .25 - 1.65, .5, GY); K.bollard(f[0], g * bw * .25 + 1.65, .5, GY); }
      door(f[0], 0, .85, 2.0, 0x3a5a7a, { y: .3, pan: 0, tr: 0x6a7076 }); K.sign(f[0], 0, H + rh * .35, bw * .4, .6, 0x2f4a6a, { n: .08, m: 4 }); f[0].box(.3, .2, .3, 0, 2.6, .15, [0xfff2c0, 0, 0, 0, .6, .3]);
      for (const j of [1, 3]) { for (const u of cols(bd, 4, 1.6)) win(f[j], u, 3.2, 1.6, .7, { lod: 0, tr: 0x6a7076 }); } door(f[1], bd * .3, .85, 2.0, 0x3a5a7a, { y: .3, pan: 0, tr: 0x6a7076 }); door(f[2], 0, .85, 2.0, 0x3a5a7a, { y: .3, pan: 0, tr: 0x6a7076 });
      const T = B.sub(0, H + rh, 0); for (const z of cols(bd, 3, 2)) { T.cyl(.3, .4, 0, .25, z, 0x8a9096, { seg: 8, metal: .6 }); T.sph(.36, 0, .45, z, snow ? SNOW : 0x9aa0a6, { seg: 8, half: 1, metal: .6 }); } for (const g of [-1, 1]) for (const z of cols(bd, 3, 2.6)) T.box(1.4, .04, .9, g * bw * .25, -rh * .5 + .12, z, snow ? SNOW : 0xc8d4d8, { rz: -g * Math.atan(rh / (bw / 2)), rough: .3 });
      stack(Y, -hw + 1.0, hd - 1.0, 2, .1); stack(Y, -hw + 2.3, hd - .9, 1, -.1); K.pallet(Y, hw - 1.0, hd - .9, 0, .2, 4); K.drum(Y, hw - .5, zb + bd + .5); K.drum(Y, hw - .5, zb + bd + 1.1, 0, 0x8c3626); Y.ext([[-.5, 0], [.5, 0], [.62, .95], [-.62, .95]], 1.6, 0, 0, hd - .75, 0x3a6a4a, { bevel: 0 }); Y.box(1.66, .06, 1.3, 0, .98, hd - .75, snow ? SNOW : 0x2f5a3c);
    } else if (v === 1) {
      const bw = w - 1.6, bd = d - 2.0, zb = -hd + .5, H = 4.2, BR = 0x9a5a48, B = G.sub(-.3, 0, zb + bd / 2), f = block(B, bw, bd, H, BR, { pl: .5, band: [H - .1], bandC: sh(BR, .8) }), n = 4, L = bd / n, T = B.sub(0, H, 0, PI);
      for (let i = 0; i < n; i++) { const z0 = -bd / 2 + i * L; T.ext([[z0, -.02], [z0 + L, -.02], [z0 + L * .22, 1.7]], bw, 0, 0, 0, BR, { bevel: 0 }); T.ext([[z0 + L * .22 - .06, 1.78], [z0 + L + .1, .0], [z0 + L + .1, -.1], [z0 + L * .22 - .06, 1.6]], bw + .3, 0, 0, 0, snow ? SNOW : 0x6a6e72, { bevel: 0, ...MR }); T.box(bw - .4, 1.25, .06, 0, .78, z0 + L * .1, R() < .4 ? LIT : GL, { rx: -Math.atan(L * .22 / 1.7) }); for (const u of cols(bw, 6, .25)) T.box(.07, 1.4, .1, u, .8, z0 + L * .1 - .02, 0x5a5e62, { rx: -Math.atan(L * .22 / 1.7) }); T.box(bw + .3, .08, .12, 0, .12, z0 + .02, 0x5a5e62); }
      for (const j of [1, 3]) for (const u of cols(bd, 5, 1.3)) { win(f[j], u, 1.6, 1.0, 1.5, { lod: 0, arch: 1, tr: P.trim }); f[j].box(.4, H, .16, u + (bd - 2.6) / 8, H / 2, .02, sh(BR, .9)); } for (const u of cols(bw, 3, 1.5)) win(f[2], u, 1.6, 1.0, 1.5, { lod: 0, arch: 1 });
      f[0].box(2.6, 3.1, .1, -bw * .2, 1.75, 0, 0x4a5a4a); K.arch(f[0], -bw * .2, 3.3, 2.6, .1, 0, 0x4a5a4a); K.arch(f[0], -bw * .2, 3.3, 2.9, .06, 0, P.trim); for (const g of [-1, 1]) f[0].box(.14, 3.1, .14, -bw * .2 + g * 1.38, 1.75, .02, P.trim); f[0].box(.06, 3.4, .12, -bw * .2, 1.9, .03, sh(0x4a5a4a, .7)); door(f[0], bw * .28, .9, 2.0, 0x4a5a4a, { y: .5 }); win(f[0], bw * .28, 2.9, .9, .8, { lod: 0, arch: 1 }); K.sign(f[0], bw * .1, H - .5, bw * .5, .5, 0x2a2c2e, { n: .06, m: 5, txt: 0xd8c8a0 });
      const cx = hw - .95, cz = hd - 3.3; Y.box(1.5, 1.2, 1.5, cx, .6, cz, BR); Y.lathe([[0, 1.2], [.62, 1.2], [.6, 1.5], [.52, 1.5], [.36, 9.6], [.44, 9.7], [.44, 9.9], [.3, 9.9], [.3, 9.6], [0, 9.6]], cx, 0, cz, sh(BR, .95), { axis: 'y', seg: 10, crease: .8 }); for (const y of [4, 6.5, 8.6]) Y.cyl(.6 - (y - 1.5) * .0296 + .02, .1, cx, y, cz, 0x3a3d40, { seg: 10, metal: .6 }); if (snow) Y.cyl(.45, .06, cx, 9.93, cz, SNOW, { seg: 10 });
      stack(Y, hw - .9, hd - 1.0, 2); K.drum(Y, hw - .6, hd - 2.0); K.drum(Y, hw - 1.2, hd - 2.1, 0, 0x8c3626); K.pallet(Y, -hw + 1.2, hd - .8, 0, .1, 3); for (let i = 0; i < 3; i++) Y.box(.5, .5, .5, hw - 1.0, .25, 0 + i * .6, 0x2a2a2a, { ry: i });
    } else if (v === 2) {
      const bw = w - 1.4, bd = d - 2.2, zb = -hd + .5, r = bw / 2, k = .78, C = snow ? SNOW : 0x8f9a94, B = G.sub(0, 0, zb + bd / 2), E = 0x7a8680;
      B.box(bw + .3, .4, bd + .1, 0, .2, 0, 0x8a8478); K.vault(B.sub(0, .4, 0), bd, r, C, { k, rib: 1.1, mat: MR }); for (const g of [-1, 1]) { const q = B.sub(0, .4, g * bd / 2, g > 0 ? 0 : PI); q.loft([{ at: 0, pts: [...Array.from({ length: 13 }, (_, i) => [Math.cos(PI * i / 12) * (r - .08), Math.sin(PI * i / 12) * (r - .08) * k]), [-(r - .08), 0]].slice(0, 13) }, { at: .08, pts: Array.from({ length: 13 }, (_, i) => [Math.cos(PI * i / 12) * (r - .08), Math.sin(PI * i / 12) * (r - .08) * k]) }], 0, 0, 0, E, { axis: 'z', crease: .5, ...MR });
        if (g > 0) { for (const e of [-1, 1]) { q.box(2.0, 3.4, .1, e * 1.02, 1.7, .12, 0x5a6a62, MR); bar(q, [e * .1, .1, .18], [e * 1.95, 3.3, .18], .04, 0x4a5a52); bar(q, [e * 1.95, .1, .18], [e * .1, 3.3, .18], .04, 0x4a5a52); q.box(2.0, .1, .14, e * 1.02, 1.7, .14, 0x4a5a52); } q.box(5.0, .12, .2, 0, 3.5, .16, 0x3a3d40); q.box(.5, .4, .06, 0, r * k - .7, .1, GL); for (const e of [-1, 1]) win(q, e * (r - 1.0), .9, .8, .8, { lod: 0 }); }
        else { door(q.sub(0, 0, .08), 1.5, .9, 2.0, 0x5a6a62, { y: .0, pan: 0, step: 0 }); win(q.sub(0, 0, .08), -1.2, 1.0, 1.2, .9, { lod: 0 }); } }
      const T = B.sub(0, .4 + r * k, 0); for (const z of cols(bd, 3, 2)) { T.cyl(.22, .6, 0, .2, z, 0x8a9096, { seg: 7, metal: .6 }); T.cyl(.36, .08, 0, .54, z, snow ? SNOW : 0x6a6e72, { seg: 7, rt: .5 }); }
      const ow = 2.4, od = 3.2, O = G.sub(-hw + ow / 2 + .2, 0, hd - od / 2 - .4); const fo = 0; Y.cyl(.6, 2.4, hw - .9, .95, hd - 1.2, 0xe8e4d8, { seg: 10, rx: HP }); for (const g of [-1, 1]) Y.box(1.0, .5, .12, hw - .9, .25, hd - 1.2 + g * .8, IRON); for (const g of [-1, 1]) Y.sph(.6, hw - .9, .95, hd - 1.2 + g * 1.2, 0xe8e4d8, { seg: 10, sz: .35 }); K.bollard(Y, hw - 1.7, hd - .5); K.bollard(Y, hw - 1.7, hd - 1.9);
      stack(Y, -hw + 1.0, hd - .9, 2, .1); K.drum(Y, -hw + 2.1, hd - .6); K.drum(Y, -hw + 2.7, hd - .7, 0, 0x8c3626); K.tyres(Y, -hw + .6, hd - 2.0, 0, 4);
    } else {
      const bw = w - 3.0, bd = d - 1.8, zb = -hd + .5, x0 = -hw + .5, H = 5.0, BR = 0x8f5444, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = block(B, bw, bd, H, BR, { pl: .5, band: [H - .12], bandC: P.trim, q: 1 }), rh = bw * .2, mw = bw * .34;
      gable(B.sub(0, H, 0, HP), bd, bw, rh, snow ? SNOW : 0x5a5f66, { wall: BR, over: .25, verge: .22, n: 5 }); const M = B.sub(0, H + rh * (1 - mw / bw) - .05, 0); M.box(mw, .9, bd - 1.6, 0, .45, 0, 0x6a5a50); for (const g of [-1, 1]) for (const z of cols(bd - 1.6, 6, .7)) M.box(.06, .5, 1.0, g * (mw / 2 + .01), .5, z, R() < .3 ? LIT : GL); gable(M.sub(0, .9, 0, HP), bd - 1.6, mw, mw * .22, snow ? SNOW : 0x5a5f66, { wall: 0x6a5a50, over: .2, verge: .15, n: 2 });
      for (const g of [-1, 1]) { const u = g * bw * .24; f[0].box(2.0, 2.6, .1, u, 1.5, 0, 0x4a4038); K.arch(f[0], u, 2.8, 2.0, .1, 0, 0x4a4038); K.arch(f[0], u, 2.8, 2.3, .06, 0, P.trim); f[0].box(.06, 3.4, .12, u, 1.9, .03, 0x3a3028); for (const e of [-1, 1]) f[0].box(.14, 2.6, .14, u + e * 1.08, 1.5, .02, P.trim); }
      f[0].box(1.1, 1.4, .1, 0, H + .3, 0, 0x4a4038); f[0].box(1.3, .1, .16, 0, H + 1.05, .02, P.trim); f[0].box(.14, .14, 1.4, 0, H + rh - .2, .6, 0x3a3028); bar(f[0], [0, H + rh - .3, 1.2], [0, H + rh - 1.0, 1.2], .015, 0x2a2a2a); f[0].box(.14, .2, .14, 0, H + rh - 1.1, 1.2, IRON); K.sign(f[0], 0, 3.9, bw * .7, .5, 0xe8e0c8, { n: .05, m: 6, txt: 0x3a3028, fr: 0x3a3028 });
      for (const j of [1, 3]) for (const u of cols(bd, 5, 1.4)) { if (j === 3 || Math.abs(u) > 2.5) win(f[j], u, 1.4, .9, 1.4, { lod: 0, arch: 1 }); win(f[j], u, 3.3, .9, 1.0, { lod: 0, arch: 1 }); } for (const u of cols(bw, 3, 1.2)) win(f[2], u, 3.3, .9, 1.0, { lod: 0, arch: 1 });
      const ow = hw - .4 - (x0 + bw), od = bd * .5, O = G.sub(x0 + bw + ow / 2, 0, zb + bd - od / 2 - .8), fo = block(O, ow, od, 3.0, W, { pl: .4 }); flat(O.sub(0, 3.0, 0), ow, od, { ph: .3 }); door(fo[0], 0, .85, 2.0, dc, { y: .4, can: 'flat' }); for (const u of cols(od, 2, 1.1)) win(fo[1], u, 1.3, .9, 1.1, {}); K.hvac(O, 0, -od * .2, 3.15, .7); K.aerial(O, ow * .2, od * .3, 3.1, 1.6);
      stack(Y, hw - 1.0, zb + .8, 2, .1); stack(Y, hw - 1.1, zb + 2.2, 1); K.drum(Y, hw - .6, zb + 3.3, 0, 0x7a5a38); K.drum(Y, hw - 1.2, zb + 3.4, 0, 0x7a5a38); K.pallet(Y, hw - 1.0, hd - .8, 0, 0, 3); K.bin(Y, x0 + bw + .4, hd - .5, 0);
    }
  } else if (style === 'adobe') {
    const WD = 0x5a4028, W2 = sh(W, 1.07), bigdoor = (F, u, dw, dh, col) => { F.box(dw, dh, .1, u, .2 + dh / 2, 0, col); K.arch(F, u, .2 + dh, dw, .1, 0, col); K.arch(F, u, .2 + dh, dw + .3, .06, 0, P.trim); F.box(.06, dh + dw / 2, .12, u, .2 + (dh + dw / 2) / 2, .02, sh(col, .6)); for (const g of [-1, 1]) { F.box(.15, dh, .14, u + g * (dw / 2 + .07), .2 + dh / 2, .01, P.trim); for (let i = 0; i < 3; i++) F.box(dw / 2 - .1, .07, .12, u + g * dw / 4, .6 + i * dh * .33, .02, 0x2a2420, { metal: .5 }); } };
    if (v === 0) {
      const bw = w - 1.2, bd = d - 1.8, zb = -hd + .4, H = 3.2, B = G.sub(0, 0, zb + bd / 2), r = bw / 6, f = block(B, bw, bd, H, W, { pl: .5, plC: sh(W, .9) });
      for (let i = -1; i < 2; i++) { K.vault(B.sub(i * r * 2, H, 0), bd - .3, r - .04, snow ? SNOW : W2, { k: .95 }); for (const g of [-1, 1]) { const q = f[g > 0 ? 0 : 2]; K.arch(q, i * r * 2 * g, H - .05, r * 2 + .1, .34, -.17, W); if (g > 0) { bigdoor(q, i * r * 2, 1.7, 1.9, i ? WD : dc); q.cyl(.22, .1, i * r * 2, H + r * .45, .0, 0x1a1612, { rx: HP, seg: 8 }); } else for (let k = 0; k < 3; k++) q.box(.12, .5, .08, i * r * 2 + (k - 1) * .35, H - .2, 0, 0x1a1612); } }
      for (const j of [1, 3]) for (const u of cols(bd, 5, 1.4)) { f[j].ext([[0, 0], [.7, 0], [0, H - .6]], .6, u, 0, 0, W2, { bevel: 0 }); } for (const j of [1, 3]) for (const u of cols(bd, 4, 2.8)) f[j].box(.5, .3, .08, u, H - .7, 0, 0x1a1612);
      for (let i = 0; i < 5; i++) K.sack(Y, -hw + .8 + (i % 3) * .5, hd - .5 - (i > 2 ? .45 : 0), 0, null, 1.1); K.jar(Y, hw - .8, hd - .5, 1.3); K.jar(Y, hw - 1.3, hd - .55); Y.box(1.6, .1, .9, 1.2, .62, hd - .6, WD); for (const g of [-1, 1]) Y.torus(.42, .05, 1.2 + g * .0, .42, hd - .6 + g * .5, WD, { seg: 10 }); bar(Y, [.4, .62, hd - .6], [-.6, .3, hd - .5], .04, WD); for (let i = 0; i < 3; i++) K.sack(Y, .8 + i * .4, hd - .6, .66);
    } else if (v === 1) {
      const bw = w - 1.0, bd = d - 1.0, t = 2.3, H = 3.4, zb = -hd + .5, B = G.sub(0, 0, 0);
      for (const g of [-1, 1]) { mud(B.sub(g * (bw / 2 - t / 2), 0, 0), t, bd, H, W, { bt: .06, r: .1 }); mud(B.sub(0, 0, g * (bd / 2 - t / 2)), bw - 2 * t + .3, t, H, W, { bt: .06, r: .1, ph: g > 0 ? .9 : .4 }); for (const e of [-1, 1]) { B.cyl(.75, H + 1.0, g * (bw / 2 - .25), (H + 1.0) / 2, e * (bd / 2 - .25), W2, { seg: 10, rt: .86 }); B.cyl(.72, .3, g * (bw / 2 - .25), H + 1.15, e * (bd / 2 - .25), W2, { seg: 10, rt: 1.12 }); if (snow) B.cyl(.7, .06, g * (bw / 2 - .25), H + 1.33, e * (bd / 2 - .25), SNOW, { seg: 10 }); } }
      const F0 = B.sub(0, 0, bd / 2, 0); F0.box(3.2, H + 1.3, .5, 0, (H + 1.3) / 2, -.1, W2); F0.box(3.5, .15, .6, 0, H + 1.37, -.1, P.trim); bigdoor(F0.sub(0, 0, .16), 0, 2.0, 2.2, WD); for (let i = -2; i < 3; i++) F0.box(.3, .3, .5, i * .6, H + 1.6, -.1, W2);
      const cw2 = bw - 2 * t, cd = bd - 2 * t; B.box(cw2 + .1, .1, cd + .1, 0, GY + .03, 0, snow ? SNOW : sh(P.pave, .92)); for (const g of [-1, 1]) { const q = B.sub(g * (cw2 / 2), 0, 0, g > 0 ? -HP : HP); lean(q, 0, 2.3, cd, 1.1, .5, snow ? SNOW : 0xa88a62, { n: 2 }); for (const u of cols(cd, 4, .2)) q.cyl(.07, 2.3, u, 1.15, 1.0, WD, { seg: 5 }); for (const u of cols(cd, 3, 1.6)) q.box(.9, 1.7, .06, u, 1.05, .02, 0x1a1612); }
      B.cyl(.55, .6, 0, GY + .3, -cd * .15, 0x9a8a70, { seg: 10 }); B.cyl(.42, .05, 0, GY + .56, -cd * .15, 0x2a4a5a, { seg: 10, rough: .1 }); for (const g of [-1, 1]) bar(B, [g * .5, GY + .6, -cd * .15], [g * .5, 1.7, -cd * .15], .04, WD); bar(B, [-.6, 1.7, -cd * .15], [.6, 1.7, -cd * .15], .04, WD);
      const C = B.sub(0, GY + .06, 0); for (let i = 0; i < 4; i++) K.sack(C, -cw2 * .25 + (i % 2) * .5, cd * .3 - (i >> 1) * .45, 0, null, 1.1); K.crate(C, cw2 * .25, cd * .3, .7); K.crate(C, cw2 * .25, cd * .3, .5, .56, .3); K.crate(C, cw2 * .22, cd * .1, .6, 0, .2); K.jar(C, -cw2 * .3, -cd * .35, 1.3); K.jar(C, cw2 * .3, -cd * .35, 1.2); K.drum(C, cw2 * .1, -cd * .38, 0, 0x3a6a9a);
      K.tank(B, bw / 2 - t / 2, -bd * .2, H + .06, .5, .9, 0x2a2c2e); K.dish(B, -bw / 2 + t / 2, bd * .2, H + .06, -.5); K.bed(B, -bw / 2 + t / 2, -bd * .15, H + .06, 0);
    } else if (v === 2) {
      const bw = w - 1.4, bd = d - 2.6, zb = -hd + .5, H = 4.2, PL = 0xcbbb9c, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, PL, { pl: .6, plC: sh(PL, .85) }), rh = bw * .16, RU = snow ? SNOW : 0x9a6a4a;
      gable(B.sub(0, H, 0, HP), bd - .4, bw - .3, rh, RU, { rib: .55, over: .0, verge: 0, barge: 0, mat: { metal: .3, rough: .7 } }); for (const g of [-1, 1]) { const q = f[g > 0 ? 0 : 2]; q.box(bw, rh + .5, .28, 0, H + (rh + .5) / 2, -.14, PL); q.box(bw * .5, .5, .28, 0, H + rh + .7, -.14, PL); q.box(bw * .5 + .1, .07, .36, 0, H + rh + .98, -.14, sh(PL, .9)); for (const e of [-1, 1]) q.box(bw * .25 + .05, .07, .36, e * bw * .375, H + rh + .53, -.14, sh(PL, .9)); }
      for (const g of [-1, 1]) K.rollup(f[0], g * bw * .25, .2, 2.8, 3.0, g > 0 ? 0x5a7a8a : 0x7a8a6a, g > 0 ? .7 : 0); K.sign(f[0], 0, H + rh * .5 + .3, bw * .45, .5, 0x3a6a4a, { n: .05, m: 4 }); for (let i = 0; i < 4; i++) f[0].box(.35, H, .14, (i - 1.5) * bw / 3 * .98, H / 2, .02, sh(PL, .9));
      for (const j of [1, 3]) for (const u of cols(bd, 4, 1.6)) { f[j].box(1.2, .6, .08, u, 3.3, 0, 0x1a1612); for (let k = 0; k < 4; k++) f[j].box(.05, .6, .1, u - .45 + k * .3, 3.3, .01, PL); f[j].box(.35, H, .14, u + (bd - 3.2) / 6, H / 2, .02, sh(PL, .9)); } door(f[1], -bd * .35, .9, 2.0, 0x5a7a8a, { y: .3, pan: 0 });
      for (let i = 0; i < 6; i++) K.drum(Y, -hw + .6 + (i % 3) * .6, hd - .5 - (i > 2 ? .6 : 0), 0, i % 2 ? 0x8c3626 : 0x3a6a9a); K.tyres(Y, hw - .6, hd - .6, 0, 4); K.tyres(Y, hw - 1.25, hd - .55, 0, 2); stack(Y, hw - .9, hd - 1.8, 1, .1); for (let i = 0; i < 4; i++) K.sack(Y, 0 + (i % 2) * .5 - .2, hd - .5 - (i >> 1) * .42, 0, null, 1.1); K.tank(Y, -hw + .7, zb + bd * .3, 0, .5, 1.0, 0x2a2c2e, 2.6);
    } else {
      const bw = w - 1.4, bd = d - 1.8, zb = -hd + .5, H = 3.6, B = G.sub(0, 0, zb + bd / 2), f = mud(B, bw, bd, H, W, { bt: .1, r: .15, ph: .5 }), T = B.sub(0, H + .06, 0), r = Math.min(bw / 4, bd / 6) - .25;
      for (const g of [-1, 1]) for (let i = -1; i < 2; i++) K.dome(T, g * bw / 4 * .92, i * bd / 3 * .92, 0, r, i === 0 && g > 0 ? 0x4f9a94 : P.trim, { drum: .3, seg: 12 }); for (let i = 0; i < 2; i++) { T.box(.6, 1.4, .6, 0, .7, (i - .5) * bd / 3 * .92, W2); for (let k = 0; k < 4; k++) T.box(.3, .6, .05, Math.sin(k * HP) * .3, 1.0, (i - .5) * bd / 3 * .92 + Math.cos(k * HP) * .3, 0x1a1612, { ry: k * HP }); T.box(.7, .1, .7, 0, 1.45, (i - .5) * bd / 3 * .92, snow ? SNOW : W); }
      for (const g of [-1, 1]) bigdoor(f[0], g * bw * .25, 1.8, 2.0, g > 0 ? dc : WD); for (const j of [1, 3]) for (const u of cols(bd, 5, 1.4)) { win(f[j], u, 2.0, .6, .7, { arch: 1, tr: P.trim, sill: 0, mul: 0, lod: 1, h: .6 }); f[j].ext([[0, 0], [.6, 0], [0, H - .8]], .5, u + (bd - 2.8) / 8, 0, 0, W2, { bevel: 0 }); } for (const q of f) q.box(q.L - .4, .12, .1, 0, H - .5, .02, W2);
      K.jar(Y, -.5, hd - .5, 1.3); K.jar(Y, .1, hd - .45, 1.1); K.jar(Y, .6, hd - .55, .9); for (let i = 0; i < 4; i++) K.sack(Y, -hw + .9 + (i % 2) * .5, hd - .5 - (i >> 1) * .42, 0, i === 1 ? 0xc8a020 : null, 1.1); K.crate(Y, hw - .9, hd - .6, .7); K.crate(Y, hw - .9, hd - .6, .5, .56, .4); K.bench(Y, hw - 2.2, hd - .5, 0, WD);
    }
  } else {
    const TE = 0x2f8f8a, TH = snow ? SNOW : THA, BAM = 0x9a7a44, buoy = (F, u, n, y = 0, c = 0xe0502a) => { F.sph(.26, u, y + .26, n, c, { seg: 7 }); F.cyl(.04, .2, u, y + .58, n, 0x3a3a3a, { seg: 4 }); };
    if (v === 0) {
      const bw = w - 2.6, bd = d - 3.6, zb = -hd + .5, x0 = -hw + .5, H = 3.9, B = G.sub(x0 + bw / 2, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: .5 }), rh = bw * .3;
      K.clap(f, H, sh(W, .86), .7, .32); gable(B.sub(0, H, 0, HP), bd, bw, rh, Rf, { wall: W, rib: .5, over: .35, verge: .3, mat: { metal: .35, rough: .5 } });
      f[0].box(bw - 1.4, 3.1, .08, 0, 1.6, -.0, 0x16130f); for (const g of [-1, 1]) f[0].box(.16, 3.2, .16, g * (bw / 2 - .7), 1.65, .03, P.trim); f[0].box(bw - 1.1, .18, .18, 0, 3.25, .03, P.trim); f[0].cyl(.4, .08, 0, H + rh * .45, 0, GL, { rx: HP, seg: 8 }); f[0].cyl(.5, .05, 0, H + rh * .45, 0, P.trim, { rx: HP, seg: 8 }); f[0].torus(.3, .08, bw / 2 - .35, 2.2, .1, 0xe8502a, { seg: 10 });
      const zf = zb + bd, sx = x0 + bw / 2; for (const g of [-1, 1]) bar(Y, [sx + g * .7, .3, zf - .5], [sx + g * .7, .05, hd - .3], .05, 0x5a5e62, { metal: .6 }); for (let i = 0; i < 5; i++) Y.box(1.9, .1, .2, sx, .12 - i * .01, zf + .3 + i * .6, WOOD); K.boat(Y, sx, zf + .3, .25, 4.6, 0xe8e4d8, 0); Y.box(.9, .5, .9, sx, .65, zf - .6, 0xe8e4d8); Y.box(1.0, .06, 1.0, sx, .93, zf - .6, TE);
      const rx = x0 + bw + .6, rz = zb + bd * .45; for (const g of [-1, 1]) { Y.box(.1, 1.9, .1, rx, .95, rz + g * 1.4, WOOD); for (let i = 0; i < 3; i++) Y.box(.9, .08, .08, rx + .35, .5 + i * .6, rz + g * 1.4, WOOD); } for (let i = 0; i < 3; i++) Y.sph(1, rx + .45, .72 + i * .6, rz, [0xe0502a, 0xe8c030, 0x3a9ad0][i], { seg: 6, sx: .3, sy: .18, sz: 1.9 });
      for (const u of cols(bd, 3, 1.5)) { win(f[3], u, 1.5, .9, 1.1, { sh: P.sh[v] }); } door(f[1], bd * .32, .85, 2.0, dc, { y: .5 }); buoy(Y, hw - .5, hd - .6); buoy(Y, hw - 1.0, hd - .45, 0, 0xe8c030); buoy(Y, hw - .6, hd - 1.2, 0, 0xf0f0e8); K.drum(Y, x0 + .2, hd - .6, 0, 0x2f6f9f); for (let i = 0; i < 3; i++) Y.box(.7, .3, .5, x0 + .3, .15 + i * .3, hd - 1.5, [0x3a8ab0, 0xe8e4d8, 0x3a8ab0][i]);
      Y.box(.06, 1.4, 2.2, hw - .4, .9, zb + 1.6, 0x6a8a7a, { rx: 0 }); for (const g of [-1, 1]) Y.box(.08, 1.7, .08, hw - .4, .85, zb + 1.6 + g * 1.1, WOOD);
    } else if (v === 1) {
      const bw = w - 2.0, bd = d - 2.4, B = G.sub(0, 0, 0), H = 3.4, fy = .35;
      B.box(bw + .6, fy, bd + .6, 0, fy / 2, 0, 0xcfc8b8); for (const g of [-1, 1]) for (const z of cols(bd, 5, .2)) { B.cyl(.14, H, g * (bw / 2 - .1), fy + H / 2, z, P.trim, { seg: 8 }); B.box(.4, .12, .4, g * (bw / 2 - .1), fy + H - .06, z, P.trim); } for (const u of cols(bw, 3, .1)) for (const g of [-1, 1]) B.cyl(.14, H, u, fy + H / 2, g * (bd / 2 - .1), P.trim, { seg: 8 });
      B.box(bw + .2, .25, bd + .2, 0, fy + H + .12, 0, P.trim); hip(B.sub(0, fy + H + .25, 0), bw + .2, bd + .2, 1.7, Rf, { over: .5, t: .06 }); const cu = B.sub(0, fy + H + 1.55, 0); cu.box(1.6, .6, bd * .4, 0, .3, 0, P.trim); for (const g of [-1, 1]) for (const z of cols(bd * .4, 4, .4)) cu.box(.06, .36, .5, g * .8, .34, z, 0x16130f); hip(cu.sub(0, .6, 0), 1.6, bd * .4, .5, Rf, { over: .3, n: 2 });
      for (const g of [-1, 1]) { rail(B, g * (bw / 2 - .1), -bd / 2 + .1, g * (bw / 2 - .1), bd / 2 - .1, fy, .9, W, { k: 'wall', t: .2, cope: P.trim }); } rail(B, -bw / 2 + .1, -bd / 2 + .1, bw / 2 - .1, -bd / 2 + .1, fy, .9, W, { k: 'wall', t: .2, cope: P.trim });
      const D = B.sub(0, fy, 0); for (const g of [-1, 1]) for (const z of cols(bd, 3, 2.2)) { D.box(1.7, .8, 1.1, g * (bw / 2 - 1.4), .4, z, 0xb8bcc0, { metal: .5, rough: .4 }); D.box(1.6, .1, 1.0, g * (bw / 2 - 1.4), .84, z, 0xe8f0f4, { rough: .3 }); for (let i = 0; i < 4; i++) D.sph(.3, g * (bw / 2 - 1.4) - .5 + (i % 2) * 1.0 + R.range(-.1, .1), .9, z - .25 + (i >> 1) * .5, [0x8a9aa8, 0xc86a5a, 0x9aa8b0, 0xd89a6a][i], { seg: 5, sx: 1.2, sy: .25, sz: .45, ry: R() * 3 }); }
      for (let i = 0; i < 3; i++) K.crate(D, -.3 + i * .1, bd / 2 - 1.0 - i * .1, .6, i * .5, i * .3, 0x3a8ab0); K.crate(D, .6, bd / 2 - 1.1, .6, 0, .2, 0x3a8ab0); D.box(.5, .9, .5, 0, .45, -bd / 2 + .8, 0xe8e4d8); D.cyl(.25, .04, 0, 1.1, -bd / 2 + .8, 0xc8c8c8, { seg: 8, metal: .7 }); K.sign(B.sub(0, 0, bd / 2 + .12), 0, fy + H - .25, 2.6, .5, TE, { n: 0, m: 4 }); K.lights(B, [-bw / 2 + .1, fy + H - .2, bd / 2 + .1], [bw / 2 - .1, fy + H - .2, bd / 2 + .1], .4, 10);
      K.palmpot(Y, -hw + .45, hd - .5); K.palmpot(Y, hw - .45, hd - .5); buoy(Y, hw - .5, -hd + .6); K.boat(Y, -hw + .6, -1.5, 0, 3.4, TE, .0); for (let i = 0; i < 3; i++) Y.box(.7, .3, .5, hw - .55, .15 + i * .3, 1.0, [0x3a8ab0, 0xe8e4d8, 0x3a8ab0][i]);
    } else if (v === 2) {
      const bw = w - 1.6, bd = d - 2.4, zb = -hd + .5, H = 4.2, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: .6, plC: sh(W, .88), q: 1 }), rh = bw * .28, BL = P.sh[1];
      gable(B.sub(0, H, 0, HP), bd, bw, rh, Rf, { wall: W, over: .4, verge: .3, t: .06 }); const M = B.sub(0, H + rh * .72, 0); M.box(1.5, .55, bd - 2.4, 0, .25, 0, W); for (const g of [-1, 1]) for (const z of cols(bd - 2.4, 6, .6)) M.box(.06, .3, .7, g * .76, .3, z, 0x16130f); gable(M.sub(0, .5, 0, HP), bd - 2.4, 1.5, .42, Rf, { over: .25, verge: .2, n: 2, wall: W });
      for (const g of [-1, 1]) { const u = g * bw * .25; f[0].box(2.1, 2.5, .1, u, 1.55, 0, BL); K.arch(f[0], u, 2.8, 2.1, .1, 0, BL); K.arch(f[0], u, 2.8, 2.4, .06, 0, P.trim); f[0].box(.06, 3.4, .12, u, 2.0, .03, sh(BL, .7)); for (let i = 0; i < 3; i++) for (const e of [-1, 1]) f[0].box(.9, .06, .12, u + e * .52, .8 + i * .9, .02, sh(BL, .7)); }
      f[0].cyl(.45, .08, 0, H + rh * .4, 0, GL, { rx: HP, seg: 10 }); f[0].cyl(.56, .05, 0, H + rh * .4, 0, P.trim, { rx: HP, seg: 10 }); K.sign(f[0], 0, H - .35, bw * .5, .45, BL, { n: .05, m: 5 });
      for (const j of [1, 3]) for (const u of cols(bd, 5, 1.4)) win(f[j], u, 2.2, .9, 1.1, { arch: 1, sh: BL, lod: 1, mul: 0 }); door(f[1], -bd * .38, .9, 2.0, BL, { y: .3, arch: 1 });
      for (let i = 0; i < 5; i++) K.drum(Y, -hw + .55 + (i % 3) * .62, hd - .55 - (i > 2 ? .62 : 0), 0, 0x7a5a38, .28, .85); K.drum(Y, -hw + .85, hd - .85, .85, 0x7a5a38); for (const g of [-1, 1]) Y.box(.08, 1.8, .08, hw - .5, .9, hd - 1.3 + g * .9, WOOD); Y.box(.04, 1.3, 1.8, hw - .5, 1.1, hd - 1.3, 0x5a7a6a, { rz: .12 }); buoy(Y, hw - 1.0, hd - .45); buoy(Y, hw - 1.5, hd - .5, 0, 0xe8c030); K.palmpot(Y, 0, hd - .55); stack(Y, hw - 1.1, hd - 2.4 + .0, 1, .2);
    } else {
      const pw = w - 2.4, pd = d - 2.6, B = G.sub(0, 0, 0), fy = .45, H = 2.8;
      B.box(pw + .8, fy, pd + .8, 0, fy / 2, 0, 0x9a7a52); for (let i = -6; i < 7; i++) B.box(pw + .82, .02, .04, 0, fy + .005, i * (pd + .8) / 13, 0x6a4e2c); for (const g of [-1, 1]) for (const z of cols(pd, 5, .1)) B.cyl(.11, H, g * (pw / 2), fy + H / 2, z, BAM, { seg: 6 }); for (const g of [-1, 1]) B.cyl(.11, H, 0, fy + H / 2, g * pd / 2, BAM, { seg: 6 });
      for (const g of [-1, 1]) B.box(.14, .14, pd + .3, g * pw / 2, fy + H, 0, 0x7a5a34); for (const z of cols(pd, 5, .1)) { B.box(pw + .3, .12, .12, 0, fy + H + .1, z, 0x7a5a34); for (const g of [-1, 1]) bar(B, [g * pw / 2, fy + H + .1, z], [0, fy + H + pw * .42, z], .05, 0x7a5a34); }
      K.gable(B.sub(0, fy + H + .15, 0, HP), pd + .2, pw + .2, pw * .44, TH, { over: .7, verge: .5, t: .1, th: .2, n: 5, barge: 0, ridge: sh(TH, .8) });
      const D = B.sub(0, fy, 0); for (const z of cols(pd, 3, 2.0)) for (const g of [-1, 1]) { D.box(1.0, .06, 2.0, g * pw * .24, .74, z, 0xb08a58); for (const e of [-1, 1]) { D.box(.08, .72, .08, g * pw * .24, .36, z + e * .8, 0x7a5a34); D.box(.3, .05, 1.8, g * pw * .24 + e * .7, .44, z, 0xb08a58); D.box(.06, .42, 1.6, g * pw * .24 + e * .7, .21, z, 0x7a5a34); } }
      D.box(pw * .6, 1.05, .5, 0, .52, -pd / 2 + .6, 0x7a5a34); D.box(pw * .6 + .2, .06, .7, 0, 1.08, -pd / 2 + .6, 0xb08a58); for (let i = 0; i < 6; i++) D.box(.07, .22, .07, -pw * .25 + i * pw * .1, 1.22, -pd / 2 + .6, [0x3a7a4a, 0x8a5a2a, 0xd8d8d0, 0x2a5a8a][i % 4]); K.lights(B, [-pw / 2, fy + H - .1, pd / 2], [pw / 2, fy + H - .1, pd / 2], .4, 10); B.box(1.8, fy / 2, .4, 0, fy / 4, pd / 2 + .6, 0x9a7a52);
      for (const g of [-1, 1]) { K.palmpot(Y, g * (hw - .5), hd - .5); Y.cyl(.035, 1.7, g * 1.4, .85, hd - .45, BAM, { seg: 5 }); Y.box(.07, .12, .07, g * 1.4, 1.8, hd - .45, [0xffb050, 0, 0, 0, 1, .4]); } K.boat(Y, hw - .55, -1.0, 0, 3.4, 0xe06a3a, .05); K.lounger(Y, -hw + .5, -hd + 1.5, 0);
    }
  }
  K.plot(w, d);
}

/* towers: water towers (town), minarets (adobe), lighthouses (resort) */
function tower(K, w, d) {
  const { G, Y, P, v, snow, style, W, win, door, rail, bar, R } = K, hw = Math.min(w, d) / 2, ST = 0x7a8086, MR = { metal: .5, rough: .5 };
  if (style === 'town') {
    if (v === 0 || v === 3) {
      const wood = v === 3, hL = wood ? 5.2 : 6.4, r = wood ? 1.35 : 1.55, a0 = hw - .45, a1 = r * .62, LC = wood ? 0x6a4a30 : ST, lr = wood ? .09 : .065, lev = wood ? 2 : 3;
      for (const e of [-1, 1]) for (const g of [-1, 1]) { bar(G, [e * a0, 0, g * a0], [e * a1, hL, g * a1], lr, LC, { seg: 5, ...(wood ? {} : MR) }); G.box(.4, .3, .4, e * a0, .15, g * a0, 0x8a8478); }
      for (let i = 0; i < lev; i++) { const y0 = hL * i / lev + .15, y1 = hL * (i + 1) / lev, k0 = a0 + (a1 - a0) * y0 / hL, k1 = a0 + (a1 - a0) * y1 / hL; for (let j = 0; j < 4; j++) { const q = G.sub(0, 0, 0, j * HP); bar(q, [-k1, y1, k1], [k1, y1, k1], lr * .7, LC); bar(q, [-k0, y0, k0], [k1, y1, k1], lr * .45, LC); bar(q, [k0, y0, k0], [-k1, y1, k1], lr * .45, LC); } }
      const T = G.sub(0, hL, 0);
      if (wood) { T.box(a1 * 2 + .9, .14, a1 * 2 + .9, 0, .07, 0, 0x6a4a30); for (let i = -2; i < 3; i++) T.box(a1 * 2 + 1.0, .12, .14, 0, .2, i * (a1 * .5), 0x5a3e28); T.cyl(r, 2.5, 0, 1.52, 0, 0x8a6238, { seg: 16, rt: .93 }); for (const y of [.5, 1.3, 2.1, 2.6]) T.cyl(r * (1 - (y - .27) / 2.5 * .07) + .015, .06, 0, y, 0, 0x3a3d40, { seg: 16, metal: .6 }); T.cyl(r + .22, 1.0, 0, 3.27, 0, snow ? SNOW : 0x5a4030, { seg: 16, rt: .04 }); T.cyl(.05, .4, 0, 3.9, 0, IRON, { seg: 4 });
        T.tube([[r * .5, .4, r * .8], [r * .5, .5, r + .4], [r * .5, -.6, r + .62]], .09, 0x4a4e52, { n: 6, seg: 5, metal: .6 }); bar(T, [r * .5, 2.2, r - .1], [r * .5, .55, r + .4], .015, 0x2a2a2a); K.ladder(G.sub(0, 0, 0, -HP), 0, a1 + .28, .2, hL + 2.7, { col: 0x5a3e28, top: .1 }); }
      else { const C = snow ? 0xc8d0d6 : [0x9aa7ae, 0, 0, .5, 0, .5][0], TC = v === 0 ? 0xb8c4c8 : C; T.lathe([[0, -.75], [.25, -.75], [r * .6, -.45], [r * .92, -.1], [r, .25], [r, 2.6], [r + .06, 2.62], [r + .06, 2.7], [r * .6, 3.25], [.12, 3.6], [.12, 3.75], [0, 3.75]], 0, 0, 0, TC, { axis: 'y', seg: 16, crease: .8, ...MR }); if (snow) T.cyl(r + .04, .7, 0, 3.0, 0, SNOW, { seg: 16, rt: .12 });
        for (const y of [.3, 1.4, 2.5]) T.cyl(r + .015, .05, 0, y, 0, sh(TC, .8), { seg: 16, ...MR }); T.cyl(r + .012, .55, 0, 1.75, 0, 0x2f4a6a, { seg: 16 }); for (let i = 0; i < 5; i++) T.box(.24, .3, .04, Math.sin(.6 + (i - 2) * .2) * (r + .02), 1.75, Math.cos(.6 + (i - 2) * .2) * (r + .02), 0xe8e8e8, { ry: .6 + (i - 2) * .2 });
        T.cyl(r + .42, .06, 0, .22, 0, ST, { seg: 16, ...MR }); K.ring(T, .25, r + .4, .85, ST, 12); G.cyl(.22, hL - .7, 0, (hL - .7) / 2, 0, ST, { seg: 8, ...MR }); G.cyl(.34, .4, 0, .2, 0, 0x8a8478, { seg: 8 }); K.ladder(G.sub(0, 0, 0, -HP), 0, (a0 + a1) / 2 + .12, .2, hL + .3, { cage: 1, top: .9 }); bar(G, [0, hL * .5, 0], [.6, .3, -.8], .05, ST); T.cyl(.03, .9, 0, 4.1, 0, IRON, { seg: 4 }); }
    } else if (v === 1) {
      const C = snow ? 0xe0e6ea : 0xdfe6e8, r = hw - .25; G.lathe([[0, 0], [1.0, 0], [.95, .3], [.6, .9], [.48, 2.5], [.46, 5.8], [.6, 6.6], [1.0, 7.2], [r * .85, 7.75], [r, 8.5], [r * .96, 9.2], [r * .7, 9.85], [r * .3, 10.15], [0, 10.2]], 0, 0, 0, C, { axis: 'y', seg: 18, crease: 1.1, metal: .25, rough: .45 });
      G.cyl(r + .01, .5, 0, 8.5, 0, 0x2f6f9f, { seg: 18 }); for (let i = 0; i < 6; i++) G.box(.26, .32, .04, Math.sin(.6 + (i - 2.5) * .19) * (r + .02), 8.5, Math.cos(.6 + (i - 2.5) * .19) * (r + .02), 0xf0f0f0, { ry: .6 + (i - 2.5) * .19 }); if (snow) G.sph(r * .72, 0, 9.72, 0, SNOW, { half: 1, seg: 14, sy: .35 });
      const q = G.sub(0, 0, 0, .6); q.box(.6, 1.5, .1, 0, .95, .62, 0x5a6268); q.box(.7, .08, .14, 0, 1.74, .62, ST); G.cyl(.3, .12, 0, 10.2, 0, ST, { seg: 8 }); K.ring(G, 10.15, .55, .6, ST, 6); G.cyl(.04, 1.6, 0, 11, 0, ST, { seg: 4 }); for (let i = 0; i < 3; i++) G.box(.12, .7, .08, Math.sin(i * 2.1) * .14, 11.2, Math.cos(i * 2.1) * .14, 0xe8e8e8, { ry: i * 2.1 }); G.box(.1, .1, .1, 0, 11.85, 0, [0xff4030, 0, 0, 0, 1, .4]);
      K.ladder(G.sub(0, 0, 0, PI), 0, .5, 1.0, 5.8, { cage: 1, top: 0 }); Y.box(.9, 1.1, .6, -hw + .6, .55, hw - .5, 0x8a9096, MR); Y.tube([[-hw + .6, 1.0, hw - .7], [-hw + .9, 1.3, .6], [-.4, .5, .5]], .05, ST, { n: 6, seg: 5 }); K.bollard(Y, hw - .4, hw - .4); K.bollard(Y, -hw + .4, -hw + .4);
    } else {
      const r = hw - .2, C = 0xaaa69c; G.lathe([[0, 0], [1.25, 0], [1.2, .5], [.95, 1.6], [.8, 4.2], [.82, 5.6], [1.1, 6.6], [r * .95, 7.3], [r, 7.5], [r, 9.3], [r - .12, 9.35], [r - .12, 9.2], [0, 9.2]], 0, 0, 0, C, { axis: 'y', seg: 16, crease: .7 });
      for (let i = 0; i < 16; i++) { const a = i * TAU / 16; G.box(.14, 1.8, .06, Math.sin(a) * (r + .01), 8.4, Math.cos(a) * (r + .01), sh(C, .88), { ry: a }); } for (let i = 0; i < 8; i++) { const a = i * TAU / 8 + .2; bar(G, [Math.sin(a) * .84, 5.4, Math.cos(a) * .84], [Math.sin(a) * (r - .1), 7.4, Math.cos(a) * (r - .1)], .09, sh(C, .9), { seg: 4 }); }
      G.cyl(r - .14, .06, 0, 9.22, 0, snow ? SNOW : 0x6a6e72, { seg: 16 }); K.ring(G, 9.35, r - .08, .7, ST, 12); G.cyl(.4, .5, 0, 9.5, 0, 0x8a8e92, { seg: 8 }); G.cyl(.04, 1.8, .5, 10.2, .3, ST, { seg: 4 }); for (let i = 0; i < 3; i++) G.box(.12, .6, .08, .5 + Math.sin(i * 2.1) * .14, 10.6, .3 + Math.cos(i * 2.1) * .14, 0xe8e8e8, { ry: i * 2.1 });
      const q = G.sub(0, 0, 0, .6); door(q.sub(0, 0, 1.18), 0, .7, 1.8, 0x4a6a8a, { y: .2, pan: 0, tr: ST, step: 1 }); for (const y of [2.6, 4.2]) q.box(.3, .5, .1, 0, y, .9 - (y - 1.6) * .05, GL); K.ladder(G.sub(0, 0, 0, -1.2), 0, .9, 1.8, 5.5, { cage: 1, top: 0 }); K.bollard(Y, hw - .35, hw - .35); Y.box(.7, .9, .5, -hw + .5, .45, -hw + .5, 0x8a9096, MR);
    }
  } else if (style === 'adobe') {
    const W2 = sh(W, 1.06), TQ = 0x3f9a94, fin = (y, s = 1) => { G.cyl(.03 * s, .9 * s, 0, y + .45 * s, 0, 0xc8a040, { seg: 4, metal: .8, rough: .3 }); for (let i = 0; i < 2; i++) G.sph(.1 * s - i * .03, 0, y + .2 * s + i * .25 * s, 0, 0xc8a040, { seg: 6, metal: .8, rough: .3 }); G.torus(.12 * s, .025 * s, 0, y + .85 * s, 0, 0xc8a040, { seg: 8, metal: .8, rough: .3 }); };
    const spk = (y, r) => { for (const a of [.6, 2.4, 4.2]) { G.cyl(.16, .34, Math.sin(a) * (r + .15), y, Math.cos(a) * (r + .15), 0x9aa0a4, { seg: 6, rt: .3, rx: -HP, ry: a }); } };
    const gallery = (y, r, col = W2) => { G.lathe([[0, y - .7], [r * .62, y - .7], [r * .7, y - .45], [r * .92, y - .2], [r, y], [r, y + .12], [0, y + .12]], 0, 0, 0, col, { axis: 'y', seg: 12, crease: .5 }); for (let i = 0; i < 12; i++) { const a = i * TAU / 12; G.box(.3, .55, .08, Math.sin(a) * (r - .04), y + .4, Math.cos(a) * (r - .04), col, { ry: a }); } G.torus(r - .04, .05, 0, y + .7, 0, sh(col, 1.05), { seg: 12, rx: HP }); if (snow) G.cyl(r - .1, .05, 0, y + .15, 0, SNOW, { seg: 12 }); };
    const base = (s, h, c = W) => { const q = K.mud(G, s, s, h, c, { ph: .25, bt: .05, r: .12 }); door(q[0].sub(0, 0, .03), 0, .7, 1.7, P.door[v], { y: .25, arch: 1, tr: P.trim, step: 1 }); for (const j of [1, 3]) win(q[j], 0, h * .5, .35, .6, { arch: 1, tr: P.trim, sill: 0, mul: 0 }); return q; };
    if (v === 0) {
      base(2.3, 2.8); G.cyl(1.0, .8, 0, 3.3, 0, W2, { seg: 8, rt: .8 }); K.bands(G, [[.8, 3.6], [.66, 8.6]], [W], { seg: 12 }); for (const y of [5, 6.5]) G.cyl(.8 - (y - 3.6) * .028 + .03, .14, 0, y, 0, W2, { seg: 12 }); gallery(8.9, 1.15); spk(9.5, .6);
      G.cyl(.5, 1.7, 0, 9.85, 0, W, { seg: 10 }); for (let i = 0; i < 5; i++) { const a = i * TAU / 5; G.box(.3, .9, .06, Math.sin(a) * .49, 9.95, Math.cos(a) * .49, 0x1a1612, { ry: a }); } G.cyl(.62, .12, 0, 10.75, 0, W2, { seg: 10 }); K.dome(G, 0, 0, 10.8, .52, TQ, { drum: .01, k: 1.5, seg: 10, mat: { metal: .3, rough: .4 } }); fin(11.9);
    } else if (v === 1) {
      const s = 2.0, h = 8.2, q = K.mud(G, s, s, h, W, { ph: .0, bt: .1, r: .06 }); door(q[0], 0, .7, 1.7, P.door[v], { y: .25, arch: 1, tr: P.trim, step: 1 });
      for (let j = 0; j < 4; j++) { const f = q[j].sub(0, 0, -.04); for (const y of [3.0, 5.6]) { f.box(1.1, 1.5, .1, 0, y + .4, 0, sh(W, .86)); K.arch(f, 0, y + 1.15, 1.1, .1, 0, sh(W, .86)); f.box(.3, .8, .1, 0, y + .4, .02, 0x1a1612); K.arch(f, 0, y + .8, .3, .1, .02, 0x1a1612); } f.box(s - .22, .35, .06, 0, h - .5, .0, 0x3f7a5a); for (let i = -2; i < 3; i++) f.box(.16, .16, .08, i * .32, h - .5, .0, 0xe8e0c8, { rz: HP / 2 }); }
      const T = G.sub(0, h, 0); T.box(s - .1, .2, s - .1, 0, .1, 0, W2); for (let j = 0; j < 4; j++) { const f = T.sub(0, 0, 0, j * HP); for (let i = -2; i < 3; i++) { f.box(.24, .4, .2, i * .4, .4, s / 2 - .16, W2); f.box(.12, .16, .2, i * .4, .68, s / 2 - .16, W2); } } if (snow) T.box(s - .5, .06, s - .5, 0, .23, 0, SNOW);
      T.box(1.0, 2.2, 1.0, 0, 1.3, 0, W); for (let j = 0; j < 4; j++) { const f = T.sub(0, 0, 0, j * HP); f.box(.4, 1.0, .06, 0, 1.3, .5, 0x1a1612); K.arch(f, 0, 1.8, .4, .06, .5, 0x1a1612); for (let i = -1; i < 2; i++) f.box(.2, .25, .16, i * .36, 2.5, .42, W2); } K.dome(T, 0, 0, 2.4, .42, P.trim, { drum: .1, seg: 10 }); fin(h + 3.1, .9); spk(h + .9, .5);
    } else if (v === 2) {
      base(2.2, 2.4, W2); const BK = 0xb8875a; K.bands(G, [[.95, 2.6], [.88, 4.4], [.88, 4.8], [.8, 7.0], [.8, 7.4], [.7, 9.4]], [BK, TQ, BK, 0x2f6a9a, BK], { seg: 8, crease: .3 }); G.lathe([[0, 9.4], [.7, 9.4], [.78, 9.7], [1.0, 10.0], [1.0, 10.15], [0, 10.15]], 0, 0, 0, sh(BK, 1.05), { axis: 'y', seg: 8, crease: .4 });
      for (let i = 0; i < 8; i++) { const a = i * TAU / 8 + TAU / 16; G.box(.34, .5, .07, Math.sin(a) * .94, 10.4, Math.cos(a) * .94, BK, { ry: a }); for (const y of [3.4, 6, 8.4]) G.box(.16, .5, .06, Math.sin(a) * (.92 - (y - 2.6) * .034), y, Math.cos(a) * (.92 - (y - 2.6) * .034), i % 2 ? 0x1a1612 : sh(BK, .85), { ry: a }); }
      G.cyl(.5, 1.3, 0, 10.8, 0, BK, { seg: 8 }); for (let i = 0; i < 4; i++) G.box(.3, .8, .06, Math.sin(i * HP) * .47, 10.85, Math.cos(i * HP) * .47, 0x1a1612, { ry: i * HP }); K.dome(G, 0, 0, 11.45, .55, TQ, { drum: .12, drumC: BK, k: 1.3, seg: 10, mat: { metal: .3, rough: .35 } }); fin(12.4); spk(10.5, .9);
    } else {
      base(2.2, 2.2, P.trim); const C = P.trim; G.cyl(1.0, 1.0, 0, 2.9, 0, C, { seg: 10, rt: .62 }); K.bands(G, [[.6, 3.3], [.52, 11.2]], [C], { seg: 12 }); gallery(6.6, .98, C); gallery(9.4, .92, C); spk(7.2, .6);
      for (const y of [4.5, 8.1, 10.4]) for (let i = 0; i < 2; i++) G.box(.16, .5, .06, Math.sin(i * PI + .6) * (.6 - (y - 3.3) * .01), y, Math.cos(i * PI + .6) * (.6 - (y - 3.3) * .01), 0x1a1612, { ry: i * PI + .6 });
      G.cyl(.62, .14, 0, 11.25, 0, C, { seg: 12 }); G.cyl(.6, 2.3, 0, 12.45, 0, snow ? SNOW : 0x4a545a, { seg: 12, rt: .03, metal: .5, rough: .4 }); fin(13.5, .8);
    }
    rail(Y, -hw + .2, hw - .2, -.8, hw - .2, 0, .8, W2, { k: 'wall', t: .22, cope: sh(W, 1.12) }); rail(Y, -hw + .2, hw - .2, -hw + .2, .3, 0, .8, W2, { k: 'wall', t: .22, cope: sh(W, 1.12) }); K.jar(Y, hw - .4, hw - .4, .9);
  } else {
    const RD = 0xc8452e, WH = 0xf2efe6, CAP = [RD, RD, 0x2f8f8a, 0x2a2c2e][v];
    const lantern = (y, r, col) => { G.cyl(r + .5, .12, 0, y + .06, 0, 0x3a3d40, { seg: 12 }); K.ring(G, y + .12, r + .45, .8, 0x3a3d40, 10); G.cyl(r, .35, 0, y + .3, 0, col, { seg: 10 }); G.cyl(r - .04, 1.15, 0, y + 1.05, 0, GL, { seg: 10 }); for (let i = 0; i < 10; i++) { const a = i * TAU / 10 + TAU / 20, k = a + TAU / 20; G.box(.05, 1.15, .05, Math.sin(a) * r, y + 1.05, Math.cos(a) * r, 0x2a2c2e, { ry: a }); G.box(r * .6, .04, .05, Math.sin(k) * r * .95, y + 1.05, Math.cos(k) * r * .95, 0x2a2c2e, { ry: k }); for (let j = 0; j < 5; j++) G.box(r * (.16 + .1 * Math.sin((j + .5) / 5 * PI)), .1, .02, Math.sin(k) * r * .955, y + .74 + j * .155, Math.cos(k) * r * .955, LAMP, { ry: k }); }
      G.cyl(r + .08, .1, 0, y + 1.66, 0, 0x2a2c2e, { seg: 10 }); G.lathe([[0, 0], [r + .12, 0], [r + .1, .08], [r * .75, .4], [r * .3, .62], [.12, .7], [.12, .82], [0, .82]], 0, y + 1.7, 0, snow ? SNOW : col, { axis: 'y', seg: 10, crease: .9, metal: .3, rough: .4 }); G.sph(.13, 0, y + 2.62, 0, 0x2a2c2e, { seg: 6 }); G.cyl(.02, .7, 0, y + 3.0, 0, 0x2a2c2e, { seg: 4 }); };
    const ports = (ys, rf, a0 = .6) => { ys.forEach((y, i) => { const a = a0 + i * 1.3, r = rf(y); G.box(.3, .55, .1, Math.sin(a) * r, y, Math.cos(a) * r, 0x1a2a36, { ry: a }); G.box(.4, .08, .14, Math.sin(a) * r, y - .32, Math.cos(a) * r, 0xd8d4c8, { ry: a }); }); };
    const hut = (x, z, hw2, hd2) => { const B = G.sub(x, 0, z), f = K.block(B, hw2, hd2, 2.5, WH, { pl: .35 }); K.gable(B.sub(0, 2.5, 0), hw2, hd2, hd2 * .42, snow ? SNOW : RD, { wall: WH, over: .2, verge: .15, n: 3 }); door(f[0], -hw2 * .2, .7, 1.8, 0x2f6f9f, { y: .35, step: 1 }); win(f[0], hw2 * .25, 1.1, .5, .8, { sh: 0x2f6f9f }); win(f[2], 0, 1.1, .5, .8, {}); K.chim(B, hw2 * .25, 0, 2.5 + hd2 * .2, hd2 * .3 + .5, { s: .35, col: WH }); };
    if (v < 2) {
      const r0 = hw - .55, r1 = r0 * .62, h = 8.4, rf = y => r0 + (r1 - r0) * (y - .5) / (h - .5) + .0; G.cyl(r0 + .25, .5, 0, .25, 0, 0xb8b4a8, { seg: 26 });
      if (v === 0) K.bands(G, [[r0, .5], [rf(3), 3], [rf(4.6), 4.6], [r1, h]], [WH, RD, WH], { seg: 26 }); else K.bands(G, [.5, 2.1, 3.7, 5.3, 6.9, h].map(y => [rf(y), y]), [RD, WH], { seg: 26 });
      G.lathe([[0, h - .1], [r1, h - .1], [r1 + .12, h + .15], [r1 + .5, h + .4], [r1 + .5, h + .5], [0, h + .5]], 0, 0, 0, 0xd8d4c8, { axis: 'y', seg: 26, crease: .5 }); lantern(h + .5, r1 - .12, CAP); ports([2.4, 4.3, 6.2], rf);
      const q = G.sub(0, 0, 0, .6); q.box(.9, 2.0, .5, 0, 1.0, r0 - .05, WH); door(q.sub(0, 0, r0 + .2), 0, .65, 1.7, 0x2f6f9f, { y: .25, step: 1, tr: 0xd8d4c8 }); q.ext([[-.35, 0], [.35, 0], [0, .35]], .9, 0, 2.0, r0 - .05, snow ? SNOW : RD, { bevel: 0 });
      Y.box(.6, .7, .4, -hw + .5, .35, hw - .4, 0x8a9096, MR); K.drum(Y, hw - .4, -hw + .4, 0, RD); rail(Y, -hw + .15, hw - .15, -.6, hw - .15, 0, .7, WH, { sp: .25 });
    } else if (v === 2) {
      const cx = -hw + 1.15, cz = -hw + 1.15, T = G.sub(cx, 0, cz), r0 = 1.0, r1 = .72, h = 7.6, rf = y => r0 + (r1 - r0) * y / h; T.cyl(r0 + .2, .5, 0, .25, 0, 0xb8b4a8, { seg: 8 });
      T.lathe([[0, .5], [r0, .5], [r1, h], [r1 + .1, h + .1], [r1 + .45, h + .35], [r1 + .45, h + .46], [0, h + .46]], 0, 0, 0, WH, { axis: 'y', seg: 8, crease: .3 }); for (const y of [2.6, 5.0]) T.cyl(rf(y) + .03, .14, 0, y, 0, 0xd8d4c8, { seg: 8 });
      const lan = (y, r, col) => { T.cyl(r + .5, .12, 0, y + .06, 0, 0x3a3d40, { seg: 8 }); K.ring(T, y + .12, r + .45, .8, 0x3a3d40, 8); T.cyl(r, .35, 0, y + .3, 0, col, { seg: 8 }); T.cyl(r - .04, 1.15, 0, y + 1.05, 0, [0xfff2c0, 0, 0, 0, .55, .2], { seg: 8 }); for (let i = 0; i < 8; i++) { const a = i * TAU / 8 + TAU / 16; T.box(.05, 1.15, .05, Math.sin(a) * r * .95, y + 1.05, Math.cos(a) * r * .95, 0x2a2c2e, { ry: a }); } T.cyl(r + .16, .9, 0, y + 2.08, 0, snow ? SNOW : col, { seg: 8, rt: .08, metal: .3, rough: .4 }); T.sph(.12, 0, y + 2.6, 0, 0x2a2c2e, { seg: 6 }); T.cyl(.02, .7, 0, y + 3.0, 0, 0x2a2c2e, { seg: 4 }); };
      lan(h + .46, r1 - .12, CAP); for (const [y, a] of [[2.0, .8], [3.9, 2.2], [5.8, .8]]) T.box(.3, .55, .1, Math.sin(a) * rf(y) * .93, y, Math.cos(a) * rf(y) * .93, 0x1a2a36, { ry: a });
      hut(hw - 1.25, hw - 1.2, 2.0, 1.9); G.box(.8, 1.9, 1.2, cx + .9, .95, cz + .9, WH, { ry: PI / 4 }); K.pot(Y, -hw + .4, hw - .4, 0, 1, 0xd0508a); rail(Y, -hw + .15, hw - .15, hw - 2.4, hw - .15, 0, .7, WH, { sp: .25 }); K.board(Y, hw - .3, -hw + .9, 0xe8d040, HP);
    } else {
      const s0 = hw * 2 - 1.5, s1 = s0 * .55, h = 7.4, q = a => SEC.rr(a, a, .08, 0, 0, 1); G.box(s0 + .4, .5, s0 + .4, 0, .25, 0, 0xb8b4a8);
      G.loft([{ at: .5, pts: q(s0) }, { at: h * .62, pts: q(s0 + (s1 - s0) * .6) }], 0, 0, 0, WH, { axis: 'y', crease: .5 }); G.loft([{ at: h * .62, pts: q(s0 + (s1 - s0) * .6) }, { at: h, pts: q(s1) }], 0, 0, 0, 0x2a2c2e, { axis: 'y', crease: .5 }); G.box(s1 + .9, .14, s1 + .9, 0, h + .07, 0, 0xd8d4c8);
      lantern(h + .14, s1 * .42, CAP); const f = G.sub(0, 0, s0 / 2 - .04); door(f, 0, .7, 1.8, RD, { y: .5, step: 2, tr: 0xd8d4c8 }); for (let j = 0; j < 4; j++) { const g = G.sub(0, 0, 0, j * HP); for (const y of [2.6, 4.0]) g.box(.3, .5, .1, 0, y, s0 / 2 - (y - .5) / (h * .62 - .5) * (s0 - s1) * .3 - .02, 0x1a2a36); }
      K.pv(Y, hw - .6, hw - .6, 0, 1.0, .5); Y.box(.5, .6, .4, hw - .6, .3, hw - 1.3, 0x8a9096, MR); K.bollard(Y, -hw + .3, hw - .3, 0, WH); K.bollard(Y, -hw + .3, -hw + .3, 0, WH); bar(Y, [-hw + .3, .6, hw - .3], [-hw + .3, .6, -hw + .3], .02, 0x3a3d40);
    }
  }
  K.plot(w, d);
}

/* silos and small storage: grain bins (town), granaries / dovecote / cistern (adobe), stilt barn / tank / lifeguard / palapa (resort) */
function silo(K, w, d) {
  const { G, Y, P, v, snow, style, W, win, door, rail, bar, R } = K, hw = Math.min(w, d) / 2, ST = 0x7a8086, MR = { metal: .55, rough: .45 }, GAL = 0xb4bcc2;
  const bin = (F, r, h, col = GAL, o = {}) => { const pr = [[0, 0], [r, 0]], m = o.rings ?? Math.round(h / .55); for (let i = 1; i <= m; i++) { const y = h * i / m; pr.push([r, y - .06], [r + .025, y - .03], [r, y]); } pr.push([r + .06, h + .02], [r * .55, h + r * .42], [.2, h + r * .62], [.2, h + r * .62 + .12], [0, h + r * .62 + .12]); F.lathe(pr, 0, 0, 0, col, { axis: 'y', seg: o.seg ?? 14, crease: .7, ...MR }); if (snow) F.cyl(r + .03, r * .6, 0, h + r * .32, 0, SNOW, { seg: o.seg ?? 14, rt: .18 }); F.box(.5, .8, .08, 0, .7, r, sh(col, .8), MR); return h + r * .62 + .12; };
  if (style === 'town') {
    if (v === 0) {
      const r = hw * .46, h = 4.8; for (const g of [-1, 1]) { const B = G.sub(g * (hw - r - .12), 0, -.25); B.cyl(r + .12, .3, 0, .15, 0, 0x8a8478, { seg: 14 }); bin(B.sub(0, .3, 0), r, h); }
      const yt = h + .3 + r * .5; G.box(hw * 2 - 1.2, .06, .5, 0, yt + .25, -.25, ST, MR); rail(G, -hw + .7, 0, hw - .7, 0, yt + .28, .7, ST, { sp: .3, t: .035 }); rail(G, -hw + .7, -.5, hw - .7, -.5, yt + .28, .7, ST, { sp: .3, t: .035 }); K.ladder(G, 0, r * .45, .2, yt + .2, { cage: 1, top: .8 });
      bar(G, [0, .5, hw - .4], [hw - r - .12, yt + .6, -.1], .1, 0xa23826, { seg: 6 }); G.box(.6, .5, .6, 0, .25 + GY, hw - .4, 0xa23826); G.cyl(.14, .3, hw - r - .12, yt + .5, -.2, 0xa23826, { seg: 6 }); bar(G, [0, 1.3, hw - .3], [0, yt + .2, r * .45 - .02], .03, ST);
    } else if (v === 1) {
      const r = hw - .75, B = G.sub(.3, 0, .3); B.cyl(r + .12, .3, 0, .15, 0, 0x8a8478, { seg: 16 }); const top = bin(B.sub(0, .3, 0), r, 3.6, GAL, { seg: 16 }) + .3, lx = -hw + .45, lz = -hw + .5, lh = 8;
      G.box(.45, lh, .55, lx, lh / 2, lz, 0x9aa4aa, MR); G.box(.7, .8, .9, lx, lh + .3, lz + .1, 0x8a949a, MR); for (let y = 1; y < lh; y += 1.4) G.box(.5, .05, .6, lx, y, lz, ST); bar(G, [lx + .1, lh + .1, lz + .4], [.3, top + .1, .3], .1, 0x8a949a, { seg: 6, ...MR }); G.box(.9, .9, .9, lx + .1, .45 + GY, lz + .9, 0xa23826);
      K.ladder(B.sub(0, 0, 0, 2.2), 0, r + .06, .4, 4.3, { cage: 0, top: .3 }); K.ladder(G.sub(lx, 0, lz, HP), 0, .25, .3, lh, { cage: 1, top: .4 }); for (const a of [.4, 2.6]) bar(B, [Math.sin(a) * r, .6, Math.cos(a) * r], [Math.sin(a) * (r + .5), .1, Math.cos(a) * (r + .5)], .07, ST); K.drum(Y, hw - .4, -hw + .4); Y.cyl(.4, .8, hw - .5, 1.5, hw - .5, 0xb4bcc2, { seg: 8, ...MR }); Y.cyl(.08, .6, hw - .5, .8, hw - .5, 0xb4bcc2, { seg: 8, rt: 5, ...MR }); for (let i = 0; i < 3; i++) bar(Y, [hw - .5 + Math.cos(i * 2.1) * .35, 1.1, hw - .5 + Math.sin(i * 2.1) * .35], [hw - .5 + Math.cos(i * 2.1) * .4, 0, hw - .5 + Math.sin(i * 2.1) * .4], .03, ST);
    } else if (v === 2) {
      const r = 1.1, h = 7.6, B = G.sub(-.2, 0, -.35), BL = 0x23406a; B.cyl(r + .15, .4, 0, .2, 0, 0x8a8478, { seg: 16 }); const pr = [[0, .4], [r, .4]]; for (let i = 1; i <= 8; i++) pr.push([r, .4 + h * i / 8 - .05], [r + .02, .4 + h * i / 8 - .025], [r, .4 + h * i / 8]); B.lathe(pr.concat([[0, .4 + h]]), 0, 0, 0, BL, { axis: 'y', seg: 16, crease: .7, metal: .6, rough: .25 });
      B.sph(r, 0, .4 + h, 0, snow ? SNOW : 0xd8dce0, { half: 1, seg: 16, sy: .55, metal: .5, rough: .3 }); B.cyl(.12, .3, 0, h + 1.1, 0, ST, { seg: 6 }); B.box(.5, .3, .04, Math.sin(.9) * (r + .01), h * .8, Math.cos(.9) * (r + .01), 0xe8e8e8, { ry: .9 });
      const q = B.sub(0, 0, 0, .1); q.box(.55, h, .5, 0, .4 + h / 2, r + .2, sh(BL, 1.25), { metal: .5, rough: .4 }); q.box(.7, .8, .9, 0, .7, r + .5, 0x8a949a, MR); K.ladder(B.sub(0, 0, 0, -1.3), 0, r + .08, .5, h + .3, { cage: 1, top: .5 });
      const F2 = G.sub(hw - .75, 0, hw - .8); for (let i = 0; i < 4; i++) bar(F2, [Math.cos(i * HP + .78) * .55, 0, Math.sin(i * HP + .78) * .55], [Math.cos(i * HP + .78) * .5, 2.3, Math.sin(i * HP + .78) * .5], .04, ST); F2.lathe([[0, 1.0], [.1, 1.0], [.62, 1.9], [.62, 3.4], [.66, 3.42], [.3, 3.75], [0, 3.8]], 0, 0, 0, GAL, { axis: 'y', seg: 10, crease: .6, ...MR }); if (snow) F2.cyl(.64, .36, 0, 3.6, 0, SNOW, { seg: 10, rt: .2 }); bar(G, [.1, h * .45, -.35 + r], [hw - .75, 3.75, hw - .8], .07, ST);
    } else {
      const r = 1.2, h = 7.0, B = G.sub(-.5, 0, -.4), C = 0xaaa69c; B.cyl(r + .12, .4, 0, .2, 0, 0x8a8478, { seg: 14 }); B.cyl(r, h, 0, .4 + h / 2, 0, C, { seg: 14 }); for (let y = .9; y < h + .3; y += .62) B.cyl(r + .012, .035, 0, y, 0, 0x5a5048, { seg: 14, metal: .6 }); for (let i = 0; i < 14; i++) { const a = i * TAU / 14; B.box(.03, h, .02, Math.sin(a) * (r * .975), .4 + h / 2, Math.cos(a) * (r * .975), sh(C, .8), { ry: a }); }
      B.sph(r + .05, 0, .4 + h, 0, snow ? SNOW : 0xc8ccd0, { half: 1, seg: 14, sy: .8, metal: .7, rough: .3 }); B.cyl(.1, .4, 0, h + 1.4, 0, ST, { seg: 6 }); const q = B.sub(0, 0, 0, .9); q.box(.6, h, .45, 0, .4 + h / 2, r + .12, sh(C, .9)); for (let y = 1.2; y < h; y += 1.0) q.box(.36, .45, .06, 0, y, r + .35, 0x2a2420); q.ext([[0, 0], [.5, 0], [0, .4]], .6, 0, h + .4, r - .1, snow ? SNOW : 0x6a6e72, { bevel: 0 });
      const sw = 2.0, sd = 1.7, Sh = G.sub(hw - sw / 2 - .2, 0, hw - sd / 2 - .3), f = K.block(Sh, sw, sd, 2.3, 0x983a2c, { pl: .3 }); K.gable(Sh.sub(0, 2.3, 0), sw, sd, sd * .4, snow ? SNOW : 0x5a5f66, { wall: 0x983a2c, over: .2, verge: .15, rib: .4, mat: MR }); f[0].box(1.0, 1.7, .08, 0, 1.15, 0, 0x8a3226); bar(f[0], [-.48, .35, .06], [.48, 1.95, .06], .03, P.trim); bar(f[0], [.48, .35, .06], [-.48, 1.95, .06], .03, P.trim); for (const g of [-1, 1]) f[0].box(.06, 1.7, .1, g * .52, 1.15, .02, P.trim); f[0].box(1.1, .06, .1, 0, 2.02, .02, P.trim); win(f[1], 0, 1.1, .5, .6, { lod: 0 });
      K.ladder(B.sub(0, 0, 0, -1.6), 0, r + .06, .5, h + .2, { top: .3 }); K.drum(Y, -hw + .35, hw - .4, 0, 0x3a6a4a);
    }
  } else if (style === 'adobe') {
    const W2 = sh(W, 1.06), WD = 0x5a4028, beehive = (F, r, h) => { F.cyl(r + .15, .35, 0, .17, 0, 0x9a8a70, { seg: 10 }); F.lathe([[0, .35], [r, .35], [r * 1.04, .35 + h * .25], [r * .95, .35 + h * .55], [r * .65, .35 + h * .82], [r * .28, .35 + h * .97], [0, .35 + h]], 0, 0, 0, W, { axis: 'y', seg: 12, crease: 1.2 }); F.cyl(r * .5, .35, 0, .35 + h + .02, 0, snow ? SNOW : 0xb89a5a, { seg: 8, rt: .1 }); F.box(.45, .55, .12, 0, .8, r - .02, WD); F.box(.55, .08, .16, 0, 1.1, r, W2); for (let i = 1; i < 4; i++) F.box(.3, .08, .2, Math.sin(2 + i * .0) * (r * (1.02 - i * .1)), .35 + h * (.2 + i * .17), Math.cos(2) * (r * (1.02 - i * .1)), W2, { ry: 2 }); };
    if (v === 0) {
      beehive(G.sub(-hw + 1.05, 0, -.3, .5), .9, 3.3); beehive(G.sub(hw - .95, 0, .35, 0), .8, 2.7); K.ladder(G.sub(-hw + 1.05, 0, -.3, 2.4), 0, 1.0, .1, 2.6, { col: WD, top: .2 }); K.jar(Y, 0, hw - .4, 1.2); K.jar(Y, -.5, hw - .5, .9); K.sack(Y, -hw + .4, hw - .4); K.sack(Y, hw - .4, -hw + .5, 0, 0xc8a020); rail(Y, -hw + .2, -hw + .2, hw - .2, -hw + .2, 0, .7, W2, { k: 'wall', t: .22, cope: sh(W, 1.12) });
    } else if (v === 1) {
      const r0 = hw - .45, r1 = r0 * .8, h = 6.6, rf = y => r0 + (r1 - r0) * y / h; G.lathe([[0, 0], [r0 + .1, 0], [r0, .5], [r1, h], [r1 + .15, h + .15], [r1 + .15, h + .5], [r1 - .15, h + .5], [r1 - .15, h + .15], [0, h + .15]], 0, 0, 0, W, { axis: 'y', seg: 14, crease: .9 });
      for (const y of [2.2, 3.7, 5.2]) { G.cyl(rf(y) + .1, .1, 0, y - .32, 0, W2, { seg: 14 }); for (let i = 0; i < 12; i++) { const a = i * TAU / 12 + y; G.box(.18, .22, .1, Math.sin(a) * rf(y), y, Math.cos(a) * rf(y), 0x1a1612, { ry: a }); } } for (let i = 0; i < 8; i++) { const a = i * TAU / 8; G.box(.3, .3, .3, Math.sin(a) * r1, h + .65, Math.cos(a) * r1, W2, { ry: a }); }
      K.dome(G, 0, 0, h + .15, r1 * .45, P.trim, { drum: .5, seg: 10 }); const q = G.sub(0, 0, 0, .6); door(q.sub(0, 0, r0 - .08), 0, .6, 1.4, WD, { y: .2, arch: 1, tr: P.trim, step: 1 }); K.jar(Y, hw - .3, hw - .3, .9); K.sack(Y, -hw + .35, hw - .35); if (snow) G.cyl(r1 - .2, .05, 0, h + .2, 0, SNOW, { seg: 14 });
    } else if (v === 2) {
      const s = hw * 2 - 1.3, h = 3.0, B = G.sub(-.15, 0, -.15), f = K.mud(B, s, s, h, W, { horn: 1, ph: .3 }); K.dome(B, 0, 0, h + .06, s * .36, P.trim, { drum: .3, seg: 12 }); door(f[0], 0, .7, 1.5, WD, { y: .9, tr: W2, step: 0 }); f[0].box(1.1, .9, .45, 0, .45, .22, W2); f[0].box(.7, .45, .28, 0, .22, .56, W2);
      for (const j of [1, 3]) for (let i = -1; i < 2; i++) f[j].box(.1, .4, .1, i * .35, h - .5, 0, 0x1a1612); K.ladder(f[1], s * .25, .1, .1, h + .3, { col: WD, top: .3 }); for (let i = 0; i < 3; i++) K.sack(Y, hw - .4, hw - .4 - i * .5, 0, null); K.sack(Y, hw - .45, hw - .65, .5); K.jar(Y, -hw + .4, hw - .35); for (let i = 0; i < 5; i++) f[0].cyl(.06, .4, (i - 2) * .5, h - .2, .1, WD, { rx: HP, seg: 5 });
    } else {
      const r = hw - .55, B = G.sub(0, 0, -.15); B.cyl(r + .1, .8, 0, .4, 0, W, { seg: 14 }); B.lathe([[0, .8], [r, .8], [r * .93, .8 + r * .3], [r * .7, .8 + r * .56], [r * .35, .8 + r * .72], [.05, .8 + r * .78], [.05, .8 + r * .95], [0, .8 + r * .95]], 0, 0, 0, snow ? SNOW : W2, { axis: 'y', seg: 14, crease: 1.2 });
      for (const g of [-1, 1]) { const q = B.sub(g * (r - .1), 0, -r * .45); q.loft([{ at: 0, pts: SEC.rr(.8, .8, .08, 0, 0, 1) }, { at: 4.6, pts: SEC.rr(.66, .66, .08, 0, 0, 1) }], 0, 0, 0, W2, { axis: 'y', crease: 1 }); q.box(.8, .12, .8, 0, 4.66, 0, snow ? SNOW : W); q.box(.76, .1, .76, 0, 3.4, 0, W); for (let i = 0; i < 4; i++) for (const e of [-1, 1]) q.box(.16, .9, .06, Math.sin(i * HP) * .33 + Math.cos(i * HP) * e * .15, 4.0, Math.cos(i * HP) * .33 - Math.sin(i * HP) * e * .15, 0x1a1612, { ry: i * HP }); }
      const f = B.sub(0, 0, r - .1); f.box(1.4, 1.5, .7, 0, .75, .1, W); K.arch(f, 0, 1.5, 1.4, .7, .1, W); f.box(.8, 1.1, .1, 0, .65, .45, 0x1a1612); K.arch(f, 0, 1.2, .8, .1, .45, 0x1a1612); K.arch(f, 0, 1.2, 1.0, .06, .45, P.trim); f.box(1.0, .16, .26, 0, .08 + GY, .6, 0x9a8a70); K.jar(Y, hw - .35, hw - .4); K.jar(Y, -hw + .35, hw - .4, .8);
    }
  } else {
    const TH = snow ? SNOW : THA, BAM = 0x9a7a44, thatch = (F, r, h, y, n = 4) => { const pr = [[0, y - .05], [r * .9, y - .05]]; for (let i = 0; i < n; i++) { const a = i / n, c = (i + 1) / n; pr.push([r * (1 - a), y + h * a + .14], [r * (1 - c) + .02, y + h * c + .04]); } pr.push([0, y + h + .1]); F.lathe(pr, 0, 0, 0, TH, { axis: 'y', seg: 12, crease: .5 }); F.cyl(.12, .3, 0, y + h + .15, 0, sh(TH, .8), { seg: 6, rt: .4 }); };
    if (v === 0) {
      const s = hw * 2 - 1.6; for (const e of [-1, 1]) for (const g of [-1, 1]) { G.cyl(.09, 1.6, e * s * .42, .8, g * s * .42, 0x7a5a3a, { seg: 6 }); G.cyl(.3, .08, e * s * .42, 1.56, g * s * .42, 0x6a4a2a, { seg: 8 }); } G.box(s + .3, .14, s + .3, 0, 1.67, 0, 0x8a6a40); const f = K.block(G.sub(0, 1.74, 0), s, s, 1.6, 0xc8a868, {}); for (const q of f) { for (let i = 0; i <= 4; i++) q.box(.07, 1.6, .05, (i / 4 - .5) * (s - .07), .8, .01, BAM); q.box(s, .07, .05, 0, .8, .01, BAM); } f[0].box(.6, .9, .08, 0, .6, .02, 0x6a4a30);
      thatch(G, s * .5 + .75, 2.2, 3.3); const q = G.sub(0, 0, s / 2 + .1); for (const g of [-1, 1]) bar(q, [g * .25, 0, .65], [g * .25, 1.8, .05], .04, BAM); for (let i = 1; i < 6; i++) bar(q, [-.25, i * .3, .65 - i * .1], [.25, i * .3, .65 - i * .1], .03, BAM); K.sack(Y, hw - .4, hw - .4); K.sack(Y, hw - .45, -hw + .45, 0, 0xe8e0c8); K.palmpot(Y, -hw + .8, hw - .8);
    } else if (v === 1) {
      const a0 = hw - .6, hL = 3.6, r = 1.15; for (const e of [-1, 1]) for (const g of [-1, 1]) G.box(.16, hL, .16, e * a0 * .7, hL / 2, g * a0 * .7, 0x7a5a3a); for (let j = 0; j < 4; j++) { const q = G.sub(0, 0, 0, j * HP), k = a0 * .7; bar(q, [-k, .3, k], [k, hL - .3, k], .04, 0x7a5a3a); bar(q, [k, .3, k], [-k, hL - .3, k], .04, 0x7a5a3a); q.box(k * 2 + .2, .12, .12, 0, hL * .5, k, 0x7a5a3a); }
      G.box(a0 * 1.4 + .7, .14, a0 * 1.4 + .7, 0, hL + .07, 0, 0x8a6a40); G.cyl(r, 1.9, 0, hL + 1.1, 0, 0x9a7244, { seg: 14, rt: .94 }); for (const y of [.4, 1.0, 1.6]) G.cyl(r * (1 - y * .03) + .012, .05, 0, hL + .14 + y, 0, 0x3a3d40, { seg: 14, metal: .6 }); thatch(G, r + .35, .9, hL + 2.05, 3);
      K.ladder(G.sub(0, 0, 0, -HP), 0, a0 * .7 + .1, .1, hL + 1.9, { col: 0x5a3e28, top: .1 }); G.tube([[r * .7, hL + .1, .3], [r * .9, hL - .6, .6], [.9, 2.2, .9]], .04, 0x8a8e92, { n: 6, seg: 4 }); G.cyl(.14, .06, .9, 2.15, .9, 0xb8bcc0, { seg: 6 }); Y.box(.9, .06, .9, .9, .05, .9, 0x9a7a52); K.palmpot(Y, -hw + .8, hw - .8); K.board(Y, hw - .3, -hw + .8, 0x3a9ad0, HP);
    } else if (v === 2) {
      const s = hw * 2 - 1.7, hL = 2.1, B = G.sub(-.1, 0, .15), WH = 0xf2efe6, RD = 0xd03a2a; for (const e of [-1, 1]) for (const g of [-1, 1]) bar(B, [e * (s / 2 + .25), 0, g * (s / 2 + .25)], [e * s * .42, hL, g * s * .42], .08, 0x8a7a66, { seg: 5 }); for (let j = 0; j < 4; j++) { const q = B.sub(0, 0, 0, j * HP); bar(q, [-s / 2 - .15, .5, s / 2 + .15], [s * .42, hL - .1, s * .43], .04, 0x8a7a66); }
      B.box(s + 1.0, .12, s + 1.0, 0, hL + .06, 0, 0xa08a6a); const f = K.block(B.sub(0, hL + .12, 0), s, s, 1.9, WH, {}); K.clap(f, 1.9, sh(WH, .86), .3, .3); for (const j of [0, 1, 3]) { f[j].box(s - .5, .8, .08, 0, 1.15, 0, GL); f[j].box(s - .4, .9, .05, 0, 1.15, 0, RD); f[j].box(s - .3, .05, .5, 0, 1.68, .28, RD, { rx: .5 }); } door(f[2], 0, .65, 1.6, RD, { step: 0 });
      K.lean(f[2], 0, hL + 2.02 - hL - .12 + .0, s + .7, s + .7, .35, snow ? SNOW : RD, { n0: -s - .35, n: 1 }); const fr = faces(B.sub(0, hL + .12, 0), s + .9, s + .9); for (const j of [0, 1, 3]) rail(fr[j], -fr[j].L / 2, 0, fr[j].L / 2, 0, 0, .8, WH, { k: 'x', post: 1.2 });
      K.ladder(B.sub(0, 0, 0, PI), 0, s / 2 + .56, .1, hL + .2, { col: 0xa08a6a, top: .8 });
      bar(B, [s / 2, hL + 2, s / 2], [s / 2, hL + 4.3, s / 2], .03, 0xe8e8e8); B.box(.7, .22, .02, s / 2 + .37, hL + 4.15, s / 2, RD); B.box(.7, .22, .02, s / 2 + .37, hL + 3.93, s / 2, 0xe8c030); B.torus(.26, .07, 0, hL + .9, s / 2 + .5, 0xe8502a, { seg: 10 }); K.board(Y, hw - .3, hw - .6, RD, HP); Y.sph(1, -hw + .45, .2, -hw + 1.2, 0xe8c030, { seg: 6, sx: .25, sy: .16, sz: .95 });
    } else {
      const r = hw - .95, h = 2.2, B = G.sub(0, 0, -.1); B.cyl(r + .25, .3, 0, .15, 0, 0xcfc8b8, { seg: 12 }); B.cyl(r, h, 0, .3 + h / 2, 0, 0xc8a868, { seg: 12 }); for (let i = 0; i < 12; i++) { const a = i * TAU / 12 + TAU / 24; B.cyl(.05, h, Math.sin(a) * (r + .0), .3 + h / 2, Math.cos(a) * (r + .0), BAM, { seg: 5 }); } for (const y of [.9, 1.9]) B.cyl(r + .02, .06, 0, y, 0, BAM, { seg: 12 });
      thatch(B, r + .85, 2.3, h + .15, 5); const q = B.sub(0, 0, 0, .0); door(q.sub(0, 0, r - .03), 0, .7, 1.7, 0x6a4a30, { y: .3, tr: BAM, step: 1, pan: 0 }); for (const a of [1.6, -1.6, 3.14]) B.box(.5, .5, .1, Math.sin(a) * r * .97, 1.5, Math.cos(a) * r * .97, 0x2a2018, { ry: a });
      K.palmpot(Y, hw - .75, hw - .75); K.crate(Y, -hw + .5, hw - .5, .5, 0, .3); K.board(Y, hw - .3, -hw + .9, 0xe06a3a, HP); Y.cyl(.035, 1.7, -hw + .35, .85, -hw + .5, BAM, { seg: 5 }); Y.box(.07, .12, .07, -hw + .35, 1.8, -hw + .5, [0xffb050, 0, 0, 0, 1, .4]);
    }
  }
  K.plot(w, d);
}

/* fuel stations: kiosk + canopy + pump islands */
function station(K, w, d) {
  const { G, Y, P, v, snow, style, W, Rf, win, door, gable, hip, lean, block, mud, flat, rail, bar, R } = K, hw = w / 2, hd = d / 2, BR = [0xc8452e, 0x2f6f9f, 0xe8b21e, 0x3f8f4f][v], WH = 0xf0f0ec;
  const pump = (F, u, n, a = 0, col = BR, old = 0) => { const Q = F.sub(u, .16, n, a); if (old) { Q.cyl(.24, 1.3, 0, .65, 0, col, { seg: 8 }); Q.cyl(.26, .1, 0, 1.33, 0, 0xd8d4c8, { seg: 8 }); Q.sph(.2, 0, 1.6, 0, [0xfff2d0, 0, 0, 0, .3, .3], { seg: 7 }); Q.cyl(.2, .02, 0, 1.0, .23, 0xe8e4d8, { rx: HP, seg: 8 }); }
    else { Q.box(.55, 1.35, .4, 0, .68, 0, WH); Q.box(.57, .3, .42, 0, 1.3, 0, col); Q.box(.4, .28, .02, 0, .95, .21, 0x1a1c1e); Q.box(.4, .28, .02, 0, .95, -.21, 0x1a1c1e); Q.box(.3, .08, .02, 0, .95, .22, [0x9ad0a0, 0, 0, 0, .5, .3]); if (snow) Q.box(.5, .05, .36, 0, 1.47, 0, SNOW); }
    for (const g of [-1, 1]) { Q.tube([[g * .29, 1.0, 0], [g * .5, .45, .05], [g * .34, .62, .0], [g * .3, .85, 0]], .022, 0x1a1a1a, { n: 8, seg: 4 }); Q.box(.06, .2, .1, g * .31, .8, 0, 0x2a2a2a); } };
  const island = (x, z, n, a = 0, col = BR, old = 0) => { const Q = Y.sub(x, 0, z, a), L = n * 1.3 + 1.0; Q.box(.95, .16, L, 0, .08, 0, 0xa8a8a0); for (const g of [-1, 1]) { Q.cyl(.475, .16, 0, .08, g * L / 2, 0xa8a8a0, { seg: 8 }); K.bollard(Q, 0, g * (L / 2 + .1), 0); } for (let i = 0; i < n; i++) pump(Q, 0, (i - (n - 1) / 2) * 1.3, 0, col, old); Q.box(.3, .6, .3, 0, .46, 0 + (n > 1 ? 0 : .7), 0x3a3d40); return L; };
  const canopy = (x, z, cw, cd, h, col, o = {}) => { const Q = G.sub(x, 0, z), cs = o.cols ?? [[0, -cd / 2 + 1.1], [0, cd / 2 - 1.1]]; for (const [cx, cz] of cs) { Q.box(.3, h, .3, cx, h / 2, cz, o.colC ?? WH); Q.box(.42, .9, .42, cx, .6, cz, col); } Q.box(cw, .5, cd, 0, h + .25, 0, WH); Q.box(cw + .06, .22, cd + .06, 0, h + .28, 0, col); Q.box(cw - .3, .06, cd - .3, 0, h + .53, 0, snow ? SNOW : 0xc8ccd0);
    for (const [cx, cz] of cs) for (const g of [-1, 1]) Q.box(.7, .05, .3, cx + g * cw * .22, h - .03, cz, [0xfff6d8, 0, 0, 0, .7, .3]); Q.box(.06, .36, cd * .4, cw / 2 + .04, h + .26, 0, 0xffffff); Q.box(.07, .24, .5, cw / 2 + .05, h + .26, 0, col); return Q; };
  const price = (x, z, a = 0, col = BR, h = 5) => { const Q = Y.sub(x, 0, z, a); for (const g of [-1, 1]) Q.box(.12, h, .12, g * .55, h / 2, 0, 0x8a8e92); Q.box(1.5, 1.0, .22, 0, h - .3, 0, col); Q.cyl(.36, .24, 0, h - .3, 0, WH, { rx: HP, seg: 10 }); Q.box(1.5, 1.7, .2, 0, h - 1.75, 0, 0x1c1e20); for (let i = 0; i < 3; i++) for (const g of [-1, 1]) { Q.box(.7, .3, .02, .3, h - 1.25 - i * .5, g * .11, [[0xe8e8e8, 0xe8c030, 0x8ad08a][i], 0, 0, 0, .4, .4]); Q.box(.3, .22, .02, -.45, h - 1.25 - i * .5, g * .11, 0xe8e8e8); } if (snow) Q.box(1.4, .06, .2, 0, h + .23, 0, SNOW); };
  const air = (F, u, n, a = 0) => { const Q = F.sub(u, 0, n, a); Q.box(.4, 1.2, .3, 0, .6, 0, 0xd8d8d4); Q.box(.28, .2, .02, 0, .95, .16, 0x1a1c1e); Q.tube([[.2, .8, 0], [.45, .3, .1], [.3, .1, .3]], .02, 0x1a1a1a, { n: 6, seg: 4 }); };
  const ice = (F, u, n, a = 0) => { const Q = F.sub(u, 0, n, a); Q.box(1.3, 1.5, .7, 0, .75, 0, 0xe8ecf0); Q.box(1.1, .9, .03, 0, .8, .36, 0x9ac0d8, { rough: .2 }); Q.box(1.1, .3, .03, 0, 1.3, .36, 0x2f6f9f); };
  const cage = (F, u, n, a = 0) => { const Q = F.sub(u, 0, n, a); Q.box(1.1, 1.5, .6, 0, .75, 0, 0x6a6e72, { metal: .5 }); for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) K.gas(Q, -.33 + i * .33, .31, .12 + j * .7, j ? 0xd8d8d8 : 0x3a6a9a); Q.box(1.14, .05, .64, 0, .78, 0, 0x4a4e52); };
  if (style === 'town') {
    if (v === 0 || v === 3) {
      const kw = w * (v ? .5 : .4), kd = d - (v ? 1.8 : 2.2), x0 = -hw + .45, zb = -hd + .45, H = v ? 3.8 : 3.2, B = G.sub(x0 + kw / 2, 0, zb + kd / 2), f = block(B, kw, kd, H, W, { pl: .35 }), T = B.sub(0, H, 0), cx = (x0 + kw + hw) / 2 + .1, cw = hw - .35 - (x0 + kw) - .5;
      flat(T, kw, kd, { ph: .4 }); B.box(kw + .16, .5, kd + .16, 0, H - .15, 0, BR); B.box(kw + .2, .1, kd + .2, 0, H - .45, 0, WH); K.hvac(T, -kw * .15, -kd * .2, .15, .8); K.vent(T, kw * .2, kd * .2, .15); K.aerial(T, kw * .3, -kd * .3, .15, 1.6);
      if (v === 0) { K.shopfront(f[1], 0, .35, kd - 1.6, 2.2, 0x3a3d40, { lit: 1 }); K.shopfront(f[0], 0, .35, kw - 1.2, 2.2, 0x3a3d40, { lit: 1, dw: 0 }); K.sign(f[1], 0, H - .15, kd * .5, .36, BR, { n: .1, txt: 0xffffff, fr: BR }); ice(f[0].sub(0, GY, 0), kw * .0, .42); cage(f[1].sub(0, GY, 0), kd / 2 - .7, .38); }
      else { for (const g of [-1, 1]) K.rollup(f[0], -kw * .08 + g * kw * .2, .2, kw * .34, 2.9, 0xd8d8d4, g > 0 ? .0 : .6); door(f[0], kw / 2 - .65, .8, 2.0, BR, { y: .35, pan: 0 }); K.shopfront(f[1], kd * .1, .35, kd * .5, 2.2, 0x3a3d40, { lit: 1 }); K.sign(f[0], -kw * .08, H - .15, kw * .6, .36, BR, { n: .1, txt: 0xffffff, fr: BR }); K.tyres(Y, x0 + kw * .1, zb + kd + .45, 0, 4); K.tyres(Y, x0 + kw * .1 + .6, zb + kd + .4, 0, 3); K.drum(Y, x0 + kw - .3, zb + kd + .4, 0, 0x2a2c2e); cage(f[1].sub(0, GY, 0), -kd / 2 + .7, .38); }
      for (const u of [-kd * .25, kd * .2]) win(f[3], u, 1.5, .8, .8, { lod: 0 }); door(f[2], kw * .2, .8, 2.0, 0x5a5e62, { y: .35, pan: 0, step: 1 });
      const cd = v ? d - 3.2 : d - 1.6, cz = v ? hd - .5 - cd / 2 : 0; canopy(cx, cz, cw, cd, 4.3, BR); island(cx, cz, v ? 2 : 3, 0); price(hw - .9, -hd + .35 + (v ? .1 : 0), v ? 0 : 0, BR, v ? 5.5 : 5); air(Y, x0 + kw + .35, -hd + .5, 0); K.bin(Y, x0 + kw + .35, hd - .5, 0);
    } else if (v === 1) {
      const kw = w - 1.4, kd = d * .36, zb = -hd + .4, H = 3.2, B = G.sub(0, 0, zb + kd / 2), f = block(B, kw, kd, H, W, { pl: .35 }), T = B.sub(0, H, 0);
      flat(T, kw, kd, { ph: .4 }); B.box(kw + .16, .5, kd + .16, 0, H - .15, 0, BR); B.box(kw + .2, .1, kd + .2, 0, H - .45, 0, WH); K.shopfront(f[0], 0, .35, kw - 1.4, 2.2, 0x3a3d40, { lit: 1 }); K.sign(f[0], 0, H - .15, kw * .4, .36, BR, { n: .1, txt: 0xffffff, fr: BR });
      K.hvac(T, kw * .25, 0, .15); K.vent(T, -kw * .2, 0, .15); K.dish(T, -kw * .35, 0, .15, .4); for (const j of [1, 3]) win(f[j], 0, 1.5, .8, .8, { lod: 0 }); door(f[2], -kw * .3, .8, 2.0, 0x5a5e62, { y: .35, pan: 0, step: 1 });
      const cd = d - kd - 1.2, cz = zb + kd + .35 + cd / 2, cw = w - 1.2; canopy(0, cz, cw, cd, 4.4, BR, { cols: [[-cw * .27, 0], [cw * .27, 0]] }); for (const g of [-1, 1]) island(g * cw * .27, cz, 2, 0); ice(f[0].sub(0, GY, 0), kw / 2 - .9, .42); cage(f[0].sub(0, GY, 0), -kw / 2 + .8, .38); price(0, hd - .3, 0, BR, 5.2); K.bin(Y, 0, cz, 0);
    } else {
      const kw = w * .42, kd = d - 2.6, x0 = -hw + .5, zb = -hd + .5, H = 2.9, B = G.sub(x0 + kw / 2, 0, zb + kd / 2), f = block(B, kw, kd, H, W, { pl: .4, q: 1 }), rh = kd * .34, ext = hw - .5 - (x0 + kw) - .2;
      gable(G.sub(x0 + (kw + ext) / 2, H, zb + kd / 2), kw + ext, kd, rh, Rf, { wall: W, gut: [1, -1] }); for (const g of [-1, 1]) { G.box(.2, H, .2, hw - .95, H / 2, zb + kd / 2 + g * (kd / 2 - .1), P.trim); G.box(.36, .8, .36, hw - .95, .4, zb + kd / 2 + g * (kd / 2 - .1), 0x9a5a48); } G.box(ext + .2, .2, kd, x0 + kw + ext / 2, H - .1, zb + kd / 2, P.trim); G.ext([[-kd / 2, 0], [kd / 2, 0], [0, rh]], .12, hw - .78, H, zb + kd / 2, W, { bevel: 0 });
      door(f[1], kd * .2, .85, 2.0, P.door[v], { y: .4, light: 1 }); win(f[1], -kd * .2, 1.2, 1.2, 1.2, { tran: .7 }); win(f[0], kw * .2, 1.2, 1.2, 1.2, { tran: .7, sh: P.sh[v] }); K.rollup(f[0], -kw * .2, .2, kw * .36, 2.3, 0xe4e0d4, 0); win(f[3], 0, 1.3, .8, 1.0, {}); win(f[2], 0, 1.3, .8, 1.0, {}); K.chim(B, -kw * .25, 0, H + rh - .4, 1.0, {});
      const ix = x0 + kw + ext / 2 + .1; island(ix, zb + kd / 2, 2, 0, BR, 1); const Q = Y.sub(hw - .95, 0, hd - .5); Q.cyl(.07, 4.4, 0, 2.2, 0, 0x8a8e92, { seg: 6 }); Q.cyl(.75, .16, 0, 4.9, 0, BR, { rx: HP, seg: 14 }); Q.cyl(.62, .18, 0, 4.9, 0, WH, { rx: HP, seg: 14 }); Q.box(.7, .2, .2, 0, 4.9, 0, BR);
      K.tyres(Y, x0 + .2, zb + kd + .5, 0, 3); K.drum(Y, x0 + .9, zb + kd + .45, 0, 0x2a2c2e); K.drum(Y, x0 + 1.5, zb + kd + .5, 0, BR); K.bench(Y, x0 + kw * .72, zb + kd + .45, 0); air(Y, x0 + kw + .4, hd - .5, 0); Y.box(.5, .9, .4, x0 + kw - .4, .45, zb + kd + .35, 0xc8452e); Y.box(.52, .25, .42, x0 + kw - .4, .78, zb + kd + .35, WH);
    }
  } else if (style === 'adobe') {
    const W2 = sh(W, 1.06), WD = 0x5a4028, PL = 0xd4c6a6, FAD = [0xb85a44, 0x5a80a0, 0xc8a850, 0x6a9a70][v], aw = (F, u, y, o = {}) => win(F, u, y, o.w ?? .6, o.h ?? .85, { tr: WD, fw: .06, sill: 0, lin: WD, mul: 0, ...o });
    const kiosk = (x0, zb, kw, kd, H) => { const B = G.sub(x0 + kw / 2, 0, zb + kd / 2), f = mud(B, kw, kd, H, v & 1 ? W : PL, { bt: .06, r: .12 }), T = B.sub(0, H + .06, 0); f[1].box(1.5, 1.1, .1, 0, 1.7, 0, 0x16130f); f[1].box(1.7, .08, .4, 0, 1.15, .14, WD); for (let i = 0; i < 5; i++) f[1].box(.03, 1.1, .03, -.6 + i * .3, 1.7, .06, IRON); door(f[0], kw * .15, .85, 1.9, P.door[v], { y: .28, tr: P.trim }); aw(f[0], -kw * .25, 1.3); aw(f[3], 0, 1.4); aw(f[2], 0, 1.4); K.sign(f[1], 0, H - .1, kd * .6, .4, FAD, { n: .1, m: 4 }); K.ac(f[0], -kw * .25, 2.6); K.tank(T, -kw * .2, -kd * .2, 0, .45, .9, 0x2a2c2e); K.dish(T, kw * .2, kd * .2, 0, .5); return { B, f, T }; };
    const junk = (x, z) => { for (let i = 0; i < 4; i++) K.drum(Y, x + (i % 2) * .6, z + (i >> 1) * .6, 0, i & 1 ? 0x8c3626 : 0x3a5a7a); K.drum(Y, x + .3, z + .3, .85, 0x3a5a7a); for (let i = 0; i < 3; i++) { Y.box(.34, .46, .16, x + 1.3 + i * .22, .23, z + .1, [0x4a5a3a, 0xb04a3a, 0x3a5a7a][i]); Y.box(.1, .08, .12, x + 1.3 + i * .22, .5, z + .1, 0x2a2a2a); } };
    if (v === 0 || v === 2) {
      const kw = w * .38, kd = d - 2.4, x0 = -hw + .45, zb = -hd + .45; kiosk(x0, zb, kw, kd, 3.0); const cx = (x0 + kw + hw) / 2 + .15, cw = hw - .4 - (x0 + kw) - .6, cd = d - 1.8, h = 4.0;
      for (const e of [-1, 1]) for (const g of [-1, 1]) { G.cyl(.08, h + (v ? 0 : e * -.25), cx + e * (cw / 2 - .15), (h + (v ? 0 : e * -.25)) / 2, g * (cd / 2 - .15), 0x8a8e92, { seg: 6 }); G.box(.3, .3, .3, cx + e * (cw / 2 - .15), .15, g * (cd / 2 - .15), 0xa8a49a); }
      if (v === 0) { G.box(cw + .5, .08, cd + .4, cx, h + .08, 0, snow ? SNOW : FAD, { rz: .1, metal: .4, rough: .6 }); for (let i = 0, m = Math.round(cd / .5); i <= m; i++) G.box(cw + .5, .05, .05, cx, h + .14, -cd / 2 - .15 + (cd + .3) * i / m, sh(FAD, .85), { rz: .1 }); for (const g of [-1, 1]) G.box(cw, .1, .1, cx, h, g * (cd / 2 - .15), 0x8a8e92, { rz: .1 }); }
      else { K.vault(G.sub(cx, h, 0), cd + .3, cw / 2 + .2, snow ? SNOW : FAD, { k: .35, rib: .9, skirt: .1, mat: { metal: .4, rough: .6 } }); }
      island(cx, 0, 2, 0, FAD); junk(x0 + kw + .2, -hd + .4); K.tyres(Y, hw - .5, hd - .5, 0, 4); K.tyres(Y, hw - 1.1, hd - .45, 0, 2); const Q = Y.sub(hw - .5, 0, -hd + .5); Q.cyl(.06, 4.2, 0, 2.1, 0, 0x8a8e92, { seg: 6 }); Q.box(1.2, 1.0, .12, -.3, 4.0, 0, FAD); Q.box(.9, .3, .14, -.3, 4.15, 0, 0xf0e8d0); Q.box(.6, .2, .14, -.3, 3.75, 0, 0xf0e8d0); Y.cyl(.24, .5, x0 + kw + .35, .8, hd - .5, 0x9ac0d8, { seg: 8, rough: .3 }); Y.box(.4, .55, .4, x0 + kw + .35, .28, hd - .5, 0xe8e8e8);
    } else if (v === 1) {
      const kw = w * .36, kd = d * .5, x0 = -hw + .45, zb = -hd + .45; kiosk(x0, zb, kw, kd, 2.8); const tx = hw - 1.8, tz = -hd + 1.5, Q = G.sub(tx, 0, tz);
      for (const e of [-1, 1]) for (const g of [-1, 1]) { Q.box(.12, 2.2, .12, e * 1.0, 1.1, g * .5, 0x6a6e72, { metal: .5 }); bar(Q, [e * 1.0, .2, -.5 * g], [e * 1.0, 2.0, .5 * g], .03, 0x6a6e72); } for (const g of [-1, 1]) { Q.box(2.2, .1, .1, 0, 2.2, g * .5, 0x6a6e72); bar(Q, [-1, .3, g * .5], [1, 2.0, g * .5], .03, 0x6a6e72); }
      Q.cyl(.75, 2.8, 0, 3.0, 0, 0xc8c4b8, { seg: 12, rz: HP, metal: .4, rough: .5 }); for (const e of [-1, 1]) { Q.sph(.75, e * 1.4, 3.0, 0, 0xc8c4b8, { seg: 12, sx: .3, metal: .4, rough: .5 }); Q.cyl(.77, .08, e * .8, 3.0, 0, 0x8a8478, { seg: 12, rz: HP }); } Q.cyl(.16, .2, 0, 3.8, 0, 0x6a6e72, { seg: 6 }); Q.box(1.0, .4, .04, 0, 3.1, .76, FAD); Q.tube([[.6, 2.3, .3], [.6, 1.2, .9], [.3, .9, 1.6]], .035, 0x1a1a1a, { n: 6, seg: 4 }); K.ladder(Q.sub(0, 0, 0, HP), 0, 1.1, .2, 3.4, { top: .2 }); if (snow) Q.box(2.6, .06, .8, 0, 3.76, 0, SNOW);
      const px = hw - 1.9, pz = hd - 2.2; for (const e of [-1, 1]) for (const g of [-1, 1]) Y.cyl(.06, 2.7, px + e * 1.4, 1.35, pz + g * 1.3, WD, { seg: 5 }); for (let i = 0; i <= 10; i++) Y.box(3.2, .05, .22, px, 2.74, pz - 1.5 + i * .3, snow ? SNOW : 0xb89a5a); for (const g of [-1, 1]) Y.box(.08, .08, 3.0, px + g * 1.4, 2.68, pz, WD); island(px, pz, 1, 0, FAD, 1);
      junk(x0 + .2, zb + kd + .5); K.jar(Y, x0 + kw + .4, zb + .5, 1.1); K.bench(Y, x0 + kw * .5, hd - .5, 0, WD); K.tyres(Y, x0 + kw + .5, hd - .6, 0, 3);
    } else {
      const kw = w * .52, kd = d - 2.2, x0 = -hw + .45, zb = -hd + .45, H = 3.3, B = G.sub(x0 + kw / 2, 0, zb + kd / 2), f = mud(B, kw, kd, H, W, { bt: .06, r: .12, horn: 1 }), T = B.sub(0, H + .06, 0);
      K.rollup(f[0], -kw * .2, .25, kw * .42, 2.4, 0x6a7a8a, .8); door(f[0], kw * .3, .8, 1.9, P.door[v], { y: .28, tr: P.trim }); K.sign(f[0], 0, H - .1, kw * .7, .4, FAD, { n: .1, m: 5 }); f[0].torus(.3, .12, kw * .3, 2.75, .1, 'k', { seg: 10 }); aw(f[1], 0, 1.4); aw(f[3], 0, 1.4); aw(f[2], 0, 1.4); K.tank(T, kw * .25, -kd * .2, 0, .45, .9, 0x2a2c2e); K.dish(T, -kw * .2, 0, 0, .4); K.tyres(T, -kw * .3, -kd * .3, 0, 3);
      for (let i = 0; i < 4; i++) K.tyres(Y, x0 + .4 + (i % 2) * .62, zb + kd + .45 + (i >> 1) * .5, 0, 5 - i); for (let i = 0; i < 3; i++) Y.torus(.26, .12, x0 + kw * .55 + i * .22, .38, zb + kd + .2, 'k', { seg: 8, rx: .3 });
      const cx = (x0 + kw + hw) / 2 + .1, cw = hw - .4 - (x0 + kw) - .5, cd = d * .5; for (const e of [-1, 1]) for (const g of [-1, 1]) Y.cyl(.05, 3.0 - g * .25, cx + e * cw / 2, (3.0 - g * .25) / 2, g * cd / 2, WD, { seg: 5 }); G.box(cw + .3, .04, cd + .5, cx, 3.2, 0, snow ? SNOW : FAD, { rx: .12 }); island(cx, 0, 1, 0, FAD); junk(hw - 2.2, -hd + .4); K.jar(Y, hw - .5, hd - .5, 1.1); Y.box(.4, .55, .4, x0 + kw + .35, .28, hd - .5, 0xe8e8e8); Y.cyl(.24, .5, x0 + kw + .35, .8, hd - .5, 0x9ac0d8, { seg: 8, rough: .3 });
    }
  } else {
    const TE = [0x2f8f8a, 0xd0704a, 0xe8607a, 0x3a6fa8][v], TH = snow ? SNOW : THA, BAM = 0x9a7a44;
    const kiosk = (x0, zb, kw, kd, H) => { const B = G.sub(x0 + kw / 2, 0, zb + kd / 2), f = block(B, kw, kd, H, W, { pl: .35, plC: P.base }), T = B.sub(0, H, 0); flat(T, kw, kd, { ph: .3, cope: P.trim, deck: 0xc8beaa }); B.box(kw + .14, .4, kd + .14, 0, H - .1, 0, TE); K.shopfront(f[1], 0, .35, kd - 1.6, 2.1, P.trim, { lit: 1 }); win(f[0], 0, 1.1, 1.4, 1.2, { sh: P.sh[v] }); win(f[3], 0, 1.3, .8, .9, {}); door(f[2], 0, .8, 2.0, P.door[v], { y: .35, step: 1 }); K.sign(T.sub(0, 0, kd / 2 - .15), 0, .75, kw * .7, .6, TE, { n: 0, m: 4, txt: 0xffffff }); K.hvac(T, 0, -kd * .2, .15, .7); return { B, f, T }; };
    const scooter = (F, u, n, a, col) => { const Q = F.sub(u, 0, n, a); for (const g of [-1, 1]) Q.torus(.17, .07, g * .5, .22, 0, 'k', { seg: 7 }); Q.box(.7, .1, .26, -.05, .3, 0, col); Q.box(.5, .3, .28, -.3, .5, 0, col); Q.box(.5, .08, .26, -.3, .7, 0, 0x2a2a2a); Q.box(.1, .6, .26, .42, .55, 0, col, { rz: -.2 }); Q.box(.05, .05, .5, .36, .95, 0, 0x2a2a2a); };
    if (v === 0 || v === 2) {
      const kw = w * .36, kd = d - 2.4, x0 = -hw + .45, zb = -hd + .45, k = kiosk(x0, zb, kw, kd, 3.1), cx = (x0 + kw + hw) / 2 + .1, cw = hw - .35 - (x0 + kw) - .5, cd = d - 1.6;
      if (v === 0) canopy(cx, 0, cw, cd, 4.2, TE); else { const Q = G.sub(cx, 0, 0); for (const g of [-1, 1]) { Q.box(.3, 4.0, .3, 0, 2.0, g * (cd / 2 - 1.1), WH); Q.box(.42, .9, .42, 0, .6, g * (cd / 2 - 1.1), TE); Q.box(cw / 2 + .1, .14, cd, g * cw / 4, 4.3, 0, WH, { rz: g * .22 }); Q.box(cw / 2 + .16, .1, cd + .06, g * cw / 4, 4.26, 0, TE, { rz: g * .22 }); if (snow) Q.box(cw / 2, .05, cd - .2, g * cw / 4, 4.4, 0, SNOW, { rz: g * .22 }); } Q.box(.3, .3, cd, 0, 4.05, 0, WH); }
      island(cx, 0, 3, 0, TE); price(hw - .9, -hd + .35, 0, TE, 4.8); ice(k.f[0].sub(0, GY, 0), kw * .0 - kw * .32, .42); K.palmpot(Y, x0 + kw + .3, hd - .85); K.palmpot(Y, hw - .85, hd - .85); K.bin(Y, x0 + kw + .35, -hd + .5, 0, TE); K.bench(Y, x0 + kw * .65, hd - .7, 0);
    } else if (v === 1) {
      const kw = w * .34, kd = d * .5, x0 = -hw + .5, zb = -hd + .5, B = G.sub(x0 + kw / 2, 0, zb + kd / 2), f = K.block(B, kw, kd, 2.5, 0xc8a868, { pl: .3 }); for (const q of f) { for (let i = 0; i <= 4; i++) q.box(.07, 2.5, .05, (i / 4 - .5) * (q.L - .07), 1.25, .01, BAM); } hip(B.sub(0, 2.5, 0), kw, kd, 1.5, TH, { over: .5, t: .1, n: 4, fa: .22, ridge: 0, crease: .5 });
      f[1].box(1.4, 1.0, .08, 0, 1.6, .02, 0x16130f); f[1].box(1.6, .07, .4, 0, 1.08, .15, 0xb08a58); door(f[0], 0, .8, 1.9, 0x6a4a30, { y: .3, tr: BAM, pan: 0 }); K.sign(f[1], 0, 2.3, 1.6, .36, TE, { n: .12 });
      const cx = (x0 + kw + hw) / 2 + .1, cw = hw - .5 - (x0 + kw) - .9, cd = d - 2.0; for (const e of [-1, 1]) for (const g of [-1, 0, 1]) G.cyl(.1, 3.6, cx + e * (cw / 2), 1.8, g * (cd / 2), BAM, { seg: 6 }); for (const g of [-1, 1]) G.box(.12, .12, cd + .3, cx + g * cw / 2, 3.6, 0, 0x7a5a34); gable(G.sub(cx, 3.66, 0, HP), cd + .2, cw + .2, cw * .4, TH, { over: .28, verge: .4, t: .1, th: .2, n: 4, barge: 0, ridge: sh(TH, .8) });
      island(cx, 0, 2, 0, TE); for (const g of [-1, 1]) { Y.cyl(.035, 1.7, x0 + kw + .4, .85, g * (hd - .5), BAM, { seg: 5 }); Y.box(.07, .12, .07, x0 + kw + .4, 1.8, g * (hd - .5), [0xffb050, 0, 0, 0, 1, .4]); } K.palmpot(Y, x0 + .5, hd - .85); K.drum(Y, x0 + kw * .6, zb + kd + .5, 0, TE); K.drum(Y, x0 + kw * .6 + .6, zb + kd + .45, 0, 0xe8e4d8); K.board(Y, x0 - .12, zb + kd + 1.0, 0xe8d040, HP); K.lounger(Y, x0 + .6, hd - 1.4, .2);
    } else {
      const kw = w * .4, kd = d - 3.0, x0 = -hw + .45, zb = -hd + .45, k = kiosk(x0, zb, kw, kd, 3.0); K.awning(k.f[0], 0, 2.7, kw - .3, 1.3, .45, TE);
      for (let i = 0; i < 4; i++) scooter(Y, x0 + .5 + i * .85, hd - .85, HP + .25, [0xe8607a, 0x2f8f8a, 0xe8c030, 0xf0f0ec][i]); K.aboard(Y, x0 + kw + .2, hd - .5, .3, TE);
      const cx = hw - 2.0, cw = 3.0, cd = d - 3.4; canopy(cx, -.4, cw, cd, 3.9, TE, { cols: [[0, 0]] }); island(cx, -.4, 2, 0, TE); price(hw - .9, hd - .5, 0, TE, 4.2); K.palmpot(Y, hw - .85, -hd + .85); K.palmpot(Y, x0 + kw + .5, -hd + .85); K.bin(Y, x0 + kw + .4, 0, 0, TE);
    }
  }
  K.plot(w, d, style === 'town' ? 0x6f6c68 : P.pave);
}

/* ruins: broken wall sections with jagged tops and real openings, exposed slabs, rubble, rebar, charred timber */
function ruin(K, w, d) {
  const { G, Y, P, v, snow, style, W, R, bar } = K, ad = style === 'adobe', t = ad ? .42 : .3, SH = 3, H2 = SH * 2, CH = 0x241c16, RB = 0x6a3a2a, CON = 0x9a968c, DB = [sh(W, .92), sh(W, .7), 0x8a8478, 0x6a655c, sh(W, .8)];
  const bw = w - 1.5, bd = d - 1.5, hx = bw / 2, hz = bd / 2, f = faces(G, bw, bd), rc = snow ? SNOW : P.roof[v % 3];
  const rwall = (F, L, tp, wins = [], S = 2, col = W) => {
    const top = u => { let i = 1; while (i < tp.length - 1 && tp[i][0] < u) i++; const a = tp[i - 1], c = tp[i], k = Math.min(1, Math.max(0, (u - a[0]) / (c[0] - a[0] || 1))); return a[1] + (c[1] - a[1]) * k; };
    const us = []; for (let u = -L / 2; u < L / 2 - .2; u += .44) us.push(u); us.push(L / 2); for (const q of wins) us.push(q[0] - q[1] / 2 - .002, q[0] - q[1] / 2 + .002, q[0] + q[1] / 2 - .002, q[0] + q[1] / 2 + .002); us.sort((a, c) => a - c);
    const hs = us.map(u => { const h = top(u); return h <= .05 ? 0 : h >= S * SH - .01 ? S * SH : Math.max(.2, h + (R() - .5) * .6); }), stp = us.map(() => R() < .7);
    const emit = (lo, up) => { let run = []; const fl = () => { if (run.length && run[0][1] > lo) run.unshift([run[0][0], lo]); const e = run[run.length - 1]; if (e && e[1] > lo) run.push([e[0], lo]); if (run.length > 2) F.ext(run, t, 0, 0, -t / 2, col, { bevel: 0, ry: HP, crease: .4 }); run = []; };
      for (let i = 0; i < us.length; i++) { const h = up[i]; if (h <= lo + .03) { if (run.length) { run.push([us[i], lo]); fl(); } run = [[us[i], lo]]; } else { const e = run[run.length - 1]; if (stp[i] && e && Math.abs(e[1] - h) > .12 && us[i] - e[0] > .01) run.push([us[i] - .004, Math.max(lo, e[1])]); run.push([us[i], h]); } } fl(); };
    for (let k = 0; k < S; k++) { const y0 = k * SH, ys = y0 + .95, yl = y0 + 2.3, wk = wins.filter(q => q[3] == null || q[3] === k), inw = u => wk.find(q => Math.abs(u - q[0]) < q[1] / 2);
      emit(y0, us.map((u, i) => { const q = inw(u); return Math.min(hs[i], q ? (q[2] ? y0 : ys) : yl); })); emit(yl, us.map((u, i) => Math.min(hs[i], y0 + SH)));
      for (const q of wk) { const h = top(q[0]); if (h > yl + .3 && !q[2]) { F.box(q[1] + .16, .1, t + .1, q[0], ys - .05, -t / 2, sh(col, 1.08)); if (R() < .6 && h >= y0 + SH - .01) F.ext([[-.5, 0], [.5, 0], [.46, .22], [.3, .12], [.2, .6], [.04, .28], [-.16, .68], [-.3, .2], [-.43, .4]].map(e => [q[0] + e[0] * q[1], yl + e[1]]), .03, 0, 0, 0, sh(col, .6), { bevel: 0, ry: HP }); if (R() < .5) F.box(.06, 1.3, .06, q[0] + (R() - .5) * .5, ys + .68, -t / 2, CH, { rz: (R() - .5) * .5 }); if (snow) F.box(q[1], .05, t * .6, q[0], ys + .02, -t / 2, SNOW); } }
    }
  };
  const blocks = (F, u, n, r, k, h = 0) => { for (let i = 0; i < k; i++) { const a = R() * TAU, q = r * Math.sqrt(R()), z = (.2 + R() * .36) * (r > 1.2 ? 1.3 : 1); F.box(z * 1.5, z * .7, z, u + Math.cos(a) * q, GY + h * Math.max(0, 1 - (q / r) ** 2) * .9 + z * .2, n + Math.sin(a) * q, DB[i % DB.length], { ry: R() * 3, rx: (R() - .5) * .9, rz: (R() - .5) * .9, ...(i & 1 ? { bevel: 0 } : 0) }); } };
  const mound = (F, u, n, r, h, k = 8) => { F.sph(r, u, GY - .03, n, DB[2 + (k & 1)], { half: 1, seg: 7, sy: h / r * .7, sx: .95 + R() * .15, ry: R() * 3 }); for (let i = 0; i < 3; i++) { const a = i * 2.1 + R(), q = r * .42; F.sph(r * (.45 + R() * .15), u + Math.cos(a) * q, GY - .03, n + Math.sin(a) * q, DB[[1, 3, 4][i]], { half: 1, seg: 5, sy: h / r * (1.1 + R() * .5), ry: R() * 3 }); } blocks(F, u, n, r * .9, k, h); if (snow) F.sph(r * .6, u - r * .1, GY + h * .5, n, SNOW, { half: 1, seg: 6, sy: h / r * .55 }); };
  const rebar = (F, p, du, dn, k = 3) => { for (let i = 0; i < k; i++) { const o = (i - (k - 1) / 2) * .22, L = .35 + R() * .5; F.tube([[p[0] - dn * o, p[1], p[2] + du * o], [p[0] - dn * o + du * L * .6, p[1] + (R() - .3) * .15, p[2] + du * o + dn * L * .6], [p[0] - dn * o + du * L, p[1] - .15 - R() * .5, p[2] + du * o + dn * L]], .018, RB, { n: 4, seg: 3 }); } };
  const slab = (F, y, pts, th = .22, col = CON) => { F.extUp(pts, th, 0, y - th, 0, col, { bevel: 0 }); if (snow) F.extUp(pts.map(q => [q[0] * .96, q[1] * .96]), .05, 0, y, 0, SNOW, { bevel: 0 }); };
  const beam = (F, p, q, r = .08) => bar(F, p, q, r, CH);
  const tiles = (u, n, k) => { for (let i = 0; i < k; i++) Y.box(.3 + R() * .2, .04, .28, u + (R() - .5) * 2, .03 + R() * .05, n + (R() - .5) * 2, rc, { ry: R() * 3, rx: (R() - .5) * .3 }); };
  const col = (x, z, h, c = CON) => { G.box(.36, h, .36, x, h / 2, z, c); for (const e of [-1, 1]) { const g = R() < .5 ? e : -e; G.tube([[x + e * .11, h - .05, z + g * .11], [x + e * (.12 + R() * .1), h + .3, z + g * .12], [x + e * (.1 + R() * .3), h + .5 + R() * .3, z + g * (.1 + R() * .3)]], .016, RB, { n: 3, seg: 3 }); } };
  const style3 = (x, z) => { const Q = G.sub(x, 0, z);
    if (style === 'town') { Q.box(1.0, H2 + .9, .7, 0, (H2 + .9) / 2, 0, 0x8a4a3a); Q.box(1.3, .14, .9, 0, 1.5, 0, CON); Q.box(.6, .9, .1, 0, .6, .34, 0x16130f); Q.box(1.1, .16, .8, 0, H2 + .8, 0, 0x6a3a2e); Q.box(.5, .4, .45, .15, H2 + 1.1, 0, 0x7a4234, { rz: .12 }); if (snow) Q.box(.9, .06, .6, 0, H2 + .93, 0, SNOW); }
    else if (ad) { for (const g of [-1, 1]) Q.loft([{ at: 0, pts: SEC.rr(.7, .6, .08, 0, g * .95, 1) }, { at: 2.3, pts: SEC.rr(.6, .52, .08, 0, g * .95, 1) }], 0, 0, 0, W, { axis: 'y', crease: 1 }); K.arch(Q, 0, 2.3, 2.5, .5, 0, W); K.arch(Q, 0, 2.3, 1.36, .54, 0, 0x16130f); Q.box(1.2, .5, .5, -.75, 3.3, 0, W, { rz: -.15 }); Q.box(.5, .3, .5, .6, 3.5, 0, sh(W, .9), { rz: .3 }); }
    else { for (let i = 0; i < 3; i++) { const h = [2.8, 2.8, 1.5][i]; Q.cyl(.16, h, i * 1.5 - 1.5, h / 2, 0, 0xf2efe6, { seg: 8, rt: .85 }); Q.box(.44, .14, .44, i * 1.5 - 1.5, .07 + GY, 0, 0xe0dccc); } Q.box(2.0, .22, .34, -.75, 2.9, 0, 0xf2efe6); Q.box(.4, .2, .34, .5, 2.85, 0, 0xe0dccc, { rz: -.3 }); Q.cyl(.15, 1.3, 1.9, .3, -.7, 0xf2efe6, { seg: 8, rz: HP, ry: .5 }); } };
  G.box(bw - .2, .03, bd - .2, 0, GY + .015, 0, snow ? sh(SNOW, .9) : 0x4a443c, { rough: 1 });
  if (v === 0) {
    rwall(f[2], bw, [[-hx, .7], [-1.6, 1.5], [-.6, 3.6], [.4, H2], [hx, H2]], [[-2.0, 1.0], [.2, 1.0], [2.1, 1.0]]);
    rwall(f[3], bd - .04, [[-hz, H2], [-.7, H2], [.3, 4.4], [1.2, 2.7], [hz, 1.4]], [[-2.0, 1.0], [.1, 1.0], [2.1, 1.0]]);
    rwall(f[0], bw, [[-hx, 1.6], [-1.6, 1.1], [-.75, 2.7], [.75, 2.6], [1.3, .6], [2.1, 0], [hx, .8]], [[0, 1.0, 1], [-2.1, 1.0]], 1);
    rwall(f[1], bd - .04, [[-hz, .9], [-1.6, 0], [.2, 0], [1.3, 1.0], [hz, .7]], [], 1);
    slab(G, SH, [[-hx + .2, -hz + .2], [1.0, -hz + .2], [1.25, -2.2], [.6, -1.7], [.45, -1.0], [-.3, -.7], [-.6, .0], [-1.5, .25], [-1.8, .9], [-hx + .2, 1.1]]); rebar(G, [.5, SH - .1, -1.3], .8, .6, 4); rebar(G, [-1.0, SH - .1, .15], .3, .95, 4); rebar(G, [1.15, SH - .1, -2.5], 1, .1, 3);
    col(.3, -.9, SH - .2); G.box(2.8, .2, 2.4, 1.3, .95, .4, CON, { rz: -.55, ry: .2 }); rebar(G, [.2, 1.7, .4], -.9, .3, 4); G.box(1.6, .2, 1.3, -.4, .35, 1.7, CON, { rx: .18, ry: -.4 });
    mound(G, 2.0, -.3, 1.55, 1.0, 10); mound(G, 1.9, 2.3, 1.2, .6, 7); mound(G, -1.6, 1.9, 1.0, .5, 6); blocks(Y, 0, 0, 3.4, 14);
    beam(G, [-hx + .3, H2 - .2, -1.0], [-.8, SH + .1, .3]); beam(G, [-hx + .3, H2 - .1, -2.2], [.6, SH + .1, -1.9]); beam(G, [-2.4, SH + .1, .8], [-.4, .3, 2.4], .07); beam(G, [-hx + .4, H2, -hz + .4], [-hx + 1.6, H2 + .3, -hz + 2.2], .07);
    if (style === 'town') { const Q = G.sub(-1.2, 0, -hz + .1); Q.box(.8, H2 + 1.1, .6, 0, (H2 + 1.1) / 2, 0, 0x8a4a3a); Q.box(.9, .14, .7, 0, H2 + 1.0, 0, 0x6a3a2e); tiles(1.5, 2.5, 6); }
    else if (ad) { for (let i = 0; i < 5; i++) f[2].cyl(.07, .7, .8 + i * .55, SH - .25, .15, WOOD, { rx: HP, seg: 5 }); for (let i = 0; i < 4; i++) f[3].cyl(.07, .7, -2.6 + i * .55, H2 - .3, .15, WOOD, { rx: HP, seg: 5 }); }
    else { f[2].box(.5, 1.3, .06, 2.1 - .75, 1.6, .1, P.sh[v], { rz: .25 }); f[3].box(.5, 1.3, .06, -2.0 + .75, SH + 1.6, .1, P.sh[v], { rz: -.12 }); tiles(1.5, 2.5, 8); }
  } else if (v === 1) {
    const gh = ad ? 0 : 2.5, S1 = ad ? 1 : 2;
    rwall(f[0], bw, [[-hx, 2.4], [-2.3, SH], [-.8, SH], [-.1, 2.1], [.9, 1.2], [1.8, 2.4], [hx, SH]], [[-2.0, 1.0], [0, 1.0, 1], [2.1, 1.0]], 1);
    rwall(f[1], bd - .04, [[-hz, SH], [-1.2, SH], [-.2, 1.6], [.9, .3], [1.9, 1.4], [hz, 2.7]], [[-1.9, 1.1], [1.7, 1.1]], 1);
    rwall(f[2], bw, [[-hx, 2.6], [-2.1, SH], [hx, SH]], [[-1.6, 1.0], [1.6, 1.0]], 1);
    rwall(f[3], bd - .04, gh ? [[-hz, SH - .2], [-.3, SH + gh], [.5, SH + gh - .9], [1.4, SH + .2], [hz, SH - .1]] : [[-hz, SH], [1.6, SH], [2.2, 2.2], [hz, 2.6]], [[-1.6, 1.0, 0, 0], [1.6, 1.0, 0, 0]], S1);
    if (gh) { for (const x of [-hx + 1.0, -hx + 2.0]) { beam(G, [x, SH, -hz + .15], [x, SH + gh, 0]); beam(G, [x, SH, hz - .15], [x, SH + gh - (x > -hx + 1.5 ? 1.2 : 0), x > -hx + 1.5 ? 1.5 : 0]); beam(G, [x, SH + .05, -hz + .2], [x, SH + .05, hz - .2], .06); } beam(G, [-hx + .2, SH + gh, 0], [-hx + 2.2, SH + gh, 0]); beam(G, [-hx + 2.2, SH + gh, 0], [1.8, .4, .5], .09); for (let i = 0; i < 4; i++) beam(G, [-.6 + i * .8, SH - .1, -hz + .2], [-.2 + i * .8 + R(), .25, -.6 + R() * 1.6], .06);
      G.box(2.6, .08, 2.2, .9, 1.0, -1.6, rc, { rx: .62, ry: .1 }); G.box(1.5, .08, 1.3, -.9, .5, 1.5, rc, { rx: -.25, rz: .2, ry: .5 }); tiles(.5, .8, 10); for (let i = 0; i < 3; i++) G.box(2.5, .03, .05, .9, 1.02 + i * .0, -1.6 - .6 + i * .6, sh(rc, .8), { rx: .62, ry: .1 }); }
    else { for (let i = 0; i < 5; i++) G.cyl(.09, bd - .3, -hx + .8 + i * .62, SH - .2, 0, WOOD, { rx: HP, seg: 6 }); for (let i = 0; i < 4; i++) beam(G, [.6 + i * .5, SH - .2, -hz + .3], [.2 + i * .7, .3, .4 + R()], .08); G.box(2.2, .25, 2.4, -hx + 1.6, SH + .02, -.4, DB[0]); G.box(2.4, .25, 2.0, 1.0, .6, -1.0, DB[0], { rz: -.3, rx: .1 }); for (let i = 0; i < 6; i++) f[0].cyl(.07, .7, -2.9 + i * .45, SH - .25, .12, WOOD, { rx: HP, seg: 5 }); }
    mound(G, .6, .4, 1.6, .75, 10); mound(G, hx - .45, .7, .9, .6, 6); mound(G, -1.7, -1.6, .9, .4, 5); blocks(Y, 0, 0, 3.4, 12); G.box(.9, 2.0, .07, -1.05, 1.0 + GY, hz + .2, P.door[v], { rx: -.16 });
    if (style === 'resort') { f[0].box(.5, 1.3, .06, -2.0 - .75, 1.6, .1, P.sh[v], { rz: .3 }); Y.cyl(.24, .4, hx - .3, .15, hz + .3, 0xa8603c, { seg: 6, rz: 1.3 }); }
  } else if (v === 2) {
    const xs = [-hx + .2, 0, hx - .2], zs = [-hz + .2, 0, hz - .2], hh = [[3, 3, 2], [3, 2, 1], [1.4, .5, 1]];
    zs.forEach((z, j) => xs.forEach((x, i) => col(x, z, hh[j][i] * SH - (hh[j][i] % 1 ? 0 : .05))));
    slab(G, SH, [[-hx + .05, -hz + .05], [hx - .05, -hz + .05], [hx - .05, -.6], [2.3, -.2], [1.6, .5], [.5, .4], [.1, 1.2], [-.9, 1.0], [-1.3, 1.9], [-2.2, 2.2], [-hx + .05, 2.0]], .26); slab(G, H2, [[-hx + .05, -hz + .05], [hx - .05, -hz + .05], [hx - .05, -1.9], [2.0, -1.5], [.9, -1.2], [.3, -.3], [-.9, -.1], [-1.5, .4], [-hx + .05, .3]], .26); slab(G, SH * 3, [[-hx + .05, -hz + .05], [.4, -hz + .05], [.6, -2.4], [-.2, -1.6], [-1.2, -1.5], [-1.9, -.7], [-hx + .05, -.6]], .26);
    for (const y of [SH, H2]) for (const z of [-hz + .2, 0]) G.box(bw - .4, .4, .3, 0, y - .45, z, CON); for (const x of xs) G.box(.3, .4, hz, x, SH - .45, -hz / 2, CON); G.box(.3, .4, hz, xs[0], H2 - .45, -hz / 2, CON);
    rebar(G, [1.6, SH - .1, .5], .2, 1, 5); rebar(G, [-1.1, SH - .1, 1.5], .5, .9, 4); rebar(G, [.5, H2 - .1, -.8], .6, .8, 5); rebar(G, [-1.2, H2 - .1, .2], .1, 1, 4); rebar(G, [.2, SH * 3 - .1, -2.0], 1, .3, 4); rebar(G, [hx, H2 - .1, -1.7], .1, 1, 3);
    G.box(3.0, .26, 2.6, 1.5, 1.5, 1.9, CON, { rx: .85, ry: -.1 }); rebar(G, [1.5, 2.6, .9], 0, -.6, 5); G.box(2.4, .26, 2.0, -1.4, SH + 1.2, 1.0, CON, { rx: 1.0, rz: .1 }); for (const e of [-1, 1]) bar(G, [-1.4 + e * .9, H2 - .1, .3], [-1.4 + e * .9, SH + 2.05, .4], .018, RB);
    rwall(f[2], bw, [[-hx, 2.2], [-1.6, 4.3], [-.3, H2], [.8, 7.6], [hx, 8.2]], [[-1.65, 1.2], [1.65, 1.2]], 3); rwall(f[3], bd - .04, [[-hz, 7.4], [-1.7, H2], [-.2, 4.2], [.6, SH], [1.7, 1.6], [hz, .6]], [[-1.65, 1.2], [1.65, 1.2]], 3); rwall(f[1], bd - .04, [[-hz, .5], [0, 1.4], [1.2, 2.7], [hz, 4.6]], [[1.65, 1.2]], 2);
    mound(G, 1.6, 2.5, 1.3, .8, 10); mound(G, -1.7, 2.6, 1.0, .5, 6); mound(G, .2, .6, 1.1, .5, 6); blocks(Y, 0, .2, 3.2, 12); blocks(G, 0, -1.6, 1.6, 6, 0); for (let i = 0; i < 5; i++) G.box(.3 + R() * .3, .16, .25, -2 + R() * 4, SH + .1, -hz + .6 + R() * 1.6, DB[i % 5], { ry: R() * 3 });
    if (ad) { K.tank(G, -hx + 1.0, -hz + 1.0, SH * 3, .45, .9, 0x2a2c2e); } else if (style === 'resort') { for (const q of [[-1.65, 0], [1.65, 1]]) f[2].box(.55, 1.3, .06, q[0] + .9, q[1] * SH + 1.6, .08, P.sh[v], { rz: q[1] ? .35 : 0 }); } else beam(G, [-hx + .3, SH * 3, -hz + .3], [-.5, H2 + .1, -.6], .07);
  } else {
    rwall(f[0], bw, [[-hx, 1.2], [-2.2, .5], [-1.2, 0], [.2, 0], [1.2, .7], [2.2, 1.5], [hx, .9]], [[2.0, 1.0]], 1);
    rwall(f[3], bd - .04, [[-hz, 1.5], [-1.6, .8], [-.5, 0], [.9, .5], [1.8, 1.3], [hz, 1.1]], [], 1);
    rwall(f[2], bw, [[-hx, H2], [-1.9, H2 - .3], [-1.1, 3.9], [-.2, 1.9], [.9, .9], [2.0, .4], [hx, 1.4]], [[-2.2, 1.0]]);
    rwall(f[1], bd - .04, [[-hz, 1.0], [-1.5, .4], [-.3, 1.2], [.7, 2.4], [1.5, 4.5], [2.1, H2 - .2], [hz, H2]], [[2.2, 1.0]]);
    slab(G, SH, [[hx - .2, -hz + .2], [hx - .2, -.9], [2.3, -1.2], [2.0, -2.0], [1.2, -2.2], [1.0, -hz + .2]]); rebar(G, [2.1, SH - .1, -1.5], -.7, .7, 4); rebar(G, [1.1, SH - .1, -2.7], -1, .1, 3);
    mound(G, -.2, .1, 2.3, 1.35, 16); mound(G, -2.0, -1.9, 1.1, .6, 6); mound(G, 1.8, 2.0, 1.1, .5, 6); blocks(Y, 0, 0, 3.5, 16); blocks(G, -.2, .1, 1.3, 8, 1.3);
    G.box(2.8, .22, 2.2, .4, 1.25, -.4, CON, { rz: .32, rx: -.2, ry: .5 }); rebar(G, [1.5, 1.75, -.9], .9, -.2, 4); beam(G, [-2.2, .3, 1.2], [.3, 1.6, .5], .09); beam(G, [-.8, 1.3, -1.6], [1.6, .4, 1.7], .08); beam(G, [hx - .4, H2 - .3, -hz + .4], [1.3, SH + .2, -1.4], .07); beam(G, [-1.2, 1.2, .9], [-2.6, .3, -.4], .07);
    Y.cyl(1.1, .03, -1.6, .02, 2.2, 0x2a2622, { seg: 9 }); Y.torus(1.0, .16, -1.6, 0, 2.2, DB[3], { seg: 9, rx: HP }); style3(style === 'resort' ? -.9 : -2.0, style === 'resort' ? hz + .1 : ad ? hz - .1 : -.6); if (!ad) tiles(.8, 1.6, 10);
  }
  K.plot(w, d);
}

const HOUSE = { town: townHouse, adobe: adobeHouse, resort: resortHouse };
/* port and industrial props */
/* 20 ft ISO boxes (6.06 x 2.44 x 2.59 m): corrugated walls and roof in a frame of posts, rails and corner castings */
function iso(b, x, y, z, L, c, k, flip) {
  const W = 2.36, H = 2.5, m = { metal: .3, rough: .62, bevel: 0 }, fr = sh(c, .72), n = Math.round(L / .42), WHT = 0xdcd9ce;
  b = b.sub(x, y, z, flip ? PI : 0);
  b.box(W - .06, H - .06, L - .06, 0, H / 2, 0, sh(c, .82), m);
  for (let i = 0; i < n; i++) b.box(W, H, L / n * .56, 0, H / 2, (i - (n - 1) / 2) * (L - .3) / n, c, m);
  for (const sx of [-1, 1]) {
    for (const sz of [-1, 1]) { b.box(.16, H + .04, .16, sx * (W / 2 - .05), H / 2, sz * (L / 2 - .06), fr, m); for (const q of [.07, H]) b.box(.2, .14, .22, sx * (W / 2 - .06), q, sz * (L / 2 - .08), 0x3a3d40, m); }
    for (const q of [.07, H]) b.box(.09, .12, L, sx * (W / 2 - .01), q, 0, fr, m);
    if (k % 3) b.box(.02, k % 3 === 1 ? .5 : .9, k % 3 === 1 ? L * .56 : .9, sx * (W / 2 + .03), H * .62, k % 3 === 1 ? 0 : -L * .24, WHT, { ...m, rough: .8 });
    b.box(.02, .26, .5, sx * (W / 2 + .035), H - .34, L / 2 - .55, WHT, { ...m, rough: .8 });
  }
  for (const q of [.07, H]) for (const sz of [-1, 1]) b.box(W, .13, .12, 0, q, sz * (L / 2 - .04), fr, m);
  b.box(W - .28, H - .2, .05, 0, H / 2, L / 2 - .02, sh(c, .92), m); b.box(.035, H - .2, .06, 0, H / 2, L / 2, 0x1c1e20, m);
  for (const q of [-.84, -.32, .32, .84]) { b.box(.045, H - .16, .05, q, H / 2, L / 2 + .04, 0xaeb2b5, m); b.box(.24, .05, .04, q + (q > 0 ? -.1 : .1), .98, L / 2 + .07, 0xaeb2b5, m); }
}
function containers(K, w, d) {
  const { G, R } = K, cols = [0xa8432c, 0x2f6190, 0x3e7350, 0xb48f36, 0x7f868b, 0xb9b5a8, 0x6c3528, 0x274a66, 0x9c5a2a], n = Math.max(1, Math.floor((w - .3) / 2.55)), rows = d >= 12 ? [-3.15, 3.15] : [0], L = Math.min(6.05, d - .5);
  for (const z of rows) for (let i = 0; i < n; i++) {
    const x = (i - (n - 1) / 2) * 2.55, st = 1 + Math.floor(R() * 3);
    for (let j = 0; j < st; j++) { const c = cols[Math.floor(R() * cols.length)], k = Math.floor(R() * 9); iso(G, x + (R() - .5) * .07, j * 2.56, z + (R() - .5) * .12, L, c, k, k > 5); }
  }
}
function tank(K, w, d) {
  const { G, v } = K, r = Math.min(w, d) / 2 - .6, h = 3.6 + (v % 2) * 1.2, W = 0xdad7cc;
  G.cyl(r + .25, .16, 0, .08, 0, 0x8a8478, { seg: 20 }); G.cyl(r, h, 0, h / 2 + .1, 0, W, { seg: 20, metal: .25, rough: .5 }); G.cyl(r + .03, .45, 0, h * .72, 0, v % 2 ? 0x9c3b2c : 0x2f5f8a, { seg: 20 });
  G.cyl(r * .96, .14, 0, h + .16, 0, 0xb4b8bc, { seg: 20, rt: .5, metal: .4 }); G.cyl(r * .2, .28, 0, h + .36, 0, 0x8a8f94, { seg: 8 });
  for (let k = 0; k < 7; k++) { const a = k * .34 - 1.0; G.box(.5, .05, .28, Math.cos(a) * (r + .2), .5 + k * (h - .4) / 7, Math.sin(a) * (r + .2), 0x7a8086, { ry: -a, bevel: 0 }); }
}

const TYPES = {
  house(K, w, d) { HOUSE[K.style](K, w, d, 1); },
  house2(K, w, d) { HOUSE[K.style](K, w, d, 2); },
  shop, apt, warehouse, tower, silo, station, ruin, containers, tank,
};
/* until the city has its own models */
const STANDIN = { flats: 'apt', terrace: 'apt', high1: 'apt', high2: 'apt', high3: 'apt', pyramid: 'tower', ferry: 'warehouse', cityhall: 'apt', coit: 'tower', cellhouse: 'warehouse', palace: 'station', sutro: 'tower' };
/* builds, measures, then shrinks/shifts the building until everything (eaves, steps, yard props) sits inside the w x d footprint */
function civ(style, type, w, d, v, snow) {
  if (!STY[style]) style = 'town';
  let bw = w, bd = d, ox = 0, oz = 0, b;
  const fit = (a, c) => a + c > 0 ? [a + c + .03, (a - c) / 2] : [0, a > 0 ? a + .01 : c > 0 ? -c - .01 : 0];
  for (let i = 0; ; i++) {
    b = new MB(0x3a3a3a, 2.2); (TYPES[type] || TYPES[STANDIN[type]] || TYPES.ruin)(ctx(b, style, v, snow, ox, oz, w, d), bw, bd);
    let x0 = 0, x1 = 0, z0 = 0, z1 = 0; for (const gs of b.parts.values()) for (const g of gs) { const a = g.attributes.position.array; for (let k = 0; k < a.length; k += 3) { x0 = Math.min(x0, a[k]); x1 = Math.max(x1, a[k]); z0 = Math.min(z0, a[k + 2]); z1 = Math.max(z1, a[k + 2]); } }
    const fx = fit(-w / 2 - x0, x1 - w / 2), fz = fit(-d / 2 - z0, z1 - d / 2); if (i > 2 || !(fx[0] || fx[1] || fz[0] || fz[1])) return b;
    bw -= fx[0]; ox += fx[1]; bd -= fz[0]; oz += fz[1];
  }
}
export function civModel(style, type, w, d, seed, snow) {
  if (isCity(type)) return cityModel(type, seed);
  const v = seed % 4, k = [style, type, v, snow].join(); let m = cache.get(k); if (m) return m;
  m = civ(style, type, w, d, v, snow).build(); m.meta.h = 5; cache.set(k, m); return m;
}

/* supply dump: ISO containers, palletised crates, drums, tarped stacks, ammo boxes, sacks; stages s3..s1 are hauled away in turn */
export function pileModel() {
  let m = cache.get('pile'); if (m) return m;
  const b = new MB(0x3a3a3a, 1.6), K = ctx(b, 'town', 0, false), G = K.G, R = mkRng(5), MM = { metal: .5, rough: .5 }, OD = 0x59663e, WD = 0x9a7a48, PY = .12, PT = PY + .13;
  const cont = (x, y, z, col, a = 0) => { const Q = frame(b, x, y, z, a), w = 1.3, h = 1.3, L = 3, dk = sh(col, .7), o = [], n = 8, p = (L - .12) / n, FR = { metal: .55, rough: .45 };
    for (let i = 0; i < n; i++) { const z0 = -L / 2 + .06 + i * p; o.push([w / 2 - .07, z0], [w / 2 - .07, z0 + p * .4], [w / 2 - .025, z0 + p * .52], [w / 2 - .025, z0 + p * .88]); } o.push([w / 2 - .07, L / 2 - .06]); for (let i = o.length - 1; i >= 0; i--) o.push([-o[i][0], o[i][1]]);
    Q.extUp(o, h - .16, 0, .1, 0, col, { bevel: 0, crease: .5, ...MM }); Q.box(w, .1, L, 0, .05, 0, dk, { bevel: 0, ...FR }); Q.box(w, .07, L, 0, h - .035, 0, col, MM);
    for (const e of [-1, 1]) for (const g of [-1, 1]) { Q.box(.1, h - .1, .1, e * (w / 2 - .05), h / 2, g * (L / 2 - .05), dk, { bevel: 0, ...FR }); for (const t of [0, 1]) Q.box(.15, .13, .17, e * (w / 2 - .065), t ? h - .055 : .065, g * (L / 2 - .075), 0x3a3d40, FR); }
    for (const g of [-1, 1]) { Q.box(w / 2 - .1, h - .24, .04, g * (w / 4 - .025), h / 2, L / 2 - .05, col, MM); for (const u of [.13, .46]) { Q.cyl(.018, h - .2, g * u, h / 2, L / 2 - .015, 0xb8bcc0, { seg: 5, metal: .7, rough: .35 }); Q.box(.15, .03, .04, g * u + .05, .52, L / 2, 0x2a2c2e); } }
    Q.box(.3, .2, .02, -w / 4, h * .68, L / 2 - .025, 0xe8e4d8); Q.box(.02, .16, .7, w / 2 - .02, h - .32, L / 2 - .7, 0xe8e4d8); Q.box(.02, .16, .7, -w / 2 + .02, h - .32, -L / 2 + .7, 0xe8e4d8); };
  const crate = (x, y, z, sx, sy, sz, col = WD, a = 0) => { const Q = frame(b, x, y, z, a), dk = sh(col, .74); Q.box(sx, sy, sz, 0, sy / 2, 0, col); for (const e of [0, 1]) Q.box(sx + .05, .09, sz + .05, 0, e ? sy - .045 : .045, 0, dk); for (const g of [-1, 1]) Q.box(.06, sy + .03, sz + .07, g * sx * .28, sy / 2, 0, 0x2a2c2e, { metal: .6 }); Q.box(sx * .34, sy * .26, .02, 0, sy * .55, sz / 2 + .005, 0xe8e0c0); };
  const DP = (r, h) => [[r, 0], [r, h * .31], [r + .02, h * .34], [r, h * .37], [r, h * .63], [r + .02, h * .66], [r, h * .69], [r, h], [r - .035, h], [r - .035, h - .03], [0, h - .03]];
  const drum = (x, y, z, col, o) => { b.lathe(o ? [[0, 0], ...DP(.29, .88)] : DP(.29, .88), x, y, z, col, { axis: 'y', seg: 8, crease: .7, metal: .5, rough: .45, ...o }); if (!o) b.cyl(.04, .04, x + .14, y + .87, z + .1, 0x2a2c2e, { seg: 5 }); };
  const sack = (x, y, z, a = 0, col = 0xc8b48a) => frame(b, x, y, z, a).loft([[-.31, .34, .03], [-.2, .42, .2], [.2, .42, .2], [.31, .34, .03]].map(q => ({ at: q[0], pts: [[-q[1] / 2, .1], [-q[1] / 4, .1 + q[2] / 2], [q[1] / 4, .1 + q[2] / 2], [q[1] / 2, .1], [q[1] / 4, .1 - q[2] / 2 + .02], [-q[1] / 4, .1 - q[2] / 2 + .02]] })), 0, 0, 0, col, { axis: 'x', crease: 1.1, rough: .95 });
  const ammo = (x, y, z, nx, ny, nz, a = 0) => { const Q = frame(b, x, y, z, a); for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) for (let k = 0; k < nz; k++) { const u = (i - (nx - 1) / 2) * .6 + (R() - .5) * .03, n = (k - (nz - 1) / 2) * .33; Q.box(.56, .21, .3, u, j * .22 + .105, n, OD, { bevel: 0 }); Q.box(.57, .025, .31, u, j * .22 + .15, n, 0x3e4a2c); if ((i + j + k) % 2) Q.box(.2, .07, .02, u, j * .22 + .07, n + .15, 0xd8c040); } };
  const jerry = (x, y, z, a, col = 0x4a5a3a) => { const Q = frame(b, x, y, z, a); Q.box(.34, .44, .16, 0, .22, 0, col, MM); Q.box(.2, .05, .1, -.02, .46, 0, col, MM); Q.box(.06, .07, .06, .12, .47, 0, 0x2a2a2a); };
  const tarp = (x, y, z, w, d, h, col, a = 0, bump = 0) => { const Q = frame(b, x, y, z, a), st = (at, i, r, wv = 0) => ({ at, pts: SEC.rr(w - 2 * i, d - 2 * i, r, 0, 0, 2).map((q, j) => [q[0] * (1 + wv * Math.sin(j * 2.4)), q[1] * (1 + wv * Math.cos(j * 1.9))]) });
    Q.loft([st(0, -.12, .1, .035), st(.14, -.04, .12, .03), st(h * .6, 0, .12, .012), st(h - .1, .03, .16), st(h, .17, .26)], 0, 0, 0, col, { axis: 'y', crease: .9, rough: .7 });
    if (bump) Q.loft([{ at: h - .06, pts: SEC.rr(w * .62, d * .5, .12, d * .14, -w * .1, 2) }, { at: h + bump - .08, pts: SEC.rr(w * .56, d * .44, .14, d * .14, -w * .1, 2) }, { at: h + bump, pts: SEC.rr(w * .4, d * .3, .14, d * .14, -w * .1, 2) }], 0, 0, 0, col, { axis: 'y', crease: .9, rough: .7 });
    for (const g of bump ? [-1, 0, 1] : [-1, 1]) { const n = g * d * .3; Q.tube([[-w / 2 - .14, .03, n], [-w / 2 - .02, h * .6, n], [-w / 2 + .16, h + .015, n], [w / 2 - .16, h + .015, n], [w / 2 + .02, h * .6, n], [w / 2 + .14, .03, n]], .018, 0xb8a878, { n: 10, seg: 3, tension: .1 }); } };
  const pal = (x, z, y = PY, k = 1) => K.pallet(G, x, z, y, 0, k);
  b.part('s0'); b.box(6.4, .12, 6.4, 0, .06, 0, 0x6f6a5c, { rough: 1 }); for (const g of [-1, 1]) b.box(.45, .012, 6.3, 1.75 + g * .62, .126, 0, 0x5f5a4e, { rough: 1 });
  cont(-2.45, PY, -1.4, 0x2f5f8a); pal(-2.45, 1.05); for (let i = 0; i < 4; i++) sack(-2.45 + (i % 2 - .5) * .56, PT, 1.05 + ((i >> 1) - .5) * .48, (R() - .5) * .2);
  pal(-2.45, 2.5, PY, 2); for (let i = 0; i < 3; i++) jerry(-2.75 + i * .3, PT + .16, 2.45 + (i & 1) * .1, HP + (R() - .5) * .3); crate(-1.15, PY, 2.5, 1.0, .72, .82, WD, .08); ammo(-.2, PY, 2.75, 1, 2, 1, -.3); drum(.45, PY, 2.2, 0x2f5f8a); drum(1.1, PY, 2.6, 0x8c3626);
  b.part('s1'); cont(-1.05, PY, -1.4, 0x8c3626); pal(-1.15, 1.05); for (const g of [-1, 1]) crate(-1.15 + g * .29, PT, 1.05, .54, .62, .96, g > 0 ? WD : 0xa88a54);
  pal(.15, 1.05); for (let i = 0; i < 4; i++) drum(.15 + (i % 2 - .5) * .6, PT, 1.05 + ((i >> 1) - .5) * .58, [0x2f5f8a, 0x2f5f8a, 0x8c3626, 0x3f4a44][i]); for (let i = 0; i < 4; i++) sack(-2.45 + ((i >> 1) - .5) * .5, PT + .2, 1.05 + (i % 2 - .5) * .58, HP + (R() - .5) * .2, i === 2 ? 0xd8d2c0 : 0xc0aa80);
  drum(.3, PY + .31, 3.0, 0x3f4a44, { rz: HP, ry: .12 });
  b.part('s2'); cont(.35, PY, -1.4, 0x4d5a44); tarp(2.15, PY, -1.55, 1.8, 2.5, 1.5, 0x56603c, 0, .34); pal(1.45, 1.05); ammo(1.45, PT, 1.05, 2, 3, 2); pal(2.6, 1.05); crate(2.6, PT, 1.05, 1.0, .7, 1.0, 0x6a7a4a);
  pal(1.9, 2.5); for (let i = 0; i < 4; i++) sack(1.9 + (i % 2 - .5) * .56, PT, 2.5 + ((i >> 1) - .5) * .48, (R() - .5) * .2, 0xc0aa80); for (let i = 0; i < 2; i++) sack(1.9, PT + .2, 2.5 + (i - .5) * .5, (R() - .5) * .5, 0xd8d2c0);
  b.part('s3'); cont(-1.75, PY + 1.3, -1.35, 0xc8a23a, .03); crate(-1.15, PT + .62, 1.05, .8, .5, .8, 0x6a7a4a, .25); pal(.15, 1.05, PT + .88); for (let i = 0; i < 2; i++) drum(.15 + [-.3, .31][i], PT + 1.01, 1.05 + [-.27, .2][i], [0x8c3626, 0x2f5f8a][i]);
  crate(2.62, PT + .7, 1.0, .7, .5, .7, WD, -.2); ammo(2.55, PT + 1.2, 1.0, 1, 1, 2, .5); tarp(2.6, PY, 2.55, 1.0, 1.15, .8, 0x7a6a44, 0); for (let i = 0; i < 3; i++) sack(-2.45 + (i - 1) * .38, PT + .4 + (i === 1 ? .06 : 0), 1.05 + (i - 1) * .12, .5 + i * .9, 0xc8b48a);
  m = b.build(); cache.set('pile', m); return m;
}
