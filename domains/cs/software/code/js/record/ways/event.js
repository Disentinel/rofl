// a listener runs inside the call of `emit`
const { EventEmitter } = require('node:events');
class Socket extends EventEmitter { end() { this.emit('close', 1); } }
module.exports = () => { const s = new Socket(); s.on('close', (e) => e); s.once('close', function done() {}); s.end(); };
