/* Foliage atlas, 4 x 4 tiles of 256 px (TILE in models_world.js). Near neutral: vertex colours set the species. */
const HP = Math.PI / 2, TAU = Math.PI * 2;
export function leafCanvas() {
  const cv = document.createElement('canvas'); cv.width = cv.height = 1024; const g = cv.getContext('2d'); let sd = 7;
  const R = () => (sd = (sd * 16807) % 2147483647) / 2147483647, rr = (a, b) => a + (b - a) * R();
  const col = (L, s = 1) => `hsl(${64 + R() * 26},${(9 + R() * 11) * s}%,${L}%)`;
  /* draw into tile i with 0,0 at its middle, never outside it */
  const tile = (i, f) => { g.save(); g.beginPath(); const x = ((i & 7) < 4 ? 0 : 2) + i % 2, y = ((i & 3) >> 1) + (i > 7 ? 2 : 0); g.rect(x * 256 + 2, y * 256 + 2, 252, 252); g.clip(); g.translate(x * 256 + 128, y * 256 + 128); g.lineCap = 'round'; f(); g.restore(); };
  const lf = (x, y, a, l, w, L) => {
    g.save(); g.translate(x, y); g.rotate(a);
    g.fillStyle = col(L); g.beginPath(); g.moveTo(-l, 0); g.quadraticCurveTo(-l * .1, -w * 1.25, l, 0); g.quadraticCurveTo(-l * .1, w * 1.25, -l, 0); g.fill();
    g.fillStyle = col(L * .86); g.beginPath(); g.moveTo(-l, 0); g.quadraticCurveTo(-l * .1, w * 1.25, l, 0); g.closePath(); g.fill();
    g.restore();
  };
  /* twigs of leaves fanned out from the middle, so the edge is ragged and shows sky */
  const spray = (n, per, l, w, q0) => {
    const T = [], tw = [];
    for (let i = 0; i < n; i++) {
      const a = i * 2.39996 + rr(-.35, .35), L = 118 * rr(.6, 1), b = rr(-.4, .4), at = t => [Math.cos(a + b * t) * L * t, Math.sin(a + b * t) * L * t]; tw.push([at(.5), at(1)]);
      for (const [t, q] of [[.28, 1], [.58, .8], [.84, .5]]) T.push([...at(t), q0 * q * rr(.8, 1.2)]);
    }
    for (const [x, y, q] of T) for (let i = 0; i < per; i++) { const a = R() * TAU, d = Math.sqrt(R()) * q * 1.05; lf(x + Math.cos(a) * d, y + Math.sin(a) * d + 3, R() * TAU, l * rr(.8, 1.2), w * rr(.8, 1.2), rr(20, 36)); }
    g.strokeStyle = 'rgb(92,80,64)'; g.lineWidth = 1.8; for (const [m, e] of tw) { g.beginPath(); g.moveTo(0, 0); g.quadraticCurveTo(...m, ...e); g.stroke(); }
    T.sort((p, q) => q[1] - p[1]);
    for (const [x, y, q] of T) for (let i = 0; i < per; i++) { const t = i / per, a = R() * TAU, d = q * Math.sqrt(1 - t) * rr(.7, 1.1), up = -Math.sin(a) * d / q; lf(x + Math.cos(a) * d, y + Math.sin(a) * d * .85 - t * q * .22, a + rr(-.8, .8), l * rr(.8, 1.2), w * rr(.8, 1.2), 40 + t * 40 + up * 10 + rr(-6, 8)); }
  };
  tile(0, () => spray(11, 17, 11.5, 5.4, 33));
  tile(15, () => spray(13, 24, 8, 3.9, 30));
  tile(9, () => spray(8, 8, 24, 11, 40));
  tile(3, () => {
    g.strokeStyle = 'rgb(118,104,86)'; for (let i = 0; i < 9; i++) { const a = i * .7 + R(); g.lineWidth = 2; g.beginPath(); g.moveTo(0, 0); g.quadraticCurveTo(Math.cos(a + .4) * 50, Math.sin(a + .4) * 50, Math.cos(a) * 104, Math.sin(a) * 104); g.stroke(); }
    for (let i = 0; i < 15; i++) { const a = i * 2.4, d = Math.sqrt((i + .5) / 15) * 92, x = Math.cos(a) * d, y = Math.sin(a) * d; for (let j = 0; j < 17; j++) { const b = R() * TAU, e = Math.sqrt(R()) * 27; lf(x + Math.cos(b) * e, y + Math.sin(b) * e, R() * TAU, rr(7, 11), rr(4, 6), 40 + j * 2.6 - Math.sin(b) * 6); } }
  });
  tile(12, () => {
    g.strokeStyle = 'rgb(112,98,78)'; for (let i = 0; i < 13; i++) { const a = i * .49 + R() * .3; g.lineWidth = 1.6; g.beginPath(); g.moveTo(0, 0); g.quadraticCurveTo(Math.cos(a + .3) * 55, Math.sin(a + .3) * 55, Math.cos(a) * 108, Math.sin(a) * 108); g.stroke(); }
    for (let i = 0; i < 26; i++) { const a = i * 2.4, d = Math.sqrt((i + .5) / 26) * 100, x = Math.cos(a) * d, y = Math.sin(a) * d; for (let j = 0; j < 26; j++) { const b = R() * TAU, e = Math.sqrt(R()) * 23; lf(x + Math.cos(b) * e, y + Math.sin(b) * e * .8, R() * TAU, rr(3.6, 6), rr(1.7, 2.8), 42 + j * 1.7 - Math.sin(b) * 7); } }
  });
  tile(11, () => { for (let i = 0; i < 17; i++) { const a = i * 2.4, d = Math.sqrt((i + .4) / 17) * 86, x = Math.cos(a) * d, y = Math.sin(a) * d; for (let j = 0; j < 62; j++) { const b = R() * TAU, L = rr(17, 32), k = j / 62; g.strokeStyle = col(28 + k * 48 - Math.sin(b) * 8); g.lineWidth = 1.9; g.beginPath(); g.moveTo(x, y); g.quadraticCurveTo(x + Math.cos(b) * L * .6, y + Math.sin(b) * L * .6, x + Math.cos(b) * L, y + Math.sin(b) * L - 3); g.stroke(); } } });
  /* conifer bough: stem along u, side shoots swept forward */
  const shoot = (x0, y0, a, L, k, l0) => { const n = Math.floor(L / 2.6); g.strokeStyle = 'rgb(96,82,66)'; g.lineWidth = 1.6; g.beginPath(); g.moveTo(x0, y0); g.lineTo(x0 + Math.cos(a) * L, y0 + Math.sin(a) * L); g.stroke(); for (let i = 0; i < n; i++) { const t = i / n, x = x0 + Math.cos(a) * L * t, y = y0 + Math.sin(a) * L * t; for (const s of [-1, 1]) { const b = a + s * rr(.45, .95), nl = rr(8, 14) * (1.05 - t * .45) * k; g.strokeStyle = col(l0 + t * 26 + rr(-6, 8) + (s < 0 ? 5 : -5)); g.lineWidth = 2.1; g.beginPath(); g.moveTo(x, y); g.lineTo(x + Math.cos(b) * nl, y + Math.sin(b) * nl); g.stroke(); } } };
  tile(1, () => { for (let i = 0; i < 13; i++) { const t = .02 + i * .073, L = Math.sin(Math.min(1, (1 - t) * 1.35) * HP) * 96 * (.75 + .25 * Math.min(1, t * 5)) + 10; for (const s of [-1, 1]) shoot(-124 + 240 * t, 0, s * rr(.72, .98), L * rr(.86, 1.08), 1, 40 + t * 12); } shoot(-126, 0, 0, 238, 1.1, 46); });
  /* palm frond: separate leaflets off the midrib */
  tile(2, () => { for (const s of [-1, 1]) for (let i = 0; i < 46; i++) { const t = i / 46, x = -118 + t * 226, L = 122 * Math.pow(Math.sin(Math.PI * (t * .84 + .12)), .7) * rr(.88, 1.04), an = 1.22 - t * .75 + rr(-.06, .06), w = 2.7 - t * .7, x1 = x + Math.cos(an) * L, y1 = s * Math.sin(an) * L; g.fillStyle = col(48 + R() * 30 + (s < 0 ? 6 : -4)); g.beginPath(); g.moveTo(x - w, 0); g.quadraticCurveTo(x + (x1 - x) * .45 - w, y1 * .55, x1, y1); g.quadraticCurveTo(x + (x1 - x) * .55 + w, y1 * .45, x + w, 0); g.fill(); } g.strokeStyle = 'hsl(66,18%,74%)'; g.lineWidth = 4; g.beginPath(); g.moveTo(-126, 0); g.lineTo(112, 0); g.stroke(); });
  tile(10, () => { const N = 60; for (const s of [-1, 1]) for (let i = 0; i < N; i++) { const t = i / N, x = -122 + t * 240, L = 112 * Math.pow(Math.sin(Math.PI * Math.min(1, t * .9 + .07)), .55), w = 240 / N * (R() < .09 ? .55 : 1.25), sk = 14 + t * 10; g.fillStyle = col(56 + (i % 5) * 3 + (s < 0 ? 9 : -5) + rr(-3, 3)); g.beginPath(); g.moveTo(x, 0); g.lineTo(x + w, 0); g.lineTo(x + w + sk, s * L); g.lineTo(x + sk, s * L * rr(.95, 1)); g.fill(); } g.strokeStyle = 'hsl(64,24%,82%)'; g.lineWidth = 5; g.beginPath(); g.moveTo(-126, 0); g.lineTo(118, 0); g.stroke(); });
  tile(8, () => { for (let i = 0; i < 17; i++) { let x = rr(-96, 96), y = -126; const L = rr(150, 250), drift = rr(-.12, .12); g.strokeStyle = 'rgb(140,126,84)'; g.lineWidth = 1.4; g.beginPath(); g.moveTo(x, y); g.lineTo(x + drift * L, y + L); g.stroke(); for (let q = 0; q < L; q += 5.5) { const s = R() < .5 ? -1 : 1; lf(x + drift * q + s * 5, y + q + 5, HP - s * rr(.3, .7), rr(8, 12), 3, 76 - q / L * 22 + rr(-9, 9)); } } });
  /* ground plants stand on the bottom edge of their tiles */
  const blade = (x0, y0, x1, y1, w, c) => { g.fillStyle = c; g.beginPath(); g.moveTo(x0 - w, y0); g.quadraticCurveTo(x0 + (x1 - x0) * .15, y0 + (y1 - y0) * .6, x1, y1); g.quadraticCurveTo(x0 + (x1 - x0) * .3, y0 + (y1 - y0) * .5, x0 + w, y0); g.fill(); };
  tile(4, () => { for (let i = 0; i < 64; i++) { const x = rr(-52, 52), h = rr(80, 238) * (1 - Math.abs(x) / 130); blade(x, 126, x * 1.35 + rr(-64, 64), 126 - h, rr(2.4, 4.4), col(i < 22 ? rr(34, 48) : rr(52, 84))); } });
  tile(5, () => { for (let i = 0; i < 34; i++) { const x = rr(-44, 44), tx = x * 1.5 + rr(-58, 58), ty = 126 - rr(70, 225); blade(x, 126, tx, ty, rr(2, 3.4), col(rr(40, 62))); if (i % 2) for (let j = 0; j < 5; j++) lf(x + (tx - x) * (.3 + j * .15), 126 + (ty - 126) * (.3 + j * .15), R() * TAU, rr(9, 14), rr(4, 6), rr(50, 80)); else for (let j = 0; j < 9; j++) { g.fillStyle = `hsl(${rr(40, 60)},${rr(20, 45)}%,${rr(74, 92)}%)`; g.beginPath(); g.arc(tx + rr(-9, 9), ty + rr(-7, 11), rr(2, 4.2), 0, TAU); g.fill(); } } });
  const bush = (x, y, a, L, w, d) => { const x1 = x + Math.cos(a) * L, y1 = y + Math.sin(a) * L; g.strokeStyle = `hsl(${rr(38, 58)},${rr(10, 20)}%,${rr(54, 84)}%)`; g.lineWidth = w; g.beginPath(); g.moveTo(x, y); g.lineTo(x1, y1); g.stroke(); if (d > 0) { const n = 2 + (R() > .5 ? 1 : 0); for (let i = 0; i < n; i++) bush(x1, y1, a + (R() - .5) * 1.5, L * rr(.55, .8), Math.max(1.4, w * .65), d - 1); } else if (R() > .4) lf(x1, y1, R() * TAU, 7, 4, rr(54, 80)); };
  tile(6, () => { for (let i = 0; i < 7; i++) bush(rr(-15, 15), 126, -HP + (i - 3) * .3 + rr(-.1, .1), rr(62, 88), 4.5, 3); });
  tile(7, () => { for (let i = 0; i < 9; i++) { const a = -HP + (i - 4) * .33, L = rr(170, 230), n = 26; for (let j = 2; j < n; j++) { const t = j / n, bx = Math.cos(a) * L * t * (1 - t * .12), by = 126 + Math.sin(a) * L * t + t * t * 40 * Math.abs(Math.cos(a)), ll = 34 * Math.sin(Math.PI * (t * .9 + .08)); for (const s of [-1, 1]) { const b = a + s * 1.25; g.fillStyle = col(rr(46, 82)); g.beginPath(); g.moveTo(bx - 2.5, by); g.lineTo(bx + 2.5, by); g.lineTo(bx + Math.cos(b) * ll, by + Math.sin(b) * ll); g.fill(); } } } });
  /* flower heads over thin green stems: the heads are pale so the vertex colour paints them */
  tile(13, () => { for (let i = 0; i < 40; i++) { const x = rr(-60, 60); blade(x, 126, x * 1.3 + rr(-40, 40), 126 - rr(50, 150), rr(1.6, 2.6), `hsl(${rr(70, 95)},${rr(18, 30)}%,${rr(26, 40)}%)`); } for (let i = 0; i < 34; i++) { const x = rr(-104, 104), y = 126 - rr(70, 232) * (1 - Math.abs(x) / 210), q = rr(6, 11); for (let j = 0; j < 5; j++) { const a = j / 5 * TAU + R(); g.fillStyle = `hsl(50,${rr(4, 14)}%,${rr(80, 97)}%)`; g.beginPath(); g.ellipse(x + Math.cos(a) * q * .6, y + Math.sin(a) * q * .45, q * .55, q * .42, a, 0, TAU); g.fill(); } g.fillStyle = 'hsl(44,60%,60%)'; g.beginPath(); g.arc(x, y, q * .28, 0, TAU); g.fill(); } });
  /* standing grain */
  tile(14, () => { for (let i = 0; i < 74; i++) { const x = rr(-122, 122), tx = x + rr(-16, 16), h = rr(170, 236); blade(x, 126, tx, 126 - h, rr(1.6, 2.6), `hsl(${rr(44, 56)},${rr(16, 30)}%,${rr(46, 74)}%)`); for (let j = 0; j < 8; j++) lf(tx + (j & 1 ? 3 : -3), 126 - h + j * 4.6, -HP + (j & 1 ? .4 : -.4), 6, 2.6, rr(62, 92)); } });
  return cv;
}
