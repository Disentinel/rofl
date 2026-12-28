declare const hit: (t: string) => void;
// a function that says it gives back a Response gives back no object of the program's own classes, but one that stands on Response,
// is said to be one, or is cast
class Ctx { text() { hit('t.ctx'); } }
class Mine extends Response { text(): any { hit('t.mine'); } }
class Said { text() { hit('t.said'); } }
const lit = { text() { hit('t.lit'); } } as any;
const pick = (n: number, c: any): any => (n === 0 ? c : n === 1 ? new Mine() : n === 2 ? lit : (new Said() as unknown as Response));
class App {
  serve(n: number): Response | Promise<Response> { return this.fetch(n); }
  fetch = (n: number): Response | Promise<Response> => pick(n, new Ctx());
}
const app = new App();
(async () => {
  for (const n of [1, 2, 3]) { const r = await app.serve(n); await r.text(); }
})();
