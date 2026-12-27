// Node entry for tools/export-rust-assets.mjs: builds every procedural model
// and every map with the browser game's own code and packs them for the
// Rust desktop client (rust/desktop/assets).
import { gzipSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { serialize, deserialize } from 'node:v8';
import { unitModel } from '../src/models_units.js';
import { bldModel } from '../src/models_bld.js';
import { treeGeo, rockGeo, clutterGeo, civModel, pileModel, scrapPile, chuteModel } from '../src/models_world.js';
import { TREES } from '../src/trees.js';
import { U, B } from '../src/data.js';
import { MAPS, BIOMES, buildMap } from '../src/maps.js';
import { mkRng, clamp } from '../src/util.js';
import MEANS from '../tex/manifest.json';
import NAVAL from '../rust/data/naval.json';
import BONUS from '../rust/data/bonus.json';
import AIRSHIPS from '../rust/data/airships.json';
import { bridgeModel } from '../src/bridge.js';
import { CITY_PROPS } from '../src/models_city.js';
import { CANAL_PROPS } from '../src/models_canal.js';
import AUTO from '../rust/data/autonomous.json';
import { airshipModel } from '../src/units/airships.js';
import { autoUnit, autoBuilding } from '../src/units/autonomous.js';
import { shipModel } from '../src/units/naval.js';
import { navalYardModel } from '../src/units/ports.js';
import { personModel, NPEOPLE, crewModel, CREWS } from '../src/units/people.js';
import { POWERS, powersModel } from '../src/units/powers_models.js';
import { birdModel, BIRDKINDS } from '../src/units/wildlife.js';
import { slim, bakeAO } from './ao.js';
import { lodErrors, simplify, packVerts, packFull, packLod } from './lods.js';
import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

/* plain coloured solids merged into one geometry: [geometry, hex, x, y, z, rotY] */
function solid(list) {
  const gs = list.map(([g, hex, x = 0, y = 0, z = 0, ry = 0]) => {
    g = g.index ? g.toNonIndexed() : g; g.deleteAttribute('uv');
    const c = new THREE.Color(hex), n = g.attributes.position.count, col = new Float32Array(n * 3);
    for (let i = 0; i < n; i++) { col[i * 3] = c.r; col[i * 3 + 1] = c.g; col[i * 3 + 2] = c.b; }
    g.setAttribute('color', new THREE.BufferAttribute(col, 3));
    g.applyMatrix4(new THREE.Matrix4().makeRotationY(ry).setPosition(x, y, z)); return g;
  });
  return mergeGeometries(gs);
}
/* supply crate (crateModel in render.js): box, straps, marker, and a parachute part */
function crateModel() {
  const body = solid([[new THREE.BoxGeometry(1.5, 1.1, 1.5), 0x5d6b3b, 0, .55], [new THREE.BoxGeometry(1.56, 1.16, .16), 0x2a2a22, 0, .55], [new THREE.BoxGeometry(1.56, 1.16, .16), 0x2a2a22, 0, .55, 0, Math.PI / 2], [new THREE.BoxGeometry(.7, .04, .7), 0xffd040, 0, 1.13]]);
  const lines = []; for (let i = 0; i < 6; i++) { const a = i / 6 * Math.PI * 2, L = new THREE.CylinderGeometry(.025, .025, 1, 4); const dx = Math.cos(a) * 2.4, dz = Math.sin(a) * 2.4, dy = 4.5, len = Math.hypot(dx, dy, dz); L.translate(0, .5, 0); L.scale(1, len, 1); L.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), new THREE.Vector3(dx, dy, dz).normalize())); L.translate(0, 1.1, 0); lines.push([L, 0x222222]); }
  const dome = new THREE.SphereGeometry(3, 14, 6, 0, Math.PI * 2, 0, Math.PI / 2.6); dome.translate(0, 4.2, 0);
  const back = dome.clone(); back.index.array.reverse(); const bn = back.attributes.normal; for (let i = 0; i < bn.count; i++) bn.setXYZ(i, -bn.getX(i), -bn.getY(i), -bn.getZ(i));
  const chute = solid([[dome, 0xe9e2cf], [back, 0xe9e2cf], ...lines]);
  return { parts: [{ name: 'body', geo: body }, { name: 'chute', geo: chute }] };
}
/* rally flag (rallyM in render.js) */
function rallyModel() {
  const pole = solid([[new THREE.CylinderGeometry(.06, .06, 3.4, 5), 0xdddddd, 0, 1.7]]);
  const fl = new THREE.BoxGeometry(1.4, .8, .04); fl.translate(.7, 0, 0);
  return { parts: [{ name: 'pole', geo: pole }, { name: 'flag', pivot: [0, 3.0, 0], geo: solid([[fl, 0xffd040]]) }] };
}

