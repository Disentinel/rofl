// A scene in three dimensions (domains/visual/scene/scene.rofl.md): each layer a lit plane at the height the rules gave it, its nodes on it by rank and
// slot, each a box or the shape `shape` names, stretched up by `node_height`, a side layer upright beside the stack, links as arcs. The mouse turns and tilts it, the wheel zooms. Each node's and layer's label is an
// element with data-mark over the canvas, so a page lights, picks and points panes at it as at any mark; a box follows its label's light.
import { colourOf, unquote, type View } from '../../notebook/draw.ts';
import { backends, scene, type Placed } from '../../notebook/draw-scene.ts';
import { esc, tagsOf, type Picture } from './picture.ts';

const THREE_URL = 'https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js';
const HUES = ['#3E7BFA', '#19A979', '#E8743B', '#945ECF', '#13A4B4', '#D6BB2E', '#ED4A7B', '#6C8893'];
const RANK = 4.2, SLOT = 3, FLOOR = 5.5;
type T = any;
let loading: Promise<T> | undefined;
const three = (doc: Document): Promise<T> => loading ??= new Promise((ok) => {
  const g = globalThis as T;
  if (g.THREE) return ok(g.THREE);
  const s = doc.createElement('script'); s.src = THREE_URL; s.crossOrigin = 'anonymous';
  s.onload = () => ok(g.THREE); s.onerror = () => ok(undefined); setTimeout(() => ok(g.THREE), 15000); doc.head.append(s);
});

const CSS = `.rofl-pic .scene3d { position: relative; height: 520px; overflow: hidden; touch-action: none; cursor: grab; border-radius: 6px;
  background: radial-gradient(ellipse at 50% 30%, #1d2433, #0d1018); }
.rofl-pic .scene3d canvas { display: block; } .rofl-pic .scene3d.drag { cursor: grabbing; }
.rofl-pic .scene3d .sc-label { position: absolute; left: 0; top: 0; font: 600 11.5px ui-monospace, monospace; color: #fff; white-space: nowrap;
  padding: 1px 5px; border-radius: 4px; background: #0009; cursor: pointer; transition: opacity .2s; will-change: transform; }
.rofl-pic .scene3d .sc-layer { position: absolute; left: 0; top: 0; font: 600 12px system-ui, sans-serif; letter-spacing: .04em; text-transform: uppercase;
  color: #cfd6e4; white-space: nowrap; cursor: pointer; opacity: .85; }
.rofl-pic .scene3d .kit-dim { opacity: .25; } .rofl-pic .scene3d .sc-label.kit-lit { outline: 2px solid #ffc53d; }
.rofl-pic .scene3d .hint { position: absolute; right: 10px; bottom: 8px; font: 11px system-ui, sans-serif; color: #8a93a6; pointer-events: none; }`;

