// shared headless page: serves the repo at http://game.test/ and three.js from node_modules
const { chromium } = require('playwright'); const fs = require('fs'), path = require('path');
const root = path.join(__dirname, '..');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.jpg': 'image/jpeg', '.png': 'image/png', '.json': 'application/json' };
exports.open = async (file = 'index.html', vp = { width: 1280, height: 760 }, scale = 1, noLoop = false) => {
  const b = await chromium.launch({ args: ['--no-sandbox', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  const pg = await b.newPage({ viewport: vp, deviceScaleFactor: scale }); const errs = [];
  if (noLoop) await pg.addInitScript(() => { window.__noLoop = true; });
  pg.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') errs.push(m.text().slice(0, 400)); });
  pg.on('pageerror', e => errs.push('PAGEERR ' + e.message + '\n' + (e.stack || '').slice(0, 600)));
  await pg.route('**/*', r => {
    const u = new URL(r.request().url());
    if (u.host === 'cdn.jsdelivr.net') return r.fulfill({ body: fs.readFileSync(path.join(root, 'node_modules/three', u.pathname.replace('/npm/three@0.160.0/', ''))), contentType: 'text/javascript' });
    if (u.host === 'game.test') { const f = path.join(root, decodeURIComponent(u.pathname === '/' ? file : u.pathname)); return fs.existsSync(f) ? r.fulfill({ body: fs.readFileSync(f), contentType: TYPES[path.extname(f)] || 'text/plain' }) : r.fulfill({ status: 404, body: '' }); }
    r.abort();
  });
  await pg.goto('http://game.test/');
  return { b, pg, errs };
};
