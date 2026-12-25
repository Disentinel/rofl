// methods of an object replaced in a loop, each new one running the one that was there
class Renderer {
  code() { return 'code'; }
  html() { return 'html'; }
}
const pack = { code: () => '', html: () => '' };
const renderer = new Renderer();
for (const name in pack) {
  const was = renderer[name];
  renderer[name] = (...args) => was.apply(renderer, args);
}
renderer.code();
renderer.html();
