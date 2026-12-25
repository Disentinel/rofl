// listeners an emitter keeps, told by its own `emit` and by one bound to an event
import EventEmitter from 'node:events';
class Sock { shut() { return 'shut'; } }
class Server extends EventEmitter {
  take(tell) { tell(new Sock()); }
  open() { this.take(this.emit.bind(this, 'connection')); }
  close() { this.emit('close', 1); }
}
const server = new Server();
server.on('connection', (sock) => {
  sock.shut();
});
server.once('close', () => 'closed');
server.open();
server.close();
