// what stands right after `new`: a name the class keeps behind a setter is set there, not written over
class El { constructor(id) { this.id = id; } get children() { hit('an.children'); return this.kids; } set children(v) { hit('an.children.set'); this.kids = v; } }
class Model {
  update(toc) { const root = this.make(toc); use('an.first', root.children[0].id); if (this.root) this.root.children = root.children; else this.root = root; }
  make(entry) { const el = new El(entry.id); const kids = []; if (entry.children) kids.push(...entry.children.map((c) => this.make(c))); el.children = kids; return el; }
}
const m = new Model(); m.update({ id: 'r', children: [{ id: 'k' }] }); m.update({ id: 'r', children: [{ id: 'k' }] });
class Md { constructor(v) { this.v = v; } get trusted() { hit('an.trusted'); return this.t; } set trusted(t) { this.t = t; } }
const conv = { to(value) { const r = new Md(value.value); r.trusted = value.trusted; return r; } };
class Part { constructor(v) { if (typeof v !== 'string' && v.trusted === true) throw 1; this.value = typeof v === 'string' ? new Md(v) : v; } }
use('an.part', new Part(conv.to({ value: 'a', trusted: false })).value.v);
// a method of this very class handed to a method the classes below fill in: they run it, each with what it made
class Queue { start() { this.request(this.process.bind(this)); } process(d) { d.left(); } }
class Now extends Queue { request(cb) { cb(this.make(1)); } make() { return { left: () => { hit('an.now'); } }; } }
class Soon extends Queue { request(cb) { cb({ left() { hit('an.soon'); } }); } }
new Now().start(); new Soon().start();
class Kept { constructor() { this.f = (d) => d.left(); } start() { this.request(this.f); } }
class K1 extends Kept { request(cb) { cb({ left() { hit('an.k1'); } }); } }
class K2 extends Kept { request(cb) { cb({ left() { hit('an.k2'); } }); } }
new K1().start(); new K2().start();
// `let servers;` filled on one way only: on the other nothing is handed
const install = (ext, servers) => { if (ext.local && !servers) { ext.local.at(); hit('an.update'); return 'update'; } return 'install'; };
const pick = (ext, many) => { let servers; if (many) servers = []; return install(ext, servers); };
use('an.pick', pick({ local: { at() { hit('an.at'); } } }, false));
const later = (ext, many) => { let servers; if (many) servers = []; return ((go) => go())(() => install(ext, servers)); };
use('an.later', later({ local: { at() { hit('an.at2'); } } }, false));
