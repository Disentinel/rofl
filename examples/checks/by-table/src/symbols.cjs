// members under the program's own symbols, taken from a module by a second name; a member under a name nobody says
const keys = require('./keys.cjs');
const { kWrite, kRead } = keys;
const file = {
  [kWrite]: () => 'written',
  [kRead]: () => 'read',
};
file[kWrite]();
file[kRead]();
const levels = { info: () => 1, warn: () => 2 };
const log = (level) => levels[level]();
log(JSON.parse('"info"'));
log(JSON.parse('"warn"'));