export const pictures: Picture[] = [{ kind: 'scene', mount: async (el, v, _h, detail) => {
  const doc = el.ownerDocument;
  if (!doc.getElementById('rofl-scene-css')) { const s = doc.createElement('style'); s.id = 'rofl-scene-css'; s.textContent = CSS; doc.head.append(s); }
  const THREE = await three(doc);
  if (!THREE) { el.innerHTML = `<div class="note">three.js did not load (offline, or its CDN is blocked), so the scene is its text:</div><pre>${esc(backends[0].write(v))}</pre>`; return; }
  const sc = scene(v), name = (m: string) => v.marks[m]?.label ?? unquote(m);
  if (!sc.nodes.length) { el.innerHTML = '<div class="mute" style="padding:8px">no node stands on a layer</div>'; return; }
  el.innerHTML = '<div class="scene3d"><span class="hint">drag to turn · wheel to zoom</span></div>';
  const box = el.querySelector<HTMLElement>('.scene3d')!;

  // where each node stands: x along the flow, z across it, y up; a side layer upright past the end of the flow
  const flat = sc.layers.filter((l) => !l.side), side = sc.layers.filter((l) => l.side);
  const across = new Map<string, number>();
  for (const n of sc.nodes) across.set(`${n.l} ${n.rank}`, Math.max(across.get(`${n.l} ${n.rank}`) ?? 0, n.slot + 1));
  const maxRank = Math.max(...sc.nodes.filter((n) => !side.some((s) => s.l === n.l)).map((n) => n.rank), 0);
  const width = maxRank * RANK, top = Math.max(...flat.map((l) => l.z), 0) * FLOOR, sideX = width / 2 + RANK + 2;
  const depth = Math.max(...[...across.values()], 1) * SLOT;
  const zOf = new Map(sc.layers.map((l) => [l.l, l.z * FLOOR]));
  const pos = (n: Placed) => {
    const z = (n.slot - ((across.get(`${n.l} ${n.rank}`) ?? 1) - 1) / 2) * SLOT;
    return side.some((s) => s.l === n.l) ? new THREE.Vector3(sideX + 0.7, top / 2 + (n.rank - 0.5) * FLOOR * 0.8, z) : new THREE.Vector3(n.rank * RANK - width / 2, zOf.get(n.l)! + 0.55, z);
  };

  const r = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  r.setPixelRatio(Math.min(2, globalThis.devicePixelRatio || 1));
  box.prepend(r.domElement);
  const world = new THREE.Scene(), cam = new THREE.PerspectiveCamera(40, 1, 0.1, 1000);
  world.add(new THREE.AmbientLight(0xffffff, 0.55));
  const sun = new THREE.DirectionalLight(0xffffff, 0.8); sun.position.set(10, 30, 20); world.add(sun);
  const hue = new Map(sc.layers.map((l, i) => [l.l, HUES[i % HUES.length]]));
  const labels: { el: HTMLElement; at: T; mesh?: T }[] = [];
  const label = (cls: string, m: string, at: T, mesh?: T) => {
    const e = doc.createElement('div'); e.className = cls; e.dataset.mark = m; e.textContent = name(m); box.append(e);
    e.addEventListener('click', (ev) => { ev.stopPropagation(); detail(m); });
    labels.push({ el: e, at, mesh });
  };

  for (const l of sc.layers) {
    const c = new THREE.Color(hue.get(l.l)), size = l.side ? [0.2, top + FLOOR, depth + 3] : [width + RANK, 0.2, depth + 3];
    const g = new THREE.BoxGeometry(...size), at = l.side ? new THREE.Vector3(sideX, top / 2, 0) : new THREE.Vector3(0, zOf.get(l.l)!, 0);
    const plane = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ color: c, transparent: true, opacity: 0.16, depthWrite: false }));
    plane.position.copy(at); world.add(plane);
    const edge = new THREE.LineSegments(new THREE.EdgesGeometry(g), new THREE.LineBasicMaterial({ color: c, transparent: true, opacity: 0.7 }));
    edge.position.copy(at); world.add(edge);
    label('sc-layer', l.l, l.side ? new THREE.Vector3(sideX, top + FLOOR / 2 + 0.6, -(depth + 3) / 2) : new THREE.Vector3(-(width + RANK) / 2, zOf.get(l.l)!, -(depth + 3) / 2), plane);
  }
  const fact = (rel: string, m: string) => v.facts.find((f) => f.rel === rel && f.args[0] === m)?.args[1];
  // a node's body by its shape, and its height: `node_height` stretches it upward
  const body = (shape: string, upright: boolean, k: number): [T, number] => {
    if (shape === 'cylinder') return [new THREE.CylinderGeometry(0.95, 0.95, 1.2 * k, 32), 1.2 * k];
    if (shape === 'sphere') return [new THREE.SphereGeometry(0.85, 32, 20).scale(1, k, 1), 1.7 * k];
    if (shape === 'cone') return [new THREE.ConeGeometry(1, 1.7 * k, 32), 1.7 * k];
    if (shape === 'pyramid') return [new THREE.ConeGeometry(1.25, 1.6 * k, 4).rotateY(Math.PI / 4), 1.6 * k];
    if (shape === 'torus') return [new THREE.TorusGeometry(0.75, 0.3, 18, 40).scale(1, k, 1), 2.1 * k];
    return upright ? [new THREE.BoxGeometry(1.1, 1.6 * k, 2.2), 1.6 * k] : [new THREE.BoxGeometry(2.4, 1.1 * k, 1.7), 1.1 * k];
  };
  const at = new Map<string, T>(), meshes: T[] = [];
  for (const n of sc.nodes) {
    const upright = side.some((s) => s.l === n.l), tall = Number(fact('node_height', n.m) ?? 1) || 1;
    const [g, hh] = body(fact('shape', n.m) ?? 'box', upright, tall), p = pos(n);
    if (!upright) p.y += hh / 2 - 0.55;
    const col = colourOf(v, tagsOf(v, n.m)) ?? hue.get(n.l);
    const mesh = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ color: new THREE.Color(col), roughness: 0.45, metalness: 0.1, transparent: true }));
    mesh.position.copy(p); mesh.userData.mark = n.m; world.add(mesh); meshes.push(mesh); at.set(n.m, p);
    label('sc-label', n.m, p.clone().add(new THREE.Vector3(0, hh / 2 + 0.35, 0)), mesh);
  }
  const links: { a: string; b: string; mats: T[] }[] = [];
  for (const [a, b] of sc.links) {
    const p = at.get(a), q = at.get(b);
    if (!p || !q) continue;
    const lift = Math.abs(p.y - q.y) < 0.1 ? 1.6 : 0, up = p.y > q.y ? -1 : 1;
    const c1 = p.clone().add(new THREE.Vector3(0, lift || up * Math.abs(q.y - p.y) * 0.5, 0)), c2 = q.clone().add(new THREE.Vector3(0, lift || -up * Math.abs(q.y - p.y) * 0.5, 0));
    const curve = new THREE.CubicBezierCurve3(p, c1, c2, q);
    const watch = v.facts.some((f) => f.rel === 'link_tagged' && f.args[0] === a && f.args[1] === b);
    const mat = new THREE.MeshStandardMaterial({ color: watch ? 0x8a8f98 : 0xe8ecf4, transparent: true, opacity: watch ? 0.55 : 0.9 });
    world.add(new THREE.Mesh(new THREE.TubeGeometry(curve, 32, watch ? 0.04 : 0.07, 6, false), mat));
    const head = new THREE.Mesh(new THREE.ConeGeometry(0.22, 0.6, 12), mat);
    const t = 0.86, tip = curve.getPoint(t), dir = curve.getTangent(t);
    head.position.copy(tip); head.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), dir); world.add(head);
    links.push({ a, b, mats: [mat] });
  }

  // the camera on a sphere about the middle of the stack
  const target = new THREE.Vector3(side.length ? RANK : 0, top / 2, 0);
  let theta = -0.75, phi = 1.05, radius = Math.max(width, top, depth) * 1.6 + 20, moved = 0;
  const place = () => { cam.position.set(target.x + radius * Math.sin(phi) * Math.sin(theta), target.y + radius * Math.cos(phi), target.z + radius * Math.sin(phi) * Math.cos(theta)); cam.lookAt(target); };
  let drag: { x: number; y: number } | undefined;
  box.addEventListener('pointerdown', (e) => { drag = { x: e.clientX, y: e.clientY }; moved = 0; box.setPointerCapture(e.pointerId); box.classList.add('drag'); });
  box.addEventListener('pointermove', (e) => {
    if (!drag) return;
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y; drag = { x: e.clientX, y: e.clientY }; moved += Math.abs(dx) + Math.abs(dy);
    theta -= dx * 0.008; phi = Math.min(Math.PI / 2 - 0.05, Math.max(0.15, phi - dy * 0.008));
  });
  box.addEventListener('pointerup', (e) => {
    box.classList.remove('drag'); drag = undefined;
    if (moved > 4) return;
    const rect = box.getBoundingClientRect(), ray = new THREE.Raycaster();
    ray.setFromCamera(new THREE.Vector2(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1), cam);
    const hit = ray.intersectObjects(meshes)[0];
    if (hit) detail(hit.object.userData.mark);
  });
  box.addEventListener('wheel', (e) => { e.preventDefault(); radius = Math.min(400, Math.max(8, radius * (1 + Math.sign(e.deltaY) * 0.1))); }, { passive: false });

  const dimOf = (m: string) => labels.find((l) => l.el.dataset.mark === m)?.el.classList.contains('kit-dim');
  const frame = () => {
    if (!box.isConnected) return;
    const w = box.clientWidth, h = box.clientHeight;
    if (r.domElement.width !== Math.round(w * r.getPixelRatio())) { r.setSize(w, h); cam.aspect = w / h; cam.updateProjectionMatrix(); }
    place();
    for (const l of labels) {
      const p = l.at.clone().project(cam), behind = p.z > 1;
      l.el.style.transform = `translate(${((p.x + 1) / 2) * w}px, ${((1 - p.y) / 2) * h}px) translate(-50%, -100%)`;
      l.el.style.visibility = behind ? 'hidden' : '';
      if (l.mesh && l.el.classList.contains('sc-label')) {
        const lit = l.el.classList.contains('kit-lit'), dim = l.el.classList.contains('kit-dim');
        l.mesh.material.opacity = dim ? 0.18 : 1; l.mesh.material.emissive.setHex(lit ? 0x553300 : 0); l.mesh.scale.setScalar(lit ? 1.12 : 1);
      }
    }
    for (const k of links) for (const m of k.mats) m.opacity = dimOf(k.a) || dimOf(k.b) ? 0.08 : m.color.getHex() === 0x8a8f98 ? 0.55 : 0.9;
    r.render(world, cam);
    globalThis.requestAnimationFrame(frame);
  };
  frame();
} }];