/* bonus buildings (rust/data/bonus.json), deployed by Outpost supply crates; footprint 2*size m square */
const box = (w, h, d) => new THREE.BoxGeometry(w, h, d), cyl = (rt, rb, h, n = 10) => new THREE.CylinderGeometry(rt, rb, h, n);
const OLIVE = 0x5d6b3b, DARK = 0x2a2a22, TARP = 0x6f7552, CANVAS = 0xd9d2bd, STEELG = 0x7d8489, PAD = 0x77736a, SAND = 0xb59f74;
function slab(s) { return [box(s * 2 - .4, .3, s * 2 - .4), PAD, 0, .15]; }
function bonusModel(id, size) {
  const L = [slab(size)];
  if (id === 'bonus_cache') {
    for (const [x, z] of [[-1.3, -1.1], [1.2, -1.2], [-1.1, 1.3], [1.3, 1.1]]) {
      L.push([box(1.9, .18, 1.9), 0x8a6a44, x, .4, z], [box(1.7, 1.2, 1.7), OLIVE, x, 1.1, z], [box(1.74, .12, 1.74), DARK, x, 1.2, z], [box(.8, .04, .8), 0xffd040, x, 1.72, z]);
    }
    L.push([box(1.4, .9, 1.4), 0x2f5d3a, 0, .75, 0], [box(.5, .05, .5), 0x6fd36f, 0, 1.22, 0]);
  } else if (id === 'bonus_hospital') {
    const tent = (x, z, ry) => { const t = cyl(.01, 2.1, 2.3, 4); t.rotateY(Math.PI / 4); t.scale(1.4, 1, 1); L.push([t, CANVAS, x, 1.45, z, ry], [box(3.6, .5, 2.6), CANVAS, x, .55, z, ry], [box(1.2, .06, .36), 0xd23a32, x, 2.0, z + (ry ? 0 : 1.36), ry], [box(.36, .06, 1.2), 0xd23a32, x, 2.0, z + (ry ? 0 : 1.36), ry]); };
    tent(-1.6, -1.2, 0); tent(1.7, 1.4, Math.PI / 2);
    L.push([box(1.4, 1.0, .9), OLIVE, -2.4, .8, 2.6], [cyl(.1, .1, 2.6, 6), STEELG, 2.8, 1.6, -2.8], [box(.9, .6, .04), 0xffffff, 3.25, 2.6, -2.8], [box(.6, .06, .045), 0xd23a32, 3.25, 2.6, -2.8], [box(.06, .45, .05), 0xd23a32, 3.25, 2.6, -2.8]);
  } else if (id === 'bonus_radar') {
    L.push([box(4.4, .5, 1.9), DARK, 0, .7], [box(3.2, 1.4, 1.8), OLIVE, -.4, 1.6], [cyl(.18, .26, 4.6, 8), STEELG, 1.2, 2.9]);
    const dish = cyl(1.5, 1.5, .12, 16); dish.rotateX(Math.PI / 2.4); L.push([dish, 0xd8d8d0, 1.2, 5.4, .2], [box(3.4, .25, .25), STEELG, 1.2, 5.2], [box(.15, .15, .9), 0xff3030, 1.2, 5.95, .1]);
    for (const [x, z] of [[-2.3, -1.3], [2.3, -1.3], [-2.3, 1.3], [2.3, 1.3]]) L.push([box(.2, .7, .2), DARK, x, .35, z]);
  } else if (id === 'bonus_armory') {
    for (let i = 0; i < 14; i++) { const a = i / 14 * Math.PI * 2; if (i === 3) continue; L.push([box(1.2, .55, .6), SAND, Math.cos(a) * 2.5, .58, Math.sin(a) * 2.5, -a + Math.PI / 2], [box(1.1, .5, .55), SAND, Math.cos(a + .2) * 2.5, 1.05, Math.sin(a + .2) * 2.5, -a + Math.PI / 2]); }
    for (const [x, z, h] of [[-.8, -.6, 3], [.7, -.7, 2], [-.6, .8, 2], [.8, .7, 3]]) for (let k = 0; k < h; k++) L.push([box(1.1, .45, .7), k % 2 ? 0x4c5a30 : OLIVE, x, .55 + k * .47, z, k * .2], [box(.3, .05, .2), 0xffd040, x + .3, .55 + k * .47 + .2, z - .36, k * .2]);
    L.push([box(2.6, .08, 2.6), TARP, 0, 2.15], [cyl(.06, .06, 2, 5), STEELG, -1.25, 1.1, -1.25], [cyl(.06, .06, 2, 5), STEELG, 1.25, 1.1, 1.25], [cyl(.06, .06, 2, 5), STEELG, -1.25, 1.1, 1.25], [cyl(.06, .06, 2, 5), STEELG, 1.25, 1.1, -1.25]);
  } else if (id === 'bonus_uplink') {
    L.push([box(3.2, 1.6, 2.0), 0x8f979e, -1.0, 1.1, -1.2], [box(.5, .5, .04), 0x30363c, -1.4, 1.2, -.19], [cyl(.12, .2, 1.6, 8), STEELG, 1.3, 1.1, 1.0]);
    const dish = new THREE.SphereGeometry(1.5, 16, 6, 0, Math.PI * 2, 0, Math.PI / 3.2); dish.rotateX(-Math.PI / 2.6);
    const back = dish.clone(); back.index.array.reverse(); const bn = back.attributes.normal; for (let i = 0; i < bn.count; i++) bn.setXYZ(i, -bn.getX(i), -bn.getY(i), -bn.getZ(i));
    L.push([dish, 0xe6e4dc, 1.3, 2.4, .6], [back, 0xc8c6be, 1.3, 2.4, .6], [cyl(.05, .05, 1.3, 5), STEELG, 1.3, 2.6, 1.4], [cyl(.12, .12, .3, 8), DARK, 1.3, 3.0, 1.9]);
    L.push([cyl(.05, .05, 3.6, 5), STEELG, -2.4, 2.1, 1.8], [box(.5, .5, .5), 0xff3030, -2.4, 4.0, 1.8]);
  }
  return { parts: [{ name: 'body', geo: solid(L) }] };
}
class W {
  constructor() { this.bufs = []; }
  u8(v) { const b = Buffer.alloc(1); b.writeUInt8(v); this.bufs.push(b); }
  u16(v) { const b = Buffer.alloc(2); b.writeUInt16LE(v); this.bufs.push(b); }
  i16(v) { const b = Buffer.alloc(2); b.writeInt16LE(v); this.bufs.push(b); }
  u32(v) { const b = Buffer.alloc(4); b.writeUInt32LE(v); this.bufs.push(b); }
  f32(v) { const b = Buffer.alloc(4); b.writeFloatLE(v); this.bufs.push(b); }
  str(s) { const b = Buffer.from(s, 'utf8'); this.u32(b.length); this.bufs.push(b); }
  raw(b) { this.bufs.push(Buffer.from(b.buffer ? b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) : b)); }
  out() { return Buffer.concat(this.bufs); }
}

