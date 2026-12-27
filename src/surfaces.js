import * as THREE from 'three';
import { dropAfterUpload } from './textures.js';

/* Painted, tiling surface sheets stacked into one array texture. A model surface picks a layer by id.
   Each sheet has three passes: colour, mask and height. Where the mask is white the colour multiplies the
   surface's own paint (mid grey 180 = unchanged); where it is black the colour is used as it is (mortar, rust,
   bare metal, gaps). Height becomes the normal map. */
export const SURF = { steel: 0, brick: 1, concrete: 2, corrugated: 3, tile: 4, wood: 5, plaster: 6, tarmac: 7, fabric: 8, adobe: 9, sandbag: 10, thatch: 11 };
export const SURF_SCALE = [.26, .42, .2, .3, .36, .42, .2, .17, .33, .25, .5, .38];
const N = 512, T = 6.2832;

const P = {
  steel(c, m, h, R, k) {
    const plates = []; (function split(x, y, w, hh, d) { if (d > 0 && (Math.max(w, hh) > 260 || (R() < .7 && Math.max(w, hh) > 150))) { if (w > hh) { const q = Math.round(w * (.38 + R() * .24)); split(x, y, q, hh, d - 1); split(x + q, y, w - q, hh, d - 1); } else { const q = Math.round(hh * (.38 + R() * .24)); split(x, y, w, q, d - 1); split(x, y + q, w, hh - q, d - 1); } } else plates.push([x, y, w, hh]); })(0, 0, N, N, 5);
    const bolt = (x, y) => { c.fillStyle = 'rgba(20,20,20,.4)'; k.dot(c, x + .5, y + .6, 1.9); c.fillStyle = 'rgba(255,255,255,.28)'; k.dot(c, x - .3, y - .3, 1.2); h.fillStyle = '#f0f0f0'; k.dot(h, x, y, 1.8); };
    k.blots(c, 90, 30, 110, .12);
    for (const [x, y, w, hh] of plates) {
      c.fillStyle = `rgba(0,0,0,${R() * .07})`; c.fillRect(x, y, w, hh);
      c.strokeStyle = 'rgba(255,255,255,.2)'; c.lineWidth = 1; c.strokeRect(x + 1.6, y + 1.6, w, hh); c.strokeStyle = 'rgba(14,14,14,.5)'; c.lineWidth = 1.3; c.strokeRect(x, y, w, hh); h.strokeStyle = '#303030'; h.lineWidth = 2; h.strokeRect(x, y, w, hh);
      const f = R(), ix = x + 20, iy = y + 20, iw = w - 40, ih = hh - 40;
      if (f < .3) for (const [bx, by] of [[x + 8, y + 8], [x + w - 8, y + 8], [x + 8, y + hh - 8], [x + w - 8, y + hh - 8]]) bolt(bx, by);
      else if (f < .42) { const n = Math.round(w / 30); for (let i = 0; i <= n; i++) bolt(x + 10 + (w - 20) * i / n, y + 8); }
      if (f > .5 && f < .64 && iw > 40 && ih > 40) { const hw = Math.min(iw, 90), h2 = Math.min(ih, 70); c.fillStyle = 'rgba(255,255,255,.05)'; c.strokeStyle = 'rgba(14,14,14,.5)'; c.lineWidth = 1.4; c.beginPath(); c.roundRect(ix, iy, hw, h2, 6); c.fill(); c.stroke(); h.fillStyle = '#9c9c9c'; h.strokeStyle = '#404040'; h.lineWidth = 2.4; h.beginPath(); h.roundRect(ix, iy, hw, h2, 6); h.fill(); h.stroke(); c.fillStyle = 'rgba(20,20,20,.5)'; c.fillRect(ix + hw * .38, iy + h2 * .5 - 1.5, hw * .24, 3); c.fillRect(ix - 2, iy + 6, 4, 8); c.fillRect(ix - 2, iy + h2 - 14, 4, 8); }
      else if (f > .64 && f < .72 && iw > 36 && ih > 30) { const vw = Math.min(iw, 64), n = Math.min(7, Math.floor(ih / 7)); for (let i = 0; i < n; i++) { c.fillStyle = 'rgba(10,10,10,.55)'; c.fillRect(ix, iy + i * 7, vw, 3); c.fillStyle = 'rgba(255,255,255,.14)'; c.fillRect(ix, iy + i * 7 + 3, vw, 1.1); h.fillStyle = '#484848'; h.fillRect(ix, iy + i * 7, vw, 3); } }
      else if (f > .72 && f < .8 && iw > 50) { for (let r = 0; r < 2; r++) for (let px = ix + 4; px < ix + Math.min(iw, 90) * .8;) { const lw = 3 + R() * 6; c.fillStyle = 'rgba(245,245,240,.3)'; c.fillRect(px, iy + 6 + r * 8, lw, 4.4); px += lw + 2.2; } }
      for (let i = 0, n = (w + hh) / 9; i < n; i++) { const e = R() * 4 | 0, px = e < 2 ? x + R() * w : x + (e === 2 ? 0 : w) + (R() - .5) * 5, py = e < 2 ? y + (e ? hh : 0) + (R() - .5) * 5 : y + R() * hh; c.fillStyle = R() < .6 ? `rgba(240,240,236,${.18 + R() * .25})` : `rgba(40,30,24,${.2 + R() * .25})`; c.fillRect(px, py, 1 + R() * 3.4, 1 + R() * 1.8); }
      for (let i = 0, n = 1 + R() * 3 | 0; i < n; i++) k.streak(c, x + 6 + R() * (w - 12), y + 1, 2 + R() * 6, 26 + R() * Math.min(110, hh * .8), '34,24,16', .08 + R() * .12);
    }
    for (let i = 0; i < 110; i++) { const x = R() * N, y = R() * N, a = R() * T, l = 5 + R() * 22; c.strokeStyle = `rgba(255,255,255,${.05 + R() * .1})`; c.lineWidth = .7; c.beginPath(); c.moveTo(x, y); c.lineTo(x + Math.cos(a) * l, y + Math.sin(a) * l); c.stroke(); }
    /* chips through to bare metal and a little rust */
    for (let i = 0; i < 30; i++) { const x = R() * N, y = R() * N, r = 1.5 + R() * 4.5, rust = R() < .4; k.chip(c, x, y, r, rust ? '#6b4226' : '#5c6064'); k.chip(m, x, y, r, '#000'); if (rust) k.streak(c, x - r * .5, y, r, 14 + R() * 30, '110,62,30', .3); }
  },
  brick(c, m, h, R, k) {
    c.fillStyle = '#8f887b'; c.fillRect(0, 0, N, N); m.fillStyle = '#000'; m.fillRect(0, 0, N, N); h.fillStyle = '#505050'; h.fillRect(0, 0, N, N);
    for (let r = 0; r < 16; r++) for (let i = -1; i < 8; i++) {
      const x = i * 64 + (r % 2) * 32 + 2, y = r * 32 + 2, w = 60, hh = 28, f = R(), t = f < .1 ? 118 + R() * 22 : f > .93 ? 212 + R() * 14 : 160 + R() * 44, wm = .96 + R() * .08;
      for (const ox of [0, N]) {
        m.fillStyle = '#fff'; m.fillRect(x + ox, y, w, hh); c.fillStyle = `rgb(${t * wm | 0},${t | 0},${t / wm | 0})`; c.fillRect(x + ox, y, w, hh); h.fillStyle = `rgb(${190 + R() * 30 | 0},0,0)`; h.fillRect(x + ox, y, w, hh);
        c.fillStyle = 'rgba(255,255,255,.16)'; c.fillRect(x + ox, y, w, 2); c.fillStyle = 'rgba(0,0,0,.2)'; c.fillRect(x + ox, y + hh - 2.5, w, 2.5); c.fillRect(x + ox + w - 2, y, 2, hh);
        for (let q = 0; q < 5; q++) { c.fillStyle = `rgba(${R() < .5 ? '0,0,0' : '255,255,255'},${.05 + R() * .1})`; c.fillRect(x + ox + R() * (w - 8), y + R() * (hh - 4), 3 + R() * 9, 1.5 + R() * 3); }
      }
    }
    k.blots(c, 40, 40, 120, .1); for (let i = 0; i < 14; i++) k.streak(c, R() * N, R() * N, 6 + R() * 16, 60 + R() * 140, '30,26,22', .1 + R() * .1);
    k.speck(c, 1400, .1);
  },
  concrete(c, m, h, R, k) {
    k.blots(c, 120, 20, 110, .1); k.speck(c, 5200, .13);
    for (let i = 0; i < 2; i++) for (const v of [0, 1]) { const p = i * 256; c.fillStyle = 'rgba(20,20,20,.42)'; v ? c.fillRect(p - 1.5, 0, 3, N) : c.fillRect(0, p - 1.5, N, 3); c.fillStyle = 'rgba(255,255,255,.2)'; v ? c.fillRect(p + 1.5, 0, 1.2, N) : c.fillRect(0, p + 1.5, N, 1.2); h.fillStyle = '#383838'; v ? h.fillRect(p - 2, 0, 4, N) : h.fillRect(0, p - 2, N, 4); }
    for (let px = 0; px < 2; px++) for (let py = 0; py < 2; py++) {
      for (const [fx, fy] of [[.2, .22], [.8, .22], [.2, .78], [.8, .78]]) { const x = (px + fx) * 256, y = (py + fy) * 256; c.fillStyle = 'rgba(16,16,16,.6)'; k.dot(c, x, y, 4); c.fillStyle = 'rgba(255,255,255,.25)'; c.beginPath(); c.arc(x, y, 5, .6, 2.6); c.lineWidth = 1; c.strokeStyle = 'rgba(255,255,255,.3)'; c.stroke(); h.fillStyle = '#202020'; k.dot(h, x, y, 4); }
      for (let i = 0, n = 2 + R() * 3 | 0; i < n; i++) k.streak(c, px * 256 + 10 + R() * 236, py * 256 + 2, 4 + R() * 14, 50 + R() * 170, '26,22,18', .08 + R() * .12);
      c.fillStyle = `rgba(${R() < .5 ? '0,0,0' : '255,255,255'},${R() * .05})`; c.fillRect(px * 256, py * 256, 256, 256);
    }
    for (let i = 0; i < 7; i++) k.crack(c, h, R() * N, R() * N, 40 + R() * 110, .5);
    for (let i = 0; i < 16; i++) { const x = R() * N, y = R() * N, r = 2 + R() * 6; k.chip(c, x, y, r, 'rgba(60,56,50,.5)'); c.fillStyle = 'rgba(255,255,255,.22)'; c.fillRect(x - r * .5, y + r * .6, r, 1); }
  },
  corrugated(c, m, h, R, k) {
    for (let x = 0; x < N; x++) { const s = Math.sin(x / 32 * T), t = 178 + s * 40 - Math.max(0, -s) * 22 | 0; c.fillStyle = `rgb(${t},${t},${t})`; c.fillRect(x, 0, 1, N); h.fillStyle = `rgb(${128 + s * 110 | 0},0,0)`; h.fillRect(x, 0, 1, N); }
    for (let s = 0; s < 4; s++) { c.fillStyle = `rgba(${R() < .5 ? '0,0,0' : '255,255,255'},${.03 + R() * .06})`; c.fillRect(s * 128, 0, 128, N); c.fillStyle = 'rgba(0,0,0,.22)'; c.fillRect(s * 128 - 1, 0, 2.4, N); }
    for (const y of [0, 256]) {
      c.fillStyle = 'rgba(10,10,10,.5)'; c.fillRect(0, y - 2, N, 3.5); c.fillStyle = 'rgba(255,255,255,.3)'; c.fillRect(0, y + 1.5, N, 1.5); h.fillStyle = '#404040'; h.fillRect(0, y - 2, N, 4);
      for (let x = 8; x < N; x += 64) { const by = y + 14; c.fillStyle = 'rgba(16,16,16,.7)'; k.dot(c, x, by, 3); c.fillStyle = 'rgba(255,255,255,.5)'; k.dot(c, x - .8, by - .8, 1.3); h.fillStyle = '#fff'; k.dot(h, x, by, 3); if (R() < .6) { const l = 30 + R() * 120, w = 3 + R() * 6; k.streak(c, x - w / 2, by, w, l, '122,66,30', .5 + R() * .3); k.streak(m, x - w / 2, by, w, l, '0,0,0', .45); } }
    }
    for (let i = 0; i < 22; i++) { const x = R() * N, y = (R() < .5 ? 256 : 512) - 6 - R() * 60, r = 5 + R() * 16; for (const ox of [-N, 0, N]) { k.soft(c, x + ox, y, r, '118,62,28', .7); k.soft(m, x + ox, y, r, '0,0,0', .65); } }
    k.speck(c, 1800, .09); for (let i = 0; i < 26; i++) k.streak(c, R() * N, R() * N, 2 + R() * 5, 40 + R() * 160, '30,24,18', .08 + R() * .1);
  },
  tile(c, m, h, R, k) {
    for (let r = 0; r < 8; r++) for (let i = -1; i < 8; i++) for (const ox of [0, N]) {
      const x = i * 64 + (r % 2) * 32 + ox, y = r * 64, t = 150 + R() * 56, g = c.createLinearGradient(0, y, 0, y + 64); g.addColorStop(0, `rgb(${t * .8 | 0},${t * .8 | 0},${t * .8 | 0})`); g.addColorStop(.25, `rgb(${t | 0},${t | 0},${t | 0})`); g.addColorStop(1, `rgb(${t * 1.12 | 0},${t * 1.12 | 0},${t * 1.12 | 0})`);
      c.fillStyle = g; c.fillRect(x, y, 64, 64); c.fillStyle = 'rgba(8,8,8,.6)'; c.fillRect(x, y, 2, 64); c.fillStyle = 'rgba(255,255,255,.16)'; c.fillRect(x + 2, y + 8, 1.4, 56);
      const hg = h.createLinearGradient(0, y, 0, y + 64); hg.addColorStop(0, '#303030'); hg.addColorStop(.12, '#707070'); hg.addColorStop(1, '#e8e8e8'); h.fillStyle = hg; h.fillRect(x, y, 64, 64); h.fillStyle = '#404040'; h.fillRect(x, y, 2.5, 64);
      if (R() < .3) { c.fillStyle = `rgba(30,40,20,${.1 + R() * .16})`; c.fillRect(x + 4 + R() * 30, y + 40 + R() * 10, 10 + R() * 20, 6 + R() * 10); }
    }
    for (let r = 0; r < 8; r++) { c.fillStyle = 'rgba(0,0,0,.55)'; c.fillRect(0, r * 64, N, 5); c.fillStyle = 'rgba(255,255,255,.22)'; c.fillRect(0, r * 64 + 61.5, N, 2.5); }
    k.speck(c, 2200, .1); k.blots(c, 30, 30, 90, .08);
  },
  wood(c, m, h, R, k) {
    for (let i = 0; i < 8; i++) {
      const x = i * 64, t = 150 + R() * 56 | 0; c.fillStyle = `rgb(${t},${t * .98 | 0},${t * .95 | 0})`; c.fillRect(x, 0, 64, N); h.fillStyle = `rgb(${170 + R() * 40 | 0},0,0)`; h.fillRect(x, 0, 64, N);
      for (let q = 0; q < 26; q++) { const gx = x + 3 + R() * 58, ph = R() * T, am = R() * 2.5; c.strokeStyle = `rgba(${R() < .7 ? '20,12,6' : '255,250,240'},${.06 + R() * .14})`; c.lineWidth = .6 + R() * 1.2; c.beginPath(); for (let y = 0; y <= N; y += 16) c.lineTo(gx + Math.sin(y / N * T * 2 + ph) * am, y); c.stroke(); }
      if (R() < .6) { const kx = x + 14 + R() * 36, ky = R() * N; for (const oy of [-N, 0, N]) { c.fillStyle = 'rgba(30,18,10,.55)'; c.beginPath(); c.ellipse(kx, ky + oy, 4 + R() * 3, 7 + R() * 5, 0, 0, T); c.fill(); c.strokeStyle = 'rgba(30,18,10,.25)'; c.lineWidth = 1; c.beginPath(); c.ellipse(kx, ky + oy, 9, 16, 0, 0, T); c.stroke(); } }
      const jy = R() * N | 0; c.fillStyle = 'rgba(10,8,6,.6)'; c.fillRect(x, jy, 64, 2.5); h.fillStyle = '#303030'; h.fillRect(x, jy, 64, 3);
      for (const ny of [jy + 10, jy - 10, (jy + 256) % N]) for (const nx of [10, 54]) { c.fillStyle = 'rgba(14,14,14,.7)'; k.dot(c, x + nx, (ny + N) % N, 1.8); c.fillStyle = 'rgba(255,255,255,.3)'; k.dot(c, x + nx - .5, (ny + N) % N - .5, .8); }
      c.fillStyle = '#16120e'; c.fillRect(x - 1.5, 0, 3.4, N); m.fillStyle = '#000'; m.fillRect(x - 1.5, 0, 3.4, N); h.fillStyle = '#101010'; h.fillRect(x - 2, 0, 4.4, N); c.fillStyle = 'rgba(255,255,255,.16)'; c.fillRect(x + 2, 0, 1.2, N);
    }
    k.blots(c, 30, 30, 100, .08); for (let i = 0; i < 12; i++) k.streak(c, R() * N, R() * N, 5 + R() * 14, 50 + R() * 150, '24,18,12', .08 + R() * .1);
  },
  plaster(c, m, h, R, k) {
    k.blots(c, 160, 14, 90, .07); k.speck(c, 3600, .07);
    for (let i = 0; i < 9; i++) k.crack(c, h, R() * N, R() * N, 60 + R() * 160, .45);
    for (let i = 0; i < 5; i++) {
      const x = R() * N, y = R() * N, r = 16 + R() * 34, pts = []; for (let q = 0; q < 11; q++) { const a = q / 11 * T, rr = r * (.55 + R() * .7); pts.push([Math.cos(a) * rr, Math.sin(a) * rr * .75]); }
      for (const ox of [-N, 0, N]) for (const oy of [-N, 0, N]) {
        const poly = (g, dx, dy) => { g.beginPath(); for (const p of pts) g.lineTo(x + ox + p[0] + dx, y + oy + p[1] + dy); g.closePath(); };
        c.fillStyle = 'rgba(255,255,255,.3)'; poly(c, -1.5, 2); c.fill(); c.fillStyle = '#8d8274'; poly(c, 0, 0); c.fill(); m.fillStyle = '#000'; poly(m, 0, 0); m.fill(); h.fillStyle = '#3a3a3a'; poly(h, 0, 0); h.fill();
        c.save(); poly(c, 0, 0); c.clip(); for (let by = -r; by < r; by += 9) { c.fillStyle = 'rgba(40,30,24,.4)'; c.fillRect(x + ox - r * 1.3, y + oy + by, r * 2.6, 1.5); for (let bx = -r * 1.3 + ((by / 9 | 0) % 2) * 9; bx < r * 1.3; bx += 18) c.fillRect(x + ox + bx, y + oy + by, 1.5, 9); } c.fillStyle = 'rgba(0,0,0,.25)'; poly(c, 2, -3); c.restore();
      }
      k.streak(c, x - r * .5, y + r * .5, r, 40 + R() * 80, '40,32,24', .13);
    }
    for (let i = 0; i < 18; i++) k.streak(c, R() * N, R() * N, 5 + R() * 20, 60 + R() * 180, '34,28,22', .05 + R() * .08);
  },
  tarmac(c, m, h, R, k) {
    k.blots(c, 70, 30, 130, .1); k.speck(c, 9000, .2); k.speck(h, 3000, .3);
    for (let i = 0; i < 5; i++) { const x = R() * 380, y = R() * 380, w = 50 + R() * 90, hh = 40 + R() * 80; c.fillStyle = `rgba(${R() < .6 ? '0,0,0' : '255,255,255'},${.03 + R() * .04})`; c.fillRect(x, y, w, hh); c.strokeStyle = 'rgba(0,0,0,.16)'; c.lineWidth = 1.2; c.strokeRect(x, y, w, hh); }
    for (let i = 0; i < 7; i++) k.crack(c, h, R() * N, R() * N, 60 + R() * 160, .4);
    for (let i = 0; i < 5; i++) { const x = R() * N, y = R() * N, r = 10 + R() * 22; for (const ox of [-N, 0, N]) for (const oy of [-N, 0, N]) k.soft(c, x + ox, y + oy, r, '8,8,10', .12 + R() * .12); }
  },
  fabric(c, m, h, R, k) {
    for (let i = 0; i < N; i += 4) { c.fillStyle = 'rgba(0,0,0,.07)'; c.fillRect(i, 0, 1.3, N); c.fillRect(0, i, N, 1.3); c.fillStyle = 'rgba(255,255,255,.05)'; c.fillRect(i + 2, 0, 1, N); c.fillRect(0, i + 2, N, 1); }
    for (let i = 0; i < 26; i++) { const y = R() * N, a = (R() - .5) * .5, w = 8 + R() * 26, dk = R() < .5; for (const oy of [-N, 0, N]) { c.save(); c.translate(N / 2, y + oy); c.rotate(a); const g = c.createLinearGradient(0, -w, 0, w); g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(.5, dk ? 'rgba(0,0,0,.16)' : 'rgba(255,255,255,.14)'); g.addColorStop(1, 'rgba(0,0,0,0)'); c.fillStyle = g; c.fillRect(-N, -w, N * 2, w * 2); h.save(); h.translate(N / 2, y + oy); h.rotate(a); const hg = h.createLinearGradient(0, -w, 0, w); hg.addColorStop(0, 'rgba(128,128,128,0)'); hg.addColorStop(.5, dk ? 'rgba(40,40,40,.8)' : 'rgba(230,230,230,.8)'); hg.addColorStop(1, 'rgba(128,128,128,0)'); h.fillStyle = hg; h.fillRect(-N, -w, N * 2, w * 2); h.restore(); c.restore(); } }
    for (const p of [0, 256]) for (const v of [0, 1]) { c.fillStyle = 'rgba(0,0,0,.3)'; v ? c.fillRect(p - 1, 0, 2, N) : c.fillRect(0, p - 1, N, 2); c.fillStyle = 'rgba(255,255,255,.14)'; v ? c.fillRect(p - 6, 0, 2, N) : c.fillRect(0, p - 6, N, 2); for (let q = 0; q < N; q += 9) { c.fillStyle = 'rgba(235,230,215,.5)'; v ? c.fillRect(p + 4, q, 1.6, 5) : c.fillRect(q, p + 4, 5, 1.6); } h.fillStyle = '#585858'; v ? h.fillRect(p - 1.5, 0, 3, N) : h.fillRect(0, p - 1.5, N, 3); }
    k.blots(c, 50, 30, 110, .1); for (let i = 0; i < 14; i++) k.streak(c, R() * N, R() * N, 6 + R() * 18, 50 + R() * 150, '30,26,20', .07 + R() * .08);
  },
  adobe(c, m, h, R, k) {
    k.blots(c, 220, 10, 70, .09); k.blots(h, 120, 10, 60, .3); k.speck(c, 2600, .1);
    for (let i = 0; i < 520; i++) { const x = R() * N, y = R() * N, a = R() * T, l = 3 + R() * 7; c.strokeStyle = `rgba(250,236,190,${.12 + R() * .2})`; c.lineWidth = .8; c.beginPath(); c.moveTo(x, y); c.lineTo(x + Math.cos(a) * l, y + Math.sin(a) * l); c.stroke(); }
    for (let i = 0; i < 10; i++) k.crack(c, h, R() * N, R() * N, 80 + R() * 200, .55);
    for (let i = 0; i < 4; i++) {
      const x = R() * N, y = R() * N, r = 26 + R() * 34, pts = []; for (let q = 0; q < 10; q++) { const a = q / 10 * T, rr = r * (.6 + R() * .6); pts.push([Math.cos(a) * rr, Math.sin(a) * rr * .7]); }
      for (const ox of [-N, 0, N]) for (const oy of [-N, 0, N]) {
        const poly = g => { g.beginPath(); for (const p of pts) g.lineTo(x + ox + p[0], y + oy + p[1]); g.closePath(); };
        c.save(); poly(c); c.clip(); c.fillStyle = '#7d6444'; c.fillRect(x + ox - r * 1.3, y + oy - r, r * 2.6, r * 2); for (let by = -r, q = 0; by < r; by += 14, q++) for (let bx = -r * 1.3 + (q % 2) * 16; bx < r * 1.3; bx += 32) { c.fillStyle = `rgb(${138 + R() * 26 | 0},${112 + R() * 20 | 0},${78 + R() * 16 | 0})`; c.beginPath(); c.roundRect(x + ox + bx + 1.5, y + oy + by + 1.5, 29, 11, 3); c.fill(); } c.restore();
        m.fillStyle = '#000'; poly(m); m.fill(); h.fillStyle = '#404040'; poly(h); h.fill(); c.strokeStyle = 'rgba(255,255,255,.25)'; c.lineWidth = 1.5; poly(c); c.stroke();
      }
    }
    for (let i = 0; i < 16; i++) k.streak(c, R() * N, R() * N, 6 + R() * 22, 60 + R() * 160, '50,36,22', .06 + R() * .09);
  },
  /* courses of straw laid down the slope, each ragged end shading the one below */
  thatch(c, m, h, R, k) {
    c.fillStyle = '#7c7c7c'; c.fillRect(0, 0, N, N); h.fillStyle = '#606060'; h.fillRect(0, 0, N, N);
    for (let row = 0; row < 5; row++) {
      const y0 = row * N / 5;
      for (const oy of [-N, 0, N]) { const g = c.createLinearGradient(0, y0 + oy, 0, y0 + oy + 26); g.addColorStop(0, 'rgba(14,10,6,.75)'); g.addColorStop(1, 'rgba(14,10,6,0)'); c.fillStyle = g; c.fillRect(0, y0 + oy, N, 26); h.fillStyle = 'rgba(0,0,0,.5)'; h.fillRect(0, y0 + oy, N, 12); }
      for (let i = 0; i < 760; i++) {
        const x = R() * N, l = 70 + R() * 50, y = y0 - l + R() * 22 + R() * R() * 14, a = (R() - .5) * 13, t = 118 + R() * 112 | 0, w = 1.1 + R() * 2.2;
        for (const ox of [-N, 0, N]) for (const oy of [0, N]) { if (x + ox < -20 || x + ox > N + 20) continue; c.strokeStyle = `rgba(${t},${t * .97 | 0},${t * .9 | 0},.8)`; c.lineWidth = w; c.beginPath(); c.moveTo(x + ox, y + oy); c.lineTo(x + ox + a, y + oy + l); c.stroke(); h.strokeStyle = `rgba(${t},0,0,.7)`; h.lineWidth = w; h.beginPath(); h.moveTo(x + ox, y + oy); h.lineTo(x + ox + a, y + oy + l); h.stroke(); }
      }
    }
    k.blots(c, 50, 24, 90, .13);
  },
  sandbag(c, m, h, R, k) {
    c.fillStyle = '#1a1712'; c.fillRect(0, 0, N, N); m.fillStyle = '#000'; m.fillRect(0, 0, N, N); h.fillStyle = '#101010'; h.fillRect(0, 0, N, N);
    for (let r = 0; r < 8; r++) for (let i = -1; i < 4; i++) for (const ox of [0, N]) {
      const x = i * 128 + (r % 2) * 64 + ox + 2, y = r * 64 + 2 + (R() - .5) * 3, w = 124, hh = 60, t = 158 + R() * 44 | 0;
      const body = g => { g.beginPath(); g.roundRect(x, y, w, hh, 22); };
      m.fillStyle = '#fff'; body(m); m.fill();
      const g = c.createLinearGradient(0, y, 0, y + hh); g.addColorStop(0, `rgb(${t * 1.16 | 0},${t * 1.16 | 0},${t * 1.14 | 0})`); g.addColorStop(.45, `rgb(${t},${t},${t})`); g.addColorStop(1, `rgb(${t * .62 | 0},${t * .62 | 0},${t * .62 | 0})`); c.fillStyle = g; body(c); c.fill();
      const hg = h.createRadialGradient(x + w / 2, y + hh / 2, 4, x + w / 2, y + hh / 2, w * .56); hg.addColorStop(0, '#f0f0f0'); hg.addColorStop(.6, '#b0b0b0'); hg.addColorStop(1, '#303030'); h.fillStyle = hg; body(h); h.fill();
      c.save(); body(c); c.clip(); for (let q = 0; q < w; q += 4) { c.fillStyle = 'rgba(0,0,0,.07)'; c.fillRect(x + q, y, 1.2, hh); } for (let q = 0; q < hh; q += 4) { c.fillStyle = 'rgba(0,0,0,.06)'; c.fillRect(x, y + q, w, 1.2); }
      c.fillStyle = 'rgba(0,0,0,.2)'; c.fillRect(x + w - 16, y, 2, hh); for (let q = 4; q < hh; q += 7) { c.fillStyle = 'rgba(240,235,220,.4)'; c.fillRect(x + w - 13, y + q, 4, 1.6); }
      for (let q = 0; q < 3; q++) { c.fillStyle = `rgba(0,0,0,${.05 + R() * .08})`; c.beginPath(); c.ellipse(x + R() * w, y + R() * hh, 8 + R() * 16, 4 + R() * 8, 0, 0, T); c.fill(); } c.restore();
    }
    k.speck(c, 1600, .08);
  },
};

