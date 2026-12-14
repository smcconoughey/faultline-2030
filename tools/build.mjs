import { build } from 'esbuild';
import { readFileSync, writeFileSync } from 'fs';
const root = new URL('..', import.meta.url).pathname;
export async function bundle(entry = 'src/main.js', out = 'index.html', minify = true) {
  const r = await build({ entryPoints: [root + entry], bundle: true, format: 'esm', write: false, minify, target: 'es2020', external: ['three', 'three/addons/*'], legalComments: 'none' });
  const js = r.outputFiles[0].text.replace(/<\/script/g, '<\\/script');
  const tpl = readFileSync(root + 'src/index.tpl.html', 'utf8');
  writeFileSync(root + out, tpl.replace('/*__BUNDLE__*/', () => js));
  return js.length;
}
if (process.argv[1] === new URL(import.meta.url).pathname) console.log('index.html', await bundle(process.argv[2] || 'src/main.js', process.argv[3] || 'index.html', !process.argv.includes('--dev')), 'bytes of script');
