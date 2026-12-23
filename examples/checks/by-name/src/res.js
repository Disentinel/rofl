// members written on an object that `Object.create` made
const base = {};
const res = Object.create(base);
res.status = function status(c) { this.code = c; return this; };
res.json = function json(o) {
  if (this.get('a')) return;
  return this.status(1).send(o);
};
res.get = function get(k) { return k === 'b'; };
res.send = function send(o) { return o; };
module.exports = () => res.json(1);
