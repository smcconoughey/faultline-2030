/* Flags on poles, aerials and ensign staffs, and flags painted on hulls. The picture comes from the skin atlas; the shader ripples
   the cloth, reading its width and side from the roughness channel (.5 and up: front, .75 and up: back). */
import * as THREE from 'three';
import { flagUV } from '../skins.js';
import { FLAGS } from '../flagart.js';
import { deckhand } from './people.js';
import { HP } from '../util.js';

const NAT = { coalition: 'usa', uk: 'uk', meridian: 'china', russia: 'russia', korea: 'korea', ashfall: 'ashfall' }, SEA = { uk: 'rn', russia: 'vmf' };
export const nation = (f, sea) => (sea && SEA[f]) || NAT[f];
export const aspect = n => FLAGS[n][1];
const DYE = 0xc4c4c2;

function sheet(b, n, at, quads, rough, metal) {
  const pos = [], nor = [], uv = [];
  for (const [ps, ts, nn] of quads) for (const i of [0, 1, 2, 0, 2, 3]) { pos.push(...ps[i]); nor.push(...nn); uv.push(...flagUV(n, ...ts[i])); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(nor, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2));
  b._add(g, [DYE, 0, 0, metal, 0, rough], ...at, 1, 1, 1, { uv: 1 });
}
/* cloth hung from (x, y, z), w long, streaming along `dir` in the ground plane (radians from +z toward +x) */
export function cloth(b, n, x, y, z, w, dir = Math.PI) {
  const h = w / aspect(n), fx = Math.sin(dir), fz = Math.cos(dir), k = w > .8 ? 9 : 6, F = [], B = [], D = [-fz, 0, fx], q = Math.min(2.2, w) / 9;
  const p = (t, v) => [fx * w * t, -h * v - w * .1 * t * t, fz * w * t];
  for (let i = 0; i < k; i++) { const s = i / k, e = (i + 1) / k; F.push([[p(s, 1), p(e, 1), p(e, 0), p(s, 0)], [[s, 0], [e, 0], [e, 1], [s, 1]], D]); B.push([[p(s, 0), p(e, 0), p(e, 1), p(s, 1)], [[s, 1], [e, 1], [e, 0], [s, 0]], [-D[0], 0, -D[2]]]); }
  sheet(b, n, [x, y, z], F, .5 + q, 0); sheet(b, n, [x, y, z], B, .75 + q, 0);
}
/* painted flag: corner nearest the hoist at the top, u along the fly, v up; both are unit vectors */
export function decal(b, n, x, y, z, w, u, v) {
  const h = w / aspect(n), N = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], p = (s, t) => u.map((q, i) => q * w * s - v[i] * h * t);
  sheet(b, n, [x, y, z], [[[p(0, 1), p(1, 1), p(1, 0), p(0, 0)], [[0, 0], [1, 0], [1, 1], [0, 1]], N]], .6, .2);
}
/* team pennant, tapering to the fly */
export function pennant(b, x, y, z, w, dir = Math.PI, h = w * .42) {
  const fx = Math.sin(dir), fz = Math.cos(dir), k = 5, F = [], B = [], D = [-fz, 0, fx], q = Math.min(2.2, w) / 9, p = (t, v) => { const c = h * (1 - .72 * t); return [fx * w * t, -(h - c) / 2 - c * v - w * .08 * t * t, fz * w * t]; };
  for (let i = 0; i < k; i++) { const s = i / k, e = (i + 1) / k; F.push([[p(s, 1), p(e, 1), p(e, 0), p(s, 0)], [[s, 0], [e, 0], [e, 1], [s, 1]], D]); B.push([[p(s, 0), p(e, 0), p(e, 1), p(s, 1)], [[s, 1], [e, 1], [e, 0], [s, 0]], [-D[0], 0, -D[2]]]); }
  sheet(b, 'team', [x, y, z], F, .5 + q, 0); sheet(b, 'team', [x, y, z], B, .75 + q, 0);
}
/* pole, aerial or ensign staff: the national flag at its head and the team pennant under it */
export function staff(b, n, x, y, z, h, w, o = {}) {
  const r = o.r || .012, d = o.dir ?? Math.PI, sag = r * .5; b.cyl(r, h, x, y + h / 2, z, o.col || 'm', { seg: o.seg || 5, rt: .7 }); if (o.ball) b.sph(r * 1.9, x, y + h + r, z, o.col || 'm', { seg: 6 });
  const top = y + h - sag; if (n) cloth(b, n, x, y + h - sag, z, w, d); if (o.team !== false) pennant(b, x, n ? top - w / aspect(n) * 1.06 : top, z, w * (n ? .72 : .9), d);
}
/* What troops can take. The client leaves out 'flag' and 'side' while nobody holds the place, and 'crew' and 'flame' unless it pays. */
export const held = (b, name, draw, pivot = [0, .2, 0]) => { const was = b.cur; b.part(name, pivot); draw(); b.part(was); };
/* its flagstaff, bare without a holder; the client puts the holder's nation in place of this one */
export function mast(b, x, y, z, h, w) {
  b.box(.44, .18, .44, x, y + .09, z, 0x8b887d); staff(b, null, x, y, z, h, 0, { r: .065, seg: 8, ball: 1, col: 's', team: false });
  held(b, 'flag', () => { cloth(b, 'usa', x, y + h - .05, z, w, HP); pennant(b, x, y + h - .05 - w / aspect('usa') * 1.08, z, w * .72, HP); }, [x, .2, z]);
}
/* two people at work there: [x, z, way they face] */
export const crew = (b, y, ...at) => held(b, 'crew', () => at.forEach(([x, z, ry], i) => deckhand(b, x, y, z, i ? 0x6b6a4d : 0x5c6650, i ? 0xd8d4c8 : 0xe0a030, { scale: .62, ry, pose: i * 2 })));
