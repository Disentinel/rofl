// what the host hands out, and what it only looks like (js-declared-host.rofl)
const http = require('http');
const net = require('net');
const util = require('util');
const Clock = global.Date;
const debug = util.debuglog('probe');
const res = Object.create(http.ServerResponse.prototype);

class Link {
  take(socket) { this._socket = socket; }
  say(text) { this._socket.write(text); }
}
function serve(link) {
  const server = http.createServer();
  server.on('upgrade', (req, socket) => { link.take(socket); });
  server.on('request', (req, answer) => { answer.note('no socket'); });
  net.createServer((peer) => { peer.end('bye'); });
}
function upgrade(link) { link.say('hello'); }
function spin() { const stream = process.stdout; return () => stream.write('.'); }
function shout(text) { console._stdout.write(text); }
function age(t) { const now = new Clock(); return now - t; }
function same(a, b) { return a.key.toLocaleLowerCase() === b; }
function trace(x) { debug('at %s', x); }
function link(x) { return res.get(x); }
function parsed(rows) { const made = new Date(0); return [made, String][rows](); }
const taken = http.IncomingMessage.prototype.get;
function own(x) { return taken(x); }

serve(new Link());
upgrade(new Link());
module.exports = { spin, shout, age, same, trace, link, parsed, own };
