// headless bot match with screenshots: node tools/play.cjs <map> <simSeconds[,more]> <out> [quality] [human|spectate] [w] [h]
const { open } = require('./pw.cjs'); const { execSync } = require('child_process'); const path = require('path');
(async () => {
  const [, , map = 'dustdevil', secs = '60', out = 'play', q = 'medium', who = 'spectate', w = '1600', h = '900'] = process.argv, root = path.join(__dirname, '..');
  execSync('node tools/build.mjs src/main.js .shots/dev.html --dev', { cwd: root });
  const { chromium } = require('playwright');
  const { b, pg, errs } = await open('.shots/dev.html', { width: +w, height: +h }, 1, true);
  await pg.waitForFunction('window.__start', null, { timeout: 60000 });
  const r = await pg.evaluate(([map, q, who]) => {
    const fs = ['coalition', 'meridian', 'ashfall'], gens = { coalition: ['c_air', 'c_armor', 'c_ops'], meridian: ['m_tank', 'm_arty', 'm_air'], ashfall: ['a_swarm', 'a_demo', 'a_ghost'] };
    const n = { dustdevil: 2, frostline: 2, tripoint: 3, crossroads: 4, atoll: 4, whiteout: 4, starfall: 5, sixwinds: 6, circuit: 8, twinfronts: 8 }[map] || 2;
    const players = Array.from({ length: n }, (_, i) => ({ f: fs[i % 3], gen: gens[fs[i % 3]][i % 3], team: map === 'twinfronts' ? (i < 4 ? 1 : 2) : map === 'whiteout' ? (i < 2 ? 1 : 2) : 100 + i, color: i, ai: who === 'human' && i === 0 ? null : 'hard', start: i }));
    const t = performance.now(); window.__start({ map, players, credits: 8000, fog: true, seed: 7, local: 0, spectate: who !== 'human' }, q); return performance.now() - t;
  }, [map, q, who]);
  console.log('start ms', r.toFixed(0));
  await pg.waitForFunction('window.__R && window.__R.texReady', null, { timeout: 60000 }).catch(() => console.log('textures not loaded'));
  await pg.waitForTimeout(1500);
  let i = 0;
  for (const s of secs.split(',')) {
    const [t, cam] = s.split('@');
    const st = await pg.evaluate(async ([t, cam]) => {
      const G = window.__G(), R = window.__R, t0 = performance.now(); const target = +t * 30; let n = 0;
      while (G.tick < target && !G.over) { window.__step(30); n += 30; if (n % 900 === 0) { window.__render(1 / 3); await new Promise(r => setTimeout(r, 0)); } }
      const simMs = performance.now() - t0;
      if (cam) { const c = cam.split('/'); if (c[0] === 'p') { const p = G.players[+c[1]]; R.cam.x = p.sx; R.cam.z = p.sz; } else if (c[0] === 'f') { let best = null, bs = -1; for (const e of G.ents) if (e.kind === 'unit' && G.t - e.fireT < 2) { let s = 0; G.near(e.x, e.z, 25, o => { if (G.t - o.fireT < 2) s++; }); if (s > bs) { bs = s; best = e; } } if (best) { R.cam.x = best.x; R.cam.z = best.z; } } else { R.cam.x = +c[0]; R.cam.z = +c[1]; } if (c[2]) R.cam.dist = +c[2]; if (c[3]) R.cam.yaw = +c[3]; }
      for (let k = 0; k < 3; k++) { window.__step(8); window.__render(1 / 4); }
      const a = performance.now(); window.__render(1 / 60); const fr = performance.now() - a;
      return { t: G.t.toFixed(0), ents: G.ents.length, simMs: simMs.toFixed(0), frameMs: fr.toFixed(0), over: G.over, calls: R.renderer.info.render.calls, tris: R.renderer.info.render.triangles };
    }, [t, cam]);
    await pg.screenshot({ path: path.join(root, '.shots', out + (i ? '_' + i : '') + '.png'), timeout: 180000 }); i++;
    console.log(JSON.stringify(st));
  }
  console.log('ERRORS', errs.length, [...new Set(errs)].slice(0, 10).join('\n')); await b.close();
})();
