// A name that holds what a call gave back is asked by that name: whom `updateScene` and `save` run, who calls them.
import { useCallback } from 'react';

const batched = (func) => (event) => { run(() => func(event)); };
function run(f) { f(); }
function helper(n) { return n; }

class App {
  updateScene = batched((data) => { helper(data); });
  go() { this.updateScene(1); }
}

export function View() {
  const save = useCallback(() => { helper(1); }, []);
  const total = helper(2);
  save();
  return { onClick: save, total };
}

export function start() {
  const app = new App();
  app.updateScene(3);
  app.go();
  other.updateScene(4);
}
