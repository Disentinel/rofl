// A land in three dimensions (domains/cs/hci/visual/terrain/terrain.rofl.md): the heights the rules gave each cell as one lit surface, tinted from the sea
// floor to the snow, the sea a plane at zero, rivers as tubes down their cells, places as pins and routes as lines over the ground. The mouse turns
// it (three.ts). Each place, peak and route has a label with data-mark over the canvas, so tours light and point at it as at any mark.
import { colourOf, unquote } from '../../notebook/draw.ts';
import { backends, terrain } from '../../notebook/draw-terrain.ts';
import { esc, tagsOf, type Picture } from './picture.ts';
import { orbit, three } from './three.ts';

type T = any;
const K = 3; // vertices per cell along each side
const TINT: [number, string][] = [[0, '#d8c98f'], [0.04, '#8fbf6a'], [0.25, '#4f8f3e'], [0.5, '#8b8452'], [0.7, '#7c6b5c'], [0.84, '#a9a6a3'], [0.9, '#f4f6f8']];

const CSS = `.rofl-pic .terrain3d { position: relative; height: 540px; overflow: hidden; touch-action: none; cursor: grab; border-radius: 6px;
  background: linear-gradient(#0e1726, #24384f); }
.rofl-pic .terrain3d canvas { display: block; } .rofl-pic .terrain3d.drag { cursor: grabbing; }
.rofl-pic .terrain3d .tr-label { position: absolute; left: 0; top: 0; font: 600 11.5px system-ui, sans-serif; color: #fff; white-space: nowrap;
  padding: 1px 6px; border-radius: 4px; background: #0009; cursor: pointer; transition: opacity .2s; will-change: transform; }
.rofl-pic .terrain3d .tr-label.summit { background: none; color: #f4f6f8; text-shadow: 0 1px 3px #000; font-weight: 500; }
.rofl-pic .terrain3d .tr-label.route { background: #ffd23fcc; color: #222; }
.rofl-pic .terrain3d .kit-dim { opacity: .3; } .rofl-pic .terrain3d .tr-label.kit-lit { outline: 2px solid #ffc53d; }
.rofl-pic .terrain3d .hint { position: absolute; right: 10px; bottom: 8px; font: 11px system-ui, sans-serif; color: #9aa4b6; pointer-events: none; }`;

