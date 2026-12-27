// A map from above, with what troops can reach: node tools/mapview.mjs <id> [out.png]
import { mapById, buildMap } from '../src/maps.js';
import { deflateSync, crc32 } from 'node:zlib';
import { writeFileSync } from 'node:fs';
const id = process.argv[2], M = buildMap(mapById(id), { decks: true }), { N, V, HT, blk, X } = M, HALF = N;
if (M.def.id !== id) throw new Error(`no map ${id}`);
const cell = (x, z) => M.cellOf(x, z), ok = i => blk[i] === 0 || blk[i] === 3 || blk[i] === 5;
const flood = from => {
  const seen = new Uint8Array(N * N), q = [from]; seen[from] = 1;
  while (q.length) { const i = q.pop(), cx = i % N; for (const j of [cx ? i - 1 : -1, cx < N - 1 ? i + 1 : -1, i - N, i + N]) if (j >= 0 && j < N * N && !seen[j] && ok(j)) { seen[j] = 1; q.push(j); } }
  return seen;
};
const land = flood(cell(...X.starts[0])), near = (x, z, r = 10) => { for (let a = -r; a <= r; a += 2) for (let b = -r; b <= r; b += 2) if (land[cell(x + a, z + b)]) return true; return false; };
const h = (x, z) => M.getH(x, z).toFixed(1);
X.starts.forEach((s, i) => {
  let bad = 0, n = 0; for (let a = -46; a <= 46; a += 2) for (let b = -46; b <= 46; b += 2) if (Math.hypot(a, b) <= 46) { n++; if (!ok(cell(s[0] + a, s[1] + b))) bad++; }
  console.log(`start ${i} (${s.slice(0, 2).map(Math.round)}) height ${h(...s)} ${near(...s) ? 'connected' : 'CUT OFF'} blocked ground within 46 m: ${(100 * bad / n).toFixed(0)} %`);
});
for (const k of ['piles', 'derricks', 'refineries', 'forts', 'airheads', 'batteries', 'radars', 'hospitals', 'armsworks', 'bunkers', 'banks', 'plateaus', 'basins']) {
  const cut = X[k].filter(p => !near(p[0], p[1], k === 'plateaus' ? 6 : 10));
  console.log(`${k}: ${X[k].length}${cut.length ? `, CUT OFF at ${cut.map(p => `${p[0].toFixed(0)},${p[1].toFixed(0)}`).join(' ')}` : ''}`);
}
for (const r of X.roads) for (let i = 0; i < r.pts.length - 1; i++) {
  const [a, b] = [r.pts[i], r.pts[i + 1]], n = Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 2); let hit = 0;
  for (let j = 0; j <= n; j++) if (blk[cell(a[0] + (b[0] - a[0]) * j / n, a[1] + (b[1] - a[1]) * j / n)] === 2) hit++;
  if (hit > 1) console.log(`road over a cliff between ${a.map(Math.round)} and ${b.map(Math.round)}`);
}
/* the picture: relief, red = nobody passes, blue = water, dark red = cut off */
const Z = N > 260 ? 3 : 4, W = N * Z, px = Buffer.alloc((W * 3 + 1) * W);
let lo = 1e9, hi = -1e9; for (const v of HT) { lo = Math.min(lo, Math.max(v, 0)); hi = Math.max(hi, v); }
const put = (x, y, c) => { if (x >= 0 && y >= 0 && x < W && y < W) { const o = y * (W * 3 + 1) + 1 + x * 3; px[o] = c[0]; px[o + 1] = c[1]; px[o + 2] = c[2]; } };
for (let y = 0; y < W; y++) for (let x = 0; x < W; x++) {
  const cx = Math.floor(x / Z), cz = Math.floor(y / Z), i = cz * N + cx, wx = x / Z * 2 - HALF, wz = y / Z * 2 - HALF, v = M.getH(wx, wz), t = (Math.max(v, 0) - lo) / (hi - lo);
  const s = 1 + (M.getH(wx + 2, wz) - v + M.getH(wx, wz + 2) - v) * .25, road = M.fieldAt(M.fRoad, wx, wz) < 0;
  const plot = M.inFarm(wx, wz);
  let c = blk[i] === 1 ? [50, 90, 170] : blk[i] === 2 ? [190, 70, 50] : !land[i] ? [120, 20, 60] : road ? [90, 90, 90] : plot ? [190, 160, 80] : [80 + 150 * t, 110 + 90 * t, 60 + 60 * t];
  put(x, y, c.map(q => Math.max(0, Math.min(255, q * s))));
}
const dot = (p, r, c) => { const x = Math.round((p[0] + HALF) / 2 * Z), y = Math.round((p[1] + HALF) / 2 * Z), R = Math.round(r / 2 * Z); for (let a = -R; a <= R; a++) for (let b = -R; b <= R; b++) if (a * a + b * b <= R * R) put(x + a, y + b, c); };
X.piles.forEach(p => dot(p, 4, [255, 230, 60])); X.derricks.forEach(p => dot(p, 4, [20, 20, 20])); X.refineries.forEach(p => dot(p, 6, [255, 130, 0])); X.forts.forEach(p => dot(p, 3, [180, 90, 255])); ['airheads', 'batteries', 'radars', 'hospitals', 'armsworks', 'bunkers', 'banks'].forEach(k => X[k].forEach(p => dot(p, 6, [90, 230, 255]))); X.pads.forEach(p => { dot(p, 9, [255, 255, 255]); dot(p, 7, [40, 160, 160]); }); X.starts.forEach(p => dot(p, 6, [255, 255, 255]));
const chunk = (t, d) => { const b = Buffer.concat([Buffer.from(t), d]), o = Buffer.alloc(8); o.writeUInt32BE(d.length); o.writeUInt32BE(crc32(b), 4); return Buffer.concat([o.subarray(0, 4), b, o.subarray(4)]); };
const ih = Buffer.alloc(13); ih.writeUInt32BE(W, 0); ih.writeUInt32BE(W, 4); ih[8] = 8; ih[9] = 2;
const out = process.argv[3] || `${id}.png`;
writeFileSync(out, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', deflateSync(px)), chunk('IEND', Buffer.alloc(0))]));
console.log(`${out}: white bases, yellow supplies, black derricks, orange refineries, violet forts, cyan special sites, red cliffs, dark red cut off; heights ${lo.toFixed(1)} to ${hi.toFixed(1)}`);
