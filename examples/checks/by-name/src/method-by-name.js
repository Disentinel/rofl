// the method's name travels in a record
class Schema {
  constructor() { this.queue = []; }
  add(method, args) { this.queue.push({ method, args }); return this; }
  run() { for (const q of this.queue) { this[q.method](q.args); this[q.method].apply(this, [q.args]); } }
  create() { return 1; }
  drop() { return 2; }
}
module.exports = () => new Schema().add('create', 1).add('drop', 2).run();
