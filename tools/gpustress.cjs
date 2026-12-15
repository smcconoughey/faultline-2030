// GPU stress check: node tools/gpustress.cjs [page.html] [quality] [w] [h] [scale]
// Stages a zoomed-in brawl with repeated heavy strikes and reports, per frame, the particle counts, an estimate of
// particle overdraw (summed screen area of every live particle quad / screen area, after the shader's size clamp) and
// SwiftShader render time (CPU raster, so it tracks fragment work). A healthy build keeps overdraw bounded.
const { open } = require('./pw.cjs'); const { execSync } = require('child_process'); const path = require('path');
(async () => {
  const [, , page = '', q = 'high', W = '1600', H = '900', S = '1'] = process.argv, root = path.join(__dirname, '..');
  let file = page; if (!file) { execSync('node tools/build.mjs src/main.js .shots/dev.html --dev', { cwd: root }); file = '.shots/dev.html'; }
  const { b, pg, errs } = await open(file, { width: +W, height: +H }, +S, true);
  await pg.waitForFunction('window.__start', null, { timeout: 60000 });
  await pg.evaluate(q => {
    const players = [{ f: 'coalition', gen: 'c_armor', team: 1, color: 0, ai: 'hard', start: 0 }, { f: 'meridian', gen: 'm_tank', team: 2, color: 1, ai: 'hard', start: 1 }];
    window.__start({ map: 'dustdevil', players, credits: 8000, fog: false, seed: 7, local: 0, spectate: true }, q);
  }, q);
  await pg.waitForFunction('window.__R && window.__R.texReady', null, { timeout: 60000 }).catch(() => console.log('textures not loaded'));
  const res = await pg.evaluate(async FRAMES => {
    const G = window.__G(), R = window.__R, fx = R.fx, cx = 0, cz = 0;
    for (let i = 0; i < 24; i++) { G.addUnit(i % 2 ? 'c_abrams' : 'c_engineer', 0, cx - 12 + (i % 4), cz - 12 + i, 0); G.addUnit(i % 2 ? 'm_t90' : 'm_conscript', 1, cx + 12 - (i % 4), cz - 12 + i, Math.PI); }
    R.cam.x = cx; R.cam.z = cz; R.cam.dist = 30; R.cam.pitch = .6;
    const gl = R.renderer.getContext(), px = new Uint8Array(4), V = new R.camera.position.constructor();
    const cover = () => {
      let a = 0; const cam = R.camera, k = R.fx.maxK || 1e9, th = Math.tan(cam.fov * Math.PI / 360);
      R.scene.traverse(o => {
        const g = o.geometry; if (!g || !g.attributes.iSR || !o.visible) return; const P = g.attributes.iPos.array, Sz = g.attributes.iSR.array, n = g.instanceCount === Infinity ? 0 : g.instanceCount;
        for (let i = 0; i < n; i++) { V.set(P[i * 3], P[i * 3 + 1], P[i * 3 + 2]).applyMatrix4(cam.matrixWorldInverse); const d = -V.z; if (d < cam.near) continue; const s = Math.min(Sz[i * 2], d * k), h = s / (2 * d * th); a += h * h / cam.aspect; }
      });
      return a;
    };
    const out = [];
    for (let f = 0; f < FRAMES; f++) {
      if (f % 6 === 0) { const kind = ['mega', 'thermo', 'big', 'he'][f / 6 % 4]; fx.boom(cx + (Math.random() - .5) * 14, R.G.M.getH(0, 0), cz + (Math.random() - .5) * 14, kind === 'mega' ? 9 : kind === 'thermo' ? 7 : 4, kind); }
      window.__step(1);
      const t0 = performance.now(); window.__render(1 / 30); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); const ms = performance.now() - t0;
      if (f % 10 === 9) out.push({ f, ms: Math.round(ms), over: +cover().toFixed(1), ...fx.stats(), px: R.renderer.domElement.width + 'x' + R.renderer.domElement.height });
    }
    return out;
  }, +(process.env.FRAMES || 60));
  console.table(res); console.log('max overdraw', Math.max(...res.map(r => r.over)), 'max ms', Math.max(...res.map(r => r.ms)));
  if (errs.length) console.log(errs.slice(0, 8).join('\n'));
  await b.close();
})();
