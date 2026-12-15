let ac = null, master = null, nbuf = null, vol = .5;
const last = {}, L = { x: 0, z: 0, d: 80 };
export function initAudio() {
  if (ac) { if (ac.state === 'suspended') ac.resume(); return; }
  try {
    ac = new (window.AudioContext || window.webkitAudioContext)(); master = ac.createGain(); master.gain.value = vol;
    const comp = ac.createDynamicsCompressor(); master.connect(comp); comp.connect(ac.destination);
    nbuf = ac.createBuffer(1, ac.sampleRate * 2, ac.sampleRate); const d = nbuf.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
  } catch (e) { ac = null; }
}
export const setVolume = v => { vol = v; if (master) master.gain.value = v; };
export const getVolume = () => vol;
export const setListener = (x, z, d) => { L.x = x; L.z = z; L.d = d; };
function noise(t, dur, f0, f1, gain, type = 'lowpass', q = .8) {
  const s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain(); s.buffer = nbuf; s.loopStart = Math.random(); f.type = type; f.Q.value = q;
  f.frequency.setValueAtTime(f0, t); f.frequency.exponentialRampToValueAtTime(Math.max(30, f1), t + dur);
  g.gain.setValueAtTime(gain, t); g.gain.exponentialRampToValueAtTime(.001, t + dur); s.connect(f); f.connect(g); g.connect(master); s.start(t, Math.random()); s.stop(t + dur + .02);
}
function tone(t, dur, f0, f1, gain, type = 'sine') {
  const o = ac.createOscillator(), g = ac.createGain(); o.type = type; o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(Math.max(20, f1), t + dur);
  g.gain.setValueAtTime(gain, t); g.gain.exponentialRampToValueAtTime(.001, t + dur); o.connect(g); g.connect(master); o.start(t); o.stop(t + dur + .02);
}
const S = {
  gun: [.05, (t, g) => noise(t, .07, 2600, 900, .22 * g, 'bandpass', 1.2)],
  auto: [.06, (t, g) => { noise(t, .1, 1500, 400, .3 * g, 'bandpass', 1); tone(t, .08, 160, 70, .2 * g); }],
  cannon: [.08, (t, g) => { noise(t, .45, 900, 70, .7 * g); tone(t, .35, 110, 38, .6 * g); }],
  arty: [.1, (t, g) => { noise(t, .8, 700, 50, .8 * g); tone(t, .6, 90, 30, .7 * g); }],
  missile: [.08, (t, g) => noise(t, .7, 500, 2600, .22 * g, 'bandpass', 1.5)],
  boom: [.06, (t, g) => { noise(t, .6, 1100, 50, .7 * g); tone(t, .45, 90, 32, .6 * g); }],
  bigboom: [.12, (t, g) => { noise(t, 1.5, 900, 35, 1 * g); tone(t, 1.1, 70, 24, .9 * g); }],
  jet: [.6, (t, g) => noise(t, 2.6, 300, 1600, .25 * g, 'bandpass', .7)],
  click: [.03, t => tone(t, .05, 900, 700, .12, 'square')],
  deny: [.15, t => { tone(t, .09, 200, 180, .16, 'square'); tone(t + .11, .12, 150, 130, .16, 'square'); }],
  built: [.4, t => { tone(t, .16, 660, 660, .14, 'triangle'); tone(t + .14, .3, 880, 880, .14, 'triangle'); }],
  ready: [.3, t => tone(t, .16, 520, 780, .12, 'triangle')],
  place: [.1, (t, g) => { noise(t, .2, 500, 80, .4 * g); }],
  cash: [.12, t => tone(t, .1, 1300, 1700, .05, 'triangle')],
  rank: [.5, t => { tone(t, .12, 660, 660, .1, 'triangle'); tone(t + .1, .12, 830, 830, .1, 'triangle'); tone(t + .2, .25, 990, 990, .1, 'triangle'); }],
  medal: [.6, t => { tone(t, .14, 523, 523, .11, 'triangle'); tone(t + .12, .14, 659, 659, .11, 'triangle'); tone(t + .24, .14, 784, 784, .11, 'triangle'); tone(t + .36, .5, 1047, 1047, .13, 'triangle'); tone(t + .36, .5, 523, 523, .06, 'sine'); }],
  multi: [.4, t => { noise(t, .25, 3000, 400, .25, 'bandpass', 1.5); tone(t, .3, 220, 110, .18, 'sawtooth'); tone(t + .05, .35, 330, 165, .12, 'square'); }],
  alert: [2, t => { tone(t, .18, 440, 440, .14, 'sawtooth'); tone(t + .22, .18, 440, 440, .14, 'sawtooth'); }],
};
let muted = false;
export const setMuted = m => { muted = m; };
export function sfx(name, x, z) {
  if (muted) return;
  if (!ac || ac.state !== 'running') return; const d = S[name]; if (!d) return; const now = ac.currentTime; if (now - (last[name] || 0) < d[0]) return;
  let g = 1; if (x != null) { const dd = Math.hypot(x - L.x, z - L.z); g = Math.max(0, 1 - dd / (L.d * 2 + 50)); g *= g; if (g < .03) return; }
  last[name] = now; d[1](now, g);
}
