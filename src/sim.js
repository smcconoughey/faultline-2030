import { CS, DMG, F, GENERALS, U, B, POW, DIFF, RANKS, CHOICE, KIT, DOCS, RANK_XP, DIG, STRAIN, MARK_COST, VP, hasReq, mayField, mod, costOf, timeOf, UPGS } from './data.js';
import { buildMap, mapById } from './maps.js';
import { TAU, HP, clamp, angDiff, turnTo, mkRng, Heap, hyp, hyp3 } from './util.js';
import { aiInit, aiStep } from './ai.js';

export const DT = 1 / 30;
const NOP = () => { }, NOFX = new Proxy({}, { get: () => NOP });
const SLOT = (b, i) => { const [x, z, f] = b.def.stands[i]; return { x: b.x + x, z: b.z + z, rot: f * Math.PI / 12 }; };
const TUR = { tank: 1, ifv: 1, spg: 1 };
export const isAir = e => !!e.def.fly && e.h > 1.5;
const canW = (w, t) => !!w && (isAir(t) ? !!w.aa : w.ag !== false) && DMG[w.type][t.def.armor] > 0;
const d2 = (a, b) => hyp(a.x - b.x, a.z - b.z);
const atB = (e, b) => { const w = b.def.deep ? b.def.size : b.r, d = b.def.deep || b.r; return Math.max(Math.abs(e.x - b.x) - w, Math.abs(e.z - b.z) - d) < 4.5; };