let _maps;
export function surfMaps() {
  if (_maps) return _maps;
  const names = Object.keys(SURF), L = names.length, A = new Uint8Array(N * N * 4 * L), Nn = new Uint8Array(N * N * 4 * L);
  const mk = () => { const cv = document.createElement('canvas'); cv.width = cv.height = N; return cv.getContext('2d', { willReadFrequently: true }); };
  names.forEach((name, li) => {
    let sd = 1000 + li * 7919; const R = () => (sd = (sd * 16807) % 2147483647) / 2147483647;
    const c = mk(), m = mk(), h = mk(); c.fillStyle = '#b4b4b4'; c.fillRect(0, 0, N, N); m.fillStyle = '#fff'; m.fillRect(0, 0, N, N); h.fillStyle = '#808080'; h.fillRect(0, 0, N, N);
    const k = {
      dot(g, x, y, r) { g.beginPath(); g.arc(x, y, r, 0, T); g.fill(); },
      soft(g, x, y, r, rgb, a) { const gr = g.createRadialGradient(x, y, 0, x, y, r); gr.addColorStop(0, `rgba(${rgb},${a})`); gr.addColorStop(1, `rgba(${rgb},0)`); g.fillStyle = gr; g.fillRect(x - r, y - r, r * 2, r * 2); },
      blots(g, n, r0, r1, amp) { for (let i = 0; i < n; i++) { const x = R() * N, y = R() * N, r = r0 + R() * (r1 - r0), a = (R() - .5) * 2 * amp; for (const ox of [-N, 0, N]) for (const oy of [-N, 0, N]) k.soft(g, x + ox, y + oy, r, a > 0 ? '255,255,255' : '0,0,0', Math.abs(a)); } },
      speck(g, n, a) { for (let i = 0; i < n; i++) { g.fillStyle = `rgba(${R() < .55 ? '0,0,0' : '255,255,255'},${a * (.4 + R() * .9)})`; g.fillRect(R() * N, R() * N, 1 + R() * 1.6, 1 + R() * 1.6); } },
      streak(g, x, y, w, l, rgb, a) { for (const oy of [0, -N]) { const gr = g.createLinearGradient(0, y + oy, 0, y + oy + l); gr.addColorStop(0, `rgba(${rgb},${a})`); gr.addColorStop(1, `rgba(${rgb},0)`); g.fillStyle = gr; g.fillRect(x, y + oy, w, l); } },
      chip(g, x, y, r, col) { g.fillStyle = col; g.beginPath(); for (let q = 0; q < 7; q++) { const a = q / 7 * T, rr = r * (.55 + R() * .7); g.lineTo(x + Math.cos(a) * rr, y + Math.sin(a) * rr); } g.fill(); },
      crack(g, hg, x, y, len, a) { let d = R() * T; const pts = [[x, y]]; for (let l = 0; l < len; l += 7) { d += (R() - .5) * 1.1; x += Math.cos(d) * 7; y += Math.sin(d) * 7; pts.push([x, y]); } for (const ox of [-N, 0, N]) for (const oy of [-N, 0, N]) for (const [gg, st, lw] of [[g, `rgba(12,10,8,${a})`, 1.1], [hg, '#202020', 1.8]]) { gg.strokeStyle = st; gg.lineWidth = lw; gg.beginPath(); for (const p of pts) gg.lineTo(p[0] + ox, p[1] + oy); gg.stroke(); } },
    };
    P[name](c, m, h, R, k);
    const cd = c.getImageData(0, 0, N, N).data, md = m.getImageData(0, 0, N, N).data, hd = h.getImageData(0, 0, N, N).data, o = li * N * N * 4, H = (x, y) => hd[(((y + N) % N) * N + (x + N) % N) * 4];
    /* rows are flipped so the top of the painting is up on a wall */
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
      const s = (y * N + x) * 4, d = o + ((N - 1 - y) * N + x) * 4;
      A[d] = cd[s]; A[d + 1] = cd[s + 1]; A[d + 2] = cd[s + 2]; A[d + 3] = md[s];
      Nn[d] = 128 - (H(x + 1, y) - H(x - 1, y)) * .9; Nn[d + 1] = 128 + (H(x, y + 1) - H(x, y - 1)) * .9; Nn[d + 2] = 128 + (180 - cd[s + 1]) * .5; Nn[d + 3] = 255;
    }
  });
  const tex = (data, srgb) => { const t = new THREE.DataArrayTexture(data, N, N, L); t.format = THREE.RGBAFormat; t.type = THREE.UnsignedByteType; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true; t.anisotropy = 8; if (srgb) t.colorSpace = THREE.SRGBColorSpace; t.needsUpdate = true; return t; };
  _maps = { a: tex(A, true), n: dropAfterUpload(tex(Nn, false)), raw: A, size: N, layers: L }; return _maps;
}

/* one layer as a canvas, for the viewer */
export function surfCanvas(name) {
  const { raw } = surfMaps(), li = SURF[name] || 0, cv = document.createElement('canvas'); cv.width = cv.height = N;
  const g = cv.getContext('2d'), im = g.createImageData(N, N), o = li * N * N * 4;
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { const s = o + ((N - 1 - y) * N + x) * 4, d = (y * N + x) * 4, a = raw[s + 3] / 255; for (let q = 0; q < 3; q++) im.data[d + q] = raw[s + q] * (a * .85 + (1 - a)); im.data[d + 3] = 255; }
  g.putImageData(im, 0, 0); return cv;
}
