/* The map count in README.md and STORE.md, written from the exported catalog.
   Run by export-rust-catalog.mjs; `node tools/map-count.mjs` runs it alone.
   Counts the maps a picker offers: first versions kept only for the campaign
   (`old`) are left out, as in cat::open_maps. */
import { readFile, writeFile } from 'node:fs/promises';

const ONES = ['zero', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve', 'thirteen', 'fourteen', 'fifteen', 'sixteen', 'seventeen', 'eighteen', 'nineteen'];
const TENS = ['', '', 'twenty', 'thirty', 'forty', 'fifty', 'sixty', 'seventy', 'eighty', 'ninety'];
const words = n => n < 20 ? ONES[n] : TENS[Math.floor(n / 10)] + (n % 10 ? `-${ONES[n % 10]}` : '');
const root = new URL('../', import.meta.url);
const { maps } = JSON.parse(await readFile(new URL('rust/data/catalog.json', root), 'utf8'));
const open = maps.filter(m => !m.old), sizes = open.map(m => m.players);
const count = words(open.length), most = Math.max(...sizes), least = Math.min(...sizes);
const NUMBER = `(?:\\d+|(?:${TENS.filter(Boolean).join('|')})(?:-(?:${ONES.slice(1, 10).join('|')}))?|${ONES.join('|')})`;

for (const file of ['README.md', 'STORE.md']) {
  const at = new URL(file, root), was = await readFile(at, 'utf8');
  const now = was
    .replace(new RegExp(`\\b${NUMBER} maps\\b`, 'gi'), m => `${/^[A-Z]/.test(m) ? count[0].toUpperCase() + count.slice(1) : count} maps`)
    .replace(/(maps\*{0,2} for )\d+ to \d+ players/g, `$1${least} to ${most} players`);
  if (now !== was) await writeFile(at, now);
}
const readme = await readFile(new URL('README.md', root), 'utf8');
const missing = [...new Set(open.map(m => m.name))].filter(n => !readme.includes(n));
if (missing.length) { console.error(`README.md does not name these maps: ${missing.join(', ')}`); process.exitCode = 1; }
console.log(`Map count: ${count}, for ${least} to ${most} players`);
