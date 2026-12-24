class A { hit() { return 1; } } class B { hit() { return 3; } } class C { hit() { return 4; } }
class Node { static readonly End = new Node(undefined); next: Node = Node.End; constructor(readonly element: any) { } }
class List { private first: Node = Node.End; private last: Node = Node.End;
  push(e: any) { return this.insert(e); }
  private insert(e: any) { const n = new Node(e); if (this.first === Node.End) { this.first = n; } else { this.last.next = n; } this.last = n; }
  shift() { const r = this.first.element; this.first = this.first.next; return r; } }
const la = new List(), lb = new List();
la.push(new A()); lb.push(new B());
la.shift().hit();
lb.shift().hit();
class Desk { private queue = new List(); put(v: any) { this.queue.push(v); }
  take() { return this.queue.shift(); } }
const da = new Desk(), db = new Desk(); da.put(new A()); db.put(new B());
da.take().hit();
db.take().hit();
class Emitter { protected listener: any; private _event: any;
  get event() { this._event ??= (cb: any) => { this.listener = cb; }; return this._event; }
  private deliver(f: any, v: any) { f(v); }
  fire(v: any) { this.deliver(this.listener, v); } }
class Pausing extends Emitter { private paused = false; private waiting = new List();
  pause() { this.paused = true; }
  resume() { this.paused = false; super.fire(this.waiting.shift()!); }
  override fire(v: any) { if (this.paused) { this.waiting.push(v); } else { super.fire(v); } } }
const pa = new Pausing(), pb = new Pausing();
pa.event((v: any) => v.hit());
pb.event((v: any) => v.hit());
pa.pause(); pa.fire(new A()); pb.fire(new B()); pa.resume();
const menu = new List(); menu.push(new C());
menu.shift().hit();
