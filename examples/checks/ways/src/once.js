// a module that is what a function run at once gives back
const cp = require('child_process');
module.exports = (() => ({ start() { cp.exec('start'); } }))();
