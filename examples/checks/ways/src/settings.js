// a tree of settings, written and read by a path cut at its dots: what is read under one path is what was put under it
import { execSync } from 'node:child_process';
const spawns = { run: () => execSync('ls') };
const idles = { run: () => 1 };

function put(tree, path, value) {
  const parts = path.split('.');
  const last = parts.pop();
  let at = tree;
  for (const part of parts) at = at[part] = at[part] || {};
  at[last] = value;
}
function get(tree, path) {
  let at = tree;
  for (const part of path.split('.')) at = at[part];
  return at;
}
class Settings {
  tree = {};
  setValue(path, value) { put(this.tree, path, value); }
  getValue(path) { return get(this.tree, path); }
}
const settings = new Settings();
settings.setValue('chat.model.pick', spawns);
settings.setValue('chat.model.name', idles);
settings.setValue('editor', { tool: idles, shell: spawns });

export function by_its_path() { settings.getValue('chat.model.pick').run(); }
export function none_by_a_path_beside_it() { settings.getValue('chat.model.name').run(); }
export function by_a_path_above_it() { settings.getValue('chat.model').pick.run(); }
export function by_a_path_below_it() { settings.getValue('editor.shell').run(); }
export function none_by_a_path_nobody_put() { settings.getValue('other.model.pick').run(); }
