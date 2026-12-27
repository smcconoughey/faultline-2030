import * as THREE from 'three';
import { U, B, F, COLORS } from './data.js';
import { unitModel } from './models_units.js';
import { bldModel } from './models_bld.js';
import { civModel, pileModel, treeGeo, rockGeo, chuteModel, planeModel } from './models_world.js';
import { makeMat, assemble, fowU } from './kit.js';
import { skinCanvas } from './skins.js';
import { surfCanvas, SURF } from './surfaces.js';
import { skyEnv } from './sky.js';
import { shipModel } from './units/naval.js';
import { navalYardModel } from './units/ports.js';
import NAVAL from '../rust/data/naval.json';
import AIRSHIPS from '../rust/data/airships.json';
import { airshipModel } from './units/airships.js';
import { personModel } from './units/people.js';
import { powersModel } from './units/powers_models.js';
import { birdModel, BIRDKINDS } from './units/wildlife.js';
import { EffectComposer } from 'three/addons/postprocessing/EffectComposer.js';
import { RenderPass } from 'three/addons/postprocessing/RenderPass.js';
import { OutputPass } from 'three/addons/postprocessing/OutputPass.js';
import { GTAOPass } from 'three/addons/postprocessing/GTAOPass.js';

const r = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }); document.body.appendChild(r.domElement);
r.setSize(innerWidth, innerHeight); r.shadowMap.enabled = true; r.shadowMap.type = THREE.PCFSoftShadowMap; r.toneMapping = THREE.ACESFilmicToneMapping;
const sc = new THREE.Scene(); sc.background = new THREE.Color(0x9fb4c4);
const white = new THREE.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1); white.needsUpdate = true; fowU.fowTex.value = white;
sc.add(new THREE.HemisphereLight(0xd4e6ff, 0x6a5a40, 1.1));
const sun = new THREE.DirectionalLight(0xfff0d2, 2.8); sun.position.set(30, 50, 20); sun.castShadow = true; sun.shadow.mapSize.set(4096, 4096);
Object.assign(sun.shadow.camera, { left: -60, right: 60, top: 60, bottom: -60, near: 1, far: 200 }); sun.shadow.bias = -.0004; sun.shadow.normalBias = .03; sc.add(sun);
const gt = new THREE.CanvasTexture(surfCanvas('concrete')); gt.wrapS = gt.wrapT = THREE.RepeatWrapping; gt.repeat.set(30, 30); gt.colorSpace = THREE.SRGBColorSpace; gt.anisotropy = 8;
const fl = new THREE.Mesh(new THREE.PlaneGeometry(400, 400).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: 0xc9bb9c, map: gt, roughness: .95 })); fl.receiveShadow = true; sc.add(fl);
if (location.hash.startsWith('#ships')) { fl.material = new THREE.MeshStandardMaterial({ color: 0x1f5f7a, roughness: .25, metalness: .1 }); }
sc.environment = skyEnv(r, { sun: sun.position });

document.querySelectorAll('.scr,#hud,#load').forEach(e => { e.style.display = 'none'; });
const which = (location.hash.slice(1) || 'units').split(',');
if (which[0] === 'skin') { const c = skinCanvas(); c.style.cssText = 'position:fixed;left:0;top:0;z-index:99;height:100vh'; document.body.appendChild(c); }
if (which[0] === 'surf') Object.keys(SURF).forEach((n, i) => { const c = surfCanvas(n); c.style.cssText = `position:fixed;left:${(i % 4) * 25}vw;top:${(i / 4 | 0) * 33.3}vh;z-index:99;width:25vw;height:33.3vh`; document.body.appendChild(c); });
const CIV = ['house', 'house2', 'shop', 'apt', 'warehouse', 'tower', 'station', 'silo', 'ruin'], TREE = ['oak', 'pine', 'snowpine', 'birch', 'palm', 'scrub', 'dead', 'jungle'];
const wm = makeMat({}), tm = makeMat({ wind: true });
const extra = which[0] === 'civ' ? (which[1] && which[1] !== 'x' ? which[1].split('+') : CIV).flatMap(t => (t === 'pile' ? [{ id: 'pile', kind: 'x', mk: () => assemble(pileModel(), wm) }] : [0, 1].map(v => { const big = ['apt', 'warehouse', 'station', 'ruin'].includes(t); return { id: t + v, kind: 'x', mk: () => assemble(civModel(which[6] || 'town', t, big ? 12 : 8, big ? 10 : 7, v + (which[7] ? 2 : 0), false), wm) }; })))
  : which[0] === 'trees' ? (which[1] && which[1] !== 'x' ? which[1].split('+') : TREE).map(t => ({ id: t, kind: 'x', mk: () => { const g = new THREE.Group(), m = new THREE.InstancedMesh(/^rock/.test(t) ? rockGeo(+t.slice(4)) : treeGeo(t), /^rock/.test(t) ? wm : tm, 1); m.setMatrixAt(0, new THREE.Matrix4()); m.castShadow = m.receiveShadow = true; g.add(m); g.userData = { parts: {}, meta: {} }; return g; } }))
  : which[0] === 'ships' ? Object.entries(NAVAL.units).filter(([id]) => !which[1] || which[1] === 'x' || which[1].split('+').includes(id) || which[1] === NAVAL.units[id].f).map(([id, d]) => ({ id, f: d.f, kind: 'x', mk: m => assemble(shipModel({ ...d, id }), m) }))
    .concat(which[1] === 'yards' ? Object.keys(NAVAL.names).filter(f => !which[7] || which[7] === f).map(f => ({ id: f + '_navalyard', f, kind: 'x', mk: m => assemble(navalYardModel({ id: f + '_navalyard', f, size: NAVAL.building.size }), m) })) : [])
  : which[0] === 'airships' ? Object.entries(AIRSHIPS.units).filter(([id]) => !which[1] || which[1] === 'x' || which[1].split('+').includes(id)).map(([id, d]) => ({ id, f: d.f, kind: 'x', mk: m => assemble(airshipModel({ ...d, id }), m) }))
  : which[0] === 'people' ? which[1].split('+').map(id => id.startsWith('pw:') ? { id, f: which[7] || 'coalition', kind: 'x', mk: m => assemble(powersModel(id.slice(3)), m) } : U[id] || B[id] || (NAVAL.units[id] ? { id, f: NAVAL.units[id].f, kind: 'x', mk: m => assemble(shipModel({ id, ...NAVAL.units[id] }), m) } : NAVAL.names[id] ? { id, f: id, kind: 'x', mk: m => assemble(navalYardModel({ id: id + '_navalyard', f: id }), m) } : BIRDKINDS.includes(id) ? { id, kind: 'x', mk: () => assemble(birdModel(id), wm) } : { id, kind: 'x', mk: () => assemble(personModel(+id), wm) }))
  : which[0] === 'misc' ? [{ id: 'chute', kind: 'x', mk: () => assemble(chuteModel(), wm) }, { id: 'bomber', kind: 'x', mk: () => assemble(planeModel('bomber'), wm) }, { id: 'cargo', kind: 'x', mk: () => assemble(planeModel('cargo'), wm) }] : null;