export const pictures: Picture[] = [{ kind: 'terrain', mount: async (el, v, _h, detail) => {
  const doc = el.ownerDocument;
  if (!doc.getElementById('rofl-terrain-css')) { const s = doc.createElement('style'); s.id = 'rofl-terrain-css'; s.textContent = CSS; doc.head.append(s); }
  const THREE = await three(doc);
  if (!THREE) { el.innerHTML = `<div class="note">three.js did not load (offline, or its CDN is blocked), so the land is its text:</div><pre>${esc(backends[0].write(v))}</pre>`; return; }
  const t = terrain(v), name = (m: string) => v.marks[m]?.label ?? unquote(m);
  if (!t) { el.innerHTML = '<div class="mute" style="padding:8px">no land: nothing says how wide it is</div>'; return; }
  el.innerHTML = '<div class="terrain3d"><span class="hint">drag to turn · wheel to zoom</span></div>';
  const box = el.querySelector<HTMLElement>('.terrain3d')!;
  const { w, d } = t, top = Math.max(...t.height, 1), up = (0.2 * Math.max(w, d)) / top;
  const h = (x: number, y: number) => { // the height at a point between cells, bilinear
    const cx = Math.max(0, Math.min(w - 1, x)), cy = Math.max(0, Math.min(d - 1, y)), x0 = Math.floor(cx), y0 = Math.floor(cy), x1 = Math.min(w - 1, x0 + 1), y1 = Math.min(d - 1, y0 + 1);
    const fx = cx - x0, fy = cy - y0, H = (i: number, j: number) => t.height[j * w + i];
    return (H(x0, y0) * (1 - fx) + H(x1, y0) * fx) * (1 - fy) + (H(x0, y1) * (1 - fx) + H(x1, y1) * fx) * fy;
  };
  const at = (x: number, y: number, lift = 0) => new THREE.Vector3(x - (w - 1) / 2, Math.max(h(x, y), 0) * up + lift, y - (d - 1) / 2);

  const r = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  r.setPixelRatio(Math.min(2, globalThis.devicePixelRatio || 1));
  box.prepend(r.domElement);
  const world = new THREE.Scene(), cam = new THREE.PerspectiveCamera(38, 1, 0.1, 2000);
  world.add(new THREE.HemisphereLight(0xdfe9ff, 0x2a2018, 0.55));
  const sun = new THREE.DirectionalLight(0xfff3dd, 1.0); sun.position.set(-w, top * up * 3, -d * 0.6); world.add(sun);

  // the ground: one surface, K vertices a cell, tinted by height
  const nx = (w - 1) * K + 1, nz = (d - 1) * K + 1, g = new THREE.PlaneGeometry(w - 1, d - 1, nx - 1, nz - 1).rotateX(-Math.PI / 2);
  const pos = g.attributes.position, cols = new Float32Array(pos.count * 3), c = new THREE.Color(), lo = new THREE.Color(), hi = new THREE.Color();
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i) + (w - 1) / 2, y = pos.getZ(i) + (d - 1) / 2, m = h(x, y);
    pos.setY(i, m * up);
    if (m < 0) c.set('#1d3c5a').lerp(lo.set('#3c7aa6'), Math.max(0, 1 + m / 100));
    else { const f = m / top, k = TINT.findIndex(([s]) => s > f); const [a, b] = k < 0 ? [TINT.at(-1)!, TINT.at(-1)!] : k === 0 ? [TINT[0], TINT[0]] : [TINT[k - 1], TINT[k]];
      c.set(a[1]).lerp(hi.set(b[1]), b[0] > a[0] ? (f - a[0]) / (b[0] - a[0]) : 0); }
    cols.set([c.r, c.g, c.b], i * 3);
  }
  g.setAttribute('color', new THREE.BufferAttribute(cols, 3)); g.computeVertexNormals();
  world.add(new THREE.Mesh(g, new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95 })));
  const sea = new THREE.Mesh(new THREE.PlaneGeometry(w - 1, d - 1).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: 0x2b6c9e, transparent: true, opacity: 0.55, roughness: 0.3, metalness: 0.2 }));
  sea.position.y = 0.01; world.add(sea);

  // rivers: their cells from the highest down, a tube through each run of neighbours
  for (const cells of t.rivers.values()) {
    const run = [...cells].sort((a, b) => t.height[b[1] * w + b[0]] - t.height[a[1] * w + a[0]]);
    let part: T[] = [];
    const flush = () => { if (part.length > 1) world.add(new THREE.Mesh(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(part), part.length * 6, 0.13, 6, false), new THREE.MeshStandardMaterial({ color: 0x46b4ff, roughness: 0.3, emissive: 0x0a3050 }))); part = []; };
    run.forEach(([x, y], i) => { const p = run[i - 1]; if (p && Math.max(Math.abs(p[0] - x), Math.abs(p[1] - y)) > 1) flush(); part.push(at(x, y, 0.1)); });
    flush();
  }
  for (const [x, y] of t.lakes) { const lake = new THREE.Mesh(new THREE.CylinderGeometry(0.9, 0.9, 0.06, 24), new THREE.MeshStandardMaterial({ color: 0x46b4ff, transparent: true, opacity: 0.85 })); lake.position.copy(at(x, y, 0.05)); world.add(lake); }

  const labels: { el: HTMLElement; at: T; mats: T[] }[] = [], hits: T[] = [];
  const label = (cls: string, m: string, text: string, p: T, mats: T[]) => {
    const e = doc.createElement('div'); e.className = `tr-label ${cls}`; e.dataset.mark = m; e.textContent = text; box.append(e);
    e.addEventListener('click', (ev) => { ev.stopPropagation(); detail(m); });
    labels.push({ el: e, at: p, mats });
  };
  for (const s of t.summits) label('summit', s.m, `▲ ${name(s.m)} · ${s.h} m`, at(s.x, s.y, 0.6), []);
  for (const s of t.sites) {
    const col = colourOf(v, tagsOf(v, s.m)) ?? '#ff7a45', mat = new THREE.MeshStandardMaterial({ color: new THREE.Color(col), roughness: 0.4, transparent: true });
    const base = at(s.x, s.y), stick = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.06, 1.6, 8), mat), head = new THREE.Mesh(new THREE.SphereGeometry(0.32, 16, 12), mat);
    stick.position.copy(base).add(new THREE.Vector3(0, 0.8, 0)); head.position.copy(base).add(new THREE.Vector3(0, 1.7, 0));
    for (const o of [stick, head]) { o.userData.mark = s.m; world.add(o); hits.push(o); }
    label('', s.m, name(s.m), base.clone().add(new THREE.Vector3(0, 2.4, 0)), [mat]);
  }
  const where = new Map(t.sites.map((s) => [s.m, s]));
  for (const route of new Set(t.legs.map((l) => l.r))) {
    const legs = t.legs.filter((l) => l.r === route), pts: T[] = [];
    for (const l of legs) {
      const a = where.get(l.a), b = where.get(l.b);
      if (!a || !b) continue;
      const n = Math.max(2, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) * 5));
      for (let i = pts.length ? 1 : 0; i <= n; i++) pts.push(at(a.x + ((b.x - a.x) * i) / n, a.y + ((b.y - a.y) * i) / n, 0.18));
    }
    if (pts.length < 2) continue;
    const mat = new THREE.MeshStandardMaterial({ color: new THREE.Color(colourOf(v, tagsOf(v, route)) ?? '#ffd23f'), emissive: 0x332200, roughness: 0.5, transparent: true });
    const tube = new THREE.Mesh(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(pts, false, 'catmullrom', 0.1), pts.length * 2, 0.1, 6, false), mat);
    tube.userData.mark = route; world.add(tube); hits.push(tube);
    label('route', route, name(route), pts[Math.floor(pts.length / 2)].clone().add(new THREE.Vector3(0, 0.9, 0)), [mat]);
  }

  const target = new THREE.Vector3(0, top * up * 0.15, 0);
  const view = orbit(THREE, box, cam, target, { theta: 0.5, phi: 0.95, radius: Math.max(w, d) * 1.25 }, (p) => {
    const ray = new THREE.Raycaster(); ray.setFromCamera(p, cam);
    const hit = ray.intersectObjects(hits)[0];
    if (hit) detail(hit.object.userData.mark);
  });
  const frame = () => {
    if (!box.isConnected) return;
    const bw = box.clientWidth, bh = box.clientHeight;
    if (r.domElement.width !== Math.round(bw * r.getPixelRatio())) { r.setSize(bw, bh); cam.aspect = bw / bh; cam.updateProjectionMatrix(); }
    view.place();
    for (const l of labels) {
      const p = l.at.clone().project(cam);
      l.el.style.transform = `translate(${((p.x + 1) / 2) * bw}px, ${((1 - p.y) / 2) * bh}px) translate(-50%, -100%)`;
      l.el.style.visibility = p.z > 1 ? 'hidden' : '';
      const lit = l.el.classList.contains('kit-lit'), dim = l.el.classList.contains('kit-dim');
      for (const m of l.mats) { m.opacity = dim ? 0.2 : 1; m.emissive?.setHex(lit ? 0x664400 : m === l.mats[0] && l.el.classList.contains('route') ? 0x332200 : 0); }
    }
    r.render(world, cam);
    globalThis.requestAnimationFrame(frame);
  };
  frame();
} }];
