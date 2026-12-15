import * as THREE from 'three';
import MEANS from '../tex/manifest.json';

/* Photo-scanned PBR sets live in tex/ as <id>_a.jpg (albedo) and <id>_n.jpg (normal xy + roughness).
   They are stacked into two array textures so a shader can blend any number of layers through two samplers.
   Until the images arrive (or if they cannot load, e.g. from file://) each layer is its mean colour. */
const imgCache = new Map();
const srcOf = k => (window.__TEX && window.__TEX[k]) || 'tex/' + k + '.jpg';
function image(k) {
  let p = imgCache.get(k);
  if (!p) { p = new Promise((res, rej) => { const im = new Image(); im.onload = () => res(im); im.onerror = rej; im.src = srcOf(k); }); imgCache.set(k, p); }
  return p;
}
/* once a big data texture is on the GPU its pixel array is dead weight in the JS heap (tens of MB for the terrain stacks): let it go after the first upload */
export const dropAfterUpload = t => { t.onUpdate = () => { const { width, height, depth } = t.image; t.image = { width, height, depth, data: null }; t.onUpdate = null; }; return t; };
export const meanOf = id => { const m = MEANS[id] || [.5, .5, .5]; return new THREE.Color().setRGB(m[0], m[1], m[2], THREE.SRGBColorSpace); };

export function layerStack(renderer, ids, size = 1024) {
  const n = ids.length, flat = (fill) => { const d = new Uint8Array(4 * n); for (let i = 0; i < n; i++) d.set(fill(i), i * 4); return d; };
  const mk = (data, s, srgb) => {
    const t = new THREE.DataArrayTexture(data, s, s, n); t.format = THREE.RGBAFormat; t.type = THREE.UnsignedByteType;
    t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true;
    t.anisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy()); if (srgb) t.colorSpace = THREE.SRGBColorSpace; t.needsUpdate = true; return t;
  };
  const out = {
    a: mk(flat(i => { const m = MEANS[ids[i]] || [.5, .5, .5]; return [m[0] * 255, m[1] * 255, m[2] * 255, 255]; }), 1, true),
    n: mk(flat(() => [128, 128, 215, 255]), 1, false), loaded: false,
    dispose() { out.dead = true; out.a.dispose(); out.n.dispose(); },
  };
  out.ready = Promise.all(ids.flatMap(id => [image(id + '_a'), image(id + '_n')])).then(ims => {
    const cv = document.createElement('canvas'); cv.width = cv.height = size; const g = cv.getContext('2d', { willReadFrequently: true });
    const A = new Uint8Array(size * size * 4 * n), Nn = new Uint8Array(size * size * 4 * n);
    ims.forEach((im, i) => { g.drawImage(im, 0, 0, size, size); (i % 2 ? Nn : A).set(g.getImageData(0, 0, size, size).data, (i >> 1) * size * size * 4); });
    const a = dropAfterUpload(mk(A, size, true)), nn = dropAfterUpload(mk(Nn, size, false)); out.a.dispose(); out.n.dispose(); out.a = a; out.n = nn; out.loaded = true;
    if (out.dead) { a.dispose(); nn.dispose(); } return out;
  });
  return out;
}

/* single repeating maps for models and props */
const mapCache = new Map();
export function pbrMaps(renderer, id) {
  let m = mapCache.get(id); if (m) return m;
  const L = new THREE.TextureLoader(), set = (t, srgb) => { t.wrapS = t.wrapT = THREE.RepeatWrapping; t.anisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy()); if (srgb) t.colorSpace = THREE.SRGBColorSpace; return t; };
  let got = 0; const ok = () => { if (++got === 2) m.on.value = 1; };
  m = { on: { value: 0 }, mean: meanOf(id) }; m.a = set(L.load(srcOf(id + '_a'), ok), true); m.n = set(L.load(srcOf(id + '_n'), ok), false); mapCache.set(id, m); return m;
}