const CLUTTER = {
  desert: [['dry', 0xa89a68, .3]], temperate: [['grass', 0x7aa84a, .65], ['weed', 0x86b050, .35]], winter: [['dry', 0x9a9a8a, .25]],
  tropical: [['grass', 0x5aa844, .55], ['fern', 0x4a9a40, .45]], steppe: [['grass', 0xb4aa60, .6], ['dry', 0xa09060, .4]],
};

/* one geometry part as indexed, quantised vertices (24 bytes each) */
function part(name, pivot, parent, geo, kindOf) {
  const P = geo.attributes.position, Nm = geo.attributes.normal, C = geo.attributes.color, M = geo.attributes.aMat, R = geo.attributes.aRough, UV = geo.attributes.uv;
  let mx = 1e-3; for (let i = 0; i < P.count; i++) mx = Math.max(mx, Math.abs(P.getX(i)), Math.abs(P.getY(i)), Math.abs(P.getZ(i)));
  const scale = mx / 32000, map = new Map(), verts = [], idx = new Uint32Array(geo.index ? geo.index.count : P.count);
  const vi = i => {
    const b = Buffer.alloc(24), q = v => Math.max(-32767, Math.min(32767, Math.round(v / scale)));
    b.writeInt16LE(q(P.getX(i)), 0); b.writeInt16LE(q(P.getY(i)), 2); b.writeInt16LE(q(P.getZ(i)), 4);
    const nx = Nm ? Nm.getX(i) : 0, ny = Nm ? Nm.getY(i) : 1, nz = Nm ? Nm.getZ(i) : 0;
    b.writeInt8(Math.round(nx * 127), 6); b.writeInt8(Math.round(ny * 127), 7); b.writeInt8(Math.round(nz * 127), 8);
    const kind = kindOf(i); b[9] = kind;
    const c8 = v => Math.round(clamp(v, 0, 1) * 255);
    /* vertex colours are linear in three.js; store them sRGB-encoded so dark paint keeps its precision */
    const enc = v => { v = clamp(v, 0, 1); return v <= .0031308 ? v * 12.92 : 1.055 * Math.pow(v, 1 / 2.4) - .055; };
    b[10] = c8(enc(C ? C.getX(i) : 1)); b[11] = c8(enc(C ? C.getY(i) : 1)); b[12] = c8(enc(C ? C.getZ(i) : 1));
    let u = 0, v = 0;
    if (kind === 2) { u = M.getX(i); v = M.getY(i); b[13] = 0; b[14] = 0; }
    else { b[13] = c8(M ? M.getX(i) : 0); b[14] = c8(M ? M.getY(i) : 0); if (kind === 1) { u = UV.getX(i); v = UV.getY(i); } }
    b[15] = c8(M ? M.getZ(i) : 0); b[16] = c8(M ? Math.min(1, M.getW(i)) : 0); b[17] = c8(R ? R.getX(i) : .7);
    b.writeUInt16LE(Math.round(clamp(u, 0, 1) * 65535), 18); b.writeUInt16LE(Math.round(clamp(v, 0, 1) * 65535), 20);
    const key = b.toString('latin1'); let j = map.get(key); if (j === undefined) { j = verts.length; verts.push(b); map.set(key, j); } return j;
  };
  for (let k = 0; k < idx.length; k++) idx[k] = vi(geo.index ? geo.index.getX(k) : k);
  return { name, pivot, parent, scale, verts, idx };
}
/* a part and its two simplified levels */
function writePart(w, p, errs) {
  w.str(p.name); for (const v of p.pivot) w.f32(v); w.i16(p.parent); w.f32(p.scale);
  w.u32(p.verts.length); w.raw(packVerts(p.verts));
  w.u32(p.idx.length); w.raw(packFull(p.idx));
  const tris = [p.idx.length / 3];
  for (const e of errs) { const l = simplify(p, e); w.u32(l.length); w.raw(packLod(l)); tris.push(l.length / 3); }
  return tris;
}
/* vertex kind: 0 plain, 1 skin atlas uv, 2 leaf card (uv in aMat.xy), 3 + s building surface s */
const kindModel = geo => i => { const uv = geo.attributes.uv; if (!uv) return 0; const x = uv.getX(i), y = uv.getY(i); return x > -.5 ? 1 : y >= 0 ? 3 + Math.round(y) : 0; };
const kindTree = geo => i => (geo.attributes.aMat.getZ(i) > .5 ? 2 : 0);