const list = extra || Object.values(which[0] === 'units' ? U : B).filter(d => !which[1] || d.f === which[1] || which[1].split('+').includes(d.id) || (!d.f && which[1] === 'coalition'));
const PPL = which[0] === 'people', cols = PPL ? list.length : which[0] === 'blds' && which[6] ? +which[6] : Math.ceil(Math.sqrt(list.length * 1.6)), sp = which[2] ? +which[2] : 10;
list.forEach((d, i) => {
  const f = F[d.f] || F.coalition, mat = makeMat({ paint: f.paint, pat: f.pat, team: COLORS[Math.max(0, Object.keys(F).indexOf(d.f))].hex });
  const g = d.kind === 'x' ? d.mk(mat) : assemble(d.kind === 'bld' ? bldModel(d) : unitModel(d), mat); g.position.set((i % cols - (cols - 1) / 2) * sp, d.fly ? 2.5 : 0, (Math.floor(i / cols) - (Math.ceil(list.length / cols) - 1) / 2) * sp); g.rotation.y = PPL ? +(which[5] ?? .5) : +(which[7] || .6);
  if (which[0] === 'ships' || which[0] === 'airships') { g.rotation.y = which[6] ? +which[6] : 2.2; if (list.length === 1) g.position.set(0, 0, 0); if (which[0] === 'airships') g.position.y = 9; }
  const p = g.userData.parts, el = g.userData.meta.elev; if (el && p.barrel) p.barrel.rotation.x = -el;
  if (p.cargo && which[3] !== 'cargo') p.cargo.visible = false;
  let t = 0; g.traverse(o => { if (o.geometry) t += o.geometry.attributes.position.count / 3; }); (window.__tris ||= {})[d.id] = t;
  sc.add(g);
});
const cam = new THREE.PerspectiveCamera(32, innerWidth / innerHeight, 1, 500), D = which[4] ? +which[4] : cols * sp * .75;
const ch = which[5] ? +which[5] : .62; cam.position.set(D * .25, D * ch, D * .95); const AY = which[0] === 'airships' ? 9 : which[0] === 'blds' ? +(which[8] || 0) : 0; cam.position.y += AY; cam.lookAt(0, 1 + AY, 0); if (PPL) { const [d, h] = [+(which[3] || 6), +(which[4] || 1.5)]; cam.fov = 20; cam.near = .2; cam.position.set(0, h, d); cam.lookAt(0, +(which[6] || .95), 0); cam.updateProjectionMatrix(); Object.assign(sun.shadow.camera, { left: -8, right: 8, top: 8, bottom: -8 }); sun.shadow.camera.updateProjectionMatrix(); sun.position.set(18, 40, 34); } const comp = new EffectComposer(r, new THREE.WebGLRenderTarget(innerWidth, innerHeight, { type: THREE.HalfFloatType, samples: 4 })); comp.addPass(new RenderPass(sc, cam));
const ao = new GTAOPass(sc, cam, innerWidth, innerHeight); ao.blendIntensity = .9; ao.updateGtaoMaterial({ radius: PPL ? .3 : 2.4, distanceExponent: 1.3, thickness: PPL ? .3 : 1.2, scale: 1.25, samples: 12 }); ao.updatePdMaterial({ lumaPhi: 10, depthPhi: 2, normalPhi: 3, radius: 6, rings: 2, samples: 12 });
comp.addPass(ao); comp.addPass(new OutputPass()); comp.render(); window.__ready = true;
