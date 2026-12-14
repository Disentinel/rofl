// three.js for the pictures in three dimensions (pic-scene.ts, pic-terrain.ts): loaded once from its CDN, and a camera on a sphere about a point
// that the mouse turns and tilts and the wheel brings near; a click that did not drag is handed back with the pointer in the canvas's own terms.
const THREE_URL = 'https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js';
type T = any;
let loading: Promise<T> | undefined;
export const three = (doc: Document): Promise<T> => loading ??= new Promise((ok) => {
  const g = globalThis as T;
  if (g.THREE) return ok(g.THREE);
  const s = doc.createElement('script'); s.src = THREE_URL; s.crossOrigin = 'anonymous';
  s.onload = () => ok(g.THREE); s.onerror = () => ok(undefined); setTimeout(() => ok(g.THREE), 15000); doc.head.append(s);
});

export type Orbit = { theta: number; phi: number; radius: number; place(): void };
export function orbit(THREE: T, box: HTMLElement, cam: T, target: T, start: { theta: number; phi: number; radius: number }, click: (at: T) => void): Orbit {
  const o: Orbit = { ...start, place: () => {
    cam.position.set(target.x + o.radius * Math.sin(o.phi) * Math.sin(o.theta), target.y + o.radius * Math.cos(o.phi), target.z + o.radius * Math.sin(o.phi) * Math.cos(o.theta));
    cam.lookAt(target);
  } };
  let drag: { x: number; y: number } | undefined, moved = 0;
  box.addEventListener('pointerdown', (e) => { drag = { x: e.clientX, y: e.clientY }; moved = 0; box.setPointerCapture(e.pointerId); box.classList.add('drag'); });
  box.addEventListener('pointermove', (e) => {
    if (!drag) return;
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y; drag = { x: e.clientX, y: e.clientY }; moved += Math.abs(dx) + Math.abs(dy);
    o.theta -= dx * 0.008; o.phi = Math.min(Math.PI / 2 - 0.05, Math.max(0.15, o.phi - dy * 0.008));
  });
  box.addEventListener('pointerup', (e) => {
    box.classList.remove('drag'); drag = undefined;
    if (moved > 4) return;
    const r = box.getBoundingClientRect();
    click(new THREE.Vector2(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1));
  });
  box.addEventListener('wheel', (e) => { e.preventDefault(); o.radius = Math.min(400, Math.max(8, o.radius * (1 + Math.sign(e.deltaY) * 0.1))); }, { passive: false });
  return o;
}
