import { MAPS, buildMap } from '../src/maps.js';
import { writeFileSync, mkdirSync } from 'fs';
import { execSync } from 'child_process';
mkdirSync('.shots', { recursive: true });
for (const def of MAPS) {
  const t = Date.now(), M = buildMap(def), c = M.miniColors(), N = M.N;
  const mark = (x, z, r, col) => { for (let dz = -r; dz <= r; dz++) for (let dx = -r; dx <= r; dx++) { const cx = M.cellC(x) + dx, cz = M.cellC(z) + dz; if (cx < 0 || cz < 0 || cx >= N || cz >= N) continue; const i = (cz * N + cx) * 4; c[i] = col[0]; c[i + 1] = col[1]; c[i + 2] = col[2]; } };
  for (let i = 0; i < N * N; i++) if (M.blk[i] === 2) { c[i * 4] *= .7; c[i * 4 + 1] *= .7; c[i * 4 + 2] *= .7; }
  M.starts.forEach(s => mark(s.x, s.z, 3, [255, 255, 255]));
  M.piles.forEach(s => mark(s.x, s.z, 1, [255, 200, 0]));
  M.derricks.forEach(s => mark(s.x, s.z, 1, [255, 0, 255]));
  const buf = Buffer.alloc(N * N * 3); for (let i = 0; i < N * N; i++) { buf[i * 3] = c[i * 4]; buf[i * 3 + 1] = c[i * 4 + 1]; buf[i * 3 + 2] = c[i * 4 + 2]; }
  writeFileSync(`.shots/${def.id}.ppm`, Buffer.concat([Buffer.from(`P6\n${N} ${N}\n255\n`), buf]));
  let free = 0; for (let i = 0; i < N * N; i++) if (!M.blk[i]) free++;
  console.log(def.id, N, 'ms', Date.now() - t, 'free%', (free / N / N * 100 | 0), 'trees', M.trees.length, 'civ', M.civ.length, 'rocks', M.rocks.length);
}
execSync('cd .shots && convert ' + MAPS.map(m => `\\( ${m.id}.ppm -resize 384x384 \\)`).slice(0, 4).join(' ') + ' +append row1.png && convert ' + MAPS.map(m => `\\( ${m.id}.ppm -resize 384x384 \\)`).slice(4).join(' ') + ' +append row2.png && rm *.ppm');
