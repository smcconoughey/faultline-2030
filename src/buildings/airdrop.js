/* Airdrop loads in metres: A-22 bundles on honeycomb, a netted 463L pallet, and a cargo canopy lying where the wind left it. */
import * as THREE from 'three';
import { HP, PI, TAU } from '../util.js';
import { flat, S2, bx, rod } from '../units/east_kit.js';
import { bar } from '../units/wheeled.js';

const WEB = flat(0xe6dfca, .85, 0), STCH = flat(0x8b856f, .9, 0), PLY = 0xb48f5a, HON = [flat(0xa8743f, .95, 0), flat(0x8b5c2f, .95, 0)], LIDB = flat(0x24262a, .6, .05), CRT = flat(0xd3c9ae, .6, .05), OLV = flat(0x565d3c, .9, 0), PACK = flat(0x4b5337, .9, 0), ALU = [0xb9bdbf, 0, 0, .6, 0, .45], CORD = flat(0xd9d6c8, .9, 0), SAGE = [flat(0x84907a, .85, 0), flat(0x75816c, .85, 0)];
/* webbing sling: straps up every side tied over the top */
const sling = (b, w, d, y0, y1, n, web) => { const T = .012; for (let k = 0; k < 4; k++) { const W = k % 2 ? d : w, D = (k % 2 ? w : d) / 2; b.at(0, 0, 0, k * HP, () => { for (let i = 0; i < n; i++) { const x = (i - (n - 1) / 2) * W * .86 / (n - 1); b.box(.05, y1 - y0, T, x, (y0 + y1) / 2, D + T / 2, web, { bevel: 0 }); rod(b, [x, y1 + .006, D], [x * .12, y1 + .05, .06], T, .05, web); for (const q of [.28, .72]) b.box(.056, .07, .006, x, y0 + (y1 - y0) * q, D + T + .008, STCH, { bevel: 0 }); } for (const q of [.28, .72]) b.box(W + .02, .05, T, 0, y0 + (y1 - y0) * q, D + T, web, { bevel: 0 }); S2(s => rod(b, [s * W * .43, y0 + (y1 - y0) * .72, D + .02], [s * W * .2, y1, D + .02], .02, .02, web)); }); } for (let i = 0; i < 5; i++) b.torus(.11 + (i % 3) * .03, .018, Math.sin(i * 2.4) * .08, y1 + .06 + i * .012, Math.cos(i * 2.4) * .08, web, { rx: HP + (i % 2 ? .25 : -.2), seg: 9 }); };
/* kind: 0 lidded crates, 1 olive cover, 2 white carton; pack: parachute still in its bag on top */
export function bundle(b, kind = 0, o = {}) {
  const n = o.hon ?? 4, w = 1.18, d = 1.18, h = o.h ?? 1.05; for (const x of [-.45, 0, .45]) b.box(.09, .05, 1.24, x, .025, 0, PLY, { bevel: 0 }); b.box(1.26, .03, 1.26, 0, .065, 0, PLY, { bevel: 0 }); let y = .08; for (let i = 0; i < n; i++) { b.box(1.22 - (i % 2) * .03, .07, 1.22 - (i % 2) * .03, 0, y + .035, 0, HON[i % 2], { bevel: 0 }); y += .07; }
  if (kind === 0) { bx(b, w, h - .12, d, 0, y + (h - .12) / 2, 0, CRT, .03); bx(b, w + .05, .13, d + .05, 0, y + h - .065, 0, LIDB, .025); S2(s => S2(t => b.cyl(.045, .05, s * .4, y + h + .015, t * .4, LIDB, { seg: 8 }))); } else if (kind === 1) b.rbox(w, h, d, 0, y + h / 2, 0, OLV, { r: .1, rough: .95 }); else { bx(b, w - .04, h, d - .04, 0, y + h / 2, 0, flat(0xe9e8e2, .75, 0), .015); for (const k of [0, 1]) b.at(0, 0, 0, k * HP, () => b.box(.7, .2, .005, 0, y + h * .5, d / 2 - .015, flat(0x2f4f7a, .8, 0), { bevel: 0 })); }
  sling(b, w + .05, d + .05, .1, y + h, 5, kind === 1 ? OLV2 : WEB);
  if (o.pack) { b.rbox(.72, .3, .56, 0, y + h + .2, 0, 't', { r: .09, rough: .95 }); for (const x of [-.2, .2]) b.box(.05, .32, .58, x, y + h + .2, 0, WEB, { bevel: 0 }); }
  return y + h;
}
const OLV2 = flat(0x7a8059, .9, 0);
/* aluminium 463L pallet, 2.74 x 2.24 m, boxes under a cargo net */
export function p463(b) {
  bx(b, 2.74, .06, 2.24, 0, .1, 0, ALU, .015); for (const x of [-1, 0, 1]) b.box(.12, .07, 2.2, x, .035, 0, PLY, { bevel: 0 }); S2(s => { for (let i = 0; i < 6; i++) b.torus(.05, .013, -1.15 + i * .46, .13, s * 1.1, ALU, { rx: HP, seg: 6 }); });
  for (const [x, z, w, d, h, c] of [[-.68, -.52, 1.22, 1.0, 1.02, CRT], [.6, -.52, 1.24, 1.0, 1.17, OLV], [-.7, .52, 1.16, 1.02, 1.02, OLV], [.58, .52, 1.28, 1.02, 1.17, flat(0xb79a68, .85, 0)]]) bx(b, w, h, d, x, .13 + h / 2, z, c, .02);
  for (const [x, h] of [[-1.1, 1.16], [-.7, 1.16], [-.3, 1.16], [.15, 1.31], [.6, 1.31], [1.05, 1.31]]) { const p = [[x, .15, 1.08], [x, h - .08, 1.06], [x, h, .95], [x, h, -.95], [x, h - .05, -1.05], [x, .15, -1.08]]; for (let i = 0; i < 5; i++) rod(b, p[i], p[i + 1], .014, .045, WEB); } for (const y of [.45, .85]) { S2(s => b.box(2.56, .045, .014, 0, y, s * 1.075, WEB, { bevel: 0 })); S2(s => b.box(.014, .045, 2.14, s * 1.29, y, 0, WEB, { bevel: 0 })); } S2(s => { for (const z of [-.7, -.2, .3, .8]) rod(b, [s * 1.3, .15, z], [s * 1.24, s > 0 ? 1.25 : 1.1, z], .014, .045, WEB); });
}
/* ribbed canopy on its side, half full of wind: mouth toward -z, lines run to `to` */
export function spilled(b, R, to) {
  const n = 28, m = 9, P = (i, j) => { const a = i / (n * 2) * TAU, t = j / m * HP * 1.08, rib = i % 2 ? 1.035 : .965, r = R * Math.sin(t) * (.94 + .06 * rib) * (i % 2 ? 1.02 : .98), z = R * .82 * Math.cos(t), k = Math.sin(a * 3 + 1.1) * .07 * j / m; let x = Math.cos(a) * r * (1 + k), y = Math.sin(a) * r * .8 + R * .36 + Math.sin(a * 2 + z) * .1; y -= (z / R) * .22 * R; if (y < .05) { y = .03 + .05 * ((i * 7 + j * 3) % 5) / 5; x *= 1.12; } return [x, y, z + Math.max(0, Math.sin(a)) * -.12 * R * j / m]; };
  const s = [[], []]; for (let i = 0; i < n * 2; i++) for (let j = 0; j < m; j++) { const p = P(i, j), q = P(i + 1, j), u = P(i + 1, j + 1), v = P(i, j + 1); s[(i >> 1) % 2].push(...p, ...v, ...u, ...p, ...u, ...q, ...p, ...u, ...v, ...p, ...q, ...u); }
  s.forEach((q, c) => { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(q, 3)); g.computeVertexNormals(); b._add(g, SAGE[c], 0, 0, 0, 1, 1, 1); });
  for (let i = 0; i < n * 2; i += 4) { const p = P(i, m), e = [to[0], to[1] + .5, to[2] + 1.3], w = [(p[0] + e[0]) / 2, Math.max(.06, (p[1] + e[1]) / 2 - .45), (p[2] + e[2]) / 2]; bar(b, p, w, .011, CORD, 3); bar(b, w, e, .011, CORD, 3); } S2(s => bar(b, [to[0], to[1] + .5, to[2] + 1.3], [to[0] + s * .12, to[1], to[2]], .03, WEB, 4));
}
/* Malloy T-150 cargo drone, 2.65 x 2.05 x 0.71 m over the propellers: long tapered body, two motors back to back on each of four arms, a hoop skid along each side; nose +z */
export function t150(b) {
  const D = [0x2b2f33, 0, 0, .15, 0, .5], K = [0x16181a, 0, 0, .3, 0, .5], y = .56, S = f => { f(-1); f(1); };
  b.loft([[-.62, .07, .05], [-.5, .15, .09], [-.3, .19, .105], [.3, .19, .105], [.5, .15, .09], [.62, .07, .05]].map(([z, w, h]) => ({ at: z, pts: [[-w, -h], [w, -h], [w * 1.08, 0], [w * .72, h], [-w * .72, h], [-w * 1.08, 0]] })), 0, y, 0, D, { crease: .4 });
  b.box(.24, .012, .5, 0, y + .108, 0, 't', { bevel: 0 }); S(s => { b.box(.012, .07, .42, s * .2, y - .02, 0, K, { bevel: 0 }); for (let i = 0; i < 5; i++) b.box(.016, .05, .035, s * .202, y - .02, -.16 + i * .08, [0x596066, 0, 0, .3, 0, .5], { bevel: 0 }); }); b.sph(.05, 0, y - .11, .4, K, { seg: 8 }); b.cyl(.01, .16, .08, y + .17, -.42, K, { seg: 5 });
  S(s => S(t => { const X = s * .655, Z = t * .955; b.tube([[s * .1, y, t * .42], [s * .36, y + .01, t * .68], [X, y + .01, Z]], .032, D, { seg: 7 }); b.cyl(.062, .14, X, y + .01, Z, K, { seg: 12 }); b.cyl(.05, .24, X, y + .01, Z, K, { seg: 10 }); S(v => b.at(X, y + .01 + v * .135, Z, s * t * .5 + v * .6, () => { b.box(.74, .012, .055, 0, 0, 0, K, { bevel: 0 }); b.box(.3, .014, .075, 0, 0, 0, K, { bevel: 0 }); })); }));
  S(t => b.tube([[t * .15, y - .07, .33], [t * .24, .2, .345], [t * .285, .06, .34], [t * .3, .02, .28], [t * .3, .02, -.28], [t * .285, .06, -.34], [t * .24, .2, -.345], [t * .15, y - .07, -.33]], .02, K, { seg: 6 }));
}
