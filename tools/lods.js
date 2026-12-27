// Simplified versions of the exported models for the Rust client: two levels
// per part, made by edge collapse (meshoptimizer, vendored in vendor/). They are
// index lists into the part's own vertices, so nothing is stored twice.
import { MeshoptSimplifier } from './vendor/meshopt_simplifier.js';
await MeshoptSimplifier.ready;

/* how much a change of each attribute counts against moving the surface:
   normal, colour, team/camo/emissive mask, metalness, atlas uv */
const WEIGHT = [.15, .15, .15, .3, .3, .3, .3, .15, .15, .1, .6, .6], NA = WEIGHT.length;
const CARD = 2;   /* leaf cards: every one is kept, dropping them would show */
/* So is a flag over 1.2 m long: its two faces lie in one plane, and thinning ate it whole. Its size is in the roughness (flags.js). */
const cloth = v => v[9] === 1 && v[15] < 13 && v.readUInt16LE(18) > 32767 && v.readUInt16LE(20) < (v.readUInt16LE(18) > 49151 ? 16400 : 5250) && (v[17] / 255 - (v[17] < 190 ? .5 : .75)) * 9 > 1.2;

/* how far a model's surface may move at each level, metres: finer on small models */
export function lodErrors(parts) {
  const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
  for (const p of parts) for (let i = 0; i < p.verts.length; i++) for (let k = 0; k < 3; k++) {
    const v = p.verts[i].readInt16LE(k * 2) * p.scale + p.pivot[k]; if (v < lo[k]) lo[k] = v; if (v > hi[k]) hi[k] = v;
  }
  const size = Math.cbrt(hi.reduce((a, h, k) => a * Math.max(h - lo[k], .1), 1)), e = Math.min(.011 * size ** .75, .07);
  return [e, e * 3];
}

/* one part's triangles with the surface moved at most `err` metres */
export function simplify({ verts, scale, idx }, err) {
  const n = verts.length, pos = new Float32Array(n * 3), at = new Float32Array(n * NA), solid = [], cards = [];
  verts.forEach((v, i) => {
    const a = i * NA;
    for (let k = 0; k < 3; k++) { pos[i * 3 + k] = v.readInt16LE(k * 2) * scale; at[a + k] = v.readInt8(6 + k) / 127; at[a + 3 + k] = v[10 + k] / 255; }
    at[a + 6] = v[13] / 255; at[a + 7] = v[14] / 255; at[a + 8] = v[16] / 255; at[a + 9] = v[15] / 255;
    at[a + 10] = v.readUInt16LE(18) / 65535; at[a + 11] = v.readUInt16LE(20) / 65535;
  });
  for (let i = 0; i < idx.length; i += 3) (verts[idx[i]][9] === CARD || cloth(verts[idx[i]]) ? cards : solid).push(idx[i], idx[i + 1], idx[i + 2]);
  if (!solid.length) return idx;
  const [r] = MeshoptSimplifier.simplifyWithAttributes(new Uint32Array(solid), pos, 3, at, NA, WEIGHT, null, 0, err, ['ErrorAbsolute', 'Prune', 'Permissive']);
  return Uint32Array.from([...r, ...cards]);
}

/* ---------- packing (read back in rust/desktop/src/assets3d.rs) ---------- */
function varint(out, d) { while (d > 127) { out.push(d & 127 | 128); d >>>= 7; } out.push(d); }
/* indices as the distance back from the next unseen vertex: mostly small numbers */
function packIdx(out, idx) { let next = 0; for (const i of idx) { const d = next - i; if (d < 0) throw new Error('vertices out of order'); varint(out, d); if (!d) next++; } }
/* vertices by column, each byte as its change from the vertex before */
export function packVerts(verts) {
  const n = verts.length, w = n ? verts[0].length : 0, o = Buffer.alloc(n * w);
  for (let c = 0; c < w; c++) for (let i = 0; i < n; i++) o[c * n + i] = verts[i][c] - (i ? verts[i - 1][c] : 0);
  return o;
}
export function packFull(idx) { const out = []; packIdx(out, idx); return Buffer.from(out); }
/* a simplified level: the part's vertices it uses in order of use, then the triangles on those */
export function packLod(idx) {
  const seen = new Map(), used = [], out = [];
  const local = Array.from(idx, i => { let j = seen.get(i); if (j === undefined) { j = used.length; used.push(i); seen.set(i, j); } return j; });
  varint(out, used.length); let last = 0;
  for (const i of used) { const d = i - last; varint(out, d < 0 ? -d * 2 - 1 : d * 2); last = i; }
  packIdx(out, local); return Buffer.from(out);
}
