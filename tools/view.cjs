const { open } = require('./pw.cjs'); const { execSync } = require('child_process'); const path = require('path');
(async () => {
  const [, , hash = 'units', out = 'view', w = '1600', h = '1000'] = process.argv;
  const html = '.shots/viewer-' + process.pid + '.html';
  execSync('node tools/build.mjs src/viewer.js ' + html + ' --dev', { cwd: path.join(__dirname, '..') });
  const { b, pg, errs } = await open(html, { width: +w, height: +h });
  await pg.goto('http://game.test/#' + hash); await pg.reload(); await pg.waitForFunction('window.__ready', null, { timeout: 60000 }).catch(e => console.log('timeout'));
  await pg.screenshot({ path: path.join(__dirname, '..', '.shots', out + '.png') });
  console.log('TRIS', await pg.evaluate('JSON.stringify(window.__tris)')); require('fs').unlinkSync(path.join(__dirname, '..', html));
  console.log('ERRORS', errs.length, [...new Set(errs)].slice(0, 8).join('\n')); await b.close();
})();