/* fingerprint of a model as built, before shade and detail levels */
function stamp(salt, [id, meta, parts, kind, ao]) {
  const h = createHash('sha1').update(JSON.stringify([salt, id, meta, kind === kindTree, ao && ao[1], parts.map(p => p.slice(0, 3))]));
  const add = a => { if (!a) return; a = a.data?.array || a.array; h.update(new Uint8Array(a.buffer, a.byteOffset, a.byteLength)); };
  for (const p of parts) { for (const k of Object.keys(p[3].attributes).sort()) { h.update(k); add(p[3].attributes[k]); } add(p[3].index); }
  return h.digest('hex');
}
/* cache: { dir, salt }, packed models kept from the last export */
export function exportModels(cache) {
  const list = [], partsOf = m => m.parts.map(p => [p.name, p.pivot || [0, 0, 0], p.parent, p.geo]);
  const model = (id, m, ao) => list.push([id, m.meta || {}, partsOf(m), kindModel, ao && [m, ao]]);
  const geo = (id, g, kind) => list.push([id, {}, [['body', [0, 0, 0], null, g]], kind]);
  for (const [id, d] of Object.entries(U)) model('u:' + id, unitModel(d));
  for (const [id, d] of Object.entries(B)) model('b:' + id, bldModel(d));
  /* the Rust game's navy (rust/data/naval.json): ships and a naval yard per faction */
  for (const [id, d] of Object.entries(NAVAL.units)) model('u:' + id, shipModel({ ...d, id }));
  /* airships (rust/data/airships.json): Atlant-B bombardment airship, spy balloon */
  for (const [id, d] of Object.entries(AIRSHIPS.units)) model('u:' + id, airshipModel({ ...d, id }));
  /* the crewless force (rust/data/autonomous.json) */
  for (const [id, d] of Object.entries(AUTO.units)) { const m = autoUnit({ ...(d.base ? AUTO.units[d.base] : {}), ...d, id }); model('u:' + id, slim(m, m.meta.rig ? .0007 : .0016), d.naval ? { eps: .024, edge: .2 } : { ground: !d.fly }); }
  for (const [id, d] of Object.entries(AUTO.buildings)) model('b:' + id, slim(autoBuilding({ ...d, id }), .004), { ground: 1 });
  for (const f of Object.keys(NAVAL.names)) model(`b:${f}_navalyard`, navalYardModel({ id: `${f}_navalyard`, f, size: NAVAL.building.size }));
  for (const t of Object.keys(TREES)) geo('tree:' + t, treeGeo(t), kindTree);
  for (let v = 0; v < 3; v++) geo('rock:' + v, rockGeo(v), kindModel);
  for (const L of Object.values(CLUTTER)) for (const [k, hex] of L) geo('clutter:' + k + ':' + hex.toString(16), clutterGeo(k, hex), kindTree);
  for (const [id, d] of Object.entries(BONUS.buildings)) model('b:' + id, bonusModel(id, d.size));
  for (let k = 0; k < NPEOPLE; k++) model('civ:person' + k, personModel(k));
  /* the people who run a base, two of each nation */
  for (const f of Object.keys(CREWS)) for (let k = 0; k < 2; k++) model(`crew:${f}${k}`, crewModel(f, k));
  for (const k of BIRDKINDS) model('life:' + k, birdModel(k));
  model('prop:bridge', bridgeModel());
  for (const [k, make] of Object.entries({ ...CITY_PROPS, ...CANAL_PROPS })) model('prop:' + k, make());
  model('pile', pileModel()); model('scrap', scrapPile()); model('chute', chuteModel()); model('crate', crateModel()); model('rally', rallyModel());
  /* civilian buildings used by the maps (exportMaps runs first and lists them), each with its grey foundation slab */
  for (const [id, [style, type, v, snow, cw, cd]] of CIV) {
    const m = civModel(style, type, cw, cd, v, snow), slab = solid([[new THREE.BoxGeometry(cw - .6, 3, cd - .6), 0x77736a, 0, -1.4]]);
    model(id, { meta: m.meta, parts: [...m.parts, { name: 'found', geo: slab }] });
  }
  /* aircraft and weapons of the commander powers */
  for (const k of Object.keys(POWERS)) model('pw:' + k, powersModel(k));
  /* packed as a few separate gzip streams of whole models, so the game can unpack them side by side */
  const tris = [0, 0, 0], done = []; let fresh = 0;
  for (const row of list) {
    const [id, meta, , kind, ao] = row, file = cache && `${cache.dir}/${stamp(cache.salt, row)}`; let d;
    if (file) try { d = deserialize(readFileSync(file)); } catch { /* not kept yet */ }
    if (!d) {
      const parts = ao ? partsOf(bakeAO(...ao)) : row[2], names = parts.map(p => p[0]); fresh++;
      const built = parts.map(([name, pivot, parent, g]) => part(name, pivot, parent ? names.indexOf(parent) : -1, g, kind(g))), errs = lodErrors(built);
      const m = new W(), n = [0, 0, 0];
      m.str(id); m.str(JSON.stringify(meta)); m.u16(parts.length); for (const e of errs) m.f32(e);
      for (const p of built) writePart(m, p, errs).forEach((t, k) => { n[k] += t; });
      d = { data: m.out(), verts: built.reduce((a, p) => a + p.verts.length, 0), n };
      if (file) writeFileSync(file, serialize(d));
    }
    d.n.forEach((t, k) => { tris[k] += t; }); done.push({ data: Buffer.from(d.data), verts: d.verts, idx: 3 * (d.n[0] + d.n[1] + d.n[2]) });
  }
  const CHUNKS = 4, total = done.reduce((a, d) => a + d.data.length, 0), chunks = Array.from({ length: CHUNKS }, () => []); let at = 0;
  for (const d of done) { chunks[Math.min(CHUNKS - 1, Math.floor(at / total * CHUNKS))].push(d); at += d.data.length; }
  const w = new W(), gz = chunks.map(c => gzipSync(Buffer.concat(c.map(d => d.data)), { level: 9 }));
  w.raw(Buffer.from('FLM2')); w.u32(CHUNKS);
  chunks.forEach((c, k) => { w.u32(gz[k].length); w.u32(c.reduce((a, d) => a + d.verts, 0)); w.u32(c.reduce((a, d) => a + d.idx, 0)); });
  for (const g of gz) w.raw(g);
  return { bytes: w.out(), count: list.length, fresh, tris };
}

