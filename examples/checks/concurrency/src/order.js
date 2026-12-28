import fs from 'fs';
import http from 'http';
import EventEmitter from 'events';
import { PassThrough } from 'stream';
import callbacks from 'when/callbacks';

// stuck: the flag only the timer takes down, and the timer dropped without it
let linkBusy = false;
let linkTimer = null;
export function stuck_link(socket) {
  linkBusy = true;
  linkTimer = setTimeout(() => { linkBusy = false; }, 100);
  socket.on('open', () => { clearTimeout(linkTimer); });
}
// ..and a word to the flag that may not be said is none
let lineBusy = false;
let lineTimer = null;
export function stuck_line(socket, done) {
  lineBusy = true;
  lineTimer = setTimeout(() => { lineBusy = false; }, 100);
  socket.on('open', () => {
    clearTimeout(lineTimer);
    if (done) lineBusy = false;
  });
}
// ..the fields of an object
class Link {
  begin() {
    this.busy = true;
    this.timer = setTimeout(() => { this.rest(); }, 100);
  }
  rest() { this.busy = false; }
  opened() { clearTimeout(this.timer); }
}
export function stuck_fields(socket) {
  const it = new Link();
  it.begin();
  socket.on('open', () => { it.opened(); });
}
// ..a timer of its own name, dropped by a list of what to undo
export function stuck_undo(socket) {
  let busy = false;
  busy = true;
  const timer = setTimeout(() => { busy = false; }, 100);
  socket.on('open', () => { clearTimeout(timer); });
  return () => busy;
}
// freed: the flag goes down with the timer
let gateBusy = false;
let gateTimer = null;
export function freed_gate(socket) {
  gateBusy = true;
  gateTimer = setTimeout(() => { gateBusy = false; }, 100);
  socket.on('open', () => {
    if (gateTimer) {
      clearTimeout(gateTimer);
      gateBusy = false;
    }
  });
}
// ..or the timer is set again
let typingBusy = false;
let typingTimer = null;
export function freed_typing(input) {
  input.on('key', () => {
    clearTimeout(typingTimer);
    typingBusy = true;
    typingTimer = setTimeout(() => { typingBusy = false; }, 100);
  });
}
// ..or the flag is raised where no timer is set
let keyBusy = false;
let keyTimer = null;
export function freed_key(socket, now) {
  if (now) {
    keyBusy = true;
    return;
  }
  keyTimer = setTimeout(() => { keyBusy = false; }, 100);
  socket.on('open', () => { clearTimeout(keyTimer); });
}
// ..or who drops it by a helper takes the flag down himself
let doorBusy = false;
let doorTimer = null;
function dropDoor() {
  clearTimeout(doorTimer);
}
export function freed_door(socket) {
  doorBusy = true;
  doorTimer = setTimeout(() => { doorBusy = false; }, 100);
  socket.on('open', () => {
    dropDoor();
    doorBusy = false;
  });
}

// port: a free port found by listening, given out when it is let go
export function port_found(give) {
  const server = http.createServer();
  server.listen(0, () => {
    const { port } = server.address();
    server.close(() => { give(port); });
  });
}
export function port_said(give) {
  const server = http.createServer();
  server.listen(0, () => {
    const free = server.address().port;
    server.close(() => { give(free); });
  });
}
// held: given out while the server holds it
export function held_port(give) {
  const server = http.createServer();
  server.listen(0, () => {
    const { port } = server.address();
    give(port, server);
    server.close(() => { give(null); });
  });
}

// path: asked in one step of a chain, changed in a later one
const stat = callbacks.lift(fs.stat);
export function path_steps(p, wait) {
  return wait().then(() => stat(p)).catch(() => null).then(() => { fs.unlinkSync(p); });
}
// once: another file
export function once_steps(p, q, wait) {
  return wait().then(() => stat(p)).then(() => { fs.unlinkSync(q); });
}

// early: read when the source ends, while the stream it feeds still speaks
export function early_rows(done) {
  const source = new EventEmitter();
  const rows = [];
  source.on('entry', (entry) => {
    const text = new PassThrough();
    text.on('data', (row) => { rows.push(row); });
    entry.pipe(text);
  });
  source.on('close', () => { done(rows.length); });
}
// ..the place handed to the function that fills it, and read by another
function fill(entry, into) {
  const text = new PassThrough();
  text.on('data', (row) => { into.push(row); });
  entry.pipe(text);
}
export function early_handed(done) {
  const source = new EventEmitter();
  const rows = [];
  const tell = () => { done(rows.length); };
  source.on('entry', (entry) => { fill(entry, rows); });
  source.on('close', () => { tell(); });
}
// late: read when the stream it feeds ends
export function late_rows(done) {
  const source = new EventEmitter();
  const rows = [];
  source.on('entry', (entry) => {
    const text = new PassThrough();
    text.on('data', (row) => { rows.push(row); });
    text.on('end', () => { done(rows.length); });
    entry.pipe(text);
  });
  source.on('close', () => { done(0); });
}
