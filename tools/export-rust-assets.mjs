// Render-only map data for the Rust desktop client, from the JS map builder.
// Run from the repository root: node tools/export-rust-assets.mjs
// Writes rust/desktop/assets/maps/<id>.mini: the minimap colours (N*N RGB),
// the same picture `M.miniColors()` draws in the browser HUD and setup screen.
import { mkdir, writeFile } from 'node:fs/promises';
import { MAPS, buildMap } from '../src/maps.js';

const dir = new URL('../rust/desktop/assets/maps/', import.meta.url);
await mkdir(dir, { recursive: true });
for (const def of MAPS) {
  const M = buildMap(def), rgba = M.miniColors(), N = M.N, rgb = Buffer.alloc(N * N * 3);
  for (let i = 0; i < N * N; i++) { rgb[i * 3] = rgba[i * 4]; rgb[i * 3 + 1] = rgba[i * 4 + 1]; rgb[i * 3 + 2] = rgba[i * 4 + 2]; }
  await writeFile(new URL(`${def.id}.mini`, dir), rgb);
}
console.log(`Wrote minimap colours for ${MAPS.length} maps`);
