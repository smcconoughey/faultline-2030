import { MB, S as SEC } from './kit.js';
import { HP, TAU, mkRng } from './util.js';

const cache = new Map(), PI = Math.PI;
/* ---------- civilian buildings ---------- */
const STY = {
  town: { wall: [0xd8d0c0, 0xc9b99a, 0xb9c2c9, 0xcfc6a8], roof: [0x8a3b2e, 0x5a5f66, 0x70543a], trim: 0xf0ece4, flat: 0x77787a, base: 0x7d786e, door: [0x5a4030, 0x2f4a3a, 0x6a2a24, 0x2f3f5a], sh: [0x3f5a44, 0x4a4038, 0x35506a, 0x6a3028], pave: 0x8a8478 },
  adobe: { wall: [0xcbb08a, 0xd9c29c, 0xb99a70, 0xc4a57c], roof: [0xb89a72, 0xa88a62, 0xc4a880], trim: 0xe8d8b8, flat: 0xb89a72, base: 0xa89070, door: [0x2f7f8f, 0x6a4a30, 0x3f6f4f, 0x35508a], sh: [0x6a4a30, 0x2f7f8f, 0x6a4a30, 0x3f6f4f], pave: 0xb8a27c },
  resort: { wall: [0xf2efe6, 0xf6e6c8, 0xdff0ee, 0xffe2cc], roof: [0xc8603a, 0x2f8f8a, 0xb88a4a], trim: 0xffffff, flat: 0xd8d4c8, base: 0xcfc8b8, door: [0x2f8f8a, 0x3a6fa8, 0x7a5a3a, 0xd0704a], sh: [0x2f8f8a, 0x3a6fa8, 0x8a6a40, 0xd0704a], pave: 0xd6c8a4 },
};
const GY = .17, SNOW = 0xe6ecf0, GL = 'g', LIT = [0xffe2a0, 0, 0, 0, .55, .4], WOOD = 0x6a4a30, IRON = 0x3a3d40, GRN = 0x4f7a3a;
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
  const K = { b, P, v, snow, style, G, Y: G.sub(0, GY, 0), R, RC, W: P.wall[v % P.wall.length], Rf: RC(P.roof[v % P.roof.length]) };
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
  K.shopfront = (F, u, y, w, h, col, o = {}) => { const dw = o.dw ?? 1.0, du = o.du ?? 0, m = Math.max(1, Math.round((w - dw) / 2 / 1.3)); F.box(w, h, .1, u, y + h / 2, 0, o.lit ? LIT : GL); F.box(w + .2, .16, .2, u, y + h + .08, .04, col); F.box(w, .06, .14, u, y + h - .42, .03, col);
    for (const g of [-1, 1]) { F.box(.12, h, .2, u + g * (w / 2 + .04), y + h / 2, .04, col); const x0 = u + du + g * dw / 2, x1 = u + g * w / 2; F.box(Math.abs(x1 - x0), .45, .18, (x0 + x1) / 2, y + .225, .03, col); F.box(.08, h, .16, x0, y + h / 2, .03, col); for (let i = 1; i < m; i++) F.box(.05, h - .45, .14, x0 + (x1 - x0) * i / m, y + h / 2 + .22, .03, col); }
    F.box(dw - .08, h - .48, .06, u + du, y + (h - .48) / 2, .0, 'g', { rough: .2 }); F.box(dw - .08, .1, .12, u + du, y + .05, .02, col); F.box(.04, .3, .06, u + du + dw * .32, y + 1.0, .06, 0xc8c8c8, { metal: .8 }); F.box(dw + .5, y, .35, u + du, y / 2, .17, P.base); };
  K.lights = (F, p, q, sag = .3, m = 6) => { const mid = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2 - sag, (p[2] + q[2]) / 2]; F.tube([p, mid, q], .012, 0x2a2a2a, { n: 6, seg: 3 }); for (let i = 1; i < m; i++) { const t = i / m, k = 4 * sag * t * (1 - t); F.box(.07, .09, .07, p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t - k - .05, p[2] + (q[2] - p[2]) * t, [[0xffe2a0, 0xff9a70, 0xa0e0ff][i % 3], 0, 0, 0, .7, .4]); } };
  K.dome = (F, u, n, y, r, col, o = {}) => { F.cyl(r + .1, o.drum ?? .4, u, y + (o.drum ?? .4) / 2, n, o.drumC ?? sh(K.W, 1.06), { seg: 8 }); F.lathe(Array.from({ length: 8 }, (_, i) => [Math.cos(i / 7 * HP) * r * (1 + .06 * Math.sin(i / 7 * PI)), Math.sin(i / 7 * HP) * r * (o.k ?? 1.12)]).concat([[.03, r * (o.k ?? 1.12) + .08], [.03, r * (o.k ?? 1.12) + .45], [0, r * (o.k ?? 1.12) + .45]]), u, y + (o.drum ?? .4), n, snow ? SNOW : col, { axis: 'y', seg: o.seg ?? 14, crease: 1.2, ...o.mat }); };
  K.pave = (F, w, d, u = 0, n = 0, col = P.pave, y = .04) => F.box(w, y, d, u, y / 2, n, snow ? SNOW : col, { rough: .95 });
  K.plot = (w, d, col = P.pave) => G.box(w - .16, GY, d - .16, 0, GY / 2, 0, snow ? sh(SNOW, .95) : col, { rough: .95 });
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
  const { G, Y, P, v, snow, W, Rf, win, door, gable, hip, lean, block, rail, bar, R, lounger, parasol, board, palmpot } = K, hw = w / 2, hd = d / 2, sH = 2.6, dc = P.door[v], shc = P.sh[v], TH = snow ? SNOW : 0xb08a4a, BAM = 0x9a7a44;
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
      K.crate(Y, hw - .5, zb + .8, .5); K.drum(Y, hw - .5, zb + 1.5, 0, 0x8a3a2a); K.bin(Y, -hw + .4, zb + .9, HP);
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
    const TH = snow ? SNOW : 0xb08a4a, BAM = 0x9a7a44, bottle = (F, u, y, n) => F.box(.07, .22, .07, u, y + .11, n, [0x3a7a4a, 0x8a5a2a, 0xd8d8d0, 0x2a5a8a][Math.floor(R() * 4)], { rough: .2 });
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

const HOUSE = { town: townHouse, adobe: adobeHouse, resort: resortHouse };
const TYPES = {
  house(K, w, d) { HOUSE[K.style](K, w, d, 1); },
  house2(K, w, d) { HOUSE[K.style](K, w, d, 2); },
  shop,
};
function civ(b, style, type, w, d, v, snow) { if (!STY[style]) style = 'town'; const K = ctx(b, style, v, snow); (TYPES[type] || TYPES.house)(K, w, d); }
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
