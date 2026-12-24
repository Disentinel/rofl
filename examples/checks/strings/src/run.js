// what the ways of ./app.js end in: each function here starts a process
const cp = require('child_process');
function plain() { cp.exec('plain'); }
module.exports = { plain, method() { cp.exec('method'); }, Tool: class { go() { cp.exec('go'); } } };
module.exports.added = function () { cp.exec('added'); };
