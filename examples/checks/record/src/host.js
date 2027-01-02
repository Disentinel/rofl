// calls of the host that the recorder was once blind to, one a function: each does what @js says it does
const path = require('node:path'), fs = require('node:fs'), http = require('node:http'), { promisify } = require('node:util');
const { setTimeout: pause } = require('node:timers/promises'), { execFile } = require('node:child_process');
exports.clock = () => new Date();
exports.stamp = () => Date.now();
exports.a_day = () => new Date(0);
exports.whole = () => path.resolve('src');
exports.rest = () => pause(1);
exports.ask = (port, done) => { const r = http.request({ port }, (res) => { res.resume(); res.on('end', done); }); r.end(); };
exports.say = () => console.error('said');
exports.write = () => process.stdout.write('');
exports.dice = () => Math.random();
exports.bytes = () => crypto.getRandomValues(new Uint8Array(1));
exports.key = () => crypto.subtle.generateKey({ name: 'AES-GCM', length: 128 }, true, ['encrypt']);
exports.start = () => promisify(execFile)(process.execPath, ['-v']);
exports.hear = (f) => process.once('SIGUSR2', f);
exports.here = () => fs.existsSync('package.json');
