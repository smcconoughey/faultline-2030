import { MB, S } from './kit.js';
import { HP, TAU, mkRng } from './util.js';

const cache = new Map(), PI = Math.PI;
/* ---------- civilian buildings ---------- */
const STY = {
  town: { wall: [0xd8d0c0, 0xc9b99a, 0xb9c2c9, 0xcfc6a8], roof: [0x8a3b2e, 0x5a5f66, 0x70543a], trim: 0xf0ece4, flat: 0x77787a, base: 0x7d786e, door: [0x5a4030, 0x2f4a3a, 0x6a2a24, 0x2f3f5a], sh: [0x3f5a44, 0x4a4038, 0x35506a, 0x6a3028], pave: 0x8a8478 },
  adobe: { wall: [0xcbb08a, 0xd9c29c, 0xb99a70, 0xc4a57c], roof: [0xb89a72, 0xa88a62, 0xc4a880], trim: 0xe8d8b8, flat: 0xb89a72, base: 0xa89070, door: [0x2f7f8f, 0x6a4a30, 0x3f6f4f, 0x35508a], sh: [0x6a4a30, 0x2f7f8f, 0x6a4a30, 0x3f6f4f], pave: 0xb8a27c },
  resort: { wall: [0xf2efe6, 0xf6e6c8, 0xdff0ee, 0xffe2cc], roof: [0xc8603a, 0x2f8f8a, 0xb88a4a], trim: 0xffffff, flat: 0xd8d4c8, base: 0xcfc8b8, door: [0x2f8f8a, 0x3a6fa8, 0x7a5a3a, 0xd0704a], sh: [0x2f8f8a, 0x3a6fa8, 0x8a6a40, 0xd0704a], pave: 0xd6c8a4 },
};
const SNOW = 0xe6ecf0, GL = 'g', LIT = [0xffe2a0, 0, 0, 0, .55, .4], WOOD = 0x6a4a30, IRON = 0x3a3d40, GRN = 0x4f7a3a;
const sh = (c, f) => (Math.min(255, (c >> 16 & 255) * f) | 0) << 16 | (Math.min(255, (c >> 8 & 255) * f) | 0) << 8 | (Math.min(255, (c & 255) * f) | 0);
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

