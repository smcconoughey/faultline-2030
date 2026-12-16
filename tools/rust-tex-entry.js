// Browser entry for tools/export-rust-assets.mjs: paints the canvas textures
// (skin atlas, leaf cards, building surfaces) and hands their raw pixels back.
import { skinCanvas } from '../src/skins.js';
import { leafTex } from '../src/kit.js';
import { surfMaps } from '../src/surfaces.js';
const b64 = u8 => { let s = ''; for (let i = 0; i < u8.length; i += 0x8000) s += String.fromCharCode.apply(null, u8.subarray(i, i + 0x8000)); return btoa(s); };
const raw = cv => cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data;
window.dump = () => {
  const skin = skinCanvas(), leaf = leafTex().image, s = surfMaps();
  return {
    skin: { w: skin.width, h: skin.height, d: b64(new Uint8Array(raw(skin).buffer)) },
    leaf: { w: leaf.width, h: leaf.height, d: b64(new Uint8Array(raw(leaf).buffer)) },
    surf: { size: s.size, layers: s.layers, a: b64(s.raw), n: b64(s.n.image.data || new Uint8Array(0)) },
  };
};
