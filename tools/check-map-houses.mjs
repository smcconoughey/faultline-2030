// Do the houses the rules know (rust/data/terrain) stand where the pictures of a map show them (rust/desktop/assets/maps)?
// `node tools/check-map-houses.mjs [id...]`: exit code 1 and the places where they differ. Run it after exporting maps.
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const root = new URL('../rust/', import.meta.url), f = (b, o) => b.readFloatLE(o);
const rules = id => {
  const b = readFileSync(new URL(`data/terrain/${id}.bin`, root)), N = b.readUInt32LE(8), out = [];
  let o = 12 + (N + 1) ** 2 * 4 + N * N, n = b.readUInt32LE(o); o += 4;
  while (n--) { const k = b[o], type = b.toString('ascii', o + 1, o + 1 + k); o += 1 + k; out.push({ type, x: f(b, o), z: f(b, o + 4), rot: f(b, o + 8) }); o += 20; }
  return out;
};
const drawn = id => {
  const b = gunzipSync(readFileSync(new URL(`desktop/assets/maps/${id}.world.gz`, root)));
  return [...b.toString('latin1').matchAll(/civ:[a-z]+:([a-z0-9]+):\d:\d|b:civ_(fort)/g)].map(m => { const o = m.index + m[0].length; return { type: m[1] || m[2], x: f(b, o), z: f(b, o + 8), rot: f(b, o + 12) }; });
};

const ids = process.argv.length > 2 ? process.argv.slice(2) : readdirSync(new URL('data/terrain/', root)).filter(n => n.endsWith('.bin')).map(n => n.slice(0, -4));
let bad = 0;
for (const id of ids) {
  if (!existsSync(new URL(`desktop/assets/maps/${id}.world.gz`, root))) { console.log(`${id}: no pictures exported`); bad++; continue; }
  const a = rules(id), b = drawn(id), same = (p, q) => p.type === q.type && Math.hypot(p.x - q.x, p.z - q.z) < .1 && Math.abs(Math.sin(p.rot - q.rot)) < .02;
  const list = (l, o) => l.filter(p => !o.some(q => same(p, q))), text = l => l.slice(0, 6).map(p => `${p.type} ${Math.round(p.x)},${Math.round(p.z)}`).join('; ') + (l.length > 6 ? ' ...' : '');
  const unseen = list(a, b), ghosts = list(b, a);
  if (!unseen.length && !ghosts.length) continue;
  bad++; console.log(`${id}: ${a.length} houses in the rules, ${b.length} drawn`);
  if (unseen.length) console.log(`  invisible walls: ${text(unseen)}`);
  if (ghosts.length) console.log(`  drawn but not there: ${text(ghosts)}`);
}
console.log(bad ? `${bad} of ${ids.length} maps differ: node tools/export-rust-catalog.mjs, then node tools/export-rust-assets.mjs maps` : `${ids.length} maps: every house is drawn where it stands`);
process.exitCode = bad ? 1 : 0;
