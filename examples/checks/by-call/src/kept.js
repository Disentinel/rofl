// what came in may still be there, another object of the class is not `this`, a place is no name
function init(it) {
  it ??= {};
  it.run = () => it.parse();
  return it;
}
const made = init({ parse() { return 'parsed'; } });
made.run();
class Compiler { push() { return 'pushed'; }
  more(fn) { const child = new this.constructor(); fn.call(child); } }
new Compiler().more(function () { this.push(); });
const loaders = { small: () => 'small',
  large: () => 'large' };
function load(name) { const said = name.trim(); return loaders[said](); }
load('small'); load('large');
const row = [{ go() { return 1; } }, { go() { return 2; } }];
for (let i = -1; i + 1 < row.length; i++) row[i + 1].go();
