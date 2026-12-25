/* The buildings of Falkenjoch: the walled town on the plateau and a village in each valley. Each lot is
   { x, z, rot, type, w, d } in map metres; its front looks along (-sin rot, cos rot). */
export const SIZE = { church: [10, 19], chalet: [9, 10], timber: [8, 10], gable: [8, 9], rathaus: [16, 12], keep: [17, 17], barn: [9, 13] };
const P = (x, y) => [(x - 256) * 1.5, (y - 256) * 1.5];
let seed = 1959;
const rng = () => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return (seed >>> 8) / 0x7fffff; };
const LOTS = [], KEEP = [];
const free = (x, z, r) => LOTS.every(l => Math.hypot(l.x - x, l.z - z) > (Math.max(l.w, l.d) + r) / 2 + 1.2) && KEEP.every(k => Math.hypot(k[0] - x, k[1] - z) > k[2] + r / 2);
const put = (type, x, z, rot) => { const [w, d] = SIZE[type]; LOTS.push({ x: Math.round(x * 10) / 10, z: Math.round(z * 10) / 10, rot, type, w, d }); };
/* one building by hand, looking at a point of the sketch */
const face = (type, px, py, qx, qy) => { const [x, z] = P(px, py), [a, b] = P(qx, qy); put(type, x, z, Math.atan2(-(a - x), b - z)); };
/* ground to leave open: sites, supplies, ramps */
const open = (r, ...l) => { for (const p of l) KEEP.push([...P(...p), r]); };
/* houses down both sides of a street */
function street(pts, half, mix, fill) {
  for (let i = 1; i < pts.length; i++) {
    const [a, b] = [P(...pts[i - 1]), P(...pts[i])], l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0]) / l, v = (b[1] - a[1]) / l;
    for (const side of [-1, 1]) for (let s = 6; s < l - 5;) {
      const type = mix[Math.floor(rng() * mix.length) % mix.length], [w, d] = SIZE[type], back = half + 2.6 + d / 2 + rng() * 1.2;
      const x = a[0] + u * (s + w / 2) - v * side * back, z = a[1] + v * (s + w / 2) + u * side * back;
      if (rng() < fill && free(x, z, Math.max(w, d) * .84)) { put(type, x, z, Math.atan2(v * -side, -u * side) + Math.PI + (rng() - .5) * .06 + (0)); s += w + 1.6 + rng() * 2; } else s += 4;
    }
  }
}
/* a village: the church in the middle, farmhouses and barns scattered round it */
function village(px, py, n, rot) {
  const [x, z] = P(px, py); put('church', x, z, rot);
  for (let k = 0, m = 0; k < 90 && m < n; k++) {
    const a = rng() * Math.PI * 2, r = 15 + rng() * 15, hx = x + Math.cos(a) * r, hz = z + Math.sin(a) * r * .85, type = ['chalet', 'chalet', 'chalet', 'barn', 'timber'][Math.floor(rng() * 5) % 5];
    if (!free(hx, hz, 13)) continue;
    put(type, hx, hz, Math.atan2(hx - x, z - hz) + (rng() - .5) * .5); m++;
  }
}
open(16, [216, 206], [246, 262], [246, 293], [288, 204], [182, 244], [142, 176], [188, 268]);
open(10, [178, 186], [232, 188], [206, 258], [256, 254], [274, 238], [238, 284], [160, 212], [252, 208], [206, 288], [132, 170]);
open(13, [263, 226], [222, 277]);
/* market square: the town hall and the church look on to it, the castle stands at the tip of the spur */
open(9, [214, 224], [221, 231]);
face('rathaus', 229, 236, 218, 228); face('church', 201, 231, 214, 226); face('keep', 287, 284, 262, 262);
const TOWN = ['timber', 'gable', 'gable', 'timber', 'timber', 'chalet'];
street([[214, 224], [240, 226], [263, 226]], 3, TOWN, .95); street([[196, 206], [214, 224]], 3, TOWN, .95); street([[214, 224], [218, 250], [222, 277]], 3, TOWN, .95);
street([[240, 226], [262, 206], [276, 200]], 2.4, TOWN, .85); street([[218, 250], [250, 272], [272, 283]], 2.4, TOWN, .85); street([[218, 250], [190, 256], [176, 262]], 2.4, TOWN, .85); street([[162, 178], [196, 206]], 3, TOWN, .75);
street([[178, 178], [190, 178], [238, 188], [262, 206]], 2.2, TOWN, .85); street([[238, 188], [240, 226], [238, 252]], 2.2, TOWN, .85); street([[196, 206], [184, 226], [190, 256]], 2.2, TOWN, .85);
/* mountain farms by the airfield */
street([[92, 122], [94, 84]], 3.5, ['chalet', 'barn', 'chalet'], .5); street([[92, 122], [70, 118]], 3, ['chalet', 'barn'], .6);
village(242, 58, 7, 2.6); village(382, 198, 7, .4); village(444, 266, 6, -1.2); village(402, 470, 7, 3.0); village(276, 432, 6, 1.9); village(182, 456, 6, 3.4); village(100, 284, 7, 1.2); village(48, 336, 6, 2.2); village(294, 334, 2, .3);
export { LOTS };
