import { F, U, B, POW, GENERALS, COLORS, DIFF, RANKS, gensOf, costOf, CHOICE, KIT, DOCS, hasReq, mayField, reqText, UPG, UPGS, bldFor, MARK_COST, STRAIN } from './data.js';
import { MAPS, mapById, buildMap } from './maps.js';
import { $, fmtTime, clamp } from './util.js';
import { sfx, initAudio, setVolume, setListener } from './audio.js';
import { load as loadCareer, save as saveCareer, tracker, levelOf, xpFor, titleOf, insignia, MEDALS, contractText, contractXp, callsign, VET_RANK } from './career.js';

const el = (tag, cls, html) => { const e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; return e; };
const HOT = ['Q', 'W', 'E', 'R', 'T', 'Y', 'Z', 'X', 'C', 'V', 'B', 'N'];
const WT = { laser: 'Laser', thermo: 'Thermobaric', emp: 'EMP', charge: 'Demolition', bullet: 'Small arms', autocannon: 'Autocannon', cannon: 'Tank gun', missile: 'Guided missile', sam: 'Anti-air missile', arty: 'Artillery', rocket: 'Rockets', bomb: 'Bombs', kamikaze: 'Warhead' };
/* command icons: 24px line art, drawn in the button's accent colour */
const ICON = {
  amove: '<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="1.5" fill="currentColor"/><path d="M12 2v5M12 17v5M2 12h5M17 12h5"/>',
  guard: '<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M9 12l2 2 4-4"/>',
  stop: '<rect x="6" y="6" width="12" height="12" rx="2"/>',
  unload: '<path d="M4 14v6h16v-6M12 3v12M7 10l5 5 5-5"/>',
  gather: '<path d="M3 8l9-5 9 5v8l-9 5-9-5zM3 8l9 5 9-5M12 13v8"/>',
  sell: '<circle cx="12" cy="12" r="9"/><path d="M15 9.5c-.4-1.4-1.6-2.3-3-2.3-1.7 0-3 1-3 2.4s1.3 2.1 3 2.4 3 1 3 2.4-1.3 2.4-3 2.4c-1.4 0-2.6-.9-3-2.3M12 5.5v1.7M12 16.8v1.7"/>',
  research: '<path d="M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.8 3h10.4a2 2 0 0 0 1.8-3l-5-9V3M7.5 15h9"/>',
  upgrade: '<path d="M6 12l6-6 6 6M6 19l6-6 6 6"/>',
  rtb: '<path d="M3 11l9-7 9 7M5 10v10h14V10M10 20v-5h4v5"/>',
  kit: '<rect x="3" y="8" width="18" height="12" rx="1.5"/><path d="M9 8V5h6v3M3 13h18M11 13v2h2v-2"/>',
  zone: '<circle cx="12" cy="12" r="8.5" stroke-dasharray="3.2 2.6"/><circle cx="12" cy="12" r="2.5"/>',
  auto: '<circle cx="12" cy="12" r="3.2"/><path d="M12 2v3.5M12 18.5V22M2 12h3.5M18.5 12H22M4.9 4.9l2.5 2.5M16.6 16.6l2.5 2.5M4.9 19.1l2.5-2.5M16.6 7.4l2.5-2.5"/>',
  logi: '<circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="6" r="2.5"/><circle cx="12" cy="18" r="2.5"/><path d="M7.2 8.2l3.6 7.6M16.8 8.2l-3.6 7.6M8.5 6h7"/>',
  doctrine: '<path d="M5 21V4M5 4h12l-2.5 4.5L17 13H5"/>',
  sweep: '<circle cx="10" cy="10" r="6"/><path d="M14.5 14.5L21 21M7.5 10h5M10 7.5v5"/>',
};
const svg = (d, cls) => `<svg class="${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
const LOCK = '<svg class="lk" viewBox="0 0 16 16" aria-hidden="true"><path fill="currentColor" d="M4 7V5a4 4 0 0 1 8 0v2h1v8H3V7zm2 0h4V5a2 2 0 0 0-4 0z"/></svg>';
/* button cost chip: $950, $1.2k, $12.5k (tooltip keeps the exact figure) */
const money = c => '$' + (c < 1000 ? c : +(c / 1000).toFixed(2) + 'k');
const hpCol = k => (k > .6 ? 'var(--ok)' : k > .3 ? 'var(--mid)' : 'var(--bad)');
const picId = d => (d.kind === 'bld' ? (d.role === 'derrick' ? 'b_derrick' : 'b_' + d.role) : d.kind === 'unit' ? d.id : 'p_' + d.id);

export function createUI(R, app) {
  const ov = $('#ov'), octx = ov.getContext('2d'), cv = R.renderer.domElement, mini = $('#mini'), mctx = mini.getContext('2d');
  let G = null, me = 0, pl = null, spectate = false, mode = null, drag = null, panelSig = '', btns = [], lastClick = { t: 0, id: 0 }, miniBase = null, fogCv = null, miniT = 0, shown = 0, ended = false, alertAt = null, pings = []; let rankShown = -1, barH = 200, selSig = '';
  const mouse = { x: 0, y: 0, in: false, out: null }, keys = {}, groups = {}, pics = {};
  const ART = window.__ART;

  /* ---------- portraits: real photo when the slot has one, rendered model otherwise ---------- */
  function pic(def) {
    const id = picId(def); let p = pics[id]; if (p) return p.url;
    p = pics[id] = { url: '', els: new Set() };
    const done = () => { panelSig = ''; for (const e of p.els) if (e.isConnected && p.url) e.style.backgroundImage = `url("${p.url}")`; p.els.clear(); };
    const fallback = () => { p.url = def.kind === 'bld' || def.kind === 'unit' ? R.cameo(def) : ''; done(); };
    if (ART) { if (ART[id]) p.url = ART[id]; else fallback(); }
    else { const im = new Image(); im.onload = () => { p.url = im.src; done(); }; im.onerror = fallback; im.src = 'art/' + id + '.jpg'; }
    return p.url;
  }
  const bg = (e, def) => { const u = pic(def); if (!u) pics[picId(def)].els.add(e); e.style.backgroundImage = u ? `url("${u}")` : 'linear-gradient(135deg,#2a3440,#11161c)'; };

  /* ---------- messages ---------- */
  const msgT = {};
  function msg(text, cls = '', key) { const now = performance.now(); if (key) { if (now - (msgT[key] || 0) < 4000) return; msgT[key] = now; } const m = $('#msgs'), d = el('div', cls, text); m.appendChild(d); while (m.children.length > 6) m.firstChild.remove(); setTimeout(() => d.remove(), 7000); }


  /* ---------- career, announcer ---------- */
  let career = loadCareer(), trk = null, histT = 0, scoreShown = 0;
  const lvPct = xp => { const lv = levelOf(xp), a = xpFor(lv), b = xpFor(lv + 1); return { lv, p: (xp - a) / (b - a), into: xp - a, need: b - a }; };
  function ann(big, small = '', cls = '') {
    const box = $('#ann'), d = el('div', 'a ' + cls, `<b>${big}</b>${small ? `<small>${small}</small>` : ''}`);
    box.appendChild(d); while (box.children.length > 3) box.firstChild.remove(); setTimeout(() => d.remove(), 3300);
  }
  const MULTI = { 6: ['Multi kill', 'multi'], 12: ['Rampage', 'multi'], 20: ['Unstoppable', 'multi'] };
  function announce(list) {
    for (const a of list) {
      if (a.medal) { const M = MEDALS[a.medal]; ann(`<i>${M.ic}</i>Medal: ${M.name}`, M.desc, 'medal'); sfx('medal'); }
      else if (a.contract) { ann('Contract complete', `${contractText(a.contract)} · +${contractXp(a.contract).toLocaleString('en-US')} XP`, 'con'); sfx('medal'); }
      else if (a.multi) { ann(MULTI[a.multi][0], a.multi + ' kills in 4 seconds'); sfx('multi'); }
    }
  }
  function renderCareer() {
    const c = career, L = lvPct(c.xp), box = $('#career'); if (!box) return;
    box.innerHTML = `<div class="crow">${insignia(L.lv)}<div><b>${titleOf(L.lv)}</b><small>Command level ${L.lv}</small></div></div>
      <div class="xpb"><i style="width:${(L.p * 100).toFixed(1)}%"></i></div><div class="xpt"><span>${L.into.toLocaleString('en-US')} / ${L.need.toLocaleString('en-US')} XP</span><span>${(() => { let k = L.lv + 1; while (titleOf(k) === titleOf(L.lv) && k < L.lv + 12) k++; return `${titleOf(k)} at level ${k}`; })()}</span></div>
      <div class="cst"><div><b>${c.wins}</b>Wins</div><div><b>${c.streak}</b>Streak</div><div><b>${Object.keys(c.medals).length}/${Object.keys(MEDALS).length}</b>Medals</div></div>
      <div class="con"><h4>Contracts</h4>${c.contracts.map(k => `<div><span class="x">+${contractXp(k).toLocaleString('en-US')} XP</span>${contractText(k)}<div class="bar"><i style="width:${k.have / k.goal * 100}%"></i></div></div>`).join('')}</div>`;
  }
  function renderRecord() {
    const c = career, L = lvPct(c.xp), t = c.totals, fr = Object.keys(F).map(k => { const r = c.byF[k] || { w: 0, l: 0 }; return `${F[k].short || F[k].name}: ${r.w}–${r.l}`; }).join(' · ');
    $('#recb').innerHTML = `<div class="crow">${insignia(L.lv)}<div><b>${titleOf(L.lv)} · level ${L.lv}</b><small>${c.xp.toLocaleString('en-US')} career XP · ${c.played} matches · ${c.wins} wins · best streak ${c.bestStreak}</small></div></div>
      <div class="sl" style="max-width:520px"><span>Record by faction</span><b>${fr}</b><span>Enemy units destroyed</span><b>${(t.kills || 0).toLocaleString('en-US')}</b><span>Buildings razed</span><b>${(t.bld || 0).toLocaleString('en-US')}</b><span>Supply crates opened</span><b>${t.crates || 0}</b><span>Heroic units raised</span><b>${t.heroic || 0}</b><span>Best score</span><b>${(c.best.score || 0).toLocaleString('en-US')}</b></div>
      <div class="medals">${Object.entries(MEDALS).map(([id, M]) => `<div class="md${c.medals[id] ? '' : ' no'}"><i>${M.ic}</i><div><b>${M.name}${c.medals[id] ? `<em>×${c.medals[id]}</em>` : ''}</b><small>${M.desc}</small></div></div>`).join('')}</div>`;
  }
  $('#career').onclick = () => { sfx('click'); renderRecord(); show('rec'); }; $('#brback').onclick = () => show('menu');
  /* a match left early (quit or restart) counts as a loss */
  function closeCareer() { if (trk && !trk.done && G && !G.over && !spectate) { trk.finish(false, true); } trk = null; renderCareer(); }

  /* ---------- skirmish setup ---------- */
  const S = { map: 'starfall', slots: [], credits: 5000, fog: 1, drops: 1, vp: 1 }, prevCache = {}, net = app.net; let online = false;
  function defaultSlots() {
    const d = mapById(S.map), ps = online ? [...net.peers] : [];
    S.slots = Array.from({ length: d.players }, (_, i) => { const p = i && ps[i - 1]; return { type: !i ? 'you' : p ? 'net:' + p[0] : 'medium', f: p ? p[1].f : 'random', gen: p ? p[1].gen : 'random', team: d.teams ? d.teams[i] : 0, color: i }; });
  }
  const peerOf = sl => sl.type.startsWith('net:') ? net.peers.get(+sl.type.slice(4)) : null;
  function drawPreview() {
    const d = mapById(S.map), c = $('#mcan'), g = c.getContext('2d');
    let pv = prevCache[d.id]; if (!pv) { const M = buildMap(d), im = new ImageData(M.miniColors(), M.N, M.N), t = document.createElement('canvas'); t.width = t.height = M.N; t.getContext('2d').putImageData(im, 0, 0); pv = prevCache[d.id] = { t, M }; }
    g.imageSmoothingQuality = 'high'; g.drawImage(pv.t, 0, 0, c.width, c.height);
    const k = c.width / (pv.M.HALF * 2), P = (x, z) => [(x + pv.M.HALF) * k, (z + pv.M.HALF) * k];
    for (const p of pv.M.piles) { const [x, y] = P(p.x, p.z); g.fillStyle = '#ffd040'; g.fillRect(x - 2, y - 2, 4, 4); }
    for (const p of pv.M.derricks) { const [x, y] = P(p.x, p.z); g.fillStyle = '#111'; g.fillRect(x - 3, y - 3, 6, 6); g.fillStyle = '#fff'; g.fillRect(x - 2, y - 2, 4, 4); }
    pv.M.starts.forEach((s, i) => { const [x, y] = P(s.x, s.z), sl = S.slots[i]; g.beginPath(); g.arc(x, y, 11, 0, 7); g.fillStyle = sl && sl.type !== 'closed' ? '#' + COLORS[sl.color].hex.toString(16).padStart(6, '0') : '#444'; g.fill(); g.lineWidth = 2; g.strokeStyle = '#000'; g.stroke(); g.fillStyle = '#fff'; g.font = 'bold 12px system-ui'; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(i + 1, x, y + .5); });
    $('#mdesc').innerHTML = `<b style="color:var(--tx)">${d.name}</b> · ${d.players} players · ${pv.M.bio.name}<br>${d.desc}`;
  }
  function renderSetup() {
    $('#stitle').textContent = online ? 'Multiplayer setup' : 'Skirmish setup';
    const maps = $('#maps'); maps.innerHTML = '';
    for (const d of MAPS.filter(m => !m.desktop && !m.old)) { const c = el('div', 'mc' + (d.id === S.map ? ' on' : ''), `<b>${d.name}</b><small>${d.players} players · ${d.biome}</small>`); c.onclick = () => { S.map = d.id; defaultSlots(); renderSetup(); sfx('click'); }; maps.appendChild(c); }
    const tb = $('#stb'); tb.innerHTML = '';
    const sel = (opts, val, on) => { const s = el('select'); for (const [v, t] of opts) { const o = el('option', '', t); o.value = v; if (String(v) === String(val)) o.selected = true; s.appendChild(o); } s.onchange = () => { on(s.value); renderSetup(); }; return s; };
    S.slots.forEach((sl, i) => {
      const tr = el('tr'), td = n => { const t = el('td'); if (n) t.appendChild(n); tr.appendChild(t); return t; };
      td().innerHTML = `<b>${i + 1}</b>`;
      td(sel([['you', 'You'], ...(online ? [...net.peers].map(([id, p]) => ['net:' + id, p.name]) : []), ...Object.keys(DIFF).map(k => [k, DIFF[k].name + ' AI']), ['closed', 'Closed']], sl.type, v => { if (v === 'you' || v.startsWith('net:')) S.slots.forEach(o => { if (o.type === v) o.type = 'medium'; }); sl.type = v; const p = peerOf(sl); if (p) { sl.f = p.f; sl.gen = p.gen; } }));
      if (sl.type === 'closed') { td(); td(); td(); td(); } else {
        td(sel([['random', 'Random'], ...Object.keys(F).map(k => [k, F[k].name])], sl.f, v => { sl.f = v; sl.gen = 'random'; }));
        td(sel([['random', 'Random'], ...(sl.f === 'random' ? [] : gensOf(sl.f).map(k => [k, GENERALS[k].title]))], sl.gen, v => { sl.gen = v; }));
        td(sel([[0, 'None'], [1, 'Team 1'], [2, 'Team 2'], [3, 'Team 3'], [4, 'Team 4']], sl.team, v => { sl.team = +v; }));
        const sw = el('div', 'sw'); sw.style.background = '#' + COLORS[sl.color].hex.toString(16).padStart(6, '0'); sw.onclick = () => { let c = sl.color; do c = (c + 1) % COLORS.length; while (S.slots.some(o => o !== sl && o.color === c)); sl.color = c; renderSetup(); }; td(sw);
      }
      tb.appendChild(tr);
    });
    const you = S.slots.find(s => s.type === 'you'), gd = $('#gdesc');
    if (!you) gd.innerHTML = '<b>Observer mode.</b> No human player: you will watch the bots fight with the whole map revealed.';
    else if (you.f === 'random') gd.innerHTML = '<b>Random faction.</b> Pick a faction to choose your general.';
    else { const f = F[you.f]; gd.innerHTML = `<b style="color:${f.ui}">${f.name}.</b> ${f.blurb}` + (you.gen !== 'random' ? `<br><b>${GENERALS[you.gen].name}, ${GENERALS[you.gen].title}.</b> <b>Only here: ${GENERALS[you.gen].only.filter(id => U[id]).map(id => U[id].name).join(', ')}.</b> ${GENERALS[you.gen].desc} Powers: ${GENERALS[you.gen].powers.map(p => POW[p].name).join(', ')}.` : '<br>General: random.'); }
    $('#ocash').value = S.credits; $('#ofog').value = S.fog; $('#odrop').value = S.drops; $('#ovp').value = S.vp;
    drawPreview();
    if (online) net.all({ k: 'lobby', map: mapById(S.map).name, rows: S.slots.filter(o => o.type !== 'closed').map(o => { const p = peerOf(o); return [o.type === 'you' ? myName() : p ? p.name : (DIFF[o.type] ? DIFF[o.type].name + ' AI' : 'AI'), o.f === 'random' ? 'Random' : F[o.f].name, o.team ? 'Team ' + o.team : 'No team']; }) });
  }
  function buildCfg() {
    const act = S.slots.map((s, i) => ({ s, i })).filter(o => o.s.type !== 'closed'); if (act.length < 2) return null;
    const players = act.map(({ s, i }) => { const p = online && peerOf(s), f = s.f === 'random' ? Object.keys(F)[Math.floor(Math.random() * 3)] : s.f, gs = gensOf(f); return { f, gen: s.gen === 'random' || !gs.includes(s.gen) ? gs[Math.floor(Math.random() * gs.length)] : s.gen, team: s.team || 100 + i, color: s.color, ai: s.type === 'you' || p ? null : DIFF[s.type] ? s.type : 'medium', net: p ? +s.type.slice(4) : undefined, start: i, name: s.type === 'you' ? (online ? myName() : 'You') : p ? p.name : (DIFF[s.type] || DIFF.medium).name + ' AI ' + (i + 1) }; });
    if (new Set(players.map(p => p.team)).size < 2) return null;
    const local = players.findIndex(p => !p.ai && !p.net);
    return { map: S.map, players, credits: S.credits, fog: !!S.fog, drops: !!S.drops, vp: !!S.vp, seed: Math.floor(Math.random() * 1e6) + 1, local: Math.max(0, local), spectate: local < 0 };
  }
  const show = id => { for (const s of document.querySelectorAll('.scr')) s.style.display = s.id === id ? 'flex' : 'none'; };
  $('#bskirm').onclick = () => { initAudio(); sfx('click'); if (online) { online = false; net.leave(); S.slots = []; } if (!S.slots.length) defaultSlots(); renderSetup(); show('setup'); };
  $('#bquick').onclick = () => { initAudio(); online = false; net.leave(); const two = MAPS.filter(m => m.players <= 4 && !m.desktop && !m.old); S.map = two[Math.floor(Math.random() * two.length)].id; defaultSlots(); launch(); };
  $('#bcred').onclick = () => {
    const l = $('#credl');
    if (!l.firstChild) for (const [t, pg, lic, cr] of window.__CREDITS || []) { const d = document.createElement('div'), a = document.createElement('a'); a.href = pg; a.target = '_blank'; a.rel = 'noopener'; a.textContent = t; d.append(a, ` · ${lic} · ${cr}`); l.append(d); }
    show('cred');
  };
  $('#bcback').onclick = () => show('menu');
  $('#bhelp').onclick = () => show('help'); $('#bhback').onclick = () => show(G ? 'pause' : 'menu'); $('#bback').onclick = () => show('menu');
  $('#ocash').onchange = e => { S.credits = +e.target.value; }; $('#ofog').onchange = e => { S.fog = +e.target.value; }; $('#odrop').onchange = e => { S.drops = +e.target.value; }; $('#ovp').onchange = e => { S.vp = +e.target.value; };
  $('#bstart').onclick = launch;
  function fullscreen(on) {
    const d = document.documentElement, kb = navigator.keyboard;
    if (on && !document.fullscreenElement && d.requestFullscreen) d.requestFullscreen({ navigationUI: 'hide' }).then(() => kb && kb.lock && kb.lock().catch(() => {})).catch(() => {});
    else if (!on && document.fullscreenElement) { if (kb && kb.unlock) kb.unlock(); document.exitFullscreen().catch(() => {}); }
  }
  document.addEventListener('fullscreenchange', () => { $('#bfull').textContent = document.fullscreenElement ? 'Windowed' : 'Fullscreen'; });
  $('#bfull').onclick = () => { const on = !document.fullscreenElement; try { localStorage.fl_full = on ? '1' : '0'; } catch (e) {} fullscreen(on); };
  function launch() {
    let pref = '1'; try { pref = localStorage.fl_full || '1'; } catch (e) {} if (pref === '1') fullscreen(true);
    initAudio(); const cfg = buildCfg(); if (!cfg) { sfx('deny'); $('#gdesc').innerHTML = '<b style="color:#f08070">Need at least two players on different teams.</b>'; return; }
    const live = online && net.peers.size > 0;
    if (live) for (const id of net.peers.keys()) { const pi = cfg.players.findIndex(p => p.net === id); net.send(id, { k: 'start', cfg: { ...cfg, local: Math.max(0, pi), spectate: pi < 0 } }); }
    $('#load').style.display = 'flex'; show(''); setTimeout(() => { app.start(cfg, $('#ogfx').value, live); $('#load').style.display = 'none'; }, 30);
  }

  /* ---------- multiplayer lobby ---------- */
  const clean = (v, n = 16) => String(v == null ? '' : v).replace(/[^\w .\-]/g, '').slice(0, n) || 'Player';
  const myName = () => clean($('#mpname').value);
  const mpStat = t => { $('#mpstat').textContent = t; };
  function mpList() { $('#mplist').textContent = net.peers.size ? 'Connected: ' + [...net.peers.values()].map(p => p.name).join(', ') : 'No guests connected yet.'; $('#mpsetup').disabled = !net.peers.size; }
  function mpGens() { const f = $('#mpf').value, g = $('#mpg'); g.innerHTML = '<option value="random">Random</option>'; if (f !== 'random') for (const k of gensOf(f)) { const o = el('option', '', GENERALS[k].title); o.value = k; g.appendChild(o); } }
  const hello = () => net.send(0, { k: 'hello', name: myName(), f: $('#mpf').value, gen: $('#mpg').value });
  { const f = $('#mpf'); f.innerHTML = '<option value="random">Random</option>'; for (const k in F) { const o = el('option', '', F[k].name); o.value = k; f.appendChild(o); } mpGens(); }
  $('#mpf').onchange = () => { mpGens(); hello(); }; $('#mpg').onchange = hello; $('#mpname').onchange = () => { hello(); if (online) renderSetup(); };
  $('#bmulti').onclick = () => { initAudio(); sfx('click'); mpList(); show('mp'); };
  $('#mpback').onclick = () => show('menu');
  $('#mpinv').onclick = () => { $('#mpoffer').value = 'Working…'; net.invite().then(c => { $('#mpoffer').value = c; }, () => { $('#mpoffer').value = 'This browser could not create an invite.'; }); };
  $('#mpacc').onclick = () => net.accept($('#mpans').value).then(() => { $('#mplist').textContent = 'Connecting…'; }, () => { $('#mplist').textContent = 'That reply code did not work. Create a new invite and try again.'; });
  $('#mpjoin').onclick = () => { $('#mpreply').value = 'Working…'; net.join($('#mpin').value).then(c => { $('#mpreply').value = c; mpStat('Send the reply code to the host.'); }, () => { $('#mpreply').value = ''; mpStat('That invite code did not work.'); }); };
  const copy = id => () => { const t = $(id); t.select(); try { navigator.clipboard.writeText(t.value).catch(() => document.execCommand('copy')); } catch (e) { try { document.execCommand('copy'); } catch (x) { } } };
  $('#mpcopy1').onclick = copy('#mpoffer'); $('#mpcopy2').onclick = copy('#mpreply');
  $('#mpsetup').onclick = () => { online = true; defaultSlots(); renderSetup(); show('setup'); };
  function netEvent(k, id) {
    if (k === 'open') { if (id === 0) { mpStat('Connected. Waiting for the host to start the match.'); hello(); } else { $('#mpoffer').value = ''; $('#mpans').value = ''; mpList(); } return; }
    if (id === 0) { if (!G) mpStat('Disconnected from the host.'); return; }
    for (const sl of S.slots) if (sl.type === 'net:' + id) sl.type = 'medium';
    mpList(); if (online && !G && $('#setup').style.display === 'flex') renderSetup();
  }
  function netMsg(id, m) {
    if (m.k === 'hello' && id) {
      const p = net.peers.get(id); if (!p) return;
      p.name = clean(m.name); p.f = F[m.f] ? m.f : 'random'; p.gen = p.f !== 'random' && gensOf(p.f).includes(m.gen) ? m.gen : 'random';
      for (const sl of S.slots) if (sl.type === 'net:' + id) { sl.f = p.f; sl.gen = p.gen; }
      mpList(); if (online && !G && $('#setup').style.display === 'flex') renderSetup();
    } else if (m.k === 'lobby' && id === 0 && !G && Array.isArray(m.rows)) mpStat('Connected. Waiting for the host to start the match.\n\nMap: ' + clean(m.map, 40) + '\n' + m.rows.slice(0, 8).map(r => Array.isArray(r) ? r.slice(0, 3).map(v => clean(v, 24)).join(' · ') : '').join('\n'));
  }
  function netStart(c) {
    if (!c || !mapById(c.map) || !Array.isArray(c.players) || c.players.length < 2 || c.players.length > 8) return;
    const players = c.players.map((p, i) => { const f = F[p.f] ? p.f : 'coalition', gs = gensOf(f); return { f, gen: gs.includes(p.gen) ? p.gen : gs[0], team: +p.team || 100 + i, color: (+p.color || 0) % COLORS.length, ai: p.ai == null ? null : DIFF[p.ai] ? p.ai : 'medium', start: +p.start || 0, name: clean(p.name, 24) }; });
    const cfg = { map: c.map, players, credits: clamp(+c.credits || 5000, 1000, 50000), fog: !!c.fog, drops: !!c.drops, vp: !!c.vp, seed: +c.seed | 0 || 1, local: clamp(+c.local | 0, 0, players.length - 1), spectate: !!c.spectate };
    initAudio(); $('#load').style.display = 'flex'; show(''); setTimeout(() => { app.start(cfg, null, true); $('#load').style.display = 'none'; }, 30);
  }
  function netWait(names) { const e = $('#netw'); e.style.display = names ? 'block' : 'none'; if (names) e.textContent = 'Waiting for ' + (names.join(', ') || 'players') + '…'; }
  $('#bmenu').onclick = () => togglePause(true); $('#bresume').onclick = () => togglePause(false);
  $('#brestart').onclick = () => { closeCareer(); show(''); app.restart(); }; $('#bquit').onclick = $('#equit').onclick = () => { closeCareer(); app.stop(); };
  $('#eagain').onclick = () => { show(''); app.restart(); }; $('#ewatch').onclick = () => { show(''); R.spectate = spectate = true; app.setPaused(false); };
  $('#ovol').oninput = e => setVolume(e.target.value / 100); $('#ospd').onchange = e => app.setSpeed(+e.target.value);
  function togglePause(p) { if (!G || ended) return; app.setPaused(p); show(p ? 'pause' : ''); }

  /* ---------- game binding ---------- */
  function bind(g, local, spec) {
    G = g; me = local; pl = G.players[me]; spectate = spec; mode = null; drag = null; panelSig = ''; rankShown = -1; ended = false; alertAt = null; pings = []; shown = pl.credits;
    for (const k in groups) delete groups[k]; for (const k in pics) delete pics[k];
    document.documentElement.style.setProperty('--acc', F[pl.f].ui);
    $('#hud').style.display = 'block'; show(''); $('#msgs').innerHTML = ''; netWait(null);
    { const on = app.mp(); $('#brestart').style.display = $('#eagain').style.display = on ? 'none' : ''; $('#ospd').parentNode.style.display = on ? 'none' : ''; }
    $('#who').innerHTML = spectate ? 'Observer' : `${F[pl.f].name}<small>${GENERALS[pl.gen].name} · ${GENERALS[pl.gen].title}</small>`;
    const N = G.N, im = new ImageData(G.M.miniColors(), N, N); miniBase = document.createElement('canvas'); miniBase.width = miniBase.height = N; miniBase.getContext('2d').putImageData(im, 0, 0);
    fogCv = document.createElement('canvas'); fogCv.width = fogCv.height = G.FN;
    const pw = $('#pows'); pw.innerHTML = ''; pw.style.setProperty('--pcols', Math.max(2, Math.ceil(pl.pw.length / 2)));
    pl.pw.forEach((s, i) => { const P = POW[s.id], b = el('div', 'pw', `<i class="im"></i><span class="key">F${i + 1}</span><div class="pn">${P.name}</div><div class="pc"></div>`); bg(b.firstChild, { kind: 'pow', id: s.id }); b.onclick = () => armPower(s.id); b.onmouseenter = () => tip(b, { title: P.name, cls: (P.sw ? 'Superweapon' : P.gate ? 'Subversion' : i < 3 ? 'General\'s power' : 'Faction power') + ' · F' + (i + 1), desc: P.desc + ` Recharge ${Math.round(s.max * Math.pow(.85, (s.mk || 1) - 1))}s.` + ((s.mk || 1) > 1 ? ` Mark ${s.mk === 2 ? 'II' : 'III'}.` : ''), req: pl.locked(s) ? lockText(s) : '' }); b.onmouseleave = () => tip(null); pw.appendChild(b); s.el = b; s.wasRdy = null; });
    if (!spectate) msg(`${GENERALS[pl.gen].name} reporting. Build a base and destroy the enemy.`, 'good');
    career = loadCareer(); trk = spectate ? null : tracker(G, me, career); histT = 0; scoreShown = 0; $('#ann').innerHTML = ''; $('#score').style.display = trk ? '' : 'none';
  }
  function unbind() { if (trk && !trk.done) closeCareer(); trk = null; renderCareer(); G = null; $('#hud').style.display = 'none'; octx.clearRect(0, 0, ov.width, ov.height); show('menu'); }

  const selEnts = () => { const out = []; for (const id of R.sel) { const e = G.byId.get(id); if (e) out.push(e); else R.sel.delete(id); } return out; };
  const mine = e => (e.p === me || (e.def.civ && e.occ === me)) && !spectate;
  function select(list, add) { if (!add) R.sel.clear(); for (const e of list) R.sel.add(e.id); panelSig = ''; }
  function setMode(m) { mode = m; R.setGhost(m && m.t === 'place' ? m.def : null); if (!m || (m.t !== 'power' && m.t !== 'mission' && m.t !== 'guard' && m.t !== 'sweep')) R.setReticle(0); const md = $('#mode'); md.style.display = m ? 'block' : 'none'; if (m) md.textContent = m.t === 'place' ? 'Place ' + m.def.name + ' · right click to cancel' : m.t === 'power' ? POW[m.id].name + ' · choose a target' : m.t === 'mission' ? DOCS[m.doc].name + ' zone · choose where' : m.t === 'guard' ? 'Guard area · choose where' : m.t === 'sweep' ? 'Sweep for mines · choose an area' : 'Attack move · choose a destination'; panelSig = ''; }
  const lockText = s => { const P = POW[s.id], bn = F[pl.f].names[P.bld], rs = pl.researching(s.id); return P.gate ? `Build a ${bn} ($${costOf(pl, B[pl.f + '_' + P.gate]).toLocaleString('en-US')}). It charges for ${Math.round(s.max / 6) / 10} minutes once built.` : s.tier > pl.rank ? `Needs command rank ${s.tier}, then research at the ${bn} ($${P.res.toLocaleString('en-US')}). Earn rank by destroying enemy units and buildings and capturing derricks.` : s.tier >= 2 && !pl.has.tech ? `Needs a ${F[pl.f].names.tech}.` : rs ? `Researching at the ${bn}: ${Math.ceil(rs.rs.t)}s left.` : `Research it at the ${bn} for $${P.res.toLocaleString('en-US')} (${P.rt}s).`; };
  function armPower(id) { if (spectate) return; const s = pl.pw.find(q => q.id === id); if (!s) return; if (pl.locked(s)) { sfx('deny'); msg(lockText(s), 'warn', 'pw'); return; } if (s.cd > 0) { sfx('deny'); msg(`${POW[id].name} is not ready.`, 'warn', 'pw'); return; } sfx('click'); setMode({ t: 'power', id }); }
  const cmd = c => {
    if (!app.mp()) return G.cmd(me, c);
    if (!pl.alive || G.over) return false;
    if (c.k === 'build' || c.k === 'place') { const d = B[c.bid], [x, z] = G.snapB(d, c.x, c.z); if (pl.credits < costOf(pl, d) || !G.canPlace(d, x, z, G.cfg.fog === false ? null : pl.team)) return false; }
    else if (c.k === 'train') { if (pl.credits < costOf(pl, U[c.u])) return false; }
    else if (c.k === 'power') { const s = pl.pw.find(q => q.id === c.id); if (!s || s.cd > 0 || pl.locked(s)) return false; }
    return app.queue(c);
  };

  /* ---------- command panel ---------- */
  /* tooltip floats above whatever it describes, clamped to the screen */
  function tip(anchor, t) {
    const e = $('#tip'); if (!t) { e.style.display = 'none'; return; }
    e.innerHTML = `${t.cost != null ? `<span class="c">$${t.cost.toLocaleString('en-US')}</span>` : ''}<h4>${t.title}</h4><div class="k">${t.cls || ''}</div><p>${t.desc || ''}</p>${t.stats ? `<p class="st">${t.stats}</p>` : ''}${t.req ? `<div class="r">${t.req}</div>` : ''}`;
    e.style.display = 'block';
    const r = anchor.getBoundingClientRect(), w = e.offsetWidth; e.style.left = clamp(r.left + r.width / 2 - w / 2, 8, innerWidth - w - 8) + 'px';
  }
  const statLine = d => { const p = [`HP ${d.hp}`]; if (d.w) p.push(`${WT[d.w.type]} ${d.w.dmg}${d.w.burst ? '×' + d.w.burst : ''}`, `Range ${d.w.range}`); if (d.speed) p.push(`Speed ${d.speed}`); if (d.cap) p.push(`Carries $${d.cap}`); if (d.power > 0) p.push(`Power +${d.power}`); if (d.power < 0) p.push(`Power ${d.power}`); return p.join(' · '); };
  /* one command button: a picture tile (units, buildings, upgrades) or an icon tile (orders, research, toggles) */
  function addBtn(c, o) {
    const key = o.hot || o.key || '';
    const b = el('button', 'cb' + (o.txt ? ' txt' : ''), (key ? `<span class="key">${key}</span>` : '') + (o.txt
      ? `${svg(ICON[o.icon] || ICON.stop, 'ic')}<span class="tl">${o.label}</span>${o.sub ? `<span class="ts">${o.sub}</span>` : ''}`
      : `<i class="im"></i><i class="sw"></i><span class="cc">${o.cost != null ? money(o.cost) : ''}</span><span class="cq"></span><div class="cn">${o.label}</div><i class="cp"></i>`) + LOCK);
    if (o.def) bg(b.querySelector('.im'), o.def);
    o.q = b.querySelector('.cq'); o.p = b.querySelector('.cp');
    b.onclick = ev => { ev.stopPropagation(); if (b.classList.contains('off')) { sfx('deny'); return; } b.classList.remove('fl'); void b.offsetWidth; b.classList.add('fl'); o.act(ev); };
    b.onanimationend = () => b.classList.remove('fl');
    b.oncontextmenu = ev => { ev.preventDefault(); if (o.alt) o.alt(); };
    b.onmouseenter = () => { const t = o.tip(); if (key && t && !/Hotkey/.test(t.cls || '')) t.cls = (t.cls ? t.cls + ' · ' : '') + 'Hotkey ' + key; tip(b, t); }; b.onmouseleave = () => tip(null);
    c.appendChild(b); btns.push({ b, o }); return b;
  }
  let multiTiles = [];
  function rebuildPanel() {
    const c = $('#cmd'); c.innerHTML = ''; btns = []; tip(null); multiTiles = [];
    fillPanel(c);
    const cols = Math.max(6, Math.ceil(btns.length / 2)); c.style.setProperty('--cols', cols);
    for (let i = btns.length; i < cols * 2; i++) c.appendChild(el('div', 'slot'));
    /* a new selection slides in; a mode change or a finished building just redraws */
    const sig = [...R.sel].join();
    if (sig !== selSig) { selSig = sig; for (const e of [$('#info'), c]) { e.classList.remove('in'); void e.offsetWidth; e.classList.add('in'); } }
  }
  const hints = l => l.map(([k, t]) => `<span><kbd>${k}</kbd>${t}</span>`).join(''), HINT = hints([['Click', 'select'], ['Drag', 'box select'], ['Ctrl A', 'whole army'], ['.', 'idle builder'], ['H', 'headquarters'], ['Space', 'last alert']]);
  function fillPanel(c) {
    const es = selEnts(), own = es.filter(mine), one = es.length === 1 ? es[0] : null, f = F[pl.f];
    const port = $('#port'), q = $('#queue'), mu = $('#multi'); q.innerHTML = ''; mu.innerHTML = ''; $('#cargo').innerHTML = ''; cargoSig = '';
    const desc = $('#idesc'); port.classList.toggle('none', !es.length); desc.classList.toggle('hint', !es.length);
    if (!es.length) { port.style.backgroundImage = ''; port.firstChild.textContent = ''; $('#iname').textContent = spectate ? 'Observer' : 'No selection'; $('#icls').textContent = ''; desc.innerHTML = spectate ? hints([['Arrows', 'scroll'], ['Wheel', 'zoom'], ['[ ]', 'rotate'], ['Click', 'inspect a unit']]) : HINT; $('#istat').innerHTML = ''; $('#ihp').style.display = 'none'; return; }
    $('#ihp').style.display = '';
    if (one) { const d = one.def; bg(port, d); port.firstChild.textContent = one.def.civ && one.occ >= 0 ? G.players[one.occ].name : one.p < 0 ? 'Neutral' : one.p === me ? '' : G.players[one.p].name; $('#iname').textContent = d.name + (one.vet && one.kind === 'unit' ? ` “${callsign(one.id)}” · ` + RANKS[one.vet].name + (one.kills ? ` · ${one.kills} kills` : '') : ''); $('#icls').textContent = d.cls; $('#idesc').textContent = d.desc; }
    else {
      const by = {}; for (const e of es) (by[e.def.id] = by[e.def.id] || []).push(e); const top = es[0].def; bg(port, top); port.firstChild.textContent = '';
      const nt = Object.keys(by).length; $('#iname').textContent = es.length + ' selected'; $('#icls').textContent = nt + (nt === 1 ? ' type' : ' types'); $('#idesc').textContent = ''; $('#istat').innerHTML = '';
      for (const id in by) { const d = by[id][0].def, i = el('div', 'qi', `<s></s><b>${by[id].length}</b>`); bg(i, d); i.title = `${d.name} × ${by[id].length}\nClick to select only these.`; i.onclick = () => { select(by[id]); sfx('click'); }; mu.appendChild(i); multiTiles.push({ s: i.firstChild, list: by[id] }); }
    }
    if (spectate || !own.length) return;
    const k = n => HOT[n] || '';
    if (one && one.kind === 'bld') {
      if (one.done) (f.trains[one.def.role] || []).filter(id => !U[id].gen || U[id].gen === pl.gen).forEach((id, i) => {
        const d = U[id];
        addBtn(c, { def: d, label: d.name, cost: costOf(pl, d), hot: k(i), unit: d, bld: one, act: ev => { const n = ev && ev.shiftKey ? 5 : 1; let ok = false; for (let j = 0; j < n; j++) ok = cmd({ k: 'train', b: one.id, u: id }) || ok; sfx(ok ? 'click' : 'deny'); }, alt: () => { for (let j = one.q.length - 1; j >= 0; j--) if (one.q[j].id === id) { cmd({ k: 'cancel', b: one.id, i: j }); sfx('click'); break; } },
          tip: () => ({ title: d.name, cls: d.cls, desc: d.desc, cost: costOf(pl, d), stats: statLine(d), req: !hasReq(pl, d.req) ? reqText(pl.f, d.req) : '' }), off: () => !mayField(pl, d) || !hasReq(pl, d.req) });
      });
      if (one.done) for (const to of one.def.ups || []) { const d = B[pl.f + '_' + to]; addBtn(c, { def: d, label: d.name, cost: costOf(pl, d), act: () => { const ok = cmd({ k: 'up', b: one.id, to }); sfx(ok ? 'click' : 'deny'); if (ok) { R.sel.clear(); panelSig = ''; } }, tip: () => ({ title: d.name, cls: 'Upgrade · ' + d.cls, desc: d.desc, cost: costOf(pl, d), stats: statLine(d) }) }); }
      const C = CHOICE[pl.f]; if (one.done && C && one.def.role === C.req) for (const o of C.opts) addBtn(c, { txt: 1, icon: 'doctrine', label: o.name, on: () => (pl.ch || (pl.f === 'meridian' ? 'safe' : null)) === o.id, off: () => pl.ch !== o.id && (pl.chT > G.t || (!C.swap && !!pl.ch)), act: () => sfx(cmd({ k: 'choose', id: o.id }) ? 'click' : 'deny'), tip: () => ({ title: o.name, cls: C.title + (C.swap ? ` · switch every ${C.swap}s` : ' · permanent, pick one'), desc: o.desc }) });
      if (one.done && pl.f === 'meridian' && (one.def.role === 'factory' || one.def.role === 'airfield' || one.def.role === 'barracks')) addBtn(c, { txt: 1, icon: 'auto', label: 'Dark Factory', on: () => !!one.dark, off: () => !pl.has.tech, act: () => sfx(cmd({ k: 'dark', b: one.id }) ? 'click' : 'deny'), tip: () => ({ title: 'Dark Factory', cls: 'Autonomous production · ' + (pl.has.tech ? (one.dark ? 'on' : 'off') : reqText(pl.f, 'tech')), desc: 'This building queues its own units while you can afford them, favours anti-air when enemy aircraft are seen, and sends everything to the rally point on attack-move. It keeps a $400 float and never builds robots.' }) });
      if (one.done && pl.f === 'coalition' && one.def.role === 'tech') addBtn(c, { txt: 1, icon: 'logi', label: 'Logistics AI', ...(pl.logi ? {} : { sub: money(800), cost: 800 }), on: () => !!pl.logi, off: () => !pl.logi && pl.credits < 800, act: () => sfx(cmd({ k: 'buy', id: 'logi' }) ? 'click' : 'deny'), tip: () => ({ title: 'Logistics AI', cls: pl.logi ? 'Installed' : 'Base upgrade · $800', desc: 'Chinooks pull back to the nearest hub when shot at and return on their own, haulers and dozers patch themselves up out of combat, and idle dozers repair damaged buildings nearby.' }) });
      if (one.done) for (const s of pl.pw) { const P = POW[s.id]; if (P.gate || P.bld !== one.def.role || pl.res[s.id]) continue; addBtn(c, { txt: 1, icon: 'research', label: P.name, sub: money(P.res), cost: P.res, on: () => !!(one.rs && one.rs.id === s.id), off: () => !(one.rs && one.rs.id === s.id) && (s.tier > pl.rank || (s.tier >= 2 && !pl.has.tech) || !!one.rs || !!pl.researching(s.id) || pl.credits < P.res), act: () => { const ok = cmd({ k: 'research', id: s.id, b: one.id }); sfx(ok ? 'click' : 'deny'); if (ok) panelSig = ''; }, tip: () => ({ title: 'Research ' + P.name, cls: `Power · $${P.res.toLocaleString('en-US')} · ${P.rt}s`, desc: P.desc, req: s.tier > pl.rank ? `Needs command rank ${s.tier}` : s.tier >= 2 && !pl.has.tech ? `Needs a ${F[pl.f].names.tech}` : one.rs ? 'This building is already researching' : '' }) }); }
      if (one.done) for (const s of pl.pw) { const P = POW[s.id]; if (!P.mark || P.bld !== one.def.role || !pl.res[s.id] || (s.mk || 1) >= 3) continue; const mk = s.mk || 1, cost = MARK_COST[mk], nm = P.name + ' Mark ' + (mk === 1 ? 'II' : 'III');
        addBtn(c, { txt: 1, icon: 'upgrade', label: nm, sub: money(cost), cost, off: () => G.t < MARK_COST.after || pl.rank < mk || pl.credits < cost, act: () => { const ok = cmd({ k: 'pmark', id: s.id }); sfx(ok ? 'rank' : 'deny'); if (ok) panelSig = ''; }, tip: () => ({ title: nm, cls: `Power mark · $${cost.toLocaleString('en-US')}`, desc: 'Recharges 15% faster. Jamming, blackouts and heists reach 20% wider. Each hit also takes 5% of the maximum health of base defenses and power plants' + (mk === 2 ? ' (10% at Mark III).' : '.'), req: G.t < MARK_COST.after ? 'Available from minute 15' : pl.rank < mk ? `Needs command rank ${mk}` : '' }) }); }
      if (one.done) for (const u of UPG[pl.f]) { if (u.bld !== one.def.role || pl.up[u.id]) continue; addBtn(c, { txt: 1, icon: 'upgrade', label: u.name, sub: money(u.cost), cost: u.cost, on: () => !!(one.rs && one.rs.id === u.id), off: () => !(one.rs && one.rs.id === u.id) && (!!one.rs || !!pl.researching(u.id) || pl.credits < u.cost), act: () => { const ok = cmd({ k: 'upgrade', id: u.id, b: one.id }); sfx(ok ? 'click' : 'deny'); if (ok) panelSig = ''; }, tip: () => ({ title: u.name, cls: `Unit upgrade · $${u.cost.toLocaleString('en-US')} · ${u.time}s`, desc: u.desc + ' Applies to units already in the field and everything built afterwards.', req: one.rs && one.rs.id !== u.id ? 'This building is already researching' : '' }) }); }
      if (one.done && (one.def.gar || one.def.net)) addBtn(c, { txt: 1, icon: 'unload', label: 'Unload', act: () => sfx(cmd({ k: 'unload', b: one.id }) ? 'click' : 'deny'), tip: () => ({ title: 'Unload', cls: one.def.net ? 'Tunnel network' : 'Garrison', desc: one.def.civ ? 'Send the garrison out. Right-click a building with infantry selected to move in.' : one.def.net ? 'Everything in the tunnel network comes out here. Right-click a tunnel with units selected to send them in.' : 'Send the garrison out. Right-click the pillbox with infantry selected to garrison it.' }) });
      if (one.def.role !== 'derrick' && !one.def.civ) addBtn(c, { txt: 1, icon: 'sell', label: 'Sell', act: () => { cmd({ k: 'sell', b: one.id }); R.sel.clear(); panelSig = ''; }, tip: () => ({ title: 'Sell', cls: 'Structure', desc: 'Demolish this building and recover half its value.' }) });
    } else if (own.some(e => e.def.role === 'builder')) {
      const ids = own.filter(e => e.def.role === 'builder').map(e => e.id);
      (pl.blds.some(b => b.def.role === 'hq') ? f.builds : ['hq', ...f.builds]).forEach((r, i) => { const d = bldFor(pl, r); addBtn(c, { def: d, label: d.name, cost: costOf(pl, d), hot: k(i), bdef: d, act: () => { sfx('click'); setMode({ t: 'place', def: d, ids }); }, tip: () => ({ title: d.name, cls: d.cls, desc: d.desc, cost: costOf(pl, d), stats: statLine(d), req: !hasReq(pl, d.req) ? reqText(pl.f, d.req) : d.excl && pl.blds.some(b => b.def.role === d.excl) ? 'Not available with a ' + f.names[d.excl] : d.uniq && pl.blds.some(b => b.def.role === r) ? 'Only one can be built' : '' }), off: () => !mayField(pl, d) || !hasReq(pl, d.req) || (d.excl && pl.blds.some(b => b.def.role === d.excl)) || (d.uniq && pl.blds.some(b => b.def.role === r)) }); });
    } else {
      const ids = own.filter(e => e.kind === 'unit').map(e => e.id); if (!ids.length) return;
      { const docs = []; for (const e of own) for (const dc of e.def.auton || []) if (!docs.includes(dc)) docs.push(dc); for (const dc of docs) addBtn(c, { txt: 1, icon: 'zone', label: DOCS[dc].name + (DOCS[dc].all ? '' : ' zone'), on: () => (mode && mode.t === 'mission' && mode.doc === dc) || (!mode && own.some(e => e.alive && e.ms && e.ms.doc === dc)), act: () => { if (DOCS[dc].all) { sfx(cmd({ k: 'mission', ids: own.filter(e => e.alive && e.def.auton && e.def.auton.includes(dc)).map(e => e.id), doc: dc, x: 0, z: 0 }) ? 'click' : 'deny'); setMode(null); } else { sfx('click'); setMode({ t: 'mission', doc: dc }); } }, tip: () => ({ title: DOCS[dc].name, cls: 'Standing order · autonomous', desc: DOCS[dc].desc + (DOCS[dc].all ? ' Right click the map to hold it to a zone instead.' : ' Click the map to set the zone. Right click moves the zone.') }) }); }
      if (own.some(e => e.def.w && !e.def.auton)) addBtn(c, { txt: 1, icon: 'amove', label: 'Attack move', key: 'A', on: () => mode && mode.t === 'amove', act: () => setMode({ t: 'amove' }), tip: () => ({ title: 'Attack move', cls: 'Hotkey A', desc: 'Advance to a point and engage anything on the way.' }) });
      if (own.some(e => e.def.w && !e.def.auton)) addBtn(c, { txt: 1, icon: 'guard', label: 'Guard area', key: 'G', on: () => (mode && mode.t === 'guard') || (!mode && own.some(e => e.alive && e.o.t === 'guard')), act: () => setMode({ t: 'guard' }), tip: () => ({ title: 'Guard area', cls: 'Hotkey G', desc: 'Hold a wide area. The group attacks anything your side can see inside the circle, chases it to the edge and returns to its posts.' }) });
      addBtn(c, { txt: 1, icon: 'stop', label: 'Stop', key: 'S', act: () => cmd({ k: 'stop', ids }), tip: () => ({ title: 'Stop', cls: 'Hotkey S', desc: 'Halt and hold position. Jets return to base.' }) });
      if (own.some(e => e.def.eng)) {
        const eids = own.filter(e => e.def.eng).map(e => e.id), cnt = d => pl.blds.filter(b => b.def.id === d.id).length;
        for (const r of f.eng || []) { const d = B[pl.f + '_' + r]; addBtn(c, { def: d, label: d.name, cost: costOf(pl, d), off: () => !!d.max && cnt(d) >= d.max, act: () => { sfx('click'); setMode({ t: 'place', def: d, ids: eids, eng: 1 }); }, tip: () => ({ title: d.name, cls: 'Engineer · ' + d.cls + (d.max ? ` · ${cnt(d)} / ${d.max} placed` : ''), desc: d.desc, cost: costOf(pl, d), stats: statLine(d) }) }); }
        addBtn(c, { txt: 1, icon: 'sweep', label: 'Sweep', on: () => (mode && mode.t === 'sweep') || (!mode && own.some(e => e.alive && e.o.t === 'sweep')), act: () => { sfx('click'); setMode({ t: 'sweep' }); }, tip: () => ({ title: 'Sweep for mines', cls: 'Engineer', desc: 'Search an area: the engineers find enemy mines and roadside charges and disarm them, cut enemy wire and take apart tank traps and sandbag lines. They do not stop to fight while sweeping.' }) });
      }
      if (own.some(e => e.def.role === 'hauler')) addBtn(c, { txt: 1, icon: 'gather', label: 'Gather', act: () => cmd({ k: 'haul', ids }), tip: () => ({ title: 'Gather supplies', cls: 'Hauler', desc: 'Collect from the nearest supply pile.' }) });
      if (own.some(e => e.def.carry || e.def.ride)) addBtn(c, { txt: 1, icon: 'unload', label: 'Unload', act: () => { let ok = false; for (const e of own) if (e.def.carry || e.def.ride) ok = cmd({ k: 'unload', b: e.id }) || ok; sfx(ok ? 'click' : 'deny'); }, tip: () => ({ title: 'Unload', cls: 'Transport', desc: own.some(e => e.def.carry) ? 'Drop everyone on board here. Right-click the transport with infantry or a Humvee selected to load.' : 'Riders hop out here. Right-click the vehicle with infantry selected to load them; they fire out while on board. Click a rider in the panel to let just them out.' }) });
      if (pl.f === 'coalition' && own.some(e => e.def.tags.includes('veh') && !e.def.fly && !e.def.role)) for (const id in KIT) { const K = KIT[id]; addBtn(c, { txt: 1, icon: 'kit', label: K.name, sub: money(K.cost), cost: K.cost, off: () => !own.some(e => e.alive && !e.kit && e.def.tags.includes('veh') && !e.def.fly && !e.def.role), act: () => sfx(cmd({ k: 'kit', ids, id }) ? 'click' : 'deny'), tip: () => ({ title: K.name, cls: 'Field kit · one per vehicle', desc: K.desc, cost: K.cost }) }); }
      if (own.some(e => e.def.jet)) addBtn(c, { txt: 1, icon: 'rtb', label: 'Return to base', act: () => cmd({ k: 'rtb', ids }), tip: () => ({ title: 'Return to base', cls: 'Aircraft', desc: 'Land and rearm at the airfield.' }) });
    }
  }
  function panelTick() {
    const es = selEnts(), one = es.length === 1 ? es[0] : null;
    const sig = es.slice(0, 40).map(e => e.id + (e.kind === 'bld' ? (e.done ? 'd' : 'u') : '')).join(',') + '|' + es.length + '|' + Object.keys(pl.has).join() + (pl.ch || '') + '|' + (mode ? mode.t : '') + (spectate ? 's' : '');
    if (sig !== panelSig) { panelSig = sig; rebuildPanel(); }
    for (const { b, o } of btns) {
      if (o.off) b.classList.toggle('off', !!o.off()); if (o.cost != null) b.classList.toggle('poor', pl.credits < o.cost); if (o.on) b.classList.toggle('on', !!o.on());
      if (o.unit) { let n = 0, pr = 0; o.bld.q.forEach((it, i) => { if (it.id === o.unit.id) { n++; if (i === 0) pr = 1 - it.t / it.total; } }); o.q.textContent = n || ''; o.p.style.width = pr * 100 + '%'; b.style.setProperty('--pr', pr.toFixed(3)); b.classList.toggle('busy', n > 0); }
    }
    if (es.length) {
      let hp = 0, mx = 0; for (const e of es) { hp += Math.max(0, e.hp); mx += e.maxHp; }
      const k = mx ? hp / mx : 0, bar = $('#ihp'); bar.firstChild.style.width = k * 100 + '%'; bar.firstChild.style.backgroundColor = hpCol(k); bar.lastChild.textContent = `${Math.ceil(hp).toLocaleString('en-US')} / ${mx.toLocaleString('en-US')}`;
      for (const t of multiTiles) { let a = 0, b = 0; for (const e of t.list) if (e.alive) { a += e.hp; b += e.maxHp; } const r = b ? a / b : 0; t.s.style.width = r * 100 + '%'; t.s.style.background = hpCol(r); }
    }
    if (one) {
      const st = [], d = one.def;
      if (d.w) st.push(`<span><b>${WT[d.w.type]}</b>${d.w.dmg}${d.w.burst ? ' ×' + d.w.burst : ''}</span><span><b>Range</b>${d.w.range}</span>`);
      if (one.maxAmmo) st.push(`<span><b>Missiles</b>${one.ammo} / ${one.maxAmmo}</span>`); if (one.kills) st.push(`<span><b>Kills</b>${one.kills}</span>`);
      if (d.sat && one.p === me && one.done) st.push(`<span><b>${one.orbit ? 'Next pass' : 'Launch in'}</b>${fmtTime(Math.max(0, one.satT))}</span>`);
      if (d.cap) st.push(`<span><b>Cargo</b>$${one.carry} / ${d.cap}</span>`); if ((d.carry || d.gar || d.net || d.ride) && mine(one)) st.push(`<span><b>${d.net ? 'In tunnels' : 'On board'}</b>${G.usedIn(one)} / ${G.capOf(one)}</span>`); if (one.rs && one.p === me) st.push(`<span><b>Researching</b>${(one.rs.up ? UPGS : POW)[one.rs.id].name} ${Math.floor((1 - one.rs.t / one.rs.total) * 100)}%</span>`); if (d.bw) st.push(`<span><b>Bandwidth</b>${one.kind === 'bld' ? '+' + d.bw : d.bw}</span>`); if (d.auton && one.p === me) st.push(`<span><b>Order</b>${one.spT > G.t ? 'Spoofed' : one.stall ? 'No bandwidth' : one.ms ? DOCS[one.ms.doc].name : 'None'}</span>`); if (one.dark) st.push(`<span><b>Dark Factory</b>on</span>`); if (d.revive && one.p === me) st.push(`<span><b>Revive</b>${one.revT > G.t ? Math.ceil(one.revT - G.t) + 's' : 'ready'}</span>`); if (one.scav) st.push(`<span><b>Scavenged</b>+${one.scav * 10}%</span>`); if (one.burnT > G.t) st.push(`<span><b>Burning</b>${Math.ceil(one.burnT - G.t)}s</span>`); if (one.shockT > G.t) st.push(`<span><b>Crew shocked</b>${Math.ceil(one.shockT - G.t)}s</span>`); if (d.nade && one.p === me) st.push(`<span><b>Grenade</b>${one.nadeT > G.t ? Math.ceil(one.nadeT - G.t) + 's' : 'ready'}</span>`); if (one.pinT > G.t) st.push(`<span><b>Pinned</b>${Math.ceil(one.pinT - G.t)}s</span>`); if (one.kit) st.push(`<span><b>Kit</b>${KIT[one.kit].name}</span>`); if (one.up) st.push(`<span><b>Scrap upgrades</b>${one.up}</span>`); if (one.off > G.t) st.push(`<span><b>Disabled</b>${Math.ceil(one.off - G.t)}s</span>`); if (one.kind === 'bld' && !one.done) st.push(`<span><b>Construction</b>${Math.floor(one.bp * 100)}%</span>`);
      if (d.role === 'derrick') st.push(`<span><b>Owner</b>${one.p < 0 ? 'none' : G.players[one.p].name}</span>`);
      abilityStats(one, d, st);
      $('#istat').innerHTML = st.join('');
      cargoList(one);
      const q = $('#queue');
      if (one.kind === 'bld' && one.p === me && !spectate) { if (q.children.length !== one.q.length) { q.innerHTML = ''; one.q.forEach((it, i) => { const c = el('div', 'qi', '<i></i>'); bg(c, U[it.id]); c.title = 'Click to cancel'; c.onclick = () => { cmd({ k: 'cancel', b: one.id, i }); sfx('click'); }; q.appendChild(c); }); } if (one.q.length) q.firstChild.firstChild.style.width = (1 - one.q[0].t / one.q[0].total) * 100 + '%'; }
    }
  }

  /* live state of the motor pool abilities, for the selected vehicle */
  function abilityStats(one, d, st) {
    if (one.kind !== 'unit') return;
    const cd = t => (t > G.t ? Math.ceil(t - G.t) + 's' : 'ready'), own = one.p === me;
    if (d.smoke && own) st.push(`<span><b>Smoke</b>${cd(one.smkCd)}</span>`); if (one.smkT > G.t) st.push(`<span><b>In smoke</b>${Math.ceil(one.smkT - G.t)}s</span>`);
    if (d.tow && own) st.push(`<span><b>TOW</b>${cd(one.towT)}</span>`);
    if (d.era && own) st.push(`<span><b>Reactive armor</b>${cd(one.eraT)}</span>`);
    if (d.aps && own) st.push(`<span><b>Afghanit</b>${cd(one.apsT)}</span>`);
    if (d.dig) st.push(`<span><b>Entrenched</b>${G.dug(one) ? 'yes' : 'no'}</span>`); if (one.bagT > G.t) st.push('<span><b>Cover</b>sandbags</span>'); if (one.wireT > G.t) st.push('<span><b>Slowed</b>wire</span>');
    if (d.hull && own) st.push(`<span><b>Hull down</b>${!(one.v > .5) && G.t - (one.mvT != null ? one.mvT : one.born) > 3 ? 'yes' : 'no'}</span>`);
    if (one.scootT > G.t) st.push(`<span><b>Scooting</b>${Math.ceil(one.scootT - G.t)}s</span>`);
    if (d.ramp && one.rampN) st.push(`<span><b>Thermal lock</b>+${one.rampN * 15}%</span>`);
    if (d.excal && own) st.push(`<span><b>Excalibur</b>${(one.shN || 0) % d.excal === d.excal - 1 ? 'next shell' : 'in ' + (d.excal - 1 - (one.shN || 0) % d.excal)}</span>`);
  }
  /* who is inside the selected vehicle, building, pillbox or tunnel: one card each with health, click one to let just them out */
  let cargoSig = '';
  function cargoList(one) {
    const box = $('#cargo'), d = one.def;
    const show = !!(d.carry || d.gar || d.net || d.ride) && mine(one); $('#idata').classList.toggle('cg', show); $('#iname').title = show ? d.desc : '';
    if (!show) { if (cargoSig) { box.innerHTML = ''; cargoSig = ''; } return; }
    const us = G.cargoOf(one).sort((a, b) => a.id - b.id), sig = one.id + ':' + us.map(u => u.id + '.' + Math.ceil(u.hp / u.maxHp * 20) + '.' + u.vet + (u.def.ride ? '.' + G.usedIn(u) : '')).join();
    if (sig === cargoSig) return; cargoSig = sig; box.innerHTML = '';
    if (!us.length) { box.appendChild(el('div', 'cgnone', d.net ? 'Nobody in the tunnels.' : 'Empty. Right-click it with infantry selected to load them.')); return; }
    for (const u of us) {
      const k = u.hp / u.maxHp, sub = u.def.ride ? G.cargoOf(u) : [], c = el('div', 'ci', `<i style="width:${k * 100}%;background:${k > .6 ? '#4ade80' : k > .3 ? '#facc15' : '#f05545'}"></i>${u.vet ? `<em>${'★'.repeat(u.vet)}</em>` : ''}${sub.length ? `<b>+${sub.length}</b>` : ''}<span>${u.def.name}</span>`);
      bg(c, u.def); c.title = `${u.def.name}${u.vet ? ' · ' + RANKS[u.vet].name : ''} · ${Math.ceil(u.hp)} / ${u.maxHp} HP${sub.length ? ' · carrying ' + sub.map(x => x.def.name).join(', ') : ''}\nClick to let them out here.`;
      c.onclick = () => sfx(cmd({ k: 'unload', b: one.id, one: u.id }) ? 'click' : 'deny');
      box.appendChild(c);
    }
  }

  /* ---------- orders ---------- */
  /* cursor shown over a garrison / boarding target: arrow into a doorway */
  const ENTER_CUR = `url("data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="28" height="28" viewBox="0 0 28 28"><path d="M14 3h10v22H14" fill="none" stroke="#000" stroke-width="5" stroke-linejoin="round"/><path d="M14 3h10v22H14" fill="none" stroke="#6fc3ff" stroke-width="2.5" stroke-linejoin="round"/><path d="M3 14h13m-5-5 5 5-5 5" fill="none" stroke="#000" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/><path d="M3 14h13m-5-5 5 5-5 5" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/></svg>')}") 3 14, pointer`;
  const isEnemy = e => e.team !== pl.team && (e.p >= 0 || (e.def.civ && e.occ >= 0));
  /* garrison / boarding: anything my selected units could climb into, picked generously around the cursor */
  const canHold = (T, units) => T && T.alive && !T.in && (T.def.net || T.def.gar || T.def.carry || T.def.ride) && (T.kind === 'unit' || T.done) && units.some(u => u !== T && !u.def.fly && G.canEnter(u, T));
  function garTarget(mx, my, units, T) {
    if (!units.length) return null; if (canHold(T, units)) return T;
    if (T && (isEnemy(T) || T.kind === 'bld')) return null; /* a direct click on an enemy or another building means that, not a garrison */
    return R.grabAt(mx, my, c => canHold(c, units));
  }
  function context(x, z, T, mx, my) {
    const es = selEnts().filter(mine); if (!es.length) return;
    const units = es.filter(e => e.kind === 'unit'), ids = units.map(e => e.id);
    if (!units.length) { for (const b of es) if (b.kind === 'bld') { cmd({ k: 'rally', b: b.id, x, z }); R.ping(x, z, 0xffd040); } return; }
    const au = units.filter(e => e.def.auton); if (au.length) { const by = {}; for (const e of au) { let doc = e.ms ? e.ms.doc : e.def.auton[0]; doc = DOCS[doc].zone || doc; (by[doc] = by[doc] || []).push(e.id); } for (const doc in by) cmd({ k: 'mission', ids: by[doc], doc, x: T && isEnemy(T) ? T.x : x, z: T && isEnemy(T) ? T.z : z }); R.ping(x, z, 0x7fd0ff); if (au.length === units.length) { sfx('click'); return; } }
    if (T && isEnemy(T) && T.kind === 'bld' && (T.def.mine || T.def.obst)) { const en = units.filter(e => e.def.eng).map(e => e.id); if (en.length) { cmd({ k: 'sweep', ids: en, x: T.x, z: T.z, r: 6 }); R.ping(T.x, T.z, 0xffd040); sfx('click'); if (en.length === ids.length) return; } }
    if (T && isEnemy(T) && T.def.role !== 'derrick') { cmd({ k: 'attack', ids, tgt: T.id }); R.ping(T.x, T.z, 0xff5544); sfx('click'); return; }
    if (T && T.def.role === 'derrick' && T.team !== pl.team) { const cap = units.filter(e => e.def.capt).map(e => e.id); if (cap.length) { cmd({ k: 'capture', ids: cap, tgt: T.id }); R.ping(T.x, T.z, 0xffffff); sfx('click'); return; } }
    { const C = mx != null ? garTarget(mx, my, units, T) : canHold(T, units) ? T : null; if (C && cmd({ k: 'enter', ids: ids.filter(id => id !== C.id), tgt: C.id })) { R.ping(C.x, C.z, 0x6fc3ff); sfx('click'); return; } }
    if (T && T.p === me && T.kind === 'bld') {
      const bl = units.filter(e => e.def.role === 'builder' || (e.def.eng && T.def.field && !T.done)).map(e => e.id), jets = units.filter(e => e.def.jet).map(e => e.id), hl = units.filter(e => e.def.role === 'hauler').map(e => e.id);
      if (bl.length && (!T.done || T.hp < T.maxHp)) { cmd({ k: 'work', ids: bl, tgt: T.id }); R.ping(T.x, T.z, 0x6fc3ff); sfx('click'); return; }
      if (jets.length && T.def.role === 'airfield') { cmd({ k: 'rtb', ids: jets }); return; }
      if (hl.length && (T.def.role === 'depot' || T.def.role === 'hq')) { cmd({ k: 'haul', ids: hl }); return; }
    }
    const hl = units.filter(e => e.def.role === 'hauler'); if (hl.length) { const p = G.piles.find(p => p.amt > 0 && Math.hypot(p.x - x, p.z - z) < 6); if (p) { cmd({ k: 'haul', ids: hl.map(e => e.id), pile: p.i }); R.ping(p.x, p.z, 0xffd040); sfx('click'); return; } }
    cmd({ k: 'move', ids, x, z }); R.ping(x, z, 0x66ff99); sfx('click');
  }
  function clickWorld(ev) {
    const g = R.pick(ev.clientX, ev.clientY), T = R.entAt(ev.clientX, ev.clientY);
    if (mode && g) {
      if (mode.t === 'place') { const ok = cmd({ k: mode.eng ? 'place' : 'build', ids: mode.ids, bid: mode.def.id, x: g.x, z: g.z }); if (ok) { if (!ev.shiftKey) setMode(null); } else { sfx('deny'); if (pl.credits < costOf(pl, mode.def)) msg('Insufficient funds.', 'warn', 'funds'); else msg('Cannot build there.', 'warn', 'place'); } return; }
      if (mode.t === 'power') { const ok = cmd({ k: 'power', id: mode.id, x: g.x, z: g.z }); sfx(ok ? 'click' : 'deny'); setMode(null); return; }
      if (mode.t === 'mission') { const ids = selEnts().filter(e => mine(e) && e.def.auton).map(e => e.id), ok = cmd({ k: 'mission', ids, doc: mode.doc, x: g.x, z: g.z }); R.ping(g.x, g.z, 0x7fd0ff); sfx(ok ? 'click' : 'deny'); setMode(null); return; }
      if (mode.t === 'sweep') { const ids = selEnts().filter(e => mine(e) && e.def.eng).map(e => e.id), ok = cmd({ k: 'sweep', ids, x: g.x, z: g.z }); R.ping(g.x, g.z, 0xffd040); sfx(ok ? 'click' : 'deny'); setMode(null); return; }
      if (mode.t === 'guard') { const ids = selEnts().filter(e => mine(e) && e.kind === 'unit').map(e => e.id); cmd({ k: 'guard', ids, x: g.x, z: g.z }); R.ping(g.x, g.z, 0x66ff99); sfx('click'); setMode(null); return; }
      if (mode.t === 'amove') { const ids = selEnts().filter(e => mine(e) && e.kind === 'unit').map(e => e.id); if (T && isEnemy(T)) cmd({ k: 'attack', ids, tgt: T.id }); else cmd({ k: 'move', ids, x: g.x, z: g.z, amove: true }); R.ping(g.x, g.z, 0xff9944); sfx('click'); setMode(null); return; }
    }
    const now = performance.now();
    if (T) {
      if (mine(T) && T.kind === 'unit' && now - lastClick.t < 320 && lastClick.def === T.def.id) select(R.onScreen(e => mine(e) && e.def.id === T.def.id), ev.shiftKey);
      else if (ev.shiftKey && R.sel.has(T.id)) { R.sel.delete(T.id); panelSig = ''; }
      else select([T], ev.shiftKey && mine(T) && selEnts().every(mine));
      lastClick.t = now; lastClick.def = T.def.id; sfx('click');
    } else if (!ev.shiftKey) { R.sel.clear(); panelSig = ''; }
  }

  /* ---------- input ---------- */
  cv.addEventListener('contextmenu', e => e.preventDefault());
  cv.addEventListener('mousedown', ev => {
    if (!G) return; initAudio();
    if (ev.button === 0) drag = { x: ev.clientX, y: ev.clientY, box: false };
    else if (ev.button === 1) { drag = { x: ev.clientX, y: ev.clientY, pan: true }; ev.preventDefault(); }
    else if (ev.button === 2) { if (mode) { setMode(null); return; } drag = { x: ev.clientX, y: ev.clientY, x0: ev.clientX, y0: ev.clientY, pan: true, r: true, moved: false }; }
  });
  addEventListener('mousemove', ev => {
    mouse.x = ev.clientX; mouse.y = ev.clientY; mouse.in = true; mouse.out = null; if (!G) return;
    if (drag && drag.r && !drag.moved) { if (Math.abs(ev.clientX - drag.x0) + Math.abs(ev.clientY - drag.y0) < 7) return; drag.moved = true; }
    if (drag && drag.pan) { const k = R.cam.dist * .0016, dx = ev.clientX - drag.x, dy = ev.clientY - drag.y, c = Math.cos(R.cam.yaw), s = Math.sin(R.cam.yaw); R.cam.x -= (dx * c + dy * s) * k; R.cam.z -= (-dx * s + dy * c) * k; drag.x = ev.clientX; drag.y = ev.clientY; }
    else if (drag && !mode) { if (Math.abs(ev.clientX - drag.x) + Math.abs(ev.clientY - drag.y) > 8) drag.box = true; if (drag.box) { const b = $('#selbox').style; b.display = 'block'; b.left = Math.min(drag.x, ev.clientX) + 'px'; b.top = Math.min(drag.y, ev.clientY) + 'px'; b.width = Math.abs(ev.clientX - drag.x) + 'px'; b.height = Math.abs(ev.clientY - drag.y) + 'px'; } }
  });
  document.addEventListener('mouseleave', () => { mouse.in = false; const m = 40, x = mouse.x, y = mouse.y; mouse.out = G && (x < m || y < m || x > innerWidth - m || y > innerHeight - m) ? { dx: x < m ? -1 : x > innerWidth - m ? 1 : 0, dz: y < m ? -1 : y > innerHeight - m ? 1 : 0 } : null; });
  addEventListener('mouseup', ev => {
    if (!G || !drag) return; const d = drag; drag = null; $('#selbox').style.display = 'none';
    if (d.r && ev.button === 2 && !d.moved && !spectate) { const g = R.pick(d.x0, d.y0); if (g) context(g.x, g.z, R.entAt(d.x0, d.y0), d.x0, d.y0); return; }
    if (d.pan || ev.button !== 0) return;
    if (d.box && !mode) {
      let list = R.inBox(Math.min(d.x, ev.clientX), Math.min(d.y, ev.clientY), Math.max(d.x, ev.clientX), Math.max(d.y, ev.clientY), mine);
      const army = list.filter(e => !e.def.role); if (army.length) list = army;
      select(list, ev.shiftKey); if (list.length) sfx('click');
    } else clickWorld(ev);
  });
  cv.addEventListener('wheel', ev => { if (!G) return; ev.preventDefault(); R.cam.dist = clamp(R.cam.dist * (ev.deltaY > 0 ? 1.12 : .89), 30, 190); }, { passive: false });
  addEventListener('keydown', ev => {
    if (ev.target.tagName === 'SELECT' || ev.target.tagName === 'INPUT') return;
    const k = ev.key.length === 1 ? ev.key.toUpperCase() : ev.key; keys[k] = true; if (!G) return;
    if (k === 'Escape') { if (mode) setMode(null); else if ($('#pause').style.display === 'flex') togglePause(false); else if (R.sel.size) { R.sel.clear(); panelSig = ''; } else togglePause(true); return; }
    if (ended || $('#pause').style.display === 'flex') return;
    if (k.startsWith('Arrow') || k === ' ' || k.startsWith('F') && k.length === 2) ev.preventDefault();
    const dg = /^Digit[1-9]$/.test(ev.code) ? ev.code[5] : k >= '1' && k <= '9' ? k : null;
    if (dg) { const k = dg; if (ev.ctrlKey || ev.metaKey || ev.shiftKey) { groups[k] = [...R.sel]; ev.preventDefault(); msg('Group ' + k + ' set.', '', 'grp'); } else if (groups[k]) { const l = groups[k].map(id => G.byId.get(id)).filter(Boolean); if (l.length) { if (keys.last === k && performance.now() - keys.lastT < 350) { R.cam.x = l[0].x; R.cam.z = l[0].z; } select(l); } } keys.last = k; keys.lastT = performance.now(); return; }
    if (k === 'H') { const hq = pl.hq && pl.hq.alive ? pl.hq : null; R.cam.x = hq ? hq.x : pl.sx; R.cam.z = hq ? hq.z : pl.sz; if (hq && !spectate) select([hq]); return; }
    if (k === ' ' && alertAt) { R.cam.x = alertAt.x; R.cam.z = alertAt.z; return; }
    if (/^F[1-9]$/.test(k)) { ev.preventDefault(); const s = pl.pw[+k[1] - 1]; if (s) armPower(s.id); return; }
    if (k === '=' || k === '+' || k === '-' || k === '_') { R.cam.dist = clamp(R.cam.dist * (k === '-' || k === '_' ? 1.15 : .87), 30, 190); return; }
    if (spectate) return;
    if (k === 'A' && (ev.ctrlKey || ev.metaKey)) { ev.preventDefault(); quick('army'); return; }
    if (k === '`' || k === '~') { ev.preventDefault(); quick('all'); return; }
    if (k === '.') { quick('idle'); return; }
    const own = selEnts().filter(mine), units = own.filter(e => e.kind === 'unit'), grid = btns.filter(b => !b.o.txt);
    if (grid.length) { const i = HOT.indexOf(k); if (i >= 0 && grid[i]) { grid[i].b.click(); return; } }
    if (k === 'A' && units.some(e => e.def.w)) setMode({ t: 'amove' });
    else if (k === 'G' && units.some(e => e.def.w && !e.def.auton)) setMode({ t: 'guard' });
    else if (k === 'S' && units.length) cmd({ k: 'stop', ids: units.map(e => e.id) });
  });
  addEventListener('keyup', ev => { keys[ev.key.length === 1 ? ev.key.toUpperCase() : ev.key] = false; });
  addEventListener('blur', () => { for (const k in keys) keys[k] = false; mouse.in = false; mouse.out = null; });
  /* quick-select row above the minimap: every unit, the army, aircraft, the next idle builder, headquarters, and a chip per control group */
  const QSEL = { all: e => !e.def.role && !e.def.auto, army: e => e.def.w && !e.def.role && !e.def.auto, air: e => e.def.fly && !e.def.role && !e.def.auto };
  function quick(what) {
    if (!G || spectate) return;
    if (what === 'hq') { const hq = pl.hq && pl.hq.alive ? pl.hq : null; R.cam.x = hq ? hq.x : pl.sx; R.cam.z = hq ? hq.z : pl.sz; if (hq) select([hq]); return; }
    if (what === 'idle') { const l = G.ents.filter(e => e.alive && e.kind === 'unit' && e.p === me && e.def.role === 'builder' && e.o.t === 'idle'); if (l.length) { const e = l[(keys.idle = ((keys.idle || 0) + 1) % l.length)]; select([e]); R.cam.x = e.x; R.cam.z = e.z; } else msg('No idle builders.', '', 'idle'); return; }
    const l = G.ents.filter(e => e.alive && e.kind === 'unit' && e.p === me && !e.in && QSEL[what](e)); select(l); sfx(l.length ? 'click' : 'deny');
  }
  function recall(k, jump) { const l = (groups[k] || []).map(id => G.byId.get(id)).filter(e => e && e.alive && e.p === me); if (!l.length) return; if (jump) { R.cam.x = l[0].x; R.cam.z = l[0].z; } select(l); }
  const qsel = $('#qsel'); let qsig = '';
  for (const [id, label, key, tip] of [['all', 'All', '`', 'Select every unit you command'], ['army', 'Army', 'Ctrl A', 'Select every armed unit'], ['air', 'Air', '', 'Select every aircraft'], ['idle', 'Builder', '.', 'Next idle builder'], ['hq', 'HQ', 'H', 'Jump to headquarters']]) {
    const b = document.createElement('button'); b.innerHTML = label + (key ? `<kbd>${key}</kbd>` : ''); b.title = tip; b.onclick = () => quick(id); qsel.append(b);
  }
  const qgrp = document.createElement('span'); qsel.append(qgrp);
  function quickRow() {
    qsel.style.display = spectate ? 'none' : 'flex';
    const sig = Object.keys(groups).map(k => k + ':' + groups[k].filter(id => { const e = G.byId.get(id); return e && e.alive && e.p === me; }).length).join();
    if (sig === qsig) return; qsig = sig; qgrp.textContent = '';
    for (const k of Object.keys(groups).sort()) { const n = groups[k].filter(id => { const e = G.byId.get(id); return e && e.alive && e.p === me; }).length; if (!n) continue; const b = document.createElement('button'); b.className = 'grp'; b.innerHTML = `<kbd>${k}</kbd>${n}`; b.title = 'Group ' + k + ': click to select, double click to jump there'; b.onclick = () => recall(k); b.ondblclick = () => recall(k, true); qgrp.append(b); }
  }
  const miniPos = ev => { const r = mini.getBoundingClientRect(), H = G.M.HALF; return [((ev.clientX - r.left) / r.width * 2 - 1) * H, ((ev.clientY - r.top) / r.height * 2 - 1) * H]; };
  let miniDrag = false;
  mini.addEventListener('mousedown', ev => { if (!G) return; const [x, z] = miniPos(ev); if (ev.button === 2) { if (!spectate) context(x, z, null); } else { miniDrag = true; R.cam.x = x; R.cam.z = z; } });
  mini.addEventListener('mousemove', ev => { if (miniDrag && G) { const [x, z] = miniPos(ev); R.cam.x = x; R.cam.z = z; } });
  addEventListener('mouseup', () => { miniDrag = false; }); mini.addEventListener('contextmenu', e => e.preventDefault());
  $('#bar').addEventListener('contextmenu', e => e.preventDefault());
  { const bar = $('#bar'), upd = () => { if (bar.offsetHeight) R.barH = barH = bar.offsetHeight; }; new ResizeObserver(upd).observe(bar); }

  /* ---------- minimap ---------- */
  function drawMini() {
    const W = mini.width, H = G.M.HALF, k = W / (H * 2), P = v => (v + H) * k, c = mctx;
    c.imageSmoothingEnabled = true; c.drawImage(miniBase, 0, 0, W, W);
    if (!spectate && G.cfg.fog !== false) {
      const FN = G.FN, v = G.vis[pl.team], fg = fogCv.getContext('2d'), im = fg.createImageData(FN, FN), d = im.data;
      for (let i = 0; i < FN * FN; i++) d[i * 4 + 3] = v.now[i] ? 0 : v.seen[i] ? 120 : 235;
      fg.putImageData(im, 0, 0); c.drawImage(fogCv, 0, 0, W, W);
    }
    for (const p of G.piles) if (p.amt > 0 && (spectate || G.seenAt(pl.team, p.x, p.z))) { c.fillStyle = '#ffd040'; c.fillRect(P(p.x) - 2.5, P(p.z) - 2.5, 5, 5); }
    if (G.crates) for (const cr of G.crates) { const x = P(cr.x), y = P(cr.z), r = 5 + Math.sin(performance.now() / 160) * 1.5; c.fillStyle = '#000'; c.beginPath(); c.moveTo(x, y - r - 1.5); c.lineTo(x + r + 1.5, y); c.lineTo(x, y + r + 1.5); c.lineTo(x - r - 1.5, y); c.fill(); c.fillStyle = '#ffd040'; c.beginPath(); c.moveTo(x, y - r); c.lineTo(x + r, y); c.lineTo(x, y + r); c.lineTo(x - r, y); c.fill(); }
    for (const e of G.ents) {
      if (e.in || (e.def.civ && e.occ < 0) || (!spectate && e.team !== pl.team && !(e.kind === 'bld' && !e.def.stealth ? G.seenAt(pl.team, e.x, e.z) : G.sees(pl.team, e)))) continue;
      const op = e.def.civ ? e.occ : e.p, col = op < 0 ? '#e8e8e8' : '#' + COLORS[G.players[op].color].hex.toString(16).padStart(6, '0'), s = e.kind === 'bld' ? Math.max(5, e.def.size * 2 * k) : e.def.armor === 'inf' ? 3 : 4.5;
      c.fillStyle = '#000'; c.fillRect(P(e.x) - s / 2 - 1, P(e.z) - s / 2 - 1, s + 2, s + 2); c.fillStyle = col; c.fillRect(P(e.x) - s / 2, P(e.z) - s / 2, s, s);
    }
    const now = performance.now(); pings = pings.filter(p => now - p.t < 6000);
    for (const p of pings) { const u = ((now - p.t) % 1000) / 1000; c.strokeStyle = p.c; c.globalAlpha = 1 - u; c.lineWidth = 3; c.beginPath(); c.arc(P(p.x), P(p.z), 6 + u * 26, 0, 7); c.stroke(); c.globalAlpha = 1; }
    const cs = [[0, 0], [R.w, 0], [R.w, R.h - barH], [0, R.h - barH]].map(([x, y]) => R.pick(x, y)); if (cs.every(Boolean)) { c.strokeStyle = '#fff'; c.lineWidth = 2; c.beginPath(); cs.forEach((p, i) => (i ? c.lineTo(P(p.x), P(p.z)) : c.moveTo(P(p.x), P(p.z)))); c.closePath(); c.stroke(); }
  }

  /* ---------- events ---------- */
  function events() {
    for (const ev of G.ev) {
      const mineEv = ev.p === me && !spectate;
      if (trk) announce(trk.event(ev, G.t));
      switch (ev.k) {
        case 'kill': if (trk && trk.firstBlood === ev.p && !trk.fbSaid) { trk.fbSaid = 1; if (ev.p !== me && G.players[ev.p].team !== pl.team) ann('First blood', 'to ' + G.players[ev.p].name, 'bad'); } break;
        case 'promo': if (mineEv) { const nm = `${ev.name} “${callsign(ev.id)}”`; if (ev.vet >= 2) ann(`${VET_RANK[ev.vet]} ${callsign(ev.id)}`, `${ev.name} promoted to ${RANKS[ev.vet].name} · ${ev.kills} kills`, 'hero'); else msg(`${nm} promoted to ${RANKS[ev.vet].name}.`, 'good', 'promo'); } break;
        case 'fallen': if (mineEv) { msg(`${RANKS[ev.vet].name} ${ev.name} “${callsign(ev.id)}” has fallen after ${ev.kills} kills.`, 'warn'); if (ev.vet === 3) ann(`${callsign(ev.id)} is down`, `Heroic ${ev.name} lost after ${ev.kills} kills`, 'bad'); } break;
        case 'drop': msg('Supply drop inbound. First unit to reach the crate claims it.', '', 'drop'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ffd040' }); sfx('ready'); break;
        case 'crate': if (mineEv) msg({ cash: `Supply crate: $${ev.amt} in cash.`, vet: `Supply crate: field promotion for ${ev.n} unit${ev.n === 1 ? '' : 's'}.`, repair: `Supply crate: ${ev.n} unit${ev.n === 1 ? '' : 's'} repaired.`, intel: 'Supply crate: enemy headquarters located.' }[ev.kind], 'good'); else if (!spectate && G.players[ev.p].team !== pl.team && G.seenAt(pl.team, ev.x, ev.z)) msg(`${G.players[ev.p].name} grabbed a supply crate.`, 'warn', 'crate'); break;
        case 'ready': if (mineEv) { msg(ev.name + ' ready.', '', 'rdy' + ev.name); sfx('ready'); } break;
        case 'built': if (mineEv && !ev.field) msg('Construction complete: ' + ev.name + '.', 'good'); break;
        case 'maxed': if (mineEv) msg(`Limit reached: ${ev.name}.`, 'warn', 'maxed'); break;
        case 'attacked': if (mineEv) { msg('We are under attack! (Space)', 'warn'); sfx('alert'); alertAt = { x: ev.x, z: ev.z }; pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ff4030' }); } break;
        case 'lost': if (mineEv) msg(ev.name + ' destroyed.', 'warn'); break;
        case 'strain': if (mineEv) msg(`Logistics strain ${'I'.repeat(ev.band)}: the army is past what your supply chain carries. Upkeep is draining cash. Build Logistics Hubs, or use the army.`.replace('Logistics Hubs', F[pl.f].names.depot + 's'), 'warn', 'strain'); break;
        case 'vp': { const mineT = ev.team === pl.team && !spectate; msg(mineT ? `Strategic points: ${Math.round(ev.pct * 100)}% of the way to victory.` : `Warning: the enemy is ${Math.round(ev.pct * 100)}% of the way to a strategic victory. Take their derricks and strongpoints.`, mineT ? 'good' : 'warn'); if (!mineT) sfx('alert'); break; }
        case 'dig': if (ev.p === me && !spectate) { msg(`Sappers are digging under your ${ev.name}! The charge goes off in 6 seconds.`, 'warn', 'dig'); sfx('alert'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ff4030' }); } break;
        case 'lowpower': if (mineEv) msg('Low power. Production slowed, defenses offline.', 'warn', 'lp'); break;
        case 'funds': if (mineEv) msg('Insufficient funds.', 'warn', 'funds'); break;
        case 'noslot': if (mineEv) msg('That airfield is full. Each one holds four jets.', 'warn', 'slot'); break;
        case 'revive': if (mineEv) msg('Medic: casualty back on their feet.', 'good', 'rev'); break;
        case 'siphon': if (mineEv) msg(`Siphoned $${ev.amt} from enemy accounts.`, 'good', 'siph'); else if (ev.v === me && !spectate) msg(`Enemy hackers drained $${ev.amt}!`, 'warn', 'siph'); break;
        case 'captured': if (mineEv) msg('Oil derrick captured.', 'good'); break;
        case 'rank': if (mineEv) { const P = POW[pl.pw[ev.rank].id]; msg(`Command rank ${ev.rank} reached. ${P.name} can be researched at the ${F[pl.f].names[P.bld]}.`, 'good'); sfx('rank'); } break;
        case 'researched': if (mineEv) { msg(ev.up ? `${UPGS[ev.id].name} fitted to your forces.` : `${POW[ev.id].name} researched and ready.`, 'good'); sfx('rank'); panelSig = ''; } break;
        case 'super': if (mineEv) msg(`${ev.name} online. It is charging.`, 'good'); else { const q = G.players[ev.p]; msg(`Warning: ${q.name} has built a ${ev.name}!`, q.team === pl.team ? 'good' : 'warn'); if (q.team !== pl.team) { sfx('alert'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ff4030' }); } } break;
        case 'satpad': if (mineEv) msg(`${ev.name} ready. The rocket launches in 90 seconds.`, 'good'); break;
        case 'satlaunch': if (mineEv) { msg('Lift-off. First satellite pass in 15 seconds.', 'good'); sfx('rank'); } else if (G.players[ev.p].team !== pl.team) msg(`${G.players[ev.p].name} has launched reconnaissance satellites.`, 'warn'); break;
        case 'satpass': if (mineEv) { msg('Satellite pass: enemy headquarters in view for 3 seconds.', 'good', 'sat'); for (const h of ev.hs) pings.push({ x: h[0], z: h[1], t: performance.now(), c: '#7fd0ff' }); } break;
        case 'fear': if (ev.p === me && !spectate) { msg(`Panic at your ${ev.name}! It changes sides in 8 seconds. Sell it or lose it.`, 'warn'); sfx('alert'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ff4030' }); } else if (ev.by === me && !spectate) msg(`${ev.name}: the crew is running.`, 'good'); break;
        case 'defected': if (mineEv) { msg(`${ev.name} is yours.`, 'good'); panelSig = ''; } else if (ev.from === me && !spectate) { msg(`Your ${ev.name} has gone over to the enemy.`, 'warn'); panelSig = ''; } break;
        case 'hack': if (ev.p === me && !spectate) { msg(`Your ${ev.name} is being hacked! It changes sides in ${ev.s} seconds unless you stop the specialist or sell it.`, 'warn'); sfx('alert'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ff4030' }); } else if (ev.by === me && !spectate) msg(`Link open on the ${ev.name}. Hold it for ${ev.s} seconds.`, 'good', 'hack'); break;
        case 'subverted': if (mineEv) { msg(`${ev.name} has come over to us.`, 'good'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#7fd0ff' }); panelSig = ''; } else if (ev.from === me && !spectate) { msg(`Your ${ev.name} has been turned by enemy cyber specialists.`, 'warn'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ff4030' }); panelSig = ''; } break;
        case 'exposed': if (ev.p === me && !spectate) msg('No builder and no headquarters: the enemy can see every building you have left.', 'warn'); else if (G.players[ev.p].team !== pl.team) msg(`${G.players[ev.p].name} can no longer rebuild. Their remaining buildings are revealed.`, 'good'); break;
        case 'nobw': if (mineEv) msg('Not enough bandwidth. Build or protect more command infrastructure.', 'warn', 'bw'); break;
        case 'choice': if (mineEv) msg(ev.name + ' in effect.', 'good'); break;
        case 'power': if (!mineEv && ev.team !== pl.team && POW[ev.id].dmg && (spectate || POW[ev.id].sw || G.seenAt(pl.team, ev.x, ev.z))) { msg(`Warning: enemy ${POW[ev.id].name} inbound!`, 'warn'); pings.push({ x: ev.x, z: ev.z, t: performance.now(), c: '#ffd040' }); } break;
        case 'defeat': msg(ev.p === me && !spectate ? 'Your base has been destroyed.' : G.players[ev.p].name + ' has been defeated.', ev.p === me ? 'warn' : 'good'); if (ev.p === me && !spectate && !G.over) endScreen(false, true); break;
        case 'over': vpEnd = !!ev.vp; endScreen(ev.team === pl.team, false); break;
      }
    }
    G.ev.length = 0;
  }
  /* ---------- after-action report ----------
     Plays out as a short reveal: verdict, grade stamp, score count-up, the battle timeline drawing itself, XP rows ticking in,
     then medals stamping down one by one. Everything is read from the match tracker; nothing goes back into the sim. */
  let vpEnd = false;
  function endScreen(win, canWatch) {
    ended = !canWatch; app.setPaused(true); setMode(null);
    const hex = p => '#' + COLORS[p.color].hex.toString(16).padStart(6, '0'), n = v => Math.round(v).toLocaleString('en-US'), k$ = v => '$' + (v >= 10000 ? Math.round(v / 1000) + 'k' : n(v));
    const verdict = spectate ? 'Battle over' : win ? (vpEnd ? 'Strategic Victory' : 'Victory') : vpEnd ? 'Strategic Defeat' : 'Defeat', res = spectate || win ? '#4ade80' : '#f05545';
    $('#end').style.setProperty('--res', res); $('#etitle').textContent = verdict; $('#ewatch').style.display = canWatch ? 'inline-block' : 'none';
    const foes = G.players.filter(p => p.team !== pl.team), diffTxt = p => (p.ai ? DIFF[p.ai].name : 'Human');
    $('#esub').innerHTML = `${mapById(G.cfg.map).name} · ${fmtTime(G.t)}${spectate ? '' : ` · ${F[pl.f].name}, ${GENERALS[pl.gen].title} vs ${foes.map(p => `<span style="color:${hex(p)}">${p.name}</span> <small>(${diffTxt(p)})</small>`).join(', ')}`}`;
    const maxK = Math.max(1, ...G.players.map(p => p.stats.kills)), maxE = Math.max(1, ...G.players.map(p => p.stats.earned));
    const table = `<div class="card rv" style="--d:2.4s"><h4>Commanders</h4><table class="ptab"><tr><th>Player</th><th>Faction</th><th>Kills</th><th>Lost</th><th>Razed</th><th>Income</th></tr>` + G.players.map((p, i) => `<tr class="${p.alive ? '' : 'out'}${i === me && !spectate ? ' me' : ''}"><td><i class="sw2" style="background:${hex(p)}"></i>${p.name}${p.alive ? '' : ' <small>eliminated</small>'}</td><td>${F[p.f].short} · ${GENERALS[p.gen].title}</td><td><div class="mb"><i style="width:${p.stats.kills / maxK * 100}%;background:${hex(p)}"></i><span>${p.stats.kills}</span></div></td><td>${p.stats.lost}</td><td>${p.stats.razed}</td><td><div class="mb"><i style="width:${p.stats.earned / maxE * 100}%;background:${hex(p)}"></i><span>${k$(p.stats.earned)}</span></div></td></tr>`).join('') + '</table></div>';
    if (!trk) { $('#egrade').innerHTML = ''; $('#estats').innerHTML = table; show('end'); return; }
    if (!trk.done) { trk.sample(); trk.finish(win && !canWatch, false); }
    const r = trk.res, A = lvPct(r.before), B = lvPct(r.after), ratio = (trk.value + 1) / (trk.lostV + 1);
    const GC = { S: '#ffd040', A: '#4ade80', B: '#6fc3ff', C: '#c8d2dc', D: '#f08070' }, GT = { S: 'Outstanding', A: 'Excellent', B: 'Solid', C: 'Hard fought', D: 'Rough day' };
    $('#egrade').innerHTML = `<div class="stamp" style="--g:${GC[r.grade]}"><b>${r.grade}</b><small>${GT[r.grade]}</small></div>`;
    const tile = (lab, val, sub, d) => `<div class="tile rv" style="--d:${d}s"><small>${lab}</small><b>${val}</b>${sub ? `<em>${sub}</em>` : ''}</div>`;
    const best = r.recs.includes('Highest score');
    const unitCard = (u, i) => { const d = U[u.def]; if (!d) return ''; return `<div class="uc rv${i ? '' : ' mvp1'}" style="--d:${1.5 + i * .15}s"><div class="pic" data-u="${u.def}"></div><div class="ut">${i ? '' : '<span class="tag">MVP</span>'}<b>${d.name}</b><span class="cs">“${callsign(u.id)}”${u.vet ? ` <i class="st">${'★'.repeat(u.vet)}</i>` : ''}</span><small>${u.kills} kills · ${k$(u.value)} destroyed</small><small class="${u.alive ? 'al' : 'kia'}">${u.alive ? 'Still in the fight' : 'Killed in action'}</small></div></div>`; };
    const bars = [['Infantry', trk.inf], ['Vehicles', trk.veh], ['Aircraft', trk.air], ['Buildings', trk.bld]], bm = Math.max(1, ...bars.map(b => b[1]));
    const xpRows = [['Score', r.scoreXp], ['Victory', r.winXp], ['Battle fought', r.playXp], ['Medals', r.medXp], ['Contracts', r.conXp]].filter(x => x[1]);
    $('#estats').innerHTML = `
      <div class="hero">
        <div class="card rv sccard" style="--d:.35s"><h4>Score${best ? ' <span class="nb">New best</span>' : ''}</h4><div class="sc" id="escore">0</div>
          <p class="sum">You destroyed <b>${k$(trk.value)}</b> of enemy hardware and lost <b>${k$(trk.lostV)}</b>${trk.lostB ? ` and ${trk.lostB} building${trk.lostB > 1 ? 's' : ''}` : ''}.</p></div>
        <div class="tiles">${tile('Kills', trk.kills, `${trk.veh} vehicles`, .5)}${tile('Losses', trk.lostN, trk.lostB ? trk.lostB + ' buildings' : 'no buildings', .58)}${tile('Trade ratio', (ratio >= 10 ? Math.round(ratio) : ratio.toFixed(1)) + ' : 1', 'value for value', .66)}${tile('Razed', trk.bld, 'buildings', .74)}${tile('Income', k$(pl.stats.earned), `${trk.derrick} derricks taken`, .82)}${tile('Best burst', trk.best, 'kills in 4 s', .9)}</div>
      </div>
      <div class="row2">
        <div class="card rv" style="--d:1s"><h4>Battle timeline <small>army value on the field</small></h4><canvas id="egraph"></canvas><div class="leg">${G.players.map(p => `<span><i class="sw2" style="background:${hex(p)}"></i>${p.name}</span>`).join('')}<span class="mk">◆ moments</span></div></div>
        <div class="card rv lvcard" style="--d:1.15s"><h4>Command level</h4>
          <div class="crow">${insignia(B.lv)}<div><b>${titleOf(B.lv)}</b><small>Level <span id="elv">${A.lv}</span>${r.win && r.streak > 1 ? ` · ${r.streak} wins in a row` : ''}</small></div></div>
          <div class="xpb big2"><i id="exp" style="width:${(A.p * 100).toFixed(1)}%"></i></div><div class="xpt"><span id="expt">${n(A.into)} / ${n(A.need)} XP</span><span class="gold">+${n(r.gained)} XP</span></div>
          <div class="xpr">${xpRows.map(([l, v], i) => `<div class="xr" style="--d:${2 + i * .35}s"><span>${l}</span><b>+${n(v)}</b></div>`).join('')}</div>
          <div class="lvup2" id="elvup">Level up · ${titleOf(r.lvA)}</div>
        </div>
      </div>
      <div class="row3">
        <div class="card rv" style="--d:1.4s"><h4>Top units</h4>${r.top.length ? r.top.map(unitCard).join('') : '<small class="dim">No kills this match.</small>'}</div>
        <div class="card rv" style="--d:1.55s"><h4>Medals</h4><div class="medrow">${r.medals.length ? r.medals.map((id, i) => `<div class="medal" style="--d:${2.6 + i * .45}s" title="${MEDALS[id].desc}"><i>${MEDALS[id].ic}</i><b>${MEDALS[id].name}</b></div>`).join('') : '<small class="dim">No medals this time. Check the service record for what earns them.</small>'}</div>
          ${r.recs.length ? `<h4 style="margin-top:12px">Records</h4><div class="chips">${r.recs.map(t => `<span class="chip r">★ ${t}</span>`).join('')}</div>` : ''}
          ${r.doneC.length ? `<h4 style="margin-top:12px">Contracts complete</h4><div class="chips">${r.doneC.map(c => `<span class="chip g">✓ ${c.text} · +${n(c.xp)} XP</span>`).join('')}</div>` : ''}</div>
        <div class="card rv" style="--d:1.7s"><h4>What you destroyed</h4>${bars.map(([l, v]) => `<div class="kb"><span>${l}</span><div><i style="--w:${v / bm * 100}%"></i></div><b>${v}</b></div>`).join('')}
          <h4 style="margin-top:12px">Next contracts</h4><div class="con">${career.contracts.map(k => `<div><span class="x">+${n(contractXp(k))} XP</span>${contractText(k)}<div class="bar"><i style="width:${k.have / k.goal * 100}%"></i></div></div>`).join('')}</div></div>
      </div>` + table;
    for (const e of document.querySelectorAll('#estats .pic[data-u]')) bg(e, U[e.dataset.u]);
    show('end');
    const T0 = performance.now(), timers = [], later = (ms, fn) => timers.push(setTimeout(() => { if ($('#end').style.display === 'flex') fn(); }, ms));
    later(550, () => sfx('cannon'));
    { const sc = $('#escore'); const tick = () => { if (!sc.isConnected) return; const k = clamp((performance.now() - T0 - 500) / 1600, 0, 1), e = 1 - (1 - k) ** 3; sc.textContent = n(r.score * e); if (k < 1) requestAnimationFrame(tick); }; requestAnimationFrame(tick); }
    drawGraph($('#egraph'), T0 + 1100);
    /* XP: fill to the end of each level crossed, then to where the player now stands */
    { let lv = A.lv; const step = () => { const x = $('#exp'); if (!x) return; if (lv < r.lvA) { x.style.width = '100%'; later(900, () => { lv++; x.style.transition = 'none'; x.style.width = '0%'; void x.offsetWidth; x.style.transition = ''; $('#elv').textContent = lv; $('#elvup').classList.add('on'); sfx('rank'); step(); }); } else { x.style.width = (B.p * 100).toFixed(1) + '%'; $('#expt').textContent = `${n(B.into)} / ${n(B.need)} XP`; } }; later(2000, step); }
    r.medals.forEach((id, i) => later(2600 + i * 450 + 150, () => sfx('medal')));
  }
  /* battle timeline: one line per commander, the player's filled, drawn left to right, with markers for the big moments */
  function drawGraph(cv, start) {
    const dpr = Math.min(2, devicePixelRatio || 1), W = cv.clientWidth || 700, H = cv.clientHeight || 190; cv.width = W * dpr; cv.height = H * dpr;
    const c = cv.getContext('2d'), hs = trk.hist, n = Math.max(2, ...hs.map(h => h.length)), mx = Math.max(1000, ...hs.flat()) * 1.12, end = G.t, padB = 18;
    const X = j => j / (n - 1) * W, Y = v => (H - padB) - v / mx * (H - padB - 8), XT = t => clamp(t / Math.max(1, end), 0, 1) * W;
    const ms = trk.moments.filter(m => m.k !== 'con').slice(0, 14), MC = { fb: '#ff5a4a', multi: '#ffd040', medal: '#ffd040', hero: '#ffe27a', crate: '#d9b44a', hq: '#f05545' };
    const draw = () => {
      if (!cv.isConnected) return; const k = clamp((performance.now() - start) / 1500, 0, 1), cut = W * (1 - (1 - k) ** 2);
      c.setTransform(dpr, 0, 0, dpr, 0, 0); c.clearRect(0, 0, W, H);
      c.strokeStyle = '#ffffff10'; c.lineWidth = 1; for (let i = 0; i <= 4; i++) { const y = Y(mx / 1.12 * i / 4); c.beginPath(); c.moveTo(0, y); c.lineTo(W, y); c.stroke(); }
      c.fillStyle = '#7f8b97'; c.font = '10px system-ui'; c.textAlign = 'left'; c.fillText(k$v(mx / 1.12), 4, Y(mx / 1.12) - 3);
      for (let m = 0; m <= end; m += end > 1200 ? 300 : 120) { c.textAlign = 'center'; c.fillText(fmtTime(m), clamp(XT(m), 14, W - 14), H - 4); }
      c.save(); c.beginPath(); c.rect(0, 0, cut, H); c.clip();
      hs.forEach((h, i) => {
        if (!h.length) return; const col = '#' + COLORS[G.players[i].color].hex.toString(16).padStart(6, '0'), mine = i === me && !spectate;
        if (mine) { const g = c.createLinearGradient(0, 0, 0, H); g.addColorStop(0, col + '55'); g.addColorStop(1, col + '00'); c.fillStyle = g; c.beginPath(); c.moveTo(0, Y(0)); h.forEach((v, j) => c.lineTo(X(j), Y(v))); c.lineTo(X(h.length - 1), Y(0)); c.fill(); }
        c.strokeStyle = col; c.lineWidth = mine ? 2.6 : 1.5; c.globalAlpha = mine ? 1 : .75; c.shadowColor = col; c.shadowBlur = mine ? 8 : 0; c.lineJoin = 'round';
        c.beginPath(); h.forEach((v, j) => { if (j) c.lineTo(X(j), Y(v)); else c.moveTo(X(j), Y(v)); }); c.stroke(); c.shadowBlur = 0; c.globalAlpha = 1;
      });
      c.restore();
      const rows = [[], [], []];
      for (const m of ms) {
        const x = XT(m.t); if (x > cut) continue;
        c.strokeStyle = MC[m.k] + '70'; c.setLineDash([3, 3]); c.beginPath(); c.moveTo(x, 10); c.lineTo(x, H - padB); c.stroke(); c.setLineDash([]);
        c.fillStyle = MC[m.k]; c.beginPath(); c.moveTo(x, H - padB - 6); c.lineTo(x + 5, H - padB - 1); c.lineTo(x, H - padB + 4); c.lineTo(x - 5, H - padB - 1); c.fill();
        c.font = '600 10px system-ui'; const tw = c.measureText(m.text).width + 10, rt = x > W - tw, x0 = rt ? x - tw : x, ri = rows.findIndex(rw => rw.every(([a, b]) => x0 + tw < a || x0 > b)); if (ri < 0) continue; rows[ri].push([x0, x0 + tw]);
        c.textAlign = rt ? 'right' : 'left'; c.lineWidth = 3; c.strokeStyle = '#000c'; const tx = x + (rt ? -4 : 4), ty = 12 + ri * 12; c.strokeText(m.text, tx, ty); c.fillText(m.text, tx, ty);
      }
      if (k < 1) requestAnimationFrame(draw);
    };
    const k$v = v => '$' + Math.round(v / 1000) + 'k';
    requestAnimationFrame(draw);
  }

  /* power tile: locked (what unlocks it), charging (sweep + timer) or ready (flash once when it becomes ready) */
  function powerTick(s) {
    const e = s.el, pc = e.lastChild, lk = pl.locked(s), rdy = s.cd <= 0 && !lk, rb = lk && pl.researching(s.id), P = POW[s.id];
    e.classList.toggle('lock', lk && !rb); e.classList.toggle('rdy', rdy); e.classList.toggle('on', !!(mode && mode.id === s.id));
    if (rdy && s.wasRdy === false) e.classList.add('fresh'); else if (!rdy) e.classList.remove('fresh'); s.wasRdy = rdy;
    const p = rb ? rb.rs.t / rb.rs.total : lk ? 1 : s.max ? s.cd / s.max : 0; e.style.setProperty('--p', clamp(p, 0, 1).toFixed(3));
    pc.textContent = lk ? (P.gate ? 'Build' : s.tier > pl.rank ? 'Rank ' + s.tier : s.tier >= 2 && !pl.has.tech && pl.res[s.id] ? 'No tech' : rb ? Math.floor((1 - rb.rs.t / rb.rs.total) * 100) + '%' : 'Research') : s.cd > 0 ? fmtTime(s.cd) : '';
  }

  /* ---------- per frame ---------- */
  function frame(dt, paused) {
    if (!G) return;
    if (ov.width !== R.w || ov.height !== R.h) { ov.width = R.w; ov.height = R.h; }
    if (!paused) {
      const c = R.cam, sp = c.dist * 1.25 * dt; let dx = 0, dz = 0;
      if (keys.ArrowLeft) dx -= 1; if (keys.ArrowRight) dx += 1; if (keys.ArrowUp) dz -= 1; if (keys.ArrowDown) dz += 1;
      if (mouse.in && document.hasFocus() && !drag) { const m = 10; if (mouse.x <= m) dx -= 1; else if (mouse.x >= innerWidth - m - 1) dx += 1; if (mouse.y <= m) dz -= 1; else if (mouse.y >= innerHeight - m - 1) dz += 1; }
      else if (mouse.out && document.hasFocus() && !drag) { dx += mouse.out.dx; dz += mouse.out.dz; }
      if (dx || dz) { const cs = Math.cos(c.yaw), sn = Math.sin(c.yaw); c.x += (dx * cs + dz * sn) * sp; c.z += (-dx * sn + dz * cs) * sp; }
      if (keys['[']) c.yaw += dt * 1.4; if (keys[']']) c.yaw -= dt * 1.4;
      setListener(c.x, c.z, c.dist);
    }
    events(); if (!G) return;
    const overHud = mouse.y > innerHeight - barH, g = !overHud && mouse.in ? R.pick(mouse.x, mouse.y) : null, T = !overHud && mouse.in ? R.entAt(mouse.x, mouse.y) : null;
    let GT = null;
    if (!mode && !spectate && !overHud && mouse.in && !(drag && (drag.box || drag.moved))) { const us = selEnts().filter(e => mine(e) && e.kind === 'unit'); if (us.length) GT = garTarget(mouse.x, mouse.y, us, T); }
    R.hover = GT ? GT.id : T ? T.id : 0;
    if (mode && mode.t === 'place') { if (g) { const [sx, sz] = G.snapB(mode.def, g.x, g.z); R.ghostAt(g.x, g.z, G.canPlace(mode.def, sx, sz, G.cfg.fog === false ? null : pl.team) && pl.credits >= costOf(pl, mode.def)); } }
    else if (mode && mode.t === 'power' && g) R.setReticle(POW[mode.id].r, g.x, g.z, POW[mode.id].dmg ? 0xff5540 : 0x7fd0ff);
    else if (mode && mode.t === 'mission' && g) R.setReticle(DOCS[mode.doc].r, g.x, g.z, 0x7fd0ff);
    else if (mode && mode.t === 'guard' && g) R.setReticle(30, g.x, g.z, 0x66ff99);
    else if (mode && mode.t === 'sweep' && g) R.setReticle(14, g.x, g.z, 0xffd040);
    cv.style.cursor = mode ? 'crosshair' : GT ? ENTER_CUR : T && !spectate && isEnemy(T) && selEnts().some(e => mine(e) && e.def.w) ? 'crosshair' : 'default';
    R.overlay(octx, dt);
    if (GT) { const t = (GT.kind === 'bld' ? 'GARRISON ' : 'BOARD ') + G.usedIn(GT) + '/' + G.capOf(GT); octx.font = 'bold 11px system-ui'; octx.textAlign = 'left'; octx.lineWidth = 3; octx.strokeStyle = 'rgba(0,0,0,.85)'; octx.fillStyle = '#6fc3ff'; octx.strokeText(t, mouse.x + 18, mouse.y + 26); octx.fillText(t, mouse.x + 18, mouse.y + 26); }
    shown += (pl.credits - shown) * Math.min(1, dt * 10); if (Math.abs(pl.credits - shown) < 1) shown = pl.credits;
    $('#cash').textContent = '$' + Math.round(shown).toLocaleString('en-US'); $('#clock').textContent = fmtTime(G.t);
    if (trk) { if (G.t >= histT) { histT = G.t + 10; trk.sample(); } const sc = trk.score(); if (sc !== scoreShown) { scoreShown += Math.max(1, Math.ceil((sc - scoreShown) * Math.min(1, dt * 6))); if (scoreShown > sc) scoreShown = sc; $('#score span').textContent = scoreShown.toLocaleString('en-US'); } }
    quickRow();
    { const st = pl.strain, el = $('#strain'); el.style.display = st.band ? '' : 'none'; if (st.band) { el.textContent = `Strain ${'I'.repeat(st.band)}  −$${st.per.toLocaleString('en-US')}/min`; el.style.color = st.band > 2 ? '#f05545' : st.band > 1 ? '#f0a040' : '#d8c060'; el.title = `Logistics strain. Army value $${st.v.toLocaleString('en-US')} against $${st.free.toLocaleString('en-US')} your supply chain carries free. Every ${F[pl.f].names.depot} adds $${STRAIN.depot.toLocaleString('en-US')}.`; } }
    { const V = G.vp, el = $('#vp'); el.style.display = V ? 'flex' : 'none'; if (V) { let foe = 0, fp = 0; for (const t in V.score) if (+t !== pl.team) { if (V.score[t] > foe) foe = V.score[t]; if ((V.pts[t] || 0) > fp) fp = V.pts[t]; } const a = el.children[0].children; a[0].style.width = clamp(V.score[pl.team] / V.goal, 0, 1) * 100 + '%'; a[1].style.width = clamp(foe / V.goal, 0, 1) * 100 + '%'; $('#vpt').textContent = (V.pts[pl.team] || 0) + ' : ' + fp; el.title = `Strategic points. Derricks count 1, refineries 3, a held strongpoint 2. From minute 12 the side holding the most fills its bar by its lead every second; a full bar wins. You hold ${V.pts[pl.team] || 0}, the strongest enemy ${fp}.`; } }
    { const bw = $('#bw'), on = pl.bwCap > 0 || pl.bwUse > 0; bw.style.display = on ? 'flex' : 'none'; if (on) { const t = $('#bwt'); t.textContent = pl.bwUse + ' / ' + pl.bwCap; t.style.color = pl.bwUse > pl.bwCap ? '#f05545' : ''; } }
    const up = F[pl.f].usesPower; $('#pwr').style.visibility = up ? 'visible' : 'hidden';
    if (up) { const mx = Math.max(pl.power, pl.use, 1) * 1.15, bar = $('#pwrbar'); bar.children[0].style.width = pl.power / mx * 100 + '%'; bar.children[0].style.background = pl.lowPower ? '#f05545' : '#4ade80'; bar.children[1].style.left = pl.use / mx * 100 + '%'; $('#pwrt').textContent = pl.use + ' / ' + pl.power; }
    for (const s of pl.pw) if (s.el) powerTick(s);
    if (rankShown !== pl.rank) { rankShown = pl.rank; const w = $('#who'); if (w && !spectate) w.innerHTML = `${F[pl.f].name}<small>${GENERALS[pl.gen].name} · ${GENERALS[pl.gen].title} · Rank ${pl.rank}</small>`; }
    panelTick();
    if ((miniT += dt) > .12) { miniT = 0; drawMini(); }
  }
  renderCareer(); show('menu');
  /* the options menu shows the quality actually in use (saved choice, or the lower one after a graphics crash) instead of always High */
  if ($('#ogfx')) $('#ogfx').value = R.quality;
  return { bind, unbind, frame, S, launch, renderSetup, defaultSlots, select, setMode, note: msg, netEvent, netMsg, netStart, netWait };
}
