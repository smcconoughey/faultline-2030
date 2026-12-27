/* National flags at their official proportions, painted on the skin atlas, 256×128 each.
   Greens stay under the reds because pure green and magenta mean something else on that sheet. */
export const FLAGS = { usa: [0, 1.9], uk: [1, 2], china: [2, 1.5], russia: [3, 1.5], korea: [4, 2], ashfall: [5, 1.6], rn: [6, 2], vmf: [7, 1.5], team: [8, 1.5] };
const W = 256, H = 128;
/* corner of a flag on the 2048 sheet; the plain team flag sits under the civilian cloth */
export const flagAt = n => { const i = FLAGS[n][0]; return i < 8 ? [1536 + (i & 1) * W, 1536 + (i >> 1) * H] : [1024 + (i - 8) * W, 1896]; };

const star = (g, x, y, r, a = 0, k = .382) => { g.beginPath(); for (let i = 0; i < 10; i++) { const q = a + i * Math.PI / 5, s = i & 1 ? r * k : r; g.lineTo(x + Math.sin(q) * s, y - Math.cos(q) * s); } g.closePath(); g.fill(); };
const seg = (g, col, w, pts) => { g.strokeStyle = col; g.lineWidth = w; g.lineCap = 'butt'; g.beginPath(); g.moveTo(pts[0], pts[1]); g.lineTo(pts[2], pts[3]); g.stroke(); };
const poly = (g, pts) => { g.moveTo(pts[0], pts[1]); for (let i = 2; i < pts.length; i += 2) g.lineTo(pts[i], pts[i + 1]); g.closePath(); };

const RED_UK = '#c82230', BLUE_UK = '#0c2a69', WHITE = '#f4f3ee';
/* 60 × 30, the red saltire counterchanged */
function union(g) {
  g.save(); g.beginPath(); g.rect(0, 0, 60, 30); g.clip(); g.fillStyle = BLUE_UK; g.fillRect(0, 0, 60, 30);
  seg(g, WHITE, 6, [0, 0, 60, 30]); seg(g, WHITE, 6, [60, 0, 0, 30]);
  g.save(); g.beginPath(); poly(g, [30, 15, 60, 15, 60, 30]); poly(g, [30, 15, 30, 30, 0, 30]); poly(g, [30, 15, 0, 15, 0, 0]); poly(g, [30, 15, 30, 0, 60, 0]); g.clip(); seg(g, RED_UK, 4, [0, 0, 60, 30]); seg(g, RED_UK, 4, [60, 0, 0, 30]); g.restore();
  g.fillStyle = WHITE; g.fillRect(25, 0, 10, 30); g.fillRect(0, 10, 60, 10); g.fillStyle = RED_UK; g.fillRect(27, 0, 6, 30); g.fillRect(0, 12, 60, 6); g.restore();
}
/* each drawn in its own units: [width, height, painter] */
const DRAW = {
  usa: [190, 100, g => {
    for (let i = 0; i < 13; i++) { g.fillStyle = i & 1 ? WHITE : '#b0283a'; g.fillRect(0, i * 100 / 13, 190, 100 / 13 + .2); }
    g.fillStyle = '#1b2f63'; g.fillRect(0, 0, 76, 700 / 13); g.fillStyle = WHITE;
    for (let r = 0; r < 9; r++) for (let c = 0; c < (r & 1 ? 5 : 6); c++) star(g, 6.3 + (r & 1 ? 6.3 : 0) + c * 12.6, 5.4 * (r + 1), 3.3);
  }],
  uk: [60, 30, union],
  china: [30, 20, g => {
    g.fillStyle = '#d5242a'; g.fillRect(0, 0, 30, 20); g.fillStyle = '#f7dc1e'; star(g, 5, 5, 3);
    for (const [x, y] of [[10, 2], [12, 4], [12, 7], [10, 9]]) star(g, x, y, 1, Math.atan2(5 - x, y - 5));
  }],
  russia: [30, 20, g => { ['#f4f3ee', '#1c479c', '#cc3529'].forEach((c, i) => { g.fillStyle = c; g.fillRect(0, i * 20 / 3, 30, 6.75); }); }],
  korea: [36, 18, g => {
    g.fillStyle = WHITE; g.fillRect(0, 0, 36, 18); g.fillStyle = '#1f509a'; g.fillRect(0, 0, 36, 3); g.fillRect(0, 15, 36, 3); g.fillStyle = '#d42b30'; g.fillRect(0, 3.5, 36, 11);
    g.fillStyle = WHITE; g.beginPath(); g.arc(12, 9, 4, 0, 6.2832); g.fill(); g.fillStyle = '#d42b30'; star(g, 12, 9, 4);
  }],
  /* the Ashfall Front's own colours: an ember sun over a burnt shore */
  ashfall: [32, 20, g => {
    g.fillStyle = '#2b2826'; g.fillRect(0, 0, 32, 20); g.fillStyle = '#d98a2b';
    for (let i = 0; i < 9; i++) { const a = Math.PI + (i + .5) * Math.PI / 9, q = .075; g.beginPath(); poly(g, [16 + Math.cos(a - q) * 6.4, 14 + Math.sin(a - q) * 6.4, 16 + Math.cos(a - q * .5) * 11, 14 + Math.sin(a - q * .5) * 11, 16 + Math.cos(a + q * .5) * 11, 14 + Math.sin(a + q * .5) * 11, 16 + Math.cos(a + q) * 6.4, 14 + Math.sin(a + q) * 6.4]); g.fill(); }
    g.beginPath(); g.arc(16, 14, 5.2, Math.PI, 0); g.fill(); g.fillStyle = '#d8c79a'; g.fillRect(0, 14, 32, 1.2); g.fillStyle = '#7d2f20'; g.fillRect(0, 15.2, 32, 4.8);
  }],
  rn: [60, 30, g => { g.fillStyle = WHITE; g.fillRect(0, 0, 60, 30); g.save(); g.scale(.46, .46); union(g); g.restore(); g.fillStyle = RED_UK; g.fillRect(28, 0, 4, 30); g.fillRect(0, 13, 60, 4); }],
  vmf: [30, 20, g => { g.fillStyle = WHITE; g.fillRect(0, 0, 30, 20); seg(g, '#1c4a9c', 2.4, [0, 0, 30, 20]); seg(g, '#1c4a9c', 2.4, [30, 0, 0, 20]); }],
  team: [30, 20, g => { g.fillStyle = '#ff00ff'; g.fillRect(0, 0, 30, 20); }],
};
export function paintFlags(g) {
  for (const k in FLAGS) {
    const [w, h, fn] = DRAW[k]; g.save(); g.translate(...flagAt(k)); g.beginPath(); g.rect(0, 0, W, H); g.clip(); g.scale(W / w, H / h); fn(g); g.restore();
  }
}
