// Render assets for the Rust desktop client, built with the browser game's own code.
// Run from the repository root: node tools/export-rust-assets.mjs
// (add `models` to stop after models.bin.gz, or `maps [ids]` to write only the maps: no browser needed)
// Needs esbuild (devDependency) and Playwright with Chromium (for the canvas-painted textures).
// Writes rust/desktop/assets/:
//   models.bin.gz        every unit, building, tree, rock, clutter tuft, pile and prop model,
//                        each with two simplified levels (tools/lods.js)
//   maps/<id>.world.gz   heights, terrain splat, scenery and biome settings per map
//   maps/<id>.mini       minimap colours (N*N RGB), the picture the HUD minimap draws
//   tex/skin.rgba.gz, tex/surf_a.rgba.gz, tex/surf_n.rgba.gz (tex/leaf.rgba.gz: tools/leaf_atlas.py)
import { build } from 'esbuild';
import { mkdir, writeFile, readFile, readdir, stat, unlink } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { execSync } from 'node:child_process';
import { gzipSync, gunzipSync } from 'node:zlib';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const root = new URL('../', import.meta.url), out = new URL('rust/desktop/assets/', root), tmp = tmpdir();
await mkdir(new URL('maps/', out), { recursive: true }); await mkdir(new URL('tex/', out), { recursive: true });
const alias = { 'three/addons': 'three/examples/jsm' };

/* models and maps, in Node */
const geoJs = join(tmp, `fl-rust-geo.${process.pid}.mjs`); // its own: other checkouts may export at the same time
await build({ entryPoints: [new URL('tools/rust-geo-entry.js', root).pathname], bundle: true, platform: 'node', format: 'esm', alias, outfile: geoJs, logLevel: 'warning' });
const geo = await import(geoJs); await unlink(geoJs);
const onlyModels = process.argv[2] === 'models', onlyMaps = process.argv[2] === 'maps';
/* `maps` alone writes all of them, `maps a b c` only those */
const ids = onlyMaps ? process.argv.slice(3) : [], done = (ids.length ? ids : ['']).flatMap(id => geo.exportMaps(id, onlyModels));
for (const m of done) { await writeFile(new URL(`maps/${m.id}.world.gz`, out), m.world); await writeFile(new URL(`maps/${m.id}.mini`, out), m.mini); }
if (!onlyModels) console.log(`${done.length} maps written: ${done.map(m => m.id).join(' ')}`);
if (done.length < ids.length) { console.log(`no such map: ${ids.filter(id => !done.some(m => m.id === id)).join(' ')}`); process.exitCode = 1; }
if (onlyMaps) {
  /* a house whose model isn't packed yet would be missing from the game */
  const b = await readFile(new URL('models.bin.gz', out)), n = b.readUInt32LE(4), packed = []; let at = 8 + n * 12;
  for (let k = 0; k < n; k++) { const len = b.readUInt32LE(8 + k * 12); packed.push(gunzipSync(b.subarray(at, at + len))); at += len; }
  const gone = [...geo.CIV.keys()].filter(id => !packed.some(p => p.includes(id)));
  if (gone.length) { console.log(`run it again with \`models\`, these are not packed: ${gone.join(' ')}`); process.exitCode = 1; }
  process.exit();
}
/* packed models are kept between runs; a change to the packing code starts afresh */
const kept = join(tmp, 'fl-models'), salt = createHash('sha1'); await mkdir(kept, { recursive: true });
for (const f of ['rust-geo-entry.js', 'ao.js', 'lods.js', 'vendor/meshopt_simplifier.js']) salt.update(await readFile(new URL(f, import.meta.url)));
const models = geo.exportModels({ dir: kept, salt: salt.digest('hex') }); await writeFile(new URL('models.bin.gz', out), models.bytes);
for (const f of await readdir(kept)) { const p = join(kept, f); if (Date.now() - (await stat(p)).mtimeMs > 3e8) await unlink(p); }
console.log(`models.bin.gz: ${models.count} models (${models.fresh} new), ${(models.bytes.length / 1e6).toFixed(1)} MB, triangles full/mid/far: ${models.tris.join(' / ')}`);
if (onlyModels) process.exit(0);

/* canvas textures, in headless Chromium */
const texJs = join(tmp, 'fl-rust-tex.js');
await build({ entryPoints: [new URL('tools/rust-tex-entry.js', root).pathname], bundle: true, format: 'iife', alias, outfile: texJs, logLevel: 'warning' });
let pw; try { pw = createRequire(import.meta.url)('playwright'); } catch { pw = createRequire(join(execSync('npm root -g').toString().trim(), 'x'))('playwright'); }
const browser = await pw.chromium.launch(), page = await browser.newPage();
await page.setContent('<html><body></body></html>'); await page.addScriptTag({ content: await readFile(texJs, 'utf8') });
const d = await page.evaluate(() => window.dump()); await browser.close();
const put = async (name, w, h, layers, b64) => {
  const head = Buffer.alloc(12); head.writeUInt32LE(w, 0); head.writeUInt32LE(h, 4); head.writeUInt32LE(layers, 8);
  const body = gzipSync(Buffer.concat([head, Buffer.from(b64, 'base64')]), { level: 9 }); await writeFile(new URL(`tex/${name}.rgba.gz`, out), body);
  console.log(`tex/${name}.rgba.gz ${(body.length / 1e6).toFixed(1)} MB`);
};
await put('skin', d.skin.w, d.skin.h, 1, d.skin.d);
await put('surf_a', d.surf.size, d.surf.size, d.surf.layers, d.surf.a); await put('surf_n', d.surf.size, d.surf.size, d.surf.layers, d.surf.n);
