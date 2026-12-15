import { build } from 'esbuild';
import { readFileSync, writeFileSync, readdirSync } from 'fs';
import { fileURLToPath } from 'url';
import { join, resolve, sep } from 'path';
// fileURLToPath, not URL.pathname, so Windows paths (J:\...) and folders with spaces work
const root = join(fileURLToPath(new URL('..', import.meta.url)), sep);
export async function bundle(entry = 'src/main.js', out = 'index.html', minify = true, art = false) {
  const r = await build({ entryPoints: [root + entry], bundle: true, format: 'esm', write: false, minify, target: 'es2020', external: ['three', 'three/addons/*'], legalComments: 'none' });
  const js = r.outputFiles[0].text.replace(/<\/script/g, '<\\/script');
  const tpl = readFileSync(root + 'src/index.tpl.html', 'utf8');
  let html = tpl.replace('/*__BUNDLE__*/', () => js);
  if (art) {
    const m = {}; for (const f of readdirSync(root + 'art')) if (f.endsWith('.jpg')) m[f.slice(0, -4)] = 'data:image/jpeg;base64,' + readFileSync(root + 'art/' + f).toString('base64');
    html = html.replace('/*__ART__*/null', () => JSON.stringify(m));
  }
  html = html.replace('/*__CREDITS__*/null', () => readFileSync(root + 'art/credits.json', 'utf8').replace(/</g, '\\u003c'));
  writeFileSync(root + out, html);
  return js.length;
}
const pos = process.argv.slice(2).filter(a => !a.startsWith('--'));
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) console.log(pos[1] || 'index.html', await bundle(pos[0] || 'src/main.js', pos[1] || 'index.html', !process.argv.includes('--dev'), process.argv.includes('--inline-art')), 'bytes of script');