function ctx(b, style, v, snow) {
  const P = STY[style] || STY.town, R = mkRng(v * 131 + style.length * 17 + 5), G = frame(b, 0, 0, 0, 0), RC = c => snow ? SNOW : c;
  const K = { b, P, v, snow, style, G, R, RC, W: P.wall[v % P.wall.length], Rf: RC(P.roof[v % P.roof.length]) };
  const bar = K.bar = (F, p, q, r, col, o) => F.tube([p, q], r, col, { n: 1, seg: 4, ...o });
  /* ---- roofs ---- */
  const gable = K.gable = (F, L, span, h, col, o = {}) => {
    const ov = o.over ?? .3, vg = o.verge ?? .22, th = o.th ?? .08, t = o.t ?? .05, hs = span / 2, k = h / hs, s = hs + ov, ye = -ov * k, Ls = Math.hypot(s, h - ye), al = Math.atan(k), n = o.n ?? Math.max(2, Math.round(Ls / .4)), W = L + vg * 2, yr = h + th * Math.hypot(hs, h) / hs, mat = o.mat || {};
    F.ext([[s, ye - .04], ...saw(s, ye, 0, h, n, t, th), [0, yr], ...saw(-s, ye, 0, h, n, t, th).reverse(), [-s, ye - .04], [0, h - .04]], W, 0, 0, 0, col, { bevel: 0, crease: .3, ...mat });
    if (o.wall != null) F.ext([[-hs, -.01], [hs, -.01], [0, h - .01]], L, 0, 0, 0, o.wall, { bevel: 0 });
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
    const bt = o.bt ?? .03 * h, r = o.r ?? .25, ph = o.ph ?? .4, pt = .24, A = i => S.rr(w - 2 * i, d - 2 * i, r, 0, 0, 2);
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
    Q.box(L, t, t, L / 2, h - t / 2, 0, col); if (k !== 'glass') Q.box(L, t * .8, t * .8, L / 2, k === 'pick' ? .14 : h * .5, 0, col);
    const np = Math.max(1, Math.round(L / (o.post ?? 1.6))), ph = h + (o.cap ?? .05); for (let i = 0; i <= np; i++) Q.box(t * 1.5, ph, t * 1.5, L * i / np, ph / 2, 0, o.postC ?? col);
    if (k === 'pick') { const m = Math.round(L / (o.sp ?? .22)), hh = h - .1 + (o.up ?? 0); for (let i = 1; i < m; i++) Q.box(o.pw ?? .03, hh, .03, L * i / m, hh / 2 + .08, o.pn ?? 0, o.pickC ?? col); }
    if (k === 'glass') Q.box(L, h - .12, .02, L / 2, h / 2 - .03, 0, 'g', { rough: .15 }); if (k === 'solid') Q.box(L, h - .12, .04, L / 2, h / 2 - .03, 0, o.panC ?? col);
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
  K.pave = (F, w, d, u = 0, n = 0, col = P.pave, y = .16) => F.box(w, y, d, u, y / 2, n, snow ? sh(SNOW, .96) : col, { rough: .95 });
  K.snowcap = (F, w, d, u, y, n) => { if (snow) F.box(w, .06, d, u, y + .03, n, SNOW); };
  return K;
}

/* temperate town houses: cottage, L-plan, hipped bungalow with veranda, gable-front with lean-to garage */
function townHouse(K, w, d, S) {
  const { G, P, v, snow, W, Rf, win, door, gable, hip, lean, block, chim, rail, bar } = K, hw = w / 2, hd = d / 2, fy = .3, sH = 2.55, H = fy + S * sH + .15, dc = P.door[v], shc = P.sh[v];
  const wins = (F, us, o = {}, s0 = 0) => { for (let s = s0; s < S; s++) for (const u of us) win(F, u, fy + s * sH + .9, o.w ?? .8, o.h ?? 1.15, o); };
  if (v === 0) {
    const bw = w - 1.3, bd = Math.min(d - 2.3, 4.6), B = G.sub(0, 0, -hd + .65 + bd / 2), f = block(B, bw, bd, H, W, { pl: fy, q: S > 1 }), rh = bd * .44, zf = -hd + .65 + bd;
    gable(B.sub(0, H, 0), bw, bd, rh, Rf, { wall: W, gut: [1, -1], dp: [[1, -1], [-1, 1]], H });
    door(f[0], 0, .9, 2.05, dc, { y: fy, can: S > 1 ? 0 : 'gable', light: S > 1 }); wins(f[0], [-bw * .31, bw * .31], { sh: shc, fb: 0xd04a5a }); if (S > 1) win(f[0], 0, fy + sH + .9, .8, 1.15, { sh: shc });
    if (S > 1) { f[0].box(2.1, .14, 1.0, 0, fy + 2.5, .5, P.trim); for (const g of [-1, 1]) f[0].cyl(.09, 2.45, g * .9, fy + 1.2, .88, P.trim, { seg: 8 }); rail(f[0], -1.0, .95, 1.0, .95, fy + 2.57, .5, IRON, { sp: .2 }); K.snowcap(f[0], 2, .9, 0, fy + 2.57, .5); }
    wins(f[3], [bd * .22], { w: .7 }); wins(f[1], [-bd * .3], { w: .6 }); wins(f[2], [-bw * .28, bw * .28], {}); win(f[2], 0, fy + 1.35, .45, .6, { mul: 0 });
    for (const j of [1, 3]) f[j].box(.42, .5, .08, 0, H + rh * .42, 0, 0x4a4038);
    f[1].box(.95, H * .62, .42, bd * .12, H * .31, .2, 0x8f5a44); f[1].box(.95, .3, .42, bd * .12, H * .62 + .05, .2, 0x8f5a44, { rz: 0 }); chim(f[1], bd * .12, .2, H * .6, rh + H * .4 + .55, { s: .52, s2: .42 });
    rail(G, -hw + .1, hd - .08, -.55, hd - .08, 0, .85, 0xeeeae0, { up: .12, pw: .06, sp: .17 }); rail(G, .55, hd - .08, hw - .1, hd - .08, 0, .85, 0xeeeae0, { up: .12, pw: .06, sp: .17 });
    K.pave(G, 1.0, hd - zf - .1, 0, (hd + zf) / 2 - .05); K.bin(G, -hw + .35, -hd + 1.2, HP); K.aerial(B, -bw * .3, 0, H + rh, 1.3);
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
    chim(B, bw * .2, 0, H + rh - .5, 1.15, { pots: 2, s: .6 }); K.bike(G, hw - .45, zb + bd + .9, HP - .15, 0xb0402e); K.bin(G, hw - .4, -hd + .9, -HP);
  } else if (v === 2) {
    const bw = w - 1.4, vd = 1.35, bd = Math.min(d - 1.2 - vd, 4.4), zb = -hd + .6, B = G.sub(0, 0, zb + bd / 2), f = block(B, bw, bd, H, W, { pl: fy }), rh = Math.min(bw, bd) * .38;
    hip(B.sub(0, H, 0), bw, bd, rh, Rf, { gut: 1 });
    door(f[0], 0, .9, 2.05, dc, { y: fy, step: 0, light: S > 1 }); wins(f[0], [-bw * .31, bw * .31], { sh: shc }); if (S > 1) win(f[0], 0, fy + sH + .9, .8, 1.15, { sh: shc });
    wins(f[1], [-bd * .22, bd * .22], { w: .7 }); wins(f[3], [0], { w: .7 }); wins(f[2], [-bw * .28, bw * .28], {}); door(f[2], 0, .8, 2, sh(dc, .8), { y: fy });
    const vw = bw + .1; f[0].box(vw, fy, vd, 0, fy / 2, vd / 2, 0x8a7a66);
    for (let s = 0; s < S; s++) { const y = fy + s * sH; for (let i = 0; i < 4; i++) f[0].box(.12, s ? 2.25 : 2.3, .12, (i - 1.5) * (vw - .14) / 3, y + 1.15, vd - .08, P.trim); f[0].box(vw, .12, .12, 0, y + 2.3, vd - .08, P.trim);
      for (const g of [-1, 1]) { rail(f[0], g * (vw / 2 - .07), .08, g * (vw / 2 - .07), vd - .08, y, .8, P.trim, { sp: .16 }); rail(f[0], g * (vw / 2 - .07), vd - .08, g * (s ? 0 : .6), vd - .08, y, .8, P.trim, { sp: .16, post: 9 }); }
      if (s < S - 1) f[0].box(vw, .14, vd, 0, y + sH - .07, vd / 2, 0x8a7a66); }
    lean(f[0], 0, fy + (S - 1) * sH + 2.36, vw + .3, vd + .2, .4, Rf); f[0].box(1.2, fy / 2, .3, 0, fy / 4, vd + .15, P.base);
    chim(B, -bw * .22, -bd * .1, H + rh * .35, rh * .65 + .7, {}); K.drum(f[2], bw / 2 - .35, .35, 0, 0x4a6a8a); K.bench(f[0], bw * .3, vd * .35, 0); if (S === 1) K.pot(f[0], -bw * .3, vd * .6, fy);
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
    K.pave(G, gw - .2, hd - (zb + bd - .5) - .05, x0 + bw + gw / 2, (hd + zb + bd - .5) / 2); chim(B, bw * .0, -bd * .28, H + rh - .45, 1.2, { pots: 2, s: .55 });
    K.bin(G, x0 + bw + gw + .0 - .3, zb + .5, -HP, 0x4a4a4e); K.crate(G, -hw + .45, hd - .45, .5); if (!tim) K.bench(f[0], bw * .24, .3, PI);
  }
  K.pave(G, w - .1, d - .1, 0, 0, snow ? SNOW : 0x7d8a5a, .12);
}

const TYPES = {
  house(K, w, d) { townHouse(K, w, d, 1); },
  house2(K, w, d) { townHouse(K, w, d, 2); },
};
function civ(b, style, type, w, d, v, snow) { const K = ctx(b, style, v, snow); (TYPES[type] || TYPES.house)(K, w, d); }
export function civModel(style, type, w, d, seed, snow) {
  const v = seed % 4, k = [style, type, v, snow].join(); let m = cache.get(k); if (m) return m;
  const b = new MB(0x3a3a3a, 2.2); civ(b, style, type, w, d, v, snow); m = b.build(); m.meta.h = 5; cache.set(k, m); return m;
}

/* supply pile: four stages that disappear as it is hauled away */
export function pileModel() {
  let m = cache.get('pile'); if (m) return m;
  const b = new MB(0x3a3a3a, 1.6), r = mkRng(5), C = [0x8f7038, 0x6a7a4a, 0xa0803e, 0x59663e];
  const cont = (x, y, z, col, ry) => { b.box(1.3, 1.3, 3, x, y + .65, z, col, { ry, metal: .5, rough: .5 }); for (let i = 0; i < 5; i++) b.box(1.34, 1.2, .05, x + Math.sin(ry) * (i - 2) * .6, y + .65, z + Math.cos(ry) * (i - 2) * .6, 'd', { ry }); };
  for (let s = 0; s < 4; s++) {
    b.part('s' + s);
    if (s === 0) { b.box(6.4, .12, 6.4, 0, .06, 0, 0x6f6a5c, { rough: 1 }); for (let i = 0; i < 4; i++) b.box(1.2, .14, 1.2, -2 + i * 1.3, .2, 2.2, 0x9a7a48); cont(-1.6, .1, -1.2, 0x2f5f8a, 0); }
    if (s === 1) { cont(.2, .1, -1.4, 0x8a3a2a, 0); for (let i = 0; i < 4; i++) b.box(1, 1, 1, -2 + i * 1.3, .76, 2.2, C[i % 4]); }
    if (s === 2) { cont(2, .1, -1, 0x4d5a44, 0); cont(-.7, 1.42, -1.3, 0xc8a23a, 0); for (let i = 0; i < 3; i++) b.box(.9, .9, .9, -1.6 + i * 1.3 + r.range(-.1, .1), 1.72, 2.2, C[(i + 1) % 4], { ry: r.range(-.2, .2) }); }
    if (s === 3) { for (let i = 0; i < 5; i++) b.cyl(.34, 1, 2.2 - (i % 3) * .72, .6 + (i > 2 ? 1 : 0), 1 + Math.floor(i / 3) * .1 + (i % 2) * .7, i & 1 ? 0x2f5f8a : 0x8a3a2a, { seg: 8, metal: .5 }); b.box(1.6, 1.2, 1.2, -2.2, .7, .6, 0x7c8a5a); b.box(1.7, .1, 1.3, -2.2, 1.34, .6, 0x4a5340); }
  }
  m = b.build(); cache.set('pile', m); return m;
}