export function createGame(cfg, fx) {
  const M = buildMap(mapById(cfg.map)), N = M.N, HALF = M.HALF, FN = N >> 1;
  const G = {
    cfg, M, N, t: 0, tick: 0, ents: [], byId: new Map(), nid: 1, projs: [], players: [], ev: [], fx: fx ? new Proxy(fx, { get: (t, k) => t[k] || NOP }) : NOFX, wrecks: [], rubble: [], cbrs: [], rng: mkRng((cfg.seed || 1) * 977 + 5),
    over: false, winTeam: -1, blk: M.blk.slice(), pathQ: [], reveal: [], later: [], zones: [], downed: [], piles: M.piles.map((p, i) => ({ x: p.x, z: p.z, amt: p.amt, max: p.amt, i })), vis: {}, FN,
  };
  const rng = G.rng, blk = G.blk, gy = (x, z) => Math.max(M.getH(x, z), 0);
  G.gy = gy;

  /* ---------- spatial hash ---------- */
  const HC = 8, HN = Math.ceil(HALF * 2 / HC), hash = Array.from({ length: HN * HN }, () => []);
  const hi = v => clamp(Math.floor((v + HALF) / HC), 0, HN - 1);
  function near(x, z, r, cb) {
    const x0 = hi(x - r), x1 = hi(x + r), z0 = hi(z - r), z1 = hi(z + r);
    for (let cz = z0; cz <= z1; cz++) for (let cx = x0; cx <= x1; cx++) { const l = hash[cz * HN + cx]; for (let i = 0; i < l.length; i++) cb(l[i]); }
  }
  G.near = near;

  /* ---------- vision ---------- */
  const teams = [...new Set(cfg.players.map(p => p.team))];
  for (const t of teams) G.vis[t] = { now: new Uint8Array(FN * FN), seen: new Uint8Array(FN * FN) };
  const stampCache = new Map();
  function stamp(v, x, z, r) {
    const rc = Math.max(1, Math.round(r / 4)); let offs = stampCache.get(rc);
    if (!offs) { offs = []; for (let dz = -rc; dz <= rc; dz++) for (let dx = -rc; dx <= rc; dx++) if (dx * dx + dz * dz <= rc * rc + rc) offs.push(dx, dz); stampCache.set(rc, offs); }
    const cx = Math.floor((x + HALF) / 4), cz = Math.floor((z + HALF) / 4);
    for (let i = 0; i < offs.length; i += 2) { const ax = cx + offs[i], az = cz + offs[i + 1]; if (ax >= 0 && az >= 0 && ax < FN && az < FN) { const k = az * FN + ax; v.now[k] = 1; v.seen[k] = 1; } }
  }
  function updVision() {
    for (const t of teams) G.vis[t].now.fill(0);
    for (const e of G.ents) if ((e.p >= 0 || e.occ >= 0) && !e.in && (e.kind === 'unit' || e.done || e.bp > 0)) stamp(G.vis[e.team], e.x, e.z, e.sight * (e.jamT > G.t ? .6 : 1) * (e.kind === 'unit' && !e.def.fly && gy(e.x, e.z) > 6.5 ? 1.2 : 1));
    G.reveal = G.reveal.filter(r => r.until > G.t);
    for (const r of G.reveal) stamp(G.vis[r.team], r.x, r.z, r.r);
  }
  const vcell = (x, z) => clamp(Math.floor((z + HALF) / 4), 0, FN - 1) * FN + clamp(Math.floor((x + HALF) / 4), 0, FN - 1);
  const hidden = (team, e) => {
    const d = e.def;
    if (!(d.stealth || e.spy || d.infil || e.clk > G.t || ((d.ghillie || (d.camo && e.p >= 0 && G.players[e.p].ch === 'camo')) && !(e.v > .5)))) return false;
    return G.t - e.fireT > (d.show || (d.ghillie ? 5 : d.infil ? 3 : 2.5)) && !(e.dT && e.dT[team] > G.t);
  };
  G.hidden = hidden;
  G.sees = (team, e) => e.team === team || (!e.in && (cfg.fog === false || G.vis[team].now[vcell(e.x, e.z)] === 1) && !hidden(team, e));
  const painted = (t, team) => !(t.gpsT > G.t) && ((t.pT && t.pT[team] > G.t) || (relayOf[team] && G.sees(team, t)));
  const relayOf = {}, cbrOf = {};
  G.seesAt = (team, x, z) => cfg.fog === false || G.vis[team].now[vcell(x, z)] === 1;
  G.seenAt = (team, x, z) => cfg.fog === false || G.vis[team].seen[vcell(x, z)] === 1;

  /* ---------- pathfinding ---------- */
  const PG = new Float32Array(N * N), PF = new Int32Array(N * N), PS = new Uint32Array(N * N), heap = new Heap(); let pstamp = 0;
  const pen = new Uint8Array(N * N);
  for (let z = 1; z < N - 1; z++) for (let x = 1; x < N - 1; x++) { const i = z * N + x; if (M.blk[i]) continue; for (let k = 0; k < 9; k++) { const b = M.blk[i + (k % 3 - 1) + ((k / 3 | 0) - 1) * N]; if (b === 1 || b === 2) { pen[i] = 1; break; } } }
  const free = (i, inf) => blk[i] === 0 || (inf && blk[i] === 3);
  const cellAt = (x, z) => M.cellOf(x, z);
  function nearFree(cx, cz, inf, max = 14) {
    if (free(cz * N + cx, inf)) return cz * N + cx;
    for (let r = 1; r <= max; r++) for (let dz = -r; dz <= r; dz++) for (let dx = -r; dx <= r; dx++) {
      if (Math.max(Math.abs(dx), Math.abs(dz)) !== r) continue;
      const x = cx + dx, z = cz + dz; if (x < 1 || z < 1 || x >= N - 1 || z >= N - 1) continue;
      if (free(z * N + x, inf)) return z * N + x;
    }
    return -1;
  }
  function los(x0, z0, x1, z1, inf) {
    const dx = x1 - x0, dz = z1 - z0, L = hyp(dx, dz); if (L < .01) return true;
    const n = Math.ceil(L / .9), ox = -dz / L * .8, oz = dx / L * .8;
    for (let i = 1; i <= n; i++) {
      const x = x0 + dx * i / n, z = z0 + dz * i / n;
      if (!free(cellAt(x, z), inf) || !free(cellAt(x + ox, z + oz), inf) || !free(cellAt(x - ox, z - oz), inf)) return false;
    }
    return true;
  }
  G.los = los;
  function findPath(sx, sz, tx, tz, goalR, inf) {
    const s = nearFree(M.cellC(sx), M.cellC(sz), inf, 8); if (s < 0) return null;
    const gx = M.cellC(tx), gz = M.cellC(tz); let goal = gz * N + gx;
    if (!goalR && !free(goal, inf)) { goal = nearFree(gx, gz, inf); if (goal < 0) return null; }
    const tgx = goal % N, tgz = goal / N | 0, st = ++pstamp;
    heap.clear(); PG[s] = 0; PF[s] = -1; PS[s] = st; heap.push(0, s);
    let best = s, bestH = 1e9, found = -1, exp = 0;
    while (heap.size) {
      const c = heap.pop(), cx = c % N, cz = c / N | 0, ddx = Math.abs(cx - tgx), ddz = Math.abs(cz - tgz);
      if (goalR ? Math.max(ddx, ddz) <= goalR : c === goal) { found = c; break; }
      const h = ddx + ddz; if (h < bestH) { bestH = h; best = c; }
      if (++exp > 26000) break;
      const g = PG[c];
      for (let k = 0; k < 8; k++) {
        const dx = k < 4 ? (k === 0 ? 1 : k === 1 ? -1 : 0) : (k & 1 ? 1 : -1), dz = k < 4 ? (k === 2 ? 1 : k === 3 ? -1 : 0) : (k & 2 ? 1 : -1);
        const nx = cx + dx, nz = cz + dz; if (nx < 1 || nz < 1 || nx >= N - 1 || nz >= N - 1) continue;
        const n = nz * N + nx; if (!free(n, inf)) continue;
        if (k >= 4 && (!free(cz * N + nx, inf) || !free(nz * N + cx, inf))) continue;
        const ng = g + (k < 4 ? 1 : 1.414) + pen[n] * .7;
        if (PS[n] === st && PG[n] <= ng) continue;
        PS[n] = st; PG[n] = ng; PF[n] = c;
        const hx = Math.abs(nx - tgx), hz = Math.abs(nz - tgz);
        heap.push(ng + (Math.max(hx, hz) + .414 * Math.min(hx, hz)) * 1.2, n);
      }
    }
    let c = found >= 0 ? found : best; const cells = [];
    while (c >= 0) { cells.push(c); c = PF[c]; }
    cells.reverse();
    const pts = [];
    for (let i = 1; i < cells.length; i++) pts.push(M.cwx(cells[i] % N), M.cwx(cells[i] / N | 0));
    if (found >= 0 && !goalR && free(cellAt(tx, tz), inf)) { if (pts.length >= 2) pts.length -= 2; pts.push(tx, tz); }
    return smooth(sx, sz, pts, inf);
  }
  function smooth(sx, sz, pts, inf) {
    const out = []; let ax = sx, az = sz, i = 0; const n = pts.length / 2;
    while (i < n) {
      let j = Math.min(n - 1, i + 28);
      while (j > i && !los(ax, az, pts[j * 2], pts[j * 2 + 1], inf)) j -= j - i > 6 ? 3 : 1;
      out.push(pts[j * 2], pts[j * 2 + 1]); ax = pts[j * 2]; az = pts[j * 2 + 1]; i = j + 1;
    }
    return out;
  }
  function reqPath(e, x, z, goalR = 0, grp = null) {
    const inf = e.def.armor === 'inf';
    e.dx = x; e.dz = z; e.stuck = 0;
    if (!goalR && free(cellAt(x, z), inf) && los(e.x, e.z, x, z, inf)) { e.path = [x, z]; e.pi = 0; e.pr = null; return; }
    if (!e.pr) G.pathQ.push(e);
    e.pr = { x, z, goalR, grp };
  }
  function runPaths() {
    let budget = 4, i = 0;
    for (; i < G.pathQ.length && budget > 0; i++) {
      const e = G.pathQ[i], r = e.pr; if (!e.alive || !r) continue;
      const inf = e.def.armor === 'inf'; let pts = null;
      if (r.grp) for (const g of r.grp) if (g.inf === inf && hyp(g.sx - e.x, g.sz - e.z) < 14 && g.pts.length >= 2 && los(e.x, e.z, g.pts[0], g.pts[1], inf)) { pts = g.pts.slice(); break; }
      if (pts) { if (pts.length >= 2 && free(cellAt(r.x, r.z), inf)) { pts[pts.length - 2] = r.x; pts[pts.length - 1] = r.z; } }
      else {
        budget--; pts = findPath(e.x, e.z, r.x, r.z, r.goalR, inf);
        if (pts && r.grp) r.grp.push({ sx: e.x, sz: e.z, inf, pts });
      }
      e.pr = null; e.path = pts && pts.length ? pts : null; e.pi = 0;
      /* nowhere to go from here: remember it, so a unit stuck in a pocket does not search the whole map again every tick */
      if (e.path) e.nwT = 0; else { e.nwT = G.t; e.nwx = r.x; e.nwz = r.z; }
    }
    G.pathQ.splice(0, i);
  }

  /* ---------- entities ---------- */
  const fpOf = (def, x, z) => { const s = def.size, d = def.deep || s, x0 = Math.round((x + HALF) / CS - s / 2), z0 = Math.round((z + HALF) / CS - d / 2); return [x0, z0, s, d]; };
  G.snapB = (def, x, z) => { const f = (v, s) => (Math.round((v + HALF) / CS - s / 2) + s / 2) * CS - HALF; return [f(x, def.size), f(z, def.deep || def.size)]; };
  function markB(e, v) { if (e.def.soft) return; if (v && e.def.trap) v = 3; /* tank traps: infantry walk through */ const [x0, z0, s, d] = fpOf(e.def, e.x, e.z); for (let z = z0; z < z0 + d; z++) for (let x = x0; x < x0 + s; x++) blk[z * N + x] = v; }
  G.canPlace = (def, x, z, team, margin = 0) => {
    const [x0, z0, s, d] = fpOf(def, x, z); let mn = 1e9, mx = -1e9;
    for (let cz = z0 - margin; cz < z0 + d + margin; cz++) for (let cx = x0 - margin; cx < x0 + s + margin; cx++) {
      if (cx < 3 || cz < 3 || cx >= N - 3 || cz >= N - 3 || blk[cz * N + cx] !== 0) return false;
      if (cx >= x0 && cx < x0 + s && cz >= z0 && cz < z0 + d) { const h = M.HT[cz * M.V + cx]; mn = Math.min(mn, h); mx = Math.max(mx, h, M.HT[(cz + 1) * M.V + cx + 1]); }
    }
    if (mx - mn > 1.8) return false;
    if (team != null && !G.seenAt(team, x, z)) return false;
    for (const p of G.piles) if (p.amt > 0 && Math.abs(p.x - x) < s + 4 && Math.abs(p.z - z) < d + 4) return false;
    if (def.soft) { const h = def.size * CS / 2; for (const b of G.ents) if (b.alive && b.kind === 'bld' && b.def.soft && Math.abs(b.x - x) < h + b.def.size * CS / 2 - .01 && Math.abs(b.z - z) < h + b.def.size * CS / 2 - .01) return false; }   /* mines, wire and sandbags do not mark the ground, so check them one by one */
    return true;
  };

  function add(def, p, x, z) {
    const pl = G.players[p] || null, e = {
      id: G.nid++, def, kind: def.kind, p, team: pl ? pl.team : -1, x, z, px: x, pz: z, rot: 0, prot: 0, trot: 0, ptrot: 0, h: 0, ph: 0, alive: true,
      r: def.r, hp: 1, maxHp: 1, sight: def.sight * mod(pl, 'sight', def), tgt: 0, cd: 0, cd2: 0, vet: 0, xp: 0, kills: 0, hitT: -9, fireT: -9, born: G.t,
    };
    e.maxHp = e.hp = Math.round(def.hp * mod(pl, 'hp', def));
    G.ents.push(e); G.byId.set(e.id, e); return e;
  }
  function addUnit(id, p, x, z, rot = 0) {
    const def = U[id], pl = G.players[p], e = add(def, p, x, z);
    e.rot = e.prot = e.trot = e.ptrot = rot; e.speed = def.speed * mod(pl, 'speed', def); e.v = 0; e.vx = 0; e.vz = 0;
    e.rangeM = mod(pl, 'range', def); e.dmgM = mod(pl, 'dmg', def); e.tur = !!(TUR[def.mk] || (def.mk === 'car' && def.w) || (def.mk === 'truck' && def.w));
    e.o = { t: 'idle', ax: x, az: z }; e.path = null; e.pi = 0; e.pr = null; e.stuck = 0; e.carry = 0; e.in = 0; e.kit = null;
    if (pl && pl.ch === 'arms' && !def.fly) e.speed *= 1.1;
    const gm = pl && GENERALS[pl.gen].mods;
    if (def.ammo) e.ammo = e.maxAmmo = def.ammo + (def.bay ? 0 : (gm.ammo && gm.ammo.jet) || 0);
    if (gm && gm.vet) for (const t of def.tags) if (gm.vet[t]) promote(e, gm.vet[t]);
    if (pl) { for (const id in pl.up) applyUp(e, UPGS[id]); pl.stats.built++; }
    return e;
  }
  function applyUp(e, u) {
    const d = e.def; if (!u.tags.some(t => d.tags.includes(t))) return;
    if (u.hp) { e.maxHp = Math.round(e.maxHp * u.hp); e.hp = Math.round(e.hp * u.hp); }
    if (u.dmg && !(u.dmgNot && d.tags.includes(u.dmgNot))) e.dmgM *= u.dmg;
    if (u.range) e.rangeM *= u.range; if (u.sight) e.sight *= u.sight; if (u.speed) e.speed *= u.speed;
    if (u.rof) e.rofM = (e.rofM || 1) * u.rof;
    if (u.ammo && e.maxAmmo && !d.bay) { e.maxAmmo += u.ammo; e.ammo += u.ammo; }
    if (u.spy) e.spy = 1;
  }
  function promote(e, to) { const o = RANKS[e.vet], n = RANKS[to]; e.vet = to; e.maxHp = Math.round(e.maxHp / o.hp * n.hp); e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .3); }
  function addBld(id, p, x, z, done) {
    const def = B[id], e = add(def, p, x, z);
    e.done = !!done; e.bp = done ? 1 : 0; if (!done) e.hp = e.maxHp * .1;
    e.q = []; e.rally = null; e.off = 0; e.inc = 2; e.gh = 0; e.dz = 45;
    const [x0, z0, s] = fpOf(def, x, z); let hs = 0;
    for (let cz = z0; cz <= z0 + s; cz += s) for (let cx = x0; cx <= x0 + s; cx += s) hs = Math.max(hs, M.HT[cz * M.V + cx]);
    e.gh = hs; markB(e, 5);
    return e;
  }
  G.addUnit = addUnit; G.addBld = addBld; G.nearFree = (x, z, inf, r = 14) => { const c = nearFree(M.cellC(x), M.cellC(z), inf, r); return c < 0 ? null : [M.cwx(c % N), M.cwx(c / N | 0)]; };

  function kill(e, src) {
    if (!e.alive) return;
    e.alive = false; G.byId.delete(e.id);
    const pl = G.players[e.p];
    if (e.kind === 'bld') { if (!e.def.civ) markB(e, 0); if (pl && !e.sold) pl.stats.bldLost++; for (const it of e.q) pl.credits += it.cost; }
    else if (pl) pl.stats.lost++;
    if (pl && (e.def.carry || e.def.gar || e.def.ride)) for (const u of pl.units) if (u.alive && u.in === e.id) { if (e.kind === 'bld' || (e.def.ride && !e.in)) { u.in = 0; u.hp = Math.max(1, u.hp * .6); placeOut(u, e.x, e.z + e.r + 1.5); } else kill(u, src); }
    const op = e.def.civ && G.players[e.occ]; if (op) for (const u of op.units) if (u.alive && u.in === e.id) { u.in = 0; u.hp = Math.max(1, u.hp * .6); placeOut(u, e.x, e.z + e.r + 1.5); }
    if (pl && e.def.net && !pl.blds.some(b => b !== e && b.alive && b.done && b.def.net)) for (const u of pl.units) if (u.alive && u.in === -1) kill(u, src);
    if (pl && e.kind === 'bld' && pl.f === 'ashfall' && e.done && !e.sold && !e.def.field && !e.def.soft && e.def.cost >= 300) G.rubble.push({ p: e.p, id: e.def.id, x: e.x, z: e.z, until: G.t + 150 });   /* Ashfall rebuilds on its own rubble at half price */
    if (e.kind === 'unit' && src && !e.def.fly && e.def.cost >= 300 && e.def.tags.includes('veh')) { const w = { id: G.nid++, x: e.x, z: e.z, amt: Math.round(e.def.cost * .25 / 10) * 10, until: G.t + 120 }; G.wrecks.push(w); G.fx.wreck(w); }
    if (src && src.alive && src.team !== e.team) {
      const sp = G.players[src.p]; if (sp) { if (e.kind === 'bld') sp.stats.razed++; else sp.stats.kills++; if (e.p >= 0) sp.xp += e.def.cost * .5; }
      if (src.kind === 'unit' && src.def.scav && e.def.armor === 'inf' && (src.scav || 0) < 3) { src.scav = (src.scav || 0) + 1; src.dmgM *= 1.1; G.fx.promote(src); }
      if (src.kind === 'unit') { src.kills++; src.xp += Math.max(.25, e.def.cost / Math.max(300, src.def.cost)); while (src.vet < 3 && src.xp >= RANKS[src.vet + 1].xp) { promote(src, src.vet + 1); G.fx.promote(src); G.ev.push({ k: 'promo', p: src.p, id: src.id, vet: src.vet, name: src.def.name, kills: src.kills }); } }
      /* what the HUD announcer and the after-action report count; events only, nothing here feeds back into the match */
      if (e.p >= 0 || e.kind === 'unit') G.ev.push({ k: 'kill', p: src.p, v: e.p, sid: src.kind === 'unit' ? src.id : 0, sd: src.def.id, vk: e.kind === 'bld' ? 'bld' : e.def.fly ? 'air' : e.def.armor === 'inf' ? 'inf' : 'veh', cost: e.def.cost || 0, vet: e.vet || 0, x: e.x, z: e.z });
    }
    if (e.kind === 'unit' && e.vet >= 2 && pl) G.ev.push({ k: 'fallen', p: e.p, id: e.id, vet: e.vet, name: e.def.name, kills: e.kills, x: e.x, z: e.z });
    if (pl && e.kind === 'unit' && e.def.armor === 'inf' && !e.in && !e.def.role) downed(e, pl);
    if (e.def.dms && !e.in) lob(e, e.x, gy(e.x, e.z) + 1, e.z, e.x, e.z, e.def.dms.dmg, e.def.dms);   /* saboteur's dead man's switch */
    G.fx.die(e);
    if (pl && e.kind === 'bld' && !e.sold) G.ev.push({ k: 'lost', p: e.p, x: e.x, z: e.z, name: e.def.name, role: e.def.role });
  }
  G.kill = kill; G.hurt = hurt;
  function hurt(t, dmg, w, src, k = 1) {
    const td0 = t.def;
    if (!t.alive || t.def.neutral || (t.def.civ && t.occ < 0)) return;
    let m = DMG[w.type][t.def.armor] * k;
    if (w.vsInf && t.def.armor === 'inf') m *= w.vsInf;
    if (w.top && t.def.armor === 'heavy') m *= w.top;                                    /* Javelin top attack */
    if (t.def.armor === 'inf' && t.kind === 'unit') { if (t.covT > G.t) m *= .75; if (lastStand(t)) m *= .8; if (dug(t)) m *= DIG.k; if (t.bagT > G.t && !w.splash) m *= .75; }   /* dug in by an engineer, conscript last stand, entrenched, behind sandbags */
    if (w.bldBonus && t.kind === 'bld') m *= w.bldBonus;
    if (src && src.def && src.def.raid && t.kind === 'unit' && raidable(t.def)) m *= src.def.raid;   /* Raiders go after the soft targets behind the line */
    if (t.kind === 'unit') {
      const td = t.def, direct = !w.splash;
      if (direct && t.smkT > G.t) m *= .5;                                                    /* Humvee smoke screen */
      if (td.front && src && src.x != null && (w.type === 'cannon' || w.type === 'missile') && Math.abs(angDiff(Math.atan2(src.x - t.x, src.z - t.z), t.rot)) < 1) m *= .8;   /* Abrams frontal armor */
      if (td.era && (w.type === 'missile' || w.type === 'rocket') && !w.tandem && !w.top && !(t.eraT > G.t)) { m *= .25; t.eraT = G.t + td.era; G.fx.intercept(t.x, gy(t.x, t.z) + 1.6, t.z, t); }   /* T-90 reactive armor */
      if (td.evade && direct && t.v > t.speed * .6) m *= .6;                                 /* quad bike at full throttle */
      if (td.hull && hullDown(t)) m *= .8;                                                      /* T-55 hull down */
    }
    if (m <= 0) return;
    const pl = G.players[t.p], sp = src ? G.players[src.p] : null, sd = src && src.def, ground = t.kind === 'bld' || (t.def.armor !== 'inf' && !isAir(t));
    if (pl && t.kind === 'unit') { if (pl.ch === 'arms') m *= .87; if (t.cmdT > G.t) m *= .9; if (t.def.jet && t.st !== 'park' && (w.type === 'bullet' || w.type === 'autocannon')) m *= .55; }
    if (sp && sd && sd.link && painted(t, src.team)) m *= sp.ch === 'prec' ? 1.35 : 1.2;
    if (sp && sp.ch === 'ap' && t.def.armor === 'heavy' && sd && (sd.id === 'a_rpg' || sd.id === 'a_t55' || sd.id === 'a_technical')) m *= 1.25;
    let stun = w.stun ? w.stun * (t.kind === 'bld' ? 1 : .6) : 0;
    if (!stun && ground && k > .5 && sp && sd && sd.tags) { if (sp.ch === 'emp' && (sd.id === 'a_grad' || sd.id === 'a_scud' || sd.id === 'a_shahed')) stun = t.kind === 'bld' ? 6 : 3; else if (sp.has.cyber && sd.tags.includes('arty')) stun = t.kind === 'bld' ? 5 : 2; }
    if (stun && ground && (w.stun || !(t.off > G.t - 4))) { t.off = Math.max(t.off || 0, G.t + stun * (pl && pl.ch === 'oc' && t.kind === 'bld' ? 2 : 1)); G.fx.stun(t); }
    const op = G.players[t.def.civ ? t.occ : t.p];
    if (w.flush && (t.def.gar || t.def.ride) && op) for (const u of op.units) if (u.alive && u.in === t.id) { u.hp -= dmg * .6 * k; if (u.hp <= 0) kill(u, src); }
    if (sp && t.kind === 'bld' && t.p >= 0 && sp.team !== t.team) sp.xp += Math.min(Math.max(t.hp, 0), dmg * m) / t.maxHp * t.def.cost * .3;   /* wrecking structures earns rank too */
    if (src && src.kind === 'pw' && src.mk > 1 && t.kind === 'bld' && (td0.w || td0.pd || td0.cbr || td0.role === 'power')) t.hp -= t.maxHp * .05 * (src.mk - 1);   /* marked powers breach defenses and power plants */
    t.hp -= dmg * m; t.hitT = G.t;
    if (t.kind === 'unit' && t.def.tags.includes('veh') && !isAir(t)) {
      if (w.shock) { t.cd = Math.max(t.cd, w.shock); t.cd2 = Math.max(t.cd2 || 0, w.shock); t.shockT = G.t + w.shock; G.fx.stun(t); }   /* HJ-12 crew shock */
      if (typeof w.burn === 'number') { t.burnT = G.t + w.burn; t.burnBy = src && src.alive ? src.id : 0; }   /* RPG fire */
    }
    if (w.pin && t.kind === 'unit' && t.def.armor === 'inf' && t.hp > 0 && !(G.t < (t.pinT || -9) + 2)) { t.pinT = G.t + w.pin; t.cd = Math.max(t.cd, w.pin); t.cd2 = Math.max(t.cd2 || 0, w.pin); G.fx.stun(t); }   /* Msta suppression */
    if (t.def.smoke && t.hp > 0 && t.hp < t.maxHp * .6 && !(t.smkCd > G.t)) smoke(t);
    if (pl) {
      if (src && src.alive) { pl.alert = { x: t.x, z: t.z, t: G.t, bld: t.kind === 'bld', sx: src.x, sz: src.z }; if (src.id && t.kind === 'unit') react(t, src); }
      if (G.t - pl.warnT > 12 && (t.kind === 'bld' || t.def.role)) { pl.warnT = G.t; G.ev.push({ k: 'attacked', p: t.p, x: t.x, z: t.z }); }
    }
    if (t.hp <= 0) kill(t, src);
  }
  const canHurt = (a, b) => canW(a.def.w, b) || canW(a.def.w2, b);
  /* a unit under fire turns on its attacker if it can reach it, and steps out of the way if it cannot */
  function react(t, src) {
    const d = t.def, ot = t.o.t; if (t.in || d.role || d.auton || d.fw || (ot !== 'idle' && ot !== 'guard' && ot !== 'amove')) return;
    if (d.w && pickW(t, src) >= 0 && G.sees(t.team, src)) {
      const cur = t.tgt && G.byId.get(t.tgt);
      if (!cur || !cur.alive || (cur !== src && !canHurt(cur, t))) t.tgt = src.id;
      t.retT = G.t + 8;
    } else if (ot === 'idle' && !d.fly && !(t.dgT > G.t) && src.x != null) {
      t.dgT = G.t + 6; const L = hyp(t.x - src.x, t.z - src.z) || 1, a = Math.atan2(t.z - src.z, t.x - src.x) + (rng() - .5) * 1.2;
      let x = clamp(t.x + Math.cos(a) * 13, -HALF + 6, HALF - 6), z = clamp(t.z + Math.sin(a) * 13, -HALF + 6, HALF - 6); const inf = d.armor === 'inf';
      if (!free(cellAt(x, z), inf)) { const c = nearFree(M.cellC(x), M.cellC(z), inf, 8); if (c < 0) return; x = M.cwx(c % N); z = M.cwx(c / N | 0); }
      t.tgt = 0; t.o = { t: 'move', x, z }; reqPath(t, x, z);
    }
  }
  /* ground left burning by a superweapon: hurts everything hostile inside twice a second until it dies down */
  const FIRE = { type: 'thermo', splash: 1 };
  function ignite(x, z, r, dps, dur, team, src) { const zn = { id: G.nid++, x, z, y: gy(x, z), r, dps, t0: G.t, until: G.t + dur, team, src }; G.zones.push(zn); G.fx.ignite(zn); }
  function updZones() { let n = 0; for (const zn of G.zones) { if (zn.until <= G.t) continue; G.zones[n++] = zn; blast(zn.x, zn.z, zn.r, zn.dps * .5 * Math.min(1, (zn.until - G.t) / 4 + .35), FIRE, zn.team, zn.src); } G.zones.length = n; }
  function blast(x, z, r, dmg, w, team, src, y) {
    near(x, z, r + 6, t => {
      if (!t.alive || t.team === team || t.def.neutral) return;
      if (isAir(t) && (y == null || Math.abs(gy(t.x, t.z) + t.h - y) > r)) return;
      const dd = hyp(t.x - x, t.z - z) - t.r * .6; if (dd > r) return;
      hurt(t, dmg, w, src, 1 - .6 * Math.max(0, dd) / r);
    });
  }
  G.blast = blast;

  /* ---------- weapons ---------- */
  const PSPD = { shell: 120, missile: 46, rocket: 44, arc: 32, scud: 30 };
  function shoot(o) { const p = { id: G.nid++, t: 0, ...o }; p.px = p.x; p.py = p.y; p.pz = p.z; G.projs.push(p); G.fx.proj(p); return p; }
  G.shoot = shoot;
  const lastStand = e => e.def.last && e.hp < e.maxHp * .35;
  const raidable = d => !!(d.role || d.sup || d.heal || d.tags.includes('arty'));
  G.raidable = raidable;
  const rof = e => (e.rofM || 1) * (lastStand(e) ? 1.4 : 1);
  /* a T-55 that has sat still for a few seconds is hull down: harder to hit and shooting a little farther */
  const hullDown = e => !(e.v > .5) && G.t - (e.mvT != null ? e.mvT : e.born) > 3;
  /* barracks infantry left in place entrenches: faster next to a digging engineer or in a sandbag line, gone the moment it moves */
  const dug = e => !!e.def.dig && !e.in && !(e.v > .5) && G.t - (e.mvT != null ? e.mvT : e.born) >= (e.covT > G.t || e.bagT > G.t ? DIG.fast : DIG.t);
  G.dug = dug;
  /* Humvee smoke launchers: once badly hurt, it screens itself and everything close by; direct fire into the cloud does half damage */
  const SMOKE_CD = 30;
  function smoke(e) {
    e.smkCd = G.t + SMOKE_CD; G.fx.boom(e.x, gy(e.x, e.z), e.z, 6, 'smoke');
    near(e.x, e.z, 8, t => { if (t.alive && t.team === e.team && t.kind === 'unit' && !isAir(t) && d2(e, t) < 7) t.smkT = G.t + 6; });
  }
  /* lob something along an arc and let it go off where it lands (grenades, dead man's switch) */
  function lob(src, x, y, z, tx, tz, dmg, w) {
    const L = hyp(tx - x, tz - z), dur = Math.max(.05, L / PSPD.arc);
    return shoot({ k: 'arc', vis: 'arc', x, y, z, sx: x, sy: y, sz: z, tx, ty: gy(tx, tz), tz, dur, arc: L * .35, dmg, w, src: src.alive ? src.id : 0, p: src.p, team: src.team });
  }
  function muzzleOf(e) {
    const a = e.tur || e.kind === 'bld' ? e.trot : e.rot, L = e.kind === 'bld' ? 2 : e.r * .9;
    return [e.x + Math.sin(a) * L, (e.kind === 'bld' ? e.gh : gy(e.x, e.z)) + e.h + (e.kind === 'bld' ? 2 : e.def.fly ? -.2 : e.def.armor === 'inf' ? 1.3 : 1.7), e.z + Math.cos(a) * L];
  }
  const wr = (e, w, T) => w.range * (e.rangeM || 1) * (e.garR || 1) * (e.def.hull && hullDown(e) ? 1.1 : 1) * (e.p >= 0 && G.players[e.p].ch === 'prec' ? 1.12 : 1) * (T && e.def.link && painted(T, e.team) ? 1.2 : 1) * (T && !e.def.fly && !isAir(T) && gy(e.x, e.z) - gy(T.x, T.z) > 2.2 ? 1.15 : 1);
  function aps(T) { if ((T.kit !== 'aps' && !T.def.aps) || T.apsT > G.t) return false; T.apsT = G.t + (T.kit === 'aps' ? 12 : T.def.aps); G.fx.intercept(T.x, gy(T.x, T.z) + T.h + 2.2, T.z, T); return true; }
  function fire(e, wi, T) {
    const d = e.def, w = wi ? d.w2 : d.w, ck = wi ? 'cd2' : 'cd';
    if ((w.minRange || w.range >= 40) && !(e.scootT > G.t) && !(e.cbT > G.t)) {
      let seen = 0; for (const c of G.cbrs) if (c.team !== e.team && hyp(c.x - e.x, c.z - e.z) < c.r) { cbrHit(c.team, e, 15); seen = 1; }
      for (const tm of teams) if (tm !== e.team && cbrOf[tm] && !G.sees(tm, e)) { cbrHit(tm, e, 15); seen = 1; }
      if (seen) e.cbT = G.t + 5;
    }
    const salvo = w.burst && !e.bl;
    if (w.burst) { if (!e.bl) e.bl = w.burst; e.bl--; e[ck] = e.bl > 0 ? w.burstGap : w.reload / rof(e); if (!e.bl && d.scoot) e.scootT = G.t + d.scoot; } else e[ck] = w.reload / rof(e);
    if (d.ramp) { e.rampN = e.rampId === T.id ? Math.min(d.ramp, (e.rampN || 0) + 1) : 0; e.rampId = T.id; }   /* Guardian laser heats up on one target */
    const amb = d.ghillie && !(e.v > .5) && G.t - e.fireT > 8;   /* the first shot after lying in wait is aimed: double damage */
    e.fireT = G.t; e.fireW = wi;
    const dmg = w.dmg * (e.dmgM || 1) * RANKS[e.vet].dmg * (amb ? 2 : 1) * (d.ramp ? 1 + .15 * e.rampN : 1), [mx, my, mz] = muzzleOf(e);
    if (d.ghillie) { G.fx.tracer(e, T, w, mx, my, mz); hurt(T, dmg, w, e); snipeHit(e, T, amb); return; }
    if (w.proj === 'tunnel') { e.digT = G.t + w.dig; G.fx.dig(e, T, w.dig); G.ev.push({ k: 'dig', p: T.p, by: e.p, x: T.x, z: T.z, name: T.def.name }); after(w.dig, () => { if (!e.alive || !T.alive) return; G.fx.boom(T.x, gy(T.x, T.z), T.z, 5, 'he'); hurt(T, dmg * (T.def.role === 'power' ? 1.5 : 1), w, e); }); return; }
    G.fx.muzzle(e, wi, w);
    if (w.proj === 'tracer') {
      G.fx.tracer(e, T, w, mx, my, mz); hurt(T, dmg, w, e);
      if (w.prox && isAir(T)) near(T.x, T.z, w.prox + 3, o => { if (o !== T && o.alive && o.team !== e.team && isAir(o) && d2(o, T) < w.prox) hurt(o, dmg * .5, w, e); });   /* Tunguska proximity fuze */
      return;
    }
    if (w.proj === 'beam' || w.proj === 'pulse' || w.proj === 'plant') { G.fx.beam(e, T, w, mx, my, mz); hurt(T, dmg, w, e); if (w.steal) siphon(e, T, w.steal); if (d.hack && !e.in && canTurn(T, e.team)) { e.hk = T.id; if (!(G.t - T.hkT < 1.5)) G.ev.push({ k: 'hack', p: T.p, by: e.p, x: T.x, z: T.z, name: T.def.name, s: d.hack }); } return; }
    const air = isAir(T), ty = (T.kind === 'bld' ? T.gh + 1.5 : gy(T.x, T.z) + T.h + 1);
    let k = w.proj; if (k === 'rocket' && (air || w.range < 26)) k = 'missile';
    if (k === 'shell' || k === 'missile') {
      const p = shoot({ k, vis: w.proj, x: mx, y: my, z: mz, tgt: T.id, tx: T.x, ty, tz: T.z, spd: PSPD[k] * (d.jet ? 1.5 : 1), dmg, w, src: e.id, p: e.p, team: e.team, air });
      if (k === 'missile' && !air && T.ecmT > G.t && !w.tandem && rng() < .3) { p.tgt = 0; p.tx = T.x + (rng() - .5) * 14; p.tz = T.z + (rng() - .5) * 14; p.ty = gy(p.tx, p.tz); G.fx.flare(T); }   /* spoofed by a TLS jammer */
      else if (k === 'missile' && !w.noflare && T.def.jet && T.st !== 'park' && !(T.flT > G.t)) { T.flT = G.t + (G.players[T.p] && G.players[T.p].flare ? 1.6 : 3.2); p.tgt = 0; p.air = true; p.tx = T.x + (rng() - .5) * 16; p.tz = T.z + (rng() - .5) * 16; p.ty = ty - 5; G.fx.flare(T); }
    }
    else {
      if (d.split && w.burst && !air) T = splitTarget(e, T, w.burst - e.bl);
      const gd = d.excal && !air && (e.shN = (e.shN || 0) + 1) % d.excal === 0;   /* every third Paladin shell is guided */
      const sp = (gd ? 0 : w.spread || (k === 'scud' ? 0 : 1.6)) * (T.gpsT > G.t && !d.igps ? 2 : 1) + (T.gpsT > G.t && !d.igps ? 3 : 0), a = rng() * TAU, rr = Math.sqrt(rng()) * sp, tx = T.x + Math.cos(a) * rr + (gd ? 0 : (T.vx || 0) * .6), tz = T.z + Math.sin(a) * rr + (gd ? 0 : (T.vz || 0) * .6);
      const L = hyp(tx - mx, tz - mz), dur = Math.max(1, L / PSPD[k]);
      const p = shoot({ k, vis: k, x: mx, y: my, z: mz, sx: mx, sy: my, sz: mz, tx, ty: gy(tx, tz), tz, dur, arc: k === 'scud' ? Math.min(60, L * .7) : k === 'arc' ? L * .3 : L * .16, dmg, w, src: e.id, p: e.p, team: e.team });
      if (d.link && d.tags.includes('arty') && T.kind === 'bld' && T.pT && T.pT[e.team] > G.t) p.nopd = 1;   /* GPS-guided onto a marked building: point defense cannot pick it off */
      if (salvo && d.swb && !air && G.players[e.p].up[d.swb.up]) for (let i = 0; i < d.swb.n; i++) { const m = addUnit(d.swb.id, e.p, e.x, e.z, e.rot); m.h = 3; G.players[e.p].stats.built--; m.tgt = T.id; m.o = { t: 'attack', tgt: T.id }; G.fx.spawn(m); }
      if (w.flare) { const team = e.team; p.onHit = q => G.reveal.push({ team, x: q.x, z: q.z, r: w.flare, until: G.t + 8 }); }
      if (gd && T.kind === 'unit') p.home = T.id;
      if (Array.isArray(w.burn)) p.burn = w.burn;
      if (w.nopd) p.nopd = 1;
    }
  }
  /* HIMARS spreads one salvo over the enemies around its target, one rocket each in turn */
  function splitTarget(e, T, i) {
    const ts = [T]; near(T.x, T.z, 14, t => { if (t !== T && t.alive && t.team !== e.team && t.p >= 0 && !isAir(t) && t.def.role !== 'derrick' && d2(t, T) < 9 && G.sees(e.team, t)) ts.push(t); });
    if (ts.length > 1) { const rest = ts.slice(1).sort((a, b) => a.id - b.id); ts.length = 1; ts.push(...rest); }
    return ts[(i - 1 + ts.length) % ts.length];
  }
  /* the cyber specialist's pulse on a building also drains the owner's account */
  function siphon(e, T, max) {
    const v = G.players[T.p], pl = G.players[e.p]; if (!v || !pl || T.kind !== 'bld' || T.team === e.team || !(T.off > G.t)) return;
    const amt = Math.min(max, Math.floor(v.credits / 10) * 10); if (amt <= 0) return;
    v.credits -= amt; pl.credits += amt; pl.stats.earned += amt; G.fx.cash(e, amt); G.ev.push({ k: 'siphon', p: e.p, v: T.p, amt });
  }
  /* a sniper's hit marks the target for datalinked fire, and pins surviving infantry: they hit the dirt and cannot shoot back for a moment */
  function snipeHit(e, T, amb) {
    if (!T.alive || T.p < 0) return;
    (T.pT || (T.pT = {}))[e.team] = G.t + 10;
    if (T.kind === 'unit' && T.def.armor === 'inf') { T.pinT = G.t + 2.5; T.cd = Math.max(T.cd, 2.5); T.cd2 = Math.max(T.cd2 || 0, 2.5); G.fx.stun(T); }
    if (amb) G.ev.push({ k: 'snipe', p: e.p, x: T.x, z: T.z });
  }
  function updProjs() {
    const P = G.projs; let n = 0;
    for (let i = 0; i < P.length; i++) {
      const p = P[i]; if (p.dead) continue; p.px = p.x; p.py = p.y; p.pz = p.z; p.t += DT; let hit = false;
      if (p.dur) {
        const u = Math.min(1, p.t / p.dur);
        if (p.home) { const T = G.byId.get(p.home); if (T && T.alive && !isAir(T)) { p.tx = T.x; p.tz = T.z; p.ty = gy(T.x, T.z); } }
        p.x = p.sx + (p.tx - p.sx) * u; p.z = p.sz + (p.tz - p.sz) * u; p.y = p.sy + (p.ty - p.sy) * u + p.arc * 4 * u * (1 - u);
        hit = u >= 1;
      } else {
        const T = p.tgt && G.byId.get(p.tgt);
        if (T) { p.tx = T.x; p.tz = T.z; p.ty = T.kind === 'bld' ? T.gh + 1.5 : gy(T.x, T.z) + T.h + 1; }
        const dx = p.tx - p.x, dy = p.ty - p.y, dz = p.tz - p.z, L = hyp3(dx, dy, dz), s = p.spd * DT;
        if (L <= s + .5 || p.t > 8) { p.x = p.tx; p.y = p.ty; p.z = p.tz; hit = true; } else { p.x += dx / L * s; p.y += dy / L * s; p.z += dz / L * s; }
      }
      if (hit) {
        const src = p.src > 0 ? G.byId.get(p.src) : p.src ? p.ps || G.players[p.p].psrc : null, T = p.tgt && G.byId.get(p.tgt);
        if (p.w.splash && !p.air) blast(p.x, p.z, p.w.splash, p.dmg, p.w, p.team, src);
        else if (T && T.alive) { if (p.w.tandem || !aps(T)) hurt(T, p.dmg, p.w, src); }
        if (p.burn) ignite(p.x, p.z, p.burn[0], p.burn[1], p.burn[2], p.team, src);
        G.fx.impact(p, !!(T && T.alive));
        if (p.onHit) p.onHit(p);
      } else P[n++] = p;
    }
    P.length = n;
  }
  function updPD() {
    for (const e of G.pds) {
      if (!e.alive || e.pdT > G.t || e.off > G.t) continue; const pd = e.pdDef || e.def.pd;
      for (const p of G.projs) {
        if (p.dead || p.nopd || p.team === e.team || p.k === 'shell' || p.k === 'missile' || hyp(p.x - e.x, p.z - e.z) > pd.range) continue;
        e.pdT = G.t + pd.reload; e.trot = Math.atan2(p.x - e.x, p.z - e.z); e.fireT = G.t; G.fx.pd(e, p);
        p.pdh = (p.pdh || (p.k === 'scud' ? pd.scud || 3 : 1)) - 1; if (p.pdh <= 0) { p.dead = true; G.fx.intercept(p.x, p.y, p.z, null); }
        if (pd.mag) { e.pdN = (e.pdN == null ? pd.mag : e.pdN) - 1; if (e.pdN <= 0) { e.pdN = pd.mag; e.pdT = G.t + pd.rearm; e.pdR = e.pdT; } }   /* magazine empty: a salvo that outlasts it gets through while it reloads */
        break;
      }
    }
  }
  G.pds = [];

  /* ---------- movement ---------- */
  function halt(e) { e.path = null; e.pr = null; e.gx = null; }
  function setIdle(e) { halt(e); e.o = { t: 'idle', ax: e.x, az: e.z }; }
  function goto(e, x, z, goalR, grp) { if (e.def.fly) { e.gx = x; e.gz = z; } else reqPath(e, x, z, goalR, grp); }
  const moving = e => (e.def.fly ? e.gx != null : !!(e.path || e.pr));
  function stepGround(e) {
    const d = e.def, inf = d.armor === 'inf';
    if (!e.path) { e.v = Math.max(0, e.v - e.speed * 4 * DT); return !e.pr; }
    const tx = e.path[e.pi], tz = e.path[e.pi + 1], dx = tx - e.x, dz = tz - e.z, L = hyp(dx, dz), last = e.pi + 2 >= e.path.length;
    if (L < (last ? .9 : 1.8)) { e.pi += 2; if (e.pi >= e.path.length) { e.path = null; return true; } return false; }
    if (last && L < 16 && (e.o.t === 'move' || e.o.t === 'amove') && (G.tick + e.id) % 3 === 0) {
      let hit = false; near(e.x, e.z, e.r + 3, o => { if (!hit && o !== e && o.kind === 'unit' && o.p === e.p && !o.def.fly && !moving(o) && hyp(o.x - e.x, o.z - e.z) < (e.r + o.r) * 1.12 && hyp(o.x - tx, o.z - tz) < L + 1) hit = true; });
      if (hit) { e.path = null; return true; }
    }
    const want = Math.atan2(dx, dz), df = Math.abs(angDiff(want, e.rot));
    e.rot = turnTo(e.rot, want, d.turn * DT);
    let sp = e.speed * (inf ? 1 : df > 1 ? 0 : df > .5 ? .45 : 1) * (e.scootT > G.t ? 1.4 : 1) * (e.wireT > G.t ? .4 : 1);
    if (!inf && M.fieldAt(M.fRoad, e.x, e.z) < .5) sp *= 1.15;
    if (last) sp = Math.min(sp, Math.max(2.5, L * 3));
    e.v += clamp(sp - e.v, -e.speed * 4 * DT, e.speed * 2 * DT);
    const mx = Math.sin(e.rot) * e.v * DT, mz = Math.cos(e.rot) * e.v * DT, here = free(cellAt(e.x, e.z), inf);
    let nx = e.x + mx, nz = e.z + mz;
    if (here && !free(cellAt(nx, nz), inf)) { if (free(cellAt(nx, e.z), inf)) nz = e.z; else if (free(cellAt(e.x, nz), inf)) nx = e.x; else { nx = e.x; nz = e.z; } }
    const mv = hyp(nx - e.x, nz - e.z); e.x = nx; e.z = nz;
    if (mv < e.speed * DT * .25 && df < 1) {
      if (++e.stuck > 40) {
        e.stuck = 0;
        if (hyp(e.dx - e.x, e.dz - e.z) < 5 + e.r * 2) { e.path = null; return true; }
        e.rep = (e.rep || 0) + 1; if (e.rep > 4) { e.rep = 0; e.path = null; return true; }
        const pr = e.path, gx = pr[pr.length - 2], gz = pr[pr.length - 1]; e.path = null; if (!e.pr) G.pathQ.push(e); e.pr = { x: gx, z: gz, goalR: 0, grp: null };
      }
    } else if (e.stuck > 0) e.stuck--;
    return false;
  }
  function stepHeli(e, face) {
    const d = e.def; let wx = 0, wz = 0, arrived = true;
    if (e.gx != null) {
      const dx = e.gx - e.x, dz = e.gz - e.z, L = hyp(dx, dz);
      if (L < 1.2) e.gx = null; else { const s = Math.min(e.speed, L * 1.6 + 1.5); wx = dx / L * s; wz = dz / L * s; arrived = false; }
    }
    const acc = e.speed * 1.6 * DT; e.vx += clamp(wx - e.vx, -acc, acc); e.vz += clamp(wz - e.vz, -acc, acc);
    e.x = clamp(e.x + e.vx * DT, -HALF + 4, HALF - 4); e.z = clamp(e.z + e.vz * DT, -HALF + 4, HALF - 4);
    e.v = hyp(e.vx, e.vz);
    const want = face != null ? face : e.v > 1.5 ? Math.atan2(e.vx, e.vz) : e.rot; e.rot = turnTo(e.rot, want, d.turn * DT);
    e.h += clamp(d.alt - e.h, -6 * DT, 5 * DT);
    return arrived;
  }
  function stepFw(e, wx, wz, speedK = 1) {
    const d = e.def, want = Math.atan2(wx - e.x, wz - e.z);
    e.rot = turnTo(e.rot, want, d.turn * DT); e.v += clamp(e.speed * speedK - e.v, -e.speed * DT, e.speed * .8 * DT);
    e.vx = Math.sin(e.rot) * e.v; e.vz = Math.cos(e.rot) * e.v; e.x += e.vx * DT; e.z += e.vz * DT;
    e.bank = angDiff(want, e.rot);
  }
  function loiter(e, cx, cz, R) {
    const dx = e.x - cx, dz = e.z - cz, L = hyp(dx, dz) || 1, a = Math.atan2(dz, dx) + (L > R * 1.6 ? 0 : .9 * (R / Math.max(L, R * .6)));
    stepFw(e, L > R * 1.6 ? cx : cx + Math.cos(a) * R, L > R * 1.6 ? cz : cz + Math.sin(a) * R, .75);
  }
  function separate() {
    for (const e of G.ents) {
      if (e.kind !== 'unit' || e.def.fw || (e.def.jet && e.st === 'park')) continue;
      const air = e.def.fly, inf = e.def.armor === 'inf'; let px = 0, pz = 0;
      near(e.x, e.z, e.r + 2.4, o => {
        if (o === e || o.kind !== 'unit' || !!o.def.fly !== !!air || o.def.fw) return;
        const dx = e.x - o.x, dz = e.z - o.z, L = hyp(dx, dz), min = (e.r + o.r) * (air ? 1.1 : inf ? .92 : 1.15);
        if (L >= min) return;
        const k = (min - L) / min * (moving(e) && !moving(o) ? .25 : .5);
        if (L < .01) { px += ((e.id * 7) % 5 - 2) * .1; pz += ((e.id * 3) % 5 - 2) * .1; } else { px += dx / L * k; pz += dz / L * k; }
      });
      if (!px && !pz) continue;
      const nx = e.x + clamp(px, -.35, .35), nz = e.z + clamp(pz, -.35, .35);
      if (air || free(cellAt(nx, nz), inf) || !free(cellAt(e.x, e.z), inf)) { e.x = clamp(nx, -HALF + 4, HALF - 4); e.z = clamp(nz, -HALF + 4, HALF - 4); }
    }
  }

  /* ---------- combat ---------- */
  function pickW(e, T) { const d = e.def; return canW(d.w, T) ? 0 : canW(d.w2, T) ? 1 : -1; }
  function acquire(e, range, ax, az, lim, area) {
    let best = null, bs = 1e9; const d = e.def, minR = d.w && d.w.minRange || 0;
    near(area ? ax : e.x, area ? az : e.z, (area ? lim : range) + 6, t => {
      if (!t.alive || t.team === e.team || (t.p < 0 && !(t.occ >= 0)) || t.def.role === 'derrick' || t.def.obst || !G.sees(e.team, t)) return;
      const wi = canW(d.w, t) ? d.w : canW(d.w2, t) ? d.w2 : null; if (!wi) return;
      if (e.spy && t.kind === 'unit') return;   /* a spy does not give itself away pulsing vehicles unless told to */
      if (t.def.disg && !(t.dT && t.dT[e.team] > G.t) && !(t.pT && t.pT[e.team] > G.t) && hyp(t.x - e.x, t.z - e.z) > t.def.disg) return;   /* passes for a supply pickup until it is close */
      const dd = hyp(t.x - e.x, t.z - e.z) - t.r * .7; if (dd < minR) return;
      if (!area && dd > (d.link && painted(t, e.team) ? range * 1.2 : range)) return;
      if (lim != null && hyp(t.x - ax, t.z - az) - t.r > lim) return;
      let s = (dd + 6) / (.2 + Math.min(1.2, DMG[wi.type][t.def.armor]));
      const thr = canHurt(t, e);
      if (t.def.bait) s *= .5; else if (t.kind === 'bld') s *= t.def.w ? (thr ? 1 : 1.5) : 2.2; else if (!t.def.w) s *= 1.4; else if (thr) s *= .7;
      if (t.tgt === e.id) s *= .75;
      if (t.hp < t.maxHp * .35) s *= .85;
      if (t.id === e.tgt) s *= .7;
      if (s < bs) { bs = s; best = t; }
    });
    return best;
  }
  function tryFire(e, T, aligned) {
    const d = e.def, dd = d2(e, T) - T.r * .7; let any = false;
    for (let wi = 0; wi < 2; wi++) {
      const w = wi ? d.w2 : d.w; if (!canW(w, T)) continue;
      if (dd > wr(e, w, T) || (w.minRange && dd < w.minRange)) continue;
      any = true; if (aligned && e[wi ? 'cd2' : 'cd'] <= 0) fire(e, wi, T);
    }
    return any;
  }
  function aim(e, T) {
    const a = Math.atan2(T.x - e.x, T.z - e.z);
    if (e.tur) { e.trot = turnTo(e.trot, a, 3.6 * DT); return Math.abs(angDiff(a, e.trot)) < .1; }
    if (!e.def.fly) e.rot = turnTo(e.rot, a, Math.max(4, e.def.turn) * DT);
    return Math.abs(angDiff(a, e.rot)) < .22;
  }
  function engage(e, T, chase) {
    const d = e.def, wi = pickW(e, T); if (wi < 0) { e.tgt = 0; return false; }
    const w = wi ? d.w2 : d.w, range = wr(e, w, T), dd = d2(e, T) - T.r * .7, fly = d.fly;
    if (w.type === 'kamikaze') {
      goto(e, T.x, T.z); if (fly) stepHeli(e); else stepGround(e);
      if (dd < w.range) { G.fx.boom(e.x, gy(e.x, e.z) + e.h, e.z, w.splash, 'he'); if (!aps(T)) blast(e.x, e.z, w.splash, w.dmg * e.dmgM, w, e.team, e, isAir(T) ? gy(T.x, T.z) + T.h : null); if (w.burn && !isAir(T)) ignite(e.x, e.z, w.burn[0], w.burn[1], w.burn[2], e.team, G.players[e.p].psrc); kill(e, null); }
      return true;
    }
    if (dd > range * .96) {
      if (!chase) { if (fly) stepHeli(e); return false; }
      if (fly) { e.gx = T.x; e.gz = T.z; stepHeli(e); }
      else {
        const idle = !moving(e) && !(G.t - e.nwT < 1);
        if ((G.tick + e.id) % 20 === 0 || idle) { if (!e.cgx || hyp(e.cgx - T.x, e.cgz - T.z) > 3 || !moving(e)) { e.cgx = T.x; e.cgz = T.z; reqPath(e, T.x, T.z, T.kind === 'bld' ? Math.ceil(Math.max(T.def.size, T.def.deep || 0) / 2) + 1 : 0); } }
        stepGround(e);
      }
      if (e.tur) { aim(e, T); }
      return true;
    }
    if (w.minRange && dd < w.minRange) { if (fly) stepHeli(e); else stepGround(e); return false; }
    if (fly) { e.gx = null; stepHeli(e, Math.atan2(T.x - e.x, T.z - e.z)); } else { halt(e); e.v = Math.max(0, e.v - e.speed * 4 * DT); }
    tryFire(e, T, aim(e, T));
    return true;
  }
  function target(e) {
    let T = e.tgt ? G.byId.get(e.tgt) : null;
    if (T && (!T.alive || T.team === e.team || !G.sees(e.team, T))) { T = null; e.tgt = 0; }
    return T;
  }
  function updCombat(e) {
    const d = e.def, o = e.o, fly = d.fly, step = () => (fly ? stepHeli(e) : stepGround(e));
    if (!d.w) { if (step() && o.t !== 'idle') setIdle(e); return; }
    let T = target(e);
    const R = wr(e, d.w, null), ph = (G.tick + e.id) % 27, scan = ph % 9 === 0, look = T ? ph === 13 : scan;
    switch (o.t) {
      case 'attack': {
        const F = G.byId.get(o.tgt);
        if (!F || !F.alive || F.team === e.team) { e.tgt = 0; setIdle(e); break; }
        e.tgt = F.id; if (!engage(e, F, true)) { /* cannot hit */ if (pickW(e, F) < 0) setIdle(e); }
        break;
      }
      case 'move': {
        if (e.tur) { if (scan && !T) { T = acquire(e, R); if (T) e.tgt = T.id; } if (T) tryFire(e, T, aim(e, T)); else e.trot = turnTo(e.trot, e.rot, 2.4 * DT); }
        if (step()) setIdle(e);
        break;
      }
      case 'amove': {
        if (look) { const n = acquire(e, Math.max(R, Math.min(e.sight, R + 8))); if (n) { T = n; e.tgt = n.id; } }
        if (T) { engage(e, T, true); e.ch = 1; }
        else { if (e.ch || !moving(e)) { e.ch = 0; if (hyp(o.x - e.x, o.z - e.z) > 3 && !(e.nwT && e.nwx === o.x && e.nwz === o.z)) goto(e, o.x, o.z); else { setIdle(e); break; } } if (step()) setIdle(e); if (e.tur) e.trot = turnTo(e.trot, e.rot, 2.4 * DT); }
        break;
      }
      default: {
        /* idle units hold an anchor and guards hold an area: both go after what they can see and come back */
        const arty = d.w.minRange > 0, gd = o.t === 'guard', ax = gd ? o.x : o.ax, az = gd ? o.z : o.az, hx = gd ? o.hx : o.ax, hz = gd ? o.hz : o.az;
        const lim = gd ? o.r : R + (e.retT > G.t ? 40 : 14);
        if (look) { const n = gd ? acquire(e, 0, ax, az, lim, true) : acquire(e, arty ? R : Math.max(R, e.sight * .9), ax, az, lim); if (n) { T = n; e.tgt = n.id; } }
        if (T && hyp(T.x - ax, T.z - az) - T.r > lim + 4) { T = null; e.tgt = 0; }
        if (T) { engage(e, T, gd || !arty); e.ch = 1; break; }
        if (e.ch) { e.ch = 0; if (hyp(e.x - hx, e.z - hz) > 4) goto(e, hx, hz); else halt(e); }
        step(); if (e.tur) e.trot = turnTo(e.trot, e.rot, 2.4 * DT);
      }
    }
  }

  /* ---------- fixed wing ---------- */
  function freeSlot(pl, pref) {
    const afs = G.ents.filter(b => b.alive && b.kind === 'bld' && b.p === pl.i && b.def.role === 'airfield' && b.done);
    if (pref && afs.includes(pref)) { afs.splice(afs.indexOf(pref), 1); afs.unshift(pref); }
    for (const b of afs) { const used = new Set(); for (const u of G.ents) if (u.alive && u.home === b.id) used.add(u.slot); for (const it of b.q) if (U[it.id].jet) used.add(it.slot); for (let i = 0; i < 4; i++) if (!used.has(i)) return [b, i]; }
    return null;
  }
  function updJet(e) {
    const d = e.def, o = e.o, pl = G.players[e.p];
    let home = e.home ? G.byId.get(e.home) : null;
    if (e.st === 'park') {
      if (!home || !home.alive) { e.st = 'air'; e.h = 2; e.home = 0; return; }
      const s = SLOT(home, e.slot); e.x = s.x; e.z = s.z; e.rot = s.rot; e.h = 0; e.v = 0; e.vx = e.vz = 0;
      if (e.ammo < e.maxAmmo && (e.rearm = (e.rearm || 0) + DT) > 1.4) { e.rearm = 0; e.ammo++; }
      if (e.hp < e.maxHp) e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .04 * DT);
      if (o.t !== 'idle' && o.t !== 'rtb' && e.ammo > 0) { e.st = 'air'; e.v = e.speed * .35; G.fx.takeoff(e); } else if (o.t !== 'idle' && e.ammo > 0) e.o = { t: 'idle' };
      else if (e.ammo >= Math.min(2, e.maxAmmo) && e.hp > e.maxHp * .6 && (G.tick + e.id) % 30 === 0 && pl.scramble !== false && !d.sead) {
        /* scramble against anything it can hit near the airfield, aircraft first */
        let T = null, bd = 1e9; near(home.x, home.z, 75, t => { if (t.alive && t.team !== e.team && t.p >= 0 && t.def.role !== 'derrick' && G.sees(e.team, t) && pickW(e, t) >= 0) { const dd = d2(t, home); if (dd > 75) return; const s = dd * (isAir(t) ? .4 : t.def.w ? 1 : 2.5); if (s < bd) { bd = s; T = t; } } });
        if (T) e.o = { t: 'attack', tgt: T.id, auto: 1 };
      }
      return;
    }
    e.h += clamp(d.alt - e.h, -8 * DT, 9 * DT);
    if (o.t === 'rtb' || e.ammo <= 0 || e.hp < e.maxHp * .35) {
      if (o.t !== 'rtb') e.o = { t: 'rtb' };
      if (!home || !home.alive) { const fs = freeSlot(pl, null); if (fs) { home = fs[0]; e.home = home.id; e.slot = fs[1]; } else { e.home = 0; const hq = pl.hq && pl.hq.alive ? pl.hq : pl; loiter(e, hq.x != null ? hq.x : pl.sx, hq.z != null ? hq.z : pl.sz, 22); if ((e.orb = (e.orb || 0) + DT) > 40) kill(e, null); return; } }
      const s = SLOT(home, e.slot), dd = hyp(s.x - e.x, s.z - e.z);
      if (dd < 34) { e.h = Math.min(e.h, Math.max(0, (dd - 3) / 31) * d.alt + .01); stepFw(e, s.x, s.z, clamp(dd / 34, .28, 1)); if (dd < 3.5) { e.st = 'park'; e.o = { t: 'idle' }; e.tgt = 0; G.fx.landed(e); } }
      else stepFw(e, s.x, s.z);
      return;
    }
    let T = null;
    if (o.t === 'attack') {
      T = G.byId.get(o.tgt);
      if (!T || !T.alive || T.team === e.team || pickW(e, T) < 0) {
        if (d.sead) { e.tgt = 0; e.o = { t: 'move', x: e.x, z: e.z, arr: 15 }; return; }   /* target gone: circle a moment for a new one rather than spend a missile on whatever is near */
        T = acquire(e, 46); if (T) o.tgt = T.id; else { e.o = { t: 'rtb' }; return; }
      }
    }
    else {
      T = d.sead ? null : target(e); if (!T && !d.sead && (G.tick + e.id) % 9 === 0) { T = acquire(e, 40); if (T) e.tgt = T.id; }
      if (o.t === 'idle') { e.o = { t: 'rtb' }; return; }
    }
    if (T) {
      const dd = d2(e, T), a = Math.atan2(T.x - e.x, T.z - e.z), off = Math.abs(angDiff(a, e.rot));
      if (e.egress > G.t) stepFw(e, e.x + Math.sin(e.rot) * 20, e.z + Math.cos(e.rot) * 20);
      else { stepFw(e, T.x, T.z); if (dd < 9) e.egress = G.t + 2.4; }
      const wi = pickW(e, T), w = wi === 1 ? d.w2 : d.w;
      const sent = d.sead && e.pdId === T.id && e.pdT > G.t ? e.pdDmg : 0;   /* what is already on its way to this target */
      if (wi >= 0 && dd < wr(e, w, T) && off < .5 && e[wi ? 'cd2' : 'cd'] <= 0 && e.ammo > 0 && !(sent >= T.hp)) { fire(e, wi, T); e.ammo--; if (d.sead) { e.pdId = T.id; e.pdT = G.t + dd / (PSPD.missile * 1.5) + .2; e.pdDmg = sent + w.dmg * e.dmgM * RANKS[e.vet].dmg * DMG[w.type][T.def.armor] * (w.bldBonus && T.kind === 'bld' ? w.bldBonus : 1); } }
    } else if (o.x != null) {
      const dd = hyp(o.x - e.x, o.z - e.z);
      if (dd < 16 || o.arr) { o.arr = (o.arr || 0) + DT; loiter(e, o.x, o.z, 14); if (o.arr > (o.t === 'amove' ? 18 : 25)) e.o = { t: 'rtb' }; } else stepFw(e, o.x, o.z);
    } else e.o = { t: 'rtb' };
  }
  function updFw(e) {
    const d = e.def, o = e.o;
    e.h += clamp(d.alt - e.h, -6 * DT, 5 * DT);
    if (o.t === 'drop' || o.t === 'leave') {
      const b = G.byId.get(o.tgt), pl = G.players[e.p];
      if (o.t === 'drop' && (!b || !b.alive)) { o.t = 'leave'; }
      if (o.t === 'drop') { stepFw(e, b.x, b.z); if (d2(e, b) < 7) { const amt = Math.round(d.cost * (pl.ai ? DIFF[pl.ai].inc : 1)); pl.credits += amt; pl.stats.earned += amt; G.fx.cash(b, amt); G.fx.paradrop(b); o.t = 'leave'; } }
      else { stepFw(e, o.x, o.z); if (Math.abs(e.x) > HALF - 6 || Math.abs(e.z) > HALF - 6 || hyp(e.x - o.x, e.z - o.z) < 10) { e.alive = false; e.gone = true; G.byId.delete(e.id); G.fx.die(e); } }
      return;
    }
    if (!d.w) { if (o.t === 'move' || o.t === 'amove') { if (hyp(o.x - e.x, o.z - e.z) < 14) e.o = { t: 'idle', ax: o.x, az: o.z }; else stepFw(e, o.x, o.z); } else loiter(e, o.ax, o.az, 12); return; }
    const kam = d.w.type === 'kamikaze';
    let T = o.t === 'attack' ? G.byId.get(o.tgt) : target(e);
    if (o.t === 'attack' && (!T || !T.alive || T.team === e.team)) { T = null; e.o = { t: 'idle', ax: e.x, az: e.z }; }
    if (!T && o.t !== 'move' && !d.auton && (G.tick + e.id) % 9 === 0) { T = acquire(e, kam ? 30 : e.sight * .8); if (T) e.tgt = T.id; }
    if (T) {
      const dd = d2(e, T) - T.r * .7;
      if (kam) {
        stepFw(e, T.x, T.z); if (dd < 14) e.h = Math.max(1.5, e.h - 12 * DT);
        if (dd < d.w.range) { G.fx.boom(e.x, gy(e.x, e.z) + e.h, e.z, d.w.splash, 'big'); if (!aps(T)) blast(e.x, e.z, d.w.splash, d.w.dmg * e.dmgM, d.w, e.team, e); if (d.w.burn && !isAir(T)) ignite(e.x, e.z, d.w.burn[0], d.w.burn[1], d.w.burn[2], e.team, G.players[e.p].psrc); kill(e, null); }
        return;
      }
      const R = wr(e, d.w, T); loiter(e, T.x, T.z, R * .62);
      if (dd < R && e.cd <= 0 && canW(d.w, T)) fire(e, 0, T);
      if (d.w2 && dd < d.w2.range && e.cd2 <= 0 && canW(d.w2, T)) fire(e, 1, T);
      return;
    }
    const q = e.o;
    if (q.t === 'move' || q.t === 'amove') { if (hyp(q.x - e.x, q.z - e.z) < 14) e.o = { t: 'idle', ax: q.x, az: q.z }; else stepFw(e, q.x, q.z); }
    else loiter(e, q.ax ?? e.x, q.az ?? e.z, 12);
  }

  /* ---------- economy units ---------- */
  function dropFor(e) { let b = null, bd = 1e9; const pl = G.players[e.p]; for (const x of pl.blds) if (x.done && (x.def.role === 'depot' || x.def.role === 'hq')) { const dd = d2(e, x) + (x.def.role === 'hq' ? 6 : 0); if (dd < bd) { bd = dd; b = x; } } return b; }
  function pileFor(e, drop) { let b = null, bd = 1e9; for (const p of G.piles) if (p.amt > 0) { const dd = hyp(p.x - e.x, p.z - e.z) * .4 + (drop ? hyp(p.x - drop.x, p.z - drop.z) : 0); if (dd < bd) { bd = dd; b = p; } } return b; }
  function updHauler(e) {
    const d = e.def, o = e.o, fly = d.fly, step = () => (fly ? stepHeli(e) : stepGround(e)), pl = G.players[e.p];
    if (o.t !== 'haul') { if (step() && o.t === 'move') setIdle(e); return; }
    const cap = Math.round(d.cap * (pl.ch === 'log' && fly ? 1.25 : 1));
    if (o.st === 0) {
      let p = G.piles[o.pile]; if (!p || p.amt <= 0) { p = pileFor(e, dropFor(e)); if (!p) { if (e.carry > 0) { o.st = 2; o.go = 0; } else setIdle(e); return; } o.pile = p.i; o.go = 0; }
      const dd = hyp(p.x - e.x, p.z - e.z);
      if (dd < (fly ? 7 : 5.2)) { halt(e); o.st = 1; o.w = 4; }
      else { if (!o.go || (!moving(e) && (G.tick + e.id) % 30 === 0)) { o.go = 1; const a = Math.atan2(e.z - p.z, e.x - p.x); goto(e, fly ? p.x : p.x + Math.cos(a) * 3.6, fly ? p.z : p.z + Math.sin(a) * 3.6); } step(); }
    } else if (o.st === 1) {
      step(); if ((o.w -= DT) <= 0) { const p = G.piles[o.pile], take = Math.min(cap, p.amt); p.amt -= take; e.carry = take; if (p.amt <= 0) G.fx.pileOut(p); o.st = 2; o.go = 0; }
    } else if (o.st === 2) {
      const b = (o.drop && G.byId.get(o.drop)) || dropFor(e); if (!b || !b.alive) { o.drop = 0; step(); return; }
      o.drop = b.id; const dd = d2(e, b);
      if (fly ? dd < b.r + 3 : atB(e, b)) { halt(e); o.st = 3; o.w = 2.5; }
      else { if (!o.go || (!moving(e) && (G.tick + e.id) % 30 === 0)) { o.go = 1; if (fly) goto(e, b.x, b.z + 1); else reqPath(e, b.x, b.z, Math.ceil(Math.max(b.def.size, b.def.deep || 0) / 2) + 1); } step(); }
    } else {
      step(); if ((o.w -= DT) <= 0) { const amt = Math.round(e.carry * (pl.ai ? DIFF[pl.ai].inc : 1)); pl.credits += amt; pl.stats.earned += amt; G.fx.cash(e, amt); e.carry = 0; o.st = 0; o.go = 0; o.drop = 0; }
    }
  }
  function updBuilder(e) {
    const o = e.o;
    if (o.t === 'build' || o.t === 'repair') {
      const b = G.byId.get(o.tgt);
      if (!b || !b.alive || (o.t === 'build' && b.done) || (o.t === 'repair' && b.hp >= b.maxHp)) { e.work = 0; setIdle(e); return; }
      if (atB(e, b)) {
        halt(e); e.v = 0; e.rot = turnTo(e.rot, Math.atan2(b.x - e.x, b.z - e.z), 4 * DT); e.work = 1;
        if (o.t === 'build') { const pl = G.players[e.p], k = DT / timeOf(pl, b.def) * (b.fastB || 1) * (pl.ai ? Math.max(1, DIFF[pl.ai].prod) : 1); b.bp += k; b.hp = Math.min(b.maxHp, b.hp + b.maxHp * .9 * k); if (b.bp >= 1) finish(b); }
        else b.hp = Math.min(b.maxHp, b.hp + b.maxHp * (G.t - b.hitT < 5 ? .01 : .05) * DT);   /* a fifth of the speed under fire */
      } else { e.work = 0; if (!moving(e)) reqPath(e, b.x, b.z, Math.ceil(Math.max(b.def.size, b.def.deep || 0) / 2) + 1); stepGround(e); }
      return;
    }
    e.work = 0;
    if (stepGround(e) && o.t !== 'idle') setIdle(e);
  }
  function finish(b) {
    b.bp = 1; b.done = true; const pl = G.players[b.p];
    G.fx.built(b); G.ev.push({ k: 'built', p: b.p, name: b.def.name, x: b.x, z: b.z, field: b.def.field || 0 });
    if (b.def.role === 'depot') spawnFrom(b, U[F[pl.f].hauler]);
    if (b.def.role === 'hq') pl.hq = b;
    if (b.def.role === 'super') G.ev.push({ k: 'super', p: b.p, name: b.def.name, x: b.x, z: b.z });
    if (b.def.sat) { b.satT = b.def.sat.launch; b.orbit = 0; G.ev.push({ k: 'satpad', p: b.p, name: b.def.name }); }
  }
  function updCapture(e) {
    const o = e.o, b = G.byId.get(o.tgt);
    if (!b || !b.alive || b.team === e.team) { setIdle(e); return; }
    if (atB(e, b)) {
      const ct = (b.def.capT || 5) / (e.def.raid ? 2 : 1); halt(e); e.v = 0; o.w = (o.w || 0) + DT; b.capP = o.w / ct; b.capBy = e.p;
      if (o.w >= ct) { G.players[e.p].xp += 300; b.p = e.p; b.team = e.team; b.capP = 0; G.fx.capture(b); G.ev.push({ k: 'captured', p: e.p, x: b.x, z: b.z }); setIdle(e); }
    } else { if (!moving(e)) reqPath(e, b.x, b.z, 2); stepGround(e); }
  }

  /* ---------- engineers: clearing mines and obstacles ---------- */
  const SWEEP_R = 14, SWEEP_T = 2;
  /* enemy field works an engineer can take apart once its side has found them */
  const clearable = (e, t) => t.alive && t.kind === 'bld' && t.p >= 0 && t.team !== e.team && (t.def.mine || t.def.wire || t.def.trap || t.def.bags) && G.sees(e.team, t);
  function clearWork(t) { G.fx.boom(t.x, gy(t.x, t.z), t.z, 1.6, 'dust'); t.sold = true; kill(t, null); }
  function updSweep(e) {
    const o = e.o, R2 = (o.r + 2) * (o.r + 2); let T = o.tg ? G.byId.get(o.tg) : null;
    if (T && !(clearable(e, T) && (T.x - o.x) ** 2 + (T.z - o.z) ** 2 <= R2)) { T = null; o.tg = 0; o.w = 0; }
    if (!T && (G.tick + e.id) % 10 === 0) {
      let bd = 1e9; near(o.x, o.z, o.r + 2, t => { if (!clearable(e, t) || (t.x - o.x) ** 2 + (t.z - o.z) ** 2 > R2) return; const s = (t.x - e.x) ** 2 + (t.z - e.z) ** 2; if (s < bd) { bd = s; T = t; } });
      if (T) { o.tg = T.id; o.w = 0; o.arr = 0; o.go = 0; halt(e); }
    }
    if (T) {
      if (atB(e, T)) { halt(e); e.v = 0; e.work = 1; e.rot = turnTo(e.rot, Math.atan2(T.x - e.x, T.z - e.z), 6 * DT); if ((o.w += DT) >= SWEEP_T) { clearWork(T); o.tg = 0; o.w = 0; o.go = 0; } }
      else { e.work = 0; if (!moving(e)) reqPath(e, T.x, T.z, Math.ceil(Math.max(T.def.size, T.def.deep || 0) / 2) + 1); stepGround(e); }
      return;
    }
    /* nothing found yet: walk to the middle of the area, look around a moment, then call it clear */
    e.work = 0;
    if (!o.arr) { if (!o.go) { o.go = 1; reqPath(e, o.x, o.z); } if (stepGround(e)) o.arr = G.t; }
    else if (G.t - o.arr > 2) setIdle(e);
    else stepGround(e);
  }

  /* ---------- transports, garrisons, tunnels ---------- */
  const slotsOf = d => (d.armor === 'inf' ? 1 : !d.fly && d.tags.includes('veh') && d.armor !== 'heavy' && d.r <= 1.5 ? 3 : 0);
  const capOf = c => (c.def.net ? c.def.net : c.def.gar || c.def.ride || c.def.carry + (c.def.carry && G.players[c.p].ch === 'log' ? 2 : 0));
  const inKey = c => (c.def.net ? -1 : c.id);
  /* civilian buildings belong to nobody; whoever is inside holds them */
  const holder = c => G.players[c.def.civ ? c.occ : c.p];
  const mayUse = (c, p) => (c.def.civ ? c.occ < 0 || c.occ === p : c.p === p);
  /* a vehicle with riders takes its riders' seats too, so a Valor fits a Humvee plus three riders */
  const usedIn = c => { let n = 0; const k = inKey(c), hp = holder(c); if (!hp) return 0; for (const u of hp.units) if (u.alive && u.in === k) n += (c.def.net && u.def.armor !== 'inf' ? 2 : slotsOf(u.def)) + (u.def.ride && !c.def.ride ? usedIn(u) : 0); return n; };
  const canEnter = (e, c) => { if (c.in || !mayUse(c, e.p)) return false; const d = e.def, s = c.def.net ? (d.armor === 'inf' ? 1 : !d.fly && d.armor !== 'heavy' && d.r <= 1.8 && !d.role ? 2 : 0) : c.def.gar ? (d.armor === 'inf' && (d.w || d.heal) ? 1 : 0) : c.def.ride ? (d.armor === 'inf' ? 1 : 0) : slotsOf(d) + (d.ride ? usedIn(e) : 0); return s > 0 && usedIn(c) + s <= capOf(c); };
  G.cargoOf = c => { const k = inKey(c), hp = holder(c); return !hp ? [] : hp.units.filter(u => u.alive && u.in === k); };
  G.capOf = capOf; G.usedIn = usedIn; G.canEnter = canEnter;
  function placeOut(u, x, z) {
    const inf = u.def.armor === 'inf', c = nearFree(M.cellC(x), M.cellC(z), inf, 12);
    if (c >= 0) { x = M.cwx(c % N) + (rng() - .5) * .8; z = M.cwx(c / N | 0) + (rng() - .5) * .8; }
    u.x = u.px = x; u.z = u.pz = z; u.h = u.ph = 0; u.in = 0; u.garR = 1; u.mvT = G.t; u.tgt = 0; halt(u); u.o = { t: 'idle', ax: x, az: z }; G.fx.spawn(u);
  }
  function updEnter(e) {
    const c = G.byId.get(e.o.tgt);
    if (!c || !c.alive || !canEnter(e, c)) { setIdle(e); return; }
    const close = c.kind === 'bld' ? atB(e, c) : d2(e, c) < c.r + 3.5 && c.h < 4;
    if (close) { halt(e); e.v = 0; e.in = inKey(c); e.tgt = 0; e.o = { t: 'idle', ax: e.x, az: e.z }; e.x = c.x; e.z = c.z; if (c.def.civ) { c.occ = e.p; c.team = e.team; e.garR = c.def.tall ? 1.3 : 1.1; } else if (c.def.gar) e.garR = c.def.tall ? 1.35 : 1.25; G.fx.enter(e, c); return; }
    if (c.kind === 'bld') { if (!moving(e)) reqPath(e, c.x, c.z, c.def.civ ? Math.ceil(c.r / CS) + 1 : Math.ceil(Math.max(c.def.size, c.def.deep || 0) / 2) + 1); } else if ((G.tick + e.id) % 20 === 0 || !moving(e)) reqPath(e, c.x, c.z);
    stepGround(e);
  }
  function garFire(b) {
    const hp = holder(b); if (b.in || !hp) return;
    for (const u of hp.units) {
      if (!u.alive || u.in !== b.id || !u.def.w) continue;
      u.x = b.x; u.z = b.z; if (u.cd > 0) u.cd -= DT;
      let T = target(u); const R = wr(u, u.def.w, null);
      if (T && d2(u, T) - T.r * .7 > R * 1.2) { T = null; u.tgt = 0; }
      if (!T && (G.tick + u.id) % 9 === 0) { T = acquire(u, R); if (T) u.tgt = T.id; }
      if (T && u.cd <= 0 && tryFire(u, T, false)) { u.rot = u.trot = Math.atan2(T.x - b.x, T.z - b.z); tryFire(u, T, true); }
    }
  }

  /* an occupied civilian building sees as far as its best spotter, further from high floors; it reverts to nobody's once empty */
  function updCiv(e) {
    const hp = holder(e); let n = 0, sight = 0;
    if (hp) for (const u of hp.units) if (u.alive && u.in === e.id) { n++; sight = Math.max(sight, u.sight); }
    if (!n) { e.occ = -1; e.team = -1; e.sight = 0; e.tgt = 0; return; }
    e.sight = sight * (e.def.tall ? 1.5 : 1.1); garFire(e);
  }

  /* ---------- buildings ---------- */
  function exitPoint(b, def) {
    if (def.fly) return [b.x, b.z];
    const c = nearFree(M.cellC(b.x), M.cellC(b.z + b.r + 2.2), def.armor === 'inf', 10);
    return c < 0 ? [b.x, b.z + b.r + 2] : [M.cwx(c % N), M.cwx(c / N | 0)];
  }
  function spawnFrom(b, def, slot) {
    const [x, z] = exitPoint(b, def), e = addUnit(def.id, b.p, x, z, 0), pl = G.players[b.p];
    if (def.jet) { e.home = b.id; e.slot = slot; e.st = 'park'; const s = SLOT(b, slot); e.x = e.px = s.x; e.z = e.pz = s.z; e.rot = e.prot = s.rot; e.o = { t: 'idle' }; }
    else if (def.role === 'hauler') e.o = { t: 'haul', st: 0, pile: -1 };
    else {
      const r = b.rally || { x: b.x + (rng() - .5) * 6, z: b.z + b.r + 8 + rng() * 4 };
      if (def.fw) e.o = { t: 'idle', ax: r.x, az: r.z }; else { e.o = { t: b.rally && def.w && (pl.ai || b.dark) ? 'amove' : 'move', x: r.x, z: r.z }; goto(e, r.x, r.z); }
    }
    if (def.fly && !def.jet) e.h = 1;
    if (def.auton) { const r = b.rally || b, doc = def.auton[0]; e.ms = { x: r.x, z: r.z, doc, r: DOCS[doc].r }; }
    G.fx.spawn(e); G.ev.push({ k: 'ready', p: b.p, name: def.name, id: e.id });
    return e;
  }
  function updBld(e) {
    const d = e.def, pl = G.players[e.p];
    if (d.civ) { updCiv(e); return; }
    e.ptrot = e.trot;
    if (e.cd > 0) e.cd -= DT * (pl && pl.ch === 'oc' ? 1.2 : 1);
    if (e.rs && e.done && pl && !(e.off > G.t) && !(pl.lowPower && F[pl.f].usesPower) && (e.rs.t -= DT) <= 0) { if (e.rs.up) { const u = UPGS[e.rs.id]; pl.up[u.id] = 1; if (u.flare) pl.flare = 1; for (const x of pl.units) applyUp(x, u); } else pl.res[e.rs.id] = 1; G.ev.push({ k: 'researched', p: e.p, id: e.rs.id, up: e.rs.up }); e.rs = null; }
    if (!e.done) { if (e.auto) { const k = DT / d.time; e.bp += k; e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .9 * k); if (e.bp >= 1) finish(e); } return; }
    if (d.sat && pl && !(e.off > G.t) && !pl.lowPower && (e.satT -= DT) <= 0) {
      if (!e.orbit) { e.orbit = 1; e.satT = 15; G.fx.launch(e); G.ev.push({ k: 'satlaunch', p: e.p, x: e.x, z: e.z }); }
      else { e.satT = d.sat.every; const hs = []; for (const q of G.players) if (q.alive && q.team !== pl.team && q.hq && q.hq.alive) { const wide = pl.up[d.sat.wideUp], r = wide ? d.sat.wide : d.sat.r; G.reveal.push({ team: pl.team, x: q.hq.x, z: q.hq.z, r, until: G.t + d.sat.dur * (wide ? 2 : 1) }); if (d.sat.mark) markArea(pl.team, q.hq.x, q.hq.z, r, d.sat.mark); hs.push([q.hq.x, q.hq.z]); } if (hs.length) G.ev.push({ k: 'satpass', p: e.p, hs }); }
    }
    if (d.mine) { if ((G.tick + e.id) % 3 === 0) { let hit = false; near(e.x, e.z, d.mine.r + 3, t => { if (!hit && t.alive && t.team !== e.team && t.kind === 'unit' && !t.def.fly && t.def.armor !== 'inf' && d2(e, t) < d.mine.r + t.r * .5) hit = true; }); if (hit) { G.fx.boom(e.x, gy(e.x, e.z), e.z, d.mine.splash, 'he'); blast(e.x, e.z, d.mine.splash, d.mine.dmg, { type: 'bomb', splash: d.mine.splash }, e.team, pl.psrc); e.sold = true; kill(e, null); } } return; }
    if (d.role === 'derrick') { const pay = Math.round((d.pay || 25) * (pl && pl.up['u_' + pl.f[0] + '_extract'] ? 1.4 : 1)); if (pl && (e.inc -= DT) <= 0) { e.inc = 2; pl.credits += pay; pl.stats.earned += pay; G.fx.cash(e, pay); } return; }
    const dark = e.off > G.t;
    if (d.income && !dark && (e.inc -= DT) <= 0) { e.inc = 2; const amt = Math.round(d.income * (pl.ai ? DIFF[pl.ai].inc : 1)); pl.credits += amt; pl.stats.earned += amt; G.fx.cash(e, amt); }
    if (d.role === 'power' && pl.ch === 'oc' && e.hp > e.maxHp * .3) e.hp -= e.maxHp * .004 * DT;
    if (d.role === 'dropzone' && !dark && !pl.lowPower && (e.dz -= DT) <= 0) {
      e.dz = 90; const a = Math.atan2(e.z, e.x) + (rng() - .5), ex = clamp(Math.cos(a) * HALF * 1.6, -HALF + 8, HALF - 8), ez = clamp(Math.sin(a) * HALF * 1.6, -HALF + 8, HALF - 8);
      const c = addUnit('c_cargo', e.p, ex, ez, Math.atan2(e.x - ex, e.z - ez)); c.h = U.c_cargo.alt; c.v = c.speed; c.o = { t: 'drop', tgt: e.id, x: -ex, z: -ez }; pl.stats.built--; G.fx.spawn(c);
    }
    if (d.gar && !dark) garFire(e);
    if (d.w && !dark && !(pl.lowPower && F[d.f].usesPower && !d.field)) {
      let T = target(e);
      if (T && d2(e, T) - T.r * .7 > d.w.range) { T = null; e.tgt = 0; }
      if (!T && (G.tick + e.id) % 7 === 0) { T = acquire(e, d.w.range); if (T) e.tgt = T.id; }
      if (T) { const a = Math.atan2(T.x - e.x, T.z - e.z); e.trot = turnTo(e.trot, a, 3.2 * DT); if (Math.abs(angDiff(a, e.trot)) < .12 && e.cd <= 0) fire(e, 0, T); }
    }
    if (e.dark && !dark && !e.q.length && pl.has.tech && (G.tick + e.id) % 30 === 0) {
      const f = F[pl.f]; let best = null, bs = 0, air = false;
      for (const q of G.players) if (q.team !== pl.team && q.alive) for (const u of q.units) if (u.def.fly && u.def.w && G.sees(pl.team, u)) { air = true; break; }
      for (const id of f.trains[d.role] || []) { const ud = U[id], w = f.armyW[id]; if (!w || !ud.w || ud.auton || ud.sup || !mayField(pl, ud) || !hasReq(pl, ud.req) || pl.credits < costOf(pl, ud) + 400) continue; const s = w * (air && ud.tags.includes('aa') ? 3 : 1) / ((pl.cnt[id] || 0) + 1) * (.8 + rng() * .4); if (s > bs) { bs = s; best = ud; } }
      if (best) G.cmd(pl.i, { k: 'train', b: e.id, u: best.id });
    }
    if (e.q.length && !dark) {
      const it = e.q[0]; it.t -= DT * (pl.lowPower ? .5 : 1) * (e.slowT > G.t ? .5 : 1) * (pl.ch === 'oc' ? 1.2 : 1) * (pl.ai ? DIFF[pl.ai].prod : 1);
      if (it.t <= 0) { e.q.shift(); spawnFrom(e, U[it.id], it.slot); }
    }
  }

  G.vp = cfg.vp ? { pts: {}, score: {}, total: 0, goal: 1, lead: -1 } : null;
  /* ---------- players ---------- */
  cfg.players.forEach((c, i) => {
    const s = M.starts[c.start != null ? c.start : i];
    G.players.push({
      i, f: c.f, gen: c.gen, team: c.team, color: c.color, ai: c.ai || null, name: c.name || 'Player ' + (i + 1), credits: cfg.credits || 5000, xp: 0, rank: 0, ch: null, chT: 0, alive: true, sx: s.x, sz: s.z,
      power: 0, use: 0, lowPower: false, has: {}, cnt: {}, units: [], blds: [], warnT: -99, alert: null, hq: null, up: {},
      pw: [...GENERALS[c.gen].powers.map((id, tier) => ({ id, tier })), ...F[c.f].powers.map(id => ({ id, tier: 0 }))].map(s => ({ ...s, max: POW[s.id].cd * mod({ gen: c.gen }, 'cd', { tags: [] }, s.id) })).map(s => ({ ...s, cd: POW[s.id].gate ? s.max : 0 })), res: {},
      stats: { built: 0, lost: 0, kills: 0, razed: 0, bldLost: 0, earned: 0, spent: 0, upkeep: 0 }, strain: { v: 0, free: 0, over: 0, band: 0, per: 0, acc: 0 },
    });
    const pl = G.players[i]; pl.psrc = { p: i, team: c.team, alive: true, kind: 'pw', def: { cost: 2000, link: c.f === 'coalition' ? 1 : 0 } };
    pl.locked = s => (POW[s.id].gate ? !pl.has[POW[s.id].gate] : !pl.res[s.id] || s.tier > pl.rank || (s.tier >= 2 && !pl.has.tech));
    pl.researching = id => pl.blds.find(b => b.alive && b.rs && b.rs.id === id);
  });
  if (G.vp) for (const pl of G.players) G.vp.score[pl.team] = 0;
  for (const pl of G.players) {
    const f = F[pl.f], [hx, hz] = G.snapB(B[pl.f + '_hq'], pl.sx, pl.sz);
    pl.hq = addBld(pl.f + '_hq', pl.i, hx, hz, true); pl.hq.rally = null;
    const a = Math.atan2(-pl.sz, -pl.sx);
    addUnit(f.builder, pl.i, hx + Math.cos(a + .6) * 13, hz + Math.sin(a + .6) * 13, Math.atan2(-pl.sx, -pl.sz)); pl.stats.built = 0;
  }
  for (const d of M.derricks) { const [x, z] = G.snapB(B.derrick, d.x, d.z); const e = addBld('derrick', -1, x, z, true); e.sight = 20; }
  for (const d of M.refineries || []) { const [x, z] = G.snapB(B.refinery, d.x, d.z); addBld('refinery', -1, x, z, true); }
  M.civ.forEach((c, i) => { const d = B['civ_' + c.type]; if (!d) return; const e = add(d, -1, c.x, c.z); e.done = true; e.bp = 1; e.q = []; e.off = 0; e.gh = c.y; e.civ = i; e.occ = -1; e.r = Math.max(c.w, c.d) / 2; e.rot = e.prot = c.rot; });
  for (const p of G.piles) { const c = M.cellOf(p.x, p.z); for (const o of [0, -1, -N, -N - 1]) if (blk[c + o] === 0) blk[c + o] = 6; }

  function index() {
    for (const l of hash) l.length = 0;
    for (const pl of G.players) { pl.units.length = 0; pl.blds.length = 0; pl.has = {}; pl.cnt = {}; pl.power = 0; pl.use = 0; pl.bwCap = pl.up.u_c_replicator ? 4 : 0; pl.bwUse = 0; }
    let n = 0;
    for (const e of G.ents) {
      if (!e.alive) continue; G.ents[n++] = e; if (!e.in) hash[hi(e.z) * HN + hi(e.x)].push(e);
      const pl = G.players[e.p]; if (!pl) continue;
      if (e.kind === 'unit') { pl.units.push(e); pl.cnt[e.def.id] = (pl.cnt[e.def.id] || 0) + 1; if (e.def.bw) pl.bwUse += e.def.bw; }
      else { pl.blds.push(e); if (e.done && e.def.role !== 'derrick') { pl.has[e.def.role] = (pl.has[e.def.role] || 0) + 1; const pw = e.def.power || 0; if (pw > 0) pl.power += pw; else pl.use -= pw; if (e.def.bw && !(e.off > G.t)) pl.bwCap += e.def.bw; } }
    }
    G.ents.length = n;
    for (const t of teams) relayOf[t] = cbrOf[t] = false;
    for (const pl of G.players) { if (pl.has.relay && !pl.lowPower) relayOf[pl.team] = cbrOf[pl.team] = true; const low = F[pl.f].usesPower && pl.use > pl.power; if (low && !pl.lowPower && pl.alive) G.ev.push({ k: 'lowpower', p: pl.i }); pl.lowPower = low; }
  }

  /* ---------- commands ---------- */
  const own = (pi, ids) => ids.map(id => G.byId.get(id)).filter(e => e && e.alive && e.p === pi && e.kind === 'unit' && !e.in && !e.def.auto);
  function formation(us, x, z) {
    const n = us.length; if (n === 1) return [[x, z]];
    let mr = 0; for (const e of us) mr = Math.max(mr, e.r);
    const sp = Math.max(2.2, mr * 3.3), cols = Math.ceil(Math.sqrt(n)), out = [];
    let cx = 0, cz = 0; for (const e of us) { cx += e.x; cz += e.z; } cx /= n; cz /= n;
    const a = Math.atan2(x - cx, z - cz), ca = Math.cos(a), sa = Math.sin(a), rows = Math.ceil(n / cols);
    for (let i = 0; i < n; i++) { const lx = (i % cols - (cols - 1) / 2) * sp, lz = ((rows - 1) / 2 - Math.floor(i / cols)) * sp; out.push([x + lx * ca + lz * sa, z - lx * sa + lz * ca]); }
    return out;
  }
  function orderMove(us, x, z, type) {
    x = clamp(x, -HALF + 6, HALF - 6); z = clamp(z, -HALF + 6, HALF - 6);
    const gnd = us.filter(e => !e.def.fly), air = us.filter(e => e.def.fly), grp = [];
    const fg = formation(gnd, x, z), fa = formation(air, x, z);
    gnd.forEach((e, i) => { let [tx, tz] = fg[i]; const inf = e.def.armor === 'inf'; if (!free(cellAt(tx, tz), inf)) { const c = nearFree(M.cellC(tx), M.cellC(tz), inf, 8); if (c >= 0) { tx = M.cwx(c % N); tz = M.cwx(c / N | 0); } } e.tgt = 0; e.ch = 0; e.work = 0; e.o = { t: type, x: tx, z: tz }; reqPath(e, tx, tz, 0, grp); });
    air.forEach((e, i) => { const [tx, tz] = fa[i]; e.tgt = 0; e.ch = 0; e.egress = 0; if (e.def.jet && e.st === 'park' && e.ammo <= 0) return; e.o = { t: type, x: tx, z: tz }; if (!e.def.fw) { e.gx = tx; e.gz = tz; } });
  }
  /* commands arrive from other computers in multiplayer, so check their shape before any of them touches game state */
  const XY = { move: 1, guard: 1, build: 1, rally: 1, power: 1, mission: 1, place: 1, sweep: 1 }, STR = ['id', 'bid', 'u', 'to', 'doc'], INT = ['b', 'tgt', 'i', 'pile', 'one'];
  const okStr = v => typeof v === 'string' && v.length <= 40 && !(v in Object.prototype);
  function cleanCmd(c) {
    if (!c || typeof c !== 'object' || Array.isArray(c) || !okStr(c.k)) return null;
    const o = { ...c };
    if (c.ids !== undefined) { if (!Array.isArray(c.ids) || c.ids.length > 400) return null; o.ids = c.ids.filter(Number.isInteger); } else o.ids = [];
    if (XY[c.k] || c.x !== undefined || c.z !== undefined) { if (!Number.isFinite(c.x) || !Number.isFinite(c.z)) return null; }
    for (const f of STR) if (c[f] !== undefined && !okStr(c[f])) return null;
    for (const f of INT) if (c[f] != null && !Number.isInteger(c[f])) return null;
    if (c.r !== undefined) { if (!Number.isFinite(c.r)) return null; o.r = clamp(c.r, 5, 80); }
    return o;
  }
  G.cmd = (pi, raw) => {
    const c = cleanCmd(raw); if (!c) return false;
    // every computer runs the same commands, so a command that still throws fails the same way everywhere and must not stop the game loop
    try { return runCmd(pi, c); } catch (err) { console.error('command failed', c.k, err); return false; }
  };
  function runCmd(pi, c) {
    const pl = G.players[pi]; if (!pl || !pl.alive || G.over) return false;
    switch (c.k) {
      case 'move': orderMove(own(pi, c.ids).filter(e => !e.def.auton), c.x, c.z, c.amove ? 'amove' : 'move'); return true;
      case 'attack': { const T = G.byId.get(c.tgt); if (!T || T.team === pl.team) return false; for (const e of own(pi, c.ids)) if (e.def.w && !e.def.auton && pickW(e, T) >= 0) { if (e.def.jet && e.st === 'park' && e.ammo <= 0) continue; halt(e); e.tgt = T.id; e.egress = 0; e.o = { t: 'attack', tgt: T.id }; } return true; }
      case 'guard': {
        const us = own(pi, c.ids).filter(e => e.def.w && !e.def.auton && !e.def.role), x = clamp(c.x, -HALF + 6, HALF - 6), z = clamp(c.z, -HALF + 6, HALF - 6); if (!us.length) return false;
        const jets = us.filter(e => e.def.fw), rest = us.filter(e => !e.def.fw), fg = formation(rest, x, z), grp = [];
        if (jets.length) orderMove(jets, x, z, 'amove');
        rest.forEach((e, i) => { let [hx, hz] = fg[i]; const inf = e.def.armor === 'inf'; if (!e.def.fly && !free(cellAt(hx, hz), inf)) { const q = nearFree(M.cellC(hx), M.cellC(hz), inf, 8); if (q >= 0) { hx = M.cwx(q % N); hz = M.cwx(q / N | 0); } } e.tgt = 0; e.ch = 0; e.o = { t: 'guard', x, z, r: c.r || 30, hx, hz }; if (e.def.fly) { e.gx = hx; e.gz = hz; } else reqPath(e, hx, hz, 0, grp); });
        return true;
      }
      case 'stop': for (const e of own(pi, c.ids)) { e.tgt = 0; e.ms = null; if (e.def.jet) { if (e.st !== 'park') e.o = { t: 'rtb' }; } else if (e.def.fw) e.o = { t: 'idle', ax: e.x, az: e.z }; else setIdle(e); } return true;
      case 'rtb': for (const e of own(pi, c.ids)) if (e.def.jet && e.st !== 'park') e.o = { t: 'rtb' }; return true;
      case 'haul': for (const e of own(pi, c.ids)) if (e.def.role === 'hauler') { halt(e); e.o = { t: 'haul', st: e.carry > 0 ? 2 : 0, pile: c.pile != null ? c.pile : -1 }; } return true;
      case 'capture': { const b = G.byId.get(c.tgt); if (!b || b.def.role !== 'derrick' || b.team === pl.team) return false; for (const e of own(pi, c.ids)) if (e.def.capt) { halt(e); e.o = { t: 'capture', tgt: b.id }; } return true; }
      case 'work': { const b = G.byId.get(c.tgt); if (!b || b.p !== pi || b.kind !== 'bld') return false; for (const e of own(pi, c.ids)) if (e.def.role === 'builder') { halt(e); e.o = { t: b.done ? 'repair' : 'build', tgt: b.id }; } else if (e.def.eng && b.def.field && !b.done) { halt(e); e.tgt = 0; e.o = { t: 'build', tgt: b.id }; } return true; }
      case 'build': {
        const def = B[c.bid], us = own(pi, c.ids).filter(e => e.def.role === 'builder'); if (!def || def.f !== pl.f || !us.length || !(F[pl.f].builds.includes(def.role) || (def.role === 'hq' && !pl.blds.some(b => b.def.role === 'hq')))) return false;
        if (def.uniq && pl.blds.some(b => b.def.role === def.role)) return false;
        if (def.needUp && !pl.up[def.needUp]) return false;
        if (!hasReq(pl, def.req) || (def.excl && pl.blds.some(b => b.def.role === def.excl))) return false;
        const [x, z] = G.snapB(def, c.x, c.z), ri = G.rubble.findIndex(r => r.p === pi && r.id === def.id && r.until > G.t && hyp(r.x - x, r.z - z) < 2.5), cost = Math.round(costOf(pl, def) * (ri >= 0 ? .5 : 1));
        if (pl.credits < cost) { G.ev.push({ k: 'funds', p: pi }); return false; }
        if (!G.canPlace(def, x, z, cfg.fog === false ? null : pl.team)) return false;
        pl.credits -= cost; pl.stats.spent += cost;
        const b = addBld(def.id, pi, x, z, false); b.costPaid = cost; if (ri >= 0) { G.rubble.splice(ri, 1); b.fastB = 2; }
        us.sort((a, bb) => d2(a, b) - d2(bb, b)); const e = us[0]; halt(e); e.o = { t: 'build', tgt: b.id };
        G.fx.placed(b); return b.id;
      }
      /* an engineer's field works: mines, sandbags, wire, MG nests */
      case 'place': {
        const def = B[c.bid], us = own(pi, c.ids).filter(e => e.def.eng); if (!def || def.f !== pl.f || !def.field || !us.length || !(F[pl.f].eng || []).includes(def.role)) return false;
        if (def.max && G.ents.reduce((n, b) => n + (b.alive && b.p === pi && b.def === def ? 1 : 0), 0) >= def.max) { G.ev.push({ k: 'maxed', p: pi, name: def.name }); return false; }
        const cost = costOf(pl, def), [x, z] = G.snapB(def, c.x, c.z);
        if (pl.credits < cost) { G.ev.push({ k: 'funds', p: pi }); return false; }
        if (!G.canPlace(def, x, z, cfg.fog === false ? null : pl.team)) return false;
        pl.credits -= cost; pl.stats.spent += cost;
        const b = addBld(def.id, pi, x, z, false); b.costPaid = cost;
        us.sort((a, bb) => d2(a, b) - d2(bb, b) || a.id - bb.id); const e = us[0]; halt(e); e.tgt = 0; e.o = { t: 'build', tgt: b.id };
        G.fx.placed(b); return b.id;
      }
      case 'sweep': {
        const x = clamp(c.x, -HALF + 6, HALF - 6), z = clamp(c.z, -HALF + 6, HALF - 6), r = c.r != null ? clamp(c.r, 6, 24) : SWEEP_R; let any = false;
        for (const e of own(pi, c.ids)) if (e.def.eng) { halt(e); e.tgt = 0; e.work = 0; e.o = { t: 'sweep', x, z, r, tg: 0, w: 0 }; any = true; }
        return any;
      }
      case 'train': {
        const b = G.byId.get(c.b), def = U[c.u]; if (!b || b.p !== pi || !b.done || !def) return false;
        const list = F[pl.f].trains[b.def.role]; if (!list || !list.includes(def.id) || b.q.length >= 9) return false;
        if (!mayField(pl, def) || !hasReq(pl, def.req)) return false;
        if (def.bw) { let q = 0; for (const x of pl.blds) for (const it of x.q) q += U[it.id].bw || 0; if (pl.bwUse + q + def.bw > pl.bwCap) { G.ev.push({ k: 'nobw', p: pi }); return false; } }
        const cost = costOf(pl, def); if (pl.credits < cost) { G.ev.push({ k: 'funds', p: pi }); return false; }
        let slot; if (def.jet) { const fs = freeSlot(pl, b); if (!fs || fs[0] !== b) { G.ev.push({ k: 'noslot', p: pi }); return false; } slot = fs[1]; }
        pl.credits -= cost; pl.stats.spent += cost; const t = timeOf(pl, def); b.q.push({ id: def.id, t, total: t, cost, slot }); return true;
      }
      case 'cancel': { const b = G.byId.get(c.b); if (!b || b.p !== pi || b.kind !== 'bld' || !b.q[c.i]) return false; pl.credits += b.q[c.i].cost; b.q.splice(c.i, 1); return true; }
      case 'rally': { const b = G.byId.get(c.b); if (!b || b.p !== pi) return false; b.rally = { x: c.x, z: c.z }; return true; }
      case 'sell': { const b = G.byId.get(c.b); if (!b || b.p !== pi || b.kind !== 'bld' || b.def.role === 'derrick') return false; const back = Math.round((b.costPaid || costOf(pl, b.def)) * .5 * b.hp / b.maxHp); pl.credits += back; G.fx.sold(b); b.sold = true; kill(b, null); return true; }
      case 'power': return usePower(pl, c.id, c.x, c.z);
      case 'research': {
        const s = pl.pw.find(q => q.id === c.id), P = POW[c.id], b = G.byId.get(c.b); if (!s || !P || pl.res[c.id] || pl.researching(c.id) || s.tier > pl.rank || (s.tier >= 2 && !pl.has.tech)) return false;
        if (!b || b.p !== pi || !b.done || b.rs || b.def.role !== P.bld) return false;
        if (pl.credits < P.res) { G.ev.push({ k: 'funds', p: pi }); return false; }
        pl.credits -= P.res; pl.stats.spent += P.res; b.rs = { id: c.id, t: P.rt, total: P.rt }; return true;
      }
      case 'upgrade': {
        const u = UPGS[c.id], b = G.byId.get(c.b); if (!u || u.f !== pl.f || pl.up[u.id] || pl.researching(u.id)) return false;
        if (!b || b.p !== pi || !b.done || b.rs || b.def.role !== u.bld) return false;
        if (pl.credits < u.cost) { G.ev.push({ k: 'funds', p: pi }); return false; }
        pl.credits -= u.cost; pl.stats.spent += u.cost; b.rs = { id: u.id, t: u.time, total: u.time, up: 1 }; return true;
      }
      case 'pmark': {
        const s = pl.pw.find(q => q.id === c.id), P = POW[c.id], mk = s ? s.mk || 1 : 9; if (!s || !P.mark || mk >= 3 || G.t < MARK_COST.after || pl.rank < mk || pl.locked(s)) return false;
        const cost = MARK_COST[mk]; if (pl.credits < cost) { G.ev.push({ k: 'funds', p: pi }); return false; }
        pl.credits -= cost; pl.stats.spent += cost; s.mk = mk + 1; G.ev.push({ k: 'choice', p: pi, name: P.name + ' Mark ' + (mk === 1 ? 'II' : 'III') }); return true;
      }
      case 'mission': { const D = DOCS[c.doc]; if (!D) return false; let any = false; for (const e of own(pi, c.ids)) if (e.def.auton && e.def.auton.includes(c.doc)) { e.ms = { x: clamp(c.x, -HALF + 8, HALF - 8), z: clamp(c.z, -HALF + 8, HALF - 8), doc: c.doc, r: D.r }; e.fix = 0; any = true; } return any; }
      case 'dark': { const b = G.byId.get(c.b); if (!b || b.p !== pi || !b.done || pl.f !== 'meridian' || !pl.has.tech || !(b.def.role === 'factory' || b.def.role === 'airfield' || b.def.role === 'barracks')) return false; b.dark = !b.dark; return true; }
      case 'buy': { if (c.id !== 'logi' || pl.f !== 'coalition' || !pl.has.tech || pl.logi || pl.credits < 800) return false; pl.credits -= 800; pl.stats.spent += 800; pl.logi = true; G.ev.push({ k: 'choice', p: pi, name: 'Logistics AI' }); return true; }
      case 'up': {
        const b = G.byId.get(c.b), def = B[pl.f + '_' + c.to]; if (!b || b.p !== pi || !b.done || !def || !(b.def.ups || []).includes(c.to)) return false;
        const cost = costOf(pl, def); if (pl.credits < cost) { G.ev.push({ k: 'funds', p: pi }); return false; }
        pl.credits -= cost; pl.stats.spent += cost; const k = b.hp / b.maxHp;
        b.alive = false; b.gone = true; G.byId.delete(b.id); markB(b, 0); G.fx.die(b);
        const nb = addBld(def.id, pi, b.x, b.z, false); nb.auto = 1; nb.hp = nb.maxHp * Math.max(.3, k * .6); nb.trot = b.trot; nb.costPaid = cost + (b.costPaid || 0); G.fx.placed(nb); return nb.id;
      }
      case 'choose': {
        const C = CHOICE[pl.f], o = C && C.opts.find(q => q.id === c.id); if (!o || !hasReq(pl, C.req) || pl.ch === c.id || pl.chT > G.t || (!C.swap && pl.ch)) return false;
        const was = pl.ch; pl.ch = c.id; pl.chT = G.t + C.swap;
        if ((was === 'arms') !== (c.id === 'arms')) for (const e of pl.units) if (!e.def.fly) e.speed *= c.id === 'arms' ? 1.1 : 1 / 1.1;
        G.ev.push({ k: 'choice', p: pi, name: o.name }); return true;
      }
      case 'kit': {
        const K = KIT[c.id]; if (!K || pl.f !== 'coalition') return false; let any = false;
        for (const e of own(pi, c.ids)) { if (e.kit || e.def.fly || !e.def.tags.includes('veh') || e.def.role || pl.credits < K.cost) continue; pl.credits -= K.cost; pl.stats.spent += K.cost; e.kit = c.id; if (c.id === 'scout') e.sight *= 1.35; G.fx.promote(e); any = true; }
        return any;
      }
      case 'enter': { const T = G.byId.get(c.tgt); if (!T || !mayUse(T, pi) || !(T.def.net || T.def.gar || T.def.carry || T.def.ride) || (T.kind === 'bld' && !T.done)) return false; let any = false; for (const e of own(pi, c.ids)) if (e !== T && !e.def.fly && canEnter(e, T)) { halt(e); e.tgt = 0; e.o = { t: 'enter', tgt: T.id }; any = true; } return any; }
      case 'unload': {
        const T = G.byId.get(c.b); if (!T || !mayUse(T, pi) || T.in || !(T.def.net || T.def.gar || T.def.carry || T.def.ride)) return false; const k = inKey(T); let i = 0;
        for (const u of pl.units) if (u.alive && u.in === k && (c.one == null || u.id === c.one)) { const a = i++ * 2.4; placeOut(u, T.x + Math.cos(a) * (T.r + 2 + (i >> 3)), T.z + Math.sin(a) * (T.r + 2 + (i >> 3))); }
        return i > 0;
      }
    }
    return false;
  }

  /* ---------- generals powers ---------- */
  const after = (dt, fn) => G.later.push({ t: G.t + dt, fn });
  const PW = (type, splash) => ({ type, splash });
  function reinforce(pl, list, x, z, at) {
    const hq = at || (pl.hq && pl.hq.alive ? pl.hq : { x: pl.sx, z: pl.sz, r: 6 }), us = [];
    list.forEach((id, i) => { const def = U[id], a = i / list.length * TAU; let sx = hq.x + Math.cos(a) * (at ? 3.5 : hq.r + 5), sz = hq.z + Math.sin(a) * (at ? 3.5 : hq.r + 5); if (!def.fly) { const c = nearFree(M.cellC(sx), M.cellC(sz), def.armor === 'inf', 12); if (c >= 0) { sx = M.cwx(c % N); sz = M.cwx(c / N | 0); } } const e = addUnit(id, pl.i, sx, sz, Math.atan2(x - sx, z - sz)); if (def.fly) e.h = at ? def.alt : 1; us.push(e); G.fx.spawn(e); });
    return us;
  }
  /* a building that changes sides keeps its hit points; its queue is refunded and any garrison is thrown out */
  const NOTURN = ['hq', 'super', 'intel', 'airfield', 'derrick'];
  const canTurn = (t, team) => t.alive && t.kind === 'bld' && t.done && t.p >= 0 && t.team !== team && !NOTURN.includes(t.def.role) && !t.def.net && !t.def.mine && !t.def.bait && !t.def.field && !t.def.trap && !(t.fearT > G.t) && G.seenAt(team, t.x, t.z);
  G.canTurn = canTurn;
  function turn(b, pl) {
    const op = G.players[b.p];
    if (op) { for (const it of b.q) op.credits += it.cost; op.stats.bldLost++; if (b.def.gar) for (const u of op.units) if (u.alive && u.in === b.id) placeOut(u, b.x, b.z + b.r + 1.5); }
    b.q = []; b.rs = null; b.rally = null; b.tgt = 0; b.off = 0; b.fearT = 0; b.p = pl.i; b.team = pl.team; pl.xp += 300;
    G.fx.capture(b); G.ev.push({ k: 'defected', p: pl.i, from: op ? op.i : -1, x: b.x, z: b.z, name: b.def.name });
  }
  /* a unit that changes sides keeps its training and whatever it carries; anyone riding in it is put out first */
  function defect(u, pl, by) {
    const op = G.players[u.p];
    if (op) { op.stats.lost++; if (u.def.carry || u.def.ride) for (const x of op.units) if (x.alive && x.in === u.id) placeOut(x, u.x, u.z + u.r + 1.5); }
    halt(u); u.p = pl.i; u.team = pl.team; u.tgt = 0; u.ms = null; u.hk = 0; u.dT = u.pT = null; u.aiS = null; u.o = { t: 'idle', ax: u.x, az: u.z };
    pl.xp += u.def.cost * .5; G.fx.turned(u);
    G.ev.push({ k: 'subverted', p: pl.i, from: op ? op.i : -1, x: u.x, z: u.z, name: u.def.name, id: u.id, by: by ? by.id : 0 });
  }
  /* cyber specialists work on whoever is close: now and then an enemy unit nearby changes sides, cheap ones sooner */
  function subvert(e, sv) {
    const ts = []; near(e.x, e.z, sv.r, t => { if (t.alive && t.kind === 'unit' && t.team !== e.team && t.p >= 0 && !t.in && !t.drop && !t.def.jet && !t.def.auto && d2(e, t) < sv.r && G.sees(e.team, t)) ts.push(t); });
    if (!ts.length) return;
    const T = ts[Math.floor(rng() * ts.length)];
    if (rng() < sv.p * clamp(400 / T.def.cost, .2, 1.5)) { e.fireT = G.t; defect(T, G.players[e.p], e); }
  }
  /* a specialist that has shut a building down keeps the link open: hold it for def.hack seconds and the building changes sides.
     Several specialists on one building add up. Walking off, a stun or a new order breaks the link. */
  function updHack(e) {
    const T = G.byId.get(e.hk), o = e.o;
    if (!T || !T.alive || T.team === e.team || e.off > G.t || e.in || o.t === 'move' || o.t === 'enter' || (o.t === 'attack' && o.tgt !== T.id) || d2(e, T) - T.r * .7 > wr(e, e.def.w, T) * 1.1) { e.hk = 0; return; }
    if (G.t - (T.hkT || -9) > 1.5) T.hkP = 0;
    e.tgt = T.id; e.fireT = G.t; T.hkT = G.t; T.off = Math.max(T.off || 0, G.t + 1); T.hkP = (T.hkP || 0) + DT; T.capP = T.hkP / e.def.hack; T.capBy = e.p;
    if (T.hkP >= e.def.hack) { T.hkP = 0; T.capP = 0; e.hk = 0; e.tgt = 0; turn(T, G.players[e.p]); }
  }
  /* Kill chain: what a scan or a satellite pass shows is marked for the side that looked, like a painted target. */
  function markArea(team, x, z, r, dur) { near(x, z, r + 8, t => { if (t.alive && t.kind === 'bld' && t.p >= 0 && t.team !== team && hyp(t.x - x, t.z - z) < r + t.r) (t.pT || (t.pT = {}))[team] = Math.max(t.pT[team] || 0, G.t + dur); }); }
  function markedNear(team, x, z, r) { let any = 0; near(x, z, r + 8, t => { if (!any && t.alive && t.kind === 'bld' && t.team !== team && t.pT && t.pT[team] > G.t && hyp(t.x - x, t.z - z) < r + t.r) any = 1; }); return any; }
  const harmVal = t => { const td = t.def, emit = t.kind === 'unit' || !(t.off > G.t); let v = isAD(td) || td.pd ? 5 : td.cbr || td.radar ? 4 : td.spoof || td.cloak || td.jam ? 4 : 0; if (t.kind === 'bld' && !t.done) v = 0; return emit ? v : v * .2; };
  /* Counter-battery: a long-range launcher that fires where a radar firebase listens, or anywhere while the other side runs a Comms Relay,
     is shown and marked. Idle datalinked artillery in range answers by itself. */
  function cbrHit(team, e, dur) {
    G.reveal.push({ team, x: e.x, z: e.z, r: 8, until: G.t + dur }); (e.dT || (e.dT = {}))[team] = G.t + dur; (e.pT || (e.pT = {}))[team] = G.t + dur;
    for (const q of G.players) if (q.alive && q.team === team) for (const u of q.units) { const ud = u.def; if (!ud.link || !ud.tags.includes('arty') || u.tgt || u.in || (u.o.t !== 'idle' && u.o.t !== 'guard')) continue; const dd = d2(u, e); if (dd < wr(u, ud.w, e) && dd > (ud.w.minRange || 0)) u.tgt = e.id; }
  }
  function usePower(pl, id, x, z) {
    const s = pl.pw.find(q => q.id === id), P = POW[id]; if (!s || s.cd > 0 || pl.locked(s)) return false;
    const mk = s.mk || 1, PS = { ...pl.psrc, pw: id, mk }, R = P.r * (P.dmg ? 1 : 1 + .2 * (mk - 1));
    x = clamp(x, -HALF + 8, HALF - 8); z = clamp(z, -HALF + 8, HALF - 8);
    const hq = pl.hq && pl.hq.alive ? pl.hq : { x: pl.sx, z: pl.sz }, team = pl.team, y = gy(x, z);
    const bomb = (bx, bz, dmg, r, delay, vis = 'bomb') => after(delay, () => shoot({ k: 'arc', vis, x: bx, y: gy(bx, bz) + 30, z: bz, sx: bx, sy: gy(bx, bz) + 30, sz: bz, tx: bx, ty: gy(bx, bz), tz: bz, dur: 1.1, arc: 0, dmg, w: PW('bomb', r), src: -1, ps: PS, p: pl.i, team }));
    const ang = Math.atan2(z - hq.z, x - hq.x), ca = Math.cos(ang), sa = Math.sin(ang);
    switch (id) {
      case 'recon': G.reveal.push({ team, x, z, r: P.r, until: G.t + 25 }); markArea(team, x, z, P.r, 30); break;
      case 'strike': for (let i = 0; i < 4; i++) bomb(x + ca * (i - 1.5) * 4 + (rng() - .5) * 3, z + sa * (i - 1.5) * 4 + (rng() - .5) * 3, 300, 7, 2.6 + i * .12); break;
      case 'carpet': for (let i = 0; i < 14; i++) bomb(x + ca * (i - 6.5) * 4.6 + (rng() - .5) * 6, z + sa * (i - 6.5) * 4.6 + (rng() - .5) * 6, 260, 7, 3.2 + i * .13); break;
      case 'airdrop': after(3.4, () => { const c = nearFree(M.cellC(x), M.cellC(z), false, 16); if (c < 0) return; const us = reinforce(pl, ['c_abrams', 'c_abrams', 'c_bradley'], x, z, { x: M.cwx(c % N), z: M.cwx(c / N | 0) }); for (const e of us) { e.drop = G.t + 3; e.h = 24; } }); break;
      case 'dronestrike': after(1.2, () => { const ts = []; near(x, z, P.r, t => { if (t.alive && t.team !== team && t.p >= 0 && !isAir(t) && hyp(t.x - x, t.z - z) < P.r) ts.push(t); }); ts.sort((a, b) => b.def.cost - a.def.cost); for (let i = 0; i < 3; i++) { const T = ts[i % Math.max(1, ts.length)], tx = T ? T.x : x + (rng() - .5) * 8, tz = T ? T.z : z + (rng() - .5) * 8; after(i * .5, () => shoot({ k: 'missile', vis: 'missile', x: tx - ca * 30, y: gy(tx, tz) + 34, z: tz - sa * 30, tgt: T && T.alive ? T.id : 0, tx, ty: gy(tx, tz) + 1, tz, spd: 60, dmg: 480, w: PW('missile', 4), src: -1, ps: PS, p: pl.i, team })); } }); break;
      case 'repair': near(x, z, P.r, t => { if (t.alive && t.team === team && t.kind === 'unit' && hyp(t.x - x, t.z - z) < P.r) { t.hp = Math.min(t.maxHp, t.hp + t.maxHp * .5); G.fx.heal(t); } }); break;
      case 'barrage': for (let i = 0; i < 16; i++) { const a = rng() * TAU, r = Math.sqrt(rng()) * P.r; bomb(x + Math.cos(a) * r, z + Math.sin(a) * r, 260, 5.5, 2 + i * .38, 'shellfall'); } break;
      case 'firestorm': after(3, () => { G.fx.boom(x, y, z, P.r, 'thermo'); near(x, z, P.r + 6, t => { if (!t.alive || t.team === team || t.def.neutral || isAir(t)) return; const dd = hyp(t.x - x, t.z - z) - t.r * .6; if (dd < P.r) hurt(t, 800, PW('bomb'), PS, 1 - .65 * Math.max(0, dd) / P.r); }); for (let i = 1; i <= 8; i++) after(i * .5, () => blast(x, z, P.r * .8, 40, PW('rocket'), team, PS)); }); break;
      case 'reserve': for (const e of reinforce(pl, ['m_t90', 'm_t90', 'm_t90', 'm_btr', 'm_btr'], x, z)) { e.o = { t: 'amove', x, z }; goto(e, x, z); } break;
      case 'gunships': for (const e of reinforce(pl, ['m_hind', 'm_hind', 'm_hind'], x, z)) { e.o = { t: 'amove', x, z }; goto(e, x, z); } break;
      case 'convoy': for (const e of reinforce(pl, ['a_technical', 'a_technical', 'a_technical', 'a_technical', 'a_technical', 'a_flak'], x, z)) { e.o = { t: 'amove', x, z }; goto(e, x, z); } break;
      case 'swarm': for (const e of reinforce(pl, Array(8).fill('a_fpv'), x, z)) { e.o = { t: 'amove', x, z }; goto(e, x, z); } break;
      case 'ambush': { const c = nearFree(M.cellC(x), M.cellC(z), true, 16); if (c < 0) return false; reinforce(pl, ['a_militia', 'a_militia', 'a_militia', 'a_militia', 'a_militia', 'a_militia', 'a_rpg', 'a_rpg', 'a_rpg'], x, z, { x: M.cwx(c % N), z: M.cwx(c / N | 0) }); break; }
      case 'blackout': near(x, z, R + 8, t => { if (t.alive && t.kind === 'bld' && t.team !== team && t.p >= 0 && hyp(t.x - x, t.z - z) < R + t.r) t.off = G.t + 25 * (G.players[t.p].ch === 'oc' ? 2 : 1); }); break;
      case 'scudstrike': for (let i = 0; i < 3; i++) { const a = rng() * TAU, r = i ? 3 + rng() * 5 : 0, tx = x + Math.cos(a) * r, tz = z + Math.sin(a) * r; after(i * .8, () => shoot({ k: 'scud', vis: 'scud', x: hq.x, y: gy(hq.x, hq.z) + 3, z: hq.z, sx: hq.x, sy: gy(hq.x, hq.z) + 3, sz: hq.z, tx, ty: gy(tx, tz), tz, dur: 5, arc: 60, dmg: 520, w: PW('arty', 9), src: -1, ps: PS, p: pl.i, team })); } break;
      case 'tomahawk': { const sx = hq.x - ca * 90, sz = hq.z - sa * 90, gps = markedNear(team, x, z, P.r); for (let i = 0; i < 4; i++) { const a = rng() * TAU, r = i ? 2 + rng() * 6 : 0, tx = x + Math.cos(a) * r, tz = z + Math.sin(a) * r; after(i * .45, () => shoot({ k: 'scud', vis: 'scud', x: sx, y: gy(hq.x, hq.z) + 20, z: sz, sx, sy: gy(hq.x, hq.z) + 20, sz, tx, ty: gy(tx, tz), tz, dur: 3.2, arc: 18, dmg: 340, w: PW('arty', 6), nopd: gps, src: -1, ps: PS, p: pl.i, team })); } break; }
      case 'ewjam': after(2, () => near(x, z, R + 8, t => {
        if (!t.alive || t.team === team || t.p < 0 || hyp(t.x - x, t.z - z) > R + (t.kind === 'bld' ? t.r : 0)) return; const td = t.def;
        if (t.kind === 'unit') { if (td.w && td.w.type === 'kamikaze' && td.tags.includes('drone')) { kill(t, PS); return; } t.jamT = G.t + 30; if (td.auton) t.spT = G.t + 30; }
        else if (t.done) { if (td.w || td.pd || td.cbr || td.radar) { t.off = Math.max(t.off || 0, G.t + 15); G.fx.stun(t); } if (td.role === 'tech') t.slowT = G.t + 30; }
      })); break;
      case 'harm': {
        const ts = []; near(x, z, R + 8, t => { if (!t.alive || t.team === team || t.p < 0 || t.in || isAir(t) || hyp(t.x - x, t.z - z) > R + t.r) return; const v = harmVal(t); if (v) ts.push([v, t]); });
        if (!ts.length) return false;
        ts.sort((a, b) => b[0] - a[0] || a[1].id - b[1].id);
        for (let i = 0; i < 6; i++) { const T = ts[i % ts.length][1]; after(1.2 + i * .4, () => { if (T.alive) shoot({ k: 'missile', vis: 'missile', x: T.x - ca * 40, y: gy(T.x, T.z) + 36, z: T.z - sa * 40, tgt: T.id, tx: T.x, ty: gy(T.x, T.z) + 1, tz: T.z, spd: 70, dmg: 700, w: PW('missile', 3), src: -1, ps: PS, p: pl.i, team }); }); }
        break;
      }
      case 'decoysalvo': for (let i = 0; i < 16; i++) { const a = rng() * TAU, r = Math.sqrt(rng()) * P.r; bomb(x + Math.cos(a) * r, z + Math.sin(a) * r, 25, 2.5, 1 + i * .4, 'shellfall'); } break;
      case 'airlift': after(4, () => { pl.credits += 1500; pl.stats.earned += 1500; G.fx.cash({ x: hq.x, z: hq.z, p: pl.i }, 1500); }); break;
      case 'scraprun': after(4, () => { pl.credits += 1200; pl.stats.earned += 1200; G.fx.cash({ x: hq.x, z: hq.z, p: pl.i }, 1200); }); break;
      case 'dongfeng': for (let i = 0; i < 2; i++) { const a = rng() * TAU, r = i ? 3 + rng() * 4 : 0, tx = x + Math.cos(a) * r, tz = z + Math.sin(a) * r; after(i * 1.1, () => shoot({ k: 'scud', vis: 'scud', x: hq.x, y: gy(hq.x, hq.z) + 3, z: hq.z, sx: hq.x, sy: gy(hq.x, hq.z) + 3, sz: hq.z, tx, ty: gy(tx, tz), tz, dur: 5, arc: 70, dmg: 750, w: PW('arty', 10), src: -1, ps: PS, p: pl.i, team })); } break;
      case 'levy': for (const e of reinforce(pl, [...Array(8).fill('m_conscript'), 'm_kornet', 'm_kornet'], x, z)) { e.o = { t: 'amove', x, z }; goto(e, x, z); } break;
      case 'heist': { const hit = new Set(); near(x, z, R + 8, t => { if (t.alive && t.kind === 'bld' && t.team !== team && t.p >= 0 && t.def.role !== 'derrick' && hyp(t.x - x, t.z - z) < R + t.r) { t.off = Math.max(t.off || 0, G.t + 10); hit.add(t.p); } }); let got = 0; for (const q of hit) { const v = Math.min(600, G.players[q].credits); G.players[q].credits -= v; got += v; } if (got) { pl.credits += got; pl.stats.earned += got; G.fx.cash({ x: hq.x, z: hq.z, p: pl.i }, got); } break; }
      case 'mortars': for (let i = 0; i < 20; i++) { const a = rng() * TAU, r = Math.sqrt(rng()) * P.r; bomb(x + Math.cos(a) * r, z + Math.sin(a) * r, 110, 4, 1.5 + i * .3, 'shellfall'); } break;
      case 'decoys': { const dd = B[pl.f + '_decoy']; if (!dd) return false; let n = 0; for (let i = 0; i < 12 && n < 4; i++) { const a = i / 12 * TAU * 2.3, [bx, bz] = G.snapB(dd, x + Math.cos(a) * (4 + i), z + Math.sin(a) * (4 + i)); if (G.canPlace(dd, bx, bz, null)) { const b = addBld(dd.id, pl.i, bx, bz, true); G.fx.placed(b); n++; } } if (!n) return false; break; }
      case 'terror': {
        let T = null, bd = P.r + 4; near(x, z, P.r + 10, t => { if (!canTurn(t, team)) return; const dd = hyp(t.x - x, t.z - z) - t.r; if (dd < bd) { bd = dd; T = t; } });
        if (!T) return false;
        const old = T.p; T.off = Math.max(T.off || 0, G.t + 8); T.fearT = G.t + 8; G.fx.fear(T, 8); G.ev.push({ k: 'fear', p: old, by: pl.i, x: T.x, z: T.z, name: T.def.name });
        after(8, () => { if (T.alive && T.p === old && pl.alive) turn(T, pl); });
        break;
      }
      case 'mop': for (let i = 0; i < 3; i++) { const bx = x + ca * (i - 1) * 6, bz = z + sa * (i - 1) * 6; after(3.6 + i * .3, () => shoot({ k: 'arc', vis: 'bomb', x: bx, y: gy(bx, bz) + 34, z: bz, sx: bx, sy: gy(bx, bz) + 34, sz: bz, tx: bx, ty: gy(bx, bz), tz: bz, dur: 1.2, arc: 0, dmg: 2300, w: PW('bomb', 8), nopd: 1, burn: [10, 120, 20], onHit: q => G.fx.boom(q.x, q.y, q.z, 13, 'mega'), src: -1, ps: PS, p: pl.i, team })); } break;
      case 'hgv': { const sx = x - ca * 130, sz = z - sa * 130; for (let i = 0; i < 8; i++) { const a = rng() * TAU, r = i ? Math.sqrt(rng()) * P.r * .85 : 0, tx = x + Math.cos(a) * r, tz = z + Math.sin(a) * r; after(2 + i * .35, () => shoot({ k: 'scud', vis: 'scud', x: sx, y: y + 70, z: sz, sx, sy: y + 70, sz, tx, ty: gy(tx, tz), tz, dur: 1.5, arc: 6, dmg: 950, w: PW('arty', 8), nopd: 1, burn: [8, 50, 16], onHit: q => G.fx.boom(q.x, q.y, q.z, 9, 'mega'), src: -1, ps: PS, p: pl.i, team })); } break; }
      case 'shahedwave': {
        const b = pl.blds.find(q => q.done && q.def.role === 'super'); if (!b) return false;
        const ts = []; near(x, z, P.r + 6, t => { if (t.alive && t.team !== team && t.p >= 0 && t.def.role !== 'derrick' && !isAir(t) && hyp(t.x - x, t.z - z) < P.r + t.r && (t.kind === 'bld' ? G.seenAt(team, t.x, t.z) : G.sees(team, t))) ts.push(t); });
        ts.sort((p, q) => q.def.cost - p.def.cost || p.id - q.id);
        for (let i = 0; i < 24; i++) after(i * .22, () => {
          if (!b.alive) return; const a = rng() * TAU, e = addUnit('a_wave', pl.i, b.x + Math.cos(a) * 2, b.z + Math.sin(a) * 2, Math.atan2(x - b.x, z - b.z)); e.h = 3; e.v = e.speed * .6; pl.stats.built--;
          const T = ts.length ? ts[i % ts.length] : null, r = Math.sqrt(rng()) * P.r * .7;
          if (T && T.alive) { e.tgt = T.id; e.o = { t: 'attack', tgt: T.id }; } else e.o = { t: 'amove', x: x + Math.cos(a) * r, z: z + Math.sin(a) * r };
          G.fx.spawn(e);
        });
        break;
      }
      default: return false;
    }
    s.cd = s.max * Math.pow(.85, mk - 1); G.fx.power(id, pl, x, z, hq); G.ev.push({ k: 'power', p: pl.i, id, x, z, team });
    return true;
  }

  /* Field revive: infantry that falls near a ready medic is only down. The medic reaches them and has them back on their feet,
     wounded but keeping their rank, a few seconds later. Each medic can do it once every REVIVE_CD seconds. */
  const REVIVE_CD = 30, REVIVE_T = 4;
  function downed(e, pl) {
    let m = null, md = 1e9;
    for (const u of pl.units) if (u !== e && u.alive && !u.in && u.def.revive && !(u.revT > G.t) && !(u.off > G.t)) { const d = d2(u, e); if (d < u.def.revive && d < md) { md = d; m = u; } }
    if (!m) return;
    m.revT = G.t + REVIVE_CD; G.downed.push({ id: e.def.id, p: e.p, x: e.x, z: e.z, rot: e.rot, vet: e.vet, xp: e.xp, by: m.id, at: G.t + REVIVE_T });
    if (m.o.t === 'idle' || m.o.t === 'guard') { m.o = { t: 'move', x: e.x, z: e.z }; reqPath(m, e.x, e.z); }
  }
  function updDowned() {
    if (!G.downed.length) return;
    G.downed = G.downed.filter(r => {
      if (r.at > G.t) return true;
      const m = G.byId.get(r.by), pl = G.players[r.p];
      if (!m || !m.alive || m.in || d2(m, r) > m.def.revive + 4) return false;
      const u = addUnit(r.id, r.p, r.x, r.z, r.rot); pl.stats.built--; pl.stats.lost--;
      if (r.vet > u.vet) promote(u, r.vet); u.xp = r.xp; u.hp = u.maxHp * .35; u.revived = (u.revived || 0) + 1; G.fx.spawn(u); G.fx.heal(u); G.fx.promote(u); G.ev.push({ k: 'revive', p: r.p, x: r.x, z: r.z });
      return false;
    });
  }
  G.updDowned = updDowned;

  /* Raiders carry frags: every NADE_CD seconds one goes at the closest bunch of enemy infantry, or into an enemy-held building */
  const NADE_CD = 14, NADE_W = { type: 'arty', dmg: 45, splash: 3.5, flush: 1 };
  function nade(e) {
    let T = null, td = 10;
    near(e.x, e.z, 10, t => { if (t.alive && t.team !== e.team && (t.kind === 'unit' ? t.def.armor === 'inf' && !t.def.fly : (t.def.gar || t.def.civ) && (t.p >= 0 || t.occ >= 0)) && G.sees(e.team, t)) { const d = d2(e, t); if (d < td && d > 3) { td = d; T = t; } } });
    if (!T) return;
    e.nadeT = G.t + NADE_CD; e.fireT = G.t; lob(e, e.x, gy(e.x, e.z) + 1.6, e.z, T.x, T.z, NADE_W.dmg, NADE_W);
  }

  /* the Bradley's TOW: while halted, a wire-guided missile at the nearest enemy vehicle every so often, on top of the chain gun */
  function tow(e) {
    const tw = e.def.tow; let T = null, td = tw.range;
    near(e.x, e.z, tw.range + 2, t => { if (t.alive && t.team !== e.team && t.kind === 'unit' && t.p >= 0 && !isAir(t) && t.def.armor !== 'inf' && G.sees(e.team, t)) { const d = d2(e, t) - t.r * .7; if (d < td && d > 4) { td = d; T = t; } } });
    if (!T) return;
    e.towT = G.t + tw.cd; e.fireT = G.t; const [mx, my, mz] = muzzleOf(e);
    shoot({ k: 'missile', vis: 'missile', x: mx, y: my + .4, z: mz, tgt: T.id, tx: T.x, ty: gy(T.x, T.z) + T.h + 1, tz: T.z, spd: PSPD.missile, dmg: tw.dmg * (e.dmgM || 1) * RANKS[e.vet].dmg, w: TOW_W, src: e.id, p: e.p, team: e.team, air: false });
    G.fx.muzzle(e, 0, TOW_W);
  }
  const TOW_W = { type: 'missile', proj: 'missile' };

  /* a medic riding or garrisoned treats the others in the same building or vehicle */
  function medInside(e, dt) {
    const h = e.def.heal; for (const t of G.players[e.p].units) if (t !== e && t.alive && t.in === e.in && t.hp < t.maxHp && t.def.tags.includes(h.tag)) { t.hp = Math.min(t.maxHp, t.hp + t.maxHp * h.rate * (h.triage && t.hp < t.maxHp * .4 ? 2 : 1) * dt); G.fx.heal(t); }
  }

  /* ---------- auras: detection, datalink, jamming, cloak, repair, salvage ---------- */
  function updAuras() {
    const dt = 10 * DT, till = G.t + dt + .12; G.cbrs.length = 0; G.pds.length = 0;
    G.wrecks = G.wrecks.filter(w => w.amt > 0 && w.until > G.t); if (G.rubble.length) G.rubble = G.rubble.filter(r => r.until > G.t);
    for (const e of G.ents) {
      if (e.alive && e.in > 0 && e.def.heal && !(e.off > G.t)) { medInside(e, dt); continue; }
      if (!e.alive || e.in || e.p < 0 || (e.kind === 'bld' && !e.done)) continue;
      const d = e.def, pl = G.players[e.p], unit = e.kind === 'unit', dark = e.off > G.t || (!unit && pl.lowPower && d.power < 0);
      const pdd = d.pd || (d.pdUp && pl && pl.up[d.pdUp.up] ? d.pdUp : null); if (pdd && !dark) { e.pdDef = pdd; G.pds.push(e); }
      if (!unit && !dark && (d.role === 'hq' || d.role === 'factory' || d.role === 'depot')) near(e.x, e.z, e.r + 16, t => { if (t.p === e.p && t.kind === 'unit' && !t.def.auto && t.hp < t.maxHp && G.t - t.hitT > 8 && d2(e, t) < e.r + 16) t.hp = Math.min(t.maxHp, t.hp + t.maxHp * .02 * dt); });
      if (d.cbr && !dark) G.cbrs.push({ team: e.team, x: e.x, z: e.z, r: d.cbr });
      let det = d.det || 0; if (e.kit === 'scout') det = Math.max(det, e.sight * .8); if (!unit && d.role === 'aa') det = Math.max(det, 26);
      if (det && !dark) near(e.x, e.z, det, t => { if (t.team !== e.team && d2(e, t) < det) { (t.dT || (t.dT = {}))[e.team] = till; if (d.eng && t.def.mine && t.kind === 'bld' && d2(e, t) < 6) clearWork(t); } });
      if ((d.paint || e.kit === 'scout') && !dark) near(e.x, e.z, e.sight, t => { if (t.team !== e.team && t.p >= 0 && d2(e, t) < e.sight && G.sees(e.team, t)) (t.pT || (t.pT = {}))[e.team] = till; });
      if (d.jam && !dark) near(e.x, e.z, d.jam, t => { if (t.team !== e.team && t.kind === 'unit' && d2(e, t) < d.jam) t.jamT = till; });
      if (d.cloak && !dark) near(e.x, e.z, d.cloak, t => { if (t.team === e.team && t.kind === 'unit' && !t.def.fly && d2(e, t) < d.cloak) t.clk = till; });
      if (d.spoof && !dark) near(e.x, e.z, d.spoof, t => { if (t.team !== e.team && t.kind === 'unit' && (t.def.auton || t.def.auto) && d2(e, t) < d.spoof) t.spT = till; });
      if (d.nade && !(e.nadeT > G.t) && !dark) nade(e);
      if (d.subv && !dark) subvert(e, d.subv);
      if (d.infil) near(e.x, e.z, d.infil + 2, t => { if (t.alive && t.team !== e.team && t.p >= 0 && !t.in && d2(e, t) < d.infil) (e.dT || (e.dT = {}))[t.team] = till; });   /* Raiders only show up close in */
      if (d.ecm && !dark) near(e.x, e.z, d.ecm, t => { if (t.team === e.team && t.kind === 'unit' && d2(e, t) < d.ecm) t.ecmT = till; });
      if (d.gps && !dark) near(e.x, e.z, d.gps, t => { if (t.team === e.team && t.kind === 'unit' && !t.def.fly && d2(e, t) < d.gps) t.gpsT = till; });
      if (d.radar && !dark) near(e.x, e.z, d.radar, t => { if (t.team !== e.team && t.p >= 0 && isAir(t) && d2(e, t) < d.radar) { (t.dT || (t.dT = {}))[e.team] = till; G.reveal.push({ team: e.team, x: t.x, z: t.z, r: 4, until: till }); } });
      if (d.hull && e.v > .5) e.mvT = G.t;
      if (d.tow && !dark && !(e.towT > G.t) && !(e.v > .5)) tow(e);
      if (d.bags) near(e.x, e.z, d.bags, t => { if (t.team === e.team && t.kind === 'unit' && t.def.armor === 'inf' && d2(e, t) < d.bags) t.bagT = till; });
      if (d.wire) {
        let crush = false; near(e.x, e.z, d.wire + 3, t => { if (t.team === e.team || t.kind !== 'unit' || t.p < 0 || t.def.fly) return; const dd = d2(e, t); if (t.def.armor === 'inf') { if (dd < d.wire) t.wireT = till; } else if (dd < d.wire * .6 + t.r * .6 && t.v > .5) crush = true; });
        if (crush) { clearWork(e); continue; }   /* a vehicle driving over wire flattens it */
      }
      if (d.fort && !(e.v > .5) && !dark) near(e.x, e.z, d.fort, t => { if (t.team === e.team && t.kind === 'unit' && t.def.armor === 'inf' && d2(e, t) < d.fort) t.covT = till; });
      if (e.burnT > G.t && unit) { e.hp -= e.maxHp * .03 * dt; if (e.hp <= 0) { kill(e, G.byId.get(e.burnBy) || null); continue; } }
      if (d.aura) near(e.x, e.z, d.aura, t => { if (t.p === e.p && (!d.auraAir || t.def.fly) && t.kind === 'unit' && d2(e, t) < d.aura) t.cmdT = till; });
      if (d.heal && !dark) near(e.x, e.z, d.heal.r, t => { if (t.team === e.team && t !== e && t.kind === 'unit' && t.hp < t.maxHp && t.def.tags.includes(d.heal.tag) && d2(e, t) < d.heal.r) { t.hp = Math.min(t.maxHp, t.hp + t.maxHp * d.heal.rate * (d.heal.triage && t.hp < t.maxHp * .4 ? 2 : 1) * dt); G.fx.heal(t); } });
      if (!unit) { if (d.f === 'ashfall' && e.hp < e.maxHp && G.t - e.hitT > 8) e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .008 * dt); continue; }
      if (pl.logi && d.role) {
        if (e.hp < e.maxHp && G.t - e.hitT > 4) e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .015 * dt);
        if (d.role === 'hauler') { if (G.t - e.hitT < 1 && e.hp < e.maxHp * .55 && !e.fleeT) { const b = dropFor(e); if (b) { e.fleeT = G.t + 14; e.o = { t: 'move', x: b.x, z: b.z + b.r + 3 }; goto(e, b.x, b.z + b.r + 3); } } else if (e.fleeT && G.t > e.fleeT) { e.fleeT = 0; if (e.o.t === 'idle' || e.o.t === 'move') e.o = { t: 'haul', st: e.carry > 0 ? 2 : 0, pile: -1 }; } }
        else if (d.role === 'builder' && e.o.t === 'idle') { let b = null, bd = 60; for (const x of pl.blds) if (x.done && x.hp < x.maxHp * .9 && d2(e, x) < bd) { bd = d2(e, x); b = x; } if (b) e.o = { t: 'repair', tgt: b.id }; }
      }
      if ((e.kit === 'fix' || pl.ch === 'log') && e.hp < e.maxHp && G.t - e.hitT > 6 && G.t - e.fireT > 4) e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .012 * dt);
      if (d.income && e.o.t === 'idle' && !moving(e) && (e.incA = (e.incA || 0) + dt) >= 2) { e.incA = 0; pl.credits += d.income; pl.stats.earned += d.income; G.fx.cash(e, d.income); }
      if (d.salv) for (const w of G.wrecks) if (w.amt > 0 && hyp(w.x - e.x, w.z - e.z) < e.r + 2.4) {
        pl.credits += w.amt; pl.stats.earned += w.amt; G.fx.cash(e, w.amt); w.amt = 0; G.fx.salvage(w);
        if (d.f === 'ashfall' && d.w) { e.scr = (e.scr || 0) + 1; if (e.scr === 1 || e.scr === 3) { e.up = (e.up || 0) + 1; e.dmgM *= 1.12; const k = e.hp / e.maxHp; e.maxHp = Math.round(e.maxHp * 1.12); e.hp = e.maxHp * k; G.fx.promote(e); } }
      }
    }
  }

  /* ---------- autonomous units: zone + doctrine, bandwidth, readable rules ---------- */
  const coverAt = (team, x, z, air) => { let n = 0; near(x, z, 44, t => { if (!t.alive || t.team === team || t.p < 0 || !G.sees(team, t)) return; const w = t.def.w; if (w && (air ? w.aa : w.ag !== false && t.kind === 'bld') && hyp(t.x - x, t.z - z) < w.range + 3) n++; }); return n; };
  function homeOf(e, pl) {
    const role = e.def.fly ? 'airfield' : 'wolfbay'; let b = null, bd = 1e9;
    for (const x of pl.blds) if (x.done && (x.def.role === role || x.def.role === 'hq')) { const dd = d2(e, x) + (x.def.role === role ? 0 : 60); if (dd < bd) { bd = dd; b = x; } }
    return b || { x: pl.sx, z: pl.sz, r: 6 };
  }
  /* Strike: goes for what keeps a base standing, defended or not. */
  const strikeVal = (team, t) => { const td = t.def; if (td.bait) return 5; if (t.kind === 'unit') return td.tags.includes('arty') ? (t.pT && t.pT[team] > G.t ? 5 : 2.5) : isAD(td) || td.radar ? 3 : 0; return td.role === 'power' ? 5 : isAD(td) || td.pd ? 4 : td.cbr || td.role === 'relay' ? 4 : td.role === 'tech' && td.f === 'ashfall' ? 4 : td.role === 'depot' ? 2 : td.w ? 2 : 0; };
  /* Leonidas: a microwave pulse down the busiest bearing. It burns out small drones and nothing else, and every pulse gives its position away. */
  function hpmThink(e) {
    const H = e.def.hpm; if (e.hpT > G.t || e.in || e.off > G.t || e.jamT > G.t) return;
    const ts = []; near(e.x, e.z, H.range, t => { if (t.alive && t.team !== e.team && t.kind === 'unit' && t.def.tags.includes('drone') && t.def.w && t.def.w.type === 'kamikaze' && d2(e, t) < H.range && G.sees(e.team, t)) ts.push(t); });
    if (!ts.length) return;
    let ba = 0, bn = 0; for (const t of ts) { const a = Math.atan2(t.x - e.x, t.z - e.z); let n = 0; for (const q of ts) { let da = Math.atan2(q.x - e.x, q.z - e.z) - a; da = Math.atan2(Math.sin(da), Math.cos(da)); if (Math.abs(da) <= H.cone / 2) n++; } if (n > bn) { bn = n; ba = a; } }
    e.hpT = G.t + H.every; e.trot = ba; G.fx.hpm(e, ba, H); const src = e;
    for (const t of ts) { let da = Math.atan2(t.x - e.x, t.z - e.z) - ba; da = Math.atan2(Math.sin(da), Math.cos(da)); if (Math.abs(da) <= H.cone / 2) { G.fx.boom(t.x, gy(t.x, t.z) + t.h, t.z, 1.2, 'he'); kill(t, src); } }
    for (const tm of teams) if (tm !== e.team) { G.reveal.push({ team: tm, x: e.x, z: e.z, r: 6, until: G.t + H.reveal }); (e.dT || (e.dT = {}))[tm] = G.t + H.reveal; }
  }
  /* Logistics strain: an army past what the supply chain carries costs money every second. Depots and the Logistics AI carry more. */
  function updStrain(pl) {
    let v = 0; for (const u of pl.units) { const ud = u.def; if (ud.role || ud.auto) continue; v += ud.cost + STRAIN.head; }
    const free = STRAIN.free + (pl.has.depot || 0) * STRAIN.depot + (pl.logi ? STRAIN.logi : 0), over = Math.max(0, v - free), band = over <= 0 ? 0 : over <= STRAIN.step ? 1 : over <= STRAIN.step * 2 ? 2 : 3, per = band ? Math.round(over * STRAIN.r[band - 1]) : 0;
    const st = pl.strain; if (band > st.band && band > (st.top || 0)) { st.top = band; G.ev.push({ k: 'strain', p: pl.i, band }); } if (!band) st.top = 0;
    st.v = v; st.free = free; st.over = over; st.band = band; st.per = per;
    st.acc += per / 60; const pay = Math.min(pl.credits, Math.floor(st.acc)); if (pay > 0) { pl.credits -= pay; pl.stats.upkeep += pay; } st.acc -= Math.floor(st.acc);
  }
  /* Strategic points: from minute twelve, the side that holds more of the map's oil and strongpoints than anyone else fills a meter and wins when it is full. */
  function updVP() {
    const V = G.vp, pts = {}; let tot = 0;
    for (const t of teams) pts[t] = 0;
    for (const e of G.ents) { if (!e.alive || e.kind !== 'bld') continue; const d = e.def, w = d.role === 'derrick' ? (d.pay > 25 ? VP.refinery : VP.derrick) : d.mdl === 'fort' ? VP.fort : 0; if (!w) continue; tot += w; const h = d.civ ? (usedIn(e) ? G.players[e.occ] : null) : e.p >= 0 ? G.players[e.p] : null; if (h && h.alive) pts[h.team] += w; }
    V.pts = pts; V.total = tot; V.goal = Math.max(600, tot * VP.per);
    if (G.t < VP.start || G.over) return;
    let lead = -1, a = 0, b = 0; for (const t of teams) { if (pts[t] > a) { b = a; a = pts[t]; lead = t; } else if (pts[t] > b) b = pts[t]; }
    V.lead = a > b ? lead : -1; if (a <= b) return;
    const was = V.score[lead] / V.goal; V.score[lead] += a - b; const now = V.score[lead] / V.goal;
    for (const th of [.5, .8]) if (was < th && now >= th) G.ev.push({ k: 'vp', team: lead, pct: th });
    if (now >= 1) { G.over = true; G.winTeam = lead; G.vpWin = true; G.ev.push({ k: 'over', team: lead, vp: 1 }); }
  }
  function autoThink(e) {
    const d = e.def, pl = G.players[e.p], ms = e.ms, jet = d.jet, home = homeOf(e, pl), hx = home.x, hz = home.z + home.r + 6;
    let use = 0; for (const u of pl.units) if (u.def.bw && u.id <= e.id) use += u.def.bw;
    e.stall = use > pl.bwCap;
    const hold = () => { e.tgt = 0; if (jet) { if (e.st !== 'park' && e.o.t !== 'rtb') e.o = { t: 'rtb' }; } else if (d.fw) e.o = { t: 'idle', ax: hx, az: hz + 8 }; else if (hyp(e.x - hx, e.z - hz) > 9 && e.o.t !== 'move') { e.o = { t: 'move', x: hx, z: hz }; reqPath(e, hx, hz); } };
    if (e.spT > G.t) { if (d.fly) hold(); else { e.tgt = 0; halt(e); e.o = { t: 'idle', ax: e.x, az: e.z }; e.cd = Math.max(e.cd, 1.2); } return; }
    if (e.stall) { hold(); return; }
    if (!ms) { if (d.fly) hold(); return; }
    const standoff = (x, z, r) => { if (!coverAt(e.team, x, z, true)) return [x, z]; const L = hyp(hx - x, hz - z) || 1; return [x + (hx - x) / L * r, z + (hz - z) / L * r]; };
    if (jet) { if (e.st === 'park') { if (e.ammo < e.maxAmmo || e.hp < e.maxHp * .8) return; } else if (e.o.t === 'rtb') return; else if (e.hp < e.maxHp * .6) { e.o = { t: 'rtb' }; return; } }
    else if (e.fix) { if (e.hp >= e.maxHp * .95) e.fix = 0; else { hold(); if (hyp(e.x - hx, e.z - hz) < 22) e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .03); return; } }
    else if (e.hp < e.maxHp * .4) { e.fix = 1; hold(); return; }
    if (d.sead) { seadThink(e, pl, ms); return; }
    if (d.hive) {
      const ts = []; near(e.x, e.z, 62, t => { if (t.alive && t.team !== e.team && t.p >= 0 && t.def.role !== 'derrick' && G.sees(e.team, t) && d2(e, t) < 62) ts.push(t); });
      if (ts.length) { if (!e.hvA) e.hvA = [e.x, e.z]; e.hvN = G.t + 12; } else if (G.t > (e.hvN || 0)) e.hvA = null;
      const off = e.hvA || standoff(ms.x, ms.z, ms.r); e.o = { t: 'idle', ax: off[0], az: off[1] }; e.hvT = (e.hvT || 0) + .5;
      if (e.hvT >= d.hive.every && (pl.cnt[d.hive.id] || 0) < d.hive.max) {
        if (ts.length) { e.hvT = 0; let T = ts[Math.floor(rng() * ts.length)]; if (ms.doc === 'strike') { let bv = 0; for (const t of ts) { const v = strikeVal(e.team, t); if (v > bv) { bv = v; T = t; } } } const m = addUnit(d.hive.id, e.p, e.x, e.z, e.rot); m.h = e.h - 2; pl.stats.built--; m.tgt = T.id; m.o = { t: 'attack', tgt: T.id }; G.fx.spawn(m); }
      }
      return;
    }
    let cx = ms.x, cz = ms.z; const strike = ms.doc === 'strike', esc = ms.doc === 'escort', R = ms.r * (esc && d.fly ? 2 : 1);
    if (esc) { let b = null, bd = 60; for (const u of pl.units) if (u.def.w && !u.def.auton && !u.def.auto && !u.def.role && !u.def.jet && !u.in) { const dd = hyp(u.x - ms.x, u.z - ms.z); if (dd < bd) { bd = dd; b = u; } } if (b) { cx = b.x; cz = b.z; } }
    let best = null, bs = .05;
    near(cx, cz, R, t => {
      if (!t.alive || t.team === e.team || t.p < 0 || t.def.role === 'derrick' || !(strike ? knows(e.team, t) : G.sees(e.team, t)) || hyp(t.x - cx, t.z - cz) > R + (strike ? t.r : 0) || pickW(e, t) < 0) return;
      const td = t.def; let v;
      if (td.bait) v = 5;
      else if (esc) v = td.w ? 2 + td.cost / 1000 : .5;
      else if (ms.doc === 'hunt') { if (td.armor === 'inf') return; v = td.role === 'hauler' ? 6 : td.cost / 400; }
      else if (strike) { v = strikeVal(e.team, t); if (!v) return; }
      else v = td.role === 'hauler' || td.role === 'builder' ? 6 : td.role === 'power' || td.role === 'depot' || td.tags.includes('arty') ? 3 : t.kind === 'bld' && !td.w ? 1.5 : td.w ? .4 : 1;
      if (strike) v /= 1 + .25 * coverAt(e.team, t.x, t.z, d.fly);
      else if (!esc) { const n = coverAt(e.team, t.x, t.z, d.fly); if (n > 1) return; if (n) v *= .15; }
      v /= 1 + hyp(t.x - e.x, t.z - e.z) / 60;
      if (v > bs) { bs = v; best = t; }
    });
    if (best) { e.tgt = best.id; if (e.o.t !== 'attack' || e.o.tgt !== best.id) { if (!d.fly) halt(e); e.o = { t: 'attack', tgt: best.id, auto: 1 }; } return; }
    if (jet) { if (e.st === 'park') { if (!(e.sortT > G.t)) { e.sortT = G.t + 40; e.o = { t: 'move', x: cx, z: cz }; } } else if (e.o.t !== 'move') e.o = { t: 'move', x: cx, z: cz }; }
    else if (d.fw) { const off = esc ? [cx, cz] : standoff(cx, cz, R); e.o = { t: 'idle', ax: off[0], az: off[1] }; }
    else if (e.o.t === 'attack' || hyp(e.x - cx, e.z - cz) > (esc ? 8 : R * .5)) { const a = (e.id % 8) / 8 * TAU; let tx = cx + Math.cos(a) * 4.5, tz = cz + Math.sin(a) * 4.5; if (!free(cellAt(tx, tz), false)) { const c = nearFree(M.cellC(tx), M.cellC(tz), false, 12); if (c >= 0) { tx = M.cwx(c % N); tz = M.cwx(c / N | 0); } } if (e.o.t !== 'amove' || hyp(e.o.x - tx, e.o.z - tz) > 6) { e.tgt = 0; e.o = { t: 'amove', x: tx, z: tz }; reqPath(e, tx, tz); } }
  }

  /* ---------- the F-35: finds and kills defenses on its own ----------
     It plans from what its side has laid eyes on (buildings stay known once seen, vehicles only while in sight). Air defenses come first,
     then guns and held garrisons. A site that other batteries cover is worth less, so it takes a defended base apart from the edge, and a
     site a wingman already has enough missiles going to is left to them. With nothing known it flies out to look. */
  function updKnown() { for (const b of G.ents) if (b.kind === 'bld' && b.team >= 0 && b.done) for (const t of teams) if (t !== b.team && !(b.kn && b.kn[t]) && G.sees(t, b)) (b.kn || (b.kn = {}))[t] = 1; }
  const isAD = d => !!d.w && !!d.w.aa && (d.w.ag === false || d.tags.includes('aa'));
  const knows = (team, t) => (t.kind === 'bld' ? t.done && (G.sees(team, t) || !!(t.kn && t.kn[team])) : G.sees(team, t));
  const seadVal = t => { const td = t.def; if (td.bait) return 3; if (t.kind === 'unit') return isAD(td) || td.radar ? 3 : 0; return isAD(td) || td.pd ? 4 : td.w ? 2 : td.cbr ? 2 : td.gar && usedIn(t) ? 1.5 : 0; };
  const adCover = (team, t) => { let n = 0; near(t.x, t.z, 44, q => { if (q !== t && q.alive && q.team !== team && q.team >= 0 && !q.in && isAD(q.def) && knows(team, q) && d2(q, t) < q.def.w.range + 4) n++; }); return n; };
  function seadThink(e, pl, ms) {
    const all = DOCS[ms.doc].all, w = e.def.w; let best = null, bs = 0;
    for (const t of G.ents) {
      if (!t.alive || t.team === e.team || t.team < 0 || t.in) continue;
      let v = seadVal(t); if (!v || !knows(e.team, t) || pickW(e, t) < 0) continue;
      if (!all && hyp(t.x - ms.x, t.z - ms.z) > ms.r + t.r) continue;
      let sent = 0; for (const u of pl.units) if (u !== e && u.def.sead) sent += (u.o.t === 'attack' && u.o.tgt === t.id ? u.ammo * u.def.w.dmg * DMG[u.def.w.type][t.def.armor] : 0) + (u.pdId === t.id && u.pdT > G.t ? u.pdDmg : 0);
      if (sent >= t.hp) v *= .1;
      v /= (1 + adCover(e.team, t)) * (1 + hyp(t.x - e.x, t.z - e.z) / 150);
      if (e.o.t === 'attack' && e.o.tgt === t.id) v *= 1.4;
      if (v > bs) { bs = v; best = t; }
    }
    if (best) { e.tgt = best.id; if (e.o.t !== 'attack' || e.o.tgt !== best.id) e.o = { t: 'attack', tgt: best.id, auto: 1 }; return; }
    if (e.st === 'park') { if (e.sortT > G.t) return; e.sortT = G.t + 50; } else if (e.o.t === 'move') return;
    let sx = ms.x, sz = ms.z;
    if (all) { const foes = G.players.filter(q => q.alive && q.team !== e.team); if (!foes.length) return; const q = foes[(e.scN = (e.scN || 0) + 1) % foes.length]; sx = q.hq && q.hq.alive ? q.hq.x : q.sx; sz = q.hq && q.hq.alive ? q.hq.z : q.sz; }
    e.tgt = 0; e.o = { t: 'move', x: sx, z: sz };
  }

  /* ---------- supply drops ----------
     With cfg.drops on, a crate parachutes onto contested ground every so often (first at 1:15, then every 55 s, two on the ground at most).
     The first ground unit to reach it opens it for cash, a field promotion, a repair or an intel sweep. Crates use their own random stream
     and id counter, so they never shift the rest of the match's random numbers or entity ids. */
  const CRATE = { first: 75, every: 55, max: 2, fall: 6, life: 90, cash: 800 }, crng = mkRng((cfg.seed || 1) * 613 + 29);
  G.crates = []; G.dropT = CRATE.first; let crateId = 1;
  function dropCrate() {
    const ps = G.players.filter(p => p.alive); if (ps.length < 1) return;
    for (let k = 0; k < 16; k++) {
      const a = ps[Math.floor(crng() * ps.length)], b = ps.length > 1 ? ps[Math.floor(crng() * ps.length)] : null;
      let x, z;
      if (b && b !== a && b.team !== a.team) { const u = .3 + crng() * .4, ang = crng() * TAU, s = hyp(b.sx - a.sx, b.sz - a.sz) * .18 * crng(); x = a.sx + (b.sx - a.sx) * u + Math.cos(ang) * s; z = a.sz + (b.sz - a.sz) * u + Math.sin(ang) * s; }
      else { const ang = crng() * TAU, r = HALF * (.15 + crng() * .55); x = Math.cos(ang) * r; z = Math.sin(ang) * r; }
      if (Math.abs(x) > HALF - 12 || Math.abs(z) > HALF - 12) continue;
      const c = cellAt(x, z); if (c < 0 || !free(c, false)) continue;
      let close = false; for (const pl of G.players) for (const bd of pl.blds) if (bd.alive && hyp(bd.x - x, bd.z - z) < 28) { close = true; break; }
      if (close || G.crates.some(q => hyp(q.x - x, q.z - z) < 30)) continue;
      const r = crng(), kind = r < .35 ? 'cash' : r < .6 ? 'vet' : r < .8 ? 'repair' : 'intel';
      const cr = { id: crateId++, x, z, kind, land: G.t + CRATE.fall, until: G.t + CRATE.fall + CRATE.life };
      G.crates.push(cr); G.fx.crate(cr); G.ev.push({ k: 'drop', x, z, id: cr.id }); return;
    }
  }
  function openCrate(cr, e) {
    const pl = G.players[e.p]; cr.taken = e.p; let amt = 0, n = 0;
    if (cr.kind === 'cash') { amt = CRATE.cash; pl.credits += amt; pl.stats.earned += amt; G.fx.cash(e, amt); }
    else if (cr.kind === 'vet') near(cr.x, cr.z, 12, u => { if (u.alive && u.kind === 'unit' && u.p === e.p && !u.in && !u.def.role && u.vet < 3 && hyp(u.x - cr.x, u.z - cr.z) < 12) { promote(u, u.vet + 1); u.xp = Math.max(u.xp, RANKS[u.vet].xp); G.fx.promote(u); n++; } });
    else if (cr.kind === 'repair') near(cr.x, cr.z, 16, u => { if (u.alive && u.kind === 'unit' && u.p === e.p && !u.in && u.hp < u.maxHp && hyp(u.x - cr.x, u.z - cr.z) < 16) { u.hp = u.maxHp; G.fx.heal(u); n++; } });
    else for (const q of G.players) if (q.alive && q.team !== e.team) { for (const b of q.blds) if (b.alive && b.def.role === 'hq') G.reveal.push({ team: e.team, x: b.x, z: b.z, r: 34, until: G.t + 10 }); n++; }
    pl.xp += 150; pl.stats.crates = (pl.stats.crates || 0) + 1;
    G.fx.crateOpen(cr, e); G.ev.push({ k: 'crate', p: e.p, kind: cr.kind, x: cr.x, z: cr.z, amt, n, id: cr.id });
  }
  function updCrates() {
    if (G.t >= G.dropT) { G.dropT = G.t + CRATE.every; if (G.crates.length < CRATE.max) dropCrate(); }
    for (const cr of G.crates) {
      if (cr.taken !== undefined || G.t < cr.land) continue;
      let best = null; near(cr.x, cr.z, 3.5, u => { if (u.alive && u.kind === 'unit' && u.p >= 0 && !u.in && !u.def.fly && u.h < 2 && !u.def.auto && hyp(u.x - cr.x, u.z - cr.z) < u.r + 1.6 && (!best || u.id < best.id)) best = u; });
      if (best) openCrate(cr, best);
    }
    G.crates = G.crates.filter(cr => cr.taken === undefined && cr.until > G.t);
  }

  /* ---------- tick ---------- */
  index(); updVision();
  for (const pl of G.players) if (pl.ai) aiInit(G, pl);
  G.step = () => {
    if (G.over) return;
    G.tick++; G.t += DT;
    index();
    if (G.tick % 8 === 0) updVision();
    if (G.tick % 15 === 0 && G.zones.length) updZones();
    if (G.tick % 15 === 0) updKnown();
    for (let i = 0; i < G.later.length; i++) if (G.later[i].t <= G.t) { const l = G.later[i]; G.later.splice(i--, 1); l.fn(); }
    for (const pl of G.players) {
      if (!pl.alive) continue; pl.xp += .5 * DT;
      while (pl.rank < RANK_XP.length && pl.xp >= RANK_XP[pl.rank]) { pl.rank++; G.ev.push({ k: 'rank', p: pl.i, rank: pl.rank }); }
      const k = DT * (pl.has.relay && !pl.lowPower ? 1.25 : 1); for (const s of pl.pw) { if (POW[s.id].gate) { if (pl.locked(s)) s.cd = s.max; else if (s.cd > 0 && !pl.lowPower) s.cd = Math.max(0, s.cd - DT); } else if (s.cd > 0 && !pl.locked(s)) s.cd = Math.max(0, s.cd - k); }
    }
    if (G.tick % 30 === 7) { for (const pl of G.players) if (pl.alive) updStrain(pl); if (G.vp) updVP(); }
    if (G.tick % 10 === 0) updAuras();
    updDowned();
    if (cfg.drops && G.tick % 5 === 0) updCrates();
    runPaths();
    const E = G.ents, n = E.length;
    for (let i = 0; i < n; i++) {
      const e = E[i]; if (!e.alive) continue;
      if (e.kind === 'bld') { updBld(e); continue; }
      e.px = e.x; e.pz = e.z; e.prot = e.rot; e.ph = e.h; e.ptrot = e.trot;
      const d = e.def;
      if (e.in) { const c = e.in > 0 ? G.byId.get(e.in) : null; if (c) { e.x = c.x; e.z = c.z; } if (e.in < 0 && e.hp < e.maxHp) e.hp = Math.min(e.maxHp, e.hp + e.maxHp * .03 * DT); continue; }
      const rate = DT * (e.jamT > G.t ? .8 : 1) * (e.cmdT > G.t ? 1.15 : 1);
      if (e.cd > 0) e.cd -= rate; if (e.cd2 > 0) e.cd2 -= rate;
      if (d.ride) garFire(e);
      if (e.jamT > G.t && d.w && d.tags.includes('drone')) { if (d.w.type === 'kamikaze') { e.hp -= 45 * DT; if (e.hp <= 0) { kill(e, null); continue; } } else e.cd = Math.max(e.cd, .5); }
      if (e.hk) updHack(e);
      if (e.off > G.t && !d.fly) continue;
      if (d.auton && (G.tick + e.id) % 15 === 0) autoThink(e);
      if (d.hpm && (G.tick + e.id) % 6 === 0) hpmThink(e);
      if (d.auto && d.w && G.t - e.born > (d.life || 70)) { kill(e, null); continue; }
      if (e.drop) { e.h = Math.max(0, e.h - 8 * DT); if (e.h <= 0) { e.drop = 0; G.fx.boom(e.x, gy(e.x, e.z), e.z, 2, 'dust'); } continue; }
      if (d.jet) updJet(e); else if (d.fw) updFw(e); else if (d.role === 'hauler') updHauler(e); else if (d.role === 'builder') updBuilder(e); else if (e.o.t === 'capture') updCapture(e); else if (e.o.t === 'enter') updEnter(e); else if (e.o.t === 'sweep') updSweep(e); else if (e.o.t === 'build' && d.eng) updBuilder(e); else updCombat(e);
      if (e.v > .5) e.mvT = G.t;
    }
    separate();
    if (G.tick % 2 === 0 && G.pds.length && G.projs.length) updPD();
    updProjs();
    for (const pl of G.players) if (pl.ai && pl.alive && (G.tick + pl.i * 4) % 15 === 0) aiStep(G, pl);
    if (G.tick % 30 === 0) {
      /* A commander is out when nothing is left that can rebuild or fight on: no builder, no headquarters, no production.
         One who can no longer rebuild has every remaining building shown to the enemy. */
      for (const pl of G.players) {
        if (!pl.alive) continue;
        const reb = pl.units.some(u => u.def.role === 'builder') || pl.blds.some(b => b.def.role === 'hq'), prod = pl.blds.some(b => F[pl.f].trains[b.def.role]);
        pl.out = !reb && !prod;
        if (!reb && prod) { if (!pl.exposed) { pl.exposed = true; G.ev.push({ k: 'exposed', p: pl.i }); } for (const t of teams) if (t !== pl.team) for (const b of pl.blds) G.reveal.push({ team: t, x: b.x, z: b.z, r: b.r + 8, until: G.t + 1.6 }); } else pl.exposed = false;
      }
      for (const pl of G.players) if (pl.alive && pl.out) { pl.alive = false; G.ev.push({ k: 'defeat', p: pl.i }); for (const e of G.ents) if (e.p === pl.i) { if (e.def.role === 'derrick') { e.p = -1; e.team = -1; } else kill(e, null); } }
      const alive = new Set(G.players.filter(p => p.alive).map(p => p.team));
      if (alive.size <= 1) { G.over = true; G.winTeam = alive.size ? [...alive][0] : -1; G.ev.push({ k: 'over', team: G.winTeam }); }
    }
  };
  G.setAI = (pi, level) => { const pl = G.players[pi]; if (pl && !pl.ai) { pl.ai = level; aiInit(G, pl); } };
  G.hash = () => { let h = G.tick | 0; const mix = v => { h = (Math.imul(h ^ (v | 0), 0x45d9f3b) + 0x9e3779b9) | 0; }; for (const e of G.ents) { mix(e.id); mix(e.x * 256); mix(e.z * 256); mix(e.hp * 16); } for (const pl of G.players) mix(pl.credits); return h; };
  return G;
}
