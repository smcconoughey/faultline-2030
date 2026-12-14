import * as THREE from 'three';
import { U, B, F, COLORS } from './data.js';
import { unitModel } from './models_units.js';
import { bldModel } from './models_bld.js';
import { makeMat, assemble, fowU } from './kit.js';

const r = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }); document.body.appendChild(r.domElement);
r.setSize(innerWidth, innerHeight); r.shadowMap.enabled = true; r.shadowMap.type = THREE.PCFSoftShadowMap; r.toneMapping = THREE.ACESFilmicToneMapping;
const sc = new THREE.Scene(); sc.background = new THREE.Color(0x9fb4c4);
const white = new THREE.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1); white.needsUpdate = true; fowU.fowTex.value = white;
sc.add(new THREE.HemisphereLight(0xd4e6ff, 0x6a5a40, 1.1));
const sun = new THREE.DirectionalLight(0xfff0d2, 2.8); sun.position.set(30, 50, 20); sun.castShadow = true; sun.shadow.mapSize.set(4096, 4096);
Object.assign(sun.shadow.camera, { left: -60, right: 60, top: 60, bottom: -60, near: 1, far: 200 }); sun.shadow.bias = -.0004; sun.shadow.normalBias = .03; sc.add(sun);
const fl = new THREE.Mesh(new THREE.PlaneGeometry(400, 400).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: 0x9a8f78, roughness: 1 })); fl.receiveShadow = true; sc.add(fl);
const pm = new THREE.PMREMGenerator(r), es = new THREE.Scene(); es.background = new THREE.Color(0xbcd0e0);
es.add(new THREE.Mesh(new THREE.SphereGeometry(50, 16, 8), new THREE.MeshBasicMaterial({ color: 0x8a7a60, side: THREE.BackSide }))); sc.environment = pm.fromScene(es, .04).texture;

document.querySelectorAll('.scr,#hud,#load').forEach(e => { e.style.display = 'none'; });
const which = (location.hash.slice(1) || 'units').split(',');
const list = Object.values(which[0] === 'units' ? U : B).filter(d => !which[1] || d.f === which[1] || which[1].split('+').includes(d.id) || (!d.f && which[1] === 'coalition'));
const cols = Math.ceil(Math.sqrt(list.length * 1.6)), sp = which[2] ? +which[2] : 10;
list.forEach((d, i) => {
  const f = F[d.f] || F.coalition, mat = makeMat({ paint: f.paint, team: COLORS[Math.max(0, Object.keys(F).indexOf(d.f))].hex });
  const g = assemble(d.kind === 'bld' ? bldModel(d) : unitModel(d), mat); g.position.set((i % cols - (cols - 1) / 2) * sp, d.fly ? 2.5 : 0, (Math.floor(i / cols) - (Math.ceil(list.length / cols) - 1) / 2) * sp); g.rotation.y = .6;
  const p = g.userData.parts, el = g.userData.meta.elev; if (el && p.barrel) p.barrel.rotation.x = -el;
  if (p.cargo && which[3] !== 'cargo') p.cargo.visible = false;
  let t = 0; g.traverse(o => { if (o.geometry) t += o.geometry.attributes.position.count / 3; }); (window.__tris ||= {})[d.id] = t;
  sc.add(g);
});
const cam = new THREE.PerspectiveCamera(32, innerWidth / innerHeight, 1, 500), D = which[4] ? +which[4] : cols * sp * .75;
const ch = which[5] ? +which[5] : .62; cam.position.set(D * .25, D * ch, D * .95); cam.lookAt(0, 1, 0); r.render(sc, cam); window.__ready = true;
