// Renders model portraits (the browser's R.cameo fallback) for every unit and
// building slot that has no photo in art/, into rust/desktop/assets/portraits/.
// usage: node tools/portraits.cjs [ids...]   (default: all missing)
const { open } = require('./pw.cjs'); const { execSync } = require('child_process'); const fs = require('fs'), path = require('path');
const root = path.join(__dirname, '..');
(async () => {
  const html = '.shots/portraits-' + process.pid + '.html';
  fs.mkdirSync(path.join(root, '.shots'), { recursive: true });
  execSync('node tools/build.mjs tools/portraits-entry.js ' + html + ' --dev', { cwd: root });
  const { b, pg, errs } = await open(html, { width: 640, height: 480 }, 1, true);
  await pg.waitForFunction('window.__defs && window.__start', null, { timeout: 60000 });
  await pg.evaluate(() => window.__start({ map: 'dustdevil', players: [{ f: 'coalition', gen: 'c_armor', team: 0, color: 0, ai: null, start: 0 }, { f: 'meridian', gen: 'm_tank', team: 1, color: 1, ai: null, start: 1 }], credits: 8000, fog: false, seed: 7, local: 0, spectate: true }));
  const have = new Set(fs.readdirSync(path.join(root, 'art')).filter(f => f.endsWith('.jpg')).map(f => f.slice(0, -4)));
  const want = process.argv.slice(2);
  const out = path.join(root, 'rust/desktop/assets/portraits'); fs.mkdirSync(out, { recursive: true });
  // Slots with a stand-in photo keep it.
  for (const m of fs.readFileSync(path.join(out, 'PLACEHOLDERS.md'), 'utf8').matchAll(/`([a-z0-9_]+)`/g)) have.add(m[1]);
  const list = await pg.evaluate(([have, want]) => {
    const { U, B } = window.__defs, res = [], seen = new Set();
    for (const id in U) { if ((want.length ? want.includes(id) : !have.includes(id))) res.push({ id, k: 'u', key: id }); }
    for (const id in B) { const d = B[id], pid = d.role === 'derrick' ? 'b_derrick' : 'b_' + d.role; if (seen.has(pid) || d.role === 'civ' || !d.role) continue; seen.add(pid); if (want.length ? want.includes(pid) : !have.includes(pid)) res.push({ id: pid, k: 'b', key: id }); }
    return res;
  }, [[...have], want]);
  for (const it of list) {
    const url = await pg.evaluate(([k, key]) => { const { U, B } = window.__defs; try { return window.__R.cameo(k === 'u' ? U[key] : B[key]); } catch (e) { return 'ERR ' + e.message; } }, [it.k, it.key]);
    if (!url || !url.startsWith('data:image/jpeg')) { console.log('skip', it.id, (url || '').slice(0, 120)); continue; }
    fs.writeFileSync(path.join(out, it.id + '.jpg'), Buffer.from(url.split(',')[1], 'base64'));
    console.log('wrote', it.id);
  }
  console.log('ERRORS', errs.length, [...new Set(errs)].slice(0, 5).join('\n'));
  await b.close(); fs.unlinkSync(path.join(root, html));
})();
