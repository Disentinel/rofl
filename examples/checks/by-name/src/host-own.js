// what the program lays under a symbol of its own on a thing Node made, and a function Node runs in a scope
const http2 = require('node:http2');
const zlib = require('node:zlib');
const { AsyncResource } = require('node:async_hooks');
const kDone = Symbol('done'), kState = Symbol('state'), kClient = Symbol('client'), kSession = Symbol('session'), kResume = Symbol('resume');
class Packer {
  start(done) { this.zip = zlib.createGzip(); this.zip[kDone] = done; return this; }
  finish() {
    const done = this.zip[kDone];
    return done('packed');
  }
}
new Packer().start((word) => word).finish();
class Client {
  constructor() { this[kResume] = () => 'resumed'; }
}
class Request {
  sent() { return 'sent'; }
  done() { return 'done'; }
}
function open(client, session, headers) {
  try { const stream = session.request(headers); return stream; } catch { return null; }
}
function connect(client, port) {
  const session = http2.connect('http://localhost:' + port);
  session[kClient] = client;
  session.on('close', onClose);
  client[kSession] = session;
}
function onClose() {
  const { [kClient]: client } = this;
  client[kResume]();
  server.close();
}
function write(client, request) {
  const state = { request, client };
  const stream = open(client, client[kSession], { ':path': '/' });
  stream[kState] = state;
  stream.on('end', onEnd);
  sendBody.call(stream);
  stream.resume();
}
function sendBody() {
  const { request } = this[kState];
  request.sent();
}
function onEnd() {
  const state = this[kState];
  state.request.done();
  state.client[kSession].close();
}
const server = http2.createServer();
server.on('stream', (stream) => { stream.respond({ ':status': 200 }); stream.end('x'); });
server.listen(0, () => {
  const client = new Client();
  connect(client, server.address().port);
  write(client, new Request());
});
class Queued extends AsyncResource {
  constructor(options) { super('QUEUED'); this.options = options; }
  dispatch(to) { return this.runInAsyncScope(to.dispatch, to, this.options); }
}
class Pool {
  dispatch(options) {
    return options.run();
  }
}
new Queued({ run: () => 'ran' }).dispatch(new Pool());