export const CIV = new Map();
/* model of a civilian building, noting it and its ruin for exportModels */
function civId(c, bio) {
  const v = c.type === 'fort' ? 1 : c.seed % 4, snow = !!bio.ice, ruin = `civ:${bio.civ}:ruin:${v}:${+snow}`; let id = 'b:civ_fort';
  if (c.type !== 'fort') { id = `civ:${bio.civ}:${c.type}:${v}:${+snow}`; if (!CIV.has(id)) CIV.set(id, [bio.civ, c.type, v, snow, c.w, c.d]); }
  /* what it leaves when destroyed (R.civRuin) */
  if (!CIV.has(ruin)) CIV.set(ruin, [bio.civ, 'ruin', v, snow, c.w, c.d]);
  return id;
}
/* houses: only note which buildings the maps use */
export function exportMaps(only = '', houses = false) {
  const out = [];
  for (const def of MAPS.filter(m => !only || m.id === only)) {
    const M = buildMap(def, { decks: true }), bio = M.bio, N = M.N, V = M.V, HALF = M.HALF, w = new W();
    if (houses) { for (const c of M.civ) civId(c, bio); continue; }
    const tx = bio.tex, lids = [tx.base, tx.alt, tx.rock, tx.grass, 'asphalt_02', 'concrete_floor_worn_001'], lcol = [bio.base, bio.alt, bio.rock, bio.grass, bio.road, bio.pad];
    const means = lids.map(id => MEANS[id] || [.5, .5, .5]);
    const trees = [...new Set(M.trees.map(t => t.type))];
    const cl = CLUTTER[def.biome] || [['grass', 0x7aa84a, 1]];
    const info = { id: def.id, biome: def.biome, sea: !!(def.sea || def.ocean), N, V, HALF, bio, layers: lids, layerColors: lcol, layerMeans: means, trees, clutter: cl.map(c => c[0] + ':' + c[1].toString(16)), ...(M.lots.length && { lots: M.lots.map(l => [l.type, +l.x.toFixed(2), +l.z.toFixed(2), +l.rot.toFixed(4), l.w, l.d]) }) };
    w.raw(Buffer.from('FLW1')); w.str(JSON.stringify(info));
    const ht = new Int16Array(V * V); for (let i = 0; i < V * V; i++) ht[i] = Math.round(clamp(M.HT[i], -300, 300) * 100); w.raw(ht);
    const sp = M.buildSplat(); w.u32(sp.SP); w.raw(sp.data);
    w.u32(M.trees.length); for (const t of M.trees) { w.u8(trees.indexOf(t.type)); for (const v of [t.x, t.y, t.z, t.s, t.rot]) w.f32(v); }
    w.u32(M.rocks.length); for (const r of M.rocks) for (const v of [r.x, r.y, r.z, r.s, r.rot]) w.f32(v);
    /* ground clutter, the same clumps the browser plants on medium quality */
    const cr = mkRng((def.seed || 1) * 7 + 3), SP = sp.SP, dens = cl.reduce((a, c) => a + c[2], 0), lists = cl.map(() => []);
    const at = (x, z) => { if (M.inFarm(x, z, .5)) return false; const px = clamp(Math.floor((x + HALF) / (HALF * 2) * SP), 0, SP - 1), pz = clamp(Math.floor((z + HALF) / (HALF * 2) * SP), 0, SP - 1), i = (pz * SP + px) * 4; return sp.data[i] < 150 && sp.data[i + 1] < 50 && sp.data[i + 2] < 60 && sp.data[i + 3] < 40; };
    for (let c = 0, nc = Math.round(HALF * HALF * .05 * dens); c < nc; c++) {
      const cx = cr.range(-HALF + 6, HALF - 6), cz = cr.range(-HALF + 6, HALF - 6); if (!at(cx, cz)) continue;
      let k = 0, pick = cr() * dens; while (k < cl.length - 1 && (pick -= cl[k][2]) > 0) k++;
      for (let j = 0, nj = 4 + Math.floor(cr() * 7); j < nj; j++) { const x = cx + cr.range(-3.2, 3.2), z = cz + cr.range(-3.2, 3.2), y = M.getH(x, z); if (y > .45 && at(x, z)) lists[k].push([x, y, z, cr.range(.9, 1.9), cr() * 6.2832]); }
    }
    w.u32(lists.length); for (const L of lists) { w.u32(L.length); for (const c of L) for (const v of c) w.f32(v); }
    /* civilian buildings: model id and placement (the browser draws them at y - .15, turned by -rot) */
    w.u32(M.civ.length);
    for (const c of M.civ) {
      w.str(civId(c, bio)); for (const v of [c.x, c.y, c.z, c.rot, c.w, c.d]) w.f32(v);
    }
    /* bridge spans: straight runs of deck, end to end and width */
    const spans = []; for (const b of M.bridges || []) for (let i = 1; i < b.pts.length; i++) spans.push([...b.pts[i - 1], ...b.pts[i], b.w]);
    w.u32(spans.length); for (const sp of spans) for (const v of sp) w.f32(v);
    /* minimap colours */
    const rgba = M.miniColors(), mini = Buffer.alloc(N * N * 3);
    for (let i = 0; i < N * N; i++) { mini[i * 3] = rgba[i * 4]; mini[i * 3 + 1] = rgba[i * 4 + 1]; mini[i * 3 + 2] = rgba[i * 4 + 2]; }
    out.push({ id: def.id, world: gzipSync(w.out(), { level: 9 }), mini });
  }
  return out;
}
