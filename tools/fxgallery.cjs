// weapon-effects contact sheet: node tools/fxgallery.cjs <out> [page.html] [quality]
// Drives the renderer's own sim hooks (muzzle, tracer, impact) on staged units without stepping the sim, then
// screenshots each effect at a few moments after it fires. Works against any build, so old and new effects can be
// compared with the same staging. Writes .shots/<out>.png (rows = effects, columns = moments).
const { open } = require('./pw.cjs'); const { execSync } = require('child_process'); const path = require('path'); const fs = require('fs');
(async () => {
  const [, , out = 'gallery', page = '', q = 'high'] = process.argv, root = path.join(__dirname, '..');
  let file = page; if (!file) { execSync('node tools/build.mjs src/main.js .shots/dev.html --dev', { cwd: root }); file = '.shots/dev.html'; }
  const { b, pg, errs } = await open(file, { width: 1280, height: 760 }, 1, true);
  await pg.waitForFunction('window.__start', null, { timeout: 60000 });
  await pg.evaluate(q => {
    const players = [{ f: 'coalition', gen: 'c_armor', team: 1, color: 0, ai: null, start: 0 }, { f: 'meridian', gen: 'm_tank', team: 1, color: 1, ai: null, start: 1 }];
    window.__start({ map: 'dustdevil', players, credits: 8000, fog: false, seed: 7, local: 0, spectate: true }, q);
  }, q);
  await pg.waitForFunction('window.__R && window.__R.texReady', null, { timeout: 60000 }).catch(() => console.log('textures not loaded'));
  /* each effect: shooters (player 0) at x0, targets (player 1) at x1, on z row; fire() schedule in seconds; shots at moments */
  const FX = [
    { name: 'Tank cannon', a: ['c_abrams'], t: ['m_t90'], gap: 15, fire: [[0, 'muz', 0], [.12, 'imp', 0, 'shell']], at: [.03, .2, 1.1] },
    { name: 'Artillery', a: ['c_paladin'], t: ['m_btr'], gap: 17, fire: [[0, 'muz', 0], [.4, 'gimp', 0, 'arc', 0], [.6, 'gimp', 0, 'arc', 3]], at: [.06, .48, 1.6] },
    { name: 'Rocket artillery', a: ['m_smerch'], t: ['c_humvee'], gap: 18, fire: [[0, 'muz', 0], [.25, 'muz', 0], [.5, 'muz', 0], [.3, 'gimp', 0, 'rocket', 0], [.55, 'gimp', 0, 'rocket', 4], [.8, 'gimp', 0, 'rocket', -4]], at: [.06, .65, 1.8] },
    { name: 'Thermobaric', a: ['m_tos'], t: ['c_humvee'], gap: 17, fire: [[0, 'muz', 0], [.35, 'gimp', 0, 'rocket', 0], [.55, 'gimp', 0, 'rocket', 3], [.75, 'gimp', 0, 'rocket', -3]], at: [.05, .5, 1.5] },
    { name: 'ATGM', a: ['c_javelin'], t: ['m_t90'], gap: 14, dist: 36, bias: .5, fire: [[0, 'muz', 0], [.5, 'imp', 0, 'missile']], at: [.04, .56, 1.3] },
    { name: 'Autocannon', a: ['c_bradley'], t: ['m_btr'], gap: 14, pos: [-60, -22], dist: 34, fire: [0, .22, .44, .66, .88, 1.1].map(t => [t, 'gun', 0]), at: [.5, .7, 1.15] },
    { name: 'Rifles and MG', a: ['c_engineer', 'c_engineer', 'c_humvee', 'c_engineer'], t: ['m_conscript', 'm_conscript', 'm_conscript', 'm_conscript'], gap: 13, pos: [-20, -22], dist: 30, bias: .5, fire: [].concat(...[0, .3, .6, .9].map(t => [[t, 'gun', 0], [t + .1, 'gun', 1], [t + .15, 'gun', 3], [t + .05, 'gun', 2], [t + .15, 'gun', 2]])), at: [.62, .78, 1.0] },
    { name: 'SAM airburst', a: ['m_tunguska'], t: ['c_apache'], gap: 18, fire: [[0, 'muz', 1], [.35, 'imp', 0, 'missile', 1], [.2, 'gun', 0], [.32, 'gun', 0]], at: [.38, .6, 1.4] },
  ];
  const tiles = [];
  for (let i = 0; i < FX.length; i++) {
    const fx = FX[i]; if (process.env.ONLY && !process.env.ONLY.split(',').includes(String(i))) continue;
    const clip = await pg.evaluate(([fx, i]) => {
      const G = window.__G(), R = window.__R, H = R.hooks;
      const cx = fx.pos ? fx.pos[0] : -60 + (i % 4) * 40, cz = fx.pos ? fx.pos[1] : -40 + Math.floor(i / 4) * 40;
      const place = (pa, ids, x) => ids.map((id, k) => { const e = G.addUnit(id, pa, x, cz + (k - (ids.length - 1) / 2) * 3, x < cx ? Math.PI / 2 : -Math.PI / 2); e.hp = e.maxHp = 1e7; if (e.def.fly) e.h = e.ph = 9; return e; });
      const A = place(0, fx.a, cx - fx.gap / 2), T = place(1, fx.t, cx + fx.gap / 2);
      for (const e of A) { e.tgt = T[0].id; e.trot = e.ptrot = Math.PI / 2; e.rot = e.prot = Math.PI / 2; }
      window.__step(1); for (const e of A.concat(T)) { e.o = { t: 'idle', ax: e.x, az: e.z }; }
      R.cam.x = cx; R.cam.z = cz; R.cam.dist = fx.dist || 48; R.cam.yaw = .35;
      window.__fxq = { A, T, fx, t: 0, ev: fx.fire.slice().sort((a, b) => a[0] - b[0]) };
      const rr = R.renderer.render; R.renderer.render = () => { }; for (let k = 0; k < 150; k++) R.frame(1, 1 / 30); R.renderer.render = rr;   /* let earlier effects die */
      const bi = fx.bias || .58, mx = A[0].x * (1 - bi) + T[0].x * bi, mz = (A[0].z + T[0].z) / 2, v = new window.__R.camera.position.constructor(mx, R.G.M.getH(mx, mz) + 1, mz).project(R.camera);
      return { x: (v.x * .5 + .5) * innerWidth, y: (-v.y * .5 + .5) * innerHeight, cam: [R.cam.x, R.cam.z, R.camera.position.x, R.camera.position.z, A[0].x, A[0].z] };
    }, [fx, i]);
    const row = [];
    for (const at of fx.at) {
      await pg.evaluate(at => {
        const Q = window.__fxq, R = window.__R, H = R.hooks, G = window.__G(), rr = R.renderer.render; R.renderer.render = () => { };
        const fire = ev => {
          const [, k, ai, kind, extra] = ev, e = Q.A[ai % Q.A.length], T = Q.T[ai % Q.T.length], w = kind === 'missile' && extra ? e.def.w2 || e.def.w : extra === 1 && e.def.w2 ? e.def.w2 : e.def.w;
          if (k === 'muz') H.muzzle(e, ai && e.def.w2 ? 1 : 0, ai && e.def.w2 ? e.def.w2 : e.def.w);
          else if (k === 'gun') { H.muzzle(e, 0, e.def.w); H.tracer(e, T, e.def.w, e.x, 1.5, e.z); }
          else if (k === 'imp') { const y = (T.def.fly ? T.h : 0) + R.G.M.getH(T.x, T.z) + 1; H.impact({ x: T.x, y, z: T.z, px: T.x, py: y, pz: T.z, k: kind, vis: kind, w: extra === 1 ? (e.def.w2 || e.def.w) : e.def.w, tgt: T.id, air: !!T.def.fly }, true); }
          else if (k === 'gimp') { const x = T.x + (extra || 0), z = T.z + (extra || 0) * .6, y = R.G.M.getH(x, z); H.impact({ x, y, z, px: x, py: y, pz: z, k: kind === 'rocket' ? 'arc' : kind, vis: kind, w: e.def.w, tgt: 0, air: false }, false); }
        };
        while (Q.t < at) { while (Q.ev.length && Q.ev[0][0] <= Q.t) fire(Q.ev.shift()); const dt = Math.min(1 / 60, at - Q.t + 1e-4); Q.t += dt; if (Q.t >= at) R.renderer.render = rr; R.frame(1, dt); }
        R.renderer.render = rr;
      }, at);
      const W = 520, Hh = 300, x = Math.round(Math.min(1280 - W, Math.max(0, clip.x - W / 2))), y = Math.round(Math.min(575 - Hh, Math.max(0, clip.y - Hh / 2 - 20)));
      const p = path.join(root, '.shots', `${out}_${i}_${row.length}.png`); await pg.screenshot({ path: p, clip: { x, y, width: W, height: Hh }, timeout: 180000 }); row.push(p);
    }
    tiles.push({ name: fx.name, row, at: fx.at }); console.log(fx.name, 'done');
  }
  fs.writeFileSync(path.join(root, '.shots', out + '.json'), JSON.stringify(tiles));
  console.log('ERRORS', errs.length, [...new Set(errs)].filter(e => !/GL Driver|404/.test(e)).slice(0, 10).join('\n')); await b.close();
})();
