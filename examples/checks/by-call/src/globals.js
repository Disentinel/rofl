// written on the global object by one of its names, read bare in another file
const root = globalThis;
root.shared = { hit: () => 'hit' };
global.shout = () => 'loud';
import './uses.js';
